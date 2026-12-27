//! Zero-`unsafe` HiDPI vector-rasterized icon set (`64×64` premultiplied white-on-transparent
//! RGBA via `tiny-skia`, cached once per process in `OnceLock`) for Slint's single-element
//! `StudioIcon` (`Image { source: Icons.get(kind); colorize: tint; }`).
//! Replaces 31 conditional `if kind == ...: Path` sub-components that previously expanded ~2,933
//! times in Slint codegen.

#![forbid(unsafe_code)]

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::{AppWindow, Icons};

const ICON_PX: u32 = 64;
const VIEWBOX: f32 = 24.0;
const SCALE: f32 = ICON_PX as f32 / VIEWBOX;

struct IconBuffers {
    overview: SharedPixelBuffer<Rgba8Pixel>,
    coaching: SharedPixelBuffer<Rgba8Pixel>,
    pitch: SharedPixelBuffer<Rgba8Pixel>,
    resonance: SharedPixelBuffer<Rgba8Pixel>,
    details: SharedPixelBuffer<Rgba8Pixel>,
    journey: SharedPixelBuffer<Rgba8Pixel>,
    focus: SharedPixelBuffer<Rgba8Pixel>,
    inspector: SharedPixelBuffer<Rgba8Pixel>,
    cmd: SharedPixelBuffer<Rgba8Pixel>,
    shield: SharedPixelBuffer<Rgba8Pixel>,
    search: SharedPixelBuffer<Rgba8Pixel>,
    collapse: SharedPixelBuffer<Rgba8Pixel>,
    expand: SharedPixelBuffer<Rgba8Pixel>,
    open: SharedPixelBuffer<Rgba8Pixel>,
    mic: SharedPixelBuffer<Rgba8Pixel>,
    rec_dot: SharedPixelBuffer<Rgba8Pixel>,
    export: SharedPixelBuffer<Rgba8Pixel>,
    globe: SharedPixelBuffer<Rgba8Pixel>,
    help: SharedPixelBuffer<Rgba8Pixel>,
    sun: SharedPixelBuffer<Rgba8Pixel>,
    moon: SharedPixelBuffer<Rgba8Pixel>,
    gear: SharedPixelBuffer<Rgba8Pixel>,
    play: SharedPixelBuffer<Rgba8Pixel>,
    pause: SharedPixelBuffer<Rgba8Pixel>,
    chevron_down: SharedPixelBuffer<Rgba8Pixel>,
    chevron_left: SharedPixelBuffer<Rgba8Pixel>,
    chevron_right: SharedPixelBuffer<Rgba8Pixel>,
    warning: SharedPixelBuffer<Rgba8Pixel>,
    lock: SharedPixelBuffer<Rgba8Pixel>,
    sparkle: SharedPixelBuffer<Rgba8Pixel>,
    book: SharedPixelBuffer<Rgba8Pixel>,
    pin: SharedPixelBuffer<Rgba8Pixel>,
    cycle: SharedPixelBuffer<Rgba8Pixel>,
    minimize: SharedPixelBuffer<Rgba8Pixel>,
    maximize: SharedPixelBuffer<Rgba8Pixel>,
    restore: SharedPixelBuffer<Rgba8Pixel>,
    close: SharedPixelBuffer<Rgba8Pixel>,
}

static ICON_CACHE: OnceLock<IconBuffers> = OnceLock::new();

fn white_paint() -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::WHITE);
    p.anti_alias = true;
    p
}

fn stroke_style(width: f32) -> Stroke {
    Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    }
}

fn render_stroked(width: f32, build: impl FnOnce(&mut PathBuilder)) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut pm = Pixmap::new(ICON_PX, ICON_PX).expect("icon pixmap");
    let mut pb = PathBuilder::new();
    build(&mut pb);
    if let Some(path) = pb.finish() {
        pm.stroke_path(
            &path,
            &white_paint(),
            &stroke_style(width),
            Transform::from_scale(SCALE, SCALE),
            None,
        );
    }
    SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pm.data(), ICON_PX, ICON_PX)
}

