//! Pure-Rust bounds-checked PE32+ parser with Import Directory (`DataDirectory[1]`)
//! and 3-level Resource Directory (`DataDirectory[2]` `.rsrc`) tree traversal.

use std::collections::BTreeSet;

use crate::{cstr_at, u16_le, u32_le};

pub(crate) const IMAGE_SUBSYSTEM_WINDOWS_GUI: u16 = 2;
pub(crate) const RT_ICON: u32 = 3;
pub(crate) const RT_GROUP_ICON: u32 = 14;
pub(crate) const RT_VERSION: u32 = 16;
pub(crate) const RT_MANIFEST: u32 = 24;

pub(crate) struct PeResource<'a> {
    pub rsrc_type: u32,
    pub rsrc_id: u32,
    pub data: &'a [u8],
}

pub(crate) struct Pe32PlusInfo<'a> {
    pub subsystem: u16,
    pub dll_characteristics: u16,
    pub imports: BTreeSet<String>,
    pub resources: Vec<PeResource<'a>>,
}

struct PeSec {
    vaddr: u32,
    vsize: u32,
    raw_ptr: u32,
    raw_size: u32,
}

fn rva_to_off(secs: &[PeSec], data_len: usize, rva: u32) -> Option<usize> {
    for s in secs {
        if rva >= s.vaddr {
            let rel = rva - s.vaddr;
            if rel < s.raw_size && (s.vsize == 0 || rel < s.vsize.min(s.raw_size)) {
                let off = s.raw_ptr.checked_add(rel)? as usize;
                if off < data_len {
                    return Some(off);
                }
            }
        }
    }
    None
}

struct RsrcWalker<'a, 's> {
    data: &'a [u8],
    secs: &'s [PeSec],
    rsrc_base: usize,
    rsrc_end: usize,
    visited: usize,
    out: Vec<PeResource<'a>>,
}

impl<'a> RsrcWalker<'a, '_> {
    fn walk(
        &mut self,
        dir_rel: usize,
        depth: u8,
        rsrc_type: u32,
        rsrc_id: u32,
    ) -> Result<(), String> {
        if depth >= 3 {
            return Err("PE .rsrc directory depth exceeded 3 levels".into());
        }
        let dir_off = self
            .rsrc_base
            .checked_add(dir_rel)
            .ok_or("PE .rsrc dir offset overflow")?;
        let dir_hdr_end = dir_off.checked_add(16).ok_or("PE .rsrc hdr overflow")?;
        if dir_hdr_end > self.rsrc_end {
            return Err("PE .rsrc directory header out of bounds".into());
        }
        let num_named = u16_le(self.data, dir_off + 12).ok_or("bad rsrc num_named")? as usize;
        let num_id = u16_le(self.data, dir_off + 14).ok_or("bad rsrc num_id")? as usize;
        let total = num_named.saturating_add(num_id);

        for idx in 0..total {
            self.visited += 1;
            if self.visited > 4096 {
                return Err(
                    "PE .rsrc directory traversal exceeded 4096 entries (possible cycle)".into(),
                );
            }
            let ent_off = dir_hdr_end
                .checked_add(idx.checked_mul(8).ok_or("rsrc idx overflow")?)
                .ok_or("rsrc ent offset overflow")?;
            if ent_off.checked_add(8).is_none_or(|e| e > self.rsrc_end) {
                return Err("PE .rsrc directory entry out of bounds".into());
            }
            let name_or_id = u32_le(self.data, ent_off).ok_or("bad rsrc name_or_id")?;
            let raw_target = u32_le(self.data, ent_off + 4).ok_or("bad rsrc offset_to_data")?;
            let is_subdir = (raw_target & 0x8000_0000) != 0;
            let target_rel = (raw_target & 0x7FFF_FFFF) as usize;

            let next_type = if depth == 0 && (name_or_id & 0x8000_0000) == 0 {
                name_or_id
            } else {
                rsrc_type
            };
            let next_id = if depth == 1 && (name_or_id & 0x8000_0000) == 0 {
                name_or_id
            } else {
                rsrc_id
            };

            if is_subdir {
                self.walk(target_rel, depth + 1, next_type, next_id)?;
            } else {
                let leaf_off = self
                    .rsrc_base
                    .checked_add(target_rel)
                    .ok_or("PE .rsrc leaf offset overflow")?;
                if leaf_off.checked_add(16).is_none_or(|e| e > self.rsrc_end) {
                    return Err("PE .rsrc leaf data entry out of bounds".into());
                }
                let data_rva = u32_le(self.data, leaf_off).ok_or("bad leaf data_rva")?;
                let data_sz = u32_le(self.data, leaf_off + 4).ok_or("bad leaf data_sz")? as usize;
                let file_off = rva_to_off(self.secs, self.data.len(), data_rva)
                    .ok_or("PE .rsrc leaf DataRva unmapped")?;
                let file_end = file_off
                    .checked_add(data_sz)
                    .ok_or("PE .rsrc leaf size overflow")?;
                let slice = self
                    .data
                    .get(file_off..file_end)
                    .ok_or("PE .rsrc leaf payload out of bounds")?;
                self.out.push(PeResource {
                    rsrc_type: next_type,
                    rsrc_id: next_id,
                    data: slice,
                });
            }
        }
        Ok(())
    }
}

