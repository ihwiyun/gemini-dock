use crate::{PlatformError, SidebarWindowOps};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::sync::atomic::AtomicIsize;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub use global_hotkey::{GlobalHotKeyEvent, HotKeyState};

pub const DEFAULT_SIDEBAR_WIDTH: f32 = 390.0;

/// Position and size of the right-edge sidebar window in logical points.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct SidebarRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Lightweight telemetry snapshot sampled every 2 seconds (never uses WMI).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub process_ram_mb: f32,
    pub process_cpu_pct: f32,
    pub gpu_util_pct: Option<f32>,
}

/// Applies native Windows 11 frameless chrome: installs the one-time Win32 subclass
/// (`WS_THICKFRAME` + `WM_NCCALCSIZE` + 8-way `WM_NCHITTEST` + `WM_ERASEBKGND`), rounded corners,
/// immersive dark/light mode, subtle `DWMWA_BORDER_COLOR`, and 1px bottom DWM frame extension
/// (when not maximized) so Windows renders real native outer drop shadows without top-corner bleed.
///
/// Automatically checks whether the window is maximized via Win32 `IsZoomed`. Returns `true` once
/// applied to a live process HWND (`false` if the window is not yet visible so callers can retry
/// on the next frame; always `true` on non-Windows).
pub fn apply_win11_window_chrome(dark: bool) -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Some(hwnd) = find_current_process_hwnd() {
            #[link(name = "user32")]
            extern "system" {
                fn IsZoomed(hwnd: Hwnd) -> i32;
            }
            // SAFETY: `hwnd` is a verified window handle owned by the current process.
            let maximized = unsafe { IsZoomed(hwnd) != 0 };
            apply_win11_chrome_to_hwnd(hwnd, dark, maximized);
            return true;
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = dark;
        true
    }
}

/// Applies native Windows 11 frameless chrome, subclassed 8-way resize hit-testing, DWM border
/// color, and drop-shadow frame extension with an explicit `maximized` flag.
///
/// Returns `true` once applied to a live process HWND (`false` if no visible HWND exists yet).
pub fn apply_win11_window_chrome_ex(dark: bool, maximized: bool) -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Some(hwnd) = find_current_process_hwnd() {
            apply_win11_chrome_to_hwnd(hwnd, dark, maximized);
            return true;
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (dark, maximized);
        true
    }
}

#[cfg(any(target_os = "windows", test))]
const HTLEFT: isize = 10;
#[cfg(any(target_os = "windows", test))]
const HTRIGHT: isize = 11;
#[cfg(any(target_os = "windows", test))]
const HTTOP: isize = 12;
#[cfg(any(target_os = "windows", test))]
const HTTOPLEFT: isize = 13;
#[cfg(any(target_os = "windows", test))]
const HTTOPRIGHT: isize = 14;
#[cfg(any(target_os = "windows", test))]
const HTBOTTOM: isize = 15;
#[cfg(any(target_os = "windows", test))]
const HTBOTTOMLEFT: isize = 16;
#[cfg(any(target_os = "windows", test))]
const HTBOTTOMRIGHT: isize = 17;

/// Classifies a physical screen point `(x, y)` against a window's outer `rect`
/// `(left, top, right, bottom)` into a Win32 `WM_NCHITTEST` resize edge/corner code.
///
/// Returns `None` for points inside the client interior (or outside the window rect).
#[cfg(any(target_os = "windows", test))]
fn classify_resize_hit(x: i32, y: i32, rect: (i32, i32, i32, i32), border: i32) -> Option<isize> {
    let (left, top, right, bottom) = rect;
    if border <= 0 || right <= left || bottom <= top {
        return None;
    }
    if x < left || x > right || y < top || y > bottom {
        return None;
    }

    let on_left = x < left.saturating_add(border);
    let on_right = x >= right.saturating_sub(border);
    let on_top = y < top.saturating_add(border);
    let on_bottom = y >= bottom.saturating_sub(border);

    match (on_left, on_right, on_top, on_bottom) {
        (true, _, true, _) => Some(HTTOPLEFT),
        (_, true, true, _) => Some(HTTOPRIGHT),
        (true, _, _, true) => Some(HTBOTTOMLEFT),
        (_, true, _, true) => Some(HTBOTTOMRIGHT),
        (true, _, _, _) => Some(HTLEFT),
        (_, true, _, _) => Some(HTRIGHT),
        (_, _, true, _) => Some(HTTOP),
        (_, _, _, true) => Some(HTBOTTOM),
        _ => None,
    }
}

#[cfg(any(target_os = "windows", test))]
fn scaled_resize_border_px(dpi: u32) -> i32 {
    let clamped_dpi = dpi.clamp(96, 960);
    ((6 * clamped_dpi + 48) / 96) as i32
}

#[cfg(target_os = "windows")]
type Hwnd = *mut core::ffi::c_void;

#[cfg(target_os = "windows")]
type SubclassProc = unsafe extern "system" fn(Hwnd, u32, usize, isize, usize, usize) -> isize;

#[cfg(target_os = "windows")]
static SUBCLASSED_HWND: AtomicIsize = AtomicIsize::new(0);

#[cfg(target_os = "windows")]
const FRAMELESS_SUBCLASS_ID: usize = 0x4744_4F43;

