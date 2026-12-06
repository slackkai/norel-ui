# Norel — 原生应用设计系统与开发基础设施总体蓝图（v3.0）

> **文档用途**：本文件作为 Norel UI 工作区的唯一产品与架构总基线。  
> **版本与更新日期**：`v3.0`（2026-12-05，Phase 0 源码深度审计与定位升级后定稿）  
> **历史参考基线**：基于前期原型纯 Rust 业务后端与桌面真机性能实测数据演进

---

## 1. 产品定位与成功标准

### 1.1 核心定位
Norel 不是单纯带几套样式和弹簧参数的组件 Demo 库，而是：

> **面向人类开发者与 AI Agent 的高品质原生应用设计系统与开发基础设施。**

核心目标是让人类和 Agent 都能以较低的开发成本，稳定构建具有**成熟商业软件质感、统一设计语言、细腻交互体验与极低资源开销**的纯原生应用（实测 Windows 11 GPUI `Private WS` 约 `21–24 MiB`，仅为 Electron `~605 MB` 的约 1/25）。

### 1.2 长期三大配合模块（职责清晰，不强行拆成孤立工程）
1. **Norel UI**：高品质、可组合的原生设计系统与 UI 基础设施（完整 `DesignPreset`、配置规范、运行时适配层、差异化交互原语与真实应用级 Patterns）。
2. **Norel Studio**：由现有 Showcase/Gallery 演进的桌面设计系统工作台——兼具文档、实时交互实验、完整应用布局预览、属性 Inspector 与可编译代码/配置导出能力。
3. **Norel Registry**：面向人类与 Agent 的结构化组件/Pattern 知识库、项目级 Design Contract（`norel.toml` + `DESIGN.md`）与视觉/编译回归校验体系。

### 1.3 唯一成功标准
不以组件数量、抽象层数、crate 数量或特效花哨度衡量进展，唯一标准是：**人类和 Agent 能否借助 Norel，稳定、高效地构建出具有成熟商业设计质量的真实原生应用**（包括后续的 Terminal / Git / Reader / Editor / CUA / Browser / Canvas 与合体 ADE）。

---

## 2. 架构边界与分层设计（拒绝过度抽象）

保留可组合性，但不为形式上的“绝对正交”强行切碎 crate 或割裂合理依赖。区分四个清晰层次：

### 2.1 配置维度与设计语言
- **`StyleSpec`**：语义色彩（含 `material-colors` HCT 5 级 Surface Elevation 角色）、表面材质策略（Opaque / Tonal / Hairline / Backdrop）、圆角曲线、间距、密度、阴影海拔与中英排版层级。
- **`MotionSpec`**：统一映射到 GPUI / `gpui-base` 已内置的解析式阻尼弹簧与过渡生命周期（`duration_*`、`easing_*`、`spring_control`、`spring_move`、`distance_*`），与刷新率解耦并遵守系统 Reduced Motion。
- **`FeedbackSpec`**：悬停状态层、微按压反馈、点击水波纹、焦点环与选中指示，合理复用底层 Motion 能力。
- **`InteractionPolicy`**：键盘导航、逻辑快捷键（`Primary` 映射 `Cmd`/`Ctrl`）、焦点管理与 FocusTrap、触控热区、无障碍（AccessKit）与 `ReduceMotionPreference`。
- **`PlatformCapabilities`**：平台能力探测与视觉效果安全降级（例如 Windows 11 Build `>= 22621` 的 Mica/MicaAlt 检测与 Win10/Linux 不支持时的不透明安全回退）。
- **`DesignPreset`**：将上述全部维度打包为**内部一致、经完整应用验证的完整设计语言**（绝不只是换色表）。

### 2.2 成熟设计语言预设（开箱即用，而非把调参负担甩给开发者）
- **第一阶段重点落地（Phase 1）**：
  - **`Precision`**：精密 1px Hairline 描边、紧凑信息密度、锐利小圆角（`4–8px`）、高阻尼克制快动效、高对比中性石墨/纸白阶梯，适合 IDE、Git、Terminal、CAD、Agent 工作台等专业效率工具。
  - **`Tonal`**：基于 `material-colors` HCT 动态 Seed Color 派生 5 级同色相 `Surface Container` 海拔、无生硬灰框的柔和圆角 Tonal 卡片、适度弹性弹簧与清晰状态反馈，参考 FlClash / Material You，适合现代个人效率与应用型工具。
