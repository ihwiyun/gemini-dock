use crate::{
    exponential_backoff, BackendError, BackendFuture, BackendKind, ChatRequest, ContextManager,
    ModelBackend, StreamEvent, TokenBucketRateLimiter,
};
use dock_platform::apply_no_window_tokio;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

pub const ANTIGRAVITY_CLI_HINT: &str = "agy";
const MAX_STDERR_BYTES: u64 = 16 * 1024;

fn is_non_retryable_agy_error(detail: &str) -> bool {
    let lower = detail.to_ascii_lowercase();
    lower.contains("unauthenticated")
        || lower.contains("not logged in")
        || lower.contains("unknown option")
        || lower.contains("unknown flag")
        || lower.contains("invalid argument")
        || lower.contains("permission_denied")
}

/// Resolves the installed official `agy` CLI path (checking `PATH` and standard Windows locations).
pub fn resolved_agy_path() -> Option<PathBuf> {
    AntigravityCliBackend::default().resolve_binary().ok()
}

/// Official Antigravity CLI (`agy`) subprocess backend.
///
/// Invokes only the installed `agy` CLI binary without any token extraction or hooking.
pub struct AntigravityCliBackend {
    custom_path: Option<PathBuf>,
    rate_limiter: TokenBucketRateLimiter,
    max_retries: u32,
}

impl Default for AntigravityCliBackend {
    fn default() -> Self {
        Self::new(None)
    }
}

impl AntigravityCliBackend {
    pub fn new(custom_path: Option<PathBuf>) -> Self {
        Self {
            custom_path,
            rate_limiter: TokenBucketRateLimiter::new(5.0, 0.5),
            max_retries: 1,
        }
    }

    pub fn resolve_binary(&self) -> Result<PathBuf, BackendError> {
        if let Some(ref custom) = self.custom_path {
            if custom.exists() {
                return Ok(custom.clone());
            }
        }
        if let Ok(found) = which::which("agy") {
            return Ok(found);
        }
        #[cfg(target_os = "windows")]
        {
            for candidate in Self::windows_fallback_candidates() {
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
        }
        #[cfg(unix)]
        {
            for candidate in Self::unix_fallback_candidates() {
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
        }
        Err(BackendError::AntigravityCliNotFound)
    }

    #[cfg(unix)]
    fn unix_fallback_candidates() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                let h = PathBuf::from(home);
                paths.push(h.join(".local").join("bin").join("agy"));
                paths.push(h.join(".npm-global").join("bin").join("agy"));
                paths.push(h.join(".volta").join("bin").join("agy"));
                let agy_dir = h.join(".gemini").join("antigravity").join("bin");
                paths.push(agy_dir.join("agy"));
                let nvm_root = h.join(".nvm").join("versions").join("node");
                if let Ok(entries) = std::fs::read_dir(&nvm_root) {
                    let mut versions: Vec<PathBuf> = entries
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| p.is_dir())
                        .collect();
                    versions.sort();
                    for ver in versions.into_iter().rev() {
                        paths.push(ver.join("bin").join("agy"));
                    }
                }
            }
        }
        paths.push(PathBuf::from("/usr/local/bin/agy"));
        paths
    }

    fn prepend_binary_dir_to_path(cmd: &mut Command, binary: &std::path::Path) {
        if let Some(parent) = binary.parent() {
            let mut dirs = vec![parent.to_path_buf()];
            if let Some(existing) = std::env::var_os("PATH") {
                dirs.extend(std::env::split_paths(&existing));
            }
            if let Ok(joined) = std::env::join_paths(dirs) {
                cmd.env("PATH", joined);
            }
        }
    }

    #[cfg(any(target_os = "windows", test))]
    fn windows_fallback_candidates_from(
        localappdata: Option<&str>,
        appdata: Option<&str>,
        userprofile: Option<&str>,
    ) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Some(dir) = localappdata.filter(|s| !s.is_empty()) {
            let bin = PathBuf::from(dir)
                .join("Programs")
                .join("Antigravity")
                .join("bin");
            paths.push(bin.join("agy.cmd"));
            paths.push(bin.join("agy.exe"));
        }
        if let Some(dir) = appdata.filter(|s| !s.is_empty()) {
            paths.push(PathBuf::from(dir).join("npm").join("agy.cmd"));
        }
        if let Some(home) = userprofile.filter(|s| !s.is_empty()) {
            paths.push(
                PathBuf::from(home)
                    .join(".gemini")
                    .join("antigravity")
                    .join("bin")
                    .join("agy.exe"),
            );
        }
        paths
    }

    #[cfg(target_os = "windows")]
    fn windows_fallback_candidates() -> Vec<PathBuf> {
        let localappdata = std::env::var("LOCALAPPDATA").ok();
        let appdata = std::env::var("APPDATA").ok();
        let userprofile = std::env::var("USERPROFILE").ok();
        Self::windows_fallback_candidates_from(
            localappdata.as_deref(),
            appdata.as_deref(),
            userprofile.as_deref(),
        )
    }

    fn format_prompt(request: &ChatRequest) -> String {
        let mut out = String::new();
        if !request.attachments.is_empty() {
            out.push_str("[ATTACHMENTS]\n");
            for p in &request.attachments {
                out.push_str(&format!("- {}\n", p.display()));
            }
            out.push('\n');
        }
        for msg in &request.messages {
            let role = match msg.role {
                crate::MessageRole::System => "SYSTEM",
                crate::MessageRole::User => "USER",
                crate::MessageRole::Assistant => "ASSISTANT",
                crate::MessageRole::Tool => "TOOL",
            };
            out.push_str(&format!("[{role}]\n{}\n\n", msg.content));
        }
        out
    }
}

