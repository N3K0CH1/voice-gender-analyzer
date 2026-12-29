//! Pitch Distribution Histogram chart (cached static base + hover tooltip overlay).

use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Stroke};
use vga_core::{
    desk_str, fmt_c_template, hz_to_note, lang_idx, ui_str, FmtArg, VgaResult, DS_HIST_FRAMES_FMT,
    U_CHART_HIST, U_TYP_FEMALE, U_TYP_MALE,
};
use crate::palette::{Canvas, Rgb, ThemePalette};
use crate::text::{
    draw_text_c, draw_text_role_c, draw_tooltip_c, measure_text_width_role, FontRole, TextAlign,
};
use super::{fin_hover, new_scaled_pixmap_rgba, RenderedImage};

#[derive(Clone)]
pub struct PitchHistogramBase {
    pub pixmap: Pixmap,
    pub scale: f32,
    pub px0: f32,
    pub py0: f32,
    pub pw: f32,
    pub ph: f32,
    pub bins: [usize; 32],
    pub max_bin: usize,
    pub total_v: usize,
    pub pal: ThemePalette,
}

#[allow(clippy::too_many_arguments)]
fn draw_pitch_histogram_static(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
) -> (f32, f32, f32, f32, [usize; 32], usize, usize) {
    let li = lang_idx(lang);
    let ml = 54.0f32;
    let mr = 22.0f32;
    let mb = 30.0f32;

    let title = ui_str(li, U_CHART_HIST);
    let p10 = if res.f0_p10.is_finite() { res.f0_p10 } else { 0.0 };
    let p90 = if res.f0_p90.is_finite() { res.f0_p90 } else { 0.0 };
    let p10_90 = format!("P10–P90: {p10:.0}–{p90:.0} Hz");
    let p10_w = measure_text_width_role(&p10_90, 10.0, false, FontRole::Mono);
    let single_row_avail = (w - 28.0 - p10_w - 12.0).max(0.0);
    let title_w_10 = measure_text_width_role(title, 10.0, true, FontRole::Display);
    let stack_header = single_row_avail < 120.0 || title_w_10 > single_row_avail;
    let mt = if stack_header { 44.0f32 } else { 30.0f32 };
    let px0 = x + ml;
    let py0 = y + mt;
    let pw = (w - ml - mr).max(40.0);
    let ph = (h - mt - mb).max(40.0);

    if stack_header {
        let full_w = (w - 28.0).max(40.0);
        let title_fs = if measure_text_width_role(title, 11.5, true, FontRole::Display) <= full_w {
            11.5
        } else if measure_text_width_role(title, 10.0, true, FontRole::Display) <= full_w {
            10.0
        } else {
            9.0
        };
        draw_text_role_c(c, title, x + 14.0, y + 6.0, full_w, title_fs, true, FontRole::Display, pal.text, 255, TextAlign::Left);
        draw_text_role_c(c, &p10_90, x + 14.0, y + 24.0, full_w, 9.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Right);
    } else {
        let title_max = single_row_avail.max(24.0);
        let title_fs = if measure_text_width_role(title, 12.5, true, FontRole::Display) <= title_max {
            12.5
        } else if measure_text_width_role(title, 11.0, true, FontRole::Display) <= title_max {
            11.0
        } else {
            10.0
        };
        draw_text_role_c(c, title, x + 14.0, y + 8.0, title_max, title_fs, true, FontRole::Display, pal.text, 255, TextAlign::Left);
        draw_text_role_c(c, &p10_90, x + 14.0, y + 9.0, (w - 28.0).max(40.0), 10.0, false, FontRole::Mono, pal.muted, 255, TextAlign::Right);
    }

    c.fill_round_rect(px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

    let f_lo = 60.0f64;
    let f_hi = 320.0f64;
    let x_of = |hz: f64| -> f32 {
        px0 + (((hz - f_lo) / (f_hi - f_lo)).clamp(0.0, 1.0) as f32) * pw
    };

    for hz in [80, 120, 160, 200, 240, 280, 320] {
        let gx = x_of(hz as f64);
        c.draw_line(gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(110), 1.0);
        draw_text_role_c(c, &format!("{hz}"), gx - 18.0, py0 + ph + 5.0, 36.0, 9.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Center);
    }

    const N_BINS: usize = 32;
    let bin_w_hz = (f_hi - f_lo) / N_BINS as f64;
    let mut bins = [0usize; N_BINS];
    for &f in &res.modal_f0_values {
        if f.is_finite() && f >= f_lo && f <= f_hi {
            let bi = (((f - f_lo) / bin_w_hz) as usize).min(N_BINS - 1);
            bins[bi] += 1;
        }
    }
    let max_bin = bins.iter().copied().max().unwrap_or(1).max(1);
    let total_v = res.modal_f0_values.len().max(1);

    let bar_blend = if pal.high_contrast { 0.84 } else { 0.56 };
    let bar_slot = pw / N_BINS as f32;
    for (b, &cnt) in bins.iter().enumerate() {
        if cnt == 0 {
            continue;
        }
        let center_hz = f_lo + (b as f64 + 0.5) * bin_w_hz;
        let col = pal.chart_bg.blend(pal.pitch_zone_color(center_hz), bar_blend);
        let bh = (cnt as f32 / max_bin as f32) * (ph * 0.85);
        let bx = px0 + b as f32 * bar_slot + 1.0;
        let bw = (bar_slot - 2.0).max(2.0);
        c.fill_round_rect(bx, py0 + ph - 1.0 - bh, bw, bh, 3.0, col.opaque());
    }

    let xf = c.xform();
    let draw_gauss_curve = |c: &mut Canvas<'_>, mu: f64, sigma: f64, col: Rgb| {
        let mut pb = PathBuilder::new();
        let steps = 120usize;
        for s in 0..=steps {
            let hz = f_lo + (s as f64 / steps as f64) * (f_hi - f_lo);
            let z = (hz - mu) / sigma;
            let g = (-0.5 * z * z).exp();
            let gx = x_of(hz);
            let gy = py0 + ph - 1.0 - (g as f32) * (ph * 0.82);
            if s == 0 {
                pb.move_to(gx, gy);
            } else {
                pb.line_to(gx, gy);
            }
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            paint.set_color(col.opaque());
            c.pm.stroke_path(&path, &paint, &Stroke { width: 1.9, ..Stroke::default() }, xf, None);
        }
    };
    draw_gauss_curve(c, 120.0, 18.0, pal.male);
    draw_gauss_curve(c, 212.0, 22.0, pal.female);

    // Draw median needle BEFORE Gaussian reference labels so labels remain crisp and readable
    if res.f0_median.is_finite() && res.f0_median >= f_lo && res.f0_median <= f_hi {
        let mx = x_of(res.f0_median);
        c.draw_line(mx, py0 + 22.0, mx, py0 + ph - 2.0, pal.needle.opaque(), 2.0);
    }

    let m_lbl = ui_str(li, U_TYP_MALE);
    let f_lbl = ui_str(li, U_TYP_FEMALE);
    let max_pill_tw = (pw * 0.46).max(40.0);
    let mut fsz = 10.0f32;
    let mut mw = crate::text::measure_text_width(m_lbl, fsz, true).min(max_pill_tw) + 12.0;
    let mut fw = crate::text::measure_text_width(f_lbl, fsz, true).min(max_pill_tw) + 12.0;
    if mw + fw + 8.0 > pw {
        fsz = 8.5;
        mw = crate::text::measure_text_width(m_lbl, fsz, true).min(max_pill_tw) + 10.0;
        fw = crate::text::measure_text_width(f_lbl, fsz, true).min(max_pill_tw) + 10.0;
    }
    let mut lx_m = (x_of(120.0) - mw * 0.5).clamp(px0 + 2.0, (px0 + pw - mw - 2.0).max(px0 + 2.0));
    let mut lx_f = (x_of(212.0) - fw * 0.5).clamp(px0 + 2.0, (px0 + pw - fw - 2.0).max(px0 + 2.0));
    let mut ly_f = py0 + 3.0;
    if lx_m + mw + 4.0 > lx_f {
        lx_m = px0 + 2.0;
        lx_f = (px0 + pw - fw - 2.0).max(px0 + 2.0);
        if lx_m + mw + 4.0 > lx_f {
            ly_f = py0 + 22.0;
        }
    }
    let pill_h = if fsz < 9.5 { 15.0 } else { 17.0 };
    let pill_a = if pal.high_contrast { 255 } else { 220 };
    c.fill_round_rect(lx_m, py0 + 3.0, mw, pill_h, 5.0, pal.chart_bg.color(pill_a));
    draw_text_c(c, m_lbl, lx_m + 4.0, py0 + 5.0, (mw - 8.0).max(8.0), fsz, true, pal.male, TextAlign::Center);
    c.fill_round_rect(lx_f, ly_f, fw, pill_h, 5.0, pal.chart_bg.color(pill_a));
    draw_text_c(c, f_lbl, lx_f + 4.0, ly_f + 2.0, (fw - 8.0).max(8.0), fsz, true, pal.female, TextAlign::Center);

    (px0, py0, pw, ph, bins, max_bin, total_v)
}

