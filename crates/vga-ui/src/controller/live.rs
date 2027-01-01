//! Live Microphone Monitor capture control, 100ms DSP tick, 24-LED level meter,
//! Champagne Gold >= 3.0s Goal Lock-In streak tracking, and Focus Mirror live Pitch Ribbon feed.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use slint::{ComponentHandle, SharedString};
use vga_app::LIVE_SR;
use vga_charts::{render_live_charts_scaled, LiveHistoryPoint};
use vga_core::{
    desk_str, eval_live_buffer, ext_str, fmt_c_template, fmt_mm_ss_tenths, hz_to_note, lang_idx,
    ui_str, FmtArg, LiveSnapshot, DS_GOAL_LBL, DS_LIVE_PITCH, DS_LIVE_RES, DS_ONB_FEMALE,
    DS_ONB_MALE, DS_ONB_NB, DS_SIG_GOOD, DS_SIG_HOT, DS_SIG_LOW, DS_SIG_READY, DS_SIG_SILENT,
    U_AUTOSTOP_FMT, U_ELAPSED_WORD, U_INPUT_WORD, U_LISTENING, U_LIVE_WAIT, U_NO_MIC, U_SYS_DEF,
    U_TOAST_EXPORT_CANCELLED, U_VOICED_WORD, X_STREAK_IN_GOAL,
};

use super::{DirtyFlags, StudioController, StudioMode};
use crate::chart_cache::live_dims;
use crate::host::PlatformHost;
use crate::motion::is_female_pct_in_goal;
use crate::ui_model::{format_primary_pct, rendered_to_slint_image};
use crate::{AppWindow, ResultState};

