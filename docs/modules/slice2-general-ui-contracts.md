# Slice 2 核心接口冻结契约：引擎无关解耦、双大胆新风格（6 大语言）与完整通用组件库（Single Source of Truth）

> **状态**：已冻结（2026-12-07，Wave 1 架构定稿）  
> **适用范围**：`foundation/norel-design/**`、`foundation/norel-ui/**`、`apps/norel-studio/**`、`docs/BACKEND_QUIRKS.md`  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1+ §5 引擎隔离强化）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/modules/slice1-contracts.md](slice1-contracts.md)、[docs/modules/slice1b-differentiation-contracts.md](slice1b-differentiation-contracts.md)  
> **核心定位**：继续打磨**纯粹通用的基础 UI 组件库**（`norel-design` + `norel-ui` + Studio 演示场），不开发独立业务应用；彻底解除对当前 GPUI 后端怪癖的过度耦合，新增 `Tactile` 与 `Swiss` 两套截然不同的设计语言（共 6 大语言），补齐完整通用组件词汇表，并将 5 大 Patterns 升级为调用方数据驱动 API。

---

## 0. Slice 2 全局工程红线与解耦铁律（不可突破）

1. **安全、体积与编译门禁**：
   - 全工作区强制 `#![forbid(unsafe_code)]`；`foundation/norel-design` 严禁引入任何 GPUI / OS 图形依赖（保持 Win / macOS / Linux / Android 纯 Rust 编译常绿）；
   - 非测试代码零 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；`cargo clippy --workspace --all-targets -- -D warnings` 0 警告；
   - **单文件严格 `<= 450` 行、单函数严格 `<= 100` 行**（本契约已预先规划全部子模块拆分，禁止事后豁免）；
   - 双后端 `backend-gpui-fast`（默认）与 `backend-gpui-pre` 同时编译、单测、clippy 全绿；`0` `syntect`、`0` AGPL/GPL 依赖。
2. **引擎无关解耦硬审计项（Wave 3 必检）**：
   - **单一后端适配点**：`foundation/norel-ui/src/` 中除 `backend.rs`（以及 `lib.rs` 顶部的互斥 feature `compile_error!` 与特性单测）外，**所有文件 `0` 处 `#[cfg(feature = "backend-gpui-*")]`**；`backdrop.rs`、`feedback_layers.rs`、`feedback_geom.rs` 统一通过 `crate::backend::*` 查询语义能力；
   - **零 `PresetId` 控件分支**：`foundation/norel-ui/src/` 非测试代码中 **`0` 处引用或匹配 `PresetId::*`**；所有组件与 Patterns 100% 由 `StyleSpec` / `FeedbackSpec` / `MotionSpec` / `InteractionPolicy` / `NorelScope` 驱动，保障第三方自定义主题开箱即用；
   - **库层零引擎怪癖示例文案**：`foundation/norel-ui/src/patterns/` 中 **`0` 处** `"FastRoundedClip"`、`"TabBar::underline()"`、`"gpui-render"`、`"gpui-fast"`、`"gpui-pre"` 等引擎内部演示文案；
   - **恢复完整通用 UI 词汇表**：通过引擎安全的零缓存原语对外提供 `NorelProgress`（线性 + 环形 + 可选不确定态）、`NorelDivider`（实线 + 虚线 + 标签）、`NorelTabs`（Underline / Pill / Segmented / Editorial）、`NorelSegmentedControl` 等完整组件。
3. **渲染、低功耗与尺寸底线**：
   - **零 `window.paint_path`**：环形进度条、虚线分隔线、水波纹与聚光灯全部使用零缓存 GPU SDF `window.paint_quad` 或轻量布局节点；
   - **零常驻 `FastRoundedClip`**：静态容器与新组件严禁在同一节点链式 `.rounded(>0)` + `.overflow_hidden()` / `.truncate()`；仅 `backend::wrap_transient_rounded_clip` 在活跃点击水波纹期间按需挂载；
   - **严格 `0.00%` 静止 CPU**：`PhysicalDetent` 与 `HardOffsetPress` 完全事件驱动、零动画帧；`NorelProgress::indeterminate(true)` 默认关闭（确定态），显式开启时严格受 `window.is_window_active() && !cx.reduce_motion()` 门控，失焦或减弱动效立即停帧；
   - **动态文案零硬编码像素宽**：`NorelStepper`、标题栏紧凑预设切换、动态徽章/按钮一律使用 `NorelStableSlot` 或弹性槽；
   - **响应式底线**：`1200×760` 与 `720×520` 最小窗下全部 6 预设 × 14 页与弹窗 `0px` 裁剪；`0` 孤儿进程。

---

## 1. 契约一：`foundation/norel-design` 6 大语言扩展（纯 Rust、零 UI 依赖）

### 1.1 六大设计语言结构级差异冻结总表

| 维度 | `Precision` | `Tonal` | `Paper` | `Atmosphere` | **`Tactile`（NEW）** | **`Swiss`（NEW）** |
| --- | --- | --- | --- | --- | --- | --- |
| **灵感与美学** | 硬核 IDE / 专业工具 | Material You 动态色 | 编辑部暖纸碳墨 | Win11 Mica 悬浮毛玻璃 | **Dieter Rams / Braun / TE 阳极氧化硬件** | **国际主义瑞士网格 / 大胆新野兽派** |
| **默认 Mode / Seed / Density** | `Dark` / `Cobalt` / `Compact` | `Dark` / `Indigo` / `Standard` | `Light` / `Terracotta` / `Comfortable` | `Dark` / `Sage` / `Standard` | **`Light` / `Signal` (`#E85D04`) / `Standard`** | **`Light` / `Rose` / `Standard`** |
| **`ShellLayoutKind`** | `DockedGrid` | `TonalBlocks` | `EditorialCanvas` | `FloatingIsland` | **`HardwareChassis`**（`6px` 机箱接缝 + `1px` 倒角面板框） | **`SwissGrid`**（`0px` 缝 + `2px` 实墨结构分割线） |
| **`NavStyle`** | `ExpandedSidebar` | `TonalNavRail` | `EditorialNav` | `FloatingGlassRail` | **`HardwareRail`**（`208/54px` 仪器面板轨 + 凹槽选中井 + `6px` 信号 LED 点） | **`GridIndex`**（`216/56px` `2px` 墨线索引 + 等宽 `01/02` 序号 + 反白实心块） |
| **`CardStyle`** | `HairlineBox` | `BorderlessTonal` | `EditorialRule` | `SpecularGlass` | **`BeveledChassis`**（`8px` 哑光模块板 + `1px` 顶部铝高光棱 + `2px` 底缘倒角） | **`HardOffsetCard`**（`0px` 锐角 + `2px` 实墨边框 + `3px,3px` 零模糊硬投影） |
| **`ButtonStyle`** | `SharpOutlined` | `TonalPill` | `InkStamp` | `FrostedGlass` | **`RaisedKeycap`**（`6px` 凸起键帽 + `1px` 顶高光 + `2px` 深色底唇，按下沉入底唇） | **`HardOffsetBlock`**（`0px` `2px` 实框 + `3px` 硬影，按下整体移位 `(2,2)`、影缩至 `1px`） |
| **`InputStyle`** | `CrispBox` | `FilledPill` | `UnderlineRule` | `GlassField` | **`RecessedWell`**（`6px` 机加工凹槽 + `1px` 顶部内阴影 + 底部微反光） | **`BoldGridBox`**（`0px` `2px` 实墨方框 + 聚焦 `2px` 强调色硬偏移影） |
| **`SwitchStyle`** | `MechanicalCompact` | `MaterialElastic` | `EditorialInk` | `FrostedGlass` | **`HardwareRocker`**（`44×22px` 矩形翘板开关 + `20×16px` 倒角键帽 + `5px` 信号 LED） | **`BrutalistToggle`**（`42×22px` `0px` `2px` 实框 + `14×14px` 锐角方块滑块 + 硬影） |
| **`InteractionSignature`** | `MechanicalCrisp` | `ElasticRipple` | `InkCrossFade` | `SpecularSpotlight` | **`PhysicalDetent`**（事件驱动物理下压凹陷与瞬态机械锁止，0% 静止 CPU） | **`HardOffsetPress`**（事件驱动高对比边框/反色悬停 + 硬影按压位移，0% 静止 CPU） |
| **`card_shadow` / `overlay_shadow`** | `None` / `Medium` | `Subtle` / `Floating` | `None` / `Medium` | `Subtle` / `Floating` | **`Subtle` / `Medium`** | **`HardOffset` / `HardOffset`** |
| **Radii (`sm/md/lg/card/btn`)** | `2 / 4 / 6 / 6 / 4` | `8 / 12 / 18 / 20 / 999` | `2 / 4 / 6 / 2 / 4` | `6 / 10 / 14 / 14 / 10` | **`3 / 6 / 8 / 8 / 6` px** | **`0 / 0 / 2 / 0 / 0` px** |

