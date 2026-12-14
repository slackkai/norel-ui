//! Machine-readable Norel component registry for coding agents, CLI export, and Studio inspection.
//!
//! Pure Rust with zero GPUI dependencies: every [`ComponentEntry`] is static metadata describing
//! one of the 80 public `norel_ui` components, overlays, motion/layout primitives, patterns,
//! business workflows, and app-shell facades, ordered stably by [`RegistryCategory::ALL`].

macro_rules! props_list {
    ($($name:literal : $ty:literal = $def:literal => $desc:literal;)*) => {
        &[$($crate::registry::prop($name, $ty, $def, $desc)),*]
    };
}

mod business_desktop_entries;
mod core_entries;
mod desktop_entries;
mod motion_pattern_entries;
mod nav_shell_entries;
mod overlay_data_entries;

use std::cmp::Reverse;

use serde::Serialize;

/// Canonical Studio page slugs that can host registered components in the Code & Contract drawer.
pub const STUDIO_PAGE_SLUGS: [&str; 18] = [
    "colors",
    "materials",
    "typography",
    "motion",
    "controls",
    "navigation",
    "lists",
    "overlays",
    "layout",
    "workbench",
    "settings",
    "files",
    "chat",
    "knowledge",
    "workspace",
    "markdown",
    "graph",
    "editor",
];

/// Functional category grouping entries inside [`ComponentRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RegistryCategory {
    Controls,
    Inputs,
    Navigation,
    DataDisplay,
    Overlays,
    MotionLayout,
    Patterns,
    AppShell,
}

impl RegistryCategory {
    /// All eight registry categories in canonical ordering.
    pub const ALL: [Self; 8] = [
        Self::Controls,
        Self::Inputs,
        Self::Navigation,
        Self::DataDisplay,
        Self::Overlays,
        Self::MotionLayout,
        Self::Patterns,
        Self::AppShell,
    ];

    /// Human-readable display label for UI headers and chips.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Controls => "Controls",
            Self::Inputs => "Inputs",
            Self::Navigation => "Navigation",
            Self::DataDisplay => "Data Display",
            Self::Overlays => "Overlays",
            Self::MotionLayout => "Motion & Layout",
            Self::Patterns => "Patterns",
            Self::AppShell => "App Shell",
        }
    }

    /// Stable snake_case identifier matching serde serialization.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Controls => "controls",
            Self::Inputs => "inputs",
            Self::Navigation => "navigation",
            Self::DataDisplay => "data_display",
            Self::Overlays => "overlays",
            Self::MotionLayout => "motion_layout",
            Self::Patterns => "patterns",
            Self::AppShell => "app_shell",
        }
    }

    const fn order_index(self) -> usize {
        match self {
            Self::Controls => 0,
            Self::Inputs => 1,
            Self::Navigation => 2,
            Self::DataDisplay => 3,
            Self::Overlays => 4,
            Self::MotionLayout => 5,
            Self::Patterns => 6,
            Self::AppShell => 7,
        }
    }
}

/// Machine-readable description of a key builder method or constructor parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PropSpec {
    pub name: &'static str,
    pub type_name: &'static str,
    pub default_value: &'static str,
    pub description: &'static str,
}

/// Const constructor for [`PropSpec`] entries in static registry tables.
#[must_use]
pub const fn prop(
    name: &'static str,
    type_name: &'static str,
    default_value: &'static str,
    description: &'static str,
) -> PropSpec {
    PropSpec {
        name,
        type_name,
        default_value,
        description,
    }
}

/// Static machine-readable metadata for a single `norel_ui` component, pattern, or shell facade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ComponentEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub category: RegistryCategory,
    pub summary: &'static str,
    pub module_path: &'static str,
    pub props: &'static [PropSpec],
    pub supports_scope: bool,
    pub respects_reduce_motion: bool,
    pub keyboard_nav: &'static str,
    pub a11y_role: &'static str,
    pub recommended_compositions: &'static [&'static str],
    pub studio_page_slug: &'static str,
    pub example_rust: &'static str,
}

