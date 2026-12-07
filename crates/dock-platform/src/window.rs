use crate::{PlatformError, SidebarWindowOps};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const DEFAULT_SIDEBAR_WIDTH: f32 = 390.0;

/// Position and size of the right-edge sidebar window in logical pixels.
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

/// Detects whether another application (e.g. fullscreen game or video player) is currently
/// running in fullscreen mode so `gemini-dock` can automatically yield Always-on-top.
pub fn is_other_app_fullscreen() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::Shell::{
            SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
            QUNS_RUNNING_D3D_FULL_SCREEN,
        };
        let mut state: i32 = 0;
        // SAFETY: `state` is a valid out-parameter pointer for `SHQueryUserNotificationState`.
        let hr = unsafe { SHQueryUserNotificationState(&raw mut state) };
        if hr == 0 {
            return state == QUNS_BUSY
                || state == QUNS_RUNNING_D3D_FULL_SCREEN
                || state == QUNS_PRESENTATION_MODE;
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Manages customizable global hotkey registration for toggling the sidebar.
pub struct GlobalHotkeyHandle {
    _manager: GlobalHotKeyManager,
    hotkey_id: u32,
    spec: String,
}

impl GlobalHotkeyHandle {
    /// Registers the default `Alt+Space` global shortcut.
    pub fn register_default() -> Result<Self, PlatformError> {
        Self::register("Alt+Space")
    }

    /// Registers a custom shortcut string (e.g. `"Alt+Space"`, `"Ctrl+Shift+G"`, `"Alt+G"`).
    pub fn register(spec: &str) -> Result<Self, PlatformError> {
        let hotkey = parse_hotkey_spec(spec)
            .ok_or_else(|| PlatformError::HotkeyFailed(format!("unsupported hotkey: {spec}")))?;
        let manager =
            GlobalHotKeyManager::new().map_err(|e| PlatformError::HotkeyFailed(e.to_string()))?;
        manager
            .register(hotkey)
            .map_err(|e| PlatformError::HotkeyFailed(e.to_string()))?;
        Ok(Self {
            _manager: manager,
            hotkey_id: hotkey.id(),
            spec: spec.to_string(),
        })
    }

    pub fn hotkey_id(&self) -> u32 {
        self.hotkey_id
    }

    pub fn spec(&self) -> &str {
        &self.spec
    }
}

pub fn parse_hotkey_spec(spec: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut code: Option<Code> = None;
    for part in spec.split('+').map(|s| s.trim().to_ascii_lowercase()) {
        match part.as_str() {
            "alt" => mods |= Modifiers::ALT,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "super" | "win" | "meta" => mods |= Modifiers::SUPER,
            "space" => code = Some(Code::Space),
            "g" => code = Some(Code::KeyG),
            "d" => code = Some(Code::KeyD),
            "k" => code = Some(Code::KeyK),
            "j" => code = Some(Code::KeyJ),
            "backquote" | "`" => code = Some(Code::Backquote),
            _ => {}
        }
    }
    let key = code?;
    let mods_opt = if mods.is_empty() { None } else { Some(mods) };
    Some(HotKey::new(mods_opt, key))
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
}

impl SidebarWindowOps for NativeWindowOps {
    fn compute_sidebar_rect(&self, width_px: f32, docked: bool) -> SidebarRect {
        let width = width_px.clamp(360.0, 460.0);

        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::RECT;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SystemParametersInfoW, SPI_GETWORKAREA,
            };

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
            if ok != 0 {
                let margin = if docked { 0.0 } else { 12.0 };
                let height = ((rect.bottom - rect.top) as f32 - margin * 2.0).max(480.0);
                let x = (rect.right as f32 - width - margin).max(rect.left as f32);
                let y = rect.top as f32 + margin;
                return SidebarRect {
                    x,
                    y,
                    width,
                    height,
                };
            }
        }

        let margin = if docked { 0.0 } else { 16.0 };
        SidebarRect {
            x: (1920.0 - width - margin).max(0.0),
            y: margin,
            width,
            height: (1040.0 - margin * 2.0).max(600.0),
        }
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
    fn parses_custom_hotkeys() {
        assert!(parse_hotkey_spec("Alt+Space").is_some());
        assert!(parse_hotkey_spec("Ctrl+Shift+G").is_some());
        assert!(parse_hotkey_spec("Alt+G").is_some());
        assert!(parse_hotkey_spec("InvalidKey").is_none());
    }

    #[test]
    fn metrics_sample_returns_non_negative_ram() {
        let ops = NativeWindowOps::new();
        let m = ops.sample_metrics();
        assert!(m.process_ram_mb >= 0.0);
    }
}
