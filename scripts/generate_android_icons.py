#!/usr/bin/env python3
"""Generate crisp studio-radiance Android launcher, adaptive (bg + fg), and Material You monochrome icons."""
import math
import pathlib
from PIL import Image


def clamp01(v: float) -> float:
    return 0.0 if v < 0.0 else (1.0 if v > 1.0 else v)


def lerp_rgb(c0, c1, t: float):
    return (
        c0[0] + (c1[0] - c0[0]) * t,
        c0[1] + (c1[1] - c0[1]) * t,
        c0[2] + (c1[2] - c0[2]) * t,
    )


def blend_rgb(dst, src, a: float):
    a = clamp01(a)
    ia = 1.0 - a
    return (dst[0] * ia + src[0] * a, dst[1] * ia + src[1] * a, dst[2] * ia + src[2] * a)


def add_glow(dst, src, a: float):
    a = clamp01(a)
    return (
        255.0 - (255.0 - dst[0]) * (1.0 - (src[0] / 255.0) * a),
        255.0 - (255.0 - dst[1]) * (1.0 - (src[1] / 255.0) * a),
        255.0 - (255.0 - dst[2]) * (1.0 - (src[2] / 255.0) * a),
    )


def sd_rrect(px: float, py: float, cx: float, cy: float, hx: float, hy: float, r: float) -> float:
    qx = abs(px - cx) - hx + r
    qy = abs(py - cy) - hy + r
    ox = max(qx, 0.0)
    oy = max(qy, 0.0)
    return math.hypot(ox, oy) + min(max(qx, qy), 0.0) - r


BARS = (
    (18.6, 2.20,  6.8, (255.0, 154.0, 212.0), (236.0,  64.0, 150.0), (255.0,  77.0, 166.0)),
    (25.3, 2.20, 13.4, (245.0, 182.0, 255.0), (168.0,  85.0, 247.0), (192.0, 110.0, 255.0)),
    (32.0, 2.45, 19.2, (245.0, 255.0, 252.0), ( 45.0, 212.0, 191.0), ( 89.0, 232.0, 198.0)),
    (38.7, 2.20, 13.4, (172.0, 220.0, 255.0), ( 99.0, 102.0, 241.0), ( 96.0, 165.0, 250.0)),
    (45.4, 2.20,  6.8, (132.0, 216.0, 255.0), ( 37.0, 104.0, 238.0), ( 56.0, 189.0, 248.0)),
)
ARCS = (
    (-1.0, (246.0,  88.0, 170.0), (255.0, 192.0, 228.0), (255.0,  77.0, 166.0)),
    (+1.0, ( 52.0, 164.0, 255.0), (188.0, 234.0, 255.0), ( 56.0, 189.0, 248.0)),
)


