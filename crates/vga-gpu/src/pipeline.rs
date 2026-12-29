//! Shader compilation and 3-layer OpenGL render passes (Layer 1 Atmosphere, Layer 2 FBOs, Layer 3 Overlay).

use std::num::NonZeroU32;
use glow::HasContext;
use vga_tokens::{
    StudioAtmosphere, GOLD_DARK, GOLD_LIGHT, HC_DARK_BALANCED, HC_DARK_FEMALE, HC_DARK_GOLD,
    HC_DARK_MALE, HC_LIGHT_BALANCED, HC_LIGHT_FEMALE, HC_LIGHT_GOLD, HC_LIGHT_MALE, RADIUS_LG,
};
use vga_ui::{
    compute_satellites_layout, goal_arc_span, observatory_goal_band_for_mode, VisualSceneState,
};

use crate::fbo::OffscreenTarget;
use crate::state::SavedGlState;
use crate::uniforms::{AtmoUniforms, CoreUniforms, OverlayUniforms, RibbonUniforms, StarmapUniforms};

pub(crate) const FULLSCREEN_VS: &str = include_str!("shaders/fullscreen.vert");
pub(crate) const ATMOSPHERE_FS: &str = include_str!("shaders/atmosphere.frag");
pub(crate) const CORE_FS: &str = include_str!("shaders/vocal_core.frag");
pub(crate) const RIBBON_FS: &str = include_str!("shaders/pitch_ribbon.frag");
pub(crate) const STARMAP_FS: &str = include_str!("shaders/starmap.frag");
pub(crate) const OVERLAY_FS: &str = include_str!("shaders/overlay.frag");

pub(crate) struct GlResources {
    pub(crate) gl: glow::Context,
    pub(crate) vao: glow::VertexArray,
    pub(crate) prog_atmosphere: glow::Program,
    pub(crate) prog_core: glow::Program,
    pub(crate) prog_ribbon: glow::Program,
    pub(crate) prog_starmap: glow::Program,
    pub(crate) prog_overlay: glow::Program,
    pub(crate) u_atmo: AtmoUniforms,
    pub(crate) u_core: CoreUniforms,
    pub(crate) u_ribbon: RibbonUniforms,
    pub(crate) u_star: StarmapUniforms,
    pub(crate) u_overlay: OverlayUniforms,
    pub(crate) core_target: OffscreenTarget,
    pub(crate) ribbon_target: OffscreenTarget,
    pub(crate) starmap_target: OffscreenTarget,
    pub(crate) max_tex_size: u32,
    /// Retired FBOs kept alive until countdown reaches 0 AND Slint has bound a newer texture.
    pub(crate) retired_targets: Vec<(u8, OffscreenTarget)>,
}

fn lerp_atmosphere_triad(
    accent_index: u32,
    dark_blend: f32,
    high_contrast: bool,
) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let atmo = StudioAtmosphere::from_index(accent_index);
    let (la, lb, lc) = atmo.triad_f32(false, high_contrast);
    let (da, db, dc) = atmo.triad_f32(true, high_contrast);
    let dm = dark_blend.clamp(0.0, 1.0);
    let lerp3 = |l: [f32; 3], d: [f32; 3]| -> [f32; 3] {
        [
            l[0] + (d[0] - l[0]) * dm,
            l[1] + (d[1] - l[1]) * dm,
            l[2] + (d[2] - l[2]) * dm,
        ]
    };
    (lerp3(la, da), lerp3(lb, db), lerp3(lc, dc))
}

fn hc_verdict_rgb(verdict_kind: i32, dark: bool) -> [f32; 3] {
    match (verdict_kind, dark) {
        (1, true) => HC_DARK_FEMALE,
        (1, false) => HC_LIGHT_FEMALE,
        (2, true) => HC_DARK_MALE,
        (2, false) => HC_LIGHT_MALE,
        (_, true) => HC_DARK_BALANCED,
        (_, false) => HC_LIGHT_BALANCED,
    }
}

