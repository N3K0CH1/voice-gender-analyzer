//! Exhaustive port of `tests/test_core_suite.c` + decoder fuzzing & regression checks.

use std::f64::consts::PI;

use crate::coaching::*;
use crate::decoders::*;
use crate::dsp::*;
use crate::export::*;
use crate::i18n::*;
use crate::session::*;

fn extract_printf_tokens(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        if bytes[i] != b'%' {
            i += 1;
            continue;
        }
        if i + 1 < n && bytes[i + 1] == b'%' {
            i += 2;
            continue;
        }
        let mut j = i + 1;
        while j < n && matches!(bytes[j], b'-' | b'+' | b'0' | b'#') {
            j += 1;
        }
        while j < n && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j < n && bytes[j] == b'.' {
            j += 1;
            while j < n && bytes[j].is_ascii_digit() {
                j += 1;
            }
        }
        while j < n && matches!(bytes[j], b'l' | b'z' | b'h') {
            j += 1;
        }
        if j < n && matches!(bytes[j], b'd' | b'i' | b'u' | b'f' | b's' | b'c' | b'g' | b'x' | b'X')
        {
            out.push(s[i..=j].to_string());
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn check_fmt_row_parity(tbl_name: &str, row_idx: usize, row: &[&str; VGA_NUM_LANGS]) {
    let en_s = row[0];
    assert!(!en_s.is_empty(), "Empty English {tbl_name}[{row_idx}]");
    let en_tok = extract_printf_tokens(en_s);
    for (li, &s) in row.iter().enumerate() {
        assert!(!s.is_empty(), "Empty {tbl_name}[{row_idx}][{li}]");
        let tok = extract_printf_tokens(s);
        assert_eq!(
            tok.len(),
            en_tok.len(),
            "Format token count mismatch {tbl_name}[{row_idx}][{li}]: {s} vs {en_s}"
        );
        for (t, (a, b)) in en_tok.iter().zip(tok.iter()).enumerate() {
            assert_eq!(
                a.bytes().last(),
                b.bytes().last(),
                "Format specifier mismatch {tbl_name}[{row_idx}][{li}] arg {t}: {b} vs {a}"
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn synth_voice_clip(
    sr: u32,
    dur_s: f64,
    f0_hz: f64,
    f1: f64,
    f2: f64,
    f3: f64,
    f4: f64,
    sib_freq_hz: f64,
    glottal_tilt: f64,
    amp: f64,
) -> Vec<f32> {
    let n = ((sr as f64) * dur_s) as usize;
    let mut pcm = vec![0.0f32; n];
    let fmts = [f1, f2, f3, f4];
    let bws = [90.0, 120.0, 170.0, 240.0];
    let p_wt = [1.00, 0.78, 0.58, 0.42];
    let mut y1 = [0.0f64; 4];
    let mut y2 = [0.0f64; 4];
    let mut b0 = [0.0f64; 4];
    let mut a1 = [0.0f64; 4];
    let mut a2 = [0.0f64; 4];
    for k in 0..4 {
        let r = (-PI * bws[k] / (sr as f64)).exp();
        let w = 2.0 * PI * fmts[k] / (sr as f64);
        a1[k] = -2.0 * r * w.cos();
        a2[k] = r * r;
        b0[k] = (1.0 - r) * 2.0 * w.sin();
    }

    let sr_r = (-PI * 1200.0 / (sr as f64)).exp();
    let sr_w = 2.0 * PI * sib_freq_hz / (sr as f64);
    let sa1 = -2.0 * sr_r * sr_w.cos();
    let sa2 = sr_r * sr_r;
    let sb0 = 1.0 - sr_r;
    let mut sy1 = 0.0f64;
    let mut sy2 = 0.0f64;
    let mut prev_w = 0.0f64;

    let mut rng: u32 = 0x1234_5678;
    let mut phase = 0.0f64;
    let max_h = ((11500.0 / f0_hz) as usize).clamp(6, 48);
    let mut h_amp = vec![0.0f64; max_h + 1];
    let mut h_norm = 0.0f64;
    for (h, slot) in h_amp.iter_mut().enumerate().skip(1) {
        *slot = (h as f64).powf(-glottal_tilt);
        h_norm += *slot;
    }

    for (i, out_s) in pcm.iter_mut().enumerate() {
        let t = (i as f64) / (sr as f64);
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((rng >> 8) as f64 / 8_388_608.0) - 1.0;

        let cyc = t % 0.75;
        if sib_freq_hz > 2000.0 && (0.44..0.57).contains(&cyc) {
            let hp_w = white - prev_w;
            prev_w = white;
            let s_out = sb0 * hp_w - sa1 * sy1 - sa2 * sy2;
            sy2 = sy1;
            sy1 = s_out;
            *out_s = clamp_f64((s_out * 2.4 + hp_w * 0.08) * amp, -0.90, 0.90) as f32;
            continue;
        }
        if cyc >= 0.57 {
            *out_s = (white * 0.0004) as f32;
            continue;
        }

        let vibrato = 1.0 + 0.018 * (2.0 * PI * 5.2 * t).sin() + 0.025 * (2.0 * PI * 1.3 * t).sin();
        let inst_f0 = f0_hz * vibrato;
        phase += inst_f0 / (sr as f64);
        if phase >= 1.0 {
            phase -= 1.0;
        }

        let mut exc = white * 0.008;
        let w0 = 2.0 * PI * phase;
        for (h, &amp_h) in h_amp.iter().enumerate().skip(1) {
            exc += amp_h * (w0 * (h as f64) + ((h * h) as f64) * 0.17).sin();
        }
        exc /= h_norm;

        let mut sig = exc * 0.45;
        for k in 0..4 {
            let o = b0[k] * exc - a1[k] * y1[k] - a2[k] * y2[k];
            y2[k] = y1[k];
            y1[k] = o;
            sig += p_wt[k] * o;
        }
        *out_s = clamp_f64(sig * amp * 2.2, -0.95, 0.95) as f32;
    }
    pcm
}

fn analyze_synth(name: &str, pcm: &[f32], sr: u32, gate: f64) -> (VgaResult, AudioData) {
    let ad = prepare_audio_from_pcm(
        pcm,
        sr,
        1,
        sr * 16,
        (pcm.len() as f64) / (sr as f64),
        "wav",
        "pcm_s16le",
    )
    .expect("prepare_audio_from_pcm failed");
    let res = analyze_audio(&ad, name, name, gate).expect("analyze_audio failed");
    (res, ad)
}

#[test]
fn test_i18n_and_ext_catalog_parity() {
    assert_eq!(VGA_APP_VERSION, "v2.0.0");
    assert_eq!(VGA_NUM_LANGS, 16);
    assert_eq!(lang_idx("en"), 0);
    assert_eq!(lang_idx("de_DE.UTF-8"), 1);
    assert_eq!(lang_idx("zh-CN"), 10);
    assert_eq!(lang_idx("ko_KR"), 11);
    assert_eq!(lang_idx("tr"), 12);
    assert_eq!(lang_idx("uk_UA"), 13);
    assert_eq!(lang_idx("sv-SE"), 14);
    assert_eq!(lang_idx("id_ID"), 15);
    assert_eq!(lang_idx("in_ID"), 15);
    assert_eq!(lang_idx("ua"), 13);
    assert_eq!(lang_idx("unknown"), 0);

    for (k, row) in VGA_UI_STRS.iter().enumerate() {
        check_fmt_row_parity("VGA_UI_STRS", k, row);
        if k == U_RPT_FOOTER {
            for li in 0..VGA_NUM_LANGS {
                assert!(ui_str(li, k).contains("v2.0.0"));
            }
        }
    }
    for (k, row) in VGA_EXT_STRS.iter().enumerate() {
        check_fmt_row_parity("VGA_EXT_STRS", k, row);
    }
    for (li, &code) in VGA_LANG_CODES.iter().enumerate() {
        for p in 0..4 {
            assert!(!get_passage_title(code, p).is_empty());
            assert!(get_passage_body(code, p).len() > 20);
        }
        for d in 0..14 {
            assert!(!det_key_str(li, d).is_empty());
        }
        for ds in 0..DS_COUNT {
            assert!(!desk_str(li, ds).is_empty());
        }
    }
    check_fmt_row_parity("VGA_MEAS_FMT_PITCH_BEG", 0, &VGA_MEAS_FMT_PITCH_BEG);
    check_fmt_row_parity("VGA_PILLAR_SIB_LOW_BW", 0, &VGA_PILLAR_SIB_LOW_BW);
    check_fmt_row_parity("VGA_SUM_LINE1", 0, &VGA_SUM_LINE1);
    check_fmt_row_parity("VGA_SUM_PITCH_FMT", 0, &VGA_SUM_PITCH_FMT);
    check_fmt_row_parity("VGA_SUM_VTL_FMT", 0, &VGA_SUM_VTL_FMT);
    check_fmt_row_parity("VGA_DIAG_MALE_BASIC", 0, &VGA_DIAG_MALE_BASIC);
    check_fmt_row_parity("VGA_DIAG_NOISE_REDUCED", 0, &VGA_DIAG_NOISE_REDUCED);
    for (r, row) in VGA_WARN_TBL.iter().enumerate() {
        check_fmt_row_parity("VGA_WARN_TBL", r, row);
    }
    for (r, row) in VGA_DIAG_TBL.iter().enumerate() {
        check_fmt_row_parity("VGA_DIAG_TBL", r, row);
    }
    for (r, row) in VGA_VERDICT_TBL.iter().enumerate() {
        check_fmt_row_parity("VGA_VERDICT_TBL", r, row);
    }
    for (r, row) in VGA_CONF_TBL.iter().enumerate() {
        check_fmt_row_parity("VGA_CONF_TBL", r, row);
    }
    for (r, row) in VGA_PILLAR_NAME.iter().enumerate() {
        check_fmt_row_parity("VGA_PILLAR_NAME", r, row);
    }
    for (r, row) in VGA_PILLAR_NORMS.iter().enumerate() {
        check_fmt_row_parity("VGA_PILLAR_NORMS", r, row);
    }
    for (p, mat) in VGA_PILLAR_MSG.iter().enumerate() {
        for (b, row) in mat.iter().enumerate() {
            check_fmt_row_parity("VGA_PILLAR_MSG", p * 5 + b, row);
        }
    }
    for (r, row) in VGA_MD_LBL.iter().enumerate() {
        check_fmt_row_parity("VGA_MD_LBL", r, row);
    }
}

#[test]
fn test_session_formatters_and_exporters() {
    assert_eq!(fmt_mm_ss_tenths(0.0), "0:00.0");
    assert_eq!(fmt_mm_ss_tenths(-3.5), "0:00.0");
    assert_eq!(fmt_mm_ss_tenths(f64::NAN), "0:00.0");
    assert_eq!(fmt_mm_ss_tenths(59.94), "0:59.9");
    assert_eq!(fmt_mm_ss_tenths(59.96), "1:00.0");
    assert_eq!(fmt_mm2_ss_tenths(59.96), "01:00.0");
    assert_eq!(fmt_mm_ss_tenths(1e25), "5999:59.9");
    assert_eq!(fmt_mm2_ss_tenths(1e25), "5999:59.9");

    assert_eq!(hz_to_note(f64::NAN), "--");
    assert_eq!(hz_to_note(f64::INFINITY), "--");
    assert_eq!(hz_to_note(440.0), "A4");

    let pcm: Vec<i16> = (0..1000)
        .map(|i| ((2.0 * PI * 440.0 * (i as f64) / 44100.0).sin() * 16000.0) as i16)
        .collect();
    let wav = encode_wav_pcm16_mem(&pcm, 44100).expect("encode wav");
    assert_eq!(wav.len(), 44 + 2000);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..16], b"WAVEfmt ");
    assert_eq!(&wav[36..40], b"data");
    assert!(encode_wav_pcm16_mem(&[], 44100).is_none());
    assert!(encode_wav_pcm16_mem(&pcm, 0).is_none());

    let (pw, ph) = (128u32, 96u32);
    let mut bgra = vec![0u32; (pw * ph) as usize];
    for y in 0..ph {
        for x in 0..pw {
            let r = (x * 255 / pw) as u8;
            let g = (y * 255 / ph) as u8;
            let b = (((x ^ y) * 3) & 0xFF) as u8;
            bgra[(y * pw + x) as usize] =
                0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
        }
    }
    let png = encode_png_bgra_mem(&bgra, pw, ph).expect("encode png");
    assert!(png.len() > 64 && png.len() < (pw * ph * 4) as usize);
    assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    assert!(encode_png_bgra_mem(&bgra, 20000, 10).is_none());
}

#[test]
fn test_dsp_coaching_accuracy_and_regressions() {
    // 1. Female voice
    let fem_pcm = synth_voice_clip(44100, 3.2, 220.0, 820.0, 2050.0, 2980.0, 4050.0, 7800.0, 1.35, 0.22);
    let (r_fem, ad_fem) = analyze_synth("female_test.wav", &fem_pcm, 44100, 1.0);
    assert!(r_fem.female_pct > 72.0, "female_pct={}", r_fem.female_pct);
    assert!((208.0..=232.0).contains(&r_fem.f0_median), "f0={}", r_fem.f0_median);
    assert!(r_fem.vtl_cm > 12.5 && r_fem.vtl_cm < 15.6, "vtl={}", r_fem.vtl_cm);
    assert!(r_fem.sibilant_cog_hz > 6700.0, "sib={}", r_fem.sibilant_cog_hz);

    let (raw16, bst16) = build_playable_pcm16_pair(&ad_fem, 90).expect("playable pair");
    assert_eq!(raw16.len(), ad_fem.x44.len());
    let counted = count_voiced_sec_i16(&raw16, 44100, 0.25, 1.0);
    assert!(counted > 1.2 && counted < 3.2, "counted={counted}");
    let max_raw = raw16.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    let max_bst = bst16.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    assert!(max_bst >= max_raw);

    // Clone JSON byte-for-byte parity
    let r_clone = r_fem.clone();
    assert_eq!(
        format_json(&r_fem, "de", "combined", "female", 12.3, true),
        format_json(&r_clone, "de", "combined", "female", 12.3, true)
    );

    // Markdown filename & metadata sanitization
    let mut r_inj = r_clone.clone();
    r_inj.filename = "clip`inj|col\n# fake.wav".into();
    r_inj.format_name = "wav`bad\n".into();
    r_inj.codec = "pcm|bad".into();
    let md_inj = format_markdown_ex(&r_inj, "en", "beginner", "female", 5.0, "2026-12-08\n#bad");
    assert!(!md_inj.contains("\n# fake.wav"));
    assert!(md_inj.contains("`clip_inj_col # fake.wav`"));
    assert!(md_inj.contains("wav_bad "));
    assert!(md_inj.contains("pcm_bad"));
    assert!(!md_inj.contains("\n#bad"));

    // 16 languages x 3 identities coaching & markdown
    for &code in &VGA_LANG_CODES {
        for id in ["female", "male", "nonbinary"] {
            let items = build_coaching(&r_clone, id, code, 6);
            assert!((3..=6).contains(&items.len()));
            for it in &items {
                assert!(!it.title.is_empty() && !it.what_to_do.is_empty());
            }
        }
        let md = format_markdown_ex(&r_clone, code, "combined", "female", 10.0, "2026-12-23 12:00:00");
        assert!(md.contains("v2.0.0") && md.contains("2026-12-23 12:00:00"));
    }

    // 2. Male voice
    let male_pcm = synth_voice_clip(44100, 3.2, 112.0, 520.0, 1380.0, 2420.0, 3350.0, 5400.0, 0.95, 0.35);
    let (r_male, _) = analyze_synth("male_test.wav", &male_pcm, 44100, 1.0);
    assert!(r_male.male_pct > 72.0, "male_pct={}", r_male.male_pct);
    assert!((103.0..=121.0).contains(&r_male.f0_median), "male f0={}", r_male.f0_median);
    assert!(r_male.vtl_cm > 16.2 && r_male.vtl_cm < 19.5, "male vtl={}", r_male.vtl_cm);
    assert!(r_male.sibilant_cog_hz > 4200.0 && r_male.sibilant_cog_hz < 6400.0);

    // 3. Androgynous / Overlap voice
    let nb_pcm = synth_voice_clip(44100, 3.0, 162.0, 650.0, 1640.0, 2690.0, 3680.0, 6500.0, 1.15, 0.35);
    let (r_nb, _) = analyze_synth("overlap_test.wav", &nb_pcm, 44100, 1.0);
    assert!((153.0..=171.0).contains(&r_nb.f0_median));
    assert!((25.0..=75.0).contains(&r_nb.female_pct));

    // 4. High-F0 Female (285 Hz) formant separation guard
    let hi_pcm = synth_voice_clip(44100, 2.6, 285.0, 840.0, 2100.0, 3050.0, 4120.0, 0.0, 1.25, 0.35);
    let (r_hi, _) = analyze_synth("high_f0_test.wav", &hi_pcm, 44100, 1.0);
    assert!((270.0..=300.0).contains(&r_hi.f0_median));
    assert!(r_hi.f1_median > 550.0, "High-F0 F1 locked onto F0: {}", r_hi.f1_median);

    // 5. 95 Hz Low-Male live vs offline octave parity + live denoiser
    let mut low_pcm = synth_voice_clip(44100, 2.8, 95.0, 500.0, 1320.0, 2380.0, 3300.0, 0.0, 0.95, 0.35);
    let snap = eval_live_buffer(&low_pcm, 44100, 1.0);
    assert!((86.0..=105.0).contains(&snap.f0_median), "Live 95Hz jump: {}", snap.f0_median);
    let mut nrng: u32 = 0xCAFE_BABE;
    let lead_n = (44100.0 * 0.35) as usize;
    for (i, s) in low_pcm.iter_mut().enumerate() {
        nrng = nrng.wrapping_mul(1664525).wrapping_add(1013904223);
        let hiss = (((nrng >> 8) as f64 / 8_388_608.0) - 1.0) * 0.02;
        if i < lead_n {
            *s = hiss as f32;
        } else {
            *s = clamp_f64((*s as f64) + hiss, -0.98, 0.98) as f32;
        }
    }
    let _ = denoise_live_pcm_f32(&mut low_pcm, 44100);
    assert!(low_pcm.iter().all(|v| v.is_finite()));
    let (r_low, _) = analyze_synth("low_95hz.wav", &low_pcm, 44100, 1.0);
    assert!((86.0..=105.0).contains(&r_low.f0_median));

    // 6. Dead-room ADC dither (-72 dBFS) and stationary hum rejection
    let ns = 44100 * 3;
    let mut dither = vec![0.0f32; ns];
    for (i, s) in dither.iter_mut().enumerate() {
        nrng = nrng.wrapping_mul(1664525).wrapping_add(1013904223);
        let hum = 0.00018 * (2.0 * PI * 100.0 * (i as f64) / 44100.0).sin();
        let lsb = (((nrng >> 8) as f64 / 8_388_608.0) - 1.0) * 0.00006;
        *s = (hum + lsb) as f32;
    }
    assert!(prepare_audio_from_pcm(&dither, 44100, 1, 705600, 3.0, "wav", "pcm_s16le").is_err());
    let dither16: Vec<i16> = dither.iter().map(|&v| (v * 32767.0).round() as i16).collect();
    assert_eq!(count_voiced_sec_i16(&dither16, 44100, 0.0, 1.0), 0.0);

    for (i, s) in dither.iter_mut().enumerate() {
        nrng = nrng.wrapping_mul(1664525).wrapping_add(1013904223);
        let hiss = (((nrng >> 8) as f64 / 8_388_608.0) - 1.0) * 0.0030;
        let hum = 0.0008 * (2.0 * PI * 100.0 * (i as f64) / 44100.0).sin();
        *s = (hiss + hum) as f32;
    }
    if let Ok(ad_hum) = prepare_audio_from_pcm(&dither, 44100, 1, 705600, 3.0, "wav", "pcm_s16le") {
        assert!(ad_hum.gain_applied_db <= 34.5);
        assert!(analyze_audio(&ad_hum, "hum.wav", "hum.wav", 1.0).is_err());
    }

    // 7. Quiet distant-mic speech (-38 dBFS)
    let mut qpcm = synth_voice_clip(44100, 3.0, 215.0, 740.0, 1980.0, 2940.0, 3980.0, 7200.0, 1.30, 0.35);
    for s in &mut qpcm {
        *s *= 0.014;
    }
    let (r_quiet, _) = analyze_synth("quiet_female.wav", &qpcm, 44100, 1.0);
    assert!(r_quiet.female_pct > 70.0 && (205.0..=225.0).contains(&r_quiet.f0_median));
}

#[test]
fn test_v152_to_v154_regressions_and_decoders() {
    // 0.25s at 96k/192k + +Inf boost guard
    for sr_hi in [96_000u32, 192_000u32] {
        let n_hi = (sr_hi / 4) as usize;
        let hi: Vec<f32> = (0..n_hi)
            .map(|i| 0.25 * (2.0 * PI * 200.0 * (i as f64) / (sr_hi as f64)).sin() as f32)
            .collect();
        let mut ad = prepare_audio_from_pcm(&hi, sr_hi, 1, 0, 0.25, "wav", "pcm_f32").expect("hi sr");
        assert!(ad.x16.len() >= 4000);
        ad.x44[5] = f64::INFINITY;
        let (_, pb) = build_playable_pcm16_pair(&ad, 10).expect("inf boost");
        assert!(pb.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0) > 1000);
    }

    // NaN/Inf JSON & Markdown scrubbing
    let mut r_nan = VgaResult {
        filename: "nan_test.wav".into(),
        format_name: "wav".into(),
        codec: "pcm_s16le".into(),
        orig_sr: 44100,
        orig_ch: 1,
        female_pct: f64::NAN,
        male_pct: f64::INFINITY,
        f0_median: f64::NAN,
        f0_mean: f64::NEG_INFINITY,
        vtl_cm: f64::NAN,
        f1_median: f64::NAN,
        f2_median: f64::INFINITY,
        has_h1_h2: true,
        h1_h2_median_db: f64::NAN,
        sibilant_frames: 8,
        sibilant_cog_hz: f64::NAN,
        hnr_median_db: f64::NEG_INFINITY,
        snr_db: f64::NAN,
        total_duration_s: f64::INFINITY,
        analyzed_duration_s: f64::NAN,
        voiced_duration_s: f64::NAN,
        ..VgaResult::default()
    };
    let jnan = format_json(&r_nan, "en", "beginner", "female", f64::NAN, true);
    assert!(jnan.contains("\"processing_time_ms\": 0.0,"));
    assert!(jnan.contains("\"f1_median\": null,"));
    for bad in ["NaN", "Infinity", ": nan", ": inf"] {
        assert!(!jnan.contains(bad), "JSON contained {bad}");
    }
    for md in [
        format_markdown_ex(&r_nan, "en", "combined", "female", f64::NAN, "2026-12-23"),
        format_markdown_dated(&r_nan, "de", "combined", f64::INFINITY, "2026-12-23"),
    ] {
        for bad in ["NaN", "Infinity", "nan%", "inf%", "nan Hz", "inf Hz"] {
            assert!(!md.contains(bad), "MD contained {bad}");
        }
    }

    // YIN tau_min rising shoulder (228 Hz weak H1 + strong 456 Hz H2) & 105 Hz H5 valley floor
    let sig_228: Vec<f64> = (0..2048)
        .map(|i| {
            let t = (i as f64) / 16000.0;
            0.15 * (2.0 * PI * 228.0 * t).sin() + 1.0 * (2.0 * PI * 456.0 * t).sin()
        })
        .collect();
    let y228 = yin_pitch_track(&sig_228, 16000, 160, 480, 36, 267, 4);
    assert!((221.0..=235.0).contains(&y228.f0[1]), "228Hz shoulder f0={}", y228.f0[1]);

    let sig_105: Vec<f64> = (0..2048)
        .map(|i| {
            let t = (i as f64) / 16000.0;
            0.45 * (2.0 * PI * 105.0 * t).sin()
                + 0.35 * (2.0 * PI * 210.0 * t).sin()
                + 0.25 * (2.0 * PI * 315.0 * t).sin()
                + 1.0 * (2.0 * PI * 525.0 * t).sin()
        })
        .collect();
    let y105 = yin_pitch_track(&sig_105, 16000, 160, 480, 36, 267, 4);
    assert!((103.5..=106.5).contains(&y105.f0[1]) && y105.ap[1] < 0.05);

    // Bandwidth None x44 & 180Hz-only check
    let x16_sub: Vec<f64> = (0..8000)
        .map(|i| 0.3 * (2.0 * PI * 180.0 * (i as f64) / 16000.0).sin())
        .collect();
    let bw_none = estimate_bandwidth(None, &x16_sub, 44100);
    assert!(bw_none > 0 && bw_none <= 8000);
    let x44_low: Vec<f64> = (0..22050)
        .map(|i| 0.3 * (2.0 * PI * 180.0 * (i as f64) / 44100.0).sin())
        .collect();
    assert!(estimate_bandwidth(Some(&x44_low), &x16_sub, 44100) <= 4000);

    // Nonbinary breathy+fry coaching in es/fr/ja/ru must not emit female 210 Hz card, and Pillar 2 >= 5000 Hz threshold
    r_nan = VgaResult {
        f0_median: 160.0,
        vtl_cm: 15.8,
        effective_bandwidth_hz: 4500,
        has_h1_h2: true,
        h1_h2_median_db: 8.5,
        vocal_fry_pct: 9.0,
        ..VgaResult::default()
    };
    r_nan.scores.has_prob[0] = true;
    r_nan.scores.probs[0] = 0.50;
    r_nan.scores.has_prob[1] = true;
    r_nan.scores.probs[1] = 0.50;
    r_nan.scores.has_prob[3] = true;
    r_nan.scores.probs[3] = 0.85;
    for l in ["es", "fr", "ja", "ru"] {
        let ci = build_coaching(&r_nan, "nonbinary", l, 6);
        let gl = ci.iter().find(|c| c.key == "glottal").expect("missing glottal");
        assert!(!gl.exercise_steps.contains("210") && !gl.what_to_do.contains("210"));
    }
    assert_eq!(build_pillar_text(&r_nan, 1, "en", "beginner").status, ui_str(0, U_LIMITED));
    r_nan.effective_bandwidth_hz = 5000;
    assert_eq!(build_pillar_text(&r_nan, 1, "en", "beginner").status, ui_str(0, U_ACTIVE));

    // Multi-data-chunk WAV + truncated WAVE_FORMAT_EXTENSIBLE + fuzzing
    let c1_samps = 12000usize;
    let c2_samps = 12000usize;
    let mut mw = Vec::new();
    let total_len = 12 + 24 + (8 + c1_samps * 2) + (8 + 8) + (8 + c2_samps * 2);
    mw.extend_from_slice(b"RIFF");
    mw.extend_from_slice(&((total_len - 8) as u32).to_le_bytes());
    mw.extend_from_slice(b"WAVEfmt ");
    mw.extend_from_slice(&16u32.to_le_bytes());
    mw.extend_from_slice(&1u16.to_le_bytes());
    mw.extend_from_slice(&1u16.to_le_bytes());
    mw.extend_from_slice(&44100u32.to_le_bytes());
    mw.extend_from_slice(&88200u32.to_le_bytes());
    mw.extend_from_slice(&2u16.to_le_bytes());
    mw.extend_from_slice(&16u16.to_le_bytes());
    mw.extend_from_slice(b"data");
    mw.extend_from_slice(&((c1_samps * 2) as u32).to_le_bytes());
    for i in 0..c1_samps {
        let s = ((2.0 * PI * 220.0 * (i as f64) / 44100.0).sin() * 16000.0) as i16;
        mw.extend_from_slice(&s.to_le_bytes());
    }
    mw.extend_from_slice(b"JUNK");
    mw.extend_from_slice(&8u32.to_le_bytes());
    mw.extend_from_slice(&[0u8; 8]);
    mw.extend_from_slice(b"data");
    mw.extend_from_slice(&((c2_samps * 2) as u32).to_le_bytes());
    for i in 0..c2_samps {
        let s = ((2.0 * PI * 220.0 * ((c1_samps + i) as f64) / 44100.0).sin() * 16000.0) as i16;
        mw.extend_from_slice(&s.to_le_bytes());
    }
    let mad = decode_memory_file(&mw, "multi_data.wav").expect("multi-data wav");
    assert_eq!(mad.x44.len(), c1_samps + c2_samps);

    // Truncated 28-byte WAVE_FORMAT_EXTENSIBLE must fail
    let mut ext_wav = [0u8; 64];
    ext_wav[0..4].copy_from_slice(b"RIFF");
    ext_wav[4..8].copy_from_slice(&56u32.to_le_bytes());
    ext_wav[8..16].copy_from_slice(b"WAVEfmt ");
    ext_wav[16..20].copy_from_slice(&28u32.to_le_bytes());
    ext_wav[20..22].copy_from_slice(&0xFFFEu16.to_le_bytes());
    ext_wav[22..24].copy_from_slice(&1u16.to_le_bytes());
    ext_wav[24..28].copy_from_slice(&44100u32.to_le_bytes());
    ext_wav[28..32].copy_from_slice(&88200u32.to_le_bytes());
    ext_wav[32..34].copy_from_slice(&2u16.to_le_bytes());
    ext_wav[34..36].copy_from_slice(&16u16.to_le_bytes());
    ext_wav[36..38].copy_from_slice(&10u16.to_le_bytes());
    ext_wav[44..46].copy_from_slice(&1u16.to_le_bytes());
    ext_wav[48..52].copy_from_slice(b"data");
    ext_wav[52..56].copy_from_slice(&8u32.to_le_bytes());
    assert!(try_decode_wav(&ext_wav).is_none());

    // Random fuzz payloads never panic
    let exts = ["rand.wav", "rand.mp3", "rand.flac", "rand.ogg", "rand.m4a"];
    let mut rng = 0x9E37_79B9u32;
    for iter in 0..80 {
        let rlen = (iter * 7) % 512;
        let mut rbuf = vec![0u8; rlen];
        for b in &mut rbuf {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            *b = (rng >> 24) as u8;
        }
        let _ = decode_memory_file(&rbuf, exts[iter % exts.len()]);
    }
}

#[test]
fn test_pass1_security_and_edge_regressions() {
    // 1. Crafted Symphonia OOM metadata/container headers must be rejected without panic/OOM
    // Malformed ID3v2 header claiming huge 256 MiB tag on tiny file
    let mut bad_id3 = vec![b'I', b'D', b'3', 4, 0, 0, 0x7F, 0x7F, 0x7F, 0x7F];
    bad_id3.extend_from_slice(&[0u8; 32]);
    assert!(decode_memory_file(&bad_id3, "bad_id3.mp3").is_err());

    // Crafted FLAC with Picture(6) block claiming 16 MB on tiny file
    let mut bad_flac = Vec::from(&b"fLaC"[..]);
    bad_flac.extend_from_slice(&[0x06, 0xFF, 0xFF, 0xFF]); // Picture block, 16 MiB
    bad_flac.extend_from_slice(&[0u8; 24]);
    assert!(decode_memory_file(&bad_flac, "bad_pic.flac").is_err());

    // Crafted MP4 with huge stsz sample count (0x7FFF_FFFF)
    let mut bad_mp4 = Vec::new();
    bad_mp4.extend_from_slice(&20u32.to_be_bytes());
    bad_mp4.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    bad_mp4.extend_from_slice(&20u32.to_be_bytes());
    bad_mp4.extend_from_slice(b"stsz");
    bad_mp4.extend_from_slice(&0u32.to_be_bytes()); // version/flags
    bad_mp4.extend_from_slice(&0u32.to_be_bytes()); // sample_size = 0 (variable)
    bad_mp4.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes()); // huge sample_count
    assert!(decode_memory_file(&bad_mp4, "bad_stsz.m4a").is_err());

    // Crafted MKV EBML with malformed 0x00 VINT / huge size
    let mut bad_mkv = vec![0x1A, 0x45, 0xDF, 0xA3, 0x00, 0xFF, 0xFF, 0xFF];
    bad_mkv.extend_from_slice(&[0u8; 16]);
    assert!(decode_memory_file(&bad_mkv, "bad.mkv").is_err());

    // Crafted OGG page containing Vorbis comment claiming 2 GiB vendor string
    let mut bad_ogg = Vec::from(&b"OggS"[..]);
    bad_ogg.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 20]);
    bad_ogg.extend_from_slice(b"\x03vorbis");
    bad_ogg.extend_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
    bad_ogg.extend_from_slice(&[0u8; 9]);
    assert!(decode_memory_file(&bad_ogg, "bad_comment.ogg").is_err());

    // 2. fmt_c_template width/precision OOM cap & negative-zero normalization
    let big_w = fmt_c_template("%999999999d", &[FmtArg::Int(7)]);
    assert!(big_w.len() <= 64 && big_w.ends_with('7'));
    let big_p = fmt_c_template("%.999999999f", &[FmtArg::Float(1.5)]);
    assert!(big_p.len() <= 32 && big_p.starts_with("1.5"));
    assert_eq!(fmt_c_template("%.2f", &[FmtArg::Float(-0.0001)]), "0.00");
    assert_eq!(fmt_c_template("%+.1f", &[FmtArg::Float(-0.001)]), "+0.0");
    assert_eq!(fmt_c_template("%.0f", &[FmtArg::Float(-0.001)]), "0");

    // 3. DSP NaN / degenerate parameter resilience
    let nan_pcm = vec![f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, 0.2, -0.2];
    let _ = prepare_audio_from_pcm(&nan_pcm, 44100, 1, 0, 0.01, "wav", "pcm_f32");
    let mut dn_buf = vec![f64::NAN, f64::INFINITY, 0.1, -0.1, 0.0, 0.0, 0.0, 0.0];
    spectral_denoise_f64(&mut dn_buf, 16000);
    assert!(dn_buf.iter().all(|v| v.is_finite()));
    let mut dn_full = vec![0.01f64; 16000];
    for (i, s) in dn_full.iter_mut().enumerate().skip(4000) {
        *s = 0.25 * (2.0 * PI * 200.0 * (i as f64) / 16000.0).sin();
    }
    dn_full[100] = f64::NAN;
    dn_full[5000] = f64::INFINITY;
    spectral_denoise_f64(&mut dn_full, 16000);
    assert!(dn_full.iter().all(|v| v.is_finite()));
    let y_empty = yin_pitch_track(&[0.1; 1024], 0, 160, 480, 36, 267, 4);
    assert!(y_empty.f0.len() == 4 && y_empty.f0.iter().all(|&v| v < 0.0));
    let y_inv = yin_pitch_track(&[0.1; 1024], 16000, 160, 480, 300, 100, 4);
    assert!(y_inv.f0.len() == 4 && y_inv.f0.iter().all(|&v| v < 0.0));
    let y_nan = yin_pitch_track(&[f64::NAN; 1024], 16000, 160, 480, 36, 267, 4);
    assert!(y_nan.rms.iter().all(|v| v.is_finite()));

    // 4. JSON / Markdown scrubbing of -0.0, huge f64, bidi overrides, and date injection
    let mut r_edge = VgaResult {
        filename: "clip\u{202E}exe\u{0085}test.wav".into(),
        format_name: "wav".into(),
        codec: "pcm_s16le".into(),
        orig_sr: 44100,
        orig_ch: 1,
        female_pct: -0.001,
        male_pct: 100.0,
        f0_median: 1e308,
        f0_min: 100.0,
        f0_max: 200.0,
        snr_db: -0.001,
        total_duration_s: -0.0001,
        h1_h2_median_db: -0.0001,
        has_h1_h2: true,
        ..VgaResult::default()
    };
    r_edge.scores.has_prob[0] = true;
    r_edge.scores.probs[0] = 2.5; // out-of-range
    r_edge.scores.norm_weights[0] = -3.0; // negative weight
    let j = format_json(&r_edge, "en", "combined", "female", -0.0001, true);
    for bad in [": inf", ": -inf", "Infinity", "NaN", ": nan", ": -0.0"] {
        assert!(!j.contains(bad), "JSON leaked {bad} in:\n{j}");
    }
    assert!(j.contains("\"processing_time_ms\": 0.0,"));
    assert!(j.contains("\"f0_median\": 0.0,"));
    let md = format_markdown_ex(&r_edge, "en", "combined", "female", -0.001, "2026-12-23\u{202E}`[x](http://x)");
    assert!(
        !md.contains('\u{202E}')
            && !md.contains('\u{0085}')
            && !md.replace("+/-0.0", "").contains("-0.0"),
        "Bad MD:\n{md}"
    );
    assert!(md.contains("`2026-12-23_[x](http://x)`"));
    assert!(!md.contains("1000000000000000000"));
}

