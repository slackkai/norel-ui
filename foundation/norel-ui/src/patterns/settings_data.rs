//! Pure-Rust draft/committed settings state, bilingual search, and dirty tracking for
//! [`super::SettingsPattern`]. Zero GPUI dependencies for fast unit testing.

use crate::business::SaveOutcome;

pub use super::settings_catalog::{
    SETTING_COUNT, SETTINGS_CATALOG, SettingDescriptor, SettingId, SettingKind, SettingsCategory,
    setting_descriptor,
};

/// Concrete value stored for a setting in [`SettingsModel`].
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Choice(usize),
    Number(f32),
    Text(String),
}

impl SettingValue {
    #[must_use]
    pub fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Choice(a), Self::Choice(b)) => a == b,
            (Self::Number(a), Self::Number(b)) => (a - b).abs() < 0.001,
            (Self::Text(a), Self::Text(b)) => a == b,
            _ => false,
        }
    }
}

fn default_values() -> [SettingValue; SETTING_COUNT] {
    [
        SettingValue::Number(100.0),
        SettingValue::Choice(0),
        SettingValue::Bool(false),
        SettingValue::Number(600.0),
        SettingValue::Choice(1),
        SettingValue::Bool(true),
        SettingValue::Text("Ctrl+K".to_string()),
        SettingValue::Choice(0),
        SettingValue::Bool(false),
        SettingValue::Text(String::new()),
        SettingValue::Number(20.0),
        SettingValue::Bool(false),
    ]
}

/// Pure-Rust draft/committed settings model with bilingual search, dirty tracking, and
/// conflict-safe async commit reconciliation.
#[derive(Clone, Debug)]
pub struct SettingsModel {
    committed: [SettingValue; SETTING_COUNT],
    draft: [SettingValue; SETTING_COUNT],
    active_category: SettingsCategory,
    query: String,
    next_save_id: u64,
    pending_commit: Option<(u64, [SettingValue; SETTING_COUNT])>,
}

impl Default for SettingsModel {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsModel {
    #[must_use]
    pub fn new() -> Self {
        let defaults = default_values();
        Self {
            committed: defaults.clone(),
            draft: defaults,
            active_category: SettingsCategory::Appearance,
            query: String::new(),
            next_save_id: 1,
            pending_commit: None,
        }
    }

    /// Creates a caller-driven [`SettingsModel`] initialized with `overrides` committed as the
    /// clean baseline (`dirty_count() == 0`). Unspecified settings inherit workspace defaults.
    #[must_use]
    pub fn with_values(overrides: impl IntoIterator<Item = (SettingId, SettingValue)>) -> Self {
        let mut model = Self::new();
        for (id, value) in overrides {
            match value {
                SettingValue::Bool(v) => model.set_bool(id, v),
                SettingValue::Choice(v) => model.set_choice(id, v),
                SettingValue::Number(v) => model.set_number(id, v),
                SettingValue::Text(v) => model.set_text(id, v),
            }
        }
        model.committed = model.draft.clone();
        model
    }

    /// Returns the current draft [`SettingValue`] for `id`.
    #[must_use]
    pub fn value(&self, id: SettingId) -> &SettingValue {
        &self.draft[id.index()]
    }

    #[must_use]
    pub const fn active_category(&self) -> SettingsCategory {
        self.active_category
    }

    pub fn set_category(&mut self, category: SettingsCategory) {
        self.active_category = category;
    }

    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    #[must_use]
    pub fn bool_value(&self, id: SettingId) -> bool {
        matches!(self.draft[id.index()], SettingValue::Bool(true))
    }

    #[must_use]
    pub fn choice_value(&self, id: SettingId) -> usize {
        match self.draft[id.index()] {
            SettingValue::Choice(ix) => ix,
            _ => 0,
        }
    }

    #[must_use]
    pub fn number_value(&self, id: SettingId) -> f32 {
        match self.draft[id.index()] {
            SettingValue::Number(v) => v,
            _ => 0.0,
        }
    }

    #[must_use]
    pub fn text_value(&self, id: SettingId) -> &str {
        match &self.draft[id.index()] {
            SettingValue::Text(s) => s.as_str(),
            _ => "",
        }
    }

    pub fn set_bool(&mut self, id: SettingId, value: bool) {
        if matches!(SETTINGS_CATALOG[id.index()].kind, SettingKind::Toggle) {
            self.draft[id.index()] = SettingValue::Bool(value);
        }
    }

    pub fn set_choice(&mut self, id: SettingId, choice_ix: usize) {
        if let SettingKind::Choice { options } = SETTINGS_CATALOG[id.index()].kind {
            self.draft[id.index()] =
                SettingValue::Choice(choice_ix.min(options.len().saturating_sub(1)));
        }
    }

