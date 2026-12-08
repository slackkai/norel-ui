# Slice 3 垂直切片验收报告：`norel-ui` 严格超集、可编程设计系统、140/140 主题全量投影与 6 大语言重型控件统一

> **状态**：已通过独立 Windows 11 双后端全量验收（2026-12-08；`check_workspace.ps1 -RequireDualBackend` 17/17 PASS、`gpui-fast` 163/163 & `gpui-pre` 105+24 单测全绿、`0.00%` 静止 CPU、`stress_phase2.ps1` 4/4 PASS、39+ 组 Win11 全窗/窄窗与独立示例视觉审图全绿，剩余缺陷 `0`）  
> **接口冻结契约**：[docs/modules/slice3-superset-contracts.md](slice3-superset-contracts.md)  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1+）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/PATCHES.md](../PATCHES.md)

---

## 1. Slice 3 架构与五大支柱交付总览

Slice 3 将 `norel-ui` 升级为超越裸 `gpui-kit 0.12` 的**严格超集入口**：在严守纯 Rust 零 UI 内核、单一 `backend.rs` 能力缝、双后端常绿、`0` `syntect`、`0` `unsafe`、`0` `PresetId` 控件分支与 `0.00%` 静止 CPU 底线的前提下，沿五大支柱完成端到端闭环交付：

### 1.1 支柱一：可编程设计系统、HCT 数据色盘与 20 轴 `NorelScope`（`foundation/norel-design`）

- **`BorderStyle` 五态结构边框范式（`spec/differentiation.rs`）**：新增 `BorderStyle::{None, Hairline, EditorialRule, BeveledChassis, BoldInk}`（`BorderStyle::ALL` + `for_card_style`），挂载至 `StyleSpec::border_style`（带 `#[serde(default)]` 向后兼容），彻底消除浮层与重型封装中按 `PresetId` 分支的诱因。
- **HCT `DataPalette` 与 `NamedPalette`（`spec/data_palette.rs`）**：挂载于 `ColorRoles::{data, named}`（保持 `Copy`/`Eq` 与旧版 JSON 100% 兼容）：
  - **`DataPalette`**：基于 `material_colors::palette::TonalPalette` 从活跃种子色相推导出 **8 序列分类色盘**（`series: [RgbaColor; 8]`，色相偏移 `[0°, 145°, 265°, 45°, 195°, 315°, 95°, 230°]`，相邻色相差 `>= 90°` [实测 `>= 120°`]，并在 6 预设 × 6 种子 × 3 模式全量 108 组合下满足对 `surface` 与 `surface_container` `>= 3.0:1` 图形对比度），并同步生成金融 `bullish` / `bearish` 与模式感知 `grid` 栅格线色；
  - **`NamedPalette`**：模式感知的 6 组 `base` + `*_light` 命名语义色对（`red` / `green` / `blue` / `yellow` / `magenta` / `cyan`，共 12 色），完整承接 `ThemeColor` 剩余命名通道。
- **顺序无关 `DesignPresetBuilder` 与 `ContrastReport`（`preset/builder.rs`、`preset/contrast.rs`）**：
  - 提供 `DesignPreset::custom(name)` / `DesignPreset::builder(base)` 链式构造 API，支持任意组合布局、导航、卡片/按钮/输入框/开关形态、交互签名、边框、阴影、圆角、衬线开关、种子色/自定义 `#RRGGBB` Hex、明暗/OLED 模式、密度、Backdrop、动效、反馈、`DataPalette` 与 `colors_override` 回调；
  - `.build()` 保证**调用顺序无关**：先以最终配置通过 HCT 重算全套自洽色盘与 `BackdropSurfaceAlpha`，再逐项叠加显式覆写并同步关联字段；
  - **`ContrastReport`**（`DesignPreset::validate_contrast` / `DesignPresetBuilder::validate_contrast`）：自动核验 **`WCAG AAA`** 主文（`>= 7.0:1`）、**`WCAG AA`** 次文与 10 组语义前景/背景对（`>= 4.5:1`）、**`Data`** 图形对比度（8 序列 + `bullish`/`bearish` 对 `surface` & `surface_container` `>= 3.0:1`）及相邻序列 HCT 色相分离度，并提供可直接渲染的 `summary_badge()`。
- **20 轴可组合 `NorelScope`（`spec/scope.rs`，`spec/behavior.rs` 路径兼容重导出）**：扩充至 **20 个** `Option` 覆写轴（新增 `button_style`、`input_style`、`nav_style`、`border_style`、`card_shadow`、`overlay_shadow`、`use_serif_headings`、`mode_override`、`colors`），并新增三大组合原语：
  - `NorelScope::from_preset(&preset)`：捕获全部语义样式与色盘轴，同时刻意保持 `radius_override` / `surface_level` / `accent_override` 为 `None`，避免破坏子树内按钮/输入框/卡片的自然圆角层级；
  - `NorelScope::merge(&parent)`：子作用域优先，缺省轴逐项回退父作用域；
  - `NorelScope::apply_to_preset(&base)`：纯 Rust 投影出局部生效的 `DesignPreset`（跨模式/跨色板嵌套时自动将局部 `backdrop_alpha` 归为 `OPAQUE` 防半透明串色）。