### 1.2 枚举增量与向后兼容契约

1. **`spec/style.rs` — `ShadowElevation`**：
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
   #[serde(rename_all = "snake_case")]
   pub enum ShadowElevation {
       None,
       Subtle,
       Medium,
       Floating,
       /// Zero-blur crisp offset block shadow (`offset(3px, 3px), blur 0px`) for `Swiss` / neo-brutalism.
       HardOffset,
   }
   ```
   > `none` / `subtle` / `medium` / `floating` 在 `snake_case` 与 `lowercase` 下 JSON 字符串完全一致，旧配置 100% 兼容；`is_enabled()` 对 `HardOffset` 返回 `true`。

2. **`spec/differentiation.rs` — 6 大结构分化枚举统一扩展至 `[Self; 6]`**：
   - `ShellLayoutKind`: 追加 `HardwareChassis` (`"Hardware Chassis"`), `SwissGrid` (`"Swiss Grid"`)；`ALL: [Self; 6]`
   - `CardStyle`: 追加 `BeveledChassis` (`"Beveled Chassis"`), `HardOffsetCard` (`"Hard Offset Card"`)；`ALL: [Self; 6]`
   - `ButtonStyle`: 追加 `RaisedKeycap` (`"Raised Keycap"`), `HardOffsetBlock` (`"Hard Offset Block"`)；`ALL: [Self; 6]`
   - `InputStyle`: 追加 `RecessedWell` (`"Recessed Well"`), `BoldGridBox` (`"Bold Grid Box"`)；`ALL: [Self; 6]`
   - `SwitchStyle`: 追加 `HardwareRocker` (`"Hardware Rocker"`), `BrutalistToggle` (`"Brutalist Toggle"`)；`ALL: [Self; 6]`
   - `InteractionSignature`: 追加 `PhysicalDetent` (`"Physical Detent"`), `HardOffsetPress` (`"Hard Offset Press"`)；`ALL: [Self; 6]`

3. **`spec/behavior.rs` — `NavStyle` 扩展至 `[Self; 6]`**：
   - 追加 `HardwareRail` (`"Hardware Rail"`), `GridIndex` (`"Grid Index"`)；`ALL: [Self; 6]`；
   - `supports_collapse(self)` 对 `HardwareRail` 与 `GridIndex` 均返回 `true`（仅 `TonalNavRail` 返回 `false`）。

4. **`preset/mod.rs` — `PresetId`、`SeedColor` 与 `DesignConfig` / `DesignPreset`**：
   ```rust
   pub enum PresetId {
       #[default]
       Precision,
       Tonal,
       Paper,
       Atmosphere,
       /// Dieter Rams / Braun / Teenage Engineering anodized hardware language.
       Tactile,
       /// International Typographic Style / Swiss Grid / bold neo-brutalist language.
       Swiss,
   }

   impl PresetId {
       pub const ALL: [Self; 6] = [
           Self::Precision, Self::Tonal, Self::Paper, Self::Atmosphere, Self::Tactile, Self::Swiss,
       ];
       /// Cycles `Precision -> Tonal -> Paper -> Atmosphere -> Tactile -> Swiss -> Precision`.
       #[must_use]
       pub const fn cycle(self) -> Self;
       // label(): "Tactile" | "Swiss"
       // default_mode(): Paper | Tactile | Swiss => ThemeMode::Light; others => ThemeMode::Dark
       // default_seed(): Tactile => SeedColor::Signal; Swiss => SeedColor::Rose
       // default_density(): Tactile | Swiss => Density::Standard
       // default_backdrop(): Tactile | Swiss => BackdropCapability::Opaque
       // parse_str(): "tactile" => Some(Self::Tactile), "swiss" => Some(Self::Swiss)
   }

   pub enum SeedColor {
       Indigo,
       #[default]
       Cobalt,
       Sage,
       Terracotta,
       Rose,
       /// Industrial signal orange (`#E85D04`, Braun / Teenage Engineering accent).
       Signal,
       Custom(RgbaColor),
   }
   // SeedColor::BUILTIN: [Self; 6] = [Indigo, Cobalt, Sage, Terracotta, Rose, Signal]
   // Signal: color() = 0xE8_5D_04, label() = "Signal", slug() = "signal", parse_str("signal") = Some(Signal)
   ```
   - `DesignConfig`: 新增 `pub const fn tactile() -> Self`、`pub const fn swiss() -> Self`；更新 `to_rust_snippet()` 覆盖 `Tactile`、`Swiss`、`Signal`。
   - `DesignPreset`: 新增 `pub fn tactile(mode: ThemeMode) -> Self`、`pub fn swiss(mode: ThemeMode) -> Self`；`resolve()` 分发 `preset/tactile.rs` 与 `preset/swiss.rs`。

### 1.3 `preset/tactile.rs` 与 `preset/swiss.rs` 精确色盘与数值冻结（已验证 WCAG AAA/AA）

#### `Tactile` (`foundation/norel-design/src/preset/tactile.rs`)
- **HCT Accent**：`TonalPalette::from_hue_and_chroma(hue, chroma.clamp(36.0, 68.0))`，`secondary` chroma `14.0`，`tertiary` hue `+48°` chroma `26.0`。
- **Light（哑光阳极氧化暖铝）**：
  * `surfaces`: `surface #EAE8E3`, `lowest #DBD7D0`, `low #E2DFD9`, `container #F3F1EC`, `high #F9F8F4`, `highest #FFFFFF`
  * `on_surface #1B1C1E`（**13.93:1 AAA**），`on_surface_muted #52545A`（vs `surface` **6.18:1**, vs `low` **5.69:1 AA**）
  * `outline #8D8A82`, `outline_variant #C6C2B9`
  * `primary = accent.tone(42)`, `on_primary = #FFFFFF`, `primary_container = accent.tone(90)`, `on_primary_container = accent.tone(16)`
  * `secondary_container = secondary.tone(90)` / `tone(18)`；`tertiary_container = tertiary.tone(90)` / `tone(18)`
  * `danger #B82E22` / `#FFFFFF` (`#FCE8E6` / `#6B140C`)，`success #1E6F42` / `#FFFFFF` (`#E3F3EA` / `#0E4225`)，`warning #915609` / `#FFFFFF` (`#FAF0DC` / `#522F03`)
  * `inverse_surface #1C1D20` / `inverse_on_surface #F2F0EB`（**14.80:1 AAA**），`specular_rim_color #FFFFFF`, `specular_rim_alpha 0.72`
- **Dark（哑光阳极氧化深炭） & OLED（`#000000` 守恒）**：
  * Dark `surfaces`: `surface #1C1D20`, `lowest #141518`, `low #232529`, `container #2A2D32`, `high #33373D`, `highest #3E424A`
  * OLED `surfaces`: `surface #000000`, `lowest #000000`, `low #101114`, `container #181A1E`, `high #22252A`, `highest #2C3037`
  * `on_surface #F0EFEA`（**14.64:1 AAA**），`on_surface_muted #A6A8B0`（vs `surface` **7.10:1**, vs `low` **6.47:1 AA**）
  * `outline #5C606A`, `outline_variant #3D414A`
  * `primary = accent.tone(68)`, `on_primary = accent.tone(12)`, `primary_container = accent.tone(24)`, `on_primary_container = accent.tone(92)`
  * `danger #EF7D72` / `#2B0805` (`#451D1A` / `#FCD2CE`)，`success #5CC489` / `#072916` (`#163826` / `#C2EED6`)，`warning #E5AC48` / `#2B1A02` (`#3E2C10` / `#F7E1B5`)
  * `inverse_surface #ECEAE4` / `inverse_on_surface #18191C`（**14.61:1 AAA**），`specular_rim_color #FFFFFF`, `specular_rim_alpha 0.14`
