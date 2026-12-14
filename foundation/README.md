# `foundation/` — Norel UI 共享基础层

面向所有原生应用的统一设计系统与前端基础设施，采用精简的双 crate 边界（避免为每个 Spec 拆分碎片 crate）：

- **`norel-design`**（零 UI 纯 Rust，Win / macOS / Linux / Android 四端可编译）：`StyleSpec`（含 `material-colors` HCT 动态色阶）、`MotionSpec`、`FeedbackSpec`、`InteractionPolicy`、`PlatformCapabilities`、8 套结构化 `DesignPreset`、`DesignContract`（`norel.toml` 解析与 15 条 WCAG 校验）、80 项 `ComponentRegistry`、作用域 `CommandRegistry` 与冲突检测、以及面板意图契约。
- **`norel-ui`**（GPUI 适配层，基于 `gpui-kit 0.13` + `gpui-base 0.13` + `gpui-component 0.13`，单 `backend.rs` 双后端隔离）：挂载 `NorelRoot`、140/140 `ThemeColor` 全量投影、80 项核心/重型组件、类型安全表单 `FormState<T>`、可组合主从工作流 `RecordCoordinator<K, T>`、运行时无关异步资源 `ResourceState<T>` / `PagedResourceState<T>`、桌面命令/窗口关闭保护/多窗口/i18n 基础设施，以及 5 套宿主驱动 Patterns。

> **边界红线**：`norel-design` 严禁依赖 GPUI；`foundation/` 严禁反向依赖 `modules/` 或 `apps/`。
