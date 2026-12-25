//! Animated Welcome stage acoustic ribbon renderer.

use std::f32::consts::PI;
use tiny_skia::{Paint, PathBuilder, Stroke};
use crate::palette::{Canvas, Rgb, ThemePalette};
use super::{new_scaled_pixmap, RenderedImage};

/// 1. Animated Welcome Studio Wave Stage (36 Hann-enveloped bars + 3 overlapping AA sine waves).
pub fn render_welcome_wave_scaled(w: u32, h: u32, scale: f32, dark: bool, phase: f64) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let (mut pm, wf, hf, s) = new_scaled_pixmap(w, h, scale, pal.chart_bg);
    let mut c = Canvas::new(&mut pm, s);
    let ph = if phase.is_finite() { phase as f32 } else { 0.0 };
    let cy = hf * 0.5;

    let n_bars = 36usize;
    let pad_x = 14.0f32;
    let span = (wf - pad_x * 2.0).max(16.0);
    let step = span / (n_bars as f32);
    let bar_w = (step * 0.48).clamp(2.5, 8.0);
    for i in 0..n_bars {
        let u = (i as f32 + 0.5) / (n_bars as f32);
        let env = (PI * u).sin().powf(1.2);
        let mod1 = 0.55 + 0.45 * ((u * 7.5 + ph * 1.1).sin() * 0.6 + (u * 13.0 - ph * 0.8).cos() * 0.4);
        let bh = (hf * 0.72 * env * mod1).clamp(4.0, (hf - 12.0).max(4.0));
        let base_col = if u < 0.40 {
            pal.female
        } else if u < 0.65 {
            pal.mint
        } else {
            pal.male
        };
        let col = pal.chart_bg.blend(base_col, if dark { 0.36 } else { 0.38 });
        let bx = pad_x + i as f32 * step + (step - bar_w) * 0.5;
        c.fill_round_rect(bx, cy - bh * 0.5, bar_w, bh, bar_w * 0.5, col.opaque());
    }

    let waves: [(f32, f32, f32, Rgb, u8); 3] = [
        (2.2, 1.0, 0.28, pal.female, 220),
        (3.1, -1.4, 0.20, pal.mint, 210),
        (1.7, 0.7, 0.24, pal.male, 220),
    ];
    let steps = (wf as usize).clamp(48, 400);
    let xf = c.xform();
    for (freq, spd, amp, col, alpha) in waves {
        let mut pb = PathBuilder::new();
        for st in 0..=steps {
            let u = st as f32 / steps as f32;
            let env = (PI * u).sin().powf(0.85);
            let y = cy + (u * 2.0 * PI * freq + ph * spd).sin() * (hf * amp * env);
            let x = pad_x + u * span;
            if st == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(path) = pb.finish() {
            let mut glow = Paint { anti_alias: true, ..Paint::default() };
            glow.set_color(col.color(50));
            c.pm.stroke_path(
                &path,
                &glow,
                &Stroke { width: 5.5, ..Stroke::default() },
                xf,
                None,
            );
            let mut line = Paint { anti_alias: true, ..Paint::default() };
            line.set_color(col.color(alpha));
            c.pm.stroke_path(
                &path,
                &line,
                &Stroke { width: 2.1, ..Stroke::default() },
                xf,
                None,
            );
        }
    }

    c.stroke_round_rect(0.0, 0.0, wf, hf, 8.0, pal.sum_border.opaque(), 1.2);
    RenderedImage::from_pixmap(pm)
}

pub fn render_welcome_wave(w: u32, h: u32, dark: bool, phase: f64) -> RenderedImage {
    render_welcome_wave_scaled(w, h, 1.0, dark, phase)
}
