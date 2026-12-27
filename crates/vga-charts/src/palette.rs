//! Exact Dark & Light studio palettes and HiDPI-aware `tiny-skia` drawing primitives.

use std::cell::Cell;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, Rect, SpreadMode, Stroke, StrokeDash, Transform,
};

thread_local! {
    static HC_OVERRIDE: Cell<bool> = const { Cell::new(false) };
    static ATMO_OVERRIDE: Cell<u32> = const { Cell::new(0) };
}

/// Runs `f` with `ThemePalette::for_mode` resolving to `HC_DARK` / `HC_LIGHT` when `hc` is `true`.
/// Restores the previous thread-local value even if `f` unwinds.
pub fn with_high_contrast<R>(hc: bool, f: impl FnOnce() -> R) -> R {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            HC_OVERRIDE.with(|c| c.set(self.0));
        }
    }
    let prev = HC_OVERRIDE.with(|c| c.replace(hc));
    let _guard = Reset(prev);
    f()
}

/// Runs `f` with `ThemePalette::for_mode` tinting atmosphere chrome/accent colors (`primary_bg`,
/// `primary_hov`, `sum_border`) to the active `StudioAtmosphere` when not in High Contrast.
/// Restores the previous thread-local value even if `f` unwinds.
pub fn with_atmosphere<R>(atmo: vga_tokens::StudioAtmosphere, f: impl FnOnce() -> R) -> R {
    struct Reset(u32);
    impl Drop for Reset {
        fn drop(&mut self) {
            ATMO_OVERRIDE.with(|c| c.set(self.0));
        }
    }
    let prev = ATMO_OVERRIDE.with(|c| c.replace(atmo.index()));
    let _guard = Reset(prev);
    f()
}

#[derive(Clone, Copy, Debug)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn from_arr(a: [u8; 3]) -> Self {
        Self {
            r: a[0],
            g: a[1],
            b: a[2],
        }
    }

    pub fn blend(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        Self {
            r: (self.r as f32 * inv + other.r as f32 * t).round() as u8,
            g: (self.g as f32 * inv + other.g as f32 * t).round() as u8,
            b: (self.b as f32 * inv + other.b as f32 * t).round() as u8,
        }
    }

    pub fn color(self, a: u8) -> Color {
        Color::from_rgba8(self.r, self.g, self.b, a)
    }

    pub fn opaque(self) -> Color {
        Color::from_rgba8(self.r, self.g, self.b, 255)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub dark: bool,
    pub win_bg: Rgb,
    pub header_bg: Rgb,
    pub header_line: Rgb,
    pub card_bg: Rgb,
    pub card_border: Rgb,
    pub sum_bg: Rgb,
    pub sum_border: Rgb,
    pub chart_bg: Rgb,
    pub grid: Rgb,
    pub primary_bg: Rgb,
    pub primary_hov: Rgb,
    pub sec_bg: Rgb,
    pub sec_hov: Rgb,
    pub tab_act: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub female: Rgb,
    pub female_glow: Rgb,
    pub female_bg: Rgb,
    pub male: Rgb,
    pub male_glow: Rgb,
    pub male_bg: Rgb,
    pub iris_glow: Rgb,
    pub overlap: Rgb,
    pub overlap_bg: Rgb,
    pub purple_bg: Rgb,
    pub purple_txt: Rgb,
    pub mint: Rgb,
    pub green: Rgb,
    pub green_bg: Rgb,
    pub coral: Rgb,
    pub coral_bg: Rgb,
    pub needle: Rgb,
    pub nb_accent: Rgb,
    pub gold: Rgb,
    pub gold_hi: Rgb,
    pub high_contrast: bool,
}

