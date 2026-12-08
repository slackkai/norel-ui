//! Preset- and scope-aware empty state primitive (`NorelEmptyState`) for empty lists,
//! zero-hit search views, and uninitialized workspace panes.

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, Refineable as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px, relative,
};
use norel_design::spec::{NorelScope, SurfaceLevel, SurfacePolicy};

use crate::surface::NorelSurface;
use crate::theme_bridge::{active_design_preset, color_with_alpha, rgba_to_hsla};

/// Structured empty state responding to all 4 Norel presets and local [`NorelScope`] overrides.
#[derive(IntoElement)]
pub struct NorelEmptyState {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    action: Option<AnyElement>,
    compact: bool,
    framed: bool,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelEmptyState {
    /// Creates an empty state with the given headline `title`.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            action: None,
            compact: false,
            framed: true,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets muted explanatory copy rendered beneath the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an optional leading icon rendered inside a subtle preset-styled emblem.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches an optional primary/secondary call-to-action control below the copy.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Enables tighter padding and typography for popovers, sidebars, or command palettes.
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Wraps content in a subtle framed [`NorelSurface`] card (default `true`).
    #[must_use]
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Applies an optional local [`NorelScope`] override for policy, surface level, radius, or accent.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Styled for NorelEmptyState {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelEmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let spacing = &style.spacing;
        let typography = &style.typography;
        let scope = self.scope.unwrap_or_default();
        let policy = scope.surface_policy.unwrap_or(style.surface_policy);

        let pad_y = if self.compact {
            spacing.lg
        } else {
            spacing.xl + spacing.sm
        };
        let pad_x = if self.compact { spacing.md } else { spacing.lg };
        let gap = if self.compact {
            spacing.xs + 2.0
        } else {
            spacing.sm + 2.0
        };
        let title_px = if self.compact {
            typography.body_px
        } else {
            typography.subheading_px
        };
        let desc_px = typography.caption_px.max(12.0);
        let icon_badge = self
            .icon
            .map(|icon| render_empty_icon(icon, self.compact, policy, scope, style));

        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .w_full()
            .min_w(px(0.0))
            .px(px(pad_x))
            .py(px(pad_y))
            .gap(px(gap))
            .when_some(icon_badge, |this, badge| this.child(badge))
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .text_size(px(title_px))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_to_hsla(colors.on_surface))
                    .child(self.title),
            )
            .when_some(self.description, |this, description| {
                this.child(
                    div()
                        .w_full()
                        .max_w(px(360.0))
                        .min_w(px(0.0))
                        .text_size(px(desc_px))
                        .line_height(relative(typography.body_line_height))
                        .text_color(rgba_to_hsla(colors.on_surface_muted))
                        .child(description),
                )
            })
            .when_some(self.action, |this, action| {
                this.child(
                    div()
                        .mt(px(if self.compact { 4.0 } else { 8.0 }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(action),
                )
            });

        if self.framed {
            let mut surface = NorelSurface::new(SurfaceLevel::Low).card().w_full();
            if let Some(scope) = self.scope {
                surface = surface.scope(scope);
            }
            surface.style().refine(&self.style);
            surface.child(content).into_any_element()
        } else {
            let mut plain = content;
            plain.style().refine(&self.style);
            plain.into_any_element()
        }
    }
}

fn render_empty_icon(
    icon: IconName,
    compact: bool,
    policy: SurfacePolicy,
    scope: NorelScope,
    style: &norel_design::spec::StyleSpec,
) -> impl IntoElement {
    let colors = &style.colors;
    let icon_well_px = if compact { 34.0 } else { 44.0 };
    let icon_px = if compact { 16.0 } else { 20.0 };
    let (icon_bg, icon_fg) = if let Some(accent) = scope.accent_override {
        (color_with_alpha(accent, 0.16), rgba_to_hsla(accent))
    } else if matches!(policy, SurfacePolicy::TonalElevation) {
        (
            rgba_to_hsla(colors.primary_container),
            rgba_to_hsla(colors.on_primary_container),
        )
    } else {
        (
            rgba_to_hsla(colors.surfaces.surface_container_high),
            rgba_to_hsla(colors.on_surface_muted),
        )
    };
    let icon_radius = if matches!(policy, SurfacePolicy::TonalElevation) {
        style.radius.pill
    } else {
        style.radius.md
    };

    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(px(icon_well_px))
        .h(px(icon_well_px))
        .rounded(px(icon_radius))
        .bg(icon_bg)
        .child(Icon::new(icon).size(px(icon_px)).text_color(icon_fg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_builders_preserve_defaults_and_overrides() {
        let default_state = NorelEmptyState::new("No files");
        assert_eq!(default_state.title.as_ref(), "No files");
        assert!(default_state.framed);
        assert!(!default_state.compact);
        assert!(default_state.description.is_none());
        assert!(default_state.icon.is_none());
        assert!(default_state.action.is_none());

        let custom = NorelEmptyState::new("No matches")
            .description("Try clearing the active filter.")
            .icon(IconName::Inbox)
            .compact(true)
            .framed(false)
            .scope(NorelScope::new().with_border(false));
        assert_eq!(
            custom.description.as_deref(),
            Some("Try clearing the active filter.")
        );
        assert!(custom.compact);
        assert!(!custom.framed);
        assert!(custom.icon.is_some());
        assert_eq!(custom.scope.and_then(|s| s.show_border), Some(false));
    }
}
