fn main() {
    println!("cargo:rerun-if-changed=ui/app.slint");
    println!("cargo:rerun-if-changed=ui/theme.slint");
    println!("cargo:rerun-if-changed=ui/types.slint");
    println!("cargo:rerun-if-changed=ui/components.slint");
    println!("cargo:rerun-if-changed=ui/modals.slint");
    println!("cargo:rerun-if-changed=ui/views.slint");

    slint_build::compile("ui/app.slint").expect("Failed to compile Slint UI");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        compile_windows_resources();
    }
}

fn parse_pkg_version_quad() -> (u16, u16, u16, u16) {
    let raw = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "2.1.2".to_string());
    let mut parts = raw
        .split(['.', '-', '+'])
        .filter_map(|p| p.parse::<u16>().ok());
    let maj = parts.next().unwrap_or(2);
    let min = parts.next().unwrap_or(1);
    let pat = parts.next().unwrap_or(0);
    let bld = parts.next().unwrap_or(0);
    (maj, min, pat, bld)
}

fn compile_windows_resources() {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let ico_path = out_dir.join("vga_app.ico");

    // Generate crisp multi-size true-RGBA transparent PNG-in-ICO frames (16, 32, 48, 256 px)
    // directly from our glossy procedural studio icon so taskbar, desktop & Alt-Tab icons are pixel-sharp.
    let mut png_blobs: Vec<(u32, Vec<u8>)> = Vec::with_capacity(4);
    for sz in [16u32, 32, 48, 256] {
        let rgba = vga_charts::render_studio_icon_rgba(sz);
        if let Some(png) = vga_core::encode_png_rgba_mem(&rgba, sz, sz) {
            png_blobs.push((sz, png));
        }
    }

    if !png_blobs.is_empty() {
        let mut ico = Vec::new();
        // ICONDIR header (6 bytes)
        ico.extend_from_slice(&0u16.to_le_bytes());
        ico.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (ICO)
        ico.extend_from_slice(&(png_blobs.len() as u16).to_le_bytes());

        let mut offset = 6u32 + (png_blobs.len() as u32) * 16;
        for (sz, blob) in &png_blobs {
            let dim: u8 = if *sz >= 256 { 0 } else { *sz as u8 };
            ico.push(dim); // width
            ico.push(dim); // height
            ico.push(0); // color count
            ico.push(0); // reserved
            ico.extend_from_slice(&1u16.to_le_bytes()); // planes
            ico.extend_from_slice(&32u16.to_le_bytes()); // 32-bit RGBA
            ico.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            ico.extend_from_slice(&offset.to_le_bytes());
            offset += blob.len() as u32;
        }
        for (_, blob) in &png_blobs {
            ico.extend_from_slice(blob);
        }
        std::fs::write(&ico_path, ico).expect("Failed to write vga_app.ico");
    }

    let (maj, min, pat, bld) = parse_pkg_version_quad();
    let ver_dot = format!("{maj}.{min}.{pat}.{bld}");
    let ver_comma = format!("{maj},{min},{pat},{bld}");

    let manifest_path = out_dir.join("vga_app.manifest");
    let manifest_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity version="{ver_dot}" processorArchitecture="amd64" name="N3K0CH1.VoiceGenderAnalyzer" type="win32"/>
  <description>Voice Gender &amp; Acoustic Analyzer</description>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/PM</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
    </asmv3:windowsSettings>
  </asmv3:application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
    </application>
  </compatibility>
</assembly>
"#
    );
    std::fs::write(&manifest_path, manifest_xml).expect("Failed to write manifest");

    let rc_path = out_dir.join("vga_res.rc");
    let mut rc = String::from("#pragma code_page(65001)\n");
    if ico_path.exists() {
        let p = ico_path.to_string_lossy().replace('\\', "/");
        rc.push_str(&format!("1 ICON \"{}\"\n", p));
    }
    let mp = manifest_path.to_string_lossy().replace('\\', "/");
    rc.push_str(&format!("1 24 \"{}\"\n", mp));
    rc.push_str(&format!(
        r#"1 VERSIONINFO
FILEVERSION {ver_comma}
PRODUCTVERSION {ver_comma}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "N3K0CH1"
            VALUE "FileDescription", "Voice Gender & Acoustic Analyzer (Offline 5-Pillar Acoustic Studio)"
            VALUE "FileVersion", "{ver_dot}"
            VALUE "InternalName", "VoiceGenderAnalyzer"
            VALUE "LegalCopyright", "Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0"
            VALUE "OriginalFilename", "VoiceGenderAnalyzer-windows-x86_64.exe"
            VALUE "ProductName", "Voice Gender & Acoustic Analyzer"
            VALUE "ProductVersion", "{ver_dot}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    ));
    std::fs::write(&rc_path, rc).expect("Failed to write vga_res.rc");

    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        let res_file = out_dir.join("vga_res.res");
        match std::process::Command::new("rc.exe")
            .args([
                "/nologo",
                "/c65001",
                "/fo",
                res_file.to_str().unwrap(),
                rc_path.to_str().unwrap(),
            ])
            .status()
        {
            Ok(status) if status.success() => {
                println!("cargo:rustc-link-arg={}", res_file.display());
            }
            Ok(status) => {
                println!("cargo:warning=rc.exe exited with {status}; skipping Windows resource embedding");
            }
            Err(_) => {
                println!("cargo:warning=rc.exe not found in PATH; building Windows MSVC binary without embedded icon/version resources");
            }
        }
        return;
    }

    let res_obj = out_dir.join("vga_res.o");
    let windres = if std::env::consts::OS == "windows" {
        "windres"
    } else {
        "x86_64-w64-mingw32-windres"
    };
    let status = std::process::Command::new(windres)
        .args([
            "-c",
            "65001",
            "-O",
            "coff",
            "-i",
            rc_path.to_str().unwrap(),
            "-o",
            res_obj.to_str().unwrap(),
        ])
        .status()
        .expect("Failed to execute windres for Windows resources");
    assert!(status.success(), "windres failed with status {status}");

    println!("cargo:rustc-link-arg={}", res_obj.display());
}
