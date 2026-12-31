use eframe::egui;
use egui_extras::{Column, TableBuilder};
use omnidb_core::security::pii::mask_value;
use serde_json::Value;

use crate::app::{CoreCommand, OmniDbApp};
use crate::theme;

fn format_cell(val: &Value) -> String {
    match val {
        Value::Null => "NULL".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let mut run_demo = false;

    let Some(result) = &app.current_tab().result else {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                ui.label(
                    egui::RichText::new("OmniDB Studio")
                        .size(20.0)
                        .strong()
                        .color(p.primary),
                );
                ui.add_space(4.0);
                ui.colored_label(
                    p.muted,
                    "Select a table, run a query, or launch Demo SQLite.",
                );
                if app.selected_connection_id.is_none() {
                    ui.add_space(10.0);
                    let btn = egui::Button::new(
                        egui::RichText::new("Quick Demo SQLite")
                            .strong()
                            .color(p.primary_text),
                    )
                    .fill(p.primary);
                    if ui.add_enabled(!app.busy, btn).clicked() {
                        run_demo = true;
                    }
                }
            });
        });
        if run_demo {
            app.send(CoreCommand::SeedDemoSqlite);
        }
        return;
    };

    if result.columns.is_empty() {
        egui::Frame::new()
            .fill(p.card_bg)
            .stroke(egui::Stroke::new(1.0_f32, p.success))
            .corner_radius(10)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.colored_label(
                    p.success,
                    egui::RichText::new("Statement executed cleanly").strong(),
                );
                ui.colored_label(
                    p.muted,
                    format!(
                        "{} rows affected in {} ms",
                        result.affected_rows, result.execution_time_ms
                    ),
                );
            });
        return;
    }

    let pii_blur = app.pii_blur;
    let col_count = result.columns.len();

    egui::ScrollArea::horizontal().show(ui, |ui| {
        let mut builder = TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center));

        for _ in 0..col_count {
            builder = builder.column(Column::initial(155.0).at_least(85.0).resizable(true));
        }

        builder
            .header(26.0, |mut header| {
                for (idx, col) in result.columns.iter().enumerate() {
                    header.col(|ui| {
                        let is_pii = result.pii_columns.contains(&idx);
                        ui.strong(col);
                        if is_pii {
                            ui.colored_label(
                                p.warning,
                                egui::RichText::new("PII").small().strong(),
                            );
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(23.0, result.rows.len(), |mut row| {
                    let row_data = &result.rows[row.index()];
                    for (idx, cell) in row_data.iter().enumerate() {
                        row.col(|ui| {
                            let is_pii = pii_blur && result.pii_columns.contains(&idx);
                            if is_pii {
                                ui.colored_label(p.warning, mask_value(cell));
                            } else if cell.is_null() {
                                ui.label(
                                    egui::RichText::new("NULL").color(p.muted).italics().small(),
                                );
                            } else {
                                ui.label(format_cell(cell));
                            }
                        });
                    }
                });
            });
    });
}
