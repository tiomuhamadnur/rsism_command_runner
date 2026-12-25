#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod application;
#[cfg(test)]
mod qa;
mod domain;
mod export;
mod security;
mod ssh;
mod state;
mod storage;
mod ui;

use app::RimApp;

fn main() -> domain::errors::AppResult<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon.png"))
        .expect("valid application icon");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RSISM Command Runner")
            .with_icon(icon)
            .with_inner_size([1160.0, 740.0])
            .with_min_inner_size([820.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RSISM Command Runner",
        options,
        Box::new(|cc| Ok(Box::new(RimApp::new(cc)))),
    )
    .map_err(|err| domain::errors::AppError::Ui(err.to_string()))
}