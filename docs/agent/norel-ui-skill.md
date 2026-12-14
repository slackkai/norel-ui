# Norel UI — Coding Agent Skill Guide

Authoritative guide for building native Rust/GPUI desktop applications with `norel-design` and `norel-ui` cleanly on the first pass — without reading Norel's internal source.

---

## 1. Architecture & Import Map

```text
Your Desktop App (norel.toml + NorelApp)
  -> norel-ui      (GPUI adaptation: 80-entry component kit, FormState, RecordCoordinator,
                    ResourceState, CommandHub, multi-window/close-guard/i18n desktop infra)
  -> norel-design  (Zero-UI pure-Rust kernel: 8 presets, HCT color math, tokens,
                    ComponentRegistry, DesignContract, Keymap/CommandRegistry)
```

| Import Path | What Lives Here |
| --- | --- |
| `norel_ui::*` | All public widgets (`NorelButton`, `NorelSurface`, `NorelTitlebar`, `NorelMasterDetail`, `NorelDirtyBar`, `NorelDockFrame`, `NorelCodeEditor`, ...), forms (`FormState`, `FormCore`, `FormValidate`, `FieldErrors`, `ValidationMode`, `TextFieldOpts`, `NumberFieldOpts`, `FormSelectOption`), workflows (`RecordCoordinator`, `RecordNav`, `NavDecision`, `FilteredListModel`, `FilteredListDelegate`, `DraftController`, `SelectionGuard`, `open_unsaved_changes_dialog`, `UnsavedDialogOptions`), async (`AsyncResource`, `ResourceState`, `PagedResource`, `PagedResourceState`, `PageSlice`), desktop (`CommandHub`, `NorelApp`, `NorelRoot`, `NorelWindowSpec`, `open_norel_window`, `NorelWindowRegistry`, `install_window_close_guard`, `request_window_close`, `force_close_window`, `NorelFileDialog`, `NorelFileDropZone`, `set_ui_locale`, `ui_locale`, `NorelLocaleStrings`, `switch_design_preset`), and theme helpers (`active_design_preset`, `active_surface_bg`, `rgba_to_hsla`). |
| `norel_ui::norel_design::*` | Pure-Rust types: `DesignContract`, `DesignPreset`, `DesignPresetBuilder`, `PresetId`, `ThemeMode`, `SurfaceLevel`, `ComponentRegistry`, `CommandRegistry`, `KeyChord`, `ShortcutConflict`, `pane::ToastLevel`. |
| `norel_ui::gpui_kit::*` | Curated upstream GPUI core types (`App`, `AppContext`, `Context`, `Entity`, `FocusHandle`, `IntoElement`, `ParentElement`, `Render`, `SharedString`, `Styled`, `Subscription`, `Window`, `div`, `px`) and `gpui_kit::component::{h_flex, v_flex, IconName, Selectable, Disableable}`. |
| `norel_ui::upstream::*` | Curated `syntect`-free upstream `gpui-component 0.13` widgets (`List`, `ListState`, `DockLayout`, `AreaChart`, `BarChart`, `DataTable`, `Calendar`, `DatePicker`, `Slider`, etc.). |

- **`norel-design`** and **`tools/norel`** have zero GPUI/OS-FFI dependencies and cross-compile cleanly on Windows, macOS, Linux, and Android.
- **`norel-ui`** isolates dual-backend selection (`backend-gpui-fast` default vs mutually exclusive `backend-gpui-pre`) inside one `backend.rs` seam with zero `syntect`. Always mount `NorelRoot` (automatic via `NorelApp`) so Dialogs, Sheets, Notifications, Tooltips, and FocusTraps share one root lifecycle.
- **Override precedence**: Global `DesignPreset` -> Local `NorelScope` (`NorelScopeBox` + `.scope(sc)`) -> Preset component defaults -> Instance / GPUI `Styled` overrides.

---

## 2. CLI Scaffolding & Headless Inspection (`tools/norel`)

Generate an independent, ready-to-compile desktop project (outside the Norel workspace, zero `[patch.crates-io]`):

```powershell
# Layouts: minimal | workspace | graph | crud
cargo run -p norel -- init ../my-tool --layout crud --preset precision
cargo run --manifest-path ../my-tool/Cargo.toml -- --check
cargo run --manifest-path ../my-tool/Cargo.toml
```

