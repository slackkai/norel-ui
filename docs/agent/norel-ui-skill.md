# Norel UI — Coding Agent Skill Guide

Authoritative quick-start for building desktop applications with `norel-design` and `norel-ui` cleanly on the first pass.

---

## 1. Two-Crate Mental Model

```text
Your Desktop App (uses norel.toml + NorelApp)
  -> norel-ui      (GPUI adaptation: NorelApp, NorelRoot, 6-channel Theme sync, 69 components/patterns)
  -> norel-design  (Zero-UI pure-Rust kernel: 8 presets, HCT color math, tokens, ComponentRegistry, DesignContract)
```

- **`norel-design`** has zero GPUI/OS-FFI dependencies (strictly `material-colors`, `serde`, `serde_json`) and cross-compiles on Windows, macOS, Linux, and Android.
- **`norel-ui`** isolates dual-backend selection (`backend-gpui-fast` default vs mutually exclusive `backend-gpui-pre`) inside `backend.rs` with zero `syntect`. Always mount `NorelRoot` (automatic via `NorelApp`) so `Dialog`, `Sheet`, `Notification`, `Tooltip`, and `FocusTrap` share one root lifecycle.
- **Override precedence**: Global `DesignPreset` -> Local `NorelScope` (`NorelScopeBox` + `.scope(sc)`) -> Preset component defaults -> Instance / GPUI `Styled` overrides.

---

## Starting a host project

Run `cargo run -p norel -- init ../my-tool --layout workspace --preset precision` from the checkout. Omit `--layout workspace` for a single content view or use `--layout graph` for the node editor. From the generated directory run `cargo run -- --check` and `cargo run`. Keep the local path to the Norel checkout in sync (zero `[patch.crates-io]` overrides).

Create views once. Use `NorelPanel` with unique keys, seed a dock, then retain `NorelWorkspace::attach` in the host. The host stores validated layout JSON separately from its documents. Use `with_entries` or `with_model` for real data. See the [host API guide](../modules/10-slice5-workspace.md) for streaming and settings confirmation.

For [source editing](../modules/12-slice7-code-editor.md), retain one `Entity<NorelCodeEditor>` per buffer. Pick a mode with `CodeLanguage::detect(path)`. Use `NorelCodeEditor::toolbar`, `framed(false)`, `set_zoom_percent`, `set_folded`/`fold_at_cursor`, and `find` as needed. Handle `CodeEditorEvent::SaveRequested(snapshot)` and call `mark_saved` with the same snapshot on success. Use `load` only to replace a document and reset its history.

For [documents and graphs](../modules/11-slice6-rendering.md), use `NorelMarkdown::from_state` to stream into a retained `MarkdownState`. Route external links and images through host handlers. For a custom surface keep `CanvasViewport` on the host and pass `CanvasInput` to its `handle` method (use `.decoration(...)` for passive full-viewport layers). Use `NorelNodeEditor` for port editing. Store the `GraphDocument` on `GraphEvent::Changed` and handle execution outside the UI library.

## 2. Minimal `NorelApp` + `norel.toml` Boot

