use eframe::egui;
use omnidb_core::DatabaseEngine;

use crate::app::{CoreCommand, OmniDbApp};
use crate::{i18n, theme};

fn format_sql_basic(sql: &str) -> String {
    let mut out = sql.trim().replace("\r\n", "\n");
    for kw in [
        "FROM",
        "WHERE",
        "INNER JOIN",
        "LEFT JOIN",
        "RIGHT JOIN",
        "JOIN",
        "GROUP BY",
        "ORDER BY",
        "LIMIT",
    ] {
        let needle = format!(" {kw} ");
        let replacement = format!("\n{kw} ");
        out = out.replace(&needle, &replacement);
    }
    out
}

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let f5_or_cmd_enter = ui.input(|i| {
        i.key_pressed(egui::Key::F5) || (i.modifiers.command && i.key_pressed(egui::Key::Enter))
    });
    let is_connected = app
        .selected_connection_id
        .as_deref()
        .is_some_and(|id| app.active_ids.contains(id));
    let can_run = is_connected && !app.busy && !app.query.trim().is_empty();
    let mut should_run = false;
    let mut rollback_id: Option<String> = None;
    let mut dismiss_notice = false;

    // Toolbar matching WebGUI QueryWorkspaceView
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(can_run, theme::primary_button(s.run_f5, &p))
            .clicked()
            || (f5_or_cmd_enter && can_run)
        {
            should_run = true;
        }
        if ui.add(theme::secondary_button(s.format_sql, &p)).clicked() {
            app.query = format_sql_basic(&app.query);
        }
        if ui
            .add_enabled(
                is_connected && !app.busy,
                theme::secondary_button(s.take_snapshot, &p),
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
                        .strong()
                        .color(p.on_warning_container),
                )
                .fill(p.warning_container)
                .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                .corner_radius(6)
                .min_size(egui::vec2(0.0, 30.0))
            } else {
                theme::secondary_button(pii_label, &p).min_size(egui::vec2(0.0, 30.0))
            };
            if ui.add(pii_btn).clicked() {
                app.pii_blur = !app.pii_blur;
            }
            theme::pill_badge(ui, s.duckdb_badge, p.surface_variant, p.on_surface_variant);
        });
    });

    // Time-Travel Snapshot Alert Banner
    if let Some(latest) = app.snapshots.first() {
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(p.warning_container)
            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} #{} Ready",
                                s.snapshot_ready_prefix, latest.id
                            ))
                            .strong()
                            .color(p.on_warning_container),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{} ({}t / {}r • {})",
                                latest.label,
                                latest.tables_captured,
                                latest.rows_captured,
                                latest.created_at
                            ))
                            .small()
                            .color(p.on_warning_container),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                theme::secondary_button(s.instant_rollback, &p)
                                    .min_size(egui::vec2(0.0, 28.0)),
                            )
                            .clicked()
                        {
                            rollback_id = Some(latest.id.clone());
                        }
                    });
                });
            });
    }

    if let Some(notice) = app.notice_message.as_deref() {
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(p.success_container)
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(notice)
                            .small()
                            .strong()
                            .color(p.on_success_container),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            dismiss_notice = true;
                        }
                    });
                });
            });
    }
    if dismiss_notice {
        app.notice_message = None;
    }

    if let Some(id) = rollback_id {
        if let Some(conn_id) = app.selected_connection_id.clone() {
            app.send(CoreCommand::RollbackSnapshot {
                connection_id: conn_id,
                snapshot_id: id,
            });
        }
    }

    let is_mongo = app
        .selected_connection_id
        .as_deref()
        .and_then(|id| app.connections.iter().find(|c| c.id == id))
        .is_some_and(|c| c.engine == DatabaseEngine::MongoDb);
    let file_name = if is_mongo {
        "mongo_command.json"
    } else {
        "cross_db_join.sql"
    };

    // Styled SQL Editor Card with header strip matching Monaco card in WebGUI
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(8)
        .inner_margin(egui::Margin::ZERO)
        .show(ui, |ui| {
            egui::Frame::new()
                .fill(p.surface_low)
                .corner_radius(egui::CornerRadius {
                    nw: 8,
                    ne: 8,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(egui::Margin::symmetric(14, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(file_name)
                                .monospace()
                                .small()
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("SQL / MongoDB via omnidb-core")
                                    .small()
                                    .color(p.on_surface_variant),
                            );
                        });
                    });
                });
            let sep_rect = ui.available_rect_before_wrap();
            ui.painter().line_segment(
                [sep_rect.left_top(), sep_rect.right_top()],
                egui::Stroke::new(1.0_f32, p.outline_variant),
            );
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("query_editor_scroll")
                        .max_height(175.0)
                        .show(ui, |ui| {
                            ui.add_sized(
                                [ui.available_width(), 145.0],
                                egui::TextEdit::multiline(&mut app.query)
                                    .code_editor()
                                    .frame(false)
                                    .hint_text("SELECT * FROM users LIMIT 25;"),
                            );
                        });
                });
        });

    if should_run {
        app.try_run_query();
    }
}
