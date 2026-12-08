//! Eight-language hover card wrapping upstream `gpui-component` [`HoverCard`] with chrome
//! identical to [`crate::NorelPopover`] (`overlays_style::paint_popover_surface`), zero
//! `PresetId`, zero `paint_path`, no entrance animation (upstream open/close delays only).
//!
//! Clip fix: upstream wraps the content in `.overflow_hidden()` and refines the card's own
//! [`StyleRefinement`] afterwards, so resetting `overflow` to `Visible` there keeps hard-offset
//! shadows, soft-sculpted layers and glass rims from being cut.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::hover_card::{HoverCard, HoverCardState};
use gpui_kit::{
    Anchor, AnyElement, App, Context, ElementId, IntoElement, Overflow, RenderOnce,
    StyleRefinement, Styled, Window, prelude::FluentBuilder as _,
};
use norel_design::spec::NorelScope;

use crate::overlays_style::{OverlayKind, paint_popover_surface, resolve_overlay_chrome};
use crate::scope::{resolve_scoped_preset, scoped_backdrop};
use crate::theme_bridge::norel_ui_font;

type HoverContentFn = Rc<
    dyn Fn(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> AnyElement + 'static,
>;

/// Eight-language hover-triggered card (`HoverCard::appearance(false)` + Norel popover chrome).
#[derive(IntoElement)]
pub struct NorelHoverCard {
    id: ElementId,
    trigger: Option<AnyElement>,
    anchor: Anchor,
    open_delay: Duration,
    close_delay: Duration,
    content: Option<HoverContentFn>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelHoverCard {
    /// Creates a hover card with a stable [`ElementId`] (`TopCenter`, 600 ms / 300 ms delays).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            anchor: Anchor::TopCenter,
            open_delay: Duration::from_millis(600),
            close_delay: Duration::from_millis(300),
            content: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the hovered trigger element (any GPUI element, e.g. a link-styled label).
    #[must_use]
    pub fn trigger(mut self, el: impl IntoElement) -> Self {
        self.trigger = Some(el.into_any_element());
        self
    }

    /// Sets the anchor corner of the card (default [`Anchor::TopCenter`]).
    #[must_use]
    pub fn anchor(mut self, a: impl Into<Anchor>) -> Self {
        self.anchor = a.into();
        self
    }

    /// Delay before the card opens (default 600 ms).
    #[must_use]
    pub fn open_delay(mut self, d: Duration) -> Self {
        self.open_delay = d;
        self
    }

    /// Delay before the card closes after the pointer leaves (default 300 ms).
    #[must_use]
    pub fn close_delay(mut self, d: Duration) -> Self {
        self.close_delay = d;
        self
    }

    /// Sets the card content builder matching upstream `HoverCard::content`.
    #[must_use]
    pub fn content<F, E>(mut self, f: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> E + 'static,
    {
        self.content = Some(Rc::new(move |s, w, cx| f(s, w, cx).into_any_element()));
        self
    }

    /// Applies an optional local [`NorelScope`] override for the card surface.
    #[must_use]
    pub fn scope(mut self, s: NorelScope) -> Self {
        self.scope = Some(s);
        self
    }
}

impl Styled for NorelHoverCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelHoverCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let backdrop = scoped_backdrop(&preset, self.scope.as_ref(), cx);
        let chrome = resolve_overlay_chrome(&preset.style, backdrop, OverlayKind::Popover);
        let (font, style, content) = (norel_ui_font(cx), self.style, self.content);
        let mut card = HoverCard::new(self.id)
            .appearance(false)
            .anchor(self.anchor)
            .open_delay(self.open_delay)
            .close_delay(self.close_delay)
            .when_some(self.trigger, |h, t| h.trigger(t))
            .content(move |st, w, cx| {
                let body = content.as_ref().map(|f| f(st, w, cx));
                paint_popover_surface(&chrome, font.clone(), &style, body)
            });
        // Refined after upstream's `.overflow_hidden()`: un-clips shadows, rims and offsets.
        card.style().overflow.x = Some(Overflow::Visible);
        card.style().overflow.y = Some(Overflow::Visible);
        card
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_card_defaults_match_upstream_delays_and_anchor() {
        let mut hc = NorelHoverCard::new("hc");
        assert_eq!(hc.anchor, Anchor::TopCenter);
        assert_eq!(hc.open_delay, Duration::from_millis(600));
        assert_eq!(hc.close_delay, Duration::from_millis(300));
        assert!(hc.trigger.is_none() && hc.content.is_none() && hc.scope.is_none());
        hc = hc
            .anchor(Anchor::BottomLeft)
            .open_delay(Duration::ZERO)
            .close_delay(Duration::from_millis(50))
            .content(|_, _, _| gpui_kit::div());
        assert_eq!(hc.anchor, Anchor::BottomLeft);
        assert_eq!(hc.open_delay, Duration::ZERO);
        assert!(hc.content.is_some());
    }
}
