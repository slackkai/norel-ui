# Slice 2 垂直切片验收报告：引擎无关解耦、双大胆新语言（6 大设计体系）、完整通用组件库与数据驱动 Patterns

> **状态**：已通过独立 Windows 11 双后端全量验收（2026-12-08；`check_workspace.ps1 -RequireDualBackend` 14/14 PASS、`gpui-fast` 143/143 & `gpui-pre` 113/113 单测全绿、`0.00%` 静止 CPU、`stress_phase2.ps1` 4/4 PASS、12 组必检 + 14 组滚动全窗视觉审图全绿，剩余缺陷 `0`）  
> **接口冻结契约**：[docs/modules/slice2-general-ui-contracts.md](slice2-general-ui-contracts.md)  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/PATCHES.md](../PATCHES.md)

---

## 1. Slice 2 架构解耦与全栈交付总览

Slice 2 严格保持“纯粹通用基础 UI 组件库”定位，在不破坏双后端编译与零 `unsafe` / 零非测试 `.unwrap()` 红线的前提下，完成**引擎无关解耦**、**6 大设计语言体系**、**10 大通用组件家族**与**5 大 Patterns 数据驱动化**四条主线交付：

### 1.1 引擎无关解耦与单一能力边界

- **单一内部后端适配缝（`foundation/norel-ui/src/backend.rs`）**：将全部 `#[cfg(feature = "backend-gpui-*")]` 差异统一收口至 `BackendCaps`、`caps()`、`prepare_backdrop_transition()` 与 `wrap_transient_rounded_clip()`；`backdrop.rs`、`feedback_layers.rs`、`feedback_geom.rs` 及 `lib.rs`（`is_gpui_fast` / `active_backend_name` / `active_backend_badge`）全部改为查询语义能力，除 `backend.rs` 与 `lib.rs` 互斥 feature 编译守卫/特性单测外，全库 **`0`** 处 `backend-gpui-*` 条件编译。
- **零 `PresetId` 控件分支**：移除 `patterns/chat_agent_view.rs` 最后 1 处 `match preset.id`（改为按 6 态 `CardStyle` 驱动），`foundation/norel-ui/src/` 非测试代码 **`0`** 处引用 `PresetId`；所有组件与 Patterns 100% 由 `StyleSpec` / `FeedbackSpec` / `MotionSpec` / `InteractionPolicy` / `NorelScope` 驱动，第三方自定义主题无需分支即可全量适配。
- **库层零引擎怪癖示例文案**：`foundation/norel-ui/src/patterns/` 彻底清除 `"FastRoundedClip"`、`"TabBar::underline"`、`"gpui-render"`、`"gpui-fast"`、`"gpui-pre"` 等引擎内部演示文本（命中 **`0`** 次），全量改为领域中立示例数据；同步登记 `backend.rs` 隔离边界至 [docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) 并更新 `upstream.rs` 文档。

### 1.2 双大胆新设计语言（6 大设计体系 + 198 组 WCAG/OLED 矩阵）

在 `Precision` / `Tonal` / `Paper` / `Atmosphere` 基础上，于零 UI 四端纯 Rust 内核 `foundation/norel-design` 新增 **`Tactile`** 与 **`Swiss`** 两套极具辨识度的设计语言（`PresetId::ALL` 扩至 6 态），新增工业信号橙种子 **`SeedColor::Signal`（`#E85D04`）**（`SeedColor::BUILTIN` 扩至 6 枚），新增零模糊硬偏移投影 **`ShadowElevation::HardOffset`**（`theme_bridge::hard_offset_box_shadow`），并将 6 组结构分化枚举与 `NavStyle` 全部扩展至 `[Self; 6]`：

