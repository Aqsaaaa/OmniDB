use eframe::egui;

use crate::app::{DockTab, MigratorTab, OmniDbApp};
use crate::{i18n, theme};

pub fn show(ui: &mut egui::Ui, app: &mut OmniDbApp) {
    let p = theme::palette(app.theme);
    let s = i18n::strings(app.locale);

    egui::ScrollArea::vertical()
        .id_salt("migrator_scroll")
        .show(ui, |ui| {
            theme::card_frame(&p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("mariadb_legacy (MariaDB 11.4)")
                            .monospace()
                            .strong(),
                    );
                    ui.colored_label(p.primary, "→");
                    ui.label(
                        egui::RichText::new("pg_prod_local (PostgreSQL 16.4)")
                            .monospace()
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::primary_button(s.translate_ast, &p)).clicked() {
                            app.migrator_pg_output =
                                "INTEGER GENERATED ALWAYS AS IDENTITY | BOOLEAN DEFAULT FALSE | \"users\".\"email\""
                                    .to_string();
                            app.status_message = "AST translated".to_string();
                            app.notice_message = Some("AST translated".to_string());
                        }
                    });
                });
            });

            ui.add_space(12.0);
            if app.migrator_tab == MigratorTab::Export {
                theme::card_frame(&p).show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("SQL AST Translation Rules")
                            .size(15.0)
                            .strong()
                            .color(p.on_surface),
                    );
                    ui.add_space(8.0);
                    egui::Grid::new("ast_rules_grid")
                        .num_columns(3)
                        .spacing([36.0, 10.0])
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
                ui.add_space(12.0);
            }

            theme::card_frame(&p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(s.diff_title)
                            .size(15.0)
                            .strong()
                            .color(p.on_surface),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::primary_button(s.generate_alter, &p)).clicked() {
                            app.diff_output = "+ ALTER TABLE \"public\".\"invoices\" ADD COLUMN \"tax_rate\" NUMERIC(5,2) NOT NULL DEFAULT 11.00;\n~ ALTER TABLE \"public\".\"users\" ALTER COLUMN \"phone\" TYPE VARCHAR(24);".to_string();
                        }
                        if ui
                            .add(theme::secondary_button(s.open_in_editor, &p))
                            .clicked()
                        {
                            app.query = app.diff_output.clone();
                            app.active_dock = DockTab::QueryEditor;
                        }
                    });
                });
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(p.surface_low)
                    .stroke(egui::Stroke::new(1.0_f32, p.outline_variant))
                    .corner_radius(6)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&app.diff_output)
                                    .monospace()
                                    .small()
                                    .color(p.on_surface),
                            )
                            .selectable(true),
                        );
                    });
            });
        });
}
