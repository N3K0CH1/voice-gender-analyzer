//! Vocal Core v3 — 3-Layer OpenGL GPU Rendering Pipeline for Slint 1.19 (`femtovg`)
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Architecture mirrored cleanly on AetherDL v3's battle-tested OpenGL pipeline and tailored
//! natively to psychoacoustic voice analysis:
//! - **Layer 1 (`BeforeRendering`)**: Edge-to-edge optical acoustic caustics + 1.5% film grain
//!   in Obsidian Studio Dark ↔ sunlit glass-prism watercolor wash on Porcelain Paper Light,
//!   reacting to the 5 Studio Atmospheres, subtle speaker semantic mood, clipping alert wash,
//!   and scarce Champagne Gold breakthrough waves locked dead-center to `orb_center`.
//! - **Layer 2 (Offscreen RGBA8 FBOs → `BorrowedOpenGLTextureBuilder`)**: Zero-copy GPU `Image`s
//!   for the raymarched 3D blown-glass ACES-filmic **Vocal Resonance Core** (with 60-Tick Harmonic
//!   Bezel, Goal Target Arc & 5 Orbiting Psychoacoustic Pillar Satellites), the **Focus Live Pitch
//!   Ribbon** (Catmull-Rom spline + shaded Voice Goal pitch band), and the **1:1 Physical-Pixel
//!   Voice Journey Acoustic Observatory Star Map** (exact SDF rounded-corner mask). All Layer 2
//!   FBOs accumulate internally in premultiplied Porter-Duff and un-premultiply at `fragColor` so
//!   Slint 1.19 FemtoVG renders **0% dark halo fringe** on Porcelain Paper Light!
//! - **Layer 3 (`AfterRendering`)**: Full-window transient optical FX overlay (dead-center
//!   Champagne Gold dual refraction shockwave + 32 star sparks, 4-point star Supernova Comet
//!   arcing from Vocal Core into `✦` Voice Journey rail icon, magnetic audio-drop dust) + exact
//!   `glReadPixels` frame capture for deterministic dGPU screenshot & 60fps MP4 showcase verification.

use std::ffi::CStr;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard};

use glow::HasContext;
use slint::{
    BorrowedOpenGLTextureBuilder, BorrowedOpenGLTextureOrigin, GraphicsAPI, Image, RenderingState,
};
use vga_ui::VisualSceneState;

/// Callback invoked inside `AfterRendering` when a deterministic GPU frame capture is requested.
pub type FrameCaptureCallback = Box<dyn FnMut(u32, u32, Vec<u8>) + Send + 'static>;

#[inline]
pub fn lock_gpu(shared: &Mutex<GpuSharedState>) -> MutexGuard<'_, GpuSharedState> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shared state bridged between the Slint UI/controller thread and the OpenGL rendering notifier.
/// Stores raw GL texture handles `(tex_id, width, height)` so this struct remains `Send + Sync`.
pub struct GpuSharedState {
    pub scene: VisualSceneState,
    pub renderer_name: String,
    pub core_tex: Option<(u32, u32, u32)>,
    pub pitch_ribbon_tex: Option<(u32, u32, u32)>,
    pub starmap_tex: Option<(u32, u32, u32)>,
    /// OpenGL texture IDs currently bound on the UI thread; retired FBOs are never destroyed while matching.
    pub bound_core_tex_id: u32,
    pub bound_starmap_tex_id: u32,
    pub core_fbo_size: u32,
    /// Desired exact 1:1 physical display pixel size `(width, height)` for the Observatory Star Map.
    pub starmap_desired_size: (u32, u32),
    /// Logical height of the Observatory sky container for exact physical-pixel corner radius SDF.
    pub starmap_logical_h: f32,
    pub render_pitch_ribbon: bool,
    pub render_starmap: bool,
    /// Monotonic counter incremented on every `RenderingSetup` / `RenderingTeardown` so the UI
    /// thread always rebinds `BorrowedOpenGLTexture`s even if a recreated GL context reuses IDs.
    pub gl_epoch: u64,
    pub active_gpu: bool,
    pub capture_next_frame: Option<FrameCaptureCallback>,
    pub frame_count: u64,
}

