//! Shared eight-language trigger frame resolver and renderer for [`crate::picker::NorelSelect`]
//! and [`crate::picker::NorelCombobox`], reusing [`crate::input_frame_style`].

use gpui_kit::component::Size;
use gpui_kit::{
    Div, Hsla, IntoElement, ParentElement as _, Refineable as _, StyleRefinement, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::pal::BackdropCapability;
use norel_design::spec::{InputStyle, NorelScope, StyleSpec};

use crate::input_frame_style::{FrameBorder, InputFrameVisual, resolve_input_frame_visual};
use crate::theme_bridge::rgba_to_hsla;

/// Resolves the eight-language trigger frame tokens for `NorelSelect` / `NorelCombobox`,
/// enforcing opaque backgrounds whenever a hard-offset shadow is active.
#[must_use]
pub(crate) fn resolve_picker_visual(
    style: &StyleSpec,
    input_style: InputStyle,
    focused: bool,
    size: Size,
    scope: NorelScope,
    effective_backdrop: BackdropCapability,
) -> InputFrameVisual {
    let mut visual =
        resolve_input_frame_visual(style, input_style, focused, size, scope, effective_backdrop);
    if input_style == InputStyle::BoldGridBox || !visual.shadows.is_empty() {
        visual.bg = visual.bg.map(|bg| bg.with_alpha(255));
    }
    visual
}

/// Paints the shared eight-language outer input frame (`CrispBox`, `FilledPill`, `UnderlineRule`,
/// `GlassField`, `RecessedWell`, `BoldGridBox`) around a borderless upstream picker trigger.
#[must_use]
pub(crate) fn render_picker_frame(
    visual: InputFrameVisual,
    fg: Hsla,
    disabled: bool,
    style: StyleRefinement,
    inner: impl IntoElement,
) -> Div {
    let sheen_radius = (visual.radius_px - 1.0).max(0.0);
    let has_overlay = visual.top_sheen.is_some() || visual.bottom_sheen.is_some();

    let mut frame = div()
        .when(has_overlay, |this| this.relative())
        .flex()
        .items_center()
        .w_full()
        .min_w(px(0.0))
        .rounded(px(visual.radius_px))
        .text_color(fg)
        .when_some(visual.bg, |this, bg| this.bg(rgba_to_hsla(bg)))
        .when(visual.extra_px > 0.0, |this| this.px(px(visual.extra_px)))
        .when(!visual.shadows.is_empty(), |this| {
            this.shadow(visual.shadows)
        })
        .when(disabled, |this| this.opacity(0.62));

    frame = match visual.border {
        FrameBorder::All1(color) => frame.border_1().border_color(color),
        FrameBorder::All2(color) => frame.border_2().border_color(color),
        FrameBorder::BottomOnly {
            thickness_px,
            pad_bottom_px,
            color,
        } => frame
            .when(thickness_px > 1.5, |this| this.border_b_2())
            .when(thickness_px <= 1.5, |this| this.border_b_1())
            .pb(px(pad_bottom_px))
            .border_color(color),
    };

    frame.style().refine(&style);
    frame
        .child(div().flex_1().min_w(px(0.0)).w_full().child(inner))
        .when_some(visual.top_sheen, |this, sheen| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(sheen_radius))
                    .border_t_1()
                    .border_color(sheen),
            )
        })
        .when_some(visual.bottom_sheen, |this, sheen| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(sheen_radius))
                    .border_b_1()
                    .border_color(sheen),
            )
        })
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px};
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn picker_visual_covers_all_eight_presets_and_opaque_hard_offset_guard() {
        assert_eq!(PresetId::ALL.len(), 8);
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        for preset_id in PresetId::ALL {
            let mut cfg = DesignConfig::for_preset(preset_id);
            cfg.mode = ThemeMode::Dark;
            if preset_id == PresetId::Tonal {
                cfg.seed = SeedColor::Indigo;
            }
            let preset = DesignPreset::resolve(cfg, win11);
            let rest = resolve_picker_visual(
                &preset.style,
                preset.style.input_style,
                false,
                Size::Medium,
                NorelScope::new(),
                BackdropCapability::Mica,
            );
            let focus = resolve_picker_visual(
                &preset.style,
                preset.style.input_style,
                true,
                Size::Medium,
                NorelScope::new(),
                BackdropCapability::Mica,
            );

            match preset_id {
                PresetId::Precision | PresetId::Terminal => {
                    assert!((rest.radius_px - 4.0).abs() < 1e-6);
                    assert!(matches!(rest.border, FrameBorder::All1(_)));
                    assert!(rest.bg.is_some_and(|c| c.a == 255));
                }
                PresetId::Tonal => {
                    assert!((rest.radius_px - 999.0).abs() < 1e-6);
                    assert!(matches!(rest.border, FrameBorder::All2(_)));
                    assert!(rest.extra_px > 0.0);
                }
                PresetId::Paper => {
                    assert!(rest.bg.is_none() && focus.bg.is_none());
                    assert!(matches!(rest.border, FrameBorder::BottomOnly { .. }));
                }
                PresetId::Atmosphere => {
                    assert!((rest.radius_px - 10.0).abs() < 1e-6);
                    assert!(rest.top_sheen.is_some());
                    assert!(rest.bg.is_some_and(|c| c.a < 255));
                }
                PresetId::Tactile | PresetId::Ceramic => {
                    assert!((rest.radius_px - 6.0).abs() < 1e-6);
                    assert!(rest.top_sheen.is_some() && rest.bottom_sheen.is_some());
                    assert!(rest.bg.is_some_and(|c| c.a == 255));
                }
                PresetId::Swiss => {
                    assert!(rest.radius_px.abs() < 1e-6);
                    assert!(matches!(rest.border, FrameBorder::All2(_)));
                    assert!(rest.bg.is_some_and(|c| c.a == 255));
                    assert!(focus.bg.is_some_and(|c| c.a == 255));
                    assert_eq!(focus.shadows.len(), 1);
                    assert_eq!(focus.shadows[0].offset, point(px(2.0), px(2.0)));
                }
            }
        }

        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let bold_on_mica = resolve_picker_visual(
            &atmo.style,
            InputStyle::BoldGridBox,
            true,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Mica,
        );
        assert!(bold_on_mica.bg.is_some_and(|c| c.a == 255));
        assert_eq!(bold_on_mica.shadows.len(), 1);
    }
}
