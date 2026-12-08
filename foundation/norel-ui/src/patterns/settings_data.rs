//! Pure-Rust draft/committed settings state, bilingual search, and dirty tracking for
//! [`super::SettingsPattern`]. Zero GPUI dependencies for fast unit testing.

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
        SettingValue::Text("https://proxy.norel.local:8443".to_string()),
        SettingValue::Number(20.0),
        SettingValue::Bool(false),
    ]
}

/// Pure-Rust draft/committed settings model with bilingual search and dirty tracking.
#[derive(Clone, Debug)]
pub struct SettingsModel {
    committed: [SettingValue; SETTING_COUNT],
    draft: [SettingValue; SETTING_COUNT],
    active_category: SettingsCategory,
    query: String,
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
        changed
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
mod tests {
    use super::*;

    #[test]
    fn bilingual_cross_category_search_matches_english_and_chinese_terms() {
        let model = SettingsModel::new();
        let appearance_only = model.filtered_items(SettingsCategory::Appearance, "");
        assert_eq!(appearance_only.len(), 3);
        assert!(
            appearance_only
                .iter()
                .all(|d| d.category == SettingsCategory::Appearance)
        );

        let proxy_hits = model.filtered_items(SettingsCategory::Appearance, "proxy");
        assert_eq!(proxy_hits.len(), 1);
        assert_eq!(proxy_hits[0].id, SettingId::ProxyEndpoint);

        let zh_proxy = model.filtered_items(SettingsCategory::Appearance, "代理");
        assert_eq!(zh_proxy.len(), 1);
        assert_eq!(zh_proxy[0].id, SettingId::ProxyEndpoint);

        let zh_autosave = model.filtered_items(SettingsCategory::Network, "自动保存");
        assert_eq!(zh_autosave.len(), 1);
        assert_eq!(zh_autosave[0].id, SettingId::AutosaveDelayMs);

        let zh_shortcut = model.filtered_items(SettingsCategory::Appearance, "快捷键");
        assert!(zh_shortcut.iter().any(|d| d.id == SettingId::ChordPrefix));

        let mixed = model.filtered_items(SettingsCategory::Behavior, "network 超时");
        assert_eq!(mixed.len(), 1);
        assert_eq!(mixed[0].id, SettingId::TimeoutSecs);
    }

    #[test]
    fn dirty_tracking_reset_and_apply_behave_deterministically() {
        let mut model = SettingsModel::new();
        assert_eq!(model.dirty_count(), 0);
        assert!(!model.is_dirty());

        model.set_bool(SettingId::HighContrast, true);
        model.set_choice(SettingId::ConfirmClose, 2);
        model.set_number(SettingId::UiScale, 115.0);
        model.set_text(SettingId::ProxyEndpoint, "https://edge.norel.dev:9443");
        assert_eq!(model.dirty_count(), 4);
        assert!(model.is_dirty());
        assert_eq!(model.dirty_count_in(SettingsCategory::Appearance), 2);

        model.reset();
        assert_eq!(model.dirty_count(), 0);
        assert!(!model.bool_value(SettingId::HighContrast));

        model.set_number(SettingId::TimeoutSecs, 45.0);
        assert_eq!(model.apply(), 1);
        assert_eq!(model.dirty_count(), 0);
        assert!((model.number_value(SettingId::TimeoutSecs) - 45.0).abs() < 0.01);
    }

    #[test]
    fn with_values_initializes_clean_custom_baseline_and_resets_to_it() {
        let mut model = SettingsModel::with_values([
            (SettingId::UiScale, SettingValue::Number(120.0)),
            (SettingId::HighContrast, SettingValue::Bool(true)),
            (
                SettingId::ProxyEndpoint,
                SettingValue::Text("https://custom.internal:8080".to_string()),
            ),
            (SettingId::ConfirmClose, SettingValue::Choice(99)),
        ]);
        assert_eq!(model.dirty_count(), 0);
        assert!(!model.is_dirty());
        assert_eq!(
            model.value(SettingId::UiScale),
            &SettingValue::Number(120.0)
        );
        assert!(model.bool_value(SettingId::HighContrast));
        assert_eq!(
            model.text_value(SettingId::ProxyEndpoint),
            "https://custom.internal:8080"
        );
        assert_eq!(model.choice_value(SettingId::ConfirmClose), 2);

        model.set_bool(SettingId::HighContrast, false);
        assert_eq!(model.dirty_count(), 1);
        model.reset();
        assert_eq!(model.dirty_count(), 0);
        assert!(model.bool_value(SettingId::HighContrast));
        assert_eq!(
            SettingsCategory::from_id(SettingsCategory::Network.id()),
            SettingsCategory::Network
        );
    }
}
