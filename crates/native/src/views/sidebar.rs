use eframe::egui;
use omnidb_core::DatabaseEngine;

use crate::app::{CoreCommand, DockTab, OmniDbApp};
use crate::{i18n, theme};

pub fn show(ctx: &egui::Context, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut pending_cmd: Option<CoreCommand> = None;
    let mut next_query: Option<String> = None;
    let mut run_after_pick = false;

    egui::SidePanel::left("sidebar")
        .default_width(240.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.add_space(6.0);
            match app.active_dock {
                DockTab::QueryEditor => {
                    ui.horizontal(|ui| {
                        ui.strong(s.connections_keyring);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("+").clicked() {
                                app.form.open = true;
                            }
                            let demo_btn = egui::Button::new(
                                egui::RichText::new(s.demo_sqlite)
                                    .small()
                                    .color(p.on_primary),
                            )
                            .fill(p.primary);
                            if ui.add_enabled(!app.busy, demo_btn).clicked() {
                                pending_cmd = Some(CoreCommand::SeedDemoSqlite);
                            }
                        });
                    });
                    ui.add_space(4.0);

                    if app.connections.is_empty() {
                        ui.colored_label(p.on_surface_variant, s.no_connections);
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
                                    egui::Frame::new()
                                        .fill(p.surface_lowest)
                                        .stroke(stroke)
                                        .corner_radius(6)
                                        .inner_margin(6)
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let label = if is_active {
                                                    egui::RichText::new(&conn.name).strong()
                                                } else {
                                                    egui::RichText::new(&conn.name)
                                                };
                                                if ui.selectable_label(is_selected, label).clicked()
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
                                                        let port_txt = conn
                                                            .port
                                                            .map(|pt| format!(":{pt}"))
                                                            .unwrap_or_else(|| ".db".to_string());
                                                        let color = if is_active {
                                                            p.success
                                                        } else {
                                                            p.on_surface_variant
                                                        };
                                                        ui.colored_label(
                                                            color,
                                                            egui::RichText::new(port_txt).small(),
                                                        );
                                                    },
                                                );
                                            });
                                            ui.horizontal(|ui| {
                                                if is_active {
                                                    if ui.small_button(s.disconnect).clicked() {
                                                        pending_cmd = Some(
                                                            CoreCommand::Disconnect(
                                                                conn.id.clone(),
                                                            ),
                                                        );
                                                    }
                                                } else if ui.small_button(s.connect).clicked() {
                                                    app.selected_connection_id =
                                                        Some(conn.id.clone());
                                                    pending_cmd = Some(CoreCommand::Connect(
                                                        conn.id.clone(),
                                                    ));
                                                }
                                                if ui
                                                    .small_button(
                                                        egui::RichText::new(s.delete)
                                                            .color(p.error),
                                                    )
                                                    .clicked()
                                                {
                                                    pending_cmd = Some(
                                                        CoreCommand::DeleteConnection(
                                                            conn.id.clone(),
                                                        ),
                                                    );
                                                }
                                            });

                                            if is_selected && is_active {
                                                ui.separator();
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
                                                            if ui.small_button(s.refresh).clicked()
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
                                                        let hdr_text = egui::RichText::new(format!(
                                                            "{arrow} {db} ({})",
                                                            db_tables.len()
                                                        ))
                                                        .small()
                                                        .strong()
                                                        .color(if is_active_db {
                                                            p.primary
                                                        } else {
                                                            p.on_surface
                                                        });
                                                        if ui
                                                            .selectable_label(
                                                                is_active_db,
                                                                hdr_text,
                                                            )
                                                            .clicked()
                                                        {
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
                                                                                "(empty)",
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
                                                                        let lbl =
                                                                            egui::RichText::new(
                                                                                format!(
                                                                                    "{} ({}c)",
                                                                                    table.name,
                                                                                    table
                                                                                        .columns
                                                                                        .len()
                                                                                ),
                                                                            )
                                                                            .small()
                                                                            .color(
                                                                                if is_tbl_selected {
                                                                                    p.primary
                                                                                } else {
                                                                                    p.on_surface
                                                                                },
                                                                            );
                                                                        let lbl = if is_tbl_selected
                                                                        {
                                                                            lbl.strong()
                                                                        } else {
                                                                            lbl
                                                                        };
                                                                        if ui
                                                                            .selectable_label(
                                                                                is_tbl_selected,
                                                                                lbl,
                                                                            )
                                                                            .clicked()
                                                                        {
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
                                    ui.add_space(4.0);
                                }
                            });
                    }
                }
                DockTab::LocalhostEngine => {
                    ui.strong(s.project_autoboot);
                    ui.add_space(4.0);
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
                            .corner_radius(6)
                            .inner_margin(8)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.strong(&eng.display_name);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.colored_label(
                                                if active {
                                                    p.success
                                                } else {
                                                    p.on_surface_variant
                                                },
                                                if active { s.active } else { s.sleeping },
                                            );
                                        },
                                    );
                                });
                                let port_txt = if eng.default_port == 0 {
                                    "embedded".to_string()
                                } else {
                                    format!(":{}", eng.running_port.unwrap_or(eng.default_port))
                                };
                                ui.colored_label(p.on_surface_variant, port_txt);
                            });
                        ui.add_space(4.0);
                    }
                }
                DockTab::ErdSqlMaker => {
                    ui.strong(s.node_canvas);
                    ui.add_space(4.0);
                    for (name, tag) in [("users", "PK"), ("invoices", "FK"), ("payments", "FK")] {
                        egui::Frame::new()
                            .fill(p.surface_lowest)
                            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                            .corner_radius(6)
                            .inner_margin(6)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(name);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.colored_label(
                                                if tag == "PK" { p.primary } else { p.warning },
                                                tag,
                                            );
                                        },
                                    );
                                });
                            });
                        ui.add_space(2.0);
                    }
                }
                DockTab::MigratorDiff => {
                    ui.strong(s.export_order);
                    ui.add_space(4.0);
                    ui.colored_label(p.on_surface_variant, "1. CREATE TABLE");
                    ui.colored_label(p.on_surface_variant, "2. INSERT DATA");
                    ui.colored_label(p.on_surface_variant, "3. INDEX & FK");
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
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.colored_label(p.on_surface_variant, s.conn_modal_sub);
            ui.add_space(8.0);
            ui.label(egui::RichText::new(s.choose_driver).strong());
            ui.horizontal(|ui| {
                for (engine, default_port) in [
                    (DatabaseEngine::Postgres, "5432"),
                    (DatabaseEngine::MariaDb, "3306"),
                    (DatabaseEngine::MongoDb, "27017"),
                    (DatabaseEngine::Sqlite, ""),
                ] {
                    let active = app.form.engine == engine;
                    let btn = if active {
                        egui::Button::new(
                            egui::RichText::new(theme::engine_label(engine))
                                .color(p.on_primary)
                                .strong(),
                        )
                        .fill(p.primary)
                    } else {
                        egui::Button::new(theme::engine_label(engine)).fill(p.surface_low)
                    };
                    if ui.add(btn).clicked() {
                        app.form.engine = engine;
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
                                DatabaseEngine::MongoDb | DatabaseEngine::Sqlite => String::new(),
                            };
                        }
                    }
                }
            });
            ui.add_space(8.0);

            egui::Grid::new("conn_form_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label(s.conn_name);
                    ui.text_edit_singleline(&mut app.form.name);
                    ui.end_row();

                    if app.form.engine == DatabaseEngine::Sqlite {
                        ui.label(s.file_path);
                        ui.text_edit_singleline(&mut app.form.file_path);
                        ui.end_row();
                    } else {
                        ui.label(s.host);
                        ui.text_edit_singleline(&mut app.form.host);
                        ui.end_row();
                        ui.label(s.port);
                        ui.text_edit_singleline(&mut app.form.port);
                        ui.end_row();
                        ui.label(s.username);
                        ui.text_edit_singleline(&mut app.form.username);
                        ui.end_row();
                        ui.label(s.password);
                        ui.add(egui::TextEdit::singleline(&mut app.form.password).password(true));
                        ui.end_row();
                        ui.label(s.database);
                        ui.text_edit_singleline(&mut app.form.database);
                        ui.end_row();
                    }

                    ui.label(s.uri_optional);
                    ui.text_edit_singleline(&mut app.form.uri);
                    ui.end_row();
                });

            ui.add_space(8.0);
            egui::Frame::new()
                .fill(p.success_container)
                .corner_radius(6)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.colored_label(
                        p.on_success_container,
                        egui::RichText::new(s.keyring_notice).small(),
                    );
                });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(s.cancel).clicked() {
                    close_modal = true;
                }
                let save_btn = egui::Button::new(
                    egui::RichText::new(s.save_keychain)
                        .strong()
                        .color(p.on_primary),
                )
                .fill(p.primary);
                if ui.add(save_btn).clicked() {
                    save_config = Some(app.form.build_config());
                    close_modal = true;
                }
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
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.warning_container)
                .corner_radius(6)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.colored_label(p.on_warning_container, s.destr_sub);
                });
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(p.error_container)
                .corner_radius(4)
                .inner_margin(4)
                .show(ui, |ui| {
                    ui.colored_label(
                        p.on_error_container,
                        egui::RichText::new(&prompt.badge).small().strong(),
                    );
                });
            ui.add_space(4.0);
            ui.monospace(&prompt.query);
            ui.colored_label(p.error, egui::RichText::new(s.destr_impact).small());

            ui.add_space(8.0);
            for snap in app.snapshots.iter().take(3) {
                ui.horizontal(|ui| {
                    ui.colored_label(p.primary, format!("#{}", snap.id));
                    ui.label(format!(
                        "{} ({}t/{}r)",
                        snap.label, snap.tables_captured, snap.rows_captured
                    ));
                    if ui.small_button(s.rollback).clicked() {
                        rolled_back = Some(snap.id.clone());
                    }
                });
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(s.destr_cancel).clicked() {
                    cancel = true;
                }
                let ok_btn = egui::Button::new(
                    egui::RichText::new(s.destr_confirm)
                        .strong()
                        .color(p.on_primary),
                )
                .fill(p.primary);
                if ui.add(ok_btn).clicked() {
                    confirm = true;
                }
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
