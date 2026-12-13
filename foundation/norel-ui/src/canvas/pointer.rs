//! Continue gestures in the window capture phase, even over a sibling or outside the viewport.
use super::{CanvasInput, CanvasPoint, InputHandler};
use gpui_kit::{
    App, DispatchPhase, ElementId, Hitbox, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollEvent, Subscription, Window, px,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Default)]
pub(super) struct Pointer {
    origin: Cell<Point<Pixels>>,
    active: Cell<bool>,
    latest: RefCell<Option<InputHandler>>,
}
struct Capture {
    pointer: Rc<Pointer>,
    _activation: Subscription,
}
impl Pointer {
    pub fn get(id: ElementId, window: &mut Window, cx: &mut App) -> Rc<Self> {
        let state = window.use_keyed_state((id, "canvas-input"), cx, |w, cx| Capture {
            pointer: Rc::default(),
            _activation: cx.observe_window_activation(w, |capture: &mut Capture, w, cx| {
                if !w.is_window_active() {
                    capture.pointer.finish(CanvasInput::Cancel, w, cx);
                }
            }),
        });
        state.read(cx).pointer.clone()
    }
    pub fn measure(&self, origin: Point<Pixels>) {
        self.origin.set(origin);
    }
    pub fn clear_active(&self) {
        self.active.set(false);
    }
    fn local(&self, pos: Point<Pixels>) -> CanvasPoint {
        let origin = self.origin.get();
        CanvasPoint::new((pos.x - origin.x).into(), (pos.y - origin.y).into())
    }
    fn finish(&self, event: CanvasInput, w: &mut Window, cx: &mut App) {
        if !self.active.replace(false) {
            return;
        }
        let handler = self.latest.borrow().clone();
        if let Some(handler) = handler {
            handler(&event, w, cx);
        }
    }

    pub fn listen(self: &Rc<Self>, hit: Hitbox, handler: InputHandler, w: &mut Window) {
        *self.latest.borrow_mut() = Some(handler.clone());
        let down = self.clone();
        let start = handler.clone();
        let id = hit.id;
        w.on_mouse_event::<MouseDownEvent>(move |ev, phase, w, cx| {
            if ev.button != MouseButton::Left {
                return;
            }
            if phase == DispatchPhase::Capture {
                down.finish(CanvasInput::Cancel, w, cx);
            } else if id.is_hovered(w) {
                down.active.set(true);
                cx.stop_propagation();
                start(
                    &CanvasInput::Down {
                        at: down.local(ev.position),
                        clicks: ev.click_count,
                    },
                    w,
                    cx,
                );
            }
        });
        let drag = self.clone();
        w.on_mouse_event::<MouseMoveEvent>(move |ev, phase, w, cx| {
            if phase != DispatchPhase::Capture || !drag.active.get() {
                return;
            }
            cx.stop_propagation();
            if ev.pressed_button == Some(MouseButton::Left) {
                let current = drag.latest.borrow().clone();
                if let Some(current) = current {
                    current(&CanvasInput::Drag(drag.local(ev.position)), w, cx);
                }
            } else {
                drag.finish(CanvasInput::Cancel, w, cx);
            }
        });
        let up = self.clone();
        w.on_mouse_event::<MouseUpEvent>(move |ev, phase, w, cx| {
            if phase == DispatchPhase::Capture && ev.button == MouseButton::Left && up.active.get()
            {
                cx.stop_propagation();
                up.finish(CanvasInput::Up(up.local(ev.position)), w, cx);
            }
        });
        let wheel = self.clone();
        w.on_mouse_event::<ScrollEvent>(move |ev, phase, w, cx| {
            if phase != DispatchPhase::Bubble || !hit.should_handle_scroll(w) {
                return;
            }
            let dy = f32::from(ev.delta.pixel_delta(px(32.)).y);
            if dy.is_finite() && dy != 0. {
                cx.stop_propagation();
                let factor = (dy * 0.0035).clamp(-1., 1.).exp();
                handler(
                    &CanvasInput::Zoom {
                        at: wheel.local(ev.position),
                        factor,
                    },
                    w,
                    cx,
                );
            }
        });
    }
}