#[cfg(target_os = "windows")]
#[repr(C)]
#[allow(dead_code)]
struct MonitorInfo {
    cb_size: u32,
    rc_monitor: windows_sys::Win32::Foundation::RECT,
    rc_work: windows_sys::Win32::Foundation::RECT,
    dw_flags: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[allow(dead_code)]
struct NccalcsizeParams {
    rgrc: [windows_sys::Win32::Foundation::RECT; 3],
    lppos: *mut core::ffi::c_void,
}

#[cfg(target_os = "windows")]
fn find_current_process_hwnd() -> Option<*mut core::ffi::c_void> {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsWindowVisible,
        GW_OWNER,
    };

    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> *mut core::ffi::c_void;
    }

    struct EnumState {
        pid: u32,
        primary: *mut core::ffi::c_void,
        fallback: *mut core::ffi::c_void,
    }

    unsafe extern "system" fn enum_proc(hwnd: *mut core::ffi::c_void, lparam: isize) -> i32 {
        if hwnd.is_null() || lparam == 0 {
            return 1;
        }
        // SAFETY: `lparam` points to caller's stack-pinned `EnumState` during `EnumWindows`.
        let state = &mut *(lparam as *mut EnumState);
        let mut win_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &raw mut win_pid);
        if win_pid != state.pid || IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let owner = GetWindow(hwnd, GW_OWNER);
        if owner.is_null() {
            state.primary = hwnd;
            return 0;
        }
        if state.fallback.is_null() {
            state.fallback = hwnd;
        }
        1
    }

    let is_pid_match = |hwnd: *mut core::ffi::c_void, pid: u32, require_visible: bool| -> bool {
        if hwnd.is_null() {
            return false;
        }
        let mut win_pid: u32 = 0;
        // SAFETY: `win_pid` is valid writable memory for `GetWindowThreadProcessId`.
        unsafe {
            GetWindowThreadProcessId(hwnd, &raw mut win_pid);
        }
        if win_pid != pid {
            return false;
        }
        if require_visible {
            // SAFETY: `hwnd` belongs to the current process.
            unsafe { IsWindowVisible(hwnd) != 0 }
        } else {
            true
        }
    };

    // SAFETY: `GetCurrentProcessId` has no preconditions.
    let pid = unsafe { GetCurrentProcessId() };

    // SAFETY: `GetActiveWindow` returns the calling thread's active window or null.
    let active = unsafe { GetActiveWindow() };
    if is_pid_match(active, pid, true) {
        return Some(active);
    }

    // SAFETY: `GetForegroundWindow` returns the system foreground window or null.
    let fg = unsafe { GetForegroundWindow() };
    if is_pid_match(fg, pid, true) {
        return Some(fg);
    }

    let mut state = EnumState {
        pid,
        primary: core::ptr::null_mut(),
        fallback: core::ptr::null_mut(),
    };
    // SAFETY: `enum_proc` only borrows `state` while `EnumWindows` runs synchronously.
    unsafe {
        EnumWindows(Some(enum_proc), (&raw mut state) as isize);
    }
    if !state.primary.is_null() {
        return Some(state.primary);
    }
    if !state.fallback.is_null() {
        return Some(state.fallback);
    }
    if is_pid_match(active, pid, false) {
        return Some(active);
    }
    None
}