Headless pure-Rust queries for Coding Agents (zero GUI window spawned, exit `0`):

```powershell
cargo run -p norel -- registry list                  # List all 80 registered entries
cargo run -p norel -- registry search form           # Ranked search across ids/names/tags
cargo run -p norel -- registry show form-state       # Full JSON props, a11y, compositions, snippet
cargo run -p norel -- registry export registry.json  # Dump full 80-entry registry JSON
cargo run -p norel -- contract check norel.toml      # Validate norel.toml against WCAG/schema rules
cargo run -p norel -- contract template --preset ceramic --name my-app
```

---

## 3. Minimal `NorelApp` + `norel.toml` Boot

Load and validate `norel.toml` at startup, resolve it for host capabilities, and pass it to `NorelApp`:

```rust
#![forbid(unsafe_code)]

use norel_ui::gpui_kit::component::v_flex;
use norel_ui::gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Window, px,
};
use norel_ui::norel_design::{DesignContract, SurfaceLevel};
use norel_ui::{
    NorelApp, NorelSurface, NorelTitlebar, active_surface_bg, detect_host_capabilities,
    rgba_to_hsla,
};

struct AppView;

impl Render for AppView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
        v_flex()
            .size_full()
            .bg(bg)
            .child(NorelTitlebar::new("Atelier Notes"))
            .child(NorelSurface::panel().m(px(16.0)).p(px(16.0)).child("Ready"))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = DesignContract::from_toml(include_str!("../norel.toml"))?;
    let caps = detect_host_capabilities();
    let report = contract.validate(caps);
    if !report.passed() {
        return Err(format!("norel.toml failed: {}", report.badge()).into());
    }
    NorelApp::new(contract.project.name.clone())
        .custom_preset(contract.to_preset(caps))
        .persist_window_state(contract.project.name.clone())
        .run(|_, _| AppView);
    Ok(())
}
```

Use `.on_setup(|cx| ...)` to register global keybindings/commands once at app startup, `.on_window_opened(|window, cx| ...)` for window-level hooks, and `.follow_system_theme(SystemThemePolicy::FollowSystem)` to track OS dark/light flips automatically.

---

## 4. P0: Type-Safe Forms (`FormState<T>` & `FormCore<T>`)

Never hand-write `InputState` arrays, `syncing: bool` guards, or per-field subscription boilerplate. Use `FormState<T>` built directly on `DraftController<T>` + `FormValidate` + `FieldErrors`:

- **Two-way bindings**:
  - `bind_text` / `bind_text_with` (`TextFieldOpts` for placeholder, cleanable, password mask, multiline rows)
  - `bind_number` / `bind_number_with` and `bind_optional_number` / `bind_optional_number_with` (`NumberFieldOpts` — preserves invalid in-flight text without losing cursor/IME)
  - `bind_select` (`Vec<FormSelectOption>`)
  - `bind_date` (optional/date string binding)
  - Stateless direct-model controls: `checkbox_field`, `switch_field`, `radio_field`, `slider_field` (render straight from `draft()` and write through `FormState::edit` with full undo/redo & validation)
- **Lifecycle & IME safety**: `FormState::reset(value, window, cx)` updates controls only when values differ, skips programmatic write-back during active IME composition, preserves cursor/selection, and auto-drops all internal subscriptions when the entity drops.
- **Validation**:
  - Sync field & cross-field rules via `FormValidate::validate(&self) -> FieldErrors` (`require_non_empty`, `require_email`, `require_range`, `require_http_url`, etc.)
  - Modes: `ValidationMode::OnChange`, `OnBlur`, `OnBlurThenChange` (default), `OnSubmit`
  - Async validation: `form.validate_field_async("email", Duration::from_millis(250), window, cx, move |draft| async move { ... })` — invokes the check closure **after** debounce only if the ticket is still current, discards stale completions, and clears cleanly on reset/save.
  - Display: `form.text_field_with("email", "Email", true, Some("Work address"))` reads `visible_errors()` automatically; pair with `NorelDirtyBar::from_form(...)` (and `.with_locale(&ui_locale(cx))` for localized labels).