Load and validate your project's `norel.toml` at startup, resolve it for host capabilities, and pass it to `NorelApp::custom_preset` (see `docs/examples/norel.toml` for the canonical file):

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
    let preset = contract.to_preset(caps);
    NorelApp::new(contract.project.name.clone())
        .custom_preset(preset)
        .persist_window_state(contract.project.name.clone())
        .run(|_, _| AppView);
    Ok(())
}
```

### Desktop Production Infrastructure (`norel_ui::desktop`)

- **Window state persistence**: `.persist_window_state(app_id)` (or `.persist_window_state_at(path)` / `WindowStateStore` + `track_window_state`) restores windowed/maximized/fullscreen geometry safely across monitor disconnects with zero resize disk I/O.
- **Live OS theme following**: `.follow_system_theme(SystemThemePolicy::FollowSystem | FollowSystemPreferOled | Manual)` (or `watch_system_theme` / `watch_system_theme_with`) tracks OS dark/light flips and reconciles Windows Mica polarity, High Contrast, and Reduced Motion automatically.
- **Native file dialogs & drops**: use `NorelFileDialog::{open_file, open_files, open_folder, save_file, reveal_in_explorer}` for native OS prompts and `NorelFileDropZone::new("id").extensions(["rs", "md"]).on_drop_paths(...)` for token-driven external file drag-and-drop.

### Business CRUD, Forms & Upstream List Interop (`norel_ui::business`)

- **Upstream `List` / `ListDelegate`**: `NorelListRow` implements `gpui_kit::component::Selectable` (including `secondary_selected`) and `Disableable`. For host lists with filtering, stable record keys, refresh/reorder, or unsaved-navigation restore, compose `FilteredListModel<K, T>` + `FilteredListDelegate<K, T>` and subscribe with `subscribe_filtered_list`; use `sync_filtered_list` when replacing records and `set_filtered_list_active` for selection-only changes. A filtered-out active key intentionally maps to no selected row rather than the first result. See `examples/contacts_crud.rs` (save is simulated, not backed by a database).
- **Drafts, validation & race-safe async saves**: wrap form models in `DraftController<T>` (implements `FormValidate` -> `FieldErrors`, `edit`, `undo`, `redo`, `revert`, `begin_save` -> `(SaveTicket, T)`, `complete_save` -> `SaveOutcome`). Edits typed while saving are preserved (`CommittedWithPendingEdits`), stale responses are ignored (`IgnoredStale`), and failures keep drafts intact for retry. Bind field errors cleanly via `NorelField::new(label, control).error_opt(draft.field_error("email"))`.
- **Unsaved switch guard & layout**: combine `SelectionGuard<K>` + `open_unsaved_changes_dialog(...)` with `NorelMasterDetail` + `NorelDirtyBar` for responsive master-detail CRUD pages.
- **Arbitrary settings schemas**: use `SettingsSchema` + `DynamicSettingsModel` when your app needs custom categories or more/fewer items than `SettingsPattern`'s 12 built-in preferences; on `SettingsPattern`, call `commit_snapshot(&persisted, cx)` after async saves to preserve concurrent edits.

---

## 3. Eight-Language Selection Table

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

## 4. Component Registry & Studio CLI Workflow

`ComponentRegistry::builtin()` exposes all **69** public `norel_ui` components, overlays, motion/layout primitives, patterns, and app-shell facades as static pure-Rust metadata:

| Group | Registry IDs (category · Studio page) |
| --- | --- |
| Code editor (Slice 7) | `code-editor` (Inputs) on `editor` |
| Documents and graphs (Slice 6) | `markdown` (DataDisplay) on `markdown`, `canvas` and `node-editor` (MotionLayout) on `graph` |
| Workspace (Slice 5) | `panel` and `workspace` (MotionLayout) on `workspace` |
| Heavy desktop (Slice 4B) | `rating` (Controls), `calendar-frame`, `date-picker`, `time-field`, `color-picker` (Inputs) · `controls`; `pagination` (Navigation), `diff-frame`, `accordion` (DataDisplay) · `lists`; `hover-card` (Overlays) · `overlays`; `dock-skin` (MotionLayout, `NorelDockSkin` + `NorelDockFrame`) · `layout` |

- **Query in Rust**:
  - `ComponentRegistry::builtin().search("tab")` — ranked case-insensitive lookup (`id` exact > prefix > `name` > metadata).
  - `.find("button")`, `.by_category(RegistryCategory::Patterns)`, `.for_studio_page("controls")`.
- **Headless CLI export (exit 0, no window)**:
  - `cargo run -p norel-studio -- --export-registry target/registry.json` — dumps all 69 entries (props, `a11y_role`, `keyboard_nav`, `supports_scope`, `recommended_compositions`, `example_rust`).
  - `cargo run -p norel-studio -- --export-contract norel.toml --preset ceramic` — generates canonical schema v1 `norel.toml`.
- **Interactive inspection**: `cargo run -p norel-studio -- --open-export --export-view rust|props|toml|json` (or `Ctrl/Cmd+Shift+E` in Studio for the `Code & Contract` drawer).
- **Composition workflow**: start from one of the 5 `Patterns` (`mini-workbench`, `settings-pattern`, `file-browser-pattern`, `chat-agent-pattern`, `knowledge-pattern`), follow `recommended_compositions`, and build from verbatim `example_rust` expressions.

---

## 5. `norel.toml` Schema v1 & Diagnostic Fix Guide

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

## 6. Hard Architecture Rules

1. **Zero `PresetId::*` branches in UI code**: drive all geometry, colors, shadows, borders, typography, and motion from `StyleSpec`, `FeedbackSpec`, `MotionSpec`, `InteractionPolicy`, and `NorelScope`.
2. **Token-driven styling**: read `active_design_preset(cx)`, `active_surface_bg(...)`, `active_heading_font(cx)`, `norel_ui_font(cx)`, and `NorelScopeBox` instead of hardcoded colors or pixel constants.
3. **Accessibility first**: every icon-only `NorelButton` **must** set `.aria_label("...")`; use keyboard-only focus rings (`norel_focus_ring`, zero ring on mouse click); let `.on_click` handle Enter/Space and `NorelRoot` manage overlay focus traps.
4. **Strict budgets**: every `.rs` file `<= 450` lines and every function `<= 100` lines (`too_many_lines = "deny"`).
5. **Safety & backend hygiene**: `#![forbid(unsafe_code)]`; zero `.unwrap()`/`.expect()`/`todo!()`/`dbg!()` (including tests); zero `#[cfg(feature = "backend-gpui-*")]` outside `backend.rs`/`lib.rs`; zero `syntect` or copyleft crates; never clip scroll views with `.rounded().overflow_hidden()` (use `NorelInsetFrame` + `NorelSmoothScroll`).

---

## 7. `contract.validate(caps)` Verification Loop

Run this loop after every contract or UI edit until every gate passes with zero warnings:

1. **Edit** `norel.toml` (or export from Studio) and parse with `DesignContract::from_toml`.
2. **Validate** against `PlatformCapabilities::detect_baseline()` (and `detect_host_capabilities()`): inspect `report.diagnostics`, resolve all `E*` errors and `W*` warnings until `report.passed() && report.warning_count() == 0`.
3. **Canonicalize** with `contract.to_toml()` so `norel.toml` stays byte-identical to schema v1 formatting.
4. **Verify workspace gates**:
   ```powershell
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo test -p norel-ui --no-default-features --features backend-gpui-pre
   cargo check -p norel-studio --no-default-features --features backend-gpui-pre
   ```
