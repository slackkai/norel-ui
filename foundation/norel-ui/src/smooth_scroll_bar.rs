//! Slim overlay vertical scrollbar policy, geometry metrics, and builder helpers for
//! [`crate::smooth_scroll::NorelSmoothScroll`] and standalone scroll containers.

use gpui_kit::component::scroll::{Scrollbar, ScrollbarHandle, ScrollbarMode};
use gpui_kit::{px, transparent_black};
use norel_design::spec::{BorderStyle, StyleSpec};

/// Overlay scrollbar reveal policy for [`crate::smooth_scroll::NorelSmoothScroll`] and
/// [`norel_slim_scrollbar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollbarVisibility {
    /// Slim overlay that gently reveals while scrolling, then fades away (recommended).
    #[default]
    Auto,
    /// Reveal only while scrolling.
    Scrolling,
    /// Reveal while the pointer hovers the scroll area.
    Hover,
    /// Always painted (still slim).
    Always,
    /// Never painted; wheel / trackpad scrolling keeps working (narrow icon rails).
    Hidden,
}

impl ScrollbarVisibility {
    /// Upstream [`ScrollbarMode`] for this policy (`None` = do not mount a scrollbar).
    #[must_use]
    pub const fn mode(self) -> Option<ScrollbarMode> {
        match self {
            Self::Auto | Self::Scrolling => Some(ScrollbarMode::Scrolling),
            Self::Hover => Some(ScrollbarMode::Hover),
            Self::Always => Some(ScrollbarMode::Always),
            Self::Hidden => None,
        }
    }

    /// Rail / sidebar policy: narrow icon rails (`<= 110px`: 80px Tonal, 52–56px collapsed)
    /// never paint a scrollbar over their pills; wider rails use slim scroll-only reveal.
    #[must_use]
    pub fn for_rail_width(target_width_px: f32) -> Self {
        if target_width_px <= 110.0 {
            Self::Hidden
        } else {
            Self::Scrolling
        }
    }
}

/// Slim overlay scrollbar geometry in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlimScrollbarMetrics {
    /// Transparent hit-track width.
    pub track_width: f32,
    /// Resting thumb width.
    pub thumb_width: f32,
    /// Hovered / dragged thumb width.
    pub thumb_hover_width: f32,
    /// Thumb inset from the track's outer edge.
    pub inset: f32,
    /// Thumb corner radius (`999` capsule, `0` for Swiss `BoldInk` coherence).
    pub radius: f32,
}

/// Resolves slim scrollbar geometry for the active preset.
#[must_use]
pub fn slim_scrollbar_metrics(style: &StyleSpec) -> SlimScrollbarMetrics {
    SlimScrollbarMetrics {
        track_width: 8.0,
        thumb_width: 3.5,
        thumb_hover_width: 5.5,
        inset: 2.0,
        radius: if style.border_style == BorderStyle::BoldInk {
            0.0
        } else {
            999.0
        },
    }
}

/// Builds a slim, quiet overlay vertical [`Scrollbar`] for any scroll handle (plain
/// [`gpui_kit::ScrollHandle`], `UniformListScrollHandle`, virtual lists). Returns `None` for
/// [`ScrollbarVisibility::Hidden`]. Thumb colors follow the theme's `scrollbar_thumb` tokens.
///
/// `#[track_caller]`: the default scrollbar id is the caller's location (chain `.id(..)` for
/// loop-rendered lists).
#[must_use]
#[track_caller]
pub fn norel_slim_scrollbar<H: ScrollbarHandle + Clone>(
    handle: &H,
    visibility: ScrollbarVisibility,
    style: &StyleSpec,
) -> Option<Scrollbar> {
    norel_slim_scrollbar_with_metrics(handle, visibility, slim_scrollbar_metrics(style))
}

#[must_use]
#[track_caller]
pub(super) fn norel_slim_scrollbar_with_metrics<H: ScrollbarHandle + Clone>(
    handle: &H,
    visibility: ScrollbarVisibility,
    m: SlimScrollbarMetrics,
) -> Option<Scrollbar> {
    let mode = visibility.mode()?;
    let clear = transparent_black();
    let sb = Scrollbar::vertical(handle).mode(mode).styles(|s| {
        s.track(|t| t.width(px(m.track_width)).bg(clear).border_color(clear))
            .track_hover(|t| t.bg(clear).border_color(clear))
            .track_active(|t| t.bg(clear).border_color(clear))
            .thumb(|t| {
                t.width(px(m.thumb_width))
                    .inset(px(m.inset))
                    .radius(px(m.radius))
                    .min_length(px(32.0))
            })
            .thumb_hover(|t| {
                t.width(px(m.thumb_hover_width))
                    .inset(px(m.inset))
                    .radius(px(m.radius))
            })
            .thumb_active(|t| {
                t.width(px(m.thumb_hover_width))
                    .inset(px(m.inset))
                    .radius(px(m.radius))
            })
    });
    Some(sb)
}
