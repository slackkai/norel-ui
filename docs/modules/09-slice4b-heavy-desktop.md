# Slice 4B 垂直切片验收报告：10 大 8 语言重型桌面组件、63 项注册表与零漂移桌面运行时

> **状态**：已通过独立 Windows 11 双后端全量验收、运行时工程化根治、视觉与交互打磨及终版复验（2026-12-09；`check_workspace.ps1 -RequireDualBackend` **17/17 PASS**、`backend-gpui-fast` **240/240 PASS** & `backend-gpui-pre` **145 + 41 PASS**、`248/248` `.rs` 文件全部 `<= 450 L` [最大 **`449 L`**]、`0.00%` 6 组稳态空闲 CPU、`stress_phase2.ps1` 连续 **3/3 轮 4/4 PASS** [`NavDrift = +0.47 / 0.00 / +0.23 MiB`]、Win11 实机视觉与 `105–218` 节点 UIA 审计全绿，阻塞缺陷 **`0`**）  
> **接口冻结契约**：[docs/modules/slice4b-heavy-desktop-contracts.md](slice4b-heavy-desktop-contracts.md)  
> **Slice 4 契约修订**：[docs/modules/slice4-agent-a11y-styles-contracts.md](slice4-agent-a11y-styles-contracts.md)（§2.1 `CrispPerimeter` 1px 表面缝修订）  
> **Agent 协作指南与参考契约**：[docs/agent/norel-ui-skill.md](../agent/norel-ui-skill.md) · [docs/examples/norel.toml](../examples/norel.toml)  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1+）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/PATCHES.md](../PATCHES.md)

---

## 1. Slice 4B 架构与四大支柱交付总览

Slice 4B 补齐了原生桌面应用最后一块高复杂度组件拼图——将 Dock 多面板工作区、代码 Diff、日期时间与取色器、手风琴/分页/星级评分/悬停卡片全部收口为 **10 个纯 Token 驱动的 8 语言一等公民封装**，同步将 Agent 组件注册表扩展至 **63 项**（CI 逐字编译验真扩至 **27 条**）、新增第 **4** 个独立可执行示例 `desktop_workspace`，并在 Windows 11 真机压测与视觉打磨中完成了 **Win32 栈溢出根治** 与 **零漂移页面过渡改造**，严守 `0` 新外部依赖、`0` `syntect`、`0` `unsafe`、`0` 非测试 `PresetId::*` 分支、`0` 差异化枚举新变体与 `0.00%` 稳态空闲 CPU 红线。

### 1.1 支柱一：10 大 8 语言重型桌面组件封装（`foundation/norel-ui/src/`）

所有新卡片壳统一经 `surface_style::resolve_surface_visual` + `surface::paint_surface_container` 渲染，严格遵守 **`FastRoundedClip` 零命中铁律**——绝不在上游内置 `.overflow_hidden()` 节点上追加 `.rounded(..)`，外层圆角卡片采用统一同心结构内边距公式 `concentric_inset_px(r, border) = (r * 0.3).ceil() + border`（`Swiss 2px` / `Precision 3px` / `Tonal 6px` / `Atmosphere 6px` / `Tactile 4px` / `Ceramic 6px` / `Terminal 2px` / `Paper 2px`），并在 `upstream.rs` 补充策展重导出（`DiffChangeIndicator`、`DiffHunkSeparator`、`AnyDrag`、`DragPanel`、`NodeId`、`TabGroupContext`、`panel_handle`）：

