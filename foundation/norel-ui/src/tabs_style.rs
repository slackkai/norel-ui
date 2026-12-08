//! Pure style resolution and six-language visual token mapping for [`crate::tabs::NorelTabs`].

use gpui_kit::{BoxShadow, FontWeight, Hsla, transparent_black};
use norel_design::color::RgbaColor;
use norel_design::preset::DesignPreset;
use norel_design::spec::{
    CardStyle, Density, NorelScope, ShadowElevation, StyleSpec, SurfacePolicy,
};

use crate::button::NorelButtonSize;
use crate::tabs::TabStyle;
use crate::theme_bridge::{
    color_with_alpha, hard_offset_box_shadow, rgba_to_hsla, shadow_box_shadows,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TabMetrics {
    pub height: f32,
    pub pad_x: f32,
    pub font_px: f32,
    pub icon_px: f32,
    pub gap: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct TabsVisual {
    pub resolved: TabStyle,
    pub track_bg: Hsla,
    pub track_border: Option<(f32, Hsla)>,
    pub track_bottom_rule: Option<(f32, Hsla)>,
    pub track_radius: f32,
    pub track_pad: f32,
    pub track_gap: f32,
    pub track_shadows: Vec<BoxShadow>,
    pub item_radius: f32,
    pub active_bg: Hsla,
    pub active_fg: Hsla,
    pub active_weight: FontWeight,
    pub active_border: Option<(f32, Hsla)>,
    pub active_bottom_bar: Option<Hsla>,
    pub active_top_rim: Option<Hsla>,
    pub active_led: Option<Hsla>,
    pub active_shadows: Vec<BoxShadow>,
    pub inactive_fg: Hsla,
    pub hover_bg: Hsla,
    pub hover_fg: Hsla,
    pub badge_bg: Hsla,
    pub badge_fg: Hsla,
    pub badge_active_bg: Hsla,
    pub badge_active_fg: Hsla,
    pub badge_radius: f32,
    pub use_heading_font: bool,
}

pub(crate) const fn resolve_card_style(scope: Option<&NorelScope>, style: &StyleSpec) -> CardStyle {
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

#[must_use]
pub(crate) const fn resolve_tab_style(tab_style: TabStyle, card_style: CardStyle) -> TabStyle {
    match tab_style {
        TabStyle::Auto => match card_style {
            CardStyle::HairlineBox => TabStyle::Underline,
            CardStyle::BorderlessTonal | CardStyle::SpecularGlass => TabStyle::Pill,
            CardStyle::EditorialRule => TabStyle::Editorial,
            CardStyle::BeveledChassis | CardStyle::HardOffsetCard => TabStyle::Segmented,
        },
        explicit => explicit,
    }
}

#[must_use]
pub(crate) fn resolve_tab_metrics(
    size: NorelButtonSize,
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
) -> TabMetrics {
    match size {
        NorelButtonSize::XSmall => TabMetrics {
            height: 24.0,
            pad_x: 8.0,
            font_px: 11.5,
            icon_px: 12.0,
            gap: 4.0,
        },
        NorelButtonSize::Small => TabMetrics {
            height: 28.0,
            pad_x: 10.0,
            font_px: 12.0,
            icon_px: 13.0,
            gap: 5.0,
        },
        NorelButtonSize::Auto => {
            let density = scope
                .and_then(|s| s.density)
                .unwrap_or(preset.style.density);
            let h = match density {
                Density::Compact => 28.0,
                Density::Standard => 32.0,
                Density::Comfortable => 36.0,
            };
            TabMetrics {
                height: h,
                pad_x: 12.0,
                font_px: preset.style.typography.body_px.clamp(12.0, 14.0),
                icon_px: (h * 0.44).clamp(13.0, 15.0),
                gap: 6.0,
            }
        }
        NorelButtonSize::Medium => TabMetrics {
            height: 32.0,
            pad_x: 12.0,
            font_px: 13.0,
            icon_px: 14.0,
            gap: 6.0,
        },
        NorelButtonSize::Large => TabMetrics {
            height: 38.0,
            pad_x: 16.0,
            font_px: 14.0,
            icon_px: 15.0,
            gap: 7.0,
        },
    }
}

fn base_tabs_visual(resolved: TabStyle, card_style: CardStyle, style: &StyleSpec) -> TabsVisual {
    let c = &style.colors;
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    TabsVisual {
        resolved,
        track_bg: transparent_black(),
        track_border: None,
        track_bottom_rule: None,
        track_radius: 0.0,
        track_pad: 0.0,
        track_gap: 4.0,
        track_shadows: Vec::new(),
        item_radius: if is_swiss { 0.0 } else { style.radius.sm },
        active_bg: transparent_black(),
        active_fg: rgba_to_hsla(c.on_surface),
        active_weight: if is_swiss {
            FontWeight::BOLD
        } else {
            FontWeight::SEMIBOLD
        },
        active_border: None,
        active_bottom_bar: None,
        active_top_rim: None,
        active_led: None,
        active_shadows: Vec::new(),
        inactive_fg: rgba_to_hsla(c.on_surface_muted),
        hover_bg: color_with_alpha(c.on_surface, 0.06),
        hover_fg: rgba_to_hsla(c.on_surface),
        badge_bg: rgba_to_hsla(c.surfaces.surface_container_highest),
        badge_fg: rgba_to_hsla(c.on_surface_muted),
        badge_active_bg: rgba_to_hsla(c.primary_container),
        badge_active_fg: rgba_to_hsla(c.on_primary_container),
        badge_radius: if is_swiss { 0.0 } else { style.radius.pill },
        use_heading_font: resolved == TabStyle::Editorial,
    }
}

fn apply_pill_tab_visual(
    v: &mut TabsVisual,
    card_style: CardStyle,
    style: &StyleSpec,
    accent: RgbaColor,
    rim: Hsla,
    translucent: bool,
) {
    let c = &style.colors;
    let subtle = shadow_box_shadows(ShadowElevation::Subtle, style.mode.is_dark());
    v.track_gap = 6.0;
    v.item_radius = if card_style == CardStyle::HardOffsetCard {
        0.0
    } else {
        style.radius.pill
    };
    if card_style == CardStyle::HardOffsetCard {
        let outline = rgba_to_hsla(c.outline);
        v.active_bg = rgba_to_hsla(c.inverse_surface);
        v.active_fg = rgba_to_hsla(c.inverse_on_surface);
        v.active_border = Some((2.0, outline));
        v.active_shadows = vec![hard_offset_box_shadow(2.0, outline)];
        v.badge_active_bg = color_with_alpha(c.inverse_on_surface, 0.18);
        v.badge_active_fg = rgba_to_hsla(c.inverse_on_surface);
    } else if card_style == CardStyle::SpecularGlass {
        v.active_bg = color_with_alpha(c.primary_container, if translucent { 0.80 } else { 1.0 });
        v.active_fg = rgba_to_hsla(c.on_primary_container);
        v.active_border = Some((1.0, color_with_alpha(accent, 0.65)));
        v.active_top_rim = Some(rim);
        v.active_shadows = subtle;
    } else {
        v.active_bg = rgba_to_hsla(c.primary_container);
        v.active_fg = rgba_to_hsla(c.on_primary_container);
    }
}

fn apply_segmented_tab_visual(
    v: &mut TabsVisual,
    card_style: CardStyle,
    style: &StyleSpec,
    accent: RgbaColor,
    rim: Hsla,
) {
    let c = &style.colors;
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    let is_chassis = card_style == CardStyle::BeveledChassis;
    let subtle = shadow_box_shadows(ShadowElevation::Subtle, style.mode.is_dark());
    v.track_pad = if is_swiss { 0.0 } else { 3.0 };
    v.track_gap = if is_swiss { 0.0 } else { 3.0 };
    v.track_radius = if is_swiss {
        0.0
    } else if is_chassis {
        6.0
    } else {
        style.radius.md
    };
    v.item_radius = (v.track_radius - 2.0).max(0.0);
    v.track_bg = if is_swiss {
        rgba_to_hsla(c.surfaces.surface)
    } else {
        rgba_to_hsla(c.surfaces.surface_container_lowest)
    };
    v.track_border = Some(if is_swiss {
        (2.0, rgba_to_hsla(c.outline))
    } else {
        (1.0, rgba_to_hsla(c.outline_variant))
    });
    if is_swiss {
        v.track_shadows = vec![hard_offset_box_shadow(2.0, rgba_to_hsla(c.outline))];
        v.active_bg = rgba_to_hsla(c.inverse_surface);
        v.active_fg = rgba_to_hsla(c.inverse_on_surface);
        v.badge_active_bg = color_with_alpha(c.inverse_on_surface, 0.20);
        v.badge_active_fg = rgba_to_hsla(c.inverse_on_surface);
    } else if is_chassis {
        v.track_border = Some((1.0, rgba_to_hsla(c.outline)));
        v.active_bg = rgba_to_hsla(c.surfaces.surface_container_high);
        v.active_fg = rgba_to_hsla(c.on_surface);
        v.active_border = Some((1.0, rgba_to_hsla(c.outline)));
        v.active_top_rim = Some(rim);
        v.active_led = Some(rgba_to_hsla(accent));
        v.active_shadows = subtle;
    } else {
        v.active_bg = rgba_to_hsla(c.surfaces.surface_container_high);
        v.active_fg = rgba_to_hsla(c.on_surface);
        v.active_border = Some((1.0, color_with_alpha(accent, 0.55)));
        if card_style == CardStyle::SpecularGlass {
            v.active_top_rim = Some(rim);
            v.active_shadows = subtle;
        }
    }
}

#[must_use]
pub(crate) fn resolve_tabs_visual(
    tab_style: TabStyle,
    card_style: CardStyle,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
    translucent: bool,
) -> TabsVisual {
    let resolved = resolve_tab_style(tab_style, card_style);
    let c = &style.colors;
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    let accent = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
    let accent_hsla = rgba_to_hsla(accent);
    let rim = if style.specular_rim_alpha > 0.01 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha)
    } else {
        color_with_alpha(
            RgbaColor::from_hex(0xFF_FF_FF),
            if style.mode.is_dark() { 0.18 } else { 0.78 },
        )
    };
    let mut v = base_tabs_visual(resolved, card_style, style);

    match resolved {
        TabStyle::Auto | TabStyle::Underline => {
            v.track_bottom_rule = Some(if is_swiss {
                (2.0, rgba_to_hsla(c.outline))
            } else {
                (1.0, rgba_to_hsla(c.outline_variant))
            });
            v.item_radius = 0.0;
            v.active_fg = if is_swiss {
                rgba_to_hsla(c.on_surface)
            } else {
                accent_hsla
            };
            v.active_bottom_bar = Some(accent_hsla);
        }
        TabStyle::Pill => {
            apply_pill_tab_visual(&mut v, card_style, style, accent, rim, translucent)
        }
        TabStyle::Segmented => apply_segmented_tab_visual(&mut v, card_style, style, accent, rim),
        TabStyle::Editorial => {
            v.track_gap = 12.0;
            v.track_bottom_rule = Some((1.0, color_with_alpha(c.outline_variant, 0.45)));
            v.item_radius = 0.0;
            v.active_fg = rgba_to_hsla(c.on_surface);
            v.active_bottom_bar = Some(accent_hsla);
            v.hover_bg = transparent_black();
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_style_auto_resolves_across_all_six_card_styles() {
        assert_eq!(TabStyle::ALL.len(), 5);
        for style in TabStyle::ALL {
            assert!(!style.label().is_empty());
        }
        assert_eq!(
            resolve_tab_style(TabStyle::Auto, CardStyle::HairlineBox),
            TabStyle::Underline
        );
        assert_eq!(
            resolve_tab_style(TabStyle::Auto, CardStyle::BorderlessTonal),
            TabStyle::Pill
        );
        assert_eq!(
            resolve_tab_style(TabStyle::Auto, CardStyle::EditorialRule),
            TabStyle::Editorial
        );
        assert_eq!(
            resolve_tab_style(TabStyle::Auto, CardStyle::SpecularGlass),
            TabStyle::Pill
        );
        assert_eq!(
            resolve_tab_style(TabStyle::Auto, CardStyle::BeveledChassis),
            TabStyle::Segmented
        );
        assert_eq!(
            resolve_tab_style(TabStyle::Auto, CardStyle::HardOffsetCard),
            TabStyle::Segmented
        );
        assert_eq!(
            resolve_tab_style(TabStyle::Editorial, CardStyle::HardOffsetCard),
            TabStyle::Editorial
        );
    }
}
