use crate::fonts::configure_korean_fonts;
use crate::markdown::render_rich_markdown;
use crate::theme::{apply_theme, Palette, ThemeMode};
use dock_backend::{
    BackendKind, ChatMessage, ChatRequest, GeminiCliBackend, MessageRole, ModelBackend,
    OpenAiCompatBackend, OpenAiCompatConfig, StreamEvent, GEMINI_CLI_INSTALL_CMD,
};
use dock_core::{
    AttachmentKind, AttachmentManager, SkillLoader, SwarmManager, ToolOutput, ToolRegistry,
    WorkerStatus,
};
use dock_platform::{GlobalHotkeyHandle, NativeWindowOps, SidebarWindowOps};
use eframe::egui;
use global_hotkey::GlobalHotKeyEvent;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

const DEFAULT_CONTEXT_LIMIT: u64 = 128_000;
const DOCK_SIDEBAR_WIDTH: f32 = 480.0;
const WORKSPACE_DEFAULT_SIZE: [f32; 2] = [1040.0, 740.0];

const MODEL_OPTIONS: &[(&str, &str)] = &[
    ("Gemini 2.5 Pro", "gemini-2.5-pro"),
    ("Gemini 2.5 Flash", "gemini-2.5-flash"),
    ("Gemini 2.0 Flash", "gemini-2.0-flash"),
    ("Local OpenAI API", "local"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RailTab {
    Chat,
    Swarm,
    Skills,
    Plugins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InspectorTab {
    Diff,
    Terminal,
    Plugins,
}

#[derive(Debug, Clone)]
struct PluginConnector {
    name: String,
    kind: String,
    enabled: bool,
    endpoint: String,
}

pub struct GeminiDockApp {
    rt: Arc<Runtime>,
    window_ops: NativeWindowOps,
    _hotkey: Option<GlobalHotkeyHandle>,
    hotkey_id: Option<u32>,

    workspace_root: PathBuf,
    backend_kind: BackendKind,
    selected_model_idx: usize,
    gemini_cli_available: bool,
    local_config: OpenAiCompatConfig,

    theme_mode: ThemeMode,
    palette: Palette,
    rail_tab: RailTab,
    inspector_tab: InspectorTab,
    show_inspector: bool,
    docked: bool,
    always_on_top: bool,
    borderless: bool,
    visible: bool,

    swarm: SwarmManager,
    tools: Option<ToolRegistry>,
    attachments: AttachmentManager,
    image_textures: HashMap<PathBuf, egui::TextureHandle>,
    skills: SkillLoader,
    selected_skill: Option<String>,
    plugins: Vec<PluginConnector>,

    input_text: String,
    terminal_cmd: String,
    status_toast: Option<String>,
    event_tx: mpsc::Sender<(usize, StreamEvent)>,
    event_rx: mpsc::Receiver<(usize, StreamEvent)>,
}

impl GeminiDockApp {
    pub fn new(cc: &eframe::CreationContext<'_>, rt: Arc<Runtime>) -> Self {
        configure_korean_fonts(&cc.egui_ctx);
        let theme_mode = ThemeMode::Dark;
        let palette = apply_theme(&cc.egui_ctx, theme_mode);

        let workspace_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let window_ops = NativeWindowOps::new();

        let hotkey = GlobalHotkeyHandle::register_default().ok();
        let hotkey_id = hotkey.as_ref().map(|h| h.hotkey_id());

        let gemini_cli_available = GeminiCliBackend::default().resolve_binary().is_ok();
        let tools = ToolRegistry::new(&workspace_root).ok();

        let mut skills = SkillLoader::new();
        skills.scan_default_roots(&workspace_root, None);

        let (event_tx, event_rx) = SwarmManager::event_channel();

        let plugins = vec![
            PluginConnector {
                name: "VS Code".into(),
                kind: "Editor Bridge".into(),
                enabled: true,
                endpoint: "code --reuse-window".into(),
            },
            PluginConnector {
                name: "Local Shell Sandbox".into(),
                kind: "OS Guard".into(),
                enabled: true,
                endpoint: "Win32 JobObject / Linux setpgid".into(),
            },
            PluginConnector {
                name: "Local OpenAI / Rust_NoHalf".into(),
                kind: "Model Server".into(),
                enabled: false,
                endpoint: "http://127.0.0.1:8080/v1".into(),
            },
            PluginConnector {
                name: "Browser / MCP Bridge".into(),
                kind: "MCP".into(),
                enabled: false,
                endpoint: "stdio://mcp-server".into(),
            },
        ];

        Self {
            rt,
            window_ops,
            _hotkey: hotkey,
            hotkey_id,
            workspace_root,
            backend_kind: BackendKind::GeminiCli,
            selected_model_idx: 0,
            gemini_cli_available,
            local_config: OpenAiCompatConfig::default(),
            theme_mode,
            palette,
            rail_tab: RailTab::Chat,
            inspector_tab: InspectorTab::Diff,
            show_inspector: true,
            docked: false,
            always_on_top: false,
            borderless: false,
            visible: true,
            swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
            tools,
            attachments: AttachmentManager::new(),
            image_textures: HashMap::new(),
            skills,
            selected_skill: None,
            plugins,
            input_text: String::new(),
            terminal_cmd: String::new(),
            status_toast: None,
            event_tx,
            event_rx,
        }
    }

    fn drain_events(&mut self) {
        while let Ok((worker_id, event)) = self.event_rx.try_recv() {
            if let Some(worker) = self.swarm.workers.get_mut(worker_id) {
                worker.apply_event(event);
            }
        }
    }

    fn poll_hotkey(&mut self, ctx: &egui::Context) {
        if let Some(target_id) = self.hotkey_id {
            while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
                if ev.id == target_id {
                    self.visible = !self.visible;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
                    if self.visible {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    }
                }
            }
        }
    }

    fn apply_viewport_layout(&self, ctx: &egui::Context) {
        if self.docked {
            let rect = self.window_ops.compute_sidebar_rect(DOCK_SIDEBAR_WIDTH, true);
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                rect.x, rect.y,
            )));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                rect.width,
                rect.height,
            )));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                WORKSPACE_DEFAULT_SIZE[0],
                WORKSPACE_DEFAULT_SIZE[1],
            )));
        }
        let level = if self.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
    }

    fn load_thumbnail_if_image(&mut self, ctx: &egui::Context, path: &Path) {
        if self.image_textures.contains_key(path) {
            return;
        }
        if let Ok(dyn_img) = image::open(path) {
            let thumb = dyn_img.thumbnail(420, 280).to_rgba8();
            let size = [thumb.width() as usize, thumb.height() as usize];
            let color_img = egui::ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
            let tex = ctx.load_texture(
                path.display().to_string(),
                color_img,
                egui::TextureOptions::LINEAR,
            );
            self.image_textures.insert(path.to_path_buf(), tex);
        }
    }

    fn attach_path(&mut self, ctx: &egui::Context, path: &Path) {
        match self.attachments.add_path(path) {
            Ok(att) => {
                if matches!(att.kind, AttachmentKind::Image { .. }) {
                    self.load_thumbnail_if_image(ctx, path);
                }
            }
            Err(e) => {
                self.status_toast = Some(format!("첨부 실패: {e}"));
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                self.attach_path(ctx, &path);
            }
        }
    }

    fn dispatch_user_message(&mut self, ctx: &egui::Context) {
        let trimmed = self.input_text.trim().to_string();
        if trimmed.is_empty() && self.attachments.is_empty() {
            return;
        }

        if let Some(cmd) = trimmed.strip_prefix("/run ") {
            self.input_text.clear();
            self.execute_shell_command(cmd.trim(), false);
            return;
        }

        let mut final_prompt = String::new();
        if !self.attachments.is_empty() {
            final_prompt.push_str(&self.attachments.build_prompt_context());
            final_prompt.push('\n');
        }
        if let Some(ref skill_name) = self.selected_skill {
            if let Some(injected) = self.skills.inject_skill(skill_name, &trimmed) {
                final_prompt.push_str(&injected);
            } else {
                final_prompt.push_str(&trimmed);
            }
        } else {
            final_prompt.push_str(&trimmed);
        }

        let worker_id = self.swarm.active_index;
        let worker = self.swarm.active_worker_mut();
        worker.reset_cancel();
        worker.status = WorkerStatus::Running;
        worker.messages.push(ChatMessage::user(final_prompt));

        let (_, model_id) = MODEL_OPTIONS[self.selected_model_idx];
        let is_local = model_id == "local";
        self.backend_kind = if is_local {
            BackendKind::LocalOpenAi
        } else {
            BackendKind::GeminiCli
        };

        let request = ChatRequest {
            messages: worker.messages.clone(),
            model: if is_local {
                Some(self.local_config.model.clone())
            } else {
                Some(model_id.to_string())
            },
            working_dir: Some(self.workspace_root.clone()),
            context_limit: worker.context_mgr.context_limit,
        };
        let cancel = Arc::clone(&worker.cancel_flag);

        self.input_text.clear();
        self.attachments.clear();

        let backend: Arc<dyn ModelBackend> = match self.backend_kind {
            BackendKind::GeminiCli => Arc::new(GeminiCliBackend::default()),
            BackendKind::LocalOpenAi => {
                Arc::new(OpenAiCompatBackend::new(self.local_config.clone()))
            }
        };

        let tx_outer = self.event_tx.clone();
        let egui_ctx = ctx.clone();

        self.rt.spawn(async move {
            let (tx_inner, mut rx_inner) = mpsc::channel::<StreamEvent>(64);
            let forward_ctx = egui_ctx.clone();
            let forward_tx = tx_outer.clone();

            let forwarder = tokio::spawn(async move {
                while let Some(ev) = rx_inner.recv().await {
                    let _ = forward_tx.send((worker_id, ev)).await;
                    forward_ctx.request_repaint();
                }
            });

            if let Err(err) = backend.send_message(request, tx_inner, cancel).await {
                let _ = tx_outer
                    .send((worker_id, StreamEvent::Error(err.to_string())))
                    .await;
                egui_ctx.request_repaint();
            }
            let _ = forwarder.await;
        });
    }

    fn execute_shell_command(&mut self, cmd: &str, approved: bool) {
        let Some(ref tools) = self.tools else {
            self.status_toast = Some("워크스페이스 도구 초기화 실패".to_string());
            return;
        };

        let worker = self.swarm.active_worker_mut();
        match tools.run_shell(cmd, approved, 512, 15_000) {
            Ok(ToolOutput::PendingApproval { command, reason }) => {
                worker.status = WorkerStatus::WaitingApproval;
                worker.pending_approval =
                    Some(dock_core::swarm::PendingApproval { command, reason });
            }
            Ok(ToolOutput::Text(output)) => {
                worker.pending_approval = None;
                worker.status = WorkerStatus::Done;
                worker.tool_logs.push(format!("$ {cmd}\n{output}"));
                self.inspector_tab = InspectorTab::Terminal;
            }
            Ok(ToolOutput::Patch(patch)) => {
                worker.last_diff = Some(dock_core::swarm::DiffPreview {
                    path: patch.path.display().to_string(),
                    unified_diff: patch.unified_diff,
                });
                self.inspector_tab = InspectorTab::Diff;
            }
            Err(e) => {
                worker.status = WorkerStatus::Error;
                worker.tool_logs.push(format!("[error] {e}"));
                self.inspector_tab = InspectorTab::Terminal;
            }
        }
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("✦").size(13.0).color(p.accent));
            ui.label(
                egui::RichText::new("gemini-dock")
                    .size(12.5)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(egui::RichText::new("·").size(12.0).color(p.text_muted));
            ui.label(
                egui::RichText::new(&self.swarm.active_worker().title)
                    .size(12.0)
                    .color(p.text_secondary),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_label = match self.theme_mode {
                    ThemeMode::Dark => "☀ 라이트",
                    ThemeMode::Light => "🌙 다크",
                };
                if ui
                    .small_button(
                        egui::RichText::new(theme_label)
                            .size(11.0)
                            .color(p.text_secondary),
                    )
                    .clicked()
                {
                    self.theme_mode = match self.theme_mode {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::Dark,
                    };
                    self.palette = apply_theme(ctx, self.theme_mode);
                }

                let insp_color = if self.show_inspector {
                    p.accent
                } else {
                    p.text_muted
                };
                if ui
                    .small_button(
                        egui::RichText::new("작업 패널")
                            .size(11.0)
                            .color(insp_color),
                    )
                    .on_hover_text("우측 Diff / 터미널 / 플러그인 패널 열기·닫기")
                    .clicked()
                {
                    self.show_inspector = !self.show_inspector;
                }

                let dock_text = if self.docked { "확장" } else { "도킹" };
                if ui
                    .small_button(
                        egui::RichText::new(dock_text)
                            .size(11.0)
                            .color(p.text_secondary),
                    )
                    .on_hover_text("데스크톱 확장 창 / 우측 도킹 사이드바 전환")
                    .clicked()
                {
                    self.docked = !self.docked;
                    if self.docked {
                        self.show_inspector = false;
                    }
                    self.apply_viewport_layout(ctx);
                }

                let pin_color = if self.always_on_top {
                    p.accent
                } else {
                    p.text_muted
                };
                if ui
                    .small_button(egui::RichText::new("📌").size(11.0).color(pin_color))
                    .on_hover_text("항상 위 고정")
                    .clicked()
                {
                    self.always_on_top = !self.always_on_top;
                    self.apply_viewport_layout(ctx);
                }

                let bezel_label = if self.borderless { "틀" } else { "초슬림" };
                if ui
                    .small_button(
                        egui::RichText::new(bezel_label)
                            .size(11.0)
                            .color(p.text_muted),
                    )
                    .on_hover_text("창 테두리(베젤) 숨김/표시")
                    .clicked()
                {
                    self.borderless = !self.borderless;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.borderless));
                }
            });
        });
    }

    fn render_left_rail(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let items = [
                (RailTab::Chat, "💬", "채팅"),
                (RailTab::Swarm, "⚡", "병렬 스웜 (최대 4)"),
                (RailTab::Skills, "✦", "스킬 (/SKILL.md)"),
                (RailTab::Plugins, "🔌", "플러그인 · 앱 연동"),
            ];
            for (tab, icon, tip) in items {
                let active = self.rail_tab == tab;
                let btn = egui::Button::new(
                    egui::RichText::new(icon)
                        .size(15.0)
                        .color(if active { p.accent } else { p.text_muted }),
                )
                .fill(if active {
                    p.accent_soft
                } else {
                    egui::Color32::TRANSPARENT
                })
                .min_size(egui::vec2(32.0, 32.0))
                .rounding(egui::Rounding::same(8.0));

                if ui.add(btn).on_hover_text(tip).clicked() {
                    self.rail_tab = tab;
                    if tab == RailTab::Plugins {
                        self.show_inspector = true;
                        self.inspector_tab = InspectorTab::Plugins;
                    }
                }
                ui.add_space(4.0);
            }
        });
    }

    fn render_rail_drawer(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        match self.rail_tab {
            RailTab::Chat => {}
            RailTab::Swarm => {
                ui.horizontal_wrapped(|ui| {
                    for idx in 0..self.swarm.workers.len() {
                        let w = &self.swarm.workers[idx];
                        let selected = self.swarm.active_index == idx;
                        let dot = match w.status {
                            WorkerStatus::Running => "● ",
                            WorkerStatus::WaitingApproval => "▲ ",
                            _ => "",
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(format!("{dot}{}", w.title))
                                .size(11.5)
                                .color(if selected { p.accent } else { p.text_secondary }),
                        )
                        .fill(if selected {
                            p.accent_soft
                        } else {
                            p.surface_elevated
                        })
                        .rounding(egui::Rounding::same(6.0));
                        if ui.add(btn).clicked() {
                            self.swarm.active_index = idx;
                        }
                    }
                    if self.swarm.can_add_worker()
                        && ui
                            .small_button(
                                egui::RichText::new("+ 새 워커")
                                    .size(11.0)
                                    .color(p.text_muted),
                            )
                            .clicked()
                    {
                        self.swarm.add_worker();
                    }
                });
                ui.add_space(6.0);
            }
            RailTab::Skills => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("스킬:").size(11.0).color(p.text_muted));
                    if self.skills.skills().is_empty() {
                        ui.label(
                            egui::RichText::new(
                                "~/.gemini/skills 또는 .agent/skills 에 SKILL.md 추가",
                            )
                            .size(11.0)
                            .color(p.text_muted),
                        );
                    } else {
                        for skill in self.skills.skills() {
                            let active =
                                self.selected_skill.as_deref() == Some(skill.name.as_str());
                            let btn = egui::Button::new(
                                egui::RichText::new(format!("/{}", skill.name))
                                    .size(11.0)
                                    .color(if active { p.accent } else { p.text_secondary }),
                            )
                            .fill(if active {
                                p.accent_soft
                            } else {
                                p.surface_elevated
                            });
                            if ui.add(btn).on_hover_text(&skill.description).clicked() {
                                self.selected_skill = if active {
                                    None
                                } else {
                                    Some(skill.name.clone())
                                };
                            }
                        }
                    }
                });
                ui.add_space(6.0);
            }
            RailTab::Plugins => {}
        }
    }

    fn render_chat_stream(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let mut approve_cmd: Option<String> = None;
        let mut reject_approval = false;
        let mut trigger_stop = false;

        if self.backend_kind == BackendKind::GeminiCli && !self.gemini_cli_available {
            egui::Frame::none()
                .fill(p.surface_elevated)
                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("공식 Gemini CLI 필요:")
                                .size(11.5)
                                .color(p.warning),
                        );
                        ui.label(
                            egui::RichText::new(GEMINI_CLI_INSTALL_CMD)
                                .monospace()
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                        if ui.small_button("복사").clicked() {
                            ui.output_mut(|o| o.copied_text = GEMINI_CLI_INSTALL_CMD.to_string());
                            self.status_toast = Some("설치 명령을 복사했습니다.".into());
                        }
                        if ui.small_button("재확인").clicked() {
                            self.gemini_cli_available =
                                GeminiCliBackend::default().resolve_binary().is_ok();
                        }
                    });
                });
            ui.add_space(6.0);
        }

        let worker = self.swarm.active_worker();
        if let Some(ref banner) = worker.compaction_banner {
            egui::Frame::none()
                .fill(p.accent_soft)
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(banner).size(11.0).color(p.accent));
                });
            ui.add_space(6.0);
        }

        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if worker.messages.is_empty() {
                    ui.add_space(64.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("무엇을 도와드릴까요?")
                                .size(20.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(
                                "이미지·영상·코드를 끌어다 놓거나, 하단에서 모델과 스킬을 선택해 시작하세요.",
                            )
                            .size(12.5)
                            .color(p.text_secondary),
                        );
                    });
                }

                for (idx, msg) in worker.messages.iter().enumerate() {
                    if idx > 0 {
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);
                    }
                    match msg.role {
                        MessageRole::User => {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                                egui::Frame::none()
                                    .fill(p.user_bubble)
                                    .rounding(egui::Rounding::same(12.0))
                                    .inner_margin(egui::Margin::symmetric(14.0, 9.0))
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width() * 0.82);
                                        ui.label(
                                            egui::RichText::new(&msg.content)
                                                .size(13.0)
                                                .color(p.text_primary),
                                        );
                                    });
                            });
                        }
                        MessageRole::Assistant => {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("✦ Gemini")
                                            .size(11.5)
                                            .strong()
                                            .color(p.accent),
                                    );
                                });
                                ui.add_space(4.0);
                                render_rich_markdown(ui, &msg.content, &p);
                            });
                        }
                        MessageRole::Tool | MessageRole::System => {
                            egui::Frame::none()
                                .fill(p.surface_elevated)
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&msg.content)
                                            .monospace()
                                            .size(11.0)
                                            .color(p.text_secondary),
                                    );
                                });
                        }
                    }
                }

                if let Some(ref pending) = worker.pending_approval {
                    ui.add_space(10.0);
                    egui::Frame::none()
                        .fill(p.danger_bg)
                        .stroke(egui::Stroke::new(1.0_f32, p.danger))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("위험/비신뢰 명령 승인 필요")
                                    .size(12.0)
                                    .strong()
                                    .color(p.danger),
                            );
                            ui.label(
                                egui::RichText::new(&pending.reason)
                                    .size(11.5)
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(&pending.command)
                                    .monospace()
                                    .size(11.5)
                                    .color(p.text_primary),
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .button(egui::RichText::new("허용").size(11.5).color(p.success))
                                    .clicked()
                                {
                                    approve_cmd = Some(pending.command.clone());
                                }
                                if ui
                                    .button(egui::RichText::new("거부").size(11.5).color(p.danger))
                                    .clicked()
                                {
                                    reject_approval = true;
                                }
                            });
                        });
                }

                if worker.status == WorkerStatus::Running {
                    ui.add_space(8.0);
                    let stop_btn = egui::Button::new(
                        egui::RichText::new("■ 중단").size(11.5).color(p.danger),
                    )
                    .fill(p.danger_bg)
                    .stroke(egui::Stroke::new(1.0_f32, p.danger));
                    if ui.add(stop_btn).clicked() {
                        trigger_stop = true;
                    }
                }
            });

        if trigger_stop {
            self.swarm.stop_active();
            self.status_toast = Some("실행을 중단했습니다.".into());
        }
        if let Some(cmd) = approve_cmd {
            self.execute_shell_command(&cmd, true);
        } else if reject_approval {
            let w = self.swarm.active_worker_mut();
            w.pending_approval = None;
            w.status = WorkerStatus::Idle;
            self.status_toast = Some("명령 실행을 거부했습니다.".into());
        }
    }

    fn render_right_inspector(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let mut trigger_undo = false;
        let mut run_term_cmd: Option<String> = None;

        ui.horizontal(|ui| {
            for (tab, label) in [
                (InspectorTab::Diff, "Diff"),
                (InspectorTab::Terminal, "터미널"),
                (InspectorTab::Plugins, "플러그인"),
            ] {
                let active = self.inspector_tab == tab;
                let btn = egui::Button::new(
                    egui::RichText::new(label)
                        .size(11.5)
                        .color(if active { p.accent } else { p.text_secondary }),
                )
                .fill(if active {
                    p.accent_soft
                } else {
                    egui::Color32::TRANSPARENT
                });
                if ui.add(btn).clicked() {
                    self.inspector_tab = tab;
                }
            }
        });
        ui.separator();
        ui.add_space(4.0);

        match self.inspector_tab {
            InspectorTab::Diff => {
                if let Some(ref diff) = self.swarm.active_worker().last_diff {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&diff.path)
                                .size(11.5)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("↩ 되돌리기").clicked() {
                                trigger_undo = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    egui::ScrollArea::both().show(ui, |ui| {
                        for line in diff.unified_diff.lines() {
                            let color = if line.starts_with('+') && !line.starts_with("+++") {
                                p.diff_add
                            } else if line.starts_with('-') && !line.starts_with("---") {
                                p.diff_del
                            } else {
                                p.text_muted
                            };
                            ui.label(
                                egui::RichText::new(line)
                                    .monospace()
                                    .size(11.0)
                                    .color(color),
                            );
                        }
                    });
                } else {
                    ui.add_space(24.0);
                    ui.label(
                        egui::RichText::new(
                            "파일 수정 시 Unified Diff와 1클릭 되돌리기가 여기에 표시됩니다.",
                        )
                        .size(11.5)
                        .color(p.text_muted),
                    );
                }
            }
            InspectorTab::Terminal => {
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.terminal_cmd)
                            .desired_width(ui.available_width() - 52.0)
                            .hint_text("샌드박스 명령 실행..."),
                    );
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.small_button("실행").clicked() || enter {
                        let c = self.terminal_cmd.trim().to_string();
                        if !c.is_empty() {
                            run_term_cmd = Some(c);
                            self.terminal_cmd.clear();
                        }
                    }
                });
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        let logs = &self.swarm.active_worker().tool_logs;
                        if logs.is_empty() {
                            ui.label(
                                egui::RichText::new("도구 및 터미널 실행 로그가 여기에 표시됩니다.")
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                        } else {
                            for log in logs {
                                ui.label(
                                    egui::RichText::new(log)
                                        .monospace()
                                        .size(11.0)
                                        .color(p.text_secondary),
                                );
                                ui.add_space(4.0);
                            }
                        }
                    });
            }
            InspectorTab::Plugins => {
                ui.label(
                    egui::RichText::new("연동 앱 · 플러그인 (로컬 전용)")
                        .size(11.5)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                for plugin in &mut self.plugins {
                    egui::Frame::none()
                        .fill(p.surface)
                        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut plugin.enabled, "");
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&plugin.name)
                                            .size(12.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {}",
                                            plugin.kind, plugin.endpoint
                                        ))
                                        .size(10.5)
                                        .color(p.text_muted),
                                    );
                                });
                            });
                        });
                    ui.add_space(4.0);
                }

                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("로컬 OpenAI API 설정")
                        .size(11.0)
                        .color(p.text_secondary),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.local_config.base_url)
                        .desired_width(ui.available_width())
                        .hint_text("http://127.0.0.1:8080"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.local_config.model)
                        .desired_width(ui.available_width())
                        .hint_text("local-model"),
                );
            }
        }

        if trigger_undo {
            if let Some(ref tools) = self.tools {
                match tools.undo_last_checkpoint() {
                    Ok(msg) => self.status_toast = Some(msg),
                    Err(e) => self.status_toast = Some(format!("되돌리기 실패: {e}")),
                }
            }
        }
        if let Some(cmd) = run_term_cmd {
            self.execute_shell_command(&cmd, false);
        }
    }

    fn render_composer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;

        if !self.attachments.is_empty() {
            let mut remove_idx = None;
            let mut open_path: Option<PathBuf> = None;

            ui.horizontal_wrapped(|ui| {
                for (idx, att) in self.attachments.items().iter().enumerate() {
                    if let AttachmentKind::Image { .. } = att.kind {
                        if let Some(tex) = self.image_textures.get(&att.path) {
                            ui.vertical(|ui| {
                                let img = egui::Image::new(tex)
                                    .max_size(egui::vec2(120.0, 84.0))
                                    .rounding(egui::Rounding::same(8.0));
                                let resp = ui
                                    .add(img)
                                    .on_hover_text("클릭: 크게 보기 · 우클릭: 제거");
                                if resp.clicked() {
                                    open_path = Some(att.path.clone());
                                }
                                if resp.secondary_clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                            continue;
                        }
                    }

                    let is_media = att
                        .path
                        .extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| {
                            matches!(
                                e.to_ascii_lowercase().as_str(),
                                "mp4" | "webm" | "mov" | "mkv" | "mp3" | "wav"
                            )
                        });
                    egui::Frame::none()
                        .fill(p.surface_elevated)
                        .rounding(egui::Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if is_media {
                                    if ui
                                        .small_button(format!("▶ {}", att.file_name))
                                        .on_hover_text("기본 플레이어로 재생")
                                        .clicked()
                                    {
                                        open_path = Some(att.path.clone());
                                    }
                                } else {
                                    ui.label(
                                        egui::RichText::new(&att.file_name)
                                            .size(11.0)
                                            .color(p.text_secondary),
                                    );
                                }
                                if ui
                                    .small_button(
                                        egui::RichText::new("×").size(10.5).color(p.text_muted),
                                    )
                                    .clicked()
                                {
                                    remove_idx = Some(idx);
                                }
                            });
                        });
                }
            });

            if let Some(idx) = remove_idx {
                self.attachments.remove(idx);
            }
            if let Some(target) = open_path {
                open_with_system_app(&target);
            }
            ui.add_space(6.0);
        }

        let line_count = self.input_text.lines().count().clamp(2, 6);
        egui::Frame::none()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0_f32, p.border))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.input_text)
                        .frame(false)
                        .desired_rows(line_count)
                        .desired_width(ui.available_width())
                        .hint_text("메시지를 입력하세요... (Ctrl+Enter 전송 · 파일 드래그 앤 드랍)"),
                );

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .small_button(egui::RichText::new("+").size(13.0).color(p.text_secondary))
                        .on_hover_text("파일 · 이미지 · 영상 첨부")
                        .clicked()
                    {
                        if let Some(picked) = pick_file_native() {
                            self.attach_path(ctx, &picked);
                        }
                    }

                    let skill_label = self
                        .selected_skill
                        .as_deref()
                        .map(|s| format!("/{s}"))
                        .unwrap_or_else(|| "/스킬".to_string());
                    egui::ComboBox::from_id_salt("composer_skill_box")
                        .selected_text(
                            egui::RichText::new(skill_label)
                                .size(11.0)
                                .color(p.text_secondary),
                        )
                        .width(78.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(self.selected_skill.is_none(), "없음")
                                .clicked()
                            {
                                self.selected_skill = None;
                            }
                            for skill in self.skills.skills() {
                                let sel =
                                    self.selected_skill.as_deref() == Some(skill.name.as_str());
                                if ui
                                    .selectable_label(sel, format!("/{}", skill.name))
                                    .on_hover_text(&skill.description)
                                    .clicked()
                                {
                                    self.selected_skill = Some(skill.name.clone());
                                }
                            }
                        });

                    let current_model_name = MODEL_OPTIONS[self.selected_model_idx].0;
                    egui::ComboBox::from_id_salt("composer_model_box")
                        .selected_text(
                            egui::RichText::new(current_model_name)
                                .size(11.0)
                                .color(p.text_secondary),
                        )
                        .width(122.0)
                        .show_ui(ui, |ui| {
                            for (idx, (label, _)) in MODEL_OPTIONS.iter().enumerate() {
                                if ui
                                    .selectable_label(self.selected_model_idx == idx, *label)
                                    .clicked()
                                {
                                    self.selected_model_idx = idx;
                                    self.backend_kind = if *label == "Local OpenAI API" {
                                        BackendKind::LocalOpenAi
                                    } else {
                                        BackendKind::GeminiCli
                                    };
                                }
                            }
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let send_btn = egui::Button::new(
                            egui::RichText::new("↑")
                                .size(12.5)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(p.accent)
                        .min_size(egui::vec2(26.0, 24.0))
                        .rounding(egui::Rounding::same(6.0));

                        let enter_send = resp.has_focus()
                            && ctx.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl);

                        if ui
                            .add(send_btn)
                            .on_hover_text("보내기 (Ctrl+Enter)")
                            .clicked()
                            || enter_send
                        {
                            self.dispatch_user_message(ctx);
                        }

                        if ui
                            .small_button(
                                egui::RichText::new("🎤").size(12.0).color(p.text_secondary),
                            )
                            .on_hover_text("음성 입력 (Windows: Win+H 음성 받아쓰기)")
                            .clicked()
                        {
                            trigger_voice_dictation();
                            self.status_toast =
                                Some("음성 입력을 호출했습니다 (Windows: Win+H).".into());
                        }
                    });
                });
            });

        if let Some(ref toast) = self.status_toast {
            ui.add_space(3.0);
            ui.label(egui::RichText::new(toast).size(10.5).color(p.text_muted));
        }
    }
}

