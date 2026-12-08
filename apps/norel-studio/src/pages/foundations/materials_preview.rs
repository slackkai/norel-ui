//! Card-native switch buttons, swatch strips, headers, and metrics for the 8-preset
//! comparison cards in `Foundations / Styles & Materials`.

use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    App, BoxShadow, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    ViewElement, Window, div, point, prelude::FluentBuilder as _, px,
};
use norel_design::{ButtonStyle, CardStyle, DesignPreset, PresetId, RgbaColor, ShadowElevation};
use norel_ui::{hard_offset_box_shadow, norel_serif_font, shadow_box_shadows};

use crate::pages::{DemoAction, DemoActionHandler};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

struct SerifCardTitle {
    text: SharedString,
    size_px: f32,
    color: Hsla,
}

impl IntoElement for SerifCardTitle {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

impl RenderOnce for SerifCardTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .flex_1()
            .min_w(px(0.0))
            .font_family(norel_serif_font(cx))
            .text_size(px(self.size_px))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(self.color)
            .truncate()
            .child(self.text)
    }
}

struct PreviewButtonVisual {
    bg: Hsla,
    hover_bg: Hsla,
    border: Option<Hsla>,
    border_2: bool,
    fg: Hsla,
    radius: f32,
    glass_rim: Option<Hsla>,
    ink_rule: Option<Hsla>,
    shadows: Vec<BoxShadow>,
    pad_x: f32,
}

fn resolve_preview_button_colors(
    preview: &DesignPreset,
    is_active: bool,
) -> (Hsla, Hsla, Option<Hsla>, bool, Hsla) {
    let pc = &preview.style.colors;
    let button_style = preview.style.button_style;
    let border_2 = button_style == ButtonStyle::HardOffsetBlock;

    if is_active {
        let border = match button_style {
            ButtonStyle::TonalPill => None,
            ButtonStyle::HardOffsetBlock => Some(rgba_hsla(pc.outline)),
            _ => Some(rgba_hsla(pc.primary)),
        };
        return (
            rgba_hsla(pc.primary),
            rgba_hsla(pc.primary.blend(pc.on_primary, 0.12)),
            border,
            border_2,
            rgba_hsla(pc.on_primary),
        );
    }

    match button_style {
        ButtonStyle::TonalPill => (
            rgba_hsla(pc.secondary_container),
            rgba_hsla(
                pc.secondary_container
                    .blend(pc.on_secondary_container, 0.08),
            ),
            None,
            false,
            rgba_hsla(pc.on_secondary_container),
        ),
        ButtonStyle::RaisedKeycap => (
            rgba_hsla(pc.surfaces.surface_container_highest),
            rgba_hsla(pc.surfaces.surface_container_high),
            Some(rgba_hsla(pc.outline)),
            false,
            rgba_hsla(pc.on_surface),
        ),
        _ => (
            rgba_hsla(pc.surfaces.surface_container_high),
            rgba_hsla(pc.surfaces.surface_container_highest),
            Some(rgba_hsla(pc.outline)),
            border_2,
            rgba_hsla(pc.on_surface),
        ),
    }
}

