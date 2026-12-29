//! Pitch Over Time timeline chart (batched 3-zone contour base + playhead/hover overlay).

use tiny_skia::{Color, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke};
use vga_core::{
    desk_str, fmt_c_template, hz_to_note, lang_idx, ui_str, FmtArg, VgaResult,
    DS_CLICK_TIMELINE_HINT, DS_CURSOR_HZ_FMT, DS_PLAY_FROM_FMT, U_BAND_F, U_BAND_M, U_BAND_N,
    U_CHART_PITCH_T, U_YOUR_MEDIAN, VGA_PITCH_BAND_FEMALE_HI, VGA_PITCH_BAND_FEMALE_LO,
    VGA_PITCH_BAND_MALE_HI, VGA_PITCH_BAND_MALE_LO, VGA_PITCH_BAND_NEUTRAL_HI,
    VGA_PITCH_BAND_NEUTRAL_LO,
};
use crate::palette::{Canvas, ThemePalette};
use crate::text::{
    draw_text_c, draw_text_role_c, draw_tooltip_c, measure_text_width, measure_text_width_role,
    FontRole, TextAlign,
};
use super::{fin_hover, nearest_voiced_f0, new_scaled_pixmap_rgba, RenderedImage};

#[derive(Clone)]
pub struct PitchTimelineBase {
    pub pixmap: Pixmap,
    pub log_w: f32,
    pub log_h: f32,
    pub scale: f32,
    pub px0: f32,
    pub py0: f32,
    pub pw: f32,
    pub ph: f32,
    pub t_max: f64,
    pub pal: ThemePalette,
}

