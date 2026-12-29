//! Vocal Core v3 — Zero-`unsafe` High-Craft `tiny-skia` Renderers for:
//! 1. **Vocal Resonance Core** (`core.rs`) — blown-glass orb, 2-path 60-tick bezel, Goal Arc & 3D tilted satellites
//! 2. **Glowing Live Pitch Ribbon** (`pitch_ribbon.rs`) — Focus Practice Mirror ribbon with Hz ticks & target band
//! 3. **Voice Journey Observatory Star Map** (`observatory.rs`) — starfield, goal horizon band, filaments & sonar pings
//!
//! Used natively on Android (`renderer-skia-opengl`), headless QA captures, and Desktop software fallback!

#![forbid(unsafe_code)]

mod core;
mod observatory;
mod pitch_ribbon;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use tiny_skia::Pixmap;
use vga_tokens::StudioAtmosphere;

pub use core::render_vocal_core;
pub use observatory::{render_observatory_sky, render_observatory_sky_scaled};
pub use pitch_ribbon::{render_pitch_ribbon, render_pitch_ribbon_scaled};

pub(crate) fn pixmap_to_image(pm: Pixmap) -> Image {
    let w = pm.width();
    let h = pm.height();
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pm.data(), w, h);
    Image::from_rgba8_premultiplied(buf)
}

#[inline]
pub(crate) fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

#[inline]
pub(crate) fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        lerp_u8(a[0], b[0], t),
        lerp_u8(a[1], b[1], t),
        lerp_u8(a[2], b[2], t),
    ]
}

#[inline]
pub(crate) fn f32_to_u8_rgb(rgb: [f32; 3]) -> [u8; 3] {
    [
        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

#[inline]
pub(crate) fn atmosphere_triad(
    accent_index: u32,
    dark: bool,
    hc: bool,
) -> ([u8; 3], [u8; 3], [u8; 3]) {
    StudioAtmosphere::from_index(accent_index).triad_u8(dark, hc)
}
