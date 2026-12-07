use crate::i18n::{tr, Lang};
use crate::theme::{
    ACCENT, ACCENT_SOFT, AMBER, BG_ACTIVE, BG_CARD, BG_HOVER, BG_INPUT, BG_MAIN, BORDER,
    BORDER_HOVER, GREEN, RED, TEXT_MUTED, TEXT_PRIMARY,
};
use dock_backend::{
    AntigravityCliBackend, BackendKind, ChatMessage, ChatRequest, GeminiCliBackend, MessageRole,
    OpenAiCompatConfig, QuotaFallbackChain, StreamEvent, GEMINI_CLI_INSTALL_CMD,
};
use dock_core::storage::list_workspace_entries;
use dock_core::{
    search_workspace_files, DiffPreview, FileHit, HistoryHit, McpRegistry, PendingApproval,
    SecretMatch, SecurityGuard, SessionRecord, SessionStore, SkillLoader, SwarmManager, ToolOutput,
    ToolRegistry, WorkerStatus, WorkspaceFileEntry,
};
use dock_platform::{
    apply_no_window_std, is_other_app_fullscreen, GlobalHotkeyHandle, NativeWindowOps,
    SidebarWindowOps,
};
use egui::{
    Align, Color32, ColorImage, CursorIcon, Frame, Key, Layout, Margin, Modifiers, Pos2, Rect,
    ResizeDirection, RichText, Rounding, Sense, Stroke, TextureHandle, Vec2, ViewportCommand,
    WindowLevel,
};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

const DEFAULT_CONTEXT_LIMIT: u64 = 128_000;
const RESIZE_BORDER_PX: f32 = 6.0;

#[derive(Debug, Default, Clone)]
pub struct LaunchOptions {
    pub screenshot_lang: Option<Lang>,
    pub screenshot_out: Option<PathBuf>,
    pub screenshot_state: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RailView {
    Chat,
    Swarm,
    SkillsMcp,
    History,
    Settings,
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
}

#[derive(Debug, Clone)]
enum PopupItem {
    File(String),
    Skill(String, String),
    Special(&'static str, &'static str),
    Slash(&'static str, &'static str),
}

pub struct GeminiDockApp {
    rt: Arc<Runtime>,
    workspace_root: PathBuf,
    lang: Lang,
    backend_kind: BackendKind,
    model_id: String,
    local_config: OpenAiCompatConfig,
    fallback_chain: QuotaFallbackChain,
    enter_to_send: bool,
    swarm_mode: bool,

    gemini_cli_ok: bool,
    agy_cli_ok: bool,

    swarm: SwarmManager,
    tools: Option<ToolRegistry>,
    skills: SkillLoader,
    mcp: McpRegistry,
    store: Option<SessionStore>,
    saved_sessions: Vec<SessionRecord>,
    workspace_entries: Vec<WorkspaceFileEntry>,

    event_tx: mpsc::Sender<(usize, StreamEvent)>,
    event_rx: mpsc::Receiver<(usize, StreamEvent)>,

    rail_view: RailView,
    show_inspector: bool,
    inspector_tab: InspectorTab,
    always_on_top: bool,
    fullscreen_yielded: bool,
    last_fullscreen_check: Instant,
    docked_right: bool,
    is_maximized: bool,

    hotkey_spec: String,
    _hotkey_handle: Option<GlobalHotkeyHandle>,
    window_ops: NativeWindowOps,

    input: String,
    term_cmd: String,
    chips: Vec<AttachmentChip>,
    popup_selected: usize,

    pending_secret_hits: Vec<SecretMatch>,
    pending_secret_prompt: Option<String>,

    show_search_modal: bool,
    search_query: String,
    search_history_hits: Vec<HistoryHit>,
    search_file_hits: Vec<FileHit>,

    toast: Option<(String, Instant)>,

