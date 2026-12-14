//! Desktop components, workspaces, documents and canvas views.
//! The stable category sort in [`super::ComponentRegistry::builtin`] places each after its
//! category's pre-existing entries.

use super::{ComponentEntry, RegistryCategory as C};

pub(super) const DESKTOP_HEAVY: &[ComponentEntry] = &[
    ComponentEntry {
        id: "rating",
        name: "NorelRating",
        category: C::Controls,
        summary: "Keyboard-adjustable star rating slider tinted per design language with SVG stars and zero paint_path.",
        module_path: "norel_ui::NorelRating",
        props: props_list![
            "value" : "usize" = "0" => "Current rating, clamped to max";
            "max" : "usize" = "5" => "Number of stars";
            "label" : "SharedString" = "None" => "Visible caption and accessible name";
            "disabled" : "bool" = "false" => "Disables pointer and keyboard input";
            "size" : "Size" = "Medium" => "Star glyph scale";
            "on_change" : "Fn(usize, &mut Window, &mut App)" = "None" => "Value change handler";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Left/Right/Up/Down, Home/End, 0-9",
        a11y_role: "Slider",
        recommended_compositions: &["field", "badge"],
        studio_page_slug: "controls",
        example_rust: "NorelRating::new(\"quality\")\n    .label(\"Rate this build\")\n    .value(4)\n    .on_change(|_value, _, _| {})",
    },
    ComponentEntry {
        id: "calendar-frame",
        name: "NorelCalendarFrame",
        category: C::Inputs,
        summary: "Eight-language card around the upstream Calendar day grid with optional title and mono selection footer.",
        module_path: "norel_ui::NorelCalendarFrame",
        props: props_list![
            "state" : "Entity<CalendarState>" = "required" => "Upstream calendar state";
            "number_of_months" : "usize" = "1" => "Months shown side by side";
            "title" : "SharedString" = "None" => "Header title row";
            "show_selection" : "bool" = "true" => "Mono selected-date footer";
            "size" : "Size" = "Medium" => "Day cell scale";
            "scope" : "NorelScope" = "Inherited" => "Local scope override";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Arrow keys move day, Enter selects",
        a11y_role: "Grid",
        recommended_compositions: &["date-picker", "surface"],
        studio_page_slug: "controls",
        example_rust: "NorelCalendarFrame::new(&calendar)\n    .title(\"Release window\")\n    .number_of_months(1)",
    },
    ComponentEntry {
        id: "date-picker",
        name: "NorelDatePicker",
        category: C::Inputs,
        summary: "Date picker field painted through the shared picker frame so all six InputStyle paradigms apply.",
        module_path: "norel_ui::NorelDatePicker",
        props: props_list![
            "state" : "Entity<DatePickerState>" = "required" => "Upstream date picker state";
            "placeholder" : "SharedString" = "None" => "Empty-state text";
            "cleanable" : "bool" = "false" => "Shows a clear affordance";
            "number_of_months" : "usize" = "1" => "Months in the popup calendar";
            "disabled" : "bool" = "false" => "Disables the field";
            "input_style" : "InputStyle" = "Preset" => "Overrides preset InputStyle";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Enter/Space open, Escape close, Delete clear",
        a11y_role: "ComboBox",
        recommended_compositions: &["calendar-frame", "time-field", "field"],
        studio_page_slug: "controls",
        example_rust: "NorelDatePicker::new(&date)\n    .placeholder(\"Pick a date\")\n    .cleanable(true)",
    },
    ComponentEntry {
        id: "time-field",
        name: "NorelTimeField",
        category: C::Inputs,
        summary: "Segmented time entry field in the shared picker frame with a danger border when marked invalid.",
        module_path: "norel_ui::NorelTimeField",
        props: props_list![
            "state" : "Entity<TimeFieldState>" = "required" => "Upstream time field state";
            "invalid" : "bool" = "false" => "Danger border colour";
            "size" : "Size" = "Density" => "Explicit control height";
            "disabled" : "bool" = "false" => "Disables the field";
            "input_style" : "InputStyle" = "Preset" => "Overrides preset InputStyle";
            "scope" : "NorelScope" = "Inherited" => "Local scope override";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Left/Right segment, Up/Down adjust, digits type",
        a11y_role: "SpinButton",
        recommended_compositions: &["date-picker", "field"],
        studio_page_slug: "controls",
        example_rust: "NorelTimeField::new(&time)\n    .invalid(false)",
    },
    ComponentEntry {
        id: "color-picker",
        name: "NorelColorPicker",
        category: C::Inputs,
        summary: "Swatch color picker with mono hex readout and optional WCAG contrast pill against the active surface.",
        module_path: "norel_ui::NorelColorPicker",
        props: props_list![
            "state" : "Entity<ColorPickerState>" = "required" => "Upstream color picker state";
            "label" : "SharedString" = "None" => "Visible label and accessible name";
            "featured_colors" : "Vec<Hsla>" = "Upstream" => "Curated swatch row";
            "show_hex" : "bool" = "true" => "Mono hex readout";
            "contrast_pill" : "bool" = "false" => "WCAG grade vs surface";
            "disabled" : "bool" = "false" => "Disables picker trigger";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Enter/Space open, arrows move swatch, Escape close",
        a11y_role: "ComboBox",
        recommended_compositions: &["badge", "field"],
        studio_page_slug: "controls",
        example_rust: "NorelColorPicker::new(&color)\n    .label(\"Accent\")\n    .contrast_pill(true)",
    },
    ComponentEntry {
        id: "pagination",
        name: "NorelPagination",
        category: C::Navigation,
        summary: "Page navigation row of NorelButton cells whose current page follows the preset ButtonStyle.",
        module_path: "norel_ui::NorelPagination",
        props: props_list![
            "current_page" : "usize" = "1" => "1-based current page, clamped";
            "total_pages" : "usize" = "1" => "Total page count";
            "visible_pages" : "usize" = "5" => "Page cells before ellipsis";
            "compact" : "bool" = "false" => "Prev/next with mono counter";
            "aria_label" : "SharedString" = "\"Pagination\"" => "Navigation landmark name";
            "on_change" : "Fn(usize, &mut Window, &mut App)" = "None" => "Page request handler";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab between pages, Enter/Space activate",
        a11y_role: "Navigation",
        recommended_compositions: &["table-frame", "button"],
        studio_page_slug: "lists",
        example_rust: "NorelPagination::new(\"pages\")\n    .current_page(3)\n    .total_pages(12)\n    .on_change(|_page, _, _| {})",
    },
    ComponentEntry {
        id: "diff-frame",
        name: "NorelDiffFrame",
        category: C::DataDisplay,
        summary: "Card-framed code diff with mono path, +/- badges, and a Split/Unified segmented switch; syntect-free.",
        module_path: "norel_ui::NorelDiffFrame",
        props: props_list![
            "state" : "Entity<DiffState>" = "required" => "Upstream diff state";
            "title" : "SharedString" = "Auto" => "File path or file count";
            "mode_switch" : "bool" = "true" => "Split/Unified segmented control";
            "line_numbers" : "bool" = "true" => "Gutter line numbers";
            "change_bars" : "bool" = "false" => "Bars instead of +/- signs";
            "body_height" : "Pixels" = "360px" => "Scrollable body height";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab into diff, arrows scroll, Ctrl+C copy",
        a11y_role: "Document",
        recommended_compositions: &["segmented-control", "badge", "surface"],
        studio_page_slug: "lists",
        example_rust: "NorelDiffFrame::new(&diff)\n    .title(\"src/lib.rs\")\n    .body_height(px(320.0))",
    },
    ComponentEntry {
        id: "accordion",
        name: "NorelAccordion",
        category: C::DataDisplay,
        summary: "Card-framed disclosure list with per-language dividers, unclipped headers, and no rounded item fills.",
        module_path: "norel_ui::NorelAccordion",
        props: props_list![
            "item" : "NorelAccordionItem" = "empty" => "Appends a titled section";
            "multiple" : "bool" = "false" => "Allows several open sections";
            "disabled" : "bool" = "false" => "Disables all sections";
            "on_toggle" : "Fn(&[usize], &mut Window, &mut App)" = "None" => "Open-set change handler";
            "scope" : "NorelScope" = "Inherited" => "Local scope override";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab to header, Enter/Space toggle",
        a11y_role: "Button",
        recommended_compositions: &["surface", "expand"],
        studio_page_slug: "lists",
        example_rust: "NorelAccordion::new(\"faq\")\n    .item(NorelAccordionItem::new(\"What is Norel?\").open(true).child(\"A design system.\"))\n    .item(NorelAccordionItem::new(\"Is it fast?\").child(\"0% idle CPU.\"))",
    },
    ComponentEntry {
        id: "hover-card",
        name: "NorelHoverCard",
        category: C::Overlays,
        summary: "Delayed hover preview card sharing NorelPopover chrome, with shadows and hard offsets left unclipped.",
        module_path: "norel_ui::NorelHoverCard",
        props: props_list![
            "trigger" : "impl IntoElement" = "required" => "Hovered anchor element";
            "content" : "Fn(&mut HoverCardState, &mut Window, &mut Context) -> E" = "required" => "Card body builder";
            "anchor" : "Anchor" = "TopCenter" => "Placement relative to trigger";
            "open_delay" : "Duration" = "600ms" => "Hover time before opening";
            "close_delay" : "Duration" = "300ms" => "Grace time before closing";
            "scope" : "NorelScope" = "Inherited" => "Local scope override";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none (pointer hover; supplementary content only)",
        a11y_role: "Dialog",
        recommended_compositions: &["popover", "tooltip"],
        studio_page_slug: "overlays",
        example_rust: "NorelHoverCard::new(\"user-card\")\n    .trigger(NorelButton::new(\"user\").label(\"@kai\").ghost())\n    .content(|_, _, _| \"Lead maintainer\")",
    },
    ComponentEntry {
        id: "dock-skin",
        name: "NorelDockSkin",
        category: C::MotionLayout,
        summary: "Eight-language DockArea renderer with square groups, roving tab strip, and a rounded NorelDockFrame card.",
        module_path: "norel_ui::NorelDockSkin",
        props: props_list![
            "dock_area" : "fn(id, version, scope, &mut Window, &mut App)" = "method" => "Skinned DockArea plus handle";
            "area" : "Entity<DockArea>" = "required" => "Dock area hosted by NorelDockFrame";
            "title" : "SharedString" = "None" => "Frame header title";
            "toolbar" : "impl IntoElement" = "None" => "Trailing header slot";
            "dock_toggles" : "bool" = "true" => "Left/bottom/right dock toggles";
            "body_height" : "Pixels" = "420px" => "Dock body height";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Left/Right/Home/End switch tabs, drag tabs to dock",
        a11y_role: "TabList",
        recommended_compositions: &["split-layout", "inset-frame", "diff-frame"],
        studio_page_slug: "layout",
        example_rust: "NorelDockFrame::new(&area)\n    .title(\"Workspace\")\n    .body_height(px(420.0))",
    },
    ComponentEntry {
        id: "workspace",
        name: "NorelWorkspace",
        category: C::MotionLayout,
        summary: "Preserve live panel instances across native windows, dock tabs, and JSON layout restores.",
        module_path: "norel_ui::NorelWorkspace",
        props: props_list![
            "area" : "Entity<DockArea>" = "required" => "Seed with uniquely named panels before attaching";
            "snapshot" : "WorkspaceSnapshot" = "method" => "Serialize the layout without host content";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Dock tab navigation, host-defined commands for detach and restore",
        a11y_role: "Group",
        recommended_compositions: &["dock-skin", "panel", "command-palette"],
        studio_page_slug: "workspace",
        example_rust: "NorelWorkspace::attach(area, window, cx)",
    },
    ComponentEntry {
        id: "panel",
        name: "NorelPanel",
        category: C::MotionLayout,
        summary: "Mount a host view in a dock tab with a stable layout key and an independent title.",
        module_path: "norel_ui::NorelPanel",
        props: props_list![
            "key" : "String" = "required" => "Stable identifier within one workspace";
            "title" : "SharedString" = "required" => "Tab and detached window title";
            "render" : "Fn" = "required" => "Return an element or a retained entity";
            "closable" : "bool" = "true" => "Expose close when enabled by the dock";
            "padded" : "bool" = "true" => "Use the dock's inner padding";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Use the tab strip and the supplied view's focus handle",
        a11y_role: "TabPanel",
        recommended_compositions: &["workspace", "dock-skin"],
        studio_page_slug: "workspace",
        example_rust: "NorelPanel::new(\"preview\", \"Preview\", cx, |_, _| \"Ready\").mount(cx)",
    },
    ComponentEntry {
        id: "markdown",
        name: "NorelMarkdown",
        category: C::DataDisplay,
        summary: "Native Markdown with selectable text, task markers, tables, code copy and streaming state.",
        module_path: "norel_ui::NorelMarkdown",
        props: props_list![
            "new" : "id, text" = "constructor" => "Inline content with stable ID";
            "from_state" : "Entity<MarkdownState>" = "constructor" => "Retain for incremental updates";
            "scrollable" : "bool" = "false" => "Virtualize inside a bounded container";
            "on_task_toggle" : "Fn" = "None" => "Return the source byte range to the host";
            "on_link" : "Fn" = "None" => "Opt into host-controlled navigation";
            "image_source" : "Fn" = "None" => "Resolve images in the host";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Select text, Ctrl/Cmd+C copies the selection",
        a11y_role: "Document",
        recommended_compositions: &["panel", "chat-agent-pattern", "textarea-frame"],
        studio_page_slug: "markdown",
        example_rust: "NorelMarkdown::new(\"intro\", \"**Ready**\")",
    },
    ComponentEntry {
        id: "canvas",
        name: "NorelCanvas",
        category: C::MotionLayout,
        summary: "Pan and zoom a world in a clipped viewport, with local pointer events and a density-aware dot grid.",
        module_path: "norel_ui::NorelCanvas",
        props: props_list![
            "viewport" : "CanvasViewport" = "required" => "Retained by the host";
            "grid" : "f32" = "24" => "World spacing, zero hides the grid";
            "place" : "CanvasPoint, element" = "method" => "Position a view at a world anchor";
            "decoration" : "element" = "method" => "Passive layer allowing background pan and zoom";
            "on_input" : "Fn" = "None" => "Feed gestures into the viewport or customize them";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Host-defined viewport commands",
        a11y_role: "Group",
        recommended_compositions: &["node-editor", "panel"],
        studio_page_slug: "graph",
        example_rust: "NorelCanvas::new(\"surface\", &self.viewport)\n    .grid(24.0)\n    .on_input(cx.listener(|host, event: &CanvasInput, _, cx| {\n        if host.viewport.handle(*event) {\n            cx.notify();\n        }\n    }))",
    },
    ComponentEntry {
        id: "node-editor",
        name: "NorelNodeEditor",
        category: C::MotionLayout,
        summary: "Editable directed graphs with named ports, curved links, custom node slots, undo, redo and JSON import.",
        module_path: "norel_ui::NorelNodeEditor",
        props: props_list![
            "document" : "GraphDocument" = "required" => "Validated nodes and links";
            "snap_to_grid" : "f32" = "0" => "Optional world-space step";
            "read_only" : "bool" = "false" => "Disable edits while retaining navigation";
            "node_body" : "height, Fn" = "None" => "Custom slot below each node";
            "edit" : "GraphEdit" = "method" => "Apply one undoable edit";
            "insert_near_center" : "GraphNode" = "method" => "Place, select and reveal a new node";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Brackets select, arrows move, Enter activates, Delete removes, F fits, +/- zooms, Esc cancels/clears, Ctrl/Cmd+Z/Shift+Z undoes/redoes",
        a11y_role: "Group",
        recommended_compositions: &["canvas", "workspace", "toolbar"],
        studio_page_slug: "graph",
        example_rust: "cx.new(|cx| NorelNodeEditor::new(graph, cx).snap_to_grid(16.0))",
    },
    ComponentEntry {
        id: "code-editor",
        name: "NorelCodeEditor",
        category: C::Inputs,
        summary: "Native code editor with incremental highlighting, folding, zoom, find/replace, line commands and host saves.",
        module_path: "norel_ui::NorelCodeEditor",
        props: props_list![
            "source" : "SharedString" = "required" => "Initial source text";
            "language" : "CodeLanguage" = "required" => "Syntax, folding and indentation defaults";
            "framed" : "bool" = "true" => "Outer border frame; disable inside tabs or docks";
            "status_bar" : "bool" = "true" => "Show caret, wrap, zoom and modified state";
            "set_zoom_percent" : "u16" = "100" => "Text zoom 75..=200% preserving top row";
            "edit_lines" : "LineCommand" = "method" => "Comment, duplicate, delete or move lines in one undo step";
        ],
        supports_scope: false,
        respects_reduce_motion: true,
        keyboard_nav: "Tab indents, Ctrl/Cmd+F/H finds/replaces, Ctrl/Cmd+Shift+[/] folds/unfolds, Ctrl/Cmd+=/-/0 zooms, Ctrl/Cmd+/ comments, Ctrl/Cmd+S requests save",
        a11y_role: "TextInput",
        recommended_compositions: &["workspace", "panel", "toolbar"],
        studio_page_slug: "editor",
        example_rust: "cx.new(|cx| NorelCodeEditor::new(source, CodeLanguage::Rust, window, cx))",
    },
];
