//! Six-language callout banner ([`NorelCallout`]) built over [`NorelSurface`] with a `3px`
//! semantic left accent bar, icon emblem, optional action slot, and dismissible close control.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    div, prelude::FluentBuilder as _, px, relative,
};
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfaceLevel, SurfacePolicy};

use crate::button::NorelButton;
use crate::scope::{resolve_scoped_preset, scoped_heading_font};
use crate::surface::NorelSurface;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

type CalloutCloseHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Semantic tone for [`NorelCallout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelCalloutTone {
    /// Informational accent callout.
    #[default]
    Info,
    /// Positive / completed callout.
    Success,
    /// Cautionary / advisory callout.
    Warning,
    /// Critical / destructive callout.
    Danger,
    /// Quiet neutral callout.
    Neutral,
}

impl NorelCalloutTone {
    /// All five callout tones in canonical order.
    pub const ALL: [Self; 5] = [
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Neutral,
    ];

    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Success => "Success",
            Self::Warning => "Warning",
            Self::Danger => "Danger",
            Self::Neutral => "Neutral",
        }
    }

    /// Default leading icon associated with this semantic tone.
    #[must_use]
    pub const fn default_icon(self) -> IconName {
        match self {
            Self::Info => IconName::Info,
            Self::Success => IconName::CircleCheck,
            Self::Warning => IconName::TriangleAlert,
            Self::Danger => IconName::CircleX,
            Self::Neutral => IconName::Bell,
        }
    }
}

/// Inline status banner built over `NorelSurface::new(SurfaceLevel::Default).card()` that morphs
/// automatically across all six [`CardStyle`] paradigms with a `3px` semantic left bar.
#[derive(IntoElement)]
pub struct NorelCallout {
    id: ElementId,
    tone: NorelCalloutTone,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    action: Option<AnyElement>,
    on_close: Option<CalloutCloseHandler>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelCallout {
    /// Creates an informational callout keyed by `id` with headline `title`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            tone: NorelCalloutTone::default(),
            title: title.into(),
            description: None,
            icon: None,
            action: None,
            on_close: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Creates a [`NorelCalloutTone::Info`] callout.
    #[must_use]
    pub fn info(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title).tone(NorelCalloutTone::Info)
    }

    /// Creates a [`NorelCalloutTone::Success`] callout.
    #[must_use]
    pub fn success(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title).tone(NorelCalloutTone::Success)
    }

    /// Creates a [`NorelCalloutTone::Warning`] callout.
    #[must_use]
    pub fn warning(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title).tone(NorelCalloutTone::Warning)
    }

    /// Creates a [`NorelCalloutTone::Danger`] callout.
    #[must_use]
    pub fn danger(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title).tone(NorelCalloutTone::Danger)
    }

    /// Creates a [`NorelCalloutTone::Neutral`] callout.
    #[must_use]
    pub fn neutral(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title).tone(NorelCalloutTone::Neutral)
    }

    /// Sets the semantic [`NorelCalloutTone`].
    #[must_use]
    pub fn tone(mut self, tone: NorelCalloutTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets supporting body copy rendered beneath the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Overrides the default tone icon.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches an optional action element (e.g., [`NorelButton`]) below the copy.
    #[must_use]
    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.action = Some(element.into_any_element());
        self
    }

    /// Renders a trailing dismiss button invoking `handler` on click.
    #[must_use]
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Applies an explicit local [`NorelScope`] override forwarded to [`NorelSurface`].
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Styled for NorelCallout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct CalloutChrome {
    accent: Hsla,
    emblem_bg: Hsla,
    emblem_radius: f32,
    bar_radius: f32,
    is_swiss: bool,
}

impl CalloutChrome {
    fn resolve(tone: NorelCalloutTone, style: &StyleSpec, scope: Option<&NorelScope>) -> Self {
        let card_style = scope
            .and_then(|sc| {
                sc.card_style.or_else(|| {
                    sc.surface_policy.map(|p| match p {
                        SurfacePolicy::Hairline => CardStyle::HairlineBox,
                        SurfacePolicy::TonalElevation => CardStyle::BorderlessTonal,
                        SurfacePolicy::TranslucentBackdrop => CardStyle::SpecularGlass,
                    })
                })
            })
            .unwrap_or(style.card_style);
        let c = &style.colors;
        let accent_rgb = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
        let (accent, container) = match tone {
            NorelCalloutTone::Info => (rgba_to_hsla(accent_rgb), c.primary_container),
            NorelCalloutTone::Success => (rgba_to_hsla(c.success), c.success_container),
            NorelCalloutTone::Warning => (rgba_to_hsla(c.warning), c.warning_container),
            NorelCalloutTone::Danger => (rgba_to_hsla(c.danger), c.danger_container),
            NorelCalloutTone::Neutral => {
                (rgba_to_hsla(c.outline), c.surfaces.surface_container_high)
            }
        };
        let is_swiss = card_style == CardStyle::HardOffsetCard;
        Self {
            accent,
            emblem_bg: color_with_alpha(container, 0.78),
            emblem_radius: match card_style {
                CardStyle::HardOffsetCard => 0.0,
                CardStyle::BorderlessTonal => style.radius.pill,
                _ => style.radius.sm.max(4.0),
            },
            bar_radius: if is_swiss { 0.0 } else { 2.0 },
            is_swiss,
        }
    }
}

impl RenderOnce for NorelCallout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let style = &preset.style;
        let heading_font = scoped_heading_font(&preset, cx);
        let chrome = CalloutChrome::resolve(self.tone, style, self.scope.as_ref());
        let icon = self.icon.unwrap_or_else(|| self.tone.default_icon());
        let close_el = self.on_close.map(|handler| {
            NorelButton::new((self.id.clone(), "callout-close"))
                .ghost()
                .xsmall()
                .icon(IconName::Close)
                .when_some(self.scope, |btn, sc| btn.scope(sc))
                .on_click(move |ev, win, cx| handler(ev, win, cx))
                .into_any_element()
        });
        let text_col = render_callout_text(
            self.title,
            self.description,
            self.action,
            chrome.is_swiss,
            style,
            heading_font,
        );
        let body = h_flex()
            .id(self.id)
            .w_full()
            .min_w(px(0.0))
            .items_stretch()
            .gap(px(12.0))
            .child(
                div()
                    .w(px(3.0))
                    .flex_shrink_0()
                    .self_stretch()
                    .rounded(px(chrome.bar_radius))
                    .bg(chrome.accent),
            )
            .child(render_callout_content(
                icon, &chrome, style, text_col, close_el,
            ));

        let mut surface = NorelSurface::new(SurfaceLevel::Default)
            .card()
            .w_full()
            .min_w(px(0.0))
            .p(px(12.0));
        if let Some(sc) = self.scope {
            surface = surface.scope(sc);
        }
        surface.style().refine(&self.style);
        surface.child(body)
    }
}

fn render_callout_text(
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    is_swiss: bool,
    style: &StyleSpec,
    heading_font: SharedString,
) -> AnyElement {
    let c = &style.colors;
    let w = if is_swiss {
        FontWeight::BOLD
    } else {
        FontWeight::SEMIBOLD
    };
    v_flex()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(4.0))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .when(style.use_serif_headings, |d| d.font_family(heading_font))
                .text_size(px(style.typography.body_px))
                .font_weight(w)
                .text_color(rgba_to_hsla(c.on_surface))
                .child(title),
        )
        .when_some(description, |d, desc| {
            d.child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .text_size(px(style.typography.caption_px.max(12.0)))
                    .line_height(relative(style.typography.body_line_height))
                    .text_color(rgba_to_hsla(c.on_surface_muted))
                    .child(desc),
            )
        })
        .when_some(action, |d, el| {
            d.child(h_flex().mt(px(4.0)).flex_wrap().gap(px(8.0)).child(el))
        })
        .into_any_element()
}

fn render_callout_content(
    icon: IconName,
    chrome: &CalloutChrome,
    style: &StyleSpec,
    text_col: AnyElement,
    close_el: Option<AnyElement>,
) -> AnyElement {
    h_flex()
        .flex_1()
        .min_w(px(0.0))
        .items_start()
        .gap(px(10.0))
        .child(
            h_flex()
                .justify_center()
                .flex_shrink_0()
                .w(px(24.0))
                .h(px(24.0))
                .rounded(px(chrome.emblem_radius))
                .bg(chrome.emblem_bg)
                .when(chrome.is_swiss, |d| {
                    d.border_1()
                        .border_color(rgba_to_hsla(style.colors.outline))
                })
                .child(Icon::new(icon).size(px(14.0)).text_color(chrome.accent)),
        )
        .child(text_col)
        .when_some(close_el, |d, btn| d.child(btn))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callout_tones_and_builders_match_contract() {
        assert_eq!(NorelCalloutTone::ALL.len(), 5);
        for tone in NorelCalloutTone::ALL {
            assert!(!tone.label().is_empty());
        }
        assert!(matches!(
            NorelCalloutTone::Info.default_icon(),
            IconName::Info
        ));
        assert!(matches!(
            NorelCalloutTone::Success.default_icon(),
            IconName::CircleCheck
        ));
        assert!(matches!(
            NorelCalloutTone::Warning.default_icon(),
            IconName::TriangleAlert
        ));
        assert!(matches!(
            NorelCalloutTone::Danger.default_icon(),
            IconName::CircleX
        ));
        assert!(matches!(
            NorelCalloutTone::Neutral.default_icon(),
            IconName::Bell
        ));

        let pairs = [
            (
                NorelCallout::info("c1", "Info").tone,
                NorelCalloutTone::Info,
            ),
            (
                NorelCallout::success("c2", "Done").tone,
                NorelCalloutTone::Success,
            ),
            (
                NorelCallout::warning("c3", "Warn").tone,
                NorelCalloutTone::Warning,
            ),
            (
                NorelCallout::danger("c4", "Err").tone,
                NorelCalloutTone::Danger,
            ),
            (
                NorelCallout::neutral("c5", "Note").tone,
                NorelCalloutTone::Neutral,
            ),
        ];
        for (actual, expected) in pairs {
            assert_eq!(actual, expected);
        }

        let custom = NorelCallout::new("c6", "Update Ready")
            .description("Restart to apply design tokens.")
            .icon(IconName::Bell)
            .scope(NorelScope::new().with_border(true));
        assert_eq!(
            custom.description.as_deref(),
            Some("Restart to apply design tokens.")
        );
        assert!(custom.icon.is_some());
        assert_eq!(custom.scope.and_then(|s| s.show_border), Some(true));
    }
}
