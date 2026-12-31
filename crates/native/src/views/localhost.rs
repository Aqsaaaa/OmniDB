use eframe::egui;
use omnidb_core::DatabaseEngine;

use crate::app::{CoreCommand, DockTab, OmniDbApp};
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut pending_cmd: Option<CoreCommand> = None;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(s.local_mgr_title)
                    .size(18.0)
                    .strong()
                    .color(p.on_surface),
            );
            ui.label(
                egui::RichText::new(s.localhost_sub)
                    .small()
                    .color(p.on_surface_variant),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(theme::secondary_button(s.scan_ports, &p)).clicked() {
                pending_cmd = Some(CoreCommand::RefreshLocalEngines);
            }
        });
    });

    ui.add_space(16.0);
    let engines = app.local_engines.clone();
    if engines.is_empty() {
        theme::card_frame(&p).show(ui, |ui| {
            ui.colored_label(p.on_surface_variant, "Detecting local database engines...");
        });
    }

    for pair in engines.chunks(2) {
        ui.columns(2, |cols| {
            for (idx, eng) in pair.iter().enumerate() {
                let is_sqlite = eng.engine == DatabaseEngine::Sqlite;
                theme::card_frame(&p).show(&mut cols[idx], |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(&eng.display_name)
                                    .size(15.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            let detail = if is_sqlite {
                                "Embedded • Zero-Port".to_string()
                            } else if eng.running {
                                format!(
                                    "127.0.0.1:{} • PID {}",
                                    eng.running_port.unwrap_or(eng.default_port),
                                    eng.pid.map(|v| v.to_string()).unwrap_or_else(|| "-".into())
                                )
                            } else {
                                format!("127.0.0.1:{}", eng.default_port)
                            };
                            ui.label(
                                egui::RichText::new(detail)
                                    .monospace()
                                    .small()
                                    .color(p.on_surface_variant),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (lbl, bg, fg) = if !eng.installed {
                                ("Missing", p.error_container, p.on_error_container)
                            } else if eng.running || is_sqlite {
                                (s.active, p.success_container, p.on_success_container)
                            } else if !eng.port_available {
                                (s.port_conflict, p.warning_container, p.on_warning_container)
                            } else {
                                (s.sleeping, p.surface_container, p.on_surface_variant)
                            };
                            theme::pill_badge(ui, lbl, bg, fg);
                        });
                    });

                    ui.add_space(6.0);
                    if let Some(bin) = &eng.binary_path {
                        ui.label(
                            egui::RichText::new(bin)
                                .small()
                                .monospace()
                                .color(p.on_surface_variant),
                        );
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if eng.running && !is_sqlite {
                                let stop_btn = egui::Button::new(
                                    egui::RichText::new(s.stop)
                                        .strong()
                                        .color(egui::Color32::WHITE),
                                )
                                .fill(p.error)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(6)
                                .min_size(egui::vec2(0.0, 30.0));
                                if ui.add_enabled(!app.busy, stop_btn).clicked() {
                                    pending_cmd =
                                        Some(CoreCommand::StopLocalEngine(eng.service_id.clone()));
                                }
                                if ui
                                    .add(
                                        theme::secondary_button(s.dock_query, &p)
                                            .min_size(egui::vec2(0.0, 30.0)),
                                    )
                                    .clicked()
                                {
                                    app.active_dock = DockTab::QueryEditor;
                                }
                            } else if ui
                                .add_enabled(
                                    !app.busy && eng.installed,
                                    theme::primary_button(s.start, &p)
                                        .min_size(egui::vec2(0.0, 30.0)),
                                )
                                .clicked()
                            {
                                pending_cmd = Some(CoreCommand::StartLocalEngine(eng.engine));
                            }
                        });
                    });
                });
            }
        });
        ui.add_space(10.0);
    }

    if let Some(cmd) = pending_cmd {
        app.send(cmd);
    }
}
