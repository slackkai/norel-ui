//! Registry entries for Navigation (6) and AppShell (2) — 8 entries total.

use super::{ComponentEntry, RegistryCategory as C};

pub(super) const NAVIGATION_APP_SHELL: &[ComponentEntry] = &[
    ComponentEntry {
        id: "tabs",
        name: "NorelTabs",
        category: C::Navigation,
        summary: "Wrapping tab bar with spring-gliding indicator supporting Underline, Pill, Segmented, and Editorial styles.",
        module_path: "norel_ui::NorelTabs",
        props: props_list![
            "items" : "Vec<NorelTabItem>" = "required" => "Tab items with id and label";
            "active_id" : "SharedString" = "required" => "Currently active tab id";
            "tab_style" : "TabStyle" = "Auto" => "Auto, Underline, Pill, Segmented, Editorial";
            "size" : "NorelButtonSize" = "Auto" => "Tab height and font scale";
            "on_select" : "Fn(&SharedString, &mut Window, &mut App)" = "None" => "Selection handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Left/Right/Home/End",
        a11y_role: "TabList/Tab",
        recommended_compositions: &["surface", "segmented-control"],
        studio_page_slug: "navigation",
        example_rust: "NorelTabs::new(\n    \"doc-tabs\",\n    vec![\n        NorelTabItem::new(\"overview\", \"Overview\"),\n        NorelTabItem::new(\"tokens\", \"Tokens\"),\n    ],\n    \"overview\",\n)",
    },
    ComponentEntry {
        id: "nav-rail",
        name: "NorelNavRail",
        category: C::Navigation,
        summary: "Morphing navigation container adapting seamlessly across all NavStyle paradigms with roving keyboard focus.",
        module_path: "norel_ui::NorelNavRail",
        props: props_list![
            "items" : "Vec<NorelNavItem>" = "required" => "Navigation entries with icons";
            "active_id" : "SharedString" = "required" => "Active route id";
            "collapsed" : "bool" = "false" => "Icon-only collapsed mode";
            "nav_style" : "NavStyle" = "Preset" => "Overrides preset NavStyle";
            "header" : "impl IntoElement" = "None" => "Pinned top rail slot";
            "on_select" : "Fn(&SharedString, &mut Window, &mut App)" = "None" => "Selection handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Up/Down/Home/End focus; Enter/Space activate",
        a11y_role: "Navigation/Tab",
        recommended_compositions: &["titlebar", "split-layout", "mini-workbench"],
        studio_page_slug: "navigation",
        example_rust: "NorelNavRail::new(\n    \"main-nav\",\n    vec![\n        NorelNavItem::new(\"home\", \"Home\", IconName::LayoutDashboard),\n        NorelNavItem::new(\"settings\", \"Settings\", IconName::Settings),\n    ],\n    \"home\",\n)",
    },
    ComponentEntry {
        id: "titlebar",
        name: "NorelTitlebar",
        category: C::Navigation,
        summary: "Cross-platform frameless window titlebar honoring WindowControlsSide and ShellLayoutKind chrome.",
        module_path: "norel_ui::NorelTitlebar",
        props: props_list![
            "title" : "SharedString" = "required" => "Window title text";
            "subtitle" : "SharedString" = "None" => "Optional muted subtitle";
            "leading" : "impl IntoElement" = "None" => "Slot after left controls";
            "center" : "impl IntoElement" = "None" => "Centered titlebar slot";
            "trailing" : "impl IntoElement" = "None" => "Slot before caption buttons";
            "on_close_request" : "Fn(&mut Window, &mut App)" = "guard" => "Custom close button handler";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Tab through caption buttons",
        a11y_role: "TitleBar",
        recommended_compositions: &["nav-rail", "command-palette"],
        studio_page_slug: "navigation",
        example_rust: "NorelTitlebar::new(\"Norel Studio\")\n    .subtitle(\"Workspace\")",
    },
    ComponentEntry {
        id: "toolbar",
        name: "NorelToolbar",
        category: C::Navigation,
        summary: "Wrapping horizontal action toolbar with leading, center, and trailing clusters safe at narrow widths.",
        module_path: "norel_ui::NorelToolbar",
        props: props_list![
            "leading" : "impl IntoElement" = "empty" => "Appends to leading cluster";
            "center" : "impl IntoElement" = "empty" => "Appends to center cluster";
            "trailing" : "impl IntoElement" = "empty" => "Appends to trailing cluster";
            "bordered" : "bool" = "true" => "Toggles toolbar border chrome";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab through child controls",
        a11y_role: "Toolbar",
        recommended_compositions: &["button", "segmented-control", "input-frame"],
        studio_page_slug: "navigation",
        example_rust: "NorelToolbar::new()\n    .leading(NorelButton::new(\"new\").label(\"New\").primary())\n    .trailing(NorelButton::new(\"sync\").label(\"Sync\").ghost())",
    },
    ComponentEntry {
        id: "status-bar",
        name: "NorelStatusBar",
        category: C::Navigation,
        summary: "Compact bottom status strip adapting surface tier and divider rule across all design languages.",
        module_path: "norel_ui::NorelStatusBar",
        props: props_list![
            "leading" : "impl IntoElement" = "empty" => "Appends to left cluster";
            "trailing" : "impl IntoElement" = "empty" => "Appends to right cluster";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "Status",
        recommended_compositions: &["toolbar", "progress"],
        studio_page_slug: "navigation",
        example_rust: "NorelStatusBar::new()\n    .leading(NorelBadge::new(\"Ready\").success().small())\n    .trailing(NorelBadge::new(\"UTF-8\").small())",
    },
    ComponentEntry {
        id: "breadcrumb",
        name: "NorelBreadcrumb",
        category: C::Navigation,
        summary: "Wrapping hierarchical path breadcrumb bar with clickable ancestor segments and custom separators.",
        module_path: "norel_ui::NorelBreadcrumb",
        props: props_list![
            "items" : "Vec<NorelBreadcrumbItem>" = "required" => "Ordered trail segments";
            "separator" : "SharedString" = "\"/\"" => "Delimiter between segments";
            "on_select" : "Fn(&SharedString, &mut Window, &mut App)" = "None" => "Ancestor click handler";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab to links; Enter activate",
        a11y_role: "Navigation/Link",
        recommended_compositions: &["toolbar", "titlebar"],
        studio_page_slug: "navigation",
        example_rust: "NorelBreadcrumb::new(\n    \"path\",\n    vec![\n        NorelBreadcrumbItem::new(\"root\", \"Workspace\"),\n        NorelBreadcrumbItem::new(\"src\", \"src\"),\n    ],\n)",
    },
    ComponentEntry {
        id: "app",
        name: "NorelApp",
        category: C::AppShell,
        summary: "Zero-boilerplate desktop launcher wiring host capabilities, theme projection, keymap, and NorelRoot.",
        module_path: "norel_ui::NorelApp",
        props: props_list![
            "preset" : "PresetId" = "Precision" => "Built-in design language";
            "custom_preset" : "DesignPreset" = "None" => "Contract or builder preset";
            "theme_mode" : "ThemeMode" = "Preset" => "Light, Dark, or Oled";
            "window_size" : "(Pixels, Pixels)" = "1180x760" => "Initial window size";
            "persist_window_state" : "impl Into<String>" = "None" => "Multi-monitor bounds recall";
            "on_setup" : "FnOnce(&mut App)" = "None" => "Pre-window keymap/init hook";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "binds standard keys (Ctrl/Cmd+K, Tab, Shift+Tab)",
        a11y_role: "none",
        recommended_compositions: &["root", "titlebar"],
        studio_page_slug: "",
        example_rust: "NorelApp::new(\"My App\")\n    .preset(PresetId::Ceramic)\n    .theme_mode(ThemeMode::Light)\n    .window_size(px(1200.0), px(760.0))",
    },
    ComponentEntry {
        id: "root",
        name: "NorelRoot",
        category: C::AppShell,
        summary: "Window root overlay facade mounting Dialog, Sheet, NotificationList, FocusTrap, and scroll bleed guard.",
        module_path: "norel_ui::NorelRoot",
        props: props_list![
            "wrap" : "fn(AnyView, &mut Window, &mut App)" = "method" => "Mounts root & overlay guard";
            "open_dialog" : "fn(&mut Window, &mut App, F)" = "method" => "Opens themed modal Dialog";
            "open_sheet" : "fn(Placement, &mut Window, &mut App, F)" = "method" => "Opens themed edge Sheet";
            "push_toast" : "fn(ToastLevel, title, msg, ...)" = "method" => "Pushes themed notification";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Tab/Shift+Tab focus cycling; overlay focus traps",
        a11y_role: "Window",
        recommended_compositions: &["dialog", "sheet", "toast"],
        studio_page_slug: "",
        example_rust: "NorelRoot::wrap(root_view, window, cx)",
    },
];
