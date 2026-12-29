#![forbid(unsafe_code)]
//! Zero-`unsafe` single-source design tokens (`tokens.toml`), `ResolvedTheme` palette engine,
//! and bundled SIL OFL 1.1 typography (`Space Grotesk`, `Inter`, `JetBrains Mono`) shared across
//! `vga-ui`, `vga-charts`, `software_canvas`, and `vga-gpu` shaders.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

include!(concat!(env!("OUT_DIR"), "/design_tokens.rs"));

/// Lean generated Slint `export global Tokens { ... }` (fonts, radii, metrics & swatches).
pub const SLINT_TOKENS_SOURCE: &str =
    include_str!(concat!(env!("OUT_DIR"), "/tokens_generated.slint"));

/// Single `.rodata` storage for Space Grotesk (shared across `vga-charts` and `vga-ui` Slint with 0 duplication).
#[cfg(feature = "fonts")]
pub static FONT_SPACE_GROTESK_STORAGE: [u8; include_bytes!("../../../assets/fonts/SpaceGrotesk.ttf").len()] =
    *include_bytes!("../../../assets/fonts/SpaceGrotesk.ttf");

/// Embedded SIL OFL 1.1 display font (`Space Grotesk`) for `vga-charts` / `parley` and `vga-ui`.
#[cfg(feature = "fonts")]
pub const FONT_SPACE_GROTESK_BYTES: &[u8] = &FONT_SPACE_GROTESK_STORAGE;

/// Single `.rodata` storage for Inter (shared across `vga-charts` and `vga-ui` Slint with 0 duplication).
#[cfg(feature = "fonts")]
pub static FONT_INTER_STORAGE: [u8; include_bytes!("../../../assets/fonts/Inter.ttf").len()] =
    *include_bytes!("../../../assets/fonts/Inter.ttf");

/// Embedded SIL OFL 1.1 UI font (`Inter`) for `vga-charts` / `parley` and `vga-ui`.
#[cfg(feature = "fonts")]
pub const FONT_INTER_BYTES: &[u8] = &FONT_INTER_STORAGE;

/// Single `.rodata` storage for JetBrains Mono (shared across `vga-charts` and `vga-ui` Slint with 0 duplication).
#[cfg(feature = "fonts")]
pub static FONT_JETBRAINS_MONO_STORAGE: [u8; include_bytes!("../../../assets/fonts/JetBrainsMono.ttf").len()] =
    *include_bytes!("../../../assets/fonts/JetBrainsMono.ttf");

/// Embedded SIL OFL 1.1 tabular monospace font (`JetBrains Mono`) for `vga-charts` / `parley` and `vga-ui`.
#[cfg(feature = "fonts")]
pub const FONT_JETBRAINS_MONO_BYTES: &[u8] = &FONT_JETBRAINS_MONO_STORAGE;

/// Full SIL Open Font License 1.1 notices for all 3 bundled typefaces, embedded into every
/// standalone desktop binary & Android APK to satisfy SIL OFL 1.1 Condition 2 unconditionally.
pub const FONT_OFL_NOTICES: &str = concat!(
    "=== Space Grotesk (SIL Open Font License 1.1) ===\n",
    include_str!("../../../assets/fonts/OFL-SpaceGrotesk.txt"),
    "\n\n=== Inter (SIL Open Font License 1.1) ===\n",
    include_str!("../../../assets/fonts/OFL-Inter.txt"),
    "\n\n=== JetBrains Mono (SIL Open Font License 1.1) ===\n",
    include_str!("../../../assets/fonts/OFL-JetBrainsMono.txt"),
);

/// Curated Studio Atmospheres controlling chrome, CTAs, active rail pills, caustics & idle orb
/// while keeping semantic Female/Balanced/Male acoustic data hues scientifically invariant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StudioAtmosphere {
    #[default]
    Prism = 0,
    Aurora = 1,
    Velvet = 2,
    Mint = 3,
    Mono = 4,
}

impl StudioAtmosphere {
    pub const ALL: [&'static str; 5] = ["prism", "aurora", "velvet", "mint", "mono"];

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "aurora" => Self::Aurora,
            "velvet" | "ember" => Self::Velvet,
            "mint" => Self::Mint,
            "mono" | "monochrome" => Self::Mono,
            _ => Self::Prism,
        }
    }

    pub const fn from_index(idx: u32) -> Self {
        match idx {
            1 => Self::Aurora,
            2 => Self::Velvet,
            3 => Self::Mint,
            4 => Self::Mono,
            _ => Self::Prism,
        }
    }

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Prism => "prism",
            Self::Aurora => "aurora",
            Self::Velvet => "velvet",
            Self::Mint => "mint",
            Self::Mono => "mono",
        }
    }

    pub const fn index(self) -> u32 {
        self as u32
    }

    pub const fn rgb_f32(self, dark: bool) -> ([f32; 3], [f32; 3], [f32; 3]) {
        match (self, dark) {
            (Self::Prism, true) => (PRISM_A_DARK, PRISM_B_DARK, PRISM_C_DARK),
            (Self::Prism, false) => (PRISM_A_LIGHT, PRISM_B_LIGHT, PRISM_C_LIGHT),
            (Self::Aurora, true) => (AURORA_A_DARK, AURORA_B_DARK, AURORA_C_DARK),
            (Self::Aurora, false) => (AURORA_A_LIGHT, AURORA_B_LIGHT, AURORA_C_LIGHT),
            (Self::Velvet, true) => (VELVET_A_DARK, VELVET_B_DARK, VELVET_C_DARK),
            (Self::Velvet, false) => (VELVET_A_LIGHT, VELVET_B_LIGHT, VELVET_C_LIGHT),
            (Self::Mint, true) => (MINT_A_DARK, MINT_B_DARK, MINT_C_DARK),
            (Self::Mint, false) => (MINT_A_LIGHT, MINT_B_LIGHT, MINT_C_LIGHT),
            (Self::Mono, true) => (MONO_A_DARK, MONO_B_DARK, MONO_C_DARK),
            (Self::Mono, false) => (MONO_A_LIGHT, MONO_B_LIGHT, MONO_C_LIGHT),
        }
    }

    pub const fn rgb_u8(self, dark: bool) -> ([u8; 3], [u8; 3], [u8; 3]) {
        match (self, dark) {
            (Self::Prism, true) => (PRISM_A_DARK_U8, PRISM_B_DARK_U8, PRISM_C_DARK_U8),
            (Self::Prism, false) => (PRISM_A_LIGHT_U8, PRISM_B_LIGHT_U8, PRISM_C_LIGHT_U8),
            (Self::Aurora, true) => (AURORA_A_DARK_U8, AURORA_B_DARK_U8, AURORA_C_DARK_U8),
            (Self::Aurora, false) => (AURORA_A_LIGHT_U8, AURORA_B_LIGHT_U8, AURORA_C_LIGHT_U8),
            (Self::Velvet, true) => (VELVET_A_DARK_U8, VELVET_B_DARK_U8, VELVET_C_DARK_U8),
            (Self::Velvet, false) => (VELVET_A_LIGHT_U8, VELVET_B_LIGHT_U8, VELVET_C_LIGHT_U8),
            (Self::Mint, true) => (MINT_A_DARK_U8, MINT_B_DARK_U8, MINT_C_DARK_U8),
            (Self::Mint, false) => (MINT_A_LIGHT_U8, MINT_B_LIGHT_U8, MINT_C_LIGHT_U8),
            (Self::Mono, true) => (MONO_A_DARK_U8, MONO_B_DARK_U8, MONO_C_DARK_U8),
            (Self::Mono, false) => (MONO_A_LIGHT_U8, MONO_B_LIGHT_U8, MONO_C_LIGHT_U8),
        }
    }

    /// Single-source atmosphere triad including WCAG AAA High Contrast overrides (shared by UI,
    /// CPU `software_canvas`, and `vga-gpu` shaders).
    pub const fn triad_u8(self, dark: bool, high_contrast: bool) -> ([u8; 3], [u8; 3], [u8; 3]) {
        if high_contrast {
            if dark {
                (HC_DARK_ACCENT_A_U8, HC_DARK_ACCENT_B_U8, HC_DARK_ACCENT_C_U8)
            } else {
                (HC_LIGHT_ACCENT_A_U8, HC_LIGHT_ACCENT_B_U8, HC_LIGHT_ACCENT_C_U8)
            }
        } else {
            self.rgb_u8(dark)
        }
    }

    pub const fn triad_f32(self, dark: bool, high_contrast: bool) -> ([f32; 3], [f32; 3], [f32; 3]) {
        if high_contrast {
            if dark {
                (HC_DARK_ACCENT_A, HC_DARK_ACCENT_B, HC_DARK_ACCENT_C)
            } else {
                (HC_LIGHT_ACCENT_A, HC_LIGHT_ACCENT_B, HC_LIGHT_ACCENT_C)
            }
        } else {
            self.rgb_f32(dark)
        }
    }

    pub const fn cta_triad_u8(self, dark: bool, high_contrast: bool) -> ([u8; 3], [u8; 3], [u8; 3]) {
        if high_contrast {
            if dark {
                (HC_DARK_CTA_START_U8, HC_DARK_CTA_MID_U8, HC_DARK_CTA_END_U8)
            } else {
                (HC_LIGHT_CTA_START_U8, HC_LIGHT_CTA_MID_U8, HC_LIGHT_CTA_END_U8)
            }
        } else {
            match self {
                Self::Prism => (PRISM_CTA_START_U8, PRISM_CTA_MID_U8, PRISM_CTA_END_U8),
                Self::Aurora => (AURORA_CTA_START_U8, AURORA_CTA_MID_U8, AURORA_CTA_END_U8),
                Self::Velvet => (VELVET_CTA_START_U8, VELVET_CTA_MID_U8, VELVET_CTA_END_U8),
                Self::Mint => (MINT_CTA_START_U8, MINT_CTA_MID_U8, MINT_CTA_END_U8),
                Self::Mono => (MONO_CTA_START_U8, MONO_CTA_MID_U8, MONO_CTA_END_U8),
            }
        }
    }
}