- **后续阶段扩展（Phase 5，随实际需求打磨）**：
  - **`Paper`**：自然暖纸白/柔和中性墨色、内容与阅读优先的宽裕排版节奏，适合阅读器、笔记、知识库与研究工具。
  - **`Atmosphere`**：基于 `PlatformCapabilities` 安全启用的 Mica / Acrylic / Vibrancy 半透明材质与柔和扩散阴影，适合轻量桌面工具。

### 2.3 配置继承优先级与逃生舱
```text
全局 DesignPreset / 应用配置 (NorelDesign Global)
  → 局部作用域覆写 (Scoped Context — Norel 原生组件直接支持；上游 gpui-component 受限于全局 Theme)
    → 组件级默认策略 (Component Defaults)
      → 实例级覆写与 GPUI 原生 Styled / 自定义 Slot 逃生舱 (最高优先级)
```
> 详细实现约束（含上游 `gpui-component` 全局 `Theme` 的真实边界）见 [ARCHITECTURE_RULES.md](ARCHITECTURE_RULES.md)。

### 2.4 复用优先原则（经 Phase 0 源码实证）
经对本机 `gpui-fast 0.1.20`、`gpui-pre 0.3.15`、`gpui-base 0.12.0`、`gpui-component 0.12.0` 与 `material-colors 0.5.0` 源码逐项审计（详见 [UPSTREAM_EVAL.md](UPSTREAM_EVAL.md)）：
- **绝不重复造已有成熟底座**：GPUI 自身已内置解析式可中断 `SpringConfig`/`with_spring`，`gpui-base 0.12.0` 已内置 `motion::{spring, transition, Presence, Stagger, Keyframes}`、三端 OS `reduce_motion`、`Root` 浮层生命周期、`FocusTrap`、`Switch`/`Tabs`/`Dialog`/`Sheet`/`Toast`/`Dock`/`Editor`/`TextView`；`gpui-component 0.12.0` 已内置 `Theme::motion`、`TabBar` 共享滑块弹簧指示器、`Switch` 弹簧滑块、带 `.occlude()` + `on_scroll` 防穿透的 `Dialog`、`Input`/`Textarea`/`VirtualList`/`Resizable`/`Command`。
- **Norel 的真正价值聚焦于**：
  1. 完整、高质量、经真实场景验证的 **`DesignPreset` 设计语言体系**（并完整同步至 `gpui-component::Theme`，包含颜色、渐变、圆角、阴影、焦点环与 **`Theme::motion`**）；
  2. 补齐上游缺失或体验不够统一的**高辨识度交互原语与微反馈**（`NorelSurface` 5 级 Tonal 海拔容器、`NorelNavRail` 自适应导航与弹簧指示器、点击微反馈/水波纹层、平滑展开与差异化动效细节、跨端 `NorelTitlebar` 与 Windows Manifest 辅助）；
  3. 真正面向软件成品质量的 **应用级 Patterns**、**Norel Studio** 与 **Agent-Native Norel Registry**。

---

## 3. Norel Gallery → Norel Studio 信息架构

Gallery 采用专业桌面开发工具（VS Code / Storybook / Figma）的三栏工作台思路，并**直接渲染生产级组件**（杜绝演示专用假实现）：
- **左侧导航**：按三层结构分类 + 实时检索；
- **中间主舞台**：真实 GPUI 渲染、交互实验、多状态矩阵与完整应用 Pattern 预览（支持独立预览窗口与分栏）；
- **右侧可折叠 Inspector**：全局/局部 `DesignPreset` 切换、Seed Color / 明暗 / OLED / 密度 / Reduced Motion 实时调节、实例属性覆写、以及按需展开的**可编译 Rust 示例 / 结构化配置导出 / 一键重置默认值**（Mix & Export 成为全 Studio 的全局能力，不再孤立成一页）。

### 三层内容结构

| 层级 | 涵盖主题 |
| --- | --- |
| **1. Foundations** | `Colors & Tokens` · `Styles & Materials` · `Typography & Density` · `Motion Lab` · `Feedback & Interaction` |
| **2. Components** | `Buttons & Controls` · `Inputs & Forms` · `Navigation` · `Lists & Data Views` · `Overlays` · `Layout Primitives` |
| **3. Patterns**（重点） | `Application Shells` · `Editor & Workbench` · `Multi-panel Workspace` · `Settings & Preferences` · `File & Resource Browser` · `Chat & Agent Interface` · `Content & Knowledge Workspace` |

