use eframe::egui;
use omnidb_core::DatabaseEngine;

use crate::app::{CoreCommand, DockTab, MigratorTab, OmniDbApp};
use crate::{i18n, theme};

fn engine_meta_label(engine: DatabaseEngine, port: Option<u16>, file_path: Option<&str>) -> String {
    match engine {
        DatabaseEngine::Sqlite => format!("SQLite • {}", file_path.unwrap_or(".db")),
        _ => {
            let pt = port.map(|p| format!(":{p}")).unwrap_or_default();
            format!("{} • {pt}", theme::engine_label(engine))
        }
    }
}

pub fn show(ctx: &egui::Context, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut pending_cmd: Option<CoreCommand> = None;
    let mut next_query: Option<String> = None;
    let mut run_after_pick = false;

    egui::SidePanel::left("sidebar")
        .exact_width(256.0)
        .resizable(true)
        .frame(
            egui::Frame::new()
                .fill(p.surface_low)
                .stroke(egui::Stroke::NONE)
                .inner_margin(egui::Margin::same(12)),
        )
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            ui.painter().line_segment(
                [
                    rect.right_top() + egui::vec2(12.0, -12.0),
                    rect.right_bottom() + egui::vec2(12.0, 12.0),
                ],
                egui::Stroke::new(1.0_f32, p.outline_variant),
            );

            match app.active_dock {
                DockTab::QueryEditor => {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(s.connections_keyring)
                                .size(13.5)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let add_btn = egui::Button::new(
                                egui::RichText::new("+").strong().color(p.on_surface),
                            )
                            .fill(p.surface_lowest)
                            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                            .corner_radius(6)
                            .min_size(egui::vec2(26.0, 26.0));
                            if ui.add(add_btn).on_hover_text(s.conn_modal_title).clicked() {
                                app.form.open = true;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    if app.connections.is_empty() {
                        egui::Frame::new()
                            .fill(p.surface_lowest)
                            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                            .corner_radius(8)
                            .inner_margin(egui::Margin::same(12))
                            .show(ui, |ui| {
                                ui.colored_label(
                                    p.on_surface_variant,
                                    egui::RichText::new(s.no_connections).small(),
                                );
                            });
                    } else {
                        let conns = app.connections.clone();
                        egui::ScrollArea::vertical()
                            .id_salt("sidebar_tree_scroll")
                            .show(ui, |ui| {
                                for conn in &conns {
                                    let is_active = app.active_ids.contains(&conn.id);
                                    let is_selected = app.selected_connection_id.as_deref()
                                        == Some(conn.id.as_str());
                                    let stroke = if is_selected {
                                        egui::Stroke::new(1.5_f32, p.primary)
                                    } else {
                                        egui::Stroke::new(1.0_f32, p.outline_variant)
                                    };
                                    let card_bg = if is_selected {
                                        p.surface_lowest
                                    } else {
                                        p.surface_low
                                    };

                                    egui::Frame::new()
                                        .fill(card_bg)
                                        .stroke(stroke)
                                        .corner_radius(8)
                                        .inner_margin(egui::Margin::same(10))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let name_text = egui::RichText::new(&conn.name)
                                                    .monospace()
                                                    .strong()
                                                    .color(p.on_surface);
                                                if ui
                                                    .add(
                                                        egui::Button::new(name_text)
                                                            .frame(false),
                                                    )
                                                    .clicked()
                                                {
                                                    if !is_selected {
                                                        app.selected_table = None;
                                                        app.expanded_dbs.clear();
                                                    }
                                                    app.selected_connection_id =
                                                        Some(conn.id.clone());
                                                    if is_active {
                                                        pending_cmd =
                                                            Some(CoreCommand::RefreshSchema(
                                                                conn.id.clone(),
                                                            ));
                                                    }
                                                }
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        if is_active {
                                                            let (dot_rect, _) = ui
                                                                .allocate_exact_size(
                                                                    egui::vec2(8.0, 8.0),
                                                                    egui::Sense::hover(),
                                                                );
                                                            ui.painter().circle_filled(
                                                                dot_rect.center(),
                                                                4.0_f32,
                                                                p.success,
                                                            );
                                                        }
                                                    },
                                                );
                                            });
                                            ui.label(
                                                egui::RichText::new(engine_meta_label(
                                                    conn.engine,
                                                    conn.port,
                                                    conn.file_path.as_deref(),
                                                ))
                                                .small()
                                                .color(p.on_surface_variant),
                                            );
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                if is_active {
                                                    if ui
                                                        .add(
                                                            theme::secondary_button(
                                                                s.disconnect,
                                                                &p,
                                                            )
                                                            .min_size(egui::vec2(0.0, 24.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        pending_cmd = Some(
                                                            CoreCommand::Disconnect(
                                                                conn.id.clone(),
                                                            ),
                                                        );
                                                    }
                                                } else if ui
                                                    .add(
                                                        theme::primary_button(s.connect, &p)
                                                            .min_size(egui::vec2(0.0, 24.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    app.selected_connection_id =
                                                        Some(conn.id.clone());
                                                    pending_cmd = Some(CoreCommand::Connect(
                                                        conn.id.clone(),
                                                    ));
                                                }
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        if ui
                                                            .add(
                                                                egui::Button::new(
                                                                    egui::RichText::new(s.delete)
                                                                        .small()
                                                                        .color(p.error),
                                                                )
                                                                .frame(false),
                                                            )
                                                            .clicked()
                                                        {
                                                            pending_cmd = Some(
                                                                CoreCommand::DeleteConnection(
                                                                    conn.id.clone(),
                                                                ),
                                                            );
                                                        }
                                                    },
                                                );
                                            });

                                            if is_selected && is_active {
                                                ui.add_space(6.0);
                                                ui.separator();
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        egui::RichText::new("Databases")
                                                            .small()
                                                            .strong()
                                                            .color(p.on_surface_variant),
                                                    );
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if ui
                                                                .add(
                                                                    egui::Button::new(
                                                                        egui::RichText::new(
                                                                            s.refresh,
                                                                        )
                                                                        .small()
                                                                        .color(p.primary),
                                                                    )
                                                                    .frame(false),
                                                                )
                                                                .clicked()
                                                            {
                                                                pending_cmd = Some(
                                                                    CoreCommand::RefreshSchema(
                                                                        conn.id.clone(),
                                                                    ),
                                                                );
                                                            }
                                                        },
                                                    );
                                                });

                                                if let Some(schema) = &app.schema {
                                                    let mut db_list: Vec<String> = Vec::new();
                                                    for d in &schema.databases {
                                                        if !db_list.contains(d) {
                                                            db_list.push(d.clone());
                                                        }
                                                    }
                                                    for tbl in &schema.tables {
                                                        if let Some(sc) = &tbl.schema {
                                                            if !db_list.contains(sc) {
                                                                db_list.push(sc.clone());
                                                            }
                                                        }
                                                    }
                                                    if db_list.is_empty() {
                                                        db_list.push(
                                                            schema
                                                                .database
                                                                .clone()
                                                                .unwrap_or_else(|| {
                                                                    conn.name.clone()
                                                                }),
                                                        );
                                                    }

                                                    let multi_db = db_list.len() > 1;
                                                    for db in &db_list {
                                                        let db_tables: Vec<_> = schema
                                                            .tables
                                                            .iter()
                                                            .filter(|t| match &t.schema {
                                                                Some(sc) => sc == db,
                                                                None => !multi_db,
                                                            })
                                                            .collect();
                                                        let is_expanded =
                                                            app.expanded_dbs.contains(db);
                                                        let is_active_db =
                                                            schema.database.as_deref()
                                                                == Some(db.as_str());
                                                        let arrow =
                                                            if is_expanded { "▾" } else { "▸" };
                                                        let db_btn = egui::Button::new(
                                                            egui::RichText::new(format!(
                                                                "{arrow} {db}  ({})",
                                                                db_tables.len()
                                                            ))
                                                            .monospace()
                                                            .small()
                                                            .strong()
                                                            .color(if is_active_db {
                                                                p.primary
                                                            } else {
                                                                p.on_surface
                                                            }),
                                                        )
                                                        .fill(if is_active_db {
                                                            p.surface_variant
                                                        } else {
                                                            egui::Color32::TRANSPARENT
                                                        })
                                                        .stroke(egui::Stroke::NONE)
                                                        .corner_radius(5)
                                                        .min_size(egui::vec2(
                                                            ui.available_width(),
                                                            24.0,
                                                        ));
                                                        if ui.add(db_btn).clicked() {
                                                            if is_expanded {
                                                                app.expanded_dbs.remove(db);
                                                            } else {
                                                                app.expanded_dbs.insert(db.clone());
                                                                if matches!(
                                                                    conn.engine,
                                                                    DatabaseEngine::MariaDb
                                                                        | DatabaseEngine::MySql
                                                                ) && !is_active_db
                                                                {
                                                                    pending_cmd = Some(
                                                                        CoreCommand::RunQuery {
                                                                            connection_id: conn
                                                                                .id
                                                                                .clone(),
                                                                            query: format!(
                                                                                "USE `{}`;",
                                                                                db.replace(
                                                                                    '`', "``"
                                                                                )
                                                                            ),
                                                                        },
                                                                    );
                                                                }
                                                            }
                                                        }

                                                        if is_expanded {
                                                            ui.indent(
                                                                format!(
                                                                    "db_indent_{}_{}",
                                                                    conn.id, db
                                                                ),
                                                                |ui| {
                                                                    if db_tables.is_empty() {
                                                                        ui.colored_label(
                                                                            p.on_surface_variant,
                                                                            egui::RichText::new(
                                                                                s.no_tables,
                                                                            )
                                                                            .small()
                                                                            .italics(),
                                                                        );
                                                                    }
                                                                    for table in db_tables {
                                                                        let key = format!(
                                                                            "{db}.{}",
                                                                            table.name
                                                                        );
                                                                        let is_tbl_selected = app
                                                                            .selected_table
                                                                            .as_deref()
                                                                            == Some(key.as_str());
                                                                        let row_frame =
                                                                            egui::Frame::new()
                                                                                .fill(if is_tbl_selected {
                                                                                    p.primary_soft
                                                                                } else {
                                                                                    egui::Color32::TRANSPARENT
                                                                                })
                                                                                .stroke(if is_tbl_selected {
                                                                                    egui::Stroke::new(1.0_f32, p.primary_border)
                                                                                } else {
                                                                                    egui::Stroke::NONE
                                                                                })
                                                                                .corner_radius(5)
                                                                                .inner_margin(egui::Margin::symmetric(6, 3));
                                                                        let resp = row_frame
                                                                            .show(ui, |ui| {
                                                                                ui.horizontal(|ui| {
                                                                                    let lbl = egui::RichText::new(&table.name)
                                                                                        .monospace()
                                                                                        .small()
                                                                                        .color(if is_tbl_selected {
                                                                                            p.primary
                                                                                        } else {
                                                                                            p.on_surface_variant
                                                                                        });
                                                                                    let lbl = if is_tbl_selected {
                                                                                        lbl.strong()
                                                                                    } else {
                                                                                        lbl
                                                                                    };
                                                                                    ui.label(lbl);
                                                                                    ui.with_layout(
                                                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                                                        |ui| {
                                                                                            ui.label(
                                                                                                egui::RichText::new(format!("{}c", table.columns.len()))
                                                                                                    .monospace()
                                                                                                    .small()
                                                                                                    .color(p.on_surface_variant),
                                                                                            );
                                                                                        },
                                                                                    );
                                                                                });
                                                                            })
                                                                            .response
                                                                            .interact(egui::Sense::click());
                                                                        if resp.clicked() {
                                                                            app.selected_table =
                                                                                Some(key);
                                                                            let is_mysql = matches!(
                                                                                conn.engine,
                                                                                DatabaseEngine::MariaDb
                                                                                    | DatabaseEngine::MySql
                                                                            );
                                                                            let target = if is_mysql
                                                                                && !is_active_db
                                                                            {
                                                                                format!(
                                                                                    "`{}`.`{}`",
                                                                                    db.replace(
                                                                                        '`', "``"
                                                                                    ),
                                                                                    table
                                                                                        .name
                                                                                        .replace(
                                                                                            '`',
                                                                                            "``"
                                                                                        )
                                                                                )
                                                                            } else {
                                                                                table.name.clone()
                                                                            };
                                                                            next_query = Some(
                                                                                match conn.engine {
                                                                                    DatabaseEngine::MongoDb => {
                                                                                        format!(
                                                                                            r#"{{"collection": "{}", "action": "find", "limit": 25}}"#,
                                                                                            table.name
                                                                                        )
                                                                                    }
                                                                                    _ => format!(
                                                                                        "SELECT * FROM {target} LIMIT 25;"
                                                                                    ),
                                                                                },
                                                                            );
                                                                            run_after_pick = true;
                                                                        }
                                                                    }
                                                                },
                                                            );
                                                        }
                                                    }
                                                } else {
                                                    ui.colored_label(
                                                        p.on_surface_variant,
                                                        egui::RichText::new(s.connect_to_browse)
                                                            .small(),
                                                    );
                                                }
                                            }
                                        });
                                    ui.add_space(8.0);
                                }
                            });
                    }
                }
                DockTab::LocalhostEngine => {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(s.project_autoboot)
                                .size(13.5)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            theme::pill_badge(
                                ui,
                                ".env",
                                p.success_container,
                                p.on_success_container,
                            );
                        });
                    });
                    ui.add_space(10.0);
                    let engines = app.local_engines.clone();
                    for eng in &engines {
                        let active = eng.running;
                        let stroke = if active {
                            egui::Stroke::new(1.5_f32, p.primary)
                        } else {
                            egui::Stroke::new(1.0_f32, p.outline_variant)
                        };
                        egui::Frame::new()
                            .fill(p.surface_lowest)
                            .stroke(stroke)
                            .corner_radius(8)
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.strong(&eng.display_name);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let (lbl, bg, fg) = if active {
                                                (
                                                    s.active,
                                                    p.success_container,
                                                    p.on_success_container,
                                                )
                                            } else {
                                                (
                                                    s.sleeping,
                                                    p.surface_container,
                                                    p.on_surface_variant,
                                                )
                                            };
                                            theme::pill_badge(ui, lbl, bg, fg);
                                        },
                                    );
                                });
                                let port_txt = if eng.default_port == 0 {
                                    "embedded".to_string()
                                } else {
                                    format!(":{}", eng.running_port.unwrap_or(eng.default_port))
                                };
                                ui.label(
                                    egui::RichText::new(port_txt)
                                        .monospace()
                                        .small()
                                        .color(p.on_surface_variant),
                                );
                            });
                        ui.add_space(6.0);
                    }
                }
                DockTab::ErdSqlMaker => {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(s.node_canvas)
                                .size(13.5)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let db_name = app
                                .schema
                                .as_ref()
                                .and_then(|sc| sc.database.as_deref())
                                .unwrap_or("public");
                            ui.label(
                                egui::RichText::new(db_name)
                                    .monospace()
                                    .small()
                                    .color(p.on_surface_variant),
                            );
                        });
                    });
                    ui.add_space(10.0);
                    if let Some(schema) = &app.schema {
                        let items: Vec<_> = if let Some(active) = &schema.database {
                            let filtered: Vec<_> = schema
                                .tables
                                .iter()
                                .filter(|t| t.schema.as_deref() == Some(active.as_str()))
                                .collect();
                            if filtered.is_empty() {
                                schema.tables.iter().collect()
                            } else {
                                filtered
                            }
                        } else {
                            schema.tables.iter().collect()
                        };
                        for tbl in items {
                            let has_fk = tbl.columns.iter().any(|c| c.foreign_key_table.is_some());
                            egui::Frame::new()
                                .fill(p.surface_lowest)
                                .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                                .corner_radius(6)
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(&tbl.name).monospace().small());
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let (tag, col) = if has_fk {
                                                    ("FK", p.warning)
                                                } else {
                                                    ("PK", p.primary)
                                                };
                                                ui.colored_label(
                                                    col,
                                                    egui::RichText::new(tag).small().strong(),
                                                );
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    } else {
                        for (name, tag) in [("users", "PK"), ("invoices", "FK"), ("payments", "FK")] {
                            egui::Frame::new()
                                .fill(p.surface_lowest)
                                .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                                .corner_radius(6)
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(name).monospace().small());
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.colored_label(
                                                    if tag == "PK" { p.primary } else { p.warning },
                                                    egui::RichText::new(tag).small().strong(),
                                                );
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    }
                }
                DockTab::MigratorDiff => {
                    ui.label(
                        egui::RichText::new(s.export_order)
                            .size(13.5)
                            .strong()
                            .color(p.on_surface),
                    );
                    ui.add_space(10.0);
                    for (tab, title) in [
                        (MigratorTab::Export, "1. Smart Cross-Engine Export"),
                        (MigratorTab::Diff, "2. Local-to-Remote Schema Diff"),
                    ] {
                        let active = app.migrator_tab == tab;
                        let btn = egui::Button::new(
                            egui::RichText::new(title)
                                .small()
                                .strong()
                                .color(if active {
                                    p.on_surface
                                } else {
                                    p.on_surface_variant
                                }),
                        )
                        .fill(p.surface_lowest)
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            if active {
                                p.primary
                            } else {
                                p.outline_variant
                            },
                        ))
                        .corner_radius(6)
                        .min_size(egui::vec2(ui.available_width(), 34.0));
                        if ui.add(btn).clicked() {
                            app.migrator_tab = tab;
                        }
                        ui.add_space(6.0);
                    }
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("SAFE EXPORT ORDER")
                            .small()
                            .strong()
                            .color(p.on_surface_variant),
                    );
                    ui.colored_label(
                        p.on_surface_variant,
                        egui::RichText::new("1. CREATE TABLE (DDL)").monospace().small(),
                    );
                    ui.colored_label(
                        p.on_surface_variant,
                        egui::RichText::new("2. INSERT DATA (Batch)").monospace().small(),
                    );
                    ui.colored_label(
                        p.on_surface_variant,
                        egui::RichText::new("3. INDEX & FOREIGN KEY").monospace().small(),
                    );
                }
            }
        });

    if let Some(q) = next_query {
        app.query = q;
        if run_after_pick {
            app.try_run_query();
        }
    }
    if let Some(cmd) = pending_cmd {
        app.send(cmd);
    }
}

