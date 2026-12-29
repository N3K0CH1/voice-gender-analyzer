//! Formant (F1-F4) & Vocal Tract Length (VTL) Ladder renderer.

use tiny_skia::{Color, Pixmap};
use vga_core::{
    desk_str, fmt_c_template, lang_idx, ui_str, FmtArg, VgaResult, DS_NORM_FM_FMT,
    U_CHART_RES, U_NOT_MEASURED, U_VTL_SUB, U_YOU_WORD,
};
use crate::palette::{Canvas, ThemePalette};
use crate::text::{
    draw_text_role_c, draw_tooltip_c, measure_text_width_role, FontRole, TextAlign,
};
use super::{fin_hover, new_scaled_pixmap_rgba, RenderedImage};

/// Cached VTL Ladder base.
#[derive(Clone)]
pub struct VtlLadderBase {
    pub pixmap: Pixmap,
    pub log_w: f32,
    pub log_h: f32,
    pub scale: f32,
    pub track_top: f32,
    pub track_area: f32,
    pub row_h: f32,
    pub pal: ThemePalette,
}

#[inline]
fn vtl_ladder_layout(y: f32, h: f32) -> (f32, f32, f32, f32) {
    // Keep VTL bottom zone >= 82px when height permits; degrade proportionally on tiny heights
    let avail = (h - 46.0).max(32.0);
    let vtl_h = (h * 0.28).clamp(82.0, 92.0).min(avail * 0.45);
    let track_top = y + 40.0;
    let track_area = (avail - vtl_h).max(20.0);
    let row_h = track_area / 4.0;
    (vtl_h, track_top, track_area, row_h)
}

const FORMANT_NORMS: [(&str, f64, f64, f64); 4] = [
    ("F1", 500.0, 620.0, 1000.0),
    ("F2", 1420.0, 1720.0, 2600.0),
    ("F3", 2480.0, 2900.0, 3500.0),
    ("F4", 3480.0, 4050.0, 4700.0),
];

