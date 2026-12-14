//! Private token snapshot, press color, border-inset geometry, and signature-effect attachment
//! helpers for [`super::NorelFeedbackLayer`].

use gpui_kit::{
    AbsoluteLength, AnyElement, App, Corners, ElementId, Hsla, InteractiveElement as _,
    IntoElement as _, Pixels, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::{FeedbackSpec, InteractionSignature, NorelScope, SpringSpec};

use crate::feedback_geom::CornerRadii;
use crate::feedback_layers::{
    apply_corners, attach_elastic_ripple, attach_ink_crossfade, attach_spotlight,
};
use crate::scope::resolve_scoped_design;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

/// Small `Copy` snapshot of active design tokens required by [`super::NorelFeedbackLayer`] and
/// [`attach_signature_effect`], avoiding per-row [`DesignPreset`] clones on hot render paths.
///
/// Palette, polarity, and specular rim come from the locally scoped preset while `feedback` keeps
/// the raw global [`FeedbackSpec`] so [`super::resolve_interaction_signature`] and
/// [`super::resolve_ripple_enabled`] preserve the `instance > scope > preset` contract.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FeedbackThemeSnapshot {
    pub(super) feedback: FeedbackSpec,
    pub(super) primary: RgbaColor,
    pub(super) outline: RgbaColor,
    pub(super) on_surface: RgbaColor,
    pub(super) specular_rim_color: RgbaColor,
    pub(super) is_dark: bool,
    pub(super) spring_control: SpringSpec,
}

impl FeedbackThemeSnapshot {
    #[cfg(test)]
    pub(super) const fn from_preset(preset: &DesignPreset) -> Self {
        Self::from_resolved(preset, preset)
    }

    const fn from_resolved(global: &DesignPreset, scoped: &DesignPreset) -> Self {
        Self {
            feedback: global.feedback,
            primary: scoped.style.colors.primary,
            outline: scoped.style.colors.outline,
            on_surface: scoped.style.colors.on_surface,
            specular_rim_color: scoped.style.specular_rim_color,
            is_dark: scoped.style.mode.is_dark(),
            spring_control: scoped.motion.spring_control,
        }
    }

    pub(super) fn resolve(
        global: &DesignPreset,
        global_backdrop: BackdropCapability,
        scope: Option<&NorelScope>,
    ) -> Self {
        let scoped = resolve_scoped_design(global, global_backdrop, scope);
        Self::from_resolved(global, scoped.preset())
    }
}

