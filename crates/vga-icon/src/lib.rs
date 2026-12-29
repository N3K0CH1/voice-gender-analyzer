#![forbid(unsafe_code)]
//! Procedural 2x2-supersampled "Optical Harmonic Prism" SDF Studio App Icon.
//! Designed as a blown-obsidian optical-glass sibling to AetherDL's Prism Monogram,
//! with true transparent RGBA superellipse corners, razor-crisp obsidian glass bevel & top
//! softbox meniscus highlight, 5 faceted 3D crystalline harmonic bars, luminous tapered tuning
//! arcs, and unified Android adaptive (background, foreground, Material You monochrome) &
//! 4-size Windows ICO output.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

#[cfg(feature = "png")]
use std::io::Cursor;

/// Icon rendering modes sharing a single unified geometric & optical source of truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconVariant {
    /// Blown-obsidian optical squircle icon (Desktop, Windows ICO, Android legacy `ic_launcher`).
    StudioSquircle,
    /// Circular optical obsidian icon (Android legacy `ic_launcher_round`).
    LegacyRound,
    /// Android 108dp full-bleed Obsidian Studio caustic adaptive background.
    AdaptiveBg,
    /// Android 108dp transparent 3D crystalline 5-bar harmonic prism + tuning halo foreground.
    AdaptiveFg,
    /// Android 108dp crisp white monochrome foreground for Android 13+ Material You themed icons.
    AdaptiveMono,
}

const BAR_X: [f32; 5] = [17.4, 24.7, 32.0, 39.3, 46.6];
const BAR_HH: [f32; 5] = [6.6, 12.9, 19.2, 12.9, 6.6];
const BAR_R: f32 = 2.42;
const BAR_COL: [(f32, f32, f32); 5] = [
    (248.0, 88.0, 178.0),  // Rich Orchid Rose (Female)
    (178.0, 96.0, 252.0),  // Deep Amethyst Iris
    (38.0, 232.0, 224.0),  // Optical Prism Cyan-Mint (Center Core)
    (96.0, 118.0, 255.0),  // Spectral Indigo
    (46.0, 188.0, 255.0),  // Electric Sapphire Sky (Male)
];

/// Render the Voice Gender & Acoustic Analyzer Optical Harmonic Prism icon into straight RGBA8.
/// Outer corners outside the obsidian superellipse squircle have exact alpha `0`.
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
    let sa = src_a.clamp(0.0, 1.0);
    let out_a = sa + *dst_a * (1.0 - sa);
    if out_a > 0.0005 {
        let keep = *dst_a * (1.0 - sa);
        *dst_r = (src_r * sa + *dst_r * keep) / out_a;
        *dst_g = (src_g * sa + *dst_g * keep) / out_a;
        *dst_b = (src_b * sa + *dst_b * keep) / out_a;
        *dst_a = out_a;
    }
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// First-order Euclidean distance approximation for a superellipse (`|u|^p + |v|^p = 1`)
/// matching AetherDL's blown-obsidian squircle silhouette (`p = 4.65`, radius `R = 29.75`).
#[inline]
fn superellipse_sdf(x: f32, y: f32, cx: f32, cy: f32, radius: f32, p: f32) -> (f32, f32, f32) {
    let dx = (x - cx) / radius;
    let dy = (y - cy) / radius;
    let ax = dx.abs().max(1e-5);
    let ay = dy.abs().max(1e-5);
    let f = ax.powf(p) + ay.powf(p);
    let r = f.powf(1.0 / p);
    let gx = (ax / r).powf(p - 1.0);
    let gy = (ay / r).powf(p - 1.0);
    let gmag = (gx * gx + gy * gy).sqrt().max(1e-4);
    let sdf = (r - 1.0) * radius / gmag;
    let nx = dx.signum() * gx / gmag;
    let ny = dy.signum() * gy / gmag;
    (sdf, nx, ny)
}

