use std::collections::VecDeque;

use crossterm::event::KeyEvent;

use crate::config::AppConfig;
use crate::monitor::SystemMonitor;
use crate::terminal::EmbeddedTerminal;
use crate::theme::Theme;

pub struct App {
    pub current_tab: usize,
    pub show_help: bool,
    pub show_settings: bool,
    pub is_in_terminal_mode: bool,
    pub monitor: SystemMonitor,
    pub embedded_terminal: EmbeddedTerminal,
    pub theme: Theme,
    pub cpu_history: VecDeque<f32>,
    pub memory_history: VecDeque<f32>,
    pub network_history: VecDeque<(u64, u64)>,
    pub selected_process_index: usize,
    pub process_scroll: u16,
    pub help_scroll: u16,
    pub settings_scroll: u16,
    pub time_interval: u64,
    pub current_theme_index: usize,
    pub process_search: String,
    pub is_searching: bool,
    config: AppConfig,
}

impl App {
    pub fn new() -> Self {
        let config = AppConfig::load();

        let theme = Theme::get_all()
            .into_iter()
            .find(|t| t.name.to_string() == config.theme_name)
            .unwrap_or_else(Theme::default);

        let current_theme_index = Theme::get_all()
            .iter()
            .position(|t| t.name == theme.name)
            .unwrap_or(0);

        let mut app = Self {
            current_tab: 0,
            show_help: config.show_help_on_start,
            show_settings: false,
            is_in_terminal_mode: false,
            monitor: SystemMonitor::new(),
            embedded_terminal: EmbeddedTerminal::new(),
            theme,
            cpu_history: VecDeque::with_capacity(60),
            memory_history: VecDeque::with_capacity(60),
            network_history: VecDeque::with_capacity(60),
            selected_process_index: 0,
            process_scroll: 0,
            help_scroll: 0,
            settings_scroll: 0,
            time_interval: config.refresh_rate_ms,
            current_theme_index,
            process_search: String::new(),
            is_searching: false,
            config,
        };

        app.refresh_data();
        app
    }

    pub fn save_config(&mut self) {
        self.config.theme_name = self.theme.name.to_string();
        self.config.refresh_rate_ms = self.time_interval;
        self.config.show_help_on_start = self.show_help;
        let _ = self.config.save();
    }

    pub fn is_in_terminal_mode(&self) -> bool {
        self.is_in_terminal_mode
    }

    pub fn set_normal_mode(&mut self) {
        self.is_in_terminal_mode = false;
    }

    pub fn set_terminal_mode(&mut self) {
        self.is_in_terminal_mode = true;
        self.embedded_terminal.start();
    }

    pub fn next_tab(&mut self) {
        if !self.is_in_terminal_mode && !self.show_help && !self.show_settings {
            self.current_tab = (self.current_tab + 1) % 5;
        }
    }

    pub fn prev_tab(&mut self) {
        if !self.is_in_terminal_mode && !self.show_help && !self.show_settings {
            self.current_tab = if self.current_tab == 0 {
                4
            } else {
                self.current_tab - 1
            };
        }
    }

    pub fn set_tab(&mut self, tab: usize) {
        if !self.is_in_terminal_mode && !self.show_help && !self.show_settings {
            self.current_tab = tab.min(4);
        }
    }

    pub fn toggle_help(&mut self) {
        if !self.is_in_terminal_mode {
            self.show_help = !self.show_help;
            self.show_settings = false;
        }
    }

    pub fn toggle_settings(&mut self) {
        if !self.is_in_terminal_mode {
            self.show_settings = !self.show_settings;
            self.show_help = false;
        }
    }

    pub fn next_theme(&mut self) {
        let themes = Theme::get_all();
        self.current_theme_index = (self.current_theme_index + 1) % themes.len();
        self.theme = themes[self.current_theme_index].clone();
        self.save_config();
    }

    pub fn prev_theme(&mut self) {
        let themes = Theme::get_all();
        if self.current_theme_index == 0 {
            self.current_theme_index = themes.len() - 1;
        } else {
            self.current_theme_index -= 1;
        }
        self.theme = themes[self.current_theme_index].clone();
        self.save_config();
    }

