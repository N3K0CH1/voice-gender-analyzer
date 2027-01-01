//! High-DPI studio acoustic charts split by chart family, with cached static bases + fast overlays.

mod live;
mod pitch_histogram;
mod pitch_timeline;
mod radar;
mod scrubber;
mod vowel_space;
mod vtl_ladder;
mod welcome;

use tiny_skia::Pixmap;
use vga_core::{CoachingGoal, VgaResult};

use crate::palette::Rgb;

pub use live::{render_live_charts, render_live_charts_scaled};
pub use pitch_histogram::{
    composite_pitch_histogram_overlay, draw_pitch_histogram_into, render_pitch_histogram,
    render_pitch_histogram_base, PitchHistogramBase,
};
pub use pitch_timeline::{
    composite_pitch_timeline_overlay, draw_pitch_timeline_into, render_pitch_timeline,
    render_pitch_timeline_base, PitchTimelineBase,
};
pub use radar::{
    composite_radar_overlay, draw_radar_into, render_radar, render_radar_base, RadarBase,
};
pub use scrubber::{
    composite_waveform_scrubber_overlay, render_waveform_scrubber, render_waveform_scrubber_base,
    WaveformScrubberBase,
};
pub use vowel_space::{
    composite_vowel_space_overlay, draw_vowel_space_into, render_vowel_space,
    render_vowel_space_base, VowelSpaceBase,
};
pub use vtl_ladder::{
    composite_vtl_ladder_overlay, draw_vtl_ladder_into, render_vtl_ladder, render_vtl_ladder_base,
    VtlLadderBase,
};
pub use welcome::{render_welcome_wave, render_welcome_wave_scaled};

/// Live history point fed into `render_live_charts` (up to ~60s rolling history).
#[derive(Clone, Copy, Debug, Default)]
pub struct LiveHistoryPoint {
    pub t: f64,
    pub f0: f64,
    pub rms: f64,
    pub f_pct: f64,
    pub inst_pct: f64,
}

/// Rendered image buffer in premultiplied RGBA8 bytes ready for Slint
/// `Image::from_rgba8_premultiplied`.
#[derive(Clone, Debug)]
pub struct RenderedImage {
    pub width: u32,
    pub height: u32,
    /// Premultiplied RGBA8 pixel buffer (ready for `slint::Image::from_rgba8_premultiplied`).
    pub rgba: Vec<u8>,
}

impl RenderedImage {
    #[inline]
    pub fn from_pixmap(pm: Pixmap) -> Self {
        Self {
            width: pm.width(),
            height: pm.height(),
            rgba: pm.take(),
        }
    }
}

/// Active display profile mode: `0 = Female`, `1 = Male`, `2 = Neutral/Androgynous`.
pub fn effective_profile_mode(res: &VgaResult, identity: &str) -> u8 {
    match CoachingGoal::from_str_lossy(identity) {
        CoachingGoal::Female => 0,
        CoachingGoal::Male => 1,
        CoachingGoal::Nonbinary => 2,
        CoachingGoal::None => {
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
pub(crate) fn clamp_scale(scale: f32) -> f32 {
    if scale.is_finite() {
        scale.clamp(0.5, 3.0)
    } else {
        1.0
    }
}

pub(crate) fn new_scaled_pixmap_rgba(
    log_w: u32,
    log_h: u32,
    scale: f32,
    bg: tiny_skia::Color,
) -> (Pixmap, f32, f32, f32) {
    const MAX_PIXELS: f32 = 16_000_000.0; // <= 64 MiB RGBA cap
    let lw = log_w.clamp(16, 4096);
    let lh = log_h.clamp(16, 4096);
    let max_dim = lw.max(lh) as f32;
    let min_dim = lw.min(lh) as f32;
    let area_scale_cap = (MAX_PIXELS / ((lw as f32) * (lh as f32))).sqrt();
    let s = clamp_scale(scale)
        .min(8192.0 / max_dim)
        .min(area_scale_cap)
        .max(16.0 / min_dim);
    let pw = (lw as f32 * s).round().clamp(16.0, 8192.0) as u32;
    let ph = (lh as f32 * s).round().clamp(16.0, 8192.0) as u32;
    let mut pm = Pixmap::new(pw, ph).expect("pixmap alloc");
    pm.fill(bg);
    (pm, lw as f32, lh as f32, s)
}

pub(crate) fn new_scaled_pixmap(
    log_w: u32,
    log_h: u32,
    scale: f32,
    bg: Rgb,
) -> (Pixmap, f32, f32, f32) {
    new_scaled_pixmap_rgba(log_w, log_h, scale, bg.opaque())
}

#[inline]
pub(crate) fn fin_hover(hover_xy: Option<(f32, f32)>) -> Option<(f32, f32)> {
    hover_xy.filter(|(x, y)| x.is_finite() && y.is_finite())
}

/// O(log N) nearest voiced `PitchPt` lookup on monotonic `pitch_curve` within `±max_dt` seconds,
/// falling back gracefully to a linear scan on tiny or non-monotonic/adversarial inputs.
pub(crate) fn nearest_voiced_f0(
    pts: &[vga_core::PitchPt],
    target_t: f64,
    max_dt: f64,
) -> Option<(f64, f64)> {
    if pts.is_empty() || !target_t.is_finite() || !max_dt.is_finite() {
        return None;
    }
    let can_bsearch = pts.len() > 32
        && pts
            .windows(2)
            .all(|w| w[0].t.is_finite() && w[1].t.is_finite() && w[0].t <= w[1].t);
    let slice = if can_bsearch {
        let lo = target_t - max_dt;
        let start = pts.partition_point(|p| p.t.is_finite() && p.t < lo);
        &pts[start..]
    } else {
        pts
    };
    let mut best: Option<(f64, f64)> = None;
    let mut best_dt = max_dt;
    for pt in slice {
        if !pt.t.is_finite() || !pt.f0.is_finite() {
            continue;
        }
        if can_bsearch && pt.t > target_t + max_dt {
            break;
        }
        let dt = (pt.t - target_t).abs();
        if dt < best_dt && pt.f0 > 0.0 {
            best_dt = dt;
            best = Some((pt.t, pt.f0));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::nearest_voiced_f0;
    use vga_core::PitchPt;

    #[test]
    fn nearest_voiced_f0_handles_non_monotonic_pitch_curve() {
        let mut pts: Vec<PitchPt> = (0..40)
            .map(|i| PitchPt {
                t: i as f64 * 0.1,
                f0: 200.0,
                rms: 0.2,
            })
            .collect();
        // Insert a non-monotonic dip while keeping pts[0].t <= pts[last].t
        pts[25] = PitchPt {
            t: 0.42,
            f0: 245.0,
            rms: 0.2,
        };
        let got = nearest_voiced_f0(&pts, 0.43, 0.05);
        assert_eq!(got, Some((0.42, 245.0)));
    }
}
