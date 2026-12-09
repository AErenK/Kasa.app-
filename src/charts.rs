use std::f32::consts::TAU;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Rounding, Shape, Stroke, Vec2};

use crate::model::{Category, Currency};
use crate::theme::Palette;

pub fn draw_kpi_card(
    ui: &mut egui::Ui,
    p: &Palette,
    title: &str,
    value: &str,
    accent: Color32,
    subtitle: &str,
) {
    egui::Frame::none()
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.set_min_width(165.0);
            ui.horizontal(|ui| {
                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(4.0, 46.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(bar_rect, Rounding::same(2.0), accent);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(title).small().color(p.text_muted));
                    ui.label(
                        egui::RichText::new(value)
                            .size(19.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    if !subtitle.is_empty() {
                        ui.label(egui::RichText::new(subtitle).small().color(accent));
                    }
                });
            });
        });
}

pub fn draw_donut_chart(
    ui: &mut egui::Ui,
    p: &Palette,
    cur: Currency,
    categories: &[(Category, f64, Option<f64>)],
) {
    let total: f64 = categories.iter().map(|(_, v, _)| *v).sum();
    if total <= 0.0 {
        ui.label(
            egui::RichText::new("Gider verisi olmadığı için grafik oluşturulamadı.")
                .color(p.text_muted),
        );
        return;
    }

    ui.horizontal(|ui| {
        let size = Vec2::splat(196.0);
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let center = rect.center();
        let outer_r = 84.0_f32;
        let inner_r = 48.0_f32;
        let bg = p.card_bg;

        let hovered_angle = resp.hover_pos().and_then(|pos| {
            let dx = pos.x - center.x;
            let dy = pos.y - center.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= inner_r && dist <= outer_r + 6.0 {
                let mut a = dy.atan2(dx) + TAU / 4.0;
                if a < 0.0 {
                    a += TAU;
                }
                Some(a)
            } else {
                None
            }
        });

        let mut start_angle = -TAU / 4.0;
        let mut accum_angle = 0.0_f32;
        let mut hover_tooltip: Option<String> = None;

        for (cat, spent, _) in categories {
            let frac = (*spent / total) as f32;
            let sweep = frac * TAU;
            let is_hovered = hovered_angle
                .map(|a| a >= accum_angle && a <= accum_angle + sweep)
                .unwrap_or(false);

            let [r, g, b] = cat.color_rgb();
            let color = Color32::from_rgb(r, g, b);
            let slice_r = if is_hovered { outer_r + 5.0 } else { outer_r };

            if is_hovered {
                hover_tooltip = Some(format!(
                    "{cat}\n{} (%{:.1})",
                    cur.format(*spent),
                    frac * 100.0
                ));
            }

            let steps = ((sweep.abs() * 28.0).ceil() as usize).max(3);
            let mut pts = Vec::with_capacity(steps + 2);
            pts.push(center);
            for i in 0..=steps {
                let a = start_angle + sweep * (i as f32 / steps as f32);
                pts.push(Pos2::new(
                    center.x + slice_r * a.cos(),
                    center.y + slice_r * a.sin(),
                ));
            }
            let stroke_color = if is_hovered { Color32::WHITE } else { bg };
            painter.add(Shape::convex_polygon(
                pts,
                color,
                Stroke::new(2.0_f32, stroke_color),
            ));

            start_angle += sweep;
            accum_angle += sweep;
        }

        painter.circle_filled(center, inner_r, bg);
        painter.text(
            Pos2::new(center.x, center.y - 8.0),
            Align2::CENTER_CENTER,
            "Toplam Gider",
            FontId::proportional(11.0),
            p.text_muted,
        );
        painter.text(
            Pos2::new(center.x, center.y + 9.0),
            Align2::CENTER_CENTER,
            cur.format_short(total),
            FontId::proportional(14.0),
            p.text_primary,
        );

        if let Some(tip) = hover_tooltip {
            resp.on_hover_text(tip);
        }

        ui.add_space(10.0);
        ui.vertical(|ui| {
            for (cat, spent, _) in categories {
                let pct = (*spent / total) * 100.0;
                let [r, g, b] = cat.color_rgb();
                let color = Color32::from_rgb(r, g, b);
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.5, color);
                    ui.label(
                        egui::RichText::new(format!(
                            "{cat}: {} (%{pct:.1})",
                            cur.format_short(*spent)
                        ))
                        .small()
                        .color(p.text_primary),
                    );
                });
            }
        });
    });
}

