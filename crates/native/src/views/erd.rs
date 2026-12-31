use eframe::egui;

use crate::app::{DockTab, OmniDbApp};
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);

    ui.horizontal(|ui| {
        ui.heading(s.erd_title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(s.export_svg).clicked() {
                app.status_message = "SVG ready".to_string();
            }
            let layout_btn = egui::Button::new(
                egui::RichText::new(s.auto_layout)
                    .strong()
                    .color(p.on_primary),
            )
            .fill(p.primary);
            if ui.add(layout_btn).clicked() {
                app.erd_compact = !app.erd_compact;
            }
        });
    });

    ui.add_space(10.0);
    egui::Frame::new()
        .fill(p.surface_low)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.columns(3, |cols| {
                let entities: [(&str, [(&str, &str); 2], bool); 3] = [
                    ("users", [("id", "uuid PK"), ("full_name", "varchar")], true),
                    ("invoices", [("id", "uuid PK"), ("user_id", "uuid FK")], false),
                    ("payments", [("id", "uuid PK"), ("invoice_id", "uuid FK")], false),
                ];
                for (idx, (title, fields, primary)) in entities.iter().enumerate() {
                    egui::Frame::new()
                        .fill(p.surface_lowest)
                        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                        .corner_radius(6)
                        .show(&mut cols[idx], |ui| {
                            let hdr_bg = if *primary {
                                p.primary
                            } else {
                                p.surface_container
                            };
                            let hdr_fg = if *primary {
                                p.on_primary
                            } else {
                                p.on_surface
                            };
                            egui::Frame::new()
                                .fill(hdr_bg)
                                .inner_margin(egui::Margin::symmetric(8, 5))
                                .show(ui, |ui| {
                                    ui.colored_label(
                                        hdr_fg,
                                        egui::RichText::new(*title).monospace().strong(),
                                    );
                                });
                            for (name, ty) in fields {
                                ui.horizontal(|ui| {
                                    ui.add_space(6.0);
                                    ui.monospace(*name);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.add_space(6.0);
                                            let color = if ty.ends_with("PK") {
                                                p.primary
                                            } else if ty.ends_with("FK") {
                                                p.warning
                                            } else {
                                                p.on_surface_variant
                                            };
                                            ui.colored_label(color, egui::RichText::new(*ty).small());
                                        },
                                    );
                                });
                            }
                            ui.add_space(4.0);
                        });
                }
            });
        });

    ui.add_space(10.0);
    let preview_sql =
        "SELECT users.full_name, invoices.total_idr FROM users INNER JOIN invoices ON users.id = invoices.user_id;";
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(s.sql_preview);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let open_btn = egui::Button::new(
                        egui::RichText::new(s.open_in_editor).color(p.on_primary),
                    )
                    .fill(p.primary);
                    if ui.add(open_btn).clicked() {
                        app.query = preview_sql.to_string();
                        app.active_dock = DockTab::QueryEditor;
                    }
                });
            });
            ui.add_space(4.0);
            ui.monospace(preview_sql);
        });
}

