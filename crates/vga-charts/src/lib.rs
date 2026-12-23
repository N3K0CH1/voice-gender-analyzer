//! Shared high-DPI `tiny-skia` + `cosmic-text` chart engine and `1400x1540` PNG Report Card renderer.
//! Used by `vga-desktop` (Slint) for live interactive charts, animated welcome stage, waveform scrubber,
//! procedural studio app icon, and offscreen PNG export.

pub mod charts;
pub mod icon;
pub mod palette;
pub mod report_card;
pub mod text;

pub use charts::{
    effective_profile_mode, render_live_charts, render_pitch_histogram, render_pitch_timeline,
    render_radar, render_vowel_space, render_vtl_ladder, render_waveform_scrubber,
    render_welcome_wave, LiveHistoryPoint, RenderedImage,
};
pub use icon::render_studio_icon_rgba;
pub use palette::{Rgb, ThemePalette};
pub use report_card::render_report_card_png;

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    use vga_core::{analyze_audio, prepare_audio_from_pcm, LiveSnapshot};

    fn sample_result() -> vga_core::VgaResult {
        let sr = 44100u32;
        let n = (sr as f64 * 2.2) as usize;
        let mut pcm = vec![0.0f32; n];
        for (i, s) in pcm.iter_mut().enumerate() {
            let t = i as f64 / sr as f64;
            let v = 0.25 * (2.0 * PI * 215.0 * t).sin()
                + 0.14 * (2.0 * PI * 430.0 * t).sin()
                + 0.08 * (2.0 * PI * 645.0 * t).sin()
                + 0.04 * (2.0 * PI * 860.0 * t).sin();
            *s = v as f32;
        }
        let ad = prepare_audio_from_pcm(&pcm, sr, 1, sr * 16, 2.2, "wav", "pcm_s16le").unwrap();
        analyze_audio(&ad, "test_sample.wav", "test_sample.wav", 1.0).unwrap()
    }

    #[test]
    fn test_all_charts_and_report_card_render() {
        let res = sample_result();
        let icon = render_studio_icon_rgba(64);
        assert_eq!(icon.len(), 64 * 64 * 4);

        let wave = render_welcome_wave(620, 108, true, 0.8);
        assert_eq!(wave.rgba.len(), 620 * 108 * 4);

        let scrub = render_waveform_scrubber(&res, 420, 28, true, 0.7, 2.2, Some(180.0));
        assert_eq!(scrub.rgba.len(), 420 * 28 * 4);

        let (radar, hv) = render_radar(&res, "female", "en", true, 336, 260, Some((168.0, 90.0)));
        assert_eq!(radar.rgba.len(), 336 * 260 * 4);
        assert_eq!(hv, Some(0));

        let (pt, _, _, tmax) = render_pitch_timeline(&res, "de", true, 800, 286, 0.5, 2.2, true, Some((240.0, 140.0)));
        assert_eq!(pt.rgba.len(), 800 * 286 * 4);
        assert!(tmax >= 2.0);

        let ph = render_pitch_histogram(&res, "ja", false, 800, 250, Some((360.0, 120.0)));
        assert_eq!(ph.rgba.len(), 800 * 250 * 4);

        let vs = render_vowel_space(&res, "zh", true, 560, 380, Some((240.0, 180.0)));
        assert_eq!(vs.rgba.len(), 560 * 380 * 4);

        let vtl = render_vtl_ladder(&res, "ko", false, 560, 380, Some((220.0, 110.0)));
        assert_eq!(vtl.rgba.len(), 560 * 380 * 4);

        let snap = LiveSnapshot {
            elapsed_s: 3.5,
            voiced_s: 2.1,
            level_rms: 0.12,
            cur_f0: 215.0,
            f0_median: 212.0,
            vtl_cm: 14.9,
            cur_female_pct: 84.0,
            overall_female_pct: 86.5,
            overall_male_pct: 13.5,
            voiced_count: 60,
            ..LiveSnapshot::default()
        };
        let hist = vec![
            LiveHistoryPoint { t: 1.0, f0: 210.0, rms: 0.1, f_pct: 82.0, inst_pct: 80.0 },
            LiveHistoryPoint { t: 1.2, f0: 215.0, rms: 0.14, f_pct: 86.5, inst_pct: 84.0 },
        ];
        let live = render_live_charts(&hist, &snap, "female", "en", true, 900, 340);
        assert_eq!(live.rgba.len(), 900 * 340 * 4);

        // Dark and Light 1400x1540 PNG Report Cards
        for dark in [true, false] {
            let png = render_report_card_png(&res, "female", "en", "combined", "2026-12-23 13:30:00", dark)
                .expect("report card png");
            assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
            assert!(png.len() > 25_000, "unexpectedly tiny PNG: {}", png.len());
        }
    }

    #[test]
    fn test_charts_extreme_dimensions_and_nan_guards() {
        let res = sample_result();
        // Zero / tiny / huge dimensions must clamp safely without panic
        let tiny_wave = render_welcome_wave(0, 0, true, f64::NAN);
        assert_eq!((tiny_wave.width, tiny_wave.height), (16, 16));
        let tiny_icon = render_studio_icon_rgba(0);
        assert_eq!(tiny_icon.len(), 16 * 16 * 4);
        let huge_icon = render_studio_icon_rgba(999_999);
        assert_eq!(huge_icon.len(), 1024 * 1024 * 4);

        // Huge total_dur_s (1e12s) must clamp t_max cleanly without OOM/hang
        let (pt, _, _, tmax) = render_pitch_timeline(&res, "en", true, 320, 120, f64::NAN, 1e12, true, Some((f32::NAN, f32::INFINITY)));
        assert_eq!((pt.width, pt.height), (320, 120));
        assert!(tmax.is_finite() && tmax <= 86_400.0);

        // NaN/Inf rounded_rect_path & text font_size guards
        assert!(palette::rounded_rect_path(0.0, 0.0, f32::NAN, 10.0, 4.0).is_none());
        assert!(palette::rounded_rect_path(0.0, 0.0, 10.0, f32::INFINITY, 4.0).is_none());
        assert!(palette::rounded_rect_path(0.0, 0.0, 10.0, 10.0, f32::INFINITY).is_some());
        assert_eq!(text::measure_text_width("test", f32::NAN, false), 0.0);
        assert_eq!(text::measure_text_width("test", -5.0, false), 0.0);
    }
}
