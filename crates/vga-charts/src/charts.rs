//! All interactive Studio acoustic charts, waveform scrubber, animated welcome wave stage,
//! and live monitor real-time plots — featuring HiDPI physical scaling, batched contour paths,
//! and cached base pixmaps for sub-millisecond hover & playhead overlays.

use std::f32::consts::PI;

use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke};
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
            let mp = if res.male_pct.is_finite() { res.male_pct } else { 50.0 };
            let fp = if res.female_pct.is_finite() { res.female_pct } else { 50.0 };
            if mp >= 55.0 {
                1
            } else if fp >= 55.0 {
                0
            } else {
                2
            }
        }
    }
}

#[inline]
fn clamp_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(0.5, 3.0)
    } else {
        1.0
    }
}

fn new_scaled_pixmap(log_w: u32, log_h: u32, scale: f32, bg: Rgb) -> (Pixmap, f32, f32, f32) {
    let lw = log_w.clamp(16, 4096);
    let lh = log_h.clamp(16, 4096);
    let max_dim = lw.max(lh) as f32;
    let min_dim = lw.min(lh) as f32;
    let s = clamp_scale(scale)
        .min(8192.0 / max_dim)
        .max(16.0 / min_dim);
    let pw = (lw as f32 * s).round().clamp(16.0, 8192.0) as u32;
    let ph = (lh as f32 * s).round().clamp(16.0, 8192.0) as u32;
    let mut pm = Pixmap::new(pw, ph).expect("pixmap alloc");
    pm.fill(bg.opaque());
    (pm, lw as f32, lh as f32, s)
}

#[inline]
fn fin_hover(hover_xy: Option<(f32, f32)>) -> Option<(f32, f32)> {
    hover_xy.filter(|(mx, my)| mx.is_finite() && my.is_finite())
}

/// 1. Animated Welcome Studio Wave Stage (36 Hann-enveloped bars + 3 overlapping AA sine waves).
pub fn render_welcome_wave_scaled(w: u32, h: u32, scale: f32, dark: bool, phase: f64) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.chart_bg);
    let mut c = Canvas::new(&mut pm, s);
    let ph = if phase.is_finite() { phase as f32 } else { 0.0 };
    let cy = hf * 0.5;

    let n_bars = 36usize;
    let pad_x = 14.0f32;
    let span = (wf - pad_x * 2.0).max(16.0);
    let step = span / (n_bars as f32);
    let bar_w = (step * 0.48).clamp(2.5, 8.0);
    for i in 0..n_bars {
        let u = (i as f32 + 0.5) / (n_bars as f32);
        let env = (PI * u).sin().powf(1.2);
        let mod1 = 0.55 + 0.45 * ((u * 7.5 + ph * 1.1).sin() * 0.6 + (u * 13.0 - ph * 0.8).cos() * 0.4);
        let bh = (hf * 0.72 * env * mod1).clamp(4.0, (hf - 12.0).max(4.0));
        let base_col = if u < 0.40 {
            pal.female
        } else if u < 0.65 {
            pal.mint
        } else {
            pal.male
        };
        let col = pal.chart_bg.blend(base_col, if dark { 0.36 } else { 0.38 });
        let bx = pad_x + i as f32 * step + (step - bar_w) * 0.5;
        c.fill_round_rect(bx, cy - bh * 0.5, bar_w, bh, bar_w * 0.5, col.opaque());
    }

    let waves: [(f32, f32, f32, Rgb, u8); 3] = [
        (2.2, 1.0, 0.28, pal.female, 220),
        (3.1, -1.4, 0.20, pal.mint, 210),
        (1.7, 0.7, 0.24, pal.male, 220),
    ];
    let steps = (wf as usize).clamp(48, 400);
    let xf = c.xform();
    for (freq, spd, amp, col, alpha) in waves {
        let mut pb = PathBuilder::new();
        for st in 0..=steps {
            let u = st as f32 / steps as f32;
            let env = (PI * u).sin().powf(0.85);
            let y = cy + (u * 2.0 * PI * freq + ph * spd).sin() * (hf * amp * env);
            let x = pad_x + u * span;
            if st == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(path) = pb.finish() {
            let mut glow = Paint { anti_alias: true, ..Paint::default() };
            glow.set_color(col.color(50));
            c.pm.stroke_path(
                &path,
                &glow,
                &Stroke { width: 5.5, ..Stroke::default() },
                xf,
                None,
            );
            let mut line = Paint { anti_alias: true, ..Paint::default() };
            line.set_color(col.color(alpha));
            c.pm.stroke_path(
                &path,
                &line,
                &Stroke { width: 2.1, ..Stroke::default() },
                xf,
                None,
            );
        }
    }

    c.stroke_round_rect(0.0, 0.0, wf, hf, 8.0, pal.sum_border.opaque(), 1.2);
    RenderedImage::from_pixmap(pm)
}

pub fn render_welcome_wave(w: u32, h: u32, dark: bool, phase: f64) -> RenderedImage {
    render_welcome_wave_scaled(w, h, 1.0, dark, phase)
}

/// Cached waveform scrubber bars (avoids rescanning `pitch_curve` on every playhead/hover frame).
#[derive(Clone)]
pub struct WaveformScrubberBase {
    pub log_w: f32,
    pub log_h: f32,
    pub scale: f32,
    pub dark: bool,
    pub total_dur_s: f64,
    bars: Vec<(f32, f32, f32, Rgb)>, // (bx, bh, u_mid, base_col)
    bar_w: f32,
    pad: f32,
    sw: f32,
}

pub fn render_waveform_scrubber_base(
    res: &VgaResult,
    w: u32,
    h: u32,
    scale: f32,
    dark: bool,
    total_dur_s: f64,
) -> WaveformScrubberBase {
    let pal = ThemePalette::for_mode(dark);
    let s = clamp_scale(scale);
    let wf = w.clamp(16, 4096) as f32;
    let hf = h.clamp(16, 4096) as f32;
    let pad = 6.0f32;
    let sw = (wf - pad * 2.0).max(16.0);
    let n_bars = ((sw / 5.0) as usize).clamp(16, 120);
    let step = sw / n_bars as f32;
    let bar_w = (step * 0.52).clamp(2.0, 3.6);
    let n_pts = res.pitch_curve.len();
    let max_rms = res
        .pitch_curve
        .iter()
        .map(|p| if p.rms.is_finite() { p.rms } else { 0.0 })
        .fold(0.01f64, f64::max);

    let mut bars = Vec::with_capacity(n_bars);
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
                if pt.rms.is_finite() && pt.rms > b_rms {
                    b_rms = pt.rms;
                }
                if pt.f0.is_finite() && pt.f0 > 0.0 {
                    f0_sum += pt.f0;
                    f0_cnt += 1;
                }
            }
        }
        let norm = (b_rms / max_rms).clamp(0.0, 1.0) as f32;
        let bh = (3.0 + norm * (hf - 8.0).clamp(4.0, 20.0)).min((hf - 4.0).max(3.0));
        let base_col = if f0_cnt > 0 {
            pal.pitch_zone_color(f0_sum / f0_cnt as f64)
        } else {
            pal.mint
        };
        let bx = pad + b as f32 * step + (step - bar_w) * 0.5;
        let u_mid = (b as f32 + 0.5) / n_bars as f32;
        bars.push((bx, bh, u_mid, base_col));
    }

    WaveformScrubberBase {
        log_w: wf,
        log_h: hf,
        scale: s,
        dark,
        total_dur_s: if total_dur_s.is_finite() { total_dur_s.max(0.0) } else { 0.0 },
        bars,
        bar_w,
        pad,
        sw,
    }
}

