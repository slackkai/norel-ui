# Slice 1B 核心接口冻结契约：4 大设计语言结构级视觉与交互分化（Single Source of Truth）

> **状态**：已冻结（2026-12-07，Wave 1 架构定稿）  
> **适用范围**：`foundation/norel-design/**`、`foundation/norel-ui/**`、`apps/norel-studio/**`  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/modules/slice1-contracts.md](slice1-contracts.md)  
> **设计目标**：彻底消除 Slice 1 中 `Precision` / `Paper` / `Atmosphere`「同壳换皮」问题，使 4 大设计语言在**空间布局几何、导航建筑、排版字体族、卡片与控件形态、材质透光度与高光边缘、以及交互物理反馈** 6 个核心维度形成一眼可辨（即便灰度图亦可 0.2s 辨识）的 4 个独立世界。

---

## 0. 全局不可突破工程红线（继承自 Slice 1）

1. **安全与依赖红线**：
   - 全工作区强制 `#![forbid(unsafe_code)]`；`foundation/norel-design` 严禁引入任何 GPUI / OS-FFI 依赖（保持四端纯 Rust 编译常绿）；
   - 零 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`（非测试代码）；`cargo clippy --workspace --all-targets -- -D warnings` 0 警告；
   - **单文件 `<= 450` 行、单函数 `<= 100` 行**（本契约已预先规划子模块拆分，禁止事后豁免）；
   - 双后端 `backend-gpui-fast`（默认）与 `backend-gpui-pre` 同时编译与单测全绿；`0` `syntect`、零 AGPL/GPL 依赖。
2. **渲染、字体与低功耗红线**：
   - **零 `window.paint_path`**：水波纹、底部墨水下划线、Fluent Reveal 聚光灯与玻璃高光边缘全部使用零缓存 GPU SDF `window.paint_quad` 或标准 `div` 边框着色器绘制；
   - **零常驻 `FastRoundedClip`**：静态容器与 `SpecularSpotlight` / `InkCrossFade` 严禁在同一节点链式 `.rounded(...).overflow_hidden()`；`backend-gpui-fast` 仅在 `ElasticRipple` 有活跃点击水波纹期间（~380ms）按需挂载临时圆角裁剪，静止后立刻卸载；
   - **零启动期同步字体枚举**：Windows / macOS 下解析 `ui_font`、`mono_font`、`serif_font` 严禁调用 `cx.text_system().all_font_names()`，一律走平台快路径；
   - **严格 `0.00%` 静止 CPU**：
     * `SpecularSpotlight` 绝不调用 `window.request_animation_frame()`，仅在鼠标悬停移动且位移 `>= 0.75px` 时通过 `on_mouse_move` / `on_hover` 触发事件驱动重绘，静止或移出后立刻 0 帧；
     * `ElasticRipple`（含微压弹跳弹簧）与 `InkCrossFade` 在收敛至 `epsilon`、窗口失焦（`!window.is_window_active()`）或开启减弱动效（`cx.reduce_motion()`）时立即停止请求动画帧；
     * 严禁在 `on_mouse_down` / `on_mouse_move` / `on_click` 回调中直接调用 `window.request_animation_frame()`（仅在 `canvas` prepaint / `render` 阶段按需调度）；
   - **窗口尺寸与内存底线**：`1200×760` 与 `720×520` 最小窗下全部 4 预设 × 14 页 `0px` 裁剪；独立显卡 `Private WS <= 30 MiB`（集显 UMA 按 [BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) 附注 §2 记录 `DXGI Adapter[0]`）；`0` 孤儿进程。

---

## 1. 四大世界结构级差异冻结总表

| 维度 | `Precision`（硬核专业工具） | `Tonal`（Material You 动态色调） | `Paper`（编辑部纸墨阅读） | `Atmosphere`（Win11 Mica / 悬浮毛玻璃） |
| --- | --- | --- | --- | --- |
| **`ShellLayoutKind`** | `DockedGrid`（`0px` 缝，满边 `1px` 细线停靠） | `TonalBlocks`（无框 5 级色块分区） | `EditorialCanvas`（温纸无框画布，衬线标题，820px 舒适阅读栏宽） | `FloatingIsland`（`8px` 浮空边距，Mica 透气底床 + 圆角高光玻璃岛 Stage & Inspector） |
| **`NavStyle`** | `ExpandedSidebar`（`196px/52px`，`1px` 右边线，`2px` 尖锐指示条，`28px` 紧凑行） | `TonalNavRail`（`80px` 居中图标+短标签，`999px` 弹簧胶囊） | `EditorialNav`（`212px/52px` 无框目录列，**零填充选框**，衬线加粗 + `2px` 暖色书签刻痕 + 底部墨水细线，`34px` 宽松行） | `FloatingGlassRail`（`204px/56px` Mica 透气轨道 + `8px` 浮空内缩，毛玻璃胶囊指示器 + `1px` 顶部高光棱 + 聚光灯悬停） |
| **`CardStyle`** | `HairlineBox`（四边 `1px` 细线，`6px` 圆角，无阴影） | `BorderlessTonal`（无边框，`20px` 大圆角，`Subtle` 阴影） | `EditorialRule`（**去盒化**！无左右盒壁，仅上下 `1px` 暖墨横线 + 轻薄纸张底洗，`2px` 圆角，无阴影） | `SpecularGlass`（半透明毛玻璃，`14px` 圆角，细外框 + **`1px` 弯曲顶部高光棱** + `Subtle` 扩散阴影） |
| **`ButtonStyle`** | `SharpOutlined`（`4px` 锐角，`1px` 机械细边） | `TonalPill`（`999px` 全胶囊，无框色调填充） | `InkStamp`（`4px` 书签角，印章实填 / 细墨框 / **Ghost 悬停底墨下划线**） | `FrostedGlass`（`10px` 圆角，毛玻璃底 + `1px` 顶部高光棱 + 跟随聚光灯） |
| **`InputStyle`** | `CrispBox`（`4px` 锐角框 + `1px` 细边 + 下沉底槽） | `FilledPill`（`999px` 无框色调胶囊 + `2px` 聚焦环） | `UnderlineRule`（**零三边盒框**，透明底 + **仅底部 `1px -> 2px` 暖墨横线**） | `GlassField`（`10px` 毛玻璃凹槽 + 细外框 + `1px` 顶部高光微泽） |
| **`SwitchStyle`** | `MechanicalCompact`（**`34×18px`，`4px` 矩形机械槽**，`12×12` `2.5px` 方圆滑块） | `MaterialElastic`（`52×30px` 胶囊，弹性 `16->23px` 拉伸滑块 + 对勾） | `EditorialInk`（`40×22px` **镂空 `1.5px` 暖墨描边槽** + `14px` 实心墨点滑块） | `FrostedGlass`（`44×24px` 雾面玻璃槽 + `1px` 顶高光棱 + `16px` 珠光微晕滑块） |
| **`InteractionSignature`** | `MechanicalCrisp`（瞬态 `1px` 机械高对比边框，零波纹/缩放/光晕） | `ElasticRipple`（点击原点水波纹 + 解析式欠阻尼按压微缩回弹） | `InkCrossFade`（沉静底部 `2px` 墨水下划线渐显 + 柔和墨洗淡入） | `SpecularSpotlight`（实时**光标追踪径向 Fluent Reveal 聚光灯** + 近光标边框高光点亮） |
| **Titlebar & 排版** | `32px` 紧凑技术停靠栏 + 无衬线 `12.5px` / LH `1.45` | `42px` 无框色调顶栏 + 无衬线 `13.5px` / LH `1.55` | `44px` **衬线字体**编辑部报头 + 暖墨底线 + `24px` 衬线页标题 + `14.5px` 正文 / LH `1.65` | `40px` Mica 透气透明顶栏（无硬底线）+ 无衬线 `13.5px` / LH `1.52` |
| **Radii (`sm/md/lg/card/btn`)** | `2 / 4 / 6 / 6 / 4` px | `8 / 12 / 18 / 20 / 999` px | `2 / 4 / 6 / 2 / 4` px | `6 / 10 / 14 / 14 / 10` px |
| **Spacing (`titlebar/sidebar/rail/island_gap`)** | `32 / 196 / 52 / 0` px | `42 / 224 / 80 / 0` px | `44 / 212 / 52 / 0` px | `40 / 204 / 56 / 8` px |

---

## 2. 契约一：`foundation/norel-design` 结构级分化规格（纯 Rust、零 UI 依赖）

### 2.1 新增模块 `spec/differentiation.rs`（6 个结构分化枚举）
新建 `foundation/norel-design/src/spec/differentiation.rs`（并在 `spec/mod.rs` 与 `lib.rs` 顶层全量重导出），所有枚举均派生 `Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize` + `#[serde(rename_all = "snake_case")]`，且均提供 `pub const ALL: [Self; 4]` 与 `pub const fn label(self) -> &'static str`：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellLayoutKind {
    /// Precision: edge-to-edge 0px-gap docked panes separated by crisp 1px hairlines.
    #[default]
    DockedGrid,
    /// Tonal: borderless tonal surface zones paired with an 80px vertical rail.
    TonalBlocks,
    /// Paper: calm borderless warm canvas, serif page headers, 820px reading measure.
    EditorialCanvas,
    /// Atmosphere: Mica-breathing bed with 8px-inset floating rounded glass Stage & Inspector islands.
    FloatingIsland,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardStyle {
    /// Precision: 4-sided 1px hairline box, sharp 6px radius, no shadow.
    #[default]
    HairlineBox,
    /// Tonal: borderless 5-level tonal fill, 20px radius, subtle ambient shadow.
    BorderlessTonal,
    /// Paper: unboxed editorial sheet — top & bottom 1px warm ink rules only, zero side walls.
    EditorialRule,
    /// Atmosphere: translucent frosted glass, 14px radius, 1px luminous top specular rim + shadow.
    SpecularGlass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonStyle {
    /// Precision: 4px corners, crisp 1px borders, compact technical footprint.
    #[default]
    SharpOutlined,
    /// Tonal: 999px full pill, borderless tonal container fills, ripple + spring bounce.
    TonalPill,
    /// Paper: 4px editorial ink stamp / 1px ink outline / underline-reveal ghost.
    InkStamp,
    /// Atmosphere: 10px frosted glass fill + 1px luminous top specular rim + reveal spotlight.
    FrostedGlass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputStyle {
    /// Precision: 4px recessed box with crisp 1px hairline border.
    #[default]
    CrispBox,
    /// Tonal: 999px borderless filled tonal pill with 2px focus ring.
    FilledPill,
    /// Paper: transparent boxless field with bottom-only 1px -> 2px warm ink rule.
    UnderlineRule,
    /// Atmosphere: 10px translucent frosted glass well + 1px luminous top sheen.
    GlassField,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SwitchStyle {
    /// Precision: 34x18px crisp mechanical 4px-radius track + 12x12px chamfered thumb.
    #[default]
    MechanicalCompact,
    /// Tonal: 52x30px M3 pill track + elastic morphing/stretching thumb + check icon.
    MaterialElastic,
    /// Paper: 40x22px hollow 1.5px warm ink outline track + circular ink dot thumb.
    EditorialInk,
    /// Atmosphere: 44x24px frosted glass track + 1px top specular rim + luminous pearl thumb.
    FrostedGlass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionSignature {
    /// Precision: instant crisp 1px active/hover outline frame; zero ripple, scale, or glow.
    #[default]
    MechanicalCrisp,
    /// Tonal: click-origin Ink Ripple + underdamped spring press compression/rebound.
    ElasticRipple,
    /// Paper: calm 2px bottom ink-underline reveal + quiet opacity wash fade.
    InkCrossFade,
    /// Atmosphere: cursor-tracking radial Fluent Reveal spotlight + near-cursor border rim brighten.
    SpecularSpotlight,
}
```

### 2.2 `spec/behavior.rs` 扩展（向后兼容旧 JSON）
1. **`NavStyle`** 扩展为 4 变体：
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
   #[serde(rename_all = "snake_case")]
   pub enum NavStyle {
       #[default]
       ExpandedSidebar,
       TonalNavRail,
       EditorialNav,
       FloatingGlassRail,
   }

   impl NavStyle {
       pub const ALL: [Self; 4] = [
           Self::ExpandedSidebar,
           Self::TonalNavRail,
           Self::EditorialNav,
           Self::FloatingGlassRail,
       ];

       #[must_use]
       pub const fn label(self) -> &'static str; // "Expanded Sidebar" | "Tonal Nav Rail" | "Editorial TOC" | "Floating Glass Rail"

       /// `true` for sidebars that can collapse into an icon rail on narrow viewports
       /// (`ExpandedSidebar`, `EditorialNav`, `FloatingGlassRail`); `false` for `TonalNavRail`.
       #[must_use]
       pub const fn supports_collapse(self) -> bool;
   }
   ```
2. **`FeedbackSpec`** 增量字段（全部带 `#[serde(default)]` 保障 Phase 1 遗留 JSON 反序列化 100% 兼容）：
   ```rust
   pub struct FeedbackSpec {
       // ... 既有 10 字段完全保留 ...
       /// Primary tactile/visual interaction signature for `NorelFeedbackLayer` & `NorelButton`.
       #[serde(default)]
       pub signature: InteractionSignature,
       /// Cursor-tracking radial spotlight radius in logical pixels (`SpecularSpotlight`).
       #[serde(default = "default_spotlight_radius_px")]
       pub spotlight_radius_px: f32, // default 128.0
       /// Peak radial spotlight alpha (`0.0..=0.45`; Atmosphere Dark `0.18`, Light `0.24`, others `0.0`).
       #[serde(default = "default_spotlight_alpha")]
       pub spotlight_alpha: f32, // default 0.16
   }
   ```
3. **`NorelScope`** 增量字段（全部带 `#[serde(default)]`）与构造器：
   ```rust
   pub struct NorelScope {
       // ... 既有 8 字段完全保留 ...
       #[serde(default)]
       pub card_style: Option<CardStyle>,
       #[serde(default)]
       pub switch_style: Option<SwitchStyle>,
       #[serde(default)]
       pub interaction_signature: Option<InteractionSignature>,
   }
   // 新增 const builder: with_card_style, with_switch_style, with_interaction_signature
   // 并更新 NorelScope::new() 与 NorelScope::is_empty()
   ```

### 2.3 `pal/fonts.rs`：跨平台衬线标题栈（零同步枚举）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontStack {
    pub ui_sans: &'static [&'static str],
    pub monospace: &'static [&'static str],
    /// Ordered editorial serif heading font families (used when `StyleSpec::use_serif_headings == true`).
    pub heading_serif: &'static [&'static str],
}
```
四端冻结栈（`primary_serif_font(self) -> &'static str` 返回首项或 `"serif"`）：
- **Windows**：`&["Georgia", "Cambria", "Times New Roman", "serif"]`
- **macOS**：`&["New York", "Georgia", "Times New Roman", "serif"]`
- **Linux**：`&["Noto Serif", "Liberation Serif", "DejaVu Serif", "serif"]`
- **Android**：`&["Noto Serif", "Droid Serif", "serif"]`

