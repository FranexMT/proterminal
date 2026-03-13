use std::fmt;

pub fn format_number(n: u64) -> String {
    let n = n as f64;
    if n >= 1_000_000.0 {
        format!("{:.2}M", n / 1_000_000.0)
    } else if n >= 1_000.0 {
        format!("{:.2}K", n / 1_000.0)
    } else {
        format!("{:.0}", n)
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

pub fn format_bytes_per_sec(bytes: u64) -> String {
    format!("{}/s", format_bytes(bytes))
}

pub fn format_percentage(value: f32) -> String {
    format!("{:.1}%", value)
}

pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

pub fn format_frequency(mhz: u64) -> String {
    if mhz >= 1000 {
        format!("{:.2} GHz", mhz as f64 / 1000.0)
    } else {
        format!("{} MHz", mhz)
    }
}

pub struct ProgressBar {
    width: usize,
    filled: String,
    empty: String,
}

impl ProgressBar {
    pub fn new(width: usize) -> Self {
        Self {
            width,
            filled: "█".to_string(),
            empty: "░".to_string(),
        }
    }

    pub fn render(&self, percentage: f32) -> String {
        let filled_count = ((percentage / 100.0) * self.width as f32) as usize;
        let filled_count = filled_count.min(self.width);
        let empty_count = self.width - filled_count;

        format!(
            "{}{}",
            self.filled.repeat(filled_count),
            self.empty.repeat(empty_count)
        )
    }

    pub fn render_with_text(&self, percentage: f32, _text: &str) -> String {
        let bar = self.render(percentage);
        format!("{} {:.1}%", bar, percentage)
    }
}

impl fmt::Display for ProgressBar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.render(0.0))
    }
}

pub fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

pub fn center_string(s: &str, width: usize) -> String {
    if s.len() >= width {
        s[..width].to_string()
    } else {
        let padding = (width - s.len()) / 2;
        format!("{}{}", " ".repeat(padding), s)
    }
}

pub fn get_cpu_bar_color(usage: f32) -> &'static str {
    if usage >= 80.0 {
        "error"
    } else if usage >= 60.0 {
        "warning"
    } else if usage >= 40.0 {
        "secondary"
    } else {
        "success"
    }
}

pub fn get_memory_bar_color(usage: f32) -> &'static str {
    if usage >= 90.0 {
        "error"
    } else if usage >= 70.0 {
        "warning"
    } else if usage >= 50.0 {
        "secondary"
    } else {
        "success"
    }
}

pub fn get_disk_bar_color(usage: f32) -> &'static str {
    if usage >= 95.0 {
        "error"
    } else if usage >= 85.0 {
        "warning"
    } else if usage >= 70.0 {
        "secondary"
    } else {
        "success"
    }
}
