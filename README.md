# Norel UI

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust: Edition 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)
[![GPUI Dual Backend](https://img.shields.io/badge/gpui-gpui--fast%20%7C%20gpui--pre-6750A4.svg)](foundation/norel-ui/Cargo.toml)

**A native Rust/GPUI design system, interaction primitive kit, and application infrastructure built for both human engineers and AI agents.**

Norel pairs a zero-UI, four-platform design kernel (`norel-design`) with a GPU-accelerated GPUI adapter (`norel-ui`) and an interactive three-pane Design System Studio (`norel-studio`) — delivering commercial-grade visual craft, cohesive design presets, analytical spring motion, and production application patterns at **~22–26 MiB Private Working Set** and **0.00% idle CPU**.

> **中文简介**：Norel 是面向人类开发者与 AI Agent 的高品质原生 Rust / GPUI 设计系统与开发基础设施，包含零 UI 四端设计内核 `norel-design`、GPUI 渲染适配与差异化交互原语库 `norel-ui`，以及三栏可视化工作台 `norel-studio`。开箱即用 `Precision`（精密效率工具）与 `Tonal`（Material You HCT 动态五级海拔）双设计语言预设，以及 5 套真实可交互的应用级 Patterns；Windows 11 独显实测 `Private Working Set` 约 **22–26 MiB**、静止与后台 CPU **0.00%**、实测拖边缩放 **100+ Hz**。

---

## Showcase

| Tonal Dark — Settings Pattern (`--preset tonal --seed indigo --theme dark --page settings`) | Precision Dark — File Browser Pattern (`--preset precision --seed cobalt --theme dark --page files`) |
| :---: | :---: |
| ![Norel Studio Settings Pattern (Tonal Dark Indigo)](docs/assets/studio-settings-tonal.png) | ![Norel Studio File Browser Pattern (Precision Dark Cobalt)](docs/assets/studio-files-precision.png) |

| Tonal Dark — Chat & Agent Pattern (`--preset tonal --seed indigo --theme dark --page chat`) | Tonal Light Sage — Knowledge Workspace (`--preset tonal --seed sage --theme light --page knowledge`) |
| :---: | :---: |
| ![Norel Studio Chat & Agent Pattern (Tonal Dark Indigo)](docs/assets/studio-chat-tonal.png) | ![Norel Studio Knowledge Workspace Pattern (Tonal Light Sage)](docs/assets/studio-knowledge-light.png) |

---

## Architecture & Product Pillars

Norel is organized around three cohesive pillars (detailed in [docs/SUITE_BLUEPRINT.md](docs/SUITE_BLUEPRINT.md)):

| Pillar | Purpose | Location |
| --- | --- | --- |
| **Norel UI** | Composable native design system: 8-dimension `DesignPreset`, HCT tonal elevation, analytical springs, micro-feedback primitives, `NorelRoot` overlay lifecycle, and 5 reusable application patterns | [`foundation/`](foundation/README.md) |
| **Norel Studio** | Three-pane native desktop workbench with Foundations / Components / Patterns navigation, live Inspector (preset, 5 curated seeds, Light/Dark/OLED, density, reduced motion), and JSON / compilable Rust export | [`apps/norel-studio`](apps/README.md) |
| **Norel Registry** *(Roadmap — Phase 4)* | Structured component & pattern catalog, project-level Design Contracts (`norel.toml` / `DESIGN.md`), compilable examples, and automated verification for humans & AI agents | [`docs/`](docs/SUITE_BLUEPRINT.md) |

### Workspace Crate Map

```text
apps/norel-studio          Three-pane native Design System Studio + deterministic CLI anchors
  ↓
foundation/norel-ui        GPUI adapter on gpui-kit 0.12 (gpui-fast default | gpui-pre alt; zero syntect)
  ↓
foundation/norel-design    Zero-UI pure-Rust design kernel (Win / macOS / Linux / Android clean check)
```

- **`foundation/norel-design`** — Pure Rust (`#![forbid(unsafe_code)]`, only `material-colors 0.5`, `serde`, `serde_json`; zero GPUI or OS FFI). Provides `StyleSpec` (5-step `SurfaceTokens` + WCAG-verified `ColorRoles`), `MotionSpec`, `FeedbackSpec`, `InteractionPolicy`, `PlatformCapabilities` (including Windows 11 Build `>= 22621` Mica capability with safe `Opaque` fallback), `NorelScope`, `DesignConfig` JSON/Rust export, logical `keymap`, and `pane` workspace intents.
- **`foundation/norel-ui`** — Bridges `DesignPreset` into `gpui-component::Theme` across 6 synchronized channels (`colors`, `tokens`, `radius`, `shadow`, `focus_ring`, native `.SystemUIFont`, `Theme::motion`, and OS `reduce_motion`). Provides `NorelRoot` (real `gpui_base::Root` + scroll-bleed guard), `NorelSurface`, `NorelStableSlot`, layout-driven `NorelNavRail`, `NorelTitlebar`, `NorelFeedbackLayer` (click-origin ink ripple), `NorelSwitch` (built on `gpui_base::Switch` with M3 elastic thumb), `NorelExpand`, and 5 application patterns.
- **`apps/norel-studio`** — Hosts all 11 Studio pages (`3` Foundations + `3` Components + `5` Patterns) with strict lazy initialization, collapsible `276px` Inspector, and deterministic CLI flags for reproducible screenshots and benchmarking.

---

## Design Presets & Production Patterns

### Cohesive Design Presets (`Precision` vs `Tonal`)

| Dimension | `Precision` | `Tonal` |
| --- | --- | --- |
| **Target Apps** | IDEs, Git clients, Terminals, CAD, Agent workbenches | Modern productivity, Notes, Settings, AI & Knowledge tools |
| **Surfaces** | Crisp `1px` `outline_variant` hairlines, high-contrast graphite / paper | Borderless 5-level `material-colors` HCT `Surface Container` ladder (`#000000` in OLED) |
| **Geometry** | Tight radii (`4–8px`), `Compact` default density, `200px` collapsible sidebar | Soft radii (`12–20px`), `Standard` default density, `80px` spring-pill `TonalNavRail` |
| **Motion & Feedback** | Critically damped (`ζ >= 1.0`), snappy zero-overshoot controls | Expressive analytical springs, click-origin ink ripple, elastic `52×30px` `NorelSwitch` |

Both presets support **`Light` / `Dark` / `OLED`**, **5 curated HCT seeds** (`Indigo`, `Cobalt`, `Sage`, `Terracotta`, `Rose` + `Custom`), **`Compact` / `Standard` / `Comfortable`** density, and **`System` / `Reduce` / `Allow`** Reduced Motion — with all 30 preset/seed/mode combinations guarded by automated WCAG contrast tests.

### Five Production Application Patterns (`norel_ui::patterns`)

Every pattern is a real reusable GPUI `Entity` in `foundation/norel-ui/src/patterns/` with responsive folding down to **`720×520`** (`0px` clipping):

1. **`MiniWorkbench`** — 10,000-row virtualized `uniform_list` diagnostic stream, live IME filter, `TabBar::underline()` filters, resizable inspector (`Detail` sheet `< 680px`), `NorelRoot` Dialog/Sheet/Toast workflows.
2. **`SettingsPattern`** — 4 categories (`Appearance`, `Behavior`, `Keybindings`, `Network`), 12 editable settings (`NorelSwitch`, `NorelStableSlot` pills, `Slider`, `Input`), bilingual EN/中文 cross-category search, `NorelExpand` unsaved-changes bar (`Reset` / `Apply`), top underline tabs `< 680px`.
3. **`FileBrowserPattern`** — 204-entry deterministic workspace tree with zero per-row heap churn, clickable wrapping breadcrumbs, live filter, multi-column sorting (`Name` / `Kind` / `Size` / `Modified`), virtualized list in Structural Inset Framing, collapsible source preview (`Preview` sheet `< 680px`).
4. **`ChatAgentPattern`** — Collapsible thread sidebar (`Threads` sheet `< 680px`), distinct User/Assistant surfaces, per-message `NorelExpand` tool-call/reasoning traces, clipboard code cards (`NorelStableSlot` `Copy`/`Copied`), and Enter-to-send composer with `Fast` / `Balanced` / `Deep` modes.
5. **`KnowledgePattern`** — Collapsible bilingual notebook tree + search (`Notes` sheet `< 680px`), optimal-measure `680px` reading canvas with Callout & interactive `Checkbox` checklist progress, live `Read` / `Edit` (`Textarea`) toggle syncing Markdown/TOC/stats, and collapsible right TOC (`>= 960px`).

---

## Quick Start

### Prerequisites

- **Rust** stable toolchain supporting **Edition 2024** (Rust 1.85+; verified on `rustc 1.100.1`)
- **Windows 10/11 (MSVC)** for full native desktop execution of `norel-studio` (macOS & Linux CI verify `norel-design` pure-Rust portability)

### Run Norel Studio

```bash
# Default backend (gpui-fast) — Release build recommended
cargo run --release -p norel-studio

# Launch directly into a specific preset, seed, theme, or pattern
cargo run --release -p norel-studio -- --preset tonal --seed indigo --theme dark --page settings
cargo run --release -p norel-studio -- --preset precision --seed cobalt --theme dark --page files
cargo run --release -p norel-studio -- --preset tonal --seed indigo --theme dark --page chat
cargo run --release -p norel-studio -- --preset tonal --seed sage --theme light --page knowledge
cargo run --release -p norel-studio -- --preset precision --theme dark --page workbench --inspector closed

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
cargo check -p norel-studio --no-default-features --features backend-gpui-pre
cargo test -p norel-ui --no-default-features --features backend-gpui-pre

# Windows full 14-gate workspace audit (includes zero syntect, SPDX license check, 4-target core check)
pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend
```

---

## Verified Engineering Metrics

Measured on **Windows 11** (`1518×959` @ 125% DPI, discrete RTX 4060 display, Release LTO build) using [`tools/bench_windows.ps1`](tools/README.md), [`tools/bench_resize.ps1`](tools/README.md), and [`tools/stress_phase2.ps1`](tools/README.md) (full tables in [docs/modules/04-phase3-patterns.md](docs/modules/04-phase3-patterns.md)):

| Metric | `gpui-fast` (Default) | `gpui-pre` (Alt) | Gate |
| --- | --- | --- | --- |
| **Private Working Set** (all 5 patterns, idle) | **22.89 – 26.02 MiB** | **20.80 – 23.82 MiB** | `<= 30 MiB` |
| **Settled Idle / Minimized Background CPU** | **0.00% / 0.00%** (`0 ms`) | **0.033% / 0.268%** | `< 1.0%` |
| **Modal Drag-Resize Cadence** (120 Hz display) | **100 – 105 Hz** sync paint | Baseline (~64 Hz) | Smooth, 0 flash |
| **Overlay Scroll & Click Bleed-Through** (10k list) | **0.0%** (`Sheet` & `Dialog`) | **0.0%** | `< 0.5%` |
| **Stress Memory Drift** (rapid click / nav retarget) | **-0.92 / -0.11 MiB** | **-1.35 / -0.35 MiB** | `<= +3.0 MiB` |
| **Process Exit Hygiene** | **0 orphans** (`CleanExit`) | **0 orphans** | `0` |
| **Safety & Dependency Hygiene** | `0` `unsafe`, `0` `unwrap`/`expect`, `0` `syntect`, `0` AGPL/GPL | Same | Enforced |

> **Display Adapter Note**: On integrated UMA displays (e.g., Intel UHD), D3D11 triple-buffered swapchain and driver pools are accounted inside process `Private WS` (`+38–41 MiB`); see [docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md) for measurement methodology.

### Transparent Upstream Patch & Quirk Tracking

This workspace currently carries **one strictly isolated temporary upstream patch** (`patches/gpui-fast-windows`, `Apache-2.0`, `4 files, +159/-13`, wired solely via root `[patch.crates-io]` and excluded from `[workspace.members]`) fixing two `gpui-fast-windows 0.1.20` bugs: a D3D11 depth-range restore bug after `FastRoundedClip` and Win32 modal drag-resize `ResizeBuffers` throttling.

- Full patch rationale, unified diff ([`patches/gpui-fast-windows.patch`](patches/gpui-fast-windows.patch)), and 3-step upstream removal checklist: **[docs/PATCHES.md](docs/PATCHES.md)**
- Versioned upstream backend quirks & isolation boundaries: **[docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md)**

---

## Documentation Index

- **Product Blueprint & Roadmap**: [docs/SUITE_BLUEPRINT.md](docs/SUITE_BLUEPRINT.md)
- **Timeless Architecture Rules**: [docs/ARCHITECTURE_RULES.md](docs/ARCHITECTURE_RULES.md)
- **Upstream Source Audit**: [docs/UPSTREAM_EVAL.md](docs/UPSTREAM_EVAL.md)
- **Backend Quirks Ledger**: [docs/BACKEND_QUIRKS.md](docs/BACKEND_QUIRKS.md)
- **Temporary Upstream Patches**: [docs/PATCHES.md](docs/PATCHES.md)
- **Milestone Reports & Frozen Contracts**: [docs/modules/README.md](docs/modules/README.md)
- **Windows Benchmarks & Gate Scripts**: [tools/README.md](tools/README.md)

---

## License

Dual-licensed under either of:

- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
