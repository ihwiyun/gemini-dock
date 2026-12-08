use crate::fonts;
use crate::i18n::{tr, Lang, Strings};
use crate::icons::{self, Icon};
use crate::markdown::{self, MarkdownLabels};
use crate::theme::{
    self, Palette, ThemeMode, CONTROL_HEIGHT, FONT_CHAT, FONT_CODE, FONT_CONTROL, FONT_META,
    FONT_SECTION, FONT_WELCOME, RADIUS_BTN, RADIUS_CARD, RADIUS_COMPOSER, RADIUS_MODAL,
    SPACE_CARD_GAP, SPACE_CARD_PAD, SPACE_CONTROL_GAP,
};
use dock_backend::{
    AntigravityCliBackend, BackendKind, ChatMessage, ChatRequest, GeminiCliBackend, MessageRole,
    OpenAiCompatConfig, QuotaFallbackChain, StreamEvent, GEMINI_CLI_INSTALL_CMD,
};
use dock_core::storage::list_workspace_entries;
use dock_core::{
    discover_agent_rules, format_active_context, search_workspace_files_cancellable,
    AgentRuleEntry, DiffPreview, FileHit, HistoryHit, McpRegistry, PendingApproval, SecretMatch,
    SecurityGuard, SessionRecord, SessionStore, SkillEntry, SkillLoader, SwarmOrchestrator,
    ToolOutput, ToolRegistry, WorkerStatus, WorkspaceFileEntry,
};
use dock_platform::{
    apply_no_window_std, apply_win11_window_chrome_ex, is_other_app_fullscreen, is_wayland_session,
    pick_folder_dialog, right_dock_rect_for_monitor, spawn_hotkey_listener, GlobalHotkeyHandle,
    HotkeyListener,
};
use egui::{
    Align, Align2, Color32, ColorImage, CursorIcon, Event, FontId, Frame, Id, ImeEvent, Key,
    LayerId, Layout, Margin, Modifiers, Order, Pos2, Rect, ResizeDirection, RichText, Rounding,
    ScrollArea, Sense, Stroke, TextureHandle, Vec2, ViewportCommand, WindowLevel,
};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc as std_mpsc, Arc};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

const DEFAULT_CONTEXT_LIMIT: u64 = 128_000;
const RESIZE_BORDER_PX: f32 = 5.5;
const COMPACT_BREAKPOINT: f32 = 720.0;
const TITLEBAR_HEIGHT: f32 = 40.0;
const SIDEBAR_EXPANDED_W: f32 = 222.0;
const SIDEBAR_COLLAPSED_W: f32 = 54.0;
const CHAT_MAX_WIDTH: f32 = 760.0;
const WIDE_DEFAULT_WIDTH: f32 = 1120.0;
const WIDE_DEFAULT_HEIGHT: f32 = 760.0;
const SIDEBAR_DOCK_WIDTH: f32 = 440.0;
const TOAST_DURATION_SECS: f32 = 2.8;
const COPY_BADGE_SECS: f64 = 1.6;
const MAX_THUMBNAIL_PX: u32 = 96;
const MODAL_SCROLL_RIGHT_PAD: f32 = 16.0;
const SETTINGS_MODAL_W: f32 = 820.0;
const SETTINGS_MODAL_H: f32 = 580.0;
const SETTINGS_RAIL_W: f32 = 204.0;

const MODEL_PRESETS: [(&str, &str, BackendKind); 4] = [
    ("Gemini 2.5 Pro", "gemini-2.5-pro", BackendKind::GeminiCli),
    (
        "Gemini 2.5 Flash",
        "gemini-2.5-flash",
        BackendKind::GeminiCli,
    ),
    (
        "Antigravity (agy)",
        "agy-default",
        BackendKind::AntigravityCli,
    ),
    ("Local AI", "local", BackendKind::LocalOpenAi),
];

#[derive(Debug, Default, Clone)]
pub struct LaunchOptions {
    pub screenshot_lang: Option<Lang>,
    pub screenshot_out: Option<PathBuf>,
    pub screenshot_state: Option<String>,
    pub screenshot_theme: Option<ThemeMode>,
    pub screenshot_width: Option<f32>,
    pub screenshot_height: Option<f32>,
}

/// Persisted lightweight key-value user preferences stored in local app data.
#[derive(Clone)]
pub struct AppSettings {
    pub lang: Option<Lang>,
    pub theme_mode: ThemeMode,
    pub backend_kind: Option<BackendKind>,
    pub model_id: String,
    pub hotkey_spec: String,
    pub fallback_enabled: bool,
    pub enter_to_send: bool,
    pub auto_edit: bool,
    pub secret_guard_enabled: bool,
    pub fullscreen_auto_yield: bool,
    pub allow_explicit_external_files: bool,
    pub allowed_roots: Vec<PathBuf>,
    pub gemini_api_key: Option<String>,
    pub local_base_url: String,
    pub local_model: String,
    pub local_api_key: Option<String>,
    pub workspace_root: Option<PathBuf>,
}

impl std::fmt::Debug for AppSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppSettings")
            .field("lang", &self.lang)
            .field("theme_mode", &self.theme_mode)
            .field("backend_kind", &self.backend_kind)
            .field("model_id", &self.model_id)
            .field("hotkey_spec", &self.hotkey_spec)
            .field("fallback_enabled", &self.fallback_enabled)
            .field("enter_to_send", &self.enter_to_send)
            .field("auto_edit", &self.auto_edit)
            .field("secret_guard_enabled", &self.secret_guard_enabled)
            .field("fullscreen_auto_yield", &self.fullscreen_auto_yield)
            .field(
                "allow_explicit_external_files",
                &self.allow_explicit_external_files,
            )
            .field("allowed_roots", &self.allowed_roots)
            .field(
                "gemini_api_key",
                &self.gemini_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("local_base_url", &self.local_base_url)
            .field("local_model", &self.local_model)
            .field(
                "local_api_key",
                &self.local_api_key.as_ref().map(|_| "[REDACTED]"),
            )
            .field("workspace_root", &self.workspace_root)
            .finish()
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        let local = OpenAiCompatConfig::default();
        Self {
            lang: None,
            theme_mode: ThemeMode::Dark,
            backend_kind: None,
            model_id: "gemini-2.5-pro".to_string(),
            hotkey_spec: "Alt+Space".to_string(),
            fallback_enabled: true,
            enter_to_send: true,
            auto_edit: false,
            secret_guard_enabled: true,
            fullscreen_auto_yield: true,
            allow_explicit_external_files: true,
            allowed_roots: Vec::new(),
            gemini_api_key: None,
            local_base_url: local.base_url,
            local_model: local.model,
            local_api_key: local.api_key,
            workspace_root: None,
        }
    }
}

impl AppSettings {
    pub fn config_path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        #[cfg(not(target_os = "windows"))]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty() && p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));

