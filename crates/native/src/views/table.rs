use std::cmp::Ordering;

use eframe::egui;
use egui_extras::{Column, TableBuilder};
use omnidb_core::security::pii::MASK_PLACEHOLDER;
use serde_json::Value;

use crate::app::{CoreCommand, OmniDbApp, ResultTab};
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

fn csv_escape(val: &str) -> String {
    if val.contains([',', '"', '\n']) {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

fn is_status_badge(val: &str) -> bool {
    matches!(
        val.to_ascii_uppercase().as_str(),
        "ORDER_PAID" | "INVOICE_SYNC" | "SETTLED" | "ACTIVE" | "ADMIN" | "PAID"
    )
}

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut run_demo = false;
    let mut rollback_id: Option<String> = None;

    let row_count = app.result.as_ref().map_or(0, |r| r.rows.len());
    let is_connected = app
        .selected_connection_id
        .as_deref()
        .is_some_and(|id| app.active_ids.contains(id));

    // Segmented Result Tab Strip + Stats + Copy Buttons (matches WebGUI)
    ui.horizontal_wrapped(|ui| {
        egui::Frame::new()
            .fill(p.surface_low)
            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
            .corner_radius(6)
            .inner_margin(egui::Margin::same(3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (tab, label) in [
                        (ResultTab::Table, format!("{} ({row_count})", s.tab_table)),
                        (ResultTab::Json, s.tab_json.to_string()),
                        (ResultTab::Snapshots, s.tab_snapshots.to_string()),
                    ] {
                        let active = app.result_tab == tab;
                        let btn = egui::Button::new(
                            egui::RichText::new(label)
                                .small()
                                .strong()
                                .color(if active {
                                    p.on_surface
                                } else {
                                    p.on_surface_variant
                                }),
                        )
                        .fill(if active {
                            p.surface_lowest
                        } else {
                            egui::Color32::TRANSPARENT
                        })
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(4)
                        .min_size(egui::vec2(0.0, 26.0));
                        if ui.add(btn).clicked() {
                            app.result_tab = tab;
                        }
                    }
                });
            });

        if let Some(res) = &app.result {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !res.columns.is_empty() {
                    if ui
                        .add(
                            theme::secondary_button(s.copy_json, &p)
                                .min_size(egui::vec2(0.0, 28.0)),
                        )
                        .clicked()
                    {
                        let json_rows: Vec<Value> = res
                            .rows
                            .iter()
                            .map(|row| {
                                let mut map = serde_json::Map::new();
                                for (i, col) in res.columns.iter().enumerate() {
                                    let val = row.get(i).cloned().unwrap_or(Value::Null);
                                    map.insert(col.clone(), val);
                                }
                                Value::Object(map)
                            })
                            .collect();
                        if let Ok(text) = serde_json::to_string_pretty(&json_rows) {
                            ui.ctx().copy_text(text);
                            app.notice_message = Some(s.copied.to_string());
                        }
                    }
                    if ui
                        .add(
                            theme::secondary_button(s.copy_csv, &p)
                                .min_size(egui::vec2(0.0, 28.0)),
                        )
                        .clicked()
                    {
                        let mut lines = Vec::with_capacity(res.rows.len() + 1);
                        lines.push(
                            res.columns
                                .iter()
                                .map(|c| csv_escape(c))
                                .collect::<Vec<_>>()
                                .join(","),
                        );
                        for row in &res.rows {
                            lines.push(
                                row.iter()
                                    .map(|v| {
                                        if v.is_null() {
                                            String::new()
                                        } else {
                                            csv_escape(&format_cell(v))
                                        }
                                    })
                                    .collect::<Vec<_>>()
                                    .join(","),
                            );
                        }
                        ui.ctx().copy_text(lines.join("\n"));
                        app.notice_message = Some(s.copied.to_string());
                    }
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{} ms • {} {}",
                        res.execution_time_ms,
                        res.rows.len(),
                        s.rows_unit
                    ))
                    .monospace()
                    .small()
                    .color(p.on_surface_variant),
                );
            });
        }
    });

    ui.add_space(6.0);

    // Snapshot History Tab
    if app.result_tab == ResultTab::Snapshots {
        theme::card_frame(&p).show(ui, |ui| {
            if app.snapshots.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(16.0);
                    ui.colored_label(p.on_surface_variant, s.no_snapshots);
                    ui.add_space(16.0);
                });
            } else {
                for (i, snap) in app.snapshots.iter().enumerate() {
                    if i > 0 {
                        ui.separator();
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("#{}", snap.id))
                                .monospace()
                                .strong()
                                .color(p.primary),
                        );
                        ui.strong(&snap.label);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} • {}t / {}r • {} B",
                                snap.created_at,
                                snap.tables_captured,
                                snap.rows_captured,
                                snap.size_bytes
                            ))
                            .monospace()
                            .small()
                            .color(p.on_surface_variant),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    is_connected && !app.busy,
                                    theme::secondary_button(s.rollback, &p)
                                        .min_size(egui::vec2(0.0, 26.0)),
                                )
                                .clicked()
                            {
                                rollback_id = Some(snap.id.clone());
                            }
                        });
                    });
                }
            }
        });
        if let Some(id) = rollback_id {
            if let Some(conn_id) = app.selected_connection_id.clone() {
                app.send(CoreCommand::RollbackSnapshot {
                    connection_id: conn_id,
                    snapshot_id: id,
                });
            }
        }
        return;
    }

    let Some(result) = &app.result else {
        theme::card_frame(&p).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.colored_label(
                    p.on_surface_variant,
                    if is_connected {
                        s.empty_prompt
                    } else {
                        s.no_connections
                    },
                );
                if !is_connected {
                    ui.add_space(10.0);
                    if ui
                        .add_enabled(!app.busy, theme::primary_button(s.demo_sqlite, &p))
                        .clicked()
                    {
                        run_demo = true;
                    }
                }
                ui.add_space(20.0);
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
            .corner_radius(8)
            .inner_margin(14)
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

    // JSON Tree Tab
    if app.result_tab == ResultTab::Json {
        let json_rows: Vec<Value> = result
            .rows
            .iter()
            .map(|row| {
                let mut map = serde_json::Map::new();
                for (i, col) in result.columns.iter().enumerate() {
                    let raw = row.get(i).cloned().unwrap_or(Value::Null);
                    let val = if pii_blur && result.pii_columns.contains(&i) {
                        Value::String(mask_cell(&raw, col))
                    } else {
                        raw
                    };
                    map.insert(col.clone(), val);
                }
                Value::Object(map)
            })
            .collect();
        let pretty = serde_json::to_string_pretty(&json_rows).unwrap_or_else(|_| "[]".into());
        theme::card_frame(&p).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("json_tree_scroll")
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(pretty)
                                .monospace()
                                .small()
                                .color(p.on_surface),
                        )
                        .selectable(true),
                    );
                });
        });
        return;
    }

    // Data Table Tab: full-width, non-resizable, horizontal scroll, clickable ASC/DESC headers
    let col_count = result.columns.len();
    let current_sort = app.table_sort;
    let mut toggled_col: Option<usize> = None;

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
            ((max_chars as f32) * 8.4 + 42.0).clamp(115.0, 460.0)
        })
        .collect();

    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(1))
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
                        .header(34.0, |mut header| {
                            for (idx, col) in result.columns.iter().enumerate() {
                                header.col(|ui| {
                                    ui.painter().rect_filled(ui.max_rect(), 0.0, p.surface_low);
                                    ui.add_space(10.0);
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
                                            .monospace()
                                            .small()
                                            .strong()
                                            .color(if indicator.is_empty() {
                                                p.on_surface_variant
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
                            body.rows(30.0, row_indices.len(), |mut row| {
                                let row_data = &result.rows[row_indices[row.index()]];
                                for (idx, cell) in row_data.iter().enumerate() {
                                    row.col(|ui| {
                                        ui.add_space(10.0);
                                        let is_pii = pii_blur && result.pii_columns.contains(&idx);
                                        if is_pii {
                                            ui.label(
                                                egui::RichText::new(mask_cell(
                                                    cell,
                                                    &result.columns[idx],
                                                ))
                                                .monospace()
                                                .small()
                                                .color(p.on_surface_variant),
                                            );
                                        } else if cell.is_null() {
                                            ui.label(
                                                egui::RichText::new("NULL")
                                                    .monospace()
                                                    .small()
                                                    .italics()
                                                    .color(p.on_surface_variant),
                                            );
                                        } else {
                                            let txt = format_cell(cell);
                                            if is_status_badge(&txt) {
                                                theme::pill_badge(
                                                    ui,
                                                    &txt,
                                                    p.success_container,
                                                    p.on_success_container,
                                                );
                                            } else if cell.is_number() {
                                                ui.label(
                                                    egui::RichText::new(txt)
                                                        .monospace()
                                                        .small()
                                                        .color(p.on_surface),
                                                );
                                            } else {
                                                ui.label(
                                                    egui::RichText::new(txt).color(p.on_surface),
                                                );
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
