use crate::fonts;
use crate::i18n::{tr, Lang};
use crate::icons::{self, Icon};
use crate::markdown::{self, MarkdownLabels};
use crate::theme::{
    self, Palette, ThemeMode, FONT_CHAT, FONT_CODE, FONT_CONTROL, FONT_META, FONT_SECTION,
    FONT_WELCOME, RADIUS_BTN, RADIUS_CARD, RADIUS_COMPOSER, RADIUS_PILL,
};
use dock_backend::{
    AntigravityCliBackend, BackendKind, ChatMessage, ChatRequest, GeminiCliBackend, MessageRole,
    OpenAiCompatConfig, QuotaFallbackChain, StreamEvent, GEMINI_CLI_INSTALL_CMD,
};
use dock_core::storage::list_workspace_entries;
use dock_core::{
    search_workspace_files_cancellable, DiffPreview, FileHit, HistoryHit, McpRegistry,
    PendingApproval, SecretMatch, SecurityGuard, SessionRecord, SessionStore, SkillLoader,
    SwarmManager, ToolOutput, ToolRegistry, WorkerStatus, WorkspaceFileEntry,
};
use dock_platform::{
    apply_no_window_std, is_other_app_fullscreen, right_dock_rect, spawn_hotkey_listener,
    GlobalHotkeyHandle, HotkeyListener,
};
use egui::{
    Align, Align2, Color32, ColorImage, CursorIcon, Event, FontId, Frame, Id, ImeEvent, Key,
    LayerId, Layout, Margin, Modifiers, Order, Pos2, Rect, ResizeDirection, RichText, Rounding,
    ScrollArea, Sense, Stroke, TextureHandle, Vec2, ViewportCommand, WindowLevel,
};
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
const COMPACT_BREAKPOINT: f32 = 560.0;
const CHAT_MAX_WIDTH: f32 = 760.0;
const WIDE_DEFAULT_WIDTH: f32 = 980.0;
const WIDE_DEFAULT_HEIGHT: f32 = 680.0;
const SIDEBAR_DOCK_WIDTH: f32 = 390.0;
const TOAST_DURATION_SECS: f32 = 2.8;
const COPY_BADGE_SECS: f64 = 1.6;
const MAX_THUMBNAIL_PX: u32 = 96;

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
#[derive(Debug, Clone)]
pub struct AppSettings {
    pub lang: Option<Lang>,
    pub theme_mode: ThemeMode,
    pub backend_kind: Option<BackendKind>,
    pub model_id: String,
    pub hotkey_spec: String,
    pub fallback_enabled: bool,
    pub enter_to_send: bool,
    pub local_base_url: String,
    pub local_model: String,
    pub local_api_key: Option<String>,
    pub workspace_root: Option<PathBuf>,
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
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));

        base.map(|b| b.join("gemini-dock").join("settings.conf"))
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
        }
        let _ = std::fs::write(path, self.serialize());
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
        for line in raw.lines() {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OverlayKind {
    None,
    Search,
    Swarm,
    SkillsMcp,
    History,
    Settings(SettingsTab),
    Login,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Account,
    Shortcuts,
    About,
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
    lang: Lang,
    theme_mode: ThemeMode,
    backend_kind: BackendKind,
    model_id: String,
    local_config: OpenAiCompatConfig,
    local_api_key_input: String,
    fallback_chain: QuotaFallbackChain,
    enter_to_send: bool,
    swarm_mode: bool,

    gemini_cli_ok: bool,
    agy_cli_ok: bool,
    gemini_test: ConnTestState,
    agy_test: ConnTestState,
    local_test: ConnTestState,

    swarm: SwarmManager,
    tools: Option<Arc<ToolRegistry>>,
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
            .unwrap_or_else(Lang::detect_os);
        let theme_mode = opts.screenshot_theme.unwrap_or(saved.theme_mode);

        let gemini_cli_ok = GeminiCliBackend::default().resolve_binary().is_ok();
        let agy_cli_ok = AntigravityCliBackend::default().resolve_binary().is_ok();

        let (backend_kind, model_id) =
            resolve_initial_backend_and_model(&saved, gemini_cli_ok, agy_cli_ok);

        let tools = ToolRegistry::new(&workspace_root).ok().map(Arc::new);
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

        let (event_tx, event_rx) = SwarmManager::event_channel();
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
        let local_config = OpenAiCompatConfig {
            base_url: saved.local_base_url,
            model: saved.local_model,
            api_key: saved.local_api_key,
        };
        let fallback_chain = QuotaFallbackChain {
            enabled: saved.fallback_enabled,
            ..Default::default()
        };

        let mut app = Self {
            rt,
            egui_ctx: cc.egui_ctx.clone(),
            workspace_root,
            workspace_input,
            lang,
            theme_mode,
            backend_kind,
            model_id,
            local_config,
            local_api_key_input,
            fallback_chain,
            enter_to_send: saved.enter_to_send,
            swarm_mode: false,
            gemini_cli_ok,
            agy_cli_ok,
            gemini_test: ConnTestState::Idle,
            agy_test: ConnTestState::Idle,
            local_test: ConnTestState::Idle,
            swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
            tools,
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

    fn apply_screenshot_demo_state(&mut self, ctx: &egui::Context, state: &str) {
        self.gemini_cli_ok = true;
        self.agy_cli_ok = true;
        self.backend_kind = BackendKind::GeminiCli;
        self.model_id = "gemini-2.5-pro".to_string();
        self.workspace_input = "~/projects/gemini-dock".to_string();
        let s = tr(self.lang);

        match state {
            "welcome" => {
                self.overlay = OverlayKind::None;
                self.show_inspector = false;
            }
            "chat" | "sidebar" => {
                self.overlay = OverlayKind::None;
                self.show_inspector = false;
                if state == "sidebar" {
                    self.docked_right = true;
                }
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(s.demo_chat_user));
                w.messages
                    .push(ChatMessage::assistant(s.demo_chat_assistant));
            }
            "skills" => {
                self.overlay = OverlayKind::None;
                self.input = "/".to_string();
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(s.demo_chat_user));
                w.messages
                    .push(ChatMessage::assistant(s.demo_chat_assistant));
                // Seed representative unified skills if none are installed on the demo machine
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
                // Attach a tiny crisp synthetic screenshot preview chip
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
                self.overlay = OverlayKind::Settings(SettingsTab::General);
            }
            "login" => {
                self.gemini_test = ConnTestState::Ok("gemini 0.1.x".into());
                self.overlay = OverlayKind::Login;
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
        self.persist_settings();
    }

    /// Single source of truth: updates `model_id` and derives the matching `backend_kind`.
    fn set_model(&mut self, model_id: &str) {
        self.model_id = model_id.to_string();
        self.backend_kind = backend_for_model(model_id);
        self.persist_settings();
    }

    fn set_lang(&mut self, ctx: &egui::Context, new_lang: Lang) {
        if self.lang != new_lang {
            self.lang = new_lang;
            fonts::configure_fonts(ctx, new_lang.code());
            self.persist_settings();
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        if self.theme_mode != mode {
            self.theme_mode = mode;
            theme::apply_theme(ctx, mode);
            self.persist_settings();
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
        self.egui_ctx.request_repaint();
    }

    fn reload_workspace(&mut self, new_root: PathBuf) {
        self.workspace_root = new_root;
        self.workspace_input = self.workspace_root.display().to_string();
        self.tools = ToolRegistry::new(&self.workspace_root).ok().map(Arc::new);
        self.skills.scan_default_roots(&self.workspace_root, None);
        self.mcp.scan_default_configs(&self.workspace_root);
        self.workspace_entries = list_workspace_entries(&self.workspace_root, 250);
        self.saved_sessions = self
            .store
            .as_ref()
            .and_then(|s| s.list_sessions(&self.workspace_root, 20).ok())
            .unwrap_or_default();
        self.persist_settings();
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
            let mut cmd = Command::new("git");
            cmd.args(["diff"]).current_dir(&root);
            apply_no_window_std(&mut cmd);
            let diff = cmd
                .output()
                .map(|out| {
                    String::from_utf8_lossy(&out.stdout)
                        .chars()
                        .take(12_000)
                        .collect::<String>()
                })
                .unwrap_or_default();
            let _ = tx.send(BgResult::GitDiffDone { diff });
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
            let mut bundle = String::new();
            if let Some(txt) = clip_text {
                bundle.push_str("### Clipboard Error Log\n");
                bundle.push_str(&txt.chars().take(2500).collect::<String>());
                bundle.push_str("\n\n");
            }
            let mut git_cmd = Command::new("git");
            git_cmd.args(["diff", "--stat"]).current_dir(&root);
            apply_no_window_std(&mut git_cmd);
            if let Ok(out) = git_cmd.output() {
                let diff_txt = String::from_utf8_lossy(&out.stdout);
                if !diff_txt.trim().is_empty() {
                    bundle.push_str("### git diff --stat\n");
                    bundle.push_str(&diff_txt);
                }
            }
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

        self.rt.spawn_blocking(move || {
            let (ok, detail) = match kind {
                BackendKind::GeminiCli => match GeminiCliBackend::default().resolve_binary() {
                    Ok(bin) => probe_cli_version(&bin),
                    Err(_) => (false, "gemini not found on PATH".to_string()),
                },
                BackendKind::AntigravityCli => {
                    match AntigravityCliBackend::default().resolve_binary() {
                        Ok(bin) => probe_cli_version(&bin),
                        Err(_) => (false, "agy not found on PATH".to_string()),
                    }
                }
                BackendKind::LocalOpenAi => probe_local_openai(&local_url),
            };
            let _ = tx.send(BgResult::BackendTestDone { kind, ok, detail });
            ctx.request_repaint();
        });
    }

    /// 100% TOS-safe: launches Google's official `gemini` CLI in the user's own terminal
    /// so authentication runs inside the official CLI with zero credential handling here.
    fn launch_official_gemini_signin(&mut self) {
        let s = tr(self.lang);
        let launched = {
            #[cfg(target_os = "windows")]
            {
                Command::new("cmd")
                    .args(["/C", "start", "Gemini CLI Sign In", "cmd", "/K", "gemini"])
                    .spawn()
                    .is_ok()
            }
            #[cfg(target_os = "macos")]
            {
                Command::new("osascript")
                    .args([
                        "-e",
                        "tell application \"Terminal\" to do script \"gemini\"",
                    ])
                    .spawn()
                    .is_ok()
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                Command::new("x-terminal-emulator")
                    .args(["-e", "gemini"])
                    .spawn()
                    .or_else(|_| {
                        Command::new("gnome-terminal")
                            .args(["--", "gemini"])
                            .spawn()
                    })
                    .or_else(|_| Command::new("xterm").args(["-e", "gemini"]).spawn())
                    .is_ok()
            }
        };

        if launched {
            self.set_toast(s.login_opened_terminal);
        } else {
            self.egui_ctx.copy_text("gemini".to_string());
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
        if !self.always_on_top {
            return;
        }
        // Lightweight 1.5s wakeup timer so idle pinned windows still yield to fullscreen apps.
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
        // Prioritize plain text paste so rich-text clipboard entries never attach phantom images.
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

        // Downscale thumbnail for lean GPU memory while encoding full PNG off the UI thread.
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
        let mut parts = trimmed.split_whitespace();
        let Some(head) = parts.next() else {
            return false;
        };
        match head {
            "/find" => {
                self.overlay = OverlayKind::Search;
                self.search_needs_focus = true;
                true
            }
            "/clear" => {
                let w = self.swarm.active_worker_mut();
                w.messages.clear();
                w.compaction_banner = None;
                w.pending_approval = None;
                w.session_db_id = None;
                w.status = WorkerStatus::Idle;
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
                if let Some(arg) = parts.next() {
                    if let Some(l) = Lang::from_code(arg) {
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

        // Pre-send Secret Guard scans BOTH prompt text AND every attached chip's inline_text.
        let hits = self.scan_all_outgoing_secrets(&trimmed);
        if !hits.is_empty() {
            self.pending_secret_hits = hits;
            self.pending_secret_prompt = Some(trimmed);
            return;
        }

        self.input.clear();
        self.dispatch_prompt(trimmed, false);
    }

    fn dispatch_prompt(&mut self, prompt: String, is_steer_auto: bool) {
        if !is_steer_auto && self.swarm.active_worker().status == WorkerStatus::Running {
            if self.swarm_mode && self.swarm.can_add_worker() {
                self.swarm.add_worker();
            } else {
                self.swarm.active_worker_mut().enqueue_steer(prompt);
                self.set_toast(tr(self.lang).steer_queued);
                return;
            }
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

        // Inject @skill or /skill references if present
        let mut expanded = prompt.clone();
        for sk in self.skills.skills() {
            let at_tok = format!("@{}", sk.name);
            let slash_tok = format!("/{}", sk.name);
            if expanded.contains(&at_tok) || expanded.contains(&slash_tok) {
                if let Some(injected) = self.skills.inject_skill(&sk.name, &expanded) {
                    expanded = injected;
                    break;
                }
            }
        }
        final_prompt.push_str(&expanded);

        let worker_id = self.swarm.active_index;
        let w = self.swarm.active_worker_mut();
        w.reset_cancel();
        w.status = WorkerStatus::Running;
        w.started_at = Some(Instant::now());
        w.active_activity = Some(self.backend_kind.short_label().to_string());
        w.messages.push(ChatMessage::user(final_prompt.clone()));

        if let Some(ref store) = self.store {
            let sid = w.session_db_id.unwrap_or_else(|| {
                let id = store
                    .create_session(&self.workspace_root, &prompt)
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

        let req = ChatRequest {
            messages: w.messages.clone(),
            model: Some(self.model_id.clone()),
            working_dir: Some(self.workspace_root.clone()),
            context_limit: w.context_mgr.context_limit,
            attachments: attach_paths,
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
                self.chips.push(AttachmentChip {
                    label: format!("@{p}"),
                    path: Some(self.workspace_root.join(p)),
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
    // 1. Minimal 36px Titlebar (Calm Antigravity Aesthetic, Overflow-Safe at 360px)
    // -----------------------------------------------------------------------

    fn draw_titlebar(&mut self, ctx: &egui::Context, p: Palette, screen_w: f32) {
        let s = tr(self.lang);
        let is_compact = screen_w < COMPACT_BREAKPOINT;
        let ultra_narrow = screen_w < 430.0;
        let ctx_pct = self
            .swarm
            .active_worker()
            .context_mgr
            .usage_percent()
            .clamp(0.0, 100.0);

        let panel_resp = egui::TopBottomPanel::top("custom_titlebar")
            .exact_height(36.0)
            .frame(
                Frame::none()
                    .fill(p.bg_canvas)
                    .inner_margin(Margin::symmetric(10.0, 0.0)),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    icons::brand_mark_widget(ui, 18.0);
                    if !ultra_narrow {
                        ui.label(
                            RichText::new("gemini-dock")
                                .size(12.5)
                                .strong()
                                .color(p.text_primary),
                        );
                    }

                    // Synced Live Backend Pill — opens guided Connection/Login flow on click
                    let (dot_col, pill_bg) = match self.swarm.active_worker().status {
                        WorkerStatus::Error => (p.red, p.red_tint),
                        _ => match self.backend_kind {
                            BackendKind::GeminiCli if self.gemini_cli_ok => (p.green, p.green_tint),
                            BackendKind::AntigravityCli if self.agy_cli_ok => {
                                (p.green, p.green_tint)
                            }
                            BackendKind::LocalOpenAi => (p.accent, p.accent_tint),
                            _ => (p.amber, p.amber_tint),
                        },
                    };
                    let pill_resp = backend_status_pill(
                        ui,
                        self.backend_kind.short_label(),
                        dot_col,
                        pill_bg,
                        p,
                    )
                    .on_hover_text(s.login_modal_title);
                    if pill_resp.clicked() {
                        self.overlay = if self.overlay == OverlayKind::Login {
                            OverlayKind::None
                        } else {
                            OverlayKind::Login
                        };
                    }

                    // Calm Antigravity rule: hide CTX pill completely at 0%
                    if ctx_pct >= 1.0 && !is_compact {
                        Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .rounding(Rounding::same(RADIUS_PILL))
                            .inner_margin(Margin::symmetric(8.0, 2.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    ui.label(
                                        RichText::new(format!("CTX {:>2.0}%", ctx_pct))
                                            .size(FONT_META)
                                            .monospace()
                                            .color(p.text_muted),
                                    );
                                    let (bar_r, _) = ui
                                        .allocate_exact_size(Vec2::new(36.0, 4.0), Sense::hover());
                                    ui.painter().rect_filled(
                                        bar_r,
                                        Rounding::same(2.0),
                                        p.border_default,
                                    );
                                    let fill_w = (bar_r.width() * (ctx_pct / 100.0)).max(2.0);
                                    let fill_r = Rect::from_min_size(
                                        bar_r.min,
                                        Vec2::new(fill_w, bar_r.height()),
                                    );
                                    let bar_col = if ctx_pct >= 80.0 { p.amber } else { p.accent };
                                    ui.painter()
                                        .rect_filled(fill_r, Rounding::same(2.0), bar_col);
                                });
                            })
                            .response
                            .on_hover_text(s.ctx_auto_compact);
                    }

                    // Flexible center drag area (respects top 5.5px North resize border!)
                    let show_inspector_btn = !is_compact;
                    let right_w = if show_inspector_btn { 184.0 } else { 154.0 };
                    let drag_w = (bar_rect.right() - ui.cursor().left() - right_w).max(16.0);
                    let (drag_rect, drag_resp) =
                        ui.allocate_exact_size(Vec2::new(drag_w, 30.0), Sense::click_and_drag());

                    if screen_w >= 660.0 && drag_w >= 90.0 {
                        if let Some(ws_name) =
                            self.workspace_root.file_name().and_then(|n| n.to_str())
                        {
                            ui.painter().text(
                                drag_rect.center(),
                                Align2::CENTER_CENTER,
                                ws_name,
                                FontId::proportional(11.5),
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

                    // Right ghost controls (zero heavy borders at rest)
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;

                        if icons::ghost_icon_button(
                            ui,
                            Icon::Close,
                            26.0,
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
                        if icons::ghost_icon_button(ui, max_icon, 26.0, false, false, max_tip)
                            .clicked()
                        {
                            self.is_maximized = !self.is_maximized;
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
                        }

                        if icons::ghost_icon_button(
                            ui,
                            Icon::Minimize,
                            26.0,
                            false,
                            false,
                            s.min_tooltip,
                        )
                        .clicked()
                        {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        // Subtle 1px vertical divider between window actions and dock actions
                        let (div_r, _) =
                            ui.allocate_exact_size(Vec2::new(7.0, 14.0), Sense::hover());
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
                                26.0,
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
                            26.0,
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
                                let r = right_dock_rect(
                                    SIDEBAR_DOCK_WIDTH,
                                    true,
                                    ctx.pixels_per_point(),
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
                            26.0,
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

        // Whisper-thin bottom hairline
        let rect = panel_resp.response.rect;
        ctx.layer_painter(LayerId::new(Order::Background, Id::new("titlebar_line")))
            .line_segment(
                [
                    Pos2::new(rect.left(), rect.bottom()),
                    Pos2::new(rect.right(), rect.bottom()),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );
    }

    // -----------------------------------------------------------------------
    // 2. Navigation: Wide Left Rail (48px) OR Compact Top Strip (<560px)
    // -----------------------------------------------------------------------

    fn start_new_chat(&mut self) {
        self.overlay = OverlayKind::None;
        let w = self.swarm.active_worker_mut();
        w.messages.clear();
        w.compaction_banner = None;
        w.pending_approval = None;
        w.session_db_id = None;
        w.status = WorkerStatus::Idle;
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

    fn draw_left_rail(&mut self, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        let running = self
            .swarm
            .workers
            .iter()
            .filter(|w| w.status == WorkerStatus::Running)
            .count();

        let panel_resp = egui::SidePanel::left("slim_rail")
            .exact_width(48.0)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(p.bg_rail)
                    .inner_margin(Margin::symmetric(6.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;

                    if icons::ghost_icon_button(
                        ui,
                        Icon::NewChat,
                        34.0,
                        false,
                        false,
                        s.rail_new_chat,
                    )
                    .clicked()
                    {
                        self.start_new_chat();
                    }

                    let swarm_resp = icons::ghost_icon_button(
                        ui,
                        Icon::Swarm,
                        34.0,
                        self.overlay == OverlayKind::Swarm || self.swarm_mode,
                        false,
                        s.rail_swarm,
                    );
                    if running > 0 {
                        let dot_pos =
                            Pos2::new(swarm_resp.rect.right() - 5.0, swarm_resp.rect.top() + 5.0);
                        ui.painter().circle_filled(dot_pos, 3.0, p.accent_violet);
                    }
                    if swarm_resp.clicked() {
                        self.toggle_overlay(OverlayKind::Swarm);
                    }

                    if icons::ghost_icon_button(
                        ui,
                        Icon::Skills,
                        34.0,
                        self.overlay == OverlayKind::SkillsMcp,
                        false,
                        s.rail_skills_mcp,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::SkillsMcp);
                    }

                    if icons::ghost_icon_button(
                        ui,
                        Icon::History,
                        34.0,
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
                        34.0,
                        self.overlay == OverlayKind::Search,
                        false,
                        s.rail_search,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::Search);
                    }

                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;

                        let settings_open = matches!(self.overlay, OverlayKind::Settings(_));
                        if icons::ghost_icon_button(
                            ui,
                            Icon::Settings,
                            34.0,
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
                            Icon::User,
                            34.0,
                            self.overlay == OverlayKind::Login,
                            false,
                            s.login_modal_title,
                        )
                        .clicked()
                        {
                            self.toggle_overlay(OverlayKind::Login);
                        }

                        let theme_icon = if self.theme_mode.is_dark() {
                            Icon::Sun
                        } else {
                            Icon::Moon
                        };
                        if icons::ghost_icon_button(
                            ui,
                            theme_icon,
                            34.0,
                            false,
                            false,
                            s.theme_toggle_tooltip,
                        )
                        .clicked()
                        {
                            let next = self.theme_mode.toggle();
                            self.set_theme(ctx, next);
                        }
                    });
                });
            });

        let r = panel_resp.response.rect;
        ctx.layer_painter(LayerId::new(Order::Background, Id::new("rail_line")))
            .line_segment(
                [
                    Pos2::new(r.right(), r.top()),
                    Pos2::new(r.right(), r.bottom()),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );
    }

    fn draw_compact_nav(&mut self, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        egui::TopBottomPanel::top("compact_nav")
            .exact_height(36.0)
            .frame(
                Frame::none()
                    .fill(p.bg_rail)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(Margin::symmetric(8.0, 0.0)),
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
                        Icon::Swarm,
                        28.0,
                        self.overlay == OverlayKind::Swarm || self.swarm_mode,
                        false,
                        s.rail_swarm,
                    )
                    .clicked()
                    {
                        self.toggle_overlay(OverlayKind::Swarm);
                    }
                    if icons::ghost_icon_button(
                        ui,
                        Icon::Skills,
                        28.0,
                        self.overlay == OverlayKind::SkillsMcp,
                        false,
                        s.rail_skills_mcp,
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

                        let theme_icon = if self.theme_mode.is_dark() {
                            Icon::Sun
                        } else {
                            Icon::Moon
                        };
                        if icons::ghost_icon_button(
                            ui,
                            theme_icon,
                            28.0,
                            false,
                            false,
                            s.theme_toggle_tooltip,
                        )
                        .clicked()
                        {
                            let next = self.theme_mode.toggle();
                            self.set_theme(ctx, next);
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
        if !self.show_inspector || is_compact {
            return;
        }
        let s = tr(self.lang);
        egui::SidePanel::right("right_inspector")
            .default_width(340.0)
            .width_range(280.0..=520.0)
            .frame(
                Frame::none()
                    .fill(p.bg_rail)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(Margin {
                        left: 12.0,
                        right: 14.0,
                        top: 12.0,
                        bottom: 12.0,
                    }),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if tab_pill(ui, s.diff_tab, self.inspector_tab == InspectorTab::Diff, p)
                        .clicked()
                    {
                        self.inspector_tab = InspectorTab::Diff;
                    }
                    if tab_pill(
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
                            24.0,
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
                ui.add_space(10.0);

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
                            ui.add_space(6.0);
                            Frame::none()
                                .fill(p.accent_tint)
                                .stroke(Stroke::new(1.0_f32, p.border_default))
                                .rounding(Rounding::same(RADIUS_BTN))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}: {}",
                                            s.diff_reason_label, diff.reason
                                        ))
                                        .size(11.5)
                                        .color(p.accent_soft),
                                    );
                                });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if primary_btn(ui, s.apply_btn, p).clicked() {
                                    ctx.copy_text(diff.unified_diff.clone());
                                    self.set_toast(s.toast_diff_copied);
                                }
                                if secondary_btn(ui, s.undo_btn, p).clicked() {
                                    self.perform_undo_checkpoint();
                                }
                            });
                            ui.add_space(8.0);
                            ScrollArea::both().id_salt("diff_scroll").show(ui, |ui| {
                                Frame::none()
                                    .fill(p.bg_code_body)
                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::same(10.0))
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
                                                        .size(11.5)
                                                        .color(col),
                                                )
                                                .selectable(true),
                                            );
                                        }
                                    });
                            });
                        } else {
                            ui.add_space(20.0);
                            ui.label(RichText::new(s.diff_empty).size(12.0).color(p.text_muted));
                        }
                    }
                    InspectorTab::Terminal => {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.term_cmd)
                                .hint_text(s.terminal_placeholder)
                                .desired_width(f32::INFINITY),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            let c = self.term_cmd.trim().to_string();
                            self.term_cmd.clear();
                            if !c.is_empty() {
                                self.run_sandbox_command(c, false);
                            }
                        }
                        if self.term_running {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(s.terminal_running)
                                    .size(11.5)
                                    .color(p.accent_soft),
                            );
                        }
                        ui.add_space(6.0);
                        ScrollArea::vertical()
                            .id_salt("term_scroll")
                            .show(ui, |ui| {
                                let logs = &self.swarm.active_worker().tool_logs;
                                if logs.is_empty() {
                                    ui.label(
                                        RichText::new(s.terminal_empty)
                                            .size(12.0)
                                            .color(p.text_muted),
                                    );
                                } else {
                                    for l in logs {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(l)
                                                    .monospace()
                                                    .size(11.5)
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
    // 4. Inviting Empty State + Conditional Guided CLI Onboarding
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

        let show_onboarding = !self.gemini_cli_ok
            && !self.agy_cli_ok
            && self.backend_kind != BackendKind::LocalOpenAi;

        ScrollArea::vertical()
            .id_salt("welcome_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let top_pad = if show_onboarding {
                    18.0
                } else if is_compact {
                    24.0
                } else {
                    (ui.available_height() * 0.16).clamp(24.0, 96.0)
                };
                ui.add_space(top_pad);

                ui.vertical_centered(|ui| {
                    icons::brand_mark_widget(ui, 42.0);
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(s.welcome_title)
                            .size(if is_compact { 19.0 } else { FONT_WELCOME })
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(s.welcome_sub)
                                .size(12.5)
                                .color(p.text_secondary),
                        )
                        .wrap(),
                    );
                });

                ui.add_space(20.0);

                // Conditional Guided CLI Onboarding Card (100% TOS-safe)
                if show_onboarding {
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border_default))
                            .rounding(Rounding::same(RADIUS_CARD))
                            .inner_margin(Margin::same(14.0))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width((content_w - 28.0).max(200.0));
                                    ui.horizontal(|ui| {
                                        paint_inline_icon(ui, Icon::Key, 15.0, p.accent);
                                        ui.label(
                                            RichText::new(s.onboarding_title)
                                                .size(13.0)
                                                .strong()
                                                .color(p.text_primary),
                                        );
                                    });
                                    ui.add_space(4.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(s.onboarding_desc)
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);

                                    // Recessed install command well + 1-click Copy
                                    Frame::none()
                                        .fill(p.bg_code_body)
                                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                        .rounding(Rounding::same(RADIUS_BTN))
                                        .inner_margin(Margin::symmetric(10.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(GEMINI_CLI_INSTALL_CMD)
                                                        .monospace()
                                                        .size(FONT_CODE)
                                                        .color(p.text_primary),
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if secondary_btn(ui, s.copy_btn, p)
                                                            .clicked()
                                                        {
                                                            ctx.copy_text(
                                                                GEMINI_CLI_INSTALL_CMD.to_string(),
                                                            );
                                                            self.set_toast(
                                                                s.toast_install_cmd_copied,
                                                            );
                                                        }
                                                    },
                                                );
                                            });
                                        });

                                    ui.add_space(10.0);
                                    ui.horizontal_wrapped(|ui| {
                                        let signin =
                                            primary_btn(ui, s.login_official_signin_btn, p);
                                        if signin.clicked() {
                                            self.launch_official_gemini_signin();
                                        }
                                        if secondary_btn(ui, s.refresh_btn, p).clicked() {
                                            self.gemini_cli_ok = GeminiCliBackend::default()
                                                .resolve_binary()
                                                .is_ok();
                                            self.agy_cli_ok = AntigravityCliBackend::default()
                                                .resolve_binary()
                                                .is_ok();
                                        }
                                        if secondary_btn(ui, s.onboarding_use_local, p).clicked() {
                                            self.set_backend(BackendKind::LocalOpenAi);
                                            self.overlay = OverlayKind::Login;
                                        }
                                    });
                                });
                            });
                    });
                    ui.add_space(16.0);
                }

                // 3 Clean Quick-Start Cards (3-column wide, stacked vertically in compact mode)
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
                            if quick_card(ui, Vec2::new(content_w, 64.0), icon, title, desc, p)
                                .clicked()
                            {
                                clicked_prompt = Some(prompt.to_string());
                            }
                        });
                        ui.add_space(6.0);
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let card_w = ((content_w - 20.0) / 3.0).max(140.0);
                        for (icon, title, desc, prompt) in cards {
                            if quick_card(ui, Vec2::new(card_w, 108.0), icon, title, desc, p)
                                .clicked()
                            {
                                clicked_prompt = Some(prompt.to_string());
                            }
                        }
                    });
                }

                if !is_compact {
                    ui.add_space(22.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(s.shortcut_hint_bar)
                                .size(FONT_META)
                                .color(p.text_muted),
                        );
                    });
                }

                if let Some(prompt) = clicked_prompt {
                    self.try_send_input(ctx, Some(prompt));
                }
            });
    }

    // -----------------------------------------------------------------------
    // 5. Editorial Chat Stream (Zero-Clone Render Loop + Markdown + 1-Click Handoff)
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

        let avail_w = ui.available_width();
        let content_w = if is_compact {
            avail_w
        } else {
            avail_w.min(CHAT_MAX_WIDTH)
        };
        let side_pad = ((avail_w - content_w) * 0.5).max(0.0);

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
                                .fill(p.accent_tint)
                                .stroke(Stroke::new(1.0_f32, p.border_default))
                                .rounding(Rounding::same(RADIUS_BTN))
                                .inner_margin(Margin::symmetric(10.0, 6.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(banner).size(11.5).color(p.accent_soft));
                                });
                            ui.add_space(12.0);
                        }

                        for (idx, msg) in w.messages.iter().enumerate() {
                            match msg.role {
                                MessageRole::User => {
                                    // Clean right-aligned compact elevated bubble (max 85% width)
                                    let bubble_max = (content_w * 0.85).max(160.0);
                                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                        Frame::none()
                                            .fill(p.bg_surface_elevated)
                                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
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
                                    ui.add_space(16.0);
                                }
                                MessageRole::System | MessageRole::Tool => {
                                    Frame::none()
                                        .fill(p.bg_surface)
                                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                        .rounding(Rounding::same(RADIUS_BTN))
                                        .inner_margin(Margin::symmetric(10.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(&msg.content)
                                                    .size(11.5)
                                                    .color(p.text_muted),
                                            );
                                        });
                                    ui.add_space(12.0);
                                }
                                MessageRole::Assistant => {
                                    // Open editorial flow directly on BG_CANVAS (zero heavy box!)
                                    ui.horizontal(|ui| {
                                        icons::brand_mark_widget(ui, 16.0);
                                        ui.label(
                                            RichText::new(s.role_assistant)
                                                .size(12.0)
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

                                    ui.add_space(8.0);
                                    // Muted footer action strip: Copy · Handoff · Retry · Undo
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

                        // Smooth streaming status indicator
                        if w.status == WorkerStatus::Running {
                            Frame::none()
                                .fill(p.bg_surface)
                                .stroke(Stroke::new(1.0_f32, p.border_default))
                                .rounding(Rounding::same(RADIUS_PILL))
                                .inner_margin(Margin::symmetric(12.0, 5.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (dot_r, _) = ui
                                            .allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                        ui.painter().circle_filled(dot_r.center(), 3.5, p.accent);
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
                                            .size(11.5)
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
                            ui.add_space(12.0);
                        }

                        // Shell approval card
                        if let Some(ref pend) = w.pending_approval {
                            Frame::none()
                                .fill(p.red_tint)
                                .stroke(Stroke::new(1.0_f32, p.red))
                                .rounding(Rounding::same(RADIUS_CARD))
                                .inner_margin(Margin::same(12.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(s.approval_title)
                                            .strong()
                                            .size(12.5)
                                            .color(p.red),
                                    );
                                    ui.label(
                                        RichText::new(&pend.reason)
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    );
                                    ui.add_space(4.0);
                                    ui.code(format!("$ {}", pend.command));
                                    ui.add_space(6.0);
                                    let cmd_c = pend.command.clone();
                                    ui.horizontal(|ui| {
                                        if primary_btn(ui, s.allow_btn, p).clicked() {
                                            pending_action = Some(ChatAction::AllowShell(cmd_c));
                                        }
                                        if secondary_btn(ui, s.deny_btn, p).clicked() {
                                            pending_action = Some(ChatAction::DenyShell);
                                        }
                                    });
                                });
                            ui.add_space(12.0);
                        }
                    });
                });
            });

        // Apply deferred actions cleanly after releasing immutable borrow of `self.swarm`.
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
    // 6. Serene Floating Composer + Floating `@`/`/` Autocomplete + Secret Guard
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

        // Inline Amber Secret Guard Banner right above composer
        if !self.pending_secret_hits.is_empty() {
            let mut kinds: Vec<&str> = self.pending_secret_hits.iter().map(|h| h.kind).collect();
            kinds.sort_unstable();
            kinds.dedup();
            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                Frame::none()
                    .fill(p.amber_tint)
                    .stroke(Stroke::new(1.0_f32, p.amber))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((content_w - 24.0).max(180.0));
                            ui.horizontal_wrapped(|ui| {
                                paint_inline_icon(ui, Icon::Shield, 15.0, p.amber);
                                ui.label(
                                    RichText::new(format!(
                                        "{}: {}",
                                        s.secret_guard_title,
                                        kinds.join(", ")
                                    ))
                                    .size(12.0)
                                    .strong()
                                    .color(p.amber),
                                );
                                if primary_btn(ui, s.secret_mask_send, p).clicked() {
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
                                if secondary_btn(ui, s.secret_cancel, p).clicked() {
                                    self.pending_secret_hits.clear();
                                    self.pending_secret_prompt = None;
                                }
                            });
                        });
                    });
            });
            ui.add_space(6.0);
        }

        // Intercept send key BEFORE TextEdit so Enter never corrupts mid-text newlines (#10 #10)
        // and NEVER sends while CJK IME composition/preedit is active!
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

        // Serene 14px rounded composer card with subtle focus ring
        let mut composer_rect = Rect::NOTHING;
        let border_col = if self.composer_focused_last_frame {
            p.border_focus
        } else {
            p.border_default
        };

        ui.horizontal(|ui| {
            ui.add_space(side_pad);
            let inner_w = (content_w - 24.0).max(180.0);
            let frame_resp = Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, border_col))
                .rounding(Rounding::same(RADIUS_COMPOSER))
                .inner_margin(Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(inner_w);

                        // Removable Attachment & Thumbnail Chips inside top of composer card
                        if !self.chips.is_empty() {
                            let mut remove_idx: Option<usize> = None;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                                for (idx, chip) in self.chips.iter().enumerate() {
                                    Frame::none()
                                        .fill(p.bg_surface_elevated)
                                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                        .rounding(Rounding::same(RADIUS_BTN))
                                        .inner_margin(Margin::symmetric(7.0, 3.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 5.0;
                                                if let Some(ref tex) = chip.texture {
                                                    ui.image((tex.id(), Vec2::new(22.0, 18.0)));
                                                }
                                                ui.label(
                                                    RichText::new(&chip.label)
                                                        .size(11.5)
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
                        self.composer_focused_last_frame = resp.has_focus();

                        ui.add_space(6.0);

                        // Serene minimal bottom bar: `+` · synced Model Pill · cobalt Send
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;

                            if icons::ghost_icon_button(
                                ui,
                                Icon::Attach,
                                28.0,
                                false,
                                false,
                                s.error_snap_btn,
                            )
                            .clicked()
                            {
                                self.trigger_error_1s_snap();
                            }

                            // Synced Model Selector Pill
                            let current_label = MODEL_PRESETS
                                .iter()
                                .find(|(_, id, _)| *id == self.model_id)
                                .map(|(l, _, _)| *l)
                                .unwrap_or("Gemini 2.5 Pro");
                            let mut picked_model: Option<&str> = None;
                            egui::ComboBox::from_id_salt("composer_model_pill")
                                .selected_text(
                                    RichText::new(current_label)
                                        .size(FONT_CONTROL)
                                        .color(p.text_secondary),
                                )
                                .show_ui(ui, |ui| {
                                    for (lbl, id, _) in MODEL_PRESETS {
                                        if ui.selectable_label(self.model_id == id, lbl).clicked() {
                                            picked_model = Some(id);
                                        }
                                    }
                                });
                            if let Some(m) = picked_model {
                                self.set_model(m);
                            }

                            // Right-aligned 28x28 circular cobalt Send / Steer button (+ Stop)
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let is_running =
                                    self.swarm.active_worker().status == WorkerStatus::Running;
                                let tip = if is_running { s.steer_send } else { s.send };
                                let can_send =
                                    !self.input.trim().is_empty() || !self.chips.is_empty();
                                if send_circle_btn(ui, can_send || is_running, tip, p).clicked() {
                                    send_triggered = true;
                                }
                                if is_running
                                    && icons::ghost_icon_button(
                                        ui,
                                        Icon::Stop,
                                        26.0,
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

        // Floating `@` / `/` Autocomplete Area ABOVE composer (never pushes composer off-screen!)
        if !popup_items.is_empty() && !popup_applied && composer_rect != Rect::NOTHING {
            let popup_w = composer_rect.width().min(480.0);
            let max_h = 308.0_f32;
            let visible_rows = popup_items.len().min(9) as f32;
            let est_h = (38.0 + visible_rows * 29.0).min(max_h);
            let anchor_y = (composer_rect.top() - est_h - 8.0).max(42.0);
            let anchor_pos = Pos2::new(composer_rect.left(), anchor_y);

            let mut clicked_item: Option<PopupItem> = None;
            egui::Area::new(Id::new("autocomplete_floating_area"))
                .order(Order::Foreground)
                .fixed_pos(anchor_pos)
                .show(ctx, |ui| {
                    Frame::none()
                        .fill(p.bg_surface)
                        .stroke(Stroke::new(1.0_f32, p.border_default))
                        .rounding(Rounding::same(RADIUS_CARD))
                        .inner_margin(Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.set_width((popup_w - 16.0).max(200.0));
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
                            ui.add_space(4.0);
                            ScrollArea::vertical()
                                .id_salt("autocomplete_scroll")
                                .max_height(max_h - 36.0)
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

            if let Some(item) = clicked_item {
                self.apply_popup_selection(&item);
            }
        }
    }

    // -----------------------------------------------------------------------
    // 7. Dimmed-Backdrop Overlay Sheets (Search, Swarm, Skills, History, Settings, Login)
    // -----------------------------------------------------------------------

    fn draw_overlays(&mut self, ctx: &egui::Context, p: Palette) {
        if self.overlay == OverlayKind::None {
            return;
        }
        let screen = ctx.screen_rect();

        // Clickable dimmed backdrop scrim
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

        let max_w = match self.overlay {
            OverlayKind::Search => 560.0,
            OverlayKind::Settings(_) | OverlayKind::Login => 620.0,
            _ => 520.0,
        };
        let sheet_w = (screen.width() - 28.0).min(max_w).max(280.0);
        let sheet_max_h = (screen.height() - 48.0).max(260.0);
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
                    .stroke(Stroke::new(1.0_f32, p.border_default))
                    .rounding(Rounding::same(RADIUS_CARD))
                    .inner_margin(Margin::same(16.0))
                    .show(ui, |ui| {
                        ui.set_width((sheet_w - 32.0).max(240.0));
                        ui.set_max_height(sheet_max_h);

                        match self.overlay {
                            OverlayKind::Search => self.draw_search_sheet(ui, p),
                            OverlayKind::Swarm => self.draw_swarm_sheet(ui, p),
                            OverlayKind::SkillsMcp => self.draw_skills_sheet(ui, p),
                            OverlayKind::History => self.draw_history_sheet(ui, p),
                            OverlayKind::Settings(tab) => self.draw_settings_sheet(ui, ctx, tab, p),
                            OverlayKind::Login => self.draw_login_sheet(ui, ctx, p),
                            OverlayKind::None => {}
                        }
                    });
            });
    }

    fn draw_sheet_header(&mut self, ui: &mut egui::Ui, icon: Icon, title: &str, p: Palette) {
        let s = tr(self.lang);
        ui.horizontal(|ui| {
            paint_inline_icon(ui, icon, 15.0, p.accent);
            ui.label(
                RichText::new(title)
                    .size(FONT_SECTION)
                    .strong()
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::ghost_icon_button(ui, Icon::Close, 24.0, false, false, s.close_btn)
                    .clicked()
                {
                    self.overlay = OverlayKind::None;
                }
            });
        });
        ui.add_space(10.0);
    }

    fn draw_search_sheet(&mut self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::Search, s.search_title, p);

        let resp = ui.add(
            egui::TextEdit::singleline(&mut self.search_query)
                .id(Id::new("search_palette_input"))
                .hint_text(RichText::new(s.search_placeholder).color(p.text_muted))
                .desired_width(f32::INFINITY),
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

        ui.add_space(10.0);
        let mut selected_history: Option<i64> = None;
        let mut selected_file: Option<String> = None;

        ScrollArea::vertical()
            .id_salt("search_results_scroll")
            .max_height(320.0)
            .show(ui, |ui| {
                if self.search_in_flight {
                    ui.label(
                        RichText::new(s.search_searching)
                            .size(12.0)
                            .color(p.accent_soft),
                    );
                } else if total_hits == 0 {
                    ui.label(RichText::new(s.search_empty).size(12.0).color(p.text_muted));
                }

                if !self.search_history_hits.is_empty() {
                    ui.label(
                        RichText::new(s.search_history_hdr)
                            .size(11.0)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(4.0);
                    for (idx, h) in self.search_history_hits.iter().enumerate() {
                        let is_sel = idx == self.search_selected;
                        let row_resp =
                            search_result_row(ui, &h.session_title, &h.snippet, is_sel, p);
                        if row_resp.clicked() || (enter_open && is_sel) {
                            selected_history = Some(h.session_id);
                        }
                    }
                    ui.add_space(10.0);
                }

                if !self.search_file_hits.is_empty() {
                    ui.label(
                        RichText::new(s.search_files_hdr)
                            .size(11.0)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(4.0);
                    let base = self.search_history_hits.len();
                    for (i, f) in self.search_file_hits.iter().enumerate() {
                        let idx = base + i;
                        let is_sel = idx == self.search_selected;
                        let title = format!("{}:{}", f.rel_path, f.line_no);
                        let row_resp = search_result_row(ui, &title, &f.preview, is_sel, p);
                        if row_resp.clicked() || (enter_open && is_sel) {
                            selected_file = Some(f.rel_path.clone());
                        }
                    }
                }
            });

        ui.add_space(8.0);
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
            self.chips.push(AttachmentChip {
                label: format!("@{rel}"),
                path: Some(self.workspace_root.join(&rel)),
                inline_text: None,
                texture: None,
                is_temp_clipboard: false,
            });
            self.overlay = OverlayKind::None;
        }
    }

    fn draw_swarm_sheet(&mut self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::Swarm, s.rail_swarm, p);

        ui.horizontal(|ui| {
            if tab_pill(ui, s.mode_single, !self.swarm_mode, p).clicked() {
                self.swarm_mode = false;
            }
            if tab_pill(ui, s.mode_swarm, self.swarm_mode, p).clicked() {
                self.swarm_mode = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.swarm.can_add_worker() && secondary_btn(ui, s.add_worker, p).clicked() {
                    self.swarm.add_worker();
                }
            });
        });

        ui.add_space(10.0);
        let mut picked_worker: Option<usize> = None;
        for (idx, w) in self.swarm.workers.iter().enumerate() {
            let active = idx == self.swarm.active_index;
            let status_txt = worker_status_label(w.status, s);
            let subtitle = format!("{} · {} msgs", status_txt, w.messages.len());
            if search_result_row(ui, &w.title, &subtitle, active, p).clicked() {
                picked_worker = Some(idx);
            }
            ui.add_space(4.0);
        }
        if let Some(idx) = picked_worker {
            self.swarm.active_index = idx;
            self.overlay = OverlayKind::None;
        }
    }

    fn draw_skills_sheet(&mut self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::Skills, s.rail_skills_mcp, p);

        ScrollArea::vertical()
            .id_salt("skills_mcp_scroll")
            .max_height(380.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.skills_hdr)
                            .strong()
                            .size(12.5)
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_btn(ui, s.rescan_btn, p).clicked() {
                            self.skills.scan_default_roots(&self.workspace_root, None);
                            self.mcp.scan_default_configs(&self.workspace_root);
                        }
                    });
                });
                ui.add_space(6.0);
                if self.skills.skills().is_empty() {
                    ui.label(RichText::new(s.no_skills).size(12.0).color(p.text_muted));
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
                        Frame::none()
                            .fill(p.bg_surface_elevated)
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .rounding(Rounding::same(RADIUS_BTN))
                            .inner_margin(Margin::symmetric(10.0, 7.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if ui
                                        .link(
                                            RichText::new(format!("/{name}"))
                                                .monospace()
                                                .strong()
                                                .size(12.0)
                                                .color(p.accent_soft),
                                        )
                                        .clicked()
                                    {
                                        self.input.push_str(&format!("/{name} "));
                                        self.overlay = OverlayKind::None;
                                    }
                                    origin_pill(ui, &origin, p);
                                });
                                if !desc.is_empty() {
                                    ui.label(
                                        RichText::new(&desc).size(11.5).color(p.text_secondary),
                                    );
                                }
                            });
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(12.0);
                ui.label(
                    RichText::new(s.mcp_hdr)
                        .strong()
                        .size(12.5)
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                if self.mcp.servers.is_empty() {
                    ui.label(RichText::new(s.no_mcp).size(12.0).color(p.text_muted));
                } else {
                    for srv in &mut self.mcp.servers {
                        let origin = srv.source_origin().to_string();
                        ui.horizontal(|ui| {
                            ui.checkbox(
                                &mut srv.enabled,
                                format!("{} ({})", srv.name, srv.transport),
                            );
                            origin_pill(ui, &origin, p);
                        });
                    }
                }
            });
    }

    fn draw_history_sheet(&mut self, ui: &mut egui::Ui, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::History, s.history_hdr, p);

        ui.horizontal(|ui| {
            if secondary_btn(ui, s.undo_btn, p).clicked() {
                self.perform_undo_checkpoint();
            }
        });
        ui.add_space(10.0);

        ScrollArea::vertical()
            .id_salt("history_scroll")
            .max_height(360.0)
            .show(ui, |ui| {
                if self.saved_sessions.is_empty() {
                    ui.label(RichText::new(s.no_history).size(12.0).color(p.text_muted));
                } else {
                    let sessions = self.saved_sessions.clone();
                    for rec in sessions.iter().take(20) {
                        if search_result_row(ui, &rec.title, &rec.updated_at, false, p).clicked() {
                            if let Some(ref store) = self.store {
                                if let Ok(msgs) = store.load_messages(rec.id) {
                                    let w = self.swarm.active_worker_mut();
                                    w.messages = msgs;
                                    w.session_db_id = Some(rec.id);
                                    self.overlay = OverlayKind::None;
                                }
                            }
                        }
                        ui.add_space(4.0);
                    }
                }
            });
    }

    fn draw_settings_sheet(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        active_tab: SettingsTab,
        p: Palette,
    ) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::Settings, s.settings_title, p);

        // Clean Antigravity-style segmented settings tab bar
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (tab, lbl) in [
                (SettingsTab::General, s.settings_tab_general),
                (SettingsTab::Account, s.settings_tab_account),
                (SettingsTab::Shortcuts, s.settings_tab_shortcuts),
                (SettingsTab::About, s.settings_tab_about),
            ] {
                if tab_pill(ui, lbl, active_tab == tab, p).clicked() {
                    self.overlay = OverlayKind::Settings(tab);
                }
            }
        });
        ui.add_space(12.0);

        ScrollArea::vertical()
            .id_salt("settings_tab_scroll")
            .max_height(420.0)
            .show(ui, |ui| match active_tab {
                SettingsTab::General => {
                    // 1. Visual Dark / Light Theme Cards
                    ui.label(
                        RichText::new(s.theme_label)
                            .strong()
                            .size(12.5)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let card_w = ((ui.available_width() - 10.0) * 0.5).clamp(110.0, 260.0);
                        if theme_mode_card(
                            ui,
                            card_w,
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

                    ui.add_space(14.0);
                    // 2. 5-Language Selector (live font reload!)
                    ui.label(
                        RichText::new(s.settings_lang)
                            .strong()
                            .size(12.5)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for l in Lang::ALL {
                            if tab_pill(ui, l.native_name(), self.lang == l, p).clicked() {
                                self.set_lang(ctx, l);
                            }
                        }
                    });

                    ui.add_space(14.0);
                    // 3. Workspace Folder picker/path
                    ui.label(
                        RichText::new(s.settings_workspace)
                            .strong()
                            .size(12.5)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let edit_w = (ui.available_width() - 78.0).max(120.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.workspace_input)
                                .desired_width(edit_w),
                        );
                        if primary_btn(ui, s.workspace_apply_btn, p).clicked() {
                            let cand = PathBuf::from(self.workspace_input.trim());
                            if cand.is_dir() {
                                self.reload_workspace(cand);
                                self.set_toast(s.toast_workspace_updated);
                            } else {
                                self.set_toast(s.toast_workspace_invalid);
                            }
                        }
                    });
                }
                SettingsTab::Account => {
                    self.draw_account_backends_body(ui, ctx, p);
                }
                SettingsTab::Shortcuts => {
                    ui.label(
                        RichText::new(s.settings_hotkey)
                            .strong()
                            .size(12.5)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.hotkey_spec).desired_width(150.0),
                        );
                        if primary_btn(ui, s.save_btn, p).clicked() {
                            self.rebind_global_hotkey();
                        }
                    });

                    ui.add_space(10.0);
                    if ui
                        .checkbox(&mut self.enter_to_send, s.settings_enter_send)
                        .changed()
                    {
                        self.persist_settings();
                    }

                    ui.add_space(14.0);
                    Frame::none()
                        .fill(p.bg_surface_elevated)
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(Rounding::same(RADIUS_BTN))
                        .inner_margin(Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.horizontal_top(|ui| {
                                paint_inline_icon(ui, Icon::Shield, 15.0, p.green);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(s.privacy_secret_guard_desc)
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.add_space(8.0);
                            ui.horizontal_top(|ui| {
                                paint_inline_icon(ui, Icon::Pin, 15.0, p.accent);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(s.privacy_fullscreen_desc)
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                }
                SettingsTab::About => {
                    ui.horizontal(|ui| {
                        icons::brand_mark_widget(ui, 36.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("gemini-dock v0.1.0")
                                    .size(14.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new("Pure Rust · Zero Telemetry · GPL-3.0")
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                        });
                    });
                    ui.add_space(12.0);
                    Frame::none()
                        .fill(p.bg_surface_elevated)
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(Rounding::same(RADIUS_BTN))
                        .inner_margin(Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(s.settings_about_hdr)
                                    .size(12.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(s.trademark_disclaimer)
                                        .size(12.0)
                                        .color(p.text_secondary),
                                )
                                .wrap(),
                            );
                        });
                }
            });
    }

    fn draw_login_sheet(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);
        self.draw_sheet_header(ui, Icon::Key, s.login_modal_title, p);
        ScrollArea::vertical()
            .id_salt("login_sheet_scroll")
            .max_height(540.0)
            .show(ui, |ui| {
                self.draw_account_backends_body(ui, ctx, p);
            });
    }

    fn draw_account_backends_body(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let s = tr(self.lang);

        // TOS-Safe privacy callout
        Frame::none()
            .fill(p.accent_tint)
            .stroke(Stroke::new(1.0_f32, p.border_default))
            .rounding(Rounding::same(RADIUS_BTN))
            .inner_margin(Margin::same(8.0))
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    paint_inline_icon(ui, Icon::Shield, 15.0, p.accent);
                    ui.add(
                        egui::Label::new(
                            RichText::new(s.login_tos_note)
                                .size(11.5)
                                .color(p.text_primary),
                        )
                        .wrap(),
                    );
                });
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new(s.settings_cli_status)
                .size(11.5)
                .strong()
                .color(p.text_muted),
        );
        ui.add_space(4.0);

        // Card 1: Official Gemini CLI
        let gemini_active = self.backend_kind == BackendKind::GeminiCli;
        Frame::none()
            .fill(p.bg_surface_elevated)
            .stroke(Stroke::new(
                1.0_f32,
                if gemini_active {
                    p.border_focus
                } else {
                    p.border_subtle
                },
            ))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Gemini CLI (Official)")
                            .strong()
                            .size(13.0)
                            .color(p.text_primary),
                    );
                    status_badge(
                        ui,
                        if self.gemini_cli_ok {
                            s.cli_connected
                        } else {
                            s.cli_missing
                        },
                        self.gemini_cli_ok,
                        p,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if gemini_active {
                            origin_pill(ui, s.login_active_badge, p);
                        } else if secondary_btn(ui, s.login_use_backend_btn, p).clicked() {
                            self.set_backend(BackendKind::GeminiCli);
                        }
                    });
                });
                ui.add_space(6.0);
                if !self.gemini_cli_ok {
                    Frame::none()
                        .fill(p.bg_code_body)
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(8.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(GEMINI_CLI_INSTALL_CMD)
                                        .monospace()
                                        .size(11.5)
                                        .color(p.text_primary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if secondary_btn(ui, s.copy_btn, p).clicked() {
                                        ctx.copy_text(GEMINI_CLI_INSTALL_CMD.to_string());
                                        self.set_toast(s.toast_install_cmd_copied);
                                    }
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
                ui.horizontal_wrapped(|ui| {
                    if primary_btn(ui, s.login_official_signin_btn, p).clicked() {
                        self.launch_official_gemini_signin();
                    }
                    if secondary_btn(ui, s.login_test_btn, p).clicked() {
                        self.trigger_backend_test(BackendKind::GeminiCli);
                    }
                    draw_conn_test_state(ui, &self.gemini_test, s, p);
                });
            });

        ui.add_space(6.0);

        // Card 2: Antigravity CLI (agy)
        let agy_active = self.backend_kind == BackendKind::AntigravityCli;
        Frame::none()
            .fill(p.bg_surface_elevated)
            .stroke(Stroke::new(
                1.0_f32,
                if agy_active {
                    p.border_focus
                } else {
                    p.border_subtle
                },
            ))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Antigravity CLI (agy)")
                            .strong()
                            .size(13.0)
                            .color(p.text_primary),
                    );
                    status_badge(
                        ui,
                        if self.agy_cli_ok {
                            s.cli_connected
                        } else {
                            s.cli_missing
                        },
                        self.agy_cli_ok,
                        p,
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if agy_active {
                            origin_pill(ui, s.login_active_badge, p);
                        } else if secondary_btn(ui, s.login_use_backend_btn, p).clicked() {
                            self.set_backend(BackendKind::AntigravityCli);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if secondary_btn(ui, s.login_test_btn, p).clicked() {
                        self.trigger_backend_test(BackendKind::AntigravityCli);
                    }
                    draw_conn_test_state(ui, &self.agy_test, s, p);
                });
            });

        ui.add_space(6.0);

        // Card 3: Local / OpenAI-Compatible AI
        let local_active = self.backend_kind == BackendKind::LocalOpenAi;
        Frame::none()
            .fill(p.bg_surface_elevated)
            .stroke(Stroke::new(
                1.0_f32,
                if local_active {
                    p.border_focus
                } else {
                    p.border_subtle
                },
            ))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.settings_local_api)
                            .strong()
                            .size(13.0)
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if local_active {
                            origin_pill(ui, s.login_active_badge, p);
                        } else if secondary_btn(ui, s.login_use_backend_btn, p).clicked() {
                            self.set_backend(BackendKind::LocalOpenAi);
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.login_local_url_label)
                            .size(11.5)
                            .color(p.text_secondary),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.local_config.base_url)
                            .desired_width(210.0),
                    );
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.login_local_model_label)
                            .size(11.5)
                            .color(p.text_secondary),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.local_config.model)
                            .desired_width(160.0),
                    );
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.login_local_api_key)
                            .size(11.5)
                            .color(p.text_secondary),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.local_api_key_input)
                            .password(true)
                            .desired_width(160.0),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_btn(ui, s.save_btn, p).clicked() {
                        let key = self.local_api_key_input.trim();
                        self.local_config.api_key = if key.is_empty() {
                            None
                        } else {
                            Some(key.to_string())
                        };
                        self.persist_settings();
                        self.set_toast(s.toast_settings_saved);
                    }
                    if secondary_btn(ui, s.login_test_btn, p).clicked() {
                        self.trigger_backend_test(BackendKind::LocalOpenAi);
                    }
                    draw_conn_test_state(ui, &self.local_test, s, p);
                });
            });

        ui.add_space(10.0);
        if ui
            .checkbox(&mut self.fallback_chain.enabled, s.settings_fallback)
            .changed()
        {
            self.persist_settings();
        }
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
            // Drop any previous handle first (none here) then register fresh.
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
    // 8. Floating Top-Center Toast + Frameless Resize + 1px Outer Border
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
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 44.0))
            .interactable(false)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(p.bg_surface_elevated)
                    .stroke(Stroke::new(1.0_f32, p.border_default))
                    .rounding(Rounding::same(RADIUS_PILL))
                    .inner_margin(Margin::symmetric(14.0, 6.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).size(12.0).color(p.text_primary));
                    });
            });
    }

    fn handle_frameless_resize_and_border(&mut self, ctx: &egui::Context, p: Palette) {
        let rect = ctx.screen_rect();

        // 1px crisp outer window border so right/bottom edges stay defined on Win11 desktops.
        if !self.is_maximized {
            let border_col = if self.theme_mode.is_dark() {
                p.border_default
            } else {
                p.border_strong
            };
            ctx.layer_painter(LayerId::new(
                Order::Foreground,
                Id::new("outer_window_border"),
            ))
            .rect_stroke(
                rect.shrink(0.5),
                Rounding::ZERO,
                Stroke::new(1.0_f32, border_col),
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

        // Sync viewport maximized / minimized / focused states from OS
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
            // Track CJK IME composition state so Enter never sends mid-composition!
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

        let p = theme::palette(self.theme_mode);
        let screen_w = ctx.screen_rect().width();
        let is_compact = screen_w < COMPACT_BREAKPOINT;

        // Global in-app keyboard shortcuts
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
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            self.toggle_overlay(OverlayKind::Search);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::E)) {
            self.trigger_error_1s_snap();
        }
        if self.composer_focused_last_frame
            && self.overlay == OverlayKind::None
            && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::V))
        {
            self.handle_clipboard_image_paste(ctx);
        }

        // Drag-and-drop files & images (with downscaled thumbnail GPU textures)
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for f in dropped {
            if let Some(path) = f.path {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                let tex = image::open(&path).ok().map(|dyn_img| {
                    let thumb = dyn_img
                        .thumbnail(MAX_THUMBNAIL_PX, MAX_THUMBNAIL_PX)
                        .to_rgba8();
                    let size = [thumb.width() as usize, thumb.height() as usize];
                    let color_img = ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
                    ctx.load_texture(&name, color_img, egui::TextureOptions::LINEAR)
                });
                self.chips.push(AttachmentChip {
                    label: name,
                    path: Some(path),
                    inline_text: None,
                    texture: tex,
                    is_temp_clipboard: false,
                });
            }
        }

        // 1. Minimal 36px Frameless Titlebar
        self.draw_titlebar(ctx, p, screen_w);

        // 2. Responsive Navigation: Left 48px Rail (wide) OR Top Compact Strip (<560px)
        if is_compact {
            self.draw_compact_nav(ctx, p);
        } else {
            self.draw_left_rail(ctx, p);
        }

        // 3. Collapsible Right Diff/Terminal Inspector (wide mode)
        self.draw_right_inspector(ctx, p, is_compact);

        // 4. Center Editorial Canvas
        let pad_x = if is_compact { 12.0 } else { 24.0 };
        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.bg_canvas)
                    .inner_margin(Margin::symmetric(pad_x, 12.0)),
            )
            .show(ctx, |ui| {
                let composer_h = 112.0
                    + if self.chips.is_empty() { 0.0 } else { 34.0 }
                    + if self.pending_secret_hits.is_empty() {
                        0.0
                    } else {
                        50.0
                    };
                let stream_h = (ui.available_height() - composer_h).max(140.0);

                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), stream_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_min_height(stream_h);
                        if self.swarm.active_worker().messages.is_empty() {
                            self.draw_welcome(ui, ctx, p, is_compact);
                        } else {
                            self.draw_chat_stream(ui, ctx, p, is_compact);
                        }
                    },
                );

                ui.add_space(6.0);
                self.draw_composer(ui, ctx, p, is_compact);

                // Drag hover overlay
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
                        FontId::proportional(15.0),
                        p.text_primary,
                    );
                }
            });

        // 5. Dimmed-Backdrop Overlay Sheets
        self.draw_overlays(ctx, p);

        // 6. Floating Top-Center Toast
        self.draw_toast(ctx, p);

        // 7. 8-Direction Frameless Resize & Crisp 1px Outer Border (runs after widgets!)
        self.handle_frameless_resize_and_border(ctx, p);

        // 8. Headless-Safe Framebuffer Self-Screenshot Capture
        self.handle_screenshot_capture(ctx);
    }
}

