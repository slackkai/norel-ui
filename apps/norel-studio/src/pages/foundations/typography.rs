//! Foundations / Typography & Density page.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    App, Div, FontWeight, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    ViewElement, Window, div, px,
};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelStableSlot, NorelSurface, norel_serif_font};

use crate::theme_ext::{
    color_with_alpha, render_kv_row, render_page_header, render_section_label, rgba_hsla,
};

struct TypographyPageBody {
    preset: DesignPreset,
    ui_font: SharedString,
    mono_font: SharedString,
}

impl IntoElement for TypographyPageBody {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

impl RenderOnce for TypographyPageBody {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let serif_font = norel_serif_font(cx);
        let spacing = &self.preset.style.spacing;
        v_flex()
            .w_full()
            .min_w(px(0.0))
            .gap(px(spacing.xl))
            .child(render_page_header(
                "Typography & Density",
                "Cross-platform CJK + Latin + editorial serif type ramp, font stacks, and density geometry.",
                &self.preset,
            ))
            .child(render_type_ramp(&self.preset, &self.mono_font, &serif_font))
            .child(render_font_and_density_cards(
                &self.preset,
                &self.ui_font,
                &self.mono_font,
                &serif_font,
            ))
    }
}

/// Renders the `Foundations / Typography & Density` page.
pub fn render_typography_and_density(
    preset: &DesignPreset,
    ui_font: &SharedString,
    mono_font: &SharedString,
) -> Div {
    div().w_full().min_w(px(0.0)).child(TypographyPageBody {
        preset: preset.clone(),
        ui_font: ui_font.clone(),
        mono_font: mono_font.clone(),
    })
}

struct TypeSample {
    role: &'static str,
    size_px: f32,
    weight: FontWeight,
    is_mono: bool,
    is_heading: bool,
    sample: &'static str,
    metric: String,
}

fn render_type_ramp(
    preset: &DesignPreset,
    mono_font: &SharedString,
    serif_font: &SharedString,
) -> Div {
    let typo = &preset.style.typography;
    let serif_suffix = if preset.style.use_serif_headings {
        " · serif"
    } else {
        ""
    };
    let samples = [
        TypeSample {
            role: "Heading",
            size_px: typo.heading_px,
            weight: FontWeight::SEMIBOLD,
            is_mono: false,
            is_heading: true,
            sample: "Norel Design System · 原生桌面设计系统",
            metric: format!(
                "{:.0}px / {:.2}{serif_suffix}",
                typo.heading_px, typo.heading_line_height
            ),
        },
        TypeSample {
            role: "Subheading",
            size_px: typo.subheading_px,
            weight: FontWeight::MEDIUM,
            is_mono: false,
            is_heading: true,
            sample: "Unified Theme & Analytic Springs · 统一主题与阻尼弹簧",
            metric: format!(
                "{:.0}px / {:.2}{serif_suffix}",
                typo.subheading_px, typo.heading_line_height
            ),
        },
        TypeSample {
            role: "Body",
            size_px: typo.body_px,
            weight: FontWeight::NORMAL,
            is_mono: false,
            is_heading: false,
            sample: "Crisp bilingual readability across Precision, Tonal, Paper, and Atmosphere · 高对比度中英混排正文。",
            metric: format!("{:.1}px / {:.2}", typo.body_px, typo.body_line_height),
        },
        TypeSample {
            role: "Caption",
            size_px: typo.caption_px,
            weight: FontWeight::NORMAL,
            is_mono: false,
            is_heading: false,
            sample: "Metadata, timestamps, and WCAG diagnostics · 元数据与状态说明",
            metric: format!("{:.0}px / {:.2}", typo.caption_px, typo.body_line_height),
        },
        TypeSample {
            role: "Monospace",
            size_px: typo.mono_px,
            weight: FontWeight::NORMAL,
            is_mono: true,
            is_heading: false,
            sample: "let preset = DesignPreset::resolve_current(config); // 0x6750A4",
            metric: format!("{:.0}px mono", typo.mono_px),
        },
    ];

    let total = samples.len();
    let mut list = v_flex().w_full().min_w(px(0.0)).gap(px(2.0));
    for (idx, item) in samples.into_iter().enumerate() {
        list = list.child(render_type_row(
            &item,
            idx + 1 < total,
            preset,
            mono_font,
            serif_font,
        ));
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
    serif_font: &SharedString,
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
    } else if item.is_heading && preset.style.use_serif_headings {
        text_el = text_el.font_family(serif_font.clone());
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
    serif_font: &SharedString,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_fonts_card(preset, ui_font, mono_font, serif_font))
        .child(render_density_card(preset, mono_font))
}

fn render_fonts_card(
    preset: &DesignPreset,
    ui_font: &SharedString,
    mono_font: &SharedString,
    serif_font: &SharedString,
) -> NorelSurface {
    let serif_status = if preset.style.use_serif_headings {
        format!("{serif_font} (active)")
    } else {
        format!("{serif_font} (standby)")
    };

    NorelSurface::new(SurfaceLevel::Default)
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
                    "Heading Serif Font",
                    serif_status,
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
        )
}

fn render_density_card(preset: &DesignPreset, mono_font: &SharedString) -> NorelSurface {
    let sp = &preset.style.spacing;
    let rad = &preset.style.radius;

    NorelSurface::new(SurfaceLevel::Default)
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
                    "Island Gap",
                    format!(
                        "{:.0}px · {}",
                        sp.island_gap_px,
                        preset.style.shell_layout.label()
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
        )
}
