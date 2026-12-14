//! Reusable stable-key filtered list model ([`FilteredListModel`]) and GPUI `ListDelegate`
//! adapter ([`FilteredListDelegate`]) built on upstream `gpui-component`'s virtualized,
//! searchable [`ListState`].
//!
//! Host pages retain full ownership of their domain model, search predicate, row rendering, and
//! persistence while avoiding repeated filter-index, selection-index, and `ListState` sync
//! boilerplate.

use std::cmp::Ordering;
use std::fmt;

use crate::upstream::IndexPath;

type KeyFn<T, K> = Box<dyn Fn(&T) -> K>;
type MatchFn<T> = Box<dyn Fn(&T, &str) -> bool>;
type SortFn<T> = Box<dyn Fn(&T, &T) -> Ordering>;

/// Pure-Rust filtered list state indexed by a host-defined stable key `K`.
///
/// Tracks:
/// - full source items + current trimmed search query;
/// - filtered visible indices (recomputed whenever query or source items change);
/// - `active_key`: the host's currently committed/active record key;
/// - `cursor_row`: the independent keyboard/list highlight row, synchronized back to
///   `active_key` on load, filter, refresh, or cancel, and `None` whenever the active key is
///   hidden, absent, or the filtered view is empty.
pub struct FilteredListModel<K, T> {
    items: Vec<T>,
    filtered: Vec<usize>,
    query: String,
    active_key: Option<K>,
    active_row: Option<usize>,
    cursor_row: Option<usize>,
    key_of: KeyFn<T, K>,
    matches: MatchFn<T>,
    sort: Option<SortFn<T>>,
}

impl<K: fmt::Debug, T: fmt::Debug> fmt::Debug for FilteredListModel<K, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilteredListModel")
            .field("items", &self.items)
            .field("filtered", &self.filtered)
            .field("query", &self.query)
            .field("active_key", &self.active_key)
            .field("active_row", &self.active_row)
            .field("cursor_row", &self.cursor_row)
            .finish_non_exhaustive()
    }
}

