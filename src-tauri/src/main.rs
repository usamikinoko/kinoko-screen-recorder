#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod desktop;
mod recorder;

use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use config::{AppConfig, Recording, RegionRect, Settings, Store};
use recorder::{RecordMode, RecorderError, StartOptions};
use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl,
    WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{
    GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState,
};
use windows::Win32::System::SystemInformation::GetLocalTime;

struct ActiveRecording {
    handle: recorder::RecorderHandle,
    path: PathBuf,
    name: String,
    created_at: u64,
    hid_main: bool,
}

struct AppState {
    store: Store,
    config: Mutex<AppConfig>,
    active: Mutex<Option<ActiveRecording>>,
    registered_hotkey: Mutex<Option<String>>,
    hotkey_error: Mutex<Option<String>>,
    hotkey_capture: AtomicBool,
    quitting: AtomicBool,
}

#[derive(Serialize, Clone)]
struct RecorderStatus {
    active: bool,
    paused: bool,
    elapsed_ms: u64,
}

#[derive(Serialize, Clone)]
struct FinishedPayload {
    recording: Option<Recording>,
    error: Option<String>,
}

#[derive(Serialize, Clone)]
struct BubbleOpenPayload {
    settings: Settings,
    status: RecorderStatus,
}

#[derive(Serialize, Clone)]
struct RegionSelectedPayload {
    region: RegionRect,
}

#[derive(Serialize, Clone)]
struct PrimaryDisplay {
    width: u32,
    height: u32,
    scale_factor: f64,
}

#[derive(Serialize, Clone)]
struct HotkeyStatus {
    registered: bool,
    error: Option<String>,
}

fn current_status(state: &AppState) -> RecorderStatus {
    let active = state.active.lock().ok().and_then(|g| {
        g.as_ref()
            .map(|a| (a.handle.is_paused(), a.handle.elapsed_ms()))
    });
    match active {
        Some((paused, elapsed_ms)) => RecorderStatus {
            active: true,
            paused,
            elapsed_ms,
        },
        None => RecorderStatus {
            active: false,
            paused: false,
            elapsed_ms: 0,
        },
    }
}

fn local_stamp() -> (String, u64) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let created_at = now.as_millis() as u64;
    let st = unsafe { GetLocalTime() };
    let stamp = format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
    );
    (stamp, created_at)
}

fn unique_path(dir: &Path, stamp: &str) -> (PathBuf, String) {
    for index in 0..1000 {
        let name = if index == 0 {
            format!("KinokoScreen_{stamp}.mp4")
        } else {
            format!("KinokoScreen_{stamp}_{index}.mp4")
        };
        let path = dir.join(&name);
        if !path.exists() {
            return (path, name);
        }
    }
    let name = format!("KinokoScreen_{stamp}_{}.mp4", std::process::id());
    (dir.join(&name), name)
}

fn show_main_window(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.unminimize();
        let _ = main.set_focus();
    }
}

fn apply_bubble(app: &AppHandle, settings: &Settings, status: RecorderStatus) {
    let _ = app.emit(
        "bubble-open",
        BubbleOpenPayload {
            settings: settings.clone(),
            status,
        },
    );
}

fn close_region_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("region") {
        let _ = window.close();
    }
}

fn friendly_start_error(error: &RecorderError) -> String {
    match error {
        RecorderError::InvalidArea(message) => message.clone(),
        RecorderError::CaptureUnsupported => "当前系统不支持屏幕捕获".into(),
        RecorderError::NoEncoderFound => "未找到可用的 H.264 编码器".into(),
        RecorderError::Windows(_) => "无法开始捕获，请确认目标窗口未最小化".into(),
        other => format!("无法开始录制：{other}"),
    }
}

fn parse_shortcut(shortcut: &str) -> Result<Shortcut, String> {
    Shortcut::from_str(shortcut).map_err(|_| "无效的快捷键".to_string())
}

