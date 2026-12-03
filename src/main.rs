mod animation;
mod input;
mod particles;
mod portfolio;
mod renderer;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{console, HtmlCanvasElement};

use animation::{AnimationController, ViewportClass};
use input::{has_query_param, read_viewport, InputManager, ListenerGuard};
use particles::ParticleSystem;
use portfolio::{PortfolioData, PortfolioShell};
use renderer::{FrameView, RenderBackend, Renderer};

const MAX_PARTICLES: usize = 72;

fn main() {}

#[wasm_bindgen(start)]
pub fn start() {
    #[cfg(feature = "debug-hooks")]
    console_error_panic_hook::set_once();

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    // Debug mode is strictly disabled in production unless compiled with `perf-debug`,
    // running a debug build, or explicitly requested via exact `?debug=1` parameter.
    let debug_enabled = cfg!(any(debug_assertions, feature = "perf-debug"))
        || has_query_param(&window, "debug", "1");

    let data = PortfolioData::load();
    let mut shell = PortfolioShell::mount(&document, &window, data, debug_enabled);

    let Some(canvas_el) = document.get_element_by_id("gpu-canvas") else {
        return;
    };
    let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };

    let input = match InputManager::attach(&window, &document, &canvas) {
        Ok(mgr) => mgr,
        Err(err) => {
            console::error_1(&JsValue::from_str(&err));
            return;
        }
    };

    let (init_w, init_h, init_css_w, _, init_dpr) = read_viewport(&window, &canvas);
    canvas.set_width(init_w);
    canvas.set_height(init_h);

    let hardware_threads = window.navigator().hardware_concurrency() as usize;
    let init_viewport = ViewportClass::from_css_width(init_css_w);

    wasm_bindgen_futures::spawn_local(async move {
        let mut engine = match Renderer::init(&window, canvas.clone(), init_w, init_h, MAX_PARTICLES)
            .await
        {
            Ok(r) => r,
            Err(err) => {
                console::error_1(&JsValue::from_str(&err));
                return;
            }
        };

        let now_ms = window.performance().map(|p| p.now()).unwrap_or(0.0);
        let mut anim = AnimationController::new(
            now_ms,
            engine.info().is_hardware_webgpu,
            hardware_threads,
            init_viewport,
        );
        shell.set_debug_renderer_info(engine.info(), anim.quality(), init_dpr, init_w, init_h);

        let mut particles = ParticleSystem::new(MAX_PARTICLES);
        let mut aspect = (init_w as f32) / (init_h.max(1) as f32);
        let mut static_frame_drawn = false;
        let mut particles_uploaded = false;

        let raf_id = Rc::new(Cell::new(0_i32));
        let raf_slot: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> =
            Rc::new(RefCell::new(None));

        // Clean up animation frame, GPU/DOM state, and break Rc cycles on page unload
        let _pagehide_guard = {
            let raf_id_ref = Rc::clone(&raf_id);
            let raf_slot_ref = Rc::clone(&raf_slot);
            let win_unload = window.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let id = raf_id_ref.get();
                if id != 0 {
                    let _ = win_unload.cancel_animation_frame(id);
                    raf_id_ref.set(0);
                }
                raf_slot_ref.borrow_mut().take();
            });
            ListenerGuard::attach_void(window.as_ref(), "pagehide", cb).ok()
        };

        let raf_handle = Rc::clone(&raf_slot);
        let raf_id_loop = Rc::clone(&raf_id);
        let win_loop = window.clone();

        *raf_slot.borrow_mut() = Some(Closure::new(move |timestamp_ms: f64| {
            let snap = input.poll();

            if snap.visibility_resumed {
                anim.reset_timestamp(timestamp_ms);
            }

            if snap.page_hidden {
                if let Some(cb) = raf_handle.borrow().as_ref() {
                    if let Ok(id) = win_loop.request_animation_frame(cb.as_ref().unchecked_ref()) {
                        raf_id_loop.set(id);
                    }
                }
                return;
            }

            let pending_ui = shell.has_pending_actions();
            if snap.resized {
                canvas.set_width(snap.viewport_width);
                canvas.set_height(snap.viewport_height);
                engine.resize(snap.viewport_width, snap.viewport_height);
                aspect = (snap.viewport_width as f32) / (snap.viewport_height.max(1) as f32);
                shell.refresh_layout_cache(&document, &win_loop);
                shell.set_debug_dpr(snap.dpr, snap.viewport_width, snap.viewport_height);
                static_frame_drawn = false;
            }

            let viewport = ViewportClass::from_css_width(snap.css_width);
            let target_parallax = snap.scroll_y / snap.css_height.max(1.0);
            let frame_state = anim.tick(
                timestamp_ms,
                [snap.pointer_x, snap.pointer_y],
                target_parallax,
                snap.reduced_motion,
            );

            let active_count = if snap.reduced_motion {
                frame_state
                    .quality
                    .particle_budget(MAX_PARTICLES, viewport)
                    .min(20)
            } else {
                frame_state
                    .quality
                    .particle_budget(MAX_PARTICLES, viewport)
            };

            shell.sync_environment(
                &document,
                frame_state.quality,
                viewport,
                active_count,
                snap.reduced_motion,
                snap.is_touch,
            );

            let should_render = !snap.reduced_motion
                || !static_frame_drawn
                || snap.resized
                || snap.scroll_changed
                || pending_ui;

            if !snap.reduced_motion {
                particles.step(
                    frame_state.dt,
                    frame_state.elapsed_sec,
                    frame_state.smooth_pointer,
                    snap.pointer_down,
                    aspect,
                );
                particles_uploaded = false;
            }

            if should_render {
                let view = FrameView {
                    elapsed_sec: frame_state.elapsed_sec,
                    pointer: frame_state.smooth_pointer,
                    pointer_down: snap.pointer_down,
                    scroll_parallax: frame_state.smooth_scroll_parallax,
                    quality: frame_state.quality.shader_level(),
                    reduced_motion: snap.reduced_motion,
                    upload_particles: !snap.reduced_motion || !particles_uploaded,
                    particles: &particles.instances()[..active_count],
                };

                if let Err(err) = engine.render(&view) {
                    console::error_1(&JsValue::from_str(&err));
                } else {
                    particles_uploaded = true;
                    static_frame_drawn = true;
                }
            }

            shell.step_interactions(
                &document,
                &win_loop,
                frame_state.dt,
                snap.scroll_y,
                snap.css_height,
                snap.client_x,
                snap.client_y,
                snap.pointer_active && !snap.is_touch,
                frame_state.quality,
                snap.reduced_motion,
            );

            if frame_state.telemetry_ready || frame_state.quality_changed {
                input.sync_dpr_if_changed();
                shell.update_debug_metrics(
                    frame_state.fps,
                    frame_state.avg_frame_ms,
                    frame_state.max_frame_ms,
                );
            }

            let _keep_unload_guard = &_pagehide_guard;
            if let Some(cb) = raf_handle.borrow().as_ref() {
                if let Ok(id) = win_loop.request_animation_frame(cb.as_ref().unchecked_ref()) {
                    raf_id_loop.set(id);
                }
            }
        }));

        if let Some(cb) = raf_slot.borrow().as_ref() {
            if let Ok(id) = window.request_animation_frame(cb.as_ref().unchecked_ref()) {
                raf_id.set(id);
            }
        };
    });
}
