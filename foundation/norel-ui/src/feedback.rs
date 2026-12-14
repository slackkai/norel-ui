//! Reusable 6-signature interactive feedback wrapper ([`NorelFeedbackLayer`]).
//!
//! Supports all six [`InteractionSignature`] paradigms with zero `paint_path`, zero permanent
//! rounded overflow clipping, and strict `0.00%` idle CPU across all GPUI backends:
//! - `MechanicalCrisp` (Precision): instant `1px` crisp accent frame + subtle wash; zero canvas.
//! - `ElasticRipple` (Tonal): click-origin Ink Ripple + analytic press rebound spring.
//! - `InkCrossFade` (Paper): calm `180ms` centered `2px` bottom warm-ink underline + soft wash.
//! - `SpecularSpotlight` (Atmosphere): event-driven concentric SDF glow + `1px` rim highlights.
//! - `PhysicalDetent` (Tactile): event-driven top recessed detent shadow + chassis border latch.
//! - `HardOffsetPress` (Swiss): event-driven bold `2px` outline hover + high-contrast press wash.

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
#[cfg(test)]
use gpui_kit::px;
use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, Corners, ElementId, FocusHandle, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement, Pixels, Refineable as _,
    RenderOnce, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
#[cfg(test)]
use norel_design::color::RgbaColor;
use norel_design::spec::{FeedbackSpec, InteractionSignature, NorelScope};

use crate::a11y_focus::{A11yProps, FocusRingExt as _, SuppressMouseFocusExt as _};
#[cfg(test)]
use crate::feedback_geom::CornerRadii;
use crate::feedback_layers::{apply_corners, build_state_layer};
#[cfg(test)]
use crate::scope::resolve_scoped_design;
#[cfg(test)]
use crate::theme_bridge::rgba_to_hsla;
use crate::theme_bridge::with_active_design_state;

#[path = "feedback_resolve.rs"]
mod resolve;

pub use crate::feedback_geom::MAX_ACTIVE_RIPPLES;
use resolve::{
    EffectSpec, FeedbackThemeSnapshot, attach_signature_effect, prepare_press_feedback,
    resolve_feedback_geometry_from_outer, resolve_outer_corners, resolve_press_colors,
};
#[cfg(test)]
use resolve::{extract_style_corner_radii, resolve_feedback_geometry};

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
    if let Some(s) = scope
        && let Some(enabled) = s.ripple_enabled
    {
        return enabled;
    }
    feedback.ripple_enabled
}

const fn disable_ripple_fallback(
    scope: Option<&NorelScope>,
    feedback: &FeedbackSpec,
) -> InteractionSignature {
    use InteractionSignature as S;
    if let Some(s) = scope
        && let Some(sig) = s.interaction_signature
        && !matches!(sig, S::ElasticRipple)
    {
        return sig;
    }
    if matches!(feedback.signature, S::ElasticRipple) {
        S::MechanicalCrisp
    } else {
        feedback.signature
    }
}

/// Pure deterministic signature precedence resolver:
/// `instance.signature -> instance.ripple -> NorelScope -> Preset.feedback.signature`.
#[must_use]
pub const fn resolve_interaction_signature(
    signature_override: Option<InteractionSignature>,
    ripple_override: Option<bool>,
    scope: Option<&NorelScope>,
    feedback: &FeedbackSpec,
) -> InteractionSignature {
    use InteractionSignature as S;
    if let Some(sig) = signature_override {
        return sig;
    }
    if let Some(r) = ripple_override {
        return if r {
            S::ElasticRipple
        } else {
            disable_ripple_fallback(scope, feedback)
        };
    }
    if let Some(s) = scope {
        if let Some(sig) = s.interaction_signature {
            return sig;
        }
        if let Some(r) = s.ripple_enabled {
            return if r {
                S::ElasticRipple
            } else {
                disable_ripple_fallback(None, feedback)
            };
        }
    }
    feedback.signature
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type KeyDownHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) + 'static>;

