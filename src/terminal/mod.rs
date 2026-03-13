use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::Arc;
use std::thread;

use crossterm::event::KeyEvent;
use parking_lot::Mutex;
use portable_pty::{native_pty_system, CommandBuilder, PtyPair, PtySize};

const SCROLLBACK_SIZE: usize = 10000;

pub struct EmbeddedTerminal {
    pty_pair: Option<PtyPair>,
    master_read: Option<Arc<Mutex<Box<dyn Read + Send>>>>,
    master_write: Option<Arc<Mutex<Box<dyn Write + Send>>>>,
    buffer: Arc<Mutex<Vec<u8>>>,
    scrollback: Arc<Mutex<Vec<String>>>,
    is_running: bool,
    rows: u16,
    cols: u16,
    history: Vec<String>,
    history_index: usize,
    input_buffer: String,
    completions: Vec<String>,
    completion_index: usize,
    search_mode: bool,
    search_buffer: String,
}

impl EmbeddedTerminal {
    pub fn new() -> Self {
        Self {
            pty_pair: None,
            master_read: None,
            master_write: None,
            buffer: Arc::new(Mutex::new(Vec::new())),
            scrollback: Arc::new(Mutex::new(Vec::new())),
            is_running: false,
            rows: 24,
            cols: 80,
            history: Vec::new(),
            history_index: 0,
            input_buffer: String::new(),
            completions: Vec::new(),
            completion_index: 0,
            search_mode: false,
            search_buffer: String::new(),
        }
    }