fn render_filled(build: impl FnOnce(&mut PathBuilder)) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut pm = Pixmap::new(ICON_PX, ICON_PX).expect("icon pixmap");
    let mut pb = PathBuilder::new();
    build(&mut pb);
    if let Some(path) = pb.finish() {
        pm.fill_path(
            &path,
            &white_paint(),
            FillRule::Winding,
            Transform::from_scale(SCALE, SCALE),
            None,
        );
    }
    SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pm.data(), ICON_PX, ICON_PX)
}

fn add_line(pb: &mut PathBuilder, x0: f32, y0: f32, x1: f32, y1: f32) {
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
}

fn add_polyline(pb: &mut PathBuilder, pts: &[(f32, f32)], close: bool) {
    if let Some(&(x0, y0)) = pts.first() {
        pb.move_to(x0, y0);
        for &(x, y) in &pts[1..] {
            pb.line_to(x, y);
        }
        if close {
            pb.close();
        }
    }
}

fn add_rect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        pb.push_rect(r);
    }
}

/// Appends a circular arc from `a0_deg` to `a1_deg` (0° = +X, 90° = +Y clockwise on screen).
fn add_arc_deg(pb: &mut PathBuilder, cx: f32, cy: f32, r: f32, a0_deg: f32, a1_deg: f32, move_first: bool) {
    let total = (a1_deg - a0_deg).to_radians();
    let steps = ((total.abs() / (FRAC_PI_2 * 0.5)).ceil() as usize).max(1);
    let step = total / steps as f32;
    let start = a0_deg.to_radians();
    let sx = cx + r * start.cos();
    let sy = cy + r * start.sin();
    if move_first {
        pb.move_to(sx, sy);
    } else {
        pb.line_to(sx, sy);
    }
    for i in 0..steps {
        let t0 = start + step * i as f32;
        let t1 = t0 + step;
        let alpha = (4.0 / 3.0) * (step / 4.0).tan();
        let (c0, s0) = (t0.cos(), t0.sin());
        let (c1, s1) = (t1.cos(), t1.sin());
        let p1x = cx + r * (c0 - alpha * s0);
        let p1y = cy + r * (s0 + alpha * c0);
        let p2x = cx + r * (c1 + alpha * s1);
        let p2y = cy + r * (s1 - alpha * c1);
        let p3x = cx + r * c1;
        let p3y = cy + r * s1;
        pb.cubic_to(p1x, p1y, p2x, p2y, p3x, p3y);
    }
}

fn add_rounded_rect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    add_arc_deg(pb, x + w - r, y + r, r, -90.0, 0.0, false);
    pb.line_to(x + w, y + h - r);
    add_arc_deg(pb, x + w - r, y + h - r, r, 0.0, 90.0, false);
    pb.line_to(x + r, y + h);
    add_arc_deg(pb, x + r, y + h - r, r, 90.0, 180.0, false);
    pb.line_to(x, y + r);
    add_arc_deg(pb, x + r, y + r, r, 180.0, 270.0, false);
    pb.close();
}

fn build_gear_path() -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.push_circle(12.0, 12.0, 3.0);
    // Clean 8-tooth precision studio gear outline centered at (12, 12)
    let teeth = 8;
    let r_inner = 6.8_f32;
    let r_outer = 9.4_f32;
    let step = (2.0 * PI) / teeth as f32;
    let mut first = true;
    for i in 0..teeth {
        let base = i as f32 * step - FRAC_PI_2;
        let pts = [
            (base - step * 0.30, r_inner),
            (base - step * 0.16, r_outer),
            (base + step * 0.16, r_outer),
            (base + step * 0.30, r_inner),
        ];
        for (ang, rad) in pts {
            let x = 12.0 + rad * ang.cos();
            let y = 12.0 + rad * ang.sin();
            if first {
                pb.move_to(x, y);
                first = false;
            } else {
                pb.line_to(x, y);
            }
        }
    }
    pb.close();
    pb.finish()
}

