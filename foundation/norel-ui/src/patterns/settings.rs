//! Interactive multi-category workspace settings pattern built on `norel-ui` primitives
//! (`NorelSwitch`, `NorelTabs`, `NorelExpand`, `NorelFeedbackLayer`, `NorelStableSlot`,
//! `NorelSurface`, `NorelRoot`) and upstream `gpui-component` (`Input`, `Slider`, `Button`).

use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::pane::ToastLevel;

use super::pattern_chrome::{pattern_root_style, resolve_pattern_chrome, wrap_content_fade};
use super::settings_chrome::{
    render_category_sidebar, render_dirty_bar, render_header, render_section_heading,
};
use super::settings_data::{
    SettingId, SettingKind, SettingValue, SettingsModel, setting_descriptor,
};
use super::settings_rows::render_settings_card;
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::root::NorelRoot;
use crate::smooth_scroll::NorelSmoothScroll;
use crate::theme_bridge::active_design_preset;

pub use super::settings_data::SettingsCategory;

type SettingChangeHandler = Rc<dyn Fn(SettingId, &SettingValue, &mut Window, &mut App) + 'static>;
type SettingsApplyHandler = Rc<dyn Fn(&SettingsModel, &mut Window, &mut App) + 'static>;

/// Interactive workspace settings pattern with bilingual cross-category search, dirty tracking,
/// `NorelExpand` commit bar, and responsive narrow-stage `NorelTabs` collapse.
pub struct SettingsPattern {
    model: SettingsModel,
    last_nonzero_dirty: usize,
    category_fade_gen: u64,
    stage_width_px: Option<f32>,
    search_input: Entity<InputState>,
    ui_scale_slider: Entity<SliderState>,
    autosave_slider: Entity<SliderState>,
    timeout_slider: Entity<SliderState>,
    chord_input: Entity<InputState>,
    proxy_input: Entity<InputState>,
    on_change: Option<SettingChangeHandler>,
    on_apply: Option<SettingsApplyHandler>,
    on_request: Option<SettingsApplyHandler>,
    demo: bool,
    _subscriptions: Vec<Subscription>,
}

