#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod app;
mod fonts;
mod i18n;
mod theme;

use app::{GeminiDockApp, LaunchOptions};
use i18n::Lang;
use std::path::PathBuf;

fn parse_launch_options() -> LaunchOptions {
    let mut opts = LaunchOptions::default();
    let args: Vec<String> = std::env::args().collect();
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
            _ => {
                i += 1;
            }
        }
    }
    opts
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gemini_dock=info".into()),
        )
        .init();

    let launch_opts = parse_launch_options();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("gemini-dock")
            .with_inner_size([1060.0, 720.0])
            .with_min_inner_size([360.0, 520.0])
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "gemini-dock",
        native_options,
        Box::new(move |cc| {
            fonts::install_cjk_fallback_fonts(&cc.egui_ctx);
            theme::apply_dark_theme(&cc.egui_ctx);
            Ok(Box::new(GeminiDockApp::new(cc, launch_opts)))
        }),
    )
}
