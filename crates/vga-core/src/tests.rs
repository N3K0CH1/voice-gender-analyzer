//! Granular, parallel pure-Rust unit, DSP, i18n, decoder, and security regression suite.
//! Split into fine-grained `#[test]` functions so Cargo executes the entire core suite
//! across all CPU cores in sub-second wall time.

use std::f64::consts::PI;

use crate::coaching::*;
use crate::conditioning::*;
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

fn valid_mkv_ebml() -> Vec<u8> {
    let mut h = Vec::new();
    h.extend_from_slice(&[0x1A, 0x45, 0xDF, 0xA3, 0x8B, 0x42, 0x82, 0x88]);
    h.extend_from_slice(b"matroska");
    h
}

fn make_ogg_page(hdr_type: u8, serial: u32, seq: u32, segs: &[u8], payload: &[u8]) -> Vec<u8> {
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
}

// =========================================================================
// 1. Localization & Catalog Tests
// =========================================================================

#[test]
fn test_i18n_lang_routing_and_enums() {
    assert_eq!(VGA_APP_VERSION, concat!("v", env!("CARGO_PKG_VERSION")));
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
    assert_eq!(Lang::from_str_lossy("de_DE"), Lang::De);
    assert_eq!(CoachingGoal::from_str_lossy("nonbinary"), CoachingGoal::Nonbinary);
    assert_eq!(ExplanationMode::from_str_lossy("expert"), ExplanationMode::Expert);
}

#[test]
fn test_i18n_ui_and_ext_printf_parity() {
    let collect16 = |f: &dyn Fn(usize) -> &'static str| -> [&'static str; 16] {
        std::array::from_fn(f)
    };
    for k in 0..U_KEY_COUNT {
        let row = collect16(&|li| ui_str(li, k));
        check_fmt_row_parity("VGA_UI_STRS", k, &row);
        if k == U_RPT_FOOTER {
            for li in 0..VGA_NUM_LANGS {
                assert!(ui_str(li, k).contains(VGA_APP_VERSION));
                assert!(ui_str(li, k).contains("N3K0CH1"));
            }
        }
    }
    for k in 0..X_EXT_COUNT {
        let row = collect16(&|li| ext_str(li, k));
        check_fmt_row_parity("VGA_EXT_STRS", k, &row);
    }
}

#[test]
fn test_i18n_passages_and_desktop_strings() {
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
}

#[test]
fn test_i18n_verdict_pillar_diag_md_parity() {
    let collect16 = |f: &dyn Fn(usize) -> &'static str| -> [&'static str; 16] {
        std::array::from_fn(f)
    };
    check_fmt_row_parity("VGA_MEAS_FMT_PITCH_BEG", 0, &collect16(&meas_fmt_pitch_beg));
    check_fmt_row_parity("VGA_PILLAR_SIB_LOW_BW", 0, &collect16(&pillar_sib_low_bw));
    check_fmt_row_parity("VGA_SUM_LINE1", 0, &collect16(&sum_line1));
    check_fmt_row_parity("VGA_SUM_PITCH_FMT", 0, &collect16(&sum_pitch_fmt));
    check_fmt_row_parity("VGA_SUM_VTL_FMT", 0, &collect16(&sum_vtl_fmt));
    check_fmt_row_parity("VGA_DIAG_MALE_BASIC", 0, &collect16(&diag_male_basic));
    check_fmt_row_parity("VGA_DIAG_NOISE_REDUCED", 0, &collect16(&diag_noise_reduced));
    for r in 0..3 {
        check_fmt_row_parity("VGA_WARN_TBL", r, &collect16(&|li| warn_str(r, li)));
    }
    for r in 0..9 {
        check_fmt_row_parity("VGA_DIAG_TBL", r, &collect16(&|li| diag_str(r, li)));
    }
    for (r, code) in ["v_likely_f", "v_leaning_f", "v_likely_m", "v_leaning_m", "v_ambiguous"]
        .iter()
        .enumerate()
    {
        check_fmt_row_parity("VGA_VERDICT_TBL", r, &collect16(&|li| tr_verdict(code, VGA_LANG_CODES[li])));
    }
    for (r, code) in ["c_high", "c_mod", "c_low"].iter().enumerate() {
        check_fmt_row_parity("VGA_CONF_TBL", r, &collect16(&|li| tr_conf(code, VGA_LANG_CODES[li])));
    }
    for r in 0..5 {
        check_fmt_row_parity("VGA_PILLAR_NAME", r, &collect16(&|li| pillar_name(r, li)));
        check_fmt_row_parity("VGA_PILLAR_NORMS", r, &collect16(&|li| pillar_norms(r, li)));
        for b in 0..5 {
            check_fmt_row_parity("VGA_PILLAR_MSG", r * 5 + b, &collect16(&|li| pillar_msg(r, b, li)));
        }
    }
    for r in 0..6 {
        check_fmt_row_parity("VGA_MD_LBL", r, &collect16(&|li| md_lbl(r, li)));
    }
}

// =========================================================================
// 2. Formatters, WAV & PNG Binary Exporters
// =========================================================================

#[test]
fn test_session_time_and_note_formatters() {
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
}

#[test]
fn test_export_wav_pcm16_mem_and_guards() {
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
}

