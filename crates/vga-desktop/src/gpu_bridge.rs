//! 3-Layer OpenGL GPU renderer attachment and texture epoch synchronization bridge.
//! Gracefully falls back to `vga-ui`'s zero-`unsafe` `software_canvas` when OpenGL is unavailable.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use slint::ComponentHandle;
use vga_gpu::{
    attach_gpu_renderer_with_hooks, borrowed_gl_image, detach_gpu_textures_from_ui, lock_gpu,
    GpuNotifierEvent, GpuSharedState,
};
use vga_ui::{AppWindow, ResultState, StudioController};

use crate::host::DesktopHost;

#[derive(Clone)]
pub struct GpuBridge {
    pub shared: Arc<Mutex<GpuSharedState>>,
    bound_epoch: Rc<Cell<u64>>,
    bound_core_tex: Rc<Cell<u32>>,
    bound_starmap_tex: Rc<Cell<u32>>,
    pub hooked: bool,
}

impl GpuBridge {
    pub fn attach(ui: &AppWindow, ctrl: &Rc<RefCell<StudioController<DesktopHost>>>) -> Self {
        let shared = Arc::new(Mutex::new(GpuSharedState::default()));
        {
            let sf = ui.window().scale_factor().max(0.5);
            let mut g = lock_gpu(&shared);
            g.core_fbo_size = (256.0 * sf).round().clamp(384.0, 1024.0) as u32;
            g.scene = ctrl.borrow().motion.scene.clone();
        }
        let bound_epoch = Rc::new(Cell::new(0u64));
        let bound_core_tex = Rc::new(Cell::new(0u32));
        let bound_starmap_tex = Rc::new(Cell::new(0u32));

        let uw = ui.as_weak();
        let c_rc = Rc::clone(ctrl);
        let g_rc = Arc::clone(&shared);
        let be_rc = Rc::clone(&bound_epoch);
        let bc_rc = Rc::clone(&bound_core_tex);
        let bs_rc = Rc::clone(&bound_starmap_tex);

        let hooked = attach_gpu_renderer_with_hooks(ui.window(), Arc::clone(&shared), move |ev| {
            let Some(u) = uw.upgrade() else { return };
            match ev {
                GpuNotifierEvent::Teardown => {
                    // Always detach borrowed GL textures BEFORE ctx teardown, even under borrow contention!
                    detach_gpu_textures_from_ui(&u);
                    bc_rc.set(0);
                    bs_rc.set(0);
                    be_rc.set(0);
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        c.gpu_managed_canvases = false;
                        c.render_kinetic_canvases_to_ui(&u, true);
                    }
                }
                GpuNotifierEvent::Setup | GpuNotifierEvent::BeforeRender => {
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        c.sync_motion_inputs(&u);
                        sync_gpu_bridge_inner(&u, &mut c, &g_rc, &be_rc, &bc_rc, &bs_rc);
                    }
                }
            }
        })
        .is_ok();

        Self {
            shared,
            bound_epoch,
            bound_core_tex,
            bound_starmap_tex,
            hooked,
        }
    }

    pub fn needs_bind(&self, ctrl: &StudioController<DesktopHost>) -> bool {
        if !self.hooked {
            return false;
        }
        let g = lock_gpu(&self.shared);
        (g.active_gpu && (self.bound_epoch.get() != g.gl_epoch || !ctrl.gpu_managed_canvases))
            || (!g.active_gpu && ctrl.gpu_managed_canvases)
            || g.core_tex.is_some_and(|t| t.0 != self.bound_core_tex.get())
            || g.starmap_tex
                .is_some_and(|t| t.0 != self.bound_starmap_tex.get())
    }

    pub fn sync(&self, ui: &AppWindow, ctrl: &mut StudioController<DesktopHost>) -> bool {
        if !self.hooked {
            return false;
        }
        sync_gpu_bridge_inner(
            ui,
            ctrl,
            &self.shared,
            &self.bound_epoch,
            &self.bound_core_tex,
            &self.bound_starmap_tex,
        )
    }
}

