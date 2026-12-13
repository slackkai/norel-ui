//! Host-defined dynamic settings schema ([`SettingsSchema`], [`DynamicSettingsModel`]) removing
//! the 12-item static catalog limit while preserving bilingual search, undo/redo, and
//! conflict-safe async saves powered by [`super::DraftController`].

use super::draft::{DraftController, DraftSaveBlocked, SaveOutcome, SaveState, SaveTicket};
use super::validation::FieldErrors;
use crate::patterns::SettingValue;

/// Host-defined settings category group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomSettingsCategory {
    pub id: String,
    pub label: String,
    pub subtitle: String,
    pub keywords: String,
}

impl CustomSettingsCategory {
    /// Creates a new category with `id` and display `label`.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: String::new(),
            keywords: String::new(),
        }
    }

    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    #[must_use]
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }
}

/// Owned control metadata for an arbitrary host-defined setting.
#[derive(Clone, Debug, PartialEq)]
pub enum CustomSettingKind {
    Toggle,
    Choice {
        options: Vec<String>,
    },
    Slider {
        min: f32,
        max: f32,
        step: f32,
        unit: String,
    },
    Text {
        placeholder: String,
    },
}

/// Owned descriptor for a single arbitrary host-defined setting.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomSettingDescriptor {
    pub key: String,
    pub category_id: String,
    pub title: String,
    pub description: String,
    pub keywords: String,
    pub kind: CustomSettingKind,
    pub default_value: SettingValue,
}

impl CustomSettingDescriptor {
    #[must_use]
    pub fn toggle(
        key: impl Into<String>,
        category_id: impl Into<String>,
        title: impl Into<String>,
        default: bool,
    ) -> Self {
        Self::base(
            key,
            category_id,
            title,
            CustomSettingKind::Toggle,
            SettingValue::Bool(default),
        )
    }

    #[must_use]
    pub fn choice(
        key: impl Into<String>,
        category_id: impl Into<String>,
        title: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
        default_index: usize,
    ) -> Self {
        let opts: Vec<String> = options.into_iter().map(Into::into).collect();
        let clamped = default_index.min(opts.len().saturating_sub(1));
        Self::base(
            key,
            category_id,
            title,
            CustomSettingKind::Choice { options: opts },
            SettingValue::Choice(clamped),
        )
    }

    #[must_use]
    pub fn slider(
        key: impl Into<String>,
        category_id: impl Into<String>,
        title: impl Into<String>,
        range: std::ops::RangeInclusive<f32>,
        step: f32,
        unit: impl Into<String>,
        default: f32,
    ) -> Self {
        let (min, max) = (*range.start(), *range.end());
        let clamped = snap_slider(default, min, max, step);
        Self::base(
            key,
            category_id,
            title,
            CustomSettingKind::Slider {
                min,
                max,
                step,
                unit: unit.into(),
            },
            SettingValue::Number(clamped),
        )
    }

    #[must_use]
    pub fn text(
        key: impl Into<String>,
        category_id: impl Into<String>,
        title: impl Into<String>,
        placeholder: impl Into<String>,
        default: impl Into<String>,
    ) -> Self {
        Self::base(
            key,
            category_id,
            title,
            CustomSettingKind::Text {
                placeholder: placeholder.into(),
            },
            SettingValue::Text(default.into()),
        )
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    #[must_use]
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    fn base(
        key: impl Into<String>,
        category_id: impl Into<String>,
        title: impl Into<String>,
        kind: CustomSettingKind,
        default_value: SettingValue,
    ) -> Self {
        Self {
            key: key.into(),
            category_id: category_id.into(),
            title: title.into(),
            description: String::new(),
            keywords: String::new(),
            kind,
            default_value,
        }
    }
}

/// Complete schema of categories and arbitrary host-defined settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsSchema {
    categories: Vec<CustomSettingsCategory>,
    items: Vec<CustomSettingDescriptor>,
}

impl SettingsSchema {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            categories: Vec::new(),
            items: Vec::new(),
        }
    }

    #[must_use]
    pub fn category(mut self, category: CustomSettingsCategory) -> Self {
        self.categories.push(category);
        self
    }

    #[must_use]
    pub fn item(mut self, descriptor: CustomSettingDescriptor) -> Self {
        self.items.push(descriptor);
        self
    }

    #[must_use]
    pub fn categories(&self) -> &[CustomSettingsCategory] {
        &self.categories
    }

    #[must_use]
    pub fn items(&self) -> &[CustomSettingDescriptor] {
        &self.items
    }

    #[must_use]
    pub fn index_of(&self, key: &str) -> Option<usize> {
        self.items.iter().position(|d| d.key == key)
    }
}

/// Dynamic multi-category settings state model supporting arbitrary host-defined schemas,
/// bilingual search, undo/redo, and race-safe async commits via [`DraftController`].
#[derive(Clone, Debug)]
pub struct DynamicSettingsModel {
    schema: SettingsSchema,
    controller: DraftController<Vec<SettingValue>>,
    active_category: String,
    query: String,
}