### 2.4 `spec/backdrop_alpha.rs` 与 `spec/style.rs`：真透气 Mica/Acrylic 阶梯 + 1px 高光棱
1. **重标定 `BackdropSurfaceAlpha`**（让 Windows 11 Mica 真实透出壁纸色温，不再被 `0.62–0.82` 闷死）：
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
   pub struct BackdropSurfaceAlpha {
       /// Root outer window bed (`SurfaceLevel::Canvas`). Opaque: 1.0, Mica: 0.24, Acrylic: 0.28.
       pub canvas: f32,
       /// Titlebar & FloatingGlassRail chrome (`SurfaceLevel::Low`/`Lowest`). Opaque: 1.0, Mica: 0.16, Acrylic: 0.18.
       pub chrome: f32,
       /// Floating main stage & inspector glass islands. Opaque: 1.0, Mica: 0.42, Acrylic: 0.48.
       #[serde(default = "default_island_alpha")]
       pub island: f32,
       /// Standard `SpecularGlass` cards (`SurfaceLevel::Default`). Opaque: 1.0, Mica: 0.58, Acrylic: 0.62.
       pub card: f32,
       /// Elevated popovers/modals/active controls (`SurfaceLevel::High`/`Highest`). Opaque: 1.0, Mica: 0.78, Acrylic: 0.80.
       pub elevated: f32,
       /// Delicate outer frosted rim hairline opacity (`0.42` Mica / `0.46` Acrylic / `1.0` Opaque).
       pub border_alpha: f32,
       /// Curved 1px luminous top specular rim alpha (`0.22` Mica / `0.26` Acrylic / `0.0` non-glass Opaque).
       #[serde(default)]
       pub specular_rim_alpha: f32,
   }

   impl BackdropSurfaceAlpha {
       pub const OPAQUE: Self = Self {
           canvas: 1.0, chrome: 1.0, island: 1.0, card: 1.0, elevated: 1.0,
           border_alpha: 1.0, specular_rim_alpha: 0.0,
       };
       pub const MICA: Self = Self {
           canvas: 0.24, chrome: 0.16, island: 0.42, card: 0.58, elevated: 0.78,
           border_alpha: 0.42, specular_rim_alpha: 0.22,
       };
       pub const ACRYLIC: Self = Self {
           canvas: 0.28, chrome: 0.18, island: 0.48, card: 0.62, elevated: 0.80,
           border_alpha: 0.46, specular_rim_alpha: 0.26,
       };
   }
   ```
2. **`SpacingTokens`** 新增：`#[serde(default)] pub island_gap_px: f32`（`Precision`/`Tonal`/`Paper`: `0.0`；`Atmosphere`: `8.0`）。
3. **`StyleSpec`** 新增字段与方法：
   ```rust
   pub struct StyleSpec {
       // ... 既有全部字段保留 ...
       pub shell_layout: ShellLayoutKind,
       pub card_style: CardStyle,
       pub button_style: ButtonStyle,
       pub input_style: InputStyle,
       pub switch_style: SwitchStyle,
       /// `true` ONLY for `Paper` (renders page headings, titlebar, and TOC headers in serif).
       pub use_serif_headings: bool,
       /// Luminous top/outer glass highlight color (`Atmosphere`: Dark/OLED `#E6EEFF`, Light `#FFFFFF`).
       pub specular_rim_color: RgbaColor,
       /// Effective 1px luminous top specular rim alpha (`0.0` non-glass; `Atmosphere`:
       /// Dark translucent `0.22`, Dark opaque fallback `0.16`, OLED `0.14`, Light translucent `0.82`, Light opaque `0.78`).
       pub specular_rim_alpha: f32,
   }

   impl StyleSpec {
       /// Returns the surface color for a `FloatingIsland` stage/inspector glass container:
       /// uses `SurfaceLevel::Low` base with `backdrop_alpha.island` when translucent, or solid `a = 255` when opaque.
       #[must_use]
       pub fn island_bg_for_backdrop(&self, translucent: bool) -> RgbaColor;
   }
   ```

### 2.5 四预设精确数值与 `Atmosphere` WCAG 数学证明冻结
1. **`Precision` (`preset/precision.rs`)**：
   - `radius`: `sm: 2.0, md: 4.0, lg: 6.0, xl: 8.0, card: 6.0, button: 4.0, pill: 999.0`；
   - `spacing`（Compact 默认）：`control_height: 28.0, titlebar_height: 32.0, sidebar_width: 196.0, nav_rail_width: 52.0, list_row_height: 28.0, island_gap_px: 0.0`（Standard: titlebar `36`, sidebar `206`, rail `56`; Comfortable: titlebar `38`, sidebar `216`, rail `60`）；
   - 结构字段：`DockedGrid`, `ExpandedSidebar`, `HairlineBox`, `SharpOutlined`, `CrispBox`, `MechanicalCompact`, `MechanicalCrisp`, `use_serif_headings: false`, `specular_rim_alpha: 0.0`。
2. **`Tonal` (`preset/tonal.rs`)**：
   - 保持 `sm: 8, md: 12, lg: 18, xl: 24, card: 20, button: 999`, Standard titlebar `42px`, nav_rail `80px`, `island_gap_px: 0.0`；
   - 结构字段：`TonalBlocks`, `TonalNavRail`, `BorderlessTonal`, `TonalPill`, `FilledPill`, `MaterialElastic`, `ElasticRipple`, `use_serif_headings: false`, `specular_rim_alpha: 0.0`。
3. **`Paper` (`preset/paper.rs`)**：
   - `radius`: `sm: 2.0, md: 4.0, lg: 6.0, xl: 8.0, card: 2.0, button: 4.0, pill: 999.0`；
   - `spacing`（Comfortable 默认）：`control_height: 36.0, titlebar_height: 44.0, sidebar_width: 212.0, nav_rail_width: 52.0, list_row_height: 34.0, island_gap_px: 0.0`（Standard: titlebar `42`, sidebar `208`, row `34`; Compact: titlebar `40`, sidebar `200`, row `30`）；
   - `typography`（Comfortable 默认）：`heading_px: 24.0`（Standard `22.0`, Compact `20.0`），`body_px: 14.5`, `body_line_height: 1.65`；
   - 结构字段：`EditorialCanvas`, `EditorialNav`, `EditorialRule`, `InkStamp`, `UnderlineRule`, `EditorialInk`, `InkCrossFade`, `use_serif_headings: true`, `specular_rim_alpha: 0.0`。
4. **`Atmosphere` (`preset/atmosphere.rs`)**：
   - `radius`: `sm: 6.0, md: 10.0, lg: 14.0, xl: 18.0, card: 14.0, button: 10.0, pill: 999.0`；
   - `spacing`（Standard 默认）：`control_height: 34.0, titlebar_height: 40.0, sidebar_width: 204.0, nav_rail_width: 56.0, list_row_height: 34.0, island_gap_px: 8.0`（Compact: titlebar `36`, sidebar `196`, rail `52`, island_gap `8.0`; Comfortable: titlebar `42`, sidebar `216`, rail `60`, island_gap `8.0`）；
   - 结构字段：`FloatingIsland`, `FloatingGlassRail`, `SpecularGlass`, `FrostedGlass`, `GlassField`, `FrostedGlass`, `SpecularSpotlight`, `use_serif_headings: false`, `spotlight_radius_px: 136.0`, `spotlight_alpha: Dark 0.18 / Light 0.24`；
   - **重调矿石玻璃色盘（同时确保 16–24% 真透气 Mica WCAG AAA/AA 与 `Opaque` 降级清晰浮岛层级）**：
     * **Dark**：`surface`（深矿石底床）`#10141D`、`lowest` `#0B0E15`、`low`（浮岛底）`#171C27`、`default`（毛玻璃卡片）`#1D2330`、`high` `#242B3B`、`highest` `#2C3447`；`on_surface` `#F0F3F8`、`on_surface_muted` `#B4BECF`；`specular_rim_color` `#E6EEFF`、`specular_rim_alpha` `0.22`（半透明）/ `0.16`（Opaque 降级）；
     * **OLED**：`surface == lowest == #000000`（严格守恒），`low` `#0B0F17`、`default` `#121722`、`high` `#19202E`、`highest` `#222B3C`；`specular_rim_color` `#E6EEFF`、`specular_rim_alpha` `0.14`；
     * **Light**：`surface`（冷雾云母底床）`#E7EDF5`、`lowest` `#DCE4F0`、`low`（浮岛亮霜）`#F2F5FA`、`default`（亮霜卡片）`#F8FAFD`、`high` `#FFFFFF`、`highest` `#FFFFFF`；`on_surface` `#141821`、`on_surface_muted` `#424B5B`；`specular_rim_color` `#FFFFFF`、`specular_rim_alpha` `0.82`（半透明）/ `0.78`（Opaque 降级）。
   - **已验证 WCAG 2.1 数学下界**（`preset/tests_wcag.rs` 强制自动化证明）：
     * Dark Mica (`#161922..#383E4A`) 及极端 (`#000000..#3A3A3A`) 全层级（`chrome 16%`, `canvas 24%`, `island 42%`, `card 58%`, `elevated 78%`）：`on_surface >= 10.43:1`（AAA `>= 7.0`），`on_surface_muted >= 6.19:1`（AA `>= 4.5`）；
     * Light Mica (`#D6DCE6..#F6F8FB`) 及极端 (`#C8C8C8..#FFFFFF`) 全层级：`on_surface >= 11.41:1`（AAA `>= 7.0`），`on_surface_muted >= 5.65:1`（AA `>= 4.5`）；
     * `Opaque` 降级下 `surface` / `low` / `default` 形成清晰阶梯差且全部满足 `on_surface >= 15.0:1`、`on_surface_muted >= 7.4:1`。

