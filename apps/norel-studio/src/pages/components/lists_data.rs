//! Pure data, filtering, and sorting model for `Components / Lists & Data Views`.

use std::cmp::Ordering;

/// Searchable dropdown categories powering `SelectState<SearchableVec<SharedString>>`.
pub const LISTS_CATEGORIES: &[&str] = &[
    "All Categories",
    "Foundation",
    "Primitive",
    "Pattern",
    "Backdrop",
    "Keymap",
];

/// Sortable table header titles for the structured data list.
pub const LISTS_COLUMNS: [&str; 4] = ["Component", "Category", "Status", "Budget"];

/// Verification status tag displayed on each dataset row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentTierStatus {
    Stable,
    Active,
    Guarded,
    ZeroCpu,
}

impl ComponentTierStatus {
    /// Short display label for pills and search matching.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stable => "Stable",
            Self::Active => "Active",
            Self::Guarded => "Guarded",
            Self::ZeroCpu => "0% CPU",
        }
    }

    /// Deterministic ordering rank when sorting by the `Status` column.
    #[must_use]
    pub const fn sort_rank(self) -> u8 {
        match self {
            Self::Active => 0,
            Self::ZeroCpu => 1,
            Self::Guarded => 2,
            Self::Stable => 3,
        }
    }
}

/// One structured item in the Studio `Lists & Data Views` dataset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataRowItem {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub status: ComponentTierStatus,
    pub budget_label: &'static str,
    pub budget_rank: u32,
    pub detail: &'static str,
}

/// Canonical Slice 1 component and token dataset for filtering, sorting, and virtual scrolling.
pub const STUDIO_DATASET: &[DataRowItem] = &[
    DataRowItem {
        id: "nrl-001",
        name: "DesignPreset::Paper",
        category: "Foundation",
        status: ComponentTierStatus::Stable,
        budget_label: "0 OS deps",
        budget_rank: 0,
        detail: "Warm #FAF7F1 paper/ink palette with 1.65 reading line-height",
    },
    DataRowItem {
        id: "nrl-002",
        name: "DesignPreset::Atmosphere",
        category: "Foundation",
        status: ComponentTierStatus::Active,
        budget_label: "WCAG AAA",
        budget_rank: 1,
        detail: "Mica/Acrylic/Vibrancy alpha ladder with verified opaque fallback",
    },
    DataRowItem {
        id: "nrl-003",
        name: "BackdropSurfaceAlpha",
        category: "Backdrop",
        status: ComponentTierStatus::Stable,
        budget_label: "5 tiers",
        budget_rank: 5,
        detail: "Calibrated Canvas/Chrome/Card/Elevated/Rim translucency multipliers",
    },
    DataRowItem {
        id: "nrl-004",
        name: "detect_host_capabilities",
        category: "Backdrop",
        status: ComponentTierStatus::Guarded,
        budget_label: "Safe Rust",
        budget_rank: 0,
        detail: "Win11 build >= 22621, High Contrast, and EnableTransparency probe",
    },
    DataRowItem {
        id: "nrl-005",
        name: "apply_window_backdrop",
        category: "Backdrop",
        status: ComponentTierStatus::Guarded,
        budget_label: "Dual GPU",
        budget_rank: 2,
        detail: "Reconciles OS DWM polarity and enforces window.refresh() hygiene",
    },
    DataRowItem {
        id: "nrl-006",
        name: "NorelCommandPalette",
        category: "Primitive",
        status: ComponentTierStatus::Active,
        budget_label: "0 clip",
        budget_rank: 0,
        detail: "Borderless upstream Command hosted in focus-trapped NorelRoot dialog",
    },
    DataRowItem {
        id: "nrl-007",
        name: "NorelSkeleton",
        category: "Primitive",
        status: ComponentTierStatus::ZeroCpu,
        budget_label: "0.00% idle",
        budget_rank: 0,
        detail: "Static default placeholder; opt-in pulse stops on blur / reduce motion",
    },
    DataRowItem {
        id: "nrl-008",
        name: "NorelEmptyState",
        category: "Primitive",
        status: ComponentTierStatus::Stable,
        budget_label: "4 presets",
        budget_rank: 4,
        detail: "Preset- and NorelScope-aware empty list / search zero-hit view",
    },
    DataRowItem {
        id: "nrl-009",
        name: "NorelKbd",
        category: "Primitive",
        status: ComponentTierStatus::Stable,
        budget_label: "4 OSes",
        budget_rank: 4,
        detail: "Splits KeyChord into platform-native Cmd/Ctrl keycap badges",
    },
    DataRowItem {
        id: "nrl-010",
        name: "NorelInsetFrame",
        category: "Primitive",
        status: ComponentTierStatus::Guarded,
        budget_label: "0 clip",
        budget_rank: 0,
        detail: "Structural vertical inset protecting rounded scrollports over Mica",
    },
    DataRowItem {
        id: "nrl-011",
        name: "NorelSplitLayout",
        category: "Primitive",
        status: ComponentTierStatus::Active,
        budget_label: "720x520",
        budget_rank: 720,
        detail: "Resizable H/V 2-pane split with automatic narrow-viewport collapse",
    },
    DataRowItem {
        id: "nrl-012",
        name: "NorelStableSlot",
        category: "Primitive",
        status: ComponentTierStatus::ZeroCpu,
        budget_label: "0 jitter",
        budget_rank: 0,
        detail: "Intrinsic max-width reservation for dynamic labels and sort arrows",
    },
    DataRowItem {
        id: "nrl-013",
        name: "NorelSurface",
        category: "Foundation",
        status: ComponentTierStatus::Stable,
        budget_label: "5 levels",
        budget_rank: 5,
        detail: "4-tier override surface supporting Hairline, Tonal, and Backdrop",
    },
    DataRowItem {
        id: "nrl-014",
        name: "bind_standard_norel_keys",
        category: "Keymap",
        status: ComponentTierStatus::Guarded,
        budget_label: "0 panic",
        budget_rank: 0,
        detail: "Loads CommandRegistry chords exclusively via panic-free KeyBinding::load",
    },
    DataRowItem {
        id: "nrl-015",
        name: "CommandRegistry",
        category: "Keymap",
        status: ComponentTierStatus::Stable,
        budget_label: "EN / 中文",
        budget_rank: 2,
        detail: "Bilingual searchable suite command catalog with deterministic grouping",
    },
    DataRowItem {
        id: "nrl-016",
        name: "MiniWorkbench",
        category: "Pattern",
        status: ComponentTierStatus::Stable,
        budget_label: "3 panes",
        budget_rank: 3,
        detail: "Reference desktop shell with translucent canvas and drawer guards",
    },
    DataRowItem {
        id: "nrl-017",
        name: "FileBrowserPattern",
        category: "Pattern",
        status: ComponentTierStatus::Active,
        budget_label: "Virtualized",
        budget_rank: 10,
        detail: "Sortable multi-column file navigator with keyboard traversal",
    },
    DataRowItem {
        id: "nrl-018",
        name: "ChatAgentPattern",
        category: "Pattern",
        status: ComponentTierStatus::Active,
        budget_label: "4 presets",
        budget_rank: 4,
        detail: "Agent conversation stream with exhaustive preset chrome adaptation",
    },
    DataRowItem {
        id: "nrl-019",
        name: "KnowledgePattern",
        category: "Pattern",
        status: ComponentTierStatus::Stable,
        budget_label: "LH 1.65",
        budget_rank: 165,
        detail: "Long-form reading workspace paired with Paper warm typography",
    },
    DataRowItem {
        id: "nrl-020",
        name: "SettingsPattern",
        category: "Pattern",
        status: ComponentTierStatus::ZeroCpu,
        budget_label: "0.00% idle",
        budget_rank: 0,
        detail: "Categorized preferences layout with live density and motion sync",
    },
];

