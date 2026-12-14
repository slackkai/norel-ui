//! Honest local [`NorelScope`] resolution and [`NorelScopeBox`] subtree host.

#[path = "scope_palette.rs"]
mod scope_palette;

use std::borrow::Cow;

use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, Refineable as _, RenderOnce, SharedString,
    StyleRefinement, Styled, Window,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::{BorderStyle, NorelScope, SurfaceLevel};

use crate::surface::paint_surface_container;
use crate::surface_style::{SurfaceRequest, SurfaceVisual, resolve_surface_visual};
use crate::theme_bridge::{
    norel_mono_font, norel_sans_font, norel_serif_font, rgba_to_hsla, with_active_design_state,
};

/// Borrow-first resolved scope view over the active global [`DesignPreset`] and
/// [`BackdropCapability`].
///
/// Borrows the global preset directly when `scope` is absent or does not mutate preset-level
/// tokens, and otherwise materializes a single scoped [`DesignPreset`] copy with divergence-aware
/// backdrop fallback computed once for the render pass.
#[derive(Debug)]
pub(crate) struct ScopedDesign<'a> {
    preset: Cow<'a, DesignPreset>,
    backdrop: BackdropCapability,
}

impl<'a> ScopedDesign<'a> {
    #[must_use]
    pub(crate) fn preset(&self) -> &DesignPreset {
        self.preset.as_ref()
    }

    #[must_use]
    pub(crate) const fn backdrop(&self) -> BackdropCapability {
        self.backdrop
    }

    #[must_use]
    pub(crate) fn surface_bg(&self, level: SurfaceLevel) -> RgbaColor {
        self.preset
            .style
            .surface_bg_for_backdrop(level, self.backdrop.is_translucent())
    }

    #[must_use]
    pub(crate) fn into_owned(self) -> DesignPreset {
        self.preset.into_owned()
    }

    #[cfg(test)]
    pub(crate) const fn is_borrowed(&self) -> bool {
        matches!(self.preset, Cow::Borrowed(_))
    }
}

/// Runs `f` against a borrow-first [`ScopedDesign`] resolved from a single global state read.
pub(crate) fn with_scoped_preset<R>(
    scope: Option<&NorelScope>,
    cx: &App,
    f: impl FnOnce(ScopedDesign<'_>) -> R,
) -> R {
    with_active_design_state(cx, |global, global_backdrop| {
        f(resolve_scoped_design(global, global_backdrop, scope))
    })
}

/// Resolves `scope` onto `global` without cloning [`DesignPreset`] unless `scope` mutates
/// preset-level tokens, while honoring color/mode divergence opaque-backdrop fallback.
#[must_use]
pub(crate) fn resolve_scoped_design<'a>(
    global: &'a DesignPreset,
    global_backdrop: BackdropCapability,
    scope: Option<&NorelScope>,
) -> ScopedDesign<'a> {
    match scope {
        Some(sc) if scope_affects_preset(sc) => {
            let applied = scope_palette::apply_scope_with_cached_palette(sc, global);
            let backdrop = resolve_scoped_backdrop(&applied, global, Some(sc), global_backdrop);
            ScopedDesign {
                preset: Cow::Owned(applied),
                backdrop,
            }
        }
        _ => ScopedDesign {
            preset: Cow::Borrowed(global),
            backdrop: global_backdrop,
        },
    }
}

/// Resolves the effective [`DesignPreset`] for a component carrying an optional [`NorelScope`].
#[must_use]
pub fn resolve_scoped_preset(scope: Option<&NorelScope>, cx: &App) -> DesignPreset {
    with_scoped_preset(scope, cx, |resolved| resolved.into_owned())
}

/// Resolves surface bg honoring local mode/color overrides (forces opaque on divergence).
#[must_use]
pub fn scoped_surface_bg(
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    level: SurfaceLevel,
    cx: &App,
) -> RgbaColor {
    with_active_design_state(cx, |global, backdrop| {
        resolve_scoped_bg((preset, global), scope, level, backdrop)
    })
}

/// Resolves the effective UI font for `preset` (`mono` when `use_mono_ui`, else `sans`).
#[must_use]
pub fn scoped_ui_font(preset: &DesignPreset, cx: &App) -> SharedString {
    if preset.style.use_mono_ui {
        norel_mono_font(cx)
    } else {
        norel_sans_font(cx)
    }
}

/// Resolves heading font honoring `use_serif_headings` and `use_mono_ui`.
#[must_use]
pub fn scoped_heading_font(preset: &DesignPreset, cx: &App) -> SharedString {
    if preset.style.use_serif_headings {
        norel_serif_font(cx)
    } else {
        scoped_ui_font(preset, cx)
    }
}

pub(crate) fn scoped_backdrop(
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    cx: &App,
) -> BackdropCapability {
    with_active_design_state(cx, |global, backdrop| {
        resolve_scoped_backdrop(preset, global, scope, backdrop)
    })
}

/// Strips inherited card `show_border` from full-preset scopes (`colors.is_some()`).
pub(crate) const fn control_scope(scope: Option<NorelScope>) -> Option<NorelScope> {
    match scope {
        Some(mut sc) if sc.colors.is_some() => {
            sc.show_border = None;
            Some(sc)
        }
        other => other,
    }
}