| 组件 | 源文件 | 核心 8 语言与工程特性 | 键盘与 AccessKit 语义 |
| --- | --- | --- | --- |
| **`NorelDockSkin` / `NorelDockFrame`**（含 `NorelDockHandle`、`NorelDockSettings`） | `dock_skin_style.rs`、`dock_skin.rs`、`dock_tabs.rs` | 装饰上游 `DockSkin`：在全部上游裁剪钩子（`frame`/`center_frame`/`split_frame`/`content_frame`）内保持 **`0` `.rounded(`**；8 套纯 Token 差异化 `GroupBorder`（`None`/`All1`/`Rules`/`Gap`）与 `TabIndicator`（`Underline`/`InkBlock`/`ReverseVideo`/`Keycap`/`GlassPill`/`TonalPill`）；`NorelDockFrame` 外层同心内边距 + 左/底/右停靠切换钮；`NorelTabGroupSkin::content_frame` 对齐面板内边距（`spacing.sm` / `spacing.md`） | `Role::TabList("Panels")` + `Role::Tab`；`Left`/`Right`/`Home`/`End` 循环切换后立即 `tab_list_focus.focus(window, cx)` 保持标签栏焦点不流失，`Tab` 正常进入活跃面板 |
| **`NorelDiffFrame`** | `diff_view.rs` | 8 语言卡片壳包裹 Split & Unified 视图；提供 `state_from_patch` 便捷构造、等宽路径/文件数标题（`FontWeight::MEDIUM`）、`+added` / `−removed` `NorelBadge`、`NorelSegmentedControl` 模式切换、`fill_height(bool)` 填满停靠窗格；强制 **`.syntax_highlight(false)` → `0` `syntect`** | `Role::Document`；`Tab` 进入 Diff、方向键滚动、`Ctrl+C` 复制 |
| **`NorelCalendarFrame`** | `datetime_style.rs`、`datetime.rs` | 经 `resolve_calendar_frame_visual` 渲染 8 语言外框与同心内边距；支持多月并排、标题行（Paper 自动衬线）与等宽选中日期页脚（`Date::format("%Y-%m-%d")`），**零 `jiff` 依赖** | `Role::Grid`；方向键切换日期、Enter 选中 |
| **`NorelDatePicker`** | `datetime.rs` | 接入共享 6 态 `InputStyle` 选择器框架（`appearance(false)` + `.focus_ring(false)`）；支持 `placeholder`、`cleanable`、多月与 `DateRangePreset` | `Role::ComboBox`；Enter/Space 展开、Escape 关闭、Delete 清除 |
| **`NorelTimeField`** | `datetime_style.rs`、`datetime.rs` | 通过 `time_field_null_style()` 剥离上游边框并套用共享选择器外框；左侧首字符内边距对齐 `NorelDatePicker`，`invalid(true)` 呈现危险描边 | `Role::SpinButton`；`Left`/`Right` 切段、`Up`/`Down` 步进、数字直输 |
| **`NorelColorPicker`** | `color_picker.rs` | 触发器高度严格对齐 `input_h(size)`，内嵌降一级尺寸的内凹色票（`swatch_metrics`）、等宽 `#RRGGBB` 读数与可选 WCAG 表面对比度徽章，复用 `field_label_typography` | `Role::ComboBox`；Enter/Space 展开、方向键选色、Escape 关闭 |
| **`NorelAccordion`**（含 `NorelAccordionItem`） | `extras.rs`、`extras_style.rs` | 外层 8 语言卡片壳 + 强制 **`.bordered(false)`**（彻底避开上游默认 `FastRoundedClip`）；按语言绘制分隔线，无圆角条目底色，遵循 `reduce_motion` | `Role::Button` 折叠触发器；`Tab` 聚焦、Enter/Space 展开折叠 |
| **`NorelPagination`** | `extras.rs`、`extras_style.rs` | 基于 `gpui_kit::base::Pagination` 与 `NorelButton` 页码单元（当前页自动继承语言 `ButtonStyle`），支持紧凑模式与光学垂直居中的 **`IconName::Ellipsis`** | `Role::Navigation`（可自定义 `aria_label`）；`Tab` 遍历、Enter/Space 切页 |
| **`NorelRating`** | `extras.rs`、`extras_style.rs` | 纯 SVG 星标（`IconName::{Star, StarFill}`，**0 `paint_path`**）、共享 `field_label_typography` 与仅键盘焦点环 | 自建 **`Role::Slider`** + 数值范围语义；`Left`/`Right`/`Up`/`Down`、`Home`/`End`、`0–9` 快捷评分 |
| **`NorelHoverCard`** | `extras_hover.rs` | `HoverCard::appearance(false)` 复用 `NorelPopover` 全套 8 语言浮层外观（`paint_popover_surface`），显式设置 **`Overflow::Visible`** 防止 `HardOffset` / `SoftSculpted` / `SpecularGlass` 阴影被上游 `.overflow_hidden()` 裁切 | `Role::Dialog`（指针悬停辅助预览，默认 `600ms` / `300ms` 延迟） |

