//! Foundations / Typography & Density page.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelStableSlot, NorelSurface};

use crate::theme_ext::{
    color_with_alpha, render_kv_row, render_page_header, render_section_label, rgba_hsla,
};

/// Renders the `Foundations / Typography & Density` page.
pub fn render_typography_and_density(
    preset: &DesignPreset,
    ui_font: &SharedString,
    mono_font: &SharedString,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Typography & Density",
            "Cross-platform CJK + Latin type ramp, font fallbacks, and density geometry.",
            preset,
        ))
        .child(render_type_ramp(preset, mono_font))
        .child(render_font_and_density_cards(preset, ui_font, mono_font))
}

struct TypeSample {
    role: &'static str,
    size_px: f32,
    weight: FontWeight,
    is_mono: bool,
    sample: &'static str,
    metric: String,
}

fn render_type_ramp(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let typo = &preset.style.typography;
    let samples = [
        TypeSample {
            role: "Heading",
            size_px: typo.heading_px,
            weight: FontWeight::SEMIBOLD,
            is_mono: false,
            sample: "Norel Design System · 原生桌面设计系统",
            metric: format!("{:.0}px / {:.2}", typo.heading_px, typo.heading_line_height),
        },
        TypeSample {
            role: "Subheading",
            size_px: typo.subheading_px,
            weight: FontWeight::MEDIUM,
            is_mono: false,
            sample: "Unified Theme & Analytic Springs · 统一主题与阻尼弹簧",
            metric: format!(
                "{:.0}px / {:.2}",
                typo.subheading_px, typo.heading_line_height
            ),
        },
        TypeSample {
            role: "Body",
            size_px: typo.body_px,
            weight: FontWeight::NORMAL,
            is_mono: false,
            sample: "Crisp bilingual readability across Precision and Tonal presets · 高对比度中英混排正文。",
            metric: format!("{:.0}px / {:.2}", typo.body_px, typo.body_line_height),
        },
        TypeSample {
            role: "Caption",
            size_px: typo.caption_px,
            weight: FontWeight::NORMAL,
            is_mono: false,
            sample: "Metadata, timestamps, and WCAG diagnostics · 元数据与状态说明",
            metric: format!("{:.0}px / {:.2}", typo.caption_px, typo.body_line_height),
        },
        TypeSample {
            role: "Monospace",
            size_px: typo.mono_px,
            weight: FontWeight::NORMAL,
            is_mono: true,
            sample: "let preset = DesignPreset::resolve_current(config); // 0x6750A4",
            metric: format!("{:.0}px mono", typo.mono_px),
        },
    ];

    let total = samples.len();
    let mut list = v_flex().w_full().min_w(px(0.0)).gap(px(2.0));
    for (idx, item) in samples.into_iter().enumerate() {
        list = list.child(render_type_row(&item, idx + 1 < total, preset, mono_font));
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Type Ramp", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .px(px(14.0))
                .py(px(6.0))
                .child(list),
        )
}

fn render_type_row(
    item: &TypeSample,
    show_divider: bool,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let typo = &preset.style.typography;
    let mut text_el = div()
        .text_size(px(item.size_px))
        .font_weight(item.weight)
        .text_color(rgba_hsla(colors.on_surface))
        .truncate()
        .child(item.sample);
    if item.is_mono {
        text_el = text_el.font_family(mono_font.clone());
    }

    let mut row = h_flex()
        .w_full()
        .min_w(px(0.0))
        .py(px(10.0))
        .gap(px(12.0))
        .items_center()
        .justify_between()
        .child(
            NorelStableSlot::label(
                item.role,
                ["Heading", "Subheading", "Body", "Caption", "Monospace"],
            )
            .start()
            .text_size(px(typo.caption_px))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba_hsla(colors.on_surface_muted)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .child(text_el),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(typo.caption_px))
                .font_family(mono_font.clone())
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(item.metric.clone()),
        );
    if show_divider {
        row = row
            .border_b_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.5));
    }
    row
}

fn render_font_and_density_cards(
    preset: &DesignPreset,
    ui_font: &SharedString,
    mono_font: &SharedString,
) -> Div {
    let sp = &preset.style.spacing;
    let rad = &preset.style.radius;

    let fonts_card = NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(4.0))
                .min_w(px(0.0))
                .child(render_section_label("Detected Font Stack", preset))
                .child(render_kv_row(
                    "UI Font",
                    ui_font.clone(),
                    preset,
                    false,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Monospace Font",
                    mono_font.clone(),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Platform",
                    format!("{:?}", preset.capabilities.platform),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Primary Modifier",
                    format!("{:?}", preset.interaction.primary_modifier),
                    preset,
                    true,
                    mono_font,
                )),
        );

    let density_card = NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(4.0))
                .min_w(px(0.0))
                .child(render_section_label("Active Density & Radii", preset))
                .child(render_kv_row(
                    "Density Mode",
                    preset.style.density.label(),
                    preset,
                    false,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Control / Titlebar",
                    format!("{:.0}px / {:.0}px", sp.control_height, sp.titlebar_height),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "List Row / Nav",
                    format!(
                        "{:.0}px / {:.0}px ({:.0}px rail)",
                        sp.list_row_height, sp.sidebar_width, sp.nav_rail_width
                    ),
                    preset,
                    true,
                    mono_font,
                ))
                .child(render_kv_row(
                    "Radii (md / card / btn)",
                    format!("{:.0}px / {:.0}px / {:.0}px", rad.md, rad.card, rad.button),
                    preset,
                    true,
                    mono_font,
                )),
        );

    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(fonts_card)
        .child(density_card)
}
