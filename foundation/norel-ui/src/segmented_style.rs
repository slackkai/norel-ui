//! Pure sizing and six-language [`CardStyle`] visual token resolution for
//! [`crate::segmented::NorelSegmentedControl`].

use gpui_kit::{BoxShadow, FontWeight, Hsla, transparent_black};
use norel_design::color::RgbaColor;
use norel_design::preset::DesignPreset;
use norel_design::spec::{
    CardStyle, Density, NorelScope, ShadowElevation, StyleSpec, SurfacePolicy,
};

use crate::segmented::NorelSegmentSize;
use crate::theme_bridge::{
    color_with_alpha, hard_offset_box_shadow, rgba_to_hsla, shadow_box_shadows,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SegmentMetrics {
    pub item_height: f32,
    pub pad_x: f32,
    pub font_px: f32,
    pub icon_px: f32,
    pub gap: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct SegmentedVisual {
    pub track_bg: Hsla,
    pub track_border: Option<(f32, Hsla)>,
    pub track_bottom_rule: Option<Hsla>,
    pub track_top_rim: Option<Hsla>,
    pub track_radius: f32,
    pub track_pad: f32,
    pub track_gap: f32,
    pub track_shadows: Vec<BoxShadow>,
    pub item_radius: f32,
    pub item_divider: Option<Hsla>,
    pub active_bg: Hsla,
    pub active_fg: Hsla,
    pub active_weight: FontWeight,
    pub active_border: Option<Hsla>,
    pub active_bottom_bar: Option<Hsla>,
    pub active_top_rim: Option<Hsla>,
    pub active_shadows: Vec<BoxShadow>,
    pub active_led: Option<Hsla>,
    pub inactive_fg: Hsla,
    pub hover_bg: Hsla,
    pub hover_fg: Hsla,
    pub editorial_inactive_pb: bool,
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
pub(crate) fn resolve_segment_metrics(
    size: NorelSegmentSize,
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
) -> SegmentMetrics {
    match size {
        NorelSegmentSize::XSmall => SegmentMetrics {
            item_height: 22.0,
            pad_x: 5.0,
            font_px: 11.0,
            icon_px: 12.0,
            gap: 3.0,
        },
        NorelSegmentSize::Small => SegmentMetrics {
            item_height: 24.0,
            pad_x: 6.0,
            font_px: 11.5,
            icon_px: 13.0,
            gap: 4.0,
        },
        NorelSegmentSize::Auto => {
            let density = scope
                .and_then(|s| s.density)
                .unwrap_or(preset.style.density);
            let h = match density {
                Density::Compact => 24.0,
                Density::Standard => 28.0,
                Density::Comfortable => 32.0,
            };
            SegmentMetrics {
                item_height: h,
                pad_x: 8.0,
                font_px: preset.style.typography.caption_px.clamp(11.5, 13.0),
                icon_px: (h * 0.48).clamp(12.0, 15.0),
                gap: 5.0,
            }
        }
        NorelSegmentSize::Medium => SegmentMetrics {
            item_height: 28.0,
            pad_x: 10.0,
            font_px: 12.5,
            icon_px: 14.0,
            gap: 5.0,
        },
        NorelSegmentSize::Large => SegmentMetrics {
            item_height: 34.0,
            pad_x: 14.0,
            font_px: 13.5,
            icon_px: 15.0,
            gap: 6.0,
        },
    }
}

fn resolve_specular_rim(style: &StyleSpec) -> Hsla {
    if style.specular_rim_alpha > 0.01 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha)
    } else if style.mode.is_dark() {
        color_with_alpha(RgbaColor::from_hex(0xE6_EE_FF), 0.18)
    } else {
        color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), 0.78)
    }
}