- **Geometry & Motion**：
  * `radius`: `0 / 3 / 6 / 8 / 10 / card 8 / button 6 / pill 999`
  * `spacing`（Standard 默认）：`control_height 34`, `titlebar_height 38`, `sidebar_width 208`, `nav_rail_width 54`, `list_row_height 32`, `island_gap_px 6.0`（Compact: `30/34/198/52/28/4.0`；Comfortable: `38/42/220/58/36/8.0`）
  * `typography`（Standard）：`11.5 / 13.0 / 15.0 / 19.0 / mono 12.5`, `LH 1.48 / 1.24`
  * `motion`: `fast 90ms / normal 140ms / slow 210ms`, `spring_control (110ms, ζ=1.0)`, `spring_move (150ms, ζ=1.0)`
  * `feedback`: `hover 0.07 / pressed 0.14 / selected 0.14`, `signature: InteractionSignature::PhysicalDetent`, `ripple_enabled: false`, `elastic_switch_thumb: false`, `spotlight_alpha: 0.0`

#### `Swiss` (`foundation/norel-design/src/preset/swiss.rs`)
- **HCT Accent**：`TonalPalette::from_hue_and_chroma(hue, chroma.clamp(44.0, 72.0))`，`secondary` chroma `16.0`，`tertiary` hue `+120°` chroma `36.0`。
- **Light（纯白纸面 + 炭黑 2px 实线）**：
  * `surfaces`: `surface #FFFFFF`, `lowest #FFFFFF`, `low #F5F5F5`, `container #FFFFFF`, `high #EFEFEF`, `highest #E5E5E5`
  * `on_surface #0E0E10`（**19.28:1 AAA**），`on_surface_muted #4A4A52`（vs `surface` **8.78:1**, vs `low` **8.05:1 AA+**）
  * `outline #0E0E10`（全对比实墨！），`outline_variant #26262B`
  * `primary = accent.tone(40)`, `on_primary = #FFFFFF`, `primary_container = accent.tone(92)`, `on_primary_container = accent.tone(14)`
  * `danger #C41E1E` / `#FFFFFF` (`#FDE8E8` / `#660D0D`)，`success #136B3A` / `#FFFFFF` (`#E3F5EB` / `#093D20`)，`warning #8F5200` / `#FFFFFF` (`#FDF1DC` / `#4F2C00`)
  * `inverse_surface #0E0E10` / `inverse_on_surface #FFFFFF`（**19.28:1 AAA**），`specular_rim_alpha 0.0`
- **Dark（墨黑底 + 粉白 2px 实线） & OLED（`#000000` 守恒）**：
  * Dark `surfaces`: `surface #0E0E10`, `lowest #08080A`, `low #151518`, `container #19191D`, `high #222227`, `highest #2C2C33`
  * OLED `surfaces`: `surface #000000`, `lowest #000000`, `low #0D0D10`, `container #121216`, `high #1B1B21`, `highest #25252D`
  * `on_surface #F7F7F4`（**17.97:1 AAA**），`on_surface_muted #B2B2BC`（vs `surface` **9.17:1**, vs `low` **8.67:1 AA+**）
  * `outline #E8E8E2`（高对比粉白线！），`outline_variant #8A8A94`
  * `primary = accent.tone(70)`, `on_primary = accent.tone(12)`, `primary_container = accent.tone(24)`, `on_primary_container = accent.tone(94)`
  * `danger #FF7373` / `#260404` (`#471515` / `#FFD4D4`)，`success #57CC88` / `#052613` (`#123823` / `#C4F2D7`)，`warning #F0B446` / `#291800` (`#422C0B` / `#FCE4B3`)
  * `inverse_surface #F7F7F4` / `inverse_on_surface #0E0E10`（**17.97:1 AAA**），`specular_rim_alpha 0.0`
- **Geometry & Motion**：
  * `radius`: `0 / 0 / 0 / 2 / 2 / card 0 / button 0 / pill 999`
  * `spacing`（Standard 默认）：`control_height 34`, `titlebar_height 40`, `sidebar_width 216`, `nav_rail_width 56`, `list_row_height 34`, `island_gap_px 0.0`（Compact: `30/36/204/52/30/0.0`；Comfortable: `38/44/228/60/38/0.0`）
  * `typography`（Standard）：`11.5 / 13.5 / 16.0 / 24.0 / mono 12.5`, `LH 1.48 / 1.15`（粗体几何展示级标题）
  * `motion`: `fast 70ms / normal 110ms / slow 170ms`, `spring_control (90ms, ζ=1.0)`, `spring_move (120ms, ζ=1.0)`
  * `feedback`: `hover 0.08 / pressed 0.16 / selected 0.16`, `signature: InteractionSignature::HardOffsetPress`, `ripple_enabled: false`, `elastic_switch_thumb: false`, `spotlight_alpha: 0.0`

### 1.4 `preset/tests_wcag.rs` 与 `keymap/registry.rs` 门禁扩展
- **108 组合内置矩阵**：`PresetId::ALL` (6) × `SeedColor::BUILTIN` (6) × `[Light, Dark, Oled]` (3) = **108 组合**全量 WCAG AAA/AA + OLED 守恒证明；
- **90 组合自定义极值矩阵**：`PresetId::ALL` (6) × 5 组极端 Custom Hex × 3 模式 = **90 组合**全量证明；
- **`keymap/registry.rs`**：`norel.switch_preset` 描述与关键词追加 `Tactile`, `Swiss`, `"硬件"`, `"工业"`, `"瑞士"`, `"网格"`, `"野兽派"`。

---

## 2. 契约二：`foundation/norel-ui` 引擎适配层与既有原语 6 风格升级

### 2.1 单一内部后端适配器 `foundation/norel-ui/src/backend.rs`（NEW，`<= 130` 行）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BackendCaps {
    pub name: &'static str,                // "gpui-fast" | "gpui-pre"
    pub badge: &'static str,               // "gpui-fast 0.1" | "gpui-pre 0.3"
    pub shader_rounded_clip: bool,         // true on gpui-fast, false on gpui-pre
    pub needs_pre_backdrop_reset: bool,    // false on gpui-fast, true on gpui-pre
    pub avoids_animated_paint_path: bool,  // true on both
}

pub(crate) const fn caps() -> BackendCaps;

/// Handles engine-specific DWM/WCA reset hygiene prior to setting `target`.
pub(crate) fn prepare_backdrop_transition(window: &mut Window, target: WindowBackgroundAppearance);

/// Mounts transient rounded overflow clipping only during active short-lived effects
/// when `caps().shader_rounded_clip` is true.
pub(crate) fn wrap_transient_rounded_clip(
    layer: AnyElement,
    active: bool,
    corners: Option<Corners<Pixels>>,
    has_rounding: bool,
) -> AnyElement;
```
- `backdrop.rs` 删除 `#[cfg(feature = "backend-gpui-pre")]`，改为调用 `crate::backend::prepare_backdrop_transition(window, target)`；
- `feedback_layers.rs` 删除全部 8 处 `#[cfg(feature = "backend-gpui-fast")]` / `#[cfg(not(...))]`，改为调用 `crate::backend::wrap_transient_rounded_clip(...)` 与 `if crate::backend::caps().shader_rounded_clip`；
- `feedback_geom.rs` 移除 `compute_circle_quad` 上的 `#[cfg(any(feature = "backend-gpui-fast", test))]`；
- `lib.rs` 中 `is_gpui_fast()` / `active_backend_name()` / `active_backend_badge()` 统一委托 `backend::caps()`。

### 2.2 `theme_bridge.rs` 硬偏移投影扩展
```rust
/// Returns a crisp zero-blur neo-brutalist offset shadow (`offset(offset_px, offset_px)`).
#[must_use]
pub fn hard_offset_box_shadow(offset_px: f32, color: Hsla) -> BoxShadow;
```
- `shadow_box_shadows(ShadowElevation::HardOffset, is_dark)` 返回 `vec![hard_offset_box_shadow(3.0, color)]`：Light 用实墨 `#0E0E10` (`a=1.0`)，Dark/OLED 用高对比粉白 `#D8D8D2` (`a=0.88`) 避免深黑底上阴影隐身。

### 2.3 既有 6 大原语升级与子模块拆分预算（均严守 `<= 450` 行）