### 1.2 支柱二：140/140 主题全量投影、子树作用域与 `syntect`-free 超集重导出（`foundation/norel-ui`）

- **140/140 `ThemeColor` 全量投影（`theme_colors.rs`）**：补齐最后 20 个上游字段（`chart_1..chart_5`、`chart_bullish`、`chart_bearish`、`chart_grid` 以及 12 个命名色 `red`..`cyan_light`），将主题同步率推至 **`140/140`**，并由**140 字段穷举哨兵单测**在全部 **6 预设 × 3 模式**（18 组合）下验证无一字段遗漏；同步导出 `NorelDataPalette`（别名 `NorelChartPalette`）、`active_data_palette`、`active_chart_palette` 与 `active_data_palette_for_scope`。
- **`theme_bridge.rs` 增量同步**：在 `apply_design_preset` 中同步写入 `theme.notification.margins.top = px(style.spacing.titlebar_height + 16.0)` 与 `theme.list.active_highlight = true`，确保原生通知避让各预设高度不同的自绘顶栏并保持列表高亮一致。
- **诚实局部作用域与 `NorelScopeBox`（`scope.rs`）**：遵循 [docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md) 零全局 `Theme` 劫持原则，提供 `NorelScopeBox`、`resolve_scoped_preset`、`scoped_surface_bg` 与 `scoped_heading_font`，并已完成对 **10 个既有基础原语**（`NorelSurface`、`NorelButton`、`NorelInputFrame`、`NorelSwitch`、`NorelNavRail`、`NorelTabs`、`NorelSegmentedControl`、`NorelBadge`、`NorelChip`、`NorelCallout`）及全部 Slice 3 新重型封装的统一接线，支持单窗内混排任意跨语言、跨明暗子树。
- **`upstream.rs` 策展 `syntect`-free 超集重导出**：
  - 新增并核验导出 `chart`（**7 类**图表：`AreaChart`、`BarChart`、`CandlestickChart`、`LineChart`、`PieChart`、`RadarChart`、`SankeyChart` + `RadarLabel`/`SankeyLabel`）、`plot`、`calendar` / `date_picker` / `time_field`、`dock`、`diff`、`color_picker`、`hover_card`、`pagination`、`rating`、`carousel`、`collapsible`、`clipboard`、`description_list` 与 `searchable_list`；
  - 继续排除 `ProgressCircle` 与裸无限动画 `Skeleton`，并严格禁止开启 `gpui-kit/syntect`。

### 1.3 支柱三：6 大语言重型控件封装（`foundation/norel-ui`，0 `PresetId` 分支）

全部重型封装 100% 由 `StyleSpec` 枚举与 Token（`BorderStyle`、`CardStyle`、`InputStyle`、`ShadowElevation`、`use_serif_headings`、`specular_rim_alpha`）驱动，非测试代码 **`0`** 处 `PresetId` 分支、**`0`** 处 `window.paint_path`、**`0`** 常驻 `FastRoundedClip`：

