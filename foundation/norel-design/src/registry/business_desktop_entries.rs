//! Business workflow, form binding, async resource, and desktop lifecycle registry entries (11).

use super::{ComponentEntry, RegistryCategory as C};

pub(super) const BUSINESS_DESKTOP: &[ComponentEntry] = &[
    ComponentEntry {
        id: "dirty-bar",
        name: "NorelDirtyBar",
        category: C::Controls,
        summary: "Expandable bottom form bar displaying unsaved, saving, or error state with Undo, Redo, Revert, and Save/Retry.",
        module_path: "norel_ui::NorelDirtyBar",
        props: props_list![
            "from_form" : "fn(id, &Entity<FormState<T>>, on_save, &App)" = "constructor" => "Auto-wires dirty, undo/redo, revert, and errors";
            "saving" : "bool" = "false" => "Disables actions and displays saving state";
            "can_undo" : "bool" = "false" => "Enables Undo button";
            "can_redo" : "bool" = "false" => "Enables Redo button";
            "with_locale" : "&NorelLocaleStrings" = "English" => "Applies localized labels";
            "error_message" : "Option<SharedString>" = "None" => "Displays inline error and Retry Save";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Tab through Undo, Redo, Revert, and Save actions",
        a11y_role: "Status",
        recommended_compositions: &["form-state", "master-detail", "button"],
        studio_page_slug: "",
        example_rust: "NorelDirtyBar::new(\"form-bar\", true)\n    .can_undo(true)\n    .can_redo(false)\n    .on_save(|_, _, _| {})",
    },
    ComponentEntry {
        id: "form-state",
        name: "FormState",
        category: C::Inputs,
        summary: "Type-safe GPUI form entity binding controls to DraftController with sync/async validation and IME preservation.",
        module_path: "norel_ui::FormState",
        props: props_list![
            "with_form_validate" : "fn(self)" = "optional" => "Wires FormValidate::validate";
            "with_validation_mode" : "ValidationMode" = "OnBlurThenChange" => "OnChange, OnBlur, OnBlurThenChange, OnSubmit";
            "bind_text" : "fn(key, get, set, window, cx)" = "method" => "Two-way InputState binding";
            "bind_number" : "fn(key, get, set, window, cx)" = "method" => "Typed numeric binding preserving invalid text";
            "bind_select" : "fn(key, opts, get, set, window, cx)" = "method" => "Two-way SelectState binding";
            "validate_field_async" : "fn(field, debounce, window, cx, check)" = "method" => "Debounced latest-wins async validation";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Tab between bound fields; Enter triggers SubmitRequested",
        a11y_role: "Form",
        recommended_compositions: &["dirty-bar", "record-coordinator", "field"],
        studio_page_slug: "",
        example_rust: "FormCore::new(String::new())\n    .with_validation_mode(ValidationMode::OnChange)",
    },
    ComponentEntry {
        id: "file-drop-zone",
        name: "NorelFileDropZone",
        category: C::Inputs,
        summary: "Token-driven external file drag-and-drop container with extension filtering and zero-layout-shift drag ring.",
        module_path: "norel_ui::NorelFileDropZone",
        props: props_list![
            "extensions" : "IntoIterator<String>" = "all" => "Case-insensitive file extension allowlist";
            "allow_directories" : "bool" = "false" => "Accepts dropped folders";
            "disabled" : "bool" = "false" => "Disables drop acceptance";
            "on_drop_paths" : "Fn(&[PathBuf], &mut Window, &mut App)" = "None" => "Accepted dropped paths callback";
            "on_reject_paths" : "Fn(&[PathBuf], &mut Window, &mut App)" = "None" => "Rejected paths callback";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Pair with NorelFileDialog button for keyboard file selection",
        a11y_role: "Group",
        recommended_compositions: &["surface", "button", "toast"],
        studio_page_slug: "",
        example_rust: "NorelFileDropZone::new(\"drop-src\")\n    .extensions([\"rs\", \"toml\"])\n    .on_drop_paths(|_paths, _, _| {})\n    .child(\"Drop source files\")",
    },
    ComponentEntry {
        id: "filtered-list",
        name: "FilteredListModel",
        category: C::DataDisplay,
        summary: "Stable-key searchable and sortable list model with incremental upsert/remove and cursor vs active separation.",
        module_path: "norel_ui::FilteredListModel",
        props: props_list![
            "with_active_key" : "Option<K>" = "None" => "Initial selected record key";
            "with_sort" : "Fn(&T, &T) -> Ordering" = "None" => "Optional deterministic row comparator";
            "set_query" : "fn(&str)" = "method" => "Filters visible rows preserving active key";
            "upsert_item" : "fn(T, Option<K>)" = "method" => "In-place single-record update without full clone";
            "remove_key" : "fn(&K, Option<K>)" = "method" => "In-place record removal";
            "visible_neighbor_after_delete" : "fn(&K)" = "method" => "Selects nearest surviving visible row";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Up/Down move cursor; Enter confirms selection",
        a11y_role: "ListBox",
        recommended_compositions: &["list-row", "master-detail", "record-coordinator"],
        studio_page_slug: "",
        example_rust: "FilteredListModel::new(vec![1_u64, 2], |id| *id, |_, _| true)\n    .with_active_key(Some(1))",
    },
    ComponentEntry {
        id: "master-detail",
        name: "NorelMasterDetail",
        category: C::MotionLayout,
        summary: "Responsive 8-language master-detail shell switching between split two-pane and narrow back-navigation views.",
        module_path: "norel_ui::NorelMasterDetail",
        props: props_list![
            "narrow" : "bool" = "false" => "Switches to single-pane master or detail";
            "has_selection" : "bool" = "false" => "Shows detail content or empty state";
            "master_header" : "impl IntoElement" = "None" => "Header above master list";
            "master_content" : "impl IntoElement" = "None" => "Scrollable or virtualized master list";
            "detail_content" : "impl IntoElement" = "None" => "Detail form or view";
            "detail_footer" : "impl IntoElement" = "None" => "Bottom bar (typically NorelDirtyBar)";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Tab between master list, back button, and detail form",
        a11y_role: "Group",
        recommended_compositions: &["filtered-list", "form-state", "dirty-bar"],
        studio_page_slug: "",
        example_rust: "NorelMasterDetail::new()\n    .has_selection(true)\n    .master_content(div().child(\"List\"))\n    .detail_content(div().child(\"Detail\"))",
    },
    ComponentEntry {
        id: "record-coordinator",
        name: "RecordCoordinator",
        category: C::Patterns,
        summary: "Composable CRUD workflow coordinator unifying records, guarded navigation, create/duplicate/delete, and refresh.",
        module_path: "norel_ui::RecordCoordinator",
        props: props_list![
            "with_duplicate_factory" : "FnMut(&T) -> T" = "None" => "Enables RecordNav::Duplicate";
            "request_nav_with_form" : "fn(nav, &FormState, &ListState, ...)" = "method" => "Guarded switch syncing form & list";
            "begin_save_with_form" : "fn(continue, &FormState, &ListState, ...)" = "method" => "Validates and starts async save";
            "complete_save_with_form" : "fn((ticket, snap), res, ...)" = "method" => "In-place upsert & race-safe completion";
            "delete_with_form" : "fn(&K, &FormState, &ListState, ...)" = "method" => "Deletes record & picks neighbor";
            "refresh_with_form" : "fn(Vec<T>, &FormState, &ListState, ...)" = "method" => "Preserves dirty drafts during refresh";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Coordinates with FilteredList and UnsavedDialog focus",
        a11y_role: "Group",
        recommended_compositions: &["form-state", "filtered-list", "master-detail", "dirty-bar"],
        studio_page_slug: "",
        example_rust: "RecordCoordinator::new(vec![1_u64], |id| *id, || 0_u64)",
    },
    ComponentEntry {
        id: "async-resource",
        name: "ResourceState",
        category: C::Patterns,
        summary: "Runtime-agnostic async resource entity with stale-while-revalidate, debounce, retry, cancel, and save consistency.",
        module_path: "norel_ui::ResourceState",
        props: props_list![
            "load" : "fn(&mut Context, loader)" = "method" => "Fresh load clearing previous data";
            "refresh" : "fn(&mut Context, loader)" = "method" => "Background refresh keeping previous data visible";
            "fetch_debounced" : "fn(Duration, keep_prev, cx, loader)" = "method" => "Debounced latest-wins fetch";
            "retry" : "fn(&mut Context)" = "method" => "Re-runs the most recent loader";
            "mutate" : "fn(&mut Context, f)" = "method" => "Local mutation invalidating older in-flight polls";
            "cancel" : "fn(&mut Context)" = "method" => "Cancels active task and timer";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "none (data entity)",
        a11y_role: "none",
        recommended_compositions: &["skeleton", "empty-state", "callout"],
        studio_page_slug: "",
        example_rust: "AsyncResource::<Vec<String>, String>::new()\n    .with_empty_check(Vec::is_empty)",
    },
    ComponentEntry {
        id: "paged-resource",
        name: "PagedResourceState",
        category: C::Patterns,
        summary: "Incremental cursor-paginated async list resource with reload-keeping-previous, load_more, and stale discard.",
        module_path: "norel_ui::PagedResourceState",
        props: props_list![
            "reload" : "fn(keep_previous, cx, fut)" = "method" => "Reloads from page 1";
            "load_more" : "fn(cx, load_cursor)" = "method" => "Appends next PageSlice while idle";
            "has_more" : "bool" = "getter" => "True when next_cursor is present";
            "mutate_items" : "fn(cx, f)" = "method" => "Mutates loaded items and bumps epoch";
            "cancel" : "fn(cx)" = "method" => "Cancels active page request";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "none (data entity)",
        a11y_role: "none",
        recommended_compositions: &["async-resource", "list-row", "button"],
        studio_page_slug: "",
        example_rust: "PagedResource::<String, usize, String>::new()",
    },
    ComponentEntry {
        id: "command-hub",
        name: "CommandHub",
        category: C::AppShell,
        summary: "Composable command orchestrator pairing CommandRegistry, handlers, enabled guards, conflict scan, and MRU palette.",
        module_path: "norel_ui::CommandHub",
        props: props_list![
            "register" : "fn(CommandDescriptor, handler)" = "method" => "Registers command and handler";
            "register_guarded" : "fn(desc, is_enabled, handler)" = "method" => "Dynamic enabled predicate";
            "conflicts" : "Vec<ShortcutConflict>" = "method" => "Inspects same-scope shortcut collisions";
            "execute" : "fn(&CommandId, window, cx)" = "method" => "Runs enabled command and records MRU";
            "open_palette" : "fn(placeholder, on_exec, window, cx)" = "method" => "Launches MRU-ordered NorelCommandPalette";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Binds via bind_registry_actions_checked and opens palette on Ctrl/Cmd+K",
        a11y_role: "none",
        recommended_compositions: &["command-palette", "kbd", "titlebar"],
        studio_page_slug: "",
        example_rust: "CommandHub::new()",
    },
    ComponentEntry {
        id: "window-close-guard",
        name: "install_window_close_guard",
        category: C::AppShell,
        summary: "Unified window close protection coordinating OS WM_CLOSE/Alt+F4 and NorelTitlebar close clicks without leaks.",
        module_path: "norel_ui::install_window_close_guard",
        props: props_list![
            "install_window_close_guard" : "fn(window, cx, should_close)" = "fn" => "Installs close veto callback";
            "request_window_close" : "fn(window, cx) -> bool" = "fn" => "Routes programmatic/titlebar close through guard";
            "force_close_window" : "fn(window, cx)" = "fn" => "Closes immediately bypassing guard once";
            "confirm_window_close_if_dirty" : "fn(dirty, opts, save, cancel, ...)" = "fn" => "One-call unsaved close confirmation";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Intercepts Alt+F4 / Cmd+W / Escape in confirmation modal",
        a11y_role: "Dialog",
        recommended_compositions: &["titlebar", "dialog", "record-coordinator"],
        studio_page_slug: "",
        example_rust: "install_window_close_guard(window, cx, |_, _| true)",
    },
    ComponentEntry {
        id: "window-manager",
        name: "NorelWindowRegistry",
        category: C::AppShell,
        summary: "Named multi-window launcher and registry with NorelRoot chrome, multi-monitor DisplayId recall, and theme sync.",
        module_path: "norel_ui::NorelWindowRegistry",
        props: props_list![
            "NorelWindowSpec::new" : "fn(title)" = "constructor" => "Configures secondary window chrome & size";
            "persist_window_state" : "fn(app_id)" = "optional" => "Restores bounds and DisplayId";
            "open_norel_window" : "fn(spec, cx, build_root)" = "fn" => "Opens standalone managed Norel window";
            "open_or_focus" : "fn(key, spec, cx, build_root)" = "method" => "Focuses existing named window or opens new";
            "close" : "fn(key, cx) -> bool" = "method" => "Closes named window via close guard";
        ],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav: "Activates and focuses existing window on re-open",
        a11y_role: "Window",
        recommended_compositions: &["app", "root", "window-close-guard"],
        studio_page_slug: "",
        example_rust: "NorelWindowSpec::new(\"Inspector\")\n    .window_size(px(520.0), px(640.0))",
    },
];
