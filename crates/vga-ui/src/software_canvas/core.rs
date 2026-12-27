//! **Vocal Resonance Core** (`tiny-skia`): blown-glass Obsidian/Porcelain sphere,
//! 2-path batched 60-tick harmonic bezel, Goal Target Arc, and depth-sorted 3D tilted
//! Psychoacoustic Pillar Satellites sharing `motion::compute_satellites_layout` with `vga-gpu`.

use slint::Image;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LinearGradient, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, SpreadMode, Stroke, Transform,
};
use vga_tokens::{GOLD_DARK_U8, GOLD_HI_DARK_U8, GOLD_LIGHT_U8};

use crate::motion::{
    compute_satellites_layout, goal_arc_span, semantic_acoustic_rgb, SatelliteProjection,
    VisualSceneState,
};

use super::{atmosphere_triad, f32_to_u8_rgb, mix_rgb, pixmap_to_image};

#[allow(clippy::too_many_arguments)]
fn draw_satellites_pass(
    pm: &mut Pixmap,
    scene: &VisualSceneState,
    proj: &SatelliteProjection,
    bez_cx: f32,
    bez_cy: f32,
    orb_cx: f32,
    orb_cy: f32,
    orb_r: f32,
    half_extent: f32,
    front_pass: bool,
) {
    let dark = scene.dark_mode;
    let hc = scene.high_contrast;
    let count = (proj.count as usize).min(scene.satellites.len()).min(5);
    let any_hover = proj.any_hover > 0.5;

    for i in 0..count {
        let sat = &scene.satellites[i];
        let sx_norm = proj.pos_rad[i * 4];
        let sy_norm = proj.pos_rad[i * 4 + 1];
        let sz = proj.pos_rad[i * 4 + 2];
        let sr_norm = proj.pos_rad[i * 4 + 3];

        let is_front = sz >= 0.0;
        if is_front != front_pass {
            continue;
        }

        // Perspective depth cue matching vga-gpu's 3D tilted elliptical orbital projection (+sy is upward in OpenGL)
        let depth_scale = (0.86 + 0.22 * (sz * 0.5 + 0.5)).clamp(0.76, 1.12);
        let sx = bez_cx + sx_norm * half_extent;
        let sy = bez_cy - sy_norm * half_extent;
        let sat_r = (sr_norm * half_extent * depth_scale
            + if sat.highlighted { 2.2 } else { 0.0 })
        .clamp(2.5, half_extent * 0.14);

        let dim: f32 = if any_hover && !sat.highlighted {
            0.38
        } else if !is_front {
            0.68
        } else {
            1.0
        };

        let s_rgb = if hc {
            if !sat.measured {
                if dark { [180, 190, 210] } else { [55, 65, 85] }
            } else if sat.alignment >= 0.62 {
                if dark { [255, 148, 206] } else { [131, 24, 67] }
            } else if sat.alignment <= 0.38 {
                if dark { [128, 204, 255] } else { [29, 64, 175] }
            } else if dark {
                [196, 181, 253]
            } else {
                [91, 33, 182]
            }
        } else {
            f32_to_u8_rgb(sat.rgb)
        };

        // Luminous filament from satellite into Core surface
        let dx = sx - orb_cx;
        let dy = sy - orb_cy;
        let dist = dx.hypot(dy).max(1.0);
        let mut fpb = PathBuilder::new();
        fpb.move_to(sx, sy);
        fpb.line_to(
            orb_cx + (dx / dist) * (orb_r * 0.90),
            orb_cy + (dy / dist) * (orb_r * 0.90),
        );
        if let Some(fpath) = fpb.finish() {
            let mut fp = Paint { anti_alias: true, ..Paint::default() };
            let base_a = if hc {
                if sat.highlighted { 255.0 } else { 190.0 }
            } else if sat.highlighted {
                215.0
            } else {
                82.0
            };
            fp.set_color(Color::from_rgba8(
                s_rgb[0],
                s_rgb[1],
                s_rgb[2],
                (base_a * dim).round().clamp(14.0, 255.0) as u8,
            ));
            pm.stroke_path(
                &fpath,
                &fp,
                &Stroke {
                    width: if sat.highlighted || hc { 1.8 } else { 1.0 },
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }

        // Soft optical glow halo (skipped in AAA High Contrast)
        if !hc && (sat.highlighted || scene.glow_scale > 0.01) {
            let halo_r = sat_r * if sat.highlighted { 2.7 } else { 2.2 };
            if let Some(halo) = PathBuilder::from_circle(sx, sy, halo_r) {
                let ha = ((if sat.highlighted { 185.0 } else { 88.0 }) * dim)
                    .round()
                    .clamp(0.0, 220.0) as u8;
                if let Some(sh) = RadialGradient::new(
                    Point::from_xy(sx, sy),
                    0.0,
                    Point::from_xy(sx, sy),
                    halo_r,
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(s_rgb[0], s_rgb[1], s_rgb[2], ha)),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    let paint = Paint { shader: sh, anti_alias: true, ..Paint::default() };
                    pm.fill_path(&halo, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
        }

        // Highlight spotlight ring when hovered from PillarCard / Radar / Inspector
        if sat.highlighted {
            if let Some(ring) = PathBuilder::from_circle(sx, sy, sat_r + 3.2) {
                let mut rp = Paint { anti_alias: true, ..Paint::default() };
                rp.set_color(if hc {
                    if dark { Color::WHITE } else { Color::BLACK }
                } else {
                    Color::from_rgba8(s_rgb[0], s_rgb[1], s_rgb[2], 220)
                });
                pm.stroke_path(
                    &ring,
                    &rp,
                    &Stroke { width: 1.4, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
            }
        }

        // Satellite jewel orb body
        if let Some(dot) = PathBuilder::from_circle(sx, sy, sat_r) {
            let mut dp = Paint { anti_alias: true, ..Paint::default() };
            let body_a = if hc {
                255.0
            } else if sat.measured {
                248.0 * dim
            } else {
                125.0 * dim
            };
            dp.set_color(Color::from_rgba8(
                s_rgb[0],
                s_rgb[1],
                s_rgb[2],
                body_a.round().clamp(30.0, 255.0) as u8,
            ));
            pm.fill_path(&dot, &dp, FillRule::Winding, Transform::identity(), None);
            if hc {
                let mut op = Paint { anti_alias: true, ..Paint::default() };
                op.set_color(if dark { Color::WHITE } else { Color::BLACK });
                pm.stroke_path(
                    &dot,
                    &op,
                    &Stroke { width: 1.5, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
            }
        }
        // Specular jewel core dot
        if !hc {
            if let Some(spec) =
                PathBuilder::from_circle(sx - sat_r * 0.25, sy - sat_r * 0.25, sat_r * 0.36)
            {
                let mut sp = Paint { anti_alias: true, ..Paint::default() };
                sp.set_color(Color::from_rgba8(
                    255,
                    255,
                    255,
                    (220.0 * dim).round().clamp(24.0, 255.0) as u8,
                ));
                pm.fill_path(&spec, &sp, FillRule::Winding, Transform::identity(), None);
            }
        }
    }
}

/// Renders the **Vocal Resonance Core** at `size × size` pixels.
pub fn render_vocal_core(scene: &VisualSceneState, size: u32) -> Image {
    let s = size.max(48);
    let Some(mut pm) = Pixmap::new(s, s) else {
        return Image::default();
    };
    let cx = s as f32 * 0.5;
    let cy = s as f32 * 0.5;
    let r = s as f32 * 0.275;
    let dark = scene.dark_mode;
    let hc = scene.high_contrast;
    let energy = scene.voice_energy.clamp(0.0, 1.35);
    let gold = scene.record_flare.clamp(0.0, 1.0);
    let err = scene.alert_blend.clamp(0.0, 1.0);
    let t = scene.time_secs;

    // Kinetic shudder when mic clips / audio error fires
    let (err_dx, err_dy) = if err > 0.005 && !hc && scene.alert_agitation > 0.005 {
        let jx = (t * 10.1).sin() * 0.44 + (t * 18.7 + 1.3).sin() * 0.30 + (t * 29.3).cos() * 0.16;
        let jy = (t * 11.7 + 0.6).cos() * 0.44 + (t * 20.1 + 2.5).sin() * 0.30;
        let amp = r * 0.21 * err * scene.alert_agitation;
        (jx * amp, -jy * amp)
    } else {
        (0.0, 0.0)
    };
    let orb_cx = cx + err_dx + scene.cursor_parallax[0] * r * 0.04;
    let orb_cy = cy + err_dy + scene.cursor_parallax[1] * r * 0.04;
    let bez_cx = cx + err_dx * 0.16;
    let bez_cy = cy + err_dy * 0.16;

    // Blend Studio Atmosphere with invariant Semantic Acoustic voice color when analyzed/live
    let (atmo_a, atmo_b, atmo_c) = atmosphere_triad(scene.accent_index, dark, hc);
    let voice_u8 = f32_to_u8_rgb(semantic_acoustic_rgb(scene.female_pct, dark));
    let voice_mix = if scene.live_active {
        0.82
    } else if scene.has_result {
        0.72
    } else {
        0.0
    };
    let mut core_a = mix_rgb(atmo_a, voice_u8, voice_mix);
    let mut core_b = mix_rgb(atmo_b, voice_u8, voice_mix * 0.55);
    let core_c = mix_rgb(atmo_c, voice_u8, voice_mix * 0.35);

    if err > 0.005 && !hc {
        core_a = mix_rgb(core_a, [252, 72, 99], err * 0.90);
        core_b = mix_rgb(core_b, [225, 29, 72], err * 0.92);
    }

    // 1. Soft optical caustic aura behind orb (skipped in AAA High Contrast)
    if !hc && scene.glow_scale > 0.01 {
        if let Some(bg_circle) = PathBuilder::from_circle(orb_cx, orb_cy, r * 1.72) {
            let aura_col = if gold > 0.15 {
                let g = if dark { GOLD_DARK_U8 } else { GOLD_LIGHT_U8 };
                Color::from_rgba8(g[0], g[1], g[2], if dark { 92 } else { 58 })
            } else if dark {
                let a = ((54.0 + 46.0 * energy.max(err).min(1.0)) * scene.glow_scale.min(1.25))
                    .clamp(0.0, 130.0) as u8;
                Color::from_rgba8(core_a[0], core_a[1], core_a[2], a)
            } else {
                Color::from_rgba8(core_a[0], core_a[1], core_a[2], 36)
            };
            if let Some(shader) = RadialGradient::new(
                Point::from_xy(orb_cx, orb_cy),
                0.0,
                Point::from_xy(orb_cx, orb_cy),
                r * 1.72,
                vec![
                    GradientStop::new(0.0, aura_col),
                    GradientStop::new(
                        0.56,
                        Color::from_rgba8(
                            core_b[0],
                            core_b[1],
                            core_b[2],
                            if dark { 26 } else { 14 },
                        ),
                    ),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let paint = Paint { shader, anti_alias: true, ..Paint::default() };
                pm.fill_path(&bg_circle, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    // 2. Precision 60-tick graduated harmonic bezel — batched into ONLY 2 paths (major + minor)!
    let bezel_r = r * 1.38;
    let stroke_scale = (s as f32 / 180.0).clamp(0.75, 1.3);
    if s >= 76 {
        let mut major_pb = PathBuilder::new();
        let mut minor_pb = PathBuilder::new();
        for i in 0..60 {
            let ang = (i as f32 / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let major = i % 5 == 0;
            let len = if major { r * 0.115 } else { r * 0.055 };
            let r0 = bezel_r - len * 0.5;
            let r1 = bezel_r + len * 0.5;
            let pb = if major { &mut major_pb } else { &mut minor_pb };
            pb.move_to(bez_cx + ang.cos() * r0, bez_cy + ang.sin() * r0);
            pb.line_to(bez_cx + ang.cos() * r1, bez_cy + ang.sin() * r1);
        }
        let ink = if dark { [226, 232, 240] } else { [20, 22, 34] };
        if let Some(p) = minor_pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            let alpha = if hc { 115 } else if dark { 44 } else { 36 };
            paint.set_color(Color::from_rgba8(ink[0], ink[1], ink[2], alpha));
            pm.stroke_path(
                &p,
                &paint,
                &Stroke { width: 0.95 * stroke_scale, ..Stroke::default() },
                Transform::identity(),
                None,
            );
        }
        if let Some(p) = major_pb.finish() {
            let mut paint = Paint { anti_alias: true, ..Paint::default() };
            let alpha = if hc { 220 } else if dark { 95 } else { 78 };
            paint.set_color(Color::from_rgba8(ink[0], ink[1], ink[2], alpha));
            pm.stroke_path(
                &p,
                &paint,
                &Stroke { width: 1.55 * stroke_scale, ..Stroke::default() },
                Transform::identity(),
                None,
            );
        }
    }

    // 3. Goal Target Arc / Acoustic Alignment Sweep around the Bezel (shared with `vga-gpu`)
    let arc_frac = if scene.analyzing { 0.35 } else { goal_arc_span(scene) };
    let start_ang = -std::f32::consts::FRAC_PI_2 + if scene.analyzing { t * 2.8 } else { 0.0 };
    let mut arc_pb = PathBuilder::new();
    for i in 0..=48 {
        let u = i as f32 / 48.0;
        let a = start_ang + u * arc_frac * std::f32::consts::TAU;
        let px = bez_cx + a.cos() * bezel_r;
        let py = bez_cy + a.sin() * bezel_r;
        if i == 0 {
            arc_pb.move_to(px, py);
        } else {
            arc_pb.line_to(px, py);
        }
    }
    if let Some(path) = arc_pb.finish() {
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        let col = if gold > 0.15 {
            let g = if hc {
                if dark { [255, 214, 102] } else { [113, 63, 18] }
            } else if dark {
                GOLD_DARK_U8
            } else {
                GOLD_LIGHT_U8
            };
            Color::from_rgba8(g[0], g[1], g[2], 250)
        } else if err > 0.15 {
            let e = if hc {
                if dark { [255, 140, 158] } else { [136, 19, 55] }
            } else if dark {
                [251, 113, 133]
            } else {
                [190, 18, 60]
            };
            Color::from_rgba8(e[0], e[1], e[2], 248)
        } else if scene.in_goal && (scene.live_active || scene.has_result) {
            let g = if hc {
                if dark { [102, 240, 182] } else { [6, 78, 59] }
            } else if dark {
                [52, 211, 153]
            } else {
                [4, 120, 87]
            };
            Color::from_rgba8(g[0], g[1], g[2], 248)
        } else {
            Color::from_rgba8(core_a[0], core_a[1], core_a[2], if hc { 255 } else { 230 })
        };
        paint.set_color(col);
        let stroke = Stroke {
            width: (if hc { 3.4 } else { 2.6 }) * (s as f32 / 180.0).clamp(0.75, 1.35),
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

    let breathe = if hc {
        1.0
    } else {
        1.0 + (t * 2.1).sin() * (0.015 + energy * 0.032)
    };
    let orb_r = r * breathe;
    let half_extent = s as f32 * 0.5;

    // 4a. Back-pass 3D tilted satellites (`sz < 0.0`, orbiting BEHIND the blown-glass sphere)
    let sat_proj = if s >= 76 && !scene.satellites.is_empty() {
        let proj = compute_satellites_layout(scene);
        draw_satellites_pass(
            &mut pm,
            scene,
            &proj,
            bez_cx,
            bez_cy,
            orb_cx,
            orb_cy,
            orb_r,
            half_extent,
            false,
        );
        Some(proj)
    } else {
        None
    };

    // 4b. Vocal Resonance Sphere (WCAG AAA opaque orb in High Contrast vs blown-glass sphere)
    if let Some(orb) = PathBuilder::from_circle(orb_cx, orb_cy, orb_r) {
        if hc {
            let base_bg = if dark {
                Color::from_rgba8(6, 8, 12, 255)
            } else {
                Color::from_rgba8(255, 255, 255, 255)
            };
            let rim_ink = if dark {
                Color::from_rgba8(255, 255, 255, 255)
            } else {
                Color::from_rgba8(0, 0, 0, 255)
            };
            let hc_fill = if gold > 0.25 {
                if dark { [255, 214, 102] } else { [113, 63, 18] }
            } else if err > 0.15 {
                if dark { [255, 140, 158] } else { [136, 19, 55] }
            } else if scene.has_result || scene.live_active {
                if scene.female_pct >= 62.0 {
                    if dark { [255, 148, 206] } else { [131, 24, 67] }
                } else if scene.female_pct <= 38.0 {
                    if dark { [128, 204, 255] } else { [29, 64, 175] }
                } else if dark {
                    [196, 181, 253]
                } else {
                    [91, 33, 182]
                }
            } else if dark {
                [103, 232, 249]
            } else {
                [12, 74, 110]
            };

            let mut bg_p = Paint { anti_alias: true, ..Paint::default() };
            bg_p.set_color(base_bg);
            pm.fill_path(&orb, &bg_p, FillRule::Winding, Transform::identity(), None);

            if let Some(inner) = PathBuilder::from_circle(orb_cx, orb_cy, orb_r * 0.72) {
                let mut ip = Paint { anti_alias: true, ..Paint::default() };
                ip.set_color(Color::from_rgba8(hc_fill[0], hc_fill[1], hc_fill[2], 255));
                pm.fill_path(&inner, &ip, FillRule::Winding, Transform::identity(), None);
            }
            if let Some(core_dot) = PathBuilder::from_circle(orb_cx, orb_cy, orb_r * 0.28) {
                let mut cp = Paint { anti_alias: true, ..Paint::default() };
                cp.set_color(base_bg);
                pm.fill_path(&core_dot, &cp, FillRule::Winding, Transform::identity(), None);
            }
            let mut rp = Paint { anti_alias: true, ..Paint::default() };
            rp.set_color(rim_ink);
            pm.stroke_path(
                &orb,
                &rp,
                &Stroke {
                    width: (2.6 * (s as f32 / 180.0).clamp(0.75, 1.35)).max(1.8),
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        } else {
            let (c0, c1, c2) = if gold > 0.25 {
                (
                    Color::from_rgba8(
                        GOLD_HI_DARK_U8[0],
                        GOLD_HI_DARK_U8[1],
                        GOLD_HI_DARK_U8[2],
                        255,
                    ),
                    Color::from_rgba8(GOLD_DARK_U8[0], GOLD_DARK_U8[1], GOLD_DARK_U8[2], 248),
                    Color::from_rgba8(146, 64, 14, 245),
                )
            } else if dark {
                let bright = mix_rgb(core_a, [255, 255, 255], 0.48);
                let deep = mix_rgb(core_b, [9, 11, 20], 0.52);
                (
                    Color::from_rgba8(bright[0], bright[1], bright[2], 255),
                    Color::from_rgba8(core_a[0], core_a[1], core_a[2], 246),
                    Color::from_rgba8(deep[0], deep[1], deep[2], 252),
                )
            } else {
                let tint_mid = mix_rgb(core_a, [255, 255, 255], 0.30);
                let tint_edge = mix_rgb(core_b, [30, 41, 68], 0.22);
                (
                    Color::from_rgba8(255, 255, 255, 252),
                    Color::from_rgba8(tint_mid[0], tint_mid[1], tint_mid[2], 235),
                    Color::from_rgba8(tint_edge[0], tint_edge[1], tint_edge[2], 228),
                )
            };
            if let Some(shader) = RadialGradient::new(
                Point::from_xy(orb_cx - orb_r * 0.28, orb_cy - orb_r * 0.30),
                orb_r * 0.06,
                Point::from_xy(orb_cx, orb_cy),
                orb_r * 1.06,
                vec![
                    GradientStop::new(0.0, c0),
                    GradientStop::new(0.55, c1),
                    GradientStop::new(1.0, c2),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let paint = Paint { shader, anti_alias: true, ..Paint::default() };
                pm.fill_path(&orb, &paint, FillRule::Winding, Transform::identity(), None);
            }

            // Soft volumetric internal acoustic core nebula + harmonic silk ribbons
            if let Some(inner_core) = PathBuilder::from_circle(
                orb_cx + orb_r * 0.14 * (t * 0.8).cos(),
                orb_cy + orb_r * 0.10 * (t * 0.6).sin(),
                orb_r * 0.68,
            ) {
                if let Some(sh) = RadialGradient::new(
                    Point::from_xy(
                        orb_cx + orb_r * 0.14 * (t * 0.8).cos(),
                        orb_cy + orb_r * 0.10 * (t * 0.6).sin(),
                    ),
                    0.0,
                    Point::from_xy(orb_cx, orb_cy),
                    orb_r * 0.72,
                    vec![
                        GradientStop::new(
                            0.0,
                            Color::from_rgba8(
                                core_c[0],
                                core_c[1],
                                core_c[2],
                                if dark { 125 } else { 88 },
                            ),
                        ),
                        GradientStop::new(
                            0.65,
                            Color::from_rgba8(
                                core_a[0],
                                core_a[1],
                                core_a[2],
                                if dark { 42 } else { 28 },
                            ),
                        ),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    pm.fill_path(
                        &inner_core,
                        &Paint { shader: sh, anti_alias: true, ..Paint::default() },
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            }

            for band in 0..3 {
                let phase = t * (0.9 + band as f32 * 0.35) + band as f32 * 2.09;
                let mut pb = PathBuilder::new();
                for step in 0..=28 {
                    let u = step as f32 / 28.0;
                    let x_local = (u * 2.0 - 1.0) * orb_r * 0.78;
                    let env = (1.0 - (x_local / (orb_r * 0.84)).powi(2)).max(0.0).sqrt();
                    let y_local = ((u * 3.8 + phase).sin() * (0.22 + energy * 0.16)
                        + (band as f32 - 1.0) * 0.15)
                        * orb_r
                        * env;
                    if step == 0 {
                        pb.move_to(orb_cx + x_local, orb_cy + y_local);
                    } else {
                        pb.line_to(orb_cx + x_local, orb_cy + y_local);
                    }
                }
                if let Some(path) = pb.finish() {
                    let rib = if band == 1 { core_c } else { [255, 255, 255] };
                    let mut gp = Paint { anti_alias: true, ..Paint::default() };
                    gp.set_color(Color::from_rgba8(
                        rib[0],
                        rib[1],
                        rib[2],
                        if dark { 44 } else { 42 },
                    ));
                    pm.stroke_path(
                        &path,
                        &gp,
                        &Stroke {
                            width: (4.8 + energy * 1.4) * (s as f32 / 180.0).clamp(0.65, 1.3),
                            line_cap: LineCap::Round,
                            ..Stroke::default()
                        },
                        Transform::identity(),
                        None,
                    );
                    let mut paint = Paint { anti_alias: true, ..Paint::default() };
                    paint.set_color(Color::from_rgba8(
                        rib[0],
                        rib[1],
                        rib[2],
                        if dark { 145 } else { 165 },
                    ));
                    pm.stroke_path(
                        &path,
                        &paint,
                        &Stroke {
                            width: (1.45 + energy * 0.5) * (s as f32 / 180.0).clamp(0.65, 1.3),
                            line_cap: LineCap::Round,
                            ..Stroke::default()
                        },
                        Transform::identity(),
                        None,
                    );
                }
            }

            // Specular Fresnel Glass Rim + Silky Curved Overhead Blown-Glass Dome Sheen
            let mut rim_paint = Paint { anti_alias: true, ..Paint::default() };
            rim_paint.set_color(if dark {
                Color::from_rgba8(255, 255, 255, 125)
            } else {
                Color::from_rgba8(255, 255, 255, 215)
            });
            pm.stroke_path(
                &orb,
                &rim_paint,
                &Stroke { width: 1.45, ..Stroke::default() },
                Transform::identity(),
                None,
            );

            if let Some(dome) =
                PathBuilder::from_circle(orb_cx, orb_cy - orb_r * 0.42, orb_r * 0.62)
            {
                if let Some(shader) = LinearGradient::new(
                    Point::from_xy(orb_cx, orb_cy - orb_r * 0.96),
                    Point::from_xy(orb_cx, orb_cy - orb_r * 0.02),
                    vec![
                        GradientStop::new(
                            0.0,
                            Color::from_rgba8(255, 255, 255, if dark { 130 } else { 190 }),
                        ),
                        GradientStop::new(
                            0.52,
                            Color::from_rgba8(255, 255, 255, if dark { 24 } else { 42 }),
                        ),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    let mut clip_mask = tiny_skia::Mask::new(s, s);
                    if let Some(ref mut mask) = clip_mask {
                        mask.fill_path(&orb, FillRule::Winding, true, Transform::identity());
                        pm.fill_path(
                            &dome,
                            &Paint { shader, anti_alias: true, ..Paint::default() },
                            FillRule::Winding,
                            Transform::identity(),
                            Some(mask),
                        );
                    }
                }
            }
        }
    }

    // 5. Front-pass 3D tilted satellites (`sz >= 0.0`, orbiting IN FRONT of the glass sphere)
    if let Some(proj) = sat_proj {
        draw_satellites_pass(
            &mut pm,
            scene,
            &proj,
            bez_cx,
            bez_cy,
            orb_cx,
            orb_cy,
            orb_r,
            half_extent,
            true,
        );
    }

    pixmap_to_image(pm)
}
