#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 N3K0CH1
// Generates `$OUT_DIR/design_tokens.rs` and lean `$OUT_DIR/tokens_generated.slint` from `tokens.toml`.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Strip an inline `# ...` comment outside single/double quotes.
fn strip_inline_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escape = false;
    for (idx, ch) in line.char_indices() {
        if escape {
            escape = false;
            continue;
        }
        match ch {
            '\\' if in_double => escape = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return line[..idx].trim(),
            _ => {}
        }
    }
    line.trim()
}

fn parse_tokens_toml(src: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut section = String::new();
    for raw in src.lines() {
        let line = strip_inline_comment(raw);
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let mut val = v.trim();
            if let Some(stripped) = val.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                val = stripped;
            } else if let Some(stripped) = val.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
                val = stripped;
            }
            let full_key = if section.is_empty() {
                key.to_string()
            } else {
                format!("{section}.{key}")
            };
            if map.insert(full_key.clone(), val.to_string()).is_some() {
                panic!("Duplicate key `{full_key}` in tokens.toml");
            }
        } else {
            panic!("Malformed line in tokens.toml: `{line}`");
        }
    }
    map
}

fn parse_hex_u8(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim().trim_start_matches('#');
    if !h.is_ascii() || h.len() != 6 {
        panic!("Expected ASCII #RRGGBB hex color, got `{hex}`");
    }
    let r = u8::from_str_radix(&h[0..2], 16).expect("invalid hex R");
    let g = u8::from_str_radix(&h[2..4], 16).expect("invalid hex G");
    let b = u8::from_str_radix(&h[4..6], 16).expect("invalid hex B");
    (r, g, b)
}

fn parse_rgba_u8(val: &str) -> [u8; 4] {
    let t = val.trim();
    if t.starts_with('#') {
        let (r, g, b) = parse_hex_u8(t);
        return [r, g, b, 255];
    }
    if let Some(inner) = t.strip_prefix("rgba(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 4 {
            panic!("Expected 4 rgba components, got `{val}`");
        }
        let r: u8 = parts[0].parse().expect("invalid rgba R");
        let g: u8 = parts[1].parse().expect("invalid rgba G");
        let b: u8 = parts[2].parse().expect("invalid rgba B");
        let af: f32 = parts[3].parse().expect("invalid rgba A");
        if !af.is_finite() || !(0.0..=1.0).contains(&af) {
            panic!("RGBA alpha must be finite in [0.0, 1.0], got `{val}`");
        }
        let a = (af * 255.0).round() as u8;
        return [r, g, b, a];
    }
    panic!("Unsupported color syntax `{val}` in tokens.toml");
}

fn parse_f32_token(key: &str, raw: &str) -> f32 {
    let v = raw
        .trim()
        .parse::<f32>()
        .unwrap_or_else(|e| panic!("Expected numeric f32 for `{key}`, got `{raw}` ({e})"));
    if !v.is_finite() {
        panic!("Expected finite f32 for `{key}`, got `{raw}`");
    }
    v
}

