//! Phase 4: All 3 Android Slint APKs (arm64-v8a, x86_64, universal) — Signature,
//! Manifest Privacy Invariants, 16 KB Alignment, Non-Empty classes.dex & 13 Native/JNI Exports.

use std::collections::{BTreeSet, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use vga_core::VGA_APP_VERSION;

use crate::apk::parse_zip_entries;
use crate::elf::{parse_elf64, EM_AARCH64, EM_X86_64};
use crate::{
    check_no_builder_path_leak, check_no_duplicate_embedded_fonts, find_subslice, pkg_version_parts,
};

const REQUIRED_ANDROID_EXPORTS: &[&str] = &[
    "ANativeActivity_onCreate",
    "android_main",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnUriSelected",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioFd",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioBytes",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioPcm",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioErrorCode",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnLiveStarted",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnLivePcmChunk",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnLiveErrorCode",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnExportResult",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnLifecyclePause",
    "Java_com_n3k0ch1_vga_MainActivity_nativeOnBackPressed",
];

fn verify_one_apk(
    root: &Path,
    apk: &Path,
    expected_abis: &[&str],
    bt_dir: &Path,
    jdk_bin: &Path,
) -> Result<String, String> {
    if !apk.is_file() {
        return Err(format!("Missing Android APK: {}", apk.display()));
    }
    let raw = fs::read(apk).map_err(|e| format!("read {}: {e}", apk.display()))?;

    // 1. apksigner verify + aapt2 dump badging + aapt2 dump xmltree privacy invariants
    let apksigner = bt_dir.join("apksigner");
    let aapt2 = bt_dir.join("aapt2");
    let mut sig_verified = false;
    if apksigner.is_file() && aapt2.is_file() {
        let cur_path = env::var("PATH").unwrap_or_default();
        let new_path = format!("{}:{cur_path}", jdk_bin.display());
        let st = Command::new(&apksigner)
            .env("PATH", &new_path)
            .args(["verify", &apk.to_string_lossy()])
            .stdout(Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !st.success() {
            return Err(format!("apksigner verify FAILED for {}", apk.display()));
        }

        let badg = Command::new(&aapt2)
            .args(["dump", "badging", &apk.to_string_lossy()])
            .output()
            .map_err(|e| e.to_string())?;
        if !badg.status.success() {
            return Err(format!(
                "aapt2 dump badging FAILED for {}: {}",
                apk.display(),
                String::from_utf8_lossy(&badg.stderr)
            ));
        }
        let bs = String::from_utf8_lossy(&badg.stdout);
        let (vmaj, vmin, vpat) = pkg_version_parts();
        let exp_code = (vmaj as u32) * 10000 + (vmin as u32) * 100 + (vpat as u32);
        verify_aapt2_badging(
            &bs,
            "com.n3k0ch1.voicegenderanalyzer",
            exp_code,
            env!("CARGO_PKG_VERSION"),
            &apk.display().to_string(),
        )?;

        let xml = Command::new(&aapt2)
            .args([
                "dump",
                "xmltree",
                &apk.to_string_lossy(),
                "--file",
                "AndroidManifest.xml",
            ])
            .output()
            .map_err(|e| e.to_string())?;
        if !xml.status.success() {
            return Err(format!(
                "aapt2 dump xmltree AndroidManifest.xml FAILED for {}: {}",
                apk.display(),
                String::from_utf8_lossy(&xml.stderr)
            ));
        }
        let xs = String::from_utf8_lossy(&xml.stdout);
        verify_aapt2_xmltree(&xs, &apk.display().to_string())?;
        sig_verified = true;
    } else if env::var("VGA_QA_ALLOW_UNVERIFIED_SIG").as_deref() != Ok("1") {
        return Err(format!(
            "apksigner/aapt2 not found under {} — refusing to pass {} without signature/version/privacy verification (set VGA_QA_ALLOW_UNVERIFIED_SIG=1 to override)",
            bt_dir.display(),
            apk.display()
        ));
    }

    // 2. Native Rust ZIP Central Directory scan -> resources.arsc, classes.dex, 16 KB alignment & ELF64 audit
    let entries = parse_zip_entries(&raw)?;
    let mut found_abis = BTreeSet::new();
    let mut needs_libcxx_abis = BTreeSet::new();
    let mut has_libcxx_abis = BTreeSet::new();
    let mut saw_resources_arsc = false;
    let mut saw_classes_dex = false;
    let mut found_licenses = BTreeSet::new();

    let allowed_android_libs: HashSet<&str> = [
        "libandroid.so",
        "libdl.so",
        "liblog.so",
        "libEGL.so",
        "libGLESv2.so",
        "libm.so",
        "libc.so",
        "libc++_shared.so",
    ]
    .into_iter()
    .collect();

    for entry in &entries {
        if entry.name == "resources.arsc" {
            saw_resources_arsc = true;
            if entry.method != 0 {
                return Err("resources.arsc must be uncompressed (ZIP_STORED)".into());
            }
            if !entry.data_offset.is_multiple_of(4) {
                return Err(format!(
                    "resources.arsc offset {} is NOT 4-byte aligned!",
                    entry.data_offset
                ));
            }
        } else if entry.name == "classes.dex" {
            if entry.uncomp_size == 0 {
                return Err("classes.dex is empty (0 bytes)!".into());
            }
            saw_classes_dex = true;
        } else if entry.name.starts_with("assets/licenses/") {
            if entry.uncomp_size > 0 {
                found_licenses.insert(entry.name.clone());
            }
        } else if entry.name.starts_with("lib/") && entry.name.ends_with(".so") {
            if entry.method != 0 {
                return Err(format!("{} must be uncompressed (ZIP_STORED)", entry.name));
            }
            if !entry.data_offset.is_multiple_of(16384) {
                return Err(format!(
                    "{} offset {} is NOT 16 KB aligned!",
                    entry.name, entry.data_offset
                ));
            }
            let end_off = entry
                .data_offset
                .checked_add(entry.uncomp_size)
                .ok_or("so size overflow")?;
            let so_bytes = raw
                .get(entry.data_offset..end_off)
                .ok_or("shared library out of bounds")?;
            let elf = parse_elf64(so_bytes)?;
            let rel_so = entry.name.strip_prefix("lib/").unwrap_or("");
            let mut segs = rel_so.split('/');
            let abi_dir = segs.next().unwrap_or("");
            let so_name = segs.next().unwrap_or("");
            if abi_dir.is_empty() || so_name.is_empty() || segs.next().is_some() {
                return Err(format!("Malformed native library path in APK: {}", entry.name));
            }
            if !matches!(so_name, "libvga_native.so" | "libc++_shared.so") {
                return Err(format!("Unexpected native library packaged in APK: {}", entry.name));
            }
            if !expected_abis.contains(&abi_dir) {
                return Err(format!(
                    "Unexpected ABI directory '{}' for {} (expected {:?})",
                    abi_dir, entry.name, expected_abis
                ));
            }
            let expected_machine = match abi_dir {
                "arm64-v8a" => EM_AARCH64,
                "x86_64" => EM_X86_64,
                _ => return Err(format!("Unsupported ABI directory '{abi_dir}' in {}", entry.name)),
            };
            if elf.e_machine != expected_machine {
                return Err(format!(
                    "{} e_machine mismatch for ABI {abi_dir}: got {}, expected {expected_machine}",
                    entry.name, elf.e_machine
                ));
            }
            if elf.has_rpath_or_runpath {
                return Err(format!("{} embeds unexpected RPATH/RUNPATH", entry.name));
            }
            if elf.load_aligns.is_empty() || elf.load_aligns.iter().any(|&a| a < 16384) {
                return Err(format!(
                    "{} PT_LOAD alignment < 16384: {:?}",
                    entry.name, elf.load_aligns
                ));
            }
            if so_name == "libc++_shared.so" {
                has_libcxx_abis.insert(abi_dir.to_string());
            } else if so_name == "libvga_native.so" {
                check_no_builder_path_leak(so_bytes, root, &entry.name)?;
                check_no_duplicate_embedded_fonts(so_bytes, root, &entry.name)?;
                if find_subslice(so_bytes, VGA_APP_VERSION.as_bytes()).is_none() {
                    return Err(format!("{} missing {VGA_APP_VERSION} string", entry.name));
                }
                for dep in &elf.needed {
                    if !allowed_android_libs.contains(dep.as_str()) {
                        return Err(format!("{} unexpected DT_NEEDED: {dep}", entry.name));
                    }
                }
                for &sym in REQUIRED_ANDROID_EXPORTS {
                    if !elf.defined_dynsyms.contains(sym) {
                        return Err(format!("{} missing required export: {sym}", entry.name));
                    }
                }
                let has_libcxx_shared = elf.needed.iter().any(|d| d == "libc++_shared.so");
                if has_libcxx_shared {
                    needs_libcxx_abis.insert(abi_dir.to_string());
                } else {
                    for sym in &elf.undef_strong_dynsyms {
                        if sym.starts_with("_Z")
                            || sym.contains("__ndk")
                            || (sym.starts_with("__cxa_")
                                && sym != "__cxa_atexit"
                                && sym != "__cxa_finalize")
                        {
                            return Err(format!(
                                "{} has unresolved C++/NDK symbol '{sym}' without libc++_shared.so (NDK/Skia ABI mismatch!)",
                                entry.name
                            ));
                        }
                    }
                }
                found_abis.insert(abi_dir.to_string());
            }
        }
    }

    if !saw_resources_arsc {
        return Err(format!(
            "{} missing required resources.arsc entry",
            apk.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    if !saw_classes_dex {
        return Err(format!(
            "{} missing required non-empty classes.dex entry",
            apk.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    for req_lic in [
        "assets/licenses/LICENSE",
        "assets/licenses/NOTICE",
        "assets/licenses/OFL-SpaceGrotesk.txt",
        "assets/licenses/OFL-Inter.txt",
        "assets/licenses/OFL-JetBrainsMono.txt",
    ] {
        if !found_licenses.contains(req_lic) {
            return Err(format!(
                "{} missing required license asset {req_lic}",
                apk.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
    }

    let exp_set: BTreeSet<String> = expected_abis.iter().map(|s| (*s).to_string()).collect();
    if found_abis != exp_set {
        return Err(format!(
            "{} ABI mismatch: found {:?}, expected {:?}",
            apk.file_name().unwrap_or_default().to_string_lossy(),
            found_abis,
            exp_set
        ));
    }
    if has_libcxx_abis != needs_libcxx_abis {
        return Err(format!(
            "{} libc++_shared.so ABI mismatch: packaged {:?}, required by DT_NEEDED {:?}",
            apk.file_name().unwrap_or_default().to_string_lossy(),
            has_libcxx_abis,
            needs_libcxx_abis
        ));
    }

    Ok(format!(
        "{} ({:.1} MB, ABIs={:?}, 16KB+{}+privacy+{} exports OK)",
        apk.file_name().unwrap_or_default().to_string_lossy(),
        raw.len() as f64 / (1024.0 * 1024.0),
        expected_abis,
        if sig_verified {
            "signed"
        } else {
            "sig-tool-absent"
        },
        REQUIRED_ANDROID_EXPORTS.len()
    ))
}

fn resolve_android_tools() -> (PathBuf, PathBuf) {
    let home = env::var("HOME").unwrap_or_default();
    let tc_root = env::var("VGA_ANDROID_TOOLCHAIN")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(&home).join(".local/vga-android-toolchain"));

    let sdk_candidates: Vec<PathBuf> = [
        Some(tc_root.join("sdk")),
        env::var("ANDROID_HOME").ok().map(PathBuf::from),
        env::var("ANDROID_SDK_ROOT").ok().map(PathBuf::from),
    ]
    .into_iter()
    .flatten()
    .collect();

    let parse_bt_ver = |p: &Path| -> (u32, u32, u32) {
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let base = name.split(['-', '_']).next().unwrap_or(name);
        let mut it = base.split('.').filter_map(|s| s.parse::<u32>().ok());
        (
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
        )
    };
    let mut bt_dir = tc_root.join("sdk/build-tools/35.0.0");
    'outer: for sdk in &sdk_candidates {
        let exact = sdk.join("build-tools/35.0.0");
        if exact.join("apksigner").is_file() && exact.join("aapt2").is_file() {
            bt_dir = exact;
            break;
        }
        let bt_root = sdk.join("build-tools");
        if let Ok(rd) = fs::read_dir(&bt_root) {
            let mut dirs: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.join("apksigner").is_file() && p.join("aapt2").is_file())
                .collect();
            dirs.sort_by_key(|p| parse_bt_ver(p));
            if let Some(best) = dirs.pop() {
                bt_dir = best;
                break 'outer;
            }
        }
    }

    let mut jdk_bin = tc_root.join("jdk-17/bin");
    if !jdk_bin.join("java").is_file() {
        if let Ok(jh) = env::var("JAVA_HOME") {
            let cand = PathBuf::from(jh).join("bin");
            if cand.join("java").is_file() {
                jdk_bin = cand;
            }
        }
    }

    (bt_dir, jdk_bin)
}

pub(crate) fn verify_android(root: &Path) -> Result<String, String> {
    let t0 = Instant::now();
    let (bt_dir, jdk_bin) = resolve_android_tools();

    let apks: &[(&str, &[&str])] = &[
        ("VoiceGenderAnalyzer-android-arm64-v8a.apk", &["arm64-v8a"]),
        ("VoiceGenderAnalyzer-android-x86_64.apk", &["x86_64"]),
        (
            "VoiceGenderAnalyzer-android-universal.apk",
            &["arm64-v8a", "x86_64"],
        ),
    ];

    let msgs = std::thread::scope(|s| -> Result<Vec<String>, String> {
        let handles: Vec<_> = apks
            .iter()
            .map(|&(fname, abis)| {
                let p = root.join(fname);
                let bt = &bt_dir;
                let jdk = &jdk_bin;
                s.spawn(move || verify_one_apk(root, &p, abis, bt, jdk))
            })
            .collect();
        let mut out = Vec::with_capacity(handles.len());
        for h in handles {
            out.push(h.join().map_err(|_| "apk thread panic")??);
        }
        Ok(out)
    })?;

    Ok(format!(
        "Android 3-APK PASS ({:.2}s):\n  - {}",
        t0.elapsed().as_secs_f64(),
        msgs.join("\n  - ")
    ))
}

fn extract_badging_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key}='");
    let start = line.find(&prefix)? + prefix.len();
    let rest = &line[start..];
    let end = rest.find('\'')?;
    Some(&rest[..end])
}

pub(crate) fn verify_aapt2_badging(
    bs: &str,
    exp_pkg: &str,
    exp_code: u32,
    exp_name: &str,
    apk_label: &str,
) -> Result<(), String> {
    let pkg_line = bs
        .lines()
        .find(|l| l.starts_with("package:"))
        .ok_or_else(|| format!("aapt2 badging missing `package:` header for {apk_label}"))?;
    let pkg_name = extract_badging_field(pkg_line, "name").unwrap_or("");
    let got_code = extract_badging_field(pkg_line, "versionCode")
        .and_then(|s| s.parse::<u32>().ok());
    let got_name = extract_badging_field(pkg_line, "versionName").unwrap_or("");
    if pkg_name != exp_pkg || got_code != Some(exp_code) || got_name != exp_name {
        return Err(format!(
            "Unexpected APK package/version in {apk_label}: name='{pkg_name}' versionCode={got_code:?} versionName='{got_name}' (expected '{exp_pkg}' {exp_code} '{exp_name}')"
        ));
    }
    for line in bs.lines() {
        let is_perm_line = line.starts_with("uses-permission:")
            || line.starts_with("uses-permission-sdk-23:");
        if (is_perm_line && extract_badging_field(line, "name") == Some("android.permission.INTERNET"))
            || line.contains("android.permission.INTERNET")
        {
            return Err(format!(
                "PRIVACY VIOLATION: {apk_label} declares android.permission.INTERNET!"
            ));
        }
    }
    Ok(())
}

pub(crate) fn verify_aapt2_xmltree(xs: &str, apk_label: &str) -> Result<(), String> {
    if xs.contains("android.permission.INTERNET") {
        return Err(format!(
            "PRIVACY VIOLATION: {apk_label} manifest contains android.permission.INTERNET!"
        ));
    }

    let mut in_application = false;
    let mut app_indent = 0usize;
    let mut app_child_seen = false;
    let mut has_no_backup = false;
    let mut has_data_extraction = false;
    let mut has_no_extract = false;

    for line in xs.lines() {
        let indent = line.len() - line.trim_start_matches(' ').len();
        let trimmed = line.trim_start();

        if let Some(rest) = trimmed.strip_prefix("E: ") {
            let elem_name = rest.split_whitespace().next().unwrap_or("");
            if !in_application && elem_name == "application" {
                in_application = true;
                app_indent = indent;
                app_child_seen = false;
            } else if in_application {
                if indent <= app_indent {
                    in_application = false;
                } else {
                    app_child_seen = true;
                }
            }
            continue;
        }

        if in_application && !app_child_seen && indent > app_indent {
            if let Some(attr) = trimmed.strip_prefix("A: ") {
                if let Some((lhs, rhs)) = attr.split_once('=') {
                    let key_part = lhs.split('(').next().unwrap_or(lhs);
                    let attr_name = key_part.rsplit(':').next().unwrap_or(key_part);
                    let val = rhs.trim();
                    let is_false = val == "false" || val == "(type 0x12)0x0";
                    match attr_name {
                        "allowBackup" if is_false => has_no_backup = true,
                        "extractNativeLibs" if is_false => has_no_extract = true,
                        "dataExtractionRules" if !val.is_empty() => has_data_extraction = true,
                        _ => {}
                    }
                }
            }
        }
    }

    if !has_no_backup {
        return Err(format!(
            "PRIVACY VIOLATION: {apk_label} <application> missing android:allowBackup=false!"
        ));
    }
    if !has_data_extraction {
        return Err(format!(
            "PRIVACY VIOLATION: {apk_label} <application> missing android:dataExtractionRules!"
        ));
    }
    if !has_no_extract {
        return Err(format!(
            "APK PACKAGING ERROR: {apk_label} <application> missing android:extractNativeLibs=false!"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aapt2_badging_structural_validation() {
        let good = "package: name='com.n3k0ch1.voicegenderanalyzer' versionCode='30203' versionName='3.2.3'\nuses-permission: name='android.permission.RECORD_AUDIO'\n";
        assert!(verify_aapt2_badging(
            good,
            "com.n3k0ch1.voicegenderanalyzer",
            30203,
            "3.2.3",
            "test.apk"
        )
        .is_ok());

        let wrong_ver = "package: name='com.n3k0ch1.voicegenderanalyzer' versionCode='30202' versionName='3.2.2'\n";
        assert!(verify_aapt2_badging(
            wrong_ver,
            "com.n3k0ch1.voicegenderanalyzer",
            30203,
            "3.2.3",
            "test.apk"
        )
        .is_err());

        let internet = format!("{good}uses-permission: name='android.permission.INTERNET'\n");
        assert!(verify_aapt2_badging(
            &internet,
            "com.n3k0ch1.voicegenderanalyzer",
            30203,
            "3.2.3",
            "test.apk"
        )
        .is_err());
    }

    #[test]
    fn test_aapt2_xmltree_structural_validation() {
        let good = "\
  E: manifest (line=2)
      E: uses-permission (line=11)
        A: http://schemas.android.com/apk/res/android:name(0x01010003)=\"android.permission.RECORD_AUDIO\"
      E: application (line=17)
        A: http://schemas.android.com/apk/res/android:allowBackup(0x01010280)=false
        A: http://schemas.android.com/apk/res/android:extractNativeLibs(0x010104ea)=false
        A: http://schemas.android.com/apk/res/android:dataExtractionRules(0x0101063e)=@0x7f060000
        E: activity (line=25)
          A: http://schemas.android.com/apk/res/android:name(0x01010003)=\"com.n3k0ch1.vga.MainActivity\"
";
        assert!(verify_aapt2_xmltree(good, "test.apk").is_ok());

        // An attribute nested under a child element must NOT satisfy <application> invariants
        let spoofed_child = "\
  E: manifest (line=2)
      E: application (line=17)
        A: http://schemas.android.com/apk/res/android:extractNativeLibs(0x010104ea)=false
        A: http://schemas.android.com/apk/res/android:dataExtractionRules(0x0101063e)=@0x7f060000
        E: activity (line=25)
          A: http://schemas.android.com/apk/res/android:allowBackup(0x01010280)=false
";
        assert!(verify_aapt2_xmltree(spoofed_child, "test.apk").is_err());

        // allowBackup=true must fail
        let bad_backup = good.replace("allowBackup(0x01010280)=false", "allowBackup(0x01010280)=true");
        assert!(verify_aapt2_xmltree(&bad_backup, "test.apk").is_err());
    }
}
