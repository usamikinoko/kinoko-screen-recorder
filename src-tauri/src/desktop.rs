use std::path::Path;
use std::process::Command;

use tauri::{LogicalPosition, LogicalSize, WebviewWindow};
use windows::core::PCWSTR;
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, SystemParametersInfoW, SW_SHOWNORMAL, SPI_GETWORKAREA,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WDA_EXCLUDEFROMCAPTURE,
};

pub fn exclude_from_capture(window: &WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        let raw = windows::Win32::Foundation::HWND(hwnd.0 as *mut core::ffi::c_void);
        unsafe {
            let _ = SetWindowDisplayAffinity(raw, WDA_EXCLUDEFROMCAPTURE);
        }
    }
}

pub fn bubble_diameter(size: &str) -> f64 {
    match size {
        "small" => 108.0,
        "large" => 156.0,
        _ => 132.0,
    }
}

pub fn position_bubble(window: &WebviewWindow, corner: &str, size: &str) -> tauri::Result<()> {
    let diameter = bubble_diameter(size);
    let inset = 8.0;
    let window_size = diameter + inset * 2.0;
    let scale = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .unwrap_or(1.0);
    let (wx, wy, ww, wh) = work_area(scale);
    let margin = 20.0;
    let edge = margin - inset;
    let x = match corner {
        "bottom-left" | "top-left" => wx + edge,
        _ => wx + ww - window_size - edge,
    };
    let y = match corner {
        "top-left" | "top-right" => wy + edge,
        _ => wy + wh - window_size - edge,
    };
    window.set_size(LogicalSize::new(window_size, window_size))?;
    window.set_position(LogicalPosition::new(x, y))?;
    Ok(())
}

fn work_area(scale: f64) -> (f64, f64, f64, f64) {
    let mut rect = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut RECT as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_err() {
        return (0.0, 0.0, 1920.0, 1080.0);
    }
    let s = scale.max(1.0);
    (
        rect.left as f64 / s,
        rect.top as f64 / s,
        (rect.right - rect.left) as f64 / s,
        (rect.bottom - rect.top) as f64 / s,
    )
}

pub fn open_path(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let operation: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(operation.as_ptr()),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err("无法打开文件".into());
    }
    Ok(())
}

pub fn reveal_path(path: &Path) -> Result<(), String> {
    Command::new("explorer")
        .arg("/select,")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn open_dir(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
    Command::new("explorer")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