        base.map(|b| b.join("gemini-dock").join("settings.conf"))
    }

    pub fn exists() -> bool {
        Self::config_path().is_some_and(|p| p.is_file())
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match std::fs::read_to_string(path) {
            Ok(raw) => Self::parse(&raw),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
            }
        }
        let payload = self.serialize();
        let tmp_path = path.with_extension("conf.tmp");
        if write_private_file(&tmp_path, payload.as_bytes()).is_ok()
            && std::fs::rename(&tmp_path, &path).is_err()
        {
            let _ = write_private_file(&path, payload.as_bytes());
            let _ = std::fs::remove_file(&tmp_path);
        }
    }

    fn serialize(&self) -> String {
        let mut lines = Vec::new();
        if let Some(l) = self.lang {
            lines.push(format!("lang={}", l.code()));
        }
        lines.push(format!("theme={}", self.theme_mode.as_str()));
        if let Some(bk) = self.backend_kind {
            let tag = match bk {
                BackendKind::GeminiCli => "gemini",
                BackendKind::AntigravityCli => "agy",
                BackendKind::LocalOpenAi => "local",
            };
            lines.push(format!("backend={tag}"));
        }
        lines.push(format!("model_id={}", sanitize_val(&self.model_id)));
        lines.push(format!("hotkey={}", sanitize_val(&self.hotkey_spec)));
        lines.push(format!("fallback={}", self.fallback_enabled));
        lines.push(format!("enter_to_send={}", self.enter_to_send));
        lines.push(format!("auto_edit={}", self.auto_edit));
        lines.push(format!("secret_guard={}", self.secret_guard_enabled));
        lines.push(format!(
            "fullscreen_auto_yield={}",
            self.fullscreen_auto_yield
        ));
        lines.push(format!(
            "allow_external_files={}",
            self.allow_explicit_external_files
        ));
        for root in &self.allowed_roots {
            let clean = sanitize_val(&root.display().to_string());
            if !clean.is_empty() {
                lines.push(format!("allowed_root={clean}"));
            }
        }
        if let Some(ref k) = self.gemini_api_key {
            let clean = sanitize_val(k);
            if !clean.is_empty() {
                lines.push(format!("gemini_api_key={clean}"));
            }
        }
        lines.push(format!(
            "local_base_url={}",
            sanitize_val(&self.local_base_url)
        ));
        lines.push(format!("local_model={}", sanitize_val(&self.local_model)));
        if let Some(ref k) = self.local_api_key {
            let clean = sanitize_val(k);
            if !clean.is_empty() {
                lines.push(format!("local_api_key={clean}"));
            }
        }
        if let Some(ref ws) = self.workspace_root {
            lines.push(format!(
                "workspace_root={}",
                sanitize_val(&ws.display().to_string())
            ));
        }
        lines.join("\n") + "\n"
    }

    fn parse(raw: &str) -> Self {
        let mut cfg = Self::default();
        let clean_raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
        for line in clean_raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            let val = v.trim();
            match k.trim() {
                "lang" => cfg.lang = Lang::from_code(val),
                "theme" => cfg.theme_mode = ThemeMode::from_code(val),
                "backend" => {
                    cfg.backend_kind = match val {
                        "gemini" => Some(BackendKind::GeminiCli),
                        "agy" => Some(BackendKind::AntigravityCli),
                        "local" => Some(BackendKind::LocalOpenAi),
                        _ => None,
                    };
                }
                "model_id" if !val.is_empty() => cfg.model_id = val.to_string(),
                "hotkey" if !val.is_empty() => cfg.hotkey_spec = val.to_string(),
                "fallback" => cfg.fallback_enabled = val != "false",
                "enter_to_send" => cfg.enter_to_send = val != "false",
                "auto_edit" => cfg.auto_edit = val == "true",
                "secret_guard" => cfg.secret_guard_enabled = val != "false",
                "fullscreen_auto_yield" => cfg.fullscreen_auto_yield = val != "false",
                "allow_external_files" => cfg.allow_explicit_external_files = val != "false",
                "allowed_root" if !val.is_empty() => {
                    let p = PathBuf::from(val);
                    if !cfg.allowed_roots.iter().any(|r| same_path_entry(r, &p)) {
                        cfg.allowed_roots.push(p);
                    }
                }
                "gemini_api_key" if !val.is_empty() => cfg.gemini_api_key = Some(val.to_string()),
                "local_base_url" if !val.is_empty() => cfg.local_base_url = val.to_string(),
                "local_model" if !val.is_empty() => cfg.local_model = val.to_string(),
                "local_api_key" if !val.is_empty() => cfg.local_api_key = Some(val.to_string()),
                "workspace_root" if !val.is_empty() => {
                    let p = PathBuf::from(val);
                    if p.is_dir() {
                        cfg.workspace_root = Some(p);
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}

fn sanitize_val(raw: &str) -> String {
    raw.replace(['\r', '\n'], " ").trim().to_string()
}

fn user_home_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OverlayKind {
    None,
    Search,
    SkillsMcp,
    History,
    Settings(SettingsTab),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Account,
    Shortcuts,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FolderPickTarget {
    Workspace,
    AllowedRoot,
}

#[derive(Debug, Clone, Default)]
enum InstallState {
    #[default]
    Idle,
    Installing,
    Installed,
    NodeRequired,
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InspectorTab {
    Diff,
    Terminal,
}

#[derive(Clone)]
struct AttachmentChip {
    label: String,
    path: Option<PathBuf>,
    inline_text: Option<String>,
    texture: Option<TextureHandle>,
    is_temp_clipboard: bool,
}

#[derive(Debug, Clone)]
enum PopupItem {
    File(String),
    Skill {
        name: String,
        desc: String,
        origin: String,
        slash_trigger: bool,
    },
    Special(&'static str, &'static str),
    Slash(&'static str, &'static str),
}

#[allow(clippy::enum_variant_names)]
enum BgResult {
    SearchDone {
        seq: u64,
        history: Vec<HistoryHit>,
        files: Vec<FileHit>,
    },
    GitDiffDone {
        diff: String,
    },
    AutoEditDiffDone {
        worker_id: usize,
        diff: String,
    },
    WorkflowDispatchDone {
        prompt: String,
        chip_label: Option<String>,
        chip_text: Option<String>,
    },
    ErrorSnapDone {
        bundle: String,
        is_empty: bool,
    },
    ShellDone {
        cmd: String,
        result: Result<ToolOutput, String>,
    },
    BackendTestDone {
        kind: BackendKind,
        ok: bool,
        detail: String,
    },
    FolderPicked {
        target: FolderPickTarget,
        path: Option<PathBuf>,
    },
    GeminiInstallDone {
        ok: bool,
        node_missing: bool,
        detail: String,
    },
}

#[derive(Debug, Clone, Default)]
enum ConnTestState {
    #[default]
    Idle,
    Testing,
    Ok(String),
    Failed(String),
}

enum ChatAction {
    CopyText { msg_idx: usize, text: String },
    CopyHandoff { msg_idx: usize },
    RetryFrom(usize),
    UndoCheckpoint,
    StopActive,
    AllowShell(String),
    DenyShell,
    Toast(String),
}

pub struct GeminiDockApp {
    rt: Arc<Runtime>,
    egui_ctx: egui::Context,
    workspace_root: PathBuf,
    workspace_input: String,
    allowed_roots: Vec<PathBuf>,
    allow_explicit_external_files: bool,
    security_guard: SecurityGuard,
    lang: Lang,
    theme_mode: ThemeMode,
    backend_kind: BackendKind,
    model_id: String,
    gemini_api_key: Option<String>,
    gemini_api_key_input: String,
    local_config: OpenAiCompatConfig,
    local_api_key_input: String,
    fallback_chain: QuotaFallbackChain,
    enter_to_send: bool,
    auto_edit: bool,
    secret_guard_enabled: bool,
    fullscreen_auto_yield: bool,

    show_onboarding: bool,
    sidebar_collapsed: bool,
    swarm_active_session: bool,
    win11_chrome_applied: bool,
    last_chrome_maximized: bool,
    folder_picker_busy: bool,

    gemini_cli_ok: bool,
    agy_cli_ok: bool,
    gemini_install_state: InstallState,
    gemini_signin_hint_shown: bool,
    gemini_test: ConnTestState,
    agy_test: ConnTestState,
    local_test: ConnTestState,

    swarm: SwarmOrchestrator,
    tools: Option<Arc<ToolRegistry>>,
    agent_rules: Vec<AgentRuleEntry>,
    enabled_rule_paths: HashSet<PathBuf>,
    pinned_skill_names: HashSet<String>,
    skills: SkillLoader,
    mcp: McpRegistry,
    store: Option<SessionStore>,
    saved_sessions: Vec<SessionRecord>,
    workspace_entries: Vec<WorkspaceFileEntry>,

    event_tx: mpsc::Sender<(usize, StreamEvent)>,
    event_rx: mpsc::Receiver<(usize, StreamEvent)>,
    bg_tx: std_mpsc::Sender<BgResult>,
    bg_rx: std_mpsc::Receiver<BgResult>,

    overlay: OverlayKind,
    show_inspector: bool,
    inspector_tab: InspectorTab,
    always_on_top: bool,
    fullscreen_yielded: bool,
    last_fullscreen_check: Instant,
    docked_right: bool,
    is_maximized: bool,
    window_minimized: Arc<AtomicBool>,
    window_focused: Arc<AtomicBool>,

    hotkey_spec: String,
    hotkey_handle: Option<GlobalHotkeyHandle>,
    hotkey_listener: Option<HotkeyListener>,

    input: String,
    composer_focused_last_frame: bool,
    composer_needs_focus: bool,
    ime_composing: bool,
    term_cmd: String,
    term_running: bool,
    chips: Vec<AttachmentChip>,
    temp_clipboard_files: Vec<PathBuf>,
    popup_selected: usize,
    last_popup_query: String,

    pending_secret_hits: Vec<SecretMatch>,
    pending_secret_prompt: Option<String>,

    search_query: String,
    search_needs_focus: bool,
    search_selected: usize,
    search_seq: u64,
    search_in_flight: bool,
    search_cancel: Arc<AtomicBool>,
    search_history_hits: Vec<HistoryHit>,
    search_file_hits: Vec<FileHit>,

    copied_msg_idx: Option<(usize, f64)>,
    toast: Option<(String, Instant)>,

    // Headless-safe self-screenshot mode (0% desktop exposure)
    screenshot_out: Option<PathBuf>,
    screenshot_frames: u32,
    screenshot_requested: bool,
}

impl Drop for GeminiDockApp {
    fn drop(&mut self) {
        if let Some(ref listener) = self.hotkey_listener {
            listener.stop();
        }
        for p in self.temp_clipboard_files.drain(..) {
            let _ = std::fs::remove_file(p);
        }
    }
}

impl GeminiDockApp {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: LaunchOptions, saved: AppSettings) -> Self {
        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );

        let workspace_root = saved
            .workspace_root
            .clone()
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        let workspace_input = workspace_root.display().to_string();

        let lang = opts
            .screenshot_lang
            .or(saved.lang)
            .unwrap_or_else(Lang::detect_system);
        let theme_mode = opts.screenshot_theme.unwrap_or(saved.theme_mode);

        let gemini_cli_ok = GeminiCliBackend::default().resolve_binary().is_ok();
        let agy_cli_ok = AntigravityCliBackend::default().resolve_binary().is_ok();

        let (backend_kind, model_id) =
            resolve_initial_backend_and_model(&saved, gemini_cli_ok, agy_cli_ok);

        let allowed_roots = saved.allowed_roots.clone();
        let allow_explicit_external_files = saved.allow_explicit_external_files;
        let mut security_guard =
            SecurityGuard::with_allowed_roots(workspace_root.clone(), allowed_roots.clone());
        security_guard.set_allow_explicit_external(allow_explicit_external_files);
        let tools = Some(Arc::new(ToolRegistry::with_guard(
            workspace_root.clone(),
            security_guard.clone(),
        )));
        let home_dir = user_home_dir();
        let agent_rules = discover_agent_rules(&workspace_root, home_dir.as_deref());
        let enabled_rule_paths: HashSet<PathBuf> =
            agent_rules.iter().map(|r| r.path.clone()).collect();
        let mut skills = SkillLoader::new();
        skills.scan_default_roots(&workspace_root, None);
        let mut mcp = McpRegistry::new();
        mcp.scan_default_configs(&workspace_root);

        let store = SessionStore::open_default().ok();
        let saved_sessions = store
            .as_ref()
            .and_then(|s| s.list_sessions(&workspace_root, 20).ok())
            .unwrap_or_default();
        let workspace_entries = list_workspace_entries(&workspace_root, 250);

        let (event_tx, event_rx) = SwarmOrchestrator::event_channel();
        let (bg_tx, bg_rx) = std_mpsc::channel();

        let window_minimized = Arc::new(AtomicBool::new(false));
        let window_focused = Arc::new(AtomicBool::new(true));

        let hotkey_spec = saved.hotkey_spec.clone();
        let mut hotkey_handle = None;
        let mut hotkey_listener = None;
        if opts.screenshot_out.is_none() {
            if let Ok(handle) = GlobalHotkeyHandle::register(&hotkey_spec) {
                let id = handle.hotkey_id();
                let ctx_cb = cc.egui_ctx.clone();
                let min_flag = Arc::clone(&window_minimized);
                let focus_flag = Arc::clone(&window_focused);
                let listener = spawn_hotkey_listener(id, move || {
                    let is_min = min_flag.load(Ordering::SeqCst);
                    let is_foc = focus_flag.load(Ordering::SeqCst);
                    if is_min || !is_foc {
                        ctx_cb.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx_cb.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx_cb.send_viewport_cmd(ViewportCommand::Focus);
                        min_flag.store(false, Ordering::SeqCst);
                        focus_flag.store(true, Ordering::SeqCst);
                    } else {
                        ctx_cb.send_viewport_cmd(ViewportCommand::Minimized(true));
                        min_flag.store(true, Ordering::SeqCst);
                        focus_flag.store(false, Ordering::SeqCst);
                    }
                    ctx_cb.request_repaint();
                });
                hotkey_handle = Some(handle);
                hotkey_listener = Some(listener);
            }
        }

        let local_api_key_input = saved.local_api_key.clone().unwrap_or_default();
        let gemini_api_key_input = saved.gemini_api_key.clone().unwrap_or_default();
        let local_config = OpenAiCompatConfig {
            base_url: saved.local_base_url,
            model: saved.local_model,
            api_key: saved.local_api_key,
        };
        let fallback_chain = QuotaFallbackChain {
            enabled: saved.fallback_enabled,
            ..Default::default()
        };

        let show_onboarding = match opts.screenshot_state.as_deref() {
            Some("onboarding") => true,
            Some(_) => false,
            None => !AppSettings::exists(),
        };

        let mut app = Self {
            rt,
            egui_ctx: cc.egui_ctx.clone(),
            workspace_root,
            workspace_input,
            allowed_roots,
            allow_explicit_external_files,
            security_guard,
            lang,
            theme_mode,
            backend_kind,
            model_id,
            gemini_api_key: saved.gemini_api_key,
            gemini_api_key_input,
            local_config,
            local_api_key_input,
            fallback_chain,
            enter_to_send: saved.enter_to_send,
            auto_edit: saved.auto_edit,
            secret_guard_enabled: saved.secret_guard_enabled,
            fullscreen_auto_yield: saved.fullscreen_auto_yield,
            show_onboarding,
            sidebar_collapsed: false,
            swarm_active_session: false,
            win11_chrome_applied: false,
            last_chrome_maximized: false,
            folder_picker_busy: false,
            gemini_cli_ok,
            agy_cli_ok,
            gemini_install_state: InstallState::Idle,
            gemini_signin_hint_shown: false,
            gemini_test: ConnTestState::Idle,
            agy_test: ConnTestState::Idle,
            local_test: ConnTestState::Idle,
            swarm: SwarmOrchestrator::new(DEFAULT_CONTEXT_LIMIT),
            tools,
            agent_rules,
            enabled_rule_paths,
            pinned_skill_names: HashSet::new(),
            skills,
            mcp,
            store,
            saved_sessions,
            workspace_entries,
            event_tx,
            event_rx,
            bg_tx,
            bg_rx,
            overlay: OverlayKind::None,
            show_inspector: false,
            inspector_tab: InspectorTab::Diff,
            always_on_top: false,
            fullscreen_yielded: false,
            last_fullscreen_check: Instant::now(),
            docked_right: false,
            is_maximized: false,
            window_minimized,
            window_focused,
            hotkey_spec,
            hotkey_handle,
            hotkey_listener,
            input: String::new(),
            composer_focused_last_frame: false,
            composer_needs_focus: false,
            ime_composing: false,
            term_cmd: String::new(),
            term_running: false,
            chips: Vec::new(),
            temp_clipboard_files: Vec::new(),
            popup_selected: 0,
            last_popup_query: String::new(),
            pending_secret_hits: Vec::new(),
            pending_secret_prompt: None,
            search_query: String::new(),
            search_needs_focus: false,
            search_selected: 0,
            search_seq: 0,
            search_in_flight: false,
            search_cancel: Arc::new(AtomicBool::new(false)),
            search_history_hits: Vec::new(),
            search_file_hits: Vec::new(),
            copied_msg_idx: None,
            toast: None,
            screenshot_out: opts.screenshot_out,
            screenshot_frames: 0,
            screenshot_requested: false,
        };

        if let Some(ref state) = opts.screenshot_state {
            app.apply_screenshot_demo_state(&cc.egui_ctx, state);
        }

        app
    }

    fn seed_demo_rules_and_skills(&mut self) {
        if self.agent_rules.is_empty() {
            let demo_path = PathBuf::from("~/projects/gemini-dock/AGENTS.md");
            self.agent_rules.push(AgentRuleEntry {
                filename: "AGENTS.md".into(),
                path: demo_path.clone(),
                source: "Project".into(),
                content: "Follow Rust formatting, strict clippy, and unit test hygiene.".into(),
            });
            self.enabled_rule_paths.insert(demo_path);
        }
        if self.skills.skills().is_empty() {
            let demo_skills = [
                ("rust-review", "Strict safety & perf review", "Gemini"),
                (
                    "antigravity-plan",
                    "Architecture & rollout checklist",
                    "Antigravity",
                ),
                (
                    "claude-pr-audit",
                    "Diff risk & test coverage audit",
                    "Claude",
                ),
            ];
            for (name, desc, origin) in demo_skills {
                self.inject_demo_skill(name, desc, origin);
            }
        }
    }

    fn apply_screenshot_demo_state(&mut self, ctx: &egui::Context, state: &str) {
        self.gemini_cli_ok = true;
        self.agy_cli_ok = true;
        self.backend_kind = BackendKind::GeminiCli;
        self.model_id = "gemini-2.5-pro".to_string();
        self.workspace_input = "~/projects/gemini-dock".to_string();
        let s = tr(self.lang);

        match state {
            "onboarding" => {
                self.show_onboarding = true;
                self.gemini_cli_ok = false;
                self.agy_cli_ok = false;
                self.overlay = OverlayKind::None;
                self.show_inspector = false;
            }
            "welcome" => {
                self.show_onboarding = false;
                self.overlay = OverlayKind::None;
                self.show_inspector = false;
                self.seed_demo_rules_and_skills();
            }
            "chat" | "sidebar" => {
                self.show_onboarding = false;
                self.overlay = OverlayKind::None;
                self.show_inspector = false;
                self.seed_demo_rules_and_skills();
                if state == "sidebar" {
                    self.docked_right = true;
                }
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(s.demo_chat_user));
                w.messages
                    .push(ChatMessage::assistant(s.demo_chat_assistant));
            }
            "skills" => {
                self.show_onboarding = false;
                self.overlay = OverlayKind::None;
                self.input = "/".to_string();
                self.seed_demo_rules_and_skills();
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(s.demo_chat_user));
                w.messages
                    .push(ChatMessage::assistant(s.demo_chat_assistant));
                let thumb = make_demo_thumbnail(ctx);
                self.chips.push(AttachmentChip {
                    label: "screenshot.png".to_string(),
                    path: None,
                    inline_text: None,
                    texture: Some(thumb),
                    is_temp_clipboard: false,
                });
            }
            "diff" => {
                self.show_onboarding = false;
                self.show_inspector = true;
                self.inspector_tab = InspectorTab::Diff;
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(s.demo_diff_user));
                w.messages
                    .push(ChatMessage::assistant(s.demo_diff_assistant));
                w.last_diff = Some(DiffPreview {
                    path: "crates/dock-core/src/security.rs".into(),
                    reason: s.demo_diff_reason.into(),
                    unified_diff: "@@ -42,0 +43,9 @@\n\
+pub fn mask_secrets(text: &str) -> String {\n\
+    let mut out = text.to_string();\n\
+    for (kind, re) in secret_patterns() {\n\
+        let tag = format!(\"[REDACTED:{kind}]\");\n\
+        out = re.replace_all(&out, tag.as_str()).into_owned();\n\
+    }\n\
+    out\n\
+}"
                    .into(),
                });
                w.context_mgr.record_usage(28_400, 4_200);
            }
            "search" => {
                self.show_onboarding = false;
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(s.demo_chat_user));
                w.messages
                    .push(ChatMessage::assistant(s.demo_chat_assistant));
                self.overlay = OverlayKind::Search;
                self.search_query = "mask_secrets".into();
                self.search_history_hits = vec![HistoryHit {
                    session_id: 1,
                    session_title: s.demo_search_session_title.into(),
                    role: "assistant".into(),
                    snippet: s.demo_search_snippet.into(),
                }];
                self.search_file_hits = vec![
                    FileHit {
                        rel_path: "crates/dock-core/src/security.rs".into(),
                        line_no: 43,
                        preview: "pub fn mask_secrets(text: &str) -> String {".into(),
                    },
                    FileHit {
                        rel_path: "crates/dock-ui/src/app.rs".into(),
                        line_no: 512,
                        preview: "let masked = SecurityGuard::mask_secrets(&prompt);".into(),
                    },
                ];
            }
            "settings" => {
                self.show_onboarding = false;
                self.allowed_roots = vec![PathBuf::from("C:/Users/dev/Documents")];
                self.sync_security_guard();
                self.overlay = OverlayKind::Settings(SettingsTab::General);
            }
            "login" => {
                self.show_onboarding = false;
                self.gemini_test = ConnTestState::Ok("gemini 0.1.x".into());
                self.overlay = OverlayKind::Settings(SettingsTab::Account);
            }
            _ => {}
        }
    }

    fn inject_demo_skill(&mut self, name: &str, desc: &str, origin: &str) {
        let origin_root = std::env::temp_dir()
            .join("gemini-dock-demo-skills")
            .join(origin.to_ascii_lowercase());
        let dir = origin_root.join(name);
        let _ = std::fs::create_dir_all(&dir);
        let md = format!("---\nname: {name}\ndescription: {desc}\n---\n{desc}\n");
        let _ = std::fs::write(dir.join("SKILL.md"), md);
        self.skills.scan_directory_with_origin(&origin_root, origin);
    }

    fn persist_settings(&self) {
        let settings = AppSettings {
            lang: Some(self.lang),
            theme_mode: self.theme_mode,
            backend_kind: Some(self.backend_kind),
            model_id: self.model_id.clone(),
            hotkey_spec: self.hotkey_spec.clone(),
            fallback_enabled: self.fallback_chain.enabled,
            enter_to_send: self.enter_to_send,
            auto_edit: self.auto_edit,
            secret_guard_enabled: self.secret_guard_enabled,
            fullscreen_auto_yield: self.fullscreen_auto_yield,
            allow_explicit_external_files: self.allow_explicit_external_files,
            allowed_roots: self.allowed_roots.clone(),
            gemini_api_key: self.gemini_api_key.clone(),
            local_base_url: self.local_config.base_url.clone(),
            local_model: self.local_config.model.clone(),
            local_api_key: self.local_config.api_key.clone(),
            workspace_root: Some(self.workspace_root.clone()),
        };
        settings.save();
    }

    /// Single source of truth: keeps `backend_kind` and `model_id` strictly synchronized.
    fn set_backend(&mut self, kind: BackendKind) {
        self.backend_kind = kind;
        self.model_id = match kind {
            BackendKind::GeminiCli => {
                if self.model_id.starts_with("gemini-") {
                    self.model_id.clone()
                } else {
                    "gemini-2.5-pro".to_string()
                }
            }
            BackendKind::AntigravityCli => "agy-default".to_string(),
            BackendKind::LocalOpenAi => "local".to_string(),
        };
        if !self.show_onboarding {
            self.persist_settings();
        }
    }

    /// Single source of truth: updates `model_id` and derives the matching `backend_kind`.
    fn set_model(&mut self, model_id: &str) {
        self.model_id = model_id.to_string();
        self.backend_kind = backend_for_model(model_id);
        if !self.show_onboarding {
            self.persist_settings();
        }
    }

    fn set_lang(&mut self, ctx: &egui::Context, new_lang: Lang) {
        if self.lang != new_lang {
            self.lang = new_lang;
            fonts::configure_fonts(ctx, new_lang.code());
            if !self.show_onboarding {
                self.persist_settings();
            }
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        if self.theme_mode != mode {
            self.theme_mode = mode;
            theme::apply_theme(ctx, mode);
            self.win11_chrome_applied =
                apply_win11_window_chrome_ex(mode.is_dark(), self.is_maximized);
            self.last_chrome_maximized = self.is_maximized;
            if !self.show_onboarding {
                self.persist_settings();
            }
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
        self.egui_ctx.request_repaint();
    }

    fn refresh_rules_and_skills(&mut self) {
        let prev_known: HashSet<PathBuf> =
            self.agent_rules.iter().map(|r| r.path.clone()).collect();
        let home_dir = user_home_dir();
        let discovered = discover_agent_rules(&self.workspace_root, home_dir.as_deref());
        for rule in &discovered {
            if !prev_known.contains(&rule.path) {
                self.enabled_rule_paths.insert(rule.path.clone());
            }
        }
        let valid_paths: HashSet<PathBuf> = discovered.iter().map(|r| r.path.clone()).collect();
        self.enabled_rule_paths.retain(|p| valid_paths.contains(p));
        self.agent_rules = discovered;

        self.skills.scan_default_roots(&self.workspace_root, None);
        self.mcp.scan_default_configs(&self.workspace_root);
    }

    fn sync_security_guard(&mut self) {
        let mut guard = SecurityGuard::with_allowed_roots(
            self.workspace_root.clone(),
            self.allowed_roots.clone(),
        );
        guard.set_allow_explicit_external(self.allow_explicit_external_files);
        self.security_guard = guard.clone();
        self.tools = Some(Arc::new(ToolRegistry::with_guard(
            self.workspace_root.clone(),
            guard,
        )));
    }

    fn reload_workspace(&mut self, new_root: PathBuf) {
        self.workspace_root = new_root;
        self.workspace_input = self.workspace_root.display().to_string();
        self.sync_security_guard();
        self.refresh_rules_and_skills();
        self.workspace_entries = list_workspace_entries(&self.workspace_root, 250);
        self.saved_sessions = self
            .store
            .as_ref()
            .and_then(|s| s.list_sessions(&self.workspace_root, 20).ok())
            .unwrap_or_default();
        if !self.show_onboarding {
            self.persist_settings();
        }
    }

    fn build_active_context_block(&self, prompt: &str) -> String {
        let enabled_rules: Vec<AgentRuleEntry> = self
            .agent_rules
            .iter()
            .filter(|r| self.enabled_rule_paths.contains(&r.path))
            .cloned()
            .collect();

        let active_skills: Vec<&SkillEntry> = self
            .skills
            .skills()
            .iter()
            .filter(|sk| {
                let at_tok = format!("@{}", sk.name);
                let slash_tok = format!("/{}", sk.name);
                self.pinned_skill_names.contains(&sk.name)
                    || prompt.contains(&at_tok)
                    || prompt.contains(&slash_tok)
            })
            .collect();

        format_active_context(&enabled_rules, &active_skills)
    }

    fn active_context_summary(&self, s: &Strings) -> Option<String> {
        let enabled_rules: Vec<&AgentRuleEntry> = self
            .agent_rules
            .iter()
            .filter(|r| self.enabled_rule_paths.contains(&r.path))
            .collect();
        let skill_count = self
            .skills
            .skills()
            .iter()
            .filter(|sk| self.pinned_skill_names.contains(&sk.name))
            .count();

        if enabled_rules.is_empty() && skill_count == 0 {
            return None;
        }

        let mut parts: Vec<String> = Vec::new();
        if !enabled_rules.is_empty() {
            if enabled_rules.len() <= 2 {
                let names: Vec<&str> = enabled_rules.iter().map(|r| r.filename.as_str()).collect();
                parts.push(names.join(", "));
            } else {
                parts.push(format!(
                    "{} (+{} {})",
                    enabled_rules[0].filename,
                    enabled_rules.len() - 1,
                    s.context_rules_label
                ));
            }
        }
        if skill_count > 0 {
            parts.push(format!("{skill_count} {}", s.context_skills_label));
        }
        Some(parts.join(" · "))
    }

    fn drain_worker_events(&mut self) {
        while let Ok((worker_id, ev)) = self.event_rx.try_recv() {
            let persist_assistant = matches!(&ev, StreamEvent::Done);
            let mut next_steer: Option<String> = None;
            if let Some(w) = self.swarm.workers.get_mut(worker_id) {
                w.apply_event(ev);
                if persist_assistant {
                    if let (Some(store), Some(sid), Some(last)) =
                        (&self.store, w.session_db_id, w.messages.last())
                    {
                        if last.role == MessageRole::Assistant {
                            let _ =
                                store.append_message(sid, MessageRole::Assistant, &last.content);
                        }
                    }
                    if !w.steer_queue.is_empty() {
                        next_steer = Some(w.steer_queue.remove(0));
                    }
                }
            }
            if persist_assistant && self.auto_edit {
                self.trigger_auto_edit_diff_refresh(worker_id);
            }
            if let Some(steer_prompt) = next_steer {
                self.dispatch_prompt(steer_prompt, true);
            }
        }
    }

    fn drain_bg_results(&mut self) {
        let s = tr(self.lang);
        while let Ok(res) = self.bg_rx.try_recv() {
            match res {
                BgResult::SearchDone {
                    seq,
                    history,
                    files,
                } => {
                    if seq == self.search_seq {
                        self.search_history_hits = history;
                        self.search_file_hits = files;
                        self.search_in_flight = false;
                        self.search_selected = 0;
                    }
                }
                BgResult::GitDiffDone { diff } => {
                    if diff.trim().is_empty() {
                        self.set_toast(s.toast_git_diff_empty);
                    } else {
                        self.chips.push(AttachmentChip {
                            label: "@git_diff".into(),
                            path: None,
                            inline_text: Some(format!("### git diff\n```diff\n{diff}\n```")),
                            texture: None,
                            is_temp_clipboard: false,
                        });
                        self.set_toast(s.toast_git_diff_attached);
                    }
                }
                BgResult::AutoEditDiffDone { worker_id, diff } => {
                    if !diff.trim().is_empty() {
                        if let Some(w) = self.swarm.workers.get_mut(worker_id) {
                            w.last_diff = Some(DiffPreview {
                                path: "workspace (git diff)".into(),
                                reason: s.edit_mode_auto.into(),
                                unified_diff: diff,
                            });
                        }
                        self.show_inspector = true;
                        self.inspector_tab = InspectorTab::Diff;
                    }
                }
                BgResult::WorkflowDispatchDone {
                    prompt,
                    chip_label,
                    chip_text,
                } => {
                    if let (Some(label), Some(text)) = (chip_label, chip_text) {
                        self.chips.push(AttachmentChip {
                            label,
                            path: None,
                            inline_text: Some(text),
                            texture: None,
                            is_temp_clipboard: false,
                        });
                    }
                    self.dispatch_prompt(prompt, false);
                }
                BgResult::ErrorSnapDone { bundle, is_empty } => {
                    if is_empty {
                        self.set_toast(s.toast_error_snap_empty);
                    } else {
                        self.chips.push(AttachmentChip {
                            label: "@error_snap".into(),
                            path: None,
                            inline_text: Some(bundle),
                            texture: None,
                            is_temp_clipboard: false,
                        });
                        self.set_toast(s.toast_error_snap_attached);
                    }
                }
                BgResult::ShellDone { cmd, result } => {
                    self.term_running = false;
                    match result {
                        Ok(ToolOutput::PendingApproval { command, reason }) => {
                            let w = self.swarm.active_worker_mut();
                            w.status = WorkerStatus::WaitingApproval;
                            w.pending_approval = Some(PendingApproval { command, reason });
                        }
                        Ok(ToolOutput::Text(out)) => {
                            let w = self.swarm.active_worker_mut();
                            w.pending_approval = None;
                            w.status = WorkerStatus::Done;
                            w.tool_logs.push(format!("$ {cmd}\n{out}"));
                        }
                        Ok(ToolOutput::Patch(patch)) => {
                            let w = self.swarm.active_worker_mut();
                            w.last_diff = Some(DiffPreview {
                                path: patch.path.display().to_string(),
                                reason: format!("Modified via `{cmd}`"),
                                unified_diff: patch.unified_diff,
                            });
                        }
                        Err(e) => {
                            let w = self.swarm.active_worker_mut();
                            w.status = WorkerStatus::Error;
                            w.tool_logs.push(format!("[error] {e}"));
                        }
                    }
                }
                BgResult::BackendTestDone { kind, ok, detail } => {
                    let state = if ok {
                        ConnTestState::Ok(detail)
                    } else {
                        ConnTestState::Failed(detail)
                    };
                    match kind {
                        BackendKind::GeminiCli => {
                            self.gemini_cli_ok = ok;
                            self.gemini_test = state;
                        }
                        BackendKind::AntigravityCli => {
                            self.agy_cli_ok = ok;
                            self.agy_test = state;
                        }
                        BackendKind::LocalOpenAi => {
                            self.local_test = state;
                        }
                    }
                }
                BgResult::FolderPicked { target, path } => {
                    self.folder_picker_busy = false;
                    if self.always_on_top && !self.fullscreen_yielded {
                        self.egui_ctx
                            .send_viewport_cmd(ViewportCommand::WindowLevel(
                                WindowLevel::AlwaysOnTop,
                            ));
                    }
                    if let Some(picked) = path.filter(|p| p.is_dir()) {
                        match target {
                            FolderPickTarget::Workspace => {
                                self.reload_workspace(picked);
                                self.set_toast(s.toast_workspace_updated);
                            }
                            FolderPickTarget::AllowedRoot => {
                                if !same_path_entry(&picked, &self.workspace_root)
                                    && !self
                                        .allowed_roots
                                        .iter()
                                        .any(|r| same_path_entry(r, &picked))
                                {
                                    self.allowed_roots.push(picked);
                                    self.sync_security_guard();
                                    if !self.show_onboarding {
                                        self.persist_settings();
                                    }
                                    self.set_toast(s.toast_folder_added);
                                }
                            }
                        }
                    }
                }
                BgResult::GeminiInstallDone {
                    ok,
                    node_missing,
                    detail,
                } => {
                    if ok {
                        self.gemini_cli_ok = true;
                        self.gemini_install_state = InstallState::Installed;
                        self.gemini_test = ConnTestState::Ok(detail);
                    } else if node_missing {
                        self.gemini_install_state = InstallState::NodeRequired;
                    } else {
                        self.gemini_install_state = InstallState::Failed(detail);
                    }
                }
            }
        }
    }

    fn trigger_async_search(&mut self) {
        self.search_cancel.store(true, Ordering::SeqCst);
        self.search_seq = self.search_seq.wrapping_add(1);
        let seq = self.search_seq;
        let query = self.search_query.trim().to_string();

        if query.is_empty() {
            self.search_history_hits.clear();
            self.search_file_hits.clear();
            self.search_in_flight = false;
            return;
        }

        let cancel = Arc::new(AtomicBool::new(false));
        self.search_cancel = Arc::clone(&cancel);
        self.search_in_flight = true;

        let root = self.workspace_root.clone();
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let history = SessionStore::open_default()
                .ok()
                .and_then(|st| st.search_history(&query, 8).ok())
                .unwrap_or_default();
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            let files = search_workspace_files_cancellable(&root, &query, 12, &cancel);
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            let _ = tx.send(BgResult::SearchDone {
                seq,
                history,
                files,
            });
            ctx.request_repaint();
        });
    }

    fn trigger_async_git_diff(&mut self) {
        let root = self.workspace_root.clone();
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let diff = collect_git_diff(&root, 12_000);
            let _ = tx.send(BgResult::GitDiffDone { diff });
            ctx.request_repaint();
        });
    }

    fn trigger_auto_edit_diff_refresh(&mut self, worker_id: usize) {
        let root = self.workspace_root.clone();
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let diff = collect_git_diff(&root, 24_000);
            let _ = tx.send(BgResult::AutoEditDiffDone { worker_id, diff });
            ctx.request_repaint();
        });
    }

    fn trigger_error_1s_snap(&mut self) {
        let clip_text = arboard::Clipboard::new()
            .ok()
            .and_then(|mut cb| cb.get_text().ok())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());

        let root = self.workspace_root.clone();
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let bundle = build_error_snap_bundle(&root, clip_text.as_deref());
            let is_empty = bundle.trim().is_empty();
            let _ = tx.send(BgResult::ErrorSnapDone { bundle, is_empty });
            ctx.request_repaint();
        });
    }

    fn trigger_backend_test(&mut self, kind: BackendKind) {
        match kind {
            BackendKind::GeminiCli => self.gemini_test = ConnTestState::Testing,
            BackendKind::AntigravityCli => self.agy_test = ConnTestState::Testing,
            BackendKind::LocalOpenAi => self.local_test = ConnTestState::Testing,
        }

        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();
        let local_url = self.local_config.base_url.clone();
        let missing_lbl = tr(self.lang).cli_missing.to_string();

        self.rt.spawn_blocking(move || {
            let (ok, detail) = match kind {
                BackendKind::GeminiCli => match GeminiCliBackend::default().resolve_binary() {
                    Ok(bin) => probe_cli_version(&bin),
                    Err(_) => (false, missing_lbl),
                },
                BackendKind::AntigravityCli => {
                    match AntigravityCliBackend::default().resolve_binary() {
                        Ok(bin) => probe_cli_version(&bin),
                        Err(_) => (false, missing_lbl),
                    }
                }
                BackendKind::LocalOpenAi => probe_local_openai(&local_url),
            };
            let _ = tx.send(BgResult::BackendTestDone { kind, ok, detail });
            ctx.request_repaint();
        });
    }

    fn trigger_folder_picker(&mut self, target: FolderPickTarget) {
        if self.folder_picker_busy {
            return;
        }
        self.folder_picker_busy = true;
        if self.always_on_top {
            self.egui_ctx
                .send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
        }
        let s = tr(self.lang);
        let title = match target {
            FolderPickTarget::Workspace => s.settings_workspace,
            FolderPickTarget::AllowedRoot => s.settings_allowed_folders,
        }
        .to_string();
        let initial = Some(self.workspace_root.clone());
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let picked = pick_folder_dialog(initial.as_deref(), &title);
            let _ = tx.send(BgResult::FolderPicked {
                target,
                path: picked,
            });
            ctx.request_repaint();
        });
    }

    /// Installs `@google/gemini-cli` silently in the background without popping a raw terminal.
    fn trigger_in_app_gemini_install(&mut self) {
        if matches!(self.gemini_install_state, InstallState::Installing) {
            return;
        }
        self.gemini_install_state = InstallState::Installing;
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let mut probe = hidden_npm_command(&["--version"]);
            let npm_ok = probe.output().is_ok_and(|out| out.status.success());
            if !npm_ok {
                let _ = tx.send(BgResult::GeminiInstallDone {
                    ok: false,
                    node_missing: true,
                    detail: String::new(),
                });
                ctx.request_repaint();
                return;
            }

            let mut install = build_gemini_install_command();
            match install.output() {
                Ok(out) if out.status.success() => {
                    match GeminiCliBackend::default().resolve_binary() {
                        Ok(bin) => {
                            let (ver_ok, detail) = probe_cli_version(&bin);
                            let _ = tx.send(BgResult::GeminiInstallDone {
                                ok: ver_ok,
                                node_missing: false,
                                detail,
                            });
                        }
                        Err(_) => {
                            let _ = tx.send(BgResult::GeminiInstallDone {
                                ok: false,
                                node_missing: false,
                                detail: "Installed, but gemini binary not found in PATH"
                                    .to_string(),
                            });
                        }
                    }
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let fallback = String::from_utf8_lossy(&out.stdout);
                    let msg = err
                        .lines()
                        .chain(fallback.lines())
                        .find(|l| !l.trim().is_empty())
                        .unwrap_or("npm install failed")
                        .trim()
                        .chars()
                        .take(72)
                        .collect();
                    let _ = tx.send(BgResult::GeminiInstallDone {
                        ok: false,
                        node_missing: false,
                        detail: msg,
                    });
                }
                Err(e) => {
                    let _ = tx.send(BgResult::GeminiInstallDone {
                        ok: false,
                        node_missing: false,
                        detail: e.to_string(),
                    });
                }
            }
            ctx.request_repaint();
        });
    }

    /// 100% TOS-safe: launches the exact resolved official `gemini` CLI for Google sign-in.
    /// If `gemini` is not installed yet, installs silently in-app instead of opening raw cmd.
    fn launch_official_gemini_signin(&mut self) {
        let Ok(bin_path) = GeminiCliBackend::default().resolve_binary() else {
            self.gemini_cli_ok = false;
            self.trigger_in_app_gemini_install();
            return;
        };
        self.gemini_cli_ok = true;
        self.gemini_signin_hint_shown = true;
        let s = tr(self.lang);
        let bin_str = bin_path.display().to_string();

        let launched = {
            #[cfg(target_os = "windows")]
            {
                let mut cmd = Command::new("cmd");
                cmd.env("GEMINI_DOCK_BIN", &bin_str).args([
                    "/C",
                    "start",
                    "Gemini CLI - Google Sign In",
                    "cmd",
                    "/K",
                    "call \"%GEMINI_DOCK_BIN%\"",
                ]);
                apply_no_window_std(&mut cmd);
                cmd.spawn().is_ok()
            }
            #[cfg(target_os = "macos")]
            {
                let sh_single = bin_str.replace('\'', "'\\''");
                let apple_escaped = sh_single.replace('\\', "\\\\").replace('"', "\\\"");
                let apple = format!(
                    "tell application \"Terminal\" to do script \"'{apple_escaped}'\""
                );
                Command::new("osascript")
                    .args(["-e", &apple])
                    .spawn()
                    .is_ok()
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                launch_unix_terminal_for_binary(&bin_path)
            }
        };

        if launched {
            self.set_toast(s.login_opened_terminal);
        } else {
            self.egui_ctx.copy_text(bin_str);
            self.set_toast(s.toast_copied);
        }
    }

    fn run_sandbox_command(&mut self, cmd: String, approved: bool) {
        let Some(ref tools) = self.tools else {
            return;
        };
        self.term_running = true;
        let tools_arc = Arc::clone(tools);
        let tx = self.bg_tx.clone();
        let ctx = self.egui_ctx.clone();

        self.rt.spawn_blocking(move || {
            let result = tools_arc
                .run_shell(&cmd, approved, 512, 15_000)
                .map_err(|e| e.to_string());
            let _ = tx.send(BgResult::ShellDone { cmd, result });
            ctx.request_repaint();
        });
    }

    fn handle_fullscreen_auto_yield(&mut self, ctx: &egui::Context) {
        if !self.always_on_top
            || !self.fullscreen_auto_yield
            || is_wayland_session()
            || !cfg!(target_os = "windows")
        {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(1500));
        if self.last_fullscreen_check.elapsed() < Duration::from_millis(1500) {
            return;
        }
        self.last_fullscreen_check = Instant::now();
        let fs = is_other_app_fullscreen();
        if fs != self.fullscreen_yielded {
            self.fullscreen_yielded = fs;
            let level = if fs {
                WindowLevel::Normal
            } else {
                WindowLevel::AlwaysOnTop
            };
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            if fs {
                self.set_toast(tr(self.lang).fullscreen_yield);
            }
        }
    }

    fn handle_clipboard_image_paste(&mut self, ctx: &egui::Context) {
        let Ok(mut cb) = arboard::Clipboard::new() else {
            return;
        };
        if let Ok(txt) = cb.get_text() {
            if !txt.trim().is_empty() {
                return;
            }
        }
        let Ok(img) = cb.get_image() else {
            return;
        };
        let w = img.width as u32;
        let h = img.height as u32;
        if w == 0 || h == 0 {
            return;
        }
        let rgba: Vec<u8> = img.bytes.into_owned();
        let filename = format!(
            "gemini-dock-clip-{}.png",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        );
        let temp_path = std::env::temp_dir().join(&filename);

        let thumb_tex = image::RgbaImage::from_raw(w, h, rgba.clone()).map(|rgba_img| {
            let thumb = image::DynamicImage::ImageRgba8(rgba_img)
                .thumbnail(MAX_THUMBNAIL_PX, MAX_THUMBNAIL_PX)
                .to_rgba8();
            let size = [thumb.width() as usize, thumb.height() as usize];
            let color_img = ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
            ctx.load_texture(&filename, color_img, egui::TextureOptions::LINEAR)
        });

        let save_path = temp_path.clone();
        self.rt.spawn_blocking(move || {
            let _ = image::save_buffer(&save_path, &rgba, w, h, image::ColorType::Rgba8);
        });

        self.temp_clipboard_files.push(temp_path.clone());
        self.chips.push(AttachmentChip {
            label: filename,
            path: Some(temp_path),
            inline_text: None,
            texture: thumb_tex,
            is_temp_clipboard: true,
        });
        self.set_toast(tr(self.lang).toast_image_attached);
    }

    fn execute_slash_command(&mut self, ctx: &egui::Context, cmd: &str) -> bool {
        let s = tr(self.lang);
        let trimmed = cmd.trim();
        let (head, rest) = match trimmed.split_once(char::is_whitespace) {
            Some((h, r)) => (h, r.trim()),
            None => (trimmed, ""),
        };

        match head {
            "/swarm" => {
                if rest.is_empty() {
                    self.set_toast(s.toast_workflow_usage);
                    return true;
                }
                let tasks = SwarmOrchestrator::plan_dynamic_subtasks(rest);
                let count = tasks.len();
                self.swarm.reset_dynamic(&tasks);
                self.swarm_active_session = count > 1;
                if self.auto_edit {
                    self.create_auto_edit_checkpoint("swarm_auto_edit");
                }
                for (worker_id, (_, subtask_prompt)) in tasks.into_iter().enumerate() {
                    self.dispatch_to_worker(worker_id, subtask_prompt, Vec::new());
                }
                self.set_toast(format!("{} ({count})", s.toast_swarm_launched));
                true
            }
            "/boost" => {
                if rest.is_empty() {
                    self.set_toast(s.toast_workflow_usage);
                    return true;
                }
                let prompt = format!(
                    "[Workflow: Deep Reasoning (/boost)]\n\
                     Think systematically through architecture, invariants, edge cases, \
                     and verification before giving a concise, concrete answer.\n\n\
                     Task:\n{rest}"
                );
                self.dispatch_prompt(prompt, false);
                true
            }
            "/plan" => {
                if rest.is_empty() {
                    self.set_toast(s.toast_workflow_usage);
                    return true;
                }
                let prompt = format!(
                    "[Workflow: Structured Plan (/plan)]\n\
                     Draft a clear, step-by-step implementation and verification plan \
                     before editing any files. Highlight risks and affected files.\n\n\
                     Goal:\n{rest}"
                );
                self.dispatch_prompt(prompt, false);
                true
            }
            "/grill-me" => {
                if rest.is_empty() {
                    self.set_toast(s.toast_workflow_usage);
                    return true;
                }
                let prompt = format!(
                    "[Workflow: Interactive Design Interview (/grill-me)]\n\
                     Ask sharp, clarifying design questions ONE AT A TIME to stress-test \
                     requirements, edge cases, and trade-offs. Wait for my answer after each \
                     question before moving to the next.\n\n\
                     Idea:\n{rest}"
                );
                self.dispatch_prompt(prompt, false);
                true
            }
            "/review" => {
                let extra = if rest.is_empty() {
                    String::new()
                } else {
                    format!("\n\nFocus area: {rest}")
                };
                let prompt = format!(
                    "[Workflow: Code Review (/review)]\n\
                     Review the attached git diff and workspace changes for bugs, security \
                     issues, regressions, and maintainability improvements.{extra}"
                );
                let root = self.workspace_root.clone();
                let tx = self.bg_tx.clone();
                let egui_ctx = self.egui_ctx.clone();
                self.rt.spawn_blocking(move || {
                    let diff = collect_git_diff(&root, 12_000);
                    let (chip_label, chip_text) = if diff.trim().is_empty() {
                        (None, None)
                    } else {
                        (
                            Some("@git_diff".to_string()),
                            Some(format!("### git diff\n```diff\n{diff}\n```")),
                        )
                    };
                    let _ = tx.send(BgResult::WorkflowDispatchDone {
                        prompt,
                        chip_label,
                        chip_text,
                    });
                    egui_ctx.request_repaint();
                });
                true
            }
            "/fix" => {
                let clip_text = arboard::Clipboard::new()
                    .ok()
                    .and_then(|mut cb| cb.get_text().ok())
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty());
                let extra = if rest.is_empty() {
                    String::new()
                } else {
                    format!("\n\nContext: {rest}")
                };
                let prompt = format!(
                    "[Workflow: Root-Cause Fix (/fix)]\n\
                     Diagnose the root cause from the attached error logs and diff, \
                     and propose a minimal, verified patch.{extra}"
                );
                let root = self.workspace_root.clone();
                let tx = self.bg_tx.clone();
                let egui_ctx = self.egui_ctx.clone();
                self.rt.spawn_blocking(move || {
                    let bundle = build_error_snap_bundle(&root, clip_text.as_deref());
                    let (chip_label, chip_text) = if bundle.trim().is_empty() {
                        (None, None)
                    } else {
                        (Some("@error_snap".to_string()), Some(bundle))
                    };
                    let _ = tx.send(BgResult::WorkflowDispatchDone {
                        prompt,
                        chip_label,
                        chip_text,
                    });
                    egui_ctx.request_repaint();
                });
                true
            }
            "/find" => {
                self.overlay = OverlayKind::Search;
                self.search_needs_focus = true;
                true
            }
            "/clear" => {
                self.start_new_chat();
                true
            }
            "/undo" => {
                self.perform_undo_checkpoint();
                true
            }
            "/model" => {
                let next = self.backend_kind.next();
                self.set_backend(next);
                self.set_toast(format!(
                    "{}: {}",
                    s.toast_backend_prefix,
                    self.backend_kind.short_label()
                ));
                true
            }
            "/compact" => {
                let w = self.swarm.active_worker_mut();
                let before = w.messages.len();
                if before > 4 {
                    let keep = w.messages.split_off(before - 4);
                    w.messages = vec![ChatMessage::system(s.compaction_system_note)];
                    w.messages.extend(keep);
                    w.compaction_banner = Some(s.compaction_manual_done.to_string());
                }
                true
            }
            "/lang" => {
                if !rest.is_empty() {
                    if let Some(l) = Lang::from_code(rest) {
                        self.set_lang(ctx, l);
                        self.set_toast(format!(
                            "{}: {}",
                            tr(self.lang).toast_lang_prefix,
                            l.native_name()
                        ));
                        return true;
                    }
                }
                let idx = Lang::ALL.iter().position(|l| *l == self.lang).unwrap_or(0);
                let next_lang = Lang::ALL[(idx + 1) % Lang::ALL.len()];
                self.set_lang(ctx, next_lang);
                self.set_toast(format!(
                    "{}: {}",
                    tr(self.lang).toast_lang_prefix,
                    next_lang.native_name()
                ));
                true
            }
            _ => false,
        }
    }

    fn create_auto_edit_checkpoint(&self, label: &str) {
        let Some(ref tools) = self.tools else {
            return;
        };
        let target_paths: Vec<PathBuf> = self
            .workspace_entries
            .iter()
            .take(64)
            .map(|e| self.workspace_root.join(&e.rel_path))
            .filter(|p| p.is_file())
            .collect();
        let _ = tools.create_checkpoint(label, &target_paths);
    }

    fn perform_undo_checkpoint(&mut self) {
        let s = tr(self.lang);
        if let Some(ref tools) = self.tools {
            match tools.undo_last_checkpoint() {
                Ok(msg) => self.set_toast(msg),
                Err(_) => self.set_toast(s.toast_no_checkpoint),
            }
        } else {
            self.set_toast(s.toast_no_checkpoint);
        }
    }

    fn scan_all_outgoing_secrets(&self, prompt: &str) -> Vec<SecretMatch> {
        let mut hits = SecurityGuard::scan_secrets(prompt);
        for chip in &self.chips {
            if let Some(ref inline) = chip.inline_text {
                hits.extend(SecurityGuard::scan_secrets(inline));
            } else if let Some(ref path) = chip.path {
                if !chip.is_temp_clipboard
                    && std::fs::metadata(path).is_ok_and(|m| m.len() <= 128 * 1024)
                {
                    if let Ok(bytes) = std::fs::read(path) {
                        if !bytes.iter().take(1024).any(|&b| b == 0) {
                            if let Ok(txt) = std::str::from_utf8(&bytes) {
                                hits.extend(SecurityGuard::scan_secrets(txt));
                            }
                        }
                    }
                }
            }
        }
        hits
    }

    fn try_send_input(&mut self, ctx: &egui::Context, override_prompt: Option<String>) {
        let raw = override_prompt.unwrap_or_else(|| self.input.clone());
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() && self.chips.is_empty() {
            return;
        }

        if trimmed.starts_with('/') && self.execute_slash_command(ctx, &trimmed) {
            self.input.clear();
            return;
        }

        if self.secret_guard_enabled {
            let hits = self.scan_all_outgoing_secrets(&trimmed);
            if !hits.is_empty() {
                self.pending_secret_hits = hits;
                self.pending_secret_prompt = Some(trimmed);
                return;
            }
        }

        self.input.clear();
        self.dispatch_prompt(trimmed, false);
    }

    fn dispatch_prompt(&mut self, prompt: String, is_steer_auto: bool) {
        if !is_steer_auto && self.swarm.active_worker().status == WorkerStatus::Running {
            self.swarm.active_worker_mut().enqueue_steer(prompt);
            self.set_toast(tr(self.lang).steer_queued);
            return;
        }

        let mut final_prompt = String::new();
        let mut attach_paths = Vec::new();
        let chips = std::mem::take(&mut self.chips);
        for chip in chips {
            if let Some(p) = chip.path {
                final_prompt.push_str(&format!("[Attached: {}]\n", p.display()));
                attach_paths.push(p);
            } else if let Some(txt) = chip.inline_text {
                final_prompt.push_str(&txt);
                final_prompt.push('\n');
            }
        }
        final_prompt.push_str(&prompt);

        if self.auto_edit {
            self.create_auto_edit_checkpoint("auto_edit");
        }

        let worker_id = self.swarm.active_index;
        self.dispatch_to_worker(worker_id, final_prompt, attach_paths);
    }

    fn dispatch_to_worker(
        &mut self,
        worker_id: usize,
        final_prompt: String,
        attach_paths: Vec<PathBuf>,
    ) {
        let active_ctx = self.build_active_context_block(&final_prompt);

        let Some(w) = self.swarm.workers.get_mut(worker_id) else {
            return;
        };
        w.reset_cancel();
        w.status = WorkerStatus::Running;
        w.started_at = Some(Instant::now());
        w.active_activity = Some(self.backend_kind.short_label().to_string());
        w.messages.push(ChatMessage::user(final_prompt.clone()));

        if let Some(ref store) = self.store {
            let sid = w.session_db_id.unwrap_or_else(|| {
                let id = store
                    .create_session(&self.workspace_root, &final_prompt)
                    .unwrap_or(0);
                w.session_db_id = Some(id);
                id
            });
            if sid > 0 {
                let _ = store.append_message(sid, MessageRole::User, &final_prompt);
                if let Ok(list) = store.list_sessions(&self.workspace_root, 20) {
                    self.saved_sessions = list;
                }
            }
        }

        let mut outgoing_messages = Vec::with_capacity(w.messages.len() + 1);
        if !active_ctx.is_empty() {
            outgoing_messages.push(ChatMessage::system(active_ctx));
        }
        outgoing_messages.extend(w.messages.clone());

        let req = ChatRequest {
            messages: outgoing_messages,
            model: Some(self.model_id.clone()),
            working_dir: Some(self.workspace_root.clone()),
            context_limit: w.context_mgr.context_limit,
            attachments: attach_paths,
            auto_edit: self.auto_edit,
            gemini_api_key: self.gemini_api_key.clone(),
        };
        let cancel = Arc::clone(&w.cancel_flag);
        let tx_outer = self.event_tx.clone();
        let fallback_chain = self.fallback_chain.clone();
        let primary_kind = self.backend_kind;
        let primary_model = self.model_id.clone();
        let local_cfg = self.local_config.clone();
        let egui_ctx = self.egui_ctx.clone();

        self.rt.spawn(async move {
            let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);
            let fwd_ctx = egui_ctx.clone();
            let fwd = tokio::spawn(async move {
                while let Some(ev) = rx.recv().await {
                    let sent = tx_outer.send((worker_id, ev)).await.is_ok();
                    fwd_ctx.request_repaint();
                    if !sent {
                        break;
                    }
                }
            });
            let _ = fallback_chain
                .send_with_fallback(primary_kind, primary_model, local_cfg, req, tx, cancel)
                .await;
            let _ = fwd.await;
            egui_ctx.request_repaint();
        });
    }

    fn format_handoff_markdown(&self, msg_idx: usize) -> String {
        let w = self.swarm.active_worker();
        let assistant_text = w
            .messages
            .get(msg_idx)
            .map(|m| m.content.as_str())
            .unwrap_or("");
        let user_prompt = w
            .messages
            .get(..msg_idx)
            .and_then(|slice| slice.iter().rev().find(|m| m.role == MessageRole::User))
            .map(|m| m.content.as_str())
            .unwrap_or("");
        let ws_name = self
            .workspace_root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace");
        format_handoff_block(ws_name, user_prompt, assistant_text, w.last_diff.as_ref())
    }

    fn compute_autocomplete(&self) -> (char, String, Vec<PopupItem>) {
        let s = tr(self.lang);
        let last_token = self.input.split_whitespace().next_back().unwrap_or("");
        if let Some(q) = last_token.strip_prefix('@') {
            let q_low = q.to_ascii_lowercase();
            let mut items = Vec::new();
            for (name, desc) in [
                ("@clipboard", s.special_clipboard_desc),
                ("@git_diff", s.special_git_diff_desc),
                ("@recent_errors", s.special_recent_errors_desc),
            ] {
                if q_low.is_empty() || name.contains(&q_low) {
                    items.push(PopupItem::Special(name, desc));
                }
            }
            for sk in self.skills.suggest(q).into_iter().take(6) {
                items.push(PopupItem::Skill {
                    name: sk.name.clone(),
                    desc: sk.description.clone(),
                    origin: sk.source_origin().to_string(),
                    slash_trigger: false,
                });
            }
            for f in self
                .workspace_entries
                .iter()
                .filter(|e| q_low.is_empty() || e.rel_path.to_ascii_lowercase().contains(&q_low))
                .take(8)
            {
                items.push(PopupItem::File(f.rel_path.clone()));
            }
            return ('@', last_token.to_string(), items);
        }
        if let Some(q) = last_token.strip_prefix('/') {
            let q_low = q.to_ascii_lowercase();
            let cmds = [
                ("/swarm", s.slash_swarm_desc),
                ("/boost", s.slash_boost_desc),
                ("/plan", s.slash_plan_desc),
                ("/grill-me", s.slash_grill_desc),
                ("/review", s.slash_review_desc),
                ("/fix", s.slash_fix_desc),
                ("/find", s.slash_find_desc),
                ("/undo", s.slash_undo_desc),
                ("/model", s.slash_model_desc),
                ("/compact", s.slash_compact_desc),
                ("/lang", s.slash_lang_desc),
                ("/clear", s.slash_clear_desc),
            ];
            let mut items: Vec<PopupItem> = cmds
                .into_iter()
                .filter(|(c, _)| q_low.is_empty() || c.contains(&q_low))
                .map(|(c, d)| PopupItem::Slash(c, d))
                .collect();
            for sk in self.skills.suggest(q).into_iter().take(6) {
                items.push(PopupItem::Skill {
                    name: sk.name.clone(),
                    desc: sk.description.clone(),
                    origin: sk.source_origin().to_string(),
                    slash_trigger: true,
                });
            }
            return ('/', last_token.to_string(), items);
        }
        (' ', String::new(), Vec::new())
    }

    fn apply_popup_selection(&mut self, item: &PopupItem) {
        let s = tr(self.lang);
        let replacement = match item {
            PopupItem::File(p) => {
                let rel_native: PathBuf = p.split('/').collect();
                let joined = self.workspace_root.join(rel_native);
                let safe_path = self
                    .security_guard
                    .validate_user_attached_path(&joined)
                    .unwrap_or(joined);
                self.chips.push(AttachmentChip {
                    label: format!("@{p}"),
                    path: Some(safe_path),
                    inline_text: None,
                    texture: None,
                    is_temp_clipboard: false,
                });
                String::new()
            }
            PopupItem::Skill {
                name,
                slash_trigger,
                ..
            } => {
                if *slash_trigger {
                    format!("/{name} ")
                } else {
                    format!("@{name} ")
                }
            }
            PopupItem::Special(tag, _) => {
                if *tag == "@git_diff" {
                    self.trigger_async_git_diff();
                } else if *tag == "@clipboard" {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        if let Ok(txt) = cb.get_text() {
                            if txt.trim().is_empty() {
                                self.set_toast(s.toast_clipboard_empty);
                            } else {
                                self.chips.push(AttachmentChip {
                                    label: "@clipboard".into(),
                                    path: None,
                                    inline_text: Some(txt),
                                    texture: None,
                                    is_temp_clipboard: false,
                                });
                                self.set_toast(s.toast_clipboard_attached);
                            }
                        } else {
                            self.set_toast(s.toast_clipboard_empty);
                        }
                    }
                } else {
                    let logs = self.swarm.active_worker().tool_logs.join("\n");
                    self.chips.push(AttachmentChip {
                        label: "@recent_errors".into(),
                        path: None,
                        inline_text: Some(logs),
                        texture: None,
                        is_temp_clipboard: false,
                    });
                }
                String::new()
            }
            PopupItem::Slash(cmd, _) => format!("{cmd} "),
        };

        if let Some(idx) = self.input.rfind(|c: char| c.is_whitespace()) {
            self.input.truncate(idx + 1);
            self.input.push_str(&replacement);
        } else {
            self.input = replacement;
        }
        self.popup_selected = 0;
    }

    // -----------------------------------------------------------------------
    // 1. Clean 40px Titlebar (Borderless Monochrome + PanelLeft Sidebar Toggle)
    // -----------------------------------------------------------------------

    fn draw_titlebar(&mut self, ctx: &egui::Context, p: Palette, screen_w: f32) {
        let s = tr(self.lang);
        let is_compact = screen_w < COMPACT_BREAKPOINT;
        let ultra_narrow = screen_w < 460.0;
        let ctx_pct = self
            .swarm
            .active_worker()
            .context_mgr
            .usage_percent()
            .clamp(0.0, 100.0);

        egui::TopBottomPanel::top("custom_titlebar")
            .exact_height(TITLEBAR_HEIGHT)
            .frame(
                Frame::none()
                    .fill(p.bg_canvas)
                    .inner_margin(Margin::symmetric(12.0, 0.0)),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;

                    if !self.show_onboarding
                        && !is_compact
                        && icons::ghost_icon_button(
                            ui,
                            Icon::PanelLeft,
                            28.0,
                            !self.sidebar_collapsed,
                            false,
                            s.sidebar_toggle_tooltip,
                        )
                        .clicked()
                    {
                        self.sidebar_collapsed = !self.sidebar_collapsed;
                    }

                    icons::brand_mark_widget(ui, 20.0);
                    if !ultra_narrow {
                        ui.label(
                            RichText::new("gemini-dock")
                                .size(FONT_CONTROL)
                                .strong()
                                .color(p.text_primary),
                        );
                    }

                    if !self.show_onboarding {
                        let dot_col = self.backend_dot_color(p);
                        let pill_resp =
                            backend_status_chip(ui, self.backend_kind.short_label(), dot_col, p)
                                .on_hover_text(s.login_modal_title);
                        if pill_resp.clicked() {
                            self.toggle_overlay(OverlayKind::Settings(SettingsTab::Account));
                        }

                        if ctx_pct >= 1.0 && !is_compact {
                            Frame::none()
                                .fill(p.bg_surface)
                                .rounding(Rounding::same(RADIUS_BTN))
                                .inner_margin(Margin::symmetric(8.0, 3.0))
                                .show(ui, |ui| {
                                    ui.horizontal_centered(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.label(
                                            RichText::new(format!("CTX {:>2.0}%", ctx_pct))
                                                .size(FONT_META)
                                                .monospace()
                                                .color(p.text_muted),
                                        );
                                        let (bar_r, _) = ui.allocate_exact_size(
                                            Vec2::new(36.0, 4.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            bar_r,
                                            Rounding::same(2.0),
                                            p.bg_surface_active,
                                        );
                                        let fill_w = (bar_r.width() * (ctx_pct / 100.0)).max(2.0);
                                        let fill_r = Rect::from_min_size(
                                            bar_r.min,
                                            Vec2::new(fill_w, bar_r.height()),
                                        );
                                        let bar_col =
                                            if ctx_pct >= 80.0 { p.amber } else { p.accent };
                                        ui.painter().rect_filled(
                                            fill_r,
                                            Rounding::same(2.0),
                                            bar_col,
                                        );
                                    });
                                })
                                .response
                                .on_hover_text(s.ctx_auto_compact);
                        }
                    }

                    let show_inspector_btn = !is_compact && !self.show_onboarding;
                    let right_w = if show_inspector_btn { 200.0 } else { 166.0 };
                    let drag_w = (bar_rect.right() - ui.cursor().left() - right_w).max(16.0);
                    let (drag_rect, drag_resp) =
                        ui.allocate_exact_size(Vec2::new(drag_w, 34.0), Sense::click_and_drag());

                    if !self.show_onboarding && screen_w >= 680.0 && drag_w >= 90.0 {
                        if let Some(ws_name) =
                            self.workspace_root.file_name().and_then(|n| n.to_str())
                        {
                            let g = ui.painter().layout_no_wrap(
                                ws_name.to_string(),
                                FontId::proportional(FONT_META),
                                p.text_muted,
                            );
                            let half_w = g.size().x * 0.5 + 8.0;
                            let cx = if bar_rect.center().x - half_w >= drag_rect.left()
                                && bar_rect.center().x + half_w <= drag_rect.right()
                            {
                                bar_rect.center().x
                            } else {
                                drag_rect.center().x
                            };
                            ui.painter().galley(
                                Pos2::new(
                                    cx - g.size().x * 0.5,
                                    drag_rect.center().y - g.size().y * 0.5,
                                ),
                                g,
                                p.text_muted,
                            );
                        }
                    }

                    let ptr_below_resize = match ctx.input(|i| i.pointer.interact_pos()) {
                        Some(pos) => pos.y > RESIZE_BORDER_PX,
                        None => true,
                    };
                    if drag_resp.double_clicked() && ptr_below_resize {
                        self.is_maximized = !self.is_maximized;
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
                    } else if drag_resp.drag_started() && ptr_below_resize {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;

                        if icons::ghost_icon_button(
                            ui,
                            Icon::Close,
                            28.0,
                            false,
                            true,
                            s.close_tooltip,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }

                        let (max_icon, max_tip) = if self.is_maximized {
                            (Icon::Restore, s.restore_tooltip)
                        } else {
                            (Icon::Maximize, s.max_tooltip)
                        };
                        if icons::ghost_icon_button(ui, max_icon, 28.0, false, false, max_tip)
                            .clicked()
                        {
                            self.is_maximized = !self.is_maximized;
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
                        }

                        if icons::ghost_icon_button(
                            ui,
                            Icon::Minimize,
                            28.0,
                            false,
                            false,
                            s.min_tooltip,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        let (div_r, _) =
                            ui.allocate_exact_size(Vec2::new(8.0, 14.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                Pos2::new(div_r.center().x, div_r.top()),
                                Pos2::new(div_r.center().x, div_r.bottom()),
                            ],
                            Stroke::new(1.0_f32, p.border_subtle),
                        );

                        if show_inspector_btn
                            && icons::ghost_icon_button(
                                ui,
                                Icon::Inspector,
                                28.0,
                                self.show_inspector,
                                false,
                                s.panel_toggle,
                            )
                            .clicked()
                        {
                            self.show_inspector = !self.show_inspector;
                        }

                        let (dock_icon, dock_tip) = if self.docked_right {
                            (Icon::Undock, s.undock_tooltip)
                        } else {
                            (Icon::DockRight, s.dock_right_tooltip)
                        };
                        if icons::ghost_icon_button(
                            ui,
                            dock_icon,
                            28.0,
                            self.docked_right,
                            false,
                            dock_tip,
                        )
                        .clicked()
                        {
                            self.docked_right = !self.docked_right;
                            if self.docked_right {
                                self.is_maximized = false;
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
                                let mon = ctx.input(|i| {
                                    i.viewport().monitor_size.map(|m| (m.x, m.y))
                                });
                                let r = right_dock_rect_for_monitor(
                                    SIDEBAR_DOCK_WIDTH,
                                    true,
                                    ctx.pixels_per_point(),
                                    mon,
                                );
                                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(
                                    r.x, r.y,
                                )));
                                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                                    r.width, r.height,
                                )));
                            } else {
                                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                                    WIDE_DEFAULT_WIDTH,
                                    WIDE_DEFAULT_HEIGHT,
                                )));
                            }
                        }

                        let pin_icon = if self.always_on_top {
                            Icon::PinFilled
                        } else {
                            Icon::Pin
                        };
                        if icons::ghost_icon_button(
                            ui,
                            pin_icon,
                            28.0,
                            self.always_on_top,
                            false,
                            s.pin_tooltip,
                        )
                        .clicked()
                        {
                            self.always_on_top = !self.always_on_top;
                            if !self.always_on_top {
                                self.fullscreen_yielded = false;
                            }
                            let level = if self.always_on_top {
                                WindowLevel::AlwaysOnTop
                            } else {
                                WindowLevel::Normal
                            };
                            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                        }
                    });
                });
            });
    }

    fn backend_dot_color(&self, p: Palette) -> Color32 {
        if self.swarm.active_worker().status == WorkerStatus::Error {
            return p.red;
        }
        match self.backend_kind {
            BackendKind::GeminiCli if self.gemini_cli_ok => p.green,
            BackendKind::AntigravityCli if self.agy_cli_ok => p.green,
            BackendKind::LocalOpenAi => p.accent,
            _ => p.amber,
        }
    }

    // -----------------------------------------------------------------------
    // 2. Labeled Collapsible Sidebar (208px <-> 54px) & Compact Top Strip (<720px)
    // -----------------------------------------------------------------------

    fn start_new_chat(&mut self) {
        self.overlay = OverlayKind::None;
        self.swarm_active_session = false;
        self.swarm.reset_dynamic(&[]);
    }

    fn toggle_overlay(&mut self, target: OverlayKind) {
        if self.overlay == target {
            self.overlay = OverlayKind::None;
        } else {
            self.overlay = target;
            if target == OverlayKind::Search {
                self.search_needs_focus = true;
            }
        }
    }

    fn draw_left_sidebar(&mut self, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        let collapsed = self.sidebar_collapsed;
        let width = if collapsed {
            SIDEBAR_COLLAPSED_W
        } else {
            SIDEBAR_EXPANDED_W
        };
        let active_ctx_count = self
            .agent_rules
            .iter()
            .filter(|r| self.enabled_rule_paths.contains(&r.path))
            .count()
            + self
                .skills
                .skills()
                .iter()
                .filter(|sk| self.pinned_skill_names.contains(&sk.name))
                .count();
        let conn_dot = self.backend_dot_color(p);

        egui::SidePanel::left("labeled_sidebar")
            .exact_width(width)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::symmetric(if collapsed { 9.0 } else { 10.0 }, 12.0)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;

                if sidebar_nav_item(ui, Icon::NewChat, s.rail_new_chat, false, collapsed, p)
                    .clicked()
                {
                    self.start_new_chat();
                }

                let rules_badge = if active_ctx_count > 0 {
                    Some(active_ctx_count.to_string())
                } else {
                    None
                };
                if sidebar_nav_item_meta(
                    ui,
                    Icon::FileText,
                    s.rail_skills_rules,
                    self.overlay == OverlayKind::SkillsMcp,
                    collapsed,
                    NavMeta {
                        badge: rules_badge.as_deref(),
                        dot: None,
                    },
                    p,
                )
                .clicked()
                {
                    self.toggle_overlay(OverlayKind::SkillsMcp);
                }

                if sidebar_nav_item(
                    ui,
                    Icon::History,
                    s.rail_history,
                    self.overlay == OverlayKind::History,
                    collapsed,
                    p,
                )
                .clicked()
                {
                    self.toggle_overlay(OverlayKind::History);
                }

                if sidebar_nav_item(
                    ui,
                    Icon::Search,
                    s.rail_search,
                    self.overlay == OverlayKind::Search,
                    collapsed,
                    p,
                )
                .clicked()
                {
                    self.toggle_overlay(OverlayKind::Search);
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;

                    let settings_open = matches!(self.overlay, OverlayKind::Settings(_));
                    if sidebar_nav_item(
                        ui,
                        Icon::Settings,
                        s.rail_settings,
                        settings_open,
                        collapsed,
                        p,
                    )
                    .clicked()
                    {
                        if settings_open {
                            self.overlay = OverlayKind::None;
                        } else {
                            self.overlay = OverlayKind::Settings(SettingsTab::General);
                        }
                    }

                    let account_open = self.overlay == OverlayKind::Settings(SettingsTab::Account);
                    if sidebar_connection_status_item(
                        ui,
                        self.backend_kind.short_label(),
                        conn_dot,
                        account_open,
                        collapsed,
                        s.login_modal_title,
                        p,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::Settings(SettingsTab::Account));
                    }
                });
            });
    }

    fn draw_compact_nav(&mut self, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        egui::TopBottomPanel::top("compact_nav")
            .exact_height(38.0)
            .frame(
                Frame::none()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::symmetric(10.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;

                    if icons::ghost_icon_button(
                        ui,
                        Icon::NewChat,
                        28.0,
                        false,
                        false,
                        s.rail_new_chat,
                    )
                    .clicked()
                    {
                        self.start_new_chat();
                    }
                    if icons::ghost_icon_button(
                        ui,
                        Icon::FileText,
                        28.0,
                        self.overlay == OverlayKind::SkillsMcp,
                        false,
                        s.rail_skills_rules,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::SkillsMcp);
                    }
                    if icons::ghost_icon_button(
                        ui,
                        Icon::History,
                        28.0,
                        self.overlay == OverlayKind::History,
                        false,
                        s.rail_history,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::History);
                    }
                    if icons::ghost_icon_button(
                        ui,
                        Icon::Search,
                        28.0,
                        self.overlay == OverlayKind::Search,
                        false,
                        s.rail_search,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::Search);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let settings_open = matches!(self.overlay, OverlayKind::Settings(_));
                        if icons::ghost_icon_button(
                            ui,
                            Icon::Settings,
                            28.0,
                            settings_open,
                            false,
                            s.rail_settings,
                        )
                        .clicked()
                        {
                            if settings_open {
                                self.overlay = OverlayKind::None;
                            } else {
                                self.overlay = OverlayKind::Settings(SettingsTab::General);
                            }
                        }

                        if icons::ghost_icon_button(
                            ui,
                            Icon::Inspector,
                            28.0,
                            self.show_inspector,
                            false,
                            s.panel_toggle,
                        )
                        .clicked()
                        {
                            self.show_inspector = !self.show_inspector;
                        }
                    });
                });
            });
    }

    // -----------------------------------------------------------------------
    // 3. Collapsible Right Inspector (Diff & Sandboxed Terminal)
    // -----------------------------------------------------------------------

    fn draw_right_inspector(&mut self, ctx: &egui::Context, p: Palette, is_compact: bool) {
        if !self.show_inspector || is_compact || self.show_onboarding {
            return;
        }
        let s = tr(self.lang);
        egui::SidePanel::right("right_inspector")
            .default_width(350.0)
            .width_range(280.0..=520.0)
            .frame(
                Frame::none()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::same(SPACE_CARD_PAD)),
            )
            .show(ctx, |ui| {
                centered_row(ui, CONTROL_HEIGHT, |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                    if tab_btn(ui, s.diff_tab, self.inspector_tab == InspectorTab::Diff, p)
                        .clicked()
                    {
                        self.inspector_tab = InspectorTab::Diff;
                    }
                    if tab_btn(
                        ui,
                        s.terminal_tab,
                        self.inspector_tab == InspectorTab::Terminal,
                        p,
                    )
                    .clicked()
                    {
                        self.inspector_tab = InspectorTab::Terminal;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::ghost_icon_button(
                            ui,
                            Icon::Close,
                            26.0,
                            false,
                            false,
                            s.close_btn,
                        )
                        .clicked()
                        {
                            self.show_inspector = false;
                        }
                    });
                });
                ui.add_space(SPACE_CARD_GAP);

                match self.inspector_tab {
                    InspectorTab::Diff => {
                        let diff_opt = self.swarm.active_worker().last_diff.clone();
                        if let Some(diff) = diff_opt {
                            ui.label(
                                RichText::new(&diff.path)
                                    .monospace()
                                    .strong()
                                    .size(FONT_CODE)
                                    .color(p.text_primary),
                            );
                            ui.add_space(SPACE_CONTROL_GAP);
                            Frame::none()
                                .fill(p.bg_surface)
                                .rounding(Rounding::same(RADIUS_BTN))
                                .inner_margin(Margin::symmetric(10.0, 8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}: {}",
                                            s.diff_reason_label, diff.reason
                                        ))
                                        .size(FONT_META)
                                        .color(p.text_secondary),
                                    );
                                });
                            ui.add_space(SPACE_CONTROL_GAP);
                            centered_row(ui, CONTROL_HEIGHT, |ui| {
                                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                                if theme::primary_button(ui, s.apply_btn, &p).clicked() {
                                    ctx.copy_text(diff.unified_diff.clone());
                                    self.set_toast(s.toast_diff_copied);
                                }
                                if theme::secondary_button(ui, s.undo_btn, &p).clicked() {
                                    self.perform_undo_checkpoint();
                                }
                            });
                            ui.add_space(SPACE_CARD_GAP);
                            ScrollArea::both().id_salt("diff_scroll").show(ui, |ui| {
                                Frame::none()
                                    .fill(p.bg_code_body)
                                    .rounding(Rounding::same(RADIUS_CARD))
                                    .inner_margin(Margin::same(12.0))
                                    .show(ui, |ui| {
                                        for line in diff.unified_diff.lines() {
                                            let col = if line.starts_with('+') {
                                                p.green
                                            } else if line.starts_with('-') {
                                                p.red
                                            } else if line.starts_with("@@") {
                                                p.accent_soft
                                            } else {
                                                p.text_secondary
                                            };
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(line)
                                                        .monospace()
                                                        .size(FONT_META)
                                                        .color(col),
                                                )
                                                .selectable(true),
                                            );
                                        }
                                    });
                            });
                        } else {
                            ui.add_space(20.0);
                            ui.label(
                                RichText::new(s.diff_empty)
                                    .size(FONT_CONTROL)
                                    .color(p.text_muted),
                            );
                        }
                    }
                    InspectorTab::Terminal => {
                        let resp = tonal_text_edit(
                            ui,
                            "term_cmd_input",
                            &mut self.term_cmd,
                            s.terminal_placeholder,
                            f32::INFINITY,
                            false,
                            p,
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            let c = self.term_cmd.trim().to_string();
                            self.term_cmd.clear();
                            if !c.is_empty() {
                                self.run_sandbox_command(c, false);
                            }
                        }
                        if self.term_running {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(s.terminal_running)
                                    .size(FONT_META)
                                    .color(p.accent_soft),
                            );
                        }
                        ui.add_space(SPACE_CONTROL_GAP);
                        ScrollArea::vertical()
                            .id_salt("term_scroll")
                            .show(ui, |ui| {
                                let logs = &self.swarm.active_worker().tool_logs;
                                if logs.is_empty() {
                                    ui.label(
                                        RichText::new(s.terminal_empty)
                                            .size(FONT_CONTROL)
                                            .color(p.text_muted),
                                    );
                                } else {
                                    for l in logs {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(l)
                                                    .monospace()
                                                    .size(FONT_META)
                                                    .color(p.text_secondary),
                                            )
                                            .selectable(true),
                                        );
                                    }
                                }
                            });
                    }
                }
            });
    }

    // -----------------------------------------------------------------------
    // 4. First-Run Guided Setup Screen (Single-Screen, Zero Scrollbar at 1120x760)
    // -----------------------------------------------------------------------

    fn draw_onboarding(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let content_w = avail_w.min(720.0);
        let side_pad = ((avail_w - content_w) * 0.5).max(0.0);
        let narrow = content_w < 540.0;

        ScrollArea::vertical()
            .id_salt("onboarding_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let top_pad = ((ui.available_height() - 560.0) * 0.25).clamp(6.0, 16.0);
                ui.add_space(top_pad);

                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        ui.spacing_mut().item_spacing.y = 10.0;

                        // Header
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            icons::brand_mark_widget(ui, 34.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(
                                    RichText::new(s.setup_title)
                                        .size(21.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new(s.setup_subtitle)
                                        .size(FONT_CONTROL)
                                        .color(p.text_secondary),
                                );
                            });
                        });

                        let section_frame = || {
                            Frame::none()
                                .fill(p.bg_surface)
                                .rounding(Rounding::same(RADIUS_CARD))
                                .inner_margin(Margin::symmetric(SPACE_CARD_PAD, 12.0))
                        };

                        // Section 1: Language & Theme
                        section_frame().show(ui, |ui| {
                            ui.set_width((content_w - SPACE_CARD_PAD * 2.0).max(200.0));
                            ui.label(
                                RichText::new(s.setup_step_appearance)
                                    .size(FONT_CONTROL)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.add_space(6.0);

                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing =
                                    Vec2::new(SPACE_CONTROL_GAP, SPACE_CONTROL_GAP);
                                let mut picked_lang = None;
                                for l in Lang::ALL {
                                    if tab_btn(ui, l.native_name(), self.lang == l, p).clicked() {
                                        picked_lang = Some(l);
                                    }
                                }
                                if let Some(l) = picked_lang {
                                    self.set_lang(ctx, l);
                                }
                            });

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = SPACE_CARD_GAP;
                                let card_w = ((ui.available_width() - SPACE_CARD_GAP) * 0.5)
                                    .clamp(120.0, 320.0);
                                if theme_mode_card(
                                    ui,
                                    card_w,
                                    48.0,
                                    ThemeMode::Dark,
                                    s.theme_dark,
                                    self.theme_mode == ThemeMode::Dark,
                                    p,
                                )
                                .clicked()
                                {
                                    self.set_theme(ctx, ThemeMode::Dark);
                                }
                                if theme_mode_card(
                                    ui,
                                    card_w,
                                    48.0,
                                    ThemeMode::Light,
                                    s.theme_light,
                                    self.theme_mode == ThemeMode::Light,
                                    p,
                                )
                                .clicked()
                                {
                                    self.set_theme(ctx, ThemeMode::Light);
                                }
                            });
                        });

                        // Section 2: Connect AI Backend
                        section_frame().show(ui, |ui| {
                            let inner_w = (content_w - SPACE_CARD_PAD * 2.0).max(200.0);
                            ui.set_width(inner_w);
                            centered_row(ui, CONTROL_HEIGHT, |ui| {
                                ui.label(
                                    RichText::new(s.setup_step_backend)
                                        .size(FONT_CONTROL)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if theme::ghost_button(ui, s.refresh_btn, &p).clicked() {
                                        self.gemini_cli_ok =
                                            GeminiCliBackend::default().resolve_binary().is_ok();
                                        self.agy_cli_ok = AntigravityCliBackend::default()
                                            .resolve_binary()
                                            .is_ok();
                                    }
                                });
                            });
                            ui.add_space(6.0);

                            let mut select_backend: Option<BackendKind> = None;
                            let mut trigger_gemini_action = false;

                            if narrow {
                                self.draw_onboarding_backend_cards(
                                    ui,
                                    inner_w,
                                    true,
                                    p,
                                    &mut select_backend,
                                    &mut trigger_gemini_action,
                                );
                            } else {
                                let card_w = ((inner_w - SPACE_CARD_GAP * 2.0) / 3.0).max(160.0);
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = SPACE_CARD_GAP;
                                    self.draw_onboarding_backend_cards(
                                        ui,
                                        card_w,
                                        false,
                                        p,
                                        &mut select_backend,
                                        &mut trigger_gemini_action,
                                    );
                                });
                            }

                            if let Some(bk) = select_backend {
                                self.set_backend(bk);
                            }
                            if trigger_gemini_action {
                                if self.gemini_cli_ok {
                                    self.launch_official_gemini_signin();
                                } else {
                                    self.trigger_in_app_gemini_install();
                                }
                            }
                            draw_install_status_inline(ui, &self.gemini_install_state, s, p);
                        });

                        // Section 3: Workspace Folder + Primary Cobalt CTA
                        section_frame().show(ui, |ui| {
                            let inner_w = (content_w - SPACE_CARD_PAD * 2.0).max(200.0);
                            ui.set_width(inner_w);
                            ui.label(
                                RichText::new(s.setup_step_workspace)
                                    .size(FONT_CONTROL)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.add_space(6.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(inner_w, CONTROL_HEIGHT),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                                    if theme::secondary_button(ui, s.workspace_apply_btn, &p)
                                        .clicked()
                                    {
                                        let cand = PathBuf::from(self.workspace_input.trim());
                                        if cand.is_dir() {
                                            self.reload_workspace(cand);
                                            self.set_toast(s.toast_workspace_updated);
                                        } else {
                                            self.set_toast(s.toast_workspace_invalid);
                                        }
                                    }
                                    if theme::secondary_button(ui, s.browse_folder_btn, &p)
                                        .clicked()
                                    {
                                        self.trigger_folder_picker(FolderPickTarget::Workspace);
                                    }
                                    tonal_text_edit(
                                        ui,
                                        "setup_workspace_input",
                                        &mut self.workspace_input,
                                        "~/projects/...",
                                        f32::INFINITY,
                                        false,
                                        p,
                                    );
                                },
                            );
                            ui.add_space(8.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(s.login_tos_note)
                                        .size(FONT_META)
                                        .color(p.text_muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if theme::primary_button(ui, s.setup_start_btn, &p).clicked() {
                                    let cand = PathBuf::from(self.workspace_input.trim());
                                    if cand.is_dir() && cand != self.workspace_root {
                                        self.reload_workspace(cand);
                                    }
                                    self.show_onboarding = false;
                                    self.persist_settings();
                                }
                            });
                        });
                        ui.add_space(8.0);
                    });
                });
            });
    }

    fn draw_onboarding_backend_cards(
        &self,
        ui: &mut egui::Ui,
        card_w: f32,
        vertical: bool,
        p: Palette,
        select_backend: &mut Option<BackendKind>,
        trigger_gemini_action: &mut bool,
    ) {
        let s = tr(self.lang);
        let cards = [
            (
                BackendKind::GeminiCli,
                "Gemini CLI",
                s.setup_gemini_desc,
                Some(self.gemini_cli_ok),
            ),
            (
                BackendKind::AntigravityCli,
                "Antigravity CLI",
                s.setup_agy_desc,
                Some(self.agy_cli_ok),
            ),
            (
                BackendKind::LocalOpenAi,
                s.onboarding_use_local,
                s.setup_local_desc,
                None,
            ),
        ];

        for (kind, title, desc, cli_ok) in cards {
            let selected = self.backend_kind == kind;
            let frame = Frame::none()
                .fill(p.bg_canvas)
                .rounding(Rounding::same(RADIUS_CARD))
                .inner_margin(Margin::same(12.0))
                .stroke(if selected {
                    Stroke::new(1.0_f32, p.accent)
                } else {
                    Stroke::new(1.0_f32, p.border_subtle)
                });

            let resp = frame
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width((card_w - 24.0).max(120.0));
                        ui.set_min_height(96.0);
                        centered_row(ui, 20.0, |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let dot_col = match cli_ok {
                                Some(true) => p.green,
                                Some(false) => p.amber,
                                None => p.accent,
                            };
                            paint_status_dot(ui, dot_col);
                            ui.label(
                                RichText::new(title)
                                    .size(FONT_CONTROL)
                                    .strong()
                                    .color(p.text_primary),
                            );
                        });
                        ui.add_space(3.0);
                        if let Some(ok) = cli_ok {
                            ui.label(
                                RichText::new(if ok { s.cli_connected } else { s.cli_missing })
                                    .size(FONT_META)
                                    .color(if ok { p.green } else { p.text_muted }),
                            );
                        } else {
                            ui.label(
                                RichText::new(s.login_ok)
                                    .size(FONT_META)
                                    .color(p.text_muted),
                            );
                        }
                        ui.add_space(3.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(desc).size(FONT_META).color(p.text_secondary),
                            )
                            .wrap(),
                        );
                        ui.add_space(SPACE_CONTROL_GAP);

                        if kind == BackendKind::GeminiCli {
                            let btn_lbl = if self.gemini_cli_ok {
                                s.login_official_signin_btn
                            } else {
                                s.login_install_btn
                            };
                            if theme::secondary_button(ui, btn_lbl, &p).clicked() {
                                *select_backend = Some(kind);
                                *trigger_gemini_action = true;
                            }
                        } else if selected {
                            ui.label(
                                RichText::new(s.login_active_badge)
                                    .size(FONT_META)
                                    .strong()
                                    .color(p.accent),
                            );
                        } else if theme::ghost_button(ui, s.login_use_backend_btn, &p).clicked() {
                            *select_backend = Some(kind);
                        }
                    });
                })
                .response
                .interact(Sense::click());

            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                *select_backend = Some(kind);
            }
            if vertical {
                ui.add_space(SPACE_CONTROL_GAP);
            }
        }
    }

    // -----------------------------------------------------------------------
    // 5. Inviting Empty State + Workflow Chips + Quick-Start Cards
    // -----------------------------------------------------------------------

    fn draw_welcome(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: Palette,
        is_compact: bool,
    ) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let content_w = avail_w.min(680.0);
        let side_pad = ((avail_w - content_w) * 0.5).max(0.0);

        let show_cli_banner = !self.gemini_cli_ok
            && !self.agy_cli_ok
            && self.backend_kind != BackendKind::LocalOpenAi;

        ScrollArea::vertical()
            .id_salt("welcome_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let top_pad = if show_cli_banner {
                    16.0
                } else if is_compact {
                    20.0
                } else {
                    (ui.available_height() * 0.12).clamp(20.0, 72.0)
                };
                ui.add_space(top_pad);

                ui.vertical_centered(|ui| {
                    icons::brand_mark_widget(ui, 40.0);
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(s.welcome_title)
                            .size(if is_compact { 20.0 } else { FONT_WELCOME })
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(s.welcome_sub)
                                .size(FONT_CONTROL)
                                .color(p.text_secondary),
                        )
                        .wrap(),
                    );
                });

                ui.add_space(20.0);

                // Conditional Borderless Tonal CLI Banner
                if show_cli_banner {
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        theme::card_frame(&p, false).show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width((content_w - SPACE_CARD_PAD * 2.0).max(200.0));
                                centered_row(ui, 22.0, |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    paint_inline_icon(ui, Icon::Key, 15.0, p.accent);
                                    ui.label(
                                        RichText::new(s.onboarding_title)
                                            .size(FONT_CONTROL)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(s.onboarding_desc)
                                            .size(FONT_META)
                                            .color(p.text_secondary),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(SPACE_CONTROL_GAP);

                                Frame::none()
                                    .fill(p.bg_code_body)
                                    .rounding(Rounding::same(RADIUS_BTN))
                                    .inner_margin(Margin::symmetric(10.0, 5.0))
                                    .show(ui, |ui| {
                                        centered_row(ui, CONTROL_HEIGHT, |ui| {
                                            ui.label(
                                                RichText::new(GEMINI_CLI_INSTALL_CMD)
                                                    .monospace()
                                                    .size(FONT_CODE)
                                                    .color(p.text_primary),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if theme::ghost_button(ui, s.copy_btn, &p)
                                                        .clicked()
                                                    {
                                                        ctx.copy_text(
                                                            GEMINI_CLI_INSTALL_CMD.to_string(),
                                                        );
                                                        self.set_toast(s.toast_install_cmd_copied);
                                                    }
                                                },
                                            );
                                        });
                                    });

                                ui.add_space(SPACE_CARD_GAP);
                                centered_row(ui, CONTROL_HEIGHT, |ui| {
                                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                                    if theme::primary_button(ui, s.login_install_btn, &p).clicked()
                                    {
                                        self.trigger_in_app_gemini_install();
                                    }
                                    if theme::secondary_button(ui, s.refresh_btn, &p).clicked() {
                                        self.gemini_cli_ok =
                                            GeminiCliBackend::default().resolve_binary().is_ok();
                                        self.agy_cli_ok = AntigravityCliBackend::default()
                                            .resolve_binary()
                                            .is_ok();
                                    }
                                    if theme::ghost_button(ui, s.onboarding_use_local, &p).clicked()
                                    {
                                        self.set_backend(BackendKind::LocalOpenAi);
                                        self.overlay = OverlayKind::Settings(SettingsTab::Account);
                                    }
                                });
                                draw_install_status_inline(ui, &self.gemini_install_state, s, p);
                            });
                        });
                    });
                    ui.add_space(SPACE_CARD_PAD);
                }

                // Natural Session Slash Workflows (Borderless Tonal Chips)
                let workflows = [
                    ("/swarm", s.slash_swarm_desc, false),
                    ("/boost", s.slash_boost_desc, false),
                    ("/plan", s.slash_plan_desc, false),
                    ("/grill-me", s.slash_grill_desc, false),
                    ("/review", s.slash_review_desc, true),
                    ("/fix", s.slash_fix_desc, true),
                ];

                let mut prefill_cmd: Option<String> = None;
                let mut immediate_cmd: Option<String> = None;

                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        ui.label(
                            RichText::new(s.workflow_section_label)
                                .size(FONT_META)
                                .strong()
                                .color(p.text_muted),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing =
                                Vec2::new(SPACE_CONTROL_GAP, SPACE_CONTROL_GAP);
                            for (cmd, desc, run_now) in workflows {
                                if workflow_chip(ui, cmd, desc, p).clicked() {
                                    if run_now {
                                        immediate_cmd = Some(cmd.to_string());
                                    } else {
                                        prefill_cmd = Some(format!("{cmd} "));
                                    }
                                }
                            }
                        });
                    });
                });

                ui.add_space(SPACE_CARD_PAD);

                // 3 Borderless Tonal Quick-Start Cards
                let cards = [
                    (
                        Icon::Spark,
                        s.card_review_title,
                        s.card_review_desc,
                        s.card_review_prompt,
                    ),
                    (
                        Icon::Bolt,
                        s.card_bug_title,
                        s.card_bug_desc,
                        s.card_bug_prompt,
                    ),
                    (
                        Icon::Folder,
                        s.card_folder_title,
                        s.card_folder_desc,
                        s.card_folder_prompt,
                    ),
                ];

                let mut clicked_prompt: Option<String> = None;
                if is_compact {
                    for (icon, title, desc, prompt) in cards {
                        ui.horizontal(|ui| {
                            ui.add_space(side_pad);
                            if quick_card(ui, Vec2::new(content_w, 72.0), icon, title, desc, p)
                                .clicked()
                            {
                                clicked_prompt = Some(prompt.to_string());
                            }
                        });
                        ui.add_space(SPACE_CONTROL_GAP);
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        ui.spacing_mut().item_spacing.x = SPACE_CARD_GAP;
                        let card_w = ((content_w - SPACE_CARD_GAP * 2.0) / 3.0).max(140.0);
                        for (icon, title, desc, prompt) in cards {
                            if quick_card(ui, Vec2::new(card_w, 114.0), icon, title, desc, p)
                                .clicked()
                            {
                                clicked_prompt = Some(prompt.to_string());
                            }
                        }
                    });
                }

                if !is_compact {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(s.shortcut_hint_bar)
                                .size(FONT_META)
                                .color(p.text_muted),
                        );
                    });
                }

                if let Some(cmd) = immediate_cmd {
                    self.try_send_input(ctx, Some(cmd));
                } else if let Some(prefix) = prefill_cmd {
                    self.input = prefix;
                    self.composer_needs_focus = true;
                } else if let Some(prompt) = clicked_prompt {
                    self.try_send_input(ctx, Some(prompt));
                }
            });
    }

    // -----------------------------------------------------------------------
    // 6. Editorial Chat Stream (Borderless Bubbles + Dynamic /swarm Strip)
    // -----------------------------------------------------------------------

    fn draw_chat_stream(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: Palette,
        is_compact: bool,
    ) {
        let s = tr(self.lang);
        let now = ui.input(|i| i.time);
        let dark_mode = self.theme_mode.is_dark();
        let active_worker_idx = self.swarm.active_index;
        let copied_msg = self.copied_msg_idx;
        let mut pending_action: Option<ChatAction> = None;
        let mut switch_worker_to: Option<usize> = None;

        let avail_w = ui.available_width();
        let content_w = if is_compact {
            avail_w
        } else {
            avail_w.min(CHAT_MAX_WIDTH)
        };
        let side_pad = ((avail_w - content_w) * 0.5).max(0.0);

        // Quiet inline dynamic `/swarm` subtask progress strip when >1 subtask active
        if self.swarm_active_session && self.swarm.workers.len() > 1 {
            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                Frame::none()
                    .fill(p.bg_surface)
                    .rounding(Rounding::same(RADIUS_CARD))
                    .inner_margin(Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width((content_w - 24.0).max(180.0));
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(SPACE_CONTROL_GAP, 4.0);
                            paint_inline_icon(ui, Icon::Swarm, 14.0, p.accent);
                            ui.label(
                                RichText::new(s.swarm_progress_hdr)
                                    .size(FONT_META)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            for (idx, worker) in self.swarm.workers.iter().enumerate() {
                                let selected = idx == active_worker_idx;
                                let dot_col = match worker.status {
                                    WorkerStatus::Running => p.accent,
                                    WorkerStatus::Done => p.green,
                                    WorkerStatus::Error => p.red,
                                    WorkerStatus::WaitingApproval => p.amber,
                                    WorkerStatus::Idle | WorkerStatus::Cancelled => p.text_muted,
                                };
                                let lbl = format!(
                                    "{} · {}",
                                    worker.title,
                                    worker_status_label(worker.status, s)
                                );
                                if subtask_chip(ui, &lbl, dot_col, selected, p).clicked() {
                                    switch_worker_to = Some(idx);
                                }
                            }
                        });
                    });
            });
            ui.add_space(SPACE_CONTROL_GAP);
        }

        if let Some(idx) = switch_worker_to {
            self.swarm.active_index = idx;
        }
        let active_worker_idx = self.swarm.active_index;

        ScrollArea::vertical()
            .id_salt(("chat_stream", active_worker_idx))
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let w = &self.swarm.workers[active_worker_idx];
                let has_diff = w.last_diff.is_some();
                let msg_count = w.messages.len();

                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        ui.set_max_width(content_w);

                        if let Some(ref banner) = w.compaction_banner {
                            Frame::none()
                                .fill(p.bg_surface)
                                .rounding(Rounding::same(RADIUS_BTN))
                                .inner_margin(Margin::symmetric(12.0, 8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(banner)
                                            .size(FONT_META)
                                            .color(p.text_secondary),
                                    );
                                });
                            ui.add_space(SPACE_CARD_GAP);
                        }

                        for (idx, msg) in w.messages.iter().enumerate() {
                            match msg.role {
                                MessageRole::User => {
                                    let bubble_max = (content_w * 0.85).max(160.0);
                                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                        Frame::none()
                                            .fill(p.bg_surface_elevated)
                                            .rounding(Rounding::same(RADIUS_CARD))
                                            .inner_margin(Margin::symmetric(14.0, 10.0))
                                            .show(ui, |ui| {
                                                ui.set_max_width(bubble_max);
                                                ui.with_layout(
                                                    Layout::top_down(Align::LEFT),
                                                    |ui| {
                                                        render_user_message_content(
                                                            ui,
                                                            &msg.content,
                                                            p,
                                                        );
                                                    },
                                                );
                                            })
                                            .response
                                            .on_hover_text(s.role_you);
                                    });
                                    ui.add_space(SPACE_CARD_PAD);
                                }
                                MessageRole::System | MessageRole::Tool => {
                                    Frame::none()
                                        .fill(p.bg_surface)
                                        .rounding(Rounding::same(RADIUS_BTN))
                                        .inner_margin(Margin::symmetric(12.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(&msg.content)
                                                    .size(FONT_META)
                                                    .color(p.text_muted),
                                            );
                                        });
                                    ui.add_space(SPACE_CARD_GAP);
                                }
                                MessageRole::Assistant => {
                                    centered_row(ui, 20.0, |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        icons::brand_mark_widget(ui, 16.0);
                                        ui.label(
                                            RichText::new(s.role_assistant)
                                                .size(FONT_META)
                                                .strong()
                                                .color(p.text_secondary),
                                        );
                                    });
                                    ui.add_space(6.0);

                                    let md_labels = MarkdownLabels {
                                        copy: s.copy_btn,
                                        copied: s.copied_btn,
                                    };
                                    let md_out = markdown::render_markdown(
                                        ui,
                                        ("msg_md", active_worker_idx, idx),
                                        &msg.content,
                                        md_labels,
                                        dark_mode,
                                    );
                                    if md_out.copied_code {
                                        pending_action =
                                            Some(ChatAction::Toast(s.toast_copied.to_string()));
                                    }

                                    ui.add_space(SPACE_CONTROL_GAP);
                                    let is_copied = match copied_msg {
                                        Some((ci, ts)) => {
                                            ci == idx && now >= ts && (now - ts) < COPY_BADGE_SECS
                                        }
                                        None => false,
                                    };
                                    if is_copied {
                                        ctx.request_repaint_after(Duration::from_millis(250));
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let copy_lbl =
                                            if is_copied { s.copied_btn } else { s.copy_btn };
                                        let copy_icon =
                                            if is_copied { Icon::Check } else { Icon::Copy };
                                        if footer_action_btn(ui, copy_icon, copy_lbl, is_copied, p)
                                            .clicked()
                                        {
                                            pending_action = Some(ChatAction::CopyText {
                                                msg_idx: idx,
                                                text: msg.content.clone(),
                                            });
                                        }

                                        if footer_action_btn(
                                            ui,
                                            Icon::Handoff,
                                            s.copy_handoff_btn,
                                            false,
                                            p,
                                        )
                                        .clicked()
                                        {
                                            pending_action =
                                                Some(ChatAction::CopyHandoff { msg_idx: idx });
                                        }

                                        if footer_action_btn(ui, Icon::Retry, s.retry_btn, false, p)
                                            .clicked()
                                        {
                                            pending_action = Some(ChatAction::RetryFrom(idx));
                                        }

                                        if has_diff
                                            && idx + 1 == msg_count
                                            && footer_action_btn(
                                                ui,
                                                Icon::Undo,
                                                s.undo_btn,
                                                false,
                                                p,
                                            )
                                            .clicked()
                                        {
                                            pending_action = Some(ChatAction::UndoCheckpoint);
                                        }
                                    });
                                    ui.add_space(20.0);
                                }
                            }
                        }

                        if w.status == WorkerStatus::Running {
                            Frame::none()
                                .fill(p.bg_surface)
                                .rounding(Rounding::same(RADIUS_BTN))
                                .inner_margin(Margin::symmetric(12.0, 6.0))
                                .show(ui, |ui| {
                                    centered_row(ui, 24.0, |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        paint_status_dot(ui, p.accent);
                                        let act = w
                                            .active_activity
                                            .as_deref()
                                            .unwrap_or(s.thinking_label);
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {} · {:.1}s",
                                                s.running_label,
                                                act,
                                                w.elapsed_secs()
                                            ))
                                            .size(FONT_META)
                                            .color(p.text_secondary),
                                        );
                                        if footer_action_btn(ui, Icon::Stop, s.stop, false, p)
                                            .clicked()
                                        {
                                            pending_action = Some(ChatAction::StopActive);
                                        }
                                    });
                                });
                            ctx.request_repaint_after(Duration::from_millis(120));
                            ui.add_space(SPACE_CARD_GAP);
                        }

                        if let Some(ref pend) = w.pending_approval {
                            Frame::none()
                                .fill(p.red_tint)
                                .rounding(Rounding::same(RADIUS_CARD))
                                .inner_margin(Margin::same(SPACE_CARD_PAD))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(s.approval_title)
                                            .strong()
                                            .size(FONT_CONTROL)
                                            .color(p.red),
                                    );
                                    ui.label(
                                        RichText::new(&pend.reason)
                                            .size(FONT_META)
                                            .color(p.text_secondary),
                                    );
                                    ui.add_space(6.0);
                                    ui.code(format!("$ {}", pend.command));
                                    ui.add_space(SPACE_CONTROL_GAP);
                                    let cmd_c = pend.command.clone();
                                    centered_row(ui, CONTROL_HEIGHT, |ui| {
                                        ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                                        if theme::primary_button(ui, s.allow_btn, &p).clicked() {
                                            pending_action = Some(ChatAction::AllowShell(cmd_c));
                                        }
                                        if theme::secondary_button(ui, s.deny_btn, &p).clicked() {
                                            pending_action = Some(ChatAction::DenyShell);
                                        }
                                    });
                                });
                            ui.add_space(SPACE_CARD_GAP);
                        }
                    });
                });
            });

        if let Some(act) = pending_action {
            match act {
                ChatAction::CopyText { msg_idx, text } => {
                    ctx.copy_text(text);
                    self.copied_msg_idx = Some((msg_idx, now));
                    self.set_toast(s.toast_copied);
                }
                ChatAction::CopyHandoff { msg_idx } => {
                    let block = self.format_handoff_markdown(msg_idx);
                    ctx.copy_text(block);
                    self.set_toast(s.toast_handoff_copied);
                }
                ChatAction::RetryFrom(msg_idx) => {
                    let retry_prompt = self.swarm.active_worker().messages[..msg_idx]
                        .iter()
                        .rev()
                        .find(|m| m.role == MessageRole::User)
                        .map(|m| m.content.clone());
                    if let Some(prompt) = retry_prompt {
                        self.dispatch_prompt(prompt, false);
                    }
                }
                ChatAction::UndoCheckpoint => {
                    self.perform_undo_checkpoint();
                }
                ChatAction::StopActive => {
                    self.swarm.stop_active();
                    self.set_toast(s.toast_stopped);
                }
                ChatAction::AllowShell(cmd) => {
                    self.run_sandbox_command(cmd, true);
                }
                ChatAction::DenyShell => {
                    let aw = self.swarm.active_worker_mut();
                    aw.pending_approval = None;
                    aw.status = WorkerStatus::Idle;
                }
                ChatAction::Toast(msg) => {
                    self.set_toast(msg);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 7. Borderless Composer + Active Rules Indicator + Auto-Edit Toggle
    // -----------------------------------------------------------------------

    fn draw_composer(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: Palette,
        is_compact: bool,
    ) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let content_w = if is_compact {
            avail_w
        } else {
            avail_w.min(CHAT_MAX_WIDTH)
        };
        let side_pad = ((avail_w - content_w) * 0.5).max(0.0);

        let (trigger, popup_query, popup_items) = self.compute_autocomplete();
        if popup_query != self.last_popup_query {
            self.last_popup_query = popup_query;
            self.popup_selected = 0;
        }
        let mut popup_applied = false;
        if !popup_items.is_empty() {
            if self.popup_selected >= popup_items.len() {
                self.popup_selected = popup_items.len() - 1;
            }
            if self.composer_focused_last_frame && !self.ime_composing {
                if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                    self.popup_selected = (self.popup_selected + 1) % popup_items.len();
                }
                if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                    self.popup_selected =
                        (self.popup_selected + popup_items.len() - 1) % popup_items.len();
                }
                if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                    if let Some(sel) = popup_items.get(self.popup_selected).cloned() {
                        self.apply_popup_selection(&sel);
                        popup_applied = true;
                    }
                }
            }
        }

        // Quiet borderless inline indicator when AGENTS.md / rules / skills are active
        if let Some(summary) = self.active_context_summary(s) {
            ui.horizontal(|ui| {
                ui.add_space(side_pad + 4.0);
                let resp = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        paint_inline_icon(ui, Icon::FileText, 12.0, p.text_muted);
                        ui.label(RichText::new(summary).size(FONT_META).color(p.text_muted));
                    })
                    .response
                    .interact(Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    self.toggle_overlay(OverlayKind::SkillsMcp);
                }
            });
            ui.add_space(4.0);
        }

        // Inline Secret Guard Banner (borderless tonal alert)
        if !self.pending_secret_hits.is_empty() {
            let mut kinds: Vec<&str> = self.pending_secret_hits.iter().map(|h| h.kind).collect();
            kinds.sort_unstable();
            kinds.dedup();
            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                Frame::none()
                    .fill(p.amber_tint)
                    .rounding(Rounding::same(RADIUS_CARD))
                    .inner_margin(Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((content_w - 24.0).max(180.0));
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                                paint_inline_icon(ui, Icon::Shield, 15.0, p.amber);
                                ui.label(
                                    RichText::new(format!(
                                        "{}: {}",
                                        s.secret_guard_title,
                                        kinds.join(", ")
                                    ))
                                    .size(FONT_META)
                                    .strong()
                                    .color(p.amber),
                                );
                                if theme::primary_button(ui, s.secret_mask_send, &p).clicked() {
                                    if let Some(prompt) = self.pending_secret_prompt.take() {
                                        let masked_prompt = SecurityGuard::mask_secrets(&prompt);
                                        for chip in &mut self.chips {
                                            if let Some(ref mut inline) = chip.inline_text {
                                                *inline = SecurityGuard::mask_secrets(inline);
                                            }
                                        }
                                        self.pending_secret_hits.clear();
                                        self.input.clear();
                                        self.dispatch_prompt(masked_prompt, false);
                                    }
                                }
                                if theme::secondary_button(ui, s.secret_cancel, &p).clicked() {
                                    self.pending_secret_hits.clear();
                                    self.pending_secret_prompt = None;
                                }
                            });
                        });
                    });
            });
            ui.add_space(6.0);
        }

        let mut send_triggered = false;
        let mut select_popup_via_enter = false;
        let can_submit_key = self.composer_focused_last_frame
            && !self.ime_composing
            && self.overlay == OverlayKind::None;
        if can_submit_key {
            let send_mods = if self.enter_to_send {
                Modifiers::NONE
            } else {
                Modifiers::COMMAND
            };
            if !popup_items.is_empty() && !popup_applied {
                if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                    select_popup_via_enter = true;
                }
            } else if ctx.input_mut(|i| i.consume_key(send_mods, Key::Enter)) {
                send_triggered = true;
            }
        }
        if select_popup_via_enter {
            if let Some(sel) = popup_items.get(self.popup_selected).cloned() {
                self.apply_popup_selection(&sel);
                popup_applied = true;
            }
        }

        let mut composer_rect = Rect::NOTHING;
        let composer_stroke = if self.composer_focused_last_frame {
            Stroke::new(1.0_f32, p.border_focus)
        } else {
            Stroke::NONE
        };

        ui.horizontal(|ui| {
            ui.add_space(side_pad);
            let inner_w = (content_w - 28.0).max(180.0);
            let frame_resp = Frame::none()
                .fill(p.bg_surface)
                .stroke(composer_stroke)
                .rounding(Rounding::same(RADIUS_COMPOSER))
                .inner_margin(Margin::symmetric(14.0, 10.0))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(inner_w);

                        if !self.chips.is_empty() {
                            let mut remove_idx: Option<usize> = None;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                for (idx, chip) in self.chips.iter().enumerate() {
                                    Frame::none()
                                        .fill(p.bg_surface_elevated)
                                        .rounding(Rounding::same(RADIUS_BTN))
                                        .inner_margin(Margin::symmetric(8.0, 4.0))
                                        .show(ui, |ui| {
                                            ui.horizontal_centered(|ui| {
                                                ui.spacing_mut().item_spacing.x = 5.0;
                                                if let Some(ref tex) = chip.texture {
                                                    ui.image((tex.id(), Vec2::new(22.0, 18.0)));
                                                }
                                                ui.label(
                                                    RichText::new(&chip.label)
                                                        .size(FONT_META)
                                                        .color(p.text_primary),
                                                );
                                                if icons::ghost_icon_button(
                                                    ui,
                                                    Icon::Close,
                                                    16.0,
                                                    false,
                                                    false,
                                                    "",
                                                )
                                                .clicked()
                                                {
                                                    remove_idx = Some(idx);
                                                }
                                            });
                                        });
                                }
                            });
                            if let Some(i) = remove_idx {
                                let removed = self.chips.remove(i);
                                if removed.is_temp_clipboard {
                                    if let Some(path) = removed.path {
                                        let _ = std::fs::remove_file(&path);
                                        self.temp_clipboard_files.retain(|tp| tp != &path);
                                    }
                                }
                            }
                            ui.add_space(6.0);
                        }

                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.input)
                                .id(Id::new("composer_input"))
                                .hint_text(RichText::new(s.input_placeholder).color(p.text_muted))
                                .font(FontId::proportional(FONT_CHAT))
                                .desired_rows(2)
                                .desired_width(inner_w)
                                .frame(false),
                        );
                        if self.composer_needs_focus {
                            resp.request_focus();
                            self.composer_needs_focus = false;
                        }
                        self.composer_focused_last_frame = resp.has_focus();

                        ui.add_space(SPACE_CONTROL_GAP);

                        centered_row(ui, 30.0, |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;

                            if icons::ghost_icon_button(
                                ui,
                                Icon::Attach,
                                30.0,
                                false,
                                false,
                                s.error_snap_btn,
                            )
                            .clicked()
                            {
                                self.trigger_error_1s_snap();
                            }

                            let current_label = MODEL_PRESETS
                                .iter()
                                .find(|(_, id, _)| *id == self.model_id)
                                .map(|(l, _, _)| *l)
                                .unwrap_or("Gemini 2.5 Pro");
                            if let Some(m) =
                                model_picker_pill(ui, current_label, &self.model_id, p)
                            {
                                self.set_model(m);
                            }

                            // Opt-in Read / Auto-Edit toggle (30px matched height)
                            let edit_lbl = if self.auto_edit {
                                s.edit_mode_auto
                            } else {
                                s.edit_mode_read
                            };
                            if auto_edit_toggle_btn(ui, edit_lbl, self.auto_edit, p)
                                .on_hover_text(s.edit_mode_tooltip)
                                .clicked()
                            {
                                self.auto_edit = !self.auto_edit;
                                self.persist_settings();
                                self.set_toast(if self.auto_edit {
                                    s.toast_auto_edit_on
                                } else {
                                    s.toast_auto_edit_off
                                });
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let is_running =
                                    self.swarm.active_worker().status == WorkerStatus::Running;
                                let tip = if is_running { s.steer_send } else { s.send };
                                let can_send =
                                    !self.input.trim().is_empty() || !self.chips.is_empty();
                                if send_btn(ui, can_send || is_running, tip, p).clicked() {
                                    send_triggered = true;
                                }
                                if is_running
                                    && icons::ghost_icon_button(
                                        ui,
                                        Icon::Stop,
                                        30.0,
                                        false,
                                        true,
                                        s.stop,
                                    )
                                    .clicked()
                                {
                                    self.swarm.stop_active();
                                    self.set_toast(s.toast_stopped);
                                }
                            });
                        });
                    });
                });
            composer_rect = frame_resp.response.rect;
        });

        if send_triggered {
            self.try_send_input(ctx, None);
        }

        // Borderless floating `@` / `/` Autocomplete Popup anchored cleanly ABOVE composer
        if !popup_items.is_empty() && !popup_applied && composer_rect != Rect::NOTHING {
            let popup_w = composer_rect.width().min(500.0);
            let max_h = (composer_rect.top() - 62.0).clamp(120.0, 260.0);
            let anchor_y = (composer_rect.top() - 8.0).max(160.0);
            let anchor_pos = Pos2::new(composer_rect.left(), anchor_y);

            let mut clicked_item: Option<PopupItem> = None;
            egui::Area::new(Id::new("autocomplete_floating_area"))
                .order(Order::Foreground)
                .pivot(Align2::LEFT_BOTTOM)
                .fixed_pos(anchor_pos)
                .show(ctx, |ui| {
                    Frame::none()
                        .fill(p.bg_surface)
                        .rounding(Rounding::same(RADIUS_CARD))
                        .inner_margin(Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.set_width((popup_w - 20.0).max(200.0));
                            ui.label(
                                RichText::new(if trigger == '@' {
                                    s.popup_at_header
                                } else {
                                    s.popup_slash_header
                                })
                                .size(FONT_META)
                                .strong()
                                .color(p.text_muted),
                            );
                            ui.add_space(6.0);
                            ScrollArea::vertical()
                                .id_salt("autocomplete_scroll")
                                .max_height(max_h - 40.0)
                                .show(ui, |ui| {
                                    Frame::none()
                                        .inner_margin(Margin {
                                            right: 10.0,
                                            ..Margin::ZERO
                                        })
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = 3.0;
                                            for (idx, item) in popup_items.iter().enumerate() {
                                                let selected = idx == self.popup_selected;
                                                let resp = draw_popup_row(ui, item, selected, p);
                                                if selected {
                                                    resp.scroll_to_me(Some(Align::Center));
                                                }
                                                if resp.clicked() {
                                                    clicked_item = Some(item.clone());
                                                }
                                            }
                                        });
                                });
                        });
                });

            if let Some(item) = clicked_item {
                self.apply_popup_selection(&item);
            }
        }
    }

    // -----------------------------------------------------------------------
    // 8. Soft-Shadow Overlay Sheets & Antigravity 2-Column Settings Dialog
    // -----------------------------------------------------------------------

    fn draw_overlays(&mut self, ctx: &egui::Context, p: Palette) {
        if self.overlay == OverlayKind::None {
            return;
        }
        let screen = ctx.screen_rect();

        egui::Area::new(Id::new("overlay_backdrop"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter()
                    .rect_filled(rect, Rounding::ZERO, p.backdrop_scrim);
                if resp.clicked() {
                    self.overlay = OverlayKind::None;
                }
            });

        if let OverlayKind::Settings(tab) = self.overlay {
            let dialog_w = (screen.width() - 32.0).min(SETTINGS_MODAL_W).max(340.0);
            let dialog_h = (screen.height() - 48.0).min(SETTINGS_MODAL_H).max(340.0);
            let detail_bg = if self.theme_mode.is_dark() {
                p.bg_canvas
            } else {
                p.bg_surface
            };

            egui::Area::new(Id::new("overlay_sheet"))
                .order(Order::Foreground)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    Frame::none()
                        .fill(detail_bg)
                        .rounding(Rounding::same(RADIUS_MODAL))
                        .shadow(theme::modal_shadow(&p))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .inner_margin(Margin::ZERO)
                        .show(ui, |ui| {
                            ui.set_width(dialog_w);
                            ui.set_height(dialog_h);
                            self.draw_settings_dialog(ui, ctx, tab, dialog_w, dialog_h, p);
                        });
                });
            return;
        }

        let max_w = match self.overlay {
            OverlayKind::Search => 580.0,
            OverlayKind::SkillsMcp => 640.0,
            _ => 540.0,
        };
        let sheet_w = (screen.width() - 32.0).min(max_w).max(300.0);
        let sheet_max_h = (screen.height() - 56.0).max(280.0);
        let (anchor, offset) = if self.overlay == OverlayKind::Search {
            (Align2::CENTER_TOP, Vec2::new(0.0, 56.0))
        } else {
            (Align2::CENTER_CENTER, Vec2::ZERO)
        };

        egui::Area::new(Id::new("overlay_sheet"))
            .order(Order::Foreground)
            .anchor(anchor, offset)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(p.bg_surface)
                    .rounding(Rounding::same(RADIUS_MODAL))
                    .shadow(theme::modal_shadow(&p))
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(Margin::same(SPACE_CARD_PAD))
                    .show(ui, |ui| {
                        ui.set_width((sheet_w - SPACE_CARD_PAD * 2.0).max(240.0));
                        ui.set_max_height(sheet_max_h);

                        match self.overlay {
                            OverlayKind::Search => self.draw_search_sheet(ui, sheet_max_h, p),
                            OverlayKind::SkillsMcp => self.draw_skills_sheet(ui, sheet_max_h, p),
                            OverlayKind::History => self.draw_history_sheet(ui, sheet_max_h, p),
                            OverlayKind::Settings(_) | OverlayKind::None => {}
                        }
                    });
            });
    }

    fn draw_sheet_header(&mut self, ui: &mut egui::Ui, icon: Icon, title: &str, p: Palette) {
        let s = tr(self.lang);
        centered_row(ui, CONTROL_HEIGHT, |ui| {
            ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
            paint_inline_icon(ui, icon, 16.0, p.accent);
            ui.label(
                RichText::new(title)
                    .size(FONT_SECTION)
                    .strong()
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::ghost_icon_button(ui, Icon::Close, 28.0, false, false, s.close_btn)
                    .clicked()
                {
                    self.overlay = OverlayKind::None;
                }
            });
        });
        ui.add_space(SPACE_CARD_GAP);
    }

    fn draw_search_sheet(&mut self, ui: &mut egui::Ui, sheet_max_h: f32, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::Search, s.search_title, p);

        let resp = tonal_text_edit(
            ui,
            "search_palette_input",
            &mut self.search_query,
            s.search_placeholder,
            f32::INFINITY,
            false,
            p,
        );
        if self.search_needs_focus {
            resp.request_focus();
            self.search_needs_focus = false;
        }
        if resp.changed() {
            self.trigger_async_search();
        }

        let total_hits = self.search_history_hits.len() + self.search_file_hits.len();
        if total_hits > 0 {
            if self.search_selected >= total_hits {
                self.search_selected = total_hits - 1;
            }
            if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                self.search_selected = (self.search_selected + 1) % total_hits;
            }
            if ui.input(|i| i.key_pressed(Key::ArrowUp)) {
                self.search_selected = (self.search_selected + total_hits - 1) % total_hits;
            }
        }
        let enter_open = total_hits > 0 && ui.input(|i| i.key_pressed(Key::Enter));

        ui.add_space(SPACE_CARD_GAP);
        let mut selected_history: Option<i64> = None;
        let mut selected_file: Option<String> = None;

        let scroll_h = (sheet_max_h - 170.0).clamp(120.0, 340.0);
        ScrollArea::vertical()
            .id_salt("search_results_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                Frame::none()
                    .inner_margin(Margin {
                        right: MODAL_SCROLL_RIGHT_PAD,
                        ..Margin::ZERO
                    })
                    .show(ui, |ui| {
                        if self.search_in_flight {
                            ui.label(
                                RichText::new(s.search_searching)
                                    .size(FONT_CONTROL)
                                    .color(p.accent_soft),
                            );
                        } else if total_hits == 0 {
                            ui.label(
                                RichText::new(s.search_empty)
                                    .size(FONT_CONTROL)
                                    .color(p.text_muted),
                            );
                        }

                        if !self.search_history_hits.is_empty() {
                            ui.label(
                                RichText::new(s.search_history_hdr)
                                    .size(FONT_META)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            ui.add_space(6.0);
                            for (idx, h) in self.search_history_hits.iter().enumerate() {
                                let is_sel = idx == self.search_selected;
                                let row_resp =
                                    search_result_row(ui, &h.session_title, &h.snippet, is_sel, p);
                                if row_resp.clicked() || (enter_open && is_sel) {
                                    selected_history = Some(h.session_id);
                                }
                                ui.add_space(4.0);
                            }
                            ui.add_space(SPACE_CONTROL_GAP);
                        }

                        if !self.search_file_hits.is_empty() {
                            ui.label(
                                RichText::new(s.search_files_hdr)
                                    .size(FONT_META)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            ui.add_space(6.0);
                            let base = self.search_history_hits.len();
                            for (i, f) in self.search_file_hits.iter().enumerate() {
                                let idx = base + i;
                                let is_sel = idx == self.search_selected;
                                let title = format!("{}:{}", f.rel_path, f.line_no);
                                let row_resp = search_result_row(ui, &title, &f.preview, is_sel, p);
                                if row_resp.clicked() || (enter_open && is_sel) {
                                    selected_file = Some(f.rel_path.clone());
                                }
                                ui.add_space(4.0);
                            }
                        }
                    });
            });

        ui.add_space(SPACE_CONTROL_GAP);
        ui.label(
            RichText::new(s.search_hint)
                .size(FONT_META)
                .color(p.text_muted),
        );

        if let Some(sid) = selected_history {
            if let Some(ref st) = self.store {
                if let Ok(msgs) = st.load_messages(sid) {
                    let w = self.swarm.active_worker_mut();
                    w.messages = msgs;
                    w.session_db_id = Some(sid);
                }
            }
            self.overlay = OverlayKind::None;
        } else if let Some(rel) = selected_file {
            let rel_native: PathBuf = rel.split('/').collect();
            let joined = self.workspace_root.join(rel_native);
            let safe_path = self
                .security_guard
                .validate_user_attached_path(&joined)
                .unwrap_or(joined);
            self.chips.push(AttachmentChip {
                label: format!("@{rel}"),
                path: Some(safe_path),
                inline_text: None,
                texture: None,
                is_temp_clipboard: false,
            });
            self.overlay = OverlayKind::None;
        }
    }

    fn draw_skills_sheet(&mut self, ui: &mut egui::Ui, sheet_max_h: f32, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::FileText, s.rail_skills_rules, p);

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
            if theme::secondary_button(ui, s.rescan_btn, &p).clicked() {
                self.refresh_rules_and_skills();
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(s.skills_pin_hint)
                            .size(FONT_META)
                            .color(p.text_muted),
                    )
                    .wrap(),
                );
            });
        });
        ui.add_space(SPACE_CARD_GAP);

        let scroll_h = (sheet_max_h - 132.0).clamp(140.0, 430.0);
        ScrollArea::vertical()
            .id_salt("skills_mcp_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                Frame::none()
                    .inner_margin(Margin {
                        right: MODAL_SCROLL_RIGHT_PAD,
                        ..Margin::ZERO
                    })
                    .show(ui, |ui| {
                        // 1. Discovered Project & Global Rules (AGENTS.md / GEMINI.md / CLAUDE.md)
                        ui.label(
                            RichText::new(s.rules_hdr)
                                .strong()
                                .size(FONT_CONTROL)
                                .color(p.text_primary),
                        );
                        ui.add_space(SPACE_CONTROL_GAP);

                        if self.agent_rules.is_empty() {
                            ui.label(
                                RichText::new(s.no_rules)
                                    .size(FONT_META)
                                    .color(p.text_muted),
                            );
                        } else {
                            let rules = self.agent_rules.clone();
                            for rule in rules {
                                let mut enabled = self.enabled_rule_paths.contains(&rule.path);
                                Frame::none()
                                    .fill(p.bg_surface_elevated)
                                    .rounding(Rounding::same(RADIUS_CARD))
                                    .inner_margin(Margin::symmetric(12.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        centered_row(ui, 24.0, |ui| {
                                            ui.spacing_mut().item_spacing.x = 8.0;
                                            if theme::checkbox(ui, &mut enabled, "", &p).changed() {
                                                if enabled {
                                                    self.enabled_rule_paths
                                                        .insert(rule.path.clone());
                                                } else {
                                                    self.enabled_rule_paths.remove(&rule.path);
                                                }
                                            }
                                            ui.label(
                                                RichText::new(&rule.filename)
                                                    .monospace()
                                                    .strong()
                                                    .size(FONT_CODE)
                                                    .color(p.text_primary),
                                            );
                                            origin_tag(ui, &rule.source, p);
                                        });
                                        let snippet: String = rule
                                            .content
                                            .lines()
                                            .find(|l| !l.trim().is_empty())
                                            .unwrap_or("")
                                            .chars()
                                            .take(96)
                                            .collect();
                                        if !snippet.is_empty() {
                                            ui.add_space(3.0);
                                            ui.label(
                                                RichText::new(snippet)
                                                    .size(FONT_META)
                                                    .color(p.text_secondary),
                                            );
                                        }
                                    });
                                ui.add_space(6.0);
                            }
                        }

                        ui.add_space(SPACE_CARD_GAP);

                        // 2. Discovered Skills (SKILL.md) with Pin checkbox + /trigger
                        ui.label(
                            RichText::new(s.skills_hdr)
                                .strong()
                                .size(FONT_CONTROL)
                                .color(p.text_primary),
                        );
                        ui.add_space(SPACE_CONTROL_GAP);

                        if self.skills.skills().is_empty() {
                            ui.label(
                                RichText::new(s.no_skills)
                                    .size(FONT_META)
                                    .color(p.text_muted),
                            );
                        } else {
                            let entries: Vec<(String, String, String)> = self
                                .skills
                                .skills()
                                .iter()
                                .map(|sk| {
                                    (
                                        sk.name.clone(),
                                        sk.description.clone(),
                                        sk.source_origin().to_string(),
                                    )
                                })
                                .collect();
                            for (name, desc, origin) in entries {
                                let mut pinned = self.pinned_skill_names.contains(&name);
                                Frame::none()
                                    .fill(p.bg_surface_elevated)
                                    .rounding(Rounding::same(RADIUS_CARD))
                                    .inner_margin(Margin::symmetric(12.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        centered_row(ui, 24.0, |ui| {
                                            ui.spacing_mut().item_spacing.x = 8.0;
                                            if theme::checkbox(ui, &mut pinned, "", &p).changed() {
                                                if pinned {
                                                    self.pinned_skill_names.insert(name.clone());
                                                } else {
                                                    self.pinned_skill_names.remove(&name);
                                                }
                                            }
                                            if ui
                                                .link(
                                                    RichText::new(format!("/{name}"))
                                                        .monospace()
                                                        .strong()
                                                        .size(FONT_CODE)
                                                        .color(p.accent_soft),
                                                )
                                                .clicked()
                                            {
                                                self.input.push_str(&format!("/{name} "));
                                                self.composer_needs_focus = true;
                                                self.overlay = OverlayKind::None;
                                            }
                                            origin_tag(ui, &origin, p);
                                        });
                                        if !desc.is_empty() {
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(&desc)
                                                    .size(FONT_META)
                                                    .color(p.text_secondary),
                                            );
                                        }
                                    });
                                ui.add_space(6.0);
                            }
                        }

                        ui.add_space(SPACE_CARD_GAP);

                        // 3. Discovered MCP Servers
                        ui.label(
                            RichText::new(s.mcp_hdr)
                                .strong()
                                .size(FONT_CONTROL)
                                .color(p.text_primary),
                        );
                        ui.add_space(SPACE_CONTROL_GAP);
                        if self.mcp.servers.is_empty() {
                            ui.label(RichText::new(s.no_mcp).size(FONT_META).color(p.text_muted));
                        } else {
                            for srv in &mut self.mcp.servers {
                                let origin = srv.source_origin().to_string();
                                let lbl = format!("{} ({})", srv.name, srv.transport);
                                centered_row(ui, 26.0, |ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    theme::checkbox(ui, &mut srv.enabled, &lbl, &p);
                                    origin_tag(ui, &origin, p);
                                });
                            }
                        }
                    });
            });
    }

    fn draw_history_sheet(&mut self, ui: &mut egui::Ui, sheet_max_h: f32, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::History, s.history_hdr, p);

        centered_row(ui, CONTROL_HEIGHT, |ui| {
            if theme::secondary_button(ui, s.undo_btn, &p).clicked() {
                self.perform_undo_checkpoint();
            }
        });
        ui.add_space(SPACE_CARD_GAP);

        let scroll_h = (sheet_max_h - 132.0).clamp(140.0, 380.0);
        ScrollArea::vertical()
            .id_salt("history_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                Frame::none()
                    .inner_margin(Margin {
                        right: MODAL_SCROLL_RIGHT_PAD,
                        ..Margin::ZERO
                    })
                    .show(ui, |ui| {
                        if self.saved_sessions.is_empty() {
                            ui.label(
                                RichText::new(s.no_history)
                                    .size(FONT_CONTROL)
                                    .color(p.text_muted),
                            );
                        } else {
                            let sessions = self.saved_sessions.clone();
                            for rec in sessions.iter().take(20) {
                                if search_result_row(ui, &rec.title, &rec.updated_at, false, p)
                                    .clicked()
                                {
                                    if let Some(ref store) = self.store {
                                        if let Ok(msgs) = store.load_messages(rec.id) {
                                            let w = self.swarm.active_worker_mut();
                                            w.messages = msgs;
                                            w.session_db_id = Some(rec.id);
                                            self.overlay = OverlayKind::None;
                                        }
                                    }
                                }
                                ui.add_space(6.0);
                            }
                        }
                    });
            });
    }

    fn draw_settings_dialog(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        active_tab: SettingsTab,
        dialog_w: f32,
        dialog_h: f32,
        p: Palette,
    ) {
        let s = tr(self.lang);
        let compact_settings = dialog_w < 620.0;
        let conn_dot = self.backend_dot_color(p);
        let theme_nav_icon = if self.theme_mode.is_dark() {
            Icon::Moon
        } else {
            Icon::Sun
        };
        let nav_items: [(SettingsTab, Icon, &str, Option<Color32>); 5] = [
            (
                SettingsTab::General,
                Icon::Settings,
                s.settings_tab_general,
                None,
            ),
            (
                SettingsTab::Appearance,
                theme_nav_icon,
                s.settings_tab_appearance,
                None,
            ),
            (
                SettingsTab::Account,
                Icon::Key,
                s.settings_tab_account,
                Some(conn_dot),
            ),
            (
                SettingsTab::Shortcuts,
                Icon::Shield,
                s.settings_tab_shortcuts,
                None,
            ),
            (SettingsTab::About, Icon::Spark, s.settings_tab_about, None),
        ];

        let outer = ui.max_rect();
        let detail_rect = if compact_settings {
            outer
        } else {
            let rail_w = SETTINGS_RAIL_W;
            let rail_rect = Rect::from_min_size(outer.min, Vec2::new(rail_w, dialog_h));
            ui.painter().rect_filled(
                rail_rect,
                Rounding {
                    nw: RADIUS_MODAL,
                    sw: RADIUS_MODAL,
                    ne: 0.0,
                    se: 0.0,
                },
                p.bg_rail,
            );
            ui.painter().line_segment(
                [
                    Pos2::new(rail_rect.right(), outer.top()),
                    Pos2::new(rail_rect.right(), outer.bottom()),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );

            let rail_inner = rail_rect.shrink2(Vec2::new(10.0, 14.0));
            let mut rail_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rail_inner)
                    .layout(Layout::top_down(Align::Min)),
            );
            rail_ui.spacing_mut().item_spacing.y = 4.0;
            rail_ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(s.settings_title)
                        .size(FONT_SECTION)
                        .strong()
                        .color(p.text_primary),
                );
            });
            rail_ui.add_space(10.0);

            for (tab, icon, label, dot) in nav_items {
                if settings_nav_item(&mut rail_ui, icon, label, active_tab == tab, dot, p).clicked()
                {
                    self.overlay = OverlayKind::Settings(tab);
                }
            }

            rail_ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new("v0.1.0").size(FONT_META).color(p.text_muted));
                });
                if settings_nav_item(ui, Icon::Bolt, s.setup_reopen_btn, false, None, p).clicked() {
                    self.overlay = OverlayKind::None;
                    self.show_onboarding = true;
                }
            });

            Rect::from_min_size(
                Pos2::new(rail_rect.right() + 1.0, outer.top()),
                Vec2::new((dialog_w - rail_w - 1.0).max(200.0), dialog_h),
            )
        };

        let detail_w = detail_rect.width();
        let mut detail_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(detail_rect)
                .layout(Layout::top_down(Align::Min)),
        );

        let (sec_title, sec_sub) = match active_tab {
            SettingsTab::General => (s.settings_tab_general, s.settings_general_sub),
            SettingsTab::Appearance => (s.settings_tab_appearance, s.settings_appearance_sub),
            SettingsTab::Account => (s.settings_tab_account, s.settings_account_sub),
            SettingsTab::Shortcuts => (s.settings_tab_shortcuts, s.settings_shortcuts_sub),
            SettingsTab::About => (s.settings_tab_about, s.settings_about_sub),
        };

        let h_pad = if compact_settings { 16.0 } else { 24.0 };
        Frame::none()
            .inner_margin(Margin {
                left: h_pad,
                right: 16.0,
                top: 18.0,
                bottom: 10.0,
            })
            .show(&mut detail_ui, |ui| {
                ui.set_width((detail_w - h_pad - 16.0).max(160.0));
                centered_row(ui, 28.0, |ui| {
                    ui.label(
                        RichText::new(sec_title)
                            .size(18.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::ghost_icon_button(
                            ui,
                            Icon::Close,
                            28.0,
                            false,
                            false,
                            s.close_btn,
                        )
                        .clicked()
                        {
                            self.overlay = OverlayKind::None;
                        }
                    });
                });
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(sec_sub)
                            .size(FONT_META)
                            .color(p.text_secondary),
                    )
                    .wrap(),
                );
                if compact_settings {
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        for (tab, _, label, _) in nav_items {
                            if tab_btn(ui, label, active_tab == tab, p).clicked() {
                                self.overlay = OverlayKind::Settings(tab);
                            }
                        }
                    });
                }
            });

        // Pinned privacy banner ABOVE ScrollArea on Account & Backends (ZERO top clipping!)
        if active_tab == SettingsTab::Account {
            Frame::none()
                .inner_margin(Margin {
                    left: h_pad,
                    right: 16.0,
                    top: 0.0,
                    bottom: 10.0,
                })
                .show(&mut detail_ui, |ui| {
                    ui.set_width((detail_w - h_pad - 16.0).max(160.0));
                    self.draw_privacy_callout(ui, p);
                });
        }

        // Flush ScrollArea to right edge of detail pane, with generous inner right gutter
        let scroll_h = detail_ui.available_height().max(120.0);
        ScrollArea::vertical()
            .id_salt(("settings_detail_scroll", active_tab as u8))
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(&mut detail_ui, |ui| {
                Frame::none()
                    .inner_margin(Margin {
                        left: h_pad,
                        right: MODAL_SCROLL_RIGHT_PAD + 4.0,
                        top: 4.0,
                        bottom: 24.0,
                    })
                    .show(ui, |ui| {
                        ui.set_width(
                            (detail_w - h_pad - MODAL_SCROLL_RIGHT_PAD - 4.0).max(160.0),
                        );
                        match active_tab {
                            SettingsTab::General => self.draw_settings_general(ui, ctx, p),
                            SettingsTab::Appearance => self.draw_settings_appearance(ui, ctx, p),
                            SettingsTab::Account => self.draw_account_backends_body(ui, ctx, p),
                            SettingsTab::Shortcuts => self.draw_settings_shortcuts(ui, p),
                            SettingsTab::About => self.draw_settings_about(ui, p),
                        }
                    });
            });
    }

    fn draw_settings_general(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let inner_w = (avail_w - 32.0).max(160.0);
        let nested_fill = if p.is_dark() {
            p.bg_surface_elevated
        } else {
            p.bg_surface
        };

        // Group 1: Language + Workspace Folder
        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width(inner_w);

            // Row 1: Language (stacked cleanly so all 5 languages fit with zero overflow)
            ui.add_space(8.0);
            ui.label(
                RichText::new(s.settings_lang)
                    .size(FONT_CONTROL)
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    RichText::new(s.settings_lang_desc)
                        .size(FONT_META)
                        .color(p.text_muted),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            let lang_opts = ["한국어", "EN", "日本語", "中文", "ES"];
            let cur_idx = Lang::ALL.iter().position(|l| *l == self.lang).unwrap_or(0);
            if let Some(next_idx) = theme::segmented_control(ui, &p, &lang_opts, cur_idx) {
                if let Some(&new_lang) = Lang::ALL.get(next_idx) {
                    self.set_lang(ctx, new_lang);
                }
            }
            ui.add_space(10.0);

            settings_row_divider(ui, p);

            // Row 2: Workspace Folder + 1-click Native Browse
            ui.add_space(10.0);
            settings_split_row(ui, s.settings_workspace, s.settings_workspace_desc, p, |ui| {
                if theme::secondary_button(ui, s.browse_folder_btn, &p).clicked() {
                    self.trigger_folder_picker(FolderPickTarget::Workspace);
                }
            });
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, CONTROL_HEIGHT),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                    if theme::secondary_button(ui, s.workspace_apply_btn, &p).clicked() {
                        let cand = PathBuf::from(self.workspace_input.trim());
                        if cand.is_dir() {
                            self.reload_workspace(cand);
                            self.set_toast(s.toast_workspace_updated);
                        } else {
                            self.set_toast(s.toast_workspace_invalid);
                        }
                    }
                    tonal_text_edit(
                        ui,
                        "settings_workspace_input",
                        &mut self.workspace_input,
                        "~/projects/...",
                        f32::INFINITY,
                        false,
                        p,
                    );
                },
            );
            ui.add_space(10.0);
        });

        ui.add_space(SPACE_CARD_GAP);

        // Group 2: Additional Allowed Folders (Multi-Drive C:/D:/E:) + External Attachments Toggle
        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width(inner_w);

            ui.add_space(8.0);
            settings_split_row(
                ui,
                s.settings_allowed_folders,
                s.settings_allowed_folders_desc,
                p,
                |ui| {
                    if theme::secondary_button(ui, s.add_folder_btn, &p).clicked() {
                        self.trigger_folder_picker(FolderPickTarget::AllowedRoot);
                    }
                },
            );
            ui.add_space(8.0);

            if self.allowed_roots.is_empty() {
                ui.label(
                    RichText::new(s.settings_no_extra_folders)
                        .size(FONT_META)
                        .color(p.text_muted),
                );
            } else {
                let mut remove_idx: Option<usize> = None;
                for (idx, root) in self.allowed_roots.iter().enumerate() {
                    Frame::none()
                        .fill(nested_fill)
                        .rounding(Rounding::same(RADIUS_BTN))
                        .inner_margin(Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            centered_row(ui, 26.0, |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                paint_inline_icon(ui, Icon::Folder, 14.0, p.accent);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(root.display().to_string())
                                            .monospace()
                                            .size(FONT_META)
                                            .color(p.text_primary),
                                    )
                                    .truncate(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icons::ghost_icon_button(
                                        ui,
                                        Icon::Close,
                                        22.0,
                                        false,
                                        true,
                                        s.close_btn,
                                    )
                                    .clicked()
                                    {
                                        remove_idx = Some(idx);
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
                if let Some(i) = remove_idx {
                    self.allowed_roots.remove(i);
                    self.sync_security_guard();
                    self.persist_settings();
                }
            }

            ui.add_space(8.0);
            settings_row_divider(ui, p);
            ui.add_space(8.0);

            let mut allow_ext = self.allow_explicit_external_files;
            settings_toggle_row(
                ui,
                s.settings_allow_external_files,
                None,
                &mut allow_ext,
                p,
            );
            if allow_ext != self.allow_explicit_external_files {
                self.allow_explicit_external_files = allow_ext;
                self.sync_security_guard();
                self.persist_settings();
            }
            ui.add_space(8.0);
        });
    }

    fn draw_settings_appearance(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let inner_w = (avail_w - 32.0).max(160.0);

        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width(inner_w);

            ui.add_space(8.0);
            let mut next_theme: Option<ThemeMode> = None;
            settings_split_row(ui, s.theme_label, s.settings_theme_desc, p, |ui| {
                let opts = [s.theme_dark, s.theme_light];
                let sel = if self.theme_mode.is_dark() { 0 } else { 1 };
                if let Some(next) = theme::segmented_control(ui, &p, &opts, sel) {
                    next_theme = Some(if next == 0 {
                        ThemeMode::Dark
                    } else {
                        ThemeMode::Light
                    });
                }
            });
            if let Some(mode) = next_theme {
                self.set_theme(ctx, mode);
            }
            ui.add_space(10.0);

            settings_row_divider(ui, p);
            ui.add_space(12.0);

            // Live Dark / Light visual preview cards
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CARD_GAP;
                let card_w = ((ui.available_width() - SPACE_CARD_GAP) * 0.5).clamp(120.0, 280.0);
                if theme_mode_card(
                    ui,
                    card_w,
                    84.0,
                    ThemeMode::Dark,
                    s.theme_dark,
                    self.theme_mode == ThemeMode::Dark,
                    p,
                )
                .clicked()
                {
                    self.set_theme(ctx, ThemeMode::Dark);
                }
                if theme_mode_card(
                    ui,
                    card_w,
                    84.0,
                    ThemeMode::Light,
                    s.theme_light,
                    self.theme_mode == ThemeMode::Light,
                    p,
                )
                .clicked()
                {
                    self.set_theme(ctx, ThemeMode::Light);
                }
            });
            ui.add_space(10.0);
        });
    }

    fn draw_settings_shortcuts(&mut self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let inner_w = (avail_w - 32.0).max(160.0);

        // Group 1: Global Hotkey, Enter to Send, Auto-Edit
        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width(inner_w);

            ui.add_space(8.0);
            let mut save_hotkey = false;
            settings_split_row(ui, s.settings_hotkey, s.settings_hotkey_desc, p, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                if theme::primary_button(ui, s.save_btn, &p).clicked() {
                    save_hotkey = true;
                }
                tonal_text_edit(
                    ui,
                    "settings_hotkey_input",
                    &mut self.hotkey_spec,
                    "Alt+Space",
                    128.0,
                    false,
                    p,
                );
            });
            if save_hotkey {
                self.rebind_global_hotkey();
            }
            ui.add_space(10.0);

            settings_row_divider(ui, p);
            ui.add_space(8.0);

            let prev_enter = self.enter_to_send;
            settings_toggle_row(
                ui,
                s.settings_enter_send,
                None,
                &mut self.enter_to_send,
                p,
            );
            if self.enter_to_send != prev_enter {
                self.persist_settings();
            }
            ui.add_space(8.0);

            settings_row_divider(ui, p);
            ui.add_space(8.0);

            let prev_auto = self.auto_edit;
            settings_toggle_row(
                ui,
                s.settings_auto_edit_title,
                Some(s.edit_mode_tooltip),
                &mut self.auto_edit,
                p,
            );
            if self.auto_edit != prev_auto {
                self.persist_settings();
                self.set_toast(if self.auto_edit {
                    s.toast_auto_edit_on
                } else {
                    s.toast_auto_edit_off
                });
            }
            ui.add_space(8.0);
        });

        ui.add_space(SPACE_CARD_GAP);

        // Group 2: Pre-send Secret Guard & Fullscreen Auto-Yield toggles
        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width(inner_w);

            ui.add_space(8.0);
            let prev_guard = self.secret_guard_enabled;
            settings_toggle_row(
                ui,
                s.settings_secret_guard_title,
                Some(s.privacy_secret_guard_desc),
                &mut self.secret_guard_enabled,
                p,
            );
            if self.secret_guard_enabled != prev_guard {
                self.persist_settings();
            }
            ui.add_space(8.0);

            settings_row_divider(ui, p);
            ui.add_space(8.0);

            let prev_fs = self.fullscreen_auto_yield;
            settings_toggle_row(
                ui,
                s.settings_fullscreen_title,
                Some(s.privacy_fullscreen_desc),
                &mut self.fullscreen_auto_yield,
                p,
            );
            if self.fullscreen_auto_yield != prev_fs {
                self.persist_settings();
            }
            ui.add_space(8.0);
        });
    }

    fn draw_settings_about(&self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();

        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width((avail_w - 32.0).max(160.0));
            ui.add_space(8.0);
            centered_row(ui, 40.0, |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                icons::brand_mark_widget(ui, 36.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("gemini-dock v0.1.0")
                            .size(FONT_SECTION)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new("Pure Rust · egui/eframe · SQLite FTS5 · GPL-3.0")
                            .size(FONT_META)
                            .color(p.text_muted),
                    );
                });
            });
            ui.add_space(8.0);
        });

        ui.add_space(SPACE_CARD_GAP);

        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width((avail_w - 32.0).max(160.0));
            ui.add_space(8.0);
            ui.label(
                RichText::new(s.settings_about_hdr)
                    .size(FONT_CONTROL)
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    RichText::new(s.trademark_disclaimer)
                        .size(FONT_META)
                        .color(p.text_secondary),
                )
                .wrap(),
            );
            ui.add_space(8.0);
        });
    }

    fn draw_privacy_callout(&self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        Frame::none()
            .fill(p.accent_tint)
            .rounding(Rounding::same(RADIUS_CARD))
            .inner_margin(Margin::symmetric(12.0, 9.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                    ui.vertical(|ui| {
                        ui.add_space(2.0);
                        paint_inline_icon(ui, Icon::Shield, 15.0, p.accent);
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(s.login_tos_note)
                                .size(FONT_META)
                                .color(p.text_secondary),
                        )
                        .wrap(),
                    );
                });
            });
    }

    fn draw_account_backends_body(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        let avail_w = ui.available_width();
        let inner_w = (avail_w - 32.0).max(160.0);

        ui.label(
            RichText::new(s.settings_cli_status)
                .size(FONT_META)
                .strong()
                .color(p.text_muted),
        );
        ui.add_space(6.0);

        // Card 1: Official Gemini CLI (In-App Background Install + Google Sign-In + GEMINI_API_KEY)
        let gemini_active = self.backend_kind == BackendKind::GeminiCli;
        settings_backend_frame(&p, gemini_active).show(ui, |ui| {
            ui.set_width(inner_w);
            ui.add_space(6.0);
            centered_row(ui, CONTROL_HEIGHT, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                paint_status_dot(ui, if self.gemini_cli_ok { p.green } else { p.amber });
                ui.label(
                    RichText::new("Gemini CLI")
                        .strong()
                        .size(FONT_CONTROL)
                        .color(p.text_primary),
                );
                ui.label(
                    RichText::new(if self.gemini_cli_ok {
                        s.cli_connected
                    } else {
                        s.cli_missing
                    })
                    .size(FONT_META)
                    .color(if self.gemini_cli_ok {
                        p.green
                    } else {
                        p.text_muted
                    }),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if gemini_active {
                        active_tag(ui, s.login_active_badge, p);
                    } else if theme::ghost_button(ui, s.login_use_backend_btn, &p).clicked() {
                        self.set_backend(BackendKind::GeminiCli);
                    }
                });
            });
            ui.add_space(6.0);

            if !self.gemini_cli_ok {
                Frame::none()
                    .fill(p.bg_code_body)
                    .rounding(Rounding::same(RADIUS_BTN))
                    .inner_margin(Margin::symmetric(10.0, 5.0))
                    .show(ui, |ui| {
                        centered_row(ui, 26.0, |ui| {
                            ui.label(
                                RichText::new(GEMINI_CLI_INSTALL_CMD)
                                    .monospace()
                                    .size(FONT_META)
                                    .color(p.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if theme::ghost_button(ui, s.copy_btn, &p).clicked() {
                                    ctx.copy_text(GEMINI_CLI_INSTALL_CMD.to_string());
                                    self.set_toast(s.toast_install_cmd_copied);
                                }
                            });
                        });
                    });
                ui.add_space(SPACE_CONTROL_GAP);
            }

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(SPACE_CONTROL_GAP, 6.0);
                if self.gemini_cli_ok {
                    if theme::secondary_button(ui, s.login_official_signin_btn, &p).clicked() {
                        self.launch_official_gemini_signin();
                    }
                } else if theme::primary_button(ui, s.login_install_btn, &p).clicked() {
                    self.trigger_in_app_gemini_install();
                }
                if theme::secondary_button(ui, s.login_test_btn, &p).clicked() {
                    self.trigger_backend_test(BackendKind::GeminiCli);
                }
            });
            draw_conn_test_state_block(ui, &self.gemini_test, s, p);
            draw_install_status_inline(ui, &self.gemini_install_state, s, p);

            if self.gemini_cli_ok {
                ui.add_space(6.0);
                let hint_fill = if self.gemini_signin_hint_shown {
                    p.accent_tint
                } else if p.is_dark() {
                    p.bg_surface_elevated
                } else {
                    p.bg_surface
                };
                Frame::none()
                    .fill(hint_fill)
                    .rounding(Rounding::same(RADIUS_BTN))
                    .inner_margin(Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(s.login_signin_hint)
                                    .size(FONT_META)
                                    .color(p.text_secondary),
                            )
                            .wrap(),
                        );
                    });
            }

            ui.add_space(10.0);
            settings_row_divider(ui, p);
            ui.add_space(8.0);

            // Direct in-app Official GEMINI_API_KEY (zero terminal popup ever!)
            ui.label(
                RichText::new(s.login_gemini_api_key_label)
                    .size(FONT_META)
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    RichText::new(s.login_gemini_api_key_hint)
                        .size(FONT_META)
                        .color(p.text_muted),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, CONTROL_HEIGHT),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                    let has_key = self.gemini_api_key.is_some();
                    if has_key && theme::ghost_button(ui, s.clear_btn, &p).clicked() {
                        self.gemini_api_key = None;
                        self.gemini_api_key_input.clear();
                        self.persist_settings();
                        self.set_toast(s.toast_settings_saved);
                    }
                    if theme::primary_button(ui, s.save_btn, &p).clicked() {
                        let clean = self.gemini_api_key_input.trim();
                        self.gemini_api_key = if clean.is_empty() {
                            None
                        } else {
                            Some(clean.to_string())
                        };
                        self.persist_settings();
                        self.set_toast(s.toast_settings_saved);
                    }
                    tonal_text_edit(
                        ui,
                        "gemini_api_key_input",
                        &mut self.gemini_api_key_input,
                        "AIza...",
                        f32::INFINITY,
                        true,
                        p,
                    );
                },
            );
            ui.add_space(8.0);
        });

        ui.add_space(SPACE_CARD_GAP);

        // Card 2: Antigravity CLI (agy)
        let agy_active = self.backend_kind == BackendKind::AntigravityCli;
        settings_backend_frame(&p, agy_active).show(ui, |ui| {
            ui.set_width(inner_w);
            ui.add_space(6.0);
            centered_row(ui, CONTROL_HEIGHT, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                paint_status_dot(ui, if self.agy_cli_ok { p.green } else { p.amber });
                ui.label(
                    RichText::new("Antigravity CLI (agy)")
                        .strong()
                        .size(FONT_CONTROL)
                        .color(p.text_primary),
                );
                ui.label(
                    RichText::new(if self.agy_cli_ok {
                        s.cli_connected
                    } else {
                        s.cli_missing
                    })
                    .size(FONT_META)
                    .color(if self.agy_cli_ok {
                        p.green
                    } else {
                        p.text_muted
                    }),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if agy_active {
                        active_tag(ui, s.login_active_badge, p);
                    } else if theme::ghost_button(ui, s.login_use_backend_btn, &p).clicked() {
                        self.set_backend(BackendKind::AntigravityCli);
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(SPACE_CONTROL_GAP, 6.0);
                if theme::secondary_button(ui, s.login_test_btn, &p).clicked() {
                    self.trigger_backend_test(BackendKind::AntigravityCli);
                }
            });
            draw_conn_test_state_block(ui, &self.agy_test, s, p);
            ui.add_space(8.0);
        });

        ui.add_space(SPACE_CARD_GAP);

        // Card 3: Local OpenAI-Compatible API
        let local_active = self.backend_kind == BackendKind::LocalOpenAi;
        settings_backend_frame(&p, local_active).show(ui, |ui| {
            ui.set_width(inner_w);
            ui.add_space(6.0);
            centered_row(ui, CONTROL_HEIGHT, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                paint_status_dot(ui, p.accent);
                ui.label(
                    RichText::new(s.settings_local_api)
                        .strong()
                        .size(FONT_CONTROL)
                        .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if local_active {
                        active_tag(ui, s.login_active_badge, p);
                    } else if theme::ghost_button(ui, s.login_use_backend_btn, &p).clicked() {
                        self.set_backend(BackendKind::LocalOpenAi);
                    }
                });
            });
            ui.add_space(8.0);

            let label_w = 104.0;
            let field_w = (inner_w - label_w - SPACE_CONTROL_GAP).max(160.0);

            centered_row(ui, CONTROL_HEIGHT, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                ui.add_sized(
                    Vec2::new(label_w, CONTROL_HEIGHT),
                    egui::Label::new(
                        RichText::new(s.login_local_url_label)
                            .size(FONT_META)
                            .color(p.text_secondary),
                    ),
                );
                tonal_text_edit(
                    ui,
                    "local_url_input",
                    &mut self.local_config.base_url,
                    "http://127.0.0.1:8080",
                    field_w,
                    false,
                    p,
                );
            });
            ui.add_space(6.0);

            centered_row(ui, CONTROL_HEIGHT, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                ui.add_sized(
                    Vec2::new(label_w, CONTROL_HEIGHT),
                    egui::Label::new(
                        RichText::new(s.login_local_model_label)
                            .size(FONT_META)
                            .color(p.text_secondary),
                    ),
                );
                tonal_text_edit(
                    ui,
                    "local_model_input",
                    &mut self.local_config.model,
                    "local-model",
                    field_w,
                    false,
                    p,
                );
            });
            ui.add_space(6.0);

            centered_row(ui, CONTROL_HEIGHT, |ui| {
                ui.spacing_mut().item_spacing.x = SPACE_CONTROL_GAP;
                ui.add_sized(
                    Vec2::new(label_w, CONTROL_HEIGHT),
                    egui::Label::new(
                        RichText::new(s.login_local_api_key)
                            .size(FONT_META)
                            .color(p.text_secondary),
                    ),
                );
                tonal_text_edit(
                    ui,
                    "local_key_input",
                    &mut self.local_api_key_input,
                    "",
                    field_w,
                    true,
                    p,
                );
            });
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(SPACE_CONTROL_GAP, 6.0);
                if theme::secondary_button(ui, s.save_btn, &p).clicked() {
                    let key = self.local_api_key_input.trim();
                    self.local_config.api_key = if key.is_empty() {
                        None
                    } else {
                        Some(key.to_string())
                    };
                    self.persist_settings();
                    self.set_toast(s.toast_settings_saved);
                }
                if theme::secondary_button(ui, s.login_test_btn, &p).clicked() {
                    self.trigger_backend_test(BackendKind::LocalOpenAi);
                }
            });
            draw_conn_test_state_block(ui, &self.local_test, s, p);
            ui.add_space(8.0);
        });

        ui.add_space(SPACE_CARD_GAP);

        // Quota Auto-Fallback Group (with crisp Unicode arrows →)
        theme::settings_group_frame(&p).show(ui, |ui| {
            ui.set_width(inner_w);
            ui.add_space(6.0);
            let prev_fb = self.fallback_chain.enabled;
            settings_toggle_row(
                ui,
                s.settings_fallback,
                None,
                &mut self.fallback_chain.enabled,
                p,
            );
            if self.fallback_chain.enabled != prev_fb {
                self.persist_settings();
            }
            ui.add_space(6.0);
        });
    }

    fn rebind_global_hotkey(&mut self) {
        let s = tr(self.lang);
        let new_spec = self.hotkey_spec.trim().to_string();
        if let Some(ref mut handle) = self.hotkey_handle {
            match handle.rebind(&new_spec) {
                Ok(new_id) => {
                    if let Some(ref listener) = self.hotkey_listener {
                        listener.set_hotkey_id(new_id);
                    }
                    self.persist_settings();
                    self.set_toast(format!("{}: {new_spec}", s.toast_hotkey_prefix));
                }
                Err(e) => self.set_toast(e.to_string()),
            }
        } else {
            match GlobalHotkeyHandle::register(&new_spec) {
                Ok(handle) => {
                    let id = handle.hotkey_id();
                    if let Some(ref listener) = self.hotkey_listener {
                        listener.set_hotkey_id(id);
                    } else {
                        let ctx_cb = self.egui_ctx.clone();
                        let min_flag = Arc::clone(&self.window_minimized);
                        let focus_flag = Arc::clone(&self.window_focused);
                        self.hotkey_listener = Some(spawn_hotkey_listener(id, move || {
                            let is_min = min_flag.load(Ordering::SeqCst);
                            let is_foc = focus_flag.load(Ordering::SeqCst);
                            if is_min || !is_foc {
                                ctx_cb.send_viewport_cmd(ViewportCommand::Visible(true));
                                ctx_cb.send_viewport_cmd(ViewportCommand::Minimized(false));
                                ctx_cb.send_viewport_cmd(ViewportCommand::Focus);
                                min_flag.store(false, Ordering::SeqCst);
                                focus_flag.store(true, Ordering::SeqCst);
                            } else {
                                ctx_cb.send_viewport_cmd(ViewportCommand::Minimized(true));
                                min_flag.store(true, Ordering::SeqCst);
                                focus_flag.store(false, Ordering::SeqCst);
                            }
                            ctx_cb.request_repaint();
                        }));
                    }
                    self.hotkey_handle = Some(handle);
                    self.persist_settings();
                    self.set_toast(format!("{}: {new_spec}", s.toast_hotkey_prefix));
                }
                Err(e) => self.set_toast(e.to_string()),
            }
        }
    }

    // -----------------------------------------------------------------------
    // 9. Borderless Toast + 8-Way Frameless Resize + 1px Outer Edge
    // -----------------------------------------------------------------------

    fn draw_toast(&mut self, ctx: &egui::Context, p: Palette) {
        let Some((ref msg, ts)) = self.toast else {
            return;
        };
        let elapsed = ts.elapsed().as_secs_f32();
        if elapsed >= TOAST_DURATION_SECS {
            self.toast = None;
            return;
        }
        let remaining = (TOAST_DURATION_SECS - elapsed).max(0.05);
        ctx.request_repaint_after(Duration::from_secs_f32(remaining));

        egui::Area::new(Id::new("floating_toast"))
            .order(Order::Tooltip)
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 48.0))
            .interactable(false)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(p.bg_surface_elevated)
                    .rounding(Rounding::same(RADIUS_BTN))
                    .shadow(theme::modal_shadow(&p))
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(Margin::symmetric(14.0, 8.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).size(FONT_CONTROL).color(p.text_primary));
                    });
            });
    }

    fn handle_frameless_resize_and_border(&mut self, ctx: &egui::Context, p: Palette) {
        let rect = ctx.screen_rect();

        // Crisp 1px outer window edge (Win11 native DWM draws its own rounded border when active)
        let native_win11_border = cfg!(target_os = "windows")
            && self.screenshot_out.is_none()
            && self.win11_chrome_applied;
        if !self.is_maximized && !native_win11_border {
            ctx.layer_painter(LayerId::new(
                Order::Foreground,
                Id::new("outer_window_border"),
            ))
            .rect_stroke(
                rect.shrink(0.5),
                Rounding::ZERO,
                Stroke::new(1.0_f32, p.border_subtle),
            );
        }

        if self.is_maximized || ctx.is_using_pointer() {
            return;
        }
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };

        let left = pos.x - rect.left() <= RESIZE_BORDER_PX;
        let right = rect.right() - pos.x <= RESIZE_BORDER_PX;
        let top = pos.y - rect.top() <= RESIZE_BORDER_PX;
        let bottom = rect.bottom() - pos.y <= RESIZE_BORDER_PX;

        let dir_and_cursor = match (left, right, top, bottom) {
            (true, false, true, false) => {
                Some((ResizeDirection::NorthWest, CursorIcon::ResizeNwSe))
            }
            (false, true, true, false) => {
                Some((ResizeDirection::NorthEast, CursorIcon::ResizeNeSw))
            }
            (true, false, false, true) => {
                Some((ResizeDirection::SouthWest, CursorIcon::ResizeNeSw))
            }
            (false, true, false, true) => {
                Some((ResizeDirection::SouthEast, CursorIcon::ResizeNwSe))
            }
            (true, false, false, false) => {
                Some((ResizeDirection::West, CursorIcon::ResizeHorizontal))
            }
            (false, true, false, false) => {
                Some((ResizeDirection::East, CursorIcon::ResizeHorizontal))
            }
            (false, false, true, false) => {
                Some((ResizeDirection::North, CursorIcon::ResizeVertical))
            }
            (false, false, false, true) => {
                Some((ResizeDirection::South, CursorIcon::ResizeVertical))
            }
            _ => None,
        };

        if let Some((dir, icon)) = dir_and_cursor {
            ctx.set_cursor_icon(icon);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        }
    }

    fn handle_screenshot_capture(&mut self, ctx: &egui::Context) {
        let Some(out_path) = self.screenshot_out.clone() else {
            return;
        };

        let captured = ctx.input(|i| {
            i.raw.events.iter().find_map(|ev| match ev {
                Event::Screenshot { image, .. } => Some(Arc::clone(image)),
                _ => None,
            })
        });

        if let Some(img) = captured {
            if let Some(parent) = out_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut rgba = Vec::with_capacity(img.pixels.len() * 4);
            for px in &img.pixels {
                rgba.extend_from_slice(&px.to_array());
            }
            let _ = image::save_buffer(
                &out_path,
                &rgba,
                img.size[0] as u32,
                img.size[1] as u32,
                image::ColorType::Rgba8,
            );
            self.screenshot_out = None;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        self.screenshot_frames += 1;
        if self.screenshot_frames >= 5 && !self.screenshot_requested {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot);
        }
        ctx.request_repaint();
    }
}