#[cfg(feature = "png-export")]
#[test]
fn test_export_png_rgb_and_rgba_roundtrip() {
    let (pw, ph) = (64u32, 48u32);
    let mut rgb = vec![0u8; (pw * ph * 3) as usize];
    for y in 0..ph {
        for x in 0..pw {
            let i = ((y * pw + x) * 3) as usize;
            rgb[i] = (x * 255 / pw) as u8;
            rgb[i + 1] = (y * 255 / ph) as u8;
            rgb[i + 2] = (((x ^ y) * 3) & 0xFF) as u8;
        }
    }
    let png_rgb = encode_png_rgb_mem(&rgb, pw, ph).expect("encode rgb png");
    assert_eq!(&png_rgb[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    assert!(encode_png_rgb_mem(&rgb, 20000, 10).is_none());

    // Decode RGB PNG back and verify exact dimensions + sample pixel
    let dec = png::Decoder::new(std::io::Cursor::new(&png_rgb));
    let mut reader = dec.read_info().expect("read rgb png");
    let mut out_rgb = vec![0u8; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out_rgb).expect("decode rgb png");
    assert_eq!((info.width, info.height), (pw, ph));
    assert_eq!(info.color_type, png::ColorType::Rgb);
    let sample_i = ((10 * pw + 20) * 3) as usize;
    assert_eq!(out_rgb[sample_i], (20 * 255 / pw) as u8);
    assert_eq!(out_rgb[sample_i + 1], (10 * 255 / ph) as u8);

    // True 32-bit RGBA PNG roundtrip preserving alpha=0 corners and semi-transparent interior
    let mut rgba = vec![0u8; (pw * ph * 4) as usize];
    for y in 0..ph {
        for x in 0..pw {
            let i = ((y * pw + x) * 4) as usize;
            let is_corner = (x < 4 || x >= pw - 4) && (y < 4 || y >= ph - 4);
            rgba[i] = 99;
            rgba[i + 1] = 102;
            rgba[i + 2] = 241;
            rgba[i + 3] = if is_corner { 0 } else { 200 };
        }
    }
    let png_rgba = encode_png_rgba_mem(&rgba, pw, ph).expect("encode rgba png");
    let dec_a = png::Decoder::new(std::io::Cursor::new(&png_rgba));
    let mut r_a = dec_a.read_info().expect("read rgba png");
    let mut out_rgba = vec![0u8; r_a.output_buffer_size().unwrap()];
    let info_a = r_a.next_frame(&mut out_rgba).expect("decode rgba png");
    assert_eq!(info_a.color_type, png::ColorType::Rgba);
    assert_eq!(out_rgba[3], 0, "top-left corner must stay alpha=0");
    let mid_i = ((24 * pw + 32) * 4) as usize;
    assert_eq!(&out_rgba[mid_i..mid_i + 4], &[99, 102, 241, 200]);

    // Premultiplied RGBA unpremultiplication roundtrip
    let premul = vec![0u8, 0, 0, 0, 100, 50, 25, 128, 200, 150, 100, 255, 64, 64, 64, 128];
    let png_pm = encode_png_premul_rgba_mem(&premul, 2, 2).expect("encode premul png");
    let dec_pm = png::Decoder::new(std::io::Cursor::new(&png_pm));
    let mut r_pm = dec_pm.read_info().expect("read premul png");
    let mut out_pm = vec![0u8; r_pm.output_buffer_size().unwrap()];
    r_pm.next_frame(&mut out_pm).expect("decode premul png");
    assert_eq!(&out_pm[0..4], &[0, 0, 0, 0]);
    assert!(out_pm[4] >= 198 && out_pm[4] <= 200 && out_pm[7] == 128);
    assert_eq!(&out_pm[8..12], &[200, 150, 100, 255]);

    // Opaque RGBA -> 24-bit RGB roundtrip
    let png_op = encode_png_opaque_rgba_mem(&rgba, pw, ph).expect("encode opaque rgba png");
    let dec_op = png::Decoder::new(std::io::Cursor::new(&png_op));
    let mut r_op = dec_op.read_info().expect("read opaque png");
    let mut out_op = vec![0u8; r_op.output_buffer_size().unwrap()];
    let info_op = r_op.next_frame(&mut out_op).expect("decode opaque png");
    assert_eq!(info_op.color_type, png::ColorType::Rgb);
    assert_eq!(&out_op[0..3], &[99, 102, 241]);
}

#[test]
fn test_fmt_c_template_width_precision_and_percent_space() {
    let big_w = fmt_c_template("%999999999d", &[FmtArg::Int(7)]);
    assert!(big_w.len() <= 64 && big_w.ends_with('7'));
    let big_p = fmt_c_template("%.999999999f", &[FmtArg::Float(1.5)]);
    assert!(big_p.len() <= 32 && big_p.starts_with("1.5"));
    assert_eq!(fmt_c_template("%.2f", &[FmtArg::Float(-0.0001)]), "0.00");
    assert_eq!(fmt_c_template("%+.1f", &[FmtArg::Float(-0.001)]), "+0.0");
    assert_eq!(fmt_c_template("%.0f", &[FmtArg::Float(-0.001)]), "0");
    assert_eq!(
        fmt_c_template("100% sin conexión: %s", &[FmtArg::Str("OK")]),
        "100% sin conexión: OK"
    );
    assert_eq!(
        fmt_c_template("100% female · 0% male (%d)", &[FmtArg::Int(5)]),
        "100% female · 0% male (5)"
    );
}

// =========================================================================
// 3. Acoustic DSP Accuracy & Edge-Case Tests (Granular Parallel!)
// =========================================================================

#[test]
fn test_dsp_female_voice_and_playable_pair() {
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

    let r_clone = r_fem.clone();
    assert_eq!(
        format_json(&r_fem, "de", "combined", "female", 12.3, true),
        format_json(&r_clone, "de", "combined", "female", 12.3, true)
    );
}

#[test]
fn test_dsp_male_voice_accuracy() {
    let male_pcm = synth_voice_clip(44100, 3.2, 112.0, 520.0, 1380.0, 2420.0, 3350.0, 5400.0, 0.95, 0.35);
    let (r_male, _) = analyze_synth("male_test.wav", &male_pcm, 44100, 1.0);
    assert!(r_male.male_pct > 72.0, "male_pct={}", r_male.male_pct);
    assert!((103.0..=121.0).contains(&r_male.f0_median), "male f0={}", r_male.f0_median);
    assert!(r_male.vtl_cm > 16.2 && r_male.vtl_cm < 19.5, "male vtl={}", r_male.vtl_cm);
    assert!(r_male.sibilant_cog_hz > 4200.0 && r_male.sibilant_cog_hz < 6400.0);
}

#[test]
fn test_dsp_androgynous_overlap_voice() {
    let nb_pcm = synth_voice_clip(44100, 3.0, 162.0, 650.0, 1640.0, 2690.0, 3680.0, 6500.0, 1.15, 0.35);
    let (r_nb, _) = analyze_synth("overlap_test.wav", &nb_pcm, 44100, 1.0);
    assert!((153.0..=171.0).contains(&r_nb.f0_median));
    assert!((25.0..=75.0).contains(&r_nb.female_pct));
}

#[test]
fn test_dsp_high_f0_formant_separation() {
    let hi_pcm = synth_voice_clip(44100, 2.6, 285.0, 840.0, 2100.0, 3050.0, 4120.0, 0.0, 1.25, 0.35);
    let (r_hi, _) = analyze_synth("high_f0_test.wav", &hi_pcm, 44100, 1.0);
    assert!((270.0..=300.0).contains(&r_hi.f0_median));
    assert!(r_hi.f1_median > 550.0, "High-F0 F1 locked onto F0: {}", r_hi.f1_median);
}

#[test]
fn test_dsp_low_male_95hz_live_parity_and_denoise() {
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
}

#[test]
fn test_dsp_silence_dither_and_hum_rejection() {
    let mut nrng: u32 = 0xCAFE_BABE;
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
}

#[test]
fn test_dsp_quiet_distant_mic_speech() {
    let mut qpcm = synth_voice_clip(44100, 3.0, 215.0, 740.0, 1980.0, 2940.0, 3980.0, 7200.0, 1.30, 0.35);
    for s in &mut qpcm {
        *s *= 0.014;
    }
    let (r_quiet, _) = analyze_synth("quiet_female.wav", &qpcm, 44100, 1.0);
    assert!(r_quiet.female_pct > 70.0 && (205.0..=225.0).contains(&r_quiet.f0_median));
}

#[test]
fn test_dsp_hi_sr_96k_192k_and_inf_boost() {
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
}

#[test]
fn test_dsp_yin_shoulder_and_h5_valley() {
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
}

#[test]
fn test_dsp_bandwidth_estimation() {
    let x16_sub: Vec<f64> = (0..8000)
        .map(|i| 0.3 * (2.0 * PI * 180.0 * (i as f64) / 16000.0).sin())
        .collect();
    let bw_none = estimate_bandwidth(None, &x16_sub, 44100);
    assert!(bw_none > 0 && bw_none <= 8000);
    let x44_low: Vec<f64> = (0..22050)
        .map(|i| 0.3 * (2.0 * PI * 180.0 * (i as f64) / 44100.0).sin())
        .collect();
    assert!(estimate_bandwidth(Some(&x44_low), &x16_sub, 44100) <= 4000);
}

#[test]
fn test_dsp_nan_and_degenerate_inputs() {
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
}

#[test]
fn test_dsp_yin_finite_1e200_overflow_guard() {
    let mut x_ovf = vec![0.0f64; 1024];
    for (i, s) in x_ovf.iter_mut().enumerate().take(480) {
        *s = 0.25 * (2.0 * PI * 200.0 * (i as f64) / 16000.0).sin();
    }
    x_ovf[520] = 1e200;
    let y_ovf = yin_pitch_track(&x_ovf, 16000, 160, 480, 36, 267, 1);
    assert!(y_ovf.f0[0] < 0.0 && y_ovf.ap[0].is_finite() && y_ovf.ap[0] == 1.0);
}

#[test]
fn test_dsp_eval_live_buffer_bad_sr_and_short() {
    let tone = vec![0.25f32; 4096];
    let s0 = eval_live_buffer(&tone, 0, 1.0);
    assert_eq!(s0.voiced_count, 0);
    assert!(s0.cur_f0 <= 0.0);
    let s_low_sr = eval_live_buffer(&tone, 2000, 1.0);
    assert_eq!(s_low_sr.voiced_count, 0);
    let s_empty = eval_live_buffer(&[], 44100, 1.0);
    assert_eq!(s_empty.voiced_count, 0);
    let s_short = eval_live_buffer(&[0.2f32; 128], 44100, 1.0);
    assert_eq!(s_short.voiced_count, 0);
}

// =========================================================================
// 4. Coaching & Report Export Tests
// =========================================================================

#[test]
fn test_coaching_all_16_langs_3_goals_and_max_items() {
    let fem_pcm = synth_voice_clip(44100, 2.2, 220.0, 820.0, 2050.0, 2980.0, 4050.0, 7800.0, 1.35, 0.22);
    let (r_fem, _) = analyze_synth("coach_16lang.wav", &fem_pcm, 44100, 1.0);
    for &code in &VGA_LANG_CODES {
        for id in ["female", "male", "nonbinary"] {
            let items = build_coaching(&r_fem, id, code, 6);
            assert!((3..=6).contains(&items.len()));
            for it in &items {
                assert!(!it.title.is_empty() && !it.what_to_do.is_empty());
            }
            let capped = build_coaching(&r_fem, id, code, 3);
            assert_eq!(capped.len(), 3, "max_items=3 cap failed for {code}/{id}");
        }
        let md = format_markdown_ex(&r_fem, code, "combined", "female", 10.0, "2026-12-23 12:00:00");
        assert!(md.contains(VGA_APP_VERSION) && md.contains("2026-12-23 12:00:00"));
    }
    assert!(build_coaching(&r_fem, "", "en", 6).is_empty(), "opt-in privacy gate");
}

#[test]
fn test_coaching_nonbinary_glottal_and_pillar_bw_threshold() {
    let mut r = VgaResult {
        summary: VgaSummary {
            f0_median: 160.0,
            vtl_cm: 15.8,
            effective_bandwidth_hz: 4500,
            has_h1_h2: true,
            h1_h2_median_db: 8.5,
            vocal_fry_pct: 9.0,
            ..VgaSummary::default()
        },
        ..VgaResult::default()
    };
    r.scores.has_prob[0] = true;
    r.scores.probs[0] = 0.50;
    r.scores.has_prob[1] = true;
    r.scores.probs[1] = 0.50;
    r.scores.has_prob[3] = true;
    r.scores.probs[3] = 0.85;
    for l in ["es", "fr", "ja", "ru"] {
        let ci = build_coaching(&r, "nonbinary", l, 6);
        let gl = ci.iter().find(|c| c.key == "glottal").expect("missing glottal");
        assert!(!gl.exercise_steps.contains("210") && !gl.what_to_do.contains("210"));
    }
    assert_eq!(build_pillar_text(&r, 1, "en", "beginner").status, ui_str(0, U_LIMITED));
    r.effective_bandwidth_hz = 5000;
    assert_eq!(build_pillar_text(&r, 1, "en", "beginner").status, ui_str(0, U_ACTIVE));
}

#[test]
fn test_export_json_md_sanitization_and_nan_scrub() {
    let r_inj = VgaResult {
        filename: "clip`inj|col\n# fake.wav".into(),
        format_name: "wav`bad\n".into(),
        codec: "pcm|bad".into(),
        summary: VgaSummary {
            orig_sr: 44100,
            orig_ch: 1,
            female_pct: 80.0,
            male_pct: 20.0,
            ..VgaSummary::default()
        },
        ..VgaResult::default()
    };
    let md_inj = format_markdown_ex(&r_inj, "en", "beginner", "female", 5.0, "2026-12-08\n#bad");
    assert!(!md_inj.contains("\n# fake.wav"));
    assert!(md_inj.contains("`clip_inj_col # fake.wav`"));
    assert!(md_inj.contains("wav_bad "));
    assert!(md_inj.contains("pcm_bad"));
    assert!(!md_inj.contains("\n#bad"));

    let r_nan = VgaResult {
        filename: "nan_test.wav".into(),
        format_name: "wav".into(),
        codec: "pcm_s16le".into(),
        summary: VgaSummary {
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
            ..VgaSummary::default()
        },
        ..VgaResult::default()
    };
    let jnan = format_json(&r_nan, "en", "beginner", "female", f64::NAN, true);
    let parsed_nan: serde_json::Value =
        serde_json::from_str(&jnan).expect("format_json must always emit valid RFC 8259 JSON");
    assert_eq!(parsed_nan["processing_time_ms"].as_f64(), Some(0.0));
    assert!(parsed_nan["f1_median"].is_null());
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
}

#[test]
fn test_export_json_md_bidi_negzero_huge_f64() {
    let mut r_edge = VgaResult {
        filename: "clip\u{202E}exe\u{0085}test.wav".into(),
        format_name: "wav".into(),
        codec: "pcm_s16le".into(),
        summary: VgaSummary {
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
            ..VgaSummary::default()
        },
        ..VgaResult::default()
    };
    r_edge.scores.has_prob[0] = true;
    r_edge.scores.probs[0] = 2.5;
    r_edge.scores.norm_weights[0] = -3.0;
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

// =========================================================================
// 5. Decoders, Overflow, ADPCM, >90s Cap & Prefix Truncation Fuzzing
// =========================================================================

#[test]
fn test_decoder_wav_multi_data_chunk_and_extensible() {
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
}

#[test]
fn test_decoder_wav_overflow_and_long_clip_duration_cap() {
    // 1. Malformed WAV with 0xFFFF_FFFF chunk size must not panic or overflow
    let mut ovf = Vec::new();
    ovf.extend_from_slice(b"RIFF");
    ovf.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    ovf.extend_from_slice(b"WAVEfmt ");
    ovf.extend_from_slice(&16u32.to_le_bytes());
    ovf.extend_from_slice(&1u16.to_le_bytes());
    ovf.extend_from_slice(&1u16.to_le_bytes());
    ovf.extend_from_slice(&16000u32.to_le_bytes());
    ovf.extend_from_slice(&32000u32.to_le_bytes());
    ovf.extend_from_slice(&2u16.to_le_bytes());
    ovf.extend_from_slice(&16u16.to_le_bytes());
    ovf.extend_from_slice(b"data");
    ovf.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    ovf.extend_from_slice(&[0u8; 16]);
    assert!(decode_memory_file(&ovf, "ovf.wav").is_err());

    // 2. 95-second mono 16 kHz WAV verifies total_duration_s > 94.0 while analyzed buffer is capped at 90s
    let sr = 16000u32;
    let total_samps = (sr * 95) as usize;
    let pcm: Vec<i16> = (0..total_samps)
        .map(|i| ((2.0 * PI * 210.0 * (i as f64) / sr as f64).sin() * 14000.0) as i16)
        .collect();
    let wav95 = encode_wav_pcm16_mem(&pcm, sr).expect("wav 95s");
    let ad = decode_memory_file(&wav95, "long_95s.wav").expect("decode 95s wav");
    assert!((ad.total_duration_s - 95.0).abs() < 0.2, "dur={}", ad.total_duration_s);
    assert!(ad.x44.len() <= 44100 * 90 + 64, "x44 exceeded 90s cap: {}", ad.x44.len());
    assert_eq!(ad.bit_rate, sr * 16);
}

#[cfg(feature = "full-codecs")]
#[test]
fn test_decoder_ima_adpcm_wav() {
    // Construct a minimal valid mono 16 kHz IMA ADPCM (format tag 0x0011) WAV with 16 blocks (~0.5s)
    const STEP_TABLE: [i32; 89] = [
        7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60,
        66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371,
        408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878,
        2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845,
        8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086,
        29794, 32767,
    ];
    const INDEX_TABLE: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];

    let sr = 16000u32;
    let block_align = 256u16;
    let samples_per_block = 505u16; // 1 header sample + (256 - 4) * 2 nibbles
    let num_blocks = 16usize;
    let mut data_bytes = Vec::with_capacity(num_blocks * block_align as usize);
    let mut sample_idx = 0usize;
    let mut step_idx = 0i32;
    for _ in 0..num_blocks {
        let first = ((2.0 * PI * 220.0 * sample_idx as f64 / sr as f64).sin() * 14000.0) as i16;
        sample_idx += 1;
        let mut pred = first as i32;
        data_bytes.extend_from_slice(&first.to_le_bytes());
        data_bytes.push(step_idx as u8);
        data_bytes.push(0);
        for _ in 0..((block_align as usize - 4) * 2) {
            let target = ((2.0 * PI * 220.0 * sample_idx as f64 / sr as f64).sin() * 14000.0) as i32;
            sample_idx += 1;
            let step = STEP_TABLE[step_idx as usize];
            let mut diff = target - pred;
            let mut nibble = 0u8;
            if diff < 0 {
                nibble |= 8;
                diff = -diff;
            }
            let mut delta = step >> 3;
            if diff >= step { nibble |= 4; diff -= step; delta += step; }
            if diff >= (step >> 1) { nibble |= 2; diff -= step >> 1; delta += step >> 1; }
            if diff >= (step >> 2) { nibble |= 1; delta += step >> 2; }
            if (nibble & 8) != 0 { pred -= delta; } else { pred += delta; }
            pred = pred.clamp(-32768, 32767);
            step_idx = (step_idx + INDEX_TABLE[nibble as usize]).clamp(0, 88);
            if sample_idx.is_multiple_of(2) {
                data_bytes.push(nibble);
            } else {
                *data_bytes.last_mut().unwrap() |= nibble << 4;
            }
        }
    }

    let mut wav = Vec::new();
    let total_sz = 4 + (8 + 20) + (8 + data_bytes.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(total_sz as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&20u32.to_le_bytes());
    wav.extend_from_slice(&0x0011u16.to_le_bytes()); // IMA ADPCM
    wav.extend_from_slice(&1u16.to_le_bytes());      // mono
    wav.extend_from_slice(&sr.to_le_bytes());
    wav.extend_from_slice(&((sr * block_align as u32) / samples_per_block as u32).to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());      // 4 bits/sample
    wav.extend_from_slice(&2u16.to_le_bytes());      // cbSize = 2
    wav.extend_from_slice(&samples_per_block.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_bytes.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data_bytes);

    let ad = decode_memory_file(&wav, "tone_ima.wav").expect("IMA ADPCM WAV decode failed");
    assert_eq!(ad.orig_sr, sr);
    assert!(ad.total_duration_s > 0.45 && ad.total_duration_s < 0.60);
    assert!(!ad.x44.is_empty());
}

#[cfg(feature = "full-codecs")]
#[test]
fn test_decoder_ms_adpcm_wav_with_ffmpeg_list_info() {
    // Construct a valid mono 16 kHz MS-ADPCM (format tag 0x0002) WAV carrying an ffmpeg-style
    // LIST/INFO/ISFT metadata chunk to verify both MS-ADPCM decoding and bounded LIST validation.
    const ADAPTATION_TABLE: [i32; 16] = [
        230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230,
    ];
    const COEFFS: [(i16, i16); 7] = [
        (256, 0),
        (512, -256),
        (0, 0),
        (192, 64),
        (240, 0),
        (460, -208),
        (392, -232),
    ];

    let sr = 16000u32;
    let block_align = 256u16;
    let samples_per_block = (block_align - 7) * 2 + 2; // 500
    let num_blocks = 16usize; // 8000 samples = 0.50s
    let mut data_bytes = Vec::with_capacity(num_blocks * block_align as usize);
    let mut sample_idx = 0usize;

    for _ in 0..num_blocks {
        let s2 = ((2.0 * PI * 220.0 * sample_idx as f64 / sr as f64).sin() * 12000.0) as i16;
        sample_idx += 1;
        let s1 = ((2.0 * PI * 220.0 * sample_idx as f64 / sr as f64).sin() * 12000.0) as i16;
        sample_idx += 1;
        let mut delta = 128i32;
        let mut prev1 = s1 as i32;
        data_bytes.push(0u8); // bPredictor = 0 -> (256, 0)
        data_bytes.extend_from_slice(&(delta as i16).to_le_bytes());
        data_bytes.extend_from_slice(&s1.to_le_bytes());
        data_bytes.extend_from_slice(&s2.to_le_bytes());
        for _ in 0..(block_align as usize - 7) {
            let mut packed = 0u8;
            for nib_pos in 0..2 {
                let target =
                    ((2.0 * PI * 220.0 * sample_idx as f64 / sr as f64).sin() * 12000.0) as i32;
                sample_idx += 1;
                let pred = prev1; // predictor 0 -> (256 * prev1 + 0 * prev2) >> 8
                let err = target - pred;
                let q = (err / delta.max(1)).clamp(-8, 7);
                let nib = (q & 0x0F) as u8;
                let recon = (pred + q * delta).clamp(-32768, 32767);
                prev1 = recon;
                delta = ((ADAPTATION_TABLE[nib as usize] * delta) >> 8).max(16);
                if nib_pos == 0 {
                    packed = nib << 4;
                } else {
                    packed |= nib;
                }
            }
            data_bytes.push(packed);
        }
    }

    let mut fmt_body = Vec::with_capacity(50);
    fmt_body.extend_from_slice(&0x0002u16.to_le_bytes()); // MS-ADPCM
    fmt_body.extend_from_slice(&1u16.to_le_bytes());      // mono
    fmt_body.extend_from_slice(&sr.to_le_bytes());
    fmt_body.extend_from_slice(&((sr * block_align as u32) / samples_per_block as u32).to_le_bytes());
    fmt_body.extend_from_slice(&block_align.to_le_bytes());
    fmt_body.extend_from_slice(&4u16.to_le_bytes());      // 4 bits/sample
    fmt_body.extend_from_slice(&32u16.to_le_bytes());     // cbSize = 32
    fmt_body.extend_from_slice(&samples_per_block.to_le_bytes());
    fmt_body.extend_from_slice(&(COEFFS.len() as u16).to_le_bytes());
    for (c1, c2) in COEFFS {
        fmt_body.extend_from_slice(&c1.to_le_bytes());
        fmt_body.extend_from_slice(&c2.to_le_bytes());
    }

    // Authentic ffmpeg-style LIST/INFO/ISFT chunk (with odd-length subchunk + pad byte)
    let isft_val = b"Lavf61.1.100\0"; // 13 bytes -> padded to 14
    let mut list_body = Vec::new();
    list_body.extend_from_slice(b"INFO");
    list_body.extend_from_slice(b"ISFT");
    list_body.extend_from_slice(&(isft_val.len() as u32).to_le_bytes());
    list_body.extend_from_slice(isft_val);
    list_body.push(0); // RIFF word-alignment pad

    let total_sz = 4 + (8 + fmt_body.len()) + (8 + list_body.len()) + (8 + data_bytes.len());
    let mut wav = Vec::with_capacity(8 + total_sz);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(total_sz as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&(fmt_body.len() as u32).to_le_bytes());
    wav.extend_from_slice(&fmt_body);
    wav.extend_from_slice(b"LIST");
    wav.extend_from_slice(&(list_body.len() as u32).to_le_bytes());
    wav.extend_from_slice(&list_body);
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_bytes.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data_bytes);

    let ad = decode_memory_file(&wav, "tone_ms_adpcm_list.wav")
        .expect("MS-ADPCM WAV with ffmpeg LIST/INFO chunk should decode cleanly");
    assert_eq!(ad.orig_sr, sr);
    assert!(ad.total_duration_s > 0.45 && ad.total_duration_s < 0.60);
    assert!(!ad.x44.is_empty());

    // Oversized INFO subchunk declaration inside a bounded LIST must still be rejected
    let mut bad_list = wav.clone();
    let list_off = 12 + 8 + fmt_body.len();
    let isft_len_off = list_off + 8 + 4 + 4;
    bad_list[isft_len_off..isft_len_off + 4].copy_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
    assert!(decode_memory_file(&bad_list, "bad_list_oom.wav").is_err());
}

#[test]
fn test_decoder_valid_ogg_flac_stream() {
    // Build a minimal, bit-exact 8 kHz 0.512s mono OGG-FLAC stream in pure Rust so positive
    // OGG container validation + Symphonia OggReader + FlacDecoder paths are always unit-tested.
    fn make_ogg_page(flags: u8, granule: u64, serial: u32, seq: u32, payload: &[u8]) -> Vec<u8> {
        let mut segs = Vec::new();
        let mut rem = payload.len();
        while rem >= 255 {
            segs.push(255u8);
            rem -= 255;
        }
        segs.push(rem as u8);
        let mut p = Vec::with_capacity(27 + segs.len() + payload.len());
        p.extend_from_slice(b"OggS");
        p.push(0); // version
        p.push(flags);
        p.extend_from_slice(&granule.to_le_bytes());
        p.extend_from_slice(&serial.to_le_bytes());
        p.extend_from_slice(&seq.to_le_bytes());
        p.extend_from_slice(&0u32.to_le_bytes()); // CRC placeholder
        p.push(segs.len() as u8);
        p.extend_from_slice(&segs);
        p.extend_from_slice(payload);
        let mut crc = 0u32;
        for &b in &p {
            crc ^= (b as u32) << 24;
            for _ in 0..8 {
                crc = if (crc & 0x8000_0000) != 0 {
                    (crc << 1) ^ 0x04C1_1DB7
                } else {
                    crc << 1
                };
            }
        }
        p[22..26].copy_from_slice(&crc.to_le_bytes());
        p
    }
    fn flac_crc8(data: &[u8]) -> u8 {
        let mut c = 0u8;
        for &b in data {
            c ^= b;
            for _ in 0..8 {
                c = if (c & 0x80) != 0 { (c << 1) ^ 0x07 } else { c << 1 };
            }
        }
        c
    }
    fn flac_crc16(data: &[u8]) -> u16 {
        let mut c = 0u16;
        for &b in data {
            c ^= (b as u16) << 8;
            for _ in 0..8 {
                c = if (c & 0x8000) != 0 { (c << 1) ^ 0x8005 } else { c << 1 };
            }
        }
        c
    }

    let sr = 8000u32;
    let n_samples = 4096usize; // 0.512s

    // Packet 0: OGG-FLAC mapping v1.0 identification header + STREAMINFO (51 bytes)
    let mut pkt0 = Vec::with_capacity(51);
    pkt0.extend_from_slice(b"\x7fFLAC");
    pkt0.extend_from_slice(&[1, 0]);       // mapping v1.0
    pkt0.extend_from_slice(&[0, 1]);       // 1 additional metadata header packet
    pkt0.extend_from_slice(b"fLaC");
    pkt0.extend_from_slice(&[0x00, 0x00, 0x00, 34]); // STREAMINFO, is_last = 0, len = 34
    pkt0.extend_from_slice(&(n_samples as u16).to_be_bytes()); // min_blocksize
    pkt0.extend_from_slice(&(n_samples as u16).to_be_bytes()); // max_blocksize
    pkt0.extend_from_slice(&[0, 0, 0]);    // min_framesize unknown
    pkt0.extend_from_slice(&[0, 0, 0]);    // max_framesize unknown
    let packed = ((sr as u64) << 44) | (15u64 << 36) | (n_samples as u64); // 1ch, 16-bit
    pkt0.extend_from_slice(&packed.to_be_bytes());
    pkt0.extend_from_slice(&[0u8; 16]);    // MD5 unset

    // Packet 1: Minimal VORBIS_COMMENT metadata block with is_last = 1 (16 bytes)
    let mut pkt1 = Vec::with_capacity(16);
    pkt1.extend_from_slice(&[0x84, 0x00, 0x00, 12]);
    pkt1.extend_from_slice(&4u32.to_le_bytes());
    pkt1.extend_from_slice(b"vga!");
    pkt1.extend_from_slice(&0u32.to_le_bytes());

    // Packet 2: Single FLAC verbatim 16-bit frame (4096 samples of 220 Hz sine at 8 kHz)
    let mut frame = Vec::with_capacity(8 + n_samples * 2);
    let hdr = [0xFFu8, 0xF8, 0xC4, 0x08, 0x00]; // sync, 4096 blk, 8 kHz, mono 16-bit, frame 0
    frame.extend_from_slice(&hdr);
    frame.push(flac_crc8(&hdr));
    frame.push(0x02); // subframe type = VERBATIM, no wasted bits
    for i in 0..n_samples {
        let s = ((2.0 * PI * 220.0 * i as f64 / sr as f64).sin() * 14000.0) as i16;
        frame.extend_from_slice(&s.to_be_bytes());
    }
    let crc16 = flac_crc16(&frame);
    frame.extend_from_slice(&crc16.to_be_bytes());

    let serial = 0x5647_4101u32;
    let mut ogg = Vec::new();
    ogg.extend_from_slice(&make_ogg_page(0x02, 0, serial, 0, &pkt0));
    ogg.extend_from_slice(&make_ogg_page(0x00, 0, serial, 1, &pkt1));
    ogg.extend_from_slice(&make_ogg_page(0x04, n_samples as u64, serial, 2, &frame));

    let ad = decode_memory_file(&ogg, "tone_valid.ogg")
        .expect("Valid OGG-FLAC stream should decode cleanly");
    assert_eq!(ad.orig_sr, sr);
    assert!(ad.total_duration_s > 0.48 && ad.total_duration_s < 0.56);
    assert!(!ad.x44.is_empty());
}

#[test]
fn test_decoder_prefix_truncation_sweeps() {
    let pcm: Vec<i16> = (0..1200)
        .map(|i| ((2.0 * PI * 220.0 * i as f64 / 16000.0).sin() * 14000.0) as i16)
        .collect();
    let wav = encode_wav_pcm16_mem(&pcm, 16000).unwrap();

    // Minimal headers for MP3 (with ID3v2), FLAC, and OGG Vorbis
    let mut mp3_hdr = vec![b'I', b'D', b'3', 3, 0, 0, 0, 0, 0, 10];
    mp3_hdr.extend_from_slice(&[0u8; 10]);
    mp3_hdr.extend_from_slice(&[0xFF, 0xFB, 0x90, 0xC4]);
    mp3_hdr.extend_from_slice(&[0u8; 64]);

    let mut flac_hdr = Vec::from(&b"fLaC"[..]);
    flac_hdr.extend_from_slice(&[0x80, 0x00, 0x00, 34]);
    flac_hdr.extend_from_slice(&[0x10, 0x00, 0x10, 0x00, 0, 0, 0, 0, 0, 0, 0x0A, 0xC4, 0x42, 0xF0]);
    flac_hdr.resize(42 + 32, 0);

    let mut vorbis_id = Vec::from(&b"\x01vorbis"[..]);
    vorbis_id.extend_from_slice(&[0u8; 23]);
    let ogg_hdr = make_ogg_page(0x02, 1, 0, &[30], &vorbis_id);

    for (name, buf) in [
        ("trunc.wav", wav.as_slice()),
        ("trunc.mp3", mp3_hdr.as_slice()),
        ("trunc.flac", flac_hdr.as_slice()),
        ("trunc.ogg", ogg_hdr.as_slice()),
    ] {
        let cap = buf.len().min(96);
        for cut in 0..=cap {
            let _ = decode_memory_file(&buf[..cut], name);
        }
    }
}

#[test]
fn test_decoder_random_fuzz_payloads() {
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

// =========================================================================
// 6. Hardened Container Security Regression Suite (Passes 1-8)
// =========================================================================

#[test]
fn test_sec_id3_flac_mp4_mkv_ogg_oom_guards() {
    let mut bad_id3 = vec![b'I', b'D', b'3', 4, 0, 0, 0x7F, 0x7F, 0x7F, 0x7F];
    bad_id3.extend_from_slice(&[0u8; 32]);
    assert!(decode_memory_file(&bad_id3, "bad_id3.mp3").is_err());

    let mut bad_flac = Vec::from(&b"fLaC"[..]);
    bad_flac.extend_from_slice(&[0x06, 0xFF, 0xFF, 0xFF]);
    bad_flac.extend_from_slice(&[0u8; 24]);
    assert!(decode_memory_file(&bad_flac, "bad_pic.flac").is_err());

    let mut bad_mp4 = Vec::new();
    bad_mp4.extend_from_slice(&20u32.to_be_bytes());
    bad_mp4.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    bad_mp4.extend_from_slice(&20u32.to_be_bytes());
    bad_mp4.extend_from_slice(b"stsz");
    bad_mp4.extend_from_slice(&0u32.to_be_bytes());
    bad_mp4.extend_from_slice(&0u32.to_be_bytes());
    bad_mp4.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes());
    assert!(decode_memory_file(&bad_mp4, "bad_stsz.m4a").is_err());

    let mut bad_mkv = vec![0x1A, 0x45, 0xDF, 0xA3, 0x00, 0xFF, 0xFF, 0xFF];
    bad_mkv.extend_from_slice(&[0u8; 16]);
    assert!(decode_memory_file(&bad_mkv, "bad.mkv").is_err());

    let mut bad_ogg = Vec::from(&b"OggS"[..]);
    bad_ogg.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 20]);
    bad_ogg.extend_from_slice(b"\x03vorbis");
    bad_ogg.extend_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
    bad_ogg.extend_from_slice(&[0u8; 9]);
    assert!(decode_memory_file(&bad_ogg, "bad_comment.ogg").is_err());
}

