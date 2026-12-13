#![forbid(unsafe_code)]

use std::collections::HashSet;

use norel_ui::gpui_kit::private::serde_json::{self, Value};
use norel_ui::norel_design::{ComponentRegistry, RegistryCategory, STUDIO_PAGE_SLUGS};

/// Registry IDs whose `ComponentEntry::example_rust` expressions are compile-checked verbatim
/// in [`snippets`] and drift-guarded against this test file's source text.
const SNIPPET_VERIFIED_IDS: &[&str] = &[
    "button",
    "switch",
    "checkbox",
    "radio-group",
    "segmented-control",
    "tabs",
    "badge",
    "chip",
    "nav-rail",
    "surface",
    "callout",
    "progress",
    "dropdown-menu",
    "smooth-scroll",
    "expand",
    "scope-box",
    "mini-workbench",
    "chat-agent-pattern",
    "file-browser-pattern",
    "knowledge-pattern",
    "settings-pattern",
    "rating",
    "calendar-frame",
    "date-picker",
    "time-field",
    "color-picker",
    "pagination",
    "diff-frame",
    "accordion",
    "hover-card",
    "dock-skin",
    "workspace",
    "panel",
    "markdown",
    "canvas",
    "node-editor",
    "code-editor",
];

#[allow(dead_code, clippy::needless_borrow)]
mod snippets {
    use norel_ui::gpui_kit::component::IconName;
    use norel_ui::gpui_kit::{
        App, AppContext as _, Entity, IntoElement, ParentElement as _, Styled as _, Window, px,
    };
    use norel_ui::norel_design::{Density, NorelScope};
    use norel_ui::upstream::{
        CalendarState, ColorPickerState, DatePickerState, DiffState, DockArea, TimeFieldState,
    };
    use norel_ui::{
        NorelAccordion, NorelAccordionItem, NorelBadge, NorelButton, NorelCalendarFrame,
        NorelCallout, NorelCheckbox, NorelChip, NorelColorPicker, NorelDatePicker, NorelDiffFrame,
        NorelDockFrame, NorelDropdownMenu, NorelExpand, NorelHoverCard, NorelMenuItem,
        NorelNavItem, NorelNavRail, NorelPagination, NorelProgress, NorelRadioGroup,
        NorelRadioOption, NorelRating, NorelScopeBox, NorelSegmentItem, NorelSegmentedControl,
        NorelSmoothScroll, NorelSurface, NorelSwitch, NorelTabItem, NorelTabs, NorelTimeField,
        ScrollbarVisibility, SettingsPattern,
    };

    fn button() -> impl IntoElement {
        NorelButton::new("save-btn")
            .label("Save changes")
            .primary()
            .on_click(|_, _, _| {})
    }

    fn switch() -> impl IntoElement {
        NorelSwitch::new("autosave")
            .label("Auto-save drafts")
            .checked(true)
            .on_change(|_next, _, _, _| {})
    }

    fn checkbox() -> impl IntoElement {
        NorelCheckbox::new("accept-terms")
            .label("Accept terms")
            .checked(true)
            .on_change(|_next, _, _, _| {})
    }

    fn radio_group() -> impl IntoElement {
        NorelRadioGroup::new(
            "density",
            vec![
                NorelRadioOption::new("compact", "Compact"),
                NorelRadioOption::new("standard", "Standard"),
            ],
            "standard",
        )
    }

    fn segmented_control() -> impl IntoElement {
        NorelSegmentedControl::new(
            "view-mode",
            vec![
                NorelSegmentItem::new("grid", "Grid"),
                NorelSegmentItem::new("list", "List"),
            ],
            "grid",
        )
    }

    fn tabs() -> impl IntoElement {
        NorelTabs::new(
            "doc-tabs",
            vec![
                NorelTabItem::new("overview", "Overview"),
                NorelTabItem::new("tokens", "Tokens"),
            ],
            "overview",
        )
    }

    fn badge() -> impl IntoElement {
        NorelBadge::new("Healthy").success().dot(true)
    }

    fn chip() -> impl IntoElement {
        NorelChip::new("filter-rust", "Rust")
            .selected(true)
            .on_click(|_, _, _| {})
    }

    fn nav_rail() -> impl IntoElement {
        NorelNavRail::new(
            "main-nav",
            vec![
                NorelNavItem::new("home", "Home", IconName::LayoutDashboard),
                NorelNavItem::new("settings", "Settings", IconName::Settings),
            ],
            "home",
        )
    }

    fn surface() -> impl IntoElement {
        NorelSurface::panel().p(px(16.0)).child("Card body")
    }

    fn callout() -> impl IntoElement {
        NorelCallout::info("tip", "Design contract ready")
            .description("All 8 presets pass WCAG contrast.")
    }

