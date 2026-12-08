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

pub const GEMINI_CLI_INSTALL_CMD: &str = "npm install -g @google/gemini-cli";
const MAX_STDERR_BYTES: u64 = 16 * 1024;

/// Resolves the installed official `gemini` CLI path via `PATH` or standard Windows locations.
pub fn resolved_gemini_path() -> Option<PathBuf> {
    GeminiCliBackend::default().resolve_binary().ok()
}

/// Official `@google/gemini-cli` subprocess backend.
///
/// Uses only the user's installed official `gemini` CLI binary and its authenticated session.
/// Never extracts OAuth tokens or calls private/undocumented endpoints.
pub struct GeminiCliBackend {
    custom_path: Option<PathBuf>,
    rate_limiter: TokenBucketRateLimiter,
    max_retries: u32,
}

impl Default for GeminiCliBackend {
    fn default() -> Self {
        Self::new(None)
    }
}

impl GeminiCliBackend {
    pub fn new(custom_path: Option<PathBuf>) -> Self {
        Self {
            custom_path,
            rate_limiter: TokenBucketRateLimiter::new(5.0, 0.5),
            max_retries: 2,
        }
    }

    /// Locates the `gemini` CLI binary via user override, system `PATH`, or standard install dirs.
    pub fn resolve_binary(&self) -> Result<PathBuf, BackendError> {
        if let Some(ref custom) = self.custom_path {
            if custom.exists() {
                return Ok(custom.clone());
            }
        }
        if let Ok(found) = which::which("gemini") {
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
        Err(BackendError::GeminiCliNotFound {
            install_cmd: GEMINI_CLI_INSTALL_CMD.to_string(),
        })
    }

    #[cfg(unix)]
    fn unix_fallback_candidates() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Ok(dir) = std::env::var("NVM_BIN") {
            if !dir.is_empty() {
                paths.push(PathBuf::from(dir).join("gemini"));
            }
        }
        if let Ok(dir) = std::env::var("PNPM_HOME") {
            if !dir.is_empty() {
                paths.push(PathBuf::from(dir).join("gemini"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                let h = PathBuf::from(home);
                paths.push(h.join(".local").join("bin").join("gemini"));
                paths.push(h.join(".npm-global").join("bin").join("gemini"));
                paths.push(h.join(".volta").join("bin").join("gemini"));
                let pnpm = h.join(".local").join("share").join("pnpm");
                paths.push(pnpm.join("gemini"));
                let fnm = h.join(".local").join("share").join("fnm");
                let fnm_bin = fnm.join("aliases").join("default").join("bin");
                paths.push(fnm_bin.join("gemini"));
                paths.push(h.join(".asdf").join("shims").join("gemini"));
                let mise = h.join(".local").join("share").join("mise");
                paths.push(mise.join("shims").join("gemini"));
                let nvm_root = h.join(".nvm").join("versions").join("node");
                if let Ok(entries) = std::fs::read_dir(&nvm_root) {
                    let mut versions: Vec<PathBuf> = entries
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| p.is_dir())
                        .collect();
                    versions.sort();
                    for ver in versions.into_iter().rev() {
                        paths.push(ver.join("bin").join("gemini"));
                    }
                }
            }
        }
        paths.push(PathBuf::from("/usr/local/bin/gemini"));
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
        appdata: Option<&str>,
        localappdata: Option<&str>,
        userprofile: Option<&str>,
        nvm_symlink: Option<&str>,
        program_files: Option<&str>,
    ) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Some(dir) = appdata.filter(|s| !s.is_empty()) {
            let npm = PathBuf::from(dir).join("npm");
            paths.push(npm.join("gemini.cmd"));
            paths.push(npm.join("gemini.exe"));
        }
        if let Some(dir) = localappdata.filter(|s| !s.is_empty()) {
            let base = PathBuf::from(dir);
            paths.push(base.join("npm").join("gemini.cmd"));
            paths.push(base.join("pnpm").join("gemini.cmd"));
        }
        if let Some(dir) = nvm_symlink.filter(|s| !s.is_empty()) {
            paths.push(PathBuf::from(dir).join("gemini.cmd"));
        }
        if let Some(dir) = program_files.filter(|s| !s.is_empty()) {
            paths.push(PathBuf::from(dir).join("nodejs").join("gemini.cmd"));
        }
        if let Some(home) = userprofile.filter(|s| !s.is_empty()) {
            let home_path = PathBuf::from(home);
            paths.push(home_path.join(".volta").join("bin").join("gemini.cmd"));
            paths.push(home_path.join("scoop").join("shims").join("gemini.cmd"));
        }
        paths
    }

