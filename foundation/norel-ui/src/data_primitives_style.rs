//! Pure 6-style visual resolvers for [`crate::data_primitives::NorelAvatar`] and
//! [`crate::data_primitives::NorelListRow`], driven strictly by [`CardStyle`] and [`StyleSpec`].

#[path = "data_primitives_avatar_style.rs"]
mod avatar_style;

use gpui_kit::Hsla;
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{CardStyle, FeedbackSpec, NorelScope, StyleSpec, SurfaceLevel};

pub(crate) use crate::surface_style::resolve_scoped_card_style as resolve_card_style;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};
pub(crate) use avatar_style::{AvatarVisual, resolve_avatar_visual};

/// Optional leading accent marker painted on a selected [`crate::data_primitives::NorelListRow`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RowSelectionMarker {
    None,
    LeftBar(Hsla),
    SignalLed(Hsla),
}

/// Selection, active-record, and context-target flags resolved for
/// [`crate::data_primitives::NorelListRow`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListRowState {
    /// Stable current/active record (e.g. item open in a detail pane), preserved even when
    /// upstream `List` overwrites `Selectable::selected` / `Selectable::secondary_selected`.
    pub active: bool,
    /// Upstream `Selectable::selected` (keyboard/list cursor in `List`, or standalone selection).
    pub selected: bool,
    /// Upstream `Selectable::secondary_selected` (right-click context-target row in `List`).
    pub secondary_selected: bool,
}

/// Optional perimeter/inset context frame painted for upstream `Selectable::secondary_selected`
/// (right-click context-target rows) without shifting layout geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowContextOutline {
    pub color: Hsla,
    pub width_px: f32,
    pub inset_px: f32,
}

/// Resolved 8-preset paint and selection tokens for [`crate::data_primitives::NorelListRow`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ListRowVisual {
    pub radius_px: f32,
    pub bg: Option<Hsla>,
    pub title_fg: Hsla,
    pub subtitle_fg: Hsla,
    pub title_emphasized: bool,
    pub border_px: f32,
    pub border_color: Option<Hsla>,
    pub bottom_rule: Option<Hsla>,
    pub top_overlay: Option<Hsla>,
    pub context_outline: Option<RowContextOutline>,
    pub state_layer_tint: Option<Hsla>,
    pub marker: RowSelectionMarker,
}

pub(super) fn glass_rim(style: &StyleSpec) -> Hsla {
    if style.specular_rim_alpha > 0.0 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha * 0.85)
    } else if style.mode.is_dark() {
        color_with_alpha(RgbaColor::from_hex(0xE6_EE_FF), 0.18)
    } else {
        color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), 0.72)
    }
}

