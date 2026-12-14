//! Self-contained 6-style visual resolvers for [`crate::form_inputs::NorelTextareaFrame`] and
//! [`crate::form_inputs::NorelStepper`] (zero dependency on `input_frame_style`).

use gpui_kit::{
    BoxShadow, Div, FontWeight, Hsla, IntoElement, ParentElement as _, Refineable as _,
    SharedString, StyleRefinement, Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{CardStyle, InputStyle, NorelScope, StyleSpec, SurfaceLevel};

use crate::stable_slot::{NorelStableSlot, StableAlign};
use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

/// Border geometry resolved for [`crate::form_inputs::NorelTextareaFrame`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TextareaBorder {
    All1(Hsla),
    All2(Hsla),
    BottomOnly {
        thickness_px: f32,
        pad_bottom_px: f32,
        color: Hsla,
    },
}

/// Complete 6-`InputStyle` paint tokens for [`crate::form_inputs::NorelTextareaFrame`].
#[derive(Clone, Debug)]
pub(crate) struct TextareaVisual {
    pub bg: Option<RgbaColor>,
    pub radius_px: f32,
    pub border: TextareaBorder,
    pub pad_x_px: f32,
    pub top_overlay: Option<Hsla>,
    pub bottom_overlay: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

fn textarea_glass_sheen(style: &StyleSpec) -> Hsla {
    if style.specular_rim_alpha > 0.0 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha * 0.85)
    } else if style.mode.is_dark() {
        color_with_alpha(RgbaColor::from_hex(0xE6_EE_FF), 0.16)
    } else {
        color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), 0.72)
    }
}

/// Resolves all six [`InputStyle`] visual paradigms for multi-line textareas
/// (automatically capping `FilledPill` corner radius at `12px` for tall containers).
#[must_use]
pub(crate) fn resolve_textarea_visual(
    style: &StyleSpec,
    input_style: InputStyle,
    focused: bool,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> TextareaVisual {
    let translucent = backdrop.is_translucent();
    let colors = &style.colors;
    let accent = rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary));
    let outline = color_with_alpha(
        colors.outline,
        if translucent {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        },
    );
    let base = TextareaVisual {
        bg: Some(style.surface_bg_for_backdrop(SurfaceLevel::Lowest, translucent)),
        radius_px: scope.radius_override.unwrap_or(4.0),
        border: TextareaBorder::All1(if focused { accent } else { outline }),
        pad_x_px: 2.0,
        top_overlay: None,
        bottom_overlay: None,
        shadows: Vec::new(),
    };
    match input_style {
        InputStyle::CrispBox => base,
        InputStyle::FilledPill => TextareaVisual {
            bg: Some(style.surface_bg_for_backdrop(SurfaceLevel::High, translucent)),
            radius_px: scope.radius_override.unwrap_or(12.0),
            border: TextareaBorder::All2(if focused {
                accent
            } else {
                Hsla::transparent_black()
            }),
            pad_x_px: 4.0,
            ..base
        },
        InputStyle::UnderlineRule => TextareaVisual {
            bg: None,
            radius_px: 0.0,
            border: TextareaBorder::BottomOnly {
                thickness_px: if focused { 2.0 } else { 1.0 },
                pad_bottom_px: if focused { 0.0 } else { 1.0 },
                color: if focused { accent } else { outline },
            },
            pad_x_px: 0.0,
            ..base
        },
        InputStyle::GlassField => TextareaVisual {
            bg: Some(style.surface_bg_for_backdrop(SurfaceLevel::Low, translucent)),
            radius_px: scope.radius_override.unwrap_or(10.0),
            top_overlay: Some(textarea_glass_sheen(style)),
            ..base
        },
        InputStyle::RecessedWell => TextareaVisual {
            radius_px: scope.radius_override.unwrap_or(6.0),
            top_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if style.mode.is_dark() { 0.34 } else { 0.14 },
            )),
            bottom_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0xFF_FF_FF),
                if style.mode.is_dark() { 0.08 } else { 0.56 },
            )),
            ..base
        },
        InputStyle::BoldGridBox => TextareaVisual {
            bg: Some(style.surface_bg_for_backdrop(SurfaceLevel::Canvas, false)),
            radius_px: scope.radius_override.unwrap_or(0.0),
            border: TextareaBorder::All2(if focused {
                accent
            } else {
                rgba_to_hsla(colors.outline)
            }),
            shadows: if focused {
                vec![hard_offset_box_shadow(2.0, accent)]
            } else {
                Vec::new()
            },
            ..base
        },
    }
}

