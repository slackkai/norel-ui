//! Right-hand detail inspector pane for [`super::MiniWorkbench`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{IconName, Sizable as _};
use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::mini_workbench::MiniWorkbench;
use super::mini_workbench_data::{DiagnosticEntry, EventSeverity, ScopeDemoMode};
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg, wrap_content_fade,
};
use crate::feedback::NorelFeedbackLayer;
use crate::smooth_scroll::NorelSmoothScroll;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::surface_style::{BorderKind, SurfaceRequest, resolve_surface_visual};
use crate::theme_bridge::{
    active_backdrop_status, density_control_size, norel_mono_font, rgba_to_hsla,
};

pub(super) fn render_inspector_pane(
    wb: &MiniWorkbench,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<MiniWorkbench>,
) -> impl IntoElement + use<> {
    let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
    let mono = norel_mono_font(cx);

    let detail_card = match wb.selected_entry() {
        Some(item) => {
            render_entry_card(item, wb.labels_for(item), preset, mono, cx).into_any_element()
        }
        None => NorelSurface::new(SurfaceLevel::Default)
            .card()
            .p(px(14.0))
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(muted)
                    .child("No diagnostic entry matches the current filter."),
            )
            .into_any_element(),
    };
    let faded_detail = wrap_content_fade(
        "wb-insp",
        wb.selection_gen,
        cx.reduce_motion(),
        div().w_full().min_w(px(0.0)).child(detail_card),
    );
    let scope_demo = wb
        .demo
        .then(|| render_scope_demo_card(wb.scope_mode, wb.background_scroll_events(), preset, cx));
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::BOTTOM_RIGHT
    };
    let panel = apply_corner_radii(
        div().bg(pattern_chrome_bg(
            PatternSurface::Chrome,
            chrome,
            &preset.style,
            cx,
        )),
        corners,
        chrome.corner_radius,
    );

    apply_chrome_divider(panel, PatternEdge::Left, chrome, &preset.style)
        .h_full()
        .w_full()
        .min_w(px(0.0))
        .child(
            NorelSmoothScroll::new("wb-inspector-scroll")
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .p(px(12.0))
                .child(
                    div()
                        .w_full()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(faded_detail)
                        .children(scope_demo),
                ),
        )
}

fn scoped_card_inner_radius(
    scope: norel_design::spec::NorelScope,
    preset: &DesignPreset,
    cx: &Context<MiniWorkbench>,
) -> f32 {
    let visual = resolve_surface_visual(
        &preset.style,
        &preset.feedback,
        SurfaceRequest {
            level: SurfaceLevel::Default,
            is_card: true,
            card_style_override: None,
            specular_rim_override: None,
            scope,
            backdrop: active_backdrop_status(cx).0,
        },
    );
    let border_inset = match visual.border_kind {
        BorderKind::Full1 => 1.0,
        BorderKind::Full2 => 2.0,
        BorderKind::None | BorderKind::TopBottomOnly => 0.0,
    };
    (visual.radius - border_inset).max(0.0)
}

fn render_scope_demo_card(
    scope_mode: ScopeDemoMode,
    bg_scrolls: usize,
    preset: &DesignPreset,
    cx: &mut Context<MiniWorkbench>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let fg = rgba_to_hsla(colors.on_surface);
    let muted = rgba_to_hsla(colors.on_surface_muted);
    let scope = scope_mode.to_scope(colors.primary);
    let card_radius = scoped_card_inner_radius(scope, preset, cx);

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .scope(scope)
        .min_w(px(0.0))
        .child(
            NorelFeedbackLayer::new("wb-scope-feedback")
                .corner_radius(px(card_radius))
                .scope(scope)
                .p(px(12.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cycle_scope_demo(cx);
                }))
                .child(
                    div()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .min_w(px(0.0))
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .min_w(px(0.0))
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg)
                                        .child("Local NorelScope Override"),
                                )
                                .child(
                                    NorelStableSlot::label(
                                        scope_mode.label(),
                                        ScopeDemoMode::ALL_LABELS,
                                    )
                                    .center()
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(preset.style.radius.sm))
                                    .border_1()
                                    .border_color(rgba_to_hsla(colors.outline_variant))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(fg),
                                ),
                        )
                        .child(
                            div()
                                .min_w(px(0.0))
                                .text_size(px(11.5))
                                .text_color(muted)
                                .child(format!(
                                    "Active preset: {} ({}) · Click card for Ink Ripple / scope cycle · Bg scrolls: {}",
                                    preset.id.label(),
                                    preset.style.surface_policy.label(),
                                    bg_scrolls
                                )),
                        ),
                ),
        )
}