fn sync_gpu_bridge_inner(
    ui: &AppWindow,
    ctrl: &mut StudioController<DesktopHost>,
    gpu_shared: &Mutex<GpuSharedState>,
    bound_epoch: &Cell<u64>,
    bound_core_tex: &Cell<u32>,
    bound_starmap_tex: &Cell<u32>,
) -> bool {
    let (active_gpu, gl_epoch, core_tex, ribbon_tex, starmap_tex) = {
        let g = lock_gpu(gpu_shared);
        (
            g.active_gpu,
            g.gl_epoch,
            g.core_tex,
            g.pitch_ribbon_tex,
            g.starmap_tex,
        )
    };
    if active_gpu {
        let mut rebound = false;
        if bound_epoch.get() != gl_epoch || !ctrl.gpu_managed_canvases {
            vga_ui::set_theme_gpu_atmosphere(ui, true);
            ctrl.gpu_managed_canvases = true;
            let res_g = ui.global::<ResultState>();
            if let Some(ci) = core_tex.and_then(borrowed_gl_image) {
                res_g.set_core_image(ci.clone());
                res_g.set_mini_core_image(ci);
                bound_core_tex.set(core_tex.map(|t| t.0).unwrap_or(0));
            }
            if let Some(ri) = ribbon_tex.and_then(borrowed_gl_image) {
                res_g.set_pitch_ribbon_image(ri);
            }
            if let Some(si) = starmap_tex.and_then(borrowed_gl_image) {
                res_g.set_journey_sky_image(si);
                bound_starmap_tex.set(starmap_tex.map(|t| t.0).unwrap_or(0));
            }
            bound_epoch.set(gl_epoch);
            rebound = true;
        } else {
            if let Some(ct) = core_tex {
                if bound_core_tex.get() != ct.0 {
                    if let Some(ci) = borrowed_gl_image(ct) {
                        let res_g = ui.global::<ResultState>();
                        res_g.set_core_image(ci.clone());
                        res_g.set_mini_core_image(ci);
                        bound_core_tex.set(ct.0);
                        rebound = true;
                    }
                }
            }
            if let Some(st) = starmap_tex {
                if bound_starmap_tex.get() != st.0 {
                    if let Some(si) = borrowed_gl_image(st) {
                        ui.global::<ResultState>().set_journey_sky_image(si);
                        bound_starmap_tex.set(st.0);
                        rebound = true;
                    }
                }
            }
        }
        let sf = ui.window().scale_factor().max(0.5);
        let core_sz = (256.0 * sf).round().clamp(384.0, 1024.0) as u32;
        let sm_lw = ui.get_starmap_logical_w().max(320.0);
        let sm_lh = ui.get_starmap_logical_h().max(120.0);
        let sm_w = (sm_lw * sf).round().clamp(320.0, 3840.0) as u32;
        let sm_h = (sm_lh * sf).round().clamp(120.0, 1024.0) as u32;
        let mut g = lock_gpu(gpu_shared);
        g.core_fbo_size = core_sz;
        g.bound_core_tex_id = bound_core_tex.get();
        g.bound_starmap_tex_id = bound_starmap_tex.get();
        g.starmap_desired_size = (sm_w, sm_h);
        g.starmap_logical_h = sm_lh;
        g.render_pitch_ribbon = ctrl.focus_mode;
        g.render_starmap = ui.get_starmap_visible();
        g.scene = ctrl.motion.scene.clone();
        rebound
    } else {
        if ctrl.gpu_managed_canvases {
            ctrl.gpu_managed_canvases = false;
            bound_core_tex.set(0);
            bound_starmap_tex.set(0);
            vga_ui::set_theme_gpu_atmosphere(ui, false);
            ctrl.render_kinetic_canvases_to_ui(ui, true);
        }
        false
    }
}
