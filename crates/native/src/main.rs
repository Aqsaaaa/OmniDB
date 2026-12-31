mod app;
mod theme;
mod views;

use app::OmniDbApp;
use eframe::egui;
use omnidb_core::AppState;

fn main() -> eframe::Result<()> {
    let runtime = tokio::runtime::Runtime::new().expect("failed to start tokio runtime");
    let state = AppState::new();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 820.0])
            .with_min_inner_size([880.0, 560.0])
            .with_title("OmniDB v2.0 — Native Studio"),
        ..Default::default()
    };

    let state_for_app = state.clone();
    let handle = runtime.handle().clone();
    eframe::run_native(
        "OmniDB v2.0",
        options,
        Box::new(move |cc| Ok(Box::new(OmniDbApp::new(cc, state_for_app, handle)))),
    )?;

    runtime.block_on(state.process_manager.shutdown_all());
    Ok(())
}