fn render_entry_card(
    item: DiagnosticEntry,
    labels: super::DiagnosticLabels,
    preset: &DesignPreset,
    mono_font: SharedString,
    cx: &mut Context<MiniWorkbench>,
) -> impl IntoElement {
    let colors = &preset.style.colors;
    let fg = rgba_to_hsla(colors.on_surface);
    let muted = rgba_to_hsla(colors.on_surface_muted);
    let ctrl_size = density_control_size(preset.style.density);
    let (sev_bg, sev_fg) = severity_colors(item.severity, preset);
    let header = render_entry_header(
        item,
        labels.timestamp,
        preset,
        mono_font.clone(),
        sev_bg,
        sev_fg,
    );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(0.0))
        .p(px(14.0))
        .child(
            div()
                .min_w(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(header)
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(fg)
                        .child(labels.message),
                )
                .child(
                    div()
                        .min_w(px(0.0))
                        .font_family(mono_font)
                        .text_size(px(11.5))
                        .text_color(muted)
                        .child(format!(
                            "module: {} · pinned: {}",
                            labels.module,
                            if item.pinned { "yes" } else { "no" }
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .pt(px(4.0))
                        .child(
                            Button::new("wb-toggle-pin")
                                .with_size(ctrl_size)
                                .outline()
                                .icon(if item.pinned {
                                    IconName::StarFill
                                } else {
                                    IconName::Star
                                })
                                .child(NorelStableSlot::label(
                                    if item.pinned { "Unpin" } else { "Pin Event" },
                                    ["Pin Event", "Unpin"],
                                ))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_selected_pin(window, cx);
                                })),
                        )
                        .child(
                            Button::new("wb-open-sheet")
                                .with_size(ctrl_size)
                                .primary()
                                .icon(IconName::PanelRightOpen)
                                .label("Inspect Sheet")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_inspector_sheet(window, cx);
                                })),
                        ),
                ),
        )
}

fn render_entry_header(
    item: DiagnosticEntry,
    timestamp: SharedString,
    preset: &DesignPreset,
    mono_font: SharedString,
    sev_bg: gpui_kit::Hsla,
    sev_fg: gpui_kit::Hsla,
) -> impl IntoElement {
    let fg = rgba_to_hsla(preset.style.colors.on_surface);
    let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
    let seq = item.seq;

    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .min_w(px(0.0))
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(preset.style.radius.sm))
                        .bg(sev_bg)
                        .text_color(sev_fg)
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .whitespace_nowrap()
                        .child(item.severity.tag()),
                )
                .child(
                    div()
                        .font_family(mono_font.clone())
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .whitespace_nowrap()
                        .child(format!("Event #{seq:05}")),
                ),
        )
        .child(
            NorelStableSlot::label(
                if timestamp.is_empty() {
                    format!("{:3} ms", item.latency_ms)
                } else {
                    format!("{} · {:3} ms", timestamp, item.latency_ms)
                },
                if timestamp.is_empty() {
                    ["999 ms"]
                } else {
                    ["23:59:59 · 999 ms"]
                },
            )
            .end()
            .font_family(mono_font)
            .text_size(px(11.0))
            .text_color(muted),
        )
}

pub(super) fn severity_colors(
    severity: EventSeverity,
    preset: &DesignPreset,
) -> (gpui_kit::Hsla, gpui_kit::Hsla) {
    let c = &preset.style.colors;
    match severity {
        EventSeverity::Info => (
            rgba_to_hsla(c.secondary_container),
            rgba_to_hsla(c.on_secondary_container),
        ),
        EventSeverity::Success => (
            rgba_to_hsla(c.success_container),
            rgba_to_hsla(c.on_success_container),
        ),
        EventSeverity::Warning => (
            rgba_to_hsla(c.warning_container),
            rgba_to_hsla(c.on_warning_container),
        ),
        EventSeverity::Error => (
            rgba_to_hsla(c.danger_container),
            rgba_to_hsla(c.on_danger_container),
        ),
    }
}
