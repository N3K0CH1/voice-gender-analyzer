//! Voice Gender & Acoustic Analyzer — Pure-Rust Parallel QA & Release Binary Verifier
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Self-contained native Rust ELF64, PE32+ (with `.rsrc` tree traversal), and ZIP/APK parsers
//! plus `std::thread::scope` parallel CLI, multi-format codec, headless GUI self-test, Windows
//! resource, and 3-APK Android verification.

#![forbid(unsafe_code)]

mod android;
mod apk;
mod elf;
mod linux;
mod pe;
mod synth;
mod windows;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use vga_core::VGA_APP_VERSION;

pub(crate) fn u16_le(b: &[u8], off: usize) -> Option<u16> {
    let end = off.checked_add(2)?;
    Some(u16::from_le_bytes(b.get(off..end)?.try_into().ok()?))
}

pub(crate) fn u32_le(b: &[u8], off: usize) -> Option<u32> {
    let end = off.checked_add(4)?;
    Some(u32::from_le_bytes(b.get(off..end)?.try_into().ok()?))
}

pub(crate) fn u64_le(b: &[u8], off: usize) -> Option<u64> {
    let end = off.checked_add(8)?;
    Some(u64::from_le_bytes(b.get(off..end)?.try_into().ok()?))
}

pub(crate) fn cstr_at(buf: &[u8], off: usize) -> String {
    if off >= buf.len() {
        return String::new();
    }
    let slice = &buf[off..];
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).into_owned()
}

pub(crate) fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Rejects unremapped builder home/workspace/cargo paths inside release binaries (including
/// symlinked `/var/home/<user>` canonical paths and shadowed `/home/builder/<workspace>` leaks).
pub(crate) fn check_no_builder_path_leak(bytes: &[u8], root: &Path, label: &str) -> Result<(), String> {
    let mut forbidden: Vec<String> = Vec::new();
    let mut push_pat = |p: String| {
        if p.len() >= 5 && p != "/vga/" && p != "/home/builder/" && !forbidden.contains(&p) {
            forbidden.push(p);
        }
    };

    let home_str = env::var("HOME").ok().filter(|s| s.len() >= 5 && s != "/home/builder");
    let home_canon = home_str
        .as_deref()
        .and_then(|h| fs::canonicalize(h).ok())
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|s| s.len() >= 5 && s != "/home/builder");

    if let Some(ref h) = home_str {
        push_pat(format!("{h}/"));
    }
    if let Some(ref hc) = home_canon {
        push_pat(format!("{hc}/"));
    }
    if let Ok(ch) = env::var("CARGO_HOME") {
        if ch.len() >= 5 && ch != "/home/builder/.cargo" {
            push_pat(format!("{ch}/"));
            if let Ok(canon) = fs::canonicalize(&ch) {
                let cs = canon.to_string_lossy().into_owned();
                if cs.len() >= 5 && cs != "/home/builder/.cargo" {
                    push_pat(format!("{cs}/"));
                }
            }
        }
    }

    let root_s = root.to_string_lossy().into_owned();
    let root_canon = fs::canonicalize(root)
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    for r in [Some(&root_s), root_canon.as_ref()].into_iter().flatten() {
        push_pat(format!("{r}/"));
        // Catch inverted `--remap-path-prefix` where `$HOME=/home/builder` shadowed `$ROOT_DIR=/vga`!
        for h in [home_str.as_ref(), home_canon.as_ref()].into_iter().flatten() {
            let prefix = format!("{h}/");
            if let Some(rel) = r.strip_prefix(&prefix) {
                if !rel.is_empty() {
                    push_pat(format!("/home/builder/{rel}/"));
                }
            }
        }
    }

    for pat in &forbidden {
        if find_subslice(bytes, pat.as_bytes()).is_some() {
            return Err(format!(
                "{label} leaks unremapped builder path '{pat}' (check --remap-path-prefix)"
            ));
        }
    }
    Ok(())
}

/// Verifies bundled TTF fonts are NOT duplicated inside release binaries/shared libraries
/// (locks in the `vga-ui/build.rs` Slint font deduplication saving ~1.2 MB/ABI, ~2.4 MB universal APK).
pub(crate) fn check_no_duplicate_embedded_fonts(
    bytes: &[u8],
    root: &Path,
    label: &str,
) -> Result<(), String> {
    let fonts = [
        "assets/fonts/Inter.ttf",
        "assets/fonts/JetBrainsMono.ttf",
        "assets/fonts/SpaceGrotesk.ttf",
    ];
    for rel in fonts {
        let font_path = root.join(rel);
        let font_bytes = fs::read(&font_path)
            .map_err(|e| format!("read {} for font-dedup check: {e}", font_path.display()))?;
        if font_bytes.len() < 128 {
            continue;
        }
        // Sample a unique 64-byte signature from inside the font payload (offset 64..128)
        let sig = &font_bytes[64..128];
        let mut count = 0usize;
        let mut start = 0usize;
        while start + sig.len() <= bytes.len() {
            if let Some(pos) = find_subslice(&bytes[start..], sig) {
                count += 1;
                start += pos + sig.len();
                if count > 1 {
                    return Err(format!(
                        "{label} embeds {rel} more than once (duplicate font bloat — check vga-ui/build.rs!)"
                    ));
                }
            } else {
                break;
            }
        }
    }
    Ok(())
}

