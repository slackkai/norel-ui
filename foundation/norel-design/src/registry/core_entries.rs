//! Registry entries for Controls (8) and Inputs (6) — 14 entries total.

use super::{ComponentEntry, RegistryCategory as C};

pub(super) const CONTROLS_INPUTS: &[ComponentEntry] = &[
    ComponentEntry {
        id: "button",
        name: "NorelButton",
        category: C::Controls,
        summary: "Adaptive action button morphing across all ButtonStyle paradigms with tactile feedback and stable labels.",
        module_path: "norel_ui::NorelButton",
        props: props_list![
            "label" : "SharedString" = "None" => "Visible button text";
            "variant" : "NorelButtonVariant" = "Secondary" => "Semantic emphasis variant";
            "size" : "NorelButtonSize" = "Auto" => "Height scale or preset density";
            "icon" : "IconName" = "None" => "Optional leading icon";
            "disabled" : "bool" = "false" => "Disables activation";
            "on_click" : "Fn(&ClickEvent, &mut Window, &mut App)" = "None" => "Click handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab focus; Enter/Space activate",
        a11y_role: "Button",
        recommended_compositions: &["tooltip", "dropdown-menu", "toolbar"],
        studio_page_slug: "controls",
        example_rust: "NorelButton::new(\"save-btn\")\n    .label(\"Save changes\")\n    .primary()\n    .on_click(|_, _, _| {})",
    },
    ComponentEntry {
        id: "switch",
        name: "NorelSwitch",
        category: C::Controls,
        summary: "Interactive toggle switch built on headless Switch with interruptible spring thumb physics.",
        module_path: "norel_ui::NorelSwitch",
        props: props_list![
            "checked" : "bool" = "false" => "Controlled checked state";
            "label" : "SharedString" = "None" => "Label rendered beside track";
            "disabled" : "bool" = "false" => "Disables interaction";
            "switch_style" : "SwitchStyle" = "Preset" => "Overrides SwitchStyle";
            "elastic" : "bool" = "Preset" => "Enables elastic thumb stretch";
            "on_change" : "Fn(bool, &ClickEvent, &mut Window, &mut App)" = "None" => "Toggle handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Enter/Space toggle",
        a11y_role: "Switch",
        recommended_compositions: &["field", "list-row"],
        studio_page_slug: "controls",
        example_rust: "NorelSwitch::new(\"autosave\")\n    .label(\"Auto-save drafts\")\n    .checked(true)\n    .on_change(|_next, _, _, _| {})",
    },
    ComponentEntry {
        id: "checkbox",
        name: "NorelCheckbox",
        category: C::Controls,
        summary: "Adaptive checkbox supporting checked, unchecked, and indeterminate states with spring transitions.",
        module_path: "norel_ui::NorelCheckbox",
        props: props_list![
            "checked" : "bool" = "false" => "Controlled checked state";
            "indeterminate" : "bool" = "false" => "Renders mixed minus glyph";
            "label" : "SharedString" = "None" => "Primary label beside box";
            "description" : "SharedString" = "None" => "Muted copy below label";
            "disabled" : "bool" = "false" => "Disables interaction";
            "on_change" : "Fn(bool, &ClickEvent, &mut Window, &mut App)" = "None" => "Toggle handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Enter/Space toggle",
        a11y_role: "CheckBox",
        recommended_compositions: &["field", "list-row"],
        studio_page_slug: "controls",
        example_rust: "NorelCheckbox::new(\"accept-terms\")\n    .label(\"Accept terms\")\n    .checked(true)\n    .on_change(|_next, _, _, _| {})",
    },
    ComponentEntry {
        id: "radio-group",
        name: "NorelRadioGroup",
        category: C::Controls,
        summary: "Single-selection radio group supporting vertical and wrapping horizontal layouts with roving focus.",
        module_path: "norel_ui::NorelRadioGroup",
        props: props_list![
            "options" : "Vec<NorelRadioOption>" = "required" => "Selectable radio options";
            "selected" : "SharedString" = "required" => "Active option value";
            "layout" : "RadioLayout" = "Vertical" => "Vertical or Horizontal layout";
            "disabled" : "bool" = "false" => "Disables all options";
            "on_change" : "Fn(&SharedString, &mut Window, &mut App)" = "None" => "Selection handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab into group; Arrows/Home/End select",
        a11y_role: "RadioGroup/RadioButton",
        recommended_compositions: &["field"],
        studio_page_slug: "controls",
        example_rust: "NorelRadioGroup::new(\n    \"density\",\n    vec![\n        NorelRadioOption::new(\"compact\", \"Compact\"),\n        NorelRadioOption::new(\"standard\", \"Standard\"),\n    ],\n    \"standard\",\n)",
    },
    ComponentEntry {
        id: "segmented-control",
        name: "NorelSegmentedControl",
        category: C::Controls,
        summary: "Multi-option segmented selector with spring-gliding active indicator morphing across CardStyle paradigms.",
        module_path: "norel_ui::NorelSegmentedControl",
        props: props_list![
            "items" : "Vec<NorelSegmentItem>" = "required" => "Selectable segment items";
            "selected" : "SharedString" = "required" => "Active segment value";
            "size" : "NorelSegmentSize" = "Auto" => "XSmall..Large or density Auto";
            "full_width" : "bool" = "true" => "Divides width evenly";
            "disabled" : "bool" = "false" => "Disables all segments";
            "on_change" : "Fn(&SharedString, &mut Window, &mut App)" = "None" => "Selection handler";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Left/Right/Home/End select",
        a11y_role: "RadioGroup/RadioButton",
        recommended_compositions: &["toolbar", "tabs"],
        studio_page_slug: "controls",
        example_rust: "NorelSegmentedControl::new(\n    \"view-mode\",\n    vec![\n        NorelSegmentItem::new(\"grid\", \"Grid\"),\n        NorelSegmentItem::new(\"list\", \"List\"),\n    ],\n    \"grid\",\n)",
    },
    ComponentEntry {
        id: "badge",
        name: "NorelBadge",
        category: C::Controls,
        summary: "Non-interactive status pill and semantic tag adapting borders, radii, and dots to the active preset.",
        module_path: "norel_ui::NorelBadge",
        props: props_list![
            "label" : "SharedString" = "required" => "Badge text label";
            "variant" : "NorelBadgeVariant" = "Neutral" => "Semantic status variant";
            "size" : "NorelBadgeSize" = "Medium" => "Small (18px) or Medium (22px)";
            "dot" : "bool" = "false" => "Shows leading semantic dot";
            "icon" : "IconName" = "None" => "Optional leading icon";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["list-row", "nav-rail"],
        studio_page_slug: "controls",
        example_rust: "NorelBadge::new(\"Healthy\")\n    .success()\n    .dot(true)",
    },
    ComponentEntry {
        id: "chip",
        name: "NorelChip",
        category: C::Controls,
        summary: "Interactive selectable or removable filter chip backed by NorelFeedbackLayer.",
        module_path: "norel_ui::NorelChip",
        props: props_list![
            "label" : "SharedString" = "required" => "Chip display label";
            "selected" : "bool" = "false" => "Marks chip as toggled";
            "variant" : "NorelBadgeVariant" = "Neutral" => "Semantic color variant";
            "icon" : "IconName" = "None" => "Optional leading icon";
            "on_click" : "Fn(&ClickEvent, &mut Window, &mut App)" = "None" => "Toggle callback";
            "on_remove" : "Fn(&ClickEvent, &mut Window, &mut App)" = "None" => "Remove callback";
        ],
        supports_scope: true,
        respects_reduce_motion: true,
        keyboard_nav: "Tab; Enter/Space toggle; Backspace/Delete remove",
        a11y_role: "Button",
        recommended_compositions: &["combobox", "toolbar"],
        studio_page_slug: "controls",
        example_rust: "NorelChip::new(\"filter-rust\", \"Rust\")\n    .selected(true)\n    .on_click(|_, _, _| {})",
    },
    ComponentEntry {
        id: "kbd",
        name: "NorelKbd",
        category: C::Controls,
        summary: "Platform- and preset-aware keycap shortcut badge formatting KeyChord tokens for macOS or Windows/Linux.",
        module_path: "norel_ui::NorelKbd",
        props: props_list![
            "chord" : "KeyChord" = "constructor" => "Formats a logical KeyChord";
            "label" : "SharedString" = "constructor" => "Literal keycap label";
            "platform" : "PlatformKind" = "Active" => "Overrides display platform";
            "compact" : "bool" = "false" => "Tighter sizing for menus";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "none",
        a11y_role: "none",
        recommended_compositions: &["dropdown-menu", "command-palette", "tooltip"],
        studio_page_slug: "controls",
        example_rust: "NorelKbd::chord(KeyChord::primary('k'))\n    .compact(true)",
    },
    ComponentEntry {
        id: "field",
        name: "NorelField",
        category: C::Inputs,
        summary: "Structured form field pairing a label, required indicator, embedded control, and helper or error copy.",
        module_path: "norel_ui::NorelField",
        props: props_list![
            "label" : "SharedString" = "required" => "Field caption above control";
            "control" : "impl IntoElement" = "required" => "Embedded input element";
            "required" : "bool" = "false" => "Shows semantic danger marker";
            "helper" : "SharedString" = "None" => "Muted guidance below control";
            "error" : "SharedString" = "None" => "Validation error copy";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "delegates to child control",
        a11y_role: "Group",
        recommended_compositions: &["input-frame", "select", "switch"],
        studio_page_slug: "controls",
        example_rust: "NorelField::new(\"Autosave\", NorelSwitch::new(\"sw\").checked(true))\n    .required(true)\n    .helper(\"Saves drafts automatically\")",
    },
    ComponentEntry {
        id: "input-frame",
        name: "NorelInputFrame",
        category: C::Inputs,
        summary: "Single-line text input frame morphing across InputStyle paradigms while preserving full IME and editing.",
        module_path: "norel_ui::NorelInputFrame",
        props: props_list![
            "state" : "&Entity<InputState>" = "required" => "Upstream input state";
            "size" : "Size" = "Density" => "Explicit control height";
            "cleanable" : "bool" = "false" => "Shows clear button";
            "disabled" : "bool" = "false" => "Disables editing";
            "readonly" : "bool" = "false" => "Read-only selectable mode";
            "input_style" : "InputStyle" = "Preset" => "Overrides InputStyle";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab; text editing & IME",
        a11y_role: "TextInput",
        recommended_compositions: &["field", "toolbar"],
        studio_page_slug: "controls",
        example_rust: "NorelInputFrame::new(input_state)\n    .cleanable(true)",
    },
    ComponentEntry {
        id: "textarea-frame",
        name: "NorelTextareaFrame",
        category: C::Inputs,
        summary: "Multi-line text editor frame preserving upstream IME and selection across all InputStyle paradigms.",
        module_path: "norel_ui::NorelTextareaFrame",
        props: props_list![
            "state" : "&Entity<TextareaState>" = "required" => "Upstream textarea state";
            "height" : "Pixels" = "px(96.0)" => "Editor viewport height";
            "size" : "Size" = "Density" => "Explicit control sizing";
            "disabled" : "bool" = "false" => "Disables editing";
            "readonly" : "bool" = "false" => "Read-only selectable mode";
            "input_style" : "InputStyle" = "Preset" => "Overrides InputStyle";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab; multiline editing",
        a11y_role: "MultilineTextInput",
        recommended_compositions: &["field"],
        studio_page_slug: "controls",
        example_rust: "NorelTextareaFrame::new(textarea_state)\n    .height(px(120.0))",
    },
    ComponentEntry {
        id: "stepper",
        name: "NorelStepper",
        category: C::Inputs,
        summary: "Width-stable numeric stepper combining decrement/increment buttons with NorelStableSlot readouts.",
        module_path: "norel_ui::NorelStepper",
        props: props_list![
            "value" : "f64" = "required" => "Current numeric value";
            "min" : "f64" = "-inf" => "Inclusive lower bound";
            "max" : "f64" = "+inf" => "Inclusive upper bound";
            "step" : "f64" = "1.0" => "Step increment delta";
            "suffix" : "SharedString" = "None" => "Unit suffix on readout";
            "on_change" : "Fn(f64, &mut Window, &mut App)" = "None" => "Value change handler";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab; Up/Down step; PageUp/PageDown x10; Home/End",
        a11y_role: "SpinButton",
        recommended_compositions: &["field"],
        studio_page_slug: "controls",
        example_rust: "NorelStepper::new(\"font-size\", 14.0)\n    .min(10.0)\n    .max(24.0)\n    .step(1.0)\n    .suffix(\" px\")",
    },
    ComponentEntry {
        id: "select",
        name: "NorelSelect",
        category: C::Inputs,
        summary: "Single-select dropdown wrapping upstream Select inside an adaptive InputStyle trigger frame.",
        module_path: "norel_ui::NorelSelect",
        props: props_list![
            "state" : "&Entity<SelectState<D>>" = "required" => "Upstream select state";
            "placeholder" : "SharedString" = "None" => "Unselected placeholder";
            "cleanable" : "bool" = "false" => "Shows clear button";
            "disabled" : "bool" = "false" => "Disables picker trigger";
            "title_prefix" : "SharedString" = "None" => "Prefix before selected label";
            "input_style" : "InputStyle" = "Preset" => "Overrides InputStyle";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab; Enter/Space/Down open; Up/Down; Enter select; Escape",
        a11y_role: "ComboBox",
        recommended_compositions: &["field", "toolbar"],
        studio_page_slug: "controls",
        example_rust: "NorelSelect::new(select_state)\n    .placeholder(\"Choose language...\")\n    .cleanable(true)",
    },
    ComponentEntry {
        id: "combobox",
        name: "NorelCombobox",
        category: C::Inputs,
        summary: "Searchable single- or multi-select combobox wrapping upstream Combobox with preset trigger framing.",
        module_path: "norel_ui::NorelCombobox",
        props: props_list![
            "state" : "&Entity<ComboboxState<D>>" = "required" => "Upstream combobox state";
            "placeholder" : "SharedString" = "None" => "Trigger placeholder text";
            "search_placeholder" : "SharedString" = "None" => "Filter input placeholder";
            "highlight_matches" : "bool" = "false" => "Highlights filter hits";
            "cleanable" : "bool" = "false" => "Shows clear button";
            "disabled" : "bool" = "false" => "Disables interaction";
        ],
        supports_scope: true,
        respects_reduce_motion: false,
        keyboard_nav: "Tab; type to filter; Up/Down; Enter; Escape",
        a11y_role: "ComboBox",
        recommended_compositions: &["field", "chip"],
        studio_page_slug: "controls",
        example_rust: "NorelCombobox::new(combobox_state)\n    .placeholder(\"Filter tags...\")\n    .highlight_matches(true)",
    },
];
