#![forbid(unsafe_code)]
//! Zero-`unsafe` single-source design tokens (`tokens.toml`) and bundled SIL OFL 1.1 typography
//! (`Space Grotesk`, `Inter`, `JetBrains Mono`) shared across `vga-ui`, `vga-charts`, and GPU shaders.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

include!(concat!(env!("OUT_DIR"), "/design_tokens.rs"));

/// Generated Slint `export global Tokens { ... }` source emitted directly from `tokens.toml`.
pub const SLINT_TOKENS_SOURCE: &str = include_str!(concat!(env!("OUT_DIR"), "/tokens_generated.slint"));

/// Embedded SIL OFL 1.1 display font (`Space Grotesk`) for `vga-charts` / `parley`.
#[cfg(feature = "fonts")]
pub const FONT_SPACE_GROTESK_BYTES: &[u8] = include_bytes!("../../../assets/fonts/SpaceGrotesk.ttf");

/// Embedded SIL OFL 1.1 UI font (`Inter`) for `vga-charts` / `parley`.
#[cfg(feature = "fonts")]
pub const FONT_INTER_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Inter.ttf");

/// Embedded SIL OFL 1.1 tabular monospace font (`JetBrains Mono`) for `vga-charts` / `parley`.
#[cfg(feature = "fonts")]
pub const FONT_JETBRAINS_MONO_BYTES: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono.ttf");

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
        assert!(SLINT_TOKENS_SOURCE.contains("obs-bg-base"));
        assert!(SLINT_TOKENS_SOURCE.contains("por-bg-base"));
        assert_eq!(OBS_BG_BASE_U8, [8, 9, 13]);
        assert_eq!(POR_BG_BASE_U8, [246, 244, 238]);
        assert_eq!(StudioAtmosphere::from_key("velvet"), StudioAtmosphere::Velvet);
        assert_eq!(StudioAtmosphere::from_key("unknown"), StudioAtmosphere::Prism);
    }

    #[cfg(feature = "fonts")]
    #[test]
    fn bundled_fonts_non_empty() {
        assert!(FONT_SPACE_GROTESK_BYTES.len() > 50_000);
        assert!(FONT_INTER_BYTES.len() > 200_000);
        assert!(FONT_JETBRAINS_MONO_BYTES.len() > 50_000);
    }
}
