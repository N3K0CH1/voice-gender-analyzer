//! Comprehensive Slint-free unit tests for `vga-app`:
//! covers INI persistence & symlink/FIFO security, goal/language-preserving reset,
//! wait-free SPSC capture & fractional-phase resampler, AtomicU64 CAS playback/seek/EOF-drain
//! state machine, 5-take ring, goal-colored biofeedback deltas, Audit #11 gate guard,
//! unvoiced `-1.0` segment handling, quality warning thresholds, and bimodal observations.

use std::f64::consts::PI;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use vga_core::{TimelineSeg, VgaResult};

use crate::audio_core::{
    AudioDeviceList, AudioEngineBackend, LiveCaptureShared, MockAudioEngine, PlaybackShared,
    LIVE_SR,
};
use crate::prefs::{
    normalize_scale_pct, step_scale, AppPrefs,
};
#[cfg(feature = "desktop")]
use crate::prefs::{load_prefs_from_path, save_prefs_to_path};
use crate::session::{
    build_export_wav_bytes, build_observations, build_quality_warning, can_reanalyze_with_gate,
    compact_filename, compute_take_deltas, cycle_goal, format_details_metric_rows,
    format_details_quality_rows, format_details_segments, snap_zero, SessionTake, TakeRing,
};

fn mock_result(f_pct: f64, f0: f64, vtl: f64) -> VgaResult {
    VgaResult {
        filename: "sample_take.wav".to_string(),
        format_name: "wav".to_string(),
        codec: "pcm_s16le".to_string(),
        summary: vga_core::VgaSummary {
            orig_sr: 44100,
            orig_ch: 1,
            bit_rate: 705_600,
            total_duration_s: 4.5,
            analyzed_duration_s: 4.5,
            voiced_duration_s: 3.2,
            voiced_frames_total: 320,
            effective_bandwidth_hz: 12_000,
            snr_db: 24.0,
            clipped_pct: 0.0,
            female_pct: f_pct,
            male_pct: 100.0 - f_pct,
            f0_median: f0,
            f0_mean: f0 + 2.0,
            vtl_cm: vtl,
            ..vga_core::VgaSummary::default()
        },
        ..VgaResult::default()
    }
}

#[test]
fn test_scale_presets_normalize_and_step() {
    assert_eq!(normalize_scale_pct(90), 100);
    assert_eq!(normalize_scale_pct(112), 115);
    assert_eq!(normalize_scale_pct(130), 125);
    assert_eq!(normalize_scale_pct(160), 150);
    assert_eq!(normalize_scale_pct(220), 175);
    assert_eq!(step_scale(100, 1), 115);
    assert_eq!(step_scale(175, 1), 175);
    assert_eq!(step_scale(100, -1), 100);
    assert_eq!(step_scale(150, 0), 100);
}

#[test]
fn test_prefs_ini_roundtrip_and_invalid_values() {
    let p = AppPrefs {
        lang: "ja".to_string(),
        dark: false,
        expl: "expert".to_string(),
        identity: "nonbinary".to_string(),
        identity_confirmed: true,
        gate_idx: 2,
        auto_stop_s: 30,
        auto_boost: false,
        ui_scale_pct: 150,
        prompt_idx: 2,
        android_mic_mode: 1,
        accent_variant: "velvet".to_string(),
        high_contrast: true,
        glow_intensity: "subtle".to_string(),
        compact_density: true,
        compact_hero: true,
        inspector_open: true,
    };
    let ini = p.serialize_ini();
    let parsed = AppPrefs::parse_ini(&ini);
    assert_eq!(parsed, p);

    // Invalid/malicious fields safely fall back to defaults
    let bad = "lang=../../etc\ntheme=neon\nexpl=evil\nidentity=admin\ngate_idx=99\nauto_stop=999\nscale=9999\nprompt_idx=9\nmic_mode=7\naccent=rainbow\nglow=mega\n";
    let safe = AppPrefs::parse_ini(bad);
    assert_eq!(safe.lang, "en");
    assert!(safe.dark);
    assert_eq!(safe.expl, "beginner");
    assert_eq!(safe.identity, "");
    assert_eq!(safe.gate_idx, 1);
    assert_eq!(safe.prompt_idx, 0);

    // Human-edited boolean words + atmosphere aliases + serialize_ini sanitization
    let friendly = AppPrefs::parse_ini(
        "high_contrast=true\nauto_boost=false\ncompact_density=YES\naccent=Ember\nglow=ULTRA\n",
    );
    assert!(friendly.high_contrast);
    assert!(!friendly.auto_boost);
    assert!(friendly.compact_density);
    assert_eq!(friendly.accent_variant, "velvet");
    assert_eq!(friendly.glow_intensity, "ultra");

    let dirty = AppPrefs {
        lang: "bad\nlang".to_string(),
        accent_variant: "monochrome".to_string(),
        glow_intensity: "broken".to_string(),
        gate_idx: 99,
        auto_stop_s: 77,
        ui_scale_pct: 148,
        ..AppPrefs::default()
    };
    let clean_ini = dirty.serialize_ini();
    assert!(clean_ini.contains("lang=en\n"));
    assert!(clean_ini.contains("accent=mono\n"));
    assert!(clean_ini.contains("glow=vivid\n"));
    assert!(clean_ini.contains("gate_idx=2\n"));
    assert!(clean_ini.contains("auto_stop=0\n"));
    assert!(clean_ini.contains("scale=150\n"));
    assert_eq!(safe.auto_stop_s, 0);
    assert_eq!(safe.ui_scale_pct, 175); // normalized to highest valid preset
    assert_eq!(safe.android_mic_mode, 0);
    assert_eq!(safe.accent_variant, "prism");
    assert_eq!(safe.glow_intensity, "vivid");
    assert!(!safe.high_contrast);
    assert!(!safe.compact_density);
    assert!(!safe.compact_hero);
    assert!(!safe.inspector_open);
}