fn pick_file_native() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.OpenFileDialog; if ($f.ShowDialog() -eq 'OK') { $f.FileName }",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if path_str.is_empty() {
            None
        } else {
            Some(PathBuf::from(path_str))
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let out = std::process::Command::new("zenity")
            .args(["--file-selection"])
            .output()
            .ok()?;
        let path_str = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if path_str.is_empty() {
            None
        } else {
            Some(PathBuf::from(path_str))
        }
    }
}

fn trigger_voice_dictation() {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "ms-settings:easeofaccess-speechrecognition"])
            .spawn();
    }
}

fn open_with_system_app(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.display().to_string()])
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
}

impl eframe::App for GeminiDockApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_secs(2));

        self.poll_hotkey(ctx);
        self.drain_events();
        self.handle_dropped_files(ctx);

        let p = self.palette;

        egui::TopBottomPanel::top("top_header")
            .frame(
                egui::Frame::none()
                    .fill(p.rail_bg)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(egui::Margin::symmetric(10.0, 5.0)),
            )
            .show(ctx, |ui| {
                self.render_top_bar(ui, ctx);
            });

        egui::SidePanel::left("left_icon_rail")
            .exact_width(46.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(p.rail_bg)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(egui::Margin::symmetric(4.0, 6.0)),
            )
            .show(ctx, |ui| {
                self.render_left_rail(ui);
            });

        let wide_enough = ctx.screen_rect().width() >= 760.0;
        if self.show_inspector && wide_enough {
            egui::SidePanel::right("right_inspector")
                .default_width(320.0)
                .width_range(240.0..=520.0)
                .resizable(true)
                .frame(
                    egui::Frame::none()
                        .fill(p.rail_bg)
                        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                        .inner_margin(egui::Margin::same(10.0)),
                )
                .show(ctx, |ui| {
                    self.render_right_inspector(ui);
                });
        }

        egui::TopBottomPanel::bottom("bottom_composer")
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(16.0, 10.0)),
            )
            .show(ctx, |ui| {
                self.render_composer(ui, ctx);
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(18.0, 10.0)),
            )
            .show(ctx, |ui| {
                self.render_rail_drawer(ui);
                self.render_chat_stream(ui);
            });
    }
}