| 原语模块 | 子模块拆分规划 | `Tactile` 形态 | `Swiss` 形态 |
| --- | --- | --- | --- |
| **`NorelSurface`** | `surface.rs` (`<= 240`行) + **`surface_style.rs`** (NEW, `<= 240`行) | `CardStyle::BeveledChassis`: `8px` 圆角、`1px` `outline` 边 + `1px` 顶部铝高光棱 + `2px` 底部机箱厚缘 + `Subtle` 阴影 | `CardStyle::HardOffsetCard`: `0px` 锐角、`2px` 实色 `outline` 边框 + `hard_offset_box_shadow(3.0, outline)` |
| **`NorelButton`** | `button.rs` (`<= 435`行) + `button_style.rs` (`<= 435`行) | `ButtonStyle::RaisedKeycap`: `6px` 键帽、`1px` 顶高光、`2px` 深色底唇；`group_active` 视觉下沉 `1.5px` 压入底唇（`PhysicalDetent`，零布局抖动） | `ButtonStyle::HardOffsetBlock`: `0px`、`2px` `outline` 框 + `3px` 硬影；`group_active` 移位 `(2px, 2px)` 且影缩至 `1px`（`HardOffsetPress`） |
| **`NorelInputFrame`** | `input_frame.rs` (`<= 220`行) + **`input_frame_style.rs`** (NEW, `<= 230`行) | `InputStyle::RecessedWell`: `6px` 凹槽 (`SurfaceLevel::Lowest`)、`1px` `outline` 边 + `1px` 顶部暗内影条 + `1px` 底缘微反光 | `InputStyle::BoldGridBox`: `0px`、`SurfaceLevel::Canvas`、`2px` 实墨 `outline` 框；聚焦态切换 `accent` 边框 + `hard_offset_box_shadow(2.0, accent)` |
| **`NorelSwitch`** | `switch.rs` (`<= 260`行) + **`switch_visuals.rs`** (NEW, `<= 220`行) + `switch_physics.rs` (`<= 440`行) | `SwitchStyle::HardwareRocker`: `44×22px`、`4px` 槽、`20×16px` 矩形倒角翘板滑块 + `5px` 信号 LED 圆点（`110ms ζ=1.0`） | `SwitchStyle::BrutalistToggle`: `42×22px`、`0px`、`2px` 实框、`14×14px` 锐角方块滑块 + `2px` 硬偏移影（`90ms ζ=1.0`） |
| **`NorelFeedbackLayer`** | `feedback.rs` + `feedback_layers.rs` + `feedback_effects.rs` + `feedback_geom.rs` | `InteractionSignature::PhysicalDetent`: `group_active` 顶部内凹暗影 + 清晰机箱边框锁止（零 canvas、0% 静止 CPU） | `InteractionSignature::HardOffsetPress`: `group_hover` 粗 `2px` 高对比外框 + `group_active` 强压实覆层（零 canvas、0% 静止 CPU） |
| **`NorelNavRail`** | `nav_rail.rs` (`<= 430`行) + `nav_rail_items.rs` + `nav_rail_styles.rs` + **`nav_rail_hardware_swiss.rs`** (NEW, `<= 290`行) | `NavStyle::HardwareRail`: `208/54px` 阳极面板 + `1px` 倒角右边线；选中项凹槽井 (`Lowest` + `1px` 顶内影) + `6px` 信号 LED 圆点 | `NavStyle::GridIndex`: `216/56px`、`2px` 实墨右边线 + 等宽 `01`/`02` 序号 + `1px` 行间墨线；选中项 `0px` 整行反白实心块 (`inverse_surface` / `inverse_on_surface`) |
| **`NorelTitlebar`** | `titlebar.rs` (`<= 445`行) | `ShellLayoutKind::HardwareChassis`: `SurfaceLevel::Low`, `1px` `outline` 面板底边, `12.5px` Bold | `ShellLayoutKind::SwissGrid`: `SurfaceLevel::Canvas`, **`2px` 实墨底线**, `14.0px` ExtraBold |

---

## 3. 契约三：`foundation/norel-ui` 完整通用核心组件库（10 个新模块，零 `PresetId` 分支）

所有新增组件均满足：`#[derive(IntoElement)]` + `impl Styled` + `.scope(NorelScope)` + `0` `unsafe` + `0` `paint_path` + `0` 常驻 `FastRoundedClip` + `0.00%` 静止 CPU + 严格通过 `StyleSpec` 枚举（`card_style` / `button_style` / `input_style` / `switch_style`）自动随 6 套风格变形。

### 3.1 `segmented.rs` — `NorelSegmentedControl`（`<= 380` 行）
```rust
#[derive(Clone)]
pub struct NorelSegmentItem {
    pub value: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub disabled: bool,
}
impl NorelSegmentItem {
    #[must_use] pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn icon(mut self, icon: IconName) -> Self;
    #[must_use] pub fn disabled(mut self, disabled: bool) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelSegmentSize { XSmall, Small, #[default] Auto, Medium, Large }

#[derive(IntoElement)]
pub struct NorelSegmentedControl { /* id, items, selected, size, full_width, disabled, scope, on_change, style */ }
impl NorelSegmentedControl {
    #[must_use] pub fn new(id: impl Into<ElementId>, items: Vec<NorelSegmentItem>, selected: impl Into<SharedString>) -> Self;
    #[must_use] pub fn size(mut self, size: NorelSegmentSize) -> Self;
    #[must_use] pub fn xsmall(self) -> Self;
    #[must_use] pub fn small(self) -> Self;
    #[must_use] pub fn medium(self) -> Self;
    #[must_use] pub fn large(self) -> Self;
    #[must_use] pub fn full_width(mut self, full_width: bool) -> Self; // default true
    #[must_use] pub fn disabled(mut self, disabled: bool) -> Self;
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
    #[must_use] pub fn on_change(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self;
}
```
- **6 风格自适应**：`HairlineBox`（4px 细线槽） / `BorderlessTonal`（999px 无框胶囊） / `EditorialRule`（去盒底墨下划线） / `SpecularGlass`（10px 毛玻璃高光胶囊） / `BeveledChassis`（凹槽机箱底 + 凸起键帽选中项与 4px 信号 LED） / `HardOffsetCard`（0px `2px` 实墨网格盒 + 1px 竖线分隔 + 反白选中块）。直接取代 Studio Inspector 手写 `render_segmented_row`。

### 3.2 `tabs.rs` — `NorelTabs`（`<= 400` 行）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TabStyle {
    #[default] Auto,
    Underline,
    Pill,
    Segmented,
    Editorial,
}
impl TabStyle {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Underline, Self::Pill, Self::Segmented, Self::Editorial];
    #[must_use] pub const fn label(self) -> &'static str;
}

#[derive(Clone)]
pub struct NorelTabItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub badge: Option<SharedString>,
    pub disabled: bool,
}
impl NorelTabItem {
    #[must_use] pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn icon(mut self, icon: IconName) -> Self;
    #[must_use] pub fn badge(mut self, badge: impl Into<SharedString>) -> Self;
    #[must_use] pub fn disabled(mut self, disabled: bool) -> Self;
}

