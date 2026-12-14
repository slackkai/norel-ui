#![allow(dead_code, clippy::needless_borrow)]

//! Compile-verified snippets for the remaining 43 registry entries so 100% (80/80) of
//! `ComponentRegistry::builtin()` entries are checked verbatim by rustc in CI.

use norel_ui::gpui_kit::{
    AnyView, App, Entity, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use norel_ui::norel_design::keymap::{CommandRegistry, KeyChord};
use norel_ui::norel_design::pane::ToastLevel;
use norel_ui::norel_design::preset::PresetId;
use norel_ui::norel_design::spec::{SurfaceLevel, ThemeMode};
use norel_ui::upstream::{
    ComboboxState, InputState, Placement, SearchableVec, SelectState, TextareaState,
};
use norel_ui::{
    AsyncResource, AvatarSize, AvatarStatus, CommandHub, FilteredListModel, FormCore, NorelApp,
    NorelAvatar, NorelBadge, NorelBadgeVariant, NorelBreadcrumb, NorelBreadcrumbItem, NorelButton,
    NorelChartCard, NorelChartLegendItem, NorelCombobox, NorelCommandPalette, NorelDialog,
    NorelDirtyBar, NorelDivider, NorelDrawerReveal, NorelEmptyState, NorelFeedbackLayer,
    NorelField, NorelFileDropZone, NorelInputFrame, NorelInsetFrame, NorelKbd, NorelListRow,
    NorelMasterDetail, NorelPopover, NorelRoot, NorelSelect, NorelSheet, NorelSkeleton,
    NorelSmoothScroll, NorelSplitLayout, NorelStableSlot, NorelStatusBar, NorelStepper,
    NorelSurface, NorelSwitch, NorelTableFrame, NorelTextareaFrame, NorelTitlebar, NorelToolbar,
    NorelTooltip, NorelTreeFrame, NorelWindowSpec, PagedResource, RecordCoordinator,
    ValidationMode, install_window_close_guard,
};

fn kbd() -> impl IntoElement {
    NorelKbd::chord(KeyChord::primary('k')).compact(true)
}

fn field() -> impl IntoElement {
    NorelField::new("Autosave", NorelSwitch::new("sw").checked(true))
        .required(true)
        .helper("Saves drafts automatically")
}

fn input_frame(input_state: &Entity<InputState>) -> impl IntoElement {
    NorelInputFrame::new(input_state).cleanable(true)
}

fn textarea_frame(textarea_state: &Entity<TextareaState>) -> impl IntoElement {
    NorelTextareaFrame::new(textarea_state).height(px(120.0))
}

fn stepper() -> impl IntoElement {
    NorelStepper::new("font-size", 14.0)
        .min(10.0)
        .max(24.0)
        .step(1.0)
        .suffix(" px")
}

fn select(select_state: &Entity<SelectState<SearchableVec<String>>>) -> impl IntoElement {
    NorelSelect::new(select_state)
        .placeholder("Choose language...")
        .cleanable(true)
}

fn combobox(combobox_state: &Entity<ComboboxState<SearchableVec<String>>>) -> impl IntoElement {
    NorelCombobox::new(combobox_state)
        .placeholder("Filter tags...")
        .highlight_matches(true)
}

fn titlebar() -> impl IntoElement {
    NorelTitlebar::new("Norel Studio").subtitle("Workspace")
}

fn toolbar() -> impl IntoElement {
    NorelToolbar::new()
        .leading(NorelButton::new("new").label("New").primary())
        .trailing(NorelButton::new("sync").label("Sync").ghost())
}

fn status_bar() -> impl IntoElement {
    NorelStatusBar::new()
        .leading(NorelBadge::new("Ready").success().small())
        .trailing(NorelBadge::new("UTF-8").small())
}

fn breadcrumb() -> impl IntoElement {
    NorelBreadcrumb::new(
        "path",
        vec![
            NorelBreadcrumbItem::new("root", "Workspace"),
            NorelBreadcrumbItem::new("src", "src"),
        ],
    )
}

fn divider() -> impl IntoElement {
    NorelDivider::horizontal().dashed().label("Section")
}

fn skeleton() -> impl IntoElement {
    NorelSkeleton::card(px(96.0)).animate(false)
}

fn empty_state() -> impl IntoElement {
    NorelEmptyState::new("No matching results")
        .description("Try clearing the active filter.")
        .compact(true)
}

fn avatar() -> impl IntoElement {
    NorelAvatar::new("Ada Lovelace")
        .size(AvatarSize::Medium)
        .status(AvatarStatus::Online)
}

fn list_row() -> impl IntoElement {
    NorelListRow::new("row-1", "Design tokens")
        .subtitle("Updated 2m ago")
        .selected(true)
        .on_click(|_, _, _| {})
}

fn table_frame() -> impl IntoElement {
    NorelTableFrame::new(div().child("Rows"))
        .title("Deployments")
        .count_badge("12")
        .body_height(px(240.0))
}

fn tree_frame() -> impl IntoElement {
    NorelTreeFrame::from_element(div().child("Tree"))
        .title("Files")
        .body_height(px(220.0))
}

fn chart_card() -> impl IntoElement {
    NorelChartCard::new("Latency", div())
        .metric("14.2 ms")
        .delta("-8%", NorelBadgeVariant::Success)
        .legend([NorelChartLegendItem::series(0, "p95")])
}

fn dialog() -> NorelDialog {
    NorelDialog::new("Delete workspace")
        .subtitle("This action cannot be undone.")
        .width(px(440.0))
        .body(|_, _| div().child("Confirm removal?"))
}

fn sheet() -> NorelSheet {
    NorelSheet::new("Inspector")
        .placement(Placement::Right)
        .size(px(360.0))
        .body(|_, _| div().child("Details"))
}

fn popover() -> impl IntoElement {
    NorelPopover::new("info-pop")
        .trigger(NorelButton::new("pop-btn").label("Info"))
        .content(|_, _, _| div().p(px(8.0)).child("Details"))
}

fn tooltip() -> NorelTooltip {
    NorelTooltip::new("Copy snippet")
}

fn command_palette(window: &mut Window, cx: &mut App) {
    NorelCommandPalette::open(
        CommandRegistry::with_standard_commands(),
        "Run a command...",
        |_cmd, _, _| {},
        window,
        cx,
    );
}

fn toast(window: &mut Window, cx: &mut App) {
    NorelRoot::push_toast(
        ToastLevel::Success,
        "Saved",
        "Design contract exported.",
        window,
        cx,
    );
}

fn feedback_layer() -> impl IntoElement {
    NorelFeedbackLayer::new("card-hit")
        .corner_radius(px(8.0))
        .on_click(|_, _, _| {})
        .child("Interactive surface")
}

fn drawer_reveal() -> impl IntoElement {
    NorelDrawerReveal::new("inspector", true, px(284.0))
        .leading_gap(px(8.0))
        .child_with(|| NorelSurface::panel().child("Inspector"))
}

fn stable_slot() -> impl IntoElement {
    NorelStableSlot::label("Pinned", ["Pin Event", "Pinned"]).center()
}

fn inset_frame() -> impl IntoElement {
    NorelInsetFrame::new(SurfaceLevel::Default)
        .header("Activity")
        .child(NorelSmoothScroll::new("act").child("Items"))
}

fn split_layout() -> impl IntoElement {
    NorelSplitLayout::horizontal("workspace", div(), div())
        .primary_size(px(260.0))
        .collapse_below(680.0)
}

fn app_launcher() -> NorelApp {
    NorelApp::new("My App")
        .preset(PresetId::Ceramic)
        .theme_mode(ThemeMode::Light)
        .window_size(px(1200.0), px(760.0))
}

fn root_wrap(
    root_view: AnyView,
    window: &mut Window,
    cx: &mut App,
) -> Entity<norel_ui::gpui_kit::base::Root> {
    NorelRoot::wrap(root_view, window, cx)
}

fn dirty_bar() -> impl IntoElement {
    NorelDirtyBar::new("form-bar", true)
        .can_undo(true)
        .can_redo(false)
        .on_save(|_, _, _| {})
}

fn form_state() -> FormCore<String> {
    FormCore::new(String::new()).with_validation_mode(ValidationMode::OnChange)
}

fn file_drop_zone() -> impl IntoElement {
    NorelFileDropZone::new("drop-src")
        .extensions(["rs", "toml"])
        .on_drop_paths(|_paths, _, _| {})
        .child("Drop source files")
}

fn filtered_list() -> FilteredListModel<u64, u64> {
    FilteredListModel::new(vec![1_u64, 2], |id| *id, |_, _| true).with_active_key(Some(1))
}

fn master_detail() -> impl IntoElement {
    NorelMasterDetail::new()
        .has_selection(true)
        .master_content(div().child("List"))
        .detail_content(div().child("Detail"))
}

fn record_coordinator() -> (RecordCoordinator<u64, u64>, u64) {
    RecordCoordinator::new(vec![1_u64], |id| *id, || 0_u64)
}

fn async_resource() -> AsyncResource<Vec<String>, String> {
    AsyncResource::<Vec<String>, String>::new().with_empty_check(Vec::is_empty)
}

fn paged_resource() -> PagedResource<String, usize, String> {
    PagedResource::<String, usize, String>::new()
}

fn command_hub() -> CommandHub {
    CommandHub::new()
}

fn window_close_guard(window: &mut Window, cx: &mut App) {
    install_window_close_guard(window, cx, |_, _| true);
}

fn window_manager() -> NorelWindowSpec {
    NorelWindowSpec::new("Inspector").window_size(px(520.0), px(640.0))
}
