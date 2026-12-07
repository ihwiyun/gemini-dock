use crate::fonts::configure_fonts;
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
use egui_phosphor::regular as ph;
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
enum RailView {
    Chat,
    Swarm,
    Skills,
    History,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InspectorTab {
    Diff,
    Terminal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExecutionMode {
    Solo,
    Swarm4,
}

pub struct GeminiDockApp {
    rt: Arc<Runtime>,
    window_ops: NativeWindowOps,
    _hotkey: Option<GlobalHotkeyHandle>,
    hotkey_id: Option<u32>,

    workspace_root: PathBuf,
    backend_kind: BackendKind,
    selected_model_idx: usize,
    exec_mode: ExecutionMode,
    gemini_cli_available: bool,
    local_config: OpenAiCompatConfig,

    theme_mode: ThemeMode,
    palette: Palette,
    rail_view: RailView,
    inspector_tab: InspectorTab,
    show_inspector: bool,
    docked: bool,
    always_on_top: bool,
    visible: bool,

    swarm: SwarmManager,
    tools: Option<ToolRegistry>,
    attachments: AttachmentManager,
    image_textures: HashMap<PathBuf, egui::TextureHandle>,
    skills: SkillLoader,
    selected_skill: Option<String>,
    change_history: Vec<String>,

    input_text: String,
    terminal_cmd: String,
    status_toast: Option<String>,
    event_tx: mpsc::Sender<(usize, StreamEvent)>,
    event_rx: mpsc::Receiver<(usize, StreamEvent)>,
}

impl GeminiDockApp {
    pub fn new(cc: &eframe::CreationContext<'_>, rt: Arc<Runtime>) -> Self {
        configure_fonts(&cc.egui_ctx);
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

        Self {
            rt,
            window_ops,
            _hotkey: hotkey,
            hotkey_id,
            workspace_root,
            backend_kind: BackendKind::GeminiCli,
            selected_model_idx: 0,
            exec_mode: ExecutionMode::Solo,
            gemini_cli_available,
            local_config: OpenAiCompatConfig::default(),
            theme_mode,
            palette,
            rail_view: RailView::Chat,
            inspector_tab: InspectorTab::Diff,
            show_inspector: false,
            docked: false,
            always_on_top: false,
            visible: true,
            swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
            tools,
            attachments: AttachmentManager::new(),
            image_textures: HashMap::new(),
            skills,
            selected_skill: None,
            change_history: Vec::new(),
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

        if self.exec_mode == ExecutionMode::Swarm4
            && self.swarm.active_worker().status == WorkerStatus::Running
            && self.swarm.can_add_worker()
        {
            self.swarm.add_worker();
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
                self.show_inspector = true;
                self.inspector_tab = InspectorTab::Terminal;
            }
            Ok(ToolOutput::Patch(patch)) => {
                let p_str = patch.path.display().to_string();
                self.change_history.push(p_str.clone());
                worker.last_diff = Some(dock_core::swarm::DiffPreview {
                    path: p_str,
                    unified_diff: patch.unified_diff,
                });
                self.show_inspector = true;
                self.inspector_tab = InspectorTab::Diff;
            }
            Err(e) => {
                worker.status = WorkerStatus::Error;
                worker.tool_logs.push(format!("[error] {e}"));
                self.show_inspector = true;
                self.inspector_tab = InspectorTab::Terminal;
            }
        }
    }

    fn pill_button(&self, ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
        let p = self.palette;
        ui.add(
            egui::Button::new(
                egui::RichText::new(label)
                    .size(12.0)
                    .color(if active {
                        p.text_primary
                    } else {
                        p.text_secondary
                    }),
            )
            .fill(if active {
                p.accent_soft
            } else {
                p.surface_elevated
            })
            .stroke(egui::Stroke::new(
                1.0_f32,
                if active { p.accent } else { p.border },
            ))
            .rounding(egui::Rounding::same(10.0)),
        )
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        ui.horizontal(|ui| {
            let dot_color = if self.gemini_cli_available {
                p.success
            } else {
                p.warning
            };
            let (dot_rect, dot_resp) =
                ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::click());
            ui.painter().circle_filled(dot_rect.center(), 4.5, dot_color);
            if dot_resp
                .on_hover_text(if self.gemini_cli_available {
                    "Gemini CLI 연결됨"
                } else {
                    "Gemini CLI 미설치 — 클릭하여 설정에서 설치 안내 보기"
                })
                .clicked()
            {
                self.rail_view = RailView::Settings;
            }

            ui.label(
                egui::RichText::new("gemini-dock")
                    .size(13.0)
                    .strong()
                    .color(p.text_primary),
            );

            ui.add_space(12.0);

            let ratio = self.swarm.active_worker().context_mgr.usage_ratio();
            let pct = ratio * 100.0;
            let bar_color = if pct >= 80.0 { p.warning } else { p.accent };
            ui.label(
                egui::RichText::new(format!("CTX {pct:.0}%"))
                    .size(11.0)
                    .color(p.text_secondary),
            );
            let bar = egui::ProgressBar::new(ratio)
                .desired_width(88.0)
                .desired_height(6.0)
                .fill(bar_color);
            ui.add(bar)
                .on_hover_text("컨텍스트 80% 도달 시 자동 압축 (TODO/plan 보존)");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_icon = match self.theme_mode {
                    ThemeMode::Dark => ph::SUN,
                    ThemeMode::Light => ph::MOON,
                };
                if self
                    .pill_button(ui, theme_icon, false)
                    .on_hover_text("다크 / 라이트 테마 전환")
                    .clicked()
                {
                    self.theme_mode = match self.theme_mode {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::Dark,
                    };
                    self.palette = apply_theme(ctx, self.theme_mode);
                }

                let panel_label = format!("{} 패널", ph::SIDEBAR_SIMPLE);
                if self
                    .pill_button(ui, &panel_label, self.show_inspector)
                    .on_hover_text("우측 Diff · 터미널 패널 열기/닫기")
                    .clicked()
                {
                    self.show_inspector = !self.show_inspector;
                }

                let dock_icon = if self.docked {
                    format!("{} 확장", ph::ARROWS_OUT_SIMPLE)
                } else {
                    format!("{} 도킹", ph::LAYOUT)
                };
                if self
                    .pill_button(ui, &dock_icon, self.docked)
                    .on_hover_text("우측 도킹 사이드바 / PC 확장 창 전환")
                    .clicked()
                {
                    self.docked = !self.docked;
                    if self.docked {
                        self.show_inspector = false;
                    }
                    self.apply_viewport_layout(ctx);
                }

                if self
                    .pill_button(ui, ph::PUSH_PIN, self.always_on_top)
                    .on_hover_text("항상 위 고정")
                    .clicked()
                {
                    self.always_on_top = !self.always_on_top;
                    self.apply_viewport_layout(ctx);
                }
            });
        });
    }

    fn render_left_rail(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let running_count = self
            .swarm
            .workers
            .iter()
            .filter(|w| w.status == WorkerStatus::Running)
            .count();

        ui.vertical_centered(|ui| {
            ui.add_space(10.0);

            let new_btn = egui::Button::new(
                egui::RichText::new(ph::PLUS_CIRCLE)
                    .size(18.0)
                    .color(p.text_primary),
            )
            .fill(p.surface_elevated)
            .min_size(egui::vec2(36.0, 36.0))
            .rounding(egui::Rounding::same(10.0));
            if ui.add(new_btn).on_hover_text("새 채팅").clicked() {
                self.rail_view = RailView::Chat;
                let w = self.swarm.active_worker_mut();
                w.messages.clear();
                w.compaction_banner = None;
            }
            ui.add_space(6.0);

            let nav_items = [
                (
                    RailView::Swarm,
                    ph::USERS_THREE,
                    format!("4워커 스웜 (실행 중: {running_count}/4)"),
                ),
                (
                    RailView::Skills,
                    ph::BOOK_OPEN_TEXT,
                    "SKILL.md 로더".to_string(),
                ),
                (
                    RailView::History,
                    ph::CLOCK_COUNTER_CLOCKWISE,
                    "파일 변경 이력 · 1클릭 되돌리기".to_string(),
                ),
            ];

            for (view, icon, tip) in nav_items {
                let active = self.rail_view == view;
                let btn = egui::Button::new(
                    egui::RichText::new(icon)
                        .size(18.0)
                        .color(if active { p.accent } else { p.text_secondary }),
                )
                .fill(if active { p.accent_soft } else { p.surface })
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    if active {
                        p.accent
                    } else {
                        egui::Color32::TRANSPARENT
                    },
                ))
                .min_size(egui::vec2(36.0, 36.0))
                .rounding(egui::Rounding::same(10.0));

                if ui.add(btn).on_hover_text(tip).clicked() {
                    self.rail_view = if active { RailView::Chat } else { view };
                }
                ui.add_space(6.0);
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                let active = self.rail_view == RailView::Settings;
                let gear = egui::Button::new(
                    egui::RichText::new(ph::GEAR)
                        .size(18.0)
                        .color(if active { p.accent } else { p.text_secondary }),
                )
                .fill(if active { p.accent_soft } else { p.surface })
                .min_size(egui::vec2(36.0, 36.0))
                .rounding(egui::Rounding::same(10.0));
                if ui
                    .add(gear)
                    .on_hover_text("설정 (Gemini CLI · 로컬 API)")
                    .clicked()
                {
                    self.rail_view = if active {
                        RailView::Chat
                    } else {
                        RailView::Settings
                    };
                }
            });
        });
    }

    fn render_rail_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        match self.rail_view {
            RailView::Chat => {}
            RailView::Swarm => {
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("4워커 스웜 상태")
                                    .size(12.5)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            for idx in 0..self.swarm.workers.len() {
                                let w = &self.swarm.workers[idx];
                                let status_str = match w.status {
                                    WorkerStatus::Running => "실행 중",
                                    WorkerStatus::WaitingApproval => "승인 대기",
                                    WorkerStatus::Done => "완료",
                                    WorkerStatus::Error => "오류",
                                    _ => "대기",
                                };
                                let label = format!("{} ({status_str})", w.title);
                                if self
                                    .pill_button(ui, &label, self.swarm.active_index == idx)
                                    .clicked()
                                {
                                    self.swarm.active_index = idx;
                                }
                            }
                            if self.swarm.can_add_worker()
                                && self.pill_button(ui, "+ 워커 추가", false).clicked()
                            {
                                self.swarm.add_worker();
                            }
                        });
                    });
                ui.add_space(10.0);
            }
            RailView::Skills => {
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("SKILL.md 로더")
                                    .size(12.5)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            if self.skills.skills().is_empty() {
                                ui.label(
                                    egui::RichText::new(
                                        "~/.gemini/skills 또는 .agent/skills 에 SKILL.md 를 두면 자동 로드됩니다.",
                                    )
                                    .size(12.0)
                                    .color(p.text_secondary),
                                );
                            } else {
                                let items: Vec<(String, String)> = self
                                    .skills
                                    .skills()
                                    .iter()
                                    .map(|s| (s.name.clone(), s.description.clone()))
                                    .collect();
                                for (name, desc) in items {
                                    let active =
                                        self.selected_skill.as_deref() == Some(name.as_str());
                                    if self
                                        .pill_button(ui, &format!("/{name}"), active)
                                        .on_hover_text(desc)
                                        .clicked()
                                    {
                                        self.selected_skill =
                                            if active { None } else { Some(name) };
                                    }
                                }
                            }
                        });
                    });
                ui.add_space(10.0);
            }
            RailView::History => {
                let mut do_undo = false;
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("파일 변경 이력")
                                    .size(12.5)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if self
                                        .pill_button(
                                            ui,
                                            &format!(
                                                "{} 마지막 변경 되돌리기",
                                                ph::ARROW_COUNTER_CLOCKWISE
                                            ),
                                            false,
                                        )
                                        .clicked()
                                    {
                                        do_undo = true;
                                    }
                                },
                            );
                        });
                        if self.change_history.is_empty() {
                            ui.label(
                                egui::RichText::new("아직 수정된 파일이 없습니다.")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                        } else {
                            for item in self.change_history.iter().rev().take(6) {
                                ui.label(
                                    egui::RichText::new(format!("• {item}"))
                                        .monospace()
                                        .size(11.5)
                                        .color(p.text_secondary),
                                );
                            }
                        }
                    });
                if do_undo {
                    if let Some(ref tools) = self.tools {
                        match tools.undo_last_checkpoint() {
                            Ok(msg) => self.status_toast = Some(msg),
                            Err(e) => self.status_toast = Some(format!("되돌리기 실패: {e}")),
                        }
                    }
                }
                ui.add_space(10.0);
            }
            RailView::Settings => {
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .rounding(egui::Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(14.0))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("설정 · 백엔드 연결")
                                .size(13.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            let status = if self.gemini_cli_available {
                                "Gemini CLI 연결됨"
                            } else {
                                "Gemini CLI 미설치:"
                            };
                            ui.label(egui::RichText::new(status).size(12.0).color(
                                if self.gemini_cli_available {
                                    p.success
                                } else {
                                    p.warning
                                },
                            ));
                            if !self.gemini_cli_available {
                                ui.label(
                                    egui::RichText::new(GEMINI_CLI_INSTALL_CMD)
                                        .monospace()
                                        .size(11.5)
                                        .color(p.text_secondary),
                                );
                                if self.pill_button(ui, "명령 복사", false).clicked() {
                                    ui.output_mut(|o| {
                                        o.copied_text = GEMINI_CLI_INSTALL_CMD.to_string();
                                    });
                                    self.status_toast = Some("설치 명령을 복사했습니다.".into());
                                }
                                if self.pill_button(ui, "재확인", false).clicked() {
                                    self.gemini_cli_available =
                                        GeminiCliBackend::default().resolve_binary().is_ok();
                                }
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("로컬 OpenAI URL")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.local_config.base_url)
                                    .desired_width(240.0),
                            );
                            ui.label(
                                egui::RichText::new("모델")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.local_config.model)
                                    .desired_width(140.0),
                            );
                        });
                    });
                ui.add_space(10.0);
            }
        }
    }

    fn render_welcome_cards(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let mut quick_prompt: Option<String> = None;

        ui.add_space(76.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("무엇을 도와드릴까요?")
                    .size(24.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "파일·이미지를 끌어다 놓거나 아래 빠른 시작 카드를 눌러 시작하세요",
                )
                .size(13.0)
                .color(p.text_secondary),
            );
            ui.add_space(28.0);

            let cards = [
                (
                    ph::CODE,
                    "코드 리뷰",
                    "변경된 파일의 버그·성능·보안 점검",
                    "현재 워크스페이스의 핵심 소스 코드를 리뷰하고 개선점을 정리해 줘.",
                ),
                (
                    ph::BUG,
                    "버그 수정",
                    "오류 원인 추적 및 최소 패치 제안",
                    "에러 로그나 테스트 실패 원인을 분석하고 안전한 수정 패치를 제안해 줘.",
                ),
                (
                    ph::FOLDER_OPEN,
                    "폴더 분석",
                    "프로젝트 구조·아키텍처 한눈에 파악",
                    "현재 프로젝트 폴더 구조와 핵심 모듈 역할을 간결하게 요약해 줘.",
                ),
            ];

            let card_w = ((ui.available_width() - 48.0) / 3.0).clamp(170.0, 240.0);
            ui.horizontal(|ui| {
                let total_w = card_w * 3.0 + 24.0;
                let side_pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                ui.add_space(side_pad);

                for (icon, title, desc, prompt) in cards {
                    let frame_resp = egui::Frame::none()
                        .fill(p.surface)
                        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 32.0);
                            ui.set_min_height(92.0);
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(icon).size(20.0).color(p.accent));
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new(title)
                                        .size(14.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(desc)
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                            });
                        });

                    let interact = ui.interact(
                        frame_resp.response.rect,
                        ui.id().with(title),
                        egui::Sense::click(),
                    );
                    if interact.hovered() {
                        ui.painter().rect_stroke(
                            frame_resp.response.rect,
                            12.0,
                            egui::Stroke::new(1.0_f32, p.border),
                        );
                    }
                    if interact.clicked() {
                        quick_prompt = Some(prompt.to_string());
                    }
                    ui.add_space(12.0);
                }
            });
        });

        if let Some(prompt) = quick_prompt {
            self.input_text = prompt;
            self.dispatch_user_message(ctx);
        }
    }

    fn render_chat_stream(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette;
        let mut approve_cmd: Option<String> = None;
        let mut reject_approval = false;
        let mut trigger_stop = false;

        if self.swarm.active_worker().messages.is_empty() {
            self.render_welcome_cards(ui, ctx);
            return;
        }

        let worker = self.swarm.active_worker();
        if let Some(ref banner) = worker.compaction_banner {
            egui::Frame::none()
                .fill(p.accent_soft)
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(banner).size(11.5).color(p.text_primary));
                });
            ui.add_space(8.0);
        }

        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (idx, msg) in worker.messages.iter().enumerate() {
                    if idx > 0 {
                        ui.add_space(12.0);
                    }
                    match msg.role {
                        MessageRole::User => {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                                egui::Frame::none()
                                    .fill(p.user_bubble)
                                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                                    .rounding(egui::Rounding::same(12.0))
                                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width() * 0.78);
                                        ui.label(
                                            egui::RichText::new(&msg.content)
                                                .size(13.5)
                                                .color(p.text_primary),
                                        );
                                    });
                            });
                        }
                        MessageRole::Assistant => {
                            egui::Frame::none()
                                .fill(p.surface)
                                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                                .rounding(egui::Rounding::same(12.0))
                                .inner_margin(egui::Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{} Gemini", ph::SPARKLE))
                                            .size(12.0)
                                            .strong()
                                            .color(p.accent),
                                    );
                                    ui.add_space(6.0);
                                    render_rich_markdown(ui, &msg.content, &p);
                                });
                        }
                        MessageRole::Tool | MessageRole::System => {
                            egui::Frame::none()
                                .fill(p.surface)
                                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(egui::Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&msg.content)
                                            .monospace()
                                            .size(11.5)
                                            .color(p.text_secondary),
                                    );
                                });
                        }
                    }
                }

                if let Some(ref pending) = worker.pending_approval {
                    ui.add_space(12.0);
                    egui::Frame::none()
                        .fill(p.danger_bg)
                        .stroke(egui::Stroke::new(1.0_f32, p.danger))
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::same(14.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("위험/비신뢰 명령 승인 필요")
                                    .size(12.5)
                                    .strong()
                                    .color(p.danger),
                            );
                            ui.label(
                                egui::RichText::new(&pending.reason)
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(&pending.command)
                                    .monospace()
                                    .size(12.0)
                                    .color(p.text_primary),
                            );
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("허용").color(p.success),
                                        )
                                        .fill(p.surface_elevated)
                                        .rounding(egui::Rounding::same(10.0)),
                                    )
                                    .clicked()
                                {
                                    approve_cmd = Some(pending.command.clone());
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new("거부").color(p.danger),
                                        )
                                        .fill(p.surface_elevated)
                                        .rounding(egui::Rounding::same(10.0)),
                                    )
                                    .clicked()
                                {
                                    reject_approval = true;
                                }
                            });
                        });
                }

                if worker.status == WorkerStatus::Running {
                    ui.add_space(10.0);
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(format!("{} 중단", ph::STOP_CIRCLE))
                                    .size(12.0)
                                    .color(p.danger),
                            )
                            .fill(p.danger_bg)
                            .stroke(egui::Stroke::new(1.0_f32, p.danger))
                            .rounding(egui::Rounding::same(10.0)),
                        )
                        .clicked()
                    {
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
            ] {
                if self
                    .pill_button(ui, label, self.inspector_tab == tab)
                    .clicked()
                {
                    self.inspector_tab = tab;
                }
            }
        });
        ui.add_space(10.0);

        match self.inspector_tab {
            InspectorTab::Diff => {
                if let Some(ref diff) = self.swarm.active_worker().last_diff {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&diff.path)
                                .size(12.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.pill_button(ui, "되돌리기", false).clicked() {
                                trigger_undo = true;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    egui::ScrollArea::both().show(ui, |ui| {
                        for line in diff.unified_diff.lines() {
                            let color = if line.starts_with('+') && !line.starts_with("+++") {
                                p.diff_add
                            } else if line.starts_with('-') && !line.starts_with("---") {
                                p.diff_del
                            } else {
                                p.text_secondary
                            };
                            ui.label(
                                egui::RichText::new(line)
                                    .monospace()
                                    .size(11.5)
                                    .color(color),
                            );
                        }
                    });
                } else {
                    ui.label(
                        egui::RichText::new("파일 수정 시 Unified Diff와 1클릭 되돌리기가 표시됩니다.")
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                }
            }
            InspectorTab::Terminal => {
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.terminal_cmd)
                            .desired_width(ui.available_width() - 60.0)
                            .hint_text("샌드박스 명령 실행..."),
                    );
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if self.pill_button(ui, "실행", false).clicked() || enter {
                        let c = self.terminal_cmd.trim().to_string();
                        if !c.is_empty() {
                            run_term_cmd = Some(c);
                            self.terminal_cmd.clear();
                        }
                    }
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        let logs = &self.swarm.active_worker().tool_logs;
                        if logs.is_empty() {
                            ui.label(
                                egui::RichText::new("도구 및 터미널 로그가 여기에 표시됩니다.")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                        } else {
                            for log in logs {
                                ui.label(
                                    egui::RichText::new(log)
                                        .monospace()
                                        .size(11.5)
                                        .color(p.text_secondary),
                                );
                                ui.add_space(4.0);
                            }
                        }
                    });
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
                            let img = egui::Image::new(tex)
                                .max_size(egui::vec2(120.0, 84.0))
                                .rounding(egui::Rounding::same(10.0));
                            let resp = ui
                                .add(img)
                                .on_hover_text("클릭: 크게 보기 · 우클릭: 제거");
                            if resp.clicked() {
                                open_path = Some(att.path.clone());
                            }
                            if resp.secondary_clicked() {
                                remove_idx = Some(idx);
                            }
                            continue;
                        }
                    }

                    egui::Frame::none()
                        .fill(p.surface_elevated)
                        .stroke(egui::Stroke::new(1.0_f32, p.border))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&att.file_name)
                                        .size(11.5)
                                        .color(p.text_primary),
                                );
                                if ui
                                    .small_button(
                                        egui::RichText::new(ph::X)
                                            .size(11.0)
                                            .color(p.text_secondary),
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
            ui.add_space(8.0);
        }

        let line_count = self.input_text.lines().count().clamp(2, 6);
        egui::Frame::none()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0_f32, p.border))
            .rounding(egui::Rounding::same(12.0))
            .inner_margin(egui::Margin::same(14.0))
            .show(ui, |ui| {
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut self.input_text)
                        .frame(false)
                        .desired_rows(line_count)
                        .desired_width(ui.available_width())
                        .text_color(p.text_primary)
                        .hint_text(
                            egui::RichText::new(
                                "메시지를 입력하세요... (Ctrl+Enter 전송 · 파일 드래그 앤 드랍)",
                            )
                            .color(p.text_secondary),
                        ),
                );

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if self
                        .pill_button(ui, ph::PLUS, false)
                        .on_hover_text("파일 · 이미지 · 영상 첨부")
                        .clicked()
                    {
                        if let Some(picked) = pick_file_native() {
                            self.attach_path(ctx, &picked);
                        }
                    }

                    let current_model_name = MODEL_OPTIONS[self.selected_model_idx].0;
                    egui::ComboBox::from_id_salt("composer_model_chip")
                        .selected_text(
                            egui::RichText::new(current_model_name)
                                .size(12.0)
                                .color(p.text_primary),
                        )
                        .width(142.0)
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

                    if self
                        .pill_button(ui, "단독", self.exec_mode == ExecutionMode::Solo)
                        .clicked()
                    {
                        self.exec_mode = ExecutionMode::Solo;
                    }
                    if self
                        .pill_button(ui, "4워커 스웜", self.exec_mode == ExecutionMode::Swarm4)
                        .clicked()
                    {
                        self.exec_mode = ExecutionMode::Swarm4;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let enter_send = resp.has_focus()
                            && ctx.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl);

                        let send_btn = egui::Button::new(
                            egui::RichText::new(ph::ARROW_UP)
                                .size(15.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(p.accent)
                        .min_size(egui::vec2(34.0, 30.0))
                        .rounding(egui::Rounding::same(10.0));

                        if ui
                            .add(send_btn)
                            .on_hover_text("보내기 (Ctrl+Enter)")
                            .clicked()
                            || enter_send
                        {
                            self.dispatch_user_message(ctx);
                        }

                        if self
                            .pill_button(ui, ph::MICROPHONE, false)
                            .on_hover_text("음성 입력 (Windows: Win+H)")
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
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(toast)
                    .size(11.0)
                    .color(p.text_secondary),
            );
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
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(egui::Margin::symmetric(14.0, 8.0)),
            )
            .show(ctx, |ui| {
                self.render_top_bar(ui, ctx);
            });

        egui::SidePanel::left("left_icon_rail")
            .exact_width(52.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(egui::Margin::symmetric(6.0, 8.0)),
            )
            .show(ctx, |ui| {
                self.render_left_rail(ui);
            });

        let wide_enough = ctx.screen_rect().width() >= 760.0;
        if self.show_inspector && wide_enough {
            egui::SidePanel::right("right_inspector")
                .default_width(330.0)
                .width_range(250.0..=520.0)
                .resizable(true)
                .show_separator_line(false)
                .frame(
                    egui::Frame::none()
                        .fill(p.surface)
                        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                        .inner_margin(egui::Margin::same(14.0)),
                )
                .show(ctx, |ui| {
                    self.render_right_inspector(ui);
                });
        }

        egui::TopBottomPanel::bottom("bottom_composer")
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(24.0, 14.0)),
            )
            .show(ctx, |ui| {
                self.render_composer(ui, ctx);
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::symmetric(24.0, 14.0)),
            )
            .show(ctx, |ui| {
                self.render_rail_panel(ui);
                self.render_chat_stream(ui, ctx);
            });
    }
}
