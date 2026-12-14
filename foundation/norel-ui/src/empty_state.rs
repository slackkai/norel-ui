//! Preset- and scope-aware empty state primitive (`NorelEmptyState`) for empty lists,
//! zero-hit search views, and uninitialized workspace panes.

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px, relative,
};
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfaceLevel, SurfacePolicy};

use crate::scope::with_scoped_preset;
use crate::surface::NorelSurface;
use crate::theme_bridge::{color_with_alpha, norel_serif_font, rgba_to_hsla};

/// Structured empty state responding to the active preset and local [`NorelScope`] overrides.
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

fn non_blank_text(text: SharedString) -> Option<SharedString> {
    (!text.trim().is_empty()).then_some(text)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct EmptyStateVisual {
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    title_px: f32,
    title_max_w: f32,
    title_line_height: f32,
    title_bold: bool,
    desc_px: f32,
    desc_line_height: f32,
    action_mt: f32,
    title_color: Hsla,
    desc_color: Hsla,
    icon_well_px: f32,
    icon_px: f32,
    icon_bg: Hsla,
    icon_fg: Hsla,
    icon_radius: f32,
    use_serif_headings: bool,
}

fn resolve_empty_state_visual(
    style: &StyleSpec,
    compact: bool,
    scope: NorelScope,
) -> EmptyStateVisual {
    let colors = &style.colors;
    let spacing = &style.spacing;
    let typography = &style.typography;
    let policy = style.surface_policy;
    let card_style = style.card_style;
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    let is_tonal_well =
        matches!(policy, SurfacePolicy::TonalElevation) || card_style == CardStyle::BorderlessTonal;

    let (icon_bg, icon_fg) = if let Some(accent) = scope.accent_override {
        (color_with_alpha(accent, 0.16), rgba_to_hsla(accent))
    } else if is_tonal_well {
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
    let icon_radius = if is_swiss {
        0.0
    } else if is_tonal_well {
        style.radius.pill
    } else {
        style.radius.md
    };

    EmptyStateVisual {
        pad_x: if compact { spacing.md } else { spacing.lg },
        pad_y: if compact {
            spacing.lg
        } else {
            spacing.xl + spacing.sm
        },
        gap: if compact {
            spacing.xs + 2.0
        } else {
            spacing.sm + 2.0
        },
        title_px: if compact {
            typography.body_px
        } else {
            typography.subheading_px
        },
        title_max_w: if compact { 320.0 } else { 420.0 },
        title_line_height: typography.heading_line_height,
        title_bold: is_swiss,
        desc_px: typography.caption_px.max(12.0),
        desc_line_height: typography.body_line_height,
        action_mt: if compact { 4.0 } else { 8.0 },
        title_color: rgba_to_hsla(colors.on_surface),
        desc_color: rgba_to_hsla(colors.on_surface_muted),
        icon_well_px: if compact { 34.0 } else { 44.0 },
        icon_px: if compact { 16.0 } else { 20.0 },
        icon_bg,
        icon_fg,
        icon_radius,
        use_serif_headings: style.use_serif_headings,
    }
}

impl RenderOnce for NorelEmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope.unwrap_or_default();
        let visual = with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
            resolve_empty_state_visual(&resolved.preset().style, self.compact, scope)
        });
        let title = non_blank_text(self.title);
        let description = self.description.and_then(non_blank_text);
        let has_preceding = self.icon.is_some() || title.is_some() || description.is_some();
        let icon_badge = self.icon.map(|icon| render_empty_icon(icon, visual));

        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .w_full()
            .min_w(px(0.0))
            .px(px(visual.pad_x))
            .py(px(visual.pad_y))
            .gap(px(visual.gap))
            .when_some(icon_badge, |this, badge| this.child(badge))
            .when_some(title, |this, title| {
                this.child(
                    div()
                        .w_full()
                        .max_w(px(visual.title_max_w))
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .when(visual.use_serif_headings, |d| {
                            d.font_family(norel_serif_font(cx))
                        })
                        .text_size(px(visual.title_px))
                        .line_height(relative(visual.title_line_height))
                        .font_weight(if visual.title_bold {
                            FontWeight::BOLD
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(visual.title_color)
                        .child(title),
                )
            })
            .when_some(description, |this, description| {
                this.child(
                    div()
                        .w_full()
                        .max_w(px(360.0))
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .text_size(px(visual.desc_px))
                        .line_height(relative(visual.desc_line_height))
                        .text_color(visual.desc_color)
                        .child(description),
                )
            })
            .when_some(self.action, |this, action| {
                this.child(
                    div()
                        .when(has_preceding, |d| d.mt(px(visual.action_mt)))
                        .w_full()
                        .min_w(px(0.0))
                        .max_w_full()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap(px(8.0))
                        .child(action),
                )
            });

        if self.framed {
            let mut surface = NorelSurface::new(SurfaceLevel::Low)
                .card()
                .w_full()
                .min_w(px(0.0));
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

fn render_empty_icon(icon: IconName, visual: EmptyStateVisual) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(px(visual.icon_well_px))
        .h(px(visual.icon_well_px))
        .rounded(px(visual.icon_radius))
        .bg(visual.icon_bg)
        .child(
            Icon::new(icon)
                .size(px(visual.icon_px))
                .text_color(visual.icon_fg),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::color::RgbaColor;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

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

    #[test]
    fn empty_state_filters_blank_copy_and_resolves_preset_and_scope_visuals() {
        assert!(non_blank_text(SharedString::from("")).is_none());
        assert!(non_blank_text(SharedString::from("  \n\t ")).is_none());
        assert_eq!(
            non_blank_text(SharedString::from("No matches")).as_deref(),
            Some("No matches")
        );

        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let paper = DesignPreset::paper(ThemeMode::Light);
        let swiss = DesignPreset::swiss(ThemeMode::Light);

        let tonal_vis = resolve_empty_state_visual(&tonal.style, false, NorelScope::new());
        assert_eq!(tonal_vis.icon_radius, tonal.style.radius.pill);
        assert_eq!(tonal_vis.icon_well_px, 44.0);
        assert_eq!(tonal_vis.title_max_w, 420.0);
        assert!(!tonal_vis.title_bold);
        assert!(!tonal_vis.use_serif_headings);

        let compact_swiss = resolve_empty_state_visual(&swiss.style, true, NorelScope::new());
        assert_eq!(compact_swiss.icon_radius, 0.0);
        assert_eq!(compact_swiss.icon_well_px, 34.0);
        assert_eq!(compact_swiss.title_max_w, 320.0);
        assert!(compact_swiss.title_bold);

        let accent = RgbaColor::from_hex(0x0E_A5_E9);
        let scoped_paper = NorelScope::from_preset(&paper).with_accent(accent);
        let scoped_vis = resolve_empty_state_visual(
            &scoped_paper.apply_to_preset(&tonal).style,
            false,
            scoped_paper,
        );
        assert!(scoped_vis.use_serif_headings);
        assert_eq!(
            scoped_vis.title_color,
            rgba_to_hsla(paper.style.colors.on_surface)
        );
        assert_eq!(
            scoped_vis.desc_color,
            rgba_to_hsla(paper.style.colors.on_surface_muted)
        );
        assert_eq!(scoped_vis.icon_fg, rgba_to_hsla(accent));
        assert_eq!(scoped_vis.icon_bg, color_with_alpha(accent, 0.16));
    }
}