#[test]
fn test_sec_leading_bytes_flac_pad256_mp4_stsz_hdlr() {
    let mut lead_id3 = vec![0x00, b'I', b'D', b'3', 3, 0, 0, 0, 0, 0, 32];
    lead_id3.extend_from_slice(&[0u8; 40]);
    assert!(decode_memory_file(&lead_id3, "lead_id3.mp3").is_err());

    let mut lead_flac = vec![0x00, b'f', b'L', b'a', b'C', 0x86, 0x00, 0x00, 0x10];
    lead_flac.extend_from_slice(&[0xFF; 20]);
    assert!(decode_memory_file(&lead_flac, "lead.flac").is_err());

    let mut flac_256 = Vec::from(&b"fLaC"[..]);
    flac_256.extend_from_slice(&[0x00, 0x00, 0x00, 34]);
    flac_256.extend_from_slice(&[0u8; 34]);
    for _ in 0..256 {
        flac_256.extend_from_slice(&[0x01, 0x00, 0x00, 0x00]);
    }
    flac_256.extend_from_slice(&[0x86, 0x00, 0x00, 0x10]);
    flac_256.extend_from_slice(&[0xFF; 16]);
    assert!(decode_memory_file(&flac_256, "pad256.flac").is_err());

    let mut mp4_big_sample = Vec::new();
    mp4_big_sample.extend_from_slice(&20u32.to_be_bytes());
    mp4_big_sample.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_big_sample.extend_from_slice(&20u32.to_be_bytes());
    mp4_big_sample.extend_from_slice(b"stsz");
    mp4_big_sample.extend_from_slice(&0u32.to_be_bytes());
    mp4_big_sample.extend_from_slice(&0x7FFF_FFFFu32.to_be_bytes());
    mp4_big_sample.extend_from_slice(&1u32.to_be_bytes());
    assert!(decode_memory_file(&mp4_big_sample, "big_stsz.m4a").is_err());

    let mut mp4_bad_hdlr = Vec::new();
    mp4_bad_hdlr.extend_from_slice(&20u32.to_be_bytes());
    mp4_bad_hdlr.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_bad_hdlr.extend_from_slice(&12u32.to_be_bytes());
    mp4_bad_hdlr.extend_from_slice(b"hdlr\x00\x00\x00\x00");
    assert!(decode_memory_file(&mp4_bad_hdlr, "bad_hdlr.m4a").is_err());
}

#[test]
fn test_sec_mkv_flac_loop_lacing_and_ogg_picture() {
    let mut mkv_flac_loop = valid_mkv_ebml();
    let mut te = Vec::new();
    te.extend_from_slice(&[0x86, 0x86]);
    te.extend_from_slice(b"A_FLAC");
    te.extend_from_slice(&[0x63, 0xA2, 0x88]);
    te.extend_from_slice(b"fLaC\x01\x00\x00\x00");
    let mut tracks = vec![0xAE, 0x80 | (te.len() as u8)];
    tracks.extend_from_slice(&te);
    mkv_flac_loop.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_flac_loop.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tracks.len() as u8)]);
    mkv_flac_loop.extend_from_slice(&tracks);
    assert!(decode_memory_file(&mkv_flac_loop, "flac_loop.mkv").is_err());

    let mut mkv_bad_lace = valid_mkv_ebml();
    mkv_bad_lace.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF, 0x1F, 0x43, 0xB6, 0x75, 0xFF]);
    mkv_bad_lace.extend_from_slice(&[0xA3, 0x89, 0x81, 0x00, 0x00, 0x06, 0x02, 0x81, 0x80, 0x00, 0x00]);
    assert!(decode_memory_file(&mkv_bad_lace, "bad_lace.mkv").is_err());

    let mut vorbis_id = Vec::from(&b"\x01vorbis"[..]);
    vorbis_id.extend_from_slice(&[0u8; 23]);
    let mut ogg_pic = make_ogg_page(0x02, 1, 0, &[30], &vorbis_id);
    let comment = b"METADATA_BLOCK_PICTURE=AAAAAP////8=";
    let mut cpkt = Vec::from(&b"\x03vorbis"[..]);
    cpkt.extend_from_slice(&0u32.to_le_bytes());
    cpkt.extend_from_slice(&1u32.to_le_bytes());
    cpkt.extend_from_slice(&(comment.len() as u32).to_le_bytes());
    cpkt.extend_from_slice(comment);
    cpkt.push(1);
    ogg_pic.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[cpkt.len() as u8], &cpkt));
    assert!(decode_memory_file(&ogg_pic, "bad_pic.ogg").is_err());
}

#[test]
fn test_sec_mp4_sz0_mkv_ff_lace_ts_adts_aiff_kelvin() {
    let mut mp4_sz0 = Vec::new();
    mp4_sz0.extend_from_slice(&20u32.to_be_bytes());
    mp4_sz0.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_sz0.extend_from_slice(&44u32.to_be_bytes());
    mp4_sz0.extend_from_slice(b"moov");
    mp4_sz0.extend_from_slice(&0u32.to_be_bytes());
    mp4_sz0.extend_from_slice(b"hdlr");
    mp4_sz0.extend_from_slice(&[0u8; 28]);
    assert!(decode_memory_file(&mp4_sz0, "sz0_hdlr.m4a").is_err());

    let mut mkv_ff_lace = valid_mkv_ebml();
    mkv_ff_lace.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF, 0x1F, 0x43, 0xB6, 0x75, 0xFF]);
    let mut blk = vec![0x81, 0x00, 0x00, 0x06, 0x01, 0xFF];
    blk.extend_from_slice(&[0u8; 140]);
    mkv_ff_lace.push(0xA3);
    mkv_ff_lace.push(0x40);
    mkv_ff_lace.push(blk.len() as u8);
    mkv_ff_lace.extend_from_slice(&blk);
    assert!(decode_memory_file(&mkv_ff_lace, "ff_lace.mkv").is_err());

    let mut mkv_big_ts = valid_mkv_ebml();
    mkv_big_ts.extend_from_slice(&[
        0x18, 0x53, 0x80, 0x67, 0xFF,
        0x15, 0x49, 0xA9, 0x66, 0x89,
        0x2A, 0xD7, 0xB1, 0x85, 0x01, 0x00, 0x00, 0x00, 0x00,
    ]);
    assert!(decode_memory_file(&mkv_big_ts, "big_ts.mkv").is_err());

    let bad_adts = [
        0xFF, 0xF9, 0x00, 0x00, 0x00, 0xE0, 0x00,
        0xFF, 0xF1, 0x4C, 0x80, 0x00, 0xE0, 0xFC,
        0x00, 0x00,
    ];
    assert!(decode_memory_file(&bad_adts, "bad_adts.aac").is_err());

    let mut bad_aiff = Vec::new();
    bad_aiff.extend_from_slice(b"FORM");
    bad_aiff.extend_from_slice(&30u32.to_be_bytes());
    bad_aiff.extend_from_slice(b"AIFFCOMM");
    bad_aiff.extend_from_slice(&18u32.to_be_bytes());
    bad_aiff.extend_from_slice(&1u16.to_be_bytes());
    bad_aiff.extend_from_slice(&100u32.to_be_bytes());
    bad_aiff.extend_from_slice(&16u16.to_be_bytes());
    bad_aiff.extend_from_slice(&[0u8; 10]);
    assert!(decode_memory_file(&bad_aiff, "zero_sr.aiff").is_err());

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
}

