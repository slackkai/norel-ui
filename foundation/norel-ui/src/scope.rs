//! Honest local [`NorelScope`] resolution and [`NorelScopeBox`] subtree host.

use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::{BorderStyle, NorelScope, SurfaceLevel};

use crate::surface::paint_surface_container;
use crate::surface_style::{SurfaceRequest, SurfaceVisual, resolve_surface_visual};
use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, norel_serif_font, norel_ui_font, rgba_to_hsla,
};

/// Resolves the effective [`DesignPreset`] for a component carrying an optional [`NorelScope`].
#[must_use]
pub fn resolve_scoped_preset(scope: Option<&NorelScope>, cx: &App) -> DesignPreset {
    let base = active_design_preset(cx);
    match scope {
        Some(s) if !s.is_empty() => s.apply_to_preset(&base),
        _ => base,
    }
}

/// Resolves surface bg honoring local mode/color overrides (forces opaque on divergence).
#[must_use]
pub fn scoped_surface_bg(
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    level: SurfaceLevel,
    cx: &App,
) -> RgbaColor {
    let g = active_design_preset(cx);
    resolve_scoped_bg((preset, &g), scope, level, active_backdrop_status(cx).0)
}

/// Resolves heading font honoring `preset.style.use_serif_headings`.
#[must_use]
pub fn scoped_heading_font(preset: &DesignPreset, cx: &App) -> SharedString {
    if preset.style.use_serif_headings {
        norel_serif_font(cx)
    } else {
        norel_ui_font(cx)
    }
}

pub(crate) fn scoped_backdrop(
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    cx: &App,
) -> BackdropCapability {
    if scope_diverges(preset, &active_design_preset(cx), scope) {
        BackdropCapability::Opaque
    } else {
        active_backdrop_status(cx).0
    }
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

fn scope_diverges(p: &DesignPreset, g: &DesignPreset, s: Option<&NorelScope>) -> bool {
    s.is_some_and(|sc| {
        sc.mode_override.is_some_and(|m| m != g.style.mode)
            || sc.colors.is_some_and(|c| c != g.style.colors)
    }) || p.style.mode != g.style.mode
        || p.style.colors != g.style.colors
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

impl RenderOnce for NorelScopeBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(Some(&self.scope), cx);
        let level = self.scope.surface_level.unwrap_or(self.level);
        let bg = scoped_surface_bg(&preset, Some(&self.scope), level, cx);
        let bd = scoped_backdrop(&preset, Some(&self.scope), cx);
        let visual = scope_box_visual(&preset, bg, self.scope, level, self.framed, bd);
        let fg = rgba_to_hsla(preset.style.colors.on_surface);
        paint_surface_container(visual, fg, false, self.style, self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface_style::BorderKind;
    use gpui_kit::{div, point, px};
    use norel_design::{pal::PlatformCapabilities, preset::SeedColor, spec::ThemeMode as M};

    #[test]
    fn scope_box_honors_border_styles_and_cross_mode_opacity() {
        let w = PlatformCapabilities::windows_runtime(26_100, false, true);
        let (c, op) = (SurfaceLevel::Canvas, BackdropCapability::Opaque);
        let mica = BackdropCapability::Mica;
        let atmo = DesignPreset::atmosphere(M::Dark, w);
        let paper = DesignPreset::paper(M::Light);
        let tac = DesignPreset::tactile(M::Dark);
        let swiss = DesignPreset::swiss(M::Light);
        let tonal = DesignPreset::tonal(M::Dark, SeedColor::Indigo);
        let prec = DesignPreset::precision(M::Dark);
        let tsc = NorelScope::from_preset(&tac);
        let tbg = resolve_scoped_bg((&tsc.apply_to_preset(&atmo), &atmo), Some(&tsc), c, mica);
        assert!(tbg.a == 255 && tbg == tac.style.colors.surfaces.surface);
        assert!(resolve_scoped_bg((&atmo, &atmo), None, c, mica).a < 255);
        let vis = |p: &DesignPreset, f| {
            let s = NorelScope::from_preset(p);
            let e = s.apply_to_preset(&paper);
            let bg = resolve_scoped_bg((&e, &paper), Some(&s), c, op);
            scope_box_visual(&e, bg, s, c, f, op)
        };
        let (vs, vt, vp) = (vis(&swiss, true), vis(&tac, true), vis(&paper, true));
        let (vpr, vto, vu) = (vis(&prec, true), vis(&tonal, true), vis(&swiss, false));
        assert!(vs.border_kind == BorderKind::Full2 && vs.bg.a == 255 && vs.radius == 0.0);
        assert_eq!(vs.shadows[0].offset, point(px(3.0), px(3.0)));
        assert!(vt.border_kind == BorderKind::Full1 && vt.specular_rim_color.is_some());
        assert!(vt.bottom_bevel_color.is_some() && vp.border_kind == BorderKind::TopBottomOnly);
        assert!(vpr.border_kind == BorderKind::Full1 && vto.border_kind == BorderKind::None);
        assert!(vu.border_kind == BorderKind::None && vu.shadows.is_empty());
        let host = NorelScopeBox::from_preset(&tac)
            .level(SurfaceLevel::Default)
            .framed(false)
            .child_with_scope(|s| {
                assert_eq!(s.border_style, Some(BorderStyle::BeveledChassis));
                div()
            });
        assert!(host.level == SurfaceLevel::Default && !host.framed && host.children.len() == 1);
    }
}
