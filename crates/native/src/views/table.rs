use std::cmp::Ordering;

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

fn as_sort_number(val: &Value) -> Option<f64> {
    match val {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn compare_values(a: &Value, b: &Value) -> Ordering {
    match (a.is_null(), b.is_null()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    if let (Some(na), Some(nb)) = (as_sort_number(a), as_sort_number(b)) {
        return na.partial_cmp(&nb).unwrap_or(Ordering::Equal);
    }
    format_cell(a)
        .to_lowercase()
        .cmp(&format_cell(b).to_lowercase())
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
    let current_sort = app.table_sort;
    let mut toggled_col: Option<usize> = None;

    // Build sorted row indices (Null values always stay last).
    let mut row_indices: Vec<usize> = (0..result.rows.len()).collect();
    if let Some((sort_col, asc)) = current_sort {
        if sort_col < col_count {
            row_indices.sort_by(|&ia, &ib| {
                let va = result.rows[ia].get(sort_col).unwrap_or(&Value::Null);
                let vb = result.rows[ib].get(sort_col).unwrap_or(&Value::Null);
                let ord = compare_values(va, vb);
                if va.is_null() || vb.is_null() {
                    ord
                } else if asc {
                    ord
                } else {
                    ord.reverse()
                }
            });
        }
    }

    // Compute natural column widths from headers + up to 200 rows.
    let mut col_widths: Vec<f32> = result
        .columns
        .iter()
        .enumerate()
        .map(|(idx, col)| {
            let pii_extra = if result.pii_columns.contains(&idx) {
                6
            } else {
                0
            };
            let mut max_chars = col.chars().count() + pii_extra + 3;
            for row in result.rows.iter().take(200) {
                if let Some(cell) = row.get(idx) {
                    let len = if pii_blur && result.pii_columns.contains(&idx) {
                        mask_cell(cell, col).chars().count()
                    } else {
                        format_cell(cell).chars().count()
                    };
                    if len > max_chars {
                        max_chars = len;
                    }
                }
            }
            ((max_chars as f32) * 8.2 + 38.0).clamp(110.0, 460.0)
        })
        .collect();

    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(6)
        .show(ui, |ui| {
            let avail_w = ui.available_width();
            let total_w: f32 = col_widths.iter().sum();
            if total_w < avail_w && col_count > 0 {
                let extra = (avail_w - total_w) / (col_count as f32);
                for w in &mut col_widths {
                    *w += extra;
                }
            }

            egui::ScrollArea::horizontal()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut builder = TableBuilder::new(ui)
                        .striped(true)
                        .resizable(false)
                        .cell_layout(egui::Layout::left_to_right(egui::Align::Center));

                    for w in &col_widths {
                        builder = builder.column(Column::exact(*w));
                    }

                    builder
                        .header(28.0, |mut header| {
                            for (idx, col) in result.columns.iter().enumerate() {
                                header.col(|ui| {
                                    let base = if result.pii_columns.contains(&idx) {
                                        format!("{col} (PII)")
                                    } else {
                                        col.clone()
                                    };
                                    let indicator = match current_sort {
                                        Some((c, true)) if c == idx => " ▲",
                                        Some((c, false)) if c == idx => " ▼",
                                        _ => "",
                                    };
                                    let btn = egui::Button::new(
                                        egui::RichText::new(format!("{base}{indicator}"))
                                            .strong()
                                            .color(if indicator.is_empty() {
                                                p.on_surface
                                            } else {
                                                p.primary
                                            }),
                                    )
                                    .frame(false);
                                    if ui.add(btn).clicked() {
                                        toggled_col = Some(idx);
                                    }
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(24.0, row_indices.len(), |mut row| {
                                let row_data = &result.rows[row_indices[row.index()]];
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

    if let Some(col_idx) = toggled_col {
        app.table_sort = match app.table_sort {
            Some((c, asc)) if c == col_idx => Some((col_idx, !asc)),
            _ => Some((col_idx, true)),
        };
    }
}
