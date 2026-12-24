//! Shared session state helpers: 5-take ring (`Arc<VgaResult>`), goal-colored biofeedback deltas,
//! quality warnings, observations (with bimodal detection), WAV export builder, and Details formatting.

use std::sync::Arc;

use vga_core::{
    clamp_f64, desk_str, det_key_str, encode_wav_pcm16_mem, fmt_c_template, hz_to_note, lang_idx,
    ui_str, warn_str, AudioData, FmtArg, VgaResult, DS_ENG_NATIVE_FMT, DS_NOISE_FILTER_ON,
    DS_OBS_DIVERGE_FMT, DS_OBS_OCTAVE_FMT, DS_TAKE_BASELINE, DS_VS_TAKE_FMT, DS_WARN_BW,
    DS_WARN_CLIP, DS_WARN_SHORT, DS_WARN_SNR, U_ACTIVE, U_NA, U_OBS_CLEAN, U_VOICED_WORD,
    VGA_MAX_SESSION_TAKES,
};

use crate::audio_core::LIVE_SR;

#[inline]
pub fn snap_zero(v: f64, eps: f64) -> f64 {
    if !v.is_finite() || v.abs() <= eps {
        0.0
    } else {
        v
    }
}

#[inline]
pub fn cycle_goal(cur: &str) -> &'static str {
    match cur {
        "female" => "male",
        "male" => "nonbinary",
        _ => "female",
    }
}

pub fn compact_filename(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars || max_chars < 6 {
        return name.to_string();
    }
    let keep = max_chars - 3;
    let head = keep * 2 / 3;
    let tail = keep - head;
    let prefix: String = chars[..head].iter().collect();
    let suffix: String = chars[chars.len() - tail..].iter().collect();
    format!("{prefix}...{suffix}")
}

/// Audit #11 guard: verifies whether enough cached audio or raw PCM exists BEFORE stopping playback.
pub fn can_reanalyze_with_gate(
    cached_audio: Option<&AudioData>,
    cached_from_take_pcm: bool,
    pcm_raw: Option<&[i16]>,
) -> bool {
    if !cached_from_take_pcm && cached_audio.is_some() {
        return true;
    }
    pcm_raw.map(|p| p.len() >= 11025).unwrap_or(false)
}

#[derive(Clone)]
pub struct SessionTake {
    pub res: Arc<VgaResult>,
    pub proc_ms: f64,
    pub analysis_date: String,
    pub analysis_stamp: String,
    pub cached_audio: Option<Arc<AudioData>>,
    pub pcm_raw: Option<Arc<Vec<i16>>>,
    pub pcm_boost: Option<Arc<Vec<i16>>>,
    pub sr: u32,
}

#[derive(Default)]
pub struct TakeRing {
    pub takes: Vec<SessionTake>,
    pub current: Option<usize>,
}

impl TakeRing {
    pub fn push_take(&mut self, take: SessionTake) -> usize {
        if self.takes.len() >= VGA_MAX_SESSION_TAKES {
            self.takes.remove(0);
        }
        self.takes.push(take);
        let idx = self.takes.len() - 1;
        self.current = Some(idx);
        idx
    }

