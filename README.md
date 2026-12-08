# Norel UI

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust: Edition 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)
[![GPUI Dual Backend](https://img.shields.io/badge/gpui-gpui--fast%20%7C%20gpui--pre-6750A4.svg)](foundation/norel-ui/Cargo.toml)

**A native Rust/GPUI design system, general-purpose UI component library, and application infrastructure built for both human engineers and AI agents.**

Norel is a strict, engine-decoupled superset over `gpui-kit 0.12` pairing a zero-UI, four-platform programmable design kernel (`norel-design`) with a GPUI component library (`norel-ui`, isolated behind a single `backend.rs` capability seam with zero `PresetId` widget branching and zero `syntect`) and an interactive three-pane Design System Studio (`norel-studio`) — delivering **6 structurally distinct design languages** (`Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, `Swiss`) plus order-independent **`DesignPresetBuilder` + `ContrastReport`** custom themes, **140/140 `ThemeColor` synchronization**, HCT **`DataPalette`** & `NamedPalette`, 20-axis composable **`NorelScope` / `NorelScopeBox`** (for mixed-mode subtrees in one window), 6-language heavy wrappers (`NorelDialog`, `NorelSheet`, `NorelPopover`, `NorelTooltip`, `NorelDropdownMenu`, `NorelSelect`, `NorelCombobox`, `NorelTableFrame`, `NorelTreeFrame`, `NorelChartCard`), curated `syntect`-free re-exports (`Chart`, `Calendar`, `Dock`, `Diff`), a zero-boilerplate **`NorelApp`** desktop launcher, and 5 caller-driven application patterns at **~21–35 MiB dGPU Private Working Set** and **0.00% settled idle CPU**.

> **中文简介**：Norel 是超越裸 `gpui-kit 0.12` 的严格超集设计系统与原生 Rust / GPUI 通用组件库，包含零 UI 四端可编程设计内核 `norel-design`、经 `backend.rs` 单一能力缝解耦且零 `PresetId` 分支 / 零 `syntect` 的组件库 `norel-ui`，以及 14 页三栏可视化工作台 `norel-studio`。开箱提供 **6 大结构级分化设计语言** + 顺序无关 **`DesignPresetBuilder` / `ContrastReport`** 自定义风格引擎、**140/140 `ThemeColor` 全量投影**、HCT **`DataPalette`** 数据色盘、20 轴可组合 **`NorelScopeBox`** 单窗跨模式嵌套、全套 6 语言重型控件封装（`NorelDialog` / `NorelSheet` / `NorelPopover` / `NorelDropdownMenu` / `NorelSelect` / `NorelCombobox` / `NorelTableFrame` / `NorelTreeFrame` / `NorelChartCard`）、安全策展的 `Chart` / `Calendar` / `Dock` / `Diff` 超集重导出、零样板 **`NorelApp`** 桌面启动器与 5 套调用方数据驱动应用 Patterns；独显实测 `Private Working Set` 约 **21–28 MiB**（含表/树/三图同屏 `35.08 MiB`）、稳态空闲 CPU **0.00%**、拖边缩放 **100+ Hz**。

---

## Showcase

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
| **Norel UI** | Strict `gpui-kit 0.12` superset & programmable design system: 6 structurally distinct `DesignPreset` languages + `DesignPresetBuilder` / `ContrastReport`, 140/140 `ThemeColor` sync, HCT `DataPalette` & `NamedPalette`, 20-axis `NorelScope` / `NorelScopeBox`, single `backend.rs` capability seam, zero `PresetId` widget branching, core primitives + 6-language heavy wrappers (`NorelDialog`, `NorelSheet`, `NorelPopover`, `NorelTooltip`, `NorelDropdownMenu`, `NorelSelect`, `NorelCombobox`, `NorelTableFrame`, `NorelTreeFrame`, `NorelChartCard`), curated `syntect`-free `Chart`/`Calendar`/`Dock`/`Diff` re-exports, `NorelApp` launcher, and 5 caller-driven patterns | [`foundation/`](foundation/README.md) |
| **Norel Studio** | Three-pane native desktop workbench with 6 `ShellLayoutKind` topologies, 14 pages (`4` Foundations incl. Live Custom Theme Mixer, Nested `NorelScope` Split & HCT Palette Strip / `5` Components incl. 6-language Overlays, `DataTable`, `Tree` & 3 live HCT Charts / `5` Patterns), global `Ctrl/Cmd+K` command palette (`45` bilingual commands), live Inspector, and JSON / compilable Rust export | [`apps/norel-studio`](apps/README.md) |
| **Norel Registry** *(Roadmap — Phase 4)* | Structured component & pattern catalog, project-level Design Contracts (`norel.toml` / `DESIGN.md`), compilable examples, and automated verification for humans & AI agents | [`docs/`](docs/SUITE_BLUEPRINT.md) |

### Workspace Crate Map

```text
apps/norel-studio          Three-pane native Design System Studio + deterministic CLI anchors
  ↓
foundation/norel-ui        Strict gpui-kit 0.12 superset (140/140 sync, NorelApp, single backend.rs seam; 0 syntect)
  ↓
foundation/norel-design    Zero-UI programmable pure-Rust design kernel (Win / macOS / Linux / Android clean check)
```

- **`foundation/norel-design`** — Pure Rust (`#![forbid(unsafe_code)]`, only `material-colors 0.5`, `serde`, `serde_json`; zero GPUI or OS FFI). Provides 6 structurally distinct presets (`Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, `Swiss`), 6 curated seeds (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal #E85D04`) + Custom Hex, order-independent `DesignPresetBuilder` (`DesignPreset::custom` / `builder`) + `ContrastReport` (`WCAG AAA/AA/Data`), `BorderStyle` (5 structural paradigms), HCT `DataPalette` (8 categorical series `>= 3.0:1` + `>= 90°` adjacent hue spread + `bullish`/`bearish`/`grid`) & `NamedPalette` (6 base+light pairs), 20-axis composable `NorelScope` (`from_preset`, `merge`, `apply_to_preset`), `MotionSpec`, `FeedbackSpec`, `InteractionPolicy`, `PlatformCapabilities::windows_runtime`, `DesignConfig` JSON/Rust export, logical `keymap`, and `pane` workspace intents.
- **`foundation/norel-ui`** — Strict `gpui-kit 0.12` superset isolating all `backend-gpui-*` differences behind a single internal `backend.rs` capability seam with **zero `PresetId` widget branching** and **zero `syntect`**. Synchronizes **140/140 `ThemeColor`** fields (`theme_colors.rs` + `NorelDataPalette` / `active_chart_palette`, plus `notification.margins.top` & `list.active_highlight`), provides honest subtree scoping (`NorelScopeBox`, `resolve_scoped_preset`, `scoped_surface_bg`, `scoped_heading_font`), exports the full 6-language core kit + heavy component wrappers (`NorelDialog`, `NorelSheet` with `norel_sheet_leading_edge`, `NorelPopover` with universal `TriggerBox` and zero `paint_path`, `NorelTooltip`, `NorelDropdownMenu`/`NorelMenuItem`, `NorelSelect`/`NorelCombobox`, `NorelTableFrame`, `NorelTreeFrame`, `NorelChartCard`), curated `syntect`-free upstream re-exports (`Chart`, `plot`, `Calendar`/`DatePicker`/`TimeField`, `Dock`, `Diff`, `ColorPicker`, `HoverCard`, `Pagination`, `Rating`, `Carousel`, `Collapsible`, `Clipboard`, `DescriptionList`), zero-boilerplate `NorelApp` desktop launcher (with Win11 MSVC ComCtl32 v6 manifest embedding for examples), 3 standalone examples, and 5 caller-driven patterns.
- **`apps/norel-studio`** — Hosts all 6 layout topologies across 14 lazily initialized Studio pages (including Live Custom Theme Mixer + `ContrastReport`, Dark Tactile / Light Paper Nested `NorelScope` Split, HCT Data & Named Palette swatch strip, `NorelScope`-backed 6-preset comparison cards, upgraded 6-language Overlays, real `DataTable` + `Tree` + `AreaChart` / `BarChart` / `CandlestickChart`, and 5 Patterns), global `Ctrl/Cmd+K` palette (`45` bilingual commands), collapsible Inspector, and deterministic CLI anchors.

---

## Design Languages, Core Kit & Production Patterns

### Six Structurally Distinct Design Languages

| Dimension | `Precision` | `Tonal` | `Paper` | `Atmosphere` | **`Tactile`** | **`Swiss`** |
| --- | --- | --- | --- | --- | --- | --- |
| **Aesthetic & Defaults** | IDE / pro tools · `Dark` · `Cobalt` · `Compact` | Material You · `Dark` · `Indigo` · `Standard` | Editorial reading · `Light` · `Terracotta` · `Comfortable` | Translucent glass · `Dark` · `Sage` · `Mica` | Anodized hardware · `Light` · **`Signal`** (`#E85D04`) · `Standard` | Swiss grid / neo-brutalist · `Light` · `Rose` · `Standard` |
| **Shell & Nav** | `DockedGrid` (`0px`) · `ExpandedSidebar` (`2px` tick) | `TonalBlocks` (`20px` cutout) · `80px` `TonalNavRail` | `EditorialCanvas` (`820px`) · zero-box `EditorialNav` | `FloatingIsland` (`8px` gap) · Mica `FloatingGlassRail` | `HardwareChassis` (`6px` seam) · `HardwareRail` (well + `6px` LED) | `SwissGrid` (`2px` ink rules) · `GridIndex` (`01..14` + inverted block) |
| **Surfaces & Cards** | `HairlineBox` (`6px`, `1px` border) | `BorderlessTonal` (`20px`, 5-level HCT) | `EditorialRule` (top/bottom `1px` rules, `#FAF7F1`) | `SpecularGlass` (`14px`, 6-tier Mica `16–78%` + `1px` rim) | `BeveledChassis` (`8px`, `1px` aluminum top rim + `2px` chamfer) | `HardOffsetCard` (`0px`, `2px` ink border + `3px` zero-blur `HardOffset`) |
| **Controls & Inputs** | `SharpOutlined` · `CrispBox` · `MechanicalCompact` | `TonalPill` (`999px`) · `FilledPill` · `MaterialElastic` | `InkStamp` · `UnderlineRule` · `EditorialInk` | `FrostedGlass` · `GlassField` · `FrostedGlass` | `RaisedKeycap` (`2px` lip) · `RecessedWell` · `HardwareRocker` (LED) | `HardOffsetBlock` (`3px` shadow) · `BoldGridBox` · `BrutalistToggle` |
| **Interaction & Type** | `MechanicalCrisp` · sans `12.5px` (`32px` bar) | `ElasticRipple` · sans `13.5px` (`42px` bar) | `InkCrossFade` · **Georgia/New York serif** (`44px` masthead) | `SpecularSpotlight` (18-ring SDF) · sans `13.5px` (`40px` bar) | `PhysicalDetent` (`0%` idle) · sans `13.0px` (`38px` bar) | `HardOffsetPress` (`0%` idle) · bold display `24px` (`40px` `2px`-ruled bar) |

All 6 languages support **`Light` / `Dark` / `OLED`** (OLED strictly enforces `#000000` `Opaque`), **6 curated HCT seeds (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose`, `Signal`) + live Custom `#RRGGBB` Hex Seed**, **`Compact` / `Standard` / `Comfortable`** density, and **`System` / `Reduce` / `Allow`** Reduced Motion — guarded by **198 automated WCAG/OLED proofs** (`108` built-in `6×6×3` + `90` extreme custom hex `6×5×3`) plus worst-case 6-tier breathing `Atmosphere` DWM compositing proofs.

### General-Purpose Core Kit & Superset Heavy Wrappers (`norel_ui`)

All primitives and heavy wrappers adapt automatically to all 6 design languages and custom `DesignPresetBuilder` styles via `StyleSpec` tokens (zero `PresetId` checks, zero permanent `FastRoundedClip`, `0.00%` settled idle CPU):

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

# Explore the 6 design languages, Signal seed, core component kits, backdrops, and command palette
cargo run --release -p norel-studio -- --preset tactile --seed signal --page controls
cargo run --release -p norel-studio -- --preset swiss --theme light --page controls
cargo run --release -p norel-studio -- --preset swiss --theme light --page lists
cargo run --release -p norel-studio -- --preset tactile --theme dark --page materials
cargo run --release -p norel-studio -- --preset atmosphere --theme dark --backdrop mica --page controls
cargo run --release -p norel-studio -- --preset paper --page overlays
cargo run --release -p norel-studio -- --preset tonal --theme dark --page workbench --open-palette
cargo run --release -p norel-studio -- --preset tonal --theme dark --seed #0D9488 --page colors
cargo run --release -p norel-studio -- --preset precision --seed cobalt --theme dark --page files --inspector closed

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

Verified on **Windows 11** Release LTO builds using [`tools/bench_windows.ps1`](tools/README.md), [`tools/bench_resize.ps1`](tools/README.md), and [`tools/stress_phase2.ps1`](tools/README.md) (full tables in [docs/modules/07-slice3-superset-ui-library.md](docs/modules/07-slice3-superset-ui-library.md), [docs/modules/06-slice2-general-ui-library.md](docs/modules/06-slice2-general-ui-library.md) & [docs/modules/05-slice1-ui-completeness.md](docs/modules/05-slice1-ui-completeness.md)):

| Metric | `gpui-fast` (Default) | `gpui-pre` (Alt) | Gate |
| --- | --- | --- | --- |
| **Private Working Set** (RTX 4060 dGPU) | **22.89 – 27.71 MiB** *(core)* · **35.08 MiB** *(DataTable + Tree + 3 Charts)* | **20.80 – 23.82 MiB** *(Phase 3)* | Flat, 0 leak |
| **Settled Idle / Charts / Spotlight CPU** | **0.00%** (`0.00 ms / 5.00 s` w/ DataTable + Tree + 3 Charts; **0.0000%** post-motion) · **0.00%** stress | **0.033% / 0.268%** *(Phase 3)* | `< 1.0%` |
| **Modal Drag-Resize Cadence** (120 Hz display) | **100 – 105 Hz** sync paint | Baseline (~64 Hz) | Smooth, 0 flash |
| **Overlay & Palette Scroll Bleed-Through** (10k list) | **0.000%** (`Sheet`, `Dialog`, `NorelCommandPalette`) | **0.0%** (`Sheet` & `Dialog`) | `< 0.5%` |
| **Stress Memory Drift** (`stress_phase2.ps1`, Slice 3.6) | **+0.26 / +0.01 MiB** *(Motion / Nav)* · **0** orphans | **-1.35 / -0.35 MiB** *(Phase 3)* | `<= +3.0 MiB` |
| **Theme Synchronization & Standalone Examples** | **140/140** `ThemeColor` tokens (exhaustive sentinel) · **3/3** examples (`0` `0xC0000139`) | **140/140** tokens · **3/3** examples check | Enforced |
| **Dual-Backend Gates & Workspace Tests** | **17/17** gates · **178/178** tests (`34` design / `117` ui / `27` studio) | **117 + 27** UI+Studio tests · `0` warnings | Enforced |
| **Decoupling & Safety Hygiene** (`195` `.rs` files, all `<= 450` L) | **0 orphans**, single `backend.rs` seam, `0` `PresetId` in `norel-ui`, `0` `unsafe`/`unwrap`/`syntect`/AGPL, slim scrollbars | Same | Enforced |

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
- **Latest Acceptance Report (Slice 3 + 3.5 / 3.6 Craftsmanship & Motion)**: [docs/modules/07-slice3-superset-ui-library.md](docs/modules/07-slice3-superset-ui-library.md)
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