pub fn composite_waveform_scrubber_overlay(
    base: &WaveformScrubberBase,
    res: &VgaResult,
    play_pos_s: f64,
    playing: bool,
    hover_x: Option<f32>,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(base.dark);
    let (mut pm, wf, hf, s) =
        new_scaled_pixmap(base.log_w as u32, base.log_h as u32, base.scale, pal.chart_bg);
    let mut c = Canvas::new(&mut pm, s);
    let cy = hf * 0.5;
    let pos = if play_pos_s.is_finite() { play_pos_s.max(0.0) } else { 0.0 };
    let frac = if base.total_dur_s > 0.01 {
        (pos / base.total_dur_s).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let show_playhead = playing || pos > 0.001;

    for &(bx, bh, u_mid, base_col) in &base.bars {
        let played = show_playhead && u_mid <= frac;
        let col = if played {
            base_col
        } else {
            pal.chart_bg.blend(base_col, 0.36)
        };
        c.fill_round_rect(bx, cy - bh * 0.5, base.bar_w, bh, base.bar_w * 0.5, col.opaque());
    }

    // Only show playhead thumb once playing or seeked past 0.0s (matches v1.5.4 visual parity)
    if show_playhead {
        let px = base.pad + frac * base.sw;
        c.fill_round_rect(px - 2.0, 2.0, 4.0, (hf - 4.0).max(4.0), 2.0, pal.needle.opaque());
        c.stroke_round_rect(px - 2.0, 2.0, 4.0, (hf - 4.0).max(4.0), 2.0, pal.mint.opaque(), 1.0);
    }

    if let Some(hx) = hover_x.filter(|x| x.is_finite()) {
        if hx >= base.pad && hx <= base.pad + base.sw && base.total_dur_s > 0.01 {
            c.draw_line(hx, 1.0, hx, hf - 1.0, pal.primary_bg.opaque(), 1.4);
            let t_h = ((hx - base.pad) / base.sw) as f64 * base.total_dur_s;
            let mut near_f0 = -1.0f64;
            let mut best_dt = 0.08f64;
            for pt in &res.pitch_curve {
                if !pt.t.is_finite() || !pt.f0.is_finite() {
                    continue;
                }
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
            c.fill_round_rect(bx, 2.0, tw, 15.0, 4.0, pal.card_bg.color(235));
            c.stroke_round_rect(bx, 2.0, tw, 15.0, 4.0, pal.primary_bg.opaque(), 1.0);
            draw_text_c(&mut c, &lbl, bx + 5.0, 3.0, tw - 6.0, 9.5, true, pal.text, TextAlign::Left);
        }
    }

    RenderedImage::from_pixmap(pm)
}

/// 2. Mini Interactive Waveform Transport Scrubber (one-shot convenience wrapper).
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
    let base = render_waveform_scrubber_base(res, w, h, 1.0, dark, total_dur_s);
    composite_waveform_scrubber_overlay(&base, res, play_pos_s, play_pos_s > 0.001, hover_x)
}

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
    let li = lang_idx(lang);
    let mode = effective_profile_mode(res, identity);
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.card_bg);
    let mut c = Canvas::new(&mut pm, s);

    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 7.0, pal.card_bg, pal.card_border);
    }
    c.draw_radial_glow(wf * 0.25, hf * 0.25, wf * 0.5, pal.female_glow, 18);
    c.draw_radial_glow(wf * 0.78, hf * 0.78, wf * 0.5, pal.male_glow, 18);

    let title = ui_str(li, U_RADAR_TITLE);
    let sub = match mode {
        0 => ui_str(li, U_RADAR_SUB_F),
        1 => ui_str(li, U_RADAR_SUB_M),
        _ => ui_str(li, U_RADAR_SUB_NB),
    };
    draw_text_c(&mut c, title, 8.0, 8.0, wf - 16.0, 13.0, true, pal.text, TextAlign::Center);
    draw_text_c(&mut c, sub, 8.0, 25.0, wf - 16.0, 10.5, false, pal.muted, TextAlign::Center);

    // Extra 4px downward shift & smaller max radius so top label ("Pitch F0 98%") clears vertex cleanly
    let cx = wf * 0.5;
    let cy = 54.0 + (hf - 68.0) * 0.53;
    let rad = ((wf - 138.0) * 0.5).min((hf - 104.0) * 0.47).clamp(36.0, 102.0);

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
            if k == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            paint.set_color(if ring == 4 { pal.muted.color(110) } else { pal.grid.opaque() });
            let lw = if ring == 2 { 1.3 } else { 1.0 };
            c.pm.stroke_path(&path, &paint, &Stroke { width: lw, ..Stroke::default() }, xf, None);
        }
    }
    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        c.draw_line(
            cx,
            cy,
            cx + rad * ang.cos(),
            cy + rad * ang.sin(),
            pal.grid.color(180),
            1.0,
        );
    }

    RadarBase {
        pixmap: pm,
        log_w: wf,
        log_h: hf,
        scale: s,
        cx,
        cy,
        rad,
        vals,
        disp_pct,
        poly_col,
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
    let pal = base.pal;
    let li = lang_idx(lang);
    let hover = fin_hover(hover_xy);
    let at = if anim_t.is_finite() {
        anim_t.clamp(0.05, 1.0)
    } else {
        1.0
    };

    let hovered = hover.and_then(|(mx, my)| {
        let dx = mx - base.cx;
        let dy = my - base.cy;
        if dx.hypot(dy) <= base.rad + 36.0 {
            let mut a = dy.atan2(dx) + PI * 0.5;
            if a < 0.0 {
                a += 2.0 * PI;
            }
            Some((((a / (2.0 * PI)) * 5.0 + 0.5).floor() as usize) % 5)
        } else {
            None
        }
    });

    // Filled polygon + dual-pass haloed stroke (animated smoothly with `anim_t`)
    let mut pb = PathBuilder::new();
    let mut pts = [(0.0f32, 0.0f32); 5];
    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        let r_eff = base.rad * (base.vals[k] * at).max(0.04);
        let px = base.cx + r_eff * ang.cos();
        let py = base.cy + r_eff * ang.sin();
        pts[k] = (px, py);
        if k == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.close();
    let xf = c.xform();
    if let Some(path) = pb.finish() {
        let mut fill = Paint { anti_alias: true, ..Paint::default() };
        fill.set_color(base.poly_col.color(72));
        c.pm.fill_path(&path, &fill, FillRule::Winding, xf, None);

        let mut halo = Paint { anti_alias: true, ..Paint::default() };
        halo.set_color(base.poly_col.color(56));
        c.pm.stroke_path(&path, &halo, &Stroke { width: 5.0, ..Stroke::default() }, xf, None);

        let mut line = Paint { anti_alias: true, ..Paint::default() };
        line.set_color(base.poly_col.color(250));
        c.pm.stroke_path(&path, &line, &Stroke { width: 2.2, ..Stroke::default() }, xf, None);
    }

    for k in 0..5 {
        let (px, py) = pts[k];
        let is_hv = hovered == Some(k);
        if is_hv {
            c.fill_circle(px, py, 7.5, pal.mint.color(90));
        }
        c.fill_circle(px, py, 4.2, if is_hv { pal.mint.opaque() } else { base.poly_col.opaque() });
        c.fill_circle(px, py, 2.2, pal.needle.opaque());

        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        let ax_name = ui_str(li, U_AX_PITCH + k);
        let pct_s = match base.disp_pct[k] {
            Some(p) => format!("{p}%"),
            None => "--".to_string(),
        };
        let lbl_col = if is_hv { pal.mint } else { pal.text };
        let pct_col = if is_hv { pal.mint } else { pal.muted };

        match k {
            0 => {
                let txt = format!("{ax_name} {pct_s}");
                // Clean 25px clearance above top vertex dot (fixes Pitch F0 overlap)
                draw_text_c(
                    &mut c,
                    &txt,
                    4.0,
                    base.cy - base.rad - 25.0,
                    base.log_w - 8.0,
                    11.0,
                    true,
                    lbl_col,
                    TextAlign::Center,
                );
            }
            1 | 2 => {
                let lx = base.cx + (base.rad + 11.0) * ang.cos();
                let ly = base.cy + (base.rad + 11.0) * ang.sin() - 12.0;
                let max_lw = (base.log_w - lx - 4.0).max(40.0);
                draw_text_c(&mut c, ax_name, lx, ly, max_lw, 10.5, is_hv, lbl_col, TextAlign::Left);
                draw_text_c(&mut c, &pct_s, lx, ly + 13.0, max_lw, 10.5, true, pct_col, TextAlign::Left);
            }
            _ => {
                let rx = base.cx + (base.rad + 11.0) * ang.cos();
                let ly = base.cy + (base.rad + 11.0) * ang.sin() - 12.0;
                let max_lw = (rx - 4.0).max(40.0);
                draw_text_c(&mut c, ax_name, 4.0, ly, max_lw, 10.5, is_hv, lbl_col, TextAlign::Right);
                draw_text_c(&mut c, &pct_s, 4.0, ly + 13.0, max_lw, 10.5, true, pct_col, TextAlign::Right);
            }
        }
    }

    if let (Some(k), Some((mx, my))) = (hovered, hover) {
        let pt = build_pillar_text(res, k, lang, "combined");
        let l1 = match base.disp_pct[k] {
            Some(p) => format!("{}: {}% · {}", pt.short_name, p, pt.status),
            None => format!("{}: -- · {}", pt.short_name, pt.status),
        };
        draw_tooltip_c(&mut c, pal, mx, my, 0.0, 0.0, base.log_w, base.log_h, &l1, &pt.measured_summary);
    }

    (RenderedImage::from_pixmap(pm), hovered)
}

