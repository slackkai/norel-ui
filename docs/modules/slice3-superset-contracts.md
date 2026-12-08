# Slice 3 核心接口冻结契约：`norel-ui` 严格超集、可编程设计系统与 6 大语言重型控件统一（Single Source of Truth）

> **状态**：已冻结（2026-12-08，Slice 3 架构定稿）  
> **适用范围**：`foundation/norel-design/**`、`foundation/norel-ui/**`、`apps/norel-studio/**`、`tools/check_workspace.ps1`  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1+ §1–§5）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/modules/slice2-general-ui-contracts.md](slice2-general-ui-contracts.md)  
> **上游依据**：`gpui-kit 0.12.0` / `gpui-component 0.12.0` / `gpui-base 0.12.0` 真实源码核验（见 board `#94`）。  
> **核心目标**：将 `norel-ui` 打造成超越裸 `gpui-kit 0.12` 的严格超集入口——在保持纯 Rust 零 UI 内核、双后端常绿、0 `syntect`、0 `unsafe` 与 0.00% 静止 CPU 铁律的同时，补齐 140/140 主题投影、HCT 数据可视化色盘、可编程自定义设计系统构造器、完整可组合 `NorelScope`、6 大语言深度重型控件封装、`NorelApp` 零样板启动器、3 个独立可运行示例与 Studio 深度展示。

---

## 0. 全局红线与行控预算（不可突破）

1. **安全、依赖与双后端**：
   - 全工作区（含 `foundation/norel-ui/examples/*.rs` 与 `build.rs`）强制 `#![forbid(unsafe_code)]`；
   - `foundation/norel-design` 严禁引入 GPUI 或任何 OS 图形依赖（保持 4 端纯 Rust 编译常绿）；
   - 非测试代码（含 `examples/`）零 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；`cargo clippy --workspace --all-targets -- -D warnings` 0 警告；
   - `backend-gpui-fast`（默认）与 `backend-gpui-pre` 双后端全靶点（含 `--examples`）编译与单测全绿；`Cargo.lock` 与双后端 `cargo tree` 中 **`0` `syntect`**、`0` AGPL/GPL/LGPL/SSPL；
   - **`foundation/norel-ui/src/` 隔离红线**：非测试代码中 **`0` 处 `PresetId::*`**（100% Token/枚举驱动）；除 `backend.rs` 与 `lib.rs` 顶部互斥检查外 **`0` 处 `#[cfg(feature = "backend-gpui-*")]`**。
2. **文件与函数规模硬上限**：
   - **单文件严格 `<= 450` 行、单函数严格 `<= 100` 行**；
   - 既有接近上限的文件（`spec/style.rs` 437L、`spec/behavior.rs` 400L、`theme_bridge.rs` 439L、`button.rs` 448L、`studio_shell/actions.rs` 436L、`studio_shell/stage.rs` 423L）**必须**采用本契约指定的新子模块拆分方案，禁止堆砌越界。
3. **渲染与低功耗底线**：
   - `norel-ui` 自身非测试源码 **`0` 处 `window.paint_path`**（`NorelPopover` 强制 `.arrow(false)`）；上游 `Chart` 在静态展示中允许使用 `gpui-base` 内置带缓存的 plot 路径，静态页必须保持 **`0.00%` 静止 CPU**（示例与 Studio 图表默认 `.appear(false)` 或 1s 入场后即归零）；
   - **`0` 常驻 `FastRoundedClip`**：严禁在 `Table` 或带 `.overflow_hidden()` 的同一节点上链式 `.rounded(>0)`；`DataTable` 强制 `.bordered(false)` 托管于 `NorelTableFrame`。

---

## 1. 支柱一：可编程设计系统、HCT 数据色盘与完整 `NorelScope`（`foundation/norel-design`）

### 1.1 `BorderStyle` 语义边框枚举（`spec/differentiation.rs`，`<= 420` L）
消除浮层/重型包装器中任何按 `PresetId` 分支的冲动，在 `spec/differentiation.rs` 新增并加入 `StyleSpec::border_style`（带 `#[serde(default)]`）：

```rust
/// Structural container border paradigm independent of `PresetId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BorderStyle {
    /// Borderless tonal elevation (`Tonal`).
    None,
    /// Crisp 1px `outline_variant` hairline (`Precision`, `Atmosphere`).
    #[default]
    Hairline,
    /// Horizontal top/bottom editorial ink rules (`Paper`).
    EditorialRule,
    /// 1px strong `outline` + top aluminum highlight bevel & dark bottom lip (`Tactile`).
    BeveledChassis,
    /// Bold 2px solid high-contrast `outline` ink frame (`Swiss`).
    BoldInk,
}
impl BorderStyle {
    pub const ALL: [Self; 5] = [
        Self::None, Self::Hairline, Self::EditorialRule, Self::BeveledChassis, Self::BoldInk,
    ];
    #[must_use] pub const fn label(self) -> &'static str;
    /// Canonical border style aligned with a [`CardStyle`].
    #[must_use] pub const fn for_card_style(card: CardStyle) -> Self;
}
```
- 6 大预设默认映射：`Precision => Hairline`、`Tonal => None`、`Paper => EditorialRule`、`Atmosphere => Hairline`、`Tactile => BeveledChassis`、`Swiss => BoldInk`。

### 1.2 HCT 数据可视化色盘与命名语义色盘（`spec/data_palette.rs` NEW，`<= 320` L）
挂载至 `ColorRoles`（`spec/style.rs`，不破坏 `Copy`/`Eq` 与旧 JSON 兼容）：
```rust
// 在 spec/style.rs 的 ColorRoles 末尾追加（#[serde(default)] 保持旧 JSON 100% 兼容）：
#[serde(default)]
pub data: DataPalette,
#[serde(default)]
pub named: NamedPalette,
```
`spec/data_palette.rs` 冻结结构与算法：
```rust
/// 8-series categorical HCT data-visualization palette plus financial & grid tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataPalette {
    /// 8 perceptually separated series colors (`series[0..5]` project to `ThemeColor::chart_1..chart_5`).
    pub series: [RgbaColor; 8],
    /// Upward / positive financial candle & delta color (`ThemeColor::chart_bullish`).
    pub bullish: RgbaColor,
    /// Downward / negative financial candle & delta color (`ThemeColor::chart_bearish`).
    pub bearish: RgbaColor,
    /// Subtle structural chart gridline color (`ThemeColor::chart_grid`).
    pub grid: RgbaColor,
}