| 维度 | **`Tactile`（工业阳极氧化硬件）** | **`Swiss`（瑞士网格 / 大胆新野兽派）** | 6 语言全景（`Precision` / `Tonal` / `Paper` / `Atmosphere` / `Tactile` / `Swiss`） |
| --- | --- | --- | --- |
| **默认 Mode / Seed / Density** | `Light`（`#EAE8E3` 暖铝；Dark `#1C1D20` 深炭；OLED `#000000`）· **`Signal` `#E85D04`** · `Standard` | `Light`（`#FFFFFF` 纯白；Dark `#0E0E10` 炭墨；OLED `#000000`）· `Rose` · `Standard` | 6 预设 × 6 内置种子 + 实时 Custom `#RRGGBB` Hex Seed × `Light` / `Dark` / `OLED` |
| **`ShellLayoutKind`** | **`HardwareChassis`**（`6px` 机箱接缝 + `1px` 倒角面板框 + `38px` 面板顶栏） | **`SwissGrid`**（`0px` 接缝 + **`2px` 实墨结构分割线** + `40px` 粗体顶栏） | `DockedGrid` / `TonalBlocks` / `EditorialCanvas` / `FloatingIsland` / `HardwareChassis` / `SwissGrid` |
| **`NavStyle`** | **`HardwareRail`**（`208/54px` 仪器面板轨 + 凹槽选中井 + `6px` 信号 LED 点） | **`GridIndex`**（`216/56px` `2px` 墨线索引 + 等宽 `01..14` 序号 + 反白实心块） | `ExpandedSidebar` / `TonalNavRail` / `EditorialNav` / `FloatingGlassRail` / `HardwareRail` / `GridIndex` |
| **`CardStyle` & 阴影** | **`BeveledChassis`**（`8px` 圆角 + `1px` 顶铝高光棱 + `2px` 底缘倒角 + `Subtle` 阴影） | **`HardOffsetCard`**（**`0px` 锐角** + `2px` 实墨边框 + **`3px` 零模糊 `HardOffset` 硬影**） | 6 态 `CardStyle`，`HardOffset` 路径自动保证不透明底色防穿透 |
| **`ButtonStyle` / `InputStyle`** | **`RaisedKeycap`**（`6px` 凸起键帽 + `2px` 底唇） / **`RecessedWell`**（`6px` 机加工凹槽） | **`HardOffsetBlock`**（`0px` `2px` 实框 + `3px` 硬影） / **`BoldGridBox`**（`0px` `2px` 实框 + 聚焦硬影） | 既有 `NorelSurface` / `NorelButton` / `NorelInputFrame` / `NorelTitlebar` 均拆分子模块实现 6 态渲染 |
| **`SwitchStyle` / `InteractionSignature`** | **`HardwareRocker`**（`44×22px` 翘板 + `5px` 信号 LED） / **`PhysicalDetent`**（事件驱动按压凹陷，`0%` 静止 CPU） | **`BrutalistToggle`**（`42×22px` `0px` `2px` 实框 + 方块滑块 + 硬影） / **`HardOffsetPress`**（事件驱动硬影位移，`0%` 静止 CPU） | `NorelSwitch` 与 `NorelFeedbackLayer` 全量覆盖 6 态，零 `paint_path`、零常驻 `FastRoundedClip` |
| **自动对比度证明** | Light 主文 `13.93:1` AAA / Dark `14.64:1` AAA | Light 主文 `19.28:1` AAA / Dark `17.97:1` AAA | **`198` 组 WCAG + OLED 矩阵**：`108` 组内置（`6×6×3`）+ `90` 组极端 Custom Hex（`6×5×3`）全量自动化证明 |

### 1.3 十大通用核心组件家族（`foundation/norel-ui`）

全部新组件均实现 `#[derive(IntoElement)]`、`Styled` 与 `.scope(NorelScope)`，自动随 6 套设计语言变形，严守 `0` `PresetId`、`0` `paint_path`、`0` 常驻 `FastRoundedClip` 与 `0.00%` 静止 CPU：