#[derive(Default)]
struct FeedbackProps {
    signature_override: Option<InteractionSignature>,
    ripple_override: Option<bool>,
    ripple_color: Option<Hsla>,
    spotlight_color: Option<Hsla>,
    corner_radii: Option<Corners<Pixels>>,
    scope: Option<NorelScope>,
    focus_handle: Option<(FocusHandle, bool)>,
    suppress_mouse_focus: bool,
    focus_ring: Option<Vec<BoxShadow>>,
    a11y: Option<A11yProps>,
    a11y_disabled: bool,
    active_style: Option<StyleRefinement>,
    on_click: Option<ClickHandler>,
    on_key_down: Option<KeyDownHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// Interactive wrapper providing 6-signature state-layer, ripple, underline, spotlight,
/// physical detent, and hard-offset press feedback.
#[derive(IntoElement)]
pub struct NorelFeedbackLayer {
    id: ElementId,
    press_feedback: bool,
    p: FeedbackProps,
}

macro_rules! fb_setters {
    ($($(#[$m:meta])* $v:vis $f:ident($a:ident: $t:ty) => $b:expr;)*) => {
        $($(#[$m])* #[must_use] $v fn $f(mut self, $a: $t) -> Self { $b(&mut self, $a); self })*
    };
}

impl NorelFeedbackLayer {
    /// Creates a new feedback wrapper keyed by `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            press_feedback: true,
            p: FeedbackProps::default(),
        }
    }

    fb_setters! {
        /// Instance-level override for [`InteractionSignature`]
        /// (`instance.signature -> instance.ripple -> NorelScope -> Preset.feedback.signature`).
        pub signature(v: InteractionSignature) => |s: &mut Self, v| s.p.signature_override = Some(v);
        /// Instance-level override for click-origin Ink Ripples.
        pub ripple(v: bool) => |s: &mut Self, v| s.p.ripple_override = Some(v);
        /// Instance-level override for the Ink Ripple / state-layer tint color.
        pub ripple_color(v: Hsla) => |s: &mut Self, v| s.p.ripple_color = Some(v);
        /// Instance-level override for the `SpecularSpotlight` glow color.
        pub spotlight_color(v: Hsla) => |s: &mut Self, v| s.p.spotlight_color = Some(v);
        /// Enables or disables hover/active state-layer and signature feedback (enabled by default).
        pub press_feedback(v: bool) => |s: &mut Self, v| s.press_feedback = v;
        /// Uniform corner radius hint matching the wrapped card/control.
        pub corner_radius(v: Pixels) => |s: &mut Self, v| s.p.corner_radii = Some(Corners::all(v));
        /// Per-corner radii hint matching asymmetric cards, top-rounded tabs, or split pills.
        pub corner_radii(v: Corners<Pixels>) => |s: &mut Self, v| s.p.corner_radii = Some(v);
        /// Applies an explicit local [`NorelScope`] override.
        pub scope(v: NorelScope) => |s: &mut Self, v| s.p.scope = Some(v);
        /// Attaches a keyboard-only focus ring applied via `.focus_visible(..)`.
        pub focus_ring(v: Vec<BoxShadow>) => |s: &mut Self, v| s.p.focus_ring = Some(v);
        /// Attaches AccessKit semantics applied to the root interactive element.
        pub a11y(v: A11yProps) => |s: &mut Self, v| s.p.a11y = Some(v);
        pub(crate) suppress_mouse_focus(v: bool) => |s: &mut Self, v| s.p.suppress_mouse_focus = v;
        pub(crate) a11y_disabled(v: bool) => |s: &mut Self, v| s.p.a11y_disabled = v;
        pub(crate) active_style(v: StyleRefinement) => |s: &mut Self, v| s.p.active_style = Some(v);
    }

    /// Optional click handler; pointer-down ripple capture never swallows clicks to children.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.p.on_click = Some(Rc::new(handler));
        self
    }

    pub(crate) fn on_key_down(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.p.on_key_down = Some(Rc::new(handler));
        self
    }

    pub(crate) fn track_focus_handle(mut self, handle: FocusHandle, tab_stop: bool) -> Self {
        self.p.focus_handle = Some((handle, tab_stop));
        self
    }
}

impl ParentElement for NorelFeedbackLayer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.p.children.extend(elements);
    }
}

impl Styled for NorelFeedbackLayer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.p.style
    }
}

impl RenderOnce for NorelFeedbackLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = self.p;
        let rem = window.rem_size();
        let outer_corners = resolve_outer_corners(p.corner_radii, &p.style, p.scope.as_ref(), rem);

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .when(p.style.display.is_none(), |t| t.flex().flex_col())
            .when_some(outer_corners, apply_corners)
            .when_some(p.focus_handle, |t, (h, tab)| {
                t.track_focus(&h.tab_index(0).tab_stop(tab))
            })
            .when(p.suppress_mouse_focus, |t| t.suppress_mouse_focus())
            .when_some(p.focus_ring, |t, ring| {
                let base_shadows = p.style.box_shadow.clone().unwrap_or_default();
                t.norel_focus_ring(base_shadows, ring)
            })
            .when_some(p.on_key_down, |t, cb| {
                t.on_key_down(move |e, w, cx| cb(e, w, cx))
            })
            .when_some(p.on_click, |t, cb| t.on_click(move |e, w, cx| cb(e, w, cx)));
        if let Some(a11y) = p.a11y {
            root = a11y.apply(root);
        }

        let press_layers = if let Some((grp, theme)) =
            prepare_press_feedback(self.press_feedback, &self.id, || {
                with_active_design_state(cx, |global, backdrop| {
                    FeedbackThemeSnapshot::resolve(global, backdrop, p.scope.as_ref())
                })
            }) {
            root = root
                .group(grp.clone())
                .cursor_pointer()
                .when_some(p.active_style, |t, a| {
                    t.active(move |mut s| {
                        s.refine(&a);
                        s
                    })
                });
            let geom = resolve_feedback_geometry_from_outer(outer_corners, &p.style, rem);
            let sig = resolve_interaction_signature(
                p.signature_override,
                p.ripple_override,
                p.scope.as_ref(),
                &theme.feedback,
            );
            let colors =
                resolve_press_colors(&theme, p.scope.as_ref(), p.ripple_color, p.spotlight_color);
            let state = build_state_layer(
                &self.id,
                grp.clone(),
                geom.inner_corners,
                colors.hover_bg,
                colors.pressed_bg,
                sig,
                colors.effect_tint,
                colors.outline,
                geom.has_resting_border,
            );
            let spec = EffectSpec { sig, colors, geom };
            let effect =
                attach_signature_effect(&mut root, &self.id, grp, &theme, spec, window, cx);
            Some((state, effect))
        } else {
            None
        };

        root.style().refine(&p.style);
        root.children(p.children)
            .when_some(press_layers, |t, (state, effect)| {
                t.child(state).when_some(effect, |el, eff| el.child(eff))
            })
            .a11y_disabled(p.a11y_disabled)
    }
}

#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;