### 1.2 支柱二：Agent 组件注册表（`53 → 63`）与 CI 逐字编译防漂移（`17 → 27`）

- **`ComponentRegistry` 扩至 `63` 项（`schema_version = 1`）**：新增 `foundation/norel-design/src/registry/desktop_entries.rs`（`229 L`），横跨 6 大分类录入全部 10 个重型桌面组件（`Controls +1` [`rating`]、`Inputs +4` [`calendar-frame`、`date-picker`、`time-field`、`color-picker`]、`Navigation +1` [`pagination`]、`DataDisplay +2` [`diff-frame`、`accordion`]、`Overlays +1` [`hover-card`]、`MotionLayout +1` [`dock-skin`]），`foundation/norel-design/Cargo.toml` 依然严格保持**恰好 3 个外部依赖**（`material-colors`、`serde`、`serde_json`）。
- **CI 逐字编译与防漂移守卫扩至 `27` 条（`foundation/norel-ui/tests/registry_snippets.rs`）**：`SNIPPET_VERIFIED_IDS` 从 `17 → 27` 全覆盖 Slice 4B 全部 10 个新组件，在 `backend-gpui-fast` 与 `backend-gpui-pre` 双后端下真实编译校验全部 `example_rust` 表达式，并通过去空白字符串比对杜绝文档与 API 漂移。
- **契约与协作指南同步**：新增冻结契约 [docs/modules/slice4b-heavy-desktop-contracts.md](slice4b-heavy-desktop-contracts.md)，更新 [docs/agent/norel-ui-skill.md](../agent/norel-ui-skill.md) 至 63 组件索引，并在 [docs/modules/slice4-agent-a11y-styles-contracts.md](slice4-agent-a11y-styles-contracts.md) §2.1 记录 `CrispPerimeter` 修订。

### 1.3 支柱三：Slice 4B 视觉与交互打磨及第 4 独立示例 `desktop_workspace`