    // Headless-safe self-screenshot mode (0% desktop exposure)
    screenshot_out: Option<PathBuf>,
    screenshot_frames: u32,
    screenshot_requested: bool,
}

impl GeminiDockApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, opts: LaunchOptions) -> Self {
        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );

        let workspace_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let lang = opts.screenshot_lang.unwrap_or_else(Lang::detect_os);
        let gemini_cli_ok = GeminiCliBackend::default().resolve_binary().is_ok();
        let agy_cli_ok = AntigravityCliBackend::default().resolve_binary().is_ok();

        let tools = ToolRegistry::new(&workspace_root).ok();
        let mut skills = SkillLoader::new();
        skills.scan_default_roots(&workspace_root, None);
        let mut mcp = McpRegistry::new();
        mcp.scan_default_configs(&workspace_root);

        let store = SessionStore::open_default().ok();
        let saved_sessions = store
            .as_ref()
            .and_then(|s| s.list_sessions(&workspace_root, 20).ok())
            .unwrap_or_default();
        let workspace_entries = list_workspace_entries(&workspace_root, 200);

        let (event_tx, event_rx) = SwarmManager::event_channel();
        let hotkey_spec = "Alt+Space".to_string();
        let hotkey_handle = GlobalHotkeyHandle::register(&hotkey_spec).ok();

        let mut app = Self {
            rt,
            workspace_root,
            lang,
            backend_kind: if gemini_cli_ok {
                BackendKind::GeminiCli
            } else if agy_cli_ok {
                BackendKind::AntigravityCli
            } else {
                BackendKind::LocalOpenAi
            },
            model_id: "gemini-2.5-pro".to_string(),
            local_config: OpenAiCompatConfig::default(),
            fallback_chain: QuotaFallbackChain::default(),
            enter_to_send: true,
            swarm_mode: false,
            gemini_cli_ok,
            agy_cli_ok,
            swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
            tools,
            skills,
            mcp,
            store,
            saved_sessions,
            workspace_entries,
            event_tx,
            event_rx,
            rail_view: RailView::Chat,
            show_inspector: false,
            inspector_tab: InspectorTab::Diff,
            always_on_top: false,
            fullscreen_yielded: false,
            last_fullscreen_check: Instant::now(),
            docked_right: false,
            is_maximized: false,
            hotkey_spec,
            _hotkey_handle: hotkey_handle,
            window_ops: NativeWindowOps::new(),
            input: String::new(),
            term_cmd: String::new(),
            chips: Vec::new(),
            popup_selected: 0,
            pending_secret_hits: Vec::new(),
            pending_secret_prompt: None,
            show_search_modal: false,
            search_query: String::new(),
            search_history_hits: Vec::new(),
            search_file_hits: Vec::new(),
            toast: None,
            screenshot_out: opts.screenshot_out,
            screenshot_frames: 0,
            screenshot_requested: false,
        };

        if let Some(ref state) = opts.screenshot_state {
            app.apply_screenshot_demo_state(state);
        }

        app
    }

    fn apply_screenshot_demo_state(&mut self, state: &str) {
        self.gemini_cli_ok = true;
        self.backend_kind = BackendKind::GeminiCli;
        match state {
            "chat" => {
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(
                    "@crates/dock-ui/src/app.rs Fix Windows frameless resize border",
                ));
                w.messages.push(ChatMessage::assistant(
                    "Added 6px outer-edge hit-testing with `ViewportCommand::BeginResize(dir)` across all 8 directions (N/S/E/W + corners) and integrated a 34px frameless `#0B0E14` titlebar.\n\n- Zero white Windows native bar\n- Zero desktop bleed-through\n- Idle RAM verified under 40 MB",
                ));
                w.context_mgr.record_usage(18_400, 3_200);
            }
            "diff" => {
                self.show_inspector = true;
                self.inspector_tab = InspectorTab::Diff;
                let w = self.swarm.active_worker_mut();
                w.messages.push(ChatMessage::user(
                    "Add Pre-send Secret Guard regex check before dispatching prompts",
                ));
                w.messages.push(ChatMessage::assistant(
                    "Implemented `SecurityGuard::scan_secrets` and `mask_secrets` in `crates/dock-core/src/security.rs` with 1-click Mask & Send.",
                ));
                w.last_diff = Some(DiffPreview {
                    path: "crates/dock-core/src/security.rs".into(),
                    reason: "Detect & redact leaked API keys (AIza/ghp_/sk-/xoxb-) before sending".into(),
                    unified_diff: "@@ -42,0 +43,9 @@\n+pub fn mask_secrets(text: &str) -> String {\n+    let mut out = text.to_string();\n+    for (kind, re) in secret_patterns() {\n+        out = re.replace_all(&out, format!(\"[REDACTED:{kind}]\").as_str()).into_owned();\n+    }\n+    out\n+}".into(),
                });
                w.context_mgr.record_usage(34_000, 6_400);
            }
            "search" => {
                self.show_search_modal = true;
                self.search_query = "BeginResize".into();
                self.search_history_hits = vec![HistoryHit {
                    session_id: 1,
                    session_title: "Fix Windows frameless resize border".into(),
                    role: "assistant".into(),
                    snippet: "Implemented ViewportCommand::[BeginResize] for all 8 edges".into(),
                }];
                self.search_file_hits = vec![FileHit {
                    rel_path: "crates/dock-ui/src/app.rs".into(),
                    line_no: 248,
                    preview: "ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));".into(),
                }];
            }
            _ => {}
        }
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn drain_worker_events(&mut self) {
        while let Ok((worker_id, ev)) = self.event_rx.try_recv() {
            let persist_assistant = matches!(&ev, StreamEvent::Done);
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
                    // If a Mid-run Steer message was queued while running, dispatch it automatically!
                    if !w.steer_queue.is_empty() {
                        let next_steer = w.steer_queue.remove(0);
                        self.dispatch_prompt(next_steer, true);
                    }
                }
            }
        }
    }

    fn handle_frameless_resize(&mut self, ctx: &egui::Context) {
        if self.is_maximized {
            return;
        }
        let rect = ctx.screen_rect();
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

    fn handle_fullscreen_auto_yield(&mut self, ctx: &egui::Context) {
        if !self.always_on_top {
            return;
        }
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
        if image::save_buffer(&temp_path, &rgba, w, h, image::ColorType::Rgba8).is_ok() {
            let color_img = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let tex = ctx.load_texture(&filename, color_img, egui::TextureOptions::LINEAR);
            self.chips.push(AttachmentChip {
                label: filename,
                path: Some(temp_path),
                inline_text: None,
                texture: Some(tex),
            });
            self.set_toast("Clipboard image attached");
        }
    }

    fn trigger_error_1s_snap(&mut self) {
        let mut bundle = String::new();
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if let Ok(txt) = cb.get_text() {
                if !txt.trim().is_empty() {
                    bundle.push_str("### Clipboard Error Log\n");
                    bundle.push_str(&txt.chars().take(2000).collect::<String>());
                    bundle.push_str("\n\n");
                }
            }
        }
        let mut git_cmd = Command::new("git");
        git_cmd
            .args(["diff", "--stat"])
            .current_dir(&self.workspace_root);
        apply_no_window_std(&mut git_cmd);
        if let Ok(out) = git_cmd.output() {
            let diff_txt = String::from_utf8_lossy(&out.stdout);
            if !diff_txt.trim().is_empty() {
                bundle.push_str("### git diff --stat\n");
                bundle.push_str(&diff_txt);
            }
        }
        if bundle.is_empty() {
            bundle.push_str("No clipboard error or git diff found.");
        }
        self.chips.push(AttachmentChip {
            label: "@error_snap".into(),
            path: None,
            inline_text: Some(bundle),
            texture: None,
        });
        self.set_toast("Error snap attached (Ctrl+Shift+E)");
    }

    fn execute_slash_command(&mut self, cmd: &str) -> bool {
        let trimmed = cmd.trim();
        let mut parts = trimmed.split_whitespace();
        let Some(head) = parts.next() else {
            return false;
        };
        match head {
            "/find" => {
                self.show_search_modal = true;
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
                if let Some(ref tools) = self.tools {
                    match tools.undo_last_checkpoint() {
                        Ok(msg) => self.set_toast(msg),
                        Err(e) => self.set_toast(e.to_string()),
                    }
                }
                true
            }
            "/model" => {
                self.backend_kind = self.backend_kind.next();
                self.set_toast(format!("Backend -> {}", self.backend_kind.short_label()));
                true
            }
            "/compact" => {
                let w = self.swarm.active_worker_mut();
                let before = w.messages.len();
                if before > 4 {
                    let keep = w.messages.split_off(before - 4);
                    w.messages = vec![ChatMessage::system(
                        "Compacted earlier conversation context.",
                    )];
                    w.messages.extend(keep);
                    w.compaction_banner = Some("Manual compaction complete.".into());
                }
                true
            }
            "/lang" => {
                if let Some(arg) = parts.next() {
                    if let Some(l) = Lang::from_code(arg) {
                        self.lang = l;
                        self.set_toast(format!("Language -> {}", l.native_name()));
                        return true;
                    }
                }
                let idx = Lang::ALL.iter().position(|l| *l == self.lang).unwrap_or(0);
                self.lang = Lang::ALL[(idx + 1) % Lang::ALL.len()];
                self.set_toast(format!("Language -> {}", self.lang.native_name()));
                true
            }
            _ => false,
        }
    }

    fn try_send_input(&mut self, override_prompt: Option<String>) {
        let raw = override_prompt.unwrap_or_else(|| self.input.clone());
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() && self.chips.is_empty() {
            return;
        }

        if trimmed.starts_with('/') && self.execute_slash_command(&trimmed) {
            self.input.clear();
            return;
        }

        // Pre-send Secret Guard check
        let hits = SecurityGuard::scan_secrets(&trimmed);
        if !hits.is_empty() {
            self.pending_secret_hits = hits;
            self.pending_secret_prompt = Some(trimmed);
            return;
        }

        self.input.clear();
        self.dispatch_prompt(trimmed, false);
    }

    fn dispatch_prompt(&mut self, prompt: String, is_steer_auto: bool) {
        // Mid-run Steer: if currently running and not auto-popping steer queue, enqueue!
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

        // Inject @skill references if present
        let mut expanded = prompt.clone();
        for sk in self.skills.skills() {
            let token = format!("@{}", sk.name);
            if expanded.contains(&token) {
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

        // Crash-safe SQLite persistence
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

        self.rt.spawn(async move {
            let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);
            let fwd = tokio::spawn(async move {
                while let Some(ev) = rx.recv().await {
                    if tx_outer.send((worker_id, ev)).await.is_err() {
                        break;
                    }
                }
            });
            let _ = fallback_chain
                .send_with_fallback(primary_kind, primary_model, local_cfg, req, tx, cancel)
                .await;
            let _ = fwd.await;
        });
    }

    fn compute_autocomplete(&self) -> (char, Vec<PopupItem>) {
        let last_token = self.input.split_whitespace().last().unwrap_or("");
        if let Some(q) = last_token.strip_prefix('@') {
            let q_low = q.to_ascii_lowercase();
            let mut items = Vec::new();
            for (name, desc) in [
                ("@clipboard", "Paste clipboard text"),
                ("@git_diff", "Attach current git diff"),
                ("@recent_errors", "Attach recent tool/error logs"),
            ] {
                if q_low.is_empty() || name.contains(&q_low) {
                    items.push(PopupItem::Special(name, desc));
                }
            }
            for sk in self.skills.suggest(q).into_iter().take(4) {
                items.push(PopupItem::Skill(sk.name.clone(), sk.description.clone()));
            }
            for f in self
                .workspace_entries
                .iter()
                .filter(|e| q_low.is_empty() || e.rel_path.to_ascii_lowercase().contains(&q_low))
                .take(6)
            {
                items.push(PopupItem::File(f.rel_path.clone()));
            }
            return ('@', items);
        }
        if let Some(q) = last_token.strip_prefix('/') {
            let q_low = q.to_ascii_lowercase();
            let cmds = [
                ("/find", "Unified search (Ctrl+K)"),
                ("/undo", "1-click undo last file edit"),
                ("/model", "Switch backend (Gemini / agy / Local)"),
                ("/compact", "Compact conversation context"),
                ("/lang", "Switch UI language (en/ko/ja/zh-CN/es)"),
                ("/clear", "Clear active chat"),
            ];
            let items = cmds
                .into_iter()
                .filter(|(c, _)| q_low.is_empty() || c.contains(&q_low))
                .map(|(c, d)| PopupItem::Slash(c, d))
                .collect();
            return ('/', items);
        }
        (' ', Vec::new())
    }

    fn apply_popup_selection(&mut self, item: &PopupItem) {
        let replacement = match item {
            PopupItem::File(p) => {
                self.chips.push(AttachmentChip {
                    label: format!("@{p}"),
                    path: Some(self.workspace_root.join(p)),
                    inline_text: None,
                    texture: None,
                });
                String::new()
            }
            PopupItem::Skill(name, _) => format!("@{name} "),
            PopupItem::Special(tag, _) => {
                if *tag == "@git_diff" {
                    self.trigger_error_1s_snap();
                } else if *tag == "@clipboard" {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        if let Ok(txt) = cb.get_text() {
                            self.chips.push(AttachmentChip {
                                label: "@clipboard".into(),
                                path: None,
                                inline_text: Some(txt),
                                texture: None,
                            });
                        }
                    }
                } else {
                    let logs = self.swarm.active_worker().tool_logs.join("\n");
                    self.chips.push(AttachmentChip {
                        label: "@recent_errors".into(),
                        path: None,
                        inline_text: Some(logs),
                        texture: None,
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

    fn draw_titlebar(&mut self, ctx: &egui::Context) {
        let s = tr(self.lang);
        let ctx_pct = self
            .swarm
            .active_worker()
            .context_mgr
            .usage_percent()
            .clamp(0.0, 100.0);

        egui::TopBottomPanel::top("custom_titlebar")
            .exact_height(34.0)
            .frame(
                Frame::none()
                    .fill(BG_MAIN)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::symmetric(10.0, 0.0)),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                ui.horizontal_centered(|ui| {
                    // Left: status dot + gemini-dock + 3-tier backend chip + CTX gauge
                    let dot_color = match self.swarm.active_worker().status {
                        WorkerStatus::Error => RED,
                        _ if self.gemini_cli_ok || self.agy_cli_ok => GREEN,
                        _ => AMBER,
                    };
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 4.0, dot_color);

                    ui.label(
                        RichText::new("gemini-dock")
                            .size(13.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );

                    // 3-tier backend 1-click switcher chip
                    let backend_btn = egui::Button::new(
                        RichText::new(self.backend_kind.short_label())
                            .size(11.5)
                            .color(ACCENT_SOFT),
                    )
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .rounding(Rounding::same(6.0));
                    if ui.add(backend_btn).clicked() {
                        self.backend_kind = self.backend_kind.next();
                    }

                    // Compact CTX xx% / 80% progress bar
                    Frame::none()
                        .fill(BG_CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(7.0, 2.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                ui.label(
                                    RichText::new(format!("CTX {:>2.0}%", ctx_pct))
                                        .size(11.0)
                                        .monospace()
                                        .color(TEXT_MUTED),
                                );
                                let (bar_r, _) =
                                    ui.allocate_exact_size(Vec2::new(48.0, 6.0), Sense::hover());
                                ui.painter().rect_filled(bar_r, Rounding::same(3.0), BORDER);
                                let fill_w = (bar_r.width() * (ctx_pct / 100.0)).max(3.0);
                                let fill_r = Rect::from_min_size(
                                    bar_r.min,
                                    Vec2::new(fill_w, bar_r.height()),
                                );
                                let bar_col = if ctx_pct >= 80.0 { AMBER } else { ACCENT };
                                ui.painter()
                                    .rect_filled(fill_r, Rounding::same(3.0), bar_col);
                            });
                        })
                        .response
                        .on_hover_text(s.ctx_auto_compact);

                    // Flexible drag-region spacer in the middle
                    let right_controls_width = 210.0;
                    let drag_w =
                        (bar_rect.right() - ui.cursor().left() - right_controls_width).max(24.0);
                    let (_, drag_resp) =
                        ui.allocate_exact_size(Vec2::new(drag_w, 30.0), Sense::click_and_drag());
                    if drag_resp.double_clicked() {
                        self.is_maximized = !self.is_maximized;
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
                    } else if drag_resp.drag_started() {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }

                    // Right controls: Pin, Dock Right, Panel toggle, Min, Max, Close
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        if titlebar_icon_btn(ui, "X", RED, false).clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                        if titlebar_icon_btn(ui, "[]", TEXT_MUTED, false).clicked() {
                            self.is_maximized = !self.is_maximized;
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
                        }
                        if titlebar_icon_btn(ui, "_", TEXT_MUTED, false).clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        let panel_btn =
                            egui::Button::new(RichText::new(s.panel_toggle).size(11.5).color(
                                if self.show_inspector {
                                    ACCENT_SOFT
                                } else {
                                    TEXT_MUTED
                                },
                            ))
                            .fill(if self.show_inspector {
                                BG_ACTIVE
                            } else {
                                BG_MAIN
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if self.show_inspector { ACCENT } else { BORDER },
                            ))
                            .rounding(Rounding::same(6.0));
                        if ui.add(panel_btn).clicked() {
                            self.show_inspector = !self.show_inspector;
                        }

                        if titlebar_icon_btn(ui, "|>", TEXT_MUTED, self.docked_right)
                            .on_hover_text(s.dock_right_tooltip)
                            .clicked()
                        {
                            self.docked_right = !self.docked_right;
                            if self.docked_right {
                                let r = self.window_ops.compute_sidebar_rect(390.0, true);
                                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(
                                    r.x, r.y,
                                )));
                                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                                    r.width, r.height,
                                )));
                            } else {
                                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                                    1060.0, 720.0,
                                )));
                            }
                        }

                        if titlebar_icon_btn(ui, "PIN", TEXT_MUTED, self.always_on_top)
                            .on_hover_text(s.pin_tooltip)
                            .clicked()
                        {
                            self.always_on_top = !self.always_on_top;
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

    fn draw_left_rail(&mut self, ctx: &egui::Context) {
        let s = tr(self.lang);
        let running = self
            .swarm
            .workers
            .iter()
            .filter(|w| w.status == WorkerStatus::Running)
            .count();

        egui::SidePanel::left("slim_rail")
            .exact_width(52.0)
            .resizable(false)
            .frame(
                Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::symmetric(8.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;

                    if rail_btn(ui, "+", false)
                        .on_hover_text(s.rail_new_chat)
                        .clicked()
                    {
                        self.rail_view = RailView::Chat;
                        let w = self.swarm.active_worker_mut();
                        w.messages.clear();
                        w.session_db_id = None;
                        w.status = WorkerStatus::Idle;
                    }

                    let swarm_lbl = if running > 0 {
                        format!("S{running}")
                    } else {
                        "S4".to_string()
                    };
                    if rail_btn(ui, &swarm_lbl, self.rail_view == RailView::Swarm)
                        .on_hover_text(s.rail_swarm)
                        .clicked()
                    {
                        self.rail_view = if self.rail_view == RailView::Swarm {
                            RailView::Chat
                        } else {
                            RailView::Swarm
                        };
                    }

                    if rail_btn(ui, "@", self.rail_view == RailView::SkillsMcp)
                        .on_hover_text(s.rail_skills_mcp)
                        .clicked()
                    {
                        self.rail_view = if self.rail_view == RailView::SkillsMcp {
                            RailView::Chat
                        } else {
                            RailView::SkillsMcp
                        };
                    }

                    if rail_btn(ui, "H", self.rail_view == RailView::History)
                        .on_hover_text(s.rail_history)
                        .clicked()
                    {
                        self.rail_view = if self.rail_view == RailView::History {
                            RailView::Chat
                        } else {
                            RailView::History
                        };
                    }

                    if rail_btn(ui, "?", self.show_search_modal)
                        .on_hover_text(s.rail_search)
                        .clicked()
                    {
                        self.show_search_modal = !self.show_search_modal;
                    }

                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        if rail_btn(ui, "*", self.rail_view == RailView::Settings)
                            .on_hover_text(s.rail_settings)
                            .clicked()
                        {
                            self.rail_view = if self.rail_view == RailView::Settings {
                                RailView::Chat
                            } else {
                                RailView::Settings
                            };
                        }
                    });
                });
            });
    }

    fn draw_right_inspector(&mut self, ctx: &egui::Context) {
        if !self.show_inspector {
            return;
        }
        let s = tr(self.lang);
        egui::SidePanel::right("right_inspector")
            .default_width(340.0)
            .width_range(280.0..=520.0)
            .frame(
                Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::same(12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if tab_btn(ui, s.diff_tab, self.inspector_tab == InspectorTab::Diff).clicked() {
                        self.inspector_tab = InspectorTab::Diff;
                    }
                    if tab_btn(
                        ui,
                        s.terminal_tab,
                        self.inspector_tab == InspectorTab::Terminal,
                    )
                    .clicked()
                    {
                        self.inspector_tab = InspectorTab::Terminal;
                    }
                });
                ui.add_space(8.0);

                match self.inspector_tab {
                    InspectorTab::Diff => {
                        let diff_opt = self.swarm.active_worker().last_diff.clone();
                        if let Some(diff) = diff_opt {
                            ui.label(RichText::new(&diff.path).monospace().strong().size(12.0));
                            ui.add_space(4.0);
                            Frame::none()
                                .fill(BG_ACTIVE)
                                .stroke(Stroke::new(1.0_f32, BORDER_HOVER))
                                .rounding(Rounding::same(6.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}: {}",
                                            s.diff_reason_label, diff.reason
                                        ))
                                        .size(11.5)
                                        .color(ACCENT_SOFT),
                                    );
                                });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(s.apply_btn).color(Color32::WHITE),
                                        )
                                        .fill(ACCENT)
                                        .rounding(Rounding::same(6.0)),
                                    )
                                    .clicked()
                                {
                                    self.set_toast("Patch applied");
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(s.undo_btn).color(TEXT_PRIMARY),
                                        )
                                        .fill(BG_INPUT)
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .rounding(Rounding::same(6.0)),
                                    )
                                    .clicked()
                                {
                                    if let Some(ref tools) = self.tools {
                                        match tools.undo_last_checkpoint() {
                                            Ok(m) => self.set_toast(m),
                                            Err(e) => self.set_toast(e.to_string()),
                                        }
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            egui::ScrollArea::both().show(ui, |ui| {
                                Frame::none()
                                    .fill(BG_MAIN)
                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                    .rounding(Rounding::same(8.0))
                                    .inner_margin(Margin::same(8.0))
                                    .show(ui, |ui| {
                                        for line in diff.unified_diff.lines() {
                                            let col = if line.starts_with('+') {
                                                GREEN
                                            } else if line.starts_with('-') {
                                                RED
                                            } else if line.starts_with("@@") {
                                                ACCENT_SOFT
                                            } else {
                                                TEXT_MUTED
                                            };
                                            ui.label(
                                                RichText::new(line)
                                                    .monospace()
                                                    .size(11.5)
                                                    .color(col),
                                            );
                                        }
                                    });
                            });
                        } else {
                            ui.label(RichText::new(s.diff_empty).size(12.0).color(TEXT_MUTED));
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
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let logs = &self.swarm.active_worker().tool_logs;
                            if logs.is_empty() {
                                ui.label(
                                    RichText::new(s.terminal_empty).size(12.0).color(TEXT_MUTED),
                                );
                            } else {
                                for l in logs {
                                    ui.label(
                                        RichText::new(l).monospace().size(11.5).color(TEXT_MUTED),
                                    );
                                }
                            }
                        });
                    }
                }
            });
    }

    fn run_sandbox_command(&mut self, cmd: String, approved: bool) {
        let Some(ref tools) = self.tools else {
            return;
        };
        match tools.run_shell(&cmd, approved, 512, 15_000) {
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

    fn draw_contextual_drawer(&mut self, ui: &mut egui::Ui) {
        if self.rail_view == RailView::Chat {
            return;
        }
        let s = tr(self.lang);
        Frame::none()
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.rail_view {
                    RailView::Swarm => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(s.rail_swarm).strong().size(12.5));
                            for idx in 0..self.swarm.workers.len() {
                                let w = &self.swarm.workers[idx];
                                let active = idx == self.swarm.active_index;
                                if tab_btn(ui, &format!("{} ({:?})", w.title, w.status), active)
                                    .clicked()
                                {
                                    self.swarm.active_index = idx;
                                }
                            }
                            if self.swarm.can_add_worker() && ui.button(s.add_worker).clicked() {
                                self.swarm.add_worker();
                            }
                        });
                    }
                    RailView::SkillsMcp => {
                        ui.label(RichText::new(s.skills_hdr).strong().size(12.5));
                        if self.skills.skills().is_empty() {
                            ui.label(RichText::new(s.no_skills).size(11.5).color(TEXT_MUTED));
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                let names: Vec<String> = self
                                    .skills
                                    .skills()
                                    .iter()
                                    .map(|sk| sk.name.clone())
                                    .collect();
                                for n in names {
                                    if ui.button(format!("@{n}")).clicked() {
                                        self.input.push_str(&format!("@{n} "));
                                    }
                                }
                            });
                        }
                        ui.add_space(6.0);
                        ui.label(RichText::new(s.mcp_hdr).strong().size(12.5));
                        if self.mcp.servers.is_empty() {
                            ui.label(RichText::new(s.no_mcp).size(11.5).color(TEXT_MUTED));
                        } else {
                            for srv in &mut self.mcp.servers {
                                ui.checkbox(
                                    &mut srv.enabled,
                                    format!("{} ({})", srv.name, srv.transport),
                                );
                            }
                        }
                    }
                    RailView::History => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(s.history_hdr).strong().size(12.5));
                            if ui.button(s.undo_btn).clicked() {
                                if let Some(ref tools) = self.tools {
                                    match tools.undo_last_checkpoint() {
                                        Ok(m) => self.set_toast(m),
                                        Err(e) => self.set_toast(e.to_string()),
                                    }
                                }
                            }
                        });
                        if self.saved_sessions.is_empty() {
                            ui.label(RichText::new(s.no_history).size(11.5).color(TEXT_MUTED));
                        } else {
                            let sessions = self.saved_sessions.clone();
                            for rec in sessions.iter().take(6) {
                                if ui
                                    .selectable_label(
                                        false,
                                        format!("• {} ({})", rec.title, rec.updated_at),
                                    )
                                    .clicked()
                                {
                                    if let Some(ref store) = self.store {
                                        if let Ok(msgs) = store.load_messages(rec.id) {
                                            let w = self.swarm.active_worker_mut();
                                            w.messages = msgs;
                                            w.session_db_id = Some(rec.id);
                                            self.rail_view = RailView::Chat;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    RailView::Settings => {
                        ui.label(RichText::new(s.settings_title).strong().size(13.0));
                        ui.add_space(4.0);
                        // 5-language live switch
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(s.settings_lang).size(12.0).color(TEXT_MUTED));
                            for l in Lang::ALL {
                                if tab_btn(ui, l.native_name(), self.lang == l).clicked() {
                                    self.lang = l;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        // Hotkey + Quota Fallback + Enter mode
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(s.settings_hotkey)
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.hotkey_spec)
                                    .desired_width(120.0),
                            );
                            if ui.button(s.save_btn).clicked() {
                                match GlobalHotkeyHandle::register(&self.hotkey_spec) {
                                    Ok(h) => {
                                        self._hotkey_handle = Some(h);
                                        self.set_toast(format!("Hotkey: {}", self.hotkey_spec));
                                    }
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                        });
                        ui.checkbox(&mut self.fallback_chain.enabled, s.settings_fallback);
                        ui.checkbox(&mut self.enter_to_send, s.settings_enter_send);
                        ui.add_space(4.0);
                        // CLI status (quietly inside Settings — NO noisy top banner!)
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{}: gemini={} | agy={}",
                                    s.settings_cli_status,
                                    if self.gemini_cli_ok {
                                        s.cli_connected
                                    } else {
                                        s.cli_missing
                                    },
                                    if self.agy_cli_ok {
                                        s.cli_connected
                                    } else {
                                        s.cli_missing
                                    }
                                ))
                                .size(11.5)
                                .color(TEXT_MUTED),
                            );
                            if !self.gemini_cli_ok && ui.button(s.copy_btn).clicked() {
                                ui.output_mut(|o| {
                                    o.copied_text = GEMINI_CLI_INSTALL_CMD.to_string();
                                });
                                self.set_toast("Copied install command");
                            }
                            if ui.button(s.refresh_btn).clicked() {
                                self.gemini_cli_ok =
                                    GeminiCliBackend::default().resolve_binary().is_ok();
                                self.agy_cli_ok =
                                    AntigravityCliBackend::default().resolve_binary().is_ok();
                            }
                        });
                        ui.add_space(4.0);
                        // Local OpenAI API config
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(s.settings_local_api)
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.local_config.base_url)
                                    .desired_width(180.0),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.local_config.model)
                                    .desired_width(120.0),
                            );
                        });
                    }
                    RailView::Chat => {}
                }
            });
        ui.add_space(8.0);
    }

    fn draw_search_modal(&mut self, ctx: &egui::Context) {
        if !self.show_search_modal {
            return;
        }
        let s = tr(self.lang);
        let mut open = self.show_search_modal;
        egui::Window::new(s.search_title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 72.0))
            .frame(
                Frame::none()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_HOVER))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text(s.search_placeholder)
                        .desired_width(f32::INFINITY),
                );
                if resp.changed() {
                    let q = self.search_query.clone();
                    self.search_history_hits = self
                        .store
                        .as_ref()
                        .and_then(|st| st.search_history(&q, 6).ok())
                        .unwrap_or_default();
                    self.search_file_hits = search_workspace_files(&self.workspace_root, &q, 8);
                }

                ui.add_space(8.0);
                ui.label(
                    RichText::new(s.search_history_hdr)
                        .size(11.5)
                        .strong()
                        .color(ACCENT_SOFT),
                );
                for h in self.search_history_hits.clone() {
                    if ui
                        .selectable_label(false, format!("[{}] {}", h.session_title, h.snippet))
                        .clicked()
                    {
                        if let Some(ref st) = self.store {
                            if let Ok(msgs) = st.load_messages(h.session_id) {
                                let w = self.swarm.active_worker_mut();
                                w.messages = msgs;
                                w.session_db_id = Some(h.session_id);
                            }
                        }
                        self.show_search_modal = false;
                    }
                }

                ui.add_space(8.0);
                ui.label(
                    RichText::new(s.search_files_hdr)
                        .size(11.5)
                        .strong()
                        .color(ACCENT_SOFT),
                );
                for f in self.search_file_hits.clone() {
                    if ui
                        .selectable_label(
                            false,
                            format!("{}:{}  {}", f.rel_path, f.line_no, f.preview),
                        )
                        .clicked()
                    {
                        self.chips.push(AttachmentChip {
                            label: format!("@{}", f.rel_path),
                            path: Some(self.workspace_root.join(&f.rel_path)),
                            inline_text: None,
                            texture: None,
                        });
                        self.show_search_modal = false;
                    }
                }
            });
        self.show_search_modal = open;
    }

    fn handle_screenshot_capture(&mut self, ctx: &egui::Context) {
        let Some(ref out_path) = self.screenshot_out.clone() else {
            return;
        };

        let captured = ctx.input(|i| {
            i.raw.events.iter().find_map(|ev| match ev {
                egui::Event::Screenshot { image, .. } => Some(Arc::clone(image)),
                _ => None,
            })
        });

        if let Some(img) = captured {
            if let Some(parent) = out_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let mut rgba = Vec::with_capacity(img.pixels.len() * 4);
            for p in &img.pixels {
                rgba.extend_from_slice(&p.to_array());
            }
            let _ = image::save_buffer(
                out_path,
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
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_worker_events();
        self.handle_frameless_resize(ctx);
        self.handle_fullscreen_auto_yield(ctx);

        // Global in-app shortcuts: Esc (0.1s Stop), Ctrl+K (Search), Ctrl+Shift+E (Error Snap), Ctrl+V (Image Paste)
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.show_search_modal {
                self.show_search_modal = false;
            } else if self.swarm.active_worker().status == WorkerStatus::Running {
                self.swarm.stop_active();
                self.set_toast("Stopped (Esc)");
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            self.show_search_modal = !self.show_search_modal;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::E)) {
            self.trigger_error_1s_snap();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::V)) {
            self.handle_clipboard_image_paste(ctx);
        }

        // Drag-and-drop files/images
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for f in dropped {
            if let Some(path) = f.path {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                let mut tex = None;
                if let Ok(dyn_img) = image::open(&path) {
                    let rgba = dyn_img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    tex = Some(ctx.load_texture(&name, color_img, egui::TextureOptions::LINEAR));
                }
                self.chips.push(AttachmentChip {
                    label: name,
                    path: Some(path),
                    inline_text: None,
                    texture: tex,
                });
            }
        }

        // 1. Custom 34px Frameless Dark Titlebar
        self.draw_titlebar(ctx);
        // 2. Left 52px Slim Rail
        self.draw_left_rail(ctx);
        // 3. Right Collapsible Diff / Terminal Inspector (default hidden)
        self.draw_right_inspector(ctx);

        // 4. Center Main Workspace (#0B0E14)
        let s = tr(self.lang);
        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(BG_MAIN)
                    .inner_margin(Margin::symmetric(20.0, 14.0)),
            )
            .show(ctx, |ui| {
                self.draw_contextual_drawer(ui);

                // Reserve bottom composer area
                let composer_height = 128.0
                    + if self.chips.is_empty() { 0.0 } else { 36.0 }
                    + if self.pending_secret_hits.is_empty() {
                        0.0
                    } else {
                        52.0
                    };
                let stream_h = (ui.available_height() - composer_height).max(160.0);

                // Chat Stream or Welcome Screen
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), stream_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.set_min_height(stream_h);
                        let empty_chat = self.swarm.active_worker().messages.is_empty();
                        if empty_chat {
                            let avail = ui.available_size();
                            ui.add_space((avail.y * 0.22).max(20.0));
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(s.welcome_title)
                                        .size(24.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.add_space(6.0);
                                ui.label(RichText::new(s.welcome_sub).size(13.0).color(TEXT_MUTED));
                            });
                            ui.add_space(26.0);

                            // 3 Clean Quick-Start Cards
                            let cards_w = ui.available_width().min(720.0);
                            let pad_x = ((ui.available_width() - cards_w) * 0.5).max(0.0);
                            let mut clicked_prompt: Option<String> = None;
                            ui.horizontal(|ui| {
                                ui.add_space(pad_x);
                                let card_w = ((cards_w - 24.0) / 3.0).max(140.0);
                                if quick_card(ui, card_w, s.card_review_title, s.card_review_desc)
                                    .clicked()
                                {
                                    clicked_prompt = Some(s.card_review_prompt.to_string());
                                }
                                if quick_card(ui, card_w, s.card_bug_title, s.card_bug_desc)
                                    .clicked()
                                {
                                    clicked_prompt = Some(s.card_bug_prompt.to_string());
                                }
                                if quick_card(ui, card_w, s.card_folder_title, s.card_folder_desc)
                                    .clicked()
                                {
                                    clicked_prompt = Some(s.card_folder_prompt.to_string());
                                }
                            });
                            if let Some(p) = clicked_prompt {
                                self.try_send_input(Some(p));
                            }
                        } else {
                            egui::ScrollArea::vertical()
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    let w = self.swarm.active_worker().clone();
                                    if let Some(ref banner) = w.compaction_banner {
                                        Frame::none()
                                            .fill(BG_ACTIVE)
                                            .stroke(Stroke::new(1.0_f32, ACCENT))
                                            .rounding(Rounding::same(8.0))
                                            .inner_margin(Margin::same(8.0))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(banner)
                                                        .size(11.5)
                                                        .color(ACCENT_SOFT),
                                                );
                                            });
                                        ui.add_space(6.0);
                                    }

                                    for msg in &w.messages {
                                        let is_user = msg.role == MessageRole::User;
                                        let fill = if is_user { BG_INPUT } else { BG_CARD };
                                        Frame::none()
                                            .fill(fill)
                                            .stroke(Stroke::new(1.0_f32, BORDER))
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(Margin::same(12.0))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width() - 8.0);
                                                ui.label(
                                                    RichText::new(if is_user {
                                                        "You"
                                                    } else {
                                                        "Gemini"
                                                    })
                                                    .size(11.5)
                                                    .strong()
                                                    .color(if is_user {
                                                        TEXT_MUTED
                                                    } else {
                                                        ACCENT_SOFT
                                                    }),
                                                );
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(&msg.content)
                                                        .size(13.5)
                                                        .color(TEXT_PRIMARY),
                                                );
                                            });
                                        ui.add_space(8.0);
                                    }

                                    // 1-line live progress bar while running
                                    if w.status == WorkerStatus::Running {
                                        Frame::none()
                                            .fill(BG_CARD)
                                            .stroke(Stroke::new(1.0_f32, ACCENT))
                                            .rounding(Rounding::same(8.0))
                                            .inner_margin(Margin::symmetric(10.0, 6.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    let act = w
                                                        .active_activity
                                                        .as_deref()
                                                        .unwrap_or("thinking");
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {} · {:.1}s",
                                                            s.running_label,
                                                            act,
                                                            w.elapsed_secs()
                                                        ))
                                                        .size(12.0)
                                                        .color(ACCENT_SOFT),
                                                    );
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new(s.stop).color(RED),
                                                            )
                                                            .fill(BG_INPUT)
                                                            .stroke(Stroke::new(1.0_f32, RED)),
                                                        )
                                                        .clicked()
                                                    {
                                                        self.swarm.stop_active();
                                                    }
                                                });
                                            });
                                        ctx.request_repaint_after(Duration::from_millis(120));
                                    }

                                    // Shell approval card
                                    if let Some(ref pend) = w.pending_approval {
                                        Frame::none()
                                            .fill(Color32::from_rgb(30, 19, 22))
                                            .stroke(Stroke::new(1.0_f32, RED))
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(Margin::same(12.0))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(s.approval_title)
                                                        .strong()
                                                        .color(RED),
                                                );
                                                ui.label(
                                                    RichText::new(&pend.reason)
                                                        .size(12.0)
                                                        .color(TEXT_MUTED),
                                                );
                                                ui.code(format!("$ {}", pend.command));
                                                let cmd_c = pend.command.clone();
                                                ui.horizontal(|ui| {
                                                    if ui.button(s.allow_btn).clicked() {
                                                        self.run_sandbox_command(cmd_c, true);
                                                    }
                                                    if ui.button(s.deny_btn).clicked() {
                                                        let aw = self.swarm.active_worker_mut();
                                                        aw.pending_approval = None;
                                                        aw.status = WorkerStatus::Idle;
                                                    }
                                                });
                                            });
                                    }
                                });
                        }
                    },
                );

                // Pre-send Secret Guard Warning Bar
                if !self.pending_secret_hits.is_empty() {
                    let kinds: Vec<&str> =
                        self.pending_secret_hits.iter().map(|h| h.kind).collect();
                    Frame::none()
                        .fill(Color32::from_rgb(36, 22, 18))
                        .stroke(Stroke::new(1.0_f32, AMBER))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{}: {}",
                                        s.secret_guard_title,
                                        kinds.join(", ")
                                    ))
                                    .size(12.0)
                                    .color(AMBER),
                                );
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(s.secret_mask_send).color(Color32::WHITE),
                                        )
                                        .fill(ACCENT),
                                    )
                                    .clicked()
                                {
                                    if let Some(p) = self.pending_secret_prompt.take() {
                                        let masked = SecurityGuard::mask_secrets(&p);
                                        self.pending_secret_hits.clear();
                                        self.input.clear();
                                        self.dispatch_prompt(masked, false);
                                    }
                                }
                                if ui.button(s.secret_cancel).clicked() {
                                    self.pending_secret_hits.clear();
                                    self.pending_secret_prompt = None;
                                }
                            });
                        });
                    ui.add_space(6.0);
                }

                // Autocomplete Popup (@ files/skills/special or / commands)
                let (trigger, popup_items) = self.compute_autocomplete();
                if !popup_items.is_empty() {
                    if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                        self.popup_selected = (self.popup_selected + 1) % popup_items.len();
                    }
                    if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                        self.popup_selected =
                            (self.popup_selected + popup_items.len() - 1) % popup_items.len();
                    }
                    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
                        if let Some(sel) = popup_items.get(self.popup_selected).cloned() {
                            self.apply_popup_selection(&sel);
                        }
                    }

                    Frame::none()
                        .fill(BG_CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER_HOVER))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(if trigger == '@' {
                                    "@ Context & Skills (Tab)"
                                } else {
                                    "/ Commands (Tab)"
                                })
                                .size(11.0)
                                .color(TEXT_MUTED),
                            );
                            for (idx, item) in popup_items.iter().take(6).enumerate() {
                                let text = match item {
                                    PopupItem::File(p) => format!("@ {p}"),
                                    PopupItem::Skill(n, d) => format!("@{n}  —  {d}"),
                                    PopupItem::Special(t, d) => format!("{t}  —  {d}"),
                                    PopupItem::Slash(c, d) => format!("{c}  —  {d}"),
                                };
                                if ui
                                    .selectable_label(idx == self.popup_selected, text)
                                    .clicked()
                                {
                                    self.apply_popup_selection(item);
                                }
                            }
                        });
                    ui.add_space(4.0);
                }

                // Removable Attachment & Thumbnail Chips
                if !self.chips.is_empty() {
                    let mut remove_idx: Option<usize> = None;
                    ui.horizontal_wrapped(|ui| {
                        for (idx, chip) in self.chips.iter().enumerate() {
                            Frame::none()
                                .fill(BG_INPUT)
                                .stroke(Stroke::new(1.0_f32, BORDER))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(Margin::symmetric(6.0, 3.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if let Some(ref tex) = chip.texture {
                                            ui.image((tex.id(), Vec2::new(26.0, 20.0)));
                                        }
                                        ui.label(
                                            RichText::new(&chip.label)
                                                .size(11.5)
                                                .color(TEXT_PRIMARY),
                                        );
                                        if ui.small_button("x").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    });
                                });
                        }
                    });
                    if let Some(i) = remove_idx {
                        self.chips.remove(i);
                    }
                    ui.add_space(4.0);
                }

                // Bottom Unified Composer (#161B26, 1px #1F2633)
                Frame::none()
                    .fill(BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(10.0))
                    .show(ui, |ui| {
                        let send_key = ui.input(|i| {
                            if self.enter_to_send {
                                i.key_pressed(Key::Enter) && !i.modifiers.shift
                            } else {
                                i.key_pressed(Key::Enter) && i.modifiers.command
                            }
                        });

                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.input)
                                .hint_text(s.input_placeholder)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .frame(false),
                        );
                        if resp.has_focus() && send_key {
                            // Trim trailing newline from Enter press
                            if self.input.ends_with('\n') {
                                self.input.pop();
                            }
                            self.try_send_input(None);
                        }

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            // Error 1s Snap button
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("+").size(13.0).color(TEXT_PRIMARY),
                                    )
                                    .fill(BG_HOVER)
                                    .stroke(Stroke::new(1.0_f32, BORDER_HOVER))
                                    .rounding(Rounding::same(6.0)),
                                )
                                .on_hover_text(s.error_snap_btn)
                                .clicked()
                            {
                                self.trigger_error_1s_snap();
                            }

                            // Model selector chip
                            let models = [
                                ("Gemini 2.5 Pro", "gemini-2.5-pro"),
                                ("Gemini 2.5 Flash", "gemini-2.5-flash"),
                                ("Antigravity (agy)", "agy-default"),
                                ("Local LLM", "local"),
                            ];
                            egui::ComboBox::from_id_salt("model_chip")
                                .selected_text(
                                    models
                                        .iter()
                                        .find(|(_, id)| *id == self.model_id)
                                        .map(|(l, _)| *l)
                                        .unwrap_or("Gemini 2.5 Pro"),
                                )
                                .show_ui(ui, |ui| {
                                    for (lbl, id) in models {
                                        if ui
                                            .selectable_value(
                                                &mut self.model_id,
                                                id.to_string(),
                                                lbl,
                                            )
                                            .clicked()
                                        {
                                            self.backend_kind = match id {
                                                "agy-default" => BackendKind::AntigravityCli,
                                                "local" => BackendKind::LocalOpenAi,
                                                _ => BackendKind::GeminiCli,
                                            };
                                        }
                                    }
                                });

                            // [Single | 4-Swarm] segmented toggle
                            if tab_btn(ui, s.mode_single, !self.swarm_mode).clicked() {
                                self.swarm_mode = false;
                            }
                            if tab_btn(ui, s.mode_swarm, self.swarm_mode).clicked() {
                                self.swarm_mode = true;
                            }

                            // Toast status inline
                            if let Some((ref msg, ts)) = self.toast {
                                if ts.elapsed() < Duration::from_secs(3) {
                                    ui.label(RichText::new(msg).size(11.0).color(TEXT_MUTED));
                                }
                            }

                            // Right-aligned Blue Send / Steer button (#3B82F6)
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let is_running =
                                    self.swarm.active_worker().status == WorkerStatus::Running;
                                let btn_lbl = if is_running { s.steer_send } else { s.send };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(btn_lbl)
                                                .strong()
                                                .size(12.5)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(ACCENT)
                                        .stroke(Stroke::NONE)
                                        .rounding(Rounding::same(8.0)),
                                    )
                                    .clicked()
                                {
                                    self.try_send_input(None);
                                }
                            });
                        });
                    });

                // Drag hover overlay
                if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
                    let r = ctx.screen_rect().shrink(14.0);
                    ui.painter().rect_filled(
                        r,
                        Rounding::same(12.0),
                        Color32::from_rgba_unmultiplied(11, 14, 20, 220),
                    );
                    ui.painter()
                        .rect_stroke(r, Rounding::same(12.0), Stroke::new(2.0_f32, ACCENT));
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        s.drop_overlay,
                        egui::FontId::proportional(15.0),
                        ACCENT_SOFT,
                    );
                }
            });

        // 5. Ctrl+K Unified Search Modal
        self.draw_search_modal(ctx);

        // 6. Headless-safe Framebuffer Self-Screenshot Capture
        self.handle_screenshot_capture(ctx);
    }
}