impl ThemePalette {
    /// Obsidian Studio (Dark) — sourced directly from `vga-tokens` (`tokens.toml`).
    pub const DARK: Self = Self {
        dark: true,
        win_bg: Rgb::from_arr(vga_tokens::OBS_BG_BASE_U8),
        header_bg: Rgb::from_arr(vga_tokens::OBS_BG_ELEVATED_U8),
        header_line: Rgb::new(34, 40, 56),
        card_bg: Rgb::from_arr(vga_tokens::OBS_CARD_SOLID_U8),
        card_border: Rgb::new(36, 42, 58),
        sum_bg: Rgb::new(20, 24, 38),
        sum_border: Rgb::new(82, 86, 164),
        chart_bg: Rgb::from_arr(vga_tokens::OBS_CHART_BG_U8),
        grid: Rgb::from_arr(vga_tokens::OBS_GRID_LINE_U8),
        primary_bg: Rgb::from_arr(vga_tokens::PRISM_B_DARK_U8),
        primary_hov: Rgb::new(129, 140, 248),
        sec_bg: Rgb::new(26, 31, 44),
        sec_hov: Rgb::new(38, 45, 64),
        tab_act: Rgb::new(32, 38, 56),
        text: Rgb::from_arr(vga_tokens::OBS_TEXT_PRIMARY_U8),
        muted: Rgb::from_arr(vga_tokens::OBS_TEXT_SECONDARY_U8),
        female: Rgb::from_arr(vga_tokens::FEMALE_DARK_U8),
        female_glow: Rgb::from_arr(vga_tokens::FEMALE_GLOW_DARK_U8),
        female_bg: Rgb::from_arr(vga_tokens::FEMALE_BG_DARK_U8),
        male: Rgb::from_arr(vga_tokens::MALE_DARK_U8),
        male_glow: Rgb::from_arr(vga_tokens::MALE_GLOW_DARK_U8),
        male_bg: Rgb::from_arr(vga_tokens::MALE_BG_DARK_U8),
        iris_glow: Rgb::from_arr(vga_tokens::BALANCED_DARK_U8),
        overlap: Rgb::from_arr(vga_tokens::OVERLAP_DARK_U8),
        overlap_bg: Rgb::from_arr(vga_tokens::OVERLAP_BG_DARK_U8),
        purple_bg: Rgb::from_arr(vga_tokens::BALANCED_BG_DARK_U8),
        purple_txt: Rgb::from_arr(vga_tokens::BALANCED_DARK_U8),
        mint: Rgb::from_arr(vga_tokens::MINT_AC_DARK_U8),
        green: Rgb::from_arr(vga_tokens::EMERALD_DARK_U8),
        green_bg: Rgb::from_arr(vga_tokens::EMERALD_BG_DARK_U8),
        coral: Rgb::from_arr(vga_tokens::CORAL_DARK_U8),
        coral_bg: Rgb::from_arr(vga_tokens::CORAL_BG_DARK_U8),
        needle: Rgb::from_arr(vga_tokens::OBS_NEEDLE_U8),
        nb_accent: Rgb::from_arr(vga_tokens::BALANCED_DARK_U8),
        gold: Rgb::from_arr(vga_tokens::GOLD_DARK_U8),
        gold_hi: Rgb::from_arr(vga_tokens::GOLD_HI_DARK_U8),
        high_contrast: false,
    };