impl Default for GpuSharedState {
    fn default() -> Self {
        Self {
            scene: VisualSceneState::default(),
            renderer_name: String::new(),
            core_tex: None,
            pitch_ribbon_tex: None,
            starmap_tex: None,
            bound_core_tex_id: 0,
            bound_starmap_tex_id: 0,
            core_fbo_size: 384,
            starmap_desired_size: (1160, 220),
            starmap_logical_h: 220.0,
            render_pitch_ribbon: false,
            render_starmap: false,
            gl_epoch: 0,
            active_gpu: false,
            capture_next_frame: None,
            frame_count: 0,
        }
    }
}

/// Build a zero-copy Slint `Image` on the UI thread referencing an FBO texture owned by this window.
pub fn borrowed_gl_image(tex: (u32, u32, u32)) -> Option<Image> {
    let id = NonZeroU32::new(tex.0)?;
    let builder = unsafe {
        BorrowedOpenGLTextureBuilder::new_gl_2d_rgba_texture(id, [tex.1, tex.2].into())
    }
    .origin(BorrowedOpenGLTextureOrigin::BottomLeft);
    Some(builder.build())
}

/// Events emitted synchronously on the UI thread by `attach_gpu_renderer_with_hooks`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuNotifierEvent {
    Setup,
    BeforeRender,
    Teardown,
}

mod fbo;
mod pipeline;
mod state;
mod uniforms;

use crate::fbo::OffscreenTarget;
use crate::pipeline::{
    compile_program, render_all_fbo_canvases, render_atmosphere_underlay,
    render_particle_overlay, GlResources, ATMOSPHERE_FS, CORE_FS, FULLSCREEN_VS,
    OVERLAY_FS, RIBBON_FS, STARMAP_FS,
};
use crate::state::SavedGlState;
use crate::uniforms::{AtmoUniforms, CoreUniforms, OverlayUniforms, RibbonUniforms, StarmapUniforms};

/// Detaches all borrowed OpenGL textures from Slint `ResultState` before context teardown.
pub fn detach_gpu_textures_from_ui(ui: &vga_ui::AppWindow) {
    use slint::ComponentHandle;
    let res_g = ui.global::<vga_ui::ResultState>();
    res_g.set_core_image(Image::default());
    res_g.set_mini_core_image(Image::default());
    res_g.set_pitch_ribbon_image(Image::default());
    res_g.set_journey_sky_image(Image::default());
    vga_ui::set_theme_gpu_atmosphere(ui, false);
}

/// Attach the 3-layer OpenGL renderer to a Slint `Window`.
/// Returns `Ok(())` if installed, or `Err` on software renderer (automatic `software_canvas` fallback).
pub fn attach_gpu_renderer(
    window: &slint::Window,
    shared: Arc<Mutex<GpuSharedState>>,
) -> Result<(), slint::SetRenderingNotifierError> {
    attach_gpu_renderer_with_hooks(window, shared, |_| {})
}

