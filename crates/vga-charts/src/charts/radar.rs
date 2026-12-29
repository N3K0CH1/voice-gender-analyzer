//! 5-Axis Voice Profile Radar Chart (unified base/overlay & report-card renderer).

use std::f32::consts::PI;

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke};
use vga_core::{
    build_pillar_text, lang_idx, ui_str, VgaResult, U_AX_PITCH, U_RADAR_SUB_F, U_RADAR_SUB_M,
    U_RADAR_SUB_NB, U_RADAR_TITLE,
};

use crate::palette::{Canvas, Rgb, ThemePalette};
use crate::text::{draw_text_c, draw_text_role_c, draw_tooltip_c, FontRole, TextAlign};
use super::{effective_profile_mode, fin_hover, new_scaled_pixmap_rgba, RenderedImage};

/// Cached Radar Chart base (grid + titles + static spokes; overlay draws animated polygon & hover).
#[derive(Clone)]
pub struct RadarBase {
    pub pixmap: Pixmap,
    pub log_w: f32,
    pub log_h: f32,
    pub scale: f32,
    pub cx: f32,
    pub cy: f32,
    pub rad: f32,
    pub vals: [f32; 5],
    pub disp_pct: [Option<i32>; 5],
    pub poly_col: Rgb,
    pub pal: ThemePalette,
}

struct RadarGeom {
    cx: f32,
    cy: f32,
    rad: f32,
    vals: [f32; 5],
    disp_pct: [Option<i32>; 5],
    poly_col: Rgb,
}

#[allow(clippy::too_many_arguments)]
fn draw_radar_static(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    identity: &str,
    lang: &str,
    pal: ThemePalette,
    draw_glows: bool,
) -> RadarGeom {
    let li = lang_idx(lang);
    let mode = effective_profile_mode(res, identity);

    if draw_glows && !pal.high_contrast {
        c.draw_radial_glow(x + w * 0.25, y + h * 0.25, w * 0.5, pal.female_glow, 18);
        c.draw_radial_glow(x + w * 0.78, y + h * 0.78, w * 0.5, pal.male_glow, 18);
    }

    let title = ui_str(li, U_RADAR_TITLE);
    let sub = match mode {
        0 => ui_str(li, U_RADAR_SUB_F),
        1 => ui_str(li, U_RADAR_SUB_M),
        _ => ui_str(li, U_RADAR_SUB_NB),
    };
    let compact_h = h < 160.0;
    draw_text_role_c(c, title, x + 8.0, y + 8.0, w - 16.0, 13.0, true, FontRole::Display, pal.text, 255, TextAlign::Center);
    if !compact_h {
        draw_text_c(c, sub, x + 8.0, y + 25.0, w - 16.0, 10.5, false, pal.muted, TextAlign::Center);
    }

    let cx = x + w * 0.5;
    let cy = if compact_h {
        y + 36.0 + (h - 50.0) * 0.52
    } else {
        y + 54.0 + (h - 68.0) * 0.53
    };
    let min_rad = if compact_h { 20.0 } else { 36.0 };
    let rad = ((w - 160.0) * 0.5).min((h - if compact_h { 76.0 } else { 104.0 }) * 0.47).clamp(min_rad, 100.0);

    let mut vals = [0.08f32; 5];
    let mut disp_pct = [None; 5];
    for k in 0..5 {
        if res.scores.has_prob[k] && res.scores.probs[k].is_finite() {
            let pf = res.scores.probs[k].clamp(0.0, 1.0);
            let v = match mode {
                0 => pf,
                1 => 1.0 - pf,
                _ => 1.0 - (pf - 0.5).abs() * 2.0,
            }
            .clamp(0.0, 1.0);
            vals[k] = (v as f32).max(0.08);
            disp_pct[k] = Some((v * 100.0).round() as i32);
        }
    }
    let poly_col = match mode {
        0 => pal.female,
        1 => pal.male,
        _ => pal.nb_accent,
    };

    let xf = c.xform();
    for ring in 1..=4 {
        let rr = rad * (ring as f32 / 4.0);
        let mut pb = PathBuilder::new();
        for k in 0..5 {
            let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
            let px = cx + rr * ang.cos();
            let py = cy + rr * ang.sin();
            if k == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            let outer_col = if pal.high_contrast {
                pal.card_border.opaque()
            } else {
                pal.muted.color(110)
            };
            paint.set_color(if ring == 4 { outer_col } else { pal.grid.opaque() });
            let lw = if ring == 2 { 1.3 } else { 1.0 };
            c.pm.stroke_path(&path, &paint, &Stroke { width: lw, ..Stroke::default() }, xf, None);
        }
    }
    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        c.draw_line(cx, cy, cx + rad * ang.cos(), cy + rad * ang.sin(), pal.grid.color(180), 1.0);
    }

    RadarGeom { cx, cy, rad, vals, disp_pct, poly_col }
}

