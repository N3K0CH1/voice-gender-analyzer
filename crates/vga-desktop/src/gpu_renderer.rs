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

#![allow(dead_code)]

use std::ffi::CStr;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, MutexGuard};

use glow::HasContext;
use slint::{
    BorrowedOpenGLTextureBuilder, BorrowedOpenGLTextureOrigin, GraphicsAPI, Image, RenderingState,
};
use vga_tokens::{GOLD_DARK, GOLD_LIGHT, RADIUS_LG};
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
    /// OpenGL texture ID currently bound to `ResultState.journey-sky-image` on the UI thread.
    /// Retired Star Map FBOs are never destroyed while their texture matches this handle.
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
            bound_starmap_tex_id: 0,
            core_fbo_size: 512,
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

struct SavedGlState {
    draw_fbo: i32,
    read_fbo: i32,
    program: i32,
    vao: i32,
    viewport: [i32; 4],
    active_tex: i32,
    tex_2d: i32,
    blend: bool,
    scissor: bool,
    depth: bool,
    cull: bool,
    stencil: bool,
    blend_src_rgb: i32,
    blend_dst_rgb: i32,
    blend_src_a: i32,
    blend_dst_a: i32,
    blend_eq_rgb: i32,
    blend_eq_a: i32,
    clear_color: [f32; 4],
    color_mask: [bool; 4],
    pack_alignment: i32,
}

impl SavedGlState {
    unsafe fn capture(gl: &glow::Context) -> Self {
        unsafe {
            let mut viewport = [0i32; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
            let mut clear_color = [0.0f32; 4];
            gl.get_parameter_f32_slice(glow::COLOR_CLEAR_VALUE, &mut clear_color);
            let color_mask = gl.get_parameter_bool_array::<4>(glow::COLOR_WRITEMASK);
            Self {
                draw_fbo: gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING),
                read_fbo: gl.get_parameter_i32(glow::READ_FRAMEBUFFER_BINDING),
                program: gl.get_parameter_i32(glow::CURRENT_PROGRAM),
                vao: gl.get_parameter_i32(glow::VERTEX_ARRAY_BINDING),
                viewport,
                active_tex: gl.get_parameter_i32(glow::ACTIVE_TEXTURE),
                tex_2d: gl.get_parameter_i32(glow::TEXTURE_BINDING_2D),
                blend: gl.is_enabled(glow::BLEND),
                scissor: gl.is_enabled(glow::SCISSOR_TEST),
                depth: gl.is_enabled(glow::DEPTH_TEST),
                cull: gl.is_enabled(glow::CULL_FACE),
                stencil: gl.is_enabled(glow::STENCIL_TEST),
                blend_src_rgb: gl.get_parameter_i32(glow::BLEND_SRC_RGB),
                blend_dst_rgb: gl.get_parameter_i32(glow::BLEND_DST_RGB),
                blend_src_a: gl.get_parameter_i32(glow::BLEND_SRC_ALPHA),
                blend_dst_a: gl.get_parameter_i32(glow::BLEND_DST_ALPHA),
                blend_eq_rgb: gl.get_parameter_i32(glow::BLEND_EQUATION_RGB),
                blend_eq_a: gl.get_parameter_i32(glow::BLEND_EQUATION_ALPHA),
                clear_color,
                color_mask,
                pack_alignment: gl.get_parameter_i32(glow::PACK_ALIGNMENT),
            }
        }
    }

    unsafe fn restore(&self, gl: &glow::Context) {
        unsafe {
            let draw_fbo = u32::try_from(self.draw_fbo)
                .ok()
                .and_then(NonZeroU32::new)
                .map(glow::NativeFramebuffer);
            let read_fbo = u32::try_from(self.read_fbo)
                .ok()
                .and_then(NonZeroU32::new)
                .map(glow::NativeFramebuffer);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, draw_fbo);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, read_fbo);
            if self.viewport[2] > 0 && self.viewport[3] > 0 {
                gl.viewport(
                    self.viewport[0],
                    self.viewport[1],
                    self.viewport[2],
                    self.viewport[3],
                );
            }
            let prog = u32::try_from(self.program)
                .ok()
                .and_then(NonZeroU32::new)
                .map(glow::NativeProgram);
            gl.use_program(prog);
            let vao = u32::try_from(self.vao)
                .ok()
                .and_then(NonZeroU32::new)
                .map(glow::NativeVertexArray);
            gl.bind_vertex_array(vao);
            if let Ok(at) = u32::try_from(self.active_tex) {
                if at >= glow::TEXTURE0 {
                    gl.active_texture(at);
                }
            }
            let tex = u32::try_from(self.tex_2d)
                .ok()
                .and_then(NonZeroU32::new)
                .map(glow::NativeTexture);
            gl.bind_texture(glow::TEXTURE_2D, tex);
            if self.blend {
                gl.enable(glow::BLEND);
            } else {
                gl.disable(glow::BLEND);
            }
            if self.scissor {
                gl.enable(glow::SCISSOR_TEST);
            } else {
                gl.disable(glow::SCISSOR_TEST);
            }
            if self.depth {
                gl.enable(glow::DEPTH_TEST);
            } else {
                gl.disable(glow::DEPTH_TEST);
            }
            if self.cull {
                gl.enable(glow::CULL_FACE);
            } else {
                gl.disable(glow::CULL_FACE);
            }
            if self.stencil {
                gl.enable(glow::STENCIL_TEST);
            } else {
                gl.disable(glow::STENCIL_TEST);
            }
            if let (Ok(sr), Ok(dr), Ok(sa), Ok(da)) = (
                u32::try_from(self.blend_src_rgb),
                u32::try_from(self.blend_dst_rgb),
                u32::try_from(self.blend_src_a),
                u32::try_from(self.blend_dst_a),
            ) {
                gl.blend_func_separate(sr, dr, sa, da);
            }
            if let (Ok(er), Ok(ea)) = (
                u32::try_from(self.blend_eq_rgb),
                u32::try_from(self.blend_eq_a),
            ) {
                if er != 0 && ea != 0 {
                    gl.blend_equation_separate(er, ea);
                }
            }
            gl.clear_color(
                self.clear_color[0],
                self.clear_color[1],
                self.clear_color[2],
                self.clear_color[3],
            );
            gl.color_mask(
                self.color_mask[0],
                self.color_mask[1],
                self.color_mask[2],
                self.color_mask[3],
            );
            if matches!(self.pack_alignment, 1 | 2 | 4 | 8) {
                gl.pixel_store_i32(glow::PACK_ALIGNMENT, self.pack_alignment);
            }
        }
    }
}

struct OffscreenTarget {
    fbo: glow::Framebuffer,
    tex: glow::Texture,
    width: u32,
    height: u32,
}

impl OffscreenTarget {
    unsafe fn create(gl: &glow::Context, width: u32, height: u32) -> Result<Self, String> {
        unsafe {
            let tex = gl.create_texture().map_err(|e| format!("gl tex: {e}"))?;
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                width as i32,
                height as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                glow::CLAMP_TO_EDGE as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::CLAMP_TO_EDGE as i32,
            );

            let fbo = match gl.create_framebuffer() {
                Ok(f) => f,
                Err(e) => {
                    gl.delete_texture(tex);
                    return Err(format!("gl fbo: {e}"));
                }
            };
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(tex),
                0,
            );
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            if status != glow::FRAMEBUFFER_COMPLETE {
                gl.delete_framebuffer(fbo);
                gl.delete_texture(tex);
                return Err(format!("Incomplete FBO status 0x{status:x}"));
            }
            Ok(Self {
                fbo,
                tex,
                width,
                height,
            })
        }
    }

    fn tex_descriptor(&self) -> (u32, u32, u32) {
        (self.tex.0.get(), self.width, self.height)
    }

    unsafe fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.fbo);
            gl.delete_texture(self.tex);
        }
    }
}

struct AtmoUniforms {
    u_res: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_energy: Option<glow::UniformLocation>,
    u_mood: Option<glow::UniformLocation>,
    u_mood_mix: Option<glow::UniformLocation>,
    u_dark: Option<glow::UniformLocation>,
    u_record: Option<glow::UniformLocation>,
    u_focus: Option<glow::UniformLocation>,
    u_alert: Option<glow::UniformLocation>,
    u_orb_center: Option<glow::UniformLocation>,
    u_parallax: Option<glow::UniformLocation>,
    u_mouse: Option<glow::UniformLocation>,
    u_accent: Option<glow::UniformLocation>,
    u_glow: Option<glow::UniformLocation>,
}

impl AtmoUniforms {
    unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_res: gl.get_uniform_location(p, "u_res"),
                u_time: gl.get_uniform_location(p, "u_time"),
                u_energy: gl.get_uniform_location(p, "u_energy"),
                u_mood: gl.get_uniform_location(p, "u_mood"),
                u_mood_mix: gl.get_uniform_location(p, "u_mood_mix"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_record: gl.get_uniform_location(p, "u_record"),
                u_focus: gl.get_uniform_location(p, "u_focus"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_orb_center: gl.get_uniform_location(p, "u_orb_center"),
                u_parallax: gl.get_uniform_location(p, "u_parallax"),
                u_mouse: gl.get_uniform_location(p, "u_mouse"),
                u_accent: gl.get_uniform_location(p, "u_accent"),
                u_glow: gl.get_uniform_location(p, "u_glow"),
            }
        }
    }
}

struct CoreUniforms {
    u_time: Option<glow::UniformLocation>,
    u_energy: Option<glow::UniformLocation>,
    u_mood: Option<glow::UniformLocation>,
    u_mood_mix: Option<glow::UniformLocation>,
    u_dark: Option<glow::UniformLocation>,
    u_hc: Option<glow::UniformLocation>,
    u_record: Option<glow::UniformLocation>,
    u_in_goal: Option<glow::UniformLocation>,
    u_goal_arc: Option<glow::UniformLocation>,
    u_live: Option<glow::UniformLocation>,
    u_alert: Option<glow::UniformLocation>,
    u_alert_ag: Option<glow::UniformLocation>,
    u_accent: Option<glow::UniformLocation>,
    u_sat_count: Option<glow::UniformLocation>,
    u_sat_pos: Option<glow::UniformLocation>,
    u_sat_col: Option<glow::UniformLocation>,
    u_any_hover: Option<glow::UniformLocation>,
}

impl CoreUniforms {
    unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_time: gl.get_uniform_location(p, "u_time"),
                u_energy: gl.get_uniform_location(p, "u_energy"),
                u_mood: gl.get_uniform_location(p, "u_mood"),
                u_mood_mix: gl.get_uniform_location(p, "u_mood_mix"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_hc: gl.get_uniform_location(p, "u_hc"),
                u_record: gl.get_uniform_location(p, "u_record"),
                u_in_goal: gl.get_uniform_location(p, "u_in_goal"),
                u_goal_arc: gl.get_uniform_location(p, "u_goal_arc"),
                u_live: gl.get_uniform_location(p, "u_live"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_alert_ag: gl.get_uniform_location(p, "u_alert_ag"),
                u_accent: gl.get_uniform_location(p, "u_accent"),
                u_sat_count: gl.get_uniform_location(p, "u_sat_count"),
                u_sat_pos: gl.get_uniform_location(p, "u_sat_pos"),
                u_sat_col: gl.get_uniform_location(p, "u_sat_col"),
                u_any_hover: gl.get_uniform_location(p, "u_any_hover"),
            }
        }
    }
}

struct RibbonUniforms {
    u_time: Option<glow::UniformLocation>,
    u_dark: Option<glow::UniformLocation>,
    u_hc: Option<glow::UniformLocation>,
    u_record: Option<glow::UniformLocation>,
    u_alert: Option<glow::UniformLocation>,
    u_goal_mode: Option<glow::UniformLocation>,
    u_goal_band: Option<glow::UniformLocation>,
    u_samples: Option<glow::UniformLocation>,
}

impl RibbonUniforms {
    unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_time: gl.get_uniform_location(p, "u_time"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_hc: gl.get_uniform_location(p, "u_hc"),
                u_record: gl.get_uniform_location(p, "u_record"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_goal_mode: gl.get_uniform_location(p, "u_goal_mode"),
                u_goal_band: gl.get_uniform_location(p, "u_goal_band"),
                u_samples: gl.get_uniform_location(p, "u_samples"),
            }
        }
    }
}

struct StarmapUniforms {
    u_res: Option<glow::UniformLocation>,
    u_aspect: Option<glow::UniformLocation>,
    u_corner_frac: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_dark: Option<glow::UniformLocation>,
    u_hc: Option<glow::UniformLocation>,
    u_accent: Option<glow::UniformLocation>,
    u_energy: Option<glow::UniformLocation>,
    u_record: Option<glow::UniformLocation>,
    u_alert: Option<glow::UniformLocation>,
    u_goal_band: Option<glow::UniformLocation>,
    u_parallax: Option<glow::UniformLocation>,
    u_star_count: Option<glow::UniformLocation>,
    u_star_pos: Option<glow::UniformLocation>,
    u_star_col: Option<glow::UniformLocation>,
}