fn base_hairline_visual(style: &StyleSpec, accent: RgbaColor) -> SegmentedVisual {
    let c = &style.colors;
    SegmentedVisual {
        track_bg: rgba_to_hsla(c.surfaces.surface_container_lowest),
        track_border: Some((1.0, rgba_to_hsla(c.outline_variant))),
        track_bottom_rule: None,
        track_top_rim: None,
        track_radius: 4.0,
        track_pad: 2.0,
        track_gap: 2.0,
        track_shadows: Vec::new(),
        item_radius: 2.5,
        item_divider: None,
        active_bg: rgba_to_hsla(c.primary_container),
        active_fg: rgba_to_hsla(c.on_primary_container),
        active_weight: FontWeight::SEMIBOLD,
        active_border: Some(rgba_to_hsla(accent)),
        active_bottom_bar: None,
        active_top_rim: None,
        active_shadows: Vec::new(),
        active_led: None,
        inactive_fg: rgba_to_hsla(c.on_surface_muted),
        hover_bg: color_with_alpha(c.on_surface, 0.06),
        hover_fg: rgba_to_hsla(c.on_surface),
        editorial_inactive_pb: false,
    }
}

fn apply_glass_chassis_or_swiss(
    v: &mut SegmentedVisual,
    card_style: CardStyle,
    style: &StyleSpec,
    accent: RgbaColor,
    translucent: bool,
) {
    let c = &style.colors;
    let is_dark = style.mode.is_dark();
    let rim = resolve_specular_rim(style);
    let subtle = shadow_box_shadows(ShadowElevation::Subtle, is_dark);
    let border_a = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    match card_style {
        CardStyle::SpecularGlass => {
            v.track_bg = color_with_alpha(
                c.surfaces.surface_container_lowest,
                if translucent { 0.34 } else { 0.72 },
            );
            v.track_border = Some((1.0, color_with_alpha(c.outline_variant, border_a)));
            v.track_top_rim = Some(rim);
            v.track_radius = 10.0;
            v.item_radius = 8.0;
            v.active_bg =
                color_with_alpha(c.primary_container, if translucent { 0.80 } else { 1.0 });
            v.active_border = Some(color_with_alpha(accent, 0.68));
            v.active_top_rim = Some(rim);
            v.active_shadows = subtle;
            v.hover_bg = color_with_alpha(c.on_surface, 0.08);
        }
        CardStyle::BeveledChassis => {
            v.track_border = Some((1.0, rgba_to_hsla(c.outline)));
            v.track_top_rim = Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if is_dark { 0.36 } else { 0.14 },
            ));
            v.track_radius = 6.0;
            v.item_radius = 4.0;
            v.active_bg = rgba_to_hsla(c.surfaces.surface_container_high);
            v.active_fg = rgba_to_hsla(c.on_surface);
            v.active_border = Some(rgba_to_hsla(c.outline));
            v.active_top_rim = Some(rim);
            v.active_bottom_bar = Some(color_with_alpha(
                c.outline,
                if is_dark { 0.90 } else { 0.72 },
            ));
            v.active_shadows = subtle;
            v.active_led = Some(rgba_to_hsla(accent));
            v.hover_bg = color_with_alpha(c.on_surface, 0.07);
        }
        CardStyle::HardOffsetCard => {
            let outline = rgba_to_hsla(c.outline);
            v.track_bg = rgba_to_hsla(c.surfaces.surface);
            v.track_border = Some((2.0, outline));
            v.track_radius = 0.0;
            v.track_pad = 0.0;
            v.track_gap = 0.0;
            v.track_shadows = vec![hard_offset_box_shadow(2.0, outline)];
            v.item_radius = 0.0;
            v.item_divider = Some(outline);
            v.active_bg = rgba_to_hsla(c.inverse_surface);
            v.active_fg = rgba_to_hsla(c.inverse_on_surface);
            v.active_weight = FontWeight::BOLD;
            v.active_border = None;
            v.inactive_fg = rgba_to_hsla(c.on_surface);
            v.hover_bg = rgba_to_hsla(c.surfaces.surface_container_high);
        }
        _ => {}
    }
}

