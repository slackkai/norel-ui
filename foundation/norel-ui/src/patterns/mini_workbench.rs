//! End-to-end interactive application pattern validating `norel-design` + `norel-ui` +
//! upstream `gpui-component` (`NorelNavRail`, `TabBar`, `Input` CJK IME, `h_resizable`,
//! 10,000-row `uniform_list`, `NorelSurface` + `NorelScope`, and `NorelRoot` Dialog/Sheet/Toast).

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{IconName, Sizable as _, h_resizable, resizable_panel};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, UniformListScrollHandle, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::pane::{IntentQueue, ToastLevel, WorkspaceIntent};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::mini_workbench_data::{
    DiagnosticEntry, FilterTab, ScopeDemoMode, WORKBENCH_ROW_COUNT, WorkbenchChannel,
    filter_indices, generate_entries,
};
use super::mini_workbench_inspector::render_inspector_pane;
use super::mini_workbench_list::render_list_pane;
use super::mini_workbench_overlays::{open_workbench_dialog, open_workbench_sheet};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::nav_rail::{NorelNavItem, NorelNavRail};
use crate::root::NorelRoot;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::switch::NorelSwitch;
use crate::theme_bridge::{
    active_design_preset, density_control_size, norel_mono_font, rgba_to_hsla,
};

/// Real interactive miniature workspace pattern demonstrating every layer of Norel's design system.
pub struct MiniWorkbench {
    entries: Vec<DiagnosticEntry>,
    filtered: Vec<u32>,
    channel: WorkbenchChannel,
    tab: FilterTab,
    query: String,
    selected_entry_ix: Option<usize>,
    scope_mode: ScopeDemoMode,
    search_input: Entity<InputState>,
    list_scroll: UniformListScrollHandle,
    bg_scroll_events: usize,
    stage_width: Option<f32>,
    intents: IntentQueue,
    _subscriptions: Vec<Subscription>,
}

