//! Overflow-safe mono 16-bit WAV and fast 24-bit RGB / 32-bit RGBA PNG binary encoders.

#[cfg(feature = "png-export")]
use std::io::Cursor;

/// Encode mono 16-bit little-endian PCM samples into a canonical RIFF/WAVE file in memory.
pub fn encode_wav_pcm16_mem(pcm: &[i16], sr: u32) -> Option<Vec<u8>> {
    if pcm.is_empty() || sr == 0 {
        return None;
    }
    let max_samples = ((0x7FFF_FFFFu32 - 44) / 2) as usize;
    if pcm.len() > max_samples {
        return None;
    }
    let data_bytes = (pcm.len() * 2) as u32;
    let total_len = 44usize + data_bytes as usize;
    let mut buf = Vec::with_capacity(total_len);
    let byte_rate = ((sr as u64) * 2).min(u32::MAX as u64) as u32;

    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36u32 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&sr.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes()); // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits/sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in pcm {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    Some(buf)
}

/// Encode packed `0xAARRGGBB` pixels into an opaque 24-bit RGB PNG.
#[cfg(feature = "png-export")]
pub fn encode_png_bgra_mem(bgra: &[u32], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let expected = (width as usize).checked_mul(height as usize)?;
    if bgra.len() < expected {
        return None;
    }
    let mut rgb = Vec::with_capacity(expected.checked_mul(3)?);
    for &p in &bgra[..expected] {
        rgb.push(((p >> 16) & 0xFF) as u8);
        rgb.push(((p >> 8) & 0xFF) as u8);
        rgb.push((p & 0xFF) as u8);
    }
    encode_png_rgb_mem(&rgb, width, height)
}

/// Encode tightly packed straight RGBA8 pixels into a true 32-bit RGBA PNG (preserving alpha transparency).
#[cfg(feature = "png-export")]
pub fn encode_png_rgba_mem(rgba: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let expected_bytes = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if rgba.len() < expected_bytes {
        return None;
    }
    let mut out = Vec::with_capacity(expected_bytes / 4 + 4096);
    {
        let mut enc = png::Encoder::new(Cursor::new(&mut out), width, height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        enc.set_filter(png::Filter::Sub);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(&rgba[..expected_bytes]).ok()?;
        writer.finish().ok()?;
    }
    Some(out)
}

/// Unpremultiply `tiny_skia::Pixmap` premultiplied RGBA8 pixels and encode a true 32-bit RGBA PNG
/// (zero dark halos on anti-aliased transparent corners).
#[cfg(feature = "png-export")]
pub fn encode_png_premul_rgba_mem(premul: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let expected_bytes = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if premul.len() < expected_bytes {
        return None;
    }
    let mut straight = Vec::with_capacity(expected_bytes);
    for px in premul[..expected_bytes].as_chunks::<4>().0 {
        let a = px[3];
        if a == 0 {
            straight.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            straight.extend_from_slice(px);
        } else {
            let af = a as u16;
            let unpremul = |c: u8| -> u8 {
                (((c as u16) * 255 + af / 2) / af).min(255) as u8
            };
            straight.push(unpremul(px[0]));
            straight.push(unpremul(px[1]));
            straight.push(unpremul(px[2]));
            straight.push(a);
        }
    }
    encode_png_rgba_mem(&straight, width, height)
}

/// Strip alpha from opaque RGBA8 pixels (e.g. report cards & screenshots) and encode a compact 24-bit RGB PNG.
#[cfg(feature = "png-export")]
pub fn encode_png_opaque_rgba_mem(rgba: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let expected = (width as usize).checked_mul(height as usize)?;
    let expected_bytes = expected.checked_mul(4)?;
    if rgba.len() < expected_bytes {
        return None;
    }
    let mut rgb = Vec::with_capacity(expected.checked_mul(3)?);
    for px in rgba[..expected_bytes].as_chunks::<4>().0 {
        rgb.push(px[0]);
        rgb.push(px[1]);
        rgb.push(px[2]);
    }
    encode_png_rgb_mem(&rgb, width, height)
}

/// Encode tightly packed RGB8 pixels into a 24-bit truecolor PNG.
#[cfg(feature = "png-export")]
pub fn encode_png_rgb_mem(rgb: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let expected_bytes = (width as usize).checked_mul(height as usize)?.checked_mul(3)?;
    if rgb.len() < expected_bytes {
        return None;
    }
    let mut out = Vec::with_capacity(expected_bytes / 4 + 4096);
    {
        let mut enc = png::Encoder::new(Cursor::new(&mut out), width, height);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        enc.set_filter(png::Filter::Sub);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(&rgb[..expected_bytes]).ok()?;
        writer.finish().ok()?;
    }
    Some(out)
}