/// Normalizes an optional dropdown selection (`"All Categories"` or blank maps to `None`).
#[must_use]
pub fn normalize_category_filter(selected: Option<&str>) -> Option<&str> {
    let trimmed = selected?.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("All Categories") {
        None
    } else {
        Some(trimmed)
    }
}

/// Filters `rows` by optional `category` and case-insensitive substring `query`, then sorts
/// deterministically by `sort_col` (`0=Component`, `1=Category`, `2=Status`, `3=Budget`).
#[must_use]
pub fn filter_and_sort_rows<'a>(
    rows: &'a [DataRowItem],
    category: Option<&str>,
    query: &str,
    sort_col: usize,
    ascending: bool,
) -> Vec<&'a DataRowItem> {
    let active_cat = normalize_category_filter(category);
    let needle = query.trim().to_ascii_lowercase();

    let mut matched: Vec<&'a DataRowItem> = rows
        .iter()
        .filter(|row| match active_cat {
            Some(cat) => row.category.eq_ignore_ascii_case(cat),
            None => true,
        })
        .filter(|row| {
            if needle.is_empty() {
                return true;
            }
            row.name.to_ascii_lowercase().contains(&needle)
                || row.category.to_ascii_lowercase().contains(&needle)
                || row.status.label().to_ascii_lowercase().contains(&needle)
                || row.budget_label.to_ascii_lowercase().contains(&needle)
                || row.detail.to_ascii_lowercase().contains(&needle)
                || row.id.to_ascii_lowercase().contains(&needle)
        })
        .collect();

    matched.sort_by(|a, b| compare_rows(a, b, sort_col, ascending));
    matched
}

