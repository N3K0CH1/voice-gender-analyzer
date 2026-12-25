//! Procedural high-resolution glossy SDF Studio App Icon with true transparent RGBA
//! rounded squircle corners, luminous bar bloom, glossy top highlights, and unified
//! Android adaptive (background, foreground, Material You monochrome) & Windows ICO generation.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

#[cfg(feature = "png")]
use std::io::Cursor;

/// Icon rendering modes sharing a single unified geometric & color source of truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconVariant {
    /// Rounded squircle glossy studio icon (Desktop, Windows ICO, Android legacy `ic_launcher`).
    StudioSquircle,
    /// Circular glossy studio icon (Android legacy `ic_launcher_round`).
    LegacyRound,
    /// Android 108dp full-bleed studio radiance adaptive background.
    AdaptiveBg,
    /// Android 108dp transparent luminous arcs + 5 voice bars adaptive foreground.
    AdaptiveFg,
    /// Android 108dp white monochrome foreground for Android 13+ Material You themed icons.
    AdaptiveMono,
}

const BAR_X: [f32; 5] = [19.0, 25.5, 32.0, 38.5, 45.0];
const BAR_HH: [f32; 5] = [7.2, 13.8, 19.6, 13.8, 7.2];
const BAR_COL: [(f32, f32, f32); 5] = [
    (244.0, 114.0, 182.0), // female pink
    (178.0, 110.0, 238.0), // violet
    (78.0, 222.0, 186.0),  // studio mint
    (114.0, 132.0, 246.0), // indigo
    (86.0, 174.0, 254.0),  // male cyan-blue
];