#[allow(clippy::too_many_arguments)]
fn draw_pitch_timeline_static(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    total_dur_s: f64,
    export_mode: bool,
) -> (f32, f32, f32, f32, f64) {
    let li = lang_idx(lang);
    let ml = 58.0f32;
    let mr = 22.0f32;
    let mt = 32.0f32;
    let mb = 28.0f32;
    let px0 = x + ml;
    let py0 = y + mt;
    let pw = (w - ml - mr).max(40.0);
    let ph = (h - mt - mb).max(40.0);

    let title_s = ui_str(li, U_CHART_PITCH_T);
    let hint_s = desk_str(li, DS_CLICK_TIMELINE_HINT);
    let hint_w = if !export_mode {
        measure_text_width(hint_s, 10.5, false)
    } else {
        0.0
    };
    let title_min_w = measure_text_width_role(title_s, 11.0, true, FontRole::Display);
    let show_hint = !export_mode && (w - 38.0 - hint_w) >= title_min_w.max(130.0);
    let title_max = if show_hint {
        (w - 38.0 - hint_w).max(110.0)
    } else {
        (w - 28.0).max(80.0)
    };
    let title_sz = if measure_text_width_role(title_s, 12.5, true, FontRole::Display) > title_max {
        11.0
    } else {
        12.5
    };
    draw_text_role_c(c, title_s, x + 14.0, y + 9.0, title_max, title_sz, true, FontRole::Display, pal.text, 255, TextAlign::Left);
    if show_hint {
        draw_text_c(
            c,
            hint_s,
            x + w - 14.0 - hint_w - 2.0,
            y + 10.0,
            hint_w + 2.0,
            10.5,
            false,
            pal.muted,
            TextAlign::Right,
        );
    }

    c.fill_round_rect(px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

    let y_min = 60.0f64;
    let y_max = 340.0f64;
    let y_of = |hz: f64| -> f32 {
        let u = ((hz - y_min) / (y_max - y_min)).clamp(0.0, 1.0) as f32;
        py0 + ph * (1.0 - u)
    };

    let curve_end = res
        .pitch_curve
        .last()
        .map(|p| if p.t.is_finite() { p.t } else { 1.0 })
        .unwrap_or(1.0);
    let dur_a = if res.analyzed_duration_s.is_finite() {
        res.analyzed_duration_s
    } else {
        0.5
    };
    let dur_t = if total_dur_s.is_finite() {
        total_dur_s
    } else {
        0.5
    };
    let t_max = dur_a.max(curve_end).max(dur_t).clamp(0.5, 86_400.0);
    let x_of = |t: f64| -> f32 {
        let u = (t / t_max).clamp(0.0, 1.0) as f32;
        px0 + pw * u
    };

    let band_a: u8 = if pal.dark { 34 } else { 28 };
    let yf_hi = y_of(VGA_PITCH_BAND_FEMALE_HI);
    let yf_lo = y_of(VGA_PITCH_BAND_FEMALE_LO);
    c.fill_rect(px0 + 1.0, yf_hi, pw - 2.0, (yf_lo - yf_hi).max(1.0), pal.female.color(band_a));

    let yn_hi = y_of(VGA_PITCH_BAND_NEUTRAL_HI);
    let yn_lo = y_of(VGA_PITCH_BAND_NEUTRAL_LO);
    c.fill_rect(px0 + 1.0, yn_hi, pw - 2.0, (yn_lo - yn_hi).max(1.0), pal.overlap.color(band_a));

    let ym_hi = y_of(VGA_PITCH_BAND_MALE_HI);
    let ym_lo = y_of(VGA_PITCH_BAND_MALE_LO);
    c.fill_rect(px0 + 1.0, ym_hi, pw - 2.0, (ym_lo - ym_hi).max(1.0), pal.male.color(band_a));

    if res.f0_p75.is_finite() && res.f0_p25.is_finite() && res.f0_p75 > res.f0_p25 && res.f0_p25 > 40.0 {
        let yi_hi = y_of(res.f0_p75);
        let yi_lo = y_of(res.f0_p25);
        c.fill_rect(px0 + 1.0, yi_hi, pw - 2.0, (yi_lo - yi_hi).max(1.0), pal.primary_bg.color(22));
    }

    for hz in [80, 120, 160, 200, 240, 280, 320] {
        let gy = y_of(hz as f64);
        c.draw_line(px0 + 1.0, gy, px0 + pw - 1.0, gy, pal.grid.color(140), 1.0);
        draw_text_role_c(
            c,
            &format!("{hz} Hz"),
            x + 4.0,
            gy - 6.0,
            ml - 10.0,
            9.5,
            false,
            FontRole::Mono,
            pal.muted,
            255,
            TextAlign::Right,
        );
    }

    let min_step = if t_max < 1.5 { 0.25 } else { 0.5 };
    let tick_px = if min_step < 0.5 { 44.0 } else { 38.0 };
    let max_ticks = (pw / tick_px).floor().max(3.0) as f64;
    let raw_step = (t_max / max_ticks).max(min_step);
    let dt_step = [0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 20.0, 30.0, 60.0]
        .into_iter()
        .find(|&s| s >= raw_step)
        .unwrap_or_else(|| (raw_step / 10.0).ceil() * 10.0);
    let mut t_tick = 0.0f64;
    while t_tick <= t_max + 0.005 {
        let gx = x_of(t_tick);
        c.draw_line(gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(100), 1.0);
        let tick_lbl = if dt_step < 0.5 {
            format!("{t_tick:.2}s")
        } else if dt_step < 1.0 {
            format!("{t_tick:.1}s")
        } else {
            format!("{t_tick:.0}s")
        };
        let lbl_w = if dt_step < 0.5 { 42.0 } else { 36.0 };
        draw_text_role_c(
            c,
            &tick_lbl,
            gx - lbl_w * 0.5,
            py0 + ph + 5.0,
            lbl_w,
            9.5,
            false,
            FontRole::Mono,
            pal.muted,
            255,
            TextAlign::Center,
        );
        t_tick += dt_step;
    }

    // Speech Loudness Silhouette (batched into 1 path!)
    let max_rms = res
        .pitch_curve
        .iter()
        .map(|p| if p.rms.is_finite() { p.rms } else { 0.0 })
        .fold(0.01f64, f64::max);
    let sil_h = ph * 0.21;
    let sil_col = pal
        .chart_bg
        .blend(pal.mint, if pal.high_contrast { 0.72 } else { 0.34 })
        .opaque();
    let step_rms = (res.pitch_curve.len() / (pw as usize).max(1)).max(1);
    let mut pb_rms = PathBuilder::new();
    let mut i = 0;
    while i < res.pitch_curve.len() {
        let pt = res.pitch_curve[i];
        if pt.t.is_finite() && pt.rms.is_finite() {
            let sx = x_of(pt.t);
            let bh = ((pt.rms / max_rms).clamp(0.0, 1.0) as f32) * sil_h;
            if bh > 1.0 {
                pb_rms.move_to(sx, py0 + ph - 1.0);
                pb_rms.line_to(sx, py0 + ph - 1.0 - bh);
            }
        }
        i += step_rms;
    }
    let xf = c.xform();
    if let Some(path) = pb_rms.finish() {
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        paint.set_color(sil_col);
        c.pm.stroke_path(
            &path,
            &paint,
            &Stroke { width: 1.6, line_cap: LineCap::Round, ..Stroke::default() },
            xf,
            None,
        );
    }

    // Batched Pitch Contour: 3 zone paths (Female / Overlap / Male) -> 6 strokes total instead of 18,000!
    let mut pb_zone = [PathBuilder::new(), PathBuilder::new(), PathBuilder::new()];
    let mut dots: Vec<(f32, f32, usize)> = Vec::new();
    let pts = &res.pitch_curve;
    let zone_idx = |hz: f64| -> usize {
        if hz >= 175.0 { 0 } else if hz <= 150.0 { 2 } else { 1 }
    };
    let mut prev_drawn: Option<(usize, usize)> = None; // (last_k, last_zone)
    for (k, p) in pts.iter().enumerate() {
        if !p.t.is_finite() || !p.f0.is_finite() || p.f0 <= 0.0 {
            prev_drawn = None;
            continue;
        }
        let cx = x_of(p.t);
        let cy = y_of(p.f0).clamp(py0 + 2.5, py0 + ph - 2.5);
        let zi = zone_idx(p.f0);
        let linked_prev = k > 0
            && pts[k - 1].t.is_finite()
            && pts[k - 1].f0.is_finite()
            && pts[k - 1].f0 > 0.0
            && (p.t - pts[k - 1].t) <= 0.045
            && (p.f0 - pts[k - 1].f0).abs() < 60.0;
        if linked_prev {
            if prev_drawn == Some((k - 1, zi)) {
                pb_zone[zi].line_to(cx, cy);
            } else {
                pb_zone[zi].move_to(
                    x_of(pts[k - 1].t),
                    y_of(pts[k - 1].f0).clamp(py0 + 2.5, py0 + ph - 2.5),
                );
                pb_zone[zi].line_to(cx, cy);
            }
            prev_drawn = Some((k, zi));
        } else {
            let linked_next = k + 1 < pts.len()
                && pts[k + 1].t.is_finite()
                && pts[k + 1].f0.is_finite()
                && pts[k + 1].f0 > 0.0
                && (pts[k + 1].t - p.t) <= 0.045
                && (pts[k + 1].f0 - p.f0).abs() < 60.0;
            if !linked_next {
                dots.push((cx, cy, zi));
            }
            prev_drawn = None;
        }
    }
    let zone_cols = [pal.female, pal.overlap, pal.male];
    let halo_stroke = Stroke {
        width: 5.0,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    let core_stroke = Stroke {
        width: 2.3,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    for (zi, pb) in pb_zone.into_iter().enumerate() {
        if let Some(path) = pb.finish() {
            let col = zone_cols[zi];
            let mut halo_p = Paint { anti_alias: true, ..Paint::default() };
            halo_p.set_color(col.color(50));
            c.pm.stroke_path(&path, &halo_p, &halo_stroke, xf, None);
            let mut core_p = Paint { anti_alias: true, ..Paint::default() };
            core_p.set_color(col.color(248));
            c.pm.stroke_path(&path, &core_p, &core_stroke, xf, None);
        }
    }
    for (dx, dy, zi) in dots {
        c.fill_circle(dx, dy, 2.2, zone_cols[zi].opaque());
    }

    // Translucent backing pills behind reference band labels (opaque in WCAG AAA HC!)
    let pill_bg = pal.chart_bg.color(if pal.high_contrast {
        255
    } else if pal.dark {
        205
    } else {
        222
    });
    let band_bdr_a = if pal.high_contrast { 255 } else { 80 };
    let max_pill_w = Some((pw - 12.0).max(32.0));
    let fb_x0 = px0 + 6.0;
    let fb_y0 = yf_hi + 3.0;
    let fb_w = crate::text::draw_pill_badge_clamped_c(
        c,
        fb_x0,
        fb_y0,
        ui_str(li, U_BAND_F),
        9.5,
        pill_bg,
        Some(pal.female.color(band_bdr_a)),
        pal.female,
        6.0,
        15.0,
        max_pill_w,
    );
    let mb_x0 = px0 + 6.0;
    let mb_y0 = (ym_lo - 18.0).max(py0 + 4.0);
    let mb_w = crate::text::draw_pill_badge_clamped_c(
        c,
        mb_x0,
        mb_y0,
        ui_str(li, U_BAND_M),
        9.5,
        pill_bg,
        Some(pal.male.color(band_bdr_a)),
        pal.male,
        6.0,
        15.0,
        max_pill_w,
    );
    let nb_txt = ui_str(li, U_BAND_N);
    let nb_w_est = (measure_text_width(nb_txt, 9.5, true) + 12.0).min((pw - 12.0).max(32.0));
    let nb_x0 = (px0 + pw - nb_w_est - 6.0).max(px0 + 6.0);
    let nb_y0 = yn_hi + 1.0;
    let nb_hits_mb = nb_x0 < (mb_x0 + mb_w + 4.0) && (nb_y0 + 16.0) > mb_y0;
    let nb_w = if !nb_hits_mb {
        crate::text::draw_pill_badge_clamped_c(
            c,
            nb_x0,
            nb_y0,
            nb_txt,
            9.5,
            pill_bg,
            Some(pal.overlap.color(band_bdr_a)),
            pal.overlap,
            6.0,
            15.0,
            max_pill_w,
        )
    } else {
        0.0
    };
    let band_rects = [
        (fb_x0, fb_y0, fb_x0 + fb_w, fb_y0 + 15.0),
        (nb_x0, nb_y0, nb_x0 + nb_w, nb_y0 + if nb_w > 0.0 { 15.0 } else { 0.0 }),
        (mb_x0, mb_y0, mb_x0 + mb_w, mb_y0 + 15.0),
    ];

    // Median dashed line + pill (avoid overlapping ANY band pill whose X-span intersects)
    if res.f0_median.is_finite() && res.f0_median > 40.0 {
        let my = y_of(res.f0_median);
        c.draw_dashed_line(px0 + 1.0, my, px0 + pw - 1.0, my, pal.text.color(180), 1.2, 5.0, 4.0);
        let note = hz_to_note(res.f0_median);
        let lbl = format!("{}: {:.1} Hz ({note})", ui_str(li, U_YOUR_MEDIAN), res.f0_median);
        let bw = (crate::text::measure_text_width_role(&lbl, 10.0, true, FontRole::Mono) + 14.0).min((pw - 12.0).max(32.0));
        let bx = (px0 + pw - bw - 8.0).max(px0 + 4.0);
        let bx1 = bx + bw;
        let collides = |cand_y: f32| -> bool {
            band_rects.iter().any(|&(rx0, ry0, rx1, ry1)| {
                bx < rx1 + 3.0 && bx1 > rx0 - 3.0 && cand_y < ry1 + 2.0 && cand_y + 18.0 > ry0 - 2.0
            })
        };
        let y_lo = py0 + 4.0;
        let y_hi = (py0 + ph - 22.0).max(y_lo);
        let mut by = (my - 22.0).clamp(y_lo, y_hi);
        if collides(by) {
            let candidates = [
                (my + 4.0).clamp(y_lo, y_hi),
                (fb_y0 - 20.0).clamp(y_lo, y_hi),
                (fb_y0 + 17.0).clamp(y_lo, y_hi),
                (nb_y0 - 20.0).clamp(y_lo, y_hi),
                (nb_y0 + 17.0).clamp(y_lo, y_hi),
                (mb_y0 - 20.0).clamp(y_lo, y_hi),
                (mb_y0 + 17.0).clamp(y_lo, y_hi),
                y_lo,
                y_hi,
            ];
            if let Some(&clear_y) = candidates
                .iter()
                .filter(|&&cy| !collides(cy))
                .min_by(|&&a, &&b| ((a + 9.0) - my).abs().total_cmp(&((b + 9.0) - my).abs()))
            {
                by = clear_y;
            }
        }
        c.fill_round_rect(
            bx,
            by,
            bw,
            18.0,
            9.0,
            pal.card_bg.color(if pal.high_contrast { 255 } else { 230 }),
        );
        c.stroke_round_rect(
            bx,
            by,
            bw,
            18.0,
            9.0,
            pal.text.color(if pal.high_contrast { 255 } else { 130 }),
            1.0,
        );
        draw_text_role_c(c, &lbl, bx + 5.0, by + 3.0, (bw - 10.0).max(8.0), 10.0, true, FontRole::Mono, pal.text, 255, TextAlign::Center);
    }

    (px0, py0, pw, ph, t_max)
}

#[allow(clippy::too_many_arguments)]
fn draw_pitch_timeline_dynamic(
    c: &mut Canvas<'_>,
    px0: f32,
    py0: f32,
    pw: f32,
    ph: f32,
    t_max: f64,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    play_pos_s: f64,
    playing: bool,
    hover_xy: Option<(f32, f32)>,
) {
    let li = lang_idx(lang);
    let y_min = 60.0f64;
    let y_max = 340.0f64;
    let y_of = |hz: f64| -> f32 {
        let u = ((hz - y_min) / (y_max - y_min)).clamp(0.0, 1.0) as f32;
        py0 + ph * (1.0 - u)
    };
    let x_of = |t: f64| -> f32 {
        let u = (t / t_max).clamp(0.0, 1.0) as f32;
        px0 + pw * u
    };
    let pts = &res.pitch_curve;
    let pos = if play_pos_s.is_finite() { play_pos_s.max(0.0) } else { 0.0 };

    if playing || pos > 0.001 {
        let plx = x_of(pos);
        c.fill_rect(px0 + 1.0, py0 + 1.0, (plx - px0 - 1.0).max(0.0), ph - 2.0, pal.mint.color(18));
        c.draw_line(plx, py0 + 1.0, plx, py0 + ph - 1.0, pal.mint.color(75), 5.0);
        c.draw_line(plx, py0 + 1.0, plx, py0 + ph - 1.0, pal.needle.opaque(), 1.6);

        let ph_f0 = nearest_voiced_f0(pts, pos, 0.05).map(|(_, f0)| f0).unwrap_or(-1.0);
        if ph_f0 > 0.0 {
            let py = y_of(ph_f0);
            c.fill_circle(plx, py, 6.5, pal.mint.color(95));
            c.fill_circle(plx, py, 3.6, pal.needle.opaque());
        }
        let icon = if playing { "▶" } else { "‖" };
        let tag = if ph_f0 > 0.0 {
            format!("{icon} {pos:.2}s · {ph_f0:.0} Hz")
        } else {
            format!("{icon} {pos:.2}s")
        };
        let max_pill_w = (pw - 12.0).max(32.0);
        let tw = (crate::text::measure_text_width_role(&tag, 10.0, true, FontRole::Mono) + 14.0).min(max_pill_w);
        let tx = (plx - tw * 0.5).clamp(px0 + 4.0, (px0 + pw - tw - 4.0).max(px0 + 4.0));
        c.fill_round_rect(
            tx,
            py0 + 4.0,
            tw,
            18.0,
            9.0,
            pal.card_bg.color(if pal.high_contrast { 255 } else { 240 }),
        );
        c.stroke_round_rect(tx, py0 + 4.0, tw, 18.0, 9.0, pal.mint.opaque(), 1.0);
        draw_text_role_c(c, &tag, tx + 5.0, py0 + 7.0, (tw - 10.0).max(8.0), 10.0, true, FontRole::Mono, pal.mint, 255, TextAlign::Center);
    }

    if let Some((mx, my)) = fin_hover(hover_xy) {
        if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
            let t_h = ((mx - px0) / pw) as f64 * t_max;
            c.draw_dashed_line(mx, py0 + 1.0, mx, py0 + ph - 1.0, pal.primary_bg.opaque(), 1.2, 4.0, 3.0);
            let snap_pt = nearest_voiced_f0(pts, t_h, 0.065);
            let l1 = if let Some((st, sf0)) = snap_pt {
                let sx = x_of(st);
                let sy = y_of(sf0);
                c.fill_circle(sx, sy, 6.0, pal.mint.color(95));
                c.fill_circle(sx, sy, 3.2, pal.needle.opaque());
                format!("t = {st:.2}s | {sf0:.1} Hz ({})", hz_to_note(sf0))
            } else {
                let cur_hz = y_min + (1.0 - ((my - py0) / ph) as f64) * (y_max - y_min);
                fmt_c_template(
                    desk_str(li, DS_CURSOR_HZ_FMT),
                    &[FmtArg::Float(t_h), FmtArg::Float(cur_hz), FmtArg::Str(&hz_to_note(cur_hz))],
                )
            };
            let l2 = fmt_c_template(desk_str(li, DS_PLAY_FROM_FMT), &[FmtArg::Float(t_h)]);
            draw_tooltip_c(c, pal, mx, my, px0, py0, px0 + pw, py0 + ph, &l1, &l2);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_pitch_timeline_base(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    scale: f32,
    total_dur_s: f64,
    draw_card_frame: bool,
) -> PitchTimelineBase {
    let pal = ThemePalette::for_mode(dark);
    let bg = if draw_card_frame { pal.card_bg.opaque() } else { Color::TRANSPARENT };
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    }
    let (px0, py0, pw, ph, t_max) =
        draw_pitch_timeline_static(&mut c, 0.0, 0.0, wf, hf, res, lang, pal, total_dur_s, false);
    PitchTimelineBase {
        pixmap: pm,
        log_w: wf,
        log_h: hf,
        scale: s,
        px0,
        py0,
        pw,
        ph,
        t_max,
        pal,
    }
}

pub fn composite_pitch_timeline_overlay(
    base: &PitchTimelineBase,
    res: &VgaResult,
    lang: &str,
    play_pos_s: f64,
    playing: bool,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let mut pm = base.pixmap.clone();
    let mut c = Canvas::new(&mut pm, base.scale);
    draw_pitch_timeline_dynamic(
        &mut c,
        base.px0,
        base.py0,
        base.pw,
        base.ph,
        base.t_max,
        res,
        lang,
        base.pal,
        play_pos_s,
        playing,
        hover_xy,
    );
    RenderedImage::from_pixmap(pm)
}


/// Pitch Over Time Timeline Chart into an arbitrary sub-rect for Report Card export.
#[allow(clippy::too_many_arguments)]
pub fn draw_pitch_timeline_into(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    total_dur_s: f64,
) {
    let _ = draw_pitch_timeline_static(c, x, y, w, h, res, lang, pal, total_dur_s, true);
}

#[allow(clippy::too_many_arguments)]
pub fn render_pitch_timeline(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    play_pos_s: f64,
    total_dur_s: f64,
    playing: bool,
    hover_xy: Option<(f32, f32)>,
) -> (RenderedImage, f32, f32, f64) {
    let base = render_pitch_timeline_base(res, lang, dark, w, h, 1.0, total_dur_s, true);
    let img = composite_pitch_timeline_overlay(&base, res, lang, play_pos_s, playing, hover_xy);
    (img, base.px0, base.pw, base.t_max)
}