    pub fn update_current_result(&mut self, res: Arc<VgaResult>, proc_ms: f64) {
        if let Some(ci) = self.current {
            if let Some(tk) = self.takes.get_mut(ci) {
                tk.res = res;
                tk.proc_ms = proc_ms;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.takes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.takes.is_empty()
    }

    pub fn get(&self, idx: usize) -> Option<&SessionTake> {
        self.takes.get(idx)
    }

    pub fn prev_take(&self) -> Option<&SessionTake> {
        let ci = self.current?;
        if ci > 0 {
            self.takes.get(ci - 1)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TakeDeltaInfo {
    pub show_ghost: bool,
    pub ghost_pos: f32,
    pub vs_label: String,
    pub delta_pct_label: String,
    pub delta_pct_kind: i32, // 0=muted, 1=good(green), 2=bad(coral)
    pub delta_f0_label: String,
    pub delta_f0_kind: i32,  // 0=muted, 1=good(green), 2=bad(coral)
    pub delta_vtl_label: String,
    pub delta_vtl_kind: i32, // 0=muted, 1=good(green), 2=bad(coral)
}

pub fn compute_take_deltas(
    cur: &VgaResult,
    prev: Option<&VgaResult>,
    cur_index_0based: usize,
    identity: &str,
    lang: &str,
) -> TakeDeltaInfo {
    let li = lang_idx(lang);
    let Some(prev) = prev else {
        return TakeDeltaInfo {
            show_ghost: false,
            ghost_pos: 0.5,
            vs_label: desk_str(li, DS_TAKE_BASELINE).to_string(),
            delta_pct_label: String::new(),
            delta_pct_kind: 0,
            delta_f0_label: String::new(),
            delta_f0_kind: 0,
            delta_vtl_label: String::new(),
            delta_vtl_kind: 0,
        };
    };

    let prev_fp = if prev.female_pct.is_finite() {
        prev.female_pct
    } else {
        50.0
    };
    let ghost_pos = ((100.0 - prev_fp) / 100.0).clamp(0.01, 0.99) as f32;
    let vs_label = fmt_c_template(
        desk_str(li, DS_VS_TAKE_FMT),
        &[FmtArg::Int(cur_index_0based as i64)],
    );

    let (delta_pct_label, delta_pct_kind) = match identity {
        "male" => {
            let dm = snap_zero(cur.male_pct - prev.male_pct, 0.05);
            let k = if dm > 0.5 { 1 } else if dm < -0.5 { 2 } else { 0 };
            (format!("Δ {:+.1}% M", dm), k)
        }
        "nonbinary" => {
            let df = snap_zero(cur.female_pct - prev.female_pct, 0.05);
            let d_old = (prev.female_pct - 50.0).abs();
            let d_new = (cur.female_pct - 50.0).abs();
            let k = if d_new < d_old - 0.5 {
                1
            } else if d_new > d_old + 0.5 {
                2
            } else {
                0
            };
            (format!("Δ {:+.1}% F", df), k)
        }
        "female" => {
            let df = snap_zero(cur.female_pct - prev.female_pct, 0.05);
            let k = if df > 0.5 { 1 } else if df < -0.5 { 2 } else { 0 };
            (format!("Δ {:+.1}% F", df), k)
        }
        _ => {
            let df = snap_zero(cur.female_pct - prev.female_pct, 0.05);
            (format!("Δ {:+.1}% F", df), 0)
        }
    };

    let df0 = snap_zero(cur.f0_median - prev.f0_median, 0.5);
    let delta_f0_kind = match identity {
        "female" => {
            if df0 >= 3.0 {
                1
            } else if df0 <= -3.0 {
                2
            } else {
                0
            }
        }
        "male" => {
            if df0 <= -3.0 {
                1
            } else if df0 >= 3.0 {
                2
            } else {
                0
            }
        }
        "nonbinary" => {
            let old_d = (prev.f0_median - 160.0).abs();
            let new_d = (cur.f0_median - 160.0).abs();
            if new_d < old_d - 3.0 {
                1
            } else if new_d > old_d + 3.0 {
                2
            } else {
                0
            }
        }
        _ => 0,
    };
    let delta_f0_label = format!("Δ F0 {:+.0} Hz", df0);

    let (delta_vtl_label, delta_vtl_kind) = if cur.vtl_cm > 0.0 && prev.vtl_cm > 0.0 {
        let dvtl = snap_zero(cur.vtl_cm - prev.vtl_cm, 0.05);
        let k = match identity {
            "female" => {
                if dvtl <= -0.15 {
                    1
                } else if dvtl >= 0.15 {
                    2
                } else {
                    0
                }
            }
            "male" => {
                if dvtl >= 0.15 {
                    1
                } else if dvtl <= -0.15 {
                    2
                } else {
                    0
                }
            }
            "nonbinary" => {
                let old_d = (prev.vtl_cm - 15.4).abs();
                let new_d = (cur.vtl_cm - 15.4).abs();
                if new_d < old_d - 0.15 {
                    1
                } else if new_d > old_d + 0.15 {
                    2
                } else {
                    0
                }
            }
            _ => 0,
        };
        (format!("Δ VTL {:+.1} cm", dvtl), k)
    } else {
        (String::new(), 0)
    };

    TakeDeltaInfo {
        show_ghost: true,
        ghost_pos,
        vs_label,
        delta_pct_label,
        delta_pct_kind,
        delta_f0_label,
        delta_f0_kind,
        delta_vtl_label,
        delta_vtl_kind,
    }
}

/// Restored v1.5.4 quality warning thresholds:
/// clipping > 0.5%, SNR < 10.0 dB, voiced duration < 1.5s, bandwidth < 7500 Hz.
pub fn build_quality_warning(res: &VgaResult, lang: &str) -> String {
    let li = lang_idx(lang);
    let mut parts = Vec::new();
    if res.clipped_pct > 0.5 {
        parts.push(format!(
            "{} ({:.1}%)",
            desk_str(li, DS_WARN_CLIP),
            res.clipped_pct
        ));
    }
    if res.snr_db < 10.0 {
        parts.push(format!(
            "{} (SNR {:.1} dB)",
            desk_str(li, DS_WARN_SNR),
            res.snr_db
        ));
    }
    if res.voiced_duration_s < 1.5 {
        parts.push(format!(
            "{} ({:.1}s)",
            desk_str(li, DS_WARN_SHORT),
            res.voiced_duration_s
        ));
    }
    if res.effective_bandwidth_hz > 0 && res.effective_bandwidth_hz < 7500 {
        parts.push(format!(
            "{} (~{} Hz)",
            desk_str(li, DS_WARN_BW),
            res.effective_bandwidth_hz
        ));
    }
    parts.join("  ·  ")
}

/// Restored observations including bimodal pitch warning (`res.has_bimodal`).
pub fn build_observations(res: &VgaResult, lang: &str) -> String {
    let li = lang_idx(lang);
    let mut lines = Vec::new();
    if res.has_bimodal {
        let fin = |v: f64| if v.is_finite() { v } else { 0.0 };
        let msg = fmt_c_template(
            warn_str(2, li),
            &[
                FmtArg::Float(fin(res.bimodal_d)),
                FmtArg::Float(fin(res.bimodal_pct1)),
                FmtArg::Float(fin(res.bimodal_hz1)),
                FmtArg::Float(fin(res.bimodal_pct2)),
                FmtArg::Float(fin(res.bimodal_hz2)),
            ],
        );
        lines.push(format!("• {msg}"));
    }
    if res.scores.has_prob[0] && res.scores.has_prob[1] {
        let diff = (res.scores.probs[0] - res.scores.probs[1]).abs() * 100.0;
        if diff >= 25.0 {
            lines.push(fmt_c_template(
                desk_str(li, DS_OBS_DIVERGE_FMT),
                &[
                    FmtArg::Float(res.scores.probs[0] * 100.0),
                    FmtArg::Float(res.scores.probs[1] * 100.0),
                ],
            ));
        }
    }
    if res.octave_corrections_count >= 3 {
        lines.push(fmt_c_template(
            desk_str(li, DS_OBS_OCTAVE_FMT),
            &[FmtArg::Int(res.octave_corrections_count as i64)],
        ));
    }
    if res.noise_reduced {
        lines.push(format!("• {}", desk_str(li, DS_NOISE_FILTER_ON)));
    }
    if lines.is_empty() {
        ui_str(li, U_OBS_CLEAN).to_string()
    } else {
        lines.join("\n")
    }
}

pub fn build_export_wav_bytes(
    prefer_live: bool,
    live_pcm: &[f32],
    pcm_raw: Option<&[i16]>,
    pcm_boost: Option<&[i16]>,
    pcm_sr: u32,
    auto_boost: bool,
) -> Option<Vec<u8>> {
    if (prefer_live && live_pcm.len() >= 4410) || pcm_raw.is_none() {
        if live_pcm.len() < 4410 {
            return None;
        }
        let mut gain = 1.0f64;
        if auto_boost {
            let pk = live_pcm.iter().fold(0.0f64, |m, &v| m.max((v as f64).abs()));
            if pk > 1e-4 && pk < 0.89 {
                gain = (0.89 / pk).min(10.0);
            }
        }
        let pcm16: Vec<i16> = live_pcm
            .iter()
            .map(|&v| (clamp_f64(v as f64 * gain, -1.0, 1.0) * 32767.0) as i16)
            .collect();
        return encode_wav_pcm16_mem(&pcm16, LIVE_SR);
    }
    let src = if auto_boost {
        pcm_boost.or(pcm_raw)?
    } else {
        pcm_raw?
    };
    encode_wav_pcm16_mem(src, pcm_sr)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormattedMetricRow {
    pub key: String,
    pub val: String,
    pub accent_kind: i32, // 0=normal, 1=mint/active, 2=warn/amber
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormattedSegment {
    pub index: i32,
    pub t_start: f32,
    pub time_label: String,
    pub f0_label: String,
    pub rms_label: String,
    pub hnr_label: String,
    pub res_label: String,
    pub pct_label: String,
    pub verdict_kind: i32, // 0=unvoiced(muted), 1=female, 2=male, 3=overlap
    pub active: bool,
}

pub fn format_details_quality_rows(
    res: &VgaResult,
    lang: &str,
    proc_ms: f64,
) -> Vec<FormattedMetricRow> {
    let li = lang_idx(lang);
    let br_part = if res.bit_rate > 0 {
        format!(" · {} kbps", res.bit_rate / 1000)
    } else {
        String::new()
    };
    let ch_part = if res.orig_ch > 0 {
        format!(" · {}ch", res.orig_ch)
    } else {
        String::new()
    };
    let tot_part = if (res.total_duration_s - res.analyzed_duration_s).abs() > 0.15 {
        format!(" / {:.2}s", res.total_duration_s)
    } else {
        String::new()
    };
    let gain_part = if res.gain_applied_db.is_finite() && res.gain_applied_db.abs() >= 0.1 {
        format!("  |  Gain {:+.1} dB", res.gain_applied_db)
    } else {
        String::new()
    };

    let mut q_rows = vec![
        FormattedMetricRow {
            key: det_key_str(li, 0).to_string(),
            val: format!(
                "{} / {} · {} Hz{ch_part}{br_part}",
                res.format_name, res.codec, res.orig_sr
            ),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 1).to_string(),
            val: format!(
                "{:.2}s{tot_part} ({} {:.2}s · {} fr)",
                res.analyzed_duration_s,
                ui_str(li, U_VOICED_WORD),
                res.voiced_duration_s,
                res.voiced_frames_total
            ),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 2).to_string(),
            val: format!(
                "~{} Hz  |  SNR {:.1} dB",
                res.effective_bandwidth_hz, res.snr_db
            ),
            accent_kind: if res.snr_db < 10.0 { 2 } else { 0 },
        },
        FormattedMetricRow {
            key: det_key_str(li, 3).to_string(),
            val: format!(
                "Peak {:.1} / RMS {:.1} dBFS  |  Clipped {:.2}%{gain_part}",
                res.orig_peak_dbfs, res.orig_rms_dbfs, res.clipped_pct
            ),
            accent_kind: if res.clipped_pct > 0.5 { 2 } else { 0 },
        },
        FormattedMetricRow {
            key: det_key_str(li, 4).to_string(),
            val: fmt_c_template(
                desk_str(li, DS_ENG_NATIVE_FMT),
                &[FmtArg::Float(proc_ms)],
            ),
            accent_kind: 1,
        },
    ];
    if res.noise_reduced {
        q_rows.push(FormattedMetricRow {
            key: desk_str(li, DS_NOISE_FILTER_ON).to_string(),
            val: ui_str(li, U_ACTIVE).to_string(),
            accent_kind: 1,
        });
    }
    q_rows
}

pub fn format_details_metric_rows(res: &VgaResult, lang: &str) -> Vec<FormattedMetricRow> {
    let li = lang_idx(lang);
    let na = ui_str(li, U_NA);
    let f_hz = |v: f64| -> String {
        if v > 0.0 && v.is_finite() {
            format!("{v:.0} Hz")
        } else {
            na.to_string()
        }
    };
    let note = hz_to_note(res.f0_median);
    let h12_s = if res.has_h1_h2 {
        format!("{:+.2} dB", res.h1_h2_median_db)
    } else {
        na.to_string()
    };
    let hnr_s = if res.hnr_median_db > -90.0 {
        format!("{:.1} dB", res.hnr_median_db)
    } else {
        na.to_string()
    };
    let vtl_s = if res.vtl_cm > 0.0 {
        format!("{:.2} cm", res.vtl_cm)
    } else {
        na.to_string()
    };

    vec![
        FormattedMetricRow {
            key: det_key_str(li, 5).to_string(),
            val: format!("{:.1} Hz ({note})  /  {:.1} Hz", res.f0_median, res.f0_mean),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 6).to_string(),
            val: format!("±{:.1} Hz  (±{:.2} st)", res.f0_std_hz, res.f0_std_st),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 7).to_string(),
            val: format!(
                "{:.0} · {:.0}–{:.0} · {:.0} Hz",
                res.f0_min, res.f0_p10, res.f0_p90, res.f0_max
            ),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 8).to_string(),
            val: format!("{:.1}–{:.1} Hz", res.f0_p25, res.f0_p75),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 9).to_string(),
            val: format!(
                "{:.2}%  /  {:.2}%  /  {:.1}%",
                res.jitter_local_pct, res.shimmer_local_pct, res.vocal_fry_pct
            ),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 10).to_string(),
            val: format!(
                "{} / {} / {} / {} ({})",
                f_hz(res.f1_median),
                f_hz(res.f2_median),
                f_hz(res.f3_median),
                f_hz(res.f4_median),
                res.clean_vowel_frames
            ),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 11).to_string(),
            val: format!(
                "{vtl_s}  |  ΔF {}  |  F1 {} / F2 {}",
                f_hz(res.delta_f_hz),
                f_hz(res.f1_open_median),
                f_hz(res.f2_p75)
            ),
            accent_kind: 1,
        },
        FormattedMetricRow {
            key: det_key_str(li, 12).to_string(),
            val: format!("{h12_s}  /  {hnr_s}"),
            accent_kind: 0,
        },
        FormattedMetricRow {
            key: det_key_str(li, 13).to_string(),
            val: format!(
                "{}  /  {} ({})",
                f_hz(res.sibilant_cog_hz),
                f_hz(res.sibilant_peak_hz),
                res.sibilant_frames
            ),
            accent_kind: 0,
        },
    ]
}