impl StarmapUniforms {
    unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_res: gl.get_uniform_location(p, "u_res"),
                u_aspect: gl.get_uniform_location(p, "u_aspect"),
                u_corner_frac: gl.get_uniform_location(p, "u_corner_frac"),
                u_time: gl.get_uniform_location(p, "u_time"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_hc: gl.get_uniform_location(p, "u_hc"),
                u_accent: gl.get_uniform_location(p, "u_accent"),
                u_energy: gl.get_uniform_location(p, "u_energy"),
                u_record: gl.get_uniform_location(p, "u_record"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_goal_band: gl.get_uniform_location(p, "u_goal_band"),
                u_parallax: gl.get_uniform_location(p, "u_parallax"),
                u_star_count: gl.get_uniform_location(p, "u_star_count"),
                u_star_pos: gl.get_uniform_location(p, "u_star_pos"),
                u_star_col: gl.get_uniform_location(p, "u_star_col"),
            }
        }
    }
}

struct OverlayUniforms {
    u_res: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_dark: Option<glow::UniformLocation>,
    u_shock_p: Option<glow::UniformLocation>,
    u_shock_origin: Option<glow::UniformLocation>,
    u_shock_gold: Option<glow::UniformLocation>,
    u_sup_p: Option<glow::UniformLocation>,
    u_sup_from: Option<glow::UniformLocation>,
    u_sup_to: Option<glow::UniformLocation>,
    u_sup_rgb: Option<glow::UniformLocation>,
    u_drag: Option<glow::UniformLocation>,
    u_cursor: Option<glow::UniformLocation>,
}

impl OverlayUniforms {
    unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_res: gl.get_uniform_location(p, "u_res"),
                u_time: gl.get_uniform_location(p, "u_time"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_shock_p: gl.get_uniform_location(p, "u_shock_p"),
                u_shock_origin: gl.get_uniform_location(p, "u_shock_origin"),
                u_shock_gold: gl.get_uniform_location(p, "u_shock_gold"),
                u_sup_p: gl.get_uniform_location(p, "u_sup_p"),
                u_sup_from: gl.get_uniform_location(p, "u_sup_from"),
                u_sup_to: gl.get_uniform_location(p, "u_sup_to"),
                u_sup_rgb: gl.get_uniform_location(p, "u_sup_rgb"),
                u_drag: gl.get_uniform_location(p, "u_drag"),
                u_cursor: gl.get_uniform_location(p, "u_cursor"),
            }
        }
    }
}

struct GlResources {
    gl: glow::Context,
    vao: glow::VertexArray,
    prog_atmosphere: glow::Program,
    prog_core: glow::Program,
    prog_ribbon: glow::Program,
    prog_starmap: glow::Program,
    prog_overlay: glow::Program,
    u_atmo: AtmoUniforms,
    u_core: CoreUniforms,
    u_ribbon: RibbonUniforms,
    u_star: StarmapUniforms,
    u_overlay: OverlayUniforms,
    core_target: OffscreenTarget,
    ribbon_target: OffscreenTarget,
    starmap_target: OffscreenTarget,
    /// Retired FBOs kept alive until countdown reaches 0 AND Slint has bound a newer texture.
    retired_targets: Vec<(u8, OffscreenTarget)>,
}

unsafe fn compile_program(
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

        let fs = gl.create_shader(glow::FRAGMENT_SHADER)?;
        gl.shader_source(fs, &format!("{header}{fs_body}"));
        gl.compile_shader(fs);
        if !gl.get_shader_compile_status(fs) {
            let log = gl.get_shader_info_log(fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);
            return Err(format!("FS compile error: {log}"));
        }

        let prog = gl.create_program()?;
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

const FULLSCREEN_VS: &str = r#"
out vec2 v_uv;
void main() {
    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
    v_uv = pos * 0.5 + 0.5;
    gl_Position = vec4(pos, 0.0, 1.0);
}
"#;

// ═══════════════════════════════════════════════════════════════════════════
// LAYER 1: OPTICAL ACOUSTIC ATMOSPHERE UNDERLAY (Obsidian Dark / Porcelain Light)
// ═══════════════════════════════════════════════════════════════════════════
const ATMOSPHERE_FS: &str = r#"
in vec2 v_uv;
out vec4 fragColor;

uniform vec2 u_res;
uniform float u_time;
uniform float u_energy;
uniform float u_mood;     // 0.0 Female Orchid .. 0.5 Balanced Iris .. 1.0 Male Sapphire
uniform float u_mood_mix; // 0.0 idle studio atmosphere .. 1.0 analyzed/live vocal mood
uniform float u_dark;
uniform float u_record;
uniform float u_focus;
uniform float u_alert;
uniform vec2 u_orb_center;
uniform vec2 u_parallax;
uniform vec2 u_mouse;
uniform float u_accent;
uniform float u_glow;

float sq(float x) { return x * x; }

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i + vec2(0.0, 0.0)), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y
    );
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = rot * p * 2.02 + vec2(1.7, 9.2);
        a *= 0.5;
    }
    return v;
}

void studioColors(float idx, float dark, out vec3 cA, out vec3 cB, out vec3 cC) {
    if (idx < 0.5) {
        // Prism (default): Cyan -> Indigo -> Orchid
        cA = mix(vec3(0.031, 0.569, 0.698), vec3(0.133, 0.827, 0.933), dark);
        cB = mix(vec3(0.310, 0.275, 0.898), vec3(0.388, 0.400, 0.945), dark);
        cC = mix(vec3(0.753, 0.149, 0.827), vec3(0.910, 0.475, 0.976), dark);
    } else if (idx < 1.5) {
        // Aurora: Emerald -> Cyan -> Indigo
        cA = mix(vec3(0.020, 0.588, 0.412), vec3(0.204, 0.827, 0.600), dark);
        cB = mix(vec3(0.031, 0.569, 0.698), vec3(0.133, 0.827, 0.933), dark);
        cC = mix(vec3(0.310, 0.275, 0.898), vec3(0.388, 0.400, 0.945), dark);
    } else if (idx < 2.5) {
        // Velvet: Rose Coral -> Magenta -> Violet
        cA = mix(vec3(0.882, 0.114, 0.282), vec3(0.984, 0.443, 0.522), dark);
        cB = mix(vec3(0.753, 0.149, 0.827), vec3(0.910, 0.475, 0.976), dark);
        cC = mix(vec3(0.486, 0.227, 0.929), vec3(0.545, 0.361, 0.965), dark);
    } else if (idx < 3.5) {
        // Mint: Teal -> Sky -> Seafoam
        cA = mix(vec3(0.051, 0.580, 0.533), vec3(0.176, 0.831, 0.749), dark);
        cB = mix(vec3(0.008, 0.518, 0.780), vec3(0.220, 0.741, 0.973), dark);
        cC = mix(vec3(0.020, 0.588, 0.412), vec3(0.204, 0.827, 0.600), dark);
    } else {
        // Mono: Silver -> Slate -> Pearl
        cA = mix(vec3(0.278, 0.333, 0.412), vec3(0.784, 0.824, 0.890), dark);
        cB = mix(vec3(0.392, 0.455, 0.545), vec3(0.541, 0.600, 0.702), dark);
        cC = mix(vec3(0.118, 0.161, 0.231), vec3(0.886, 0.910, 0.941), dark);
    }
}

vec3 semanticMoodColor(float mood, float dark) {
    vec3 fCol = mix(vec3(0.859, 0.153, 0.467), vec3(0.957, 0.447, 0.714), dark);
    vec3 bCol = mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dark);
    vec3 mCol = mix(vec3(0.145, 0.388, 0.922), vec3(0.376, 0.647, 0.980), dark);
    return mood <= 0.5
        ? mix(fCol, bCol, mood * 2.0)
        : mix(bCol, mCol, (mood - 0.5) * 2.0);
}

void main() {
    vec2 uv = v_uv;
    float aspect = u_res.x / max(u_res.y, 1.0);
    vec2 p = (uv - 0.5) * vec2(aspect, 1.0) + u_parallax * 0.012;
    float t = u_time * (0.14 + u_energy * 0.14);

    vec3 cA, cB, cC;
    studioColors(u_accent, u_dark, cA, cB, cC);
    vec3 voiceRgb = semanticMoodColor(clamp(u_mood, 0.0, 1.0), u_dark);
    if (u_mood_mix > 0.01) {
        cC = mix(cC, voiceRgb, u_mood_mix * 0.55);
    }
    if (u_alert > 0.005) {
        cA = mix(cA, vec3(0.96, 0.24, 0.36), u_alert * 0.64);
        cB = mix(cB, vec3(0.76, 0.11, 0.26), u_alert * 0.68);
        cC = mix(cC, vec3(1.00, 0.42, 0.36), u_alert * 0.56);
    }
    vec3 gold = vec3(0.961, 0.725, 0.259);

    // Domain-warped optical caustic field
    vec2 q = vec2(
        fbm(p * 1.45 + vec2(t * 0.6, -t * 0.35)),
        fbm(p * 1.45 + vec2(-t * 0.45, t * 0.5) + 4.1)
    );
    float warp = fbm(p * 1.9 + q * 1.65 + vec2(t * 0.25, -t * 0.2));
    float caustic = pow(clamp(1.0 - abs(warp * 2.0 - 1.0), 0.0, 1.0), 3.2);
    float ribbon2 = pow(clamp(1.0 - abs(fbm(p * 2.4 - q * 1.3 + t * 0.3) * 2.0 - 1.0), 0.0, 1.0), 4.0);

    // Hero energy pool & gold breakthrough wave locked dead-center to live Slint Vocal Core
    vec2 pUi = (uv - 0.5) * vec2(aspect, 1.0);
    vec2 heroCenter = (vec2(u_orb_center.x, 1.0 - u_orb_center.y) - 0.5) * vec2(aspect, 1.0);
    float dHero = length(pUi - heroCenter);
    float heroPool = exp(-dHero * dHero * mix(2.2, 1.15, u_focus));
    float errVig = smoothstep(0.32, 1.05, length((uv - 0.5) * vec2(1.12, 1.0)));

    // Cursor subtle specular wash
    vec2 mp = (vec2(u_mouse.x, 1.0 - u_mouse.y) - 0.5) * vec2(aspect, 1.0);
    float mousePool = exp(-dot(p - mp, p - mp) * 4.5);

    // Scarce Champagne Gold breakthrough ring
    float recWave = 0.0;
    if (u_record > 0.01) {
        float rr = (1.0 - u_record) * 1.45;
        recWave = exp(-sq((dHero - rr) * 8.5)) * u_record;
    }

    float grain = (hash21(gl_FragCoord.xy + fract(u_time) * 7.0) - 0.5);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    vec3 darkRes = vec3(0.0);
    if (dMix > 0.001) {
        // OBSIDIAN STUDIO: pure neutral obsidian floor + restrained optical caustics
        vec3 bg = mix(vec3(0.031, 0.035, 0.051), vec3(0.051, 0.059, 0.086), smoothstep(0.0, 1.0, uv.y));
        float energy = (0.28 + u_energy * 0.52 + u_focus * 0.36) * clamp(u_glow, 0.0, 1.5);

        vec3 causticTint = mix(cA, cB, clamp(q.x * 1.15, 0.0, 1.0));
        causticTint = mix(causticTint, cC, clamp(ribbon2 * (0.45 + u_energy * 0.35), 0.0, 0.85));

        bg += causticTint * (caustic * 0.105 + ribbon2 * 0.070) * energy * (0.42 + heroPool * 1.15);
        vec3 heroCol = mix(mix(cA, cB, 0.55), voiceRgb, u_mood_mix * 0.48);
        bg += heroCol * heroPool * (0.075 + u_energy * 0.082);
        bg += cA * mousePool * 0.026;
        bg += vec3(0.70, 0.78, 0.95) * exp(-sq((1.0 - uv.y) * 9.0)) * 0.024;
        float goldPool = exp(-dHero * dHero * 7.2);
        bg += gold * (recWave * 0.28 + goldPool * u_record * 0.13);
        if (u_alert > 0.005) {
            float errPulse = 0.85 + 0.15 * sin(u_time * 7.5);
            bg = mix(bg, vec3(0.095, 0.024, 0.038), u_alert * 0.38);
            bg += vec3(0.94, 0.16, 0.28) * heroPool * (0.105 * errPulse) * u_alert;
            bg += vec3(0.60, 0.06, 0.12) * errVig * 0.16 * u_alert;
        }
        bg += vec3(grain * 0.015);
        darkRes = clamp(bg, 0.0, 1.0);
    }

    vec3 lightRes = vec3(0.0);
    if (dMix < 0.999) {
        // PORCELAIN PAPER: warm archival paper + sunlit glass-prism caustics + watercolor wash
        vec3 paper = mix(vec3(0.945, 0.933, 0.902), vec3(0.976, 0.969, 0.951), smoothstep(0.0, 1.0, uv.y));
        float energy = (0.30 + u_energy * 0.44 + u_focus * 0.26) * clamp(u_glow, 0.0, 1.5);

        vec3 paperWhite = vec3(0.975, 0.969, 0.952);
        vec3 washA = mix(paperWhite, cA, u_accent < 0.5 ? 0.28 : (u_accent > 3.5 ? 0.14 : 0.30));
        vec3 washB = mix(paperWhite, cB, u_accent < 0.5 ? 0.22 : (u_accent > 3.5 ? 0.12 : 0.24));
        vec3 washC = mix(paperWhite, cC, u_accent < 0.5 ? 0.24 : (u_accent > 3.5 ? 0.12 : 0.26));

        float prismDiag = sin((p.x * 2.2 - p.y * 1.4) * 3.1 + q.x * 2.6 + t * 0.8) * 0.5 + 0.5;
        vec3 prismTint = mix(washA, mix(washB, washC, prismDiag), clamp(q.y, 0.0, 1.0));

        float inkMask = (caustic * 0.24 + heroPool * 0.30 + ribbon2 * 0.12) * energy;
        vec3 col = mix(paper, prismTint, clamp(inkMask * 0.72, 0.0, 0.42));

        col += vec3(1.0, 0.99, 0.96) * heroPool * 0.035;
        float goldPoolL = exp(-dHero * dHero * 6.5);
        col = mix(col, vec3(0.995, 0.94, 0.78), clamp((recWave * 0.40 + goldPoolL * u_record * 0.16), 0.0, 0.34));
        if (u_alert > 0.005) {
            float errPulse = 0.85 + 0.15 * sin(u_time * 7.5);
            col = mix(col, vec3(0.996, 0.902, 0.916), clamp((0.18 + heroPool * 0.24 * errPulse + errVig * 0.15) * u_alert, 0.0, 0.38));
        }
        float fiber = (vnoise(gl_FragCoord.xy * 0.35) - 0.5) * 0.012 + grain * 0.008;
        col += vec3(fiber);
        lightRes = clamp(col, 0.0, 1.0);
    }

    fragColor = vec4(mix(lightRes, darkRes, dMix), 1.0);
}
"#;