    #[cfg(target_os = "windows")]
    fn windows_fallback_candidates() -> Vec<PathBuf> {
        let appdata = std::env::var("APPDATA").ok();
        let localappdata = std::env::var("LOCALAPPDATA").ok();
        let userprofile = std::env::var("USERPROFILE").ok();
        let nvm_symlink = std::env::var("NVM_SYMLINK").ok();
        let program_files = std::env::var("ProgramFiles").ok();
        Self::windows_fallback_candidates_from(
            appdata.as_deref(),
            localappdata.as_deref(),
            userprofile.as_deref(),
            nvm_symlink.as_deref(),
            program_files.as_deref(),
        )
    }

    fn build_cli_args(request: &ChatRequest) -> Vec<String> {
        // Use empty `-p ""` and pipe the full UTF-8 prompt over stdin so Windows `.cmd` shims
        // never hit Rust's CVE-2024-24576 newline rejection or `cmd.exe`'s 8 KB argument cap.
        let mut args = vec!["-p".to_string(), String::new()];
        if let Some(ref model) = request.model {
            if !model.trim().is_empty() {
                args.push("-m".to_string());
                args.push(model.clone());
            }
        }
        if request.auto_edit {
            args.push("--approval-mode".to_string());
            args.push("auto_edit".to_string());
        }
        args
    }

    fn summarize_stderr(raw_bytes: &[u8], api_key: Option<&str>) -> String {
        let mut text = String::from_utf8_lossy(raw_bytes).into_owned();
        if let Some(key) = api_key {
            if !key.is_empty() {
                text = text.replace(key, "[REDACTED]");
            }
        }
        let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if compact.chars().count() > 400 {
            let truncated: String = compact.chars().take(400).collect();
            format!("{truncated}...")
        } else {
            compact
        }
    }