---

## 3. 契约二：`foundation/norel-ui` 4 签名交互与自适应原语

### 3.1 `theme_fonts.rs`（NEW）与 `theme_bridge.rs`
- `NorelDesignState` 新增 `pub serif_font: SharedString`；
- Windows 快路径：`(".SystemUIFont", "Consolas", "Georgia")`（尊重自定义 `FontStack` 覆写），**`0` 次 `all_font_names()`**；
- macOS 快路径：`(".AppleSystemUIFont", "Menlo", "New York")`（尊重自定义 `FontStack` 覆写），**`0` 次 `all_font_names()`**；
- Linux / 其他平台：复用现有一次性匹配并缓存于 `NorelDesignState`；
- 新增公开只读查询：
  ```rust
  /// Returns the resolved editorial serif heading font family (`"Georgia"` on Windows, `"New York"` on macOS).
  #[must_use]
  pub fn norel_serif_font(cx: &App) -> SharedString;

  /// Returns `norel_serif_font(cx)` when `preset.style.use_serif_headings` is `true`, otherwise `norel_ui_font(cx)`.
  #[must_use]
  pub fn active_heading_font(cx: &App) -> SharedString;

  /// Returns the effective background color for a `FloatingIsland` stage/inspector container
  /// (`backdrop_alpha.island` when translucent, strictly opaque `a = 255` when opaque).
  #[must_use]
  pub fn active_island_bg(cx: &App) -> RgbaColor;
  ```