#[allow(clippy::too_many_arguments)]
fn draw_radar_dynamic(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    geom: &RadarGeom,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    hover_xy: Option<(f32, f32)>,
    anim_t: f32,
) -> Option<usize> {
    let li = lang_idx(lang);
    let hover = fin_hover(hover_xy);
    let at = if anim_t.is_finite() { anim_t.clamp(0.05, 1.0) } else { 1.0 };

    let hovered = hover.and_then(|(mx, my)| {
        let dx = mx - geom.cx;
        let dy = my - geom.cy;
        if dx.hypot(dy) <= geom.rad + 36.0 {
            let mut a = dy.atan2(dx) + PI * 0.5;
            if a < 0.0 { a += 2.0 * PI; }
            Some((((a / (2.0 * PI)) * 5.0 + 0.5).floor() as usize) % 5)
        } else {
            None
        }
    });

    let mut pb = PathBuilder::new();
    let mut pts = [(0.0f32, 0.0f32); 5];
    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        let r_eff = geom.rad * (geom.vals[k] * at).max(0.04);
        let px = geom.cx + r_eff * ang.cos();
        let py = geom.cy + r_eff * ang.sin();
        pts[k] = (px, py);
        if k == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
    }
    pb.close();
    let xf = c.xform();
    if let Some(path) = pb.finish() {
        let mut fill = Paint { anti_alias: true, ..Paint::default() };
        fill.set_color(geom.poly_col.color(72));
        c.pm.fill_path(&path, &fill, FillRule::Winding, xf, None);

        let mut halo = Paint { anti_alias: true, ..Paint::default() };
        halo.set_color(geom.poly_col.color(56));
        c.pm.stroke_path(&path, &halo, &Stroke { width: 5.0, ..Stroke::default() }, xf, None);

        let mut line = Paint { anti_alias: true, ..Paint::default() };
        line.set_color(geom.poly_col.color(250));
        c.pm.stroke_path(&path, &line, &Stroke { width: 2.2, ..Stroke::default() }, xf, None);
    }

    for k in 0..5 {
        let (px, py) = pts[k];
        let is_hv = hovered == Some(k);
        if is_hv {
            c.fill_circle(px, py, 7.5, pal.mint.color(90));
        }
        c.fill_circle(px, py, 4.2, if is_hv { pal.mint.opaque() } else { geom.poly_col.opaque() });
        c.fill_circle(px, py, 2.2, pal.needle.opaque());

        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        let ax_name = ui_str(li, U_AX_PITCH + k);
        let pct_s = match geom.disp_pct[k] {
            Some(p) => format!("{p}%"),
            None => "--".to_string(),
        };
        let lbl_col = if is_hv { pal.mint } else { pal.text };
        let pct_col = if is_hv { pal.mint } else { pal.muted };

        match k {
            0 => {
                let txt = format!("{ax_name} {pct_s}");
                draw_text_c(c, &txt, x + 4.0, geom.cy - geom.rad - 25.0, w - 8.0, 11.0, true, lbl_col, TextAlign::Center);
            }
            1 | 2 => {
                let lx = geom.cx + (geom.rad + 11.0) * ang.cos();
                let ly = geom.cy + (geom.rad + 11.0) * ang.sin() - 12.0;
                let max_lw = (x + w - lx - 4.0).max(16.0);
                let ax_fs = if crate::text::measure_text_width(ax_name, 10.5, is_hv) > max_lw {
                    9.0
                } else {
                    10.5
                };
                draw_text_c(c, ax_name, lx, ly, max_lw, ax_fs, is_hv, lbl_col, TextAlign::Left);
                draw_text_role_c(c, &pct_s, lx, ly + 13.0, max_lw, 10.5, true, FontRole::Mono, pct_col, 255, TextAlign::Left);
            }
            _ => {
                let rx = geom.cx + (geom.rad + 11.0) * ang.cos();
                let ly = geom.cy + (geom.rad + 11.0) * ang.sin() - 12.0;
                let max_lw = (rx - x - 4.0).max(16.0);
                let ax_fs = if crate::text::measure_text_width(ax_name, 10.5, is_hv) > max_lw {
                    9.0
                } else {
                    10.5
                };
                draw_text_c(c, ax_name, x + 4.0, ly, max_lw, ax_fs, is_hv, lbl_col, TextAlign::Right);
                draw_text_role_c(c, &pct_s, x + 4.0, ly + 13.0, max_lw, 10.5, true, FontRole::Mono, pct_col, 255, TextAlign::Right);
            }
        }
    }

    if let (Some(k), Some((mx, my))) = (hovered, hover) {
        let pt = build_pillar_text(res, k, lang, "combined");
        let l1 = match geom.disp_pct[k] {
            Some(p) => format!("{}: {}% · {}", pt.short_name, p, pt.status),
            None => format!("{}: -- · {}", pt.short_name, pt.status),
        };
        draw_tooltip_c(c, pal, mx, my, x, y, x + w, y + h, &l1, &pt.measured_summary);
    }

    hovered
}