impl eframe::App for GeminiDockApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let [r, g, b, _] = theme::palette(self.theme_mode).bg_canvas.to_array();
        [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_worker_events();
        self.drain_bg_results();
        self.handle_fullscreen_auto_yield(ctx);

        ctx.input(|i| {
            let vp = i.viewport();
            if let Some(m) = vp.maximized {
                self.is_maximized = m;
            }
            if let Some(min) = vp.minimized {
                self.window_minimized.store(min, Ordering::SeqCst);
            }
            if let Some(foc) = vp.focused {
                self.window_focused.store(foc, Ordering::SeqCst);
            }
            for ev in &i.raw.events {
                if let Event::Ime(ime) = ev {
                    match ime {
                        ImeEvent::Preedit(s) => self.ime_composing = !s.is_empty(),
                        ImeEvent::Commit(_) | ImeEvent::Disabled => self.ime_composing = false,
                        ImeEvent::Enabled => {}
                    }
                }
            }
        });

        if !self.win11_chrome_applied || self.is_maximized != self.last_chrome_maximized {
            let applied =
                apply_win11_window_chrome_ex(self.theme_mode.is_dark(), self.is_maximized);
            if applied {
                self.win11_chrome_applied = true;
                self.last_chrome_maximized = self.is_maximized;
            }
        }

        let p = theme::palette(self.theme_mode);
        let screen_w = ctx.screen_rect().width();
        let is_compact = screen_w < COMPACT_BREAKPOINT;

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.overlay != OverlayKind::None {
                self.overlay = OverlayKind::None;
            } else if !self.pending_secret_hits.is_empty() {
                self.pending_secret_hits.clear();
                self.pending_secret_prompt = None;
            } else if self.swarm.active_worker().status == WorkerStatus::Running {
                self.swarm.stop_active();
                self.set_toast(tr(self.lang).toast_stopped);
            }
        }
        if !self.show_onboarding && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            self.toggle_overlay(OverlayKind::Search);
        }
        if !self.show_onboarding
            && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::E))
        {
            self.trigger_error_1s_snap();
        }
        if !self.show_onboarding
            && self.composer_focused_last_frame
            && self.overlay == OverlayKind::None
            && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::V))
        {
            self.handle_clipboard_image_paste(ctx);
        }

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for f in dropped {
            if let Some(raw_path) = f.path {
                let path = match self.security_guard.validate_user_attached_path(&raw_path) {
                    Ok(valid) => valid,
                    Err(_) => {
                        self.set_toast(tr(self.lang).toast_path_blocked);
                        continue;
                    }
                };
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                let tex = if std::fs::metadata(&path).is_ok_and(|m| m.len() <= 10 * 1024 * 1024) {
                    image::open(&path).ok().map(|dyn_img| {
                        let thumb = dyn_img
                            .thumbnail(MAX_THUMBNAIL_PX, MAX_THUMBNAIL_PX)
                            .to_rgba8();
                        let size = [thumb.width() as usize, thumb.height() as usize];
                        let color_img = ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
                        ctx.load_texture(&name, color_img, egui::TextureOptions::LINEAR)
                    })
                } else {
                    None
                };
                self.chips.push(AttachmentChip {
                    label: name,
                    path: Some(path),
                    inline_text: None,
                    texture: tex,
                    is_temp_clipboard: false,
                });
            }
        }

        // 1. Minimal 40px Titlebar
        self.draw_titlebar(ctx, p, screen_w);

        // 2. Navigation (hidden during First-Run Guided Setup)
        if !self.show_onboarding {
            if is_compact {
                self.draw_compact_nav(ctx, p);
            } else {
                self.draw_left_sidebar(ctx, p);
            }
        }

        // 3. Collapsible Right Diff/Terminal Inspector
        self.draw_right_inspector(ctx, p, is_compact);

        // 4. Auto-sized Bottom Composer Panel (never clips or drops below viewport!)
        let pad_x = if is_compact { 14.0 } else { 28.0 };
        if !self.show_onboarding {
            let m = Margin {
                left: pad_x,
                right: pad_x,
                top: 6.0,
                bottom: 14.0,
            };
            egui::TopBottomPanel::bottom("composer_panel")
                .resizable(false)
                .frame(Frame::none().fill(p.bg_canvas).inner_margin(m))
                .show(ctx, |ui| {
                    self.draw_composer(ui, ctx, p, is_compact);
                });
        }

        // 5. Main Canvas (First-Run Guided Setup OR Chat Canvas)
        let canvas_m = Margin {
            left: pad_x,
            right: pad_x,
            top: 10.0,
            bottom: 4.0,
        };
        egui::CentralPanel::default()
            .frame(Frame::none().fill(p.bg_canvas).inner_margin(canvas_m))
            .show(ctx, |ui| {
                if self.show_onboarding {
                    self.draw_onboarding(ui, ctx, p);
                    return;
                }

                if self.swarm.active_worker().messages.is_empty() {
                    self.draw_welcome(ui, ctx, p, is_compact);
                } else {
                    self.draw_chat_stream(ui, ctx, p, is_compact);
                }

                if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
                    let s = tr(self.lang);
                    let r = ctx.screen_rect().shrink(14.0);
                    ui.painter()
                        .rect_filled(r, Rounding::same(RADIUS_CARD), p.backdrop_scrim);
                    ui.painter().rect_stroke(
                        r,
                        Rounding::same(RADIUS_CARD),
                        Stroke::new(2.0_f32, p.accent),
                    );
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        s.drop_overlay,
                        FontId::proportional(FONT_SECTION),
                        p.text_primary,
                    );
                }
            });

        // 5. Borderless Overlay Sheets
        self.draw_overlays(ctx, p);

        // 6. Floating Top-Center Toast
        self.draw_toast(ctx, p);

        // 7. 8-Direction Frameless Resize & Crisp 1px Outer Border
        self.handle_frameless_resize_and_border(ctx, p);

        // 8. Headless-Safe Self-Screenshot Capture
        self.handle_screenshot_capture(ctx);
    }
}

