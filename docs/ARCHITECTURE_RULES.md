# Norel 架构边界、覆写优先级与跨平台规范（v3.1）

> 本文档定义**长期稳定、与具体渲染引擎版本无关**的架构铁律，适用于 `foundation/`、`apps/` 与后续 `modules/`。  
> 所有与特定上游版本相关的临时局限与规避细节统一登记在 [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md)（附版本号、隔离边界与移除条件），绝不混入永久设计系统规范。

---

## 1. Crate 精简与依赖方向（拒绝过度碎片化）

避免“每个 Spec 拆一个 crate”的过度抽象，基础层收口为 **2 个边界清晰的核心 crate**：

```text
apps/norel-studio (及未来各独立 App)
  ↓
foundation/norel-ui (GPUI 适配层：挂载 gpui_base::Root、Theme 全量同步、精选原语与 Patterns)
  ↓
foundation/norel-design (零 UI 纯 Rust 核心：StyleSpec / MotionSpec / FeedbackSpec /
                         InteractionPolicy / PlatformCapabilities / DesignPreset /
                         HCT 动态色盘 / Keymap / Pane 契约；四端可编译)
```

- **红线 1**：`norel-design` **严禁依赖 GPUI 或任何平台图形库**；仅允许极轻纯 Rust 依赖（如 `serde`、`material-colors`），保障 Win / macOS / Linux / Android 四端 `cargo check` 常绿。
- **红线 2**：所有基于 `norel-ui` 的桌面窗口**必须以 `gpui_base::Root` 作为窗口根视图**，以正确激活上游 `Dialog`、`Sheet`、`Notification`、`Tooltip`、`FocusTrap`、`ContextMenu` 与文本选区作用域的统一生命周期，严禁绕开 `Root` 重复造残缺弹窗栈。
- **红线 3**：业务与 UI 代码默认 `#![forbid(unsafe_code)]`；严禁引入 `syntect` 与任何 AGPL/GPL 依赖。

---

## 2. 配置继承优先级与上游真实边界

```text
1. Global DesignSystem (全局激活的 DesignPreset + 用户偏好，如明暗/OLED/Seed/Reduced Motion)
2. Local Scope (局部作用域覆写：通过显式 `&NorelScope` 传递给 Norel 自有组件/容器)
3. Component Defaults (组件族默认规则，由当前 DesignPreset 决定)
4. Instance Override / Styled Escape Hatch (实例参数 + GPUI 原生 `Styled` 链式样式与自定义 Slot)
```

### 上游全局 `Theme` 的诚实边界
- `gpui-component` 的 `Theme` 是 App 级唯一 `Global`（`impl Global for Theme`），不具备子树级 Scoped Context。
- **落地方案**：
  - 全局切换 `DesignPreset` 时，通过 `gpui_component::Theme::update(cx, ...)` 一次性同步 `colors`、`tokens`、`radius`、`radius_lg`、`shadow`、`focus_ring`、`font_family`、`mono_font_family` 与 **`motion`（`MotionTokens`）**，让 75+ 上游组件与 Norel 自有组件保持完全统一的配色与动效节奏；
  - 局部作用域（`NorelScope`）用于 Norel 自有容器与组件（如 `NorelSurface`、`NorelNavRail`、`NorelFeedbackLayer`、`NorelSwitch`、`NorelExpand`）；
  - 上游组件的单实例微调统一通过其原生 `Styled`（`refine_style`）、`ButtonVariant::Custom`、`Switch::color` 等实例接口完成，不强造脆弱的全局 Theme 临时劫持黑魔法。

---

## 3. 动效、反馈与可访问性纪律

1. **复用真实解析物理内核与 OS 减弱动效**：
   - 统一采用解析式闭式阻尼弹簧（刷新率解耦、速度连续、大帧间隔不发散）与 `gpui_base::motion` 生命周期，并与 OS `reduce_motion` 自动同步（`System` / `Reduce` / `Allow`）。
2. **窗口失焦、生命周期安全与低功耗约束**：
   - 一次性交互动效在收敛至 `epsilon` 或超时后必须立即停止请求帧（静止 `0.00%` CPU）；
   - 任何持续/循环动效必须检查 `window.is_window_active()` 与 `cx.reduce_motion()`，失焦或开启 Reduced Motion 时立即暂停/静态落位；
   - 输入事件回调只更新状态并触发刷新（如 `cx.notify()` + `window.refresh()`），仅在渲染/预绘阶段按需请求下一帧动画，不跨生命周期调度帧。
