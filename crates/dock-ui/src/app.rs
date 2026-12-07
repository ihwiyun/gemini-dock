use crate::fonts::configure_korean_fonts;
use crate::theme::apply_thin_bezel_theme;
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
use std::path::PathBuf;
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

    docked: bool,
    always_on_top: bool,
    borderless: bool,
    visible: bool,
    metrics: SystemMetrics,

    swarm: SwarmManager,
    tools: Option<ToolRegistry>,
    attachments: AttachmentManager,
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
        apply_thin_bezel_theme(&cc.egui_ctx);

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
            docked: true,
            always_on_top: true,
            borderless: false,
            visible: true,
            metrics,
            swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
            tools,
            attachments: AttachmentManager::new(),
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

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                match self.attachments.add_path(&path) {
                    Ok(_) => {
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
        ui.horizontal_wrapped(|ui| {
            let backend_label = match self.backend_kind {
                BackendKind::GeminiCli => "Gemini CLI",
                BackendKind::LocalOpenAi => "Local API",
            };
            if ui
                .button(format!("⚡ {backend_label}"))
                .on_hover_text("클릭하여 Gemini CLI / Local OpenAI API 전환")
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

            let gpu_str = self
                .metrics
                .gpu_util_pct
                .map(|g| format!("{g:.0}%"))
                .unwrap_or_else(|| "0%".to_string());
            ui.label(
                egui::RichText::new(format!(
                    "RAM {:.1}MB · GPU {gpu_str}",
                    self.metrics.process_ram_mb
                ))
                .small()
                .weak(),
            );

            let usage_pct = self.swarm.active_worker().context_mgr.usage_percent();
            let compactions = self.swarm.active_worker().context_mgr.compaction_count;
            let ctx_color = if usage_pct >= 80.0 {
                egui::Color32::from_rgb(235, 130, 50)
            } else {
                egui::Color32::from_rgb(90, 190, 130)
            };
            ui.label(
                egui::RichText::new(format!("CTX {usage_pct:.0}% (압축 {compactions})"))
                    .small()
                    .color(ctx_color),
            );

            let dock_label = if self.docked { "도킹" } else { "오버레이" };
            if ui.small_button(dock_label).clicked() {
                self.docked = !self.docked;
                self.apply_viewport_layout(ctx);
            }

            let pin_label = if self.always_on_top {
                "📌 고정"
            } else {
                "📌 해제"
            };
            if ui.small_button(pin_label).clicked() {
                self.always_on_top = !self.always_on_top;
                self.apply_viewport_layout(ctx);
            }

            let bezel_label = if self.borderless {
                "베젤 ON"
            } else {
                "초슬림"
            };
            if ui
                .small_button(bezel_label)
                .on_hover_text("창 테두리(베젤) 숨김/표시 전환")
                .clicked()
            {
                self.borderless = !self.borderless;
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.borderless));
            }
        });

        if self.show_local_settings && self.backend_kind == BackendKind::LocalOpenAi {
            ui.horizontal(|ui| {
                ui.label("URL:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.local_config.base_url)
                        .desired_width(150.0),
                );
                ui.label("Model:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.local_config.model).desired_width(100.0),
                );
            });
        }

        if self.backend_kind == BackendKind::GeminiCli && !self.gemini_cli_available {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        egui::Color32::from_rgb(240, 180, 60),
                        "Gemini CLI 미감지:",
                    );
                    ui.monospace(GEMINI_CLI_INSTALL_CMD);
                    if ui.small_button("명령 복사").clicked() {
                        ui.output_mut(|o| o.copied_text = GEMINI_CLI_INSTALL_CMD.to_string());
                        self.status_toast = Some("설치 명령을 클립보드에 복사했습니다.".into());
                    }
                    if ui.small_button("재탐색").clicked() {
                        self.gemini_cli_available =
                            GeminiCliBackend::default().resolve_binary().is_ok();
                    }
                });
            });
        }
    }

    fn render_swarm_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for idx in 0..self.swarm.workers.len() {
                let w = &self.swarm.workers[idx];
                let badge = match w.status {
                    WorkerStatus::Running => "● ",
                    WorkerStatus::WaitingApproval => "⚠ ",
                    WorkerStatus::Error => "✖ ",
                    _ => "",
                };
                let selected = self.swarm.active_index == idx;
                if ui
                    .selectable_label(selected, format!("{badge}{}", w.title))
                    .clicked()
                {
                    self.swarm.active_index = idx;
                }
            }
            if self.swarm.can_add_worker() && ui.small_button("+ 새 워커").clicked() {
                self.swarm.add_worker();
            }
        });
    }

    fn render_stream_area(&mut self, ui: &mut egui::Ui) {
        let mut approve_cmd: Option<String> = None;
        let mut reject_approval = false;
        let mut trigger_undo = false;
        let mut trigger_stop = false;

        let worker = self.swarm.active_worker();
        if let Some(ref banner) = worker.compaction_banner {
            ui.colored_label(
                egui::Color32::from_rgb(120, 195, 255),
                format!("🗜 {banner}"),
            );
        }

        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if worker.messages.is_empty() {
                    ui.add_space(12.0);
                    ui.weak("파일이나 이미지를 끌어다 놓거나, 아래 입력창에 메시지를 입력해 시작하세요.\n단축키: Alt+Space 토글 · /run <명령> 보안 게이트 테스트");
                }

                for msg in &worker.messages {
                    let (prefix, color) = match msg.role {
                        MessageRole::User => ("나", egui::Color32::from_rgb(130, 190, 255)),
                        MessageRole::Assistant => {
                            ("Gemini", egui::Color32::from_rgb(150, 230, 170))
                        }
                        MessageRole::Tool => ("도구", egui::Color32::from_rgb(220, 190, 120)),
                        MessageRole::System => ("시스템", egui::Color32::GRAY),
                    };
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(egui::RichText::new(prefix).strong().color(color));
                        ui.label(&msg.content);
                    });
                    ui.add_space(4.0);
                }

                if !worker.tool_logs.is_empty() {
                    egui::CollapsingHeader::new(format!(
                        "도구 실행 로그 ({})",
                        worker.tool_logs.len()
                    ))
                    .default_open(false)
                    .show(ui, |ui| {
                        for log in &worker.tool_logs {
                            ui.monospace(log);
                        }
                    });
                }

                if let Some(ref diff) = worker.last_diff {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.strong(format!("Diff 미리보기: {}", diff.path));
                            if ui.small_button("↩ 되돌리기 (Undo)").clicked() {
                                trigger_undo = true;
                            }
                        });
                        ui.monospace(&diff.unified_diff);
                    });
                }

                if let Some(ref pending) = worker.pending_approval {
                    egui::Frame::group(ui.style())
                        .stroke(egui::Stroke::new(
                            1.5_f32,
                            egui::Color32::from_rgb(235, 95, 75),
                        ))
                        .show(ui, |ui| {
                            ui.colored_label(
                                egui::Color32::from_rgb(245, 110, 90),
                                "⚠ 위험/비신뢰 명령 승인 필요",
                            );
                            ui.label(&pending.reason);
                            ui.monospace(&pending.command);
                            ui.horizontal(|ui| {
                                if ui.button("✅ 허용").clicked() {
                                    approve_cmd = Some(pending.command.clone());
                                }
                                if ui.button("✖ 거부").clicked() {
                                    reject_approval = true;
                                }
                            });
                        });
                }

                if worker.status == WorkerStatus::Running {
                    ui.add_space(6.0);
                    let stop_btn = egui::Button::new(
                        egui::RichText::new("■ 중단 (Stop)").color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(200, 45, 45));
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
        if !self.attachments.is_empty() {
            let mut remove_idx = None;
            ui.horizontal_wrapped(|ui| {
                for (idx, att) in self.attachments.items().iter().enumerate() {
                    let icon = match att.kind {
                        AttachmentKind::Image { .. } => "🖼",
                        AttachmentKind::TextCode { .. } => "📄",
                        AttachmentKind::BinaryMetadata => "📦",
                    };
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.small(format!("{icon} {}", att.file_name));
                            if ui.small_button("×").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    });
                }
            });
            if let Some(idx) = remove_idx {
                self.attachments.remove(idx);
            }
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
                            .small_button(format!("/{name}"))
                            .on_hover_text(desc)
                            .clicked()
                        {
                            self.selected_skill = Some(name);
                            self.input_text.clear();
                        }
                    }
                });
            }
        }

        ui.horizontal(|ui| {
            let selected_label = self
                .selected_skill
                .as_deref()
                .map(|s| format!("/{s}"))
                .unwrap_or_else(|| "/스킬".to_string());
            egui::ComboBox::from_id_salt("skill_selector")
                .selected_text(selected_label)
                .width(96.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(self.selected_skill.is_none(), "없음")
                        .clicked()
                    {
                        self.selected_skill = None;
                    }
                    for skill in self.skills.skills() {
                        let is_sel = self.selected_skill.as_deref() == Some(skill.name.as_str());
                        if ui
                            .selectable_label(is_sel, format!("/{}", skill.name))
                            .on_hover_text(&skill.description)
                            .clicked()
                        {
                            self.selected_skill = Some(skill.name.clone());
                        }
                    }
                });

            let resp = ui.add(
                egui::TextEdit::multiline(&mut self.input_text)
                    .desired_rows(2)
                    .desired_width(ui.available_width() - 64.0)
                    .hint_text("메시지 입력 또는 파일 드래그 앤 드랍..."),
            );

            let enter_send = resp.has_focus()
                && ctx.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl);

            if ui.button("전송").clicked() || enter_send {
                self.dispatch_user_message(ctx);
            }
        });

        if let Some(ref toast) = self.status_toast {
            ui.small(toast);
        }
    }
}

impl eframe::App for GeminiDockApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Low-overhead event-driven rendering:
        // NEVER call unconditional `request_repaint()`; refresh metrics only on a 2-second cadence.
        ctx.request_repaint_after(Duration::from_secs(2));

        self.poll_hotkey(ctx);
        self.drain_events();
        self.handle_dropped_files(ctx);
        self.metrics = self.window_ops.sample_metrics();

        egui::TopBottomPanel::top("top_status_bar").show(ctx, |ui| {
            self.render_top_bar(ui, ctx);
            ui.separator();
            self.render_swarm_tabs(ui);
        });

        egui::TopBottomPanel::bottom("bottom_composer").show(ctx, |ui| {
            self.render_composer(ui, ctx);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            self.render_stream_area(ui);
        });
    }
}
