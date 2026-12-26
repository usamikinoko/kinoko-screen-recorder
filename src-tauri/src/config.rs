use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RecordingOptions {
    pub fps: u32,
    pub quality: String,
    pub system_audio: bool,
    pub microphone: bool,
    pub show_cursor: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Settings {
    pub save_dir: String,
    pub bubble_corner: String,
    pub bubble_size: String,
    pub bubble_opacity: f64,
    pub bubble_show_timer: bool,
    pub hide_main: bool,
    pub restore_main: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppConfig {
    pub options: RecordingOptions,
    pub settings: Settings,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Recording {
    pub id: String,
    pub name: String,
    pub path: String,
    pub created_at: u64,
    pub duration_ms: u64,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub has_audio: bool,
}

impl AppConfig {
    pub fn default_with_dir(default_dir: &Path) -> Self {
        Self {
            options: RecordingOptions {
                fps: 30,
                quality: "1080p".into(),
                system_audio: true,
                microphone: false,
                show_cursor: true,
            },
            settings: Settings {
                save_dir: default_dir.to_string_lossy().to_string(),
                bubble_corner: "bottom-right".into(),
                bubble_size: "medium".into(),
                bubble_opacity: 0.92,
                bubble_show_timer: true,
                hide_main: true,
                restore_main: true,
            },
        }
    }

    pub fn normalize(&mut self, default_dir: &Path) {
        if self.options.fps != 30 && self.options.fps != 60 {
            self.options.fps = 30;
        }
        if self.options.quality != "1080p" && self.options.quality != "720p" {
            self.options.quality = "1080p".into();
        }
        if !matches!(
            self.settings.bubble_corner.as_str(),
            "bottom-right" | "bottom-left" | "top-right" | "top-left"
        ) {
            self.settings.bubble_corner = "bottom-right".into();
        }
        if !matches!(self.settings.bubble_size.as_str(), "small" | "medium" | "large") {
            self.settings.bubble_size = "medium".into();
        }
        self.settings.bubble_opacity = self.settings.bubble_opacity.clamp(0.35, 1.0);
        if self.settings.save_dir.trim().is_empty() {
            self.settings.save_dir = default_dir.to_string_lossy().to_string();
        }
    }
}

pub struct Store {
    dir: PathBuf,
    default_dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf, default_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { dir, default_dir }
    }

    fn config_path(&self) -> PathBuf {
        self.dir.join("config.json")
    }

    fn history_path(&self) -> PathBuf {
        self.dir.join("history.json")
    }

    pub fn load_config(&self) -> AppConfig {
        let mut config = fs::read_to_string(self.config_path())
            .ok()
            .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
            .unwrap_or_else(|| AppConfig::default_with_dir(&self.default_dir));
        config.normalize(&self.default_dir);
        config
    }

    pub fn save_config(&self, mut config: AppConfig) -> AppConfig {
        config.normalize(&self.default_dir);
        if let Ok(json) = serde_json::to_string_pretty(&config) {
            let _ = fs::write(self.config_path(), json);
        }
        config
    }

    pub fn load_history(&self) -> Vec<Recording> {
        let mut list: Vec<Recording> = fs::read_to_string(self.history_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<Recording>>(&s).ok())
            .unwrap_or_default();
        list.retain(|r| Path::new(&r.path).exists());
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }

    pub fn save_history(&self, list: &[Recording]) {
        if let Ok(json) = serde_json::to_string_pretty(list) {
            let _ = fs::write(self.history_path(), json);
        }
    }

    pub fn add_recording(&self, recording: Recording) -> Vec<Recording> {
        let mut list = self.load_history();
        list.retain(|r| r.id != recording.id);
        list.insert(0, recording);
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        self.save_history(&list);
        list
    }

    pub fn remove_recording(&self, id: &str) -> Option<Recording> {
        let mut list = self.load_history();
        let found = list.iter().position(|r| r.id == id).map(|i| list.remove(i));
        self.save_history(&list);
        found
    }
}