/// Evaluate one sub-pixel sample returning premultiplied RGBA `(r*a, g*a, b*a, a)` in `[0..255]`, `a` in `[0..1]`.
#[inline]
fn sample_icon(
    x: f32,
    y: f32,
    ax: f32,
    ay: f32,
    inv: f32,
    size: u32,
    variant: IconVariant,
) -> (f32, f32, f32, f32) {
    let is_adaptive = matches!(
        variant,
        IconVariant::AdaptiveBg | IconVariant::AdaptiveFg | IconVariant::AdaptiveMono
    );
    let fg_only = matches!(variant, IconVariant::AdaptiveFg | IconVariant::AdaptiveMono);

    let (mut r, mut g, mut b, cov, sdf, bnx, bny) = match variant {
        IconVariant::AdaptiveFg | IconVariant::AdaptiveMono => {
            if !(-6.0..=70.0).contains(&x) || !(-6.0..=70.0).contains(&y) {
                return (0.0, 0.0, 0.0, 0.0);
            }
            let base = if variant == IconVariant::AdaptiveMono {
                (255.0f32, 255.0f32, 255.0f32)
            } else {
                (0.0f32, 0.0f32, 0.0f32)
            };
            (base.0, base.1, base.2, 0.0f32, -100.0f32, 0.0f32, 0.0f32)
        }
        IconVariant::AdaptiveBg => {
            // Deep Obsidian Studio adaptive canvas matching desktop blown-obsidian interior
            let tv = (ay / 108.0).clamp(0.0, 1.0);
            let mut r = 13.0 + (5.0 - 13.0) * tv;
            let mut g = 16.0 + (6.0 - 16.0) * tv;
            let mut b = 26.0 + (11.0 - 26.0) * tv;

            // Left orchid-rose acoustic nebula
            let d_f = ((ax - 32.0).hypot(ay - 58.0) / 54.0).min(1.0);
            let gf = (1.0 - d_f).powf(2.2) * 0.25;
            r += 242.0 * gf;
            g += 68.0 * gf;
            b += 168.0 * gf;

            // Right sapphire-cyan acoustic nebula
            let d_m = ((ax - 76.0).hypot(ay - 56.0) / 54.0).min(1.0);
            let gm = (1.0 - d_m).powf(2.2) * 0.25;
            r += 38.0 * gm;
            g += 186.0 * gm;
            b += 252.0 * gm;

            // Center indigo-teal harmonic core aura
            let d_c = ((ax - 54.0).hypot(ay - 54.0) / 36.0).min(1.0);
            let gc = (1.0 - d_c).powi(2) * 0.16;
            r += 82.0 * gc;
            g += 116.0 * gc;
            b += 244.0 * gc;

            (r, g, b, 1.0f32, -100.0f32, 0.0f32, 0.0f32)
        }
        IconVariant::StudioSquircle | IconVariant::LegacyRound => {
            let (sdf, nx, ny) = if variant == IconVariant::LegacyRound {
                let dx = x - 32.0;
                let dy = y - 32.0;
                let d = dx.hypot(dy).max(1e-5);
                (d - 29.75, dx / d, dy / d)
            } else {
                superellipse_sdf(x, y, 32.0, 32.0, 29.75, 4.65)
            };
            let cov = (0.5 - sdf / (inv * 1.12)).clamp(0.0, 1.0);
            if cov <= 0.0 {
                return (0.0, 0.0, 0.0, 0.0);
            }

            // Deep Blown-Obsidian interior (#0E111B top -> #05060A bottom — rich, dark, dramatic!)
            let tv = (y / 64.0).clamp(0.0, 1.0);
            let mut r = 14.0 + (5.0 - 14.0) * tv;
            let mut g = 17.0 + (6.0 - 17.0) * tv;
            let mut b = 27.0 + (11.0 - 27.0) * tv;

            // Subtle dark slate studio core lift
            let cr = ((x - 32.0).hypot(y - 31.0) / 29.0).min(1.0);
            let center_lift = (1.0 - cr * cr) * 0.075;
            r += 24.0 * center_lift;
            g += 30.0 * center_lift;
            b += 52.0 * center_lift;

            // Soft directional internal caustics behind left/right crystal bars
            let d_l = ((x - 18.0).hypot(y - 36.0) / 26.0).min(1.0);
            let gl = (1.0 - d_l).powf(2.4) * 0.22;
            r += 244.0 * gl;
            g += 70.0 * gl;
            b += 174.0 * gl;

            let d_r = ((x - 46.0).hypot(y - 36.0) / 26.0).min(1.0);
            let gr = (1.0 - d_r).powf(2.4) * 0.22;
            r += 38.0 * gr;
            g += 188.0 * gr;
            b += 252.0 * gr;

            // Crisp reflected chromatic puddle on the bottom obsidian floor beneath the bars
            let d_floor = (((x - 32.0) / 19.0).hypot((y - 53.5) / 5.2)).min(1.0);
            let gfl = (1.0 - d_floor).powf(2.2) * 0.24;
            let fl_t = ((x - 16.0) / 32.0).clamp(0.0, 1.0);
            r += (240.0 * (1.0 - fl_t) + 52.0 * fl_t) * gfl;
            g += (92.0 * (1.0 - fl_t) + 196.0 * fl_t) * gfl;
            b += (196.0 * (1.0 - fl_t) + 255.0 * fl_t) * gfl;

            // Thick dark obsidian recessed shadow channel right inside the glass bevel
            let groove = (-((sdf + 2.55) / 1.10).powi(2)).exp();
            r *= 1.0 - 0.50 * groove;
            g *= 1.0 - 0.50 * groove;
            b *= 1.0 - 0.50 * groove;

            // Signature AetherDL-style crisp curved top glass meniscus reflection (sharp studio softbox!)
            if y < 14.5 && sdf < -1.15 {
                let top_band = smoothstep(-1.15, -2.0, sdf) * smoothstep(-6.4, -3.2, sdf);
                let top_x = smoothstep(23.5, 16.5, (x - 32.0).abs());
                let top_y = smoothstep(12.2, 4.6, y);
                let meniscus = top_band * top_x * top_y;
                // Secondary bright specular highlight along the very top edge of the meniscus
                let bright_lip = (-((sdf + 2.15) / 0.72).powi(2)).exp()
                    * smoothstep(21.5, 13.0, (x - 32.0).abs())
                    * smoothstep(10.5, 4.5, y);
                let spec = (meniscus * 0.16 + bright_lip * 0.18).min(0.32);
                r += (220.0 - r) * spec;
                g += (230.0 - g) * spec;
                b += (252.0 - b) * spec;
            }

            // Ultra-delicate precision observatory hairline (r = 23.8, fades softly at top & bottom)
            let rad = (x - 32.0).hypot(y - 32.0);
            let horiz_fade = ((x - 32.0).abs() / 24.0).clamp(0.18, 1.0);
            let ring_d = (rad - 23.8).abs() - 0.24;
            let ring_a = (0.5 - ring_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.12 * horiz_fade;
            r += (210.0 - r) * ring_a;
            g += (224.0 - g) * ring_a;
            b += (255.0 - b) * ring_a;

            (r, g, b, cov, sdf, nx, ny)
        }
    };

    let mut fg_a = 0.0f32;

    if variant != IconVariant::AdaptiveBg {
        let rad = (x - 32.0).hypot(y - 32.0);

        // 1. Sculpted luminous glass tuning arcs (left Orchid-Rose, right Sapphire-Cyan)
        if size >= 24 {
            let ang = (y - 32.0).atan2(x - 32.0);
            let is_left = ang.abs() > 2.20;
            let is_right = ang.abs() < 0.94;
            let tip_t = if is_left {
                smoothstep(2.20, 2.44, ang.abs())
            } else if is_right {
                smoothstep(0.94, 0.70, ang.abs())
            } else {
                0.0
            };

            if tip_t > 0.001 {
                let r_arc = 22.4;
                let dr = (rad - r_arc).abs();
                let arc_d = dr - 0.68;
                let arc_core = (0.5 - arc_d / (inv * 1.05)).clamp(0.0, 1.0) * tip_t;
                let arc_bloom = (-((dr / 3.1).powi(2))).exp() * 0.22 * tip_t;

                if variant == IconVariant::AdaptiveMono {
                    fg_a = fg_a.max(arc_core);
                } else {
                    let (ar, ag, ab) = if is_left {
                        (250.0, 96.0, 186.0)
                    } else {
                        (54.0, 198.0, 255.0)
                    };
                    let filament = (-((dr / 0.30).powi(2))).exp() * 0.65 * tip_t;
                    let fr = (ar + (255.0 - ar) * filament).min(255.0);
                    let fg_c = (ag + (255.0 - ag) * filament).min(255.0);
                    let fb = (ab + (255.0 - ab) * filament).min(255.0);

                    if fg_only {
                        if arc_bloom > 0.005 {
                            blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, ar, ag, ab, arc_bloom * 0.55);
                        }
                        if arc_core > 0.005 {
                            blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, fr, fg_c, fb, arc_core * 0.92);
                        }
                    } else {
                        r += ar * arc_bloom * 0.72;
                        g += ag * arc_bloom * 0.72;
                        b += ab * arc_bloom * 0.72;
                        let ca = arc_core * 0.90;
                        r += (fr - r) * ca;
                        g += (fg_c - g) * ca;
                        b += (fb - b) * ca;
                    }
                }
            }
        }

        // 2. Multi-scale luminous optical bloom behind the 5 crystal bars
        if variant != IconVariant::AdaptiveMono {
            for i in 0..5 {
                let dx = x - BAR_X[i];
                let span = BAR_HH[i] - BAR_R;
                let dy = (y - 32.0).abs() - span;
                let bd = dx.hypot(dy.max(0.0)) - BAR_R;
                if bd > -(inv * 0.55).max(0.5) && bd < 10.5 {
                    let d_pos = bd.max(0.0);
                    let tight = (-(d_pos / 2.0).powi(2)).exp() * 0.34;
                    let wide = (-(d_pos / 6.5).powi(2)).exp() * 0.14;
                    let halo = tight + wide;
                    let (cr, cg, cb) = BAR_COL[i];
                    if fg_only {
                        blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, cr, cg, cb, (halo * 0.56).min(0.68));
                    } else {
                        r += cr * halo * 0.74;
                        g += cg * halo * 0.74;
                        b += cb * halo * 0.74;
                    }
                }
            }
        }

        // 3. Five sculpted 3D optical-crystal harmonic bars (razor-clean beveled quartz/sapphire — zero stripes!)
        for i in 0..5 {
            let dx = x - BAR_X[i];
            let span = BAR_HH[i] - BAR_R;
            let clamped_y = (y - 32.0).clamp(-span, span);
            let dy = (y - 32.0) - clamped_y;
            let dist = dx.hypot(dy);
            let bd = dist - BAR_R;
            let ba = (0.5 - bd / (inv * 1.05)).clamp(0.0, 1.0);
            if ba <= 0.0 {
                continue;
            }
            if variant == IconVariant::AdaptiveMono {
                fg_a = fg_a.max(ba);
                continue;
            }

            let (cr, cg, cb) = BAR_COL[i];
            let nx = (dx / BAR_R).clamp(-1.0, 1.0);
            let ny = (dy / BAR_R).clamp(-1.0, 1.0);
            let nz = (1.0 - (nx * nx + ny * ny)).max(0.0).sqrt();
            let u_bar = ((y - (32.0 - BAR_HH[i])) / (BAR_HH[i] * 2.0)).clamp(0.0, 1.0);

            // Translucent backlit jewel glass core (vibrant internal luminance, bright crystal walls!)
            let core_depth = 0.68 + 0.34 * (1.0 - nz).powf(0.85);
            // Studio directional shading across the cylindrical crystal body
            let ndotl = (nx * -0.58 + ny * -0.52 + nz * 0.63).clamp(0.0, 1.0);
            let body_shade = core_depth * (0.72 + 0.42 * ndotl + 0.14 * (1.0 - u_bar));

            // Neighbor-bar chromatic refraction tint (crystal picks up subtle hue from adjacent bars!)
            let (nr, ng, nb) = if nx < 0.0 && i > 0 {
                BAR_COL[i - 1]
            } else if nx > 0.0 && i < 4 {
                BAR_COL[i + 1]
            } else {
                (cr, cg, cb)
            };
            let refract_mix = (1.0 - nz).powf(1.6) * 0.34;
            let base_r = cr + (nr - cr) * refract_mix;
            let base_g = cg + (ng - cg) * refract_mix;
            let base_b = cb + (nb - cb) * refract_mix;

            let mut br = base_r * body_shade;
            let mut bg = base_g * body_shade;
            let mut bb = base_b * body_shade;

            // Razor-crisp vertical left-of-center optical specular reflection ribbon (clean blown-glass tube catch!)
            let ribbon = (-((nx + 0.36) / 0.24).powi(2)).exp()
                * smoothstep(0.95, 0.10, u_bar)
                * 0.58;

            // Thin bright Fresnel crystal glass rim right along the perimeter of each bar
            let edge_rim = smoothstep(0.62, 0.96, 1.0 - nz) * (0.48 + 0.36 * ndotl);

            // Crisp diamond crown specular glint on the top hemispherical dome
            let crown_spec = (nx * -0.30 + ny * -0.46 + nz * 0.84)
                .clamp(0.0, 1.0)
                .powf(22.0)
                * smoothstep(0.32, 0.0, u_bar)
                * 0.92;

            // Subtle sharp geometric diamond prism facet at upper third (clean angular crystal cut, no sine wave!)
            let y_top = y - (32.0 - BAR_HH[i] + BAR_R * 1.15);
            let diamond_cut = (-(dx.abs() * 0.72 + y_top.abs() * 0.48 - 1.55).abs() / 0.22)
                .exp()
                * smoothstep(4.5, 0.5, y_top.abs())
                * 0.34;

            // Subtle lower counter-bounce reflection at the bottom glass tip
            let bottom_bounce = (1.0 - nx.abs()).powf(2.0)
                * smoothstep(0.74, 0.98, u_bar)
                * 0.36;

            let white_boost = (ribbon + edge_rim * 0.68 + crown_spec + diamond_cut + bottom_bounce)
                .clamp(0.0, 0.95);
            br = (br + (255.0 - br) * white_boost).min(255.0);
            bg = (bg + (255.0 - bg) * white_boost).min(255.0);
            bb = (bb + (255.0 - bb) * white_boost).min(255.0);

            if fg_only {
                blend_src_over(&mut r, &mut g, &mut b, &mut fg_a, br, bg, bb, ba);
            } else {
                r += (br - r) * ba;
                g += (bg - g) * ba;
                b += (bb - b) * ba;
            }
        }
    }

    // 4. Razor-Crisp Blown-Obsidian Glass Rim & Chromatic Edge Bevel (non-adaptive)
    if !is_adaptive {
        // Tight, crisp specular glass rim (matches AetherDL's sleek dark blown-glass outline!)
        let bevel_band = (-((sdf + 0.72) / 0.44).powi(2)).exp();
        if bevel_band > 0.002 {
            let top_catch = (-bny).clamp(0.0, 1.0).powf(1.5);
            let side_catch = (1.0 - bny.abs()).powf(1.8) * 0.34;
            let bot_catch = bny.clamp(0.0, 1.0).powf(1.2);

            let rim_silver = (top_catch * 0.58 + side_catch * 0.32 + 0.08) * bevel_band;
            r += (216.0 - r) * rim_silver;
            g += (226.0 - g) * rim_silver;
            b += (250.0 - b) * rim_silver;

            // Delicate lower chromatic refraction bounce (Orchid left, Cyan right)
            let left_w = ((-bnx).clamp(0.0, 1.0) * 0.70 + 0.30) * (bot_catch * 0.85 + side_catch * 0.45);
            let right_w = (bnx.clamp(0.0, 1.0) * 0.70 + 0.30) * (bot_catch * 0.85 + side_catch * 0.45);
            let bounce_l = left_w * bevel_band * 0.50;
            let bounce_r = right_w * bevel_band * 0.50;
            r += (248.0 - r) * bounce_l + (48.0 - r) * bounce_r;
            g += (92.0 - g) * bounce_l + (202.0 - g) * bounce_r;
            b += (188.0 - b) * bounce_l + (255.0 - b) * bounce_r;
        }

        // Crisp 0.45px dark obsidian outer glass lip so Porcelain Light edges look razor-clean
        let outer_lip = (-((sdf + 0.14) / 0.28).powi(2)).exp() * 0.45;
        r *= 1.0 - outer_lip;
        g *= 1.0 - outer_lip;
        b *= 1.0 - outer_lip;
    }

    let alpha = if fg_only { fg_a } else { cov }.clamp(0.0, 1.0);
    (
        r.clamp(0.0, 255.0) * alpha,
        g.clamp(0.0, 255.0) * alpha,
        b.clamp(0.0, 255.0) * alpha,
        alpha,
    )
}