pub(crate) unsafe fn compile_program(
    gl: &glow::Context,
    header: &str,
    vs_body: &str,
    fs_body: &str,
) -> Result<glow::Program, String> {
    unsafe {
        let vs = gl.create_shader(glow::VERTEX_SHADER)?;
        gl.shader_source(vs, &format!("{header}{vs_body}"));
        gl.compile_shader(vs);
        if !gl.get_shader_compile_status(vs) {
            let log = gl.get_shader_info_log(vs);
            gl.delete_shader(vs);
            return Err(format!("VS compile error: {log}"));
        }

        let fs = match gl.create_shader(glow::FRAGMENT_SHADER) {
            Ok(s) => s,
            Err(e) => {
                gl.delete_shader(vs);
                return Err(e);
            }
        };
        gl.shader_source(fs, &format!("{header}{fs_body}"));
        gl.compile_shader(fs);
        if !gl.get_shader_compile_status(fs) {
            let log = gl.get_shader_info_log(fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            return Err(format!("FS compile error: {log}"));
        }

        let prog = match gl.create_program() {
            Ok(p) => p,
            Err(e) => {
                gl.delete_shader(vs);
                gl.delete_shader(fs);
                return Err(e);
            }
        };
        gl.attach_shader(prog, vs);
        gl.attach_shader(prog, fs);
        gl.link_program(prog);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if !gl.get_program_link_status(prog) {
            let log = gl.get_program_info_log(prog);
            gl.delete_program(prog);
            return Err(format!("Program link error: {log}"));
        }
        Ok(prog)
    }
}


pub(crate) unsafe fn render_all_fbo_canvases(
    res: &GlResources,
    scene: &VisualSceneState,
    render_ribbon: bool,
    render_starmap: bool,
    starmap_logical_h: f32,
) {
    let gl = &res.gl;
    let mood_mix = if scene.has_result || scene.live_active {
        1.0f32
    } else {
        0.0f32
    };
    unsafe {
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::STENCIL_TEST);
        gl.disable(glow::BLEND);
        gl.color_mask(true, true, true, true);
        gl.bind_vertex_array(Some(res.vao));

        // 1. Vocal Resonance Core FBO
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(res.core_target.fbo));
        gl.viewport(
            0,
            0,
            res.core_target.width as i32,
            res.core_target.height as i32,
        );
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.use_program(Some(res.prog_core));
        let uc = &res.u_core;
        gl.uniform_1_f32(uc.u_time.as_ref(), scene.time_secs);
        gl.uniform_1_f32(uc.u_energy.as_ref(), scene.voice_energy);
        gl.uniform_1_f32(uc.u_mood.as_ref(), scene.voice_mood);
        gl.uniform_1_f32(uc.u_mood_mix.as_ref(), mood_mix);
        gl.uniform_1_f32(uc.u_dark.as_ref(), scene.dark_blend);
        gl.uniform_1_f32(uc.u_hc.as_ref(), if scene.high_contrast { 1.0 } else { 0.0 });
        gl.uniform_1_f32(uc.u_record.as_ref(), scene.record_flare);
        gl.uniform_1_f32(uc.u_in_goal.as_ref(), if scene.in_goal { 1.0 } else { 0.0 });
        gl.uniform_1_f32(uc.u_goal_arc.as_ref(), goal_arc_span(scene));
        gl.uniform_1_f32(
            uc.u_live.as_ref(),
            if scene.live_active { 1.0 } else { 0.0 },
        );
        gl.uniform_1_f32(
            uc.u_analyzing.as_ref(),
            if scene.analyzing { 1.0 } else { 0.0 },
        );
        gl.uniform_1_f32(uc.u_alert.as_ref(), scene.alert_blend);
        gl.uniform_1_f32(uc.u_alert_ag.as_ref(), scene.alert_agitation);
        let (atmo_a, atmo_b, atmo_c) =
            lerp_atmosphere_triad(scene.accent_index, scene.dark_blend, scene.high_contrast);
        gl.uniform_3_f32(uc.u_atmo_a.as_ref(), atmo_a[0], atmo_a[1], atmo_a[2]);
        gl.uniform_3_f32(uc.u_atmo_b.as_ref(), atmo_b[0], atmo_b[1], atmo_b[2]);
        gl.uniform_3_f32(uc.u_atmo_c.as_ref(), atmo_c[0], atmo_c[1], atmo_c[2]);
        let sat = compute_satellites_layout(scene);
        let (sat_cnt, sat_pos, mut sat_col, any_hover) =
            (sat.count, sat.pos_rad, sat.color_hi, sat.any_hover);
        if scene.high_contrast {
            for (i, s) in scene.satellites.iter().take(5).enumerate() {
                let hc_rgb = if !s.measured {
                    if scene.dark_mode {
                        [0.71, 0.75, 0.82]
                    } else {
                        [0.22, 0.25, 0.33]
                    }
                } else if s.alignment >= 0.62 {
                    hc_verdict_rgb(1, scene.dark_mode)
                } else if s.alignment <= 0.38 {
                    hc_verdict_rgb(2, scene.dark_mode)
                } else {
                    hc_verdict_rgb(3, scene.dark_mode)
                };
                sat_col[i * 4] = hc_rgb[0];
                sat_col[i * 4 + 1] = hc_rgb[1];
                sat_col[i * 4 + 2] = hc_rgb[2];
            }
        }
        gl.uniform_1_i32(uc.u_sat_count.as_ref(), sat_cnt);
        gl.uniform_4_f32_slice(uc.u_sat_pos.as_ref(), &sat_pos);
        gl.uniform_4_f32_slice(uc.u_sat_col.as_ref(), &sat_col);
        gl.uniform_1_f32(uc.u_any_hover.as_ref(), any_hover);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        // Regenerate mipmaps for crisp 8x-24x downscaling into 36-44px sidebar mini-core & 88px verdict core
        gl.bind_texture(glow::TEXTURE_2D, Some(res.core_target.tex));
        gl.generate_mipmap(glow::TEXTURE_2D);

        // 2. Focus Live Pitch Ribbon FBO (rendered when Focus Mirror is open or initial warmup)
        if render_ribbon {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(res.ribbon_target.fbo));
            gl.viewport(
                0,
                0,
                res.ribbon_target.width as i32,
                res.ribbon_target.height as i32,
            );
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.use_program(Some(res.prog_ribbon));
            let ur = &res.u_ribbon;
            let mut norm_samples = [-1.0f32; 64];
            let src_len = scene.pitch_ribbon_samples.len();
            if src_len >= 2 {
                for (i, dst) in norm_samples.iter_mut().enumerate() {
                    let idx = (i * (src_len - 1)) / 63;
                    let raw = scene.pitch_ribbon_samples[idx.min(src_len - 1)];
                    *dst = if raw.is_finite() && raw >= 0.0 {
                        raw.clamp(0.0, 1.0)
                    } else {
                        -1.0
                    };
                }
            } else {
                // Graceful resting harmonic wave when idle (frozen in High Contrast), matching tiny-skia
                let [lo, hi] = scene.pitch_goal_band;
                let mid_y = (lo + hi) * 0.5;
                let phase_t = if scene.high_contrast { 0.0 } else { scene.time_secs };
                for (i, dst) in norm_samples.iter_mut().enumerate() {
                    let u = i as f32 / 63.0;
                    let wave = (u * std::f32::consts::TAU * 2.0 + phase_t * 1.4).sin() * 0.08
                        + (u * std::f32::consts::TAU * 4.0 - phase_t * 0.9).cos() * 0.03;
                    *dst = (mid_y + wave).clamp(0.08, 0.92);
                }
            }
            gl.uniform_1_f32(ur.u_time.as_ref(), scene.time_secs);
            gl.uniform_1_f32(ur.u_dark.as_ref(), scene.dark_blend);
            gl.uniform_1_f32(ur.u_hc.as_ref(), if scene.high_contrast { 1.0 } else { 0.0 });
            gl.uniform_1_f32(ur.u_record.as_ref(), scene.record_flare);
            gl.uniform_1_f32(ur.u_alert.as_ref(), scene.alert_blend);
            let rib_asp = (res.ribbon_target.width as f32 / res.ribbon_target.height.max(1) as f32)
                .clamp(2.5, 14.0);
            gl.uniform_1_f32(ur.u_aspect.as_ref(), rib_asp);
            gl.uniform_1_f32(ur.u_goal_mode.as_ref(), scene.goal_mode as f32);
            gl.uniform_2_f32(
                ur.u_goal_band.as_ref(),
                scene.pitch_goal_band[0],
                scene.pitch_goal_band[1],
            );
            gl.uniform_1_f32_slice(ur.u_samples.as_ref(), &norm_samples);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }

        // 3. 1:1 Physical-Pixel Voice Journey Observatory Sky FBO
        if render_starmap {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(res.starmap_target.fbo));
            gl.viewport(
                0,
                0,
                res.starmap_target.width as i32,
                res.starmap_target.height as i32,
            );
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.use_program(Some(res.prog_starmap));
            let us = &res.u_star;
            let scnt = scene.stars.len().min(16);
            let mut spos = [0.0f32; 16 * 4];
            let mut scol = [0.0f32; 16 * 4];
            for (i, st) in scene.stars.iter().take(16).enumerate() {
                spos[i * 4] = st.x;
                spos[i * 4 + 1] = 1.0 - st.y;
                spos[i * 4 + 2] = st.size;
                let mut flags = 0.0f32;
                if st.in_goal {
                    flags += 1.0;
                }
                if st.is_baseline {
                    flags += 2.0;
                }
                spos[i * 4 + 3] = flags;
                let rgb = if st.in_goal {
                    if scene.high_contrast {
                        if scene.dark_mode {
                            HC_DARK_GOLD
                        } else {
                            HC_LIGHT_GOLD
                        }
                    } else if scene.dark_mode {
                        GOLD_DARK
                    } else {
                        GOLD_LIGHT
                    }
                } else if scene.high_contrast {
                    hc_verdict_rgb(st.verdict_kind, scene.dark_mode)
                } else {
                    st.rgb
                };
                scol[i * 4] = rgb[0];
                scol[i * 4 + 1] = rgb[1];
                scol[i * 4 + 2] = rgb[2];
                scol[i * 4 + 3] = if st.hovered || st.is_active { 1.38 } else { 1.0 };
            }
            gl.uniform_2_f32(
                us.u_res.as_ref(),
                res.starmap_target.width as f32,
                res.starmap_target.height as f32,
            );
            gl.uniform_1_f32(us.u_aspect.as_ref(), scene.starmap_aspect.clamp(1.2, 10.0));
            let corner_frac = ((RADIUS_LG - 1.0).max(0.0)) / starmap_logical_h.max(120.0);
            gl.uniform_1_f32(us.u_corner_frac.as_ref(), corner_frac);
            gl.uniform_1_f32(us.u_time.as_ref(), scene.time_secs);
            gl.uniform_1_f32(us.u_dark.as_ref(), scene.dark_blend);
            gl.uniform_1_f32(us.u_hc.as_ref(), if scene.high_contrast { 1.0 } else { 0.0 });
            gl.uniform_3_f32(us.u_atmo_a.as_ref(), atmo_a[0], atmo_a[1], atmo_a[2]);
            gl.uniform_3_f32(us.u_atmo_b.as_ref(), atmo_b[0], atmo_b[1], atmo_b[2]);
            gl.uniform_1_f32(us.u_energy.as_ref(), scene.voice_energy);
            gl.uniform_1_f32(us.u_record.as_ref(), scene.record_flare);
            gl.uniform_1_f32(us.u_alert.as_ref(), scene.alert_blend);
            gl.uniform_1_f32(us.u_goal_mode.as_ref(), scene.goal_mode as f32);
            let obs_band = observatory_goal_band_for_mode(scene.goal_mode);
            gl.uniform_2_f32(us.u_goal_band.as_ref(), obs_band[0], obs_band[1]);
            gl.uniform_2_f32(
                us.u_parallax.as_ref(),
                scene.cursor_parallax[0],
                -scene.cursor_parallax[1],
            );
            gl.uniform_1_i32(us.u_star_count.as_ref(), scnt as i32);
            gl.uniform_4_f32_slice(us.u_star_pos.as_ref(), &spos);
            gl.uniform_4_f32_slice(us.u_star_col.as_ref(), &scol);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}

