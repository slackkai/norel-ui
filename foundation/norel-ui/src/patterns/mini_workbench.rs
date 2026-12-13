//! End-to-end interactive application pattern validating `norel-design` + `norel-ui` +
//! upstream `gpui-component` (`NorelNavRail`, `NorelTabs`, `Input` CJK IME, `h_resizable`,
//! virtualized `uniform_list`, `NorelSurface` + `NorelScope`, and `NorelRoot` Dialog/Sheet/Toast).

use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{IconName, h_resizable, resizable_panel};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, UniformListScrollHandle, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::pane::{IntentQueue, ToastLevel, WorkspaceIntent};

#[cfg(any(feature = "demo-data", test))]
use super::mini_workbench_data::generate_entries;
use super::mini_workbench_data::{DiagnosticEntry, FilterTab, ScopeDemoMode, WorkbenchChannel};
#[path = "workbench_host.rs"]
mod host;
use super::mini_workbench_inspector::render_inspector_pane;
use super::mini_workbench_list::render_list_pane;
#[cfg(any(feature = "demo-data", test))]
use super::mini_workbench_overlays::{open_workbench_dialog, open_workbench_sheet};
use super::mini_workbench_toolbar::render_toolbar;
use super::pattern_chrome::{
    PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider, apply_corner_radii,
    pattern_chrome_bg, pattern_root_style, resolve_pattern_chrome,
};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::nav_rail::{NorelNavItem, NorelNavRail};
use crate::root::NorelRoot;
use crate::theme_bridge::active_design_preset;
pub use host::DiagnosticLabels;

type EntryCallback = Rc<dyn Fn(DiagnosticEntry, &mut Window, &mut App) + 'static>;

/// Real interactive miniature workspace pattern demonstrating every layer of Norel's design system.
pub struct MiniWorkbench {
    labels: Option<host::LabelProvider>,
    pub(super) demo: bool,
    entries: Vec<DiagnosticEntry>,
    filtered: Vec<u32>,
    channel: WorkbenchChannel,
    tab: FilterTab,
    query: String,
    selected_entry_ix: Option<usize>,
    pub(super) selection_gen: u64,
    pub(super) scope_mode: ScopeDemoMode,
    search_input: Entity<InputState>,
    list_scroll: UniformListScrollHandle,
    bg_scroll_events: usize,
    stage_width: Option<f32>,
    intents: IntentQueue,
    on_select: Option<EntryCallback>,
    on_change: Option<EntryCallback>,
    _subscriptions: Vec<Subscription>,
}

