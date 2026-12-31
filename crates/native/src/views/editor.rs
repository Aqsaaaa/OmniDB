use eframe::egui;

use crate::app::{CoreCommand, OmniDbApp};
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let f5_or_cmd_enter = ui.input(|i| {
        i.key_pressed(egui::Key::F5) || (i.modifiers.command && i.key_pressed(egui::Key::Enter))
    });
    let can_run = app.selected_connection_id.is_some() && !app.query.trim().is_empty();
    let mut should_run = false;
    let mut rollback_id: Option<String> = None;

    // Native Toolbar
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let run_btn = egui::Button::new(
                    egui::RichText::new(s.run_f5)
                        .strong()
                        .color(p.on_primary),
                )
                .fill(p.primary);
                if ui.add_enabled(can_run, run_btn).clicked() || (f5_or_cmd_enter && can_run) {
                    should_run = true;
                }
                if ui
                    .add_enabled(
                        app.selected_connection_id.is_some() && !app.busy,
                        egui::Button::new(s.take_snapshot),
                    )
                    .clicked()
                {
                    if let Some(conn_id) = app.selected_connection_id.clone() {
                        app.send(CoreCommand::TakeSnapshot {
                            connection_id: conn_id,
                            label: "Manual snapshot".to_string(),
                            sql: app.query.clone(),
                        });
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let pii_label = if app.pii_blur { s.pii_on } else { s.pii_off };
                    let pii_btn = if app.pii_blur {
                        egui::Button::new(
                            egui::RichText::new(pii_label)
                                .small()
                                .color(p.on_warning_container),
                        )
                        .fill(p.warning_container)
                    } else {
                        egui::Button::new(egui::RichText::new(pii_label).small())
                    };
                    if ui.add(pii_btn).clicked() {
                        app.pii_blur = !app.pii_blur;
                    }
                    egui::Frame::new()
                        .fill(p.surface_variant)
                        .corner_radius(4)
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("DuckDB Join")
                                    .small()
                                    .strong()
                                    .color(p.on_surface_variant),
                            );
                        });
                });
            });
        });

    // Time-Travel Snapshot Banner
    if let Some(latest) = app.snapshots.first() {
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(p.warning_container)
            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
            .corner_radius(6)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        p.on_warning_container,
                        format!(
                            "Auto-Snapshot #{} — {} ({}t / {}r)",
                            latest.id, latest.label, latest.tables_captured, latest.rows_captured
                        ),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(s.instant_rollback).clicked() {
                            rollback_id = Some(latest.id.clone());
                        }
                    });
                });
            });
    }

    if let Some(id) = rollback_id {
        if let Some(conn_id) = app.selected_connection_id.clone() {
            app.send(CoreCommand::RollbackSnapshot {
                connection_id: conn_id,
                snapshot_id: id,
            });
        }
    }

    ui.add_space(6.0);
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(8)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("query_editor_scroll")
                .max_height(160.0)
                .show(ui, |ui| {
                    ui.add_sized(
                        [ui.available_width(), 130.0],
                        egui::TextEdit::multiline(&mut app.query)
                            .code_editor()
                            .hint_text("SELECT * FROM users LIMIT 25;"),
                    );
                });
        });

    if should_run {
        app.try_run_query();
    }
}
