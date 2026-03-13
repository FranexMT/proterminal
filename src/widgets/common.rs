use ratatui::{style::Color, style::Style};

use crate::app::App;

pub fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else if max_len > 3 {
        format!("{}...", &s[..max_len - 3])
    } else {
        s.to_string()
    }
}

pub fn get_color_for_usage(usage: f32, app: &App) -> Color {
    if usage >= 90.0 {
        app.theme.error
    } else if usage >= 70.0 {
        app.theme.warning
    } else if usage >= 50.0 {
        app.theme.secondary
    } else {
        app.theme.success
    }
}

pub fn get_disk_color(usage: f32, app: &App) -> Color {
    if usage >= 95.0 {
        app.theme.error
    } else if usage >= 85.0 {
        app.theme.warning
    } else if usage >= 70.0 {
        app.theme.secondary
    } else {
        app.theme.success
    }
}

pub fn color_to_rgb_simple(color: Color) -> (u8, u8, u8) {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Indexed(i) => match i {
            1 => (127, 0, 0),
            2 => (0, 127, 0),
            3 => (127, 127, 0),
            4 => (0, 0, 127),
            5 => (127, 0, 127),
            6 => (0, 127, 127),
            7 => (203, 166, 247),
            _ => (205, 209, 228),
        },
        _ => (205, 209, 228),
    }
}

pub fn create_bar(percentage: f32, width: usize, color: Color, app: &App) -> String {
    let filled = ((percentage / 100.0) * width as f32) as usize;
    let filled = filled.min(width);
    let empty = width - filled;

    let rgb = color_to_rgb_simple(color);
    format!(
        "\x1b[38;2;{};{};{}m{}{}",
        rgb.0,
        rgb.1,
        rgb.2,
        "█".repeat(filled),
        "░".repeat(empty)
    )
}
