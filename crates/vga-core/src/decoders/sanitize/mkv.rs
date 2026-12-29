//! Defensive Matroska / WebM EBML header, lacing, SeekHead & CodecPrivate pre-validator for Symphonia 0.5.5.

#[cfg(feature = "full-codecs")]
use std::collections::HashSet;

#[cfg(feature = "full-codecs")]
use super::ogg_vorbis::{parse_vorbis_ident_info, validate_vorbis_comment_packet, validate_vorbis_setup_packet};

#[cfg(feature = "full-codecs")]
fn read_ebml_vint(buf: &[u8], pos: usize, is_id: bool) -> Option<(u64, usize, usize, bool)> {
    let first = *buf.get(pos)?;
    if first == 0 {
        return None;
    }
    let width = first.leading_zeros() as usize + 1;
    let max_w = if is_id { 4 } else { 8 };
    if width > max_w || pos + width > buf.len() {
        return None;
    }
    let mut val = if is_id {
        first as u64
    } else {
        (first & 0xFFu8.checked_shr(width as u32).unwrap_or(0)) as u64
    };
    for i in 1..width {
        val = (val << 8) | (buf[pos + i] as u64);
    }
    // Match Symphonia ebml.rs:58 — only 1-byte 0xFF is treated as unknown size
    let unknown = !is_id && width == 1 && first == 0xFF;
    Some((val, pos + width, width, unknown))
}

