//! Exact 1400x1540 offscreen Studio Report Card PNG renderer, reusing all 5 live charts via `Canvas`.

use tiny_skia::Pixmap;
use vga_core::{
    build_beginner_summary, build_pillar_text, encode_png_opaque_rgba_mem, ext_str, hz_to_note,
    lang_idx, md_lbl, tr_conf, tr_verdict, ui_str, VgaResult, U_APP_TITLE, U_AX_PITCH, U_AX_SIB,
    U_AX_SOFT, U_AX_VOWEL, U_AX_VTL, U_DET_SEC1, U_FEMALE_LIKELIHOOD, U_FEMALE_W, U_GAUGE_L,
    U_GAUGE_M, U_GAUGE_R, U_MALE_LIKELIHOOD, U_MALE_W, U_NA, U_NEUTRAL_W, U_NOT_MEASURED,
    U_RPT_DATE, U_RPT_FOOTER,
    U_SUMMARY_TITLE, U_VOICED_WORD, VGA_APP_VERSION, X_AND_METRIC_JITTER_FRY, X_PEAK_RMS_LBL,
};
use vga_icon::render_studio_icon_rgba;

use crate::charts::{
    draw_pitch_histogram_into, draw_pitch_timeline_into, draw_radar_into, draw_vowel_space_into,
    draw_vtl_ladder_into, effective_profile_mode,
};
use crate::palette::{Canvas, Rgb, ThemePalette};
use crate::text::{
    draw_pill_badge_c, draw_text_c, draw_text_role_c, draw_text_wrapped, measure_text_width,
    FontRole, TextAlign,
};

fn blit_straight_rgba_onto_pixmap(pm: &mut Pixmap, src_rgba: &[u8], sw: u32, sh: u32, dx: i32, dy: i32) {
    let pw = pm.width() as i32;
    let ph = pm.height() as i32;
    let dst = pm.data_mut();
    for sy in 0..sh as i32 {
        let py = dy + sy;
        if py < 0 || py >= ph {
            continue;
        }
        for sx in 0..sw as i32 {
            let px = dx + sx;
            if px < 0 || px >= pw {
                continue;
            }
            let si = ((sy as usize) * (sw as usize) + (sx as usize)) * 4;
            let sa = src_rgba[si + 3] as u32;
            if sa == 0 {
                continue;
            }
            let sr = src_rgba[si] as u32;
            let sg = src_rgba[si + 1] as u32;
            let sb = src_rgba[si + 2] as u32;
            let a = sa + 1;
            let inv = 256 - a;
            let pr = (sr * a) >> 8;
            let pg = (sg * a) >> 8;
            let pb = (sb * a) >> 8;
            let di = ((py as usize) * (pw as usize) + (px as usize)) * 4;
            dst[di] = (pr + ((dst[di] as u32 * inv) >> 8)).min(255) as u8;
            dst[di + 1] = (pg + ((dst[di + 1] as u32 * inv) >> 8)).min(255) as u8;
            dst[di + 2] = (pb + ((dst[di + 2] as u32 * inv) >> 8)).min(255) as u8;
            dst[di + 3] = 255;
        }
    }
}

