//! Real dGPU OpenGL/FemtoVG Screenshot & 60fps H.264 Showcase Video Rig for Vocal Core v3.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Launches the real `AppWindow` (`1280×860`) on Slint's `winit` + `femtovg` OpenGL backend,
//! attaches the 3-layer OpenGL pipeline (`BeforeRendering` optical caustics + `BorrowedOpenGLTexture`
//! FBOs + `AfterRendering` GPU particles), synthesizes 5 realistic formant-rich voice takes via
//! `vga_core::analyze_audio` (all 5 psychoacoustic pillars measured cleanly!), captures 17 crisp
//! dGPU PNG screenshots across every flagship screen and theme, and pipes 960 live 60fps RGBA
//! frames directly into `ffmpeg` to produce `vocal-core-v3-dgpu-showcase.mp4`.
//!
//! Usage:
//!   DRI_PRIME=1 cargo run -p vga-desktop --example render_gpu_showcase -- <out_dir>
//!   SKIP_VIDEO=1 DRI_PRIME=1 cargo run -p vga-desktop --example render_gpu_showcase -- <out_dir>

use std::cell::RefCell;
use std::f64::consts::PI;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use slint::{ComponentHandle, LogicalSize, SharedString};
use vga_app::prefs::AppPrefs;
use vga_app::session::SessionTake;
use vga_app::LIVE_SR;
use vga_charts::LiveHistoryPoint;
use vga_core::{
    analyze_audio, encode_png_rgba_mem, prepare_audio_from_pcm, LiveSnapshot, VgaResult,
};
use vga_gpu::{
    attach_gpu_renderer_with_hooks, borrowed_gl_image, detach_gpu_textures_from_ui, lock_gpu,
    GpuNotifierEvent, GpuSharedState,
};
use vga_ui::{
    studio_icon_image, AppWindow, DirtyFlags, LayoutState, MockHost, ModalState, ResultState,
    StudioController, StudioMode, ResultTab, UiPlatformProfile,
};

fn save_rgba_png(w: u32, h: u32, rgba: &[u8], path: &Path) {
    let mut opaque = rgba.to_vec();
    for px in opaque.as_chunks_mut::<4>().0 {
        px[3] = 255;
    }
    let png = encode_png_rgba_mem(&opaque, w, h).expect("encode_png_rgba_mem failed");
    std::fs::write(path, png).expect("write png failed");
}

fn spawn_ffmpeg_writer(w: u32, h: u32, out_mp4: &Path) -> Child {
    let safe_out = if out_mp4.is_relative()
        && out_mp4
            .to_str()
            .is_some_and(|s| s.starts_with('-'))
    {
        PathBuf::from(".").join(out_mp4)
    } else {
        out_mp4.to_path_buf()
    };
    Command::new("ffmpeg")
        .args([
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{w}x{h}"),
            "-r",
            "60",
            "-i",
            "-",
            "-vf",
            "crop=trunc(iw/2)*2:trunc(ih/2)*2",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "17",
            "-preset",
            "medium",
            "-movflags",
            "+faststart",
        ])
        .arg(safe_out.as_os_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("Failed to spawn ffmpeg")
}

/// Synthesize a clean, wideband formant-rich human speech signal with F1-F4 vocal tract resonances,
/// expressive intonation, breath pauses (for clean >30 dB SNR floor estimation!), and realistic
/// `/s/` sibilant bursts so `vga-core` measures ALL 5 psychoacoustic pillars cleanly!
fn synth_formant_voice_take(
    name: &str,
    base_f0: f64,
    mod_hz: f64,
    formants: [f64; 4], // [F1, F2, F3, F4] Hz
    sib_hz: f64,        // /s/ spectral center (~6500-7400 Hz)
    dur_s: f64,
) -> (Arc<VgaResult>, Arc<Vec<i16>>) {
    let sr = 44100u32;
    let n = (sr as f64 * dur_s) as usize;
    let mut pcm_f32 = vec![0.0f32; n];
    let bws = [75.0, 110.0, 150.0, 210.0];
    let fgains = [1.0, 0.72, 0.42, 0.24];

    let mut phase = 0.0f64;
    let mut rng: u64 = 0x9E37_79B9_7F4A_7C15 ^ (base_f0 as u64);
    let mut bp_y1 = 0.0f64;
    let mut bp_y2 = 0.0f64;
    let w0 = 2.0 * PI * sib_hz / sr as f64;
    let r_bp = 0.94;
    let a1 = -2.0 * r_bp * w0.cos();
    let a2 = r_bp * r_bp;

    for (i, out) in pcm_f32.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        // Leave short clean silent pauses at start, middle, and end so SNR > 32 dB!
        let in_pause = t < 0.22 || (1.58..1.84).contains(&t) || t > dur_s - 0.24;
        // Two short realistic /s/ fricative segments (0.14s each)
        let in_sib = (0.86..1.00).contains(&t) || (2.42..2.56).contains(&t);

        if in_pause {
            *out = 0.0;
            continue;
        }

        if in_sib {
            // Deterministic white noise filtered through sharp resonant /s/ bandpass
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let white = ((rng >> 33) as f64 / (u32::MAX as f64)) * 2.0 - 1.0;
            let y = 0.14 * white - a1 * bp_y1 - a2 * bp_y2;
            bp_y2 = bp_y1;
            bp_y1 = y;
            let s_env = if t < 1.5 {
                ((t - 0.86) / 0.14 * PI).sin()
            } else {
                ((t - 2.42) / 0.14 * PI).sin()
            };
            *out = (y * 0.26 * s_env).clamp(-0.85, 0.85) as f32;
            continue;
        }

        // Smooth natural intonation contour + vowel drift across phrases
        let f0 = base_f0
            + mod_hz * (2.0 * PI * 0.65 * t).sin()
            + 0.35 * mod_hz * (2.0 * PI * 1.45 * t).cos();
        phase += 2.0 * PI * f0 / sr as f64;
        if phase > 2.0 * PI * 1000.0 {
            phase -= 2.0 * PI * 1000.0;
        }

        // Gently vary F1/F2 across syllables so Vowel Space shows a crisp natural cluster
        let v_shift = (2.0 * PI * 0.85 * t).sin();
        let f_cur = [
            formants[0] * (1.0 + 0.14 * v_shift),
            formants[1] * (1.0 - 0.10 * v_shift),
            formants[2],
            formants[3],
        ];

        // Sum formant-shaped glottal harmonics up to 7.8 kHz (full wideband!)
        let max_k = ((7800.0 / f0) as usize).clamp(10, 38);
        let mut sum = 0.0f64;
        for k in 1..=max_k {
            let fk = k as f64 * f0;
            // Realistic breathy/warm glottal spectral tilt (strong H1, gentle rolloff)
            let tilt = if k == 1 {
                1.35
            } else {
                1.0 / (k as f64).powf(1.18)
            };
            // Product/sum of 4 Lorentzian vocal tract resonances
            let mut resp = 0.14;
            for j in 0..4 {
                let df = (fk - f_cur[j]) / bws[j];
                resp += fgains[j] / (1.0 + df * df);
            }
            sum += tilt * resp * (k as f64 * phase).sin();
        }
        let syll_env = 0.68 + 0.32 * (2.0 * PI * 2.2 * t).sin().abs();
        *out = (sum * 0.16 * syll_env).clamp(-0.88, 0.88) as f32;
    }

    let ad = prepare_audio_from_pcm(&pcm_f32, sr, 1, sr * 16, dur_s, "wav", "pcm_s16le")
        .expect("prepare_audio_from_pcm");
    let res = Arc::new(analyze_audio(&ad, name, name, 1.0).expect("analyze_audio"));

    // Downsample to 16kHz playback PCM for Waveform Scrubber & Play button
    let n16 = (LIVE_SR as f64 * dur_s) as usize;
    let mut pcm16 = vec![0i16; n16];
    for (i, dst) in pcm16.iter_mut().enumerate() {
        let src_idx = ((i as f64 / n16 as f64) * n as f64) as usize;
        *dst = (pcm_f32[src_idx.min(n - 1)] * 28000.0) as i16;
    }
    (res, Arc::new(pcm16))
}