pub(super) fn prepare_press_feedback<R>(
    press_feedback: bool,
    id: &ElementId,
    load_theme: impl FnOnce() -> R,
) -> Option<(SharedString, R)> {
    press_feedback.then(|| (SharedString::from(format!("norel-fb-{id:?}")), load_theme()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ResolvedPressColors {
    pub(super) outline: Hsla,
    pub(super) effect_tint: Hsla,
    pub(super) hover_bg: Hsla,
    pub(super) pressed_bg: Hsla,
    pub(super) spotlight_glow: Hsla,
    pub(super) detent_shadow: Hsla,
}

pub(super) fn resolve_press_colors(
    theme: &FeedbackThemeSnapshot,
    scope: Option<&NorelScope>,
    ripple_color: Option<Hsla>,
    spotlight_color: Option<Hsla>,
) -> ResolvedPressColors {
    let fb = &theme.feedback;
    let accent_rgb = scope
        .and_then(|s| s.accent_override)
        .unwrap_or(theme.primary);
    let (accent, outline) = (rgba_to_hsla(accent_rgb), rgba_to_hsla(theme.outline));
    let state_tint = ripple_color.unwrap_or_else(|| {
        if fb.use_state_layer_tint {
            accent
        } else {
            rgba_to_hsla(theme.on_surface)
        }
    });
    let effect_tint = ripple_color.unwrap_or(accent);
    let spotlight_rgb = if theme.is_dark {
        accent_rgb.blend(theme.specular_rim_color, 0.72)
    } else {
        accent_rgb
    };
    let spotlight_glow = spotlight_color.unwrap_or_else(|| rgba_to_hsla(spotlight_rgb));
    let detent_alpha = if theme.is_dark { 0.45 } else { 0.22 };
    let detent_shadow = color_with_alpha(RgbaColor::from_hex(0x0A_0B_0E), detent_alpha);
    ResolvedPressColors {
        outline,
        effect_tint,
        hover_bg: state_tint.alpha(fb.hover_opacity),
        pressed_bg: state_tint.alpha(fb.pressed_opacity),
        spotlight_glow,
        detent_shadow,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FeedbackGeometry {
    #[cfg(test)]
    pub(super) outer_corners: Option<Corners<Pixels>>,
    pub(super) inner_corners: Option<Corners<Pixels>>,
    pub(super) inner_radii: CornerRadii,
    pub(super) has_resting_border: bool,
}

#[derive(Clone, Copy)]
pub(super) struct EffectSpec {
    pub(super) sig: InteractionSignature,
    pub(super) colors: ResolvedPressColors,
    pub(super) geom: FeedbackGeometry,
}

fn abs_px(v: Option<AbsoluteLength>, rem: Pixels) -> f32 {
    v.map_or(0.0, |len| f32::from(len.to_pixels(rem)).max(0.0))
}

pub(super) fn extract_style_corner_radii(
    style: &StyleRefinement,
    rem: Pixels,
) -> Option<Corners<Pixels>> {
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

pub(super) fn resolve_outer_corners(
    explicit: Option<Corners<Pixels>>,
    style: &StyleRefinement,
    scope: Option<&NorelScope>,
    rem: Pixels,
) -> Option<Corners<Pixels>> {
    explicit
        .or_else(|| extract_style_corner_radii(style, rem))
        .or_else(|| {
            scope
                .and_then(|s| s.radius_override)
                .map(|r| Corners::all(px(r)))
        })
}

pub(super) fn resolve_feedback_geometry_from_outer(
    outer_corners: Option<Corners<Pixels>>,
    style: &StyleRefinement,
    rem: Pixels,
) -> FeedbackGeometry {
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
        #[cfg(test)]
        outer_corners,
        inner_corners,
        inner_radii,
        has_resting_border: t.max(r).max(bt).max(l) > 0.0,
    }
}

#[cfg(test)]
pub(super) fn resolve_feedback_geometry(
    explicit: Option<Corners<Pixels>>,
    style: &StyleRefinement,
    scope: Option<&NorelScope>,
    rem: Pixels,
) -> FeedbackGeometry {
    let outer = resolve_outer_corners(explicit, style, scope, rem);
    resolve_feedback_geometry_from_outer(outer, style, rem)
}

pub(super) fn attach_signature_effect(
    root: &mut gpui_kit::Stateful<gpui_kit::Div>,
    id: &ElementId,
    grp: SharedString,
    theme: &FeedbackThemeSnapshot,
    spec: EffectSpec,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    use InteractionSignature as S;
    let (fb, is_dark) = (&theme.feedback, theme.is_dark);
    let (corners, radii) = (spec.geom.inner_corners, spec.geom.inner_radii);
    match spec.sig {
        S::MechanicalCrisp | S::HardOffsetPress => None,
        S::PhysicalDetent => {
            let shadow = spec.colors.detent_shadow;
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
            let sp = theme.spring_control;
            Some(attach_elastic_ripple(
                root,
                id,
                spec.colors.effect_tint,
                fb,
                sp,
                corners,
                radii,
                window,
                cx,
            ))
        }
        S::InkCrossFade => Some(attach_ink_crossfade(
            root,
            id,
            spec.colors.effect_tint,
            radii,
            window,
            cx,
        )),
        S::SpecularSpotlight => {
            let def_a = if is_dark { 0.18 } else { 0.24 };
            let alpha = if fb.spotlight_alpha > 0.01 {
                fb.spotlight_alpha.clamp(0.0, 0.45)
            } else {
                def_a
            };
            let rad = fb.spotlight_radius_px.max(48.0);
            Some(attach_spotlight(
                root,
                id,
                spec.colors.spotlight_glow,
                rad,
                alpha,
                radii,
                window,
                cx,
            ))
        }
    }
}
