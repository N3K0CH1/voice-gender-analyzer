//! Live Microphone Monitor capture control, 100ms DSP tick, 24-LED level meter, and live charts.

use std::sync::atomic::Ordering;

use slint::SharedString;
use vga_app::LIVE_SR;
use vga_charts::{render_live_charts_scaled, LiveHistoryPoint};
use vga_core::{
    desk_str, eval_live_buffer, fmt_c_template, fmt_mm_ss_tenths, hz_to_note, lang_idx, ui_str,
    FmtArg, DS_GOAL_LBL, DS_LIVE_PITCH, DS_LIVE_RES, DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB,
    DS_SIG_GOOD, DS_SIG_HOT, DS_SIG_LOW, DS_SIG_READY, DS_SIG_SILENT, U_AUTOSTOP_FMT,
    U_ELAPSED_WORD, U_INPUT_WORD, U_LISTENING, U_LIVE_WAIT, U_NO_MIC, U_VOICED_WORD,
};

use super::{DirtyFlags, StudioController};
use crate::chart_cache::live_dims;
use crate::host::PlatformHost;
use crate::ui_model::rendered_to_slint_image;
use crate::AppWindow;

impl<H: PlatformHost> StudioController<H> {
    pub fn start_live_recording(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        self.stop_playback_now();
        self.clear_hovers();
        self.clear_live_capture_state();
        let cap = self.host.capture_shared();
        cap.active.store(true, Ordering::Release);
        let mic = self.selected_mic_id().map(|s| s.to_string());
        let mic_mode = self.prefs.android_mic_mode;
        match self.host.start_live_mic(mic.as_deref(), mic_mode) {
            Ok(seq_opt) => {
                if let Some(seq) = seq_opt {
                    self.last_live_seq = seq;
                }
                self.live_active_flag = true;
            }
            Err(e) => {
                self.clear_live_capture_state();
                if !e.is_empty() {
                    let li = lang_idx(&self.prefs.lang);
                    self.set_toast(format!("{} ({e})", ui_str(li, U_NO_MIC)), true, 4500);
                }
            }
        }
        self.mode = 2;
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        self.sync_to_ui(ui);
    }

    pub fn cancel_or_leave_live(&mut self, ui: &AppWindow) {
        if self.is_capturing_effective() {
            self.host.stop_live_mic();
            self.clear_live_capture_state();
            self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
            self.sync_to_ui(ui);
            return;
        }
        self.clear_live_capture_state();
        self.clear_hovers();
        self.mode = if self.result.is_some() { 1 } else { 0 };
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        ui.invoke_scroll_content_top();
        self.sync_to_ui(ui);
    }

    pub fn tick_100ms(&mut self, ui: &AppWindow) {
        if self.mode != 2 || !self.is_capturing_effective() {
            return;
        }
        let cap = self.host.capture_shared();
        let (tail_pcm, total_elapsed_s) = cap.snapshot_tail_10s();
        if tail_pcm.len() < 1024 {
            return;
        }
        let mut snap = eval_live_buffer(&tail_pcm, LIVE_SR, self.prefs.gate_multiplier());
        snap.elapsed_s = total_elapsed_s;
        if total_elapsed_s <= 10.0 {
            self.live_voiced_s = snap.voiced_s;
        } else {
            let dt = (total_elapsed_s - self.live_last_elapsed_s).clamp(0.0, 0.5);
            if snap.cur_f0 > 0.0 {
                self.live_voiced_s = (self.live_voiced_s + dt).min(total_elapsed_s);
            }
            snap.voiced_s = self.live_voiced_s;
        }
        self.live_last_elapsed_s = total_elapsed_s;
        if self.live_hist.len() >= 240 {
            self.live_hist.pop_front();
        }
        self.live_hist.push_back(LiveHistoryPoint {
            t: total_elapsed_s,
            f0: if snap.cur_f0 > 0.0 { snap.cur_f0 } else { -1.0 },
            rms: snap.level_rms,
            f_pct: if snap.voiced_count > 0 {
                snap.overall_female_pct
            } else {
                50.0
            },
            inst_pct: snap.cur_female_pct,
        });
        self.live_snap = snap;

        if (self.prefs.auto_stop_s > 0 && total_elapsed_s >= self.prefs.auto_stop_s as f64)
            || total_elapsed_s >= 90.0
        {
            self.spawn_analyze_live(ui);
        } else {
            self.sync_live_views(ui);
        }
    }