#[allow(clippy::too_many_arguments)]
fn draw_vtl_ladder_core(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
) -> (f32, f32, f32) {
    let li = lang_idx(lang);
    let title = ui_str(li, U_CHART_RES);
    let title_max = (w - 28.0).max(40.0);
    let title_fs = if measure_text_width_role(title, 12.5, true, FontRole::Display) <= title_max {
        12.5
    } else if measure_text_width_role(title, 11.0, true, FontRole::Display) <= title_max {
        11.0
    } else {
        10.0
    };
    draw_text_role_c(c, title, x + 14.0, y + 9.0, title_max, title_fs, true, FontRole::Display, pal.text, 255, TextAlign::Left);

    let ml = 48.0f32;
    let mr = 24.0f32;
    let tx0 = x + ml;
    let tw = (w - ml - mr).max(60.0);
    let (vtl_h, track_top, track_area, row_h) = vtl_ladder_layout(y, h);

    let vals = [res.f1_median, res.f2_median, res.f3_median, res.f4_median];

    let compact_rows = row_h < 44.0;
    let tight_rows = row_h < 34.0;
    let norm_fs = if compact_rows { 8.5 } else { 9.5 };
    let you_fs = if compact_rows { 9.0 } else { 10.0 };
    let norm_dy = if compact_rows { 14.0 } else { 20.0 };
    let you_dy = if compact_rows { 6.5 } else { 9.0 };

    for (i, &(lbl, m_norm, f_norm, max_hz)) in FORMANT_NORMS.iter().enumerate() {
        let val = vals[i];
        let ry = track_top + i as f32 * row_h;
        let cy = ry + row_h * 0.48;
        draw_text_role_c(c, lbl, x + 14.0, cy - 7.0, 30.0, 11.5, true, FontRole::Mono, pal.text, 255, TextAlign::Left);

        c.fill_round_rect(tx0, cy - 2.0, tw, 4.0, 2.0, pal.grid.opaque());
        let xm = tx0 + ((m_norm / max_hz) as f32).clamp(0.0, 1.0) * tw;
        let xf = tx0 + ((f_norm / max_hz) as f32).clamp(0.0, 1.0) * tw;

        c.fill_round_rect(xm.min(xf), cy - 2.5, (xf - xm).abs().max(2.0), 5.0, 2.5, pal.primary_bg.color(70));
        c.fill_circle(xm, cy, 4.5, pal.male.opaque());
        c.fill_circle(xf, cy, 4.5, pal.female.opaque());

        if !tight_rows {
            draw_text_role_c(c, &format!("M:{m_norm:.0}"), xm - 66.0, cy - norm_dy, 64.0, norm_fs, true, FontRole::Mono, pal.male, 255, TextAlign::Right);
            draw_text_role_c(c, &format!("F:{f_norm:.0}"), xf + 4.0, cy - norm_dy, 64.0, norm_fs, true, FontRole::Mono, pal.female, 255, TextAlign::Left);
        }

        if val.is_finite() && val > 0.0 {
            let xu = tx0 + ((val / max_hz) as f32).clamp(0.0, 1.0) * tw;
            c.fill_circle(xu, cy, 9.0, pal.mint.color(85));
            c.fill_circle(xu, cy, 5.0, pal.needle.opaque());
            c.stroke_circle(xu, cy, 5.0, pal.mint.opaque(), 1.6);
            let you_s = format!("{}: {val:.0} Hz", ui_str(li, U_YOU_WORD));
            let yw = measure_text_width_role(&you_s, you_fs, true, FontRole::Mono);
            let ux = (xu - yw * 0.5).clamp(tx0, (tx0 + tw - yw).max(tx0));
            draw_text_role_c(c, &you_s, ux, cy + you_dy, yw + 4.0, you_fs, true, FontRole::Mono, pal.mint, 255, TextAlign::Left);
        }
    }

    let vy = y + h - vtl_h + 6.0;
    let bar_y = vy + 21.0;
    let bar_h = 14.0f32;
    let vx0 = tx0;
    let vw = tw;
    let has_vtl = res.vtl_cm.is_finite() && res.vtl_cm > 0.0;
    let below_y = bar_y + bar_h + 20.0;
    let dock_pill_above = has_vtl && below_y + 18.0 > y + h - 2.0;
    let vtl_lbl = if has_vtl {
        format!("{:.2} cm", res.vtl_cm)
    } else {
        String::new()
    };
    let max_bw = (vw - 4.0).max(36.0);
    let pill_bw = if has_vtl {
        (measure_text_width_role(&vtl_lbl, 10.0, true, FontRole::Mono) + 12.0).min(max_bw)
    } else {
        0.0
    };
    let vtl_sub = ui_str(li, U_VTL_SUB);
    if dock_pill_above {
        let sub_max_w = (w - 28.0 - pill_bw - 10.0).max(40.0);
        let sub_fs = if measure_text_width_role(vtl_sub, 10.5, true, FontRole::Display) <= sub_max_w {
            10.5
        } else {
            9.5
        };
        draw_text_role_c(c, vtl_sub, x + 14.0, vy, sub_max_w, sub_fs, true, FontRole::Display, pal.text, 255, TextAlign::Left);
    } else {
        let sub_max_w = (w - 28.0).max(40.0);
        let sub_fs = if measure_text_width_role(vtl_sub, 11.0, true, FontRole::Display) <= sub_max_w {
            11.0
        } else {
            9.5
        };
        draw_text_role_c(c, vtl_sub, x + 14.0, vy, sub_max_w, sub_fs, true, FontRole::Display, pal.text, 255, TextAlign::Center);
    }
    c.fill_round_rect(vx0, bar_y, vw, bar_h, 7.0, pal.chart_bg.opaque());
    let x_vtl = |cm: f64| -> f32 { vx0 + (((cm - 13.0) / 6.0).clamp(0.0, 1.0) as f32) * vw };

    let fx0 = x_vtl(13.5);
    let fx1 = x_vtl(15.4);
    let nx1 = x_vtl(16.3);
    let mx1 = x_vtl(18.5);
    c.fill_rect(fx0, bar_y + 1.0, (fx1 - fx0).max(1.0), bar_h - 2.0, pal.female.color(92));
    c.fill_rect(fx1, bar_y + 1.0, (nx1 - fx1).max(1.0), bar_h - 2.0, pal.overlap.color(92));
    c.fill_rect(nx1, bar_y + 1.0, (mx1 - nx1).max(1.0), bar_h - 2.0, pal.male.color(92));
    c.stroke_round_rect(vx0, bar_y, vw, bar_h, 7.0, pal.grid.opaque(), 1.0);

    let narrow_ticks = vw < 240.0;
    let ultra_narrow_ticks = vw < 200.0;
    for (ti, cm_i) in [135, 145, 155, 165, 175, 185].iter().enumerate() {
        let cm = *cm_i as f64 / 10.0;
        let gx = x_vtl(cm);
        let t_lbl = if ultra_narrow_ticks || (narrow_ticks && ti != 0 && ti != 5) {
            format!("{cm:.1}")
        } else {
            format!("{cm:.1} cm")
        };
        draw_text_role_c(c, &t_lbl, gx - 26.0, bar_y + bar_h + 4.0, 52.0, 9.0, false, FontRole::Mono, pal.muted, 255, TextAlign::Center);
    }

    if has_vtl {
        let xu = x_vtl(res.vtl_cm);
        c.fill_round_rect(xu - 3.0, bar_y - 3.0, 6.0, bar_h + 6.0, 3.0, pal.needle.opaque());
        c.stroke_round_rect(xu - 3.0, bar_y - 3.0, 6.0, bar_h + 6.0, 3.0, pal.mint.opaque(), 1.2);
        let (bx, pill_y) = if !dock_pill_above {
            ((xu - pill_bw * 0.5).clamp(vx0, (vx0 + vw - pill_bw).max(vx0)), below_y)
        } else {
            // Compact height: dock readout cleanly on the right above the bar with left-aligned title
            ((vx0 + vw - pill_bw).max(vx0), (bar_y - 22.0).max(y + 4.0))
        };
        c.fill_round_rect(bx, pill_y, pill_bw, 18.0, 9.0, pal.card_bg.opaque());
        c.stroke_round_rect(bx, pill_y, pill_bw, 18.0, 9.0, pal.mint.opaque(), 1.0);
        draw_text_role_c(c, &vtl_lbl, bx + 4.0, pill_y + 3.0, (pill_bw - 8.0).max(8.0), 10.0, true, FontRole::Mono, pal.mint, 255, TextAlign::Center);
    }

    (track_top, track_area, row_h)
}

