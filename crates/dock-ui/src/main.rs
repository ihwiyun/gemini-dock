#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod app;
mod fonts;
mod i18n;
mod icons;
mod markdown;
mod theme;

use app::{AppSettings, GeminiDockApp, LaunchOptions};
use dock_backend::{
    AntigravityCliBackend, BackendKind, ChatMessage, ChatRequest, GeminiCliBackend,
    OpenAiCompatConfig, QuotaFallbackChain, StreamEvent,
};
use dock_core::{search_workspace_files, SecurityGuard, SessionStore};
use i18n::Lang;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use theme::ThemeMode;
use tokio::sync::mpsc;

const DEFAULT_WIDTH: f32 = 1120.0;
const DEFAULT_HEIGHT: f32 = 760.0;
const SIDEBAR_DEMO_WIDTH: f32 = 440.0;
const SIDEBAR_DEMO_HEIGHT: f32 = 760.0;

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../icons/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn parse_launch_options(args: &[String]) -> LaunchOptions {
    let mut opts = LaunchOptions::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot-lang" if i + 1 < args.len() => {
                opts.screenshot_lang = Lang::from_code(&args[i + 1]);
                i += 2;
            }
            "--screenshot-out" if i + 1 < args.len() => {
                opts.screenshot_out = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--screenshot-state" if i + 1 < args.len() => {
                opts.screenshot_state = Some(args[i + 1].clone());
                i += 2;
            }
            "--screenshot-theme" if i + 1 < args.len() => {
                opts.screenshot_theme = Some(ThemeMode::from_code(&args[i + 1]));
                i += 2;
            }
            "--screenshot-width" if i + 1 < args.len() => {
                opts.screenshot_width = args[i + 1].parse::<f32>().ok();
                i += 2;
            }
            "--screenshot-height" if i + 1 < args.len() => {
                opts.screenshot_height = args[i + 1].parse::<f32>().ok();
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }
    opts
}

fn run_cli_ask(args: &[String]) -> i32 {
    let mut model: Option<String> = None;
    let mut no_fallback = false;
    let mut prompt_parts: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--model" if i + 1 < args.len() => {
                model = Some(args[i + 1].clone());
                i += 2;
            }
            "--no-fallback" => {
                no_fallback = true;
                i += 1;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: gemini-dock ask \"<prompt>\" [--model <id>] [--no-fallback]\n\n\
                     Runs Secret Guard scrubbing and streams from Gemini CLI / agy / Local AI."
                );
                return 0;
            }
            other => {
                prompt_parts.push(other.to_string());
                i += 1;
            }
        }
    }

    let raw_prompt = prompt_parts.join(" ").trim().to_string();
    if raw_prompt.is_empty() {
        eprintln!("Usage: gemini-dock ask \"<prompt>\" [--model <id>] [--no-fallback]");
        return 1;
    }

    let secret_hits = SecurityGuard::scan_secrets(&raw_prompt);
    let prompt = if secret_hits.is_empty() {
        raw_prompt
    } else {
        let kinds: Vec<&str> = secret_hits.iter().map(|h| h.kind).collect();
        eprintln!(
            "[secret-guard] Redacted sensitive token(s) before dispatch: {}",
            kinds.join(", ")
        );
        SecurityGuard::mask_secrets(&raw_prompt)
    };

    let settings = AppSettings::load();
    let model_id = model.unwrap_or_else(|| settings.model_id.clone());
    let model_low = model_id.to_ascii_lowercase();
    let primary_kind = if model_low.starts_with("agy") {
        BackendKind::AntigravityCli
    } else if model_low == "local" || model_low.starts_with("local-") {
        BackendKind::LocalOpenAi
    } else if GeminiCliBackend::default().resolve_binary().is_ok() {
        BackendKind::GeminiCli
    } else if AntigravityCliBackend::default().resolve_binary().is_ok() {
        BackendKind::AntigravityCli
    } else {
        BackendKind::LocalOpenAi
    };

    let local_cfg = OpenAiCompatConfig {
        base_url: settings.local_base_url,
        model: settings.local_model,
        api_key: settings.local_api_key.filter(|k| !k.trim().is_empty()),
    };

    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let req = ChatRequest {
        messages: vec![ChatMessage::user(prompt)],
        model: Some(model_id.clone()),
        working_dir: Some(cwd),
        context_limit: 128_000,
        attachments: Vec::new(),
        auto_edit: false,
        gemini_api_key: settings.gemini_api_key.filter(|k| !k.trim().is_empty()),
    };

    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Failed to initialize async runtime: {e}");
            return 1;
        }
    };

    rt.block_on(async move {
        let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);
        let cancel = Arc::new(AtomicBool::new(false));
        let chain = QuotaFallbackChain {
            enabled: !no_fallback,
            ..Default::default()
        };

        let handle = tokio::spawn(async move {
            chain
                .send_with_fallback(primary_kind, model_id, local_cfg, req, tx, cancel)
                .await
        });

        let mut stdout = io::stdout();
        let mut had_error = false;
        let mut wrote_any = false;

        while let Some(ev) = rx.recv().await {
            match ev {
                StreamEvent::TextDelta(chunk) => {
                    let _ = stdout.write_all(chunk.as_bytes());
                    let _ = stdout.flush();
                    wrote_any = true;
                }
                StreamEvent::FallbackNotice { from, to, reason } => {
                    eprintln!("[fallback] {from} -> {to} ({reason})");
                }
                StreamEvent::Error(err) => {
                    eprintln!("Error: {err}");
                    had_error = true;
                }
                StreamEvent::Done => break,
                _ => {}
            }
        }

        if wrote_any {
            let _ = stdout.write_all(b"\n");
            let _ = stdout.flush();
        }

        let res = handle.await;
        if had_error || !matches!(res, Ok(Ok(()))) {
            1
        } else {
            0
        }
    })
}