### 3.2 `NorelFeedbackLayer`（`feedback.rs` + `feedback_geom.rs` + NEW `feedback_effects.rs`）
- 新增公开 API（完全兼容既有方法）：
  ```rust
  impl NorelFeedbackLayer {
      /// Instance-level override for [`InteractionSignature`]
      /// (`instance.signature -> instance.ripple -> NorelScope -> Preset.feedback.signature`).
      #[must_use]
      pub fn signature(mut self, signature: InteractionSignature) -> Self;

      /// Instance-level override for the `SpecularSpotlight` glow color.
      #[must_use]
      pub fn spotlight_color(mut self, color: Hsla) -> Self;
  }

  /// Pure deterministic signature precedence resolver (unit-tested).
  #[must_use]
  pub const fn resolve_interaction_signature(
      signature_override: Option<InteractionSignature>,
      ripple_override: Option<bool>,
      scope: Option<&NorelScope>,
      feedback: &FeedbackSpec,
  ) -> InteractionSignature;
  ```
- **4 大签名零路径、零常驻裁剪、0.00% 静止 CPU 实现规格**：
  1. **`MechanicalCrisp`（Precision）**：
     - 瞬态 `hover` 背景微亮（`hover_opacity: 0.06`）+ 锐利 `1px` 外框（`hover`: `primary @ 0.45`；`active`: `primary @ 0.85`）；
     - 零 `canvas` 动画帧、零波纹、零缩放、零光晕。
  2. **`ElasticRipple`（Tonal）**：
     - 点击原点 Ink Ripple（`backend-gpui-fast` 仅在 `!snapshots.is_empty()` 时临时挂圆角裁剪；`backend-gpui-pre` 走严格内含 SDF `compute_ripple_quad`）；
     - 叠加解析式欠阻尼按压微缩回弹（`PressSpringStore` + `preset.motion.spring_control`）：在 `on_mouse_down` / `on_mouse_up` / `on_mouse_up_out` 仅更新目标并触发 `cx.notify()` + `window.refresh()`，在 `canvas` prepaint 步进弹簧并在收敛后立即停帧；以 GPU SDF 内缩压痕环 + 轻微色调加深表达按压微缩回弹，**零 Taffy 布局抖动**。
  3. **`InkCrossFade`（Paper）**：
     - 柔和暖墨淡洗（`hover_opacity: 0.05`, `pressed_opacity: 0.09`）+ Keyed `InkRevealState` 驱动的底部 `2px` 居中暖墨下划线（宽度从 `28%` 丝滑延展至 `100%`，透明度按临界阻尼/平滑曲线 `180ms` 淡入淡出，单个 `fill` Quad 绘制）；收敛/失焦/减弱动效后立刻停帧（0.00% CPU）。
  4. **`SpecularSpotlight`（Atmosphere — Fluent Reveal Glow）**：
     - Keyed `SpotlightState { bounds, hovered, cursor_local }`；仅在 `signature == SpecularSpotlight` 时绑定 `on_hover` 与 `on_mouse_move`；
     - `on_mouse_move` 检查 `window.is_window_active()` 且光标位移 `>= 0.75px` 时更新 `cursor_local` 并调用 `cx.notify()` + `window.refresh()`；**严禁调用 `request_animation_frame()`**，鼠标停稳或离开后立刻 0 帧（严格 `0.00%` 静止 CPU！）；
     - **纯 GPU SDF 同心软光斑 + 近光标边框点亮**（`compute_spotlight_rings` & `compute_rim_highlights`，全单测覆盖）：
       * 解除 `compute_ripple_quad` 的 `backend-gpui-pre` 条件编译限制，在双后端均可用；
       * 对 4 层同心半径 `r * [1.00, 0.72, 0.48, 0.26]` 分别调用 `compute_ripple_quad(w, h, radii, cx, cy, r_i)` 绘制柔和径向光池（权重 `[0.22, 0.26, 0.30, 0.28] * spotlight_alpha`）——**无需 `FastRoundedClip`，双后端零圆角溢出、零 `paint_path`**；
       * 计算距光标最近的顶/底/左/右 `1px` 边框亮段（按 `exp(-dist_edge / (0.65 * r))` 衰减，严格裁剪在圆角弧之间）+ 低透明周界微亮，还原原生 Fluent Reveal 质感；
       * 开启 `cx.reduce_motion()` 时不追踪光标移动，仅在 hover 时绘制静态柔和边框微亮。

