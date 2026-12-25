//! Pure-Rust bounds-checked ZIP Central Directory parser for Android APK inspection.

use crate::{u16_le, u32_le};

pub(crate) struct ZipEntryMeta {
    pub name: String,
    pub method: u16,
    pub data_offset: usize,
    pub uncomp_size: usize,
}

pub(crate) fn parse_zip_entries(raw: &[u8]) -> Result<Vec<ZipEntryMeta>, String> {
    let search_start = raw.len().saturating_sub(66_000);
    let eocd = raw[search_start..]
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .map(|i| search_start + i)
        .ok_or("Missing ZIP EOCD")?;
    let comment_len = u16_le(raw, eocd + 20).ok_or("bad eocd comment_len")? as usize;
    if eocd
        .checked_add(22)
        .and_then(|v| v.checked_add(comment_len))
        != Some(raw.len())
    {
        return Err("ZIP EOCD comment length does not match end-of-file".into());
    }
    let total_entries = u16_le(raw, eocd + 10).ok_or("bad eocd entries")? as usize;
    let mut cd_pos = u32_le(raw, eocd + 16).ok_or("bad cd offset")? as usize;

    let mut out = Vec::with_capacity(total_entries.min(4096));
    for _ in 0..total_entries {
        if raw.get(cd_pos..cd_pos.checked_add(4).ok_or("cd overflow")?) != Some(b"PK\x01\x02") {
            return Err("Corrupt ZIP central directory".into());
        }
        let method = u16_le(raw, cd_pos + 10).ok_or("bad method")?;
        let comp_size = u32_le(raw, cd_pos + 20).ok_or("bad comp_sz")? as usize;
        let uncomp_size = u32_le(raw, cd_pos + 24).ok_or("bad uncomp_sz")? as usize;
        let name_len = u16_le(raw, cd_pos + 28).ok_or("bad name_len")? as usize;
        let extra_len = u16_le(raw, cd_pos + 30).ok_or("bad extra_len")? as usize;
        let comment_len = u16_le(raw, cd_pos + 32).ok_or("bad comment_len")? as usize;
        let lh_off = u32_le(raw, cd_pos + 42).ok_or("bad lh_off")? as usize;

        let name_start = cd_pos.checked_add(46).ok_or("name start overflow")?;
        let name_end = name_start.checked_add(name_len).ok_or("name end overflow")?;
        let name = String::from_utf8_lossy(raw.get(name_start..name_end).ok_or("bad name")?)
            .into_owned();
        cd_pos = name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
            .ok_or("cd advance overflow")?;

        if raw.get(lh_off..lh_off.checked_add(4).ok_or("lh magic overflow")?) != Some(b"PK\x03\x04")
        {
            return Err(format!("Corrupt ZIP local file header for {name}"));
        }
        let l_method =
            u16_le(raw, lh_off.checked_add(8).ok_or("lh overflow")?).ok_or("bad lh method")?;
        if l_method != method {
            return Err(format!(
                "ZIP method mismatch between central dir ({method}) and local header ({l_method}) for {name}"
            ));
        }
        if method == 0 && comp_size != uncomp_size {
            return Err(format!(
                "ZIP_STORED entry {name} has comp_size ({comp_size}) != uncomp_size ({uncomp_size})"
            ));
        }
        let l_nlen =
            u16_le(raw, lh_off.checked_add(26).ok_or("lh overflow")?).ok_or("bad lh nlen")?
                as usize;
        let l_elen =
            u16_le(raw, lh_off.checked_add(28).ok_or("lh overflow")?).ok_or("bad lh elen")?
                as usize;
        let data_offset = lh_off
            .checked_add(30)
            .and_then(|v| v.checked_add(l_nlen))
            .and_then(|v| v.checked_add(l_elen))
            .ok_or("data_offset overflow")?;
        if data_offset > raw.len() {
            return Err(format!("ZIP data_offset out of bounds for {name}"));
        }

        out.push(ZipEntryMeta {
            name,
            method,
            data_offset,
            uncomp_size,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_stored_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut cd = Vec::new();
        for &(name, payload) in files {
            let lh_off = out.len() as u32;
            let nb = name.as_bytes();
            // Local file header
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&20u16.to_le_bytes()); // version
            out.extend_from_slice(&0u16.to_le_bytes()); // flags
            out.extend_from_slice(&0u16.to_le_bytes()); // method=STORED
            out.extend_from_slice(&0u32.to_le_bytes()); // time/date
            out.extend_from_slice(&0u32.to_le_bytes()); // crc
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes()); // extra
            out.extend_from_slice(nb);
            out.extend_from_slice(payload);

            // Central directory entry
            cd.extend_from_slice(b"PK\x01\x02");
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes()); // STORED
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(nb.len() as u16).to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&lh_off.to_le_bytes());
            cd.extend_from_slice(nb);
        }
        let cd_off = out.len() as u32;
        let cd_sz = cd.len() as u32;
        out.extend_from_slice(&cd);
        // EOCD
        out.extend_from_slice(b"PK\x05\x06");
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_sz.to_le_bytes());
        out.extend_from_slice(&cd_off.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn test_parse_zip_entries_roundtrip() {
        let z = build_stored_zip(&[
            ("resources.arsc", b"ARSC"),
            ("classes.dex", b"dex\n035\0"),
        ]);
        let entries = parse_zip_entries(&z).expect("valid zip");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "resources.arsc");
        assert_eq!(entries[0].method, 0);
        assert_eq!(
            &z[entries[0].data_offset..entries[0].data_offset + entries[0].uncomp_size],
            b"ARSC"
        );
        assert_eq!(entries[1].name, "classes.dex");
        assert_eq!(entries[1].uncomp_size, 8);
    }

    #[test]
    fn test_parse_zip_rejects_corrupt() {
        assert!(parse_zip_entries(b"not a zip archive").is_err());
        let mut with_tail = build_stored_zip(&[("a.txt", b"hi")]);
        with_tail.extend_from_slice(b"trailing");
        assert!(parse_zip_entries(&with_tail).is_err());
    }
}
