//! GPUI adaptation layer for the Norel Design System.
//!
//! Responsibilities:
//! - Dual-backend selection (`backend-gpui-fast` default vs `backend-gpui-pre`, strictly mutually
//!   exclusive and free of `syntect`);
//! - [`NorelRoot`] mounting real upstream `gpui-base::Root` + `Dialog` / `Sheet` (with scroll-bleed
//!   guard) / `NotificationList`;
//! - [`init_norel_ui`] and [`apply_design_preset`] projecting all 6 channels (Global state,
//!   `reduce_motion`, `ThemeColor`, Geometry, CJK+Latin Typography, and `Theme::motion`) into
//!   upstream `gpui-component::Theme`;
//! - Curated Norel primitives ([`NorelSurface`], [`NorelNavRail`], [`NorelTitlebar`]) and the
//!   end-to-end [`MiniWorkbench`] application pattern.

#![forbid(unsafe_code)]

extern crate gpui_kit as gpui;

#[cfg(all(feature = "backend-gpui-fast", feature = "backend-gpui-pre"))]
compile_error!(
    "Features `backend-gpui-fast` and `backend-gpui-pre` are mutually exclusive; enable only one."
);

#[cfg(not(any(feature = "backend-gpui-fast", feature = "backend-gpui-pre")))]
compile_error!("Enable either `backend-gpui-fast` (default) or `backend-gpui-pre`.");

pub mod expand;
pub mod feedback;
mod feedback_geom;
pub mod nav_rail;
mod nav_rail_items;
mod nav_rail_motion;
pub mod patterns;
pub mod root;
pub mod stable_slot;
pub mod surface;
pub mod switch;
mod switch_physics;
pub mod theme_bridge;
mod theme_colors;
pub mod titlebar;
pub mod upstream;
pub mod windows_manifest;

pub use gpui_kit;
pub use norel_design;

pub use expand::NorelExpand;
pub use feedback::NorelFeedbackLayer;
pub use nav_rail::{NorelNavItem, NorelNavRail};
pub use patterns::{
    AgentMode, ChatAgentPattern, FileBrowserPattern, FileSortKey, KnowledgeMode, KnowledgePattern,
    MiniWorkbench, NARROW_PATTERN_BREAKPOINT_PX, SettingsCategory, SettingsPattern, SortDirection,
    WIDE_AUX_BREAKPOINT_PX, is_narrow_stage, is_wide_aux_stage,
};
pub use root::NorelRoot;
pub use stable_slot::{NorelStableSlot, StableAlign};
pub use surface::NorelSurface;
pub use switch::NorelSwitch;
pub use theme_bridge::{
    NorelDesignState, active_design_preset, apply_design_preset, build_motion_tokens,
    color_with_alpha, density_control_size, init_norel_ui, map_reduce_motion, norel_mono_font,
    norel_ui_font, rgba_to_hsla, shadow_box_shadows,
};
pub use titlebar::{NorelTitlebar, frameless_window_options};
pub use windows_manifest::{WINDOWS_MANIFEST_XML, windows_manifest_xml};

/// Returns `true` when compiled against the default `gpui-fast` backend.
#[must_use]
pub const fn is_gpui_fast() -> bool {
    gpui_kit::GPUI_FAST
}

/// Canonical backend identifier string (`"gpui-fast"` or `"gpui-pre"`).
#[must_use]
pub const fn active_backend_name() -> &'static str {
    if is_gpui_fast() {
        "gpui-fast"
    } else {
        "gpui-pre"
    }
}

/// Compact UI badge string describing the compiled GPUI backend and version.
#[must_use]
pub const fn active_backend_badge() -> &'static str {
    if is_gpui_fast() {
        "gpui-fast 0.1"
    } else {
        "gpui-pre 0.3"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_flags_match_active_feature() {
        #[cfg(feature = "backend-gpui-fast")]
        {
            assert!(is_gpui_fast());
            assert_eq!(active_backend_name(), "gpui-fast");
            assert_eq!(active_backend_badge(), "gpui-fast 0.1");
        }
        #[cfg(feature = "backend-gpui-pre")]
        {
            assert!(!is_gpui_fast());
            assert_eq!(active_backend_name(), "gpui-pre");
            assert_eq!(active_backend_badge(), "gpui-pre 0.3");
        }
    }
}