pub fn draw_monthly_bar_chart(
    ui: &mut egui::Ui,
    p: &Palette,
    cur: Currency,
    series: &[(String, f64, f64)],
) {
    if series.is_empty() {
        ui.label(
            egui::RichText::new("Aylık karşılaştırma için henüz yeterli veri yok.")
                .color(p.text_muted),
        );
        return;
    }

    let max_val = series
        .iter()
        .flat_map(|(_, inc, exp)| [*inc, *exp])
        .fold(0.0_f64, f64::max)
        .max(1.0);

    let desired = Vec2::new(ui.available_width().max(260.0), 196.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let left_pad = 44.0;
    let right_pad = 10.0;
    let bottom_pad = 24.0;
    let top_pad = 14.0;
    let plot_h = (rect.height() - bottom_pad - top_pad).max(40.0);
    let plot_w = (rect.width() - left_pad - right_pad).max(60.0);
    let base_y = rect.bottom() - bottom_pad;

    for frac in [0.0_f32, 0.5, 1.0] {
        let y = base_y - frac * plot_h;
        painter.line_segment(
            [
                Pos2::new(rect.left() + left_pad, y),
                Pos2::new(rect.right() - right_pad, y),
            ],
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(p.border.r(), p.border.g(), p.border.b(), 140),
            ),
        );
        let val = max_val * frac as f64;
        let lbl = if val >= 1000.0 {
            format!("{:.0}k", val / 1000.0)
        } else {
            format!("{val:.0}")
        };
        painter.text(
            Pos2::new(rect.left() + left_pad - 6.0, y),
            Align2::RIGHT_CENTER,
            lbl,
            FontId::proportional(10.0),
            p.text_muted,
        );
    }

    let group_w = plot_w / series.len() as f32;
    let bar_w = (group_w * 0.30).clamp(8.0, 26.0);
    let gap = 4.0;
    let mut hover_tip: Option<String> = None;

    for (idx, (month, inc, exp)) in series.iter().enumerate() {
        let group_left = rect.left() + left_pad + group_w * idx as f32;
        let cx = group_left + group_w * 0.5;

        if let Some(pos) = resp.hover_pos() {
            if pos.x >= group_left && pos.x <= group_left + group_w && rect.contains(pos) {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(group_left + 2.0, rect.top() + 4.0),
                        Pos2::new(group_left + group_w - 2.0, base_y),
                    ),
                    Rounding::same(4.0),
                    Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 26),
                );
                hover_tip = Some(format!(
                    "{month}\nGelir: {}\nGider: {}\nNet: {}",
                    cur.format(*inc),
                    cur.format(*exp),
                    cur.format(inc - exp)
                ));
            }
        }

        let inc_h = ((*inc / max_val) as f32) * plot_h;
        let exp_h = ((*exp / max_val) as f32) * plot_h;

        let inc_rect = Rect::from_min_max(
            Pos2::new(cx - bar_w - gap * 0.5, base_y - inc_h),
            Pos2::new(cx - gap * 0.5, base_y),
        );
        let exp_rect = Rect::from_min_max(
            Pos2::new(cx + gap * 0.5, base_y - exp_h),
            Pos2::new(cx + bar_w + gap * 0.5, base_y),
        );

        painter.rect_filled(inc_rect, Rounding::same(4.0), p.income);
        painter.rect_filled(exp_rect, Rounding::same(4.0), p.expense);

        painter.text(
            Pos2::new(cx, base_y + 12.0),
            Align2::CENTER_CENTER,
            month,
            FontId::proportional(10.5),
            p.text_muted,
        );
    }

    if let Some(tip) = hover_tip {
        resp.on_hover_text(tip);
    }

    ui.horizontal(|ui| {
        ui.colored_label(p.income, "■ Gelir");
        ui.add_space(10.0);
        ui.colored_label(p.expense, "■ Gider");
    });
}

