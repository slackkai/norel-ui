use std::collections::HashSet;

use super::{ComponentRegistry, RegistryCategory, STUDIO_PAGE_SLUGS};

fn is_kebab_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && !id.ends_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[test]
fn builtin_has_80_unique_valid_entries_in_category_order() {
    let reg = ComponentRegistry::builtin();
    assert_eq!(reg.schema_version, 1);
    assert_eq!(reg.norel_version, env!("CARGO_PKG_VERSION"));
    assert_eq!(reg.len(), 80);
    assert!(!reg.is_empty());

    let mut seen_ids = HashSet::with_capacity(reg.len());
    let mut prev_rank = 0usize;
    for entry in &reg.components {
        assert!(is_kebab_id(entry.id), "invalid kebab id: {}", entry.id);
        assert!(seen_ids.insert(entry.id), "duplicate id: {}", entry.id);

        let rank = RegistryCategory::ALL
            .iter()
            .position(|c| *c == entry.category)
            .unwrap_or(usize::MAX);
        assert!(
            rank >= prev_rank,
            "entry {} broke RegistryCategory::ALL order",
            entry.id
        );
        prev_rank = rank;

        assert!(
            entry.module_path.starts_with("norel_ui::"),
            "{}: module_path must start with norel_ui::",
            entry.id
        );
        assert!(
            !entry.summary.is_empty() && entry.summary.len() <= 140,
            "{}: summary len {} out of bounds",
            entry.id,
            entry.summary.len()
        );
        assert!(
            entry.props.len() <= 6,
            "{}: too many props ({})",
            entry.id,
            entry.props.len()
        );
        let example_lines = entry.example_rust.lines().count();
        assert!(
            (1..=8).contains(&example_lines),
            "{}: example_rust has {example_lines} lines (must be 1..=8)",
            entry.id
        );
        assert!(!entry.a11y_role.is_empty(), "{}: empty a11y_role", entry.id);
        assert!(
            !entry.keyboard_nav.is_empty(),
            "{}: empty keyboard_nav",
            entry.id
        );
        assert!(
            entry.studio_page_slug.is_empty()
                || STUDIO_PAGE_SLUGS.contains(&entry.studio_page_slug),
            "{}: unknown studio_page_slug {:?}",
            entry.id,
            entry.studio_page_slug
        );
    }
}

#[test]
fn categories_and_compositions_are_complete_and_valid() {
    let reg = ComponentRegistry::builtin();
    let expected_counts = [
        (RegistryCategory::Controls, 10),
        (RegistryCategory::Inputs, 13),
        (RegistryCategory::Navigation, 7),
        (RegistryCategory::DataDisplay, 15),
        (RegistryCategory::Overlays, 8),
        (RegistryCategory::MotionLayout, 14),
        (RegistryCategory::Patterns, 8),
        (RegistryCategory::AppShell, 5),
    ];
    let mut sum = 0usize;
    for (cat, count) in expected_counts {
        let items = reg.by_category(cat);
        assert!(!items.is_empty(), "category {:?} must be non-empty", cat);
        assert_eq!(items.len(), count, "unexpected count for {:?}", cat);
        sum += items.len();

        let Ok(json_slug) = serde_json::to_string(&cat) else {
            panic!("failed to serialize category {:?}", cat);
        };
        assert_eq!(json_slug, format!("\"{}\"", cat.slug()));
        assert!(!cat.label().is_empty());
    }
    assert_eq!(sum, 80);
    assert_eq!(reg.by_category(RegistryCategory::Patterns).len(), 8);

    for entry in &reg.components {
        let mut comp_seen = HashSet::new();
        for &target in entry.recommended_compositions {
            assert_ne!(
                target, entry.id,
                "{}: recommended_compositions must not reference self",
                entry.id
            );
            assert!(
                reg.find(target).is_some(),
                "{}: unknown recommended composition {target}",
                entry.id
            );
            assert!(
                comp_seen.insert(target),
                "{}: duplicate recommended composition {target}",
                entry.id
            );
        }
    }
}

