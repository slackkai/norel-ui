//! `NorelCallout` (all 5 semantic tones + action + dismiss/restore) and `NorelDivider`
//! (horizontal solid/dashed/labeled + vertical solid/dashed) cards for `Overlays & Feedback`.

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelButton, NorelCallout, NorelDivider, NorelSurface};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{render_section_label, rgba_hsla};

/// Renders all five [`norel_ui::NorelCalloutTone`] callout banners with live dismiss & restore.
pub(super) fn render_callouts_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let featured = if state.overlays_callout_dismissed {
        render_callout_restore_bar(preset, on_action)
    } else {
        render_dismissible_info_callout(on_action)
    };

    let tone_grid = div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .w_full()
        .min_w(px(0.0))
        .child(
            div().min_w(px(240.0)).flex_1().child(
                NorelCallout::success("overlays-callout-success", "Contrast Gate Verified")
                    .description(
                        "All semantic foreground and container pairs satisfy WCAG AA and AAA contrast.",
                    ),
            ),
        )
        .child(
            div().min_w(px(240.0)).flex_1().child(
                NorelCallout::warning("overlays-callout-warning", "Density Override Active")
                    .description(
                        "Local spacing overrides adjust control height while preserving alignment.",
                    ),
            ),
        )
        .child(
            div().min_w(px(240.0)).flex_1().child(
                NorelCallout::danger("overlays-callout-danger", "Validation Action Required")
                    .description(
                        "Resolve highlighted configuration conflicts before exporting this preset.",
                    ),
            ),
        )
        .child(
            div().min_w(px(240.0)).flex_1().child(
                NorelCallout::neutral("overlays-callout-neutral", "Editorial Surface Note")
                    .description(
                        "Neutral callouts remain quiet for documentation notes and inline tips.",
                    ),
            ),
        );

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "NorelCallout (All 5 Tones, Action & Dismiss)",
            preset,
        ))
        .child(featured)
        .child(tone_grid)
}

fn render_dismissible_info_callout(on_action: DemoActionHandler) -> Div {
    let h_action = on_action.clone();
    let h_close = on_action;

    div().w_full().min_w(px(0.0)).child(
        NorelCallout::info("overlays-callout-info", "Six Design Languages Synchronized")
            .description(
                "Callouts inherit active card framing, surface elevation, and semantic accent bars.",
            )
            .action(
                NorelButton::new("overlays-callout-info-action")
                    .outline()
                    .small()
                    .icon(IconName::Info)
                    .label("Inspect Status")
                    .on_click(move |_, window, cx| {
                        h_action(
                            DemoAction::ControlTriggered(
                                "NorelCallout action clicked: Inspect Status".into(),
                            ),
                            window,
                            cx,
                        )
                    }),
            )
            .on_close(move |_, window, cx| {
                h_close(DemoAction::SetOverlaysCalloutDismissed(true), window, cx)
            }),
    )
}

fn render_callout_restore_bar(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let colors = &preset.style.colors;

    div().w_full().min_w(px(0.0)).child(
        NorelSurface::new(SurfaceLevel::Low)
            .card()
            .w_full()
            .px(px(14.0))
            .py(px(10.0))
            .child(
                h_flex()
                    .w_full()
                    .min_w(px(0.0))
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_size(px(preset.style.typography.caption_px))
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .child("Info callout dismissed — restore it to test close and action states again."),
                    )
                    .child(
                        NorelButton::new("overlays-callout-restore-btn")
                            .primary()
                            .small()
                            .icon(IconName::RefreshCw)
                            .label("Restore Callout")
                            .on_click(move |_, window, cx| {
                                on_action(
                                    DemoAction::SetOverlaysCalloutDismissed(false),
                                    window,
                                    cx,
                                )
                            }),
                    ),
            ),
    )
}

/// Renders horizontal (solid, dashed, labeled) and vertical (solid, dashed) [`NorelDivider`] rules.
pub(super) fn render_dividers_card(preset: &DesignPreset) -> Div {
    let colors = &preset.style.colors;
    let caption_px = px(preset.style.typography.caption_px);
    let body_px = px(preset.style.typography.body_px);

    let vertical_demo = h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(preset.style.radius.md))
        .bg(rgba_hsla(colors.surfaces.surface_container_low))
        .child(
            div()
                .text_size(body_px)
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_hsla(colors.on_surface))
                .child("Tokens"),
        )
        .child(NorelDivider::vertical().h(px(18.0)))
        .child(
            div()
                .text_size(caption_px)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child("Vertical Solid"),
        )
        .child(NorelDivider::vertical().dashed().h(px(18.0)))
        .child(
            div()
                .text_size(body_px)
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_hsla(colors.on_surface))
                .child("Components"),
        )
        .child(NorelDivider::vertical().dashed().h(px(18.0)))
        .child(
            div()
                .text_size(caption_px)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child("Vertical Dashed"),
        );

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "NorelDivider (Solid, Dashed, Labeled & Vertical)",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(12.0))
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(caption_px)
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child("Horizontal Solid"),
                                )
                                .child(NorelDivider::horizontal()),
                        )
                        .child(
                            v_flex()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(caption_px)
                                        .text_color(rgba_hsla(colors.on_surface_muted))
                                        .child("Horizontal Dashed"),
                                )
                                .child(NorelDivider::horizontal().dashed()),
                        )
                        .child(NorelDivider::horizontal().label("Section Boundary"))
                        .child(
                            NorelDivider::horizontal()
                                .dashed()
                                .label("Optional Dashed Group"),
                        )
                        .child(vertical_demo),
                ),
        )
}
