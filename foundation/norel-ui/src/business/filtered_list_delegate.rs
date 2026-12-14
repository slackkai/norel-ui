use std::cmp::Ordering;

use gpui_kit::component::list::{ListDelegate, ListEvent, ListState};
use gpui_kit::component::{IconName, Selectable};
use gpui_kit::{
    AnyElement, App, Context, Entity, IntoElement, SharedString, Subscription, Task, Window,
};

use crate::data_primitives::NorelListRow;
use crate::empty_state::NorelEmptyState;
use crate::upstream::IndexPath;

use super::FilteredListModel;

type RenderItemFn<T, I> = Box<dyn Fn(&T, bool, &mut Window, &mut App) -> I>;
type RenderEmptyFn = Box<dyn Fn(&str, &mut Window, &mut App) -> AnyElement>;
/// Reusable upstream [`ListDelegate`] adapter backed by [`FilteredListModel`].
///
/// Reuses upstream `gpui-component` [`ListState`] search input, virtualization, and keyboard
/// navigation while preventing:
/// - synchronous re-entrancy inside `confirm` (use [`subscribe_filtered_list`] or subscribe to
///   [`ListEvent::Confirm`] to capture the stable key outside `ListState`'s mutable borrow);
/// - upstream `ListState::search` falsely highlighting row 0 when the active item is hidden or
///   results are empty.
pub struct FilteredListDelegate<K, T, I = NorelListRow> {
    model: FilteredListModel<K, T>,
    render_item: RenderItemFn<T, I>,
    render_empty: Option<RenderEmptyFn>,
    empty_title: SharedString,
    empty_description: SharedString,
    no_match_title: SharedString,
    last_selected_index: Option<IndexPath>,
    pending_confirm: Option<(IndexPath, Option<K>)>,
}

impl<K, T, I> FilteredListDelegate<K, T, I>
where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    /// Creates a new delegate wrapping `model` and a host row renderer `(item, is_active, window, cx)`.
    #[must_use]
    pub fn new(
        model: FilteredListModel<K, T>,
        render_item: impl Fn(&T, bool, &mut Window, &mut App) -> I + 'static,
    ) -> Self {
        Self {
            model,
            render_item: Box::new(render_item),
            render_empty: None,
            empty_title: "No Items".into(),
            empty_description: "There are no records to display yet.".into(),
            no_match_title: "No Matching Results".into(),
            last_selected_index: None,
            pending_confirm: None,
        }
    }

    /// Customizes default empty-state copy for localization or domain terminology.
    #[must_use]
    pub fn with_empty_copy(
        mut self,
        empty_title: impl Into<SharedString>,
        empty_description: impl Into<SharedString>,
        no_match_title: impl Into<SharedString>,
    ) -> Self {
        self.empty_title = empty_title.into();
        self.empty_description = empty_description.into();
        self.no_match_title = no_match_title.into();
        self
    }

    /// Overrides the empty-list / zero-match view with a host renderer receiving the current query.
    #[must_use]
    pub fn with_empty_renderer(
        mut self,
        render_empty: impl Fn(&str, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.render_empty = Some(Box::new(render_empty));
        self
    }

    /// Immutable access to the underlying [`FilteredListModel`].
    #[must_use]
    pub const fn model(&self) -> &FilteredListModel<K, T> {
        &self.model
    }

    /// Mutable access to the underlying [`FilteredListModel`].
    pub fn model_mut(&mut self) -> &mut FilteredListModel<K, T> {
        &mut self.model
    }

    /// Constructs a [`ListState`] for this delegate with its real `selected_index` initialized
    /// to the active key's visible row (or `None` when unselected/hidden).
    pub fn into_list_state(
        self,
        searchable: bool,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> ListState<Self> {
        let initial = self.model.active_index();
        let mut state = ListState::new(self, window, cx).searchable(searchable);
        state.set_selected_index(initial, window, cx);
        state
    }

    pub(crate) fn record_selected_index(&mut self, ix: Option<IndexPath>) {
        self.last_selected_index = ix;
        self.model.set_cursor_index(ix);
    }

    pub(crate) fn snapshot_confirm(&mut self) {
        self.pending_confirm = self
            .last_selected_index
            .map(|ix| (ix, self.model.confirm_cursor_key()));
    }

    pub(crate) fn take_pending_confirm(&mut self, ix: IndexPath) -> Option<Option<K>> {
        self.pending_confirm
            .take()
            .filter(|(confirmed_ix, _)| *confirmed_ix == ix)
            .map(|(_, key)| key)
    }
}

impl<K, T, I> ListDelegate for FilteredListDelegate<K, T, I>
where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    type Item = I;

    fn perform_search(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let _ = self.model.set_query(query);
        cx.notify();
        // Upstream `ListState::search` unconditionally overwrites `selected_index` right after
        // `perform_search` returns using its pre-render `rows_cache`. Defer a foreground sync so
        // `ListState`'s real selection aligns with `active_key` (or `None` if hidden/empty).
        cx.spawn_in(window, async move |list, cx| {
            let _ = list.update_in(cx, |state, window, cx| {
                let synced = state.delegate().model().active_index();
                state.set_selected_index(synced, window, cx);
                cx.notify();
            });
        })
    }

    fn items_count(&self, section: usize, _cx: &App) -> usize {
        if section == 0 { self.model.len() } else { 0 }
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        if ix.section != 0 {
            return None;
        }
        let item = self.model.item_at(ix.row)?;
        let is_active = self.model.is_active_row(ix.row);
        Some((self.render_item)(item, is_active, window, cx))
    }

    fn render_empty(
        &mut self,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        if let Some(render_empty) = &self.render_empty {
            render_empty(self.model.query(), window, cx)
        } else if self.model.query().is_empty() {
            NorelEmptyState::new(self.empty_title.clone())
                .description(self.empty_description.clone())
                .icon(IconName::Inbox)
                .compact(true)
                .framed(false)
                .into_any_element()
        } else {
            NorelEmptyState::new(self.no_match_title.clone())
                .description(format!("No items match \"{}\".", self.model.query()))
                .icon(IconName::Search)
                .compact(true)
                .framed(false)
                .into_any_element()
        }
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.record_selected_index(ix);
        cx.notify();
    }

    fn confirm(
        &mut self,
        _secondary: bool,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) {
        // Upstream `gpui-component 0.13.0` `ListState::on_action_confirm` invokes
        // `set_selected_index` -> `confirm` -> `cx.emit(ListEvent::Confirm(ix))`.
        // Capture the stable key synchronously here so any observer or queued effect that
        // mutates the filtered list before `ListEvent::Confirm` flushes cannot mis-map `ix`.
        self.snapshot_confirm();
    }

    fn cancel(&mut self, _window: &mut Window, _cx: &mut Context<ListState<Self>>) {
        self.pending_confirm = None;
    }
}