fn register_initial_hotkey(app: &AppHandle, shortcut: String) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = match parse_shortcut(&shortcut) {
            Ok(parsed) => app
                .global_shortcut()
                .register(parsed)
                .map_err(|e| format!("快捷键注册失败：{e}")),
            Err(e) => Err(e),
        };
        let state = app.state::<AppState>();
        match result {
            Ok(()) => {
                *state.registered_hotkey.lock().unwrap() = Some(shortcut);
                *state.hotkey_error.lock().unwrap() = None;
            }
            Err(error) => {
                *state.hotkey_error.lock().unwrap() = Some(error);
            }
        }
    });
}

fn on_global_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state != ShortcutState::Pressed {
        return;
    }
    let state = app.state::<AppState>();
    if state.hotkey_capture.load(Ordering::SeqCst) {
        return;
    }
    let recording = state
        .active
        .lock()
        .map(|guard| guard.is_some())
        .unwrap_or(false);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if recording {
            let _ = stop_active_recording(&app, true).await;
        } else {
            close_region_window(&app);
            show_main_window(&app);
            let _ = app.emit("hotkey-start", ());
        }
    });
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "打开主窗口", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_item, &quit_item])?;
    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("Kinoko Screen Recorder")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "quit" => request_quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn request_quit(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        app.state::<AppState>().quitting.store(true, Ordering::SeqCst);
        let _ = stop_active_recording(&app, false).await;
        close_region_window(&app);
        app.exit(0);
    });
}

async fn stop_active_recording(app: &AppHandle, restore_ui: bool) -> FinishedPayload {
    let state = app.state::<AppState>();
    let active = state.active.lock().unwrap().take();
    let Some(active) = active else {
        return FinishedPayload {
            recording: None,
            error: None,
        };
    };
    let ActiveRecording {
        handle,
        path,
        name,
        created_at,
        hid_main,
    } = active;
    let stop_result = match tauri::async_runtime::spawn_blocking(move || handle.stop()).await {
        Ok(result) => result,
        Err(error) => Err(RecorderError::Worker(error.to_string())),
    };

    let payload = match stop_result {
        Ok(meta) => {
            let path_str = path.to_string_lossy().to_string();
            let recording = Recording {
                id: path_str.clone(),
                name,
                path: path_str,
                created_at,
                duration_ms: meta.duration_ms,
                size: meta.size,
                width: meta.width,
                height: meta.height,
                fps: meta.fps,
                has_audio: meta.has_audio,
            };
            state.store.add_recording(recording.clone());
            FinishedPayload {
                recording: Some(recording),
                error: None,
            }
        }
        Err(error) => {
            let _ = std::fs::remove_file(&path);
            FinishedPayload {
                recording: None,
                error: Some(format!("录制保存失败：{error}")),
            }
        }
    };

    if let Some(bubble) = app.get_webview_window("bubble") {
        let _ = bubble.close();
    }
    if restore_ui {
        let settings = state.config.lock().unwrap().settings.clone();
        if settings.restore_main || !hid_main {
            show_main_window(app);
        }
    }
    let _ = app.emit("recording-finished", &payload);
    payload
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
async fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    mut config: AppConfig,
) -> Result<AppConfig, String> {
    let (current_position, current_size, old_hotkey) = {
        let current = state.config.lock().unwrap();
        (
            current.settings.bubble_position,
            current.settings.bubble_size.clone(),
            current.settings.hotkey.clone(),
        )
    };
    config.settings.bubble_position = current_position;
    state.store.normalize(&mut config);
    let new_hotkey = config.settings.hotkey.clone();

    if new_hotkey != old_hotkey {
        parse_shortcut(&new_hotkey)?;
        let old_registered = state.registered_hotkey.lock().unwrap().clone();
        if let Some(old) = old_registered.as_deref() {
            if let Ok(parsed) = parse_shortcut(old) {
                let _ = app.global_shortcut().unregister(parsed);
            }
        }
        let parsed = parse_shortcut(&new_hotkey)?;
        match app.global_shortcut().register(parsed) {
            Ok(()) => {
                *state.registered_hotkey.lock().unwrap() = Some(new_hotkey.clone());
                *state.hotkey_error.lock().unwrap() = None;
            }
            Err(error) => {
                let message = format!("快捷键注册失败：{error}");
                let mut restored = false;
                if let Some(old) = old_registered {
                    if let Ok(parsed) = parse_shortcut(&old) {
                        if app.global_shortcut().register(parsed).is_ok() {
                            *state.registered_hotkey.lock().unwrap() = Some(old);
                            restored = true;
                        }
                    }
                }
                if !restored {
                    *state.hotkey_error.lock().unwrap() = Some(message.clone());
                }
                return Err(message);
            }
        }
    }

    let saved = state.store.save_config(config);
    let size_changed = saved.settings.bubble_size != current_size;
    *state.config.lock().unwrap() = saved.clone();
    if size_changed {
        if let Some(bubble) = app.get_webview_window("bubble") {
            let _ = desktop::position_bubble(
                &bubble,
                &saved.settings.bubble_size,
                saved.settings.bubble_position,
            );
        }
    }
    apply_bubble(&app, &saved.settings, current_status(&state));
    Ok(saved)
}

