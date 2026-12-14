# AGENTS.md — Norel UI & Design System

Authoritative quick-reference for Coding Agents working in this repository or building native Rust/GPUI desktop applications on Norel.

## 1. Repository Architecture & Strict Boundaries

```text
foundation/norel-design   Pure Rust zero-UI kernel (ONLY material-colors, serde, serde_json)
                          8 design presets, HCT colors, tokens, DesignContract (norel.toml),
                          CommandRegistry (scopes & conflicts), ComponentRegistry (80 entries).
foundation/norel-ui       GPUI adaptation layer (single backend.rs seam: backend-gpui-fast default
                          or mutually exclusive backend-gpui-pre; zero syntect).
                          Exports gpui_kit, norel_design, upstream, components, business workflows,
                          async resources, and desktop lifecycle infrastructure.
apps/norel-studio         Interactive design studio & reference showcase (NEVER import from apps/
                          in foundation/ or external consumers).
tools/norel               Zero-UI CLI: project scaffolder (init), headless registry & contract tools.
```

### Hard Invariants (CI-Enforced)
1. **Zero UI deps in `norel-design` and `tools/norel`** (must stay pure Rust and cross-compile cleanly).
2. **Zero `PresetId::*` branching in `foundation/norel-ui`** — derive all visuals from `StyleSpec`, `FeedbackSpec`, `MotionSpec`, `InteractionPolicy`, and `NorelScope`.
3. **Single backend seam**: `#[cfg(feature = "backend-gpui-*")]` is allowed ONLY in `foundation/norel-ui/src/backend.rs` and `lib.rs`.
4. **Zero `unsafe` (`#![forbid(unsafe_code)]`)**, zero `.unwrap()` / `.expect()` / `todo!()` / `dbg!()` (workspace clippy `deny`, including tests and examples).
5. **Size budgets**: every `.rs` file in `foundation/` `<= 450` lines; every function `<= 100` lines (`clippy::too_many_lines = "deny"`).
6. **Zero `syntect`**, zero AGPL/GPL/LGPL/SSPL crates, zero `[patch.crates-io]` overrides.
7. **Zero permanent `FastRoundedClip`**: NEVER combine `.rounded(...)` + `.overflow_hidden()` on scroll containers; use `NorelInsetFrame` + `NorelSmoothScroll` or `NorelTableFrame`/`NorelTreeFrame`/`NorelDockFrame`.
8. **Zero idle `entity.update` in render/prepaint**: always read-first and skip `.update(cx, ...)` when animations/springs/scrolls are settled (preserves `gpui-fast` retention and 0% idle CPU).

## 2. Public API Quick Map (`use norel_ui::*;`)