#[must_use]
pub(crate) fn resolve_segmented_visual(
    card_style: CardStyle,
    style: &StyleSpec,
    scope: Option<&NorelScope>,
    translucent: bool,
) -> SegmentedVisual {
    let c = &style.colors;
    let accent = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
    let mut v = base_hairline_visual(style, accent);

    match card_style {
        CardStyle::HairlineBox => {}
        CardStyle::BorderlessTonal => {
            v.track_bg = rgba_to_hsla(c.surfaces.surface_container_high);
            v.track_border = None;
            v.track_radius = style.radius.pill;
            v.track_pad = 3.0;
            v.item_radius = style.radius.pill;
            v.active_bg = rgba_to_hsla(c.secondary_container);
            v.active_fg = rgba_to_hsla(c.on_secondary_container);
            v.active_border = None;
        }
        CardStyle::EditorialRule => {
            v.track_bg = transparent_black();
            v.track_border = None;
            v.track_bottom_rule = Some(color_with_alpha(c.outline_variant, 0.45));
            v.track_radius = 0.0;
            v.track_pad = 0.0;
            v.track_gap = 4.0;
            v.item_radius = 0.0;
            v.active_bg = transparent_black();
            v.active_fg = rgba_to_hsla(c.on_surface);
            v.active_border = None;
            v.active_bottom_bar = Some(rgba_to_hsla(accent));
            v.hover_bg = transparent_black();
            v.editorial_inactive_pb = true;
        }
        CardStyle::SpecularGlass | CardStyle::BeveledChassis | CardStyle::HardOffsetCard => {
            apply_glass_chassis_or_swiss(&mut v, card_style, style, accent, translucent);
        }
    }

    if let Some(r) = scope.and_then(|s| s.radius_override) {
        let clamped = r.max(0.0);
        v.track_radius = clamped;
        v.item_radius = (clamped - 2.0).max(0.0);
    }
    v
}

#[cfg(test)]
mod tests {
    use norel_design::preset::DesignPreset;
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn segmented_visuals_morph_across_all_six_card_styles() {
        let base = DesignPreset::precision(ThemeMode::Dark);
        let hairline = resolve_segmented_visual(CardStyle::HairlineBox, &base.style, None, false);
        let tonal = resolve_segmented_visual(CardStyle::BorderlessTonal, &base.style, None, false);
        let editorial =
            resolve_segmented_visual(CardStyle::EditorialRule, &base.style, None, false);
        let glass = resolve_segmented_visual(CardStyle::SpecularGlass, &base.style, None, true);
        let chassis = resolve_segmented_visual(CardStyle::BeveledChassis, &base.style, None, false);
        let swiss = resolve_segmented_visual(CardStyle::HardOffsetCard, &base.style, None, false);

        assert!(hairline.track_border.is_some() && hairline.active_border.is_some());
        assert!(tonal.track_border.is_none() && tonal.track_radius > 100.0);
        assert!(editorial.track_bottom_rule.is_some() && editorial.active_bottom_bar.is_some());
        assert!(glass.track_top_rim.is_some() && glass.active_top_rim.is_some());
        assert!(chassis.active_led.is_some() && chassis.active_bottom_bar.is_some());
        assert!(
            swiss.track_radius.abs() < 1e-4
                && swiss.item_divider.is_some()
                && !swiss.track_shadows.is_empty()
        );
    }

    #[test]
    fn segment_metrics_follow_explicit_sizes_and_density() {
        let tactile = DesignPreset::tactile(ThemeMode::Light);
        assert_eq!(
            resolve_segment_metrics(NorelSegmentSize::XSmall, &tactile, None).item_height,
            22.0
        );
        assert_eq!(
            resolve_segment_metrics(NorelSegmentSize::Auto, &tactile, None).item_height,
            28.0
        );
        assert_eq!(
            resolve_segment_metrics(NorelSegmentSize::Large, &tactile, None).item_height,
            34.0
        );
    }
}
