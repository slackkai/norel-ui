//! Registry entries for DataDisplay (11) and Overlays (7) — 18 entries total.

use super::{ComponentEntry, RegistryCategory as C};

pub(super) const DATA_DISPLAY_OVERLAYS: &[ComponentEntry] = &[
    ComponentEntry {
        id: "surface",
        name: "NorelSurface",
        category: C::DataDisplay,
        summary: "Elevation surface and card container adapting borders, shadows, and specular rims to CardStyle.",
        module_path: "norel_ui::NorelSurface",
        props: props_list![
            "level" : "SurfaceLevel" = "required" => "Surface elevation rung";
            "card" : "fn(self)" = "false" => "Applies preset CardStyle chrome";
            "card_style" : "CardStyle" = "Preset" => "Overrides CardStyle";
            "interactive" : "bool" = "false" => "Hover cursor and state tint";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["scope-box", "callout"],
        studio_page_slug: "layout",
        example_rust: "NorelSurface::panel()\n    .p(px(16.0))\n    .child(\"Card body\")",
    },
    ComponentEntry {
        id: "callout",
        name: "NorelCallout",
        category: C::DataDisplay,
        summary: "Inline semantic banner built on NorelSurface with accent bar, tone icon, action slot, and dismiss button.",
        module_path: "norel_ui::NorelCallout",
        props: props_list![
            "tone" : "NorelCalloutTone" = "Info" => "Info, Success, Warning, Danger, Neutral";
            "title" : "SharedString" = "required" => "Banner headline text";
            "description" : "SharedString" = "None" => "Supporting body copy";
            "action" : "impl IntoElement" = "None" => "Optional inline action";
            "on_close" : "Fn(&ClickEvent, &mut Window, &mut App)" = "None" => "Dismiss handler";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "Note",
        recommended_compositions: &["surface", "button"],
        studio_page_slug: "overlays",
        example_rust: "NorelCallout::info(\"tip\", \"Design contract ready\")\n    .description(\"All 8 presets pass WCAG contrast.\")",
    },
    ComponentEntry {
        id: "divider",
        name: "NorelDivider",
        category: C::DataDisplay,
        summary: "Horizontal or vertical separator supporting solid rules, GPU-quad dashed lines, and centered labels.",
        module_path: "norel_ui::NorelDivider",
        props: props_list![
            "divider_style" : "DividerStyle" = "Solid" => "Solid or Dashed rule";
            "label" : "SharedString" = "None" => "Centered horizontal label";
            "thickness" : "f32" = "1px/2px" => "Line thickness in logical px";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["surface", "toolbar"],
        studio_page_slug: "layout",
        example_rust: "NorelDivider::horizontal()\n    .dashed()\n    .label(\"Section\")",
    },
    ComponentEntry {
        id: "progress",
        name: "NorelProgress",
        category: C::DataDisplay,
        summary: "Determinate and opt-in indeterminate linear or circular progress indicator with spring value gliding.",
        module_path: "norel_ui::NorelProgress",
        props: props_list![
            "value" : "f32" = "0.0..=1.0" => "Completion fraction";
            "tone" : "NorelProgressTone" = "Primary" => "Semantic accent tone";
            "indeterminate" : "bool" = "false" => "Opt-in sweep animation";
            "label" : "SharedString" = "None" => "Descriptive progress label";
            "show_value" : "bool" = "false" => "Width-stable percentage readout";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "none",
        a11y_role: "ProgressIndicator",
        recommended_compositions: &["status-bar", "callout"],
        studio_page_slug: "overlays",
        example_rust: "NorelProgress::linear(0.72)\n    .label(\"Indexing workspace\")\n    .show_value(true)",
    },
    ComponentEntry {
        id: "skeleton",
        name: "NorelSkeleton",
        category: C::DataDisplay,
        summary: "Static-by-default loading placeholder with blur- and reduced-motion-safe opt-in pulsing.",
        module_path: "norel_ui::NorelSkeleton",
        props: props_list![
            "animate" : "bool" = "false" => "Opt-in active-window pulse";
            "line" : "fn()" = "constructor" => "Single text-line placeholder";
            "circle" : "fn(Pixels)" = "constructor" => "Circular avatar placeholder";
            "card" : "fn(Pixels)" = "constructor" => "Full-width card placeholder";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["list-row", "chart-card"],
        studio_page_slug: "lists",
        example_rust: "NorelSkeleton::card(px(96.0))\n    .animate(false)",
    },
    ComponentEntry {
        id: "empty-state",
        name: "NorelEmptyState",
        category: C::DataDisplay,
        summary: "Structured empty state for zero-hit lists and uninitialized panes with icon emblem and action slot.",
        module_path: "norel_ui::NorelEmptyState",
        props: props_list![
            "title" : "SharedString" = "required" => "Empty view headline";
            "description" : "SharedString" = "None" => "Muted guidance copy";
            "icon" : "IconName" = "None" => "Optional leading emblem";
            "action" : "impl IntoElement" = "None" => "Call-to-action control";
            "compact" : "bool" = "false" => "Tighter popover padding";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab to action button",
        a11y_role: "Group",
        recommended_compositions: &["button", "surface"],
        studio_page_slug: "lists",
        example_rust: "NorelEmptyState::new(\"No matching results\")\n    .description(\"Try clearing the active filter.\")\n    .compact(true)",
    },
    ComponentEntry {
        id: "avatar",
        name: "NorelAvatar",
        category: C::DataDisplay,
        summary: "Adaptive user avatar rendering images or Unicode/CJK initials with optional corner presence status dot.",
        module_path: "norel_ui::NorelAvatar",
        props: props_list![
            "name" : "SharedString" = "required" => "Name for initials fallback";
            "image" : "ImageSource" = "None" => "Avatar image source";
            "size" : "AvatarSize" = "Medium" => "XSmall..Large diameter";
            "status" : "AvatarStatus" = "None" => "Online, Busy, Away, Offline";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "Image",
        recommended_compositions: &["list-row", "chat-agent-pattern"],
        studio_page_slug: "lists",
        example_rust: "NorelAvatar::new(\"Ada Lovelace\")\n    .size(AvatarSize::Medium)\n    .status(AvatarStatus::Online)",
    },
    ComponentEntry {
        id: "list-row",
        name: "NorelListRow",
        category: C::DataDisplay,
        summary: "Interactive list row over NorelFeedbackLayer with ellipsis-safe text, leading/trailing slots, and selection.",
        module_path: "norel_ui::NorelListRow",
        props: props_list![
            "title" : "SharedString" = "required" => "Primary row title";
            "subtitle" : "SharedString" = "None" => "Secondary muted line";
            "leading" : "impl IntoElement" = "None" => "Leading avatar or icon";
            "trailing" : "impl IntoElement" = "None" => "Trailing badge or action";
            "selected" : "bool" = "false" => "Selected row styling";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Enter/Space activate",
        a11y_role: "ListItem",
        recommended_compositions: &["smooth-scroll", "avatar", "badge"],
        studio_page_slug: "lists",
        example_rust: "NorelListRow::new(\"row-1\", \"Design tokens\")\n    .subtitle(\"Updated 2m ago\")\n    .selected(true)\n    .on_click(|_, _, _| {})",
    },
    ComponentEntry {
        id: "table-frame",
        name: "NorelTableFrame",
        category: C::DataDisplay,
        summary: "Preset card frame hosting upstream DataTable or virtual lists with header, toolbar, and status footer.",
        module_path: "norel_ui::NorelTableFrame",
        props: props_list![
            "title" : "SharedString" = "None" => "Header heading text";
            "count_badge" : "SharedString" = "None" => "Count badge beside title";
            "toolbar" : "impl IntoElement" = "None" => "Filter/action toolbar";
            "body_height" : "Pixels" = "px(280.0)" => "Table viewport height";
            "footer" : "NorelStatusBar" = "None" => "Bottom status bar";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "upstream DataTable arrows/Enter",
        a11y_role: "Table",
        recommended_compositions: &["surface", "toolbar"],
        studio_page_slug: "lists",
        example_rust: "NorelTableFrame::new(div().child(\"Rows\"))\n    .title(\"Deployments\")\n    .count_badge(\"12\")\n    .body_height(px(240.0))",
    },
    ComponentEntry {
        id: "tree-frame",
        name: "NorelTreeFrame",
        category: C::DataDisplay,
        summary: "Structural inset card hosting upstream Tree or outline elements without rounded overflow clipping.",
        module_path: "norel_ui::NorelTreeFrame",
        props: props_list![
            "title" : "SharedString" = "None" => "Header heading text";
            "count_badge" : "SharedString" = "None" => "Item count badge";
            "toolbar" : "impl IntoElement" = "None" => "Optional toolbar strip";
            "body_height" : "Pixels" = "px(240.0)" => "Tree viewport height";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "upstream Tree arrows; Left/Right collapse/expand",
        a11y_role: "Tree",
        recommended_compositions: &["file-browser-pattern", "smooth-scroll"],
        studio_page_slug: "lists",
        example_rust: "NorelTreeFrame::from_element(div().child(\"Tree\"))\n    .title(\"Files\")\n    .body_height(px(220.0))",
    },
    ComponentEntry {
        id: "chart-card",
        name: "NorelChartCard",
        category: C::DataDisplay,
        summary: "Data-visualization card framing upstream charts with headline metric, delta badge, and HCT series legend.",
        module_path: "norel_ui::NorelChartCard",
        props: props_list![
            "title" : "SharedString" = "required" => "Card heading text";
            "metric" : "SharedString" = "None" => "Summary figure above chart";
            "delta" : "(SharedString, NorelBadgeVariant)" = "None" => "Delta badge";
            "legend" : "IntoIterator<NorelChartLegendItem>" = "empty" => "HCT legend";
            "chart_height" : "Pixels" = "px(200.0)" => "Chart viewport height";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "Figure",
        recommended_compositions: &["surface", "skeleton"],
        studio_page_slug: "lists",
        example_rust: "NorelChartCard::new(\"Latency\", div())\n    .metric(\"14.2 ms\")\n    .delta(\"-8%\", NorelBadgeVariant::Success)\n    .legend([NorelChartLegendItem::series(0, \"p95\")])",
    },
    ComponentEntry {
        id: "dialog",
        name: "NorelDialog",
        category: C::Overlays,
        summary: "Declarative modal dialog builder opened through NorelRoot with focus trap and preset overlay chrome.",
        module_path: "norel_ui::NorelDialog",
        props: props_list![
            "title" : "SharedString" = "required" => "Modal title text";
            "subtitle" : "SharedString" = "None" => "Muted subtitle below title";
            "width" : "Pixels" = "px(448.0)" => "Explicit modal width";
            "overlay_closable" : "bool" = "true" => "Dismiss on backdrop click";
            "body" : "Fn(&mut Window, &mut App) -> E" = "None" => "Body builder";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "focus trap; Tab cycle; Escape close",
        a11y_role: "Dialog",
        recommended_compositions: &["button", "callout"],
        studio_page_slug: "overlays",
        example_rust: "NorelDialog::new(\"Delete workspace\")\n    .subtitle(\"This action cannot be undone.\")\n    .width(px(440.0))\n    .body(|_, _| div().child(\"Confirm removal?\"))",
    },
    ComponentEntry {
        id: "sheet",
        name: "NorelSheet",
        category: C::Overlays,
        summary: "Declarative edge drawer sheet opened through NorelRoot with scroll-bleed guard and optional resize.",
        module_path: "norel_ui::NorelSheet",
        props: props_list![
            "title" : "SharedString" = "required" => "Drawer title text";
            "placement" : "Placement" = "Right" => "Left, Right, Top, or Bottom";
            "size" : "Pixels" = "Upstream" => "Drawer width or height";
            "resizable" : "bool" = "true" => "Interactive edge resizing";
            "body" : "Fn(&mut Window, &mut App) -> E" = "None" => "Body builder";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "focus trap; Escape close",
        a11y_role: "Dialog",
        recommended_compositions: &["list-row", "button"],
        studio_page_slug: "overlays",
        example_rust: "NorelSheet::new(\"Inspector\")\n    .placement(Placement::Right)\n    .size(px(360.0))\n    .body(|_, _| div().child(\"Details\"))",
    },
    ComponentEntry {
        id: "popover",
        name: "NorelPopover",
        category: C::Overlays,
        summary: "Anchored floating surface over upstream Popover with reduced-motion-safe entrance fade and slide.",
        module_path: "norel_ui::NorelPopover",
        props: props_list![
            "trigger" : "impl IntoElement" = "None" => "Element opening popover";
            "anchor" : "Anchor" = "TopLeft" => "Surface anchor corner";
            "offset" : "Pixels" = "None" => "Gap from trigger";
            "overlay_closable" : "bool" = "true" => "Dismiss on outside click";
            "content" : "Fn(&mut PopoverState, ...)" = "None" => "Content builder";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Escape close",
        a11y_role: "Group",
        recommended_compositions: &["button", "dropdown-menu"],
        studio_page_slug: "overlays",
        example_rust: "NorelPopover::new(\"info-pop\")\n    .trigger(NorelButton::new(\"pop-btn\").label(\"Info\"))\n    .content(|_, _, _| div().p(px(8.0)).child(\"Details\"))",
    },
    ComponentEntry {
        id: "tooltip",
        name: "NorelTooltip",
        category: C::Overlays,
        summary: "Preset-styled tooltip builder supporting text, custom elements, and live action shortcut hints.",
        module_path: "norel_ui::NorelTooltip",
        props: props_list![
            "new" : "SharedString" = "constructor" => "Plain-text tooltip copy";
            "element" : "Fn(&mut Window, &mut App) -> E" = "constructor" => "Custom view";
            "action" : "(&dyn Action, Option<&str>)" = "None" => "Shortcut hint";
            "build" : "fn(self, &mut Window, &mut App)" = "method" => "Builds AnyView";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "shows on keyboard focus & hover; Escape dismiss",
        a11y_role: "Tooltip",
        recommended_compositions: &["button", "kbd"],
        studio_page_slug: "overlays",
        example_rust: "NorelTooltip::new(\"Copy snippet\")",
    },
    ComponentEntry {
        id: "dropdown-menu",
        name: "NorelDropdownMenu",
        category: C::Overlays,
        summary: "Anchored dropdown menu over NorelPopover with icons, shortcuts, checkmarks, sections, and keyboard nav.",
        module_path: "norel_ui::NorelDropdownMenu",
        props: props_list![
            "trigger" : "impl IntoElement" = "None" => "Menu trigger element";
            "anchor" : "Anchor" = "TopLeft" => "Popover anchor corner";
            "min_width" : "Pixels" = "px(196.0)" => "Minimum menu width";
            "item" : "NorelMenuItem" = "empty" => "Appends action/section/rule";
            "items" : "IntoIterator<NorelMenuItem>" = "empty" => "Appends entries";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Up/Down/Home/End; Enter/Space; Escape",
        a11y_role: "Menu/MenuItem",
        recommended_compositions: &["button", "kbd"],
        studio_page_slug: "overlays",
        example_rust: "NorelDropdownMenu::new(\"file-menu\")\n    .trigger(NorelButton::new(\"file-btn\").label(\"File\"))\n    .item(NorelMenuItem::action(\"Save\").shortcut(\"Ctrl+S\"))\n    .item(NorelMenuItem::separator())\n    .item(NorelMenuItem::action(\"Delete\").danger(true))",
    },
    ComponentEntry {
        id: "command-palette",
        name: "NorelCommandPalette",
        category: C::Overlays,
        summary: "Modal command launcher grouping CommandRegistry entries with live filtering and NorelKbd badges.",
        module_path: "norel_ui::NorelCommandPalette",
        props: props_list![
            "open" : "fn(CommandRegistry, ...)" = "method" => "Opens auto-focused palette";
            "group_commands" : "fn(&CommandRegistry)" = "method" => "Groups by category";
            "resolve_command_id" : "fn(&groups, IndexPath)" = "method" => "Resolves choice";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Ctrl/Cmd+K; type to filter; Up/Down; Enter; Escape",
        a11y_role: "Dialog/ListBox",
        recommended_compositions: &["kbd", "titlebar"],
        studio_page_slug: "overlays",
        example_rust: "NorelCommandPalette::open(\n    CommandRegistry::with_standard_commands(),\n    \"Run a command...\",\n    |_cmd, _, _| {},\n    window,\n    cx,\n)",
    },
    ComponentEntry {
        id: "toast",
        name: "NorelRoot::push_toast",
        category: C::Overlays,
        summary: "Transient notification helper mapping ToastLevel intents into themed upstream Notification toasts.",
        module_path: "norel_ui::NorelRoot::push_toast",
        props: props_list![
            "level" : "ToastLevel" = "required" => "Info, Success, Warning, Error";
            "title" : "SharedString" = "required" => "Toast headline";
            "message" : "SharedString" = "required" => "Toast body text";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "none (auto-dismiss)",
        a11y_role: "Alert",
        recommended_compositions: &["button", "root"],
        studio_page_slug: "overlays",
        example_rust: "NorelRoot::push_toast(\n    ToastLevel::Success,\n    \"Saved\",\n    \"Design contract exported.\",\n    window,\n    cx,\n)",
    },
];
