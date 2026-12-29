//! Cached OpenGL uniform location tables for all 5 Vocal Core v3 shader passes.

use glow::HasContext;

pub(crate) struct AtmoUniforms {
    pub(crate) u_res: Option<glow::UniformLocation>,
    pub(crate) u_time: Option<glow::UniformLocation>,
    pub(crate) u_energy: Option<glow::UniformLocation>,
    pub(crate) u_mood: Option<glow::UniformLocation>,
    pub(crate) u_mood_mix: Option<glow::UniformLocation>,
    pub(crate) u_dark: Option<glow::UniformLocation>,
    pub(crate) u_record: Option<glow::UniformLocation>,
    pub(crate) u_focus: Option<glow::UniformLocation>,
    pub(crate) u_alert: Option<glow::UniformLocation>,
    pub(crate) u_orb_center: Option<glow::UniformLocation>,
    pub(crate) u_parallax: Option<glow::UniformLocation>,
    pub(crate) u_mouse: Option<glow::UniformLocation>,
    pub(crate) u_accent: Option<glow::UniformLocation>,
    pub(crate) u_atmo_a: Option<glow::UniformLocation>,
    pub(crate) u_atmo_b: Option<glow::UniformLocation>,
    pub(crate) u_atmo_c: Option<glow::UniformLocation>,
    pub(crate) u_glow: Option<glow::UniformLocation>,
}

impl AtmoUniforms {
    pub(crate) unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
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
                u_atmo_a: gl.get_uniform_location(p, "u_atmo_a"),
                u_atmo_b: gl.get_uniform_location(p, "u_atmo_b"),
                u_atmo_c: gl.get_uniform_location(p, "u_atmo_c"),
                u_glow: gl.get_uniform_location(p, "u_glow"),
            }
        }
    }
}

pub(crate) struct CoreUniforms {
    pub(crate) u_time: Option<glow::UniformLocation>,
    pub(crate) u_energy: Option<glow::UniformLocation>,
    pub(crate) u_mood: Option<glow::UniformLocation>,
    pub(crate) u_mood_mix: Option<glow::UniformLocation>,
    pub(crate) u_dark: Option<glow::UniformLocation>,
    pub(crate) u_hc: Option<glow::UniformLocation>,
    pub(crate) u_record: Option<glow::UniformLocation>,
    pub(crate) u_in_goal: Option<glow::UniformLocation>,
    pub(crate) u_goal_arc: Option<glow::UniformLocation>,
    pub(crate) u_live: Option<glow::UniformLocation>,
    pub(crate) u_analyzing: Option<glow::UniformLocation>,
    pub(crate) u_alert: Option<glow::UniformLocation>,
    pub(crate) u_alert_ag: Option<glow::UniformLocation>,
    pub(crate) u_atmo_a: Option<glow::UniformLocation>,
    pub(crate) u_atmo_b: Option<glow::UniformLocation>,
    pub(crate) u_atmo_c: Option<glow::UniformLocation>,
    pub(crate) u_sat_count: Option<glow::UniformLocation>,
    pub(crate) u_sat_pos: Option<glow::UniformLocation>,
    pub(crate) u_sat_col: Option<glow::UniformLocation>,
    pub(crate) u_any_hover: Option<glow::UniformLocation>,
}

impl CoreUniforms {
    pub(crate) unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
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
                u_analyzing: gl.get_uniform_location(p, "u_analyzing"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_alert_ag: gl.get_uniform_location(p, "u_alert_ag"),
                u_atmo_a: gl.get_uniform_location(p, "u_atmo_a"),
                u_atmo_b: gl.get_uniform_location(p, "u_atmo_b"),
                u_atmo_c: gl.get_uniform_location(p, "u_atmo_c"),
                u_sat_count: gl.get_uniform_location(p, "u_sat_count"),
                u_sat_pos: gl.get_uniform_location(p, "u_sat_pos"),
                u_sat_col: gl.get_uniform_location(p, "u_sat_col"),
                u_any_hover: gl.get_uniform_location(p, "u_any_hover"),
            }
        }
    }
}

pub(crate) struct RibbonUniforms {
    pub(crate) u_time: Option<glow::UniformLocation>,
    pub(crate) u_dark: Option<glow::UniformLocation>,
    pub(crate) u_hc: Option<glow::UniformLocation>,
    pub(crate) u_record: Option<glow::UniformLocation>,
    pub(crate) u_alert: Option<glow::UniformLocation>,
    pub(crate) u_aspect: Option<glow::UniformLocation>,
    pub(crate) u_goal_mode: Option<glow::UniformLocation>,
    pub(crate) u_goal_band: Option<glow::UniformLocation>,
    pub(crate) u_samples: Option<glow::UniformLocation>,
}