fn build_all_icons() -> IconBuffers {
    let gear = {
        let mut pm = Pixmap::new(ICON_PX, ICON_PX).expect("gear pixmap");
        if let Some(path) = build_gear_path() {
            pm.stroke_path(
                &path,
                &white_paint(),
                &stroke_style(1.85),
                Transform::from_scale(SCALE, SCALE),
                None,
            );
        }
        SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pm.data(), ICON_PX, ICON_PX)
    };

    IconBuffers {
        overview: render_stroked(1.9, |pb| {
            add_rect(pb, 3.0, 3.0, 7.0, 7.0);
            add_rect(pb, 14.0, 3.0, 7.0, 7.0);
            add_rect(pb, 3.0, 14.0, 7.0, 7.0);
            add_rect(pb, 14.0, 14.0, 7.0, 7.0);
        }),
        coaching: render_stroked(1.9, |pb| {
            add_polyline(
                pb,
                &[
                    (12.0, 2.0),
                    (14.9, 8.26),
                    (22.0, 9.27),
                    (17.0, 14.14),
                    (18.18, 21.02),
                    (12.0, 17.77),
                    (5.82, 21.02),
                    (7.0, 14.14),
                    (2.0, 9.27),
                    (9.1, 8.26),
                ],
                true,
            );
        }),
        pitch: render_stroked(2.0, |pb| {
            add_polyline(pb, &[(3.0, 17.0), (8.0, 11.0), (13.0, 14.0), (21.0, 6.0)], false);
            add_polyline(pb, &[(16.0, 6.0), (21.0, 6.0), (21.0, 11.0)], false);
        }),
        resonance: render_stroked(2.0, |pb| {
            add_line(pb, 4.0, 10.0, 4.0, 14.0);
            add_line(pb, 8.5, 6.0, 8.5, 18.0);
            add_line(pb, 13.0, 3.0, 13.0, 21.0);
            add_line(pb, 17.5, 7.0, 17.5, 17.0);
            add_line(pb, 21.0, 10.0, 21.0, 14.0);
        }),
        details: render_stroked(2.0, |pb| {
            add_line(pb, 4.0, 6.0, 20.0, 6.0);
            add_line(pb, 4.0, 12.0, 20.0, 12.0);
            add_line(pb, 4.0, 18.0, 15.0, 18.0);
        }),
        journey: render_stroked(1.9, |pb| {
            add_polyline(
                pb,
                &[
                    (12.0, 2.5),
                    (14.5, 9.5),
                    (21.5, 12.0),
                    (14.5, 14.5),
                    (12.0, 21.5),
                    (9.5, 14.5),
                    (2.5, 12.0),
                    (9.5, 9.5),
                ],
                true,
            );
        }),
        focus: render_stroked(1.9, |pb| {
            pb.push_circle(12.0, 12.0, 9.5);
            pb.push_circle(12.0, 12.0, 4.75);
        }),
        inspector: render_stroked(1.9, |pb| {
            add_rect(pb, 3.0, 4.0, 18.0, 16.0);
            add_line(pb, 15.0, 4.0, 15.0, 20.0);
        }),
        cmd: render_stroked(1.9, |pb| {
            // ⌘ Command symbol: center square (9..15, 9..15) + four seamlessly joined 270° corner loops (r=3)
            add_rect(pb, 9.0, 9.0, 6.0, 6.0);
            pb.move_to(9.0, 9.0);
            pb.line_to(6.0, 9.0);
            add_arc_deg(pb, 6.0, 6.0, 3.0, 90.0, 360.0, false);
            pb.line_to(9.0, 9.0);

            pb.move_to(15.0, 9.0);
            pb.line_to(15.0, 6.0);
            add_arc_deg(pb, 18.0, 6.0, 3.0, 180.0, 450.0, false);
            pb.line_to(15.0, 9.0);

            pb.move_to(15.0, 15.0);
            pb.line_to(18.0, 15.0);
            add_arc_deg(pb, 18.0, 18.0, 3.0, -90.0, 180.0, false);
            pb.line_to(15.0, 15.0);

            pb.move_to(9.0, 15.0);
            pb.line_to(9.0, 18.0);
            add_arc_deg(pb, 6.0, 18.0, 3.0, 0.0, 270.0, false);
            pb.line_to(9.0, 15.0);
        }),
        shield: render_stroked(1.9, |pb| {
            pb.move_to(12.0, 22.0);
            pb.cubic_to(16.0, 20.0, 20.0, 16.5, 20.0, 12.0);
            pb.line_to(20.0, 5.0);
            pb.line_to(12.0, 2.0);
            pb.line_to(4.0, 5.0);
            pb.line_to(4.0, 12.0);
            pb.cubic_to(4.0, 16.5, 8.0, 20.0, 12.0, 22.0);
            pb.close();
        }),
        search: render_stroked(2.0, |pb| {
            pb.push_circle(11.0, 11.0, 7.6);
            add_line(pb, 20.8, 20.8, 16.5, 16.5);
        }),
        collapse: render_stroked(2.0, |pb| {
            add_polyline(pb, &[(18.0, 15.0), (12.0, 9.0), (6.0, 15.0)], false);
        }),
        expand: render_stroked(2.0, |pb| {
            add_polyline(pb, &[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)], false);
        }),
        open: render_stroked(1.9, |pb| {
            pb.move_to(4.0, 20.5);
            pb.line_to(20.0, 20.5);
            add_arc_deg(pb, 20.0, 18.5, 2.0, 90.0, 0.0, false);
            pb.line_to(22.0, 8.5);
            add_arc_deg(pb, 20.0, 8.5, 2.0, 0.0, -90.0, false);
            pb.line_to(11.0, 6.5);
            pb.line_to(9.0, 3.5);
            pb.line_to(4.0, 3.5);
            add_arc_deg(pb, 4.0, 5.5, 2.0, -90.0, -180.0, false);
            pb.line_to(2.0, 18.5);
            add_arc_deg(pb, 4.0, 18.5, 2.0, 180.0, 90.0, false);
            pb.close();
        }),
        mic: render_stroked(1.9, |pb| {
            add_rounded_rect(pb, 9.0, 2.2, 6.0, 12.6, 3.0);
            pb.move_to(5.0, 10.0);
            pb.line_to(5.0, 12.0);
            add_arc_deg(pb, 12.0, 12.0, 7.0, 180.0, 0.0, false);
            pb.line_to(19.0, 10.0);
            add_line(pb, 12.0, 19.0, 12.0, 22.0);
            add_line(pb, 8.0, 22.0, 16.0, 22.0);
        }),
        rec_dot: render_filled(|pb| {
            pb.push_circle(12.0, 12.0, 7.4);
        }),
        export: render_stroked(1.9, |pb| {
            add_polyline(
                pb,
                &[(21.0, 15.0), (21.0, 19.5), (19.5, 21.0), (4.5, 21.0), (3.0, 19.5), (3.0, 15.0)],
                false,
            );
            add_polyline(pb, &[(17.0, 8.0), (12.0, 3.0), (7.0, 8.0)], false);
            add_line(pb, 12.0, 3.0, 12.0, 15.0);
        }),
        globe: render_stroked(1.7, |pb| {
            pb.push_circle(12.0, 12.0, 9.6);
            add_line(pb, 2.6, 12.0, 21.4, 12.0);
            pb.move_to(12.0, 2.4);
            pb.cubic_to(15.2, 5.8, 15.2, 18.2, 12.0, 21.6);
            pb.move_to(12.0, 2.4);
            pb.cubic_to(8.8, 5.8, 8.8, 18.2, 12.0, 21.6);
        }),
        help: render_stroked(1.9, |pb| {
            pb.push_circle(12.0, 12.0, 9.6);
            pb.move_to(9.1, 9.0);
            pb.cubic_to(9.6, 6.8, 13.8, 6.6, 14.6, 8.8);
            pb.cubic_to(15.2, 10.6, 12.0, 11.4, 12.0, 13.2);
            add_line(pb, 12.0, 17.0, 12.05, 17.0);
        }),
        sun: render_stroked(1.9, |pb| {
            pb.push_circle(12.0, 12.0, 4.8);
            add_line(pb, 12.0, 1.5, 12.0, 3.5);
            add_line(pb, 12.0, 20.5, 12.0, 22.5);
            add_line(pb, 1.5, 12.0, 3.5, 12.0);
            add_line(pb, 20.5, 12.0, 22.5, 12.0);
            add_line(pb, 4.4, 4.4, 5.9, 5.9);
            add_line(pb, 18.1, 18.1, 19.6, 19.6);
            add_line(pb, 4.4, 19.6, 5.9, 18.1);
            add_line(pb, 18.1, 5.9, 19.6, 4.4);
        }),
        moon: render_stroked(1.9, |pb| {
            // Exact intersecting-circle crescent moon (outer r=9 centered at (12,12), inner cutout r=7):
            // compute exact cusp coordinates & inner-circle center so both arcs meet with 0 gap/kink.
            let (cx1, cy1, r1) = (12.0_f32, 12.0_f32, 9.0_f32);
            let (a_start, a_end) = (5.0_f32, 265.0_f32);
            let ax = cx1 + r1 * a_start.to_radians().cos();
            let ay = cy1 + r1 * a_start.to_radians().sin();
            let bx = cx1 + r1 * a_end.to_radians().cos();
            let by = cy1 + r1 * a_end.to_radians().sin();
            let mx = 0.5 * (ax + bx);
            let my = 0.5 * (ay + by);
            let half_chord = 0.5 * ((ax - bx).hypot(ay - by));
            let r2 = 7.0_f32;
            let d = (r2 * r2 - half_chord * half_chord).max(0.0).sqrt();
            let nx = std::f32::consts::FRAC_1_SQRT_2;
            let ny = -std::f32::consts::FRAC_1_SQRT_2;
            let cx2 = mx + d * nx;
            let cy2 = my + d * ny;
            let mut in_start = (by - cy2).atan2(bx - cx2).to_degrees();
            if in_start < 0.0 {
                in_start += 360.0;
            }
            let mut in_end = (ay - cy2).atan2(ax - cx2).to_degrees();
            if in_end < 0.0 {
                in_end += 360.0;
            }
            add_arc_deg(pb, cx1, cy1, r1, a_start, a_end, true);
            add_arc_deg(pb, cx2, cy2, r2, in_start, in_end, false);
            pb.close();
        }),
        gear,
        play: render_filled(|pb| {
            add_polyline(pb, &[(7.0, 5.0), (7.0, 19.0), (19.0, 12.0)], true);
        }),
        pause: render_filled(|pb| {
            add_rect(pb, 6.0, 5.0, 4.5, 14.0);
            add_rect(pb, 13.5, 5.0, 4.5, 14.0);
        }),
        chevron_down: render_stroked(2.1, |pb| {
            add_polyline(pb, &[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)], false);
        }),
        chevron_left: render_stroked(2.1, |pb| {
            add_polyline(pb, &[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)], false);
        }),
        chevron_right: render_stroked(2.1, |pb| {
            add_polyline(pb, &[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)], false);
        }),
        warning: render_stroked(1.9, |pb| {
            add_polyline(pb, &[(12.0, 3.0), (21.2, 19.5), (2.8, 19.5)], true);
            add_line(pb, 12.0, 9.2, 12.0, 13.8);
            add_line(pb, 12.0, 16.8, 12.05, 16.8);
        }),
        lock: render_stroked(1.9, |pb| {
            add_rounded_rect(pb, 4.5, 10.5, 15.0, 10.5, 2.5);
            pb.move_to(8.0, 10.5);
            pb.line_to(8.0, 7.5);
            add_arc_deg(pb, 12.0, 7.5, 4.0, 180.0, 360.0, false);
            pb.line_to(16.0, 10.5);
            add_line(pb, 12.0, 14.8, 12.0, 17.0);
        }),
        sparkle: render_stroked(1.85, |pb| {
            add_polyline(
                pb,
                &[
                    (11.0, 2.5),
                    (13.2, 9.0),
                    (19.5, 11.2),
                    (13.2, 13.4),
                    (11.0, 19.8),
                    (8.8, 13.4),
                    (2.5, 11.2),
                    (8.8, 9.0),
                ],
                true,
            );
            add_line(pb, 19.0, 16.2, 19.0, 20.4);
            add_line(pb, 16.9, 18.3, 21.1, 18.3);
        }),
        book: render_stroked(1.85, |pb| {
            pb.move_to(12.0, 6.2);
            pb.cubic_to(9.8, 4.5, 6.4, 4.0, 3.0, 4.6);
            pb.line_to(3.0, 18.4);
            pb.cubic_to(6.4, 17.8, 9.8, 18.3, 12.0, 20.0);
            pb.cubic_to(14.2, 18.3, 17.6, 17.8, 21.0, 18.4);
            pb.line_to(21.0, 4.6);
            pb.cubic_to(17.6, 4.0, 14.2, 4.5, 12.0, 6.2);
            add_line(pb, 12.0, 6.2, 12.0, 20.0);
        }),
        pin: render_stroked(1.9, |pb| {
            add_polyline(
                pb,
                &[
                    (14.2, 3.2),
                    (20.8, 9.8),
                    (18.6, 11.4),
                    (15.2, 10.6),
                    (12.2, 13.6),
                    (13.2, 16.8),
                    (11.6, 18.4),
                    (5.6, 12.4),
                    (7.2, 10.8),
                    (10.4, 11.8),
                    (13.4, 8.8),
                    (12.6, 5.4),
                ],
                true,
            );
            add_line(pb, 8.6, 15.4, 3.5, 20.5);
        }),
        cycle: render_stroked(2.0, |pb| {
            add_polyline(pb, &[(22.0, 4.5), (22.0, 10.0), (16.5, 10.0)], false);
            add_polyline(pb, &[(2.0, 19.5), (2.0, 14.0), (7.5, 14.0)], false);
            add_arc_deg(pb, 12.0, 12.0, 8.6, 200.0, 344.0, true);
            add_arc_deg(pb, 12.0, 12.0, 8.6, 20.0, 164.0, true);
        }),
        minimize: render_stroked(2.2, |pb| {
            add_line(pb, 5.0, 12.0, 19.0, 12.0);
        }),
        maximize: render_stroked(2.0, |pb| {
            add_rect(pb, 5.0, 5.0, 14.0, 14.0);
        }),
        restore: render_stroked(2.0, |pb| {
            add_rect(pb, 8.0, 8.0, 11.0, 11.0);
            add_polyline(pb, &[(5.0, 16.0), (4.0, 16.0), (4.0, 4.0), (16.0, 4.0), (16.0, 5.0)], false);
        }),
        close: render_stroked(2.2, |pb| {
            add_line(pb, 6.0, 6.0, 18.0, 18.0);
            add_line(pb, 18.0, 6.0, 6.0, 18.0);
        }),
    }
}