fn compare_rows(a: &DataRowItem, b: &DataRowItem, sort_col: usize, ascending: bool) -> Ordering {
    let primary = match sort_col {
        1 => a.category.cmp(b.category),
        2 => a.status.sort_rank().cmp(&b.status.sort_rank()),
        3 => a
            .budget_rank
            .cmp(&b.budget_rank)
            .then_with(|| a.budget_label.cmp(b.budget_label)),
        _ => a.name.cmp(b.name),
    };
    let ordered = if ascending {
        primary
    } else {
        primary.reverse()
    };
    ordered.then_with(|| a.id.cmp(b.id))
}

/// Returns the fixed-slot sort arrow glyph (`"↑"`, `"↓"`, or `"·"`) for `col`.
#[must_use]
pub const fn sort_indicator(active_col: usize, col: usize, ascending: bool) -> &'static str {
    if active_col != col {
        "·"
    } else if ascending {
        "↑"
    } else {
        "↓"
    }
}

/// Formats a compact status summary string for the data frame footer.
#[must_use]
pub fn dataset_summary(shown: usize, total: usize, category: Option<&str>, query: &str) -> String {
    let mut parts = vec![format!("Showing {shown} of {total} items")];
    if let Some(cat) = normalize_category_filter(category) {
        parts.push(format!("category: {cat}"));
    }
    let trimmed = query.trim();
    if !trimmed.is_empty() {
        parts.push(format!("query: \"{trimmed}\""));
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_filter_normalizes_all_and_filters_accurately() {
        assert_eq!(normalize_category_filter(None), None);
        assert_eq!(normalize_category_filter(Some("")), None);
        assert_eq!(normalize_category_filter(Some("All Categories")), None);
        assert_eq!(
            normalize_category_filter(Some("Backdrop")),
            Some("Backdrop")
        );

        let all = filter_and_sort_rows(STUDIO_DATASET, Some("All Categories"), "", 0, true);
        assert_eq!(all.len(), STUDIO_DATASET.len());

        let backdrop = filter_and_sort_rows(STUDIO_DATASET, Some("Backdrop"), "", 0, true);
        assert_eq!(backdrop.len(), 3);
        assert!(backdrop.iter().all(|row| row.category == "Backdrop"));
    }

    #[test]
    fn search_query_matches_case_insensitively_across_fields() {
        let mica = filter_and_sort_rows(STUDIO_DATASET, None, "MICA", 0, true);
        assert!(!mica.is_empty());
        assert!(mica.iter().any(|row| row.name == "NorelInsetFrame"));

        let zero_cpu = filter_and_sort_rows(STUDIO_DATASET, None, "0% cpu", 0, true);
        assert_eq!(zero_cpu.len(), 3);

        let none =
            filter_and_sort_rows(STUDIO_DATASET, Some("Keymap"), "NonExistentToken", 0, true);
        assert!(none.is_empty());
    }

    #[test]
    fn sorting_all_columns_ascending_and_descending_is_total_and_stable() {
        let by_name_asc = filter_and_sort_rows(STUDIO_DATASET, None, "", 0, true);
        let by_name_desc = filter_and_sort_rows(STUDIO_DATASET, None, "", 0, false);
        assert!(by_name_asc.windows(2).all(|w| w[0].name <= w[1].name));
        assert!(by_name_desc.windows(2).all(|w| w[0].name >= w[1].name));

        let by_cat = filter_and_sort_rows(STUDIO_DATASET, None, "", 1, true);
        assert!(by_cat.windows(2).all(|w| w[0].category <= w[1].category));

        let by_status = filter_and_sort_rows(STUDIO_DATASET, None, "", 2, true);
        assert!(
            by_status
                .windows(2)
                .all(|w| w[0].status.sort_rank() <= w[1].status.sort_rank())
        );

        let by_budget_desc = filter_and_sort_rows(STUDIO_DATASET, None, "", 3, false);
        assert!(
            by_budget_desc
                .windows(2)
                .all(|w| w[0].budget_rank >= w[1].budget_rank)
        );
        assert_eq!(
            by_budget_desc.first().map(|r| r.name),
            Some("NorelSplitLayout")
        );
    }

    #[test]
    fn sort_indicator_and_summary_helpers_format_deterministically() {
        assert_eq!(sort_indicator(0, 0, true), "↑");
        assert_eq!(sort_indicator(0, 0, false), "↓");
        assert_eq!(sort_indicator(0, 2, true), "·");

        assert_eq!(
            dataset_summary(3, 20, Some("Backdrop"), "mica"),
            "Showing 3 of 20 items · category: Backdrop · query: \"mica\""
        );
        assert_eq!(
            dataset_summary(20, 20, Some("All Categories"), "   "),
            "Showing 20 of 20 items"
        );
    }
}