1. **`#174` 观察项 #2 闭环 — `CrispPerimeter` 1px 表面缝**：`foundation/norel-design/src/spec/focus.rs` 将 `CrispPerimeter` 更新为 `offset_px = 1.0` + `gap_color = Some(surface)`（`Precision` & `Terminal` 48 组）。新增单测 `preset/tests_slice4.rs::crisp_perimeter_gap_separates_ring_from_primary_fill` 证明 **`192/192`** 全内置组合通过 WCAG/OLED、焦点环对比度及 `48/48` 表面缝与主色对比度（`>= 3.0:1`），实机确认 `Primary` 实底按钮与开启态开关外缘清晰分离。
2. **`#174` 观察项 #3 闭环 — 窄屏 `720×520` `Code & Contract` 单行标签**：`apps/norel-studio/src/inspector/code_contract.rs` 在窄抽屉宽度下自动切换为短标签 **`Rust | A11y | TOML | JSON`**（单测 `narrow_view_tab_labels_stay_at_most_four_chars` 锁死 `<= 4` 字符）、并将组件药丸滚动区调优至 `68px`（配 `All (63)`），彻底消除 `720×520` 视口下第 4 个标签折行与第 3 行药丸贴边问题。
3. **Claude Opus 5.5 High 视觉与交互专项打磨**：
   - **Dock 中央 `Editor` 面板可读性**：为 `DockEntities` 分配独立懒加载 `Unified` `DiffState`（`Lists` 保持全宽 `Split` 模式），结合 `NorelDiffFrame::fill_height(true)` 与精简标题 `"Patch"`（`desktop_dock_panels.rs`），根除窄窗代码行截断、标题省略号与底部空白带；
   - **Dock 面板 Chrome 与空间比例**：在 `NorelTabGroupSkin::content_frame`（`dock_skin.rs`）统一按 `spacing.sm`（多标签）/ `spacing.md`（单标题栏）对齐内容区左缘，调优 `Explorer` / `Inspector` / `Output` 尺寸（`184 / 204 / 144`，框高 `480px`），解决 `Paper`/`Ceramic` `Comfortable` 密度下 `Output` 第 3 行裁剪；
   - **选择器与表单控件对齐**：`NorelTimeField` 补齐前导内边距对齐 `NorelDatePicker`，`NorelColorPicker` 采用降一级尺寸内凹色票与 `input_h(size)` 等高外框，三者与 `NorelRating`、`desktop_workspace.rs` 共用 `field_label_typography`；
   - **分页省略号光学居中**：以垂直居中 `IconName::Ellipsis` 替代基线偏低的文本 `"…"`。
4. **Studio 4 页重型桌面展示 & 第 4 独立示例 `desktop_workspace.rs`**：
   - Studio 在 `layout_desktop.rs` / `desktop_dock_panels.rs`、`lists_desktop.rs`、`controls_desktop.rs`、`overlays_kit.rs` 中以 8 语言实时展示全部 10 个新组件；
   - 新增第 4 个独立可执行示例 [foundation/norel-ui/examples/desktop_workspace.rs](../../foundation/norel-ui/examples/desktop_workspace.rs)（`328 L`；演示 `NorelDockSkin`/`NorelDockFrame`、内嵌 `NorelDiffFrame`、`NorelDatePicker`、`NorelTimeField`、`NorelColorPicker`、`NorelPagination`、`NorelRating` 及实时 8 语言切换），`tools/check_workspace.ps1` 示例门禁同步提升至 **`>= 4` 个双后端示例**。

### 1.4 支柱四：桌面运行时工程化根治（Win32 栈溢出 & 零漂移页面过渡）

1. **Win32 MSVC `1 MiB` 主线程栈溢出根治（`0xC000041D` / `0xC00000FD` + 直启 `--page layout` 0-UIA）**：
   - **根因定位（Win32 Debug API + DbgHelp `StackWalk64`）**：**零递归 / 零重入**。Windows MSVC 默认 `SizeOfStackReserve` 仅 `1 MiB`（`1,048,576 B`），在 `gpui-fast 0.1.20` Release（`lto="thin"`）下每个 `Div::paint` 栈帧消耗约 **`27.7 KiB`**（`Interactivity::paint` `23,488 B`）。`Layout` 页 `Root → StudioShell → NorelSmoothScroll → NorelDockFrame → DockArea → ResizablePanelGroup → TabGroup → StudioDockPanel → NorelDiffFrame → Diff` 嵌套达 **35 层**（已用 `991.3 KiB` / `408` 帧），首次 `open_window` 距上限仅余 `~15 KiB`；一旦触发消息分发（`CallWindowProcW` `+11.7 KiB` + WndProc `+3.3 KiB`，含切页点击、鼠标移动或 UIA `WM_GETOBJECT` 刷新），即击穿 `__chkstk` 抛出 `0xC000041D`（同时导致直启 `--page layout` 在 UIA 填充树就绪前崩溃返回 `0` 后代节点）。
   - **双层根治**：
     1. **树深扁平化（先治本）**：消除 **4 层冗余 `Div`**（`diff_view.rs` 去掉 `Diff` 外层 `frame`、`desktop_dock_panels.rs` 去掉 `render_editor_panel` 外层 `v_flex`、`stage.rs` 合并 `page_body` 布局属性并将过渡直接作用于 `NorelSmoothScroll`），释放约 `112 KiB`（Release）/ `68 KiB`（Debug）栈深。在**保持默认 `1 MiB` PE 栈下独立验证**：**8/8** Release 复现场景全部零崩溃通过，直启 `--page layout` 暴露 **`111` UIA 节点**；
     2. **纵深防御（对齐 macOS/Linux 默认值）**：在 `apps/norel-studio/build.rs` 与 `foundation/norel-ui/build.rs`（examples）为 Windows MSVC 链接 **`/STACK:8388608`**（8 MiB 虚拟保留、4 KiB 初始提交），同步保护未优化 Debug 构建与用户运行时交互式多层 Dock 分屏。
