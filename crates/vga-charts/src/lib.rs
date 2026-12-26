#![forbid(unsafe_code)]
//! Shared high-DPI `tiny-skia` + `parley`/`swash` chart engine and `1400x1540` PNG Report Card renderer.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//! Used by both `vga-desktop` and `vga-android` (Slint) for live interactive charts, animated welcome stage,
//! waveform scrubber, procedural glossy studio app icon, and offscreen PNG export.

pub mod charts;
pub mod palette;
#[cfg(feature = "png-export")]
pub mod report_card;
pub mod text;

pub use charts::{
    composite_pitch_histogram_overlay, composite_pitch_timeline_overlay, composite_radar_overlay,
    composite_vowel_space_overlay, composite_vtl_ladder_overlay,
    composite_waveform_scrubber_overlay, effective_profile_mode, render_live_charts,
    render_live_charts_scaled, render_pitch_histogram, render_pitch_histogram_base,
    render_pitch_timeline, render_pitch_timeline_base, render_radar, render_radar_base,
    render_vowel_space, render_vowel_space_base, render_vtl_ladder, render_vtl_ladder_base,
    render_waveform_scrubber, render_waveform_scrubber_base, render_welcome_wave,
    render_welcome_wave_scaled, LiveHistoryPoint, PitchHistogramBase, PitchTimelineBase, RadarBase,
    RenderedImage, VowelSpaceBase, VtlLadderBase, WaveformScrubberBase,
};
pub use vga_icon::render_studio_icon_rgba;
pub use palette::{Canvas, Rgb, ThemePalette};
#[cfg(feature = "png-export")]
pub use report_card::render_report_card_png;

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    use std::sync::OnceLock;
    use vga_core::{analyze_audio, prepare_audio_from_pcm, LiveSnapshot, PitchPt, VowelPt};

    fn sample_result() -> &'static vga_core::VgaResult {
        static SAMPLE: OnceLock<vga_core::VgaResult> = OnceLock::new();
        SAMPLE.get_or_init(|| {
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
        })
    }

    #[test]
    fn test_glossy_icon_has_true_transparent_corners() {
        let icon = render_studio_icon_rgba(256);
        assert_eq!(icon.len(), 256 * 256 * 4);
        // All 4 outer corners must be fully transparent (alpha == 0)
        for (x, y) in [(0, 0), (255, 0), (0, 255), (255, 255)] {
            let idx = (y * 256 + x) * 4;
            assert_eq!(icon[idx + 3], 0, "corner ({x},{y}) must be transparent");
        }
        // Center pixel must be fully opaque and visibly glossy
        let mid = (128 * 256 + 128) * 4;
        assert_eq!(icon[mid + 3], 255);
        assert!(icon[mid] > 40 || icon[mid + 1] > 140 || icon[mid + 2] > 120);
    }

    #[test]
    fn test_all_charts_cached_hidpi_and_report_card() {
        let res = sample_result();

        let wave = render_welcome_wave_scaled(620, 108, 1.5, true, 0.8);
        assert_eq!((wave.width, wave.height), (930, 162));
        assert_eq!(wave.rgba.len(), 930 * 162 * 4);

        let sc_base = render_waveform_scrubber_base(res, 420, 28, 2.0, true, 2.2);
        let scrub = composite_waveform_scrubber_overlay(&sc_base, res, 0.7, true, Some(180.0));
        assert_eq!((scrub.width, scrub.height), (840, 56));

        let r_base = render_radar_base(res, "female", "en", true, 336, 260, 1.5, false);
        let (radar, hv) = composite_radar_overlay(&r_base, res, "en", Some((168.0, 90.0)), 1.0);
        assert_eq!((radar.width, radar.height), (504, 390));
        assert_eq!(hv, Some(0));

        let pt_base = render_pitch_timeline_base(res, "de", true, 800, 286, 1.5, 2.2, false);
        let pt = composite_pitch_timeline_overlay(&pt_base, res, "de", 0.5, true, Some((240.0, 140.0)));
        assert_eq!((pt.width, pt.height), (1200, 429));
        assert!(pt_base.t_max >= 2.0);

        let ph_base = render_pitch_histogram_base(res, "ja", false, 800, 250, 1.0, true);
        let ph = composite_pitch_histogram_overlay(&ph_base, "ja", Some((360.0, 120.0)));
        assert_eq!(ph.rgba.len(), 800 * 250 * 4);

        let vs_base = render_vowel_space_base(res, "zh", true, 560, 380, 1.0, true);
        let vs = composite_vowel_space_overlay(&vs_base, res, "zh", Some((240.0, 180.0)));
        assert_eq!(vs.rgba.len(), 560 * 380 * 4);

        let vtl_base = render_vtl_ladder_base(res, "ko", false, 560, 380, 1.0, true);
        let vtl = composite_vtl_ladder_overlay(&vtl_base, res, "ko", Some((220.0, 110.0)));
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
        let live = render_live_charts_scaled(&hist, &snap, "female", "en", true, 900, 340, 1.5, false);
        assert_eq!((live.width, live.height), (1350, 510));

        #[cfg(feature = "png-export")]
        for dark in [true, false] {
            let png = render_report_card_png(res, "female", "en", "combined", "2026-12-23 13:30:00", dark)
                .expect("report card png");
            assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
            assert!(png.len() > 25_000, "unexpectedly tiny PNG: {}", png.len());
        }
    }

    #[test]
    fn test_charts_extreme_dimensions_and_adversarial_nan_inf() {
        let mut poison = sample_result().clone();
        poison.female_pct = f64::NAN;
        poison.male_pct = f64::INFINITY;
        poison.f0_median = f64::NAN;
        poison.f0_p10 = f64::NEG_INFINITY;
        poison.f0_p25 = f64::NAN;
        poison.f0_p75 = f64::INFINITY;
        poison.f0_p90 = f64::NAN;
        poison.vtl_cm = f64::NAN;
        poison.f1_median = f64::INFINITY;
        poison.f2_median = f64::NEG_INFINITY;
        poison.f3_median = f64::NAN;
        poison.f4_median = f64::NAN;
        poison.f1_open_median = f64::NAN;
        poison.scores.probs = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.5, f64::NAN];
        poison.pitch_curve.push(PitchPt { t: f64::NAN, f0: f64::INFINITY, rms: f64::NAN });
        poison.vowel_points.push(VowelPt { f1: f64::NAN, f2: f64::INFINITY });
        poison.modal_f0_values.push(f64::NAN);

        let tiny_wave = render_welcome_wave(0, 0, true, f64::NAN);
        assert_eq!((tiny_wave.width, tiny_wave.height), (16, 16));
        assert!(render_studio_icon_rgba(0).is_empty());
        assert_eq!(render_studio_icon_rgba(8).len(), 8 * 8 * 4);
        let huge_icon = render_studio_icon_rgba(999_999);
        assert_eq!(huge_icon.len(), 1024 * 1024 * 4);

        let (pt, _, _, tmax) = render_pitch_timeline(&poison, "en", true, 320, 120, f64::NAN, 1e12, true, Some((f32::NAN, f32::INFINITY)));
        assert_eq!((pt.width, pt.height), (320, 120));
        assert!(tmax.is_finite() && tmax <= 86_400.0);

        // Regression test: tiny charts (plot height < 50 px) with wrapped tooltips must never panic
        let res = sample_result();
        let _ = render_pitch_timeline(res, "en", true, 200, 100, 0.0, 2.0, false, Some((90.0, 50.0)));
        let _ = render_pitch_histogram(res, "en", true, 180, 100, Some((80.0, 50.0)));
        let _ = render_vowel_space(res, "en", true, 180, 110, Some((80.0, 50.0)));
        let _ = render_radar(&poison, "female", "en", true, 160, 48, Some((80.0, 24.0)));

        let (radar, _) = render_radar(&poison, "female", "en", true, 300, 240, Some((f32::NAN, 0.0)));
        assert_eq!((radar.width, radar.height), (300, 240));
        let _ = render_pitch_histogram(&poison, "en", true, 320, 180, Some((100.0, f32::NAN)));
        let _ = render_vowel_space(&poison, "en", true, 320, 240, Some((100.0, 100.0)));
        let _ = render_vtl_ladder(&poison, "en", true, 320, 260, Some((100.0, 100.0)));
        let _ = render_waveform_scrubber(&poison, 320, 28, true, f64::NAN, f64::INFINITY, Some(f32::NAN));

        let bad_snap = LiveSnapshot {
            elapsed_s: f64::NAN,
            cur_f0: f64::INFINITY,
            f0_median: f64::NAN,
            vtl_cm: f64::NEG_INFINITY,
            voiced_count: 5,
            ..LiveSnapshot::default()
        };
        let bad_hist = vec![
            LiveHistoryPoint { t: f64::NAN, f0: f64::INFINITY, rms: f64::NAN, f_pct: f64::NAN, inst_pct: f64::INFINITY },
            LiveHistoryPoint { t: 1.0, f0: 200.0, rms: 0.1, f_pct: 80.0, inst_pct: 80.0 },
        ];
        let _ = render_live_charts(&bad_hist, &bad_snap, "female", "en", true, 400, 220);

        #[cfg(feature = "png-export")]
        assert!(render_report_card_png(&poison, "female", "en", "combined", "", true).is_some());

        assert!(palette::rounded_rect_path(0.0, 0.0, f32::NAN, 10.0, 4.0).is_none());
        assert!(palette::rounded_rect_path(0.0, 0.0, 10.0, f32::INFINITY, 4.0).is_none());
        assert!(palette::rounded_rect_path(0.0, 0.0, 10.0, 10.0, f32::INFINITY).is_some());
        assert_eq!(text::measure_text_width("test", f32::NAN, false), 0.0);
        assert_eq!(text::measure_text_width("test", -5.0, false), 0.0);
    }

    #[test]
    fn test_charts_text_rasterization_overlays_empty_data_and_profile_modes() {
        let res = sample_result();

        // 1. Verify text rasterizer produces non-empty pixels (not silently blank)
        let mut pm = tiny_skia::Pixmap::new(220, 48).unwrap();
        pm.fill(tiny_skia::Color::from_rgba8(10, 12, 22, 255));
        let before = pm.data().to_vec();
        text::draw_text(&mut pm, "Voice 215 Hz", 8.0, 12.0, 200.0, 14.0, true, Rgb::new(255, 255, 255), text::TextAlign::Left);
        let changed_px = pm
            .data()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(before.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed_px > 40, "Expected rasterized text pixels, got only {changed_px}");

        // 2. Verify overlays mutate base pixmaps on hover/playhead
        let rbase = render_radar_base(res, "female", "en", true, 340, 290, 1.0, true);
        let (r_idle, h0) = composite_radar_overlay(&rbase, res, "en", None, 1.0);
        let (r_hov, h1) = composite_radar_overlay(&rbase, res, "en", Some((rbase.cx, rbase.cy - rbase.rad * 0.6)), 1.0);
        assert!(h0.is_none() && h1 == Some(0));
        assert_ne!(r_idle.rgba, r_hov.rgba);

        let tbase = render_pitch_timeline_base(res, "en", true, 640, 260, 1.0, 2.2, true);
        let t0 = composite_pitch_timeline_overlay(&tbase, res, "en", 0.0, false, None);
        let t1 = composite_pitch_timeline_overlay(&tbase, res, "en", 1.1, true, Some((240.0, 120.0)));
        assert_ne!(t0.rgba, t1.rgba);

        // 3. Empty data rendering safety across all charts
        let empty = vga_core::VgaResult::default();
        assert_eq!(render_radar(&empty, "", "en", true, 320, 260, None).0.width, 320);
        assert_eq!(render_pitch_timeline(&empty, "en", true, 540, 240, 0.0, 0.0, false, None).0.width, 540);
        assert_eq!(render_pitch_histogram(&empty, "en", true, 480, 240, None).width, 480);
        assert_eq!(render_vowel_space(&empty, "en", true, 480, 320, None).width, 480);
        assert_eq!(render_vtl_ladder(&empty, "en", true, 480, 320, None).width, 480);

        // 4. effective_profile_mode branches (explicit goal + auto fallback)
        assert_eq!(effective_profile_mode(&empty, "female"), 0);
        assert_eq!(effective_profile_mode(&empty, "male"), 1);
        assert_eq!(effective_profile_mode(&empty, "nonbinary"), 2);
        assert_eq!(effective_profile_mode(&empty, ""), 2); // 50/50 -> Neutral
        assert_eq!(effective_profile_mode(res, ""), 0); // female sample -> Female
        let mut male_res = vga_core::VgaResult::default();
        male_res.summary.female_pct = 15.0;
        male_res.summary.male_pct = 85.0;
        assert_eq!(effective_profile_mode(&male_res, ""), 1);
    }
}
