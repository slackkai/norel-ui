//! Pure 6-style visual resolvers for [`crate::data_primitives::NorelAvatar`] and
//! [`crate::data_primitives::NorelListRow`], driven strictly by [`CardStyle`] and [`StyleSpec`].

use gpui_kit::{
    BoxShadow, FontWeight, Hsla, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

/// Resolved 6-style paint and geometry tokens for [`crate::data_primitives::NorelAvatar`].
#[derive(Clone, Debug)]
pub(crate) struct AvatarVisual {
    pub radius_px: f32,
    pub status_radius_px: f32,
    pub border_px: f32,
    pub bg: Hsla,
    pub fg: Hsla,
    pub border_color: Hsla,
    pub top_overlay: Option<Hsla>,
    pub bottom_lip: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

/// Optional leading accent marker painted on a selected [`crate::data_primitives::NorelListRow`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RowSelectionMarker {
    None,
    LeftBar(Hsla),
    SignalLed(Hsla),
}

/// Resolved 6-style paint and selection tokens for [`crate::data_primitives::NorelListRow`].
#[derive(Clone, Debug)]
pub(crate) struct ListRowVisual {
    pub radius_px: f32,
    pub bg: Option<Hsla>,
    pub title_fg: Hsla,
    pub subtitle_fg: Hsla,
    pub border_px: f32,
    pub border_color: Option<Hsla>,
    pub bottom_rule: Option<Hsla>,
    pub top_overlay: Option<Hsla>,
    pub marker: RowSelectionMarker,
}

fn hard_shadow(style: &StyleSpec) -> BoxShadow {
    let alpha = if style.mode.is_dark() { 0.88 } else { 1.0 };
    hard_offset_box_shadow(2.0, color_with_alpha(style.colors.outline, alpha))
}

fn glass_rim(style: &StyleSpec) -> Hsla {
    if style.specular_rim_alpha > 0.0 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha * 0.85)
    } else if style.mode.is_dark() {
        color_with_alpha(RgbaColor::from_hex(0xE6_EE_FF), 0.18)
    } else {
        color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), 0.72)
    }
}

/// Resolves 6-language avatar shape, border, and surface tokens from `style.card_style`.
#[must_use]
pub(crate) fn resolve_avatar_visual(
    style: &StyleSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> AvatarVisual {
    let colors = &style.colors;
    let card_style = scope.card_style.unwrap_or(style.card_style);
    let translucent = backdrop.is_translucent();
    let border_alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let outline = color_with_alpha(colors.outline, border_alpha);
    let accent_fg = scope
        .accent_override
        .map(rgba_to_hsla)
        .unwrap_or_else(|| rgba_to_hsla(colors.on_primary_container));
    let surface = |level| rgba_to_hsla(style.surface_bg_for_backdrop(level, translucent));

    let base = AvatarVisual {
        radius_px: scope.radius_override.unwrap_or(6.0),
        status_radius_px: 999.0,
        border_px: 1.0,
        bg: surface(SurfaceLevel::High),
        fg: rgba_to_hsla(colors.on_surface),
        border_color: outline,
        top_overlay: None,
        bottom_lip: None,
        shadows: Vec::new(),
    };
    match card_style {
        CardStyle::HairlineBox => base,
        CardStyle::BorderlessTonal => AvatarVisual {
            radius_px: scope.radius_override.unwrap_or(999.0),
            border_px: 0.0,
            bg: rgba_to_hsla(colors.primary_container),
            fg: accent_fg,
            border_color: Hsla::transparent_black(),
            ..base
        },
        CardStyle::EditorialRule => AvatarVisual {
            radius_px: scope.radius_override.unwrap_or(999.0),
            border_px: 1.5,
            bg: surface(SurfaceLevel::Low),
            ..base
        },
        CardStyle::SpecularGlass => AvatarVisual {
            radius_px: scope.radius_override.unwrap_or(999.0),
            top_overlay: Some(glass_rim(style)),
            ..base
        },
        CardStyle::BeveledChassis => AvatarVisual {
            top_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0xFF_FF_FF),
                if style.mode.is_dark() { 0.16 } else { 0.60 },
            )),
            bottom_lip: Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if style.mode.is_dark() { 0.42 } else { 0.18 },
            )),
            ..base
        },
        CardStyle::HardOffsetCard => AvatarVisual {
            radius_px: scope.radius_override.unwrap_or(0.0),
            status_radius_px: 0.0,
            border_px: 2.0,
            bg: rgba_to_hsla(colors.primary_container),
            fg: accent_fg,
            border_color: rgba_to_hsla(colors.outline),
            shadows: vec![hard_shadow(style)],
            ..base
        },
    }
}

