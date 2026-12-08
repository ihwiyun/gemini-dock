use crate::{
    BackendError, BackendFuture, BackendKind, ChatRequest, ContextManager, ModelBackend,
    StreamEvent, TokenBucketRateLimiter,
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiCompatConfig {
    pub base_url: String,
    pub model: String,
    /// Optional API key; local servers (e.g. Rust_NoHalf, llama.cpp, Ollama) may omit it.
    pub api_key: Option<String>,
}

impl Default for OpenAiCompatConfig {
    fn default() -> Self {
        Self {
            base_url: "http://127.0.0.1:8080".to_string(),
            model: "local-model".to_string(),
            api_key: None,
        }
    }
}

#[derive(Serialize)]
struct OpenAiPayload<'a> {
    model: &'a str,
    messages: &'a [crate::ChatMessage],
    stream: bool,
}

#[derive(Deserialize)]
struct SseChunk {
    choices: Option<Vec<SseChoice>>,
    usage: Option<SseUsage>,
}

#[derive(Deserialize)]
struct SseChoice {
    delta: Option<SseDelta>,
}

#[derive(Deserialize)]
struct SseDelta {
    content: Option<String>,
}

#[derive(Deserialize)]
struct SseUsage {
    prompt_tokens: Option<u64>,
    completion_tokens: Option<u64>,
}

/// Local OpenAI-compatible SSE streaming backend (`/v1/chat/completions`).
pub struct OpenAiCompatBackend {
    config: OpenAiCompatConfig,
    client: reqwest::Client,
    rate_limiter: TokenBucketRateLimiter,
}

impl OpenAiCompatBackend {
    pub fn new(config: OpenAiCompatConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
            rate_limiter: TokenBucketRateLimiter::new(10.0, 2.0),
        }
    }

    fn endpoint(&self) -> String {
        let base = self.config.base_url.trim_end_matches('/');
        if base.ends_with("/v1/chat/completions") {
            base.to_string()
        } else if base.ends_with("/v1") {
            format!("{base}/chat/completions")
        } else {
            format!("{base}/v1/chat/completions")
        }
    }

    fn inject_unreferenced_attachments(request: &mut ChatRequest) {
        if request.attachments.is_empty() {
            return;
        }
        let mut seen = std::collections::HashSet::new();
        let mut missing = Vec::new();
        for p in &request.attachments {
            let raw = p.display().to_string();
            let normalized = raw.replace('\\', "/");
            if !seen.insert(normalized.clone()) {
                continue;
            }
            let already_present = request.messages.iter().any(|m| {
                let has_norm = normalized != raw && m.content.contains(&normalized);
                m.content.contains(&raw) || has_norm
            });
            if !already_present {
                missing.push(raw);
            }
        }
        if missing.is_empty() {
            return;
        }
        let mut header = String::from("[ATTACHMENTS]\n");
        for path in missing {
            header.push_str(&format!("- {path}\n"));
        }
        header.push('\n');
        if let Some(last_user) = request
            .messages
            .iter_mut()
            .rev()
            .find(|m| m.role == crate::MessageRole::User)
        {
            last_user.content = format!("{header}{}", last_user.content);
        } else {
            request.messages.push(crate::ChatMessage::user(header));
        }
    }
}

impl ModelBackend for OpenAiCompatBackend {
    fn name(&self) -> &str {
        "Local OpenAI-Compatible API"
    }

    fn kind(&self) -> BackendKind {
        BackendKind::LocalOpenAi
    }

    fn send_message(
        &self,
        mut request: ChatRequest,
        tx: mpsc::Sender<StreamEvent>,
        cancel: Arc<AtomicBool>,
    ) -> BackendFuture<'_> {
        Box::pin(async move {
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

            Self::inject_unreferenced_attachments(&mut request);

            let model_name = request
                .model
                .as_deref()
                .filter(|m| !m.trim().is_empty())
                .unwrap_or(&self.config.model);

            let payload = OpenAiPayload {
                model: model_name,
                messages: &request.messages,
                stream: true,
            };

            let mut req_builder = self.client.post(self.endpoint()).json(&payload);
            if let Some(ref key) = self.config.api_key {
                if !key.trim().is_empty() {
                    req_builder = req_builder.bearer_auth(key);
                }
            }

            let response = req_builder.send().await?.error_for_status()?;
            let mut stream = response.bytes_stream();
            let mut buffer = String::new();
            let mut prompt_tokens = ContextManager::estimate_messages_tokens(&request.messages);
            let mut completion_chars = 0usize;

            while let Some(item) = stream.next().await {
                if cancel.load(Ordering::SeqCst) {
                    return Err(BackendError::Cancelled);
                }
                let bytes = item?;
                buffer.push_str(&String::from_utf8_lossy(&bytes));

                while let Some(idx) = buffer.find('\n') {
                    let line = buffer[..idx].trim().to_string();
                    buffer.drain(..=idx);

                    if let Some(data) = line.strip_prefix("data:") {
                        let trimmed = data.trim();
                        if trimmed == "[DONE]" {
                            let output_tokens = (completion_chars.div_ceil(4)).max(1) as u64;
                            let _ = tx
                                .send(StreamEvent::TokenUsage {
                                    input_tokens: prompt_tokens,
                                    output_tokens,
                                    context_limit: request.context_limit,
                                })
                                .await;
                            let _ = tx.send(StreamEvent::Done).await;
                            return Ok(());
                        }
                        if let Ok(chunk) = serde_json::from_str::<SseChunk>(trimmed) {
                            if let Some(usage) = chunk.usage {
                                if let Some(p) = usage.prompt_tokens {
                                    prompt_tokens = p;
                                }
                                if let Some(c) = usage.completion_tokens {
                                    completion_chars = (c as usize).saturating_mul(4);
                                }
                            }
                            if let Some(choices) = chunk.choices {
                                for ch in choices {
                                    if let Some(delta) = ch.delta {
                                        if let Some(content) = delta.content {
                                            completion_chars += content.len();
                                            let _ = tx.send(StreamEvent::TextDelta(content)).await;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            let output_tokens = (completion_chars.div_ceil(4)).max(1) as u64;
            let _ = tx
                .send(StreamEvent::TokenUsage {
                    input_tokens: prompt_tokens,
                    output_tokens,
                    context_limit: request.context_limit,
                })
                .await;
            let _ = tx.send(StreamEvent::Done).await;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChatMessage;
    use std::path::PathBuf;

    #[test]
    fn inject_attachments_avoids_duplication_and_includes_missing() {
        let mut req = ChatRequest {
            messages: vec![ChatMessage::user("[Attached: a.png]\nCheck these")],
            model: None,
            working_dir: None,
            context_limit: 128_000,
            attachments: vec![PathBuf::from("a.png"), PathBuf::from("b.rs")],
            auto_edit: false,
            gemini_api_key: None,
        };
        OpenAiCompatBackend::inject_unreferenced_attachments(&mut req);
        assert_eq!(req.messages.len(), 1);
        assert!(req.messages[0].content.contains("[ATTACHMENTS]\n- b.rs\n"));
        assert_eq!(req.messages[0].content.matches("a.png").count(), 1);
    }
}
