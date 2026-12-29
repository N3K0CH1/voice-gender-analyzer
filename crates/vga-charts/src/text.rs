//! Crisp multi-script (UTF-8 / Latin / Cyrillic / CJK) anti-aliased text rendering onto tiny-skia Pixmaps
//! using `parley 0.12` + `fontique 0.12` + `swash 0.2` — sharing Slint 1.19's exact text stack with
//! zero duplicate fontdb/harfrust/cosmic-text bloat and lock-free `thread_local!` glyph caching.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use parley::fontique::{Blob, Collection, CollectionOptions, SourceCache, SourceCacheOptions};
use parley::layout::PositionedLayoutItem;
use parley::style::{FontFamily, FontWeight, LineHeight, OverflowWrap, StyleProperty};
use parley::{FontContext, Layout, LayoutContext};
use swash::scale::image::Content;
use swash::scale::{Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Format, Vector};
use swash::FontRef;
use tiny_skia::{Color, Pixmap};

use crate::palette::{Canvas, Rgb, ThemePalette};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct GlyphKey {
    font_id: u64,
    font_index: u32,
    glyph_id: u16,
    size_q: u16,
    faux_bold: bool,
    sub_x: i8,
    coords_hash: u64,
}

struct CachedGlyph {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    is_color: bool,
    is_premul: bool,
    data: Vec<u8>,
}

struct ThreadTextEngine {
    font_cx: FontContext,
    layout_cx: LayoutContext<[u8; 4]>,
    scale_cx: ScaleContext,
    layout: Layout<[u8; 4]>,
    glyph_cache: HashMap<GlyphKey, Option<CachedGlyph>>,
    coords_buf: Vec<i16>,
}

static SHARED_FONTS: OnceLock<Mutex<FontContext>> = OnceLock::new();

fn clone_shared_font_context() -> FontContext {
    let lock = SHARED_FONTS.get_or_init(|| {
        let mut collection = Collection::new(CollectionOptions {
            shared: true,
            system_fonts: true,
        });
        // Register our bundled SIL OFL 1.1 typography triad so charts & PNG report cards
        // match Slint pixel-for-pixel across Linux, Windows, macOS & Android (with OS fallback for CJK).
        collection.register_fonts(Blob::new(Arc::new(vga_tokens::FONT_INTER_BYTES)), None);
        collection.register_fonts(Blob::new(Arc::new(vga_tokens::FONT_SPACE_GROTESK_BYTES)), None);
        collection.register_fonts(Blob::new(Arc::new(vga_tokens::FONT_JETBRAINS_MONO_BYTES)), None);
        #[cfg(target_os = "android")]
        {
            use parley::fontique::{FamilyId, GenericFamily, Script};

            fn ensure_families(
                collection: &mut Collection,
                names: &[&str],
                path: &str,
            ) -> Vec<FamilyId> {
                let existing: Vec<FamilyId> =
                    names.iter().filter_map(|n| collection.family_id(n)).collect();
                if !existing.is_empty() {
                    return existing;
                }
                if let Ok(bytes) = std::fs::read(path) {
                    let registered = collection.register_fonts(Blob::new(Arc::new(bytes)), None);
                    let mut ids = Vec::with_capacity(registered.len());
                    for (fid, _) in registered {
                        if !ids.contains(&fid) {
                            ids.push(fid);
                        }
                    }
                    return ids;
                }
                Vec::new()
            }

            let cjk = ensure_families(
                &mut collection,
                &[
                    "Noto Sans CJK JP",
                    "Noto Sans CJK SC",
                    "Noto Sans CJK KR",
                    "Noto Sans CJK TC",
                ],
                "/system/fonts/NotoSansCJK-Regular.ttc",
            );
            if !cjk.is_empty() {
                for tag in [*b"Hani", *b"Hira", *b"Kana", *b"Hang"] {
                    collection.append_fallbacks(Script::from_bytes(tag), cjk.iter().copied());
                }
                collection.append_generic_families(GenericFamily::SansSerif, cjk.iter().copied());
            }

            let arab = ensure_families(
                &mut collection,
                &["Noto Naskh Arabic"],
                "/system/fonts/NotoNaskhArabic-Regular.ttf",
            );
            if !arab.is_empty() {
                collection.append_fallbacks(Script::from_bytes(*b"Arab"), arab.iter().copied());
                collection.append_generic_families(GenericFamily::SansSerif, arab.iter().copied());
            }

            let syms = ensure_families(
                &mut collection,
                &["Noto Sans Symbols 2", "Noto Sans Symbols"],
                "/system/fonts/NotoSansSymbols2-Regular.ttf",
            );
            if !syms.is_empty() {
                collection.append_generic_families(GenericFamily::SansSerif, syms.iter().copied());
            }
        }
        Mutex::new(FontContext {
            collection,
            source_cache: SourceCache::new(SourceCacheOptions { shared: true }),
        })
    });
    let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

thread_local! {
    static ENGINE: RefCell<ThreadTextEngine> = RefCell::new(ThreadTextEngine {
        font_cx: clone_shared_font_context(),
        layout_cx: LayoutContext::new(),
        scale_cx: ScaleContext::new(),
        layout: Layout::new(),
        glyph_cache: HashMap::with_capacity(512),
        coords_buf: Vec::with_capacity(8),
    });
}

fn with_engine<R>(f: impl FnOnce(&mut ThreadTextEngine) -> R) -> R {
    ENGINE.with(|cell| {
        let mut eng = cell.borrow_mut();
        f(&mut eng)
    })
}

#[derive(Clone, Copy, Debug)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    Ui,
    Display,
    Mono,
}