/// Resolves resting, keyboard-cursor (`selected`), active detail record (`active`),
/// right-click context (`secondary_selected`), and combined states for
/// [`crate::data_primitives::NorelListRow`] across all eight design presets.
#[must_use]
pub(crate) fn resolve_list_row_visual(
    style: &StyleSpec,
    state: ListRowState,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> ListRowVisual {
    let colors = &style.colors;
    let card_style = resolve_card_style(Some(&scope), style);
    let radius_px = scope.radius_override.map_or(
        match card_style {
            CardStyle::EditorialRule => 2.0,
            CardStyle::HardOffsetCard => 0.0,
            _ => style.radius.md,
        },
        |r| r.max(0.0),
    );
    let base = ListRowVisual {
        radius_px,
        bg: None,
        title_fg: rgba_to_hsla(colors.on_surface),
        subtitle_fg: rgba_to_hsla(colors.on_surface_muted),
        title_emphasized: state.active || state.selected,
        border_px: 0.0,
        border_color: None,
        bottom_rule: None,
        top_overlay: None,
        context_outline: None,
        state_layer_tint: None,
        marker: RowSelectionMarker::None,
    };

    let visual = if state.active {
        resolve_active_row_visual(
            style,
            card_style,
            state.selected,
            feedback,
            scope,
            backdrop,
            base,
        )
    } else if state.selected {
        resolve_cursor_row_visual(style, card_style, feedback, scope, backdrop, base)
    } else {
        resolve_resting_row_visual(style, card_style, base)
    };

    if state.secondary_selected {
        apply_context_row_visual(visual, style, card_style, state, feedback, scope, backdrop)
    } else {
        visual
    }
}

fn resolve_resting_row_visual(
    style: &StyleSpec,
    card_style: CardStyle,
    base: ListRowVisual,
) -> ListRowVisual {
    let colors = &style.colors;
    match card_style {
        CardStyle::EditorialRule => ListRowVisual {
            bottom_rule: Some(color_with_alpha(colors.outline_variant, 0.55)),
            ..base
        },
        CardStyle::HardOffsetCard => ListRowVisual {
            bottom_rule: Some(rgba_to_hsla(colors.outline)),
            ..base
        },
        _ => base,
    }
}

fn resolve_cursor_row_visual(
    style: &StyleSpec,
    card_style: CardStyle,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
    base: ListRowVisual,
) -> ListRowVisual {
    let colors = &style.colors;
    let translucent = backdrop.is_translucent();
    let accent_rgb = scope.accent_override.unwrap_or(colors.primary);
    let surface = |level| rgba_to_hsla(style.surface_bg_for_backdrop(level, translucent));
    match card_style {
        CardStyle::HairlineBox => ListRowVisual {
            bg: Some(color_with_alpha(
                accent_rgb,
                (feedback.selected_opacity * 0.65).clamp(0.08, 0.11),
            )),
            border_px: 1.0,
            border_color: Some(color_with_alpha(accent_rgb, 0.58)),
            ..base
        },
        CardStyle::BorderlessTonal => ListRowVisual {
            bg: Some(rgba_to_hsla(colors.secondary_container)),
            title_fg: rgba_to_hsla(colors.on_secondary_container),
            subtitle_fg: color_with_alpha(colors.on_secondary_container, 0.78),
            border_px: 1.0,
            border_color: Some(color_with_alpha(accent_rgb, 0.45)),
            ..base
        },
        CardStyle::EditorialRule => ListRowVisual {
            bg: Some(color_with_alpha(
                accent_rgb,
                feedback.hover_opacity.max(0.06),
            )),
            bottom_rule: Some(color_with_alpha(accent_rgb, 0.80)),
            ..base
        },
        CardStyle::SpecularGlass => ListRowVisual {
            bg: Some(surface(SurfaceLevel::Low)),
            border_px: 1.0,
            border_color: Some(color_with_alpha(accent_rgb, 0.55)),
            ..base
        },
        CardStyle::BeveledChassis => ListRowVisual {
            bg: Some(surface(SurfaceLevel::High)),
            border_px: 1.0,
            border_color: Some(color_with_alpha(accent_rgb, 0.68)),
            ..base
        },
        CardStyle::HardOffsetCard => ListRowVisual {
            bg: Some(color_with_alpha(
                accent_rgb,
                feedback.hover_opacity.max(0.11),
            )),
            border_px: 2.0,
            border_color: Some(rgba_to_hsla(colors.outline)),
            ..base
        },
    }
}

fn specular_active_border(
    style: &StyleSpec,
    accent_rgb: RgbaColor,
    cursor_selected: bool,
    translucent: bool,
) -> Hsla {
    if cursor_selected {
        color_with_alpha(accent_rgb, 0.82)
    } else {
        let alpha = if translucent {
            style.backdrop_alpha.border_alpha
        } else {
            0.75
        };
        color_with_alpha(style.colors.outline, alpha)
    }
}

fn resolve_active_row_visual(
    style: &StyleSpec,
    card_style: CardStyle,
    cursor_selected: bool,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
    base: ListRowVisual,
) -> ListRowVisual {
    let colors = &style.colors;
    let translucent = backdrop.is_translucent();
    let accent_rgb = scope.accent_override.unwrap_or(colors.primary);
    let accent = rgba_to_hsla(accent_rgb);
    let surface = |level| rgba_to_hsla(style.surface_bg_for_backdrop(level, translucent));
    match card_style {
        CardStyle::HairlineBox => ListRowVisual {
            bg: Some(color_with_alpha(
                accent_rgb,
                feedback.selected_opacity.max(0.14),
            )),
            border_px: 1.0,
            border_color: Some(if cursor_selected {
                color_with_alpha(accent_rgb, 0.85)
            } else {
                color_with_alpha(accent_rgb, 0.34)
            }),
            marker: RowSelectionMarker::LeftBar(accent),
            ..base
        },
        CardStyle::BorderlessTonal => ListRowVisual {
            bg: Some(rgba_to_hsla(colors.primary_container)),
            title_fg: rgba_to_hsla(colors.on_primary_container),
            subtitle_fg: color_with_alpha(colors.on_primary_container, 0.78),
            border_px: if cursor_selected { 1.5 } else { 0.0 },
            border_color: cursor_selected.then(|| color_with_alpha(accent_rgb, 0.78)),
            top_overlay: (style.specular_rim_alpha > 0.0).then(|| glass_rim(style)),
            ..base
        },
        CardStyle::EditorialRule => ListRowVisual {
            bg: Some(color_with_alpha(
                accent_rgb,
                feedback.selected_opacity.max(0.10),
            )),
            bottom_rule: Some(if cursor_selected {
                accent
            } else {
                rgba_to_hsla(colors.outline_variant)
            }),
            marker: RowSelectionMarker::LeftBar(accent),
            ..base
        },
        CardStyle::SpecularGlass => ListRowVisual {
            bg: Some(surface(SurfaceLevel::High)),
            border_px: 1.0,
            border_color: Some(specular_active_border(
                style,
                accent_rgb,
                cursor_selected,
                translucent,
            )),
            top_overlay: Some(glass_rim(style)),
            marker: RowSelectionMarker::LeftBar(accent),
            ..base
        },
        CardStyle::BeveledChassis => ListRowVisual {
            bg: Some(surface(SurfaceLevel::Lowest)),
            border_px: 1.0,
            border_color: Some(if cursor_selected {
                accent
            } else {
                rgba_to_hsla(colors.outline)
            }),
            top_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if style.mode.is_dark() { 0.34 } else { 0.14 },
            )),
            marker: RowSelectionMarker::SignalLed(accent),
            ..base
        },
        CardStyle::HardOffsetCard => ListRowVisual {
            bg: Some(rgba_to_hsla(colors.inverse_surface)),
            title_fg: rgba_to_hsla(colors.inverse_on_surface),
            subtitle_fg: color_with_alpha(colors.inverse_on_surface, 0.78),
            border_px: 2.0,
            border_color: Some(if cursor_selected {
                accent
            } else {
                rgba_to_hsla(colors.outline)
            }),
            state_layer_tint: Some(rgba_to_hsla(colors.inverse_on_surface)),
            ..base
        },
    }
}

