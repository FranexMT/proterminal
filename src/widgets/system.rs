use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Gauge, Paragraph, Row, Sparkline, Table},
    Frame,
};

use tui_bar_graph::{BarGraph, ColorMode};

use super::common::{create_bar, get_color_for_usage, get_disk_color, truncate_string};
use crate::app::App;
use crate::utils::{format_bytes, format_frequency, format_uptime};

pub fn render_system(frame: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    render_cpu_info(frame, app, left_chunks[0]);
    render_memory_info(frame, app, left_chunks[1]);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
        ])
        .split(chunks[1]);

    render_system_info(frame, app, right_chunks[0]);
    render_battery_info(frame, app, right_chunks[1]);
    render_disk_info(frame, app, right_chunks[2]);
}

pub fn render_cpu(frame: &mut Frame, app: &App, area: Rect) {
    let cpu_per_core = app.monitor.get_cpu_usage_per_core();
    let cpu_freqs = app.monitor.get_cpu_frequency_per_core();
    let cpu_data: Vec<u64> = app.cpu_history.iter().map(|&v| v as u64).collect();
    let cpu_info = app.monitor.get_cpu_info();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let header_block = Block::bordered()
        .title(format!(
            " CPU: {} | {} Cores | {} MHz | {} Threads ",
            cpu_info.name, cpu_info.core_number, cpu_info.frequency, cpu_info.core_number
        ))
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(app.theme.primary));

    frame.render_widget(header_block, chunks[0]);

    let inner = chunks[1];

    if inner.height < 3 {
        return;
    }

    let cpu_values: Vec<f64> = cpu_per_core.iter().map(|c| c.usage as f64).collect();

    let max_usage = cpu_values.iter().fold(0.0f64, |a, &b| a.max(b)).max(1.0);
    let normalized: Vec<f64> = cpu_values.iter().map(|v| v / 100.0 * 100.0).collect();

    let gradient = colorgrad::preset::turbo();

    let bar_area = Rect::new(inner.x, inner.y, inner.width, inner.height.min(12));

    let bar_graph = BarGraph::new(normalized.clone())
        .with_gradient(gradient)
        .with_color_mode(ColorMode::VerticalGradient);

    frame.render_widget(bar_graph, bar_area);

    let table_y = inner.y + bar_area.height + 1;
    if table_y < inner.y + inner.height {
        let table_height = (inner.height - bar_area.height - 2) as usize;

        let rows: Vec<Row> = cpu_per_core
            .iter()
            .enumerate()
            .take(table_height.saturating_sub(1))
            .map(|(i, cpu)| {
                let color = get_color_for_usage(cpu.usage, app);
                let bar = create_bar(cpu.usage, 15, color, app);

                Row::new(vec![
                    ratatui::widgets::Cell::from(format!("Core {}", i)),
                    ratatui::widgets::Cell::from(bar),
                    ratatui::widgets::Cell::from(format!("{:5.1}%", cpu.usage)),
                    ratatui::widgets::Cell::from(format_frequency(
                        cpu_freqs.get(i).copied().unwrap_or(0),
                    )),
                ])
            })
            .collect();

        if !rows.is_empty() {
            let table = Table::new(
                rows,
                [
                    Constraint::Length(8),
                    Constraint::Length(17),
                    Constraint::Length(9),
                    Constraint::Length(12),
                ],
            )
            .column_spacing(1)
            .block(Block::bordered());

            let table_area = Rect::new(inner.x, table_y, inner.width, table_height as u16);
            frame.render_widget(table, table_area);
        }
    }

    if inner.height > 20 && !cpu_data.is_empty() {
        let sparkline_area = Rect::new(
            inner.x,
            inner.y + inner.height.saturating_sub(4),
            inner.width,
            3,
        );

        let sparkline = Sparkline::default()
            .data(&cpu_data)
            .style(Style::default().fg(app.theme.primary))
            .max(100);

        frame.render_widget(sparkline, sparkline_area);
    }
}

pub fn render_cpu_info(frame: &mut Frame, app: &App, area: Rect) {
    let cpu_usage = app.monitor.get_cpu_usage();
    let cpu_name = app.monitor.get_cpu_name();
    let cpu_cores = app.monitor.get_cpu_core_count();
    let cpu_freq = app.monitor.get_cpu_frequency();

    let cpu_data: Vec<u64> = app.cpu_history.iter().map(|&v| v as u64).collect();

    let block = Block::bordered()
        .title(format!(" CPU: {:.1}% ", cpu_usage))
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(get_color_for_usage(cpu_usage, app)));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(get_color_for_usage(cpu_usage, app)))
        .ratio(cpu_usage as f64 / 100.0)
        .label(format!(" {:.1}% ", cpu_usage));

    let gauge_area = Rect::new(inner.x, inner.y, inner.width.min(40), 1);
    frame.render_widget(gauge, gauge_area);

    let info_text = vec![
        Line::from(vec![
            Span::raw(" CPU: "),
            Span::raw(truncate_string(&cpu_name, 25)),
        ]),
        Line::from(vec![
            Span::raw(" Cores: "),
            Span::raw(format!("{}", cpu_cores)),
            Span::raw(" | Freq: "),
            Span::raw(format_frequency(cpu_freq)),
        ]),
    ];

    let info_y = inner.y + 2;
    let info_area = Rect::new(inner.x, info_y, inner.width, 4);
    let info_paragraph = Paragraph::new(info_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    if info_area.height > 0 {
        frame.render_widget(info_paragraph, info_area);
    }

    if inner.height > 8 && !cpu_data.is_empty() {
        let sparkline_area = Rect::new(
            inner.x,
            inner.y + inner.height.saturating_sub(3),
            inner.width,
            2,
        );

        let sparkline = Sparkline::default()
            .data(&cpu_data)
            .style(Style::default().fg(app.theme.primary))
            .max(100);

        frame.render_widget(sparkline, sparkline_area);
    }
}