impl FontRole {
    fn family_css(self) -> &'static str {
        match self {
            Self::Ui => "'Inter', sans-serif",
            Self::Display => "'Space Grotesk', 'Inter', sans-serif",
            Self::Mono => "'JetBrains Mono', 'Inter', monospace, sans-serif",
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn shape_into_role(
    eng: &mut ThreadTextEngine,
    text: &str,
    font_size: f32,
    line_height_mult: f32,
    bold: bool,
    role: FontRole,
    max_advance: Option<f32>,
    wrap: bool,
) {
    let mut builder = eng
        .layout_cx
        .ranged_builder(&mut eng.font_cx, text, 1.0, true);
    builder.push_default(StyleProperty::FontFamily(FontFamily::from(
        role.family_css(),
    )));
    builder.push_default(StyleProperty::FontSize(font_size));
    builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
        line_height_mult,
    )));
    builder.push_default(StyleProperty::FontWeight(if bold {
        FontWeight::BOLD
    } else {
        FontWeight::NORMAL
    }));
    if wrap {
        builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
    }
    builder.build_into(&mut eng.layout, text);
    eng.layout.break_all_lines(if wrap { max_advance } else { None });
}

fn shape_into(
    eng: &mut ThreadTextEngine,
    text: &str,
    font_size: f32,
    line_height_mult: f32,
    bold: bool,
    max_advance: Option<f32>,
    wrap: bool,
) {
    shape_into_role(
        eng,
        text,
        font_size,
        line_height_mult,
        bold,
        FontRole::Ui,
        max_advance,
        wrap,
    );
}

#[allow(clippy::too_many_arguments)]
fn rasterize_glyph_cached<'a>(
    scale_cx: &mut ScaleContext,
    glyph_cache: &'a mut HashMap<GlyphKey, Option<CachedGlyph>>,
    font_data: &[u8],
    font_id: u64,
    font_index: u32,
    glyph_id: u16,
    font_size: f32,
    faux_bold: bool,
    coords: &[i16],
    sub_x: f32,
) -> Option<&'a CachedGlyph> {
    let q_sub = (sub_x * 4.0).round().clamp(-2.0, 2.0) as i8;
    let mut coords_hash = 0xcbf2_9ce4_8422_2325u64;
    for &c in coords {
        coords_hash ^= (c as u16) as u64;
        coords_hash = coords_hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let key = GlyphKey {
        font_id,
        font_index,
        glyph_id,
        size_q: (font_size * 4.0).round().clamp(1.0, 60000.0) as u16,
        faux_bold,
        sub_x: q_sub,
        coords_hash,
    };
    if glyph_cache.len() >= 4096 && !glyph_cache.contains_key(&key) {
        glyph_cache.clear();
    }
    glyph_cache
        .entry(key)
        .or_insert_with(|| {
            let font_ref = FontRef::from_index(font_data, font_index as usize)?;
            let mut scaler = scale_cx
                .builder(font_ref)
                .size(font_size)
                .hint(true)
                .normalized_coords(coords)
                .build();
            let mut renderer = Render::new(&[
                Source::ColorOutline(0),
                Source::ColorBitmap(StrikeWith::BestFit),
                Source::Outline,
            ]);
            renderer
                .format(Format::Alpha)
                .offset(Vector::new((q_sub as f32) * 0.25, 0.0));
            if faux_bold {
                renderer.embolden((font_size * 0.045).clamp(0.4, 1.8));
            }
            renderer.render(&mut scaler, glyph_id).map(|im| CachedGlyph {
                left: im.placement.left,
                top: im.placement.top,
                width: im.placement.width,
                height: im.placement.height,
                is_color: matches!(im.content, Content::Color),
                is_premul: matches!(im.source, Source::ColorOutline(_)),
                data: im.data,
            })
        })
        .as_ref()
}

