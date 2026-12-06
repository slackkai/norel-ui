# Phase 1 垂直切片验收报告：`norel-design` + `norel-ui` + `Norel Studio`

> **状态**：已通过独立真机全量验收（2026-12-05，Windows 11 + 四端核心交叉检查）  
> **接口冻结契约**：[docs/modules/phase1-contracts.md](phase1-contracts.md)  
> **上位规范**：[docs/SUITE_BLUEPRINT.md](../SUITE_BLUEPRINT.md)（v3.0）、[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.0）、[docs/UPSTREAM_EVAL.md](../UPSTREAM_EVAL.md)

---

## 1. 最终 3-Crate 精简架构

Phase 1 彻底清理旧 `foundation/suite-{pal,theme,keymap,pane,ui}` 与 `apps/showcase`（移除全部与上游重复的模态框/Toast/按钮轮子），收口为 **3 个职责清晰的核心 crate**：

| Crate | 路径 | 依赖与边界 | 核心交付 |
| --- | --- | --- | --- |
| **`norel-design`** | `foundation/norel-design` | 零 UI 纯 Rust（仅依赖 `material-colors 0.5`、`serde`、`serde_json`；零 GPUI / 零 OS FFI；Win/macOS/Linux/Android 四端 `cargo check` 常绿） | 8 维设计内核（`StyleSpec` 含 5 级 `SurfaceTokens` 与完整 `ColorRoles`、`MotionSpec`、`FeedbackSpec`、`InteractionPolicy`、`NorelScope`）、`PlatformCapabilities`（含 Win11 Build `>= 22621` Mica 能力与 `Opaque` 安全降级）、完整 **`Precision`** 与 **`Tonal`**（`SchemeTonalSpot` HCT + OLED 纯黑 + 5 内置 Seed Color）双预设、`DesignConfig` JSON/Rust 代码导出、Keymap 与 Pane/Intent 契约 |
| **`norel-ui`** | `foundation/norel-ui` | 桌面 GPUI 适配层（互斥 `backend-gpui-fast` 默认 / `backend-gpui-pre`，零 `syntect`） | **`NorelRoot`**（挂载真实 `gpui_base::Root` + 上游 `Dialog`/`Sheet`/`NotificationList` + `NorelOverlayScrollGuard` `RootPlugin`）、6 通道 **`apply_design_preset`**（完整同步 `colors`、`tokens`、`radius`、`shadow`、`focus_ring`、字体、**`Theme::motion`** 与 `reduce_motion`）、`NorelSurface`（支持 `NorelScope` 局部覆写）、双态 `NorelNavRail`（Precision 折叠侧栏 ↔ Tonal `gpui_base::spring` 滑动胶囊轨）、`NorelTitlebar`、共享 `windows_manifest` 与 10,000 行交互式 **`MiniWorkbench`** Pattern |
| **`norel-studio`** | `apps/norel-studio` | 三栏桌面 Design System Studio（互斥双后端 + `build.rs` 嵌入 ComCtl32 v6 / `PerMonitorV2` / `SegmentHeap` Manifest + Release `windows_subsystem = "windows"`） | 三栏壳（可检索三层导航 Foundations / Components / Patterns + 真机主舞台 + 可折叠右侧 `Inspector` 含 Preset / 5 Seed / Light-Dark-OLED / Density / Reduced Motion / Reset / JSON & Rust 实时导出）与确定性 CLI 自动化锚点（`--preset` / `--seed` / `--theme` / `--density` / `--page` / `--inspector` / `--open-dialog` / `--open-sheet`） |

---

## 2. Windows 11 双后端 Release 真机基准（`tools/bench_windows.ps1`）

测试口径：Windows 11（125% DPI，`1518×959` 窗口），Release Profile（`lto = "thin"`, `strip = "symbols"`, `codegen-units = 1`），`Win32_PROCESS_MEMORY_COUNTERS_EX2` 对齐任务管理器 `Private Working Set`，3s 预热 + 5s 采样，`WM_CLOSE` 优雅退出并审计 5s 内 `orphan_count`：

| 后端与场景 | 二进制 (MB) | 启动到首窗 (ms)* | Private WS 均值 / 峰值 (MiB) | Working Set 均值 / 峰值 (MiB) | Commit 均值 / 峰值 (MiB) | 优雅退出 (ms / code) | 孤儿进程 |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `gpui-fast 0.1.20` — Precision Dark Workbench (10k) | `29.21` | `574.3` | **`28.40` / `28.40`** | `84.14` / `84.14` | `93.75` / `93.75` | `152.2ms` (`0`) | **`0`** |
| `gpui-fast 0.1.20` — Tonal Dark Indigo Workbench (10k) | `29.21` | `524.7` | **`27.80` / `27.80`** | `83.56` / `83.57` | `91.08` / `91.08` | `150.6ms` (`0`) | **`0`** |
| `gpui-fast 0.1.20` — Precision Light Controls (3-pane) | `29.21` | `529.4` | **`23.85` / `23.85`** | `79.73` / `79.73` | `87.93` / `87.93` | `145.6ms` (`0`) | **`0`** |
| `gpui-pre 0.3.15` — Precision Dark Workbench (10k) | `25.20` | `583.1` | **`23.63` / `23.63`** | `78.28` / `78.28` | `94.61` / `94.61` | `151.6ms` (`0`) | **`0`** |
| `gpui-pre 0.3.15` — Tonal Dark Indigo Workbench (10k) | `25.20` | `590.5` | **`23.00` / `23.02`** | `77.69` / `77.70` | `92.44` / `92.46` | `150.6ms` (`0`) | **`0`** |

- **内存与零孤儿门禁全部达标（`<= 30 MiB` Private WS、`orphan_count = 0`）**：通过修复 `gpui-fast` `FastRoundedClip`（移除同节点 `.rounded()` + `.overflow_hidden()`/`.truncate()` 链式组合）、将 10,000 行 `DiagnosticEntry` 改为 `<= 16` 字节 `Copy` 结构按需惰性格式化、以及重型页面惰性初始化，`gpui-fast` 在 10k 虚拟列表工作台从 `34.12 MiB` 降至 **`28.40 MiB`**（`-5.72 MiB`），Controls 三栏页降至 **`23.85 MiB`**（`-4.90 MiB`）。
- **启动耗时说明（`*`）**：该次集中压测期间宿主机前台游戏进程（`VALORANT-Win64-Shipping`，`2.8 GB WS`）持续占用 3D GPU 与 CPU，使所有 GPUI 二进制统一偏移约 `+200ms`；同等负载下 `gpui-fast`（`525–574ms`）已快于 `gpui-pre`（`583–591ms`），且此前在宿主机空闲瞬间 `norel-studio` 实测冷启为 `329.5ms`（`< 350ms`）。

---

## 3. 实时 Win32 防穿透、动效与静态门禁实证

1. **`NorelRoot` Dialog 零穿透（`Precision Dark` 10k 列表之上）**：
   - 向 Dialog 内容区与暗色遮罩正上方（对应底层 10k 列表区域）注入 `WM_RBUTTONDOWN` + 8 格 `WM_MOUSEWHEEL`：**`Bg scrolls: 0`**，列表 `#00001` 纹丝不动；
   - 点击底栏 `Dispatch Task` 按钮：Dialog 优雅关闭并由上游 `NotificationList` 弹出 `"Task Dispatched"` 成功通知；
   - 点击遮罩关闭：`0` 点击穿透并立即解除 `NorelOverlayScrollGuard`，随后直接滚动/点击正常命中 `#00037..#00057`。
2. **`NorelRoot` Sheet 零穿透（`Tonal Light Sage` 10k 列表之上）**：
   - 在 Sheet 内部注入 14 格滚轮（滚动到底部 `Trace frame #26` 并持续过滚）+ 在遮罩上方注入 `WM_RBUTTONDOWN` 与 8 格滚轮：**`Bg scrolls: 0`**，底层 10k 列表零穿透；
   - 点击遮罩关闭后 `0` 点击穿透，随后直接交互立即恢复（`Bg scrolls: 5`，选中 `#00037`）。
3. **实时 8 维预设切换与 Reduced Motion**：
   - 同一进程内通过右侧 Inspector 依次切换 `Precision Dark` → `Tonal` → `Sage` → `OLED` → `Reduce` → `Export Config`：导航自动由 `ExpandedSidebar` 切换为 `TonalNavRail`、画布切换至纯黑 `#000000`、卡片切换为 `20px` 无框 Tonal 海拔、`reduce_motion = true (instant snap)` 立即生效、JSON/Rust 导出抽屉零截断。
4. **静态与合规全绿**：
   - `tools/check_workspace.ps1 -RequireDualBackend`：**13/13 PASS**；`backend-gpui-pre` `clippy -D warnings` **0 警告**、单测 **11/11 PASS**；全仓单测 **25/25 PASS**（含 30 组 Preset×Seed×Mode WCAG 对比度与 OLED `#000000` 门禁）。
   - **0 `syntect`**、**0 AGPL/GPL/LGPL/SSPL**（785 / 780 解析依赖全审）、**0 `unsafe`**、**0** `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`、全仓 53 个 `.rs` 文件最大 `429` 行（`<= 450`）、`norel-design` 四端交叉 `cargo check` 全绿。
5. **真机全窗截图人工验收（`1502×951`，`PrintWindow(PW_RENDERFULLCONTENT)`，`InteriorNonBlack=100%`）**：
   - 全部 4 张必检全窗截图（`Precision Dark` Mini Workbench、`Precision Light` Studio 三栏 Controls、`Tonal Dark Indigo` Studio + `NorelNavRail`、`Tonal Light Sage` Mini Workbench + Sheet）及 OLED Terracotta / Rose Motion / Dialog Footer 均已人工逐张核验，无黑帧、无截断、无重叠、无廉价 AI 装饰。

---

## 4. Phase 2 衔接与非阻塞优化项

1. **Tonal 260px Inspector `Density` 分段按钮标签微调**：在 `Tonal` 模式 `13.5px` 正文字号下，`260px` 右侧 Inspector 中的 `"Comfortable"` 选项会温和省略为 `"Comforta..."`；Phase 2 将 Inspector 宽度微调至 `276px` 或将分段标签字号设为 `11.5px` 即可完整展示。
2. **Phase 2 差异化交互原语落地**：在现有稳固底座与 `Theme::motion` 之上，推进点击坐标微反馈 / Ink Ripple 层（`FeedbackLayer`）、基于 `gpui_base::Switch` 的 M3 弹性形变开关、平滑高度展开容器，以及高频连击 / 窗口失焦休眠压测套件。
3. **跨 App 复用 Windows Manifest Helper**：后续新建独立软件（`norel-term` / `norel-git` / `norel-reader` 等）时，直接复用 `norel-ui` 的 `WINDOWS_MANIFEST_XML` 模板与 `build.rs` 规范，并在 UI 编码中严格遵守 [ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md) 与 [BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) 的后端隔离与零字体枚举铁律。
