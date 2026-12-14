//! Responsive 8-language [`NorelMasterDetail`] layout for CRUD, CRM, device-inspector,
//! and record-editing business screens.

use std::rc::Rc;

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement as _, Pixels, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::spec::{StyleSpec, SurfaceLevel};

use crate::button::NorelButton;
use crate::empty_state::NorelEmptyState;
use crate::patterns::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg, pattern_root_style, resolve_pattern_chrome,
};
use crate::theme_bridge::{active_surface_bg, rgba_to_hsla, with_active_design_state};

type ActionCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Responsive 8-language master-detail shell pairing a searchable left list pane with a right
/// detail editor pane, sticky dirty footer, automatic empty state, and narrow-screen back switch.
#[derive(IntoElement)]
pub struct NorelMasterDetail {
    master_width: Pixels,
    narrow: bool,
    has_selection: bool,
    back_label: SharedString,
    empty_title: SharedString,
    empty_description: SharedString,
    empty_icon: IconName,
    master_header: Option<AnyElement>,
    master_content: Option<AnyElement>,
    detail_header: Option<AnyElement>,
    detail_content: Option<AnyElement>,
    detail_footer: Option<AnyElement>,
    on_back: Option<ActionCallback>,
    style: StyleRefinement,
}

impl Default for NorelMasterDetail {
    fn default() -> Self {
        Self::new()
    }
}