impl SettingsPattern {
    /// Creates a new interactive [`SettingsPattern`] backed by workspace default preferences.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(SettingsModel::new(), window, cx)
    }

    /// Creates a demo [`SettingsPattern`] seeded with default workspace preferences.
    #[must_use]
    #[cfg(any(feature = "demo-data", test))]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self::with_model(
            SettingsModel::with_values([(
                SettingId::ProxyEndpoint,
                SettingValue::Text("https://proxy.norel.local:8443".into()),
            )]),
            window,
            cx,
        );
        view.demo = true;
        view
    }

    /// Creates a caller-driven [`SettingsPattern`] backed by a custom [`SettingsModel`].
    #[must_use]
    pub fn with_model(model: SettingsModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(model.query().to_owned())
                .placeholder("Search settings (English / 中文: proxy, 代理, 自动保存, 快捷键)...")
        });
        let ui_scale_slider = build_slider(SettingId::UiScale, &model, cx);
        let autosave_slider = build_slider(SettingId::AutosaveDelayMs, &model, cx);
        let timeout_slider = build_slider(SettingId::TimeoutSecs, &model, cx);
        let chord_input = build_text_input(SettingId::ChordPrefix, &model, window, cx);
        let proxy_input = build_text_input(SettingId::ProxyEndpoint, &model, window, cx);

        let subscriptions = vec![
            cx.subscribe(&search_input, |this, state, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.model.set_query(state.read(cx).value().to_string());
                    cx.notify();
                }
            }),
            subscribe_slider(SettingId::UiScale, &ui_scale_slider, window, cx),
            subscribe_slider(SettingId::AutosaveDelayMs, &autosave_slider, window, cx),
            subscribe_slider(SettingId::TimeoutSecs, &timeout_slider, window, cx),
            subscribe_text(SettingId::ChordPrefix, &chord_input, window, cx),
            subscribe_text(SettingId::ProxyEndpoint, &proxy_input, window, cx),
        ];

        let initial_dirty = model.dirty_count().max(1);
        Self {
            model,
            last_nonzero_dirty: initial_dirty,
            category_fade_gen: 0,
            stage_width_px: None,
            search_input,
            ui_scale_slider,
            autosave_slider,
            timeout_slider,
            chord_input,
            proxy_input,
            on_change: None,
            on_apply: None,
            on_request: None,
            demo: false,
            _subscriptions: subscriptions,
        }
    }

    /// Registers a callback invoked whenever any setting draft value is modified.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(SettingId, &SettingValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when pending changes are committed via Apply.
    #[must_use]
    pub fn on_apply(
        mut self,
        handler: impl Fn(&SettingsModel, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_request = None;
        self.on_apply = Some(Rc::new(handler));
        self
    }

    /// Ask the host to persist a draft. No optimistic commit or success toast.
    /// The handler runs after this update, so it may call set_model with a committed snapshot.
    #[must_use]
    pub fn on_apply_request(
        mut self,
        handler: impl Fn(&SettingsModel, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_apply = None;
        self.on_request = Some(Rc::new(handler));
        self
    }

    /// Replace the draft and its committed baseline without reconnecting input subscriptions.
    pub fn set_model(&mut self, model: SettingsModel, window: &mut Window, cx: &mut Context<Self>) {
        self.model = model;
        let query = self.model.query().to_owned();
        if self.search_input.read(cx).value().as_str() != query {
            self.search_input
                .update(cx, |s, cx| s.set_value(query, window, cx));
        }
        self.sync_dirty_display();
        self.sync_controls(window, cx);
    }

    /// Exposes a read-only view of the underlying [`SettingsModel`].
    #[must_use]
    pub const fn model(&self) -> &SettingsModel {
        &self.model
    }

    /// Number of settings currently modified relative to their last applied values.
    #[must_use]
    pub fn dirty_count(&self) -> usize {
        self.model.dirty_count()
    }

    /// Currently active settings category when search is empty.
    #[must_use]
    pub const fn active_category(&self) -> SettingsCategory {
        self.model.active_category()
    }

    pub(super) fn search_input_entity(&self) -> &Entity<InputState> {
        &self.search_input
    }
    pub(super) fn is_searching(&self) -> bool {
        !self.model.query().trim().is_empty()
    }
    pub(super) fn query_trimmed(&self) -> &str {
        self.model.query().trim()
    }
    pub(super) fn dirty_count_in(&self, cat: SettingsCategory) -> usize {
        self.model.dirty_count_in(cat)
    }
    pub(super) fn bool_value(&self, id: SettingId) -> bool {
        self.model.bool_value(id)
    }
    pub(super) fn choice_value(&self, id: SettingId) -> usize {
        self.model.choice_value(id)
    }
    pub(super) fn number_value(&self, id: SettingId) -> f32 {
        self.model.number_value(id)
    }
    pub(super) fn is_setting_dirty(&self, id: SettingId) -> bool {
        self.model.is_item_dirty(id)
    }

    pub(super) fn slider_entity(&self, id: SettingId) -> Option<&Entity<SliderState>> {
        match id {
            SettingId::UiScale => Some(&self.ui_scale_slider),
            SettingId::AutosaveDelayMs => Some(&self.autosave_slider),
            SettingId::TimeoutSecs => Some(&self.timeout_slider),
            _ => None,
        }
    }

    pub(super) fn text_input_entity(&self, id: SettingId) -> Option<&Entity<InputState>> {
        match id {
            SettingId::ChordPrefix => Some(&self.chord_input),
            SettingId::ProxyEndpoint => Some(&self.proxy_input),
            _ => None,
        }
    }

    pub(super) fn select_category(
        &mut self,
        category: SettingsCategory,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let changed = self.model.active_category() != category || self.is_searching();
        self.model.set_category(category);
        if changed {
            self.category_fade_gen = self.category_fade_gen.saturating_add(1);
        }
        if self.is_searching() {
            self.clear_search(window, cx);
        } else {
            cx.notify();
        }
    }

    pub(super) fn on_toggle(
        &mut self,
        id: SettingId,
        checked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.model.value(id).clone();
        self.model.set_bool(id, checked);
        self.finish_draft_edit(id, &prev, window, cx);
    }

    pub(super) fn on_choice(
        &mut self,
        id: SettingId,
        choice_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev = self.model.value(id).clone();
        self.model.set_choice(id, choice_ix);
        self.finish_draft_edit(id, &prev, window, cx);
    }

    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.set_query(String::new());
        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    pub(super) fn reset_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.reset();
        self.sync_controls(window, cx);
    }
    fn sync_controls(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ui_scale = self.model.number_value(SettingId::UiScale);
        let autosave = self.model.number_value(SettingId::AutosaveDelayMs);
        let timeout = self.model.number_value(SettingId::TimeoutSecs);
        let chord = self.model.text_value(SettingId::ChordPrefix).to_string();
        let proxy = self.model.text_value(SettingId::ProxyEndpoint).to_string();

        if (self.ui_scale_slider.read(cx).value().end() - ui_scale).abs() > f32::EPSILON {
            self.ui_scale_slider
                .update(cx, |s, cx| s.set_value(ui_scale, window, cx));
        }
        if (self.autosave_slider.read(cx).value().end() - autosave).abs() > f32::EPSILON {
            self.autosave_slider
                .update(cx, |s, cx| s.set_value(autosave, window, cx));
        }
        if (self.timeout_slider.read(cx).value().end() - timeout).abs() > f32::EPSILON {
            self.timeout_slider
                .update(cx, |s, cx| s.set_value(timeout, window, cx));
        }
        if self.chord_input.read(cx).value().as_str() != chord {
            self.chord_input
                .update(cx, |i, cx| i.set_value(chord, window, cx));
        }
        if self.proxy_input.read(cx).value().as_str() != proxy {
            self.proxy_input
                .update(cx, |i, cx| i.set_value(proxy, window, cx));
        }
        cx.notify();
    }

    pub(super) fn apply_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(request) = &self.on_request {
            if self.model.is_dirty() {
                let request = request.clone();
                let snapshot = self.model.clone();
                window.defer(cx, move |w, cx| request(&snapshot, w, cx));
            }
            return;
        }
        let applied = self.model.apply();
        if applied > 0 {
            if self.demo {
                let noun = if applied == 1 { "setting" } else { "settings" };
                NorelRoot::push_toast(
                    ToastLevel::Success,
                    "Settings Applied",
                    format!("Committed {applied} updated workspace {noun}."),
                    window,
                    cx,
                );
            }
            if let Some(cb) = self.on_apply.clone() {
                let snapshot = self.model.clone();
                cb(&snapshot, window, cx);
            }
        }
        cx.notify();
    }

    fn finish_draft_edit(
        &mut self,
        id: SettingId,
        prev: &SettingValue,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_dirty_display();
        if !self.model.value(id).matches(prev)
            && let Some(cb) = self.on_change.clone()
        {
            let value = self.model.value(id).clone();
            cb(id, &value, window, cx);
        }
        cx.notify();
    }

    fn on_stage_width(&mut self, width_px: f32, cx: &mut Context<Self>) {
        self.stage_width_px = Some(width_px);
        cx.notify();
    }

    fn sync_dirty_display(&mut self) {
        let dirty = self.model.dirty_count();
        if dirty > 0 {
            self.last_nonzero_dirty = dirty;
        }
    }
}