- **Escape hatch**: drop down to raw GPUI controls at any time via `form.text_input_entity("key")` or `form.update(cx, |f, cx| f.edit(|d| d.custom = v, cx))`.

---

## 5. P0: Composable Business Workflows (`RecordCoordinator<K, T>`)

Every building block works **independently** (`FilteredListModel`, `FormState`, `DraftController`, `SelectionGuard`, `NorelMasterDetail`, `NorelDirtyBar`) — there is no monolithic CRUD base class. When you want a full master-detail record workflow, compose `RecordCoordinator<K, T>`:

- **Covers**: search, filter, sort (`FilteredListModel::set_sort`), stable-ID selection decoupled from keyboard cursor, in-place `upsert_item` / `remove_key` (O(1) item mutation instead of full `Vec` clone), `CreateNew`, `DuplicateSelected`, `DeleteSelected`, `Select(key)`, `BackToList`, `Close`, unsaved confirmation (`NavDecision::ConfirmUnsaved`), race-safe save tickets (`begin_save_with_form` / `complete_save_with_form`), edits-during-save preservation, save-failure retry, and active-record deletion/hidden recovery.
- **Standard wiring** (see full runnable references in `foundation/norel-ui/examples/contacts_crud.rs` and `tools/norel/templates/crud.rs.in`):
  1. `RecordCoordinator::new(seed, |r| r.id, new_blank_fn)` returns `(coordinator, initial_record)`.
  2. `cx.new(|cx| FormState::new(initial_record).with_form_validate().bind_text(...))`
  3. `FilteredListDelegate::new(model, render_row).into_list_state(true, window, cx)` + `subscribe_filtered_list(...)`
  4. `install_window_close_guard(window, cx, ...)` -> routes `RecordNav::Close` through `open_unsaved_changes_dialog(UnsavedDialogOptions::for_window_close(), ...)` -> `force_close_window(window, cx)` on Save/Discard.

---

## 6. P1: Runtime-Agnostic Async Resources (`ResourceState<T>` & `PagedResourceState<T>`)

Zero hidden Tokio/HTTP/DB runtime lock-in — your host supplies any `async` future:

- **`ResourceState<T>`**: models `Idle` / `Loading` / `Ready` / `Empty` / `Error`, keeps previous data visible during background refresh (`is_refreshing()`), supports `refresh_debounced(delay, window, cx, loader)` (invokes `loader` only after debounce if ticket is still current), latest-wins cancellation, stale response discard, `retry()`, `apply_saved(|data| ...)` to reconcile local mutations with cached query data without flicker, and safe weak-entity wakeup if the view drops mid-flight.
- **`PagedResourceState<T>`**: adds incremental `load_next_page` / `refresh` / `PageSlice<T>` (`items`, `next_cursor`, `has_more`, `total_count`) with generation invalidation on filter/reset.
- See `foundation/norel-ui/examples/device_monitor.rs` for live simulated telemetry polling + parameter editing + paged event logs.

---

## 7. P1: Professional Desktop Infrastructure

