//! Animated Welcome stage floating acoustic harmonic ribbon renderer (100% transparent floor).

use std::f32::consts::PI;
use tiny_skia::{Color, Paint, PathBuilder, Stroke};

use super::{new_scaled_pixmap_rgba, RenderedImage};
use crate::palette::{Canvas, Rgb, ThemePalette};

/// 1. Animated Welcome Studio Wave Stage (40 Hann-enveloped floating bars + 3 luminous sine waves).
pub fn render_welcome_wave_scaled(
    w: u32,
    h: u32,
    scale: f32,
    dark: bool,
    phase: f64,
) -> RenderedImage {
    let pal = ThemePalette::for_mode(dark);
    let (mut pm, wf, hf, s) = new_scaled_pixmap_rgba(w, h, scale, Color::TRANSPARENT);
    let mut c = Canvas::new(&mut pm, s);
    let ph_f = if phase.is_finite() { phase as f32 } else { 0.0 };
    let cy = hf * 0.5;

    let n_bars = 40usize;
    let pad_x = (wf * 0.04).clamp(4.0, 12.0);
    let span = (wf - pad_x * 2.0).max(8.0);
    let step = span / (n_bars as f32);
    let bar_w = (step * 0.44).clamp(2.2, 6.5);
    for i in 0..n_bars {
        let u = (i as f32 + 0.5) / (n_bars as f32);
        let env = (PI * u).sin().powf(1.25);
        let mod1 = 0.52
            + 0.48
                * ((u * 7.5 + ph_f * 1.1).sin() * 0.6 + (u * 13.0 - ph_f * 0.8).cos() * 0.4);
        let bh = (hf * 0.72 * env * mod1).clamp(3.0, (hf - 10.0).max(3.0));
        let base_col = if u < 0.38 {
            pal.female
        } else if u < 0.64 {
            pal.mint
        } else {
            pal.male
        };
        let alpha = ((0.22 + 0.58 * env) * if dark { 200.0 } else { 180.0 }) as u8;
        let bx = pad_x + i as f32 * step + (step - bar_w) * 0.5;
        c.fill_round_rect(bx, cy - bh * 0.5, bar_w, bh, bar_w * 0.5, base_col.color(alpha));
    }

    let waves: [(f32, f32, f32, Rgb, u8); 3] = [
        (2.2, 1.0, 0.27, pal.female, 215),
        (3.1, -1.4, 0.19, pal.mint, 205),
        (1.7, 0.7, 0.23, pal.male, 215),
    ];
    let steps = (wf as usize).clamp(48, 400);
    let xf = c.xform();
    for (freq, spd, amp, col, alpha) in waves {
        let mut pb = PathBuilder::new();
        for st in 0..=steps {
            let u = st as f32 / steps as f32;
            let env = (PI * u).sin().powf(0.95);
            let y = cy + (u * 2.0 * PI * freq + ph_f * spd).sin() * (hf * amp * env);
            let x = pad_x + u * span;
            if st == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(path) = pb.finish() {
            if dark && !pal.high_contrast {
                let mut glow = Paint {
                    anti_alias: true,
                    ..Paint::default()
                };
                glow.set_color(col.color(42));
                c.pm.stroke_path(
                    &path,
                    &glow,
                    &Stroke {
                        width: 5.0,
                        ..Stroke::default()
                    },
                    xf,
                    None,
                );
            }
            let mut line = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            line.set_color(col.color(alpha));
            c.pm.stroke_path(
                &path,
                &line,
                &Stroke {
                    width: 1.9,
                    ..Stroke::default()
                },
                xf,
                None,
            );
        }
    }

    RenderedImage::from_pixmap(pm)
}

pub fn render_welcome_wave(w: u32, h: u32, dark: bool, phase: f64) -> RenderedImage {
    render_welcome_wave_scaled(w, h, 1.0, dark, phase)
}
