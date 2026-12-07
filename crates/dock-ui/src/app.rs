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
use dock_platform::{
    GlobalHotkeyHandle, NativeWindowOps, SidebarWindowOps, SystemMetrics, DEFAULT_SIDEBAR_WIDTH,
};
use eframe::egui;
use global_hotkey::GlobalHotKeyEvent;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

const DEFAULT_CONTEXT_LIMIT: u64 = 128_000;

pub struct GeminiDockApp {
    rt: Arc<Runtime>,
    window_ops: NativeWindowOps,
    _hotkey: Option<GlobalHotkeyHandle>,
    hotkey_id: Option<u32>,

    workspace_root: PathBuf,
    backend_kind: BackendKind,
    gemini_cli_available: bool,
    local_config: OpenAiCompatConfig,
    show_local_settings: bool,

    theme_mode: ThemeMode,
    palette: Palette,
    docked: bool,
    always_on_top: bool,
    borderless: bool,
    visible: bool,
    metrics: SystemMetrics,

    swarm: SwarmManager,
    tools: Option<ToolRegistry>,
    attachments: AttachmentManager,
    image_textures: HashMap<PathBuf, egui::TextureHandle>,
    skills: SkillLoader,
    selected_skill: Option<String>,

    input_text: String,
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
        let metrics = window_ops.sample_metrics();

        let hotkey = GlobalHotkeyHandle::register_default().ok();
        let hotkey_id = hotkey.as_ref().map(|h| h.hotkey_id());

        let gemini_cli_available = GeminiCliBackend::default().resolve_binary().is_ok();
        let tools = ToolRegistry::new(&workspace_root).ok();

        let mut skills = SkillLoader::new();
        skills.scan_default_roots(&workspace_root, None);

        let (event_tx, event_rx) = SwarmManager::event_channel();

