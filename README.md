# Norel UI

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust: Edition 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)
[![GPUI Dual Backend](https://img.shields.io/badge/gpui-gpui--fast%20%7C%20gpui--pre-6750A4.svg)](foundation/norel-ui/Cargo.toml)

**A native Rust/GPUI design system, general-purpose UI component library, and application infrastructure built for both human engineers and AI agents.**

Norel is a strict, engine-decoupled superset over `gpui-kit 0.12` pairing a zero-UI, four-platform programmable design kernel (`norel-design`, exact 3 external crates) with a GPUI component library (`norel-ui`, isolated behind a single `backend.rs` capability seam with zero `PresetId` widget branching and zero `syntect`) and an interactive three-pane Design System Studio (`norel-studio`) — delivering **8 structurally distinct design languages** (`Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, `Swiss`, `Terminal`, `Ceramic`) with **8 curated HCT seeds** (`+ Phosphor`, `+ Celadon`), order-independent **`DesignPresetBuilder` + `ContrastReport`**, **140/140 `ThemeColor` synchronization**, HCT **`DataPalette`** & `NamedPalette`, 21-axis composable **`NorelScope` / `NorelScopeBox`**, keyboard-only **6-paradigm focus rings + full keyboard navigation & AccessKit UIA semantics** across 11 interactive widgets, an **Agent-Native 53-entry `ComponentRegistry` + zero-dependency `norel.toml` `DesignContract`** with unified Studio `Code & Contract` drawer and headless CLI export, 8-language heavy wrappers (`NorelDialog`, `NorelSheet`, `NorelPopover`, `NorelTooltip`, `NorelDropdownMenu`, `NorelSelect`, `NorelCombobox`, `NorelTableFrame`, `NorelTreeFrame`, `NorelChartCard`), curated `syntect`-free re-exports (`Chart`, `Calendar`, `Dock`, `Diff`), a zero-boilerplate **`NorelApp`** launcher, and 5 caller-driven patterns at **~21–35 MiB dGPU Private Working Set** and **0.00% settled idle CPU**.

> **中文简介**：Norel 是超越裸 `gpui-kit 0.12` 的严格超集设计系统与原生 Rust / GPUI 通用组件库，包含仅 3 个外部依赖的零 UI 四端设计内核 `norel-design`、经 `backend.rs` 单一能力缝解耦且零 `PresetId` 分支 / 零 `syntect` 的组件库 `norel-ui`，以及 14 页三栏可视化工作台 `norel-studio`。开箱提供 **8 大结构级分化设计语言**（新增全等宽 `Terminal` + 柔光雕塑 `Ceramic`）与 **8 策展 HCT 种子**（新增 `Phosphor` / `Celadon`）、顺序无关 **`DesignPresetBuilder` / `ContrastReport`**、**140/140 `ThemeColor` 全量投影**、HCT **`DataPalette`**、21 轴可组合 **`NorelScopeBox`**、6 态纯 Token **仅键盘焦点环与 11 控件键盘导航 / AccessKit UIA 无障碍**、面向编码 Agent 的 **53 项 CI 验真 `ComponentRegistry` + 零依赖 `norel.toml` `DesignContract` + `docs/agent/norel-ui-skill.md`**、统一 **`Code & Contract` 右侧抽屉与无头 CLI 导出**、全套 8 语言重型控件封装、安全策展的 `Chart` / `Calendar` / `Dock` / `Diff` 重导出、零样板 **`NorelApp`** 启动器与 5 套数据驱动 Patterns；独显实测 `Private Working Set` 约 **21–35 MiB**、稳态空闲 CPU **0.00%**、拖边缩放 **100+ Hz**。

---

## Showcase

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
| **Norel UI** | Strict `gpui-kit 0.12` superset & programmable design system: **8** structurally distinct `DesignPreset` languages (`+ Terminal`, `+ Ceramic`) + `DesignPresetBuilder` / `ContrastReport`, 140/140 `ThemeColor` sync, HCT `DataPalette` & `NamedPalette`, 21-axis `NorelScope` / `NorelScopeBox`, 6-paradigm keyboard-only `FocusRingKind` + full keyboard nav & AccessKit UIA roles across 11 interactive widgets, single `backend.rs` capability seam, zero `PresetId` widget branching, core primitives + heavy wrappers, curated `syntect`-free `Chart`/`Calendar`/`Dock`/`Diff` re-exports, `NorelApp` launcher, and 5 caller-driven patterns | [`foundation/`](foundation/README.md) |
| **Norel Studio** | Three-pane native desktop workbench with 6 `ShellLayoutKind` topologies across 8 design languages (1180px bar + narrow 8-preset `NorelDropdownMenu`, 4×2 Inspector + single-row 8 seed swatches), 14 pages, global `Ctrl/Cmd+K` command palette (`51` bilingual commands), unified `Customize \| Code & Contract` drawer (`Rust \| Props & A11y \| norel.toml \| JSON`, `Ctrl/Cmd+Shift+E`), and headless CLI `--export-registry` / `--export-contract` | [`apps/norel-studio`](apps/README.md) |
| **Norel Registry & Contracts** | Agent-Native 53-entry `ComponentRegistry` (with 17 CI compile-checked & drift-guarded verbatim snippets), zero-dependency `norel.toml` `DesignContract` parser / canonical formatter / 15-rule validator (`E001–I051`), verified reference contract ([`docs/examples/norel.toml`](docs/examples/norel.toml)), and coding-agent guide ([`docs/agent/norel-ui-skill.md`](docs/agent/norel-ui-skill.md)) | [`docs/agent/norel-ui-skill.md`](docs/agent/norel-ui-skill.md) |

### Workspace Crate Map

```text
apps/norel-studio          Three-pane native Design System Studio + deterministic CLI anchors
  ↓
foundation/norel-ui        Strict gpui-kit 0.12 superset (140/140 sync, NorelApp, single backend.rs seam; 0 syntect)
  ↓
foundation/norel-design    Zero-UI programmable pure-Rust design kernel (Win / macOS / Linux / Android clean check)
```

- **`foundation/norel-design`** — Pure Rust (`#![forbid(unsafe_code)]`, **exact 3 crates**: `material-colors 0.5`, `serde`, `serde_json`; zero GPUI, `toml`, or OS FFI). Provides **8 structurally distinct presets** (`Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, `Swiss`, `Terminal`, `Ceramic`), **8 curated seeds** (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal #E85D04`, `Phosphor #16A34A`, `Celadon #2E8B7A`) + Custom Hex, `ShadowElevation::SoftSculpted`, `StyleSpec::use_mono_ui`, 6-paradigm `FocusRingKind` / `FocusRingSpec`, order-independent `DesignPresetBuilder` + `ContrastReport`, `BorderStyle`, HCT `DataPalette` & `NamedPalette`, 21-axis composable `NorelScope`, 53-entry `ComponentRegistry`, zero-dependency `norel.toml` `DesignContract` parser / canonical formatter / 15-rule validator (`E001–I051`), `PlatformCapabilities`, logical `keymap`, and `pane` workspace intents.
- **`foundation/norel-ui`** — Strict `gpui-kit 0.12` superset isolating all `backend-gpui-*` differences behind a single internal `backend.rs` capability seam with **zero `PresetId` widget branching**, **zero direct `accesskit` dep**, and **zero `syntect`**. Synchronizes **140/140 `ThemeColor`** fields + `use_mono_ui` font projection + `SoftSculpted` glaze shadows (`theme_shadows.rs`), delivers keyboard-only `.focus_visible` rings + roving Arrow/Home/End navigation + AccessKit UIA roles across all 11 interactive widgets (`a11y_focus.rs`), provides honest subtree scoping (`NorelScopeBox`), exports the full 8-language core kit + heavy wrappers + curated `syntect`-free upstream re-exports, `NorelApp` desktop launcher, 3 standalone examples, 5 caller-driven patterns, and CI integration tests (`registry_snippets.rs` + `reference_contract.rs`).
- **`apps/norel-studio`** — Hosts all 8 languages across 14 lazily initialized Studio pages, 1180px adaptive preset bar + narrow 8-preset `NorelDropdownMenu` picker, 4×2 Inspector + single-row 8 seed swatches, global `Ctrl/Cmd+K` palette (`51` bilingual commands), unified `Customize | Code & Contract` right drawer (`Rust | Props & A11y | norel.toml | JSON`, `Ctrl/Cmd+Shift+E`, live validation badge & `Copy` toast), and headless CLI `--export-registry` / `--export-contract`.

---

## Design Languages, Core Kit & Production Patterns

### Eight Structurally Distinct Design Languages

| Dimension | `Precision` | `Tonal` | `Paper` | `Atmosphere` | `Tactile` | `Swiss` | **`Terminal`** | **`Ceramic`** |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Aesthetic & Defaults** | IDE / pro tools · `Dark` · `Cobalt` · `Compact` | Material You · `Dark` · `Indigo` · `Standard` | Editorial · `Light` · `Terracotta` · `Comfortable` | Translucent glass · `Dark` · `Sage` · `Mica` | Anodized hardware · `Light` · `Signal` (`#E85D04`) | Swiss grid · `Light` · `Rose` · `Standard` | Monospace studio · `Dark` · **`Phosphor`** (`#16A34A`) · `Compact` | Sculpted stoneware · `Light` · **`Celadon`** (`#2E8B7A`) · `Comfortable` |
| **Shell & Nav** | `DockedGrid` · `ExpandedSidebar` | `TonalBlocks` (`20px`) · `TonalNavRail` | `EditorialCanvas` (`820px`) · `EditorialNav` | `FloatingIsland` (Mica) · `FloatingGlassRail` | `HardwareChassis` · `HardwareRail` (LED) | `SwissGrid` (`2px`) · `GridIndex` (`01..14`) | `DockedGrid` · `GridIndex` (reverse-video `01..14`) | `FloatingIsland` (opaque) · `TonalNavRail` |
| **Surfaces & Shadows** | `HairlineBox` (`6px`) · `None` | `BorderlessTonal` (`20px`) · `Subtle` | `EditorialRule` (`#FAF7F1`) · `None` | `SpecularGlass` (`14px`, 6-tier Mica) · `Floating` | `BeveledChassis` (`8px`, `2px` chamfer) · `Subtle` | `HardOffsetCard` (`0px`, `2px` ink) · `HardOffset` | `HairlineBox` (`0–2px`, phosphor slate) · `None`/`Medium` | `BorderlessTonal` (`16px`, warm stoneware) · **`SoftSculpted`** (glaze) |
| **Controls & Inputs** | `SharpOutlined` · `CrispBox` · `MechanicalCompact` | `TonalPill` · `FilledPill` · `MaterialElastic` | `InkStamp` · `UnderlineRule` · `EditorialInk` | `FrostedGlass` · `GlassField` · `FrostedGlass` | `RaisedKeycap` (`6px`) · `RecessedWell` · `HardwareRocker` | `HardOffsetBlock` · `BoldGridBox` · `BrutalistToggle` | `SharpOutlined` (`2px`) · `CrispBox` · block thumb (`pill=2px`) | `RaisedKeycap` (`12px` glaze) · `RecessedWell` · `MaterialElastic` |
| **Focus Ring & Type** | `CrispPerimeter` · sans `12.5px` | `SoftOffset` · sans `13.5px` | `EditorialInk` · **Georgia/New York serif** | `LuminousHalo` (18-ring SDF) · sans `13.5px` | `HardwareLock` · sans `13.0px` | `InkDouble` (`0`-blur) · bold display `24px` | `CrispPerimeter` · **full `use_mono_ui` monospace** | `SoftOffset` · sans `14.0px` (`PhysicalDetent`) |

All 8 languages support **`Light` / `Dark` / `OLED`** (OLED strictly enforces `#000000` `Opaque`), **8 curated HCT seeds (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal`, `Phosphor`, `Celadon`) + live Custom `#RRGGBB` Hex Seed**, **`Compact` / `Standard` / `Comfortable`** density, and **`System` / `Reduce` / `Allow`** Reduced Motion — guarded by **312 automated WCAG/OLED proofs** (**192** built-in `8×8×3` + **120** extreme custom hex `8×5×3`), **192/192 `FocusRingSpec` (`>= 3.0:1`)** proofs, and worst-case 6-tier breathing `Atmosphere` DWM compositing proofs.

### General-Purpose Core Kit, Accessibility & Agent-Native Superset (`norel_ui` + `norel_design`)

All primitives and heavy wrappers adapt automatically to all 8 design languages and custom `DesignPresetBuilder` styles via `StyleSpec` tokens (zero `PresetId` checks, zero new differentiation-enum variants, zero permanent `FastRoundedClip`, `0.00%` settled idle CPU):

- **Keyboard-Only Focus & AccessKit UIA (`a11y_focus.rs`)**: 6 pure-token `FocusRingKind` paradigms bound strictly to `.focus_visible` (zero ring on mouse clicks), roving Arrow/Home/End + Enter/Space/Escape navigation and full AccessKit roles (`Button`, `Switch`, `CheckBox`, `RadioGroup`/`RadioButton`, `SpinButton`, `TabList`/`Tab`, `Navigation`, `Menu`/`MenuItem`/`MenuItemCheckBox`, `ListItem`, `Link`, `A11yDisabledExt`) across all 11 interactive widgets (verified live via Windows 11 UIA: **108 UIA descendants**).
- **Agent-Native Registry & `norel.toml` Contract (`registry/` & `contract/`)**: 53-entry `ComponentRegistry` (`search`, `by_category`, `for_studio_page`, JSON export + 17 CI compile-checked & drift-guarded verbatim snippets in `registry_snippets.rs`), zero-dependency `norel.toml` `DesignContract` parser / canonical formatter / bidirectional preset round-trip / 15-rule validator (`E001–I051`), reference [docs/examples/norel.toml](docs/examples/norel.toml) (`reference_contract.rs` byte-identical & 0-warning PASS), and [docs/agent/norel-ui-skill.md](docs/agent/norel-ui-skill.md).

- **App Launch, Scoping & Chrome**: `NorelApp` (zero-boilerplate desktop launcher), `NorelRoot` (auto-chrome `open_dialog`/`open_sheet`/`push_toast`), `NorelScopeBox` (mixed-mode subtrees in one window), `NorelSurface`, `NorelTitlebar`, `NorelNavRail`, `NorelToolbar`, `NorelStatusBar`, `NorelInsetFrame`, `NorelSplitLayout`, `NorelFeedbackLayer` (6 interaction signatures including 18-ring zero-banding `SpecularSpotlight`), `NorelStableSlot`, `NorelExpand`, `NorelSmoothScroll` (zero-idle inertia scroll), `NorelDrawerReveal` (overshoot-free spring drawer).
- **Overlays, Menus & Pickers**: `NorelDialog`, `NorelSheet` (with `norel_sheet_leading_edge` 2px Swiss bar), `NorelPopover` (universal `TriggerBox`, zero `paint_path`), `NorelTooltip`, `NorelDropdownMenu` / `NorelMenuItem`, `NorelSelect<D>`, `NorelCombobox<D>`, `NorelCommandPalette` (`0.00%` scroll bleed).
- **Actions, Navigation & Forms**: `NorelButton`, `NorelSegmentedControl`, `NorelTabs` (`Auto` / `Underline` / `Pill` / `Segmented` / `Editorial`), `NorelBreadcrumb`, `NorelSwitch`, `NorelField`, `NorelCheckbox` (checked / indeterminate), `NorelRadioGroup`, `NorelInputFrame`, `NorelTextareaFrame` (IME-preserving), `NorelStepper` (`NorelStableSlot`-stabilized).
- **Data Views, Charts & Feedback**: `NorelTableFrame` (`DataTable::bordered(false)`), `NorelTreeFrame`, `NorelChartCard` / `NorelChartLegendItem` (`active_chart_palette`), `NorelBadge` (6 semantic variants + dots/icons), `NorelChip` (multi-select + removable), `NorelProgress` (Linear + hybrid SDF/Slug GPU Bézier Circular ring + permille spring transitions), `NorelDivider` (Horizontal/Vertical, Solid + GPU-quad Dashed + Labeled), `NorelCallout` (5 tones + action/close), `NorelAvatar`, `NorelListRow`, `NorelKbd`, `NorelSkeleton` (static-default), `NorelEmptyState`, plus curated `syntect`-free `gpui-component 0.12` superset re-exports (`Chart` 7 types, `plot`, `Calendar`/`DatePicker`/`TimeField`, `Dock`, `Diff`, `ColorPicker`, `HoverCard`, `Pagination`, `Rating`, `Carousel`, `Collapsible`, `Clipboard`, `DescriptionList`).

### Five Caller-Driven Production Patterns (`foundation/norel-ui/src/patterns/`)

All 5 patterns export typed public data models, keep `::new` backward-compatible (`::demo`), provide domain-neutral data (zero engine-quirk copy), support caller data injection & callbacks, and fold cleanly down to **`720×520`** (`0px` clipping):

1. **`MiniWorkbench`** — `::demo` / `::with_entries(Vec<DiagnosticEntry>)`, `.on_select` / `.on_change`; 10k-row virtualized `uniform_list`, live IME filter, `NorelTabs` filters, resizable inspector (`Detail` sheet `< 680px`), `NorelRoot` Dialog/Sheet/Toast workflows.
2. **`SettingsPattern`** — `SettingsModel::with_values`, `::demo` / `::with_model`, `.on_change` / `.on_apply`; 4 categories, 12 editable settings, bilingual search, bottom `NorelExpand` commit bar + zero-shift `NorelStableSlot` dirty pills, narrow `NorelTabs` `< 680px`.
3. **`FileBrowserPattern`** — `FileBrowserModel::from_nodes`, `::demo` / `::with_model`, `.on_select`; 204-entry deterministic tree, wrapping breadcrumbs, multi-column sorting, virtualized inset list, collapsible source preview (`Preview` sheet `< 680px`).
4. **`ChatAgentPattern`** — `ChatAgentModel::from_threads`, `::demo` / `::with_model`, `.assistant_name` / `.on_send` / `.on_select_thread`; collapsible threads (`Threads` sheet `< 680px`), 6-`CardStyle` user/assistant surfaces, `NorelExpand` tool traces, clipboard code cards, Enter-to-send composer.
5. **`KnowledgePattern`** — `KnowledgeModel::from_docs`, `::demo` / `::with_model`, `.on_select` / `.on_change`; bilingual notebook tree (`Notes` sheet `< 680px`), `680px` reading canvas with Callout & interactive checklists, live `Read`/`Edit` Markdown sync, collapsible TOC (`>= 960px`).

---

## Quick Start

### Prerequisites

- **Rust** stable toolchain supporting **Edition 2024** (Rust 1.85+; verified on `rustc 1.100.1`)
- **Windows 10/11 (MSVC)** for full native desktop execution of `norel-studio` (macOS, Linux & Android targets verify `norel-design` pure-Rust portability)

### Run Standalone `norel-ui` Examples (`NorelApp`)

```bash
# Minimal 6-language desktop app + Ctrl/Cmd+K command palette
cargo run -p norel-ui --example hello_norel

# Custom 7th style ("Studio Amber") via DesignPresetBuilder + ContrastReport + nested NorelScopeBox split
cargo run -p norel-ui --example custom_brand_theme

# Full 6-language Dialog, Sheet, Popover, Menu, Select, DataTable, Tree & HCT Charts
cargo run -p norel-ui --example data_and_overlays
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

# Windows full 17-gate workspace audit (includes dual-backend --examples, zero syntect, SPDX license check, 4-target core check)
pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend
```

---

## Verified Engineering Metrics

Verified on **Windows 11** Release LTO builds (`40.34 MiB` `norel-studio.exe`) using [`tools/bench_windows.ps1`](tools/README.md), [`tools/bench_resize.ps1`](tools/README.md), and [`tools/stress_phase2.ps1`](tools/README.md) (full tables in [docs/modules/08-slice4-agent-a11y-styles.md](docs/modules/08-slice4-agent-a11y-styles.md), [docs/modules/07-slice3-superset-ui-library.md](docs/modules/07-slice3-superset-ui-library.md) & [docs/modules/06-slice2-general-ui-library.md](docs/modules/06-slice2-general-ui-library.md)):

| Metric | `gpui-fast` (Default) | `gpui-pre` (Alt) | Gate |
| --- | --- | --- | --- |
| **Private Working Set** (RTX 4060 dGPU) | **22.89 – 27.71 MiB** *(core)* · **35.08 MiB** *(DataTable + Tree + 3 Charts)* | **20.80 – 23.82 MiB** *(Phase 3)* | Flat, 0 leak |
| **Settled Idle CPU** (`Code & Contract` / Charts / Spotlight) | **0.00%** (`0.000s / 4.0s` Ceramic TOML & Terminal Rust drawers; `0.00 ms / 5.00 s` w/ 3 Charts) | **0.033% / 0.268%** *(Phase 3)* | `< 1.0%` |
| **Modal Drag-Resize Cadence** (120 Hz display) | **100 – 105 Hz** sync paint | Baseline (~64 Hz) | Smooth, 0 flash |
| **Overlay & Palette Scroll Bleed-Through** (10k list) | **0.000%** (`Sheet`, `Dialog`, `NorelCommandPalette`) | **0.0%** (`Sheet` & `Dialog`) | `< 0.5%` |
| **Stress Memory Drift** (`stress_phase2.ps1`, Slice 4) | **-1.38 / +0.30 MiB** *(Motion / Nav)* · `IdleCPU 0%` · **0** orphans | **-1.35 / -0.35 MiB** *(Phase 3)* | `<= +3.0 MiB` |
| **WCAG / FocusRing & Accessibility Proofs** | **192/192** built-in WCAG + **120** custom hex + **192/192** FocusRing (`>= 3.0:1`) · **108** live Win11 UIA nodes | Same pure-Rust proofs + full UIA API parity | Enforced |
| **Agent Registry, Contract & Examples** | **53** registry entries (`17` CI compile-verified snippets) · **0-dep** `norel.toml` (0-warn PASS) · **140/140** tokens · **3/3** examples | **53** entries · `reference_contract` + `registry_snippets` PASS · **3/3** examples | Enforced |
| **Dual-Backend Gates & Workspace Tests** | **17/17** gates · **219/219** tests (`53` design / `128` ui / `38` studio) | **128 + 38** UI+Studio tests · `0` warnings | Enforced |
| **Decoupling & Safety Hygiene** (`230` `.rs` files, all `<= 450` L) | Exact **3** `norel-design` deps, `0` new enum variants, single `backend.rs` seam, `0` `PresetId` in `norel-ui`, `0` `unsafe`/`unwrap`/`syntect`/AGPL | Same | Enforced |

> **Display Adapter Note**: On integrated UMA displays (e.g., `Intel(R) UHD Graphics`, Slice 2 Release `37.17 MB`), D3D11 triple-buffered swapchains and Intel UMD driver pools are accounted inside process `Private WS` (**`52.87 – 55.55 MiB`**, flat `min = avg = peak` with zero leak, vs `21–28 MiB` on discrete RTX 4060 VRAM); see [docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md) 附注 §2 for measurement methodology.

### Transparent Upstream Patch & Quirk Tracking

This workspace currently carries **one strictly isolated temporary upstream patch** (`patches/gpui-fast-windows`, `Apache-2.0`, `4 files, +159/-13`, wired solely via root `[patch.crates-io]` and excluded from `[workspace.members]`) fixing two `gpui-fast-windows 0.1.20` bugs: a D3D11 depth-range restore bug after `FastRoundedClip` and Win32 modal drag-resize `ResizeBuffers` throttling.

- Full patch rationale, unified diff ([`patches/gpui-fast-windows.patch`](patches/gpui-fast-windows.patch)), and 3-step upstream removal checklist: **[docs/PATCHES.md](docs/PATCHES.md)**
- Versioned upstream backend quirks & `backend.rs` isolation boundaries: **[docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md)**

---

## Documentation Index

- **Product Blueprint & Roadmap**: [docs/SUITE_BLUEPRINT.md](docs/SUITE_BLUEPRINT.md)
- **Timeless Architecture Rules**: [docs/ARCHITECTURE_RULES.md](docs/ARCHITECTURE_RULES.md)
- **Upstream Source Audit**: [docs/UPSTREAM_EVAL.md](docs/UPSTREAM_EVAL.md)
- **Backend Quirks Ledger**: [docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md)
- **Temporary Upstream Patches**: [docs/PATCHES.md](docs/PATCHES.md)
- **Coding Agent Skill Guide**: [docs/agent/norel-ui-skill.md](docs/agent/norel-ui-skill.md)
- **Canonical Design Contract Example**: [docs/examples/norel.toml](docs/examples/norel.toml)
- **Latest Acceptance Report (Slice 4: Agent Registry, `norel.toml`, A11y & `Terminal`/`Ceramic`)**: [docs/modules/08-slice4-agent-a11y-styles.md](docs/modules/08-slice4-agent-a11y-styles.md)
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