pub fn show_add_modal(ctx: &egui::Context, app: &mut OmniDbApp) {
    if !app.form.open {
        return;
    }

    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut save_config = None;
    let mut close_modal = false;

    egui::Window::new(s.conn_modal_title)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .fixed_size(egui::vec2(500.0, 0.0))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::new()
                .fill(p.surface_lowest)
                .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                .corner_radius(12)
                .inner_margin(egui::Margin::ZERO),
        )
        .show(ctx, |ui| {
            // Modal header
            egui::Frame::new()
                .fill(p.surface_low)
                .corner_radius(egui::CornerRadius {
                    nw: 12,
                    ne: 12,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(egui::Margin::symmetric(20, 14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(s.conn_modal_title)
                                    .size(16.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.label(
                                egui::RichText::new(s.conn_modal_sub)
                                    .small()
                                    .color(p.on_surface_variant),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });

            egui::Frame::new()
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(s.choose_driver).small().strong());
                    ui.add_space(4.0);
                    ui.columns(4, |cols| {
                        for (idx, (engine, default_port)) in [
                            (DatabaseEngine::Postgres, "5432"),
                            (DatabaseEngine::MariaDb, "3306"),
                            (DatabaseEngine::MongoDb, "27017"),
                            (DatabaseEngine::Sqlite, ""),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let active = app.form.engine == *engine;
                            let btn = if active {
                                theme::primary_button(theme::engine_label(*engine), &p)
                            } else {
                                theme::secondary_button(theme::engine_label(*engine), &p)
                            };
                            if cols[idx]
                                .add_sized([cols[idx].available_width(), 32.0], btn)
                                .clicked()
                            {
                                app.form.engine = *engine;
                                app.form.port = default_port.to_string();
                                if matches!(
                                    app.form.username.as_str(),
                                    "" | "postgres" | "root" | "omnidb_admin"
                                ) {
                                    app.form.username = match engine {
                                        DatabaseEngine::Postgres => "postgres".to_string(),
                                        DatabaseEngine::MariaDb | DatabaseEngine::MySql => {
                                            "root".to_string()
                                        }
                                        DatabaseEngine::MongoDb | DatabaseEngine::Sqlite => {
                                            String::new()
                                        }
                                    };
                                }
                            }
                        }
                    });
                    ui.add_space(10.0);

                    egui::Grid::new("conn_form_grid")
                        .num_columns(2)
                        .spacing([14.0, 10.0])
                        .show(ui, |ui| {
                            ui.label(s.conn_name);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.form.name)
                                    .desired_width(300.0),
                            );
                            ui.end_row();

                            if app.form.engine == DatabaseEngine::Sqlite {
                                ui.label(s.file_path);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.form.file_path)
                                        .desired_width(300.0),
                                );
                                ui.end_row();
                            } else {
                                ui.label(s.host);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.form.host)
                                        .desired_width(300.0),
                                );
                                ui.end_row();
                                ui.label(s.port);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.form.port)
                                        .desired_width(300.0),
                                );
                                ui.end_row();
                                ui.label(s.username);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.form.username)
                                        .desired_width(300.0),
                                );
                                ui.end_row();
                                ui.label(s.password);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.form.password)
                                        .password(true)
                                        .desired_width(300.0),
                                );
                                ui.end_row();
                                ui.label(s.database);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.form.database)
                                        .desired_width(300.0),
                                );
                                ui.end_row();
                            }

                            ui.label(s.uri_optional);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.form.uri)
                                    .desired_width(300.0),
                            );
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    egui::Frame::new()
                        .fill(p.success_container)
                        .corner_radius(6)
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.colored_label(
                                p.on_success_container,
                                egui::RichText::new(s.keyring_notice).small(),
                            );
                        });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(theme::primary_button(s.save_keychain, &p)).clicked() {
                                save_config = Some(app.form.build_config());
                                close_modal = true;
                            }
                            if ui.add(theme::secondary_button(s.cancel, &p)).clicked() {
                                close_modal = true;
                            }
                        });
                    });
                });
        });

    if let Some(cfg) = save_config {
        app.send(CoreCommand::AddConnection(cfg));
    }
    if close_modal {
        app.form.reset();
    }
}