fn ensure_bubble_window(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let bubble = match app.get_webview_window("bubble") {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, "bubble", WebviewUrl::App("bubble.html".into()))
            .title("Kinoko Screen Recorder")
            .inner_size(140.0, 140.0)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .focused(false)
            .build()
            .map_err(|e| e.to_string())?,
    };
    desktop::exclude_from_capture(&bubble);
    desktop::position_bubble(&bubble, &settings.bubble_size, settings.bubble_position)
        .map_err(|e| e.to_string())?;
    bubble.show().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_hotkey_status(state: State<'_, AppState>) -> HotkeyStatus {
    HotkeyStatus {
        registered: state.registered_hotkey.lock().unwrap().is_some(),
        error: state.hotkey_error.lock().unwrap().clone(),
    }
}

#[tauri::command]
fn set_hotkey_capture(state: State<'_, AppState>, active: bool) {
    state.hotkey_capture.store(active, Ordering::SeqCst);
}

#[tauri::command]
fn save_bubble_position(state: State<'_, AppState>, x: i32, y: i32) {
    let saved = {
        let mut current = state.config.lock().unwrap();
        current.settings.bubble_position = Some([x, y]);
        state.store.save_config(current.clone())
    };
    *state.config.lock().unwrap() = saved;
}

#[tauri::command]
fn reset_bubble_position(app: AppHandle, state: State<'_, AppState>) -> AppConfig {
    let saved = {
        let mut current = state.config.lock().unwrap();
        current.settings.bubble_position = None;
        state.store.save_config(current.clone())
    };
    *state.config.lock().unwrap() = saved.clone();
    if let Some(bubble) = app.get_webview_window("bubble") {
        let _ = desktop::position_bubble(&bubble, &saved.settings.bubble_size, None);
    }
    apply_bubble(&app, &saved.settings, current_status(&state));
    saved
}

#[tauri::command]
fn list_windows() -> Vec<desktop::WindowInfo> {
    desktop::list_windows()
}

#[tauri::command]
fn get_primary_display(app: AppHandle) -> PrimaryDisplay {
    match app.primary_monitor().ok().flatten() {
        Some(monitor) => PrimaryDisplay {
            width: monitor.size().width,
            height: monitor.size().height,
            scale_factor: monitor.scale_factor(),
        },
        None => PrimaryDisplay {
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        },
    }
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    desktop::open_url(&url)
}

#[tauri::command]
fn get_process_memory() -> u64 {
    desktop::process_memory_bytes()
}