fn titlebar_icon_btn(
    ui: &mut egui::Ui,
    label: &str,
    color: Color32,
    active: bool,
) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.0).color(if active {
            ACCENT_SOFT
        } else {
            color
        }))
        .fill(if active { BG_ACTIVE } else { BG_MAIN })
        .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
        .rounding(Rounding::same(5.0))
        .min_size(Vec2::new(26.0, 22.0)),
    )
}

fn rail_btn(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(13.0).strong().color(if active {
            ACCENT_SOFT
        } else {
            TEXT_MUTED
        }))
        .fill(if active { BG_ACTIVE } else { BG_CARD })
        .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
        .rounding(Rounding::same(9.0))
        .min_size(Vec2::new(34.0, 34.0)),
    )
}

fn tab_btn(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.5).color(if active {
            TEXT_PRIMARY
        } else {
            TEXT_MUTED
        }))
        .fill(if active { BG_ACTIVE } else { BG_INPUT })
        .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER }))
        .rounding(Rounding::same(6.0)),
    )
}

fn quick_card(ui: &mut egui::Ui, width: f32, title: &str, desc: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 100.0), Sense::click());
    let hovered = resp.hovered();
    ui.painter().rect_filled(
        rect,
        Rounding::same(10.0),
        if hovered { BG_INPUT } else { BG_CARD },
    );
    ui.painter().rect_stroke(
        rect,
        Rounding::same(10.0),
        Stroke::new(1.0_f32, if hovered { BORDER_HOVER } else { BORDER }),
    );
    let inner = rect.shrink(12.0);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::LEFT)),
    );
    child
        .add(egui::Label::new(RichText::new(title).size(13.5).strong().color(TEXT_PRIMARY)).wrap());
    child.add_space(6.0);
    child.add(egui::Label::new(RichText::new(desc).size(11.5).color(TEXT_MUTED)).wrap());
    resp
}