fn resolve_preview_button_visual(preview: &DesignPreset, is_active: bool) -> PreviewButtonVisual {
    let ps = &preview.style;
    let pc = &ps.colors;
    let button_style = ps.button_style;
    let is_dark = ps.mode.is_dark();

    let radius = ps.radius.button;
    let (bg, hover_bg, border, border_2, fg) = resolve_preview_button_colors(preview, is_active);

    let glass_rim = match button_style {
        ButtonStyle::FrostedGlass => {
            let alpha = ps.specular_rim_alpha.max(if is_dark { 0.24 } else { 0.78 });
            Some(color_with_alpha(ps.specular_rim_color, alpha))
        }
        ButtonStyle::RaisedKeycap => {
            let alpha = ps.specular_rim_alpha.max(if is_dark { 0.14 } else { 0.72 });
            Some(color_with_alpha(ps.specular_rim_color, alpha))
        }
        _ => None,
    };

    let ink_rule = (button_style == ButtonStyle::InkStamp).then(|| {
        if is_active {
            rgba_hsla(pc.primary)
        } else {
            color_with_alpha(pc.outline, 0.85)
        }
    });

    let shadows = match button_style {
        ButtonStyle::HardOffsetBlock => vec![hard_offset_box_shadow(3.0, rgba_hsla(pc.outline))],
        ButtonStyle::RaisedKeycap => {
            let lip_alpha = if is_dark { 0.56 } else { 0.28 };
            vec![BoxShadow {
                color: color_with_alpha(RgbaColor::from_hex(0x0B_0C_0F), lip_alpha),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(0.0),
                spread_radius: px(0.0),
                inset: false,
            }]
        }
        ButtonStyle::TonalPill | ButtonStyle::FrostedGlass
            if is_active || button_style == ButtonStyle::FrostedGlass =>
        {
            shadow_box_shadows(ShadowElevation::Subtle, is_dark)
        }
        _ => Vec::new(),
    };

    PreviewButtonVisual {
        bg,
        hover_bg,
        border,
        border_2,
        fg,
        radius,
        glass_rim,
        ink_rule,
        shadows,
        pad_x: if button_style == ButtonStyle::TonalPill {
            15.0
        } else {
            12.0
        },
    }
}

/// Renders a card-native switch button matching `preview.style.button_style` with WCAG AAA contrast.
pub(super) fn render_preset_switch_button(
    idx: usize,
    preset_id: PresetId,
    preview: &DesignPreset,
    is_active: bool,
    active: &DesignPreset,
    on_action: DemoActionHandler,
) -> impl IntoElement {
    let ps = &preview.style;
    let vis = resolve_preview_button_visual(preview, is_active);
    let label = if is_active {
        "Active Preset".to_string()
    } else {
        format!("Switch to {}", preset_id.label())
    };
    let rim_r = (vis.radius - 1.0).max(0.0);

    h_flex()
        .id(("materials-switch-preset", idx))
        .when(vis.glass_rim.is_some() || vis.ink_rule.is_some(), |this| {
            this.relative()
        })
        .h(px(active.style.spacing.control_height))
        .px(px(vis.pad_x))
        .gap(px(6.0))
        .items_center()
        .justify_center()
        .rounded(px(vis.radius))
        .bg(vis.bg)
        .when_some(vis.border, |this, b| {
            if vis.border_2 {
                this.border_2().border_color(b)
            } else {
                this.border_1().border_color(b)
            }
        })
        .when(!vis.shadows.is_empty(), |this| this.shadow(vis.shadows))
        .cursor_pointer()
        .hover(move |s| s.bg(vis.hover_bg))
        .on_click(move |_, window, cx| {
            on_action(DemoAction::SelectPresetFromMaterials(preset_id), window, cx)
        })
        .when(is_active, |this| {
            this.child(Icon::new(IconName::Check).xsmall().text_color(vis.fg))
        })
        .child(
            div()
                .whitespace_nowrap()
                .text_size(px(ps.typography.caption_px.max(12.0)))
                .font_weight(if vis.border_2 {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(vis.fg)
                .child(label),
        )
        .when_some(vis.glass_rim, |this, rim| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(rim_r))
                    .border_t_1()
                    .border_color(rim),
            )
        })
        .when_some(vis.ink_rule, |this, rule| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(2.0))
                    .bg(rule),
            )
        })
}