/// Attach the 3-layer OpenGL renderer with a synchronous UI-thread lifecycle hook invoked on
/// `Setup` (immediately after textures exist), `BeforeRender` (before uploading uniforms/FBOs),
/// and `Teardown` (strictly BEFORE FBO textures are destroyed so Slint never holds dangling IDs).
pub fn attach_gpu_renderer_with_hooks<F>(
    window: &slint::Window,
    shared: Arc<Mutex<GpuSharedState>>,
    mut on_event: F,
) -> Result<(), slint::SetRenderingNotifierError>
where
    F: FnMut(GpuNotifierEvent) + 'static,
{
    let mut resources: Option<GlResources> = None;

    window.set_rendering_notifier(move |state, graphics_api| match state {
        RenderingState::RenderingSetup => {
            if let GraphicsAPI::NativeOpenGL { get_proc_address } = graphics_api {
                let gl = unsafe {
                    glow::Context::from_loader_function(|s| {
                        let cstr = std::ffi::CString::new(s).unwrap_or_default();
                        get_proc_address(
                            CStr::from_bytes_with_nul(cstr.as_bytes_with_nul()).unwrap(),
                        )
                    })
                };
                // Require OpenGL >= 3.3 or OpenGL ES >= 3.0 before calling VAO/FBO/GLSL-330/300es
                // entry points (prevents glow loader panics on GL 2.1 / GLES 2.0 RDP/VM contexts).
                let ver = gl.version();
                let gl_supported = (ver.is_embedded && ver.major >= 3)
                    || (!ver.is_embedded
                        && (ver.major > 3 || (ver.major == 3 && ver.minor >= 3)));
                if !gl_supported {
                    eprintln!(
                        "vga-gpu: OpenGL {}.{} (es={}) below 3.3 / ES 3.0; keeping software canvas",
                        ver.major, ver.minor, ver.is_embedded
                    );
                    return;
                }
                let (ver_str, renderer_str, max_tex_size) = unsafe {
                    (
                        gl.get_parameter_string(glow::VERSION),
                        gl.get_parameter_string(glow::RENDERER),
                        (gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(512) as u32).min(4096),
                    )
                };
                let header = if ver.is_embedded || ver_str.starts_with("OpenGL ES") {
                    "#version 300 es\nprecision highp float;\n"
                } else {
                    "#version 330 core\n"
                };

                let saved = unsafe { SavedGlState::capture(&gl) };
                let mut vao: Option<glow::VertexArray> = None;
                let mut prog_atmosphere: Option<glow::Program> = None;
                let mut prog_core: Option<glow::Program> = None;
                let mut prog_ribbon: Option<glow::Program> = None;
                let mut prog_starmap: Option<glow::Program> = None;
                let mut prog_overlay: Option<glow::Program> = None;
                let mut core_target: Option<OffscreenTarget> = None;
                let mut ribbon_target: Option<OffscreenTarget> = None;
                let mut starmap_target: Option<OffscreenTarget> = None;

                let setup_res: Result<(), String> = (|| unsafe {
                    vao = Some(gl.create_vertex_array()?);
                    prog_atmosphere =
                        Some(compile_program(&gl, header, FULLSCREEN_VS, ATMOSPHERE_FS)?);
                    prog_core = Some(compile_program(&gl, header, FULLSCREEN_VS, CORE_FS)?);
                    prog_ribbon = Some(compile_program(&gl, header, FULLSCREEN_VS, RIBBON_FS)?);
                    prog_starmap = Some(compile_program(&gl, header, FULLSCREEN_VS, STARMAP_FS)?);
                    prog_overlay = Some(compile_program(&gl, header, FULLSCREEN_VS, OVERLAY_FS)?);
                    let (core_sz, (sm_w, sm_h)) = {
                        let g = lock_gpu(&shared);
                        (
                            g.core_fbo_size.clamp(256, 1024.min(max_tex_size)),
                            (
                                g.starmap_desired_size.0.clamp(320, 3840.min(max_tex_size)),
                                g.starmap_desired_size.1.clamp(120, 1024.min(max_tex_size)),
                            ),
                        )
                    };
                    core_target = Some(OffscreenTarget::create(&gl, core_sz, core_sz, true)?);
                    // 760x84 desktop display aspect = 9.05:1 -> render at 1520x168 (2x HiDPI crispness, 1:1 circular beacon)
                    let rib_w = 1520u32.min(max_tex_size);
                    let rib_h = ((rib_w as f32 / (760.0 / 84.0)).round() as u32).max(84);
                    ribbon_target = Some(OffscreenTarget::create(&gl, rib_w, rib_h, false)?);
                    starmap_target = Some(OffscreenTarget::create(&gl, sm_w, sm_h, false)?);
                    Ok(())
                })();

                match setup_res {
                    Ok(()) => {
                        let pa = prog_atmosphere.expect("prog_atmosphere initialized");
                        let pc = prog_core.expect("prog_core initialized");
                        let pr = prog_ribbon.expect("prog_ribbon initialized");
                        let ps = prog_starmap.expect("prog_starmap initialized");
                        let po = prog_overlay.expect("prog_overlay initialized");
                        let (u_atmo, u_core, u_ribbon, u_star, u_overlay) = unsafe {
                            (
                                AtmoUniforms::lookup(&gl, pa),
                                CoreUniforms::lookup(&gl, pc),
                                RibbonUniforms::lookup(&gl, pr),
                                StarmapUniforms::lookup(&gl, ps),
                                OverlayUniforms::lookup(&gl, po),
                            )
                        };
                        unsafe {
                            saved.restore(&gl);
                        }
                        let res = GlResources {
                            gl,
                            vao: vao.expect("vao initialized"),
                            prog_atmosphere: pa,
                            prog_core: pc,
                            prog_ribbon: pr,
                            prog_starmap: ps,
                            prog_overlay: po,
                            u_atmo,
                            u_core,
                            u_ribbon,
                            u_star,
                            u_overlay,
                            core_target: core_target.expect("core_target initialized"),
                            ribbon_target: ribbon_target.expect("ribbon_target initialized"),
                            starmap_target: starmap_target.expect("starmap_target initialized"),
                            max_tex_size,
                            retired_targets: Vec::new(),
                        };
                        {
                            let mut g = lock_gpu(&shared);
                            g.renderer_name = format!("{renderer_str} ({ver_str})");
                            g.core_tex = Some(res.core_target.tex_descriptor());
                            g.pitch_ribbon_tex = Some(res.ribbon_target.tex_descriptor());
                            g.starmap_tex = Some(res.starmap_target.tex_descriptor());
                            g.gl_epoch = g.gl_epoch.wrapping_add(1);
                            g.active_gpu = true;
                        }
                        resources = Some(res);
                        on_event(GpuNotifierEvent::Setup);
                    }
                    Err(err) => {
                        eprintln!(
                            "Vocal Core GPU shader setup failed ({err}); keeping tiny-skia fallback"
                        );
                        unsafe {
                            if let Some(t) = starmap_target {
                                t.destroy(&gl);
                            }
                            if let Some(t) = ribbon_target {
                                t.destroy(&gl);
                            }
                            if let Some(t) = core_target {
                                t.destroy(&gl);
                            }
                            if let Some(p) = prog_overlay {
                                gl.delete_program(p);
                            }
                            if let Some(p) = prog_starmap {
                                gl.delete_program(p);
                            }
                            if let Some(p) = prog_ribbon {
                                gl.delete_program(p);
                            }
                            if let Some(p) = prog_core {
                                gl.delete_program(p);
                            }
                            if let Some(p) = prog_atmosphere {
                                gl.delete_program(p);
                            }
                            if let Some(v) = vao {
                                gl.delete_vertex_array(v);
                            }
                            saved.restore(&gl);
                        }
                    }
                }
            }
        }
        RenderingState::BeforeRendering => {
            if let Some(res) = resources.as_mut() {
                on_event(GpuNotifierEvent::BeforeRender);
                let max_tex = res.max_tex_size;
                let (
                    scene,
                    render_ribbon,
                    starmap_visible,
                    render_starmap,
                    desired_core,
                    desired_sm,
                    starmap_logical_h,
                    bound_core_tex_id,
                    bound_starmap_tex_id,
                ) = {
                    let g = lock_gpu(&shared);
                    let sm_vis = g.render_starmap || g.scene.starmap_active;
                    (
                        g.scene.clone(),
                        g.render_pitch_ribbon || g.scene.focus_mode || g.frame_count < 2,
                        sm_vis,
                        sm_vis || g.frame_count < 2,
                        g.core_fbo_size.clamp(256, 1024.min(max_tex)),
                        (
                            g.starmap_desired_size.0.clamp(320, 3840.min(max_tex)),
                            g.starmap_desired_size.1.clamp(120, 1024.min(max_tex)),
                        ),
                        g.starmap_logical_h.max(120.0),
                        g.bound_core_tex_id,
                        g.bound_starmap_tex_id,
                    )
                };
                let saved = unsafe { SavedGlState::capture(&res.gl) };
                let mut fbo_resized = false;
                unsafe {
                    // Deferred cleanup of retired FBOs ONLY after countdown == 0 AND Slint rebound away
                    let mut i = 0;
                    while i < res.retired_targets.len() {
                        res.retired_targets[i].0 = res.retired_targets[i].0.saturating_sub(1);
                        let tex_id = res.retired_targets[i].1.tex.0.get();
                        if res.retired_targets[i].0 == 0
                            && tex_id != bound_starmap_tex_id
                            && tex_id != bound_core_tex_id
                        {
                            let (_, old) = res.retired_targets.swap_remove(i);
                            old.destroy(&res.gl);
                        } else {
                            i += 1;
                        }
                    }

                    // Match Vocal Core FBO resolution on HiDPI scale changes
                    if res.core_target.width != desired_core {
                        if let Ok(new_core) =
                            OffscreenTarget::create(&res.gl, desired_core, desired_core, true)
                        {
                            let old_core = std::mem::replace(&mut res.core_target, new_core);
                            res.retired_targets.push((3, old_core));
                            lock_gpu(&shared).core_tex = Some(res.core_target.tex_descriptor());
                            fbo_resized = true;
                        }
                    }

                    // Match Observatory Star Map FBO to exact 1:1 physical display pixels (only when visible!)
                    if starmap_visible
                        && (res.starmap_target.width != desired_sm.0
                            || res.starmap_target.height != desired_sm.1)
                    {
                        if let Ok(new_sm) =
                            OffscreenTarget::create(&res.gl, desired_sm.0, desired_sm.1, false)
                        {
                            let old_sm = std::mem::replace(&mut res.starmap_target, new_sm);
                            res.retired_targets.push((3, old_sm));
                            lock_gpu(&shared).starmap_tex = Some(res.starmap_target.tex_descriptor());
                            fbo_resized = true;
                        }
                    }

                    render_all_fbo_canvases(
                        res,
                        &scene,
                        render_ribbon,
                        render_starmap,
                        starmap_logical_h,
                    );
                    if !scene.high_contrast {
                        render_atmosphere_underlay(res, &saved, &scene);
                    } else {
                        let gl = &res.gl;
                        let fbo = u32::try_from(saved.draw_fbo)
                            .ok()
                            .and_then(NonZeroU32::new)
                            .map(glow::NativeFramebuffer);
                        gl.bind_framebuffer(glow::FRAMEBUFFER, fbo);
                        if saved.viewport[2] > 0 && saved.viewport[3] > 0 {
                            gl.viewport(
                                saved.viewport[0],
                                saved.viewport[1],
                                saved.viewport[2],
                                saved.viewport[3],
                            );
                        }
                        gl.disable(glow::SCISSOR_TEST);
                        gl.color_mask(true, true, true, true);
                        if scene.dark_mode {
                            gl.clear_color(4.0 / 255.0, 5.0 / 255.0, 7.0 / 255.0, 1.0);
                        } else {
                            gl.clear_color(1.0, 1.0, 1.0, 1.0);
                        }
                        gl.clear(glow::COLOR_BUFFER_BIT);
                    }
                    saved.restore(&res.gl);
                }
                if fbo_resized {
                    on_event(GpuNotifierEvent::Setup);
                }
            }
        }
        RenderingState::AfterRendering => {
            if let Some(res) = resources.as_ref() {
                let (scene, capture_cb) = {
                    let mut g = lock_gpu(&shared);
                    g.frame_count = g.frame_count.saturating_add(1);
                    (g.scene.clone(), g.capture_next_frame.take())
                };
                let saved = unsafe { SavedGlState::capture(&res.gl) };
                if !scene.high_contrast {
                    unsafe {
                        render_particle_overlay(res, &saved, &scene);
                    }
                }
                let captured = if let Some(cb) = capture_cb {
                    if saved.viewport[2] > 0 && saved.viewport[3] > 0 {
                        let w = saved.viewport[2] as u32;
                        let h = saved.viewport[3] as u32;
                        if let Some(byte_len) = (w as usize)
                            .checked_mul(h as usize)
                            .and_then(|px| px.checked_mul(4))
                        {
                            let mut rgba = vec![0u8; byte_len];
                            unsafe {
                                let fbo = u32::try_from(saved.draw_fbo)
                                    .ok()
                                    .and_then(NonZeroU32::new)
                                    .map(glow::NativeFramebuffer);
                                res.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, fbo);
                                res.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
                                res.gl.read_pixels(
                                    saved.viewport[0],
                                    saved.viewport[1],
                                    w as i32,
                                    h as i32,
                                    glow::RGBA,
                                    glow::UNSIGNED_BYTE,
                                    glow::PixelPackData::Slice(Some(&mut rgba)),
                                );
                            }
                            let row_bytes = (w as usize) * 4;
                            let mut flipped = vec![0u8; rgba.len()];
                            for y in 0..h as usize {
                                let src = (h as usize - 1 - y) * row_bytes;
                                let dst = y * row_bytes;
                                flipped[dst..dst + row_bytes]
                                    .copy_from_slice(&rgba[src..src + row_bytes]);
                            }
                            Some((cb, w, h, flipped))
                        } else {
                            None
                        }
                    } else {
                        // Preserve pending capture callback across 0x0 minimized frames!
                        lock_gpu(&shared).capture_next_frame = Some(cb);
                        None
                    }
                } else {
                    None
                };
                unsafe {
                    saved.restore(&res.gl);
                }
                if let Some((mut cb, w, h, flipped)) = captured {
                    cb(w, h, flipped);
                }
            }
        }
        RenderingState::RenderingTeardown => {
            if let Some(res) = resources.take() {
                {
                    let mut g = lock_gpu(&shared);
                    g.core_tex = None;
                    g.pitch_ribbon_tex = None;
                    g.starmap_tex = None;
                    g.bound_core_tex_id = 0;
                    g.bound_starmap_tex_id = 0;
                    g.gl_epoch = g.gl_epoch.wrapping_add(1);
                    g.active_gpu = false;
                }
                // Synchronously detach all BorrowedOpenGLTextures from Slint BEFORE destroying GL handles!
                on_event(GpuNotifierEvent::Teardown);
                unsafe {
                    let gl = res.gl;
                    res.core_target.destroy(&gl);
                    res.ribbon_target.destroy(&gl);
                    res.starmap_target.destroy(&gl);
                    for (_, old) in res.retired_targets {
                        old.destroy(&gl);
                    }
                    gl.delete_program(res.prog_atmosphere);
                    gl.delete_program(res.prog_core);
                    gl.delete_program(res.prog_ribbon);
                    gl.delete_program(res.prog_starmap);
                    gl.delete_program(res.prog_overlay);
                    gl.delete_vertex_array(res.vao);
                }
            }
        }
        _ => {}
    })
}