/// 3. 5-Axis Voice Profile Radar Chart (into an arbitrary sub-rect for Report Card export).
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
    let mut c = Canvas::new(pm, 1.0);
    let li = lang_idx(lang);
    let mode = effective_profile_mode(res, identity);
    let title = ui_str(li, U_RADAR_TITLE);
    let sub = match mode {
        0 => ui_str(li, U_RADAR_SUB_F),
        1 => ui_str(li, U_RADAR_SUB_M),
        _ => ui_str(li, U_RADAR_SUB_NB),
    };

    draw_text_c(&mut c, title, x + 8.0, y + 8.0, w - 16.0, 13.0, true, pal.text, TextAlign::Center);
    draw_text_c(&mut c, sub, x + 8.0, y + 25.0, w - 16.0, 10.5, false, pal.muted, TextAlign::Center);

    let cx = x + w * 0.5;
    let cy = y + 54.0 + (h - 68.0) * 0.53;
    let rad = ((w - 138.0) * 0.5).min((h - 104.0) * 0.47).clamp(36.0, 102.0);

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
            if k == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            paint.set_color(if ring == 4 { pal.muted.color(110) } else { pal.grid.opaque() });
            let lw = if ring == 2 { 1.3 } else { 1.0 };
            c.pm.stroke_path(&path, &paint, &Stroke { width: lw, ..Stroke::default() }, xf, None);
        }
    }

    for k in 0..5 {
        let ang = -PI * 0.5 + (k as f32) * (2.0 * PI / 5.0);
        c.draw_line(
            cx,
            cy,
            cx + rad * ang.cos(),
            cy + rad * ang.sin(),
            pal.grid.color(180),
            1.0,
        );
    }

    let hover = if export_mode { None } else { fin_hover(hover_xy) };
    let hovered = hover.and_then(|(mx, my)| {
        let dx = mx - cx;
        let dy = my - cy;
        if dx.hypot(dy) <= rad + 36.0 {
            let mut a = dy.atan2(dx) + PI * 0.5;
            if a < 0.0 {
                a += 2.0 * PI;
            }
            Some((((a / (2.0 * PI)) * 5.0 + 0.5).floor() as usize) % 5)
        } else {
            None
        }
    });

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
        c.pm.fill_path(&path, &fill, FillRule::Winding, xf, None);

        let mut halo = Paint { anti_alias: true, ..Paint::default() };
        halo.set_color(poly_col.color(56));
        c.pm.stroke_path(&path, &halo, &Stroke { width: 5.0, ..Stroke::default() }, xf, None);

        let mut line = Paint { anti_alias: true, ..Paint::default() };
        line.set_color(poly_col.color(250));
        c.pm.stroke_path(&path, &line, &Stroke { width: 2.2, ..Stroke::default() }, xf, None);
    }

    for k in 0..5 {
        let (px, py) = pts[k];
        let is_hv = hovered == Some(k);
        if is_hv {
            c.fill_circle(px, py, 7.5, pal.mint.color(90));
        }
        c.fill_circle(px, py, 4.2, if is_hv { pal.mint.opaque() } else { poly_col.opaque() });
        c.fill_circle(px, py, 2.2, pal.needle.opaque());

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
                draw_text_c(&mut c, &txt, x + 4.0, cy - rad - 25.0, w - 8.0, 11.0, true, lbl_col, TextAlign::Center);
            }
            1 | 2 => {
                let lx = cx + (rad + 11.0) * ang.cos();
                let ly = cy + (rad + 11.0) * ang.sin() - 12.0;
                let max_lw = (x + w - lx - 4.0).max(40.0);
                draw_text_c(&mut c, ax_name, lx, ly, max_lw, 10.5, is_hv, lbl_col, TextAlign::Left);
                draw_text_c(&mut c, &pct_s, lx, ly + 13.0, max_lw, 10.5, true, pct_col, TextAlign::Left);
            }
            _ => {
                let rx = cx + (rad + 11.0) * ang.cos();
                let ly = cy + (rad + 11.0) * ang.sin() - 12.0;
                let max_lw = (rx - x - 4.0).max(40.0);
                draw_text_c(&mut c, ax_name, x + 4.0, ly, max_lw, 10.5, is_hv, lbl_col, TextAlign::Right);
                draw_text_c(&mut c, &pct_s, x + 4.0, ly + 13.0, max_lw, 10.5, true, pct_col, TextAlign::Right);
            }
        }
    }

    if let (Some(k), Some((mx, my))) = (hovered, hover) {
        let pt = build_pillar_text(res, k, lang, "combined");
        let l1 = match disp_pct[k] {
            Some(p) => format!("{}: {}% · {}", pt.short_name, p, pt.status),
            None => format!("{}: -- · {}", pt.short_name, pt.status),
        };
        draw_tooltip_c(&mut c, pal, mx, my, x, y, x + w, y + h, &l1, &pt.measured_summary);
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
    let base = render_radar_base(res, identity, lang, dark, w, h, 1.0, true);
    composite_radar_overlay(&base, res, lang, hover_xy, 1.0)
}

