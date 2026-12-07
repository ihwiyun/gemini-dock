#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod app;
mod fonts;
mod markdown;
mod theme;

use app::GeminiDockApp;
use dock_platform::{NativeWindowOps, SidebarWindowOps, DEFAULT_SIDEBAR_WIDTH};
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

    let window_ops = NativeWindowOps::new();
    let rect = window_ops.compute_sidebar_rect(DEFAULT_SIDEBAR_WIDTH, true);

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("gemini-dock")
            .with_inner_size([rect.width, rect.height])
            .with_position([rect.x, rect.y])
            .with_always_on_top()
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "gemini-dock",
        options,
        Box::new(move |cc| Ok(Box::new(GeminiDockApp::new(cc, Arc::clone(&rt))))),
    )
}