impl MiniWorkbench {
    /// Creates a new interactive [`MiniWorkbench`] seeded with 10,000 diagnostic entries.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let entries = generate_entries();
        let filtered: Vec<u32> = (0..entries.len() as u32).collect();
        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Filter 10,000 events (支持中文/English 实时过滤)...")
        });

        let sub = cx.subscribe_in(&search_input, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.recompute_filter();
                cx.notify();
            }
        });

        Self {
            entries,
            filtered,
            channel: WorkbenchChannel::All,
            tab: FilterTab::All,
            query: String::new(),
            selected_entry_ix: Some(0),
            scope_mode: ScopeDemoMode::InheritGlobal,
            search_input,
            list_scroll: UniformListScrollHandle::new(),
            bg_scroll_events: 0,
            stage_width: None,
            intents: IntentQueue::new(),
            _subscriptions: vec![sub],
        }
    }

    /// Opens the scroll-isolated upstream `Sheet` for the currently selected diagnostic entry.
    pub fn open_inspector_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        open_workbench_sheet(
            self.selected_entry(),
            self.scope_mode,
            self.bg_scroll_events,
            window,
            cx,
        );
    }

    /// Opens the upstream `Dialog` to dispatch a diagnostic triage task.
    pub fn open_action_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        open_workbench_dialog(self.selected_entry(), window, cx);
    }

    /// Total generated entries (`10_000`).
    #[must_use]
    pub const fn total_rows(&self) -> usize {
        WORKBENCH_ROW_COUNT
    }

    /// Current filtered row count visible in the virtual list.
    #[must_use]
    pub fn filtered_len(&self) -> usize {
        self.filtered.len()
    }

    /// Count of wheel scroll events received by the background virtual list container.
    #[must_use]
    pub const fn background_scroll_events(&self) -> usize {
        self.bg_scroll_events
    }

    pub(super) fn list_scroll_handle(&self) -> &UniformListScrollHandle {
        &self.list_scroll
    }

    pub(super) fn filtered_index_at(&self, visible_ix: usize) -> usize {
        self.filtered.get(visible_ix).copied().unwrap_or(0) as usize
    }

    pub(super) fn entry_at(&self, entry_ix: usize) -> Option<DiagnosticEntry> {
        self.entries.get(entry_ix).copied()
    }

    pub(super) fn is_entry_selected(&self, entry_ix: usize) -> bool {
        self.selected_entry_ix == Some(entry_ix)
    }

    pub(super) fn select_entry(&mut self, entry_ix: usize, cx: &mut Context<Self>) {
        self.selected_entry_ix = Some(entry_ix);
        cx.notify();
    }

    pub(super) fn record_background_scroll(&mut self, cx: &mut Context<Self>) {
        self.bg_scroll_events = self.bg_scroll_events.saturating_add(1);
        cx.notify();
    }

    pub(super) fn cycle_scope_demo(&mut self, cx: &mut Context<Self>) {
        self.scope_mode = self.scope_mode.next();
        cx.notify();
    }

    pub(super) fn toggle_selected_pin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ix) = self.selected_entry_ix else {
            return;
        };
        if let Some(entry) = self.entries.get_mut(ix) {
            entry.pinned = !entry.pinned;
            let state = if entry.pinned { "pinned" } else { "unpinned" };
            let msg = format!("Event #{:05} {state}.", entry.seq);
            self.intents.push(WorkspaceIntent::ShowToast {
                level: ToastLevel::Info,
                message: msg,
            });
            self.flush_intents(window, cx);
            if self.tab == FilterTab::Pinned {
                self.recompute_filter();
            }
            cx.notify();
        }
    }

    fn selected_entry(&self) -> Option<DiagnosticEntry> {
        self.selected_entry_ix
            .and_then(|ix| self.entries.get(ix).copied())
    }

    fn recompute_filter(&mut self) {
        self.filtered = filter_indices(&self.entries, self.channel, self.tab, &self.query);
        if let Some(current) = self.selected_entry_ix {
            let current_u32 = current as u32;
            if !self.filtered.contains(&current_u32) {
                self.selected_entry_ix = self.filtered.first().map(|&ix| ix as usize);
            }
        } else {
            self.selected_entry_ix = self.filtered.first().map(|&ix| ix as usize);
        }
    }

    fn set_stage_width(&mut self, width: f32, cx: &mut Context<Self>) {
        self.stage_width = Some(width);
        cx.notify();
    }

    fn flush_intents(&mut self, window: &mut Window, cx: &mut App) {
        for intent in self.intents.drain_all() {
            if let WorkspaceIntent::ShowToast { level, message } = intent {
                NorelRoot::push_toast(level, "MiniWorkbench", message, window, cx);
            }
        }
    }

    fn render_toolbar(
        &self,
        preset: &DesignPreset,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let ctrl_size = density_control_size(preset.style.density);
        // Use `Underline` variant (`radius == 0`, `inner_radius == 0`) so `Tab` never combines
        // `.rounded(>0)` + `.overflow_hidden()` on one node (which triggers `gpui-fast`'s
        // whole-window `FastRoundedClip` scene re-compilation and per-frame clip textures).
        let tab_bar = TabBar::new("wb-filter-tabs")
            .underline()
            .with_size(ctrl_size)
            .selected_index(self.tab.index())
            .on_click(cx.listener(|this, ix: &usize, _, cx| {
                this.tab = FilterTab::from_index(*ix);
                this.recompute_filter();
                cx.notify();
            }))
            .child(Tab::new().label("All Events"))
            .child(Tab::new().label("Warnings & Errors"))
            .child(Tab::new().label("Pinned"));

        let actions = self.render_toolbar_actions(ctrl_size, narrow, cx);
        let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
        let border = rgba_to_hsla(preset.style.colors.outline_variant);
        let mono_font = norel_mono_font(cx);

        NorelSurface::new(SurfaceLevel::Low)
            .rounded_none()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(border)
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
                    .child(tab_bar)
                    .child(actions),
            )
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
                            .child(Input::new(&self.search_input).with_size(ctrl_size)),
                    )
                    .child(
                        NorelStableSlot::label(
                            format!(
                                "{:5} / {} · {} scrolls",
                                self.filtered.len(),
                                WORKBENCH_ROW_COUNT,
                                self.bg_scroll_events
                            ),
                            ["10000 / 10000 · 9999 scrolls"],
                        )
                        .end()
                        .font_family(mono_font)
                        .text_size(px(11.0))
                        .text_color(muted),
                    ),
            )
    }

    fn render_toolbar_actions(
        &self,
        ctrl_size: gpui_kit::component::Size,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let entity = cx.entity();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .when(narrow, |this| {
                this.child(
                    Button::new("wb-narrow-detail")
                        .with_size(ctrl_size)
                        .outline()
                        .icon(IconName::PanelRightOpen)
                        .label("Detail")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_inspector_sheet(window, cx);
                        })),
                )
            })
            .child(
                NorelSwitch::new("wb-pinned-only-switch")
                    .checked(self.tab == FilterTab::Pinned)
                    .label("Pinned Only")
                    .on_change(move |checked, _, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.tab = if checked {
                                FilterTab::Pinned
                            } else {
                                FilterTab::All
                            };
                            this.recompute_filter();
                            cx.notify();
                        });
                    }),
            )
            .child(
                Button::new("wb-new-task")
                    .with_size(ctrl_size)
                    .primary()
                    .icon(IconName::Plus)
                    .label("New Task")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_action_dialog(window, cx);
                    })),
            )
            .when(!narrow, |this| {
                this.child(
                    Button::new("wb-settings-sheet")
                        .with_size(ctrl_size)
                        .outline()
                        .icon(IconName::Settings2)
                        .label("Settings Sheet")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_inspector_sheet(window, cx);
                        })),
                )
            })
            .child(
                Button::new("wb-push-toast")
                    .with_size(ctrl_size)
                    .ghost()
                    .icon(IconName::Bell)
                    .label("Notify")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.intents.push(WorkspaceIntent::ShowToast {
                            level: ToastLevel::Success,
                            message: format!(
                                "Stream '{}' active ({} / {} rows visible)",
                                this.channel.label(),
                                this.filtered.len(),
                                WORKBENCH_ROW_COUNT
                            ),
                        });
                        this.flush_intents(window, cx);
                    })),
            )
    }
}