#[test]
fn test_pass2_container_and_dsp_security_regressions() {
    // 1. Leading-byte bypass attempt before crafted ID3 / FLAC / MP4 / OGG must be rejected
    let mut lead_id3 = vec![0x00, b'I', b'D', b'3', 3, 0, 0, 0, 0, 0, 32];
    lead_id3.extend_from_slice(&[0u8; 40]);
    assert!(decode_memory_file(&lead_id3, "lead_id3.mp3").is_err());

    let mut lead_flac = vec![0x00, b'f', b'L', b'a', b'C', 0x86, 0x00, 0x00, 0x10];
    lead_flac.extend_from_slice(&[0xFF; 20]);
    assert!(decode_memory_file(&lead_flac, "lead.flac").is_err());

    // 2. FLAC with 256 Padding blocks + crafted Picture block #257 (missing saw_last within cap) must fail
    let mut flac_256 = Vec::from(&b"fLaC"[..]);
    flac_256.extend_from_slice(&[0x00, 0x00, 0x00, 34]); // StreamInfo
    flac_256.extend_from_slice(&[0u8; 34]);
    for _ in 0..256 {
        flac_256.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]); // Padding len 0
    }
    flac_256.extend_from_slice(&[0x86, 0x00, 0x00, 0x10]); // Last block = Picture
    flac_256.extend_from_slice(&[0xFF; 16]);
    assert!(decode_memory_file(&flac_256, "pad256.flac").is_err());

    // 3. MP4 with constant stsz sample_size = 0x7FFF_FFFF (2 GiB OOM vector) must fail
    let mut mp4_big_sample = Vec::new();
    mp4_big_sample.extend_from_slice(&20u32.to_be_bytes());
    mp4_big_sample.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_big_sample.extend_from_slice(&20u32.to_be_bytes());
    mp4_big_sample.extend_from_slice(b"stsz");
    mp4_big_sample.extend_from_slice(&0u32.to_be_bytes());
    mp4_big_sample.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes()); // constant huge sample_size
    mp4_big_sample.extend_from_slice(&1u32.to_be_bytes());
    assert!(decode_memory_file(&mp4_big_sample, "big_stsz.m4a").is_err());

    // 4. MP4 with truncated hdlr (< 24 bytes) must fail
    let mut mp4_bad_hdlr = Vec::new();
    mp4_bad_hdlr.extend_from_slice(&20u32.to_be_bytes());
    mp4_bad_hdlr.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_bad_hdlr.extend_from_slice(&12u32.to_be_bytes());
    mp4_bad_hdlr.extend_from_slice(b"hdlr\x00\x00\x00\x00");
    assert!(decode_memory_file(&mp4_bad_hdlr, "bad_hdlr.m4a").is_err());

    // Helper: valid non-empty MKV EBML header (DocType = "matroska") so tests reach deep MKV validators
    let valid_mkv_ebml = | | -> Vec<u8> {
        let mut h = Vec::new();
        // EBML (1A 45 DF A3), dlen = 11 (0x8B): DocType (42 82) len=8 (0x88) "matroska"
        h.extend_from_slice(&[0x1A, 0x45, 0xDF, 0xA3, 0x8B, 0x42, 0x82, 0x88]);
        h.extend_from_slice(b"matroska");
        h
    };
    let make_ogg_page = |hdr_type: u8, serial: u32, seq: u32, segs: &[u8], payload: &[u8]| -> Vec<u8> {
        use symphonia::core::checksum::Crc32;
        use symphonia::core::io::Monitor;
        let mut p = Vec::with_capacity(27 + segs.len() + payload.len());
        p.extend_from_slice(b"OggS");
        p.push(0); // version
        p.push(hdr_type);
        p.extend_from_slice(&0u64.to_le_bytes()); // granule
        p.extend_from_slice(&serial.to_le_bytes());
        p.extend_from_slice(&seq.to_le_bytes());
        p.extend_from_slice(&0u32.to_le_bytes()); // crc placeholder
        p.push(segs.len() as u8);
        p.extend_from_slice(segs);
        p.extend_from_slice(payload);
        let mut crc = Crc32::new(0);
        crc.process_buf_bytes(&p);
        let c = crc.crc().to_le_bytes();
        p[22..26].copy_from_slice(&c);
        p
    };

    // 5. MKV with A_FLAC whose CodecPrivate starts with Padding(1) instead of StreamInfo(0) (infinite loop vector)
    let mut mkv_flac_loop = valid_mkv_ebml();
    let mut te = Vec::new();
    te.extend_from_slice(&[0x86, 0x86]); // CodecID len 6
    te.extend_from_slice(b"A_FLAC");
    te.extend_from_slice(&[0x63, 0xA2, 0x88]); // CodecPrivate len 8
    te.extend_from_slice(b"fLaC\x01\x00\x00\x00");
    let mut tracks = Vec::new();
    tracks.push(0xAE);
    tracks.push(0x80 | (te.len() as u8));
    tracks.extend_from_slice(&te);
    mkv_flac_loop.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_flac_loop.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tracks.len() as u8)]);
    mkv_flac_loop.extend_from_slice(&tracks);
    assert!(decode_memory_file(&mkv_flac_loop, "flac_loop.mkv").is_err());

    // 6. MKV with EBML lacing negative delta wraparound OOM vector
    let mut mkv_bad_lace = valid_mkv_ebml();
    mkv_bad_lace.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF, 0x1F, 0x43, 0xB6, 0x75, 0xFF]);
    // SimpleBlock (A3) len=9: track=1(0x81), ts=0(0,0), flags=0x06(EBML lacing), n_stored=2, size0=1(0x81), delta=-63(0x80 -> 0-63=-63 -> negative!)
    mkv_bad_lace.extend_from_slice(&[0xA3, 0x89, 0x81, 0x00, 0x00, 0x06, 0x02, 0x81, 0x80, 0x00, 0x00]);
    assert!(decode_memory_file(&mkv_bad_lace, "bad_lace.mkv").is_err());

    // 7. OGG Vorbis comment with base64 METADATA_BLOCK_PICTURE claiming huge mime_len (with valid CRC-32!)
    let mut vorbis_id = Vec::from(&b"\x01vorbis"[..]);
    vorbis_id.extend_from_slice(&[0u8; 23]);
    let mut ogg_pic = make_ogg_page(0x02, 1, 0, &[30], &vorbis_id);
    let comment = b"METADATA_BLOCK_PICTURE=AAAAAP////8=";
    let mut cpkt = Vec::from(&b"\x03vorbis"[..]);
    cpkt.extend_from_slice(&0u32.to_le_bytes()); // vendor len 0
    cpkt.extend_from_slice(&1u32.to_le_bytes()); // 1 comment
    cpkt.extend_from_slice(&(comment.len() as u32).to_le_bytes());
    cpkt.extend_from_slice(comment);
    cpkt.push(1);
    ogg_pic.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[cpkt.len() as u8], &cpkt));
    assert!(decode_memory_file(&ogg_pic, "bad_pic.ogg").is_err());

    // 8. YIN lagged-window finite 1e200 overflow must NOT leak NaN or bogus f0
    let mut x_ovf = vec![0.0f64; 1024];
    for (i, s) in x_ovf.iter_mut().enumerate().take(480) {
        *s = 0.25 * (2.0 * PI * 200.0 * (i as f64) / 16000.0).sin();
    }
    x_ovf[520] = 1e200;
    let y_ovf = yin_pitch_track(&x_ovf, 16000, 160, 480, 36, 267, 1);
    assert!(y_ovf.f0[0] < 0.0 && y_ovf.ap[0].is_finite() && y_ovf.ap[0] == 1.0);
}