#[allow(clippy::too_many_arguments)]
pub fn render_vtl_ladder_base(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    scale: f32,
    draw_card_frame: bool,
) -> VtlLadderBase {
    let pal = ThemePalette::for_mode(dark);
    let bg = if draw_card_frame { pal.card_bg.opaque() } else { Color::TRANSPARENT };
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    }
    let (track_top, track_area, row_h) =
        draw_vtl_ladder_core(&mut c, 0.0, 0.0, wf, hf, res, lang, pal);
    VtlLadderBase {
        pixmap: pm,
        log_w: wf,
        log_h: hf,
        scale: s,
        track_top,
        track_area,
        row_h,
        pal,
    }
}

pub fn composite_vtl_ladder_overlay(
    base: &VtlLadderBase,
    res: &VgaResult,
    lang: &str,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let mut pm = base.pixmap.clone();
    if let Some((mx, my)) = fin_hover(hover_xy) {
        if mx >= 8.0
            && mx <= base.log_w - 8.0
            && my >= base.track_top
            && my < base.track_top + base.track_area
        {
            let ri = ((my - base.track_top) / base.row_h) as usize;
            if ri < 4 {
                let mut c = Canvas::new(&mut pm, base.scale);
                let ry = base.track_top + ri as f32 * base.row_h;
                c.stroke_round_rect(
                    8.0,
                    ry + 2.0,
                    (base.log_w - 16.0).max(20.0),
                    (base.row_h - 4.0).max(8.0),
                    5.0,
                    base.pal.mint.color(150),
                    1.2,
                );
                let vals = [res.f1_median, res.f2_median, res.f3_median, res.f4_median];
                let (lbl, m_norm, f_norm, _) = FORMANT_NORMS[ri];
                let val = vals[ri];
                let li = lang_idx(lang);
                let l1 = if val.is_finite() && val > 0.0 {
                    format!("{lbl}: {val:.0} Hz")
                } else {
                    format!("{lbl}: {}", ui_str(li, U_NOT_MEASURED))
                };
                let l2 = fmt_c_template(
                    desk_str(li, DS_NORM_FM_FMT),
                    &[FmtArg::Float(f_norm), FmtArg::Float(m_norm)],
                );
                draw_tooltip_c(&mut c, base.pal, mx, my, 0.0, 0.0, base.log_w, base.log_h, &l1, &l2);
            }
        }
    }
    RenderedImage::from_pixmap(pm)
}

/// Resonance Frequencies (F1-F4) & Estimated VTL Ladder into an arbitrary sub-rect for Report Card export.
#[allow(clippy::too_many_arguments)]
pub fn draw_vtl_ladder_into(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
) {
    let _ = draw_vtl_ladder_core(c, x, y, w, h, res, lang, pal);
}

pub fn render_vtl_ladder(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let base = render_vtl_ladder_base(res, lang, dark, w, h, 1.0, true);
    composite_vtl_ladder_overlay(&base, res, lang, hover_xy)
}
