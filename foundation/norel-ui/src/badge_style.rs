//! Pure six-language [`CardStyle`] color, border, radius, and shadow resolution for
//! [`crate::badge::NorelBadge`] and [`crate::badge::NorelChip`].

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, BoxShadow, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement as _,
    MouseButton, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::color::RgbaColor;
use norel_design::spec::{CardStyle, NorelScope, StyleSpec};

use crate::badge::{ChipClickHandler, NorelBadgeVariant};
use crate::surface_style::resolve_scoped_card_style;
use crate::theme_bridge::{
    MIN_TEXT_CONTRAST, color_with_alpha, ensure_contrast, hard_offset_box_shadow, rgba_to_hsla,
};

#[derive(Clone, Debug)]
pub(crate) struct BadgePaint {
    pub bg: Hsla,
    pub fg: Hsla,
    raw_dot: RgbaColor,
    contrast_bg: RgbaColor,
    #[cfg(test)]
    pub bg_rgba: Option<RgbaColor>,
    pub fg_rgba: RgbaColor,
    pub border: Option<(f32, Hsla)>,
    pub radius: f32,
    pub top_rim: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
    pub weight: FontWeight,
}

impl BadgePaint {
    // Chips and badges without a status dot never need the contrast search.
    fn dot_rgba(&self) -> RgbaColor {
        ensure_contrast(
            self.raw_dot,
            self.contrast_bg,
            self.fg_rgba,
            MIN_DOT_CONTRAST,
        )
    }

    pub(crate) fn dot_color(&self) -> Hsla {
        rgba_to_hsla(self.dot_rgba())
    }
}

fn role_colors(
    variant: NorelBadgeVariant,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
) -> (Option<RgbaColor>, RgbaColor, RgbaColor, Hsla) {
    let c = &style.colors;
    let accent = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
    match variant {
        NorelBadgeVariant::Neutral => (
            Some(c.surfaces.surface_container_high),
            c.on_surface,
            c.on_surface_muted,
            rgba_to_hsla(c.outline_variant),
        ),
        NorelBadgeVariant::Primary => (
            Some(c.primary_container),
            c.on_primary_container,
            accent,
            color_with_alpha(accent, 0.50),
        ),
        NorelBadgeVariant::Success => (
            Some(c.success_container),
            c.on_success_container,
            c.success,
            color_with_alpha(c.success, 0.50),
        ),
        NorelBadgeVariant::Warning => (
            Some(c.warning_container),
            c.on_warning_container,
            c.warning,
            color_with_alpha(c.warning, 0.50),
        ),
        NorelBadgeVariant::Danger => (
            Some(c.danger_container),
            c.on_danger_container,
            c.danger,
            color_with_alpha(c.danger, 0.50),
        ),
        NorelBadgeVariant::Outline => (None, c.on_surface, accent, rgba_to_hsla(c.outline)),
    }
}

fn resolve_specular_rim(style: &StyleSpec) -> Hsla {
    if style.specular_rim_alpha > 0.01 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha)
    } else {
        color_with_alpha(
            RgbaColor::from_hex(0xFF_FF_FF),
            if style.mode.is_dark() { 0.18 } else { 0.75 },
        )
    }
}

struct CardBadgeChrome {
    radius: f32,
    border: Option<(f32, Hsla)>,
    top_rim: Option<Hsla>,
    shadows: Vec<BoxShadow>,
    weight: FontWeight,
}