/// Mode-aware 6-hue base + light named palette projecting the remaining 12 `ThemeColor` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedPalette {
    pub red: RgbaColor,
    pub red_light: RgbaColor,
    pub green: RgbaColor,
    pub green_light: RgbaColor,
    pub blue: RgbaColor,
    pub blue_light: RgbaColor,
    pub yellow: RgbaColor,
    pub yellow_light: RgbaColor,
    pub magenta: RgbaColor,
    pub magenta_light: RgbaColor,
    pub cyan: RgbaColor,
    pub cyan_light: RgbaColor,
}
```
- **精确 HCT 推导规则（确保 6 预设 × 6 种子 × 3 模式全过 `>= 3.0:1` 图形对比度 + 相邻色相高分离）**：
  - 使用 `material_colors::palette::TonalPalette::from_hue_and_chroma(hue, chroma).tone(t)`；
  - `DataPalette::from_seed(seed: RgbaColor, mode: ThemeMode, outline_variant: RgbaColor) -> Self`：
    - 种子色相 `h0 = seed.to_hct().get_hue()`；
    - 8 序列色相偏移（相邻最小间隔 `>= 120°`，全局两两最小间隔 `>= 35°`）：`[0.0, 145.0, 265.0, 45.0, 195.0, 315.0, 95.0, 230.0]`；
    - 彩度 `chroma = 48.0`（HCT 自动 sRGB 色域裁剪且严格保明度 `L*`）；
    - 模式明度交替（强化色觉友好与对比度余量）：
      - `Light`：偶数项 `tone(44)`、奇数项 `tone(50)`（对 `#EAE8E3` 铝底 `>= 3.6:1`，对 `#FFFFFF` 白底 `>= 4.3:1`）；
      - `Dark | Oled`：偶数项 `tone(68)`、奇数项 `tone(75)`（对 `#2A2D32` 深炭卡片 `>= 5.5:1`，对 `#000000` OLED `>= 8.5:1`）；
    - `bullish`：hue `148.0°`, chroma `48.0`, `Light => tone(44)`, `Dark | Oled => tone(70)`；
    - `bearish`：hue `25.0°`, chroma `52.0`, `Light => tone(45)`, `Dark | Oled => tone(68)`；
    - `grid`：`outline_variant.with_alpha(if mode.is_dark() { 115 } else { 140 })`。
  - `NamedPalette::for_mode(mode: ThemeMode) -> Self`：
    - 6 标准色相：`red 25°`、`green 145°`、`blue 255°`、`yellow 92°`、`magenta 325°`、`cyan 200°`；
    - `Light`：主色 `chroma 52.0, tone(44)`（含 `yellow` 自动保 `L*=44` 呈可读琥珀金，`>= 3.5:1`），`*_light` 为 `chroma 26.0, tone(86)`；
    - `Dark | Oled`：主色 `chroma 48.0, tone(68)`（`>= 5.0:1`），`*_light` 为 `chroma 36.0, tone(82)`。
  - `Default` 实现：`DataPalette::from_seed(SeedColor::Cobalt.color(), ThemeMode::Dark, RgbaColor::from_hex(0x26_2B_35))` 与 `NamedPalette::for_mode(ThemeMode::Dark)`。
  - 6 个内置预设解析器（`preset/{precision,tonal,paper,atmosphere,tactile,swiss}.rs`）统一填充 `data: DataPalette::from_seed(seed, mode, outline_variant)` 与 `named: NamedPalette::for_mode(mode)`。
  - 便捷方法：`DataPalette::series_at(&self, index: usize) -> RgbaColor`（取模 `index % 8`，零越界 panic）。

### 1.3 可编程自定义设计系统构造器（`preset/builder.rs` NEW `<= 360` L + `preset/contrast.rs` NEW `<= 190` L）

1. **`DesignPreset` 向后兼容扩展（`preset/mod.rs`）**：
   - 在 `DesignPreset` 结构体追加（不改既有 `id: PresetId` 字段）：
     ```rust
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub custom_name: Option<String>,
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub custom_slug: Option<String>,
     ```
   - 公开类型别名（`spec/mod.rs` & 根导出）：`pub type RadiusScale = RadiusTokens;`、`pub type DensityScale = Density;`。
   - `DesignPreset` 新增方法：
     - `pub fn display_name(&self) -> &str`（优先 `custom_name`，回退 `self.id.label()`）
     - `pub fn slug(&self) -> String`（优先 `custom_slug`，回退 `self.id.label().to_ascii_lowercase()`）
     - `pub fn is_custom(&self) -> bool`
     - `pub fn builder(base: PresetId) -> DesignPresetBuilder`
     - `pub fn custom(name: impl Into<String>) -> DesignPresetBuilder`
     - `pub fn validate_contrast(&self) -> ContrastReport`

2. **`DesignPresetBuilder`（`preset/builder.rs`）**：
   - 构造入口：
     - `DesignPresetBuilder::from_preset(base: PresetId, config: DesignConfig, caps: PlatformCapabilities) -> Self`
     - `DesignPresetBuilder::from_base(base: PresetId) -> Self`
     - `DesignPresetBuilder::new(name: impl Into<String>, config: DesignConfig, caps: PlatformCapabilities) -> Self`
   - 链式覆写 API（所有方法 `#[must_use]`）：
     - `.name(impl Into<String>)` / `.slug(impl Into<String>)`
     - `.shell_layout(ShellLayoutKind)` / `.nav_style(NavStyle)`
     - `.card_style(CardStyle)` / `.button_style(ButtonStyle)` / `.input_style(InputStyle)` / `.switch_style(SwitchStyle)`
     - `.interaction_signature(InteractionSignature)` / `.border_style(BorderStyle)`
     - `.card_shadow(ShadowElevation)` / `.overlay_shadow(ShadowElevation)`
     - `.radii(RadiusTokens)` / `.typography_serif(bool)`
     - `.seed(SeedColor)` / `.custom_seed_hex(&str)` / `.try_custom_seed_hex(&str) -> Result<Self, ColorParseError>`
     - `.mode(ThemeMode)` / `.density(Density)` / `.backdrop(BackdropCapability)`
     - `.motion(MotionSpec)` / `.feedback(FeedbackSpec)`
     - `.data_palette(DataPalette)`
     - `.colors_override(impl Fn(&mut ColorRoles) + 'static)`（采用 `Fn(&mut ColorRoles)` 使 `&self` 可无损预览对比度！）
   - **`.build(self) -> DesignPreset` 一致性语义（顺序无关）**：
     1. 先以最终 `config`（含最新 `mode`/`seed`/`density`/`requested_backdrop`）+ `caps` 调用 `DesignPreset::resolve`，自动通过 HCT 重算全套自洽的 `ColorRoles`（含 `DataPalette` & `NamedPalette`）与 `BackdropSurfaceAlpha`；
     2. 依次应用全部显式 `Option` 轴覆写；若 `card_style` 被覆写而 `border_style` 未显式指定，则自动同步 `border_style = BorderStyle::for_card_style(card_style)` 与 `show_card_border`；若 `interaction_signature` 被覆写而 `feedback` 未整体替换，则同步 `feedback.signature` 及 `ripple_enabled` / `spotlight_alpha`；
     3. 最后依次应用 `data_palette` 与 `colors_override`，并写入 `custom_name` / `custom_slug`，返回可直接传入 `apply_design_preset(preset, window, cx)` 的完整 `DesignPreset`。
   - **`.validate_contrast(&self) -> ContrastReport`**（不消耗 `self`，内部构建临时预览后委托 `ContrastReport::evaluate(&style)`）。

3. **`ContrastReport` & `ContrastIssue`（`preset/contrast.rs`）**：
   ```rust
   #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
   pub struct ContrastIssue {
       pub pair_name: String,
       pub actual_ratio: f64,
       pub required_ratio: f64,
       pub foreground: RgbaColor,
       pub background: RgbaColor,
   }

   #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
   pub struct ContrastReport {
       pub min_aaa_text_ratio: f64,
       pub min_aa_text_ratio: f64,
       pub min_data_graphical_ratio: f64,
       pub min_series_adjacent_hue_deg: f64,
       pub passes_wcag_aa: bool,
       pub passes_wcag_aaa_text: bool,
       pub passes_data_graphical: bool,
       pub issues: Vec<ContrastIssue>,
   }

   impl ContrastReport {
       #[must_use] pub fn evaluate(style: &StyleSpec) -> Self;
       #[must_use] pub fn is_all_pass(&self) -> bool;
       #[must_use] pub fn summary_badge(&self) -> String;
   }
   ```
   - 核验项：`on_surface` vs `surface` (`>= 7.0` AAA)、`inverse_on_surface` vs `inverse_surface` (`>= 7.0`)、`on_surface_muted` vs `surface` & `surface_container_low` (`>= 4.5` AA)、`primary` vs `surface` (`>= 3.0`)、10 组语义前景/背景对 (`>= 4.5` AA)、`DataPalette::series[0..8]` + `bullish` + `bearish` 对 `surface` & `surface_container` (`>= 3.0` 图形对比度)、以及相邻 `series` 色相角距离 (`min_series_adjacent_hue_deg`)。