/// Cached Pitch Timeline static base (grid + bands + loudness silhouette + batched 3-zone contour + median).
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
    let title_min_w = measure_text_width(title_s, 11.0, true);
    let show_hint = !export_mode && (w - 38.0 - hint_w) >= title_min_w.max(130.0);
    let title_max = if show_hint {
        (w - 38.0 - hint_w).max(110.0)
    } else {
        (w - 28.0).max(80.0)
    };
    let title_sz = if measure_text_width(title_s, 12.5, true) > title_max {
        11.0
    } else {
        12.5
    };
    draw_text_c(c, title_s, x + 14.0, y + 9.0, title_max, title_sz, true, pal.text, TextAlign::Left);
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
        draw_text_c(
            c,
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
        c.draw_line(gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(100), 1.0);
        draw_text_c(
            c,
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

    // Speech Loudness Silhouette (batched into 1 path!)
    let max_rms = res
        .pitch_curve
        .iter()
        .map(|p| if p.rms.is_finite() { p.rms } else { 0.0 })
        .fold(0.01f64, f64::max);
    let sil_h = ph * 0.21;
    let sil_col = pal.chart_bg.blend(pal.mint, 0.34).opaque();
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
        let cy = y_of(p.f0);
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
                pb_zone[zi].move_to(x_of(pts[k - 1].t), y_of(pts[k - 1].f0));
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

    // Translucent backing pills behind reference band labels (drawn AFTER contour so text is always legible!)
    let pill_bg = pal.chart_bg.color(if pal.dark { 205 } else { 222 });
    draw_pill_badge_c(
        c,
        px0 + 6.0,
        yf_hi + 3.0,
        ui_str(li, U_BAND_F),
        9.5,
        pill_bg,
        Some(pal.female.color(80)),
        pal.female,
        6.0,
        15.0,
    );
    let nb_txt = ui_str(li, U_BAND_N);
    let nb_w = measure_text_width(nb_txt, 9.5, true) + 12.0;
    draw_pill_badge_c(
        c,
        (px0 + pw - nb_w - 6.0).max(px0 + 6.0),
        yn_hi + 1.0,
        nb_txt,
        9.5,
        pill_bg,
        Some(pal.overlap.color(80)),
        pal.overlap,
        6.0,
        15.0,
    );
    draw_pill_badge_c(
        c,
        px0 + 6.0,
        (ym_lo - 18.0).max(py0 + 4.0),
        ui_str(li, U_BAND_M),
        9.5,
        pill_bg,
        Some(pal.male.color(80)),
        pal.male,
        6.0,
        15.0,
    );

    // Median dashed line + pill (avoid overlapping right-aligned Neutral band pill)
    if res.f0_median.is_finite() && res.f0_median > 40.0 {
        let my = y_of(res.f0_median);
        c.draw_dashed_line(px0 + 1.0, my, px0 + pw - 1.0, my, pal.text.color(180), 1.2, 5.0, 4.0);
        let note = hz_to_note(res.f0_median);
        let lbl = format!("{}: {:.1} Hz ({note})", ui_str(li, U_YOUR_MEDIAN), res.f0_median);
        let bw = measure_text_width(&lbl, 10.0, true) + 14.0;
        let bx = (px0 + pw - bw - 8.0).max(px0 + 4.0);
        let nb_y0 = yn_hi + 1.0;
        let nb_y1 = nb_y0 + 15.0;
        let mut by = (my - 22.0).clamp(py0 + 4.0, py0 + ph - 22.0);
        if by < nb_y1 + 2.0 && by + 18.0 > nb_y0 - 2.0 {
            let below = my + 4.0;
            if below + 18.0 <= py0 + ph - 4.0 && below >= nb_y1 + 2.0 {
                by = below;
            } else {
                by = (nb_y0 - 20.0).max(py0 + 4.0);
            }
        }
        draw_pill_badge_c(
            c,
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

        let mut ph_f0 = -1.0f64;
        let mut best_dt = 0.05f64;
        for pt in pts {
            if !pt.t.is_finite() || !pt.f0.is_finite() {
                continue;
            }
            let dt = (pt.t - pos).abs();
            if dt < best_dt && pt.f0 > 0.0 {
                best_dt = dt;
                ph_f0 = pt.f0;
            }
        }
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
        let tw = measure_text_width(&tag, 10.0, true) + 14.0;
        let tx = (plx - tw * 0.5).clamp(px0 + 4.0, (px0 + pw - tw - 4.0).max(px0 + 4.0));
        draw_pill_badge_c(
            c,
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

    if let Some((mx, my)) = fin_hover(hover_xy) {
        if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
            let t_h = ((mx - px0) / pw) as f64 * t_max;
            c.draw_dashed_line(mx, py0 + 1.0, mx, py0 + ph - 1.0, pal.primary_bg.opaque(), 1.2, 4.0, 3.0);
            let mut snap_pt: Option<(f64, f64)> = None;
            let mut best_dt = 0.065f64;
            for pt in pts {
                if !pt.t.is_finite() || !pt.f0.is_finite() {
                    continue;
                }
                let dt = (pt.t - t_h).abs();
                if dt < best_dt && pt.f0 > 0.0 {
                    best_dt = dt;
                    snap_pt = Some((pt.t, pt.f0));
                }
            }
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
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.card_bg);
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

/// 4. Interactive Pitch Timeline Chart (sub-rect helper for Report Card).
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
    let mut c = Canvas::new(pm, 1.0);
    let (px0, py0, pw, ph, t_max) =
        draw_pitch_timeline_static(&mut c, x, y, w, h, res, lang, pal, total_dur_s, export_mode);
    if !export_mode {
        draw_pitch_timeline_dynamic(
            &mut c,
            px0,
            py0,
            pw,
            ph,
            t_max,
            res,
            lang,
            pal,
            play_pos_s,
            playing,
            hover_xy,
        );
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
    let base = render_pitch_timeline_base(res, lang, dark, w, h, 1.0, total_dur_s, true);
    let img = composite_pitch_timeline_overlay(&base, res, lang, play_pos_s, playing, hover_xy);
    (img, base.px0, base.pw, base.t_max)
}

/// Cached Pitch Distribution Histogram base.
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
    let mt = 30.0f32;
    let mb = 30.0f32;
    let px0 = x + ml;
    let py0 = y + mt;
    let pw = (w - ml - mr).max(40.0);
    let ph = (h - mt - mb).max(40.0);

    let title = ui_str(li, U_CHART_HIST);
    let p10 = if res.f0_p10.is_finite() { res.f0_p10 } else { 0.0 };
    let p90 = if res.f0_p90.is_finite() { res.f0_p90 } else { 0.0 };
    let p10_90 = format!("P10–P90: {p10:.0}–{p90:.0} Hz");
    let p10_w = measure_text_width(&p10_90, 10.5, false);
    let title_max = (w - 28.0 - p10_w - 12.0).max(80.0);
    let title_fs = if measure_text_width(title, 12.5, true) > title_max {
        if measure_text_width(title, 11.0, true) > title_max { 10.0 } else { 11.0 }
    } else {
        12.5
    };
    draw_text_c(c, title, x + 14.0, y + 8.0, title_max, title_fs, true, pal.text, TextAlign::Left);
    draw_text_c(c, &p10_90, x + 14.0, y + 9.0, (w - 28.0).max(40.0), 10.5, false, pal.muted, TextAlign::Right);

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
        draw_text_c(c, &format!("{hz}"), gx - 16.0, py0 + ph + 5.0, 32.0, 10.0, false, pal.muted, TextAlign::Center);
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

    let bar_slot = pw / N_BINS as f32;
    for (b, &cnt) in bins.iter().enumerate() {
        if cnt == 0 {
            continue;
        }
        let center_hz = f_lo + (b as f64 + 0.5) * bin_w_hz;
        let col = pal.chart_bg.blend(pal.pitch_zone_color(center_hz), 0.56);
        let bh = (cnt as f32 / max_bin as f32) * (ph * 0.85);
        let bx = px0 + b as f32 * bar_slot + 1.0;
        let bw = (bar_slot - 2.0).max(2.0);
        c.fill_round_rect(bx, py0 + ph - 1.0 - bh, bw, bh, 3.0, col.opaque());
    }

    let xf = c.xform();
    let draw_gauss = |c: &mut Canvas<'_>, mu: f64, sigma: f64, col: Rgb, label: &str| {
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
        let lx = x_of(mu);
        draw_text_c(c, label, lx - 55.0, py0 + 6.0, 110.0, 10.0, true, col, TextAlign::Center);
    };
    draw_gauss(c, 120.0, 18.0, pal.male, ui_str(li, U_TYP_MALE));
    draw_gauss(c, 212.0, 22.0, pal.female, ui_str(li, U_TYP_FEMALE));

    if res.f0_median.is_finite() && res.f0_median >= f_lo && res.f0_median <= f_hi {
        let mx = x_of(res.f0_median);
        c.draw_line(mx, py0 + 2.0, mx, py0 + ph - 2.0, pal.needle.opaque(), 2.0);
    }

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
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.card_bg);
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
                let center_hz = f_lo + (b as f64 + 0.5) * bin_w_hz;
                let col = base.pal.chart_bg.blend(base.pal.pitch_zone_color(center_hz), 0.90);
                let bar_slot = base.pw / N_BINS as f32;
                let bh = (cnt as f32 / base.max_bin as f32) * (base.ph * 0.85);
                let bx = base.px0 + b as f32 * bar_slot + 1.0;
                let bw = (bar_slot - 2.0).max(2.0);
                c.fill_round_rect(bx, base.py0 + base.ph - 1.0 - bh, bw, bh, 3.0, col.opaque());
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

/// 5. Pitch Distribution Histogram (sub-rect helper for Report Card).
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
    let mut c = Canvas::new(pm, 1.0);
    let (px0, py0, pw, ph, bins, max_bin, total_v) =
        draw_pitch_histogram_static(&mut c, x, y, w, h, res, lang, pal);
    if !export_mode {
        if let Some((mx, my)) = fin_hover(hover_xy) {
            if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
                let li = lang_idx(lang);
                let bin_w_hz = (320.0 - 60.0) / 32.0;
                let b = (((mx - px0) / pw * 32.0) as usize).min(31);
                let cnt = bins[b];
                if cnt > 0 {
                    let center_hz = 60.0 + (b as f64 + 0.5) * bin_w_hz;
                    let col = pal.chart_bg.blend(pal.pitch_zone_color(center_hz), 0.90);
                    let bar_slot = pw / 32.0;
                    let bh = (cnt as f32 / max_bin as f32) * (ph * 0.85);
                    c.fill_round_rect(px0 + b as f32 * bar_slot + 1.0, py0 + ph - 1.0 - bh, (bar_slot - 2.0).max(2.0), bh, 3.0, col.opaque());
                }
                let b0 = 60.0 + b as f64 * bin_w_hz;
                let b1 = b0 + bin_w_hz;
                let pct = 100.0 * (cnt as f64) / (total_v as f64);
                let l1 = format!("{b0:.0}–{b1:.0} Hz ({})", hz_to_note(0.5 * (b0 + b1)));
                let l2 = fmt_c_template(
                    desk_str(li, DS_HIST_FRAMES_FMT),
                    &[FmtArg::Int(cnt as i64), FmtArg::Float(pct)],
                );
                draw_tooltip_c(&mut c, pal, mx, my, px0, py0, px0 + pw, py0 + ph, &l1, &l2);
            }
        }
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
    let base = render_pitch_histogram_base(res, lang, dark, w, h, 1.0, true);
    composite_pitch_histogram_overlay(&base, lang, hover_xy)
}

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
    let title_w = measure_text_width(title, 12.5, true);
    let wf_l = measure_text_width(lf, 10.0, true);
    let wm_l = measure_text_width(lm, 10.0, true);
    let leg_top_w = wf_l + 22.0 + wm_l + 14.0;
    let legend_in_header = title_w + leg_top_w + 36.0 <= w;

    if legend_in_header {
        let rx = x + w - 14.0;
        let mx_l = rx - wf_l - 22.0 - wm_l;
        let title_max = (mx_l - 18.0 - (x + 14.0)).max(80.0);
        draw_text_c(c, title, x + 14.0, y + 9.0, title_max, 12.5, true, pal.text, TextAlign::Left);
        draw_text_c(c, lf, rx - wf_l, y + 10.0, wf_l + 4.0, 10.0, true, pal.female, TextAlign::Left);
        c.fill_circle(rx - wf_l - 7.0, y + 16.0, 3.5, pal.female.opaque());
        draw_text_c(c, lm, mx_l, y + 10.0, wm_l + 4.0, 10.0, true, pal.male, TextAlign::Left);
        c.fill_circle(mx_l - 7.0, y + 16.0, 3.5, pal.male.opaque());
    } else {
        draw_text_c(c, title, x + 14.0, y + 9.0, (w - 28.0).max(80.0), 12.5, true, pal.text, TextAlign::Left);
    }

    c.fill_round_rect(px0, py0, pw, ph, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(px0, py0, pw, ph, 5.0, pal.grid.opaque(), 1.0);

    let x_of = |f2: f64| -> f32 { px0 + (((2600.0 - f2) / (2600.0 - 750.0)).clamp(0.0, 1.0) as f32) * pw };
    let y_of = |f1: f64| -> f32 { py0 + (((f1 - 200.0) / (950.0 - 200.0)).clamp(0.0, 1.0) as f32) * ph };

    for f1 in [300, 500, 700, 900] {
        let gy = y_of(f1 as f64);
        c.draw_line(px0 + 1.0, gy, px0 + pw - 1.0, gy, pal.grid.color(115), 1.0);
        draw_text_c(c, &format!("{f1}"), x + 4.0, gy - 6.0, ml - 10.0, 10.0, false, pal.muted, TextAlign::Right);
    }
    for f2 in [2500, 2200, 1800, 1400, 1000] {
        let gx = x_of(f2 as f64);
        c.draw_line(gx, py0 + 1.0, gx, py0 + ph - 1.0, pal.grid.color(115), 1.0);
        draw_text_c(c, &format!("{f2}"), gx - 20.0, py0 + ph + 4.0, 40.0, 10.0, false, pal.muted, TextAlign::Center);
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
        c.fill_circle(x_of(vp.f2), y_of(vp.f1), 2.8, pal.mint.color(198));
    }

    for (lbl, f2, f1) in [("/i/", 2540.0, 250.0), ("/a/", 1340.0, 845.0), ("/u/", 860.0, 310.0)] {
        let cx = x_of(f2).clamp(px0 + 16.0, px0 + pw - 16.0);
        let cy = y_of(f1).clamp(py0 + 10.0, py0 + ph - 12.0);
        draw_pill_badge_c(
            c,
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

    if !legend_in_header {
        let leg_w = (wf_l.max(wm_l) + 24.0).min(pw - 16.0);
        let leg_h = 34.0f32;
        let lx = px0 + 8.0;
        let ly = py0 + ph - leg_h - 8.0;
        c.fill_round_rect(lx, ly, leg_w, leg_h, 6.0, pal.card_bg.color(225));
        c.stroke_round_rect(lx, ly, leg_w, leg_h, 6.0, pal.grid.opaque(), 1.0);
        c.fill_circle(lx + 9.0, ly + 10.0, 3.2, pal.male.opaque());
        draw_text_c(c, lm, lx + 17.0, ly + 4.0, (leg_w - 22.0).max(20.0), 9.5, true, pal.male, TextAlign::Left);
        c.fill_circle(lx + 9.0, ly + 24.0, 3.2, pal.female.opaque());
        draw_text_c(c, lf, lx + 17.0, ly + 18.0, (leg_w - 22.0).max(20.0), 9.5, true, pal.female, TextAlign::Left);
    }

    if res.vowel_points.is_empty() {
        let lbl = ui_str(li, U_NOT_MEASURED);
        let tw = measure_text_width(lbl, 11.0, true) + 20.0;
        draw_pill_badge_c(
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
        let bw = measure_text_width(&lbl, 10.0, true) + 12.0;
        let bx = (cx - bw * 0.5).clamp(px0 + 4.0, (px0 + pw - bw - 4.0).max(px0 + 4.0));
        let by = (cy - 26.0).max(py0 + 4.0);
        draw_pill_badge_c(
            c,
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
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.card_bg);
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

/// 6. Vowel Clarity Map (sub-rect helper for Report Card).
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
    let mut c = Canvas::new(pm, 1.0);
    let (px0, py0, pw, ph) = draw_vowel_space_static(&mut c, x, y, w, h, res, lang, pal);
    if !export_mode && !res.vowel_points.is_empty() {
        if let Some((mx, my)) = fin_hover(hover_xy) {
            if mx >= px0 && mx <= px0 + pw && my >= py0 && my <= py0 + ph {
                let li = lang_idx(lang);
                let x_of = |f2: f64| -> f32 { px0 + (((2600.0 - f2) / (2600.0 - 750.0)).clamp(0.0, 1.0) as f32) * pw };
                let y_of = |f1: f64| -> f32 { py0 + (((f1 - 200.0) / (950.0 - 200.0)).clamp(0.0, 1.0) as f32) * ph };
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
                    c.fill_circle(sx, sy, 6.5, pal.mint.color(110));
                    c.fill_circle(sx, sy, 3.2, pal.needle.opaque());
                    (sx, sy, f1, f2, pal.mint)
                } else {
                    let cf2 = 2600.0 - ((mx - px0) / pw) as f64 * (2600.0 - 750.0);
                    let cf1 = 200.0 + ((my - py0) / ph) as f64 * (950.0 - 200.0);
                    (mx, my, cf1, cf2, pal.primary_bg)
                };
                c.draw_dashed_line(cx, py0 + 1.0, cx, py0 + ph - 1.0, cross_col.color(160), 1.0, 3.0, 3.0);
                c.draw_dashed_line(px0 + 1.0, cy, px0 + pw - 1.0, cy, cross_col.color(160), 1.0, 3.0, 3.0);
                let l1 = fmt_c_template(desk_str(li, DS_VOWEL_F1_FMT), &[FmtArg::Float(f1)]);
                let l2 = fmt_c_template(desk_str(li, DS_VOWEL_F2_FMT), &[FmtArg::Float(f2)]);
                draw_tooltip_c(&mut c, pal, cx, cy, px0, py0, px0 + pw, py0 + ph, &l1, &l2);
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
    let base = render_vowel_space_base(res, lang, dark, w, h, 1.0, true);
    composite_vowel_space_overlay(&base, res, lang, hover_xy)
}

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
    // Keep VTL bottom zone >= 82px so the bottom value pill stays inside the card
    let vtl_h = (h * 0.28).clamp(82.0, 92.0);
    let track_top = y + 40.0;
    let track_area = (h - 46.0 - vtl_h).max(80.0);
    let row_h = track_area / 4.0;
    (vtl_h, track_top, track_area, row_h)
}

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
    hv_row: Option<usize>,
) -> (f32, f32, f32) {
    let li = lang_idx(lang);
    draw_text_c(c, ui_str(li, U_CHART_RES), x + 14.0, y + 9.0, (w - 28.0).max(40.0), 12.5, true, pal.text, TextAlign::Left);

    let ml = 48.0f32;
    let mr = 24.0f32;
    let tx0 = x + ml;
    let tw = (w - ml - mr).max(60.0);
    let (vtl_h, track_top, track_area, row_h) = vtl_ladder_layout(y, h);

    let rows: [(&str, f64, f64, f64, f64); 4] = [
        ("F1", 500.0, 620.0, 1000.0, res.f1_median),
        ("F2", 1420.0, 1720.0, 2600.0, res.f2_median),
        ("F3", 2480.0, 2900.0, 3500.0, res.f3_median),
        ("F4", 3480.0, 4050.0, 4700.0, res.f4_median),
    ];

    for (i, &(lbl, m_norm, f_norm, max_hz, val)) in rows.iter().enumerate() {
        let ry = track_top + i as f32 * row_h;
        let cy = ry + row_h * 0.45;
        if hv_row == Some(i) {
            c.fill_round_rect(x + 8.0, ry + 2.0, (w - 16.0).max(20.0), (row_h - 4.0).max(8.0), 5.0, pal.sec_bg.color(140));
        }
        draw_text_c(c, lbl, x + 14.0, cy - 7.0, 30.0, 11.5, true, pal.text, TextAlign::Left);

        c.fill_round_rect(tx0, cy - 2.0, tw, 4.0, 2.0, pal.grid.opaque());
        let xm = tx0 + ((m_norm / max_hz) as f32).clamp(0.0, 1.0) * tw;
        let xf = tx0 + ((f_norm / max_hz) as f32).clamp(0.0, 1.0) * tw;

        c.fill_round_rect(xm.min(xf), cy - 2.5, (xf - xm).abs().max(2.0), 5.0, 2.5, pal.primary_bg.color(70));
        c.fill_circle(xm, cy, 4.5, pal.male.opaque());
        c.fill_circle(xf, cy, 4.5, pal.female.opaque());

        draw_text_c(c, &format!("M:{m_norm:.0}"), xm - 64.0, cy - 20.0, 62.0, 9.5, true, pal.male, TextAlign::Right);
        draw_text_c(c, &format!("F:{f_norm:.0}"), xf + 4.0, cy - 20.0, 62.0, 9.5, true, pal.female, TextAlign::Left);

        if val.is_finite() && val > 0.0 {
            let xu = tx0 + ((val / max_hz) as f32).clamp(0.0, 1.0) * tw;
            c.fill_circle(xu, cy, 9.0, pal.mint.color(85));
            c.fill_circle(xu, cy, 5.0, pal.needle.opaque());
            c.stroke_circle(xu, cy, 5.0, pal.mint.opaque(), 1.6);
            let you_s = format!("{}: {val:.0} Hz", ui_str(li, U_YOU_WORD));
            let yw = measure_text_width(&you_s, 10.0, true);
            let ux = (xu - yw * 0.5).clamp(tx0, (tx0 + tw - yw).max(tx0));
            draw_text_c(c, &you_s, ux, cy + 9.0, yw + 4.0, 10.0, true, pal.mint, TextAlign::Left);
        }
    }

    let vy = y + h - vtl_h + 6.0;
    draw_text_c(c, ui_str(li, U_VTL_SUB), x + 14.0, vy, (w - 28.0).max(40.0), 11.0, true, pal.text, TextAlign::Center);
    let bar_y = vy + 21.0;
    let bar_h = 14.0f32;
    let vx0 = tx0;
    let vw = tw;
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

    for cm_i in [135, 145, 155, 165, 175, 185] {
        let cm = cm_i as f64 / 10.0;
        let gx = x_vtl(cm);
        draw_text_c(c, &format!("{cm:.1} cm"), gx - 24.0, bar_y + bar_h + 4.0, 48.0, 9.5, false, pal.muted, TextAlign::Center);
    }

    if res.vtl_cm.is_finite() && res.vtl_cm > 0.0 {
        let xu = x_vtl(res.vtl_cm);
        c.fill_round_rect(xu - 3.0, bar_y - 3.0, 6.0, bar_h + 6.0, 3.0, pal.needle.opaque());
        c.stroke_round_rect(xu - 3.0, bar_y - 3.0, 6.0, bar_h + 6.0, 3.0, pal.mint.opaque(), 1.2);
        let lbl = format!("{:.2} cm", res.vtl_cm);
        let bw = measure_text_width(&lbl, 10.0, true) + 12.0;
        let bx = (xu - bw * 0.5).clamp(vx0, (vx0 + vw - bw).max(vx0));
        draw_pill_badge_c(
            c,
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
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.card_bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 6.0, pal.card_bg, pal.card_border);
    }
    let (track_top, track_area, row_h) =
        draw_vtl_ladder_core(&mut c, 0.0, 0.0, wf, hf, res, lang, pal, None);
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
                let rows: [(&str, f64, f64, f64); 4] = [
                    ("F1", 500.0, 620.0, res.f1_median),
                    ("F2", 1420.0, 1720.0, res.f2_median),
                    ("F3", 2480.0, 2900.0, res.f3_median),
                    ("F4", 3480.0, 4050.0, res.f4_median),
                ];
                let (lbl, m_norm, f_norm, val) = rows[ri];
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

/// 7. Resonance Frequencies (F1-F4) & Estimated Vocal Tract Length Ladder (Report Card helper).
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
    let mut c = Canvas::new(pm, 1.0);
    let (_vtl_h, track_top, track_area, row_h) = vtl_ladder_layout(y, h);
    let hover = if export_mode { None } else { fin_hover(hover_xy) };
    let hv_row = hover.and_then(|(mx, my)| {
        if mx >= x + 8.0 && mx <= x + w - 8.0 && my >= track_top && my < track_top + track_area {
            let ri = ((my - track_top) / row_h) as usize;
            if ri < 4 { Some(ri) } else { None }
        } else {
            None
        }
    });
    let _ = draw_vtl_ladder_core(&mut c, x, y, w, h, res, lang, pal, hv_row);
    if let (Some(ri), Some((mx, my))) = (hv_row, hover) {
        let rows: [(&str, f64, f64, f64); 4] = [
            ("F1", 500.0, 620.0, res.f1_median),
            ("F2", 1420.0, 1720.0, res.f2_median),
            ("F3", 2480.0, 2900.0, res.f3_median),
            ("F4", 3480.0, 4050.0, res.f4_median),
        ];
        let (lbl, m_norm, f_norm, val) = rows[ri];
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
        draw_tooltip_c(&mut c, pal, mx, my, x, y, x + w, y + h, &l1, &l2);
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
    let base = render_vtl_ladder_base(res, lang, dark, w, h, 1.0, true);
    composite_vtl_ladder_overlay(&base, res, lang, hover_xy)
}

/// 8. Dual Rolling 12-Second Live Monitor Charts (Top: Live F0 + Target Band; Bottom: Live % Female/Male).
#[allow(clippy::too_many_arguments)]
pub fn render_live_charts_scaled(
    hist: &[LiveHistoryPoint],
    snap: &LiveSnapshot,
    identity: &str,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
    scale: f32,
    draw_card_frame: bool,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let li = lang_idx(lang);
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.card_bg);
    let mut c = Canvas::new(&mut pm, s);
    if draw_card_frame {
        c.draw_studio_card(pal, 0.0, 0.0, wf, hf, 7.0, pal.card_bg, pal.card_border);
    }

    let half_h = (hf - 16.0) * 0.5;
    let ml = 56.0f32;
    let mr = 18.0f32;
    let pw = (wf - ml - mr).max(40.0);

    let last_t = hist
        .iter()
        .rev()
        .find_map(|p| if p.t.is_finite() { Some(p.t) } else { None })
        .unwrap_or(if snap.elapsed_s.is_finite() { snap.elapsed_s } else { 0.0 });
    let t_end = last_t.max(12.0);
    let t_start = (t_end - 12.0).max(0.0);
    let x_of = |t: f64| -> f32 {
        ml + (((t - t_start) / (t_end - t_start).max(0.1)).clamp(0.0, 1.0) as f32) * pw
    };

    // --- TOP: Real-Time Pitch (60..340 Hz) ---
    let ty0 = 28.0f32;
    let th = (half_h - 32.0).max(56.0);
    let cur_f0 = if snap.cur_f0.is_finite() { snap.cur_f0 } else { 0.0 };
    let med_f0 = if snap.f0_median.is_finite() { snap.f0_median } else { 0.0 };
    let f0_show = if cur_f0 > 0.0 { cur_f0 } else { med_f0 };
    let title_live = ui_str(li, U_CHART_LIVE_F0);
    let mut info = String::new();
    let mut info_sz = 10.5f32;
    if snap.voiced_count > 0 && med_f0 > 0.0 {
        let now_part = if cur_f0 > 0.0 {
            format!("{cur_f0:.0} Hz ({})", hz_to_note(cur_f0))
        } else {
            "--".into()
        };
        let base_info = format!(
            "{}: {now_part} | {}: {:.1} Hz",
            desk_str(li, DS_LIVE_NOW),
            desk_str(li, DS_LIVE_MED),
            med_f0
        );
        let full_info = if snap.vtl_cm.is_finite() && snap.vtl_cm > 0.0 {
            format!("{base_info} | VTL: {:.1} cm", snap.vtl_cm)
        } else {
            base_info.clone()
        };
        let t_min = measure_text_width(title_live, 10.0, true).min(wf * 0.55);
        if measure_text_width(&full_info, 10.5, true) + t_min + 36.0 <= wf {
            info = full_info;
        } else if measure_text_width(&base_info, 10.0, true) + t_min + 36.0 <= wf {
            info = base_info;
            info_sz = 10.0;
        } else {
            info = format!("{now_part} · {med_f0:.0} Hz");
            info_sz = 9.5;
        }
    }
    let info_w = if info.is_empty() {
        0.0
    } else {
        measure_text_width(&info, info_sz, true)
    };
    let title_max = if info_w > 0.0 {
        (wf - 36.0 - info_w).max(90.0)
    } else {
        (wf - 28.0).max(90.0)
    };
    let title_sz = if measure_text_width(title_live, 11.5, true) > title_max {
        10.0
    } else {
        11.5
    };
    draw_text_c(&mut c, title_live, 14.0, 7.0, title_max, title_sz, true, pal.text, TextAlign::Left);
    if !info.is_empty() {
        draw_text_c(
            &mut c,
            &info,
            wf - 14.0 - info_w - 2.0,
            8.0,
            info_w + 2.0,
            info_sz,
            true,
            pal.mint,
            TextAlign::Right,
        );
    }

    c.fill_round_rect(ml, ty0, pw, th, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(ml, ty0, pw, th, 5.0, pal.grid.opaque(), 1.0);

    let y_f0 = |hz: f64| -> f32 { ty0 + (1.0 - ((hz - 60.0) / 280.0).clamp(0.0, 1.0) as f32) * th };

    let has_goal = matches!(identity, "female" | "male" | "nonbinary");
    let bg_a: u8 = if has_goal { 18 } else { 30 };
    let yf_hi = y_f0(260.0);
    let yf_lo = y_f0(175.0);
    let yn_hi = y_f0(175.0);
    let yn_lo = y_f0(150.0);
    let ym_hi = y_f0(150.0);
    let ym_lo = y_f0(85.0);
    c.fill_rect(ml + 1.0, yf_hi, pw - 2.0, (yf_lo - yf_hi).max(1.0), pal.female.color(bg_a));
    c.fill_rect(ml + 1.0, yn_hi, pw - 2.0, (yn_lo - yn_hi).max(1.0), pal.overlap.color(bg_a));
    c.fill_rect(ml + 1.0, ym_hi, pw - 2.0, (ym_lo - ym_hi).max(1.0), pal.male.color(bg_a));

    // Keep subtle non-target reference band micro-labels visible even when a Voice Goal is set!
    let ref_alpha: u8 = if has_goal { 135 } else { 220 };
    draw_text_scaled(c.pm, c.scale, ui_str(li, U_BAND_F), ml + 7.0, yf_hi + 3.0, 220.0, 9.0, true, pal.female, ref_alpha, TextAlign::Left, false);
    draw_text_scaled(c.pm, c.scale, ui_str(li, U_BAND_N), ml + 7.0, yn_hi + 1.0, 220.0, 8.8, true, pal.overlap, ref_alpha, TextAlign::Left, false);
    draw_text_scaled(c.pm, c.scale, ui_str(li, U_BAND_M), ml + 7.0, (ym_lo - 14.0).max(ty0 + 2.0), 220.0, 9.0, true, pal.male, ref_alpha, TextAlign::Left, false);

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
        c.fill_rect(ml + 1.0, gy_top, pw - 2.0, (gy_bot - gy_top).max(1.0), bcol.color(42));
        c.fill_rect(ml + 1.0, gy_top, 4.0, (gy_bot - gy_top).max(1.0), bcol.opaque());
        c.draw_dashed_line(ml + 1.0, gy_top, ml + pw - 1.0, gy_top, bcol.color(200), 1.2, 5.0, 4.0);
        c.draw_dashed_line(ml + 1.0, gy_bot, ml + pw - 1.0, gy_bot, bcol.color(200), 1.2, 5.0, 4.0);
        let mut badge = fmt_c_template(
            desk_str(li, DS_TARGET_BAND_FMT),
            &[FmtArg::Str(gname), FmtArg::Float(tlo), FmtArg::Float(thi)],
        );
        if in_band {
            badge.push_str(" ✓");
        }
        let bw = measure_text_width(&badge, 10.0, true) + 12.0;
        draw_pill_badge_c(
            &mut c,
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
        c.draw_line(ml + 1.0, gy, ml + pw - 1.0, gy, pal.grid.color(120), 1.0);
        draw_text_c(&mut c, &format!("{hz} Hz"), 4.0, gy - 6.0, ml - 10.0, 9.5, false, pal.muted, TextAlign::Right);
    }

    for (k, pt) in hist.iter().enumerate() {
        if !pt.t.is_finite() || pt.t < t_start {
            continue;
        }
        let sx = x_of(pt.t);
        if pt.rms.is_finite() {
            let rh = ((pt.rms * 3.5).clamp(0.0, 1.0) as f32) * (th * 0.25);
            if rh > 1.0 {
                c.draw_line(sx, ty0 + th - 1.0, sx, ty0 + th - 1.0 - rh, pal.mint.color(70), 2.0);
            }
        }
        if pt.f0.is_finite() && pt.f0 > 0.0 {
            let cy = y_f0(pt.f0);
            let col = pal.pitch_zone_color(pt.f0);
            if k > 0
                && hist[k - 1].t.is_finite()
                && hist[k - 1].f0.is_finite()
                && hist[k - 1].t >= t_start
                && hist[k - 1].f0 > 0.0
                && (pt.t - hist[k - 1].t) <= 0.35
                && (pt.f0 - hist[k - 1].f0).abs() < 60.0
            {
                c.draw_line(x_of(hist[k - 1].t), y_f0(hist[k - 1].f0), sx, cy, col.opaque(), 2.3);
            } else {
                c.fill_circle(sx, cy, 2.3, col.opaque());
            }
        }
    }

    // --- BOTTOM: Real-Time % Female vs. % Male ---
    let by0 = half_h + 30.0;
    let bh = (hf - by0 - 12.0).max(52.0);
    draw_text_c(&mut c, ui_str(li, U_CHART_LIVE_PROB), 14.0, half_h + 10.0, (wf - 28.0).max(40.0), 11.5, true, pal.text, TextAlign::Left);

    c.fill_round_rect(ml, by0, pw, bh, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(ml, by0, pw, bh, 5.0, pal.grid.opaque(), 1.0);

    let y_p = |pct: f64| -> f32 { by0 + (1.0 - (pct / 100.0).clamp(0.0, 1.0) as f32) * bh };
    c.fill_rect(ml + 1.0, by0 + 1.0, pw - 2.0, (y_p(50.0) - by0 - 1.0).max(1.0), pal.female.color(20));
    c.fill_rect(ml + 1.0, y_p(50.0), pw - 2.0, (by0 + bh - y_p(50.0) - 1.0).max(1.0), pal.male.color(20));

    if has_goal {
        let (plo, phi, gcol) = match identity {
            "female" => (65.0, 100.0, pal.female),
            "male" => (0.0, 35.0, pal.male),
            _ => (38.0, 62.0, pal.nb_accent),
        };
        c.fill_rect(ml + 1.0, y_p(phi), pw - 2.0, (y_p(plo) - y_p(phi)).max(1.0), gcol.color(24));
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
            c.draw_dashed_line(ml + 1.0, gy, ml + pw - 1.0, gy, pal.muted.color(140), 1.1, 4.0, 4.0);
        } else {
            c.draw_line(ml + 1.0, gy, ml + pw - 1.0, gy, pal.grid.color(115), 1.0);
        }
        draw_text_c(&mut c, lbl, 4.0, gy - 6.0, ml - 10.0, 9.0, false, pal.muted, TextAlign::Right);
    }

    for (k, pt) in hist.iter().enumerate() {
        if !pt.t.is_finite() || pt.t < t_start {
            continue;
        }
        let sx = x_of(pt.t);
        if pt.inst_pct.is_finite() && pt.inst_pct >= 0.0 {
            c.fill_circle(sx, y_p(pt.inst_pct), 2.3, pal.mint.color(140));
        }
        if !pt.f_pct.is_finite() {
            continue;
        }
        let col = if pt.f_pct >= 60.0 {
            pal.female
        } else if pt.f_pct <= 40.0 {
            pal.male
        } else {
            pal.purple_txt
        };
        if k > 0
            && hist[k - 1].t.is_finite()
            && hist[k - 1].f_pct.is_finite()
            && hist[k - 1].t >= t_start
            && (pt.t - hist[k - 1].t) <= 0.35
        {
            c.draw_line(x_of(hist[k - 1].t), y_p(hist[k - 1].f_pct), sx, y_p(pt.f_pct), col.opaque(), 2.3);
        }
    }

    RenderedImage::from_pixmap(pm)
}

pub fn render_live_charts(
    hist: &[LiveHistoryPoint],
    snap: &LiveSnapshot,
    identity: &str,
    lang: &str,
    dark: bool,
    w: u32,
    h: u32,
) -> RenderedImage {
    render_live_charts_scaled(hist, snap, identity, lang, dark, w, h, 1.0, true)
}