| 控件家族 | 核心模块 | 关键设计与上游怪癖攻克 |
| --- | --- | --- |
| **`NorelDialog` & `NorelSheet`** | `overlays.rs`、`overlays_style.rs` | 声明式构造器 + `apply_norel_dialog_chrome` / `norel_dialog_title` / `norel_dialog_footer`；保留上游 `FocusTrap` 与 `Presence`；新增 **`norel_sheet_leading_edge`** 在 `BorderStyle::BoldInk` 下向内容前导边注入 `2px` 实墨边条，彻底击败上游 `Sheet` 在 `refine_style` 后覆写 `.border_*_1()` 的限制，同时保留自定义无模糊 `HardOffset` 阴影 |
| **`NorelPopover` & `NorelTooltip`** | `overlays.rs`、`overlays_style.rs` | `NorelPopover` 强制 `.appearance(false).arrow(false)`（**`0` `paint_path`**），内置通用 `TriggerBox`（`Selectable + IntoElement`）允许直接挂接 `NorelButton` 或任意 GPUI 元素；`NorelTooltip` 通过 `refine_style` 施加全套 6 语言表面、Swiss `2px` 墨框、硬/柔阴影与字体 |
| **`NorelRoot` 自动 Chrome** | `root.rs` | `open_dialog` / `open_sheet` / `push_toast` 自动前置施加 6 语言 Chrome，并新增 `open_norel_dialog` / `open_norel_sheet` 声明式便捷方法 |
| **`NorelDropdownMenu` & `NorelMenuItem`** | `menu.rs` | 构建于 `NorelPopover` 之上，绕过上游 `PopupMenu` 无 `Styled` 钩子与 `DropdownMenu` 仅绑 `Button` 的双重限制；支持任意触发器、图标、内嵌 `NorelKbd` 快捷键、勾选态、分组、分隔线、Danger 项与点击自动收起 |
| **`NorelSelect<D>` & `NorelCombobox<D>`** | `picker.rs`、`picker_style.rs` | 内层清除上游默认边框与聚焦环（`.appearance(false).border_0().focus_ring(false)`），外层复用 6 态 `InputStyle` 帧渲染，完整保留键盘导航、搜索过滤、多选与虚拟化下拉 |
| **`NorelTableFrame` & `NorelTreeFrame`** | `data_views.rs` | `NorelTableFrame::from_data_table` 强制 `DataTable::bordered(false)` 并将外层 `NorelSurface` 卡片与内层非圆角溢出容器严格分离（0 双边框、0 常驻 `FastRoundedClip`）；`NorelTreeFrame` 为上游 `Tree` 提供标题/徽章/工具栏/页脚槽位 |
| **`NorelChartCard` & `NorelChartLegendItem`** | `chart_card.rs` | 托管上游 `PlotElement` 图表并默认 `200px` 稳定高度，自动通过 `active_data_palette_for_scope` 渲染 HCT 图例色块、指标大字、变化徽章与底注 |

### 1.4 支柱四：`NorelApp` 零样板启动器与独立消费者 DX

- **`NorelApp`（`foundation/norel-ui/src/app.rs`）**：零样板桌面启动器，内置宿主能力检测、`Assets` 加载、`init_norel_ui`、自定义 `DesignPreset` 应用、`bind_standard_norel_keys`、末窗退出守卫、`frameless_window_options`、`NorelRoot::wrap` 与运行期 Backdrop 极性同步，全程零 `unwrap`/`expect`。
- **`foundation/norel-ui/build.rs`**：遵循 [docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) §5，在 Win11 MSVC 默认 `backend-gpui-fast` 下通过 `cargo:rustc-link-arg-examples=/MANIFEST:EMBED` 为独立示例嵌入 ComCtl32 v6 清单，确保 `cargo run -p norel-ui --example <name>` 零 `0xC0000139` 直接运行且绝不污染下游库或 Studio 链接。
- **3 个独立可运行示例（`foundation/norel-ui/examples/`，双后端可编译、零 `unsafe`/`unwrap`）**：
  1. `hello_norel.rs`：`NorelApp` 极简启动 + 6 语言实时切换 + `NorelTitlebar` / `NorelTabs` / `NorelSwitch` / `NorelCommandPalette`（`Ctrl/Cmd+K`）；
  2. `custom_brand_theme.rs`：通过 `DesignPresetBuilder` 构造自定义第 7 套风格 `"Studio Amber"`（`#C67A1E` + `BeveledChassis` + `HardOffsetBlock` + 衬线标题 + 实时 `ContrastReport` 徽章），并在单窗内用 `NorelScopeBox` 左右并排渲染 Dark Tactile 与 Light Paper；
  3. `data_and_overlays.rs`：全量演示 `NorelDialog`、`NorelSheet`、`NorelPopover`、`NorelTooltip`、`NorelDropdownMenu`、`NorelSelect`、`NorelTableFrame`（真实 `DataTable`）、`NorelTreeFrame`（真实 `Tree`）与 `NorelChartCard`（真实 HCT `AreaChart` + `BarChart`，`.appear(false)` 零静止 CPU）。
- **CI 门禁升级（`tools/check_workspace.ps1`）**：新增示例数量校验（`>= 3`）以及双后端 `cargo check -p norel-ui --examples`（`backend-gpui-fast` & `backend-gpui-pre`），防止示例与核心库 API 漂移。

### 1.5 支柱五：`apps/norel-studio` 深度集成展示升级

- **`Styles & Materials`（`materials.rs`、`materials_mixer.rs`、`mixer_state.rs`、`actions_slice3.rs`）**：
  - **Live Custom Theme Mixer**：可视化实时混搭 `DesignPresetBuilder` 轴 + 实时 `ContrastReport` WCAG/Data 评分徽章 + `NorelScopeBox` 预览 + 全局应用/重置；
  - **Nested `NorelScope` Split**：单窗并排渲染可交互的 Dark Tactile 硬件面板与 Light Paper 编辑区，零模式串色；
  - **HCT Data & Named Palette Swatch Strip**：展示 8 序列 `C1..C8`（含实测对比度）、`bullish`/`bearish`/`grid` 及 6 组命名色对；
  - 6 预设同屏对比卡切换为真实 `NorelScope::from_preset` + `NorelSurface::scope(...)` 驱动。