#[derive(IntoElement)]
pub struct NorelTabs { /* id, items, active_id, tab_style, size, scope, on_select, style */ }
impl NorelTabs {
    #[must_use] pub fn new(id: impl Into<ElementId>, items: Vec<NorelTabItem>, active_id: impl Into<SharedString>) -> Self;
    #[must_use] pub fn tab_style(mut self, style: TabStyle) -> Self;
    #[must_use] pub fn size(mut self, size: NorelButtonSize) -> Self;
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
    #[must_use] pub fn on_select(mut self, handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self;
}
```
- 布局驱动指示器、支持 `.flex_wrap()` 零裁剪，且**任何风格（含 `Pill` / `Segmented`）均不在圆角节点上叠加 `.overflow_hidden()`**（零 `FastRoundedClip`）。

### 3.3 `badge.rs` — `NorelBadge` & `NorelChip`（`<= 420` 行）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelBadgeVariant { #[default] Neutral, Primary, Success, Warning, Danger, Outline }
impl NorelBadgeVariant {
    pub const ALL: [Self; 6] = [Self::Neutral, Self::Primary, Self::Success, Self::Warning, Self::Danger, Self::Outline];
    #[must_use] pub const fn label(self) -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelBadgeSize { Small, #[default] Medium }

#[derive(IntoElement)]
pub struct NorelBadge { /* label, variant, size, dot, icon, scope, style */ }
impl NorelBadge {
    #[must_use] pub fn new(label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn variant(mut self, variant: NorelBadgeVariant) -> Self;
    #[must_use] pub fn neutral(self) -> Self;
    #[must_use] pub fn primary(self) -> Self;
    #[must_use] pub fn success(self) -> Self;
    #[must_use] pub fn warning(self) -> Self;
    #[must_use] pub fn danger(self) -> Self;
    #[must_use] pub fn outline(self) -> Self;
    #[must_use] pub fn size(mut self, size: NorelBadgeSize) -> Self;
    #[must_use] pub fn small(self) -> Self;
    #[must_use] pub fn dot(mut self, dot: bool) -> Self;
    #[must_use] pub fn icon(mut self, icon: IconName) -> Self;
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
}

#[derive(IntoElement)]
pub struct NorelChip { /* id, label, icon, selected, disabled, variant, scope, on_click, on_remove, style */ }
impl NorelChip {
    #[must_use] pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn icon(mut self, icon: IconName) -> Self;
    #[must_use] pub fn selected(mut self, selected: bool) -> Self;
    #[must_use] pub fn disabled(mut self, disabled: bool) -> Self;
    #[must_use] pub fn variant(mut self, variant: NorelBadgeVariant) -> Self;
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
    #[must_use] pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
    #[must_use] pub fn on_remove(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}
```
- `NorelChip` 内部移除按钮调用 `cx.stop_propagation()` 防止穿透触发 `on_click`；外框基于 `NorelFeedbackLayer` 完整继承 6 大交互签名。

### 3.4 `progress.rs` — `NorelProgress`（线性 + 环形 + 可选不确定态，零 `paint_path`）（`<= 430` 行）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelProgressTone { #[default] Primary, Success, Warning, Danger, Neutral }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelProgressKind { #[default] Linear, Circular }

#[derive(IntoElement)]
pub struct NorelProgress { /* kind, value, indeterminate, tone, label, show_value, thickness_px, diameter_px, scope, style */ }
impl NorelProgress {
    /// Determinate linear progress bar (`value` clamped to `0.0..=1.0`).
    #[must_use] pub fn linear(value: f32) -> Self;
    /// Determinate circular ring indicator (`value` clamped to `0.0..=1.0`, rendered via GPU SDF quads).
    #[must_use] pub fn circular(value: f32) -> Self;
    /// Opt-in indeterminate animation (default `false`; strictly gated by `window.is_window_active() && !cx.reduce_motion()`).
    #[must_use] pub fn indeterminate(mut self, indeterminate: bool) -> Self;
    #[must_use] pub fn tone(mut self, tone: NorelProgressTone) -> Self;
    #[must_use] pub fn label(mut self, label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn show_value(mut self, show: bool) -> Self;
    #[must_use] pub fn thickness(mut self, px_val: f32) -> Self;
    #[must_use] pub fn diameter(mut self, px_val: f32) -> Self; // default 36.0
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
}
```
- **零 `paint_path` 环形渲染算法**：轨道用 1 个带圆角边框的空心圆 `window.paint_quad(quad(...))`；进度弧沿中线半径 `R = (D - T) / 2` 以 `<= 1.1px` 弧长步距绘制密集重叠的 `T×T` GPU SDF 圆片 `fill` quad（`HardOffsetCard` 风格自动切换 `0px` 方块刻度圆环），零路径缓存、双后端一致抗锯齿；
- **纯单测门禁函数**：`should_animate_progress(indeterminate, window_active, reduce_motion)`、`compute_ring_arc_points(...)`、`compute_indeterminate_linear_span(elapsed_secs)`。

### 3.5 `divider.rs` — `NorelDivider`（水平/垂直，实线/虚线/标签，零 `paint_path`）（`<= 300` 行）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DividerOrientation { #[default] Horizontal, Vertical }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DividerStyle { #[default] Solid, Dashed }

#[derive(IntoElement)]
pub struct NorelDivider { /* orientation, divider_style, label, thickness_px, scope, style */ }
impl NorelDivider {
    #[must_use] pub fn horizontal() -> Self;
    #[must_use] pub fn vertical() -> Self;
    #[must_use] pub fn dashed(self) -> Self;
    #[must_use] pub fn divider_style(mut self, style: DividerStyle) -> Self;
    #[must_use] pub fn label(mut self, label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn thickness(mut self, px_val: f32) -> Self;
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
}
```
- 虚线模式通过轻量 `canvas` 按实测 `bounds` 发射均匀间距 `window.paint_quad(fill(...))` 短线段（`dash = 6px, gap = 4px`），零 `paint_path`、任意宽度自适应；`HardOffsetCard` 风格默认 `2px` 实墨线宽，其余默认 `1px`。

### 3.6 `callout.rs` — `NorelCallout`（`<= 320` 行）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelCalloutTone { #[default] Info, Success, Warning, Danger, Neutral }
impl NorelCalloutTone {
    pub const ALL: [Self; 5] = [Self::Info, Self::Success, Self::Warning, Self::Danger, Self::Neutral];
    #[must_use] pub const fn label(self) -> &'static str;
    #[must_use] pub const fn default_icon(self) -> IconName;
}