#[test]
fn test_sec_ogg_multiplexed_opus_and_dup_seq() {
    let mut flac_bos = Vec::from(&b"\x7FFLAC\x01\x00\x00\x00fLaC"[..]);
    flac_bos.extend_from_slice(&[0x80, 0x00, 0x00, 34]);
    let mut si = [0u8; 34];
    si[0..2].copy_from_slice(&4096u16.to_be_bytes());
    si[2..4].copy_from_slice(&4096u16.to_be_bytes());
    si[10..14].copy_from_slice(&[0x0A, 0xC4, 0x40, 0xF0]); // 44100 Hz, 1 ch, 16-bit
    flac_bos.extend_from_slice(&si);
    let mut opus_head = Vec::from(&b"OpusHead"[..]);
    opus_head.extend_from_slice(&[1, 1, 0, 0, 0x80, 0xBB, 0, 0, 0, 0, 0]);
    let mut opus_tags = Vec::from(&b"OpusTags"[..]);
    opus_tags.extend_from_slice(&0u32.to_le_bytes());
    opus_tags.extend_from_slice(&1u32.to_le_bytes());
    opus_tags.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    let mut ogg_opus_oom = make_ogg_page(0x02, 1, 0, &[flac_bos.len() as u8], &flac_bos);
    ogg_opus_oom.extend_from_slice(&make_ogg_page(0x02, 2, 0, &[opus_head.len() as u8], &opus_head));
    ogg_opus_oom.extend_from_slice(&make_ogg_page(0x00, 2, 1, &[opus_tags.len() as u8], &opus_tags));
    assert!(decode_memory_file(&ogg_opus_oom, "opus_oom.ogg").is_err());

    let mut ogg_dup_seq = make_ogg_page(0x02, 1, 0, &[flac_bos.len() as u8], &flac_bos);
    let mut bad_flac_hdr = vec![0x04, 0x00, 0x00, 0xFF];
    bad_flac_hdr.extend_from_slice(&0u32.to_le_bytes());
    bad_flac_hdr.extend_from_slice(&1u32.to_le_bytes());
    bad_flac_hdr.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    bad_flac_hdr.resize(255, 0);
    ogg_dup_seq.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[255], &bad_flac_hdr));
    ogg_dup_seq.extend_from_slice(&make_ogg_page(0x01, 1, 1, &[1], &[0x01]));
    assert!(decode_memory_file(&ogg_dup_seq, "dup_seq.ogg").is_err());
}

#[test]
fn test_sec_mkv_nul_codec_id_and_child_shadow() {
    let mut mkv_nul_flac = valid_mkv_ebml();
    let mut te_nul = Vec::new();
    te_nul.extend_from_slice(&[0x86, 0x87]);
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
    te_sh.extend_from_slice(&[0xE1, 0x87, 0x86, 0x85]);
    te_sh.extend_from_slice(b"OTHER");
    let mut tr_sh = vec![0xAE, 0x80 | (te_sh.len() as u8)];
    tr_sh.extend_from_slice(&te_sh);
    mkv_shadow.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_shadow.extend_from_slice(&[0x16, 0x54, 0xAE, 0x6B, 0x80 | (tr_sh.len() as u8)]);
    mkv_shadow.extend_from_slice(&tr_sh);
    assert!(decode_memory_file(&mkv_shadow, "shadow_flac.mkv").is_err());
}

#[test]
fn test_sec_mp4_v2_lpcm_and_esds_smuggling() {
    let build_mp4_v2_lpcm = |sr: f64, num_ch: u32, fpp: u32| -> Vec<u8> {
        let mut lpcm_entry = Vec::new();
        lpcm_entry.extend_from_slice(&72u32.to_be_bytes());
        lpcm_entry.extend_from_slice(b"lpcm");
        lpcm_entry.extend_from_slice(&[0u8; 8]);
        lpcm_entry.extend_from_slice(&2u16.to_be_bytes());
        lpcm_entry.extend_from_slice(&[0u8; 18]);
        lpcm_entry.extend_from_slice(&72u32.to_be_bytes());
        lpcm_entry.extend_from_slice(&sr.to_be_bytes());
        lpcm_entry.extend_from_slice(&num_ch.to_be_bytes());
        lpcm_entry.extend_from_slice(&0x7F00_0000u32.to_be_bytes());
        lpcm_entry.extend_from_slice(&64u32.to_be_bytes());
        lpcm_entry.extend_from_slice(&1u32.to_be_bytes());
        lpcm_entry.extend_from_slice(&8u32.to_be_bytes());
        lpcm_entry.extend_from_slice(&fpp.to_be_bytes());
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
    #[cfg(feature = "full-codecs")]
    assert!(test_validate_mp4_boxes(&build_mp4_v2_lpcm(44100.0, 2, 1)));
    let mp4_lpcm = build_mp4_v2_lpcm(44100.0, 26, 0xFFFF_FFFF);
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_mp4_boxes(&mp4_lpcm));
    assert!(decode_memory_file(&mp4_lpcm, "lpcm_oom.m4a").is_err());

    let mut esds_body = vec![0, 0, 0, 0];
    esds_body.extend_from_slice(&[0x03, 24, 0, 1, 0x40, 5, b'a', b'b', b'c', b'd', b'e', 0x04, 13]);
    esds_body.extend_from_slice(&[0u8; 13]);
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

    let mut esds_sl = vec![0, 0, 0, 0];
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
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_mp4_boxes(&mp4_sl));
    assert!(decode_memory_file(&mp4_sl, "esds_sl_smuggle.m4a").is_err());
}