### 1.4 完整可组合 `NorelScope`（`spec/scope.rs` NEW，`<= 320` L）
将 `NorelScope` 从 `spec/behavior.rs` 抽离至独立 `spec/scope.rs`（`spec/behavior.rs` 通过 `pub use crate::spec::scope::NorelScope;` 保持 100% 路径兼容），保持 `Copy + PartialEq + Default + Serialize + Deserialize` 与旧 JSON 100% 兼容（所有新字段带 `#[serde(default)]`）：
- **新增 9 个字段**（共 20 个 `Option` 轴）：
  - `pub button_style: Option<ButtonStyle>`
  - `pub input_style: Option<InputStyle>`
  - `pub nav_style: Option<NavStyle>`
  - `pub border_style: Option<BorderStyle>`
  - `pub card_shadow: Option<ShadowElevation>`
  - `pub overlay_shadow: Option<ShadowElevation>`
  - `pub use_serif_headings: Option<bool>`
  - `pub mode_override: Option<ThemeMode>`
  - `pub colors: Option<ColorRoles>`
- **新增链式构造器**：`with_button_style`、`with_input_style`、`with_nav_style`、`with_border_style`、`with_card_shadow`、`with_overlay_shadow`、`with_serif_headings`、`with_mode`、`with_colors`。
- **新增组合与解析方法**：
  - `pub const fn from_preset(preset: &DesignPreset) -> Self`：完整捕获预设的 17 个语义与色盘轴，**刻意保持 `radius_override: None` / `surface_level: None` / `accent_override: None`**，让子树内的 Card / Button / Input / Switch 各自遵循自身风格自然圆角与层级而不互相污染！
  - `pub const fn merge(&self, parent: &Self) -> Self`：子作用域 `self` 优先，缺省字段逐项 `.or(parent.field)` 回退父作用域。
  - `pub fn apply_to_preset(&self, base: &DesignPreset) -> DesignPreset`：纯 Rust 投影出局部生效的 `DesignPreset` 副本（覆写 `colors`/`mode`/`density`/`surface_policy`/`card_style`/`button_style`/`input_style`/`switch_style`/`nav_style`/`border_style`/`card_shadow`/`overlay_shadow`/`use_serif_headings`/`show_card_border`/`interaction_signature`/`ripple_enabled`/`elastic_switch_thumb`，并在 `colors`/`mode_override` 与全局不同时同步 `backdrop_alpha = OPAQUE`、更新 `specular_rim_alpha` 保证跨模式嵌套对比度清晰）。

### 1.5 `foundation/norel-design/src/preset/tests_slice3.rs`（NEW，`<= 280` L）
自动化测试必覆盖：
1. **18 + 108 组合 `DataPalette` & `NamedPalette` 门禁**：6 预设 × 3 模式（以及全部 6 内置种子 = 108 组合）下 `series[0..8]`、`bullish`、`bearish` 对 `surface` 与 `surface_container` 对比度 `>= 3.0:1`、相邻 `series` HCT 色相差 `>= 90°`、`NamedPalette` 6 主色对 `surface` `>= 3.0:1`；
2. **`DesignPresetBuilder` & `ContrastReport` 测试**：自定义第 7 风格构建（修改 `mode` / `custom_seed_hex` / 混搭 `CardStyle`+`ButtonStyle`+`BorderStyle`+`typography_serif`）、构建顺序无关性、`colors_override` 生效、`ContrastReport::evaluate` 正确识别通过与人为破坏对比度后的失败项；
3. **`NorelScope` 组合测试**：`from_preset`（确认 `radius_override.is_none()`）、`merge`（子覆盖父）、`apply_to_preset`（Dark Tactile 嵌套于 Light Paper 后全部颜色与样式切换）、旧版 JSON 反序列化 100% 兼容。

---

## 2. 支柱二：140/140 主题全量投影、子树作用域解析与超集重导出（`foundation/norel-ui`）

### 2.1 `theme_colors.rs`（`<= 380` L）& `theme_bridge.rs`（`<= 448` L）
1. **`theme_colors.rs` 补齐最后 20 个 `ThemeColor` 字段 -> 140/140**：
   - 新增 `project_data_and_named_palettes(out: &mut ThemeColor, roles: &ColorRoles)`：
     - `chart_1..chart_5` ← `roles.data.series[0..5]`
     - `chart_bullish` ← `roles.data.bullish`、`chart_bearish` ← `roles.data.bearish`、`chart_grid` ← `roles.data.grid`
     - `red`/`red_light`、`green`/`green_light`、`blue`/`blue_light`、`yellow`/`yellow_light`、`magenta`/`magenta_light`、`cyan`/`cyan_light` ← `roles.named.*`
   - **140/140 穷举哨兵单测**：将 `ThemeColor` 全部 140 个字段预先写为不可能出现的哨兵 `Hsla`（通过穷举 140 字段 helper），调用 `project_theme_colors` 后断言 **140/140 字段均已更新且无一残留哨兵值**。
   - 暴露 `NorelDataPalette`（及 `pub type NorelChartPalette = NorelDataPalette;`）：
     ```rust
     #[derive(Debug, Clone, Copy, PartialEq)]
     pub struct NorelDataPalette {
         pub series: [Hsla; 8],
         pub bullish: Hsla,
         pub bearish: Hsla,
         pub grid: Hsla,
     }
     impl NorelDataPalette {
         #[must_use] pub fn from_data_palette(data: &DataPalette) -> Self;
         #[must_use] pub const fn series(&self, idx: usize) -> Hsla; // idx % 8
         #[must_use] pub fn series_alpha(&self, idx: usize, alpha: f32) -> Hsla;
     }
     #[must_use] pub fn active_data_palette(cx: &App) -> NorelDataPalette;
     #[must_use] pub fn active_chart_palette(cx: &App) -> NorelDataPalette;
     #[must_use] pub fn active_data_palette_for_scope(scope: Option<&NorelScope>, cx: &App) -> NorelDataPalette;
     ```
2. **`theme_bridge.rs` 增量（仅 +4 行，严守 `<= 450` L）**：
   - 在 `apply_design_preset` 的 `Theme::update(cx, |theme| { ... })` 中新增：
     ```rust
     theme.notification.margins.top = px(style.spacing.titlebar_height + 16.0);
     theme.list.active_highlight = true;
     ```
   - `pub use crate::theme_colors::{NorelChartPalette, NorelDataPalette, active_chart_palette, active_data_palette, active_data_palette_for_scope};`