pub fn render_memory_info(frame: &mut Frame, app: &App, area: Rect) {
    let mem_info = app.monitor.get_memory_info();
    let memory_data: Vec<u64> = app.memory_history.iter().map(|&v| v as u64).collect();

    let used_gb = mem_info.used as f64 / 1_073_741_824.0;
    let total_gb = mem_info.total as f64 / 1_073_741_824.0;
    let free_gb = mem_info.free as f64 / 1_073_741_824.0;
    let available_gb = (mem_info.free + mem_info.swap_total.saturating_sub(mem_info.swap_used))
        as f64
        / 1_073_741_824.0;

    let swap_used_gb = mem_info.swap_used as f64 / 1_073_741_824.0;
    let swap_total_gb = mem_info.swap_total as f64 / 1_073_741_824.0;
    let swap_percent = if swap_total_gb > 0.0 {
        (swap_used_gb / swap_total_gb * 100.0)
    } else {
        0.0
    };

    let block = Block::bordered()
        .title(format!(
            " Memory: {:.1}% ({:.1}GB / {:.1}GB) ",
            mem_info.usage_percent, used_gb, total_gb
        ))
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(get_color_for_usage(mem_info.usage_percent, app)));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(get_color_for_usage(mem_info.usage_percent, app)))
        .ratio(mem_info.usage_percent as f64 / 100.0)
        .label(format!(" {:.1}% ", mem_info.usage_percent));

    let gauge_area = Rect::new(inner.x, inner.y, inner.width.min(40), 1);
    frame.render_widget(gauge, gauge_area);

    let info_text = vec![
        Line::from(vec![
            Span::raw(" Physical RAM: "),
            Span::raw(format!(
                "{} used | {} free | {} available",
                format_bytes(mem_info.used),
                format_bytes(mem_info.free),
                format_bytes(
                    mem_info.free + mem_info.swap_total.saturating_sub(mem_info.swap_used)
                )
            )),
        ]),
        Line::from(vec![
            Span::raw(" Usage: "),
            Span::raw(format!(
                "{:.1}GB / {:.1}GB ({:.1}%)",
                used_gb, total_gb, mem_info.usage_percent
            )),
            Span::raw(" | Available: "),
            Span::raw(format!(
                "{:.1}GB ({:.1}%)",
                available_gb,
                100.0 - mem_info.usage_percent
            )),
        ]),
        Line::from(vec![
            Span::raw(" Swap: "),
            Span::raw(format!(
                "{} / {} ({:.1}%)",
                format_bytes(mem_info.swap_used),
                format_bytes(mem_info.swap_total),
                swap_percent
            )),
        ]),
    ];

    let info_y = inner.y + 2;
    let info_area = Rect::new(inner.x, info_y, inner.width, 5);
    let info_paragraph = Paragraph::new(info_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    if info_area.height > 0 {
        frame.render_widget(info_paragraph, info_area);
    }

    if inner.height > 10 && !memory_data.is_empty() {
        let sparkline_area = Rect::new(
            inner.x,
            inner.y + inner.height.saturating_sub(3),
            inner.width,
            2,
        );

        let sparkline = Sparkline::default()
            .data(&memory_data)
            .style(Style::default().fg(app.theme.accent))
            .max(100);

        frame.render_widget(sparkline, sparkline_area);
    }
}