#[allow(clippy::too_many_arguments)]
pub fn render_radar_base(
    res: &VgaResult,
    identity: &str,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    scale: f32,
    draw_card_frame: bool,
) -> RadarBase {
    let pal = ThemePalette::for_mode(dark);
    let bg = if draw_card_frame { pal.card_bg.opaque() } else { Color::TRANSPARENT };
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 7.0, pal.card_bg, pal.card_border);
    }
    let geom = draw_radar_static(&mut c, 0.0, 0.0, wf, hf, res, identity, lang, pal, true);
    RadarBase {
        pixmap: pm,
        log_w: wf,
        log_h: hf,
        scale: s,
        cx: geom.cx,
        cy: geom.cy,
        rad: geom.rad,
        vals: geom.vals,
        disp_pct: geom.disp_pct,
        poly_col: geom.poly_col,
        pal,
    }
}

pub fn composite_radar_overlay(
    base: &RadarBase,
    res: &VgaResult,
    lang: &str,
    hover_xy: Option<(f32, f32)>,
    anim_t: f32,
) -> (RenderedImage, Option<usize>) {
    let mut pm = base.pixmap.clone();
    let mut c = Canvas::new(&mut pm, base.scale);
    let geom = RadarGeom {
        cx: base.cx,
        cy: base.cy,
        rad: base.rad,
        vals: base.vals,
        disp_pct: base.disp_pct,
        poly_col: base.poly_col,
    };
    let hovered = draw_radar_dynamic(&mut c, 0.0, 0.0, base.log_w, base.log_h, &geom, res, lang, base.pal, hover_xy, anim_t);
    (RenderedImage::from_pixmap(pm), hovered)
}

/// 5-Axis Voice Profile Radar Chart into an arbitrary sub-rect for Report Card export.
#[allow(clippy::too_many_arguments)]
pub fn draw_radar_into(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    identity: &str,
    lang: &str,
    pal: ThemePalette,
) {
    let geom = draw_radar_static(c, x, y, w, h, res, identity, lang, pal, false);
    let _ = draw_radar_dynamic(c, x, y, w, h, &geom, res, lang, pal, None, 1.0);
}

pub fn render_radar(
    res: &VgaResult,
    identity: &str,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> (RenderedImage, Option<usize>) {
    let base = render_radar_base(res, identity, lang, dark, w, h, 1.0, true);
    composite_radar_overlay(&base, res, lang, hover_xy, 1.0)
}