// ═══════════════════════════════════════════════════════════════════════════
// LAYER 2A: RAYMARCHED 3D BLOWN-GLASS VOCAL RESONANCE CORE + 60-TICK BEZEL
//           + GOAL TARGET ARC + 5 ORBITING PSYCHOACOUSTIC PILLAR SATELLITES
// ═══════════════════════════════════════════════════════════════════════════
const CORE_FS: &str = r#"
in vec2 v_uv;
out vec4 fragColor;

uniform float u_time;
uniform float u_energy;
uniform float u_mood;     // 0.0 Female Orchid .. 0.5 Balanced Iris .. 1.0 Male Sapphire
uniform float u_mood_mix; // 0.0 idle .. 1.0 active vocal take / live mic
uniform float u_dark;
uniform float u_hc;
uniform float u_record;
uniform float u_in_goal;
uniform float u_goal_arc; // 0.15..0.95 bezel sweep span
uniform float u_live;
uniform float u_alert;
uniform float u_alert_ag;
uniform float u_accent;
uniform int u_sat_count;
uniform vec4 u_sat_pos[5]; // xyz = 3D orbit pos, w = radius
uniform vec4 u_sat_col[5]; // rgb = semantic pillar color, w = highlighted (>0.5)
uniform float u_any_hover;

const float PI = 3.14159265359;
const float TAU = 6.28318530718;

float sq(float x) { return x * x; }
float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

