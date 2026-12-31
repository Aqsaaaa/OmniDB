use eframe::egui;

use crate::app::OmniDbApp;
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);

    ui.horizontal(|ui| {
        ui.heading(s.local_mgr_title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let dl_btn = egui::Button::new(
                egui::RichText::new(s.download_binary)
                    .strong()
                    .color(p.on_primary),
            )
            .fill(p.primary);
            if ui.add(dl_btn).clicked() {
                app.status_message = "Binary download queued".to_string();
            }
            if ui.button(s.scan_ports).clicked() {
                app.status_message = "Port scan done".to_string();
            }
        });
    });

    ui.add_space(10.0);
    ui.columns(2, |cols| {
        egui::Frame::new()
            .fill(p.surface_lowest)
            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
            .corner_radius(6)
            .inner_margin(12)
            .show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.strong("PostgreSQL 16.4");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status = if app.local_pg_running {
                            (s.active, p.success_container, p.on_success_container)
                        } else {
                            (s.sleeping, p.surface_container, p.on_surface_variant)
                        };
                        egui::Frame::new()
                            .fill(status.1)
                            .corner_radius(4)
                            .inner_margin(egui::Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.colored_label(status.2, status.0);
                            });
                    });
                });
                ui.colored_label(p.on_surface_variant, "127.0.0.1:5432 • PID 18420");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if app.local_pg_running {
                        if ui.button(s.restart).clicked() {
                            app.status_message = "PostgreSQL restarted".to_string();
                        }
                        let stop_btn = egui::Button::new(
                            egui::RichText::new(s.stop).color(egui::Color32::WHITE),
                        )
                        .fill(p.error);
                        if ui.add(stop_btn).clicked() {
                            app.local_pg_running = false;
                        }
                    } else {
                        let start_btn = egui::Button::new(
                            egui::RichText::new(s.start).color(p.on_primary),
                        )
                        .fill(p.primary);
                        if ui.add(start_btn).clicked() {
                            app.local_pg_running = true;
                        }
                    }
                });
            });

        egui::Frame::new()
            .fill(p.surface_lowest)
            .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
            .corner_radius(6)
            .inner_margin(12)
            .show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.strong("MongoDB 7.0.12");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (lbl, bg, fg) = if app.local_mongo_port == 27017 {
                            (s.port_conflict, p.warning_container, p.on_warning_container)
                        } else {
                            (s.active, p.success_container, p.on_success_container)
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
                ui.colored_label(
                    p.on_surface_variant,
                    format!("Port {} • PID 9104", app.local_mongo_port),
                );
                ui.add_space(8.0);
                if app.local_mongo_port == 27017 {
                    let btn = egui::Button::new(
                        egui::RichText::new(s.use_port_27018).color(p.on_primary),
                    )
                    .fill(p.primary);
                    if ui.add(btn).clicked() {
                        app.local_mongo_port = 27018;
                    }
                }
            });
    });

    ui.add_space(12.0);
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(10)
        .show(ui, |ui| {
            egui::Grid::new("binary_catalog_grid")
                .num_columns(4)
                .spacing([36.0, 8.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Engine");
                    ui.strong("Version");
                    ui.strong("Size");
                    ui.strong("Status");
                    ui.end_row();

                    ui.label("PostgreSQL");
                    ui.monospace("17.1");
                    ui.monospace("164 MB");
                    ui.colored_label(p.primary, "Ready");
                    ui.end_row();

                    ui.label("MariaDB LTS");
                    ui.monospace("11.4.3");
                    ui.monospace("142 MB");
                    ui.colored_label(p.success, "Installed");
                    ui.end_row();
                });
        });
}