#[allow(clippy::too_many_arguments)]
pub fn render_pitch_histogram_base(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    scale: f32,
    draw_card_frame: bool,
) -> PitchHistogramBase {
    let pal = ThemePalette::for_mode(dark);
    let bg = if draw_card_frame { pal.card_bg.opaque() } else { Color::TRANSPARENT };
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    }
    let (px0, py0, pw, ph, bins, max_bin, total_v) =
        draw_pitch_histogram_static(&mut c, 0.0, 0.0, wf, hf, res, lang, pal);
    PitchHistogramBase {
        pixmap: pm,
        scale: s,
        px0,
        py0,
        pw,
        ph,
        bins,
        max_bin,
        total_v,
        pal,
    }
}

pub fn composite_pitch_histogram_overlay(
    base: &PitchHistogramBase,
    lang: &str,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let mut pm = base.pixmap.clone();
    if let Some((mx, my)) = fin_hover(hover_xy) {
        if mx >= base.px0 && mx <= base.px0 + base.pw && my >= base.py0 && my <= base.py0 + base.ph {
            let mut c = Canvas::new(&mut pm, base.scale);
            let li = lang_idx(lang);
            const N_BINS: usize = 32;
            let f_lo = 60.0f64;
            let f_hi = 320.0f64;
            let bin_w_hz = (f_hi - f_lo) / N_BINS as f64;
            let b = (((mx - base.px0) / base.pw * N_BINS as f32) as usize).min(N_BINS - 1);
            let cnt = base.bins[b];
            if cnt > 0 {
                let bar_slot = base.pw / N_BINS as f32;
                let bh = (cnt as f32 / base.max_bin as f32) * (base.ph * 0.85);
                let bx = base.px0 + b as f32 * bar_slot + 1.0;
                let by = base.py0 + base.ph - 1.0 - bh;
                let bw = (bar_slot - 2.0).max(2.0);
                // Outline + subtle translucent highlight so Gaussian curves, median needle & pills stay crisp
                c.fill_round_rect(bx, by, bw, bh, 3.0, base.pal.needle.color(if base.pal.high_contrast { 45 } else { 36 }));
                c.stroke_round_rect(bx, by, bw, bh, 3.0, base.pal.needle.opaque(), 1.6);
            }
            let b0 = f_lo + b as f64 * bin_w_hz;
            let b1 = b0 + bin_w_hz;
            let pct = 100.0 * (cnt as f64) / (base.total_v as f64);
            let l1 = format!("{b0:.0}–{b1:.0} Hz ({})", hz_to_note(0.5 * (b0 + b1)));
            let l2 = fmt_c_template(
                desk_str(li, DS_HIST_FRAMES_FMT),
                &[FmtArg::Int(cnt as i64), FmtArg::Float(pct)],
            );
            draw_tooltip_c(&mut c, base.pal, mx, my, base.px0, base.py0, base.px0 + base.pw, base.py0 + base.ph, &l1, &l2);
        }
    }
    RenderedImage::from_pixmap(pm)
}

/// Pitch Distribution Histogram into an arbitrary sub-rect for Report Card export.
#[allow(clippy::too_many_arguments)]
pub fn draw_pitch_histogram_into(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
) {
    let _ = draw_pitch_histogram_static(c, x, y, w, h, res, lang, pal);
}

pub fn render_pitch_histogram(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let base = render_pitch_histogram_base(res, lang, dark, w, h, 1.0, true);
    composite_pitch_histogram_overlay(&base, lang, hover_xy)
}