vec3 aces(vec3 x) {
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

float gyroidField(vec3 p, float t) {
    p *= 3.0;
    float g1 = dot(sin(p + t * 0.62), cos(p.yzx - t * 0.46));
    float g2 = dot(sin(p * 1.95 - t * 0.98), cos(p.zxy * 1.95 + t * 0.74));
    return (g1 * 0.62 + g2 * 0.38);
}

mat2 rot2(float a) {
    float c = cos(a), s = sin(a);
    return mat2(c, -s, s, c);
}

void vocalSpectrum(float energy, float mood, float moodMix, float accent, out vec3 cA, out vec3 cB, out vec3 cC) {
    if (accent < 0.5) {
        cA = vec3(0.133, 0.827, 0.933);
        cB = vec3(0.388, 0.400, 0.945);
        cC = vec3(0.910, 0.475, 0.976);
    } else if (accent < 1.5) {
        cA = vec3(0.204, 0.827, 0.600);
        cB = vec3(0.133, 0.827, 0.933);
        cC = vec3(0.388, 0.400, 0.945);
    } else if (accent < 2.5) {
        cA = vec3(0.984, 0.443, 0.522);
        cB = vec3(0.910, 0.475, 0.976);
        cC = vec3(0.545, 0.361, 0.965);
    } else if (accent < 3.5) {
        cA = vec3(0.176, 0.831, 0.749);
        cB = vec3(0.220, 0.741, 0.973);
        cC = vec3(0.204, 0.827, 0.600);
    } else {
        cA = vec3(0.84, 0.88, 0.95);
        cB = vec3(0.55, 0.62, 0.75);
        cC = vec3(0.95, 0.97, 1.0);
    }

    // Blend smoothly toward live speaker psychoacoustic spectrum when analyzed or live!
    vec3 fA = vec3(0.976, 0.549, 0.796); // luminous rose
    vec3 fB = vec3(0.910, 0.475, 0.976); // orchid
    vec3 fC = vec3(0.560, 0.440, 0.985); // iris depth

    vec3 bA = vec3(0.655, 0.545, 0.980); // balanced violet
    vec3 bB = vec3(0.388, 0.400, 0.945); // indigo
    vec3 bC = vec3(0.133, 0.827, 0.933); // prism cyan

    vec3 mA = vec3(0.376, 0.647, 0.980); // sapphire
    vec3 mB = vec3(0.133, 0.827, 0.933); // ice cyan
    vec3 mC = vec3(0.388, 0.400, 0.945); // deep cobalt

    vec3 vA = mood <= 0.5 ? mix(fA, bA, mood * 2.0) : mix(bA, mA, (mood - 0.5) * 2.0);
    vec3 vB = mood <= 0.5 ? mix(fB, bB, mood * 2.0) : mix(bB, mB, (mood - 0.5) * 2.0);
    vec3 vC = mood <= 0.5 ? mix(fC, bC, mood * 2.0) : mix(bC, mC, (mood - 0.5) * 2.0);

    float mBlend = clamp(moodMix, 0.0, 1.0) * 0.80;
    cA = mix(cA, vA, mBlend);
    cB = mix(cB, vB, mBlend);
    cC = mix(cC, vC, mBlend);

    float wake = smoothstep(0.0, 0.35, energy);
    cA = mix(mix(vec3(0.58, 0.72, 0.90), cA, 0.65), cA, wake);
}

// Premultiplied Porter-Duff "src over dst" — guarantees 0% dark halo fringe on Porcelain Light!
vec4 overPma(vec4 dst, vec3 srcRgb, float srcA) {
    srcA = clamp(srcA, 0.0, 1.0);
    return vec4(srcRgb * srcA + dst.rgb * (1.0 - srcA), srcA + dst.a * (1.0 - srcA));
}

vec4 glowBlend(vec4 dst, vec3 rgb, float strength, float dark) {
    strength = clamp(strength, 0.0, 1.0);
    float d = clamp(dark, 0.0, 1.0);
    vec4 darkOut = vec4(dst.rgb + rgb * strength, max(dst.a, strength * 0.85));
    vec4 lightOut = overPma(dst, rgb, strength * 0.72);
    return mix(lightOut, darkOut, d);
}

void drawSatellites(vec2 p, vec2 coreCenter, bool frontPass, inout vec4 acc) {
    for (int i = 0; i < 5; i++) {
        if (i >= u_sat_count) break;
        vec4 sp = u_sat_pos[i];
        vec4 sc = u_sat_col[i];
        bool isFront = sp.z >= 0.0;
        if (isFront != frontPass) continue;

        bool isHi = sc.w > 0.5;
        float dimFactor = (u_any_hover > 0.5 && !isHi) ? 0.42 : 1.0;
        float depthScale = 1.0 + sp.z * 0.22;
        vec2 spos = sp.xy;
        float sr = sp.w * depthScale * (isHi ? 1.32 : 1.0);
        vec3 srgb = sc.rgb;

        // Curved filament connecting pillar satellite to Vocal Core
        vec2 toCore = coreCenter - spos;
        float len = max(length(toCore), 0.001);
        vec2 dir = toCore / len;
        vec2 perp = vec2(-dir.y, dir.x);
        float proj = clamp(dot(p - spos, dir) / len, 0.0, 1.0);
        vec2 curvePt = mix(spos, coreCenter, proj) + perp * sin(proj * PI) * 0.068;
        float dCurve = length(p - curvePt);

        float ds = length(p - spos);
        float bead = invStep(sr, sr * 0.58, ds);

        if (u_hc > 0.5) {
            vec3 hcInk = u_dark > 0.5 ? vec3(1.0) : vec3(0.0);
            float hcLine = invStep(0.014, 0.004, dCurve)
                         * smoothstep(0.0, 0.10, proj) * invStep(1.0, 0.28, proj);
            acc = overPma(acc, mix(srgb, hcInk, 0.22), hcLine * (isHi ? 0.96 : 0.72) * dimFactor);
            float rim = invStep(sr + 0.014, sr - 0.002, ds);
            acc = overPma(acc, hcInk, rim * dimFactor);
            acc = overPma(acc, srgb, bead * dimFactor);
            if (isHi) {
                float spotRing = invStep(0.016, 0.004, abs(ds - sr * 1.85));
                acc = overPma(acc, hcInk, spotRing * 0.96);
            }
        } else {
            float beads = 0.52 + 0.48 * sin(proj * 26.0 - u_time * (5.2 + u_energy * 3.5) + float(i) * 2.1);
            float streamMask = exp(-dCurve * dCurve * (isHi ? 1300.0 : 1950.0))
                             * smoothstep(0.0, 0.10, proj) * invStep(1.0, 0.28, proj);
            float streamIntensity = streamMask * (0.35 + 0.65 * beads) * (0.45 + 0.55 * min(u_energy + 0.25, 1.0)) * dimFactor;
            acc = glowBlend(acc, srgb, streamIntensity * (isHi ? 1.15 : (u_dark > 0.5 ? 0.88 : 0.76)), u_dark);

            // Glass satellite bead + pure-color halo + bidirectional hover spotlight ring!
            float halo = exp(-ds * ds / max(sr * sr * (isHi ? 8.5 : 5.8), 0.0001)) * dimFactor;
            float spec = invStep(sr * 0.48, 0.0, length(p - spos - vec2(-sr * 0.28, sr * 0.28)));
            vec3 beadCol = mix(srgb, vec3(1.0), 0.30 + spec * 0.70);

            acc = glowBlend(acc, srgb, halo * (isHi ? 0.85 : (u_dark > 0.5 ? 0.55 : 0.34)), u_dark);
            if (isHi) {
                float spotRing = invStep(0.014, 0.003, abs(ds - sr * 1.85));
                acc = overPma(acc, mix(srgb, vec3(1.0), 0.45), spotRing * 0.92);
            }
            acc = overPma(acc, beadCol, bead * dimFactor);
        }
    }
}

void main() {
    vec2 p = (v_uv - 0.5) * 2.0; // [-1, 1]
    float coreR = 0.49;
    bool isHc = u_hc > 0.5;

    // Kinetic shudder when mic clips or audio error occurs (disabled in WCAG AAA High Contrast)
    vec2 errOffset = vec2(0.0);
    vec2 errTrail = vec2(0.0);
    float errAg = clamp(u_alert_ag, 0.0, 1.0);
    if (errAg > 0.005 && !isHc) {
        float et = u_time;
        float jx = sin(et * 10.5) * 0.42 + sin(et * 18.7 + 1.4) * 0.30 + cos(et * 31.1 + 0.7) * 0.16;
        float jy = cos(et * 11.9 + 0.5) * 0.42 + sin(et * 20.3 + 2.6) * 0.30 + sin(et * 33.7 + 1.9) * 0.16;
        errOffset = vec2(jx, jy) * 0.095 * errAg;

        float pt = et - 0.055;
        float px2 = sin(pt * 10.5) * 0.42 + sin(pt * 18.7 + 1.4) * 0.30 + cos(pt * 31.1 + 0.7) * 0.16;
        float py2 = cos(pt * 11.9 + 0.5) * 0.42 + sin(pt * 20.3 + 2.6) * 0.30 + sin(pt * 33.7 + 1.9) * 0.16;
        errTrail = vec2(px2, py2) * 0.095 * errAg;
    }

    vec2 pCore = p - errOffset;
    float rCore = length(pCore);
    vec2 pBezel = p - errOffset * 0.16;
    float rBezel = length(pBezel);

    vec3 cA, cB, cC;
    vocalSpectrum(u_energy, u_mood, u_mood_mix, u_accent, cA, cB, cC);
    vec3 errA = vec3(0.988, 0.282, 0.388);
    vec3 errB = vec3(0.882, 0.114, 0.282);
    vec3 errC = vec3(1.000, 0.480, 0.340);
    if (u_alert > 0.005) {
        cA = mix(cA, errA, u_alert * 0.88);
        cB = mix(cB, errB, u_alert * 0.90);
        cC = mix(cC, errC, u_alert * 0.85);
    }
    vec3 gold = vec3(0.961, 0.725, 0.259);
    vec3 goldHi = vec3(1.0, 0.945, 0.72);
    vec3 emerald = vec3(0.204, 0.827, 0.600);

    vec4 acc = vec4(0.0);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    // 1. Soft optical caustic aura (dark) <-> sunlit rainbow prism cast shadow (light)
    if (!isHc) {
        if (dMix > 0.001) {
            float aura = exp(-rCore * rCore * 3.5) * (0.34 + min(u_energy, 1.2) * 0.36 + u_alert * 0.24) * dMix;
            vec3 auraCol = mix(cA, cB, 0.5 + 0.5 * sin(u_time * 0.6 + pCore.x * 2.5));
            if (u_record > 0.05) auraCol = mix(auraCol, gold, u_record * 0.78);
            acc = glowBlend(acc, auraCol, aura, 1.0);
        }
        if (dMix < 0.999) {
            vec2 cOff = pCore - vec2(0.07, -0.09);
            float cDist = length(cOff);
            float shadow = exp(-cDist * cDist * 5.2) * (0.22 + u_alert * 0.08) * (1.0 - dMix);
            float cAng = dot(cOff, cOff) > 1e-8 ? atan(cOff.y, cOff.x) : 0.0;
            float caustBand = sin(cDist * 18.0 - u_time * 1.4 + cAng * 2.0) * 0.5 + 0.5;
            vec3 prismCast = mix(cA, cB, caustBand);
            if (u_record > 0.05) prismCast = mix(prismCast, gold, u_record * 0.80);
            acc = overPma(acc, prismCast, shadow);
        }
    }

    // 2. Precision 60-tick graduated acoustic harmonic bezel + active Voice Goal arc
    float bezelR = 0.74;
    float ringBand = abs(rBezel - bezelR);
    float guideRing = invStep(isHc ? 0.014 : 0.0085, 0.0015, ringBand)
                    * (isHc ? 0.92 : (0.24 + u_alert * 0.14));
    vec3 tickCol = isHc
        ? mix(vec3(0.04, 0.05, 0.08), vec3(0.98, 0.99, 1.0), dMix)
        : mix(vec3(0.22, 0.26, 0.36), vec3(0.84, 0.90, 0.98), dMix);
    if (u_alert > 0.005 && !isHc) {
        tickCol = mix(tickCol, errA, u_alert * 0.45);
    }
    acc = overPma(acc, tickCol, guideRing);

    float ang = dot(pBezel, pBezel) > 1e-8 ? atan(pBezel.y, pBezel.x) : 0.0;
    float normAng = fract((ang + PI * 0.5) / TAU);
    float cwAng = fract((PI * 0.5 - ang) / TAU);
    float tickIdx = normAng * 60.0;
    float tickDist = abs(fract(tickIdx + 0.5) - 0.5) / 60.0 * TAU * bezelR;
    bool isMajor = mod(floor(tickIdx + 0.5), 5.0) < 0.5;
    float tickHalfLen = isMajor ? 0.044 : 0.021;
    float tickMask = invStep(isMajor ? 0.0068 : 0.0044, 0.0015, tickDist)
                   * invStep(tickHalfLen + 0.006, tickHalfLen - 0.004, ringBand);
    float tickAlpha = tickMask * (isHc ? (isMajor ? 0.96 : 0.62) : (isMajor ? 0.48 : 0.24));
    acc = overPma(acc, tickCol, tickAlpha);

    // Goal Alignment / Acoustic Confidence Arc (12 o'clock clockwise, shifting Emerald -> Gold!)
    float arcSpan = clamp(u_goal_arc, 0.18, 0.96);
    float arcMask = invStep(isHc ? 0.020 : 0.014, 0.003, ringBand)
                  * smoothstep(0.0, 0.018, cwAng)
                  * invStep(arcSpan + 0.018, arcSpan - 0.010, cwAng);
    vec3 arcCol = isHc
        ? (u_alert > 0.5
            ? mix(vec3(0.72, 0.11, 0.11), vec3(1.0, 0.36, 0.46), dMix)
            : mix(vec3(0.01, 0.41, 0.63), vec3(0.22, 0.74, 0.97), dMix))
        : (u_record > 0.05
            ? mix(emerald, gold, u_record)
            : (u_in_goal > 0.5
                ? mix(cA, emerald, clamp(cwAng / max(arcSpan, 0.01), 0.0, 1.0) * 0.78)
                : mix(cA, cC, clamp(cwAng / max(arcSpan, 0.01), 0.0, 1.0))));
    if (u_alert > 0.05 && !isHc) {
        arcCol = mix(arcCol, errA, u_alert * 0.85);
    }
    acc = overPma(acc, arcCol, arcMask * (isHc ? 1.0 : 0.94));
    if (!isHc) {
        float headDist = abs(cwAng - arcSpan);
        float arcHead = exp(-sq(headDist * 38.0)) * invStep(0.032, 0.004, ringBand);
        acc = glowBlend(acc, mix(arcCol, vec3(1.0), 0.52), arcHead, u_dark);
    }

    // Live Mic rhythmic acoustic sonar ring
    if (u_live > 0.5 && !isHc) {
        float lf = fract(u_time * 0.65);
        float lr = 0.54 + lf * 0.38;
        float lp = exp(-sq((rBezel - lr) * 30.0)) * (1.0 - lf) * (0.45 + min(u_energy, 1.0) * 0.50);
        acc = glowBlend(acc, u_record > 0.05 ? gold : cA, lp * 0.65, u_dark);
    }

    // Clipping Alert rapid crimson sonar pulse + kinetic afterimage wake
    if (errAg > 0.005 && u_alert > 0.05 && !isHc) {
        float ef = fract(u_time * 1.35);
        float er = 0.56 + ef * 0.38;
        float ep = exp(-sq((rBezel - er) * 32.0)) * (1.0 - ef) * u_alert * errAg;
        acc = glowBlend(acc, errA, ep * 0.74, u_dark);

        float rTr = length(p - errTrail);
        float wakeRing = invStep(coreR + 0.03, coreR - 0.10, rTr) * smoothstep(coreR * 0.35, coreR * 0.95, rTr);
        acc = glowBlend(acc, errA, wakeRing * 0.34 * errAg, u_dark);
    }

    // Back-hemisphere satellites (behind Vocal Core!)
    drawSatellites(p, errOffset, false, acc);

    // 3. RAYMARCHED 3D BLOWN-GLASS OPTICAL VOCAL CORE (ACES Filmic Obsidian <-> Porcelain Paperweight)
    if (rCore < coreR + 0.025) {
        float edgeAA = invStep(coreR + 0.012, coreR - 0.006, rCore);
        if (isHc) {
            vec3 hcBg = mix(vec3(0.96, 0.98, 1.0), vec3(0.03, 0.04, 0.07), dMix);
            vec3 hcCore = u_alert > 0.5
                ? mix(vec3(0.72, 0.11, 0.11), vec3(1.0, 0.36, 0.46), dMix)
                : mix(vec3(0.01, 0.41, 0.63), vec3(0.22, 0.74, 0.97), dMix);
            float innerRing = invStep(0.030, 0.004, abs(rCore - coreR * 0.62));
            float outerRim = invStep(0.046, 0.008, abs(rCore - (coreR - 0.014)));
            vec3 hcRim = mix(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0), dMix);
            vec3 hcCol = mix(hcBg, hcCore, invStep(coreR * 0.85, coreR * 0.18, rCore) * 0.88);
            hcCol = mix(hcCol, hcRim, clamp(innerRing * 0.55 + outerRim, 0.0, 1.0));
            acc = overPma(acc, hcCol, edgeAA);
        } else {
            float z2 = max(coreR * coreR - rCore * rCore, 0.0);
            float z = sqrt(z2);
            vec3 N = normalize(vec3(pCore, z));
            vec3 V = vec3(0.0, 0.0, 1.0);
            vec3 L1 = normalize(vec3(-0.46, 0.62, 0.63));
            vec3 L2 = normalize(vec3(0.64, -0.44, 0.62));
            float NoV = clamp(dot(N, V), 0.0, 1.0);

            vec3 accum = vec3(0.0);
            float densSum = 0.0;
            vec3 rayDir = refract(-V, N, 1.0 / 1.42);
            vec3 pos = vec3(pCore / coreR, z / coreR);
            float eClamped = min(u_energy, 1.25);
            float spin = u_time * (0.44 + eClamped * 1.05 + u_alert * 1.50);

            for (int s = 0; s < 10; s++) {
                float ft = (float(s) + 0.5) / 10.0;
                vec3 sp = pos + rayDir * (ft * 1.38);
                sp.xz = rot2(spin * 0.62) * sp.xz;
                sp.xy = rot2(spin * 0.25 + ft * 0.65) * sp.xy;
                float g = gyroidField(sp, u_time * (0.58 + eClamped * 0.85 + u_alert * 1.30));
                float ribbon = pow(exp(-abs(g) * (4.7 - min(eClamped + u_alert * 0.5, 1.0) * 0.45)), 1.45);
                float heart = exp(-dot(sp, sp) * 2.5) * (0.24 + min(eClamped + u_alert * 0.6, 1.1) * 0.30);

                vec3 tint = mix(cA, cB, clamp(sp.y * 0.68 + 0.5, 0.0, 1.0));
                tint = mix(tint, cC, clamp(ribbon * 0.72 + sp.x * 0.42, 0.0, 1.0));
                if (u_record > 0.02) {
                    float goldMix = u_record * mix(0.32, 0.62, dMix);
                    tint = mix(tint, mix(gold, goldHi, ribbon * 0.72), goldMix);
                }

                float w = (ribbon * 0.84 + heart * 0.30) * (1.0 - ft * 0.32);
                accum += tint * w;
                densSum += w;
            }
            float fillFactor = clamp(densSum * 0.40, 0.0, 0.88);
            vec3 ribbonCol = accum / max(densSum, 0.38);

            vec3 H1 = normalize(L1 + V);
            vec3 H2 = normalize(L2 + V);
            float specMain = pow(max(dot(N, H1), 0.0), 96.0);
            float specSharp = pow(max(dot(N, H1), 0.0), 300.0);
            float specRim = pow(max(dot(N, H2), 0.0), 28.0);

            vec3 dispRim = vec3(
                pow(1.0 - NoV, 2.7),
                pow(1.0 - NoV, 3.4),
                pow(1.0 - NoV, 4.2)
            ) * mix(mix(cA, cC, 0.48), goldHi, u_record);

            float errFlicker = 1.0 + 0.14 * sin(u_time * 18.0) * u_alert;
            vec3 darkSphere = vec3(0.0);
            if (dMix > 0.001) {
                vec3 obsidianCore = mix(vec3(0.018, 0.024, 0.056), vec3(0.075, 0.014, 0.028), u_alert * 0.75);
                float plasmaGain = (0.68 + min(eClamped + u_alert * 0.55, 1.15) * 0.44) * errFlicker;
                darkSphere = mix(obsidianCore, ribbonCol * plasmaGain, fillFactor * (0.64 + 0.24 * NoV));
                darkSphere *= mix(0.68, 1.0, smoothstep(0.0, 0.34, NoV));
                darkSphere += dispRim * (0.64 + min(eClamped + u_alert * 0.5, 1.0) * 0.24);
                darkSphere += vec3(0.94, 0.98, 1.0) * (specMain * 0.42 + specSharp * 0.88);
                darkSphere += mix(cC, gold, u_record) * specRim * 0.22;
                darkSphere = aces(darkSphere * 1.12);
            }
            vec3 lightSphere = vec3(0.0);
            if (dMix < 0.999) {
                vec3 crystalBase = mix(vec3(0.94, 0.965, 1.0), vec3(0.99, 0.91, 0.93), u_alert * 0.65);
                vec3 deepInk = mix(cA * 0.76, cB * 0.84, 0.5) * 0.88;
                vec3 inkSwirl = mix(deepInk, ribbonCol * 0.94 * errFlicker, 0.74);
                lightSphere = mix(crystalBase, inkSwirl, clamp(fillFactor * 0.84 + 0.14 * (1.0 - NoV), 0.0, 0.85));
                lightSphere *= mix(0.76, 1.0, smoothstep(0.02, 0.30, NoV));
                lightSphere += dispRim * 0.42;
                lightSphere += vec3(1.0) * (specMain * 0.62 + specSharp * 1.0);
                lightSphere = clamp(lightSphere, 0.0, 1.0);
            }
            vec3 sphereCol = mix(lightSphere, darkSphere, dMix);

            float rimLine = invStep(0.042, 0.0, abs(rCore - (coreR - 0.010)));
            vec3 rimTint = mix(mix(vec3(0.86, 0.95, 1.0), vec3(1.0, 0.72, 0.76), u_alert * 0.80), goldHi, u_record);
            sphereCol += rimTint * rimLine * mix(0.55, 0.38, dMix);

            acc = overPma(acc, clamp(sphereCol, 0.0, 1.0), edgeAA);
        }
    }

    // 4. Scarce Champagne Gold expanding corona ring
    if (u_record > 0.02 && !isHc) {
        float rr = coreR + (1.0 - u_record) * 0.42;
        float ring = exp(-sq((rCore - rr) * 62.0)) * u_record;
        acc = glowBlend(acc, goldHi, ring, u_dark);
    }

    // Front-hemisphere satellites (in front of Vocal Core!)
    drawSatellites(p, errOffset, true, acc);

    // Un-premultiply straight RGBA for Slint 1.19 FemtoVG BorrowedOpenGLTexture (0% light halo!)
    float outA = clamp(acc.a, 0.0, 1.0);
    vec3 outRgb = outA > 0.0005 ? clamp(acc.rgb / outA, 0.0, 1.0) : vec3(0.0);
    fragColor = vec4(outRgb, outA);
}
"#;

// ═══════════════════════════════════════════════════════════════════════════
// LAYER 2B: FOCUS MIRROR GLOWING CATMULL-ROM LIVE PITCH RIBBON FBO
// ═══════════════════════════════════════════════════════════════════════════
const RIBBON_FS: &str = r#"
in vec2 v_uv;
out vec4 fragColor;

uniform float u_time;
uniform float u_dark;
uniform float u_hc;
uniform float u_record;
uniform float u_alert;
uniform float u_goal_mode; // 0=none, 1=female, 2=male, 3=nonbinary
uniform vec2 u_goal_band;  // (low_norm, high_norm) in 0..1
uniform float u_samples[64]; // 0..1 pitch norm, <0 = unvoiced gap