/// Render the Voice Gender & Acoustic Analyzer SDF studio icon into straight RGBA8 bytes (`size x size`).
/// Outer corners outside the rounded squircle have exact alpha `0` (fully transparent).
pub fn render_studio_icon_rgba(size: u32) -> Vec<u8> {
    render_icon_variant_rgba(size, IconVariant::StudioSquircle)
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn blend_src_over(
    dst_r: &mut f32,
    dst_g: &mut f32,
    dst_b: &mut f32,
    dst_a: &mut f32,
    src_r: f32,
    src_g: f32,
    src_b: f32,
    src_a: f32,
) {
    let out_a = src_a + *dst_a * (1.0 - src_a);
    if out_a > 0.001 {
        let keep = *dst_a * (1.0 - src_a);
        *dst_r = (src_r * src_a + *dst_r * keep) / out_a;
        *dst_g = (src_g * src_a + *dst_g * keep) / out_a;
        *dst_b = (src_b * src_a + *dst_b * keep) / out_a;
        *dst_a = out_a;
    }
}

/// Render any Desktop/Windows/Android variant of the studio icon into straight RGBA8 bytes (`size x size`).
/// Returns an empty `Vec` if `size == 0`, and caps `size` at `1024` pixels per side.
pub fn render_icon_variant_rgba(size: u32, variant: IconVariant) -> Vec<u8> {
    if size == 0 {
        return Vec::new();
    }
    let s = size.min(1024) as usize;
    let mut rgba = vec![0u8; s * s * 4];
    let is_adaptive = matches!(
        variant,
        IconVariant::AdaptiveBg | IconVariant::AdaptiveFg | IconVariant::AdaptiveMono
    );
    let inv = if is_adaptive {
        (108.0 / (s as f32)) * (64.0 / 60.0)
    } else {
        64.0 / (s as f32)
    };

    for py in 0..s {
        let (ay, y) = if is_adaptive {
            let ay = (py as f32 + 0.5) * 108.0 / (s as f32);
            (ay, (ay - 24.0) * (64.0 / 60.0))
        } else {
            let y = (py as f32 + 0.5) * inv;
            (y, y)
        };

        for px in 0..s {
            let (ax, x) = if is_adaptive {
                let ax = (px as f32 + 0.5) * 108.0 / (s as f32);
                (ax, (ax - 24.0) * (64.0 / 60.0))
            } else {
                let x = (px as f32 + 0.5) * inv;
                (x, x)
            };

            let (mut r, mut g, mut b, cov, sdf) = match variant {
                IconVariant::AdaptiveFg | IconVariant::AdaptiveMono => {
                    if !(-6.0..=70.0).contains(&x) || !(-6.0..=70.0).contains(&y) {
                        continue;
                    }
                    let base = if variant == IconVariant::AdaptiveMono {
                        (255.0f32, 255.0f32, 255.0f32)
                    } else {
                        (0.0f32, 0.0f32, 0.0f32)
                    };
                    (base.0, base.1, base.2, 0.0f32, -100.0f32)
                }
                IconVariant::AdaptiveBg => {
                    let tv = (ay / 108.0).clamp(0.0, 1.0);
                    let mut r = 25.0 + (10.0 - 25.0) * tv;
                    let mut g = 30.0 + (12.0 - 30.0) * tv;
                    let mut b = 54.0 + (24.0 - 54.0) * tv;
                    let d_f = ((ax - 28.0).hypot(ay - 30.0) / 62.0).min(1.0);
                    let gf = (1.0 - d_f) * (1.0 - d_f) * 0.50;
                    r += (244.0 - r) * gf;
                    g += (92.0 - g) * gf;
                    b += (174.0 - b) * gf;

                    let d_m = ((ax - 80.0).hypot(ay - 78.0) / 62.0).min(1.0);
                    let gm = (1.0 - d_m) * (1.0 - d_m) * 0.50;
                    r += (56.0 - r) * gm;
                    g += (162.0 - g) * gm;
                    b += (255.0 - b) * gm;

                    let d_c = ((ax - 54.0).hypot(ay - 54.0) / 42.0).min(1.0);
                    let gc = (1.0 - d_c) * (1.0 - d_c) * 0.30;
                    r += (139.0 - r) * gc;
                    g += (92.0 - g) * gc;
                    b += (246.0 - b) * gc;

                    let rad = (x - 32.0).hypot(y - 32.0);
                    let ring_d = (rad - 24.4).abs() - 0.55;
                    let ring_a = (0.5 - ring_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.18;
                    r += (230.0 - r) * ring_a;
                    g += (236.0 - g) * ring_a;
                    b += (255.0 - b) * ring_a;
                    (r, g, b, 1.0f32, -100.0f32)
                }
                IconVariant::StudioSquircle | IconVariant::LegacyRound => {
                    let sdf = if variant == IconVariant::LegacyRound {
                        (x - 32.0).hypot(y - 32.0) - 29.8
                    } else {
                        let dx = (x - 32.0).abs() - (29.8 - 15.0);
                        let dy = (y - 32.0).abs() - (29.8 - 15.0);
                        let qx = dx.max(0.0);
                        let qy = dy.max(0.0);
                        (qx * qx + qy * qy).sqrt() + dx.max(dy).min(0.0) - 15.0
                    };
                    let cov = (0.5 - sdf / (inv * 1.15)).clamp(0.0, 1.0);
                    if cov <= 0.0 {
                        continue;
                    }

                    // Rich midnight-indigo base gradient (#191E36 -> #0A0C18)
                    let tv = (y / 64.0).clamp(0.0, 1.0);
                    let mut r = 25.0 + (10.0 - 25.0) * tv;
                    let mut g = 30.0 + (12.0 - 30.0) * tv;
                    let mut b = 54.0 + (24.0 - 54.0) * tv;

                    // Ambient pink top-left, blue bottom-right, iris center glows
                    let d_f = ((x - 15.0).hypot(y - 15.0) / 38.0).min(1.0);
                    let gf = (1.0 - d_f) * (1.0 - d_f) * 0.50;
                    r += (244.0 - r) * gf;
                    g += (92.0 - g) * gf;
                    b += (174.0 - b) * gf;

                    let d_m = ((x - 49.0).hypot(y - 49.0) / 38.0).min(1.0);
                    let gm = (1.0 - d_m) * (1.0 - d_m) * 0.50;
                    r += (56.0 - r) * gm;
                    g += (162.0 - g) * gm;
                    b += (255.0 - b) * gm;

                    let d_c = ((x - 32.0).hypot(y - 32.0) / 30.0).min(1.0);
                    let gc = (1.0 - d_c) * (1.0 - d_c) * 0.30;
                    r += (139.0 - r) * gc;
                    g += (92.0 - g) * gc;
                    b += (246.0 - b) * gc;

                    // Subtle upper-half glass specular sheen inside icon
                    if y < 30.0 {
                        let sheen = ((1.0 - y / 30.0).powi(2)) * 0.14;
                        r += (255.0 - r) * sheen;
                        g += (255.0 - g) * sheen;
                        b += (255.0 - b) * sheen;
                    }

                    // Subtle inner acoustic ring (r = 24.4)
                    let rad = (x - 32.0).hypot(y - 32.0);
                    let ring_d = (rad - 24.4).abs() - 0.55;
                    let ring_a = (0.5 - ring_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.22;
                    r += (230.0 - r) * ring_a;
                    g += (236.0 - g) * ring_a;
                    b += (255.0 - b) * ring_a;

                    (r, g, b, cov, sdf)
                }
            };

            let mut fg_a = 0.0f32;
            let fg_only = matches!(variant, IconVariant::AdaptiveFg | IconVariant::AdaptiveMono);

            if variant != IconVariant::AdaptiveBg {
                let rad = (x - 32.0).hypot(y - 32.0);

                // Luminous curved left pink & right cyan arcs when size >= 24
                if size >= 24 {
                    let ang = (y - 32.0).atan2(x - 32.0);
                    let arc_d = (rad - 21.8).abs() - 0.95;
                    let arc_bloom = (1.0 - ((rad - 21.8).abs() / 4.2).min(1.0)).powi(2) * 0.24;
                    let arc_a = (0.5 - arc_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.72;
                    let tot_a = (arc_a + arc_bloom).min(0.88);
                    let is_left = ang.abs() > 2.22;
                    let is_right = ang.abs() < 0.92;
                    if tot_a > 0.0 && (is_left || is_right) {
                        if variant == IconVariant::AdaptiveMono {
                            fg_a = fg_a.max((0.5 - arc_d / (inv * 1.1)).clamp(0.0, 1.0));
                        } else {
                            let (ar, ag, ab) = if is_left {
                                (250.0, 130.0, 196.0)
                            } else {
                                (108.0, 192.0, 255.0)
                            };
                            if fg_only {
                                blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, ar, ag, ab, tot_a);
                            } else {
                                r += (ar - r) * tot_a;
                                g += (ag - g) * tot_a;
                                b += (ab - b) * tot_a;
                            }
                        }
                    }
                }

                // Soft additive bloom halo behind the 5 vertical spectrum bars
                if variant != IconVariant::AdaptiveMono {
                    for i in 0..5 {
                        let bx = (x - BAR_X[i]).abs();
                        let by = ((y - 32.0).abs() - (BAR_HH[i] - 2.0)).max(0.0);
                        let bd = bx.hypot(by) - 2.05;
                        if bd > 0.0 && bd < 6.0 {
                            let halo = (1.0 - bd / 6.0).powi(2) * 0.28;
                            let (cr, cg, cb) = BAR_COL[i];
                            if fg_only {
                                let ha = (halo * 0.55).clamp(0.0, 1.0);
                                blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, cr, cg, cb, ha);
                            } else {
                                r += cr * halo * 0.65;
                                g += cg * halo * 0.65;
                                b += cb * halo * 0.65;
                            }
                        }
                    }
                }

                // 5 glossy vertical capsule spectrum bars with top-white highlight gradient
                for i in 0..5 {
                    let bx = (x - BAR_X[i]).abs();
                    let by = ((y - 32.0).abs() - (BAR_HH[i] - 2.0)).max(0.0);
                    let bd = bx.hypot(by) - 2.15;
                    let ba = (0.5 - bd / (inv * 1.05)).clamp(0.0, 1.0);
                    if ba > 0.0 {
                        if variant == IconVariant::AdaptiveMono {
                            fg_a = fg_a.max(ba);
                        } else {
                            let (cr, cg, cb) = BAR_COL[i];
                            let u_bar = ((y - (32.0 - BAR_HH[i])) / (BAR_HH[i] * 2.0)).clamp(0.0, 1.0);
                            let top_spec = (1.0 - u_bar).powf(1.8) * 0.56;
                            let center_ridge = (1.0 - (bx / 2.2).min(1.0)).powi(2) * 0.16;
                            let gloss = (top_spec + center_ridge).min(0.68);
                            let shade = 0.86 + 0.14 * (1.0 - u_bar);
                            let br = (cr * shade + (255.0 - cr * shade) * gloss).min(255.0);
                            let bg = (cg * shade + (255.0 - cg * shade) * gloss).min(255.0);
                            let bb = (cb * shade + (255.0 - cb * shade) * gloss).min(255.0);
                            if fg_only {
                                blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, br, bg, bb, ba);
                            } else {
                                r += (br - r) * ba;
                                g += (bg - g) * ba;
                                b += (bb - b) * ba;
                            }
                        }
                    }
                }
            }

            // Luminous diagonal pink -> violet -> blue studio rim for non-adaptive icons
            if !is_adaptive {
                let rim_d = (sdf + 1.0).abs() - 0.95;
                let rim_a = (0.5 - rim_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.92;
                if rim_a > 0.0 {
                    let td = ((x + y) / 128.0).clamp(0.0, 1.0);
                    let (rr, rg, rb) = if td < 0.5 {
                        let u = td * 2.0;
                        (
                            248.0 + (146.0 - 248.0) * u,
                            124.0 + (98.0 - 124.0) * u,
                            190.0 + (250.0 - 190.0) * u,
                        )
                    } else {
                        let u = (td - 0.5) * 2.0;
                        (
                            146.0 + (94.0 - 146.0) * u,
                            98.0 + (182.0 - 98.0) * u,
                            250.0 + (255.0 - 250.0) * u,
                        )
                    };
                    r += (rr - r) * rim_a;
                    g += (rg - g) * rim_a;
                    b += (rb - b) * rim_a;
                }
            }

            let alpha = if fg_only { fg_a } else { cov };
            let a_byte = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
            if a_byte == 0 {
                continue;
            }
            let idx = (py * s + px) * 4;
            rgba[idx] = r.clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = a_byte;
        }
    }
    rgba
}

/// Encode tightly packed straight RGBA8 pixels into a true 32-bit RGBA PNG.
#[cfg(feature = "png")]
pub fn encode_png_rgba(rgba: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if rgba.len() < expected {
        return None;
    }
    let mut out = Vec::with_capacity(expected / 4 + 4096);
    {
        let mut enc = png::Encoder::new(Cursor::new(&mut out), width, height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        enc.set_filter(png::Filter::Sub);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(&rgba[..expected]).ok()?;
        writer.finish().ok()?;
    }
    Some(out)
}

/// Build a multi-resolution Windows PNG-in-ICO file (16, 32, 48, 256 px true-RGBA frames).
#[cfg(feature = "png")]
pub fn build_windows_ico() -> Option<Vec<u8>> {
    let mut png_blobs: Vec<(u32, Vec<u8>)> = Vec::with_capacity(4);
    for sz in [16u32, 32, 48, 256] {
        let rgba = render_studio_icon_rgba(sz);
        let blob = encode_png_rgba(&rgba, sz, sz)?;
        png_blobs.push((sz, blob));
    }

    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (ICO)
    ico.extend_from_slice(&(png_blobs.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (png_blobs.len() as u32) * 16;
    for (sz, blob) in &png_blobs {
        let dim: u8 = if *sz >= 256 { 0 } else { *sz as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(blob.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += blob.len() as u32;
    }
    for (_, blob) in &png_blobs {
        ico.extend_from_slice(blob);
    }
    Some(ico)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_studio_squircle_transparent_corners_and_opaque_center() {
        let rgba = render_studio_icon_rgba(128);
        assert_eq!(rgba.len(), 128 * 128 * 4);
        for (x, y) in [(0, 0), (127, 0), (0, 127), (127, 127)] {
            assert_eq!(rgba[(y * 128 + x) * 4 + 3], 0);
        }
        assert_eq!(rgba[(64 * 128 + 64) * 4 + 3], 255);
    }

    #[test]
    fn test_android_icon_variants() {
        let bg = render_icon_variant_rgba(108, IconVariant::AdaptiveBg);
        assert_eq!(bg[3], 255); // full-bleed corner opaque
        let fg = render_icon_variant_rgba(108, IconVariant::AdaptiveFg);
        assert_eq!(fg[3], 0); // outer margin transparent
        assert!(fg[(54 * 108 + 54) * 4 + 3] > 200); // center bar opaque
        let mono = render_icon_variant_rgba(108, IconVariant::AdaptiveMono);
        assert_eq!(mono[3], 0);
        assert_eq!(mono[(54 * 108 + 54) * 4], 255);
        assert!(mono[(54 * 108 + 54) * 4 + 3] > 200);
        let round = render_icon_variant_rgba(64, IconVariant::LegacyRound);
        assert_eq!(round[3], 0);
        assert_eq!(round[(32 * 64 + 32) * 4 + 3], 255);
    }

    #[cfg(feature = "png")]
    #[test]
    fn test_build_windows_ico_has_four_png_frames() {
        let ico = build_windows_ico().expect("ICO build failed");
        assert_eq!(&ico[0..6], &[0, 0, 1, 0, 4, 0]);
        let png_headers = ico.windows(8).filter(|w| *w == b"\x89PNG\r\n\x1a\n").count();
        assert_eq!(png_headers, 4);
    }
}
