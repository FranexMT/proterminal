use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub theme_name: String,
    pub refresh_rate_ms: u64,
    pub show_help_on_start: bool,
    pub process_count: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme_name: "Nord".to_string(),
            refresh_rate_ms: 1000,
            show_help_on_start: false,
            process_count: 30,
        }
    }
}

impl AppConfig {
    fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "terminal-pro", "TerminalPro")
            .map(|dirs| dirs.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::config_path() {
            if path.exists() {
                if let Ok(contents) = fs::read_to_string(&path) {
                    if let Ok(config) = serde_json::from_str(&contents) {
                        return config;
                    }
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }

            let contents = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;

            fs::write(&path, contents).map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Could not determine config path".to_string())
        }
    }
}
