//! Foundations / Colors & Elevation page.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, RgbaColor, SurfaceLevel};
use norel_ui::NorelSurface;

use crate::theme_ext::{
    render_kv_row, render_page_header, render_section_label, rgba_hsla, wcag_grade,
};

/// Renders the `Foundations / Colors & Elevation` page.
pub fn render_colors_and_elevation(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Colors & Elevation",
            "5-level surface ladder, semantic roles, and live WCAG 2.1 contrast readouts.",
            preset,
        ))
        .child(render_surface_ladder(preset, mono_font))
        .child(render_semantic_roles(preset, mono_font))
        .child(render_surface_policy_card(preset, mono_font))
}

fn render_surface_ladder(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let colors = &preset.style.colors;
    let levels = [
        ("Canvas", SurfaceLevel::Canvas),
        ("Lowest", SurfaceLevel::Lowest),
        ("Low", SurfaceLevel::Low),
        ("Default", SurfaceLevel::Default),
        ("High", SurfaceLevel::High),
        ("Highest", SurfaceLevel::Highest),
    ];

    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .w_full()
        .min_w(px(0.0));

    for (name, level) in levels {
        let bg = colors.surfaces.at(level);
        let ratio = bg.contrast_ratio(colors.on_surface);
        let hex = bg.to_hex_rgb();

        let tile = NorelSurface::new(level)
            .min_w(px(116.0))
            .flex_1()
            .p(px(10.0))
            .child(
                v_flex()
                    .gap(px(6.0))
                    .min_w(px(0.0))
                    .child(
                        div()
                            .text_size(px(preset.style.typography.body_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_hsla(colors.on_surface))
                            .truncate()
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(preset.style.typography.mono_px))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .truncate()
                            .child(hex),
                    )
                    .child(
                        div()
                            .text_size(px(preset.style.typography.caption_px))
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .truncate()
                            .child(format!("{ratio:.1}:1 · {}", wcag_grade(ratio))),
                    ),
            );

        grid = grid.child(tile);
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Surface Elevation Ladder", preset))
        .child(grid)
}

fn render_semantic_roles(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let c = &preset.style.colors;
    let roles: [(&str, RgbaColor, RgbaColor); 8] = [
        ("Primary", c.primary, c.on_primary),
        (
            "Primary Container",
            c.primary_container,
            c.on_primary_container,
        ),
        (
            "Secondary Container",
            c.secondary_container,
            c.on_secondary_container,
        ),
        (
            "Tertiary Container",
            c.tertiary_container,
            c.on_tertiary_container,
        ),
        ("Danger", c.danger, c.on_danger),
        ("Success", c.success, c.on_success),
        ("Warning", c.warning, c.on_warning),
        ("Inverse Surface", c.inverse_surface, c.inverse_on_surface),
    ];

    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .w_full()
        .min_w(px(0.0));

    for (name, bg, fg) in roles {
        grid = grid.child(render_semantic_role_card(name, bg, fg, preset, mono_font));
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "Semantic Roles & WCAG Contrast",
            preset,
        ))
        .child(grid)
}

fn render_semantic_role_card(
    name: &'static str,
    bg: RgbaColor,
    fg: RgbaColor,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> NorelSurface {
    let c = &preset.style.colors;
    let ratio = bg.contrast_ratio(fg);
    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(172.0))
        .flex_1()
        .p(px(10.0))
        .child(
            v_flex()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(
                    h_flex()
                        .w_full()
                        .h(px(44.0))
                        .px(px(10.0))
                        .rounded(px(preset.style.radius.md))
                        .bg(rgba_hsla(bg))
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(preset.style.typography.body_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_hsla(fg))
                                .truncate()
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_hsla(fg))
                                .child("Aa"),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_size(px(preset.style.typography.mono_px - 1.0))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(c.on_surface_muted))
                                .truncate()
                                .child(bg.to_hex_rgb()),
                        )
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_hsla(c.on_surface_muted))
                                .flex_shrink_0()
                                .child(format!("{ratio:.1}:1 {}", wcag_grade(ratio))),
                        ),
                ),
        )
}

fn render_surface_policy_card(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let style = &preset.style;
    let text_ratio = style
        .colors
        .surfaces
        .surface
        .contrast_ratio(style.colors.on_surface);
    let muted_ratio = style
        .colors
        .surfaces
        .surface
        .contrast_ratio(style.colors.on_surface_muted);

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Surface & Material Policy", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .child(render_kv_row(
                            "Surface Policy",
                            style.surface_policy.label(),
                            preset,
                            false,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Resolved Backdrop",
                            format!("{:?}", style.resolved_backdrop),
                            preset,
                            true,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Card Border / Shadow",
                            format!(
                                "{} / {:?}",
                                if style.show_card_border {
                                    "1px hairline"
                                } else {
                                    "Borderless"
                                },
                                style.card_shadow
                            ),
                            preset,
                            false,
                            mono_font,
                        ))
                        .child(render_kv_row(
                            "Body / Muted Contrast",
                            format!("{text_ratio:.1}:1 (AAA) / {muted_ratio:.1}:1 (AA)"),
                            preset,
                            true,
                            mono_font,
                        )),
                ),
        )
}