#[allow(clippy::too_many_arguments)]
fn draw_shaped_layout(
    eng: &mut ThreadTextEngine,
    data: &mut [u8],
    pm_w: i32,
    pm_h: i32,
    origin_x: f32,
    origin_y: f32,
    max_w: f32,
    max_h: Option<f32>,
    color: Rgb,
    alpha: u8,
    align: TextAlign,
    clip_x1: Option<i32>,
) -> f32 {
    let ThreadTextEngine {
        layout,
        scale_cx,
        glyph_cache,
        coords_buf,
        ..
    } = eng;
    let mut total_h = 0.0f32;
    let max_y_clip = max_h.map(|mh| (origin_y + mh).round() as i32);

    for line in layout.lines() {
        let metrics = line.metrics();
        let line_bot = metrics.block_max_coord;
        if let Some(mh) = max_h {
            if line_bot > mh + 2.0 {
                break;
            }
        }
        total_h = line_bot;
        let line_w = metrics.advance;
        let x_off = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((max_w - line_w) * 0.5).max(0.0),
            TextAlign::Right => (max_w - line_w).max(0.0),
        };
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(grun) = item else {
                continue;
            };
            let run = grun.run();
            let font = run.font();
            let font_id = font.data.id();
            let font_index = font.index;
            let font_bytes: &[u8] = font.data.as_ref();
            let font_size = run.font_size();
            let faux_bold = run.synthesis().embolden();
            coords_buf.clear();
            coords_buf.extend(run.normalized_coords().iter().map(|nc| nc.to_bits()));

            for g in grun.positioned_glyphs() {
                let gx = origin_x + x_off + g.x;
                let gy = origin_y + g.y;
                let ix = gx.round();
                let sub_x = gx - ix;
                let Some(glyph) = rasterize_glyph_cached(
                    scale_cx,
                    glyph_cache,
                    font_bytes,
                    font_id,
                    font_index,
                    g.id as u16,
                    font_size,
                    faux_bold,
                    coords_buf,
                    sub_x,
                ) else {
                    continue;
                };
                if glyph.width == 0 || glyph.height == 0 {
                    continue;
                }
                let dst_x = (ix as i32).saturating_add(glyph.left);
                let dst_y = (gy.round() as i32).saturating_sub(glyph.top);
                blit_glyph_mask(
                    data,
                    pm_w,
                    pm_h,
                    dst_x,
                    dst_y,
                    glyph.width as i32,
                    glyph.height as i32,
                    &glyph.data,
                    glyph.is_color,
                    glyph.is_premul,
                    color.r,
                    color.g,
                    color.b,
                    alpha,
                    clip_x1,
                    max_y_clip,
                );
            }
        }
    }

    total_h
}

pub fn measure_text_width(text: &str, font_size: f32, bold: bool) -> f32 {
    measure_text_width_role(text, font_size, bold, FontRole::Ui)
}

