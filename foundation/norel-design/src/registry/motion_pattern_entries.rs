//! Registry entries for MotionLayout (8) and Patterns (5) — 13 entries total.

use super::{ComponentEntry, RegistryCategory as C};

pub(super) const MOTION_LAYOUT_PATTERNS: &[ComponentEntry] = &[
    ComponentEntry {
        id: "feedback-layer",
        name: "NorelFeedbackLayer",
        category: C::MotionLayout,
        summary: "Interactive feedback wrapper projecting ripple, ink crossfade, spotlight, detent, and hard-offset press.",
        module_path: "norel_ui::NorelFeedbackLayer",
        props: props_list![
            "signature" : "InteractionSignature" = "Preset" => "Overrides feedback signature";
            "ripple" : "bool" = "Preset" => "Overrides click Ink Ripple";
            "press_feedback" : "bool" = "true" => "Enables hover/active state layer";
            "corner_radius" : "Pixels" = "None" => "Radius hint matching child";
            "on_click" : "Fn(&ClickEvent, &mut Window, &mut App)" = "None" => "Click handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Enter/Space via on_click when focusable",
        a11y_role: "inherit",
        recommended_compositions: &["button", "list-row", "chip"],
        studio_page_slug: "motion",
        example_rust: "NorelFeedbackLayer::new(\"card-hit\")\n    .corner_radius(px(8.0))\n    .on_click(|_, _, _| {})\n    .child(\"Interactive surface\")",
    },
    ComponentEntry {
        id: "expand",
        name: "NorelExpand",
        category: C::MotionLayout,
        summary: "Interruptible critically-damped spring height and opacity expand/collapse container with zero idle CPU.",
        module_path: "norel_ui::NorelExpand",
        props: props_list![
            "open" : "bool" = "required" => "Target expanded state";
            "epsilon" : "f32" = "0.5" => "Height settle threshold in px";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "host toggles via Enter/Space",
        a11y_role: "Group",
        recommended_compositions: &["surface", "button"],
        studio_page_slug: "layout",
        example_rust: "NorelExpand::new(\"details-expand\", true)\n    .child(NorelSurface::panel().p(px(12.0)).child(\"Details\"))",
    },
    ComponentEntry {
        id: "drawer-reveal",
        name: "NorelDrawerReveal",
        category: C::MotionLayout,
        summary: "Horizontal critically-damped spring drawer container with animated seam gaps and lazy child mounting.",
        module_path: "norel_ui::NorelDrawerReveal",
        props: props_list![
            "open" : "bool" = "required" => "Target revealed state";
            "target_width" : "Pixels" = "required" => "Fixed inner width while sliding";
            "leading_gap" : "Pixels" = "px(0.0)" => "Animated left seam margin";
            "trailing_gap" : "Pixels" = "px(0.0)" => "Animated right seam margin";
            "fade" : "bool" = "true" => "Fades opacity during transition";
            "child_with" : "FnOnce() -> E" = "None" => "Lazy child skipped when closed";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["split-layout", "nav-rail"],
        studio_page_slug: "layout",
        example_rust: "NorelDrawerReveal::new(\"inspector\", true, px(284.0))\n    .leading_gap(px(8.0))\n    .child_with(|| NorelSurface::panel().child(\"Inspector\"))",
    },
    ComponentEntry {
        id: "smooth-scroll",
        name: "NorelSmoothScroll",
        category: C::MotionLayout,
        summary: "Zero-idle-CPU smooth mouse-wheel vertical scroll container with slim auto-revealing overlay scrollbars.",
        module_path: "norel_ui::NorelSmoothScroll",
        props: props_list![
            "track_scroll" : "&ScrollHandle" = "Internal" => "Binds external scroll handle";
            "scrollbar" : "bool" = "true" => "Toggles slim overlay scrollbar";
            "scrollbar_visibility" : "ScrollbarVisibility" = "Auto" => "Overlay reveal policy";
            "response_ms" : "f32" = "Preset" => "Wheel spring response ms";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "PageUp/PageDown/arrows (upstream)",
        a11y_role: "ScrollView",
        recommended_compositions: &["list-row", "surface"],
        studio_page_slug: "layout",
        example_rust: "NorelSmoothScroll::new(\"feed-scroll\")\n    .scrollbar_visibility(ScrollbarVisibility::Auto)\n    .child(\"Scrollable content\")",
    },
    ComponentEntry {
        id: "stable-slot",
        name: "NorelStableSlot",
        category: C::MotionLayout,
        summary: "Content-aware slot measuring candidate strings under live typography to eliminate sibling layout jitter.",
        module_path: "norel_ui::NorelStableSlot",
        props: props_list![
            "candidates" : "IntoIterator<SharedString>" = "required" => "Labels measured for width";
            "align" : "StableAlign" = "Center" => "Start, Center, or End";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["button", "segmented-control"],
        studio_page_slug: "layout",
        example_rust: "NorelStableSlot::label(\"Pinned\", [\"Pin Event\", \"Pinned\"])\n    .center()",
    },
    ComponentEntry {
        id: "scope-box",
        name: "NorelScopeBox",
        category: C::MotionLayout,
        summary: "Scoped subtree host painting local language tokens and vending resolved NorelScope to nested controls.",
        module_path: "norel_ui::NorelScopeBox",
        props: props_list![
            "scope" : "NorelScope" = "required" => "Local token overrides";
            "level" : "SurfaceLevel" = "Canvas" => "Painted background surface tier";
            "framed" : "bool" = "true" => "Applies card border and radius";
            "child_with_scope" : "FnOnce(NorelScope) -> E" = "None" => "Vends scope to child";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["surface", "switch"],
        studio_page_slug: "materials",
        example_rust: "NorelScopeBox::new(NorelScope::new().with_density(Density::Compact))\n    .p(px(12.0))\n    .child_with_scope(|sc| NorelSwitch::new(\"s\").scope(sc))",
    },
    ComponentEntry {
        id: "inset-frame",
        name: "NorelInsetFrame",
        category: C::MotionLayout,
        summary: "Translucent-safe rounded scroll framing card using structural vertical inset with zero rounded clipping.",
        module_path: "norel_ui::NorelInsetFrame",
        props: props_list![
            "level" : "SurfaceLevel" = "required" => "Surface elevation tier";
            "header" : "impl IntoElement" = "None" => "Fixed non-scrolling header";
            "footer" : "impl IntoElement" = "None" => "Fixed non-scrolling footer";
            "inset_y" : "f32" = "Auto" => "Vertical corner safety inset";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["smooth-scroll", "table-frame"],
        studio_page_slug: "layout",
        example_rust: "NorelInsetFrame::new(SurfaceLevel::Default)\n    .header(\"Activity\")\n    .child(NorelSmoothScroll::new(\"act\").child(\"Items\"))",
    },
    ComponentEntry {
        id: "split-layout",
        name: "NorelSplitLayout",
        category: C::MotionLayout,
        summary: "Responsive 2-pane resizable split layout that automatically collapses or stacks below a width threshold.",
        module_path: "norel_ui::NorelSplitLayout",
        props: props_list![
            "primary_size" : "Pixels" = "None" => "Initial primary pane size";
            "primary_min" : "Pixels" = "px(160.0)" => "Minimum primary pane size";
            "secondary_min" : "Pixels" = "px(180.0)" => "Minimum secondary pane size";
            "collapse_below" : "f32" = "680.0" => "Narrow collapse breakpoint";
            "stack_when_narrow" : "bool" = "true" => "Stacks panes instead of hiding";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["nav-rail", "drawer-reveal"],
        studio_page_slug: "layout",
        example_rust: "NorelSplitLayout::horizontal(\"workspace\", div(), div())\n    .primary_size(px(260.0))\n    .collapse_below(680.0)",
    },
    ComponentEntry {
        id: "mini-workbench",
        name: "MiniWorkbench",
        category: C::Patterns,
        summary: "Interactive diagnostic workspace with virtualized 10k-row stream, live filtering, inspector, and overlays.",
        module_path: "norel_ui::MiniWorkbench",
        props: props_list![
            "new" : "fn(&mut Window, &mut Context<Self>)" = "constructor" => "Demo rows only with demo-data";
            "with_entries" : "fn(Vec<DiagnosticEntry>, ...)" = "constructor" => "Custom entries";
            "set_entries" : "fn(Vec<DiagnosticEntry>, ...)" = "method" => "Refresh data keeping selected sequence ID";
            "with_labels" : "Fn(DiagnosticEntry) -> DiagnosticLabels" = "None" => "Host module, message and timestamp";
            "on_select" : "Fn(DiagnosticEntry, &mut Window, &mut App)" = "None" => "Row select";
            "on_change" : "Fn(DiagnosticEntry, &mut Window, &mut App)" = "None" => "Entry mutate";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "full keyboard via child controls",
        a11y_role: "Group",
        recommended_compositions: &["nav-rail", "split-layout", "tabs", "list-row", "status-bar"],
        studio_page_slug: "workbench",
        example_rust: "cx.new(|cx| MiniWorkbench::with_entries(vec![], window, cx))",
    },
    ComponentEntry {
        id: "settings-pattern",
        name: "SettingsPattern",
        category: C::Patterns,
        summary: "Multi-category workspace preferences pattern with bilingual search, dirty bar, and narrow tab collapse.",
        module_path: "norel_ui::SettingsPattern",
        props: props_list![
            "new" : "fn(&mut Window, &mut Context<Self>)" = "constructor" => "Default preferences";
            "with_model" : "fn(SettingsModel, ...)" = "constructor" => "Custom SettingsModel";
            "on_change" : "Fn(SettingId, &SettingValue, ...)" = "None" => "Draft value change";
            "on_apply" : "Fn(&SettingsModel, &mut Window, &mut App)" = "None" => "Commit handler";
            "on_apply_request" : "Fn(&SettingsModel, ...)" = "None" => "Wait for host confirmation before committing";
            "set_model" : "fn(SettingsModel, ...)" = "method" => "Replace preferences and sync controls";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "full keyboard via child controls",
        a11y_role: "Group",
        recommended_compositions: &["field", "switch", "select", "segmented-control", "nav-rail"],
        studio_page_slug: "settings",
        example_rust: "cx.new(|cx| SettingsPattern::new(window, cx))",
    },
    ComponentEntry {
        id: "file-browser-pattern",
        name: "FileBrowserPattern",
        category: C::Patterns,
        summary: "Virtualized workspace file browser with breadcrumbs, sortable columns, and collapsible preview drawer.",
        module_path: "norel_ui::FileBrowserPattern",
        props: props_list![
            "new" : "fn(&mut Window, &mut Context<Self>)" = "constructor" => "Sample tree only with demo-data";
            "with_model" : "fn(FileBrowserModel, ...)" = "constructor" => "Custom file tree";
            "set_model" : "fn(FileBrowserModel, ...)" = "method" => "Refresh the active tree and query";
            "on_select" : "Fn(&FileNode, &mut Window, &mut App)" = "None" => "Row select handler";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "full keyboard via child controls",
        a11y_role: "Group",
        recommended_compositions: &["tree-frame", "table-frame", "breadcrumb", "toolbar"],
        studio_page_slug: "files",
        example_rust: "cx.new(|cx| {\n    let model = FileBrowserModel::from_nodes(vec![]);\n    FileBrowserPattern::with_model(model, window, cx)\n})",
    },
    ComponentEntry {
        id: "chat-agent-pattern",
        name: "ChatAgentPattern",
        category: C::Patterns,
        summary: "Multi-thread AI agent chat workspace with collapsible tool traces, code cards, and narrow sheet folding.",
        module_path: "norel_ui::ChatAgentPattern",
        props: props_list![
            "new" : "fn(&mut Window, &mut Context<Self>)" = "constructor" => "Sample threads only with demo-data";
            "with_model" : "fn(ChatAgentModel, ...)" = "constructor" => "Custom chat threads";
            "assistant_name" : "SharedString" = "\"Assistant\"" => "Assistant header name";
            "on_send" : "Fn(&str, AgentMode, &mut Window, &mut App)" = "None" => "Prompt submit";
            "on_select_thread" : "Fn(u64, &mut Window, &mut App)" = "None" => "Thread switch";
            "on_submit" : "Fn(ChatSubmission, ...)" = "None" => "Start a host stream using the originating thread ID";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "full keyboard via child controls",
        a11y_role: "Group",
        recommended_compositions: &["textarea-frame", "avatar", "smooth-scroll", "button"],
        studio_page_slug: "chat",
        example_rust: "cx.new(|cx| {\n    let model = ChatAgentModel::from_threads(vec![]);\n    ChatAgentPattern::with_model(model, window, cx)\n})",
    },
    ComponentEntry {
        id: "knowledge-pattern",
        name: "KnowledgePattern",
        category: C::Patterns,
        summary: "Three-tier responsive knowledge and Markdown notes workspace with live TOC and checklist editing.",
        module_path: "norel_ui::KnowledgePattern",
        props: props_list![
            "new" : "fn(&mut Window, &mut Context<Self>)" = "constructor" => "Sample notes only with demo-data";
            "with_model" : "fn(KnowledgeModel, ...)" = "constructor" => "Custom KnowledgeModel";
            "set_model" : "fn(KnowledgeModel, ...)" = "method" => "Refresh document, query and editor";
            "on_select" : "Fn(u64, &mut Window, &mut App)" = "None" => "Document select";
            "on_change" : "Fn(&KnowledgeDoc, &mut Window, &mut App)" = "None" => "Document edit";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "full keyboard via child controls",
        a11y_role: "Group",
        recommended_compositions: &["nav-rail", "smooth-scroll", "tabs", "callout"],
        studio_page_slug: "knowledge",
        example_rust: "cx.new(|cx| {\n    let model = KnowledgeModel::from_docs(vec![]);\n    KnowledgePattern::with_model(model, window, cx)\n})",
    },
];