### 2.2 诚实局部作用域解析与 `NorelScopeBox`（`foundation/norel-ui/src/scope.rs` NEW，`<= 230` L）
遵循 [ARCHITECTURE_RULES.md §2](../ARCHITECTURE_RULES.md)，严禁全局 `Theme` 临时劫持黑魔法：
```rust
/// Resolves the effective `DesignPreset` for a component carrying an optional local `NorelScope`.
#[must_use]
pub fn resolve_scoped_preset(scope: Option<&NorelScope>, cx: &App) -> DesignPreset;

/// Resolves surface bg honoring local color/mode overrides (forces opaque when local mode/colors
/// diverge from global window backdrop to prevent cross-polarity translucency bleed).
#[must_use]
pub fn scoped_surface_bg(
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    level: SurfaceLevel,
    cx: &App,
) -> RgbaColor;

/// Resolves heading font honoring `scope.use_serif_headings` -> `preset.style.use_serif_headings`.
#[must_use]
pub fn scoped_heading_font(preset: &DesignPreset, cx: &App) -> SharedString;

/// Lightweight scoped subtree host painting its own canvas/card colors & border in the target
/// language and vending the resolved `NorelScope` to child builders (ideal for cross-mode splits
/// such as Dark Tactile docked beside Light Paper in a single window).
#[derive(IntoElement)]
pub struct NorelScopeBox { /* scope, level, framed, style, children */ }
impl NorelScopeBox {
    #[must_use] pub fn new(scope: NorelScope) -> Self;
    #[must_use] pub fn from_preset(preset: &DesignPreset) -> Self;
    #[must_use] pub fn level(mut self, level: SurfaceLevel) -> Self; // default Canvas
    #[must_use] pub fn framed(mut self, framed: bool) -> Self;        // default true
    #[must_use] pub fn child_with_scope<E: IntoElement>(self, build: impl FnOnce(NorelScope) -> E) -> Self;
}
// impl ParentElement + impl Styled for NorelScopeBox
```
- **既有原语 1 行接线**（零行控膨胀）：`surface.rs`、`button.rs`（同步用 `scoped_surface_bg` 算 `glass_bg` 并确保 `button.rs <= 450` L）、`input_frame.rs`、`switch.rs`、`nav_rail.rs`、`tabs.rs`、`segmented.rs`、`badge.rs`、`callout.rs` 统一改调 `resolve_scoped_preset(self.scope.as_ref(), cx)`，使嵌套 `NorelScope::from_preset(...)` 开箱驱动全部 Norel 自有控件的颜色、文字、边框、阴影、圆角与交互签名！

### 2.3 `upstream.rs` 策展超集重导出（`<= 160` L，严格 0 `syntect`）
基于 `gpui-component-0.12.0/src/lib.rs` 源码核验路径（注意 `time` 模块为私有，对外直接暴露 `calendar` / `date_picker` / `time_field`）：
- `pub use gpui_kit::component::chart::{AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, RadarLabel, SankeyChart, SankeyLabel};`
- `pub use gpui_kit::component::plot;`
- `pub use gpui_kit::component::calendar::{Calendar, CalendarEvent, CalendarState, Date, Matcher};`
- `pub use gpui_kit::component::date_picker::{DatePicker, DatePickerEvent, DatePickerState, DateRangePreset, DateRangePresetValue, DateTime};`
- `pub use gpui_kit::component::time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision, TimeSegment};`
- `pub use gpui_kit::component::dock::{BasePanel, BasePanelView, DockArea, DockAreaRenderer, DockAreaState, DockContext, DockEvent, DockLayout, DockPlacement, DockSkin, DockState, DockToggleEvent, Panel, PanelBuilder, PanelEvent, PanelHandle, PanelId, PanelInfo, PanelRegistry, PanelState, PanelStyle, PanelView, TabGroup, TabGroupEvent, TabGroupRenderer, TitleStyle, register_panel};`
- `pub use gpui_kit::component::diff::{Diff, DiffEvent, DiffFile, DiffFileStatus, DiffHoverHighlight, DiffMode, DiffParseError, DiffParseOptions, DiffSide, DiffState};`
- `pub use gpui_kit::component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState, ColorSelect};`
- `pub use gpui_kit::component::hover_card::{HoverCard, HoverCardState};`
- `pub use gpui_kit::component::pagination::Pagination;`
- `pub use gpui_kit::component::rating::Rating;`
- `pub use gpui_kit::component::carousel::{Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPagination, CarouselPaginationItem, CarouselPrevious, CarouselState};`
- `pub use gpui_kit::component::collapsible::Collapsible;`
- `pub use gpui_kit::component::clipboard::Clipboard;`
- `pub use gpui_kit::component::description_list::{DescriptionItem, DescriptionList, DescriptionText};`
- `pub use gpui_kit::component::searchable_list::{SearchableListDelegate, SearchableListItem};`
- `pub use gpui_kit::component::Selectable;`
- **继续排除**：`ProgressCircle` 与裸无限动画 `Skeleton`；严禁开启 `gpui-kit/syntect`。

---

## 3. 支柱三：6 大语言深度重型控件封装（`foundation/norel-ui`）

> 所有封装严格遵守：**零 `PresetId` 分支**（全部由 `StyleSpec::{border_style, card_style, input_style, overlay_shadow, radius, use_serif_headings, specular_rim_alpha}` 驱动）、**零 `backend-gpui-*`**、**`<= 450` L/文件**、**`<= 100` L/函数**。

### 3.1 浮层家族：`overlays_style.rs`（NEW，`<= 280` L）+ `overlays.rs`（NEW，`<= 400` L）+ `root.rs`（`<= 260` L）

1. **`overlays_style.rs`（纯 Token 解析 + 18 组合单测）**：
   - `pub(crate) enum OverlayKind { Dialog, Sheet, Popover, Tooltip, Toast }`
   - `pub(crate) struct OverlayChromeVisual { bg: RgbaColor, fg: RgbaColor, border_width_px: f32, border_color: Hsla, radius_px: f32, shadows: Vec<BoxShadow>, specular_rim: Option<Hsla>, bottom_bevel: Option<Hsla>, is_bold_ink: bool, use_serif_title: bool }`
   - `resolve_overlay_chrome(style: &StyleSpec, backdrop: BackdropCapability, kind: OverlayKind) -> OverlayChromeVisual`：
     - **背景**：`BorderStyle::BoldInk` / `BeveledChassis` / `EditorialRule` / `Hairline`（不透明）/ `None` 一律使用实色 `a = 255`（`SurfaceLevel::High` 对 Popover/Tooltip/Toast，`SurfaceLevel::Default` 对 Sheet，`SurfaceLevel::High` 对 Dialog）；仅 `card_style == CardStyle::SpecularGlass && backdrop.is_translucent()` 使用 `surface_bg_for_backdrop(SurfaceLevel::High, true)`；
     - **边框**：`BoldInk => 2.0px outline`、`BeveledChassis => 1.0px outline` + 顶高光棱 + 底 2px 深唇、`Hairline | EditorialRule => 1.0px outline_variant`、`None => 0.0px`（`Tooltip` / `Toast` 保留 `1.0px outline_variant` 防融底）；
     - **圆角**：`BoldInk => 0.0px`；其余 `Dialog`/`Toast` 用 `radius.lg`，`Popover`/`Tooltip` 用 `radius.md`（`Sheet` 保持 `0.0px` 贴边）；
     - **阴影**：`overlay_shadow == HardOffset || border_style == BoldInk` 返回 `vec![hard_offset_box_shadow(3.0, border_color)]`；其余委托 `shadow_box_shadows(style.overlay_shadow, style.mode.is_dark())`。

