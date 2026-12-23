//! Exact 1400x1540 offscreen Studio Report Card PNG renderer, reusing all 5 live charts.

use tiny_skia::Pixmap;
use vga_core::{
    build_beginner_summary, build_pillar_text, encode_png_rgba_mem, ext_str, hz_to_note, lang_idx,
    tr_conf, tr_verdict, ui_str, VgaResult, U_APP_TITLE, U_AX_PITCH, U_AX_SIB, U_AX_SOFT,
    U_AX_VOWEL, U_AX_VTL, U_DET_SEC1, U_FEMALE_LIKELIHOOD, U_FEMALE_W, U_GAUGE_L, U_GAUGE_M,
    U_GAUGE_R, U_MALE_LIKELIHOOD, U_MALE_W, U_NA, U_NEUTRAL_W, U_RPT_DATE, U_RPT_FOOTER,
    U_SUMMARY_TITLE, U_VOICED_WORD, VGA_APP_VERSION, VGA_MD_LBL, X_AND_METRIC_JITTER_FRY,
};

use crate::charts::{
    draw_pitch_histogram_into, draw_pitch_timeline_into, draw_radar_into, draw_vowel_space_into,
    draw_vtl_ladder_into, effective_profile_mode,
};
use crate::icon::render_studio_icon_rgba;
use crate::palette::*;
use crate::text::*;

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