pub fn draw_net_balance_line_chart(
    ui: &mut egui::Ui,
    p: &Palette,
    cur: Currency,
    series: &[(String, f64)],
) {
    if series.len() < 2 {
        ui.label(
            egui::RichText::new("Net birikim çizgisi için en az 2 farklı ayın verisi gerekir.")
                .color(p.text_muted),
        );
        return;
    }

    let min_val = series
        .iter()
        .map(|(_, v)| *v)
        .fold(f64::INFINITY, f64::min)
        .min(0.0);
    let max_val = series
        .iter()
        .map(|(_, v)| *v)
        .fold(f64::NEG_INFINITY, f64::max)
        .max(1.0);
    let span = (max_val - min_val).max(1.0);

    let desired = Vec2::new(ui.available_width().max(320.0), 145.0);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let pad_left = 48.0;
    let pad_right = 20.0;
    let pad_top = 14.0;
    let pad_bot = 24.0;
    let w = (rect.width() - pad_left - pad_right).max(40.0);
    let h = (rect.height() - pad_top - pad_bot).max(30.0);
    let base_y = rect.bottom() - pad_bot;

    for frac in [0.0_f32, 0.5, 1.0] {
        let y = base_y - frac * h;
        painter.line_segment(
            [
                Pos2::new(rect.left() + pad_left, y),
                Pos2::new(rect.right() - pad_right, y),
            ],
            Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(p.border.r(), p.border.g(), p.border.b(), 120),
            ),
        );
        let val = min_val + span * frac as f64;
        let lbl = if val.abs() >= 1000.0 {
            format!("{:.0}k", val / 1000.0)
        } else {
            format!("{val:.0}")
        };
        painter.text(
            Pos2::new(rect.left() + pad_left - 6.0, y),
            Align2::RIGHT_CENTER,
            lbl,
            FontId::proportional(10.0),
            p.text_muted,
        );
    }

    let mut pts = Vec::with_capacity(series.len());
    for (idx, (_, val)) in series.iter().enumerate() {
        let t_x = idx as f32 / (series.len() - 1) as f32;
        let t_y = ((*val - min_val) / span) as f32;
        pts.push(Pos2::new(
            rect.left() + pad_left + t_x * w,
            base_y - t_y * h,
        ));
    }

    let fill_color = Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 32);
    for pair in pts.windows(2) {
        let poly = vec![
            pair[0],
            pair[1],
            Pos2::new(pair[1].x, base_y),
            Pos2::new(pair[0].x, base_y),
        ];
        painter.add(Shape::convex_polygon(poly, fill_color, Stroke::NONE));
    }

    for pair in pts.windows(2) {
        painter.line_segment([pair[0], pair[1]], Stroke::new(2.5_f32, p.accent));
    }

    let mut hover_tip: Option<String> = None;
    for (idx, pos) in pts.iter().enumerate() {
        let is_hov = resp
            .hover_pos()
            .map(|pt| pt.distance(*pos) < 16.0)
            .unwrap_or(false);
        if is_hov {
            painter.circle_filled(
                *pos,
                8.0,
                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 70),
            );
            hover_tip = Some(format!(
                "{}\nKümülatif Net: {}",
                series[idx].0,
                cur.format(series[idx].1)
            ));
        }
        painter.circle_filled(*pos, if is_hov { 5.0 } else { 3.5 }, p.accent);
        painter.text(
            Pos2::new(pos.x, rect.bottom() - 10.0),
            Align2::CENTER_CENTER,
            &series[idx].0,
            FontId::proportional(10.5),
            p.text_muted,
        );
    }

    if let Some(tip) = hover_tip {
        resp.on_hover_text(tip);
    }
}
