# `foundation/` — Norel UI 共享基础层

面向所有原生应用的统一设计系统与基础设施，采用精简的双 crate 边界（避免为每个 Spec 拆分碎片 crate）：

- **`norel-design`**（零 UI 纯 Rust，Win / macOS / Linux / Android 四端可编译）：`StyleSpec`（含 `material-colors` HCT 动态色阶）、`MotionSpec`、`FeedbackSpec`、`InteractionPolicy`、`PlatformCapabilities`、`DesignPreset`（`Precision` / `Tonal`）、逻辑键位与面板意图契约。
- **`norel-ui`**（GPUI 适配层，基于 `gpui-kit 0.12.0` + `gpui-base 0.12.0` + `gpui-component 0.12.0`）：挂载 `gpui_base::Root`、`DesignPreset` → `gpui_component::Theme`（含 `MotionTokens`）全量投影、跨端 `NorelTitlebar`、`NorelSurface`/`TonalCard`、`NorelNavRail`、差异化交互反馈层与复用型应用 Patterns。

> **边界红线**：`norel-design` 严禁依赖 GPUI；`foundation/` 严禁反向依赖 `modules/` 或 `apps/`。
