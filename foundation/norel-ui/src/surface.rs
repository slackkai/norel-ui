//! Surface elevation container enforcing all six Norel [`CardStyle`] paradigms:
//! `HairlineBox` (Precision), `BorderlessTonal` (Tonal), unboxed `EditorialRule` (Paper),
//! `SpecularGlass` (Atmosphere), `BeveledChassis` (Tactile), and `HardOffsetCard` (Swiss).

use gpui_kit::{
    AnyElement, App, Div, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    Refineable as _, RenderOnce, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::spec::{CardStyle, NorelScope, SurfaceLevel};

use crate::scope::{resolve_scoped_preset, scoped_backdrop};
use crate::surface_style::{BorderKind, SurfaceRequest, SurfaceVisual, resolve_surface_visual};
use crate::theme_bridge::rgba_to_hsla;

/// Semantic surface container honoring Norel's 4-tier override priority:
/// `Global DesignPreset -> Local NorelScope -> Component Defaults -> Instance Styled`.
#[derive(IntoElement)]
pub struct NorelSurface {
    level: SurfaceLevel,
    is_card: bool,
    interactive: bool,
    card_style_override: Option<CardStyle>,
    specular_rim: Option<bool>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl NorelSurface {
    /// Creates a new surface positioned at `level` on the 5-level surface ladder.
    #[must_use]
    pub fn new(level: SurfaceLevel) -> Self {
        Self {
            level,
            is_card: false,
            interactive: false,
            card_style_override: None,
            specular_rim: None,
            scope: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Convenience constructor for a standard card container (`SurfaceLevel::Default` + `.card()`).
    #[must_use]
    pub fn panel() -> Self {
        Self::new(SurfaceLevel::Default).card()
    }

    /// Marks this surface as a card: uses `radius.card`, promotes [`SurfaceLevel::Canvas`] to
    /// [`SurfaceLevel::Default`], and applies preset [`CardStyle`] border, shadow, bevel, and rim rules.
    #[must_use]
    pub fn card(mut self) -> Self {
        self.is_card = true;
        if self.level == SurfaceLevel::Canvas {
            self.level = SurfaceLevel::Default;
        }
        self
    }

    /// Overrides the active [`CardStyle`] for this surface (`instance -> scope -> policy -> preset`).
    #[must_use]
    pub fn card_style(mut self, style: CardStyle) -> Self {
        self.card_style_override = Some(style);
        self.card()
    }

    /// Explicitly enables or suppresses the curved `1px` top specular rim highlight.
    #[must_use]
    pub fn specular_rim(mut self, enabled: bool) -> Self {
        self.specular_rim = Some(enabled);
        self
    }

    /// Applies an explicit local [`NorelScope`] override for policy, card style, level, radius,
    /// border, or accent tint.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Enables interactive pointer cursor and preset hover state-layer feedback.
    #[must_use]
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }
}

impl ParentElement for NorelSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for NorelSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let backdrop = scoped_backdrop(&preset, self.scope.as_ref(), cx);
        let visual = resolve_surface_visual(
            &preset.style,
            &preset.feedback,
            SurfaceRequest {
                level: self.level,
                is_card: self.is_card,
                card_style_override: self.card_style_override,
                specular_rim_override: self.specular_rim,
                scope: self.scope.unwrap_or_default(),
                backdrop,
            },
        );
        paint_surface_container(
            visual,
            rgba_to_hsla(preset.style.colors.on_surface),
            self.interactive,
            self.style,
            self.children,
        )
    }
}

pub(crate) fn paint_surface_container(
    visual: SurfaceVisual,
    fg: Hsla,
    interactive: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
) -> Div {
    let has_overlay = visual.specular_rim_color.is_some() || visual.bottom_bevel_color.is_some();
    let inner_r = match visual.border_kind {
        BorderKind::Full1 => (visual.radius - 1.0).max(0.0),
        BorderKind::Full2 => (visual.radius - 2.0).max(0.0),
        BorderKind::None | BorderKind::TopBottomOnly => visual.radius,
    };
    let mut container = div()
        .when(has_overlay, |this| this.relative())
        .bg(rgba_to_hsla(visual.bg))
        .text_color(fg)
        .rounded(px(visual.radius))
        .when(visual.border_kind == BorderKind::Full1, |this| {
            this.border_1().border_color(visual.border_color)
        })
        .when(visual.border_kind == BorderKind::Full2, |this| {
            this.border_2().border_color(visual.border_color)
        })
        .when(visual.border_kind == BorderKind::TopBottomOnly, |this| {
            this.border_t_1()
                .border_b_1()
                .border_color(visual.border_color)
        })
        .when(!visual.shadows.is_empty(), |this| {
            this.shadow(visual.shadows)
        })
        .when(interactive, |this| {
            this.cursor_pointer()
                .hover(move |s| s.bg(rgba_to_hsla(visual.hover_bg)))
        });
    container.style().refine(&style);
    container
        .children(children)
        .when_some(visual.specular_rim_color, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(inner_r))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .when_some(visual.bottom_bevel_color, |this, bevel| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(inner_r))
                    .border_b_2()
                    .border_color(bevel),
            )
        })
}