float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

vec4 overW(vec4 dst, vec3 rgb, float a) {
    a = clamp(a, 0.0, 1.0);
    return vec4(rgb * a + dst.rgb * (1.0 - a), a + dst.a * (1.0 - a));
}

// Catmull-Rom interpolation that cleanly returns < 0.0 across unvoiced gaps
float samplePitchCubic(float x) {
    float idx = clamp(x, 0.0, 1.0) * 63.0;
    int i1 = int(floor(idx));
    int i2 = min(i1 + 1, 63);
    float y1 = u_samples[i1];
    float y2 = u_samples[i2];
    if (y1 < 0.0 || y2 < 0.0) {
        return -1.0;
    }
    int i0 = max(i1 - 1, 0);
    int i3 = min(i1 + 2, 63);
    float y0 = u_samples[i0] >= 0.0 ? u_samples[i0] : y1;
    float y3 = u_samples[i3] >= 0.0 ? u_samples[i3] : y2;
    float t = fract(idx);
    float t2 = t * t;
    float t3 = t2 * t;
    float v = 0.5 * ((2.0 * y1)
        + (-y0 + y2) * t
        + (2.0 * y0 - 5.0 * y1 + 4.0 * y2 - y3) * t2
        + (-y0 + 3.0 * y1 - 3.0 * y2 + y3) * t3);
    return clamp(v, 0.0, 1.0);
}

vec3 pitchHeightColor(float yNorm, float dMix) {
    vec3 lowC = mix(vec3(0.145, 0.388, 0.922), vec3(0.376, 0.647, 0.980), dMix);
    vec3 midC = mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dMix);
    vec3 hiC  = mix(vec3(0.859, 0.153, 0.467), vec3(0.957, 0.447, 0.714), dMix);
    return yNorm <= 0.48
        ? mix(lowC, midC, yNorm / 0.48)
        : mix(midC, hiC, (yNorm - 0.48) / 0.52);
}

void main() {
    vec2 uv = v_uv;
    float padX = 0.022;
    float padBot = 0.10;
    float padTop = 0.12;
    float plotH = 1.0 - padBot - padTop;
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));
    bool isHc = u_hc > 0.5;

    vec4 acc = vec4(0.0);
    vec3 gold = isHc
        ? mix(vec3(0.443, 0.247, 0.071), vec3(1.0, 0.839, 0.400), dMix)
        : mix(vec3(0.561, 0.373, 0.0), vec3(0.961, 0.725, 0.259), dMix);
    vec3 emerald = isHc
        ? mix(vec3(0.024, 0.306, 0.231), vec3(0.400, 0.941, 0.714), dMix)
        : mix(vec3(0.016, 0.471, 0.341), vec3(0.204, 0.827, 0.600), dMix);

    // 1. Shaded Voice Goal Target Pitch Band
    float bandLo = padBot + clamp(u_goal_band.x, 0.0, 1.0) * plotH;
    float bandHi = padBot + clamp(u_goal_band.y, 0.0, 1.0) * plotH;
    vec3 bandCol = emerald;
    if (u_goal_mode > 0.5 && u_goal_mode < 1.5) {
        bandCol = isHc
            ? mix(vec3(0.514, 0.094, 0.263), vec3(1.0, 0.580, 0.808), dMix)
            : mix(vec3(0.745, 0.094, 0.392), vec3(0.957, 0.447, 0.714), dMix);
    } else if (u_goal_mode > 1.5 && u_goal_mode < 2.5) {
        bandCol = isHc
            ? mix(vec3(0.114, 0.251, 0.686), vec3(0.502, 0.800, 1.0), dMix)
            : mix(vec3(0.114, 0.361, 0.839), vec3(0.376, 0.647, 0.980), dMix);
    } else if (u_goal_mode > 2.5) {
        bandCol = isHc
            ? mix(vec3(0.357, 0.129, 0.714), vec3(0.796, 0.698, 1.0), dMix)
            : mix(vec3(0.486, 0.227, 0.929), vec3(0.655, 0.545, 0.980), dMix);
    }
    if (u_record > 0.05) {
        bandCol = mix(bandCol, gold, u_record * 0.75);
    }
    if (uv.y >= bandLo && uv.y <= bandHi) {
        acc = overW(acc, bandCol, isHc ? 0.16 : mix(0.11, 0.14, dMix));
    }
    float dash = step(0.42, fract(uv.x * 54.0));
    float bLineLo = invStep(isHc ? 0.018 : 0.012, 0.002, abs(uv.y - bandLo)) * dash;
    float bLineHi = invStep(isHc ? 0.018 : 0.012, 0.002, abs(uv.y - bandHi)) * dash;
    acc = overW(acc, bandCol, max(bLineLo, bLineHi) * (isHc ? 0.90 : mix(0.38, 0.45, dMix)));

    // 2. Subtle horizontal instrument gridlines
    for (int g = 1; g <= 3; g++) {
        float gy = padBot + plotH * (float(g) * 0.25);
        float gDash = step(0.55, fract(uv.x * 38.0));
        float gln = invStep(0.009, 0.001, abs(uv.y - gy)) * gDash;
        vec3 gCol = isHc
            ? mix(vec3(0.15, 0.18, 0.24), vec3(0.75, 0.80, 0.90), dMix)
            : mix(vec3(0.24, 0.28, 0.38), vec3(0.85, 0.90, 1.0), dMix);
        acc = overW(acc, gCol, gln * (isHc ? 0.42 : mix(0.09, 0.08, dMix)));
    }

    // 3. Catmull-Rom glowing live pitch curve with silky unvoiced gap taper
    float sx = clamp((uv.x - padX) / (1.0 - padX * 2.0), 0.0, 1.0);
    float pVal = samplePitchCubic(sx);
    if (pVal >= 0.0 && uv.x >= padX && uv.x <= 1.0 - padX) {
        float idxF = sx * 63.0;
        int i1 = int(floor(idxF));
        int i2 = min(i1 + 1, 63);
        float frac = fract(idxF);
        float gapFade = 1.0;
        if (i1 > 0 && u_samples[i1 - 1] < 0.0) {
            gapFade = min(gapFade, smoothstep(0.0, 0.85, frac));
        }
        if (i2 < 63 && u_samples[i2 + 1] < 0.0) {
            gapFade = min(gapFade, invStep(1.0, 0.15, frac));
        }

        float curveY = padBot + pVal * plotH;
        vec3 strokeCol = isHc
            ? mix(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0), dMix)
            : pitchHeightColor(pVal, dMix);
        if (u_alert > 0.05 && u_record <= 0.05) {
            vec3 aCol = isHc
                ? mix(vec3(0.533, 0.075, 0.216), vec3(1.0, 0.549, 0.620), dMix)
                : vec3(0.961, 0.263, 0.380);
            strokeCol = mix(strokeCol, aCol, isHc ? 0.90 : u_alert * 0.65);
        }
        if (u_record > 0.05) {
            strokeCol = mix(strokeCol, gold, isHc ? 0.85 : u_record * mix(0.28, 0.45, dMix));
        }

        float dy = abs(uv.y - curveY);
        if (isHc) {
            float line = invStep(0.032, 0.008, dy) * gapFade;
            acc = overW(acc, strokeCol, line);
        } else {
            // Translucent area wash below curve (strictly edge0 < edge1)
            if (uv.y >= padBot && uv.y <= curveY) {
                float vGrad = smoothstep(padBot, max(curveY, padBot + 0.001), uv.y);
                float shimmer = 0.88 + 0.12 * sin(uv.x * 16.0 - u_time * 3.5);
                float fillA = pow(max(vGrad, 0.0), 1.7) * mix(0.16, 0.30, dMix) * shimmer * gapFade;
                acc = overW(acc, strokeCol, fillA);
            }

            float halo = exp(-dy * dy * 380.0) * mix(0.20, 0.46, dMix) * gapFade;
            float line = invStep(0.026, 0.006, dy) * gapFade;
            vec4 haloDark = vec4(acc.rgb + strokeCol * halo, max(acc.a, halo * 0.82));
            vec4 haloLight = overW(acc, strokeCol, halo * 0.62);
            acc = mix(haloLight, haloDark, dMix);
            acc = overW(acc, mix(strokeCol, vec3(1.0), mix(0.08, 0.32, dMix)), line);
        }
    }

    // 4. Live lead beacon dot on the rightmost voiced sample
    float lastVal = -1.0;
    float lastIdx = 63.0;
    for (int i = 63; i >= 0; i--) {
        if (u_samples[i] >= 0.0) {
            lastVal = u_samples[i];
            lastIdx = float(i);
            break;
        }
    }
    if (lastVal >= 0.0) {
        vec2 tip = vec2(padX + (lastIdx / 63.0) * (1.0 - padX * 2.0), padBot + lastVal * plotH);
        vec2 dTip = (uv - tip) * vec2(7.0, 1.0);
        float rTip = length(dTip);
        if (isHc) {
            float tipRim = invStep(0.080, 0.048, rTip);
            float tipDot = invStep(0.056, 0.024, rTip);
            vec3 tipInk = mix(vec3(0.0), vec3(1.0), dMix);
            vec3 tipCol = u_record > 0.05 ? gold : bandCol;
            acc = overW(acc, tipInk, tipRim);
            acc = overW(acc, tipCol, tipDot);
        } else {
            float tipHalo = exp(-rTip * rTip * 20.0) * mix(0.32, 0.74, dMix);
            float tipDot = invStep(0.064, 0.022, rTip);
            vec3 tipCol = u_record > 0.05 ? gold : pitchHeightColor(lastVal, dMix);
            vec4 tipDark = vec4(acc.rgb + tipCol * tipHalo, max(acc.a, tipHalo * 0.72));
            vec4 tipLight = overW(acc, tipCol, tipHalo * 0.64);
            acc = mix(tipLight, tipDark, dMix);
            acc = overW(acc, mix(tipCol, vec3(1.0), 0.50), tipDot);
        }
    }

    float edgeFade = smoothstep(0.0, 0.06, uv.x) * invStep(1.0, 0.97, uv.x);
    float outA = clamp(acc.a * edgeFade, 0.0, 1.0);
    vec3 outRgb = acc.a > 0.0005 ? clamp(acc.rgb / acc.a, 0.0, 1.0) : vec3(0.0);
    fragColor = vec4(outRgb, outA);
}
"#;

// ═══════════════════════════════════════════════════════════════════════════
// LAYER 2C: 1:1 PHYSICAL-PIXEL VOICE JOURNEY ACOUSTIC OBSERVATORY STAR MAP
// ═══════════════════════════════════════════════════════════════════════════
const STARMAP_FS: &str = r#"
in vec2 v_uv;
out vec4 fragColor;

uniform vec2 u_res;
uniform float u_aspect;
uniform float u_corner_frac;
uniform float u_time;
uniform float u_dark;
uniform float u_hc;
uniform float u_accent;
uniform float u_energy;
uniform float u_record;
uniform float u_alert;
uniform vec2 u_goal_band;
uniform vec2 u_parallax;
uniform int u_star_count;
uniform vec4 u_star_pos[16]; // xy = pos, z = size, w = in_goal (>0.5)
uniform vec4 u_star_col[16]; // rgb = color, w = brightness (>1.2 hovered/active sonar)

float sq(float x) { return x * x; }
float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

float hash21(vec2 p) {
    p = fract(p * vec2(234.34, 435.345));
    p += dot(p, p + 34.23);
    return fract(p.x * p.y);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i + vec2(0.0, 0.0)), hash21(i + vec2(1.0, 0.0)), u.x),
        mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
        u.y
    );
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 r = mat2(0.80, -0.60, 0.60, 0.80);
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = r * p * 2.06 + vec2(3.1, 7.4);
        a *= 0.5;
    }
    return v;
}

float sdSegment(vec2 p, vec2 a, vec2 b, out float segT) {
    vec2 pa = p - a, ba = b - a;
    segT = clamp(dot(pa, ba) / max(dot(ba, ba), 0.00001), 0.0, 1.0);
    return length(pa - ba * segT);
}

vec3 pinpointStars(
    vec2 uv, vec2 asp, float px, float scale, float density, float drift,
    vec2 par, float time, float seed, float darkMix
) {
    vec2 flow = vec2(time * drift, sin(time * 0.22 + seed) * 0.008);
    vec2 p = (uv + flow + par) * asp * scale + seed * 7.1;
    vec2 id = floor(p);
    vec2 gv = fract(p) - 0.5;
    float rnd = hash21(id + seed * 13.7);
    if (rnd < density) return vec3(0.0);
    vec2 offs = (vec2(hash21(id + 31.1), hash21(id + 73.9)) - 0.5) * 0.68;
    vec2 dv = (gv - offs) / scale;
    float d = length(dv);
    float mag = fract(rnd * 97.3);

    float rDot = mix(0.60, 1.30, 1.0 - mag) * px;
    float core = invStep(rDot + 0.62 * px, max(0.0, rDot - 0.35 * px), d);
    float tightHalo = exp(-d * d / max(rDot * rDot * 4.2, 0.0000005)) * 0.16;

    float glint = 0.0;
    if (mag < 0.16) {
        float gLen = rDot * 4.2;
        glint = (exp(-abs(dv.y) / (0.65 * px)) * exp(-abs(dv.x) / gLen)
               + exp(-abs(dv.x) / (0.65 * px)) * exp(-abs(dv.y) / gLen)) * 0.42;
    }
    float tw = 0.60 + 0.40 * sin(time * (2.2 + mag * 4.0) + rnd * 180.0);
    vec3 darkTint = mix(vec3(0.78, 0.91, 1.0), vec3(1.0, 0.94, 0.82), fract(rnd * 43.1));
    vec3 lightTint = mix(vec3(0.22, 0.30, 0.54), vec3(0.54, 0.40, 0.18), fract(rnd * 43.1));
    vec3 tint = mix(lightTint, darkTint, darkMix);
    return tint * (core + tightHalo + glint) * tw * (0.50 + 0.50 * (1.0 - mag));
}

