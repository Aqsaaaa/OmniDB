use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle, Visuals};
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
    pub primary_soft: Color32,
    pub primary_border: Color32,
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
            primary_soft: Color32::from_rgb(228, 235, 252),
            primary_border: Color32::from_rgb(143, 168, 226),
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
            primary_soft: Color32::from_rgb(30, 48, 92),
            primary_border: Color32::from_rgb(66, 117, 224),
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
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.interact_size.y = 28.0;
    style.spacing.indent = 14.0;

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(18.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.5, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );

    let mut visuals = if mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.surface;
    visuals.window_fill = p.surface_lowest;
    visuals.extreme_bg_color = p.surface_lowest;
    visuals.faint_bg_color = p.surface_low;
    visuals.override_text_color = Some(p.on_surface);
    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.on_primary);

    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.outline_variant);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.on_surface);

    visuals.widgets.inactive.weak_bg_fill = p.surface_lowest;
    visuals.widgets.inactive.bg_fill = p.surface_lowest;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.outline_variant);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.on_surface);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.weak_bg_fill = p.surface_low;
    visuals.widgets.hovered.bg_fill = p.surface_low;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.on_surface);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.weak_bg_fill = p.surface_container;
    visuals.widgets.active.bg_fill = p.surface_container;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.on_surface);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.widgets.open.corner_radius = CornerRadius::same(6);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(6);
    visuals.window_stroke = Stroke::new(1.0_f32, p.outline_variant);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface_lowest)
        .stroke(Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(8)
        .inner_margin(Margin::same(14))
}

pub fn primary_button<'a>(label: impl Into<String>, p: &Palette) -> egui::Button<'a> {
    egui::Button::new(
        egui::RichText::new(label.into())
            .strong()
            .color(p.on_primary),
    )
    .fill(p.primary)
    .stroke(Stroke::NONE)
    .corner_radius(6)
    .min_size(egui::vec2(0.0, 32.0))
}

pub fn secondary_button<'a>(label: impl Into<String>, p: &Palette) -> egui::Button<'a> {
    egui::Button::new(egui::RichText::new(label.into()).color(p.on_surface))
        .fill(p.surface_lowest)
        .stroke(Stroke::new(1.0_f32, p.outline_variant))
        .corner_radius(6)
        .min_size(egui::vec2(0.0, 32.0))
}

pub fn pill_badge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .font(FontId::new(11.0, FontFamily::Monospace))
                    .strong()
                    .color(fg),
            );
        });
}

#[derive(Debug, Clone, Copy)]
pub enum NavIcon {
    Terminal,
    Server,
    Erd,
    Migrator,
    Key,
}

pub fn rail_icon_button(
    ui: &mut egui::Ui,
    icon: NavIcon,
    active: bool,
    tooltip: &str,
    p: &Palette,
) -> egui::Response {
    let size = egui::vec2(40.0, 40.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let bg = if active {
        p.primary
    } else if response.hovered() {
        p.surface_low
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        p.on_primary
    } else if response.hovered() {
        p.on_surface
    } else {
        p.on_surface_variant
    };

    let painter = ui.painter();
    if bg != Color32::TRANSPARENT {
        painter.rect_filled(rect, 8.0, bg);
    }

    let c = rect.center();
    let stroke = Stroke::new(1.7_f32, fg);
    match icon {
        NavIcon::Terminal => {
            painter.line_segment([c + egui::vec2(-6.5, -5.0), c + egui::vec2(-1.5, 0.0)], stroke);
            painter.line_segment([c + egui::vec2(-1.5, 0.0), c + egui::vec2(-6.5, 5.0)], stroke);
            painter.line_segment([c + egui::vec2(1.0, 5.0), c + egui::vec2(7.0, 5.0)], stroke);
        }
        NavIcon::Server => {
            let top = egui::Rect::from_center_size(c + egui::vec2(0.0, -4.5), egui::vec2(16.0, 6.5));
            let bot = egui::Rect::from_center_size(c + egui::vec2(0.0, 4.5), egui::vec2(16.0, 6.5));
            painter.rect_stroke(top, 2.0, stroke, egui::StrokeKind::Inside);
            painter.rect_stroke(bot, 2.0, stroke, egui::StrokeKind::Inside);
            painter.circle_filled(top.left_center() + egui::vec2(4.0, 0.0), 1.2_f32, fg);
            painter.circle_filled(bot.left_center() + egui::vec2(4.0, 0.0), 1.2_f32, fg);
        }
        NavIcon::Erd => {
            let top_node = c + egui::vec2(0.0, -6.5);
            let bl_node = c + egui::vec2(-6.0, 6.0);
            let br_node = c + egui::vec2(6.0, 6.0);
            painter.line_segment([top_node + egui::vec2(0.0, 2.5), c + egui::vec2(0.0, 0.5)], stroke);
            painter.line_segment([c + egui::vec2(-6.0, 0.5), c + egui::vec2(6.0, 0.5)], stroke);
            painter.line_segment([c + egui::vec2(-6.0, 0.5), bl_node + egui::vec2(0.0, -2.5)], stroke);
            painter.line_segment([c + egui::vec2(6.0, 0.5), br_node + egui::vec2(0.0, -2.5)], stroke);
            painter.circle_stroke(top_node, 2.6_f32, stroke);
            painter.circle_stroke(bl_node, 2.6_f32, stroke);
            painter.circle_stroke(br_node, 2.6_f32, stroke);
        }
        NavIcon::Migrator => {
            // Two horizontal opposing arrows
            painter.line_segment([c + egui::vec2(-7.0, -4.0), c + egui::vec2(6.5, -4.0)], stroke);
            painter.line_segment([c + egui::vec2(3.0, -7.2), c + egui::vec2(6.5, -4.0)], stroke);
            painter.line_segment([c + egui::vec2(3.0, -0.8), c + egui::vec2(6.5, -4.0)], stroke);

            painter.line_segment([c + egui::vec2(7.0, 4.0), c + egui::vec2(-6.5, 4.0)], stroke);
            painter.line_segment([c + egui::vec2(-3.0, 0.8), c + egui::vec2(-6.5, 4.0)], stroke);
            painter.line_segment([c + egui::vec2(-3.0, 7.2), c + egui::vec2(-6.5, 4.0)], stroke);
        }
        NavIcon::Key => {
            let head = c + egui::vec2(-4.0, 1.5);
            painter.circle_stroke(head, 4.0_f32, stroke);
            painter.line_segment([head + egui::vec2(3.0, -2.0), c + egui::vec2(7.5, -6.5)], stroke);
            painter.line_segment([c + egui::vec2(4.5, -3.5), c + egui::vec2(6.8, -1.2)], stroke);
        }
    }

    response.on_hover_text(tooltip)
}