// ---------------------------------------------------------------------------
// Helper Functions & Unified Borderless Component Widgets
// ---------------------------------------------------------------------------

fn backend_for_model(model_id: &str) -> BackendKind {
    let low = model_id.to_ascii_lowercase();
    if low.starts_with("agy") {
        BackendKind::AntigravityCli
    } else if low == "local" || low.starts_with("local-") {
        BackendKind::LocalOpenAi
    } else {
        BackendKind::GeminiCli
    }
}

fn resolve_initial_backend_and_model(
    saved: &AppSettings,
    gemini_cli_ok: bool,
    agy_cli_ok: bool,
) -> (BackendKind, String) {
    if let Some(bk) = saved.backend_kind {
        let model = match bk {
            BackendKind::GeminiCli => {
                if saved.model_id.starts_with("gemini-") {
                    saved.model_id.clone()
                } else {
                    "gemini-2.5-pro".to_string()
                }
            }
            BackendKind::AntigravityCli => "agy-default".to_string(),
            BackendKind::LocalOpenAi => "local".to_string(),
        };
        return (bk, model);
    }
    if gemini_cli_ok {
        (BackendKind::GeminiCli, "gemini-2.5-pro".to_string())
    } else if agy_cli_ok {
        (BackendKind::AntigravityCli, "agy-default".to_string())
    } else {
        (BackendKind::GeminiCli, "gemini-2.5-pro".to_string())
    }
}

