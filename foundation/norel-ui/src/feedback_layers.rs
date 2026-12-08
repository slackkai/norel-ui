//! GPUI canvas & event-listener attachment helpers for all six
//! [`norel_design::spec::InteractionSignature`] modes in [`crate::feedback::NorelFeedbackLayer`].
//!
//! Strict low-power invariants:
//! - NEVER calls `window.request_animation_frame()` inside pointer/hover callbacks;
//! - `SpecularSpotlight`, `PhysicalDetent`, and `HardOffsetPress` NEVER request animation frames;
//! - `ElasticRipple` and `InkCrossFade` stop requesting frames immediately on settle, blur,
//!   or `cx.reduce_motion()`;
//! - Transient rounded clipping is delegated strictly to [`crate::backend::wrap_transient_rounded_clip`].

use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Corners, Div, ElementId, Entity, Hsla,
    InteractiveElement as _, IntoElement as _, MouseButton, MouseUpEvent, Pixels, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::spec::{FeedbackSpec, InteractionSignature, SpringSpec};

use crate::feedback_effects::{
    InkRevealState, PressSpringStore, SpotlightPaint, SpotlightState, compute_ink_underline_quad,
    emit_sdf_quad, paint_press_compression, paint_spotlight_effects,
};
use crate::feedback_geom::{
    CornerRadii, RippleSnapshot, RippleStore, compute_circle_quad, compute_ripple_quad,
    max_distance_to_rounded_rect,
};

fn notify_if_changed<T: 'static>(
    entity: &Entity<T>,
    window: &mut Window,
    cx: &mut App,
    mutate: impl FnOnce(&mut T) -> bool,
) {
    let changed = entity.update(cx, |state, cx| {
        let changed = mutate(state);
        if changed {
            cx.notify();
        }
        changed
    });
    if changed {
        window.refresh();
    }
}

