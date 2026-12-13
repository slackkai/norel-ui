//! Collapsible thread sidebar and narrow-stage left Sheet drawer for
//! [`super::ChatAgentPattern`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, IconName, Placement, Sizable as _};
use gpui_kit::{
    AnyElement, App, Context, Entity, FontWeight, Hsla, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, px,
};
use norel_design::preset::DesignPreset;

use super::chat_agent::ChatAgentPattern;
use super::chat_agent_data::ChatThread;
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg,
};
use crate::feedback::NorelFeedbackLayer;
use crate::root::NorelRoot;
use crate::smooth_scroll::NorelSmoothScroll;
use crate::theme_bridge::{
    active_design_preset, density_control_size, norel_mono_font, rgba_to_hsla,
};

fn render_sidebar_header(
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<ChatAgentPattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    apply_chrome_divider(
        div().w_full().px(px(10.0)).py(px(10.0)),
        PatternEdge::Bottom,
        chrome,
        &preset.style,
    )
    .flex()
    .items_center()
    .justify_between()
    .gap(px(6.0))
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(
                Icon::new(IconName::Inbox)
                    .small()
                    .text_color(rgba_to_hsla(colors.on_surface_muted)),
            )
            .child(
                div()
                    .text_size(px(preset.style.typography.caption_px))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba_to_hsla(colors.on_surface_muted))
                    .child("THREADS"),
            ),
    )
    .child(
        Button::new("chat-sidebar-new")
            .with_size(ctrl_size)
            .primary()
            .icon(IconName::Plus)
            .label("New Thread")
            .on_click(cx.listener(|this, _, window, cx| this.create_thread(window, cx))),
    )
}

/// Desktop left thread sidebar (`>= 680px`) with `+ New Thread` action and `NorelFeedbackLayer` rows.
pub(super) fn render_thread_sidebar(
    pattern: &ChatAgentPattern,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<ChatAgentPattern>,
) -> impl IntoElement + use<> {
    let active_id = pattern.model().active_thread_id();
    let entity = cx.entity();
    let mono = norel_mono_font(cx);
    let rows: Vec<AnyElement> = pattern
        .model()
        .threads()
        .iter()
        .map(|t| {
            render_thread_row(
                "chat-thread-row",
                t,
                t.id == active_id,
                preset,
                entity.clone(),
                false,
                &mono,
            )
        })
        .collect();

    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::LEFT
    };
    let bg = pattern_chrome_bg(PatternSurface::Chrome, chrome, &preset.style, cx);
    let container = apply_chrome_divider(
        apply_corner_radii(
            div()
                .w(px(236.0))
                .h_full()
                .min_h(px(0.0))
                .flex_shrink_0()
                .bg(bg),
            corners,
            chrome.corner_radius,
        ),
        PatternEdge::Right,
        chrome,
        &preset.style,
    );

    container
        .flex()
        .flex_col()
        .child(render_sidebar_header(preset, chrome, cx))
        .child(
            NorelSmoothScroll::new("chat-sidebar-scroll")
                .track_scroll(pattern.sidebar_scroll())
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .p(px(8.0))
                .child(
                    div()
                        .w_full()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .children(rows),
                ),
        )
}

/// Narrow-stage (`< 680px`) left sheet drawer allowing thread switching and creation.
pub(super) fn open_threads_sheet(
    entity: Entity<ChatAgentPattern>,
    window: &mut Window,
    cx: &mut App,
) {
    NorelRoot::open_sheet(Placement::Left, window, cx, move |sheet, _, cx| {
        let preset = active_design_preset(cx);
        let ctrl_size = density_control_size(preset.style.density);
        let mono = norel_mono_font(cx);
        let (threads, active_id) = {
            let s = entity.read(cx);
            (s.model().threads().to_vec(), s.model().active_thread_id())
        };
        let rows: Vec<AnyElement> = threads
            .iter()
            .map(|t| {
                render_thread_row(
                    "chat-sheet-thread",
                    t,
                    t.id == active_id,
                    &preset,
                    entity.clone(),
                    true,
                    &mono,
                )
            })
            .collect();
        let new_entity = entity.clone();

        sheet
            .size(px(300.0))
            .title("Agent Threads")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .pb(px(12.0))
                    .child(
                        Button::new("chat-sheet-new-thread")
                            .with_size(ctrl_size)
                            .primary()
                            .icon(IconName::Plus)
                            .label("New Thread")
                            .on_click(move |_, window, cx| {
                                new_entity.update(cx, |this, cx| this.create_thread(window, cx));
                                NorelRoot::close_sheet(window, cx);
                            }),
                    )
                    .children(rows),
            )
            .footer(
                div().flex().justify_end().w_full().child(
                    Button::new("chat-sheet-close")
                        .with_size(ctrl_size)
                        .outline()
                        .label("Close")
                        .on_click(|_, window, cx| NorelRoot::close_sheet(window, cx)),
                ),
            )
    });
}

fn render_thread_row(
    id_prefix: &'static str,
    thread: &ChatThread,
    selected: bool,
    preset: &DesignPreset,
    entity: Entity<ChatAgentPattern>,
    close_sheet: bool,
    mono: &SharedString,
) -> AnyElement {
    let colors = &preset.style.colors;
    let bg = if selected {
        rgba_to_hsla(colors.secondary_container)
    } else {
        Hsla::transparent_black()
    };
    let title_fg = if selected {
        rgba_to_hsla(colors.on_secondary_container)
    } else {
        rgba_to_hsla(colors.on_surface)
    };
    let muted = rgba_to_hsla(colors.on_surface_muted);
    let tid = thread.id;
    let preview: String = thread.preview().chars().take(54).collect();

    NorelFeedbackLayer::new((id_prefix, tid))
        .corner_radius(px(preset.style.radius.md))
        .w_full()
        .min_w(px(0.0))
        .px(px(10.0))
        .py(px(8.0))
        .bg(bg)
        .on_click(move |_, window, cx| {
            entity.update(cx, |this, cx| this.select_thread(tid, window, cx));
            if close_sheet {
                NorelRoot::close_sheet(window, cx);
            }
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .min_w(px(0.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_size(px(12.5))
                                .font_weight(if selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(title_fg)
                                .truncate()
                                .child(thread.title.clone()),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_family(mono.clone())
                                .text_size(px(10.5))
                                .text_color(muted)
                                .whitespace_nowrap()
                                .child(thread.updated_at.clone()),
                        ),
                )
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(11.0))
                        .text_color(muted)
                        .truncate()
                        .child(preview),
                ),
        )
        .into_any_element()
}
