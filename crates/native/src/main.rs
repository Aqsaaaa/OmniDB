#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod i18n;
mod theme;
mod views;

use app::OmniDbApp;
use eframe::egui;
use omnidb_core::AppState;

fn main() -> eframe::Result<()> {
    let runtime = tokio::runtime::Runtime::new().expect("failed to start tokio runtime");
    let state = AppState::default_persistent();

    let icon = egui::IconData {
        rgba: include_bytes!("../../../assets/icon-64.rgba").to_vec(),
        width: 64,
        height: 64,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([920.0, 600.0])
            .with_icon(icon)
            .with_title("omnidb-native v1.0"),
        ..Default::default()
    };

    let state_for_app = state.clone();
    let handle = runtime.handle().clone();
    eframe::run_native(
        "omnidb-native v1.0",
        options,
        Box::new(move |cc| Ok(Box::new(OmniDbApp::new(cc, state_for_app, handle)))),
    )?;

    runtime.block_on(state.process_manager.shutdown_all());
    Ok(())
}
