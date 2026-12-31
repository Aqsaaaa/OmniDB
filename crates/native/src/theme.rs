use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};
use omnidb_core::DatabaseEngine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

pub struct Palette {
    pub surface: Color32,
    pub surface_lowest: Color32,
    pub surface_low: Color32,
    pub surface_container: Color32,
    pub surface_variant: Color32,
    pub outline_variant: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub success: Color32,
    pub success_container: Color32,
    pub on_success_container: Color32,
    pub warning: Color32,
    pub warning_container: Color32,
    pub on_warning_container: Color32,
    pub error: Color32,
    pub error_container: Color32,
    pub on_error_container: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
}

pub fn palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Light => Palette {
            surface: Color32::from_rgb(247, 249, 251),
            surface_lowest: Color32::WHITE,
            surface_low: Color32::from_rgb(242, 244, 246),
            surface_container: Color32::from_rgb(236, 238, 240),
            surface_variant: Color32::from_rgb(224, 225, 244),
            outline_variant: Color32::from_rgb(196, 197, 215),
            primary: Color32::from_rgb(0, 55, 176),
            on_primary: Color32::WHITE,
            success: Color32::from_rgb(21, 128, 61),
            success_container: Color32::from_rgb(220, 252, 231),
            on_success_container: Color32::from_rgb(20, 83, 45),
            warning: Color32::from_rgb(180, 83, 9),
            warning_container: Color32::from_rgb(254, 243, 199),
            on_warning_container: Color32::from_rgb(120, 53, 15),
            error: Color32::from_rgb(186, 26, 26),
            error_container: Color32::from_rgb(255, 218, 214),
            on_error_container: Color32::from_rgb(147, 0, 10),
            on_surface: Color32::from_rgb(25, 28, 30),
            on_surface_variant: Color32::from_rgb(67, 70, 85),
        },
        ThemeMode::Dark => Palette {
            surface: Color32::from_rgb(15, 20, 28),
            surface_lowest: Color32::from_rgb(21, 27, 38),
            surface_low: Color32::from_rgb(27, 34, 48),
            surface_container: Color32::from_rgb(34, 43, 60),
            surface_variant: Color32::from_rgb(37, 48, 82),
            outline_variant: Color32::from_rgb(49, 61, 84),
            primary: Color32::from_rgb(37, 99, 235),
            on_primary: Color32::WHITE,
            success: Color32::from_rgb(34, 197, 94),
            success_container: Color32::from_rgb(20, 54, 36),
            on_success_container: Color32::from_rgb(134, 239, 172),
            warning: Color32::from_rgb(245, 158, 11),
            warning_container: Color32::from_rgb(61, 44, 16),
            on_warning_container: Color32::from_rgb(252, 211, 77),
            error: Color32::from_rgb(248, 113, 113),
            error_container: Color32::from_rgb(69, 28, 28),
            on_error_container: Color32::from_rgb(252, 165, 165),
            on_surface: Color32::from_rgb(232, 237, 245),
            on_surface_variant: Color32::from_rgb(154, 167, 189),
        },
    }
}

pub fn engine_label(engine: DatabaseEngine) -> &'static str {
    match engine {
        DatabaseEngine::Sqlite => "SQLite",
        DatabaseEngine::MariaDb => "MariaDB",
        DatabaseEngine::MySql => "MySQL",
        DatabaseEngine::Postgres => "PostgreSQL",
        DatabaseEngine::MongoDb => "MongoDB",
    }
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let p = palette(mode);
    let mut visuals = if mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.surface;
    visuals.window_fill = p.surface_lowest;
    visuals.extreme_bg_color = p.surface_lowest;
    visuals.faint_bg_color = p.surface_low;
    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.on_primary);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.outline_variant);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(6);

    ctx.set_visuals(visuals);
}
