use eframe::egui;
use egui_extras::{Column, TableBuilder};
use omnidb_core::security::pii::MASK_PLACEHOLDER;
use serde_json::Value;

use crate::app::{CoreCommand, OmniDbApp};
use crate::{i18n, theme};

fn format_cell(val: &Value) -> String {
    match val {
        Value::Null => "NULL".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn mask_cell(val: &Value, col_name: &str) -> String {
    if val.is_null() {
        return "NULL".to_string();
    }
    let text = format_cell(val);
    let lower = col_name.to_ascii_lowercase();
    if text.contains('@') || lower.contains("email") {
        if let Some((local, domain)) = text.split_once('@') {
            if let Some(ch) = local.chars().next() {
                return format!("{ch}***@{domain}");
            }
        }
    }
    if lower.contains("phone") || lower.contains("telp") || lower.contains("hp") {
        let parts: Vec<&str> = text.split('-').collect();
        if parts.len() >= 3 {
            return format!("{}-****-{}", parts[0], parts[parts.len() - 1]);
        }
    }
    MASK_PLACEHOLDER.to_string()
}

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut run_demo = false;

    let Some(result) = &app.result else {
        egui::Frame::new()
            .fill(p.surface_lowest)
            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
            .corner_radius(6)
            .inner_margin(24)
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.colored_label(p.on_surface_variant, s.no_connections);
                    ui.add_space(8.0);
                    let btn = egui::Button::new(
                        egui::RichText::new(s.demo_sqlite)
                            .strong()
                            .color(p.on_primary),
                    )
                    .fill(p.primary);
                    if ui.add_enabled(!app.busy, btn).clicked() {
                        run_demo = true;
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
            .fill(p.success_container)
            .corner_radius(6)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.colored_label(
                    p.on_success_container,
                    format!(
                        "{} rows affected ({} ms)",
                        result.affected_rows, result.execution_time_ms
                    ),
                );
            });
        return;
    }

    let pii_blur = app.pii_blur;
    let col_count = result.columns.len();

    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(6)
        .show(ui, |ui| {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                let mut builder = TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center));

                for _ in 0..col_count {
                    builder = builder.column(Column::initial(155.0).at_least(90.0).resizable(true));
                }

                builder
                    .header(26.0, |mut header| {
                        for (idx, col) in result.columns.iter().enumerate() {
                            header.col(|ui| {
                                let label = if result.pii_columns.contains(&idx) {
                                    format!("{col} (PII)")
                                } else {
                                    col.clone()
                                };
                                ui.strong(label);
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
                                        ui.colored_label(
                                            p.on_surface_variant,
                                            mask_cell(cell, &result.columns[idx]),
                                        );
                                    } else if cell.is_null() {
                                        ui.colored_label(
                                            p.on_surface_variant,
                                            egui::RichText::new("NULL").italics(),
                                        );
                                    } else {
                                        let txt = format_cell(cell);
                                        if matches!(
                                            txt.as_str(),
                                            "ORDER_PAID" | "INVOICE_SYNC" | "SETTLED"
                                        ) {
                                            ui.colored_label(p.success, txt);
                                        } else {
                                            ui.label(txt);
                                        }
                                    }
                                });
                            }
                        });
                    });
            });
        });
}