- **`Overlays & Feedback`（`overlays.rs`、`pages/components/overlays.rs`）**：Dialog / Sheet / Toast 全面升级为 6 语言 Chrome 与 `NorelButton` 页脚（含 Swiss `2px` Sheet 前导边），裸 `Popover` 升级为 `NorelPopover`，新增 `NorelDropdownMenu` 与 `NorelTooltip` 演示。
- **`Lists & Data Views`（`lists.rs`、`lists_superset.rs`、`lists_charts.rs`）**：工具栏升级为 `NorelSelect` / `NorelInputFrame` / `NorelDropdownMenu` / `NorelSwitch` / `NorelTooltip`，新增 `NorelCombobox`、真实 `DataTable`（`NorelTableFrame`）、真实 `Tree`（`NorelTreeFrame`）以及 3 张真实 `NorelChartCard`（`AreaChart`、`BarChart`、`CandlestickChart`，均 1 行接入 `active_chart_palette(cx)` 且 `.appear(false)`）。

---

## 2. Windows 11 Release 真机基准、静止 CPU、压测与独立示例实证

独立复验硬件与构建口径（来自 `verifier-s3` 报告 `#112` 与终版打磨复验 `#117`）：
- **Release 构建产物（`backend-gpui-fast` LTO）**：终版 `norel-studio.exe` 体积 **`39.66 MiB`**（**`41,587,712` bytes**；打磨前初验 `#112` 为 `41,586,176` bytes）；
- **显示适配器**：DXGI `[0]` **`NVIDIA GeForce RTX 4060 Laptop GPU`（`7956 MiB` VRAM）** / `[1]` `Intel(R) UHD Graphics`。

### 2.1 重型数据视图与多图表稳态空闲实测

| 实测场景（Release `norel-studio.exe`，`1200×760`） | 稳态前台空闲 CPU（6s 稳定 + 5s 采样） | 独显 `Private Working Set` | 备注 |
| --- | --- | ---: | --- |
| `Lists & Data Views`（`--page lists --preset swiss --theme light`，真实 `DataTable` + `Tree` + `AreaChart` + `BarChart` + `CandlestickChart` 同屏可见） | **`0.00%`** total / **`0.00%`** 1-core（**`0.00 ms / 5.00 s`**） | **`35.08 MiB`** *(WS `94.36 MiB`, Commit `93.52 MiB`, `Ex2=True`)* | `NVIDIA GeForce RTX 4060 Laptop GPU`；全矢量图表与表/树同屏稳态绝对零轮询 |

### 2.2 `tools/stress_phase2.ps1` 稳定性与防穿透回归（4/4 PASS）

| 压测项 | 实测结果 | 门禁要求 | 结论 |
| --- | --- | --- | :---: |
| Test 1 · 交互动效 / 导航内存漂移 & 前台空闲 CPU | `MotionDrift = -1.37 MiB`、`NavDrift = +0.08 MiB`、`IdleCPU = 0.00%` | 漂移 `<= +3.0 MiB`、`IdleCPU < 1.0%` | **PASS** |
| Test 2 · 最小化后台 CPU | `BgCPU = 0.00%`（`0 ms / 2000.7 ms`） | `< 1.0%` | **PASS** |
| Test 3a · Sheet 滚轮防穿透 & 退出 | `ListDiff = 0.000%`、Esc 关闭变化 `77.161%`、优雅退出 `50.2 ms` | `ListDiff < 0.5%` | **PASS** |
| Test 3b · Dialog 滚轮防穿透 & 退出 | `ListDiff = 0.000%`、Esc 关闭变化 `98.704%`、优雅退出 `50.4 ms` | `ListDiff < 0.5%` | **PASS** |
| 崩溃与进程清理 | **`0`** 崩溃、**`0`** 孤儿进程 | `0` | **PASS** |

### 2.3 独立消费者示例 Win11 MSVC 真机冒烟实证

- **目标产物**：`custom_brand_theme.exe`（`cargo run -p norel-ui --example custom_brand_theme`，默认 `backend-gpui-fast`，Win11 MSVC）；
- **实测结果**：通过 `foundation/norel-ui/build.rs` 嵌入的 ComCtl32 v6 清单干净启动，**ZERO `0xC0000139`**；`PrintWindow` 实拍 `1477×951` 全不透明成图（正确渲染自定义第 7 风格 `"Studio Amber"`、`WCAG AAA 14.1:1 · Data 4.0:1` 徽章与嵌套 Dark Tactile / Light Paper `NorelScopeBox`）；优雅退出 **`code=0`**（`83.3 ms`），**`0`** 孤儿进程。

---

## 3. 双后端门禁、静态红线审计与 Win11 视觉验收实证

### 3.1 工作区自动化门禁与双后端单测