### 3.3 `NorelSwitch`（`switch.rs` + `switch_physics.rs`）
- 新增公开 API（保留 `.elastic(bool)`、既有 `compute_thumb_metrics` 与 `resolve_elastic_switch` 兼容）：
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct SwitchGeometry {
      pub track_w: f32,
      pub track_h: f32,
      pub track_radius: f32,
      pub border_w: f32,
      pub thumb_radius: f32,
  }

  #[must_use]
  pub const fn switch_geometry(style: SwitchStyle) -> SwitchGeometry;

  #[must_use]
  pub const fn resolve_switch_style(
      style_override: Option<SwitchStyle>,
      elastic_override: Option<bool>,
      scope: Option<&NorelScope>,
      preset: &DesignPreset,
  ) -> SwitchStyle;

  #[must_use]
  pub fn compute_thumb_metrics_for_style(state: SpringState, style: SwitchStyle) -> SwitchThumbMetrics;

  impl NorelSwitch {
      #[must_use]
      pub fn switch_style(mut self, style: SwitchStyle) -> Self;
  }
  ```
- **4 种精确几何与渲染**：
  1. `MechanicalCompact`（Precision）：`34×18px`、`track_radius: 4.0`、`border: 1.0`、`12×12px` 滑块（`thumb_radius: 2.5`）、临界阻尼 `130ms ζ=1.0`。
  2. `MaterialElastic`（Tonal）：`52×30px`、`track_radius: 999.0`、`border: 2.0`、弹性 `16->23px` + 速度耦合拉伸（上限 `+6px`）+ `IconName::Check`、`280ms ζ=0.80`。
  3. `EditorialInk`（Paper）：`40×22px`、`track_radius: 999.0`、`border: 1.5` 镂空暖墨轨道（开态仅 `accent @ 0.12` 轻洗 + `1.5px` `accent` 描边）、`12->14px` 实心圆墨点、`210ms ζ=1.0`。
  4. `FrostedGlass`（Atmosphere）：`44×24px`、`track_radius: 999.0`、`border: 1.0` 雾面玻璃轨道 + `1px` 顶部高光棱 + `16px` 珠光亮色滑块（开态带柔和 `accent` 光晕 `BoxShadow`）、`200ms ζ=0.90`。

### 3.4 NEW `NorelButton`（`foundation/norel-ui/src/button.rs`）
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelButtonVariant {
    Primary,
    #[default]
    Secondary,
    Outline,
    Ghost,
    Danger,
    Success,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelButtonSize {
    XSmall,
    Small,
    #[default]
    Auto, // follows preset.style.density / spacing.control_height
    Medium,
    Large,
}

#[derive(IntoElement)]
pub struct NorelButton { /* private */ }

impl NorelButton {
    #[must_use] pub fn new(id: impl Into<ElementId>) -> Self;
    #[must_use] pub fn label(self, label: impl Into<SharedString>) -> Self;
    #[must_use] pub fn stable_label(
        self,
        label: impl Into<SharedString>,
        candidates: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self;
    #[must_use] pub fn icon(self, icon: IconName) -> Self;
    #[must_use] pub fn trailing_icon(self, icon: IconName) -> Self;
    #[must_use] pub fn variant(self, variant: NorelButtonVariant) -> Self;
    #[must_use] pub fn primary(self) -> Self;
    #[must_use] pub fn secondary(self) -> Self;
    #[must_use] pub fn outline(self) -> Self;
    #[must_use] pub fn ghost(self) -> Self;
    #[must_use] pub fn danger(self) -> Self;
    #[must_use] pub fn success(self) -> Self;
    #[must_use] pub fn warning(self) -> Self;
    #[must_use] pub fn size(self, size: NorelButtonSize) -> Self;
    #[must_use] pub fn xsmall(self) -> Self;
    #[must_use] pub fn small(self) -> Self;
    #[must_use] pub fn medium(self) -> Self;
    #[must_use] pub fn large(self) -> Self;
    #[must_use] pub fn button_style(self, style: ButtonStyle) -> Self;
    #[must_use] pub fn disabled(self, disabled: bool) -> Self;
    #[must_use] pub fn selected(self, selected: bool) -> Self;
    #[must_use] pub fn scope(self, scope: NorelScope) -> Self;
    #[must_use] pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}
// impl ParentElement, Styled, RenderOnce
```
- 内部自动复用 `NorelFeedbackLayer`（匹配 `ButtonStyle` 对应的默认 `InteractionSignature`：`SharpOutlined -> MechanicalCrisp`, `TonalPill -> ElasticRipple`, `InkStamp -> InkCrossFade`, `FrostedGlass -> SpecularSpotlight`，同时允许 `NorelScope` 覆写），并在 `FrostedGlass` 下叠加弯曲 `1px` 顶部高光棱（`div().absolute().inset_0().rounded(r).border_t_1().border_color(specular)`，零指针拦截）；支持键盘 `FocusHandle` 焦点环与 `Enter`/`Space` 触发。

