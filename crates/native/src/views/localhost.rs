use eframe::egui;
use omnidb_core::DatabaseEngine;

use crate::app::{CoreCommand, DockTab, OmniDbApp};
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);
    let mut pending_cmd: Option<CoreCommand> = None;

    ui.horizontal(|ui| {
        ui.heading(s.local_mgr_title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(s.scan_ports).clicked() {
                pending_cmd = Some(CoreCommand::RefreshLocalEngines);
            }
        });
    });

    ui.add_space(10.0);
    let engines = app.local_engines.clone();
    if engines.is_empty() {
        ui.colored_label(p.on_surface_variant, "Detecting local database engines...");
    }

    for pair in engines.chunks(2) {
        ui.columns(2, |cols| {
            for (idx, eng) in pair.iter().enumerate() {
                let is_sqlite = eng.engine == DatabaseEngine::Sqlite;
                egui::Frame::new()
                    .fill(p.surface_lowest)
                    .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                    .corner_radius(6)
                    .inner_margin(12)
                    .show(&mut cols[idx], |ui| {
                        ui.horizontal(|ui| {
                            ui.strong(&eng.display_name);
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
                                egui::Frame::new()
                                    .fill(bg)
                                    .corner_radius(4)
                                    .inner_margin(egui::Margin::symmetric(6, 2))
                                    .show(ui, |ui| {
                                        ui.colored_label(fg, lbl);
                                    });
                            });
                        });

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
                        ui.colored_label(p.on_surface_variant, detail);
                        if let Some(bin) = &eng.binary_path {
                            ui.label(
                                egui::RichText::new(bin)
                                    .small()
                                    .monospace()
                                    .color(p.on_surface_variant),
                            );
                        }
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if eng.running && !is_sqlite {
                                if ui.button(s.dock_query).clicked() {
                                    app.active_dock = DockTab::QueryEditor;
                                }
                                let stop_btn = egui::Button::new(
                                    egui::RichText::new(s.stop).color(egui::Color32::WHITE),
                                )
                                .fill(p.error);
                                if ui.add_enabled(!app.busy, stop_btn).clicked() {
                                    pending_cmd =
                                        Some(CoreCommand::StopLocalEngine(eng.service_id.clone()));
                                }
                            } else {
                                let start_btn = egui::Button::new(
                                    egui::RichText::new(s.start).color(p.on_primary),
                                )
                                .fill(p.primary);
                                if ui
                                    .add_enabled(!app.busy && eng.installed, start_btn)
                                    .clicked()
                                {
                                    pending_cmd = Some(CoreCommand::StartLocalEngine(eng.engine));
                                }
                            }
                        });
                    });
            }
        });
        ui.add_space(8.0);
    }

    if let Some(cmd) = pending_cmd {
        app.send(cmd);
    }
}