2. **细粒度按页懒加载 + 稳定 ID 像素对齐页面过渡（根治 `NavDrift`）**：
   - **按页懒加载拆分**：将原单体 `DesktopEntities` 拆分为 `StudioDemoState` 上的三个独立按页懒加载槽位（`diff`、`datetime_color`、`dock`）与按页观察器（`desktop_state.rs`、`actions_slice4b.rs`），访问 `Lists` 仅分配 `DiffState`，不触发 `DockArea` 或日期/颜色实体创建；
   - **根除页面切换 `GlobalElementId` 与 `path_cache` 抖动**：定位 `StudioShell::wrap_page_transition` 每次导航分配全新 `ElementId`（`studio-page-fade-{gen}`）导致子树全部 keyed 状态反复失活重建，且小数 `mt` 持续击穿 `gpui-fast` `path_cache`；改写为固定 ID、设备像素 `floor` 对齐的 `StudioShell::apply_page_transition` + 纯单测函数 `page_transition_step`（`130ms` ease-out-cubic，结算即刻清零，零额外包装层、零空闲 CPU）；
   - **实测降幅**：Debug 8 次往返 `Lists` 内存增量自 **`+6.11 MiB` 降至 `+0.24 MiB`**（**25× 降幅**，`v6..v11` 净漂移 `+0.00 MiB`）；Release 10 次往返 `Lists` 自 `+3.67 MiB` 降至 `+1.06 MiB`；`tools/stress_phase2.ps1`（阈值原封不动）实现 **连续 3 轮 4/4 PASS**。

---

## 2. Windows 11 Release 真机实证、压测基准与无障碍 UIA 审计

独立验收数据来自终版全量门禁复跑（board `#212` & `#216`）：

### 2.1 双后端门禁、产物规模、CLI、零崩溃复现与稳态空闲 CPU