#[allow(clippy::too_many_arguments)]
fn resolve_card_badge_chrome(
    card_style: CardStyle,
    effective: NorelBadgeVariant,
    selected: bool,
    is_chip: bool,
    style: &StyleSpec,
    accent: RgbaColor,
    rim: Hsla,
    bg: &mut Option<RgbaColor>,
    fg: &mut RgbaColor,
    border_col: &mut Hsla,
) -> CardBadgeChrome {
    let c = &style.colors;
    match card_style {
        CardStyle::HairlineBox => CardBadgeChrome {
            radius: style.radius.sm.max(3.0),
            border: Some((1.0, *border_col)),
            top_rim: None,
            shadows: Vec::new(),
            weight: FontWeight::MEDIUM,
        },
        CardStyle::BorderlessTonal => {
            let b = (effective == NorelBadgeVariant::Outline || selected).then_some((
                1.0,
                if selected {
                    rgba_to_hsla(accent)
                } else {
                    *border_col
                },
            ));
            CardBadgeChrome {
                radius: style.radius.pill,
                border: b,
                top_rim: None,
                shadows: Vec::new(),
                weight: FontWeight::MEDIUM,
            }
        }
        CardStyle::EditorialRule => CardBadgeChrome {
            radius: 2.0,
            border: Some((1.0, *border_col)),
            top_rim: None,
            shadows: Vec::new(),
            weight: FontWeight::MEDIUM,
        },
        CardStyle::SpecularGlass => CardBadgeChrome {
            radius: if is_chip { 10.0 } else { style.radius.pill },
            border: Some((1.0, *border_col)),
            top_rim: Some(rim),
            shadows: Vec::new(),
            weight: FontWeight::MEDIUM,
        },
        CardStyle::BeveledChassis => CardBadgeChrome {
            radius: style.radius.sm.max(3.0),
            border: Some((1.0, rgba_to_hsla(c.outline))),
            top_rim: Some(rim),
            shadows: Vec::new(),
            weight: FontWeight::SEMIBOLD,
        },
        CardStyle::HardOffsetCard => {
            let outline = rgba_to_hsla(c.outline);
            if selected {
                *bg = Some(c.inverse_surface);
                *fg = c.inverse_on_surface;
            }
            *border_col = outline;
            let shadows = if selected && is_chip {
                vec![hard_offset_box_shadow(2.0, outline)]
            } else {
                Vec::new()
            };
            CardBadgeChrome {
                radius: 0.0,
                border: Some((1.5, *border_col)),
                top_rim: None,
                shadows,
                weight: FontWeight::BOLD,
            }
        }
    }
}

const MIN_DOT_CONTRAST: f64 = 3.0;

#[must_use]
pub(crate) fn resolve_badge_paint(
    variant: NorelBadgeVariant,
    selected: bool,
    is_chip: bool,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
) -> BadgePaint {
    let card_style = resolve_scoped_card_style(scope, style);
    let accent = scope
        .and_then(|s| s.accent_override)
        .unwrap_or(style.colors.primary);
    let effective = if selected
        && matches!(
            variant,
            NorelBadgeVariant::Neutral | NorelBadgeVariant::Outline
        ) {
        NorelBadgeVariant::Primary
    } else {
        variant
    };
    let (mut bg_rgba, mut fg_rgba, raw_dot, mut border_col) = role_colors(effective, style, scope);
    let rim = resolve_specular_rim(style);
    let mut chrome = resolve_card_badge_chrome(
        card_style,
        effective,
        selected,
        is_chip,
        style,
        accent,
        rim,
        &mut bg_rgba,
        &mut fg_rgba,
        &mut border_col,
    );

    let contrast_bg = bg_rgba.unwrap_or(style.colors.surfaces.surface);
    fg_rgba = ensure_contrast(
        fg_rgba,
        contrast_bg,
        style.colors.on_surface,
        MIN_TEXT_CONTRAST,
    );

    if selected && card_style != CardStyle::HardOffsetCard {
        chrome.weight = FontWeight::SEMIBOLD;
        chrome.border = Some((1.0, rgba_to_hsla(accent)));
    }
    if let Some(show) = scope.and_then(|s| s.show_border) {
        chrome.border = show.then_some(chrome.border.unwrap_or((1.0, border_col)));
    }
    let radius = scope
        .and_then(|s| s.radius_override)
        .map_or(chrome.radius, |r| r.max(0.0));
    if !is_chip {
        chrome.shadows.clear();
    }

    BadgePaint {
        bg: bg_rgba.map_or_else(transparent_black, rgba_to_hsla),
        fg: rgba_to_hsla(fg_rgba),
        raw_dot,
        contrast_bg,
        #[cfg(test)]
        bg_rgba,
        fg_rgba,
        border: chrome.border,
        radius,
        top_rim: chrome.top_rim,
        shadows: chrome.shadows,
        weight: chrome.weight,
    }
}

pub(crate) fn badge_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .rounded(px((radius - 1.0).max(0.0)))
        .border_t_1()
        .border_color(rim)
        .into_any_element()
}

pub(crate) fn render_chip_remove_button(
    id: ElementId,
    fg: Hsla,
    radius: f32,
    disabled: bool,
    remove_cb: ChipClickHandler,
) -> AnyElement {
    let hover_bg = fg.alpha(0.14);
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(px(18.0))
        .h(px(18.0))
        .rounded(px(radius.min(9.0)))
        .when(!disabled, |btn| {
            btn.cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_mouse_down(MouseButton::Left, |_, win, cx| {
                    win.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |ev, win, cx| {
                    cx.stop_propagation();
                    remove_cb(ev, win, cx);
                })
        })
        .child(
            Icon::new(IconName::Close)
                .flex_shrink_0()
                .size(px(11.0))
                .text_color(fg),
        )
        .into_any_element()
}

#[cfg(test)]
#[path = "badge_style_tests.rs"]
mod tests;
