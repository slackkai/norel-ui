//! Six-paradigm visual token resolution for [`crate::switch::NorelSwitch`].
//!
//! Covers `MechanicalCompact`, `MaterialElastic`, `EditorialInk`, `FrostedGlass`,
//! `HardwareRocker` (Tactile beveled rocker with 5px signal LED), and `BrutalistToggle`
//! (Swiss 0px 2px-bordered square block with hard offset shadow).

use gpui_kit::{App, BoxShadow, Hsla, point, px, transparent_black};
use norel_design::color::RgbaColor;
use norel_design::preset::DesignPreset;
use norel_design::spec::{SurfaceLevel, SwitchStyle};

use crate::theme_bridge::{
    active_backdrop_status, active_surface_bg, color_with_alpha, hard_offset_box_shadow,
    rgba_to_hsla,
};

pub(crate) struct SwitchVisuals {
    pub track_bg: Hsla,
    pub track_border: Hsla,
    pub track_shadows: Vec<BoxShadow>,
    pub thumb_bg: Hsla,
    pub thumb_border: Option<Hsla>,
    pub specular_rim: Option<Hsla>,
    pub thumb_rim: Option<Hsla>,
    pub thumb_shadows: Vec<BoxShadow>,
    pub led_dot: Option<(Hsla, Option<BoxShadow>)>,
}

pub(crate) fn resolve_switch_visuals(
    style: SwitchStyle,
    checked: bool,
    accent: RgbaColor,
    preset: &DesignPreset,
    cx: &App,
) -> SwitchVisuals {
    match style {
        SwitchStyle::FrostedGlass => frosted_glass_visuals(checked, accent, preset, cx),
        SwitchStyle::HardwareRocker => hardware_rocker_visuals(checked, accent, preset),
        SwitchStyle::BrutalistToggle => brutalist_toggle_visuals(checked, accent, preset),
        SwitchStyle::EditorialInk => {
            let c = &preset.style.colors;
            SwitchVisuals {
                track_bg: if checked {
                    color_with_alpha(accent, 0.12)
                } else {
                    transparent_black()
                },
                track_border: rgba_to_hsla(if checked { accent } else { c.outline }),
                track_shadows: Vec::new(),
                thumb_bg: rgba_to_hsla(if checked { accent } else { c.on_surface_muted }),
                thumb_border: None,
                specular_rim: None,
                thumb_rim: None,
                thumb_shadows: Vec::new(),
                led_dot: None,
            }
        }
        SwitchStyle::MechanicalCompact | SwitchStyle::MaterialElastic => {
            let c = &preset.style.colors;
            let off = if style == SwitchStyle::MaterialElastic {
                c.outline
            } else {
                c.on_surface_muted
            };
            let bg = if checked {
                accent
            } else {
                c.surfaces.surface_container_highest
            };
            SwitchVisuals {
                track_bg: rgba_to_hsla(bg),
                track_border: rgba_to_hsla(if checked { accent } else { c.outline }),
                track_shadows: Vec::new(),
                thumb_bg: rgba_to_hsla(if checked { c.on_primary } else { off }),
                thumb_border: None,
                specular_rim: None,
                thumb_rim: None,
                thumb_shadows: Vec::new(),
                led_dot: None,
            }
        }
    }
}

