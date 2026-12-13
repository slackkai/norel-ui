# 阶段验收报告与接口契约目录

本目录归档 Norel UI 演进过程中各阶段的**接口冻结契约**与**真机验收报告**（含双后端性能、压测、防穿透与合规审计记录）。

## 下一阶段计划

- [13-slice8-visual-performance.md](13-slice8-visual-performance.md) — Slice 8 编辑器滚动、光标动画、节点拖动和八套设计语言的实机验证计划，附[执行矩阵](assets/slice8-matrix.csv)。已有截图、回放与诊断脚本，候选版本实测结果待采集。

## 阶段验收报告

- [01-foundation-showcase.md](01-foundation-showcase.md) — Step 1B 历史归档：早期共享底座与双后端实验基线
- [02-phase1-norel-studio.md](02-phase1-norel-studio.md) — Phase 1：精简 3-Crate 架构（`norel-design` + `norel-ui` + `norel-studio`）、`Precision` / `Tonal` 双预设与 `MiniWorkbench`
- [03-phase2-motion-feedback.md](03-phase2-motion-feedback.md) — Phase 2：差异化交互原语（`NorelFeedbackLayer` / `NorelSwitch` / `NorelExpand` / 弹簧导航）与零空闲 CPU 压测
- [04-phase3-patterns.md](04-phase3-patterns.md) — Phase 3：五大生产级应用 Patterns、`720×520` 窄屏响应式与双后端基准实证
- [05-slice1-ui-completeness.md](05-slice1-ui-completeness.md) — Slice 1 + 1B：四预设体系、结构级视觉与交互分化（4 种布局/导航/卡片/按钮/输入框/开关/交互签名、18 环零色带聚光灯、Paper 衬线快路径、6 级透气 Mica 阶梯）、`NorelCommandPalette` / 桌面原语、14 页 Studio 与双后端全量视觉验收实证
- [06-slice2-general-ui-library.md](06-slice2-general-ui-library.md) — Slice 2：引擎无关解耦（`backend.rs` 单一能力缝、零 `PresetId` 控件分支、Patterns 去引擎怪癖文案）、双大胆新语言（`Tactile` 工业硬件 + `Signal` 种子 / `Swiss` 0px 2px 实墨硬影网格，6 大语言 + 198 组 WCAG/OLED 矩阵）、10 大通用组件家族、5 大 Patterns 数据驱动 API 与双后端全量验收实证
- [07-slice3-superset-ui-library.md](07-slice3-superset-ui-library.md) — Slice 3 + 3.5 / 3.6：`norel-ui` 严格超集入口（140/140 `ThemeColor` 投影、HCT `DataPalette` & `NamedPalette`、`DesignPresetBuilder` + `ContrastReport`、20 轴 `NorelScope` & `NorelScopeBox`、6 大语言重型控件封装、`syntect`-free `Chart`/`Calendar`/`Dock`/`Diff` 重导出、`NorelApp` + 3 独立示例、流体动效与全 Pattern 同心圆角打磨）
- [08-slice4-agent-a11y-styles.md](08-slice4-agent-a11y-styles.md) — Slice 4（4A + 4C）：双新美学语言（`Terminal` 全等宽磷光指令工作室 / `Ceramic` 暖石器 `SoftSculpted` 柔光陶瓷，6 → 8 语言、192 组 WCAG/OLED + 192 组焦点环证明）、6 态纯 Token 仅键盘焦点环与 11 控件键盘导航 / AccessKit UIA 无障碍、53 项 CI 验真 `ComponentRegistry` + 零依赖 `norel.toml` `DesignContract`、统一 `Code & Contract` 抽屉与无头 CLI 导出双后端全量验收实证
- [09-slice4b-heavy-desktop.md](09-slice4b-heavy-desktop.md) — Slice 4B：10 大 8 语言重型桌面组件封装（`NorelDockSkin`/`NorelDockFrame`、`NorelDiffFrame`、`NorelCalendarFrame`、`NorelDatePicker`、`NorelTimeField`、`NorelColorPicker`、`NorelAccordion`、`NorelPagination`、`NorelRating`、`NorelHoverCard`）、`ComponentRegistry` 53 → 63 与 CI 逐字编译 17 → 27、第 4 独立示例 `desktop_workspace`、`CrispPerimeter` 1px 表面缝与窄屏单行抽屉标签、Win32 栈溢出根治与零漂移页面过渡（`stress_phase2` 连续 3 轮 4/4 PASS）双后端全量验收实证
- [10-slice5-workspace.md](10-slice5-workspace.md) — Slice 5 独立项目模板、多面板与多窗口布局、快照恢复和应用数据接入
- [11-slice6-rendering.md](11-slice6-rendering.md) — Slice 6 原生 Markdown、可缩放画布与节点编辑器，包含独立项目接入和交互验证
- [12-slice7-code-editor.md](12-slice7-code-editor.md) — Slice 7 通用代码编辑器、语法高亮、快捷键与宿主保存事件
- [14-windows-desktop-foundation.md](14-windows-desktop-foundation.md) — Windows 桌面生产基座基础设施（窗口状态多屏安全持久化、实时系统主题同步、原生文件对话框、外部文件拖放与脚手架默认接入）
- [15-business-workflow-ergonomics.md](15-business-workflow-ergonomics.md) — 业务页面开发体验补全（`NorelListRow`/`NorelButton` 上游 `Selectable`/`Disableable`、`DraftController`、`SelectionGuard`、`NorelMasterDetail`、`NorelDirtyBar`、`DynamicSettingsModel`、`SettingsPattern` 并发保存安全与 `contacts_crud` 示例）

