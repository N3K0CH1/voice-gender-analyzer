//! Defensive ISO-BMFF / MP4 / M4A / QuickTime box & ESDS pre-validator for Symphonia 0.5.5.

#[cfg(feature = "full-codecs")]
fn read_mp4_descr_len(buf: &[u8], pos: &mut usize, end: usize) -> Option<usize> {
    let mut len = 0usize;
    for _ in 0..4 {
        if *pos >= end {
            return None;
        }
        let b = buf[*pos];
        *pos += 1;
        len = (len << 7) | ((b & 0x7F) as usize);
        if (b & 0x80) == 0 {
            return Some(len);
        }
    }
    Some(len)
}

#[cfg(feature = "full-codecs")]
fn validate_mp4_esds(buf: &[u8], start: usize, end: usize) -> bool {
    if end.saturating_sub(start) < 4 {
        return false;
    }
    let mut pos = start + 4; // skip fullbox version/flags
    let mut saw_es = false;
    while pos + 2 <= end {
        let tag = buf[pos];
        pos += 1;
        let Some(dlen) = read_mp4_descr_len(buf, &mut pos, end) else {
            return false;
        };
        if dlen > end.saturating_sub(pos) {
            return false;
        }
        let dend = pos + dlen;
        if tag == 0x03 {
            // ES_DescrTag: 2-byte ES_ID + 1-byte flags (min 3 bytes)
            if dlen < 3 {
                return false;
            }
            let mut ep = pos + 2;
            let flags = buf[ep];
            ep += 1;
            if (flags & 0x80) != 0 {
                if ep + 2 > dend {
                    return false;
                }
                ep += 2;
            }
            if (flags & 0x40) != 0 {
                if ep >= dend {
                    return false;
                }
                let ulen = buf[ep] as usize;
                ep += 1;
                if ulen > dend.saturating_sub(ep) {
                    return false;
                }
                ep += ulen;
            }
            if (flags & 0x20) != 0 {
                if ep + 2 > dend {
                    return false;
                }
                ep += 2;
            }
            // Symphonia atoms/esds.rs:146 creates ScopedStream(len - 3) without subtracting optional
            // depends_on/url/ocr fields, so if any flag in 0xE0 is set, reject trailing bytes past dend.
            if (flags & 0xE0) != 0 && dend != end {
                return false;
            }
            let mut saw_dec_cfg = false;
            while ep + 2 <= dend {
                let sub_tag = buf[ep];
                ep += 1;
                let Some(slen) = read_mp4_descr_len(buf, &mut ep, dend) else {
                    return false;
                };
                if slen > dend.saturating_sub(ep) {
                    return false;
                }
                let send = ep + slen;
                if sub_tag == 0x04 {
                    // DecoderConfigDescriptor: 13-byte fixed header + optional DecSpecificInfo(0x05)
                    if slen < 13 {
                        return false;
                    }
                    saw_dec_cfg = true;
                    let mut dp = ep + 13;
                    while dp + 2 <= send {
                        let dtag = buf[dp];
                        dp += 1;
                        let Some(ds_len) = read_mp4_descr_len(buf, &mut dp, send) else {
                            return false;
                        };
                        if ds_len > send.saturating_sub(dp) || (dtag == 0x05 && ds_len > 65536) {
                            return false;
                        }
                        dp += ds_len;
                    }
                } else if sub_tag == 0x06 {
                    // Symphonia esds.rs:344 SLDescriptor::read ignores _len and always consumes 1 byte (0x02)
                    if slen != 1 || buf[ep] != 0x02 {
                        return false;
                    }
                }
                ep = send;
            }
            if !saw_dec_cfg {
                return false;
            }
            saw_es = true;
        }
        pos = dend;
    }
    saw_es
}

#[cfg(feature = "full-codecs")]
pub(super) struct Mp4Limits {
    pub(super) box_budget: usize,
    pub(super) trak_count: usize,
    pub(super) trex_count: usize,
    pub(super) total_stts_entries: usize,
    pub(super) total_trun_samples: u64,
    pub(super) traf_trun_samples: u32,
}

#[cfg(feature = "full-codecs")]
impl Mp4Limits {
    pub(super) fn new(box_budget: usize) -> Self {
        Self {
            box_budget,
            trak_count: 0,
            trex_count: 0,
            total_stts_entries: 0,
            total_trun_samples: 0,
            traf_trun_samples: 0,
        }
    }
}