    /// Porcelain Paper (Light) — warm archival paper sourced directly from `vga-tokens`.
    pub const LIGHT: Self = Self {
        dark: false,
        win_bg: Rgb::from_arr(vga_tokens::POR_BG_BASE_U8),
        header_bg: Rgb::from_arr(vga_tokens::POR_BG_ELEVATED_U8),
        header_line: Rgb::new(224, 219, 207),
        card_bg: Rgb::from_arr(vga_tokens::POR_CARD_SOLID_U8),
        card_border: Rgb::new(212, 206, 194),
        sum_bg: Rgb::new(245, 242, 235),
        sum_border: Rgb::new(165, 162, 232),
        chart_bg: Rgb::from_arr(vga_tokens::POR_CHART_BG_U8),
        grid: Rgb::from_arr(vga_tokens::POR_GRID_LINE_U8),
        primary_bg: Rgb::from_arr(vga_tokens::PRISM_B_LIGHT_U8),
        primary_hov: Rgb::from_arr(vga_tokens::PRISM_B_DARK_U8),
        sec_bg: Rgb::new(238, 234, 224),
        sec_hov: Rgb::new(228, 223, 211),
        tab_act: Rgb::new(234, 232, 248),
        text: Rgb::from_arr(vga_tokens::POR_TEXT_PRIMARY_U8),
        muted: Rgb::from_arr(vga_tokens::POR_TEXT_SECONDARY_U8),
        female: Rgb::from_arr(vga_tokens::FEMALE_LIGHT_U8),
        female_glow: Rgb::from_arr(vga_tokens::FEMALE_GLOW_LIGHT_U8),
        female_bg: Rgb::from_arr(vga_tokens::FEMALE_BG_LIGHT_U8),
        male: Rgb::from_arr(vga_tokens::MALE_LIGHT_U8),
        male_glow: Rgb::from_arr(vga_tokens::MALE_GLOW_LIGHT_U8),
        male_bg: Rgb::from_arr(vga_tokens::MALE_BG_LIGHT_U8),
        iris_glow: Rgb::from_arr(vga_tokens::BALANCED_LIGHT_U8),
        overlap: Rgb::from_arr(vga_tokens::OVERLAP_LIGHT_U8),
        overlap_bg: Rgb::from_arr(vga_tokens::OVERLAP_BG_LIGHT_U8),
        purple_bg: Rgb::from_arr(vga_tokens::BALANCED_BG_LIGHT_U8),
        purple_txt: Rgb::from_arr(vga_tokens::BALANCED_LIGHT_U8),
        mint: Rgb::from_arr(vga_tokens::MINT_AC_LIGHT_U8),
        green: Rgb::from_arr(vga_tokens::EMERALD_LIGHT_U8),
        green_bg: Rgb::from_arr(vga_tokens::EMERALD_BG_LIGHT_U8),
        coral: Rgb::from_arr(vga_tokens::CORAL_LIGHT_U8),
        coral_bg: Rgb::from_arr(vga_tokens::CORAL_BG_LIGHT_U8),
        needle: Rgb::from_arr(vga_tokens::POR_NEEDLE_U8),
        nb_accent: Rgb::from_arr(vga_tokens::BALANCED_LIGHT_U8),
        gold: Rgb::from_arr(vga_tokens::GOLD_LIGHT_U8),
        gold_hi: Rgb::from_arr(vga_tokens::GOLD_HI_LIGHT_U8),
        high_contrast: false,
    };

