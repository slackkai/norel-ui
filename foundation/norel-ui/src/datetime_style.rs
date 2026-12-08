//! Pure eight-language card tokens for [`crate::datetime::NorelCalendarFrame`] and the nulled
//! upstream `TimeField` chrome used by [`crate::datetime::NorelTimeField`] (zero `PresetId`).

use gpui_kit::component::Size;
use gpui_kit::{Hsla, StyleRefinement, Styled as _, px, transparent_black};
use norel_design::pal::BackdropCapability;
use norel_design::spec::{FeedbackSpec, NorelScope, StyleSpec};

use crate::extras_style::{card_inset_px, card_surface_visual};
use crate::surface_style::SurfaceVisual;
use crate::theme_bridge::rgba_to_hsla;

/// Resolved card chrome for the calendar frame (shared `NorelSurface` pipeline).
pub(crate) struct CalendarFrameVisual {
    pub surface: SurfaceVisual,
    /// Card padding: the concentric structural inset, never tighter than `spacing.sm`.
    pub inset_px: f32,
    pub mono: bool,
    pub caption_fg: Hsla,
    pub title_serif: bool,
}

/// Resolves the eight-language calendar card (`HardOffset`, `SoftSculpted`, `SpecularGlass`,
/// `BeveledChassis`, `EditorialRule`, `HairlineBox`, `BorderlessTonal`).
pub(crate) fn resolve_calendar_frame_visual(
    style: &StyleSpec,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> CalendarFrameVisual {
    let surface = card_surface_visual(style, feedback, scope, backdrop);
    let inset_px = card_inset_px(&surface).max(style.spacing.sm);
    CalendarFrameVisual {
        surface,
        inset_px,
        mono: style.use_mono_ui,
        caption_fg: rgba_to_hsla(style.colors.on_surface_muted),
        title_serif: style.use_serif_headings,
    }
}

/// Style refined into upstream `TimeField` (which has no `appearance()`): removes its own
/// border, radius, fill and focus shadow so the shared picker frame owns all chrome, and tops up
/// the leading inset (upstream pads only `px_1`, `DatePicker` pads `input_px`) so date and time
/// triggers start their text on the same column.
pub(crate) fn time_field_null_style(size: Size) -> StyleRefinement {
    let lead = (size.input_px() - px(4.0)).max(px(0.0));
    StyleRefinement::default()
        .border_0()
        .rounded(px(0.0))
        .bg(transparent_black())
        .shadow(Vec::new())
        .pl(lead)
}

#[cfg(test)]
mod tests {
    use gpui_kit::{AbsoluteLength, DefiniteLength, Fill};
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;
    use crate::surface_style::BorderKind;

    fn visual(pid: PresetId, mode: ThemeMode) -> (DesignPreset, CalendarFrameVisual) {
        let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
        let mut cfg = DesignConfig::for_preset(pid);
        cfg.mode = mode;
        if pid == PresetId::Tonal {
            cfg.seed = SeedColor::Indigo;
        }
        let p = DesignPreset::resolve(cfg, caps);
        let v = resolve_calendar_frame_visual(
            &p.style,
            &p.feedback,
            NorelScope::new(),
            BackdropCapability::Mica,
        );
        (p, v)
    }

    #[test]
    fn calendar_frame_resolves_all_eight_presets_per_card_language() {
        assert_eq!(PresetId::ALL.len(), 8);
        for pid in PresetId::ALL {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let (p, v) = visual(pid, mode);
                assert!(v.inset_px >= p.style.spacing.sm);
                assert!(v.inset_px >= card_inset_px(&v.surface));
                assert_eq!(v.mono, p.style.use_mono_ui);
                assert_eq!(v.title_serif, p.style.use_serif_headings);
                assert_eq!(v.caption_fg, rgba_to_hsla(p.style.colors.on_surface_muted));
                match pid {
                    PresetId::Swiss => {
                        assert_eq!(v.surface.border_kind, BorderKind::Full2);
                        assert_eq!(v.surface.shadows.len(), 1);
                        assert_eq!(v.surface.shadows[0].blur_radius, px(0.0));
                        assert_eq!(v.surface.bg.a, 255);
                        assert!(v.surface.radius.abs() < 1e-6);
                    }
                    PresetId::Ceramic => assert!(v.surface.shadows.len() >= 2),
                    PresetId::Paper => {
                        assert_eq!(v.surface.border_kind, BorderKind::TopBottomOnly);
                        assert!(v.title_serif);
                    }
                    PresetId::Terminal => assert!(v.mono),
                    PresetId::Tonal => assert_eq!(v.surface.border_kind, BorderKind::None),
                    PresetId::Atmosphere => assert!(v.surface.specular_rim_color.is_some()),
                    PresetId::Tactile => assert!(v.surface.bottom_bevel_color.is_some()),
                    PresetId::Precision => {
                        assert_eq!(v.surface.border_kind, BorderKind::Full1);
                        assert!(!v.mono);
                    }
                }
            }
        }
    }

    #[test]
    fn time_field_null_style_strips_border_radius_fill_and_shadow() {
        let s = time_field_null_style(Size::Large);
        let zero = AbsoluteLength::Pixels(px(0.0));
        assert_eq!(s.border_widths.top, Some(zero));
        assert_eq!(s.border_widths.left, Some(zero));
        assert_eq!(s.corner_radii.top_left, Some(zero));
        assert_eq!(s.corner_radii.bottom_right, Some(zero));
        assert!(matches!(s.background, Some(Fill::Color(_))));
        assert!(s.box_shadow.as_ref().is_some_and(Vec::is_empty));
        let lead = |sz: Size| time_field_null_style(sz).padding.left;
        let want = |v: f32| Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(px(v))));
        assert_eq!(lead(Size::Large), want(8.0));
        assert_eq!(lead(Size::Medium), want(6.0));
        assert_eq!(lead(Size::XSmall), want(0.0));
    }
}