fn main() {
    println!("cargo:rerun-if-changed=tokens.toml");
    println!("cargo:rerun-if-changed=../../assets/fonts/SpaceGrotesk.ttf");
    println!("cargo:rerun-if-changed=../../assets/fonts/Inter.ttf");
    println!("cargo:rerun-if-changed=../../assets/fonts/JetBrainsMono.ttf");
    println!("cargo:rerun-if-changed=../../assets/fonts/OFL-SpaceGrotesk.txt");
    println!("cargo:rerun-if-changed=../../assets/fonts/OFL-Inter.txt");
    println!("cargo:rerun-if-changed=../../assets/fonts/OFL-JetBrainsMono.txt");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let src = std::fs::read_to_string("tokens.toml").expect("Failed to read tokens.toml");
    let tok = parse_tokens_toml(&src);
    let get = |k: &str| -> &str {
        tok.get(k)
            .map(String::as_str)
            .unwrap_or_else(|| panic!("Missing key `{k}` in tokens.toml"))
    };

    // 1. Emit lean `$OUT_DIR/tokens_generated.slint` (fonts, metrics & atmosphere swatches only;
    //    all dynamic colors are resolved once in Rust via `ResolvedTheme` to minimize Slint codegen!).
    let mut slint_out = String::with_capacity(2048);
    slint_out.push_str("// AUTO-GENERATED from crates/vga-tokens/tokens.toml — DO NOT EDIT\n");
    slint_out.push_str("export global Tokens {\n");
    slint_out.push_str(&format!(
        "    out property <string> font-display: {:?};\n",
        get("fonts.display")
    ));
    slint_out.push_str(&format!(
        "    out property <string> font-ui: {:?};\n",
        get("fonts.ui")
    ));
    slint_out.push_str(&format!(
        "    out property <string> font-mono: {:?};\n",
        get("fonts.mono")
    ));
    for (prop, key) in [
        ("radius-sm", "metrics.radius_sm"),
        ("radius-md", "metrics.radius_md"),
        ("radius-lg", "metrics.radius_lg"),
        ("blur-overlay", "metrics.blur_overlay"),
        ("blur-chrome", "metrics.blur_chrome"),
    ] {
        let v = parse_f32_token(key, get(key));
        slint_out.push_str(&format!("    out property <length> {prop}: {v}px;\n"));
    }
    // Static appearance preview & atmosphere pill swatches (zero reactive branching in Slint)
    for (prop, key) in [
        ("swatch-obs-bg", "surfaces.obsidian.swatch_bg"),
        ("swatch-obs-card", "surfaces.obsidian.swatch_card"),
        ("swatch-obs-text", "surfaces.obsidian.swatch_text"),
        ("swatch-por-bg", "surfaces.porcelain.swatch_bg"),
        ("swatch-por-card", "surfaces.porcelain.swatch_card"),
        ("swatch-por-text", "surfaces.porcelain.swatch_text"),
        ("prism-swatch-a", "palette.prism.a_dark"),
        ("prism-swatch-b", "palette.prism.c_dark"),
        ("aurora-swatch-a", "palette.aurora.a_dark"),
        ("aurora-swatch-b", "palette.aurora.c_dark"),
        ("velvet-swatch-a", "palette.velvet.a_dark"),
        ("velvet-swatch-b", "palette.velvet.c_dark"),
        ("mint-swatch-a", "palette.mint.a_dark"),
        ("mint-swatch-b", "palette.mint.b_dark"),
        ("mono-swatch-a", "palette.mono.a_dark"),
        ("mono-swatch-a-light", "palette.mono.a_light"),
        ("mono-swatch-b", "palette.mono.c_light"),
    ] {
        let raw = get(key);
        let _ = parse_rgba_u8(raw);
        slint_out.push_str(&format!("    out property <color> {prop}: {raw};\n"));
    }
    slint_out.push_str("}\n");

    std::fs::write(out_dir.join("tokens_generated.slint"), &slint_out)
        .expect("Failed to write tokens_generated.slint");

    // 2. Emit `$OUT_DIR/design_tokens.rs` (RGB u8/f32 + RGBA u8 constants for Rust, charts & shaders)
    let mut rs_out = String::with_capacity(20_000);
    rs_out.push_str("// AUTO-GENERATED from crates/vga-tokens/tokens.toml — DO NOT EDIT\n");
    rs_out.push_str(&format!(
        "pub const FONT_DISPLAY_NAME: &str = {:?};\n",
        get("fonts.display")
    ));
    rs_out.push_str(&format!(
        "pub const FONT_UI_NAME: &str = {:?};\n",
        get("fonts.ui")
    ));
    rs_out.push_str(&format!(
        "pub const FONT_MONO_NAME: &str = {:?};\n",
        get("fonts.mono")
    ));

    let rust_hex_keys = [
        // 5 Studio Atmospheres + CTAs
        ("PRISM_A_DARK", "palette.prism.a_dark"),
        ("PRISM_B_DARK", "palette.prism.b_dark"),
        ("PRISM_C_DARK", "palette.prism.c_dark"),
        ("PRISM_A_LIGHT", "palette.prism.a_light"),
        ("PRISM_B_LIGHT", "palette.prism.b_light"),
        ("PRISM_C_LIGHT", "palette.prism.c_light"),
        ("PRISM_CTA_START", "palette.prism.cta_start"),
        ("PRISM_CTA_MID", "palette.prism.cta_mid"),
        ("PRISM_CTA_END", "palette.prism.cta_end"),
        ("AURORA_A_DARK", "palette.aurora.a_dark"),
        ("AURORA_B_DARK", "palette.aurora.b_dark"),
        ("AURORA_C_DARK", "palette.aurora.c_dark"),
        ("AURORA_A_LIGHT", "palette.aurora.a_light"),
        ("AURORA_B_LIGHT", "palette.aurora.b_light"),
        ("AURORA_C_LIGHT", "palette.aurora.c_light"),
        ("AURORA_CTA_START", "palette.aurora.cta_start"),
        ("AURORA_CTA_MID", "palette.aurora.cta_mid"),
        ("AURORA_CTA_END", "palette.aurora.cta_end"),
        ("VELVET_A_DARK", "palette.velvet.a_dark"),
        ("VELVET_B_DARK", "palette.velvet.b_dark"),
        ("VELVET_C_DARK", "palette.velvet.c_dark"),
        ("VELVET_A_LIGHT", "palette.velvet.a_light"),
        ("VELVET_B_LIGHT", "palette.velvet.b_light"),
        ("VELVET_C_LIGHT", "palette.velvet.c_light"),
        ("VELVET_CTA_START", "palette.velvet.cta_start"),
        ("VELVET_CTA_MID", "palette.velvet.cta_mid"),
        ("VELVET_CTA_END", "palette.velvet.cta_end"),
        ("MINT_A_DARK", "palette.mint.a_dark"),
        ("MINT_B_DARK", "palette.mint.b_dark"),
        ("MINT_C_DARK", "palette.mint.c_dark"),
        ("MINT_A_LIGHT", "palette.mint.a_light"),
        ("MINT_B_LIGHT", "palette.mint.b_light"),
        ("MINT_C_LIGHT", "palette.mint.c_light"),
        ("MINT_CTA_START", "palette.mint.cta_start"),
        ("MINT_CTA_MID", "palette.mint.cta_mid"),
        ("MINT_CTA_END", "palette.mint.cta_end"),
        ("MONO_A_DARK", "palette.mono.a_dark"),
        ("MONO_B_DARK", "palette.mono.b_dark"),
        ("MONO_C_DARK", "palette.mono.c_dark"),
        ("MONO_A_LIGHT", "palette.mono.a_light"),
        ("MONO_B_LIGHT", "palette.mono.b_light"),
        ("MONO_C_LIGHT", "palette.mono.c_light"),
        ("MONO_CTA_START", "palette.mono.cta_start"),
        ("MONO_CTA_MID", "palette.mono.cta_mid"),
        ("MONO_CTA_END", "palette.mono.cta_end"),
        // Semantic Acoustic Palette
        ("FEMALE_DARK", "palette.acoustic.female_dark"),
        ("FEMALE_GLOW_DARK", "palette.acoustic.female_glow_dark"),
        ("FEMALE_BG_DARK", "palette.acoustic.female_bg_dark"),
        ("FEMALE_LIGHT", "palette.acoustic.female_light"),
        ("FEMALE_GLOW_LIGHT", "palette.acoustic.female_glow_light"),
        ("FEMALE_BG_LIGHT", "palette.acoustic.female_bg_light"),
        ("FEMALE_BTN", "palette.acoustic.female_btn"),
        ("MALE_DARK", "palette.acoustic.male_dark"),
        ("MALE_GLOW_DARK", "palette.acoustic.male_glow_dark"),
        ("MALE_BG_DARK", "palette.acoustic.male_bg_dark"),
        ("MALE_LIGHT", "palette.acoustic.male_light"),
        ("MALE_GLOW_LIGHT", "palette.acoustic.male_glow_light"),
        ("MALE_BG_LIGHT", "palette.acoustic.male_bg_light"),
        ("MALE_BTN", "palette.acoustic.male_btn"),
        ("BALANCED_DARK", "palette.acoustic.balanced_dark"),
        ("BALANCED_BG_DARK", "palette.acoustic.balanced_bg_dark"),
        ("BALANCED_LIGHT", "palette.acoustic.balanced_light"),
        ("BALANCED_BG_LIGHT", "palette.acoustic.balanced_bg_light"),
        ("NB_BTN", "palette.acoustic.nb_btn"),
        ("OVERLAP_DARK", "palette.acoustic.overlap_dark"),
        ("OVERLAP_BG_DARK", "palette.acoustic.overlap_bg_dark"),
        ("OVERLAP_LIGHT", "palette.acoustic.overlap_light"),
        ("OVERLAP_BG_LIGHT", "palette.acoustic.overlap_bg_light"),
        ("WARN_TXT_DARK", "palette.acoustic.warn_txt_dark"),
        ("WARN_TXT_LIGHT", "palette.acoustic.warn_txt_light"),
        ("EMERALD_DARK", "palette.acoustic.emerald_dark"),
        ("EMERALD_BG_DARK", "palette.acoustic.emerald_bg_dark"),
        ("EMERALD_LIGHT", "palette.acoustic.emerald_light"),
        ("EMERALD_BG_LIGHT", "palette.acoustic.emerald_bg_light"),
        ("MINT_AC_DARK", "palette.acoustic.mint_dark"),
        ("MINT_AC_LIGHT", "palette.acoustic.mint_light"),
        ("CORAL_DARK", "palette.acoustic.coral_dark"),
        ("CORAL_BG_DARK", "palette.acoustic.coral_bg_dark"),
        ("CORAL_LIGHT", "palette.acoustic.coral_light"),
        ("CORAL_BG_LIGHT", "palette.acoustic.coral_bg_light"),
        ("CORAL_BTN", "palette.acoustic.coral_btn"),
        ("AMBER_DARK", "palette.acoustic.amber_dark"),
        ("AMBER_LIGHT", "palette.acoustic.amber_light"),
        ("GOLD_DARK", "palette.gold.primary_dark"),
        ("GOLD_HI_DARK", "palette.gold.highlight_dark"),
        ("GOLD_LIGHT", "palette.gold.primary_light"),
        ("GOLD_HI_LIGHT", "palette.gold.highlight_light"),
        // Obsidian Solid Surfaces
        ("OBS_BG_BASE", "surfaces.obsidian.bg_base"),
        ("OBS_BG_ELEVATED", "surfaces.obsidian.bg_elevated"),
        ("OBS_CARD_SOLID", "surfaces.obsidian.card_solid"),
        ("OBS_CHART_BG", "surfaces.obsidian.chart_bg"),
        ("OBS_GRID_LINE", "surfaces.obsidian.grid_line"),
        ("OBS_TEXT_PRIMARY", "surfaces.obsidian.text_primary"),
        ("OBS_TEXT_SECONDARY", "surfaces.obsidian.text_secondary"),
        ("OBS_TEXT_MUTED", "surfaces.obsidian.text_muted"),
        ("OBS_NEEDLE", "surfaces.obsidian.needle"),
        ("OBS_BASE_GRAD_0", "surfaces.obsidian.base_grad_0"),
        ("OBS_BASE_GRAD_1", "surfaces.obsidian.base_grad_1"),
        ("OBS_BASE_GRAD_2", "surfaces.obsidian.base_grad_2"),
        ("OBS_BADGE_RING", "surfaces.obsidian.badge_ring"),
        ("OBS_BADGE_INK", "surfaces.obsidian.badge_ink"),
        // Porcelain Solid Surfaces
        ("POR_BG_BASE", "surfaces.porcelain.bg_base"),
        ("POR_BG_ELEVATED", "surfaces.porcelain.bg_elevated"),
        ("POR_CHROME_BG_SOLID", "surfaces.porcelain.chrome_bg_solid"),
        ("POR_GLASS_BG_SOLID", "surfaces.porcelain.glass_bg_solid"),
        ("POR_CARD_SOLID", "surfaces.porcelain.card_solid"),
        ("POR_CARD_HOVER", "surfaces.porcelain.card_hover"),
        ("POR_INSET_BG", "surfaces.porcelain.inset_bg"),
        ("POR_INPUT_BG", "surfaces.porcelain.input_bg"),
        ("POR_SEGMENT_BG", "surfaces.porcelain.segment_bg"),
        ("POR_SUM_BG", "surfaces.porcelain.sum_bg"),
        ("POR_CHART_BG", "surfaces.porcelain.chart_bg"),
        ("POR_GRID_LINE", "surfaces.porcelain.grid_line"),
        ("POR_TEXT_PRIMARY", "surfaces.porcelain.text_primary"),
        ("POR_TEXT_SECONDARY", "surfaces.porcelain.text_secondary"),
        ("POR_TEXT_MUTED", "surfaces.porcelain.text_muted"),
        ("POR_NEEDLE", "surfaces.porcelain.needle"),
        ("POR_BASE_GRAD_0", "surfaces.porcelain.base_grad_0"),
        ("POR_BASE_GRAD_1", "surfaces.porcelain.base_grad_1"),
        ("POR_BASE_GRAD_2", "surfaces.porcelain.base_grad_2"),
        ("POR_BTN_GLASS_HOV_0", "surfaces.porcelain.btn_glass_hov_0"),
        ("POR_BTN_GLASS_HOV_1", "surfaces.porcelain.btn_glass_hov_1"),
        ("POR_BTN_GLASS_PRS_0", "surfaces.porcelain.btn_glass_prs_0"),
        ("POR_BTN_GLASS_PRS_1", "surfaces.porcelain.btn_glass_prs_1"),
        ("POR_BADGE_RING", "surfaces.porcelain.badge_ring"),
        ("POR_BADGE_INK", "surfaces.porcelain.badge_ink"),
        // WCAG AAA High Contrast Dark (solid hex tokens)
        ("HC_DARK_ACCENT_A", "hc.dark.accent_a"),
        ("HC_DARK_ACCENT_B", "hc.dark.accent_b"),
        ("HC_DARK_ACCENT_C", "hc.dark.accent_c"),
        ("HC_DARK_FEMALE", "hc.dark.female"),
        ("HC_DARK_FEMALE_BG", "hc.dark.female_bg"),
        ("HC_DARK_FEMALE_BTN", "hc.dark.female_btn"),
        ("HC_DARK_MALE", "hc.dark.male"),
        ("HC_DARK_MALE_BG", "hc.dark.male_bg"),
        ("HC_DARK_MALE_BTN", "hc.dark.male_btn"),
        ("HC_DARK_BALANCED", "hc.dark.balanced"),
        ("HC_DARK_BALANCED_BG", "hc.dark.balanced_bg"),
        ("HC_DARK_NB_BTN", "hc.dark.nb_btn"),
        ("HC_DARK_OVERLAP", "hc.dark.overlap"),
        ("HC_DARK_OVERLAP_BG", "hc.dark.overlap_bg"),
        ("HC_DARK_WARN_TXT", "hc.dark.warn_txt"),
        ("HC_DARK_EMERALD", "hc.dark.emerald"),
        ("HC_DARK_EMERALD_BG", "hc.dark.emerald_bg"),
        ("HC_DARK_MINT", "hc.dark.mint"),
        ("HC_DARK_CORAL", "hc.dark.coral"),
        ("HC_DARK_CORAL_BG", "hc.dark.coral_bg"),
        ("HC_DARK_CORAL_BTN", "hc.dark.coral_btn"),
        ("HC_DARK_AMBER", "hc.dark.amber"),
        ("HC_DARK_GOLD", "hc.dark.gold"),
        ("HC_DARK_GOLD_HI", "hc.dark.gold_hi"),
        ("HC_DARK_GOLD_BG", "hc.dark.gold_bg"),
        ("HC_DARK_BG_BASE", "hc.dark.bg_base"),
        ("HC_DARK_BG_ELEVATED", "hc.dark.bg_elevated"),
        ("HC_DARK_CHROME_BG", "hc.dark.chrome_bg"),
        ("HC_DARK_GLASS_BG", "hc.dark.glass_bg"),
        ("HC_DARK_CARD_SOLID", "hc.dark.card_solid"),
        ("HC_DARK_CARD_HOVER", "hc.dark.card_hover"),
        ("HC_DARK_CARD_SELECTED", "hc.dark.card_selected"),
        ("HC_DARK_INSET_BG", "hc.dark.inset_bg"),
        ("HC_DARK_INPUT_BG", "hc.dark.input_bg"),
        ("HC_DARK_PILL_BG", "hc.dark.pill_bg"),
        ("HC_DARK_PILL_HOVER", "hc.dark.pill_hover"),
        ("HC_DARK_PILL_PRESSED", "hc.dark.pill_pressed"),
        ("HC_DARK_DROPDOWN_BG", "hc.dark.dropdown_bg"),
        ("HC_DARK_TRACK_BG", "hc.dark.track_bg"),
        ("HC_DARK_SEGMENT_BG", "hc.dark.segment_bg"),
        ("HC_DARK_FLOATING_PILL_BG", "hc.dark.floating_pill_bg"),
        ("HC_DARK_CHART_BG", "hc.dark.chart_bg"),
        ("HC_DARK_GRID_LINE", "hc.dark.grid_line"),
        ("HC_DARK_CHART_CARD_BG", "hc.dark.chart_card_bg"),
        ("HC_DARK_CHART_CARD_BORDER", "hc.dark.chart_card_border"),
        ("HC_DARK_CHART_SUM_BG", "hc.dark.chart_sum_bg"),
        ("HC_DARK_CHART_SUM_BORDER", "hc.dark.chart_sum_border"),
        ("HC_DARK_BORDER_STRONG", "hc.dark.border_strong"),
        ("HC_DARK_TEXT_PRIMARY", "hc.dark.text_primary"),
        ("HC_DARK_TEXT_SECONDARY", "hc.dark.text_secondary"),
        ("HC_DARK_TEXT_MUTED", "hc.dark.text_muted"),
        ("HC_DARK_CTA_START", "hc.dark.cta_start"),
        ("HC_DARK_CTA_MID", "hc.dark.cta_mid"),
        ("HC_DARK_CTA_END", "hc.dark.cta_end"),
        // WCAG AAA High Contrast Light (solid hex tokens)
        ("HC_LIGHT_ACCENT_A", "hc.light.accent_a"),
        ("HC_LIGHT_ACCENT_B", "hc.light.accent_b"),
        ("HC_LIGHT_ACCENT_C", "hc.light.accent_c"),
        ("HC_LIGHT_FEMALE", "hc.light.female"),
        ("HC_LIGHT_FEMALE_BG", "hc.light.female_bg"),
        ("HC_LIGHT_FEMALE_BTN", "hc.light.female_btn"),
        ("HC_LIGHT_MALE", "hc.light.male"),
        ("HC_LIGHT_MALE_BG", "hc.light.male_bg"),
        ("HC_LIGHT_MALE_BTN", "hc.light.male_btn"),
        ("HC_LIGHT_BALANCED", "hc.light.balanced"),
        ("HC_LIGHT_BALANCED_BG", "hc.light.balanced_bg"),
        ("HC_LIGHT_NB_BTN", "hc.light.nb_btn"),
        ("HC_LIGHT_OVERLAP", "hc.light.overlap"),
        ("HC_LIGHT_OVERLAP_BG", "hc.light.overlap_bg"),
        ("HC_LIGHT_WARN_TXT", "hc.light.warn_txt"),
        ("HC_LIGHT_EMERALD", "hc.light.emerald"),
        ("HC_LIGHT_EMERALD_BG", "hc.light.emerald_bg"),
        ("HC_LIGHT_MINT", "hc.light.mint"),
        ("HC_LIGHT_CORAL", "hc.light.coral"),
        ("HC_LIGHT_CORAL_BG", "hc.light.coral_bg"),
        ("HC_LIGHT_CORAL_BTN", "hc.light.coral_btn"),
        ("HC_LIGHT_AMBER", "hc.light.amber"),
        ("HC_LIGHT_GOLD", "hc.light.gold"),
        ("HC_LIGHT_GOLD_HI", "hc.light.gold_hi"),
        ("HC_LIGHT_GOLD_BG", "hc.light.gold_bg"),
        ("HC_LIGHT_BG_BASE", "hc.light.bg_base"),
        ("HC_LIGHT_BG_ELEVATED", "hc.light.bg_elevated"),
        ("HC_LIGHT_CHROME_BG", "hc.light.chrome_bg"),
        ("HC_LIGHT_GLASS_BG", "hc.light.glass_bg"),
        ("HC_LIGHT_CARD_SOLID", "hc.light.card_solid"),
        ("HC_LIGHT_CARD_HOVER", "hc.light.card_hover"),
        ("HC_LIGHT_CARD_SELECTED", "hc.light.card_selected"),
        ("HC_LIGHT_INSET_BG", "hc.light.inset_bg"),
        ("HC_LIGHT_INPUT_BG", "hc.light.input_bg"),
        ("HC_LIGHT_PILL_BG", "hc.light.pill_bg"),
        ("HC_LIGHT_PILL_HOVER", "hc.light.pill_hover"),
        ("HC_LIGHT_PILL_PRESSED", "hc.light.pill_pressed"),
        ("HC_LIGHT_DROPDOWN_BG", "hc.light.dropdown_bg"),
        ("HC_LIGHT_TRACK_BG", "hc.light.track_bg"),
        ("HC_LIGHT_SEGMENT_BG", "hc.light.segment_bg"),
        ("HC_LIGHT_FLOATING_PILL_BG", "hc.light.floating_pill_bg"),
        ("HC_LIGHT_CHART_BG", "hc.light.chart_bg"),
        ("HC_LIGHT_GRID_LINE", "hc.light.grid_line"),
        ("HC_LIGHT_CHART_CARD_BG", "hc.light.chart_card_bg"),
        ("HC_LIGHT_CHART_CARD_BORDER", "hc.light.chart_card_border"),
        ("HC_LIGHT_CHART_SUM_BG", "hc.light.chart_sum_bg"),
        ("HC_LIGHT_CHART_SUM_BORDER", "hc.light.chart_sum_border"),
        ("HC_LIGHT_BORDER_STRONG", "hc.light.border_strong"),
        ("HC_LIGHT_TEXT_PRIMARY", "hc.light.text_primary"),
        ("HC_LIGHT_TEXT_SECONDARY", "hc.light.text_secondary"),
        ("HC_LIGHT_TEXT_MUTED", "hc.light.text_muted"),
        ("HC_LIGHT_CTA_START", "hc.light.cta_start"),
        ("HC_LIGHT_CTA_MID", "hc.light.cta_mid"),
        ("HC_LIGHT_CTA_END", "hc.light.cta_end"),
    ];

    for (name, key) in rust_hex_keys {
        let (r, g, b) = parse_hex_u8(get(key));
        let (rf, gf, bf) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        rs_out.push_str(&format!(
            "pub const {name}_U8: [u8; 3] = [{r}, {g}, {b}];\n"
        ));
        rs_out.push_str(&format!(
            "pub const {name}: [f32; 3] = [{rf:.5}, {gf:.5}, {bf:.5}];\n"
        ));
    }

    // Translucent RGBA tokens (alpha-bearing surfaces, borders, glass button gradients)
    let rust_rgba_keys = [
        ("OBS_CHROME_BG_RGBA", "surfaces.obsidian.chrome_bg"),
        ("OBS_CHROME_BG_GPU_RGBA", "surfaces.obsidian.chrome_bg_gpu"),
        ("OBS_GLASS_BG_RGBA", "surfaces.obsidian.glass_bg"),
        ("OBS_GLASS_BG_GPU_RGBA", "surfaces.obsidian.glass_bg_gpu"),
        ("OBS_CARD_BG_RGBA", "surfaces.obsidian.card_bg"),
        ("OBS_CARD_HOVER_RGBA", "surfaces.obsidian.card_hover"),
        ("OBS_INSET_BG_RGBA", "surfaces.obsidian.inset_bg"),
        ("OBS_INPUT_BG_RGBA", "surfaces.obsidian.input_bg"),
        ("OBS_PILL_BG_RGBA", "surfaces.obsidian.pill_bg"),
        ("OBS_PILL_HOVER_RGBA", "surfaces.obsidian.pill_hover"),
        ("OBS_DROPDOWN_BG_RGBA", "surfaces.obsidian.dropdown_bg"),
        ("OBS_SCRIM_BG_RGBA", "surfaces.obsidian.scrim_bg"),
        ("OBS_TRACK_BG_RGBA", "surfaces.obsidian.track_bg"),
        ("OBS_SEGMENT_BG_RGBA", "surfaces.obsidian.segment_bg"),
        ("OBS_FLOATING_PILL_BG_RGBA", "surfaces.obsidian.floating_pill_bg"),
        ("OBS_SUM_BG_RGBA", "surfaces.obsidian.sum_bg"),
        ("OBS_BORDER_CHROME_RGBA", "surfaces.obsidian.border_chrome"),
        ("OBS_BORDER_CARD_RGBA", "surfaces.obsidian.border_card"),
        ("OBS_BORDER_STRONG_RGBA", "surfaces.obsidian.border_strong"),
        ("OBS_SPECULAR_TOP_RGBA", "surfaces.obsidian.specular_top"),
        ("OBS_DIVIDER_RGBA", "surfaces.obsidian.divider"),
        ("OBS_SHEEN_HI_RGBA", "surfaces.obsidian.sheen_hi"),
        ("OBS_BTN_GLASS_0_RGBA", "surfaces.obsidian.btn_glass_0"),
        ("OBS_BTN_GLASS_1_RGBA", "surfaces.obsidian.btn_glass_1"),
        ("OBS_BTN_GLASS_HOV_0_RGBA", "surfaces.obsidian.btn_glass_hov_0"),
        ("OBS_BTN_GLASS_HOV_1_RGBA", "surfaces.obsidian.btn_glass_hov_1"),
        ("OBS_BTN_GLASS_PRS_0_RGBA", "surfaces.obsidian.btn_glass_prs_0"),
        ("OBS_BTN_GLASS_PRS_1_RGBA", "surfaces.obsidian.btn_glass_prs_1"),
        ("POR_CHROME_BG_RGBA", "surfaces.porcelain.chrome_bg"),
        ("POR_GLASS_BG_RGBA", "surfaces.porcelain.glass_bg"),
        ("POR_CARD_BG_RGBA", "surfaces.porcelain.card_bg"),
        ("POR_PILL_BG_RGBA", "surfaces.porcelain.pill_bg"),
        ("POR_PILL_HOVER_RGBA", "surfaces.porcelain.pill_hover"),
        ("POR_DROPDOWN_BG_RGBA", "surfaces.porcelain.dropdown_bg"),
        ("POR_SCRIM_BG_RGBA", "surfaces.porcelain.scrim_bg"),
        ("POR_TRACK_BG_RGBA", "surfaces.porcelain.track_bg"),
        ("POR_FLOATING_PILL_BG_RGBA", "surfaces.porcelain.floating_pill_bg"),
        ("POR_BORDER_CHROME_RGBA", "surfaces.porcelain.border_chrome"),
        ("POR_BORDER_CARD_RGBA", "surfaces.porcelain.border_card"),
        ("POR_BORDER_STRONG_RGBA", "surfaces.porcelain.border_strong"),
        ("POR_SPECULAR_TOP_RGBA", "surfaces.porcelain.specular_top"),
        ("POR_DIVIDER_RGBA", "surfaces.porcelain.divider"),
        ("POR_SHEEN_HI_RGBA", "surfaces.porcelain.sheen_hi"),
        ("POR_BTN_GLASS_0_RGBA", "surfaces.porcelain.btn_glass_0"),
        ("POR_BTN_GLASS_1_RGBA", "surfaces.porcelain.btn_glass_1"),
        ("HC_DARK_BORDER_CARD_RGBA", "hc.dark.border_card"),
        ("HC_DARK_DIVIDER_RGBA", "hc.dark.divider"),
        ("HC_LIGHT_BORDER_CARD_RGBA", "hc.light.border_card"),
        ("HC_LIGHT_DIVIDER_RGBA", "hc.light.divider"),
    ];

    for (name, key) in rust_rgba_keys {
        let [r, g, b, a] = parse_rgba_u8(get(key));
        rs_out.push_str(&format!(
            "pub const {name}: [u8; 4] = [{r}, {g}, {b}, {a}];\n"
        ));
    }

    for (name, key) in [
        ("RADIUS_SM", "metrics.radius_sm"),
        ("RADIUS_MD", "metrics.radius_md"),
        ("RADIUS_LG", "metrics.radius_lg"),
    ] {
        let v = parse_f32_token(key, get(key));
        rs_out.push_str(&format!("pub const {name}: f32 = {v:.2};\n"));
    }

    for preset in ["snappy", "bouncy", "smooth", "heavy"] {
        let up = preset.to_ascii_uppercase();
        let kk = format!("springs.{preset}.stiffness");
        let kd = format!("springs.{preset}.damping");
        let km = format!("springs.{preset}.mass");
        let k = parse_f32_token(&kk, get(&kk));
        let d = parse_f32_token(&kd, get(&kd));
        let m = parse_f32_token(&km, get(&km));
        rs_out.push_str(&format!(
            "pub const SPRING_{up}: (f32, f32, f32) = ({k:.3}, {d:.3}, {m:.3});\n"
        ));
    }

    std::fs::write(out_dir.join("design_tokens.rs"), rs_out)
        .expect("Failed to write design_tokens.rs");
}
