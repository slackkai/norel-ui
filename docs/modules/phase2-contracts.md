# Phase 2 核心接口冻结契约：差异化交互原语与动效打磨（Step 2A Single Source of Truth）

> **状态**：已冻结（2026-12-05，Step 2A 完成）  
> **适用范围**：`foundation/norel-design`、`foundation/norel-ui`、`apps/norel-studio` 与 `tools/stress_phase2.ps1`  
> **前置契约**：[docs/modules/phase1-contracts.md](phase1-contracts.md)、[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（特别是 §3 动效纪律与 §5 后端隔离原则）

---

## 0. 全局工程铁律（Phase 2 不可突破）

1. **零重复造无障碍/状态机轮子**：`NorelSwitch` 必须直接构建于 `gpui_base::{Switch, SwitchTrack, SwitchThumb}` 之上；所有弹簧动效必须直接复用 GPUI / `gpui_base` 闭式解析弹簧（`SpringConfig` / `SpringState` / `gpui_base::spring`）并与 `Theme::motion` 同步。
2. **零常驻 `FastRoundedClip` 场景拆分开销**（参见 [BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) §1）：任何静态或高频重排原语（`NorelSwitch`、`NorelExpand`、`NorelNavRail` 等）**严禁在同一节点同时链式调用 `.rounded(...)` 与 `.overflow_hidden()` / `.truncate()`**。
3. **静止零 CPU 与失焦/减弱动效保护**：
   - 所有一次性交互动效（水波纹、弹簧位移/形变、折叠展开）仅在活跃期间调用 `window.request_animation_frame()`，到达 `epsilon` 或超时后必须立即停止请求帧（静止稳态 CPU 趋近 `0%`）；
   - 当 `cx.reduce_motion()` 为 `true` 或 `!window.is_window_active()` 时，立即静态落位/终止水波纹，杜绝后台空转。
4. **代码门禁**：`#![forbid(unsafe_code)]`，零 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()`，每文件 `<= 450` 行，每函数 `<= 100` 行，双后端（`backend-gpui-fast` & `backend-gpui-pre`）`clippy -D warnings` 0 警告，零 `syntect`。

---

## 1. 契约一：`foundation/norel-design` Phase 2 扩展（向后兼容，已落地）

### 1.1 `FeedbackSpec` 新增字段（带 `#[serde(default)]` 兼容 Phase 1 JSON）
```rust
pub struct FeedbackSpec {
    pub hover_opacity: f32,
    pub pressed_opacity: f32,
    pub selected_opacity: f32,
    pub pressed_scale: f32,
    pub focus_ring_width_px: f32,
    pub use_state_layer_tint: bool,
    pub ripple_enabled: bool,         // Precision: false, Tonal: true
    pub ripple_duration_ms: u16,      // Precision: 260,   Tonal: 380
    pub ripple_alpha: f32,            // Precision: 0.10,  Tonal: 0.16
    pub elastic_switch_thumb: bool,   // Precision: false, Tonal: true
}
```

### 1.2 `NorelScope` 新增局部覆写字段
```rust
pub struct NorelScope {
    // ... Phase 1 原有字段保持不变 ...
    #[serde(default)]
    pub ripple_enabled: Option<bool>,
    #[serde(default)]
    pub elastic_switch_thumb: Option<bool>,
}
// 新增链式构造方法：
// NorelScope::with_ripple(self, enabled: bool) -> Self
// NorelScope::with_elastic_switch(self, enabled: bool) -> Self
```
> **统一覆写解析顺序**：`实例方法参数 (.ripple / .elastic)` → `NorelScope` 局部覆写 → `DesignPreset.feedback` 全局预设。

---

## 2. 契约二：`NorelFeedbackLayer`（`foundation/norel-ui/src/feedback.rs`）

可包裹任意交互容器（`NorelSurface`、按钮、卡片、列表项、导航项），提供点击坐标原点水波纹（Ink Ripple）与悬停/按压态 State Layer。

### 2.1 冻结公开 API
```rust
#[derive(IntoElement)]
pub struct NorelFeedbackLayer { /* private */ }

impl NorelFeedbackLayer {
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self;

    /// 实例级覆写是否启用点击水波纹（未设则遵循 NorelScope -> Preset.feedback.ripple_enabled）。
    #[must_use]
    pub fn ripple(self, enabled: bool) -> Self;

    /// 实例级覆写水波纹颜色（未设则 Tonal 默认 primary、Precision 默认 on_surface）。
    #[must_use]
    pub fn ripple_color(self, color: Hsla) -> Self;

    /// 是否启用悬停/按压状态层与轻微触感反馈（默认 true）。
    #[must_use]
    pub fn press_feedback(self, enabled: bool) -> Self;

    /// 可选圆角提示（仅用于内部绘制视觉匹配，绝不触发外层 rounded + overflow_hidden）。
    #[must_use]
    pub fn corner_radius(self, radius: Pixels) -> Self;

    /// 局部作用域覆写（可覆盖 ripple_enabled / accent_override）。
    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;

    /// 可选点击回调；即使设置回调也不吞噬外层需要监听的非冲突状态。
    #[must_use]
    pub fn on_click(
        self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self;
}
// 必须实现：ParentElement, Styled, RenderOnce
```

### 2.2 实现硬不变量
- **零 `FastRoundedClip`**：严禁在承载容器上同时写 `.rounded(...)` 与 `.overflow_hidden()`！水波纹通过绝对定位的轻量 `canvas(...)` 覆盖层绘制：利用 `window.with_content_mask(Some(ContentMask { bounds }))` + `window.paint_quad(fill(circle_bounds, color).corner_radii(radius))` 在元素矩形内裁剪圆形水波纹（零离屏 `D3D11Texture2D`）。
- **坐标原点采集与不吞噬事件**：在 `MouseButton::Left` 按下时根据 `MouseDownEvent.position - element_bounds.origin` 记录相对坐标与 `Instant::now()`，**不调用 `cx.stop_propagation()`**，保证内部子控件正常收到点击。
- **有界内存与零空闲 CPU**：每个 `id` 对应状态最多保留 `MAX_ACTIVE_RIPPLES = 4` 条活跃波纹（高频连击自动淘汰最旧波纹，O(1) 内存）；仅当活跃波纹列表非空且窗口活跃且未开启 Reduced Motion 时调用 `window.request_animation_frame()`，过期波纹（`elapsed >= ripple_duration_ms`）立即裁剪移除。
- **Reduced Motion / 失焦**：当 `cx.reduce_motion()` 或 `!window.is_window_active()` 时，立即清空活跃波纹、不请求动画帧，仅保留静态悬停/按压状态层。

---

## 3. 契约三：`NorelSwitch`（`foundation/norel-ui/src/switch.rs`）

基于上游无样式 `gpui_base::{Switch, SwitchTrack, SwitchThumb}` 构建的高辨识度双预设开关，在 `Tonal` 下呈现 FlClash / Material 3 弹性形变手感，在 `Precision` 下呈现干练紧凑桌面手感。

### 3.1 冻结公开 API
```rust
#[derive(IntoElement)]
pub struct NorelSwitch { /* private */ }

impl NorelSwitch {
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self;

    #[must_use]
    pub fn checked(self, checked: bool) -> Self;

    #[must_use]
    pub fn label(self, label: impl Into<SharedString>) -> Self;

    #[must_use]
    pub fn disabled(self, disabled: bool) -> Self;

    /// 实例级覆写是否启用 M3 弹性形变（未设则遵循 NorelScope -> Preset.feedback.elastic_switch_thumb）。
    #[must_use]
    pub fn elastic(self, elastic: bool) -> Self;

    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;

    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self;
}
// 必须实现：Styled, RenderOnce
```

### 3.2 复用与物理规格不变量
- **100% 复用 `gpui_base` 交互与无障碍**：内部必须由 `gpui_base::Switch` 驱动，自动获得键盘 `Space`/`Enter`、焦点追踪与焦点环、AccessKit `Role::Switch` + `Toggled`、RTL 方向与 `disabled` 状态，严禁手写重复交互逻辑。
- **双预设物理与几何规格**：
  - **`Tonal`（`elastic = true`）**：
    * 轨道尺寸 `52×30px` 胶囊形（未选中：`surface_container_highest` + `2px` `outline` 描边；选中：`primary` 填充）；
    * 滑块直径由未选中 `16px` 平滑变形至选中 `23px`；
    * **速度耦合飞行拉伸**：由解析弹簧（`SpringConfig::step` 同步 `Theme::motion().spring_move` 参数，或位置+速度双通道状态）在飞行中根据 `velocity.abs()` 沿水平方向适度拉长滑块（上限 `+6px`），并**严格钳位在轨道内边距范围内**（绝不超出轨道边界）；
    * 选中态滑块中心平滑呈现清晰 `IconName::Check`（使用 `primary` 图标色落在 `on_primary` 滑块上）。
  - **`Precision`（`elastic = false`）**：
    * 紧凑桌面尺寸 `36×20px` 轨道 + `14px` 圆形滑块，临界阻尼 `Spring(150ms, ζ=1.0)`，零过冲、零拉伸。
- **收敛停帧与 Reduced Motion**：`cx.reduce_motion()` 或 `!window.is_window_active()` 时立即静态落位；弹簧到达位置+速度 `epsilon` 后立即停止 `window.request_animation_frame()`（稳态 0 CPU）。

---

## 4. 契约四：`NorelExpand`（`foundation/norel-ui/src/expand.rs`）

可中途打断、保持速度连续的弹簧高度+透明度展开/折叠容器（用于 Inspector 导出抽屉、手风琴面板、高级设置折叠区）。

### 4.1 冻结公开 API
```rust
#[derive(IntoElement)]
pub struct NorelExpand { /* private */ }

impl NorelExpand {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self;

    /// 可选局部作用域（当前预留与未来扩展一致）。
    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;

    /// 高度收敛像素阈值（默认 `0.5` px，避免亚像素尾帧拖延停帧）。
    #[must_use]
    pub fn epsilon(self, px: f32) -> Self;
}
// 必须实现：ParentElement, Styled, RenderOnce
```

### 4.2 实现硬不变量
- **真实高度测量**：通过 `on_children_prepainted`（或内部布局测量回调）记录子内容自然高度 `measured_h` 至 `window.use_keyed_state`，绝不写死固定高度。
- **零过冲弹簧**：高度弹簧基于 `Theme::motion().spring_control` 且强制 `damping >= 1.0`（防止高度越界变负或抖动裁剪）、`epsilon = 0.5px`；透明度按 `(current_h / measured_h).clamp(0.0, 1.0)` 联动。
- **零 `FastRoundedClip`**：外层高度裁剪壳**必须是无圆角的纯 `div().h(px(current_h)).overflow_hidden()`**；若内容需要圆角卡片，圆角写在内部子元素（如 `NorelSurface`）上。
- **折叠停帧**：当 `!open && current_h <= epsilon` 时渲染 `0px` 占位并不再请求动画帧；`cx.reduce_motion()` 或 `!window.is_window_active()` 时立即瞬间切换至目标高度。

---

## 5. 契约五：`NorelNavRail` Precision 弹簧升级（`foundation/norel-ui/src/nav_rail.rs`）

- **公开 API 100% 保持不变**（参见 [phase1-contracts.md](phase1-contracts.md) §2.4）。
- 在 `NavStyle::ExpandedSidebar`（`Precision`）模式下，将左侧 `2.5px` 竖向高亮指示条升级为绝对定位的连续滑块，使用 `gpui_base::spring((id, "precision-bar-y"), target_y, cx.theme().motion_tokens().spring_move, window, cx)` 平滑滑行（`Precision` 下临界阻尼 `180ms, ζ=1.0`，零过冲，天然遵守 `cx.reduce_motion()` 与停帧收敛）。
- 计算 `target_y` 时必须精确累加选中行上方所有分组标题（`section`）与行间距，确保在展开（`200px`）与折叠（`56px`）两种形态下均与选中行像素精准对齐。

---

## 6. 契约六：`apps/norel-studio` Phase 2 集成与体验打磨

1. **Inspector 体验修复与升级**：
   - 将 Inspector 右栏宽度调整为 `276px`（并在分段选项标签使用 `11.5px` + `whitespace_nowrap`），彻底消除 `Tonal` 模式下 `"Comfortable"` 被省略为 `"Comforta..."` 的问题；
   - 使用 **`NorelExpand`** 包裹 Inspector 的 `Export Config`（JSON / Rust Snippet）折叠抽屉，点击展开/收起支持中途丝滑打断。
2. **`Foundations → Motion & Feedback` 升级为交互实验室（`--page motion`）**：
   - **Click-Origin Ripple Pad（`NorelFeedbackLayer`）**：可点击交互卡片区，展示预设默认行为（Precision 静默 / Tonal 坐标原点水波纹）与 `NorelScope::with_ripple(...)` 局部覆写对比，实时显示点击次数与当前水波纹参数；
   - **Elastic Switch Showcase（`NorelSwitch`）**：并排展示预设默认 `NorelSwitch`（Precision `36×20` vs Tonal `52×30` 弹性形变+对勾）与 `NorelScope::with_elastic_switch(...)` 覆写开关，支持键盘 `Tab`/`Space` 与快速连续点击中途打断；
   - **Interruptible Expand Accordion（`NorelExpand`）**：可随时连点打断展开/折叠的真实内容面板（内含 `NorelSurface`），直观呈现速度连续性与 `Reduced Motion` 即时落位；
   - **Rapid-Retarget Tabs & Reduced Motion Strip**：保留 `TabBar` 快速切页测试 + `ReduceMotionMode` (`System`/`Reduce`/`Allow`) 实时状态读数。
3. **生产页面接入**：
   - `Components → Controls & Inputs`（`--page controls`）纳入 `NorelSwitch` 与 `NorelFeedbackLayer` 交互展示（与上游 `Switch`/`Button` 同屏对比）；
   - `MiniWorkbench`（`--page workbench`）在工具栏或详情检查器中接入真实 `NorelSwitch`（例如 `Pinned Only` 切换）与 `NorelFeedbackLayer` 交互反馈卡片，验证端到端组合效果。
4. **`norel-ui` 顶层导出补充**：在 `foundation/norel-ui/src/lib.rs` 导出 `NorelFeedbackLayer`、`NorelSwitch`、`NorelExpand`（以及 `pub mod feedback; pub mod switch; pub mod expand;`），保持原有全部导出兼容。
