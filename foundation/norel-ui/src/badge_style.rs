//! Pure six-language [`CardStyle`] color, border, radius, and shadow resolution for
//! [`crate::badge::NorelBadge`] and [`crate::badge::NorelChip`].

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, BoxShadow, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement as _,
    MouseButton, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::color::RgbaColor;
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfacePolicy};

use crate::badge::{ChipClickHandler, NorelBadgeVariant};
use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

#[derive(Clone, Debug)]
pub(crate) struct BadgePaint {
    pub bg: Hsla,
    pub fg: Hsla,
    pub dot: Hsla,
    pub border: Option<(f32, Hsla)>,
    pub radius: f32,
    pub top_rim: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
    pub weight: FontWeight,
}

const fn resolve_card_style(scope: Option<&NorelScope>, style: &StyleSpec) -> CardStyle {
    if let Some(sc) = scope {
        if let Some(cs) = sc.card_style {
            return cs;
        }
        if let Some(policy) = sc.surface_policy {
            return match policy {
                SurfacePolicy::Hairline => CardStyle::HairlineBox,
                SurfacePolicy::TonalElevation => CardStyle::BorderlessTonal,
                SurfacePolicy::TranslucentBackdrop => CardStyle::SpecularGlass,
            };
        }
    }
    style.card_style
}

fn role_colors(
    variant: NorelBadgeVariant,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
) -> (Hsla, Hsla, Hsla, Hsla) {
    let c = &style.colors;
    let accent = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
    match variant {
        NorelBadgeVariant::Neutral => (
            rgba_to_hsla(c.surfaces.surface_container_high),
            rgba_to_hsla(c.on_surface),
            rgba_to_hsla(c.on_surface_muted),
            rgba_to_hsla(c.outline_variant),
        ),
        NorelBadgeVariant::Primary => (
            rgba_to_hsla(c.primary_container),
            rgba_to_hsla(c.on_primary_container),
            rgba_to_hsla(accent),
            color_with_alpha(accent, 0.50),
        ),
        NorelBadgeVariant::Success => (
            rgba_to_hsla(c.success_container),
            rgba_to_hsla(c.on_success_container),
            rgba_to_hsla(c.success),
            color_with_alpha(c.success, 0.50),
        ),
        NorelBadgeVariant::Warning => (
            rgba_to_hsla(c.warning_container),
            rgba_to_hsla(c.on_warning_container),
            rgba_to_hsla(c.warning),
            color_with_alpha(c.warning, 0.50),
        ),
        NorelBadgeVariant::Danger => (
            rgba_to_hsla(c.danger_container),
            rgba_to_hsla(c.on_danger_container),
            rgba_to_hsla(c.danger),
            color_with_alpha(c.danger, 0.50),
        ),
        NorelBadgeVariant::Outline => (
            transparent_black(),
            rgba_to_hsla(c.on_surface),
            rgba_to_hsla(accent),
            rgba_to_hsla(c.outline),
        ),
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
    bg: &mut Hsla,
    fg: &mut Hsla,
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
                *bg = rgba_to_hsla(c.inverse_surface);
                *fg = rgba_to_hsla(c.inverse_on_surface);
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

#[must_use]
pub(crate) fn resolve_badge_paint(
    variant: NorelBadgeVariant,
    selected: bool,
    is_chip: bool,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
) -> BadgePaint {
    let card_style = resolve_card_style(scope, style);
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
    let (mut bg, mut fg, dot, mut border_col) = role_colors(effective, style, scope);
    let rim = resolve_specular_rim(style);
    let mut chrome = resolve_card_badge_chrome(
        card_style,
        effective,
        selected,
        is_chip,
        style,
        accent,
        rim,
        &mut bg,
        &mut fg,
        &mut border_col,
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
        bg,
        fg,
        dot,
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
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |ev, win, cx| {
                    cx.stop_propagation();
                    remove_cb(ev, win, cx);
                })
        })
        .child(Icon::new(IconName::Close).size(px(11.0)).text_color(fg))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use norel_design::preset::DesignPreset;
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn badge_and_chip_paint_morph_across_card_styles() {
        let swiss = DesignPreset::swiss(ThemeMode::Light);
        let tactile = DesignPreset::tactile(ThemeMode::Light);
        let swiss_chip =
            resolve_badge_paint(NorelBadgeVariant::Neutral, true, true, &swiss.style, None);
        let tactile_badge = resolve_badge_paint(
            NorelBadgeVariant::Primary,
            false,
            false,
            &tactile.style,
            None,
        );
        assert!(swiss_chip.radius.abs() < 1e-4 && !swiss_chip.shadows.is_empty());
        assert!(tactile_badge.top_rim.is_some() && tactile_badge.border.is_some());
    }
}
