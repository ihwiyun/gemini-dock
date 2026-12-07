use crate::{PlatformError, SidebarWindowOps};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;
use serde::{Deserialize, Serialize};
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

    compute_right_dock_from_work_area_px(
        WorkAreaPx {
            left: 0.0,
            top: 0.0,
            right: 1920.0 * ppp,
            bottom: 1040.0 * ppp,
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

    #[repr(C)]
    #[allow(dead_code)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: RECT,
        rc_work: RECT,
        dw_flags: u32,
    }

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
}