#[cfg(feature = "full-codecs")]
fn validate_mkv_block_lacing(block: &[u8], cluster_ts: u64) -> bool {
    let Some((_, p1, _, _)) = read_ebml_vint(block, 0, false) else {
        return false;
    };
    if p1 + 3 > block.len() {
        return false;
    }
    // Guard against Symphonia mkv/lacing.rs:72-79 `-i16::MIN` overflow,
    // `cluster_ts - (-rel_ts)` underflow, and `cluster_ts + rel_ts` u64 overflow.
    let rel_ts = i16::from_be_bytes([block[p1], block[p1 + 1]]);
    if rel_ts == i16::MIN
        || (rel_ts < 0 && ((-rel_ts) as u64) > cluster_ts)
        || (rel_ts > 0 && cluster_ts.checked_add(rel_ts as u64).is_none())
    {
        return false;
    }
    let flags = block[p1 + 2];
    let lacing = (flags >> 1) & 0x03;
    let mut p = p1 + 3;
    match lacing {
        0 => true,
        1 => {
            // Xiph lacing
            if p >= block.len() {
                return false;
            }
            let n_stored = block[p] as usize;
            p += 1;
            let mut sum = 0u64;
            for _ in 0..n_stored {
                let mut fsz = 0u64;
                loop {
                    if p >= block.len() {
                        return false;
                    }
                    let b = block[p] as u64;
                    p += 1;
                    fsz = fsz.saturating_add(b);
                    if b < 255 {
                        break;
                    }
                    if fsz > block.len() as u64 {
                        return false;
                    }
                }
                sum = sum.saturating_add(fsz);
                if sum > (block.len() - p) as u64 {
                    return false;
                }
            }
            true
        }
        2 => {
            // Fixed-size lacing
            if p >= block.len() {
                return false;
            }
            let frames = (block[p] as usize) + 1;
            p += 1;
            let rem = block.len() - p;
            rem.is_multiple_of(frames)
        }
        3 => {
            // EBML lacing (signed VINT deltas; prevent negative wraparound to huge u64)
            if p >= block.len() {
                return false;
            }
            let n_stored = block[p] as usize;
            p += 1;
            let mut sum = 0u64;
            let mut last_sz: Option<i64> = None;
            for _ in 0..n_stored {
                let Some((raw_v, np, width, unknown)) = read_ebml_vint(block, p, false) else {
                    return false;
                };
                // Symphonia ebml.rs:78 returns u64::MAX for 0xFF in both unsigned & signed VINTs -> 16 EB OOM
                if unknown {
                    return false;
                }
                p = np;
                let sz = if let Some(prev) = last_sz {
                    let half = (1i64 << (width * 7 - 1)) - 1;
                    let delta = (raw_v as i64).checked_sub(half);
                    let Some(d) = delta else {
                        return false;
                    };
                    let Some(next) = prev.checked_add(d) else {
                        return false;
                    };
                    if next < 0 {
                        return false;
                    }
                    next
                } else {
                    if raw_v > i64::MAX as u64 {
                        return false;
                    }
                    raw_v as i64
                };
                last_sz = Some(sz);
                sum = sum.saturating_add(sz as u64);
                if sum > (block.len() - p) as u64 {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

#[cfg(feature = "full-codecs")]
fn validate_mkv_track_codec_private(codec_id: &[u8], priv_data: &[u8]) -> bool {
    // Symphonia ebml.rs:491 truncates Type::String at the first NUL byte
    let codec_id = codec_id.split(|&b| b == 0).next().unwrap_or(codec_id);
    if codec_id == b"A_FLAC" {
        // Must start with `fLaC` and FIRST block MUST be StreamInfo (type 0, len 34)
        // to prevent Symphonia's mkv/demuxer.rs:127 infinite loop on non-StreamInfo first block!
        if priv_data.len() < 42 || &priv_data[0..4] != b"fLaC" {
            return false;
        }
        let b0_type = priv_data[4] & 0x7F;
        let b0_len = ((priv_data[5] as usize) << 16)
            | ((priv_data[6] as usize) << 8)
            | (priv_data[7] as usize);
        if b0_type != 0 || b0_len != 34 {
            return false;
        }
        return true;
    }
    if codec_id == b"A_VORBIS" {
        // Xiph-laced 3 Vorbis headers: [2, xiph(l0), xiph(l1), pkt0, pkt1, pkt2]
        if priv_data.len() < 16 || priv_data.len() > 512 * 1024 || priv_data[0] != 2 {
            return false;
        }
        let mut p = 1usize;
        let mut lens = [0usize; 2];
        for slot in &mut lens {
            let mut acc = 0usize;
            loop {
                if p >= priv_data.len() {
                    return false;
                }
                let b = priv_data[p] as usize;
                p += 1;
                acc = acc.saturating_add(b);
                if b < 255 {
                    break;
                }
                if acc > priv_data.len() {
                    return false;
                }
            }
            *slot = acc;
        }
        if lens[0].saturating_add(lens[1]) > priv_data.len().saturating_sub(p) {
            return false;
        }
        let pkt0 = &priv_data[p..p + lens[0]];
        let pkt1 = &priv_data[p + lens[0]..p + lens[0] + lens[1]];
        let pkt2 = &priv_data[p + lens[0] + lens[1]..];
        let Some((v_ch, v_bs0, v_bs1)) = parse_vorbis_ident_info(pkt0) else {
            return false;
        };
        if !validate_vorbis_comment_packet(pkt1)
            || !validate_vorbis_setup_packet(pkt2, v_ch, v_bs0, v_bs1)
        {
            return false;
        }
    }
    true
}

#[cfg(feature = "full-codecs")]
pub(super) fn validate_ebml_stream(buf: &[u8]) -> bool {
    let mut stack: Vec<(usize, u64)> = vec![(buf.len(), 0)];
    let mut pos = 0usize;
    let mut elems = 0usize;
    const MAX_ELEMS: usize = 65_536;

    // Active TrackEntry state (reject nested 0xAE)
    let mut in_track = false;
    let mut track_codec_id: Option<&[u8]> = None;
    let mut track_codec_priv: Option<&[u8]> = None;

    // SeekHead verification: every SeekHead target (Tracks/Info/Tags/Cues) must point to an exact validated Segment child
    let mut segment_data_start: Option<usize> = None;
    let mut seg_children: HashSet<(usize, u64)> = HashSet::new();
    let mut in_seek = false;
    let mut seek_id: Option<u64> = None;
    let mut seek_pos: Option<u64> = None;
    let mut seek_targets: Vec<(u64, u64)> = Vec::new();
    let mut cur_cluster_ts: u64 = 0;

    while pos < buf.len() {
        while stack.len() > 1 {
            let Some(&(top_end, _)) = stack.last() else {
                return false;
            };
            if pos < top_end {
                break;
            }
            let Some((_, closed_eid)) = stack.pop() else {
                return false;
            };
            if closed_eid == 0x1F43B675 {
                cur_cluster_ts = 0;
            } else if closed_eid == 0xAE && in_track {
                if let (Some(cid), Some(cp)) = (track_codec_id, track_codec_priv) {
                    if !validate_mkv_track_codec_private(cid, cp) {
                        return false;
                    }
                }
                in_track = false;
                track_codec_id = None;
                track_codec_priv = None;
            } else if closed_eid == 0x4DBB && in_seek {
                if let (Some(sid), Some(spos)) = (seek_id, seek_pos) {
                    if seek_targets.len() >= 128 {
                        return false;
                    }
                    seek_targets.push((sid, spos));
                }
                in_seek = false;
                seek_id = None;
                seek_pos = None;
            }
        }
        let Some(&(cur_end, parent_eid)) = stack.last() else {
            return false;
        };
        if pos >= cur_end {
            break;
        }

        elems += 1;
        if elems > MAX_ELEMS {
            return false;
        }
        let elem_pos = pos;
        let Some((eid, p1, _, _)) = read_ebml_vint(buf, pos, true) else {
            return false;
        };
        let Some((dlen, p2, _, unknown)) = read_ebml_vint(buf, p1, false) else {
            return false;
        };
        // Reject element headers crossing past enclosing master container boundary (prevents cur_end - p2 underflow)
        if p2 > cur_end {
            return false;
        }

        if parent_eid == 0x18538067 {
            seg_children.insert((elem_pos, eid));
        }

        if unknown {
            // Unknown-size Segment only at top level (once), unknown-size Cluster only inside Segment
            if eid == 0x18538067 {
                if parent_eid != 0 || segment_data_start.is_some() || stack.len() >= 16 {
                    return false;
                }
                segment_data_start = Some(p2);
                stack.push((cur_end, eid));
                pos = p2;
                continue;
            } else if eid == 0x1F43B675 {
                if parent_eid != 0x18538067 {
                    return false;
                }
                // Sibling unknown-size Cluster: reset Cluster Timestamp and stay at Segment depth
                cur_cluster_ts = 0;
                pos = p2;
                continue;
            } else {
                return false;
            }
        }

        if dlen > cur_end.saturating_sub(p2) as u64 {
            return false;
        }
        let child_end = p2 + dlen as usize;

        // Master container elements
        if matches!(
            eid,
            0x1A45DFA3
                | 0x18538067
                | 0x114D9B74
                | 0x4DBB
                | 0x1549A966
                | 0x1654AE6B
                | 0xAE
                | 0xE1
                | 0x1F43B675
                | 0xA0
                | 0x1C53BB6B
                | 0xBB
                | 0xB7
                | 0x1254C367
                | 0x7373
                | 0x67C8
        ) {
            // Symphonia ebml.rs:143 confuses dlen==0 with unknown size -> assert_eq! panic
            if dlen == 0 {
                return false;
            }
            if stack.len() >= 16 {
                return false;
            }
            if eid == 0x18538067 {
                if parent_eid != 0 || segment_data_start.is_some() {
                    return false;
                }
                segment_data_start = Some(p2);
            }
            if eid == 0x1F43B675 {
                cur_cluster_ts = 0;
            }
            if eid == 0xAE {
                if in_track {
                    return false; // Reject nested TrackEntry clobbering outer track validation
                }
                in_track = true;
                track_codec_id = None;
                track_codec_priv = None;
            } else if eid == 0x4DBB {
                if in_seek {
                    return false;
                }
                in_seek = true;
                seek_id = None;
                seek_pos = None;
            }
            stack.push((child_end, eid));
            pos = p2;
            continue;
        }

        // Leaf element semantic checks
        match eid {
            0x2AD7B1 => {
                // TimestampScale: must be 1..=u32::MAX (prevents div-by-zero & u32::try_from.unwrap() panic)
                if dlen == 0 || dlen > 8 {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                if v == 0 || v > u32::MAX as u64 {
                    return false;
                }
            }
            0x53AB if parent_eid == 0x4DBB => {
                if dlen == 0 || dlen > 4 || seek_id.is_some() {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                seek_id = Some(v);
            }
            0x53AC if parent_eid == 0x4DBB => {
                // RFC 8794 / Symphonia ebml.rs:456: 0-byte EBML unsigned int decodes to 0
                if dlen > 8 || seek_pos.is_some() {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                seek_pos = Some(v);
            }
            0x86 if parent_eid == 0xAE => {
                if track_codec_id.is_some() {
                    return false;
                }
                track_codec_id = Some(&buf[p2..child_end]);
            }
            0x63A2 if parent_eid == 0xAE => {
                if track_codec_priv.is_some() {
                    return false;
                }
                track_codec_priv = Some(&buf[p2..child_end]);
            }
            0xE7 => {
                // Cluster Timestamp (RFC 8794: 0-byte unsigned int decodes to 0);
                // cap to i64::MAX so laced frame duration additions cannot wrap u64 in Symphonia.
                if dlen > 8 {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                if v > i64::MAX as u64 {
                    return false;
                }
                cur_cluster_ts = v;
            }
            0xF1 => {
                // CueClusterPosition inside Cues: guard `segment_pos + cluster_position` u64 overflow
                if dlen > 8 {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                if let Some(seg_start) = segment_data_start {
                    if (seg_start as u64).checked_add(v).is_none() {
                        return false;
                    }
                }
            }
            0xA3 | 0xA1 => {
                // SimpleBlock / Block lacing & rel_ts validation
                if !validate_mkv_block_lacing(&buf[p2..child_end], cur_cluster_ts) {
                    return false;
                }
            }
            _ => {}
        }

        pos = child_end;
    }

    // Flush any TrackEntry / Seek ending exactly at EOF
    if in_track {
        if let (Some(cid), Some(cp)) = (track_codec_id, track_codec_priv) {
            if !validate_mkv_track_codec_private(cid, cp) {
                return false;
            }
        }
    }
    if in_seek {
        if let (Some(sid), Some(spos)) = (seek_id, seek_pos) {
            if seek_targets.len() >= 128 {
                return false;
            }
            seek_targets.push((sid, spos));
        }
    }

    // Verify all SeekHead targets parsed by Symphonia demuxer.rs:337-406:
    // - Guard `segment_pos + element.position` u64 overflow for EVERY SeekID.
    // - For core metadata sections (Tracks/Info/Tags/Cues), also verify target exists in seg_children.
    if let Some(seg_start) = segment_data_start {
        let mut seen_seek_targets: HashSet<(u64, u64)> = HashSet::new();
        for (sid, spos) in seek_targets {
            if (seg_start as u64).checked_add(spos).is_none() {
                return false;
            }
            if matches!(sid, 0x1654AE6B | 0x1549A966 | 0x1254C367 | 0x1C53BB6B) {
                if !seen_seek_targets.insert((sid, spos)) {
                    return false;
                }
                let Ok(off) = usize::try_from(spos) else {
                    return false;
                };
                let Some(abs_pos) = seg_start.checked_add(off) else {
                    return false;
                };
                if !seg_children.contains(&(abs_pos, sid)) {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(all(test, feature = "full-codecs"))]
pub(crate) fn test_validate_ebml_stream(buf: &[u8]) -> bool {
    validate_ebml_stream(buf)
}
