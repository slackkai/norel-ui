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
use gpui_kit::{
    AbsoluteLength, AnyElement, App, BoxShadow, ClickEvent, Corners, ElementId, FocusHandle, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement, Pixels, Refineable as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    div, prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::color::RgbaColor;
use norel_design::spec::{FeedbackSpec, InteractionSignature, NorelScope};

use crate::a11y_focus::{A11yProps, FocusRingExt as _, SuppressMouseFocusExt as _};

use crate::feedback_geom::CornerRadii;
use crate::feedback_layers::{
    apply_corners, attach_elastic_ripple, attach_ink_crossfade, attach_spotlight, build_state_layer,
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
        let preset = active_design_preset(cx);
        let (fb, c, p) = (&preset.feedback, &preset.style.colors, self.p);
        let sig = resolve_interaction_signature(
            p.signature_override,
            p.ripple_override,
            p.scope.as_ref(),
            fb,
        );
        let accent_rgb = p.scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
        let (accent, outline) = (rgba_to_hsla(accent_rgb), rgba_to_hsla(c.outline));
        let state_tint = p.ripple_color.unwrap_or_else(|| {
            if fb.use_state_layer_tint {
                accent
            } else {
                rgba_to_hsla(c.on_surface)
            }
        });
        let effect_tint = p.ripple_color.unwrap_or(accent);
        let geom = resolve_feedback_geometry(
            p.corner_radii,
            &p.style,
            p.scope.as_ref(),
            window.rem_size(),
        );
        let grp = SharedString::from(format!("norel-fb-{:?}", self.id));

        let base_shadows = p.style.box_shadow.clone().unwrap_or_default();
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .when(p.style.display.is_none(), |t| t.flex().flex_col())
            .when_some(geom.outer_corners, apply_corners)
            .when_some(p.focus_handle, |t, (h, tab)| {
                t.track_focus(&h.tab_index(0).tab_stop(tab))
            })
            .when(p.suppress_mouse_focus, |t| t.suppress_mouse_focus())
            .when_some(p.focus_ring, |t, ring| {
                t.norel_focus_ring(base_shadows, ring)
            })
            .when(self.press_feedback, |t| {
                t.group(grp.clone()).cursor_pointer()
            })
            .when_some(
                self.press_feedback.then_some(p.active_style).flatten(),
                |t, a| {
                    t.active(move |mut s| {
                        s.refine(&a);
                        s
                    })
                },
            )
            .when_some(p.on_key_down, |t, cb| {
                t.on_key_down(move |e, w, cx| cb(e, w, cx))
            })
            .when_some(p.on_click, |t, cb| t.on_click(move |e, w, cx| cb(e, w, cx)));
        if let Some(a11y) = p.a11y {
            root = a11y.apply(root);
        }

        let (h_bg, p_bg) = (
            state_tint.alpha(fb.hover_opacity),
            state_tint.alpha(fb.pressed_opacity),
        );
        let spec = EffectSpec {
            sig,
            accent_rgb,
            tint: effect_tint,
            spotlight: p.spotlight_color,
            geom,
        };
        let state_layer = self.press_feedback.then(|| {
            build_state_layer(
                &self.id,
                grp.clone(),
                geom.inner_corners,
                h_bg,
                p_bg,
                sig,
                effect_tint,
                outline,
                geom.has_resting_border,
            )
        });
        let effect_layer = self
            .press_feedback
            .then(|| attach_signature_effect(&mut root, &self.id, grp, &preset, spec, window, cx))
            .flatten();

        root.style().refine(&p.style);
        root.children(p.children)
            .when_some(state_layer, |t, el| t.child(el))
            .when_some(effect_layer, |t, el| t.child(el))
            .a11y_disabled(p.a11y_disabled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FeedbackGeometry {
    outer_corners: Option<Corners<Pixels>>,
    inner_corners: Option<Corners<Pixels>>,
    inner_radii: CornerRadii,
    has_resting_border: bool,
}

#[derive(Clone, Copy)]
struct EffectSpec {
    sig: InteractionSignature,
    accent_rgb: RgbaColor,
    tint: Hsla,
    spotlight: Option<Hsla>,
    geom: FeedbackGeometry,
}

fn abs_px(v: Option<AbsoluteLength>, rem: Pixels) -> f32 {
    v.map_or(0.0, |len| f32::from(len.to_pixels(rem)).max(0.0))
}

fn extract_style_corner_radii(style: &StyleRefinement, rem: Pixels) -> Option<Corners<Pixels>> {
    let c = &style.corner_radii;
    [c.top_left, c.top_right, c.bottom_right, c.bottom_left]
        .iter()
        .any(Option::is_some)
        .then(|| Corners {
            top_left: px(abs_px(c.top_left, rem)),
            top_right: px(abs_px(c.top_right, rem)),
            bottom_right: px(abs_px(c.bottom_right, rem)),
            bottom_left: px(abs_px(c.bottom_left, rem)),
        })
}

fn resolve_feedback_geometry(
    explicit: Option<Corners<Pixels>>,
    style: &StyleRefinement,
    scope: Option<&NorelScope>,
    rem: Pixels,
) -> FeedbackGeometry {
    let outer_corners = explicit
        .or_else(|| extract_style_corner_radii(style, rem))
        .or_else(|| {
            scope
                .and_then(|s| s.radius_override)
                .map(|r| Corners::all(px(r)))
        });
    let b = &style.border_widths;
    let [t, r, bt, l] = [b.top, b.right, b.bottom, b.left].map(|v| abs_px(v, rem));
    let sub = |v: Pixels, w: f32| px((f32::from(v) - w).max(0.0));
    let inner_corners = outer_corners.map(|c| Corners {
        top_left: sub(c.top_left, t.max(l)),
        top_right: sub(c.top_right, t.max(r)),
        bottom_right: sub(c.bottom_right, bt.max(r)),
        bottom_left: sub(c.bottom_left, bt.max(l)),
    });
    let inner_radii =
        inner_corners.map_or_else(|| CornerRadii::uniform(0.0), CornerRadii::from_corners);
    FeedbackGeometry {
        outer_corners,
        inner_corners,
        inner_radii,
        has_resting_border: t.max(r).max(bt).max(l) > 0.0,
    }
}

fn attach_signature_effect(
    root: &mut gpui_kit::Stateful<gpui_kit::Div>,
    id: &ElementId,
    grp: SharedString,
    preset: &norel_design::preset::DesignPreset,
    spec: EffectSpec,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    use InteractionSignature as S;
    let (fb, is_dark) = (&preset.feedback, preset.style.mode.is_dark());
    let (corners, radii) = (spec.geom.inner_corners, spec.geom.inner_radii);
    match spec.sig {
        S::MechanicalCrisp | S::HardOffsetPress => None,
        S::PhysicalDetent => {
            let a = if is_dark { 0.45 } else { 0.22 };
            let shadow = color_with_alpha(RgbaColor::from_hex(0x0A_0B_0E), a);
            Some(
                div()
                    .id((id.clone(), "detent-inset"))
                    .absolute()
                    .inset_0()
                    .when_some(corners, apply_corners)
                    .border_t_2()
                    .border_color(transparent_black())
                    .group_active(grp, move |s| s.border_color(shadow))
                    .into_any_element(),
            )
        }
        S::ElasticRipple => {
            let sp = preset.motion.spring_control;
            Some(attach_elastic_ripple(
                root, id, spec.tint, fb, sp, corners, radii, window, cx,
            ))
        }
        S::InkCrossFade => Some(attach_ink_crossfade(root, id, spec.tint, radii, window, cx)),
        S::SpecularSpotlight => {
            let rgb = if is_dark {
                spec.accent_rgb.blend(preset.style.specular_rim_color, 0.72)
            } else {
                spec.accent_rgb
            };
            let glow = spec.spotlight.unwrap_or_else(|| rgba_to_hsla(rgb));
            let def_a = if is_dark { 0.18 } else { 0.24 };
            let alpha = if fb.spotlight_alpha > 0.01 {
                fb.spotlight_alpha.clamp(0.0, 0.45)
            } else {
                def_a
            };
            let rad = fb.spotlight_radius_px.max(48.0);
            Some(attach_spotlight(
                root, id, glow, rad, alpha, radii, window, cx,
            ))
        }
    }
}

#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;
