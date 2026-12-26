//! Pure-Rust bounds-checked ELF64 parser for Linux binary & Android `.so` verification.

use std::collections::HashSet;

use crate::{cstr_at, u16_le, u32_le, u64_le};

pub(crate) const EM_X86_64: u16 = 62;
pub(crate) const EM_AARCH64: u16 = 183;

pub(crate) struct Elf64Info {
    pub e_machine: u16,
    pub needed: Vec<String>,
    pub has_rpath_or_runpath: bool,
    pub load_aligns: Vec<u64>,
    pub defined_dynsyms: HashSet<String>,
    pub undef_strong_dynsyms: Vec<String>,
    pub max_glibc: Option<(u32, u32, u32)>,
    pub has_glibc_private: bool,
}

pub(crate) fn parse_elf64(bytes: &[u8]) -> Result<Elf64Info, String> {
    if bytes.len() < 64 || &bytes[0..4] != b"\x7fELF" {
        return Err("Not an ELF file".into());
    }
    if bytes[4] != 2 || bytes[5] != 1 {
        return Err("Expected 64-bit little-endian ELF".into());
    }
    let e_machine = u16_le(bytes, 18).ok_or("bad e_machine")?;
    let e_phoff = usize::try_from(u64_le(bytes, 32).ok_or("bad phoff")?).map_err(|_| "phoff overflow")?;
    let e_shoff = usize::try_from(u64_le(bytes, 40).ok_or("bad shoff")?).map_err(|_| "shoff overflow")?;
    let e_phentsize = u16_le(bytes, 54).ok_or("bad phentsize")? as usize;
    let e_phnum = u16_le(bytes, 56).ok_or("bad phnum")? as usize;
    let e_shentsize = u16_le(bytes, 58).ok_or("bad shentsize")? as usize;
    let e_shnum = u16_le(bytes, 60).ok_or("bad shnum")? as usize;

    if e_phnum > 0 && e_phentsize < 56 {
        return Err(format!("Invalid ELF64 e_phentsize={e_phentsize} (< 56)"));
    }
    if e_shnum > 0 && e_shentsize < 64 {
        return Err(format!("Invalid ELF64 e_shentsize={e_shentsize} (< 64)"));
    }

    let mut load_aligns = Vec::new();
    for i in 0..e_phnum {
        let off = i
            .checked_mul(e_phentsize)
            .and_then(|d| e_phoff.checked_add(d))
            .ok_or("phdr offset overflow")?;
        let p_type = u32_le(bytes, off).ok_or("truncated phdr")?;
        if p_type == 1 {
            // PT_LOAD
            let p_align = u64_le(bytes, off.checked_add(48).ok_or("p_align overflow")?)
                .ok_or("truncated p_align")?;
            load_aligns.push(p_align);
        }
    }

    struct Shdr {
        sh_type: u32,
        sh_offset: usize,
        sh_size: usize,
        sh_link: usize,
        sh_entsize: usize,
    }
    let mut shdrs = Vec::with_capacity(e_shnum.min(4096));
    for i in 0..e_shnum {
        let off = i
            .checked_mul(e_shentsize)
            .and_then(|d| e_shoff.checked_add(d))
            .ok_or("shdr offset overflow")?;
        let sh_type = u32_le(bytes, off.checked_add(4).ok_or("shdr overflow")?)
            .ok_or("truncated shdr")?;
        let sh_offset = usize::try_from(
            u64_le(bytes, off.checked_add(24).ok_or("shdr overflow")?)
                .ok_or("truncated sh_offset")?,
        )
        .map_err(|_| "sh_offset overflow")?;
        let sh_size = usize::try_from(
            u64_le(bytes, off.checked_add(32).ok_or("shdr overflow")?)
                .ok_or("truncated sh_size")?,
        )
        .map_err(|_| "sh_size overflow")?;
        let sh_link = u32_le(bytes, off.checked_add(40).ok_or("shdr overflow")?)
            .ok_or("truncated sh_link")? as usize;
        let sh_entsize = usize::try_from(
            u64_le(bytes, off.checked_add(56).ok_or("shdr overflow")?)
                .ok_or("truncated sh_entsize")?,
        )
        .map_err(|_| "sh_entsize overflow")?;
        shdrs.push(Shdr {
            sh_type,
            sh_offset,
            sh_size,
            sh_link,
            sh_entsize,
        });
    }

    let sec_slice = |idx: usize| -> Option<&[u8]> {
        let s = shdrs.get(idx)?;
        bytes.get(s.sh_offset..s.sh_offset.checked_add(s.sh_size)?)
    };

    let mut needed = Vec::new();
    let mut has_rpath_or_runpath = false;
    let mut defined_dynsyms = HashSet::new();
    let mut undef_strong_dynsyms = Vec::new();
    let mut max_glibc: Option<(u32, u32, u32)> = None;
    let mut has_glibc_private = false;

    for s in &shdrs {
        let is_critical = matches!(s.sh_type, 6 | 11 | 0x6FFF_FFFE);
        let Some(end) = s.sh_offset.checked_add(s.sh_size) else {
            if is_critical {
                return Err(format!("ELF64 critical section {} offset+size overflow", s.sh_type));
            }
            continue;
        };
        let Some(data) = bytes.get(s.sh_offset..end) else {
            if is_critical {
                return Err(format!("ELF64 critical section {} truncated/out-of-bounds", s.sh_type));
            }
            continue;
        };
        match s.sh_type {
            6 => {
                // SHT_DYNAMIC
                let strtab = sec_slice(s.sh_link)
                    .ok_or("ELF64 SHT_DYNAMIC sh_link string table invalid or out of bounds")?;
                let mut pos = 0usize;
                while pos.checked_add(16).is_some_and(|e| e <= data.len()) {
                    let tag = u64_le(data, pos).unwrap_or(0);
                    let val = u64_le(data, pos + 8).unwrap_or(0);
                    pos += 16;
                    if tag == 0 {
                        break;
                    } else if tag == 1 {
                        let off = usize::try_from(val).map_err(|_| "DT_NEEDED offset overflow")?;
                        needed.push(cstr_at(strtab, off));
                    } else if tag == 15 || tag == 29 {
                        has_rpath_or_runpath = true;
                    }
                }
            }
            11 => {
                // SHT_DYNSYM
                let strtab = sec_slice(s.sh_link)
                    .ok_or("ELF64 SHT_DYNSYM sh_link string table invalid or out of bounds")?;
                let esz = s.sh_entsize.max(24);
                let mut pos = 0usize;
                while pos.checked_add(24).is_some_and(|e| e <= data.len()) {
                    let st_name = u32_le(data, pos).unwrap_or(0) as usize;
                    let st_info = *data.get(pos + 4).unwrap_or(&0);
                    let st_bind = st_info >> 4;
                    let st_shndx = u16_le(data, pos + 6).unwrap_or(0);
                    if st_name != 0 {
                        let name = cstr_at(strtab, st_name);
                        if !name.is_empty() {
                            if st_shndx != 0 {
                                defined_dynsyms.insert(name);
                            } else if st_bind != 2 {
                                // SHN_UNDEF and not STB_WEAK
                                undef_strong_dynsyms.push(name);
                            }
                        }
                    }
                    let Some(next) = pos.checked_add(esz) else {
                        break;
                    };
                    pos = next;
                }
            }
            0x6FFF_FFFE => {
                // SHT_GNU_VERNEED
                let strtab = sec_slice(s.sh_link)
                    .ok_or("ELF64 SHT_GNU_VERNEED sh_link string table invalid or out of bounds")?;
                let mut off = 0usize;
                let mut guard = 0usize;
                while guard < 4096 && off.checked_add(16).is_some_and(|e| e <= data.len()) {
                    guard += 1;
                    let vn_cnt = u16_le(data, off + 2).unwrap_or(0) as usize;
                    let vn_aux = u32_le(data, off + 8).unwrap_or(0) as usize;
                    let vn_next = u32_le(data, off + 12).unwrap_or(0) as usize;
                    let Some(mut aoff) = off.checked_add(vn_aux) else {
                        break;
                    };
                    for _ in 0..vn_cnt.min(4096) {
                        if !aoff.checked_add(16).is_some_and(|e| e <= data.len()) {
                            break;
                        }
                        let vna_name = u32_le(data, aoff + 8).unwrap_or(0) as usize;
                        let vna_next = u32_le(data, aoff + 12).unwrap_or(0) as usize;
                        let ver = cstr_at(strtab, vna_name);
                        if ver == "GLIBC_PRIVATE" {
                            has_glibc_private = true;
                        } else if let Some(rest) = ver.strip_prefix("GLIBC_") {
                            let mut parts = rest.split('.');
                            if let (Some(maj_s), Some(min_s)) = (parts.next(), parts.next()) {
                                if let (Ok(maj), Ok(min)) =
                                    (maj_s.parse::<u32>(), min_s.parse::<u32>())
                                {
                                    let pat = parts
                                        .next()
                                        .and_then(|p| p.parse::<u32>().ok())
                                        .unwrap_or(0);
                                    let cur = (maj, min, pat);
                                    if max_glibc.is_none_or(|m| cur > m) {
                                        max_glibc = Some(cur);
                                    }
                                } else {
                                    // Non-numeric GLIBC_* tag (e.g. GLIBC_ABI_DT_RELR) breaks <= 2.28 portability
                                    has_glibc_private = true;
                                }
                            } else {
                                has_glibc_private = true;
                            }
                        }
                        if vna_next == 0 {
                            break;
                        }
                        let Some(next_a) = aoff.checked_add(vna_next) else {
                            break;
                        };
                        aoff = next_a;
                    }
                    if vn_next == 0 {
                        break;
                    }
                    let Some(next_o) = off.checked_add(vn_next) else {
                        break;
                    };
                    off = next_o;
                }
            }
            _ => {}
        }
    }

    Ok(Elf64Info {
        e_machine,
        needed,
        has_rpath_or_runpath,
        load_aligns,
        defined_dynsyms,
        undef_strong_dynsyms,
        max_glibc,
        has_glibc_private,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_shdr(
        buf: &mut Vec<u8>,
        sh_type: u32,
        sh_offset: u64,
        sh_size: u64,
        sh_link: u32,
        sh_entsize: u64,
    ) {
        let mut s = [0u8; 64];
        s[4..8].copy_from_slice(&sh_type.to_le_bytes());
        s[24..32].copy_from_slice(&sh_offset.to_le_bytes());
        s[32..40].copy_from_slice(&sh_size.to_le_bytes());
        s[40..44].copy_from_slice(&sh_link.to_le_bytes());
        s[56..64].copy_from_slice(&sh_entsize.to_le_bytes());
        buf.extend_from_slice(&s);
    }

    #[test]
    fn test_parse_synthetic_elf64_sections_and_glibc() {
        let mut buf = vec![0u8; 64];
        buf[0..4].copy_from_slice(b"\x7fELF");
        buf[4] = 2; // 64-bit
        buf[5] = 1; // little-endian
        buf[18..20].copy_from_slice(&EM_AARCH64.to_le_bytes());

        // Program header at offset 64 (1 PT_LOAD with 16384 alignment)
        let phoff = buf.len() as u64;
        let mut ph = [0u8; 56];
        ph[0..4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
        ph[48..56].copy_from_slice(&16384u64.to_le_bytes());
        buf.extend_from_slice(&ph);

        // String table (section 1)
        let str_off = buf.len() as u64;
        let strtab = b"\0libc.so.6\0android_main\0strong_undef\0weak_undef\0GLIBC_2.17\0GLIBC_2.28\0";
        buf.extend_from_slice(strtab);
        let str_sz = strtab.len() as u64;

        let off_libc = 1u64;
        let off_main = 11u32;
        let off_strong = 24u32;
        let off_weak = 37u32;
        let off_g217 = 48u32;
        let off_g228 = 59u32;

        // SHT_DYNAMIC (section 2): DT_NEEDED(libc.so.6), DT_RUNPATH, DT_NULL
        let dyn_off = buf.len() as u64;
        buf.extend_from_slice(&1u64.to_le_bytes());
        buf.extend_from_slice(&off_libc.to_le_bytes());
        buf.extend_from_slice(&29u64.to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes());
        let dyn_sz = buf.len() as u64 - dyn_off;

        // SHT_DYNSYM (section 3): defined android_main, strong undef, weak undef
        let sym_off = buf.len() as u64;
        let mut sym = [0u8; 24];
        sym[0..4].copy_from_slice(&off_main.to_le_bytes());
        sym[4] = 1 << 4; // STB_GLOBAL
        sym[6..8].copy_from_slice(&1u16.to_le_bytes()); // defined
        buf.extend_from_slice(&sym);

        let mut sym2 = [0u8; 24];
        sym2[0..4].copy_from_slice(&off_strong.to_le_bytes());
        sym2[4] = 1 << 4; // STB_GLOBAL, SHN_UNDEF
        buf.extend_from_slice(&sym2);

        let mut sym3 = [0u8; 24];
        sym3[0..4].copy_from_slice(&off_weak.to_le_bytes());
        sym3[4] = 2 << 4; // STB_WEAK, SHN_UNDEF
        buf.extend_from_slice(&sym3);
        let sym_sz = buf.len() as u64 - sym_off;

        // SHT_GNU_VERNEED (section 4): 1 Verneed with 2 Vernaux (GLIBC_2.17, GLIBC_2.28)
        let vn_off = buf.len() as u64;
        let mut vn = [0u8; 16];
        vn[2..4].copy_from_slice(&2u16.to_le_bytes()); // vn_cnt = 2
        vn[8..12].copy_from_slice(&16u32.to_le_bytes()); // vn_aux = 16
        buf.extend_from_slice(&vn);

        let mut vna1 = [0u8; 16];
        vna1[8..12].copy_from_slice(&off_g217.to_le_bytes());
        vna1[12..16].copy_from_slice(&16u32.to_le_bytes()); // vna_next = 16
        buf.extend_from_slice(&vna1);

        let mut vna2 = [0u8; 16];
        vna2[8..12].copy_from_slice(&off_g228.to_le_bytes());
        buf.extend_from_slice(&vna2);
        let vn_sz = buf.len() as u64 - vn_off;

        // Section headers (0=null, 1=strtab, 2=dynamic, 3=dynsym, 4=verneed)
        let shoff = buf.len() as u64;
        push_shdr(&mut buf, 0, 0, 0, 0, 0);
        push_shdr(&mut buf, 3, str_off, str_sz, 0, 0);
        push_shdr(&mut buf, 6, dyn_off, dyn_sz, 1, 16);
        push_shdr(&mut buf, 11, sym_off, sym_sz, 1, 24);
        push_shdr(&mut buf, 0x6FFF_FFFE, vn_off, vn_sz, 1, 0);

        buf[32..40].copy_from_slice(&phoff.to_le_bytes());
        buf[40..48].copy_from_slice(&shoff.to_le_bytes());
        buf[54..56].copy_from_slice(&56u16.to_le_bytes());
        buf[56..58].copy_from_slice(&1u16.to_le_bytes());
        buf[58..60].copy_from_slice(&64u16.to_le_bytes());
        buf[60..62].copy_from_slice(&5u16.to_le_bytes());

        let info = parse_elf64(&buf).expect("valid ELF64");
        assert_eq!(info.e_machine, EM_AARCH64);
        assert_eq!(info.load_aligns, vec![16384]);
        assert_eq!(info.needed, vec!["libc.so.6"]);
        assert!(info.has_rpath_or_runpath);
        assert!(info.defined_dynsyms.contains("android_main"));
        assert_eq!(info.undef_strong_dynsyms, vec!["strong_undef"]);
        assert_eq!(info.max_glibc, Some((2, 28, 0)));
        assert!(!info.has_glibc_private);
    }

    #[test]
    fn test_parse_elf64_rejects_invalid_headers() {
        assert!(parse_elf64(b"not an elf").is_err());
        let mut elf32 = vec![0u8; 64];
        elf32[0..4].copy_from_slice(b"\x7fELF");
        elf32[4] = 1; // 32-bit
        elf32[5] = 1;
        assert!(parse_elf64(&elf32).is_err());
    }
}