/// Render the canonical `1400 x 1540` PNG Studio Report Card in memory (compact 24-bit RGB PNG).
pub fn render_report_card_png(
    res: &VgaResult,
    identity: &str,
    lang: &str,
    expl_mode: &str,
    date_str: &str,
    dark: bool,
) -> Option<Vec<u8>> {
    const W: u32 = 1400;
    const H: u32 = 1540;
    let pal = ThemePalette::for_mode(dark);
    let li = lang_idx(lang);
    let mut pm = Pixmap::new(W, H)?;
    pm.fill(pal.win_bg.opaque());

    let mut c = Canvas::new(&mut pm, 1.0);
    if !pal.high_contrast {
        let a_side: u8 = if dark { 24 } else { 34 };
        let a_bot: u8 = if dark { 16 } else { 22 };
        c.draw_radial_glow(W as f32 * 0.16, 150.0, 380.0, pal.female_glow, a_side);
        c.draw_radial_glow(W as f32 * 0.84, 150.0, 380.0, pal.male_glow, a_side);
        c.draw_radial_glow(W as f32 * 0.50, H as f32 - 40.0, 380.0, pal.iris_glow, a_bot);
    }

    let mx = 32.0f32;
    let mw = 1336.0f32;
    let mut y = 22.0f32;

    // 1. Header Strip (h = 74px)
    c.draw_studio_card(pal, mx, y, mw, 74.0, 8.0, pal.header_bg, pal.card_border);
    let icon = render_studio_icon_rgba(48);
    blit_straight_rgba_onto_pixmap(c.pm, &icon, 48, 48, (mx + 14.0) as i32, (y + 13.0) as i32);
    draw_text_role_c(&mut c, ui_str(li, U_APP_TITLE), mx + 74.0, y + 12.0, 612.0, 18.0, true, FontRole::Display, pal.text, 255, TextAlign::Left);
    draw_text_role_c(
        &mut c,
        &format!("{VGA_APP_VERSION} · {}", res.filename),
        mx + 74.0,
        y + 41.0,
        612.0,
        11.5,
        false,
        FontRole::Mono,
        pal.muted,
        255,
        TextAlign::Left,
    );
    if !date_str.is_empty() {
        draw_text_role_c(
            &mut c,
            &format!("{}: {date_str}", ui_str(li, U_RPT_DATE)),
            mx + 700.0,
            y + 16.0,
            mw - 716.0,
            11.5,
            true,
            FontRole::Mono,
            pal.mint,
            255,
            TextAlign::Right,
        );
    }
    let r = res.summary.scrubbed();
    let an_dur = r.analyzed_duration_s;
    let v_dur = r.voiced_duration_s;
    let snr = r.snr_db;
    draw_text_role_c(
        &mut c,
        &format!(
            "{an_dur:.1}s ({} {v_dur:.1}s) | {} Hz | SNR {snr:.1} dB",
            ui_str(li, U_VOICED_WORD),
            res.orig_sr,
        ),
        mx + 700.0,
        y + 42.0,
        mw - 716.0,
        11.0,
        false,
        FontRole::Mono,
        pal.muted,
        255,
        TextAlign::Right,
    );
    y += 86.0;

    // 2. Verdict Hero Card (h = 136px) — strictly clipped interior radial glows (no bleed over header!)
    c.draw_studio_card(pal, mx, y, mw, 136.0, 8.0, pal.card_bg, pal.card_border);
    if !pal.high_contrast {
        if let Some(clip_path) =
            crate::palette::rounded_rect_path(mx + 1.0, y + 1.0, mw - 2.0, 134.0, 7.0)
        {
            for (gx, gc) in [(mx + 130.0, pal.female_glow), (mx + mw - 130.0, pal.male_glow)] {
                if let Some(sh) = tiny_skia::RadialGradient::new(
                    tiny_skia::Point::from_xy(gx, y + 48.0),
                    0.0,
                    tiny_skia::Point::from_xy(gx, y + 48.0),
                    200.0,
                    vec![
                        tiny_skia::GradientStop::new(0.0, gc.color(if pal.dark { 34 } else { 22 })),
                        tiny_skia::GradientStop::new(1.0, gc.color(0)),
                    ],
                    tiny_skia::SpreadMode::Pad,
                    tiny_skia::Transform::identity(),
                ) {
                    let p = tiny_skia::Paint {
                        shader: sh,
                        anti_alias: true,
                        ..Default::default()
                    };
                    c.pm.fill_path(
                        &clip_path,
                        &p,
                        tiny_skia::FillRule::Winding,
                        tiny_skia::Transform::identity(),
                        None,
                    );
                }
            }
        }
    }
    c.draw_f2m_gradient_bar(pal, mx + 2.0, y + 1.0, mw - 4.0, 3.0, 1.5);

    let fp = r.female_pct.clamp(0.0, 100.0);
    let mp = r.male_pct.clamp(0.0, 100.0);
    draw_text_role_c(&mut c, &format!("{fp:.1}%"), mx + 24.0, y + 11.0, 260.0, 34.0, true, FontRole::Display, pal.female, 255, TextAlign::Left);
    draw_text_c(&mut c, ui_str(li, U_FEMALE_LIKELIHOOD), mx + 24.0, y + 54.0, 260.0, 10.5, true, pal.muted, TextAlign::Left);

    draw_text_role_c(&mut c, &format!("{mp:.1}%"), mx + mw - 284.0, y + 11.0, 260.0, 34.0, true, FontRole::Display, pal.male, 255, TextAlign::Right);
    draw_text_c(&mut c, ui_str(li, U_MALE_LIKELIHOOD), mx + mw - 284.0, y + 54.0, 260.0, 10.5, true, pal.muted, TextAlign::Right);

    let verdict = tr_verdict(r.scores.verdict_code, lang);
    let conf = tr_conf(r.scores.conf_code, lang);
    let (v_fg, v_bg) = if fp >= 60.0 {
        (pal.female, pal.female_bg)
    } else if mp >= 60.0 {
        (pal.male, pal.male_bg)
    } else {
        (pal.overlap, pal.overlap_bg)
    };
    let vw = measure_text_width(verdict, 12.0, true) + 24.0;
    let conf_s = format!("  ·  {conf}");
    let cw = measure_text_width(&conf_s, 11.5, false);
    let cx0 = mx + (mw - (vw + cw)) * 0.5;
    draw_pill_badge_c(&mut c, cx0, y + 16.0, verdict, 12.0, v_bg.opaque(), Some(v_fg.opaque()), v_fg, 12.0, 24.0);
    draw_text_c(&mut c, &conf_s, cx0 + vw, y + 20.0, cw + 10.0, 11.5, false, pal.muted, TextAlign::Left);

    let f0_med = r.f0_median;
    let f0_note = hz_to_note(f0_med);
    let vtl_s = if r.vtl_cm > 0.0 {
        format!("{:.2} cm", r.vtl_cm)
    } else {
        ui_str(li, U_NA).into()
    };
    let sub_meta = format!("F0 {f0_med:.1} Hz ({f0_note})  |  VTL {vtl_s}  |  SNR {snr:.1} dB");
    draw_text_role_c(&mut c, &sub_meta, mx + 240.0, y + 48.0, mw - 480.0, 11.0, false, FontRole::Mono, pal.muted, 255, TextAlign::Center);

    let gx = mx + 24.0;
    let gy = y + 82.0;
    let gw = mw - 48.0;
    c.draw_f2m_gradient_bar(pal, gx, gy, gw, 16.0, 8.0);
    c.draw_line(gx + gw * 0.5, gy - 2.0, gx + gw * 0.5, gy + 18.0, pal.card_bg.opaque(), 2.0);
    let nx = gx + ((1.0 - (fp / 100.0).clamp(0.0, 1.0)) as f32) * gw;
    c.fill_round_rect(nx - 6.0, gy - 5.0, 12.0, 26.0, 5.0, pal.card_bg.opaque());
    c.stroke_round_rect(nx - 6.0, gy - 5.0, 12.0, 26.0, 5.0, v_fg.opaque(), 2.0);
    c.fill_round_rect(nx - 2.0, gy - 1.0, 4.0, 18.0, 2.0, pal.needle.opaque());

    draw_text_c(&mut c, ui_str(li, U_GAUGE_L), gx, gy + 24.0, 240.0, 10.5, true, pal.female, TextAlign::Left);
    draw_text_c(&mut c, ui_str(li, U_GAUGE_M), gx, gy + 24.0, gw, 10.5, false, pal.muted, TextAlign::Center);
    draw_text_c(&mut c, ui_str(li, U_GAUGE_R), gx + gw - 240.0, gy + 24.0, 240.0, 10.5, true, pal.male, TextAlign::Right);
    y += 148.0;

    // 3. Overview Row (h = 310px)
    let ov_h = 310.0f32;
    let lw = 982.0f32;
    let rw = 340.0f32;
    let sum_h = 128.0f32;
    c.draw_studio_card(pal, mx, y, lw, sum_h, 7.0, pal.sum_bg, pal.sum_border);
    draw_text_role_c(&mut c, ui_str(li, U_SUMMARY_TITLE), mx + 16.0, y + 12.0, lw - 32.0, 13.0, true, FontRole::Display, pal.text, 255, TextAlign::Left);
    let bsum = build_beginner_summary(res, lang);
    draw_text_wrapped(c.pm, &bsum, mx + 16.0, y + 36.0, lw - 32.0, sum_h - 44.0, 11.5, false, pal.text);

    let pt_y = y + sum_h + 10.0;
    let pt_h = ov_h - sum_h - 10.0;
    c.draw_studio_card(pal, mx, pt_y, lw, pt_h, 7.0, pal.card_bg, pal.card_border);
    let mode = effective_profile_mode(res, identity);
    let row_h = (pt_h - 14.0) / 5.0;
    for i in 0..5 {
        let ry = pt_y + 7.0 + i as f32 * row_h;
        let pt = build_pillar_text(res, i, lang, expl_mode);
        let summary_str = if r.scores.has_prob[i] {
            pt.measured_summary.as_str()
        } else if crate::text::measure_text_width_role(&pt.measured_summary, 10.5, false, FontRole::Mono) > 445.0 {
            ui_str(li, U_NOT_MEASURED)
        } else {
            pt.measured_summary.as_str()
        };
        draw_text_c(&mut c, &pt.short_name, mx + 16.0, ry + 7.0, 165.0, 11.5, true, pal.text, TextAlign::Left);
        draw_text_role_c(&mut c, summary_str, mx + 188.0, ry + 7.0, 445.0, 10.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Left);
        let bx = mx + 644.0;
        let by = ry + 11.0;
        let bw = 180.0f32;
        if r.scores.has_prob[i] && r.scores.probs[i].is_finite() {
            c.draw_f2m_gradient_bar(pal, bx, by, bw, 8.0, 4.0);
            let p = r.scores.probs[i].clamp(0.0, 1.0);
            let pnx = bx + ((1.0 - p) as f32) * bw;
            c.fill_round_rect(pnx - 3.0, by - 3.0, 6.0, 14.0, 2.0, pal.needle.opaque());
            let (disp_v, disp_lbl, col) = match mode {
                0 => (p * 100.0, ui_str(li, U_FEMALE_W), pal.female),
                1 => ((1.0 - p) * 100.0, ui_str(li, U_MALE_W), pal.male),
                _ => ((1.0 - (p - 0.5).abs() * 2.0) * 100.0, ui_str(li, U_NEUTRAL_W), pal.purple_txt),
            };
            draw_text_role_c(
                &mut c,
                &format!("{disp_v:.0}% {disp_lbl}"),
                bx + bw + 14.0,
                ry + 7.0,
                134.0,
                10.5,
                true,
                FontRole::Mono,
                col,
                255,
                TextAlign::Left,
            );
        } else {
            c.fill_round_rect(bx, by, bw, 8.0, 4.0, pal.chart_bg.opaque());
            c.stroke_round_rect(bx, by, bw, 8.0, 4.0, pal.grid.opaque(), 1.0);
            draw_text_role_c(&mut c, ui_str(li, U_NA), bx + bw + 14.0, ry + 7.0, 134.0, 10.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Left);
        }
    }

    let rx = mx + lw + 14.0;
    c.draw_studio_card(pal, rx, y, rw, ov_h, 7.0, pal.card_bg, pal.card_border);
    draw_radar_into(&mut c, rx, y, rw, ov_h, res, identity, lang, pal);
    y += ov_h + 12.0;

    // 4. Pitch Graphics Row (h = 328px)
    let pg_h = 328.0f32;
    c.draw_studio_card(pal, mx, y, 720.0, pg_h, 6.0, pal.card_bg, pal.card_border);
    draw_pitch_timeline_into(&mut c, mx, y, 720.0, pg_h, res, lang, pal, an_dur);
    c.draw_studio_card(pal, mx + 734.0, y, 602.0, pg_h, 6.0, pal.card_bg, pal.card_border);
    draw_pitch_histogram_into(&mut c, mx + 734.0, y, 602.0, pg_h, res, lang, pal);
    y += pg_h + 12.0;

    // 5. Resonance Row (h = 402px)
    let res_h = 402.0f32;
    c.draw_studio_card(pal, mx, y, 661.0, res_h, 6.0, pal.card_bg, pal.card_border);
    draw_vowel_space_into(&mut c, mx, y, 661.0, res_h, res, lang, pal);
    c.draw_studio_card(pal, mx + 675.0, y, 661.0, res_h, 6.0, pal.card_bg, pal.card_border);
    draw_vtl_ladder_into(&mut c, mx + 675.0, y, 661.0, res_h, res, lang, pal);
    y += res_h + 12.0;

    // 6. 4-Card Bottom Acoustic Metrics Strip (h = 148px)
    let bot_h = 148.0f32;
    let cw4 = (mw - 48.0) / 4.0;
    let na = ui_str(li, U_NA);
    let fmt_pos = |v: f64| -> String {
        if v > 0.0 { format!("{v:.0} Hz") } else { na.into() }
    };
    let f1s = fmt_pos(r.f1_median);
    let f2s = fmt_pos(r.f2_median);
    let f3s = fmt_pos(r.f3_median);
    let f4s = fmt_pos(r.f4_median);
    let df_s = fmt_pos(r.delta_f_hz);
    let hhs = if r.has_h1_h2 {
        format!("{:+.2} dB", r.h1_h2_median_db)
    } else {
        na.into()
    };
    let hnrs = if r.hnr_median_db > -90.0 {
        format!("{:.1} dB", r.hnr_median_db)
    } else {
        na.into()
    };
    let sibs = if r.sibilant_cog_hz > 0.0 {
        format!("{:.0} Hz ({})", r.sibilant_cog_hz, r.sibilant_frames)
    } else {
        na.into()
    };

    let cards: [(&str, Rgb, [String; 4]); 4] = [
        (
            ui_str(li, U_AX_PITCH),
            pal.female,
            [
                format!("{}: {f0_med:.1} Hz ({f0_note})", md_lbl(5, li)),
                format!("Ø / SD: {:.1} / ±{:.1} Hz", r.f0_mean, r.f0_std_hz),
                format!("P10–P90: {:.0}–{:.0} Hz", r.f0_p10, r.f0_p90),
                format!("P25–P75: {:.1}–{:.1} Hz", r.f0_p25, r.f0_p75),
            ],
        ),
        (
            ui_str(li, U_AX_VTL),
            pal.primary_bg,
            [
                format!("F1 / F2: {f1s} / {f2s}"),
                format!("F3 / F4: {f3s} / {f4s}"),
                format!("VTL / ΔF: {vtl_s} | {df_s}"),
                format!("{}: {}", ui_str(li, U_AX_VOWEL), r.clean_vowel_frames),
            ],
        ),
        (
            ui_str(li, U_AX_SOFT),
            pal.mint,
            [
                format!("H1–H2: {hhs}"),
                format!("HNR: {hnrs}"),
                format!("{}: {sibs}", ui_str(li, U_AX_SIB)),
                format!(
                    "{}: {:.2}% / {:.1}%",
                    ext_str(li, X_AND_METRIC_JITTER_FRY),
                    r.jitter_local_pct,
                    r.vocal_fry_pct
                ),
            ],
        ),
        (
            ui_str(li, U_DET_SEC1)
                .strip_prefix("1. ")
                .unwrap_or(ui_str(li, U_DET_SEC1)),
            pal.male,
            [
                format!("{} / {} · {} Hz", res.format_name, res.codec, res.orig_sr),
                format!("{an_dur:.2}s ({} {v_dur:.2}s)", ui_str(li, U_VOICED_WORD)),
                format!("SNR / BW: {snr:.1} dB | ~{} Hz", r.effective_bandwidth_hz),
                format!(
                    "{}: {:.1} / {:.1} dBFS",
                    ext_str(li, X_PEAK_RMS_LBL),
                    r.orig_peak_dbfs,
                    r.orig_rms_dbfs
                ),
            ],
        ),
    ];

    for (i, (title, accent, lines)) in cards.iter().enumerate() {
        let cx = mx + i as f32 * (cw4 + 16.0);
        c.draw_studio_card(pal, cx, y, cw4, bot_h, 6.0, pal.card_bg, pal.card_border);
        c.fill_round_rect(cx + 2.0, y + 1.0, cw4 - 4.0, 3.0, 1.5, accent.opaque());
        draw_text_role_c(&mut c, title, cx + 14.0, y + 14.0, cw4 - 28.0, 12.0, true, FontRole::Display, pal.text, 255, TextAlign::Left);
        for (j, line) in lines.iter().enumerate() {
            draw_text_role_c(&mut c, line, cx + 14.0, y + 40.0 + j as f32 * 24.0, cw4 - 28.0, 10.5, false, FontRole::Mono, pal.muted, 255, TextAlign::Left);
        }
    }

    // Branding Footer (preserves GPL-3.0 Section 7(b) N3K0CH1 attribution — non-overlapping left/right boxes)
    let fy = y + bot_h + 14.0;
    draw_text_c(&mut c, ui_str(li, U_RPT_FOOTER), mx, fy, mw * 0.64, 11.0, true, pal.muted, TextAlign::Left);
    if !date_str.is_empty() {
        draw_text_role_c(
            &mut c,
            &format!("{}: {date_str}", ui_str(li, U_RPT_DATE)),
            mx + mw * 0.66,
            fy,
            mw * 0.34,
            10.5,
            false,
            FontRole::Mono,
            pal.muted,
            255,
            TextAlign::Right,
        );
    }

    encode_png_opaque_rgba_mem(pm.data(), W, H)
}