fn build_demo_pitch_ribbon(phase: f32) -> Vec<f32> {
    (0..96)
        .map(|i| {
            let x = i as f32 / 95.0;
            // Smooth natural breath pause around 28%..33%
            if (0.28..0.33).contains(&x) {
                return -1.0;
            }
            // Expressive spoken melody rising cleanly from ~145 Hz through balanced into ~248 Hz Female Goal!
            let melody = 148.0
                + 96.0 * x.powf(0.85)
                + 28.0 * (x * 8.5 + phase).sin()
                + 12.0 * (x * 17.5 - phase * 1.2).cos();
            ((melody - 70.0) / 250.0).clamp(0.08, 0.92)
        })
        .collect()
}

fn build_demo_live_snapshot(clip: bool, t: f64) -> (LiveSnapshot, Vec<LiveHistoryPoint>) {
    let f0 = 218.0 + 8.0 * (t * 2.1).sin();
    let snap = LiveSnapshot {
        elapsed_s: 11.4 + t * 0.2,
        voiced_s: 9.2 + t * 0.15,
        level_rms: if clip { 0.44 } else { 0.16 + 0.05 * (t * 4.0).sin().abs() },
        cur_f0: f0,
        f0_median: 215.0,
        vtl_cm: 14.8,
        cur_female_pct: 91.2,
        overall_female_pct: 90.4,
        overall_male_pct: 9.6,
        voiced_count: 164,
        ..LiveSnapshot::default()
    };
    // Fill full 12-second window (112 samples @ 0.1s) so live graphs span edge-to-edge cleanly!
    let hist: Vec<LiveHistoryPoint> = (0..112)
        .map(|k| {
            let u = k as f64;
            LiveHistoryPoint {
                t: u * 0.102,
                f0: 196.0 + 24.0 * (u / 112.0) + 11.0 * (u * 0.14 + t).sin(),
                rms: if clip && k > 96 { 0.44 } else { 0.14 + 0.04 * (u * 0.2).sin().abs() },
                f_pct: 79.0 + 12.0 * (u / 112.0) + 2.6 * (u * 0.12).cos(),
                inst_pct: 76.0 + 15.0 * (u / 112.0) + 4.8 * (u * 0.22 + t).sin(),
            }
        })
        .collect();
    (snap, hist)
}