fn collect_git_diff(root: &Path, max_chars: usize) -> String {
    let mut cmd = Command::new("git");
    cmd.args(["diff"]).current_dir(root);
    apply_no_window_std(&mut cmd);
    cmd.output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .chars()
                .take(max_chars)
                .collect::<String>()
        })
        .unwrap_or_default()
}

fn build_error_snap_bundle(root: &Path, clip_text: Option<&str>) -> String {
    let mut bundle = String::new();
    if let Some(txt) = clip_text {
        bundle.push_str("### Clipboard Error Log\n");
        bundle.push_str(&txt.chars().take(2500).collect::<String>());
        bundle.push_str("\n\n");
    }
    let mut git_cmd = Command::new("git");
    git_cmd.args(["diff", "--stat"]).current_dir(root);
    apply_no_window_std(&mut git_cmd);
    if let Ok(out) = git_cmd.output() {
        let diff_txt = String::from_utf8_lossy(&out.stdout);
        if !diff_txt.trim().is_empty() {
            bundle.push_str("### git diff --stat\n");
            bundle.push_str(&diff_txt);
        }
    }
    bundle
}

fn format_handoff_block(
    workspace_name: &str,
    user_prompt: &str,
    assistant_reply: &str,
    last_diff: Option<&DiffPreview>,
) -> String {
    let mut out = String::new();
    out.push_str("## Context from gemini-dock\n");
    out.push_str(&format!("- **Workspace**: `{workspace_name}`\n\n"));
    if !user_prompt.trim().is_empty() {
        out.push_str("### Request\n");
        out.push_str(user_prompt.trim());
        out.push_str("\n\n");
    }
    out.push_str("### Analysis / Output\n");
    out.push_str(assistant_reply.trim());
    out.push('\n');
    if let Some(diff) = last_diff {
        out.push_str(&format!(
            "\n### Diff (`{}` — {})\n```diff\n{}\n```\n",
            diff.path,
            diff.reason,
            diff.unified_diff.trim()
        ));
    }
    out
}