impl Render for MiniWorkbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let stage_w = effective_stage_width(self.stage_width, window);
        let tier = StageTier::from_width(stage_w);
        let narrow = is_narrow_stage(stage_w);
        let probe = stage_width_probe(cx.entity(), tier, Self::set_stage_width);

        let nav_items = vec![
            NorelNavItem::new("all", "All", IconName::LayoutDashboard).section("Streams"),
            NorelNavItem::new("runtime", "Runtime", IconName::Cpu).section("Streams"),
            NorelNavItem::new("network", "Network", IconName::Network).section("Streams"),
            NorelNavItem::new("security", "Security", IconName::TriangleAlert).section("Streams"),
        ];

        let nav = NorelNavRail::new("wb-nav-rail", nav_items, self.channel.id())
            .collapsed(narrow)
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.channel = WorkbenchChannel::from_id(id.as_ref());
                this.recompute_filter();
                cx.notify();
            }));

        let toolbar = self.render_toolbar(&preset, narrow, cx);
        let list_pane = render_list_pane(self, &preset, cx);

        let body = if narrow {
            list_pane.into_any_element()
        } else {
            let inspector = render_inspector_pane(
                self.selected_entry(),
                self.scope_mode,
                self.bg_scroll_events,
                &preset,
                cx,
            );
            h_resizable("wb-main-split")
                .child(
                    resizable_panel()
                        .size_range(px(280.0)..px(1400.0))
                        .child(list_pane),
                )
                .child(
                    resizable_panel()
                        .size(px(320.0))
                        .fixed()
                        .size_range(px(240.0)..px(520.0))
                        .child(inspector),
                )
                .into_any_element()
        };

        div()
            .relative()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .overflow_hidden()
            .bg(rgba_to_hsla(preset.style.colors.surfaces.surface))
            .child(probe)
            .child(nav)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .child(toolbar)
                    .child(div().flex_1().min_h(px(0.0)).min_w(px(0.0)).child(body)),
            )
    }
}