#[cfg(target_os = "windows")]
fn query_window_monitor_work_rect(hwnd: Hwnd) -> Option<windows_sys::Win32::Foundation::RECT> {
    use windows_sys::Win32::Foundation::RECT;

    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    #[link(name = "user32")]
    extern "system" {
        fn MonitorFromWindow(hwnd: Hwnd, dw_flags: u32) -> *mut core::ffi::c_void;
        fn GetMonitorInfoW(hmonitor: *mut core::ffi::c_void, lpmi: *mut MonitorInfo) -> i32;
    }

    // SAFETY: `hwnd` is a live window handle owned by the current process.
    let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if hmon.is_null() {
        return None;
    }
    let mut info = MonitorInfo {
        cb_size: core::mem::size_of::<MonitorInfo>() as u32,
        rc_monitor: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rc_work: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dw_flags: 0,
    };
    // SAFETY: `info.cb_size` is set to `size_of::<MonitorInfo>()` and `hmon` is non-null.
    let ok = unsafe { GetMonitorInfoW(hmon, &raw mut info) };
    let work = info.rc_work;
    if ok != 0 && work.right > work.left && work.bottom > work.top {
        Some(work)
    } else {
        None
    }
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn frameless_subclass_proc(
    hwnd: Hwnd,
    msg: u32,
    wparam: usize,
    lparam: isize,
    _id_subclass: usize,
    _ref_data: usize,
) -> isize {
    use windows_sys::Win32::Foundation::RECT;

    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_NCDESTROY: u32 = 0x0082;
    const WM_NCCALCSIZE: u32 = 0x0083;
    const WM_NCHITTEST: u32 = 0x0084;
    const HTCLIENT: isize = 1;

    #[link(name = "comctl32")]
    extern "system" {
        fn DefSubclassProc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn RemoveWindowSubclass(hwnd: Hwnd, proc: SubclassProc, id_subclass: usize) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn GetWindowRect(hwnd: Hwnd, lp_rect: *mut RECT) -> i32;
        fn IsZoomed(hwnd: Hwnd) -> i32;
    }

    match msg {
        WM_ERASEBKGND => 1,
        WM_NCCALCSIZE => {
            if wparam != 0 && lparam != 0 && IsZoomed(hwnd) != 0 {
                if let Some(work) = query_window_monitor_work_rect(hwnd) {
                    // SAFETY: `lparam` points to `NCCALCSIZE_PARAMS` when `wparam != 0`.
                    let params = &mut *(lparam as *mut NccalcsizeParams);
                    params.rgrc[0] = work;
                }
            }
            0
        }
        WM_NCHITTEST => {
            if IsZoomed(hwnd) == 0 {
                let mut rect = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetWindowRect(hwnd, &raw mut rect) != 0 {
                    let x = (lparam & 0xFFFF) as i16 as i32;
                    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                    let border = scaled_resize_border_px(GetDpiForWindow(hwnd));
                    let bounds = (rect.left, rect.top, rect.right, rect.bottom);
                    classify_resize_hit(x, y, bounds, border).unwrap_or(HTCLIENT)
                } else {
                    HTCLIENT
                }
            } else {
                HTCLIENT
            }
        }
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(hwnd, frameless_subclass_proc, FRAMELESS_SUBCLASS_ID);
            let _ = SUBCLASSED_HWND.compare_exchange(
                hwnd as isize,
                0,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
            DefSubclassProc(hwnd, msg, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, msg, wparam, lparam),
    }
}

#[cfg(target_os = "windows")]
fn install_frameless_subclass(hwnd: Hwnd) -> bool {
    const GWL_STYLE: i32 = -16;
    const WS_MAXIMIZEBOX: i32 = 0x0001_0000;
    const WS_MINIMIZEBOX: i32 = 0x0002_0000;
    const WS_THICKFRAME: i32 = 0x0004_0000;
    const WS_SYSMENU: i32 = 0x0008_0000;
    const WS_CAPTION: i32 = 0x00C0_0000;
    const REQUIRED_STYLE: i32 =
        WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX | WS_SYSMENU | WS_CAPTION;

    #[link(name = "comctl32")]
    extern "system" {
        fn SetWindowSubclass(
            hwnd: Hwnd,
            proc: SubclassProc,
            id_subclass: usize,
            ref_data: usize,
        ) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongW(hwnd: Hwnd, index: i32) -> i32;
        fn SetWindowLongW(hwnd: Hwnd, index: i32, new_long: i32) -> i32;
    }

    let raw = hwnd as isize;
    let mut frame_changed = false;

    if SUBCLASSED_HWND.load(Ordering::Acquire) != raw {
        // SAFETY: `hwnd` is a verified top-level window owned by the current process.
        let ok =
            unsafe { SetWindowSubclass(hwnd, frameless_subclass_proc, FRAMELESS_SUBCLASS_ID, 0) };
        if ok != 0 {
            SUBCLASSED_HWND.store(raw, Ordering::Release);
            frame_changed = true;
        }
    }

    if SUBCLASSED_HWND.load(Ordering::Acquire) == raw {
        // SAFETY: `hwnd` is owned by the current process and `GWL_STYLE` is a 32-bit bitmask.
        let cur_style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
        let desired_style = cur_style | REQUIRED_STYLE;
        if desired_style != cur_style {
            // SAFETY: Adding standard frame styles is safe because our subclass handles
            // `WM_NCCALCSIZE` to keep the window frameless while enabling DWM shadows & resize.
            unsafe {
                SetWindowLongW(hwnd, GWL_STYLE, desired_style);
            }
            frame_changed = true;
        }
    }

    frame_changed
}

#[cfg(target_os = "windows")]
fn apply_win11_chrome_to_hwnd(hwnd: Hwnd, dark: bool, maximized: bool) {
    const DWMWA_USE_IMMERSIVE_DARK_MODE_PRE20H1: u32 = 19;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWCP_DONOTROUND: u32 = 1;
    const DWMWCP_ROUND: u32 = 2;
    const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;
    // Win32 COLORREF uses 0x00BBGGRR layout: Dark #2C3340, Light #D0CED8.
    const DWM_BORDER_DARK_BGR: u32 = 0x0040_332C;
    const DWM_BORDER_LIGHT_BGR: u32 = 0x00D8_CED0;

    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;

    #[repr(C)]
    struct DwmMargins {
        left: i32,
        right: i32,
        top: i32,
        bottom: i32,
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: Hwnd,
            dw_attribute: u32,
            pv_attribute: *const core::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
        fn DwmExtendFrameIntoClientArea(hwnd: Hwnd, p_mar_inset: *const DwmMargins) -> i32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn SetWindowPos(
            hwnd: Hwnd,
            hwnd_insert_after: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
    }

    let frame_changed = install_frameless_subclass(hwnd);

    let corner_pref: u32 = if maximized {
        DWMWCP_DONOTROUND
    } else {
        DWMWCP_ROUND
    };
    let dark_val: u32 = u32::from(dark);
    let border_color: u32 = if maximized {
        DWMWA_COLOR_NONE
    } else if dark {
        DWM_BORDER_DARK_BGR
    } else {
        DWM_BORDER_LIGHT_BGR
    };
    let margins = DwmMargins {
        left: 0,
        right: 0,
        top: 0,
        bottom: if maximized { 0 } else { 1 },
    };

    // SAFETY: `hwnd` is owned by the current process and each pointer matches the Win32 DWM ABI.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corner_pref).cast::<core::ffi::c_void>(),
            core::mem::size_of::<u32>() as u32,
        );
        let dark_hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark_val).cast::<core::ffi::c_void>(),
            core::mem::size_of::<u32>() as u32,
        );
        if dark_hr != 0 {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE_PRE20H1,
                (&raw const dark_val).cast::<core::ffi::c_void>(),
                core::mem::size_of::<u32>() as u32,
            );
        }
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&raw const border_color).cast::<core::ffi::c_void>(),
            core::mem::size_of::<u32>() as u32,
        );
        let _ = DwmExtendFrameIntoClientArea(hwnd, &raw const margins);
        if frame_changed {
            let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            let _ = SetWindowPos(hwnd, core::ptr::null_mut(), 0, 0, 0, 0, flags);
        }
    }
}

