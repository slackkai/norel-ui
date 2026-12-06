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

> **核心铁律**：具体图形引擎或上游 crate 版本引入的实现局限、缓存特性与平台怪癖，**必须被严格隔离在 `foundation/norel-ui`（或平台构建脚本）的适配层边界之内**，并统一登记到 [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md)（写明精确 crate/版本、源码行号、隔离位置与移除条件），**严禁上升为永久设计系统规范或泄漏进 `norel-design` 与应用层业务逻辑**。