/// Renders a preset preview card header using `norel_serif_font(cx)` when `use_serif_headings` is set.
pub(super) fn render_preset_card_header(
    preset_id: PresetId,
    preview: &DesignPreset,
    is_active: bool,
) -> Div {
    let ps = &preview.style;
    let pc = &ps.colors;
    let is_swiss = ps.card_style == CardStyle::HardOffsetCard;
    let (badge_bg, badge_fg, badge_label) = if is_active {
        (pc.primary, pc.on_primary, "Active")
    } else {
        (
            pc.primary_container,
            pc.on_primary_container,
            ps.mode.label(),
        )
    };
    let badge_r = match ps.card_style {
        CardStyle::HardOffsetCard => 0.0,
        CardStyle::BeveledChassis => ps.radius.sm,
        _ => ps.radius.pill,
    };

    let mut header = h_flex()
        .w_full()
        .min_w(px(0.0))
        .items_center()
        .justify_between()
        .gap(px(8.0));

    header = if ps.use_serif_headings {
        header.child(SerifCardTitle {
            text: preset_id.label().into(),
            size_px: ps.typography.subheading_px + 1.0,
            color: rgba_hsla(pc.on_surface),
        })
    } else {
        header.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .text_size(px(ps.typography.subheading_px))
                .font_weight(if is_swiss {
                    FontWeight::EXTRA_BOLD
                } else {
                    FontWeight::SEMIBOLD
                })
                .text_color(rgba_hsla(pc.on_surface))
                .truncate()
                .child(preset_id.label()),
        )
    };

    header.child(
        div()
            .flex_shrink_0()
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(badge_r))
            .bg(rgba_hsla(badge_bg))
            .when(is_swiss, |this| {
                this.border_1().border_color(rgba_hsla(pc.outline))
            })
            .child(
                div()
                    .text_size(px(11.0))
                    .font_weight(if is_swiss {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(rgba_hsla(badge_fg))
                    .child(badge_label),
            ),
    )
}

/// Formats the 5 structural, typography, shadow, and feedback metric rows for a preset preview card.
pub(super) fn preset_metric_rows(preview: &DesignPreset) -> [(&'static str, String); 5] {
    let ps = &preview.style;
    let type_mode = if ps.use_mono_ui {
        "Mono UI"
    } else if ps.use_serif_headings {
        "Serif"
    } else {
        "Sans UI"
    };
    [
        (
            "Shell",
            format!("{} · {}", ps.shell_layout.label(), ps.card_style.label()),
        ),
        (
            "Controls",
            format!("{} · {}", ps.button_style.label(), ps.input_style.label()),
        ),
        (
            "Finish",
            format!("{type_mode} · {}", ps.card_shadow.label()),
        ),
        (
            "Radii",
            format!(
                "{:.0}/{:.0}px · {}",
                ps.radius.card,
                ps.radius.button,
                ps.density.label()
            ),
        ),
        (
            "Feel",
            format!(
                "{} · {}",
                preview.feedback.signature.label(),
                ps.switch_style.label()
            ),
        ),
    ]
}

/// Renders structural layout, typography, shadow, button, and feedback metrics without truncation.
pub(super) fn render_preset_metrics(preview: &DesignPreset, mono_font: &SharedString) -> Div {
    let ps = &preview.style;
    let pc = &ps.colors;
    let rows = preset_metric_rows(preview);

    let mut box_el = v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(4.0))
        .p(px(8.0))
        .rounded(px(ps.radius.md))
        .bg(rgba_hsla(pc.surfaces.surface_container_low));

    for (label, value) in rows {
        box_el = box_el.child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .items_start()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(10.5))
                        .text_color(rgba_hsla(pc.on_surface_muted))
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_right()
                        .text_size(px(10.5))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(pc.on_surface))
                        .child(value),
                ),
        );
    }
    box_el
}

#[cfg(test)]
mod tests {
    use norel_design::{DesignConfig, PlatformCapabilities};

    use super::*;

    #[test]
    fn preview_visuals_and_metrics_cover_all_eight_languages() {
        let caps = PlatformCapabilities::default();
        assert_eq!(PresetId::ALL.len(), 8);
        for id in PresetId::ALL {
            let preset = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
            let vis = resolve_preview_button_visual(&preset, false);
            assert!((vis.radius - preset.style.radius.button).abs() < 1e-6);

            let rows = preset_metric_rows(&preset);
            assert_eq!(rows.len(), 5);
            if id == PresetId::Terminal {
                assert!((vis.radius - 2.0).abs() < 1e-6);
                assert!(rows[2].1.contains("Mono UI"));
            }
            if id == PresetId::Ceramic {
                assert!((vis.radius - 12.0).abs() < 1e-6);
                assert!(rows[2].1.contains("Soft Sculpted"));
            }
        }
    }
}
