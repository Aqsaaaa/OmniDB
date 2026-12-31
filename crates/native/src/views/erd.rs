use std::collections::{HashMap, HashSet};

use eframe::egui;
use omnidb_core::{ColumnInfo, TableInfo};

use crate::app::{CreateColumnDraft, DockTab, OmniDbApp, SqlBuilderMode};
use crate::{i18n, theme};

const CARD_WIDTH: f32 = 210.0;
const HEADER_HEIGHT: f32 = 28.0;
const ROW_HEIGHT: f32 = 20.0;

#[derive(Clone)]
struct Edge {
    from_table: String,
    from_col: String,
    to_table: String,
    to_col: String,
}

fn demo_tables() -> Vec<TableInfo> {
    vec![
        TableInfo {
            schema: Some("public".into()),
            name: "users".into(),
            kind: "table".into(),
            columns: vec![
                ColumnInfo {
                    name: "id".into(),
                    data_type: "uuid".into(),
                    nullable: false,
                    is_primary_key: true,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
                ColumnInfo {
                    name: "full_name".into(),
                    data_type: "varchar".into(),
                    nullable: false,
                    is_primary_key: false,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
                ColumnInfo {
                    name: "email".into(),
                    data_type: "varchar".into(),
                    nullable: false,
                    is_primary_key: false,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
            ],
        },
        TableInfo {
            schema: Some("public".into()),
            name: "invoices".into(),
            kind: "table".into(),
            columns: vec![
                ColumnInfo {
                    name: "id".into(),
                    data_type: "uuid".into(),
                    nullable: false,
                    is_primary_key: true,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
                ColumnInfo {
                    name: "user_id".into(),
                    data_type: "uuid".into(),
                    nullable: false,
                    is_primary_key: false,
                    foreign_key_table: Some("users".into()),
                    foreign_key_column: Some("id".into()),
                },
                ColumnInfo {
                    name: "total_idr".into(),
                    data_type: "numeric".into(),
                    nullable: false,
                    is_primary_key: false,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
            ],
        },
        TableInfo {
            schema: Some("public".into()),
            name: "payments".into(),
            kind: "table".into(),
            columns: vec![
                ColumnInfo {
                    name: "id".into(),
                    data_type: "uuid".into(),
                    nullable: false,
                    is_primary_key: true,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
                ColumnInfo {
                    name: "invoice_id".into(),
                    data_type: "uuid".into(),
                    nullable: false,
                    is_primary_key: false,
                    foreign_key_table: Some("invoices".into()),
                    foreign_key_column: Some("id".into()),
                },
                ColumnInfo {
                    name: "paid_at".into(),
                    data_type: "timestamp".into(),
                    nullable: true,
                    is_primary_key: false,
                    foreign_key_table: None,
                    foreign_key_column: None,
                },
            ],
        },
    ]
}

fn collect_edges(tables: &[TableInfo]) -> Vec<Edge> {
    let names: HashSet<&str> = tables.iter().map(|t| t.name.as_str()).collect();
    let mut edges = Vec::new();
    for table in tables {
        for col in &table.columns {
            if let Some(target) = &col.foreign_key_table {
                if names.contains(target.as_str()) {
                    edges.push(Edge {
                        from_table: table.name.clone(),
                        from_col: col.name.clone(),
                        to_table: target.clone(),
                        to_col: col
                            .foreign_key_column
                            .clone()
                            .unwrap_or_else(|| "id".into()),
                    });
                }
            }
        }
    }
    edges
}

fn card_height(table: &TableInfo) -> f32 {
    let shown = table.columns.len().clamp(1, 8) as f32;
    HEADER_HEIGHT + shown * ROW_HEIGHT + 8.0
}

fn auto_layout_positions(tables: &[TableInfo], edges: &[Edge]) -> HashMap<String, egui::Pos2> {
    let mut depth: HashMap<String, usize> = tables.iter().map(|t| (t.name.clone(), 0)).collect();
    for _ in 0..tables.len() {
        let mut changed = false;
        for edge in edges {
            let parent_depth = *depth.get(&edge.to_table).unwrap_or(&0);
            let cur = *depth.get(&edge.from_table).unwrap_or(&0);
            if parent_depth + 1 > cur && parent_depth + 1 < tables.len() {
                depth.insert(edge.from_table.clone(), parent_depth + 1);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let mut per_col_y: HashMap<usize, f32> = HashMap::new();
    let mut positions = HashMap::new();
    for table in tables {
        let col_idx = *depth.get(&table.name).unwrap_or(&0);
        let y = per_col_y.entry(col_idx).or_insert(24.0);
        let pos = egui::pos2(24.0 + col_idx as f32 * (CARD_WIDTH + 60.0), *y);
        *y += card_height(table) + 32.0;
        positions.insert(table.name.clone(), pos);
    }
    positions
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn export_svg(tables: &[TableInfo], edges: &[Edge], positions: &HashMap<String, egui::Pos2>) -> std::io::Result<String> {
    let mut max_x: f32 = 800.0;
    let mut max_y: f32 = 420.0;
    for table in tables {
        if let Some(pos) = positions.get(&table.name) {
            max_x = max_x.max(pos.x + CARD_WIDTH + 40.0);
            max_y = max_y.max(pos.y + card_height(table) + 40.0);
        }
    }

    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{max_x:.0}" height="{max_y:.0}" viewBox="0 0 {max_x:.0} {max_y:.0}" font-family="monospace" font-size="12">
  <rect width="100%" height="100%" fill="#f8f9fc"/>
"##
    );

    for edge in edges {
        if let (Some(a), Some(b)) = (positions.get(&edge.from_table), positions.get(&edge.to_table)) {
            let x1 = a.x;
            let y1 = a.y + HEADER_HEIGHT + 16.0;
            let x2 = b.x + CARD_WIDTH;
            let y2 = b.y + HEADER_HEIGHT + 16.0;
            let cx = (x1 + x2) * 0.5;
            svg.push_str(&format!(
                r##"  <path d="M {x1:.1} {y1:.1} C {cx:.1} {y1:.1}, {cx:.1} {y2:.1}, {x2:.1} {y2:.1}" fill="none" stroke="#0037b0" stroke-width="1.8"/>
"##
            ));
        }
    }

    for table in tables {
        let Some(pos) = positions.get(&table.name) else {
            continue;
        };
        let h = card_height(table);
        svg.push_str(&format!(
            r##"  <rect x="{:.1}" y="{:.1}" width="{CARD_WIDTH:.1}" height="{h:.1}" rx="6" fill="#ffffff" stroke="#c5c9d6" stroke-width="1"/>
  <rect x="{:.1}" y="{:.1}" width="{CARD_WIDTH:.1}" height="{HEADER_HEIGHT:.1}" rx="6" fill="#0037b0"/>
  <text x="{:.1}" y="{:.1}" fill="#ffffff" font-weight="bold">{}</text>
"##,
            pos.x,
            pos.y,
            pos.x,
            pos.y,
            pos.x + 10.0,
            pos.y + 18.0,
            xml_escape(&table.name)
        ));
        for (idx, col) in table.columns.iter().take(8).enumerate() {
            let ry = pos.y + HEADER_HEIGHT + (idx as f32 + 1.0) * ROW_HEIGHT - 4.0;
            let tag = if col.is_primary_key {
                "PK"
            } else if col.foreign_key_table.is_some() {
                "FK"
            } else {
                col.data_type.as_str()
            };
            svg.push_str(&format!(
                r##"  <text x="{:.1}" y="{ry:.1}" fill="#1f2430">{}</text>
  <text x="{:.1}" y="{ry:.1}" fill="#5b6475" text-anchor="end">{}</text>
"##,
                pos.x + 10.0,
                xml_escape(&col.name),
                pos.x + CARD_WIDTH - 10.0,
                xml_escape(tag)
            ));
        }
    }
    svg.push_str("</svg>\n");

    let path = "omnidb-erd.svg";
    std::fs::write(path, svg)?;
    Ok(path.to_string())
}

fn build_sql(app: &OmniDbApp, tables: &[TableInfo]) -> String {
    let b = &app.sql_builder;
    match b.mode {
        SqlBuilderMode::Select => {
            let base = if b.base_table.is_empty() {
                tables
                    .first()
                    .map(|t| t.name.as_str())
                    .unwrap_or("users")
            } else {
                b.base_table.as_str()
            };
            let cols = if b.selected_columns.is_empty() {
                "*".to_string()
            } else {
                b.selected_columns.join(", ")
            };
            let mut sql = format!("SELECT {cols}\nFROM {base}");
            if b.join_enabled && !b.join_table.trim().is_empty() && !b.join_on.trim().is_empty() {
                sql.push_str(&format!(
                    "\n{} {} ON {}",
                    b.join_type,
                    b.join_table.trim(),
                    b.join_on.trim()
                ));
            }
            if !b.where_clause.trim().is_empty() {
                sql.push_str(&format!("\nWHERE {}", b.where_clause.trim()));
            }
            if !b.group_by.trim().is_empty() {
                sql.push_str(&format!("\nGROUP BY {}", b.group_by.trim()));
            }
            if !b.order_by.trim().is_empty() {
                sql.push_str(&format!("\nORDER BY {}", b.order_by.trim()));
            }
            if !b.limit.trim().is_empty() {
                sql.push_str(&format!("\nLIMIT {}", b.limit.trim()));
            }
            sql.push(';');
            sql
        }
        SqlBuilderMode::CreateTable => {
            let tbl = if b.create_table_name.trim().is_empty() {
                "new_table"
            } else {
                b.create_table_name.trim()
            };
            let lines: Vec<String> = b
                .create_columns
                .iter()
                .filter(|c| !c.name.trim().is_empty())
                .map(|c| {
                    let mut parts = vec![format!("  {} {}", c.name.trim(), c.data_type.trim())];
                    if c.primary_key {
                        parts.push("PRIMARY KEY".to_string());
                    }
                    if c.not_null {
                        parts.push("NOT NULL".to_string());
                    }
                    parts.join(" ")
                })
                .collect();
            format!("CREATE TABLE {tbl} (\n{}\n);", lines.join(",\n"))
        }
    }
}

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);

    let tables: Vec<TableInfo> = app
        .schema
        .as_ref()
        .filter(|sc| !sc.tables.is_empty())
        .map(|sc| {
            if let Some(active_db) = &sc.database {
                let scoped: Vec<TableInfo> = sc
                    .tables
                    .iter()
                    .filter(|t| t.schema.as_deref() == Some(active_db.as_str()))
                    .cloned()
                    .collect();
                if !scoped.is_empty() {
                    return scoped;
                }
            }
            sc.tables.clone()
        })
        .unwrap_or_else(demo_tables);
    let edges = collect_edges(&tables);

    let needs_layout = tables
        .iter()
        .any(|t| !app.erd_node_positions.contains_key(&t.name));
    if needs_layout {
        app.erd_node_positions = auto_layout_positions(&tables, &edges);
    }

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(s.erd_title)
                .size(16.0)
                .strong()
                .color(p.on_surface),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(theme::secondary_button(s.export_svg, &p)).clicked() {
                match export_svg(&tables, &edges, &app.erd_node_positions) {
                    Ok(path) => {
                        app.status_message = format!("SVG exported -> {path}");
                        app.notice_message = Some(format!("SVG exported -> {path}"));
                    }
                    Err(e) => app.error_message = Some(format!("SVG export failed: {e}")),
                }
            }
            if ui.add(theme::primary_button(s.auto_layout, &p)).clicked() {
                app.erd_node_positions = auto_layout_positions(&tables, &edges);
                app.status_message = "ERD auto-layout applied".to_string();
            }
        });
    });

    ui.add_space(8.0);
    egui::Frame::new()
        .fill(p.surface_low)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(4)
        .show(ui, |ui| {
            let canvas_height = 290.0_f32;
            let (canvas_rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), canvas_height),
                egui::Sense::hover(),
            );
            let painter = ui.painter_at(canvas_rect);
            let origin = canvas_rect.min;

            // Draw subtle grid dots
            let step = 24.0_f32;
            let mut gx = origin.x + 12.0;
            while gx < canvas_rect.max.x {
                let mut gy = origin.y + 12.0;
                while gy < canvas_rect.max.y {
                    painter.circle_filled(egui::pos2(gx, gy), 1.0_f32, p.outline_variant);
                    gy += step;
                }
                gx += step;
            }

            // Draw FK edges with arrowheads behind cards
            for edge in &edges {
                let (Some(a), Some(b)) = (
                    app.erd_node_positions.get(&edge.from_table),
                    app.erd_node_positions.get(&edge.to_table),
                ) else {
                    continue;
                };
                let start = origin + a.to_vec2() + egui::vec2(0.0, HEADER_HEIGHT + 16.0);
                let end = origin + b.to_vec2() + egui::vec2(CARD_WIDTH, HEADER_HEIGHT + 16.0);
                let mid_x = (start.x + end.x) * 0.5;
                let pts = [
                    start,
                    egui::pos2(mid_x, start.y),
                    egui::pos2(mid_x, end.y),
                    end,
                ];
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    pts,
                    false,
                    egui::Color32::TRANSPARENT,
                    egui::Stroke::new(1.5_f32, p.primary),
                ));
                // Arrowhead at target (end)
                let arrow_dir = if end.x >= mid_x { -1.0_f32 } else { 1.0_f32 };
                painter.line_segment(
                    [end, end + egui::vec2(arrow_dir * 7.0, -4.0)],
                    egui::Stroke::new(1.5_f32, p.primary),
                );
                painter.line_segment(
                    [end, end + egui::vec2(arrow_dir * 7.0, 4.0)],
                    egui::Stroke::new(1.5_f32, p.primary),
                );
                let _ = (&edge.from_col, &edge.to_col);
            }

            let child_tables: HashSet<&str> = edges.iter().map(|e| e.from_table.as_str()).collect();

            // Draw draggable entity cards
            for table in &tables {
                let pos = *app
                    .erd_node_positions
                    .get(&table.name)
                    .unwrap_or(&egui::pos2(24.0, 24.0));
                let h = card_height(table);
                let card_rect =
                    egui::Rect::from_min_size(origin + pos.to_vec2(), egui::vec2(CARD_WIDTH, h));
                let id = ui.make_persistent_id(format!("erd_node_{}", table.name));
                let resp = ui.interact(card_rect, id, egui::Sense::drag());
                if resp.dragged() {
                    let entry = app
                        .erd_node_positions
                        .entry(table.name.clone())
                        .or_insert(pos);
                    *entry += resp.drag_delta();
                    entry.x = entry.x.clamp(4.0, (canvas_rect.width() - CARD_WIDTH - 4.0).max(4.0));
                    entry.y = entry.y.clamp(4.0, (canvas_rect.height() - h - 4.0).max(4.0));
                }

                let is_root = !child_tables.contains(table.name.as_str());
                let hdr_bg = if is_root { p.primary } else { p.surface_container };
                let hdr_fg = if is_root { p.on_primary } else { p.on_surface };

                painter.rect(
                    card_rect,
                    6.0,
                    p.surface_lowest,
                    egui::Stroke::new(1.0_f32, p.outline_variant),
                    egui::StrokeKind::Inside,
                );
                let hdr_rect = egui::Rect::from_min_size(
                    card_rect.min,
                    egui::vec2(CARD_WIDTH, HEADER_HEIGHT),
                );
                painter.rect_filled(hdr_rect, 6.0, hdr_bg);
                painter.text(
                    hdr_rect.left_center() + egui::vec2(10.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    &table.name,
                    egui::FontId::monospace(12.5),
                    hdr_fg,
                );
                painter.text(
                    hdr_rect.right_center() - egui::vec2(10.0, 0.0),
                    egui::Align2::RIGHT_CENTER,
                    if is_root { "1:N" } else { "FK" },
                    egui::FontId::proportional(10.5),
                    hdr_fg,
                );

                for (idx, col) in table.columns.iter().take(8).enumerate() {
                    let ry = card_rect.min.y + HEADER_HEIGHT + (idx as f32 + 0.5) * ROW_HEIGHT + 2.0;
                    painter.text(
                        egui::pos2(card_rect.min.x + 10.0, ry),
                        egui::Align2::LEFT_CENTER,
                        &col.name,
                        egui::FontId::monospace(11.5),
                        p.on_surface,
                    );
                    let (badge, badge_color) = if col.is_primary_key {
                        ("PK", p.primary)
                    } else if col.foreign_key_table.is_some() {
                        ("FK", p.warning)
                    } else {
                        (col.data_type.as_str(), p.on_surface_variant)
                    };
                    painter.text(
                        egui::pos2(card_rect.max.x - 10.0, ry),
                        egui::Align2::RIGHT_CENTER,
                        badge,
                        egui::FontId::proportional(10.5),
                        badge_color,
                    );
                }
            }
        });

    ui.add_space(10.0);
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(s.sql_preview);
                ui.add_space(12.0);
                ui.selectable_value(&mut app.sql_builder.mode, SqlBuilderMode::Select, "SELECT");
                ui.selectable_value(
                    &mut app.sql_builder.mode,
                    SqlBuilderMode::CreateTable,
                    "CREATE TABLE",
                );
            });
            ui.add_space(6.0);

            match app.sql_builder.mode {
                SqlBuilderMode::Select => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("FROM:");
                        egui::ComboBox::from_id_salt("sql_maker_base")
                            .selected_text(&app.sql_builder.base_table)
                            .show_ui(ui, |ui| {
                                for t in &tables {
                                    ui.selectable_value(
                                        &mut app.sql_builder.base_table,
                                        t.name.clone(),
                                        &t.name,
                                    );
                                }
                            });
                        ui.checkbox(&mut app.sql_builder.join_enabled, "JOIN");
                        if app.sql_builder.join_enabled {
                            egui::ComboBox::from_id_salt("sql_maker_join_type")
                                .selected_text(&app.sql_builder.join_type)
                                .width(105.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut app.sql_builder.join_type,
                                        "INNER JOIN".into(),
                                        "INNER JOIN",
                                    );
                                    ui.selectable_value(
                                        &mut app.sql_builder.join_type,
                                        "LEFT JOIN".into(),
                                        "LEFT JOIN",
                                    );
                                });
                            egui::ComboBox::from_id_salt("sql_maker_join_tbl")
                                .selected_text(&app.sql_builder.join_table)
                                .show_ui(ui, |ui| {
                                    for t in &tables {
                                        ui.selectable_value(
                                            &mut app.sql_builder.join_table,
                                            t.name.clone(),
                                            &t.name,
                                        );
                                    }
                                });
                            ui.label("ON:");
                            ui.add(
                                egui::TextEdit::singleline(&mut app.sql_builder.join_on)
                                    .desired_width(190.0),
                            );
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Columns:");
                        for t in &tables {
                            for col in t.columns.iter().take(4) {
                                let key = format!("{}.{}", t.name, col.name);
                                let selected = app.sql_builder.selected_columns.contains(&key);
                                if ui.selectable_label(selected, &key).clicked() {
                                    if selected {
                                        app.sql_builder.selected_columns.retain(|c| c != &key);
                                    } else {
                                        app.sql_builder.selected_columns.push(key);
                                    }
                                }
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("WHERE:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.sql_builder.where_clause)
                                .desired_width(160.0),
                        );
                        ui.label("GROUP BY:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.sql_builder.group_by)
                                .desired_width(120.0),
                        );
                        ui.label("ORDER BY:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.sql_builder.order_by)
                                .desired_width(120.0),
                        );
                        ui.label("LIMIT:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.sql_builder.limit)
                                .desired_width(50.0),
                        );
                    });
                }
                SqlBuilderMode::CreateTable => {
                    ui.horizontal(|ui| {
                        ui.label("Table:");
                        ui.text_edit_singleline(&mut app.sql_builder.create_table_name);
                        if ui.button("+ Column").clicked() {
                            app.sql_builder.create_columns.push(CreateColumnDraft {
                                name: "new_col".into(),
                                data_type: "VARCHAR(255)".into(),
                                primary_key: false,
                                not_null: false,
                            });
                        }
                    });
                    let mut remove_idx = None;
                    for (idx, col) in app.sql_builder.create_columns.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut col.name).desired_width(140.0),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut col.data_type).desired_width(130.0),
                            );
                            ui.checkbox(&mut col.primary_key, "PK");
                            ui.checkbox(&mut col.not_null, "NOT NULL");
                            if ui.small_button("×").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    }
                    if let Some(idx) = remove_idx {
                        app.sql_builder.create_columns.remove(idx);
                    }
                }
            }

            let preview_sql = build_sql(app, &tables);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(&preview_sql).monospace()).wrap(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(theme::primary_button(s.open_in_editor, &p))
                        .clicked()
                    {
                        app.query = preview_sql;
                        app.active_dock = DockTab::QueryEditor;
                    }
                });
            });
        });
}
