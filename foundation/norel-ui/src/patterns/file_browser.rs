//! Interactive workspace file browser pattern featuring clickable `.flex_wrap()` breadcrumbs,
//! live filtering, multi-column sortable headers with `NorelStableSlot` arrows, virtualized
//! `uniform_list` inside Structural Inset Framing (`NorelSurface`), and responsive narrow-stage
//! preview sheet.

use std::ops::Range;
use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, IconName, Sizable as _, Size};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, UniformListScrollHandle, Window, div, prelude::FluentBuilder as _,
    px, uniform_list,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::file_browser_data::{FileBrowserModel, FileNode, FileSortKey, VisibleFileRow};
use super::file_browser_preview::{open_file_preview_sheet, render_preview_pane};
use super::file_browser_rows::{
    render_breadcrumbs, render_empty_filter, render_file_row, render_table_header,
};
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg, pattern_root_style, resolve_pattern_chrome,
};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::drawer_reveal::NorelDrawerReveal;
use crate::smooth_scroll::{ScrollbarVisibility, norel_slim_scrollbar};
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_design_preset, density_control_size, norel_mono_font, rgba_to_hsla,
};

type FileSelectHandler = Rc<dyn Fn(&FileNode, &mut Window, &mut App) + 'static>;

/// Interactive workspace file browser pattern with virtualized tree list and collapsible preview.
pub struct FileBrowserPattern {
    model: FileBrowserModel,
    stage_width_px: Option<f32>,
    preview_open: bool,
    preview_fade_gen: u64,
    filter_input: Entity<InputState>,
    list_scroll: UniformListScrollHandle,
    on_select: Option<FileSelectHandler>,
    _subscriptions: Vec<Subscription>,
}

