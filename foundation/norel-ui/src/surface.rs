//! Surface elevation container enforcing `Precision` hairline vs `Tonal` 5-level elevation
//! plus explicit local [`NorelScope`] overrides and GPUI [`Styled`] escape hatch.

use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement, Refineable as _,
    RenderOnce, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel, SurfacePolicy};

use crate::theme_bridge::{
    active_design_preset, color_with_alpha, rgba_to_hsla, shadow_box_shadows,
};

/// Semantic surface container honoring Norel's 4-tier override priority:
/// `Global DesignPreset -> Local NorelScope -> Component Defaults -> Instance Styled`.
///
/// For scrollable lists inside rounded cards, prefer structural inset framing (vertical padding
/// plus inset row dividers with transparent row fills) so corners stay crisp over solid,
/// gradient, translucent, or Mica backdrops across all GPUI backends.
#[derive(IntoElement)]
pub struct NorelSurface {
    level: SurfaceLevel,
    is_card: bool,
    interactive: bool,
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
    /// [`SurfaceLevel::Default`], and applies preset card border/shadow rules.
    #[must_use]
    pub fn card(mut self) -> Self {
        self.is_card = true;
        if self.level == SurfaceLevel::Canvas {
            self.level = SurfaceLevel::Default;
        }
        self
    }

    /// Applies an explicit local [`NorelScope`] override for policy, level, radius, border,
    /// or accent tint.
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
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let feedback = &preset.feedback;
        let scope = self.scope.unwrap_or_default();

        let policy = scope.surface_policy.unwrap_or(style.surface_policy);
        let level = scope.surface_level.unwrap_or(self.level);
        let base_bg = style.colors.surfaces.at(level);
        let hover_bg = if feedback.use_state_layer_tint {
            let tint = scope.accent_override.unwrap_or(style.colors.primary);
            base_bg.blend(tint, feedback.hover_opacity)
        } else {
            style.colors.surfaces.at(next_surface_rung(level))
        };

        let radius = scope.radius_override.unwrap_or(if self.is_card {
            style.radius.card
        } else if level == SurfaceLevel::Canvas {
            style.radius.none
        } else {
            style.radius.md
        });

        let default_border = match policy {
            SurfacePolicy::Hairline => self.is_card && style.show_card_border,
            SurfacePolicy::TonalElevation => false,
            SurfacePolicy::TranslucentBackdrop => self.is_card,
        };
        let show_border = scope.show_border.unwrap_or(default_border);
        let border_color = scope
            .accent_override
            .map(|accent| color_with_alpha(accent, 0.55))
            .unwrap_or_else(|| rgba_to_hsla(style.colors.outline_variant));

        let use_shadow = self.is_card
            && matches!(
                policy,
                SurfacePolicy::TonalElevation | SurfacePolicy::TranslucentBackdrop
            )
            && style.card_shadow.is_enabled();
        let shadows = if use_shadow {
            shadow_box_shadows(style.card_shadow, style.mode.is_dark())
        } else {
            Vec::new()
        };

        let mut container = div()
            .bg(rgba_to_hsla(base_bg))
            .text_color(rgba_to_hsla(style.colors.on_surface))
            .rounded(px(radius))
            .when(show_border, |this| {
                this.border_1().border_color(border_color)
            })
            .when(!shadows.is_empty(), |this| this.shadow(shadows))
            .when(self.interactive, |this| {
                this.cursor_pointer()
                    .hover(move |s| s.bg(rgba_to_hsla(hover_bg)))
            });

        container.style().refine(&self.style);
        container.children(self.children)
    }
}

const fn next_surface_rung(level: SurfaceLevel) -> SurfaceLevel {
    match level {
        SurfaceLevel::Canvas => SurfaceLevel::Low,
        SurfaceLevel::Lowest => SurfaceLevel::Low,
        SurfaceLevel::Low => SurfaceLevel::Default,
        SurfaceLevel::Default => SurfaceLevel::High,
        SurfaceLevel::High | SurfaceLevel::Highest => SurfaceLevel::Highest,
    }
}
