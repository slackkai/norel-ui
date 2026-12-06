//! Reusable click-origin Ink Ripple and state-layer feedback wrapper.
//!
//! Supports uniform (`corner_radius`) and asymmetric [`Corners<Pixels>`] (`corner_radii`).
//! Active ripples mount a native shader rounded clip on `backend-gpui-fast` ONLY while animating
//! (0 clip scopes at idle/resize) and fall back to a strictly contained SDF quad on `backend-gpui-pre`.

use std::rc::Rc;

#[cfg(not(feature = "backend-gpui-fast"))]
use gpui_kit::ContentMask;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Corners, ElementId, Hsla, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement, Pixels, Refineable as _, RenderOnce,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};
use norel_design::spec::{FeedbackSpec, NorelScope};

#[cfg(feature = "backend-gpui-fast")]
use crate::feedback_geom::compute_circle_quad;
#[cfg(not(feature = "backend-gpui-fast"))]
use crate::feedback_geom::compute_ripple_quad;
use crate::feedback_geom::{
    CornerRadii, RippleQuad, RippleSnapshot, RippleStore, max_distance_to_rounded_rect,
};
use crate::theme_bridge::{active_design_preset, color_with_alpha, rgba_to_hsla};

pub use crate::feedback_geom::MAX_ACTIVE_RIPPLES;

