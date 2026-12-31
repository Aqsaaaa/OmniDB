use eframe::egui;
use omnidb_core::DatabaseEngine;

use crate::app::{CoreCommand, OmniDbApp, SidebarTab};
use crate::theme;

pub fn engine_badge(engine: DatabaseEngine) -> &'static str {
    match engine {
        DatabaseEngine::Sqlite => "SQLite",
        DatabaseEngine::MariaDb => "MariaDB",
        DatabaseEngine::MySql => "MySQL",
        DatabaseEngine::Postgres => "Postgres",
        DatabaseEngine::MongoDb => "MongoDB",
    }
}

pub fn show(ctx: &egui::Context, app: &mut OmniDbApp) {
    let mut pending_cmd: Option<CoreCommand> = None;
    let mut open_table: Option<String> = None;
    let mut open_history: Option<String> = None;
    let dark = app.theme.is_dark();
    let p = theme::palette(app.theme);

    egui::SidePanel::left("sidebar")
        .default_width(270.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("OmniDB Studio")
                        .size(15.0)
                        .strong()
                        .color(p.primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let demo_btn = egui::Button::new(
                        egui::RichText::new("Demo").small().strong().color(p.primary_text),
                    )
                    .fill(p.primary);
                    if ui.add_enabled(!app.busy, demo_btn).clicked() {
                        pending_cmd = Some(CoreCommand::SeedDemoSqlite);
                    }
                    if ui.small_button("+ New").clicked() {
                        app.form.open = true;
                    }
                });
            });
            ui.separator();

            if app.connections.is_empty() {
                egui::Frame::new()
                    .fill(p.accent_bg)
                    .corner_radius(8)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("No connections yet")
                                .small()
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new("Click Demo or + New to start.")
                                .small()
                                .color(p.muted),
                        );
                    });
            }

            let connections = app.connections.clone();
            for conn in &connections {
                let is_active = app.active_ids.contains(&conn.id);
                let is_selected = app.selected_connection_id.as_deref() == Some(conn.id.as_str());
                let fill = if is_selected { p.accent_bg } else { p.card_bg };
                let stroke = if is_selected {
                    egui::Stroke::new(1.5_f32, p.primary)
                } else {
                    egui::Stroke::new(1.0_f32, p.card_stroke)
                };

                egui::Frame::new()
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(8)
                    .inner_margin(6)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let dot = if is_active { p.success } else { p.muted };
                            ui.colored_label(dot, "●");
                            if ui
                                .selectable_label(is_selected, egui::RichText::new(&conn.name).strong())
                                .clicked()
                                && is_active
                            {
                                app.selected_connection_id = Some(conn.id.clone());
                                pending_cmd = Some(CoreCommand::RefreshSchema(conn.id.clone()));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.colored_label(
                                    theme::engine_color(conn.engine, dark),
                                    egui::RichText::new(engine_badge(conn.engine)).small().strong(),
                                );
                            });
                        });
                        ui.horizontal(|ui| {
                            if is_active {
                                if ui.small_button("Disconnect").clicked() {
                                    pending_cmd = Some(CoreCommand::Disconnect(conn.id.clone()));
                                }
                            } else {
                                let btn = egui::Button::new(
                                    egui::RichText::new("Connect").small().color(p.primary_text),
                                )
                                .fill(p.primary);
                                if ui.add(btn).clicked() {
                                    pending_cmd = Some(CoreCommand::Connect(conn.id.clone()));
                                }
                            }
                            if ui
                                .small_button(egui::RichText::new("Delete").color(p.danger))
                                .clicked()
                            {
                                pending_cmd = Some(CoreCommand::DeleteConnection(conn.id.clone()));
                            }
                        });
                    });
                ui.add_space(4.0);
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut app.sidebar_tab, SidebarTab::Entities, "Tables");
                ui.selectable_value(&mut app.sidebar_tab, SidebarTab::History, "History");
                if app.sidebar_tab == SidebarTab::Entities {
                    if let Some(id) = app.selected_connection_id.clone() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Refresh").clicked() {
                                pending_cmd = Some(CoreCommand::RefreshSchema(id));
                            }
                        });
                    }
                }
            });
            ui.add_space(4.0);

            egui::ScrollArea::vertical().show(ui, |ui| match app.sidebar_tab {
                SidebarTab::Entities => {
                    if let Some(schema) = &app.schema {
                        for table in &schema.tables {
                            egui::CollapsingHeader::new(format!(
                                "{} ({}c)",
                                table.name,
                                table.columns.len()
                            ))
                            .id_salt(format!("tbl_{}", table.name))
                            .show(ui, |ui| {
                                if ui.small_button("Open Data Tab").clicked() {
                                    open_table = Some(table.name.clone());
                                }
                                for col in &table.columns {
                                    let tag = if col.is_primary_key {
                                        " [PK]"
                                    } else if col.foreign_key_table.is_some() {
                                        " [FK]"
                                    } else {
                                        ""
                                    };
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "  {}  {}{}",
                                            col.name, col.data_type, tag
                                        ))
                                        .small()
                                        .color(p.muted),
                                    );
                                }
                            });
                        }
                    } else {
                        ui.colored_label(p.muted, "Connect to browse tables.");
                    }
                }
                SidebarTab::History => {
                    if app.history.is_empty() {
                        ui.colored_label(p.muted, "No queries run yet.");
                    } else {
                        for item in &app.history {
                            let label = if item.len() > 40 {
                                format!("{}...", &item[..40])
                            } else {
                                item.clone()
                            };
                            if ui.small_button(label).clicked() {
                                open_history = Some(item.clone());
                            }
                        }
                    }
                }
            });
        });

    if let Some(table_name) = open_table {
        app.open_table_tab(table_name);
    }
    if let Some(q) = open_history {
        app.new_sql_tab(q);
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
    let mut save_config = None;
    let mut close_modal = false;

    egui::Window::new("New Connection")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::Grid::new("conn_form_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut app.form.name);
                    ui.end_row();

                    ui.label("Engine:");
                    egui::ComboBox::from_id_salt("engine_select")
                        .selected_text(engine_badge(app.form.engine))
                        .show_ui(ui, |ui| {
                            for engine in [
                                DatabaseEngine::Sqlite,
                                DatabaseEngine::MariaDb,
                                DatabaseEngine::MySql,
                                DatabaseEngine::Postgres,
                                DatabaseEngine::MongoDb,
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut app.form.engine,
                                        engine,
                                        engine_badge(engine),
                                    )
                                    .changed()
                                {
                                    app.form.port = match engine {
                                        DatabaseEngine::MariaDb | DatabaseEngine::MySql => "3306",
                                        DatabaseEngine::Postgres => "5432",
                                        DatabaseEngine::MongoDb => "27017",
                                        DatabaseEngine::Sqlite => "",
                                    }
                                    .to_string();
                                }
                            }
                        });
                    ui.end_row();

                    if app.form.engine == DatabaseEngine::Sqlite {
                        ui.label("File path:");
                        ui.text_edit_singleline(&mut app.form.file_path);
                        ui.end_row();
                    } else {
                        ui.label("Host:");
                        ui.text_edit_singleline(&mut app.form.host);
                        ui.end_row();

                        ui.label("Port:");
                        ui.text_edit_singleline(&mut app.form.port);
                        ui.end_row();

                        ui.label("Username:");
                        ui.text_edit_singleline(&mut app.form.username);
                        ui.end_row();

                        ui.label("Password:");
                        ui.add(egui::TextEdit::singleline(&mut app.form.password).password(true));
                        ui.end_row();

                        ui.label("Database:");
                        ui.text_edit_singleline(&mut app.form.database);
                        ui.end_row();
                    }

                    ui.label("URI (optional):");
                    ui.text_edit_singleline(&mut app.form.uri);
                    ui.end_row();
                });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close_modal = true;
                }
                let can_save = !app.form.name.trim().is_empty();
                let save_btn = egui::Button::new(
                    egui::RichText::new("Save Connection")
                        .strong()
                        .color(p.primary_text),
                )
                .fill(p.primary);
                if ui.add_enabled(can_save, save_btn).clicked() {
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
