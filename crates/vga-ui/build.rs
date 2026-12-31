use std::path::PathBuf;

include!("font_dedup.rs");

fn main() {
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=font_dedup.rs");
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
    let patched = deduplicate_slint_embedded_fonts(&generated)
        .expect("Failed to deduplicate Slint embedded font resources");
    std::fs::write(&app_rs_path, patched)
        .expect("Failed to write font-deduplicated Slint app.rs");
}
