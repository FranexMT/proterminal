use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
    Frame,
};

use crate::app::App;

pub fn render_terminal(frame: &mut Frame, app: &App, area: Rect) {
    if !app.is_in_terminal_mode {
        render_terminal_welcome(frame, app, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    render_terminal_output(frame, app, chunks[0]);
    render_terminal_input(frame, app, chunks[1]);
}

fn render_terminal_welcome(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Min(0),
            Constraint::Length(6),
        ])
        .split(area);

    let block = Block::bordered()
        .title(" Terminal Emulator ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let left_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    render_terminal_features(frame, app, left_chunks[0]);
    render_terminal_shortcuts(frame, app, left_chunks[1]);

    render_terminal_footer(frame, app, chunks[2]);
}

fn render_terminal_features(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .title(" Features ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let features = vec![
        Line::from(vec![Span::raw("  ◆ Full PTY Terminal ")]),
        Line::from(vec![Span::raw("  ◆ Bash/Zsh Shell ")]),
        Line::from(vec![Span::raw("  ◆ Command History ")]),
        Line::from(vec![Span::raw("  ◆ Autocomplete ")]),
        Line::from(vec![Span::raw("  ◆ Search History (Ctrl+R) ")]),
        Line::from(vec![Span::raw("  ◆ ANSI Color Support ")]),
        Line::from(vec![Span::raw("  ◆ Unicode Support ")]),
    ];

    let paragraph = Paragraph::new(features)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    frame.render_widget(paragraph, inner);
}

fn render_terminal_shortcuts(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .title(" Keyboard Shortcuts ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let shortcuts = vec![
        Line::from(vec![
            Span::raw(" Enter "),
            Span::raw("- Start terminal").style(Style::default().fg(app.theme.secondary)),
        ]),
        Line::from(vec![
            Span::raw(" Esc "),
            Span::raw("- Exit terminal").style(Style::default().fg(app.theme.secondary)),
        ]),
        Line::from(vec![
            Span::raw(" Ctrl+R "),
            Span::raw("- Search history").style(Style::default().fg(app.theme.secondary)),
        ]),
        Line::from(vec![
            Span::raw(" Tab "),
            Span::raw("- Autocomplete").style(Style::default().fg(app.theme.secondary)),
        ]),
        Line::from(vec![
            Span::raw(" ↑/↓ "),
            Span::raw("- Command history").style(Style::default().fg(app.theme.secondary)),
        ]),
        Line::from(vec![
            Span::raw(" Ctrl+C "),
            Span::raw("- Interrupt").style(Style::default().fg(app.theme.secondary)),
        ]),
        Line::from(vec![
            Span::raw(" Ctrl+D "),
            Span::raw("- Exit shell").style(Style::default().fg(app.theme.secondary)),
        ]),
    ];

    let paragraph = Paragraph::new(shortcuts)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    frame.render_widget(paragraph, inner);
}

fn render_terminal_footer(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered().border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    let shell_name = shell.split('/').last().unwrap_or("bash");
    let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let hostname = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "localhost".to_string());
    let cwd = std::env::current_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "~".to_string());

    let short_cwd = if cwd.len() > 40 {
        format!("...{}", &cwd[cwd.len() - 37..])
    } else {
        cwd
    };

    let footer_text = vec![Line::from(vec![
        Span::raw(" Press "),
        Span::raw("Enter").style(
            Style::default()
                .fg(app.theme.primary)
                .add_modifier(ratatui::style::Modifier::BOLD),
        ),
        Span::raw(" to start | Shell: "),
        Span::raw(shell_name).style(Style::default().fg(app.theme.accent)),
        Span::raw(" | User: "),
        Span::raw(&user).style(Style::default().fg(app.theme.success)),
        Span::raw(" | Host: "),
        Span::raw(&hostname).style(Style::default().fg(app.theme.warning)),
        Span::raw(" | CWD: "),
        Span::raw(&short_cwd).style(Style::default().fg(app.theme.secondary)),
    ])];

    let paragraph = Paragraph::new(footer_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    frame.render_widget(paragraph, inner);
}

