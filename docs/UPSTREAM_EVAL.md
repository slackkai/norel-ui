# 上游依赖源码审计与四象限决策台账（Phase 0 实证版）

> **审计时间**：2026-12-05（宿主机 `rustc 1.100.1` / `cargo 1.100.1`，全部结论基于本机已下载依赖真实源码核验，非二手文档）。

---

## 一、核心依赖真实源码能力审计

| 依赖 Crate（本机实测版本） | 协议 | 核验源码位置 | 实证核心能力 | 实证局限 / 坑点 |
| --- | --- | --- | --- | --- |
| **`gpui-fast` `0.1.20`** | `Apache-2.0` | `gpui-fast-0.1.20/src/{spring.rs, elements/animation.rs, window.rs}`<br>`gpui-fast-windows-0.1.20/src/{window.rs, fast/rounded_clip.rs}` | 1. **解析式闭式阻尼弹簧**（`SpringConfig::propagator`，刷新率解耦、速度连续、大 `dt` 不发散、`step_ramp`、`with_spring`）；<br>2. Retained 增量布局/Tile 缓存，独显主屏 Windows 实测 `23.8–27.8 MiB` PrivWS（集显 UMA 含 ~38–40 MiB 共享显存帧缓冲，净应用内存 ~18.8–20.4 MiB）；<br>3. 片元着色器解析圆角裁剪（`FastRoundedClip`）+ 原生 Win11 `MicaBackdrop`/`MicaAltBackdrop` + `accesskit_windows` 无障碍 | 1. 启用 `windows-manifest-provided-by-host`，宿主必须内嵌 ComCtl32 v6 Manifest 否则报 `0xC0000139`；<br>2. Mica 仅支持 Win11 Build `>= 22621`，Win10 静默失效；<br>3. 其余版本相关局限（常驻 `FastRoundedClip` 场景拆分、`path_cache` 48 MiB 动画路径滞留、`WM_ENTERSIZEMOVE` 64Hz 定时与 IME 下划线断 Run）统一登记并隔离在 [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md) |
| **`gpui-pre` `0.3.15`** | `Apache-2.0` | `gpui-pre-0.3.15/src/elements/animation.rs` | 与 `gpui-fast` 同样具备 `with_spring` / `SpringConfig` / `reduce_motion`；可作 CI 对照基线 | 静态高频界面重绘 CPU 开销略高于 `gpui-fast` |
| **`gpui-base` `0.12.0`** | `Apache-2.0` | `gpui-base-0.12.0/src/{lib.rs, motion.rs, reduce_motion.rs, theme_tokens.rs, root.rs, dialog.rs, switch.rs}` | 1. **完整无样式原语**：`Button`、`Switch`、`Tabs`、`ToggleGroup`、`Slider`、`Dialog`、`Sheet`、`Popover`、`Toast`、`FocusTrap`、`Dock`、`VirtualList`、`Resizable`、`Editor`(含 Fold/Wrap/LSP)、`TextView`(Markdown + 跨元素 `TextSelection`)；<br>2. **`motion` 引擎**：`Spring` / `spring()`（静止零开销）、`Transition`、`Presence`（入/退场挂载周期）、`MotionReveal`、`Stagger`、`Sequence`、`Keyframes`、`MotionTransform`、`Bounds` 插值；<br>3. **OS Reduced Motion 自动同步**：Win (`SPI_GETCLIENTAREAANIMATION`) / macOS (`NSWorkspace`) / Linux (XDG Portal D-Bus)；<br>4. **`SemanticThemeTokens`**（已派生 `Serialize/Deserialize/JsonSchema`） | 1. `DialogBackdrop` 默认未加 `on_scroll` 拦截（由 `gpui-component::Dialog` 补齐）；<br>2. 无点击坐标 Ink Ripple；无完整 `DesignPreset` 或 Material You 5 级 Tonal 海拔体系 |
| **`gpui-component` `0.12.0`** | `Apache-2.0` | `gpui-component-0.12.0/src/{lib.rs, root.rs, theme/mod.rs, theme/motion.rs, switch.rs, tab/tab_bar.rs, dialog/dialog.rs, sheet.rs, popover.rs, title_bar.rs}` | 1. 75+ 生产组件，默认不含 `syntect`；<br>2. `Root` 统一管理 `Dialog`（含 `Presence` + `FocusTrap` + `.occlude()` + `on_scroll` 拦截）、`Sheet`、`NotificationList`（安全区+避让 Sheet）、`Tooltip`、`ContextMenu`；<br>3. `Theme::motion`（`MotionTokens`）直接驱动 `Switch` 弹簧滑块、`TabBar`（Segmented/Pill/Underline 共享 Bounds 弹簧滑动指示器）、`Dialog`/`Plot`；<br>4. `Theme::update` 统一同步 `colors`、`tokens`（支持渐变）与 `gpui-base` 投影 | 1. **`Theme` 仅支持 App 全局 `Global`，不支持子树级 Scoped Theme**；<br>2. 默认视觉偏通用 `shadcn` 风格，缺乏针对专业工具（`Precision`）与 Material You（`Tonal`）的完整设计语言；<br>3. `Popover` 无退场动效，`Sheet` 需实测验证滚轮防穿透；<br>4. 缺 NavigationRail ↔ BottomBar 响应式导航与点击坐标微反馈 |
| **`material-colors` `0.5.0`** | `MIT OR Apache-2.0` | `material-colors-0.5.0/{Cargo.toml, src/}` | Google 官方 Material Color Utilities 完整纯 Rust 移植（`hct`、`dynamic_color`、`scheme`、`contrast`、`dislike`），支持 `no_std`/`std`，默认**零外部依赖**，天然四端通用 | 仅负责色彩科学计算，需封装映射层转为 Norel `StyleSpec` 语义 Token 并验证 WCAG 对比度 |
| **已排除的替代 UI 框架** | — | Step 1A 调研留档 | `cpui 0.1.3`（Apache-2.0，纯 CPU 软渲染，0.1.x 早期且有 4K 画布瓶颈）；`blenderui 0.6.0`（**GPL-3.0-or-later 协议冲突**）；`EUI-NEO`（C++17，语言栈割裂）；`gpui-mobile`（GPL/AGPL 风险） | 均不替代 GPUI 主线；借鉴其设计思路即可 |