### 3.5 NEW `NorelInputFrame`（`foundation/norel-ui/src/input_frame.rs`）
```rust
#[derive(IntoElement)]
pub struct NorelInputFrame { /* private */ }

impl NorelInputFrame {
    #[must_use] pub fn new(state: &Entity<InputState>) -> Self;
    #[must_use] pub fn size(self, size: Size) -> Self;
    #[must_use] pub fn xsmall(self) -> Self;
    #[must_use] pub fn small(self) -> Self;
    #[must_use] pub fn medium(self) -> Self;
    #[must_use] pub fn large(self) -> Self;
    #[must_use] pub fn prefix(self, prefix: impl IntoElement) -> Self;
    #[must_use] pub fn suffix(self, suffix: impl IntoElement) -> Self;
    #[must_use] pub fn cleanable(self, cleanable: bool) -> Self;
    #[must_use] pub fn disabled(self, disabled: bool) -> Self;
    #[must_use] pub fn readonly(self, readonly: bool) -> Self;
    #[must_use] pub fn input_style(self, style: InputStyle) -> Self;
    #[must_use] pub fn scope(self, scope: NorelScope) -> Self;
}
// impl Styled, RenderOnce
```
- 内部挂载真实上游 `Input::new(&self.state).appearance(false).bordered(false).focus_bordered(false)`（100% 保留中英文 IME、选区、撤销、右键菜单与清除按钮），并读取 `state.read(cx).focus_handle(cx).is_focused(window)` 驱动 4 种外框形态：
  * `CrispBox`：`4px` 圆角、`1px` 细边（聚焦变 `primary`）、下沉底 `surface_container_lowest`；
  * `FilledPill`：`999px` 胶囊、色调底 `surface_container_high`、`2px` 透明占位边框（聚焦变 `primary`，零 `1px` 跳动）；
  * `UnderlineRule`：**零顶/左/右边、零填充盒**、`rounded(0)`、静息 `border_b_1 + pb(1px)`（`outline`）→ 聚焦 `border_b_2 + pb(0px)`（`primary`，严格 `0.0px` 垂直抖动）；
  * `GlassField`：`10px` 毛玻璃凹槽（`active_surface_bg(SurfaceLevel::Low, cx)`）、细外框 + `1px` 弯曲顶部高光微泽，聚焦高亮 `primary`。

### 3.6 `NorelSurface`（`surface.rs`）
- 新增实例方法：`pub fn card_style(mut self, style: CardStyle) -> Self`、`pub fn specular_rim(mut self, enabled: bool) -> Self`；
- 卡片样式解析优先级：`instance.card_style -> scope.card_style -> scope.surface_policy 映射 -> preset.style.card_style`；
- 4 种 `CardStyle` 渲染：
  * `HairlineBox`：四边 `1px` `outline_variant`，`6px` 圆角，无阴影；
  * `BorderlessTonal`：无边框，`20px` 圆角，`Subtle` 阴影；
  * `EditorialRule`：**去盒化**：无左右边框，仅 `border_t_1().border_b_1().border_color(outline_variant)`、`2px` 圆角、极浅暖纸洗（`surface.blend(surfaces.at(level), 0.35)` 全实色 `a=255`），无阴影；
  * `SpecularGlass`：`relative()`、`active_surface_bg(level, cx)`、`14px` 圆角、`border_1` 细外框 + `Subtle` 扩散阴影 + 弯曲 `1px` 顶部高光棱子层（当 `style.specular_rim_alpha > 0.0` 且未禁用时渲染，在 Mica 与 `Opaque` 降级下均清晰可见！）。

### 3.7 `NorelNavRail`（`nav_rail.rs` + `nav_rail_items.rs` + `nav_rail_motion.rs` + NEW `nav_rail_styles.rs`）
- 彻底消除硬编码 `COLLAPSED_SIDEBAR_WIDTH`，统一读取 `style.spacing.nav_rail_width`；
- 4 种 `NavStyle` 全布局驱动渲染与平滑过渡：
  1. `ExpandedSidebar`（Precision）：`196px`/`52px`、`1px` 右分隔线、`28px` 紧凑行、`4px` 圆角、`2px` 锐利左侧指示条；
  2. `TonalNavRail`（Tonal）：`80px` 无框垂直轨道、`999px` 弹簧胶囊指示器；
  3. `EditorialNav`（Paper）：`212px`/`52px` 静谧无框目录列（`SurfaceLevel::Canvas` 同色底 + 极淡 `1px` 右竖细线），衬线分组标题，`34px` 宽松行，**激活项零填充背景盒**——仅以衬线/Semibold 深墨字 + 左侧 `2px` 暖色书签刻痕 + 文字下方 `1px` 暖墨下划线标示；
  4. `FloatingGlassRail`（Atmosphere）：`204px`/`56px` 透明 Mica 透气轨道（`chrome` 16% 透明，`8px` 左侧/上下浮空内缩），激活项为 `10px` 毛玻璃胶囊（含 `1px` 弯曲顶部高光棱 + 柔和阴影），未选中项套 `NorelFeedbackLayer` 获得真实光标聚光灯悬停！

### 3.8 `NorelTitlebar`（`titlebar.rs`）
- 依据 `preset.style.shell_layout` 与 `use_serif_headings` 渲染 4 种截然不同的顶栏：
  1. `DockedGrid`（Precision）：`32px` 紧凑技术栏、`1px` 底边线、`12px` 无衬线粗体标题、`40px` 紧凑窗口按钮；
  2. `TonalBlocks`（Tonal）：`42px` 无框色调带、`13.5px` 标题；
  3. `EditorialCanvas`（Paper）：`44px` 纸面同色编辑部报头、**`15px` 衬线标题（`norel_serif_font(cx)`）**、`1px` 暖墨底线；
  4. `FloatingIsland`（Atmosphere）：`40px` Mica 透气透明顶栏（`active_surface_bg(SurfaceLevel::Low, cx)`），**无硬底线**（自然衔接下方 `8px` 浮空玻璃主岛）。