/// Renders the outer 6-style chrome container for [`crate::form_inputs::NorelTextareaFrame`].
pub(crate) fn render_textarea_frame(
    visual: TextareaVisual,
    disabled: bool,
    style_refinement: &StyleRefinement,
    inner: impl IntoElement,
) -> Div {
    let has_overlay = visual.top_overlay.is_some() || visual.bottom_overlay.is_some();
    let inner_r = (visual.radius_px - 1.0).max(0.0);

    let mut frame = div()
        .when(has_overlay, |t| t.relative())
        .w_full()
        .min_w(px(0.0))
        .rounded(px(visual.radius_px))
        .when_some(visual.bg, |t, bg| t.bg(rgba_to_hsla(bg)))
        .when(visual.pad_x_px > 0.0, |t| t.px(px(visual.pad_x_px)))
        .when(!visual.shadows.is_empty(), |t| t.shadow(visual.shadows))
        .when(disabled, |t| t.opacity(0.62));
    frame = match visual.border {
        TextareaBorder::All1(c) => frame.border_1().border_color(c),
        TextareaBorder::All2(c) => frame.border_2().border_color(c),
        TextareaBorder::BottomOnly {
            thickness_px,
            pad_bottom_px,
            color,
        } => frame
            .when(thickness_px > 1.5, |t| t.border_b_2())
            .when(thickness_px <= 1.5, |t| t.border_b_1())
            .pb(px(pad_bottom_px))
            .border_color(color),
    };
    frame.style().refine(style_refinement);
    frame
        .child(inner)
        .when_some(visual.top_overlay, |t, c| {
            t.child(ta_rim(inner_r, c, false))
        })
        .when_some(visual.bottom_overlay, |t, c| {
            t.child(ta_rim(inner_r, c, true))
        })
}

fn ta_rim(r: f32, color: Hsla, bottom: bool) -> Div {
    let el = div()
        .absolute()
        .inset_0()
        .rounded(px(r))
        .border_color(color);
    if bottom {
        el.border_b_1()
    } else {
        el.border_t_1()
    }
}

/// Renders the width-stabilized center value slot for [`crate::form_inputs::NorelStepper`].
pub(crate) fn render_stepper_readout(
    active_text: SharedString,
    candidates: Vec<SharedString>,
    card_style: CardStyle,
    style: &StyleSpec,
    scope: NorelScope,
    mono_font: SharedString,
    fg: Hsla,
) -> impl IntoElement {
    let colors = &style.colors;
    let radius = scope.radius_override.unwrap_or(match card_style {
        CardStyle::HairlineBox => 4.0,
        CardStyle::BorderlessTonal => style.radius.pill,
        CardStyle::EditorialRule => 0.0,
        CardStyle::SpecularGlass => 8.0,
        CardStyle::BeveledChassis => 6.0,
        CardStyle::HardOffsetCard => 0.0,
    });
    let bg = match card_style {
        CardStyle::EditorialRule => Hsla::transparent_black(),
        CardStyle::BorderlessTonal => rgba_to_hsla(colors.surfaces.at(SurfaceLevel::High)),
        CardStyle::HardOffsetCard => rgba_to_hsla(colors.surfaces.at(SurfaceLevel::Canvas)),
        _ => rgba_to_hsla(colors.surfaces.at(SurfaceLevel::Lowest)),
    };

    let mut slot_box = div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.0))
        .px(px(10.0))
        .rounded(px(radius))
        .bg(bg)
        .font_family(mono_font)
        .text_size(px(style.typography.mono_px))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg);

    slot_box = match card_style {
        CardStyle::BorderlessTonal => slot_box,
        CardStyle::EditorialRule => slot_box
            .border_b_1()
            .border_color(rgba_to_hsla(colors.outline)),
        CardStyle::HardOffsetCard => slot_box
            .border_2()
            .border_color(rgba_to_hsla(colors.outline)),
        _ => slot_box
            .border_1()
            .border_color(rgba_to_hsla(colors.outline_variant)),
    };

    slot_box.child(NorelStableSlot::label(active_text, candidates).align(StableAlign::Center))
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn textarea_visual_covers_all_six_input_styles_with_multiline_pill_cap() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let presets = [
            (DesignPreset::precision(ThemeMode::Dark), 4.0_f32),
            (
                DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo),
                12.0,
            ),
            (DesignPreset::paper(ThemeMode::Light), 0.0),
            (DesignPreset::atmosphere(ThemeMode::Dark, win11), 10.0),
            (DesignPreset::tactile(ThemeMode::Light), 6.0),
            (DesignPreset::swiss(ThemeMode::Light), 0.0),
        ];
        for (preset, want_r) in &presets {
            let v = resolve_textarea_visual(
                &preset.style,
                preset.style.input_style,
                false,
                NorelScope::new(),
                BackdropCapability::Opaque,
            );
            assert!((v.radius_px - *want_r).abs() < 1e-5);
        }
        let tactile = resolve_textarea_visual(
            &presets[4].0.style,
            InputStyle::RecessedWell,
            false,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(tactile.top_overlay.is_some() && tactile.bottom_overlay.is_some());

        let swiss_focus = resolve_textarea_visual(
            &presets[5].0.style,
            InputStyle::BoldGridBox,
            true,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert_eq!(swiss_focus.shadows.len(), 1);
        assert!(matches!(swiss_focus.border, TextareaBorder::All2(_)));

        let mica_focus = resolve_textarea_visual(
            &presets[3].0.style,
            InputStyle::BoldGridBox,
            true,
            NorelScope::new(),
            BackdropCapability::Mica,
        );
        assert!(mica_focus.bg.is_some_and(|c| c.a == 255) && !mica_focus.shadows.is_empty());
    }
}
