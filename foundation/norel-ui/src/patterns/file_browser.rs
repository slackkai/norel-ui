//! Interactive ~200-entry workspace file browser pattern featuring clickable `.flex_wrap()`
//! breadcrumbs, live filtering, multi-column sortable headers with `NorelStableSlot` arrows,
//! virtualized `uniform_list` inside Structural Inset Framing (`NorelSurface`), and responsive
//! narrow-stage preview sheet.

use std::ops::Range;

use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Subscription, UniformListScrollHandle, Window, div,
    prelude::FluentBuilder as _, px, uniform_list,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::file_browser_data::{FileBrowserModel, VisibleFileRow};
use super::file_browser_preview::{
    open_file_preview_sheet, render_empty_filter, render_preview_pane,
};
use super::file_browser_rows::{render_file_row, render_sort_header};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::feedback::NorelFeedbackLayer;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_design_preset, density_control_size, norel_mono_font, rgba_to_hsla,
};

pub use super::file_browser_data::{FileSortKey, SortDirection};

/// Interactive workspace file browser pattern with virtualized tree list and collapsible preview.
pub struct FileBrowserPattern {
    model: FileBrowserModel,
    stage_width_px: Option<f32>,
    preview_open: bool,
    filter_input: Entity<InputState>,
    list_scroll: UniformListScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl FileBrowserPattern {
    /// Creates a new [`FileBrowserPattern`] seeded with the deterministic ~200-entry tree.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Filter files by name, path, or kind (.rs, .wgsl, patterns)...")
        });
        let sub = cx.subscribe(&filter_input, |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.model.set_filter(state.read(cx).value().to_string());
                cx.notify();
            }
        });

        Self {
            model: FileBrowserModel::new(),
            stage_width_px: None,
            preview_open: true,
            filter_input,
            list_scroll: UniformListScrollHandle::new(),
            _subscriptions: vec![sub],
        }
    }

    /// Number of currently visible rows in the virtualized workspace file list.
    #[must_use]
    pub fn visible_count(&self) -> usize {
        self.model.visible_count()
    }

    pub(super) fn navigate_to(&mut self, folder_id: usize, cx: &mut Context<Self>) {
        self.model.navigate_to(folder_id);
        cx.notify();
    }

    pub(super) fn clear_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.set_filter(String::new());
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
        cx: &mut Context<Self>,
    ) {
        self.model.select(row.node_id);
        if self.model.node(row.node_id).is_some_and(|n| n.is_dir) {
            if click_count >= 2 {
                self.model.navigate_to(row.node_id);
            } else {
                self.model.toggle_folder(row.node_id);
            }
        }
        cx.notify();
    }

    fn render_toolbar(
        &self,
        narrow: bool,
        preset: &DesignPreset,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let c = &preset.style.colors;
        let ctrl_size = density_control_size(preset.style.density);
        let muted = rgba_to_hsla(c.on_surface_muted);
        let mono = norel_mono_font(cx);

        let preview_btn = if narrow {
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
        };

        let status = format!(
            "{} / {} items",
            self.model.visible_count(),
            self.model.total_nodes()
        );

        NorelSurface::new(SurfaceLevel::Low)
            .rounded_none()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(rgba_to_hsla(c.outline_variant))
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
                    .min_w(px(0.0))
                    .child(self.render_breadcrumbs(preset, cx))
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

    fn render_breadcrumbs(
        &self,
        preset: &DesignPreset,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let c = &preset.style.colors;
        let fg = rgba_to_hsla(c.on_surface);
        let muted = rgba_to_hsla(c.on_surface_muted);
        let radius = preset.style.radius.sm;
        let crumbs = self.model.breadcrumbs();
        let last_ix = crumbs.len().saturating_sub(1);

        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.0))
            .min_w(px(0.0));
        for (ix, (folder_id, label)) in crumbs.into_iter().enumerate() {
            if ix > 0 {
                bar = bar.child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(12.0))
                        .text_color(muted),
                );
            }
            let is_current = ix == last_ix;
            bar = bar.child(
                NorelFeedbackLayer::new(("fb-crumb", folder_id))
                    .corner_radius(px(radius))
                    .px(px(6.0))
                    .py(px(3.0))
                    .on_click(cx.listener(move |this, _, _, cx| this.navigate_to(folder_id, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .when(ix == 0, |this| {
                                this.child(
                                    Icon::new(IconName::HardDrive)
                                        .size(px(13.0))
                                        .text_color(muted),
                                )
                            })
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(if is_current {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if is_current { fg } else { muted })
                                    .whitespace_nowrap()
                                    .child(label),
                            ),
                    ),
            );
        }
        bar
    }

    fn render_table_header(
        &self,
        narrow: bool,
        inner_r: f32,
        preset: &DesignPreset,
        mono: &SharedString,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let c = &preset.style.colors;
        let active_key = self.model.sort_key();
        let active_dir = self.model.sort_direction();

        div()
            .h(px(32.0))
            .flex_shrink_0()
            .px(px(10.0))
            .mb(px(4.0))
            .rounded(px(inner_r))
            .bg(rgba_to_hsla(c.surfaces.surface_container_low))
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(div().flex_1().min_w(px(0.0)).child(render_sort_header(
                FileSortKey::Name,
                active_key,
                active_dir,
                None,
                false,
                preset,
                mono,
                cx,
            )))
            .child(render_sort_header(
                FileSortKey::Kind,
                active_key,
                active_dir,
                Some(&["Markdown", "Kind ↑"]),
                false,
                preset,
                mono,
                cx,
            ))
            .when(!narrow, |this| {
                this.child(render_sort_header(
                    FileSortKey::Size,
                    active_key,
                    active_dir,
                    Some(&["999.9 KB", "Size ↑"]),
                    true,
                    preset,
                    mono,
                    cx,
                ))
                .child(render_sort_header(
                    FileSortKey::Modified,
                    active_key,
                    active_dir,
                    Some(&["2026-12-06 10:15", "Modified ↑"]),
                    true,
                    preset,
                    mono,
                    cx,
                ))
            })
    }

    fn render_list_card(
        &self,
        narrow: bool,
        preset: &DesignPreset,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card_r = preset.style.radius.card;
        let pad = if card_r >= 12.0 { 10.0 } else { 4.0 };
        let inner_r = (card_r - pad).clamp(4.0, 12.0);
        let mono = norel_mono_font(cx);
        let header = self.render_table_header(narrow, inner_r, preset, &mono, cx);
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
                .child(Scrollbar::vertical(&self.list_scroll))
                .into_any_element()
        };

        NorelSurface::new(SurfaceLevel::Default)
            .card()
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
        let stage_width = effective_stage_width(self.stage_width_px, window);
        let tier = StageTier::from_width(stage_width);
        let narrow = is_narrow_stage(stage_width);

        let toolbar = self.render_toolbar(narrow, &preset, cx);
        let list_card = self.render_list_card(narrow, &preset, cx);
        let show_preview = !narrow && self.preview_open;

        div()
            .relative()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .bg(rgba_to_hsla(preset.style.colors.surfaces.surface))
            .child(stage_width_probe(cx.entity(), tier, Self::on_stage_width))
            .child(toolbar)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .p(px(10.0))
                    .gap(px(10.0))
                    .child(list_card)
                    .when(show_preview, |this| {
                        this.child(render_preview_pane(self.model.selected_node(), &preset, cx))
                    }),
            )
    }
}
