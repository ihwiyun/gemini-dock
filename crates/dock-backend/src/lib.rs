//! Model backend abstraction, rate limiting, token accounting, and automatic context compaction.
//!
//! Strictly complies with Google Terms of Service:
//! - Backend A (`GeminiCliBackend`) only invokes the official open-source `@google/gemini-cli`
//!   subprocess without any OAuth token extraction or private API hooking.
//! - Backend B (`OpenAiCompatBackend`) talks to a user-configured local OpenAI-compatible endpoint.

pub mod compaction;
pub mod gemini_cli;
pub mod openai_compat;

use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::sync::mpsc;

pub use compaction::{CompactionResult, ContextManager, DEFAULT_COMPACTION_THRESHOLD};
pub use gemini_cli::{GeminiCliBackend, GEMINI_CLI_INSTALL_CMD};
pub use openai_compat::{OpenAiCompatBackend, OpenAiCompatConfig};

#[derive(Debug, Error)]
pub enum BackendError {
    #[error("Gemini CLI not found. Install with: {install_cmd}")]
    GeminiCliNotFound { install_cmd: String },
    #[error("rate limit exceeded; retry after {retry_after_ms} ms")]
    RateLimited { retry_after_ms: u64 },
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("process execution failed: {0}")]
    Process(String),
    #[error("request cancelled by user")]
    Cancelled,
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendKind {
    GeminiCli,
    LocalOpenAi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::System,
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::User,
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: content.into(),
        }
    }

    pub fn tool(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Tool,
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub model: Option<String>,
    pub working_dir: Option<std::path::PathBuf>,
    pub context_limit: u64,
}

/// Streaming events emitted by any `ModelBackend`.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    TextDelta(String),
    ToolCall {
        id: String,
        name: String,
        arguments: serde_json::Value,
    },
    TokenUsage {
        input_tokens: u64,
        output_tokens: u64,
        context_limit: u64,
    },
    CompactionNotice {
        before_tokens: u64,
        after_tokens: u64,
        summary: String,
    },
    Done,
    Error(String),
}

pub type BackendFuture<'a> = Pin<Box<dyn Future<Output = Result<(), BackendError>> + Send + 'a>>;

/// Unified asynchronous streaming interface implemented by all backends.
pub trait ModelBackend: Send + Sync {
    fn name(&self) -> &str;
    fn kind(&self) -> BackendKind;
    fn send_message(
        &self,
        request: ChatRequest,
        tx: mpsc::Sender<StreamEvent>,
        cancel: Arc<AtomicBool>,
    ) -> BackendFuture<'_>;
}

/// Token-bucket rate limiter to prevent burst spamming of CLI or API endpoints.
pub struct TokenBucketRateLimiter {
    capacity: f64,
    refill_per_sec: f64,
    state: Mutex<(f64, Instant)>,
}

impl TokenBucketRateLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            capacity: capacity.max(1.0),
            refill_per_sec: refill_per_sec.max(0.05),
            state: Mutex::new((capacity.max(1.0), Instant::now())),
        }
    }

    /// Consumes 1 token or returns the required wait duration.
    pub fn try_acquire(&self) -> Result<(), Duration> {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        let now = Instant::now();
        let elapsed = now.duration_since(guard.1).as_secs_f64();
        guard.0 = (guard.0 + elapsed * self.refill_per_sec).min(self.capacity);
        guard.1 = now;

        if guard.0 >= 1.0 {
            guard.0 -= 1.0;
            Ok(())
        } else {
            let needed = (1.0 - guard.0) / self.refill_per_sec;
            Err(Duration::from_secs_f64(needed.max(0.05)))
        }
    }
}

/// Computes bounded exponential backoff duration for retry attempt `attempt` (0-indexed).
pub fn exponential_backoff(attempt: u32, base_ms: u64, max_ms: u64) -> Duration {
    let shift = attempt.min(10);
    let delay = base_ms.saturating_mul(1u64 << shift).min(max_ms);
    Duration::from_millis(delay)
}