pub(crate) unsafe fn render_atmosphere_underlay(
    res: &GlResources,
    saved: &SavedGlState,
    scene: &VisualSceneState,
) {
    if saved.viewport[2] <= 0 || saved.viewport[3] <= 0 {
        return;
    }
    let gl = &res.gl;
    let mood_mix = if scene.has_result || scene.live_active {
        1.0f32
    } else {
        0.0f32
    };
    unsafe {
        let fbo = u32::try_from(saved.draw_fbo)
            .ok()
            .and_then(NonZeroU32::new)
            .map(glow::NativeFramebuffer);
        gl.bind_framebuffer(glow::FRAMEBUFFER, fbo);
        gl.viewport(
            saved.viewport[0],
            saved.viewport[1],
            saved.viewport[2],
            saved.viewport[3],
        );
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::STENCIL_TEST);
        gl.disable(glow::BLEND);
        gl.color_mask(true, true, true, true);
        gl.bind_vertex_array(Some(res.vao));
        gl.use_program(Some(res.prog_atmosphere));
        let ua = &res.u_atmo;
        gl.uniform_2_f32(
            ua.u_res.as_ref(),
            saved.viewport[2].max(1) as f32,
            saved.viewport[3].max(1) as f32,
        );
        gl.uniform_1_f32(ua.u_time.as_ref(), scene.time_secs);
        gl.uniform_1_f32(ua.u_energy.as_ref(), scene.voice_energy);
        gl.uniform_1_f32(ua.u_mood.as_ref(), scene.voice_mood);
        gl.uniform_1_f32(ua.u_mood_mix.as_ref(), mood_mix);
        gl.uniform_1_f32(ua.u_dark.as_ref(), scene.dark_blend);
        gl.uniform_1_f32(ua.u_record.as_ref(), scene.record_flare);
        gl.uniform_1_f32(ua.u_focus.as_ref(), scene.focus_blend);
        gl.uniform_1_f32(ua.u_alert.as_ref(), scene.alert_blend);
        gl.uniform_2_f32(ua.u_orb_center.as_ref(), scene.orb_center[0], scene.orb_center[1]);
        gl.uniform_2_f32(
            ua.u_parallax.as_ref(),
            scene.cursor_parallax[0],
            -scene.cursor_parallax[1],
        );
        gl.uniform_2_f32(
            ua.u_mouse.as_ref(),
            scene.overlay.cursor_norm[0],
            scene.overlay.cursor_norm[1],
        );
        let (ca, cb, cc) =
            lerp_atmosphere_triad(scene.accent_index, scene.dark_blend, scene.high_contrast);
        gl.uniform_1_f32(ua.u_accent.as_ref(), scene.accent_index as f32);
        gl.uniform_3_f32(ua.u_atmo_a.as_ref(), ca[0], ca[1], ca[2]);
        gl.uniform_3_f32(ua.u_atmo_b.as_ref(), cb[0], cb[1], cb[2]);
        gl.uniform_3_f32(ua.u_atmo_c.as_ref(), cc[0], cc[1], cc[2]);
        gl.uniform_1_f32(ua.u_glow.as_ref(), scene.glow_scale);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
}