#[inline]
pub const fn opaque(rgb: [u8; 3]) -> [u8; 4] {
    [rgb[0], rgb[1], rgb[2], 255]
}

#[inline]
pub fn with_alpha(rgb: [u8; 3], alpha: f32) -> [u8; 4] {
    [
        rgb[0],
        rgb[1],
        rgb[2],
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

/// Premultiplied-alpha color mixing (`tint` at `factor` over `base` at `1 - factor`) so low-alpha
/// translucent dark surfaces (e.g. `rgba(255,255,255,0.034)`) tint cleanly without milky gray wash.
#[inline]
pub fn mix_rgba(tint: [u8; 4], base: [u8; 4], factor: f32) -> [u8; 4] {
    let f = factor.clamp(0.0, 1.0);
    let inv = 1.0 - f;
    let a1 = tint[3] as f32 / 255.0;
    let a2 = base[3] as f32 / 255.0;
    let out_a = (a1 * f + a2 * inv).clamp(0.0, 1.0);
    if out_a <= 1e-6 {
        return [0, 0, 0, 0];
    }
    let w1 = a1 * f;
    let w2 = a2 * inv;
    [
        ((tint[0] as f32 * w1 + base[0] as f32 * w2) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8,
        ((tint[1] as f32 * w1 + base[1] as f32 * w2) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8,
        ((tint[2] as f32 * w1 + base[2] as f32 * w2) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8,
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Hue-preserving brightness lift (scales by `1 + factor`, clamping scale uniformly when near white
/// and applying a minimal lift for near-black stops so hover feedback stays visible).
#[inline]
pub fn brighter_rgba(c: [u8; 4], factor: f32) -> [u8; 4] {
    let f = factor.max(-1.0);
    let max_ch = c[0].max(c[1]).max(c[2]) as f32;
    if max_ch < 1.0 && f > 0.0 {
        let lift = (f * 160.0).round().clamp(0.0, 255.0) as u8;
        return [lift, lift, lift, c[3]];
    }
    let m = if f > 0.0 && max_ch * (1.0 + f) > 255.0 {
        255.0 / max_ch
    } else {
        1.0 + f
    };
    [
        (c[0] as f32 * m).round().clamp(0.0, 255.0) as u8,
        (c[1] as f32 * m).round().clamp(0.0, 255.0) as u8,
        (c[2] as f32 * m).round().clamp(0.0, 255.0) as u8,
        c[3],
    ]
}

/// Matches Slint's `Color::darker(factor)` (divides RGB channels by `1 + factor`, clamped).
#[inline]
pub fn darker_rgba(c: [u8; 4], factor: f32) -> [u8; 4] {
    let d = (1.0 + factor).max(0.001);
    [
        (c[0] as f32 / d).round().clamp(0.0, 255.0) as u8,
        (c[1] as f32 / d).round().clamp(0.0, 255.0) as u8,
        (c[2] as f32 / d).round().clamp(0.0, 255.0) as u8,
        c[3],
    ]
}

/// Complete resolved theme snapshot computed once in Rust from `tokens.toml` whenever
/// `(dark, high_contrast, atmosphere, gpu_atmosphere_active, glow_intensity, alert_blend)` changes.
/// Pushed directly into flat Slint `Theme` properties to avoid compiling 113 ternary binding trees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedTheme {
    pub glow_strength: f32,
    pub motion_enabled: bool,
    pub halo_strength: f32,

    // Atmosphere channel
    pub accent_a: [u8; 4],
    pub accent_b: [u8; 4],
    pub accent_c: [u8; 4],

    // Invariant acoustic semantic channel
    pub female: [u8; 4],
    pub female_bg: [u8; 4],
    pub female_btn: [u8; 4],
    pub male: [u8; 4],
    pub male_bg: [u8; 4],
    pub male_btn: [u8; 4],
    pub purple_txt: [u8; 4],
    pub purple_bg: [u8; 4],
    pub overlap: [u8; 4],
    pub overlap_bg: [u8; 4],
    pub green: [u8; 4],
    pub green_bg: [u8; 4],
    pub green_btn: [u8; 4],
    pub mint: [u8; 4],
    pub coral: [u8; 4],
    pub coral_bg: [u8; 4],
    pub coral_btn: [u8; 4],
    pub amber: [u8; 4],
    pub gold: [u8; 4],
    pub gold_hi: [u8; 4],
    pub gold_bg: [u8; 4],

    // 3-layer optical surfaces
    pub bg_base: [u8; 4],
    pub bg_elevated: [u8; 4],
    pub chrome_bg: [u8; 4],
    pub glass_bg: [u8; 4],
    pub card_bg: [u8; 4],
    pub card_solid: [u8; 4],
    pub card_hover: [u8; 4],
    pub card_selected: [u8; 4],
    pub inset_bg: [u8; 4],
    pub input_bg: [u8; 4],
    pub pill_bg: [u8; 4],
    pub pill_hover: [u8; 4],
    pub dropdown_bg: [u8; 4],
    pub scrim_bg: [u8; 4],
    pub track_bg: [u8; 4],
    pub segment_bg: [u8; 4],
    pub floating_pill_bg: [u8; 4],

    // Borders & inks
    pub card_border: [u8; 4],
    pub border_chrome: [u8; 4],
    pub border_strong: [u8; 4],
    pub specular_top: [u8; 4],
    pub divider: [u8; 4],
    pub text: [u8; 4],
    pub text_secondary: [u8; 4],
    pub muted: [u8; 4],
    pub primary_hov: [u8; 4],
    pub nb_btn: [u8; 4],
    pub nb_btn_hov: [u8; 4],
    pub warn_txt: [u8; 4],
    pub sum_bg: [u8; 4],
    pub sum_border: [u8; 4],
    pub needle: [u8; 4],
    pub chart_bg: [u8; 4],
    pub badge_ring: [u8; 4],
    pub badge_ink: [u8; 4],

    // Gradient stops & optical shadows
    pub sheen_hi: [u8; 4],
    pub base_grad_0: [u8; 4],
    pub base_grad_1: [u8; 4],
    pub base_grad_2: [u8; 4],
    pub btn_glass_0: [u8; 4],
    pub btn_glass_1: [u8; 4],
    pub btn_glass_hov_0: [u8; 4],
    pub btn_glass_hov_1: [u8; 4],
    pub btn_glass_prs_0: [u8; 4],
    pub btn_glass_prs_1: [u8; 4],
    pub cta_start: [u8; 4],
    pub cta_mid: [u8; 4],
    pub cta_end: [u8; 4],
    pub cta_hov_start: [u8; 4],
    pub cta_hov_mid: [u8; 4],
    pub cta_hov_end: [u8; 4],
    pub cta_prs_start: [u8; 4],
    pub cta_prs_mid: [u8; 4],
    pub cta_prs_end: [u8; 4],
    pub aurora_a: [u8; 4],
    pub aurora_b: [u8; 4],
    pub aurora_c: [u8; 4],

    pub card_shadow_color: [u8; 4],
    pub surface_shadow_color: [u8; 4],
    pub shadow_deep: [u8; 4],
    pub glow_accent: [u8; 4],
    pub glow_cyan: [u8; 4],

    // Zero-Flat 3D Optical Glass: Machined Top-Lit Rims & Sculpted Surface Bevels
    pub rim_glass_top: [u8; 4],
    pub rim_glass_bot: [u8; 4],
    pub rim_glass_hov_top: [u8; 4],
    pub rim_glass_hov_bot: [u8; 4],
    pub rim_cta_top: [u8; 4],
    pub rim_cta_bot: [u8; 4],
    pub rim_recessed_top: [u8; 4],
    pub rim_recessed_bot: [u8; 4],
    pub keycap_rim_top: [u8; 4],
    pub keycap_rim_bot: [u8; 4],
    pub card_grad_0: [u8; 4],
    pub card_grad_1: [u8; 4],
    pub card_hov_0: [u8; 4],
    pub card_hov_1: [u8; 4],
    pub card_sel_0: [u8; 4],
    pub card_sel_1: [u8; 4],
    pub inset_grad_0: [u8; 4],
    pub inset_grad_1: [u8; 4],
    pub glass_grad_0: [u8; 4],
    pub glass_grad_1: [u8; 4],
    pub chrome_grad_0: [u8; 4],
    pub chrome_grad_1: [u8; 4],
    pub dropdown_grad_0: [u8; 4],
    pub dropdown_grad_1: [u8; 4],
    pub pill_grad_0: [u8; 4],
    pub pill_grad_1: [u8; 4],
    pub keycap_grad_0: [u8; 4],
    pub keycap_grad_1: [u8; 4],
    pub thumb_grad_0: [u8; 4],
    pub thumb_grad_1: [u8; 4],
}

impl ResolvedTheme {
    pub fn resolve(
        dark: bool,
        high_contrast: bool,
        atmo: StudioAtmosphere,
        gpu_atmosphere_active: bool,
        glow_intensity: &str,
        alert_blend: f32,
    ) -> Self {
        let err_t = if high_contrast {
            0.0
        } else {
            alert_blend.clamp(0.0, 1.0)
        };
        let err_tint = |base: [u8; 4], dark_tint: [u8; 4], light_tint: [u8; 4], strength: f32| {
            if err_t > 0.001 {
                let mut tint = if dark { dark_tint } else { light_tint };
                if base[3] == 255 {
                    tint[3] = 255;
                }
                mix_rgba(tint, base, (err_t * strength).clamp(0.0, 0.85))
            } else {
                base
            }
        };

        let glow_strength: f32 = if high_contrast {
            0.0
        } else {
            match glow_intensity {
                "none" => 0.0,
                "subtle" => 0.45,
                "ultra" => 1.50,
                _ => 1.0,
            }
        };
        let motion_enabled = glow_strength > 0.01 && !high_contrast;
        let halo_strength = if dark { glow_strength } else { 0.0 };

        let (aa, ab, ac) = atmo.triad_u8(dark, high_contrast);
        let accent_a = opaque(aa);
        let accent_b = opaque(ab);
        let accent_c = opaque(ac);

        let (
            female,
            female_bg,
            female_btn,
            male,
            male_bg,
            male_btn,
            purple_txt,
            purple_bg,
            overlap,
            overlap_bg,
            green,
            green_bg,
            mint,
            coral,
            coral_bg,
            coral_btn,
            amber,
            gold,
            gold_hi,
            gold_bg,
            nb_btn,
            warn_txt,
        ) = if high_contrast {
            if dark {
                (
                    opaque(HC_DARK_FEMALE_U8),
                    opaque(HC_DARK_FEMALE_BG_U8),
                    opaque(HC_DARK_FEMALE_BTN_U8),
                    opaque(HC_DARK_MALE_U8),
                    opaque(HC_DARK_MALE_BG_U8),
                    opaque(HC_DARK_MALE_BTN_U8),
                    opaque(HC_DARK_BALANCED_U8),
                    opaque(HC_DARK_BALANCED_BG_U8),
                    opaque(HC_DARK_OVERLAP_U8),
                    opaque(HC_DARK_OVERLAP_BG_U8),
                    opaque(HC_DARK_EMERALD_U8),
                    opaque(HC_DARK_EMERALD_BG_U8),
                    opaque(HC_DARK_MINT_U8),
                    opaque(HC_DARK_CORAL_U8),
                    opaque(HC_DARK_CORAL_BG_U8),
                    opaque(HC_DARK_CORAL_BTN_U8),
                    opaque(HC_DARK_AMBER_U8),
                    opaque(HC_DARK_GOLD_U8),
                    opaque(HC_DARK_GOLD_HI_U8),
                    opaque(HC_DARK_GOLD_BG_U8),
                    opaque(HC_DARK_NB_BTN_U8),
                    opaque(HC_DARK_WARN_TXT_U8),
                )
            } else {
                (
                    opaque(HC_LIGHT_FEMALE_U8),
                    opaque(HC_LIGHT_FEMALE_BG_U8),
                    opaque(HC_LIGHT_FEMALE_BTN_U8),
                    opaque(HC_LIGHT_MALE_U8),
                    opaque(HC_LIGHT_MALE_BG_U8),
                    opaque(HC_LIGHT_MALE_BTN_U8),
                    opaque(HC_LIGHT_BALANCED_U8),
                    opaque(HC_LIGHT_BALANCED_BG_U8),
                    opaque(HC_LIGHT_OVERLAP_U8),
                    opaque(HC_LIGHT_OVERLAP_BG_U8),
                    opaque(HC_LIGHT_EMERALD_U8),
                    opaque(HC_LIGHT_EMERALD_BG_U8),
                    opaque(HC_LIGHT_MINT_U8),
                    opaque(HC_LIGHT_CORAL_U8),
                    opaque(HC_LIGHT_CORAL_BG_U8),
                    opaque(HC_LIGHT_CORAL_BTN_U8),
                    opaque(HC_LIGHT_AMBER_U8),
                    opaque(HC_LIGHT_GOLD_U8),
                    opaque(HC_LIGHT_GOLD_HI_U8),
                    opaque(HC_LIGHT_GOLD_BG_U8),
                    opaque(HC_LIGHT_NB_BTN_U8),
                    opaque(HC_LIGHT_WARN_TXT_U8),
                )
            }
        } else if dark {
            (
                opaque(FEMALE_DARK_U8),
                opaque(FEMALE_BG_DARK_U8),
                opaque(FEMALE_BTN_U8),
                opaque(MALE_DARK_U8),
                opaque(MALE_BG_DARK_U8),
                opaque(MALE_BTN_U8),
                opaque(BALANCED_DARK_U8),
                opaque(BALANCED_BG_DARK_U8),
                opaque(OVERLAP_DARK_U8),
                opaque(OVERLAP_BG_DARK_U8),
                opaque(EMERALD_DARK_U8),
                opaque(EMERALD_BG_DARK_U8),
                opaque(MINT_AC_DARK_U8),
                opaque(CORAL_DARK_U8),
                opaque(CORAL_BG_DARK_U8),
                opaque(CORAL_BTN_U8),
                opaque(AMBER_DARK_U8),
                opaque(GOLD_DARK_U8),
                opaque(GOLD_HI_DARK_U8),
                with_alpha(GOLD_DARK_U8, 0.16),
                opaque(NB_BTN_U8),
                opaque(WARN_TXT_DARK_U8),
            )
        } else {
            (
                opaque(FEMALE_LIGHT_U8),
                opaque(FEMALE_BG_LIGHT_U8),
                opaque(FEMALE_BTN_U8),
                opaque(MALE_LIGHT_U8),
                opaque(MALE_BG_LIGHT_U8),
                opaque(MALE_BTN_U8),
                opaque(BALANCED_LIGHT_U8),
                opaque(BALANCED_BG_LIGHT_U8),
                opaque(OVERLAP_LIGHT_U8),
                opaque(OVERLAP_BG_LIGHT_U8),
                opaque(EMERALD_LIGHT_U8),
                opaque(EMERALD_BG_LIGHT_U8),
                opaque(MINT_AC_LIGHT_U8),
                opaque(CORAL_LIGHT_U8),
                opaque(CORAL_BG_LIGHT_U8),
                opaque(CORAL_BTN_U8),
                opaque(AMBER_LIGHT_U8),
                opaque(GOLD_LIGHT_U8),
                opaque(GOLD_HI_LIGHT_U8),
                with_alpha(GOLD_LIGHT_U8, 0.14),
                opaque(NB_BTN_U8),
                opaque(WARN_TXT_LIGHT_U8),
            )
        };

        let bg_base_raw = if high_contrast {
            opaque(if dark { HC_DARK_BG_BASE_U8 } else { HC_LIGHT_BG_BASE_U8 })
        } else {
            opaque(if dark { OBS_BG_BASE_U8 } else { POR_BG_BASE_U8 })
        };
        let bg_base = err_tint(bg_base_raw, [43, 7, 17, 255], [253, 232, 236, 255], 0.24);

        let bg_elev_raw = if high_contrast {
            opaque(if dark { HC_DARK_BG_ELEVATED_U8 } else { HC_LIGHT_BG_ELEVATED_U8 })
        } else {
            opaque(if dark { OBS_BG_ELEVATED_U8 } else { POR_BG_ELEVATED_U8 })
        };
        let bg_elevated = err_tint(bg_elev_raw, [50, 9, 20, 255], [252, 228, 233, 255], 0.22);

        let chrome_raw = if high_contrast {
            opaque(if dark { HC_DARK_CHROME_BG_U8 } else { HC_LIGHT_CHROME_BG_U8 })
        } else if dark {
            if gpu_atmosphere_active { OBS_CHROME_BG_GPU_RGBA } else { OBS_CHROME_BG_RGBA }
        } else if gpu_atmosphere_active {
            POR_CHROME_BG_RGBA
        } else {
            opaque(POR_CHROME_BG_SOLID_U8)
        };
        let chrome_bg = err_tint(chrome_raw, [96, 14, 34, 173], [255, 232, 237, 235], 0.30);

        let glass_raw = if high_contrast {
            opaque(if dark { HC_DARK_GLASS_BG_U8 } else { HC_LIGHT_GLASS_BG_U8 })
        } else if dark {
            if gpu_atmosphere_active { OBS_GLASS_BG_GPU_RGBA } else { OBS_GLASS_BG_RGBA }
        } else if gpu_atmosphere_active {
            POR_GLASS_BG_RGBA
        } else {
            opaque(POR_GLASS_BG_SOLID_U8)
        };
        let glass_bg = err_tint(glass_raw, [92, 14, 34, 194], [255, 236, 240, 240], 0.26);

        let card_solid = if high_contrast {
            opaque(if dark { HC_DARK_CARD_SOLID_U8 } else { HC_LIGHT_CARD_SOLID_U8 })
        } else {
            opaque(if dark { OBS_CARD_SOLID_U8 } else { POR_CARD_SOLID_U8 })
        };
        let card_bg_raw = if high_contrast {
            card_solid
        } else if dark {
            if gpu_atmosphere_active { OBS_CARD_BG_RGBA } else { card_solid }
        } else {
            POR_CARD_BG_RGBA
        };
        let card_bg = err_tint(card_bg_raw, [104, 18, 40, 115], [255, 242, 244, 255], 0.20);

        let card_hover = if high_contrast {
            opaque(if dark { HC_DARK_CARD_HOVER_U8 } else { HC_LIGHT_CARD_HOVER_U8 })
        } else if dark {
            OBS_CARD_HOVER_RGBA
        } else {
            opaque(POR_CARD_HOVER_U8)
        };

        let card_sel_raw = if high_contrast {
            opaque(if dark { HC_DARK_CARD_SELECTED_U8 } else { HC_LIGHT_CARD_SELECTED_U8 })
        } else {
            with_alpha(ab, if dark { 0.16 } else { 0.095 })
        };
        let card_selected = err_tint(card_sel_raw, [136, 20, 48, 82], [254, 215, 226, 166], 0.24);

        let inset_bg = if high_contrast {
            opaque(if dark { HC_DARK_INSET_BG_U8 } else { HC_LIGHT_INSET_BG_U8 })
        } else if dark {
            OBS_INSET_BG_RGBA
        } else {
            opaque(POR_INSET_BG_U8)
        };

        let input_bg = if high_contrast {
            opaque(if dark { HC_DARK_INPUT_BG_U8 } else { HC_LIGHT_INPUT_BG_U8 })
        } else if dark {
            OBS_INPUT_BG_RGBA
        } else {
            opaque(POR_INPUT_BG_U8)
        };

        let pill_bg = if high_contrast {
            opaque(if dark { HC_DARK_PILL_BG_U8 } else { HC_LIGHT_PILL_BG_U8 })
        } else if dark {
            OBS_PILL_BG_RGBA
        } else {
            POR_PILL_BG_RGBA
        };

        let pill_hover = if high_contrast {
            opaque(if dark { HC_DARK_PILL_HOVER_U8 } else { HC_LIGHT_PILL_HOVER_U8 })
        } else if dark {
            OBS_PILL_HOVER_RGBA
        } else {
            POR_PILL_HOVER_RGBA
        };

        let dropdown_bg = if high_contrast {
            opaque(if dark { HC_DARK_DROPDOWN_BG_U8 } else { HC_LIGHT_DROPDOWN_BG_U8 })
        } else if dark {
            OBS_DROPDOWN_BG_RGBA
        } else {
            POR_DROPDOWN_BG_RGBA
        };

        let scrim_bg = if dark { OBS_SCRIM_BG_RGBA } else { POR_SCRIM_BG_RGBA };

        let track_bg = if high_contrast {
            opaque(if dark { HC_DARK_TRACK_BG_U8 } else { HC_LIGHT_TRACK_BG_U8 })
        } else if dark {
            OBS_TRACK_BG_RGBA
        } else {
            POR_TRACK_BG_RGBA
        };

        let segment_bg = if high_contrast {
            opaque(if dark { HC_DARK_SEGMENT_BG_U8 } else { HC_LIGHT_SEGMENT_BG_U8 })
        } else if dark {
            OBS_SEGMENT_BG_RGBA
        } else {
            opaque(POR_SEGMENT_BG_U8)
        };

        let floating_raw = if high_contrast {
            opaque(if dark { HC_DARK_FLOATING_PILL_BG_U8 } else { HC_LIGHT_FLOATING_PILL_BG_U8 })
        } else if dark {
            OBS_FLOATING_PILL_BG_RGBA
        } else if gpu_atmosphere_active {
            POR_FLOATING_PILL_BG_RGBA
        } else {
            opaque(POR_GLASS_BG_SOLID_U8)
        };
        let floating_pill_bg =
            err_tint(floating_raw, [96, 16, 36, 204], [255, 236, 240, 245], 0.26);

        let card_border_raw = if high_contrast {
            if dark { HC_DARK_BORDER_CARD_RGBA } else { HC_LIGHT_BORDER_CARD_RGBA }
        } else if dark {
            OBS_BORDER_CARD_RGBA
        } else {
            POR_BORDER_CARD_RGBA
        };
        let card_border = err_tint(card_border_raw, [251, 113, 133, 92], [225, 29, 72, 66], 0.50);

        let border_chrome_raw = if high_contrast {
            opaque(if dark { HC_DARK_BORDER_STRONG_U8 } else { HC_LIGHT_BORDER_STRONG_U8 })
        } else if dark {
            OBS_BORDER_CHROME_RGBA
        } else {
            POR_BORDER_CHROME_RGBA
        };
        let border_chrome =
            err_tint(border_chrome_raw, [244, 63, 94, 117], [225, 29, 72, 87], 0.58);

        let border_strong_raw = if high_contrast {
            opaque(if dark { HC_DARK_BORDER_STRONG_U8 } else { HC_LIGHT_BORDER_STRONG_U8 })
        } else if dark {
            OBS_BORDER_STRONG_RGBA
        } else {
            POR_BORDER_STRONG_RGBA
        };
        let border_strong =
            err_tint(border_strong_raw, [251, 113, 133, 148], [225, 29, 72, 107], 0.52);

        let specular_top = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            OBS_SPECULAR_TOP_RGBA
        } else {
            POR_SPECULAR_TOP_RGBA
        };

        let divider = if high_contrast {
            if dark { HC_DARK_DIVIDER_RGBA } else { HC_LIGHT_DIVIDER_RGBA }
        } else if dark {
            OBS_DIVIDER_RGBA
        } else {
            POR_DIVIDER_RGBA
        };

        let text = if high_contrast {
            opaque(if dark { HC_DARK_TEXT_PRIMARY_U8 } else { HC_LIGHT_TEXT_PRIMARY_U8 })
        } else {
            opaque(if dark { OBS_TEXT_PRIMARY_U8 } else { POR_TEXT_PRIMARY_U8 })
        };
        let text_secondary = if high_contrast {
            opaque(if dark { HC_DARK_TEXT_SECONDARY_U8 } else { HC_LIGHT_TEXT_SECONDARY_U8 })
        } else {
            opaque(if dark { OBS_TEXT_SECONDARY_U8 } else { POR_TEXT_SECONDARY_U8 })
        };
        let muted = if high_contrast {
            opaque(if dark { HC_DARK_TEXT_MUTED_U8 } else { HC_LIGHT_TEXT_MUTED_U8 })
        } else {
            opaque(if dark { OBS_TEXT_MUTED_U8 } else { POR_TEXT_MUTED_U8 })
        };

        let primary_hov = brighter_rgba(accent_b, 0.14);
        let nb_btn_hov = darker_rgba(nb_btn, 0.12);
        let sum_bg = if high_contrast {
            card_solid
        } else if dark {
            OBS_SUM_BG_RGBA
        } else {
            opaque(POR_SUM_BG_U8)
        };
        let sum_border = if high_contrast {
            border_strong
        } else {
            with_alpha(ab, if dark { 0.36 } else { 0.26 })
        };
        let needle = if high_contrast {
            if dark { [255, 255, 255, 255] } else { [0, 0, 0, 255] }
        } else {
            opaque(if dark { OBS_NEEDLE_U8 } else { POR_NEEDLE_U8 })
        };
        let chart_bg = if high_contrast {
            opaque(if dark { HC_DARK_CHART_BG_U8 } else { HC_LIGHT_CHART_BG_U8 })
        } else {
            opaque(if dark { OBS_CHART_BG_U8 } else { POR_CHART_BG_U8 })
        };
        let badge_ring = if high_contrast {
            bg_base_raw
        } else {
            opaque(if dark { OBS_BADGE_RING_U8 } else { POR_BADGE_RING_U8 })
        };
        let badge_ink = if high_contrast {
            if dark { [0, 0, 0, 255] } else { [255, 255, 255, 255] }
        } else {
            opaque(if dark { OBS_BADGE_INK_U8 } else { POR_BADGE_INK_U8 })
        };

        let sheen_hi = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            OBS_SHEEN_HI_RGBA
        } else {
            POR_SHEEN_HI_RGBA
        };

        let (base_grad_0, base_grad_1, base_grad_2) = if high_contrast {
            (bg_base_raw, bg_base_raw, bg_base_raw)
        } else if dark {
            (
                err_tint(opaque(OBS_BASE_GRAD_0_U8), [40, 10, 20, 255], [40, 10, 20, 255], 0.45),
                err_tint(opaque(OBS_BASE_GRAD_1_U8), [28, 7, 14, 255], [28, 7, 14, 255], 0.40),
                err_tint(opaque(OBS_BASE_GRAD_2_U8), [20, 5, 10, 255], [20, 5, 10, 255], 0.35),
            )
        } else {
            (
                err_tint(opaque(POR_BASE_GRAD_0_U8), [253, 236, 238, 255], [253, 236, 238, 255], 0.55),
                err_tint(opaque(POR_BASE_GRAD_1_U8), [251, 228, 232, 255], [251, 228, 232, 255], 0.50),
                err_tint(opaque(POR_BASE_GRAD_2_U8), [245, 216, 222, 255], [245, 216, 222, 255], 0.45),
            )
        };

        let (btn_glass_0, btn_glass_1, btn_glass_hov_0, btn_glass_hov_1, btn_glass_prs_0, btn_glass_prs_1) =
            if high_contrast {
                let p = pill_bg;
                let h = pill_hover;
                let pr = opaque(if dark { HC_DARK_PILL_PRESSED_U8 } else { HC_LIGHT_PILL_PRESSED_U8 });
                (p, p, h, h, pr, pr)
            } else if dark {
                (
                    OBS_BTN_GLASS_0_RGBA,
                    OBS_BTN_GLASS_1_RGBA,
                    OBS_BTN_GLASS_HOV_0_RGBA,
                    OBS_BTN_GLASS_HOV_1_RGBA,
                    OBS_BTN_GLASS_PRS_0_RGBA,
                    OBS_BTN_GLASS_PRS_1_RGBA,
                )
            } else {
                (
                    POR_BTN_GLASS_0_RGBA,
                    POR_BTN_GLASS_1_RGBA,
                    opaque(POR_BTN_GLASS_HOV_0_U8),
                    opaque(POR_BTN_GLASS_HOV_1_U8),
                    opaque(POR_BTN_GLASS_PRS_0_U8),
                    opaque(POR_BTN_GLASS_PRS_1_U8),
                )
            };

        let (cs, cm, ce) = atmo.cta_triad_u8(dark, high_contrast);
        let cta_start = err_tint(opaque(cs), [190, 18, 60, 255], [190, 18, 60, 255], 0.42);
        let cta_mid = err_tint(opaque(cm), [159, 18, 57, 255], [159, 18, 57, 255], 0.42);
        let cta_end = err_tint(opaque(ce), [190, 18, 60, 255], [190, 18, 60, 255], 0.42);
        let cta_hov_start = brighter_rgba(cta_start, 0.09);
        let cta_hov_mid = brighter_rgba(cta_mid, 0.09);
        let cta_hov_end = brighter_rgba(cta_end, 0.09);
        let cta_prs_start = darker_rgba(cta_start, 0.16);
        let cta_prs_mid = darker_rgba(cta_mid, 0.16);
        let cta_prs_end = darker_rgba(cta_end, 0.16);

        let aurora_a = err_tint(accent_a, coral, coral, 0.52);
        let aurora_b = err_tint(accent_b, [225, 29, 72, 255], [190, 18, 60, 255], 0.52);
        let aurora_c = err_tint(accent_c, coral, [225, 29, 72, 255], 0.45);

        let green_btn = if high_contrast {
            opaque(HC_LIGHT_EMERALD_U8)
        } else {
            opaque(EMERALD_LIGHT_U8)
        };

        let card_shadow_color = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            [0, 0, 0, 96]
        } else {
            [20, 22, 34, 19]
        };
        let surface_shadow_color = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            [0, 0, 0, 124]
        } else {
            [20, 22, 34, 22]
        };
        let shadow_deep = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            [0, 0, 0, 178]
        } else {
            [20, 22, 34, 34]
        };
        let glow_accent = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            with_alpha(ab, (0.30 * glow_strength).clamp(0.0, 0.54))
        } else {
            [20, 22, 34, 33]
        };
        let glow_cyan = if high_contrast {
            [0, 0, 0, 0]
        } else if dark {
            with_alpha(aa, (0.26 * glow_strength).clamp(0.0, 0.48))
        } else {
            [20, 22, 34, 31]
        };

        // Machined top-lit gradient rims (collapse cleanly to flat solid borders in High Contrast)
        let (rim_glass_top, rim_glass_bot) = if high_contrast {
            (card_border, card_border)
        } else if dark {
            (
                err_tint([255, 255, 255, 56], [251, 113, 133, 128], [225, 29, 72, 92], 0.48),
                err_tint([255, 255, 255, 13], [244, 63, 94, 54], [225, 29, 72, 42], 0.45),
            )
        } else {
            (
                [255, 255, 255, 238],
                err_tint([24, 24, 32, 44], [225, 29, 72, 82], [225, 29, 72, 82], 0.48),
            )
        };
        let (rim_glass_hov_top, rim_glass_hov_bot) = if high_contrast {
            (border_strong, border_strong)
        } else if dark {
            (
                err_tint([255, 255, 255, 92], [251, 113, 133, 168], [225, 29, 72, 128], 0.45),
                err_tint([255, 255, 255, 28], [244, 63, 94, 84], [225, 29, 72, 64], 0.45),
            )
        } else {
            (
                [255, 255, 255, 255],
                err_tint([24, 24, 32, 72], [225, 29, 72, 112], [225, 29, 72, 112], 0.48),
            )
        };
        let (rim_cta_top, rim_cta_bot) = if high_contrast {
            (border_strong, border_strong)
        } else {
            ([255, 255, 255, 96], [0, 0, 0, 72])
        };
        let (rim_recessed_top, rim_recessed_bot) = if high_contrast {
            (card_border, card_border)
        } else if dark {
            ([0, 0, 0, 128], [255, 255, 255, 34])
        } else {
            ([24, 24, 32, 48], [255, 255, 255, 224])
        };
        let (keycap_rim_top, keycap_rim_bot) = if high_contrast {
            (border_strong, border_strong)
        } else if dark {
            ([255, 255, 255, 72], [0, 0, 0, 132])
        } else {
            ([255, 255, 255, 248], [24, 24, 32, 68])
        };

        // Sculpted directional bevel surface gradients (replacing flat cards, wells, pills & keycaps)
        let (card_grad_0, card_grad_1) = if high_contrast {
            (card_bg, card_bg)
        } else if dark {
            if gpu_atmosphere_active {
                (
                    err_tint([255, 255, 255, 18], [136, 24, 52, 128], [255, 242, 244, 255], 0.22),
                    err_tint([255, 255, 255, 6], [88, 14, 34, 110], [255, 242, 244, 255], 0.20),
                )
            } else {
                (brighter_rgba(card_bg, 0.34), darker_rgba(card_bg, 0.08))
            }
        } else {
            (
                err_tint([255, 255, 255, 250], [255, 244, 246, 252], [255, 244, 246, 252], 0.22),
                err_tint([246, 243, 236, 234], [252, 234, 238, 240], [252, 234, 238, 240], 0.22),
            )
        };
        let (card_hov_0, card_hov_1) = if high_contrast {
            (card_hover, card_hover)
        } else if dark {
            if gpu_atmosphere_active {
                ([255, 255, 255, 28], [255, 255, 255, 12])
            } else {
                (brighter_rgba(card_bg, 0.56), brighter_rgba(card_bg, 0.14))
            }
        } else {
            ([255, 255, 255, 255], [247, 244, 237, 250])
        };
        let (card_sel_0, card_sel_1) = if high_contrast {
            (card_selected, card_selected)
        } else {
            (
                err_tint(
                    with_alpha(ab, if dark { 0.20 } else { 0.12 }),
                    [156, 24, 56, 98],
                    [254, 215, 226, 180],
                    0.24,
                ),
                err_tint(
                    with_alpha(ab, if dark { 0.10 } else { 0.055 }),
                    [116, 16, 40, 72],
                    [254, 226, 234, 150],
                    0.22,
                ),
            )
        };
        let (inset_grad_0, inset_grad_1) = if high_contrast {
            (inset_bg, inset_bg)
        } else if dark {
            ([4, 5, 9, 114], [255, 255, 255, 11])
        } else {
            ([231, 227, 217, 255], [244, 241, 233, 255])
        };
        let (glass_grad_0, glass_grad_1) = if high_contrast {
            (glass_bg, glass_bg)
        } else if dark {
            (brighter_rgba(glass_bg, 0.36), darker_rgba(glass_bg, 0.08))
        } else {
            ([255, 255, 255, glass_bg[3]], darker_rgba(glass_bg, 0.025))
        };
        let (chrome_grad_0, chrome_grad_1) = if high_contrast {
            (chrome_bg, chrome_bg)
        } else if dark {
            (brighter_rgba(chrome_bg, 0.38), darker_rgba(chrome_bg, 0.08))
        } else {
            ([255, 255, 255, chrome_bg[3]], darker_rgba(chrome_bg, 0.025))
        };
        let (dropdown_grad_0, dropdown_grad_1) = if high_contrast {
            (dropdown_bg, dropdown_bg)
        } else if dark {
            (brighter_rgba(dropdown_bg, 0.38), darker_rgba(dropdown_bg, 0.10))
        } else {
            ([255, 255, 255, dropdown_bg[3]], [248, 245, 239, dropdown_bg[3]])
        };
        let (pill_grad_0, pill_grad_1) = if high_contrast {
            (pill_bg, pill_bg)
        } else if dark {
            ([255, 255, 255, 24], [255, 255, 255, 11])
        } else {
            ([255, 255, 255, 196], [24, 24, 32, 16])
        };
        let (keycap_grad_0, keycap_grad_1) = if high_contrast {
            (inset_bg, inset_bg)
        } else if dark {
            ([36, 41, 58, 255], [19, 23, 34, 255])
        } else {
            ([255, 255, 255, 255], [231, 227, 217, 255])
        };
        let (thumb_grad_0, thumb_grad_1) = if high_contrast {
            ([255, 255, 255, 255], [255, 255, 255, 255])
        } else {
            ([255, 255, 255, 255], [220, 226, 238, 255])
        };

        Self {
            glow_strength,
            motion_enabled,
            halo_strength,
            accent_a,
            accent_b,
            accent_c,
            female,
            female_bg,
            female_btn,
            male,
            male_bg,
            male_btn,
            purple_txt,
            purple_bg,
            overlap,
            overlap_bg,
            green,
            green_bg,
            green_btn,
            mint,
            coral,
            coral_bg,
            coral_btn,
            amber,
            gold,
            gold_hi,
            gold_bg,
            bg_base,
            bg_elevated,
            chrome_bg,
            glass_bg,
            card_bg,
            card_solid,
            card_hover,
            card_selected,
            inset_bg,
            input_bg,
            pill_bg,
            pill_hover,
            dropdown_bg,
            scrim_bg,
            track_bg,
            segment_bg,
            floating_pill_bg,
            card_border,
            border_chrome,
            border_strong,
            specular_top,
            divider,
            text,
            text_secondary,
            muted,
            primary_hov,
            nb_btn,
            nb_btn_hov,
            warn_txt,
            sum_bg,
            sum_border,
            needle,
            chart_bg,
            badge_ring,
            badge_ink,
            sheen_hi,
            base_grad_0,
            base_grad_1,
            base_grad_2,
            btn_glass_0,
            btn_glass_1,
            btn_glass_hov_0,
            btn_glass_hov_1,
            btn_glass_prs_0,
            btn_glass_prs_1,
            cta_start,
            cta_mid,
            cta_end,
            cta_hov_start,
            cta_hov_mid,
            cta_hov_end,
            cta_prs_start,
            cta_prs_mid,
            cta_prs_end,
            aurora_a,
            aurora_b,
            aurora_c,
            card_shadow_color,
            surface_shadow_color,
            shadow_deep,
            glow_accent,
            glow_cyan,
            rim_glass_top,
            rim_glass_bot,
            rim_glass_hov_top,
            rim_glass_hov_bot,
            rim_cta_top,
            rim_cta_bot,
            rim_recessed_top,
            rim_recessed_bot,
            keycap_rim_top,
            keycap_rim_bot,
            card_grad_0,
            card_grad_1,
            card_hov_0,
            card_hov_1,
            card_sel_0,
            card_sel_1,
            inset_grad_0,
            inset_grad_1,
            glass_grad_0,
            glass_grad_1,
            chrome_grad_0,
            chrome_grad_1,
            dropdown_grad_0,
            dropdown_grad_1,
            pill_grad_0,
            pill_grad_1,
            keycap_grad_0,
            keycap_grad_1,
            thumb_grad_0,
            thumb_grad_1,
        }
    }
}

/// WCAG 2.1 relative luminance for an sRGB `[r, g, b]` triple.
pub fn relative_luminance(rgb: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let s = c as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

/// Alpha-composite `fg` over opaque `bg` (`[r, g, b]`).
pub fn composite_over(fg: [u8; 4], bg: [u8; 3]) -> [u8; 3] {
    let a = fg[3] as f64 / 255.0;
    let inv = 1.0 - a;
    [
        (fg[0] as f64 * a + bg[0] as f64 * inv).round() as u8,
        (fg[1] as f64 * a + bg[1] as f64 * inv).round() as u8,
        (fg[2] as f64 * a + bg[2] as f64 * inv).round() as u8,
    ]
}

/// WCAG 2.1 contrast ratio between two opaque sRGB colors (`1.0 ..= 21.0`).
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_generate_cleanly() {
        assert_eq!(FONT_DISPLAY_NAME, "Space Grotesk");
        assert_eq!(FONT_UI_NAME, "Inter");
        assert_eq!(FONT_MONO_NAME, "JetBrains Mono");
        assert!(SLINT_TOKENS_SOURCE.contains("export global Tokens"));
        assert!(SLINT_TOKENS_SOURCE.contains("radius-sm"));
        assert_eq!(OBS_BG_BASE_U8, [8, 9, 13]);
        assert_eq!(POR_BG_BASE_U8, [246, 244, 238]);
        assert_eq!(StudioAtmosphere::from_key("velvet"), StudioAtmosphere::Velvet);
        assert_eq!(StudioAtmosphere::from_key("unknown"), StudioAtmosphere::Prism);
    }

    #[test]
    fn wcag_aa_and_aaa_contrast_invariants() {
        // 1. Standard Obsidian Dark & Porcelain Light: >= 4.5:1 AA for all text tiers
        for dark in [true, false] {
            for &key in &StudioAtmosphere::ALL {
                let atmo = StudioAtmosphere::from_key(key);
                let t = ResolvedTheme::resolve(dark, false, atmo, false, "vivid", 0.0);
                let base = [t.bg_base[0], t.bg_base[1], t.bg_base[2]];
                let card = composite_over(t.card_bg, base);
                let sel = composite_over(t.card_selected, card);
                let sel_top = composite_over(t.card_sel_0, card);
                let card_top = composite_over(t.card_grad_0, base);
                let inset = composite_over(t.inset_bg, card);

                let txt = [t.text[0], t.text[1], t.text[2]];
                let sec = [t.text_secondary[0], t.text_secondary[1], t.text_secondary[2]];
                let mutc = [t.muted[0], t.muted[1], t.muted[2]];
                let acc_a = [t.accent_a[0], t.accent_a[1], t.accent_a[2]];
                let gold_rgb = [t.gold[0], t.gold[1], t.gold[2]];
                let btn_hov_top = composite_over(t.btn_glass_hov_0, card);
                let gold_mid_alpha = if dark { 77u8 } else { 61u8 };
                let gold_mid = composite_over([gold_rgb[0], gold_rgb[1], gold_rgb[2], gold_mid_alpha], card);
                assert!(contrast_ratio(txt, card) >= 12.0, "primary contrast dark={dark} {key}");
                assert!(contrast_ratio(txt, card_top) >= 11.0, "primary-on-card-top contrast dark={dark} {key}");
                assert!(contrast_ratio(sec, sel) >= 5.0, "secondary contrast dark={dark} {key}");
                assert!(contrast_ratio(mutc, sel) >= 4.5, "muted-on-sel contrast dark={dark} {key}");
                assert!(contrast_ratio(mutc, sel_top) >= 4.5, "muted-on-sel-top contrast dark={dark} {key}");
                assert!(contrast_ratio(mutc, inset) >= 4.5, "muted-on-inset contrast dark={dark} {key}");
                assert!(
                    contrast_ratio(acc_a, sel_top) >= 4.5,
                    "accent_a on card-selected-top contrast failed dark={dark} {key}: {:.2}",
                    contrast_ratio(acc_a, sel_top)
                );
                assert!(
                    contrast_ratio(acc_a, btn_hov_top) >= 4.5,
                    "accent_a on btn-glass-hov-0 contrast failed dark={dark} {key}: {:.2}",
                    contrast_ratio(acc_a, btn_hov_top)
                );
                assert!(
                    contrast_ratio(gold_rgb, gold_mid) >= 4.5,
                    "gold on gold-pill-grad mid-stop contrast failed dark={dark} {key}: {:.2}",
                    contrast_ratio(gold_rgb, gold_mid)
                );

                // All 5 atmosphere CTA + semantic button bevel & hover stops must keep white ink >= 4.5:1 AA
                let white = [255, 255, 255];
                for (cname, c) in [
                    ("cta_start", t.cta_start),
                    ("cta_mid", t.cta_mid),
                    ("cta_end", t.cta_end),
                    ("cta_hov_start", t.cta_hov_start),
                    ("cta_hov_mid", t.cta_hov_mid),
                    ("cta_hov_end", t.cta_hov_end),
                    ("coral_btn_hi", brighter_rgba(t.coral_btn, 0.10)),
                    ("female_btn_hi", brighter_rgba(t.female_btn, 0.10)),
                    ("male_btn_hi", brighter_rgba(t.male_btn, 0.10)),
                    ("nb_btn_hi", brighter_rgba(t.nb_btn, 0.10)),
                    ("green_btn_hi", brighter_rgba(t.green_btn, 0.10)),
                ] {
                    let r = contrast_ratio(white, [c[0], c[1], c[2]]);
                    assert!(
                        r >= 4.5,
                        "Button {cname} contrast against white failed for dark={dark} {key}: {r:.2}"
                    );
                }
            }
        }

        // Verify err_tint preserves opaque card alpha and shifts Dark GPU card warm crimson (R > B)
        let t_alert_cpu = ResolvedTheme::resolve(true, false, StudioAtmosphere::Prism, false, "vivid", 1.0);
        assert_eq!(t_alert_cpu.card_bg[3], 255, "opaque card_solid must stay alpha 255 under err_tint");
        let t_alert_gpu = ResolvedTheme::resolve(true, false, StudioAtmosphere::Prism, true, "vivid", 1.0);
        let gpu_comp = composite_over(t_alert_gpu.card_bg, OBS_BG_BASE_U8);
        assert!(
            gpu_comp[0] > gpu_comp[2],
            "Dark GPU alert card must tint warm crimson (R > B), got {:?}",
            gpu_comp
        );

        // 1b. Standard Theme AA >= 4.5:1 for all 5 studio atmospheres (accent_a/b/c on card_solid, bg_base, chart_bg, segment_bg)
        for dark in [true, false] {
            for atmo in [
                StudioAtmosphere::Prism,
                StudioAtmosphere::Aurora,
                StudioAtmosphere::Velvet,
                StudioAtmosphere::Mint,
                StudioAtmosphere::Mono,
            ] {
                let t = ResolvedTheme::resolve(dark, false, atmo, false, "vivid", 0.0);
                let base = [t.bg_base[0], t.bg_base[1], t.bg_base[2]];
                let card = [t.card_solid[0], t.card_solid[1], t.card_solid[2]];
                let chart = [t.chart_bg[0], t.chart_bg[1], t.chart_bg[2]];
                let seg = if dark { card } else { [t.segment_bg[0], t.segment_bg[1], t.segment_bg[2]] };
                for (name, c) in [
                    ("accent_a", t.accent_a),
                    ("accent_b", t.accent_b),
                    ("accent_c", t.accent_c),
                ] {
                    let rgb = [c[0], c[1], c[2]];
                    let rb = contrast_ratio(rgb, base);
                    let rc = contrast_ratio(rgb, card);
                    let rch = contrast_ratio(rgb, chart);
                    let rs = contrast_ratio(rgb, seg);
                    assert!(
                        rb >= 4.5 && rc >= 4.5 && rch >= 4.5 && rs >= 4.5,
                        "Standard WCAG AA failed for {atmo:?}.{name} (dark={dark}): base={rb:.2}, card={rc:.2}, chart={rch:.2}, seg={rs:.2}"
                    );
                }
            }
        }

        // 2. WCAG AAA High Contrast Dark & Light: >= 7.0:1 across base, card, chart, pill_bg, pill_hover, pill_pressed & card_selected
        for dark in [true, false] {
            let t = ResolvedTheme::resolve(dark, true, StudioAtmosphere::Prism, false, "vivid", 0.0);
            let base = [t.bg_base[0], t.bg_base[1], t.bg_base[2]];
            let card = [t.card_solid[0], t.card_solid[1], t.card_solid[2]];
            let chart = [t.chart_bg[0], t.chart_bg[1], t.chart_bg[2]];
            let pill_bg = [t.pill_bg[0], t.pill_bg[1], t.pill_bg[2]];
            let pill_hov = [t.pill_hover[0], t.pill_hover[1], t.pill_hover[2]];
            let pill_prs = [t.btn_glass_prs_0[0], t.btn_glass_prs_0[1], t.btn_glass_prs_0[2]];
            let card_sel = [t.card_selected[0], t.card_selected[1], t.card_selected[2]];
            assert_ne!(pill_hov, pill_prs, "HC pill_hover and pill_pressed must be distinct (dark={dark})");
            assert_ne!(t.cta_start, t.cta_hov_start, "HC cta_start hover must change visibly (dark={dark})");
            for (name, c) in [
                ("text", t.text),
                ("text_secondary", t.text_secondary),
                ("muted", t.muted),
                ("female", t.female),
                ("male", t.male),
                ("balanced", t.purple_txt),
                ("overlap", t.overlap),
                ("warn_txt", t.warn_txt),
                ("emerald", t.green),
                ("mint", t.mint),
                ("coral", t.coral),
                ("amber", t.amber),
                ("gold", t.gold),
                ("gold_hi", t.gold_hi),
                ("accent_a", t.accent_a),
                ("accent_b", t.accent_b),
                ("accent_c", t.accent_c),
            ] {
                let rgb = [c[0], c[1], c[2]];
                for (sname, bg) in [
                    ("base", base),
                    ("card", card),
                    ("chart", chart),
                    ("pill_bg", pill_bg),
                    ("pill_hover", pill_hov),
                    ("pill_pressed", pill_prs),
                    ("card_selected", card_sel),
                ] {
                    let ratio = contrast_ratio(rgb, bg);
                    assert!(
                        ratio >= 7.0,
                        "WCAG AAA failed for {name} on {sname} (dark={dark}): {ratio:.2}"
                    );
                }
            }
        }
    }

    #[cfg(feature = "fonts")]
    #[test]
    fn bundled_fonts_non_empty() {
        assert!(FONT_SPACE_GROTESK_BYTES.len() > 50_000);
        assert!(FONT_INTER_BYTES.len() > 200_000);
        assert!(FONT_JETBRAINS_MONO_BYTES.len() > 50_000);
    }
}
