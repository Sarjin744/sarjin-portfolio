use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Document, EventTarget, HtmlCanvasElement, PointerEvent, Window};

/// RAII listener guard that automatically removes its DOM event listener on drop.
pub struct ListenerGuard {
    target: EventTarget,
    event_name: &'static str,
    func: js_sys::Function,
    _closure: Box<dyn std::any::Any>,
}

impl ListenerGuard {
    /// Attaches a typed closure as an event listener and guarantees cleanup when dropped.
    pub fn attach<T>(
        target: &EventTarget,
        event_name: &'static str,
        closure: Closure<dyn FnMut(T)>,
    ) -> Result<Self, String>
    where
        T: wasm_bindgen::convert::FromWasmAbi + 'static,
    {
        let func: js_sys::Function = closure
            .as_ref()
            .unchecked_ref::<js_sys::Function>()
            .clone();
        target
            .add_event_listener_with_callback(event_name, &func)
            .map_err(|e| format!("{event_name} listener error: {e:?}"))?;
        Ok(Self {
            target: target.clone(),
            event_name,
            func,
            _closure: Box::new(closure),
        })
    }

    /// Attaches a zero-argument closure as an event listener and guarantees cleanup on drop.
    pub fn attach_void(
        target: &EventTarget,
        event_name: &'static str,
        closure: Closure<dyn FnMut()>,
    ) -> Result<Self, String> {
        let func: js_sys::Function = closure
            .as_ref()
            .unchecked_ref::<js_sys::Function>()
            .clone();
        target
            .add_event_listener_with_callback(event_name, &func)
            .map_err(|e| format!("{event_name} listener error: {e:?}"))?;
        Ok(Self {
            target: target.clone(),
            event_name,
            func,
            _closure: Box::new(closure),
        })
    }
}

impl Drop for ListenerGuard {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.event_name, &self.func);
    }
}

/// Immutable per-frame snapshot of pointer, touch, scroll, visibility, and high-DPI state.
#[derive(Clone, Copy, Debug)]
pub struct InputSnapshot {
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub client_x: f32,
    pub client_y: f32,
    pub pointer_active: bool,
    pub pointer_down: bool,
    pub is_touch: bool,
    pub scroll_y: f32,
    pub scroll_changed: bool,
    pub css_width: f32,
    pub css_height: f32,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub dpr: f32,
    pub resized: bool,
    pub reduced_motion: bool,
    pub page_hidden: bool,
    pub visibility_resumed: bool,
}

/// Owns DOM event listeners via `ListenerGuard` with zero per-frame allocations.
pub struct InputManager {
    window: Window,
    canvas: HtmlCanvasElement,
    state: Rc<RefCell<InputSnapshot>>,
    _guards: Vec<ListenerGuard>,
}

impl InputManager {
    /// Attaches unified pointer, scroll, resize, orientation, visibility, and media listeners.
    pub fn attach(
        window: &Window,
        document: &Document,
        canvas: &HtmlCanvasElement,
    ) -> Result<Self, String> {
        let (width, height, css_w, css_h, dpr) = read_viewport(window, canvas);
        let scroll_y = window.scroll_y().unwrap_or(0.0) as f32;
        let motion_query = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten();
        let reduced_motion = motion_query.as_ref().map(|m| m.matches()).unwrap_or(false);

        let coarse_query = window.match_media("(pointer: coarse)").ok().flatten();
        let is_touch = coarse_query.as_ref().map(|m| m.matches()).unwrap_or(false);

        let state = Rc::new(RefCell::new(InputSnapshot {
            pointer_x: 0.0,
            pointer_y: 0.0,
            client_x: css_w * 0.5,
            client_y: css_h * 0.5,
            pointer_active: false,
            pointer_down: false,
            is_touch,
            scroll_y,
            scroll_changed: false,
            css_width: css_w,
            css_height: css_h,
            viewport_width: width,
            viewport_height: height,
            dpr,
            resized: false,
            reduced_motion,
            page_hidden: document.hidden(),
            visibility_resumed: false,
        }));

        let win_target: &EventTarget = window.as_ref();
        let doc_target: &EventTarget = document.as_ref();
        let mut guards: Vec<ListenerGuard> = Vec::with_capacity(9);

        {
            let state_ref = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
                let mut s = state_ref.borrow_mut();
                let cx = ev.client_x() as f32;
                let cy = ev.client_y() as f32;
                let w = s.css_width.max(1.0);
                let h = s.css_height.max(1.0);
                s.client_x = cx;
                s.client_y = cy;
                s.pointer_x = ((cx / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
                s.pointer_y = (1.0 - (cy / h) * 2.0).clamp(-1.0, 1.0);
                let touch_ev = ev.pointer_type() == "touch";
                s.is_touch = s.is_touch || touch_ev;
                s.pointer_active = !touch_ev;
            });
            guards.push(ListenerGuard::attach(win_target, "pointermove", cb)?);
        }

        {
            let state_ref = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
                let mut s = state_ref.borrow_mut();
                let cx = ev.client_x() as f32;
                let cy = ev.client_y() as f32;
                let w = s.css_width.max(1.0);
                let h = s.css_height.max(1.0);
                s.client_x = cx;
                s.client_y = cy;
                s.pointer_x = ((cx / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
                s.pointer_y = (1.0 - (cy / h) * 2.0).clamp(-1.0, 1.0);
                let touch_ev = ev.pointer_type() == "touch";
                s.is_touch = touch_ev;
                s.pointer_down = true;
                s.pointer_active = !touch_ev;
            });
            guards.push(ListenerGuard::attach(win_target, "pointerdown", cb)?);
        }

        {
            let state_ref = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |_: PointerEvent| {
                state_ref.borrow_mut().pointer_down = false;
            });
            guards.push(ListenerGuard::attach(win_target, "pointerup", cb)?);
        }