#[derive(IntoElement)]
pub struct NorelCallout { /* id, tone, title, description, icon, action, on_close, scope, style */ }
impl NorelCallout {
    #[must_use] pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self;
    #[must_use] pub fn info(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self;
    #[must_use] pub fn success(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self;
    #[must_use] pub fn warning(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self;
    #[must_use] pub fn danger(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self;
    #[must_use] pub fn neutral(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self;
    #[must_use] pub fn tone(mut self, tone: NorelCalloutTone) -> Self;
    #[must_use] pub fn description(mut self, description: impl Into<SharedString>) -> Self;
    #[must_use] pub fn icon(mut self, icon: IconName) -> Self;
    #[must_use] pub fn action(mut self, element: impl IntoElement) -> Self;
    #[must_use] pub fn on_close(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
    #[must_use] pub fn scope(mut self, scope: NorelScope) -> Self;
}
```
- 构建于 `NorelSurface::new(SurfaceLevel::Default).card()` 之上，天然随 6 套 `CardStyle` 变形，左侧带 `3px` 语义色调强调条、可选操作区与关闭按钮。

### 3.7 `form_controls.rs`（`<= 420` 行）与 `form_inputs.rs`（`<= 380` 行）

1. **`form_controls.rs`**：
   - **`NorelField`**：`new(label, control)`、`.required(bool)`、`.helper(text)`、`.error(text)`、`.optional_error(Option<SharedString>)`、`.scope(NorelScope)`（错误态优先取代 helper 文案并采用 `colors.danger` 高亮）。
   - **`NorelCheckbox`**：`new(id)`、`.checked(bool)`、`.indeterminate(bool)`、`.label(text)`、`.description(text)`、`.disabled(bool)`、`.scope(NorelScope)`、`.on_change(impl Fn(bool, &ClickEvent, &mut Window, &mut App))`；6 套风格独立几何（`Precision` 3px 细线框、`Tonal` 6px 柔和填充、`Paper` 1.5px 镂空暖墨、`Atmosphere` 雾面玻璃+顶光、`Tactile` 机加工凹槽方键、`Swiss` `0px` `2px` 实框+硬偏移影）。
   - **`NorelRadioOption`** + **`RadioLayout`** (`Vertical` / `Horizontal`) + **`NorelRadioGroup`**：`new(id, options, selected)`、`.layout(RadioLayout)`、`.horizontal()`、`.vertical()`、`.disabled(bool)`、`.scope(NorelScope)`、`.on_change(impl Fn(&SharedString, &mut Window, &mut App))`。

2. **`form_inputs.rs`**：
   - **`NorelTextareaFrame`**：多行版 `NorelInputFrame`，包装 `gpui_kit::component::input::Textarea::new(&state).appearance(false).bordered(false)`，完整保留上游多行 IME、选区与撤回，并随 6 套 `InputStyle` 变形（`FilledPill` 多行圆角自动限制为 `12px` 避免高容器变形）：
     `new(&Entity<TextareaState>)`、`.size(Size)`、`.height(Pixels)`（默认 `px(96.0)`）、`.disabled(bool)`、`.readonly(bool)`、`.input_style(InputStyle)`、`.scope(NorelScope)`，实现 `Sizable` 与 `Styled`。
   - **`NorelStepper`**：数值步进器（`- / 稳定数值槽 / +`），内部由 `NorelButton` + `NorelStableSlot`（覆盖 `min` / `max` 宽度样本，零抖动）组成：
     `new(id, value: f64)`、`.min(f64)`、`.max(f64)`、`.step(f64)`、`.precision(usize)`、`.suffix(SharedString)`、`.disabled(bool)`、`.scope(NorelScope)`、`.on_change(impl Fn(f64, &mut Window, &mut App))`；附纯函数单测 `clamp_step_value(...)`。

### 3.8 `data_primitives.rs`（`<= 400` 行）与 `bars.rs`（`<= 280` 行）

1. **`data_primitives.rs`**：
   - **`NorelAvatar`** + **`AvatarSize`** (`XSmall 22px`, `Small 28px`, `Medium 36px`, `Large 48px`) + **`AvatarStatus`** (`Online`, `Busy`, `Away`, `Offline`)：
     `new(name)`、`.image(impl Into<ImageSource>)`、`.size(AvatarSize)`、`.status(AvatarStatus)`、`.scope(NorelScope)`；支持 Unicode/中英文首字母提取（`avatar_initials` 纯函数单测）、6 套风格形状自适应（圆 / 6px 方圆 / 机箱倒角 / `0px` `2px` 实墨方框）及右下状态圆点；图像直接用 `img(source).rounded(...)` 无 `overflow_hidden` 零 `FastRoundedClip`。
   - **`NorelBreadcrumb`** + **`NorelBreadcrumbItem`**：
     `new(id, items)`、`.separator(SharedString)`（默认 `"/"`）、`.scope(NorelScope)`、`.on_select(impl Fn(&SharedString, &mut Window, &mut App))`；强制 `.flex_wrap()` 保证窄窗 `0px` 裁剪。
   - **`NorelListRow`**：
     `new(id, title)`、`.subtitle(SharedString)`、`.leading(impl IntoElement)`、`.trailing(impl IntoElement)`、`.selected(bool)`、`.disabled(bool)`、`.scope(NorelScope)`、`.on_click(impl Fn(&ClickEvent, &mut Window, &mut App))`；集成 `NorelFeedbackLayer`，内置 `min_w(px(0.0))` 省略保护与 6 套选中态表达。

2. **`bars.rs`**：
   - **`NorelToolbar`**：`new()`、`.leading(el)`、`.center(el)`、`.trailing(el)`、`.bordered(bool)`、`.scope(NorelScope)`，实现 `Default`, `ParentElement`, `Styled`；`.flex_wrap()` 窄窗友好，自动随 6 套风格切换背景层级、边框粗细与高光棱。
   - **`NorelStatusBar`**：`new()`、`.leading(el)`、`.trailing(el)`、`.scope(NorelScope)`，实现 `Default`, `ParentElement`, `Styled`；紧凑 `26–30px` 底部状态栏，随 6 套风格切换顶线与表面层级。

### 3.9 `foundation/norel-ui/src/lib.rs` 统一顶层重导出清单
在既有导出基础上新增导出：
- `NorelSegmentedControl`, `NorelSegmentItem`, `NorelSegmentSize`
- `NorelTabs`, `NorelTabItem`, `TabStyle`
- `NorelBadge`, `NorelBadgeVariant`, `NorelBadgeSize`, `NorelChip`
- `NorelProgress`, `NorelProgressKind`, `NorelProgressTone`
- `NorelDivider`, `DividerOrientation`, `DividerStyle`
- `NorelCallout`, `NorelCalloutTone`
- `NorelField`, `NorelCheckbox`, `NorelRadioGroup`, `NorelRadioOption`, `RadioLayout`
- `NorelTextareaFrame`, `NorelStepper`
- `NorelAvatar`, `AvatarSize`, `AvatarStatus`, `NorelBreadcrumb`, `NorelBreadcrumbItem`, `NorelListRow`
- `NorelToolbar`, `NorelStatusBar`
- `hard_offset_box_shadow`（来自 `theme_bridge`）
- 5 大 Patterns 公开数据模型类型（见 §4）

---

## 4. 契约四：`foundation/norel-ui/src/patterns/` 数据驱动重构与领域中立化

### 4.1 消除最后 1 处 `PresetId` 分支
- `patterns/chat_agent_view.rs`：删除 `PresetId` 导入及 `match preset.id`，改由 `preset.style.card_style`（全 6 变体：`HairlineBox` / `BorderlessTonal` / `EditorialRule` / `SpecularGlass` / `BeveledChassis` / `HardOffsetCard`）驱动用户气泡背景、边框、高光棱与 `HardOffset` 阴影。

### 4.2 五大 Pattern 调用方驱动构造器、回调与子模块拆分
所有 Pattern 保持 `::new(window, cx)` 向后兼容（直接委托 `::demo(window, cx)`），全部采用领域中立示例数据（**清除全部 `"FastRoundedClip"` / `"TabBar::underline()"` / `"gpui-render"` / `"gpui-fast"` / `"gpui-pre"` 文案**）：

| Pattern | 公开数据模型导出 | 新增调用方构造器与回调 | 内部升级与行控拆分 |
| --- | --- | --- | --- |
| **`MiniWorkbench`** | `DiagnosticEntry`, `EventSeverity`, `WorkbenchChannel`, `FilterTab` | `::demo(window, cx)`, `::with_entries(Vec<DiagnosticEntry>, window, cx)`, `.on_select(Fn(DiagnosticEntry, &mut Window, &mut App))`, `.on_change(Fn(DiagnosticEntry, &mut Window, &mut App))` | `total_rows()` 返回 `self.entries.len()`；模块名 `"gpui-render"` 改为 `"render-engine"`；过滤栏改用 `NorelTabs` |
| **`SettingsPattern`** | `SettingsModel`, `SettingsCategory`, `SettingId`, `SettingKind`, `SettingValue`, `SettingDescriptor` | `SettingsModel::with_values(...)`, `::demo(window, cx)`, `::with_model(SettingsModel, window, cx)`, `.on_change(Fn(SettingId, &SettingValue, &mut Window, &mut App))`, `.on_apply(Fn(&SettingsModel, &mut Window, &mut App))` | `settings_chrome.rs` 窄屏切换栏改用 `NorelTabs` |
| **`FileBrowserPattern`** | `FileBrowserModel`, `FileNode`, `FileKind`, `FileSortKey`, `SortDirection` | `FileNode` 的 `modified_label`/`snippet` 升级为 `SharedString`；`FileBrowserModel::from_nodes(Vec<FileNode>)`；`::demo(window, cx)`, `::with_model(FileBrowserModel, window, cx)`, `.on_select(Fn(&FileNode, &mut Window, &mut App))` | `file_browser_seed.rs` 示例片段去除 `backend-gpui-fast` / `gpui-pre` |
| **`ChatAgentPattern`** | `ChatAgentModel`, `ChatThread`, `ChatMessage`, `MessageRole`, `AgentMode`, `ToolTraceStep`, `ToolStepStatus`, `CodeSnippet` | `ChatAgentModel::from_threads(Vec<ChatThread>)`, `::demo(window, cx)`, `::with_model(ChatAgentModel, window, cx)`, `.assistant_name(SharedString)`, `.on_send(Fn(&str, AgentMode, &mut Window, &mut App))`, `.on_select_thread(Fn(u64, &mut Window, &mut App))` | 拆出 **`chat_agent_composer.rs`** 保障 `chat_agent.rs <= 380` 行；`chat_agent_seed.rs` 全面改为通用工程/产品架构对话示例 |
| **`KnowledgePattern`** | `KnowledgeModel`, `KnowledgeDoc`, `KnowledgeMode`, `CalloutTone`, `ChecklistItem`, `TocHeading`, `MarkdownBlock` | `KnowledgeDoc` 的 `notebook`/`updated_at`/`tags` 升级为 `String`/`Vec<String>`；`KnowledgeModel::from_docs(Vec<KnowledgeDoc>)`；`::demo(window, cx)`, `::with_model(KnowledgeModel, window, cx)`, `.on_select(Fn(u64, &mut Window, &mut App))`, `.on_change(Fn(&KnowledgeDoc, &mut Window, &mut App))` | 拆出 **`knowledge_seed.rs`** 保障 `knowledge_data.rs <= 320` 行；示例笔记全面改为通用系统设计/双语排版/无障碍知识库 |

- 同步更新 `foundation/norel-ui/src/upstream.rs` 模块文档（说明环形进度与虚线分隔线已由 `NorelProgress` / `NorelDivider` 以引擎安全原语完整提供）与 `docs/BACKEND_QUIRKS.md`（登记 `backend.rs` 作为统一隔离点）。

---

## 5. 契约五：`apps/norel-studio` 6 风格与全组件库展示集成

### 5.1 冻结的 `StudioDemoState` 与 `DemoAction` 增量（`studio-shell-v2` 与 `studio-pages-v2` 共享契约）
`apps/norel-studio/src/pages/mod.rs`（必要时拆出 `pages/demo_state.rs` 以保 `<= 420` 行）扩展如下：
- 既有数组扩容：
  * `pub signature_lab_clicks: [usize; 6]`（`signature_index` 补 `PhysicalDetent => 4`, `HardOffsetPress => 5`）
  * `pub switch_lab_states: [bool; 6]`（默认 `[true; 6]`，`switch_style_index` 补 `HardwareRocker => 4`, `BrutalistToggle => 5`）
- 新增状态字段：
  * `pub controls_segment: SharedString`（默认 `"balanced"`）
  * `pub controls_radio: SharedString`（默认 `"system"`）
  * `pub controls_stepper_value: f64`（默认 `16.0`）
  * `pub controls_field_show_error: bool`（默认 `false`）
  * `pub nav_norel_tabs: [SharedString; 5]`（默认 `["overview", "design", "all", "code", "essay"]`，分别对应 Auto / Underline / Pill / Segmented / Editorial）
  * `pub nav_breadcrumb_depth: usize`（默认 `4`，范围 `1..=4`）
  * `pub lists_chip_selected: [bool; 4]`（默认 `[true, false, true, false]`）
  * `pub lists_chip_tags: Vec<SharedString>`（默认 `["Rust", "Zero-Unsafe", "WCAG AAA", "6 Presets"]`）
  * `pub lists_progress_indeterminate: bool`（默认 `false` —— 严守静止 `0.00%` CPU！）
  * `pub lists_selected_row: usize`（默认 `0`）
  * `pub overlays_callout_dismissed: bool`（默认 `false`）
- 新增 `DemoAction` 变体（由 `studio_shell/actions.rs` 统一处理）：
  * `SetControlsSegment(SharedString)`
  * `SetControlsRadio(SharedString)`
  * `SetControlsStepper(f64)`
  * `ToggleControlsFieldError(bool)`
  * `SetNavNorelTab(usize, SharedString)`
  * `SetNavBreadcrumbDepth(usize)`
  * `ToggleListsChipSelected(usize)`
  * `RemoveListsChipTag(SharedString)`
  * `ResetListsChipTags`
  * `ToggleListsProgressIndeterminate(bool)`
  * `SelectListsDemoRow(usize)`
  * `SetOverlaysCalloutDismissed(bool)`

### 5.2 Studio 壳层、CLI、命令面板与 Inspector（`studio-shell-v2`）
1. **CLI & Commands**：`--preset tactile|swiss`、`--seed signal`；Command Palette 新增 `studio.preset.tactile` / `studio.preset.swiss` / `studio.seed.signal`（双语关键词）及更新单测断言。
2. **Shell 6 拓扑 & Titlebar**：
   - `studio_shell/stage.rs`：`ShellLayoutKind::HardwareChassis` 采用 `6px` 阳极机箱接缝与 `1px` 倒角面板框；`ShellLayoutKind::SwissGrid` 采用 `0px` 缝 + `2px` 实墨结构分割；
   - `studio_shell/chrome.rs`：支持全部 **6 预设** 顶栏切换，`FULL_PRESET_BAR_MIN_WIDTH_PX = 1040.0`（紧凑 `px(7.0)` tab 确保 `1200×760` 零裁剪，`< 1040px` 含 `720×520` 自动切为 `NorelStableSlot` 6 预设循环按钮）；
   - `theme_ext.rs`：`next_preset` 直接调用 `preset.cycle()`；`render_page_header` / `render_section_label` 适配 `HardwareChassis` 与 `SwissGrid`（`2px` 实墨底线与醒目粗体标题）。
3. **Inspector 吃自己的狗粮**：
   - `inspector/controls.rs`：**删除手写 260 行 `render_segmented_row`**，内部直接委托 `norel_ui::NorelSegmentedControl`！
   - `inspector/sections.rs`：Preset 区扩展为 3 行 × 2 列（`Precision | Tonal`、`Paper | Atmosphere`、`Tactile | Swiss`）；
   - `inspector/seed_section.rs`：展示全部 **6 枚内置种子色**（含 `Signal #E85D04`），色块尺寸 `26×26px` 确保在 `284px` Inspector 内零裁剪，色块圆角改由 `preset.style.card_style` 驱动（移除 `PresetId` 分支）。

