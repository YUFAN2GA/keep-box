use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use config::{Config, File, FileFormat};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontendConfig {
    pub frontend: FrontendSettings,
    pub auth: AuthSettings,
    pub display: DisplaySettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontendSettings {
    #[serde(default = "default_preserve_filename")]
    pub preserve_original_filename: bool,
    #[serde(default = "default_show_groups")]
    pub show_file_groups_by_date: bool,
    #[serde(default = "default_enable_editing")]
    pub enable_text_note_editing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSettings {
    #[serde(default = "default_api_token")]
    pub api_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplaySettings {
    #[serde(default = "default_max_preview")]
    pub max_text_preview: usize,
    #[serde(default = "default_sticky_colors")]
    pub sticky_note_colors: usize,
    #[serde(default = "default_card_width")]
    pub file_card_min_width: String,
}

fn default_preserve_filename() -> bool { true }
fn default_show_groups() -> bool { true }
fn default_enable_editing() -> bool { true }
fn default_api_token() -> String { "dev-token-123".to_string() }
fn default_max_preview() -> usize { 120 }
fn default_sticky_colors() -> usize { 5 }
fn default_card_width() -> String { "200px".to_string() }

impl Default for FrontendConfig {
    fn default() -> Self {
        Self {
            frontend: FrontendSettings {
                preserve_original_filename: default_preserve_filename(),
                show_file_groups_by_date: default_show_groups(),
                enable_text_note_editing: default_enable_editing(),
            },
            auth: AuthSettings {
                api_token: default_api_token(),
            },
            display: DisplaySettings {
                max_text_preview: default_max_preview(),
                sticky_note_colors: default_sticky_colors(),
                file_card_min_width: default_card_width(),
            },
        }
    }
}

impl FrontendConfig {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: FrontendConfig = Config::builder()
            .add_source(File::from_str(&content, FileFormat::Toml))
            .build()?
            .try_deserialize()?;
        Ok(config)
    }

    pub fn load_or_default<P: AsRef<Path>>(path: P) -> Self {
        Self::load_from_file(path).unwrap_or_default()
    }
}