#[cfg(test)]
mod tests {
    use super::borrowed_gl_image;
    use super::pipeline::*;

    #[test]
    fn shader_sources_uniform_parity_and_safety_invariants() {
        let uniforms_rs = include_str!("uniforms.rs");
        for (name, src) in [
            ("fullscreen.vert", FULLSCREEN_VS),
            ("atmosphere.frag", ATMOSPHERE_FS),
            ("vocal_core.frag", CORE_FS),
            ("pitch_ribbon.frag", RIBBON_FS),
            ("starmap.frag", STARMAP_FS),
            ("overlay.frag", OVERLAY_FS),
        ] {
            assert!(src.contains("void main()"), "{name} missing main()");
            let opens = src.chars().filter(|&c| c == '{').count();
            let closes = src.chars().filter(|&c| c == '}').count();
            assert_eq!(opens, closes, "{name} unbalanced braces");
            if name.ends_with(".frag") {
                assert!(
                    src.contains("out vec4 fragColor;"),
                    "{name} missing fragColor output"
                );
            }
            // Every declared uniform must be referenced in the shader body AND looked up in uniforms.rs
            for line in src.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("uniform ") {
                    let decl = rest.split(';').next().unwrap_or("");
                    if let Some(raw_ident) = decl.split_whitespace().last() {
                        let ident = raw_ident.split('[').next().unwrap_or(raw_ident);
                        assert!(
                            uniforms_rs.contains(&format!("\"{ident}\"")),
                            "{name} declares uniform `{ident}` missing from uniforms.rs"
                        );
                        let uses = src.matches(ident).count();
                        assert!(
                            uses >= 2,
                            "{name} declares unused uniform `{ident}`"
                        );
                    }
                }
            }
            // Guard against reversed constant smoothstep(edge0, edge1, x) on strict GLSL ES 3.00 drivers
            for seg in src.split("smoothstep(").skip(1) {
                let args: Vec<&str> = seg.split(',').take(2).collect();
                if args.len() == 2 {
                    if let (Ok(e0), Ok(e1)) = (
                        args[0].trim().parse::<f32>(),
                        args[1].trim().parse::<f32>(),
                    ) {
                        assert!(
                            e0 < e1,
                            "{name} has invalid smoothstep({e0}, {e1}, ...) with edge0 >= edge1"
                        );
                    }
                }
            }
        }

        // Texture ID 0 must never be wrapped into a BorrowedOpenGLTexture
        assert!(borrowed_gl_image((0, 64, 64)).is_none());
    }
}