    fn progress() -> impl IntoElement {
        NorelProgress::linear(0.72)
            .label("Indexing workspace")
            .show_value(true)
    }

    fn dropdown_menu() -> impl IntoElement {
        NorelDropdownMenu::new("file-menu")
            .trigger(NorelButton::new("file-btn").label("File"))
            .item(NorelMenuItem::action("Save").shortcut("Ctrl+S"))
            .item(NorelMenuItem::separator())
            .item(NorelMenuItem::action("Delete").danger(true))
    }

    fn smooth_scroll() -> impl IntoElement {
        NorelSmoothScroll::new("feed-scroll")
            .scrollbar_visibility(ScrollbarVisibility::Auto)
            .child("Scrollable content")
    }

    fn expand() -> impl IntoElement {
        NorelExpand::new("details-expand", true)
            .child(NorelSurface::panel().p(px(12.0)).child("Details"))
    }

    fn scope_box() -> impl IntoElement {
        NorelScopeBox::new(NorelScope::new().with_density(Density::Compact))
            .p(px(12.0))
            .child_with_scope(|sc| NorelSwitch::new("s").scope(sc))
    }

    use norel_ui::{
        ChatAgentModel, ChatAgentPattern, FileBrowserModel, FileBrowserPattern, KnowledgeModel,
        KnowledgePattern, MiniWorkbench,
    };
    fn mini_workbench(window: &mut Window, cx: &mut App) -> Entity<MiniWorkbench> {
        cx.new(|cx| MiniWorkbench::with_entries(vec![], window, cx))
    }
    fn chat_agent_pattern(window: &mut Window, cx: &mut App) -> Entity<ChatAgentPattern> {
        cx.new(|cx| {
            let model = ChatAgentModel::from_threads(vec![]);
            ChatAgentPattern::with_model(model, window, cx)
        })
    }
    fn file_browser_pattern(window: &mut Window, cx: &mut App) -> Entity<FileBrowserPattern> {
        cx.new(|cx| {
            let model = FileBrowserModel::from_nodes(vec![]);
            FileBrowserPattern::with_model(model, window, cx)
        })
    }
    fn knowledge_pattern(window: &mut Window, cx: &mut App) -> Entity<KnowledgePattern> {
        cx.new(|cx| {
            let model = KnowledgeModel::from_docs(vec![]);
            KnowledgePattern::with_model(model, window, cx)
        })
    }

    fn settings_pattern(window: &mut Window, cx: &mut App) -> Entity<SettingsPattern> {
        cx.new(|cx| SettingsPattern::new(window, cx))
    }

    fn rating() -> impl IntoElement {
        NorelRating::new("quality")
            .label("Rate this build")
            .value(4)
            .on_change(|_value, _, _| {})
    }

    fn calendar_frame(calendar: &Entity<CalendarState>) -> impl IntoElement {
        NorelCalendarFrame::new(&calendar)
            .title("Release window")
            .number_of_months(1)
    }

    fn date_picker(date: &Entity<DatePickerState>) -> impl IntoElement {
        NorelDatePicker::new(&date)
            .placeholder("Pick a date")
            .cleanable(true)
    }

    fn time_field(time: &Entity<TimeFieldState>) -> impl IntoElement {
        NorelTimeField::new(&time).invalid(false)
    }

    fn color_picker(color: &Entity<ColorPickerState>) -> impl IntoElement {
        NorelColorPicker::new(&color)
            .label("Accent")
            .contrast_pill(true)
    }

    fn pagination() -> impl IntoElement {
        NorelPagination::new("pages")
            .current_page(3)
            .total_pages(12)
            .on_change(|_page, _, _| {})
    }

    fn diff_frame(diff: &Entity<DiffState>) -> impl IntoElement {
        NorelDiffFrame::new(&diff)
            .title("src/lib.rs")
            .body_height(px(320.0))
    }

    // Keep verbatim single-line chain (rustfmt adds a trailing comma if wrapped).
    #[rustfmt::skip]
    fn accordion() -> impl IntoElement {
        NorelAccordion::new("faq")
            .item(NorelAccordionItem::new("What is Norel?").open(true).child("A design system."))
            .item(NorelAccordionItem::new("Is it fast?").child("0% idle CPU."))
    }

    fn hover_card() -> impl IntoElement {
        NorelHoverCard::new("user-card")
            .trigger(NorelButton::new("user").label("@kai").ghost())
            .content(|_, _, _| "Lead maintainer")
    }

