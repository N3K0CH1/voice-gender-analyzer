//! Exact Dark & Light studio palettes and HiDPI-aware `tiny-skia` drawing primitives.

use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, Rect, SpreadMode, Stroke, StrokeDash, Transform,
};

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
}

impl ThemePalette {
    pub const DARK: Self = Self {
        dark: true,
        win_bg: Rgb::new(13, 15, 23),
        header_bg: Rgb::new(19, 22, 33),
        header_line: Rgb::new(43, 50, 70),
        card_bg: Rgb::new(25, 29, 43),
        card_border: Rgb::new(52, 60, 84),
        sum_bg: Rgb::new(28, 32, 54),
        sum_border: Rgb::new(98, 96, 186),
        chart_bg: Rgb::new(16, 19, 29),
        grid: Rgb::new(44, 52, 72),
        primary_bg: Rgb::new(99, 102, 241),
        primary_hov: Rgb::new(121, 124, 252),
        sec_bg: Rgb::new(38, 44, 62),
        sec_hov: Rgb::new(54, 61, 84),
        tab_act: Rgb::new(43, 50, 72),
        text: Rgb::new(242, 245, 252),
        muted: Rgb::new(160, 170, 194),
        female: Rgb::new(244, 114, 182),
        female_glow: Rgb::new(244, 92, 174),
        female_bg: Rgb::new(78, 34, 64),
        male: Rgb::new(86, 174, 254),
        male_glow: Rgb::new(56, 162, 255),
        male_bg: Rgb::new(26, 56, 92),
        iris_glow: Rgb::new(139, 92, 246),
        overlap: Rgb::new(245, 176, 65),
        overlap_bg: Rgb::new(72, 53, 26),
        purple_bg: Rgb::new(66, 42, 98),
        purple_txt: Rgb::new(198, 152, 252),
        mint: Rgb::new(78, 222, 186),
        green: Rgb::new(52, 211, 153),
        green_bg: Rgb::new(22, 62, 52),
        coral: Rgb::new(244, 78, 96),
        coral_bg: Rgb::new(78, 28, 38),
        needle: Rgb::new(255, 255, 255),
        nb_accent: Rgb::new(139, 92, 246),
    };

    pub const LIGHT: Self = Self {
        dark: false,
        win_bg: Rgb::new(242, 245, 253),
        header_bg: Rgb::new(255, 255, 255),
        header_line: Rgb::new(218, 225, 241),
        card_bg: Rgb::new(255, 255, 255),
        card_border: Rgb::new(216, 223, 240),
        sum_bg: Rgb::new(244, 243, 255),
        sum_border: Rgb::new(162, 158, 242),
        chart_bg: Rgb::new(249, 251, 255),
        grid: Rgb::new(216, 223, 238),
        primary_bg: Rgb::new(79, 70, 229),
        primary_hov: Rgb::new(99, 102, 241),
        sec_bg: Rgb::new(236, 240, 249),
        sec_hov: Rgb::new(221, 227, 242),
        tab_act: Rgb::new(234, 237, 252),
        text: Rgb::new(20, 26, 43),
        muted: Rgb::new(84, 95, 118),
        female: Rgb::new(222, 38, 122),
        female_glow: Rgb::new(246, 72, 158),
        female_bg: Rgb::new(254, 231, 243),
        male: Rgb::new(34, 104, 226),
        male_glow: Rgb::new(58, 146, 255),
        male_bg: Rgb::new(226, 240, 255),
        iris_glow: Rgb::new(139, 92, 246),
        overlap: Rgb::new(202, 122, 8),
        overlap_bg: Rgb::new(254, 243, 214),
        purple_bg: Rgb::new(241, 232, 255),
        purple_txt: Rgb::new(124, 58, 237),
        mint: Rgb::new(13, 148, 136),
        green: Rgb::new(21, 128, 61),
        green_bg: Rgb::new(214, 250, 231),
        coral: Rgb::new(220, 38, 56),
        coral_bg: Rgb::new(254, 228, 234),
        needle: Rgb::new(20, 26, 43),
        nb_accent: Rgb::new(124, 58, 237),
    };

    pub const fn for_mode(dark: bool) -> Self {
        if dark {
            Self::DARK
        } else {
            Self::LIGHT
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
        let top = if pal.dark {
            base.blend(Rgb::new(255, 255, 255), 0.05)
        } else {
            base
        };
        let bot = if pal.dark {
            base.blend(Rgb::new(6, 8, 15), 0.20)
        } else {
            base.blend(Rgb::new(232, 237, 250), 0.26)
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

pub fn fill_round_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, col: Color) {
    Canvas::new(pm, 1.0).fill_round_rect(x, y, w, h, r, col);
}

#[allow(clippy::too_many_arguments)]
pub fn stroke_round_rect(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    col: Color,
    width: f32,
) {
    Canvas::new(pm, 1.0).stroke_round_rect(x, y, w, h, r, col, width);
}

pub fn fill_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, col: Color) {
    Canvas::new(pm, 1.0).fill_rect(x, y, w, h, col);
}

pub fn draw_line(pm: &mut Pixmap, x0: f32, y0: f32, x1: f32, y1: f32, col: Color, width: f32) {
    Canvas::new(pm, 1.0).draw_line(x0, y0, x1, y1, col, width);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_dashed_line(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    col: Color,
    width: f32,
    dash_on: f32,
    dash_off: f32,
) {
    Canvas::new(pm, 1.0).draw_dashed_line(x0, y0, x1, y1, col, width, dash_on, dash_off);
}

pub fn fill_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, col: Color) {
    Canvas::new(pm, 1.0).fill_circle(cx, cy, r, col);
}

pub fn stroke_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, col: Color, width: f32) {
    Canvas::new(pm, 1.0).stroke_circle(cx, cy, r, col, width);
}

pub fn draw_radial_glow(pm: &mut Pixmap, cx: f32, cy: f32, radius: f32, col: Rgb, alpha: u8) {
    Canvas::new(pm, 1.0).draw_radial_glow(cx, cy, radius, col, alpha);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_studio_card(
    pm: &mut Pixmap,
    pal: ThemePalette,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    base: Rgb,
    border: Rgb,
) {
    Canvas::new(pm, 1.0).draw_studio_card(pal, x, y, w, h, r, base, border);
}

pub fn draw_f2m_gradient_bar(
    pm: &mut Pixmap,
    pal: ThemePalette,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
) {
    Canvas::new(pm, 1.0).draw_f2m_gradient_bar(pal, x, y, w, h, r);
}