impl FileBrowserPattern {
    /// Creates a new [`FileBrowserPattern`] seeded with the built-in ~200-entry demo tree.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::demo(window, cx)
    }

    /// Creates a demo [`FileBrowserPattern`] seeded with the deterministic ~200-entry tree.
    #[must_use]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(FileBrowserModel::new(), window, cx)
    }

    /// Creates a caller-driven [`FileBrowserPattern`] backed by a custom [`FileBrowserModel`].
    #[must_use]
    pub fn with_model(
        model: FileBrowserModel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let filter_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Filter files by name, path, or kind (.rs, .wgsl, patterns)...")
        });
        let sub = cx.subscribe(&filter_input, |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let prev = this.model.selected_id();
                this.model.set_filter(state.read(cx).value().to_string());
                this.sync_preview_fade(prev);
                cx.notify();
            }
        });

        Self {
            model,
            stage_width_px: None,
            preview_open: true,
            preview_fade_gen: 0,
            filter_input,
            list_scroll: UniformListScrollHandle::new(),
            on_select: None,
            _subscriptions: vec![sub],
        }
    }

    /// Registers a callback invoked whenever the user selects a file or directory row.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(&FileNode, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Read-only access to the underlying [`FileBrowserModel`].
    #[must_use]
    pub const fn model(&self) -> &FileBrowserModel {
        &self.model
    }

    /// Number of currently visible rows in the virtualized workspace file list.
    #[must_use]
    pub fn visible_count(&self) -> usize {
        self.model.visible_count()
    }

    fn sync_preview_fade(&mut self, prev_selected: Option<usize>) {
        if self.model.selected_id() != prev_selected {
            self.preview_fade_gen = self.preview_fade_gen.saturating_add(1);
        }
    }

    pub(super) fn navigate_to(&mut self, folder_id: usize, cx: &mut Context<Self>) {
        let prev = self.model.selected_id();
        self.model.navigate_to(folder_id);
        self.sync_preview_fade(prev);
        cx.notify();
    }

    pub(super) fn clear_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prev = self.model.selected_id();
        self.model.set_filter(String::new());
        self.sync_preview_fade(prev);
        self.filter_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn on_stage_width(&mut self, width_px: f32, cx: &mut Context<Self>) {
        self.stage_width_px = Some(width_px);
        cx.notify();
    }

    pub(super) fn toggle_sort(&mut self, key: FileSortKey, cx: &mut Context<Self>) {
        self.model.toggle_sort(key);
        cx.notify();
    }

    pub(super) fn on_row_click(
        &mut self,
        row: VisibleFileRow,
        click_count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.model.selected_id();
        self.model.select(row.node_id);
        if self.model.node(row.node_id).is_some_and(|n| n.is_dir) {
            if click_count >= 2 {
                self.model.navigate_to(row.node_id);
            } else {
                self.model.toggle_folder(row.node_id);
            }
        }
        self.sync_preview_fade(prev);
        if let (Some(node), Some(cb)) = (
            self.model.node(row.node_id).cloned(),
            self.on_select.clone(),
        ) {
            cb(&node, window, cx);
        }
        cx.notify();
    }

    fn render_preview_toggle(
        &self,
        narrow: bool,
        ctrl_size: Size,
        cx: &mut Context<Self>,
    ) -> Button {
        if narrow {
            Button::new("fb-open-sheet-preview")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::PanelRightOpen)
                .label("Preview")
                .on_click(cx.listener(|this, _, window, cx| {
                    open_file_preview_sheet(this.model.selected_node().cloned(), window, cx);
                }))
        } else {
            let open = self.preview_open;
            Button::new("fb-toggle-preview")
                .with_size(ctrl_size)
                .outline()
                .icon(if open {
                    IconName::PanelRightClose
                } else {
                    IconName::PanelRightOpen
                })
                .child(NorelStableSlot::label(
                    if open { "Hide Preview" } else { "Show Preview" },
                    ["Hide Preview", "Show Preview"],
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.preview_open = !this.preview_open;
                    cx.notify();
                }))
        }
    }

    fn render_toolbar(
        &self,
        narrow: bool,
        preset: &DesignPreset,
        chrome: &PatternChromeMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let ctrl_size = density_control_size(preset.style.density);
        let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
        let mono = norel_mono_font(cx);
        let preview_btn = self.render_preview_toggle(narrow, ctrl_size, cx);
        let status = format!(
            "{} / {} items",
            self.model.visible_count(),
            self.model.total_nodes()
        );
        let corners = if chrome.panel_gap > 0.0 {
            PatternCorners::ALL
        } else {
            PatternCorners::TOP
        };
        let bar = apply_chrome_divider(
            apply_corner_radii(
                div()
                    .w_full()
                    .px(px(12.0))
                    .py(px(8.0))
                    .bg(pattern_chrome_bg(
                        PatternSurface::Chrome,
                        chrome,
                        &preset.style,
                        cx,
                    )),
                corners,
                chrome.corner_radius,
            ),
            PatternEdge::Bottom,
            chrome,
            &preset.style,
        );

        bar.flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .min_w(px(0.0))
                    .child(render_breadcrumbs(&self.model, preset, cx))
                    .child(preview_btn),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .min_w(px(0.0))
                    .child(
                        div().flex_1().min_w(px(160.0)).child(
                            Input::new(&self.filter_input)
                                .with_size(ctrl_size)
                                .prefix(Icon::new(IconName::Search).small().text_color(muted))
                                .cleanable(true),
                        ),
                    )
                    .child(
                        NorelStableSlot::label(status, ["999 / 999 items"])
                            .end()
                            .font_family(mono)
                            .text_size(px(11.0))
                            .text_color(muted),
                    ),
            )
    }

    fn render_list_card(
        &self,
        narrow: bool,
        preset: &DesignPreset,
        chrome: &PatternChromeMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card_r = if chrome.panel_gap > 0.0 {
            chrome.corner_radius
        } else {
            preset.style.radius.card
        };
        let pad = if card_r >= 12.0 { 6.0 } else { 4.0 };
        let inner_r = if card_r <= 0.5 {
            0.0
        } else {
            (card_r - pad).clamp(3.0, 12.0)
        };
        let mono = norel_mono_font(cx);
        let header = render_table_header(
            self.model.sort_key(),
            self.model.sort_direction(),
            narrow,
            inner_r,
            preset,
            &mono,
            cx,
        );
        let count = self.model.visible_count();
        let row_h = preset.style.spacing.list_row_height;
        let preset_snap = preset.clone();

        let body: AnyElement = if count == 0 {
            render_empty_filter(self.model.filter_query(), preset, cx).into_any_element()
        } else {
            let list = uniform_list(
                "fb-virtual-tree",
                count,
                cx.processor(move |this, range: Range<usize>, _, cx| {
                    range
                        .filter_map(|vis_ix| {
                            let &row = this.model.visible_rows().get(vis_ix)?;
                            let node = this.model.node(row.node_id)?;
                            let sel = this.model.selected_id() == Some(row.node_id);
                            Some(render_file_row(
                                row,
                                node,
                                sel,
                                narrow,
                                row_h,
                                inner_r,
                                &preset_snap,
                                &mono,
                                cx,
                            ))
                        })
                        .collect::<Vec<AnyElement>>()
                }),
            )
            .size_full()
            .track_scroll(&self.list_scroll);

            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .child(list)
                .when_some(
                    norel_slim_scrollbar(
                        &self.list_scroll,
                        ScrollbarVisibility::Auto,
                        &preset.style,
                    ),
                    |this, sb| this.child(sb),
                )
                .into_any_element()
        };

        NorelSurface::new(SurfaceLevel::Default)
            .card()
            .when(chrome.panel_gap > 0.0, |s| {
                apply_corner_radii(s.rounded_none(), PatternCorners::ALL, chrome.corner_radius)
            })
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .p(px(pad))
            .child(header)
            .child(body)
    }
}

impl Render for FileBrowserPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let chrome = resolve_pattern_chrome(&preset.style);
        let stage_width = effective_stage_width(self.stage_width_px, window);
        let tier = StageTier::from_width(stage_width);
        let narrow = is_narrow_stage(stage_width);

        let toolbar = self.render_toolbar(narrow, &preset, &chrome, cx);
        let list_card = self.render_list_card(narrow, &preset, &chrome, cx);
        let show_preview = !narrow && self.preview_open;
        let split_gap = if chrome.panel_gap > 0.0 {
            chrome.panel_gap
        } else {
            10.0
        };
        let preview_drawer = NorelDrawerReveal::new("fb-preview-drawer", show_preview, px(300.0))
            .leading_gap(px(split_gap))
            .child(render_preview_pane(
                self.model.selected_node(),
                &preset,
                &chrome,
                self.preview_fade_gen,
                cx,
            ));

        pattern_root_style(div(), &chrome, &preset.style, cx)
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(stage_width_probe(cx.entity(), tier, Self::on_stage_width))
            .child(toolbar)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .when(chrome.panel_gap > 0.0, |d| d.pt(px(chrome.panel_gap)))
                    .when(chrome.panel_gap <= 0.0, |d| d.p(px(10.0)))
                    .child(list_card)
                    .child(preview_drawer),
            )
    }
}