#[test]
fn test_prefs_reset_preserves_lang_and_goal() {
    let custom = AppPrefs {
        lang: "de".to_string(),
        dark: false,
        expl: "expert".to_string(),
        identity: "female".to_string(),
        identity_confirmed: true,
        gate_idx: 2,
        auto_stop_s: 60,
        auto_boost: false,
        ui_scale_pct: 175,
        prompt_idx: 3,
        android_mic_mode: 1,
        accent_variant: "aurora".to_string(),
        high_contrast: true,
        glow_intensity: "ultra".to_string(),
        compact_density: true,
        compact_hero: true,
        inspector_open: true,
    };
    let reset = custom.reset_defaults_preserving_lang_and_goal();
    assert_eq!(reset.lang, "de");
    assert_eq!(reset.identity, "female");
    assert!(reset.identity_confirmed);
    assert!(reset.dark);
    assert_eq!(reset.expl, "beginner");
    assert_eq!(reset.gate_idx, 1);
    assert_eq!(reset.auto_stop_s, 0);
    assert!(reset.auto_boost);
    assert_eq!(reset.ui_scale_pct, 100);
    assert_eq!(reset.android_mic_mode, 0);
    assert_eq!(reset.accent_variant, "prism");
    assert!(!reset.high_contrast);
    assert_eq!(reset.glow_intensity, "vivid");
    assert!(!reset.compact_density);
    assert!(!reset.compact_hero);
    assert!(!reset.inspector_open);
}