pub(crate) unsafe fn render_particle_overlay(
    res: &GlResources,
    saved: &SavedGlState,
    scene: &VisualSceneState,
) {
    let fx = &scene.overlay;
    if (!fx.shockwave_active && !fx.supernova_active && fx.magnetic_drag <= 0.02)
        || saved.viewport[2] <= 0
        || saved.viewport[3] <= 0
    {
        return;
    }
    let gl = &res.gl;
    unsafe {
        let fbo = u32::try_from(saved.draw_fbo)
            .ok()
            .and_then(NonZeroU32::new)
            .map(glow::NativeFramebuffer);
        gl.bind_framebuffer(glow::FRAMEBUFFER, fbo);
        gl.viewport(
            saved.viewport[0],
            saved.viewport[1],
            saved.viewport[2],
            saved.viewport[3],
        );
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::CULL_FACE);
        gl.disable(glow::SCISSOR_TEST);
        gl.disable(glow::STENCIL_TEST);
        gl.enable(glow::BLEND);
        gl.color_mask(true, true, true, true);
        gl.blend_equation(glow::FUNC_ADD);
        gl.blend_func_separate(
            glow::ONE,
            glow::ONE_MINUS_SRC_ALPHA,
            glow::ONE,
            glow::ONE_MINUS_SRC_ALPHA,
        );
        gl.bind_vertex_array(Some(res.vao));
        gl.use_program(Some(res.prog_overlay));
        let uo = &res.u_overlay;
        gl.uniform_2_f32(
            uo.u_res.as_ref(),
            saved.viewport[2].max(1) as f32,
            saved.viewport[3].max(1) as f32,
        );
        gl.uniform_1_f32(uo.u_time.as_ref(), scene.time_secs);
        gl.uniform_1_f32(uo.u_dark.as_ref(), scene.dark_blend);
        gl.uniform_1_f32(
            uo.u_shock_p.as_ref(),
            if fx.shockwave_active {
                fx.shockwave_progress
            } else {
                -1.0
            },
        );
        gl.uniform_2_f32(
            uo.u_shock_origin.as_ref(),
            fx.shockwave_origin[0],
            fx.shockwave_origin[1],
        );
        gl.uniform_1_f32(
            uo.u_shock_gold.as_ref(),
            if fx.shockwave_is_gold { 1.0 } else { 0.0 },
        );
        gl.uniform_1_f32(
            uo.u_sup_p.as_ref(),
            if fx.supernova_active {
                fx.supernova_progress
            } else {
                -1.0
            },
        );
        gl.uniform_2_f32(uo.u_sup_from.as_ref(), fx.supernova_from[0], fx.supernova_from[1]);
        gl.uniform_2_f32(uo.u_sup_to.as_ref(), fx.supernova_to[0], fx.supernova_to[1]);
        gl.uniform_3_f32(
            uo.u_sup_rgb.as_ref(),
            fx.supernova_rgb[0],
            fx.supernova_rgb[1],
            fx.supernova_rgb[2],
        );
        gl.uniform_1_f32(uo.u_drag.as_ref(), fx.magnetic_drag);
        gl.uniform_2_f32(uo.u_cursor.as_ref(), fx.cursor_norm[0], fx.cursor_norm[1]);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
}