    fn unreferenced_attachments(request: &ChatRequest) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for p in &request.attachments {
            let raw = p.display().to_string();
            let normalized = raw.replace('\\', "/");
            if !seen.insert(normalized.clone()) {
                continue;
            }
            let already_in_prompt = request.messages.iter().any(|m| {
                let has_norm = normalized != raw && m.content.contains(&normalized);
                m.content.contains(&raw) || has_norm
            });
            if !already_in_prompt {
                out.push(raw);
            }
        }
        out
    }

    fn sanitized_api_key(request: &ChatRequest) -> Option<&str> {
        let key = request.gemini_api_key.as_deref()?.trim();
        (!key.is_empty()).then_some(key)
    }

    fn format_prompt(request: &ChatRequest) -> String {
        let mut out = String::new();
        let unreferenced = Self::unreferenced_attachments(request);
        if !unreferenced.is_empty() {
            out.push_str("[ATTACHMENTS]\n");
            for p in unreferenced {
                out.push_str(&format!("- {p}\n"));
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

impl ModelBackend for GeminiCliBackend {
    fn name(&self) -> &str {
        "Gemini CLI (@google/gemini-cli)"
    }

    fn kind(&self) -> BackendKind {
        BackendKind::GeminiCli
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
                cmd.args(Self::build_cli_args(&request))
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped());
                Self::prepend_binary_dir_to_path(&mut cmd, &binary);

                if let Some(ref cwd) = request.working_dir {
                    cmd.current_dir(cwd);
                }
                let api_key = Self::sanitized_api_key(&request).map(str::to_string);
                if let Some(ref key) = api_key {
                    cmd.env("GEMINI_API_KEY", key);
                }
                apply_no_window_tokio(&mut cmd);

                let mut child = match cmd.spawn() {
                    Ok(c) => c,
                    Err(e) => {
                        last_err = Some(e.to_string());
                        if attempt < self.max_retries {
                            tokio::time::sleep(exponential_backoff(attempt, 400, 4_000)).await;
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
                    BackendError::Process(format!("failed waiting for gemini CLI: {e}"))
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
                    let detail = Self::summarize_stderr(&stderr_bytes, api_key.as_deref());
                    let msg = if detail.is_empty() {
                        format!("gemini CLI exited with status {status}")
                    } else {
                        format!("gemini CLI exited with status {status}: {detail}")
                    };
                    last_err = Some(msg);
                    if attempt < self.max_retries {
                        tokio::time::sleep(exponential_backoff(attempt, 500, 5_000)).await;
                        continue;
                    }
                }
            }

            let msg = last_err.unwrap_or_else(|| "unknown gemini CLI failure".to_string());
            Err(BackendError::Process(msg))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChatMessage;

    #[test]
    fn format_prompt_skips_already_referenced_attachments() {
        let req = ChatRequest {
            messages: vec![ChatMessage::user(
                "[Attached: src/main.rs]\nExplain this file",
            )],
            model: None,
            working_dir: None,
            context_limit: 128_000,
            attachments: vec![PathBuf::from("src/main.rs"), PathBuf::from("Cargo.toml")],
            auto_edit: false,
            gemini_api_key: None,
        };
        let prompt = GeminiCliBackend::format_prompt(&req);
        assert!(prompt.contains("[ATTACHMENTS]\n- Cargo.toml\n"));
        assert_eq!(prompt.matches("src/main.rs").count(), 1);
    }

    #[test]
    fn format_prompt_omits_attachments_block_when_all_present() {
        let req = ChatRequest {
            messages: vec![ChatMessage::user(
                "[Attached: E:\\repo\\clip.png]\nLook at this screenshot",
            )],
            model: None,
            working_dir: None,
            context_limit: 128_000,
            attachments: vec![
                PathBuf::from("E:\\repo\\clip.png"),
                PathBuf::from("E:\\repo\\clip.png"),
            ],
            auto_edit: false,
            gemini_api_key: None,
        };
        let prompt = GeminiCliBackend::format_prompt(&req);
        assert!(!prompt.contains("[ATTACHMENTS]"));
        assert_eq!(prompt.matches("E:\\repo\\clip.png").count(), 1);
    }

    #[test]
    fn build_cli_args_includes_auto_edit_flag_only_when_opted_in() {
        let mut req = ChatRequest::new(vec![ChatMessage::user("hi")], 128_000);
        req.model = Some("gemini-2.5-pro".to_string());
        let safe_args = GeminiCliBackend::build_cli_args(&req);
        assert_eq!(safe_args[0], "-p");
        assert_eq!(safe_args[1], "");
        assert!(!safe_args.iter().any(|a| a == "--approval-mode"));

        req.auto_edit = true;
        let edit_args = GeminiCliBackend::build_cli_args(&req);
        let has_auto_edit = edit_args
            .windows(2)
            .any(|w| w[0] == "--approval-mode" && w[1] == "auto_edit");
        assert!(has_auto_edit);
    }

    #[test]
    fn windows_fallback_candidates_cover_npm_nvm_pnpm_volta_and_scoop() {
        let paths = GeminiCliBackend::windows_fallback_candidates_from(
            Some("C:\\Users\\dev\\AppData\\Roaming"),
            Some("C:\\Users\\dev\\AppData\\Local"),
            Some("C:\\Users\\dev"),
            Some("C:\\Program Files\\nodejs"),
            Some("C:\\Program Files"),
        );
        assert_eq!(paths.len(), 8);
        assert!(paths.iter().all(|p| {
            let s = p.to_string_lossy();
            s.ends_with("gemini.cmd") || s.ends_with("gemini.exe")
        }));
    }

    #[test]
    fn summarize_stderr_redacts_api_key_and_preserves_quota_signal() {
        let raw = b"Error 429 RESOURCE_EXHAUSTED for key AIzaSecret123456\n";
        let summary = GeminiCliBackend::summarize_stderr(raw, Some("AIzaSecret123456"));
        assert!(summary.contains("429"));
        assert!(summary.contains("[REDACTED]"));
        assert!(!summary.contains("AIzaSecret123456"));
    }

    #[test]
    fn sanitized_api_key_trims_and_ignores_blank_values() {
        let mut req = ChatRequest::new(vec![ChatMessage::user("hi")], 128_000);
        assert_eq!(GeminiCliBackend::sanitized_api_key(&req), None);

        req.gemini_api_key = Some("   ".to_string());
        assert_eq!(GeminiCliBackend::sanitized_api_key(&req), None);

        req.gemini_api_key = Some("  AIzaTestKey123  ".to_string());
        let key = GeminiCliBackend::sanitized_api_key(&req);
        assert_eq!(key, Some("AIzaTestKey123"));
    }
}
