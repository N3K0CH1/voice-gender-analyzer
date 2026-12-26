//! Interactive waveform playback scrubber (cached base + lightweight playhead/hover overlay).

use vga_core::VgaResult;
use crate::palette::{Canvas, Rgb, ThemePalette};
use crate::text::{draw_text_c, measure_text_width, TextAlign};
use super::{clamp_scale, new_scaled_pixmap, RenderedImage};

#[derive(Clone)]
pub struct WaveformScrubberBase {
    pub log_w: f32,
    pub log_h: f32,
    pub scale: f32,
    pub dark: bool,
    pub pal: ThemePalette,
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
        pal,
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
    let pal = base.pal;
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

    let unplayed_blend = if pal.high_contrast { 0.72 } else { 0.36 };
    for &(bx, bh, u_mid, base_col) in &base.bars {
        let played = show_playhead && u_mid <= frac;
        let col = if played {
            base_col
        } else {
            pal.chart_bg.blend(base_col, unplayed_blend)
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
