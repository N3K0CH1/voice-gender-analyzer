//! Defensive OGG page CRC, FLAC metadata/picture, and Vorbis comment/setup codebook pre-validators.

use std::collections::HashMap;
use symphonia::core::checksum::Crc32;
use symphonia::core::io::Monitor;

use crate::decoders::wav::rd_u32le;

fn decode_base64_bounded(src: &[u8], max_out: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((src.len() * 3 / 4).min(max_out));
    let mut acc = 0u32;
    let mut bits = 0u32;
    for &b in src {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if out.len() >= max_out {
                return None;
            }
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

pub(super) fn validate_flac_picture_body(body: &[u8]) -> bool {
    let mut p = 0usize;
    // picture_type (4) + mime_len (4)
    if body.len() < 8 {
        return false;
    }
    p += 4;
    let mime_len = u32::from_be_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if mime_len > body.len().saturating_sub(p) {
        return false;
    }
    p += mime_len;
    if p + 4 > body.len() {
        return false;
    }
    let desc_len = u32::from_be_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if desc_len > body.len().saturating_sub(p) {
        return false;
    }
    p += desc_len;
    // width(4) + height(4) + depth(4) + colors(4) + data_len(4) = 20 bytes
    if p + 20 > body.len() {
        return false;
    }
    p += 16;
    let data_len = u32::from_be_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    data_len <= body.len().saturating_sub(p)
}

pub(super) fn validate_vorbis_comment_body(body: &[u8]) -> bool {
    let mut p = 0usize;
    if body.len() < 8 {
        return false;
    }
    let vlen = u32::from_le_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if vlen > body.len().saturating_sub(p) {
        return false;
    }
    p += vlen;
    if p + 4 > body.len() {
        return false;
    }
    let n_c = u32::from_le_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if n_c > 4096 {
        return false;
    }
    for _ in 0..n_c {
        if p + 4 > body.len() {
            return false;
        }
        let clen = u32::from_le_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
        p += 4;
        if clen > body.len().saturating_sub(p) {
            return false;
        }
        let comment = &body[p..p + clen];
        // Match Symphonia vorbis.rs:146 Unicode case-folding (blocks U+212A Kelvin sign bypass)
        let tag = String::from_utf8_lossy(comment);
        if let Some((key, val)) = tag.split_once('=') {
            if key.to_lowercase() == "metadata_block_picture" {
                let Some(pic_bytes) = decode_base64_bounded(val.as_bytes(), 512 * 1024) else {
                    return false;
                };
                if !validate_flac_picture_body(&pic_bytes) {
                    return false;
                }
            }
        }
        p += clen;
    }
    true
}

pub(super) fn validate_vorbis_comment_packet(pkt: &[u8]) -> bool {
    if pkt.len() < 15 || &pkt[0..7] != b"\x03vorbis" {
        return false;
    }
    validate_vorbis_comment_body(&pkt[7..])
}

struct LsbBitReader<'a> {
    buf: &'a [u8],
    bit_pos: usize,
}

impl<'a> LsbBitReader<'a> {
    fn new(buf: &'a [u8], byte_offset: usize) -> Self {
        Self {
            buf,
            bit_pos: byte_offset * 8,
        }
    }
    fn bits_left(&self) -> usize {
        (self.buf.len() * 8).saturating_sub(self.bit_pos)
    }
    fn read_bits(&mut self, n: u32) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        if n > 32 || (n as usize) > self.bits_left() {
            return None;
        }
        let mut val = 0u32;
        for i in 0..n {
            let bp = self.bit_pos + (i as usize);
            let bit = ((self.buf[bp >> 3] >> (bp & 7)) & 1) as u32;
            val |= bit << i;
        }
        self.bit_pos += n as usize;
        Some(val)
    }
    fn skip_bits(&mut self, n: u64) -> bool {
        if n > self.bits_left() as u64 {
            return false;
        }
        self.bit_pos += n as usize;
        true
    }
}

fn vorbis_ilog(v: u32) -> u32 {
    if v == 0 {
        0
    } else {
        32 - v.leading_zeros()
    }
}