void nebulaPalette(float idx, out vec3 cA, out vec3 cB) {
    if (idx < 0.5) {
        cA = vec3(0.09, 0.62, 0.88);
        cB = vec3(0.58, 0.30, 0.90);
    } else if (idx < 1.5) {
        cA = vec3(0.10, 0.74, 0.52);
        cB = vec3(0.14, 0.58, 0.88);
    } else if (idx < 2.5) {
        cA = vec3(0.88, 0.24, 0.46);
        cB = vec3(0.58, 0.26, 0.88);
    } else if (idx < 3.5) {
        cA = vec3(0.12, 0.70, 0.64);
        cB = vec3(0.18, 0.62, 0.86);
    } else {
        cA = vec3(0.54, 0.60, 0.70);
        cB = vec3(0.40, 0.46, 0.56);
    }
}

vec2 liveStarPos(int i, vec4 sp, float aspect, float time, vec2 parallax) {
    float fi = float(i);
    float spd = 0.75 + mod(fi, 5.0) * 0.14;
    float amp = 0.012;
    vec2 orbit = vec2(
        sin(time * spd + fi * 1.93) * (amp / max(aspect, 1.0)),
        cos(time * (spd * 0.86) + fi * 2.41) * amp
    );
    return sp.xy + orbit + parallax * vec2(0.010 / max(aspect, 1.0), 0.010);
}

vec3 meteorStreak(vec2 uvAsp, float aspect, float px, float time, float period, float phaseOff, vec3 mCol) {
    float tShift = time + phaseOff;
    float cyc = floor(tShift / period);
    float ft = fract(tShift / period);
    float dur = 0.42;
    if (ft >= dur) return vec3(0.0);
    float mp = ft / dur;
    float fadeM = sin(mp * 3.14159265);
    float sx0 = 0.08 + hash21(vec2(cyc, 1.7 + phaseOff)) * 0.62;
    float sy0 = 0.74 + hash21(vec2(cyc, 4.3 + phaseOff)) * 0.20;
    vec2 mDir = normalize(vec2(0.92, -0.26));
    vec2 head = vec2(sx0 * aspect, sy0) + mDir * (mp * (1.28 + 0.32 * hash21(vec2(cyc, 9.1))));
    vec2 tail = head - mDir * (0.38 * (0.35 + 0.65 * fadeM));
    float mSegT = 0.0;
    float md = sdSegment(uvAsp, tail, head, mSegT);
    float mLine = invStep(1.15 * px, 0.15 * px, md) * pow(max(mSegT, 0.0), 1.65) * fadeM;
    float mGlow = exp(-md * md / max(8.0 * px * px, 0.0000005)) * sq(mSegT) * fadeM * 0.32;
    float mHead = invStep(2.0 * px, 0.3 * px, length(uvAsp - head)) * fadeM;
    return mCol * (mLine * 1.15 + mGlow + mHead * 1.65);
}

void main() {
    vec2 uv = v_uv;
    float aspect = clamp(u_aspect, 1.2, 10.0);
    vec2 asp = vec2(aspect, 1.0);
    vec2 uvAsp = uv * asp;
    float px = 1.0 / max(u_res.y, 1.0);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    vec3 nebA, nebB;
    nebulaPalette(u_accent, nebA, nebB);
    bool isHc = u_hc > 0.5;
    vec3 gold = isHc
        ? mix(vec3(0.443, 0.247, 0.071), vec3(1.0, 0.839, 0.400), dMix)
        : mix(vec3(0.561, 0.373, 0.0), vec3(0.961, 0.725, 0.259), dMix);
    vec3 goldHi = vec3(1.0, 0.945, 0.72);
    vec3 errCol = vec3(0.96, 0.22, 0.36);

    if (u_alert > 0.01) {
        nebA = mix(nebA, errCol, u_alert * 0.74);
        nebB = mix(nebB, vec3(0.74, 0.10, 0.26), u_alert * 0.78);
    }
    if (u_record > 0.02) {
        nebA = mix(nebA, gold, u_record * 0.72);
        nebB = mix(nebB, goldHi, u_record * 0.48);
    }

    // 1. Deep Observatory Void + Folded Aurora Silk Curtain (or crisp AAA flat surface in HC)
    vec3 col;
    if (isHc) {
        col = mix(vec3(1.0, 1.0, 1.0), vec3(0.024, 0.031, 0.047), dMix);
    } else {
        vec2 np = uv * vec2(aspect * 1.15, 2.25) + u_parallax * 0.04;
        float tNeb = u_time * (0.16 + u_energy * 0.18);
        float n1 = fbm(np + vec2(tNeb, -tNeb * 0.32));
        float n2 = fbm(np * 2.1 - vec2(tNeb * 0.85, tNeb * 0.40) + n1 * 1.45);
        float wave = sin(uv.x * 5.2 - u_time * 0.45) * 0.065 + (n1 - 0.5) * 0.12;
        float band = exp(-sq((uv.y - (0.48 + uv.x * 0.12 + wave)) * 4.2));
        float ridge1 = pow(clamp(1.0 - abs(n2 * 2.0 - 1.0), 0.0, 1.0), 5.5) * band;
        float ridge2 = pow(clamp(1.0 - abs(fbm(np * 3.1 + vec2(tNeb * 0.6, n2 * 1.3)) * 2.0 - 1.0), 0.0, 1.0), 6.5) * band;
        float auroraGain = 0.92 + u_energy * 0.42 + u_record * 0.40 + u_alert * 0.30;

        vec3 bgDark = mix(vec3(0.016, 0.021, 0.042), vec3(0.032, 0.040, 0.074), smoothstep(0.0, 1.0, uv.y));
        vec3 nebTint = mix(nebA, nebB, clamp(uv.x * 0.85 + n1 * 0.25, 0.0, 1.0));
        bgDark += nebTint * (band * 0.055 + ridge1 * 0.16 + ridge2 * 0.12) * auroraGain;
        bgDark *= 0.86 + 0.14 * smoothstep(0.0, 0.28, uv.y);

        vec3 bgLight = mix(vec3(0.950, 0.940, 0.914), vec3(0.984, 0.978, 0.962), smoothstep(0.0, 1.0, uv.y));
        vec3 lightNeb = mix(vec3(0.84, 0.90, 0.96), mix(nebA, nebB, uv.x) * 0.42 + 0.58, 0.50);
        bgLight = mix(bgLight, lightNeb, clamp((band * 0.12 + ridge1 * 0.22 + ridge2 * 0.16) * auroraGain, 0.0, 0.42));
        col = mix(bgLight, bgDark, dMix);
    }

    // Subtle Voice Goal Target Pitch Horizon Band across the Observatory Sky
    if (u_goal_band.y > u_goal_band.x + 0.02) {
        float gLo = 0.14 + u_goal_band.x * 0.72;
        float gHi = 0.14 + u_goal_band.y * 0.72;
        vec3 gTint = gold;
        if (uv.y >= gLo && uv.y <= gHi) {
            col = mix(col, gTint, isHc ? 0.10 : mix(0.045, 0.055, dMix));
        }
        float gd = step(0.45, fract(uv.x * 58.0));
        float gl = max(invStep((isHc ? 1.5 : 1.0) * px, 0.15 * px, abs(uv.y - gLo)),
                       invStep((isHc ? 1.5 : 1.0) * px, 0.15 * px, abs(uv.y - gHi))) * gd;
        col = mix(col, gTint, gl * (isHc ? 0.72 : mix(0.24, 0.28, dMix)));
    }

    // 2. Razor-Sharp 1px Celestial Reticle + Counter-Rotating Astrolabe Rings + Sweeping Radar Beam
    vec2 cc = (uv - vec2(0.5, 0.50)) * asp;
    float cr = length(cc);
    vec3 gridCol = isHc
        ? mix(vec3(0.18, 0.22, 0.30), vec3(0.68, 0.74, 0.86), dMix)
        : mix(vec3(0.24, 0.30, 0.46), vec3(0.68, 0.82, 1.0), dMix);
    if (!isHc && u_record > 0.05) gridCol = mix(gridCol, gold, u_record * 0.72);

    float cell = 0.28;
    vec2 gMod = abs(fract((uvAsp - vec2(aspect * 0.5, 0.50)) / cell + 0.5) - 0.5) * cell;
    float chartLines = max(
        invStep(0.95 * px, 0.15 * px, gMod.x),
        invStep(0.95 * px, 0.15 * px, gMod.y)
    );
    if (isHc) {
        col = mix(col, gridCol, clamp(chartLines * 0.32, 0.0, 0.40));
    } else {
        float crossTick = (invStep(0.95 * px, 0.15 * px, gMod.x) * invStep(5.0 * px, 3.0 * px, gMod.y)
                         + invStep(0.95 * px, 0.15 * px, gMod.y) * invStep(5.0 * px, 3.0 * px, gMod.x));
        col = mix(col, gridCol, clamp(chartLines * 0.045 + crossTick * 0.11, 0.0, 0.22));

        float ring1 = invStep(1.05 * px, 0.15 * px, abs(cr - 0.34));
        float ring2 = invStep(1.05 * px, 0.15 * px, abs(cr - 0.70));
        float ring3 = invStep(1.05 * px, 0.15 * px, abs(cr - 1.14));
        float ring4 = invStep(1.05 * px, 0.15 * px, abs(cr - 1.60));
        float cAng = dot(cc, cc) > 1e-8 ? atan(cc.y, cc.x) : 0.0;
        float rotA = cAng - u_time * (0.14 + u_energy * 0.14);
        float rotB = cAng + u_time * (0.10 + u_energy * 0.10);
        float tickPhaseA = abs(fract(rotA * 60.0 / 6.2831853 + 0.5) - 0.5) / 60.0 * 6.2831853 * cr;
        float tickPhaseB = abs(fract(rotB * 72.0 / 6.2831853 + 0.5) - 0.5) / 72.0 * 6.2831853 * cr;
        float tickMask = invStep(0.95 * px, 0.15 * px, tickPhaseA) * invStep(0.022, 0.004, abs(cr - 0.70))
                       + invStep(0.95 * px, 0.15 * px, tickPhaseB) * invStep(0.022, 0.004, abs(cr - 1.14));
        float gridAlpha = (ring1 * 0.55 + ring2 * 0.85 + ring3 * 0.60 + ring4 * 0.35 + tickMask * 0.95) * 0.15;
        col = mix(col, gridCol, clamp(gridAlpha, 0.0, 0.38));

        float sweepSpd = 0.62 + u_energy * 0.68;
        float sweepAng = fract((cAng - u_time * sweepSpd) / 6.2831853);
        float beam = pow(clamp(1.0 - sweepAng * 5.6, 0.0, 1.0), 2.8) * invStep(1.26, 0.08, cr);
        float leadArcDist = sweepAng * 6.2831853 * cr;
        float leadLine = invStep(1.35 * px, 0.15 * px, leadArcDist) * invStep(1.20, 0.06, cr);
        vec3 sweepCol = u_record > 0.05 ? mix(nebA, goldHi, u_record) : nebA;
        float beamStr = 0.08 + u_energy * 0.05;
        col = mix(mix(col, sweepCol, clamp(beam * beamStr * 0.8 + leadLine * 0.35, 0.0, 0.32)),
                  col + sweepCol * (beam * beamStr + leadLine * 0.38), dMix);
    }

    // 3. Three Razor-Sharp Parallax Pinpoint Background Star Layers
    if (!isHc) {
        float sMult = 1.0 + u_energy * 1.4;
        vec3 sfFar  = pinpointStars(uv, asp, px, 24.0, 0.78, 0.007 * sMult, u_parallax * 0.007, u_time, 1.3, dMix);
        vec3 sfMid  = pinpointStars(uv, asp, px, 14.0, 0.81, 0.015 * sMult, u_parallax * 0.015, u_time, 5.7, dMix);
        vec3 sfNear = pinpointStars(uv, asp, px,  8.5, 0.87, 0.026 * sMult, u_parallax * 0.024, u_time, 11.2, dMix);
        vec3 starfield = sfFar * 0.58 + sfMid * 0.86 + sfNear * 1.0;
        col = mix(col - starfield * 0.38, col + starfield, dMix);
    }

    // 4. Dual Staggered 1px Shooting Stars
    if (!isHc) {
        float mRate = 1.0 + u_energy * 0.45;
        vec3 mCol1 = mix(vec3(0.18, 0.46, 0.80), mix(vec3(0.86, 0.97, 1.0), goldHi, u_record * 0.8), dMix);
        vec3 mCol2 = mix(vec3(0.45, 0.24, 0.72), nebA * 0.5 + 0.5, dMix);
        vec3 met = meteorStreak(uvAsp, aspect, px, u_time * mRate, 2.7, 0.4, mCol1)
                 + meteorStreak(uvAsp, aspect, px, u_time * mRate, 3.9, 2.0, mCol2);
        col = mix(mix(col, mCol1, clamp(length(met) * 0.55, 0.0, 0.85)), col + met, dMix);
    }

    // 5. Chronological Take Constellation Filaments + Zipping Acoustic Energy Packets
    for (int i = 0; i < 15; i++) {
        if (i + 1 >= u_star_count) break;
        vec4 a = u_star_pos[i];
        vec4 b = u_star_pos[i + 1];
        vec2 pa = (isHc ? a.xy : liveStarPos(i, a, aspect, u_time, u_parallax)) * asp;
        vec2 pb = (isHc ? b.xy : liveStarPos(i + 1, b, aspect, u_time, u_parallax)) * asp;
        float segT = 0.0;
        float d = sdSegment(uvAsp, pa, pb, segT);
        float line = invStep((isHc ? 2.0 : 1.15) * px, 0.2 * px, d);

        if (isHc) {
            vec3 lc = mix(vec3(0.06, 0.09, 0.16), vec3(0.89, 0.91, 0.96), dMix);
            col = mix(col, lc, line * 0.92);
        } else {
            float pSpeed = 0.52 + u_energy * 0.70;
            float pulsePos = fract(u_time * pSpeed + float(i) * 0.29);
            float dTail = pulsePos - segT;
            float packet = (dTail >= 0.0 && dTail < 0.26)
                ? exp(-dTail * 15.0) * smoothstep(0.0, 0.05, segT) * invStep(1.0, 0.95, segT)
                : 0.0;
            float headGlow = exp(-sq((segT - pulsePos) * 32.0)) * smoothstep(0.0, 0.05, segT) * invStep(1.0, 0.95, segT);
            float pulseLine = invStep(2.0 * px, 0.2 * px, d) * (packet * 0.92 + headGlow * 1.30);

            vec3 lc = mix(vec3(0.24, 0.32, 0.52), vec3(0.68, 0.84, 1.0), dMix);
            vec3 pc = mix(u_star_col[i + 1].rgb, vec3(1.0), 0.55 * dMix);
            col = mix(col, lc, line * (0.34 + 0.18 * dMix));
            col = mix(mix(col, pc, clamp(pulseLine * 0.78, 0.0, 1.0)), col + pc * pulseLine * 1.20, dMix);
        }
    }

    // 6. Take Stars (Crisp AAA Discs & Rings in HC vs JWST Diffraction Jewels in Normal mode)
    for (int i = 0; i < 16; i++) {
        if (i >= u_star_count) break;
        vec4 sp = u_star_pos[i];
        vec4 sc = u_star_col[i];
        vec2 liveP = isHc ? sp.xy : liveStarPos(i, sp, aspect, u_time, u_parallax);
        vec2 d = (uv - liveP) * asp;
        float dist = length(d);

        float bright = sc.w;
        bool inGoal = sp.w > 0.5;
        float boost = bright > 1.2 ? 1.28 : 1.0;
        float rCore = (2.10 + sp.z * 2.60) * px * boost;

        if (isHc) {
            vec3 hcInk = mix(vec3(0.0), vec3(1.0), dMix);
            float rDisc = rCore * 1.45;
            float outline = invStep(rDisc + 2.0 * px, rDisc + 0.6 * px, dist);
            float disc = invStep(rDisc + 0.6 * px, max(0.0, rDisc - 0.6 * px), dist);
            float nuc = invStep(rDisc * 0.36 + 0.4 * px, 0.0, dist);
            col = mix(col, hcInk, outline);
            col = mix(col, sc.rgb, disc);
            col = mix(col, hcInk, nuc * 0.90);
            if (inGoal || bright > 1.2) {
                float ringR = rDisc + 4.5 * px;
                float ring = invStep(1.8 * px, 0.3 * px, abs(dist - ringR));
                col = mix(col, inGoal ? gold : hcInk, ring);
            }
        } else {
            float twinkle = 0.84 + 0.16 * sin(u_time * (2.8 + mod(float(i), 5.0) * 0.65) + float(i) * 2.17);
            float core = invStep(rCore + 0.80 * px, max(0.0, rCore - 0.55 * px), dist) * bright;
            float tightHalo = exp(-dist * dist / max(rCore * rCore * 8.0, 0.0000005)) * 0.62 * bright * twinkle;
            float softAura  = exp(-dist * dist / max(rCore * rCore * 28.0, 0.0000005)) * 0.11 * bright * twinkle;

            float spikeBreath = 0.88 + 0.22 * twinkle + u_energy * 0.16;
            float spikeLen = rCore * (8.0 + sp.z * 7.0) * boost * spikeBreath;
            float spikeThin = 0.82 * px;
            float spX = exp(-abs(d.y) / spikeThin) * exp(-abs(d.x) / spikeLen);
            float spY = exp(-abs(d.x) / spikeThin) * exp(-abs(d.y) / spikeLen);
            vec2 d45 = vec2(d.x + d.y, d.x - d.y) * 0.70710678;
            float diagLen = spikeLen * 0.45;
            float spDiag = (exp(-abs(d45.y) / (0.74 * px)) * exp(-abs(d45.x) / diagLen)
                          + exp(-abs(d45.x) / (0.74 * px)) * exp(-abs(d45.y) / diagLen)) * 0.40;
            float spikes = (spX + spY + spDiag) * 0.94 * bright * twinkle;

            vec3 starRgbDark = inGoal ? mix(sc.rgb, goldHi, 0.42) : sc.rgb;
            vec3 starRgbLight = inGoal ? gold : sc.rgb;
            vec3 darkStar = col + starRgbDark * (tightHalo + softAura + spikes * 0.96);
            darkStar = mix(darkStar, mix(starRgbDark, vec3(1.0), 0.88), clamp(core, 0.0, 1.0));
            float pin = invStep(rCore * 0.62 + 0.4 * px, 0.0, dist) * bright;
            darkStar += vec3(0.50) * pin;

            vec3 lightStar = mix(col, starRgbLight, clamp(tightHalo * 0.55 + spikes * 0.52, 0.0, 0.88));
            lightStar = mix(lightStar, mix(starRgbLight, vec3(0.08, 0.10, 0.18), 0.28), clamp(core, 0.0, 1.0));
            col = mix(lightStar, darkStar, dMix);

            // Crisp Champagne Gold Halo Ring around in-Goal takes
            if (inGoal) {
                float gRing = invStep(1.25 * px, 0.2 * px, abs(dist - rCore * 2.55));
                col = mix(mix(col, gold, clamp(gRing * 0.82, 0.0, 1.0)), col + goldHi * gRing * 0.92, dMix);
            }

            // Concentric true-circle sonar ping ripples on active/hovered take star
            if (bright > 1.2) {
                for (int rIdx = 0; rIdx < 2; rIdx++) {
                    float pulse = fract(u_time * 0.95 + float(rIdx) * 0.5);
                    float pr = rCore * 2.1 + pulse * 0.145;
                    float ring = invStep(1.20 * px, 0.15 * px, abs(dist - pr)) * pow(max(1.0 - pulse, 0.0), 1.25);
                    vec3 rc = mix(starRgbLight, vec3(1.0), 0.55 * dMix);
                    col = mix(mix(col, rc, clamp(ring * 0.80, 0.0, 1.0)), col + rc * ring * 1.15, dMix);
                }
            }
        }
    }

    // Exact 1px-antialiased rounded-corner SDF mask in physical display pixels
    vec2 halfBox = 0.5 * u_res;
    float cornerR = clamp(u_corner_frac * u_res.y, 0.0, halfBox.y);
    vec2 q = abs(v_uv * u_res - halfBox) - (halfBox - vec2(cornerR));
    float sdBox = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - cornerR;
    float cornerAlpha = invStep(0.65, -0.65, sdBox);

    fragColor = vec4(clamp(col, 0.0, 1.0), cornerAlpha);
}
"#;