2. **`overlays.rs`（针对 `#94` 全部上游 Gotcha 的精准适配）**：
   - **`apply_norel_dialog_chrome(dialog: Dialog, cx: &App) -> Dialog`**：在调用方闭包运行前自动施加 bg、text_color、border（`BoldInk` 用 `.border_2()`）、border_color、rounded(`radius.lg`)、font_family。文档如实注明 `#94` 事实：上游 `Dialog::render` (L961) 在 `refine_style` 后覆盖 `dialog_shadow(visibility)`，本封装留在 `gpui_base::Root` 内完整保留 `FocusTrap`、`Presence` 与滚动防穿透。
   - **`norel_dialog_title(title: impl Into<SharedString>, cx: &App) -> Div`**：使用 `active_heading_font(cx)`（Paper 衬线体，Swiss 粗几何体）、`subheading_px`、`on_surface`。
   - **`norel_dialog_footer(buttons: impl IntoIterator<Item = AnyElement>) -> Div`**：统一右对齐 `gap(8px)` 容器承载 `NorelButton`。
   - **`NorelDialog` 声明式构造器**：`NorelDialog::new(title)` -> `.subtitle(...)`、`.width(Pixels)`、`.close_button(bool)`、`.overlay_closable(bool)`、`.body(impl IntoElement)`、`.footer(impl IntoElement)`、`.open(window, cx)`。
   - **`apply_norel_sheet_chrome(sheet: Sheet, placement: Placement, cx: &App) -> Sheet`**：施加 bg、text_color、border_color、`.shadow(chrome.shadows)`（`#94` 已核验 `Sheet::refine_style` 位于 `shadow_xl()` 之后，自定义阴影真实生效！）。
   - **`norel_sheet_leading_edge(placement: Placement, cx: &App) -> Option<AnyElement>`（解决 `#94` Sheet 1px 覆写 Gotcha！）**：上游 `Sheet` 在 `refine_style` 后强制覆盖 `.border_*_1()`，当 `style.border_style == BorderStyle::BoldInk` 时本辅助函数在贴近内容侧的前导边注入 `2px` 实墨内边条（Right Sheet 贴左、Left Sheet 贴右、Top 贴底、Bottom 贴顶），确保 Swiss `2px` 视觉身份永不被冲淡！
   - **`NorelSheet` 声明式构造器**：`NorelSheet::new(title)` -> `.placement(Placement)`、`.size(Pixels)`、`.resizable(bool)`、`.body(impl IntoElement)`、`.footer(impl IntoElement)`、`.open(window, cx)`（自动挂载 `norel_dialog_title` 与 `norel_sheet_leading_edge`）。
   - **`apply_norel_toast_chrome(note: Notification, cx: &App) -> Notification`**：施加 6 语言 bg、border(`1px`/`2px`)、border_color、rounded(`radius.lg`)、text_color（文档注明 `#94` `toast_shadow` 后置行为）。
   - **`NorelPopover`**（`#[derive(IntoElement)]`, `impl Styled`）：
     - 包装 `Popover::new(id).appearance(false).arrow(false)`（**零 `paint_path`!**）；
     - 内置私有 `PopoverTriggerBox(AnyElement)` 实现 `gpui_kit::component::Selectable + IntoElement`，让 `.trigger(impl IntoElement)` **原生接受 `NorelButton` 或任意 GPUI 元素**（彻底解耦上游 `Selectable` 约束！）；
     - 完整呈现 6 大语言浮动表面（含真实 Swiss `0px`/`2px`/`3px HardOffset`、Tactile 顶高光+2px底唇、Atmosphere 磨砂玻璃+1px高光棱、Paper 暖纸边框、Tonal 柔影圆角、Precision 1px 细线）。
     - API：`NorelPopover::new(id)`、`.trigger(impl IntoElement)`、`.anchor(Anchor)`、`.offset(Pixels)`、`.overlay_closable(bool)`、`.scope(NorelScope)`、`.content(impl Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static)`。
   - **`NorelTooltip`**：
     - 包装上游 `Tooltip::new(...)` / `Tooltip::element(...)` 并通过 `.refine_style()` 施加全部 6 语言表面、边框（Swiss `2px`）、阴影（含 `HardOffset` / `shadow_none`）、圆角与字体；
     - API：`NorelTooltip::new(impl Into<SharedString>)`、`NorelTooltip::element(builder)`、`.action(&dyn Action, Option<&str>)`、`.scope(NorelScope)`、`.build(window, cx) -> AnyView`。

3. **`root.rs` 无破坏升级**：
   - `NorelRoot::open_dialog` 自动先应用 `apply_norel_dialog_chrome(dialog, cx)` 再调用 `build(dialog, window, cx)`；
   - `NorelRoot::open_sheet` 自动先应用 `apply_norel_sheet_chrome(sheet, placement, cx)` 再调用 `build(sheet, window, cx)`；
   - `NorelRoot::push_toast` 自动应用 `apply_norel_toast_chrome(note, cx)`；
   - 新增便捷方法：`NorelRoot::open_norel_dialog(dialog: NorelDialog, window, cx)` 与 `NorelRoot::open_norel_sheet(sheet: NorelSheet, window, cx)`。

### 3.2 菜单与选择器：`menu.rs`（NEW，`<= 380` L）+ `picker_style.rs`（NEW，`<= 200` L）+ `picker.rs`（NEW，`<= 380` L）

1. **`menu.rs` — `NorelDropdownMenu` & `NorelMenuItem`**：
   - 构建于 `NorelPopover`（`Popover::new(id).appearance(false).arrow(false)`）之上，**绕过 `#94` 上游 `PopupMenu` 无 `Styled` 钩子与 `DropdownMenu` 仅绑 `Button` 的双重限制**；
   - 支持挂载至任意触发器（含全部 6 风格 `NorelButton`），下拉面板 100% 呈现 6 大语言 Chrome（Swiss 0px/2px/HardOffset、Tactile 倒角机箱、Atmosphere 磨砂玻璃、Paper 编辑卡）；
   - `NorelMenuItem`：
     - `NorelMenuItem::action(label)` -> `.icon(IconName)`、`.shortcut(impl Into<SharedString>)`（内嵌 `NorelKbd::label(...).compact(true)`）、`.checked(bool)`、`.danger(bool)`、`.disabled(bool)`、`.on_click(impl Fn(&mut Window, &mut App) + 'static)`；
     - `NorelMenuItem::separator()`；
     - `NorelMenuItem::section(label)`；
   - 点击任意可用菜单项时自动调用 `popover_entity.update(cx, |s, cx| s.dismiss(window, cx))` 关闭弹窗并恢复焦点，随后执行回调；
   - `NorelDropdownMenu`：`new(id)`、`.trigger(impl IntoElement)`、`.anchor(Anchor)`、`.min_width(Pixels)`（默认 `196px`）、`.item(NorelMenuItem)`、`.items(IntoIterator)`、`.scope(NorelScope)`，`impl Styled`。

2. **`picker_style.rs` + `picker.rs` — `NorelSelect<D>` & `NorelCombobox<D>`**：
   - **解决 `#94` 触发器聚焦边框覆盖 Gotcha**：内部对上游 `Select::new(&state)` / `Combobox::new(&state)` 统一施加 `.appearance(false).border_0().focus_ring(false)`，外层直接复用 `crate::input_frame_style::resolve_input_frame_visual(...)`（共享 6 套 `InputStyle`：`CrispBox` / `FilledPill` / `UnderlineRule` / `GlassField` / `RecessedWell` / `BoldGridBox`），同时 100% 保留上游键盘导航、实时搜索、多选与虚拟化下拉！
   - `picker_style.rs` 抽离共享帧渲染辅助 `render_picker_frame(visual, disabled, style, inner)`（供 `NorelSelect` 与 `NorelCombobox` 共用，零重复且带纯单测）；
   - 精确泛型约束：`D: SearchableListDelegate + 'static, <D::Item as SearchableListItem>::Value: PartialEq + Clone`；
   - **`NorelSelect<D>`**：`new(&Entity<SelectState<D>>)`、`.size(Size)` / `.xsmall` / `.small` / `.medium` / `.large`、`.placeholder(...)`、`.search_placeholder(...)`、`.title_prefix(...)`、`.cleanable(bool)`、`.highlight_matches(bool)`、`.disabled(bool)`、`.menu_width(Length)`、`.menu_max_h(Length)`、`.input_style(InputStyle)`、`.scope(NorelScope)`，`impl Sizable + impl Styled`；
   - **`NorelCombobox<D>`**：`new(&Entity<ComboboxState<D>>)`、`.size(Size)` / `.xsmall` / `.small` / `.medium` / `.large`、`.placeholder(...)`、`.search_placeholder(...)`、`.cleanable(bool)`、`.highlight_matches(bool)`、`.disabled(bool)`、`.menu_width(Length)`、`.menu_max_h(Length)`、`.input_style(InputStyle)`、`.scope(NorelScope)`，`impl Sizable + impl Styled`。