/// Uploads the cached HiDPI `64×64` vector-rasterized icon atlas into Slint's `Icons` global.
/// Safe to call multiple times (only rasterizes once per process).
pub fn init_icons(ui: &AppWindow) {
    let b = ICON_CACHE.get_or_init(build_all_icons);
    let g = ui.global::<Icons>();
    let img = |buf: &SharedPixelBuffer<Rgba8Pixel>| Image::from_rgba8_premultiplied(buf.clone());

    g.set_overview(img(&b.overview));
    g.set_coaching(img(&b.coaching));
    g.set_pitch(img(&b.pitch));
    g.set_resonance(img(&b.resonance));
    g.set_details(img(&b.details));
    g.set_journey(img(&b.journey));
    g.set_focus(img(&b.focus));
    g.set_inspector(img(&b.inspector));
    g.set_cmd(img(&b.cmd));
    g.set_shield(img(&b.shield));
    g.set_search(img(&b.search));
    g.set_collapse(img(&b.collapse));
    g.set_expand(img(&b.expand));
    g.set_open(img(&b.open));
    g.set_mic(img(&b.mic));
    g.set_rec_dot(img(&b.rec_dot));
    g.set_export(img(&b.export));
    g.set_globe(img(&b.globe));
    g.set_help(img(&b.help));
    g.set_sun(img(&b.sun));
    g.set_moon(img(&b.moon));
    g.set_gear(img(&b.gear));
    g.set_play(img(&b.play));
    g.set_pause(img(&b.pause));
    g.set_chevron_down(img(&b.chevron_down));
    g.set_chevron_left(img(&b.chevron_left));
    g.set_chevron_right(img(&b.chevron_right));
    g.set_warning(img(&b.warning));
    g.set_lock(img(&b.lock));
    g.set_sparkle(img(&b.sparkle));
    g.set_book(img(&b.book));
    g.set_pin(img(&b.pin));
    g.set_cycle(img(&b.cycle));
    g.set_minimize(img(&b.minimize));
    g.set_maximize(img(&b.maximize));
    g.set_restore(img(&b.restore));
    g.set_close(img(&b.close));
}
