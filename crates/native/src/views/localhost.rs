use eframe::egui;
use omnidb_core::manager::InstallStatus;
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
                let prog = app
                    .install_progress
                    .iter()
                    .find(|pr| pr.engine == eng.engine)
                    .cloned();
                let is_installing = prog
                    .as_ref()
                    .is_some_and(|pr| {
                        matches!(
                            pr.status,
                            InstallStatus::Downloading | InstallStatus::Extracting
                        )
                    });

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
                            let (lbl, bg, fg) = if is_installing {
                                let status_txt = match prog.as_ref().map(|x| x.status) {
                                    Some(InstallStatus::Extracting) => "Extracting",
                                    _ => "Downloading",
                                };
                                (status_txt, p.warning_container, p.on_warning_container)
                            } else if !eng.installed {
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
                    let meta_line = if let Some(bin) = &eng.binary_path {
                        bin.clone()
                    } else {
                        format!("Missing • v{} ({})", eng.download_version, eng.platform_label)
                    };
                    ui.label(
                        egui::RichText::new(meta_line)
                            .small()
                            .monospace()
                            .color(p.on_surface_variant),
                    );

                    if let Some(pr) = &prog {
                        if is_installing {
                            ui.add_space(6.0);
                            let frac = (pr.percent.unwrap_or(50.0) / 100.0).clamp(0.02, 1.0);
                            let label = match pr.status {
                                InstallStatus::Extracting => "Extracting archive...".to_string(),
                                _ => {
                                    let mb = pr.downloaded_bytes as f64 / 1_048_576.0;
                                    match pr.total_bytes {
                                        Some(t) => format!(
                                            "{mb:.1} / {:.1} MB ({:.0}%)",
                                            t as f64 / 1_048_576.0,
                                            pr.percent.unwrap_or(0.0)
                                        ),
                                        None => format!("{mb:.1} MB"),
                                    }
                                }
                            };
                            ui.add(egui::ProgressBar::new(frac).text(label).fill(p.primary));
                        }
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
                            } else if !eng.installed && !is_sqlite {
                                if ui
                                    .add_enabled(
                                        !is_installing,
                                        theme::primary_button(s.download_install, &p)
                                            .min_size(egui::vec2(0.0, 30.0)),
                                    )
                                    .clicked()
                                {
                                    pending_cmd = Some(CoreCommand::InstallLocalEngine(eng.engine));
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

    // Live Download & Engine Log Console
    ui.add_space(6.0);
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
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(s.log_console)
                                .monospace()
                                .small()
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    theme::secondary_button(s.clear_logs, &p)
                                        .min_size(egui::vec2(0.0, 24.0)),
                                )
                                .clicked()
                            {
                                pending_cmd = Some(CoreCommand::ClearInstallLogs);
                            }
                        });
                    });
                });

            egui::Frame::new()
                .fill(egui::Color32::from_rgb(15, 20, 28))
                .corner_radius(egui::CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 8,
                    se: 8,
                })
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("install_log_console")
                        .max_height(190.0)
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if app.install_logs.is_empty() {
                                ui.label(
                                    egui::RichText::new(s.no_logs)
                                        .monospace()
                                        .small()
                                        .italics()
                                        .color(egui::Color32::from_rgb(154, 167, 189)),
                                );
                            } else {
                                for entry in &app.install_logs {
                                    let lvl_color = match entry.level.as_str() {
                                        "error" => egui::Color32::from_rgb(248, 113, 113),
                                        "ok" => egui::Color32::from_rgb(74, 222, 128),
                                        _ => egui::Color32::from_rgb(96, 165, 250),
                                    };
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        ui.label(
                                            egui::RichText::new(format!("[{}]", entry.timestamp))
                                                .monospace()
                                                .small()
                                                .color(egui::Color32::from_rgb(154, 167, 189)),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "[{}]",
                                                entry.level.to_ascii_uppercase()
                                            ))
                                            .monospace()
                                            .small()
                                            .strong()
                                            .color(lvl_color),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!("({})", entry.engine))
                                                .monospace()
                                                .small()
                                                .color(egui::Color32::from_rgb(251, 191, 36)),
                                        );
                                        ui.label(
                                            egui::RichText::new(&entry.message)
                                                .monospace()
                                                .small()
                                                .color(egui::Color32::from_rgb(232, 237, 245)),
                                        );
                                    });
                                }
                            }
                        });
                });
        });

    if let Some(cmd) = pending_cmd {
        app.send(cmd);
    }
}