/// Resolves 6-language resting & selected styling for [`crate::data_primitives::NorelListRow`].
#[must_use]
pub(crate) fn resolve_list_row_visual(
    style: &StyleSpec,
    selected: bool,
    selected_opacity: f32,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> ListRowVisual {
    let colors = &style.colors;
    let card_style = scope.card_style.unwrap_or(style.card_style);
    let base = ListRowVisual {
        radius_px: scope.radius_override.unwrap_or(style.radius.md),
        bg: None,
        title_fg: rgba_to_hsla(colors.on_surface),
        subtitle_fg: rgba_to_hsla(colors.on_surface_muted),
        border_px: 0.0,
        border_color: None,
        bottom_rule: None,
        top_overlay: None,
        marker: RowSelectionMarker::None,
    };
    if !selected {
        return match card_style {
            CardStyle::EditorialRule => ListRowVisual {
                radius_px: scope.radius_override.unwrap_or(2.0),
                bottom_rule: Some(color_with_alpha(colors.outline_variant, 0.55)),
                ..base
            },
            CardStyle::HardOffsetCard => ListRowVisual {
                radius_px: scope.radius_override.unwrap_or(0.0),
                bottom_rule: Some(rgba_to_hsla(colors.outline)),
                ..base
            },
            _ => base,
        };
    }
    resolve_selected_row_visual(style, card_style, selected_opacity, scope, backdrop, base)
}

fn resolve_selected_row_visual(
    style: &StyleSpec,
    card_style: CardStyle,
    selected_opacity: f32,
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
            bg: Some(color_with_alpha(accent_rgb, selected_opacity.max(0.12))),
            border_px: 1.0,
            border_color: Some(color_with_alpha(accent_rgb, 0.55)),
            marker: RowSelectionMarker::LeftBar(accent),
            ..base
        },
        CardStyle::BorderlessTonal => ListRowVisual {
            bg: Some(rgba_to_hsla(colors.primary_container)),
            title_fg: rgba_to_hsla(colors.on_primary_container),
            subtitle_fg: color_with_alpha(colors.on_primary_container, 0.78),
            ..base
        },
        CardStyle::EditorialRule => ListRowVisual {
            radius_px: scope.radius_override.unwrap_or(2.0),
            bg: Some(color_with_alpha(accent_rgb, 0.08)),
            bottom_rule: Some(rgba_to_hsla(colors.outline_variant)),
            marker: RowSelectionMarker::LeftBar(accent),
            ..base
        },
        CardStyle::SpecularGlass => ListRowVisual {
            bg: Some(surface(SurfaceLevel::High)),
            border_px: 1.0,
            border_color: Some(color_with_alpha(
                colors.outline,
                if translucent {
                    style.backdrop_alpha.border_alpha
                } else {
                    0.75
                },
            )),
            top_overlay: Some(glass_rim(style)),
            marker: RowSelectionMarker::LeftBar(accent),
            ..base
        },
        CardStyle::BeveledChassis => ListRowVisual {
            bg: Some(surface(SurfaceLevel::Lowest)),
            border_px: 1.0,
            border_color: Some(rgba_to_hsla(colors.outline)),
            top_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if style.mode.is_dark() { 0.34 } else { 0.14 },
            )),
            marker: RowSelectionMarker::SignalLed(accent),
            ..base
        },
        CardStyle::HardOffsetCard => ListRowVisual {
            radius_px: scope.radius_override.unwrap_or(0.0),
            bg: Some(rgba_to_hsla(colors.inverse_surface)),
            title_fg: rgba_to_hsla(colors.inverse_on_surface),
            subtitle_fg: color_with_alpha(colors.inverse_on_surface, 0.78),
            border_px: 2.0,
            border_color: Some(rgba_to_hsla(colors.outline)),
            ..base
        },
    }
}

pub(crate) fn render_row_marker(marker: RowSelectionMarker) -> Option<impl IntoElement> {
    match marker {
        RowSelectionMarker::None => None,
        RowSelectionMarker::LeftBar(color) => Some(
            div()
                .flex_shrink_0()
                .w(px(3.0))
                .h(px(18.0))
                .rounded(px(2.0))
                .bg(color),
        ),
        RowSelectionMarker::SignalLed(color) => Some(
            div()
                .flex_shrink_0()
                .w(px(6.0))
                .h(px(6.0))
                .rounded(px(999.0))
                .bg(color),
        ),
    }
}

pub(crate) fn render_row_text_col(
    title: SharedString,
    subtitle: Option<SharedString>,
    selected: bool,
    body_px: f32,
    caption_px: f32,
    title_fg: Hsla,
    subtitle_fg: Hsla,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(2.0))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .truncate()
                .text_size(px(body_px))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(title_fg)
                .child(title),
        )
        .when_some(subtitle, |this, sub| {
            this.child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .truncate()
                    .text_size(px(caption_px))
                    .text_color(subtitle_fg)
                    .child(sub),
            )
        })
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn six_card_styles_resolve_distinct_avatar_and_list_row_tokens() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let presets = [
            DesignPreset::precision(ThemeMode::Dark),
            DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo),
            DesignPreset::paper(ThemeMode::Light),
            DesignPreset::atmosphere(ThemeMode::Dark, win11),
            DesignPreset::tactile(ThemeMode::Light),
            DesignPreset::swiss(ThemeMode::Light),
        ];
        let want_avatar_r = [6.0_f32, 999.0, 999.0, 999.0, 6.0, 0.0];
        for (preset, r) in presets.iter().zip(want_avatar_r) {
            let av =
                resolve_avatar_visual(&preset.style, NorelScope::new(), BackdropCapability::Opaque);
            assert!((av.radius_px - r).abs() < 1e-5);
            let row = resolve_list_row_visual(
                &preset.style,
                true,
                preset.feedback.selected_opacity,
                NorelScope::new(),
                BackdropCapability::Opaque,
            );
            assert!(row.bg.is_some());
        }

        let tactile_row = resolve_list_row_visual(
            &presets[4].style,
            true,
            presets[4].feedback.selected_opacity,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(matches!(
            tactile_row.marker,
            RowSelectionMarker::SignalLed(_)
        ));

        let swiss_av = resolve_avatar_visual(
            &presets[5].style,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert_eq!(swiss_av.shadows.len(), 1);
        assert!(swiss_av.status_radius_px.abs() < 1e-5);
    }
}
