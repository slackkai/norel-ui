# `modules/` — 领域功能模块（Core + Embeddable UI）

按领域存放各个独立软件的核心能力与可嵌入视图（具体模块与 crate 结构随各软件启动逐步落位）：
- **`*-core`**：纯 Rust 领域引擎，零 UI 依赖、零 OS API 直调，保障 Win / macOS / Linux / Android 四端可编译、可独立单测/CLI/MCP 化；
- **`*-ui`**：可嵌入 UI 视图层，遵守 `foundation/` 的面板契约、主题与防穿透规范。

> **边界红线**：任意两个模块的 `*-ui` 禁止直接互相依赖，跨模块联动一律通过 `foundation/` 契约路由。