    pub(super) fn sync_live_meter(&self, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        let active = self.is_capturing_effective();
        let db = if self.display_rms > 1e-6 {
            20.0 * self.display_rms.log10()
        } else {
            -60.0
        };
        let pk_db = if self.display_peak > 1e-6 {
            20.0 * self.display_peak.log10()
        } else {
            -60.0
        };
        let lit = (((db + 54.0) / 54.0).clamp(0.0, 1.0) * 24.0).round() as i32;
        let peak = if pk_db > -52.0 {
            ((((pk_db + 54.0) / 54.0).clamp(0.0, 1.0) * 23.0).round() as i32).clamp(0, 23)
        } else {
            -1
        };

        let (st_txt, st_kind) = if !active {
            (desk_str(li, DS_SIG_READY).to_string(), 0)
        } else if pk_db >= -2.5 {
            (format!("{} ({:.0} dB)", desk_str(li, DS_SIG_HOT), db), 3)
        } else if db >= -36.0 {
            (format!("{} ({:.0} dB)", desk_str(li, DS_SIG_GOOD), db), 1)
        } else if db >= -50.0 {
            (format!("{} ({:.0} dB)", desk_str(li, DS_SIG_LOW), db), 2)
        } else {
            (desk_str(li, DS_SIG_SILENT).to_string(), 0)
        };

        ui.set_meter_lit_leds(lit);
        ui.set_meter_peak_led(peak);
        ui.set_meter_status_text(SharedString::from(st_txt));
        ui.set_meter_status_kind(st_kind);
    }

    pub fn sync_live_views(&self, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        let active = self.is_capturing_effective();
        ui.set_live_active(active);

        let snap = &self.live_snap;
        if snap.voiced_count > 0 {
            ui.set_live_female_str(SharedString::from(format!("{:.1}%", snap.overall_female_pct)));
            ui.set_live_male_str(SharedString::from(format!("{:.1}%", snap.overall_male_pct)));
        } else {
            ui.set_live_female_str(SharedString::from("--"));
            ui.set_live_male_str(SharedString::from("--"));
        }

        let dev_lbl = self
            .host
            .devices()
            .input_names
            .get(self.mic_dev_idx)
            .map(|s| s.as_str())
            .unwrap_or("System Default");
        let el_line = if self.host.has_desktop_hw() {
            format!(
                "{} {}  ·  {} {:.1}s  ·  {} {}",
                ui_str(li, U_ELAPSED_WORD),
                fmt_mm_ss_tenths(snap.elapsed_s),
                ui_str(li, U_VOICED_WORD),
                snap.voiced_s,
                ui_str(li, U_INPUT_WORD),
                dev_lbl
            )
        } else {
            format!(
                "{} {}  ·  {} {:.1}s",
                ui_str(li, U_ELAPSED_WORD),
                fmt_mm_ss_tenths(snap.elapsed_s),
                ui_str(li, U_VOICED_WORD),
                snap.voiced_s
            )
        };
        ui.set_live_elapsed_line(SharedString::from(el_line));
        let status_line = if active && self.prefs.auto_stop_s > 0 {
            let rem = (self.prefs.auto_stop_s as f64 - snap.elapsed_s)
                .max(0.0)
                .ceil() as i64;
            fmt_c_template(ui_str(li, U_AUTOSTOP_FMT), &[FmtArg::Int(rem)])
        } else if active {
            ui_str(li, U_LISTENING).to_string()
        } else {
            ui_str(li, U_LIVE_WAIT).to_string()
        };
        ui.set_live_status_line(SharedString::from(status_line));

        let pitch_lbl = desk_str(li, DS_LIVE_PITCH).trim_end_matches(':');
        let res_lbl = desk_str(li, DS_LIVE_RES).trim_end_matches(':');
        let f0_show = if snap.cur_f0 > 0.0 {
            snap.cur_f0
        } else {
            snap.f0_median
        };
        if f0_show > 0.0 {
            let note = hz_to_note(f0_show);
            ui.set_live_pitch_pill(SharedString::from(format!(
                "{pitch_lbl}: {:.0} Hz ({note})",
                f0_show
            )));
        } else {
            ui.set_live_pitch_pill(SharedString::from(format!("{pitch_lbl}: --")));
        }
        if snap.vtl_cm > 0.0 {
            ui.set_live_res_pill(SharedString::from(format!(
                "{res_lbl}: {:.1} cm",
                snap.vtl_cm
            )));
        } else {
            ui.set_live_res_pill(SharedString::from(format!("{res_lbl}: --")));
        }

        let goal_pill = match self.prefs.identity.as_str() {
            "female" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_FEMALE)),
            "male" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_MALE)),
            "nonbinary" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_NB)),
            _ => format!("● {}: --", desk_str(li, DS_GOAL_LBL)),
        };
        ui.set_live_goal_pill(SharedString::from(goal_pill));

        self.sync_live_meter(ui);

        let scale = self.chart_scale(ui);
        let (lw, lh) = live_dims(self.is_narrow_charts(ui));
        let hist_vec: Vec<LiveHistoryPoint> = self.live_hist.iter().copied().collect();
        let img = render_live_charts_scaled(
            &hist_vec,
            snap,
            &self.prefs.identity,
            &self.prefs.lang,
            self.prefs.dark,
            lw,
            lh,
            scale,
            false,
        );
        ui.set_live_charts_image(rendered_to_slint_image(img));
    }
}