// ═══════════════════════════════════════════════════════════════════════════
// LAYER 3: AFTER-RENDERING TRANSIENT PARTICLE & OPTICAL FX OVERLAY
// ═══════════════════════════════════════════════════════════════════════════
const OVERLAY_FS: &str = r#"
in vec2 v_uv;
out vec4 fragColor;

uniform vec2 u_res;
uniform float u_time;
uniform float u_dark;

// Dead-center Champagne Gold Breakthrough Dual Refraction Shockwave + 32 Star Sparks
uniform float u_shock_p; // <0 inactive, 0..1 active
uniform vec2 u_shock_origin;
uniform float u_shock_gold;

// 4-Point Star Supernova Comet Arc (Vocal Core -> ✦ Voice Journey Rail Icon)
uniform float u_sup_p; // <0 inactive, 0..1 active
uniform vec2 u_sup_from;
uniform vec2 u_sup_to;
uniform vec3 u_sup_rgb;

// Magnetic Audio-Drop Portal Dust
uniform float u_drag;
uniform vec2 u_cursor;

float sq(float x) { return x * x; }
float invStep(float hi, float lo, float x) { return 1.0 - smoothstep(lo, max(hi, lo + 1e-6), x); }

vec2 quadBezier(vec2 a, vec2 c, vec2 b, float t) {
    float u = 1.0 - t;
    return u * u * a + 2.0 * u * t * c + t * t * b;
}

float hash11(float n) {
    return fract(sin(n * 127.1) * 43758.5453123);
}

vec4 overlayAccum(vec4 acc, vec3 darkRgb, vec3 lightRgb, float a, float dMix) {
    a = clamp(a, 0.0, 1.0);
    vec4 darkOut = vec4(acc.rgb + darkRgb * a, max(acc.a, a * 0.92));
    vec4 lightOut = vec4(lightRgb * a + acc.rgb * (1.0 - a), a + acc.a * (1.0 - a));
    return mix(lightOut, darkOut, dMix);
}

