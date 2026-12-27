//! Phase 3: Windows x86_64 PE32+, `.rsrc` Resource Tree (RT_ICON/RT_GROUP_ICON/RT_VERSION/RT_MANIFEST) & Zero-MinGW.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::pe::{
    parse_pe32_plus, IMAGE_SUBSYSTEM_WINDOWS_GUI, RT_GROUP_ICON, RT_ICON, RT_MANIFEST, RT_VERSION,
};
use crate::{
    check_no_builder_path_leak, check_no_duplicate_embedded_fonts, find_subslice,
    pkg_version_parts, u16_le, u32_le,
};

pub(crate) fn verify_windows(root: &Path) -> Result<String, String> {
    let t0 = Instant::now();
    let exe = root.join("VoiceGenderAnalyzer-windows-x86_64.exe");
    if !exe.is_file() {
        return Err(format!("Missing Windows binary: {}", exe.display()));
    }
    let data = fs::read(&exe).map_err(|e| format!("read win exe: {e}"))?;
    check_no_builder_path_leak(&data, root, "Windows PE32+")?;
    check_no_duplicate_embedded_fonts(&data, root, "Windows PE32+")?;
    let pe = parse_pe32_plus(&data)?;

    if pe.subsystem != IMAGE_SUBSYSTEM_WINDOWS_GUI {
        return Err(format!(
            "Expected IMAGE_SUBSYSTEM_WINDOWS_GUI ({IMAGE_SUBSYSTEM_WINDOWS_GUI}), got subsystem={}",
            pe.subsystem
        ));
    }
    if (pe.dll_characteristics & 0x0140) != 0x0140 {
        return Err(format!(
            "Expected DYNAMIC_BASE|NX_COMPAT, got 0x{:04x}",
            pe.dll_characteristics
        ));
    }

    for dll in &pe.imports {
        let dl = dll.to_ascii_lowercase();
        if dl.contains("libgcc")
            || dl.contains("libstdc++")
            || dl.contains("libwinpthread")
            || dl.contains("mingw")
        {
            return Err(format!("Forbidden MinGW runtime DLL import: {dll}"));
        }
    }
    if !pe.imports.iter().any(|d| d.eq_ignore_ascii_case("kernel32.dll")) {
        return Err("Missing expected KERNEL32.dll import in PE32+ import table".into());
    }
    if !pe.imports.iter().any(|d| d.eq_ignore_ascii_case("dwmapi.dll")) {
        return Err("Expected dwmapi.dll import for Windows DWM dark titlebar sync".into());
    }

    // Verify RT_GROUP_ICON (14) and RT_ICON (3) directly inside parsed .rsrc tree
    let grp_icon = pe
        .resources
        .iter()
        .find(|r| r.rsrc_type == RT_GROUP_ICON)
        .ok_or("Missing RT_GROUP_ICON (14) resource in PE .rsrc directory")?;
    let grp_type = u16_le(grp_icon.data, 2).ok_or("truncated RT_GROUP_ICON")?;
    let grp_count = u16_le(grp_icon.data, 4).ok_or("truncated RT_GROUP_ICON count")?;
    if grp_type != 1 || grp_count < 4 {
        return Err(format!(
            "Unexpected RT_GROUP_ICON header: type={grp_type}, count={grp_count} (expected type=1, count>=4)"
        ));
    }

    let png_icon_ids: HashSet<u32> = pe
        .resources
        .iter()
        .filter(|r| r.rsrc_type == RT_ICON && r.data.starts_with(b"\x89PNG\r\n\x1a\n"))
        .map(|r| r.rsrc_id)
        .collect();
    let png_icon_count = png_icon_ids.len();
    if png_icon_count < 4 {
        return Err(format!(
            "Expected >=4 PNG-in-ICO RT_ICON (3) frames (16/32/48/256) in .rsrc, found {png_icon_count}"
        ));
    }
    // Cross-check every GRPICONDIRENTRY.nID inside RT_GROUP_ICON against present PNG RT_ICON IDs
    for i in 0..(grp_count as usize) {
        let nid = u16_le(grp_icon.data, 6 + i * 14 + 12)
            .ok_or("truncated GRPICONDIRENTRY in RT_GROUP_ICON")? as u32;
        if !png_icon_ids.contains(&nid) {
            return Err(format!(
                "RT_GROUP_ICON entry #{i} references missing/non-PNG RT_ICON id={nid}"
            ));
        }
    }

    // Verify RT_VERSION (16) VS_FIXEDFILEINFO & UTF-16LE strings directly inside .rsrc
    let ver_rsrc = pe
        .resources
        .iter()
        .find(|r| r.rsrc_type == RT_VERSION)
        .ok_or("Missing RT_VERSION (16) resource in PE .rsrc directory")?;
    let (vmaj, vmin, vpat) = pkg_version_parts();
    let exp_ms = ((vmaj as u32) << 16) | (vmin as u32);
    let exp_ls = (vpat as u32) << 16;
    let ver_quad = format!("{vmaj}.{vmin}.{vpat}.0");
    let vs_sig = 0xFEEF_04BDu32.to_le_bytes();
    let vs_idx = find_subslice(ver_rsrc.data, &vs_sig)
        .ok_or("Missing VS_FIXEDFILEINFO inside RT_VERSION resource")?;
    let fver_ms = u32_le(ver_rsrc.data, vs_idx + 8).ok_or("bad file_ver_ms")?;
    let fver_ls = u32_le(ver_rsrc.data, vs_idx + 12).ok_or("bad file_ver_ls")?;
    if fver_ms != exp_ms || fver_ls != exp_ls {
        return Err(format!(
            "Unexpected PE RT_VERSION: 0x{fver_ms:08x} 0x{fver_ls:08x} (expected {ver_quad})"
        ));
    }
    let utf16_ver: Vec<u8> = ver_quad.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    if find_subslice(ver_rsrc.data, &utf16_ver).is_none() {
        return Err(format!("Missing UTF-16LE {ver_quad} string in PE RT_VERSION"));
    }
    let utf16_copy: Vec<u8> = "Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0"
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    if find_subslice(ver_rsrc.data, &utf16_copy).is_none() {
        return Err("Windows LegalCopyright UTF-16LE missing or mojibake in PE RT_VERSION!".into());
    }

    // Verify RT_MANIFEST (24) PerMonitorV2 DPI awareness directly inside .rsrc
    let manifest_rsrc = pe
        .resources
        .iter()
        .find(|r| r.rsrc_type == RT_MANIFEST)
        .ok_or("Missing RT_MANIFEST (24) resource in PE .rsrc directory")?;
    if find_subslice(manifest_rsrc.data, b"PerMonitorV2").is_none() {
        return Err("Missing PerMonitorV2 DPI manifest inside PE RT_MANIFEST".into());
    }

    Ok(format!(
        "Windows PE32+ PASS ({:.2}s): {ver_quad}, PerMonitorV2, RT_GROUP_ICON({grp_count})/{png_icon_count} RT_ICON PNGs, dwmapi.dll, 0 MinGW DLLs ({} OS DLLs)",
        t0.elapsed().as_secs_f64(),
        pe.imports.len()
    ))
}