#[cfg(all(test, feature = "full-codecs"))]
pub(crate) fn test_validate_mp4_boxes(buf: &[u8]) -> bool {
    let mut limits = Mp4Limits::new(65_536);
    let mut valid_end = buf.len();
    validate_mp4_boxes_ex(
        buf,
        0,
        buf.len(),
        0,
        Mp4Parent::Root,
        &mut limits,
        Some(&mut valid_end),
    )
}


#[cfg(feature = "full-codecs")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mp4Parent {
    Root,
    Moov,
    Udta,
    Stsd,
    Other,
}

#[cfg(feature = "full-codecs")]
pub(super) fn validate_mp4_boxes(
    buf: &[u8],
    start: usize,
    end: usize,
    depth: usize,
    parent: Mp4Parent,
    limits: &mut Mp4Limits,
) -> bool {
    validate_mp4_boxes_ex(buf, start, end, depth, parent, limits, None)
}

#[cfg(feature = "full-codecs")]
pub(super) fn validate_mp4_boxes_ex(
    buf: &[u8],
    start: usize,
    end: usize,
    depth: usize,
    parent: Mp4Parent,
    limits: &mut Mp4Limits,
    out_root_end: Option<&mut usize>,
) -> bool {
    const MAX_TRAKS: usize = 32;
    const MAX_TREX: usize = 32;
    const MAX_STTS_PER_BOX: usize = 8_192;
    const MAX_STTS_TOTAL: usize = 16_384;
    const MAX_TRUN_HAS_DUR: u64 = 4_096;
    const MAX_TRUN_PER_TRAF: u32 = 250_000;
    const MAX_TRUN_TOTAL: u64 = 250_000;
    const MAX_ELST_ENTRIES: usize = 1_024;

    if depth > 14 {
        return false;
    }
    let max_pkt = buf.len().min(16 * 1024 * 1024) as u32;
    let mut pos = start;
    while pos + 8 <= end {
        if limits.box_budget == 0 {
            return false;
        }
        limits.box_budget -= 1;
        let sz32 = u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]) as u64;
        let btype = &buf[pos + 4..pos + 8];
        let (hdr_len, box_size) = if sz32 == 1 {
            if pos + 16 > end {
                return false;
            }
            let sz64 = u64::from_be_bytes([
                buf[pos + 8],
                buf[pos + 9],
                buf[pos + 10],
                buf[pos + 11],
                buf[pos + 12],
                buf[pos + 13],
                buf[pos + 14],
                buf[pos + 15],
            ]);
            (16usize, sz64)
        } else if sz32 == 0 {
            // Per ISO 14496-12 §4.2 & Symphonia atoms/mod.rs:318 (data_len = 0 -> u64 underflow on nested atoms):
            // only allow size==0 at top level for trailing data/padding atoms.
            if depth != 0 || !matches!(btype, b"mdat" | b"free" | b"skip") {
                return false;
            }
            (8usize, (end - pos) as u64)
        } else {
            (8usize, sz32)
        };
        if box_size < hdr_len as u64 || box_size > (end - pos) as u64 {
            return false;
        }
        let payload_start = pos + hdr_len;
        let box_end = pos + box_size as usize;
        let rem = box_end - payload_start;

        if parent == Mp4Parent::Stsd {
            // AudioSampleEntry inside `stsd`: version at +8..+10 determines header size (v0=28, v1=44, v2=64)
            if matches!(
                btype,
                b"mp4a"
                    | b"alac"
                    | b"lpcm"
                    | b"sowt"
                    | b"twos"
                    | b"fl32"
                    | b"fl64"
                    | b"in24"
                    | b"in32"
                    | b"raw "
                    | b"ulaw"
                    | b"alaw"
                    | b".mp3"
                    | b"fLaC"
                    | b"Opus"
                    | b"ac-3"
                    | b"ec-3"
                    | b"wave"
            ) {
                if rem < 28 {
                    return false;
                }
                let ver = u16::from_be_bytes([buf[payload_start + 8], buf[payload_start + 9]]);
                // Symphonia stsd.rs:199 hits unreachable!() for lpcm with version != 2
                if btype == b"lpcm" && ver != 2 {
                    return false;
                }
                let entry_hdr = match ver {
                    0 => 28usize,
                    1 => 44usize,
                    2 => 64usize,
                    _ => return false,
                };
                if rem < entry_hdr {
                    return false;
                }
                if ver == 2 {
                    // Symphonia stsd.rs:316-415 v2 AudioSampleEntry layout:
                    // +32..+40 sample_rate (f64), +40..+44 num_channels (u32), +60..+64 lpcm_frames_per_packet (u32)
                    let num_ch = u32::from_be_bytes([
                        buf[payload_start + 40],
                        buf[payload_start + 41],
                        buf[payload_start + 42],
                        buf[payload_start + 43],
                    ]);
                    let fpp = u32::from_be_bytes([
                        buf[payload_start + 60],
                        buf[payload_start + 61],
                        buf[payload_start + 62],
                        buf[payload_start + 63],
                    ]);
                    if fpp > 1_048_576
                        || (fpp as u64).saturating_mul((num_ch.max(1)) as u64) > 4_194_304
                    {
                        return false;
                    }
                }
                if rem > entry_hdr
                    && !validate_mp4_boxes(
                        buf,
                        payload_start + entry_hdr,
                        box_end,
                        depth + 1,
                        Mp4Parent::Other,
                        limits,
                    )
                {
                    return false;
                }
            }
            pos = box_end;
            continue;
        }

        match btype {
            b"moov" => {
                if !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Moov, limits) {
                    return false;
                }
            }
            b"trak" => {
                limits.trak_count += 1;
                if limits.trak_count > MAX_TRAKS {
                    return false;
                }
                if !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Other, limits) {
                    return false;
                }
            }
            b"traf" => {
                let prev_traf_samples = limits.traf_trun_samples;
                limits.traf_trun_samples = 0;
                let ok = validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Other, limits);
                limits.traf_trun_samples = prev_traf_samples;
                if !ok {
                    return false;
                }
            }
            b"mvex" | b"mdia" | b"minf" | b"stbl" | b"edts" | b"moof" | b"sinf" | b"schi" | b"wave" => {
                if !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Other, limits) {
                    return false;
                }
            }
            b"udta" => {
                // Symphonia only parses moov->udta (TrakAtom ignores trak->udta, which may hold non-FullBox QuickTime meta)
                if parent == Mp4Parent::Moov
                    && !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Udta, limits)
                {
                    return false;
                }
            }
            b"meta" => {
                // Symphonia only parses `meta` at Root or directly inside `udta` (as an ISO FullBox);
                // Apple QuickTime / iOS Voice Memos `moov->meta` is non-FullBox and ignored by Symphonia.
                if matches!(parent, Mp4Parent::Root | Mp4Parent::Udta) {
                    if rem < 4 {
                        return false;
                    }
                    if !validate_mp4_boxes(buf, payload_start + 4, box_end, depth + 1, Mp4Parent::Other, limits) {
                        return false;
                    }
                }
            }
            b"ilst" => {
                // `ilst` contains item boxes, each containing `data` / `mean` / `name` atoms
                let mut ip = payload_start;
                while ip + 8 <= box_end {
                    if limits.box_budget == 0 {
                        return false;
                    }
                    limits.box_budget -= 1;
                    let isz = u32::from_be_bytes([buf[ip], buf[ip + 1], buf[ip + 2], buf[ip + 3]]) as usize;
                    if isz < 8 || isz > box_end - ip {
                        return false;
                    }
                    if !validate_mp4_boxes(buf, ip + 8, ip + isz, depth + 1, Mp4Parent::Other, limits) {
                        return false;
                    }
                    ip += isz;
                }
                if ip != box_end {
                    return false;
                }
            }
            b"data" => {
                if rem < 8 {
                    return false;
                }
            }
            b"mean" | b"name" => {
                if rem < 4 {
                    return false;
                }
            }
            b"hdlr" => {
                if rem < 24 {
                    return false;
                }
            }
            b"mdhd" => {
                // Prevent Symphonia TimeBase::new(1, 0) panic when timescale == 0
                if rem < 1 {
                    return false;
                }
                let ver = buf[payload_start];
                let ts = if ver == 0 {
                    if rem < 24 {
                        return false;
                    }
                    u32::from_be_bytes([
                        buf[payload_start + 12],
                        buf[payload_start + 13],
                        buf[payload_start + 14],
                        buf[payload_start + 15],
                    ])
                } else if ver == 1 {
                    if rem < 36 {
                        return false;
                    }
                    u32::from_be_bytes([
                        buf[payload_start + 20],
                        buf[payload_start + 21],
                        buf[payload_start + 22],
                        buf[payload_start + 23],
                    ])
                } else {
                    return false;
                };
                if ts == 0 {
                    return false;
                }
            }
            b"esds" => {
                if !validate_mp4_esds(buf, payload_start, box_end) {
                    return false;
                }
            }
            b"alac" => {
                // Child ALAC magic cookie box: 4-byte fullbox + 24-byte ALACSpecificConfig (rem == 28 or 52)
                if rem != 28 && rem != 52 {
                    return false;
                }
                let flen = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]);
                if flen == 0 || flen > 65536 {
                    return false;
                }
            }
            b"stsd" => {
                // Symphonia StsdAtom::read does not scope to stsd's length and immediately reads n_entries >= 1;
                // require at least one 8-byte sample entry child inside stsd so it cannot overread into stbl siblings.
                if rem < 16 {
                    return false;
                }
                let count = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]);
                if count == 0 || count > 64 {
                    return false;
                }
                if !validate_mp4_boxes(buf, payload_start + 8, box_end, depth + 1, Mp4Parent::Stsd, limits) {
                    return false;
                }
            }
            b"stsz" => {
                if rem < 12 {
                    return false;
                }
                let sample_size = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]);
                let sample_count = u32::from_be_bytes([
                    buf[payload_start + 8],
                    buf[payload_start + 9],
                    buf[payload_start + 10],
                    buf[payload_start + 11],
                ]) as u64;
                if sample_size == 0 {
                    if sample_count.saturating_mul(4) > (rem - 12) as u64 {
                        return false;
                    }
                    let mut p = payload_start + 12;
                    for _ in 0..sample_count {
                        let ssz = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                        if ssz > max_pkt {
                            return false;
                        }
                        p += 4;
                    }
                } else if sample_size > max_pkt {
                    return false;
                }
            }
            b"tfhd" => {
                if rem < 8 {
                    return false;
                }
                let flags = ((buf[payload_start + 1] as u32) << 16)
                    | ((buf[payload_start + 2] as u32) << 8)
                    | (buf[payload_start + 3] as u32);
                let mut off = payload_start + 8;
                if (flags & 0x000001) != 0 {
                    off += 8;
                }
                if (flags & 0x000002) != 0 {
                    off += 4;
                }
                if (flags & 0x000008) != 0 {
                    off += 4;
                }
                if (flags & 0x000010) != 0 {
                    if off + 4 > box_end {
                        return false;
                    }
                    let dsz = u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
                    if dsz > max_pkt {
                        return false;
                    }
                }
            }
            b"elst" => {
                // Guard Symphonia ElstAtom::read against unscoped entry_count overread / allocation spike
                if rem < 8 {
                    return false;
                }
                let ver = buf[payload_start];
                if ver > 1 {
                    return false;
                }
                let entry_sz: u64 = if ver == 1 { 20 } else { 12 };
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt > MAX_ELST_ENTRIES as u64 || cnt.saturating_mul(entry_sz) > (rem - 8) as u64 {
                    return false;
                }
            }
            b"trex" => {
                limits.trex_count += 1;
                if limits.trex_count > MAX_TREX || rem < 24 {
                    return false;
                }
                let dsz = u32::from_be_bytes([
                    buf[payload_start + 16],
                    buf[payload_start + 17],
                    buf[payload_start + 18],
                    buf[payload_start + 19],
                ]);
                if dsz > max_pkt {
                    return false;
                }
            }
            b"trun" => {
                if rem < 8 {
                    return false;
                }
                let flags = ((buf[payload_start + 1] as u32) << 16)
                    | ((buf[payload_start + 2] as u32) << 8)
                    | (buf[payload_start + 3] as u32);
                let sample_count = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                let has_dur = (flags & 0x000100) != 0;
                // Guard Symphonia TrunAtom::sample_timing O(N^2) duration sum, stride==0 amplification,
                // and TrafAtom::read `total_sample_count += trun.sample_count` u32 overflow.
                if (has_dur && sample_count > MAX_TRUN_HAS_DUR)
                    || sample_count > MAX_TRUN_PER_TRAF as u64
                {
                    return false;
                }
                limits.traf_trun_samples = limits.traf_trun_samples.saturating_add(sample_count as u32);
                limits.total_trun_samples = limits.total_trun_samples.saturating_add(sample_count);
                if limits.traf_trun_samples > MAX_TRUN_PER_TRAF
                    || limits.total_trun_samples > MAX_TRUN_TOTAL
                {
                    return false;
                }
                let mut off = payload_start + 8;
                if (flags & 0x000001) != 0 {
                    off += 4;
                }
                let fsf_off = off;
                let has_fsf = (flags & 0x000004) != 0;
                if has_fsf {
                    off += 4;
                }
                if off > box_end {
                    return false;
                }
                let has_sz = (flags & 0x000200) != 0;
                let has_fl = (flags & 0x000400) != 0;
                let has_cto = (flags & 0x000800) != 0;
                // Guard against Symphonia trun.rs:55-114 OOB indexing into empty sample_duration/sample_size
                if has_fsf && sample_count > 0 {
                    let fsf = u32::from_be_bytes([
                        buf[fsf_off],
                        buf[fsf_off + 1],
                        buf[fsf_off + 2],
                        buf[fsf_off + 3],
                    ]);
                    if (!has_dur && (fsf & 0x000004) != 0) || (!has_sz && (fsf & 0x000200) != 0) {
                        return false;
                    }
                }
                let stride = (has_dur as u64 + has_sz as u64 + has_fl as u64 + has_cto as u64) * 4;
                if sample_count.saturating_mul(stride) > (box_end - off) as u64 {
                    return false;
                }
                if has_sz {
                    let sz_off = if has_dur { 4 } else { 0 };
                    let mut p = off;
                    for _ in 0..sample_count {
                        let ssz = u32::from_be_bytes([
                            buf[p + sz_off],
                            buf[p + sz_off + 1],
                            buf[p + sz_off + 2],
                            buf[p + sz_off + 3],
                        ]);
                        if ssz > max_pkt {
                            return false;
                        }
                        p += stride as usize;
                    }
                }
            }
            b"stco" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(4) > (rem - 8) as u64 {
                    return false;
                }
            }
            b"co64" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(8) > (rem - 8) as u64 {
                    return false;
                }
            }
            b"stsc" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(12) > (rem - 8) as u64 {
                    return false;
                }
                // Guard against Symphonia stsc.rs:75 `first_chunk - 1` underflow and
                // stsc.rs:84-96 unchecked u32 `first_sample` accumulation overflow.
                let mut p = payload_start + 8;
                let mut prev_first_chunk: Option<u32> = None;
                let mut prev_spc: u32 = 0;
                let mut first_sample: u32 = 0;
                for _ in 0..cnt {
                    let first_chunk =
                        u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                    let spc =
                        u32::from_be_bytes([buf[p + 4], buf[p + 5], buf[p + 6], buf[p + 7]]);
                    if first_chunk == 0 || spc == 0 {
                        return false;
                    }
                    if let Some(pfc) = prev_first_chunk {
                        let Some(delta_chunks) = first_chunk.checked_sub(pfc) else {
                            return false;
                        };
                        let Some(delta_samples) = delta_chunks.checked_mul(prev_spc) else {
                            return false;
                        };
                        let Some(next_first) = first_sample.checked_add(delta_samples) else {
                            return false;
                        };
                        first_sample = next_first;
                    }
                    prev_first_chunk = Some(first_chunk);
                    prev_spc = spc;
                    p += 12;
                }
            }
            b"stts" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                // Cap stts entry counts to prevent O(N^2) SttsAtom::find_timing_for_sample CPU DoS
                if cnt > MAX_STTS_PER_BOX as u64 || cnt.saturating_mul(8) > (rem - 8) as u64 {
                    return false;
                }
                limits.total_stts_entries = limits.total_stts_entries.saturating_add(cnt as usize);
                if limits.total_stts_entries > MAX_STTS_TOTAL {
                    return false;
                }
                // Guard against Symphonia stts.rs:42/98 u32 total_samples & u64 total_duration overflow
                let mut p = payload_start + 8;
                let mut total_samples: u32 = 0;
                let mut total_dur: u64 = 0;
                for _ in 0..cnt {
                    let sc = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                    let sd = u32::from_be_bytes([buf[p + 4], buf[p + 5], buf[p + 6], buf[p + 7]]);
                    let Some(ns) = total_samples.checked_add(sc) else {
                        return false;
                    };
                    let Some(nd) = total_dur.checked_add(u64::from(sc) * u64::from(sd)) else {
                        return false;
                    };
                    total_samples = ns;
                    total_dur = nd;
                    p += 8;
                }
            }
            _ => {}
        }
        pos = box_end;
    }
    // Reject 1..=7 trailing bytes inside nested container boxes (Symphonia AtomIterator overreads sibling atoms);
    // at root (depth == 0), safely allow 1..=7 trailing zero-padding bytes and report the truncated end offset.
    if pos == end
        || (depth == 0 && end.saturating_sub(pos) <= 7 && buf[pos..end].iter().all(|&b| b == 0))
    {
        if let Some(ore) = out_root_end {
            *ore = pos;
        }
        true
    } else {
        false
    }
}
