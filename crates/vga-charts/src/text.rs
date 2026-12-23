//! Crisp multi-script (UTF-8 / Latin / Cyrillic / CJK) anti-aliased text rendering onto tiny-skia Pixmaps
//! using `cosmic-text` (system font discovery via fontdb + HarfBuzz shaping + swash rasterization).

use std::sync::{Mutex, OnceLock};

use cosmic_text::{
    Attrs, Buffer, Color as CtColor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap,
};
use tiny_skia::{Color, Pixmap};

use crate::palette::{fill_round_rect, stroke_round_rect, Rgb, ThemePalette};

struct TextEngine {
    font_system: FontSystem,
    swash_cache: SwashCache,
}

static TEXT_ENGINE: OnceLock<Mutex<TextEngine>> = OnceLock::new();

fn with_engine<R>(f: impl FnOnce(&mut TextEngine) -> R) -> R {
    let lock = TEXT_ENGINE.get_or_init(|| {
        Mutex::new(TextEngine {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
        })
    });
    let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

#[derive(Clone, Copy, Debug)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

pub fn measure_text_width(text: &str, font_size: f32, bold: bool) -> f32 {
    if text.is_empty() || !font_size.is_finite() || font_size <= 0.0 {
        return 0.0;
    }
    with_engine(|eng| {
        let line_h = (font_size * 1.32).max(font_size + 2.0);
        let mut buf = Buffer::new(&mut eng.font_system, Metrics::new(font_size, line_h));
        buf.set_size(Some(4096.0), Some(line_h * 2.0));
        let attrs = Attrs::new().family(Family::SansSerif).weight(if bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        });
        buf.set_text(text, &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(&mut eng.font_system, false);
        buf.layout_runs()
            .map(|run| run.line_w)
            .fold(0.0f32, f32::max)
    })
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text(
    pm: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    font_size: f32,
    bold: bool,
    color: Rgb,
    align: TextAlign,
) {
    draw_text_alpha(pm, text, x, y, max_w, font_size, bold, color, 255, align, false);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_wrapped(
    pm: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    max_h: f32,
    font_size: f32,
    bold: bool,
    color: Rgb,
) -> f32 {
    if text.is_empty()
        || !max_w.is_finite()
        || !max_h.is_finite()
        || !font_size.is_finite()
        || font_size <= 0.0
        || max_w <= 2.0
        || max_h <= 2.0
    {
        return 0.0;
    }
    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let data = pm.data_mut();

    with_engine(|eng| {
        let line_h = (font_size * 1.36).max(font_size + 3.0);
        let mut buf = Buffer::new(&mut eng.font_system, Metrics::new(font_size, line_h));
        buf.set_wrap(Wrap::WordOrGlyph);
        buf.set_size(Some(max_w), Some(max_h));
        let attrs = Attrs::new().family(Family::SansSerif).weight(if bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        });
        buf.set_text(text, &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(&mut eng.font_system, false);

        let ct_col = CtColor::rgba(color.r, color.g, color.b, 255);
        let mut total_h = 0.0f32;
        for run in buf.layout_runs() {
            if run.line_top + line_h > max_h + 2.0 {
                break;
            }
            total_h = run.line_top + line_h;
        }
        buf.draw(
            &mut eng.font_system,
            &mut eng.swash_cache,
            ct_col,
            |gx, gy, gw, gh, c| {
                if c.a() == 0 || gy as f32 >= max_h {
                    return;
                }
                blend_glyph_rect(
                    data,
                    pm_w,
                    pm_h,
                    (x.round() as i32).saturating_add(gx),
                    (y.round() as i32).saturating_add(gy),
                    gw as i32,
                    gh as i32,
                    c.r(),
                    c.g(),
                    c.b(),
                    c.a(),
                );
            },
        );
        total_h
    })
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_alpha(
    pm: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    font_size: f32,
    bold: bool,
    color: Rgb,
    alpha: u8,
    align: TextAlign,
    wrap: bool,
) {
    if text.is_empty()
        || !max_w.is_finite()
        || !font_size.is_finite()
        || font_size <= 0.0
        || max_w <= 1.0
        || alpha == 0
    {
        return;
    }
    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let data = pm.data_mut();

    with_engine(|eng| {
        let line_h = (font_size * 1.32).max(font_size + 2.0);
        let mut buf = Buffer::new(&mut eng.font_system, Metrics::new(font_size, line_h));
        buf.set_wrap(if wrap { Wrap::WordOrGlyph } else { Wrap::None });
        buf.set_size(Some(max_w), Some(line_h * 4.0));
        let attrs = Attrs::new().family(Family::SansSerif).weight(if bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        });
        buf.set_text(text, &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(&mut eng.font_system, false);

        let line_w = buf
            .layout_runs()
            .next()
            .map(|r| r.line_w)
            .unwrap_or(0.0);
        let x_off = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((max_w - line_w) * 0.5).max(0.0),
            TextAlign::Right => (max_w - line_w).max(0.0),
        };
        let base_x = (x + x_off).round() as i32;
        let base_y = y.round() as i32;
        let clip_x1 = (x + max_w + 1.0).round() as i32;

        let ct_col = CtColor::rgba(color.r, color.g, color.b, alpha);
        buf.draw(
            &mut eng.font_system,
            &mut eng.swash_cache,
            ct_col,
            |gx, gy, gw, gh, c| {
                if c.a() == 0 {
                    return;
                }
                let px = base_x.saturating_add(gx);
                if px >= clip_x1 {
                    return;
                }
                blend_glyph_rect(
                    data,
                    pm_w,
                    pm_h,
                    px,
                    base_y.saturating_add(gy),
                    gw as i32,
                    gh as i32,
                    c.r(),
                    c.g(),
                    c.b(),
                    c.a(),
                );
            },
        );
    });
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn blend_glyph_rect(
    data: &mut [u8],
    pm_w: i32,
    pm_h: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    sr: u8,
    sg: u8,
    sb: u8,
    sa: u8,
) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = x.saturating_add(w).min(pm_w);
    let y1 = y.saturating_add(h).min(pm_h);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    // tiny-skia Pixmap stores premultiplied RGBA8
    let a = (sa as u32) + 1;
    let inv = 256 - a;
    let pr = ((sr as u32) * a) >> 8;
    let pg = ((sg as u32) * a) >> 8;
    let pb = ((sb as u32) * a) >> 8;
    for py in y0..y1 {
        let row = (py as usize) * (pm_w as usize);
        for px in x0..x1 {
            let idx = (row + (px as usize)) * 4;
            let dr = data[idx] as u32;
            let dg = data[idx + 1] as u32;
            let db = data[idx + 2] as u32;
            let da = data[idx + 3] as u32;
            data[idx] = (pr + ((dr * inv) >> 8)).min(255) as u8;
            data[idx + 1] = (pg + ((dg * inv) >> 8)).min(255) as u8;
            data[idx + 2] = (pb + ((db * inv) >> 8)).min(255) as u8;
            data[idx + 3] = (sa as u32 + ((da * inv) >> 8)).min(255) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pill_badge(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    text: &str,
    font_size: f32,
    bg: Color,
    border: Option<Color>,
    fg: Rgb,
    pad_x: f32,
    h: f32,
) -> f32 {
    let tw = measure_text_width(text, font_size, true);
    let w = tw + pad_x * 2.0;
    let r = h * 0.5;
    fill_round_rect(pm, x, y, w, h, r, bg);
    if let Some(bc) = border {
        stroke_round_rect(pm, x, y, w, h, r, bc, 1.0);
    }
    let ty = y + (h - font_size * 1.25) * 0.5;
    draw_text(pm, text, x + pad_x, ty, tw + 4.0, font_size, true, fg, TextAlign::Left);
    w
}

/// Draw a floating 2-line chart hover tooltip, automatically kept inside `(bound_x0..bound_x1, bound_y0..bound_y1)`.
#[allow(clippy::too_many_arguments)]
pub fn draw_tooltip(
    pm: &mut Pixmap,
    pal: ThemePalette,
    anchor_x: f32,
    anchor_y: f32,
    bound_x0: f32,
    bound_y0: f32,
    bound_x1: f32,
    bound_y1: f32,
    line1: &str,
    line2: &str,
) {
    let w1 = measure_text_width(line1, 11.0, true);
    let w2 = if line2.is_empty() {
        0.0
    } else {
        measure_text_width(line2, 10.5, false)
    };
    let bw = w1.max(w2) + 20.0;
    let bh = if line2.is_empty() { 26.0 } else { 42.0 };
    let mut tx = anchor_x + 12.0;
    if tx + bw > bound_x1 - 6.0 {
        tx = anchor_x - bw - 12.0;
    }
    tx = tx.clamp(bound_x0 + 4.0, (bound_x1 - bw - 4.0).max(bound_x0 + 4.0));
    let mut ty = anchor_y - bh - 10.0;
    if ty < bound_y0 + 4.0 {
        ty = anchor_y + 12.0;
    }
    ty = ty.clamp(bound_y0 + 4.0, (bound_y1 - bh - 4.0).max(bound_y0 + 4.0));

    let bg = if pal.dark {
        pal.card_bg.color(242)
    } else {
        pal.card_bg.color(248)
    };
    fill_round_rect(pm, tx, ty, bw, bh, 6.0, bg);
    stroke_round_rect(pm, tx, ty, bw, bh, 6.0, pal.mint.opaque(), 1.2);
    draw_text(pm, line1, tx + 10.0, ty + 5.0, bw - 16.0, 11.0, true, pal.text, TextAlign::Left);
    if !line2.is_empty() {
        draw_text(
            pm,
            line2,
            tx + 10.0,
            ty + 21.0,
            bw - 16.0,
            10.5,
            false,
            pal.muted,
            TextAlign::Left,
        );
    }
}
