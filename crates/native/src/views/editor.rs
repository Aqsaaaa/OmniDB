use eframe::egui;

use crate::app::{CoreCommand, OmniDbApp};
use crate::theme;

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let ctrl_enter = ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
    let can_run = app.selected_connection_id.is_some() && !app.query.trim().is_empty();

    ui.horizontal(|ui| {
        let run_btn = egui::Button::new(
            egui::RichText::new("Run Query (Ctrl+Enter)")
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(p.success);

        if ui.add_enabled(can_run, run_btn).clicked() || (ctrl_enter && can_run) {
            if let Some(conn_id) = app.selected_connection_id.clone() {
                let query = app.query.clone();
                app.send(CoreCommand::RunQuery {
                    connection_id: conn_id,
                    query,
                });
            }
        }

        ui.separator();
        ui.colored_label(p.muted, "Snippets:");
        if ui.small_button("SELECT users").clicked() {
            app.query = "SELECT * FROM users LIMIT 100;".to_string();
        }
        if ui.small_button("Tables").clicked() {
            app.query = "SELECT name, type FROM sqlite_master WHERE type = 'table';".to_string();
        }
        if ui.small_button("Clear").clicked() {
            app.query.clear();
        }
    });

    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .id_salt("query_editor_scroll")
        .max_height(190.0)
        .show(ui, |ui| {
            ui.add_sized(
                [ui.available_width(), 155.0],
                egui::TextEdit::multiline(&mut app.query)
                    .code_editor()
                    .hint_text("Write SQL or MongoDB JSON command..."),
            );
        });
}
