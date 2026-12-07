#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use dock_backend::{
    BackendKind, ChatMessage, ChatRequest, GeminiCliBackend, ModelBackend, OpenAiCompatBackend,
    OpenAiCompatConfig, StreamEvent, GEMINI_CLI_INSTALL_CMD,
};
use dock_core::{SkillLoader, SwarmManager, ToolOutput, ToolRegistry, WorkerStatus};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};
use tokio::sync::mpsc;

const DEFAULT_CONTEXT_LIMIT: u64 = 128_000;

struct SharedState {
    workspace_root: PathBuf,
    swarm: SwarmManager,
    tools: Option<ToolRegistry>,
    skills: SkillLoader,
    local_config: OpenAiCompatConfig,
    gemini_cli_available: bool,
    change_history: Vec<String>,
}

struct AppState(Arc<Mutex<SharedState>>);

#[derive(Serialize)]
struct WorkerSummary {
    id: usize,
    title: String,
    status: String,
    messages: Vec<ChatMessage>,
    tool_logs: Vec<String>,
    last_diff_path: Option<String>,
    last_diff: Option<String>,
    pending_cmd: Option<String>,
    pending_reason: Option<String>,
    context_pct: f32,
    compaction_count: u32,
    compaction_banner: Option<String>,
}

#[derive(Serialize)]
struct SkillDto {
    name: String,
    description: String,
}

#[derive(Serialize)]
struct SnapshotDto {
    gemini_cli_available: bool,
    install_cmd: String,
    active_worker_index: usize,
    workers: Vec<WorkerSummary>,
    skills: Vec<SkillDto>,
    change_history: Vec<String>,
    local_base_url: String,
    local_model: String,
}

#[derive(Serialize, Clone)]
struct ChatStreamPayload {
    worker_id: usize,
    kind: String,
    text: Option<String>,
    context_pct: Option<f32>,
}

#[derive(Deserialize)]
struct SendPayload {
    prompt: String,
    model_id: String,
    swarm_mode: bool,
    skill_name: Option<String>,
    attachments: Vec<String>,
}

fn build_snapshot(s: &SharedState) -> SnapshotDto {
    let workers = s
        .swarm
        .workers
        .iter()
        .map(|w| WorkerSummary {
            id: w.id,
            title: w.title.clone(),
            status: format!("{:?}", w.status),
            messages: w.messages.clone(),
            tool_logs: w.tool_logs.clone(),
            last_diff_path: w.last_diff.as_ref().map(|d| d.path.clone()),
            last_diff: w.last_diff.as_ref().map(|d| d.unified_diff.clone()),
            pending_cmd: w.pending_approval.as_ref().map(|p| p.command.clone()),
            pending_reason: w.pending_approval.as_ref().map(|p| p.reason.clone()),
            context_pct: w.context_mgr.usage_percent(),
            compaction_count: w.context_mgr.compaction_count,
            compaction_banner: w.compaction_banner.clone(),
        })
        .collect();

    let skills = s
        .skills
        .skills()
        .iter()
        .map(|sk| SkillDto {
            name: sk.name.clone(),
            description: sk.description.clone(),
        })
        .collect();

    SnapshotDto {
        gemini_cli_available: s.gemini_cli_available,
        install_cmd: GEMINI_CLI_INSTALL_CMD.to_string(),
        active_worker_index: s.swarm.active_index,
        workers,
        skills,
        change_history: s.change_history.clone(),
        local_base_url: s.local_config.base_url.clone(),
        local_model: s.local_config.model.clone(),
    }
}