/// Render the canonical `1400 x 1540` PNG Studio Report Card in memory.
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

    // Ambient aurora washes
    let a_side: u8 = if dark { 24 } else { 34 };
    let a_bot: u8 = if dark { 16 } else { 22 };
    draw_radial_glow(&mut pm, W as f32 * 0.16, 150.0, 380.0, pal.female_glow, a_side);
    draw_radial_glow(&mut pm, W as f32 * 0.84, 150.0, 380.0, pal.male_glow, a_side);
    draw_radial_glow(&mut pm, W as f32 * 0.50, H as f32 - 40.0, 380.0, pal.iris_glow, a_bot);

    let mx = 32.0f32;
    let mw = 1336.0f32;
    let mut y = 22.0f32;

    // 1. Header Strip (h = 74px)
    draw_studio_card(&mut pm, pal, mx, y, mw, 74.0, 8.0, pal.header_bg, pal.card_border);
    let icon = render_studio_icon_rgba(48);
    blit_straight_rgba_onto_pixmap(&mut pm, &icon, 48, 48, (mx + 14.0) as i32, (y + 13.0) as i32);
    draw_text(&mut pm, ui_str(li, U_APP_TITLE), mx + 74.0, y + 14.0, 680.0, 17.0, true, pal.text, TextAlign::Left);
    draw_text(
        &mut pm,
        &format!("{VGA_APP_VERSION} · {}", res.filename),
        mx + 74.0,
        y + 41.0,
        680.0,
        12.0,
        false,
        pal.muted,
        TextAlign::Left,
    );
    if !date_str.is_empty() {
        draw_text(
            &mut pm,
            &format!("{}: {date_str}", ui_str(li, U_RPT_DATE)),
            mx + 700.0,
            y + 16.0,
            mw - 716.0,
            12.0,
            true,
            pal.mint,
            TextAlign::Right,
        );
    }
    draw_text(
        &mut pm,
        &format!(
            "{:.1}s ({} {:.1}s) | {} Hz | SNR {:.1} dB",
            res.analyzed_duration_s,
            ui_str(li, U_VOICED_WORD),
            res.voiced_duration_s,
            res.orig_sr,
            res.snr_db
        ),
        mx + 700.0,
        y + 42.0,
        mw - 716.0,
        11.5,
        false,
        pal.muted,
        TextAlign::Right,
    );
    y += 86.0;

    // 2. Verdict Hero Card (h = 136px)
    draw_studio_card(&mut pm, pal, mx, y, mw, 136.0, 8.0, pal.card_bg, pal.card_border);
    draw_radial_glow(&mut pm, mx + 120.0, y + 40.0, 220.0, pal.female_glow, 32);
    draw_radial_glow(&mut pm, mx + mw - 120.0, y + 40.0, 220.0, pal.male_glow, 32);
    draw_f2m_gradient_bar(&mut pm, pal, mx + 2.0, y + 1.0, mw - 4.0, 3.0, 1.5);

    draw_text(&mut pm, &format!("{:.1}%", res.female_pct), mx + 24.0, y + 14.0, 260.0, 32.0, true, pal.female, TextAlign::Left);
    draw_text(&mut pm, ui_str(li, U_FEMALE_LIKELIHOOD), mx + 24.0, y + 54.0, 260.0, 10.5, true, pal.muted, TextAlign::Left);

    draw_text(&mut pm, &format!("{:.1}%", res.male_pct), mx + mw - 284.0, y + 14.0, 260.0, 32.0, true, pal.male, TextAlign::Right);
    draw_text(&mut pm, ui_str(li, U_MALE_LIKELIHOOD), mx + mw - 284.0, y + 54.0, 260.0, 10.5, true, pal.muted, TextAlign::Right);

    let verdict = tr_verdict(res.scores.verdict_code, lang);
    let conf = tr_conf(res.scores.conf_code, lang);
    let (v_fg, v_bg) = if res.female_pct >= 60.0 {
        (pal.female, pal.female_bg)
    } else if res.male_pct >= 60.0 {
        (pal.male, pal.male_bg)
    } else {
        (pal.overlap, pal.overlap_bg)
    };
    let vw = measure_text_width(verdict, 12.0, true) + 24.0;
    let conf_s = format!("  ·  {conf}");
    let cw = measure_text_width(&conf_s, 11.5, false);
    let cx0 = mx + (mw - (vw + cw)) * 0.5;
    draw_pill_badge(&mut pm, cx0, y + 16.0, verdict, 12.0, v_bg.opaque(), Some(v_fg.opaque()), v_fg, 12.0, 24.0);
    draw_text(&mut pm, &conf_s, cx0 + vw, y + 20.0, cw + 10.0, 11.5, false, pal.muted, TextAlign::Left);

    let f0_note = hz_to_note(res.f0_median);
    let vtl_s = if res.vtl_cm > 0.0 { format!("{:.2} cm", res.vtl_cm) } else { ui_str(li, U_NA).into() };
    let sub_meta = format!("F0 {:.1} Hz ({f0_note})  |  VTL {vtl_s}  |  SNR {:.1} dB", res.f0_median, res.snr_db);
    draw_text(&mut pm, &sub_meta, mx + 240.0, y + 48.0, mw - 480.0, 11.5, false, pal.muted, TextAlign::Center);

    // Spectrum bar (h=16px)
    let gx = mx + 24.0;
    let gy = y + 82.0;
    let gw = mw - 48.0;
    draw_f2m_gradient_bar(&mut pm, pal, gx, gy, gw, 16.0, 8.0);
    draw_line(&mut pm, gx + gw * 0.5, gy - 2.0, gx + gw * 0.5, gy + 18.0, pal.card_bg.opaque(), 2.0);
    let nx = gx + ((1.0 - (res.female_pct / 100.0).clamp(0.0, 1.0)) as f32) * gw;
    fill_round_rect(&mut pm, nx - 6.0, gy - 5.0, 12.0, 26.0, 5.0, pal.card_bg.opaque());
    stroke_round_rect(&mut pm, nx - 6.0, gy - 5.0, 12.0, 26.0, 5.0, v_fg.opaque(), 2.0);
    fill_round_rect(&mut pm, nx - 2.0, gy - 1.0, 4.0, 18.0, 2.0, pal.needle.opaque());

    draw_text(&mut pm, ui_str(li, U_GAUGE_L), gx, gy + 24.0, 240.0, 10.5, true, pal.female, TextAlign::Left);
    draw_text(&mut pm, ui_str(li, U_GAUGE_M), gx, gy + 24.0, gw, 10.5, false, pal.muted, TextAlign::Center);
    draw_text(&mut pm, ui_str(li, U_GAUGE_R), gx + gw - 240.0, gy + 24.0, 240.0, 10.5, true, pal.male, TextAlign::Right);
    y += 148.0;

    // 3. Overview Row (h = 310px): Left Summary + 5-Pillar Table (982px), Right Radar (340px)
    let ov_h = 310.0f32;
    let lw = 982.0f32;
    let rw = 340.0f32;
    let sum_h = 128.0f32;
    draw_studio_card(&mut pm, pal, mx, y, lw, sum_h, 7.0, pal.sum_bg, pal.sum_border);
    draw_text(&mut pm, ui_str(li, U_SUMMARY_TITLE), mx + 16.0, y + 12.0, lw - 32.0, 13.0, true, pal.text, TextAlign::Left);
    let bsum = build_beginner_summary(res, lang);
    draw_text_wrapped(&mut pm, &bsum, mx + 16.0, y + 36.0, lw - 32.0, sum_h - 44.0, 11.5, false, pal.text);

    // 5-Pillar Compact Bar Table
    let pt_y = y + sum_h + 10.0;
    let pt_h = ov_h - sum_h - 10.0;
    draw_studio_card(&mut pm, pal, mx, pt_y, lw, pt_h, 7.0, pal.card_bg, pal.card_border);
    let mode = effective_profile_mode(res, identity);
    let row_h = (pt_h - 14.0) / 5.0;
    for i in 0..5 {
        let ry = pt_y + 7.0 + i as f32 * row_h;
        let pt = build_pillar_text(res, i, lang, expl_mode);
        draw_text(&mut pm, &pt.short_name, mx + 16.0, ry + 7.0, 165.0, 11.5, true, pal.text, TextAlign::Left);
        draw_text(&mut pm, &pt.measured_summary, mx + 188.0, ry + 7.0, 445.0, 11.0, false, pal.muted, TextAlign::Left);
        let bx = mx + 644.0;
        let by = ry + 11.0;
        let bw = 180.0f32;
        if res.scores.has_prob[i] {
            draw_f2m_gradient_bar(&mut pm, pal, bx, by, bw, 8.0, 4.0);
            let p = res.scores.probs[i];
            let pnx = bx + ((1.0 - p).clamp(0.0, 1.0) as f32) * bw;
            fill_round_rect(&mut pm, pnx - 3.0, by - 3.0, 6.0, 14.0, 2.0, pal.needle.opaque());
            let (disp_v, disp_lbl, col) = match mode {
                0 => (p * 100.0, ui_str(li, U_FEMALE_W), pal.female),
                1 => ((1.0 - p) * 100.0, ui_str(li, U_MALE_W), pal.male),
                _ => ((1.0 - (p - 0.5).abs() * 2.0) * 100.0, ui_str(li, U_NEUTRAL_W), pal.purple_txt),
            };
            draw_text(
                &mut pm,
                &format!("{disp_v:.0}% {disp_lbl}"),
                bx + bw + 14.0,
                ry + 7.0,
                134.0,
                11.0,
                true,
                col,
                TextAlign::Left,
            );
        } else {
            fill_round_rect(&mut pm, bx, by, bw, 8.0, 4.0, pal.chart_bg.opaque());
            stroke_round_rect(&mut pm, bx, by, bw, 8.0, 4.0, pal.grid.opaque(), 1.0);
            draw_text(&mut pm, ui_str(li, U_NA), bx + bw + 14.0, ry + 7.0, 134.0, 11.0, false, pal.muted, TextAlign::Left);
        }
    }

    // Right Radar Card
    let rx = mx + lw + 14.0;
    draw_studio_card(&mut pm, pal, rx, y, rw, ov_h, 7.0, pal.card_bg, pal.card_border);
    draw_radar_into(&mut pm, rx, y, rw, ov_h, res, identity, lang, pal, None, true);
    y += ov_h + 12.0;

    // 4. Pitch Graphics Row (h = 328px): Left Timeline 720px, Right Histogram 602px
    let pg_h = 328.0f32;
    draw_studio_card(&mut pm, pal, mx, y, 720.0, pg_h, 6.0, pal.card_bg, pal.card_border);
    draw_pitch_timeline_into(&mut pm, mx, y, 720.0, pg_h, res, lang, pal, 0.0, res.analyzed_duration_s, false, None, true);
    draw_studio_card(&mut pm, pal, mx + 734.0, y, 602.0, pg_h, 6.0, pal.card_bg, pal.card_border);
    draw_pitch_histogram_into(&mut pm, mx + 734.0, y, 602.0, pg_h, res, lang, pal, None, true);
    y += pg_h + 12.0;

    // 5. Resonance Row (h = 402px): Left Vowel Space 661px, Right VTL Ladder 661px
    let res_h = 402.0f32;
    draw_studio_card(&mut pm, pal, mx, y, 661.0, res_h, 6.0, pal.card_bg, pal.card_border);
    draw_vowel_space_into(&mut pm, mx, y, 661.0, res_h, res, lang, pal, None, true);
    draw_studio_card(&mut pm, pal, mx + 675.0, y, 661.0, res_h, 6.0, pal.card_bg, pal.card_border);
    draw_vtl_ladder_into(&mut pm, mx + 675.0, y, 661.0, res_h, res, lang, pal, None, true);
    y += res_h + 12.0;

    // 6. 4-Card Bottom Acoustic Metrics Strip (h = 148px)
    let bot_h = 148.0f32;
    let cw4 = (mw - 48.0) / 4.0;
    let na = ui_str(li, U_NA);
    let f1s = if res.f1_median > 0.0 { format!("{:.0} Hz", res.f1_median) } else { na.into() };
    let f2s = if res.f2_median > 0.0 { format!("{:.0} Hz", res.f2_median) } else { na.into() };
    let f3s = if res.f3_median > 0.0 { format!("{:.0} Hz", res.f3_median) } else { na.into() };
    let f4s = if res.f4_median > 0.0 { format!("{:.0} Hz", res.f4_median) } else { na.into() };
    let df_s = if res.delta_f_hz > 0.0 { format!("{:.0} Hz", res.delta_f_hz) } else { na.into() };
    let hhs = if res.has_h1_h2 { format!("{:+.2} dB", res.h1_h2_median_db) } else { na.into() };
    let hnrs = if res.hnr_median_db > -90.0 { format!("{:.1} dB", res.hnr_median_db) } else { na.into() };
    let sibs = if res.sibilant_cog_hz > 0.0 { format!("{:.0} Hz ({})", res.sibilant_cog_hz, res.sibilant_frames) } else { na.into() };

    let cards: [(&str, Rgb, [String; 4]); 4] = [
        (
            ui_str(li, U_AX_PITCH),
            pal.female,
            [
                format!("{}: {:.1} Hz ({f0_note})", VGA_MD_LBL[5][li], res.f0_median),
                format!("Ø / SD: {:.1} / ±{:.1} Hz", res.f0_mean, res.f0_std_hz),
                format!("P10–P90: {:.0}–{:.0} Hz", res.f0_p10, res.f0_p90),
                format!("P25–P75: {:.1}–{:.1} Hz", res.f0_p25, res.f0_p75),
            ],
        ),
        (
            ui_str(li, U_AX_VTL),
            pal.primary_bg,
            [
                format!("F1 / F2: {f1s} / {f2s}"),
                format!("F3 / F4: {f3s} / {f4s}"),
                format!("VTL / ΔF: {vtl_s} | {df_s}"),
                format!("{}: {}", ui_str(li, U_AX_VOWEL), res.clean_vowel_frames),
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
                    res.jitter_local_pct,
                    res.vocal_fry_pct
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
                format!("{:.2}s ({} {:.2}s)", res.analyzed_duration_s, ui_str(li, U_VOICED_WORD), res.voiced_duration_s),
                format!("SNR / BW: {:.1} dB | ~{} Hz", res.snr_db, res.effective_bandwidth_hz),
                format!("Peak / RMS: {:.1} / {:.1} dBFS", res.orig_peak_dbfs, res.orig_rms_dbfs),
            ],
        ),
    ];

    for (i, (title, accent, lines)) in cards.iter().enumerate() {
        let cx = mx + i as f32 * (cw4 + 16.0);
        draw_studio_card(&mut pm, pal, cx, y, cw4, bot_h, 6.0, pal.card_bg, pal.card_border);
        fill_round_rect(&mut pm, cx + 2.0, y + 1.0, cw4 - 4.0, 3.0, 1.5, accent.opaque());
        draw_text(&mut pm, title, cx + 14.0, y + 14.0, cw4 - 28.0, 12.0, true, pal.text, TextAlign::Left);
        for (j, line) in lines.iter().enumerate() {
            draw_text(&mut pm, line, cx + 14.0, y + 40.0 + j as f32 * 24.0, cw4 - 28.0, 11.0, false, pal.muted, TextAlign::Left);
        }
    }

    // Branding Footer (preserves GPL-3.0 Section 7(b) N3K0CH1 attribution)
    let fy = y + bot_h + 14.0;
    draw_text(&mut pm, ui_str(li, U_RPT_FOOTER), mx, fy, mw * 0.65, 11.0, true, pal.muted, TextAlign::Left);
    if !date_str.is_empty() {
        draw_text(
            &mut pm,
            &format!("{}: {date_str}", ui_str(li, U_RPT_DATE)),
            mx + mw * 0.5,
            fy,
            mw * 0.5,
            11.0,
            false,
            pal.muted,
            TextAlign::Right,
        );
    }

    encode_png_rgba_mem(pm.data(), W, H)
}
