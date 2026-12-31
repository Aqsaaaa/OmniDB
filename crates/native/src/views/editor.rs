use eframe::egui;

use crate::app::{CoreCommand, OmniDbApp};
use crate::theme;

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let ctrl_enter = ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
    let mut should_run = false;

    egui::ScrollArea::vertical()
        .id_salt("query_editor_scroll")
        .max_height(175.0)
        .show(ui, |ui| {
            let tab = app.current_tab_mut();
            ui.add_sized(
                [ui.available_width(), 145.0],
                egui::TextEdit::multiline(&mut tab.query)
                    .code_editor()
                    .hint_text("Write SQL or MongoDB JSON command..."),
            );
        });

    let can_run =
        app.selected_connection_id.is_some() && !app.current_tab().query.trim().is_empty();

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.colored_label(p.muted, "Snippets:");
        if ui.small_button("SELECT").clicked() {
            app.current_tab_mut().query = "SELECT * FROM users LIMIT 100;".to_string();
        }
        if ui.small_button("Tables").clicked() {
            app.current_tab_mut().query =
                "SELECT name, type FROM sqlite_master WHERE type = 'table';".to_string();
        }
        if ui.small_button("Clear").clicked() {
            app.current_tab_mut().query.clear();
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let run_btn = egui::Button::new(
                egui::RichText::new("Run (Ctrl+Enter)")
                    .strong()
                    .color(p.primary_text),
            )
            .fill(p.primary);
            if ui.add_enabled(can_run, run_btn).clicked() || (ctrl_enter && can_run) {
                should_run = true;
            }
        });
    });

    if should_run {
        if let Some(conn_id) = app.selected_connection_id.clone() {
            let tab = app.current_tab().clone();
            app.send(CoreCommand::RunQuery {
                tab_id: tab.id,
                connection_id: conn_id,
                query: tab.query,
            });
        }
    }
}
