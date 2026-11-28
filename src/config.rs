use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub fn default_capture_hints() -> Vec<String> {
    vec![
        "L'idée que je viens d'avoir\u{202f}:".to_string(),
        "Mon idée\u{202f}:".to_string(),
        "Je ne dois pas oublier\u{202f}:".to_string(),
        "Pense-bête du moment\u{202f}:".to_string(),
        "À creuser plus tard\u{202f}:".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub quit_on_close: bool,
    pub text_scale: f32,
    /// Show note text in a fixed-width font (Luciole Mono) instead of the
    /// system's proportional reading font.
    pub notes_monospace: bool,
    #[serde(default = "default_capture_hints")]
    pub capture_hints: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            quit_on_close: false,
            text_scale: 1.0,
            notes_monospace: false,
            capture_hints: default_capture_hints(),
        }
    }
}

impl AppConfig {
    pub fn load_or_create(path: &Path) -> Result<Self> {
        if !path.exists() {
            let default = Self::default();
            let raw =
                toml::to_string_pretty(&default).context("failed to encode default config")?;
            fs::write(path, raw).context("failed to create config file")?;
            return Ok(default);
        }

        let raw = fs::read_to_string(path).context("failed to read config file")?;
        let config: Self = toml::from_str(&raw).context("failed to parse config file")?;
        Ok(config)
    }
}