| 实测项 | 实测结果 | 门禁要求 | 结论 |
| --- | --- | --- | :---: |
| `tools/check_workspace.ps1 -RequireDualBackend` | **`17/17 PASS`**（`0 FAIL`, `0 SKIP`；含 `fmt`、`clippy -D warnings`、4 示例双后端、零 `syntect`、零 AGPL/GPL、3 目标交叉检查） | `17/17 PASS` | **PASS** |
| `backend-gpui-fast` 全量单测（`cargo test --workspace`） | **`240/240 PASS`**（`norel-design` **`54`**、`norel-ui` **`145`** [`142` 单元 + `1` `reference_contract` + `2` `registry_snippets`]、`norel-studio` **`41`**） | 全部通过 | **PASS** |
| `backend-gpui-pre` 双后端单测 | `norel-ui` **`145/145 PASS`**（`142 + 1 + 2`）& `norel-studio` **`41/41 PASS`**，`0` 警告 | 全部通过 | **PASS** |
| Release 产物与 PE 栈保留 | `norel-studio.exe` **`44.35 MiB`**（`46,503,936 B`）、`desktop_workspace.exe` **`31.76 MiB`**（`33,305,088 B`）；PE32+ `SizeOfStackReserve = 8,388,608 B`（`8 MiB`）、`StackCommit = 4 KiB` | 稳定无膨胀、8 MiB 栈保留 | **PASS** |
| 无头 `--export-registry` | `exit 0`、合法 JSON、**`63` components**、`schema_version = 1`、未建窗、`0` 孤儿进程 | 无头成功、63 项 | **PASS** |
| 第 4 示例 `desktop_workspace.exe` 实机冒烟 | 零 `0xC0000139`、Dock + Diff + 日期/颜色/评分控件渲染完整、洁净退出 `0x00000000` | 正常启动渲染退出 | **PASS** |
| Release P0 栈溢出 4 组复现场景 | `motion/tonal → Layout`、`motion/ceramic → Layout`、`controls/tonal → Layout`、`layout/tonal → Colors → Layout` 全部 **`exit 0x00000000`**（`0` `0xC000041D`/`0xC00000FD`） | `0` 崩溃 | **PASS** |
| 稳态空闲 CPU（6 组：5s 稳定 + 4s 采样） | **`0.00%`**（`terminal/dark` & `ceramic/light` × `controls` / `lists` / `layout` 全 6 组 `0.0000%`） | `< 1.0%` | **PASS** |

### 2.2 `tools/stress_phase2.ps1` 连续 3 轮回归（阈值零放松，3/3 轮 4/4 PASS）

| 轮次 | `NavDrift`（门禁 `<= +3.0 MiB`） | `MotionDrift`（门禁 `<= +3.0 MiB`） | `IdleCPU` / `BgCPU`（门禁 `< 1.0%`） | Sheet / Dialog 防穿透 | 孤儿进程 | 结论 |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Run 1** | **`+0.47 MiB`**（`70.48 → 70.95 MiB`） | `+2.11 MiB` | **`0%`** / **`0%`** | `0%` / `0%` | `0` | **4/4 PASS** |
| **Run 2** | **`0.00 MiB`**（`71.04 → 71.04 MiB`） | `+0.34 MiB` | **`0%`** / **`0%`** | `0%` / `0%` | `0` | **4/4 PASS** |
| **Run 3** | **`+0.23 MiB`**（`71.50 → 71.73 MiB`） | `-0.32 MiB` | **`0%`** / **`0%`** | `0%` / `0%` | `0` | **4/4 PASS** |

### 2.3 Windows 11 实机 AccessKit UIA 审计（`105–218` 节点）

- **`layout` 直启实机审计（`--page layout --preset tonal`）**：直接启动即暴露 **`105` 个 UIA 后代节点**（彻底根除原 0 节点缺陷），`TabList("Panels")` 完整通过键盘循环测试：`Initial (Editor=True, Preview=False)` → `VK_RIGHT (False, True)` → `VK_LEFT (True, False)` → `VK_END (False, True)` → `VK_HOME (True, False)`，`exit 0x00000000`；
- **`lists` 实机审计（`ceramic/light`）**：暴露 **`218` 个 UIA 后代节点**，含 `Document("Diff for 2 files")` 与两个 `NorelPagination` `navigation` 地标（`"Audit dataset pages"` / `"Compact dataset pages"`）；
- **`controls` 实机审计（`terminal/dark`）**：暴露 **`115` 个 UIA 后代节点**，含 `NorelRating` `Slider("Release readiness")`、`NorelDatePicker`/`NorelColorPicker` `ComboBox` 与 `Spinner("Workspace step count")`。

---

## 3. 静态红线、依赖与规模硬审计（全工作区 `248` 个 `.rs` 文件）