/// Opens a native OS folder selection dialog and returns the selected directory path.
///
/// Blocking call — invoke from a background thread when calling from an immediate-mode UI loop.
pub fn pick_folder_dialog(initial_dir: Option<&Path>, title: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use crate::apply_no_window_std;
        use std::process::{Command, Stdio};

        const PS_SCRIPT_PARTS: &[&str] = &[
            "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); ",
            "Add-Type -AssemblyName System.Windows.Forms; ",
            "[System.Windows.Forms.Application]::EnableVisualStyles(); ",
            "$dlg = New-Object System.Windows.Forms.FolderBrowserDialog; ",
            "$dlg.ShowNewFolderButton = $true; ",
            "if ($dlg.PSObject.Properties['UseDescriptionForTitle']) { ",
            "$dlg.UseDescriptionForTitle = $true }; ",
            "if ($env:GEMINI_DOCK_DIALOG_TITLE) { ",
            "$dlg.Description = $env:GEMINI_DOCK_DIALOG_TITLE }; ",
            "if ($env:GEMINI_DOCK_DIALOG_INIT -and ",
            "(Test-Path -LiteralPath $env:GEMINI_DOCK_DIALOG_INIT)) { ",
            "$dlg.SelectedPath = $env:GEMINI_DOCK_DIALOG_INIT }; ",
            "$owner = New-Object System.Windows.Forms.Form -Property @{ TopMost = $true }; ",
            "if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK ",
            "-and $dlg.SelectedPath) { [Console]::Out.Write($dlg.SelectedPath) }; ",
            "$owner.Dispose(); $dlg.Dispose()",
        ];
        let ps_script = PS_SCRIPT_PARTS.concat();

        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-STA", "-Command", &ps_script])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let clean_title = title.replace(['\r', '\n'], " ");
        if !clean_title.trim().is_empty() {
            cmd.env("GEMINI_DOCK_DIALOG_TITLE", clean_title.trim());
        } else {
            cmd.env_remove("GEMINI_DOCK_DIALOG_TITLE");
        }
        if let Some(dir) = initial_dir.filter(|p| p.exists()) {
            cmd.env("GEMINI_DOCK_DIALOG_INIT", dir);
        } else {
            cmd.env_remove("GEMINI_DOCK_DIALOG_INIT");
        }
        apply_no_window_std(&mut cmd);

        let out = cmd.output().ok()?;
        parse_dialog_output_bytes(out.status.success(), &out.stdout)
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::{Command, Stdio};

        let clean_title = title.replace(['\r', '\n'], " ");
        let trimmed_title = clean_title.trim();

        let try_zenity = || -> Option<Option<PathBuf>> {
            let mut zenity = Command::new("zenity");
            zenity.args(["--file-selection", "--directory"]);
            if !trimmed_title.is_empty() {
                zenity.arg(format!("--title={trimmed_title}"));
            }
            if let Some(dir) = initial_dir.filter(|p| p.exists()) {
                let mut dir_str = dir.to_string_lossy().into_owned();
                if !dir_str.ends_with('/') {
                    dir_str.push('/');
                }
                zenity.arg(format!("--filename={dir_str}"));
            }
            zenity
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            let out = zenity.output().ok()?;
            Some(parse_dialog_output_bytes(out.status.success(), &out.stdout))
        };

        let try_kdialog = || -> Option<Option<PathBuf>> {
            let mut kdialog = Command::new("kdialog");
            kdialog.arg("--getexistingdirectory");
            if let Some(dir) = initial_dir.filter(|p| p.exists()) {
                kdialog.arg(dir);
            } else {
                kdialog.arg(".");
            }
            if !trimmed_title.is_empty() {
                kdialog.args(["--title", trimmed_title]);
            }
            kdialog
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            let out = kdialog.output().ok()?;
            Some(parse_dialog_output_bytes(out.status.success(), &out.stdout))
        };

        let prefer_kde = std::env::var("XDG_CURRENT_DESKTOP")
            .map(|v| v.to_ascii_lowercase().contains("kde"))
            .unwrap_or(false);
        if prefer_kde {
            if let Some(res) = try_kdialog() {
                return res;
            }
            try_zenity().flatten()
        } else {
            if let Some(res) = try_zenity() {
                return res;
            }
            try_kdialog().flatten()
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = (initial_dir, title);
        None
    }
}

#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn parse_dialog_output_bytes(success: bool, stdout: &[u8]) -> Option<PathBuf> {
    if !success {
        return None;
    }
    let raw = String::from_utf8_lossy(stdout);
    let trimmed = raw.trim().trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(PathBuf::from(trimmed))
    }
}

#[cfg(any(target_os = "windows", test))]
fn strip_windows_verbatim_prefix(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(clean) = raw.strip_prefix(r"\\?\") {
        clean.to_string()
    } else {
        raw.into_owned()
    }
}

/// Opens a directory in the OS file manager, or reveals/highlights a file in its parent folder.
///
/// - Windows: `explorer.exe /select,"<path>"` for files, `explorer.exe "<dir>"` for folders
///   (with any `\\?\` verbatim prefix stripped so Explorer never rejects canonicalized paths).
/// - macOS: `open -R <file>` or `open <dir>`.
/// - Linux/other Unix: `xdg-open <dir>` (opens the parent directory when given a file).
pub fn open_in_file_manager(path: &Path) -> Result<(), PlatformError> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};

        let mut cmd = Command::new("explorer.exe");
        if path.is_file() {
            let clean = strip_windows_verbatim_prefix(path).replace('"', "");
            cmd.raw_arg(format!("/select,\"{clean}\""));
        } else if path.is_dir() {
            let clean = strip_windows_verbatim_prefix(path);
            cmd.arg(clean);
        } else if let Some(parent) = path.parent().filter(|p| p.is_dir()) {
            let clean = strip_windows_verbatim_prefix(parent);
            cmd.arg(clean);
        } else {
            return Err(PlatformError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("path does not exist: {}", path.display()),
            )));
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(PlatformError::Io)?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};

        let mut cmd = Command::new("open");
        if path.is_file() {
            cmd.arg("-R").arg(path);
        } else if path.is_dir() {
            cmd.arg(path);
        } else if let Some(parent) = path.parent().filter(|p| p.is_dir()) {
            cmd.arg(parent);
        } else {
            return Err(PlatformError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("path does not exist: {}", path.display()),
            )));
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(PlatformError::Io)?;
        Ok(())
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::process::{Command, Stdio};

        let target = if path.is_file() {
            path.parent().unwrap_or(path)
        } else if path.is_dir() {
            path
        } else if let Some(parent) = path.parent().filter(|p| p.is_dir()) {
            parent
        } else {
            return Err(PlatformError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("path does not exist: {}", path.display()),
            )));
        };
        Command::new("xdg-open")
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(PlatformError::Io)?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", unix)))]
    {
        let _ = path;
        Err(PlatformError::SpawnFailed(
            "file manager launch not supported on this platform".to_string(),
        ))
    }
}