    /// WCAG AAA High Contrast (Dark) — sourced directly from `vga-tokens` (`tokens.toml`).
    pub const HC_DARK: Self = Self {
        win_bg: Rgb::from_arr(vga_tokens::HC_DARK_BG_BASE_U8),
        header_bg: Rgb::from_arr(vga_tokens::HC_DARK_BG_ELEVATED_U8),
        card_bg: Rgb::from_arr(vga_tokens::HC_DARK_CHART_CARD_BG_U8),
        card_border: Rgb::from_arr(vga_tokens::HC_DARK_CHART_CARD_BORDER_U8),
        sum_bg: Rgb::from_arr(vga_tokens::HC_DARK_CHART_SUM_BG_U8),
        sum_border: Rgb::from_arr(vga_tokens::HC_DARK_CHART_SUM_BORDER_U8),
        chart_bg: Rgb::from_arr(vga_tokens::HC_DARK_CHART_BG_U8),
        grid: Rgb::from_arr(vga_tokens::HC_DARK_GRID_LINE_U8),
        text: Rgb::from_arr(vga_tokens::HC_DARK_TEXT_PRIMARY_U8),
        muted: Rgb::from_arr(vga_tokens::HC_DARK_TEXT_SECONDARY_U8),
        primary_bg: Rgb::from_arr(vga_tokens::HC_DARK_ACCENT_B_U8),
        needle: Rgb::from_arr(vga_tokens::HC_DARK_TEXT_PRIMARY_U8),
        female: Rgb::from_arr(vga_tokens::HC_DARK_FEMALE_U8),
        female_bg: Rgb::from_arr(vga_tokens::HC_DARK_FEMALE_BG_U8),
        male: Rgb::from_arr(vga_tokens::HC_DARK_MALE_U8),
        male_bg: Rgb::from_arr(vga_tokens::HC_DARK_MALE_BG_U8),
        purple_txt: Rgb::from_arr(vga_tokens::HC_DARK_BALANCED_U8),
        purple_bg: Rgb::from_arr(vga_tokens::HC_DARK_BALANCED_BG_U8),
        nb_accent: Rgb::from_arr(vga_tokens::HC_DARK_BALANCED_U8),
        overlap: Rgb::from_arr(vga_tokens::HC_DARK_OVERLAP_U8),
        overlap_bg: Rgb::from_arr(vga_tokens::HC_DARK_OVERLAP_BG_U8),
        mint: Rgb::from_arr(vga_tokens::HC_DARK_MINT_U8),
        green: Rgb::from_arr(vga_tokens::HC_DARK_EMERALD_U8),
        green_bg: Rgb::from_arr(vga_tokens::HC_DARK_EMERALD_BG_U8),
        coral: Rgb::from_arr(vga_tokens::HC_DARK_CORAL_U8),
        coral_bg: Rgb::from_arr(vga_tokens::HC_DARK_CORAL_BG_U8),
        gold: Rgb::from_arr(vga_tokens::HC_DARK_GOLD_U8),
        gold_hi: Rgb::from_arr(vga_tokens::HC_DARK_GOLD_HI_U8),
        high_contrast: true,
        ..Self::DARK
    };

