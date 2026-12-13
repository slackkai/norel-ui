//! Header bar, prompt composer, and reasoning-mode selector for [`super::ChatAgentPattern`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, IconName, Sizable as _, Size};
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;

use super::chat_agent::ChatAgentPattern;
use super::chat_agent_data::AgentMode;
use super::chat_agent_view::open_threads_sheet;
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg,
};
use crate::badge::NorelBadge;
use crate::segmented::{NorelSegmentItem, NorelSegmentedControl};
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::{density_control_size, norel_mono_font, rgba_to_hsla};

fn render_header_toggle(
    sidebar_open: bool,
    narrow: bool,
    ctrl_size: Size,
    cx: &mut Context<ChatAgentPattern>,
) -> Button {
    if narrow {
        Button::new("chat-open-threads-sheet")
            .with_size(ctrl_size)
            .outline()
            .icon(IconName::PanelLeftOpen)
            .label("Threads")
            .on_click(cx.listener(|_, _, window, cx| {
                let entity = cx.entity();
                open_threads_sheet(entity, window, cx);
            }))
    } else {
        let icon = if sidebar_open {
            IconName::PanelLeftClose
        } else {
            IconName::PanelLeftOpen
        };
        Button::new("chat-toggle-sidebar")
            .with_size(ctrl_size)
            .ghost()
            .icon(icon)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
    }
}

fn chrome_bar(
    py_px: f32,
    corners: PatternCorners,
    edge: PatternEdge,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &Context<ChatAgentPattern>,
) -> gpui_kit::Div {
    let bg = pattern_chrome_bg(PatternSurface::Chrome, chrome, &preset.style, cx);
    apply_chrome_divider(
        apply_corner_radii(
            div().w_full().px(px(12.0)).py(px(py_px)).bg(bg),
            corners,
            chrome.corner_radius,
        ),
        edge,
        chrome,
        &preset.style,
    )
}

/// Renders the conversation header bar with concentric chrome corners and baseline-aligned count.
pub(super) fn render_chat_header(
    pattern: &ChatAgentPattern,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    narrow: bool,
    sidebar_visible: bool,
    cx: &mut Context<ChatAgentPattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let mono_font = norel_mono_font(cx);
    let title = pattern
        .model()
        .active_thread()
        .map_or("Conversation", |t| t.title.as_str())
        .to_string();
    let count_label = format!("{} msgs", pattern.model().active_message_count());
    let left_btn = render_header_toggle(pattern.sidebar_open(), narrow, ctrl_size, cx);
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::TOP_RIGHT.union(PatternCorners::TOP_LEFT.when(!sidebar_visible))
    };

    chrome_bar(8.0, corners, PatternEdge::Bottom, preset, chrome, cx)
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(left_btn)
                .child(
                    Icon::new(IconName::Bot)
                        .small()
                        .text_color(rgba_to_hsla(colors.primary)),
                )
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.body_px))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(colors.on_surface))
                        .child(title),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    NorelStableSlot::label(count_label, ["999 msgs"])
                        .end()
                        .flex()
                        .items_center()
                        .pt(px(1.0))
                        .line_height(px(20.0))
                        .font_family(mono_font)
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_to_hsla(colors.on_surface_muted)),
                )
                .when(narrow, |this| {
                    this.child(
                        Button::new("chat-header-new")
                            .with_size(ctrl_size)
                            .outline()
                            .icon(IconName::Plus)
                            .label("New")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.create_thread(window, cx)),
                            ),
                    )
                }),
        )
}

fn render_mode_controls(
    active_mode: AgentMode,
    narrow: bool,
    ctrl_size: Size,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    if narrow {
        return div()
            .flex()
            .items_center()
            .child(
                Button::new("chat-mode-cycle")
                    .with_size(ctrl_size)
                    .outline()
                    .icon(IconName::Cpu)
                    .child(NorelStableSlot::label(
                        active_mode.label(),
                        AgentMode::ALL_LABELS,
                    ))
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_mode(cx))),
            )
            .into_any_element();
    }

    let entity = cx.entity();
    let items: Vec<NorelSegmentItem> = AgentMode::ALL
        .into_iter()
        .map(|m| NorelSegmentItem::new(m.label(), m.label()))
        .collect();
    NorelSegmentedControl::new("chat-mode-seg", items, active_mode.label())
        .small()
        .full_width(false)
        .on_change(move |value, _, cx| {
            if let Some(mode) = AgentMode::ALL
                .into_iter()
                .find(|m| m.label() == value.as_ref())
            {
                entity.update(cx, |this, cx| this.set_mode(mode, cx));
            }
        })
        .into_any_element()
}

/// Renders the bottom prompt composer, send button, and responsive mode switcher.
pub(super) fn render_composer(
    pattern: &ChatAgentPattern,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    narrow: bool,
    sidebar_visible: bool,
    cx: &mut Context<ChatAgentPattern>,
) -> impl IntoElement + use<> {
    let ctrl_size = density_control_size(preset.style.density);
    let active_mode = pattern.active_mode();
    let mode_controls = render_mode_controls(active_mode, narrow, ctrl_size, cx);
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::BOTTOM_RIGHT.union(PatternCorners::BOTTOM_LEFT.when(!sidebar_visible))
    };

    chrome_bar(10.0, corners, PatternEdge::Top, preset, chrome, cx).child(
        div()
            .w_full()
            .max_w(px(760.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.0))
                            .child(Input::new(pattern.composer_input()).with_size(ctrl_size)),
                    )
                    .child(
                        Button::new("chat-send-btn")
                            .with_size(ctrl_size)
                            .primary()
                            .icon(IconName::ArrowUp)
                            .label("Send")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.submit_composer(window, cx)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(mode_controls)
                    .child(
                        div().flex().items_center().child(
                            NorelStableSlot::new(
                                NorelBadge::new(active_mode.summary()).neutral(),
                                AgentMode::ALL_SUMMARIES,
                            )
                            .end()
                            .text_size(px(11.5)),
                        ),
                    ),
            ),
    )
}