fn run_cli_search(args: &[String]) -> i32 {
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        if args.is_empty() {
            eprintln!("Usage: gemini-dock search \"<query>\"");
            return 1;
        }
        println!(
            "Usage: gemini-dock search \"<query>\"\n\n\
             Searches saved SQLite FTS5 conversation history and current workspace files."
        );
        return 0;
    }

    let query = args.join(" ").trim().to_string();
    if query.is_empty() {
        eprintln!("Usage: gemini-dock search \"<query>\"");
        return 1;
    }

    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let history_hits = SessionStore::open_default()
        .ok()
        .and_then(|st| st.search_history(&query, 10).ok())
        .unwrap_or_default();
    let file_hits = search_workspace_files(&cwd, &query, 20);

    if history_hits.is_empty() && file_hits.is_empty() {
        println!("No matches found for \"{query}\".");
        return 0;
    }

    if !history_hits.is_empty() {
        println!("## Past Conversations (FTS5)");
        for h in &history_hits {
            println!(
                "- [session #{} | {} | {}] {}",
                h.session_id, h.session_title, h.role, h.snippet
            );
        }
    }

    if !file_hits.is_empty() {
        if !history_hits.is_empty() {
            println!();
        }
        println!("## Workspace Files");
        for f in &file_hits {
            println!("- {}:{}  {}", f.rel_path, f.line_no, f.preview);
        }
    }

    0
}

#[cfg(target_os = "windows")]
fn attach_parent_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    // SAFETY: Standard Win32 call attaching to parent terminal when invoked via CLI subcommand.
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    // Headless companion CLI subcommands (`ask`, `search`) execute before launching GUI.
    if let Some(sub) = args.get(1).map(String::as_str) {
        match sub {
            "ask" => {
                #[cfg(target_os = "windows")]
                attach_parent_console();
                std::process::exit(run_cli_ask(&args[2..]));
            }
            "search" => {
                #[cfg(target_os = "windows")]
                attach_parent_console();
                std::process::exit(run_cli_search(&args[2..]));
            }
            _ => {}
        }
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gemini_dock=info".into()),
        )
        .init();

    let launch_opts = parse_launch_options(&args);
    let saved_settings = AppSettings::load();

    let is_sidebar_demo = launch_opts.screenshot_state.as_deref() == Some("sidebar");
    let init_w = launch_opts
        .screenshot_width
        .unwrap_or(if is_sidebar_demo {
            SIDEBAR_DEMO_WIDTH
        } else {
            DEFAULT_WIDTH
        })
        .max(400.0);
    let init_h = launch_opts
        .screenshot_height
        .unwrap_or(if is_sidebar_demo {
            SIDEBAR_DEMO_HEIGHT
        } else {
            DEFAULT_HEIGHT
        })
        .max(520.0);

    let init_lang = launch_opts
        .screenshot_lang
        .or(saved_settings.lang)
        .unwrap_or_else(Lang::detect_system);
    let init_theme = launch_opts
        .screenshot_theme
        .unwrap_or(saved_settings.theme_mode);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("gemini-dock")
        .with_inner_size([init_w, init_h])
        .with_min_inner_size([400.0, 520.0])
        .with_decorations(false)
        .with_transparent(false)
        .with_resizable(true);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "gemini-dock",
        native_options,
        Box::new(move |cc| {
            fonts::configure_fonts(&cc.egui_ctx, init_lang.code());
            theme::apply_theme(&cc.egui_ctx, init_theme);
            Ok(Box::new(GeminiDockApp::new(
                cc,
                launch_opts,
                saved_settings,
            )))
        }),
    )
}