    pub fn refresh_data(&mut self) {
        self.monitor.refresh();

        let cpu_usage = self.monitor.get_cpu_usage();
        let mem_usage = self.monitor.get_memory_usage();
        let (rx, tx) = self.monitor.get_network_stats();

        if self.cpu_history.len() >= 60 {
            self.cpu_history.pop_front();
        }
        self.cpu_history.push_back(cpu_usage);

        if self.memory_history.len() >= 60 {
            self.memory_history.pop_front();
        }
        self.memory_history.push_back(mem_usage);

        if self.network_history.len() >= 60 {
            self.network_history.pop_front();
        }
        self.network_history.push_back((rx, tx));
    }

    fn get_filtered_process_count(&self) -> usize {
        if self.process_search.is_empty() {
            self.monitor.get_process_count()
        } else {
            self.monitor
                .get_processes_sorted_by_cpu()
                .into_iter()
                .filter(|p| {
                    p.name
                        .to_lowercase()
                        .contains(&self.process_search.to_lowercase())
                })
                .count()
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            crossterm::event::KeyCode::Up => {
                if self.current_tab == 2 {
                    if self.selected_process_index > 0 {
                        self.selected_process_index -= 1;
                    }
                } else if self.show_help {
                    self.help_scroll = self.help_scroll.saturating_sub(1);
                } else if self.show_settings {
                    self.settings_scroll = self.settings_scroll.saturating_sub(1);
                }
            }
            crossterm::event::KeyCode::Down => {
                if self.current_tab == 2 {
                    let process_count = self.get_filtered_process_count();
                    if self.selected_process_index < process_count.saturating_sub(1) {
                        self.selected_process_index += 1;
                    }
                } else if self.show_help {
                    self.help_scroll = self.help_scroll.saturating_add(1);
                } else if self.show_settings {
                    self.settings_scroll = self.settings_scroll.saturating_add(1);
                }
            }
            crossterm::event::KeyCode::PageUp => {
                if self.current_tab == 2 {
                    self.selected_process_index = self.selected_process_index.saturating_sub(20);
                }
            }
            crossterm::event::KeyCode::PageDown => {
                if self.current_tab == 2 {
                    let process_count = self.get_filtered_process_count();
                    self.selected_process_index =
                        (self.selected_process_index + 20).min(process_count.saturating_sub(1));
                }
            }
            crossterm::event::KeyCode::Home => {
                if self.current_tab == 2 {
                    self.selected_process_index = 0;
                }
            }
            crossterm::event::KeyCode::End => {
                if self.current_tab == 2 {
                    let process_count = self.get_filtered_process_count();
                    self.selected_process_index = process_count.saturating_sub(1);
                }
            }
            crossterm::event::KeyCode::Char('k') if self.current_tab == 2 => {
                let pid = self.monitor.get_process_pid(self.selected_process_index);
                if let Some(pid) = pid {
                    self.monitor.kill_process(pid);
                    if self.selected_process_index > 0 {
                        self.selected_process_index -= 1;
                    }
                }
            }
            crossterm::event::KeyCode::Char('/') if self.current_tab == 2 => {
                self.is_searching = true;
                self.process_search.clear();
            }
            crossterm::event::KeyCode::Esc => {
                if self.is_searching {
                    self.is_searching = false;
                    self.process_search.clear();
                } else if self.current_tab == 2 {
                    self.is_searching = false;
                    self.process_search.clear();
                }
            }
            crossterm::event::KeyCode::Char(c) if self.is_searching => {
                self.process_search.push(c);
                self.selected_process_index = 0;
            }
            crossterm::event::KeyCode::Backspace if self.is_searching => {
                self.process_search.pop();
                self.selected_process_index = 0;
            }
            crossterm::event::KeyCode::Char(']') => {
                self.next_theme();
            }
            crossterm::event::KeyCode::Char('[') => {
                self.prev_theme();
            }
            crossterm::event::KeyCode::Enter if self.current_tab == 4 => {
                self.is_in_terminal_mode = true;
                self.embedded_terminal.start();
            }
            _ => {}
        }
    }

    pub fn handle_terminal_input(&mut self, key: KeyEvent) {
        if key.code == crossterm::event::KeyCode::Esc {
            self.is_in_terminal_mode = false;
            self.embedded_terminal.stop();
        } else {
            self.embedded_terminal.handle_input(key);
        }
    }

    pub fn tick(&mut self) {
        if !self.is_in_terminal_mode {
            self.refresh_data();
        }
        self.embedded_terminal.tick();
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