/// Resolves effective ripple enablement following `instance -> NorelScope -> Preset.feedback`.
#[must_use]
pub const fn resolve_ripple_enabled(
    instance_override: Option<bool>,
    scope: Option<&NorelScope>,
    feedback: &FeedbackSpec,
) -> bool {
    if let Some(enabled) = instance_override {
        return enabled;
    }
    if let Some(scope) = scope
        && let Some(enabled) = scope.ripple_enabled
    {
        return enabled;
    }
    feedback.ripple_enabled
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Interactive wrapper providing hover/active state-layer tinting and click-origin Ink Ripples.
#[derive(IntoElement)]
pub struct NorelFeedbackLayer {
    id: ElementId,
    ripple_override: Option<bool>,
    ripple_color: Option<Hsla>,
    press_feedback: bool,
    corner_radii: Option<Corners<Pixels>>,
    scope: Option<NorelScope>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelFeedbackLayer {
    /// Creates a new feedback wrapper keyed by `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            ripple_override: None,
            ripple_color: None,
            press_feedback: true,
            corner_radii: None,
            scope: None,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Instance-level override for click-origin Ink Ripples
    /// (falls back to `NorelScope::ripple_enabled` -> `DesignPreset.feedback.ripple_enabled`).
    #[must_use]
    pub fn ripple(mut self, enabled: bool) -> Self {
        self.ripple_override = Some(enabled);
        self
    }

    /// Instance-level override for the Ink Ripple tint color.
    #[must_use]
    pub fn ripple_color(mut self, color: Hsla) -> Self {
        self.ripple_color = Some(color);
        self
    }

    /// Enables or disables hover/active state-layer feedback (enabled by default).
    #[must_use]
    pub fn press_feedback(mut self, enabled: bool) -> Self {
        self.press_feedback = enabled;
        self
    }

    /// Uniform corner radius hint matching the wrapped card/control.
    #[must_use]
    pub fn corner_radius(mut self, radius: Pixels) -> Self {
        self.corner_radii = Some(Corners::all(radius));
        self
    }

    /// Per-corner radii hint matching asymmetric cards, top-rounded tabs, or split pills.
    #[must_use]
    pub fn corner_radii(mut self, radii: Corners<Pixels>) -> Self {
        self.corner_radii = Some(radii);
        self
    }

    /// Applies an explicit local [`NorelScope`] override (`ripple_enabled`, `accent_override`).
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Optional click handler; pointer-down ripple capture never swallows clicks to children.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for NorelFeedbackLayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelFeedbackLayer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelFeedbackLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let feedback = &preset.feedback;
        let colors = &preset.style.colors;
        let scope = self.scope;

        let ripple_enabled = resolve_ripple_enabled(self.ripple_override, scope.as_ref(), feedback);
        let allow_ripple = ripple_enabled && !cx.reduce_motion() && window.is_window_active();

        let base_tint = self
            .ripple_color
            .or_else(|| scope.and_then(|s| s.accent_override).map(rgba_to_hsla))
            .unwrap_or_else(|| {
                if feedback.use_state_layer_tint {
                    rgba_to_hsla(colors.primary)
                } else {
                    rgba_to_hsla(colors.on_surface)
                }
            });

        let hover_bg = if feedback.use_state_layer_tint {
            base_tint.alpha(feedback.hover_opacity)
        } else {
            color_with_alpha(colors.on_surface, feedback.hover_opacity)
        };
        let active_bg = if feedback.use_state_layer_tint {
            base_tint.alpha(feedback.pressed_opacity)
        } else {
            color_with_alpha(colors.on_surface, feedback.pressed_opacity)
        };
        let ripple_alpha = feedback.ripple_alpha.clamp(0.02, 0.45);
        let duration_ms = feedback.ripple_duration_ms.max(80);
        let corners = self.corner_radii.or_else(|| {
            scope
                .and_then(|s| s.radius_override)
                .map(|r| Corners::all(px(r)))
        });
        let radii = corners
            .map(CornerRadii::from_corners)
            .unwrap_or_else(|| CornerRadii::uniform(0.0));

        let store = window.use_keyed_state((self.id.clone(), "ripple-store"), cx, |_, _| {
            RippleStore::default()
        });
        let now = cx.background_executor().now();
        let has_active_ripples = store.update(cx, |state, _| {
            if !allow_ripple {
                state.clear();
                false
            } else {
                state.prune_expired(now);
                !state.ripples.is_empty()
            }
        });

        let ripple_layer = build_ripple_layer(
            store.clone(),
            allow_ripple,
            has_active_ripples,
            base_tint,
            ripple_alpha,
            corners,
            radii,
        );

        let down_store = store.clone();
        let mut root = div()
            .id(self.id)
            .relative()
            .when_some(corners, |this, c| {
                this.rounded_tl(c.top_left)
                    .rounded_tr(c.top_right)
                    .rounded_br(c.bottom_right)
                    .rounded_bl(c.bottom_left)
            })
            .when(self.press_feedback, |this| {
                this.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg))
            })
            .when(allow_ripple, |this| {
                this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    let now = cx.background_executor().now();
                    down_store.update(cx, |state, cx| {
                        let (ox, oy) = match state.bounds {
                            Some(b) => (
                                f32::from(event.position.x - b.origin.x),
                                f32::from(event.position.y - b.origin.y),
                            ),
                            None => (0.0, 0.0),
                        };
                        state.push_ripple(ox, oy, now, duration_ms);
                        cx.notify();
                    });
                    window.refresh();
                })
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            });

        root.style().refine(&self.style);
        root.children(self.children).child(ripple_layer)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_ripple_layer(
    store: gpui_kit::Entity<RippleStore>,
    allow_ripple: bool,
    has_active_ripples: bool,
    tint: Hsla,
    base_alpha: f32,
    corners: Option<Corners<Pixels>>,
    radii: CornerRadii,
) -> AnyElement {
    let ripple_canvas = canvas(
        move |bounds, window, cx| {
            let now = cx.background_executor().now();
            let active = allow_ripple && window.is_window_active() && !cx.reduce_motion();
            let snapshots = store.update(cx, |state, _| {
                state.bounds = Some(bounds);
                if !active {
                    state.clear();
                    return Vec::new();
                }
                state.prune_expired(now);
                state.snapshots(now)
            });
            if !snapshots.is_empty() {
                window.request_animation_frame();
            } else if has_active_ripples {
                // Ripple expired between `render` and `prepaint`; run one clean settle frame so
                // any active-only rounded clip wrapper unmounts immediately.
                window.refresh();
            }
            snapshots
        },
        move |bounds, snapshots, window, _| {
            if snapshots.is_empty() {
                return;
            }
            let width = f32::from(bounds.size.width).max(1.0);
            let height = f32::from(bounds.size.height).max(1.0);
            paint_ripple_snapshots(
                bounds, width, height, radii, &snapshots, tint, base_alpha, window,
            );
        },
    )
    .absolute()
    .inset_0();

    #[cfg(feature = "backend-gpui-fast")]
    {
        if has_active_ripples {
            let mut clip = div().absolute().inset_0().overflow_hidden();
            if let Some(c) = corners
                && radii.has_rounding()
            {
                clip = clip
                    .rounded_tl(c.top_left)
                    .rounded_tr(c.top_right)
                    .rounded_br(c.bottom_right)
                    .rounded_bl(c.bottom_left);
            }
            return clip.child(ripple_canvas).into_any_element();
        }
        ripple_canvas.into_any_element()
    }

    #[cfg(not(feature = "backend-gpui-fast"))]
    {
        let _ = (has_active_ripples, corners);
        ripple_canvas.into_any_element()
    }
}

