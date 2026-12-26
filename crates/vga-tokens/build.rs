#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 N3K0CH1
// Generates `$OUT_DIR/design_tokens.rs` and `$OUT_DIR/tokens_generated.slint` from `tokens.toml`.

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
            map.insert(full_key, val.to_string());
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

fn parse_f32_token(key: &str, raw: &str) -> f32 {
    raw.trim()
        .parse::<f32>()
        .unwrap_or_else(|e| panic!("Expected numeric f32 for `{key}`, got `{raw}` ({e})"))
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

    // 1. Emit `$OUT_DIR/tokens_generated.slint` (also exposed via `SLINT_TOKENS_SOURCE` const!)
    let mut slint_out = String::with_capacity(6144);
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

    let slint_color_keys = [
        // 5 Studio Atmospheres
        ("prism-a-dark", "palette.prism.a_dark"),
        ("prism-b-dark", "palette.prism.b_dark"),
        ("prism-c-dark", "palette.prism.c_dark"),
        ("prism-a-light", "palette.prism.a_light"),
        ("prism-b-light", "palette.prism.b_light"),
        ("prism-c-light", "palette.prism.c_light"),
        ("aurora-a-dark", "palette.aurora.a_dark"),
        ("aurora-b-dark", "palette.aurora.b_dark"),
        ("aurora-c-dark", "palette.aurora.c_dark"),
        ("aurora-a-light", "palette.aurora.a_light"),
        ("aurora-b-light", "palette.aurora.b_light"),
        ("aurora-c-light", "palette.aurora.c_light"),
        ("velvet-a-dark", "palette.velvet.a_dark"),
        ("velvet-b-dark", "palette.velvet.b_dark"),
        ("velvet-c-dark", "palette.velvet.c_dark"),
        ("velvet-a-light", "palette.velvet.a_light"),
        ("velvet-b-light", "palette.velvet.b_light"),
        ("velvet-c-light", "palette.velvet.c_light"),
        ("mint-a-dark", "palette.mint.a_dark"),
        ("mint-b-dark", "palette.mint.b_dark"),
        ("mint-c-dark", "palette.mint.c_dark"),
        ("mint-a-light", "palette.mint.a_light"),
        ("mint-b-light", "palette.mint.b_light"),
        ("mint-c-light", "palette.mint.c_light"),
        ("mono-a-dark", "palette.mono.a_dark"),
        ("mono-b-dark", "palette.mono.b_dark"),
        ("mono-c-dark", "palette.mono.c_dark"),
        ("mono-a-light", "palette.mono.a_light"),
        ("mono-b-light", "palette.mono.b_light"),
        ("mono-c-light", "palette.mono.c_light"),
        // Invariant Acoustic Semantic Palette
        ("female-dark", "palette.acoustic.female_dark"),
        ("female-bg-dark", "palette.acoustic.female_bg_dark"),
        ("female-light", "palette.acoustic.female_light"),
        ("female-bg-light", "palette.acoustic.female_bg_light"),
        ("male-dark", "palette.acoustic.male_dark"),
        ("male-bg-dark", "palette.acoustic.male_bg_dark"),
        ("male-light", "palette.acoustic.male_light"),
        ("male-bg-light", "palette.acoustic.male_bg_light"),
        ("balanced-dark", "palette.acoustic.balanced_dark"),
        ("balanced-bg-dark", "palette.acoustic.balanced_bg_dark"),
        ("balanced-light", "palette.acoustic.balanced_light"),
        ("balanced-bg-light", "palette.acoustic.balanced_bg_light"),
        ("overlap-dark", "palette.acoustic.overlap_dark"),
        ("overlap-bg-dark", "palette.acoustic.overlap_bg_dark"),
        ("overlap-light", "palette.acoustic.overlap_light"),
        ("overlap-bg-light", "palette.acoustic.overlap_bg_light"),
        ("emerald-dark", "palette.acoustic.emerald_dark"),
        ("emerald-bg-dark", "palette.acoustic.emerald_bg_dark"),
        ("emerald-light", "palette.acoustic.emerald_light"),
        ("emerald-bg-light", "palette.acoustic.emerald_bg_light"),
        ("mint-ac-dark", "palette.acoustic.mint_dark"),
        ("mint-ac-light", "palette.acoustic.mint_light"),
        ("coral-dark", "palette.acoustic.coral_dark"),
        ("coral-bg-dark", "palette.acoustic.coral_bg_dark"),
        ("coral-light", "palette.acoustic.coral_light"),
        ("coral-bg-light", "palette.acoustic.coral_bg_light"),
        ("amber-dark", "palette.acoustic.amber_dark"),
        ("amber-light", "palette.acoustic.amber_light"),
        // Champagne Gold
        ("gold-dark", "palette.gold.primary_dark"),
        ("gold-hi-dark", "palette.gold.highlight_dark"),
        ("gold-light", "palette.gold.primary_light"),
        ("gold-hi-light", "palette.gold.highlight_light"),
        // Obsidian Studio Surfaces
        ("obs-bg-base", "surfaces.obsidian.bg_base"),
        ("obs-bg-elevated", "surfaces.obsidian.bg_elevated"),
        ("obs-chrome-bg", "surfaces.obsidian.chrome_bg"),
        ("obs-glass-bg", "surfaces.obsidian.glass_bg"),
        ("obs-card-bg", "surfaces.obsidian.card_bg"),
        ("obs-card-solid", "surfaces.obsidian.card_solid"),
        ("obs-card-hover", "surfaces.obsidian.card_hover"),
        ("obs-card-selected", "surfaces.obsidian.card_selected"),
        ("obs-inset-bg", "surfaces.obsidian.inset_bg"),
        ("obs-input-bg", "surfaces.obsidian.input_bg"),
        ("obs-pill-bg", "surfaces.obsidian.pill_bg"),
        ("obs-pill-hover", "surfaces.obsidian.pill_hover"),
        ("obs-dropdown-bg", "surfaces.obsidian.dropdown_bg"),
        ("obs-scrim-bg", "surfaces.obsidian.scrim_bg"),
        ("obs-track-bg", "surfaces.obsidian.track_bg"),
        ("obs-segment-bg", "surfaces.obsidian.segment_bg"),
        ("obs-border-chrome", "surfaces.obsidian.border_chrome"),
        ("obs-border-card", "surfaces.obsidian.border_card"),
        ("obs-border-strong", "surfaces.obsidian.border_strong"),
        ("obs-specular-top", "surfaces.obsidian.specular_top"),
        ("obs-divider", "surfaces.obsidian.divider"),
        ("obs-chart-bg", "surfaces.obsidian.chart_bg"),
        ("obs-text-primary", "surfaces.obsidian.text_primary"),
        ("obs-text-secondary", "surfaces.obsidian.text_secondary"),
        ("obs-text-muted", "surfaces.obsidian.text_muted"),
        ("obs-needle", "surfaces.obsidian.needle"),
        // Porcelain Paper Surfaces
        ("por-bg-base", "surfaces.porcelain.bg_base"),
        ("por-bg-elevated", "surfaces.porcelain.bg_elevated"),
        ("por-chrome-bg", "surfaces.porcelain.chrome_bg"),
        ("por-glass-bg", "surfaces.porcelain.glass_bg"),
        ("por-card-bg", "surfaces.porcelain.card_bg"),
        ("por-card-solid", "surfaces.porcelain.card_solid"),
        ("por-card-hover", "surfaces.porcelain.card_hover"),
        ("por-card-selected", "surfaces.porcelain.card_selected"),
        ("por-inset-bg", "surfaces.porcelain.inset_bg"),
        ("por-input-bg", "surfaces.porcelain.input_bg"),
        ("por-pill-bg", "surfaces.porcelain.pill_bg"),
        ("por-pill-hover", "surfaces.porcelain.pill_hover"),
        ("por-dropdown-bg", "surfaces.porcelain.dropdown_bg"),
        ("por-scrim-bg", "surfaces.porcelain.scrim_bg"),
        ("por-track-bg", "surfaces.porcelain.track_bg"),
        ("por-segment-bg", "surfaces.porcelain.segment_bg"),
        ("por-border-chrome", "surfaces.porcelain.border_chrome"),
        ("por-border-card", "surfaces.porcelain.border_card"),
        ("por-border-strong", "surfaces.porcelain.border_strong"),
        ("por-specular-top", "surfaces.porcelain.specular_top"),
        ("por-divider", "surfaces.porcelain.divider"),
        ("por-chart-bg", "surfaces.porcelain.chart_bg"),
        ("por-text-primary", "surfaces.porcelain.text_primary"),
        ("por-text-secondary", "surfaces.porcelain.text_secondary"),
        ("por-text-muted", "surfaces.porcelain.text_muted"),
        ("por-needle", "surfaces.porcelain.needle"),
    ];

    for (prop, key) in slint_color_keys {
        slint_out.push_str(&format!("    out property <color> {prop}: {};\n", get(key)));
    }
    for (prop, key) in [
        ("radius-sm", "metrics.radius_sm"),
        ("radius-md", "metrics.radius_md"),
        ("radius-lg", "metrics.radius_lg"),
        ("blur-overlay", "metrics.blur_overlay"),
        ("blur-chrome", "metrics.blur_chrome"),
        ("hero-height", "metrics.hero_height"),
        ("hero-compact-height", "metrics.hero_compact_height"),
    ] {
        slint_out.push_str(&format!("    out property <length> {prop}: {}px;\n", get(key)));
    }
    slint_out.push_str("}\n");

    std::fs::write(out_dir.join("tokens_generated.slint"), &slint_out)
        .expect("Failed to write tokens_generated.slint");

    // 2. Emit `$OUT_DIR/design_tokens.rs` with both `u8` RGB tuples (charts) & `f32` RGB (shaders)
    let mut rs_out = String::with_capacity(8192);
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
        ("PRISM_A_DARK", "palette.prism.a_dark"),
        ("PRISM_B_DARK", "palette.prism.b_dark"),
        ("PRISM_C_DARK", "palette.prism.c_dark"),
        ("PRISM_A_LIGHT", "palette.prism.a_light"),
        ("PRISM_B_LIGHT", "palette.prism.b_light"),
        ("PRISM_C_LIGHT", "palette.prism.c_light"),
        ("AURORA_A_DARK", "palette.aurora.a_dark"),
        ("AURORA_B_DARK", "palette.aurora.b_dark"),
        ("AURORA_C_DARK", "palette.aurora.c_dark"),
        ("AURORA_A_LIGHT", "palette.aurora.a_light"),
        ("AURORA_B_LIGHT", "palette.aurora.b_light"),
        ("AURORA_C_LIGHT", "palette.aurora.c_light"),
        ("VELVET_A_DARK", "palette.velvet.a_dark"),
        ("VELVET_B_DARK", "palette.velvet.b_dark"),
        ("VELVET_C_DARK", "palette.velvet.c_dark"),
        ("VELVET_A_LIGHT", "palette.velvet.a_light"),
        ("VELVET_B_LIGHT", "palette.velvet.b_light"),
        ("VELVET_C_LIGHT", "palette.velvet.c_light"),
        ("MINT_A_DARK", "palette.mint.a_dark"),
        ("MINT_B_DARK", "palette.mint.b_dark"),
        ("MINT_C_DARK", "palette.mint.c_dark"),
        ("MINT_A_LIGHT", "palette.mint.a_light"),
        ("MINT_B_LIGHT", "palette.mint.b_light"),
        ("MINT_C_LIGHT", "palette.mint.c_light"),
        ("MONO_A_DARK", "palette.mono.a_dark"),
        ("MONO_B_DARK", "palette.mono.b_dark"),
        ("MONO_C_DARK", "palette.mono.c_dark"),
        ("MONO_A_LIGHT", "palette.mono.a_light"),
        ("MONO_B_LIGHT", "palette.mono.b_light"),
        ("MONO_C_LIGHT", "palette.mono.c_light"),
        ("FEMALE_DARK", "palette.acoustic.female_dark"),
        ("FEMALE_GLOW_DARK", "palette.acoustic.female_glow_dark"),
        ("FEMALE_BG_DARK", "palette.acoustic.female_bg_dark"),
        ("FEMALE_LIGHT", "palette.acoustic.female_light"),
        ("FEMALE_GLOW_LIGHT", "palette.acoustic.female_glow_light"),
        ("FEMALE_BG_LIGHT", "palette.acoustic.female_bg_light"),
        ("MALE_DARK", "palette.acoustic.male_dark"),
        ("MALE_GLOW_DARK", "palette.acoustic.male_glow_dark"),
        ("MALE_BG_DARK", "palette.acoustic.male_bg_dark"),
        ("MALE_LIGHT", "palette.acoustic.male_light"),
        ("MALE_GLOW_LIGHT", "palette.acoustic.male_glow_light"),
        ("MALE_BG_LIGHT", "palette.acoustic.male_bg_light"),
        ("BALANCED_DARK", "palette.acoustic.balanced_dark"),
        ("BALANCED_BG_DARK", "palette.acoustic.balanced_bg_dark"),
        ("BALANCED_LIGHT", "palette.acoustic.balanced_light"),
        ("BALANCED_BG_LIGHT", "palette.acoustic.balanced_bg_light"),
        ("OVERLAP_DARK", "palette.acoustic.overlap_dark"),
        ("OVERLAP_BG_DARK", "palette.acoustic.overlap_bg_dark"),
        ("OVERLAP_LIGHT", "palette.acoustic.overlap_light"),
        ("OVERLAP_BG_LIGHT", "palette.acoustic.overlap_bg_light"),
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
        ("AMBER_DARK", "palette.acoustic.amber_dark"),
        ("AMBER_LIGHT", "palette.acoustic.amber_light"),
        ("GOLD_DARK", "palette.gold.primary_dark"),
        ("GOLD_HI_DARK", "palette.gold.highlight_dark"),
        ("GOLD_LIGHT", "palette.gold.primary_light"),
        ("GOLD_HI_LIGHT", "palette.gold.highlight_light"),
        ("OBS_BG_BASE", "surfaces.obsidian.bg_base"),
        ("OBS_BG_ELEVATED", "surfaces.obsidian.bg_elevated"),
        ("OBS_CARD_SOLID", "surfaces.obsidian.card_solid"),
        ("OBS_CHART_BG", "surfaces.obsidian.chart_bg"),
        ("OBS_GRID_LINE", "surfaces.obsidian.grid_line"),
        ("OBS_TEXT_PRIMARY", "surfaces.obsidian.text_primary"),
        ("OBS_TEXT_SECONDARY", "surfaces.obsidian.text_secondary"),
        ("OBS_TEXT_MUTED", "surfaces.obsidian.text_muted"),
        ("OBS_NEEDLE", "surfaces.obsidian.needle"),
        ("POR_BG_BASE", "surfaces.porcelain.bg_base"),
        ("POR_BG_ELEVATED", "surfaces.porcelain.bg_elevated"),
        ("POR_CARD_SOLID", "surfaces.porcelain.card_solid"),
        ("POR_CHART_BG", "surfaces.porcelain.chart_bg"),
        ("POR_GRID_LINE", "surfaces.porcelain.grid_line"),
        ("POR_TEXT_PRIMARY", "surfaces.porcelain.text_primary"),
        ("POR_TEXT_SECONDARY", "surfaces.porcelain.text_secondary"),
        ("POR_TEXT_MUTED", "surfaces.porcelain.text_muted"),
        ("POR_NEEDLE", "surfaces.porcelain.needle"),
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