#[test]
fn find_page_filter_and_search_ranking_work() {
    let reg = ComponentRegistry::builtin();

    let Some(btn) = reg.find("BUTTON") else {
        panic!("expected case-insensitive find(\"BUTTON\") to succeed");
    };
    assert_eq!(btn.id, "button");
    assert_eq!(btn.name, "NorelButton");
    assert!(reg.find("nonexistent-widget").is_none());

    let controls_page = reg.for_studio_page("controls");
    assert!(controls_page.iter().any(|e| e.id == "button"));
    assert_eq!(controls_page.len(), 19);
    assert_eq!(reg.for_studio_page("CONTROLS").len(), 19);
    assert!(reg.for_studio_page("colors").is_empty());
    assert!(reg.for_studio_page("").is_empty());

    assert_eq!(reg.search("").len(), 80);
    assert_eq!(reg.search("   ").len(), 80);

    let tab_hits = reg.search("tab");
    assert!(!tab_hits.is_empty());
    assert_eq!(tab_hits[0].id, "tabs");
    assert_eq!(reg.search("TAB")[0].id, "tabs");

    let exact_hits = reg.search("tabs");
    assert_eq!(exact_hits[0].id, "tabs");

    let name_hits = reg.search("NorelSwitch");
    assert_eq!(name_hits[0].id, "switch");

    let cat_hits = reg.search("app_shell");
    let cat_ids: Vec<&str> = cat_hits.iter().map(|e| e.id).collect();
    assert_eq!(
        cat_ids,
        vec![
            "app",
            "root",
            "command-hub",
            "window-close-guard",
            "window-manager"
        ]
    );

    assert!(reg.search("zzz-no-such-component-999").is_empty());
}

#[test]
fn json_export_roundtrips_with_80_components() {
    let reg = ComponentRegistry::builtin();
    let Ok(json) = reg.to_json_pretty() else {
        panic!("registry JSON export failed");
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&json) else {
        panic!("exported registry JSON did not parse");
    };
    assert_eq!(val["schema_version"].as_u64(), Some(1));
    assert_eq!(
        val["norel_version"].as_str(),
        Some(env!("CARGO_PKG_VERSION"))
    );
    let Some(arr) = val["components"].as_array() else {
        panic!("components field must be a JSON array");
    };
    assert_eq!(arr.len(), 80);

    let Some(first) = reg.find("button") else {
        panic!("button entry missing");
    };
    let Ok(entry_json) = first.to_json_pretty() else {
        panic!("entry JSON export failed");
    };
    let Ok(entry_val) = serde_json::from_str::<serde_json::Value>(&entry_json) else {
        panic!("entry JSON did not parse");
    };
    assert_eq!(entry_val["id"].as_str(), Some("button"));
    assert_eq!(entry_val["category"].as_str(), Some("controls"));
}

#[test]
fn frozen_80_ids_canonical_order_and_scoring_precedence() {
    let reg = ComponentRegistry::builtin();
    let expected_ids = [
        "button",
        "switch",
        "checkbox",
        "radio-group",
        "segmented-control",
        "badge",
        "chip",
        "kbd",
        "rating",
        "dirty-bar",
        "field",
        "input-frame",
        "textarea-frame",
        "stepper",
        "select",
        "combobox",
        "calendar-frame",
        "date-picker",
        "time-field",
        "color-picker",
        "code-editor",
        "form-state",
        "file-drop-zone",
        "tabs",
        "nav-rail",
        "titlebar",
        "toolbar",
        "status-bar",
        "breadcrumb",
        "pagination",
        "surface",
        "callout",
        "divider",
        "progress",
        "skeleton",
        "empty-state",
        "avatar",
        "list-row",
        "table-frame",
        "tree-frame",
        "chart-card",
        "diff-frame",
        "accordion",
        "markdown",
        "filtered-list",
        "dialog",
        "sheet",
        "popover",
        "tooltip",
        "dropdown-menu",
        "command-palette",
        "toast",
        "hover-card",
        "feedback-layer",
        "expand",
        "drawer-reveal",
        "smooth-scroll",
        "stable-slot",
        "scope-box",
        "inset-frame",
        "split-layout",
        "dock-skin",
        "workspace",
        "panel",
        "canvas",
        "node-editor",
        "master-detail",
        "mini-workbench",
        "settings-pattern",
        "file-browser-pattern",
        "chat-agent-pattern",
        "knowledge-pattern",
        "record-coordinator",
        "async-resource",
        "paged-resource",
        "app",
        "root",
        "command-hub",
        "window-close-guard",
        "window-manager",
    ];
    let actual_ids: Vec<&str> = reg.components.iter().map(|e| e.id).collect();
    assert_eq!(actual_ids, expected_ids);

    let tab_ids: Vec<&str> = reg.search("tab").iter().map(|e| e.id).collect();
    assert!(tab_ids.len() >= 3);
    assert_eq!(&tab_ids[..3], &["tabs", "table-frame", "stable-slot"]);

    let Some(popover) = reg.find("popover") else {
        panic!("popover missing");
    };
    assert!(popover.supports_scope && popover.respects_reduce_motion);

    let Some(drawer) = reg.find("drawer-reveal") else {
        panic!("drawer-reveal missing");
    };
    assert!(!drawer.supports_scope && drawer.respects_reduce_motion);

    let Some(dialog) = reg.find("dialog") else {
        panic!("dialog missing");
    };
    assert!(!dialog.supports_scope);
}
