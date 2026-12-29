//! Vowel Clarity Map (F1 x F2 formant vowel space) renderer.

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke};
use vga_core::{
    desk_str, fmt_c_template, lang_idx, ui_str, FmtArg, VgaResult, DS_OPEN_F1_FMT,
    DS_VOWEL_F1_FMT, DS_VOWEL_F2_FMT, U_CHART_VOWEL, U_F2_AXIS, U_NOT_MEASURED, U_TYP_FEMALE,
    U_TYP_MALE,
};
use crate::palette::{Canvas, Rgb, ThemePalette};
use crate::text::{
    draw_pill_badge_c, draw_text_c, draw_text_role_c, draw_tooltip_c, measure_text_width,
    measure_text_width_role, FontRole, TextAlign,
};
use super::{fin_hover, new_scaled_pixmap_rgba, RenderedImage};

/// Cached Vowel Clarity Map static base.
#[derive(Clone)]
pub struct VowelSpaceBase {
    pub pixmap: Pixmap,
    pub scale: f32,
    pub px0: f32,
    pub py0: f32,
    pub pw: f32,
    pub ph: f32,
    pub pal: ThemePalette,
}

#[allow(clippy::too_many_arguments)]
fn draw_vowel_space_static(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
) -> (f32, f32, f32, f32) {
    let li = lang_idx(lang);
    let ml = 50.0f32;
    let mr = 20.0f32;
    let mt = 34.0f32;
    let mb = 38.0f32;
    let px0 = x + ml;
    let py0 = y + mt;
    let pw = (w - ml - mr).max(40.0);
    let ph = (h - mt - mb).max(40.0);

    let title = ui_str(li, U_CHART_VOWEL);
    let lf = ui_str(li, U_TYP_FEMALE);
    let lm = ui_str(li, U_TYP_MALE);
    let wf_l = measure_text_width(lf, 10.0, true);
    let wm_l = measure_text_width(lm, 10.0, true);
    let leg_top_w = wf_l + 22.0 + wm_l + 14.0;
    let title_w = measure_text_width_role(title, 12.5, true, FontRole::Display);
    let legend_in_header = title_w + leg_top_w + 36.0 <= w;

    if legend_in_header {
        let rx = x + w - 14.0;
        let mx_l = rx - wf_l - 22.0 - wm_l;
        let title_max = (mx_l - 18.0 - (x + 14.0)).max(80.0);
        draw_text_role_c(c, title, x + 14.0, y + 9.0, title_max, 12.5, true, FontRole::Display, pal.text, 255, TextAlign::Left);
        draw_text_c(c, lf, rx - wf_l, y + 10.0, wf_l + 4.0, 10.0, true, pal.female, TextAlign::Left);
        c.fill_circle(rx - wf_l - 7.0, y + 16.0, 3.5, pal.female.opaque());
        draw_text_c(c, lm, mx_l, y + 10.0, wm_l + 4.0, 10.0, true, pal.male, TextAlign::Left);
        c.fill_circle(mx_l - 7.0, y + 16.0, 3.5, pal.male.opaque());
    } else {
        let title_max = (w - 28.0).max(80.0);
        let title_fs = if title_w <= title_max {
            12.5
        } else if measure_text_width_role(title, 11.0, true, FontRole::Display) <= title_max {
            11.0
        } else {
            10.0
        };
        draw_text_role_c(c, title, x + 14.0, y + 9.0, title_max, title_fs, true, FontRole::Display, pal.text, 255, TextAlign::Left);
    }

    c.fill_round_rect(px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

    let x_of = |f2: f64| -> f32 { px0 + (((2600.0 - f2) / (2600.0 - 750.0)).clamp(0.0, 1.0) as f32) * pw };
    let y_of = |f1: f64| -> f32 { py0 + (((f1 - 200.0) / (950.0 - 200.0)).clamp(0.0, 1.0) as f32) * ph };

    for f1 in [300, 500, 700, 900] {
        let gy = y_of(f1 as f64);
        c.draw_line(px0 + 1.0, gy, px0 + pw - 1.0, gy, pal.grid.color(115), 1.0);
        draw_text_role_c(c, &format!("{f1}"), x + 4.0, gy - 6.0, ml - 10.0, 9.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Right);
    }
    for f2 in [2500, 2200, 1800, 1400, 1000] {
        let gx = x_of(f2 as f64);
        c.draw_line(gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(115), 1.0);
        draw_text_role_c(c, &format!("{f2}"), gx - 22.0, py0 + ph + 4.0, 44.0, 9.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Center);
    }
    draw_text_c(c, ui_str(li, U_F2_AXIS), px0, py0 + ph + 19.0, pw, 10.0, false, pal.muted, TextAlign::Center);

    let xf = c.xform();
    let draw_tri = |c: &mut Canvas<'_>, pts: [(f64, f64); 3], col: Rgb| {
        let mut pb = PathBuilder::new();
        for (i, &(f2, f1)) in pts.iter().enumerate() {
            let px = x_of(f2);
            let py = y_of(f1);
            if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut fill = Paint { anti_alias: true, ..Paint::default() };
            fill.set_color(col.color(36));
            c.pm.fill_path(&path, &fill, FillRule::Winding, xf, None);
            let mut stroke_p = Paint { anti_alias: true, ..Paint::default() };
            stroke_p.set_color(col.color(210));
            c.pm.stroke_path(&path, &stroke_p, &Stroke { width: 1.8, ..Stroke::default() }, xf, None);
        }
    };
    draw_tri(c, [(2250.0, 280.0), (1200.0, 680.0), (920.0, 310.0)], pal.male);
    draw_tri(c, [(2600.0, 320.0), (1400.0, 800.0), (1020.0, 350.0)], pal.female);

    for vp in &res.vowel_points {
        if !vp.f1.is_finite() || !vp.f2.is_finite() {
            continue;
        }
        let vx = x_of(vp.f2).clamp(px0 + 3.5, px0 + pw - 3.5);
        let vy = y_of(vp.f1).clamp(py0 + 3.5, py0 + ph - 3.5);
        c.fill_circle(vx, vy, 2.8, pal.mint.color(198));
    }

    let badge_a = if pal.high_contrast { 255 } else { 225 };
    for (lbl, f2, f1) in [("/i/", 2540.0, 250.0), ("/a/", 1340.0, 845.0), ("/u/", 860.0, 310.0)] {
        let cx = x_of(f2).clamp(px0 + 16.0, px0 + pw - 16.0);
        let cy = y_of(f1).clamp(py0 + 10.0, py0 + ph - 12.0);
        draw_pill_badge_c(
            c,
            cx - 14.0,
            cy - 8.0,
            lbl,
            9.5,
            pal.card_bg.color(badge_a),
            Some(pal.grid.opaque()),
            pal.text,
            5.0,
            16.0,
        );
    }

    if !legend_in_header {
        let leg_w = (wf_l.max(wm_l) + 24.0).min(pw - 16.0);
        let leg_h = 34.0f32;
        let lx = px0 + 8.0;
        let ly = py0 + ph - leg_h - 8.0;
        c.fill_round_rect(lx, ly, leg_w, leg_h, 6.0, pal.card_bg.color(badge_a));
        c.stroke_round_rect(lx, ly, leg_w, leg_h, 6.0, pal.grid.opaque(), 1.0);
        c.fill_circle(lx + 9.0, ly + 10.0, 3.2, pal.male.opaque());
        draw_text_c(c, lm, lx + 17.0, ly + 4.0, (leg_w - 22.0).max(20.0), 9.5, true, pal.male, TextAlign::Left);
        c.fill_circle(lx + 9.0, ly + 24.0, 3.2, pal.female.opaque());
        draw_text_c(c, lf, lx + 17.0, ly + 18.0, (leg_w - 22.0).max(20.0), 9.5, true, pal.female, TextAlign::Left);
    }

    if res.vowel_points.is_empty() {
        let lbl = ui_str(li, U_NOT_MEASURED);
        let max_pw = (pw - 12.0).max(40.0);
        let tw = (measure_text_width(lbl, 11.0, true) + 20.0).min(max_pw);
        crate::text::draw_pill_badge_clamped_c(
            c,
            px0 + (pw - tw) * 0.5,
            py0 + (ph - 24.0) * 0.5,
            lbl,
            11.0,
            pal.card_bg.opaque(),
            Some(pal.card_border.opaque()),
            pal.muted,
            10.0,
            24.0,
            Some(max_pw),
        );
        return (px0, py0, pw, ph);
    }

    if res.f1_open_median.is_finite() && res.f2_median.is_finite() && res.f1_open_median > 0.0 && res.f2_median > 0.0 {
        let cx = x_of(res.f2_median);
        let cy = y_of(res.f1_open_median);
        c.fill_circle(cx, cy, 9.5, pal.mint.color(85));
        c.fill_circle(cx, cy, 4.8, pal.needle.opaque());
        c.stroke_circle(cx, cy, 4.8, pal.mint.opaque(), 1.6);
        let lbl = fmt_c_template(desk_str(li, DS_OPEN_F1_FMT), &[FmtArg::Float(res.f1_open_median)]);
        let max_bw = (pw - 8.0).max(40.0);
        let bw = (measure_text_width(&lbl, 10.0, true) + 12.0).min(max_bw);
        let bx = (cx - bw * 0.5).clamp(px0 + 4.0, (px0 + pw - bw - 4.0).max(px0 + 4.0));
        let by = (cy - 26.0).max(py0 + 4.0);
        crate::text::draw_pill_badge_clamped_c(
            c,
            bx,
            by,
            &lbl,
            10.0,
            pal.card_bg.color(if pal.high_contrast { 255 } else { 235 }),
            Some(pal.mint.opaque()),
            pal.text,
            6.0,
            18.0,
            Some(max_bw),
        );
    }

    (px0, py0, pw, ph)
}

