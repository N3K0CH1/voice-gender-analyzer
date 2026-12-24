//! Procedural high-resolution glossy SDF Studio App Icon matching v1.5.4 aesthetics
//! with true transparent RGBA rounded squircle corners, luminous bar bloom, and glossy top highlights.

/// Render the Voice Gender & Acoustic Analyzer SDF studio icon into straight RGBA8 bytes (`size x size`).
/// Outer corners outside the rounded squircle have exact alpha `0` (fully transparent).
pub fn render_studio_icon_rgba(size: u32) -> Vec<u8> {
    let s = size.clamp(16, 1024) as usize;
    let mut rgba = vec![0u8; s * s * 4];
    let inv = 64.0 / (s as f32);

    const BAR_X: [f32; 5] = [19.0, 25.5, 32.0, 38.5, 45.0];
    const BAR_HH: [f32; 5] = [7.2, 13.8, 19.6, 13.8, 7.2];
    const BAR_COL: [(f32, f32, f32); 5] = [
        (244.0, 114.0, 182.0), // female pink
        (178.0, 110.0, 238.0), // violet
        (78.0, 222.0, 186.0),  // studio mint
        (114.0, 132.0, 246.0), // indigo
        (86.0, 174.0, 254.0),  // male cyan-blue
    ];

    for py in 0..s {
        let y = (py as f32 + 0.5) * inv;
        for px in 0..s {
            let x = (px as f32 + 0.5) * inv;
            let dx = (x - 32.0).abs() - (29.8 - 15.0);
            let dy = (y - 32.0).abs() - (29.8 - 15.0);
            let qx = dx.max(0.0);
            let qy = dy.max(0.0);
            let sdf = (qx * qx + qy * qy).sqrt() + dx.max(dy).min(0.0) - 15.0;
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

            // Subtle upper-half glass specular sheen inside squircle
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

            // Luminous curved left pink & right cyan arcs when size >= 24
            if size >= 24 {
                let ang = (y - 32.0).atan2(x - 32.0);
                let arc_d = (rad - 21.8).abs() - 0.95;
                let arc_bloom = (1.0 - ((rad - 21.8).abs() / 4.2).min(1.0)).powi(2) * 0.24;
                let arc_a = (0.5 - arc_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.72;
                let tot_a = (arc_a + arc_bloom).min(0.88);
                if tot_a > 0.0 {
                    if ang.abs() > 2.22 {
                        r += (250.0 - r) * tot_a;
                        g += (130.0 - g) * tot_a;
                        b += (196.0 - b) * tot_a;
                    } else if ang.abs() < 0.92 {
                        r += (108.0 - r) * tot_a;
                        g += (192.0 - g) * tot_a;
                        b += (255.0 - b) * tot_a;
                    }
                }
            }

            // Soft additive bloom halo behind the 5 vertical spectrum bars
            for i in 0..5 {
                let bx = (x - BAR_X[i]).abs();
                let by = ((y - 32.0).abs() - (BAR_HH[i] - 2.0)).max(0.0);
                let bd = bx.hypot(by) - 2.05;
                if bd > 0.0 && bd < 6.0 {
                    let halo = (1.0 - bd / 6.0).powi(2) * 0.28;
                    let (cr, cg, cb) = BAR_COL[i];
                    r += cr * halo * 0.65;
                    g += cg * halo * 0.65;
                    b += cb * halo * 0.65;
                }
            }

            // 5 glossy vertical capsule spectrum bars with top-white highlight gradient
            for i in 0..5 {
                let bx = (x - BAR_X[i]).abs();
                let by = ((y - 32.0).abs() - (BAR_HH[i] - 2.0)).max(0.0);
                let bd = bx.hypot(by) - 2.15;
                let ba = (0.5 - bd / (inv * 1.05)).clamp(0.0, 1.0);
                if ba > 0.0 {
                    let (cr, cg, cb) = BAR_COL[i];
                    // Top-to-bottom glossy highlight (bright specular cap -> saturated body -> slightly deeper base)
                    let u_bar = ((y - (32.0 - BAR_HH[i])) / (BAR_HH[i] * 2.0)).clamp(0.0, 1.0);
                    let top_spec = (1.0 - u_bar).powf(1.8) * 0.56;
                    let center_ridge = (1.0 - (bx / 2.2).min(1.0)).powi(2) * 0.16;
                    let gloss = (top_spec + center_ridge).min(0.68);
                    let shade = 0.86 + 0.14 * (1.0 - u_bar);
                    let br = (cr * shade + (255.0 - cr * shade) * gloss).min(255.0);
                    let bg = (cg * shade + (255.0 - cg * shade) * gloss).min(255.0);
                    let bb = (cb * shade + (255.0 - cb * shade) * gloss).min(255.0);
                    r += (br - r) * ba;
                    g += (bg - g) * ba;
                    b += (bb - b) * ba;
                }
            }

            // Luminous diagonal pink -> violet -> blue studio rim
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

            let idx = (py * s + px) * 4;
            rgba[idx] = r.clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = (cov * 255.0).round() as u8;
        }
    }
    rgba
}