fn emit_ripple_quad(
    origin: gpui_kit::Point<Pixels>,
    rq: RippleQuad,
    tint: Hsla,
    alpha: f32,
    window: &mut Window,
) {
    let mut quad = fill(
        Bounds::new(
            point(origin.x + px(rq.x), origin.y + px(rq.y)),
            size(px(rq.width), px(rq.height)),
        ),
        tint.alpha(alpha),
    );
    quad.corner_radii = Corners {
        top_left: px(rq.top_left),
        top_right: px(rq.top_right),
        bottom_right: px(rq.bottom_right),
        bottom_left: px(rq.bottom_left),
    };
    window.paint_quad(quad);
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

    #[cfg(feature = "backend-gpui-fast")]
    for &snap in snapshots {
        let ox = snap.origin_x.clamp(0.0, width);
        let oy = snap.origin_y.clamp(0.0, height);
        let max_r = max_distance_to_rounded_rect(width, height, radii, ox, oy).max(12.0);
        if let Some((radius, alpha)) = sample(max_r, snap)
            && let Some(rq) = compute_circle_quad(ox, oy, radius)
        {
            emit_ripple_quad(bounds.origin, rq, tint, alpha, window);
        }
    }

    #[cfg(not(feature = "backend-gpui-fast"))]
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let inset = if radii.has_rounding() && width > 4.0 && height > 4.0 {
            0.5_f32
        } else {
            0.0_f32
        };
        let draw_w = (width - inset * 2.0).max(1.0);
        let draw_h = (height - inset * 2.0).max(1.0);
        let draw_origin = point(bounds.origin.x + px(inset), bounds.origin.y + px(inset));
        let draw_radii = radii.inset(inset).clamped(draw_w, draw_h);

        for &snap in snapshots {
            let ox = (snap.origin_x - inset).clamp(0.0, draw_w);
            let oy = (snap.origin_y - inset).clamp(0.0, draw_h);
            let max_r = max_distance_to_rounded_rect(draw_w, draw_h, draw_radii, ox, oy).max(12.0);
            if let Some((radius, alpha)) = sample(max_r, snap)
                && let Some(rq) = compute_ripple_quad(draw_w, draw_h, draw_radii, ox, oy, radius)
            {
                emit_ripple_quad(draw_origin, rq, tint, alpha, window);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn ripple_store_caps_active_ripples_and_prunes_expired() {
        let mut store = RippleStore::default();
        let t0 = Instant::now();
        for ix in 0..8 {
            store.push_ripple(
                ix as f32 * 10.0,
                12.0,
                t0 + Duration::from_millis(ix * 20),
                300,
            );
        }
        assert_eq!(store.ripples.len(), MAX_ACTIVE_RIPPLES);
        assert!((store.ripples[0].origin_x - 40.0).abs() < 1e-4);
        assert!((store.ripples[3].origin_x - 70.0).abs() < 1e-4);
        store.prune_expired(t0 + Duration::from_millis(500));
        assert!(store.ripples.is_empty());
    }

    #[test]
    fn ripple_precedence_follows_instance_then_scope_then_preset() {
        use norel_design::preset::{DesignPreset, SeedColor};
        use norel_design::spec::ThemeMode;

        let p_fb = &DesignPreset::precision(ThemeMode::Dark).feedback;
        let t_fb = &DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo).feedback;
        let on = NorelScope::new().with_ripple(true);
        let off = NorelScope::new().with_ripple(false);

        assert!(!resolve_ripple_enabled(None, None, p_fb));
        assert!(resolve_ripple_enabled(None, None, t_fb));
        assert!(resolve_ripple_enabled(None, Some(&on), p_fb));
        assert!(!resolve_ripple_enabled(None, Some(&off), t_fb));
        assert!(!resolve_ripple_enabled(Some(false), Some(&on), t_fb));
        assert!(resolve_ripple_enabled(Some(true), Some(&off), p_fb));
    }
}