#[tauri::command]
fn get_app_state(state: State<'_, AppState>) -> Result<SnapshotDto, String> {
    let guard = state.0.lock().map_err(|e| e.to_string())?;
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn refresh_cli_status(state: State<'_, AppState>) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    guard.gemini_cli_available = GeminiCliBackend::default().resolve_binary().is_ok();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn new_chat(state: State<'_, AppState>) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    let w = guard.swarm.active_worker_mut();
    w.messages.clear();
    w.compaction_banner = None;
    w.pending_approval = None;
    w.status = WorkerStatus::Idle;
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn add_worker(state: State<'_, AppState>) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    guard.swarm.add_worker();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn switch_worker(state: State<'_, AppState>, index: usize) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    if index < guard.swarm.workers.len() {
        guard.swarm.active_index = index;
    }
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn stop_worker(state: State<'_, AppState>) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    guard.swarm.stop_active();
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn update_local_config(
    state: State<'_, AppState>,
    base_url: String,
    model: String,
) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    guard.local_config.base_url = base_url;
    guard.local_config.model = model;
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn run_shell_command(
    state: State<'_, AppState>,
    command: String,
    approved: bool,
) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    let result = {
        let Some(ref tools) = guard.tools else {
            return Err("ToolRegistry not initialized".into());
        };
        tools.run_shell(&command, approved, 512, 15_000)
    };

    match result {
        Ok(ToolOutput::PendingApproval { command, reason }) => {
            let w = guard.swarm.active_worker_mut();
            w.status = WorkerStatus::WaitingApproval;
            w.pending_approval = Some(dock_core::swarm::PendingApproval { command, reason });
        }
        Ok(ToolOutput::Text(out)) => {
            let w = guard.swarm.active_worker_mut();
            w.pending_approval = None;
            w.status = WorkerStatus::Done;
            w.tool_logs.push(format!("$ {command}\n{out}"));
        }
        Ok(ToolOutput::Patch(patch)) => {
            let path_str = patch.path.display().to_string();
            guard.change_history.push(path_str.clone());
            let w = guard.swarm.active_worker_mut();
            w.last_diff = Some(dock_core::swarm::DiffPreview {
                path: path_str,
                unified_diff: patch.unified_diff,
            });
        }
        Err(e) => {
            let w = guard.swarm.active_worker_mut();
            w.status = WorkerStatus::Error;
            w.tool_logs.push(format!("[error] {e}"));
        }
    }
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn reject_pending_command(state: State<'_, AppState>) -> Result<SnapshotDto, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    let w = guard.swarm.active_worker_mut();
    w.pending_approval = None;
    w.status = WorkerStatus::Idle;
    Ok(build_snapshot(&guard))
}

#[tauri::command]
fn undo_last_change(state: State<'_, AppState>) -> Result<String, String> {
    let guard = state.0.lock().map_err(|e| e.to_string())?;
    let Some(ref tools) = guard.tools else {
        return Err("ToolRegistry not initialized".into());
    };
    tools.undo_last_checkpoint().map_err(|e| e.to_string())
}

#[tauri::command]
fn send_message(
    app: AppHandle,
    state: State<'_, AppState>,
    payload: SendPayload,
) -> Result<SnapshotDto, String> {
    let state_arc = Arc::clone(&state.0);
    let (worker_id, request, cancel, backend_kind, local_cfg, snapshot) = {
        let mut guard = state_arc.lock().map_err(|e| e.to_string())?;

        if payload.swarm_mode
            && guard.swarm.active_worker().status == WorkerStatus::Running
            && guard.swarm.can_add_worker()
        {
            guard.swarm.add_worker();
        }

        let mut final_prompt = String::new();
        if !payload.attachments.is_empty() {
            final_prompt.push_str("### Attached Files\n");
            for a in &payload.attachments {
                final_prompt.push_str(&format!("- `{a}`\n"));
            }
            final_prompt.push('\n');
        }
        if let Some(ref sk) = payload.skill_name {
            if let Some(injected) = guard.skills.inject_skill(sk, &payload.prompt) {
                final_prompt.push_str(&injected);
            } else {
                final_prompt.push_str(&payload.prompt);
            }
        } else {
            final_prompt.push_str(&payload.prompt);
        }

        let worker_id = guard.swarm.active_index;
        let workspace_root = guard.workspace_root.clone();
        let local_cfg = guard.local_config.clone();

        let w = guard.swarm.active_worker_mut();
        w.reset_cancel();
        w.status = WorkerStatus::Running;
        w.messages.push(ChatMessage::user(final_prompt));

        let is_local = payload.model_id == "local";
        let backend_kind = if is_local {
            BackendKind::LocalOpenAi
        } else {
            BackendKind::GeminiCli
        };
        let req = ChatRequest {
            messages: w.messages.clone(),
            model: if is_local {
                Some(local_cfg.model.clone())
            } else {
                Some(payload.model_id.clone())
            },
            working_dir: Some(workspace_root),
            context_limit: w.context_mgr.context_limit,
        };
        let cancel = Arc::clone(&w.cancel_flag);
        let snap = build_snapshot(&guard);
        (worker_id, req, cancel, backend_kind, local_cfg, snap)
    };

    tauri::async_runtime::spawn(async move {
        let backend: Arc<dyn ModelBackend> = match backend_kind {
            BackendKind::GeminiCli => Arc::new(GeminiCliBackend::default()),
            BackendKind::LocalOpenAi => Arc::new(OpenAiCompatBackend::new(local_cfg)),
        };

        let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);
        let state_bg = Arc::clone(&state_arc);
        let app_bg = app.clone();

        let consumer = tokio::spawn(async move {
            while let Some(ev) = rx.recv().await {
                let (kind, text, ctx_pct) = {
                    let mut guard = state_bg.lock().unwrap_or_else(|p| p.into_inner());
                    let k = match &ev {
                        StreamEvent::TextDelta(t) => ("delta", Some(t.clone())),
                        StreamEvent::CompactionNotice { summary, .. } => {
                            ("compaction", Some(summary.clone()))
                        }
                        StreamEvent::Done => ("done", None),
                        StreamEvent::Error(e) => ("error", Some(e.clone())),
                        _ => ("meta", None),
                    };
                    let mut pct = None;
                    if let Some(w) = guard.swarm.workers.get_mut(worker_id) {
                        w.apply_event(ev);
                        pct = Some(w.context_mgr.usage_percent());
                    }
                    (k.0.to_string(), k.1, pct)
                };
                let _ = app_bg.emit(
                    "chat-event",
                    ChatStreamPayload {
                        worker_id,
                        kind,
                        text,
                        context_pct: ctx_pct,
                    },
                );
            }
        });

        if let Err(err) = backend.send_message(request, tx, cancel).await {
            let mut guard = state_arc.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(w) = guard.swarm.workers.get_mut(worker_id) {
                w.apply_event(StreamEvent::Error(err.to_string()));
            }
            let _ = app.emit(
                "chat-event",
                ChatStreamPayload {
                    worker_id,
                    kind: "error".into(),
                    text: Some(err.to_string()),
                    context_pct: None,
                },
            );
        }
        let _ = consumer.await;
    });

    Ok(snapshot)
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gemini_dock=info".into()),
        )
        .init();

    let workspace_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let gemini_cli_available = GeminiCliBackend::default().resolve_binary().is_ok();
    let tools = ToolRegistry::new(&workspace_root).ok();
    let mut skills = SkillLoader::new();
    skills.scan_default_roots(&workspace_root, None);

    let shared = AppState(Arc::new(Mutex::new(SharedState {
        workspace_root,
        swarm: SwarmManager::new(DEFAULT_CONTEXT_LIMIT),
        tools,
        skills,
        local_config: OpenAiCompatConfig::default(),
        gemini_cli_available,
        change_history: Vec::new(),
    })));

    tauri::Builder::default()
        .manage(shared)
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            refresh_cli_status,
            new_chat,
            add_worker,
            switch_worker,
            stop_worker,
            update_local_config,
            run_shell_command,
            reject_pending_command,
            undo_last_change,
            send_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running gemini-dock Tauri application");
}