3. **布局驱动对齐与内容感知稳定尺寸**：
   - 选中指示器与导航装饰应由真实布局流驱动（静止态直接作为行内/容器布局子元素对齐，过渡态才使用实测几何播放弹簧），禁止依赖脆性的固定行高公式或单 DPI 假设；
   - 动态切换文案的交互控件统一采用内容感知稳定容器（如 `NorelStableSlot`）或弹性对齐槽，禁止为单一语言/字号硬编码像素宽度；
   - 滚动内容容器优先采用**结构化内缩框（Structural Inset Framing）**或真裁剪，禁止用画死背景色的不透明遮罩伪造圆角，确保天然兼容 Mica / Acrylic / 渐变与透明材质。
4. **浮层防穿透核验**：
   - 复用上游 `Dialog`（含 `.occlude()` + `on_scroll` 拦截 + `FocusTrap` + `Presence`）与 `Sheet` / `Popover`；凡覆盖滚动背景的浮层均须通过真实鼠标与滚轮测试验证 **0 点击穿透、0 滚轮穿透**。

---

## 4. 平台能力检测与降级策略（`PlatformCapabilities`）

- **窗口背景材质（`BackdropCapability`）**：
  - `PlatformCapabilities` 必须显式区分 `Opaque` / `Mica` / `MicaAlt` / `Acrylic` / `Vibrancy`，在不支持的平台版本或高对比度模式下自动降级为不透明 `StyleSpec` 表面色，严禁出现透明发黑或字色不可读。
- **跨平台务实边界**：
  - **当前开发目标**：Windows 11 真机为主，持续通过 `cargo check` 守护 macOS / Linux 桌面编译与 `norel-design` 的四端编译；
  - **Android**：当前仅作为架构兼容性约束（保证 `norel-design` 与未来业务 `*-core` 零 UI 可交叉编译），不作为现阶段 UI 开发目标。
- **原生字体与性能卫生**：
  - 默认尊重各平台操作系统原生 UI 字体（如 `.SystemUIFont`），避免在首窗打开前同步枚举全量系统字体；
  - 桌面 Release 入口使用原生窗口子系统并绑定窗口关闭退出守卫；重型视图按需惰性初始化，超长列表统一虚拟化并采用紧凑 `Copy` 行模型按视口惰性格式化。

---

## 5. 引擎与后端局限隔离原则

> **核心铁律**：具体图形引擎或上游 crate 版本引入的实现局限、缓存特性与平台怪癖，**必须被严格隔离在 `foundation/norel-ui/src/backend.rs` 内部可替换能力适配器与 [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md) 台账边界之内**（写明精确 crate/版本、源码行号、隔离位置与移除条件），**严禁上升为永久 UI 库 API 禁令、严禁泄漏进 `norel-design`，严禁作为文案硬编码在库组件或 Patterns 之中**。

1. **单一可替换适配点（`backend.rs` + `BACKEND_QUIRKS.md`）**：
   - 特定后端版本的渲染/窗口差异（如 `gpui-fast 0.1.20` 的 `FastRoundedClip` / `path_cache` 特性、`gpui-pre 0.3.15` 的 DWM Backdrop 复位）统一收口在 `foundation/norel-ui/src/backend.rs`（`BackendCaps` 语义化能力结构体与内部适配辅助函数）并登记在 [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md)；
   - 各控件与窗口模块（`feedback_layers.rs`、`backdrop.rs` 等）仅查询语义化能力，禁止在控件源码中散落 `#[cfg(feature = "backend-gpui-*")]`。
2. **禁止将后端局限转化为永久 UI API 禁令**：
   - 不因上游个别组件存在缓存或动画缺陷就永久删减通用 UI 能力（如环形进度指示器、虚线分隔线、多形态 Tabs、分段选择器等）；
   - `norel-ui` 对外提供完整、与引擎无关的通用组件词汇表，内部选用对当前后端安全高效的绘制原语（如零缓存 GPU SDF Quad 与轻量布局节点），未来引擎升级后可平滑替换底层实现而零破坏公开 API。
3. **零 `PresetId` 控件分支（100% Token 驱动）**：
   - `foundation/norel-ui` 中所有组件、原语与 Patterns 严禁按 `PresetId::*` 做硬编码分支；
   - 一切几何、边框、阴影、材质与物理反馈均由 `StyleSpec`、`FeedbackSpec`、`MotionSpec`、`InteractionPolicy` 与 `NorelScope` 语义 Token 驱动，保证第三方自定义主题无需修改库源码即可完整工作。
4. **库层数据与文案中立**：
   - `foundation/norel-ui` 的组件与 Patterns 默认示例数据严禁混入具体引擎或内部规避术语文案（如 `"FastRoundedClip"`、`"TabBar::underline()"`、`"gpui-render"` 等）；
   - 所有 Pattern 必须提供调用方驱动的数据模型构造器与事件回调（`with_model` / `with_entries` + `on_select` / `on_change` / `on_apply` / `on_send`），`::new` 仅作为向后兼容的领域中立演示入口。