// ---------------------------------------------------------------------------
// Helper Functions & Styled Reusable Widgets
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

fn worker_status_label(status: WorkerStatus, s: &crate::i18n::Strings) -> &'static str {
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
                Color32::from_rgb(91, 141, 239)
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

fn paint_inline_icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    icons::paint_icon(ui.painter(), rect, icon, color);
}

fn render_user_message_content(ui: &mut egui::Ui, content: &str, p: Palette) {
    // Highlight leading `@path` file reference as a crisp inline chip when present
    if let Some(rest) = content.strip_prefix('@') {
        if let Some((token, tail)) = rest.split_once(' ') {
            if !token.is_empty() && token.len() <= 96 {
                ui.horizontal_wrapped(|ui| {
                    Frame::none()
                        .fill(p.accent_tint)
                        .stroke(Stroke::new(1.0_f32, p.border_default))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(6.0, 1.5))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("@{token}"))
                                    .monospace()
                                    .size(11.5)
                                    .color(p.accent_soft),
                            );
                        });
                    ui.add(
                        egui::Label::new(
                            RichText::new(tail.trim_start())
                                .size(FONT_CHAT)
                                .color(p.text_primary),
                        )
                        .selectable(true)
                        .wrap(),
                    );
                });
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

fn backend_status_pill(
    ui: &mut egui::Ui,
    label: &str,
    dot_color: Color32,
    tint_bg: Color32,
    p: Palette,
) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::proportional(11.5),
        p.text_primary,
    );
    let w = 8.0 + 7.0 + 6.0 + galley.size().x + 9.0;
    let h = 22.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if resp.hovered() {
        p.bg_surface_elevated
    } else {
        tint_bg
    };
    let border = if resp.hovered() {
        p.border_default
    } else {
        p.border_subtle
    };
    ui.painter().rect(
        rect,
        Rounding::same(RADIUS_PILL),
        bg,
        Stroke::new(1.0_f32, border),
    );
    ui.painter().circle_filled(
        Pos2::new(rect.left() + 11.0, rect.center().y),
        3.3,
        dot_color,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 20.0, rect.center().y - galley.size().y * 0.5),
        galley,
        p.text_primary,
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
    ui.painter().rect_stroke(
        rect,
        Rounding::same(RADIUS_CARD),
        Stroke::new(
            1.0_f32,
            if hovered {
                p.border_default
            } else {
                p.border_subtle
            },
        ),
    );
    let inner = rect.shrink2(Vec2::new(12.0, 10.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::LEFT)),
    );
    child.horizontal(|ui| {
        paint_inline_icon(ui, icon, 15.0, p.accent);
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(p.text_primary),
            )
            .wrap(),
        );
    });
    child.add_space(4.0);
    child.add(egui::Label::new(RichText::new(desc).size(11.5).color(p.text_secondary)).wrap());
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
            .layout_no_wrap(label.to_string(), FontId::proportional(11.0), fg_rest);
    let w = 6.0 + 12.0 + 5.0 + galley.size().x + 7.0;
    let h = 22.0;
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
        ui.painter().rect_filled(rect, Rounding::same(6.0), bg);
    }
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 6.0, rect.center().y - 6.0),
        Vec2::splat(12.0),
    );
    icons::paint_icon(ui.painter(), icon_rect, icon, fg);
    let g = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(11.0), fg);
    ui.painter().galley(
        Pos2::new(icon_rect.right() + 5.0, rect.center().y - g.size().y * 0.5),
        g,
        fg,
    );
    resp
}