/// Render any Desktop/Windows/Android variant of the Optical Harmonic Prism icon into straight RGBA8.
/// Uses 2x2 supersampling for razor-sharp glass bevels and crystal facets at every size.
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
    // Adaptive 108dp canvas: 70dp scaled viewport fills Android's 66-72dp launcher mask boldly!
    let adaptive_span = 70.0f32;
    let adaptive_margin = (108.0 - adaptive_span) * 0.5;
    let inv = if is_adaptive {
        (108.0 / (s as f32)) * (64.0 / adaptive_span)
    } else {
        64.0 / (s as f32)
    };

    const OFFSETS: [(f32, f32); 4] = [
        (0.25, 0.25),
        (0.75, 0.25),
        (0.25, 0.75),
        (0.75, 0.75),
    ];

    for py in 0..s {
        for px in 0..s {
            let mut pr = 0.0f32;
            let mut pg = 0.0f32;
            let mut pb = 0.0f32;
            let mut pa = 0.0f32;

            for &(ox, oy) in &OFFSETS {
                let (ax, ay, x, y) = if is_adaptive {
                    let ax = (px as f32 + ox) * 108.0 / (s as f32);
                    let ay = (py as f32 + oy) * 108.0 / (s as f32);
                    (
                        ax,
                        ay,
                        (ax - adaptive_margin) * (64.0 / adaptive_span),
                        (ay - adaptive_margin) * (64.0 / adaptive_span),
                    )
                } else {
                    let x = (px as f32 + ox) * inv;
                    let y = (py as f32 + oy) * inv;
                    (x, y, x, y)
                };
                let (sr, sg, sb, sa) = sample_icon(x, y, ax, ay, inv, s as u32, variant);
                pr += sr;
                pg += sg;
                pb += sb;
                pa += sa;
            }

            let alpha = (pa * 0.25).clamp(0.0, 1.0);
            let a_byte = (alpha * 255.0).round() as u8;
            if a_byte == 0 {
                continue;
            }
            let unpremul = 1.0 / (pa.max(1e-5));
            let idx = (py * s + px) * 4;
            rgba[idx] = (pr * unpremul).clamp(0.0, 255.0).round() as u8;
            rgba[idx + 1] = (pg * unpremul).clamp(0.0, 255.0).round() as u8;
            rgba[idx + 2] = (pb * unpremul).clamp(0.0, 255.0).round() as u8;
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
