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
    pub pen_width: f32,
    pub show_toolbar: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            sound_enabled: true,
            pointer_style: "lavender".into(),
            pointer_scale: 1.0,
            pen_width: 3.0,
            show_toolbar: true,
        }
    }
}

impl Config {
    fn path() -> Option<PathBuf> {
        ProjectDirs::from("com", "TinyHand", "TinyHand")
            .map(|dirs| dirs.config_dir().join("settings.json"))
    }

    /// Keep settings loaded from disk within the values supported by the UI.
    pub fn normalize(&mut self) {
        const STYLES: &[&str] = &["lavender", "glove", "coral", "plush", "robot", "laser"];
        if !STYLES.contains(&self.pointer_style.as_str()) {
            self.pointer_style = "lavender".into();
        }
        if !self.pointer_scale.is_finite() {
            self.pointer_scale = 1.0;
        }
        self.pointer_scale = self.pointer_scale.clamp(0.5, 2.5);
        if !self.pen_width.is_finite() {
            self.pen_width = 3.0;
        }
        self.pen_width = self.pen_width.clamp(1.0, 12.0);
    }

    pub fn load() -> Self {
        let mut config = Self::path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|contents| serde_json::from_str(&contents).ok())
            .unwrap_or_default();
        config.normalize();
        config
    }

    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(path) = Self::path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut normalized = self.clone();
            normalized.normalize();
            let contents = serde_json::to_vec_pretty(&normalized)?;
            let temporary = path.with_extension("json.tmp");
            fs::write(&temporary, contents)?;
            fs::rename(temporary, path)?;
        }
        Ok(())
    }
}