struct AtomicFlagReset(Arc<AtomicBool>);
impl Drop for AtomicFlagReset {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl<H: PlatformHost> StudioController<H> {
    pub fn start_live_recording(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        self.stop_playback_now();
        ui.global::<ResultState>().set_is_playing(false);
        let had_export = self.export_rx.take().is_some();
        self.drop_queue.clear();
        self.clear_hovers();
        if self.is_capturing_effective() {
            self.host.stop_live_mic();
        }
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
                if had_export {
                    let li = lang_idx(&self.prefs.lang);
                    self.set_toast(ui_str(li, U_TOAST_EXPORT_CANCELLED), false, 3000);
                }
            }
            Err(e) => {
                // Always stop the host recorder on failed start so a rejected restart (e.g.
                // Android `AudioRecord` still active when `live_active_flag` is cleared) never
                // leaks an active capture session.
                self.host.stop_live_mic();
                self.clear_live_capture_state();
                if self.result.is_some() {
                    self.dirty.insert(DirtyFlags::RESULT_MODELS);
                }
                if !e.is_empty() {
                    let li = lang_idx(&self.prefs.lang);
                    self.set_toast(format!("{} ({e})", ui_str(li, U_NO_MIC)), true, 4500);
                } else if had_export {
                    let li = lang_idx(&self.prefs.lang);
                    self.set_toast(ui_str(li, U_TOAST_EXPORT_CANCELLED), false, 3000);
                }
                self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
                self.sync_to_ui(ui);
                return;
            }
        }
        if !self.focus_mode {
            self.mode = StudioMode::Live;
        }
        self.motion.wake();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        self.sync_to_ui(ui);
    }

    pub fn cancel_or_leave_live(&mut self, ui: &AppWindow) {
        self.drop_queue.clear();
        if self.is_capturing_effective() {
            self.host.stop_live_mic();
            self.clear_live_capture_state();
            self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
            if self.result.is_some() {
                self.dirty.insert(DirtyFlags::RESULT_MODELS);
            }
            self.sync_to_ui(ui);
            return;
        }
        self.clear_live_capture_state();
        if self.result.is_some() {
            self.dirty.insert(DirtyFlags::RESULT_MODELS);
        }
        let target = self.home_mode();
        self.transition_mode(target, ui);
    }

    pub fn poll_live_dsp_worker(&mut self, ui: &AppWindow) -> bool {
        let Some(ref rx) = self.live_dsp_rx else {
            return false;
        };
        let msg = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.live_dsp_rx = None;
                return false;
            }
        };
        self.live_dsp_rx = None;
        let (snap, total_elapsed_s, gen) = msg;
        if gen != self.live_capture_gen
            || !self.is_capturing_effective()
            || (self.mode != StudioMode::Live && !self.focus_mode)
        {
            return false;
        }
        self.apply_live_snapshot(snap, total_elapsed_s, ui);
        true
    }

    fn apply_live_snapshot(
        &mut self,
        mut snap: LiveSnapshot,
        total_elapsed_s: f64,
        ui: &AppWindow,
    ) {
        snap.elapsed_s = total_elapsed_s;
        let dt = (total_elapsed_s - self.live_last_elapsed_s).clamp(0.0, 0.5);
        if total_elapsed_s <= 10.0 {
            self.live_voiced_s = snap.voiced_s;
        } else {
            if snap.cur_f0 > 0.0 {
                self.live_voiced_s = (self.live_voiced_s + dt).min(total_elapsed_s);
            }
            snap.voiced_s = self.live_voiced_s;
        }
        self.live_last_elapsed_s = total_elapsed_s;

        // Track scarce Champagne Gold >= 3.0s continuous in-goal voiced streak!
        let goal_mode = self.goal_mode_code();
        if goal_mode == 0 {
            self.goal_streak_s = 0.0;
        } else if snap.cur_f0 > 0.0
            && snap.voiced_count > 0
            && is_female_pct_in_goal(snap.overall_female_pct as f32, goal_mode)
        {
            if dt > 0.0 {
                self.goal_streak_s += dt;
            }
        } else if snap.cur_f0 > 0.0 {
            self.goal_streak_s = (self.goal_streak_s - dt * 0.6).max(0.0);
        } else if dt > 0.0 {
            // Decay gently on silence/unvoiced pauses so brief breaths preserve momentum
            // while sustained silence clears the Champagne Gold badge cleanly.
            self.goal_streak_s = (self.goal_streak_s - dt * 0.45).max(0.0);
        }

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

        // Feed rolling 96-sample normalized pitch contour into Focus Mode Pitch Ribbon
        let tail_start = self.live_hist.len().saturating_sub(96);
        self.motion.scene.pitch_ribbon_samples = self
            .live_hist
            .iter()
            .skip(tail_start)
            .map(|pt| {
                if pt.f0 > 55.0 {
                    ((pt.f0 as f32 - 70.0) / 250.0).clamp(0.02, 0.98)
                } else {
                    -1.0
                }
            })
            .collect();

        if (self.prefs.auto_stop_s > 0 && total_elapsed_s >= self.prefs.auto_stop_s as f64)
            || total_elapsed_s >= 90.0
        {
            self.spawn_analyze_live(ui);
        } else {
            self.sync_live_views(ui);
        }
    }

    pub fn tick_100ms(&mut self, ui: &AppWindow) {
        self.poll_live_dsp_worker(ui);
        if (self.mode != StudioMode::Live && !self.focus_mode) || !self.is_capturing_effective() {
            return;
        }
        let cap = self.host.capture_shared();
        let (tail_pcm, total_elapsed_s) = cap.snapshot_tail_10s();
        if tail_pcm.len() < 1024 {
            return;
        }
        let gate = self.prefs.gate_multiplier();
        if !self.host.async_background_workers() {
            let snap = eval_live_buffer(&tail_pcm, LIVE_SR, gate);
            self.apply_live_snapshot(snap, total_elapsed_s, ui);
            return;
        }
        // Never overwrite an unread completed snapshot waiting in `live_dsp_rx`.
        if self.live_dsp_rx.is_some() {
            self.poll_live_dsp_worker(ui);
            if self.live_dsp_rx.is_some() {
                return;
            }
        }
        if self
            .live_dsp_busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        let busy = Arc::clone(&self.live_dsp_busy);
        let gen = self.live_capture_gen;
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.live_dsp_rx = Some(rx);
        std::thread::spawn(move || {
            let _guard = AtomicFlagReset(busy);
            let snap = eval_live_buffer(&tail_pcm, LIVE_SR, gate);
            let _ = tx.send((snap, total_elapsed_s, gen));
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    pub fn sync_live_meter(&self, ui: &AppWindow) {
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
        let res_g = ui.global::<ResultState>();
        if snap.voiced_count > 0 {
            ui.set_live_female_str(SharedString::from(format!("{:.1}%", snap.overall_female_pct)));
            ui.set_live_male_str(SharedString::from(format!("{:.1}%", snap.overall_male_pct)));
            if active {
                let (p_str, p_val, p_kind) = format_primary_pct(
                    snap.overall_female_pct,
                    snap.overall_male_pct,
                    self.goal_mode_code(),
                );
                res_g.set_primary_pct_str(SharedString::from(p_str));
                res_g.set_primary_pct_val(p_val);
                res_g.set_primary_pct_kind(p_kind);
                res_g.set_verdict_kind(if snap.overall_female_pct >= 60.0 {
                    1
                } else if snap.overall_male_pct >= 60.0 {
                    2
                } else {
                    3
                });
            }
        } else {
            ui.set_live_female_str(SharedString::from("--"));
            ui.set_live_male_str(SharedString::from("--"));
            if active {
                res_g.set_primary_pct_str(SharedString::from("--"));
                res_g.set_primary_pct_val(50.0);
                res_g.set_primary_pct_kind(3);
                res_g.set_verdict_kind(3);
            }
        }

        // Update Champagne Gold Streak Badge when >= 3.0s voiced on-target
        let streak_on = active && self.goal_streak_s >= 3.0;
        res_g.set_goal_streak_active(streak_on);
        res_g.set_goal_streak_badge(if streak_on {
            SharedString::from(format!("{} · {:.1}s", ext_str(li, X_STREAK_IN_GOAL), self.goal_streak_s))
        } else {
            SharedString::default()
        });

        let dev_lbl = self
            .host
            .devices()
            .input_names
            .get(self.mic_dev_idx)
            .map(|s| s.as_str())
            .unwrap_or_else(|| ui_str(li, U_SYS_DEF));
        let el_line = if self.host.has_desktop_hw() {
            format!(
                "{}: {}  ·  {}: {:.1}s  ·  {}: {}",
                ui_str(li, U_ELAPSED_WORD).trim_end_matches(':'),
                fmt_mm_ss_tenths(snap.elapsed_s),
                ui_str(li, U_VOICED_WORD).trim_end_matches(':'),
                snap.voiced_s,
                ui_str(li, U_INPUT_WORD).trim_end_matches(':'),
                dev_lbl
            )
        } else {
            format!(
                "{}: {}  ·  {}: {:.1}s",
                ui_str(li, U_ELAPSED_WORD).trim_end_matches(':'),
                fmt_mm_ss_tenths(snap.elapsed_s),
                ui_str(li, U_VOICED_WORD).trim_end_matches(':'),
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
            if active {
                res_g.set_f0_hero_str(SharedString::from(format!("{:.0} Hz", f0_show)));
                res_g.set_note_hero_str(SharedString::from(note));
            }
        } else {
            ui.set_live_pitch_pill(SharedString::from(format!("{pitch_lbl}: --")));
            if active {
                res_g.set_f0_hero_str(SharedString::from("--"));
                res_g.set_note_hero_str(SharedString::default());
            }
        }
        if snap.vtl_cm > 0.0 {
            ui.set_live_res_pill(SharedString::from(format!(
                "{res_lbl}: {:.1} cm",
                snap.vtl_cm
            )));
            if active {
                res_g.set_vtl_hero_str(SharedString::from(format!("{:.1} cm", snap.vtl_cm)));
            }
        } else {
            ui.set_live_res_pill(SharedString::from(format!("{res_lbl}: --")));
            if active {
                res_g.set_vtl_hero_str(SharedString::from("--"));
            }
        }

        let goal_pill = match self.prefs.identity.as_str() {
            "female" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_FEMALE)),
            "male" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_MALE)),
            "nonbinary" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_NB)),
            _ => format!("● {}: --", desk_str(li, DS_GOAL_LBL)),
        };
        ui.set_live_goal_pill(SharedString::from(goal_pill));

        self.sync_live_meter(ui);

        if self.mode == StudioMode::Live {
            let scale = self.chart_scale(ui);
            let (lw, lh) = live_dims(self.is_narrow_charts(ui));
            let hist_vec: Vec<LiveHistoryPoint> = self.live_hist.iter().copied().collect();
            let atmo = self.studio_atmosphere();
            let img = vga_charts::palette::with_atmosphere(atmo, || {
                vga_charts::palette::with_high_contrast(self.prefs.high_contrast, || {
                    render_live_charts_scaled(
                        &hist_vec,
                        snap,
                        &self.prefs.identity,
                        &self.prefs.lang,
                        self.prefs.dark,
                        lw,
                        lh,
                        scale,
                        false,
                    )
                })
            });
            ui.set_live_charts_image(rendered_to_slint_image(img));
        }
    }
}
