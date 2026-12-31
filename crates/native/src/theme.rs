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
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub muted: Color32,
    pub accent_bg: Color32,
}

pub fn palette(mode: ThemeMode) -> Palette {
    match mode {
        ThemeMode::Light => Palette {
            panel_bg: Color32::from_rgb(248, 250, 252),
            card_bg: Color32::WHITE,
            card_stroke: Color32::from_rgb(226, 232, 240),
            primary: Color32::from_rgb(79, 70, 229),
            success: Color32::from_rgb(16, 185, 129),
            warning: Color32::from_rgb(245, 158, 11),
            danger: Color32::from_rgb(225, 29, 72),
            muted: Color32::from_rgb(100, 116, 139),
            accent_bg: Color32::from_rgb(238, 242, 255),
        },
        ThemeMode::Dark => Palette {
            panel_bg: Color32::from_rgb(15, 23, 42),
            card_bg: Color32::from_rgb(23, 33, 54),
            card_stroke: Color32::from_rgb(51, 65, 85),
            primary: Color32::from_rgb(99, 102, 241),
            success: Color32::from_rgb(52, 211, 153),
            warning: Color32::from_rgb(251, 191, 36),
            danger: Color32::from_rgb(251, 113, 133),
            muted: Color32::from_rgb(148, 163, 184),
            accent_bg: Color32::from_rgb(30, 41, 72),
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
        Color32::from_rgb(9, 14, 26)
    } else {
        Color32::WHITE
    };
    visuals.faint_bg_color = if mode.is_dark() {
        Color32::from_rgb(24, 34, 54)
    } else {
        Color32::from_rgb(241, 245, 249)
    };
    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_stroke);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.widgets.open.corner_radius = CornerRadius::same(8);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(10);

    ctx.set_visuals(visuals);
}
