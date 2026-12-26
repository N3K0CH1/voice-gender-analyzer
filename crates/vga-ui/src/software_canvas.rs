//! Vocal Core v3 — Zero-`unsafe` High-Craft `tiny-skia` Renderers for:
//! 1. **Vocal Resonance Core** (+ 60-tick Harmonic Bezel, Goal Target Arc & 5 Orbiting Pillar Satellites)
//! 2. **Glowing Catmull-Rom Live Pitch Ribbon** (with shaded Voice Goal Target Band)
//! 3. **Voice Journey Acoustic Observatory Star Map** (Grid, Astrolabe Radar, Pinpoint Stars, Filaments & Sonar Pings)
//!
//! Used natively on Android (`renderer-skia-opengl`), headless QA captures, and Desktop software fallback!

#![forbid(unsafe_code)]

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};
use vga_tokens::{
    StudioAtmosphere, GOLD_DARK_U8, GOLD_HI_DARK_U8, GOLD_LIGHT_U8, OBS_CHART_BG_U8,
    POR_CHART_BG_U8,
};

use crate::motion::{semantic_acoustic_rgb, VisualSceneState};

fn pixmap_to_image(pm: Pixmap) -> Image {
    let w = pm.width();
    let h = pm.height();
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pm.data(), w, h);
    Image::from_rgba8_premultiplied(buf)
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        lerp_u8(a[0], b[0], t),
        lerp_u8(a[1], b[1], t),
        lerp_u8(a[2], b[2], t),
    ]
}