---

## 二、四象限决策表（复用 / 适配 / 自研 / 推迟）

| 象限 | 具体能力项 | 落地方式与依据 |
| --- | --- | --- |
| **1. 直接复用上游** | `gpui_base::Root` 浮层/焦点管理、`gpui_base::motion::{Spring, spring, Transition, Presence, MotionReveal, Stagger}`、`gpui_base::reduce_motion`、`gpui_component::{Input, Textarea, VirtualList, Resizable, Dock, Table, Tree, Switch, TabBar, Dialog, Sheet, Notification, Command, Tooltip, Checkbox, Select, Slider, Scrollbar}`、`material-colors 0.5.0` HCT 算法 | 源码已实证成熟、单测覆盖高、含 AccessKit 与 Reduced Motion；**立即停止并清理原 `suite-ui` 中重复实现的 `SuiteModal` / `SuiteToastStack` / `SuiteCommandPalette` 等同类控件** |
| **2. 轻量适配 / 封装** | `DesignPreset` → `gpui_component::Theme` 全量投影器（含 `colors` + `tokens` + `radius` + `shadow` + `focus_ring` + **`motion`**）；`NorelTitlebar`（封装 PAL `WindowControlsSide` 与无边框 `WindowOptions`）；`Sheet`/`Popover` 滚动防穿透守卫封装；Windows ComCtl32 v6 Manifest 构建辅助；`Button`/`Badge` 语义快捷封装（直接落到上游 `Button`/`Tag` 或极薄统一风格层） | 保持上游能力 100% 不丢失，同时赋予统一的 Norel 语义与跨预设一致性 |
| **3. 必须自主实现** | 1. **`norel-design` 完整设计语言内核**：`StyleSpec`（5 级 Surface Elevation + 材质/阴影/排版）、`MotionSpec`、`FeedbackSpec`、`InteractionPolicy`、`PlatformCapabilities` 与 `Precision` / `Tonal` 完整 `DesignPreset`；<br>2. **差异化体验原语（Phase 1–2）**：`NorelSurface` / `TonalCard`（支持局部 `NorelScope` 覆写与 5 级表面海拔）、`NorelNavRail`（桌面窄轨 ↔ 展开侧栏，复用 `gpui_base::spring` 滑动胶囊指示器）、点击坐标微反馈/水波纹层（`FeedbackLayer`）、M3 弹性形变 Switch（基于 `gpui_base::Switch` 无样式原语增强）、平滑展开容器；<br>3. **应用级 Patterns + `Norel Studio` + `Norel Registry`**（Phase 1–4）：真实迷你专业工作台、多面板/设置/内容/Agent 对话 Pattern、三栏 Studio（带实时 Inspector 与代码/配置导出）与结构化 Registry | 这些是上游完全缺失、真正决定“成熟商业软件质感”与“Agent-Native 开发效率”的核心壁垒 |
| **4. 明确推迟事项** | `Paper` / `Atmosphere` 预设与 Win11 Mica 深度调校（Phase 5）；完整 MCP Server 与复杂向量检索（Phase 5）；Android 真机 UI 渲染层（保持 `norel-design` 四端编译兼容，UI 延后至 Phase 5）；重型跨段富文本编辑器与无限画布（归属后续独立软件阶段） | 聚焦 Phase 1 垂直切片，避免过早铺开导致失焦 |
