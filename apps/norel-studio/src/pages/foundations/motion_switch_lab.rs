//! 6-Style Switch Lab card for `Foundations / Motion & Feedback`, showcasing all six
//! `SwitchStyle` paradigms live side-by-side.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel, SwitchStyle};
use norel_ui::{NorelSurface, NorelSwitch, switch_geometry};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_section_label, rgba_hsla};

const fn switch_meta(style: SwitchStyle) -> (&'static str, &'static str, &'static str) {
    match style {
        SwitchStyle::MechanicalCompact => (
            "Precision",
            "r=4px · 130ms ζ=1.0",
            "Chamfered square thumb in crisp 1px mechanical slot.",
        ),
        SwitchStyle::MaterialElastic => (
            "Tonal",
            "pill · 280ms ζ=0.80",
            "Velocity-coupled elastic thumb stretch + check icon.",
        ),
        SwitchStyle::EditorialInk => (
            "Paper",
            "1.5px · 210ms ζ=1.0",
            "Hollow warm ink outline track + solid circular ink dot.",
        ),
        SwitchStyle::FrostedGlass => (
            "Atmosphere",
            "rim · 200ms ζ=0.90",
            "Frosted glass track + 1px top specular rim + pearl glow.",
        ),
        SwitchStyle::HardwareRocker => (
            "Tactile",
            "r=4px · 110ms ζ=1.0",
            "Anodized rocker slot with beveled cap and 5px signal LED.",
        ),
        SwitchStyle::BrutalistToggle => (
            "Swiss",
            "r=0px · 90ms ζ=1.0",
            "Sharp 2px ink frame with square block thumb and hard shadow.",
        ),
    }
}

/// Renders the interactive 6-Style Switch Lab card showcasing all six [`SwitchStyle`]s side-by-side.
pub(super) fn render_switch_lab_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .w_full()
        .min_w(px(0.0));

    for (idx, style) in SwitchStyle::ALL.into_iter().enumerate() {
        grid = grid.child(render_switch_style_tile(
            idx,
            style,
            state.switch_lab_checked(style),
            preset,
            mono_font,
            on_action.clone(),
        ));
    }

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .w_full()
        .min_w(px(0.0))
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(10.0))
                .min_w(px(0.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(render_section_label("6-Style Switch Lab", preset))
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child(format!(
                                    "Active: {} · Analytic Spring",
                                    preset.style.switch_style.label()
                                )),
                        ),
                )
                .child(grid)
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child("Tab/Space accessible · rapid clicks preserve analytic spring velocity."),
                ),
        )
}

fn render_switch_style_tile(
    idx: usize,
    style: SwitchStyle,
    checked: bool,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let is_active = preset.style.switch_style == style;
    let geom = switch_geometry(style);
    let (origin, physics, desc) = switch_meta(style);

    NorelSurface::new(SurfaceLevel::Low)
        .min_w(px(172.0))
        .flex_1()
        .p(px(11.0))
        .rounded(px(preset.style.radius.md))
        .border_1()
        .border_color(if is_active {
            color_with_alpha(colors.primary, 0.72)
        } else {
            color_with_alpha(colors.outline_variant, 0.55)
        })
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(7.0))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .justify_between()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .min_w(px(0.0))
                                .text_size(px(preset.style.typography.caption_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_hsla(colors.on_surface))
                                .truncate()
                                .child(style.label()),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(10.5))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(if is_active {
                                    colors.primary
                                } else {
                                    colors.on_surface_muted
                                }))
                                .child(if is_active { "ACTIVE" } else { origin }),
                        ),
                )
                .child(
                    div().h(px(32.0)).flex().items_center().child(
                        NorelSwitch::new(("motion-switch-style", idx))
                            .switch_style(style)
                            .checked(checked)
                            .label(if checked { "On" } else { "Off" })
                            .on_change(move |next, _, window, cx| {
                                on_action(DemoAction::SetSwitchLabStyle(style, next), window, cx)
                            }),
                    ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.primary))
                        .child(format!(
                            "{:.0}×{:.0}px · {physics}",
                            geom.track_w, geom.track_h
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(desc),
                ),
        )
}