### 3.9 `foundation/norel-ui/src/lib.rs` 导出增补
新增模块：`pub mod button;`、`mod feedback_effects;`、`pub mod input_frame;`、`mod nav_rail_styles;`、`mod theme_fonts;`。  
新增顶层 `pub use`：
- `button::{NorelButton, NorelButtonSize, NorelButtonVariant}`
- `feedback::resolve_interaction_signature`
- `input_frame::NorelInputFrame`
- `switch::{SwitchGeometry, compute_thumb_metrics_for_style, resolve_switch_style, switch_geometry}`
- `theme_bridge::{active_heading_font, active_island_bg, norel_serif_font}`

---

## 4. 契约三：`apps/norel-studio` 空间壳层与全页面示范升级

1. **`StudioShell`（`studio_shell/mod.rs`, `chrome.rs`, `stage.rs`, `palette.rs`）**：
   - `StudioShell::render` 按 `preset.style.shell_layout` 构建 4 种空间拓扑：
     * `DockedGrid`：`0px` 缝全停靠三栏；
     * `TonalBlocks`：外层 `SurfaceLevel::Low` 无框色调基底 + 左上 `20px` 圆角主画布分区 + 无框 Inspector；
     * `EditorialCanvas`：温纸统一画布 + `EditorialNav` + 居中 `max_w(px(820.0))` 编辑部阅读栏 + 静谧细线 Inspector；
     * `FloatingIsland`：外层 Mica 透气底床（`Canvas` 24% / Opaque 深矿石 `#10141D` 或冷雾 `#E7EDF5`），中栏主体区包裹在 **`8px` 浮空圆角玻璃主岛**（`< 800px` 自动收窄至 `4px` 保 `720×520` 零裁剪；`rounded(px(14.0))`、`active_island_bg(cx)`、`1px` 外框 + `1px` 弯曲顶部高光棱 + `Subtle` 扩散阴影），右侧配套**浮空圆角玻璃 Inspector 岛**！
   - `chrome.rs`：标题栏 4 预设切换条随语言变身（Precision 锐角分段 / Tonal 胶囊 / Paper 衬线底线页签 / Atmosphere 毛玻璃高光胶囊）；标题栏操作按钮全面采用 `NorelButton`；导航折叠按钮按 `preset.interaction.nav_style.supports_collapse()` 显隐。
   - 侧栏过滤框（`mod.rs`）与 Inspector Custom Hex 输入框（`seed_section.rs`）改用 `NorelInputFrame`。
2. **`theme_ext.rs`**：
   - `render_page_header` 返回 `PageHeader`（`#[derive(IntoElement)]` + `RenderOnce`），签名保持 `(title, subtitle, preset)` 零破坏：在 `Paper` 自动以 `norel_serif_font(cx)` 渲染大号衬线标题 + 底部暖墨细线；
   - `render_section_label` 返回 `SectionLabel`（`#[derive(IntoElement)]` + `Styled` + `RenderOnce`），自动随 4 预设切换排版风格。
3. **Inspector（`inspector/mod.rs`, `seed_section.rs`）**：
   - 外壳匹配 `ShellLayoutKind`（Atmosphere 为浮空圆角高光玻璃岛；Paper 为静谧纸面 + 衬线 `"Inspector"` 标题；Tonal 为无框色调区；Precision 为 `1px` 停靠栏）；
   - `render_segmented_row` 按 4 语言变形（Precision 4px 细框 / Tonal 胶囊 / Paper **无底框 + 底部 2px 暖墨线** / Atmosphere 10px 毛玻璃高光胶囊）；底部 Reset 与顶部 Close 使用 `NorelButton`。
4. **核心示范页全面升级**：
   - **`Controls & Inputs`（`controls.rs`, `controls_primitives.rs`）**：所有示范按钮改用 `NorelButton` + 增加 4 种 `ButtonStyle` 并排展示条；单行文本输入改用 `NorelInputFrame`（含实时 `InputStyle` 说明）；`NorelSwitch` 与 `NorelFeedbackLayer` 实时标注当前 4 态样式与交互签名。
   - **`Motion & Feedback`（`motion.rs`, `motion_specs.rs`）**：升级为 **4-Signature 交互实验室**（默认预设垫 + `MechanicalCrisp` / `ElasticRipple` / `InkCrossFade` / `SpecularSpotlight` 四联并排真机体验 + 非对称圆角水波纹验证）与 **4-Style 开关实验室**（4 种 `SwitchStyle` 并排可点）。
   - **`Styles & Materials`（`materials.rs`, `materials_alpha.rs`）**：4 预设对比卡各自按真实 `CardStyle` + `ButtonStyle` + 衬线/顶部高光棱独立渲染；`materials_alpha.rs` 并排呈现 4 种 `CardStyle` 范式，并将不透明度阶梯更新为 6 级（`Chrome 16%`, `Canvas 24%`, `Island 42%`, `Card 58%`, `Elevated 78%`, `Specular Rim 22%`），Backdrop 选择栏采用 `NorelButton`。
   - **`Typography & Density`（`typography.rs`）**：`Paper` 模式下 `Heading`/`Subheading` 示例行以 `norel_serif_font(cx)` 真实渲染，并在卡片中展示 `Heading Serif Font` 与 `Island Gap`。

---

## 5. Wave 2 分阶段并行实施计划与严格文件所有权矩阵

> **铁律**：同一阶段内并行 Worker 的可写文件集合**严格零交集**；所有新增文件均须控制在 `<= 450` 行，所有函数 `<= 100` 行。

### 依赖流水线
```text
Wave 2A: design-diff (foundation/norel-design)
   ↓ (cargo test -p norel-design 全绿后解锁)
Wave 2B: ui-interaction || ui-chrome (foundation/norel-ui，严格文件零交集)
   ↓ (双后端 cargo check/test -p norel-ui 全绿后解锁)
Wave 2C: studio-diff (apps/norel-studio)
   ↓ (全工作区双后端构建 + clippy + 单测全绿后解锁)
Wave 3:  verifier-diff (静态门禁 + 4 预设真机同页对比截图 + 720×520 + 静止 0.00% CPU / 内存 / 0 孤儿验收)
```

### 严格文件所有权矩阵

