#![forbid(unsafe_code)]
//! Generate crisp Android launcher, adaptive (bg + fg), and Material You monochrome icons
//! directly from `vga-icon` so Desktop, Windows ICO, and Android icons share one source of truth.

use std::fs;
use std::path::{Path, PathBuf};
use vga_icon::{encode_png_rgba, render_icon_variant_rgba, IconVariant};

fn write_png(path: &Path, size: u32, variant: IconVariant) {
    let rgba = render_icon_variant_rgba(size, variant);
    let png = encode_png_rgba(&rgba, size, size).expect("PNG encode failed");
    fs::write(path, png).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn main() {
    let res_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("android/res"));

    let densities = [
        ("mdpi", 48u32, 108u32),
        ("hdpi", 72, 162),
        ("xhdpi", 96, 216),
        ("xxhdpi", 144, 324),
        ("xxxhdpi", 192, 432),
    ];

    for (dens, legacy_px, adapt_px) in densities {
        let mdir = res_dir.join(format!("mipmap-{dens}"));
        let ddir = res_dir.join(format!("drawable-{dens}"));
        fs::create_dir_all(&mdir).expect("create mipmap dir");
        fs::create_dir_all(&ddir).expect("create drawable dir");
        write_png(&mdir.join("ic_launcher.png"), legacy_px, IconVariant::StudioSquircle);
        write_png(&mdir.join("ic_launcher_round.png"), legacy_px, IconVariant::LegacyRound);
        write_png(&ddir.join("ic_launcher_background.png"), adapt_px, IconVariant::AdaptiveBg);
        write_png(&ddir.join("ic_launcher_foreground.png"), adapt_px, IconVariant::AdaptiveFg);
        write_png(&ddir.join("ic_launcher_monochrome.png"), adapt_px, IconVariant::AdaptiveMono);
    }

    let anydpi = res_dir.join("mipmap-anydpi-v26");
    fs::create_dir_all(&anydpi).expect("create mipmap-anydpi-v26");
    let adaptive_xml = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@drawable/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />
</adaptive-icon>
"#;
    fs::write(anydpi.join("ic_launcher.xml"), adaptive_xml).expect("write ic_launcher.xml");
    fs::write(anydpi.join("ic_launcher_round.xml"), adaptive_xml).expect("write ic_launcher_round.xml");
    println!("Generated unified Android studio icons in {}", res_dir.display());
}