    pub fn start(&mut self) {
        if self.is_running {
            return;
        }

        let pty_system = native_pty_system();

        let pair = match pty_system.openpty(PtySize {
            rows: self.rows,
            cols: self.cols,
            pixel_width: 0,
            pixel_height: 0,
        }) {
            Ok(pair) => pair,
            Err(e) => {
                self.add_to_scrollback(&format!("Failed to open PTY: {}\r\n", e));
                return;
            }
        };

        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let mut cmd = CommandBuilder::new(shell);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");

        let mut child = match pair.slave.spawn_command(cmd) {
            Ok(child) => child,
            Err(e) => {
                self.add_to_scrollback(&format!("Failed to spawn shell: {}\r\n", e));
                return;
            }
        };

        let master1 = match pair.master.try_clone_reader() {
            Ok(m) => m,
            Err(e) => {
                self.add_to_scrollback(&format!("Failed to clone PTY reader: {}\r\n", e));
                return;
            }
        };

        let master2 = match pair.master.try_clone_reader() {
            Ok(m) => m,
            Err(e) => {
                self.add_to_scrollback(&format!("Failed to clone PTY reader: {}\r\n", e));
                return;
            }
        };

        let master_write = match pair.master.take_writer() {
            Ok(w) => w,
            Err(e) => {
                self.add_to_scrollback(&format!("Failed to get PTY writer: {}\r\n", e));
                return;
            }
        };

        let buffer = self.buffer.clone();
        let scrollback = self.scrollback.clone();

        thread::spawn(move || {
            let mut reader = master1;
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let mut buffer = buffer.lock();
                        buffer.extend_from_slice(&buf[..n]);

                        let output = String::from_utf8_lossy(&buf[..n]).to_string();
                        let mut sb = scrollback.lock();
                        for line in output.lines() {
                            if !line.is_empty() {
                                sb.push(line.to_string());
                                if sb.len() > SCROLLBACK_SIZE {
                                    sb.remove(0);
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let _ = child.wait();
        });

        self.pty_pair = Some(pair);
        self.master_read = Some(Arc::new(Mutex::new(master2)));
        self.master_write = Some(Arc::new(Mutex::new(master_write)));
        self.is_running = true;

        self.add_to_scrollback("Terminal Pro Shell v1.0\r\n");
        self.add_to_scrollback("Type commands, press Tab for autocomplete, Ctrl+R to search.\r\n");
        self.add_to_scrollback("Press Esc to return to navigation.\r\n\r\n");

        self.load_history();
    }

    fn load_history(&mut self) {
        if let Ok(home) = std::env::var("HOME") {
            let hist_file = std::path::PathBuf::from(home).join(".terminal_pro_history");
            if let Ok(content) = std::fs::read_to_string(&hist_file) {
                for line in content.lines() {
                    if !line.is_empty() {
                        self.history.push(line.to_string());
                    }
                }
            }
        }
    }

    fn save_history(&self) {
        if let Ok(home) = std::env::var("HOME") {
            let hist_file = std::path::PathBuf::from(home).join(".terminal_pro_history");
            let _ = std::fs::write(&hist_file, self.history.join("\n"));
        }
    }

    fn add_to_scrollback(&mut self, text: &str) {
        let mut scrollback = self.scrollback.lock();
        for line in text.lines() {
            scrollback.push(line.to_string());
            if scrollback.len() > SCROLLBACK_SIZE {
                scrollback.remove(0);
            }
        }
    }

    pub fn stop(&mut self) {
        if !self.is_running {
            return;
        }

        self.save_history();

        self.pty_pair = None;
        self.master_read = None;
        self.master_write = None;
        self.is_running = false;
    }

    pub fn handle_input(&mut self, key: KeyEvent) {
        if !self.is_running {
            return;
        }

        if self.search_mode {
            self.handle_search_input(key);
            return;
        }

        if let Some(ref write) = self.master_write {
            let mut writer = write.lock();
            match key.code {
                crossterm::event::KeyCode::Char(c) => {
                    if c == 'r'
                        && key
                            .modifiers
                            .contains(crossterm::event::KeyModifiers::CONTROL)
                    {
                        self.search_mode = true;
                        self.search_buffer.clear();
                        return;
                    }
                    self.input_buffer.push(c);
                    let _ = writer.write(&[c as u8]);
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::Enter => {
                    let _ = writer.write_all(b"\r");

                    if !self.input_buffer.is_empty() {
                        self.history.push(self.input_buffer.clone());
                        self.history_index = self.history.len();
                        self.save_history();
                    }

                    self.input_buffer.clear();
                    self.completions.clear();
                }
                crossterm::event::KeyCode::Backspace => {
                    if !self.input_buffer.is_empty() {
                        self.input_buffer.pop();
                        let _ = writer.write_all(&[0x7f]);
                        let _ = writer.flush();
                    }
                }
                crossterm::event::KeyCode::Tab => {
                    if self.input_buffer.is_empty() {
                        return;
                    }

                    if self.completions.is_empty() {
                        self.completions = self.get_completions();
                        self.completion_index = 0;
                    } else {
                        self.completion_index =
                            (self.completion_index + 1) % self.completions.len().max(1);
                    }

                    if !self.completions.is_empty() {
                        let completion = &self.completions[self.completion_index];
                        for _ in 0..self.input_buffer.len() {
                            let _ = writer.write_all(&[0x08, 0x20, 0x08]);
                        }
                        self.input_buffer = completion.clone();
                        let _ = writer.write_all(completion.as_bytes());
                        let _ = writer.flush();
                    }
                }
                crossterm::event::KeyCode::Up => {
                    if !self.history.is_empty() && self.history_index > 0 {
                        self.history_index -= 1;
                        for _ in 0..self.input_buffer.len() {
                            let _ = writer.write_all(&[0x08, 0x20, 0x08]);
                        }
                        self.input_buffer = self.history[self.history_index].clone();
                        let _ = writer.write_all(self.input_buffer.as_bytes());
                        let _ = writer.flush();
                    }
                }
                crossterm::event::KeyCode::Down => {
                    if !self.history.is_empty() && self.history_index < self.history.len() - 1 {
                        self.history_index += 1;
                        for _ in 0..self.input_buffer.len() {
                            let _ = writer.write_all(&[0x08, 0x20, 0x08]);
                        }
                        self.input_buffer = self.history[self.history_index].clone();
                        let _ = writer.write_all(self.input_buffer.as_bytes());
                        let _ = writer.flush();
                    } else if self.history_index == self.history.len() - 1 {
                        self.history_index = self.history.len();
                        for _ in 0..self.input_buffer.len() {
                            let _ = writer.write_all(&[0x08, 0x20, 0x08]);
                        }
                        self.input_buffer.clear();
                        let _ = writer.flush();
                    }
                }
                crossterm::event::KeyCode::Left => {
                    let _ = writer.write_all(b"\x1b[D");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::Right => {
                    let _ = writer.write_all(b"\x1b[C");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::Home => {
                    let _ = writer.write_all(b"\x1b[H");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::End => {
                    let _ = writer.write_all(b"\x1b[F");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::PageUp => {
                    let _ = writer.write_all(b"\x1b[5~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::PageDown => {
                    let _ = writer.write_all(b"\x1b[6~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::Delete => {
                    let _ = writer.write_all(b"\x1b[3~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::Insert => {
                    let _ = writer.write_all(b"\x1b[2~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(1) => {
                    let _ = writer.write_all(b"\x1bOP");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(2) => {
                    let _ = writer.write_all(b"\x1bOQ");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(3) => {
                    let _ = writer.write_all(b"\x1bOR");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(4) => {
                    let _ = writer.write_all(b"\x1bOS");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(5) => {
                    let _ = writer.write_all(b"\x1b[15~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(6) => {
                    let _ = writer.write_all(b"\x1b[17~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(7) => {
                    let _ = writer.write_all(b"\x1b[18~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(8) => {
                    let _ = writer.write_all(b"\x1b[19~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(9) => {
                    let _ = writer.write_all(b"\x1b[20~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(10) => {
                    let _ = writer.write_all(b"\x1b[21~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(11) => {
                    let _ = writer.write_all(b"\x1b[23~");
                    let _ = writer.flush();
                }
                crossterm::event::KeyCode::F(12) => {
                    let _ = writer.write_all(b"\x1b[24~");
                    let _ = writer.flush();
                }
                _ => {}
            }
        }
    }

    fn handle_search_input(&mut self, key: KeyEvent) {
        match key.code {
            crossterm::event::KeyCode::Char(c) => {
                self.search_buffer.push(c);
            }
            crossterm::event::KeyCode::Backspace => {
                self.search_buffer.pop();
            }
            crossterm::event::KeyCode::Esc => {
                self.search_mode = false;
                self.search_buffer.clear();
            }
            crossterm::event::KeyCode::Enter => {
                if !self.search_buffer.is_empty() {
                    let results: Vec<_> = self
                        .history
                        .iter()
                        .filter(|h| h.contains(&self.search_buffer))
                        .cloned()
                        .collect();

                    if !results.is_empty() {
                        self.input_buffer = results[0].clone();
                        self.history.push(self.input_buffer.clone());
                        self.history_index = self.history.len();
                        self.save_history();
                    }
                }
                self.search_mode = false;
                self.search_buffer.clear();
            }
            _ => {}
        }
    }

    fn get_completions_internal(&self) -> Vec<String> {
        let parts: Vec<&str> = self.input_buffer.split_whitespace().collect();

        if let Some(last) = parts.last() {
            if last.starts_with('/') || last.starts_with('.') {
                if let Ok(entries) = std::fs::read_dir(std::path::Path::new(last)) {
                    return entries
                        .filter_map(|e| e.ok())
                        .map(|e| {
                            let path = e.path();
                            let name = path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string();
                            if path.is_dir() {
                                format!("{}/", name)
                            } else {
                                name
                            }
                        })
                        .collect();
                }
            } else {
                let common_commands = vec![
                    "ls", "cd", "cat", "grep", "find", "mkdir", "rm", "cp", "mv", "touch", "chmod",
                    "chown", "sudo", "apt", "yum", "dnf", "git", "npm", "yarn", "cargo", "rustc",
                    "make", "cmake", "vim", "nano", "emacs", "less", "more", "head", "tail", "wc",
                    "sort", "uniq", "cut", "awk", "sed", "echo", "printf", "pwd", "whoami",
                    "uname", "top", "htop", "ps", "kill", "df", "du", "free", "mount", "umount",
                    "ssh", "scp", "curl", "wget", "tar", "zip", "unzip", "gzip", "gunzip",
                ];

                return common_commands
                    .into_iter()
                    .filter(|c| c.starts_with(&last.to_lowercase()))
                    .map(String::from)
                    .collect();
            }
        }

        Vec::new()
    }

    pub fn tick(&mut self) {}

    pub fn get_output(&self) -> String {
        if self.search_mode {
            let mut output = self.get_scrollback_text();
            output.push_str("\r\n\x1b[7m(reverse-i-search)`\x1b[0m");
            output.push_str(&self.search_buffer);
            output.push_str("': ");
            return output;
        }

        let mut output = self.get_scrollback_text();

        if !self.input_buffer.is_empty() {
            output.push_str("\r\n$ \x1b[32m");
            output.push_str(&self.input_buffer);
            output.push_str("\x1b[0m");

            if !self.completions.is_empty() {
                output.push_str("\r\n\x1b[90m[");
                for (i, comp) in self.completions.iter().enumerate() {
                    if i == self.completion_index {
                        output.push_str("\x1b[1;37m");
                    }
                    output.push_str(comp);
                    output.push_str("\x1b[0m");
                    if i < self.completions.len() - 1 {
                        output.push_str(", ");
                    }
                }
                output.push_str("]\x1b[0m");
            }
        } else {
            output.push_str("\r\n$ ");
        }

        output
    }

    fn get_scrollback_text(&self) -> String {
        let scrollback = self.scrollback.lock();
        let height = 20_usize.saturating_sub(1);

        if scrollback.len() <= height {
            scrollback.join("\r\n")
        } else {
            let start = scrollback.len() - height;
            scrollback[start..].join("\r\n")
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn is_search_mode(&self) -> bool {
        self.search_mode
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;

        if let Some(ref pair) = self.pty_pair {
            let _ = pair.master.resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    }

    pub fn get_input_buffer(&self) -> String {
        self.input_buffer.clone()
    }

    pub fn get_search_buffer(&self) -> String {
        self.search_buffer.clone()
    }

    pub fn get_completions(&self) -> Vec<String> {
        self.completions.clone()
    }

    pub fn get_completion_index(&self) -> usize {
        self.completion_index
    }
}

impl Default for EmbeddedTerminal {
    fn default() -> Self {
        Self::new()
    }
}