- **Commands, Scoped Shortcuts & Palette (`CommandHub`)**: register commands with `id`, `title`, `category`, `chord`, `when` scope, dynamic `enabled` guard, and `on_run`; call `hub.detect_conflicts()` to inspect overlapping keybindings in the same scope; open a themed MRU palette with `hub.open_palette(window, cx)` or `NorelCommandPalette::open_with_strings(...)`. Bind actions with `bind_registry_actions_checked(&registry, cx)` to surface conflicts.
- **Window Close Guard**: `install_window_close_guard(window, cx, |w, cx| -> bool)` intercepts both OS window close (`WM_CLOSE` / red X) and `NorelTitlebar` close clicks (`request_window_close`); call `force_close_window(window, cx)` after async save or discard confirmation.
- **Multi-Window Management**: `open_norel_window(NorelWindowSpec::new("id", "Title"), cx, |w, cx| view)` + `NorelWindowRegistry` tracks open windows by key, focuses existing windows on reopen, and automatically removes closed windows.
- **Window State & Multi-Monitor Recall**: `.persist_window_state(app_id)` persists geometry/maximized state per display with zero resize disk I/O and safely clamps onto live monitors after disconnects.
- **Localization (`desktop::i18n`)**: call `set_ui_locale(NorelLocaleStrings::en() | zh_cn() | custom, cx)` and read `ui_locale(cx)` across titlebars, unsaved dialogs, dirty bars, and command palettes.
- **Native File Dialogs & Drops**: `NorelFileDialog::{open_file, open_file_filtered, open_files, open_files_filtered, open_folder, save_file, reveal_in_explorer}` and `NorelFileDropZone::new("id").extensions(["rs", "md"]).allow_directories(false).on_drop_paths(...).on_reject_paths(...)` (zero layout shift via inset `BoxShadow`).
- **Dockable Workspaces, Code Editor, Markdown & Graphs**:
  - `NorelDockSkin` + `NorelPanel` + `NorelWorkspace::attach` + `WorkspaceSnapshot::to_json`/`from_json` (see `examples/pro_workbench.rs` & [docs/modules/10-slice5-workspace.md](../modules/10-slice5-workspace.md)).
  - `NorelCodeEditor` + `CodeLanguage::detect(path)` + `CodeEditorEvent::SaveRequested` (see [docs/modules/12-slice7-code-editor.md](../modules/12-slice7-code-editor.md)).
  - `NorelMarkdown::from_state`, `NorelCanvas` + `CanvasViewport`, `NorelNodeEditor` + `GraphDocument` (see [docs/modules/11-slice6-rendering.md](../modules/11-slice6-rendering.md)).

---

## 8. Upstream `gpui-kit 0.13` Interop & Common Pitfalls

Norel is an additive superset — drop to raw GPUI or upstream `gpui-component` whenever you need bespoke rendering:

- `NorelListRow` and `NorelButton` implement upstream `Selectable` and `Disableable` for direct `ListDelegate` interop.
- Layout primitives `div()`, `h_flex()`, `v_flex()`, `uniform_list`, `cx.spawn`, and `Entity<T>` work seamlessly alongside Norel wrappers.

| Common Pitfall | Correct Pattern |
| --- | --- |
| `NorelSwitch::on_change` fails with `cx.listener` (3 args) | `NorelSwitch::on_change` takes 4 args `(checked: bool, ev: &ClickEvent, w: &mut Window, cx: &mut App)`; capture `let weak = cx.weak_entity();` and call `let _ = weak.update(cx, \|this, cx\| ...)`. |
| Calling `entity.update` on idle render frames | Defeats `gpui-fast` retention and wakes idle CPU. Read first (`entity.read(cx)`) and call `update` only when state actually changes. |
| Clipping scroll views with `.rounded().overflow_hidden()` | Breaks rounded anti-aliasing and scrollbars. Wrap in `NorelInsetFrame` + `NorelSmoothScroll`. |
| Writing manual `syncing: bool` + `InputState` subscriptions | Replace with `FormState<T>` + `bind_text` / `bind_number` / `bind_select` / `bind_date`. |
| Closing a dirty window via `window.remove_window()` directly | Install `install_window_close_guard` and close via `request_window_close` (or `force_close_window` after user confirms Save/Discard). |
| Using `demo-data` in production apps | Disable default features (`default-features = false, features = ["backend-gpui-fast"]`) and pass real host data via `with_model` / `with_entries`. |
| Branching on `PresetId::*` inside widgets | Forbidden. Read semantic tokens from `active_design_preset(cx)`, `active_surface_bg(...)`, and `NorelScopeBox`. |

---

## 9. Reference Examples & Verified Recipes

All three full applications use **only** public `norel_ui` APIs (zero Studio internals, zero `demo-data`):

1. **Contacts CRUD (`foundation/norel-ui/examples/contacts_crud.rs`)**: `RecordCoordinator` + `FormState` + async email uniqueness + sort/duplicate/delete/undo/redo + simulated save failure retry + JSON persistence + window close guard.
2. **Device Monitor (`foundation/norel-ui/examples/device_monitor.rs`)**: simulated real-time telemetry (`AreaChart` + `NorelChartCard`), `ResourceState` poll-vs-save consistency, `PagedResourceState` event log, `FormState` typed controls (Text, Number, Slider, Select, Switch, conditional `Optional<f32>`), `NorelSplitLayout`.
3. **Pro Workbench (`foundation/norel-ui/examples/pro_workbench.rs`)**: `NorelNavRail`, `NorelWorkspace` + `NorelPanel` + `NorelDockFrame`, multi-tab `NorelCodeEditor`, property inspector `FormState`, live 8-preset + dark/light + `en`/`zh-CN` settings page, `CommandHub` + conflict audit + `Ctrl+K` palette, native file dialog/drop, workspace persistence, unified unsaved close guard.

