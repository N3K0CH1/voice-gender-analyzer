//! Synthetic deterministic formant-voiced WAV clip generator (~10 ms pure Rust).

use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use vga_core::encode_wav_pcm16_mem;

pub(crate) fn make_synth_wav(
    path: &Path,
    f0: f64,
    fmts: [f64; 4],
    sib_hz: f64,
    tilt: f64,
    dur_s: f64,
) -> Result<(), String> {
    let sr = 44100u32;
    let n = (sr as f64 * dur_s) as usize;
    let bws = [90.0, 120.0, 170.0, 240.0];
    let p_wt = [1.00, 0.78, 0.58, 0.42];
    let mut b0 = [0.0f64; 4];
    let mut a1 = [0.0f64; 4];
    let mut a2 = [0.0f64; 4];
    for k in 0..4 {
        let r = (-PI * bws[k] / sr as f64).exp();
        let w = 2.0 * PI * fmts[k] / sr as f64;
        a1[k] = -2.0 * r * w.cos();
        a2[k] = r * r;
        b0[k] = (1.0 - r) * 2.0 * w.sin();
    }
    let sr_r = (-PI * 1200.0 / sr as f64).exp();
    let sr_w = 2.0 * PI * sib_hz / sr as f64;
    let (sb0, sa1, sa2) = (1.0 - sr_r, -2.0 * sr_r * sr_w.cos(), sr_r * sr_r);

    let max_h = ((11500.0 / f0) as usize).clamp(6, 48);
    let h_amps: Vec<(f64, f64, f64)> = (1..=max_h)
        .map(|h| (h as f64, (h as f64).powf(-tilt), ((h * h) as f64) * 0.17))
        .collect();
    let h_norm: f64 = h_amps.iter().map(|&(_, a, _)| a).sum();

    let mut y1 = [0.0f64; 4];
    let mut y2 = [0.0f64; 4];
    let (mut sy1, mut sy2, mut prev_w) = (0.0f64, 0.0f64, 0.0f64);
    let mut rng = 0x1234_5678u32;
    let mut phase = 0.0f64;
    let mut pcm = vec![0i16; n];

    for (i, slot) in pcm.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((rng >> 8) as f64 / 8_388_608.0) - 1.0;
        let cyc = t % 0.75;
        let val = if (0.44..0.57).contains(&cyc) {
            let hp_w = white - prev_w;
            prev_w = white;
            let s_out = sb0 * hp_w - sa1 * sy1 - sa2 * sy2;
            sy2 = sy1;
            sy1 = s_out;
            ((s_out * 2.4 + hp_w * 0.08) * 0.34).clamp(-0.95, 0.95)
        } else if cyc >= 0.57 {
            white * 0.0005
        } else {
            let inst_f0 = f0 * (1.0 + 0.02 * (2.0 * PI * 5.1 * t).sin());
            phase += inst_f0 / sr as f64;
            if phase >= 1.0 {
                phase -= 1.0;
            }
            let w0 = 2.0 * PI * phase;
            let mut exc = white * 0.008;
            for &(hf, amp_h, ph_h) in &h_amps {
                exc += amp_h * (w0 * hf + ph_h).sin();
            }
            exc /= h_norm;
            let mut sig = exc * 0.45;
            for k in 0..4 {
                let o = b0[k] * exc - a1[k] * y1[k] - a2[k] * y2[k];
                y2[k] = y1[k];
                y1[k] = o;
                sig += p_wt[k] * o;
            }
            (sig * 0.72).clamp(-0.95, 0.95)
        };
        *slot = (val * 32767.0) as i16;
    }

    let wav = encode_wav_pcm16_mem(&pcm, sr).ok_or("WAV encode failed")?;
    fs::write(path, wav).map_err(|e| format!("write {}: {e}", path.display()))
}
