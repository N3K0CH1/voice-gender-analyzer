use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=../vga-tokens/tokens.toml");
    println!("cargo:rerun-if-changed=../../assets/fonts/SpaceGrotesk.ttf");
    println!("cargo:rerun-if-changed=../../assets/fonts/Inter.ttf");
    println!("cargo:rerun-if-changed=../../assets/fonts/JetBrainsMono.ttf");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(
        out_dir.join("tokens_generated.slint"),
        vga_tokens::SLINT_TOKENS_SOURCE,
    )
    .expect("Failed to write tokens_generated.slint");

    let cfg = slint_build::CompilerConfiguration::new().with_include_paths(vec![out_dir.clone()]);
    slint_build::compile_with_config("ui/app.slint", cfg)
        .expect("Failed to compile shared vga-ui Slint UI");

    // Deduplicate bundled SIL OFL font binaries: Slint emits `include_bytes!(".../*.ttf")` into
    // `app.rs` while `vga-tokens` already embeds the exact same 3 TTF slices (~1.20 MB) for
    // `vga-charts`/Parley. Redirecting Slint's statics to `::vga_tokens::FONT_*_BYTES` cuts
    // ~1.2 MB per target (~2.4 MB on the universal Android APK) with zero behavior change.
    let app_rs_path = out_dir.join("app.rs");
    let generated = std::fs::read_to_string(&app_rs_path)
        .expect("Failed to read generated Slint app.rs for font deduplication");
    let mut matched = [false; 3];
    let mut patched = String::with_capacity(generated.len());
    for line in generated.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("static SLINT_EMBEDDED_RESOURCE_") && line.contains("include_bytes") {
            let replacement = if line.contains("Inter.ttf") {
                matched[0] = true;
                Some("::vga_tokens::FONT_INTER_BYTES")
            } else if line.contains("JetBrainsMono.ttf") {
                matched[1] = true;
                Some("::vga_tokens::FONT_JETBRAINS_MONO_BYTES")
            } else if line.contains("SpaceGrotesk.ttf") {
                matched[2] = true;
                Some("::vga_tokens::FONT_SPACE_GROTESK_BYTES")
            } else {
                None
            };
            if let (Some(eq_pos), Some(target_const)) = (line.find('='), replacement) {
                patched.push_str(&line[..=eq_pos]);
                patched.push(' ');
                patched.push_str(target_const);
                patched.push_str(" ;\n");
                continue;
            }
        }
        patched.push_str(line);
        patched.push('\n');
    }
    assert!(
        matched.iter().all(|&m| m),
        "Expected all 3 Slint embedded font resources (Inter, JetBrainsMono, SpaceGrotesk) in app.rs, matched={matched:?}"
    );
    std::fs::write(&app_rs_path, patched)
        .expect("Failed to write font-deduplicated Slint app.rs");
}