#[test]
fn test_sec_mkv_vorbis_smuggle_qt_meta_oob_nested_seg() {
    let mut mkv_v_smug = valid_mkv_ebml();
    let mut v_priv = vec![2u8];
    let mut pkt0_smug = Vec::from(&b"\x01vorbis"[..]);
    pkt0_smug.extend_from_slice(&[0u8; 23]);
    pkt0_smug.extend_from_slice(b"\x05vorbis\x00\x42\x43\x56");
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

    let mut qt_mp4 = Vec::new();
    qt_mp4.extend_from_slice(&20u32.to_be_bytes());
    qt_mp4.extend_from_slice(b"ftypqt  \x00\x00\x02\x00qt  ");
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
    #[cfg(feature = "full-codecs")]
    assert!(test_validate_mp4_boxes(&qt_mp4));
    #[cfg(not(feature = "full-codecs"))]
    let _ = &qt_mp4;

    let mkv_oob = [0x1A, 0x45, 0xDF, 0xA3, 0x81, 0xA3, 0x40, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(decode_memory_file(&mkv_oob, "cur_end_oob.mkv").is_err());

    let mut mkv_nest_seg = valid_mkv_ebml();
    let mut te_ns = Vec::new();
    te_ns.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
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
}

#[test]
fn test_sec_mp4_trailing_bytes_empty_stsd_mkv_seekhead_vorbis_cb_amp() {
    let mut mp4_trail = Vec::new();
    mp4_trail.extend_from_slice(&20u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_trail.extend_from_slice(&27u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"moov");
    mp4_trail.extend_from_slice(&19u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"trak");
    mp4_trail.extend_from_slice(&11u32.to_be_bytes());
    mp4_trail.extend_from_slice(b"mdia\x00\x00\x00");
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_mp4_boxes(&mp4_trail));
    assert!(decode_memory_file(&mp4_trail, "trail_mdia.m4a").is_err());

    let mut mp4_ilst_trail = Vec::new();
    mp4_ilst_trail.extend_from_slice(&20u32.to_be_bytes());
    mp4_ilst_trail.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
    mp4_ilst_trail.extend_from_slice(&23u32.to_be_bytes());
    mp4_ilst_trail.extend_from_slice(b"meta\x00\x00\x00\x00");
    mp4_ilst_trail.extend_from_slice(&11u32.to_be_bytes());
    mp4_ilst_trail.extend_from_slice(b"ilst\x00\x00\x00");
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_mp4_boxes(&mp4_ilst_trail));
    #[cfg(not(feature = "full-codecs"))]
    let _ = &mp4_ilst_trail;

    let build_mkv_with_seeks = |n_seeks: usize, target_id: u32| -> Vec<u8> {
        let mut mkv = valid_mkv_ebml();
        let sh_hdr_len = 6usize;
        let mut sh_body = Vec::with_capacity(n_seeks * 15);
        let id_bytes = target_id.to_be_bytes();
        for _ in 0..n_seeks {
            sh_body.extend_from_slice(&[0x4D, 0xBB, 0x8C]);
            sh_body.extend_from_slice(&[0x53, 0xAB, 0x84]);
            sh_body.extend_from_slice(&id_bytes);
            sh_body.extend_from_slice(&[0x53, 0xAC, 0x82, 0x00, 0x00]);
        }
        let real_off = ((sh_hdr_len + sh_body.len()) as u16).to_be_bytes();
        for k in 0..n_seeks {
            let p = k * 15 + 13;
            sh_body[p] = real_off[0];
            sh_body[p + 1] = real_off[1];
        }
        mkv.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
        let bl = sh_body.len() as u16;
        mkv.extend_from_slice(&[0x11, 0x4D, 0x9B, 0x74, 0x40 | ((bl >> 8) as u8), (bl & 0xFF) as u8]);
        mkv.extend_from_slice(&sh_body);
        mkv.extend_from_slice(&[0x12, 0x54, 0xC3, 0x67, 0x85, 0x73, 0x73, 0x82, 0xEC, 0x80]);
        mkv
    };
    #[cfg(feature = "full-codecs")]
    assert!(test_validate_ebml_stream(&build_mkv_with_seeks(1, 0x1254C367)));
    let mkv_dup_seek = build_mkv_with_seeks(2, 0x1254C367);
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_ebml_stream(&mkv_dup_seek));
    assert!(decode_memory_file(&mkv_dup_seek, "dup_seek_tags.mkv").is_err());
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_ebml_stream(&build_mkv_with_seeks(129, 0x1F43B675)));

    let mut mp4_empty_stsd = Vec::new();
    mp4_empty_stsd.extend_from_slice(&20u32.to_be_bytes());
    mp4_empty_stsd.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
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
    mp4_empty_stsd.extend_from_slice(&0u32.to_be_bytes());
    mp4_empty_stsd.extend_from_slice(&1u32.to_be_bytes());
    mp4_empty_stsd.extend_from_slice(&sib_mp4a);
    #[cfg(feature = "full-codecs")]
    assert!(!test_validate_mp4_boxes(&mp4_empty_stsd));
    assert!(decode_memory_file(&mp4_empty_stsd, "empty_stsd.m4a").is_err());

    let mut vorbis_id = Vec::from(&b"\x01vorbis"[..]);
    vorbis_id.extend_from_slice(&[0u8; 23]);
    let mut big_setup = Vec::from(&b"\x05vorbis"[..]);
    big_setup.push(127);
    let mut bits: Vec<u8> = Vec::new();
    let mut bit_acc = 0u64;
    let mut bit_n = 0u32;
    let mut push_bits = |val: u64, n: u32| {
        bit_acc |= (val & ((1u64 << n) - 1)) << bit_n;
        bit_n += n;
        while bit_n >= 8 {
            bits.push((bit_acc & 0xFF) as u8);
            bit_acc >>= 8;
            bit_n -= 8;
        }
    };
    for _ in 0..128 {
        push_bits(0x564342, 24);
        push_bits(4, 16);
        push_bits(65_536, 24);
        push_bits(1, 1);
        push_bits(15, 5);
        push_bits(65_536, 17);
        push_bits(1, 4);
        push_bits(0, 32);
        push_bits(0, 32);
        push_bits(0, 4);
        push_bits(0, 1);
        push_bits(0, 16);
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

#[test]
fn test_sec_adpcm_list_oom_aiff_desync_and_bimodal_scrub() {
    // 1. Crafted 74-byte ADPCM WAV fmt under-read desync smuggling LIST/INFO/INAM 4 GiB OOM
    let mut bad_adpcm = Vec::new();
    bad_adpcm.extend_from_slice(b"RIFF");
    bad_adpcm.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    bad_adpcm.extend_from_slice(b"WAVEfmt ");
    bad_adpcm.extend_from_slice(&42u32.to_le_bytes()); // csz=42 > 18+extra_size(2)=20
    bad_adpcm.extend_from_slice(&0x0011u16.to_le_bytes()); // IMA ADPCM
    bad_adpcm.extend_from_slice(&1u16.to_le_bytes());
    bad_adpcm.extend_from_slice(&16000u32.to_le_bytes());
    bad_adpcm.extend_from_slice(&8000u32.to_le_bytes());
    bad_adpcm.extend_from_slice(&256u16.to_le_bytes());
    bad_adpcm.extend_from_slice(&4u16.to_le_bytes());
    bad_adpcm.extend_from_slice(&2u16.to_le_bytes());
    bad_adpcm.extend_from_slice(&505u16.to_le_bytes());
    // Smuggled LIST/INFO/INAM inside fmt unread tail
    bad_adpcm.extend_from_slice(b"LIST");
    bad_adpcm.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    bad_adpcm.extend_from_slice(b"INFOINAM");
    bad_adpcm.extend_from_slice(&0xFFFF_FFF3u32.to_le_bytes());
    bad_adpcm.extend_from_slice(&[0u8; 2]);
    bad_adpcm.extend_from_slice(b"data");
    bad_adpcm.extend_from_slice(&4u32.to_le_bytes());
    bad_adpcm.extend_from_slice(&[0u8; 4]);
    assert!(decode_memory_file(&bad_adpcm, "adpcm_oom.wav").is_err());

    // 2. ADPCM WAV with block_align < 4*ch (u16 underflow vector)
    let mut bad_ba = Vec::new();
    bad_ba.extend_from_slice(b"RIFF");
    bad_ba.extend_from_slice(&44u32.to_le_bytes());
    bad_ba.extend_from_slice(b"WAVEfmt ");
    bad_ba.extend_from_slice(&20u32.to_le_bytes());
    bad_ba.extend_from_slice(&0x0011u16.to_le_bytes());
    bad_ba.extend_from_slice(&2u16.to_le_bytes()); // stereo -> min block_align = 8
    bad_ba.extend_from_slice(&16000u32.to_le_bytes());
    bad_ba.extend_from_slice(&8000u32.to_le_bytes());
    bad_ba.extend_from_slice(&4u16.to_le_bytes()); // underflows 4 - 8!
    bad_ba.extend_from_slice(&4u16.to_le_bytes());
    bad_ba.extend_from_slice(&2u16.to_le_bytes());
    bad_ba.extend_from_slice(&505u16.to_le_bytes());
    bad_ba.extend_from_slice(b"data");
    bad_ba.extend_from_slice(&4u32.to_le_bytes());
    bad_ba.extend_from_slice(&[0u8; 4]);
    assert!(decode_memory_file(&bad_ba, "adpcm_ba.wav").is_err());

    // 3. AIFF COMM length desync (csz=44 != 18) hiding second zero-SR COMM
    let mut bad_aiff = Vec::new();
    bad_aiff.extend_from_slice(b"FORM");
    bad_aiff.extend_from_slice(&64u32.to_be_bytes());
    bad_aiff.extend_from_slice(b"AIFFCOMM");
    bad_aiff.extend_from_slice(&44u32.to_be_bytes());
    // Valid 18-byte COMM (1 ch, 100 frames, 16-bit, 44100 Hz IEEE80: 400E AC44 0000 0000 0000)
    bad_aiff.extend_from_slice(&1u16.to_be_bytes());
    bad_aiff.extend_from_slice(&100u32.to_be_bytes());
    bad_aiff.extend_from_slice(&16u16.to_be_bytes());
    bad_aiff.extend_from_slice(&[0x40, 0x0E, 0xAC, 0x44, 0, 0, 0, 0, 0, 0]);
    // Hidden second COMM with sr=0
    bad_aiff.extend_from_slice(b"COMM");
    bad_aiff.extend_from_slice(&18u32.to_be_bytes());
    bad_aiff.extend_from_slice(&1u16.to_be_bytes());
    bad_aiff.extend_from_slice(&100u32.to_be_bytes());
    bad_aiff.extend_from_slice(&16u16.to_be_bytes());
    bad_aiff.extend_from_slice(&[0u8; 10]);
    bad_aiff.extend_from_slice(b"SSND");
    bad_aiff.extend_from_slice(&8u32.to_be_bytes());
    bad_aiff.extend_from_slice(&[0u8; 8]);
    assert!(decode_memory_file(&bad_aiff, "aiff_desync.aiff").is_err());

    // 4. Unscrubbed huge/negative bimodal floats in format_json
    let r_bi = VgaResult {
        filename: "bi.wav".into(),
        format_name: "wav".into(),
        codec: "pcm_s16le".into(),
        summary: VgaSummary {
            orig_sr: 44100,
            orig_ch: 1,
            has_bimodal: true,
            bimodal_d: 1e308,
            bimodal_pct1: -5.0,
            bimodal_hz1: f64::INFINITY,
            bimodal_pct2: 200.0,
            bimodal_hz2: f64::NAN,
            ..VgaSummary::default()
        },
        ..VgaResult::default()
    };
    let jb = format_json(&r_bi, "en", "beginner", "", -5.0, false);
    assert!(!jb.contains("1000000000000000000"), "huge bimodal leaked: {jb}");
    assert!(!jb.contains("-5%"), "negative bimodal pct leaked: {jb}");
    assert!(
        jb.contains("\"processing_time_ms\": 0.0"),
        "negative processing_time_ms must clamp to 0.0: {jb}"
    );

    // 5. ADPCM WAV block_align u16 overflow (mono IMA block_align=8196, MS ADPCM block_align=8199)
    //    and stereo IMA unaligned block_align=12 ((12 - 8) % 8 != 0)
    for (tag, ch, ba, extra) in [
        (0x0011u16, 1u16, 8196u16, 2usize),
        (0x0011u16, 2u16, 12u16, 2usize),
        (0x0002u16, 1u16, 8199u16, 32usize),
    ] {
        let fmt_sz = 18 + extra;
        let data_sz = ba as usize;
        let mut bad = Vec::new();
        bad.extend_from_slice(b"RIFF");
        bad.extend_from_slice(&((4 + 8 + fmt_sz + 8 + data_sz) as u32).to_le_bytes());
        bad.extend_from_slice(b"WAVEfmt ");
        bad.extend_from_slice(&(fmt_sz as u32).to_le_bytes());
        bad.extend_from_slice(&tag.to_le_bytes());
        bad.extend_from_slice(&ch.to_le_bytes());
        bad.extend_from_slice(&16000u32.to_le_bytes());
        bad.extend_from_slice(&8000u32.to_le_bytes());
        bad.extend_from_slice(&ba.to_le_bytes());
        bad.extend_from_slice(&4u16.to_le_bytes());
        bad.extend_from_slice(&(extra as u16).to_le_bytes());
        bad.extend_from_slice(&vec![0u8; extra]);
        bad.extend_from_slice(b"data");
        bad.extend_from_slice(&(data_sz as u32).to_le_bytes());
        bad.extend_from_slice(&vec![0u8; data_sz]);
        assert!(
            decode_memory_file(&bad, "bad_adpcm_ba.wav").is_err(),
            "ADPCM tag=0x{tag:04x} ch={ch} ba={ba} should be rejected"
        );
    }
}

#[test]
fn test_sec_pass3_container_smuggling_and_mpa_gapless_underflow() {
    // 1. Unsupported containers (MP4/MKV/AIFF/ADTS) carrying embedded MPEG sync bytes must NOT
    //    smuggle into raw MPA decoding when `full-codecs` is disabled (must return UnsupportedFormat
    //    so Android MediaCodec / Desktop FFmpeg fallback triggers cleanly).
    #[cfg(not(feature = "full-codecs"))]
    {
        let mut mp3_frames = Vec::new();
        for _ in 0..4 {
            mp3_frames.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            mp3_frames.resize(mp3_frames.len() + 413, 0x00);
        }

        let mut mp4_smug = Vec::new();
        mp4_smug.extend_from_slice(&20u32.to_be_bytes());
        mp4_smug.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
        mp4_smug.extend_from_slice(&mp3_frames);
        let err = decode_memory_file(&mp4_smug, "smug.m4a").unwrap_err();
        assert!(err.is_unsupported_container(), "MP4 must return UnsupportedFormat: {err}");

        let mut mkv_smug = vec![0x1A, 0x45, 0xDF, 0xA3, 0x84, 0x42, 0x86, 0x81, 0x01];
        mkv_smug.extend_from_slice(&mp3_frames);
        let err = decode_memory_file(&mkv_smug, "smug.mkv").unwrap_err();
        assert!(err.is_unsupported_container(), "MKV must return UnsupportedFormat: {err}");

        let mut aiff_smug = Vec::from(&b"FORM\x00\x00\x04\x00AIFF"[..]);
        aiff_smug.extend_from_slice(&mp3_frames);
        let err = decode_memory_file(&aiff_smug, "smug.aiff").unwrap_err();
        assert!(err.is_unsupported_container(), "AIFF must return UnsupportedFormat: {err}");

        // Valid ADTS header (frame_len = 16) followed by embedded MP3 frames
        let mut adts_smug = vec![0xFF, 0xF1, 0x50, 0x80, 0x02, 0x1F, 0xFC];
        adts_smug.resize(16, 0x00);
        adts_smug.extend_from_slice(&mp3_frames);
        let err = decode_memory_file(&adts_smug, "smug.aac").unwrap_err();
        assert!(err.is_unsupported_container(), "ADTS must return UnsupportedFormat: {err}");
    }

    // 2. MP3 with Xing/Info num_frames=1 + Lavf LAME trim where delay+padding > 1152
    //    must NOT panic in debug or wrap to 365-day duration / 0 bps in release.
    let mut mp3 = Vec::new();
    // Frame 0: MPEG-1 Layer 3, 128 kbps, 44100 Hz, mono (417 bytes, sideinfo 17 bytes -> Xing at +21)
    let mut f0 = vec![0u8; 417];
    f0[0] = 0xFF;
    f0[1] = 0xFB;
    f0[2] = 0x90;
    f0[3] = 0xC0;
    f0[21..25].copy_from_slice(b"Info");
    f0[25..29].copy_from_slice(&1u32.to_be_bytes()); // flags: frames present
    f0[29..33].copy_from_slice(&1u32.to_be_bytes()); // num_frames = 1 (1152 samples)
    // Lavf extension immediately after frames field (24 bytes): encoder + 12 bytes + 3-byte trim
    f0[33..42].copy_from_slice(b"Lavf58.76");
    // delay_trim = 0x240 (576 -> delay=1105), padding_raw = 0x400 (1024 -> padding=495); 1105 + 495 = 1600 > 1152!
    f0[54] = 0x24;
    f0[55] = 0x04;
    f0[56] = 0x00;
    mp3.extend_from_slice(&f0);
    // Append 10 valid silent MPEG-1 Layer 3 frames so decode produces audio
    for _ in 0..10 {
        let mut fr = vec![0u8; 417];
        fr[0] = 0xFF;
        fr[1] = 0xFB;
        fr[2] = 0x90;
        fr[3] = 0xC0;
        mp3.extend_from_slice(&fr);
    }
    // All-zero MPEG frames decode to silence -> Err(SilentAudio) proves MpaReader::try_new did NOT
    // panic with u64 underflow (which catch_unwind would turn into Err(UnsupportedFormat)).
    let res = decode_memory_file(&mp3, "xing_underflow.mp3");
    assert!(
        matches!(res, Err(crate::VgaError::SilentAudio)),
        "expected SilentAudio (clean decode without MpaReader underflow panic), got: {res:?}"
    );
}

#[test]
fn test_sec_pass4_ogg_vorbis_dos_and_setup_guards() {
    // Valid 30-byte Vorbis ident header (mono, 44100 Hz, bs0=8 (256), bs1=11 (2048), framing=1)
    let mut vid = Vec::from(&b"\x01vorbis"[..]);
    vid.extend_from_slice(&0u32.to_le_bytes()); // version = 0
    vid.push(1); // 1 channel
    vid.extend_from_slice(&44100u32.to_le_bytes());
    vid.extend_from_slice(&0i32.to_le_bytes());
    vid.extend_from_slice(&0i32.to_le_bytes());
    vid.extend_from_slice(&0i32.to_le_bytes());
    vid.push((11 << 4) | 8); // bs0=8, bs1=11
    vid.push(1); // framing

    // Minimal valid Vorbis comment packet
    let mut vcom = Vec::from(&b"\x03vorbis"[..]);
    vcom.extend_from_slice(&0u32.to_le_bytes());
    vcom.extend_from_slice(&0u32.to_le_bytes());
    vcom.push(1);

    // Helper bit writer (LSB-first) for Vorbis setup packets
    struct BitW(Vec<u8>, u8);
    impl BitW {
        fn put(&mut self, val: u32, bits: u8) {
            for i in 0..bits {
                if self.1 == 0 {
                    self.0.push(0);
                }
                if ((val >> i) & 1) != 0 {
                    *self.0.last_mut().unwrap() |= 1 << self.1;
                }
                self.1 = (self.1 + 1) & 7;
            }
        }
    }

    // Build a valid minimal Vorbis setup packet (2 codebooks, Floor0, Residue0, Mapping0, Mode0)
    let build_setup = |entries_cb0: u32, overspec_len32: bool, nb_m1: u32| -> Vec<u8> {
        let mut w = BitW(Vec::from(&b"\x05vorbis"[..]), 0);
        w.put(1, 8); // 2 codebooks (cb0, cb1)
        for ci in 0..2u32 {
            w.put(0x564342, 24); // sync
            w.put(1, 16); // dims = 1
            let ent = if ci == 0 { entries_cb0 } else { 2 };
            w.put(ent, 24);
            w.put(0, 1); // unordered
            w.put(0, 1); // non-sparse
            if ci == 0 && overspec_len32 {
                // [1, 1, 32] overspecifies tree with len == 32
                w.put(0, 5); // len 1
                w.put(0, 5); // len 1
                w.put(31, 5); // len 32
            } else {
                for _ in 0..ent {
                    w.put(if ent <= 2 { 0 } else { 1 }, 5);
                }
            }
            w.put(0, 4); // lookup_type = 0
        }
        w.put(0, 6); // 1 time-domain transform
        w.put(0, 16);
        w.put(0, 6); // 1 floor (Floor0)
        w.put(0, 16); // floor_type = 0
        w.put(1, 8); // order
        w.put(44100, 16); // rate
        w.put(128, 16); // bark_map_size
        w.put(6, 6); // amp_bits
        w.put(40, 8); // amp_off
        w.put(nb_m1, 4); // number_of_books - 1
        for _ in 0..=nb_m1 {
            w.put(0, 8);
        }
        w.put(0, 6); // 1 residue (type 0)
        w.put(0, 16);
        w.put(0, 24);
        w.put(16, 24);
        w.put(15, 24);
        w.put(0, 6); // 1 classification
        w.put(0, 8); // classbook = 0
        w.put(1, 3); // cascade lo = 1
        w.put(0, 1); // no hi
        w.put(1, 8); // cascade book = 1
        w.put(0, 6); // 1 mapping (type 0)
        w.put(0, 16);
        w.put(0, 1); // 1 submap
        w.put(0, 1); // no polar
        w.put(0, 2); // reserved
        w.put(0, 8); // time
        w.put(0, 8); // floor 0
        w.put(0, 8); // res 0
        w.put(0, 6); // 1 mode
        w.put(0, 1); // block_flag = 0
        w.put(0, 16); // window_type
        w.put(0, 16); // transform_type
        w.put(0, 8); // mapping = 0
        w.put(1, 1); // framing = 1
        w.0
    };

    // 1. Repeated \x05vorbis setup packets in stage 3 (O(N^2) CPU DoS vector) -> MUST be rejected
    let valid_setup = build_setup(2, false, 0);
    let mut ogg_dos = make_ogg_page(0x02, 1, 0, &[vid.len() as u8], &vid);
    ogg_dos.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[vcom.len() as u8], &vcom));
    ogg_dos.extend_from_slice(&make_ogg_page(0x00, 1, 2, &[valid_setup.len() as u8], &valid_setup));
    ogg_dos.extend_from_slice(&make_ogg_page(0x00, 1, 3, &[valid_setup.len() as u8], &valid_setup));
    assert!(decode_memory_file(&ogg_dos, "repeated_setup.ogg").is_err());

    // 2. entries == 0 codebook -> MUST be rejected before Symphonia
    let bad_zero_ent = build_setup(0, false, 0);
    let mut ogg_ze = make_ogg_page(0x02, 1, 0, &[vid.len() as u8], &vid);
    ogg_ze.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[vcom.len() as u8], &vcom));
    ogg_ze.extend_from_slice(&make_ogg_page(0x00, 1, 2, &[bad_zero_ent.len() as u8], &bad_zero_ent));
    assert!(decode_memory_file(&ogg_ze, "zero_ent.ogg").is_err());

    // 3. Overspecified len == 32 Huffman tree ([1, 1, 32]) -> MUST be rejected before Symphonia
    let bad_huff = build_setup(3, true, 0);
    let mut ogg_hf = make_ogg_page(0x02, 1, 0, &[vid.len() as u8], &vid);
    ogg_hf.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[vcom.len() as u8], &vcom));
    ogg_hf.extend_from_slice(&make_ogg_page(0x00, 1, 2, &[bad_huff.len() as u8], &bad_huff));
    assert!(decode_memory_file(&ogg_hf, "overspec32.ogg").is_err());

    // 4. Floor0 nb_m1 == 15 -> MUST be rejected before Symphonia
    let bad_f0 = build_setup(2, false, 15);
    let mut ogg_f0 = make_ogg_page(0x02, 1, 0, &[vid.len() as u8], &vid);
    ogg_f0.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[vcom.len() as u8], &vcom));
    ogg_f0.extend_from_slice(&make_ogg_page(0x00, 1, 2, &[bad_f0.len() as u8], &bad_f0));
    assert!(decode_memory_file(&ogg_f0, "floor0_nb15.ogg").is_err());

    // 5. Pass-5 CRITICAL: Mid-Loop-2 `is_bos` smuggling before first audio packet (4 GiB OOM abort):
    //    (a) 3-page Ogg FLAC with is_last=1 BOS + dummy non-BOS page + is_bos FLAC VorbisComment OOM
    let mut flac_bos = Vec::from(&b"\x7FFLAC\x01\x00\x00\x00fLaC"[..]);
    flac_bos.extend_from_slice(&[0x80, 0x00, 0x00, 34]);
    let mut si = [0u8; 34];
    si[0..2].copy_from_slice(&4096u16.to_be_bytes());
    si[2..4].copy_from_slice(&4096u16.to_be_bytes());
    si[10..14].copy_from_slice(&[0x0A, 0xC4, 0x40, 0xF0]); // 44100 Hz, 1 ch, 16-bit
    flac_bos.extend_from_slice(&si);
    let flac_oom_cmt = [
        0x04u8, 0x00, 0x00, 0x0C, 0, 0, 0, 0, 1, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF,
    ];
    let mut ogg_flac_bos_smug = make_ogg_page(0x02, 1, 0, &[flac_bos.len() as u8], &flac_bos);
    ogg_flac_bos_smug.extend_from_slice(&make_ogg_page(0x00, 2, 0, &[1], &[0x00]));
    ogg_flac_bos_smug.extend_from_slice(&make_ogg_page(
        0x02,
        1,
        1,
        &[flac_oom_cmt.len() as u8],
        &flac_oom_cmt,
    ));
    assert!(decode_memory_file(&ogg_flac_bos_smug, "flac_bos_oom.ogg").is_err());

    //    (b) 4-page Ogg Vorbis with valid ident/comment/setup + is_bos VorbisComment OOM
    let mut vcom_oom = Vec::from(&b"\x03vorbis"[..]);
    vcom_oom.extend_from_slice(&0u32.to_le_bytes());
    vcom_oom.extend_from_slice(&1u32.to_le_bytes());
    vcom_oom.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    let mut ogg_v_bos_smug = make_ogg_page(0x02, 1, 0, &[vid.len() as u8], &vid);
    ogg_v_bos_smug.extend_from_slice(&make_ogg_page(0x00, 1, 1, &[vcom.len() as u8], &vcom));
    ogg_v_bos_smug.extend_from_slice(&make_ogg_page(0x00, 1, 2, &[valid_setup.len() as u8], &valid_setup));
    ogg_v_bos_smug.extend_from_slice(&make_ogg_page(0x02, 1, 3, &[vcom_oom.len() as u8], &vcom_oom));
    assert!(decode_memory_file(&ogg_v_bos_smug, "vorbis_bos_oom.ogg").is_err());

    //    (c) 4-page Multiplexed Ogg Opus with is_bos OpusTags OOM
    let mut opus_head = Vec::from(&b"OpusHead"[..]);
    opus_head.extend_from_slice(&[1, 1, 0, 0, 0x80, 0xBB, 0, 0, 0, 0, 0]);
    let mut opus_tags_oom = Vec::from(&b"OpusTags"[..]);
    opus_tags_oom.extend_from_slice(&0u32.to_le_bytes());
    opus_tags_oom.extend_from_slice(&1u32.to_le_bytes());
    opus_tags_oom.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    let mut ogg_op_bos_smug = make_ogg_page(0x02, 1, 0, &[flac_bos.len() as u8], &flac_bos);
    ogg_op_bos_smug.extend_from_slice(&make_ogg_page(0x02, 2, 0, &[opus_head.len() as u8], &opus_head));
    ogg_op_bos_smug.extend_from_slice(&make_ogg_page(0x00, 3, 0, &[1], &[0x00]));
    ogg_op_bos_smug.extend_from_slice(&make_ogg_page(
        0x02,
        2,
        1,
        &[opus_tags_oom.len() as u8],
        &opus_tags_oom,
    ));
    assert!(decode_memory_file(&ogg_op_bos_smug, "opus_bos_oom.ogg").is_err());
}