| 阶段 & Worker | 独占可写文件清单（严禁越界编辑） | 交付与验证门禁 |
| --- | --- | --- |
| **Wave 2A** `design-diff` | `foundation/norel-design/src/spec/differentiation.rs` (NEW)<br>`foundation/norel-design/src/spec/{mod.rs, style.rs, behavior.rs, backdrop_alpha.rs}`<br>`foundation/norel-design/src/pal/fonts.rs`<br>`foundation/norel-design/src/preset/{mod.rs, precision.rs, tonal.rs, paper.rs, atmosphere.rs, tests.rs, tests_wcag.rs}`<br>`foundation/norel-design/src/lib.rs` | `cargo test -p norel-design` + `cargo clippy -p norel-design --all-targets -- -D warnings` 全绿；120 WCAG 组合 + 透气 Mica/Acrylic `composite_over`（Dark `#161922..#383E4A` / Light `#D6DCE6..#F6F8FB` + 极端边界）+ Opaque 降级证明全绿。 |
| **Wave 2B-1** `ui-interaction` | `foundation/norel-ui/src/feedback.rs`<br>`foundation/norel-ui/src/feedback_geom.rs`<br>`foundation/norel-ui/src/feedback_geom_tests.rs`<br>`foundation/norel-ui/src/feedback_effects.rs` (NEW)<br>`foundation/norel-ui/src/switch.rs`<br>`foundation/norel-ui/src/switch_physics.rs`<br>`foundation/norel-ui/src/button.rs` (NEW) | 实现 4 签名 `NorelFeedbackLayer`（含 `SpecularSpotlight` 同心 SDF + 边框亮段、`ElasticRipple` 弹簧微压、`InkCrossFade` 底墨线）、4 形态 `NorelSwitch` 与 `NorelButton`；写入完成后立即 `@ui-chrome` 联调 `lib.rs` 并由双方共同验证单测全绿。**严禁编辑 `lib.rs`！** |
| **Wave 2B-2** `ui-chrome` | `foundation/norel-ui/src/theme_fonts.rs` (NEW)<br>`foundation/norel-ui/src/theme_bridge.rs`<br>`foundation/norel-ui/src/surface.rs`<br>`foundation/norel-ui/src/input_frame.rs` (NEW)<br>`foundation/norel-ui/src/titlebar.rs`<br>`foundation/norel-ui/src/nav_rail.rs`<br>`foundation/norel-ui/src/nav_rail_items.rs`<br>`foundation/norel-ui/src/nav_rail_motion.rs`<br>`foundation/norel-ui/src/nav_rail_styles.rs` (NEW)<br>`foundation/norel-ui/src/lib.rs` *(唯一拥有者)* | 实现零枚举 `norel_serif_font`、4 形态 `NorelSurface`、`NorelInputFrame`、4 形态 `NorelTitlebar`、4 形态 `NorelNavRail`；待 `@ui-interaction` 落盘 `button.rs` & `feedback_effects.rs` 后接入 `lib.rs`，并跑通双后端 `cargo check/test -p norel-ui`（`backend-gpui-fast` & `backend-gpui-pre`）+ `clippy -D warnings`。 |
| **Wave 2C** `studio-diff` | `apps/norel-studio/src/theme_ext.rs`<br>`apps/norel-studio/src/studio_shell/{mod.rs, chrome.rs, stage.rs, palette.rs, actions.rs}`<br>`apps/norel-studio/src/inspector/{mod.rs, seed_section.rs}`<br>`apps/norel-studio/src/pages/mod.rs`<br>`apps/norel-studio/src/pages/components/{controls.rs, controls_primitives.rs}`<br>`apps/norel-studio/src/pages/foundations/{motion.rs, motion_specs.rs, materials.rs, materials_alpha.rs, typography.rs}` | 实现 4 种 `ShellLayoutKind` 空间拓扑（含 `FloatingIsland` 浮空圆角玻璃主岛与副岛）、全页衬线标题/去盒卡片/下划线输入框/自适应按钮升级；跑通全工作区双后端 `cargo check` / `clippy -D warnings` / `cargo test --workspace`。 |
| **Wave 3** `verifier-diff` | 只读审计 + 运行时真机验收（不修改 Rust 源码；如有问题直接回报对应 Worker 修复） | 执行下方 §6 全量 4 预设并排验收清单并输出完整报告。 |

---

## 6. Wave 3 (`verifier-diff`) 四预设并排视觉与工程验收清单

1. **双后端编译、单测与静态红线门禁**：
   - `cargo check --workspace --all-targets`（`backend-gpui-fast`）与 `cargo check -p norel-ui -p norel-studio --all-targets --no-default-features --features backend-gpui-pre` 全绿；
   - `cargo clippy --workspace --all-targets -- -D warnings` 0 警告；
   - `cargo test --workspace`（双后端）全部通过（含 WCAG 120+ 组合、透气 Mica/Acrylic `composite_over`、4 种 `SwitchStyle` 物理、聚光灯 SDF 内含与高光段单测）；
   - 静态扫描确认：`0` `unsafe`、`0` 非测试 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()`、`0` `syntect`、`0` `paint_path`、`0` 常驻 `FastRoundedClip`、`0` Windows/macOS `all_font_names()`、**全仓库每个 `.rs` 文件 `<= 450` 行、每个函数 `<= 100` 行**。
2. **四预设同页并排真机截图核验（`1200×760`，Windows 11 真机）**：
   - **`--page controls` × 4 预设 + Atmosphere Opaque 回退（共 5 张）**：
     * `Precision`（Dark）：`32px` 紧凑顶栏、`196px` 停靠侧栏+`2px` 锐条、`4px` 锐边按钮、`4px` 细框输入框、`34×18` 矩形机械开关、`6px` 四边细线卡片；
     * `Tonal`（Dark）：`42px` 无框顶栏、`80px` 居中图标轨道+胶囊、`999px` 胶囊按钮与填充胶囊输入框、`52×30` 弹性对勾开关、`20px` 无框色调卡片；
     * `Paper`（Light）：`44px` **Georgia 衬线**报头、无框 `212px` TOC（**零填充选框** + `2px` 暖书签刻痕与底墨线）、**衬线页标题**、**去盒化上下横线卡片**、**仅底边横线输入框**、镂空 `40×22` 暖墨开关、`InkStamp` 按钮；
     * `Atmosphere`（Dark + Mica）：`40px` 透明透气顶栏、可见桌面壁纸色温透出的 `FloatingGlassRail` + `8px` **浮空圆角 `14px` 玻璃主岛与 Inspector 岛** + 清晰 `1px` 顶部高光棱 + 扩散阴影、`FrostedGlass` 按钮、`GlassField` 输入框、`44×24` 珠光玻璃开关；
     * `Atmosphere`（Dark + `--backdrop opaque`）：深矿石蓝灰底床 `#10141D` + 抬升圆角玻璃岛 `#171C27` + `1px` 顶部高光棱与阴影，即便降级仍一眼可辨为浮空玻璃岛。
   - **`--page motion` × 4 预设 + 真实鼠标悬停 `SpecularSpotlight` 截帧**：验证 4 种交互签名垫与 4 种开关同屏清晰差异，鼠标停在聚光灯垫上可见清晰径向柔光与近光标边框高光点亮。
   - **`--page materials`（`atmosphere` & `paper`）与 `--page typography`（`paper`）**：验证 4 预设对比卡各自呈现真实独立语言、6 级透气 Alpha 阶梯与 Paper 衬线字体栈。
3. **窄窗与低功耗硬门禁**：
   - **`720×520` × 4 预设**：全部 `0px` 裁剪；`ExpandedSidebar` / `EditorialNav` / `FloatingGlassRail` 均正常收折，`FloatingIsland` 浮空边距平稳；
   - **静止稳态 `0.00%` CPU**（分别在点击 `ElasticRipple` 结束、悬停 `SpecularSpotlight` 静止 3 秒及移出、切换 `NorelSwitch` 结束、`InkCrossFade` 移出后实测确认）；
   - 独显 `Private WS <= 30 MiB`（集显 UMA 记录 `DXGI Adapter[0]` 对照口径）；关闭窗口后 `0` 孤儿进程。
