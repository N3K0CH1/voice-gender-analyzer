//! All interactive Studio acoustic charts, waveform scrubber, animated welcome wave stage,
//! and live monitor real-time plots — matching v1.5.4 aesthetics and interactivity.

use std::f32::consts::PI;

use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};
use vga_core::{
    build_pillar_text, desk_str, fmt_c_template, hz_to_note, lang_idx, ui_str, FmtArg,
    LiveSnapshot, VgaResult, DS_CLICK_TIMELINE_HINT, DS_CURSOR_HZ_FMT, DS_HIST_FRAMES_FMT,
    DS_LIVE_MED, DS_LIVE_NOW, DS_NORM_FM_FMT, DS_OPEN_F1_FMT, DS_PLAY_FROM_FMT,
    DS_TARGET_BAND_FMT, DS_VOWEL_F1_FMT, DS_VOWEL_F2_FMT, U_AX_PITCH, U_BAND_F, U_BAND_M,
    U_BAND_N, U_CHART_HIST, U_CHART_LIVE_F0, U_CHART_LIVE_PROB, U_CHART_PITCH_T, U_CHART_RES,
    U_CHART_VOWEL, U_F2_AXIS, U_FEMALE_W, U_MALE_W, U_NEUTRAL_W, U_NOT_MEASURED, U_RADAR_SUB_F,
    U_RADAR_SUB_M, U_RADAR_SUB_NB, U_RADAR_TITLE, U_TYP_FEMALE, U_TYP_MALE, U_VTL_SUB,
    U_YOUR_MEDIAN, U_YOU_WORD, VGA_LIVE_TARGET_FEMALE_HI, VGA_LIVE_TARGET_FEMALE_LO,
    VGA_LIVE_TARGET_MALE_HI, VGA_LIVE_TARGET_MALE_LO, VGA_LIVE_TARGET_NB_HI,
    VGA_LIVE_TARGET_NB_LO, VGA_PITCH_BAND_FEMALE_HI, VGA_PITCH_BAND_FEMALE_LO,
    VGA_PITCH_BAND_MALE_HI, VGA_PITCH_BAND_MALE_LO, VGA_PITCH_BAND_NEUTRAL_HI,
    VGA_PITCH_BAND_NEUTRAL_LO,
};

use crate::palette::*;
use crate::text::*;

#[derive(Clone, Copy, Debug)]
pub struct LiveHistoryPoint {
    pub t: f64,
    pub f0: f64,
    pub rms: f64,
    pub f_pct: f64,
    pub inst_pct: f64,
}

#[derive(Clone, Debug)]
pub struct RenderedImage {
    pub width: u32,
    pub height: u32,
    /// Premultiplied RGBA8 pixel buffer (ready for `slint::Image::from_rgba8_premultiplied`).
    pub rgba: Vec<u8>,
}

impl RenderedImage {
    pub fn from_pixmap(pm: Pixmap) -> Self {
        Self {
            width: pm.width(),
            height: pm.height(),
            rgba: pm.take(),
        }
    }
}

pub fn effective_profile_mode(res: &VgaResult, identity: &str) -> u8 {
    match identity {
        "female" => 0,
        "male" => 1,
        "nonbinary" => 2,
        _ => {
            if res.male_pct >= 55.0 {
                1
            } else if res.female_pct >= 55.0 {
                0
            } else {
                2
            }
        }
    }
}

fn new_chart_pixmap(w: u32, h: u32, bg: Rgb) -> Pixmap {
    let cw = w.clamp(16, 8192);
    let ch = h.clamp(16, 8192);
    let mut pm = Pixmap::new(cw, ch).expect("pixmap alloc");
    pm.fill(bg.opaque());
    pm
}

/// 1. Animated Welcome Studio Wave Stage (36 Hann-enveloped bars + 3 overlapping AA sine waves).
pub fn render_welcome_wave(w: u32, h: u32, dark: bool, phase: f64) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.chart_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    let cy = hf * 0.5;

    // 36 Hann-enveloped bars
    let n_bars = 36usize;
    let pad_x = 14.0f32;
    let span = (wf - pad_x * 2.0).max(16.0);
    let step = span / (n_bars as f32);
    let bar_w = (step * 0.48).clamp(2.5, 8.0);
    for i in 0..n_bars {
        let u = (i as f32 + 0.5) / (n_bars as f32);
        let env = (PI * u).sin().powf(1.2);
        let mod1 = 0.55 + 0.45 * ((u * 7.5 + phase as f32 * 1.1).sin() * 0.6 + (u * 13.0 - phase as f32 * 0.8).cos() * 0.4);
        let bh = (hf * 0.72 * env * mod1).clamp(4.0, hf - 12.0);
        let base_col = if u < 0.40 {
            pal.female
        } else if u < 0.65 {
            pal.mint
        } else {
            pal.male
        };
        let col = pal.chart_bg.blend(base_col, if dark { 0.36 } else { 0.38 });
        let bx = pad_x + i as f32 * step + (step - bar_w) * 0.5;
        fill_round_rect(&mut pm, bx, cy - bh * 0.5, bar_w, bh, bar_w * 0.5, col.opaque());
    }

    // 3 overlapping anti-aliased sine waves
    let waves: [(f32, f32, f32, Rgb, u8); 3] = [
        (2.2, 1.0, 0.28, pal.female, 220),
        (3.1, -1.4, 0.20, pal.mint, 210),
        (1.7, 0.7, 0.24, pal.male, 220),
    ];
    let steps = (w as usize).clamp(48, 400);
    for (freq, spd, amp, col, alpha) in waves {
        let mut pb = PathBuilder::new();
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let env = (PI * u).sin().powf(0.85);
            let y = cy + (u * 2.0 * PI * freq + phase as f32 * spd).sin() * (hf * amp * env);
            let x = pad_x + u * span;
            if s == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(path) = pb.finish() {
            let mut glow = Paint { anti_alias: true, ..Paint::default() };
            glow.set_color(col.color(50));
            pm.stroke_path(
                &path,
                &glow,
                &Stroke { width: 5.5, ..Stroke::default() },
                Transform::identity(),
                None,
            );
            let mut line = Paint { anti_alias: true, ..Paint::default() };
            line.set_color(col.color(alpha));
            pm.stroke_path(
                &path,
                &line,
                &Stroke { width: 2.1, ..Stroke::default() },
                Transform::identity(),
                None,
            );
        }
    }

    stroke_round_rect(&mut pm, 0.0, 0.0, wf, hf, 8.0, pal.sum_border.opaque(), 1.2);
    RenderedImage::from_pixmap(pm)
}

