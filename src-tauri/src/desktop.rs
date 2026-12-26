use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
    TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, QueryWorkingSet, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
    SetWindowDisplayAffinity, SystemParametersInfoW, GWL_EXSTYLE, SW_SHOWNORMAL, SPI_GETWORKAREA,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WDA_EXCLUDEFROMCAPTURE, WS_EX_TOOLWINDOW,
};

pub fn exclude_from_capture(window: &WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        let raw = HWND(hwnd.0 as *mut core::ffi::c_void);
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

pub fn position_bubble(
    window: &WebviewWindow,
    size: &str,
    position: Option<[i32; 2]>,
) -> tauri::Result<()> {
    let diameter = bubble_diameter(size);
    let scale = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .unwrap_or(1.0);
    let inset = 4.0;
    let logical_size = diameter + inset * 2.0;
    let px_size = (logical_size * scale).round() as i32;
    let diameter_px = (diameter * scale).round() as i32;
    let (wx, wy, ww, wh) = work_area_physical();
    let margin = (16.0 * scale).round() as i32;
    window.set_size(PhysicalSize::new(px_size as u32, px_size as u32))?;
    let actual = window.outer_size()?;
    let actual_w = (actual.width as i32).max(px_size);
    let actual_h = (actual.height as i32).max(px_size);
    let (mut x, mut y) = match position {
        Some([px, py]) => (px, py),
        None => {
            let center_x = wx + ww - margin - diameter_px / 2;
            let center_y = wy + wh - margin - diameter_px / 2;
            (center_x - actual_w / 2, center_y - actual_h / 2)
        }
    };
    let max_x = (wx + ww - actual_w).max(wx);
    let max_y = (wy + wh - actual_h).max(wy);
    x = x.clamp(wx, max_x);
    y = y.clamp(wy, max_y);
    window.set_position(PhysicalPosition::new(x, y))?;
    Ok(())
}

fn work_area_physical() -> (i32, i32, i32, i32) {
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
        return (0, 0, 1920, 1080);
    }
    (rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top)
}

#[derive(Serialize, Clone, Debug)]
pub struct WindowInfo {
    pub id: i64,
    pub title: String,
    pub process: String,
    pub width: u32,
    pub height: u32,
}

pub fn list_windows() -> Vec<WindowInfo> {
    struct Collector {
        windows: Vec<WindowInfo>,
    }
    unsafe extern "system" fn callback(hwnd: HWND, data: LPARAM) -> windows::core::BOOL {
        let collector = &mut *(data.0 as *mut Collector);
        if let Some(info) = describe_window(hwnd) {
            collector.windows.push(info);
        }
        true.into()
    }
    let mut collector = Collector {
        windows: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(&mut collector as *mut _ as isize));
    }
    collector
        .windows
        .sort_by(|a, b| b.width.cmp(&a.width).then_with(|| a.title.cmp(&b.title)));
    collector.windows
}

unsafe fn describe_window(hwnd: HWND) -> Option<WindowInfo> {
    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return None;
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if ex_style & WS_EX_TOOLWINDOW.0 != 0 {
        return None;
    }
    let mut cloaked = 0u32;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut _ as *mut core::ffi::c_void,
        std::mem::size_of::<u32>() as u32,
    )
    .is_ok()
        && cloaked != 0
    {
        return None;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    let title_len = GetWindowTextLengthW(hwnd);
    if title_len <= 0 {
        return None;
    }
    let mut title_buf = vec![0u16; title_len as usize + 1];
    let written = GetWindowTextW(hwnd, &mut title_buf);
    if written <= 0 {
        return None;
    }
    let title = String::from_utf16_lossy(&title_buf[..written as usize]);
    if title.trim().is_empty() {
        return None;
    }
    let mut rect = RECT::default();
    GetWindowRect(hwnd, &mut rect).ok()?;
    let width = (rect.right - rect.left).max(0) as u32;
    let height = (rect.bottom - rect.top).max(0) as u32;
    if width < 160 || height < 120 {
        return None;
    }
    let process = process_name(pid).unwrap_or_else(|| "未知程序".into());
    Some(WindowInfo {
        id: hwnd.0 as i64,
        title,
        process,
        width,
        height,
    })
}

unsafe fn process_name(pid: u32) -> Option<String> {
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = vec![0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_FORMAT(0),
        PWSTR(buf.as_mut_ptr()),
        &mut len,
    );
    let _ = CloseHandle(handle);
    ok.ok()?;
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
    path.file_name().map(|n| n.to_string_lossy().to_string())
}

pub fn window_available(hwnd: isize) -> bool {
    let handle = HWND(hwnd as *mut core::ffi::c_void);
    unsafe { IsWindow(Some(handle)).as_bool() && IsWindowVisible(handle).as_bool() && !IsIconic(handle).as_bool() }
}

pub fn open_path(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    shell_open(PCWSTR(wide.as_ptr()))
}

pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("无效链接".into());
    }
    let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    shell_open(PCWSTR(wide.as_ptr()))
}

fn shell_open(target: PCWSTR) -> Result<(), String> {
    let operation: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(operation.as_ptr()),
            target,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err("无法打开链接".into());
    }
    Ok(())
}

pub fn process_memory_bytes() -> u64 {
    let own_pid = std::process::id();
    let own = working_set(own_pid).unwrap_or(0);
    let processes = process_snapshot();
    if processes.is_empty() {
        return own;
    }
    let mut wanted: HashSet<u32> = HashSet::new();
    wanted.insert(own_pid);
    loop {
        let before = wanted.len();
        for (pid, parent) in &processes {
            if wanted.contains(parent) {
                wanted.insert(*pid);
            }
        }
        if wanted.len() == before {
            break;
        }
    }
    let mut total = 0u64;
    for pid in wanted {
        if let Some(bytes) = working_set(pid) {
            total += bytes;
        }
    }
    total.max(own)
}

fn process_snapshot() -> Vec<(u32, u32)> {
    let mut list = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return list;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                list.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    list
}

fn working_set(pid: u32) -> Option<u64> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid).ok()?;
        let mut counters = PROCESS_MEMORY_COUNTERS_EX {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            ..Default::default()
        };
        let result = GetProcessMemoryInfo(
            handle,
            &mut counters as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        );
        if result.is_err() {
            let _ = CloseHandle(handle);
            return None;
        }
        let value = private_working_set(handle, counters.WorkingSetSize as usize)
            .unwrap_or(counters.PrivateUsage as u64);
        let _ = CloseHandle(handle);
        Some(value)
    }
}

unsafe fn private_working_set(
    handle: windows::Win32::Foundation::HANDLE,
    working_set_bytes: usize,
) -> Option<u64> {
    const PAGE_SIZE: usize = 4096;
    const SHARED_BIT: usize = 1 << 8;
    let pages = (working_set_bytes / PAGE_SIZE).max(256) + 512;
    let mut capacity = pages.next_power_of_two();
    loop {
        let mut buffer = vec![0usize; capacity];
        let bytes = (buffer.len() * std::mem::size_of::<usize>()) as u32;
        if QueryWorkingSet(handle, buffer.as_mut_ptr() as *mut _, bytes).is_ok() {
            let private_pages = buffer
                .iter()
                .filter(|flags| **flags != 0 && (**flags & SHARED_BIT) == 0)
                .count() as u64;
            return Some(private_pages * PAGE_SIZE as u64);
        }
        if capacity >= (1 << 20) {
            return None;
        }
        capacity *= 2;
    }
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
