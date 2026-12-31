use eframe::egui;
use egui_extras::{Column, TableBuilder};
use omnidb_core::security::pii::mask_value;
use serde_json::Value;

use crate::app::OmniDbApp;

fn format_cell(val: &Value) -> String {
    match val {
        Value::Null => "NULL".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn show(ui: &mut egui::Ui, app: &OmniDbApp) {
    let Some(result) = &app.result else {
        ui.centered_and_justified(|ui| {
            ui.label(egui::RichText::new("Run a query to inspect results.").weak());
        });
        return;
    };

    if result.columns.is_empty() {
        ui.label(format!(
            "Statement executed: {} rows affected ({} ms).",
            result.affected_rows, result.execution_time_ms
        ));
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
            builder = builder.column(Column::initial(150.0).at_least(80.0).resizable(true));
        }

        builder
            .header(24.0, |mut header| {
                for (idx, col) in result.columns.iter().enumerate() {
                    header.col(|ui| {
                        let is_pii = result.pii_columns.contains(&idx);
                        let text = if is_pii {
                            format!("{col} [PII]")
                        } else {
                            col.clone()
                        };
                        ui.strong(text);
                    });
                }
            })
            .body(|body| {
                body.rows(22.0, result.rows.len(), |mut row| {
                    let row_data = &result.rows[row.index()];
                    for (idx, cell) in row_data.iter().enumerate() {
                        row.col(|ui| {
                            let is_pii = pii_blur && result.pii_columns.contains(&idx);
                            if is_pii {
                                ui.colored_label(
                                    egui::Color32::from_rgb(251, 191, 36),
                                    mask_value(cell),
                                );
                            } else if cell.is_null() {
                                ui.label(egui::RichText::new("NULL").weak().italics());
                            } else {
                                ui.label(format_cell(cell));
                            }
                        });
                    }
                });
            });
    });
}