1. **`pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend`**：**`17/17 PASS`**（`0 FAIL`, `0 SKIP`）：
   - 完整覆盖 `cargo fmt --all -- --check`、`clippy -D warnings`、`cargo test --workspace`、`zero-syntect`、`zero-agpl/gpl`（`default: 785`、`norel-ui-pre: 780`、`norel-studio-pre: 780` crates，0 违规协议）、`patch policy`（[docs/PATCHES.md](../PATCHES.md) 校验通过）、双后端 `norel-ui` & `norel-studio`、新增 **`norel-ui examples count (>= 3)`**（`hello_norel`、`custom_brand_theme`、`data_and_overlays`）、新增双后端 **`check norel-ui --examples [backend-gpui-fast & backend-gpui-pre]`**、`zero-ui core isolation`，以及 3 端跨平台编译（`aarch64-apple-darwin`、`aarch64-linux-android`、`x86_64-unknown-linux-gnu`）。
2. **双后端全量测试与零警告**：
   - **`backend-gpui-fast`（默认）**：`cargo clippy --workspace --all-targets -- -D warnings` **`0`** 警告；**`163/163`** 单测 PASS（`norel-design` **`34`**、`norel-ui` **`105`** 含 **140/140 `ThemeColor` 穷举哨兵单测**、`norel-studio` **`24`**）；
   - **`backend-gpui-pre`（备选）**：`norel-ui` **`105`** + `norel-studio` **`24`** = **`129/129`** 单测 PASS，`0` 失败；
   - **`Cargo.lock` 与双后端 `cargo tree`**：**`0` `syntect`**。

### 3.2 静态红线与规模硬审计（全工作区 `187` 个 `.rs` 文件，含 `examples/` 与 `build.rs`）

| 审计项 | 实测结果 | 门禁要求 |
| --- | --- | --- |
| `unsafe`（3 crate 根、3 示例、双 `build.rs` 均开启 `#![forbid(unsafe_code)]`） | **`0`** 命中 | `0` |
| 非测试 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()` | **`0`** 命中 | `0` |
| `foundation/norel-ui/src/` 非测试 `PresetId::*` 分支 | **`0`** 命中 | `0` |
| `#[cfg(feature = "backend-gpui-*")]` 隔离 | `foundation/norel-ui/src/` 除 `backend.rs` 与 `lib.rs` 外 **`0`** 命中（Studio 仅 `main.rs` 互斥守卫） | 单一适配缝 |
| `foundation/norel-ui/src/` `window.paint_path` 调用 | **`0`** 命中 | `0` |
| 常驻 `.rounded().overflow_hidden()` | **`0`** 命中（仅 `backend.rs:79` 瞬态动画路径） | `0` |
| 单文件行数门禁（全仓 **187** 个 `.rs` 文件） | **`187/187` 全部 `<= 450` L**（最大 `447` L：`titlebar.rs` / `switch_physics.rs` / `feedback_effects.rs` / `button.rs`） | `<= 450` L |
| 单函数行数门禁（Slice 3 全部新增/修改函数） | **`0` 处 `> 100` L**（Slice 3 最大函数 `<= 96` L；透明记录历史未触碰的 Slice 1 `expand.rs::render` `107` L） | `<= 100` L |

### 3.3 Win11 全窗/窄窗视觉审图与终版排版打磨闭环（39+ 组 PNG）

在 Win11 Release `norel-studio.exe` 与独立示例 `custom_brand_theme.exe` 上通过 `PrintWindow` 实拍并逐帧目视核验 **`39+` 组 PNG**（覆盖 `1200×760` 与窄窗 `720×520`，全程 `0` 孤儿进程、`0` 临时残留文件）：

- **全景覆盖**：
  - **Dialogs（4 预设）**：Swiss（`2px` 实墨框、`0px` 角、`HardOffsetBlock` 按钮页脚）、Tactile（阳极倒角 + 凸起键帽）、Paper（衬线标题 + 暖纸 + `InkStamp`）、Atmosphere Dark（Mica 磨砂玻璃 + `1px` 高光棱）全部清晰无串色；
  - **Sheets（2 预设）**：Swiss（`2px` 前导实墨边条全高锐利 + 左向无模糊硬影，零杂散内线）、Tactile（阳极倒角抽屉 + 信号橙键帽）；
  - **Lists & Charts（4 预设，顶屏 + 滚屏）**：`NorelCombobox`、`DataTable`、`Tree`、`AreaChart`、`BarChart`、`CandlestickChart`、`NorelSelect`、`NorelInputFrame`、`NorelDropdownMenu`、`NorelSwitch`、`NorelTooltip` 全部零标签重叠，柱形圆角按语言自适应（Swiss `0px` 锐角，其余语言柔和圆角）；
  - **Materials（3 预设，顶屏 + 滚屏）**：6 预设 `NorelScope` 对比卡、Live Custom Theme Mixer（`DesignPresetBuilder` + 实时 WCAG 徽章 + `NorelScopeBox` 预览）、Nested `NorelScope` Split（Dark Tactile 并排 Light Paper 零串色）以及 HCT Data/Named Palette 色板条；
  - **窄窗 `720×520`（3 页）**：Swiss Lists、Paper Materials 与 Tactile Overlays 均零边框裁剪。
