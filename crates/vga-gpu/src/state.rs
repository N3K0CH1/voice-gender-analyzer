//! OpenGL state snapshot & restore guard (`SavedGlState`) preventing FemtoVG state clobbering.

use std::num::NonZeroU32;
use glow::HasContext;

pub(crate) struct SavedGlState {
    pub(crate) draw_fbo: i32,
    read_fbo: i32,
    program: i32,
    vao: i32,
    pub(crate) viewport: [i32; 4],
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
    pub(crate) unsafe fn capture(gl: &glow::Context) -> Self {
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

    pub(crate) unsafe fn restore(&self, gl: &glow::Context) {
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