## 接口冻结契约

- [phase1-contracts.md](phase1-contracts.md) — Phase 1 公开 API 与 6 通道主题投影契约
- [phase2-contracts.md](phase2-contracts.md) — Phase 2 差异化交互原语与动效不变量契约
- [phase3-contracts.md](phase3-contracts.md) — Phase 3 应用级 Patterns 与窄屏响应式断点契约
- [slice1-contracts.md](slice1-contracts.md) — Slice 1 四预设、原生 Backdrop、命令面板与 14 页 Studio 接口冻结契约
- [slice1b-differentiation-contracts.md](slice1b-differentiation-contracts.md) — Slice 1B 四大设计语言结构级视觉与交互分化接口冻结契约
- [slice2-general-ui-contracts.md](slice2-general-ui-contracts.md) — Slice 2 引擎无关解耦、6 大设计语言（`Tactile`/`Swiss`）、10 大通用组件家族与 Patterns 数据驱动 API 接口冻结契约
- [slice3-superset-contracts.md](slice3-superset-contracts.md) — Slice 3 `norel-ui` 严格超集、140/140 主题投影、可编程设计系统、20 轴 `NorelScope`、6 大语言重型控件封装与 `NorelApp` 接口冻结契约
- [slice4-agent-a11y-styles-contracts.md](slice4-agent-a11y-styles-contracts.md) — Slice 4 Agent-Native 组件注册表、`norel.toml` 设计契约、8 语言键盘/AccessKit 无障碍与 `Terminal` / `Ceramic` 接口冻结契约
- [slice4b-heavy-desktop-contracts.md](slice4b-heavy-desktop-contracts.md) — Slice 4B 10 大 8 语言重型桌面组件、注册表 53 → 63、焦点环表面缝修订、Studio 展示与第 4 独立示例接口冻结契约

## Agent 协作指南与参考契约

- [docs/agent/norel-ui-skill.md](../agent/norel-ui-skill.md) — 面向编码 Agent 的 `norel-ui` / `norel-design` 一次成功指南（双 Crate 心智模型、8 语言选型表、69 项注册表与 CLI、`norel.toml` Schema v1 与 15 条诊断修复手册）
- [docs/examples/norel.toml](../examples/norel.toml) — 规范格式参考设计契约（CI `reference_contract` 双后端逐字节一致、0 warning PASS）

## 新增独立模块设计模板

每启动一款独立领域模块（例如 `norel-term`、`norel-git`、`norel-reader`）前，在此目录新建对应文档，统一包含：
1. 上游调研结论（直接复用 / 改造 / 自研超越）；
2. 核心架构、跨平台边界（PAL）与公共契约对接方式；
3. 硬骨头攻关清单与真机验收标准（含内存 / 冷启动 / 截图记录）。
