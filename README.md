# Norel UI

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust: Edition 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)
[![GPUI Dual Backend](https://img.shields.io/badge/gpui-gpui--fast%20%7C%20gpui--pre-6750A4.svg)](foundation/norel-ui/Cargo.toml)

**A native Rust/GPUI design system, general-purpose UI component library, and application infrastructure built for both human engineers and AI agents.**

Norel UI 是一套基于 Rust / GPUI 的原生桌面渲染库。应用负责数据、任务和持久化。Norel 负责窗口、布局、主题、可复用组件和交互。Studio 提供可操作的示例和代码导出。

Start a separate project from this checkout. Use a new directory and omit `--layout workspace` for the minimal template.

```powershell
cargo run -p norel -- init ../my-tool --layout workspace --preset precision
cargo run --manifest-path ../my-tool/Cargo.toml -- --check
cargo run --manifest-path ../my-tool/Cargo.toml
```

The generated workspace has its own Cargo manifest and points to the local Norel checkout (zero `[patch.crates-io]` overrides). Start with `src/content.rs` and `norel.toml`. All four templates (`minimal`, `workspace`, `graph`, `crud`) disable sample data. For a master-detail CRUD form starter pass `--layout crud`; for an empty node editor pass `--layout graph`. Use `cargo run -p norel -- registry search <query>` and `norel contract check norel.toml` for headless inspection without spawning a GUI window. Try `cargo run -p norel-studio -- --page workspace` to explore tab splitting, native windows and layout restore.

**[业务 CRUD 与主从基座](docs/modules/15-business-workflow-ergonomics.md)** · **[Windows 桌面生产基座](docs/modules/14-windows-desktop-foundation.md)** · **[通用代码编辑器](docs/modules/12-slice7-code-editor.md)** · **[Markdown、画布与节点编辑器](docs/modules/11-slice6-rendering.md)** · **[接入指南 · Starters, workspace and host data](docs/modules/10-slice5-workspace.md)** · [Example templates](tools/norel/templates) · [Coding guide](docs/agent/norel-ui-skill.md) · [AGENTS.md](AGENTS.md)

Norel provides eight design languages, light and dark themes, layered scopes, keyboard navigation, type-safe two-way forms (`FormState<T>`), composable record workflows (`RecordCoordinator<K, T>`), runtime-agnostic async resources (`ResourceState<T>`, `PagedResourceState<T>`), desktop command/window infrastructure (`CommandHub`, `install_window_close_guard`, `NorelWindowRegistry`, `desktop::i18n`), a registry of **80** entries with **80/80** CI compile-checked snippets, and five host-driven views. The `norel-design` kernel and `norel` CLI are independent of GPUI. Desktop apps use `norel-ui` with either GPUI backend. The 18-page Studio is an optional consumer.

---

## Showcase

| Ceramic Light — `NorelDockSkin` / `NorelDockFrame` + Unified `"Patch"` Diff (`--preset ceramic --theme light --page layout`) | Terminal Dark — `NorelDockSkin` Reverse-Video Tab + Double Rules (`--preset terminal --theme dark --page layout`) |
| :---: | :---: |
| ![Norel Studio Ceramic Light Heavy Dock Workspace and Unified Patch Diff](docs/assets/studio-dock-ceramic.png) | ![Norel Studio Terminal Dark Heavy Dock Workspace and Reverse-Video Tabs](docs/assets/studio-dock-terminal.png) |

| Ceramic Light — `NorelPagination` + Split `NorelDiffFrame` (`--preset ceramic --theme light --page lists`) | Ceramic Light — `NorelCalendarFrame`, `NorelDatePicker`, `NorelTimeField`, `NorelColorPicker`, `NorelRating` (`--preset ceramic --theme light --page controls`) |
| :---: | :---: |
| ![Norel Studio Ceramic Light Pagination and Split DiffFrame](docs/assets/studio-diff-ceramic.png) | ![Norel Studio Ceramic Light Calendar DatePicker TimeField ColorPicker and Rating](docs/assets/studio-datetime-ceramic.png) |

| Terminal Dark — Monospace Command Studio (`--preset terminal --theme dark --page controls`) | Ceramic Light — Sculpted Glaze Stoneware (`--preset ceramic --theme light --page controls`) |
| :---: | :---: |
| ![Norel Studio Terminal Dark Monospace Controls and Reverse-Video Nav](docs/assets/studio-controls-terminal.png) | ![Norel Studio Ceramic Light Stoneware SoftSculpted Controls](docs/assets/studio-controls-ceramic.png) |

| Ceramic Light — Unified `Code & Contract` Drawer (`--preset ceramic --page controls --open-export --export-view toml`) | Swiss Light — Keyboard-Only `InkDouble` Focus Ring (`--preset swiss --theme light --page controls`) |
| :---: | :---: |
| ![Norel Studio Unified Code and Contract Drawer Showing norel.toml](docs/assets/studio-drawer-contract.png) | ![Norel Studio Swiss Light Keyboard InkDouble Focus Ring](docs/assets/studio-focus-swiss.png) |

| Tonal Dark — Chat & Agent Pattern (`--preset tonal --theme dark --page chat`) | Tonal Dark — File Browser Pattern (`--preset tonal --theme dark --page files`) |
| :---: | :---: |
| ![Norel Studio Chat & Agent Pattern (Tonal Dark Concentric Blocks)](docs/assets/studio-chat-tonal.png) | ![Norel Studio File Browser Pattern (Tonal Dark Concentric Blocks)](docs/assets/studio-files-tonal.png) |

| Swiss Light — 6-Language `NorelDialog` (`--preset swiss --theme light --page overlays --open-dialog`) | Swiss Light — `NorelChartCard` & HCT Charts (`--preset swiss --theme light --page lists`) |
| :---: | :---: |
| ![Norel Studio Six-Language Dialog (Swiss Light 2px Ink)](docs/assets/studio-dialog-swiss.png) | ![Norel Studio HCT AreaChart BarChart CandlestickChart (Swiss Light)](docs/assets/studio-charts-swiss.png) |

| Paper Light — Nested `NorelScope` Split & 4+4 HCT Palette (`--preset paper --theme light --page materials`) | Standalone `NorelApp` — Custom 7th Style `"Studio Amber"` (`cargo run -p norel-ui --example custom_brand_theme`) |
| :---: | :---: |
| ![Norel Studio Nested NorelScope Split and HCT Palette (Paper Light)](docs/assets/studio-nested-scope-palette.png) | ![Standalone custom_brand_theme Example (Studio Amber + Nested NorelScopeBox)](docs/assets/example-custom-brand-theme.png) |

| Tactile Light — Industrial Hardware Controls (`--preset tactile --theme light --page controls`) | Swiss Light — 2px Ink & Hard-Offset Controls (`--preset swiss --theme light --page controls`) |
| :---: | :---: |
| ![Norel Studio Industrial Hardware Controls (Tactile Light Signal)](docs/assets/studio-controls-tactile.png) | ![Norel Studio Swiss Grid Controls (Swiss Light HardOffset)](docs/assets/studio-controls-swiss.png) |

| Swiss Light — Lists & Data Primitives Kit (`--preset swiss --theme light --page lists`) | Atmosphere Dark Mica — Styles & Materials (`--preset atmosphere --theme dark --backdrop mica --page materials`) |
| :---: | :---: |
| ![Norel Studio Lists & Data Primitives Kit (Swiss Light)](docs/assets/studio-lists-swiss.png) | ![Norel Studio Styles & Materials (Atmosphere Dark Mica)](docs/assets/studio-materials-atmosphere.png) |

| Paper Light — Editorial Controls (`--preset paper --page controls`) | Atmosphere Dark Mica — Floating Island Controls (`--preset atmosphere --theme dark --backdrop mica --page controls`) |
| :---: | :---: |
| ![Norel Studio Editorial Controls (Paper Light Georgia Serif)](docs/assets/studio-controls-paper.png) | ![Norel Studio Floating Island Controls (Atmosphere Dark Mica)](docs/assets/studio-controls-atmosphere.png) |

| Tonal Dark — Command Palette (`--preset tonal --theme dark --page workbench --open-palette`) | Tonal Light Sage — Knowledge Workspace (`--preset tonal --seed sage --theme light --page knowledge`) |
| :---: | :---: |
| ![Norel Studio Command Palette (Tonal Dark Indigo)](docs/assets/studio-palette-tonal.png) | ![Norel Studio Knowledge Workspace Pattern (Tonal Light Sage)](docs/assets/studio-knowledge-light.png) |

---

## Architecture & Product Pillars

Norel is organized around three cohesive pillars (detailed in [docs/SUITE_BLUEPRINT.md](docs/SUITE_BLUEPRINT.md)):

| Pillar | Purpose | Location |
| --- | --- | --- |
| **Norel UI** | Strict `gpui-kit 0.13` superset & programmable design system: **8** structurally distinct `DesignPreset` languages (`+ Terminal`, `+ Ceramic`) + `DesignPresetBuilder` / `ContrastReport`, 140/140 `ThemeColor` sync, HCT `DataPalette` & `NamedPalette`, 21-axis `NorelScope` / `NorelScopeBox`, 6-paradigm keyboard-only `FocusRingKind` + full keyboard nav & AccessKit UIA roles, single `backend.rs` capability seam, zero `PresetId` widget branching, type-safe `FormState<T>` & `RecordCoordinator<K, T>`, runtime-agnostic `ResourceState<T>` / `PagedResourceState<T>`, `CommandHub` + `install_window_close_guard` + `NorelWindowRegistry` + `desktop::i18n`, core primitives + 10 Slice 4B heavy desktop wrappers (`DockSkin`/`DockFrame`, `DiffFrame`, `CalendarFrame`/`DatePicker`/`TimeField`, `ColorPicker`, `Accordion`, `Pagination`, `Rating`, `HoverCard`) + overlay/data wrappers, curated `syntect`-free re-exports, `NorelApp` launcher (**7** standalone examples), and 5 caller-driven patterns | [`foundation/`](foundation/README.md) |
| **Norel Studio** | Three-pane native desktop workbench with 6 `ShellLayoutKind` topologies across 8 design languages (1180px bar + narrow 8-preset `NorelDropdownMenu`, 4×2 Inspector + single-row 8 seed swatches), 18 lazily initialized pages with zero-drift pixel-snapped transitions, global `Ctrl/Cmd+K` command palette (`55` bilingual commands), unified `Customize \| Code & Contract` drawer (`Rust \| Props & A11y \| norel.toml \| JSON`, compact `Rust \| A11y \| TOML \| JSON` at `720×520`, `Ctrl/Cmd+Shift+E`), and headless CLI `--export-registry` / `--export-contract` | [`apps/norel-studio`](apps/README.md) |
| **Norel Registry & Contracts** | Agent-Native **80**-entry `ComponentRegistry` (**80/80** CI compile-checked & drift-guarded verbatim snippets + `doc_snippets.rs`), zero-dependency `norel.toml` `DesignContract` parser / canonical formatter / 15-rule validator (`E001–I051`), headless `norel registry` / `norel contract` / `norel init --layout crud` CLI, verified reference contract ([`docs/examples/norel.toml`](docs/examples/norel.toml)), root [`AGENTS.md`](AGENTS.md), and coding-agent guide ([`docs/agent/norel-ui-skill.md`](docs/agent/norel-ui-skill.md)) | [`docs/agent/norel-ui-skill.md`](docs/agent/norel-ui-skill.md) |

### Workspace Crate Map

- **`tools/norel`** creates independent `minimal`, `workspace`, `graph`, or `crud` projects and runs headless `registry`/`contract` commands using only `norel-design` and `serde_json`.

```text
apps/norel-studio          Three-pane native Design System Studio + deterministic CLI anchors
  ↓
foundation/norel-ui        Strict gpui-kit 0.13 superset (140/140 sync, NorelApp, single backend.rs seam; 0 syntect)
  ↓
foundation/norel-design    Zero-UI programmable pure-Rust design kernel (Win / macOS / Linux / Android clean check)
```

- **`foundation/norel-design`** — Pure Rust (`#![forbid(unsafe_code)]`, **exact 3 crates**: `material-colors 0.5`, `serde`, `serde_json`; zero GPUI, `toml`, `jiff`, or OS FFI). Provides **8 structurally distinct presets** (`Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, `Swiss`, `Terminal`, `Ceramic`), **8 curated seeds** (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal #E85D04`, `Phosphor #16A34A`, `Celadon #2E8B7A`) + Custom Hex, `ShadowElevation::SoftSculpted`, `StyleSpec::use_mono_ui`, 6-paradigm `FocusRingKind` / `FocusRingSpec` (including 1px surface-gapped `CrispPerimeter`), order-independent `DesignPresetBuilder` + `ContrastReport`, `BorderStyle`, HCT `DataPalette` & `NamedPalette`, 21-axis composable `NorelScope`, **80-entry `ComponentRegistry`**, zero-dependency `norel.toml` `DesignContract` parser / canonical formatter / 15-rule validator (`E001–I051`), `PlatformCapabilities`, logical `keymap` (with scoped `when` & `detect_conflicts`), and `pane` workspace intents.
- **`foundation/norel-ui`** — Strict `gpui-kit 0.13` superset isolating all `backend-gpui-*` differences behind a single internal `backend.rs` capability seam with **zero `PresetId` widget branching**, **zero direct `accesskit` dep**, and **zero `syntect`**. Synchronizes **140/140 `ThemeColor`** fields + `use_mono_ui` font projection + `SoftSculpted` glaze shadows (`theme_shadows.rs`), delivers keyboard-only `.focus_visible` rings + roving Arrow/Home/End navigation + AccessKit UIA roles (`a11y_focus.rs`), provides honest subtree scoping (`NorelScopeBox`), exports the full 8-language core kit + **10 Slice 4B heavy desktop wrappers** (`NorelDockSkin`/`NorelDockFrame`, `NorelDiffFrame`, `NorelCalendarFrame`, `NorelDatePicker`, `NorelTimeField`, `NorelColorPicker`, `NorelAccordion`, `NorelPagination`, `NorelRating`, `NorelHoverCard`) + P0/P1 forms, business workflows, async resources, and desktop infrastructure (`FormState`, `RecordCoordinator`, `ResourceState`, `PagedResourceState`, `CommandHub`, `install_window_close_guard`, `NorelWindowRegistry`, `desktop::i18n`) + overlay/data wrappers + curated `syntect`-free upstream re-exports, `NorelApp` launcher (`run` + mobile-ready `run_with_platform`), **7 standalone examples** (`+ contacts_crud`, `device_monitor`, `pro_workbench`), 5 caller-driven patterns, and CI integration tests (`registry_snippets*.rs` **80/80** verbatim snippets + `doc_snippets.rs` + `boundary_regressions.rs` + `reference_contract.rs`).
- **`apps/norel-studio`** — Hosts all 8 languages across 18 fine-grained lazily initialized Studio pages with stable-ID, device-pixel-snapped transitions, 1180px adaptive preset bar + narrow 8-preset `NorelDropdownMenu` picker, 4×2 Inspector + single-row 8 seed swatches, global `Ctrl/Cmd+K` palette (`55` bilingual commands), unified `Customize | Code & Contract` right drawer (`Rust | Props & A11y | norel.toml | JSON`, compact single-row `Rust | A11y | TOML | JSON` at `720×520`, `Ctrl/Cmd+Shift+E`, live validation badge & `Copy` toast), and headless CLI `--export-registry` (`80` entries) / `--export-contract`.

---

## Design Languages, Core Kit & Production Patterns

### Eight Structurally Distinct Design Languages

| Dimension | `Precision` | `Tonal` | `Paper` | `Atmosphere` | `Tactile` | `Swiss` | **`Terminal`** | **`Ceramic`** |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Aesthetic & Defaults** | IDE / pro tools · `Dark` · `Cobalt` · `Compact` | Material You · `Dark` · `Indigo` · `Standard` | Editorial · `Light` · `Terracotta` · `Comfortable` | Translucent glass · `Dark` · `Sage` · `Mica` | Anodized hardware · `Light` · `Signal` (`#E85D04`) | Swiss grid · `Light` · `Rose` · `Standard` | Monospace studio · `Dark` · **`Phosphor`** (`#16A34A`) · `Compact` | Sculpted stoneware · `Light` · **`Celadon`** (`#2E8B7A`) · `Comfortable` |
| **Shell & Nav** | `DockedGrid` · `ExpandedSidebar` | `TonalBlocks` (`20px`) · `TonalNavRail` | `EditorialCanvas` (`820px`) · `EditorialNav` | `FloatingIsland` (Mica) · `FloatingGlassRail` | `HardwareChassis` · `HardwareRail` (LED) | `SwissGrid` (`2px`) · `GridIndex` (`01..18`) | `DockedGrid` · `GridIndex` (reverse-video `01..18`) | `FloatingIsland` (opaque) · `TonalNavRail` |
| **Surfaces & Shadows** | `HairlineBox` (`6px`) · `None` | `BorderlessTonal` (`20px`) · `Subtle` | `EditorialRule` (`#FAF7F1`) · `None` | `SpecularGlass` (`14px`, 6-tier Mica) · `Floating` | `BeveledChassis` (`8px`, `2px` chamfer) · `Subtle` | `HardOffsetCard` (`0px`, `2px` ink) · `HardOffset` | `HairlineBox` (`0–2px`, phosphor slate) · `None`/`Medium` | `BorderlessTonal` (`16px`, warm stoneware) · **`SoftSculpted`** (glaze) |
| **Controls & Inputs** | `SharpOutlined` · `CrispBox` · `MechanicalCompact` | `TonalPill` · `FilledPill` · `MaterialElastic` | `InkStamp` · `UnderlineRule` · `EditorialInk` | `FrostedGlass` · `GlassField` · `FrostedGlass` | `RaisedKeycap` (`6px`) · `RecessedWell` · `HardwareRocker` | `HardOffsetBlock` · `BoldGridBox` · `BrutalistToggle` | `SharpOutlined` (`2px`) · `CrispBox` · block thumb (`pill=2px`) | `RaisedKeycap` (`12px` glaze) · `RecessedWell` · `MaterialElastic` |
| **Focus Ring & Type** | `CrispPerimeter` · sans `12.5px` | `SoftOffset` · sans `13.5px` | `EditorialInk` · **Georgia/New York serif** | `LuminousHalo` (18-ring SDF) · sans `13.5px` | `HardwareLock` · sans `13.0px` | `InkDouble` (`0`-blur) · bold display `24px` | `CrispPerimeter` · **full `use_mono_ui` monospace** | `SoftOffset` · sans `14.0px` (`PhysicalDetent`) |

All 8 languages support **`Light` / `Dark` / `OLED`** (OLED strictly enforces `#000000` `Opaque`), **8 curated HCT seeds (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal`, `Phosphor`, `Celadon`) + live Custom `#RRGGBB` Hex Seed**, **`Compact` / `Standard` / `Comfortable`** density, and **`System` / `Reduce` / `Allow`** Reduced Motion — guarded by **312 automated WCAG/OLED proofs** (**192** built-in `8×8×3` + **120** extreme custom hex `8×5×3`), **192/192 `FocusRingSpec` (`>= 3.0:1`)** proofs, and worst-case 6-tier breathing `Atmosphere` DWM compositing proofs.

### General-Purpose Core Kit, Accessibility & Agent-Native Superset (`norel_ui` + `norel_design`)

All primitives and heavy wrappers adapt automatically to all 8 design languages and custom `DesignPresetBuilder` styles via `StyleSpec` tokens (zero `PresetId` checks, zero new differentiation-enum variants, zero permanent `FastRoundedClip`, `0.00%` settled idle CPU):

- **Keyboard-Only Focus & AccessKit UIA (`a11y_focus.rs`)**: 6 pure-token `FocusRingKind` paradigms (including 1px surface-gapped `CrispPerimeter`) bound strictly to `.focus_visible` (zero ring on mouse clicks), roving Arrow/Home/End + Enter/Space/Escape navigation (including Dock `TabList("Panels")` focus-preserving roving and `NorelRating` `Role::Slider`) and full AccessKit roles (`Button`, `Switch`, `CheckBox`, `RadioGroup`/`RadioButton`, `SpinButton`, `Slider`, `ComboBox`, `TabList`/`Tab`, `Navigation`, `Menu`/`MenuItem`/`MenuItemCheckBox`, `Document`, `ListItem`, `Link`, `A11yDisabledExt`) — verified live via Windows 11 UIA (**105–218 UIA descendants** across `Layout`, `Controls`, and `Lists`).
- **Agent-Native Registry & `norel.toml` Contract (`registry/` & `contract/`)**: **80-entry** `ComponentRegistry` (`search`, `by_category`, `for_studio_page`, JSON export + **80/80** CI compile-checked & drift-guarded verbatim snippets in `registry_snippets*.rs` + `doc_snippets.rs`), headless `norel registry` / `norel contract` CLI, zero-dependency `norel.toml` `DesignContract` parser / canonical formatter / bidirectional preset round-trip / 15-rule validator (`E001–I051`), reference [docs/examples/norel.toml](docs/examples/norel.toml) (`reference_contract.rs` byte-identical & 0-warning PASS), root [AGENTS.md](AGENTS.md), and [docs/agent/norel-ui-skill.md](docs/agent/norel-ui-skill.md).

- **App Launch, Forms, Async & Desktop Infra**: `NorelApp` (zero-boilerplate desktop launcher with `.on_setup`, `.on_window_opened`, `.persist_window_state(...)` multi-monitor geometry recall, and `.follow_system_theme(...)`), `FormState<T>` / `FormCore<T>` (two-way IME/cursor-safe typed bindings for Text/Number/Optional/Password/Multiline/Select/Date/Checkbox/Switch/Radio/Slider + sync/async debounced latest-wins validation), `RecordCoordinator<K, T>` (composable master-detail workflow over `FilteredListModel` + `FormState` + `SelectionGuard` + `open_unsaved_changes_dialog`), `ResourceState<T>` / `PagedResourceState<T>` (runtime-agnostic async resource & pagination state), `CommandHub` (scoped shortcuts + conflict detection + MRU palette), `install_window_close_guard` / `force_close_window`, `NorelWindowRegistry` / `open_norel_window`, `desktop::i18n` (`set_ui_locale` / `NorelLocaleStrings`), `NorelFileDialog` (`open_file_filtered` / `open_files_filtered` / `save_file` / `reveal_in_explorer`), `NorelFileDropZone`, `DraftController<T>` + `FieldErrors`/`FormValidate`, `NorelMasterDetail` + `NorelDirtyBar::from_form`, `SettingsSchema` / `DynamicSettingsModel`, `NorelListRow`/`NorelButton` implementing upstream `Selectable` & `Disableable`, `NorelRoot` (auto-chrome `open_dialog`/`open_sheet`/`push_toast`), `NorelScopeBox`, `NorelDockSkin` / `NorelDockFrame`, `NorelSurface`, `NorelTitlebar`, `NorelNavRail`, `NorelToolbar`, `NorelStatusBar`, `NorelInsetFrame`, `NorelSplitLayout`, `NorelFeedbackLayer`, `NorelStableSlot`, `NorelExpand`, `NorelSmoothScroll`, `NorelDrawerReveal`.
- **Overlays, Menus & Pickers**: `NorelDialog`, `NorelSheet` (with `norel_sheet_leading_edge` 2px Swiss bar), `NorelPopover` (universal `TriggerBox`, zero `paint_path`), `NorelHoverCard` (`Overflow::Visible` shadow-safe popover chrome), `NorelTooltip`, `NorelDropdownMenu` / `NorelMenuItem`, `NorelSelect<D>`, `NorelCombobox<D>`, `NorelCommandPalette` (`0.00%` scroll bleed).
- **Actions, Navigation, Date/Time, Color & Forms**: `NorelButton`, `NorelSegmentedControl`, `NorelTabs` (`Auto` / `Underline` / `Pill` / `Segmented` / `Editorial`), `NorelPagination` (optically centered `IconName::Ellipsis`), `NorelBreadcrumb`, `NorelSwitch`, `NorelField`, `NorelCheckbox` (checked / indeterminate), `NorelRadioGroup`, `NorelInputFrame`, `NorelTextareaFrame` (IME-preserving), `NorelStepper` (`NorelStableSlot`-stabilized), `NorelCalendarFrame`, `NorelDatePicker`, `NorelTimeField`, `NorelColorPicker` (recessed swatch + mono hex + optional WCAG contrast pill), `NorelRating` (`Role::Slider` + keyboard nav).
- **Data Views, Diff, Charts & Feedback**: `NorelDiffFrame` (Split & Unified, `fill_height`, forced `.syntax_highlight(false)` -> `0` `syntect`), `NorelAccordion` (forced `.bordered(false)`), `NorelTableFrame` (`DataTable::bordered(false)`), `NorelTreeFrame`, `NorelChartCard` / `NorelChartLegendItem` (`active_chart_palette`), `NorelBadge` (6 semantic variants + dots/icons), `NorelChip` (multi-select + removable), `NorelProgress` (Linear + hybrid SDF/Slug GPU Bézier Circular ring + permille spring transitions), `NorelDivider` (Horizontal/Vertical, Solid + GPU-quad Dashed + Labeled), `NorelCallout` (5 tones + action/close), `NorelAvatar`, `NorelListRow`, `NorelKbd`, `NorelSkeleton` (static-default), `NorelEmptyState`, plus curated `syntect`-free `gpui-component 0.13` superset re-exports (`Chart` 7 types, `plot`, `Calendar`/`DatePicker`/`TimeField`, `Dock`, `Diff`, `ColorPicker`, `HoverCard`, `Pagination`, `Rating`, `Carousel`, `Collapsible`, `Clipboard`, `DescriptionList`).

### Five Caller-Driven Production Patterns (`foundation/norel-ui/src/patterns/`)

The five patterns accept host data and callbacks. Use the constructors below for applications. The optional `demo-data` feature keeps legacy samples available to Studio and existing users. See the [host data guide](docs/modules/10-slice5-workspace.md) for update and persistence semantics.

1. **`MiniWorkbench`** — `::demo` / `::with_entries(Vec<DiagnosticEntry>)`, `.set_entries` / `.with_labels` / `.on_select` / `.on_change`; 10k-row virtualized `uniform_list`, live IME filter, `NorelTabs` filters, resizable inspector (`Detail` sheet `< 680px`), `NorelRoot` Dialog/Sheet/Toast workflows.
2. **`SettingsPattern`** — `SettingsModel::with_values`, `::demo` / `::with_model`, `.on_change` / `.on_apply` / `.on_apply_request` / `.set_model`; 4 categories, 12 editable settings, bilingual search, bottom `NorelExpand` commit bar + zero-shift `NorelStableSlot` dirty pills, narrow `NorelTabs` `< 680px`.
3. **`FileBrowserPattern`** — `FileBrowserModel::from_nodes`, `::demo` / `::with_model`, `.on_select` / `.set_model`; 204-entry example tree, wrapping breadcrumbs, multi-column sorting, virtualized inset list, collapsible source preview (`Preview` sheet `< 680px`).
4. **`ChatAgentPattern`** — `ChatAgentModel::from_threads`, `::demo` / `::with_model`, `.on_submit` / `.on_send` / `.on_select_thread`; per-thread streaming, cancellation, collapsible threads (`Threads` sheet `< 680px`), 6-`CardStyle` user/assistant surfaces, `NorelExpand` tool traces, clipboard code cards, Enter-to-send composer.
5. **`KnowledgePattern`** — `KnowledgeModel::from_docs`, `::demo` / `::with_model`, `.on_select` / `.on_change` / `.set_model`; bilingual notebook tree (`Notes` sheet `< 680px`), `680px` reading canvas with Callout & interactive checklists, live `Read`/`Edit` Markdown sync, collapsible TOC (`>= 960px`).

---

## Native documents, code and graphs

| Public API | Use it for | Studio |
| --- | --- | --- |
| `NorelMarkdown`, `MarkdownState` | Selectable text, tables, task callbacks, code copy, streamed replies | `--page markdown` |
| [`NorelCodeEditor`, `CodeLanguage`](docs/modules/12-slice7-code-editor.md) | Incremental syntax highlighting, code folding, text zoom, occurrence highlights, line edits, search/replace and save events | `--page editor` |
| `NorelCanvas`, `CanvasViewport` | World coordinates, cursor-centered zoom, pan and culling | `--page graph` |
| `NorelNodeEditor`, `GraphDocument` | Named ports, custom node content, validated links, undo and JSON snapshots | `--page graph` |

Use `cargo run -p norel-studio -- --check-renderers` on a desktop to test native editor input, canvas gestures and incremental Markdown. The host owns document storage and graph execution. See the [integration guide](docs/modules/11-slice6-rendering.md).

## Quick Start

### Prerequisites

- **Rust** stable toolchain supporting **Edition 2024** (Rust 1.85+; verified on `rustc 1.100.1`)
- **Windows 10/11 (MSVC)** for full native desktop execution of `norel-studio` (macOS, Linux & Android targets verify `norel-design` pure-Rust portability)

### Run Standalone `norel-ui` Examples (`NorelApp`, 7 Examples)

```bash
# Minimal 8-language desktop app + Ctrl/Cmd+K command palette
cargo run -p norel-ui --example hello_norel

# Custom style ("Studio Amber") via DesignPresetBuilder + ContrastReport + nested NorelScopeBox split
cargo run -p norel-ui --example custom_brand_theme

# Full 8-language Dialog, Sheet, Popover, Menu, Select, DataTable, Tree & HCT Charts
cargo run -p norel-ui --example data_and_overlays

# Heavy desktop workspace: NorelDockSkin/Frame, NorelDiffFrame, DatePicker, TimeField, ColorPicker, Pagination & Rating
cargo run -p norel-ui --example desktop_workspace

# Full Contacts CRUD: FormState + RecordCoordinator + async validation + retry + JSON store + close guard
cargo run -p norel-ui --example contacts_crud

# Simulated Device Monitor: real-time telemetry charts + ResourceState + PagedResourceState + typed config form
cargo run -p norel-ui --example device_monitor

# Pro Workbench: NorelNavRail + dockable NorelWorkspace + multi-tab NorelCodeEditor + CommandHub + live settings
cargo run -p norel-ui --example pro_workbench
```

### Run Norel Studio

```bash
# Default backend (gpui-fast) — Release build recommended
cargo run --release -p norel-studio

# Explore the 8 design languages, curated seeds, Code & Contract drawer, and headless CLI exports
cargo run --release -p norel-studio -- --preset terminal --theme dark --page controls
cargo run --release -p norel-studio -- --preset ceramic --theme light --page controls --open-export --export-view toml
cargo run --release -p norel-studio -- --preset swiss --theme light --page controls
cargo run --release -p norel-studio -- --preset tactile --seed signal --page controls
cargo run --release -p norel-studio -- --preset atmosphere --theme dark --backdrop mica --page controls
cargo run --release -p norel-studio -- --preset tonal --theme dark --page workbench --open-palette

# Headless Agent-Native CLI exports (exit 0, no window spawned)
cargo run --release -p norel-studio -- --export-registry target/registry.json
cargo run --release -p norel-studio -- --export-contract target/norel.toml --preset ceramic

# Alternative GPUI backend (gpui-pre) — mutually exclusive feature flag
cargo run --release -p norel-studio --no-default-features --features backend-gpui-pre
```

> **Windows tip**: If your local clone directory contains spaces, create a gitignored `.cargo/config.toml` pointing `[build] target-dir` to a space-free path so Windows C/C++ build scripts execute reliably.

### Run Checks & Tests

```bash
# Formatting, strict Clippy (-D warnings, forbid unsafe, deny unwrap/expect), and full tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Dual-backend verification (backend-gpui-pre)
cargo clippy -p norel-ui -p norel-studio --no-default-features --features backend-gpui-pre --all-targets -- -D warnings
cargo test -p norel-ui -p norel-studio --no-default-features --features backend-gpui-pre

# Windows full 17-gate workspace audit (includes dual-backend --examples, contacts CRUD state tests on both backends, zero syntect, SPDX license check, 4-target core check)
pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend
```

---

## Historical engineering metrics through Slice 4B

Verified on **Windows 11** Release LTO builds (`44.35 MiB` `norel-studio.exe`, `31.76 MiB` `desktop_workspace.exe`, PE32+ `8 MiB` stack reserve) using [`tools/bench_windows.ps1`](tools/README.md), [`tools/bench_resize.ps1`](tools/README.md), and [`tools/stress_phase2.ps1`](tools/README.md) (full tables in [docs/modules/09-slice4b-heavy-desktop.md](docs/modules/09-slice4b-heavy-desktop.md), [docs/modules/08-slice4-agent-a11y-styles.md](docs/modules/08-slice4-agent-a11y-styles.md) & [docs/modules/07-slice3-superset-ui-library.md](docs/modules/07-slice3-superset-ui-library.md)):

| Metric | `gpui-fast` (Default) | `gpui-pre` (Alt) | Gate |
| --- | --- | --- | --- |
| **Private Working Set** (RTX 4060 dGPU) | **22.89 – 27.71 MiB** *(core)* · **35.08 MiB** *(DataTable + Tree + 3 Charts)* | **20.80 – 23.82 MiB** *(Phase 3)* | Flat, 0 leak |
| **Settled Idle CPU** (Dock / Diff / Controls / Drawers) | **0.00%** across all 6 Slice 4B pairs (`terminal/dark` & `ceramic/light` × `controls`/`lists`/`layout`) | **0.033% / 0.268%** *(Phase 3)* | `< 1.0%` |
| **Modal Drag-Resize Cadence** (120 Hz display) | **100 – 105 Hz** sync paint | Baseline (~64 Hz) | Smooth, 0 flash |
| **Overlay & Palette Scroll Bleed-Through** (10k list) | **0.000%** (`Sheet`, `Dialog`, `NorelCommandPalette`) | **0.0%** (`Sheet` & `Dialog`) | `< 0.5%` |
| **Stress Memory Drift** (`stress_phase2.ps1`, 3 consecutive runs) | **4/4 PASS × 3** (`NavDrift = +0.47 / 0.00 / +0.23 MiB`, `IdleCPU 0%`, `BgCPU 0%`, **0** orphans) | **-1.35 / -0.35 MiB** *(Phase 3)* | `<= +3.0 MiB` |
| **WCAG / FocusRing & Accessibility Proofs** | **192/192** WCAG + **120** custom hex + **192/192** FocusRing & `CrispPerimeter` gap (`>= 3.0:1`) · **105–218** live Win11 UIA nodes | Same pure-Rust proofs + full UIA API parity | Enforced |
| **Agent Registry, Contract & Examples** | **63** registry entries (**27** CI compile-verified snippets) · **0-dep** `norel.toml` (0-warn PASS) · **140/140** tokens · **4/4** examples | **63** entries · `reference_contract` + `registry_snippets` PASS · **4/4** examples | Enforced |
| **Dual-Backend Gates & Workspace Tests** | **17/17** gates · **240/240** tests (`54` design / `145` ui / `41` studio) | **145 + 41** UI+Studio tests · `0` warnings | Enforced |
| **Decoupling & Safety Hygiene** (`248` `.rs` files, all `<= 450` L, max `449` L) | Exact **3** `norel-design` deps, `0` new enum variants, single `backend.rs` seam, `0` `PresetId` in `norel-ui`, `0` `unsafe`/`unwrap`/`syntect`/AGPL | Same | Enforced |

> **Display Adapter Note**: On integrated UMA displays (e.g., `Intel(R) UHD Graphics`, Slice 2 Release `37.17 MB`), D3D11 triple-buffered swapchains and Intel UMD driver pools are accounted inside process `Private WS` (**`52.87 – 55.55 MiB`**, flat `min = avg = peak` with zero leak, vs `21–28 MiB` on discrete RTX 4060 VRAM); see [docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md) 附注 §2 for measurement methodology.

### Transparent Upstream Patch & Quirk Tracking

This workspace tracks **pure upstream `gpui-kit 0.13`** (`gpui-fast 0.1.22` / `gpui-pre 0.3.16`) with **zero `[patch.crates-io]` overrides** (the former `0.1.20` `FastRoundedClip` D3D11 depth-range bug was fixed upstream in `gpui-fast-d3d11 0.1.22` and the temporary `patches/gpui-fast-windows` override has been removed).

- Patch governance archive & removal record: **[docs/PATCHES.md](docs/PATCHES.md)**
- Versioned upstream backend quirks & `backend.rs` isolation boundaries: **[docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md)**

---

## Documentation Index

- **[Slice 8 · Visual snapshots, interaction replay and on-device verification](docs/modules/13-slice8-visual-performance.md)** · [Test matrix](docs/modules/assets/slice8-matrix.csv)
- **[Slice 7 · Reusable code editor](docs/modules/12-slice7-code-editor.md)**
- **[Slice 6 · Markdown, canvas and node editor](docs/modules/11-slice6-rendering.md)**

- **[Slice 5 · Project templates, workspace and host-controlled views](docs/modules/10-slice5-workspace.md)**

- **Product Blueprint & Roadmap**: [docs/SUITE_BLUEPRINT.md](docs/SUITE_BLUEPRINT.md)
- **Timeless Architecture Rules**: [docs/ARCHITECTURE_RULES.md](docs/ARCHITECTURE_RULES.md)
- **Upstream Source Audit**: [docs/UPSTREAM_EVAL.md](docs/UPSTREAM_EVAL.md)
- **Backend Quirks Ledger**: [docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md)
- **Temporary Upstream Patches**: [docs/PATCHES.md](docs/PATCHES.md)
- **Coding Agent Skill Guide**: [docs/agent/norel-ui-skill.md](docs/agent/norel-ui-skill.md)
- **Canonical Design Contract Example**: [docs/examples/norel.toml](docs/examples/norel.toml)
- **Acceptance Report (Slice 4B: Heavy Desktop Kit, 63-Entry Registry & Zero-Drift Runtime)**: [docs/modules/09-slice4b-heavy-desktop.md](docs/modules/09-slice4b-heavy-desktop.md)
- **Slice 4B Frozen Contracts**: [docs/modules/slice4b-heavy-desktop-contracts.md](docs/modules/slice4b-heavy-desktop-contracts.md)
- **Slice 4 Acceptance Report (4A + 4C: Agent Registry, `norel.toml`, A11y & `Terminal`/`Ceramic`)**: [docs/modules/08-slice4-agent-a11y-styles.md](docs/modules/08-slice4-agent-a11y-styles.md)
- **Slice 4 Frozen Contracts**: [docs/modules/slice4-agent-a11y-styles-contracts.md](docs/modules/slice4-agent-a11y-styles-contracts.md)
- **Slice 3 + 3.5 / 3.6 Acceptance Report**: [docs/modules/07-slice3-superset-ui-library.md](docs/modules/07-slice3-superset-ui-library.md)
- **Slice 3 Superset UI Contracts**: [docs/modules/slice3-superset-contracts.md](docs/modules/slice3-superset-contracts.md)
- **Slice 2 Acceptance Report**: [docs/modules/06-slice2-general-ui-library.md](docs/modules/06-slice2-general-ui-library.md)
- **Slice 1 + 1B Acceptance Report**: [docs/modules/05-slice1-ui-completeness.md](docs/modules/05-slice1-ui-completeness.md)
- **Milestone Reports & Frozen Contracts**: [docs/modules/README.md](docs/modules/README.md)
- **Windows Benchmarks & Gate Scripts**: [tools/README.md](tools/README.md)

---

## License

Dual-licensed under either of:

- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