Canonical recipes in `foundation/norel-ui/tests/doc_snippets.rs` and all **80/80** registry snippets in `foundation/norel-ui/tests/registry_snippets*.rs` are compile-verified in CI so docs never drift from public APIs.

---

## 10. Eight-Language Selection Table

| `preset` slug | Defaults (Mode / Seed / Density) | Visual & Structural Signature | Best Fit |
| --- | --- | --- | --- |
| `precision` | Dark / `cobalt` / Compact | Docked 1px hairline grid, 2-6px radii, crisp mechanical detent | IDEs, Git clients, dense developer tools |
| `tonal` | Dark / `indigo` / Standard | HCT 5-level tonal blocks, 20px cards, pill controls, elastic ripple | Modern consumer apps, dashboards, media clients |
| `paper` | Light / `terracotta` / Comfortable | Warm paper & ink, serif headings, unboxed rules, calm cross-fade | Docs, long-form writing, knowledge bases |
| `atmosphere` | Dark / `sage` / Standard | Floating Mica/Acrylic/Vibrancy islands, 1px specular rim, spotlight | Ambient workspaces, spatial launchers |
| `tactile` | Light / `signal` / Standard | Anodized chassis, raised keycaps, recessed wells, LED rockers | Audio/MIDI consoles, hardware control panels |
| `swiss` | Light / `rose` / Standard | 0px Swiss grid, 2px ink rules, hard offset shadows, bold hierarchy | Editorial catalogs, high-contrast data tools |
| `terminal` | Dark / `phosphor` / Compact | Full monospace UI (`use_mono_ui`), phosphor slate, 0-2px chamfers, reverse-video index nav | CLI frontends, ops consoles, agent studios |
| `ceramic` | Light / `celadon` / Comfortable | Matte stoneware opaque islands, `SoftSculpted` glaze shadows, 16px pebble radii, glazed keys | Calm craft tools, personal notes, design studios |

---

## 11. Component Registry (80 Entries, 80/80 CI Compile-Verified)

`ComponentRegistry::builtin()` exposes all **80** public `norel_ui` components, forms, workflows, async resources, desktop infrastructure, overlays, motion/layout primitives, and patterns as pure-Rust metadata:

| Group | Key Registry IDs |
| --- | --- |
| Forms & Business Workflows | `form-state`, `dirty-bar`, `field`, `filtered-list`, `master-detail`, `record-coordinator` |
| Async Data | `async-resource`, `paged-resource` |
| Desktop Shell & Commands | `app`, `root`, `titlebar`, `command-hub`, `command-palette`, `window-close-guard`, `window-manager`, `file-drop-zone` |
| Workspace, Code & Graphs | `panel`, `workspace`, `dock-skin`, `code-editor`, `markdown`, `canvas`, `node-editor` |
| Heavy Desktop Controls | `rating`, `calendar-frame`, `date-picker`, `time-field`, `color-picker`, `pagination`, `diff-frame`, `accordion`, `hover-card` |
| Caller-Driven Patterns | `mini-workbench`, `settings-pattern`, `file-browser-pattern`, `chat-agent-pattern`, `knowledge-pattern` |

---

## 12. `norel.toml` Schema v1 & Diagnostic Fix Guide

Canonical example: `docs/examples/norel.toml`. Required keys are marked `*`:

- `[project]`: `name*` (1..=64 chars), `schema_version*` (must be `1`).
- `[theme]`: `preset*` (8 slugs), `mode` (`light|dark|oled`), `seed` (8 slugs) **or** `custom_seed_hex` (`"#RRGGBB"`, mutually exclusive), `density` (`compact|standard|comfortable`), `backdrop` (`opaque|mica|mica_alt|acrylic|vibrancy`), optional `serif_headings`, `mono_ui`, `custom_name`.
- `[overrides]` (optional): snake_case enum slugs for `shell_layout`, `nav_style`, `card_style`, `button_style`, `input_style`, `switch_style`, `border_style`, `card_shadow`, `overlay_shadow`, `interaction_signature`.
- `[accessibility]`: `min_text_aa` (`4.5`), `min_text_aaa` (`7.0`), `min_data_contrast` (`3.0`), `require_focus_ring` (`true`), `require_keyboard_nav` (`true`).
- `[components]`: `preferred_patterns = [...]`, `disallowed_components = [...]` (registry IDs).

| Code | Sev | Trigger | How to Fix |
| --- | --- | --- | --- |
| `E001` | Error | `project.schema_version != 1` | Set `schema_version = 1`. |
| `E010` | Error | AAA text contrast `< min_text_aaa` | Adjust `theme.mode`/`seed` or raise contrast before lowering floor. |
| `E011` | Error | AA text contrast `< min_text_aa` | Use a higher-contrast `seed` or preset `mode`. |
| `E012` | Error | Data/UI graphical contrast `< min_data_contrast` | Pick a clearer `seed` or keep `min_data_contrast = 3.0`. |
| `E013` | Error | `primary / surface < 3.0` | Change `seed`/`custom_seed_hex` to restore >= 3.0:1 accent contrast. |
| `E020` | Error | Focus ring required but disabled by preset | Re-enable focus ring on the resolved preset/overrides. |
| `E021` | Error | Focus ring contrast `< 3.0` on gap or container | Adjust `seed`/mode so focus ring clears 3.0:1 on both surfaces. |
| `E040` | Error | Unknown ID in `[components]` | Replace with a valid ID from `ComponentRegistry::builtin()`. |
| `E041` | Error | Non-pattern ID in `preferred_patterns` | Move non-pattern IDs out; only `patterns` category IDs belong here. |
| `E042` | Error | Same ID in both preferred & disallowed | Remove the conflicting ID from one list. |
| `W030` | Warn | Preferred pattern composes interactive non-keyboard widget | Switch pattern or wire keyboard nav for the flagged component. |
| `W043` | Warn | Disallowed component recommended by a preferred pattern | Remove the component from `disallowed_components` or swap pattern. |
| `W050` | Warn | Requested `backdrop` degrades on host `caps` | Set `backdrop = "opaque"` for cross-platform parity or accept fallback. |
| `W060` | Warn | Contrast threshold below WCAG defaults (`4.5/7.0/3.0`) | Restore `4.5`, `7.0`, and `3.0` in `[accessibility]`. |
| `I051` | Info | `overrides.card_style` + non-canonical `border_style` | Intentional cross-paradigm mix; align `border_style` if unintended. |

---

## 13. Hard Architecture Rules & Verification Loop

1. **Zero `PresetId::*` branches in UI code**: drive geometry, colors, shadows, borders, typography, and motion from `StyleSpec`, `FeedbackSpec`, `MotionSpec`, `InteractionPolicy`, and `NorelScope`.
2. **Token-driven styling**: read `active_design_preset(cx)`, `active_surface_bg(...)`, `active_heading_font(cx)`, `norel_ui_font(cx)`, and `NorelScopeBox`.
3. **Accessibility first**: every icon-only `NorelButton` **must** set `.aria_label("...")`; keyboard-only focus rings (`.focus_visible`), Enter/Space activation, `NorelRoot` focus restoration.
4. **Strict budgets**: every `.rs` file in `foundation/*/src/` `<= 450` lines; every function `<= 100` lines (`too_many_lines = "deny"`).
5. **Safety & backend hygiene**: `#![forbid(unsafe_code)]`; zero `.unwrap()`/`.expect()`/`todo!()`/`dbg!()` (including tests); zero `#[cfg(feature = "backend-gpui-*")]` outside `backend.rs`/`lib.rs`; zero `syntect` or copyleft crates.

Run after every contract or UI edit until every gate passes with zero warnings:

```powershell
cargo run -p norel -- contract check norel.toml
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p norel-ui --no-default-features --features backend-gpui-pre
pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend
```