#[test]
fn test_pass3_and_pass4_hardening_and_compat_regressions() {
    let valid_mkv_ebml = || -> Vec<u8> {
        let mut h = Vec::new();
        h.extend_from_slice(&[0x1A, 0x45, 0xDF, 0xA3, 0x8B, 0x42, 0x82, 0x88]);
        h.extend_from_slice(b"matroska");
        h
    };
    let make_ogg_page = |hdr_type: u8, serial: u32, seq: u32, segs: &[u8], payload: &[u8]| -> Vec<u8> {
        use symphonia::core::checksum::Crc32;
        use symphonia::core::io::Monitor;
        let mut p = Vec::with_capacity(27 + segs.len() + payload.len());
        p.extend_from_slice(b"OggS");
        p.push(0);
        p.push(hdr_type);
        p.extend_from_slice(&0u64.to_le_bytes());
        p.extend_from_slice(&serial.to_le_bytes());
        p.extend_from_slice(&seq.to_le_bytes());
        p.extend_from_slice(&0u32.to_le_bytes());
        p.push(segs.len() as u8);
        p.extend_from_slice(segs);
        p.extend_from_slice(payload);
        let mut crc = Crc32::new(0);
        crc.process_buf_bytes(&p);
        let c = crc.crc().to_le_bytes();
        p[22..26].copy_from_slice(&c);
        p
    };

    // 1. fmt_c_template must NOT swallow literal "% " followed by s/d/f/i/u/g
    assert_eq!(
        fmt_c_template("100% sin conexión: %s", &[FmtArg::Str("OK")]),
        "100% sin conexión: OK"
    );
    assert_eq!(
        fmt_c_template("100% female · 0% male (%d)", &[FmtArg::Int(5)]),
        "100% female · 0% male (5)"
    );

    // 2. MP4 nested sz32 == 0 hdlr must be rejected (16-EB OOM underflow vector)
    let mut mp4_sz0 = Vec::new();
    mp4_sz0.extend_from_slice(&20u32.to_be_bytes());
    mp4_sz0.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_sz0.extend_from_slice(&44u32.to_be_bytes());
    mp4_sz0.extend_from_slice(b"moov");
    mp4_sz0.extend_from_slice(&0u32.to_be_bytes()); // sz32 == 0 nested inside moov!
    mp4_sz0.extend_from_slice(b"hdlr");
    mp4_sz0.extend_from_slice(&[0u8; 28]);
    assert!(decode_memory_file(&mp4_sz0, "sz0_hdlr.m4a").is_err());

    // 3. MKV EBML lacing with 0xFF first size byte must be rejected (valid EBML header so lacing check runs!)
    let mut mkv_ff_lace = valid_mkv_ebml();
    mkv_ff_lace.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF, 0x1F, 0x43, 0xB6, 0x75, 0xFF]);
    let mut blk = vec![0x81, 0x00, 0x00, 0x06, 0x01, 0xFF];
    blk.extend_from_slice(&[0u8; 140]);
    mkv_ff_lace.push(0xA3);
    mkv_ff_lace.push(0x40);
    mkv_ff_lace.push(blk.len() as u8);
    mkv_ff_lace.extend_from_slice(&blk);
    assert!(decode_memory_file(&mkv_ff_lace, "ff_lace.mkv").is_err());

    // 4. MKV TimestampScale > u32::MAX must be rejected (valid EBML header so TimestampScale check runs!)
    let mut mkv_big_ts = valid_mkv_ebml();
    mkv_big_ts.extend_from_slice(&[
        0x18, 0x53, 0x80, 0x67, 0xFF,
        0x15, 0x49, 0xA9, 0x66, 0x89, // Info len 9
        0x2A, 0xD7, 0xB1, 0x85, 0x01, 0x00, 0x00, 0x00, 0x00, // TimestampScale = 2^32
    ]);
    assert!(decode_memory_file(&mkv_big_ts, "big_ts.mkv").is_err());

    // 5. Raw ADTS 0xFFF9 + 0xFFF1 offset-7 buffer must NOT panic with step_by(0)
    let bad_adts = [
        0xFF, 0xF9, 0x00, 0x00, 0x00, 0xE0, 0x00,
        0xFF, 0xF1, 0x4C, 0x80, 0x00, 0xE0, 0xFC,
        0x00, 0x00,
    ];
    assert!(decode_memory_file(&bad_adts, "bad_adts.aac").is_err());

    // 6. AIFF COMM zero sample rate must NOT panic in TimeBase::new(1, 0)
    let mut bad_aiff = Vec::new();
    bad_aiff.extend_from_slice(b"FORM");
    bad_aiff.extend_from_slice(&30u32.to_be_bytes());
    bad_aiff.extend_from_slice(b"AIFFCOMM");
    bad_aiff.extend_from_slice(&18u32.to_be_bytes());
    bad_aiff.extend_from_slice(&1u16.to_be_bytes()); // ch=1
    bad_aiff.extend_from_slice(&100u32.to_be_bytes()); // frames
    bad_aiff.extend_from_slice(&16u16.to_be_bytes()); // bits
    bad_aiff.extend_from_slice(&[0u8; 10]); // sr = 0.0
    assert!(decode_memory_file(&bad_aiff, "zero_sr.aiff").is_err());

    // 7. Vorbis comment Unicode Kelvin sign U+212A METADATA_BLOCK_PICTURE bypass (with valid OGG CRC-32!)
    let mut vorbis_id = Vec::from(&b"\x01vorbis"[..]);
    vorbis_id.extend_from_slice(&[0u8; 23]);
    let comment = "METADATA_BLOC\u{212A}_PICTURE=AAAAAP////8=".as_bytes();
    let mut cpkt = Vec::from(&b"\x03vorbis"[..]);
    cpkt.extend_from_slice(&0u32.to_le_bytes());
    cpkt.extend_from_slice(&1u32.to_le_bytes());
    cpkt.extend_from_slice(&(comment.len() as u32).to_le_bytes());
    cpkt.extend_from_slice(comment);
    cpkt.push(1);
    let mut ogg_k = make_ogg_page(0x02, 1, 0, &[30], &vorbis_id);
    ogg_k.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[cpkt.len() as u8], &cpkt));
    assert!(decode_memory_file(&ogg_k, "kelvin_pic.ogg").is_err());

    // 8. Pass-4: OGG multiplexed OpusHead + malicious OpusTags (comment_len = 0xFFFF_FFFF) must NOT OOM
    let mut flac_bos = Vec::from(&b"\x7FFLAC\x01\x00\x00\x00fLaC"[..]);
    flac_bos.extend_from_slice(&[0x80, 0x00, 0x00, 34]); // StreamInfo last=1
    flac_bos.extend_from_slice(&[0u8; 34]);
    let mut opus_head = Vec::from(&b"OpusHead"[..]);
    opus_head.extend_from_slice(&[1, 1, 0, 0, 0x80, 0xBB, 0, 0, 0, 0, 0]);
    let mut opus_tags = Vec::from(&b"OpusTags"[..]);
    opus_tags.extend_from_slice(&0u32.to_le_bytes()); // vendor len 0
    opus_tags.extend_from_slice(&1u32.to_le_bytes()); // 1 comment
    opus_tags.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // 4 GiB comment_len!
    let mut ogg_opus_oom = make_ogg_page(0x02, 1, 0, &[flac_bos.len() as u8], &flac_bos);
    ogg_opus_oom.extend_from_slice(&make_ogg_page(0x02, 2, 0, &[opus_head.len() as u8], &opus_head));
    ogg_opus_oom.extend_from_slice(&make_ogg_page(0x00, 2, 1, &[opus_tags.len() as u8], &opus_tags));
    assert!(decode_memory_file(&ogg_opus_oom, "opus_oom.ogg").is_err());

    // 9. Pass-4: OGG duplicate page sequence number (seq == prev_seq) continuation bypass must be rejected
    let mut ogg_dup_seq = make_ogg_page(0x02, 1, 0, &[flac_bos.len() as u8], &flac_bos);
    let mut bad_flac_hdr = vec![0x04, 0x00, 0x00, 0xFF]; // FLAC VorbisComment metadata packet
    bad_flac_hdr.extend_from_slice(&0u32.to_le_bytes());
    bad_flac_hdr.extend_from_slice(&1u32.to_le_bytes());
    bad_flac_hdr.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // 4 GiB OOM!
    bad_flac_hdr.resize(255, 0);
    ogg_dup_seq.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[255], &bad_flac_hdr));
    ogg_dup_seq.extend_from_slice(&make_ogg_page(0x01, 1, 1, &[1], &[0x01])); // duplicate seq=1!
    assert!(decode_memory_file(&ogg_dup_seq, "dup_seq.ogg").is_err());

    // 10. Pass-4: MKV NUL-terminated CodecID "A_FLAC\0" & child-master 0xE1 shadowing must NOT hang
    let mut mkv_nul_flac = valid_mkv_ebml();
    let mut te_nul = Vec::new();
    te_nul.extend_from_slice(&[0x86, 0x87]); // CodecID len 7 = "A_FLAC\0"
    te_nul.extend_from_slice(b"A_FLAC\0");
    te_nul.extend_from_slice(&[0x63, 0xA2, 0x88]);
    te_nul.extend_from_slice(b"fLaC\x01\x00\x00\x00");
    let mut tr_nul = vec![0xAE, 0x80 | (te_nul.len() as u8)];
    tr_nul.extend_from_slice(&te_nul);
    mkv_nul_flac.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_nul_flac.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tr_nul.len() as u8)]);
    mkv_nul_flac.extend_from_slice(&tr_nul);
    assert!(decode_memory_file(&mkv_nul_flac, "nul_flac.mkv").is_err());

    let mut mkv_shadow = valid_mkv_ebml();
    let mut te_sh = Vec::new();
    te_sh.extend_from_slice(&[0x86, 0x86]);
    te_sh.extend_from_slice(b"A_FLAC");
    te_sh.extend_from_slice(&[0x63, 0xA2, 0x88]);
    te_sh.extend_from_slice(b"fLaC\x01\x00\x00\x00");
    // Child master Audio (0xE1) attempting to shadow outer 0x86 with "OTHER"
    te_sh.extend_from_slice(&[0xE1, 0x87, 0x86, 0x85]);
    te_sh.extend_from_slice(b"OTHER");
    let mut tr_sh = vec![0xAE, 0x80 | (te_sh.len() as u8)];
    tr_sh.extend_from_slice(&te_sh);
    mkv_shadow.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_shadow.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tr_sh.len() as u8)]);
    mkv_shadow.extend_from_slice(&tr_sh);
    assert!(decode_memory_file(&mkv_shadow, "shadow_flac.mkv").is_err());

    // 11. Pass-4/Pass-5: MP4 v2 lpcm exact layout (+32..+40 f64 sr, +40..+44 num_ch, +60..+64 fpp)
    let build_mp4_v2_lpcm = |sr: f64, num_ch: u32, fpp: u32| -> Vec<u8> {
        let mut lpcm_entry = Vec::new();
        lpcm_entry.extend_from_slice(&72u32.to_be_bytes()); // 8 + 64
        lpcm_entry.extend_from_slice(b"lpcm");
        lpcm_entry.extend_from_slice(&[0u8; 8]); // +0..+8 reserved + data_ref
        lpcm_entry.extend_from_slice(&2u16.to_be_bytes()); // +8..+10 version = 2
        lpcm_entry.extend_from_slice(&[0u8; 18]); // +10..+28 rest of v0 header
        lpcm_entry.extend_from_slice(&72u32.to_be_bytes()); // +28..+32 sizeOfStructOnly
        lpcm_entry.extend_from_slice(&sr.to_be_bytes()); // +32..+40 sample_rate (f64)
        lpcm_entry.extend_from_slice(&num_ch.to_be_bytes()); // +40..+44 num_channels
        lpcm_entry.extend_from_slice(&0x7F00_0000u32.to_be_bytes()); // +44..+48 reserved
        lpcm_entry.extend_from_slice(&64u32.to_be_bytes()); // +48..+52 bits_per_sample
        lpcm_entry.extend_from_slice(&1u32.to_be_bytes()); // +52..+56 lpcm_flags = F64LE
        lpcm_entry.extend_from_slice(&8u32.to_be_bytes()); // +56..+60 bytes_per_packet
        lpcm_entry.extend_from_slice(&fpp.to_be_bytes()); // +60..+64 lpcm_frames_per_packet
        let mut mp4 = Vec::new();
        mp4.extend_from_slice(&20u32.to_be_bytes());
        mp4.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
        let stsd_sz = (16 + lpcm_entry.len()) as u32;
        mp4.extend_from_slice(&(8 + stsd_sz).to_be_bytes());
        mp4.extend_from_slice(b"moov");
        mp4.extend_from_slice(&stsd_sz.to_be_bytes());
        mp4.extend_from_slice(b"stsd");
        mp4.extend_from_slice(&0u32.to_be_bytes());
        mp4.extend_from_slice(&1u32.to_be_bytes());
        mp4.extend_from_slice(&lpcm_entry);
        mp4
    };
    // Valid v2 LPCM (44100.0 Hz, 2 ch, fpp=1) MUST pass validate_mp4_boxes (regression check for +40 offset)
    assert!(test_validate_mp4_boxes(&build_mp4_v2_lpcm(44100.0, 2, 1)));
    // Malicious v2 LPCM (fpp = 0xFFFF_FFFF) MUST fail validation & decode
    let mp4_lpcm = build_mp4_v2_lpcm(44100.0, 26, 0xFFFF_FFFF);
    assert!(!test_validate_mp4_boxes(&mp4_lpcm));
    assert!(decode_memory_file(&mp4_lpcm, "lpcm_oom.m4a").is_err());

    // 12. Pass-4: MP4 esds ESDescriptor url flag (0x40) trailing sibling 0x04->0x05 overread must be rejected
    let mut esds_body = vec![0, 0, 0, 0]; // fullbox
    // 0x03 ES_DescrTag, len=24: ES_ID(2) + flags=0x40(1) + url_len=5 + url(5) + 0x04(len=13, 13 bytes)
    esds_body.extend_from_slice(&[0x03, 24, 0, 1, 0x40, 5, b'a', b'b', b'c', b'd', b'e', 0x04, 13]);
    esds_body.extend_from_slice(&[0u8; 13]);
    // Sibling 0x04 -> 0x05 claiming 268 MiB
    esds_body.extend_from_slice(&[0x04, 20]);
    esds_body.extend_from_slice(&[0u8; 13]);
    esds_body.extend_from_slice(&[0x05, 0xFF, 0xFF, 0xFF, 0x7F, 0, 0]);
    let mut mp4_esds = Vec::new();
    mp4_esds.extend_from_slice(&20u32.to_be_bytes());
    mp4_esds.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    let esds_sz = (8 + esds_body.len()) as u32;
    mp4_esds.extend_from_slice(&(8 + esds_sz).to_be_bytes());
    mp4_esds.extend_from_slice(b"moov");
    mp4_esds.extend_from_slice(&esds_sz.to_be_bytes());
    mp4_esds.extend_from_slice(b"esds");
    mp4_esds.extend_from_slice(&esds_body);
    assert!(decode_memory_file(&mp4_esds, "esds_overread.m4a").is_err());

    // 13. Pass-5: MP4 esds SLConfigDescriptor (0x06) length mismatch smuggling 0x04->0x05 (256 MiB) must be rejected
    let mut esds_sl = vec![0, 0, 0, 0]; // fullbox
    // 0x03 ES_DescrTag: ES_ID(2) + flags=0(1) + 0x06(len=20, 0x02 + smuggled 0x04->0x05) + benign 0x04(len=13)
    let mut es_inner = vec![0, 1, 0, 0x06, 23, 0x02, 0x04, 20];
    es_inner.extend_from_slice(&[0u8; 13]);
    es_inner.extend_from_slice(&[0x05, 0xFF, 0xFF, 0xFF, 0x7F, 0, 0]);
    es_inner.extend_from_slice(&[0x04, 13]);
    es_inner.extend_from_slice(&[0u8; 13]);
    esds_sl.push(0x03);
    esds_sl.push(es_inner.len() as u8);
    esds_sl.extend_from_slice(&es_inner);
    let mut mp4_sl = Vec::new();
    mp4_sl.extend_from_slice(&20u32.to_be_bytes());
    mp4_sl.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    let sl_sz = (8 + esds_sl.len()) as u32;
    mp4_sl.extend_from_slice(&(8 + sl_sz).to_be_bytes());
    mp4_sl.extend_from_slice(b"moov");
    mp4_sl.extend_from_slice(&sl_sz.to_be_bytes());
    mp4_sl.extend_from_slice(b"esds");
    mp4_sl.extend_from_slice(&esds_sl);
    assert!(!test_validate_mp4_boxes(&mp4_sl));
    assert!(decode_memory_file(&mp4_sl, "esds_sl_smuggle.m4a").is_err());

    // 14. Pass-5: MKV A_VORBIS CodecPrivate with pkt0.len() > 30 smuggling an unvalidated setup packet must be rejected
    let mut mkv_v_smug = valid_mkv_ebml();
    let mut v_priv = vec![2u8]; // 3 Xiph-laced packets
    let mut pkt0_smug = Vec::from(&b"\x01vorbis"[..]);
    pkt0_smug.extend_from_slice(&[0u8; 23]); // 30-byte ident
    pkt0_smug.extend_from_slice(b"\x05vorbis\x00\x42\x43\x56"); // smuggled trailing setup bytes!
    let pkt1_ok: &[u8] = &[3, b'v', b'o', b'r', b'b', b'i', b's', 0, 0, 0, 0, 0, 0, 0, 0, 1];
    let pkt2_ok: &[u8] = &[5, b'v', b'o', b'r', b'b', b'i', b's', 0];
    v_priv.push(pkt0_smug.len() as u8);
    v_priv.push(pkt1_ok.len() as u8);
    v_priv.extend_from_slice(&pkt0_smug);
    v_priv.extend_from_slice(pkt1_ok);
    v_priv.extend_from_slice(pkt2_ok);
    let mut te_v = Vec::new();
    te_v.extend_from_slice(&[0x86, 0x88]);
    te_v.extend_from_slice(b"A_VORBIS");
    te_v.extend_from_slice(&[0x63, 0xA2, 0x80 | (v_priv.len() as u8)]);
    te_v.extend_from_slice(&v_priv);
    let mut tr_v = vec![0xAE, 0x80 | (te_v.len() as u8)];
    tr_v.extend_from_slice(&te_v);
    mkv_v_smug.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_v_smug.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tr_v.len() as u8)]);
    mkv_v_smug.extend_from_slice(&tr_v);
    assert!(decode_memory_file(&mkv_v_smug, "vorbis_pkt0_smuggle.mkv").is_err());

    // 15. Pass-5: QuickTime trak -> udta -> non-FullBox meta MUST pass validate_mp4_boxes
    let mut qt_mp4 = Vec::new();
    qt_mp4.extend_from_slice(&20u32.to_be_bytes());
    qt_mp4.extend_from_slice(b"ftypqt  \x00\x00\x02\x00qt  ");
    // moov -> trak -> udta -> meta (8-byte header + 2 non-FullBox bytes = 10 bytes, which would fail FullBox rem<4)
    let meta_box = [0, 0, 0, 10, b'm', b'e', b't', b'a', 0xAB, 0xCD];
    let udta_sz = (8 + meta_box.len()) as u32;
    let trak_sz = 8 + udta_sz;
    let moov_sz = 8 + trak_sz;
    qt_mp4.extend_from_slice(&moov_sz.to_be_bytes());
    qt_mp4.extend_from_slice(b"moov");
    qt_mp4.extend_from_slice(&trak_sz.to_be_bytes());
    qt_mp4.extend_from_slice(b"trak");
    qt_mp4.extend_from_slice(&udta_sz.to_be_bytes());
    qt_mp4.extend_from_slice(b"udta");
    qt_mp4.extend_from_slice(&meta_box);
    assert!(test_validate_mp4_boxes(&qt_mp4));

    // 16. Pass-6: 16-byte MKV with VINT crossing enclosing master cur_end must NOT underflow/panic
    let mkv_oob = [0x1A, 0x45, 0xDF, 0xA3, 0x81, 0xA3, 0x40, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(decode_memory_file(&mkv_oob, "cur_end_oob.mkv").is_err());

    // 17. Pass-6: MKV nested unknown-size Segment (18 53 80 67 FF) inside TrackEntry must be rejected
    let mut mkv_nest_seg = valid_mkv_ebml();
    let mut te_ns = Vec::new();
    te_ns.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]); // nested unknown-size Segment inside TrackEntry!
    te_ns.extend_from_slice(&[0x86, 0x86]);
    te_ns.extend_from_slice(b"A_FLAC");
    te_ns.extend_from_slice(&[0x63, 0xA2, 0x88]);
    te_ns.extend_from_slice(b"fLaC\x01\x00\x00\x00");
    let mut tr_ns = vec![0xAE, 0x80 | (te_ns.len() as u8)];
    tr_ns.extend_from_slice(&te_ns);
    mkv_nest_seg.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_nest_seg.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tr_ns.len() as u8)]);
    mkv_nest_seg.extend_from_slice(&tr_ns);
    assert!(decode_memory_file(&mkv_nest_seg, "nested_seg.mkv").is_err());

    // 18. Pass-6: MP4 container with 1..=7 trailing bytes (mdia / ilst) must be rejected (AtomIterator overread)
    let mut mp4_trail = Vec::new();
    mp4_trail.extend_from_slice(&20u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    // moov -> trak -> mdia with 3 trailing bytes (size 11)
    mp4_trail.extend_from_slice(&27u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"moov");
    mp4_trail.extend_from_slice(&19u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"trak");
    mp4_trail.extend_from_slice(&11u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"mdia\x00\x00\x00");
    assert!(!test_validate_mp4_boxes(&mp4_trail));
    assert!(decode_memory_file(&mp4_trail, "trail_mdia.m4a").is_err());

    let mut mp4_ilst_trail = Vec::new();
    mp4_ilst_trail.extend_from_slice(&20u32.to_be_bytes());
    mp4_ilst_trail.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_ilst_trail.extend_from_slice(&23u32.to_be_bytes());
    mp4_ilst_trail.extend_from_slice(b"meta\x00\x00\x00\x00");
    mp4_ilst_trail.extend_from_slice(&11u32.to_be_bytes());
    mp4_ilst_trail.extend_from_slice(b"ilst\x00\x00\x00");
    assert!(!test_validate_mp4_boxes(&mp4_ilst_trail));

    // 19. Pass-7/Pass-8: MKV SeekHead deduplication & 128-target cap (with structurally valid Tags child)
    let build_mkv_with_seeks = |n_seeks: usize, target_id: u32| -> Vec<u8> {
        let mut mkv = valid_mkv_ebml();
        // Each Seek (4D BB) = 3B header + 7B SeekID + 4B SeekPosition = 14B
        let sh_body_len = n_seeks * 14;
        // 2-byte VINT for SeekHead payload length (supports up to 16382 bytes)
        let sh_hdr_len = 4 + 2; // 11 4D 9B 74 + 2-byte VINT
        let tags_off = (sh_hdr_len + sh_body_len) as u16;
        let mut sh_body = Vec::with_capacity(sh_body_len);
        let id_bytes = target_id.to_be_bytes();
        let off_bytes = tags_off.to_be_bytes();
        for _ in 0..n_seeks {
            // Seek (4D BB) len=12 (0x8C): SeekID (53 AB 84 <4B>) + SeekPosition (53 AC 82 <2B>) = 12B -> total 15B
            sh_body.extend_from_slice(&[0x4D, 0xBB, 0x8C]);
            sh_body.extend_from_slice(&[0x53, 0xAB, 0x84]);
            sh_body.extend_from_slice(&id_bytes);
            sh_body.extend_from_slice(&[0x53, 0xAC, 0x82]);
            sh_body.extend_from_slice(&off_bytes);
        }
        // Recompute exact tags_off with 15B per Seek and patch SeekPosition bytes
        let real_off = ((sh_hdr_len + sh_body.len()) as u16).to_be_bytes();
        for k in 0..n_seeks {
            let p = k * 15 + 13;
            sh_body[p] = real_off[0];
            sh_body[p + 1] = real_off[1];
        }
        mkv.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]); // Segment unknown size
        let bl = sh_body.len() as u16;
        mkv.extend_from_slice(&[0x11, 0x4D, 0x9B, 0x74, 0x40 | ((bl >> 8) as u8), (bl & 0xFF) as u8]);
        mkv.extend_from_slice(&sh_body);
        // Structurally valid Tags (12 54 C3 67) -> Tag (73 73) -> Void (EC 80)
        mkv.extend_from_slice(&[0x12, 0x54, 0xC3, 0x67, 0x85, 0x73, 0x73, 0x82, 0xEC, 0x80]);
        mkv
    };
    // Positive baseline: 1 valid Seek to Tags MUST pass validate_ebml_stream
    assert!(test_validate_ebml_stream(&build_mkv_with_seeks(1, 0x1254C367)));
    // Negative: 2 duplicate Seeks to the same Tags child MUST be rejected by seen_seek_targets
    let mkv_dup_seek = build_mkv_with_seeks(2, 0x1254C367);
    assert!(!test_validate_ebml_stream(&mkv_dup_seek));
    assert!(decode_memory_file(&mkv_dup_seek, "dup_seek_tags.mkv").is_err());
    // Negative: 129 Seeks (even to non-parsed Cluster IDs) MUST hit the 128-target cap
    assert!(!test_validate_ebml_stream(&build_mkv_with_seeks(129, 0x1F43B675)));

    // 20. Pass-7: Empty MP4 stsd (rem == 8, count == 1) + sibling mp4a -> esds (268 MiB) must be rejected
    let mut mp4_empty_stsd = Vec::new();
    mp4_empty_stsd.extend_from_slice(&20u32.to_be_bytes());
    mp4_empty_stsd.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    // stsd (16 bytes: header 8 + fullbox 4 + count=1 4) followed by sibling mp4a box
    let mut sib_mp4a = Vec::new();
    sib_mp4a.extend_from_slice(&36u32.to_be_bytes());
    sib_mp4a.extend_from_slice(b"mp4a");
    sib_mp4a.extend_from_slice(&[0u8; 28]);
    let stbl_sz = (8 + 16 + sib_mp4a.len()) as u32;
    mp4_empty_stsd.extend_from_slice(&(8 + stbl_sz).to_be_bytes());
    mp4_empty_stsd.extend_from_slice(b"moov");
    mp4_empty_stsd.extend_from_slice(&stbl_sz.to_be_bytes());
    mp4_empty_stsd.extend_from_slice(b"stbl");
    mp4_empty_stsd.extend_from_slice(&16u32.to_be_bytes());
    mp4_empty_stsd.extend_from_slice(b"stsd");
    mp4_empty_stsd.extend_from_slice(&0u32.to_be_bytes()); // fullbox
    mp4_empty_stsd.extend_from_slice(&1u32.to_be_bytes()); // count = 1, 0 child bytes!
    mp4_empty_stsd.extend_from_slice(&sib_mp4a);
    assert!(!test_validate_mp4_boxes(&mp4_empty_stsd));
    assert!(decode_memory_file(&mp4_empty_stsd, "empty_stsd.m4a").is_err());

    // 21. Pass-7: Vorbis setup packet with 128 x 65,536 ordered-VQ codebooks (~200 MB amp) must be rejected
    let mut big_setup = Vec::from(&b"\x05vorbis"[..]);
    big_setup.push(127); // cb_count = 128
    // Minimal 1-codebook bit pattern repeated via byte-aligned LSB bit writer
    let mut bits: Vec<u8> = Vec::new();
    let mut bit_acc = 0u64;
    let mut bit_n = 0u32;
    let mut push_bits = |val: u64, n: u32| {
        assert!(n <= 56);
        bit_acc |= (val & ((1u64 << n) - 1)) << bit_n;
        bit_n += n;
        while bit_n >= 8 {
            bits.push((bit_acc & 0xFF) as u8);
            bit_acc >>= 8;
            bit_n -= 8;
        }
    };
    for _ in 0..128 {
        push_bits(0x564342, 24); // sync
        push_bits(4, 16);        // dims = 4
        push_bits(65_536, 24);   // entries = 65_536 (128 * 65_536 = 8M > 131_072!)
        push_bits(1, 1);         // ordered = 1
        push_bits(15, 5);        // cur_len = 16
        push_bits(65_536, 17);   // num = 65_536 (ilog(65536) = 17)
        push_bits(1, 4);         // lookup_type = 1
        push_bits(0, 32);        // min
        push_bits(0, 32);        // delta
        push_bits(0, 4);         // val_bits = 1
        push_bits(0, 1);         // seq_p
        push_bits(0, 16);        // 16 x 1-bit multiplicands
    }
    if bit_n > 0 {
        bits.push((bit_acc & 0xFF) as u8);
    }
    big_setup.extend_from_slice(&bits);
    let mut ogg_cb_amp = make_ogg_page(0x02, 1, 0, &[30], &vorbis_id);
    let empty_comment: &[u8] = &[3, b'v', b'o', b'r', b'b', b'i', b's', 0, 0, 0, 0, 0, 0, 0, 0, 1];
    ogg_cb_amp.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[empty_comment.len() as u8], empty_comment));
    let mut segs_s = vec![255u8; big_setup.len() / 255];
    segs_s.push((big_setup.len() % 255) as u8);
    ogg_cb_amp.extend_from_slice(&make_ogg_page(0x00, 1, 2, &segs_s, &big_setup));
    assert!(decode_memory_file(&ogg_cb_amp, "vorbis_cb_amp.ogg").is_err());
}