| 序号 | 组件家族 | 核心模块 | 关键能力与渲染保证 |
| :---: | --- | --- | --- |
| 1 | **`NorelSegmentedControl`** | `segmented.rs`、`segmented_style.rs` | `NorelSegmentItem` / `NorelSegmentSize`，6 套风格原生形态（含 Tactile 凹槽机箱键帽 LED 与 Swiss `2px` 实墨反白格）；直接替代 Studio Inspector 约 260 行手写分段控件完成“吃自己的狗粮” |
| 2 | **`NorelTabs`** | `tabs.rs`、`tabs_style.rs` | `TabStyle::{Auto, Underline, Pill, Segmented, Editorial}` + `NorelTabItem`（图标、徽章、禁用态）；支持 `.flex_wrap()` 窄窗零裁剪，全变体零常驻圆角溢出裁剪 |
| 3 | **`NorelBadge` / `NorelChip`** | `badge.rs`、`badge_style.rs` | 6 种语义变体（`Neutral`/`Primary`/`Success`/`Warning`/`Danger`/`Outline`）、状态圆点与图标；`NorelChip` 支持多选过滤、可移除标签（`stop_propagation()` 防点击穿透）与 `NorelFeedbackLayer` |
| 4 | **`NorelProgress`** | `progress.rs`、`progress_render.rs` | 线性 + 环形（`Linear`/`Circular`）+ 5 种语义色调；**零 `paint_path` GPU-SDF 环形算法**（`window.paint_quad` 圆环轨道 + `<= 1.1px` 步距重叠圆片/Swiss 方块刻度）；默认确定态 **`0.00%` CPU**，可选 `indeterminate(true)` 严格受 `window.is_window_active() && !cx.reduce_motion()` 门控 |
| 5 | **`NorelDivider`** | `divider.rs` | 水平 / 垂直（`Horizontal`/`Vertical`）、实线 / 虚线（`Solid`/`Dashed`）与带文字标签；虚线通过轻量 `canvas` 发射 GPU `paint_quad` 短线段，零 `paint_path`，Swiss 自动采用 `2px` 实墨线宽 |
| 6 | **`NorelCallout`** | `callout.rs` | 5 种语义色调（`Info`/`Success`/`Warning`/`Danger`/`Neutral`）、默认图标、左侧 `3px` 色调强调条、自定义操作槽与可关闭按钮；构建于 `NorelSurface` 之上自动随 6 态 `CardStyle` 变形 |
| 7 | **`NorelField` / `NorelCheckbox` / `NorelRadioGroup`** | `form_controls.rs`、`form_controls_radio.rs`、`form_controls_style.rs` | `NorelField`（必填星标、helper 与优先错误态）；`NorelCheckbox`（未选/已选/半选三态 + 6 套独立几何）；`NorelRadioGroup`（垂直/水平单选组与选项说明） |
| 8 | **`NorelTextareaFrame` / `NorelStepper`** | `form_inputs.rs`、`form_inputs_style.rs` | `NorelTextareaFrame` 包装上游 `Textarea` 完整保留多行 IME / 选区 / 撤回并随 6 态 `InputStyle` 变形；`NorelStepper` 组合 `NorelButton` + `NorelStableSlot`（覆盖 `min`/`max` 样本零抖动）+ `clamp_step_value` 纯函数保护 |
| 9 | **`NorelAvatar` / `NorelBreadcrumb` / `NorelListRow`** | `data_primitives.rs`、`data_primitives_rows.rs`、`data_primitives_style.rs` | `NorelAvatar`（4 尺寸、Unicode/中英文 `avatar_initials`、4 种 `AvatarStatus` 状态点、6 风格外形且图像零 `overflow_hidden`）；`NorelBreadcrumb` 强制 `.flex_wrap()` 零裁剪；`NorelListRow` 集成 `NorelFeedbackLayer` 与 `min_w(0)` 省略保护 |
| 10 | **`NorelToolbar` / `NorelStatusBar`** | `bars.rs`、`bars_style.rs` | 3 槽位可换行工具栏（`leading`/`center`/`trailing`）与紧凑 `26–30px` 底部状态栏，随 6 套设计语言同步切换表面层级、边框线宽与高光棱 |

### 1.4 五大 Patterns 调用方数据驱动 API 与 Studio 展示集成

