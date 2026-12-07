pub type WorkerEventChannel = (
    mpsc::Sender<(usize, StreamEvent)>,
    mpsc::Receiver<(usize, StreamEvent)>,
);

use dock_backend::{ChatMessage, ContextManager, StreamEvent};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::{mpsc, Mutex as AsyncMutex};

/// Maximum number of concurrent parallel swarm workers in the sidebar.
pub const MAX_WORKERS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerStatus {
    Idle,
    Running,
    WaitingApproval,
    Done,
    Cancelled,
    Error,
}

#[derive(Debug, Clone)]
pub struct PendingApproval {
    pub command: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct DiffPreview {
    pub path: String,
    pub reason: String,
    pub unified_diff: String,
}

#[derive(Debug, Clone)]
pub struct WorkerSession {
    pub id: usize,
    pub title: String,
    pub status: WorkerStatus,
    pub messages: Vec<ChatMessage>,
    pub tool_logs: Vec<String>,
    pub last_diff: Option<DiffPreview>,
    pub pending_approval: Option<PendingApproval>,
    pub context_mgr: ContextManager,
    pub compaction_banner: Option<String>,
    pub cancel_flag: Arc<AtomicBool>,
    pub steer_queue: Vec<String>,
    pub active_activity: Option<String>,
    pub started_at: Option<Instant>,
    pub session_db_id: Option<i64>,
}

impl WorkerSession {
    pub fn new(id: usize, title: impl Into<String>, context_limit: u64) -> Self {
        Self {
            id,
            title: title.into(),
            status: WorkerStatus::Idle,
            messages: Vec::new(),
            tool_logs: Vec::new(),
            last_diff: None,
            pending_approval: None,
            context_mgr: ContextManager::new(context_limit),
            compaction_banner: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            steer_queue: Vec::new(),
            active_activity: None,
            started_at: None,
            session_db_id: None,
        }
    }

    pub fn request_stop(&mut self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.status = WorkerStatus::Cancelled;
        self.active_activity = None;
        self.started_at = None;
    }

    pub fn reset_cancel(&mut self) {
        self.cancel_flag = Arc::new(AtomicBool::new(false));
    }

    pub fn enqueue_steer(&mut self, note: String) {
        self.steer_queue.push(note);
    }

    pub fn elapsed_secs(&self) -> f32 {
        self.started_at
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.0)
    }

    pub fn apply_event(&mut self, event: StreamEvent) {
        match event {
            StreamEvent::TextDelta(delta) => {
                if let Some(last) = self.messages.last_mut() {
                    if last.role == dock_backend::MessageRole::Assistant {
                        last.content.push_str(&delta);
                        return;
                    }
                }
                self.messages.push(ChatMessage::assistant(delta));
            }
            StreamEvent::ToolCall {
                id,
                name,
                arguments,
            } => {
                self.active_activity = Some(name.clone());
                self.tool_logs
                    .push(format!("[tool:{id}] {name}({arguments})"));
            }
            StreamEvent::TokenUsage {
                input_tokens,
                output_tokens,
                context_limit,
            } => {
                self.context_mgr.context_limit = context_limit.max(1024);
                self.context_mgr.record_usage(input_tokens, output_tokens);
            }
            StreamEvent::CompactionNotice { summary, .. } => {
                self.compaction_banner = Some(summary.clone());
                self.tool_logs.push(format!("[compaction] {summary}"));
            }
            StreamEvent::FallbackNotice { from, to, reason } => {
                let notice = format!("[fallback] {from} -> {to} ({reason})");
                self.compaction_banner = Some(notice.clone());
                self.tool_logs.push(notice);
            }
            StreamEvent::Done => {
                if self.status == WorkerStatus::Running {
                    self.status = WorkerStatus::Done;
                }
                self.active_activity = None;
                self.started_at = None;
            }
            StreamEvent::Error(err) => {
                self.status = WorkerStatus::Error;
                self.active_activity = None;
                self.started_at = None;
                self.tool_logs.push(format!("[error] {err}"));
                self.messages
                    .push(ChatMessage::assistant(format!("Error: {err}")));
            }
        }
    }
}

/// Per-file async mutex table that prevents two swarm workers from mutating the same file concurrently.
#[derive(Debug, Default, Clone)]
pub struct FileLockTable {
    locks: Arc<Mutex<HashMap<PathBuf, Arc<AsyncMutex<()>>>>>,
}

impl FileLockTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lock_for(&self, path: &Path) -> Arc<AsyncMutex<()>> {
        let normalized = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let mut guard = self.locks.lock().unwrap_or_else(|p| p.into_inner());
        Arc::clone(
            guard
                .entry(normalized)
                .or_insert_with(|| Arc::new(AsyncMutex::new(()))),
        )
    }
}

/// Manages up to `MAX_WORKERS` (4) parallel sidebar worker sessions + shared file lock table.
pub struct SwarmManager {
    pub workers: Vec<WorkerSession>,
    pub active_index: usize,
    pub file_locks: FileLockTable,
    pub context_limit: u64,
}

impl SwarmManager {
    pub fn new(context_limit: u64) -> Self {
        Self {
            workers: vec![WorkerSession::new(0, "Worker 1", context_limit)],
            active_index: 0,
            file_locks: FileLockTable::new(),
            context_limit,
        }
    }

    pub fn active_worker(&self) -> &WorkerSession {
        &self.workers[self.active_index]
    }

    pub fn active_worker_mut(&mut self) -> &mut WorkerSession {
        &mut self.workers[self.active_index]
    }

    pub fn can_add_worker(&self) -> bool {
        self.workers.len() < MAX_WORKERS
    }

    pub fn add_worker(&mut self) -> Option<usize> {
        if !self.can_add_worker() {
            return None;
        }
        let id = self.workers.len();
        self.workers.push(WorkerSession::new(
            id,
            format!("Worker {}", id + 1),
            self.context_limit,
        ));
        self.active_index = id;
        Some(id)
    }

    pub fn stop_active(&mut self) {
        self.active_worker_mut().request_stop();
    }

    /// Helper for creating an async event channel scoped to a worker.
    pub fn event_channel() -> WorkerEventChannel {
        mpsc::channel(256)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn swarm_caps_at_four_workers_and_serializes_same_file_lock() {
        let mut swarm = SwarmManager::new(128_000);
        assert_eq!(swarm.workers.len(), 1);
        assert!(swarm.add_worker().is_some());
        assert!(swarm.add_worker().is_some());
        assert!(swarm.add_worker().is_some());
        assert!(swarm.add_worker().is_none());
        assert_eq!(swarm.workers.len(), MAX_WORKERS);

        let lock_a = swarm.file_locks.lock_for(Path::new("Cargo.toml"));
        let lock_b = swarm.file_locks.lock_for(Path::new("Cargo.toml"));
        assert!(Arc::ptr_eq(&lock_a, &lock_b));
    }
}