// =========================================================================
// 7. Expanded Architecture & DSP Sub-Algorithm Coverage Tests
// =========================================================================

#[test]
fn test_i18n_all_44_coach_advice_slots_across_all_16_langs() {
    assert_eq!(CoachAdvice::ALL.len(), CoachAdvice::COUNT);
    for &advice in &CoachAdvice::ALL {
        for li in 0..VGA_NUM_LANGS {
            let (title, what, ex_title, ex_steps) = coach_advice_texts(advice, li);
            assert!(!title.is_empty(), "Empty title for {advice:?} lang={li}");
            assert!(!what.is_empty(), "Empty what_to_do for {advice:?} lang={li}");
            assert!(!ex_title.is_empty(), "Empty exercise_title for {advice:?} lang={li}");
            assert!(!ex_steps.is_empty(), "Empty exercise_steps for {advice:?} lang={li}");
        }
    }
    // Verify NbGlottalAiryAndFry is distinct from NbGlottalHeavyOrFry in every language (no collapse!)
    for li in 0..VGA_NUM_LANGS {
        let a = coach_advice_texts(CoachAdvice::NbGlottalAiryAndFry, li);
        let b = coach_advice_texts(CoachAdvice::NbGlottalHeavyOrFry, li);
        assert_ne!(a.0, b.0, "NbGlottalAiryAndFry collapsed onto HeavyOrFry for lang={li}");
    }
}

#[test]
fn test_format_json_strict_rfc8259_parse_and_typed_summary() {
    let pcm = synth_voice_clip(44100, 2.2, 215.0, 560.0, 1850.0, 2900.0, 3950.0, 7800.0, 0.55, 0.35);
    let ad = prepare_audio_from_pcm_with_options(
        &pcm,
        44100,
        1,
        705_600,
        2.2,
        "wav",
        "pcm_s16le",
        ConditionOptions::default(),
    )
    .expect("prepare");
    let res = analyze_audio(&ad, "strict_json.wav", "strict_json.wav", 1.0).expect("analyze");

    assert_eq!(res.verdict(), Verdict::LikelyFemale);
    assert!(matches!(res.confidence(), Confidence::High | Confidence::Moderate));
    assert!(res.f1_opt().is_some());
    assert!(res.vtl_opt().is_some());
    assert!(res.hnr_opt().is_some());

    for inc_arrays in [false, true] {
        let j = format_json(&res, "en", "combined", "female", 12.3, inc_arrays);
        let val: serde_json::Value =
            serde_json::from_str(&j).expect("format_json must parse strictly with serde_json");
        assert_eq!(val["verdict_code"].as_str(), Some(res.verdict().code()));
        assert_eq!(val["confidence_code"].as_str(), Some(res.confidence().code()));
        assert_eq!(val["pillars"].as_array().map(|a| a.len()), Some(5));
        assert!(val["coaching"].as_array().is_some_and(|a| !a.is_empty()));
        assert_eq!(val["pitch_curve"].is_array(), inc_arrays);
    }

    // Typed wrapper matches string wrapper
    let c_str = build_coaching(&res, "female", "ja", 6);
    let c_typ = build_coaching_typed(&res, CoachingGoal::Female, Lang::Ja, 6);
    assert_eq!(c_str.len(), c_typ.len());
    assert_eq!(c_str[0].title, c_typ[0].title);
}

#[test]
fn test_dsp_bimodal_em_gmm_detection() {
    // Concatenate 2.0s of 115 Hz male speech + 2.0s of 230 Hz female speech -> strong bimodal split
    let mut pcm = synth_voice_clip(44100, 2.0, 115.0, 480.0, 1250.0, 2450.0, 3450.0, 5600.0, 0.25, 0.35);
    pcm.extend_from_slice(&synth_voice_clip(
        44100, 2.0, 230.0, 580.0, 1900.0, 2920.0, 3980.0, 7900.0, 0.55, 0.35,
    ));
    let ad = prepare_audio_from_pcm(&pcm, 44100, 1, 705_600, 4.0, "wav", "pcm_s16le").unwrap();
    let res = analyze_audio(&ad, "bimodal.wav", "bimodal.wav", 1.0).unwrap();
    assert!(
        res.has_bimodal && res.bimodal_d > 2.0,
        "Expected bimodal Ashman's D > 2.0, got has={} D={}",
        res.has_bimodal,
        res.bimodal_d
    );
    let warns = build_warnings(&res, "en");
    assert!(!warns.is_empty(), "Expected bimodal warning from shared build_warnings");
}

#[test]
fn test_dsp_confidence_tiers_and_spectral_denoise_snr() {
    let hi = compute_calibrated_scores(
        350, 320, 120, 26.0, 12000, 1.0, 215.0, 190.0, 2900.0, 3950.0, 14.4, 700.0, 1850.0, true,
        5.2, 20, 7800.0,
    );
    assert_eq!(hi.confidence(), Confidence::High);
    assert_eq!(hi.verdict(), Verdict::LikelyFemale);

    let lo = compute_calibrated_scores(
        18, 12, 3, 6.0, 3800, 10.0, 162.0, 145.0, -1.0, -1.0, -1.0, -1.0, -1.0, false, 0.0, 0, -1.0,
    );
    assert_eq!(lo.confidence(), Confidence::Low);

    // Steady broadband hiss + 200 Hz harmonic speech burst -> spectral_denoise_f64 reduces noise floor
    let sr = 16000u32;
    let n = (sr * 3) as usize;
    let mut noisy = vec![0.0f64; n];
    let mut seed = 0x1234_5678u64;
    for (i, slot) in noisy.iter_mut().enumerate() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let white = (((seed >> 33) as f64) / (u32::MAX as f64) - 0.5) * 0.14;
        let t = i as f64 / sr as f64;
        let speech = if (0.6..2.4).contains(&t) {
            0.35 * (2.0 * PI * 200.0 * t).sin() + 0.18 * (2.0 * PI * 400.0 * t).sin()
        } else {
            0.0
        };
        *slot = white + speech;
    }
    let noise_rms_before: f64 =
        (noisy[0..8000].iter().map(|v| v * v).sum::<f64>() / 8000.0).sqrt();
    let applied = spectral_denoise_f64(&mut noisy, sr);
    let noise_rms_after: f64 =
        (noisy[0..8000].iter().map(|v| v * v).sum::<f64>() / 8000.0).sqrt();
    assert!(applied, "spectral_denoise_f64 should engage on broadband hiss");
    assert!(
        noise_rms_after < noise_rms_before * 0.65,
        "Expected noise floor attenuation: before={noise_rms_before:.4}, after={noise_rms_after:.4}"
    );
}

#[test]
fn test_dsp_vocal_fry_octave_despike_and_sibilant_2means() {
    use crate::conditioning::{p995_norm_ref, ConditionOptions};
    use crate::dsp::yin::despike_single_frame_octaves;

    // 1. p995_norm_ref single-element edge case must not return 0.30 * peak
    let single = [0.8f64];
    let p995 = p995_norm_ref(&single, 0.8);
    assert!(p995 >= 0.79, "single-sample p995_norm_ref must stay near peak, got {p995}");

    // 2. despike_single_frame_octaves corrects isolated 2x / 0.5x spikes
    let mut seq = vec![200.0f64, 202.0, 404.0, 201.0, 199.0, 99.5, 200.0, 203.0];
    let voiced = vec![true; seq.len()];
    let fixed = despike_single_frame_octaves(&mut seq, &voiced, 500.0);
    assert_eq!(fixed, 2);
    assert!((seq[2] - 202.0).abs() < 4.0, "2x spike should be halved: {}", seq[2]);
    assert!((seq[5] - 199.0).abs() < 4.0, "0.5x dip should be doubled: {}", seq[5]);

    // 3. Vocal fry separation: 1.6s modal 210 Hz + 0.8s quieter 72 Hz creaky fry tail
    let sr = 44100u32;
    let mut fry_pcm = synth_voice_clip(sr, 1.6, 210.0, 560.0, 1850.0, 2850.0, 3900.0, 7400.0, 0.45, 0.45);
    fry_pcm.extend_from_slice(&synth_voice_clip(
        sr, 0.8, 72.0, 560.0, 1850.0, 2850.0, 3900.0, 7400.0, 0.45, 0.10,
    ));
    let ad_fry = prepare_audio_from_pcm_with_options(
        &fry_pcm,
        sr,
        1,
        sr * 16,
        2.4,
        "wav",
        "pcm_s16le",
        ConditionOptions::os_denoised(),
    )
    .unwrap();
    assert!(ad_fry.pre_denoised);
    let res_fry = analyze_audio(&ad_fry, "fry.wav", "fry.wav", 1.0).unwrap();
    assert!(
        res_fry.f0_median > 150.0 && res_fry.f0_median < 230.0,
        "Modal F0 must stay clean despite creaky tail: {}",
        res_fry.f0_median
    );
    assert!(
        res_fry.vocal_fry_pct > 1.0,
        "Expected vocal_fry_pct > 1%, got {}",
        res_fry.vocal_fry_pct
    );

    // 4. Adaptive 2-means /s/ vs /sh/ clustering: voiced speech + 3.8 kHz /sh/ bursts + 7.8 kHz /s/ bursts
    let mut sib_pcm = synth_voice_clip(sr, 2.0, 210.0, 580.0, 1880.0, 2900.0, 3950.0, 7800.0, 0.48, 0.36);
    let mut rng = 0xCAFE_BABEu32;
    let mut add_fricative = |dst: &mut Vec<f32>, hz: f64, dur_s: f64| {
        let n = (sr as f64 * dur_s) as usize;
        let r = (-PI * 900.0 / sr as f64).exp();
        let w = 2.0 * PI * hz / sr as f64;
        let (b0, a1, a2) = (1.0 - r, -2.0 * r * w.cos(), r * r);
        let (mut y1, mut y2, mut prev) = (0.0, 0.0, 0.0);
        for _ in 0..n {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let wn = ((rng >> 8) as f64 / 8_388_608.0) - 1.0;
            let hp = wn - prev;
            prev = wn;
            let o = b0 * hp - a1 * y1 - a2 * y2;
            y2 = y1;
            y1 = o;
            dst.push((o * 0.55).clamp(-0.9, 0.9) as f32);
        }
    };
    for _ in 0..4 {
        add_fricative(&mut sib_pcm, 3800.0, 0.14);
        sib_pcm.extend(std::iter::repeat_n(0.0f32, 2205));
        add_fricative(&mut sib_pcm, 7800.0, 0.14);
        sib_pcm.extend(std::iter::repeat_n(0.0f32, 2205));
    }
    let ad_sib = prepare_audio_from_pcm(&sib_pcm, sr, 1, sr * 16, sib_pcm.len() as f64 / sr as f64, "wav", "pcm_s16le").unwrap();
    let res_sib = analyze_audio(&ad_sib, "sib.wav", "sib.wav", 1.0).unwrap();
    assert!(
        res_sib.sibilant_frames >= 5 && res_sib.sibilant_cog_hz > 6200.0,
        "2-means must isolate upper /s/ cluster (>6200 Hz) from /sh/ (3800 Hz): frames={} cog={:.0}",
        res_sib.sibilant_frames,
        res_sib.sibilant_cog_hz
    );

    // 5. Whitespace-padded identity in format_markdown_ex matches Female header cleanly
    let md_trim = format_markdown_ex(&res_sib, "en", "beginner", " female ", 5.0, "2026-12-25");
    assert!(md_trim.contains("Female") && !md_trim.contains("Nonbinary"));
}

#[test]
fn test_sec_pass1_mp4_dos_caps_mpeg_smuggling_sinc_nan_and_bidi() {
    // 1. Arabic Letter Mark U+061C stripped in Markdown inline sanitization
    let cleaned = sanitize_md_inline("voice\u{061C}\u{202E}clip.wav");
    assert!(!cleaned.contains('\u{061C}') && !cleaned.contains('\u{202E}'));

    // 2. Non-finite sample in resample_sinc_f64 must not cause sidelobe cancellation spike
    let mut sig = vec![0.25f64; 200];
    sig[100] = f64::NAN;
    let resampled = resample_sinc_f64(&sig, 44100, 16000).unwrap();
    assert!(resampled.iter().all(|v| v.is_finite() && v.abs() < 2.0));

    // 3. Known non-MPEG containers & binary formats carrying incidental 0xFF 0xFB must be rejected
    let mut qt_wide = vec![0u8; 64];
    qt_wide[0..8].copy_from_slice(&[0, 0, 0, 8, b'w', b'i', b'd', b'e']);
    qt_wide[16..20].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
    assert!(decode_memory_file(&qt_wide, "clip.mov").is_err());

    let mut jpeg_fake = vec![0xFF, 0xD8, 0xFF, 0xFE, 0x00, 0x10];
    jpeg_fake.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert!(decode_memory_file(&jpeg_fake, "photo.jpg").is_err());

    // 4. MP4 O(N^2) / overflow / elst overread guards
    #[cfg(feature = "full-codecs")]
    {
        use crate::decoders::test_validate_mp4_boxes;

        let make_box = |tag: &[u8; 4], payload: &[u8]| -> Vec<u8> {
            let mut b = ((8 + payload.len()) as u32).to_be_bytes().to_vec();
            b.extend_from_slice(tag);
            b.extend_from_slice(payload);
            b
        };

        // 4a. stts entry count > 8192 rejected
        let mut stts_p = vec![0u8; 8 + 8193 * 8];
        stts_p[4..8].copy_from_slice(&8193u32.to_be_bytes());
        assert!(!test_validate_mp4_boxes(&make_box(b"stts", &stts_p)));

        // 4b. trun with has_dur and sample_count = 4097 rejected
        let mut trun_p = vec![0u8; 8 + 4097 * 4];
        trun_p[2] = 0x01; // flags = 0x000100 (has_dur)
        trun_p[4..8].copy_from_slice(&4097u32.to_be_bytes());
        assert!(!test_validate_mp4_boxes(&make_box(b"trun", &trun_p)));

        // 4c. cumulative stride==0 trun boxes summing > 250_000 rejected (prevents u32 overflow / CPU DoS)
        let mut trun_z = vec![0u8; 8];
        trun_z[4..8].copy_from_slice(&100_000u32.to_be_bytes());
        let one_trun = make_box(b"trun", &trun_z);
        let mut traf_p = Vec::new();
        for _ in 0..3 {
            traf_p.extend_from_slice(&one_trun);
        }
        assert!(!test_validate_mp4_boxes(&make_box(b"traf", &traf_p)));

        // 4d. elst huge entry_count overread rejected
        let mut elst_p = vec![0u8; 20];
        elst_p[4..8].copy_from_slice(&999u32.to_be_bytes());
        assert!(!test_validate_mp4_boxes(&make_box(b"elst", &elst_p)));

        // 4e. >32 trak boxes inside moov rejected
        let mut moov_p = Vec::new();
        for _ in 0..33 {
            moov_p.extend_from_slice(&make_box(b"trak", &[]));
        }
        assert!(!test_validate_mp4_boxes(&make_box(b"moov", &moov_p)));
    }
}

