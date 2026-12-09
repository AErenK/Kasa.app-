use eframe::egui::{self, Color32, Rounding, Stroke, Vec2};

use crate::model::AppSettings;

pub struct Palette {
    pub canvas_bg: Color32,
    pub panel_bg: Color32,
    pub card_bg: Color32,
    pub border: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub income: Color32,
    pub expense: Color32,
    pub warning: Color32,
}

impl Palette {
    pub fn from_settings(settings: &AppSettings) -> Self {
        let [ar, ag, ab] = settings.accent.rgb(settings.dark_mode);
        let accent = Color32::from_rgb(ar, ag, ab);
        if settings.dark_mode {
            Self {
                canvas_bg: Color32::from_rgb(15, 23, 42),
                panel_bg: Color32::from_rgb(20, 30, 52),
                card_bg: Color32::from_rgb(30, 41, 59),
                border: Color32::from_rgb(51, 65, 85),
                text_primary: Color32::from_rgb(248, 250, 252),
                text_muted: Color32::from_rgb(148, 163, 184),
                accent,
                income: Color32::from_rgb(34, 197, 94),
                expense: Color32::from_rgb(239, 68, 68),
                warning: Color32::from_rgb(245, 158, 11),
            }
        } else {
            Self {
                canvas_bg: Color32::from_rgb(241, 245, 249),
                panel_bg: Color32::from_rgb(248, 250, 252),
                card_bg: Color32::from_rgb(255, 255, 255),
                border: Color32::from_rgb(226, 232, 240),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_muted: Color32::from_rgb(100, 116, 139),
                accent,
                income: Color32::from_rgb(22, 163, 74),
                expense: Color32::from_rgb(220, 38, 38),
                warning: Color32::from_rgb(217, 119, 6),
            }
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, settings: &AppSettings) -> Palette {
    let p = Palette::from_settings(settings);
    ctx.set_zoom_factor(settings.ui_scale.clamp(0.9, 1.35));

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(14.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(20.0, egui::FontFamily::Proportional),
    );
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(14.0);

    let mut visuals = if settings.dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.canvas_bg;
    visuals.window_fill = p.card_bg;
    visuals.extreme_bg_color = p.panel_bg;
    visuals.faint_bg_color = if settings.dark_mode {
        Color32::from_rgb(24, 34, 54)
    } else {
        Color32::from_rgb(244, 247, 251)
    };
    visuals.window_rounding = Rounding::same(10.0);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.selection.bg_fill = p.accent;

    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

    visuals.widgets.inactive.bg_fill = if settings.dark_mode {
        Color32::from_rgb(38, 50, 72)
    } else {
        Color32::from_rgb(236, 240, 246)
    };
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.rounding = Rounding::same(6.0);

    visuals.widgets.hovered.bg_fill = if settings.dark_mode {
        Color32::from_rgb(51, 65, 85)
    } else {
        Color32::from_rgb(226, 232, 240)
    };
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);

    visuals.widgets.active.bg_fill = p.accent;
    visuals.widgets.active.rounding = Rounding::same(6.0);

    style.visuals = visuals;
    ctx.set_style(style);
    p
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::same(14.0))
}

pub fn primary_button(label: &str, p: &Palette) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(label).color(Color32::WHITE).strong())
        .fill(p.accent)
        .rounding(Rounding::same(7.0))
}

pub fn draw_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34);
    egui::Frame::none()
        .fill(bg)
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 90),
        ))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).small().strong().color(color));
        });
}

pub fn draw_app_logo(ui: &mut egui::Ui, accent: Color32, symbol: &str) {
    let size = Vec2::splat(30.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, Rounding::same(8.0), accent);
    let glyph = if symbol == "TL" { "₺" } else { symbol };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(17.0),
        Color32::WHITE,
    );
}
