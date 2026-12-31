use eframe::egui;

use crate::app::OmniDbApp;
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);

    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.monospace("mariadb_legacy (MariaDB 11.4)");
                ui.colored_label(p.primary, "→");
                ui.monospace("pg_prod_local (PostgreSQL 16.4)");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(s.translate_ast)
                            .strong()
                            .color(p.on_primary),
                    )
                    .fill(p.primary);
                    if ui.add(btn).clicked() {
                        app.migrator_pg_output =
                            "INTEGER GENERATED ALWAYS AS IDENTITY | BOOLEAN DEFAULT FALSE | \"users\".\"email\""
                                .to_string();
                        app.status_message = "AST translated".to_string();
                    }
                });
            });
        });

    ui.add_space(10.0);
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(10)
        .show(ui, |ui| {
            egui::Grid::new("ast_rules_grid")
                .num_columns(3)
                .spacing([28.0, 8.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Rule");
                    ui.strong("MySQL / MariaDB");
                    ui.strong("PostgreSQL / pgAdmin");
                    ui.end_row();

                    ui.label("Primary Key Auto");
                    ui.monospace("INT AUTO_INCREMENT");
                    ui.colored_label(p.primary, "INTEGER GENERATED ALWAYS AS IDENTITY");
                    ui.end_row();

                    ui.label("Boolean");
                    ui.monospace("TINYINT(1) DEFAULT 0");
                    ui.colored_label(p.primary, "BOOLEAN DEFAULT FALSE");
                    ui.end_row();

                    ui.label("Identifier Quote");
                    ui.monospace("`users`.`email`");
                    ui.colored_label(p.primary, "\"users\".\"email\"");
                    ui.end_row();
                });
        });

    ui.add_space(10.0);
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(s.diff_title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(s.generate_alter).color(p.on_primary),
                    )
                    .fill(p.primary);
                    if ui.add(btn).clicked() {
                        app.diff_output = "+ ALTER TABLE \"public\".\"invoices\" ADD COLUMN \"tax_rate\" NUMERIC(5,2) NOT NULL DEFAULT 11.00;\n~ ALTER TABLE \"public\".\"users\" ALTER COLUMN \"phone\" TYPE VARCHAR(24);".to_string();
                    }
                });
            });
            ui.add_space(6.0);
            ui.monospace(&app.diff_output);
        });
}

