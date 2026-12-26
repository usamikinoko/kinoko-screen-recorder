use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct RegionRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct RecordingOptions {
    pub fps: u32,
    pub quality: String,
    pub bitrate: String,
    pub saturation: f32,
    pub mode: String,
    pub window_id: Option<i64>,
    pub window_title: Option<String>,
    pub window_width: Option<u32>,
    pub window_height: Option<u32>,
    pub region: Option<RegionRect>,
    pub system_audio: bool,
    pub microphone: bool,
    pub show_cursor: bool,
}

impl Default for RecordingOptions {
    fn default() -> Self {
        Self {
            fps: 30,
            quality: "1080p".into(),
            bitrate: "high".into(),
            saturation: 1.0,
            mode: "fullscreen".into(),
            window_id: None,
            window_title: None,
            window_width: None,
            window_height: None,
            region: None,
            system_audio: true,
            microphone: false,
            show_cursor: true,
        }
    }
}

pub const DEFAULT_HOTKEY: &str = "Ctrl+Shift+R";
pub const DEFAULT_MEMORY_POLL_MS: u64 = 2000;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub save_dir: String,
    pub bubble_position: Option<[i32; 2]>,
    pub bubble_size: String,
    pub bubble_opacity: f64,
    pub bubble_show_timer: bool,
    pub hide_main: bool,
    pub restore_main: bool,
    pub theme: String,
    pub primary_color: String,
    pub hotkey: String,
    pub memory_poll_ms: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            save_dir: String::new(),
            bubble_position: None,
            bubble_size: "medium".into(),
            bubble_opacity: 0.92,
            bubble_show_timer: true,
            hide_main: true,
            restore_main: true,
            theme: "light".into(),
            primary_color: "red".into(),
            hotkey: DEFAULT_HOTKEY.into(),
            memory_poll_ms: DEFAULT_MEMORY_POLL_MS,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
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
    pub fn normalize(&mut self, default_dir: &Path) {
        if self.options.fps != 30 && self.options.fps != 60 {
            self.options.fps = 30;
        }
        if !matches!(self.options.quality.as_str(), "native" | "1080p" | "720p") {
            self.options.quality = "1080p".into();
        }
        if !matches!(
            self.options.bitrate.as_str(),
            "standard" | "high" | "ultra"
        ) {
            self.options.bitrate = "high".into();
        }
        self.options.saturation = self.options.saturation.clamp(0.6, 1.6);
        if !matches!(self.options.mode.as_str(), "fullscreen" | "window" | "region") {
            self.options.mode = "fullscreen".into();
        }
        if let Some(region) = self.options.region {
            if region.width < 8 || region.height < 8 {
                self.options.region = None;
            }
        }
        if !matches!(self.settings.bubble_size.as_str(), "small" | "medium" | "large") {
            self.settings.bubble_size = "medium".into();
        }
        self.settings.bubble_opacity = self.settings.bubble_opacity.clamp(0.35, 1.0);
        if self.settings.save_dir.trim().is_empty() {
            self.settings.save_dir = default_dir.to_string_lossy().to_string();
        }
        if !matches!(self.settings.theme.as_str(), "light" | "dark") {
            self.settings.theme = "light".into();
        }
        if !matches!(
            self.settings.primary_color.as_str(),
            "red" | "orange" | "yellow" | "green" | "blue" | "cyan" | "purple" | "gray"
        ) {
            self.settings.primary_color = "red".into();
        }
        let hotkey = self.settings.hotkey.trim();
        if hotkey.is_empty() {
            self.settings.hotkey = DEFAULT_HOTKEY.into();
        } else {
            self.settings.hotkey = hotkey.to_string();
        }
        if !matches!(
            self.settings.memory_poll_ms,
            500 | 1000 | 2000 | 3000 | 5000 | 10000
        ) {
            self.settings.memory_poll_ms = DEFAULT_MEMORY_POLL_MS;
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
            .unwrap_or_default();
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

    pub fn normalize(&self, config: &mut AppConfig) {
        config.normalize(&self.default_dir);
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