fn worker_status_label(status: WorkerStatus, s: &Strings) -> &'static str {
    match status {
        WorkerStatus::Idle => s.worker_status_idle,
        WorkerStatus::Running => s.worker_status_running,
        WorkerStatus::WaitingApproval => s.worker_status_waiting,
        WorkerStatus::Done => s.worker_status_done,
        WorkerStatus::Cancelled => s.worker_status_cancelled,
        WorkerStatus::Error => s.worker_status_error,
    }
}

fn probe_cli_version(bin: &Path) -> (bool, String) {
    let mut cmd = Command::new(bin);
    cmd.arg("--version");
    prepend_path_env(&mut cmd, bin.parent());
    apply_no_window_std(&mut cmd);
    match cmd.output() {
        Ok(out) if out.status.success() => {
            let txt = String::from_utf8_lossy(&out.stdout);
            let first = txt.lines().next().unwrap_or("OK").trim();
            let detail = if first.is_empty() { "OK" } else { first };
            (true, detail.chars().take(40).collect())
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr);
            let first = err.lines().next().unwrap_or("non-zero exit").trim();
            (false, first.chars().take(48).collect())
        }
        Err(e) => (false, e.to_string()),
    }
}

fn probe_local_openai(base_url: &str) -> (bool, String) {
    let trimmed = base_url.trim();
    if trimmed.contains(['\r', '\n']) {
        return (false, "Invalid URL characters".to_string());
    }
    let without_scheme = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    let host_port = without_scheme.split('/').next().unwrap_or("127.0.0.1:8080");
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else if trimmed.starts_with("https://") {
        format!("{host_port}:443")
    } else {
        format!("{host_port}:80")
    };
    let Ok(mut addrs) = std::net::ToSocketAddrs::to_socket_addrs(addr.as_str()) else {
        return (false, format!("Invalid host: {host_port}"));
    };
    let Some(sock) = addrs.next() else {
        return (false, format!("Could not resolve {host_port}"));
    };
    match std::net::TcpStream::connect_timeout(&sock, Duration::from_secs(2)) {
        Ok(mut stream) => {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
            if trimmed.starts_with("http://") {
                let req = format!(
                    "GET /v1/models HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(req.as_bytes());
            }
            (true, format!("Reachable ({host_port})"))
        }
        Err(e) => (false, format!("{host_port}: {e}")),
    }
}

fn make_demo_thumbnail(ctx: &egui::Context) -> TextureHandle {
    let w = 44usize;
    let h = 34usize;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let col = if y < 6 {
                Color32::from_rgb(24, 30, 42)
            } else if x > 28 && y > 8 && y < 28 {
                Color32::from_rgb(76, 130, 247)
            } else if (x > 6 && x < 24) && (y == 13 || y == 19 || y == 24) {
                Color32::from_rgb(130, 146, 174)
            } else {
                Color32::from_rgb(16, 19, 27)
            };
            pixels.push(col);
        }
    }
    let img = ColorImage {
        size: [w, h],
        pixels,
    };
    ctx.load_texture("demo_thumb", img, egui::TextureOptions::LINEAR)
}