pub(crate) fn apply_corners<E: Styled>(el: E, c: Corners<Pixels>) -> E {
    el.rounded_tl(c.top_left)
        .rounded_tr(c.top_right)
        .rounded_br(c.bottom_right)
        .rounded_bl(c.bottom_left)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_state_layer(
    id: &ElementId,
    group_name: SharedString,
    corners: Option<Corners<Pixels>>,
    hover_bg: Hsla,
    active_bg: Hsla,
    signature: InteractionSignature,
    accent: Hsla,
    outline: Hsla,
    has_resting_border: bool,
) -> AnyElement {
    let (border_w, hover_border, active_border) = if has_resting_border {
        (0.0, None, None)
    } else {
        match signature {
            InteractionSignature::MechanicalCrisp => {
                (1.0, Some(accent.alpha(0.45)), Some(accent.alpha(0.85)))
            }
            InteractionSignature::PhysicalDetent => {
                (1.0, Some(outline.alpha(0.55)), Some(accent.alpha(0.85)))
            }
            InteractionSignature::HardOffsetPress => (2.0, Some(outline), Some(accent)),
            InteractionSignature::ElasticRipple
            | InteractionSignature::InkCrossFade
            | InteractionSignature::SpecularSpotlight => (0.0, None, None),
        }
    };
    let press_bg = if signature == InteractionSignature::HardOffsetPress {
        active_bg.alpha((active_bg.a + 0.08).clamp(0.16, 0.32))
    } else {
        active_bg
    };

    div()
        .id((id.clone(), "state-layer"))
        .absolute()
        .inset_0()
        .when_some(corners, apply_corners)
        .when(border_w > 0.0, |this| {
            this.border(px(border_w)).border_color(transparent_black())
        })
        .group_hover(group_name.clone(), move |s| {
            let s = s.bg(hover_bg);
            if let Some(b) = hover_border {
                s.border_color(b)
            } else {
                s
            }
        })
        .group_active(group_name, move |s| {
            let s = s.bg(press_bg);
            if let Some(b) = active_border {
                s.border_color(b)
            } else {
                s
            }
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn attach_elastic_ripple(
    root: &mut Stateful<Div>,
    id: &ElementId,
    tint: Hsla,
    feedback: &FeedbackSpec,
    press_spec: SpringSpec,
    corners: Option<Corners<Pixels>>,
    radii: CornerRadii,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let allow = !cx.reduce_motion() && window.is_window_active();
    let now = cx.background_executor().now();
    let ripple_alpha = feedback.ripple_alpha.clamp(0.02, 0.45);
    let duration_ms = feedback.ripple_duration_ms.max(80);
    let ripples = window.use_keyed_state((id.clone(), "ripple-store"), cx, |_, _| {
        RippleStore::default()
    });
    let press = window.use_keyed_state((id.clone(), "press-spring"), cx, |_, _| {
        PressSpringStore::new(now)
    });
    let has_active = ripples.update(cx, |st, _| {
        if !allow {
            st.clear();
            false
        } else {
            st.prune_expired(now);
            !st.ripples.is_empty()
        }
    });
    if !allow {
        press.update(cx, |p, _| *p = PressSpringStore::new(now));
    } else {
        bind_elastic_listeners(root, &ripples, &press, duration_ms);
    }
    build_elastic_canvas(
        ripples,
        press,
        allow,
        has_active,
        tint,
        ripple_alpha,
        press_spec,
        corners,
        radii,
    )
}

fn bind_elastic_listeners(
    root: &mut Stateful<Div>,
    ripples: &Entity<RippleStore>,
    press: &Entity<PressSpringStore>,
    duration_ms: u16,
) {
    let (r_down, p_down) = (ripples.clone(), press.clone());
    root.interactivity()
        .on_mouse_down(MouseButton::Left, move |ev, win, cx| {
            let t = cx.background_executor().now();
            r_down.update(cx, |st, cx| {
                let (ox, oy) = st.bounds.map_or((0.0, 0.0), |b| {
                    (
                        f32::from(ev.position.x - b.origin.x),
                        f32::from(ev.position.y - b.origin.y),
                    )
                });
                st.push_ripple(ox, oy, t, duration_ms);
                cx.notify();
            });
            p_down.update(cx, |p, cx| {
                if p.set_target(1.0, t) {
                    cx.notify();
                }
            });
            win.refresh();
        });
    let release = |p_ent: Entity<PressSpringStore>| {
        move |_: &MouseUpEvent, win: &mut Window, cx: &mut App| {
            let t = cx.background_executor().now();
            notify_if_changed(&p_ent, win, cx, |p| p.set_target(0.0, t));
        }
    };
    root.interactivity()
        .on_mouse_up(MouseButton::Left, release(press.clone()));
    root.interactivity()
        .on_mouse_up_out(MouseButton::Left, release(press.clone()));
}

#[allow(clippy::too_many_arguments)]
fn build_elastic_canvas(
    ripples: Entity<RippleStore>,
    press: Entity<PressSpringStore>,
    allow: bool,
    has_active: bool,
    tint: Hsla,
    base_alpha: f32,
    press_spec: SpringSpec,
    corners: Option<Corners<Pixels>>,
    radii: CornerRadii,
) -> AnyElement {
    let layer = canvas(
        move |bounds, window, cx| {
            let now = cx.background_executor().now();
            let active = allow && window.is_window_active() && !cx.reduce_motion();
            let snaps = ripples.update(cx, |st, _| {
                st.bounds = Some(bounds);
                if !active {
                    st.clear();
                    return Vec::new();
                }
                st.prune_expired(now);
                st.snapshots(now)
            });
            let (p_val, p_settled) = press.update(cx, |p, _| {
                if !active {
                    *p = PressSpringStore::new(now);
                    (0.0, true)
                } else {
                    p.step(press_spec, now)
                }
            });
            if !snaps.is_empty() || !p_settled {
                window.request_animation_frame();
            } else if has_active {
                window.refresh();
            }
            (snaps, p_val)
        },
        move |bounds, (snaps, p_val), window, _| {
            if !snaps.is_empty() {
                let w = f32::from(bounds.size.width).max(1.0);
                let h = f32::from(bounds.size.height).max(1.0);
                paint_ripple_snapshots(bounds, w, h, radii, &snaps, tint, base_alpha, window);
            }
            paint_press_compression(bounds, radii, p_val, tint, window);
        },
    )
    .absolute()
    .inset_0()
    .into_any_element();

    crate::backend::wrap_transient_rounded_clip(layer, has_active, corners, radii.has_rounding())
}

pub(crate) fn attach_ink_crossfade(
    root: &mut Stateful<Div>,
    id: &ElementId,
    tint: Hsla,
    radii: CornerRadii,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let now = cx.background_executor().now();
    let store = window.use_keyed_state((id.clone(), "ink-reveal"), cx, |_, _| {
        InkRevealState::new(now)
    });
    bind_ink_listeners(root, &store);

    canvas(
        move |_, window, cx| {
            let t = cx.background_executor().now();
            let active = window.is_window_active();
            let instant = cx.reduce_motion();
            let (eased, pressed, settled) = store.update(cx, |st, _| {
                if !active {
                    *st = InkRevealState::new(t);
                    (0.0, false, true)
                } else {
                    st.step(t, instant)
                }
            });
            if active && !instant && !settled {
                window.request_animation_frame();
            }
            (eased, pressed)
        },
        move |bounds, (eased, pressed), window, _| {
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            if let Some((rq, alpha)) = compute_ink_underline_quad(w, h, radii, eased, pressed) {
                emit_sdf_quad(bounds.origin, rq, tint, alpha, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn bind_ink_listeners(root: &mut Stateful<Div>, store: &Entity<InkRevealState>) {
    let (h_ent, d_ent) = (store.clone(), store.clone());
    root.interactivity().on_hover(move |&hovered, win, cx| {
        let t = cx.background_executor().now();
        notify_if_changed(&h_ent, win, cx, |st| st.set_state(hovered, st.pressed, t));
    });
    root.interactivity()
        .on_mouse_down(MouseButton::Left, move |_, win, cx| {
            let t = cx.background_executor().now();
            notify_if_changed(&d_ent, win, cx, |st| st.set_state(true, true, t));
        });
    let release = |ent: Entity<InkRevealState>| {
        move |_: &MouseUpEvent, win: &mut Window, cx: &mut App| {
            let t = cx.background_executor().now();
            notify_if_changed(&ent, win, cx, |st| {
                st.pressed && st.set_state(st.hovered, false, t)
            });
        }
    };
    root.interactivity()
        .on_mouse_up(MouseButton::Left, release(store.clone()));
    root.interactivity()
        .on_mouse_up_out(MouseButton::Left, release(store.clone()));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn attach_spotlight(
    root: &mut Stateful<Div>,
    id: &ElementId,
    glow: Hsla,
    radius: f32,
    alpha: f32,
    radii: CornerRadii,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let reduce = cx.reduce_motion();
    let store = window.use_keyed_state((id.clone(), "spotlight"), cx, |_, _| {
        SpotlightState::default()
    });
    let h_ent = store.clone();
    root.interactivity().on_hover(move |&hovered, win, cx| {
        notify_if_changed(&h_ent, win, cx, |st| st.set_hovered(hovered));
    });
    if !reduce {
        let m_ent = store.clone();
        root.interactivity().on_mouse_move(move |ev, win, cx| {
            if !win.is_window_active() {
                return;
            }
            notify_if_changed(&m_ent, win, cx, |st| st.update_cursor(ev.position));
        });
    }
    canvas(
        move |bounds, window, cx| {
            let active = window.is_window_active();
            let red = cx.reduce_motion();
            let (hovered, cursor) = store.update(cx, |st, _| {
                st.bounds = Some(bounds);
                if !active {
                    st.set_hovered(false);
                }
                (st.hovered, st.cursor_local)
            });
            (hovered, cursor, red)
        },
        move |bounds, (hovered, cursor, red), window, _| {
            paint_spotlight_effects(
                bounds,
                radii,
                SpotlightPaint {
                    cursor,
                    hovered,
                    reduce_motion: red,
                    radius,
                    spotlight_alpha: alpha,
                    glow_color: glow,
                },
                window,
            );
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn paint_ripple_snapshots(
    bounds: Bounds<Pixels>,
    width: f32,
    height: f32,
    radii: CornerRadii,
    snapshots: &[RippleSnapshot],
    tint: Hsla,
    base_alpha: f32,
    window: &mut Window,
) {
    let sample = |max_r: f32, snap: RippleSnapshot| -> Option<(f32, f32)> {
        let t = snap.progress.clamp(0.0, 1.0);
        let radius = max_r * (0.12 + 0.88 * (1.0 - (1.0 - t).powi(3)));
        let alpha = (base_alpha * (1.0 - t * t)).clamp(0.0, 1.0);
        (alpha > 0.002 && radius.is_finite()).then_some((radius, alpha))
    };
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        if crate::backend::caps().shader_rounded_clip {
            for &snap in snapshots {
                let ox = snap.origin_x.clamp(0.0, width);
                let oy = snap.origin_y.clamp(0.0, height);
                let max_r = max_distance_to_rounded_rect(width, height, radii, ox, oy).max(12.0);
                if let Some((r, a)) = sample(max_r, snap)
                    && let Some(rq) = compute_circle_quad(ox, oy, r)
                {
                    emit_sdf_quad(bounds.origin, rq, tint, a, window);
                }
            }
            return;
        }
        let inset = if radii.has_rounding() && width > 4.0 && height > 4.0 {
            0.5_f32
        } else {
            0.0
        };
        let (dw, dh) = (
            (width - inset * 2.0).max(1.0),
            (height - inset * 2.0).max(1.0),
        );
        let origin = point(bounds.origin.x + px(inset), bounds.origin.y + px(inset));
        let dr = radii.inset(inset).clamped(dw, dh);
        for &snap in snapshots {
            let (ox, oy) = (
                (snap.origin_x - inset).clamp(0.0, dw),
                (snap.origin_y - inset).clamp(0.0, dh),
            );
            let max_r = max_distance_to_rounded_rect(dw, dh, dr, ox, oy).max(12.0);
            if let Some((r, a)) = sample(max_r, snap)
                && let Some(rq) = compute_ripple_quad(dw, dh, dr, ox, oy, r)
            {
                emit_sdf_quad(origin, rq, tint, a, window);
            }
        }
    });
}
