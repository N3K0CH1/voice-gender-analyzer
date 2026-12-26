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

    let cfg = slint_build::CompilerConfiguration::new().with_include_paths(vec![out_dir]);
    slint_build::compile_with_config("ui/app.slint", cfg)
        .expect("Failed to compile shared vga-ui Slint UI");
}
