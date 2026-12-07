use crate::{
    AntigravityCliBackend, BackendError, BackendKind, ChatRequest, GeminiCliBackend, ModelBackend,
    OpenAiCompatBackend, OpenAiCompatConfig, StreamEvent,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;

/// One step in the automatic quota fallback chain.
#[derive(Debug, Clone)]
pub struct FallbackRoute {
    pub kind: BackendKind,
    pub model: String,
    pub label: String,
}

/// Ordered quota fallback chain: Gemini Pro -> Gemini Flash -> Antigravity (`agy`) -> Local LLM.
#[derive(Debug, Clone)]
pub struct QuotaFallbackChain {
    pub enabled: bool,
    pub routes: Vec<FallbackRoute>,
}

impl Default for QuotaFallbackChain {
    fn default() -> Self {
        Self {
            enabled: true,
            routes: vec![
                FallbackRoute {
                    kind: BackendKind::GeminiCli,
                    model: "gemini-2.5-pro".into(),
                    label: "Gemini 2.5 Pro".into(),
                },
                FallbackRoute {
                    kind: BackendKind::GeminiCli,
                    model: "gemini-2.5-flash".into(),
                    label: "Gemini 2.5 Flash".into(),
                },
                FallbackRoute {
                    kind: BackendKind::AntigravityCli,
                    model: "agy-default".into(),
                    label: "Antigravity (agy)".into(),
                },
                FallbackRoute {
                    kind: BackendKind::LocalOpenAi,
                    model: "local-model".into(),
                    label: "Local OpenAI LLM".into(),
                },
            ],
        }
    }
}

impl QuotaFallbackChain {
    /// Executes the primary route and, if enabled and a 429/timeout/missing error occurs,
    /// automatically falls back through the remaining routes in order.
    pub async fn send_with_fallback(
        &self,
        primary_kind: BackendKind,
        primary_model: String,
        local_cfg: OpenAiCompatConfig,
        request: ChatRequest,
        tx: mpsc::Sender<StreamEvent>,
        cancel: Arc<AtomicBool>,
    ) -> Result<(), BackendError> {
        let mut plan = vec![FallbackRoute {
            kind: primary_kind,
            model: primary_model.clone(),
            label: format!("{} ({})", primary_kind.short_label(), primary_model),
        }];

        if self.enabled {
            for r in &self.routes {
                if !(r.kind == primary_kind && r.model == primary_model) {
                    plan.push(r.clone());
                }
            }
        }

        let mut last_err = BackendError::Process("no backend route executed".into());

        for (idx, route) in plan.iter().enumerate() {
            if cancel.load(Ordering::SeqCst) {
                return Err(BackendError::Cancelled);
            }

            let mut req_clone = request.clone();
            req_clone.model = if route.kind == BackendKind::LocalOpenAi {
                Some(local_cfg.model.clone())
            } else {
                Some(route.model.clone())
            };

            let backend: Box<dyn ModelBackend> = match route.kind {
                BackendKind::GeminiCli => Box::new(GeminiCliBackend::default()),
                BackendKind::AntigravityCli => Box::new(AntigravityCliBackend::default()),
                BackendKind::LocalOpenAi => Box::new(OpenAiCompatBackend::new(local_cfg.clone())),
            };

            match backend
                .send_message(req_clone, tx.clone(), Arc::clone(&cancel))
                .await
            {
                Ok(()) => return Ok(()),
                Err(err) => {
                    let can_fallback =
                        self.enabled && idx + 1 < plan.len() && err.is_fallback_eligible();
                    if can_fallback {
                        let next_route = &plan[idx + 1];
                        let _ = tx
                            .send(StreamEvent::FallbackNotice {
                                from: route.label.clone(),
                                to: next_route.label.clone(),
                                reason: err.to_string(),
                            })
                            .await;
                        last_err = err;
                        continue;
                    }
                    let _ = tx.send(StreamEvent::Error(err.to_string())).await;
                    return Err(err);
                }
            }
        }

        let _ = tx.send(StreamEvent::Error(last_err.to_string())).await;
        Err(last_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_chain_orders_pro_flash_agy_local() {
        let chain = QuotaFallbackChain::default();
        assert!(chain.enabled);
        assert_eq!(chain.routes.len(), 4);
        assert_eq!(chain.routes[0].model, "gemini-2.5-pro");
        assert_eq!(chain.routes[1].model, "gemini-2.5-flash");
        assert_eq!(chain.routes[2].kind, BackendKind::AntigravityCli);
        assert_eq!(chain.routes[3].kind, BackendKind::LocalOpenAi);
    }

    #[test]
    fn detects_429_and_timeout_for_fallback() {
        assert!(BackendError::RateLimited {
            retry_after_ms: 1000
        }
        .is_fallback_eligible());
        assert!(BackendError::TimedOut.is_fallback_eligible());
        assert!(BackendError::Process("HTTP 429 RESOURCE_EXHAUSTED".into()).is_fallback_eligible());
        assert!(!BackendError::Cancelled.is_fallback_eligible());
    }
}