#[tauri::command]
async fn begin_region_selection(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if state.active.lock().unwrap().is_some() {
        return Err("录制进行中".into());
    }
    close_region_window(&app);
    let (width, height, scale) = match app.primary_monitor().ok().flatten() {
        Some(monitor) => (
            monitor.size().width,
            monitor.size().height,
            monitor.scale_factor(),
        ),
        None => (1920, 1080, 1.0),
    };
    let logical_w = width as f64 / scale;
    let logical_h = height as f64 / scale;
    let overlay = WebviewWindowBuilder::new(
        &app,
        "region",
        WebviewUrl::App("region.html".into()),
    )
    .title("Kinoko Screen Recorder")
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .shadow(false)
    .resizable(false)
    .visible(false)
    .focused(true)
    .inner_size(logical_w, logical_h)
    .build()
    .map_err(|e| e.to_string())?;
    overlay
        .set_position(PhysicalPosition::new(0, 0))
        .map_err(|e| e.to_string())?;
    overlay
        .set_size(PhysicalSize::new(width, height))
        .map_err(|e| e.to_string())?;
    overlay.show().map_err(|e| e.to_string())?;
    let _ = overlay.set_focus();
    Ok(())
}

#[tauri::command]
async fn complete_region_selection(
    app: AppHandle,
    state: State<'_, AppState>,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> Result<(), String> {
    if state.active.lock().unwrap().is_some() {
        return Err("录制进行中".into());
    }
    if width < 8 || height < 8 || x < 0 || y < 0 {
        return Err("选区无效".into());
    }
    close_region_window(&app);
    let _ = app.emit(
        "region-selected",
        RegionSelectedPayload {
            region: RegionRect {
                x,
                y,
                width,
                height,
            },
        },
    );
    show_main_window(&app);
    Ok(())
}

#[tauri::command]
async fn cancel_region_selection(app: AppHandle) {
    close_region_window(&app);
    show_main_window(&app);
}

#[tauri::command]
fn list_recordings(state: State<'_, AppState>) -> Vec<Recording> {
    let list = state.store.load_history();
    state.store.save_history(&list);
    list
}

#[tauri::command]
fn open_recording(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let list = state.store.load_history();
    let recording = list
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| "录制不存在".to_string())?;
    desktop::open_path(Path::new(&recording.path))
}

#[tauri::command]
fn reveal_recording(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let list = state.store.load_history();
    let recording = list
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| "录制不存在".to_string())?;
    desktop::reveal_path(Path::new(&recording.path))
}

#[tauri::command]
fn delete_recording(state: State<'_, AppState>, id: String) -> Result<(), String> {
    if let Ok(active) = state.active.lock() {
        if let Some(active) = active.as_ref() {
            if active.path.to_string_lossy() == id {
                return Err("录制进行中".into());
            }
        }
    }
    let recording = state
        .store
        .remove_recording(&id)
        .ok_or_else(|| "录制不存在".to_string())?;
    let path = Path::new(&recording.path);
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn open_save_dir(state: State<'_, AppState>) -> Result<(), String> {
    let dir = state.config.lock().unwrap().settings.save_dir.clone();
    desktop::open_dir(Path::new(&dir))
}

#[tauri::command]
async fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    options: config::RecordingOptions,
) -> Result<RecorderStatus, String> {
    if state.active.lock().unwrap().is_some() {
        return Err("正在录制".into());
    }
    let mode = match options.mode.as_str() {
        "window" => {
            let id = options
                .window_id
                .ok_or_else(|| "请先选择要录制的窗口".to_string())?;
            if !desktop::window_available(id as isize) {
                return Err("目标窗口已关闭或最小化".into());
            }
            RecordMode::Window(id as isize)
        }
        "region" => {
            let region = options
                .region
                .ok_or_else(|| "请先选择录制区域".to_string())?;
            RecordMode::Region {
                x: region.x,
                y: region.y,
                width: region.width,
                height: region.height,
            }
        }
        _ => RecordMode::Fullscreen,
    };
    close_region_window(&app);
    let settings = state.config.lock().unwrap().settings.clone();
    let dir = PathBuf::from(&settings.save_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let (stamp, created_at) = local_stamp();
    let (path, name) = unique_path(&dir, &stamp);
    let start_options = StartOptions {
        path: path.clone(),
        mode,
        quality: options.quality.clone(),
        fps: options.fps,
        bitrate_preset: options.bitrate.clone(),
        saturation: options.saturation,
        system_audio: options.system_audio,
        microphone: options.microphone,
        show_cursor: options.show_cursor,
    };

    let mut hid_main = false;
    if settings.hide_main {
        if let Some(main) = app.get_webview_window("main") {
            if main.is_visible().unwrap_or(false) {
                let _ = main.hide();
                hid_main = true;
                std::thread::sleep(std::time::Duration::from_millis(160));
            }
        }
    }
    let handle = match tauri::async_runtime::spawn_blocking(move || recorder::start(start_options)).await
    {
        Ok(Ok(handle)) => handle,
        Ok(Err(e)) => {
            let _ = std::fs::remove_file(&path);
            if hid_main {
                show_main_window(&app);
            }
            return Err(friendly_start_error(&e));
        }
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            if hid_main {
                show_main_window(&app);
            }
            return Err(e.to_string());
        }
    };

    let status = RecorderStatus {
        active: true,
        paused: false,
        elapsed_ms: handle.elapsed_ms(),
    };
    *state.active.lock().unwrap() = Some(ActiveRecording {
        handle,
        path,
        name,
        created_at,
        hid_main,
    });
    let _ = ensure_bubble_window(&app, &settings);
    apply_bubble(&app, &settings, status.clone());
    let _ = app.emit("recording-started", &status);
    Ok(status)
}

