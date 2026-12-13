# `tools/` — Workspace Quality Gates & Windows Verification Scripts

Portable PowerShell (`pwsh 7+`) scripts for workspace CI checks, real-machine Windows 11 performance benchmarking, interactive regression testing, and full-window screenshot capture.

All scripts automatically resolve the repository root from `$PSScriptRoot/..` and query `cargo metadata --format-version 1 --no-deps` for the active Cargo `target_directory` (falling back to `<repo>/target`), with zero machine-specific paths.

## Scripts

| Script | Purpose | Example |
| --- | --- | --- |
| `check_workspace.ps1` | Runs `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, zero-`syntect` audit, SPDX zero-AGPL/GPL/LGPL/SSPL license audit, `[patch.crates-io]` governance check (`docs/PATCHES.md`), dual-backend `cargo check` (`backend-gpui-fast` & `backend-gpui-pre`), zero-UI core isolation (`norel-design`), and installed cross-target checks. | `pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend` |
| `bench_windows.ps1` | Measures cold-start latency (ms), Task Manager `Private Working Set` (`Win32 PROCESS_MEMORY_COUNTERS_EX2`), Working Set, Commit (avg & peak MiB), binary size, and clean `WM_CLOSE` exit (`orphan_count = 0`). | `pwsh -NoLogo -NoProfile -File tools/bench_windows.ps1 -Args @("--page","workbench","--preset","precision","--theme","dark")` |
| `capture_window.ps1` | Per-Monitor DPI v2 full-window PNG capture (`PrintWindow(PW_RENDERFULLCONTENT)` cropped to `DWMWA_EXTENDED_FRAME_BOUNDS` with safe `CopyFromScreen` fallback), then clean close & orphan audit. | `pwsh -NoLogo -NoProfile -File tools/capture_window.ps1 -Args @("--page","settings","--preset","tonal","--theme","dark") -OutPath "docs/assets/studio-settings-tonal.png"` |
| `stress_phase2.ps1` | Runs rapid alternating Win32 click interruption stress (`Motion Lab` & `NorelNavRail`), steady-state memory drift check, settled foreground & minimized background idle CPU % checks, and `Sheet`/`Dialog` zero-scroll-bleed verification. | `pwsh -NoLogo -NoProfile -File tools/stress_phase2.ps1` |
| `bench_visuals.ps1` | Capture staged editor and node states, record pixel dimensions and hashes, and build a self-contained visual review. | `./tools/bench_visuals.ps1 -List -Batch V0` |
| `bench_interactions.ps1` | Replay wheel, caret and graph gestures in an isolated Studio window. Reports application paints only. | `./tools/bench_interactions.ps1 -List -Scenario G1 -Hz 120` |
| `test_interaction_metrics.ps1` | Exercise synthetic timing, dropped input, geometry, round summaries and the [Slice 8 matrix](../docs/modules/13-slice8-visual-performance.md). No native window required. | `./tools/test_interaction_metrics.ps1` |
| `bench_resize.ps1` | Benchmarks window drag-resize cadence across Test A (`WM_ENTERSIZEMOVE` + sync paint), Test B (`120 Hz` `SetWindowPos`), and Test C (`WM_ENTERSIZEMOVE` modal cadence without manual `RedrawWindow` + post-exit idle CPU). | `pwsh -NoLogo -NoProfile -File tools/bench_resize.ps1 -Pages "colors,overlays,workbench"` |

> Pass `-ExePath <path>` explicitly to any runtime script to target a specific binary (e.g. comparing `norel-studio-gpui-fast.exe` against `norel-studio-gpui-pre.exe`).

---

## 中文简要说明

`tools/` 提供完全可移植的 Windows PowerShell 验收与压测脚本：所有路径自动由脚本相对位置与 `cargo metadata` 动态推导，不硬编码本机目录。可直接用于本地一键跑完格式/Clippy/单测/双后端/许可证/跨平台检查（`check_workspace.ps1`），以及真机冷启动、任务管理器 `Private WS` 内存、零孤儿进程、窗口拖动帧率与浮层防穿透实测。
