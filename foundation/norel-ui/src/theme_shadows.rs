//! Shadow elevation physics for Norel surfaces, floating islands, and overlays.
//!
//! Projects [`ShadowElevation`] rungs into GPUI [`BoxShadow`] stacks, including the dual-layer
//! warm ambient + top-edge inset glaze stack for [`ShadowElevation::SoftSculpted`].

use gpui_kit::{BoxShadow, Hsla, point, px};
use norel_design::color::RgbaColor;
use norel_design::spec::{ShadowElevation, StyleSpec};

use super::{color_with_alpha, rgba_to_hsla};

const WARM_UMBER: RgbaColor = RgbaColor::from_hex(0x3B_2F_25);
const PURE_BLACK: RgbaColor = RgbaColor::from_hex(0x00_00_00);
const PURE_WHITE: RgbaColor = RgbaColor::from_hex(0xFF_FF_FF);
const WARM_GLAZE_DARK: RgbaColor = RgbaColor::from_hex(0xFF_F6_EA);

/// Returns a crisp zero-blur neo-brutalist offset shadow (`offset(offset_px, offset_px)`).
#[must_use]
pub fn hard_offset_box_shadow(offset_px: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(offset_px), px(offset_px)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

/// Maps a [`ShadowElevation`] rung into GPUI [`BoxShadow`] layers.
#[must_use]
pub fn shadow_box_shadows(elevation: ShadowElevation, is_dark: bool) -> Vec<BoxShadow> {
    let scale = if is_dark { 1.45 } else { 1.0 };
    let layer = |alpha: f32, y: f32, blur: f32| BoxShadow {
        color: color_with_alpha(PURE_BLACK, alpha * scale),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.0),
        inset: false,
    };
    match elevation {
        ShadowElevation::None => Vec::new(),
        ShadowElevation::Subtle => vec![layer(0.08, 2.0, 8.0)],
        ShadowElevation::Medium => vec![layer(0.14, 4.0, 14.0), layer(0.06, 1.0, 3.0)],
        ShadowElevation::Floating => vec![layer(0.22, 12.0, 30.0), layer(0.10, 2.0, 6.0)],
        ShadowElevation::HardOffset => {
            let color = if is_dark {
                color_with_alpha(RgbaColor::from_hex(0xD8_D8_D2), 0.88)
            } else {
                rgba_to_hsla(RgbaColor::from_hex(0x0E_0E_10))
            };
            vec![hard_offset_box_shadow(3.0, color)]
        }
        ShadowElevation::SoftSculpted => soft_sculpted_card_shadows(is_dark),
    }
}

/// Returns the 4-layer `SoftSculpted` overlay shadow stack (contact + warm ambient + top-edge
/// inset glaze highlight + deep diffuse floating layer).
#[must_use]
pub fn soft_sculpted_overlay_shadows(is_dark: bool) -> Vec<BoxShadow> {
    let mut layers = soft_sculpted_card_shadows(is_dark);
    let (diffuse_rgb, diffuse_alpha) = if is_dark {
        (PURE_BLACK, 0.45)
    } else {
        (WARM_UMBER, 0.10)
    };
    layers.push(BoxShadow {
        color: color_with_alpha(diffuse_rgb, diffuse_alpha),
        offset: point(px(0.0), px(18.0)),
        blur_radius: px(44.0),
        spread_radius: px(-6.0),
        inset: false,
    });
    layers
}

/// Returns the shadow stack for a `FloatingIsland` stage or inspector island:
/// projects `SoftSculpted` when `style.card_shadow == ShadowElevation::SoftSculpted`,
/// otherwise `Subtle`.
#[must_use]
pub fn island_box_shadows(style: &StyleSpec) -> Vec<BoxShadow> {
    let elevation = if style.card_shadow == ShadowElevation::SoftSculpted {
        ShadowElevation::SoftSculpted
    } else {
        ShadowElevation::Subtle
    };
    shadow_box_shadows(elevation, style.mode.is_dark())
}

fn soft_sculpted_card_shadows(is_dark: bool) -> Vec<BoxShadow> {
    if is_dark {
        vec![
            BoxShadow {
                color: color_with_alpha(PURE_BLACK, 0.40),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: color_with_alpha(PURE_BLACK, 0.32),
                offset: point(px(0.0), px(8.0)),
                blur_radius: px(22.0),
                spread_radius: px(-2.0),
                inset: false,
            },
            BoxShadow {
                color: color_with_alpha(WARM_GLAZE_DARK, 0.07),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.0),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    } else {
        vec![
            BoxShadow {
                color: color_with_alpha(WARM_UMBER, 0.10),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: color_with_alpha(WARM_UMBER, 0.08),
                offset: point(px(0.0), px(6.0)),
                blur_radius: px(18.0),
                spread_radius: px(-2.0),
                inset: false,
            },
            BoxShadow {
                color: color_with_alpha(PURE_WHITE, 0.70),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.0),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }
}