- **Gate 4 检出并已于 `#114` 修复、`#117` 复验 100% 闭环的 2 项排版打磨（最终剩余缺陷 `0`）**：
  1. **`Materials` 8 序列 HCT 色板 `7 + 1` → 对称 `4 + 4`（窄窗 `2 + 2 + 2 + 2`）**：`apps/norel-studio/src/pages/foundations/materials_mixer.rs`（`379` L）将 `C1..C8` 重排为两行平衡的 4 卡组对布局（每组两对 `min_w(228px)`、单卡 `min_w(110px)`），复验 `1200×760` 呈精确 **`4 + 4`**、`720×520` 呈精确 **`2 + 2 + 2 + 2`** 零裁剪；
  2. **`Lists` Inspector 展开态 `DataTable` 右列裁剪 → 5 列全显无裁剪**：`apps/norel-studio/src/pages/components/lists_superset.rs`（`377` L）精调 `AUDIT_COLS` 5 列总宽至 `406px`（`120 / 68 / 76 / 74 / 68`）并赋予 `NorelTableFrame` `.flex_basis(px(424.0))` 与 `NorelTreeFrame` `.flex_basis(px(260.0))` 响应式折行，复验 `1200×760` 下 5 列（`Package` / `Version` / `Channel` / `Coverage` / `Updated`）**100% 完整无裁剪**，宽屏自动左右并排，窄窗 `720×520` `0px` 右溢。
- **归档代表性真机截图**：
  - [docs/assets/studio-dialog-swiss.png](../assets/studio-dialog-swiss.png)（Swiss Light 6 语言 `NorelDialog` + `2px` 墨框 + `HardOffsetBlock` 页脚）
  - [docs/assets/studio-charts-swiss.png](../assets/studio-charts-swiss.png)（Swiss Light `NorelChartCard` + HCT `AreaChart` / `BarChart` / `CandlestickChart`）
  - [docs/assets/studio-nested-scope-palette.png](../assets/studio-nested-scope-palette.png)（Paper Light 单窗 Dark Tactile / Light Paper Nested `NorelScope` Split + 对称 `4 + 4` HCT 色板）
  - [docs/assets/example-custom-brand-theme.png](../assets/example-custom-brand-theme.png)（独立示例 `custom_brand_theme` `"Studio Amber"` 第 7 风格 + 实时 WCAG 徽章 + 嵌套 `NorelScopeBox`）

---

## 4. Slice 3.5 — UX Polish & Fluid Motion Addendum

> **状态**：已通过独立 Windows 11 视觉/像素与双后端终验（`#130` 独立审验 + `segmented.rs` 函数行数收口复验；`check_workspace.ps1 -RequireDualBackend` **17/17 PASS**、fast **`169/169`** & pre **`109 + 26`** 单测全绿、`191/191` `.rs` 文件全部 `<= 450 L`、`0.0000%` 动效稳态空闲 CPU、`stress_phase2.ps1` **4/4 PASS**）

### 4.1 四项 UX 与流体动效修复闭环

1. **`NorelFeedbackLayer` 贴合修复（`feedback.rs`、`feedback_layers.rs`、`feedback_effects.rs`）**：将反馈层容器改为 `flex-col` 全高拉伸并按外层边框宽度扣减内嵌圆角（border-inset radii），同时在绘制期施加防御性边界裁剪；`Motion` 页 `Elastic Ripple` 涟漪/悬停着色与 `Mechanical Crisp` `1px` 悬停框 100% 紧贴卡片内缘，消除底部残留带与双层边框。
2. **`TonalBlocks` 顶角对称修复（`studio_shell/stage_shells.rs`）**：修复 Tonal 舞台容器右上角圆角缺失问题，Inspector 展开与收起状态下舞台左上/右上角均呈现对称 **`20px`** 圆角，且与 `FloatingIsland` 均实现 Inspector 收起零尾部空隙。
3. **全域流体滚动、抽屉、导航滑块与控件弹簧升级**：
   - **`NorelSmoothScroll`（`smooth_scroll.rs`）**：平滑惯性滚轮包装器（全自动静止收敛、零闲置轮询）；
   - **`NorelDrawerReveal`（`drawer_reveal.rs`）**：无过冲弹簧侧栏/Inspector 抽屉开合与间距同步插值；
   - **`NorelNavRail` 宽度弹簧 + `NorelExpand` 头部收折（`nav_rail.rs`、`nav_rail_motion.rs`）**：支持收折的导航栏平滑过渡至图标栏且零搜索头裁剪（`TonalNavRail` 遵循 `supports_collapse() == false` 保持固定 `80px` 轨道）；
   - **`indicator_glide`（`indicator_glide.rs`）**：为 `NorelSegmentedControl` 与 `NorelTabs` 注入布局实测驱动的同排水平弹簧滑块（跨排自动瞬间对齐）；
   - **控件微动效与页面切换**：新增 `NorelPopover` / `NorelDropdownMenu` 入场过渡、`NorelCheckbox` / `NorelRadioGroup` 勾选弹簧与 Studio **`130ms`** 页面淡入切换。