fn main() {
    let mut out_dir_opt: Option<PathBuf> = None;
    let mut stills_only = std::env::var("SKIP_VIDEO").is_ok_and(|v| v == "1");
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < raw_args.len() {
        match raw_args[i].as_str() {
            "-h" | "--help" => {
                println!(
                    "Usage: render_gpu_showcase [--out-dir <dir> | <dir>] [--stills-only]"
                );
                return;
            }
            "--stills-only" => stills_only = true,
            "--out-dir" => {
                i += 1;
                let dir = raw_args
                    .get(i)
                    .filter(|s| !s.trim().is_empty() && !s.starts_with('-'))
                    .expect("Missing valid directory after --out-dir");
                out_dir_opt = Some(PathBuf::from(dir));
            }
            arg if arg.starts_with('-') => {
                panic!("Unknown flag for render_gpu_showcase: {arg}");
            }
            pos => {
                out_dir_opt = Some(PathBuf::from(pos));
            }
        }
        i += 1;
    }
    let out_dir = out_dir_opt.unwrap_or_else(|| {
        std::env::temp_dir().join(format!("vocal_core_v3_showcase_{}", std::process::id()))
    });
    std::fs::create_dir_all(&out_dir).expect("create out_dir");

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("femtovg".into())
        .select()
        .expect("Failed to select winit + femtovg OpenGL backend");

    let ui = AppWindow::new().expect("AppWindow::new");
    ui.window().set_size(LogicalSize::new(1280.0, 860.0));
    ui.set_app_icon(studio_icon_image(64));
    ui.global::<LayoutState>().set_use_native_frame(false);

    let gpu_shared = Arc::new(Mutex::new(GpuSharedState::default()));
    {
        let mut g = lock_gpu(&gpu_shared);
        g.core_fbo_size = 768;
    }
    let uw_teardown = ui.as_weak();
    attach_gpu_renderer_with_hooks(ui.window(), Arc::clone(&gpu_shared), move |ev| {
        if matches!(ev, GpuNotifierEvent::Teardown) {
            if let Some(u) = uw_teardown.upgrade() {
                detach_gpu_textures_from_ui(&u);
            }
        }
    })
    .expect("attach_gpu_renderer_with_hooks failed");

    // Synthesize 5 progressive formant-rich voice takes through real vga-core DSP!
    let (t1, pcm1) = synth_formant_voice_take(
        "take_01_warmup.wav",
        152.0,
        10.0,
        [520.0, 1460.0, 2540.0, 3560.0],
        5400.0,
        3.2,
    );
    let (t2, pcm2) = synth_formant_voice_take(
        "take_02_brighter.wav",
        178.0,
        11.0,
        [570.0, 1620.0, 2720.0, 3820.0],
        6100.0,
        3.3,
    );
    let (t3, pcm3) = synth_formant_voice_take(
        "take_03_resonance.wav",
        198.0,
        12.0,
        [615.0, 1780.0, 2860.0, 3980.0],
        6700.0,
        3.4,
    );
    let (t4, pcm4) = synth_formant_voice_take(
        "take_04_steady.wav",
        212.0,
        11.0,
        [640.0, 1840.0, 2940.0, 4080.0],
        7000.0,
        3.5,
    );
    let (t5, pcm5) = synth_formant_voice_take(
        "studio_breakthrough.wav",
        224.0,
        12.0,
        [660.0, 1920.0, 3020.0, 4180.0],
        7250.0,
        3.6,
    );
    println!(
        "Synthesized breakthrough take: F0={:.1}Hz VTL={:.1}cm Sib={:.0}Hz SNR={:.1}dB Female={:.1}%",
        t5.f0_median, t5.vtl_cm, t5.sibilant_cog_hz, t5.snr_db, t5.female_pct
    );

    let prefs = AppPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        expl: "combined".to_string(),
        dark: true,
        accent_variant: "prism".to_string(),
        glow_intensity: "vivid".to_string(),
        ..AppPrefs::default()
    };
    let mut ctrl = StudioController::new(MockHost::new(UiPlatformProfile::Desktop), prefs);
    ctrl.init_ui(&ui);

    for (r, p, dt) in [
        (&t1, &pcm1, "2026-12-25 18:04"),
        (&t2, &pcm2, "2026-12-25 18:10"),
        (&t3, &pcm3, "2026-12-25 18:16"),
        (&t4, &pcm4, "2026-12-25 18:22"),
        (&t5, &pcm5, "2026-12-25 18:28"),
    ] {
        ctrl.take_ring.push_take(SessionTake {
            res: Arc::clone(r),
            proc_ms: 38.0,
            analysis_date: dt.to_string(),
            analysis_stamp: "20261225_182800".to_string(),
            pcm_raw: Some(Arc::clone(p)),
            pcm_boost: Some(Arc::clone(p)),
            sr: LIVE_SR,
            cached_audio: None,
        });
    }
    ctrl.set_result_arc(Arc::clone(&t5));
    ctrl.proc_ms = 38.0;
    ctrl.analysis_date = "2026-12-25 18:28:00".to_string();
    ctrl.analysis_stamp = "20261225_182800".to_string();
    ctrl.pcm_raw = Some(Arc::clone(&pcm5));
    ctrl.pcm_boost = Some(Arc::clone(&pcm5));
    ctrl.pcm_sr = LIVE_SR;
    ctrl.play_pos_s = 1.18;
    ctrl.anim_result_t = 1.0;

    let (snap0, hist0) = build_demo_live_snapshot(false, 0.0);
    ctrl.live_snap = snap0;
    ctrl.live_hist = hist0.into_iter().collect();
    ctrl.display_rms = 0.18;
    ctrl.display_peak = 0.62;
    ctrl.motion.scene.pitch_ribbon_samples = build_demo_pitch_ribbon(0.0);

    let main_res = Arc::clone(&t5);
    let ctrl_rc = Rc::new(RefCell::new(ctrl));
    let ffmpeg_child: Arc<Mutex<Option<(Child, u32, u32)>>> = Arc::new(Mutex::new(None));
    let ffmpeg_child_cleanup = Arc::clone(&ffmpeg_child);
    let stage = Arc::new(AtomicUsize::new(0));
    let frame_idx = Arc::new(AtomicU32::new(0));
    let video_warmup = Rc::new(RefCell::new(0u32));
    let bound_gpu = Rc::new(RefCell::new(false));
    let bound_starmap_tex: Rc<RefCell<Option<(u32, u32, u32)>>> = Rc::new(RefCell::new(None));
    let waiting_capture = Arc::new(AtomicBool::new(false));

    let out_dir_rc = Rc::new(out_dir);
    let weak = ui.as_weak();
    let gpu_rc = Arc::clone(&gpu_shared);

    let sync_fbo_dims_and_scene =
        |w: &AppWindow, c: &mut StudioController<MockHost>, gpu: &Mutex<GpuSharedState>| {
            c.sync_motion_inputs(w);
            let sf = w.window().scale_factor().max(0.5);
            let sm_lw = w.get_starmap_logical_w().max(320.0);
            let sm_lh = w.get_starmap_logical_h().max(120.0);
            let sm_w = (sm_lw * sf).round().clamp(320.0, 3840.0) as u32;
            let sm_h = (sm_lh * sf).round().clamp(120.0, 1024.0) as u32;
            let mut g = lock_gpu(gpu);
            g.starmap_desired_size = (sm_w, sm_h);
            g.starmap_logical_h = sm_lh;
            g.render_pitch_ribbon = c.focus_mode;
            g.render_starmap = w.get_starmap_visible();
            g.scene = c.motion.scene.clone();
        };

    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
        let Some(w) = weak.upgrade() else {
            return;
        };
        if waiting_capture.load(Ordering::Acquire) {
            return;
        }

        let (gpu_ready, core_tex, rib_tex, star_tex, renderer_name) = {
            let g = lock_gpu(&gpu_rc);
            (
                g.active_gpu,
                g.core_tex,
                g.pitch_ribbon_tex,
                g.starmap_tex,
                g.renderer_name.clone(),
            )
        };
        if !gpu_ready {
            w.window().request_redraw();
            return;
        }
        if !*bound_gpu.borrow() {
            println!("=== Vocal Core v3 dGPU Renderer Active: {renderer_name} ===");
            let res_g = w.global::<ResultState>();
            if let Some(ci) = core_tex.and_then(borrowed_gl_image) {
                res_g.set_core_image(ci.clone());
                res_g.set_mini_core_image(ci);
            }
            if let Some(ri) = rib_tex.and_then(borrowed_gl_image) {
                res_g.set_pitch_ribbon_image(ri);
            }
            if let Some(si) = star_tex.and_then(borrowed_gl_image) {
                res_g.set_journey_sky_image(si);
                *bound_starmap_tex.borrow_mut() = star_tex;
                if let Some((tex_id, _, _)) = star_tex {
                    lock_gpu(&gpu_rc).bound_starmap_tex_id = tex_id;
                }
            }
            vga_ui::set_theme_gpu_atmosphere(&w, true);
            ctrl_rc.borrow_mut().gpu_managed_canvases = true;
            *bound_gpu.borrow_mut() = true;
            w.window().request_redraw();
            return;
        }

        if star_tex.is_some() && *bound_starmap_tex.borrow() != star_tex {
            if let Some(si) = star_tex.and_then(borrowed_gl_image) {
                w.global::<ResultState>().set_journey_sky_image(si);
                *bound_starmap_tex.borrow_mut() = star_tex;
                if let Some((tex_id, _, _)) = star_tex {
                    lock_gpu(&gpu_rc).bound_starmap_tex_id = tex_id;
                }
            }
        }

        let cur_stage = stage.load(Ordering::Acquire);
        let cur_f = frame_idx.load(Ordering::Acquire);

        // ═══════════════════════════════════════════════════════════════════════
        // STAGE 0..17: 18 Real dGPU OpenGL Still Screenshots
        // ═══════════════════════════════════════════════════════════════════════
        const STILL_SHOTS: usize = 18;
        if cur_stage < STILL_SHOTS {
            let shot = cur_stage;
            if cur_f == 0 {
                let mut c = ctrl_rc.borrow_mut();
                // Full clean slate before EVERY shot (zero state leak!)
                w.global::<ModalState>().invoke_close_all();
                w.set_drop_hover(false);
                c.prefs.dark = true;
                c.prefs.accent_variant = "prism".to_string();
                c.prefs.high_contrast = false;
                c.prefs.glow_intensity = "vivid".to_string();
                c.prefs.compact_density = false;
                c.prefs.compact_hero = false;
                c.prefs.inspector_open = false;
                c.focus_mode = false;
                c.show_journey_sky = true;
                c.hovered_pillar = None;
                c.hovered_journey_take = None;
                c.goal_streak_s = 0.0;
                c.breakthrough_active = false;
                c.live_active_flag = false;
                c.motion.reset_transient_state();
                c.motion.set_focus_mode(false);
                vga_ui::set_theme_alert_blend(&w, 0.0);
                w.global::<ResultState>().set_clip_alert_active(false);
                w.global::<ResultState>().set_goal_streak_active(false);
                w.global::<ResultState>().set_goal_streak_badge(SharedString::default());
                w.global::<ResultState>().set_hovered_pillar_idx(-1);

                // Restore full analyzed result for shots 1+; keep pure empty state for shot 0!
                if shot == 0 {
                    c.result = None;
                    c.mode = StudioMode::Welcome;
                    c.active_tab = ResultTab::Overview;
                } else {
                    c.result = Some(Arc::clone(&main_res));
                }

                match shot {
                    0 => {}
                    1 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.hovered_pillar = Some(0);
                    }
                    2 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.prefs.inspector_open = true;
                    }
                    3 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.breakthrough_active = true;
                        c.goal_streak_s = 4.2;
                    }
                    4 => {
                        c.mode = StudioMode::Result;
                        c.focus_mode = true;
                        c.motion.set_focus_mode(true);
                        c.goal_streak_s = 4.6;
                    }
                    5 => {
                        c.prefs.dark = false;
                        c.mode = StudioMode::Result;
                        c.focus_mode = true;
                        c.motion.set_focus_mode(true);
                        c.goal_streak_s = 3.8;
                    }
                    6 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Journey;
                        c.hovered_journey_take = Some(4);
                    }
                    7 => {
                        c.mode = StudioMode::Live;
                        let (snap_c, hist_c) = build_demo_live_snapshot(true, 1.4);
                        c.live_snap = snap_c;
                        c.live_hist = hist_c.into_iter().collect();
                        c.display_rms = 0.44;
                        c.display_peak = 0.99;
                    }
                    8 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Coaching;
                    }
                    9 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Pitch;
                    }
                    10 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Resonance;
                    }
                    11 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Details;
                        c.play_pos_s = 0.72;
                    }
                    12 => {
                        c.mode = StudioMode::Settings;
                    }
                    13 => {
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.open_cmd_palette(&w);
                    }
                    14 => {
                        c.prefs.dark = false;
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.prefs.inspector_open = true;
                    }
                    15 => {
                        c.prefs.accent_variant = "velvet".to_string();
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.prefs.inspector_open = true;
                    }
                    16 => {
                        c.prefs.high_contrast = true;
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.prefs.inspector_open = true;
                    }
                    _ => {
                        c.prefs.dark = false;
                        c.prefs.high_contrast = true;
                        c.mode = StudioMode::Result;
                        c.active_tab = ResultTab::Overview;
                        c.prefs.inspector_open = true;
                    }
                }

                c.dirty = DirtyFlags::ALL;
                c.sync_to_ui(&w);

                // Post-sync deterministic showcase refinements
                if shot == 0 {
                    w.global::<ResultState>().set_takes_count(0);
                } else if shot == 1 {
                    w.global::<ResultState>().set_hovered_pillar_idx(0);
                } else if shot == 3 {
                    w.global::<ResultState>().set_goal_streak_active(true);
                    w.global::<ResultState>()
                        .set_goal_streak_badge(SharedString::from("In Goal · 4.2s"));
                } else if shot == 4 || shot == 5 {
                    let s_lbl = if shot == 4 { "In Goal · 4.6s" } else { "In Goal · 3.8s" };
                    w.global::<ResultState>().set_goal_streak_active(true);
                    w.global::<ResultState>().set_goal_streak_badge(SharedString::from(s_lbl));
                    c.motion.scene.pitch_ribbon_samples = build_demo_pitch_ribbon(0.35);
                } else if shot == 7 {
                    c.sync_live_views(&w);
                    c.sync_live_meter(&w);
                    // Showcase active live recording state + full crimson clipping alert!
                    w.set_live_active(true);
                    w.set_live_status_line(SharedString::from(
                        "Listening… speak naturally into your microphone",
                    ));
                    w.set_meter_status_text(SharedString::from("Mic: Clipping!"));
                    w.set_meter_status_kind(3);
                }

                c.sync_motion_inputs(&w);
                c.motion.snap_settled();
                if shot == 0 {
                    c.motion.scene.has_result = false;
                    c.motion.scene.satellites.clear();
                    c.motion.scene.voice_energy = 0.24;
                } else if shot == 3 {
                    c.motion.scene.record_flare = 0.88;
                    c.motion.scene.voice_energy = 0.72;
                } else if shot == 4 || shot == 5 {
                    c.motion.scene.record_flare = 0.82;
                    c.motion.scene.voice_energy = 0.66;
                    c.motion.scene.pitch_ribbon_samples = build_demo_pitch_ribbon(0.35);
                } else if shot == 6 {
                    c.motion.scene.time_secs = 2.65;
                    for st in &mut c.motion.scene.stars {
                        st.hovered = st.index == 4;
                    }
                } else if shot == 7 {
                    c.motion.scene.live_active = true;
                    c.motion.scene.clip_alert = true;
                    c.motion.scene.alert_blend = 1.0;
                    c.motion.scene.alert_agitation = 0.96;
                    c.motion.scene.record_flare = 0.0;
                    c.motion.scene.voice_energy = 1.15;
                    c.motion.scene.time_secs = 2.42;
                    vga_ui::set_theme_alert_blend(&w, 1.0);
                    w.global::<ResultState>().set_clip_alert_active(true);
                } else {
                    c.motion.scene.voice_energy = 0.42;
                }
                sync_fbo_dims_and_scene(&w, &mut c, &gpu_rc);
                if shot == 0 {
                    lock_gpu(&gpu_rc).scene.satellites.clear();
                } else if shot == 7 {
                    let mut g = lock_gpu(&gpu_rc);
                    g.scene.live_active = true;
                    g.scene.record_flare = 0.0;
                    g.scene.alert_blend = 1.0;
                    g.scene.alert_agitation = 0.96;
                }
                frame_idx.store(1, Ordering::Release);
                w.window().request_redraw();
                return;
            }

            // Wait 28 frames (~450ms) so all 220ms Slint GlassSurface/Theme/Inspector transitions finish!
            if cur_f < 28 {
                let mut c = ctrl_rc.borrow_mut();
                if shot == 3 && cur_f == 14 {
                    let orig = [w.get_orb_center_x(), w.get_orb_center_y()];
                    let dest = [w.get_rail_journey_x(), w.get_rail_journey_y()];
                    c.motion.trigger_breakthrough(orig, dest, true);
                    for _ in 0..27 {
                        c.motion.step(1.0 / 60.0);
                    }
                    c.motion.scene.record_flare = 0.88;
                } else if shot == 4 || shot == 5 {
                    c.motion.scene.pitch_ribbon_samples = build_demo_pitch_ribbon(0.35);
                    c.motion.scene.record_flare = 0.82;
                } else if shot == 7 {
                    c.motion.scene.live_active = true;
                    c.motion.scene.alert_blend = 1.0;
                    c.motion.scene.alert_agitation = 0.96;
                    c.motion.scene.record_flare = 0.0;
                    vga_ui::set_theme_alert_blend(&w, 1.0);
                    w.global::<ResultState>().set_clip_alert_active(true);
                } else if shot == 0 {
                    c.motion.scene.has_result = false;
                }
                sync_fbo_dims_and_scene(&w, &mut c, &gpu_rc);
                if shot == 0 {
                    lock_gpu(&gpu_rc).scene.satellites.clear();
                } else if shot == 7 {
                    let mut g = lock_gpu(&gpu_rc);
                    g.scene.live_active = true;
                    g.scene.record_flare = 0.0;
                    g.scene.alert_blend = 1.0;
                    g.scene.alert_agitation = 0.96;
                }
                frame_idx.store(cur_f + 1, Ordering::Release);
                w.window().request_redraw();
                return;
            }

            let names = [
                "01-living-sanctuary-welcome.png",
                "02-overview-obsidian-dark.png",
                "03-overview-inspector-open.png",
                "04-gold-breakthrough-shockwave.png",
                "05-focus-mirror-dark.png",
                "06-focus-mirror-light.png",
                "07-voice-journey-observatory.png",
                "08-live-studio-clip-alert.png",
                "09-coaching-dark.png",
                "10-pitch-trend-dark.png",
                "11-resonance-dark.png",
                "12-details-calipers-dark.png",
                "13-settings-full-dark.png",
                "14-command-palette-dark.png",
                "15-porcelain-light-overview.png",
                "16-velvet-atmosphere-dark.png",
                "17-high-contrast-aaa-dark.png",
                "17b-high-contrast-aaa-light.png",
            ];
            let path = out_dir_rc.join(names[shot]);
            let wait_flag = Arc::clone(&waiting_capture);
            let st_arc = Arc::clone(&stage);
            let f_arc = Arc::clone(&frame_idx);
            wait_flag.store(true, Ordering::Release);
            lock_gpu(&gpu_rc).capture_next_frame = Some(Box::new(move |cw, ch, rgba| {
                save_rgba_png(cw, ch, &rgba, &path);
                println!("Captured dGPU still: {} ({cw}x{ch})", path.display());
                st_arc.fetch_add(1, Ordering::AcqRel);
                f_arc.store(0, Ordering::Release);
                wait_flag.store(false, Ordering::Release);
            }));
            w.window().request_redraw();
            return;
        }

        // ═══════════════════════════════════════════════════════════════════════
        // STAGE 17: 60fps Showcase Video (960 real dGPU frames = 16.0 seconds)
        // ═══════════════════════════════════════════════════════════════════════
        if stills_only {
            let _ = slint::quit_event_loop();
            return;
        }
        const TOTAL_VIDEO_FRAMES: u32 = 960;
        const VIDEO_WARMUP: u32 = 24;
        if cur_f >= TOTAL_VIDEO_FRAMES {
            if let Some((mut child, _, _)) = ffmpeg_child.lock().unwrap().take() {
                drop(child.stdin.take());
                let status = child.wait().expect("wait ffmpeg");
                assert!(status.success(), "ffmpeg exited with {status}");
                println!("=== Vocal Core v3 60fps dGPU Video Finished: {status} ===");
            }
            let _ = slint::quit_event_loop();
            return;
        }

        // Warm up back to pure Living Sanctuary Welcome before frame 0 enters ffmpeg
        {
            let mut wu = video_warmup.borrow_mut();
            if cur_f == 0 && *wu < VIDEO_WARMUP {
                let mut c = ctrl_rc.borrow_mut();
                if *wu == 0 {
                    w.global::<ModalState>().invoke_close_all();
                    w.set_drop_hover(false);
                    c.prefs.dark = true;
                    c.prefs.accent_variant = "prism".to_string();
                    c.prefs.high_contrast = false;
                    c.prefs.inspector_open = false;
                    c.focus_mode = false;
                    c.result = None;
                    c.mode = StudioMode::Welcome;
                    c.active_tab = ResultTab::Overview;
                    c.hovered_pillar = None;
                    c.hovered_journey_take = None;
                    c.goal_streak_s = 0.0;
                    c.breakthrough_active = false;
                    c.motion.reset_transient_state();
                    c.motion.set_focus_mode(false);
                    c.dirty = DirtyFlags::ALL;
                    c.sync_to_ui(&w);
                    w.global::<ResultState>().set_takes_count(0);
                    vga_ui::set_theme_alert_blend(&w, 0.0);
                    w.global::<ResultState>().set_clip_alert_active(false);
                    w.global::<ResultState>().set_goal_streak_active(false);
                    w.global::<ResultState>().set_goal_streak_badge(SharedString::default());
                    c.sync_motion_inputs(&w);
                    c.motion.snap_settled();
                    c.motion.scene.has_result = false;
                }
                sync_fbo_dims_and_scene(&w, &mut c, &gpu_rc);
                lock_gpu(&gpu_rc).scene.satellites.clear();
                *wu += 1;
                w.window().request_redraw();
                return;
            }
        }

        let t = cur_f as f32 / 60.0;
        {
            let mut c = ctrl_rc.borrow_mut();

            if cur_f == 45 {
                // 0.75s: Magnetic audio-drop portal dust sweeps in with dragged filename badge
                w.global::<ModalState>()
                    .set_drop_filename(SharedString::from("studio_breakthrough.wav"));
                w.set_drop_hover(true);
                c.motion.set_drop_hover(true);
            } else if cur_f == 102 {
                // 1.70s: File dropped -> Overview Horizon ignites!
                w.set_drop_hover(false);
                w.global::<ModalState>()
                    .set_drop_filename(SharedString::default());
                c.motion.set_drop_hover(false);
                c.result = Some(Arc::clone(&main_res));
                c.mode = StudioMode::Result;
                c.active_tab = ResultTab::Overview;
                c.dirty = DirtyFlags::ALL;
                c.sync_to_ui(&w);
            } else if cur_f == 150 {
                c.set_pillar_hover(Some(0), &w);
            } else if cur_f == 195 {
                c.set_pillar_hover(Some(1), &w);
                c.prefs.inspector_open = true;
                c.dirty = DirtyFlags::PREFS;
                c.sync_to_ui(&w);
            } else if cur_f == 255 {
                // 4.25s: Champagne Gold Breakthrough Shockwave + Supernova Comet -> ✦ Journey!
                c.set_pillar_hover(None, &w);
                c.prefs.inspector_open = false;
                c.breakthrough_active = true;
                c.goal_streak_s = 4.2;
                c.dirty = DirtyFlags::PREFS;
                c.sync_to_ui(&w);
                w.global::<ResultState>().set_goal_streak_active(true);
                w.global::<ResultState>()
                    .set_goal_streak_badge(SharedString::from("In Goal · 4.2s"));
                let orig = [w.get_orb_center_x(), w.get_orb_center_y()];
                let dest = [w.get_rail_journey_x(), w.get_rail_journey_y()];
                c.motion.trigger_breakthrough(orig, dest, true);
            } else if cur_f == 370 {
                // 6.16s: Live Studio + Full-Chrome Crimson Clipping Alert & Hectic Core!
                c.mode = StudioMode::Live;
                c.breakthrough_active = false;
                c.goal_streak_s = 0.0;
                c.motion.reset_transient_state();
                w.global::<ResultState>().set_goal_streak_active(false);
                let (sn, hs) = build_demo_live_snapshot(true, t as f64);
                c.live_snap = sn;
                c.live_hist = hs.into_iter().collect();
                c.display_rms = 0.44;
                c.display_peak = 0.99;
                c.dirty = DirtyFlags::PREFS.union(DirtyFlags::LIVE);
                c.sync_to_ui(&w);
                c.sync_live_views(&w);
                c.sync_live_meter(&w);
                w.set_live_active(true);
                w.set_live_status_line(SharedString::from(
                    "Listening… speak naturally into your microphone",
                ));
                w.set_meter_status_text(SharedString::from("Mic: Clipping!"));
                w.set_meter_status_kind(3);
                c.motion.trigger_clip_alert(true);
            } else if cur_f == 426 {
                // 7.10s: Clipping recovers smoothly via spring physics!
                c.motion.trigger_clip_alert(false);
                c.display_rms = 0.16;
                c.display_peak = 0.56;
                c.sync_live_meter(&w);
                w.set_meter_status_text(SharedString::from("Mic: Good"));
                w.set_meter_status_kind(1);
            } else if cur_f == 480 {
                // 8.00s: Enter Focus Practice Mirror (F) in Obsidian Dark!
                c.motion.reset_transient_state();
                c.mode = StudioMode::Result;
                c.focus_mode = true;
                c.motion.set_focus_mode(true);
                c.goal_streak_s = 3.8;
                c.dirty = DirtyFlags::PREFS.union(DirtyFlags::LIVE);
                c.sync_to_ui(&w);
                w.global::<ResultState>().set_goal_streak_active(true);
                w.global::<ResultState>()
                    .set_goal_streak_badge(SharedString::from("In Goal · 3.8s"));
            } else if cur_f == 565 {
                // 9.42s: Smooth live Obsidian -> Porcelain Paperweight Light crossfade INSIDE Focus Mirror!
                c.prefs.dark = false;
                c.dirty = DirtyFlags::PREFS;
                c.sync_to_ui(&w);
                w.global::<ResultState>().set_goal_streak_active(true);
            } else if cur_f == 640 {
                // 10.67s: Voice Journey (✦) 1:1 Physical-Pixel Reactive Observatory Sky (Obsidian Dark!)
                c.motion.reset_transient_state();
                c.prefs.dark = true;
                c.focus_mode = false;
                c.motion.set_focus_mode(false);
                c.mode = StudioMode::Result;
                c.active_tab = ResultTab::Journey;
                c.hovered_journey_take = Some(4);
                c.dirty = DirtyFlags::PREFS.union(DirtyFlags::RESULT_MODELS);
                c.sync_to_ui(&w);
            } else if cur_f == 730 {
                // 12.16s: Spotlight Take #2 inside Observatory Sky
                c.hovered_journey_take = Some(1);
            } else if cur_f == 815 {
                // 13.58s: Full-Stage Optical Settings — cycle Studio Atmospheres live!
                c.hovered_journey_take = None;
                c.mode = StudioMode::Settings;
                c.prefs.accent_variant = "aurora".to_string();
                c.dirty = DirtyFlags::PREFS;
                c.sync_to_ui(&w);
            } else if cur_f == 860 {
                c.prefs.accent_variant = "velvet".to_string();
                c.dirty = DirtyFlags::PREFS;
                c.sync_to_ui(&w);
            } else if cur_f == 900 {
                // 15.0s: Finale — Porcelain Paper Light Overview with Prism Atmosphere + Inspector!
                c.prefs.accent_variant = "prism".to_string();
                c.prefs.dark = false;
                c.mode = StudioMode::Result;
                c.active_tab = ResultTab::Overview;
                c.prefs.inspector_open = true;
                c.dirty = DirtyFlags::PREFS.union(DirtyFlags::CHARTS);
                c.sync_to_ui(&w);
            }

            if c.focus_mode {
                c.motion.scene.pitch_ribbon_samples = build_demo_pitch_ribbon(t * 2.2);
                c.motion.scene.rms_norm = 0.55 + 0.25 * (t * 4.5).sin().abs();
                c.goal_streak_s += 1.0 / 60.0;
                if cur_f.is_multiple_of(4) {
                    w.global::<ResultState>().set_goal_streak_badge(SharedString::from(format!(
                        "In Goal · {:.1}s",
                        c.goal_streak_s
                    )));
                }
            } else if c.mode == StudioMode::Result && c.active_tab == ResultTab::Journey {
                let hov = c.hovered_journey_take;
                for st in &mut c.motion.scene.stars {
                    st.hovered = hov == Some(st.index);
                }
            }
            c.motion.set_cursor_norm(
                0.5 + (t * 0.75).sin() * 0.24,
                0.5 + (t * 0.52).cos() * 0.18,
            );
            c.motion.wake();
            c.sync_motion_inputs(&w);
            if c.mode == StudioMode::Welcome {
                c.motion.scene.has_result = false;
                c.motion.scene.satellites.clear();
            } else if c.mode == StudioMode::Live {
                c.motion.scene.live_active = true;
            }
            c.motion.step(1.0 / 60.0);
            vga_ui::set_theme_alert_blend(&w, c.motion.scene.alert_blend);
            w.global::<ResultState>().set_clip_alert_active(
                c.motion.scene.clip_alert || c.motion.scene.alert_blend > 0.2,
            );
            sync_fbo_dims_and_scene(&w, &mut c, &gpu_rc);
            if c.mode == StudioMode::Welcome {
                lock_gpu(&gpu_rc).scene.satellites.clear();
            } else if c.mode == StudioMode::Live {
                lock_gpu(&gpu_rc).scene.live_active = true;
            }
        }

        let ff_arc = Arc::clone(&ffmpeg_child);
        let out_mp4 = out_dir_rc.join("vocal-core-v3-dgpu-showcase.mp4");
        let wait_flag = Arc::clone(&waiting_capture);
        let f_arc = Arc::clone(&frame_idx);
        wait_flag.store(true, Ordering::Release);

        lock_gpu(&gpu_rc).capture_next_frame = Some(Box::new(move |cw, ch, rgba| {
            let mut ch_opt = ff_arc.lock().unwrap();
            if ch_opt.is_none() {
                *ch_opt = Some((spawn_ffmpeg_writer(cw, ch, &out_mp4), cw, ch));
            }
            if let Some((child, exp_w, exp_h)) = ch_opt.as_mut() {
                assert_eq!(
                    (cw, ch),
                    (*exp_w, *exp_h),
                    "window resized mid-video ({}x{} -> {}x{})",
                    *exp_w,
                    *exp_h,
                    cw,
                    ch
                );
                if let Some(stdin) = child.stdin.as_mut() {
                    stdin.write_all(&rgba).expect("ffmpeg stdin write failed");
                }
            }
            drop(ch_opt);
            f_arc.fetch_add(1, Ordering::AcqRel);
            wait_flag.store(false, Ordering::Release);
        }));
        w.window().request_redraw();
    });

    let _keep_timer = timer;
    ui.run().expect("ui.run");
    let leftover = ffmpeg_child_cleanup.lock().unwrap().take();
    if let Some((mut child, _, _)) = leftover {
        drop(child.stdin.take());
        let _ = child.wait();
    }
}
