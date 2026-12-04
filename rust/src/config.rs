use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub sound_enabled: bool,
    pub pointer_style: String,
    pub pointer_scale: f32,
    pub show_toolbar: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self { enabled: true, sound_enabled: true, pointer_style: "lavender".into(), pointer_scale: 1.0, show_toolbar: true }
    }
}
impl Config {
    fn path() -> Option<PathBuf> {
        ProjectDirs::from("com", "TinyHand", "TinyHand").map(|d| d.config_dir().join("settings.json"))
    }
    pub fn load() -> Self {
        Self::path().and_then(|p| fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(path) = Self::path() {
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            fs::write(path, serde_json::to_vec_pretty(self)?)?;
        }
        Ok(())
    }
}
