pub mod common;
pub mod network;
pub mod processes;
pub mod system;
pub mod terminal;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Tabs},
    Frame,
};

use crate::app::App;
use crate::theme::Theme;

pub fn render_app(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(frame.area());

    render_tabs(frame, app, chunks[0]);

    if app.show_help {
        render_help_panel(frame, app, chunks[1]);
    } else if app.show_settings {
        render_settings_panel(frame, app, chunks[1]);
    } else {
        match app.current_tab {
            0 => system::render_system(frame, app, chunks[1]),
            1 => system::render_cpu(frame, app, chunks[1]),
            2 => processes::render_processes(frame, app, chunks[1]),
            3 => network::render_network(frame, app, chunks[1]),
            4 => terminal::render_terminal(frame, app, chunks[1]),
            _ => {}
        }
    }

    render_status_bar(frame, app, chunks[2]);
}

fn render_tabs(frame: &mut Frame, app: &App, area: Rect) {
    let titles = vec![
        "[1] System",
        "[2] CPU",
        "[3] Procs",
        "[4] Network",
        "[5] Terminal",
    ];

    let tabs = Tabs::new(titles)
        .block(
            Block::bordered()
                .title(" Terminal Pro v1.0 ")
                .border_type(BorderType::Rounded),
        )
        .highlight_style(
            Style::default()
                .fg(app.theme.primary)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )
        .select(if app.show_help {
            5
        } else if app.show_settings {
            6
        } else {
            app.current_tab
        });

    frame.render_widget(tabs, area);
}

fn render_help_panel(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .title(" Help / Shortcuts ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let help_text = vec![
        Line::from(vec![
            Span::raw(" General: "),
            Span::raw("q").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Quit | "),
            Span::raw("Tab").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Next | "),
            Span::raw("?").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Help "),
        ]),
        Line::from(vec![
            Span::raw(" Tabs: "),
            Span::raw("1").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - System | "),
            Span::raw("2").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - CPU | "),
            Span::raw("3").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Procs | "),
            Span::raw("4").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Network | "),
            Span::raw("5").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Terminal "),
        ]),
        Line::from(vec![
            Span::raw(" Processes: "),
            Span::raw("↑↓").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Navigate | "),
            Span::raw("k").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Kill | "),
            Span::raw("PgUp/Dn").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Jump | "),
            Span::raw("/").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Search "),
        ]),
        Line::from(vec![
            Span::raw(" Terminal: "),
            Span::raw("Enter").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Start | "),
            Span::raw("Esc").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Exit | "),
            Span::raw("Tab").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Autocomplete "),
        ]),
        Line::from(vec![
            Span::raw("         "),
            Span::raw("↑↓").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - History | "),
            Span::raw("Ctrl+R").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Search "),
        ]),
        Line::from(vec![
            Span::raw(" Themes: "),
            Span::raw("]").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Next | "),
            Span::raw("[").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Prev "),
            Span::raw(format!("({:?})", app.theme.name))
                .style(Style::default().fg(app.theme.accent)),
        ]),
        Line::from(vec![
            Span::raw(" Other: "),
            Span::raw("r").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Refresh | "),
            Span::raw("s").style(Style::default().fg(app.theme.primary)),
            Span::raw(" - Settings "),
        ]),
    ];

    let paragraph = Paragraph::new(help_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    if inner.height > 0 {
        frame.render_widget(paragraph, inner);
    }
}

fn render_settings_panel(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .title(" Settings ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let themes = Theme::get_all();
    let current_theme = &app.theme;

    let settings_text = vec![
        Line::from(vec![
            Span::raw(" Theme: "),
            Span::raw(format!("{:?}", current_theme.name))
                .style(Style::default().fg(app.theme.primary)),
        ]),
        Line::from(vec![
            Span::raw(" Available: "),
            Span::raw(
                themes
                    .iter()
                    .map(|t| format!("{:?}", t.name))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        ]),
        Line::from(vec![
            Span::raw(" Refresh Rate: "),
            Span::raw(format!("{}ms", app.time_interval)),
        ]),
        Line::from(vec![Span::raw(" Processes shown: "), Span::raw("30")]),
        Line::from(""),
        Line::from(vec![
            Span::raw(" Change theme with "),
            Span::raw("]").style(Style::default().fg(app.theme.primary)),
            Span::raw(" / "),
            Span::raw("[").style(Style::default().fg(app.theme.primary)),
        ]),
    ];

    let paragraph = Paragraph::new(settings_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    if inner.height > 0 {
        frame.render_widget(paragraph, inner);
    }
}

fn render_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let cpu = app.monitor.get_cpu_usage();
    let mem = app.monitor.get_memory_usage();
    let procs = app.monitor.get_process_count();

    let mode = if app.is_in_terminal_mode {
        if app.embedded_terminal.is_search_mode() {
            "SEARCH"
        } else {
            "TERM"
        }
    } else {
        "NORM"
    };

    let status = format!(
        " CPU: {:4.1}% | MEM: {:4.1}% | Procs: {} | Mode: {} | {} | q:Quit ?:Help",
        cpu,
        mem,
        procs,
        mode,
        format!("{:?}", app.theme.name)
    );

    let status_text = Span::raw(status).style(
        Style::default()
            .fg(app.theme.foreground)
            .bg(app.theme.background),
    );
    let paragraph = Paragraph::new(Line::from(status_text))
        .style(Style::default().bg(app.theme.border))
        .block(Block::bordered());

    frame.render_widget(paragraph, area);
}