fn send_circle_btn(ui: &mut egui::Ui, enabled: bool, tooltip: &str, p: Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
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
        .rect_filled(rect, Rounding::same(RADIUS_PILL), bg);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(14.0));
    icons::paint_icon(ui.painter(), icon_rect, Icon::Send, fg);
    resp.on_hover_text(tooltip)
}

fn primary_btn(ui: &mut egui::Ui, label: &str, p: Palette) -> egui::Response {
    let resp = ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(FONT_CONTROL)
                .strong()
                .color(p.on_accent),
        )
        .fill(p.accent)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(RADIUS_BTN)),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn secondary_btn(ui: &mut egui::Ui, label: &str, p: Palette) -> egui::Response {
    let resp = ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(FONT_CONTROL)
                .color(p.text_primary),
        )
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border_default))
        .rounding(Rounding::same(RADIUS_BTN)),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn tab_pill(ui: &mut egui::Ui, label: &str, active: bool, p: Palette) -> egui::Response {
    let resp = ui.add(
        egui::Button::new(RichText::new(label).size(11.5).color(if active {
            p.accent_soft
        } else {
            p.text_secondary
        }))
        .fill(if active {
            p.accent_tint
        } else {
            p.bg_surface_elevated
        })
        .stroke(Stroke::new(
            1.0_f32,
            if active {
                p.border_focus
            } else {
                p.border_subtle
            },
        ))
        .rounding(Rounding::same(RADIUS_BTN)),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn origin_pill(ui: &mut egui::Ui, origin: &str, p: Palette) {
    let (bg, fg) = match origin {
        "Antigravity" => (p.accent_tint, p.accent_violet),
        "Claude" => (p.amber_tint, p.amber),
        "Gemini" => (p.accent_tint, p.accent_soft),
        _ => (p.bg_surface, p.text_muted),
    };
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(RADIUS_PILL))
        .inner_margin(Margin::symmetric(6.0, 1.0))
        .show(ui, |ui| {
            ui.label(RichText::new(origin).size(10.0).color(fg));
        });
}

fn status_badge(ui: &mut egui::Ui, text: &str, ok: bool, p: Palette) {
    let (bg, fg) = if ok {
        (p.green_tint, p.green)
    } else {
        (p.amber_tint, p.amber)
    };
    Frame::none()
        .fill(bg)
        .rounding(Rounding::same(RADIUS_PILL))
        .inner_margin(Margin::symmetric(7.0, 1.5))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(fg));
        });
}