pub fn render_system_info(frame: &mut Frame, app: &App, area: Rect) {
    let hostname = app.monitor.get_hostname();
    let os_name = app.monitor.get_os_name();
    let os_version = app.monitor.get_os_version();
    let kernel = app.monitor.get_kernel_version();
    let uptime = app.monitor.get_system_uptime();
    let (load1, load5, load15) = app.monitor.get_load_average();
    let processes = app.monitor.get_process_count();
    let users = app.monitor.get_user_count();
    let cpu_info = app.monitor.get_cpu_info();

    let block = Block::bordered()
        .title(" System Information ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let load_indicator = |load: f64| -> Span<'static> {
        if load < 0.5 {
            Span::raw("●").style(Style::default().fg(app.theme.success))
        } else if load < 1.0 {
            Span::raw("●").style(Style::default().fg(app.theme.warning))
        } else {
            Span::raw("●").style(Style::default().fg(app.theme.error))
        }
    };

    let info_text = vec![
        Line::from(vec![
            Span::raw(" Hostname: "),
            Span::raw(&hostname).style(Style::default().fg(app.theme.primary)),
            Span::raw(" | Users: "),
            Span::raw(format!("{}", users)),
        ]),
        Line::from(vec![
            Span::raw(" OS: "),
            Span::raw(format!("{} {}", os_name, os_version)),
            Span::raw(" | Processes: "),
            Span::raw(format!("{}", processes)),
        ]),
        Line::from(vec![
            Span::raw(" Kernel: "),
            Span::raw(truncate_string(&kernel, 40)),
        ]),
        Line::from(vec![
            Span::raw(" CPU: "),
            Span::raw(truncate_string(&cpu_info.name, 30)),
        ]),
        Line::from(vec![
            Span::raw(" Load Avg: "),
            load_indicator(load1),
            Span::raw(format!(" {:.2}", load1)),
            Span::raw(" | "),
            load_indicator(load5),
            Span::raw(format!(" {:.2}", load5)),
            Span::raw(" | "),
            load_indicator(load15),
            Span::raw(format!(" {:.2}", load15)),
        ]),
        Line::from(vec![
            Span::raw(" Uptime: "),
            Span::raw(format_uptime(uptime)),
        ]),
    ];

    let paragraph = Paragraph::new(info_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    if inner.height > 0 {
        frame.render_widget(paragraph, inner);
    }
}

pub fn render_disk_info(frame: &mut Frame, app: &App, area: Rect) {
    let disks = app.monitor.get_disks();

    let total_space: u64 = disks.iter().map(|d| d.total).sum();
    let total_available: u64 = disks.iter().map(|d| d.available).sum();
    let total_used = total_space.saturating_sub(total_available);
    let overall_percent = if total_space > 0 {
        (total_used as f64 / total_space as f64 * 100.0)
    } else {
        0.0
    };

    let block = Block::bordered()
        .title(format!(
            " Disk Usage (Total: {} used / {}) ",
            format_bytes(total_used),
            format_bytes(total_space)
        ))
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows: Vec<Row> = disks
        .iter()
        .take(inner.height as usize - 2)
        .map(|disk| {
            let color = get_disk_color(disk.usage_percent, app);
            let bar = create_bar(disk.usage_percent, 12, color, app);

            Row::new(vec![
                ratatui::widgets::Cell::from(truncate_string(&disk.mount_point, 10)),
                ratatui::widgets::Cell::from(bar),
                ratatui::widgets::Cell::from(format!("{:4.0}%", disk.usage_percent)),
                ratatui::widgets::Cell::from(truncate_string(&disk.fs_type, 6)),
                ratatui::widgets::Cell::from(format_bytes(disk.available)),
            ])
        })
        .collect();

    if !rows.is_empty() {
        let table = Table::new(
            rows,
            [
                Constraint::Length(12),
                Constraint::Length(14),
                Constraint::Length(8),
                Constraint::Length(8),
                Constraint::Length(12),
            ],
        )
        .column_spacing(1)
        .block(Block::bordered());

        frame.render_widget(table, inner);
    }
}

pub fn render_battery_info(frame: &mut Frame, app: &App, area: Rect) {
    let battery_info = app.monitor.get_battery_info();

    let block = Block::bordered()
        .title(" Battery ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 {
        return;
    }

    if let Some((percentage, is_charging)) = battery_info {
        let title = if is_charging {
            format!(" Battery: {}% (Charging) ", percentage)
        } else {
            format!(" Battery: {}% ", percentage)
        };

        let gauge_block = Block::bordered()
            .title(title)
            .border_type(BorderType::Rounded)
            .style(Style::default().fg(if percentage < 20 {
                app.theme.error
            } else if percentage < 50 {
                app.theme.warning
            } else {
                app.theme.success
            }));

        let gauge_inner = gauge_block.inner(inner);
        frame.render_widget(gauge_block, inner);

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(if percentage < 20 {
                app.theme.error
            } else if percentage < 50 {
                app.theme.warning
            } else {
                app.theme.success
            }))
            .ratio(percentage as f64 / 100.0)
            .label(format!(" {}% ", percentage));

        let gauge_area = Rect::new(gauge_inner.x, gauge_inner.y, gauge_inner.width.min(40), 1);
        frame.render_widget(gauge, gauge_area);
    } else {
        let no_battery_text = vec![Line::from(" No battery detected ")];
        let paragraph = Paragraph::new(no_battery_text)
            .style(Style::default().fg(app.theme.foreground))
            .alignment(ratatui::layout::Alignment::Center);

        if inner.height > 0 {
            frame.render_widget(paragraph, inner);
        }
    }
}