- **5 大应用 Patterns 全量 API 化（`foundation/norel-ui/src/patterns/`）**：全部保留 `::new` 向后兼容（委托 `::demo`），对外统一导出公开数据模型并在 `norel-ui` 顶层重导出：
  - **`MiniWorkbench`**：`::demo` / `::with_entries(Vec<DiagnosticEntry>)`、`.on_select` / `.on_change`；过滤栏升级为 `NorelTabs`，模块示例名改为中立 `"render-engine"`；
  - **`SettingsPattern`**：`SettingsModel::with_values`、`::demo` / `::with_model`、`.on_change` / `.on_apply`；窄屏切换栏升级为 `NorelTabs`；
  - **`FileBrowserPattern`**：`FileBrowserModel::from_nodes`、`::demo` / `::with_model`、`.on_select`；`FileNode` 元数据与预览片段升级为 `SharedString`；
  - **`ChatAgentPattern`**：`ChatAgentModel::from_threads`、`::demo` / `::with_model`、`.assistant_name` / `.on_send` / `.on_select_thread`；拆出 `chat_agent_composer.rs`，对话示例改为通用工程架构场景；
  - **`KnowledgePattern`**：`KnowledgeModel::from_docs`、`::demo` / `::with_model`、`.on_select` / `.on_change`；拆出 `knowledge_seed.rs`，文档示例改为通用系统设计、排版与无障碍知识库。
- **`apps/norel-studio` 6 语言与全组件展示场**：扩展壳层至 6 种 `ShellLayoutKind`（新增 `HardwareChassis` 与 `SwissGrid`）、顶栏 6 预设切换（`< 1040px` 自动降级为 `NorelStableSlot` 循环按钮）、Inspector 3×2 预设格 + 6 枚种子色 + `NorelSegmentedControl` 复用、45 条双语命令面板（新增 `Tactile`/`Swiss`/`Signal`）与 CLI `--preset tactile|swiss` / `--seed signal`；全面升级 `Controls & Inputs`、`Navigation & Tabs`、`Lists & Data Views`、`Overlays & Feedback`、`Styles & Materials`（6 预设同屏真实渲染对比）与 `Motion & Feedback`（6 交互签名 + 6 开关物理实验室）。

---

## 2. Windows 11 Release 真机基准、静止 CPU 与压测实证

测试环境与硬件口径（来自 Wave 3 独立复验 `#89`）：
- **构建产物**：`backend-gpui-fast` Release LTO `norel-studio.exe`（体积 **`37.17 MB`**）；
- **显示适配器**：`DXGI Adapter[0]` = **`Intel(R) UHD Graphics (0x8086:0xA788, 0.12 GiB VRAM, UMA iGPU)`**（`1200×760` 逻辑窗 @ `150% DPI` = `1804×1142` 物理像素）；
- **UMA 内存口径说明**：按 [docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) 附注 §2，在 Intel UHD 等集显 UMA 环境下，D3D11 三重缓冲交换链、深度目标与 Intel UMD 驱动池计入进程 `Private Working Set`（相对 RTX 4060 等独显 `<= 30 MiB` 门禁额外叠加约 `+38–41 MiB`，实测稳定落在 **`52.87 – 55.55 MiB`**）；全部场景 5 秒采样 `min = avg = peak` 严格持平，**零泄漏**。

### 2.1 `tools/bench_windows.ps1` 真机基准

| 场景（`1200×760`，Release `37.17 MB`） | 冷启耗时 (ms) | `Private WS` (MiB，UMA iGPU) | 优雅退出（耗时） | 孤儿进程 |
| --- | ---: | ---: | --- | ---: |
| `tactile-light-controls`（`--preset tactile --theme light --page controls`） | `355.1` | **`55.55`** *(flat)* | `True (83.7 ms)` | **`0`** |
| `swiss-light-controls`（`--preset swiss --theme light --page controls`） | `265.3` *(终版重建首启 `798.5`)* | **`54.27 – 54.79`** *(flat)* | `True (86.7 – 89.5 ms)` | **`0`** |
| `tonal-dark-lists`（`--preset tonal --theme dark --page lists`，含线性 + 环形 `NorelProgress`） | `268.3` | **`54.92`** *(flat)* | `True (89.8 ms)` | **`0`** |
| `paper-overlays`（`--preset paper --page overlays`，含 5 态 `NorelCallout` + 虚线 `NorelDivider`） | `228.6` | **`52.87`** *(flat)* | `True (87.2 ms)` | **`0`** |