impl Render for SettingsPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let chrome = resolve_pattern_chrome(&preset.style);
        let stage_width = effective_stage_width(self.stage_width_px, window);
        let tier = StageTier::from_width(stage_width);
        let narrow = is_narrow_stage(stage_width);
        let searching = self.is_searching();
        let is_dirty = self.model.is_dirty();
        let items = self
            .model
            .filtered_items(self.model.active_category(), self.model.query());

        let header = render_header(self, narrow, items.len(), &preset, &chrome, cx);
        let dirty_bar = render_dirty_bar(is_dirty, self.last_nonzero_dirty, &preset, &chrome, cx);
        let heading = render_section_heading(self, items.len(), &preset, cx);
        let card = render_settings_card(self, &items, searching, &preset, cx);

        let body = div()
            .w_full()
            .min_w(px(0.0))
            .max_w(px(760.0))
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(heading)
            .child(card);
        let content_scroll = NorelSmoothScroll::new("settings-content-scroll")
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .child(wrap_content_fade(
                "set-body",
                self.category_fade_gen,
                cx.reduce_motion(),
                body,
            ));

        pattern_root_style(div(), &chrome, &preset.style, cx)
            .relative()
            .flex()
            .flex_col()
            .child(stage_width_probe(cx.entity(), tier, Self::on_stage_width))
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .when(!narrow && chrome.panel_gap > 0.0, |d| {
                        d.gap(px(chrome.panel_gap))
                    })
                    .when(!narrow, |this| {
                        this.child(render_category_sidebar(
                            self, is_dirty, &preset, &chrome, cx,
                        ))
                    })
                    .child(content_scroll),
            )
            .child(dirty_bar)
    }
}

#[path = "settings_bindings.rs"]
mod bindings;
use bindings::{build_slider, build_text_input, subscribe_slider, subscribe_text};