/// Formats 0.5s timeline segments for the Details tab:
/// - Handles unvoiced `-1.0` sentinel cleanly (`"--"` + muted `verdict_kind = 0`)
/// - Includes RMS dBFS and full measured `F1/F2/F3/F4` formants
/// - Preserves active highlight when paused at a sought position (`highlight_active`)
pub fn format_details_segments(
    res: &VgaResult,
    lang: &str,
    play_pos_s: f64,
    highlight_active: bool,
) -> Vec<FormattedSegment> {
    let li = lang_idx(lang);
    let na = ui_str(li, U_NA);

    res.segments
        .iter()
        .enumerate()
        .map(|(i, sg)| {
            let active = highlight_active && play_pos_s >= sg.t_start && play_pos_s < sg.t_end;
            let unvoiced = !sg.local_female_pct.is_finite()
                || sg.local_female_pct < 0.0
                || !sg.f0_median.is_finite()
                || sg.f0_median <= 0.0;

            let (f0_label, pct_label, verdict_kind) = if unvoiced {
                ("--".to_string(), "--".to_string(), 0)
            } else {
                let vk = if sg.local_female_pct >= 60.0 {
                    1
                } else if sg.local_female_pct <= 40.0 {
                    2
                } else {
                    3
                };
                (
                    format!("{:.0} Hz", sg.f0_median),
                    format!("{:.0}% F", sg.local_female_pct.clamp(0.0, 100.0)),
                    vk,
                )
            };

            let rms_label = if sg.rms.is_finite() && sg.rms > 1e-6 {
                format!("{:.1} dB", 20.0 * sg.rms.log10())
            } else {
                "--".to_string()
            };

            let hnr_label = if sg.hnr_median.is_finite() && sg.hnr_median > -90.0 {
                format!("{:.1} dB", sg.hnr_median)
            } else {
                na.to_string()
            };

            let mut f_parts = Vec::with_capacity(4);
            if sg.f1.is_finite() && sg.f1 > 0.0 {
                f_parts.push(format!("{:.0}", sg.f1));
            }
            if sg.f2.is_finite() && sg.f2 > 0.0 {
                f_parts.push(format!("{:.0}", sg.f2));
            }
            if sg.f3.is_finite() && sg.f3 > 0.0 {
                f_parts.push(format!("{:.0}", sg.f3));
            }
            if sg.f4.is_finite() && sg.f4 > 0.0 {
                f_parts.push(format!("{:.0}", sg.f4));
            }
            let res_label = if !f_parts.is_empty() {
                format!("{} Hz", f_parts.join("/"))
            } else {
                na.to_string()
            };

            FormattedSegment {
                index: i as i32,
                t_start: sg.t_start as f32,
                time_label: format!("{:.1}–{:.1}s", sg.t_start, sg.t_end),
                f0_label,
                rms_label,
                hnr_label,
                res_label,
                pct_label,
                verdict_kind,
                active,
            }
        })
        .collect()
}