- **App Boot & Desktop Lifecycle**: `NorelApp` (`.preset()`, `.custom_preset()`, `.persist_window_state()`, `.follow_system_theme()`, `.on_setup()`, `.on_window_opened()`), `NorelRoot`, `NorelTitlebar`, `install_window_close_guard`, `request_window_close`, `force_close_window`, `confirm_window_close_if_dirty`, `NorelWindowSpec`, `open_norel_window`, `NorelWindowRegistry`, `switch_design_preset`, `sync_all_windows_backdrop`, `NorelFileDialog`, `NorelFileDropZone`, `set_ui_locale`, `ui_locale`, `NorelLocaleStrings`.
- **Forms (P0)**: `FormState<T>` (fluent `.with_form_validate()`, `.with_validation_mode()`, `.bind_text()`, `.bind_text_with()`, `.bind_password()`, `.bind_optional_text()`, `.bind_multiline()`, `.bind_number()`, `.bind_number_with()`, `.bind_optional_number()`, `.bind_optional_number_with()`, `.bind_select()`, `.bind_optional_select()`, `.bind_slider()`, `.bind_date()`, `.validate_field_async()`), `FormCore<T>`, `FormControl::{checkbox, switch, radio_group, stepper}`, `FormSelectOption`, `TextFieldOpts`, `NumberFieldOpts`, `ValidationMode`, `FormEvent`, `DraftController<T>`, `FieldErrors`, `FormValidate`, `NorelDirtyBar::from_form`.
- **Business Workflows (P0)**: `RecordCoordinator<K, T>` (`request_nav_with_form`, `confirm_discard_with_form`, `cancel_nav_with_list`, `begin_save_with_form`, `complete_save_with_form`, `delete_with_form`, `refresh_with_form`), `RecordNav`, `NavDecision`, `EditorTarget`, `FilteredListModel`, `FilteredListDelegate`, `subscribe_filtered_list`, `sync_filtered_list`, `upsert_filtered_list_item`, `remove_filtered_list_key`, `set_filtered_list_sort`, `NorelMasterDetail`, `SelectionGuard`, `UnsavedDialogOptions`, `open_unsaved_changes_dialog`.
- **Async Resources (P1)**: `AsyncResource<T, E>`, `ResourceState<T, E>`, `PagedResource<T, C, E>`, `PageSlice<T, C>`, `PagedResourceState<T, C, E>`, `ResourceStatus`, `ResourceOutcome`, `ResourceEvent`.
- **Commands & Shortcuts**: `CommandHub`, `NorelCommandPalette`, `bind_standard_norel_keys`, `bind_registry_actions`, `bind_registry_actions_checked`, `CommandRegistry`, `CommandDescriptor` (`.with_when(...)`, `.with_shortcut(...)`), `KeyChord`.
- **Workspace, Editors & Canvas**: `NorelWorkspace`, `NorelPanel`, `WorkspaceSnapshot`, `NorelDockSkin`, `NorelDockFrame`, `NorelCodeEditor`, `CodeLanguage`, `NorelMarkdown`, `MarkdownState`, `NorelCanvas`, `CanvasViewport`, `NorelNodeEditor`, `GraphDocument`.
- **Upstream Escape Hatch**: `norel_ui::gpui_kit`, `norel_ui::upstream` (`InputState`, `TextareaState`, `SelectState`, `SliderState`, `DatePickerState`, `List`, `ListState`, `DataTable`, `AreaChart`, `BarChart`, `LineChart`, `DockArea`, etc.), and `FormState::{input_state, textarea_state, select_state, slider_state, date_picker_state}`.

## 3. Common Pitfalls & Exact Fixes

- **`NorelSwitch::on_change` / `NorelCheckbox::on_change`**: signature is `Fn(bool, &ClickEvent, &mut Window, &mut App)` (4 args, NOT compatible with 3-arg `cx.listener`); capture `let weak = cx.weak_entity();` and call `weak.update(cx, ...)`.
- **`ElementId` from string keys**: GPUI does not implement `From<(&str, SharedString)>`; use `SharedString::from(format!("prefix-{key}"))` or `("prefix", numeric_id)`.
- **`NorelApp` without `demo-data`**: standalone apps import `norel-ui` with `default-features = false`. Use `MiniWorkbench::with_entries(...)`, `ChatAgentPattern::with_model(...)`, `FileBrowserPattern::with_model(...)`, `KnowledgePattern::with_model(...)` instead of demo-only `::new()`.
- **Icon-only buttons**: every icon-only `NorelButton` MUST set `.aria_label("...")`.
- **Examples as living specs**: see [contacts_crud.rs](foundation/norel-ui/examples/contacts_crud.rs), [device_monitor.rs](foundation/norel-ui/examples/device_monitor.rs), and [pro_workbench.rs](foundation/norel-ui/examples/pro_workbench.rs).

## 4. Discovery & Verification Commands

```powershell
# Headless component registry & contract CLI (zero GUI)
cargo run -p norel -- registry list
cargo run -p norel -- registry search form
cargo run -p norel -- registry show form-state
cargo run -p norel -- contract check docs/examples/norel.toml

# Scaffold an independent app outside this repo
cargo run -p norel -- init ../my-app --layout crud --preset precision

# Full workspace quality & dual-backend gates
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend
pwsh -NoLogo -NoProfile -File tools/test_interaction_metrics.ps1
```

For full recipes, import maps, and `norel.toml` diagnostics, read [docs/agent/norel-ui-skill.md](docs/agent/norel-ui-skill.md).
