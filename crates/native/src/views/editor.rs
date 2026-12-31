use eframe::egui;

use crate::app::{CoreCommand, OmniDbApp};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let ctrl_enter = ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
    let can_run = app.selected_connection_id.is_some() && !app.query.trim().is_empty();

    ui.horizontal(|ui| {
        if ui
            .add_enabled(can_run, egui::Button::new("▶ Run Query (Ctrl+Enter)"))
            .clicked()
            || (ctrl_enter && can_run)
        {
            if let Some(conn_id) = app.selected_connection_id.clone() {
                let query = app.query.clone();
                app.send(CoreCommand::RunQuery {
                    connection_id: conn_id,
                    query,
                });
            }
        }

        ui.separator();

        let pii_label = if app.pii_blur {
            "🔒 PII Blur: ON"
        } else {
            "🔓 PII Blur: OFF"
        };
        let pii_btn = if app.pii_blur {
            egui::Button::new(pii_label).fill(egui::Color32::from_rgb(180, 83, 9))
        } else {
            egui::Button::new(pii_label)
        };
        if ui.add(pii_btn).clicked() {
            app.pii_blur = !app.pii_blur;
        }
    });

    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .id_salt("query_editor_scroll")
        .max_height(200.0)
        .show(ui, |ui| {
            ui.add_sized(
                [ui.available_width(), 160.0],
                egui::TextEdit::multiline(&mut app.query)
                    .code_editor()
                    .hint_text("Write SQL or MongoDB JSON command..."),
            );
        });
}