### 5.3 Studio 6 大展示页面升级与子模块拆分（`studio-pages-v2`）
所有新增展示区块按子模块拆分，确保每文件 `<= 420` 行：
1. **`Controls & Inputs`**（`controls.rs` + `controls_primitives.rs` + NEW **`controls_forms.rs`**）：
   - `ButtonStyle` 展示条扩展至全部 **6 风格**；
   - 新增 **Form Controls & Selection Kit** 卡片：交互式 `NorelSegmentedControl`、`NorelField`（必填标记 + helper + 实时错误开关）、`NorelCheckbox`（未选/已选/半选）、`NorelRadioGroup`（垂直/水平含描述）、`NorelStepper`（含 `NorelStableSlot` 单位）；
   - `render_inputs_card` 中原裸 `Textarea` 升级为 **`NorelTextareaFrame`**（实时随 6 套 `InputStyle` 变形）。
2. **`Navigation & Tabs`**（`navigation.rs` + NEW **`navigation_kit.rs`**）：
   - 展示 **`NorelTabs`** 全部形态（`Auto` / `Underline` / `Pill` / `Segmented` / `Editorial`，含图标与徽章）、交互式 **`NorelBreadcrumb`**、**`NorelToolbar`**、**`NorelStatusBar`** 以及全部 **6 种 `NavStyle`** 架构对比卡。
3. **`Lists & Data Views`**（`lists.rs` + `lists_cards.rs` + NEW **`lists_kit.rs`**）：
   - 展示 **`NorelBadge`**（6 变体 + LED/状态圆点 + 图标）、交互式 **`NorelChip`**（多选过滤 + 可移除标签 + Reset）、**`NorelProgress`**（**线性确定态 + 环形确定态 + 可选 Indeterminate 开关**，默认静态 `0%` CPU）、**`NorelAvatar`**（4 尺寸 + 首字母 + 4 状态点 + 6 风格形态变形）与 **`NorelListRow`**（带头像/标题/副标题/徽章与交互选中）。
4. **`Overlays & Feedback`**（`overlays.rs` + NEW **`overlays_kit.rs`**）：
   - 展示 **`NorelCallout`**（Info / Success / Warning / Danger / Neutral + 操作按钮 + 可关闭与恢复演示）与 **`NorelDivider`**（水平实线/虚线/带标签 + 垂直实线/虚线）。
5. **`Styles & Materials`**（`materials.rs` + `materials_alpha.rs` + `materials_preview.rs`）：
   - 升级为 **6-Preset Live Comparison**（6 套预设同屏展示各自真实 `CardStyle` / `ButtonStyle` / 阴影 / 铝高光 / 硬偏移），`CardStyle` 范式条扩展至全部 **6 变体**。
6. **`Motion & Feedback`**（`motion.rs` + `motion_switch_lab.rs` + `motion_expand.rs`）：
   - 交互签名实验室扩展至 **6 种 `InteractionSignature`**；开关物理实验室扩展至 **6 种 `SwitchStyle`**；`motion_expand.rs` 补齐 `BeveledChassis` 与 `HardOffsetCard` 分支。

---

## 6. Wave 2 分阶段并行开发拆解与严格文件归属表（Zero Overlap）