fn same_path_entry(a: &Path, b: &Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        let norm = |p: &Path| {
            p.to_string_lossy()
                .replace('/', "\\")
                .trim_end_matches('\\')
                .to_ascii_lowercase()
        };
        norm(a) == norm(b)
    }
    #[cfg(not(target_os = "windows"))]
    {
        a == b
    }
}

fn write_private_file(path: &Path, data: &[u8]) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        f.write_all(data)
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, data)
    }
}

fn prepend_path_env(cmd: &mut Command, dir: Option<&Path>) {
    let Some(dir) = dir else {
        return;
    };
    let mut paths = vec![dir.to_path_buf()];
    if let Some(existing) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&existing));
    }
    if let Ok(joined) = std::env::join_paths(paths) {
        cmd.env("PATH", joined);
    }
}

#[cfg(not(target_os = "windows"))]
fn find_unix_npm_binary() -> Option<PathBuf> {
    let home = user_home_dir();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(nvm_bin) = std::env::var_os("NVM_BIN") {
        candidates.push(PathBuf::from(nvm_bin).join("npm"));
    }
    if let Some(ref h) = home {
        let nvm_versions = h.join(".nvm").join("versions").join("node");
        if let Ok(entries) = std::fs::read_dir(&nvm_versions) {
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .map(|e| e.path().join("bin").join("npm"))
                .filter(|p| p.is_file())
                .collect();
            dirs.sort();
            if let Some(newest) = dirs.pop() {
                candidates.push(newest);
            }
        }
        candidates.push(
            h.join(".local")
                .join("share")
                .join("fnm")
                .join("aliases")
                .join("default")
                .join("bin")
                .join("npm"),
        );
        candidates.push(h.join(".volta").join("bin").join("npm"));
        candidates.push(h.join(".asdf").join("shims").join("npm"));
        candidates.push(
            h.join(".local")
                .join("share")
                .join("mise")
                .join("shims")
                .join("npm"),
        );
        candidates.push(h.join(".local").join("bin").join("npm"));
    }
    candidates.push(PathBuf::from("/usr/local/bin/npm"));
    candidates.push(PathBuf::from("/usr/bin/npm"));
    candidates.into_iter().find(|p| p.is_file())
}

fn hidden_npm_command(args: &[&str]) -> Command {
    #[cfg(target_os = "windows")]
    {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            candidates.push(PathBuf::from(pf).join("nodejs").join("npm.cmd"));
        }
        if let Some(nvm) = std::env::var_os("NVM_SYMLINK") {
            candidates.push(PathBuf::from(nvm).join("npm.cmd"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local)
                    .join("Programs")
                    .join("nodejs")
                    .join("npm.cmd"),
            );
        }
        let mut cmd = if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
            Command::new(found)
        } else {
            let mut fallback = Command::new("cmd");
            fallback.arg("/C").arg("npm");
            fallback
        };
        cmd.args(args);
        apply_no_window_std(&mut cmd);
        cmd
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut cmd = if let Some(found) = find_unix_npm_binary() {
            let mut c = Command::new(&found);
            prepend_path_env(&mut c, found.parent());
            c
        } else {
            Command::new("npm")
        };
        cmd.args(args);
        apply_no_window_std(&mut cmd);
        cmd
    }
}

fn build_gemini_install_command() -> Command {
    #[cfg(not(target_os = "windows"))]
    {
        let mut prefix_cmd = hidden_npm_command(&["prefix", "-g"]);
        let global_writable = prefix_cmd
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| {
                let p = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
                let probe = p.join(".gemini_dock_write_probe");
                std::fs::write(&probe, b"").ok().map(|_| {
                    let _ = std::fs::remove_file(&probe);
                    true
                })
            })
            .unwrap_or(false);
        if !global_writable {
            if let Some(home) = user_home_dir() {
                let local_prefix = home.join(".local");
                let _ = std::fs::create_dir_all(local_prefix.join("bin"));
                let prefix_str = local_prefix.to_string_lossy().into_owned();
                return hidden_npm_command(&[
                    "install",
                    "-g",
                    "--prefix",
                    &prefix_str,
                    "@google/gemini-cli",
                ]);
            }
        }
    }
    hidden_npm_command(&["install", "-g", "@google/gemini-cli"])
}

