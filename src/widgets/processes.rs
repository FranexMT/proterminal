use ratatui::{
    layout::{Constraint, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Cell, Paragraph, Row, Table},
    Frame,
};

use super::common::truncate_string;
use crate::app::App;
use crate::utils::format_bytes;

pub fn render_processes(frame: &mut Frame, app: &App, area: Rect) {
    let processes = app.monitor.get_processes_sorted_by_cpu();
    let process_count = app.monitor.get_process_count();
    let cpu_usage = app.monitor.get_cpu_usage();
    let mem_usage = app.monitor.get_memory_usage();

    let title = if app.process_search.is_empty() {
        format!(
            " Processes (Total: {} | CPU: {:.1}% | MEM: {:.1}%) ",
            process_count, cpu_usage, mem_usage
        )
    } else {
        format!(
            " Search: '{}' ({} results) ",
            app.process_search,
            processes.len()
        )
    };

    let block = Block::bordered()
        .title(title)
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let filtered_processes: Vec<_> = if app.process_search.is_empty() {
        processes
    } else {
        let search_lower = app.process_search.to_lowercase();
        processes
            .into_iter()
            .filter(|p| {
                p.name.to_lowercase().contains(&search_lower)
                    || p.pid.to_string().contains(&search_lower)
            })
            .collect()
    };

    let display_count = (inner.height as usize - 2).min(30);

    let get_status_color = |status: &str, theme: &crate::theme::Theme| -> Style {
        match status {
            "Run" | "Running" | "run" => Style::default().fg(theme.success),
            "Sleep" | "sleep" | "S" => Style::default().fg(theme.foreground),
            "Stop" | "stop" | "T" => Style::default().fg(theme.warning),
            "Zombie" | "zombie" | "Z" => Style::default().fg(theme.error),
            _ => Style::default().fg(theme.foreground),
        }
    };

    let rows: Vec<Row> = filtered_processes
        .iter()
        .take(display_count)
        .enumerate()
        .map(|(i, proc)| {
            let is_selected = i == app.selected_process_index;
            let style = if is_selected {
                app.theme.get_selected_style()
            } else {
                Style::default().fg(app.theme.foreground)
            };

            let status_style = if is_selected {
                app.theme.get_selected_style()
            } else {
                get_status_color(&proc.status, &app.theme)
            };

            let cpu_color = if proc.cpu_usage > 50.0 {
                app.theme.error
            } else if proc.cpu_usage > 25.0 {
                app.theme.warning
            } else {
                app.theme.foreground
            };

            let mem_color = if proc.memory > 1_000_000_000 {
                app.theme.error
            } else if proc.memory > 500_000_000 {
                app.theme.warning
            } else {
                app.theme.foreground
            };

            Row::new(vec![
                Cell::from(format!("{}", proc.pid)),
                Cell::from(truncate_string(&proc.name, 20)),
                Cell::from(format!("{:5.1}%", proc.cpu_usage))
                    .style(Style::default().fg(cpu_color)),
                Cell::from(format_bytes(proc.memory)).style(Style::default().fg(mem_color)),
                Cell::from(truncate_string(&proc.status, 8)).style(status_style),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(7),
            Constraint::Length(22),
            Constraint::Length(9),
            Constraint::Length(12),
            Constraint::Length(8),
        ],
    )
    .column_spacing(1)
    .block(Block::bordered());

    frame.render_widget(table, inner);

    let hint_text = if app.process_search.is_empty() {
        "↑↓ Navigate | k Kill | / Search | PgUp/Dn | Home/End"
    } else {
        "Esc Clear | / New Search"
    };

    let hint_line = vec![Line::from(vec![Span::raw(hint_text)])];

    let hint_area = Rect::new(inner.x, inner.y + inner.height - 1, inner.width, 1);
    let hint = Paragraph::new(hint_line)
        .style(Style::default().fg(app.theme.secondary))
        .block(Block::bordered());
    frame.render_widget(hint, hint_area);
}