pub fn measure_text_width_role(text: &str, font_size: f32, bold: bool, role: FontRole) -> f32 {
    if text.is_empty() || !font_size.is_finite() || font_size <= 0.0 {
        return 0.0;
    }
    with_engine(|eng| {
        shape_into_role(eng, text, font_size, 1.32, bold, role, None, false);
        eng.layout.width()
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
    draw_text_scaled(pm, 1.0, text, x, y, max_w, font_size, bold, color, 255, align, false);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_c(
    c: &mut Canvas<'_>,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    font_size: f32,
    bold: bool,
    color: Rgb,
    align: TextAlign,
) {
    draw_text_scaled(c.pm, c.scale, text, x, y, max_w, font_size, bold, color, 255, align, false);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_role_c(
    c: &mut Canvas<'_>,
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    font_size: f32,
    bold: bool,
    role: FontRole,
    color: Rgb,
    alpha: u8,
    align: TextAlign,
) {
    if text.is_empty()
        || alpha == 0
        || !c.scale.is_finite()
        || c.scale <= 0.0
        || !x.is_finite()
        || !y.is_finite()
        || !max_w.is_finite()
        || max_w <= 1.0
        || !font_size.is_finite()
        || font_size <= 0.0
    {
        return;
    }
    let s = c.scale.clamp(0.5, 4.0);
    let pm_w = c.pm.width() as i32;
    let pm_h = c.pm.height() as i32;
    let data = c.pm.data_mut();
    with_engine(|eng| {
        shape_into_role(eng, text, font_size * s, 1.28, bold, role, None, false);
        let _ = draw_shaped_layout(
            eng,
            data,
            pm_w,
            pm_h,
            x * s,
            y * s,
            max_w * s,
            None,
            color,
            alpha,
            align,
            Some(((x + max_w) * s + 1.0).round() as i32),
        );
    });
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
    draw_text_wrapped_scaled(pm, 1.0, text, x, y, max_w, max_h, font_size, bold, color)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_wrapped_scaled(
    pm: &mut Pixmap,
    scale: f32,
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
        || !scale.is_finite()
        || scale <= 0.0
        || !x.is_finite()
        || !y.is_finite()
        || !max_w.is_finite()
        || !max_h.is_finite()
        || !font_size.is_finite()
        || font_size <= 0.0
        || max_w <= 2.0
        || max_h <= 2.0
    {
        return 0.0;
    }
    let s = scale.clamp(0.5, 4.0);
    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let data = pm.data_mut();
    with_engine(|eng| {
        shape_into(eng, text, font_size * s, 1.36, bold, Some(max_w * s), true);
        let h_phys = draw_shaped_layout(
            eng,
            data,
            pm_w,
            pm_h,
            x * s,
            y * s,
            max_w * s,
            Some(max_h * s),
            color,
            255,
            TextAlign::Left,
            Some(((x + max_w) * s + 1.0).round() as i32),
        );
        h_phys / s
    })
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_scaled(
    pm: &mut Pixmap,
    scale: f32,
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
        || !scale.is_finite()
        || scale <= 0.0
        || !x.is_finite()
        || !y.is_finite()
        || !max_w.is_finite()
        || !font_size.is_finite()
        || font_size <= 0.0
        || max_w <= 1.0
        || alpha == 0
    {
        return;
    }
    let s = scale.clamp(0.5, 4.0);
    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let data = pm.data_mut();
    with_engine(|eng| {
        shape_into(eng, text, font_size * s, 1.32, bold, Some(max_w * s), wrap);
        let clip_x1 = Some(((x + max_w) * s + 1.0).round() as i32);
        let _ = draw_shaped_layout(
            eng,
            data,
            pm_w,
            pm_h,
            x * s,
            y * s,
            max_w * s,
            None,
            color,
            alpha,
            align,
            clip_x1,
        );
    });
}

#[inline]
fn div255(x: u32) -> u32 {
    (x + 128 + ((x + 128) >> 8)) >> 8
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn blit_glyph_mask(
    data: &mut [u8],
    pm_w: i32,
    pm_h: i32,
    dst_x: i32,
    dst_y: i32,
    gw: i32,
    gh: i32,
    src: &[u8],
    is_color: bool,
    is_premul: bool,
    sr: u8,
    sg: u8,
    sb: u8,
    alpha: u8,
    clip_x1: Option<i32>,
    clip_y1: Option<i32>,
) {
    let x_lim = clip_x1.map(|c| c.min(pm_w)).unwrap_or(pm_w);
    let y_lim = clip_y1.map(|c| c.min(pm_h)).unwrap_or(pm_h);
    let x0 = dst_x.max(0);
    let y0 = dst_y.max(0);
    let x1 = dst_x.saturating_add(gw).min(x_lim);
    let y1 = dst_y.saturating_add(gh).min(y_lim);
    if x0 >= x1 || y0 >= y1 {
        return;
    }

    for py in y0..y1 {
        let sy = (py - dst_y) as usize;
        let dst_row = (py as usize) * (pm_w as usize);
        let src_row = sy * (gw as usize);
        for px in x0..x1 {
            let sx = (px - dst_x) as usize;
            let (pr, pg, pb, sa) = if is_color {
                let si = (src_row + sx) * 4;
                if si + 3 >= src.len() {
                    continue;
                }
                let r0 = src[si] as u32;
                let g0 = src[si + 1] as u32;
                let b0 = src[si + 2] as u32;
                let a0 = src[si + 3] as u32;
                let sa = if alpha == 255 { a0 } else { div255(a0 * alpha as u32) };
                if sa == 0 {
                    continue;
                }
                if is_premul {
                    if alpha == 255 {
                        (r0, g0, b0, sa)
                    } else {
                        (
                            div255(r0 * alpha as u32),
                            div255(g0 * alpha as u32),
                            div255(b0 * alpha as u32),
                            sa,
                        )
                    }
                } else {
                    (div255(r0 * sa), div255(g0 * sa), div255(b0 * sa), sa)
                }
            } else {
                let si = src_row + sx;
                if si >= src.len() {
                    continue;
                }
                let cov = src[si] as u32;
                if cov == 0 {
                    continue;
                }
                let sa = if alpha == 255 {
                    cov
                } else {
                    div255(cov * alpha as u32)
                };
                if sa == 0 {
                    continue;
                }
                (
                    div255(sr as u32 * sa),
                    div255(sg as u32 * sa),
                    div255(sb as u32 * sa),
                    sa,
                )
            };
            let inv = 255 - sa;
            let idx = (dst_row + (px as usize)) * 4;
            let dr = data[idx] as u32;
            let dg = data[idx + 1] as u32;
            let db = data[idx + 2] as u32;
            let da = data[idx + 3] as u32;
            data[idx] = (pr + div255(dr * inv)).min(255) as u8;
            data[idx + 1] = (pg + div255(dg * inv)).min(255) as u8;
            data[idx + 2] = (pb + div255(db * inv)).min(255) as u8;
            data[idx + 3] = (sa + div255(da * inv)).min(255) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pill_badge_clamped_c(
    c: &mut Canvas<'_>,
    x: f32,
    y: f32,
    text: &str,
    font_size: f32,
    bg: Color,
    border: Option<Color>,
    fg: Rgb,
    pad_x: f32,
    h: f32,
    max_w: Option<f32>,
) -> f32 {
    let tw = measure_text_width(text, font_size, true);
    let raw_w = tw + pad_x * 2.0;
    let w = match max_w {
        Some(limit) if limit.is_finite() => raw_w.min(limit.max(pad_x * 2.0 + 4.0)),
        _ => raw_w,
    };
    let r = h * 0.5;
    c.fill_round_rect(x, y, w, h, r, bg);
    if let Some(bc) = border {
        c.stroke_round_rect(x, y, w, h, r, bc, 1.0);
    }
    let ty = y + (h - font_size * 1.25) * 0.5;
    let text_w = (w - pad_x * 2.0).max(4.0);
    draw_text_c(c, text, x + pad_x, ty, text_w, font_size, true, fg, TextAlign::Left);
    w
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pill_badge_c(
    c: &mut Canvas<'_>,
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
    draw_pill_badge_clamped_c(c, x, y, text, font_size, bg, border, fg, pad_x, h, None)
}

fn measure_wrapped_height_scaled(
    text: &str,
    max_w: f32,
    font_size: f32,
    bold: bool,
    scale: f32,
) -> f32 {
    if text.is_empty()
        || !max_w.is_finite()
        || max_w <= 2.0
        || !font_size.is_finite()
        || font_size <= 0.0
    {
        return 0.0;
    }
    let s = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    with_engine(|eng| {
        shape_into(eng, text, font_size * s, 1.36, bold, Some(max_w * s), true);
        (eng.layout.height() / s).max(font_size * 1.2)
    })
}

/// Draw a floating 2-line chart hover tooltip, automatically kept inside `(bound_x0..bound_x1, bound_y0..bound_y1)`.
#[allow(clippy::too_many_arguments)]
pub fn draw_tooltip_c(
    c: &mut Canvas<'_>,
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
    if !anchor_x.is_finite()
        || !anchor_y.is_finite()
        || !bound_x0.is_finite()
        || !bound_y0.is_finite()
        || !bound_x1.is_finite()
        || !bound_y1.is_finite()
    {
        return;
    }
    let w1 = measure_text_width(line1, 11.0, true);
    let w2 = if line2.is_empty() {
        0.0
    } else {
        measure_text_width(line2, 10.5, false)
    };
    let max_bw = (bound_x1 - bound_x0 - 8.0).max(40.0);
    let max_bh = (bound_y1 - bound_y0 - 8.0).max(26.0);
    let bw = (w1.max(w2) + 20.0).min(max_bw);
    let inner_w = (bw - 20.0).max(20.0);
    let l1_fs = if w1 > inner_w { 9.5 } else { 11.0 };
    let wrap_l2 = !line2.is_empty() && w2 > inner_w;
    let bh = if line2.is_empty() {
        26.0f32.min(max_bh)
    } else if wrap_l2 {
        let wh = measure_wrapped_height_scaled(line2, inner_w, 10.5, false, c.scale);
        (21.0 + wh + 7.0).max(42.0).min(max_bh)
    } else {
        42.0f32.min(max_bh)
    };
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

    let bg_top = if pal.high_contrast {
        pal.card_bg.opaque()
    } else if pal.dark {
        pal.card_bg.blend(Rgb::new(255, 255, 255), 0.08).color(246)
    } else {
        Rgb::new(255, 255, 255).color(250)
    };
    let bg_bot = if pal.high_contrast {
        pal.card_bg.opaque()
    } else if pal.dark {
        pal.win_bg.color(244)
    } else {
        pal.card_bg.blend(Rgb::new(236, 232, 224), 0.45).color(250)
    };
    if !pal.high_contrast {
        let sh_a = if pal.dark { 74 } else { 22 };
        c.fill_round_rect(tx, ty + 3.0, bw, bh, 8.0, Color::from_rgba8(0, 0, 0, sh_a));
        c.fill_round_rect(tx, ty + 1.5, bw, bh, 8.0, Color::from_rgba8(0, 0, 0, sh_a / 2));
    }
    if let Some(path) = crate::palette::rounded_rect_path(tx, ty, bw, bh, 8.0) {
        if let Some(shader) = tiny_skia::LinearGradient::new(
            tiny_skia::Point::from_xy(tx, ty),
            tiny_skia::Point::from_xy(tx, ty + bh),
            vec![
                tiny_skia::GradientStop::new(0.0, bg_top),
                tiny_skia::GradientStop::new(1.0, bg_bot),
            ],
            tiny_skia::SpreadMode::Pad,
            tiny_skia::Transform::identity(),
        ) {
            let paint = tiny_skia::Paint {
                shader,
                anti_alias: true,
                ..tiny_skia::Paint::default()
            };
            c.pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, c.xform(), None);
        } else {
            c.fill_round_rect(tx, ty, bw, bh, 8.0, bg_top);
        }
    }
    c.stroke_round_rect(
        tx,
        ty,
        bw,
        bh,
        8.0,
        if pal.high_contrast {
            pal.card_border.opaque()
        } else {
            pal.primary_bg.color(195)
        },
        1.2,
    );
    if !pal.high_contrast {
        let spec_a = if pal.dark { 62 } else { 225 };
        c.draw_line(
            tx + 7.0,
            ty + 1.0,
            tx + bw - 7.0,
            ty + 1.0,
            Color::from_rgba8(255, 255, 255, spec_a),
            1.0,
        );
    }
    draw_text_role_c(c, line1, tx + 10.0, ty + 5.0, bw - 16.0, l1_fs, true, FontRole::Ui, pal.text, 255, TextAlign::Left);
    if !line2.is_empty() {
        let l2_max_h = (bh - 25.0).max(0.0);
        if wrap_l2 || bh < 36.0 {
            if l2_max_h > 2.0 {
                draw_text_wrapped_scaled(
                    c.pm,
                    c.scale,
                    line2,
                    tx + 10.0,
                    ty + 21.0,
                    inner_w,
                    l2_max_h,
                    10.5,
                    false,
                    pal.muted,
                );
            }
        } else {
            draw_text_c(
                c,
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
}