#[test]
fn test_sec_pass2_odd_list_adpcm_male_fry_format_and_adts_midframe() {
    // 1. Male vocal fry > 18% with Pillar 3 (H1-H2) unavailable must NOT fabricate +0.0 dB
    let mut r = VgaResult::default();
    r.scores.has_prob[3] = false;
    r.h1_h2_median_db = 0.0;
    r.vocal_fry_pct = 24.0;
    for lang in ["en", "de", "ja"] {
        let items = crate::build_coaching(&r, "male", lang, 6);
        let gl = items
            .iter()
            .find(|c| c.key == "glottal")
            .expect("male vocal fry card must be emitted");
        assert!(
            !gl.current_vs_target.contains("+0.0") && !gl.current_vs_target.contains("H1"),
            "unexpected H1-H2 text when has_prob[3]==false ({lang}): {}",
            gl.current_vs_target
        );
    }

    // 2. Odd-length LIST chunk in ADPCM WAV must be rejected (blocks Symphonia double-pad desync)
    #[cfg(feature = "full-codecs")]
    {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF\x00\x00\x00\x00WAVE");
        // Valid IMA-ADPCM fmt chunk (20 bytes)
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&20u32.to_le_bytes());
        wav.extend_from_slice(&0x0011u16.to_le_bytes()); // IMA ADPCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&44100u32.to_le_bytes());
        wav.extend_from_slice(&22050u32.to_le_bytes());
        wav.extend_from_slice(&256u16.to_le_bytes()); // block_align
        wav.extend_from_slice(&4u16.to_le_bytes()); // bits
        wav.extend_from_slice(&2u16.to_le_bytes()); // extra_size
        wav.extend_from_slice(&505u16.to_le_bytes()); // samples_per_block
        // Odd-length LIST chunk (csz = 5: "INFO\0" + 1 pad byte)
        wav.extend_from_slice(b"LIST");
        wav.extend_from_slice(&5u32.to_le_bytes());
        wav.extend_from_slice(b"INFO\x00\x00");
        // Minimal data chunk
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&256u32.to_le_bytes());
        wav.extend_from_slice(&[0u8; 256]);
        let riff_len = (wav.len() - 8) as u32;
        wav[4..8].copy_from_slice(&riff_len.to_le_bytes());
        assert!(decode_memory_file(&wav, "odd_list_adpcm.wav").is_err());
    }

    // 3. Incidental 0xFF 0xF0 bytes at off > 0 before valid consecutive MP3 frames must NOT abort scan
    let mut junk_mp3 = vec![0x00, 0x11, 0xFF, 0xF0, 0x50, 0x80, 0x01, 0x00, 0x00, 0xAA, 0xBB];
    // Append 2 consecutive valid MPEG-1 Layer III 128kbps 44.1kHz frames (417 bytes each: FF FB 90 00)
    for _ in 0..2 {
        junk_mp3.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
        junk_mp3.resize(junk_mp3.len() + 413, 0x00);
    }
    let det = crate::decoders::sanitize_for_symphonia(std::borrow::Cow::Borrowed(&junk_mp3));
    assert!(
        matches!(
            det,
            crate::decoders::SanitizeDecision::Accepted(_, off, crate::decoders::SymphContainer::Mpa) if off == 11
        ),
        "expected Mpa at offset 11 despite incidental 0xFF 0xF0 at off=2"
    );
}

#[test]
fn test_sec_malformed_vs_unsupported_container_classification() {
    // 1. Hostile / corrupt recognized containers -> MalformedContainer (!is_unsupported_container)
    let mut bad_flac = Vec::from(&b"fLaC"[..]);
    bad_flac.extend_from_slice(&[0x06, 0xFF, 0xFF, 0xFF]);
    bad_flac.extend_from_slice(&[0u8; 24]);
    let e_flac = decode_memory_file(&bad_flac, "bad.flac").unwrap_err();
    assert_eq!(e_flac, crate::VgaError::MalformedContainer);
    assert!(!e_flac.is_unsupported_container());

    let mut png_bytes = Vec::from(&b"\x89PNG\r\n\x1a\n"[..]);
    png_bytes.resize(32, 0);
    let e_png = decode_memory_file(&png_bytes, "img.png").unwrap_err();
    assert_eq!(e_png, crate::VgaError::MalformedContainer);
    assert!(!e_png.is_unsupported_container());

    #[cfg(feature = "full-codecs")]
    {
        let mut bad_mp4 = Vec::new();
        bad_mp4.extend_from_slice(&20u32.to_be_bytes());
        bad_mp4.extend_from_slice(b"ftypisom\x00\x00\x02\x00isom");
        bad_mp4.extend_from_slice(&20u32.to_be_bytes());
        bad_mp4.extend_from_slice(b"stsz\x00\x00\x00\x00\x00\x00\x00\x00\x7F\xFF\xFF\xFF");
        let e_mp4 = decode_memory_file(&bad_mp4, "bad.m4a").unwrap_err();
        assert_eq!(e_mp4, crate::VgaError::MalformedContainer);
        assert!(!e_mp4.is_unsupported_container());
    }

    // 2. Legitimate unsupported containers (Ogg/Opus, RF64, AMR, AVI) -> UnsupportedFormat (fallback allowed!)
    let mut opus_head = Vec::from(&b"OpusHead"[..]);
    opus_head.extend_from_slice(&[1, 1, 0, 0, 0x80, 0xBB, 0, 0, 0, 0, 0]);
    let mut opus_tags = Vec::from(&b"OpusTags"[..]);
    opus_tags.extend_from_slice(&0u32.to_le_bytes());
    opus_tags.extend_from_slice(&0u32.to_le_bytes());
    let mut valid_opus = make_ogg_page(0x02, 42, 0, &[opus_head.len() as u8], &opus_head);
    valid_opus.extend_from_slice(&make_ogg_page(
        0x00,
        42,
        1,
        &[opus_tags.len() as u8],
        &opus_tags,
    ));
    let e_opus = decode_memory_file(&valid_opus, "note.opus").unwrap_err();
    assert_eq!(e_opus, crate::VgaError::UnsupportedFormat);
    assert!(e_opus.is_unsupported_container());

    let mut rf64 = Vec::from(&b"RF64\xFF\xFF\xFF\xFFWAVEds64"[..]);
    rf64.resize(48, 0);
    assert!(decode_memory_file(&rf64, "big.wav").unwrap_err().is_unsupported_container());

    let mut avi = Vec::from(&b"RIFF\x20\x00\x00\x00AVI LIST"[..]);
    avi.resize(48, 0);
    assert!(decode_memory_file(&avi, "clip.avi").unwrap_err().is_unsupported_container());
}