impl ModelBackend for AntigravityCliBackend {
    fn name(&self) -> &str {
        "Antigravity CLI (agy)"
    }

    fn kind(&self) -> BackendKind {
        BackendKind::AntigravityCli
    }

    fn send_message(
        &self,
        mut request: ChatRequest,
        tx: mpsc::Sender<StreamEvent>,
        cancel: Arc<AtomicBool>,
    ) -> BackendFuture<'_> {
        Box::pin(async move {
            let binary = self.resolve_binary()?;

            if let Err(wait) = self.rate_limiter.try_acquire() {
                tokio::time::sleep(wait).await;
            }

            let mut ctx_mgr = ContextManager::new(request.context_limit);
            if let Some(compacted) = ctx_mgr.compact_if_needed(&mut request.messages, 4) {
                let _ = tx
                    .send(StreamEvent::CompactionNotice {
                        before_tokens: compacted.before_tokens,
                        after_tokens: compacted.after_tokens,
                        summary: compacted.summary,
                    })
                    .await;
            }

            let prompt = Self::format_prompt(&request);
            let input_est = ContextManager::estimate_tokens(&prompt);
            let mut last_err: Option<String> = None;

            for attempt in 0..=self.max_retries {
                if cancel.load(Ordering::SeqCst) {
                    return Err(BackendError::Cancelled);
                }

                let mut cmd = Command::new(&binary);
                cmd.args(["-p", ""])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped());
                Self::prepend_binary_dir_to_path(&mut cmd, &binary);

                if let Some(ref cwd) = request.working_dir {
                    cmd.current_dir(cwd);
                }
                apply_no_window_tokio(&mut cmd);

                let mut child = match cmd.spawn() {
                    Ok(c) => c,
                    Err(e) => {
                        last_err = Some(e.to_string());
                        if attempt < self.max_retries {
                            tokio::time::sleep(exponential_backoff(attempt, 400, 3_000)).await;
                            continue;
                        }
                        break;
                    }
                };

                let stdin_task = child.stdin.take().map(|mut stdin| {
                    let bytes = prompt.as_bytes().to_vec();
                    tokio::spawn(async move {
                        let _ = stdin.write_all(&bytes).await;
                        let _ = stdin.shutdown().await;
                    })
                });

                let stderr_task = child.stderr.take().map(|stderr| {
                    tokio::spawn(async move {
                        let mut buf = Vec::new();
                        let mut limited = stderr.take(MAX_STDERR_BYTES);
                        let _ = limited.read_to_end(&mut buf).await;
                        buf
                    })
                });

                let stdout = child.stdout.take();
                let mut output_chars = 0usize;

                if let Some(out) = stdout {
                    let mut reader = BufReader::new(out).lines();
                    while let Ok(Some(line)) = reader.next_line().await {
                        if cancel.load(Ordering::SeqCst) {
                            let _ = child.kill().await;
                            if let Some(ref h) = stdin_task {
                                h.abort();
                            }
                            if let Some(ref h) = stderr_task {
                                h.abort();
                            }
                            return Err(BackendError::Cancelled);
                        }
                        output_chars += line.len() + 1;
                        let mut delta = line;
                        delta.push('\n');
                        if tx.send(StreamEvent::TextDelta(delta)).await.is_err() {
                            let _ = child.kill().await;
                            if let Some(ref h) = stdin_task {
                                h.abort();
                            }
                            if let Some(ref h) = stderr_task {
                                h.abort();
                            }
                            return Ok(());
                        }
                    }
                }

                if let Some(h) = stdin_task {
                    let _ = h.await;
                }
                let stderr_bytes = match stderr_task {
                    Some(h) => h.await.unwrap_or_default(),
                    None => Vec::new(),
                };

                let status = child.wait().await.map_err(|e| {
                    BackendError::Process(format!("failed waiting for agy CLI: {e}"))
                })?;

                if status.success() {
                    let output_est = (output_chars.div_ceil(4)).max(1) as u64;
                    let _ = tx
                        .send(StreamEvent::TokenUsage {
                            input_tokens: input_est,
                            output_tokens: output_est,
                            context_limit: request.context_limit,
                        })
                        .await;
                    let _ = tx.send(StreamEvent::Done).await;
                    return Ok(());
                } else {
                    let raw = String::from_utf8_lossy(&stderr_bytes);
                    let compact = raw.split_whitespace().collect::<Vec<_>>().join(" ");
                    let detail: String = compact.chars().take(400).collect();
                    let msg = if detail.is_empty() {
                        format!("agy CLI exited with status {status}")
                    } else {
                        format!("agy CLI exited with status {status}: {detail}")
                    };
                    last_err = Some(msg);
                    if is_non_retryable_agy_error(&detail) {
                        break;
                    }
                    if attempt < self.max_retries {
                        tokio::time::sleep(exponential_backoff(attempt, 500, 3_000)).await;
                        continue;
                    }
                }
            }

            let msg = last_err.unwrap_or_else(|| "unknown agy CLI failure".to_string());
            Err(BackendError::Process(msg))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_agy_fallback_candidates_cover_standard_locations() {
        let paths = AntigravityCliBackend::windows_fallback_candidates_from(
            Some("C:\\Users\\dev\\AppData\\Local"),
            Some("C:\\Users\\dev\\AppData\\Roaming"),
            Some("C:\\Users\\dev"),
        );
        assert_eq!(paths.len(), 4);
        assert!(paths[0].ends_with("agy.cmd"));
        assert!(paths[1].ends_with("agy.exe"));
        assert!(paths[2].ends_with("agy.cmd"));
        assert!(paths[3].ends_with("agy.exe"));
    }

    #[test]
    fn non_retryable_agy_errors_avoid_useless_retries() {
        assert!(is_non_retryable_agy_error("unknown option: -p"));
        assert!(is_non_retryable_agy_error("User not logged in"));
        assert!(!is_non_retryable_agy_error("temporary network reset"));
    }
}