### 3.3 数据表、层级树与图表卡片：`data_views.rs`（NEW，`<= 360` L）+ `chart_card.rs`（NEW，`<= 340` L）

1. **`data_views.rs` — `NorelTableFrame` & `NorelTreeFrame`**：
   - **`NorelTableFrame`**：
     - `NorelTableFrame::from_data_table<D: TableDelegate>(table: DataTable<D>) -> Self`（内部强制 `.bordered(false)`，零外部双边框与零 `FastRoundedClip`！）；
     - `NorelTableFrame::new(content: impl IntoElement) -> Self`（安全托管无状态 `Table` 或自定义虚拟列表，绝不向内层 `Table` 传递 `.rounded(...)`，外层 `NorelSurface::new(SurfaceLevel::Default).card()` 与内层非圆角 `.overflow_hidden()` 严格分离）；
     - 链式槽位：`.title(...)`（`scoped_heading_font`）、`.subtitle(...)`、`.count_badge(...)`（`NorelBadge::small()`）、`.header_action(impl IntoElement)`、`.toolbar(impl IntoElement)`、`.footer(NorelStatusBar)`、`.footer_element(impl IntoElement)`、`.body_height(Pixels)`（默认 `280px`）、`.scope(NorelScope)`，`impl Styled`。
   - **`NorelTreeFrame`**：
     - `NorelTreeFrame::new(tree: Tree) -> Self` / `NorelTreeFrame::from_element(el: impl IntoElement) -> Self`；
     - 链式槽位：`.title(...)`、`.subtitle(...)`、`.count_badge(...)`、`.toolbar(impl IntoElement)`、`.footer(impl IntoElement)`、`.body_height(Pixels)`（默认 `240px`）、`.scope(NorelScope)`，`impl Styled`；内缩容器安全无常驻 `FastRoundedClip`。

2. **`chart_card.rs` — `NorelChartCard` & `NorelChartLegendItem`**：
   - `NorelChartLegendItem`：`series(index: usize, label)`、`custom(color: Hsla, label)`、`.value(impl Into<SharedString>)`；
   - `NorelChartCard::new(title: impl Into<SharedString>, chart: impl IntoElement)`：
     - `.subtitle(...)`、`.metric(impl Into<SharedString>)`、`.delta(impl Into<SharedString>, NorelBadgeVariant)`、`.legend(impl IntoIterator<Item = NorelChartLegendItem>)`、`.caption(...)`、`.header_action(impl IntoElement)`、`.chart_height(Pixels)`（默认 `200px`，匹配上游 `PlotElement` `Size::full()` 布局契约）、`.scope(NorelScope)`，`impl Styled`；
     - 内部以 `NorelSurface::new(SurfaceLevel::Default).card()` 包裹，标题采用 `scoped_heading_font`，图例色块自动从 `active_data_palette_for_scope(scope, cx)` 取色。

### 3.4 `foundation/norel-ui/src/lib.rs` 新增顶层导出清单
- `pub mod app; pub mod chart_card; pub mod data_views; pub mod menu; pub mod overlays; mod overlays_style; pub mod picker; mod picker_style; pub mod scope;`
- 导出：`NorelApp`、`NorelScopeBox`、`resolve_scoped_preset`、`scoped_surface_bg`、`scoped_heading_font`、`NorelDataPalette`、`NorelChartPalette`、`active_data_palette`、`active_chart_palette`、`active_data_palette_for_scope`、`NorelDialog`、`NorelSheet`、`NorelPopover`、`NorelTooltip`、`apply_norel_dialog_chrome`、`apply_norel_sheet_chrome`、`apply_norel_toast_chrome`、`norel_dialog_title`、`norel_dialog_footer`、`norel_sheet_leading_edge`、`NorelDropdownMenu`、`NorelMenuItem`、`NorelSelect`、`NorelCombobox`、`NorelTableFrame`、`NorelTreeFrame`、`NorelChartCard`、`NorelChartLegendItem`。

---

## 4. 支柱四：`NorelApp` 零样板启动器与 3 个独立可运行示例（`foundation/norel-ui`）

### 4.1 `foundation/norel-ui/src/app.rs`（NEW，`<= 240` L）& `foundation/norel-ui/build.rs`（NEW，`<= 48` L）
- **`NorelApp` API**：
  ```rust
  pub struct NorelApp { /* title, config, custom_preset, window_size, min_size, command_registry, quit_when_last_window_closed */ }
  impl NorelApp {
      #[must_use] pub fn new(title: impl Into<SharedString>) -> Self;
      #[must_use] pub fn preset(mut self, preset: PresetId) -> Self;
      #[must_use] pub fn custom_preset(mut self, preset: DesignPreset) -> Self;
      #[must_use] pub fn config(mut self, config: DesignConfig) -> Self;
      #[must_use] pub fn theme_mode(mut self, mode: ThemeMode) -> Self;
      #[must_use] pub fn seed(mut self, seed: SeedColor) -> Self;
      #[must_use] pub fn density(mut self, density: Density) -> Self;
      #[must_use] pub fn backdrop(mut self, backdrop: BackdropCapability) -> Self;
      #[must_use] pub fn window_size(mut self, width: Pixels, height: Pixels) -> Self;
      #[must_use] pub fn min_size(mut self, width: Pixels, height: Pixels) -> Self;
      #[must_use] pub fn keymap(mut self, registry: CommandRegistry) -> Self;
      #[must_use] pub fn quit_when_last_window_closed(mut self, quit: bool) -> Self;
      pub fn run<V, F>(self, build_root: F)
      where
          V: Render + 'static,
          F: FnOnce(&mut Window, &mut Context<V>) -> V + 'static;
  }
  ```
- **内置标准启动流程**：`detect_host_capabilities()` → `gpui_kit::application().with_assets(Assets)` → `init_norel_ui`（若有 `custom_preset` 则立即 `apply_design_preset`）→ `bind_standard_norel_keys` → `on_window_closed` 退出守卫 → `frameless_window_options`（叠加 `min_size`）→ `NorelRoot::wrap` → `window.defer` 运行期 Backdrop 极性同步 → `cx.activate(true)`；错误走 `eprintln!` + `cx.quit()`，零 `unwrap`/`expect`。
- **`foundation/norel-ui/build.rs`**：遵循 [BACKEND_QUIRKS.md §5](../BACKEND_QUIRKS.md)，仅在 `windows && msvc && backend-gpui-fast && !backend-gpui-pre` 下通过 **`cargo:rustc-link-arg-examples=/MANIFEST:EMBED`** + `/MANIFESTINPUT:...` 为示例可执行文件嵌入 ComCtl32 v6 清单，确保 `cargo run -p norel-ui --example <name>` 在 Win11 MSVC 默认后端直接启动且绝不干扰下游库或 Studio 链接。