pub(crate) fn parse_pe32_plus<'a>(data: &'a [u8]) -> Result<Pe32PlusInfo<'a>, String> {
    if data.len() < 256 || &data[0..2] != b"MZ" {
        return Err("Missing MZ header".into());
    }
    let pe_off = u32_le(data, 0x3C).ok_or("bad pe_off")? as usize;
    if data.get(pe_off..pe_off.checked_add(4).ok_or("pe_off overflow")?) != Some(b"PE\0\0") {
        return Err("Missing PE signature".into());
    }
    let machine = u16_le(data, pe_off + 4).ok_or("bad machine")?;
    if machine != 0x8664 {
        return Err(format!("Expected AMD64 0x8664, got 0x{machine:04x}"));
    }
    let num_sections = u16_le(data, pe_off + 6).ok_or("bad num_sections")? as usize;
    let opt_hdr_size = u16_le(data, pe_off + 20).ok_or("bad opt_hdr_size")? as usize;
    if opt_hdr_size < 112 {
        return Err(format!("PE32+ optional header too small: {opt_hdr_size} (< 112)"));
    }
    let opt_off = pe_off.checked_add(24).ok_or("opt_off overflow")?;
    let magic = u16_le(data, opt_off).ok_or("bad opt magic")?;
    if magic != 0x020B {
        return Err(format!("Expected PE32+ 0x20B, got 0x{magic:04x}"));
    }
    let subsystem = u16_le(data, opt_off + 68).ok_or("bad subsystem")?;
    let dll_characteristics = u16_le(data, opt_off + 70).ok_or("bad dll_chars")?;
    let num_rva_and_sizes = u32_le(data, opt_off + 108).ok_or("bad num_rva_and_sizes")?;

    let sec_off = opt_off.checked_add(opt_hdr_size).ok_or("sec_off overflow")?;
    let mut secs = Vec::with_capacity(num_sections.min(128));
    for i in 0..num_sections {
        let o = sec_off
            .checked_add(i.checked_mul(40).ok_or("sec mul overflow")?)
            .ok_or("sec off overflow")?;
        let vsize = u32_le(data, o + 8).ok_or("bad sec vsize")?;
        let vaddr = u32_le(data, o + 12).ok_or("bad sec vaddr")?;
        let raw_size = u32_le(data, o + 16).ok_or("bad sec raw_size")?;
        let raw_ptr = u32_le(data, o + 20).ok_or("bad sec raw_ptr")?;
        secs.push(PeSec {
            vaddr,
            vsize,
            raw_ptr,
            raw_size,
        });
    }

    // Parse Import Directory (DataDirectory[1] at opt_off + 120)
    let mut imports = BTreeSet::new();
    if num_rva_and_sizes > 1 && opt_hdr_size >= 128 {
        let imp_rva = u32_le(data, opt_off + 120).ok_or("bad imp_rva")?;
        if imp_rva != 0 {
            let mut imp_off =
                rva_to_off(&secs, data.len(), imp_rva).ok_or("Import table RVA unmapped")?;
            for _ in 0..2048 {
                if imp_off.checked_add(20).is_none_or(|e| e > data.len()) {
                    break;
                }
                let name_rva = u32_le(data, imp_off + 12).unwrap_or(0);
                let first_thunk = u32_le(data, imp_off + 16).unwrap_or(0);
                if name_rva == 0 && first_thunk == 0 {
                    break;
                }
                if name_rva != 0 {
                    let noff = rva_to_off(&secs, data.len(), name_rva)
                        .ok_or("PE import DLL name RVA unmapped")?;
                    let dll = cstr_at(data, noff);
                    if !dll.is_empty() {
                        imports.insert(dll);
                    }
                }
                imp_off += 20;
            }
        }
    }

    // Parse Resource Directory (DataDirectory[2] at opt_off + 128)
    let mut resources = Vec::new();
    if num_rva_and_sizes > 2 && opt_hdr_size >= 136 {
        let rsrc_rva = u32_le(data, opt_off + 128).ok_or("bad rsrc_rva")?;
        let rsrc_size = u32_le(data, opt_off + 132).ok_or("bad rsrc_size")? as usize;
        if rsrc_rva != 0 && rsrc_size > 0 {
            let rsrc_base =
                rva_to_off(&secs, data.len(), rsrc_rva).ok_or("Resource table RVA unmapped")?;
            let rsrc_end = rsrc_base
                .checked_add(rsrc_size)
                .ok_or("Resource table size overflow")?
                .min(data.len());
            let mut walker = RsrcWalker {
                data,
                secs: &secs,
                rsrc_base,
                rsrc_end,
                visited: 0,
                out: Vec::new(),
            };
            walker.walk(0, 0, 0, 0)?;
            resources = walker.out;
        }
    }

    Ok(Pe32PlusInfo {
        subsystem,
        dll_characteristics,
        imports,
        resources,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal valid PE32+ image with `.idata` and a 3-level `.rsrc` tree.
    fn build_synthetic_pe(cycle_rsrc: bool) -> Vec<u8> {
        let mut buf = vec![0u8; 0x600];
        buf[0..2].copy_from_slice(b"MZ");
        let pe_off = 0x80usize;
        buf[0x3C..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
        buf[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
        buf[pe_off + 4..pe_off + 6].copy_from_slice(&0x8664u16.to_le_bytes()); // AMD64
        buf[pe_off + 6..pe_off + 8].copy_from_slice(&2u16.to_le_bytes()); // 2 sections
        let opt_hdr_size = 240u16;
        buf[pe_off + 20..pe_off + 22].copy_from_slice(&opt_hdr_size.to_le_bytes());

        let opt_off = pe_off + 24;
        buf[opt_off..opt_off + 2].copy_from_slice(&0x020Bu16.to_le_bytes()); // PE32+
        buf[opt_off + 68..opt_off + 70]
            .copy_from_slice(&IMAGE_SUBSYSTEM_WINDOWS_GUI.to_le_bytes());
        buf[opt_off + 70..opt_off + 72].copy_from_slice(&0x0140u16.to_le_bytes()); // ASLR|NX
        buf[opt_off + 108..opt_off + 112].copy_from_slice(&16u32.to_le_bytes()); // 16 dirs
        // DataDirectory[1]: .idata at RVA 0x1000
        buf[opt_off + 120..opt_off + 124].copy_from_slice(&0x1000u32.to_le_bytes());
        buf[opt_off + 124..opt_off + 128].copy_from_slice(&0x100u32.to_le_bytes());
        // DataDirectory[2]: .rsrc at RVA 0x2000
        buf[opt_off + 128..opt_off + 132].copy_from_slice(&0x2000u32.to_le_bytes());
        buf[opt_off + 132..opt_off + 136].copy_from_slice(&0x200u32.to_le_bytes());

        // Section 0: .idata (vaddr=0x1000, raw_ptr=0x200, size=0x100)
        let s0 = opt_off + opt_hdr_size as usize;
        buf[s0 + 8..s0 + 12].copy_from_slice(&0x100u32.to_le_bytes());
        buf[s0 + 12..s0 + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        buf[s0 + 16..s0 + 20].copy_from_slice(&0x100u32.to_le_bytes());
        buf[s0 + 20..s0 + 24].copy_from_slice(&0x200u32.to_le_bytes());

        // Section 1: .rsrc (vaddr=0x2000, raw_ptr=0x300, size=0x200)
        let s1 = s0 + 40;
        buf[s1 + 8..s1 + 12].copy_from_slice(&0x200u32.to_le_bytes());
        buf[s1 + 12..s1 + 16].copy_from_slice(&0x2000u32.to_le_bytes());
        buf[s1 + 16..s1 + 20].copy_from_slice(&0x200u32.to_le_bytes());
        buf[s1 + 20..s1 + 24].copy_from_slice(&0x300u32.to_le_bytes());

        // Populate .idata at 0x200: 1 descriptor pointing to "dwmapi.dll\0" at RVA 0x1040
        buf[0x200 + 12..0x200 + 16].copy_from_slice(&0x1040u32.to_le_bytes());
        buf[0x200 + 16..0x200 + 20].copy_from_slice(&0x1080u32.to_le_bytes());
        buf[0x240..0x24B].copy_from_slice(b"dwmapi.dll\0");

        // Populate 3-level .rsrc at 0x300:
        // Level 0 (off 0x00): 1 ID entry -> RT_MANIFEST (24) -> subdir 0x20
        buf[0x300 + 14..0x300 + 16].copy_from_slice(&1u16.to_le_bytes());
        buf[0x310..0x314].copy_from_slice(&RT_MANIFEST.to_le_bytes());
        buf[0x314..0x318].copy_from_slice(&(0x8000_0000u32 | 0x20).to_le_bytes());

        // Level 1 (off 0x20): 1 ID entry -> id 1 -> subdir 0x40 (or cycle to 0x00!)
        buf[0x320 + 14..0x320 + 16].copy_from_slice(&1u16.to_le_bytes());
        buf[0x330..0x334].copy_from_slice(&1u32.to_le_bytes());
        let l2_target = if cycle_rsrc { 0x00 } else { 0x40 };
        buf[0x334..0x338].copy_from_slice(&(0x8000_0000u32 | l2_target).to_le_bytes());

        // Level 2 (off 0x40): 1 ID entry -> lang 0x0409 -> leaf data entry 0x60
        buf[0x340 + 14..0x340 + 16].copy_from_slice(&1u16.to_le_bytes());
        buf[0x350..0x354].copy_from_slice(&0x0409u32.to_le_bytes());
        buf[0x354..0x358].copy_from_slice(&0x60u32.to_le_bytes());

        // Leaf IMAGE_RESOURCE_DATA_ENTRY (off 0x60): DataRva = 0x2080, Size = 12
        buf[0x360..0x364].copy_from_slice(&0x2080u32.to_le_bytes());
        buf[0x364..0x368].copy_from_slice(&12u32.to_le_bytes());
        buf[0x380..0x38C].copy_from_slice(b"PerMonitorV2");

        buf
    }

    #[test]
    fn test_parse_synthetic_pe32_plus_imports_and_rsrc_tree() {
        let pe = build_synthetic_pe(false);
        let info = parse_pe32_plus(&pe).expect("valid PE32+");
        assert_eq!(info.subsystem, IMAGE_SUBSYSTEM_WINDOWS_GUI);
        assert_eq!(info.dll_characteristics, 0x0140);
        assert!(info.imports.contains("dwmapi.dll"));
        assert_eq!(info.resources.len(), 1);
        assert_eq!(info.resources[0].rsrc_type, RT_MANIFEST);
        assert_eq!(info.resources[0].rsrc_id, 1);
        assert_eq!(info.resources[0].data, b"PerMonitorV2");
    }

    #[test]
    fn test_parse_pe32_plus_rejects_bad_magic_and_rsrc_cycle() {
        assert!(parse_pe32_plus(b"not a PE").is_err());
        let cyc = build_synthetic_pe(true);
        assert!(parse_pe32_plus(&cyc).is_err());
    }
}
