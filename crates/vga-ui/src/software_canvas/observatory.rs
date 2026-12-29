//! **Voice Journey Acoustic Observatory Constellation Star Map** (`tiny-skia`):
//! coordinate grid, Voice Goal Target Pitch Horizon Band (parity with `vga-gpu`),
//! deterministic starfield, astrolabe rings, constellation filaments, pinned-baseline diamond,
//! and exact `RADIUS_LG` rounded-corner alpha mask.

use slint::Image;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, Rect, SpreadMode, Stroke, StrokeDash, Transform,
};
use vga_tokens::{
    GOLD_DARK_U8, GOLD_LIGHT_U8, OBS_CHART_BG_U8, POR_CHART_BG_U8, RADIUS_LG,
};

use crate::motion::{observatory_goal_band_for_mode, VisualSceneState};

use super::{atmosphere_triad, f32_to_u8_rgb, pixmap_to_image};

/// Renders the **Voice Journey Acoustic Observatory Constellation Star Map** (`tiny-skia`)
/// at a default logical height of `210px`.
pub fn render_observatory_sky(scene: &VisualSceneState, width: u32, height: u32) -> Image {
    render_observatory_sky_scaled(scene, width, height, 210.0)
}

/// Renders the **Voice Journey Acoustic Observatory Constellation Star Map** (`tiny-skia`)
/// with a corner-radius mask scaled to the live logical container height (`logical_h`).
pub fn render_observatory_sky_scaled(
    scene: &VisualSceneState,
    width: u32,
    height: u32,
    logical_h: f32,
) -> Image {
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

    // Soft aurora atmosphere wash
    let (atmo_a, atmo_b, atmo_c) = atmosphere_triad(scene.accent_index, dark, hc);
    if !hc {
        if let Some(c1) = PathBuilder::from_circle(wf * 0.24, hf * 0.36, wf * 0.42) {
            if let Some(sh) = RadialGradient::new(
                Point::from_xy(wf * 0.24, hf * 0.36),
                0.0,
                Point::from_xy(wf * 0.24, hf * 0.36),
                wf * 0.42,
                vec![
                    GradientStop::new(
                        0.0,
                        Color::from_rgba8(atmo_b[0], atmo_b[1], atmo_b[2], if dark { 38 } else { 22 }),
                    ),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                pm.fill_path(
                    &c1,
                    &Paint { shader: sh, anti_alias: true, ..Paint::default() },
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
        if let Some(c2) = PathBuilder::from_circle(wf * 0.78, hf * 0.62, wf * 0.38) {
            if let Some(sh) = RadialGradient::new(
                Point::from_xy(wf * 0.78, hf * 0.62),
                0.0,
                Point::from_xy(wf * 0.78, hf * 0.62),
                wf * 0.38,
                vec![
                    GradientStop::new(
                        0.0,
                        Color::from_rgba8(atmo_a[0], atmo_a[1], atmo_a[2], if dark { 32 } else { 20 }),
                    ),
                    GradientStop::new(1.0, Color::TRANSPARENT),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                pm.fill_path(
                    &c2,
                    &Paint { shader: sh, anti_alias: true, ..Paint::default() },
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
    }

    // 2. Voice Goal Target Pitch Horizon Band (parity with `vga-gpu` Observatory shader!)
    let [g_lo, g_hi] = observatory_goal_band_for_mode(scene.goal_mode);
    if g_hi > g_lo + 0.001 {
        // Stars use y = 0.84 - norm * 0.68 (top = high pitch, bottom = low pitch)
        let y_top = (0.84 - g_hi * 0.68) * hf;
        let y_bot = (0.84 - g_lo * 0.68) * hf;
        let band_rgb = match scene.goal_mode {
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
            _ => {
                if hc {
                    if dark { [203, 178, 255] } else { [91, 33, 182] }
                } else if dark {
                    vga_tokens::BALANCED_DARK_U8
                } else {
                    vga_tokens::BALANCED_LIGHT_U8
                }
            }
        };
        if let Some(rect) = Rect::from_ltrb(0.0, y_top.min(y_bot), wf, y_top.max(y_bot)) {
            let mut bp = Paint { anti_alias: false, ..Paint::default() };
            bp.set_color(Color::from_rgba8(
                band_rgb[0],
                band_rgb[1],
                band_rgb[2],
                if hc { 34 } else if dark { 24 } else { 18 },
            ));
            pm.fill_rect(rect, &bp, Transform::identity(), None);
        }
        let mut hpb = PathBuilder::new();
        hpb.move_to(0.0, y_top);
        hpb.line_to(wf, y_top);
        hpb.move_to(0.0, y_bot);
        hpb.line_to(wf, y_bot);
        if let Some(hpath) = hpb.finish() {
            let mut hp = Paint { anti_alias: false, ..Paint::default() };
            hp.set_color(Color::from_rgba8(
                band_rgb[0],
                band_rgb[1],
                band_rgb[2],
                if hc { 195 } else if dark { 86 } else { 76 },
            ));
            pm.stroke_path(
                &hpath,
                &hp,
                &Stroke {
                    width: if hc { 1.35 } else { 1.0 },
                    dash: StrokeDash::new(vec![6.0, 5.0], 0.0),
                    ..Stroke::default()
                },
                Transform::identity(),
                None,
            );
        }
    }

    // 3. Observatory Coordinate Grid (batched into 1 vertical + 1 horizontal path)
    let mut gpb = PathBuilder::new();
    for i in 1..6 {
        let gx = wf * (i as f32 / 6.0);
        gpb.move_to(gx, 0.0);
        gpb.line_to(gx, hf);
    }
    for j in 1..4 {
        let gy = hf * (j as f32 / 4.0);
        gpb.move_to(0.0, gy);
        gpb.line_to(wf, gy);
    }
    if let Some(p) = gpb.finish() {
        let mut gp = Paint::default();
        let alpha = if hc { 88 } else { 15 };
        gp.set_color(if dark {
            Color::from_rgba8(255, 255, 255, alpha)
        } else {
            Color::from_rgba8(20, 22, 34, alpha)
        });
        pm.stroke_path(
            &p,
            &gp,
            &Stroke { width: 1.0, ..Stroke::default() },
            Transform::identity(),
            None,
        );
    }

    // 4. Deterministic Pinpoint Background Starfield & Astrolabe Rings (omitted in WCAG AAA HC)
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
            if let Some(star_dot) =
                PathBuilder::from_circle(sx, sy, if idx % 7 == 0 { 1.35 } else { 0.85 })
            {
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
                pm.stroke_path(
                    &ring,
                    &rp,
                    &Stroke { width: 1.0, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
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
            match st.verdict_kind {
                1 => {
                    if dark { [255, 148, 206] } else { [131, 24, 67] }
                }
                2 => {
                    if dark { [128, 204, 255] } else { [29, 64, 175] }
                }
                _ => {
                    if dark { [203, 178, 255] } else { [91, 33, 182] }
                }
            }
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
                    pm.stroke_path(
                        &ring,
                        &rp,
                        &Stroke { width: 1.15, ..Stroke::default() },
                        Transform::identity(),
                        None,
                    );
                }
            }
        } else if hc && (st.hovered || st.is_active) {
            if let Some(ring) = PathBuilder::from_circle(sx, sy, core_r + 5.0) {
                let mut rp = Paint { anti_alias: true, ..Paint::default() };
                rp.set_color(if dark { Color::WHITE } else { Color::BLACK });
                pm.stroke_path(
                    &ring,
                    &rp,
                    &Stroke { width: 1.8, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
            }
        }

        // Pinned A/B Baseline diamond reticle
        if st.is_baseline {
            let d = core_r + 6.5;
            let mut dpb = PathBuilder::new();
            dpb.move_to(sx, sy - d);
            dpb.line_to(sx + d, sy);
            dpb.line_to(sx, sy + d);
            dpb.line_to(sx - d, sy);
            dpb.close();
            if let Some(dpath) = dpb.finish() {
                let mut dp = Paint { anti_alias: true, ..Paint::default() };
                dp.set_color(Color::from_rgba8(atmo_a[0], atmo_a[1], atmo_a[2], 220));
                pm.stroke_path(
                    &dpath,
                    &dp,
                    &Stroke { width: 1.4, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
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
                        GradientStop::new(
                            0.0,
                            Color::from_rgba8(rgb[0], rgb[1], rgb[2], if dark { 150 } else { 95 }),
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

            let spike = core_r * if st.in_goal || st.is_active { 3.2 } else { 2.2 };
            let mut spb = PathBuilder::new();
            spb.move_to(sx - spike, sy);
            spb.line_to(sx + spike, sy);
            spb.move_to(sx, sy - spike);
            spb.line_to(sx, sy + spike);
            if let Some(sp_path) = spb.finish() {
                let mut sp = Paint { anti_alias: true, ..Paint::default() };
                sp.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], if dark { 200 } else { 155 }));
                pm.stroke_path(
                    &sp_path,
                    &sp,
                    &Stroke { width: 0.95, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
            }
        }

        if let Some(body) = PathBuilder::from_circle(sx, sy, core_r) {
            let mut bp = Paint { anti_alias: true, ..Paint::default() };
            bp.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], 255));
            pm.fill_path(&body, &bp, FillRule::Winding, Transform::identity(), None);
            if hc {
                let mut op = Paint { anti_alias: true, ..Paint::default() };
                op.set_color(if dark { Color::WHITE } else { Color::BLACK });
                pm.stroke_path(
                    &body,
                    &op,
                    &Stroke { width: 1.5, ..Stroke::default() },
                    Transform::identity(),
                    None,
                );
            }
        }
        if let Some(nuc) = PathBuilder::from_circle(sx, sy, core_r * 0.42) {
            let mut np = Paint { anti_alias: true, ..Paint::default() };
            np.set_color(if dark {
                Color::WHITE
            } else {
                Color::from_rgba8(15, 23, 42, 255)
            });
            pm.fill_path(&nuc, &np, FillRule::Winding, Transform::identity(), None);
        }
    }

    // 7. Exact `RADIUS_LG` scaled anti-aliased rounded-corner mask matching JourneyTab's `sky-box`
    let corner_r = ((RADIUS_LG - 1.0) * (hf / logical_h.max(120.0))).min(hf * 0.45);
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