4. **`SettingsPattern` 底部提交栏与零位移脏态胶囊（`patterns/settings*.rs`）**：将未保存提示迁移至底栏（`NorelExpand` 顶边框贴底展开），并通过 `NorelStableSlot` 预占位锁定分类计数胶囊与 `Modified` 徽章。Win11 `1502×951` 前后对比像素审计实证：拖动 `Interface Zoom`（`100% → 110%`）后，顶栏、侧栏标签/副标题、右栏标题与其余设置行共 **`0 / 392,900`** 像素发生偏移（`maxDelta = 0`，严格 `0px` 垂直抖动）。

### 4.2 独立复验指标汇总（`#130` + `segmented.rs` 红线收口）

| 复验维度 | 实测结果 | 结论 |
| --- | --- | :---: |
| `tools/check_workspace.ps1 -RequireDualBackend` | **`17/17 PASS`**（`0 FAIL`, `0 SKIP`） | **PASS** |
| 双后端单测（`backend-gpui-fast` / `backend-gpui-pre`） | fast **`169/169`**（`34` design / `109` ui / `26` studio）；pre **`109 + 26`**（`0` 失败） | **PASS** |
| 全仓静态红线（`191` 个 `.rs` 文件） | **`191/191`** 全部 `<= 450 L`（最大 `449 L`：`feedback.rs` / `overlays.rs`）；`segmented.rs` **`440 L`**（`render_segment_item` 拆出 `attach_segment_content` 后由 `101 L` 降至 **`75 L`**）；`0` `unsafe`/`unwrap`/`PresetId`/`paint_path`/`syntect`/常驻圆角裁剪 | **PASS** |
| 动效后稳态前台空闲 CPU（Release `norel-studio`，`GetProcessTimes`） | 连续两段 `4.5s` 采样均 **`0.0000%`** total / **`0.0000%`** 1-core（`0.000000s / 4.50s`） | **PASS** |
| `tools/stress_phase2.ps1` 稳定性压测 | **`4/4 PASS`**（`MotionDrift = -1.22 MiB`、`NavDrift = +1.20 MiB`、`BgCPU = 0.00%`、浮层防穿透 `0%`、`0` 孤儿进程） | **PASS** |
| `SettingsPattern` 脏态像素零位移实证（`1502×951`） | 静态区域 **`0 / 392,900`** 像素变化（`maxDelta = 0`） | **PASS** |

---

## 5. Slice 3.6 — Visual Craftsmanship & All-Pattern Motion Polish Addendum

> **状态**：已通过独立 Windows 11 双后端与视觉/像素终验（`#145` 独立审验 + `final-polish-commit` 两项收口复验；`check_workspace.ps1 -RequireDualBackend` **17/17 PASS**、fast **`178/178`** & pre **`117 + 27`** 单测全绿、`195/195` `.rs` 文件全部 `<= 450 L`、`0.0000%` 动效后稳态空闲 CPU、`stress_phase2.ps1` **4/4 PASS**、剩余缺陷 `0`）

### 5.1 核心视觉工艺与全 Pattern 动效打磨

1. **混合 SDF + 量化 Slug GPU Bézier `PathBuilder::stroke` 环形 `NorelProgress`（`progress.rs`、`progress_render.rs`、`progress_tests.rs`）**：
   - 将圆环轨道与进度弧升级为解析抗锯齿混合渲染（整圆底轨与 `100%` 满环解析 SDF 渲染、局部进度弧经量化千分位 Slug GPU Bézier `PathBuilder::stroke` 绘制），彻底消除圆环锯齿与“毛边”（scalloping）；
   - 按设计语言自动切换端帽风格：Swiss 采用 `LineCap::Butt` 硬切平端，其余语言采用 `LineCap::Round` 柔圆端帽；
   - 新增千分位量化弹簧数值过渡（`35% → 100% → 68%` 丝滑过渡且收敛后自动停帧，`0.0000%` 稳态空闲 CPU）。
