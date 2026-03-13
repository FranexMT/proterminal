use ratatui::style::{Color, Style};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeName {
    Default,
    Nord,
    Dracula,
    Gruvbox,
    Monokai,
    Catppuccin,
}

impl fmt::Display for ThemeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThemeName::Default => write!(f, "Default"),
            ThemeName::Nord => write!(f, "Nord"),
            ThemeName::Dracula => write!(f, "Dracula"),
            ThemeName::Gruvbox => write!(f, "Gruvbox"),
            ThemeName::Monokai => write!(f, "Monokai"),
            ThemeName::Catppuccin => write!(f, "Catppuccin"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: ThemeName,
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub border: Color,
    pub border_focused: Color,
    pub title: Color,
    pub selected: Color,
    pub scrollbar: Color,
}

impl Theme {
    pub fn default() -> Self {
        Self {
            name: ThemeName::Default,
            background: Color::Rgb(30, 30, 46),
            foreground: Color::Rgb(205, 209, 228),
            primary: Color::Rgb(137, 180, 250),
            secondary: Color::Rgb(166, 173, 200),
            accent: Color::Rgb(203, 166, 247),
            error: Color::Rgb(243, 139, 168),
            warning: Color::Rgb(249, 226, 175),
            success: Color::Rgb(166, 227, 161),
            border: Color::Rgb(108, 112, 134),
            border_focused: Color::Rgb(137, 180, 250),
            title: Color::Rgb(137, 180, 250),
            selected: Color::Rgb(30, 30, 46),
            scrollbar: Color::Rgb(108, 112, 134),
        }
    }

    pub fn nord() -> Self {
        Self {
            name: ThemeName::Nord,
            background: Color::Rgb(46, 52, 64),
            foreground: Color::Rgb(216, 222, 233),
            primary: Color::Rgb(136, 192, 208),
            secondary: Color::Rgb(129, 161, 193),
            accent: Color::Rgb(163, 190, 140),
            error: Color::Rgb(191, 97, 106),
            warning: Color::Rgb(235, 203, 139),
            success: Color::Rgb(163, 190, 140),
            border: Color::Rgb(76, 86, 106),
            border_focused: Color::Rgb(136, 192, 208),
            title: Color::Rgb(136, 192, 208),
            selected: Color::Rgb(67, 80, 98),
            scrollbar: Color::Rgb(76, 86, 106),
        }
    }

    pub fn dracula() -> Self {
        Self {
            name: ThemeName::Dracula,
            background: Color::Rgb(40, 42, 54),
            foreground: Color::Rgb(248, 248, 242),
            primary: Color::Rgb(189, 147, 249),
            secondary: Color::Rgb(139, 233, 253),
            accent: Color::Rgb(255, 121, 198),
            error: Color::Rgb(255, 85, 85),
            warning: Color::Rgb(241, 250, 140),
            success: Color::Rgb(80, 250, 123),
            border: Color::Rgb(68, 71, 90),
            border_focused: Color::Rgb(189, 147, 249),
            title: Color::Rgb(189, 147, 249),
            selected: Color::Rgb(68, 71, 90),
            scrollbar: Color::Rgb(68, 71, 90),
        }
    }

    pub fn gruvbox() -> Self {
        Self {
            name: ThemeName::Gruvbox,
            background: Color::Rgb(40, 40, 40),
            foreground: Color::Rgb(235, 219, 178),
            primary: Color::Rgb(131, 165, 142),
            secondary: Color::Rgb(204, 194, 166),
            accent: Color::Rgb(211, 134, 155),
            error: Color::Rgb(204, 105, 105),
            warning: Color::Rgb(214, 158, 46),
            success: Color::Rgb(152, 151, 26),
            border: Color::Rgb(80, 80, 80),
            border_focused: Color::Rgb(131, 165, 142),
            title: Color::Rgb(131, 165, 142),
            selected: Color::Rgb(60, 50, 50),
            scrollbar: Color::Rgb(80, 80, 80),
        }
    }

    pub fn monokai() -> Self {
        Self {
            name: ThemeName::Monokai,
            background: Color::Rgb(39, 40, 34),
            foreground: Color::Rgb(249, 238, 228),
            primary: Color::Rgb(249, 38, 114),
            secondary: Color::Rgb(166, 226, 46),
            accent: Color::Rgb(102, 217, 239),
            error: Color::Rgb(249, 38, 114),
            warning: Color::Rgb(253, 151, 31),
            success: Color::Rgb(166, 226, 46),
            border: Color::Rgb(60, 60, 50),
            border_focused: Color::Rgb(249, 38, 114),
            title: Color::Rgb(249, 38, 114),
            selected: Color::Rgb(60, 60, 50),
            scrollbar: Color::Rgb(60, 60, 50),
        }
    }

    pub fn catppuccin() -> Self {
        Self::default()
    }

    pub fn get_all() -> Vec<Theme> {
        vec![
            Self::default(),
            Self::nord(),
            Self::dracula(),
            Self::gruvbox(),
            Self::monokai(),
            Self::catppuccin(),
        ]
    }

    pub fn get_style(&self) -> Style {
        Style::default().fg(self.foreground).bg(self.background)
    }

    pub fn get_title_style(&self) -> Style {
        Style::default().fg(self.title)
    }

    pub fn get_border_style(&self) -> Style {
        Style::default().fg(self.border)
    }

    pub fn get_focused_border_style(&self) -> Style {
        Style::default().fg(self.border_focused)
    }

    pub fn get_selected_style(&self) -> Style {
        Style::default().fg(self.foreground).bg(self.selected)
    }

    pub fn get_primary_style(&self) -> Style {
        Style::default().fg(self.primary)
    }

    pub fn get_secondary_style(&self) -> Style {
        Style::default().fg(self.secondary)
    }

    pub fn get_accent_style(&self) -> Style {
        Style::default().fg(self.accent)
    }

    pub fn get_error_style(&self) -> Style {
        Style::default().fg(self.error)
    }

    pub fn get_warning_style(&self) -> Style {
        Style::default().fg(self.warning)
    }

    pub fn get_success_style(&self) -> Style {
        Style::default().fg(self.success)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::default()
    }
}
