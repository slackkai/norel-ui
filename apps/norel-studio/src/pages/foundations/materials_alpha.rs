//! Six `CardStyle` paradigm tiles and the 6-tier `BackdropSurfaceAlpha` opacity ladder
//! for `Foundations / Styles & Materials`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px, relative,
};
use norel_design::{
    BackdropCapability, BackdropSurfaceAlpha, CardStyle, DesignPreset, SurfaceLevel,
};
use norel_ui::{NorelButton, NorelButtonVariant, NorelSurface};

use crate::pages::{DemoAction, DemoActionHandler};
use crate::theme_ext::{render_section_label, rgba_hsla};

const fn card_style_description(style: CardStyle) -> &'static str {
    match style {
        CardStyle::HairlineBox => {
            "Precision · 4-sided 1px hairline border, 6px corners, flat lift."
        }
        CardStyle::BorderlessTonal => {
            "Tonal · borderless 5-level HCT container fill, 20px radius, subtle shadow."
        }
        CardStyle::EditorialRule => {
            "Paper · unboxed sheet with top & bottom 1px warm ink rules only, 2px radius."
        }
        CardStyle::SpecularGlass => {
            "Atmosphere · frosted glass, 14px radius, 1px curved top specular rim + shadow."
        }
        CardStyle::BeveledChassis => {
            "Tactile · 8px anodized aluminum module, 1px top highlight, 2px bottom chassis bevel."
        }
        CardStyle::HardOffsetCard => {
            "Swiss · 0px sharp grid card, 2px solid ink border, 3px zero-blur hard offset shadow."
        }
    }
}

/// Renders the 6 `CardStyle` paradigms and 6-tier `BackdropSurfaceAlpha` ladder side by side.
pub(super) fn render_policy_and_alpha_section(
    preset: &DesignPreset,
    effective_backdrop: BackdropCapability,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_card_style_paradigms_card(preset, mono_font))
        .child(render_backdrop_alpha_card(
            preset,
            effective_backdrop,
            mono_font,
            on_action,
        ))
}

fn render_card_style_paradigms_card(
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> NorelSurface {
    let mut col = v_flex().w_full().min_w(px(0.0)).gap(px(10.0));
    for card_style in CardStyle::ALL {
        col = col.child(render_card_style_tile(card_style, preset, mono_font));
    }

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_section_label("6-CardStyle Paradigms", preset))
                .child(col),
        )
}

fn render_card_style_tile(
    card_style: CardStyle,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let is_current = preset.style.card_style == card_style;

    NorelSurface::new(SurfaceLevel::High)
        .card_style(card_style)
        .w_full()
        .p(px(10.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(3.0))
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(preset.style.typography.body_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_hsla(colors.on_surface))
                                .child(card_style.label()),
                        )
                        .when(is_current, |this| {
                            this.child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(11.0))
                                    .font_family(mono_font.clone())
                                    .text_color(rgba_hsla(colors.primary))
                                    .child("ACTIVE"),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(card_style_description(card_style)),
                ),
        )
}

fn alpha_ladder_tiers(active: BackdropSurfaceAlpha) -> [(&'static str, f32, f32, f32); 6] {
    let m = BackdropSurfaceAlpha::MICA;
    let a = BackdropSurfaceAlpha::ACRYLIC;
    [
        (
            "Chrome (Titlebar / Rail)",
            active.chrome,
            m.chrome,
            a.chrome,
        ),
        ("Canvas (Root Bed)", active.canvas, m.canvas, a.canvas),
        ("Island (Floating Stage)", active.island, m.island, a.island),
        ("Card (SpecularGlass)", active.card, m.card, a.card),
        (
            "Elevated (Popovers)",
            active.elevated,
            m.elevated,
            a.elevated,
        ),
        (
            "Specular Rim (Top 1px)",
            active.specular_rim_alpha,
            m.specular_rim_alpha,
            a.specular_rim_alpha,
        ),
    ]
}

fn render_backdrop_alpha_card(
    preset: &DesignPreset,
    effective_backdrop: BackdropCapability,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let active_alpha = BackdropSurfaceAlpha::for_backdrop(effective_backdrop);
    let mut ladder = v_flex().w_full().min_w(px(0.0)).gap(px(8.0));
    for (label, live, mica, acrylic) in alpha_ladder_tiers(active_alpha) {
        ladder = ladder.child(render_alpha_tier_row(
            label, live, mica, acrylic, preset, mono_font,
        ));
    }

    let rim_note = if preset.style.specular_rim_alpha > 0.0 {
        format!(
            " · style rim {:.0}%",
            preset.style.specular_rim_alpha * 100.0
        )
    } else {
        String::new()
    };

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_section_label(
                    "6-Tier Translucent Alpha Ladder",
                    preset,
                ))
                .child(render_backdrop_selector_bar(preset, on_action))
                .child(ladder)
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!(
                            "Effective: {} ({}){rim_note}. Opaque keeps all surfaces 100% solid.",
                            effective_backdrop.label(),
                            if effective_backdrop.is_translucent() {
                                "translucent"
                            } else {
                                "solid fallback"
                            }
                        )),
                ),
        )
}

fn render_backdrop_selector_bar(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let mut buttons = h_flex().w_full().flex_wrap().gap(px(6.0));
    for (idx, cap) in BackdropCapability::ALL.into_iter().enumerate() {
        let selected = preset.config.requested_backdrop == cap;
        let handler = on_action.clone();
        let variant = if selected {
            NorelButtonVariant::Primary
        } else {
            NorelButtonVariant::Outline
        };
        buttons = buttons.child(
            NorelButton::new(("materials-backdrop-btn", idx))
                .small()
                .variant(variant)
                .label(cap.label())
                .on_click(move |_, window, cx| {
                    handler(DemoAction::SelectBackdropFromMaterials(cap), window, cx)
                }),
        );
    }
    buttons
}

fn render_alpha_tier_row(
    label: &'static str,
    live: f32,
    mica: f32,
    acrylic: f32,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let pct = (live * 100.0).round() as u32;
    let mica_pct = (mica * 100.0).round() as u32;
    let acrylic_pct = (acrylic * 100.0).round() as u32;

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(4.0))
        .child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface))
                        .truncate()
                        .child(label),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.0))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!(
                            "live {pct}% · Mica {mica_pct}% · Acrylic {acrylic_pct}%"
                        )),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(rgba_hsla(colors.surfaces.surface_container_high))
                .child(
                    div()
                        .h_full()
                        .w(relative(live.clamp(0.0, 1.0)))
                        .rounded(px(3.0))
                        .bg(rgba_hsla(colors.primary)),
                ),
        )
}
