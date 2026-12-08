//! Header, category sidebar, and `NorelExpand` unsaved-changes banner for
//! [`super::SettingsPattern`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;

use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg,
};
use super::settings::SettingsPattern;
use super::settings_data::{SETTING_COUNT, SettingsCategory};
use crate::button::NorelButtonSize;
use crate::expand::NorelExpand;
use crate::feedback::NorelFeedbackLayer;
use crate::stable_slot::NorelStableSlot;
use crate::tabs::{NorelTabItem, NorelTabs, TabStyle};
use crate::theme_bridge::{density_control_size, norel_mono_font, rgba_to_hsla};

/// Renders the top search bar and narrow-mode [`NorelTabs`] category switcher.
pub(super) fn render_header(
    pattern: &SettingsPattern,
    narrow: bool,
    match_count: usize,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let (fg, muted) = (
        rgba_to_hsla(colors.on_surface),
        rgba_to_hsla(colors.on_surface_muted),
    );
    let mono_font = norel_mono_font(cx);
    let status = if pattern.is_searching() {
        format!("{match_count} / {SETTING_COUNT} matched")
    } else {
        format!("{SETTING_COUNT} settings · 4 groups")
    };
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::TOP
    };
    let hdr = apply_corner_radii(
        div().bg(pattern_chrome_bg(
            PatternSurface::Chrome,
            chrome,
            &preset.style,
            cx,
        )),
        corners,
        chrome.corner_radius,
    );

    apply_chrome_divider(hdr, PatternEdge::Bottom, chrome, &preset.style)
        .w_full()
        .when(chrome.panel_gap > 0.0, |d| d.mb(px(chrome.panel_gap)))
        .px(px(14.0))
        .pt(px(10.0))
        .pb(px(if narrow { 4.0 } else { 10.0 }))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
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
                        .child(Icon::new(IconName::Settings).size(px(15.0)).text_color(fg))
                        .child(
                            div()
                                .text_size(px(preset.style.typography.subheading_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("Workspace Settings"),
                        ),
                )
                .child(
                    NorelStableSlot::label(status, ["12 settings · 4 groups", "12 / 12 matched"])
                        .end()
                        .font_family(mono_font)
                        .text_size(px(11.0))
                        .text_color(muted),
                ),
        )
        .child(
            div().w_full().min_w(px(0.0)).child(
                Input::new(pattern.search_input_entity())
                    .with_size(ctrl_size)
                    .prefix(Icon::new(IconName::Search).small().text_color(muted))
                    .cleanable(true),
            ),
        )
        .when(narrow, |this| {
            let tab_items: Vec<NorelTabItem> = SettingsCategory::ALL
                .into_iter()
                .map(|cat| NorelTabItem::new(cat.id(), cat.label()))
                .collect();
            let tabs = NorelTabs::new(
                "settings-narrow-tabs",
                tab_items,
                pattern.active_category().id(),
            )
            .tab_style(TabStyle::Auto)
            .size(NorelButtonSize::Auto)
            .on_select(cx.listener(|this, id: &SharedString, window, cx| {
                this.select_category(SettingsCategory::from_id(id.as_ref()), window, cx);
            }));
            this.child(div().w_full().min_w(px(0.0)).child(tabs))
        })
}

/// Renders the pinned bottom `NorelExpand` unsaved-changes commit bar.
pub(super) fn render_dirty_bar(
    is_dirty: bool,
    display_count: usize,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let mono = norel_mono_font(cx);
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::BOTTOM
    };
    let bar_shell = apply_corner_radii(
        div().bg(pattern_chrome_bg(
            PatternSurface::Raised,
            chrome,
            &preset.style,
            cx,
        )),
        corners,
        chrome.corner_radius,
    );

    let bar = apply_chrome_divider(bar_shell, PatternEdge::Top, chrome, &preset.style)
        .w_full()
        .px(px(14.0))
        .py(px(8.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(
                    Icon::new(IconName::Info)
                        .size(px(14.0))
                        .text_color(rgba_to_hsla(c.primary)),
                )
                .child(
                    NorelStableSlot::label(format!("{display_count} unsaved"), ["12 unsaved"])
                        .center()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(preset.style.radius.sm))
                        .bg(rgba_to_hsla(c.primary_container))
                        .font_family(mono)
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(c.on_primary_container)),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_to_hsla(c.on_surface))
                        .child("Pending edits ready to commit."),
                ),
        )
        .child(render_dirty_actions(ctrl_size, cx));

    NorelExpand::new("settings-dirty-expand", is_dirty)
        .flex_shrink_0()
        .child(
            div()
                .w_full()
                .when(chrome.panel_gap > 0.0, |d| d.pt(px(chrome.panel_gap)))
                .child(bar),
        )
}

