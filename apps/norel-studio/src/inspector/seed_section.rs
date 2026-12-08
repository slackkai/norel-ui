//! Curated seed swatch row and live Custom `#RRGGBB` hex input for the Inspector.

use gpui_kit::component::input::InputState;
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, Entity, Hsla, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::{CardStyle, DesignPreset, RgbaColor, SeedColor};
use norel_ui::NorelInputFrame;

use super::controls::section_title;
use super::{InspectorAction, InspectorHandler, InspectorState};
use crate::theme_ext::rgba_hsla;

/// Renders all 6 curated seed swatches (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal`)
/// plus live Custom `#RRGGBB` hex seed input & preview.
pub(super) fn render_seed_section(
    state: &InspectorState,
    preset: &DesignPreset,
    custom_seed_input: &Entity<InputState>,
    mono_font: &SharedString,
    serif_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let active_seed = state.config.seed;
    let (outer_r, inner_r) = swatch_radii(preset.style.card_style);

    let mut swatches = h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .gap(px(6.0));
    for (seed_ix, seed) in SeedColor::BUILTIN.into_iter().enumerate() {
        let selected = active_seed == seed;
        let handler = on_action.clone();
        let fill = rgba_hsla(seed.color());
        let ring = if selected {
            rgba_hsla(colors.on_surface)
        } else {
            rgba_hsla(colors.outline_variant)
        };
        let check_color = contrast_check_color(seed.color());

        swatches = swatches.child(
            div()
                .id(("inspector-seed", seed_ix))
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink_0()
                .rounded(px(outer_r))
                .border_2()
                .border_color(ring)
                .p(px(2.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(move |_, window, cx| handler(InspectorAction::SetSeed(seed), window, cx))
                .child(
                    div()
                        .size_full()
                        .rounded(px(inner_r))
                        .bg(fill)
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(
                            selected.then(|| {
                                Icon::new(IconName::Check).xsmall().text_color(check_color)
                            }),
                        ),
                ),
        );
    }

    v_flex()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(section_title("Seed Color", preset, serif_font).flex_shrink_0())
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .text_right()
                        .whitespace_nowrap()
                        .child(state.cached_seed_label.clone()),
                ),
        )
        .child(swatches)
        .child(render_custom_seed_input_row(
            state,
            preset,
            custom_seed_input,
        ))
}

fn render_custom_seed_input_row(
    state: &InspectorState,
    preset: &DesignPreset,
    custom_seed_input: &Entity<InputState>,
) -> Div {
    let colors = &preset.style.colors;
    let active_color = state.config.seed.color();
    let is_custom = matches!(state.config.seed, SeedColor::Custom(_));
    let (outer_r, inner_r) = swatch_radii(preset.style.card_style);
    let ring = if state.custom_seed_error.is_some() {
        rgba_hsla(colors.danger)
    } else if is_custom {
        rgba_hsla(colors.on_surface)
    } else {
        rgba_hsla(colors.outline_variant)
    };
    let check_color = contrast_check_color(active_color);

    let swatch_preview = div()
        .w(px(26.0))
        .h(px(26.0))
        .flex_shrink_0()
        .rounded(px(outer_r.min(10.0)))
        .border_2()
        .border_color(ring)
        .p(px(2.0))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .size_full()
                .rounded(px(inner_r.min(8.0)))
                .bg(rgba_hsla(active_color))
                .flex()
                .items_center()
                .justify_center()
                .children(
                    is_custom.then(|| Icon::new(IconName::Check).xsmall().text_color(check_color)),
                ),
        );

    let mut box_el = v_flex().gap(px(4.0)).min_w(px(0.0)).child(
        h_flex()
            .w_full()
            .min_w(px(0.0))
            .items_center()
            .gap(px(8.0))
            .child(swatch_preview)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(NorelInputFrame::new(custom_seed_input).xsmall()),
            ),
    );

    if let Some(err) = &state.custom_seed_error {
        box_el = box_el.child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.danger))
                .child(err.clone()),
        );
    }

    box_el
}

const fn swatch_radii(card_style: CardStyle) -> (f32, f32) {
    match card_style {
        CardStyle::BorderlessTonal => (13.0, 10.0),
        CardStyle::SpecularGlass => (9.0, 7.0),
        CardStyle::BeveledChassis => (6.0, 4.0),
        CardStyle::HardOffsetCard => (0.0, 0.0),
        CardStyle::HairlineBox | CardStyle::EditorialRule => (4.0, 2.5),
    }
}

fn contrast_check_color(bg: RgbaColor) -> Hsla {
    let white = RgbaColor::from_hex(0xFF_FF_FF);
    if bg.contrast_ratio(white) >= 4.5 {
        rgba_hsla(white)
    } else {
        rgba_hsla(RgbaColor::from_hex(0x11_13_18))
    }
}