fn apply_context_row_visual(
    mut visual: ListRowVisual,
    style: &StyleSpec,
    card_style: CardStyle,
    state: ListRowState,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> ListRowVisual {
    let colors = &style.colors;
    let translucent = backdrop.is_translucent();
    let accent_rgb = scope.accent_override.unwrap_or(colors.primary);
    let surface = |level| rgba_to_hsla(style.surface_bg_for_backdrop(level, translucent));
    if !state.active && !state.selected {
        visual.bg = Some(match card_style {
            CardStyle::HairlineBox => {
                color_with_alpha(colors.on_surface, feedback.hover_opacity.max(0.06))
            }
            CardStyle::BorderlessTonal | CardStyle::HardOffsetCard => surface(SurfaceLevel::High),
            CardStyle::EditorialRule => {
                color_with_alpha(colors.on_surface, feedback.hover_opacity.max(0.05))
            }
            CardStyle::SpecularGlass | CardStyle::BeveledChassis => surface(SurfaceLevel::Default),
        });
        if card_style == CardStyle::HardOffsetCard {
            visual.bottom_rule = None;
        }
    }

    let has_outer_border = visual.border_color.is_some() && visual.border_px > 0.0;
    let inset_px = if has_outer_border {
        visual.border_px + 1.0
    } else {
        0.0
    };
    let width_px = match card_style {
        CardStyle::HardOffsetCard => {
            if has_outer_border {
                1.5
            } else {
                2.0
            }
        }
        CardStyle::BorderlessTonal | CardStyle::SpecularGlass => 1.5,
        CardStyle::HairlineBox | CardStyle::EditorialRule | CardStyle::BeveledChassis => 1.0,
    };
    let color = if card_style == CardStyle::HardOffsetCard && state.active {
        scope
            .accent_override
            .map(rgba_to_hsla)
            .unwrap_or_else(|| rgba_to_hsla(colors.inverse_primary))
    } else if card_style == CardStyle::BorderlessTonal
        && state.active
        && scope.accent_override.is_none()
    {
        color_with_alpha(colors.on_primary_container, 0.62)
    } else {
        color_with_alpha(accent_rgb, 0.88)
    };
    visual.context_outline = Some(RowContextOutline {
        color,
        width_px,
        inset_px,
    });
    visual
}

#[cfg(test)]
#[path = "data_primitives_style_tests.rs"]
mod tests;
