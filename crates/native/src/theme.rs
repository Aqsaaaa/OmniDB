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
    pub panel_bg: Color32,
    pub card_bg: Color32,
    pub card_stroke: Color32,
    pub primary: Color32,
    pub primary_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub muted: Color32,
    pub accent_bg: Color32,
}

pub fn palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Light => Palette {
            panel_bg: Color32::from_rgb(250, 250, 250),
            card_bg: Color32::WHITE,
            card_stroke: Color32::from_rgb(228, 228, 231),
            primary: Color32::from_rgb(245, 158, 11),
            primary_text: Color32::from_rgb(24, 24, 27),
            success: Color32::from_rgb(16, 185, 129),
            warning: Color32::from_rgb(217, 119, 6),
            danger: Color32::from_rgb(225, 29, 72),
            muted: Color32::from_rgb(113, 113, 122),
            accent_bg: Color32::from_rgb(254, 243, 199),
        },
        ThemeMode::Dark => Palette {
            panel_bg: Color32::from_rgb(24, 24, 27),
            card_bg: Color32::from_rgb(39, 39, 42),
            card_stroke: Color32::from_rgb(63, 63, 70),
            primary: Color32::from_rgb(251, 191, 36),
            primary_text: Color32::from_rgb(24, 24, 27),
            success: Color32::from_rgb(52, 211, 153),
            warning: Color32::from_rgb(251, 191, 36),
            danger: Color32::from_rgb(251, 113, 133),
            muted: Color32::from_rgb(161, 161, 170),
            accent_bg: Color32::from_rgb(69, 53, 21),
        },
    }
}

pub fn engine_color(engine: DatabaseEngine, dark: bool) -> Color32 {
    match (engine, dark) {
        (DatabaseEngine::Sqlite, false) => Color32::from_rgb(2, 132, 199),
        (DatabaseEngine::Sqlite, true) => Color32::from_rgb(56, 189, 248),
        (DatabaseEngine::MariaDb, false) => Color32::from_rgb(180, 83, 9),
        (DatabaseEngine::MariaDb, true) => Color32::from_rgb(251, 191, 36),
        (DatabaseEngine::MySql, false) => Color32::from_rgb(194, 65, 12),
        (DatabaseEngine::MySql, true) => Color32::from_rgb(251, 146, 60),
        (DatabaseEngine::Postgres, false) => Color32::from_rgb(67, 56, 202),
        (DatabaseEngine::Postgres, true) => Color32::from_rgb(129, 140, 248),
        (DatabaseEngine::MongoDb, false) => Color32::from_rgb(5, 150, 105),
        (DatabaseEngine::MongoDb, true) => Color32::from_rgb(52, 211, 153),
    }
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let p = palette(mode);
    let mut visuals = if mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.panel_bg;
    visuals.window_fill = p.card_bg;
    visuals.extreme_bg_color = if mode.is_dark() {
        Color32::from_rgb(9, 9, 11)
    } else {
        Color32::WHITE
    };
    visuals.faint_bg_color = if mode.is_dark() {
        Color32::from_rgb(32, 32, 36)
    } else {
        Color32::from_rgb(244, 244, 245)
    };
    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.primary_text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_stroke);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(8);

    ctx.set_visuals(visuals);
}