/// Replaces source items and active key on `list_state`, recomputes the active search filter
/// while preserving the current query, and synchronizes `ListState`'s real selection to the
/// active key's visible index (or `None` when unselected or hidden).
pub fn sync_filtered_list<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    items: Vec<T>,
    active_key: Option<K>,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state.delegate_mut().model_mut().sync(items, active_key);
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Updates only the active key on `list_state` and synchronizes `ListState`'s real selection to
/// that key's visible index (or `None` when unselected or hidden).
pub fn set_filtered_list_active<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    active_key: Option<K>,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state.delegate_mut().model_mut().set_active_key(active_key);
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Upserts one item in place on `list_state` without cloning the entire item list, updates
/// `active_key`, and synchronizes `ListState`'s real selection.
pub fn upsert_filtered_list_item<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    item: T,
    active_key: Option<K>,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state
            .delegate_mut()
            .model_mut()
            .upsert_item(item, active_key);
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Removes one record by `key` in place on `list_state`, updates `active_key`, and synchronizes
/// `ListState`'s real selection.
pub fn remove_filtered_list_key<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    key: &K,
    next_active: Option<K>,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state
            .delegate_mut()
            .model_mut()
            .remove_key(key, next_active);
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Applies a sort comparator to `list_state` while preserving query and active-key alignment.
pub fn set_filtered_list_sort<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    compare: impl Fn(&T, &T) -> Ordering + 'static,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state.delegate_mut().model_mut().set_sort(compare);
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Clears custom sorting on `list_state` while preserving query and active-key alignment.
pub fn clear_filtered_list_sort<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state.delegate_mut().model_mut().clear_sort();
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Restores `ListState`'s real selection to match the delegate's active key (for example after
/// canceling an unsaved-changes confirmation or pressing Escape in the list).
pub fn restore_filtered_list_selection<K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    window: &mut Window,
    cx: &mut App,
) where
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    list_state.update(cx, |state, cx| {
        let target = state.delegate_mut().model_mut().restore_cursor_to_active();
        state.set_selected_index(target, window, cx);
        cx.notify();
    });
}

/// Subscribes a host view `V` to [`ListEvent`]s from `list_state`:
/// - on [`ListEvent::Confirm`], reads the stable key `K` captured synchronously in
///   [`ListDelegate::confirm`] (falling back to `model().key_at_index(ix)`) outside `ListState`'s
///   mutable borrow and forwards it to `on_confirm` (restoring selection if the confirmed index
///   was stale or out-of-bounds);
/// - on [`ListEvent::Cancel`], restores `ListState`'s real selection back to the active key;
/// - on [`ListEvent::Select`], leaves the keyboard cursor free to move independently.
///
/// Upstream `gpui-component 0.13.0` limitation: `ListState::render_list_item` captures positional
/// `IndexPath` values inside row click closures, `ListState::search` synchronously sets
/// `selected_index` to row 0 before deferred alignment, and `ListEvent::Confirm` carries only
/// `IndexPath` (no item key or render generation). Snapshotting in `ListDelegate::confirm`
/// prevents post-confirm / pre-subscriber mutations from mis-mapping `ix`, but a reorder or
/// refresh occurring *before* click/confirm dispatch in the same frame cannot be remapped without
/// upstream `ListState` carrying stable identity.
pub fn subscribe_filtered_list<V, K, T, I>(
    list_state: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
    window: &mut Window,
    cx: &mut Context<V>,
    on_confirm: impl Fn(&mut V, K, &mut Window, &mut Context<V>) + 'static,
) -> Subscription
where
    V: 'static,
    K: Clone + Eq + 'static,
    T: 'static,
    I: Selectable + IntoElement + 'static,
{
    cx.subscribe_in(
        list_state,
        window,
        move |this, state, ev: &ListEvent, window, cx| match ev {
            ListEvent::Confirm(ix) => {
                let key = state.update(cx, |state, _| {
                    let delegate = state.delegate_mut();
                    delegate
                        .take_pending_confirm(*ix)
                        .unwrap_or_else(|| delegate.model().key_at_index(*ix))
                });
                if let Some(key) = key {
                    on_confirm(this, key, window, cx);
                } else {
                    restore_filtered_list_selection(state, window, cx);
                }
            }
            ListEvent::Cancel => {
                restore_filtered_list_selection(state, window, cx);
            }
            ListEvent::Select(_) => {}
        },
    )
}