#[cfg(all(unix, not(target_os = "macos")))]
fn launch_unix_terminal_for_binary(bin_path: &Path) -> bool {
    let bin_str = bin_path.display().to_string();
    let script = "\"$1\"; printf '\\nPress Enter to close...'; read -r _";
    let mut terms: Vec<(String, Vec<&str>)> = Vec::new();
    if let Ok(t) = std::env::var("TERMINAL") {
        let trimmed = t.trim();
        if !trimmed.is_empty() {
            terms.push((trimmed.to_string(), vec!["-e"]));
        }
    }
    for (prog, flags) in [
        ("x-terminal-emulator", vec!["-e"]),
        ("ptyxis", vec!["--"]),
        ("kgx", vec!["--"]),
        ("gnome-terminal", vec!["--"]),
        ("konsole", vec!["-e"]),
        ("xfce4-terminal", vec!["-x"]),
        ("kitty", vec!["--"]),
        ("alacritty", vec!["-e"]),
        ("wezterm", vec!["start", "--"]),
        ("foot", vec!["--"]),
        ("ghostty", vec!["-e"]),
        ("xterm", vec!["-e"]),
    ] {
        terms.push((prog.to_string(), flags));
    }
    for (prog, flags) in terms {
        let mut cmd = Command::new(&prog);
        prepend_path_env(&mut cmd, bin_path.parent());
        cmd.args(&flags)
            .args(["sh", "-lc", script, "gemini-dock", &bin_str]);
        if cmd.spawn().is_ok() {
            return true;
        }
    }
    false
}

fn centered_row<R>(
    ui: &mut egui::Ui,
    min_h: f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), min_h),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_height(min_h);
            add_contents(ui)
        },
    )
    .inner
}

fn settings_split_row(
    ui: &mut egui::Ui,
    title: &str,
    desc: &str,
    p: Palette,
    right_widget: impl FnOnce(&mut egui::Ui),
) {
    let avail = ui.available_width();
    if avail < 360.0 {
        ui.label(
            RichText::new(title)
                .size(FONT_CONTROL)
                .strong()
                .color(p.text_primary),
        );
        if !desc.is_empty() {
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(RichText::new(desc).size(FONT_META).color(p.text_muted)).wrap(),
            );
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| right_widget(ui));
        return;
    }

    ui.allocate_ui_with_layout(
        Vec2::new(avail, 40.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = SPACE_CARD_GAP;
            right_widget(ui);
            let left_w = ui.available_width().max(100.0);
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 40.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_max_width(left_w);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .size(FONT_CONTROL)
                                .strong()
                                .color(p.text_primary),
                        )
                        .wrap(),
                    );
                    if !desc.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(desc).size(FONT_META).color(p.text_muted),
                            )
                            .wrap(),
                        );
                    }
                },
            );
        },
    );
}

fn settings_toggle_row(
    ui: &mut egui::Ui,
    title: &str,
    desc: Option<&str>,
    value: &mut bool,
    p: Palette,
) {
    let avail = ui.available_width();
    let row_h = if desc.is_some() { 40.0 } else { CONTROL_HEIGHT };
    ui.allocate_ui_with_layout(
        Vec2::new(avail, row_h),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = SPACE_CARD_GAP;
            theme::toggle_switch(ui, value, &p);
            let left_w = ui.available_width().max(100.0);
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, row_h),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.set_max_width(left_w);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if desc.is_none() {
                        ui.add_space(6.0);
                    }
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .size(FONT_CONTROL)
                                .strong()
                                .color(p.text_primary),
                        )
                        .wrap(),
                    );
                    if let Some(sub) = desc {
                        ui.add(
                            egui::Label::new(
                                RichText::new(sub).size(FONT_META).color(p.text_secondary),
                            )
                            .wrap(),
                        );
                    }
                },
            );
        },
    );
}

fn settings_row_divider(ui: &mut egui::Ui, p: Palette) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().line_segment(
        [
            Pos2::new(rect.left(), rect.center().y),
            Pos2::new(rect.right(), rect.center().y),
        ],
        Stroke::new(1.0_f32, p.border_subtle),
    );
}

fn settings_backend_frame(p: &Palette, active: bool) -> Frame {
    let frame = theme::settings_group_frame(p);
    if active {
        frame.stroke(Stroke::new(1.0_f32, p.accent))
    } else {
        frame
    }
}

fn settings_nav_item(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    active: bool,
    dot: Option<Color32>,
    p: Palette,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, CONTROL_HEIGHT), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if active {
        p.accent_tint
    } else if resp.is_pointer_button_down_on() {
        p.bg_surface_active
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        p.accent
    } else if resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.center().y - 7.5),
        Vec2::splat(15.0),
    );
    icons::paint_icon(ui.painter(), icon_rect, icon, fg);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(FONT_CONTROL), fg);
    let right_pad = if dot.is_some() { 22.0 } else { 8.0 };
    let text_x = icon_rect.right() + 9.0;
    let text_clip = Rect::from_min_max(
        Pos2::new(text_x, rect.top()),
        Pos2::new((rect.right() - right_pad).max(text_x), rect.bottom()),
    );
    ui.painter().with_clip_rect(text_clip).galley(
        Pos2::new(text_x, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    if let Some(dot_col) = dot {
        ui.painter()
            .circle_filled(Pos2::new(rect.right() - 10.0, rect.center().y), 3.0, dot_col);
    }
    resp
}

fn sidebar_connection_status_item(
    ui: &mut egui::Ui,
    label: &str,
    dot_col: Color32,
    active: bool,
    collapsed: bool,
    tooltip: &str,
    p: Palette,
) -> egui::Response {
    if collapsed {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let bg = if active {
            p.accent_tint
        } else if resp.hovered() {
            p.bg_surface_elevated
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter()
                .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
        }
        ui.painter().circle_filled(rect.center(), 3.5, dot_col);
        return resp.on_hover_text(format!("{label} · {tooltip}"));
    }

    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if active {
        p.accent_tint
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 14.0, rect.center().y), 3.0, dot_col);
    let fg = if active {
        p.accent
    } else if resp.hovered() {
        p.text_primary
    } else {
        p.text_muted
    };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(FONT_META), fg);
    ui.painter().galley(
        Pos2::new(rect.left() + 26.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp.on_hover_text(tooltip)
}

fn draw_install_status_inline(ui: &mut egui::Ui, state: &InstallState, s: &Strings, p: Palette) {
    let (msg, col) = match state {
        InstallState::Idle => return,
        InstallState::Installing => (s.login_installing.to_string(), p.accent_soft),
        InstallState::Installed => (s.login_installed_ok.to_string(), p.green),
        InstallState::NodeRequired => (s.login_node_required.to_string(), p.amber),
        InstallState::Failed(err) => (format!("{} · {err}", s.login_failed), p.red),
    };
    ui.add_space(6.0);
    ui.add(egui::Label::new(RichText::new(msg).size(FONT_META).color(col)).wrap());
}

fn paint_inline_icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    icons::paint_icon(ui.painter(), rect, icon, color);
}

fn paint_status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.0, color);
}

/// Recessed tonal text input matching exact `CONTROL_HEIGHT` (32px) with crisp resting hairline.
fn tonal_text_edit(
    ui: &mut egui::Ui,
    id_salt: &str,
    text: &mut String,
    hint: &str,
    width: f32,
    password: bool,
    p: Palette,
) -> egui::Response {
    let id = ui.make_persistent_id(id_salt);
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let stroke = if focused {
        Stroke::new(1.0_f32, p.border_focus)
    } else {
        Stroke::new(1.0_f32, p.border_default)
    };
    let fill = if p.is_dark() {
        p.bg_canvas
    } else {
        Color32::from_rgb(0xF4, 0xF6, 0xFA)
    };
    let outer_w = if width.is_finite() {
        width.max(80.0)
    } else {
        ui.available_width().max(80.0)
    };
    Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(Rounding::same(RADIUS_BTN))
        .inner_margin(Margin::symmetric(10.0, 0.0))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new((outer_w - 20.0).max(60.0), CONTROL_HEIGHT - 2.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(
                        egui::TextEdit::singleline(text)
                            .id(id)
                            .hint_text(RichText::new(hint).color(p.text_muted))
                            .font(FontId::proportional(FONT_CONTROL))
                            .frame(false)
                            .password(password)
                            .desired_width(f32::INFINITY),
                    )
                },
            )
            .inner
        })
        .inner
}

struct NavMeta<'a> {
    badge: Option<&'a str>,
    dot: Option<Color32>,
}

fn sidebar_nav_item(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    active: bool,
    collapsed: bool,
    p: Palette,
) -> egui::Response {
    sidebar_nav_item_meta(
        ui,
        icon,
        label,
        active,
        collapsed,
        NavMeta {
            badge: None,
            dot: None,
        },
        p,
    )
}

fn sidebar_nav_item_meta(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    active: bool,
    collapsed: bool,
    meta: NavMeta<'_>,
    p: Palette,
) -> egui::Response {
    if collapsed {
        let resp = icons::ghost_icon_button(ui, icon, 36.0, active, false, label);
        if let Some(dot) = meta.dot {
            let pos = Pos2::new(resp.rect.right() - 6.0, resp.rect.top() + 6.0);
            ui.painter().circle_filled(pos, 3.0, dot);
        }
        return resp;
    }

    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, CONTROL_HEIGHT), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let bg = if active {
        p.accent_tint
    } else if resp.is_pointer_button_down_on() {
        p.bg_surface_active
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        p.accent
    } else if resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };

    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.center().y - 8.0),
        Vec2::splat(16.0),
    );
    icons::paint_icon(ui.painter(), icon_rect, icon, fg);

    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(FONT_CONTROL), fg);
    let right_pad = if meta.badge.is_some() {
        36.0
    } else if meta.dot.is_some() {
        22.0
    } else {
        8.0
    };
    let text_x = icon_rect.right() + 10.0;
    let text_clip = Rect::from_min_max(
        Pos2::new(text_x, rect.top()),
        Pos2::new((rect.right() - right_pad).max(text_x), rect.bottom()),
    );
    ui.painter().with_clip_rect(text_clip).galley(
        Pos2::new(text_x, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );

    if let Some(dot) = meta.dot {
        ui.painter()
            .circle_filled(Pos2::new(rect.right() - 12.0, rect.center().y), 3.0, dot);
    } else if let Some(badge) = meta.badge {
        let bg_gal = ui.painter().layout_no_wrap(
            badge.to_string(),
            FontId::proportional(FONT_META),
            p.text_muted,
        );
        let bw = (bg_gal.size().x + 10.0).max(20.0);
        let bh = 18.0;
        let br = Rect::from_min_size(
            Pos2::new(rect.right() - bw - 6.0, rect.center().y - bh * 0.5),
            Vec2::new(bw, bh),
        );
        ui.painter()
            .rect_filled(br, Rounding::same(RADIUS_BTN), p.bg_surface);
        ui.painter().galley(
            Pos2::new(
                br.center().x - bg_gal.size().x * 0.5,
                br.center().y - bg_gal.size().y * 0.5,
            ),
            bg_gal,
            p.text_muted,
        );
    }
    resp
}

fn render_user_message_content(ui: &mut egui::Ui, content: &str, p: Palette) {
    if let Some(rest) = content.strip_prefix('@') {
        if let Some((token, tail)) = rest.split_once(' ') {
            if !token.is_empty() && token.len() <= 96 {
                Frame::none()
                    .fill(p.bg_surface)
                    .rounding(Rounding::same(RADIUS_BTN))
                    .inner_margin(Margin::symmetric(7.0, 2.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("@{token}"))
                                .monospace()
                                .size(FONT_META)
                                .color(p.accent_soft),
                        );
                    });
                ui.add_space(5.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(tail.trim_start())
                            .size(FONT_CHAT)
                            .color(p.text_primary),
                    )
                    .selectable(true)
                    .wrap(),
                );
                return;
            }
        }
    }
    ui.add(
        egui::Label::new(RichText::new(content).size(FONT_CHAT).color(p.text_primary))
            .selectable(true)
            .wrap(),
    );
}

fn model_picker_pill(
    ui: &mut egui::Ui,
    current_label: &str,
    current_id: &str,
    p: Palette,
) -> Option<&'static str> {
    let popup_id = ui.make_persistent_id("composer_model_popup");
    let galley = ui.painter().layout_no_wrap(
        current_label.to_string(),
        FontId::proportional(FONT_CONTROL),
        p.text_primary,
    );
    let w = 10.0 + galley.size().x + 6.0 + 12.0 + 8.0;
    let h = 30.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let is_open = ui.memory(|m| m.is_popup_open(popup_id));
    let bg = if is_open || resp.is_pointer_button_down_on() {
        p.bg_surface_active
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }
    let fg = if is_open || resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };
    let g = ui.painter().layout_no_wrap(
        current_label.to_string(),
        FontId::proportional(FONT_CONTROL),
        fg,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 10.0, rect.center().y - g.size().y * 0.5),
        g,
        fg,
    );
    let chev_rect = Rect::from_min_size(
        Pos2::new(rect.right() - 20.0, rect.center().y - 6.0),
        Vec2::splat(12.0),
    );
    icons::paint_icon(ui.painter(), chev_rect, Icon::ChevronDown, fg);

    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }

    let mut picked: Option<&'static str> = None;
    egui::popup_above_or_below_widget(
        ui,
        popup_id,
        &resp,
        egui::AboveOrBelow::Above,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(180.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (lbl, id, _) in MODEL_PRESETS {
                let selected = current_id == id;
                let (item_r, item_resp) =
                    ui.allocate_exact_size(Vec2::new(180.0, 28.0), Sense::click());
                if item_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let ibg = if selected {
                    p.accent_tint
                } else if item_resp.hovered() {
                    p.bg_surface_elevated
                } else {
                    Color32::TRANSPARENT
                };
                if ibg != Color32::TRANSPARENT {
                    ui.painter()
                        .rect_filled(item_r, Rounding::same(RADIUS_BTN), ibg);
                }
                let ifg = if selected { p.accent } else { p.text_primary };
                let ig = ui.painter().layout_no_wrap(
                    lbl.to_string(),
                    FontId::proportional(FONT_CONTROL),
                    ifg,
                );
                ui.painter().galley(
                    Pos2::new(item_r.left() + 10.0, item_r.center().y - ig.size().y * 0.5),
                    ig,
                    ifg,
                );
                if item_resp.clicked() {
                    picked = Some(id);
                }
            }
        },
    );
    picked
}

fn backend_status_chip(
    ui: &mut egui::Ui,
    label: &str,
    dot_color: Color32,
    p: Palette,
) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::proportional(FONT_META),
        p.text_secondary,
    );
    let w = 10.0 + 6.0 + 6.0 + galley.size().x + 10.0;
    let h = 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if resp.hovered() {
        p.bg_surface_elevated
    } else {
        p.bg_surface
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    ui.painter().circle_filled(
        Pos2::new(rect.left() + 12.0, rect.center().y),
        3.0,
        dot_color,
    );
    let fg = if resp.hovered() {
        p.text_primary
    } else {
        p.text_secondary
    };
    let g = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(FONT_META), fg);
    ui.painter().galley(
        Pos2::new(rect.left() + 22.0, rect.center().y - g.size().y * 0.5),
        g,
        fg,
    );
    resp
}

fn workflow_chip(ui: &mut egui::Ui, cmd: &str, desc: &str, p: Palette) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        cmd.to_string(),
        FontId::monospace(FONT_META),
        p.text_primary,
    );
    let w = galley.size().x + 20.0;
    let h = 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if resp.hovered() {
        p.bg_surface_elevated
    } else {
        p.bg_surface
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    let fg = if resp.hovered() {
        p.accent
    } else {
        p.text_primary
    };
    let g = ui
        .painter()
        .layout_no_wrap(cmd.to_string(), FontId::monospace(FONT_META), fg);
    ui.painter().galley(
        Pos2::new(
            rect.center().x - g.size().x * 0.5,
            rect.center().y - g.size().y * 0.5,
        ),
        g,
        fg,
    );
    resp.on_hover_text(desc)
}

fn subtask_chip(
    ui: &mut egui::Ui,
    label: &str,
    dot_col: Color32,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let fg = if selected { p.accent } else { p.text_secondary };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(FONT_META), fg);
    let w = 8.0 + 6.0 + 6.0 + galley.size().x + 10.0;
    let h = 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if selected {
        p.accent_tint
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 11.0, rect.center().y), 3.0, dot_col);
    ui.painter().galley(
        Pos2::new(rect.left() + 20.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp
}

fn auto_edit_toggle_btn(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    p: Palette,
) -> egui::Response {
    let fg = if active { p.accent } else { p.text_secondary };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(FONT_META), fg);
    let w = 10.0 + 6.0 + 6.0 + galley.size().x + 10.0;
    let h = 30.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if active {
        p.accent_tint
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }
    let dot_col = if active { p.accent } else { p.text_muted };
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 12.0, rect.center().y), 3.0, dot_col);
    ui.painter().galley(
        Pos2::new(rect.left() + 22.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp
}

fn quick_card(
    ui: &mut egui::Ui,
    size: Vec2,
    icon: Icon,
    title: &str,
    desc: &str,
    p: Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().rect_filled(
        rect,
        Rounding::same(RADIUS_CARD),
        if hovered {
            p.bg_surface_elevated
        } else {
            p.bg_surface
        },
    );
    let inner = rect.shrink2(Vec2::new(14.0, 12.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::LEFT)),
    );
    centered_row(&mut child, 20.0, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        paint_inline_icon(ui, icon, 15.0, p.accent);
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .size(FONT_CONTROL)
                    .strong()
                    .color(p.text_primary),
            )
            .wrap(),
        );
    });
    child.add_space(5.0);
    child.add(egui::Label::new(RichText::new(desc).size(FONT_META).color(p.text_secondary)).wrap());
    resp
}

fn footer_action_btn(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    highlighted: bool,
    p: Palette,
) -> egui::Response {
    let fg_rest = if highlighted { p.green } else { p.text_muted };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), FontId::proportional(FONT_META), fg_rest);
    let w = 6.0 + 12.0 + 5.0 + galley.size().x + 8.0;
    let h = 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if highlighted {
        p.green_tint
    } else if resp.hovered() {
        p.bg_surface_elevated
    } else {
        Color32::TRANSPARENT
    };
    let fg = if highlighted {
        p.green
    } else if resp.hovered() {
        p.text_primary
    } else {
        p.text_muted
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    }
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 6.0, rect.center().y - 6.0),
        Vec2::splat(12.0),
    );
    icons::paint_icon(ui.painter(), icon_rect, icon, fg);
    let g = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(FONT_META), fg);
    ui.painter().galley(
        Pos2::new(icon_rect.right() + 5.0, rect.center().y - g.size().y * 0.5),
        g,
        fg,
    );
    resp
}

fn send_btn(ui: &mut egui::Ui, enabled: bool, tooltip: &str, p: Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if !enabled {
        p.bg_surface_elevated
    } else if resp.hovered() {
        p.accent_hover
    } else {
        p.accent
    };
    let fg = if enabled { p.on_accent } else { p.text_muted };
    ui.painter()
        .rect_filled(rect, Rounding::same(RADIUS_BTN), bg);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(14.0));
    icons::paint_icon(ui.painter(), icon_rect, Icon::Send, fg);
    resp.on_hover_text(tooltip)
}

fn tab_btn(ui: &mut egui::Ui, label: &str, active: bool, p: Palette) -> egui::Response {
    if !active {
        return theme::ghost_button(ui, label, &p);
    }
    let resp = ui.add(
        egui::Button::new(RichText::new(label).size(FONT_CONTROL).color(p.accent))
            .fill(p.accent_tint)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(RADIUS_BTN))
            .min_size(Vec2::new(0.0, CONTROL_HEIGHT)),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn origin_tag(ui: &mut egui::Ui, origin: &str, p: Palette) {
    Frame::none()
        .fill(p.bg_surface)
        .rounding(Rounding::same(RADIUS_BTN))
        .inner_margin(Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(origin).size(10.5).color(p.text_muted));
        });
}

fn active_tag(ui: &mut egui::Ui, label: &str, p: Palette) {
    Frame::none()
        .fill(p.accent_tint)
        .rounding(Rounding::same(RADIUS_BTN))
        .inner_margin(Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(label)
                    .size(FONT_META)
                    .strong()
                    .color(p.accent),
            );
        });
}

fn draw_conn_test_state_block(
    ui: &mut egui::Ui,
    state: &ConnTestState,
    s: &Strings,
    p: Palette,
) {
    let (msg, col) = match state {
        ConnTestState::Idle => return,
        ConnTestState::Testing => (s.login_testing.to_string(), p.accent_soft),
        ConnTestState::Ok(detail) => (format!("{} · {detail}", s.login_ok), p.green),
        ConnTestState::Failed(detail) => (format!("{} · {detail}", s.login_failed), p.red),
    };
    ui.add_space(6.0);
    ui.add(egui::Label::new(RichText::new(msg).size(FONT_META).color(col)).wrap());
}

fn draw_popup_row(
    ui: &mut egui::Ui,
    item: &PopupItem,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let bg = if selected {
        p.accent_tint
    } else {
        Color32::TRANSPARENT
    };
    let resp = Frame::none()
        .fill(bg)
        .rounding(Rounding::same(RADIUS_BTN))
        .inner_margin(Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            centered_row(ui, 22.0, |ui| match item {
                PopupItem::File(path) => {
                    paint_inline_icon(ui, Icon::Folder, 14.0, p.text_muted);
                    ui.label(
                        RichText::new(path)
                            .monospace()
                            .size(FONT_META)
                            .color(p.text_primary),
                    );
                }
                PopupItem::Skill {
                    name,
                    desc,
                    origin,
                    slash_trigger,
                } => {
                    let prefix = if *slash_trigger { "/" } else { "@" };
                    ui.label(
                        RichText::new(format!("{prefix}{name}"))
                            .monospace()
                            .strong()
                            .size(FONT_META)
                            .color(p.accent_soft),
                    );
                    origin_tag(ui, origin, p);
                    if !desc.is_empty() {
                        ui.label(RichText::new(desc).size(FONT_META).color(p.text_secondary));
                    }
                }
                PopupItem::Special(tag, desc) | PopupItem::Slash(tag, desc) => {
                    ui.label(
                        RichText::new(*tag)
                            .monospace()
                            .strong()
                            .size(FONT_META)
                            .color(p.accent_soft),
                    );
                    ui.label(RichText::new(*desc).size(FONT_META).color(p.text_secondary));
                }
            });
        })
        .response
        .interact(Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn search_result_row(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let resp = Frame::none()
        .fill(if selected {
            p.accent_tint
        } else {
            p.bg_surface_elevated
        })
        .rounding(Rounding::same(RADIUS_BTN))
        .inner_margin(Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(FONT_CONTROL)
                    .strong()
                    .color(p.text_primary),
            );
            if !subtitle.is_empty() {
                ui.label(
                    RichText::new(subtitle)
                        .size(FONT_META)
                        .color(p.text_secondary),
                );
            }
        })
        .response
        .interact(Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn theme_mode_card(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    mode: ThemeMode,
    label: &str,
    active: bool,
    p: Palette,
) -> egui::Response {
    let preview = theme::palette(mode);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let stroke = if active {
        Stroke::new(1.5_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border_default)
    };
    ui.painter()
        .rect(rect, Rounding::same(RADIUS_CARD), preview.bg_canvas, stroke);

    let mini_h = (height - 34.0).max(16.0);
    let mini_surface = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.top() + 8.0),
        Vec2::new(rect.width() - 20.0, mini_h),
    );
    ui.painter()
        .rect_filled(mini_surface, Rounding::same(RADIUS_BTN), preview.bg_surface);
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(mini_surface.left() + 8.0, mini_surface.top() + 6.0),
            Vec2::new(mini_surface.width() * 0.45, 3.5),
        ),
        Rounding::same(2.0),
        preview.text_primary,
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(mini_surface.left() + 8.0, mini_surface.top() + 13.0),
            Vec2::new(mini_surface.width() * 0.28, 3.5),
        ),
        Rounding::same(2.0),
        preview.accent,
    );

    let icon = if mode.is_dark() {
        Icon::Moon
    } else {
        Icon::Sun
    };
    let icon_r = Rect::from_min_size(
        Pos2::new(rect.left() + 12.0, rect.bottom() - 20.0),
        Vec2::splat(13.0),
    );
    icons::paint_icon(ui.painter(), icon_r, icon, preview.text_primary);
    ui.painter().text(
        Pos2::new(icon_r.right() + 6.0, icon_r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(FONT_META),
        preview.text_primary,
    );
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_serialize_and_parse_roundtrip() {
        let orig = AppSettings {
            lang: Some(Lang::Ko),
            theme_mode: ThemeMode::Light,
            backend_kind: Some(BackendKind::AntigravityCli),
            model_id: "agy-default".into(),
            hotkey_spec: "Ctrl+Shift+G".into(),
            fallback_enabled: false,
            enter_to_send: false,
            auto_edit: true,
            secret_guard_enabled: false,
            fullscreen_auto_yield: false,
            allow_explicit_external_files: false,
            allowed_roots: vec![PathBuf::from("C:/extra"), PathBuf::from("D:/docs")],
            gemini_api_key: Some("test-gemini-key".into()),
            local_base_url: "http://127.0.0.1:11434".into(),
            local_model: "qwen2.5-coder".into(),
            local_api_key: Some("test-local-token".into()),
            workspace_root: None,
        };
        let raw = orig.serialize();
        let parsed = AppSettings::parse(&raw);
        assert_eq!(parsed.lang, Some(Lang::Ko));
        assert_eq!(parsed.theme_mode, ThemeMode::Light);
        assert_eq!(parsed.backend_kind, Some(BackendKind::AntigravityCli));
        assert_eq!(parsed.model_id, "agy-default");
        assert_eq!(parsed.hotkey_spec, "Ctrl+Shift+G");
        assert!(!parsed.fallback_enabled);
        assert!(!parsed.enter_to_send);
        assert!(parsed.auto_edit);
        assert!(!parsed.secret_guard_enabled);
        assert!(!parsed.fullscreen_auto_yield);
        assert!(!parsed.allow_explicit_external_files);
        assert_eq!(
            parsed.allowed_roots,
            vec![PathBuf::from("C:/extra"), PathBuf::from("D:/docs")]
        );
        assert_eq!(parsed.gemini_api_key.as_deref(), Some("test-gemini-key"));
        assert_eq!(parsed.local_base_url, "http://127.0.0.1:11434");
        assert_eq!(parsed.local_model, "qwen2.5-coder");
        assert_eq!(parsed.local_api_key.as_deref(), Some("test-local-token"));
    }

    #[test]
    fn backend_model_sync_is_consistent() {
        assert_eq!(backend_for_model("gemini-2.5-pro"), BackendKind::GeminiCli);
        assert_eq!(
            backend_for_model("gemini-2.5-flash"),
            BackendKind::GeminiCli
        );
        assert_eq!(
            backend_for_model("agy-default"),
            BackendKind::AntigravityCli
        );
        assert_eq!(backend_for_model("local"), BackendKind::LocalOpenAi);
    }

    #[test]
    fn handoff_block_formats_clean_markdown() {
        let diff = DiffPreview {
            path: "src/lib.rs".into(),
            reason: "Fix edge case".into(),
            unified_diff: "+let ok = true;".into(),
        };
        let md = format_handoff_block("my-repo", "Fix bug", "Patched the parser.", Some(&diff));
        assert!(md.contains("## Context from gemini-dock"));
        assert!(md.contains("`my-repo`"));
        assert!(md.contains("Patched the parser."));
        assert!(md.contains("```diff"));
    }
}