        {
            let state_ref = Rc::clone(&state);
            let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |_: PointerEvent| {
                let mut s = state_ref.borrow_mut();
                s.pointer_down = false;
                s.pointer_active = false;
                s.pointer_x = 0.0;
                s.pointer_y = 0.0;
            });
            guards.push(ListenerGuard::attach(win_target, "pointerleave", cb)?);
        }

        {
            let state_ref = Rc::clone(&state);
            let win_ref = window.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let sy = win_ref.scroll_y().unwrap_or(0.0) as f32;
                let mut s = state_ref.borrow_mut();
                if (sy - s.scroll_y).abs() > 0.25 {
                    s.scroll_y = sy;
                    s.scroll_changed = true;
                }
            });
            guards.push(ListenerGuard::attach_void(win_target, "scroll", cb)?);
        }

        for event_name in ["resize", "orientationchange"] {
            let state_ref = Rc::clone(&state);
            let win_ref = window.clone();
            let canvas_ref = canvas.clone();
            let coarse_ref = coarse_query.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let (w, h, cw, ch, dpr) = read_viewport(&win_ref, &canvas_ref);
                let mut s = state_ref.borrow_mut();
                s.viewport_width = w;
                s.viewport_height = h;
                s.css_width = cw;
                s.css_height = ch;
                s.dpr = dpr;
                s.scroll_y = win_ref.scroll_y().unwrap_or(0.0) as f32;
                if let Some(cq) = &coarse_ref {
                    s.is_touch = cq.matches();
                }
                s.resized = true;
            });
            guards.push(ListenerGuard::attach_void(win_target, event_name, cb)?);
        }

        {
            let state_ref = Rc::clone(&state);
            let doc_ref = document.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                let hidden = doc_ref.hidden();
                let mut s = state_ref.borrow_mut();
                let was_hidden = s.page_hidden;
                s.page_hidden = hidden;
                if was_hidden && !hidden {
                    s.visibility_resumed = true;
                }
            });
            guards.push(ListenerGuard::attach_void(doc_target, "visibilitychange", cb)?);
        }

        if let Some(mql) = motion_query {
            let state_ref = Rc::clone(&state);
            let mql_ref = mql.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                state_ref.borrow_mut().reduced_motion = mql_ref.matches();
            });
            guards.push(ListenerGuard::attach_void(mql.as_ref(), "change", cb)?);
        }

        if let Some(cq) = coarse_query {
            let state_ref = Rc::clone(&state);
            let cq_ref = cq.clone();
            let cb = Closure::<dyn FnMut()>::new(move || {
                state_ref.borrow_mut().is_touch = cq_ref.matches();
            });
            guards.push(ListenerGuard::attach_void(cq.as_ref(), "change", cb)?);
        }

        Ok(Self {
            window: window.clone(),
            canvas: canvas.clone(),
            state,
            _guards: guards,
        })
    }

    /// Returns the latest snapshot and clears one-shot flags (zero FFI reads in hot loop).
    pub fn poll(&self) -> InputSnapshot {
        let mut s = self.state.borrow_mut();
        let snapshot = *s;
        s.resized = false;
        s.scroll_changed = false;
        s.visibility_resumed = false;
        snapshot
    }

    /// Checks `devicePixelRatio` occasionally (e.g. on 0.5s window) instead of every frame.
    pub fn sync_dpr_if_changed(&self) {
        let current_dpr = (self.window.device_pixel_ratio() as f32).clamp(1.0, 2.0);
        let mut s = self.state.borrow_mut();
        if (current_dpr - s.dpr).abs() > 0.01 {
            let (w, h, cw, ch, dpr) = read_viewport(&self.window, &self.canvas);
            s.viewport_width = w;
            s.viewport_height = h;
            s.css_width = cw;
            s.css_height = ch;
            s.dpr = dpr;
            s.resized = true;
        }
    }
}

/// Computes physical pixel dimensions and CSS layout dimensions using DPR capped at 2.0.
pub fn read_viewport(window: &Window, canvas: &HtmlCanvasElement) -> (u32, u32, f32, f32, f32) {
    let dpr = (window.device_pixel_ratio() as f32).clamp(1.0, 2.0);
    let cw = canvas.client_width();
    let ch = canvas.client_height();

    let css_w = if cw > 0 {
        cw as f32
    } else {
        window
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0)
            .max(1.0) as f32
    };
    let css_h = if ch > 0 {
        ch as f32
    } else {
        window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(720.0)
            .max(1.0) as f32
    };

    let px_w = (css_w * dpr).round().max(1.0) as u32;
    let px_h = (css_h * dpr).round().max(1.0) as u32;
    (px_w, px_h, css_w, css_h, dpr)
}

/// Checks for an exact `key=value` pair in `window.location.search`.
pub fn has_query_param(window: &Window, key: &str, value: &str) -> bool {
    window
        .location()
        .search()
        .ok()
        .map(|q| {
            q.trim_start_matches('?')
                .split('&')
                .any(|pair| match pair.split_once('=') {
                    Some((k, v)) => k == key && v == value,
                    None => false,
                })
        })
        .unwrap_or(false)
}