执行拓扑：**`Wave 2A (design-v2)` → `Wave 2B (ui-styles || ui-core-kit || ui-form-data)` → `Wave 2C (ui-patterns-api)` → `Wave 2D (studio-shell-v2 || studio-pages-v2)` → `Wave 3 (verifier-v2)`**。

| 阶段 | Worker | 前置依赖 | 独占可写文件清单（严禁越界） | 阶段完工门禁 |
| --- | --- | --- | --- | --- |
| **Wave 2A** | **`design-v2`** | 契约冻结 | `foundation/norel-design/src/{lib.rs, spec/style.rs, spec/differentiation.rs, spec/behavior.rs, preset/mod.rs, preset/tactile.rs (NEW), preset/swiss.rs (NEW), preset/tests.rs, preset/tests_wcag.rs, keymap/registry.rs}` | `cargo test -p norel-design`（含 108+90=198 组 WCAG 证明全绿）+ `clippy -D warnings` |
| **Wave 2B** | **`ui-styles`** | `design-v2` | `foundation/norel-ui/src/{backend.rs (NEW), backdrop.rs, theme_bridge.rs, surface.rs, surface_style.rs (NEW), button.rs, button_style.rs, input_frame.rs, input_frame_style.rs (NEW), switch.rs, switch_visuals.rs (NEW), switch_physics.rs, feedback.rs, feedback_layers.rs, feedback_effects.rs, feedback_geom.rs, nav_rail.rs, nav_rail_hardware_swiss.rs (NEW), titlebar.rs, lib.rs (仅注册 backend 与内部样式子模块)}` | `cargo check -p norel-ui` 双后端绿（注：`patterns/chat_agent_view.rs` 无须触碰，因仅增变体但若其 `match preset.id` 缺臂，见下方注记！） |
| **Wave 2B** | **`ui-core-kit`** | `design-v2` | `foundation/norel-ui/src/{segmented.rs (NEW), tabs.rs (NEW), badge.rs (NEW), progress.rs (NEW), divider.rs (NEW), callout.rs (NEW)}`（**不触碰 `lib.rs`**） | 6 模块严格符合 §3 契约、`<= 430` 行、含纯几何/门控单测 |
| **Wave 2B** | **`ui-form-data`** | `design-v2` | `foundation/norel-ui/src/{form_controls.rs (NEW), form_inputs.rs (NEW), data_primitives.rs (NEW), bars.rs (NEW)}`（**不触碰 `lib.rs`**；`form_inputs.rs` 自含多行视觉映射不依赖 `input_frame_style.rs`） | 4 模块严格符合 §3 契约、`<= 420` 行、含纯值钳位与首字母单测 |
| **Wave 2C** | **`ui-patterns-api`** | 全部 Wave 2B | `foundation/norel-ui/src/{lib.rs (接通 10 个新组件 pub mod 与全量 pub use + patterns 模型导出), upstream.rs, patterns/**}`（含新增 `patterns/knowledge_seed.rs`、`patterns/chat_agent_composer.rs`）+ `docs/BACKEND_QUIRKS.md` | `cargo test -p norel-ui` 与 `cargo clippy -p norel-ui --all-targets -- -D warnings` 双后端全绿；0 `PresetId` 分支；0 散落 `backend-gpui-*` cfg；0 GPUI 怪癖演示文案 |
| **Wave 2D** | **`studio-shell-v2`** | `ui-patterns-api` | `apps/norel-studio/src/{cli.rs, cli_tests.rs, commands.rs, commands_tests.rs, theme_ext.rs, pages/mod.rs, pages/demo_state.rs (NEW 按需), inspector/**, studio_shell/**}` | `studio-shell-v2` 与 `studio-pages-v2` 完工后 `cargo test -p norel-studio` 全绿 |
| **Wave 2D** | **`studio-pages-v2`** | `ui-patterns-api` | `apps/norel-studio/src/pages/components/{mod.rs, controls.rs, controls_primitives.rs, controls_forms.rs (NEW), navigation.rs, navigation_kit.rs (NEW), lists.rs, lists_cards.rs, lists_kit.rs (NEW), overlays.rs, overlays_kit.rs (NEW)}` + `apps/norel-studio/src/pages/foundations/{materials.rs, materials_alpha.rs, materials_preview.rs, motion.rs, motion_switch_lab.rs, motion_expand.rs}` | 全部 6 展示页严格对接 §5.1 冻结状态字段与 `DemoAction`、所有新组件上屏可交互、每文件 `<= 420` 行 |
| **Wave 3** | **`verifier-v2`** | 全部 Wave 2D | 只读核验（发现缺陷按归属发回对应作者修复，或仅维护验证日志/截图） | 执行 §6.1 全量双后端编译、测试、静态审计与真机多预设多尺寸截图验收 |

> **关键编译协调注记（Wave 2A → Wave 2B）**：
> `foundation/norel-ui/src/patterns/chat_agent_view.rs:49` 当前对 `PresetId` 存在穷尽匹配；在 Wave 2A 新增 `Tactile` / `Swiss` 后、Wave 2C 重构 `chat_agent_view.rs` 前，`ui-styles` 在 Wave 2B 执行 `cargo check -p norel-ui` 时会触发该处未穷尽编译提示。**协调规则**：Wave 2B 的 `ui-styles` **不得**越界修改 `patterns/chat_agent_view.rs`（保持严格文件归属）；推荐由 Coordinator 在 Wave 2A 结束后立即并行拉起 `ui-styles || ui-core-kit || ui-form-data`，若希望 `ui-styles` 在 Wave 2B 内即绿灯验证 `norel-ui`，可在 Wave 2B 中让 `ui-patterns-api` 提前于 Wave 2C 启动前先完成 `chat_agent_view.rs`，或者直接按标准 `2B -> 2C` 流程，由 `ui-patterns-api` 在 Wave 2C 首步删除 `PresetId` 分支并一次性执行全量双后端 `cargo check` / `cargo test` / `cargo clippy` 验收（推荐后者，完全零冲突且只需 1 次完整 `norel-ui` 编译）。

### 6.1 Wave 3 自动化验收清单（`verifier-v2` 必跑）
1. **双后端编译、Clippy 与全量单测**：
   - `cargo check --workspace --all-targets`（默认 `backend-gpui-fast`）
   - `cargo check -p norel-ui -p norel-studio --no-default-features --features backend-gpui-pre --all-targets`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo clippy -p norel-ui -p norel-studio --no-default-features --features backend-gpui-pre --all-targets -- -D warnings`
   - `cargo test --workspace`（含 `norel-design` 198 组 WCAG 证明 + `norel-ui` 全套新组件与 Patterns 单测 + `norel-studio` CLI & Commands 单测）
   - `cargo test -p norel-ui --no-default-features --features backend-gpui-pre`
2. **红线与解耦静态审计**：
   - `rg -n "unsafe" foundation/ apps/` -> 仅 `#![forbid(unsafe_code)]` 与注释；
   - `rg -n "paint_path" foundation/ apps/` -> 非注释代码 `0` 命中；
   - `rg -n "backend-gpui-" foundation/norel-ui/src/` -> 仅限 `backend.rs` 与 `lib.rs` 顶部互斥编译守卫/特性单测；
   - `rg -n "PresetId" foundation/norel-ui/src/` -> 非测试代码 `0` 命中；
   - `rg -n "FastRoundedClip|TabBar::underline|gpui-render" foundation/norel-ui/src/patterns/` -> 非注释代码 `0` 命中；
   - 行数门禁脚本检查 `foundation/` 与 `apps/` 全部 `.rs` 文件 `<= 450` 行、全部函数 `<= 100` 行。
3. **真机可视化与性能抽检（Windows 11）**：
   - 使用 `tools/capture_window.ps1` 实拍并目视核验 `Tactile`（Light + Dark）、`Swiss`（Light + Dark）、`Styles & Materials`（6 预设同屏）、`Controls & Inputs`（新表单套件）、`Lists & Data Views`（线性+环形进度/徽章/Chip/Avatar/ListRow）、`Overlays & Feedback`（Callout + Dashed Divider）在 `1200×760` 与 `720×520` 下 `0px` 裁剪；
   - 核验静止 CPU `0.00%`（含 `NorelProgress::circular` 确定态与失焦停帧）及无孤儿进程。