### 2.2 静止前台空闲 CPU 与 Phase 2 压测回归

- **稳态前台空闲 CPU（`--preset swiss --theme light --page lists`，`GetProcessTimes` 连续 3 秒采样，环形 `NorelProgress` 与 `NorelSkeleton` 均处于可见态，终版修复后复验）**：**`0.00%`**（`0.000 ms` CPU / `3007.9 ms` wall），`CleanExit = True`，**`0`** 孤儿进程。
- **`tools/stress_phase2.ps1` 回归**：**4/4 PASS**：
  - `MotionDrift = +2.41 MiB`、`NavDrift = 0.00 MiB`（门禁 `<= +3.0 MiB`）；
  - `IdleCPU = 0%`、`BgCPU = 0%`（门禁 `< 1.0%`）；
  - `Sheet ListDiff = 0%`、`Dialog ListDiff = 0%`（门禁 `< 0.5%`，零滚轮穿透）；
  - 全程优雅退出，**`0`** 孤儿进程。

---

## 3. 静态解耦审计、双后端门禁与全窗视觉闭环实证

### 3.1 双后端编译、Clippy 与单测门禁

1. **自动化工作区门禁（`pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend`）：14/14 PASS**
   - 覆盖 `cargo fmt --all -- --check`、`clippy -D warnings`、`test`、`zero-syntect`、`zero-agpl-gpl`（`785 / 780 / 780` crates，0 违规协议）、`patch-policy`（[docs/PATCHES.md](../PATCHES.md) 校验通过）、`norel-ui` + `norel-studio` 双后端（`backend-gpui-fast` & `backend-gpui-pre`）编译检查、`norel-design` 零 UI 隔离检查，以及 3 端跨平台编译（`aarch64-apple-darwin`、`aarch64-linux-android`、`x86_64-unknown-linux-gnu`）。
2. **显式双后端 Clippy 与全量单测**：
   - **`backend-gpui-fast`（默认）**：`cargo clippy --workspace --all-targets -- -D warnings` **`0`** 警告；**143/143 单测 PASS**（`norel-design` **30** 项含 `108 + 90 = 198` 组 WCAG/OLED 矩阵、`norel-ui` **93** 项、`norel-studio` **20** 项）；
   - **`backend-gpui-pre`（备选）**：`cargo clippy -p norel-ui -p norel-studio --no-default-features --features backend-gpui-pre --all-targets -- -D warnings` **`0`** 警告；**113/113 单测 PASS**（`norel-ui` **93** 项、`norel-studio` **20** 项）。

### 3.2 硬解耦、红线与体积静态审计（`foundation/` + `apps/` 全部 164 个 `.rs` 文件）