fn render_dirty_actions(
    ctrl_size: gpui_kit::component::Size,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .child(
            Button::new("settings-reset-btn")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::Undo2)
                .label("Reset")
                .on_click(cx.listener(|this, _, window, cx| this.reset_changes(window, cx))),
        )
        .child(
            Button::new("settings-apply-btn")
                .with_size(ctrl_size)
                .primary()
                .icon(IconName::Check)
                .label("Apply")
                .on_click(cx.listener(|this, _, window, cx| this.apply_changes(window, cx))),
        )
}

/// Renders the left category navigation sidebar used on medium/wide stages (`>= 680px`).
pub(super) fn render_category_sidebar(
    pattern: &SettingsPattern,
    is_dirty: bool,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let mono = norel_mono_font(cx);
    let mut stack = div().flex().flex_col().gap(px(4.0));
    for cat in SettingsCategory::ALL {
        stack = stack.child(render_sidebar_row(pattern, cat, preset, &mono, cx));
    }
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::BOTTOM_LEFT.when(!is_dirty)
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

    apply_chrome_divider(panel, PatternEdge::Right, chrome, &preset.style)
        .w(px(212.0))
        .flex_shrink_0()
        .h_full()
        .min_h(px(0.0))
        .p(px(10.0))
        .child(stack)
}

fn render_sidebar_row(
    pattern: &SettingsPattern,
    cat: SettingsCategory,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    let sel = !pattern.is_searching() && pattern.active_category() == cat;
    let dirty_in_cat = pattern.dirty_count_in(cat);
    let fg = rgba_to_hsla(if sel {
        c.on_secondary_container
    } else {
        c.on_surface
    });
    let sub_fg = rgba_to_hsla(if sel {
        c.on_secondary_container
    } else {
        c.on_surface_muted
    });
    let radius = preset.style.radius.md;

    let label_box = div()
        .flex()
        .flex_col()
        .min_w(px(0.0))
        .child(
            div()
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .child(cat.label()),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(sub_fg)
                .child(cat.subtitle()),
        );

    div()
        .rounded(px(radius))
        .when(sel, |this| this.bg(rgba_to_hsla(c.secondary_container)))
        .child(
            NorelFeedbackLayer::new(("settings-cat", cat.index()))
                .corner_radius(px(radius))
                .px(px(10.0))
                .py(px(8.0))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.select_category(cat, window, cx)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .min_w(px(0.0))
                                .child(Icon::new(category_icon(cat)).size(px(15.0)).text_color(fg))
                                .child(label_box),
                        )
                        .child(
                            NorelStableSlot::label(format!("{dirty_in_cat}"), ["12"])
                                .center()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(px(preset.style.radius.pill))
                                .bg(rgba_to_hsla(c.primary_container))
                                .font_family(mono.clone())
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_to_hsla(c.on_primary_container))
                                .opacity(if dirty_in_cat > 0 { 1.0 } else { 0.0 }),
                        ),
                ),
        )
}

fn category_icon(category: SettingsCategory) -> IconName {
    match category {
        SettingsCategory::Appearance => IconName::Palette,
        SettingsCategory::Behavior => IconName::Settings2,
        SettingsCategory::Keybindings => IconName::Cpu,
        SettingsCategory::Network => IconName::Globe,
    }
}

/// Renders the active category or cross-category search section header.
pub(super) fn render_section_heading(
    pattern: &SettingsPattern,
    match_count: usize,
    preset: &DesignPreset,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let searching = pattern.is_searching();
    let active = pattern.active_category();
    let (title, caption) = if searching {
        (
            "Cross-Category Search Results",
            format!(
                "Showing {match_count} match(es) across all 4 categories for \"{}\".",
                pattern.query_trimmed()
            ),
        )
    } else {
        (active.label(), active.subtitle().to_string())
    };

    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.subheading_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(colors.on_surface))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_to_hsla(colors.on_surface_muted))
                        .child(caption),
                ),
        )
        .when(searching, |this| {
            this.child(
                Button::new("settings-clear-query")
                    .with_size(density_control_size(preset.style.density))
                    .ghost()
                    .icon(IconName::Close)
                    .label("Clear")
                    .on_click(cx.listener(|this, _, window, cx| this.clear_search(window, cx))),
            )
        })
}