    use norel_ui::{CanvasViewport, GraphDocument, NorelCanvas, NorelMarkdown, NorelNodeEditor};
    use norel_ui::{NorelPanel, NorelWorkspace, WorkspaceError};
    fn markdown() -> impl IntoElement {
        NorelMarkdown::new("intro", "**Ready**")
    }
    use norel_ui::{CanvasInput, gpui_kit::Context};
    struct Diagram {
        viewport: CanvasViewport,
    }
    impl Diagram {
        fn canvas(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
            NorelCanvas::new("surface", &self.viewport)
                .grid(24.0)
                .on_input(cx.listener(|host, event: &CanvasInput, _, cx| {
                    if host.viewport.handle(*event) {
                        cx.notify();
                    }
                }))
        }
    }
    use norel_ui::{CodeLanguage, NorelCodeEditor};
    fn code_editor(source: String, window: &mut Window, cx: &mut App) -> Entity<NorelCodeEditor> {
        cx.new(|cx| NorelCodeEditor::new(source, CodeLanguage::Rust, window, cx))
    }

    fn node_editor(graph: GraphDocument, cx: &mut App) -> Entity<NorelNodeEditor> {
        cx.new(|cx| NorelNodeEditor::new(graph, cx).snap_to_grid(16.0))
    }

    fn panel(cx: &mut App) -> std::sync::Arc<dyn norel_ui::upstream::BasePanelView> {
        NorelPanel::new("preview", "Preview", cx, |_, _| "Ready").mount(cx)
    }

    fn workspace(
        area: &Entity<DockArea>,
        window: &Window,
        cx: &mut App,
    ) -> Result<NorelWorkspace, WorkspaceError> {
        NorelWorkspace::attach(area, window, cx)
    }
    fn dock_skin(area: &Entity<DockArea>) -> impl IntoElement {
        NorelDockFrame::new(&area)
            .title("Workspace")
            .body_height(px(420.0))
    }
}

/// Drops whitespace outside double-quoted string literals so `rustfmt` line-wrapping
/// does not cause false drift while string literal contents stay exact.
fn normalize_ws(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut in_string = false;
    let mut escaped = false;
    for ch in src.chars() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
            out.push(ch);
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

#[test]
fn registry_metadata_json_export_and_compositions_are_valid() {
    let reg = ComponentRegistry::builtin();
    assert_eq!(reg.schema_version, 1);
    assert_eq!(reg.len(), 69);
    assert!(!reg.is_empty());

    let mut seen_ids = HashSet::with_capacity(reg.len());
    for entry in &reg.components {
        assert!(seen_ids.insert(entry.id), "duplicate id: {}", entry.id);
        assert!(
            entry.module_path.starts_with("norel_ui::"),
            "{}: invalid module_path {}",
            entry.id,
            entry.module_path
        );
        assert!(
            entry.studio_page_slug.is_empty()
                || STUDIO_PAGE_SLUGS.contains(&entry.studio_page_slug),
            "{}: unknown studio_page_slug {}",
            entry.id,
            entry.studio_page_slug
        );
        let mut comp_seen = HashSet::new();
        for &target in entry.recommended_compositions {
            assert_ne!(
                target, entry.id,
                "{}: self-reference in compositions",
                entry.id
            );
            assert!(
                reg.find(target).is_some(),
                "{}: unknown composition target {target}",
                entry.id
            );
            assert!(
                comp_seen.insert(target),
                "{}: duplicate composition target {target}",
                entry.id
            );
        }
    }

    for cat in RegistryCategory::ALL {
        assert!(!reg.by_category(cat).is_empty(), "empty category {cat:?}");
    }

    let Ok(json) = reg.to_json_pretty() else {
        panic!("ComponentRegistry::to_json_pretty failed");
    };
    let Ok(parsed) = serde_json::from_str::<Value>(&json) else {
        panic!("exported registry JSON failed to parse");
    };
    assert_eq!(parsed["schema_version"].as_u64(), Some(1));
    let Some(components) = parsed["components"].as_array() else {
        panic!("registry JSON missing components array");
    };
    assert_eq!(components.len(), 69);
}

#[test]
fn verified_snippets_match_registry_verbatim() {
    assert!(
        SNIPPET_VERIFIED_IDS.len() >= 37,
        "expected at least 37 compile-verified snippets"
    );

    let reg = ComponentRegistry::builtin();
    let self_norm = normalize_ws(include_str!("registry_snippets.rs"));
    let mut unique_verified = HashSet::with_capacity(SNIPPET_VERIFIED_IDS.len());

    for &id in SNIPPET_VERIFIED_IDS {
        assert!(unique_verified.insert(id), "duplicate verified id: {id}");
        let Some(entry) = reg.find(id) else {
            panic!("SNIPPET_VERIFIED_IDS references unknown registry entry `{id}`");
        };
        let snippet_norm = normalize_ws(entry.example_rust);
        assert!(
            !snippet_norm.is_empty(),
            "registry entry `{id}` has empty example_rust"
        );
        assert!(
            self_norm.contains(&snippet_norm),
            "registry snippet drift detected for `{id}`:\n  expected snippet:\n{}\n",
            entry.example_rust
        );
    }
}