fn f32_to_u8_rgb(rgb: [f32; 3]) -> [u8; 3] {
    [
        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn atmosphere_triad(accent_index: u32, dark: bool, hc: bool) -> ([u8; 3], [u8; 3], [u8; 3]) {
    if hc {
        return if dark {
            ([56, 189, 248], [96, 165, 250], [255, 255, 255])
        } else {
            ([3, 105, 161], [30, 58, 138], [0, 0, 0])
        };
    }
    let atmo = match accent_index {
        1 => StudioAtmosphere::Aurora,
        2 => StudioAtmosphere::Velvet,
        3 => StudioAtmosphere::Mint,
        4 => StudioAtmosphere::Mono,
        _ => StudioAtmosphere::Prism,
    };
    atmo.rgb_u8(dark)
}

/// Renders the **Vocal Resonance Core**:
/// - Blown-glass Obsidian / Porcelain Paperweight sphere with swirling acoustic filaments & Fresnel dome highlight
/// - Precision 60-tick graduated harmonic bezel + active Voice Goal Target Arc
/// - 5 Orbiting Psychoacoustic Pillar Satellites with beaded filaments & hover spotlight
/// - Crimson clipping shudder (`alert_blend`) & scarce Champagne Gold halo (`record_flare`)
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
                // Clean soft watercolor aura on Porcelain Paper (zero dark halo!)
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
                        Color::from_rgba8(core_b[0], core_b[1], core_b[2], if dark { 26 } else { 14 }),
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

    // 2. Precision 60-tick graduated harmonic bezel (only on full-size orbs >= 76px)
    let bezel_r = r * 1.38;
    if s >= 76 {
        for i in 0..60 {
            let ang = (i as f32 / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let major = i % 5 == 0;
            let len = if major { r * 0.115 } else { r * 0.055 };
            let r0 = bezel_r - len * 0.5;
            let r1 = bezel_r + len * 0.5;
            let mut pb = PathBuilder::new();
            pb.move_to(bez_cx + ang.cos() * r0, bez_cy + ang.sin() * r0);
            pb.line_to(bez_cx + ang.cos() * r1, bez_cy + ang.sin() * r1);
            if let Some(p) = pb.finish() {
                let mut paint = Paint { anti_alias: true, ..Paint::default() };
                let alpha = if hc {
                    if major { 220 } else { 115 }
                } else if major {
                    if dark { 95 } else { 78 }
                } else if dark {
                    44
                } else {
                    36
                };
                paint.set_color(if dark {
                    Color::from_rgba8(226, 232, 240, alpha)
                } else {
                    Color::from_rgba8(20, 22, 34, alpha)
                });
                let stroke = Stroke {
                    width: (if major { 1.55 } else { 0.95 }) * (s as f32 / 180.0).clamp(0.75, 1.3),
                    ..Stroke::default()
                };
                pm.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
    }

    // 3. Goal Target Arc / Acoustic Alignment Sweep around the Bezel
    let arc_frac = if scene.analyzing {
        0.35
    } else if scene.has_result || scene.live_active {
        let f = (scene.female_pct / 100.0).clamp(0.0, 1.0);
        let align = match scene.goal_mode {
            1 => f,
            2 => 1.0 - f,
            3 => 1.0 - (f - 0.5).abs() * 2.0,
            _ => f.max(1.0 - f),
        };
        align.clamp(0.10, 0.96)
    } else {
        (0.22 + energy * 0.50).clamp(0.16, 0.88)
    };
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

    // 4. Vocal Resonance Sphere (WCAG AAA opaque orb in High Contrast vs blown-glass sphere)
    let breathe = if hc {
        1.0
    } else {
        1.0 + (t * 2.1).sin() * (0.015 + energy * 0.032)
    };
    let orb_r = r * breathe;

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
                    Color::from_rgba8(GOLD_HI_DARK_U8[0], GOLD_HI_DARK_U8[1], GOLD_HI_DARK_U8[2], 255),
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
                // Porcelain Paperweight blown-glass crystal sphere!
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
                        GradientStop::new(0.0, Color::from_rgba8(core_c[0], core_c[1], core_c[2], if dark { 125 } else { 88 })),
                        GradientStop::new(0.65, Color::from_rgba8(core_a[0], core_a[1], core_a[2], if dark { 42 } else { 28 })),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    pm.fill_path(&inner_core, &Paint { shader: sh, anti_alias: true, ..Paint::default() }, FillRule::Winding, Transform::identity(), None);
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
                    gp.set_color(Color::from_rgba8(rib[0], rib[1], rib[2], if dark { 44 } else { 42 }));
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
                    paint.set_color(Color::from_rgba8(rib[0], rib[1], rib[2], if dark { 145 } else { 165 }));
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

            if let Some(dome) = PathBuilder::from_circle(orb_cx, orb_cy - orb_r * 0.42, orb_r * 0.62) {
                if let Some(shader) = LinearGradient::new(
                    Point::from_xy(orb_cx, orb_cy - orb_r * 0.96),
                    Point::from_xy(orb_cx, orb_cy - orb_r * 0.02),
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(255, 255, 255, if dark { 130 } else { 190 })),
                        GradientStop::new(0.52, Color::from_rgba8(255, 255, 255, if dark { 24 } else { 42 })),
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

    // 5. 5 Orbiting Psychoacoustic Pillar Satellites + Luminous Filaments
    if s >= 76 && !scene.satellites.is_empty() {
        let orbit_r = bezel_r * 1.15;
        let sat_count = scene.satellites.len().max(1);
        for (idx, sat) in scene.satellites.iter().enumerate() {
            let base_ang = (idx as f32 / sat_count as f32) * std::f32::consts::TAU
                - std::f32::consts::FRAC_PI_2;
            let ang = base_ang + sat.phase_offset + if hc { 0.0 } else { t * (0.22 + energy * 0.25) };
            let sx = bez_cx + ang.cos() * orbit_r;
            let sy = bez_cy + ang.sin() * orbit_r;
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
            let sat_r = (3.0 + sat.weight * 9.5 + if sat.highlighted { 2.4 } else { 0.0 })
                * (s as f32 / 180.0).clamp(0.75, 1.35);

            // Filament streaming from satellite into Core surface
            let mut fpb = PathBuilder::new();
            fpb.move_to(sx, sy);
            fpb.line_to(
                orb_cx + ang.cos() * (orb_r * 0.92),
                orb_cy + ang.sin() * (orb_r * 0.92),
            );
            if let Some(fpath) = fpb.finish() {
                let mut fp = Paint { anti_alias: true, ..Paint::default() };
                fp.set_color(Color::from_rgba8(
                    s_rgb[0],
                    s_rgb[1],
                    s_rgb[2],
                    if hc {
                        if sat.highlighted { 255 } else { 190 }
                    } else if sat.highlighted {
                        205
                    } else {
                        78
                    },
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

            // Soft glow halo on highlighted satellite (never in High Contrast)
            if !hc && (sat.highlighted || scene.glow_scale > 0.01) {
                if let Some(halo) = PathBuilder::from_circle(sx, sy, sat_r * 2.2) {
                    if let Some(sh) = RadialGradient::new(
                        Point::from_xy(sx, sy),
                        0.0,
                        Point::from_xy(sx, sy),
                        sat_r * 2.2,
                        vec![
                            GradientStop::new(
                                0.0,
                                Color::from_rgba8(
                                    s_rgb[0],
                                    s_rgb[1],
                                    s_rgb[2],
                                    if sat.highlighted { 175 } else { 85 },
                                ),
                            ),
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

            if let Some(dot) = PathBuilder::from_circle(sx, sy, sat_r) {
                let mut dp = Paint { anti_alias: true, ..Paint::default() };
                dp.set_color(Color::from_rgba8(
                    s_rgb[0],
                    s_rgb[1],
                    s_rgb[2],
                    if hc { 255 } else if sat.measured { 248 } else { 125 },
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
                if let Some(spec) = PathBuilder::from_circle(sx - sat_r * 0.25, sy - sat_r * 0.25, sat_r * 0.36) {
                    let mut sp = Paint { anti_alias: true, ..Paint::default() };
                    sp.set_color(Color::from_rgba8(255, 255, 255, 215));
                    pm.fill_path(&spec, &sp, FillRule::Winding, Transform::identity(), None);
                }
            }
        }
    }

    pixmap_to_image(pm)
}

/// Renders the **Focus Practice Mirror Glowing Catmull-Rom Live Pitch Ribbon** with shaded target band.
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
    let pad_x = 14.0;
    let pad_y = 10.0;
    let plot_w = (wf - pad_x * 2.0).max(1.0);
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
    if let Some(rect) = Rect::from_ltrb(pad_x, y_top.min(y_bot), wf - pad_x, y_top.max(y_bot)) {
        let mut p = Paint { anti_alias: true, ..Paint::default() };
        let col = if scene.record_flare > 0.25 {
            Color::from_rgba8(gold_u8[0], gold_u8[1], gold_u8[2], if hc { 42 } else if dark { 34 } else { 28 })
        } else {
            Color::from_rgba8(atmo_a[0], atmo_a[1], atmo_a[2], if hc { 36 } else if dark { 28 } else { 22 })
        };
        p.set_color(col);
        pm.fill_rect(rect, &p, Transform::identity(), None);
    }
    if hc {
        // High-contrast crisp target band border lines
        let bcol = if scene.record_flare > 0.25 { gold_u8 } else { atmo_a };
        for by in [y_top, y_bot] {
            let mut bpb = PathBuilder::new();
            bpb.move_to(pad_x, by);
            bpb.line_to(wf - pad_x, by);
            if let Some(path) = bpb.finish() {
                let mut bp = Paint { anti_alias: false, ..Paint::default() };
                bp.set_color(Color::from_rgba8(bcol[0], bcol[1], bcol[2], 220));
                let stroke = Stroke {
                    width: 1.4,
                    dash: tiny_skia::StrokeDash::new(vec![6.0, 4.0], 0.0),
                    ..Stroke::default()
                };
                pm.stroke_path(&path, &bp, &stroke, Transform::identity(), None);
            }
        }
    }

    // Subtle horizontal guide lines (100 / 165 / 220 Hz)
    for frac in [0.22f32, 0.50, 0.78] {
        let gy = pad_y + (1.0 - frac) * plot_h;
        let mut pb = PathBuilder::new();
        pb.move_to(pad_x, gy);
        pb.line_to(wf - pad_x, gy);
        if let Some(path) = pb.finish() {
            let mut gp = Paint { anti_alias: false, ..Paint::default() };
            let alpha = if hc { 120 } else { 18 };
            gp.set_color(if dark {
                Color::from_rgba8(255, 255, 255, alpha)
            } else {
                Color::from_rgba8(20, 22, 34, alpha)
            });
            pm.stroke_path(&path, &gp, &Stroke { width: 1.0, ..Stroke::default() }, Transform::identity(), None);
        }
    }

    // 2. Smooth Pitch Curve (live samples or graceful resting harmonic wave when idle)
    let mut pts: Vec<Option<(f32, f32)>> = Vec::new();
    if scene.pitch_ribbon_samples.len() >= 2 {
        let n = scene.pitch_ribbon_samples.len();
        for (i, &v) in scene.pitch_ribbon_samples.iter().enumerate() {
            if v >= 0.0 {
                let x = pad_x + (i as f32 / (n - 1) as f32) * plot_w;
                let y = pad_y + (1.0 - v.clamp(0.02, 0.98)) * plot_h;
                pts.push(Some((x, y)));
            } else {
                pts.push(None);
            }
        }
    } else {
        // Serene breathing harmonic reference wave when waiting for voice
        let n = 64;
        let mid_y = (lo + hi) * 0.5;
        let phase_t = if hc { 0.0 } else { scene.time_secs };
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            let x = pad_x + u * plot_w;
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

    // Build contiguous stroked curve segments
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
        // Double-pass optical glow on Dark mode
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

        // Crisp luminous core stroke (solid AAA color in High Contrast)
        let mut line_p = Paint { anti_alias: true, ..Paint::default() };
        if hc {
            line_p.set_color(Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 255));
        } else if let Some(grad) = LinearGradient::new(
            Point::from_xy(pad_x, 0.0),
            Point::from_xy(wf - pad_x, 0.0),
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

    // Lead bead at rightmost voiced sample
    if let Some((lx, ly)) = last_pt {
        if !hc {
            if let Some(halo) = PathBuilder::from_circle(lx, ly, 9.0) {
                if let Some(sh) = RadialGradient::new(
                    Point::from_xy(lx, ly),
                    0.0,
                    Point::from_xy(lx, ly),
                    9.0,
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 190)),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    pm.fill_path(&halo, &Paint { shader: sh, anti_alias: true, ..Paint::default() }, FillRule::Winding, Transform::identity(), None);
                }
            }
        }
        if let Some(dot) = PathBuilder::from_circle(lx, ly, if hc { 4.2 } else { 3.6 }) {
            let mut dp = Paint { anti_alias: true, ..Paint::default() };
            dp.set_color(if dark { Color::WHITE } else { Color::from_rgba8(15, 23, 42, 255) });
            pm.fill_path(&dot, &dp, FillRule::Winding, Transform::identity(), None);
            if !dark || hc {
                let mut sp = Paint { anti_alias: true, ..Paint::default() };
                sp.set_color(Color::from_rgba8(voice_u8[0], voice_u8[1], voice_u8[2], 255));
                pm.stroke_path(&dot, &sp, &Stroke { width: 1.5, ..Stroke::default() }, Transform::identity(), None);
            }
        }
    }

    pixmap_to_image(pm)
}

/// Renders the **Voice Journey Acoustic Observatory Constellation Star Map** (`tiny-skia`).
pub fn render_observatory_sky(scene: &VisualSceneState, width: u32, height: u32) -> Image {
    let w = width.max(240);
    let h = height.max(120);
    let Some(mut pm) = Pixmap::new(w, h) else {
        return Image::default();
    };
    let wf = w as f32;
    let hf = h as f32;
    let dark = scene.dark_mode;
    let hc = scene.high_contrast;
    let t = scene.time_secs;

    // 1. Deep Obsidian Observatory Night vs Warm Porcelain Celestial Chart Paper vs WCAG AAA Solid
    let bg = if hc {
        if dark { [6, 8, 12] } else { [255, 255, 255] }
    } else if dark {
        OBS_CHART_BG_U8
    } else {
        POR_CHART_BG_U8
    };
    pm.fill(Color::from_rgba8(bg[0], bg[1], bg[2], 255));

    // Folded soft aurora atmosphere wash
    let (atmo_a, atmo_b, atmo_c) = atmosphere_triad(scene.accent_index, dark, hc);
    if !hc {
        if let Some(c1) = PathBuilder::from_circle(wf * 0.24, hf * 0.36, wf * 0.42) {
            if let Some(sh) = RadialGradient::new(
                Point::from_xy(wf * 0.24, hf * 0.36),
                0.0,
                Point::from_xy(wf * 0.24, hf * 0.36),
                wf * 0.42,
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(atmo_b[0], atmo_b[1], atmo_b[2], if dark { 38 } else { 22 })),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                pm.fill_path(&c1, &Paint { shader: sh, anti_alias: true, ..Paint::default() }, FillRule::Winding, Transform::identity(), None);
            }
        }
        if let Some(c2) = PathBuilder::from_circle(wf * 0.78, hf * 0.62, wf * 0.38) {
            if let Some(sh) = RadialGradient::new(
                Point::from_xy(wf * 0.78, hf * 0.62),
                0.0,
                Point::from_xy(wf * 0.78, hf * 0.62),
                wf * 0.38,
                vec![
                    GradientStop::new(0.0, Color::from_rgba8(atmo_a[0], atmo_a[1], atmo_a[2], if dark { 32 } else { 20 })),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                pm.fill_path(&c2, &Paint { shader: sh, anti_alias: true, ..Paint::default() }, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    // 2. Observatory Coordinate Grid & Acoustic Horizon Bands
    for i in 1..6 {
        let gx = wf * (i as f32 / 6.0);
        let mut pb = PathBuilder::new();
        pb.move_to(gx, 0.0);
        pb.line_to(gx, hf);
        if let Some(p) = pb.finish() {
            let mut gp = Paint::default();
            let alpha = if hc { 85 } else { 14 };
            gp.set_color(if dark {
                Color::from_rgba8(255, 255, 255, alpha)
            } else {
                Color::from_rgba8(20, 22, 34, alpha)
            });
            pm.stroke_path(&p, &gp, &Stroke { width: 1.0, ..Stroke::default() }, Transform::identity(), None);
        }
    }
    for j in 1..4 {
        let gy = hf * (j as f32 / 4.0);
        let mut pb = PathBuilder::new();
        pb.move_to(0.0, gy);
        pb.line_to(wf, gy);
        if let Some(p) = pb.finish() {
            let mut gp = Paint::default();
            let alpha = if hc { 95 } else { 16 };
            gp.set_color(if dark {
                Color::from_rgba8(255, 255, 255, alpha)
            } else {
                Color::from_rgba8(20, 22, 34, alpha)
            });
            pm.stroke_path(&p, &gp, &Stroke { width: 1.0, ..Stroke::default() }, Transform::identity(), None);
        }
    }

    // 3. Deterministic Pinpoint Background Starfield & Astrolabe Rings (omitted in WCAG AAA HC)
    if !hc {
        for idx in 0..56u32 {
            let h1 = ((idx.wrapping_mul(2654435761)) ^ (idx.wrapping_mul(1597334677))) as f32
                / u32::MAX as f32;
            let h2 = ((idx.wrapping_mul(2246822519)) ^ (idx.wrapping_mul(3266489917))) as f32
                / u32::MAX as f32;
            let sx = h1 * wf;
            let sy = h2 * hf;
            let twinkle = 0.55 + 0.45 * (t * (1.2 + (idx % 5) as f32 * 0.4) + idx as f32).sin();
            let alpha = (twinkle * if dark { 115.0 } else { 58.0 }) as u8;
            if let Some(star_dot) = PathBuilder::from_circle(sx, sy, if idx % 7 == 0 { 1.35 } else { 0.85 }) {
                let mut sp = Paint { anti_alias: true, ..Paint::default() };
                sp.set_color(if dark {
                    Color::from_rgba8(230, 238, 255, alpha)
                } else {
                    Color::from_rgba8(55, 65, 95, alpha)
                });
                pm.fill_path(&star_dot, &sp, FillRule::Winding, Transform::identity(), None);
            }
        }

        let cx = wf * 0.5;
        let cy = hf * 0.52;
        for rr in [hf * 0.28, hf * 0.44] {
            if let Some(ring) = PathBuilder::from_circle(cx, cy, rr) {
                let mut rp = Paint { anti_alias: true, ..Paint::default() };
                rp.set_color(if dark {
                    Color::from_rgba8(atmo_a[0], atmo_a[1], atmo_a[2], 24)
                } else {
                    Color::from_rgba8(atmo_b[0], atmo_b[1], atmo_b[2], 22)
                });
                pm.stroke_path(&ring, &rp, &Stroke { width: 1.0, ..Stroke::default() }, Transform::identity(), None);
            }
        }
    }

    // 5. Chronological Constellation Filaments (+ Zipping Data Packets when !hc)
    for pair in scene.stars.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        let ax = a.x * wf;
        let ay = a.y * hf;
        let bx = b.x * wf;
        let by = b.y * hf;
        let mut pb = PathBuilder::new();
        pb.move_to(ax, ay);
        pb.line_to(bx, by);
        if let Some(line) = pb.finish() {
            let mut lp = Paint { anti_alias: true, ..Paint::default() };
            if hc {
                lp.set_color(if dark {
                    Color::from_rgba8(226, 232, 244, 240)
                } else {
                    Color::from_rgba8(15, 23, 42, 240)
                });
            } else {
                let c_a = f32_to_u8_rgb(a.rgb);
                let c_b = f32_to_u8_rgb(b.rgb);
                if let Some(grad) = LinearGradient::new(
                    Point::from_xy(ax, ay),
                    Point::from_xy(bx, by),
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(c_a[0], c_a[1], c_a[2], 145)),
                        GradientStop::new(1.0, Color::from_rgba8(c_b[0], c_b[1], c_b[2], 165)),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    lp.shader = grad;
                }
            }
            pm.stroke_path(
                &line,
                &lp,
                &Stroke { width: if hc { 2.0 } else { 1.35 }, ..Stroke::default() },
                Transform::identity(),
                None,
            );
        }

        if !hc {
            let u = (t * 0.45 + a.index as f32 * 0.27).fract();
            let px = ax + (bx - ax) * u;
            let py = ay + (by - ay) * u;
            if let Some(pkt) = PathBuilder::from_circle(px, py, 2.2) {
                let mut pp = Paint { anti_alias: true, ..Paint::default() };
                pp.set_color(Color::from_rgba8(atmo_c[0], atmo_c[1], atmo_c[2], 230));
                pm.fill_path(&pkt, &pp, FillRule::Winding, Transform::identity(), None);
            }
        }
    }

    // 6. Session Take Jewel Stars
    for st in &scene.stars {
        let sx = st.x * wf;
        let sy = st.y * hf;
        let rgb = if st.in_goal {
            if hc {
                if dark { [255, 214, 102] } else { [113, 63, 18] }
            } else if dark {
                GOLD_DARK_U8
            } else {
                GOLD_LIGHT_U8
            }
        } else if hc {
            if dark { [128, 204, 255] } else { [29, 64, 175] }
        } else {
            f32_to_u8_rgb(st.rgb)
        };
        let core_r = 3.2 + st.size * 3.0 + if st.is_active || st.hovered { 1.6 } else { 0.0 };

        if !hc && (st.hovered || st.is_active) {
            for k in 0..2 {
                let ph = (t * 0.85 + k as f32 * 0.5).fract();
                let rr = core_r + ph * 26.0;
                let a = ((1.0 - ph) * 165.0) as u8;
                if let Some(ring) = PathBuilder::from_circle(sx, sy, rr) {
                    let mut rp = Paint { anti_alias: true, ..Paint::default() };
                    rp.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], a));
                    pm.stroke_path(&ring, &rp, &Stroke { width: 1.15, ..Stroke::default() }, Transform::identity(), None);
                }
            }
        } else if hc && (st.hovered || st.is_active) {
            if let Some(ring) = PathBuilder::from_circle(sx, sy, core_r + 5.0) {
                let mut rp = Paint { anti_alias: true, ..Paint::default() };
                rp.set_color(if dark { Color::WHITE } else { Color::BLACK });
                pm.stroke_path(&ring, &rp, &Stroke { width: 1.8, ..Stroke::default() }, Transform::identity(), None);
            }
        }

        if !hc {
            if let Some(halo) = PathBuilder::from_circle(sx, sy, core_r * 3.1) {
                if let Some(sh) = RadialGradient::new(
                    Point::from_xy(sx, sy),
                    0.0,
                    Point::from_xy(sx, sy),
                    core_r * 3.1,
                    vec![
                        GradientStop::new(0.0, Color::from_rgba8(rgb[0], rgb[1], rgb[2], if dark { 150 } else { 95 })),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    pm.fill_path(&halo, &Paint { shader: sh, anti_alias: true, ..Paint::default() }, FillRule::Winding, Transform::identity(), None);
                }
            }

            let spike = core_r * if st.in_goal || st.is_active { 3.2 } else { 2.2 };
            let mut spb = PathBuilder::new();
            spb.move_to(sx - spike, sy);
            spb.line_to(sx + spike, sy);
            spb.move_to(sx, sy - spike);
            spb.line_to(sx, sy + spike);
            if let Some(sp_path) = spb.finish() {
                let mut sp = Paint { anti_alias: true, ..Paint::default() };
                sp.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], if dark { 200 } else { 155 }));
                pm.stroke_path(&sp_path, &sp, &Stroke { width: 0.95, ..Stroke::default() }, Transform::identity(), None);
            }
        }

        // Star body + dark/light contrast nucleus
        if let Some(body) = PathBuilder::from_circle(sx, sy, core_r) {
            let mut bp = Paint { anti_alias: true, ..Paint::default() };
            bp.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], 255));
            pm.fill_path(&body, &bp, FillRule::Winding, Transform::identity(), None);
            if hc {
                let mut op = Paint { anti_alias: true, ..Paint::default() };
                op.set_color(if dark { Color::WHITE } else { Color::BLACK });
                pm.stroke_path(&body, &op, &Stroke { width: 1.5, ..Stroke::default() }, Transform::identity(), None);
            }
        }
        if let Some(nuc) = PathBuilder::from_circle(sx, sy, core_r * 0.42) {
            let mut np = Paint { anti_alias: true, ..Paint::default() };
            np.set_color(if dark { Color::WHITE } else { Color::from_rgba8(15, 23, 42, 255) });
            pm.fill_path(&nuc, &np, FillRule::Winding, Transform::identity(), None);
        }
    }

    // 7. Anti-aliased rounded-corner mask matching JourneyTab's `radius: Theme.radius-lg` (16px)
    // so square software pixmap corners never bleed past `sky-box` (which sets `clip-content: false` for GPU FBOs)
    let corner_r = (hf * 0.095).clamp(12.0, 28.0);
    if let (Some(mut clip_mask), Some(rpath)) = (
        tiny_skia::Mask::new(w, h),
        vga_charts::palette::rounded_rect_path(0.0, 0.0, wf, hf, corner_r),
    ) {
        clip_mask.fill_path(&rpath, FillRule::Winding, true, Transform::identity());
        let mask_data = clip_mask.data();
        let px = pm.data_mut();
        for (idx, &m) in mask_data.iter().enumerate() {
            if m == 255 {
                continue;
            }
            let off = idx * 4;
            if m == 0 {
                px[off..off + 4].fill(0);
            } else {
                let mf = m as u32;
                for c in &mut px[off..off + 4] {
                    *c = ((*c as u32 * mf + 127) / 255) as u8;
                }
            }
        }
    }

    pixmap_to_image(pm)
}
