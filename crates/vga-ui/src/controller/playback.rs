//! Audio playback transport (toggle, absolute/relative seek), take ring switching, and playhead visual sync.

use std::sync::Arc;
use std::time::Duration;

use slint::{ComponentHandle, Model, SharedString};
use vga_app::session::compact_filename;
use vga_core::{
    clamp_f64, desk_str, fmt_c_template, fmt_mm_ss_tenths, lang_idx, ui_str, FmtArg,
    DS_TAKE_TOAST_FMT, U_TOAST_NEED_AUDIO,
};

use super::{DirtyFlags, ResultTab, StudioController, StudioMode};
use crate::host::PlatformHost;
use crate::{AppWindow, ResultState};

impl<H: PlatformHost> StudioController<H> {
    pub fn select_take(&mut self, idx: usize, ui: &AppWindow) {
        if self.mode != StudioMode::Result
            || self.is_capturing_effective()
            || idx >= self.take_ring.len()
            || self.analyzing
            || Some(idx) == self.take_ring.current
        {
            return;
        }
        self.stop_playback_now();
        self.clear_hovers();
        let Some(tk) = self.take_ring.get(idx).cloned() else {
            return;
        };
        self.set_result_arc(Arc::clone(&tk.res));
        self.proc_ms = tk.proc_ms;
        self.analysis_date = tk.analysis_date;
        self.analysis_stamp = tk.analysis_stamp;
        self.cached_audio = tk.cached_audio;
        self.cached_from_take_pcm = self.cached_audio.is_none();
        self.pcm_raw = tk.pcm_raw;
        self.pcm_boost = tk.pcm_boost;
        self.pcm_sr = tk.sr;
        self.play_pos_s = 0.0;
        self.breakthrough_active = false;
        self.take_ring.current = Some(idx);
        self.cached_name = tk.res.filename.clone();
        self.cached_path = tk.res.filepath.clone();
        self.refresh_active_drill();
        self.host.on_new_result_audio(
            self.pcm_raw.as_deref().map(|v| v.as_slice()),
            self.pcm_boost.as_deref().map(|v| v.as_slice()),
            self.pcm_sr,
            self.prefs.auto_boost,
        );
        self.motion.wake();

        let li = lang_idx(&self.prefs.lang);
        let msg = fmt_c_template(
            desk_str(li, DS_TAKE_TOAST_FMT),
            &[
                FmtArg::Int((idx + 1) as i64),
                FmtArg::Int(self.take_ring.len() as i64),
                FmtArg::Str(&compact_filename(&self.cached_name, 30)),
            ],
        );
        self.set_toast(msg, false, 2400);
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::RESULT_MODELS)
                .union(DirtyFlags::CHARTS),
        );
        self.sync_to_ui(ui);
    }

    fn start_playback_at(&mut self, start_s: f64) -> bool {
        if let (Some(raw), Some(boost)) = (self.pcm_raw.clone(), self.pcm_boost.clone()) {
            let out_dev = self.selected_out_id().map(|s| s.to_string());
            match self.host.start_playback(
                out_dev.as_deref(),
                raw,
                boost,
                self.pcm_sr,
                start_s,
                self.prefs.auto_boost,
            ) {
                Ok(seq_opt) => {
                    if let Some(seq) = seq_opt {
                        self.last_play_seq = seq;
                    }
                    self.is_playing_flag = true;
                    return true;
                }
                Err(e) => {
                    self.is_playing_flag = false;
                    self.set_toast(e, true, 4000);
                    return false;
                }
            }
        }
        self.is_playing_flag = false;
        let li = lang_idx(&self.prefs.lang);
        self.set_toast(ui_str(li, U_TOAST_NEED_AUDIO), true, 3000);
        false
    }

    pub fn toggle_playback(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        let mut flush_toast = false;
        if self.is_playing_effective() {
            let cur = self.host.playback_pos_sec().unwrap_or(self.play_pos_s);
            let tot = self.total_dur_s();
            self.stop_playback_now();
            self.play_pos_s = if cur > 0.02 && cur < tot - 0.08 {
                cur
            } else {
                0.0
            };
        } else {
            self.is_playing_flag = false;
            let tot = self.total_dur_s();
            let start_s = if self.play_pos_s > 0.02 && self.play_pos_s < tot - 0.08 {
                self.play_pos_s
            } else {
                0.0
            };
            flush_toast = !self.start_playback_at(start_s);
        }
        self.sync_playback_visuals(ui, true);
        if flush_toast {
            self.sync_to_ui(ui);
        }
    }

    pub fn seek_to_sec(&mut self, target_sec: f64, is_drag: bool, ui: &AppWindow) {
        if self.analyzing || self.pcm_raw.is_none() {
            return;
        }
        let tot = self.total_dur_s();
        if tot <= 0.02 {
            return;
        }
        let cl_s = clamp_f64(target_sec, 0.0, (tot - 0.02).max(0.0));
        self.play_pos_s = cl_s;
        let mut flush_toast = false;
        if self.is_playing_effective() {
            if !self.host.seek_playback_sec(cl_s) && !is_drag {
                flush_toast = !self.start_playback_at(cl_s);
            }
        } else {
            self.is_playing_flag = false;
            if !is_drag {
                flush_toast = !self.start_playback_at(cl_s);
            }
        }
        self.sync_playback_visuals(ui, true);
        if flush_toast {
            self.sync_to_ui(ui);
        }
    }

    pub fn seek_relative_sec(&mut self, delta: f64, ui: &AppWindow) {
        if self.mode != StudioMode::Result || self.pcm_raw.is_none() || self.analyzing {
            return;
        }
        let tgt = self.play_pos_s + delta;
        if self.is_playing_effective() {
            self.seek_to_sec(tgt, false, ui);
        } else {
            let tot = self.total_dur_s();
            self.play_pos_s = clamp_f64(tgt, 0.0, (tot - 0.02).max(0.0));
            self.sync_playback_visuals(ui, true);
        }
    }

    pub fn sync_playback_visuals(&mut self, ui: &AppWindow, force_timeline: bool) {
        self.sync_playback_visuals_inner(ui, Some(force_timeline));
    }

    /// Synchronizes playhead time, scrubber image, active Details segment row, and optionally the
    /// Pitch Timeline (`Some(true)` = force redraw, `Some(false)` = throttle to ~15 FPS, `None` =
    /// skip timeline because caller renders it directly in the same pass).
    pub(super) fn sync_playback_visuals_inner(
        &mut self,
        ui: &AppWindow,
        timeline_sync: Option<bool>,
    ) {
        let playing = self.is_playing_effective();
        let tot = self.total_dur_s();
        let res_g = ui.global::<ResultState>();
        res_g.set_is_playing(playing);
        res_g.set_play_time_label(SharedString::from(format!(
            "{} / {}",
            fmt_mm_ss_tenths(self.play_pos_s),
            fmt_mm_ss_tenths(tot)
        )));

        if let Some(res) = self.result.clone() {
            self.render_scrubber_to_ui(ui);

            if self.active_tab == ResultTab::Pitch {
                if let Some(force_timeline) = timeline_sync {
                    let due = force_timeline
                        || self
                            .last_timeline_draw
                            .map(|t| t.elapsed() >= Duration::from_millis(66))
                            .unwrap_or(true);
                    if due {
                        self.render_pitch_timeline_to_ui(ui);
                    }
                }
            } else if self.active_tab == ResultTab::Details {
                let highlight_active = playing || self.play_pos_s > 0.001;
                let new_active = if highlight_active {
                    res.segments
                        .iter()
                        .position(|sg| self.play_pos_s >= sg.t_start && self.play_pos_s < sg.t_end)
                } else {
                    None
                };
                if new_active != self.last_active_seg {
                    if let Some(ref vm) = self.segment_model {
                        if let Some(old_i) = self.last_active_seg {
                            if let Some(mut row) = vm.row_data(old_i) {
                                row.active = false;
                                vm.set_row_data(old_i, row);
                            }
                        }
                        if let Some(new_i) = new_active {
                            if let Some(mut row) = vm.row_data(new_i) {
                                row.active = true;
                                vm.set_row_data(new_i, row);
                            }
                        }
                    }
                    self.last_active_seg = new_active;
                }
            }
        }
    }
}