### 4.2 3 个独立示例（`foundation/norel-ui/examples/`，均零 `unsafe` / 零 `unwrap` / 零 `expect` / 双后端可编译）
1. **`hello_norel.rs`（`~90–140` L）**：使用 `NorelApp::new("Hello Norel")` 极简启动，展示 6 大语言实时切换、`NorelTitlebar`、`NorelSurface`、`NorelButton`、`NorelSwitch`、`NorelTabs` 与 `NorelCommandPalette`（`Ctrl/Cmd+K`）。
2. **`custom_brand_theme.rs`（`~140–200` L）**：完全通过 `DesignPresetBuilder` 组合全新第 7 套自定义风格（`"Studio Amber"`，自定义 `#C67A1E` 种子 + `BeveledChassis` 卡片 + `HardOffsetBlock` 按钮 + `typography_serif(true)` + 实时 `ContrastReport` 徽章），并在单窗内用 `NorelScopeBox::from_preset(...)` 左右并排渲染 **Tactile Dark 硬件面板** 与 **Paper Light 编辑区**。
3. **`data_and_overlays.rs`（`~190–260` L）**：完整演示 `NorelDialog`、`NorelSheet`、`NorelPopover`、`NorelTooltip`、`NorelDropdownMenu`、`NorelSelect`、`NorelTableFrame`（真实上游 `DataTable`）、`NorelTreeFrame`（真实上游 `Tree`）与 `NorelChartCard`（真实上游 `AreaChart` + `BarChart`，1 行接入 `active_chart_palette(cx)`，`.appear(false)` 零静止 CPU），全部随 6 套语言无缝变形。

---

## 5. 支柱五：Studio 深度集成、CLI 锚点与验收矩阵（`apps/norel-studio` + `tools/`）

### 5.1 Studio 升级清单与跨模块共享签名冻结
1. **Overlays 升级**：
   - `apps/norel-studio/src/overlays.rs`（`<= 190` L）：`open_studio_dialog` 改用 `norel_dialog_title`、`norel_dialog_footer` 与 `NorelButton`（Outline `Cancel` + Primary `Confirm`）及 `NorelRoot::push_toast`；`open_studio_sheet` 改用 `NorelSheet`（自动注入 `norel_sheet_leading_edge` 与 6 语言阴影）+ `NorelSurface` 通道项 + `NorelButton` footer。
   - `apps/norel-studio/src/pages/components/overlays.rs`（`<= 380` L）：全部 Dialog / Sheet / Toast 触发按钮升级为 `NorelButton`；裸 `Popover` 升级为 `NorelPopover`；新增 6 语言 `NorelDropdownMenu`（带快捷键 `NorelKbd`、勾选态、分隔线、Danger 项）与 `NorelTooltip` 演示触发器。
   - **CLI 锚点核验**：`apps/norel-studio/src/cli.rs` 与 `studio_shell/mod.rs` 已有 `--open-dialog`、`--open-sheet`、`--open-palette` 三个启动锚点，自动展示升级后的 6 语言弹窗/抽屉，用于 Win11 真机截图验收。
2. **Lists、Data Views & Charts 升级**：
   - 新增 **`apps/norel-studio/src/pages/components/lists_superset.rs`**（`<= 380` L），冻结供 `pages/mod.rs` 调用的公开构造接口：
     ```rust
     pub struct StudioDataTableDelegate { /* rows + columns */ }
     pub fn build_studio_data_table(window: &mut Window, cx: &mut App) -> Entity<TableState<StudioDataTableDelegate>>;
     pub fn build_studio_arch_tree(cx: &mut App) -> Entity<TreeState>;
     pub fn build_studio_tag_combobox(window: &mut Window, cx: &mut App) -> Entity<ComboboxState<SearchableVec<SharedString>>>;
     pub(super) fn render_superset_data_and_tree_section(
         preset: &DesignPreset,
         entities: &ListsEntities,
         mono_font: &SharedString,
     ) -> Div;
     ```
     包含：`NorelCombobox`（多选标签）+ `NorelTableFrame::from_data_table(DataTable::new(&entities.data_table).bordered(false).stripe(true))` + `NorelTreeFrame::new(Tree::new(&entities.arch_tree, ...))`（展示 `norel-design` / `norel-ui` / `norel-studio` 架构树）。
   - 新增 **`apps/norel-studio/src/pages/components/lists_charts.rs`**（`<= 320` L）：
     - `pub(super) fn render_charts_section(preset: &DesignPreset) -> Div`
     - 渲染 2–3 张 `NorelChartCard`：真实上游 `AreaChart`（Frame Render Telemetry）+ `BarChart`（6-Preset Contrast Headroom）+ `CandlestickChart`（Bullish/Bearish HCT 预览），均通过 `active_chart_palette(cx)` 1 行配色且 `.appear(false)` 保证 0.00% 静止 CPU。
   - **`apps/norel-studio/src/pages/components/lists.rs`**（`<= 420` L）：工具栏全面升级为 `NorelSelect`、`NorelInputFrame`、`NorelDropdownMenu`（挂在 `NorelButton` 上）、`NorelSwitch`、`NorelTooltip`，并挂载 `render_superset_data_and_tree_section` 与 `render_charts_section`。
   - **`apps/norel-studio/src/pages/mod.rs`**（`<= 240` L）：`ListsEntities` 追加惰性初始化的 `tag_combobox`、`data_table`、`arch_tree`。
3. **Materials 定制混合器与嵌套 `NorelScope` 升级**：
   - 新增 **`apps/norel-studio/src/pages/mixer_state.rs`**（`<= 170` L）：`CustomMixerState`（`base_preset`, `card_style`, `button_style`, `interaction_signature`, `serif_headings`, `mode`, `active_custom_applied`, `nested_tactile_switch`, `nested_paper_switch`, `build_preset(caps) -> DesignPreset`）。
   - **`apps/norel-studio/src/pages/demo_state.rs`**（`<= 370` L）：持有一个 `pub mixer: CustomMixerState` 字段（不膨胀行控）。
   - **`apps/norel-studio/src/pages/mod.rs`** 新增 `DemoAction` 变体：`SetMixerBasePreset(PresetId)`、`SetMixerCardStyle(CardStyle)`、`SetMixerButtonStyle(ButtonStyle)`、`SetMixerSignature(InteractionSignature)`、`ToggleMixerSerif(bool)`、`SetMixerMode(ThemeMode)`、`ApplyCustomMixerTheme`、`ResetCustomMixerTheme`、`ToggleNestedTactileSwitch(bool)`、`ToggleNestedPaperSwitch(bool)`。
   - 新增 **`apps/norel-studio/src/pages/foundations/materials_mixer.rs`**（`<= 380` L）：
     1. **Live Custom Theme Mixer**（`DesignPresetBuilder` 实时混搭 + `ContrastReport` 评分徽章 + `NorelScopeBox` 预览 + `"Apply Custom Theme"` / `"Reset"` 按钮）；
     2. **Nested `NorelScope` Split Demo**（单窗左右分栏：左侧 `NorelScopeBox::from_preset(&DesignPreset::tactile(ThemeMode::Dark))`，右侧 `NorelScopeBox::from_preset(&DesignPreset::paper(ThemeMode::Light))`，内含可交互 `NorelSwitch` / `NorelButton` / `NorelBadge`）；
     3. **HCT Data Palette & Named Palette Swatch Strip**（展示 8 序列 `C1..C8` 与对比度数值、`bullish`/`bearish`/`grid` 及 6 组命名色对）。
   - **`apps/norel-studio/src/pages/foundations/materials.rs`**（`<= 260` L）：6 预设对比卡改用 `NorelScope::from_preset(&preview)` + `NorelSurface::new(SurfaceLevel::Default).card().scope(scope)`（清除手写 `resolve_preview_card_frame`），并挂载 `materials_mixer` 全部 3 个区块；函数签名更新为传入 `&StudioDemoState`。
   - **`apps/norel-studio/src/studio_shell/actions_slice3.rs`**（NEW，`<= 130` L）+ `actions.rs`（`<= 442` L）+ `stage.rs`（`<= 430` L）：将 Slice 3 Mixer 与 Nested Scope 动作处理拆入 `actions_slice3.rs`，严守 `<= 450` L。