fn frosted_glass_visuals(
    checked: bool,
    accent: RgbaColor,
    preset: &DesignPreset,
    cx: &App,
) -> SwitchVisuals {
    let is_dark = preset.style.mode.is_dark();
    let translucent = active_backdrop_status(cx).0.is_translucent();
    let rim_a = if preset.style.specular_rim_alpha > 0.01 {
        preset.style.specular_rim_alpha
    } else if is_dark {
        0.24
    } else {
        0.78
    };
    let track_bg = if checked {
        color_with_alpha(accent, if translucent { 0.80 } else { 0.94 })
    } else {
        rgba_to_hsla(active_surface_bg(SurfaceLevel::High, cx))
    };
    let track_border = if checked {
        color_with_alpha(accent, 0.95)
    } else {
        color_with_alpha(
            preset.style.colors.outline,
            if translucent { 0.55 } else { 0.90 },
        )
    };
    let pearl = RgbaColor::from_hex(if checked || !is_dark {
        0xFF_FF_FF
    } else {
        0xE2_E9_F7
    });
    let (s_color, s_y, s_blur, s_spread) = if checked {
        (color_with_alpha(accent, 0.52), 0.0, 8.0, 1.0)
    } else {
        let a = if is_dark { 0.30 } else { 0.16 };
        (
            color_with_alpha(RgbaColor::from_hex(0x00_00_00), a),
            1.0,
            3.0,
            0.0,
        )
    };
    let shadow = BoxShadow {
        color: s_color,
        offset: point(px(0.0), px(s_y)),
        blur_radius: px(s_blur),
        spread_radius: px(s_spread),
        inset: false,
    };
    SwitchVisuals {
        track_bg,
        track_border,
        track_shadows: Vec::new(),
        thumb_bg: rgba_to_hsla(pearl),
        thumb_border: None,
        specular_rim: Some(color_with_alpha(preset.style.specular_rim_color, rim_a)),
        thumb_rim: None,
        thumb_shadows: vec![shadow],
        led_dot: None,
    }
}

fn hardware_rocker_visuals(
    checked: bool,
    accent: RgbaColor,
    preset: &DesignPreset,
) -> SwitchVisuals {
    let c = &preset.style.colors;
    let is_dark = preset.style.mode.is_dark();
    let track_shadow_top = color_with_alpha(
        RgbaColor::from_hex(0x0B_0C_0F),
        if is_dark { 0.45 } else { 0.18 },
    );
    let thumb_bg = if is_dark {
        c.surfaces.surface_container_high
    } else {
        c.surfaces.surface_container_highest
    };
    let thumb_rim = color_with_alpha(
        RgbaColor::from_hex(0xFF_FF_FF),
        if is_dark { 0.18 } else { 0.85 },
    );
    let thumb_lip = BoxShadow {
        color: color_with_alpha(
            RgbaColor::from_hex(0x0A_0B_0E),
            if is_dark { 0.52 } else { 0.24 },
        ),
        offset: point(px(0.0), px(1.0)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: false,
    };
    let led = if checked {
        let glow = BoxShadow {
            color: color_with_alpha(accent, 0.55),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(4.0),
            spread_radius: px(0.5),
            inset: false,
        };
        (rgba_to_hsla(accent), Some(glow))
    } else {
        (color_with_alpha(c.on_surface_muted, 0.35), None)
    };
    SwitchVisuals {
        track_bg: rgba_to_hsla(c.surfaces.surface_container_lowest),
        track_border: rgba_to_hsla(c.outline),
        track_shadows: Vec::new(),
        thumb_bg: rgba_to_hsla(thumb_bg),
        thumb_border: Some(rgba_to_hsla(c.outline)),
        specular_rim: Some(track_shadow_top),
        thumb_rim: Some(thumb_rim),
        thumb_shadows: vec![thumb_lip],
        led_dot: Some(led),
    }
}

fn brutalist_toggle_visuals(
    checked: bool,
    accent: RgbaColor,
    preset: &DesignPreset,
) -> SwitchVisuals {
    let c = &preset.style.colors;
    let outline = rgba_to_hsla(c.outline);
    let track_bg = rgba_to_hsla(if checked { accent } else { c.surfaces.surface });
    let thumb_bg = rgba_to_hsla(if checked { c.on_primary } else { c.on_surface });
    SwitchVisuals {
        track_bg,
        track_border: outline,
        track_shadows: vec![hard_offset_box_shadow(2.0, outline)],
        thumb_bg,
        thumb_border: Some(outline),
        specular_rim: None,
        thumb_rim: None,
        thumb_shadows: Vec::new(),
        led_dot: None,
    }
}