impl NorelMasterDetail {
    /// Creates a new [`NorelMasterDetail`] container with default `300px` master pane width.
    #[must_use]
    pub fn new() -> Self {
        Self {
            master_width: px(300.0),
            narrow: false,
            has_selection: true,
            back_label: "Back to List".into(),
            empty_title: "No Record Selected".into(),
            empty_description: "Select an item from the list to view or edit its details.".into(),
            empty_icon: IconName::Inbox,
            master_header: None,
            master_content: None,
            detail_header: None,
            detail_content: None,
            detail_footer: None,
            on_back: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the fixed width of the left master list pane on wide stages (clamped `>= 200px`).
    #[must_use]
    pub fn master_width(mut self, width: Pixels) -> Self {
        self.master_width = width.max(px(200.0));
        self
    }

    /// Toggles narrow-screen single-pane mode (`< 680px`): shows detail when selected with a Back
    /// button, or master list when unselected.
    #[must_use]
    pub fn narrow(mut self, narrow: bool) -> Self {
        self.narrow = narrow;
        self
    }

    /// Controls whether a record is currently active in the detail pane.
    #[must_use]
    pub fn has_selection(mut self, has_selection: bool) -> Self {
        self.has_selection = has_selection;
        self
    }

    /// Customizes the Back button label shown in narrow single-pane detail mode.
    #[must_use]
    pub fn back_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back_label = label.into();
        self
    }

    /// Customizes the empty-state copy rendered when `has_selection(false)`.
    #[must_use]
    pub fn empty_state(
        mut self,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        self.empty_title = title.into();
        self.empty_description = description.into();
        self.empty_icon = icon;
        self
    }

    /// Sets the top search/action header inside the master pane.
    #[must_use]
    pub fn master_header(mut self, el: impl IntoElement) -> Self {
        self.master_header = Some(el.into_any_element());
        self
    }

    /// Sets the scrollable list body inside the master pane (works directly with upstream `List`
    /// + `NorelListRow`, `uniform_list`, or `NorelSmoothScroll`).
    #[must_use]
    pub fn master_content(mut self, el: impl IntoElement) -> Self {
        self.master_content = Some(el.into_any_element());
        self
    }

    /// Sets the top header bar inside the detail pane.
    #[must_use]
    pub fn detail_header(mut self, el: impl IntoElement) -> Self {
        self.detail_header = Some(el.into_any_element());
        self
    }

    /// Sets the main form/content body inside the detail pane.
    #[must_use]
    pub fn detail_content(mut self, el: impl IntoElement) -> Self {
        self.detail_content = Some(el.into_any_element());
        self
    }

    /// Sets the pinned bottom action bar (e.g. [`super::NorelDirtyBar`]) inside the detail pane.
    #[must_use]
    pub fn detail_footer(mut self, el: impl IntoElement) -> Self {
        self.detail_footer = Some(el.into_any_element());
        self
    }

    /// Registers the Back action invoked in narrow single-pane mode to return to the master list.
    #[must_use]
    pub fn on_back(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelMasterDetail {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn render_master_pane(
    master_width: Pixels,
    narrow: bool,
    master_header: Option<AnyElement>,
    master_content: Option<AnyElement>,
    chrome: &PatternChromeMetrics,
    style: &StyleSpec,
    cx: &App,
) -> impl IntoElement + use<> {
    let corners = if chrome.panel_gap > 0.0 || narrow {
        PatternCorners::ALL
    } else {
        PatternCorners::LEFT
    };
    let shell = apply_corner_radii(
        v_flex().bg(pattern_chrome_bg(PatternSurface::Chrome, chrome, style, cx)),
        corners,
        chrome.corner_radius,
    );
    let pane = if narrow {
        shell.flex_1().w_full()
    } else {
        apply_chrome_divider(shell, PatternEdge::Right, chrome, style)
            .w(master_width)
            .flex_shrink_0()
    };
    pane.h_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .when_some(master_header, |this, hdr| {
            this.child(apply_chrome_divider(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .flex_shrink_0()
                    .p(px(10.0))
                    .child(hdr),
                PatternEdge::Bottom,
                chrome,
                style,
            ))
        })
        .when_some(master_content, |this, body| {
            this.child(
                div()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .child(body),
            )
        })
}

struct DetailPaneSlots {
    narrow: bool,
    has_selection: bool,
    back_label: SharedString,
    empty_title: SharedString,
    empty_description: SharedString,
    empty_icon: IconName,
    detail_header: Option<AnyElement>,
    detail_content: Option<AnyElement>,
    detail_footer: Option<AnyElement>,
    on_back: Option<ActionCallback>,
}

fn render_detail_pane(
    slots: DetailPaneSlots,
    chrome: &PatternChromeMetrics,
    style: &StyleSpec,
    cx: &App,
) -> impl IntoElement + use<> {
    let corners = if chrome.panel_gap > 0.0 || slots.narrow {
        PatternCorners::ALL
    } else {
        PatternCorners::RIGHT
    };
    let shell = apply_corner_radii(
        v_flex().bg(rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx))),
        corners,
        chrome.corner_radius,
    );

    if !slots.has_selection {
        return shell
            .flex_1()
            .h_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .items_center()
            .justify_center()
            .p(px(24.0))
            .child(
                NorelEmptyState::new(slots.empty_title)
                    .description(slots.empty_description)
                    .icon(slots.empty_icon),
            );
    }

    let back_btn = (slots.narrow && slots.on_back.is_some()).then(|| {
        let on_back = slots.on_back;
        NorelButton::new("master-detail-back")
            .ghost()
            .small()
            .icon(IconName::PanelLeftOpen)
            .label(slots.back_label)
            .on_click(move |ev, w, cx| {
                if let Some(cb) = &on_back {
                    cb(ev, w, cx);
                }
            })
    });

    shell
        .flex_1()
        .h_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .when(
            back_btn.is_some() || slots.detail_header.is_some(),
            |this| {
                this.child(apply_chrome_divider(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .flex_shrink_0()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(14.0))
                        .py(px(10.0))
                        .when_some(back_btn, |row, btn| {
                            row.child(div().flex_shrink_0().child(btn))
                        })
                        .when_some(slots.detail_header, |row, hdr| {
                            row.child(div().flex_1().min_w(px(0.0)).child(hdr))
                        }),
                    PatternEdge::Bottom,
                    chrome,
                    style,
                ))
            },
        )
        .when_some(slots.detail_content, |this, body| {
            this.child(
                div()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .child(body),
            )
        })
        .when_some(slots.detail_footer, |this, footer| {
            this.child(div().w_full().min_w(px(0.0)).flex_shrink_0().child(footer))
        })
}

const fn resolve_pane_visibility(narrow: bool, has_selection: bool) -> (bool, bool) {
    (!narrow || !has_selection, !narrow || has_selection)
}

impl RenderOnce for NorelMasterDetail {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        with_active_design_state(cx, |preset, _| {
            let style = &preset.style;
            let chrome = resolve_pattern_chrome(style);

            let (show_master, show_detail) =
                resolve_pane_visibility(self.narrow, self.has_selection);

            let master_pane = show_master.then(|| {
                render_master_pane(
                    self.master_width,
                    self.narrow,
                    self.master_header,
                    self.master_content,
                    &chrome,
                    style,
                    cx,
                )
            });
            let detail_pane = show_detail.then(|| {
                render_detail_pane(
                    DetailPaneSlots {
                        narrow: self.narrow,
                        has_selection: self.has_selection,
                        back_label: self.back_label,
                        empty_title: self.empty_title,
                        empty_description: self.empty_description,
                        empty_icon: self.empty_icon,
                        detail_header: self.detail_header,
                        detail_content: self.detail_content,
                        detail_footer: self.detail_footer,
                        on_back: self.on_back,
                    },
                    &chrome,
                    style,
                    cx,
                )
            });

            let mut root = pattern_root_style(h_flex(), &chrome, style, cx)
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .when(!self.narrow && chrome.panel_gap > 0.0, |d| {
                    d.gap(px(chrome.panel_gap))
                })
                .when_some(master_pane, |this, pane| this.child(pane))
                .when_some(detail_pane, |this, pane| this.child(pane));
            root.style().refine(&self.style);
            root
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_detail_clamps_width_and_switches_panes_cleanly_on_narrow_stages() {
        let clamped = NorelMasterDetail::new().master_width(px(120.0));
        assert_eq!(clamped.master_width, px(200.0));

        let wide = NorelMasterDetail::new().master_width(px(340.0));
        assert_eq!(wide.master_width, px(340.0));

        assert_eq!(resolve_pane_visibility(false, false), (true, true));
        assert_eq!(resolve_pane_visibility(false, true), (true, true));
        assert_eq!(resolve_pane_visibility(true, false), (true, false));
        assert_eq!(resolve_pane_visibility(true, true), (false, true));
    }
}