impl DynamicSettingsModel {
    /// Builds a clean [`DynamicSettingsModel`] initialized from `schema` defaults.
    #[must_use]
    pub fn new(schema: SettingsSchema) -> Self {
        let values: Vec<SettingValue> = schema
            .items
            .iter()
            .map(|d| d.default_value.clone())
            .collect();
        let active_category = schema
            .categories
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_default();
        Self {
            schema,
            controller: DraftController::new(values),
            active_category,
            query: String::new(),
        }
    }

    #[must_use]
    pub const fn schema(&self) -> &SettingsSchema {
        &self.schema
    }

    #[must_use]
    pub fn active_category(&self) -> &str {
        &self.active_category
    }

    pub fn set_category(&mut self, category_id: impl Into<String>) {
        self.active_category = category_id.into();
    }

    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    #[must_use]
    pub fn value(&self, key: &str) -> Option<&SettingValue> {
        let ix = self.schema.index_of(key)?;
        self.controller.draft().get(ix)
    }

    pub fn set_value(&mut self, key: &str, value: SettingValue) -> bool {
        let Some(ix) = self.schema.index_of(key) else {
            return false;
        };
        let Some(sanitized) = sanitize_value(&self.schema.items[ix].kind, value) else {
            return false;
        };
        self.controller.edit(|values| {
            if let Some(slot) = values.get_mut(ix) {
                *slot = sanitized;
            }
        })
    }

    #[must_use]
    pub fn is_item_dirty(&self, key: &str) -> bool {
        let Some(ix) = self.schema.index_of(key) else {
            return false;
        };
        match (
            self.controller.draft().get(ix),
            self.controller.saved().get(ix),
        ) {
            (Some(a), Some(b)) => !a.matches(b),
            _ => false,
        }
    }

    #[must_use]
    pub fn dirty_count(&self) -> usize {
        self.controller
            .draft()
            .iter()
            .zip(self.controller.saved().iter())
            .filter(|(a, b)| !a.matches(b))
            .count()
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty_count() > 0
    }

    #[must_use]
    pub const fn save_state(&self) -> &SaveState {
        self.controller.save_state()
    }

    pub fn undo(&mut self) -> bool {
        self.controller.undo()
    }

    pub fn redo(&mut self) -> bool {
        self.controller.redo()
    }

    pub fn revert(&mut self) -> bool {
        self.controller.revert()
    }

    /// Starts a race-safe async save for the current settings draft.
    pub fn begin_save_with(
        &mut self,
        validate: impl FnOnce(&Self) -> FieldErrors,
    ) -> Result<(SaveTicket, Vec<(String, SettingValue)>), DraftSaveBlocked> {
        let errors = validate(self);
        let (ticket, raw_snapshot) = self.controller.begin_save_with(move |_| errors)?;
        let pairs = self
            .schema
            .items
            .iter()
            .map(|d| d.key.clone())
            .zip(raw_snapshot)
            .collect();
        Ok((ticket, pairs))
    }

    /// Completes an async save, preserving any edits typed while the save was in flight.
    pub fn complete_save(&mut self, ticket: SaveTicket, result: Result<(), String>) -> SaveOutcome {
        self.controller.complete_save(ticket, result)
    }

    /// Filters items by `active_category` when `query` is empty, or searches across all
    /// categories (bilingual case-insensitive multi-term AND matching) when non-empty.
    #[must_use]
    pub fn filtered_items(&self) -> Vec<&CustomSettingDescriptor> {
        let trimmed = self.query.trim();
        if trimmed.is_empty() {
            return self
                .schema
                .items
                .iter()
                .filter(|d| d.category_id == self.active_category)
                .collect();
        }
        let terms: Vec<String> = trimmed.split_whitespace().map(str::to_lowercase).collect();
        self.schema
            .items
            .iter()
            .filter(|desc| {
                let cat = self
                    .schema
                    .categories
                    .iter()
                    .find(|c| c.id == desc.category_id);
                let haystack = format!(
                    "{} {} {} {} {} {}",
                    desc.key,
                    desc.title,
                    desc.description,
                    desc.keywords,
                    cat.map(|c| c.label.as_str()).unwrap_or(""),
                    cat.map(|c| c.keywords.as_str()).unwrap_or(""),
                )
                .to_lowercase();
                terms.iter().all(|term| haystack.contains(term.as_str()))
            })
            .collect()
    }
}

fn snap_slider(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let safe = if value.is_finite() { value } else { min };
    let snapped = if step > 0.0 {
        ((safe - min) / step).round() * step + min
    } else {
        safe
    };
    snapped.clamp(min, max)
}

fn sanitize_value(kind: &CustomSettingKind, value: SettingValue) -> Option<SettingValue> {
    match (kind, value) {
        (CustomSettingKind::Toggle, SettingValue::Bool(v)) => Some(SettingValue::Bool(v)),
        (CustomSettingKind::Choice { options }, SettingValue::Choice(ix)) => Some(
            SettingValue::Choice(ix.min(options.len().saturating_sub(1))),
        ),
        (CustomSettingKind::Slider { min, max, step, .. }, SettingValue::Number(v)) => {
            Some(SettingValue::Number(snap_slider(v, *min, *max, *step)))
        }
        (CustomSettingKind::Text { .. }, SettingValue::Text(s)) => Some(SettingValue::Text(s)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "settings_schema_tests.rs"]
mod tests;