def render_icon(size: int, mode: str) -> Image.Image:
    """
    mode:
      - 'legacy_squircle' : legacy mipmap ic_launcher.png
      - 'legacy_round'    : legacy mipmap ic_launcher_round.png
      - 'adaptive_bg'     : 108dp full-bleed studio radiance background
      - 'adaptive_fg'     : 108dp luminous resonance arcs + 5 voice capsules foreground
      - 'adaptive_mono'   : 108dp white monochrome foreground for Android 13+ themed icons
    """
    ss = 2 if size <= 162 else 1
    W = size * ss
    is_adaptive = mode.startswith("adaptive_")
    half_ang = 0.52
    sc_x = math.cos(half_ang)
    sc_y = math.sin(half_ang)

    buf = bytearray(W * W * 4)
    for yi in range(W):
        if is_adaptive:
            ay = (yi + 0.5) * 108.0 / W
            y = (ay - 24.0) * (64.0 / 60.0)
            aa = 0.85 * (108.0 / W) * (64.0 / 60.0)
        else:
            px_scale = W / 64.0
            y = (yi + 0.5) / px_scale
            aa = 0.85 / px_scale

        row_off = yi * W * 4
        for xi in range(W):
            if is_adaptive:
                ax = (xi + 0.5) * 108.0 / W
                x = (ax - 24.0) * (64.0 / 60.0)
            else:
                x = (xi + 0.5) * (64.0 / W)

            if mode in ("adaptive_fg", "adaptive_mono"):
                if not (-4.0 <= x <= 68.0 and -4.0 <= y <= 68.0):
                    continue
                fg_a = 0.0
                col = (255.0, 255.0, 255.0) if mode == "adaptive_mono" else (0.0, 0.0, 0.0)
            else:
                if is_adaptive:
                    d_outer = -100.0
                    cov = 1.0
                elif mode == "legacy_round":
                    d_outer = math.hypot(x - 32.0, y - 32.0) - 30.0
                    cov = clamp01(0.5 - d_outer / (2.0 * aa))
                else:
                    d_outer = sd_rrect(x, y, 32.0, 32.0, 29.8, 29.8, 15.0)
                    cov = clamp01(0.5 - d_outer / (2.0 * aa))

                if cov <= 0.001:
                    continue

                if is_adaptive:
                    vy = clamp01(ay / 108.0)
                    col = lerp_rgb((22.0, 26.0, 46.0), (10.0, 12.0, 22.0), vy)
                    dp = 1.0 - clamp01(math.hypot(ax - 28.0, ay - 30.0) / 62.0)
                    db_rad = 1.0 - clamp01(math.hypot(ax - 80.0, ay - 78.0) / 62.0)
                    dc = 1.0 - clamp01(math.hypot(ax - 54.0, ay - 54.0) / 38.0)
                else:
                    vy = clamp01(y / 64.0)
                    col = lerp_rgb((22.0, 26.0, 46.0), (10.0, 12.0, 22.0), vy)
                    dp = 1.0 - clamp01(math.hypot(x - 11.5, y - 13.0) / 43.0)
                    db_rad = 1.0 - clamp01(math.hypot(x - 52.5, y - 51.0) / 43.0)
                    dc = 1.0 - clamp01(math.hypot(x - 32.0, y - 32.0) / 26.0)

                col = add_glow(col, (255.0, 72.0, 160.0), dp * dp * 0.64)
                col = add_glow(col, (48.0, 164.0, 255.0), db_rad * db_rad * 0.64)
                col = add_glow(col, (139.0, 110.0, 255.0), dc * dc * 0.24)

                d_ring = abs(math.hypot(x - 32.0, y - 32.0) - 24.4)
                if d_ring < 1.0:
                    col = add_glow(col, (220.0, 232.0, 255.0), (1.0 - d_ring) * 0.08)

            if mode != "adaptive_bg" and -4.0 <= x <= 68.0 and -4.0 <= y <= 68.0:
                for side, arc_c0, arc_c1, arc_glow in ARCS:
                    dx = (x - 32.0) * side
                    dy = abs(y - 32.0)
                    ang = math.atan2(dy, dx)
                    if ang <= half_ang:
                        u_arc = ang / half_ang
                        ht = 1.30 * (1.0 - 0.38 * u_arc * u_arc)
                        d_arc = abs(math.hypot(dx, dy) - 24.4) - ht
                    else:
                        u_arc = 1.0
                        ht = 1.30 * 0.62
                        d_arc = math.hypot(dx - 24.4 * sc_x, dy - 24.4 * sc_y) - ht
                    if d_arc < 5.5:
                        u2 = u_arc * u_arc
                        aglow = math.exp(-max(0.0, d_arc) * 0.62) * 0.26 * (1.0 - 0.35 * u2)
                        acov = clamp01(0.5 - d_arc / (2.0 * aa)) * (1.0 - 0.12 * u2)
                        if mode == "adaptive_mono":
                            if acov > fg_a:
                                fg_a = acov
                        elif mode == "adaptive_fg":
                            a_tot = clamp01(acov + aglow * 0.45)
                            if a_tot > 0.002:
                                c_arc = lerp_rgb(arc_c1, arc_c0, u2)
                                out_a = fg_a + a_tot * (1.0 - fg_a)
                                col = (
                                    (col[0] * fg_a + c_arc[0] * a_tot * (1.0 - fg_a)) / out_a,
                                    (col[1] * fg_a + c_arc[1] * a_tot * (1.0 - fg_a)) / out_a,
                                    (col[2] * fg_a + c_arc[2] * a_tot * (1.0 - fg_a)) / out_a,
                                )
                                fg_a = out_a
                        else:
                            col = add_glow(col, arc_glow, aglow)
                            if acov > 0.0:
                                col = blend_rgb(col, lerp_rgb(arc_c1, arc_c0, u2), acov)

                for bx, bhw, bhh, c_top, c_bot, c_glow in BARS:
                    db = sd_rrect(x, y, bx, 32.0, bhw, bhh, bhw)
                    if db < 6.5:
                        bglow = math.exp(-max(0.0, db) * 0.55) * 0.28
                        bcov = clamp01(0.5 - db / (2.0 * aa))
                        if mode == "adaptive_mono":
                            if bcov > fg_a:
                                fg_a = bcov
                        elif mode == "adaptive_fg":
                            a_b = clamp01(bcov + bglow * 0.40)
                            if a_b > 0.002:
                                bt = clamp01((y - (32.0 - bhh)) / (2.0 * bhh))
                                bcol = lerp_rgb(c_top, c_bot, bt)
                                gleam = (1.0 - clamp01(bt / 0.35)) * (1.0 - clamp01(abs(x - bx) / bhw) * 0.5) * 0.28
                                bcol = blend_rgb(bcol, (255.0, 255.0, 255.0), gleam)
                                out_a = fg_a + a_b * (1.0 - fg_a)
                                col = (
                                    (col[0] * fg_a + bcol[0] * a_b * (1.0 - fg_a)) / out_a,
                                    (col[1] * fg_a + bcol[1] * a_b * (1.0 - fg_a)) / out_a,
                                    (col[2] * fg_a + bcol[2] * a_b * (1.0 - fg_a)) / out_a,
                                )
                                fg_a = out_a
                        else:
                            col = add_glow(col, c_glow, bglow)
                            if bcov > 0.0:
                                bt = clamp01((y - (32.0 - bhh)) / (2.0 * bhh))
                                bcol = lerp_rgb(c_top, c_bot, bt)
                                gleam = (1.0 - clamp01(bt / 0.35)) * (1.0 - clamp01(abs(x - bx) / bhw) * 0.5) * 0.28
                                bcol = blend_rgb(bcol, (255.0, 255.0, 255.0), gleam)
                                col = blend_rgb(col, bcol, bcov)

            if not is_adaptive:
                bw_half = 0.72
                d_rim = abs(d_outer + bw_half) - bw_half
                rim_cov = clamp01(0.5 - d_rim / (2.0 * aa))
                if rim_cov > 0.0:
                    gt = clamp01(((x - 3.0) + (y - 3.0) * 0.85) / 106.0)
                    if gt < 0.5:
                        rcol = lerp_rgb((252.0, 96.0, 174.0), (148.0, 112.0, 255.0), gt * 2.0)
                    else:
                        rcol = lerp_rgb((148.0, 112.0, 255.0), (62.0, 182.0, 255.0), (gt - 0.5) * 2.0)
                    top_spec = (1.0 - clamp01((y - 2.2) / 12.0)) * 0.38
                    rcol = blend_rgb(rcol, (255.0, 255.0, 255.0), top_spec)
                    col = blend_rgb(col, rcol, rim_cov * 0.88)

            idx = row_off + xi * 4
            if mode in ("adaptive_fg", "adaptive_mono"):
                a_byte = max(0, min(255, int(round(clamp01(fg_a) * 255.0))))
                if a_byte > 0:
                    buf[idx] = max(0, min(255, int(round(col[0]))))
                    buf[idx + 1] = max(0, min(255, int(round(col[1]))))
                    buf[idx + 2] = max(0, min(255, int(round(col[2]))))
                    buf[idx + 3] = a_byte
            else:
                a_byte = max(0, min(255, int(round(cov * 255.0))))
                buf[idx] = max(0, min(255, int(round(col[0]))))
                buf[idx + 1] = max(0, min(255, int(round(col[1]))))
                buf[idx + 2] = max(0, min(255, int(round(col[2]))))
                buf[idx + 3] = a_byte

    img = Image.frombytes("RGBA", (W, W), bytes(buf))
    if ss > 1:
        img = img.resize((size, size), Image.Resampling.LANCZOS)
    return img


