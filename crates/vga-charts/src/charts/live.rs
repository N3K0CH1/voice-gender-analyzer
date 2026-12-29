//! Dual-pane Live Studio real-time Pitch + Female-Likelihood monitor charts.

use tiny_skia::Color;
use vga_core::{
    desk_str, fmt_c_template, hz_to_note, lang_idx, ui_str, CoachingGoal, FmtArg, LiveSnapshot,
    DS_LIVE_MED, DS_LIVE_NOW, DS_TARGET_BAND_FMT, U_BAND_F, U_BAND_M, U_BAND_N, U_CHART_LIVE_F0,
    U_CHART_LIVE_PROB, U_FEMALE_W, U_MALE_W, U_NEUTRAL_W, VGA_LIVE_TARGET_FEMALE_HI,
    VGA_LIVE_TARGET_FEMALE_LO, VGA_LIVE_TARGET_MALE_HI, VGA_LIVE_TARGET_MALE_LO,
    VGA_LIVE_TARGET_NB_HI, VGA_LIVE_TARGET_NB_LO,
};
use crate::palette::{Canvas, Rgb, ThemePalette};
use crate::text::{
    draw_text_role_c, draw_text_scaled, measure_text_width, measure_text_width_role, FontRole,
    TextAlign,
};
use super::{new_scaled_pixmap_rgba, LiveHistoryPoint, RenderedImage};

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
    let bg = if draw_card_frame { pal.card_bg.opaque() } else { Color::TRANSPARENT };
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, bg);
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
    let ty0 = 32.0f32;
    let th = if half_h >= 88.0 {
        (half_h - 36.0).max(54.0)
    } else {
        (half_h - ty0 - 4.0).max(16.0)
    };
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
        let t_min = measure_text_width_role(title_live, 10.0, true, FontRole::Display).min(wf * 0.55);
        if measure_text_width_role(&full_info, 10.5, true, FontRole::Mono) + t_min + 40.0 <= wf {
            info = full_info;
        } else if measure_text_width_role(&base_info, 10.0, true, FontRole::Mono) + t_min + 40.0 <= wf {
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
        measure_text_width_role(&info, info_sz, true, FontRole::Mono)
    };
    let info_box_w = (info_w + 10.0).min((wf - 28.0).max(40.0));
    let single_avail = if info_w > 0.0 {
        (wf - 36.0 - info_box_w).max(0.0)
    } else {
        (wf - 28.0).max(40.0)
    };
    let stack_top_hdr =
        info_w > 0.0 && (single_avail < 110.0 || measure_text_width_role(title_live, 9.5, true, FontRole::Display) > single_avail);
    let (ty0, th) = if stack_top_hdr {
        ((ty0 + 13.0).min(half_h - 24.0), (th - 13.0).max(24.0))
    } else {
        (ty0, th)
    };
    if stack_top_hdr {
        let full_w = (wf - 28.0).max(40.0);
        let title_sz = if measure_text_width_role(title_live, 11.0, true, FontRole::Display) <= full_w {
            11.0
        } else if measure_text_width_role(title_live, 10.0, true, FontRole::Display) <= full_w {
            10.0
        } else {
            9.0
        };
        draw_text_role_c(&mut c, title_live, 14.0, 5.0, full_w, title_sz, true, FontRole::Display, pal.text, 255, TextAlign::Left);
        draw_text_role_c(&mut c, &info, 14.0, 20.0, full_w, info_sz.min(9.5), true, FontRole::Mono, pal.mint, 255, TextAlign::Right);
    } else {
        let title_max = single_avail.max(24.0);
        let title_sz = if measure_text_width_role(title_live, 11.5, true, FontRole::Display) <= title_max {
            11.5
        } else if measure_text_width_role(title_live, 10.0, true, FontRole::Display) <= title_max {
            10.0
        } else {
            9.5
        };
        draw_text_role_c(&mut c, title_live, 14.0, 10.0, title_max, title_sz, true, FontRole::Display, pal.text, 255, TextAlign::Left);
        if !info.is_empty() {
            draw_text_role_c(
                &mut c,
                &info,
                wf - 14.0 - info_box_w,
                11.0,
                info_box_w,
                info_sz,
                true,
                FontRole::Mono,
                pal.mint,
                255,
                TextAlign::Right,
            );
        }
    }

    c.fill_round_rect(ml, ty0, pw, th, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(ml, ty0, pw, th, 5.0, pal.grid.opaque(), 1.0);

    let y_f0 = |hz: f64| -> f32 { ty0 + (1.0 - ((hz - 60.0) / 280.0).clamp(0.0, 1.0) as f32) * th };

    let goal = CoachingGoal::from_str_lossy(identity);
    let has_goal = goal.is_active();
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

    // Pre-compute target badge geometry so narrow widths never collide with band micro-labels
    let target_badge_info = if has_goal {
        let (tlo, thi, gcol, gname) = match goal {
            CoachingGoal::Female => (VGA_LIVE_TARGET_FEMALE_LO, VGA_LIVE_TARGET_FEMALE_HI, pal.female, ui_str(li, U_FEMALE_W)),
            CoachingGoal::Male => (VGA_LIVE_TARGET_MALE_LO, VGA_LIVE_TARGET_MALE_HI, pal.male, ui_str(li, U_MALE_W)),
            _ => (VGA_LIVE_TARGET_NB_LO, VGA_LIVE_TARGET_NB_HI, pal.nb_accent, ui_str(li, U_NEUTRAL_W)),
        };
        let in_band = f0_show >= tlo && f0_show <= thi;
        let bcol = if in_band { pal.green } else { gcol };
        let gy_top = y_f0(thi);
        let gy_bot = y_f0(tlo);
        let mut badge = fmt_c_template(
            desk_str(li, DS_TARGET_BAND_FMT),
            &[FmtArg::Str(gname), FmtArg::Float(tlo), FmtArg::Float(thi)],
        );
        if in_band {
            badge.push_str(" ✓");
        }
        let max_bw = (pw - 16.0).max(48.0);
        let bw = (measure_text_width(&badge, 10.0, true) + 12.0).min(max_bw);
        let bx = (ml + pw - bw - 8.0).max(ml + 8.0);
        let by = (gy_top + 4.0).clamp(ty0 + 2.0, (ty0 + th - 20.0).max(ty0 + 2.0));
        Some((gy_top, gy_bot, bcol, badge, bx, by, max_bw))
    } else {
        None
    };

    // Paint target band fill & borders BEFORE gridlines and traces
    if let Some((gy_top, gy_bot, bcol, _, _, _, _)) = &target_badge_info {
        c.fill_rect(ml + 1.0, *gy_top, pw - 2.0, (*gy_bot - *gy_top).max(1.0), bcol.color(42));
        c.fill_rect(ml + 1.0, *gy_top, 4.0, (*gy_bot - *gy_top).max(1.0), bcol.opaque());
        c.draw_dashed_line(ml + 1.0, *gy_top, ml + pw - 1.0, *gy_top, bcol.color(200), 1.2, 5.0, 4.0);
        c.draw_dashed_line(ml + 1.0, *gy_bot, ml + pw - 1.0, *gy_bot, bcol.color(200), 1.2, 5.0, 4.0);
    }

    for hz in [80, 140, 200, 260, 320] {
        let gy = y_f0(hz as f64);
        c.draw_line(ml + 1.0, gy, ml + pw - 1.0, gy, pal.grid.color(120), 1.0);
        draw_text_role_c(&mut c, &format!("{hz} Hz"), 4.0, gy - 6.0, ml - 10.0, 9.0, false, FontRole::Mono, pal.muted, 255, TextAlign::Right);
    }

    let rms_alpha = if pal.high_contrast { 185 } else { 70 };
    for (k, pt) in hist.iter().enumerate() {
        if !pt.t.is_finite() || pt.t < t_start {
            continue;
        }
        let sx = x_of(pt.t);
        if pt.rms.is_finite() {
            let rh = ((pt.rms * 3.5).clamp(0.0, 1.0) as f32) * (th * 0.25);
            if rh > 1.0 {
                c.draw_line(sx, ty0 + th - 1.0, sx, ty0 + th - 1.0 - rh, pal.mint.color(rms_alpha), 2.0);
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

    // Paint band micro-labels & active target badge AFTER gridlines/traces so labels remain unoccluded.
    // Offset left labels past the 4px goal indicator bar (ml + 8.0) and right-align U_BAND_N (or
    // hide if compact height would collide vertically with U_BAND_M).
    let chip_bg = pal.chart_bg.color(if pal.high_contrast {
        255
    } else if pal.dark {
        205
    } else {
        225
    });
    let draw_band_lbl = |c: &mut Canvas<'_>, txt: &str, ly: f32, fsz: f32, col: Rgb, align_right: bool| {
        let max_w = (pw - 18.0).clamp(24.0, 220.0);
        let lbl_w = measure_text_width(txt, fsz, true).min(max_w);
        let chip_w = (lbl_w + 6.0).min((pw - 14.0).max(20.0));
        let chip_x = if align_right {
            (ml + pw - chip_w - 6.0).max(ml + 8.0)
        } else {
            ml + 8.0
        };
        if let Some((_, _, _, _, bx, by, _)) = &target_badge_info {
            let y_overlap = (ly + 13.0) > *by && ly < (*by + 19.0);
            if y_overlap && (chip_x + chip_w + 4.0) > *bx && chip_x < (*bx + (pw - 16.0).max(48.0)) {
                return;
            }
        }
        c.fill_round_rect(chip_x, ly - 1.0, chip_w, fsz + 3.5, 3.0, chip_bg);
        draw_text_scaled(c.pm, c.scale, txt, chip_x + 3.0, ly, max_w, fsz, true, col, 255, TextAlign::Left, false);
    };
    let ly_f = yf_hi + 3.0;
    let ly_n = yn_hi + 1.0;
    let ly_m = (ym_lo - 14.0).max(ty0 + 2.0);
    draw_band_lbl(&mut c, ui_str(li, U_BAND_F), ly_f, 9.0, pal.female, false);
    if ly_m >= ly_n + 13.0 {
        draw_band_lbl(&mut c, ui_str(li, U_BAND_N), ly_n, 8.8, pal.overlap, true);
    }
    draw_band_lbl(&mut c, ui_str(li, U_BAND_M), ly_m, 9.0, pal.male, false);

    if let Some((_, _, bcol, badge, bx, by, max_bw)) = target_badge_info {
        crate::text::draw_pill_badge_clamped_c(
            &mut c,
            bx,
            by,
            &badge,
            10.0,
            pal.card_bg.color(if pal.high_contrast { 255 } else { 230 }),
            Some(bcol.opaque()),
            bcol,
            6.0,
            18.0,
            Some(max_bw),
        );
    }

    // --- BOTTOM: Real-Time % Female vs. % Male ---
    let by0 = (ty0 + th + 28.0).max(half_h + 34.0);
    let bh = (hf - by0 - 12.0).max(16.0);
    let prob_title = ui_str(li, U_CHART_LIVE_PROB);
    let prob_max_w = (wf - 28.0).max(40.0);
    let prob_fs = if measure_text_width_role(prob_title, 11.5, true, FontRole::Display) <= prob_max_w {
        11.5
    } else if measure_text_width_role(prob_title, 10.0, true, FontRole::Display) <= prob_max_w {
        10.0
    } else {
        9.0
    };
    draw_text_role_c(&mut c, prob_title, 14.0, (by0 - 22.0).max(ty0 + th + 4.0), prob_max_w, prob_fs, true, FontRole::Display, pal.text, 255, TextAlign::Left);

    c.fill_round_rect(ml, by0, pw, bh, 5.0, pal.chart_bg.opaque());
    c.stroke_round_rect(ml, by0, pw, bh, 5.0, pal.grid.opaque(), 1.0);

    let y_p = |pct: f64| -> f32 { by0 + (1.0 - (pct / 100.0).clamp(0.0, 1.0) as f32) * bh };
    c.fill_rect(ml + 1.0, by0 + 1.0, pw - 2.0, (y_p(50.0) - by0 - 1.0).max(1.0), pal.female.color(20));
    c.fill_rect(ml + 1.0, y_p(50.0), pw - 2.0, (by0 + bh - y_p(50.0) - 1.0).max(1.0), pal.male.color(20));

    if has_goal {
        let (plo, phi, gcol) = match goal {
            CoachingGoal::Female => (65.0, 100.0, pal.female),
            CoachingGoal::Male => (0.0, 35.0, pal.male),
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
        let lbl_y = (gy - 6.0).clamp(by0 - 1.0, (by0 + bh - 11.0).max(by0 - 1.0));
        draw_text_role_c(&mut c, lbl, 4.0, lbl_y, ml - 10.0, 8.8, false, FontRole::Mono, pal.muted, 255, TextAlign::Right);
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
        } else {
            c.fill_circle(sx, y_p(pt.f_pct), 2.3, col.opaque());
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
