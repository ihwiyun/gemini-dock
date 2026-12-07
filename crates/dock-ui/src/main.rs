#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod app;
mod fonts;
mod icons;
mod markdown;
mod theme;

use app::GeminiDockApp;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gemini_dock=info".into()),
        )
        .init();

    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("failed to build tokio runtime"),
    );

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("gemini-dock")
            .with_inner_size([1040.0, 740.0])
            .with_min_inner_size([460.0, 540.0])
            .with_transparent(false)
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "gemini-dock",
        options,
        Box::new(move |cc| Ok(Box::new(GeminiDockApp::new(cc, Arc::clone(&rt))))),
    )
}
