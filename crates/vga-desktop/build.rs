fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        compile_windows_resources();
    }
}

fn parse_pkg_version_quad() -> (u16, u16, u16, u16) {
    let raw = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION must be set by Cargo");
    let base = raw.split(['-', '+']).next().unwrap_or(&raw);
    let mut parts = base.split('.').filter_map(|p| p.parse::<u16>().ok());
    let maj = parts.next().expect("major version");
    let min = parts.next().expect("minor version");
    let pat = parts.next().unwrap_or(0);
    let bld = parts.next().unwrap_or(0);
    (maj, min, pat, bld)
}

fn compile_windows_resources() {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let ico_path = out_dir.join("vga_app.ico");

    // Generate crisp multi-size true-RGBA transparent PNG-in-ICO frames (16, 32, 48, 256 px)
    // directly from our zero-dependency vga-icon crate so taskbar & Alt-Tab icons are pixel-sharp.
    let ico = vga_icon::build_windows_ico().expect("Failed to generate Windows multi-size ICO");
    std::fs::write(&ico_path, ico).expect("Failed to write vga_app.ico");

    let (maj, min, pat, bld) = parse_pkg_version_quad();
    let ver_dot = format!("{maj}.{min}.{pat}.{bld}");
    let ver_comma = format!("{maj},{min},{pat},{bld}");
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "x86_64".into());
    let arch_tag = target_arch.as_str();

    let manifest_path = out_dir.join("vga_app.manifest");
    let manifest_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity version="{ver_dot}" processorArchitecture="*" name="N3K0CH1.VoiceGenderAnalyzer" type="win32"/>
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
        rc.push_str("1 ICON \"vga_app.ico\"\n");
    }
    rc.push_str("1 24 \"vga_app.manifest\"\n");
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
            VALUE "OriginalFilename", "VoiceGenderAnalyzer-windows-{arch_tag}.exe"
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
        println!("cargo:rerun-if-env-changed=RC");
        let rc_bin = std::env::var("RC").unwrap_or_else(|_| {
            if std::env::consts::OS == "windows" {
                "rc.exe".to_string()
            } else {
                "llvm-rc".to_string()
            }
        });
        let status = std::process::Command::new(&rc_bin)
            .current_dir(&out_dir)
            .args(["/nologo", "/c65001", "/fo", "vga_res.res", "vga_res.rc"])
            .status()
            .expect("Failed to execute Windows MSVC resource compiler (rc.exe / llvm-rc)");
        assert!(status.success(), "{rc_bin} failed with status {status}");
        println!("cargo:rustc-link-arg-bin=voice-gender-analyzer={}", res_file.display());
        return;
    }

    let res_obj = out_dir.join("vga_res.o");
    println!("cargo:rerun-if-env-changed=WINDRES");
    let windres = std::env::var("WINDRES").unwrap_or_else(|_| {
        if std::env::consts::OS == "windows" {
            "windres".to_string()
        } else {
            match target_arch.as_str() {
                "aarch64" => "aarch64-w64-mingw32-windres".to_string(),
                "x86" => "i686-w64-mingw32-windres".to_string(),
                _ => "x86_64-w64-mingw32-windres".to_string(),
            }
        }
    });
    let status = std::process::Command::new(&windres)
        .current_dir(&out_dir)
        .args(["-c", "65001", "-O", "coff", "-i", "vga_res.rc", "-o", "vga_res.o"])
        .status()
        .expect("Failed to execute windres for Windows resources");
    assert!(status.success(), "windres failed with status {status}");

    println!("cargo:rustc-link-arg-bin=voice-gender-analyzer={}", res_obj.display());
}
