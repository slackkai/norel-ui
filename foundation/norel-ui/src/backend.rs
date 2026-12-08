//! Single internal backend capability adapter isolating all GPUI backend feature flags.
//!
//! All other modules inside `norel-ui` query semantic capabilities through [`caps`],
//! [`prepare_backdrop_transition`], and [`wrap_transient_rounded_clip`] instead of branching on
//! backend Cargo features directly.

use gpui_kit::{
    AnyElement, Corners, IntoElement as _, ParentElement as _, Pixels, Styled as _, Window,
    WindowBackgroundAppearance, div,
};

/// Semantic capabilities of the compiled GPUI rendering backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BackendCaps {
    /// Canonical backend identifier (`"gpui-fast"` or `"gpui-pre"`).
    pub name: &'static str,
    /// Compact UI badge string (`"gpui-fast 0.1"` or `"gpui-pre 0.3"`).
    pub badge: &'static str,
    /// `true` when the backend supports shader-backed rounded overflow clipping.
    pub shader_rounded_clip: bool,
    /// `true` when transitioning to DWM Mica/MicaAlt requires an intermediate `Opaque` reset.
    pub needs_pre_backdrop_reset: bool,
    /// `true` when animated vector paths should use GPU SDF quads instead of `window.paint_path`.
    #[allow(dead_code)]
    pub avoids_animated_paint_path: bool,
}

/// Returns compile-time capabilities for the active GPUI backend.
#[must_use]
pub(crate) const fn caps() -> BackendCaps {
    #[cfg(feature = "backend-gpui-fast")]
    {
        BackendCaps {
            name: "gpui-fast",
            badge: "gpui-fast 0.1",
            shader_rounded_clip: true,
            needs_pre_backdrop_reset: false,
            avoids_animated_paint_path: true,
        }
    }

    #[cfg(not(feature = "backend-gpui-fast"))]
    {
        BackendCaps {
            name: "gpui-pre",
            badge: "gpui-pre 0.3",
            shader_rounded_clip: false,
            needs_pre_backdrop_reset: true,
            avoids_animated_paint_path: true,
        }
    }
}

/// Handles engine-specific DWM/WCA reset hygiene prior to setting `target`.
///
/// On `gpui-pre-windows 0.3.15`, switching directly from `Blurred` (Win10 WCA accent state 4)
/// to `MicaBackdrop`/`MicaAltBackdrop` leaves WCA active unless cleared via `Opaque` first.
pub(crate) fn prepare_backdrop_transition(window: &mut Window, target: WindowBackgroundAppearance) {
    if caps().needs_pre_backdrop_reset
        && matches!(
            target,
            WindowBackgroundAppearance::MicaBackdrop | WindowBackgroundAppearance::MicaAltBackdrop
        )
    {
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
    }
}

/// Mounts transient rounded overflow clipping only during active short-lived effects
/// when `caps().shader_rounded_clip` is true.
#[must_use]
pub(crate) fn wrap_transient_rounded_clip(
    layer: AnyElement,
    active: bool,
    corners: Option<Corners<Pixels>>,
    has_rounding: bool,
) -> AnyElement {
    if caps().shader_rounded_clip && active {
        let mut clip = div().absolute().inset_0().overflow_hidden();
        if let Some(c) = corners
            && has_rounding
        {
            clip = clip
                .rounded_tl(c.top_left)
                .rounded_tr(c.top_right)
                .rounded_br(c.bottom_right)
                .rounded_bl(c.bottom_left);
        }
        return clip.child(layer).into_any_element();
    }
    layer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_caps_are_internally_consistent() {
        let c = caps();
        assert!(c.avoids_animated_paint_path);
        assert_eq!(c.shader_rounded_clip, gpui_kit::GPUI_FAST);
        assert_eq!(c.needs_pre_backdrop_reset, !gpui_kit::GPUI_FAST);
        if gpui_kit::GPUI_FAST {
            assert_eq!(c.name, "gpui-fast");
            assert_eq!(c.badge, "gpui-fast 0.1");
        } else {
            assert_eq!(c.name, "gpui-pre");
            assert_eq!(c.badge, "gpui-pre 0.3");
        }
    }
}