const fn scope_affects_preset(scope: &NorelScope) -> bool {
    let NorelScope {
        surface_policy,
        surface_level: _,
        density,
        radius_override: _,
        show_border,
        accent_override: _,
        ripple_enabled,
        elastic_switch_thumb,
        card_style,
        switch_style,
        interaction_signature,
        button_style,
        input_style,
        nav_style,
        border_style,
        card_shadow,
        overlay_shadow,
        use_serif_headings,
        use_mono_ui,
        mode_override,
        colors,
    } = scope;

    surface_policy.is_some()
        || density.is_some()
        || show_border.is_some()
        || ripple_enabled.is_some()
        || elastic_switch_thumb.is_some()
        || card_style.is_some()
        || switch_style.is_some()
        || interaction_signature.is_some()
        || button_style.is_some()
        || input_style.is_some()
        || nav_style.is_some()
        || border_style.is_some()
        || card_shadow.is_some()
        || overlay_shadow.is_some()
        || use_serif_headings.is_some()
        || use_mono_ui.is_some()
        || mode_override.is_some()
        || colors.is_some()
}

fn scope_diverges(p: &DesignPreset, g: &DesignPreset, s: Option<&NorelScope>) -> bool {
    s.is_some_and(|sc| {
        sc.mode_override.is_some_and(|m| m != g.style.mode)
            || sc.colors.is_some_and(|c| c != g.style.colors)
    }) || p.style.mode != g.style.mode
        || p.style.colors != g.style.colors
}

fn resolve_scoped_backdrop(
    preset: &DesignPreset,
    global: &DesignPreset,
    scope: Option<&NorelScope>,
    global_backdrop: BackdropCapability,
) -> BackdropCapability {
    if scope_diverges(preset, global, scope) {
        BackdropCapability::Opaque
    } else {
        global_backdrop
    }
}

fn resolve_scoped_bg(
    (p, g): (&DesignPreset, &DesignPreset),
    s: Option<&NorelScope>,
    lvl: SurfaceLevel,
    bd: BackdropCapability,
) -> RgbaColor {
    if scope_diverges(p, g, s) {
        let c = s.and_then(|sc| sc.colors).unwrap_or(p.style.colors);
        return c.surfaces.at(lvl).with_alpha(255);
    }
    p.style.surface_bg_for_backdrop(lvl, bd.is_translucent())
}

/// Scoped subtree host painting its own canvas/card colors & border in the target language and
/// vending the resolved [`NorelScope`] to child builders.
#[derive(IntoElement)]
pub struct NorelScopeBox {
    scope: NorelScope,
    level: SurfaceLevel,
    framed: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelScopeBox {
    #[must_use]
    pub fn new(scope: NorelScope) -> Self {
        Self {
            scope,
            level: SurfaceLevel::Canvas,
            framed: true,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
    #[must_use]
    pub fn from_preset(preset: &DesignPreset) -> Self {
        Self::new(NorelScope::from_preset(preset))
    }
    #[must_use]
    pub fn level(mut self, level: SurfaceLevel) -> Self {
        self.level = level;
        self
    }
    #[must_use]
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }
    #[must_use]
    pub fn child_with_scope<E: IntoElement>(mut self, build: impl FnOnce(NorelScope) -> E) -> Self {
        self.children.push(build(self.scope).into_any_element());
        self
    }
}

impl ParentElement for NorelScopeBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelScopeBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn scope_box_visual(
    p: &DesignPreset,
    bg: RgbaColor,
    mut sc: NorelScope,
    lvl: SurfaceLevel,
    framed: bool,
    bd: BackdropCapability,
) -> SurfaceVisual {
    if !framed {
        (sc.show_border, sc.card_style, sc.border_style) = (Some(false), None, None);
    }
    let req = SurfaceRequest::scoped_box(lvl, framed, sc, bd);
    let mut v = resolve_surface_visual(&p.style, &p.feedback, req);
    let bold = framed && p.style.border_style == BorderStyle::BoldInk;
    v.bg = if bold { bg.with_alpha(255) } else { bg };
    v
}

fn scope_box_font_override(
    p: &DesignPreset,
    s: &NorelScope,
    resolve_ui: impl FnOnce(&DesignPreset) -> SharedString,
) -> Option<SharedString> {
    s.use_mono_ui.map(|_| resolve_ui(p))
}

impl RenderOnce for NorelScopeBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let level = self.scope.surface_level.unwrap_or(self.level);
        let (visual, fg, font_override) = with_scoped_preset(Some(&self.scope), cx, |resolved| {
            let preset = resolved.preset();
            let bg = resolved.surface_bg(level);
            let bd = resolved.backdrop();
            let visual = scope_box_visual(preset, bg, self.scope, level, self.framed, bd);
            let fg = rgba_to_hsla(preset.style.colors.on_surface);
            let font_override =
                scope_box_font_override(preset, &self.scope, |p| scoped_ui_font(p, cx));
            (visual, fg, font_override)
        });
        let mut style = StyleRefinement::default();
        if let Some(f) = font_override {
            style = style.font_family(f);
        }
        style.refine(&self.style);
        paint_surface_container(visual, fg, false, style, self.children)
    }
}

#[cfg(test)]
#[path = "scope_tests.rs"]
mod tests;