    /// WCAG AAA High Contrast (Light) — sourced directly from `vga-tokens` (`tokens.toml`).
    pub const HC_LIGHT: Self = Self {
        win_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_BG_BASE_U8),
        header_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_CHROME_BG_U8),
        card_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_CHART_CARD_BG_U8),
        card_border: Rgb::from_arr(vga_tokens::HC_LIGHT_CHART_CARD_BORDER_U8),
        sum_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_CHART_SUM_BG_U8),
        sum_border: Rgb::from_arr(vga_tokens::HC_LIGHT_CHART_SUM_BORDER_U8),
        chart_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_CHART_BG_U8),
        grid: Rgb::from_arr(vga_tokens::HC_LIGHT_GRID_LINE_U8),
        text: Rgb::from_arr(vga_tokens::HC_LIGHT_TEXT_PRIMARY_U8),
        muted: Rgb::from_arr(vga_tokens::HC_LIGHT_TEXT_SECONDARY_U8),
        primary_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_ACCENT_B_U8),
        needle: Rgb::from_arr(vga_tokens::HC_LIGHT_TEXT_PRIMARY_U8),
        female: Rgb::from_arr(vga_tokens::HC_LIGHT_FEMALE_U8),
        female_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_FEMALE_BG_U8),
        male: Rgb::from_arr(vga_tokens::HC_LIGHT_MALE_U8),
        male_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_MALE_BG_U8),
        purple_txt: Rgb::from_arr(vga_tokens::HC_LIGHT_BALANCED_U8),
        purple_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_BALANCED_BG_U8),
        nb_accent: Rgb::from_arr(vga_tokens::HC_LIGHT_BALANCED_U8),
        overlap: Rgb::from_arr(vga_tokens::HC_LIGHT_OVERLAP_U8),
        overlap_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_OVERLAP_BG_U8),
        mint: Rgb::from_arr(vga_tokens::HC_LIGHT_MINT_U8),
        green: Rgb::from_arr(vga_tokens::HC_LIGHT_EMERALD_U8),
        green_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_EMERALD_BG_U8),
        coral: Rgb::from_arr(vga_tokens::HC_LIGHT_CORAL_U8),
        coral_bg: Rgb::from_arr(vga_tokens::HC_LIGHT_CORAL_BG_U8),
        gold: Rgb::from_arr(vga_tokens::HC_LIGHT_GOLD_U8),
        gold_hi: Rgb::from_arr(vga_tokens::HC_LIGHT_GOLD_HI_U8),
        high_contrast: true,
        ..Self::LIGHT
    };

    pub fn for_mode(dark: bool) -> Self {
        let hc = HC_OVERRIDE.with(|c| c.get());
        let mut pal = Self::for_mode_hc(dark, hc);
        if !hc {
            let atmo = vga_tokens::StudioAtmosphere::from_index(ATMO_OVERRIDE.with(|c| c.get()));
            let (aa, ab, _) = atmo.rgb_u8(dark);
            let ab_rgb = Rgb::from_arr(ab);
            let aa_rgb = Rgb::from_arr(aa);
            pal.primary_bg = ab_rgb;
            pal.primary_hov = ab_rgb.blend(aa_rgb, 0.35);
            pal.sum_border = if dark {
                pal.card_bg.blend(ab_rgb, 0.42)
            } else {
                pal.card_bg.blend(ab_rgb, 0.32)
            };
        }
        pal
    }

    pub const fn for_mode_hc(dark: bool, high_contrast: bool) -> Self {
        match (dark, high_contrast) {
            (true, true) => Self::HC_DARK,
            (false, true) => Self::HC_LIGHT,
            (true, false) => Self::DARK,
            (false, false) => Self::LIGHT,
        }
    }

    pub fn pitch_zone_color(self, hz: f64) -> Rgb {
        if hz >= 175.0 {
            self.female
        } else if hz <= 150.0 {
            self.male
        } else {
            self.overlap
        }
    }
}

/// HiDPI-aware logical-coordinate drawing target backed by a physical-pixel `tiny_skia::Pixmap`.
pub struct Canvas<'a> {
    pub pm: &'a mut Pixmap,
    pub scale: f32,
}

impl<'a> Canvas<'a> {
    #[inline]
    pub fn new(pm: &'a mut Pixmap, scale: f32) -> Self {
        let s = if scale.is_finite() {
            scale.clamp(0.5, 4.0)
        } else {
            1.0
        };
        Self { pm, scale: s }
    }

    #[inline]
    pub fn xform(&self) -> Transform {
        if (self.scale - 1.0).abs() < 1e-4 {
            Transform::identity()
        } else {
            Transform::from_scale(self.scale, self.scale)
        }
    }

