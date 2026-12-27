//! **Focus Practice Mirror Glowing Live Pitch Ribbon** (`tiny-skia`):
//! shaded Voice Goal Target Pitch Band, subtle right-edge Hz reference ticks (`JetBrains Mono`),
//! and glowing pitch ribbon curve with lead bead.

use slint::Image;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};
use vga_charts::palette::{Canvas, Rgb};
use vga_charts::text::{draw_text_role_c, FontRole, TextAlign};
use vga_tokens::{GOLD_DARK_U8, GOLD_LIGHT_U8};

use crate::motion::{semantic_acoustic_rgb, VisualSceneState};

use super::{atmosphere_triad, f32_to_u8_rgb, pixmap_to_image};

/// Renders the **Focus Practice Mirror Glowing Live Pitch Ribbon** with shaded target band & Hz markers.
pub fn render_pitch_ribbon(scene: &VisualSceneState, width: u32, height: u32) -> Image {
    let w = width.max(120);
    let h = height.max(44);
    let Some(mut pm) = Pixmap::new(w, h) else {
        return Image::default();
    };
    let wf = w as f32;
    let hf = h as f32;
    let dark = scene.dark_mode;
    let hc = scene.high_contrast;
    let pad_l = 12.0;
    let pad_r = if wf >= 240.0 { 44.0 } else { 12.0 };
    let pad_y = 9.0;
    let plot_w = (wf - pad_l - pad_r).max(1.0);
    let plot_h = (hf - pad_y * 2.0).max(1.0);

    // 1. Shaded Voice Goal Target Pitch Band
    let [lo, hi] = scene.pitch_goal_band;
    let y_top = pad_y + (1.0 - hi.clamp(0.0, 1.0)) * plot_h;
    let y_bot = pad_y + (1.0 - lo.clamp(0.0, 1.0)) * plot_h;
    let gold_u8 = if hc {
        if dark { [255, 214, 102] } else { [113, 63, 18] }
    } else if dark {
        GOLD_DARK_U8
    } else {
        GOLD_LIGHT_U8
    };
    let alert_u8 = if hc {
        if dark { [255, 140, 158] } else { [136, 19, 55] }
    } else if dark {
        [251, 113, 133]
    } else {
        [190, 18, 60]
    };
    let (atmo_a, _, atmo_c) = atmosphere_triad(scene.accent_index, dark, hc);
    let band_u8 = if scene.record_flare > 0.25 {
        gold_u8
    } else {
        match scene.goal_mode {
            1 => {
                if hc {
                    if dark { [255, 148, 206] } else { [131, 24, 67] }
                } else if dark {
                    vga_tokens::FEMALE_DARK_U8
                } else {
                    vga_tokens::FEMALE_LIGHT_U8
                }
            }
            2 => {
                if hc {
                    if dark { [128, 204, 255] } else { [29, 64, 175] }
                } else if dark {
                    vga_tokens::MALE_DARK_U8
                } else {
                    vga_tokens::MALE_LIGHT_U8
                }
            }
            3 => {
                if hc {
                    if dark { [203, 178, 255] } else { [91, 33, 182] }
                } else if dark {
                    vga_tokens::BALANCED_DARK_U8
                } else {
                    vga_tokens::BALANCED_LIGHT_U8
                }
            }
            _ => {
                if hc {
                    if dark { [102, 240, 182] } else { [6, 78, 59] }
                } else if dark {
                    [52, 211, 153]
                } else {
                    [4, 120, 87]
                }
            }
        }
    };
    if let Some(rect) = Rect::from_ltrb(pad_l, y_top.min(y_bot), pad_l + plot_w, y_top.max(y_bot)) {
        let mut p = Paint { anti_alias: true, ..Paint::default() };
        p.set_color(Color::from_rgba8(
            band_u8[0],
            band_u8[1],
            band_u8[2],
            if hc { 42 } else if dark { 34 } else { 28 },
        ));
        pm.fill_rect(rect, &p, Transform::identity(), None);
    }

    // Subtle dashed top/bottom bounds for target band
    let bcol = band_u8;
    for by in [y_top, y_bot] {
        let mut bpb = PathBuilder::new();
        bpb.move_to(pad_l, by);
        bpb.line_to(pad_l + plot_w, by);
        if let Some(path) = bpb.finish() {
            let mut bp = Paint { anti_alias: false, ..Paint::default() };
            bp.set_color(Color::from_rgba8(
                bcol[0],
                bcol[1],
                bcol[2],
                if hc { 220 } else if dark { 88 } else { 72 },
            ));
            let stroke = Stroke {
                width: if hc { 1.4 } else { 1.0 },
                dash: tiny_skia::StrokeDash::new(vec![6.0, 4.0], 0.0),
                ..Stroke::default()
            };
            pm.stroke_path(&path, &bp, &stroke, Transform::identity(), None);
        }
    }

    // Subtle horizontal guide lines + crisp right-edge JetBrains Mono Hz labels (90 / 165 / 260 Hz)
    let guides: [(f32, &str); 3] = [
        ((260.0 - 70.0) / 250.0, "260"),
        ((165.0 - 70.0) / 250.0, "165"),
        ((90.0 - 70.0) / 250.0, "90 Hz"),
    ];
    let tick_col = if hc {
        if dark { Rgb::new(226, 232, 240) } else { Rgb::new(20, 22, 34) }
    } else if dark {
        Rgb::new(156, 168, 194)
    } else {
        Rgb::new(84, 91, 112)
    };
    let tick_alpha: u8 = if hc { 235 } else if dark { 155 } else { 175 };
    for (frac, lbl) in guides {
        let gy = pad_y + (1.0 - frac.clamp(0.02, 0.98)) * plot_h;
        let mut pb = PathBuilder::new();
        pb.move_to(pad_l, gy);
        pb.line_to(pad_l + plot_w, gy);
        if let Some(path) = pb.finish() {
            let mut gp = Paint { anti_alias: false, ..Paint::default() };
            let alpha = if hc { 120 } else { 20 };
            gp.set_color(if dark {
                Color::from_rgba8(255, 255, 255, alpha)
            } else {
                Color::from_rgba8(20, 22, 34, alpha)
            });
            pm.stroke_path(
                &path,
                &gp,
                &Stroke { width: 1.0, ..Stroke::default() },
                Transform::identity(),
                None,
            );
        }
        if wf >= 240.0 && hf >= 52.0 {
            let mut c = Canvas::new(&mut pm, 1.0);
            let ty = (gy - 5.5).clamp(2.0, (hf - 12.0).max(2.0));
            draw_text_role_c(
                &mut c,
                lbl,
                pad_l + plot_w + 4.0,
                ty,
                (pad_r - 6.0).max(16.0),
                8.8,
                false,
                FontRole::Mono,
                tick_col,
                tick_alpha,
                TextAlign::Left,
            );
        }
    }

    // 2. Smooth Pitch Curve (live samples or graceful resting harmonic wave when idle)
    let mut pts: Vec<Option<(f32, f32)>> = Vec::new();
    if scene.pitch_ribbon_samples.len() >= 2 {
        let n = scene.pitch_ribbon_samples.len();
        for (i, &v) in scene.pitch_ribbon_samples.iter().enumerate() {
            if v >= 0.0 {
                let x = pad_l + (i as f32 / (n - 1) as f32) * plot_w;
                let y = pad_y + (1.0 - v.clamp(0.02, 0.98)) * plot_h;
                pts.push(Some((x, y)));
            } else {
                pts.push(None);
            }
        }
    } else {
        let n = 64;
        let mid_y = (lo + hi) * 0.5;
        let phase_t = if hc { 0.0 } else { scene.time_secs };
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            let x = pad_l + u * plot_w;
            let wave = (u * std::f32::consts::TAU * 2.0 + phase_t * 1.4).sin() * 0.08
                + (u * std::f32::consts::TAU * 4.0 - phase_t * 0.9).cos() * 0.03;
            let y = pad_y + (1.0 - (mid_y + wave).clamp(0.08, 0.92)) * plot_h;
            pts.push(Some((x, y)));
        }
    }

    let voice_u8 = if scene.record_flare > 0.25 {
        gold_u8
    } else if scene.alert_blend > 0.25 {
        alert_u8
    } else if hc {
        if scene.female_pct >= 62.0 {
            if dark { [255, 148, 206] } else { [131, 24, 67] }
        } else if scene.female_pct <= 38.0 {
            if dark { [128, 204, 255] } else { [29, 64, 175] }
        } else if dark {
            [196, 181, 253]
        } else {
            [91, 33, 182]
        }
    } else {
        f32_to_u8_rgb(semantic_acoustic_rgb(scene.female_pct, dark))
    };

    let mut seg_pb = PathBuilder::new();
    let mut in_seg = false;
    let mut last_pt: Option<(f32, f32)> = None;
    for pt in pts.iter().copied() {
        match pt {
            Some((x, y)) => {
                if !in_seg {
                    seg_pb.move_to(x, y);
                    in_seg = true;
                } else {
                    seg_pb.line_to(x, y);
                }
                last_pt = Some((x, y));
            }
            None => {
                in_seg = false;
            }
        }
    }
    if let Some(path) = seg_pb.finish() {
        if !hc && dark && scene.glow_scale > 0.01 {
            let mut glow_p = Paint { anti_alias: true, ..Paint::default() };
            glow_p.set_color(Color::from_rgba8(
                voice_u8[0],
                voice_u8[1],
                voice_u8[2],
                (64.0 * scene.glow_scale.min(1.3)) as u8,
            ));
            pm.stroke_path(
                &path,
                &glow_p,
                &Stroke {
                    width: 7.0,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }

        let mut line_p = Paint { anti_alias: true, ..Paint::default() };
        if hc {
            line_p.set_color(Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 255));
        } else if let Some(grad) = LinearGradient::new(
            Point::from_xy(pad_l, 0.0),
            Point::from_xy(pad_l + plot_w, 0.0),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(atmo_a[0], atmo_a[1], atmo_a[2], 210)),
                GradientStop::new(0.55, Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 255)),
                GradientStop::new(1.0, Color::from_rgba8(atmo_c[0], atmo_c[1], atmo_c[2], 245)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            line_p.shader = grad;
        } else {
            line_p.set_color(Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 250));
        }
        pm.stroke_path(
            &path,
            &line_p,
            &Stroke {
                width: if hc { 3.2 } else { 2.6 },
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            },
            Transform::identity(),
            None,
        );
    }

    if let Some((lx, ly)) = last_pt {
        if !hc {
            if let Some(halo) = PathBuilder::from_circle(lx, ly, 9.0) {
                if let Some(sh) = RadialGradient::new(
                    Point::from_xy(lx, ly),
                    0.0,
                    Point::from_xy(lx, ly),
                    9.0,
                    vec![
                        GradientStop::new(
                            0.0,
                            Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 190),
                        ),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    pm.fill_path(
                        &halo,
                        &Paint { shader: sh, anti_alias: true, ..Paint::default() },
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
        if let Some(dot) = PathBuilder::from_circle(lx, ly, if hc { 4.2 } else { 3.6 }) {
            let mut dp = Paint { anti_alias: true, ..Paint::default() };
            dp.set_color(if dark {
                Color::WHITE
            } else {
                Color::from_rgba8(15, 23, 42, 255)
            });
            pm.fill_path(&dot, &dp, FillRule::Winding, Transform::identity(), None);
            if !dark || hc {
                let mut sp = Paint { anti_alias: true, ..Paint::default() };
                sp.set_color(Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 255));
                pm.stroke_path(
                    &dot,
                    &sp,
                    &Stroke { width: 1.5, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
            }
        }
    }

    pixmap_to_image(pm)
}
