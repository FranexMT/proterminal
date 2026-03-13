use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Cell, Chart, Dataset, Paragraph, Row, Table},
    Frame,
};

use tui_bar_graph::{BarGraph, ColorMode};

use super::common::truncate_string;
use crate::app::App;
use crate::utils::{format_bytes, format_bytes_per_sec, format_number};

pub fn render_network(frame: &mut Frame, app: &mut App, area: Rect) {
    let (current_rx, current_tx) = app.monitor.get_network_stats();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(20),
        ])
        .split(area);

    render_network_graph(frame, app, current_rx, current_tx, chunks[0]);
    render_network_bars(frame, app, chunks[1]);
    render_network_stats(frame, app, current_rx, current_tx, chunks[2]);
    render_network_interfaces(frame, app, chunks[3]);
}

pub fn render_network_graph(
    frame: &mut Frame,
    app: &App,
    current_rx: u64,
    current_tx: u64,
    area: Rect,
) {
    let rx_data: Vec<(f64, f64)> = app
        .network_history
        .iter()
        .enumerate()
        .map(|(i, (rx, _))| {
            let rx_mb = *rx as f64 / 1_000_000.0;
            (i as f64, rx_mb)
        })
        .collect();

    let tx_data: Vec<(f64, f64)> = app
        .network_history
        .iter()
        .enumerate()
        .map(|(i, (_, tx))| {
            let tx_mb = *tx as f64 / 1_000_000.0;
            (i as f64, tx_mb)
        })
        .collect();

    let rx_mb = current_rx as f64 / 1_000_000.0;
    let tx_mb = current_tx as f64 / 1_000_000.0;

    let block = Block::bordered()
        .title(format!(
            " Network Traffic ↓ {:.2} MB/s | ↑ {:.2} MB/s ",
            rx_mb, tx_mb
        ))
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 || rx_data.is_empty() {
        return;
    }

    let max_y = rx_data
        .iter()
        .chain(tx_data.iter())
        .map(|(_, y)| *y)
        .fold(0.0_f64, |a, b| a.max(b))
        .max(1.0);

    let datasets = vec![
        Dataset::default()
            .name("Download")
            .data(&rx_data)
            .style(Style::default().fg(app.theme.success)),
        Dataset::default()
            .name("Upload")
            .data(&tx_data)
            .style(Style::default().fg(app.theme.primary)),
    ];

    let chart = Chart::new(datasets)
        .x_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, 60.0])
                .labels(vec![Span::raw("60s"), Span::raw("30s"), Span::raw("now")]),
        )
        .y_axis(
            ratatui::widgets::Axis::default()
                .bounds([0.0, max_y])
                .labels(vec![
                    Span::raw("0"),
                    Span::raw(format!("{:.1}MB", max_y / 2.0)),
                    Span::raw(format!("{:.1}MB", max_y)),
                ]),
        )
        .block(Block::bordered());

    frame.render_widget(chart, inner);
}

pub fn render_network_bars(frame: &mut Frame, app: &App, area: Rect) {
    let interfaces = app.monitor.get_network_interfaces_detail();

    let rx_values: Vec<f64> = interfaces
        .iter()
        .take(8)
        .map(|i| i.received as f64 / 1_000_000.0)
        .collect();
    let tx_values: Vec<f64> = interfaces
        .iter()
        .take(8)
        .map(|i| i.transmitted as f64 / 1_000_000.0)
        .collect();

    let max_total: f64 = rx_values
        .iter()
        .zip(tx_values.iter())
        .map(|(r, t)| r + t)
        .fold(0.0f64, |a, b| a.max(b))
        .max(1.0);
    let normalized: Vec<f64> = rx_values
        .iter()
        .zip(tx_values.iter())
        .map(|(r, t)| (r + t) / max_total * 100.0)
        .collect();

    let block = Block::bordered()
        .title(" Interface Traffic (Total: RX + TX) ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 || normalized.is_empty() {
        return;
    }

    let gradient = colorgrad::preset::turbo();

    let bar_graph = BarGraph::new(normalized)
        .with_gradient(gradient)
        .with_color_mode(ColorMode::VerticalGradient);

    frame.render_widget(bar_graph, inner);
}

pub fn render_network_stats(frame: &mut Frame, app: &App, rx: u64, tx: u64, area: Rect) {
    let (total_rx, total_tx) = (
        app.monitor.get_total_network_received(),
        app.monitor.get_total_network_transmitted(),
    );
    let (packets_rx, packets_tx) = app.monitor.get_total_packets();

    let total = total_rx + total_tx;
    let rx_percent = if total > 0 {
        total_rx as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    let tx_percent = if total > 0 {
        total_tx as f64 / total as f64 * 100.0
    } else {
        0.0
    };

    let block = Block::bordered()
        .title(" Network Statistics ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let info_text = vec![
        Line::from(vec![
            Span::raw(" ↓ Download: "),
            Span::raw(format_bytes_per_sec(rx)).style(Style::default().fg(app.theme.success)),
            Span::raw(" | ↑ Upload: "),
            Span::raw(format_bytes_per_sec(tx)).style(Style::default().fg(app.theme.primary)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw(" Total RX: "),
            Span::raw(format_bytes(total_rx)).style(Style::default().fg(app.theme.success)),
            Span::raw(" ("),
            Span::raw(format!("{:.1}%", rx_percent)),
            Span::raw(")"),
            Span::raw(" | TX: "),
            Span::raw(format_bytes(total_tx)).style(Style::default().fg(app.theme.primary)),
            Span::raw(" ("),
            Span::raw(format!("{:.1}%", tx_percent)),
            Span::raw(")"),
        ]),
        Line::from(vec![
            Span::raw(" Total: "),
            Span::raw(format_bytes(total)).style(Style::default().fg(app.theme.accent)),
        ]),
        Line::from(vec![
            Span::raw(" Packets:  "),
            Span::raw(format_number(packets_rx)).style(Style::default().fg(app.theme.foreground)),
            Span::raw(" rx | "),
            Span::raw(format_number(packets_tx)).style(Style::default().fg(app.theme.foreground)),
            Span::raw(" tx"),
        ]),
    ];

    let paragraph = Paragraph::new(info_text)
        .style(Style::default().fg(app.theme.foreground))
        .block(Block::bordered());

    if inner.height > 0 {
        frame.render_widget(paragraph, inner);
    }
}

pub fn render_network_interfaces(frame: &mut Frame, app: &App, area: Rect) {
    let interfaces = app.monitor.get_network_interfaces_detail();

    let block = Block::bordered()
        .title(" Network Interfaces ")
        .border_type(BorderType::Rounded);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows: Vec<Row> = interfaces
        .iter()
        .take(inner.height as usize - 2)
        .map(|iface| {
            Row::new(vec![
                Cell::from(truncate_string(&iface.name, 12)),
                Cell::from(format!("↓ {}", format_bytes(iface.received))),
                Cell::from(format!("↑ {}", format_bytes(iface.transmitted))),
                Cell::from(format!("{}p", format_number(iface.packets_received))),
            ])
        })
        .collect();

    if !rows.is_empty() {
        let table = Table::new(
            rows,
            [
                Constraint::Length(14),
                Constraint::Length(18),
                Constraint::Length(18),
                Constraint::Length(14),
            ],
        )
        .column_spacing(1)
        .block(Block::bordered());

        frame.render_widget(table, inner);
    }
}