impl ComponentEntry {
    /// Serializes this single entry to pretty-printed JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Versioned machine-readable registry of all 80 built-in `norel_ui` components & workflows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentRegistry {
    pub schema_version: u32,
    pub norel_version: &'static str,
    pub components: Vec<ComponentEntry>,
}

impl ComponentRegistry {
    /// Builds the canonical 80-entry registry sorted stably by [`RegistryCategory::ALL`] order.
    #[must_use]
    pub fn builtin() -> Self {
        let total = core_entries::CONTROLS_INPUTS.len()
            + nav_shell_entries::NAVIGATION_APP_SHELL.len()
            + overlay_data_entries::DATA_DISPLAY_OVERLAYS.len()
            + motion_pattern_entries::MOTION_LAYOUT_PATTERNS.len()
            + desktop_entries::DESKTOP_HEAVY.len()
            + business_desktop_entries::BUSINESS_DESKTOP.len();
        let mut components = Vec::with_capacity(total);
        components.extend_from_slice(core_entries::CONTROLS_INPUTS);
        components.extend_from_slice(nav_shell_entries::NAVIGATION_APP_SHELL);
        components.extend_from_slice(overlay_data_entries::DATA_DISPLAY_OVERLAYS);
        components.extend_from_slice(motion_pattern_entries::MOTION_LAYOUT_PATTERNS);
        components.extend_from_slice(desktop_entries::DESKTOP_HEAVY);
        components.extend_from_slice(business_desktop_entries::BUSINESS_DESKTOP);
        components.sort_by_key(|entry| entry.category.order_index());
        Self {
            schema_version: 1,
            norel_version: env!("CARGO_PKG_VERSION"),
            components,
        }
    }

    /// Total number of registered component entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.components.len()
    }

    /// Returns `true` if the registry contains zero entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    /// Exact case-insensitive lookup by stable kebab-case `id`.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&ComponentEntry> {
        self.components
            .iter()
            .find(|entry| entry.id.eq_ignore_ascii_case(id))
    }

    /// Returns all entries belonging to `cat` in canonical registry order.
    #[must_use]
    pub fn by_category(&self, cat: RegistryCategory) -> Vec<&ComponentEntry> {
        self.components
            .iter()
            .filter(|entry| entry.category == cat)
            .collect()
    }

    /// Returns all entries showcased on the Studio page matching `slug` (empty slug yields none).
    #[must_use]
    pub fn for_studio_page(&self, slug: &str) -> Vec<&ComponentEntry> {
        if slug.is_empty() {
            return Vec::new();
        }
        self.components
            .iter()
            .filter(|entry| entry.studio_page_slug.eq_ignore_ascii_case(slug))
            .collect()
    }

    /// Case-insensitive ranked search across component metadata.
    ///
    /// Score tiers: `id` exact `100` > `id` prefix `80` > `name` contains `60` >
    /// `id`/`summary`/`module_path`/`category` contains `40`. Ties preserve canonical registry
    /// order. Empty or whitespace-only queries return all entries.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&ComponentEntry> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.components.iter().collect();
        }
        let mut ranked: Vec<(u8, usize, &ComponentEntry)> = self
            .components
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                let score = score_entry(entry, &q);
                (score > 0).then_some((score, idx, entry))
            })
            .collect();
        ranked.sort_by_key(|(score, idx, _)| (Reverse(*score), *idx));
        ranked.into_iter().map(|(_, _, entry)| entry).collect()
    }

    /// Serializes the full registry to pretty-printed JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

fn score_entry(entry: &ComponentEntry, q: &str) -> u8 {
    let id = entry.id.to_ascii_lowercase();
    if id == q {
        return 100;
    }
    if id.starts_with(q) {
        return 80;
    }
    if entry.name.to_ascii_lowercase().contains(q) {
        return 60;
    }
    let matches_meta = id.contains(q)
        || entry.summary.to_ascii_lowercase().contains(q)
        || entry.module_path.to_ascii_lowercase().contains(q)
        || entry.category.slug().contains(q)
        || entry.category.label().to_ascii_lowercase().contains(q);
    if matches_meta { 40 } else { 0 }
}

#[cfg(test)]
mod tests;