| 审计项 | 实测结果 | 门禁要求 |
| --- | --- | --- |
| `foundation/norel-design/Cargo.toml` 外部依赖 | 恰好 **`3` 个**（`material-colors`、`serde`、`serde_json`；零 `jiff`、零新 crate） | `== 3` |
| `Cargo.lock` `syntect` / 禁用 Copyleft 协议 | **`0`** / **`0`**（`default: 785`、`norel-ui-pre: 780`、`norel-studio-pre: 780` crates 全绿） | `0` |
| 8 大差异化枚举新增变体数 | **`0`** | `0` |
| `unsafe` / 非测试 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()` | **`0`** / **`0`** | `0` |
| `foundation/norel-ui/src/` 非测试 `PresetId::*` 分支 | **`0`** | `0` |
| `#[cfg(feature = "backend-gpui-*")]` 隔离 | 除 `backend.rs` / `lib.rs`、`main.rs` 互斥守卫与 `build.rs` 外 **`0`** 命中 | 单一适配缝 |
| Dock 裁剪钩子 `.rounded(` / 裸 `Accordion` / 启用 `syntax_highlight` / 常驻 `FastRoundedClip` | **`0`** / **`0`** / **`0`** / **`0`** | `0` |
| 单文件行数门禁（`foundation/` + `apps/` 共 **248** 个 `.rs` 文件） | **`248/248` 全部 `<= 450 L`**（最大 **`449 L`**，Slice 4B 新增最大 `extras.rs` `443 L`） | `<= 450 L` |
| 单函数行数门禁（`clippy::too_many_lines`） | **`0` 警告**，全部新增/修改函数体 `<= 100 L` | `<= 100 L` |

---

## 4. 归档代表性真机截图（Post-Polish Windows 11）

以下 4 张终版打磨后的 Windows 11 Release 实拍截图已归档至 `docs/assets/` 并链接至根 [README.md](../../README.md)：

| Ceramic Light — `NorelDockSkin` / `NorelDockFrame` + Unified `"Patch"` Diff | Terminal Dark — `NorelDockSkin` Reverse-Video Tab + Double Rules |
| :---: | :---: |
| ![Ceramic Light Dock Workspace](../assets/studio-dock-ceramic.png) | ![Terminal Dark Dock Workspace](../assets/studio-dock-terminal.png) |

| Ceramic Light — `NorelPagination` + Split `NorelDiffFrame` | Ceramic Light — `NorelCalendarFrame`, `NorelDatePicker`, `NorelTimeField`, `NorelColorPicker`, `NorelRating` |
| :---: | :---: |
| ![Ceramic Light Diff and Pagination](../assets/studio-diff-ceramic.png) | ![Ceramic Light DateTime Color and Rating](../assets/studio-datetime-ceramic.png) |

- [docs/assets/studio-dock-ceramic.png](../assets/studio-dock-ceramic.png) — `Ceramic` Light 重型 Dock 工作区（`SoftSculpted` 暖石器圆角外框、同心结构内边距、对齐的 `Explorer`/`Inspector`/`Output` 面板与填满高度的 Unified `"Patch"` `NorelDiffFrame`）
- [docs/assets/studio-dock-terminal.png](../assets/studio-dock-terminal.png) — `Terminal` Dark 重型 Dock 工作区（全等宽 `Phosphor` 磷光板岩、反白 `ReverseVideo` 活跃标签、双线网格、零截断 `"Patch"` 标题与完整 3 行 `Output`）
- [docs/assets/studio-diff-ceramic.png](../assets/studio-diff-ceramic.png) — `Ceramic` Light `Lists` 视图（光学居中 `IconName::Ellipsis` 的 `NorelPagination` + 全宽 Split `NorelDiffFrame`、`0` `syntect`）
- [docs/assets/studio-datetime-ceramic.png](../assets/studio-datetime-ceramic.png) — `Ceramic` Light `Controls` 视图（等高对齐的 `NorelCalendarFrame`、`NorelDatePicker`、`NorelTimeField`、内凹色票 `NorelColorPicker` 与 `Role::Slider` `NorelRating`）