/// 2. Mini Interactive Waveform Transport Scrubber (inside Verdict Card).
#[allow(clippy::too_many_arguments)]
pub fn render_waveform_scrubber(
    res: &VgaResult,
    w: u32,
    h: u32,
    dark: bool,
    play_pos_s: f64,
    total_dur_s: f64,
    hover_x: Option<f32>,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.chart_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    let cy = hf * 0.5;
    let pad = 6.0f32;
    let sw = (wf - pad * 2.0).max(16.0);
    let n_bars = ((sw / 5.0) as usize).clamp(16, 120);
    let step = sw / n_bars as f32;
    let bw = (step * 0.52).clamp(2.0, 3.6);
    let frac = if total_dur_s > 0.01 {
        (play_pos_s / total_dur_s).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    let n_pts = res.pitch_curve.len();
    let max_rms = res
        .pitch_curve
        .iter()
        .map(|p| p.rms)
        .fold(0.01f64, f64::max);

    for b in 0..n_bars {
        let u0 = b as f32 / n_bars as f32;
        let u1 = (b + 1) as f32 / n_bars as f32;
        let mut b_rms = 0.0f64;
        let mut f0_sum = 0.0f64;
        let mut f0_cnt = 0usize;
        if n_pts > 0 {
            let i0 = ((u0 as f64) * n_pts as f64) as usize;
            let i1 = (((u1 as f64) * n_pts as f64).ceil() as usize)
                .max(i0 + 1)
                .min(n_pts);
            for pt in &res.pitch_curve[i0..i1] {
                if pt.rms > b_rms {
                    b_rms = pt.rms;
                }
                if pt.f0 > 0.0 {
                    f0_sum += pt.f0;
                    f0_cnt += 1;
                }
            }
        }
        let norm = (b_rms / max_rms).clamp(0.0, 1.0) as f32;
        let bh = (3.0 + norm * (hf - 8.0).clamp(4.0, 20.0)).min(hf - 4.0);
        let base_col = if f0_cnt > 0 {
            pal.pitch_zone_color(f0_sum / f0_cnt as f64)
        } else {
            pal.mint
        };
        let played = (b as f32 + 0.5) / n_bars as f32 <= frac;
        let col = if played {
            base_col
        } else {
            pal.chart_bg.blend(base_col, 0.36)
        };
        let bx = pad + b as f32 * step + (step - bw) * 0.5;
        fill_round_rect(&mut pm, bx, cy - bh * 0.5, bw, bh, bw * 0.5, col.opaque());
    }

    // Playhead thumb
    let px = pad + frac * sw;
    fill_round_rect(&mut pm, px - 2.0, 2.0, 4.0, (hf - 4.0).max(4.0), 2.0, pal.needle.opaque());
    stroke_round_rect(&mut pm, px - 2.0, 2.0, 4.0, (hf - 4.0).max(4.0), 2.0, pal.mint.opaque(), 1.0);

    // Hover guide + inline time/Hz badge
    if let Some(hx) = hover_x {
        if hx >= pad && hx <= pad + sw && total_dur_s > 0.01 {
            draw_line(&mut pm, hx, 1.0, hx, hf - 1.0, pal.primary_bg.opaque(), 1.4);
            let t_h = ((hx - pad) / sw) as f64 * total_dur_s;
            let mut near_f0 = -1.0f64;
            let mut best_dt = 0.08f64;
            for pt in &res.pitch_curve {
                let dt = (pt.t - t_h).abs();
                if dt < best_dt && pt.f0 > 0.0 {
                    best_dt = dt;
                    near_f0 = pt.f0;
                }
            }
            let lbl = if near_f0 > 0.0 {
                format!("{t_h:.2}s · {near_f0:.0} Hz")
            } else {
                format!("{t_h:.2}s")
            };
            let tw = measure_text_width(&lbl, 9.5, true) + 10.0;
            let bx = (hx - tw * 0.5).clamp(2.0, (wf - tw - 2.0).max(2.0));
            fill_round_rect(&mut pm, bx, 2.0, tw, 15.0, 4.0, pal.card_bg.color(235));
            stroke_round_rect(&mut pm, bx, 2.0, tw, 15.0, 4.0, pal.primary_bg.opaque(), 1.0);
            draw_text(&mut pm, &lbl, bx + 5.0, 3.0, tw - 6.0, 9.5, true, pal.text, TextAlign::Left);
        }
    }

    RenderedImage::from_pixmap(pm)
}

/// 3. 5-Axis Voice Profile Radar Chart (returns rendered image + optional hovered sector 0..4).
#[allow(clippy::too_many_arguments)]
pub fn draw_radar_into(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    identity: &str,
    lang: &str,
    pal: ThemePalette,
    hover_xy: Option<(f32, f32)>,
    export_mode: bool,
) -> Option<usize> {
    let li = lang_idx(lang);
    let mode = effective_profile_mode(res, identity);
    let title = ui_str(li, U_RADAR_TITLE);
    let sub = match mode {
        0 => ui_str(li, U_RADAR_SUB_F),
        1 => ui_str(li, U_RADAR_SUB_M),
        _ => ui_str(li, U_RADAR_SUB_NB),
    };

    draw_text(pm, title, x + 8.0, y + 8.0, w - 16.0, 13.0, true, pal.text, TextAlign::Center);
    draw_text(pm, sub, x + 8.0, y + 25.0, w - 16.0, 10.5, false, pal.muted, TextAlign::Center);

    let cx = x + w * 0.5;
    let cy = y + 48.0 + (h - 62.0) * 0.52;
    let rad = ((w - 134.0) * 0.5).min((h - 94.0) * 0.48).clamp(38.0, 108.0);

    let mut vals = [0.08f32; 5];
    let mut disp_pct = [None; 5];
    for k in 0..5 {
        if res.scores.has_prob[k] {
            let pf = res.scores.probs[k];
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

    // 4 concentric pentagon grid rings (25%, 50%, 75%, 100%)
    for ring in 1..=4 {
        let rr = rad * (ring as f32 / 4.0);
        let mut pb = PathBuilder::new();
        for k in 0..5 {
            let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
            let px = cx + rr * ang.cos();
            let py = cy + rr * ang.sin();
            if k == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            let col = if ring == 4 { pal.muted.color(110) } else { pal.grid.opaque() };
            paint.set_color(col);
            let lw = if ring == 2 { 1.3 } else { 1.0 };
            pm.stroke_path(&path, &paint, &Stroke { width: lw, ..Stroke::default() }, Transform::identity(), None);
        }
    }

    // Spokes
    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        draw_line(
            pm,
            cx,
            cy,
            cx + rad * ang.cos(),
            cy + rad * ang.sin(),
            pal.grid.color(180),
            1.0,
        );
    }

    // Hover sector detection
    let hovered = if !export_mode {
        hover_xy.and_then(|(mx, my)| {
            let dx = mx - cx;
            let dy = my - cy;
            if dx.hypot(dy) <= rad + 36.0 {
                let mut a = dy.atan2(dx) + PI * 0.5;
                if a < 0.0 {
                    a += 2.0 * PI;
                }
                let sec = (((a / (2.0 * PI)) * 5.0 + 0.5).floor() as usize) % 5;
                Some(sec)
            } else {
                None
            }
        })
    } else {
        None
    };

    // Filled polygon + dual-pass haloed stroke
    let mut pb = PathBuilder::new();
    let mut pts = [(0.0f32, 0.0f32); 5];
    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        let px = cx + rad * vals[k] * ang.cos();
        let py = cy + rad * vals[k] * ang.sin();
        pts[k] = (px, py);
        if k == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.close();
    if let Some(path) = pb.finish() {
        let mut fill = Paint { anti_alias: true, ..Paint::default() };
        fill.set_color(poly_col.color(72));
        pm.fill_path(&path, &fill, FillRule::Winding, Transform::identity(), None);

        let mut halo = Paint { anti_alias: true, ..Paint::default() };
        halo.set_color(poly_col.color(56));
        pm.stroke_path(&path, &halo, &Stroke { width: 5.0, ..Stroke::default() }, Transform::identity(), None);

        let mut line = Paint { anti_alias: true, ..Paint::default() };
        line.set_color(poly_col.color(250));
        pm.stroke_path(&path, &line, &Stroke { width: 2.2, ..Stroke::default() }, Transform::identity(), None);
    }

    // Vertex dots + Axis labels
    for k in 0..5 {
        let (px, py) = pts[k];
        let is_hv = hovered == Some(k);
        if is_hv {
            fill_circle(pm, px, py, 7.5, pal.mint.color(90));
        }
        fill_circle(pm, px, py, 4.2, if is_hv { pal.mint.opaque() } else { poly_col.opaque() });
        fill_circle(pm, px, py, 2.2, pal.needle.opaque());

        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        let ax_name = ui_str(li, U_AX_PITCH + k);
        let pct_s = match disp_pct[k] {
            Some(p) => format!("{p}%"),
            None => "--".to_string(),
        };
        let lbl_col = if is_hv { pal.mint } else { pal.text };
        let pct_col = if is_hv { pal.mint } else { pal.muted };

        match k {
            0 => {
                let txt = format!("{ax_name} {pct_s}");
                draw_text(pm, &txt, x + 4.0, cy - rad - 20.0, w - 8.0, 11.0, true, lbl_col, TextAlign::Center);
            }
            1 | 2 => {
                let lx = cx + (rad + 10.0) * ang.cos();
                let ly = cy + (rad + 10.0) * ang.sin() - 12.0;
                let max_lw = (x + w - lx - 4.0).max(40.0);
                draw_text(pm, ax_name, lx, ly, max_lw, 10.5, is_hv, lbl_col, TextAlign::Left);
                draw_text(pm, &pct_s, lx, ly + 13.0, max_lw, 10.5, true, pct_col, TextAlign::Left);
            }
            _ => {
                let rx = cx + (rad + 10.0) * ang.cos();
                let ly = cy + (rad + 10.0) * ang.sin() - 12.0;
                let max_lw = (rx - x - 4.0).max(40.0);
                draw_text(pm, ax_name, x + 4.0, ly, max_lw, 10.5, is_hv, lbl_col, TextAlign::Right);
                draw_text(pm, &pct_s, x + 4.0, ly + 13.0, max_lw, 10.5, true, pct_col, TextAlign::Right);
            }
        }
    }

    // Hover tooltip
    if let (Some(k), Some((mx, my))) = (hovered, hover_xy) {
        let pt = build_pillar_text(res, k, lang, "combined");
        let l1 = match disp_pct[k] {
            Some(p) => format!("{}: {}% · {}", pt.short_name, p, pt.status),
            None => format!("{}: -- · {}", pt.short_name, pt.status),
        };
        draw_tooltip(pm, pal, mx, my, x, y, x + w, y + h, &l1, &pt.measured_summary);
    }

    hovered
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
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.card_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    draw_studio_card(&mut pm, pal, 0.0, 0.0, wf, hf, 7.0, pal.card_bg, pal.card_border);
    draw_radial_glow(&mut pm, wf * 0.25, hf * 0.25, wf * 0.5, pal.female_glow, 18);
    draw_radial_glow(&mut pm, wf * 0.78, hf * 0.78, wf * 0.5, pal.male_glow, 18);
    let hv = draw_radar_into(&mut pm, 0.0, 0.0, wf, hf, res, identity, lang, pal, hover_xy, false);
    (RenderedImage::from_pixmap(pm), hv)
}

/// 4. Interactive Pitch Timeline Chart (returns `(plot_x0, plot_w, t_max)` for scrubbing).
#[allow(clippy::too_many_arguments)]
pub fn draw_pitch_timeline_into(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    play_pos_s: f64,
    total_dur_s: f64,
    playing: bool,
    hover_xy: Option<(f32, f32)>,
    export_mode: bool,
) -> (f32, f32, f64) {
    let li = lang_idx(lang);
    let ml = 58.0f32;
    let mr = 22.0f32;
    let mt = 32.0f32;
    let mb = 28.0f32;
    let px0 = x + ml;
    let py0 = y + mt;
    let pw = (w - ml - mr).max(40.0);
    let ph = (h - mt - mb).max(40.0);

    draw_text(pm, ui_str(li, U_CHART_PITCH_T), x + 14.0, y + 9.0, w - 180.0, 12.5, true, pal.text, TextAlign::Left);
    if !export_mode {
        draw_text(
            pm,
            desk_str(li, DS_CLICK_TIMELINE_HINT),
            x + 14.0,
            y + 10.0,
            w - 28.0,
            10.5,
            false,
            pal.muted,
            TextAlign::Right,
        );
    }

    fill_round_rect(pm, px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    stroke_round_rect(pm, px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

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

    // Reference bands
    let band_a: u8 = if pal.dark { 34 } else { 28 };
    let yf_hi = y_of(VGA_PITCH_BAND_FEMALE_HI);
    let yf_lo = y_of(VGA_PITCH_BAND_FEMALE_LO);
    fill_rect(pm, px0 + 1.0, yf_hi, pw - 2.0, (yf_lo - yf_hi).max(1.0), pal.female.color(band_a));

    let yn_hi = y_of(VGA_PITCH_BAND_NEUTRAL_HI);
    let yn_lo = y_of(VGA_PITCH_BAND_NEUTRAL_LO);
    fill_rect(pm, px0 + 1.0, yn_hi, pw - 2.0, (yn_lo - yn_hi).max(1.0), pal.overlap.color(band_a));

    let ym_hi = y_of(VGA_PITCH_BAND_MALE_HI);
    let ym_lo = y_of(VGA_PITCH_BAND_MALE_LO);
    fill_rect(pm, px0 + 1.0, ym_hi, pw - 2.0, (ym_lo - ym_hi).max(1.0), pal.male.color(band_a));

    // P25-P75 IQR band
    if res.f0_p75 > res.f0_p25 && res.f0_p25 > 40.0 {
        let yi_hi = y_of(res.f0_p75);
        let yi_lo = y_of(res.f0_p25);
        fill_rect(pm, px0 + 1.0, yi_hi, pw - 2.0, (yi_lo - yi_hi).max(1.0), pal.primary_bg.color(22));
    }

    // Horizontal gridlines (80..320 step 40)
    for hz in [80, 120, 160, 200, 240, 280, 320] {
        let gy = y_of(hz as f64);
        draw_line(pm, px0 + 1.0, gy, px0 + pw - 1.0, gy, pal.grid.color(140), 1.0);
        draw_text(
            pm,
            &format!("{hz} Hz"),
            x + 4.0,
            gy - 6.0,
            ml - 10.0,
            10.0,
            false,
            pal.muted,
            TextAlign::Right,
        );
    }

    // Vertical time ticks (bounded dynamically so long clips never generate excessive labels)
    let dt_step = if t_max <= 16.0 {
        1.0
    } else if t_max <= 35.0 {
        2.0
    } else if t_max <= 100.0 {
        5.0
    } else {
        (t_max / 12.0).ceil().max(10.0)
    };
    let mut t_tick = 0.0f64;
    while t_tick <= t_max + 0.01 {
        let gx = x_of(t_tick);
        draw_line(pm, gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(100), 1.0);
        draw_text(
            pm,
            &format!("{t_tick:.0}s"),
            gx - 16.0,
            py0 + ph + 5.0,
            32.0,
            10.0,
            false,
            pal.muted,
            TextAlign::Center,
        );
        t_tick += dt_step;
    }

    // Band micro-badges
    draw_text(pm, ui_str(li, U_BAND_F), px0 + 8.0, yf_hi + 4.0, 260.0, 9.5, true, pal.female, TextAlign::Left);
    draw_text(pm, ui_str(li, U_BAND_N), px0 + pw - 230.0, yn_hi + 2.0, 222.0, 9.5, true, pal.overlap, TextAlign::Right);
    draw_text(pm, ui_str(li, U_BAND_M), px0 + 8.0, ym_lo - 16.0, 260.0, 9.5, true, pal.male, TextAlign::Left);

    // Speech Loudness Silhouette (bottom 21% of plot)
    let max_rms = res.pitch_curve.iter().map(|p| p.rms).fold(0.01f64, f64::max);
    let sil_h = ph * 0.21;
    let sil_col = pal.chart_bg.blend(pal.mint, 0.34).opaque();
    let step_rms = (res.pitch_curve.len() / (pw as usize).max(1)).max(1);
    let mut i = 0;
    while i < res.pitch_curve.len() {
        let pt = res.pitch_curve[i];
        let sx = x_of(pt.t);
        let bh = ((pt.rms / max_rms).clamp(0.0, 1.0) as f32) * sil_h;
        if bh > 1.0 {
            draw_line(pm, sx, py0 + ph - 1.0, sx, py0 + ph - 1.0 - bh, sil_col, 1.6);
        }
        i += step_rms;
    }

    // Pitch contour (dual-pass AA segments colored by zone)
    let pts = &res.pitch_curve;
    for k in 0..pts.len() {
        let p = pts[k];
        if p.f0 <= 0.0 {
            continue;
        }
        let cx = x_of(p.t);
        let cy = y_of(p.f0);
        let col = pal.pitch_zone_color(p.f0);
        let linked_prev = k > 0 && pts[k - 1].f0 > 0.0 && (p.t - pts[k - 1].t) <= 0.045 && (p.f0 - pts[k - 1].f0).abs() < 60.0;
        if linked_prev {
            let px = x_of(pts[k - 1].t);
            let py = y_of(pts[k - 1].f0);
            draw_line(pm, px, py, cx, cy, col.color(50), 5.0);
            draw_line(pm, px, py, cx, cy, col.color(248), 2.3);
        } else {
            let linked_next = k + 1 < pts.len() && pts[k + 1].f0 > 0.0 && (pts[k + 1].t - p.t) <= 0.045 && (pts[k + 1].f0 - p.f0).abs() < 60.0;
            if !linked_next {
                fill_circle(pm, cx, cy, 2.2, col.opaque());
            }
        }
    }

    // Median dashed line + pill
    if res.f0_median > 40.0 {
        let my = y_of(res.f0_median);
        draw_dashed_line(pm, px0 + 1.0, my, px0 + pw - 1.0, my, pal.text.color(180), 1.2, 5.0, 4.0);
        let note = hz_to_note(res.f0_median);
        let lbl = format!("{}: {:.1} Hz ({note})", ui_str(li, U_YOUR_MEDIAN), res.f0_median);
        let bw = measure_text_width(&lbl, 10.0, true) + 14.0;
        let bx = (px0 + pw - bw - 8.0).max(px0 + 4.0);
        let by = (my - 22.0).clamp(py0 + 4.0, py0 + ph - 22.0);
        draw_pill_badge(
            pm,
            bx,
            by,
            &lbl,
            10.0,
            pal.card_bg.color(230),
            Some(pal.text.color(130)),
            pal.text,
            7.0,
            18.0,
        );
    }

    // Playhead overlay (non-export)
    if !export_mode && (playing || play_pos_s > 0.001) {
        let plx = x_of(play_pos_s);
        fill_rect(pm, px0 + 1.0, py0 + 1.0, (plx - px0 - 1.0).max(0.0), ph - 2.0, pal.mint.color(18));
        draw_line(pm, plx, py0 + 1.0, plx, py0 + ph - 1.0, pal.mint.color(75), 5.0);
        draw_line(pm, plx, py0 + 1.0, plx, py0 + ph - 1.0, pal.needle.opaque(), 1.6);

        // Find F0 at playhead
        let mut ph_f0 = -1.0f64;
        let mut best_dt = 0.05f64;
        for pt in pts {
            let dt = (pt.t - play_pos_s).abs();
            if dt < best_dt && pt.f0 > 0.0 {
                best_dt = dt;
                ph_f0 = pt.f0;
            }
        }
        if ph_f0 > 0.0 {
            let py = y_of(ph_f0);
            fill_circle(pm, plx, py, 6.5, pal.mint.color(95));
            fill_circle(pm, plx, py, 3.6, pal.needle.opaque());
        }
        let icon = if playing { "▶" } else { "‖" };
        let tag = if ph_f0 > 0.0 {
            format!("{icon} {play_pos_s:.2}s · {ph_f0:.0} Hz")
        } else {
            format!("{icon} {play_pos_s:.2}s")
        };
        let tw = measure_text_width(&tag, 10.0, true) + 14.0;
        let tx = (plx - tw * 0.5).clamp(px0 + 4.0, (px0 + pw - tw - 4.0).max(px0 + 4.0));
        draw_pill_badge(
            pm,
            tx,
            py0 + 4.0,
            &tag,
            10.0,
            pal.card_bg.color(240),
            Some(pal.mint.opaque()),
            pal.mint,
            7.0,
            18.0,
        );
    }

    // Hover crosshair & tooltip (non-export)
    if !export_mode {
        if let Some((mx, my)) = hover_xy {
            if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
                let t_h = ((mx - px0) / pw) as f64 * t_max;
                draw_dashed_line(pm, mx, py0 + 1.0, mx, py0 + ph - 1.0, pal.primary_bg.opaque(), 1.2, 4.0, 3.0);
                let mut snap_pt: Option<(f64, f64)> = None;
                let mut best_dt = 0.065f64;
                for pt in pts {
                    let dt = (pt.t - t_h).abs();
                    if dt < best_dt && pt.f0 > 0.0 {
                        best_dt = dt;
                        snap_pt = Some((pt.t, pt.f0));
                    }
                }
                let l1 = if let Some((st, sf0)) = snap_pt {
                    let sx = x_of(st);
                    let sy = y_of(sf0);
                    fill_circle(pm, sx, sy, 6.0, pal.mint.color(95));
                    fill_circle(pm, sx, sy, 3.2, pal.needle.opaque());
                    format!("t = {st:.2}s | {sf0:.1} Hz ({})", hz_to_note(sf0))
                } else {
                    let cur_hz = y_min + (1.0 - ((my - py0) / ph) as f64) * (y_max - y_min);
                    fmt_c_template(
                        desk_str(li, DS_CURSOR_HZ_FMT),
                        &[FmtArg::Float(t_h), FmtArg::Float(cur_hz), FmtArg::Str(&hz_to_note(cur_hz))],
                    )
                };
                let l2 = fmt_c_template(desk_str(li, DS_PLAY_FROM_FMT), &[FmtArg::Float(t_h)]);
                draw_tooltip(pm, pal, mx, my, px0, py0, px0 + pw, py0 + ph, &l1, &l2);
            }
        }
    }

    (px0, pw, t_max)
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
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.card_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    draw_studio_card(&mut pm, pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    let (px0, pw, tmax) = draw_pitch_timeline_into(
        &mut pm,
        0.0,
        0.0,
        wf,
        hf,
        res,
        lang,
        pal,
        play_pos_s,
        total_dur_s,
        playing,
        hover_xy,
        false,
    );
    (RenderedImage::from_pixmap(pm), px0, pw, tmax)
}

/// 5. Pitch Distribution Histogram (32 bins 60..320 Hz + Male/Female Gaussian reference curves).
#[allow(clippy::too_many_arguments)]
pub fn draw_pitch_histogram_into(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    hover_xy: Option<(f32, f32)>,
    export_mode: bool,
) {
    let li = lang_idx(lang);
    let ml = 54.0f32;
    let mr = 22.0f32;
    let mt = 30.0f32;
    let mb = 30.0f32;
    let px0 = x + ml;
    let py0 = y + mt;
    let pw = (w - ml - mr).max(40.0);
    let ph = (h - mt - mb).max(40.0);

    let title = ui_str(li, U_CHART_HIST);
    let p10_90 = format!("P10–P90: {:.0}–{:.0} Hz", res.f0_p10, res.f0_p90);
    let p10_w = measure_text_width(&p10_90, 10.5, false);
    let title_max = (w - 28.0 - p10_w - 12.0).max(80.0);
    let title_fs = if measure_text_width(title, 12.5, true) > title_max {
        if measure_text_width(title, 11.0, true) > title_max { 10.0 } else { 11.0 }
    } else {
        12.5
    };
    draw_text(pm, title, x + 14.0, y + 8.0, title_max, title_fs, true, pal.text, TextAlign::Left);
    draw_text(pm, &p10_90, x + 14.0, y + 9.0, w - 28.0, 10.5, false, pal.muted, TextAlign::Right);

    fill_round_rect(pm, px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    stroke_round_rect(pm, px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

    let f_lo = 60.0f64;
    let f_hi = 320.0f64;
    let x_of = |hz: f64| -> f32 {
        px0 + (((hz - f_lo) / (f_hi - f_lo)).clamp(0.0, 1.0) as f32) * pw
    };

    for hz in [80, 120, 160, 200, 240, 280, 320] {
        let gx = x_of(hz as f64);
        draw_line(pm, gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(110), 1.0);
        draw_text(pm, &format!("{hz}"), gx - 16.0, py0 + ph + 5.0, 32.0, 10.0, false, pal.muted, TextAlign::Center);
    }

    const N_BINS: usize = 32;
    let bin_w_hz = (f_hi - f_lo) / N_BINS as f64;
    let mut bins = [0usize; N_BINS];
    for &f in &res.modal_f0_values {
        if f >= f_lo && f <= f_hi {
            let bi = (((f - f_lo) / bin_w_hz) as usize).min(N_BINS - 1);
            bins[bi] += 1;
        }
    }
    let max_bin = bins.iter().copied().max().unwrap_or(1).max(1);
    let total_v = res.modal_f0_values.len().max(1);

    let hv_bin = if !export_mode {
        hover_xy.and_then(|(mx, my)| {
            if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
                Some((((mx - px0) / pw * N_BINS as f32) as usize).min(N_BINS - 1))
            } else {
                None
            }
        })
    } else {
        None
    };

    let bar_slot = pw / N_BINS as f32;
    for (b, &cnt) in bins.iter().enumerate() {
        if cnt == 0 {
            continue;
        }
        let center_hz = f_lo + (b as f64 + 0.5) * bin_w_hz;
        let base_col = pal.pitch_zone_color(center_hz);
        let is_hv = hv_bin == Some(b);
        let col = pal.chart_bg.blend(base_col, if is_hv { 0.88 } else { 0.56 });
        let bh = (cnt as f32 / max_bin as f32) * (ph * 0.85);
        let bx = px0 + b as f32 * bar_slot + 1.0;
        let bw = (bar_slot - 2.0).max(2.0);
        fill_round_rect(pm, bx, py0 + ph - 1.0 - bh, bw, bh, 3.0, col.opaque());
    }

    // Reference Gaussian curves (Male mu=120 sigma=18, Female mu=212 sigma=22)
    let draw_gauss = |pm: &mut Pixmap, mu: f64, sigma: f64, col: Rgb, label: &str| {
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
            pm.stroke_path(&path, &paint, &Stroke { width: 1.9, ..Stroke::default() }, Transform::identity(), None);
        }
        let lx = x_of(mu);
        draw_text(pm, label, lx - 55.0, py0 + 6.0, 110.0, 10.0, true, col, TextAlign::Center);
    };
    draw_gauss(pm, 120.0, 18.0, pal.male, ui_str(li, U_TYP_MALE));
    draw_gauss(pm, 212.0, 22.0, pal.female, ui_str(li, U_TYP_FEMALE));

    // Speaker median vertical marker
    if res.f0_median >= f_lo && res.f0_median <= f_hi {
        let mx = x_of(res.f0_median);
        draw_line(pm, mx, py0 + 2.0, mx, py0 + ph - 2.0, pal.needle.opaque(), 2.0);
    }

    if let (Some(b), Some((mx, my))) = (hv_bin, hover_xy) {
        let b0 = f_lo + b as f64 * bin_w_hz;
        let b1 = b0 + bin_w_hz;
        let cnt = bins[b];
        let pct = 100.0 * (cnt as f64) / (total_v as f64);
        let l1 = format!("{b0:.0}–{b1:.0} Hz ({})", hz_to_note(0.5 * (b0 + b1)));
        let l2 = fmt_c_template(
            desk_str(li, DS_HIST_FRAMES_FMT),
            &[FmtArg::Int(cnt as i64), FmtArg::Float(pct)],
        );
        draw_tooltip(pm, pal, mx, my, px0, py0, px0 + pw, py0 + ph, &l1, &l2);
    }
}

pub fn render_pitch_histogram(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.card_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    draw_studio_card(&mut pm, pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    draw_pitch_histogram_into(&mut pm, 0.0, 0.0, wf, hf, res, lang, pal, hover_xy, false);
    RenderedImage::from_pixmap(pm)
}

/// 6. Vowel Clarity Map (/i/ - /a/ - /u/ inverted F2 vs F1 scatter).
#[allow(clippy::too_many_arguments)]
pub fn draw_vowel_space_into(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    hover_xy: Option<(f32, f32)>,
    export_mode: bool,
) {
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
    let title_w = measure_text_width(title, 12.5, true);
    let wf_l = measure_text_width(lf, 10.0, true);
    let wm_l = measure_text_width(lm, 10.0, true);
    let leg_top_w = wf_l + 22.0 + wm_l + 14.0;
    let legend_in_header = title_w + leg_top_w + 36.0 <= w;

    if legend_in_header {
        let rx = x + w - 14.0;
        let mx_l = rx - wf_l - 22.0 - wm_l;
        let title_max = (mx_l - 18.0 - (x + 14.0)).max(80.0);
        draw_text(pm, title, x + 14.0, y + 9.0, title_max, 12.5, true, pal.text, TextAlign::Left);
        draw_text(pm, lf, rx - wf_l, y + 10.0, wf_l + 4.0, 10.0, true, pal.female, TextAlign::Left);
        fill_circle(pm, rx - wf_l - 7.0, y + 16.0, 3.5, pal.female.opaque());
        draw_text(pm, lm, mx_l, y + 10.0, wm_l + 4.0, 10.0, true, pal.male, TextAlign::Left);
        fill_circle(pm, mx_l - 7.0, y + 16.0, 3.5, pal.male.opaque());
    } else {
        draw_text(pm, title, x + 14.0, y + 9.0, (w - 28.0).max(80.0), 12.5, true, pal.text, TextAlign::Left);
    }

    fill_round_rect(pm, px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    stroke_round_rect(pm, px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

    // Inverted axes: X = F2 (2600 left -> 750 right), Y = F1 (200 top -> 950 bottom)
    let x_of = |f2: f64| -> f32 { px0 + (((2600.0 - f2) / (2600.0 - 750.0)).clamp(0.0, 1.0) as f32) * pw };
    let y_of = |f1: f64| -> f32 { py0 + (((f1 - 200.0) / (950.0 - 200.0)).clamp(0.0, 1.0) as f32) * ph };

    for f1 in [300, 500, 700, 900] {
        let gy = y_of(f1 as f64);
        draw_line(pm, px0 + 1.0, gy, px0 + pw - 1.0, gy, pal.grid.color(115), 1.0);
        draw_text(pm, &format!("{f1}"), x + 4.0, gy - 6.0, ml - 10.0, 10.0, false, pal.muted, TextAlign::Right);
    }
    for f2 in [2500, 2200, 1800, 1400, 1000] {
        let gx = x_of(f2 as f64);
        draw_line(pm, gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(115), 1.0);
        draw_text(pm, &format!("{f2}"), gx - 20.0, py0 + ph + 4.0, 40.0, 10.0, false, pal.muted, TextAlign::Center);
    }
    draw_text(pm, ui_str(li, U_F2_AXIS), px0, py0 + ph + 19.0, pw, 10.0, false, pal.muted, TextAlign::Center);

    // Reference vowel triangles
    let draw_tri = |pm: &mut Pixmap, pts: [(f64, f64); 3], col: Rgb| {
        let mut pb = PathBuilder::new();
        for (i, &(f2, f1)) in pts.iter().enumerate() {
            let px = x_of(f2);
            let py = y_of(f1);
            if i == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut fill = Paint { anti_alias: true, ..Paint::default() };
            fill.set_color(col.color(36));
            pm.fill_path(&path, &fill, FillRule::Winding, Transform::identity(), None);
            let mut stroke_p = Paint { anti_alias: true, ..Paint::default() };
            stroke_p.set_color(col.color(210));
            pm.stroke_path(&path, &stroke_p, &Stroke { width: 1.8, ..Stroke::default() }, Transform::identity(), None);
        }
    };
    draw_tri(pm, [(2250.0, 280.0), (1200.0, 680.0), (920.0, 310.0)], pal.male);
    draw_tri(pm, [(2600.0, 320.0), (1400.0, 800.0), (1020.0, 350.0)], pal.female);

    // Draw vowel scatter points BEFORE corner reference pills so /i/, /a/, /u/ remain crisp and legible
    for vp in &res.vowel_points {
        let cx = x_of(vp.f2);
        let cy = y_of(vp.f1);
        fill_circle(pm, cx, cy, 2.8, pal.mint.color(198));
    }

    // Corner micro-pills (/i/, /a/, /u/) drawn above scatter dots
    for (lbl, f2, f1) in [("/i/", 2540.0, 250.0), ("/a/", 1340.0, 845.0), ("/u/", 860.0, 310.0)] {
        let cx = x_of(f2).clamp(px0 + 16.0, px0 + pw - 16.0);
        let cy = y_of(f1).clamp(py0 + 10.0, py0 + ph - 12.0);
        draw_pill_badge(
            pm,
            cx - 14.0,
            cy - 8.0,
            lbl,
            9.5,
            pal.card_bg.color(225),
            Some(pal.grid.opaque()),
            pal.text,
            5.0,
            16.0,
        );
    }

    // Compact bottom-left legend pill when the title fills the top header
    if !legend_in_header {
        let leg_w = (wf_l.max(wm_l) + 24.0).min(pw - 16.0);
        let leg_h = 34.0f32;
        let lx = px0 + 8.0;
        let ly = py0 + ph - leg_h - 8.0;
        fill_round_rect(pm, lx, ly, leg_w, leg_h, 6.0, pal.card_bg.color(225));
        stroke_round_rect(pm, lx, ly, leg_w, leg_h, 6.0, pal.grid.opaque(), 1.0);
        fill_circle(pm, lx + 9.0, ly + 10.0, 3.2, pal.male.opaque());
        draw_text(pm, lm, lx + 17.0, ly + 4.0, (leg_w - 22.0).max(20.0), 9.5, true, pal.male, TextAlign::Left);
        fill_circle(pm, lx + 9.0, ly + 24.0, 3.2, pal.female.opaque());
        draw_text(pm, lf, lx + 17.0, ly + 18.0, (leg_w - 22.0).max(20.0), 9.5, true, pal.female, TextAlign::Left);
    }

    if res.vowel_points.is_empty() {
        let lbl = ui_str(li, U_NOT_MEASURED);
        let tw = measure_text_width(lbl, 11.0, true) + 20.0;
        draw_pill_badge(
            pm,
            px0 + (pw - tw) * 0.5,
            py0 + (ph - 24.0) * 0.5,
            lbl,
            11.0,
            pal.card_bg.opaque(),
            Some(pal.card_border.opaque()),
            pal.muted,
            10.0,
            24.0,
        );
        return;
    }

    // Open F1 centroid marker
    if res.f1_open_median > 0.0 && res.f2_median > 0.0 {
        let cx = x_of(res.f2_median);
        let cy = y_of(res.f1_open_median);
        fill_circle(pm, cx, cy, 9.5, pal.mint.color(85));
        fill_circle(pm, cx, cy, 4.8, pal.needle.opaque());
        stroke_circle(pm, cx, cy, 4.8, pal.mint.opaque(), 1.6);
        let lbl = fmt_c_template(desk_str(li, DS_OPEN_F1_FMT), &[FmtArg::Float(res.f1_open_median)]);
        let bw = measure_text_width(&lbl, 10.0, true) + 12.0;
        let bx = (cx - bw * 0.5).clamp(px0 + 4.0, (px0 + pw - bw - 4.0).max(px0 + 4.0));
        let by = (cy - 26.0).max(py0 + 4.0);
        draw_pill_badge(
            pm,
            bx,
            by,
            &lbl,
            10.0,
            pal.card_bg.color(235),
            Some(pal.mint.opaque()),
            pal.text,
            6.0,
            18.0,
        );
    }

    // Hover snap within 44px
    if !export_mode {
        if let Some((mx, my)) = hover_xy {
            if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
                let mut best: Option<(f32, f32, f64, f64)> = None;
                let mut best_d2 = 44.0f32 * 44.0f32;
                for vp in &res.vowel_points {
                    let sx = x_of(vp.f2);
                    let sy = y_of(vp.f1);
                    let d2 = (sx - mx).powi(2) + (sy - my).powi(2);
                    if d2 <= best_d2 {
                        best_d2 = d2;
                        best = Some((sx, sy, vp.f1, vp.f2));
                    }
                }
                let (cx, cy, f1, f2, cross_col) = if let Some((sx, sy, f1, f2)) = best {
                    fill_circle(pm, sx, sy, 6.5, pal.mint.color(110));
                    fill_circle(pm, sx, sy, 3.2, pal.needle.opaque());
                    (sx, sy, f1, f2, pal.mint)
                } else {
                    let cf2 = 2600.0 - ((mx - px0) / pw) as f64 * (2600.0 - 750.0);
                    let cf1 = 200.0 + ((my - py0) / ph) as f64 * (950.0 - 200.0);
                    (mx, my, cf1, cf2, pal.primary_bg)
                };
                draw_dashed_line(pm, cx, py0 + 1.0, cx, py0 + ph - 1.0, cross_col.color(160), 1.0, 3.0, 3.0);
                draw_dashed_line(pm, px0 + 1.0, cy, px0 + pw - 1.0, cy, cross_col.color(160), 1.0, 3.0, 3.0);
                let l1 = fmt_c_template(desk_str(li, DS_VOWEL_F1_FMT), &[FmtArg::Float(f1)]);
                let l2 = fmt_c_template(desk_str(li, DS_VOWEL_F2_FMT), &[FmtArg::Float(f2)]);
                draw_tooltip(pm, pal, cx, cy, px0, py0, px0 + pw, py0 + ph, &l1, &l2);
            }
        }
    }
}

pub fn render_vowel_space(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.card_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    draw_studio_card(&mut pm, pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    draw_vowel_space_into(&mut pm, 0.0, 0.0, wf, hf, res, lang, pal, hover_xy, false);
    RenderedImage::from_pixmap(pm)
}

/// 7. Resonance Frequencies (F1-F4) & Estimated Vocal Tract Length Ladder.
#[allow(clippy::too_many_arguments)]
pub fn draw_vtl_ladder_into(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    res: &VgaResult,
    lang: &str,
    pal: ThemePalette,
    hover_xy: Option<(f32, f32)>,
    export_mode: bool,
) {
    let li = lang_idx(lang);
    draw_text(pm, ui_str(li, U_CHART_RES), x + 14.0, y + 9.0, w - 28.0, 12.5, true, pal.text, TextAlign::Left);

    let ml = 48.0f32;
    let mr = 24.0f32;
    let tx0 = x + ml;
    let tw = (w - ml - mr).max(60.0);
    let track_top = y + 42.0;
    let vtl_h = 84.0f32;
    let track_area = (h - 52.0 - vtl_h).max(150.0);
    let row_h = track_area / 4.0;

    let rows: [(&str, f64, f64, f64, f64); 4] = [
        ("F1", 500.0, 620.0, 1000.0, res.f1_median),
        ("F2", 1420.0, 1720.0, 2600.0, res.f2_median),
        ("F3", 2480.0, 2900.0, 3500.0, res.f3_median),
        ("F4", 3480.0, 4050.0, 4700.0, res.f4_median),
    ];

    let mut hv_row: Option<usize> = None;
    if !export_mode {
        if let Some((mx, my)) = hover_xy {
            if mx >= x + 8.0 && mx <= x + w - 8.0 && my >= track_top && my < track_top + track_area {
                let ri = ((my - track_top) / row_h) as usize;
                if ri < 4 {
                    hv_row = Some(ri);
                }
            }
        }
    }

    for (i, &(lbl, m_norm, f_norm, max_hz, val)) in rows.iter().enumerate() {
        let ry = track_top + i as f32 * row_h;
        let cy = ry + row_h * 0.45;
        if hv_row == Some(i) {
            fill_round_rect(pm, x + 8.0, ry + 2.0, w - 16.0, row_h - 4.0, 5.0, pal.sec_bg.color(140));
        }
        draw_text(pm, lbl, x + 14.0, cy - 7.0, 30.0, 11.5, true, pal.text, TextAlign::Left);

        // Track rail
        fill_round_rect(pm, tx0, cy - 2.0, tw, 4.0, 2.0, pal.grid.opaque());
        let xm = tx0 + ((m_norm / max_hz) as f32).clamp(0.0, 1.0) * tw;
        let xf = tx0 + ((f_norm / max_hz) as f32).clamp(0.0, 1.0) * tw;

        // Norm span highlight
        fill_round_rect(pm, xm.min(xf), cy - 2.5, (xf - xm).abs().max(2.0), 5.0, 2.5, pal.primary_bg.color(70));
        fill_circle(pm, xm, cy, 4.5, pal.male.opaque());
        fill_circle(pm, xf, cy, 4.5, pal.female.opaque());

        draw_text(pm, &format!("M:{m_norm:.0}"), xm - 64.0, cy - 20.0, 62.0, 9.5, true, pal.male, TextAlign::Right);
        draw_text(pm, &format!("F:{f_norm:.0}"), xf + 4.0, cy - 20.0, 62.0, 9.5, true, pal.female, TextAlign::Left);

        if val > 0.0 {
            let xu = tx0 + ((val / max_hz) as f32).clamp(0.0, 1.0) * tw;
            fill_circle(pm, xu, cy, 9.0, pal.mint.color(85));
            fill_circle(pm, xu, cy, 5.0, pal.needle.opaque());
            stroke_circle(pm, xu, cy, 5.0, pal.mint.opaque(), 1.6);
            let you_s = format!("{}: {val:.0} Hz", ui_str(li, U_YOU_WORD));
            let yw = measure_text_width(&you_s, 10.0, true);
            let ux = (xu - yw * 0.5).clamp(tx0, (tx0 + tw - yw).max(tx0));
            draw_text(pm, &you_s, ux, cy + 9.0, yw + 4.0, 10.0, true, pal.mint, TextAlign::Left);
        }
    }

    // Bottom VTL Scale Bar (13.0 .. 19.0 cm)
    let vy = y + h - vtl_h + 6.0;
    draw_text(pm, ui_str(li, U_VTL_SUB), x + 14.0, vy, w - 28.0, 11.0, true, pal.text, TextAlign::Center);
    let bar_y = vy + 22.0;
    let bar_h = 14.0f32;
    let vx0 = tx0;
    let vw = tw;
    fill_round_rect(pm, vx0, bar_y, vw, bar_h, 7.0, pal.chart_bg.opaque());
    let x_vtl = |cm: f64| -> f32 { vx0 + (((cm - 13.0) / 6.0).clamp(0.0, 1.0) as f32) * vw };

    let fx0 = x_vtl(13.5);
    let fx1 = x_vtl(15.4);
    let nx1 = x_vtl(16.3);
    let mx1 = x_vtl(18.5);
    fill_rect(pm, fx0, bar_y + 1.0, (fx1 - fx0).max(1.0), bar_h - 2.0, pal.female.color(92));
    fill_rect(pm, fx1, bar_y + 1.0, (nx1 - fx1).max(1.0), bar_h - 2.0, pal.overlap.color(92));
    fill_rect(pm, nx1, bar_y + 1.0, (mx1 - nx1).max(1.0), bar_h - 2.0, pal.male.color(92));
    stroke_round_rect(pm, vx0, bar_y, vw, bar_h, 7.0, pal.grid.opaque(), 1.0);

    for cm_i in [135, 145, 155, 165, 175, 185] {
        let cm = cm_i as f64 / 10.0;
        let gx = x_vtl(cm);
        draw_text(pm, &format!("{cm:.1} cm"), gx - 24.0, bar_y + bar_h + 5.0, 48.0, 9.5, false, pal.muted, TextAlign::Center);
    }

    if res.vtl_cm > 0.0 {
        let xu = x_vtl(res.vtl_cm);
        fill_round_rect(pm, xu - 3.0, bar_y - 3.0, 6.0, bar_h + 6.0, 3.0, pal.needle.opaque());
        stroke_round_rect(pm, xu - 3.0, bar_y - 3.0, 6.0, bar_h + 6.0, 3.0, pal.mint.opaque(), 1.2);
        let lbl = format!("{:.2} cm", res.vtl_cm);
        let bw = measure_text_width(&lbl, 10.0, true) + 12.0;
        let bx = (xu - bw * 0.5).clamp(vx0, (vx0 + vw - bw).max(vx0));
        draw_pill_badge(
            pm,
            bx,
            bar_y + bar_h + 20.0,
            &lbl,
            10.0,
            pal.card_bg.opaque(),
            Some(pal.mint.opaque()),
            pal.mint,
            6.0,
            18.0,
        );
    }

    if let (Some(ri), Some((mx, my))) = (hv_row, hover_xy) {
        let (lbl, m_norm, f_norm, _, val) = rows[ri];
        let l1 = if val > 0.0 {
            format!("{lbl}: {val:.0} Hz")
        } else {
            format!("{lbl}: {}", ui_str(li, U_NOT_MEASURED))
        };
        let l2 = fmt_c_template(
            desk_str(li, DS_NORM_FM_FMT),
            &[FmtArg::Float(f_norm), FmtArg::Float(m_norm)],
        );
        draw_tooltip(pm, pal, mx, my, x, y, x + w, y + h, &l1, &l2);
    }
}

pub fn render_vtl_ladder(
    res: &VgaResult,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    hover_xy: Option<(f32, f32)>,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let mut pm = new_chart_pixmap(w, h, pal.card_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    draw_studio_card(&mut pm, pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    draw_vtl_ladder_into(&mut pm, 0.0, 0.0, wf, hf, res, lang, pal, hover_xy, false);
    RenderedImage::from_pixmap(pm)
}

/// 8. Dual Rolling 12-Second Live Monitor Charts (Top: Live F0 + Target Band; Bottom: Live % Female/Male).
pub fn render_live_charts(
    hist: &[LiveHistoryPoint],
    snap: &LiveSnapshot,
    identity: &str,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let li = lang_idx(lang);
    let mut pm = new_chart_pixmap(w, h, pal.card_bg);
    let wf = pm.width() as f32;
    let hf = pm.height() as f32;
    draw_studio_card(&mut pm, pal, 0.0, 0.0, wf, hf, 7.0, pal.card_bg, pal.card_border);

    let half_h = (hf - 16.0) * 0.5;
    let ml = 56.0f32;
    let mr = 18.0f32;
    let pw = (wf - ml - mr).max(40.0);

    let t_end = hist.last().map(|p| p.t).unwrap_or(snap.elapsed_s).max(12.0);
    let t_start = (t_end - 12.0).max(0.0);
    let x_of = |t: f64| -> f32 {
        ml + (((t - t_start) / (t_end - t_start).max(0.1)).clamp(0.0, 1.0) as f32) * pw
    };

    // --- TOP: Real-Time Pitch (60..340 Hz) ---
    let ty0 = 28.0f32;
    let th = (half_h - 32.0).max(56.0);
    draw_text(&mut pm, ui_str(li, U_CHART_LIVE_F0), 14.0, 7.0, wf * 0.55, 11.5, true, pal.text, TextAlign::Left);

    let f0_show = if snap.cur_f0 > 0.0 { snap.cur_f0 } else { snap.f0_median };
    if snap.voiced_count > 0 && snap.f0_median > 0.0 {
        let mut info = format!(
            "{}: {} | {}: {:.1} Hz",
            desk_str(li, DS_LIVE_NOW),
            if snap.cur_f0 > 0.0 {
                format!("{:.0} Hz ({})", snap.cur_f0, hz_to_note(snap.cur_f0))
            } else {
                "--".into()
            },
            desk_str(li, DS_LIVE_MED),
            snap.f0_median
        );
        if snap.vtl_cm > 0.0 {
            info.push_str(&format!(" | VTL: {:.1} cm", snap.vtl_cm));
        }
        draw_text(&mut pm, &info, 14.0, 8.0, wf - 28.0, 10.5, true, pal.mint, TextAlign::Right);
    }

    fill_round_rect(&mut pm, ml, ty0, pw, th, 5.0, pal.chart_bg.opaque());
    stroke_round_rect(&mut pm, ml, ty0, pw, th, 5.0, pal.grid.opaque(), 1.0);

    let y_f0 = |hz: f64| -> f32 { ty0 + (1.0 - ((hz - 60.0) / 280.0).clamp(0.0, 1.0) as f32) * th };

    let has_goal = matches!(identity, "female" | "male" | "nonbinary");
    let bg_a: u8 = if has_goal { 17 } else { 30 };
    fill_rect(&mut pm, ml + 1.0, y_f0(260.0), pw - 2.0, (y_f0(175.0) - y_f0(260.0)).max(1.0), pal.female.color(bg_a));
    fill_rect(&mut pm, ml + 1.0, y_f0(175.0), pw - 2.0, (y_f0(150.0) - y_f0(175.0)).max(1.0), pal.overlap.color(bg_a));
    fill_rect(&mut pm, ml + 1.0, y_f0(150.0), pw - 2.0, (y_f0(85.0) - y_f0(150.0)).max(1.0), pal.male.color(bg_a));

    // Active Voice Goal Target Band highlight
    if has_goal {
        let (tlo, thi, gcol, gname) = match identity {
            "female" => (VGA_LIVE_TARGET_FEMALE_LO, VGA_LIVE_TARGET_FEMALE_HI, pal.female, ui_str(li, U_FEMALE_W)),
            "male" => (VGA_LIVE_TARGET_MALE_LO, VGA_LIVE_TARGET_MALE_HI, pal.male, ui_str(li, U_MALE_W)),
            _ => (VGA_LIVE_TARGET_NB_LO, VGA_LIVE_TARGET_NB_HI, pal.nb_accent, ui_str(li, U_NEUTRAL_W)),
        };
        let in_band = f0_show >= tlo && f0_show <= thi;
        let bcol = if in_band { pal.green } else { gcol };
        let gy_top = y_f0(thi);
        let gy_bot = y_f0(tlo);
        fill_rect(&mut pm, ml + 1.0, gy_top, pw - 2.0, (gy_bot - gy_top).max(1.0), bcol.color(42));
        fill_rect(&mut pm, ml + 1.0, gy_top, 4.0, (gy_bot - gy_top).max(1.0), bcol.opaque());
        draw_dashed_line(&mut pm, ml + 1.0, gy_top, ml + pw - 1.0, gy_top, bcol.color(200), 1.2, 5.0, 4.0);
        draw_dashed_line(&mut pm, ml + 1.0, gy_bot, ml + pw - 1.0, gy_bot, bcol.color(200), 1.2, 5.0, 4.0);
        let mut badge = fmt_c_template(
            desk_str(li, DS_TARGET_BAND_FMT),
            &[FmtArg::Str(gname), FmtArg::Float(tlo), FmtArg::Float(thi)],
        );
        if in_band {
            badge.push_str(" ✓");
        }
        let bw = measure_text_width(&badge, 10.0, true) + 12.0;
        draw_pill_badge(
            &mut pm,
            (ml + pw - bw - 8.0).max(ml + 8.0),
            gy_top + 4.0,
            &badge,
            10.0,
            pal.card_bg.color(230),
            Some(bcol.opaque()),
            bcol,
            6.0,
            18.0,
        );
    }

    for hz in [80, 140, 200, 260, 320] {
        let gy = y_f0(hz as f64);
        draw_line(&mut pm, ml + 1.0, gy, ml + pw - 1.0, gy, pal.grid.color(120), 1.0);
        draw_text(&mut pm, &format!("{hz} Hz"), 4.0, gy - 6.0, ml - 10.0, 9.5, false, pal.muted, TextAlign::Right);
    }

    // RMS bars + live F0 trace
    for (k, pt) in hist.iter().enumerate() {
        if pt.t < t_start {
            continue;
        }
        let sx = x_of(pt.t);
        let rh = ((pt.rms * 3.5).clamp(0.0, 1.0) as f32) * (th * 0.25);
        if rh > 1.0 {
            draw_line(&mut pm, sx, ty0 + th - 1.0, sx, ty0 + th - 1.0 - rh, pal.mint.color(70), 2.0);
        }
        if pt.f0 > 0.0 {
            let cy = y_f0(pt.f0);
            let col = pal.pitch_zone_color(pt.f0);
            if k > 0 && hist[k - 1].t >= t_start && hist[k - 1].f0 > 0.0 && (pt.t - hist[k - 1].t) <= 0.35 && (pt.f0 - hist[k - 1].f0).abs() < 60.0 {
                draw_line(&mut pm, x_of(hist[k - 1].t), y_f0(hist[k - 1].f0), sx, cy, col.opaque(), 2.3);
            } else {
                fill_circle(&mut pm, sx, cy, 2.3, col.opaque());
            }
        }
    }

    // --- BOTTOM: Real-Time % Female vs. % Male ---
    let by0 = half_h + 30.0;
    let bh = (hf - by0 - 12.0).max(52.0);
    draw_text(&mut pm, ui_str(li, U_CHART_LIVE_PROB), 14.0, half_h + 10.0, wf - 28.0, 11.5, true, pal.text, TextAlign::Left);

    fill_round_rect(&mut pm, ml, by0, pw, bh, 5.0, pal.chart_bg.opaque());
    stroke_round_rect(&mut pm, ml, by0, pw, bh, 5.0, pal.grid.opaque(), 1.0);

    let y_p = |pct: f64| -> f32 { by0 + (1.0 - (pct / 100.0).clamp(0.0, 1.0) as f32) * bh };
    fill_rect(&mut pm, ml + 1.0, by0 + 1.0, pw - 2.0, (y_p(50.0) - by0 - 1.0).max(1.0), pal.female.color(20));
    fill_rect(&mut pm, ml + 1.0, y_p(50.0), pw - 2.0, (by0 + bh - y_p(50.0) - 1.0).max(1.0), pal.male.color(20));

    if has_goal {
        let (plo, phi, gcol) = match identity {
            "female" => (65.0, 100.0, pal.female),
            "male" => (0.0, 35.0, pal.male),
            _ => (38.0, 62.0, pal.nb_accent),
        };
        fill_rect(&mut pm, ml + 1.0, y_p(phi), pw - 2.0, (y_p(plo) - y_p(phi)).max(1.0), gcol.color(24));
    }

    for (pct, lbl, dashed) in [
        (100.0, "100% F", false),
        (75.0, "75% F", false),
        (50.0, "50%", true),
        (25.0, "75% M", false),
        (0.0, "100% M", false),
    ] {
        let gy = y_p(pct);
        if dashed {
            draw_dashed_line(&mut pm, ml + 1.0, gy, ml + pw - 1.0, gy, pal.muted.color(140), 1.1, 4.0, 4.0);
        } else {
            draw_line(&mut pm, ml + 1.0, gy, ml + pw - 1.0, gy, pal.grid.color(115), 1.0);
        }
        draw_text(&mut pm, lbl, 4.0, gy - 6.0, ml - 10.0, 9.0, false, pal.muted, TextAlign::Right);
    }

    for (k, pt) in hist.iter().enumerate() {
        if pt.t < t_start {
            continue;
        }
        let sx = x_of(pt.t);
        if pt.inst_pct >= 0.0 {
            fill_circle(&mut pm, sx, y_p(pt.inst_pct), 2.3, pal.mint.color(140));
        }
        let col = if pt.f_pct >= 60.0 {
            pal.female
        } else if pt.f_pct <= 40.0 {
            pal.male
        } else {
            pal.purple_txt
        };
        if k > 0 && hist[k - 1].t >= t_start && (pt.t - hist[k - 1].t) <= 0.35 {
            draw_line(&mut pm, x_of(hist[k - 1].t), y_p(hist[k - 1].f_pct), sx, y_p(pt.f_pct), col.opaque(), 2.3);
        }
    }

    RenderedImage::from_pixmap(pm)
}