2. **`ScrollbarVisibility` 与全局细微滚动条（`smooth_scroll.rs`、`smooth_scroll_tests.rs`、`theme_bridge.rs`、`theme_colors.rs`、`nav_rail.rs`、`nav_rail_items.rs`）**：
   - 统一推出 `ScrollbarVisibility` 与 `norel_slim_scrollbar` 封装：`8px` 透明轨道、`3.5px → 5.5px` 悬停/滚动滑块、`ScrollbarMode::Scrolling` 全局默认策略，并在 `<= 110px` 窄轨（如 `80px` `TonalNavRail`）自动隐藏滚动条（零冗余 `Scrollbar::vertical` / `.vertical_scrollbar(` 泄漏至 `smooth_scroll.rs` 之外）；
   - 同步微调 `TonalNavRail` 垂直韵律（`pad.top = 2px`、项内 `gap = 2px`、`TONAL_ITEM_GAP = 5px`），在 `1200×760`（150% DPI）下首屏 11 项至 `"Settings"` 100% 完整无裁切，底缘留白 **`15.3px`** 逻辑像素（`23px` 物理像素）。
3. **全 5 大 Pattern 数学同心圆角体系与全链路动效（`patterns/pattern_chrome.rs`、`pattern_chrome_tests.rs`、`patterns/*.rs`、`studio_shell/stage_shells.rs`）**：
   - 建立 `pattern_chrome.rs` 统一同心圆角推导契约，贯通全部 5 套应用 Pattern（`ChatAgentPattern`、`FileBrowserPattern`、`KnowledgePattern`、`MiniWorkbench`、`SettingsPattern`）：**`Tonal`** `20px → 12px` 无边框悬浮色块、**`Atmosphere`** `14px → 8px` 透明玻璃面（零不透明 Canvas 底盒）、**`Tactile`** `8px → 4px` 阳极硬件面板，彻底消除直角凸出与冗余分隔线；
   - 全 Pattern 统一接入 `NorelDrawerReveal`（侧栏/预览收起 `0px` 死缝）、`NorelExpand`、`NorelSmoothScroll`、滑块式 `NorelSegmentedControl`（如 Chat `Fast/Balanced/Deep`、Knowledge `Read/Edit`、Settings `Choice`）、`NorelFeedbackLayer` 文件行交互反馈与 `wrap_content_fade` 内容切换淡入；
   - 同步修复全部 7 项视觉微瑕（`Chat` `"Tool-verified"` / `"4 msgs"` 对齐、`Files` 左对齐 `/` 折行等宽 `Path` 与单行 `SOURCE PREVIEW` 省略、`Workbench` `DIAGNOSTIC STREAM` 省略号与 `"Pinned Only"` 字号匹配、`Settings` 悬浮脏态条严格零位移）。

### 5.2 Slice 3.6 独立复验与终版收口指标

| 复验维度 | 实测结果 | 结论 |
| --- | --- | :---: |
| `tools/check_workspace.ps1 -RequireDualBackend` | **`17/17 PASS`**（`0 FAIL`, `0 SKIP`） | **PASS** |
| 双后端单测（`backend-gpui-fast` / `backend-gpui-pre`） | fast **`178/178`**（`34` design / `117` ui / `27` studio）；pre **`117 + 27`**（`0` 失败，`0` 警告） | **PASS** |
| 全仓静态红线（`195` 个 `.rs` 文件） | **`195/195`** 全部 `<= 450 L`（最大 **`449 L`**）；修改函数全部 `<= 85 L`（`mini_workbench_toolbar.rs::render_toolbar_actions` **`67 L`**、`overlays.rs::render_scroll_bleed_stage` **`50 L`**）；`0` `unsafe`/`unwrap`/`PresetId`/`syntect`/常驻圆角裁剪/越界裸 `Scrollbar` | **PASS** |
| 动效后稳态前台空闲 CPU（`NorelProgress` `35%→100%→68%` 后） | 连续两段 `4.5s` 采样均 **`0.0000%`**（`0.000 ms / 9.0s` 累计） | **PASS** |
| `tools/stress_phase2.ps1` 稳定性压测 | 稳态 **`4/4 PASS`**（`MotionDrift = +0.26 MiB`、`NavDrift = +0.01 MiB`、`IdleCPU = 0.00%`、`BgCPU = 0.00%`、Sheet/Dialog `ListDiff = 0%`、`0` 孤儿进程） | **PASS** |
| `SettingsPattern` 脏态像素零位移实证（`100% → 110%`） | 静态区域 **`0 / 446,535`** 像素变化（严格 `0px` 偏移） | **PASS** |
| `TonalNavRail` `1200×760` 底部留白与无滚动条复验 | `0` 滚动条；`"Settings"` 完整无裁切，底缘留白 **`15.3px`** 逻辑像素（`23px` 物理像素）；`0` 孤儿进程 | **PASS** |
| 归档代表性真机截图 | [docs/assets/studio-chat-tonal.png](../assets/studio-chat-tonal.png)、[docs/assets/studio-files-tonal.png](../assets/studio-files-tonal.png) | **PASS** |