def main() -> None:
    import sys
    here = pathlib.Path(__file__).resolve().parent
    if len(sys.argv) > 1:
        res_dir = pathlib.Path(sys.argv[1]).resolve()
    elif (here / "res").is_dir():
        res_dir = here / "res"
    elif (here.parent / "android" / "res").is_dir():
        res_dir = here.parent / "android" / "res"
    else:
        res_dir = here.parent / "app" / "src" / "main" / "res"
    densities = {
        "mdpi":    (48, 108),
        "hdpi":    (72, 162),
        "xhdpi":   (96, 216),
        "xxhdpi":  (144, 324),
        "xxxhdpi": (192, 432),
    }
    for dens, (legacy_px, adapt_px) in densities.items():
        mdir = res_dir / f"mipmap-{dens}"
        ddir = res_dir / f"drawable-{dens}"
        mdir.mkdir(parents=True, exist_ok=True)
        ddir.mkdir(parents=True, exist_ok=True)
        render_icon(legacy_px, "legacy_squircle").save(mdir / "ic_launcher.png")
        render_icon(legacy_px, "legacy_round").save(mdir / "ic_launcher_round.png")
        render_icon(adapt_px, "adaptive_bg").save(ddir / "ic_launcher_background.png")
        render_icon(adapt_px, "adaptive_fg").save(ddir / "ic_launcher_foreground.png")
        render_icon(adapt_px, "adaptive_mono").save(ddir / "ic_launcher_monochrome.png")

    anydpi = res_dir / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    adaptive_xml = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@drawable/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />
</adaptive-icon>
"""
    (anydpi / "ic_launcher.xml").write_text(adaptive_xml, encoding="utf-8")
    (anydpi / "ic_launcher_round.xml").write_text(adaptive_xml, encoding="utf-8")
    print("Generated Android studio radiance icons in", res_dir)


if __name__ == "__main__":
    main()