    pub fn set_number(&mut self, id: SettingId, value: f32) {
        if let SettingKind::Slider { min, max, step, .. } = SETTINGS_CATALOG[id.index()].kind {
            let safe = if value.is_finite() { value } else { min };
            let snapped = if step > 0.0 {
                ((safe - min) / step).round() * step + min
            } else {
                safe
            };
            self.draft[id.index()] = SettingValue::Number(snapped.clamp(min, max));
        }
    }

    pub fn set_text(&mut self, id: SettingId, value: impl Into<String>) {
        if matches!(SETTINGS_CATALOG[id.index()].kind, SettingKind::Text { .. }) {
            self.draft[id.index()] = SettingValue::Text(value.into());
        }
    }

    #[must_use]
    pub fn is_item_dirty(&self, id: SettingId) -> bool {
        !self.draft[id.index()].matches(&self.committed[id.index()])
    }

    #[must_use]
    pub fn dirty_count(&self) -> usize {
        SETTINGS_CATALOG
            .iter()
            .filter(|d| self.is_item_dirty(d.id))
            .count()
    }

    #[must_use]
    pub fn dirty_count_in(&self, cat: SettingsCategory) -> usize {
        SETTINGS_CATALOG
            .iter()
            .filter(|d| d.category == cat && self.is_item_dirty(d.id))
            .count()
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty_count() > 0
    }

    pub fn reset(&mut self) {
        self.draft = self.committed.clone();
    }

    pub fn apply(&mut self) -> usize {
        let changed = self.dirty_count();
        self.committed = self.draft.clone();
        self.pending_commit = None;
        changed
    }

    /// Returns `true` when an async external commit started via [`Self::begin_commit`] is active.
    #[must_use]
    pub const fn is_saving(&self) -> bool {
        self.pending_commit.is_some()
    }

    /// Snapshots the current dirty draft for asynchronous host persistence and returns a
    /// monotonic `save_id` plus the snapshot model to persist.
    pub fn begin_commit(&mut self) -> Option<(u64, Self)> {
        if !self.is_dirty() {
            return None;
        }
        let save_id = self.next_save_id;
        self.next_save_id = self.next_save_id.saturating_add(1);
        self.pending_commit = Some((save_id, self.draft.clone()));
        Some((save_id, self.clone()))
    }

    /// Confirms an async commit returned by [`Self::begin_commit`].
    ///
    /// Advances the committed baseline to the persisted snapshot while preserving any newer
    /// edits made during the async save (returning [`SaveOutcome::CommittedWithPendingEdits`]).
    /// Stale or superseded `save_id` values return [`SaveOutcome::IgnoredStale`].
    pub fn confirm_commit(&mut self, save_id: u64) -> SaveOutcome {
        let matches_active = self
            .pending_commit
            .as_ref()
            .is_some_and(|(active_id, _)| *active_id == save_id);
        if !matches_active {
            return SaveOutcome::IgnoredStale;
        }
        let Some((_, persisted)) = self.pending_commit.take() else {
            return SaveOutcome::IgnoredStale;
        };
        self.committed = persisted;
        if self.is_dirty() {
            SaveOutcome::CommittedWithPendingEdits
        } else {
            SaveOutcome::CommittedClean
        }
    }

    /// Marks an async commit failed while keeping both `committed` and `draft` intact for retry.
    pub fn fail_commit(&mut self, save_id: u64, error: impl Into<String>) -> SaveOutcome {
        let matches_active = self
            .pending_commit
            .as_ref()
            .is_some_and(|(active_id, _)| *active_id == save_id);
        if !matches_active {
            return SaveOutcome::IgnoredStale;
        }
        self.pending_commit = None;
        SaveOutcome::Failed(error.into())
    }

    /// Reconciles an externally persisted snapshot (e.g. from `on_apply_request`) as the new
    /// committed baseline WITHOUT overwriting newer draft edits typed while saving.
    pub fn commit_snapshot(&mut self, persisted: &Self) -> SaveOutcome {
        self.committed = persisted.draft.clone();
        self.pending_commit = None;
        if self.is_dirty() {
            SaveOutcome::CommittedWithPendingEdits
        } else {
            SaveOutcome::CommittedClean
        }
    }

    #[must_use]
    pub fn filtered_items(
        &self,
        category: SettingsCategory,
        query: &str,
    ) -> Vec<&'static SettingDescriptor> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return SETTINGS_CATALOG
                .iter()
                .filter(|d| d.category == category)
                .collect();
        }
        let terms: Vec<String> = trimmed.split_whitespace().map(str::to_lowercase).collect();
        SETTINGS_CATALOG
            .iter()
            .filter(|desc| matches_terms(desc, &terms))
            .collect()
    }
}

fn matches_terms(desc: &SettingDescriptor, terms: &[String]) -> bool {
    let haystack = format!(
        "{} {} {} {} {}",
        desc.title,
        desc.description,
        desc.keywords,
        desc.category.label(),
        desc.category.keywords()
    )
    .to_lowercase();
    terms.iter().all(|term| haystack.contains(term.as_str()))
}

#[cfg(test)]
#[path = "settings_data_tests.rs"]
mod tests;