impl RibbonUniforms {
    pub(crate) unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_time: gl.get_uniform_location(p, "u_time"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_hc: gl.get_uniform_location(p, "u_hc"),
                u_record: gl.get_uniform_location(p, "u_record"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_aspect: gl.get_uniform_location(p, "u_aspect"),
                u_goal_mode: gl.get_uniform_location(p, "u_goal_mode"),
                u_goal_band: gl.get_uniform_location(p, "u_goal_band"),
                u_samples: gl.get_uniform_location(p, "u_samples"),
            }
        }
    }
}

pub(crate) struct StarmapUniforms {
    pub(crate) u_res: Option<glow::UniformLocation>,
    pub(crate) u_aspect: Option<glow::UniformLocation>,
    pub(crate) u_corner_frac: Option<glow::UniformLocation>,
    pub(crate) u_time: Option<glow::UniformLocation>,
    pub(crate) u_dark: Option<glow::UniformLocation>,
    pub(crate) u_hc: Option<glow::UniformLocation>,
    pub(crate) u_atmo_a: Option<glow::UniformLocation>,
    pub(crate) u_atmo_b: Option<glow::UniformLocation>,
    pub(crate) u_energy: Option<glow::UniformLocation>,
    pub(crate) u_record: Option<glow::UniformLocation>,
    pub(crate) u_alert: Option<glow::UniformLocation>,
    pub(crate) u_goal_mode: Option<glow::UniformLocation>,
    pub(crate) u_goal_band: Option<glow::UniformLocation>,
    pub(crate) u_parallax: Option<glow::UniformLocation>,
    pub(crate) u_star_count: Option<glow::UniformLocation>,
    pub(crate) u_star_pos: Option<glow::UniformLocation>,
    pub(crate) u_star_col: Option<glow::UniformLocation>,
}

impl StarmapUniforms {
    pub(crate) unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            Self {
                u_res: gl.get_uniform_location(p, "u_res"),
                u_aspect: gl.get_uniform_location(p, "u_aspect"),
                u_corner_frac: gl.get_uniform_location(p, "u_corner_frac"),
                u_time: gl.get_uniform_location(p, "u_time"),
                u_dark: gl.get_uniform_location(p, "u_dark"),
                u_hc: gl.get_uniform_location(p, "u_hc"),
                u_atmo_a: gl.get_uniform_location(p, "u_atmo_a"),
                u_atmo_b: gl.get_uniform_location(p, "u_atmo_b"),
                u_energy: gl.get_uniform_location(p, "u_energy"),
                u_record: gl.get_uniform_location(p, "u_record"),
                u_alert: gl.get_uniform_location(p, "u_alert"),
                u_goal_mode: gl.get_uniform_location(p, "u_goal_mode"),
                u_goal_band: gl.get_uniform_location(p, "u_goal_band"),
                u_parallax: gl.get_uniform_location(p, "u_parallax"),
                u_star_count: gl.get_uniform_location(p, "u_star_count"),
                u_star_pos: gl.get_uniform_location(p, "u_star_pos"),
                u_star_col: gl.get_uniform_location(p, "u_star_col"),
            }
        }
    }
}

pub(crate) struct OverlayUniforms {
    pub(crate) u_res: Option<glow::UniformLocation>,
    pub(crate) u_time: Option<glow::UniformLocation>,
    pub(crate) u_dark: Option<glow::UniformLocation>,
    pub(crate) u_shock_p: Option<glow::UniformLocation>,
    pub(crate) u_shock_origin: Option<glow::UniformLocation>,
    pub(crate) u_shock_gold: Option<glow::UniformLocation>,
    pub(crate) u_sup_p: Option<glow::UniformLocation>,
    pub(crate) u_sup_from: Option<glow::UniformLocation>,
    pub(crate) u_sup_to: Option<glow::UniformLocation>,
    pub(crate) u_sup_rgb: Option<glow::UniformLocation>,
    pub(crate) u_drag: Option<glow::UniformLocation>,
    pub(crate) u_cursor: Option<glow::UniformLocation>,
}

impl OverlayUniforms {
    pub(crate) unsafe fn lookup(gl: &glow::Context, p: glow::Program) -> Self {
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