#[allow(clippy::too_many_arguments)]
pub fn render_vowel_space_base(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    scale: f32,
    draw_card_frame: bool,
) -> VowelSpaceBase {
    let pal = ThemePalette::for_mode(dark);
    let bg = if draw_card_frame { pal.card_bg.opaque() } else { Color::TRANSPARENT };
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    }
    let (px0, py0, pw, ph) = draw_vowel_space_static(&mut c, 0.0, 0.0, wf, hf, res, lang, pal);
    VowelSpaceBase {
        pixmap: pm,
        scale: s,
        px0,
        py0,
        pw,
        ph,
        pal,
    }
}

pub fn composite_vowel_space_overlay(
    base: &VowelSpaceBase,
    res: &VgaResult,
    lang: &str,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let mut pm = base.pixmap.clone();
    if !res.vowel_points.is_empty() {
        if let Some((mx, my)) = fin_hover(hover_xy) {
            if mx >= base.px0 && mx <= base.px0 + base.pw && my >= base.py0 && my <= base.py0 + base.ph {
                let mut c = Canvas::new(&mut pm, base.scale);
                let li = lang_idx(lang);
                let x_of = |f2: f64| -> f32 {
                    base.px0 + (((2600.0 - f2) / (2600.0 - 750.0)).clamp(0.0, 1.0) as f32) * base.pw
                };
                let y_of = |f1: f64| -> f32 {
                    base.py0 + (((f1 - 200.0) / (950.0 - 200.0)).clamp(0.0, 1.0) as f32) * base.ph
                };
                let mut best: Option<(f32, f32, f64, f64)> = None;
                let mut best_d2 = 44.0f32 * 44.0f32;
                for vp in &res.vowel_points {
                    if !vp.f1.is_finite() || !vp.f2.is_finite() {
                        continue;
                    }
                    let sx = x_of(vp.f2);
                    let sy = y_of(vp.f1);
                    let d2 = (sx - mx).powi(2) + (sy - my).powi(2);
                    if d2 <= best_d2 {
                        best_d2 = d2;
                        best = Some((sx, sy, vp.f1, vp.f2));
                    }
                }
                let (cx, cy, f1, f2, cross_col) = if let Some((sx, sy, f1, f2)) = best {
                    c.fill_circle(sx, sy, 6.5, base.pal.mint.color(110));
                    c.fill_circle(sx, sy, 3.2, base.pal.needle.opaque());
                    (sx, sy, f1, f2, base.pal.mint)
                } else {
                    let cf2 = 2600.0 - ((mx - base.px0) / base.pw) as f64 * (2600.0 - 750.0);
                    let cf1 = 200.0 + ((my - base.py0) / base.ph) as f64 * (950.0 - 200.0);
                    (mx, my, cf1, cf2, base.pal.primary_bg)
                };
                c.draw_dashed_line(cx, base.py0 + 1.0, cx, base.py0 + base.ph - 1.0, cross_col.color(160), 1.0, 3.0, 3.0);
                c.draw_dashed_line(base.px0 + 1.0, cy, base.px0 + base.pw - 1.0, cy, cross_col.color(160), 1.0, 3.0, 3.0);
                let l1 = fmt_c_template(desk_str(li, DS_VOWEL_F1_FMT), &[FmtArg::Float(f1)]);
                let l2 = fmt_c_template(desk_str(li, DS_VOWEL_F2_FMT), &[FmtArg::Float(f2)]);
                draw_tooltip_c(&mut c, base.pal, cx, cy, base.px0, base.py0, base.px0 + base.pw, base.py0 + base.ph, &l1, &l2);
            }
        }
    }
    RenderedImage::from_pixmap(pm)
}

/// Vowel Clarity Map into an arbitrary sub-rect for Report Card export.
#[allow(clippy::too_many_arguments)]
pub fn draw_vowel_space_into(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
) {
    let _ = draw_vowel_space_static(c, x, y, w, h, res, lang, pal);
}

pub fn render_vowel_space(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let base = render_vowel_space_base(res, lang, dark, w, h, 1.0, true);
    composite_vowel_space_overlay(&base, res, lang, hover_xy)
}