    #[inline]
    pub fn fill_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: Color) {
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            self.pm
                .fill_path(&path, &paint, FillRule::Winding, self.xform(), None);
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn stroke_round_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        col: Color,
        width: f32,
    ) {
        if let Some(path) =
            rounded_rect_path(x + 0.5, y + 0.5, (w - 1.0).max(0.5), (h - 1.0).max(0.5), r)
        {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            let stroke = Stroke {
                width,
                ..Stroke::default()
            };
            self.pm.stroke_path(&path, &paint, &stroke, self.xform(), None);
        }
    }

    #[inline]
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: Color) {
        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            self.pm.fill_rect(rect, &paint, self.xform(), None);
        }
    }

    #[inline]
    pub fn draw_line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        col: Color,
        width: f32,
    ) {
        if !x0.is_finite() || !y0.is_finite() || !x1.is_finite() || !y1.is_finite() {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(x0, y0);
        pb.line_to(x1, y1);
        if let Some(path) = pb.finish() {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            let stroke = Stroke {
                width,
                line_cap: tiny_skia::LineCap::Round,
                line_join: tiny_skia::LineJoin::Round,
                ..Stroke::default()
            };
            self.pm.stroke_path(&path, &paint, &stroke, self.xform(), None);
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn draw_dashed_line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        col: Color,
        width: f32,
        dash_on: f32,
        dash_off: f32,
    ) {
        if !x0.is_finite() || !y0.is_finite() || !x1.is_finite() || !y1.is_finite() {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(x0, y0);
        pb.line_to(x1, y1);
        if let Some(path) = pb.finish() {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            let stroke = Stroke {
                width,
                dash: StrokeDash::new(vec![dash_on, dash_off], 0.0),
                ..Stroke::default()
            };
            self.pm.stroke_path(&path, &paint, &stroke, self.xform(), None);
        }
    }

    #[inline]
    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, col: Color) {
        if !cx.is_finite() || !cy.is_finite() || !r.is_finite() || r <= 0.0 {
            return;
        }
        if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            self.pm
                .fill_path(&path, &paint, FillRule::Winding, self.xform(), None);
        }
    }

    #[inline]
    pub fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, col: Color, width: f32) {
        if !cx.is_finite() || !cy.is_finite() || !r.is_finite() || r <= 0.0 {
            return;
        }
        if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            paint.set_color(col);
            let stroke = Stroke {
                width,
                ..Stroke::default()
            };
            self.pm.stroke_path(&path, &paint, &stroke, self.xform(), None);
        }
    }

    #[inline]
    pub fn draw_radial_glow(&mut self, cx: f32, cy: f32, radius: f32, col: Rgb, alpha: u8) {
        if !cx.is_finite() || !cy.is_finite() || !radius.is_finite() || radius <= 1.0 || alpha == 0
        {
            return;
        }
        let Some(path) = PathBuilder::from_circle(cx, cy, radius) else {
            return;
        };
        let Some(shader) = RadialGradient::new(
            Point::from_xy(cx, cy),
            0.0,
            Point::from_xy(cx, cy),
            radius,
            vec![
                GradientStop::new(0.0, col.color(alpha)),
                GradientStop::new(0.5, col.color((alpha as f32 * 0.28) as u8)),
                GradientStop::new(1.0, col.color(0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Paint::default()
        };
        self.pm
            .fill_path(&path, &paint, FillRule::Winding, self.xform(), None);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_studio_card(
        &mut self,
        pal: ThemePalette,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        base: Rgb,
        border: Rgb,
    ) {
        let top = if pal.high_contrast {
            base
        } else if pal.dark {
            base.blend(Rgb::new(255, 255, 255), 0.05)
        } else {
            base
        };
        let bot = if pal.high_contrast {
            base
        } else if pal.dark {
            base.blend(Rgb::new(6, 8, 15), 0.20)
        } else {
            base.blend(Rgb::new(239, 236, 228), 0.28)
        };
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(x, y),
                Point::from_xy(x, y + h),
                vec![
                    GradientStop::new(0.0, top.opaque()),
                    GradientStop::new(1.0, bot.opaque()),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let paint = Paint {
                    shader,
                    anti_alias: true,
                    ..Paint::default()
                };
                self.pm
                    .fill_path(&path, &paint, FillRule::Winding, self.xform(), None);
            }
        }
        self.stroke_round_rect(x, y, w, h, r, border.opaque(), 1.0);
        if !pal.high_contrast {
            let spec_a: u8 = if pal.dark { 24 } else { 180 };
            self.draw_line(
                x + r.max(6.0),
                y + 1.0,
                x + w - r.max(6.0),
                y + 1.0,
                Color::from_rgba8(255, 255, 255, spec_a),
                1.0,
            );
        }
    }

    pub fn draw_f2m_gradient_bar(
        &mut self,
        pal: ThemePalette,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
    ) {
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
            let mid_l = pal.female.blend(pal.overlap, 0.45);
            let mid_r = pal.male.blend(pal.overlap, 0.45);
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(x, y),
                Point::from_xy(x + w, y),
                vec![
                    GradientStop::new(0.0, pal.female.opaque()),
                    GradientStop::new(0.49, mid_l.opaque()),
                    GradientStop::new(0.51, mid_r.opaque()),
                    GradientStop::new(1.0, pal.male.opaque()),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let paint = Paint {
                    shader,
                    anti_alias: true,
                    ..Paint::default()
                };
                self.pm
                    .fill_path(&path, &paint, FillRule::Winding, self.xform(), None);
            }
            if h >= 8.0 {
                self.draw_line(
                    x + r,
                    y + 1.0,
                    x + w - r,
                    y + 1.0,
                    Color::from_rgba8(255, 255, 255, 60),
                    1.0,
                );
            }
        }
    }
}

pub fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0
    {
        return None;
    }
    let r = if r.is_finite() {
        r.clamp(0.0, (w * 0.5).min(h * 0.5))
    } else {
        0.0
    };
    let mut pb = PathBuilder::new();
    if r <= 0.01 {
        pb.push_rect(Rect::from_xywh(x, y, w, h)?);
        return pb.finish();
    }
    let k = r * 0.552_284_8;
    let x1 = x + w;
    let y1 = y + h;
    pb.move_to(x + r, y);
    pb.line_to(x1 - r, y);
    pb.cubic_to(x1 - r + k, y, x1, y + r - k, x1, y + r);
    pb.line_to(x1, y1 - r);
    pb.cubic_to(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1);
    pb.line_to(x + r, y1);
    pb.cubic_to(x + r - k, y1, x, y1 - r + k, x, y1 - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_high_contrast_switches_palettes_and_restores_after_panic() {
        assert!(!ThemePalette::for_mode(true).high_contrast);
        assert!(!ThemePalette::for_mode(false).high_contrast);

        with_high_contrast(true, || {
            let dk = ThemePalette::for_mode(true);
            let lt = ThemePalette::for_mode(false);
            assert!(dk.high_contrast);
            assert!(lt.high_contrast);
            assert_eq!(dk.text.r, 255);
            assert_eq!(lt.text.r, 0);
        });
        assert!(!ThemePalette::for_mode(true).high_contrast);

        let panicked = std::panic::catch_unwind(|| {
            with_high_contrast(true, || {
                assert!(ThemePalette::for_mode(true).high_contrast);
                panic!("simulated chart panic");
            });
        });
        assert!(panicked.is_err());
        assert!(!ThemePalette::for_mode(true).high_contrast);
    }

    #[test]
    fn with_atmosphere_tints_primary_and_restores_after_panic() {
        let base_prism = ThemePalette::for_mode(true).primary_bg;
        with_atmosphere(vga_tokens::StudioAtmosphere::Velvet, || {
            let velvet = ThemePalette::for_mode(true);
            assert_eq!(
                [velvet.primary_bg.r, velvet.primary_bg.g, velvet.primary_bg.b],
                vga_tokens::VELVET_B_DARK_U8
            );
            // High Contrast must override atmosphere accents to preserve AAA invariants
            with_high_contrast(true, || {
                let hc = ThemePalette::for_mode(true);
                assert_eq!(
                    [hc.primary_bg.r, hc.primary_bg.g, hc.primary_bg.b],
                    vga_tokens::HC_DARK_ACCENT_B_U8
                );
            });
        });
        let restored = ThemePalette::for_mode(true).primary_bg;
        assert_eq!((restored.r, restored.g, restored.b), (base_prism.r, base_prism.g, base_prism.b));

        let panicked = std::panic::catch_unwind(|| {
            with_atmosphere(vga_tokens::StudioAtmosphere::Mint, || {
                panic!("simulated chart panic");
            });
        });
        assert!(panicked.is_err());
        let after = ThemePalette::for_mode(true).primary_bg;
        assert_eq!((after.r, after.g, after.b), (base_prism.r, base_prism.g, base_prism.b));
    }
}