pub fn show_destructive_modal(ctx: &egui::Context, app: &mut OmniDbApp) {
    let Some(prompt) = app.destructive_modal.clone() else {
        return;
    };

    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut confirm = false;
    let mut cancel = false;
    let mut rolled_back: Option<String> = None;

    egui::Window::new(s.destr_title)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .fixed_size(egui::vec2(500.0, 0.0))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::new()
                .fill(p.surface_lowest)
                .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                .corner_radius(12)
                .inner_margin(egui::Margin::ZERO),
        )
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.warning_container)
                .corner_radius(egui::CornerRadius {
                    nw: 12,
                    ne: 12,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(egui::Margin::symmetric(20, 14))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(s.destr_title)
                            .size(16.0)
                            .strong()
                            .color(p.on_warning_container),
                    );
                    ui.label(
                        egui::RichText::new(s.destr_sub)
                            .small()
                            .color(p.on_warning_container),
                    );
                });

            egui::Frame::new()
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    theme::pill_badge(ui, &prompt.badge, p.error_container, p.on_error_container);
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(p.surface_low)
                        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                        .corner_radius(6)
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(egui::RichText::new(&prompt.query).monospace()).wrap());
                        });
                    ui.add_space(6.0);
                    ui.colored_label(p.error, egui::RichText::new(s.destr_impact).small());

                    if !app.snapshots.is_empty() {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        for snap in app.snapshots.iter().take(3) {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("#{}", snap.id))
                                        .monospace()
                                        .strong()
                                        .color(p.primary),
                                );
                                ui.label(format!(
                                    "{} ({}t/{}r)",
                                    snap.label, snap.tables_captured, snap.rows_captured
                                ));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                theme::secondary_button(s.rollback, &p)
                                                    .min_size(egui::vec2(0.0, 24.0)),
                                            )
                                            .clicked()
                                        {
                                            rolled_back = Some(snap.id.clone());
                                        }
                                    },
                                );
                            });
                        }
                    }

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(theme::primary_button(s.destr_confirm, &p)).clicked() {
                                confirm = true;
                            }
                            if ui.add(theme::secondary_button(s.destr_cancel, &p)).clicked() {
                                cancel = true;
                            }
                        });
                    });
                });
        });

    if cancel {
        app.destructive_modal = None;
    } else if let Some(id) = rolled_back {
        app.destructive_modal = None;
        app.send(CoreCommand::RollbackSnapshot {
            connection_id: prompt.connection_id,
            snapshot_id: id,
        });
    } else if confirm {
        app.destructive_modal = None;
        app.send(CoreCommand::RunQueryWithSnapshot {
            connection_id: prompt.connection_id,
            query: prompt.query,
        });
    }
}