---

## 4. Agent-Native 原则与 Norel Registry

参考 `shadcn Registry` 与 `Storybook`，逐步让每个组件与 Pattern 具备结构化元数据（稳定 ID、适用场景、Props/默认值、支持状态、依赖、**可编译 Rust 示例**、推荐组合、常见误区与视觉测试锚点），并配合应用级 Design Contract（`norel.toml` + `DESIGN.md`）：
- **Phase 1–3**：保证文档、Studio 展示与真实生产代码严格一致，先沉淀结构化元数据与可编译示例；
- **Phase 4**：落地 `Norel Registry` 索引、Design Contract Schema、代码导出、规范校验与 Agent Skill；
- **Phase 5**：按需探索语义检索、视觉回归流水线与 MCP Server。

---

## 5. 工程红线与平台策略

- **仓库与卫生边界**：所有提交不得包含本机绝对路径、私有凭据或未登记的临时补丁；上游依赖变更须通过许可证与双后端构建门禁。
- **工具链与协议**：默认跟随最新稳定版 Rust（当前 `1.100.1`）；核心源码 `MIT OR Apache-2.0`，严禁 AGPL/GPL 与 `syntect`；零 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；`cargo clippy --workspace --all-targets -- -D warnings` 0 警告；业务与 UI crate 严守 `#![forbid(unsafe_code)]`。
- **跨平台务实边界**：
  - 当前开发与真机验收主阵地为 **Windows**（并保持 macOS / Linux 编译兼容检查）；
  - 区分“纯 Rust 核心跨平台可编译”与“完整 GPUI 应用真机跨平台能力”：零 UI 设计核心（`norel-design`）持续守住四端 `cargo check`（含 `aarch64-linux-android`），**Android 暂只作为长期架构兼容性约束，不作为当前阶段开发目标**。

---

## 6. 分阶段垂直切片 Roadmap（Phase 0 → Phase 5）

每阶段均须交付**实际可运行、可交互、经真机实测与截图验证**的成果：

| 阶段 | 目标与垂直切片交付物 |
| --- | --- |
| **Phase 0（已完成待确认）** | 现有仓库与 `gpui-fast 0.1.20` / `gpui-base 0.12.0` / `gpui-component 0.12.0` / `material-colors 0.5.0` 源码深度审计、架构纠正、文档更新与 Phase 1 决策报告 |
| **Phase 1：最小完整设计系统** | 合并精简底座为 `norel-design` + `norel-ui`；引入 `material-colors 0.5.0` 实现完整 `Precision` 与 `Tonal` 双预设；完整挂载 `gpui_base::Root` 并同步 `Theme` 全量色盘+`MotionTokens`；升级 `apps/norel-studio` 为三栏基础框架（Foundations / Components / Patterns 骨架 + Inspector）；交付 **1 个真实可交互的迷你专业工作台 Pattern** 验证端到端链路 |
| **Phase 2：差异化交互体验** | 补齐上游未覆盖的差异化手感：点击坐标水波纹 / 按压微反馈层、M3 弹性形变 Switch、跨导航 `NorelNavRail` 弹簧滑块、平滑展开容器、浮层进出场细节打磨；建立快速连续点击、焦点管理、事件防穿透、失焦休眠与性能压测套件 |
| **Phase 3：应用级 Patterns** | 打造专业工作台、内容阅读与知识库工作区、设置与偏好页、多面板/文件浏览与 Agent 对话界面等完整可复用 Pattern，并用真实独立软件（如 `norel-term` / `norel-git` / `norel-reader` 首款落地）反向验证设计系统效率 |
| **Phase 4：Agent-Native 基础设施** | 落地结构化 `Norel Registry`、项目级 `norel.toml` / `DESIGN.md` Design Contract、Studio 真实可编译 Rust 代码与配置导出、规范校验与面向 Agent 的 Skill |
| **Phase 5：生态与平台扩展** | 扩展 `Paper` / `Atmosphere`（Mica/Acrylic 能力探测与优雅降级）预设、多平台实机打磨、Android 长期演进验证、视觉回归流水线与 MCP 接口 |