#[tauri::command]
async fn stop_recording(app: AppHandle) -> Result<FinishedPayload, String> {
    Ok(stop_active_recording(&app, true).await)
}

#[tauri::command]
fn set_paused(app: AppHandle, state: State<'_, AppState>, paused: bool) -> Result<RecorderStatus, String> {
    {
        let active = state.active.lock().unwrap();
        let active = active.as_ref().ok_or_else(|| "当前没有录制".to_string())?;
        if paused {
            active.handle.pause();
        } else {
            active.handle.resume();
        }
    }
    let status = current_status(&state);
    let _ = app.emit("recording-state", &status);
    Ok(status)
}

#[tauri::command]
fn get_recording_status(state: State<'_, AppState>) -> RecorderStatus {
    current_status(&state)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(on_global_shortcut)
                .build(),
        )
        .setup(|app| {
            let default_dir = app
                .path()
                .video_dir()
                .unwrap_or_else(|_| std::env::temp_dir())
                .join("Kinoko Screen Recorder");
            let config_dir = app.path().app_config_dir()?;
            let store = Store::new(config_dir, default_dir);
            let config = store.load_config();
            app.manage(AppState {
                store,
                config: Mutex::new(config.clone()),
                active: Mutex::new(None),
                registered_hotkey: Mutex::new(None),
                hotkey_error: Mutex::new(None),
                hotkey_capture: AtomicBool::new(false),
                quitting: AtomicBool::new(false),
            });
            setup_tray(app)?;
            register_initial_hotkey(app.handle(), config.settings.hotkey.clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            let label = window.label();
            if label == "region" {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    show_main_window(window.app_handle());
                }
                return;
            }
            if label != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if app.state::<AppState>().quitting.load(Ordering::SeqCst) {
                    return;
                }
                api.prevent_close();
                let state = app.state::<AppState>();
                let mut guard = state.active.lock().unwrap();
                if let Some(active) = guard.as_mut() {
                    active.hid_main = true;
                }
                drop(guard);
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            get_hotkey_status,
            set_hotkey_capture,
            save_bubble_position,
            reset_bubble_position,
            list_windows,
            get_primary_display,
            open_url,
            get_process_memory,
            begin_region_selection,
            complete_region_selection,
            cancel_region_selection,
            list_recordings,
            open_recording,
            reveal_recording,
            delete_recording,
            open_save_dir,
            start_recording,
            stop_recording,
            set_paused,
            get_recording_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