impl<K, T> FilteredListModel<K, T>
where
    K: Clone + Eq + 'static,
    T: 'static,
{
    /// Creates a new [`FilteredListModel`] with host-provided stable key extractor and search
    /// predicate. `query` starts empty and `active_key` starts as `None`.
    #[must_use]
    pub fn new(
        items: Vec<T>,
        key_of: impl Fn(&T) -> K + 'static,
        matches: impl Fn(&T, &str) -> bool + 'static,
    ) -> Self {
        let mut model = Self {
            items,
            filtered: Vec::new(),
            query: String::new(),
            active_key: None,
            active_row: None,
            cursor_row: None,
            key_of: Box::new(key_of),
            matches: Box::new(matches),
            sort: None,
        };
        model.recompute_filter();
        model
    }

    /// Builder method setting an optional stable sort comparator over visible items (sorts
    /// filtered index slots without moving or cloning source records).
    #[must_use]
    pub fn with_sort(mut self, compare: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.sort = Some(Box::new(compare));
        self.recompute_filter();
        self
    }

    /// Builder method setting the initial active stable key and aligning the cursor to it.
    #[must_use]
    pub fn with_active_key(mut self, active_key: Option<K>) -> Self {
        let _ = self.set_active_key(active_key);
        self
    }

    /// Returns all unfiltered source items.
    #[must_use]
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// Number of currently visible (filtered) items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.filtered.len()
    }

    /// Returns `true` when no items match the active search query (or source items are empty).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.filtered.is_empty()
    }

    /// Total number of source items before filtering.
    #[must_use]
    pub fn total_len(&self) -> usize {
        self.items.len()
    }

    /// Current trimmed search query.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Currently active stable key, if any.
    #[must_use]
    pub fn active_key(&self) -> Option<&K> {
        self.active_key.as_ref()
    }

    /// Visible row index of [`Self::active_key`] in the filtered list, or `None` when no record
    /// is active or the active record is currently hidden by the search query.
    #[must_use]
    pub const fn active_row(&self) -> Option<usize> {
        self.active_row
    }

    /// Returns `true` when visible filtered row `row` is the currently active record.
    #[must_use]
    pub(crate) const fn is_active_row(&self, row: usize) -> bool {
        matches!(self.active_row, Some(active) if active == row)
    }

    /// [`IndexPath`] corresponding to [`Self::active_row`].
    #[must_use]
    pub fn active_index(&self) -> Option<IndexPath> {
        self.active_row.map(IndexPath::new)
    }

    /// Current keyboard/list cursor row (may differ from [`Self::active_row`] while navigating
    /// with arrow keys before confirming).
    #[must_use]
    pub const fn cursor_row(&self) -> Option<usize> {
        self.cursor_row
    }

    /// [`IndexPath`] corresponding to [`Self::cursor_row`].
    #[must_use]
    pub fn cursor_index(&self) -> Option<IndexPath> {
        self.cursor_row.map(IndexPath::new)
    }

    /// Returns the visible item at filtered row `row`.
    #[must_use]
    pub fn item_at(&self, row: usize) -> Option<&T> {
        let raw = *self.filtered.get(row)?;
        self.items.get(raw)
    }

    /// Resolves the stable key for the visible item at filtered row `row`.
    #[must_use]
    pub fn key_at(&self, row: usize) -> Option<K> {
        self.item_at(row).map(&self.key_of)
    }

    /// Resolves the stable key for `ix` (section 0 only; out-of-bounds returns `None`).
    #[must_use]
    pub fn key_at_index(&self, ix: IndexPath) -> Option<K> {
        (ix.section == 0).then(|| self.key_at(ix.row)).flatten()
    }

    /// Looks up a source item by stable key (including items currently hidden by the filter).
    #[must_use]
    pub fn item_by_key(&self, key: &K) -> Option<&T> {
        self.items.iter().find(|item| (self.key_of)(item) == *key)
    }

    /// Returns the visible row index of `key` in the filtered list, if currently visible.
    #[must_use]
    pub fn row_of_key(&self, key: &K) -> Option<usize> {
        self.filtered.iter().position(|&raw| {
            self.items
                .get(raw)
                .is_some_and(|item| (self.key_of)(item) == *key)
        })
    }

    /// Iterator over currently visible items in display order.
    pub fn visible_items(&self) -> impl Iterator<Item = &T> {
        self.filtered.iter().filter_map(|&raw| self.items.get(raw))
    }

    /// Stable keys of all currently visible items in display order.
    #[must_use]
    pub fn visible_keys(&self) -> Vec<K> {
        self.visible_items().map(&self.key_of).collect()
    }

    /// Updates the search query, recomputes visible rows, and aligns the cursor to the active
    /// key (returning `None` if hidden or empty so no unrelated row is falsely selected).
    pub fn set_query(&mut self, query: &str) -> Option<IndexPath> {
        let trimmed = query.trim();
        if self.query != trimmed {
            self.query.clear();
            self.query.push_str(trimmed);
            self.recompute_filter();
        } else {
            self.cursor_row = self.active_row;
        }
        self.active_index()
    }

    /// Replaces the sort comparator, re-sorts visible rows, and re-aligns `active_row`/`cursor_row`.
    pub fn set_sort(
        &mut self,
        compare: impl Fn(&T, &T) -> Ordering + 'static,
    ) -> Option<IndexPath> {
        self.sort = Some(Box::new(compare));
        self.recompute_filter();
        self.active_index()
    }

    /// Clears custom sorting (restoring source insertion order) and re-aligns `active_row`.
    pub fn clear_sort(&mut self) -> Option<IndexPath> {
        if self.sort.take().is_some() {
            self.recompute_filter();
        }
        self.active_index()
    }

    /// Re-runs the active search filter and sort comparator (for example after external filter
    /// state captured by the `matches` closure changed) and aligns the cursor to `active_key`.
    pub fn recompute(&mut self) -> Option<IndexPath> {
        self.recompute_filter();
        self.active_index()
    }

    /// Updates an existing record in place by key or appends it if absent, avoiding a full
    /// `Vec<T>` clone when updating one record in a large list.
    pub fn upsert_item(&mut self, item: T, active_key: Option<K>) -> Option<IndexPath> {
        let key = (self.key_of)(&item);
        if let Some(slot) = self.items.iter_mut().find(|cur| (self.key_of)(cur) == key) {
            *slot = item;
        } else {
            self.items.push(item);
        }
        self.active_key = active_key;
        self.recompute_filter();
        self.active_index()
    }

    /// Removes the record matching `key` in place, updates `active_key`, and recomputes visible rows.
    pub fn remove_key(&mut self, key: &K, next_active: Option<K>) -> Option<IndexPath> {
        self.items.retain(|item| (self.key_of)(item) != *key);
        self.active_key = next_active;
        self.recompute_filter();
        self.active_index()
    }

    /// Chooses a sensible replacement key when deleting `key` from the current visible view:
    /// prefers the next visible item, then the previous visible item, else `None`.
    #[must_use]
    pub fn visible_neighbor_after_delete(&self, key: &K) -> Option<K> {
        let row = self.row_of_key(key)?;
        if row + 1 < self.filtered.len() {
            self.key_at(row + 1)
        } else if row > 0 {
            self.key_at(row - 1)
        } else {
            None
        }
    }

    /// Replaces source items while preserving both the active key and current search query,
    /// recomputing filtered rows and aligning the cursor to the active key's new visible row.
    pub fn replace_items(&mut self, items: Vec<T>) -> Option<IndexPath> {
        self.items = items;
        self.recompute_filter();
        self.active_index()
    }

    /// Replaces source items and updates the active key while preserving the current search
    /// query, recomputing filtered rows and aligning the cursor to the active key.
    pub fn sync(&mut self, items: Vec<T>, active_key: Option<K>) -> Option<IndexPath> {
        self.items = items;
        self.active_key = active_key;
        self.recompute_filter();
        self.active_index()
    }

    /// Updates the active stable key and aligns the cursor to its visible row (or `None` when
    /// hidden or cleared).
    pub fn set_active_key(&mut self, active_key: Option<K>) -> Option<IndexPath> {
        if self.active_key != active_key {
            self.active_row = active_key.as_ref().and_then(|key| self.row_of_key(key));
            self.active_key = active_key;
        }
        self.cursor_row = self.active_row;
        self.active_index()
    }

    /// Moves the keyboard cursor independently of [`Self::active_key`]. Out-of-bounds rows clear
    /// the cursor to `None`.
    pub fn set_cursor_row(&mut self, row: Option<usize>) {
        self.cursor_row = row.filter(|&r| r < self.filtered.len());
    }

    /// Moves the keyboard cursor by [`IndexPath`] without altering [`Self::active_key`].
    pub fn set_cursor_index(&mut self, ix: Option<IndexPath>) {
        self.set_cursor_row(ix.filter(|p| p.section == 0).map(|p| p.row));
    }

    /// Resets the keyboard cursor back to [`Self::active_row`].
    pub fn restore_cursor_to_active(&mut self) -> Option<IndexPath> {
        self.cursor_row = self.active_row;
        self.active_index()
    }

    /// Resolves the stable key currently under the keyboard cursor, if valid.
    #[must_use]
    pub fn confirm_cursor_key(&self) -> Option<K> {
        self.cursor_row.and_then(|row| self.key_at(row))
    }

    fn recompute_filter(&mut self) {
        self.filtered.clear();
        for (ix, item) in self.items.iter().enumerate() {
            if (self.matches)(item, &self.query) {
                self.filtered.push(ix);
            }
        }
        if let Some(compare) = &self.sort {
            let items = &self.items;
            self.filtered
                .sort_by(|&a, &b| compare(&items[a], &items[b]));
        }
        let active_row = self.active_key.as_ref().and_then(|active| {
            self.filtered.iter().position(|&raw| {
                self.items
                    .get(raw)
                    .is_some_and(|item| (self.key_of)(item) == *active)
            })
        });
        self.active_row = active_row;
        self.cursor_row = active_row;
    }
}

#[path = "filtered_list_delegate.rs"]
mod delegate;
pub use delegate::{
    FilteredListDelegate, clear_filtered_list_sort, remove_filtered_list_key,
    restore_filtered_list_selection, set_filtered_list_active, set_filtered_list_sort,
    subscribe_filtered_list, sync_filtered_list, upsert_filtered_list_item,
};

#[cfg(test)]
#[path = "filtered_list_tests.rs"]
mod tests;