pub(crate) fn parse_version_parts(raw: &str) -> (u16, u16, u16) {
    let base = raw.split(['-', '+']).next().unwrap_or(raw);
    let mut it = base.split('.').filter_map(|p| p.parse::<u16>().ok());
    (
        it.next().unwrap_or(2),
        it.next().unwrap_or(1),
        it.next().unwrap_or(0),
    )
}

pub(crate) fn pkg_version_parts() -> (u16, u16, u16) {
    parse_version_parts(env!("CARGO_PKG_VERSION"))
}

fn main() {
    let t_all = Instant::now();
    let mut root: Option<PathBuf> = None;
    let mut only: Option<String> = None;
    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        if arg == "--only" {
            let Some(val) = it.next() else {
                eprintln!("QA FAILURE: --only requires a value (linux|windows|android)");
                std::process::exit(1);
            };
            only = Some(val);
        } else if let Some(val) = arg.strip_prefix("--only=") {
            only = Some(val.to_string());
        } else if root.is_none() {
            root = Some(PathBuf::from(arg));
        } else {
            eprintln!("QA FAILURE: unexpected argument: {arg}");
            std::process::exit(1);
        }
    }
    let root = root.unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let run_lin = matches!(only.as_deref(), None | Some("linux"));
    let run_win = matches!(only.as_deref(), None | Some("windows"));
    let run_and = matches!(only.as_deref(), None | Some("android"));
    if !run_lin && !run_win && !run_and {
        eprintln!(
            "QA FAILURE: unknown --only target {:?} (expected linux, windows, or android)",
            only.unwrap_or_default()
        );
        std::process::exit(1);
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = env::temp_dir().join(format!("vga_rust_qa_{}_{}", std::process::id(), stamp));
    #[cfg(unix)]
    let mk_res = {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&tmp_dir)
    };
    #[cfg(not(unix))]
    let mk_res = fs::DirBuilder::new().create(&tmp_dir);
    if let Err(e) = mk_res {
        eprintln!("FAIL: could not create private temp dir: {e}");
        std::process::exit(1);
    }

    let res = std::thread::scope(|s| -> Result<[Option<String>; 3], String> {
        let h_lin = run_lin.then(|| s.spawn(|| linux::verify_linux(&root, &tmp_dir)));
        let h_win = run_win.then(|| s.spawn(|| windows::verify_windows(&root)));
        let h_and = run_and.then(|| s.spawn(|| android::verify_android(&root)));
        let r_lin = match h_lin {
            Some(h) => Some(h.join().map_err(|_| "linux QA panic")??),
            None => None,
        };
        let r_win = match h_win {
            Some(h) => Some(h.join().map_err(|_| "windows QA panic")??),
            None => None,
        };
        let r_and = match h_and {
            Some(h) => Some(h.join().map_err(|_| "android QA panic")??),
            None => None,
        };
        Ok([r_lin, r_win, r_and])
    });

    let _ = fs::remove_dir_all(&tmp_dir);

    match res {
        Ok([lin, win, and]) => {
            if let Some(msg) = lin {
                println!("=== [Phase 2/4] {msg}");
            }
            if let Some(msg) = win {
                println!("=== [Phase 3/4] {msg}");
            }
            if let Some(msg) = and {
                println!("=== [Phase 4/4] {msg}");
            }
            println!(
                "=== ALL BINARY QA PHASES PASSED IN {:.2}s ({VGA_APP_VERSION}) ===",
                t_all.elapsed().as_secs_f64()
            );
        }
        Err(e) => {
            eprintln!("QA FAILURE: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_version_parts_handles_semver_and_prerelease() {
        assert_eq!(parse_version_parts("3.2.3"), (3, 2, 3));
        assert_eq!(parse_version_parts("3.08.09-rc.1"), (3, 8, 9));
        assert_eq!(parse_version_parts("4.10.2+build.99"), (4, 10, 2));
        let (maj, min, pat) = pkg_version_parts();
        assert!(maj >= 3 && min <= 99 && pat <= 99);
    }

    #[test]
    fn test_check_no_builder_path_leak_catches_workspace_and_shadowed_paths() {
        let fake_root = PathBuf::from("/tmp/vga-test-workspace");
        assert!(check_no_builder_path_leak(b"clean /vga/crates/vga-core/src/lib.rs", &fake_root, "bin").is_ok());
        assert!(check_no_builder_path_leak(b"leak /tmp/vga-test-workspace/crates/foo.rs", &fake_root, "bin").is_err());
        if let Ok(home) = env::var("HOME") {
            if home.len() >= 5 && home != "/home/builder" {
                let under_home = PathBuf::from(&home).join("project-vga");
                let shadowed = b"panic at /home/builder/project-vga/src/main.rs";
                assert!(
                    check_no_builder_path_leak(shadowed, &under_home, "bin").is_err(),
                    "Must catch shadowed /home/builder/<rel>/ leak"
                );
            }
        }
    }

    #[test]
    fn test_check_no_duplicate_embedded_fonts_detects_double_embed() {
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf();
        let inter = fs::read(repo_root.join("assets/fonts/Inter.ttf")).expect("read Inter.ttf");
        assert!(check_no_duplicate_embedded_fonts(b"no fonts here", &repo_root, "bin").is_ok());
        assert!(check_no_duplicate_embedded_fonts(&inter, &repo_root, "bin").is_ok());
        let mut doubled = Vec::with_capacity(inter.len() * 2 + 16);
        doubled.extend_from_slice(&inter);
        doubled.extend_from_slice(b"PADDING!");
        doubled.extend_from_slice(&inter);
        assert!(check_no_duplicate_embedded_fonts(&doubled, &repo_root, "bin").is_err());
    }
}