#[cfg(feature = "desktop")]
#[test]
fn test_prefs_atomic_save_and_symlink_rejection() {
    let dir = std::env::temp_dir().join(format!("vga_app_prefs_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = dir.join("settings.ini");

    let p = AppPrefs {
        lang: "fr".to_string(),
        dark: false,
        identity: "male".to_string(),
        identity_confirmed: true,
        ..AppPrefs::default()
    };
    assert!(save_prefs_to_path(&cfg, &p));
    let loaded = load_prefs_from_path(&cfg);
    assert_eq!(loaded, p);

    #[cfg(unix)]
    {
        let victim = dir.join("victim.txt");
        std::fs::write(&victim, "untouched").unwrap();
        let link = dir.join("link.ini");
        std::os::unix::fs::symlink(&victim, &link).unwrap();
        assert!(!save_prefs_to_path(&link, &p));
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "untouched");
        assert_eq!(load_prefs_from_path(&link), AppPrefs::default());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_live_capture_resampler_and_tail_snapshot() {
    let cap = LiveCaptureShared::new();
    cap.active.store(true, Ordering::SeqCst);

    // Push 1.0s of 48 kHz sine in 480-sample blocks (100 blocks) -> should yield ~44100 samples
    let in_sr = 48000u32;
    for blk in 0..100usize {
        let mut chunk = [0.0f32; 480];
        for (j, s) in chunk.iter_mut().enumerate() {
            let idx = blk * 480 + j;
            *s = (0.35 * (2.0 * PI * 220.0 * idx as f64 / in_sr as f64).sin()) as f32;
        }
        cap.push_block(&chunk, in_sr);
    }
    let n = cap.len();
    assert!(
        (44050..=44150).contains(&n),
        "expected ~44100 resampled samples, got {n}"
    );
    assert!(cap.smooth_rms() > 0.15);
    assert!(cap.peak_lvl() > 0.30);

    // Verify NaN/Inf resilience
    cap.push_block(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.1], 44100);
    let all = cap.clone_all_pcm();
    assert!(all.iter().all(|v| v.is_finite()));

    let (tail, elapsed) = cap.snapshot_tail_10s();
    assert_eq!(tail.len(), all.len());
    assert!((elapsed - 1.0).abs() < 0.02);

    cap.reset();
    assert!(cap.is_empty());
    assert_eq!(cap.smooth_rms(), 0.0);
}

#[test]
fn test_playback_cas_seek_boost_and_eof() {
    let raw = Arc::new(vec![1000i16; 100]);
    let boost = Arc::new(vec![4000i16; 100]);
    let pb = PlaybackShared::new(Arc::clone(&raw), Arc::clone(&boost), 100, 0, false);

    let mut pos = 0.0f64;
    let s_raw = pb.next_sample(&mut pos, 1.0);
    assert!((s_raw - (1000.0 / 32768.0)).abs() < 1e-4);

    pb.set_boost_live(true);
    let s_boost = pb.next_sample(&mut pos, 1.0);
    assert!((s_boost - (4000.0 / 32768.0)).abs() < 1e-4);

    // Request seek to 0.50s (sample 50)
    assert!(pb.seek_sec(0.50));
    assert!((pb.pos_sec().unwrap() - 0.50).abs() < 0.02);
    let _ = pb.next_sample(&mut pos, 1.0);
    assert!((pos - 51.0).abs() < 1e-6);

    // Run to EOF
    for _ in 0..60 {
        let _ = pb.next_sample(&mut pos, 1.0);
    }
    assert!(pb.is_eof());
    assert!(!pb.is_playing());

    // Seeking after natural EOF re-arms playback cleanly
    assert!(pb.seek_sec(0.20));
    assert!(pb.is_playing());

    // Explicit stop rejects subsequent seeks
    pb.stop();
    assert!(pb.is_stopped());
    assert!(!pb.seek_sec(0.10));
}

#[test]
fn test_take_ring_eviction_and_goal_colored_deltas() {
    let mut ring = TakeRing::default();
    for i in 0..7usize {
        let res = Arc::new(mock_result(60.0 + i as f64 * 4.0, 190.0 + i as f64 * 5.0, 15.6 - i as f64 * 0.2));
        ring.push_take(SessionTake {
            res,
            proc_ms: 15.0,
            analysis_date: String::new(),
            analysis_stamp: String::new(),
            cached_audio: None,
            pcm_raw: None,
            pcm_boost: None,
            sr: LIVE_SR,
        });
    }
    assert_eq!(ring.len(), 5);
    assert_eq!(ring.current, Some(4));

    let cur = &ring.get(4).unwrap().res;
    let prev = &ring.prev_take().unwrap().res;

    // Female goal: higher F%, higher F0, shorter VTL => all 3 deltas green (1)
    let df = compute_take_deltas(cur, Some(prev), 4, "female", "en");
    assert!(df.show_ghost);
    assert_eq!(df.delta_pct_kind, 1);
    assert_eq!(df.delta_f0_kind, 1);
    assert_eq!(df.delta_vtl_kind, 1);

    // Male goal: same upward shift => all 3 deltas coral (2)
    let dm = compute_take_deltas(cur, Some(prev), 4, "male", "en");
    assert_eq!(dm.delta_pct_kind, 2);
    assert_eq!(dm.delta_f0_kind, 2);
    assert_eq!(dm.delta_vtl_kind, 2);

    // Nonbinary goal: moving closer to 50% / 160 Hz / 15.4 cm => good (1)
    let nb_prev = mock_result(80.0, 210.0, 14.5);
    let nb_cur = mock_result(55.0, 165.0, 15.3);
    let dnb = compute_take_deltas(&nb_cur, Some(&nb_prev), 1, "nonbinary", "en");
    assert_eq!(dnb.delta_pct_kind, 1);
    assert_eq!(dnb.delta_f0_kind, 1);
    assert_eq!(dnb.delta_vtl_kind, 1);
}

#[test]
fn test_audit11_gate_reanalysis_guard() {
    assert!(!can_reanalyze_with_gate(None, false, None));
    let short = vec![0i16; 4000];
    assert!(!can_reanalyze_with_gate(None, true, Some(&short)));
    let long = vec![0i16; 22050];
    assert!(can_reanalyze_with_gate(None, true, Some(&long)));
}

#[test]
fn test_unvoiced_segment_sentinel_and_full_formants_rms() {
    let mut r = mock_result(80.0, 210.0, 14.8);
    r.segments = vec![
        TimelineSeg {
            t_start: 0.0,
            t_end: 0.5,
            rms: 0.001,
            f0_median: 0.0,
            hnr_median: -99.0,
            f1: 0.0,
            f2: 0.0,
            f3: 0.0,
            f4: 0.0,
            local_female_pct: -1.0, // unvoiced sentinel from dsp.rs
        },
        TimelineSeg {
            t_start: 0.5,
            t_end: 1.0,
            rms: 0.1,
            f0_median: 214.0,
            hnr_median: 14.2,
            f1: 480.0,
            f2: 1850.0,
            f3: 2790.0,
            f4: 3820.0,
            local_female_pct: 86.0,
        },
    ];
    let rows = format_details_segments(&r, "en", 0.7, true);
    assert_eq!(rows.len(), 2);
    // Unvoiced segment MUST render "--" with muted kind 0 (NEVER "-1% F" blue!)
    assert_eq!(rows[0].f0_label, "--");
    assert_eq!(rows[0].pct_label, "--");
    assert_eq!(rows[0].verdict_kind, 0);
    assert!(!rows[0].active);

    // Voiced segment renders F0, RMS, full F1/F2/F3/F4, and active highlight
    assert_eq!(rows[1].f0_label, "214 Hz");
    assert_eq!(rows[1].rms_label, "-20.0 dB");
    assert_eq!(rows[1].res_label, "480/1850/2790/3820 Hz");
    assert_eq!(rows[1].pct_label, "86% F");
    assert_eq!(rows[1].verdict_kind, 1);
    assert!(rows[1].active);
}

#[test]
fn test_quality_warning_thresholds_and_bimodal_observations() {
    let mut r = mock_result(75.0, 195.0, 15.1);
    // Exact v1.5.4 thresholds: clip > 0.5, snr < 10.0, voiced < 1.5, bw < 7500
    r.clipped_pct = 0.7;
    r.snr_db = 9.2;
    r.voiced_duration_s = 1.2;
    r.effective_bandwidth_hz = 6800;
    let warn = build_quality_warning(&r, "en");
    assert!(warn.contains("0.7%"));
    assert!(warn.contains("9.2 dB"));
    assert!(warn.contains("1.2s"));
    assert!(warn.contains("6800 Hz"));

    r.has_bimodal = true;
    r.bimodal_d = 3.2;
    r.bimodal_pct1 = 48.0;
    r.bimodal_hz1 = 122.0;
    r.bimodal_pct2 = 52.0;
    r.bimodal_hz2 = 218.0;
    let obs = build_observations(&r, "en");
    assert!(obs.contains("122") && obs.contains("218"));

    let q_rows = format_details_quality_rows(&r, "en", 14.2);
    assert!(q_rows[0].val.contains("1ch") && q_rows[0].val.contains("705 kbps"));
    assert!(q_rows[1].val.contains("320 fr"));
    let m_rows = format_details_metric_rows(&r, "en");
    assert_eq!(m_rows.len(), 9);
}

#[test]
fn test_helpers_cycle_goal_compact_and_wav_export() {
    assert_eq!(cycle_goal(""), "female");
    assert_eq!(cycle_goal("female"), "male");
    assert_eq!(cycle_goal("male"), "nonbinary");
    assert_eq!(cycle_goal("nonbinary"), "female");
    assert_eq!(snap_zero(-0.02, 0.05), 0.0);
    assert_eq!(compact_filename("short.wav", 20), "short.wav");
    assert!(compact_filename("very_long_recording_name_2026.wav", 18).contains("..."));

    let pcm = vec![0.25f32; 8820];
    let wav = build_export_wav_bytes(true, &pcm, None, None, LIVE_SR, true).unwrap();
    assert_eq!(&wav[0..4], b"RIFF");
}

#[test]
fn test_mock_audio_engine_device_list_and_block_playback() {
    let mut list = AudioDeviceList::default_only("System Default");
    assert_eq!(list.selected_input_id(0), None);
    assert_eq!(list.selected_input_id(1), None);
    list.input_names.push("USB Mic".into());
    list.input_ids.push("usb-mic-1".into());
    list.output_names.push("Studio Headphones".into());
    list.output_ids.push("hp-out-1".into());
    assert_eq!(list.selected_input_id(1), Some("usb-mic-1"));
    assert_eq!(list.selected_output_id(1), Some("hp-out-1"));

    let mut eng = MockAudioEngine::new();
    eng.start_capture(Some("usb-mic-1")).unwrap();
    assert!(eng.is_capturing());
    assert_eq!(eng.last_capture_device.as_deref(), Some("usb-mic-1"));
    eng.capture_shared().push_block(&[0.25f32; 512], LIVE_SR);
    assert_eq!(eng.capture_shared().len(), 512);
    eng.stop_capture();
    assert!(!eng.is_capturing());

    let raw = Arc::new(vec![2000i16; 256]);
    let boost = Arc::new(vec![8000i16; 256]);
    eng.start_playback(Some("hp-out-1"), raw, boost, 1000, 0.0, false)
        .unwrap();
    assert!(eng.is_playing());
    let pb = Arc::clone(eng.playback.as_ref().unwrap());
    let mut stereo = vec![0.0f32; 64]; // 32 stereo frames
    let mut fp = 0.0f64;
    pb.fill_interleaved_map(&mut stereo, 2, &mut fp, 1.0, 0.0, |s| s);
    assert!((stereo[0] - 2000.0 / 32768.0).abs() < 1e-4);
    assert_eq!(stereo[0], stereo[1]);
    assert!((pb.pos_sec().unwrap() - 0.032).abs() < 0.002);

    // Block-level i16 fill advances cleanly to EOF
    let mut out_i16 = vec![0i16; 300];
    pb.fill_i16_block(&mut out_i16, &mut fp, 1.0);
    assert!(pb.is_eof());
    assert_eq!(out_i16[299], 0);
    eng.stop_playback();
    assert!(!eng.is_playing());
    assert_eq!(eng.playback_stops, 1);
}

#[test]
fn test_spsc_live_capture_wait_free_overflow_and_drain() {
    let cap = LiveCaptureShared::new();
    cap.active.store(true, Ordering::SeqCst);
    // Push more than SPSC_CAP (131072) without draining to verify bounded wait-free overflow
    let blk = vec![0.1f32; 4096];
    for _ in 0..40 {
        cap.push_block(&blk, LIVE_SR);
    }
    assert!(cap.dropped_samples() > 0);
    assert_eq!(cap.len(), 131_072);
    // Subsequent push after drain succeeds with zero further drops
    let prev_drops = cap.dropped_samples();
    cap.push_block(&blk, LIVE_SR);
    assert_eq!(cap.dropped_samples(), prev_drops);
    assert_eq!(cap.len(), 131_072 + 4096);

    // Extreme finite floats (1e20) must never poison RMS/peak with NaN (`inf - inf`)
    cap.push_block(&[1e20f32; 64], LIVE_SR);
    cap.push_block(&[1e20f32; 64], LIVE_SR);
    let (rms, pk) = (cap.smooth_rms(), cap.peak_lvl());
    assert!(rms.is_finite() && pk.is_finite(), "levels poisoned: rms={rms}, pk={pk}");
}

#[test]
fn test_playback_eof_drain_and_empty_boost_fallback() {
    let raw = Arc::new(vec![4000i16; 32]);
    let empty_boost = Arc::new(Vec::new());
    let pb = PlaybackShared::new(raw, empty_boost, 1000, 0, true);
    pb.set_eof_drain_blocks(2);

    let mut out = vec![0.0f32; 64];
    let mut fp = 0.0;
    // Empty boost falls back cleanly to raw PCM instead of infinite silence, then reaches EOF
    pb.fill_f32_block(&mut out, &mut fp, 1.0);
    assert!((out[0] - 4000.0 / 32768.0).abs() < 1e-4);
    assert!(pb.is_eof());
    // Still reports `is_playing() == true` for 2 silent drain callbacks so hardware buffer plays out
    assert!(pb.is_playing());
    pb.fill_f32_block(&mut out, &mut fp, 1.0);
    assert!(pb.is_playing());
    pb.fill_f32_block(&mut out, &mut fp, 1.0);
    assert!(!pb.is_playing());

    // Seeking during/after EOF re-arms drain blocks cleanly
    assert!(pb.seek_sec(0.0));
    assert!(pb.is_playing());
    pb.stop();
    assert!(!pb.is_playing());
}
