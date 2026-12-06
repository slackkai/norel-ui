# Phase 2 垂直切片验收报告：差异化交互原语与动效打磨

> **状态**：已通过独立真机全量验收（2026-12-06，Windows 11 双后端压测 + 压力回归 + 截图审图）  
> **接口冻结契约**：[docs/modules/phase2-contracts.md](phase2-contracts.md)  
> **上位规范**：[docs/SUITE_BLUEPRINT.md](../SUITE_BLUEPRINT.md)（v3.0）、[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（含 §3.2 帧调度生命周期与 §5 后端隔离原则）

---

## 1. Phase 2 核心交付物总览

在不重复造无障碍/状态机轮子、不触发 `gpui-fast` `FastRoundedClip` 离屏纹理的前提下，Phase 2 在既有 3-crate 拓扑上交付了一套具有鲜明品牌辨识度的交互原语与 Studio 实验室：

| 模块 / 能力 | 位置 | 核心实现与差异化亮点 |
| --- | --- | --- |
| **`FeedbackSpec` & `NorelScope` 扩展** | `foundation/norel-design/src/{spec/behavior,preset/{precision,tonal}}.rs` | 向后兼容（`#[serde(default)]`）新增 `ripple_duration_ms`（`260` / `380ms`）、`ripple_alpha`（`0.10` / `0.16`）、`elastic_switch_thumb`（Precision `false` / Tonal `true`），并在 `Tonal` 开启 `ripple_enabled = true`；支持 `instance -> NorelScope -> Preset` 三级覆写 |
| **`NorelFeedbackLayer`** | `foundation/norel-ui/src/feedback.rs` | 点击坐标原点径向 Ink Ripple + 悬停/按压状态层；以绝对定位 `canvas` + `ContentMask` 裁剪圆形 quad（**0 `FastRoundedClip`**），不调用 `stop_propagation()` 透传子控件点击；每层上限 `MAX_ACTIVE_RIPPLES = 4`，超期即裁剪，静止/失焦/Reduced Motion 自动停帧（`0.00%` 空闲 CPU） |
| **`NorelSwitch`** | `foundation/norel-ui/src/{switch,switch_physics}.rs` | 直接构建于无样式 `gpui_base::{Switch, SwitchTrack, SwitchThumb}`（100% 复用键盘 `Space`/`Enter`、焦点环、AccessKit `Role::Switch` + `Toggled`、RTL 与 disabled）；`SpringConfig::step` 驱动解析可中断弹簧：`Tonal` 下 `52×30px` 轨道 + 滑块 `16→23px` 形变 + 速度耦合钳位拉伸 + 选中 `IconName::Check`，`Precision` 下 `36×20px` 临界阻尼零过冲开关 |
| **`NorelExpand`** | `foundation/norel-ui/src/expand.rs` | 真实子高度测量（零首帧闪烁）+ 临界阻尼（`damping >= 1.0`，`epsilon = 0.5px`）可中途打断高度与透明度弹簧，外层采用纯无圆角 `div().h(px(h)).overflow_hidden()`（**0 `FastRoundedClip`**），收敛或 Reduced Motion 时立即停帧/落位 |
| **`NorelNavRail` Precision 弹簧升级** | `foundation/norel-ui/src/{nav_rail,nav_rail_items}.rs` | 在保持公开 API 不变的前提下，为 `Precision` `ExpandedSidebar` 的 `2.5px` 竖向高亮指示条接入 `gpui_base::spring`，精确累加分组标题偏移，展开（`200px`）与收折（`56px`）均丝滑对齐 |
| **Studio 实验室与体验修复** | `apps/norel-studio/src/{inspector,pages/foundations,pages/components}/` + `MiniWorkbench` | Inspector 拓宽至 `276px` 并采用 `11.5px` `whitespace_nowrap` 分段标签（彻底修复 Tonal 模式 `"Comforta..."` 截断）；`Export Config` 抽屉接入真实 `NorelExpand`；升级 `--page motion` 为交互式 **Motion & Feedback Lab**（Ripple Pad / Elastic Switch / Interruptible Accordion / Rapid-Retarget Tabs / Reduced Motion 切换）；`Controls` 与 `MiniWorkbench`（`Pinned Only` 开关 + 反馈卡片）全面接入生产原语 |
| **自动化交互压测套件** | `tools/stress_phase2.ps1` | Win32 真机快速连点中途打断（`60ms` 间隔）、稳态内存漂移、`GetProcessTimes` 前台/最小化后台空闲 CPU、`Sheet`/`Dialog` 像素级 0 滚轮穿透回归审计 |

> **Phase 2 真机实证避坑记录**：首次运行 `stress_phase2.ps1` 捕获到 `NorelFeedbackLayer` 在 `on_mouse_down` 内直接调用 `window.request_animation_frame()` 触发 `Window::current_view()` panic（`rendered_entity_stack` 为空）。修复为在事件回调中仅触发 keyed state `cx.notify()` + `window.refresh()`、并严格仅在 `render`/`prepaint` 阶段调用 `request_animation_frame()` 后彻底消除，该规则已写入 [docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md) §3.2 与 [docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)。

---

## 2. Windows 11 双后端 Release 真机基准（`tools/bench_windows.ps1`）

测试口径：Windows 11（125% DPI，`1502×951` 窗口），Release LTO 二进制，`Win32_PROCESS_MEMORY_COUNTERS_EX2`（任务管理器 Private WS），3s 预热 + 5s 采样：

| 后端 | 场景 | 二进制 (MB) | 启动 (ms)* | Private WS 均值 / 峰值 (MiB) | WS 均值 (MiB) | Commit 均值 (MiB) | 孤儿进程 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `gpui-fast 0.1.20` | Tonal Dark Indigo (`--page motion`) | `29.70` | `547.0` | **`26.03` / `26.03`** | `81.03` | `89.75` | **`0`** |
| `gpui-fast 0.1.20` | Precision Dark (`--page workbench`) | `29.70` | `524.5` | **`27.60` / `27.60`** | `83.69` | `92.32` | **`0`** |
| `gpui-fast 0.1.20` | Tonal Light Sage (`--page workbench`) | `29.70` | `536.9` | **`27.84` / `27.84`** | `83.92` | `92.28` | **`0`** |
| `gpui-pre 0.3.15` | Tonal Dark Indigo (`--page motion`) | `25.60` | `585.5` | **`21.99` / `21.99`** | `75.80` | `90.48` | **`0`** |
| `gpui-pre 0.3.15` | Precision Dark (`--page workbench`) | `25.60` | `521.0` | **`23.67` / `23.68`** | `78.58` | `94.08` | **`0`** |
| `gpui-pre 0.3.15` | Tonal Light Sage (`--page workbench`) | `25.60` | `595.8` | **`23.38` / `23.38`** | `78.30` | `93.12` | **`0`** |

> *\* 全部 6 组运行均远低于 `<= 30 MiB` Private WS 门禁，`CleanExit=True (code=0)`，`orphan_count = 0`。测试期间宿主机前台 `VALORANT-Win64-Shipping`（`3.19 GiB WS`）持续占用 GPU/CPU，均匀抬升双后端启动耗时；此前空闲瞬间 `gpui-pre` 冷启为 `284.2 ms`。*

---

## 3. Phase 2 压力回归、零空闲 CPU 与防穿透实测（`tools/stress_phase2.ps1`）

| 指标 / 检查项 | `gpui-fast 0.1.20` | `gpui-pre 0.3.15` | 门禁标准 | 结论 |
| --- | ---: | ---: | --- | --- |
| Motion Lab 2×16 连点（`60ms` 中途打断）内存漂移 | **`-1.13 MiB`**（`Clicks: 8` 核验） | **`-1.41 MiB`**（`Clicks: 8` 核验） | `<= +3.0 MiB`，0 崩溃 | **PASS** |
| `NorelNavRail` 2×12 快速切页内存漂移 | **`+0.50 MiB`** | **`+0.05 MiB`** | `<= +3.0 MiB`，0 崩溃 | **PASS** |
| 动画收敛后前台静止 CPU（3s 采样） | **`0.00%`**（`0ms`） | **`0.081%`** | `< 1.0%` | **PASS** |
| 窗口最小化/失焦后台 CPU（2s 采样） | **`0.00%`**（`0ms`） | **`0.098%`** | `< 1.0%` | **PASS** |
| `Sheet` / `Dialog` 遮罩下 10k 列表滚轮穿透像素差 | **`0.0%`** / **`0.0%`**（`Esc` 76.8% / 94.3%） | **`0.0%`** / **`0.0%`** | `< 0.5%` | **PASS** |
| `Reduced Motion` 即时落位实测 | `Ripple` / `NorelSwitch` / `NorelExpand` 瞬切 0 伪影 | 一致 | 瞬间落位 | **PASS** |
| 退出孤儿进程数 | **`0`** | **`0`** | `0` | **PASS** |

---

## 4. 静态门禁与截图审图结论

- **静态与合规**：`tools/check_workspace.ps1 -RequireDualBackend` **13/13 PASS**；全仓单测 **33/33 PASS**（`norel-design` 15、`norel-ui` 13、`norel-studio` 5）；`backend-gpui-pre` `clippy -D warnings` **0 警告**、单测 **18/18 PASS**；**0 `syntect`**、**0 AGPL/GPL/LGPL/SSPL**、**0 `unsafe`**、**0** `.unwrap()`/`.expect()`/`todo!()`/`dbg!()`、**0 `FastRoundedClip` 违规**；全仓 60 个 `.rs` 文件最大 `447` 行（`<= 450`）；`norel-design` 四端交叉编译常绿。
- **全窗真机截图人工核验（`1502×951` @ 125% DPI）**：
  1. `Tonal Dark (Indigo)` Motion & Feedback Lab：确认 `52×30` 弹性 `NorelSwitch` 含清晰对勾、Ripple Pad、`NorelExpand` 面板，且右侧 `276px` Inspector 完整显示 `"Comfortable"`（无 `"Comforta..."` 截断）；
  2. `Precision Light` Motion & Feedback Lab：确认 `36×20` 紧凑 `NorelSwitch`、`Precision` 弹簧高亮侧栏与清爽布局；
  3. `Tonal Light (Sage)` Mini Workbench：确认 `Pinned Only` `NorelSwitch` 与 `NorelFeedbackLayer` 卡片自然融入万行工作台；
  4. `Tonal Dark (Indigo)` Inspector `Export Config` 展开态：确认 `NorelExpand` 展开 JSON/Rust 导出区零裁剪、零重叠。

Phase 2 全部验收通过，工作区已就绪进入 **Phase 3（应用级 Patterns 与首款真实独立软件落地）**。