/// Returns `true` when running inside a Linux Wayland session (`WAYLAND_DISPLAY` or
/// `XDG_SESSION_TYPE=wayland`), where compositors restrict global hotkeys and window placement.
pub fn is_wayland_session() -> bool {
    #[cfg(target_os = "linux")]
    {
        let has_display = std::env::var("WAYLAND_DISPLAY")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
        let is_type = std::env::var("XDG_SESSION_TYPE")
            .map(|v| v.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false);
        has_display || is_type
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Detects whether another application (e.g. fullscreen game or presentation) is currently
/// running in exclusive/presentation fullscreen mode so `gemini-dock` can yield Always-on-top.
pub fn is_other_app_fullscreen() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::Shell::{
            SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
        };
        let mut state: i32 = 0;
        // SAFETY: `state` is a valid out-parameter pointer for `SHQueryUserNotificationState`.
        let hr = unsafe { SHQueryUserNotificationState(&raw mut state) };
        if hr == 0 {
            return state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE;
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Manages customizable global hotkey registration for toggling the sidebar.
///
/// Automatically unregisters the hotkey on [`Drop`] so re-registering a new or
/// identical shortcut from Settings never fails with a duplicate registration error.
pub struct GlobalHotkeyHandle {
    manager: GlobalHotKeyManager,
    hotkey: HotKey,
    spec: String,
}

impl GlobalHotkeyHandle {
    /// Registers the default `Alt+Space` global shortcut.
    pub fn register_default() -> Result<Self, PlatformError> {
        Self::register("Alt+Space")
    }

    /// Registers a custom shortcut string (e.g. `"Alt+Space"`, `"Ctrl+Shift+G"`, `"F9"`).
    pub fn register(spec: &str) -> Result<Self, PlatformError> {
        let hotkey = parse_hotkey_spec(spec)
            .ok_or_else(|| PlatformError::HotkeyFailed(format!("unsupported hotkey: {spec}")))?;
        let manager =
            GlobalHotKeyManager::new().map_err(|e| PlatformError::HotkeyFailed(e.to_string()))?;
        manager
            .register(hotkey)
            .map_err(|e| PlatformError::HotkeyFailed(e.to_string()))?;
        Ok(Self {
            manager,
            hotkey,
            spec: spec.to_string(),
        })
    }

    /// Rebinds this handle in-place to a new shortcut string, rolling back if registration fails.
    pub fn rebind(&mut self, new_spec: &str) -> Result<u32, PlatformError> {
        let next = parse_hotkey_spec(new_spec).ok_or_else(|| {
            PlatformError::HotkeyFailed(format!("unsupported hotkey: {new_spec}"))
        })?;
        let prev = self.hotkey;
        let _ = self.manager.unregister(prev);
        if let Err(e) = self.manager.register(next) {
            let _ = self.manager.register(prev);
            return Err(PlatformError::HotkeyFailed(e.to_string()));
        }
        self.hotkey = next;
        self.spec = new_spec.to_string();
        Ok(self.hotkey.id())
    }

    pub fn hotkey_id(&self) -> u32 {
        self.hotkey.id()
    }

    pub fn spec(&self) -> &str {
        &self.spec
    }
}

impl Drop for GlobalHotkeyHandle {
    fn drop(&mut self) {
        let _ = self.manager.unregister(self.hotkey);
    }
}

/// Non-blocking poll for a `Pressed` global hotkey event matching `hotkey_id`.
///
/// Drains any queued events and returns `true` if the target hotkey was pressed.
pub fn try_recv_hotkey_event(hotkey_id: u32) -> bool {
    let rx = GlobalHotKeyEvent::receiver();
    let mut matched = false;
    while let Ok(ev) = rx.try_recv() {
        if ev.id == hotkey_id && ev.state == HotKeyState::Pressed {
            matched = true;
        }
    }
    matched
}

/// Handle to a background global-hotkey listener thread consuming 0% CPU while idle.
pub struct HotkeyListener {
    active_id: Arc<AtomicU32>,
    stopped: Arc<AtomicBool>,
}

impl HotkeyListener {
    /// Updates the hotkey ID that wakes the listener callback (`0` disables triggering).
    pub fn set_hotkey_id(&self, hotkey_id: u32) {
        self.active_id.store(hotkey_id, Ordering::SeqCst);
    }

    /// Disables further callback invocations.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        self.active_id.store(0, Ordering::SeqCst);
    }
}

impl Drop for HotkeyListener {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Spawns a lightweight background thread blocked on `GlobalHotKeyEvent::receiver().recv()`.
///
/// Consumes 0% idle CPU and invokes `on_trigger` only on `HotKeyState::Pressed` matching
/// the currently active hotkey ID, allowing a hidden or minimized window to wake immediately.
pub fn spawn_hotkey_listener<F>(initial_hotkey_id: u32, on_trigger: F) -> HotkeyListener
where
    F: Fn() + Send + 'static,
{
    let active_id = Arc::new(AtomicU32::new(initial_hotkey_id));
    let stopped = Arc::new(AtomicBool::new(false));
    let id_ref = Arc::clone(&active_id);
    let stop_ref = Arc::clone(&stopped);

    let _ = std::thread::Builder::new()
        .name("gemini-dock-hotkey".into())
        .spawn(move || {
            let rx = GlobalHotKeyEvent::receiver();
            while let Ok(ev) = rx.recv() {
                if stop_ref.load(Ordering::SeqCst) {
                    break;
                }
                let expected = id_ref.load(Ordering::SeqCst);
                if expected != 0 && ev.id == expected && ev.state == HotKeyState::Pressed {
                    on_trigger();
                }
            }
        });

    HotkeyListener { active_id, stopped }
}

pub fn parse_hotkey_spec(spec: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut code: Option<Code> = None;

    for raw_part in spec.split('+') {
        let part = raw_part.trim().to_ascii_lowercase();
        if part.is_empty() {
            return None;
        }
        match part.as_str() {
            "alt" => mods |= Modifiers::ALT,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "super" | "win" | "meta" | "cmd" => mods |= Modifiers::SUPER,
            key => {
                if code.is_some() {
                    return None;
                }
                code = Some(parse_key_code(key)?);
            }
        }
    }

    let key = code?;
    let mods_opt = if mods.is_empty() { None } else { Some(mods) };
    Some(HotKey::new(mods_opt, key))
}

fn parse_key_code(key: &str) -> Option<Code> {
    let c = match key {
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "space" => Code::Space,
        "tab" => Code::Tab,
        "enter" | "return" => Code::Enter,
        "escape" | "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "delete" | "del" => Code::Delete,
        "insert" | "ins" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" | "pgup" => Code::PageUp,
        "pagedown" | "pgdn" => Code::PageDown,
        "up" | "arrowup" => Code::ArrowUp,
        "down" | "arrowdown" => Code::ArrowDown,
        "left" | "arrowleft" => Code::ArrowLeft,
        "right" | "arrowright" => Code::ArrowRight,
        "backquote" | "`" | "tilde" => Code::Backquote,
        "minus" | "-" => Code::Minus,
        "equal" | "=" => Code::Equal,
        "bracketleft" | "[" => Code::BracketLeft,
        "bracketright" | "]" => Code::BracketRight,
        "backslash" | "\\" => Code::Backslash,
        "semicolon" | ";" => Code::Semicolon,
        "quote" | "'" => Code::Quote,
        "comma" | "," => Code::Comma,
        "period" | "." => Code::Period,
        "slash" | "/" => Code::Slash,
        _ => return None,
    };
    Some(c)
}

/// Computes the right-edge sidebar rectangle in **logical points** for the current monitor's
/// work area, properly accounting for Per-Monitor DPI scaling (`pixels_per_point`).
///
/// On Windows, resolves the monitor under the cursor via `MonitorFromPoint` + `GetMonitorInfoW`
/// and falls back to `SPI_GETWORKAREA`, converting physical work-area pixels into logical points
/// so `ViewportCommand::OuterPosition` / `InnerSize` docks flush to the right edge at 100%,
/// 125%, 150%, and 200% scaling without overflowing off-screen.
pub fn right_dock_rect(width_pt: f32, docked: bool, pixels_per_point: f32) -> SidebarRect {
    right_dock_rect_for_monitor(width_pt, docked, pixels_per_point, None)
}

/// Computes the right-edge sidebar rectangle in logical points, honoring an optional viewport
/// `monitor_size_pt` (`(width, height)` in logical points) on Linux/non-Windows so 1366x768,
/// 1080p@150% DPI, and 4K screens never fall back to a hardcoded `1920x1040` rect.
pub fn right_dock_rect_for_monitor(
    width_pt: f32,
    docked: bool,
    pixels_per_point: f32,
    monitor_size_pt: Option<(f32, f32)>,
) -> SidebarRect {
    let ppp = if pixels_per_point.is_finite() && pixels_per_point > 0.25 {
        pixels_per_point
    } else {
        1.0
    };

    #[cfg(target_os = "windows")]
    {
        if let Some((left, top, right, bottom)) = query_current_monitor_work_area_px() {
            return compute_right_dock_from_work_area_px(
                WorkAreaPx {
                    left: left as f32,
                    top: top as f32,
                    right: right as f32,
                    bottom: bottom as f32,
                },
                width_pt,
                docked,
                ppp,
            );
        }
    }

    let (mon_w_pt, mon_h_pt) = match monitor_size_pt {
        Some((w, h)) if w.is_finite() && h.is_finite() && w >= 400.0 && h >= 400.0 => {
            (w, (h - 40.0).max(480.0))
        }
        _ => (1920.0, 1040.0),
    };

    compute_right_dock_from_work_area_px(
        WorkAreaPx {
            left: 0.0,
            top: 0.0,
            right: mon_w_pt * ppp,
            bottom: mon_h_pt * ppp,
        },
        width_pt,
        docked,
        ppp,
    )
}

#[derive(Debug, Clone, Copy)]
struct WorkAreaPx {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

fn compute_right_dock_from_work_area_px(
    work: WorkAreaPx,
    width_pt: f32,
    docked: bool,
    pixels_per_point: f32,
) -> SidebarRect {
    let ppp = if pixels_per_point.is_finite() && pixels_per_point > 0.25 {
        pixels_per_point
    } else {
        1.0
    };
    let left_pt = work.left / ppp;
    let top_pt = work.top / ppp;
    let right_pt = work.right / ppp;
    let bottom_pt = work.bottom / ppp;

    let work_w_pt = (right_pt - left_pt).max(360.0);
    let work_h_pt = (bottom_pt - top_pt).max(480.0);

    let margin = if docked { 0.0 } else { 12.0 };
    let max_fit_w = (work_w_pt - margin * 2.0).max(360.0);
    let width = width_pt.clamp(360.0, 460.0).min(max_fit_w);
    let height = (work_h_pt - margin * 2.0).max(480.0);
    let x = (right_pt - width - margin).max(left_pt);
    let y = top_pt + margin;

    SidebarRect {
        x,
        y,
        width,
        height,
    }
}

#[cfg(target_os = "windows")]
fn query_current_monitor_work_area_px() -> Option<(i32, i32, i32, i32)> {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, SystemParametersInfoW, SPI_GETWORKAREA,
    };

    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    #[link(name = "user32")]
    extern "system" {
        fn MonitorFromPoint(pt: POINT, dw_flags: u32) -> *mut core::ffi::c_void;
        fn GetMonitorInfoW(hmonitor: *mut core::ffi::c_void, lpmi: *mut MonitorInfo) -> i32;
    }

    let mut pt = POINT { x: 0, y: 0 };
    // SAFETY: `pt` is valid writable memory for `GetCursorPos`.
    let got_cursor = unsafe { GetCursorPos(&raw mut pt) };
    if got_cursor != 0 {
        // SAFETY: `MonitorFromPoint` accepts any screen point and returns a valid HMONITOR or null.
        let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        if !hmon.is_null() {
            let mut info = MonitorInfo {
                cb_size: core::mem::size_of::<MonitorInfo>() as u32,
                rc_monitor: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                rc_work: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                dw_flags: 0,
            };
            // SAFETY: `info.cb_size` is set to `size_of::<MonitorInfo>()` and `hmon` is non-null.
            let ok = unsafe { GetMonitorInfoW(hmon, &raw mut info) };
            if ok != 0
                && info.rc_work.right > info.rc_work.left
                && info.rc_work.bottom > info.rc_work.top
            {
                return Some((
                    info.rc_work.left,
                    info.rc_work.top,
                    info.rc_work.right,
                    info.rc_work.bottom,
                ));
            }
        }
    }

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    // SAFETY: `rect` is valid writable memory matching `SPI_GETWORKAREA`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            (&raw mut rect).cast::<core::ffi::c_void>(),
            0,
        )
    };
    if ok != 0 && rect.right > rect.left && rect.bottom > rect.top {
        return Some((rect.left, rect.top, rect.right, rect.bottom));
    }

    None
}

struct MetricsCache {
    last_sample: Option<Instant>,
    cached: SystemMetrics,
}

/// Native sidebar window operations and 2-second cached metrics sampler.
pub struct NativeWindowOps {
    cache: Mutex<MetricsCache>,
}

impl Default for NativeWindowOps {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeWindowOps {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(MetricsCache {
                last_sample: None,
                cached: SystemMetrics::default(),
            }),
        }
    }

    /// Computes the DPI-aware right-docked rectangle in logical points.
    pub fn compute_sidebar_rect_dpi(
        &self,
        width_pt: f32,
        docked: bool,
        pixels_per_point: f32,
    ) -> SidebarRect {
        right_dock_rect(width_pt, docked, pixels_per_point)
    }
}