fn draw_conn_test_state(
    ui: &mut egui::Ui,
    state: &ConnTestState,
    s: &crate::i18n::Strings,
    p: Palette,
) {
    match state {
        ConnTestState::Idle => {}
        ConnTestState::Testing => {
            ui.label(
                RichText::new(s.login_testing)
                    .size(11.5)
                    .color(p.accent_soft),
            );
        }
        ConnTestState::Ok(detail) => {
            ui.label(
                RichText::new(format!("{} · {detail}", s.login_ok))
                    .size(11.5)
                    .color(p.green),
            );
        }
        ConnTestState::Failed(detail) => {
            ui.label(
                RichText::new(format!("{} · {detail}", s.login_failed))
                    .size(11.5)
                    .color(p.red),
            );
        }
    }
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
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::symmetric(8.0, 5.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| match item {
                PopupItem::File(path) => {
                    paint_inline_icon(ui, Icon::Folder, 13.0, p.text_muted);
                    ui.label(
                        RichText::new(path)
                            .monospace()
                            .size(12.0)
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
                            .size(12.0)
                            .color(p.accent_soft),
                    );
                    origin_pill(ui, origin, p);
                    if !desc.is_empty() {
                        ui.label(RichText::new(desc).size(11.5).color(p.text_secondary));
                    }
                }
                PopupItem::Special(tag, desc) | PopupItem::Slash(tag, desc) => {
                    ui.label(
                        RichText::new(*tag)
                            .monospace()
                            .strong()
                            .size(12.0)
                            .color(p.accent_soft),
                    );
                    ui.label(RichText::new(*desc).size(11.5).color(p.text_secondary));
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
        .stroke(Stroke::new(
            1.0_f32,
            if selected {
                p.border_focus
            } else {
                p.border_subtle
            },
        ))
        .rounding(Rounding::same(RADIUS_BTN))
        .inner_margin(Margin::symmetric(10.0, 7.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(12.0)
                    .strong()
                    .color(p.text_primary),
            );
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(11.0).color(p.text_secondary));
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
    mode: ThemeMode,
    label: &str,
    active: bool,
    p: Palette,
) -> egui::Response {
    let preview = theme::palette(mode);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 72.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().rect(
        rect,
        Rounding::same(10.0),
        preview.bg_canvas,
        Stroke::new(
            if active { 1.8_f32 } else { 1.0_f32 },
            if active {
                p.border_focus
            } else {
                p.border_default
            },
        ),
    );
    // Mini theme mockup lines inside card
    let mini_surface = Rect::from_min_size(
        Pos2::new(rect.left() + 10.0, rect.top() + 10.0),
        Vec2::new(rect.width() - 20.0, 26.0),
    );
    ui.painter().rect(
        mini_surface,
        Rounding::same(5.0),
        preview.bg_surface,
        Stroke::new(1.0_f32, preview.border_subtle),
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(mini_surface.left() + 8.0, mini_surface.top() + 7.0),
            Vec2::new(mini_surface.width() * 0.45, 4.0),
        ),
        Rounding::same(2.0),
        preview.text_primary,
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(mini_surface.left() + 8.0, mini_surface.top() + 15.0),
            Vec2::new(mini_surface.width() * 0.28, 4.0),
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
        Pos2::new(rect.left() + 12.0, rect.bottom() - 22.0),
        Vec2::splat(13.0),
    );
    icons::paint_icon(ui.painter(), icon_r, icon, preview.text_primary);
    ui.painter().text(
        Pos2::new(icon_r.right() + 6.0, icon_r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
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
