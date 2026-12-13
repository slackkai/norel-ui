//! Modular 3-tier Studio pages (`Foundations`, `Components`, `Patterns`) and shared demo state.

pub mod components;
mod demo_state;
mod desktop_state;
mod editor_lab;
mod editor_lab_io;
pub mod foundations;
mod graph_lab;
mod markdown_lab;
pub mod mixer_state;
pub mod patterns;
pub(crate) mod render_check;
mod workspace;
pub(crate) use workspace::verify_windows;

use std::rc::Rc;

use gpui_kit::component::IndexPath;
use gpui_kit::component::Placement;
use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::notification::NotificationType;
use gpui_kit::component::select::{SearchableVec, SelectState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::table::TableState;
use gpui_kit::component::tree::TreeState;
use gpui_kit::{App, AppContext as _, Entity, SharedString, Window};
use norel_design::{
    BackdropCapability, ButtonStyle, CardStyle, InteractionSignature, PresetId, ReduceMotionMode,
    SwitchStyle, ThemeMode,
};

pub use demo_state::StudioDemoState;
pub use desktop_state::{DateTimeColorEntities, DockEntities};
pub use mixer_state::CustomMixerState;

/// Lazily initialized GPUI entities used only on the `Components / Controls & Inputs` page.
#[derive(Clone)]
pub struct ControlsEntities {
    pub slider_state: Entity<SliderState>,
    pub text_input: Entity<InputState>,
    pub notes_textarea: Entity<TextareaState>,
}

impl ControlsEntities {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let slider_state = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(64.0)
        });
        let text_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Type English or 中文 IME text...")
                .default_value("Norel Studio · 原生组件输入验证")
        });
        let notes_textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Multi-line notes with native selection and undo...")
                .rows(3)
                .default_value(
                    "Design tokens synchronize colors, radii, typography, and analytic springs.\n支持多行中英文混排、选区与快捷键编辑。",
                )
        });

        Self {
            slider_state,
            text_input,
            notes_textarea,
        }
    }
}

/// Lazily initialized GPUI entities used only on the `Components / Lists & Data Views` page.
#[derive(Clone)]
pub struct ListsEntities {
    pub category_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub filter_input: Entity<InputState>,
    pub tag_combobox: Entity<ComboboxState<SearchableVec<SharedString>>>,
    pub data_table: Entity<TableState<components::lists_superset::StudioDataTableDelegate>>,
    pub arch_tree: Entity<TreeState>,
}

impl ListsEntities {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let categories: Vec<SharedString> = components::lists_data::LISTS_CATEGORIES
            .iter()
            .copied()
            .map(SharedString::from)
            .collect();
        let category_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(categories),
                Some(IndexPath::default()),
                window,
                cx,
            )
            .searchable(true)
        });
        let filter_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filter by component, status, or detail...")
        });
        let tag_combobox = components::lists_superset::build_studio_tag_combobox(window, cx);
        let data_table = components::lists_superset::build_studio_data_table(window, cx);
        let arch_tree = components::lists_superset::build_studio_arch_tree(cx);
        Self {
            category_select,
            filter_input,
            tag_combobox,
            data_table,
            arch_tree,
        }
    }
}

/// Unidirectional UI actions emitted by Studio pages.
#[derive(Debug, Clone)]
pub enum DemoAction {
    ToggleSpringImpulse,
    RipplePresetClicked,
    #[allow(dead_code)]
    RippleOverrideClicked,
    RippleAsymmetricClicked,
    SignaturePadClicked(InteractionSignature),
    #[allow(dead_code)]
    SetNorelSwitchDefault(bool),
    #[allow(dead_code)]
    SetNorelSwitchOverride(bool),
    SetSwitchLabStyle(SwitchStyle, bool),
    ToggleExpandLab,
    SetMotionTab(usize),
    SetReduceMotionMode(ReduceMotionMode),
    ControlTriggered(SharedString),
    SetSwitchPrimary(bool),
    SetSwitchNotifications(bool),
    SetControlsNorelSwitch(bool),
    ControlsFeedbackClicked,
    SetCheckboxStrict(bool),
    SetCheckboxTelemetry(bool),
    CycleCheckboxMixed,
    SetTabSegmented(usize),
    SetTabPill(usize),
    SetTabUnderline(usize),
    CycleLocalScopePreview,
    OpenStudioDialog,
    OpenStudioSheet(Placement),
    PushNotification(NotificationType),
    // Foundations / Styles & Materials
    SelectPresetFromMaterials(PresetId),
    SelectBackdropFromMaterials(BackdropCapability),
    // Components / Lists & Data Views
    SetListsProgress(f32),
    ToggleListsSkeleton(bool),
    ToggleListsEmptyDemo(bool),
    CycleListsSort(usize),
    ListsRowAction(SharedString),
    // Components / Layout Primitives
    ToggleLayoutStackNarrow(bool),
    ToggleLayoutAccordion(usize),
    CycleLayoutNestedScope,
    // Slice 2 General-Purpose Core Kit actions (§5.1)
    SetControlsSegment(SharedString),
    SetControlsRadio(SharedString),
    SetControlsStepper(f64),
    ToggleControlsFieldError(bool),
    SetNavNorelTab(usize, SharedString),
    SetNavBreadcrumbDepth(usize),
    ToggleListsChipSelected(usize),
    RemoveListsChipTag(SharedString),
    ResetListsChipTags,
    ToggleListsProgressIndeterminate(bool),
    SelectListsDemoRow(usize),
    SetOverlaysCalloutDismissed(bool),
    // Slice 3 Custom Theme Mixer & Nested NorelScope actions (§5.1 item 3)
    SetMixerBasePreset(PresetId),
    SetMixerCardStyle(CardStyle),
    SetMixerButtonStyle(ButtonStyle),
    SetMixerSignature(InteractionSignature),
    ToggleMixerSerif(bool),
    SetMixerMode(ThemeMode),
    ApplyCustomMixerTheme,
    ResetCustomMixerTheme,
    ToggleNestedTactileSwitch(bool),
    ToggleNestedPaperSwitch(bool),
    // Slice 4B Heavy Desktop Kit actions (§4.1)
    SetDesktopPage(usize),
    SetDesktopRating(usize),
    ToggleDockCloseButtons(bool),
    SetListsFaqOpen([bool; 3]),
}

/// Shared callback signature for Studio page actions.
pub type DemoActionHandler = Rc<dyn Fn(DemoAction, &mut Window, &mut App)>;