impl MiniWorkbench {
    /// Legacy demo when demo-data is enabled, otherwise an empty host view.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        #[cfg(any(feature = "demo-data", test))]
        {
            Self::demo(window, cx)
        }
        #[cfg(not(any(feature = "demo-data", test)))]
        {
            Self::with_entries(Vec::new(), window, cx)
        }
    }

    /// Creates a demo [`MiniWorkbench`] seeded with 10,000 deterministic diagnostic entries.
    #[must_use]
    #[cfg(any(feature = "demo-data", test))]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self::with_entries(generate_entries(), window, cx);
        view.demo = true;
        view
    }

    /// Creates a caller-driven [`MiniWorkbench`] backed by custom `entries`.
    #[must_use]
    pub fn with_entries(
        entries: Vec<DiagnosticEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let filtered: Vec<u32> = (0..entries.len() as u32).collect();
        let selected_entry_ix = (!entries.is_empty()).then_some(0);
        let placeholder = "Filter events...";
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));

        let sub = cx.subscribe_in(&search_input, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.recompute_filter();
                cx.notify();
            }
        });

        Self {
            entries,
            labels: None,
            demo: false,
            filtered,
            channel: WorkbenchChannel::All,
            tab: FilterTab::All,
            query: String::new(),
            selected_entry_ix,
            selection_gen: 0,
            scope_mode: ScopeDemoMode::InheritGlobal,
            search_input,
            list_scroll: UniformListScrollHandle::new(),
            bg_scroll_events: 0,
            stage_width: None,
            intents: IntentQueue::new(),
            on_select: None,
            on_change: None,
            _subscriptions: vec![sub],
        }
    }

    /// Registers a callback invoked whenever a user selects an entry in the stream list.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(DiagnosticEntry, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked whenever an entry is modified (e.g. pin toggled).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(DiagnosticEntry, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Opens the scroll-isolated upstream `Sheet` for the currently selected diagnostic entry.
    pub fn open_inspector_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(any(feature = "demo-data", test))]
        if self.demo {
            open_workbench_sheet(
                self.selected_entry(),
                self.scope_mode,
                self.bg_scroll_events,
                window,
                cx,
            );
            return;
        }
        self.host_detail(window, cx);
    }

    /// Opens the upstream `Dialog` to dispatch a diagnostic triage task.
    pub fn open_action_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(any(feature = "demo-data", test))]
        if self.demo {
            open_workbench_dialog(self.selected_entry(), window, cx);
        }
        #[cfg(not(any(feature = "demo-data", test)))]
        let _ = (window, cx);
    }

    /// Total entries managed by this workbench instance.
    #[must_use]
    pub fn total_rows(&self) -> usize {
        self.entries.len()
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

    pub(super) fn search_input(&self) -> &Entity<InputState> {
        &self.search_input
    }

    pub(super) const fn active_tab(&self) -> FilterTab {
        self.tab
    }

    pub(super) fn set_filter_tab(&mut self, tab: FilterTab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.recompute_filter();
        cx.notify();
    }

    pub(super) fn notify_stream_status(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.intents.push(WorkspaceIntent::ShowToast {
            level: ToastLevel::Success,
            message: format!(
                "Stream '{}' active ({} / {} rows visible)",
                self.channel.label(),
                self.filtered.len(),
                self.entries.len()
            ),
        });
        self.flush_intents(window, cx);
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

    pub(super) fn select_entry(
        &mut self,
        entry_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected_entry_ix != Some(entry_ix) {
            self.selection_gen = self.selection_gen.saturating_add(1);
        }
        self.selected_entry_ix = Some(entry_ix);
        if let (Some(entry), Some(cb)) =
            (self.entries.get(entry_ix).copied(), self.on_select.clone())
        {
            cb(entry, window, cx);
        }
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
        let updated = if let Some(entry) = self.entries.get_mut(ix) {
            entry.pinned = !entry.pinned;
            Some(*entry)
        } else {
            None
        };
        if let Some(entry) = updated {
            if self.demo || self.on_change.is_none() {
                let state = if entry.pinned { "pinned" } else { "unpinned" };
                let msg = format!("Event #{:05} {state}.", entry.seq);
                self.intents.push(WorkspaceIntent::ShowToast {
                    level: ToastLevel::Info,
                    message: msg,
                });
                self.flush_intents(window, cx);
            }
            if self.tab == FilterTab::Pinned {
                self.recompute_filter();
            }
            if let Some(cb) = self.on_change.clone() {
                cb(entry, window, cx);
            }
            cx.notify();
        }
    }

    pub(super) fn selected_entry(&self) -> Option<DiagnosticEntry> {
        self.selected_entry_ix
            .and_then(|ix| self.entries.get(ix).copied())
    }

    fn recompute_filter(&mut self) {
        self.filtered = self.filter_host();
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
        let title = if self.demo {
            "MiniWorkbench"
        } else {
            "Workbench"
        };
        for intent in self.intents.drain_all() {
            if let WorkspaceIntent::ShowToast { level, message } = intent {
                NorelRoot::push_toast(level, title, message, window, cx);
            }
        }
    }
    fn render_nav_rail(
        &self,
        preset: &norel_design::preset::DesignPreset,
        chrome: &super::pattern_chrome::PatternChromeMetrics,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let nav_items = vec![
            NorelNavItem::new("all", "All", IconName::LayoutDashboard).section("Streams"),
            NorelNavItem::new("runtime", "Runtime", IconName::Cpu).section("Streams"),
            NorelNavItem::new("network", "Network", IconName::Network).section("Streams"),
            NorelNavItem::new("security", "Security", IconName::TriangleAlert).section("Streams"),
        ];
        let nav_corners = if chrome.panel_gap > 0.0 {
            PatternCorners::ALL
        } else {
            PatternCorners::LEFT
        };
        apply_chrome_divider(
            apply_corner_radii(
                NorelNavRail::new("wb-nav-rail", nav_items, self.channel.id())
                    .collapsed(narrow)
                    .bg(pattern_chrome_bg(
                        PatternSurface::Chrome,
                        chrome,
                        &preset.style,
                        cx,
                    ))
                    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                        this.channel = WorkbenchChannel::from_id(id.as_ref());
                        this.recompute_filter();
                        cx.notify();
                    })),
                nav_corners,
                chrome.corner_radius,
            ),
            PatternEdge::Right,
            chrome,
            &preset.style,
        )
    }
}

impl Render for MiniWorkbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let chrome = resolve_pattern_chrome(&preset.style);
        let stage_w = effective_stage_width(self.stage_width, window);
        let tier = StageTier::from_width(stage_w);
        let narrow = is_narrow_stage(stage_w);
        let probe = stage_width_probe(cx.entity(), tier, Self::set_stage_width);

        let nav = self
            .demo
            .then(|| self.render_nav_rail(&preset, &chrome, narrow, cx));
        let toolbar = render_toolbar(self, &preset, &chrome, narrow, cx);
        let list_pane = render_list_pane(self, &preset, &chrome, cx);

        let body = if narrow {
            list_pane.into_any_element()
        } else {
            let inspector = render_inspector_pane(self, &preset, &chrome, cx);
            let inspector_slot = div()
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .when(chrome.panel_gap > 0.0, |d| d.pl(px(chrome.panel_gap)))
                .child(inspector);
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
                        .child(inspector_slot),
                )
                .into_any_element()
        };

        pattern_root_style(div(), &chrome, &preset.style, cx)
            .relative()
            .flex()
            .when(chrome.panel_gap > 0.0, |d| d.gap(px(chrome.panel_gap)))
            .overflow_hidden()
            .child(probe)
            .when_some(nav, |d, nav| d.child(nav))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .when(chrome.panel_gap > 0.0, |d| d.gap(px(chrome.panel_gap)))
                    .child(toolbar)
                    .child(div().flex_1().min_h(px(0.0)).min_w(px(0.0)).child(body)),
            )
    }
}