void main() {
    vec2 uv = vec2(v_uv.x, 1.0 - v_uv.y);
    float aspect = u_res.x / max(u_res.y, 1.0);
    vec2 asp = vec2(aspect, 1.0);
    float dMix = smoothstep(0.0, 1.0, clamp(u_dark, 0.0, 1.0));

    vec4 acc = vec4(0.0);

    // 1. 4-Point Star Supernova Comet Arc (Vocal Core -> Voice Journey ✦ Rail Icon)
    if (u_sup_p >= 0.0 && u_sup_p <= 1.0) {
        float t = u_sup_p;
        float et = t < 0.5 ? 4.0 * t * t * t : 1.0 - pow(max(-2.0 * t + 2.0, 0.0), 3.0) * 0.5;
        // Sweep cleanly outward to the right-and-down when arcing from top-left Horizon Core to left rail ✦
        vec2 ctrl = u_sup_from.x < 0.26
            ? vec2(u_sup_from.x + 0.12, mix(u_sup_from.y, u_sup_to.y, 0.58))
            : vec2(mix(u_sup_from.x, u_sup_to.x, 0.48), min(u_sup_from.y, u_sup_to.y) - 0.15);
        float fadeEnd = 1.0 - smoothstep(0.86, 1.0, t);

        vec3 orchidDark = vec3(0.910, 0.475, 0.976);
        vec3 orchidLight = vec3(0.620, 0.110, 0.720);
        vec3 supLight = clamp(u_sup_rgb * 0.64, 0.0, 1.0);
        for (int s = 0; s < 18; s++) {
            float frac = float(s) / 18.0;
            float st = clamp(et - frac * 0.24, 0.0, 1.0);
            vec2 pt = quadBezier(u_sup_from, ctrl, u_sup_to, st);
            float d = length((uv - pt) * asp);
            float decay = pow(1.0 - frac, 1.45);
            float rad = 0.015 * (0.28 + 0.72 * decay);
            float glow = exp(-d * d / (rad * rad)) * decay * fadeEnd;
            vec3 tailDark = mix(mix(u_sup_rgb, orchidDark, frac * 0.85), vec3(1.0), 0.68 * decay);
            vec3 tailLight = mix(supLight, orchidLight, frac * 0.85);
            acc = overlayAccum(acc, tailDark, tailLight, glow * 0.92, dMix);
        }

        // Razor-sharp 4-point star flare on comet head
        vec2 headPt = quadBezier(u_sup_from, ctrl, u_sup_to, et);
        vec2 hd = (uv - headPt) * asp;
        float hdist = length(hd);
        float headCore = exp(-hdist * hdist / 0.00014) * fadeEnd;
        float spX = exp(-abs(hd.y) / 0.0024) * exp(-abs(hd.x) / 0.058);
        float spY = exp(-abs(hd.x) / 0.0024) * exp(-abs(hd.y) / 0.058);
        float flare = (spX + spY) * 0.95 * fadeEnd;
        acc = overlayAccum(
            acc,
            vec3(1.0, 0.98, 0.90),
            mix(supLight, vec3(0.06, 0.16, 0.44), 0.45),
            clamp(headCore + flare * 0.88, 0.0, 1.0),
            dMix
        );

        if (t < 0.28) {
            float ft = t / 0.28;
            float d0 = length((uv - u_sup_from) * asp);
            float ring0 = exp(-sq((d0 - ft * 0.11) * 72.0)) * (1.0 - ft);
            acc = overlayAccum(acc, vec3(1.0, 0.98, 1.0), supLight, ring0 * 0.90, dMix);
        }
        if (t > 0.72) {
            float ft = (t - 0.72) / 0.28;
            float d1 = length((uv - u_sup_to) * asp);
            float ring1 = exp(-sq((d1 - ft * 0.085) * 85.0)) * (1.0 - ft);
            acc = overlayAccum(
                acc,
                mix(u_sup_rgb, vec3(1.0), 0.6),
                mix(supLight, orchidLight, 0.5),
                ring1 * 0.94,
                dMix
            );
        }
    }

    // 2. Dead-Center Champagne Gold Breakthrough Dual Refraction Shockwave + 32 Star Sparks
    if (u_shock_p >= 0.0 && u_shock_p <= 1.0) {
        float t = u_shock_p;
        vec3 baseDark = u_shock_gold > 0.5 ? vec3(0.961, 0.725, 0.259) : vec3(0.957, 0.447, 0.714);
        vec3 hiDark   = u_shock_gold > 0.5 ? vec3(1.0, 0.955, 0.76)    : vec3(1.0, 0.88, 0.96);
        vec3 baseLight = u_shock_gold > 0.5 ? vec3(0.745, 0.470, 0.045) : vec3(0.753, 0.149, 0.520);
        vec3 hiLight   = u_shock_gold > 0.5 ? vec3(0.880, 0.590, 0.085) : vec3(0.88, 0.28, 0.62);

        float d = length((uv - u_shock_origin) * asp);
        float fade = pow(max(1.0 - t, 0.0), 1.15);
        float edgeVignette = smoothstep(0.0, 0.04, uv.x) * invStep(1.0, 0.96, uv.x)
                           * smoothstep(0.0, 0.04, uv.y) * invStep(1.0, 0.96, uv.y);
        float ringR = 0.06 + t * 0.74;
        float shockMain = exp(-sq((d - ringR) * 102.0)) * fade * edgeVignette;
        float shockInner = exp(-sq((d - ringR * 0.84) * 150.0)) * fade * 0.44 * edgeVignette;
        float shockGlow = exp(-sq((d - ringR) * 36.0)) * fade * 0.095 * edgeVignette;
        acc = overlayAccum(acc, baseDark, baseLight, shockGlow, dMix);
        acc = overlayAccum(acc, hiDark, hiLight, clamp(shockMain * 0.88 + shockInner * 0.60, 0.0, 1.0), dMix);

        for (int i = 0; i < 32; i++) {
            float fi = float(i);
            float ang = (fi / 32.0) * 6.2831853 + hash11(fi) * 0.28;
            float spd = 0.12 + hash11(fi + 13.7) * 0.30;
            vec2 dir = vec2(cos(ang), sin(ang));
            vec2 pos = u_shock_origin + (dir * spd * (1.0 - pow(max(1.0 - t, 0.0), 2.1)) + vec2(0.0, t * t * 0.045)) / asp;
            vec2 sd = (uv - pos) * asp;
            float pd = length(sd);
            float sFade = 1.0 - smoothstep(0.50, 1.0, t);
            float pr = 0.0038 * (1.0 - t * 0.55);
            float spark = exp(-pd * pd / max(pr * pr, 0.000004)) * sFade;
            float glint = (exp(-abs(sd.y) / 0.0012) * exp(-abs(sd.x) / 0.014)
                         + exp(-abs(sd.x) / 0.0012) * exp(-abs(sd.y) / 0.014)) * 0.56 * sFade;
            bool isHi = mod(fi, 3.0) < 1.0;
            acc = overlayAccum(
                acc,
                isHi ? hiDark : baseDark,
                isHi ? hiLight : baseLight,
                clamp(spark * 0.96 + glint * 0.85, 0.0, 1.0),
                dMix
            );
        }
    }

    // 3. Magnetic Audio-Drop Portal Dust Spiraling Toward Cursor
    if (u_drag > 0.02) {
        for (int i = 0; i < 16; i++) {
            float fi = float(i);
            float ang = (fi / 16.0) * 6.2831853 + u_time * 0.75;
            float pull = fract(u_time * 0.62 + fi * 0.17);
            float rad = mix(0.28, 0.02, pull);
            vec2 pos = u_cursor + vec2(cos(ang), sin(ang)) * rad / asp;
            float pd = length((uv - pos) * asp);
            float g = exp(-pd * pd / 0.00008) * u_drag * sin(pull * 3.14159);
            vec3 dCol = mod(fi, 2.0) < 0.5 ? vec3(0.22, 0.85, 0.96) : vec3(0.957, 0.447, 0.714);
            vec3 lCol = mod(fi, 2.0) < 0.5 ? vec3(0.03, 0.46, 0.66) : vec3(0.76, 0.14, 0.48);
            acc = overlayAccum(acc, dCol, lCol, g * 0.84, dMix);
        }
    }

    fragColor = vec4(clamp(acc.rgb, 0.0, 1.0), clamp(acc.a, 0.0, 1.0));
}
"#;

fn compute_satellites_uniforms(scene: &VisualSceneState) -> (i32, [f32; 20], [f32; 20], f32) {
    let mut pos = [0.0f32; 20];
    let mut col = [0.0f32; 20];
    let mut any_hover = 0.0f32;
    let count = scene.satellites.len().min(5);
    for (i, sat) in scene.satellites.iter().take(5).enumerate() {
        let speed_mult = 0.58 + scene.voice_energy.min(1.2) * 0.72 + (i as f32) * 0.14;
        let ang = scene.time_secs * speed_mult + sat.phase_offset;
        let orbit_rx = 0.66 + (i % 3) as f32 * 0.075;
        let orbit_ry = orbit_rx * 0.44;
        let tilt = (i as f32 - 2.0) * 0.36;
        let lx = ang.cos() * orbit_rx;
        let ly = ang.sin() * orbit_ry;
        let sx = lx * tilt.cos() - ly * tilt.sin();
        let sy = lx * tilt.sin() + ly * tilt.cos();
        let sz = ang.sin(); // -1 behind Core, +1 in front
        let sr = 0.038 + sat.weight.clamp(0.10, 0.40) * 0.085;
        pos[i * 4] = sx;
        pos[i * 4 + 1] = sy;
        pos[i * 4 + 2] = sz;
        pos[i * 4 + 3] = sr;

        col[i * 4] = sat.rgb[0];
        col[i * 4 + 1] = sat.rgb[1];
        col[i * 4 + 2] = sat.rgb[2];
        col[i * 4 + 3] = if sat.highlighted { 1.0 } else { 0.0 };
        if sat.highlighted {
            any_hover = 1.0;
        }
    }
    (count as i32, pos, col, any_hover)
}

fn goal_arc_span(scene: &VisualSceneState) -> f32 {
    if !scene.has_result && !scene.live_active {
        return 0.28 + 0.08 * (scene.time_secs * 0.6).sin().abs();
    }
    match scene.goal_mode {
        1 => (scene.female_pct / 100.0).clamp(0.18, 0.96),
        2 => ((100.0 - scene.female_pct) / 100.0).clamp(0.18, 0.96),
        3 => (1.0 - (scene.female_pct - 50.0).abs() / 50.0).clamp(0.18, 0.96),
        _ => (0.35 + (scene.female_pct - 50.0).abs() / 85.0).clamp(0.24, 0.92),
    }
}

unsafe fn render_all_fbo_canvases(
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
        gl.uniform_1_f32(uc.u_alert.as_ref(), scene.alert_blend);
        gl.uniform_1_f32(uc.u_alert_ag.as_ref(), scene.alert_agitation);
        gl.uniform_1_f32(uc.u_accent.as_ref(), scene.accent_index as f32);
        let (sat_cnt, sat_pos, sat_col, any_hover) = compute_satellites_uniforms(scene);
        gl.uniform_1_i32(uc.u_sat_count.as_ref(), sat_cnt);
        gl.uniform_4_f32_slice(uc.u_sat_pos.as_ref(), &sat_pos);
        gl.uniform_4_f32_slice(uc.u_sat_col.as_ref(), &sat_col);
        gl.uniform_1_f32(uc.u_any_hover.as_ref(), any_hover);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);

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
            if src_len > 0 {
                for (i, dst) in norm_samples.iter_mut().enumerate() {
                    let idx = (i * src_len) / 64;
                    let raw = scene.pitch_ribbon_samples[idx.min(src_len - 1)];
                    *dst = if raw.is_finite() && raw >= 0.0 {
                        raw.clamp(0.0, 1.0)
                    } else {
                        -1.0
                    };
                }
            }
            gl.uniform_1_f32(ur.u_time.as_ref(), scene.time_secs);
            gl.uniform_1_f32(ur.u_dark.as_ref(), scene.dark_blend);
            gl.uniform_1_f32(ur.u_hc.as_ref(), if scene.high_contrast { 1.0 } else { 0.0 });
            gl.uniform_1_f32(ur.u_record.as_ref(), scene.record_flare);
            gl.uniform_1_f32(ur.u_alert.as_ref(), scene.alert_blend);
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
                spos[i * 4 + 3] = if st.in_goal { 1.0 } else { 0.0 };
                let rgb = if st.in_goal {
                    if scene.high_contrast {
                        if scene.dark_mode {
                            [1.0, 0.839, 0.400]
                        } else {
                            [0.443, 0.247, 0.071]
                        }
                    } else if scene.dark_mode {
                        GOLD_DARK
                    } else {
                        GOLD_LIGHT
                    }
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
            gl.uniform_1_f32(us.u_accent.as_ref(), scene.accent_index as f32);
            gl.uniform_1_f32(us.u_energy.as_ref(), scene.voice_energy);
            gl.uniform_1_f32(us.u_record.as_ref(), scene.record_flare);
            gl.uniform_1_f32(us.u_alert.as_ref(), scene.alert_blend);
            gl.uniform_2_f32(
                us.u_goal_band.as_ref(),
                scene.pitch_goal_band[0],
                scene.pitch_goal_band[1],
            );
            gl.uniform_2_f32(
                us.u_parallax.as_ref(),
                scene.cursor_parallax[0],
                scene.cursor_parallax[1],
            );
            gl.uniform_1_i32(us.u_star_count.as_ref(), scnt as i32);
            gl.uniform_4_f32_slice(us.u_star_pos.as_ref(), &spos);
            gl.uniform_4_f32_slice(us.u_star_col.as_ref(), &scol);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}

unsafe fn render_atmosphere_underlay(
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
            scene.cursor_parallax[1],
        );
        gl.uniform_2_f32(
            ua.u_mouse.as_ref(),
            scene.overlay.cursor_norm[0],
            scene.overlay.cursor_norm[1],
        );
        gl.uniform_1_f32(ua.u_accent.as_ref(), scene.accent_index as f32);
        gl.uniform_1_f32(ua.u_glow.as_ref(), scene.glow_scale);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
}

unsafe fn render_particle_overlay(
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
                let (ver_str, renderer_str) = unsafe {
                    (
                        gl.get_parameter_string(glow::VERSION),
                        gl.get_parameter_string(glow::RENDERER),
                    )
                };
                let header = if ver_str.starts_with("OpenGL ES") {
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
                            g.core_fbo_size.clamp(256, 1024),
                            (
                                g.starmap_desired_size.0.clamp(320, 3840),
                                g.starmap_desired_size.1.clamp(120, 1024),
                            ),
                        )
                    };
                    core_target = Some(OffscreenTarget::create(&gl, core_sz, core_sz)?);
                    ribbon_target = Some(OffscreenTarget::create(&gl, 1280, 180)?);
                    starmap_target = Some(OffscreenTarget::create(&gl, sm_w, sm_h)?);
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
                let (
                    scene,
                    render_ribbon,
                    starmap_visible,
                    render_starmap,
                    desired_sm,
                    starmap_logical_h,
                    bound_starmap_tex_id,
                ) = {
                    let g = lock_gpu(&shared);
                    let sm_vis = g.render_starmap || g.scene.starmap_active;
                    (
                        g.scene.clone(),
                        g.render_pitch_ribbon || g.scene.focus_mode || g.frame_count < 2,
                        sm_vis,
                        sm_vis || g.frame_count < 2,
                        (
                            g.starmap_desired_size.0.clamp(320, 3840),
                            g.starmap_desired_size.1.clamp(120, 1024),
                        ),
                        g.starmap_logical_h.max(120.0),
                        g.bound_starmap_tex_id,
                    )
                };
                let saved = unsafe { SavedGlState::capture(&res.gl) };
                let mut starmap_resized = false;
                unsafe {
                    // Deferred cleanup of retired FBOs ONLY after countdown == 0 AND Slint rebound away
                    let mut i = 0;
                    while i < res.retired_targets.len() {
                        res.retired_targets[i].0 = res.retired_targets[i].0.saturating_sub(1);
                        if res.retired_targets[i].0 == 0
                            && res.retired_targets[i].1.tex.0.get() != bound_starmap_tex_id
                        {
                            let (_, old) = res.retired_targets.swap_remove(i);
                            old.destroy(&res.gl);
                        } else {
                            i += 1;
                        }
                    }

                    // Match Observatory Star Map FBO to exact 1:1 physical display pixels (only when visible!)
                    if starmap_visible
                        && (res.starmap_target.width != desired_sm.0
                            || res.starmap_target.height != desired_sm.1)
                    {
                        if let Ok(new_sm) =
                            OffscreenTarget::create(&res.gl, desired_sm.0, desired_sm.1)
                        {
                            let old_sm = std::mem::replace(&mut res.starmap_target, new_sm);
                            res.retired_targets.push((3, old_sm));
                            lock_gpu(&shared).starmap_tex = Some(res.starmap_target.tex_descriptor());
                            starmap_resized = true;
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
                if starmap_resized {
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
