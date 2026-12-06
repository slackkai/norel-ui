# Phase 1 核心接口冻结契约（Stage A Single Source of Truth）

> **状态**：已冻结（2026-12-05，Stage A 完成）  
> **适用范围**：`foundation/norel-design`、`foundation/norel-ui`、`apps/norel-studio` 与 `tools/check_workspace.ps1`  
> **上位规范**：[docs/SUITE_BLUEPRINT.md](../SUITE_BLUEPRINT.md)（v3.0）、[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.0）、[docs/UPSTREAM_EVAL.md](../UPSTREAM_EVAL.md)

---

## 0. 工作区 3-Crate 拓扑与硬门禁

```text
apps/norel-studio          (三栏 Norel Studio 壳 + CLI 自动化锚点)
  ↓
foundation/norel-ui        (GPUI 适配层：NorelRoot / Theme+Motion 投影 / 原语 / MiniWorkbench)
  ↓
foundation/norel-design    (零 UI 纯 Rust 核心：仅依赖 material-colors 0.5 + serde + serde_json)
```

- **构建配置**：若在 Windows 含空格目录中构建，可在本地 `.cargo/config.toml`（已加入 `.gitignore`）配置无空格 `[build] target-dir`。
- **全局 Lint 与发布配置**（根 [Cargo.toml](../../Cargo.toml)）：
  - `edition = "2024"`, `resolver = "3"`, `license = "MIT OR Apache-2.0"`
  - `rust.unsafe_code = "forbid"`；clippy `unwrap_used` / `expect_used` / `todo` / `dbg_macro` / `too_many_lines` 全部 `"deny"`
  - `[profile.release]`：`lto = "thin"`, `strip = "symbols"`, `codegen-units = 1`
  - 单文件 `<= 450` 行、单函数 `<= 100` 行；严禁 `syntect` 与 AGPL/GPL 依赖。
- **Stage B 接入清单**：当 `@showcase-dev` 创建 `foundation/norel-ui/Cargo.toml` 与 `apps/norel-studio/Cargo.toml` 后，通知 `@architect` 在根 `Cargo.toml` 一次性加入：
  - `members`: `"foundation/norel-ui"`, `"apps/norel-studio"`
  - `[workspace.dependencies]`: `norel-design = { path = "foundation/norel-design" }`, `norel-ui = { path = "foundation/norel-ui", default-features = false }`, `gpui-kit = { version = "0.12", default-features = false }`（保持 Cargo 1.100 `unused_workspace_dependencies` 0 警告）。

---

## 1. 契约一：`foundation/norel-design` 公开 API（已落地并单测验证）

零 UI、零 OS FFI、四端（`x86_64-pc-windows-msvc`、`aarch64-apple-darwin`、`x86_64-unknown-linux-gnu`、`aarch64-linux-android`）常绿编译。

### 1.1 模块与核心导出
- **`color`**: `RgbaColor`（hex `#RRGGBB`/`#RRGGBBAA` serde 与解析、`rgb`/`rgba`/`from_hex`/`from_hex_alpha`/`with_alpha`/`blend`/`to_u32_rgb`/`to_u32_rgba`/`from_argb_u32`/`to_argb_u32`/`from_material_rgb`/`to_material_rgb`/`to_hct`/`from_hct`/`relative_luminance`/`contrast_ratio`）、`ColorParseError`。
  > **注意**：`material-colors 0.5.0` 的原生 RGB 类型为 `material_colors::color::Rgb`（已实现 `From<Rgb>` / `Into<Rgb>`），同时保留 `from_argb_u32`/`to_argb_u32` 兼容 Material ARGB 编码。
- **`pal` & `paths`**:
  - `PlatformKind` (`Windows`, `MacOs`, `Linux`, `Android`)、`WindowControlsSide` (`Left`, `Right`, `Hidden`)、`PrimaryModifier` (`Cmd`, `Ctrl`)、`FontStack`（四端 CJK+Latin 栈）
  - `BackdropCapability` (`Opaque`, `Mica`, `MicaAlt`, `Acrylic`, `Vibrancy`)、`WINDOWS_MICA_MIN_BUILD = 22_621`
  - `PlatformCapabilities`（`for_platform`, `detect_baseline`, `windows_build(build, high_contrast)`, `resolve_backdrop(requested) -> BackdropCapability`，不支持或高对比度模式下强制安全降级为 `Opaque`）
  - `AppPaths` Trait、`StandardAppPaths`、`ScopedAppPaths`、`PalError`
- **`spec`**:
  - `ThemeMode` (`Light`, `Dark`, `Oled`)、`Density` (`Compact`, `Standard`, `Comfortable`)
  - `SurfacePolicy` (`Hairline`, `TonalElevation`, `TranslucentBackdrop`)、`SurfaceLevel` (`Canvas`, `Lowest`, `Low`, `Default`, `High`, `Highest`)
  - `SurfaceTokens`（5 级阶梯：`surface`, `surface_container_lowest`, `surface_container_low`, `surface_container`, `surface_container_high`, `surface_container_highest`, `.at(level)`）
  - `ColorRoles`（`surfaces` + `on_surface` / `on_surface_muted` + `outline` / `outline_variant` + `primary` / `on_primary` / `primary_container` / `on_primary_container` + `secondary_container` / `on_secondary_container` + `tertiary_container` / `on_tertiary_container` + `danger`/`success`/`warning` 及其 `on_*`/`*_container`/`on_*_container` + `inverse_surface`/`inverse_on_surface`/`inverse_primary` + `overlay_scrim`）
  - `RadiusTokens` (`none`, `sm`, `md`, `lg`, `xl`, `card`, `button`, `pill`)、`SpacingTokens`（含 `control_height`, `titlebar_height`, `sidebar_width`, `nav_rail_width`, `sidebar_collapse_breakpoint`, `list_row_height`）、`TypographyTokens`、`ShadowElevation` (`None`, `Subtle`, `Medium`, `Floating`)、`StyleSpec`
  - `CubicBezier`、`SpringSpec` (`response_ms`, `damping_ratio`, `epsilon`)、`MotionSpec`（`duration_*_ms`, `easing_*`, `spring_control`, `spring_move`, `distance_short_px/rems`, `distance_medium_px/rems`）
  - `FeedbackSpec`、`ReduceMotionMode` (`System`, `Reduce`, `Allow`)、`NavStyle` (`ExpandedSidebar`, `TonalNavRail`)、`InteractionPolicy`
  - `NorelScope`（局部作用域覆写：`surface_policy`, `surface_level`, `density`, `radius_override`, `show_border`, `accent_override`）
- **`preset`**:
  - `PresetId` (`Precision`, `Tonal`)、`SeedColor` (`Indigo #6750A4`, `Cobalt #386AE0`, `Sage #386A50`, `Terracotta #9C4527`, `Rose #984061`, `Custom(RgbaColor)`)
  - `DesignConfig`（serde JSON `to_json_pretty` / `from_json`、`to_rust_snippet()`、`reset_to_preset_defaults()`、`effective_density()`）
  - `DesignPreset::resolve(config, caps)` / `DesignPreset::resolve_current(config)`：完整 8 维解析 `Precision` 与 `Tonal`（基于 `material-colors 0.5.0` `SchemeTonalSpot` + OLED 纯黑覆盖），所有 5 Seed × 3 Mode × 2 Preset 均通过 WCAG 自动单测门禁。
- **`keymap` & `pane`**:
  - `KeyModifiers`, `LogicalKey`, `KeyChord`, `CommandId`, `CommandDescriptor`, `CommandRegistry`
  - `PaneId`, `PaneIdGenerator`, `PaneMeta`, `PaneDescriptor`, `ToastLevel`, `WorkspaceIntent`, `IntentQueue`

---

## 2. 契约二：`foundation/norel-ui` 根挂载、全量主题投影与精选原语

### 2.1 双后端 Cargo Features（强制互斥，零 `syntect`）
```toml
[features]
default = ["backend-gpui-fast"]
backend-gpui-fast = ["gpui-kit/gpui-fast", "gpui-kit/component", "gpui-kit/assets"]
backend-gpui-pre = ["gpui-kit/gpui-pre", "gpui-kit/component", "gpui-kit/assets"]
```
Crate 根必须以 `compile_error!` 保证两者严格二选一，并暴露 `is_gpui_fast()`、`active_backend_name()`、`active_backend_badge()`。

### 2.2 `NorelRoot`（强制挂载 `gpui_base::Root`，禁止重复造弹窗/Toast 栈）
```rust
pub struct NorelRoot;

impl NorelRoot {
    /// 窗口创建时的唯一合法根包装：返回 `gpui_base::Root` Entity。
    pub fn wrap(
        view: impl Into<gpui_kit::AnyView>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<gpui_kit::base::Root>;

    /// 打开上游托管 Dialog（自带 Presence + FocusTrap + .occlude() + on_scroll 拦截）。
    pub fn open_dialog<F>(window: &mut Window, cx: &mut App, build: F)
    where
        F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static;

    /// 打开上游托管 Sheet，并在内容/容器层补齐滚轮防穿透守卫（禁止滚轮穿透到底层 VirtualList）。
    pub fn open_sheet<F>(placement: Placement, window: &mut Window, cx: &mut App, build: F)
    where
        F: Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static;

    /// 通过上游 NotificationList 推送通知（严禁手写 SuiteToastStack）。
    pub fn push_notification(note: impl Into<Notification>, window: &mut Window, cx: &mut App);
}
```
> **重要约束**：上游 `gpui-component::Sheet` 仅调用 `.occlude()`，Phase 1 必须在 `NorelRoot::open_sheet` 与/或遮罩封装层补齐 `on_scroll_wheel(|_, _, cx| cx.stop_propagation())`，并通过 Win32 滚轮注入验证 0 穿透。

### 2.3 `apply_design_preset` 全量投影契约（含 `Theme::motion` 与 `reduce_motion`）
```rust
#[derive(Clone, Debug)]
pub struct NorelDesignState {
    pub preset: DesignPreset,
    pub ui_font: SharedString,
    pub mono_font: SharedString,
}
impl gpui_kit::Global for NorelDesignState {}

pub fn init_norel_ui(cx: &mut App, config: DesignConfig, caps: PlatformCapabilities);
pub fn apply_design_preset(preset: DesignPreset, window: Option<&mut Window>, cx: &mut App);
pub fn active_design_preset(cx: &App) -> DesignPreset;
```
`apply_design_preset` 单次调用必须同步以下 **全部 6 条通道**，确保 75+ 上游组件与 Norel 原语零割裂：
1. **Global State**：写入 `NorelDesignState`；
2. **Reduced Motion**：调用 `gpui_base::set_reduce_motion_preference(...)` 同步 `ReduceMotionMode::{System, Reduce, Allow}`；
3. **Mode & Colors**：按 `ThemeMode` 切换 `ComponentThemeMode`（`Light` / `Dark`，`Oled` 走 `Dark`），把 `ColorRoles` 完整映射到 `ThemeColor`（`background`/`surface`、`foreground`/`on_surface`、`muted`/`surface_container_low`、`muted_foreground`/`on_surface_muted`、`border`/`outline_variant`、`input`/`outline`、`ring`/`primary`、`primary`/`on_primary`、`secondary`/`surface_container`、`accent`/`secondary_container`、`sidebar*`、`popover*`/`surface_container_high`、`list*`、`danger`/`success`/`warning`、`title_bar*`、`overlay`/`overlay_scrim`、`switch*`）；
4. **Geometry & Chrome**：同步 `radius = px(style.radius.md)`、`radius_lg = px(style.radius.lg)`、`shadow = style.card_shadow.is_enabled()`、`focus_ring = style.show_focus_ring`；
5. **Typography**：同步已安装探测后的 `font_family`、`mono_font_family`、`font_size = px(typography.body_px)`、`mono_font_size = px(typography.mono_px)`；
6. **`Theme::motion` (`MotionTokens`)**：
   - `duration_instant/fast/normal/slow` ← `Duration::from_millis(motion.duration_*_ms as u64)`
   - `easing_enter/exit/move` ← `Easing::cubic_bezier(x1, y1, x2, y2)`（安全 fallback，禁止 `.unwrap()`/`.expect()`）
   - `spring_control` ← `Spring::new(Duration::from_millis(response_ms)).with_damping(damping_ratio).with_epsilon(epsilon)`
   - `spring_move` ← `Spring::new(Duration::from_millis(response_ms)).with_damping(damping_ratio).with_epsilon(epsilon)`
   - `distance_short` / `distance_medium` ← `rems(motion.distance_*_rems())`

### 2.4 精选差异化原语与四级覆写
- **`NorelSurface`**（`src/surface.rs`）：
  - 构造：`NorelSurface::new(level: SurfaceLevel)`，链式支持 `.scope(NorelScope)`、`.interactive(bool)`、`.card()`（默认 `SurfaceLevel::Default` + `radius.card`）与 GPUI `Styled` 逃生舱；
  - 在 `Precision` 下渲染 `1px` `outline_variant` 描边 + 锐利圆角；在 `Tonal` 下渲染无框 5 级 Tonal 背景色 + `20px` 圆角 + 柔和阴影；显式支持 `&NorelScope` 局部覆写。
- **`NorelNavRail`**（`src/nav_rail.rs`）：
  - 数据项：`NorelNavItem { id: SharedString, label: SharedString, icon: IconName, section: Option<SharedString> }`；
  - 依据 `preset.interaction.nav_style` 自动形态切换：
    * `NavStyle::ExpandedSidebar`（`Precision`）：`200px` 展开侧栏 + 左侧 `2.5px` 细竖高亮条（宽度 `< 760px` 自动收折为 `56px` 图标轨）；
    * `NavStyle::TonalNavRail`（`Tonal`）：`80px` 垂直图标+标签窄轨 + **`gpui_base::spring` 垂直滑动胶囊指示器**（遵守 `cx.reduce_motion()`）。
- **`NorelTitlebar`**（`src/titlebar.rs`）：
  - 遵循 `PlatformKind::window_controls_side()`，适配 `style.spacing.titlebar_height`（`36px` Precision / `42px` Tonal），提供无边框 `frameless_window_options(preset, size)`、清晰 `— □ ×` 窗口按钮与右/中自定义 slot。
- **Windows Manifest 共享辅助**（`apps/norel-studio/build.rs` 与 `foundation/norel-ui/src/windows_manifest.rs`）：
  - `backend-gpui-fast` 在 Windows MSVC 必须嵌入 `PerMonitorV2` + `SegmentHeap` + `Microsoft.Windows.Common-Controls 6.0.0.0` Manifest（`/MANIFEST:EMBED` + `/MANIFESTINPUT:<path>`），杜绝 `0xC0000139`（`comctl32.dll!TaskDialogIndirect`）启动失败。

---

## 3. 契约三：`MiniWorkbench` 端到端应用级 Pattern

路径：`foundation/norel-ui/src/patterns/mini_workbench.rs`

- **定位**：用真实生产级组件验证整个设计系统端到端闭环（不是玩具卡片拼盘）。
- **必须包含的真实交互链路**：
  1. 左侧 `NorelNavRail`（在 `Precision` 与 `Tonal` 之间实时形态切换，驱动工作区子视图切换）；
  2. 顶部上游 `gpui_component::TabBar`（由 `Theme::motion` 弹簧驱动滑块，切换 `All Events` / `Warnings & Errors` / `Pinned` 过滤视角）；
  3. 实时过滤栏：上游 `gpui_component::Input`（完整支持中文 IME 与英文即时过滤）+ 快捷筛选按钮；
  4. 主体双栏：上游 `h_resizable` 分栏，左侧为 **10,000 行 `VirtualList`** 日志/诊断流（单行省略、列对齐、零重叠），右侧为 `NorelSurface` 详情检查器（含 `NorelScope` 局部覆写演示区）；
  5. 真实浮层与意图路由：通过 `NorelRoot::open_dialog`（新建任务/确认弹窗）、`NorelRoot::open_sheet`（滚轮防穿透设置抽屉）与 `NorelRoot::push_notification`（响应 `WorkspaceIntent::ShowToast`）执行操作。
- **公开结构建议**：`pub struct MiniWorkbench`（实现 GPUI `Render`），构造 `MiniWorkbench::new(window, cx)`，提供 `pub fn open_inspector_sheet(&mut self, window, cx)` 与 `pub fn open_action_dialog(&mut self, window, cx)` 供 Studio CLI 锚点直接触发。

---

## 4. 契约四：`apps/norel-studio` 页面树与 `InspectorState`

### 4.1 三层信息架构与 `StudioPage` 枚举
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StudioPage {
    Foundations(FoundationsPage),
    Components(ComponentsPage),
    Patterns(PatternsPage),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoundationsPage {
    ColorsAndElevation,   // 5 级 Surface Ladder、角色矩阵与实时 WCAG 对比度读数
    TypographyAndDensity, // 中英字体栈、排版层级与 Compact/Standard/Comfortable 密度
    MotionAndFeedback,    // gpui_base::spring 实时演示、Switch/TabBar 节奏与 Reduced Motion
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentsPage {
    ControlsAndInputs,    // 上游 Button/Switch/Checkbox/Slider/Input(中文 IME)/Textarea 统一换肤矩阵
    NavigationAndTabs,    // NorelNavRail + TabBar(Segmented/Pill/Underline) + NorelSurface(含 NorelScope)
    OverlaysAndFeedback,  // NorelRoot 真实 Dialog / Sheet(滚轮防穿透测试台) / Notification / Popover
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatternsPage {
    MiniWorkbench,        // 真实可交互迷你专业工作台（支持沉浸预览模式）
}
```

### 4.2 右侧可折叠 Inspector 契约（`InspectorState`）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeExportTab {
    Json,
    RustSnippet,
}

#[derive(Debug, Clone)]
pub struct InspectorState {
    pub open: bool,
    pub config: DesignConfig,
    pub capabilities: PlatformCapabilities,
    pub show_export_drawer: bool,
    pub export_tab: CodeExportTab,
    pub local_scope_preview: NorelScope,
}
```
- **单向数据流**：用户在 Inspector 修改 Preset (`Precision`/`Tonal`)、Seed Color（5 内置色块）、Mode (`Light`/`Dark`/`Oled`)、Density (`Compact`/`Standard`/`Comfortable`)、Reduced Motion (`System`/`Reduce`/`Allow`) 或点击 **Reset to Preset Defaults** 时：
  1. 更新 `inspector.config`；
  2. 调用 `DesignPreset::resolve(config.clone(), inspector.capabilities)`；
  3. 立即调用 `norel_ui::apply_design_preset(preset, Some(window), cx)`，全局同步所有 Norel 原语与 75+ 上游组件；
  4. 导出预览区实时显示 `config.to_json_pretty()` 或 `config.to_rust_snippet()`。

### 4.3 确定性自动化 CLI 锚点（`norel-studio` 二进制）
- `--preset <precision|tonal>`（默认 `precision`）
- `--seed <indigo|cobalt|sage|terracotta|rose|#RRGGBB>`（默认随 preset：`cobalt` / `indigo`）
- `--theme <light|dark|oled>`（默认 `dark`）
- `--density <compact|standard|comfortable>`（默认随 preset：`compact` / `standard`）
- `--page <colors|typography|motion|controls|navigation|overlays|workbench>`（默认 `workbench` 或 `colors`）
- `--inspector <open|closed>`（默认 `open`）
- `--open-dialog` / `--open-sheet`（启动后自动打开对应 `NorelRoot` 托管浮层便于截图与防穿透压测）
- `--auto-exit-ms <ms>`（可选，未传时绝不自动退出）