| 审计项 | 实测结果 | 门禁要求 |
| --- | --- | --- |
| `backend-gpui-*` 条件编译（`foundation/norel-ui/src/`） | 仅存在于 `backend.rs` 与 `lib.rs` 编译守卫/特性单测（其余文件 **`0`** 处） | 单一适配缝 |
| `PresetId` 控件分支（`foundation/norel-ui/src/` 非测试代码） | **`0`** 命中 | `0` |
| 引擎怪癖示例文案（`FastRoundedClip` / `TabBar::underline` / `gpui-render` / `gpui-fast` / `gpui-pre` 于 `patterns/`） | **`0`** 命中 | `0` |
| `unsafe`（排除 `#![forbid(unsafe_code)]`）、非测试 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()`、`syntect`、`paint_path` 调用、常驻 `.rounded().overflow_hidden()`、Win/macOS `all_font_names()` | 全部 **`0`** 命中 | `0` |
| 单文件行数门禁（全工作区 **164** 个 `.rs` 文件） | **164/164 全部 `<= 450` 行**（最大 `button.rs` = `448` 行） | `<= 450` 行 |
| 单函数行数门禁（Slice 2 全部新增/修改函数） | **全部 `<= 100` 行**（含 `input_frame_style.rs::resolve_input_frame_visual` 精简至 `79` 行；全仓唯一 `> 100` 行函数为未触碰的 Slice 1 `expand.rs::render` `107` 行） | `<= 100` 行 |

### 3.3 全窗视觉审图与 Gate 2 缺陷闭环记录（12 组必检 + 14 组滚动视图）

在 Release `norel-studio.exe` 上通过 `PrintWindow` 实拍并逐帧目视核验 **`12` 组必检全窗 PNG + `14` 组滚动折下视图**（覆盖 `1200×760` [`1804×1142` px] 与 `720×520` [`1084×782` px] @ `150% DPI`，全部 `CleanExit = True`、`0` 孤儿进程）：

- **覆盖场景**：`Tactile` Light/Dark 阳极氧化硬件机箱与 `Signal #E85D04` 信号橙、`Swiss` Light/Dark `0px` `2px` 实墨网格与 `3px` 硬偏移影、`Styles & Materials` 6 预设同屏真实对比（0 省略截断）、`Navigation & Tabs`（5 风格 `NorelTabs` / `NorelBreadcrumb` / `NorelToolbar` / `NorelStatusBar` / 6 `NavStyle`）、`Lists & Data Views`（`NorelBadge` / `NorelChip` / GPU-SDF 线性+环形 `NorelProgress` / `NorelAvatar` / `NorelListRow`）、`Overlays & Feedback`（5 色调 `NorelCallout` + 水平/垂直实虚线 `NorelDivider`）、`Motion & Feedback`（6 交互签名垫 + 6 开关物理实验室）以及 `720×520` 窄窗全零裁剪。
- **首轮 Gate 2 视觉审计拦截并已 100% 修复复验的 4 项缺陷（剩余缺陷 `0`）**：
  1. **`ButtonStyle::HardOffsetBlock` + `Outline` 硬影穿透**：`button_style.rs` 原使用 `transparent_black()` 导致底层不透明硬偏移影穿透整个按钮面；改为不透明 `s.surface` 并在 `with_hard_offset` 强制 `bg.a = 1.0`，复验 `Outline`、`+ New Action`、`Reset to Preset Defaults`、`Reset`、`0%/35%/100%` 及 `NorelStepper` `-`/`+` 在 Swiss Light/Dark 下均高对比清晰可读；
  2. **`NorelSwitch` 长标签右越界裁剪**：`switch.rs` 移除 `.whitespace_nowrap()` 并补齐 `.min_w(px(0.0)).flex_1()`，复验 `NorelProgress` 卡片内长文案完整换行、`0px` 越界；
  3. **`Tactile Light` 上游 `Switch` 关态白底白滑块低对比**：`theme_colors.rs` 按 `is_dark` 引入 `switch_track_rgba` 轨道映射并补齐 6 预设 × 3 模式对比度回归单测，复验 `Desktop notifications` 关态轨道与滑块分明；
  4. **`HardOffsetPress` / `HardOffsetCard` / `BoldGridBox` 在 Mica 半透明底下的硬影穿透**：在 `apps/norel-studio/src/pages/foundations/motion.rs` 及 `foundation/norel-ui/src/{surface_style, bars_style, input_frame_style, form_inputs_style, form_controls_style}.rs` 全部强制硬影面为不透明 `a = 255` 并补充 Mica 回归单测，复验 `Atmosphere` Mica 下零阴影透底。
- **归档代表性真机截图**：[docs/assets/studio-controls-tactile.png](../assets/studio-controls-tactile.png)、[docs/assets/studio-controls-swiss.png](../assets/studio-controls-swiss.png)、[docs/assets/studio-lists-swiss.png](../assets/studio-lists-swiss.png)。