/// Validate the 30-byte Vorbis identification header (Vorbis I §4.2.2) and return
/// `(channels, blocksize_0_exp, blocksize_1_exp)`.
pub(super) fn parse_vorbis_ident_info(pkt: &[u8]) -> Option<(u8, u8, u8)> {
    if pkt.len() != 30 || !pkt.starts_with(b"\x01vorbis") {
        return None;
    }
    if rd_u32le(&pkt[7..11]) != 0 {
        return None;
    }
    let ch = pkt[11];
    let sr = rd_u32le(&pkt[12..16]);
    let bs0 = pkt[28] & 0x0F;
    let bs1 = (pkt[28] >> 4) & 0x0F;
    if ch == 0 || ch > 32 || sr == 0 || bs0 < 6 || bs0 > bs1 || bs1 > 13 || pkt[29] != 1 {
        return None;
    }
    Some((ch, bs0, bs1))
}

pub(super) fn validate_vorbis_setup_packet(pkt: &[u8], n_ch: u8, bs0_exp: u8, bs1_exp: u8) -> bool {
    if pkt.len() < 10 || &pkt[0..7] != b"\x05vorbis" {
        return false;
    }
    let mut br = LsbBitReader::new(pkt, 7);
    let Some(cb_count_m1) = br.read_bits(8) else {
        return false;
    };
    let cb_count = cb_count_m1 + 1;
    if cb_count > 128 {
        return false;
    }
    let mut cb_dims = Vec::with_capacity(cb_count as usize);
    let mut cb_entries = Vec::with_capacity(cb_count as usize);
    let mut cb_used = Vec::with_capacity(cb_count as usize);
    let mut total_entries = 0u64;
    let mut total_vq_elems = 0u64;
    for _ in 0..cb_count {
        let Some(sync) = br.read_bits(24) else {
            return false;
        };
        if sync != 0x564342 {
            return false;
        }
        let Some(dims) = br.read_bits(16) else {
            return false;
        };
        let Some(entries) = br.read_bits(24) else {
            return false;
        };
        let dims = dims as u16;
        cb_dims.push(dims);
        cb_entries.push(entries);
        // Reject entries == 0 (empty Codebook.table panics in BitReaderRtl::read_codebook) and cap
        // per-codebook & cumulative allocations to prevent Symphonia codebook.rs OOM amplification.
        total_entries = total_entries.saturating_add(entries as u64);
        if entries == 0
            || entries > 65_536
            || total_entries > 131_072
            || (entries as u64).saturating_mul(dims as u64) > 262_144
        {
            return false;
        }
        let Some(ordered) = br.read_bits(1) else {
            return false;
        };
        // Track Kraft sum to reject overspecified Huffman trees (guards synthesize_codewords
        // next_codeword[0 - 1] underflow/OOB panic when len == 32 on a saturated tree).
        let mut kraft: u64 = 0;
        let mut used_entries: u32 = 0;
        if ordered == 0 {
            let Some(sparse) = br.read_bits(1) else {
                return false;
            };
            if sparse != 0 {
                for _ in 0..entries {
                    let Some(used) = br.read_bits(1) else {
                        return false;
                    };
                    if used != 0 {
                        let Some(len_m1) = br.read_bits(5) else {
                            return false;
                        };
                        let len = len_m1 + 1;
                        used_entries = used_entries.saturating_add(1);
                        kraft = kraft.saturating_add(1u64 << (32 - len));
                        if kraft > (1u64 << 32) {
                            return false;
                        }
                    }
                }
            } else {
                for _ in 0..entries {
                    let Some(len_m1) = br.read_bits(5) else {
                        return false;
                    };
                    let len = len_m1 + 1;
                    used_entries = used_entries.saturating_add(1);
                    kraft = kraft.saturating_add(1u64 << (32 - len));
                    if kraft > (1u64 << 32) {
                        return false;
                    }
                }
            }
        } else {
            let Some(cur_len_m1) = br.read_bits(5) else {
                return false;
            };
            let mut cur_len = cur_len_m1 + 1;
            let mut cur_entry = 0u32;
            let mut guard = 0u32;
            while cur_entry < entries {
                guard += 1;
                if guard > 64 {
                    return false;
                }
                let nb = vorbis_ilog(entries - cur_entry);
                let Some(num) = br.read_bits(nb) else {
                    return false;
                };
                if (num > 0 && cur_len > 32) || cur_len > 33 {
                    return false;
                }
                if num > 0 {
                    used_entries = used_entries.saturating_add(num);
                    kraft = kraft.saturating_add((num as u64).saturating_mul(1u64 << (32 - cur_len)));
                    if kraft > (1u64 << 32) {
                        return false;
                    }
                }
                cur_entry = cur_entry.saturating_add(num);
                if cur_entry > entries {
                    return false;
                }
                cur_len += 1;
            }
        }
        cb_used.push(used_entries);
        let Some(lookup_type) = br.read_bits(4) else {
            return false;
        };
        match lookup_type {
            0 => {}
            1 | 2 => {
                total_vq_elems =
                    total_vq_elems.saturating_add((entries as u64).saturating_mul(dims as u64));
                if total_vq_elems > 524_288 {
                    return false;
                }
                if !br.skip_bits(64) {
                    return false;
                }
                let Some(vb_m1) = br.read_bits(4) else {
                    return false;
                };
                let val_bits = (vb_m1 + 1) as u64;
                if !br.skip_bits(1) {
                    return false;
                }
                let lv = if lookup_type == 1 {
                    if dims == 0 {
                        return false;
                    }
                    // Validate Symphonia codebook.rs:43-46 exact f32 powf & checked u32::pow assertions
                    let sv = (entries as f32).powf(1.0f32 / f32::from(dims)).floor() as u32;
                    let ok_lo = sv.checked_pow(u32::from(dims)).is_some_and(|p| p <= entries);
                    let ok_hi = sv
                        .checked_add(1)
                        .and_then(|v| v.checked_pow(u32::from(dims)))
                        .is_some_and(|p| p > entries);
                    if !ok_lo || !ok_hi {
                        return false;
                    }
                    sv as u64
                } else {
                    // Symphonia codebook.rs:97 panics on chunks_exact_mut(0) when dims == 0
                    if dims == 0 {
                        return false;
                    }
                    (entries as u64).saturating_mul(dims as u64)
                };
                if lv > 262_144 || !br.skip_bits(lv.saturating_mul(val_bits)) {
                    return false;
                }
            }
            _ => return false,
        }
    }

    // Time-domain transforms (placeholders: count + 1, each 16 bits == 0)
    let Some(tdt_m1) = br.read_bits(6) else {
        return false;
    };
    for _ in 0..=tdt_m1 {
        if br.read_bits(16) != Some(0) {
            return false;
        }
    }

    // Floors (types 0 and 1)
    let Some(floor_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    let mut floor_max_x: Vec<Option<u32>> = Vec::with_capacity((floor_cnt_m1 + 1) as usize);
    for _ in 0..=floor_cnt_m1 {
        let Some(ft) = br.read_bits(16) else {
            return false;
        };
        match ft {
            0 => {
                // Parse order(8), rate(16), bark_map_size(16), amp_bits(6), amp_off(8) explicitly
                // so zero rate / bark_map_size cannot divide by zero in Symphonia Floor0::synthesis.
                let Some(_order) = br.read_bits(8) else {
                    return false;
                };
                let Some(rate) = br.read_bits(16) else {
                    return false;
                };
                let Some(bark_map_size) = br.read_bits(16) else {
                    return false;
                };
                if rate == 0 || bark_map_size == 0 || !br.skip_bits(14) {
                    return false;
                }
                let Some(nb_m1) = br.read_bits(4) else {
                    return false;
                };
                // Symphonia floor0 reads ilog(floor0_number_of_books) bits and indexes [u8; 16] without bounds check;
                // nb_m1 == 15 -> floor0_number_of_books == 16 -> ilog(16) == 5 bits (0..=31) -> OOB panic.
                // Also unused slots in floor0_book_list default to 0, so codebooks[0] must be populated.
                if nb_m1 >= 15 || cb_count == 0 || cb_used[0] == 0 {
                    return false;
                }
                for _ in 0..=nb_m1 {
                    let Some(bk) = br.read_bits(8) else {
                        return false;
                    };
                    if bk >= cb_count || cb_used[bk as usize] == 0 {
                        return false;
                    }
                }
                floor_max_x.push(None);
            }
            1 => {
                let Some(parts) = br.read_bits(5) else {
                    return false;
                };
                let parts = parts as usize;
                let mut part_cls = [0u8; 32];
                let mut cls_dims = [0u8; 16];
                let mut sub_books: Vec<usize> = Vec::new();
                if parts > 0 {
                    let mut max_cls = 0u8;
                    for slot in part_cls.iter_mut().take(parts) {
                        let Some(c) = br.read_bits(4) else {
                            return false;
                        };
                        *slot = c as u8;
                        max_cls = max_cls.max(*slot);
                    }
                    let num_cls = (max_cls as usize) + 1;
                    for cd in cls_dims.iter_mut().take(num_cls) {
                        let Some(dm1) = br.read_bits(3) else {
                            return false;
                        };
                        let Some(sub_bits) = br.read_bits(2) else {
                            return false;
                        };
                        *cd = (dm1 + 1) as u8;
                        if sub_bits != 0 {
                            let Some(mb) = br.read_bits(8) else {
                                return false;
                            };
                            if mb >= cb_count || cb_used[mb as usize] == 0 {
                                return false;
                            }
                        }
                        let n_sub = 1usize << sub_bits;
                        for _ in 0..n_sub {
                            let Some(sb) = br.read_bits(8) else {
                                return false;
                            };
                            if sb > 0 {
                                let sb_idx = (sb - 1) as usize;
                                if sb_idx >= cb_count as usize || cb_used[sb_idx] == 0 {
                                    return false;
                                }
                                sub_books.push(sb_idx);
                            }
                        }
                    }
                }
                let Some(mult_m1) = br.read_bits(2) else {
                    return false;
                };
                // Symphonia floor.rs:647 reads 7-bit floor_y (0..=127) without checking < 86 for mult==3
                // (mult_m1==2), indexing FLOOR1_INVERSE_DB_TABLE[y] out of bounds; also enforce
                // subclass codebook entry counts <= range so synthesis_step1 stays within [0, 255].
                if mult_m1 == 2 {
                    return false;
                }
                let range: u32 = [256, 128, 86, 64][mult_m1 as usize];
                if sub_books.iter().any(|&sb_idx| cb_entries[sb_idx] > range) {
                    return false;
                }
                let Some(rangebits) = br.read_bits(4) else {
                    return false;
                };
                // Reject duplicate or zero Floor1 x-list entries (Vorbis I §7.2.2) so Symphonia's
                // render_line() cannot divide by zero when x == 0 repeats the implicit x_list[0] = 0.
                let mut x_vals = [0u32; 65];
                x_vals[0] = 0;
                x_vals[1] = 1u32 << rangebits;
                let mut x_len = 2usize;
                for &c_idx in part_cls.iter().take(parts) {
                    let d = cls_dims[c_idx as usize] as usize;
                    if x_len + d > 65 {
                        return false;
                    }
                    for _ in 0..d {
                        let Some(xv) = br.read_bits(rangebits) else {
                            return false;
                        };
                        if xv == 0 || x_vals[..x_len].contains(&xv) {
                            return false;
                        }
                        x_vals[x_len] = xv;
                        x_len += 1;
                    }
                }
                let max_x = x_vals[2..x_len].iter().copied().max().unwrap_or(0);
                floor_max_x.push(Some(max_x));
            }
            _ => return false,
        }
    }

    // Residues (types 0..=2): verify classbook & VQ books are non-empty and dims > 0
    let Some(res_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    let mut res_types: Vec<u16> = Vec::with_capacity((res_cnt_m1 + 1) as usize);
    for _ in 0..=res_cnt_m1 {
        let Some(rt) = br.read_bits(16) else {
            return false;
        };
        if rt > 2 {
            return false;
        }
        res_types.push(rt as u16);
        let Some(r_begin) = br.read_bits(24) else {
            return false;
        };
        let Some(r_end) = br.read_bits(24) else {
            return false;
        };
        if r_end < r_begin {
            return false;
        }
        if !br.skip_bits(24) {
            return false;
        }
        let Some(cls_m1) = br.read_bits(6) else {
            return false;
        };
        let Some(classbook) = br.read_bits(8) else {
            return false;
        };
        if classbook >= cb_count
            || cb_dims[classbook as usize] == 0
            || cb_used[classbook as usize] == 0
        {
            return false;
        }
        let n_cls = (cls_m1 + 1) as usize;
        let mut used_masks = Vec::with_capacity(n_cls);
        for _ in 0..n_cls {
            let Some(lo) = br.read_bits(3) else {
                return false;
            };
            let Some(has_hi) = br.read_bits(1) else {
                return false;
            };
            let hi = if has_hi != 0 {
                let Some(h) = br.read_bits(5) else {
                    return false;
                };
                h
            } else {
                0
            };
            used_masks.push((hi << 3) | lo);
        }
        for mask in used_masks {
            for bit in 0..8 {
                if (mask & (1 << bit)) != 0 {
                    let Some(bk) = br.read_bits(8) else {
                        return false;
                    };
                    if bk == 0
                        || bk >= cb_count
                        || cb_dims[bk as usize] == 0
                        || cb_used[bk as usize] == 0
                    {
                        return false;
                    }
                }
            }
        }
    }

    // Mappings (Vorbis I §4.2.4, type 0): guard Symphonia residue.rs:155 deinterleave_2 bug
    // (Type-2 residue on exactly 2 channels with ch0 > 0 panics OOB or silently corrupts ch3)
    let Some(map_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    let mut map_floors: Vec<Vec<usize>> = Vec::with_capacity((map_cnt_m1 + 1) as usize);
    for _ in 0..=map_cnt_m1 {
        let Some(mt) = br.read_bits(16) else {
            return false;
        };
        if mt != 0 {
            return false;
        }
        let Some(has_submaps) = br.read_bits(1) else {
            return false;
        };
        let submaps = if has_submaps != 0 {
            let Some(sm_m1) = br.read_bits(4) else {
                return false;
            };
            (sm_m1 + 1) as usize
        } else {
            1
        };
        let Some(has_polar) = br.read_bits(1) else {
            return false;
        };
        if has_polar != 0 {
            let Some(cs_m1) = br.read_bits(8) else {
                return false;
            };
            let ch_bits = vorbis_ilog(u32::from(n_ch).saturating_sub(1));
            for _ in 0..=cs_m1 {
                let Some(mag) = br.read_bits(ch_bits) else {
                    return false;
                };
                let Some(ang) = br.read_bits(ch_bits) else {
                    return false;
                };
                if mag == ang || mag >= u32::from(n_ch) || ang >= u32::from(n_ch) {
                    return false;
                }
            }
        }
        if br.read_bits(2) != Some(0) {
            return false;
        }
        let mut mux = vec![0usize; n_ch as usize];
        if submaps > 1 {
            for m in &mut mux {
                let Some(s) = br.read_bits(4) else {
                    return false;
                };
                if (s as usize) >= submaps {
                    return false;
                }
                *m = s as usize;
            }
        }
        let mut sub_floors = Vec::with_capacity(submaps);
        let mut sub_res = Vec::with_capacity(submaps);
        for _ in 0..submaps {
            if br.read_bits(8).is_none() {
                return false;
            }
            let Some(fl) = br.read_bits(8) else {
                return false;
            };
            let Some(rs) = br.read_bits(8) else {
                return false;
            };
            if (fl as usize) >= floor_max_x.len() || (rs as usize) >= res_types.len() {
                return false;
            }
            sub_floors.push(fl as usize);
            sub_res.push(rs as usize);
        }
        for (s_idx, &r_idx) in sub_res.iter().enumerate() {
            if res_types[r_idx] == 2 {
                let mut ch_cnt = 0usize;
                let mut first_ch = 0usize;
                for (ch_i, &ms) in mux.iter().enumerate() {
                    if ms == s_idx {
                        if ch_cnt == 0 {
                            first_ch = ch_i;
                        }
                        ch_cnt += 1;
                    }
                }
                if ch_cnt == 2 && first_ch > 0 {
                    return false;
                }
            }
        }
        map_floors.push(sub_floors);
    }

    // Modes (Vorbis I §4.2.4): enforce Floor1 x_vals < block half-size n (guards floor.rs:795,802)
    let Some(mode_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    for _ in 0..=mode_cnt_m1 {
        let Some(block_flag) = br.read_bits(1) else {
            return false;
        };
        let Some(win_type) = br.read_bits(16) else {
            return false;
        };
        let Some(xform_type) = br.read_bits(16) else {
            return false;
        };
        let Some(mapping) = br.read_bits(8) else {
            return false;
        };
        let mapping = mapping as usize;
        if win_type != 0 || xform_type != 0 || mapping >= map_floors.len() {
            return false;
        }
        let bs_exp = if block_flag != 0 { bs1_exp } else { bs0_exp };
        let n_half = 1u32 << (bs_exp - 1);
        for &fl in &map_floors[mapping] {
            if let Some(max_x) = floor_max_x[fl] {
                if max_x >= n_half {
                    return false;
                }
            }
        }
    }
    br.read_bits(1) == Some(1)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OggStreamKind {
    Vorbis { stage: u8, n_ch: u8, bs0_exp: u8, bs1_exp: u8 }, // 1=expect comment, 2=expect setup, 3=audio
    Flac { expect_hdrs: bool },
    Opus { expect_tags: bool },
    Other,
}

struct OggStreamState {
    kind: OggStreamKind,
    pkt: Vec<u8>,
    prev_seq: Option<u32>,
    skip_audio_pkt: bool,
}

fn verify_ogg_page_crc(page: &[u8]) -> bool {
    if page.len() < 27 {
        return false;
    }
    let expected = u32::from_le_bytes([page[22], page[23], page[24], page[25]]);
    let mut crc = Crc32::new(0);
    crc.process_buf_bytes(&page[0..22]);
    crc.process_buf_bytes(&[0u8; 4]);
    crc.process_buf_bytes(&page[26..]);
    crc.crc() == expected
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OggStreamCheck {
    Valid(usize),
    UnsupportedCodec,
    Malformed,
}

pub(super) fn validate_ogg_stream(buf: &[u8]) -> OggStreamCheck {
    let mut pos = 0usize;
    let mut streams: HashMap<u32, OggStreamState> = HashMap::new();
    let mut pages = 0usize;
    let mut any_valid_audio_hdr = false;
    let mut any_valid_unsupported_codec = false;
    let mut in_bos_group = true;
    let mut saw_audio_in_chain = false;

    while pos < buf.len() {
        if pos + 27 > buf.len() || &buf[pos..pos + 4] != b"OggS" {
            // Allow benign small trailer (e.g. ID3v1 128B tag or zero padding) ONLY after a complete valid stream
            // and ONLY when no smuggled `OggS` sync pattern appears in the trailer; caller truncates to `pos`.
            let rem = &buf[pos..];
            if (any_valid_audio_hdr || any_valid_unsupported_codec)
                && rem.len() <= 4096
                && !rem.windows(4).any(|w| w == b"OggS")
            {
                break;
            }
            return OggStreamCheck::Malformed;
        }
        pages += 1;
        if pages > 200_000 {
            return OggStreamCheck::Malformed;
        }
        let version = buf[pos + 4];
        let hdr_type = buf[pos + 5];
        if version != 0 || (hdr_type & 0xF8) != 0 {
            return OggStreamCheck::Malformed;
        }
        let is_cont = (hdr_type & 0x01) != 0;
        let is_bos = (hdr_type & 0x02) != 0;
        let serial = u32::from_le_bytes([buf[pos + 14], buf[pos + 15], buf[pos + 16], buf[pos + 17]]);
        let seq = u32::from_le_bytes([buf[pos + 18], buf[pos + 19], buf[pos + 20], buf[pos + 21]]);
        let n_seg = buf[pos + 26] as usize;
        let seg_tbl_end = pos + 27 + n_seg;
        if seg_tbl_end > buf.len() {
            return OggStreamCheck::Malformed;
        }
        let body_len: usize = buf[pos + 27..seg_tbl_end].iter().map(|&b| b as usize).sum();
        let page_end = seg_tbl_end + body_len;
        if page_end > buf.len() {
            return OggStreamCheck::Malformed;
        }
        if !verify_ogg_page_crc(&buf[pos..page_end]) {
            return OggStreamCheck::Malformed;
        }

        if is_bos {
            if is_cont || n_seg == 0 {
                return OggStreamCheck::Malformed;
            }
            let segs = &buf[pos + 27..seg_tbl_end];
            if segs[..n_seg - 1].iter().any(|&s| s != 255) || segs[n_seg - 1] == 255 {
                return OggStreamCheck::Malformed;
            }
            // Mirror OggReader::start_new_physical_stream: a new BOS page after a non-BOS page
            // is ONLY legal as a new chained physical stream AFTER at least one audio packet has
            // completed in the current chain; mid-Loop-2 is_bos smuggling would bypass validation.
            if !in_bos_group {
                if !saw_audio_in_chain {
                    return OggStreamCheck::Malformed;
                }
                if streams.values().any(|prev| {
                    matches!(
                        prev.kind,
                        OggStreamKind::Vorbis { stage: 1 | 2, .. }
                            | OggStreamKind::Flac { expect_hdrs: true }
                            | OggStreamKind::Opus { expect_tags: true }
                    )
                }) {
                    return OggStreamCheck::Malformed;
                }
                streams.clear();
                in_bos_group = true;
                saw_audio_in_chain = false;
            }
            if streams.contains_key(&serial) || streams.len() >= 16 {
                return OggStreamCheck::Malformed;
            }
            let bos_pkt = &buf[seg_tbl_end..page_end];
            let kind = if bos_pkt.starts_with(b"\x01vorbis") {
                let Some((n_ch, bs0_exp, bs1_exp)) = parse_vorbis_ident_info(bos_pkt) else {
                    return OggStreamCheck::Malformed;
                };
                OggStreamKind::Vorbis {
                    stage: 1,
                    n_ch,
                    bs0_exp,
                    bs1_exp,
                }
            } else if bos_pkt.starts_with(b"\x7FFLAC") {
                // Match Symphonia mappings/flac.rs: exact 51-byte BOS header, major version 1, `fLaC`
                if bos_pkt.len() != 51 || bos_pkt[5] != 1 || &bos_pkt[9..13] != b"fLaC" {
                    return OggStreamCheck::Malformed;
                }
                let b0 = bos_pkt[13];
                let b0_len = ((bos_pkt[14] as usize) << 16)
                    | ((bos_pkt[15] as usize) << 8)
                    | (bos_pkt[16] as usize);
                if (b0 & 0x7F) != 0 || b0_len != 34 {
                    return OggStreamCheck::Malformed;
                }
                let is_last = (b0 & 0x80) != 0;
                if is_last {
                    any_valid_audio_hdr = true;
                }
                OggStreamKind::Flac { expect_hdrs: !is_last }
            } else if bos_pkt.starts_with(b"OpusHead")
                && bos_pkt.len() >= 19
                && bos_pkt[8] <= 0x0F
                && bos_pkt[9] > 0
                && ((bos_pkt[18] == 0 && bos_pkt[9] <= 2) || (bos_pkt[18] == 1 && bos_pkt[9] <= 8))
            {
                OggStreamKind::Opus { expect_tags: true }
            } else if bos_pkt.starts_with(b"Speex   ") {
                any_valid_unsupported_codec = true;
                OggStreamKind::Other
            } else {
                OggStreamKind::Other
            };
            streams.insert(
                serial,
                OggStreamState {
                    kind,
                    pkt: Vec::new(),
                    prev_seq: None,
                    skip_audio_pkt: false,
                },
            );
            pos = page_end;
            continue;
        }

        in_bos_group = false;

        if let Some(st) = streams.get_mut(&serial) {
            if st.prev_seq.is_some_and(|p| seq == p) {
                return OggStreamCheck::Malformed;
            }
            let seq_gap = st.prev_seq.is_some_and(|p| seq < p || seq - p > 1);
            if seq_gap || (!is_cont && (!st.pkt.is_empty() || st.skip_audio_pkt)) {
                st.pkt.clear();
                st.skip_audio_pkt = false;
            }
            st.prev_seq = Some(seq);

            let mut drop_orphan_cont = is_cont && st.pkt.is_empty() && !st.skip_audio_pkt;
            let mut cursor = seg_tbl_end;

            for &sl in &buf[pos + 27..seg_tbl_end] {
                let l = sl as usize;
                let seg = &buf[cursor..cursor + l];
                cursor += l;

                if drop_orphan_cont {
                    if sl < 255 {
                        drop_orphan_cont = false;
                    }
                    continue;
                }

                if st.pkt.is_empty() && !st.skip_audio_pkt && !seg.is_empty() {
                    let first = seg[0];
                    match st.kind {
                        OggStreamKind::Vorbis { stage: 3, .. } if (first & 1) == 0 => {
                            st.skip_audio_pkt = true;
                        }
                        OggStreamKind::Flac { expect_hdrs: false } if first == 0xFF => {
                            st.skip_audio_pkt = true;
                        }
                        OggStreamKind::Opus { expect_tags: false } | OggStreamKind::Other => {
                            st.skip_audio_pkt = true;
                        }
                        _ => {}
                    }
                }

                if st.skip_audio_pkt {
                    if sl < 255 {
                        st.skip_audio_pkt = false;
                        if !matches!(st.kind, OggStreamKind::Other) {
                            saw_audio_in_chain = true;
                        }
                    }
                    continue;
                }

                if st.pkt.len() + l > 512 * 1024 {
                    return OggStreamCheck::Malformed;
                }
                st.pkt.extend_from_slice(seg);

                if sl < 255 {
                    match st.kind {
                        OggStreamKind::Vorbis { stage: 1, n_ch, bs0_exp, bs1_exp } => {
                            if !validate_vorbis_comment_packet(&st.pkt) {
                                return OggStreamCheck::Malformed;
                            }
                            st.kind = OggStreamKind::Vorbis { stage: 2, n_ch, bs0_exp, bs1_exp };
                        }
                        OggStreamKind::Vorbis { stage: 2, n_ch, bs0_exp, bs1_exp } => {
                            if !validate_vorbis_setup_packet(&st.pkt, n_ch, bs0_exp, bs1_exp) {
                                return OggStreamCheck::Malformed;
                            }
                            st.kind = OggStreamKind::Vorbis { stage: 3, n_ch, bs0_exp, bs1_exp };
                            any_valid_audio_hdr = true;
                        }
                        OggStreamKind::Vorbis { stage: 3, .. } => {
                            // Vorbis I §4.2 forbids header packets after the setup header; rejecting
                            // repeated \x05vorbis / \x03vorbis packets closes an O(N^2) CPU DoS in
                            // Symphonia's VorbisMapper::map_packet extra_data reallocation loop.
                            if !st.pkt.is_empty() {
                                return OggStreamCheck::Malformed;
                            }
                        }
                        OggStreamKind::Flac { expect_hdrs: true } => {
                            if st.pkt.len() < 4 {
                                return OggStreamCheck::Malformed;
                            }
                            let is_last = (st.pkt[0] & 0x80) != 0;
                            let btype = st.pkt[0] & 0x7F;
                            if btype == 127 {
                                return OggStreamCheck::Malformed;
                            }
                            let blen = ((st.pkt[1] as usize) << 16)
                                | ((st.pkt[2] as usize) << 8)
                                | (st.pkt[3] as usize);
                            if blen > st.pkt.len() - 4 {
                                return OggStreamCheck::Malformed;
                            }
                            let body = &st.pkt[4..4 + blen];
                            if btype == 4 && !validate_vorbis_comment_body(body) {
                                return OggStreamCheck::Malformed;
                            }
                            if btype == 6 && !validate_flac_picture_body(body) {
                                return OggStreamCheck::Malformed;
                            }
                            if is_last {
                                st.kind = OggStreamKind::Flac { expect_hdrs: false };
                                any_valid_audio_hdr = true;
                            }
                        }
                        OggStreamKind::Flac { expect_hdrs: false } => {
                            // Reject post-is_last non-audio metadata packets (unbounded MetadataRevision push)
                            if !st.pkt.is_empty() {
                                return OggStreamCheck::Malformed;
                            }
                        }
                        OggStreamKind::Opus { expect_tags: true } => {
                            if st.pkt.starts_with(b"OpusTags") {
                                if !validate_vorbis_comment_body(&st.pkt[8..]) {
                                    return OggStreamCheck::Malformed;
                                }
                                st.kind = OggStreamKind::Opus { expect_tags: false };
                                any_valid_unsupported_codec = true;
                            } else {
                                return OggStreamCheck::Malformed;
                            }
                        }
                        OggStreamKind::Other
                        | OggStreamKind::Vorbis { .. }
                        | OggStreamKind::Opus { expect_tags: false } => {}
                    }
                    st.pkt.clear();
                }
            }
        }

        pos = page_end;
    }

    for st in streams.values() {
        if matches!(
            st.kind,
            OggStreamKind::Vorbis { stage: 1 | 2, .. }
                | OggStreamKind::Flac { expect_hdrs: true }
                | OggStreamKind::Opus { expect_tags: true }
        ) {
            return OggStreamCheck::Malformed;
        }
    }
    if any_valid_audio_hdr {
        OggStreamCheck::Valid(pos)
    } else if any_valid_unsupported_codec {
        OggStreamCheck::UnsupportedCodec
    } else {
        OggStreamCheck::Malformed
    }
}
