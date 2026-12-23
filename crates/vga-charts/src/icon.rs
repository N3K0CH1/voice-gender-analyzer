//! Procedural high-resolution SDF Studio App Icon matching v1.5.4 pixel-for-pixel.

/// Render the Voice Gender & Acoustic Analyzer SDF studio icon into straight RGBA8 bytes (`size x size`).
pub fn render_studio_icon_rgba(size: u32) -> Vec<u8> {
    let s = size.clamp(16, 1024) as usize;
    let mut rgba = vec![0u8; s * s * 4];
    let inv = 64.0 / (s as f32);

    const BAR_X: [f32; 5] = [19.0, 25.5, 32.0, 38.5, 45.0];
    const BAR_HH: [f32; 5] = [6.8, 13.4, 19.2, 13.4, 6.8];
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

            // Base vertical dark-indigo gradient (#161A2E -> #0A0C16)
            let tv = (y / 64.0).clamp(0.0, 1.0);
            let mut r = 22.0 + (10.0 - 22.0) * tv;
            let mut g = 26.0 + (12.0 - 26.0) * tv;
            let mut b = 46.0 + (22.0 - 46.0) * tv;

            // Ambient pink top-left, blue bottom-right, violet center glows
            let d_f = ((x - 16.0).hypot(y - 16.0) / 36.0).min(1.0);
            let gf = (1.0 - d_f) * (1.0 - d_f) * 0.44;
            r += (244.0 - r) * gf;
            g += (92.0 - g) * gf;
            b += (174.0 - b) * gf;

            let d_m = ((x - 48.0).hypot(y - 48.0) / 36.0).min(1.0);
            let gm = (1.0 - d_m) * (1.0 - d_m) * 0.44;
            r += (56.0 - r) * gm;
            g += (162.0 - g) * gm;
            b += (255.0 - b) * gm;

            let d_c = ((x - 32.0).hypot(y - 32.0) / 28.0).min(1.0);
            let gc = (1.0 - d_c) * (1.0 - d_c) * 0.24;
            r += (139.0 - r) * gc;
            g += (92.0 - g) * gc;
            b += (246.0 - b) * gc;

            // Subtle inner acoustic ring (r=24.4)
            let rad = (x - 32.0).hypot(y - 32.0);
            let ring_d = (rad - 24.4).abs() - 0.55;
            let ring_a = (0.5 - ring_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.16;
            r += (220.0 - r) * ring_a;
            g += (228.0 - g) * ring_a;
            b += (255.0 - b) * ring_a;

            // Optional curved left pink & right cyan arcs when size >= 26
            if size >= 26 {
                let ang = (y - 32.0).atan2(x - 32.0);
                let arc_d = (rad - 21.8).abs() - 0.85;
                let arc_a = (0.5 - arc_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.50;
                if arc_a > 0.0 {
                    if ang.abs() > 2.25 {
                        r += (244.0 - r) * arc_a;
                        g += (114.0 - g) * arc_a;
                        b += (182.0 - b) * arc_a;
                    } else if ang.abs() < 0.89 {
                        r += (86.0 - r) * arc_a;
                        g += (174.0 - g) * arc_a;
                        b += (254.0 - b) * arc_a;
                    }
                }
            }

            // 5 vertical capsule spectrum bars
            for i in 0..5 {
                let bx = (x - BAR_X[i]).abs();
                let by = ((y - 32.0).abs() - (BAR_HH[i] - 2.0)).max(0.0);
                let bd = bx.hypot(by) - 2.05;
                let ba = (0.5 - bd / (inv * 1.05)).clamp(0.0, 1.0);
                if ba > 0.0 {
                    let (cr, cg, cb) = BAR_COL[i];
                    let spec = (1.0 - ((y - (32.0 - BAR_HH[i])) / (BAR_HH[i] * 2.0)).clamp(0.0, 1.0))
                        * 0.22;
                    let br = (cr + (255.0 - cr) * spec).min(255.0);
                    let bg = (cg + (255.0 - cg) * spec).min(255.0);
                    let bb = (cb + (255.0 - cb) * spec).min(255.0);
                    r += (br - r) * ba;
                    g += (bg - g) * ba;
                    b += (bb - b) * ba;
                }
            }

            // Diagonal pink -> violet -> blue rim
            let rim_d = (sdf + 1.0).abs() - 0.9;
            let rim_a = (0.5 - rim_d / (inv * 1.1)).clamp(0.0, 1.0) * 0.88;
            if rim_a > 0.0 {
                let td = ((x + y) / 128.0).clamp(0.0, 1.0);
                let (rr, rg, rb) = if td < 0.5 {
                    let u = td * 2.0;
                    (244.0 + (139.0 - 244.0) * u, 114.0 + (92.0 - 114.0) * u, 182.0 + (246.0 - 182.0) * u)
                } else {
                    let u = (td - 0.5) * 2.0;
                    (139.0 + (86.0 - 139.0) * u, 92.0 + (174.0 - 92.0) * u, 246.0 + (254.0 - 246.0) * u)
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
