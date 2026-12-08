//! 6-language morphing controls (`render_segmented_row` delegating to `NorelSegmentedControl`,
//! `section_title`, and inset boxes) shared across all Inspector sections.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{DesignPreset, ShellLayoutKind, SurfaceLevel};
use norel_ui::{NorelSegmentItem, NorelSegmentedControl};

use super::{InspectorAction, InspectorHandler};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

/// Renders a 6-language morphing segmented control row by dogfooding [`NorelSegmentedControl`].
pub(super) fn render_segmented_row(
    id_prefix: &'static str,
    items: &[(&'static str, bool, InspectorAction)],
    on_action: InspectorHandler,
) -> NorelSegmentedControl {
    let mut segment_items = Vec::with_capacity(items.len());
    let mut selected = SharedString::default();
    let mut actions = Vec::with_capacity(items.len());

    for (idx, &(label, active, action)) in items.iter().enumerate() {
        let value = SharedString::from(idx.to_string());
        if active {
            selected = value.clone();
        }
        segment_items.push(NorelSegmentItem::new(value.clone(), label));
        actions.push((value, action));
    }

    NorelSegmentedControl::new(id_prefix, segment_items, selected)
        .xsmall()
        .full_width(true)
        .on_change(move |chosen, window, cx| {
            if let Some((_, action)) = actions.iter().find(|(val, _)| val == chosen) {
                on_action(*action, window, cx);
            }
        })
}

/// Renders an Inspector section label adapted to all 6 design languages (`Precision` 2px notch,
/// `Tonal` accent semibold, `Paper` serif, `Atmosphere` airy glass, `Tactile` signal LED + bold,
/// `Swiss` 2px solid ink rule + extra-bold uppercase).
pub(super) fn section_title(
    text: &'static str,
    preset: &DesignPreset,
    serif_font: &SharedString,
) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    match style.shell_layout {
        ShellLayoutKind::DockedGrid => div()
            .pl(px(5.0))
            .border_l_2()
            .border_color(color_with_alpha(colors.primary, 0.72))
            .text_size(px(style.typography.caption_px))
            .font_weight(FontWeight::BOLD)
            .text_color(rgba_hsla(colors.on_surface_muted))
            .child(text),
        ShellLayoutKind::TonalBlocks => div()
            .text_size(px(style.typography.caption_px))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba_hsla(colors.primary))
            .child(text),
        ShellLayoutKind::EditorialCanvas => div()
            .when(style.use_serif_headings, |d| {
                d.font_family(serif_font.clone())
            })
            .text_size(px(style.typography.caption_px + 1.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba_hsla(colors.on_surface))
            .child(text),
        ShellLayoutKind::FloatingIsland => div()
            .text_size(px(style.typography.caption_px))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba_hsla(colors.on_surface_muted))
            .child(text),
        ShellLayoutKind::HardwareChassis => h_flex()
            .items_center()
            .gap(px(5.0))
            .child(
                div()
                    .flex_shrink_0()
                    .w(px(4.5))
                    .h(px(4.5))
                    .rounded(px(999.0))
                    .bg(rgba_hsla(colors.primary)),
            )
            .child(
                div()
                    .text_size(px(style.typography.caption_px))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgba_hsla(colors.on_surface))
                    .child(text),
            ),
        ShellLayoutKind::SwissGrid => div()
            .pb(px(3.0))
            .border_b_2()
            .border_color(rgba_hsla(colors.outline))
            .text_size(px(style.typography.caption_px))
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_color(rgba_hsla(colors.on_surface))
            .child(text.to_uppercase()),
    }
}

/// Renders a quiet inset readout box inside the Inspector (diagnostics, code export) adapted to
/// each preset's card paradigm across all 6 `ShellLayoutKind` worlds.
pub(super) fn inspector_inset_box(preset: &DesignPreset, translucent: bool) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let border_a = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        0.65
    };
    let base = v_flex().w_full().min_w(px(0.0));

    match style.shell_layout {
        ShellLayoutKind::DockedGrid => base
            .rounded(px(4.0))
            .bg(rgba_hsla(colors.surfaces.surface_container_lowest))
            .border_1()
            .border_color(rgba_hsla(colors.outline_variant)),
        ShellLayoutKind::TonalBlocks => base
            .rounded(px(12.0))
            .bg(rgba_hsla(colors.surfaces.surface_container)),
        ShellLayoutKind::EditorialCanvas => base
            .rounded(px(2.0))
            .bg(rgba_hsla(
                colors
                    .surfaces
                    .surface
                    .blend(colors.surfaces.surface_container_low, 0.45),
            ))
            .border_t_1()
            .border_b_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.72)),
        ShellLayoutKind::FloatingIsland => base
            .rounded(px(10.0))
            .bg(rgba_hsla(
                style.surface_bg_for_backdrop(SurfaceLevel::Lowest, translucent),
            ))
            .border_1()
            .border_color(color_with_alpha(colors.outline_variant, border_a)),
        ShellLayoutKind::HardwareChassis => base
            .rounded(px(6.0))
            .bg(rgba_hsla(colors.surfaces.surface_container_lowest))
            .border_1()
            .border_color(rgba_hsla(colors.outline)),
        ShellLayoutKind::SwissGrid => base
            .bg(rgba_hsla(colors.surfaces.surface_container_low))
            .border_2()
            .border_color(rgba_hsla(colors.outline)),
    }
}