#[test]
fn test_dsp_polarity_inverted_stereo_wav_preserved() {
    let sr = 16000u32;
    let mono = synth_voice_clip(sr, 2.2, 215.0, 780.0, 2000.0, 2950.0, 3980.0, 0.0, 1.30, 0.30);
    let n_frames = mono.len();
    let data_bytes = n_frames * 4; // 2 channels * i16
    let mut wav = Vec::with_capacity(44 + data_bytes);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&((36 + data_bytes) as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&2u16.to_le_bytes()); // stereo
    wav.extend_from_slice(&sr.to_le_bytes());
    wav.extend_from_slice(&(sr * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    for &s in &mono {
        let l = (s * 32767.0).round().clamp(-32767.0, 32767.0) as i16;
        let r = -l; // exact 180-degree polarity inversion!
        wav.extend_from_slice(&l.to_le_bytes());
        wav.extend_from_slice(&r.to_le_bytes());
    }
    let ad = decode_memory_file(&wav, "inverted_stereo.wav")
        .expect("Polarity-inverted stereo WAV must not cancel to silence");
    let res = analyze_audio(&ad, "inverted_stereo.wav", "inverted_stereo.wav", 1.0)
        .expect("Polarity-inverted stereo clip must analyze cleanly");
    assert!((204.0..=226.0).contains(&res.f0_median), "f0={}", res.f0_median);
    assert!(res.female_pct > 65.0, "female_pct={}", res.female_pct);
}

#[test]
fn test_cycle2_yin_fft_flatline_dc_bias_delayed_stereo_and_malformed_wav() {
    // 1. Constant/flatline signal MUST remain unvoiced in FFT-accelerated YIN (zero hallucinated F0!)
    let sr = 16000u32;
    let n_samp = sr as usize;
    let hop = 160usize;
    let w_len = 512usize;
    let tau_min = 35usize;
    let tau_max = 290usize;
    let n_frames = (n_samp - w_len - tau_max) / hop;
    let flat = vec![0.5f64; n_samp];
    let out_flat = crate::dsp::yin::yin_pitch_track(&flat, sr, hop, w_len, tau_min, tau_max, n_frames);
    assert!(
        out_flat.f0.iter().all(|&v| v < 0.0),
        "Constant DC flatline must never hallucinate voiced F0: {:?}",
        out_flat.f0.iter().copied().find(|&v| v > 0.0)
    );

    // 2. Heavy DC-biased 200 Hz sine MUST recover 200 Hz accurately (no catastrophic cancellation)
    let biased: Vec<f64> = (0..n_samp)
        .map(|i| 1e5 + 0.05 * (2.0 * std::f64::consts::PI * 200.0 * i as f64 / sr as f64).sin())
        .collect();
    let out_biased = crate::dsp::yin::yin_pitch_track(&biased, sr, hop, w_len, tau_min, tau_max, n_frames);
    let voiced: Vec<f64> = out_biased.f0.iter().copied().filter(|&v| v > 0.0).collect();
    assert!(!voiced.is_empty(), "DC-biased 200 Hz tone must track pitch");
    let med = voiced[voiced.len() / 2];
    assert!(
        (195.0..=205.0).contains(&med),
        "Expected ~200 Hz on DC-biased sine, got {med:.2} Hz"
    );

    // 3. Polarity-inverted stereo WAV preceded by 2.4 s of leading silence MUST still recover speech!
    let speech = synth_voice_clip(16000, 1.8, 215.0, 780.0, 2000.0, 2950.0, 3980.0, 0.0, 1.30, 0.30);
    let silent_frames = 16000usize * 24 / 10; // 2.4 s (> 2.0 s probe window!)
    let total_frames = silent_frames + speech.len();
    let data_bytes = total_frames * 4;
    let mut wav = Vec::with_capacity(44 + data_bytes);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&((36 + data_bytes) as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16000u32.to_le_bytes());
    wav.extend_from_slice(&(16000u32 * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    wav.resize(wav.len() + silent_frames * 4, 0);
    for &s in &speech {
        let l = (s * 32767.0).round().clamp(-32767.0, 32767.0) as i16;
        let r = -l;
        wav.extend_from_slice(&l.to_le_bytes());
        wav.extend_from_slice(&r.to_le_bytes());
    }
    let ad = decode_memory_file(&wav, "delayed_inverted.wav")
        .expect("Polarity-inverted stereo after 2.4s silence must decode cleanly");
    let res = analyze_audio(&ad, "delayed_inverted.wav", "delayed_inverted.wav", 1.0)
        .expect("Delayed polarity-inverted stereo must analyze cleanly");
    assert!((204.0..=226.0).contains(&res.f0_median), "f0={}", res.f0_median);

    // 4. Malformed RIFF/WAVE PCM headers MUST classify as MalformedContainer (NOT UnsupportedFormat)
    let mut bad_wav = Vec::new();
    bad_wav.extend_from_slice(b"RIFF");
    bad_wav.extend_from_slice(&44u32.to_le_bytes());
    bad_wav.extend_from_slice(b"WAVEfmt ");
    bad_wav.extend_from_slice(&16u32.to_le_bytes());
    bad_wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bad_wav.extend_from_slice(&0u16.to_le_bytes()); // invalid 0 channels!
    bad_wav.extend_from_slice(&44100u32.to_le_bytes());
    bad_wav.extend_from_slice(&88200u32.to_le_bytes());
    bad_wav.extend_from_slice(&2u16.to_le_bytes());
    bad_wav.extend_from_slice(&16u16.to_le_bytes());
    bad_wav.extend_from_slice(b"data");
    bad_wav.extend_from_slice(&8u32.to_le_bytes());
    bad_wav.extend_from_slice(&[0u8; 8]);
    let err = decode_memory_file(&bad_wav, "corrupt_ch0.wav").unwrap_err();
    assert_eq!(err, crate::VgaError::MalformedContainer);
    assert!(!err.is_unsupported_container());
}

#[test]
fn test_v321_extensible_wav_chunk_order_mp4_mkv_and_summary_scrub() {
    // 1. Malformed WAVE_FORMAT_EXTENSIBLE PCM (bits=7) MUST classify as MalformedContainer (not UnsupportedFormat!)
    let mut ext_wav = Vec::new();
    ext_wav.extend_from_slice(b"RIFF");
    ext_wav.extend_from_slice(&68u32.to_le_bytes()); // 4 + 8+40 + 8+8 = 68
    ext_wav.extend_from_slice(b"WAVEfmt ");
    ext_wav.extend_from_slice(&40u32.to_le_bytes());
    ext_wav.extend_from_slice(&0xFFFEu16.to_le_bytes()); // WAVE_FORMAT_EXTENSIBLE
    ext_wav.extend_from_slice(&1u16.to_le_bytes());
    ext_wav.extend_from_slice(&44100u32.to_le_bytes());
    ext_wav.extend_from_slice(&44100u32.to_le_bytes());
    ext_wav.extend_from_slice(&1u16.to_le_bytes());
    ext_wav.extend_from_slice(&7u16.to_le_bytes()); // invalid 7-bit PCM!
    ext_wav.extend_from_slice(&22u16.to_le_bytes());
    ext_wav.extend_from_slice(&7u16.to_le_bytes());
    ext_wav.extend_from_slice(&0u32.to_le_bytes());
    ext_wav.extend_from_slice(&1u16.to_le_bytes()); // KSDATAFORMAT_SUBTYPE_PCM
    ext_wav.extend_from_slice(&[
        0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
    ]);
    ext_wav.extend_from_slice(b"data");
    ext_wav.extend_from_slice(&8u32.to_le_bytes());
    ext_wav.extend_from_slice(&[0u8; 8]);
    let err = decode_memory_file(&ext_wav, "bad_extensible.wav").unwrap_err();
    assert_eq!(err, crate::VgaError::MalformedContainer);

    // 2. WAV with `data` preceding `fmt ` MUST reject as MalformedContainer
    let mut rev_wav = Vec::new();
    rev_wav.extend_from_slice(b"RIFF");
    rev_wav.extend_from_slice(&48u32.to_le_bytes());
    rev_wav.extend_from_slice(b"WAVEdata");
    rev_wav.extend_from_slice(&8u32.to_le_bytes());
    rev_wav.extend_from_slice(&[0u8; 8]);
    rev_wav.extend_from_slice(b"fmt ");
    rev_wav.extend_from_slice(&20u32.to_le_bytes());
    rev_wav.extend_from_slice(&0x0011u16.to_le_bytes()); // IMA ADPCM
    rev_wav.extend_from_slice(&1u16.to_le_bytes());
    rev_wav.extend_from_slice(&44100u32.to_le_bytes());
    rev_wav.extend_from_slice(&22050u32.to_le_bytes());
    rev_wav.extend_from_slice(&256u16.to_le_bytes());
    rev_wav.extend_from_slice(&4u16.to_le_bytes());
    rev_wav.extend_from_slice(&2u16.to_le_bytes());
    rev_wav.extend_from_slice(&505u16.to_le_bytes());
    assert_eq!(
        decode_memory_file(&rev_wav, "data_before_fmt.wav").unwrap_err(),
        crate::VgaError::MalformedContainer
    );

    // 3. MP4 with stsc first_sample u32 overflow MUST reject as MalformedContainer
    #[cfg(feature = "full-codecs")]
    {
        let mut stsc = Vec::new();
        stsc.extend_from_slice(&36u32.to_be_bytes());
        stsc.extend_from_slice(b"stsc");
        stsc.extend_from_slice(&0u32.to_be_bytes()); // version/flags
        stsc.extend_from_slice(&2u32.to_be_bytes()); // 2 entries
        stsc.extend_from_slice(&1u32.to_be_bytes());
        stsc.extend_from_slice(&0x10000u32.to_be_bytes());
        stsc.extend_from_slice(&1u32.to_be_bytes());
        stsc.extend_from_slice(&0x20000u32.to_be_bytes());
        stsc.extend_from_slice(&1u32.to_be_bytes());
        stsc.extend_from_slice(&1u32.to_be_bytes());
        let mut mp4 = Vec::new();
        mp4.extend_from_slice(&20u32.to_be_bytes());
        mp4.extend_from_slice(b"ftypisom\0\0\0\0");
        mp4.extend_from_slice(&((8 + stsc.len()) as u32).to_be_bytes());
        mp4.extend_from_slice(b"moov");
        mp4.extend_from_slice(&stsc);
        assert_eq!(
            decode_memory_file(&mp4, "stsc_overflow.m4a").unwrap_err(),
            crate::VgaError::MalformedContainer
        );

        // 4. MKV SimpleBlock with rel_ts == i16::MIN (-32768) MUST reject as MalformedContainer
        let mut mkv = vec![
            0x1A, 0x45, 0xDF, 0xA3, 0x84, 0x42, 0x86, 0x81, 0x01, // EBML header
            0x18, 0x53, 0x80, 0x67, 0xFF, // unknown-size Segment
            0x1F, 0x43, 0xB6, 0x75, 0x88, // Cluster (len 8)
            0xA3, 0x86, // SimpleBlock (len 6)
            0x81, // track 1
            0x80, 0x00, // rel_ts = i16::MIN!
            0x00, // flags (no lacing)
            0x00, 0x00, // payload
        ];
        mkv.extend_from_slice(&[0u8; 4]);
        assert_eq!(
            decode_memory_file(&mkv, "rel_ts_min.mkv").unwrap_err(),
            crate::VgaError::MalformedContainer
        );
    }

    // 5. VgaSummary::scrubbed must sanitize poisoned scores.female_pct & scores.male_pct
    let mut sum = crate::VgaSummary::default();
    sum.scores.female_pct = f64::NAN;
    sum.scores.male_pct = f64::INFINITY;
    let clean = sum.scrubbed();
    assert!(clean.scores.female_pct.is_finite() && clean.scores.female_pct == 0.0);
    assert!(clean.scores.male_pct.is_finite() && clean.scores.male_pct == 0.0);

    // 6. Nonbinary glottal coaching without Pillar 3 (H1-H2) must emit Fry-only target (no "H1-H2 --")
    let mut r = crate::VgaResult::default();
    r.scores.has_prob[3] = false;
    r.has_h1_h2 = false;
    r.vocal_fry_pct = 12.0;
    for lang in ["en", "de", "fr"] {
        let items = crate::build_coaching(&r, "nonbinary", lang, 6);
        let glot = items
            .iter()
            .find(|c| c.key == "glottal")
            .expect("high fry triggers glottal coaching");
        assert!(
            !glot.current_vs_target.contains("H1-H2") && !glot.current_vs_target.contains("--"),
            "lang={lang} leaked H1-H2 placeholder: {}",
            glot.current_vs_target
        );
    }
}

#[cfg(feature = "full-codecs")]
#[test]
fn test_v322_mkv_overflow_guards() {
    // 1. Cluster Timestamp (0xE7) > i64::MAX must reject as MalformedContainer
    let mut mkv_ts = valid_mkv_ebml();
    mkv_ts.extend_from_slice(&[
        0x18, 0x53, 0x80, 0x67, 0xFF, // Segment (unknown size)
        0x1F, 0x43, 0xB6, 0x75, 0x8A, // Cluster (len 10)
        0xE7, 0x88,                   // Timestamp (8 bytes)
        0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // i64::MAX + 1
    ]);
    assert_eq!(
        decode_memory_file(&mkv_ts, "cluster_ts_i64_ovf.mkv").unwrap_err(),
        crate::VgaError::MalformedContainer
    );

    // 2. Non-core SeekHead entry (Chapters 0x1043A770) with SeekPosition u64::MAX must reject
    let mut mkv_seek = valid_mkv_ebml();
    let seek_entry: &[u8] = &[
        0x53, 0xAB, 0x84, 0x10, 0x43, 0xA7, 0x70, // SeekID = Chapters (non-core)
        0x53, 0xAC, 0x88, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // SeekPosition = u64::MAX
    ];
    let mut seek_elem = vec![0x4D, 0xBB, 0x80 | (seek_entry.len() as u8)];
    seek_elem.extend_from_slice(seek_entry);
    mkv_seek.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_seek.extend_from_slice(&[0x11, 0x4D, 0x9B, 0x74, 0x80 | (seek_elem.len() as u8)]);
    mkv_seek.extend_from_slice(&seek_elem);
    assert_eq!(
        decode_memory_file(&mkv_seek, "seek_noncore_ovf.mkv").unwrap_err(),
        crate::VgaError::MalformedContainer
    );

    // 3. Cues CueClusterPosition (0xF1) overflowing segment_start + pos must reject
    let mut mkv_cues = valid_mkv_ebml();
    let cue_track_pos: &[u8] = &[
        0xF1, 0x88, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, // CueClusterPosition = u64::MAX
    ];
    let mut cue_pt = vec![0xB7, 0x80 | (cue_track_pos.len() as u8)];
    cue_pt.extend_from_slice(cue_track_pos);
    let mut cues = vec![0xBB, 0x80 | (cue_pt.len() as u8)];
    cues.extend_from_slice(&cue_pt);
    mkv_cues.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, 0xFF]);
    mkv_cues.extend_from_slice(&[0x1C, 0x53, 0xBB, 0x6B, 0x80 | (cues.len() as u8)]);
    mkv_cues.extend_from_slice(&cues);
    assert_eq!(
        decode_memory_file(&mkv_cues, "cues_pos_ovf.mkv").unwrap_err(),
        crate::VgaError::MalformedContainer
    );
}

#[test]
fn test_v323_yin_and_lpc_exact_fit_last_frame() {
    use crate::dsp::formants::lpc_autocorr_batch;
    use crate::dsp::yin::yin_pitch_track;

    // 1. YIN exact-fit: x.len() == w_len + tau_max (single frame fitting exact buffer end)
    let sr = 16_000u32;
    let w_len = 320usize;
    let tau_min = 32usize;
    let tau_max = 266usize;
    let n_exact = w_len + tau_max;
    let tone: Vec<f64> = (0..n_exact)
        .map(|i| 0.4 * (2.0 * PI * 200.0 * i as f64 / sr as f64).sin())
        .collect();
    let yin = yin_pitch_track(&tone, sr, 160, w_len, tau_min, tau_max, 1);
    assert!(
        (yin.f0[0] - 200.0).abs() < 4.0,
        "YIN must track exact-fitting last frame (got f0={})",
        yin.f0[0]
    );

    // 2. LPC exact-fit: x.len() == s + win_len + 1
    let win_len = 250usize;
    let x_lpc: Vec<f64> = (0..(win_len + 1))
        .map(|i| {
            0.3 * (2.0 * PI * 500.0 * i as f64 / 10_000.0).sin()
                + 0.2 * (2.0 * PI * 1500.0 * i as f64 / 10_000.0).sin()
        })
        .collect();
    let (_coeffs, valid) = lpc_autocorr_batch(&x_lpc, &[0], win_len, 12, 0.97);
    assert!(
        valid[0],
        "LPC must accept exact-fitting last frame (s + win_len + 1 == x.len())"
    );
    let (_coeffs2, valid2) = lpc_autocorr_batch(&x_lpc[..win_len], &[0], win_len, 12, 0.97);
    assert!(
        !valid2[0],
        "LPC must reject frame short by 1 sample (s + win_len + 1 > x.len())"
    );
}

#[test]
fn test_v323_fmt_c_template_unsigned_and_general_float() {
    use crate::i18n::{fmt_c_template, FmtArg};

    // %u formats unsigned without '+' sign and handles wrapping negative i64 to u64
    assert_eq!(fmt_c_template("%u", &[FmtArg::Int(42)]), "42");
    assert_eq!(fmt_c_template("%+u", &[FmtArg::Int(42)]), "42");
    assert_eq!(fmt_c_template("%04u", &[FmtArg::Int(7)]), "0007");
    assert_eq!(
        fmt_c_template("%u", &[FmtArg::Int(-1)]),
        u64::MAX.to_string()
    );
    assert_eq!(fmt_c_template("%u", &[FmtArg::Float(-5.0)]), "0");
    assert_eq!(fmt_c_template("%u", &[FmtArg::Float(12.6)]), "13");

    // %g strips trailing zeros, switches to scientific notation for extreme exponents,
    // and chooses fixed vs. scientific from the POST-ROUNDING exponent (ISO C99 §7.19.6.1p8).
    assert_eq!(fmt_c_template("%g", &[FmtArg::Float(123.4500)]), "123.45");
    assert_eq!(fmt_c_template("%g", &[FmtArg::Float(42.0)]), "42");
    assert_eq!(fmt_c_template("%.3g", &[FmtArg::Float(1234.0)]), "1.23e+03");
    assert_eq!(fmt_c_template("%g", &[FmtArg::Float(0.0000123)]), "1.23e-05");
    assert_eq!(fmt_c_template("%+g", &[FmtArg::Float(-0.0)]), "+0");
    assert_eq!(fmt_c_template("%.3g", &[FmtArg::Float(999.9)]), "1e+03");
    assert_eq!(fmt_c_template("%.1g", &[FmtArg::Float(0.00009999)]), "0.0001");
    assert_eq!(fmt_c_template("%.3g", &[FmtArg::Float(0.09999)]), "0.1");
    assert_eq!(fmt_c_template("%.2g", &[FmtArg::Float(-99.6)]), "-1e+02");
}

#[test]
fn test_v323_vtl_matches_delta_f_exactly() {
    // Deterministic odd & even formant-spacing median consistency (`vtl = 17500 / df_med`)
    let mut odd_df = vec![1000.0, 1100.0, 1200.0];
    let odd_med = median_in_place(&mut odd_df);
    assert!((35000.0 / (2.0 * odd_med) - 17500.0 / 1100.0).abs() < 1e-12);

    let mut even_df = vec![1000.0, 1200.0];
    let even_med = median_in_place(&mut even_df);
    let derived_vtl = 35000.0 / (2.0 * even_med);
    let independent_vtl_med = median_copy(&[17500.0 / 1000.0, 17500.0 / 1200.0]);
    assert!(
        (derived_vtl * even_med - 17500.0).abs() < 1e-12
            && (derived_vtl - independent_vtl_med).abs() > 0.1,
        "Even-length VTL must satisfy exact 17500 / df_med identity"
    );

    let fem = synth_voice_clip(44100, 2.2, 220.0, 560.0, 1980.0, 2950.0, 4150.0, 0.0, 0.7, 0.4);
    let audio = prepare_audio_from_pcm(&fem, 44100, 1, 44100 * 16, 2.2, "wav", "pcm_s16le").unwrap();
    let res = analyze_audio(&audio, "fem.wav", "fem.wav", 1.0).unwrap();
    assert!(res.delta_f_hz > 0.0 && res.vtl_cm > 0.0);
    // Allow only 0.005 cm rounding slack from 0.1 Hz `delta_f_hz` quantization + 0.01 cm `vtl_cm` rounding
    let vtl_lo = 17500.0 / (res.delta_f_hz + 0.05);
    let vtl_hi = 17500.0 / (res.delta_f_hz - 0.05);
    assert!(
        res.vtl_cm >= vtl_lo - 0.01 && res.vtl_cm <= vtl_hi + 0.01,
        "vtl_cm ({}) outside quantization interval [{vtl_lo:.3}, {vtl_hi:.3}] for delta_f_hz={}",
        res.vtl_cm,
        res.delta_f_hz
    );
}

#[test]
fn test_v324_live_and_offline_exact_fit_terminal_yin_frames() {
    // 1. `count_voiced_sec_i16` on exact-fit 580-sample 16 kHz voiced tone (w=320 + tau_max=260)
    let sr = 16_000u32;
    let exact_580_i16: Vec<i16> = (0..580)
        .map(|i| (16000.0 * (2.0 * PI * 210.0 * i as f64 / sr as f64).sin()) as i16)
        .collect();
    let voiced_s = count_voiced_sec_i16(&exact_580_i16, sr, 0.5, 1.0);
    assert!(
        voiced_s >= 0.019,
        "count_voiced_sec_i16 must score exact-fit 580-sample frame (got {voiced_s}s)"
    );
    let short_579_i16 = &exact_580_i16[..579];
    assert_eq!(
        count_voiced_sec_i16(short_579_i16, sr, 0.5, 1.0),
        0.0,
        "579-sample input (< w + tau_max) must return 0.0s"
    );

    // 2. `eval_live_buffer` exact-fit terminal frame: 580 + 2 * 320 = 1220 samples (>= 1024)
    // yields 3 frames (0, 320, 640) instead of dropping frame 2 via floor division.
    let exact_1220_f32: Vec<f32> = (0..1220)
        .map(|i| 0.45 * (2.0 * PI * 210.0 * i as f64 / sr as f64).sin() as f32)
        .collect();
    let snap = eval_live_buffer(&exact_1220_f32, sr, 1.0);
    assert_eq!(
        snap.voiced_count, 3,
        "eval_live_buffer on 1220-sample exact-fit 16 kHz tone must track all 3 frames (got {})",
        snap.voiced_count
    );
}

#[test]
fn test_v325_scrubbed_sibilant_sentinel_fmt_padding_bw_and_denoise_tail() {
    use crate::i18n::{fmt_c_template, FmtArg};

    // 1. `scrubbed()` must reset both sibilant fields to -1.0 when peak is unmeasured (-1.0)
    let sum = VgaSummary {
        sibilant_cog_hz: 6400.0,
        sibilant_peak_hz: -1.0,
        ..VgaSummary::default()
    };
    let sc = sum.scrubbed();
    assert_eq!(sc.sibilant_cog_hz, -1.0);
    assert_eq!(sc.sibilant_peak_hz, -1.0);

    // 2. `%s`, `%f`, `%g` honor width and zero_pad flags cleanly
    assert_eq!(fmt_c_template("%5s", &[FmtArg::Str("hi")]), "   hi");
    assert_eq!(fmt_c_template("%06.1f", &[FmtArg::Float(3.5)]), "0003.5");
    assert_eq!(fmt_c_template("%+07.1f", &[FmtArg::Float(-3.5)]), "-0003.5");
    assert_eq!(fmt_c_template("%6g", &[FmtArg::Float(42.0)]), "    42");
    assert_eq!(fmt_c_template("%06g", &[FmtArg::Float(42.0)]), "000042");

    // 3. `estimate_bandwidth` evaluates an exact-fit single window (`n_sig == win_s`)
    let exact_win = vec![0.25f64; 640];
    let bw = estimate_bandwidth(None, &exact_win, 16_000);
    assert!((3400..=8000).contains(&bw), "unexpected exact-fit bw={bw}");

    // 4. `spectral_denoise_f64` covers trailing `< hop` samples when `(n - nfft) % hop != 0`
    let sr = 16_000u32;
    let n = 16_000 + 63; // (n - 512) % 128 != 0
    let mut noisy = vec![0.0f64; n];
    for (i, slot) in noisy.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        // Alternate speech burst (0.0..0.5s) and steady hiss (0.5..1.0s) so denoiser engages
        let hiss = 0.04 * ((i as f64 * 1.7321).sin());
        let voice = if i < 8000 {
            0.35 * (2.0 * PI * 210.0 * t).sin()
        } else {
            0.0
        };
        *slot = voice + hiss;
    }
    let orig_tail = noisy[n - 32..].to_vec();
    if spectral_denoise_f64(&mut noisy, sr) {
        let diff: f64 = noisy[n - 32..]
            .iter()
            .zip(orig_tail.iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(
            diff > 1e-4,
            "Trailing <hop samples must be denoised by anchored final STFT frame (diff={diff})"
        );
    }
}