fn render_terminal_output(frame: &mut Frame, app: &App, area: Rect) {
    let title = if app.embedded_terminal.is_search_mode() {
        format!(
            " Terminal (Search: {}) ",
            app.embedded_terminal.get_search_buffer()
        )
    } else {
        format!(" Terminal (Shell) ")
    };

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string());
    let shell_name = shell.split('/').last().unwrap_or("bash");

    let block = Block::bordered()
        .title(title)
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let output = app.embedded_terminal.get_output();

    let all_lines: Vec<&str> = output.lines().collect();
    let height = inner.height as usize - 2;
    let start = all_lines.len().saturating_sub(height);

    let lines: Vec<Line> = all_lines[start..]
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let line_num = start + i + 1;
            Line::from(vec![
                Span::raw(format!("{:4} ", line_num)),
                Span::raw(parse_ansi(s)),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(lines)
        .style(
            Style::default()
                .fg(app.theme.foreground)
                .bg(app.theme.background),
        )
        .block(Block::bordered());

    frame.render_widget(paragraph, inner);
}

fn render_terminal_input(frame: &mut Frame, app: &App, area: Rect) {
    let input_block = Block::bordered()
        .title(" Input ")
        .border_type(BorderType::Rounded);

    let inner = input_block.inner(area);
    frame.render_widget(input_block, area);

    if inner.height < 1 {
        return;
    }

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string());
    let shell_name = shell.split('/').last().unwrap_or("bash");
    let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    let cwd = std::env::current_dir()
        .map(|p| {
            let home = std::env::var("HOME").unwrap_or_default();
            if p.starts_with(&home) {
                format!("~{}", p.strip_prefix(&home).unwrap_or(&p).display())
            } else {
                p.to_string_lossy().to_string()
            }
        })
        .unwrap_or_else(|_| "~".to_string());

    let short_cwd = if cwd.len() > 30 {
        format!("...{}", &cwd[cwd.len() - 27..])
    } else {
        cwd
    };

    let prompt = format!(
        "{}@{}:{} $ ",
        user,
        hostname::get()
            .map(|h| h.to_string_lossy().to_string())
            .unwrap_or_else(|_| "localhost".to_string()),
        short_cwd
    );

    let input_buffer = app.embedded_terminal.get_input_buffer();
    let cursor = if app.embedded_terminal.is_search_mode() {
        app.embedded_terminal.get_search_buffer()
    } else {
        input_buffer.clone()
    };

    let input_line = vec![Line::from(vec![
        Span::raw(&prompt).style(
            Style::default()
                .fg(app.theme.success)
                .add_modifier(ratatui::style::Modifier::BOLD),
        ),
        Span::raw(&cursor).style(Style::default().fg(app.theme.foreground)),
        Span::raw("█").style(
            Style::default()
                .fg(app.theme.primary)
                .add_modifier(ratatui::style::Modifier::SLOW_BLINK),
        ),
    ])];

    let paragraph = Paragraph::new(input_line)
        .style(
            Style::default()
                .fg(app.theme.foreground)
                .bg(app.theme.background),
        )
        .block(Block::bordered());

    let input_area = Rect::new(inner.x, inner.y, inner.width, 1);
    frame.render_widget(paragraph, input_area);

    if app.embedded_terminal.get_completions().len() > 0 {
        render_completions(frame, app, area);
    }
}

fn render_completions(frame: &mut Frame, app: &App, area: Rect) {
    let completions = app.embedded_terminal.get_completions();
    if completions.is_empty() {
        return;
    }

    let comp_area = Rect::new(
        area.x,
        area.y.saturating_sub(completions.len().min(5) as u16 + 1),
        area.width,
        completions.len().min(5) as u16 + 1,
    );

    let comp_block = Block::bordered()
        .title(" Completions ")
        .border_type(BorderType::Rounded);

    let inner = comp_block.inner(comp_area);
    frame.render_widget(comp_block, comp_area);

    let lines: Vec<Line> = completions
        .iter()
        .take(5)
        .enumerate()
        .map(|(i, comp)| {
            let style = if i == app.embedded_terminal.get_completion_index() {
                app.theme.get_selected_style()
            } else {
                Style::default().fg(app.theme.foreground)
            };
            Line::from(vec![Span::raw(comp).style(style)])
        })
        .collect();

    let paragraph = Paragraph::new(lines)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    frame.render_widget(paragraph, inner);
}

fn parse_ansi(input: &str) -> String {
    let ansi_regex = regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    ansi_regex.replace_all(input, "").to_string()
}