impl SidebarWindowOps for NativeWindowOps {
    fn compute_sidebar_rect(&self, width_px: f32, docked: bool) -> SidebarRect {
        right_dock_rect(width_px, docked, 1.0)
    }

    fn apply_window_mode(&self, hwnd_raw: Option<isize>, rect: SidebarRect, always_on_top: bool) {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW,
            };

            if let Some(hwnd) = hwnd_raw {
                if hwnd != 0 {
                    let effective_top = always_on_top && !is_other_app_fullscreen();
                    let insert_after = if effective_top {
                        HWND_TOPMOST
                    } else {
                        HWND_NOTOPMOST
                    };
                    // SAFETY: Caller supplies a valid native HWND.
                    unsafe {
                        SetWindowPos(
                            hwnd as *mut core::ffi::c_void,
                            insert_after,
                            rect.x as i32,
                            rect.y as i32,
                            rect.width as i32,
                            rect.height as i32,
                            SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                    }
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = (hwnd_raw, rect, always_on_top);
        }
    }

    fn sample_metrics(&self) -> SystemMetrics {
        let mut guard = match self.cache.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(last) = guard.last_sample {
            if last.elapsed() < Duration::from_secs(2) {
                return guard.cached;
            }
        }

        let metrics = SystemMetrics {
            process_ram_mb: read_process_ram_mb(),
            process_cpu_pct: 0.0,
            gpu_util_pct: None,
        };
        guard.last_sample = Some(Instant::now());
        guard.cached = metrics;
        metrics
    }
}

fn read_process_ram_mb() -> f32 {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { core::mem::zeroed() };
        counters.cb = core::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        // SAFETY: `GetCurrentProcess()` returns a valid pseudo-handle and `counters` is initialized.
        let ok =
            unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &raw mut counters, counters.cb) };
        if ok != 0 {
            return counters.WorkingSetSize as f32 / (1024.0 * 1024.0);
        }
        0.0
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(statm) = std::fs::read_to_string("/proc/self/statm") {
            let mut parts = statm.split_whitespace();
            let _total_pages = parts.next();
            if let Some(rss_pages_str) = parts.next() {
                if let Ok(rss_pages) = rss_pages_str.parse::<u64>() {
                    // SAFETY: `_SC_PAGESIZE` is a standard POSIX sysconf query.
                    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as u64;
                    return (rss_pages * page_size) as f32 / (1024.0 * 1024.0);
                }
            }
        }
        0.0
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_rect_clamps_width() {
        let ops = NativeWindowOps::new();
        let rect = ops.compute_sidebar_rect(400.0, true);
        assert!((rect.width - 400.0).abs() < f32::EPSILON);
        assert!(rect.height >= 480.0);
    }

    #[test]
    fn right_dock_rect_scales_across_dpis() {
        let fhd = WorkAreaPx {
            left: 0.0,
            top: 0.0,
            right: 1920.0,
            bottom: 1040.0,
        };
        // 1920x1040 @ 100% DPI -> logical 1920x1040, right-docked 390pt -> x = 1530
        let r100 = compute_right_dock_from_work_area_px(fhd, 390.0, true, 1.0);
        assert!((r100.x - 1530.0).abs() < 0.01);
        assert!((r100.width - 390.0).abs() < 0.01);
        assert!((r100.height - 1040.0).abs() < 0.01);

        // 1920x1040 @ 125% DPI -> logical 1536x832, right-docked 390pt -> x = 1146
        let r125 = compute_right_dock_from_work_area_px(fhd, 390.0, true, 1.25);
        assert!((r125.x - 1146.0).abs() < 0.01);
        assert!(((r125.x + r125.width) * 1.25 - 1920.0).abs() < 0.1);
        assert!((r125.height - 832.0).abs() < 0.01);

        // 2560x1380 @ 150% DPI -> logical 1706.67x920, right-docked 390pt -> flush right
        let qhd = WorkAreaPx {
            left: 0.0,
            top: 0.0,
            right: 2560.0,
            bottom: 1380.0,
        };
        let r150 = compute_right_dock_from_work_area_px(qhd, 390.0, true, 1.5);
        assert!(((r150.x + r150.width) * 1.5 - 2560.0).abs() < 0.1);
        assert!((r150.height - 920.0).abs() < 0.01);

        // 3840x2080 @ 200% DPI -> logical 1920x1040
        let uhd = WorkAreaPx {
            left: 0.0,
            top: 0.0,
            right: 3840.0,
            bottom: 2080.0,
        };
        let r200 = compute_right_dock_from_work_area_px(uhd, 390.0, true, 2.0);
        assert!((r200.x - 1530.0).abs() < 0.01);
        assert!((r200.height - 1040.0).abs() < 0.01);

        // Secondary monitor shifted right (1920..3840 @ 100%)
        let secondary = WorkAreaPx {
            left: 1920.0,
            top: 0.0,
            right: 3840.0,
            bottom: 1040.0,
        };
        let r_sec = compute_right_dock_from_work_area_px(secondary, 390.0, true, 1.0);
        assert!((r_sec.x - 3450.0).abs() < 0.01);
    }

    #[test]
    fn parses_expanded_custom_hotkeys() {
        assert!(parse_hotkey_spec("Alt+Space").is_some());
        assert!(parse_hotkey_spec("Ctrl+Shift+G").is_some());
        assert!(parse_hotkey_spec("Alt+G").is_some());
        assert!(parse_hotkey_spec("Ctrl+Alt+A").is_some());
        assert!(parse_hotkey_spec("Ctrl+Shift+Z").is_some());
        assert!(parse_hotkey_spec("Alt+0").is_some());
        assert!(parse_hotkey_spec("Ctrl+9").is_some());
        assert!(parse_hotkey_spec("F1").is_some());
        assert!(parse_hotkey_spec("Ctrl+F12").is_some());
        assert!(parse_hotkey_spec("Alt+Tab").is_some());
        assert!(parse_hotkey_spec("Ctrl+`").is_some());
        assert!(parse_hotkey_spec("Super+Shift+Backquote").is_some());

        assert!(parse_hotkey_spec("InvalidKey").is_none());
        assert!(parse_hotkey_spec("Alt+UnknownKey").is_none());
        assert!(parse_hotkey_spec("Alt+").is_none());
        assert!(parse_hotkey_spec("Ctrl+A+B").is_none());
    }

    #[test]
    fn metrics_sample_returns_non_negative_ram() {
        let ops = NativeWindowOps::new();
        let m = ops.sample_metrics();
        assert!(m.process_ram_mb >= 0.0);
    }

    #[test]
    fn parse_dialog_output_handles_utf8_and_cancel() {
        assert_eq!(
            parse_dialog_output_bytes(true, "E:\\재미나이\\gemini-dock\r\n".as_bytes()),
            Some(PathBuf::from("E:\\재미나이\\gemini-dock"))
        );
        assert_eq!(
            parse_dialog_output_bytes(true, "\u{feff}C:\\Users\\dev\\Docs\n".as_bytes()),
            Some(PathBuf::from("C:\\Users\\dev\\Docs"))
        );
        assert_eq!(parse_dialog_output_bytes(true, b"   \n"), None);
        assert_eq!(parse_dialog_output_bytes(false, b"C:\\Users\\dev"), None);
    }

    #[test]
    fn apply_win11_window_chrome_is_safe_without_window() {
        let _ = apply_win11_window_chrome(true);
        let _ = apply_win11_window_chrome_ex(false, true);
    }

    #[test]
    fn classify_resize_hit_covers_all_eight_edges_and_interior() {
        let rect = (100, 200, 900, 800);
        let hit = |x, y| classify_resize_hit(x, y, rect, 8);

        // Four corners
        assert_eq!(hit(100, 200), Some(HTTOPLEFT));
        assert_eq!(hit(107, 207), Some(HTTOPLEFT));
        assert_eq!(hit(899, 200), Some(HTTOPRIGHT));
        assert_eq!(hit(892, 207), Some(HTTOPRIGHT));
        assert_eq!(hit(100, 799), Some(HTBOTTOMLEFT));
        assert_eq!(hit(107, 792), Some(HTBOTTOMLEFT));
        assert_eq!(hit(899, 799), Some(HTBOTTOMRIGHT));
        assert_eq!(hit(892, 792), Some(HTBOTTOMRIGHT));

        // Four cardinal edges
        assert_eq!(hit(100, 500), Some(HTLEFT));
        assert_eq!(hit(107, 500), Some(HTLEFT));
        assert_eq!(hit(899, 500), Some(HTRIGHT));
        assert_eq!(hit(892, 500), Some(HTRIGHT));
        assert_eq!(hit(500, 200), Some(HTTOP));
        assert_eq!(hit(500, 207), Some(HTTOP));
        assert_eq!(hit(500, 799), Some(HTBOTTOM));
        assert_eq!(hit(500, 792), Some(HTBOTTOM));

        // Client interior (center + 1px inside every border)
        assert_eq!(hit(500, 500), None);
        assert_eq!(hit(108, 208), None);
        assert_eq!(hit(891, 208), None);
        assert_eq!(hit(108, 791), None);
        assert_eq!(hit(891, 791), None);

        // Outside window rect and degenerate inputs
        assert_eq!(hit(99, 500), None);
        assert_eq!(hit(901, 500), None);
        assert_eq!(hit(500, 199), None);
        assert_eq!(hit(500, 801), None);
        assert_eq!(classify_resize_hit(500, 500, rect, 0), None);
        let inverted = (900, 200, 100, 800);
        assert_eq!(classify_resize_hit(500, 500, inverted, 8), None);
    }

    #[test]
    fn classify_resize_hit_handles_negative_multimonitor_coords_and_dpi() {
        let left_monitor = (-1920, -1080, -800, -320);
        let hit = |x, y| classify_resize_hit(x, y, left_monitor, 10);

        assert_eq!(hit(-1920, -1080), Some(HTTOPLEFT));
        assert_eq!(hit(-801, -321), Some(HTBOTTOMRIGHT));
        assert_eq!(hit(-1915, -700), Some(HTLEFT));
        assert_eq!(hit(-1360, -700), None);

        assert_eq!(scaled_resize_border_px(0), 6);
        assert_eq!(scaled_resize_border_px(96), 6);
        assert_eq!(scaled_resize_border_px(120), 8);
        assert_eq!(scaled_resize_border_px(144), 9);
        assert_eq!(scaled_resize_border_px(192), 12);
    }

    #[test]
    fn strip_windows_verbatim_prefix_handles_drive_unc_and_unicode() {
        assert_eq!(
            strip_windows_verbatim_prefix(Path::new(r"\\?\E:\재미나이\gemini-dock\AGENTS.md")),
            r"E:\재미나이\gemini-dock\AGENTS.md"
        );
        assert_eq!(
            strip_windows_verbatim_prefix(Path::new(r"\\?\UNC\server\share\skills")),
            r"\\server\share\skills"
        );
        assert_eq!(
            strip_windows_verbatim_prefix(Path::new(r"C:\Users\dev\.gemini\skills")),
            r"C:\Users\dev\.gemini\skills"
        );
    }

    #[test]
    fn open_in_file_manager_rejects_missing_path() {
        let missing = Path::new("/definitely/nonexistent/gemini_dock_missing_dir_xyz/file.md");
        assert!(open_in_file_manager(missing).is_err());
    }
}