4. **`tools/check_workspace.ps1` 门禁扩展**：
   - 新增显式检查项 `check norel-ui --examples [backend-gpui-fast]` 与 `check norel-ui --examples [backend-gpui-pre]`（校验 `foundation/norel-ui/examples/*.rs` 数量 `>= 3` 并双后端编译），杜绝示例腐化。

---

## 6. 并行 Worker 文件所有权划分表（Wave 1 & Wave 2，零重叠）

| Wave / 阶段 | Worker | 独占可修改/新建文件（严禁越界） | 依赖前提 |
| --- | --- | --- | --- |
| **Wave 1 · Stage 1.1** | `design-s3` | `foundation/norel-design/src/**`（新建 `spec/data_palette.rs`, `spec/scope.rs`, `preset/builder.rs`, `preset/contrast.rs`, `preset/tests_slice3.rs`；修改 `spec/{differentiation,style,behavior,mod}.rs`, `preset/{mod,precision,tonal,paper,atmosphere,tactile,swiss}.rs`, `lib.rs`） | 本冻结契约 |
| **Wave 1 · Stage 1.2**（3 人并行，0 重叠） | `ui-theme-scope-s3` | `foundation/norel-ui/src/{theme_colors.rs, theme_bridge.rs, scope.rs (NEW), upstream.rs, surface.rs, surface_style.rs, button.rs, input_frame.rs, switch.rs, nav_rail.rs, tabs.rs, segmented.rs, badge.rs, callout.rs, lib.rs}`（**独占 `lib.rs`**，在另外两名 UI worker 落盘后统一合入模块注册与重导出） | `design-s3` `[done]` |
| **Wave 1 · Stage 1.2** | `ui-overlays-menu-s3` | `foundation/norel-ui/src/{overlays_style.rs (NEW), overlays.rs (NEW), root.rs, menu.rs (NEW), picker_style.rs (NEW), picker.rs (NEW)}` | `design-s3` `[done]` |
| **Wave 1 · Stage 1.2** | `ui-data-app-s3` | `foundation/norel-ui/src/{data_views.rs (NEW), chart_card.rs (NEW), app.rs (NEW)}`, `foundation/norel-ui/build.rs (NEW)` | `design-s3` `[done]` |
| **Wave 2**（3 人并行，0 重叠） | `examples-tools-s3` | `foundation/norel-ui/examples/{hello_norel.rs, custom_brand_theme.rs, data_and_overlays.rs}` (NEW), `tools/check_workspace.ps1` | Wave 1 全绿 |
| **Wave 2** | `studio-overlays-lists-s3` | `apps/norel-studio/src/overlays.rs`, `apps/norel-studio/src/pages/components/{mod.rs, overlays.rs, lists.rs, lists_superset.rs (NEW), lists_charts.rs (NEW)}` | Wave 1 全绿 |
| **Wave 2** | `studio-materials-shell-s3` | `apps/norel-studio/src/pages/{mod.rs, demo_state.rs, mixer_state.rs (NEW)}`, `apps/norel-studio/src/pages/foundations/{mod.rs, materials.rs, materials_mixer.rs (NEW)}`, `apps/norel-studio/src/studio_shell/{actions.rs, actions_slice3.rs (NEW), stage.rs}` | Wave 1 全绿 |

---

## 7. `verifier-s3` 最终验收矩阵（全部 PASS 方可结项）

1. **构建、测试与双后端门禁**：
   - `pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend` 全项 PASS（含 `fmt`、`clippy -D warnings`、`cargo test --workspace`、`zero-syntect`、`zero-agpl-gpl`、`patch-policy`、双后端 `norel-ui` / `norel-studio` 与显式双后端 `norel-ui --examples`、零 UI 隔离与跨目标检查）；
   - `cargo test -p norel-ui --no-default-features --features backend-gpui-pre` 全绿；
   - `Cargo.lock` 与双后端 `cargo tree` 中 `0` `syntect`。
2. **静态红线硬审计**：
   - `0` `unsafe`（含 `examples/` 与 `build.rs`）；`0` 非测试 `.unwrap()` / `.expect()`；
   - `foundation/norel-ui/src/` 非测试代码中 `0` 处 `PresetId::*`；除 `backend.rs`/`lib.rs` 外 `0` 处 `#[cfg(feature = "backend-gpui-*")]`；
   - 全仓所有 `.rs` 文件 `<= 450` 行、单函数 `<= 100` 行；`foundation/norel-ui/src/` 非测试代码 `0` 处 `window.paint_path`；
   - `ThemeColor` 140/140 穷举哨兵单测通过；`DataPalette` + `NamedPalette` + `DesignPresetBuilder` + `ContrastReport` + `NorelScope` 全部单测通过。
3. **运行期性能与稳定性**：
   - Win11 Release 实测 `Lists & Data Views`（含真实 `DataTable` + `Tree` + `AreaChart` + `BarChart` 同屏可见）静止态稳定 **`0.00%` CPU**；
   - `pwsh -NoLogo -NoProfile -File tools/stress_phase2.ps1` 全部 PASS，0 崩溃、0 孤儿进程；
   - 至少 1 个独立示例（如 `cargo run -p norel-ui --example custom_brand_theme`）在 Win11 MSVC 默认 `backend-gpui-fast` 下验证可正常启动运行无 `0xC0000139`。
4. **Win11 真机视觉截图审计（`1200×760` + `720×520` 窄窗复检，0px 裁剪）**：
   - **Open Dialog**（`--page overlays --open-dialog`）：至少覆盖 `Swiss`（2px 墨框 + 0px 角 + `NorelButton` 页脚）、`Tactile`（阳极倒角 + 键帽页脚）、`Paper`（衬线标题 + 暖纸）、`Atmosphere`（磨砂玻璃）；
   - **Open Sheet**（`--page overlays --open-sheet`）：至少覆盖 `Swiss`（核验前导 `2px` 实墨边条清晰可见 + 无模糊硬影）与 `Tactile` / `Precision`；
   - **Lists & Data Views**（`--page lists`）：覆盖 `Swiss`、`Tactile`、`Atmosphere`、`Precision`（核验 `NorelSelect`、`NorelCombobox`、`NorelDropdownMenu`、`NorelTableFrame` 真实 `DataTable`、`NorelTreeFrame` 真实 `Tree` 及 `NorelChartCard` 真实 `AreaChart` + `BarChart` HCT 配色）；
   - **Styles & Materials**（`--page materials`）：覆盖 `Paper`、`Tactile`、`Swiss`（核验 Live Custom Theme Mixer + `ContrastReport` 徽章、单窗 Dark Tactile + Light Paper 嵌套 `NorelScope` 分栏、及 HCT Data/Named Palette 色板条）。