        Self {
            rt,
            window_ops,
            _hotkey: hotkey,
            hotkey_id,
            workspace_root,
            backend_kind: BackendKind::GeminiCli,
            gemini_cli_available,
            local_config: OpenAiCompatConfig::default(),
            show_local_settings: false,
            theme_mode,
            palette,
            docked: true,
            always_on_top: true,
            borderless: false,
            visible: true,
            metrics,
            swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
            tools,
            attachments: AttachmentManager::new(),
            image_textures: HashMap::new(),
            skills,
            selected_skill: None,
            input_text: String::new(),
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
        let rect = self
            .window_ops
            .compute_sidebar_rect(DEFAULT_SIDEBAR_WIDTH, self.docked);
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
            rect.x, rect.y,
        )));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            rect.width,
            rect.height,
        )));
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
            let thumb = dyn_img.thumbnail(240, 160).to_rgba8();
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

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                match self.attachments.add_path(&path) {
                    Ok(att) => {
                        if matches!(att.kind, AttachmentKind::Image { .. }) {
                            self.load_thumbnail_if_image(ctx, &path);
                        }
                        self.status_toast = Some(format!("첨부됨: {}", path.display()));
                    }
                    Err(e) => {
                        self.status_toast = Some(format!("첨부 실패: {e}"));
                    }
                }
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

        let request = ChatRequest {
            messages: worker.messages.clone(),
            model: match self.backend_kind {
                BackendKind::GeminiCli => None,
                BackendKind::LocalOpenAi => Some(self.local_config.model.clone()),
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
                worker.tool_logs.push(format!("[shell] $ {cmd}\n{output}"));
                worker.messages.push(ChatMessage::tool(output));
            }
            Ok(ToolOutput::Patch(patch)) => {
                worker.last_diff = Some(dock_core::swarm::DiffPreview {
                    path: patch.path.display().to_string(),
                    unified_diff: patch.unified_diff,
                });
            }
            Err(e) => {
                worker.status = WorkerStatus::Error;
                worker.tool_logs.push(format!("[shell error] {e}"));
            }
        }
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let compact = ui.available_width() < 370.0;

        ui.horizontal(|ui| {
            let backend_label = match self.backend_kind {
                BackendKind::GeminiCli => {
                    if compact {
                        "Gemini"
                    } else {
                        "Gemini CLI"
                    }
                }
                BackendKind::LocalOpenAi => {
                    if compact {
                        "Local"
                    } else {
                        "Local API"
                    }
                }
            };
            let backend_btn = egui::Button::new(
                egui::RichText::new(backend_label)
                    .size(11.5)
                    .strong()
                    .color(p.accent),
            )
            .fill(p.accent_soft)
            .stroke(egui::Stroke::new(1.0_f32, p.border_subtle));
            if ui
                .add(backend_btn)
                .on_hover_text("Gemini CLI / Local OpenAI API 전환")
                .clicked()
            {
                self.backend_kind = match self.backend_kind {
                    BackendKind::GeminiCli => {
                        self.show_local_settings = true;
                        BackendKind::LocalOpenAi
                    }
                    BackendKind::LocalOpenAi => {
                        self.show_local_settings = false;
                        BackendKind::GeminiCli
                    }
                };
            }

            let usage_pct = self.swarm.active_worker().context_mgr.usage_percent();
            let ctx_color = if usage_pct >= 80.0 {
                p.warning
            } else {
                p.text_muted
            };
            ui.label(
                egui::RichText::new(format!(
                    "{:.0}MB · CTX {:.0}%",
                    self.metrics.process_ram_mb, usage_pct
                ))
                .size(10.5)
                .color(ctx_color),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_icon = match self.theme_mode {
                    ThemeMode::Dark => "☀",
                    ThemeMode::Light => "🌙",
                };
                if ui
                    .small_button(theme_icon)
                    .on_hover_text("라이트 / 다크 모드 전환")
                    .clicked()
                {
                    self.theme_mode = match self.theme_mode {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::Dark,
                    };
                    self.palette = apply_theme(ctx, self.theme_mode);
                }

                let bezel_label = if self.borderless { "틀 ON" } else { "초슬림" };
                if ui
                    .small_button(egui::RichText::new(bezel_label).size(10.5))
                    .on_hover_text("창 테두리(베젤) 숨김/표시")
                    .clicked()
                {
                    self.borderless = !self.borderless;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.borderless));
                }

                let pin_color = if self.always_on_top {
                    p.accent
                } else {
                    p.text_muted
                };
                if ui
                    .small_button(egui::RichText::new("📌").color(pin_color))
                    .on_hover_text("항상 위 고정")
                    .clicked()
                {
                    self.always_on_top = !self.always_on_top;
                    self.apply_viewport_layout(ctx);
                }

                let dock_text = if self.docked { "도킹" } else { "플로팅" };
                if ui
                    .small_button(egui::RichText::new(dock_text).size(10.5))
                    .clicked()
                {
                    self.docked = !self.docked;
                    self.apply_viewport_layout(ctx);
                }
            });
        });

        if self.show_local_settings && self.backend_kind == BackendKind::LocalOpenAi {
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(p.surface_elevated)
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::same(6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("URL").size(11.0).color(p.text_muted));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.local_config.base_url)
                                .desired_width(140.0),
                        );
                        ui.label(egui::RichText::new("Model").size(11.0).color(p.text_muted));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.local_config.model)
                                .desired_width(90.0),
                        );
                    });
                });
        }

        if self.backend_kind == BackendKind::GeminiCli && !self.gemini_cli_available {
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(p.surface_elevated)
                .stroke(egui::Stroke::new(1.0_f32, p.border))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::same(6.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("Gemini CLI 미설치")
                                .size(11.0)
                                .color(p.warning),
                        );
                        ui.label(
                            egui::RichText::new(GEMINI_CLI_INSTALL_CMD)
                                .monospace()
                                .size(10.5)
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
        }
    }

    fn render_swarm_tabs(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.horizontal_wrapped(|ui| {
            for idx in 0..self.swarm.workers.len() {
                let w = &self.swarm.workers[idx];
                let selected = self.swarm.active_index == idx;
                let dot = match w.status {
                    WorkerStatus::Running => "● ",
                    WorkerStatus::WaitingApproval => "▲ ",
                    WorkerStatus::Error => "× ",
                    _ => "",
                };
                let label_text = egui::RichText::new(format!("{dot}{}", w.title))
                    .size(11.5)
                    .color(if selected { p.accent } else { p.text_secondary });

                let btn = egui::Button::new(label_text)
                    .fill(if selected {
                        p.accent_soft
                    } else {
                        egui::Color32::TRANSPARENT
                    })
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        if selected {
                            p.accent
                        } else {
                            egui::Color32::TRANSPARENT
                        },
                    ))
                    .rounding(egui::Rounding::same(6.0));

                if ui.add(btn).clicked() {
                    self.swarm.active_index = idx;
                }
            }
            if self.swarm.can_add_worker()
                && ui
                    .small_button(egui::RichText::new("+").size(12.0).color(p.text_muted))
                    .on_hover_text("새 병렬 스웜 워커 추가 (최대 4개)")
                    .clicked()
            {
                self.swarm.add_worker();
            }
        });
    }

    fn render_stream_area(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let mut approve_cmd: Option<String> = None;
        let mut reject_approval = false;
        let mut trigger_undo = false;
        let mut trigger_stop = false;

        let worker = self.swarm.active_worker();
        if let Some(ref banner) = worker.compaction_banner {
            egui::Frame::none()
                .fill(p.accent_soft)
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(banner).size(11.0).color(p.accent));
                });
            ui.add_space(4.0);
        }

        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if worker.messages.is_empty() {
                    ui.add_space(36.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new("gemini-dock")
                                .size(18.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("파일·이미지·영상을 끌어다 놓거나 바로 질문하세요")
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new("Alt+Space 토글 · /스킬 주입 · ☀/🌙 테마 전환")
                                .size(11.0)
                                .color(p.text_muted),
                        );
                    });
                }

                for msg in &worker.messages {
                    match msg.role {
                        MessageRole::User => {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                                egui::Frame::none()
                                    .fill(p.user_bubble)
                                    .rounding(egui::Rounding::same(12.0))
                                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width() * 0.88);
                                        ui.label(
                                            egui::RichText::new(&msg.content)
                                                .size(13.0)
                                                .color(p.text_primary),
                                        );
                                    });
                            });
                        }
                        MessageRole::Assistant => {
                            egui::Frame::none()
                                .fill(egui::Color32::TRANSPARENT)
                                .inner_margin(egui::Margin::symmetric(4.0, 6.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("Gemini")
                                            .size(11.0)
                                            .strong()
                                            .color(p.accent),
                                    );
                                    ui.add_space(2.0);
                                    render_rich_markdown(ui, &msg.content, &p);
                                });
                        }
                        MessageRole::Tool | MessageRole::System => {
                            egui::Frame::none()
                                .fill(p.surface_elevated)
                                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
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
                    ui.add_space(6.0);
                }

                if !worker.tool_logs.is_empty() {
                    egui::CollapsingHeader::new(
                        egui::RichText::new(format!("도구 실행 로그 ({})", worker.tool_logs.len()))
                            .size(11.5)
                            .color(p.text_secondary),
                    )
                    .default_open(false)
                    .show(ui, |ui| {
                        for log in &worker.tool_logs {
                            ui.label(
                                egui::RichText::new(log)
                                    .monospace()
                                    .size(10.5)
                                    .color(p.text_muted),
                            );
                        }
                    });
                }

                if let Some(ref diff) = worker.last_diff {
                    egui::Frame::none()
                        .fill(p.surface)
                        .stroke(egui::Stroke::new(1.0_f32, p.border))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&diff.path)
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("↩ 되돌리기").clicked() {
                                            trigger_undo = true;
                                        }
                                    },
                                );
                            });
                            ui.add_space(4.0);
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
                }

                if let Some(ref pending) = worker.pending_approval {
                    egui::Frame::none()
                        .fill(p.danger_bg)
                        .stroke(egui::Stroke::new(1.0_f32, p.danger))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(10.0))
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
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .button(egui::RichText::new("허용").color(p.success))
                                    .clicked()
                                {
                                    approve_cmd = Some(pending.command.clone());
                                }
                                if ui
                                    .button(egui::RichText::new("거부").color(p.danger))
                                    .clicked()
                                {
                                    reject_approval = true;
                                }
                            });
                        });
                }

                if worker.status == WorkerStatus::Running {
                    ui.add_space(6.0);
                    let stop_btn = egui::Button::new(
                        egui::RichText::new("■ 중단").size(12.0).color(p.danger),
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
        if trigger_undo {
            if let Some(ref tools) = self.tools {
                match tools.undo_last_checkpoint() {
                    Ok(msg) => self.status_toast = Some(msg),
                    Err(e) => self.status_toast = Some(format!("되돌리기 실패: {e}")),
                }
            }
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

    fn render_composer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;

        if !self.attachments.is_empty() {
            let mut remove_idx = None;
            let mut open_path: Option<PathBuf> = None;

            ui.horizontal_wrapped(|ui| {
                for (idx, att) in self.attachments.items().iter().enumerate() {
                    egui::Frame::none()
                        .fill(p.surface_elevated)
                        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(5.0))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                if let AttachmentKind::Image { .. } = att.kind {
                                    if let Some(tex) = self.image_textures.get(&att.path) {
                                        let img = egui::Image::new(tex)
                                            .max_size(egui::vec2(96.0, 64.0))
                                            .rounding(egui::Rounding::same(5.0));
                                        if ui.add(img).clicked() {
                                            open_path = Some(att.path.clone());
                                        }
                                    }
                                }
                                ui.horizontal(|ui| {
                                    let is_video = att
                                        .path
                                        .extension()
                                        .and_then(|e| e.to_str())
                                        .is_some_and(|e| {
                                            matches!(
                                                e.to_ascii_lowercase().as_str(),
                                                "mp4" | "webm" | "mov" | "mkv" | "mp3" | "wav"
                                            )
                                        });
                                    let icon = if is_video {
                                        "▶"
                                    } else {
                                        match att.kind {
                                            AttachmentKind::Image { .. } => "🖼",
                                            AttachmentKind::TextCode { .. } => "📄",
                                            AttachmentKind::BinaryMetadata => "📦",
                                        }
                                    };
                                    if is_video {
                                        if ui
                                            .small_button(format!("{icon} {}", att.file_name))
                                            .on_hover_text("기본 플레이어로 재생")
                                            .clicked()
                                        {
                                            open_path = Some(att.path.clone());
                                        }
                                    } else {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{icon} {}",
                                                att.file_name
                                            ))
                                            .size(10.5)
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
                        });
                }
            });

            if let Some(idx) = remove_idx {
                self.attachments.remove(idx);
            }
            if let Some(target) = open_path {
                open_with_system_app(&target);
            }
            ui.add_space(4.0);
        }

        if self.input_text.starts_with('/') && !self.input_text.contains(' ') {
            let matches: Vec<(String, String)> = self
                .skills
                .suggest(&self.input_text)
                .into_iter()
                .take(5)
                .map(|s| (s.name.clone(), s.description.clone()))
                .collect();
            if !matches.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for (name, desc) in matches {
                        if ui
                            .small_button(
                                egui::RichText::new(format!("/{name}"))
                                    .size(11.0)
                                    .color(p.accent),
                            )
                            .on_hover_text(desc)
                            .clicked()
                        {
                            self.selected_skill = Some(name);
                            self.input_text.clear();
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }

        let line_count = self.input_text.lines().count().clamp(2, 6);
        egui::Frame::none()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0_f32, p.border))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::same(8.0))
            .show(ui, |ui| {
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.input_text)
                        .frame(false)
                        .desired_rows(line_count)
                        .desired_width(ui.available_width())
                        .hint_text("메시지를 입력하거나 파일·이미지·영상을 드래그하세요..."),
                );

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let selected_label = self
                        .selected_skill
                        .as_deref()
                        .map(|s| format!("/{s}"))
                        .unwrap_or_else(|| "/스킬".to_string());
                    egui::ComboBox::from_id_salt("skill_selector")
                        .selected_text(
                            egui::RichText::new(selected_label)
                                .size(11.0)
                                .color(p.text_secondary),
                        )
                        .width(92.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(self.selected_skill.is_none(), "없음")
                                .clicked()
                            {
                                self.selected_skill = None;
                            }
                            for skill in self.skills.skills() {
                                let is_sel =
                                    self.selected_skill.as_deref() == Some(skill.name.as_str());
                                if ui
                                    .selectable_label(is_sel, format!("/{}", skill.name))
                                    .on_hover_text(&skill.description)
                                    .clicked()
                                {
                                    self.selected_skill = Some(skill.name.clone());
                                }
                            }
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let send_btn = egui::Button::new(
                            egui::RichText::new("전송")
                                .size(11.5)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(p.accent)
                        .rounding(egui::Rounding::same(8.0));

                        let enter_send = resp.has_focus()
                            && ctx.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl);

                        if ui.add(send_btn).clicked() || enter_send {
                            self.dispatch_user_message(ctx);
                        }
                    });
                });
            });

        if let Some(ref toast) = self.status_toast {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(toast).size(10.5).color(p.text_muted));
        }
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
        self.metrics = self.window_ops.sample_metrics();

        let p = self.palette;

        egui::TopBottomPanel::top("top_status_bar")
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(8.0, 6.0)),
            )
            .show(ctx, |ui| {
                self.render_top_bar(ui, ctx);
                ui.add_space(4.0);
                self.render_swarm_tabs(ui);
            });

        egui::TopBottomPanel::bottom("bottom_composer")
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(8.0, 6.0)),
            )
            .show(ctx, |ui| {
                self.render_composer(ui, ctx);
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0)),
            )
            .show(ctx, |ui| {
                self.render_stream_area(ui);
            });
    }
}
