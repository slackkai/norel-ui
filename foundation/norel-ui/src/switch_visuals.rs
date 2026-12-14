//! Six-paradigm visual token resolution for [`crate::switch::NorelSwitch`].
//!
//! Covers `MechanicalCompact`, `MaterialElastic`, `EditorialInk`, `FrostedGlass`,
//! `HardwareRocker` (Tactile beveled rocker with 5px signal LED), and `BrutalistToggle`
//! (Swiss 0px 2px-bordered square block with hard offset shadow).

use gpui_kit::base::{SwitchThumb, SwitchTrack};
use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    BoxShadow, ElementId, Hsla, IntoElement, ParentElement as _, Styled as _, div, point,
    prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::color::RgbaColor;
use norel_design::preset::DesignPreset;
use norel_design::spec::{SurfaceLevel, SwitchStyle};

use crate::scope::ScopedDesign;
use crate::switch_physics::{SwitchGeometry, SwitchThumbMetrics, switch_geometry};
use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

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
    resolved: &ScopedDesign<'_>,
) -> SwitchVisuals {
    let preset = resolved.preset();
    match style {
        SwitchStyle::FrostedGlass => frosted_glass_visuals(checked, accent, resolved),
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
    resolved: &ScopedDesign<'_>,
) -> SwitchVisuals {
    let preset = resolved.preset();
    let is_dark = preset.style.mode.is_dark();
    let translucent = resolved.backdrop().is_translucent();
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
        rgba_to_hsla(resolved.surface_bg(SurfaceLevel::High))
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_switch_track(
    id: &ElementId,
    checked: bool,
    disabled: bool,
    is_focused: bool,
    is_rtl: bool,
    metrics: SwitchThumbMetrics,
    style: SwitchStyle,
    accent: RgbaColor,
    show_focus_ring: bool,
    focus_ring_color: Hsla,
    focus_ring_shadows: Vec<BoxShadow>,
    visuals: SwitchVisuals,
) -> impl IntoElement + use<> {
    let geom = switch_geometry(style);
    let SwitchVisuals {
        track_bg,
        track_border,
        mut track_shadows,
        thumb_bg,
        thumb_border,
        specular_rim,
        thumb_rim,
        thumb_shadows,
        led_dot,
    } = visuals;

    let (inner_w, inner_h) = (
        geom.track_w - geom.border_w * 2.0,
        geom.track_h - geom.border_w * 2.0,
    );
    let thumb_x = if is_rtl {
        (inner_w - metrics.left_px - metrics.width_px).max(0.0)
    } else {
        metrics.left_px
    };
    let thumb_y = ((inner_h - metrics.height_px) * 0.5).max(0.0);

    let thumb = build_switch_thumb(
        checked,
        disabled,
        style,
        metrics,
        geom,
        thumb_bg,
        thumb_border,
        thumb_rim,
        thumb_shadows,
        led_dot,
        accent,
        thumb_x,
        thumb_y,
    );
    track_shadows.extend(focus_ring_shadows);

    SwitchTrack::new((id.clone(), "track"))
        .checked(checked)
        .disabled(disabled)
        .relative()
        .flex_shrink_0()
        .w(px(geom.track_w))
        .h(px(geom.track_h))
        .rounded(px(geom.track_radius))
        .border(px(geom.border_w))
        .border_color(if is_focused && show_focus_ring {
            focus_ring_color
        } else {
            track_border
        })
        .bg(track_bg)
        .when(!track_shadows.is_empty(), |this| this.shadow(track_shadows))
        .when(disabled, |this| this.opacity(0.5))
        .when_some(specular_rim, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(geom.track_radius))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .child(thumb)
}

#[allow(clippy::too_many_arguments)]
fn build_switch_thumb(
    checked: bool,
    disabled: bool,
    style: SwitchStyle,
    metrics: SwitchThumbMetrics,
    geom: SwitchGeometry,
    thumb_bg: Hsla,
    thumb_border: Option<Hsla>,
    thumb_rim: Option<Hsla>,
    thumb_shadows: Vec<BoxShadow>,
    led_dot: Option<(Hsla, Option<BoxShadow>)>,
    accent: RgbaColor,
    thumb_x: f32,
    thumb_y: f32,
) -> impl IntoElement + use<> {
    SwitchThumb::new(checked)
        .disabled(disabled)
        .absolute()
        .left(px(thumb_x))
        .top(px(thumb_y))
        .w(px(metrics.width_px))
        .h(px(metrics.height_px))
        .rounded(px(geom.thumb_radius))
        .bg(thumb_bg)
        .when_some(thumb_border, |this, border| {
            this.border_1().border_color(border)
        })
        .when(!thumb_shadows.is_empty(), |this| this.shadow(thumb_shadows))
        .flex()
        .items_center()
        .justify_center()
        .when_some(thumb_rim, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px((geom.thumb_radius - 1.0).max(0.0)))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .when_some(led_dot, |this, (led_color, led_glow)| {
            this.child(
                div()
                    .w(px(5.0))
                    .h(px(5.0))
                    .rounded(px(999.0))
                    .bg(led_color)
                    .when_some(led_glow, |d, glow| d.shadow(vec![glow])),
            )
        })
        .when(
            style == SwitchStyle::MaterialElastic && metrics.check_opacity > 0.05,
            |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(13.0))
                        .text_color(rgba_to_hsla(accent).alpha(metrics.check_opacity)),
                )
            },
        )
}
