# Slice 4 核心接口冻结契约：Agent-Native 组件注册表 + `norel.toml` 设计契约、8 语言键盘/AccessKit 无障碍与第 7/8 套设计语言（Single Source of Truth）

> **状态**：已冻结（2026-12-08，Slice 4 架构定稿，`design-arch-opus`）  
> **适用范围**：`foundation/norel-design/**`、`foundation/norel-ui/**`、`apps/norel-studio/**`、`docs/examples/**`、`docs/agent/**`  
> **上位规范**：[ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1 §1–§5）、[BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[slice3-superset-contracts.md](slice3-superset-contracts.md)  
> **地面真相**：board `#152`（`scout-s4` 行号级审计：双后端焦点/AccessKit 100% API 对等、11 控件缺口清单、导出清单、行预算与 blast-radius）。本契约中所有行数均来自 `#152` 或 2026-12-08 实测。  
> **核心目标**：(4C) 新增两套在结构/字体/表面/阴影/动效上真正异质的语言 **`Terminal`** 与 **`Ceramic`**（6 → 8），并让 8 套语言拥有统一而各具气质的**仅键盘可见**焦点环与完整键盘导航 + AccessKit 语义；(4A) 在零新 crate、零新外部依赖前提下，为编码 Agent 提供**机器可读组件注册表**与可校验的 **`norel.toml` 项目设计契约**，并在 Studio 右侧抽屉中以 `Code & Contract` 面板实时呈现。

---

## 0. 全局红线与行控预算（不可突破）

1. 继承 Slice 3 §0 全部红线：`#![forbid(unsafe_code)]`；非测试代码零 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()`；`clippy -D warnings` 0 警告；双后端（`backend-gpui-fast` 默认 / `backend-gpui-pre`）全靶点编译+单测全绿；`0` `syntect`、`0` AGPL/GPL/LGPL/SSPL；`foundation/norel-ui/src/` 非测试代码 **`0` 处 `PresetId::*`**；除 `backend.rs`/`lib.rs` 外 **`0` 处 `#[cfg(feature = "backend-gpui-*")]`**（`#152`：焦点/AccessKit API 双后端 100% 对等，**不新增任何 cfg 分支**）。
2. **依赖红线**：`foundation/norel-design/Cargo.toml` 依赖保持**恰好** `material-colors`、`serde`、`serde_json` 三项（禁止引入 `toml`/`regex`/任何新 crate）；`norel-ui` 禁止直接依赖 `accesskit`，一律经 `gpui_kit::{Role, Toggled, Orientation, AccessibleAction}` 与 `gpui_kit::base::A11yDisabledExt` 使用。
3. **规模**：单文件 `<= 450` 行、单函数 `<= 100` 行。**禁止通过新增差异化枚举变体扩张 blast radius**：`ShellLayoutKind`/`CardStyle`/`ButtonStyle`/`InputStyle`/`SwitchStyle`/`NavStyle`/`InteractionSignature`/`BorderStyle` 在 Slice 4 **零新变体**（`#152`：会命中 ~45 个穷举 match、其中 12 个文件已 425–449 L）。Slice 4 仅允许以下**外科式**扩展：
   - `PresetId` +2（`Terminal`, `Ceramic`）、`SeedColor` +2（`Phosphor`, `Celadon`）；
   - `ShadowElevation` +1（`SoftSculpted`，穷举 match 仅 `theme_bridge.rs` 一处，迁入新 `theme_shadows.rs`）；
   - `StyleSpec` +1 正交布尔轴 `use_mono_ui`（`#[serde(default)]`）；`NorelScope` +1 `use_mono_ui: Option<bool>`。
4. **强制先行拆分（"测试外移"模式，复用仓库既有 `#[cfg(test)] #[path = "x_tests.rs"] mod tests;` 约定，见 `feedback_geom.rs:415`）**——由各文件的 owner 在**动任何业务行之前**完成：

| 文件 | 现行数 | 测试起始行 | 外移目标（NEW） | 外移后约 | Owner |
| --- | --- | --- | --- | --- | --- |
| `norel-ui/src/theme_bridge.rs` | 449 | 319 | `theme_bridge_tests.rs` | ~320 | `ui-styles-s4` |
| `norel-ui/src/surface_style.rs` | 425 | 324 | `surface_style_tests.rs` | ~325 | `ui-styles-s4` |
| `norel-ui/src/button_style.rs` | 444 | 358 | `button_style_tests.rs` | ~358 | `ui-a11y-controls-s4` |
| `norel-ui/src/feedback.rs` | 449 | 407 | `feedback_tests.rs` | ~407 | `ui-a11y-controls-s4` |
| `norel-ui/src/form_controls.rs` | 447 | 387 | `form_controls_tests.rs` | ~387 | `ui-a11y-controls-s4` |
| `norel-ui/src/segmented.rs` | 440 | 420 | `segmented_tests.rs` | ~420 | `ui-a11y-nav-s4` |
| `norel-ui/src/tabs.rs` | 448 | 428 | `tabs_tests.rs` | ~428 | `ui-a11y-nav-s4` |
| `norel-ui/src/nav_rail.rs` | 448 | 405 | `nav_rail_tests.rs` | ~405 | `ui-a11y-nav-s4` |
| `norel-design/src/spec/style.rs` | 436 | — | `ShadowElevation` 迁入 `spec/elevation.rs` | ~418 | `design-presets-s4` |
| `norel-design/src/preset/mod.rs` | 408 | — | `SeedColor` 迁入 `preset/seed.rs` | ~370 | `design-presets-s4` |
| `apps/norel-studio/src/commands.rs` | 408 | — | `PRESET_COMMAND_ENTRIES` 迁入 `commands_presets.rs` | ~360 | `studio-drawer-s4` |

   `button.rs`（447 L，无测试模块）：用 `a11y_focus` 助手替换 `L396-405` 自绘焦点环（约 −8 L）；若仍超限，将 `button.rs` 中绘制叠层助手（`specular_rim`/keycap lip 叠层 `L355-405` 区段）迁入 `button_style.rs`（外移测试后有 ~90 L 余量）。`titlebar.rs`（447 L）、`nav_rail_items.rs`/`nav_rail_styles.rs`/`nav_rail_hardware_swiss.rs`（427–430 L）在 Slice 4 只允许**等行替换**或借助 `a11y_focus` 单行扩展方法，净增 `<= +12 L`。

---

## 1. 支柱一（4C 美学）：第 7/8 套设计语言 `Terminal` 与 `Ceramic`

### 1.1 设计意图与差异化矩阵（非换色）

- **#7 `Terminal` — 单色等宽指令工作室（Monospace Command Studio）**：现代开发者仪器气质，无 CRT 噪点。**全部 UI 文本（标签/标题/导航/按钮/徽章/Tab）等宽渲染**；中性色由种子色相以极低彩度"磷光着色"（Phosphor 种子下为深黑曜磷光板岩，Cobalt 种子下为蓝钢板岩——语言随强调色同调）；`0–2px` 微倒角；`1px` 结构化框线；**反白（reverse-video）选中行**的编号索引导航 `01 02 03`；近乎瞬时的机械反馈；正方"块光标"式胶囊（`pill = 2px`，开关/头像/状态点呈方块）。
- **#8 `Ceramic` — 雕塑感柔光陶瓷（Muji × Apple 工艺）**：温润哑光釉面，暖石器桌面上静置的瓷片岛屿（`FloatingIsland` 不透明岛屿 + 暖色岛间隙）；**新 `ShadowElevation::SoftSculpted`**（双层暖色柔影 + 顶缘内嵌釉光高光）；`16px` 卡片 / `12px` 按钮的"卵石"圆角；按下下沉 `1.5px` 的**施釉键帽**按钮与**压印凹井**输入框；`Comfortable` 呼吸感节奏；人文无衬线（OS UI 字体，非 Paper 的衬线）；轻微欠阻尼的陶瓷弹簧。默认强调色 **Celadon 青瓷**（冷青釉 × 暖胎，经典宋瓷配色）。

| 轴 | Precision | Tonal | Paper | Atmosphere | Tactile | Swiss | **Terminal** | **Ceramic** |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ShellLayoutKind` | DockedGrid | TonalBlocks | EditorialCanvas | FloatingIsland | HardwareChassis | SwissGrid | **DockedGrid** | **FloatingIsland**（不透明） |
| `NavStyle` | ExpandedSidebar | TonalNavRail | EditorialNav | FloatingGlassRail | HardwareRail | GridIndex | **GridIndex**（反白 + 等宽编号） | **TonalNavRail** |
| `CardStyle` | HairlineBox | BorderlessTonal | EditorialRule | SpecularGlass | BeveledChassis | HardOffsetCard | **HairlineBox** | **BorderlessTonal** |
| `BorderStyle` | Hairline | None | EditorialRule | Hairline | BeveledChassis | BoldInk | **Hairline**（磷光暗网格） | **Hairline**（暖色低对比釉缘） |
| `ButtonStyle` | SharpOutlined | TonalPill | InkStamp | FrostedGlass | RaisedKeycap | HardOffsetBlock | **SharpOutlined** @2px | **RaisedKeycap** @12px（施釉键帽） |
| `InputStyle` | CrispBox | FilledPill | UnderlineRule | GlassField | RecessedWell | BoldGridBox | **CrispBox** | **RecessedWell**（压印凹井） |
| `SwitchStyle` | MechanicalCompact | MaterialElastic | EditorialInk | FrostedGlass | HardwareRocker | BrutalistToggle | **MechanicalCompact**（方块拇指） | **MaterialElastic**（卵石拇指） |
| `InteractionSignature` | MechanicalCrisp | ElasticRipple | InkCrossFade | SpecularSpotlight | PhysicalDetent | HardOffsetPress | **MechanicalCrisp** | **PhysicalDetent**（柔化） |
| `card_shadow` / `overlay_shadow` | — | Subtle | — | — | Subtle/Medium | HardOffset | **None / Medium** | **SoftSculpted / SoftSculpted** |
| `use_mono_ui` | false | false | false | false | false | false | **true** | false |
| `use_serif_headings` | false | false | true | false | false | false | false | false |
| 默认 Density / Mode / Seed | Compact/Dark/Cobalt | Std/Dark/Indigo | Comf/Light/Terracotta | Std/Dark/Sage | Std/Light/Signal | Std/Light/Rose | **Compact/Dark/Phosphor** | **Comfortable/Light/Celadon** |
| 焦点环 `FocusRingKind`（§2.1） | CrispPerimeter | SoftOffset | EditorialInk | LuminousHalo | HardwareLock | InkDouble | **CrispPerimeter** | **SoftOffset** |

> 差异化来源：`Terminal` = 全等宽字体轴 + 色相着色中性板 + 0/2px + 反白索引导航 + 方块胶囊 + 瞬时动效；`Ceramic` = 新阴影物理 + 不透明浮岛 + 施釉键帽/压印井跨语言新组合 + 暖石器材质 + 欠阻尼弹簧。二者均**零差异化枚举新变体**。

### 1.2 `norel-design` 类型改动（精确签名）

1. **`preset/seed.rs`（NEW，`<= 150` L）**：从 `preset/mod.rs:167-254` 原样迁出 `SeedColor` 并扩展；`preset/mod.rs` 改为 `mod seed; pub use seed::SeedColor;`（所有既有路径 `crate::preset::SeedColor` 不变）。
   ```rust
   pub enum SeedColor {
       Indigo, #[default] Cobalt, Sage, Terracotta, Rose, Signal,
       /// Emerald phosphor (`#16A34A`, Terminal default).
       Phosphor,
       /// Celadon glaze (`#2E8B7A`, Ceramic default).
       Celadon,
       Custom(RgbaColor),
   }
   impl SeedColor {
       pub const BUILTIN: [Self; 8] = [Indigo, Cobalt, Sage, Terracotta, Rose, Signal, Phosphor, Celadon];
       /// Alias of [`Self::BUILTIN`] (8 curated seeds).
       pub const ALL: [Self; 8] = Self::BUILTIN;
       // color(): Phosphor => 0x16_A3_4A, Celadon => 0x2E_8B_7A
       // label(): "Phosphor", "Celadon"; slug()/parse_str(): "phosphor", "celadon"
   }
   ```
2. **`PresetId`（`preset/mod.rs`）**：追加 `Terminal`, `Ceramic`（serde `lowercase` → `"terminal"`, `"ceramic"`）。
   - `ALL: [Self; 8] = [Precision, Tonal, Paper, Atmosphere, Tactile, Swiss, Terminal, Ceramic]`
   - `cycle`：`… Swiss -> Terminal -> Ceramic -> Precision`
   - `label`：`"Terminal"`, `"Ceramic"`；新增 `pub const fn slug(self) -> &'static str`（8 个小写 slug，与 serde 一致）
   - `description`：
     - Terminal：`"Monospace command studio, phosphor-tinted slate, 0-2px chamfers, reverse-video index nav, instant crisp feedback"`
     - Ceramic：`"Warm matte stoneware islands, sculpted soft shadows with glaze highlight, 16px pebble radii, pressed-glaze keys"`
   - `default_density`：Terminal `Compact`，Ceramic `Comfortable`；`default_seed`：`Phosphor` / `Celadon`；`default_mode`：Terminal `Dark`，Ceramic `Light`；`default_backdrop`：二者 `Opaque`；`parse_str`：`"terminal"`, `"ceramic"`。
   - `DesignPreset::resolve` 增加 `terminal::resolve_terminal` / `ceramic::resolve_ceramic`；新增便捷构造 `DesignPreset::terminal(mode: ThemeMode)`、`DesignPreset::ceramic(mode: ThemeMode)`。
3. **`preset/config.rs`**：`DesignConfig::terminal()`、`DesignConfig::ceramic()`；`to_rust_snippet` 补齐 `PresetId::Terminal/Ceramic` 与 `SeedColor::Phosphor/Celadon` 分支。
4. **`spec/elevation.rs`（NEW，`<= 90` L）**：迁出 `ShadowElevation`，`spec/style.rs` 以 `pub use crate::spec::elevation::ShadowElevation;` 保持全部既有路径：
   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
   #[serde(rename_all = "snake_case")]
   pub enum ShadowElevation {
       None, Subtle, Medium, Floating, HardOffset,
       /// Dual-layer warm ambient shadow + 1px inset top glaze highlight (`Ceramic`).
       SoftSculpted,
   }
   impl ShadowElevation {
       pub const ALL: [Self; 6] = [None, Subtle, Medium, Floating, HardOffset, SoftSculpted];
       #[must_use] pub const fn is_enabled(self) -> bool;          // !None（不变）
       #[must_use] pub const fn label(self) -> &'static str;       // "None","Subtle","Medium","Floating","Hard Offset","Soft Sculpted"
   }
   ```
5. **`StyleSpec`（`spec/style.rs`）**：在 `use_serif_headings` 之后追加
   ```rust
   /// `true` ONLY for `Terminal`: every UI label/heading/nav/button/badge/tab renders in the monospace stack.
   #[serde(default)]
   pub use_mono_ui: bool,
   ```
   6 个既有解析器的 `StyleSpec { .. }` 字面量补 `use_mono_ui: false`。
6. **`NorelScope`（`spec/scope.rs`）**：字段 `pub use_mono_ui: Option<bool>`（宏字段列表内，`from_preset` 填 `Some(s.use_mono_ui)`，`apply_to_preset` 回写 `out.style.use_mono_ui`），链式 `with_mono_ui => use_mono_ui: bool`。
7. **`DesignPresetBuilder`（`preset/builder.rs`，`<= 400` L）**：
   - 新增 `builder_opt_setter!(/// Enables or disables monospace UI typography. mono_ui, use_mono_ui: bool);` 并在 `build` 中回写；
   - **按钮圆角同步语义（新增）**：若 `.button_style(x)` 被覆写且 `.radii(..)` 未显式指定，则 `style.radius.button = x.canonical_radius_px()`（保证 Mixer 跨语言混搭视觉 100% 不变）。
8. **`ButtonStyle::canonical_radius_px`（`spec/differentiation.rs`，+~13 L → `<= 432` L）**：`SharpOutlined | InkStamp => 4.0`、`TonalPill => 999.0`、`FrostedGlass => 10.0`、`RaisedKeycap => 6.0`、`HardOffsetBlock => 0.0`（与 `norel-ui/src/button_style.rs:139-150` 现行硬编码逐值相同）。
9. **`spec/focus.rs`（NEW，`<= 170` L）**：纯 Token 焦点环规格（norel-design 内纯 Rust，供 UI 投影与契约校验共用），见 §2.1。
10. `spec/mod.rs` 与根 `lib.rs` 重导出：`ShadowElevation`（路径不变）、`FocusRingKind`、`FocusRingSpec`。

### 1.3 `Terminal` 精确 Token（`preset/terminal.rs` NEW，`<= 360` L）

**调色板构造**（`h = seed.to_hct().get_hue()`，`c = seed.to_hct().get_chroma()`，全部 `TonalPalette::from_hue_and_chroma`）：
- `n = (h, 6.0)` 中性；`nv = (h, 12.0)` 着色中性；`accent = (h, c.clamp(40.0, 72.0))`；`secondary = (h, 14.0)`；`amber = (75.0, 40.0)`（固定琥珀磷光作为第三色——经典绿/琥珀终端双磷光）。
- HCT Tone 即 L\*，对比度与色相无关 ⇒ 下表对 **8 种子 × 3 模式**恒成立（已用 WCAG 公式验算，见 §1.6）。

| 角色 | Light（工程蓝图/绿条制图纸） | Dark（深黑曜磷光板岩） | OLED |
| --- | --- | --- | --- |
| `surface` | `n.tone(96)` ≈`#F3F6F1` | `n.tone(3)` ≈`#090D0B` | `#000000` |
| `surface_container_lowest` | `#FFFFFF` | `n.tone(2)` ≈`#050806` | `#000000` |
| `surface_container_low` | `n.tone(93)` ≈`#E9EFE6`（绿条带） | `n.tone(5)` ≈`#0D1310` | `n.tone(2)` |
| `surface_container` | `n.tone(98)` ≈`#FAFCF9` | `n.tone(6)` ≈`#0F1512` | `n.tone(4)` |
| `surface_container_high` | `n.tone(91)` | `n.tone(11)` | `n.tone(8)` |
| `surface_container_highest` | `n.tone(87)` | `n.tone(16)` | `n.tone(13)` |
| `on_surface` | `nv.tone(8)` ≈`#0A1A10` | `nv.tone(94)` ≈`#D6F5E0`（磷光白） | 同 Dark |
| `on_surface_muted` | `nv.tone(33)` | `nv.tone(68)` | 同 Dark |
| `outline` | `nv.tone(29)` | `nv.tone(54)` | 同 Dark |
| `outline_variant` | `nv.tone(78)` | `nv.tone(21)`（暗网格线） | `nv.tone(18)` |
| `primary` / `on_primary` | `accent.tone(36)` / `#FFFFFF` | `accent.tone(74)` ≈`#4ADE80` / `accent.tone(10)` | 同 Dark |
| `primary_container` / `on_` | `accent.tone(90)` / `accent.tone(12)` | `accent.tone(24)` / `accent.tone(92)` | 同 Dark |
| `secondary_container` / `on_` | `secondary.tone(90)` / `secondary.tone(14)` | `secondary.tone(22)` / `secondary.tone(90)` | 同 Dark |
| `tertiary_container` / `on_` | `amber.tone(90)` / `amber.tone(14)` | `amber.tone(24)` / `amber.tone(90)` | 同 Dark |
| `danger` / `on` / `container` / `on_container` | `#B3261E` / `#FFFFFF` / `#FBE4E1` / `#5C0E0A` | `#FF7A70` / `#2B0503` / `#4A1512` / `#FFD6D1` | 同 Dark |
| `success` 四元组 | `#13693A` / `#FFFFFF` / `#DDF3E5` / `#08391E` | `#4ADE80` / `#03230F` / `#0F3A21` / `#C6F6D6` | 同 Dark |
| `warning` 四元组 | `#8A5000` / `#FFFFFF` / `#FBEFD6` / `#4A2B00` | `#F2B84B` / `#2A1800` / `#40300D` / `#FCE6B5` | 同 Dark |
| `inverse_surface` / `inverse_on_surface` | `n.tone(6)` / `accent.tone(90)`（反白选中带） | `nv.tone(94)` / `n.tone(8)` | 同 Dark |
| `inverse_primary` | `accent.tone(80)` | `accent.tone(36)` | 同 Dark |
| `overlay_scrim` | `from_hex_alpha(0x0A_1A_10_59)` | `from_hex_alpha(0x00_00_00_A6)` | 同 Dark |
| `data` / `named` | `DataPalette::from_seed(seed, mode, outline_variant)` / `NamedPalette::for_mode(mode)` | 同左 | 同左 |

**结构 Token**：
- `surface_policy`：`Hairline`（翻译背景时 `TranslucentBackdrop`，沿用 swiss.rs:22-26 写法）。
- `RadiusTokens { none: 0.0, sm: 0.0, md: 2.0, lg: 2.0, xl: 4.0, card: 2.0, button: 2.0, pill: 2.0 }`（`pill = 2` 刻意：开关拇指/头像/状态点呈"块光标"方形）。
- `card_shadow: None`、`overlay_shadow: Medium`、`show_card_border: true`、`show_focus_ring: true`、`use_serif_headings: false`、**`use_mono_ui: true`**、`specular_rim_color: #FFFFFF`、`specular_rim_alpha: 0.0`。
- `shell_layout: DockedGrid`、`card_style: HairlineBox`、`button_style: SharpOutlined`、`input_style: CrispBox`、`switch_style: MechanicalCompact`、`border_style: Hairline`；`InteractionPolicy.nav_style: GridIndex`、`keyboard_focus_ring: true`、`min_hit_target_px: spacing.control_height`。

| `SpacingTokens` | xxs | xs | sm | md | lg | xl | control | titlebar | sidebar | rail | collapse_bp | row | island |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Compact | 2 | 4 | 6 | 10 | 14 | 20 | 28 | 32 | 212 | 48 | 760 | 24 | 0 |
| Standard | 2 | 4 | 8 | 12 | 16 | 24 | 30 | 34 | 224 | 52 | 760 | 28 | 0 |
| Comfortable | 3 | 6 | 10 | 14 | 20 | 28 | 34 | 38 | 236 | 56 | 760 | 32 | 0 |

| `TypographyTokens` | caption | body | subheading | heading | mono | body_lh | heading_lh |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Compact | 11.0 | 12.5 | 13.5 | 18.0 | 12.5 | 1.50 | 1.25 |
| Standard | 11.5 | 13.0 | 14.0 | 20.0 | 13.0 | 1.52 | 1.25 |
| Comfortable | 12.0 | 13.5 | 15.0 | 22.0 | 13.5 | 1.55 | 1.28 |

- `MotionSpec { duration_instant_ms: 0, duration_fast_ms: 50, duration_normal_ms: 80, duration_slow_ms: 120, easing_enter: (0.2, 0.0, 0.0, 1.0), easing_exit: (0.4, 0.0, 1.0, 1.0), easing_move: (0.25, 0.0, 0.0, 1.0), spring_control: SpringSpec::new(80, 1.0, 0.002), spring_move: SpringSpec::new(110, 1.0, 0.1), distance_short_px: 1.0, distance_medium_px: 3.0 }`
- `FeedbackSpec { hover_opacity: 0.10, pressed_opacity: 0.18, selected_opacity: 0.16, pressed_scale: 1.0, focus_ring_width_px: 2.0, use_state_layer_tint: false, ripple_enabled: false, ripple_duration_ms: 160, ripple_alpha: 0.10, elastic_switch_thumb: false, signature: MechanicalCrisp, spotlight_radius_px: 128.0, spotlight_alpha: 0.0 }`

### 1.4 `Ceramic` 精确 Token（`preset/ceramic.rs` NEW，`<= 360` L）

**调色板构造**：中性**固定暖石器 hex**（材质身份不随种子漂移）；`accent = (h, c.clamp(24.0, 48.0))`（哑光釉色）；`secondary = (h, 14.0)`；`clay = (55.0, 28.0)`（固定窑土色第三色）。

| 角色 | Light（暖石器） | Dark（哑光窑炭） | OLED |
| --- | --- | --- | --- |
| `surface`（桌面画布） | `#ECE7E0` | `#1A1918` | `#000000` |
| `surface_container_lowest` | `#FDFCFA` | `#141312` | `#000000` |
| `surface_container_low`（瓷岛） | `#F6F3EE` | `#211F1D` | `#0E0D0C` |
| `surface_container`（卡片） | `#FBF9F6` | `#242220` | `#141312` |
| `surface_container_high`（浮层） | `#FFFEFC` | `#2C2A27` | `#1C1A18` |
| `surface_container_highest`（按压/芯片） | `#E4DED5` | `#36332F` | `#27241F` |
| `on_surface` / `on_surface_muted` | `#2A2521` / `#625A52` | `#EFEAE3` / `#B4ABA1` | 同 Dark |
| `outline` / `outline_variant` | `#857A6F` / `#DCD4CA` | `#8A8076` / `#3D3935` | `#8A8076` / `#34302C` |
| `primary` / `on_primary` | `accent.tone(40)` / `#FFFFFF` | `accent.tone(76)` / `accent.tone(14)` | 同 Dark |
| `primary_container` / `on_` | `accent.tone(90)` / `accent.tone(12)` | `accent.tone(28)` / `accent.tone(92)` | 同 Dark |
| `secondary_container` / `on_` | `secondary.tone(91)` / `secondary.tone(16)` | `secondary.tone(26)` / `secondary.tone(90)` | 同 Dark |
| `tertiary_container` / `on_` | `clay.tone(91)` / `clay.tone(16)` | `clay.tone(26)` / `clay.tone(90)` | 同 Dark |
| `danger` 四元组 | `#B0352B` / `#FFFFFF` / `#F8E1DC` / `#5A1710` | `#F2988C` / `#3A0B06` / `#4E1E18` / `#FADAD4` | 同 Dark |
| `success` 四元组 | `#2F6B4A` / `#FFFFFF` / `#DFEEE3` / `#123824` | `#8CCFA5` / `#0B2918` / `#1E3E2B` / `#CFEBD9` | 同 Dark |
| `warning` 四元组 | `#8C5A12` / `#FFFFFF` / `#F6EAD3` / `#4A2E05` | `#E9BE78` / `#2E1D03` / `#47361A` / `#F8E5C2` | 同 Dark |
| `inverse_surface` / `inverse_on_surface` / `inverse_primary` | `#2A2521` / `#F6F3EE` / `accent.tone(80)` | `#EFEAE3` / `#2A2521` / `accent.tone(40)` | 同 Dark |
| `overlay_scrim` | `from_hex_alpha(0x2A_25_21_52)` | `from_hex_alpha(0x00_00_00_99)` | 同 Dark |
| `data` / `named` | `DataPalette::from_seed(seed, mode, outline_variant)` / `NamedPalette::for_mode(mode)` | 同左 | 同左 |

**结构 Token**：
- `surface_policy`：`TonalElevation`（翻译背景时 `TranslucentBackdrop`）。
- `RadiusTokens { none: 0.0, sm: 6.0, md: 10.0, lg: 16.0, xl: 22.0, card: 16.0, button: 12.0, pill: 999.0 }`
- `card_shadow: SoftSculpted`、`overlay_shadow: SoftSculpted`、`show_card_border: true`、`show_focus_ring: true`、`use_serif_headings: false`、`use_mono_ui: false`、`specular_rim_color: #FFFDF8`、`specular_rim_alpha: Light 0.70 / Dark|Oled 0.10`（驱动键帽顶缘釉光、凹井内缘反光）。
- `shell_layout: FloatingIsland`、`card_style: BorderlessTonal`、`button_style: RaisedKeycap`、`input_style: RecessedWell`、`switch_style: MaterialElastic`、`border_style: Hairline`（**注意**：刻意 ≠ `BorderStyle::for_card_style(BorderlessTonal)`；既有"每个预设 `border_style == for_card_style(card_style)`"类断言须改为显式 8 预设对照表）；`nav_style: TonalNavRail`。

| `SpacingTokens` | xxs | xs | sm | md | lg | xl | control | titlebar | sidebar | rail | collapse_bp | row | island |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Compact | 2 | 4 | 8 | 12 | 16 | 24 | 32 | 38 | 212 | 72 | 800 | 32 | 8 |
| Standard | 3 | 6 | 10 | 16 | 22 | 30 | 36 | 42 | 224 | 80 | 820 | 36 | 10 |
| Comfortable | 4 | 8 | 12 | 18 | 26 | 36 | 40 | 46 | 236 | 84 | 840 | 40 | 12 |

| `TypographyTokens` | caption | body | subheading | heading | mono | body_lh | heading_lh |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Compact | 11.5 | 13.0 | 15.0 | 22.0 | 12.0 | 1.52 | 1.20 |
| Standard | 12.0 | 13.5 | 16.0 | 24.0 | 12.5 | 1.56 | 1.22 |
| Comfortable | 12.0 | 14.0 | 17.0 | 26.0 | 13.0 | 1.60 | 1.24 |

- `MotionSpec { duration_instant_ms: 0, duration_fast_ms: 140, duration_normal_ms: 220, duration_slow_ms: 320, easing_enter: (0.22, 1.0, 0.36, 1.0), easing_exit: (0.4, 0.0, 0.6, 1.0), easing_move: (0.3, 0.0, 0.1, 1.0), spring_control: SpringSpec::new(260, 0.86, 0.002), spring_move: SpringSpec::new(300, 0.88, 0.1), distance_short_px: 3.0, distance_medium_px: 8.0 }`
- `FeedbackSpec { hover_opacity: 0.05, pressed_opacity: 0.10, selected_opacity: 0.12, pressed_scale: 0.985, focus_ring_width_px: 2.0, use_state_layer_tint: true, ripple_enabled: false, ripple_duration_ms: 320, ripple_alpha: 0.08, elastic_switch_thumb: true, signature: PhysicalDetent, spotlight_radius_px: 160.0, spotlight_alpha: 0.0 }`

### 1.5 `SoftSculpted` 阴影物理（`norel-ui/src/theme_shadows.rs` NEW，`<= 170` L）

`theme_bridge.rs` 以 `#[path = "theme_shadows.rs"] mod shadows; pub use shadows::{hard_offset_box_shadow, shadow_box_shadows, soft_sculpted_overlay_shadows, island_box_shadows};` 迁出并重导出（`crate::theme_bridge::shadow_box_shadows` 等路径保持不变）。

`shadow_box_shadows(ShadowElevation::SoftSculpted, is_dark)` 精确图层（`BoxShadow`，按 vec 顺序绘制）：

| # | 用途 | Light | Dark / OLED |
| --- | --- | --- | --- |
| 1 | 接触阴影 | `#3B2F25` α`0.10`，offset `(0,1)`，blur `2`，spread `0` | `#000000` α`0.40`，`(0,1)`，blur `2`，spread `0` |
| 2 | 暖色环境柔影 | `#3B2F25` α`0.08`，`(0,6)`，blur `18`，spread `-2` | `#000000` α`0.32`，`(0,8)`，blur `22`，spread `-2` |
| 3 | 顶缘内嵌釉光（`inset: true`） | `#FFFFFF` α`0.70`，`(0,1)`，blur `0`，spread `0` | `#FFF6EA` α`0.07`，`(0,1)`，blur `0`，spread `0` |

- `pub fn soft_sculpted_overlay_shadows(is_dark: bool) -> Vec<BoxShadow>`：上述 3 层 + 第 4 层漫射 `(#3B2F25 α0.10 | #000000 α0.45)`，`(0,18)`，blur `44`，spread `-6`。
- `pub fn island_box_shadows(style: &StyleSpec) -> Vec<BoxShadow>`：`card_shadow == SoftSculpted` ⇒ `shadow_box_shadows(SoftSculpted, dark)`，否则 `shadow_box_shadows(Subtle, dark)`（替换 Studio `stage_shells.rs:179,252` 与 `inspector/mod.rs:238,264` 的硬编码 `Subtle`）。
- `surface_style.rs::resolve_card_shadows`：`matches!(card_style, BorderlessTonal | SpecularGlass | BeveledChassis)` 条件追加 `|| style.card_shadow == ShadowElevation::SoftSculpted`（`None | HardOffset => Subtle, other => other` 已天然透传 `SoftSculpted`）。
- `overlays_style.rs`：`s.overlay_shadow == SoftSculpted` ⇒ `soft_sculpted_overlay_shadows(is_dark)`；`hard` 判定不变。
- 若某后端 `inset` 阴影绘制有差异，登记 `BACKEND_QUIRKS.md` 并在 `backend.rs` 以 `BackendCaps` 语义开关退化为仅前 2 层（禁止控件内 cfg）。

### 1.6 `use_mono_ui` 投影与 WCAG 矩阵

- **`theme_bridge.rs::apply_design_preset`**：`theme.font_family = if style.use_mono_ui { mono_font.clone() } else { ui_font }`；`NorelDesignState.ui_font` 仍存平台无衬线。
- `norel_ui_font(cx)` 语义改为**有效 UI 字体**（激活预设 `use_mono_ui` 时返回 mono）；新增 `pub fn norel_sans_font(cx: &App) -> SharedString`（原始无衬线）；`active_heading_font`：serif 优先，否则 `norel_ui_font`。
- **`scope.rs`**：新增 `pub fn scoped_ui_font(preset: &DesignPreset, cx: &App) -> SharedString`（`use_mono_ui ? norel_mono_font : norel_sans_font`）；`scoped_heading_font` 的非衬线分支改用 `scoped_ui_font`；`NorelScopeBox` 当 `scope.use_mono_ui.is_some()` 时在根节点 `.font_family(scoped_ui_font(&resolved, cx))`（嵌套 Terminal / 非 Terminal 区块字体正确切换）。
- **验算（WCAG 2.1，tone 公式 + hex 精算，`scratch/contrast.py`）**——以下最小值对所有种子成立：

| 预设·模式 | on_surface/surface | muted/最差容器 | on_primary/primary | primary/surface | primary/highest | data 最小 |
| --- | --- | --- | --- | --- | --- | --- |
| Terminal Light | 16.1 | 5.98 | 7.50 | 6.78 | 5.35 | 4.06 |
| Terminal Dark | 16.9 | 6.05 | 8.44 | 9.70 | 7.28 | 7.59 |
| Terminal OLED | 18.1 | 6.55 | 8.44 | 10.3 | 7.88 | 7.90 |
| Ceramic Light | 12.3 | 5.06 | 6.46 | 5.25 | 4.83 | 3.65 |
| Ceramic Dark | 14.7 | 5.55 | 8.16 | 9.18 | 6.57 | 6.49 |
| Ceramic OLED | 17.6 | 6.83 | 8.16 | 11.0 | 8.08 | 7.59 |

   全部语义四元组 `>= 5.8:1`；`outline/surface` `>= 3.4:1`（Ceramic Light `#857A6F` 为下限 3.41）。

### 1.7 `norel-design` 测试扩展（`preset/tests_slice4.rs` NEW，`<= 420` L）

1. **192 组合矩阵**：`PresetId::ALL × SeedColor::BUILTIN × [Light, Dark, Oled]` 全部 `validate_contrast().is_all_pass()`；OLED 下 `surface == surface_container_lowest == #000000`。
2. **焦点环矩阵**：同 192 组合 `FocusRingSpec::resolve(..)` 对 `ring.gap_color.unwrap_or(surface)` 与 `surface_container` 均 `>= 3.0:1`（若既有 6 预设某组合失败：**禁止**私改旧调色板，贴出 pair+ratio 上报 `@coordinator`）。
3. `use_mono_ui` 仅 Terminal 为 `true`；`card_shadow == SoftSculpted` 仅 Ceramic；Terminal `radius.pill == 2.0`；Ceramic `shell_layout == FloatingIsland && resolved_backdrop == Opaque`。
4. **零回归**：6 既有预设 `style.radius.button == style.button_style.canonical_radius_px()`；Builder `.button_style(TonalPill)` 未设 radii ⇒ `radius.button == 999.0`。
5. `cycle()` 8 步闭环；`PresetId::parse_str(p.slug()) == Some(p)`；`SeedColor::parse_str(s.slug()) == Some(s)`；`serde_json::to_string(&ShadowElevation::SoftSculpted) == "\"soft_sculpted\""`；`StyleSpec` 旧 JSON（无 `use_mono_ui`）反序列化默认 `false`（若 `StyleSpec` 无 Deserialize 则以 `NorelScope` 验证）。
6. 既有测试中硬编码 `6`/6 预设穷举表的断言同步扩为 8（`tests.rs`, `tests_slice2.rs`, `tests_slice3.rs`, `tests_wcag.rs`），只增不删。

---

## 2. 支柱二（4C 键盘 & AccessKit）：8 语言统一焦点环 + 全键盘导航

### 2.1 纯 Token 焦点环规格（`norel-design/src/spec/focus.rs` NEW）

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusRingKind { InkDouble, HardwareLock, LuminousHalo, EditorialInk, SoftOffset, CrispPerimeter }
impl FocusRingKind {
    pub const ALL: [Self; 6];
    #[must_use] pub const fn label(self) -> &'static str;
    /// Token-only resolution (ZERO PresetId), evaluated top-down.
    #[must_use] pub const fn resolve(border: BorderStyle, card: CardStyle) -> Self;
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct FocusRingSpec {
    pub kind: FocusRingKind,
    pub color: RgbaColor,
    pub width_px: f32,
    pub offset_px: f32,
    pub gap_color: Option<RgbaColor>,
    pub halo_color: Option<RgbaColor>,
    pub halo_blur_px: f32,
    pub halo_spread_px: f32,
}
impl FocusRingSpec {
    #[must_use] pub fn resolve(style: &StyleSpec, feedback: &FeedbackSpec) -> Self;
    #[must_use] pub fn contrast_against(&self, bg: RgbaColor) -> f64;
}
```

`FocusRingKind::resolve` 优先级（`w = feedback.focus_ring_width_px.max(2.0)`，满足 WCAG 2.2 焦点外观 `>= 2px`）：

| 顺序 | 条件 | Kind | `color` | width | offset | `gap_color` | halo | 语言 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `border == BoldInk \|\| card == HardOffsetCard` | `InkDouble` | `outline` | w | 2 | `surface` | — | Swiss：0 模糊直角双线墨环 |
| 2 | `border == BeveledChassis \|\| card == BeveledChassis` | `HardwareLock` | `primary` | w | 1 | `surface` | — | Tactile：硬件强调锁环 |
| 3 | `card == SpecularGlass` | `LuminousHalo` | `primary` | w | 0 | — | `primary` α0.35，blur 4，spread 2 | Atmosphere：发光环 + 4px 外晕 |
| 4 | `border == EditorialRule \|\| card == EditorialRule` | `EditorialInk` | `on_surface` | w | 1 | `surface`（暖纸缝） | — | Paper：精致墨环 |
| 5 | `border == None \|\| card == BorderlessTonal` | `SoftOffset` | `primary` | w | 2 | `surface` | — | Tonal / Ceramic：随胶囊/卵石圆角的偏移环 |
| 6 | 其余（`HairlineBox`） | `CrispPerimeter` | `primary` | w | 0 | — | — | Precision / Terminal：精确周界轮廓 |

> **Amendment (Slice 4B, `#174` obs #2):** `CrispPerimeter` 现为 offset `1` + `gap_color = surface`（1px 表面缝，使焦点环在 `Primary` 填充按钮与选中开关上可见；Outset 投影 1 → 2 层），详见 [`slice4b-heavy-desktop-contracts.md` §3.2](slice4b-heavy-desktop-contracts.md#32-focus-ring-gap-fix-specfocusrs)。

### 2.2 `foundation/norel-ui/src/a11y_focus.rs`（NEW，`<= 280` L；单测外移 `a11y_focus_tests.rs` NEW `<= 220` L）

```rust
//! Keyboard-only focus-visible rings, keyed focus handles, roving tabindex & AccessKit helpers.

/// `true` only when `handle` is focused AND the last input modality was keyboard
/// (fixes NorelButton / NorelSwitch mouse-click focus-ring bug).
#[must_use] pub fn is_keyboard_focused(handle: &FocusHandle, window: &Window) -> bool;

/// Keyed, render-stable focus handle (same `window.use_keyed_state` pattern as `button.rs:291-318`),
/// returned as `handle.tab_index(0).tab_stop(tab_stop)`.
pub fn use_keyed_focus_handle(id: impl Into<ElementId>, tab_stop: bool, window: &mut Window, cx: &mut App) -> FocusHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusRingPlacement { /// Exterior ring (buttons, switches, checkboxes, chips, stepper).
    Outset, /// Interior ring (rows/segments/tabs inside clipped tracks or scroll views).
    Inset }

/// Projects [`FocusRingSpec`] into GPUI shadows.
/// Outset: [halo?] -> ring(spread = offset + width, blur 0) -> gap(spread = offset, blur 0, gap_color) — later layers paint on top.
/// Inset:  single `inset: true` ring (spread = width, blur 0, color); offset/gap/halo ignored.
#[must_use] pub fn focus_ring_box_shadows(style: &StyleSpec, feedback: &FeedbackSpec, placement: FocusRingPlacement) -> Vec<BoxShadow>;

/// Composes `base` + ring and applies it via the built-in keyboard-only `.focus_visible(..)` refinement.
pub trait FocusRingExt: InteractiveElement + Styled + Sized {
    fn norel_focus_ring(self, base: Vec<BoxShadow>, ring: Vec<BoxShadow>) -> Self;
}
/// `on_any_mouse_down(|_, window, _| window.prevent_default())` — preserves `on_click`, prevents mouse-driven focus.
pub trait SuppressMouseFocusExt: InteractiveElement + Sized { fn suppress_mouse_focus(self) -> Self; }

/// Compact AccessKit bundle applied to a `Stateful<Div>` in one line.
#[derive(Debug, Clone, Default)]
pub struct A11yProps {
    pub role: Option<Role>, pub label: Option<SharedString>, pub selected: Option<bool>,
    pub toggled: Option<Toggled>, pub expanded: Option<bool>, pub keyshortcuts: Option<SharedString>,
    pub orientation: Option<Orientation>, pub position: Option<(usize, usize)>, // (1-based pos, set size)
}
impl A11yProps { #[must_use] pub fn apply(self, el: Stateful<Div>) -> Stateful<Div>; }

#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum RovingAxis { Horizontal, Vertical, Both }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum RovingMove { Prev, Next, First, Last }
/// "left"/"right" (Horizontal|Both), "up"/"down" (Vertical|Both), "home", "end"; returns None when any modifier is held.
#[must_use] pub fn roving_move_for_key(keystroke: &Keystroke, axis: RovingAxis) -> Option<RovingMove>;
/// Next enabled index (skips `is_disabled`), wraps when `wrap`; None if no enabled target.
#[must_use] pub fn roving_step_index(current: usize, len: usize, is_disabled: impl Fn(usize) -> bool, mv: RovingMove, wrap: bool) -> Option<usize>;
/// The single tab stop: `selected` if enabled, else first enabled.
#[must_use] pub fn roving_tab_stop_index(selected: Option<usize>, len: usize, is_disabled: impl Fn(usize) -> bool) -> Option<usize>;
```

**统一规则**：
1. 焦点宿主 == 环宿主 ⇒ `.track_focus(&h).norel_focus_ring(base, ring)`；不等（如 Checkbox 行聚焦、方框画环）⇒ render 时 `is_keyboard_focused(&h, window)` 为真才把 `ring` 拼入方框 `shadows`。
2. 独立控件（Button/Switch/Checkbox/Chip/Stepper 按钮）`suppress_mouse_focus()`；**roving 组不抑制**（点击后方向键可接续）。
3. 方向键处理在组容器 `on_key_down` 中完成后 `cx.stop_propagation()`；Enter/Space 一律依赖 `.on_click` 内建键盘点击（`#152`：双后端自动转 `ClickEvent::Keyboard` 并注册 `AccessibleAction::Click`），**禁止**手写 Enter/Space。
4. `a11y_disabled(bool)`（`A11yDisabledExt`）会包裹元素改变类型 ⇒ 必须是链尾最后一步。
5. 所有 `Role` 变体须在 accesskit 0.24.1 存在（`SpinButton`/`MenuItemCheckBox`/`TitleBar`/`Figure`/`Note`/`Status` 等）；若缺失回退 `Role::Group` 并在单测中注明。

### 2.3 逐控件升级规格（11 个交互控件，冻结）

| 控件 / 文件（Owner） | 焦点 | 键盘 | 焦点环 | AccessKit |
| --- | --- | --- | --- | --- |
| `NorelButton` / `button.rs`（controls） | 保留 `(id,"btn-focus")`；`.suppress_mouse_focus()`；新增 `.tab_stop(bool)` 构造器（默认 `!disabled`） | Enter/Space（内建） | 删除 `L396-405` 自绘环 → `Outset` + `norel_focus_ring(paint.shadows, ring)` | `Role::Button`；新增 `.aria_label(..)`（缺省取 label 文本，图标按钮回退 tooltip 文本，再回退 id）；`selected` ⇒ `aria_selected`；`a11y_disabled` |
| `NorelSwitch` / `switch.rs`（controls） | 继承 `BaseSwitch` 焦点 | Enter/Space（内建） | 轨道边框着色改为 `is_keyboard_focused` 门控 + `Outset` 环于轨道 | 继承 `Role::Switch`/`aria_toggled`；新增 `.aria_label(..)` 透传 |
| `NorelCheckbox` / `form_controls.rs`（controls） | 新增 `(id,"cb-focus")` keyed handle，`tab_stop(!disabled)`，`suppress_mouse_focus` | Enter/Space | `Outset` 环画在方框上（规则 1 渲染期判断） | `Role::CheckBox`、`aria_toggled(True/False/Mixed)`、`aria_label`、`a11y_disabled` |
| `NorelRadioGroup` / `form_controls_radio.rs`（controls） | roving：每项 `(group_id, ix)`；仅 `roving_tab_stop_index` 项 `tab_stop(true)` | `RovingAxis::Both` + Home/End；**选择跟随焦点**；Space 选中 | `Outset` 环于圆点 | 容器 `Role::RadioGroup` + `aria_orientation`；项 `Role::RadioButton` + `aria_toggled` + `aria_label` + `position` + `a11y_disabled` |
| `NorelStepper` / `form_inputs.rs`（controls） | 容器 `(id,"stepper")` 为唯一 tab stop；内部 −/+ `NorelButton::tab_stop(false)` | Up/Right `+step`、Down/Left `−step`、PageUp/PageDown `±10·step`、Home/End `min/max` | 容器 `Outset` | 容器 `Role::SpinButton` + `aria_numeric_value/min/max/step` + `aria_label`；−/+ `aria_label("Decrement"/"Increment")` |
| `NorelChip` / `badge.rs`（controls） | 可交互时经 `NorelFeedbackLayer::track_focus_handle((id,"chip"))`；移除按钮 `tab_stop(false)` | Enter/Space 点击/切换；Backspace/Delete ⇒ `on_remove` | `Outset` | `Role::Button`（可选中 ⇒ `aria_toggled`）、`aria_label`；移除钮 `aria_label("Remove {label}")`；`a11y_disabled` |
| `NorelFeedbackLayer` / `feedback.rs`（controls） | 既有 `track_focus_handle` | — | 新增 `.focus_ring(Vec<BoxShadow>)`（经 `focus_visible`） | 新增 `.a11y(A11yProps)`（单字段 `Option<A11yProps>`，渲染时 `apply`） |
| `NorelSegmentedControl` / `segmented.rs`（nav） | roving `(id, ix)` | `Horizontal` + Home/End；选择跟随焦点 | `Inset`（段即焦点宿主） | 容器 `Role::RadioGroup` + `aria_orientation(Horizontal)`；段 `Role::RadioButton` + `aria_toggled` + `position` + `a11y_disabled` |
| `NorelTabs` / `tabs.rs`（nav） | roving `(id, ix)` | `Horizontal` + Home/End；选择跟随焦点 | `Inset` | `Role::TabList` + orientation；`Role::Tab` + `aria_selected` + `position` + `a11y_disabled` |
| `NorelNavRail` / `nav_rail*.rs`（nav） | `render` 预分配 `Vec<FocusHandle>`（`(rail_id, item.id)`）经 `NavStackCtx { focus_handles: &'a [FocusHandle], .. }` 下发；roving 单 tab stop = 激活项 | `Vertical` + Home/End **仅移焦点**；Enter/Space 激活；**全部 `.on_mouse_down(MouseButton::Left, ..)` 替换为 `.on_click(..)`**（6 种 NavStyle + Glass 选中项，含 `nav_rail_hardware_swiss.rs:422`） | `Inset` 于行 | 容器 `Role::Navigation` + `aria_label("Primary navigation")`；项 `Role::Tab` + `aria_selected` + **始终** `aria_label(item.label)`（折叠/compact 时为唯一可读名）+ `position` |
| `NorelDropdownMenu` / `menu.rs`（nav） | 打开时聚焦已勾选项或首个可用项（`(menu_id, ix)`，项 `tab_stop(false)`） | Up/Down（wrap）、Home/End、Enter/Space（内建）、Escape（上游 Popover；验证） | `Inset` 于行 | 内容 `Role::Menu`；项 `Role::MenuItem` / 可勾选 `Role::MenuItemCheckBox` + `aria_toggled`；`aria_keyshortcuts(shortcut)`；`a11y_disabled`；触发按钮 `aria_expanded(open)` |
| `NorelListRow` + `NorelBreadcrumb` / `data_primitives_rows.rs`（nav） | ListRow 有 `on_click` 时 `(id,"row")` 经 FeedbackLayer 聚焦 | Enter/Space | `Inset` | ListRow `Role::ListItem` + `aria_selected` + `aria_label(title)`；Breadcrumb 容器 `Role::Navigation` + `aria_label("Breadcrumb")`，可点项 `Role::Link`（当前项 `aria_selected(true)`） |

`NorelSelect`/`NorelCombobox`/`NorelInputFrame`/`NorelTextareaFrame` 沿用上游焦点与 `Role::TextInput`（Slice 4 不改）。

---

## 3. 支柱三（4A Agent-Native）：组件注册表 + `norel.toml` 设计契约（`foundation/norel-design`，零新 crate）

### 3.1 组件注册表（`foundation/norel-design/src/registry/`）

| 文件 | 预算 | 内容 |
| --- | --- | --- |
| `mod.rs` | `<= 300` | 类型、`ComponentRegistry` 实现、`const fn prop(..)`、`STUDIO_PAGE_SLUGS` |
| `core_entries.rs` | `<= 450` | `pub(super) const CONTROLS_INPUTS: &[ComponentEntry]`（14） |
| `nav_shell_entries.rs` | `<= 300` | `NAVIGATION_APP_SHELL`（6 + 2） |
| `overlay_data_entries.rs` | `<= 450` | `DATA_DISPLAY_OVERLAYS`（11 + 7） |
| `motion_pattern_entries.rs` | `<= 450` | `MOTION_LAYOUT_PATTERNS`（8 + 5） |
| `tests.rs` | `<= 300` | 单测 |

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RegistryCategory { Controls, Inputs, Navigation, DataDisplay, Overlays, MotionLayout, Patterns, AppShell }
impl RegistryCategory { pub const ALL: [Self; 8]; pub const fn label(self) -> &'static str; pub const fn slug(self) -> &'static str; }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PropSpec { pub name: &'static str, pub type_name: &'static str, pub default_value: &'static str, pub description: &'static str }
pub const fn prop(name: &'static str, type_name: &'static str, default_value: &'static str, description: &'static str) -> PropSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ComponentEntry {
    pub id: &'static str,                 // kebab-case, stable forever
    pub name: &'static str,               // Rust type, e.g. "NorelButton"
    pub category: RegistryCategory,
    pub summary: &'static str,            // <= 140 chars, one sentence
    pub module_path: &'static str,        // "norel_ui::NorelButton"
    pub props: &'static [PropSpec],       // <= 6 key builder props
    pub supports_scope: bool,             // true iff the type has a `.scope(NorelScope)` builder (grep-verified)
    pub respects_reduce_motion: bool,     // true iff it animates AND honors cx.reduce_motion() (grep-verified)
    pub keyboard_nav: &'static str,       // post-Slice-4 behavior, "none" if non-interactive
    pub a11y_role: &'static str,          // accesskit Role name(s) "TabList/Tab", or "none" / "inherit"
    pub recommended_compositions: &'static [&'static str], // other entry ids, never self
    pub studio_page_slug: &'static str,   // one of STUDIO_PAGE_SLUGS, or "" (no dedicated page)
    pub example_rust: &'static str,       // <= 8 lines, expression-form, real API
}
impl ComponentEntry { pub fn to_json_pretty(&self) -> Result<String, serde_json::Error>; }

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentRegistry { pub schema_version: u32 /* = 1 */, pub norel_version: &'static str /* env!("CARGO_PKG_VERSION") */, pub components: Vec<ComponentEntry> }
impl ComponentRegistry {
    #[must_use] pub fn builtin() -> Self;                                   // concat 4 tables in category order
    #[must_use] pub fn len(&self) -> usize; #[must_use] pub fn is_empty(&self) -> bool;
    #[must_use] pub fn find(&self, id: &str) -> Option<&ComponentEntry>;    // exact, case-insensitive
    #[must_use] pub fn by_category(&self, cat: RegistryCategory) -> Vec<&ComponentEntry>;
    #[must_use] pub fn for_studio_page(&self, slug: &str) -> Vec<&ComponentEntry>;
    /// Case-insensitive; score: id exact 100 > id prefix 80 > name contains 60 > id/summary/module_path/category contains 40; stable by registry order; "" => all.
    #[must_use] pub fn search(&self, query: &str) -> Vec<&ComponentEntry>;
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error>;
}
pub const STUDIO_PAGE_SLUGS: [&str; 14] = ["colors","materials","typography","motion","controls","navigation","lists","overlays","layout","workbench","settings","files","chat","knowledge"];
```

**冻结条目表（53 项；表序 = 文件分布序；summary/props/example 由 `design-registry-s4` 依据 `norel-ui/src/lib.rs` 真实签名撰写）**：

| # | id | name | cat | page | a11y_role | keyboard_nav | recommended_compositions |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `button` | NorelButton | Controls | controls | Button | Tab focus; Enter/Space activate | tooltip, dropdown-menu, toolbar |
| 2 | `switch` | NorelSwitch | Controls | controls | Switch | Tab; Enter/Space toggle | field, list-row |
| 3 | `checkbox` | NorelCheckbox | Controls | controls | CheckBox | Tab; Enter/Space toggle | field, list-row |
| 4 | `radio-group` | NorelRadioGroup | Controls | controls | RadioGroup/RadioButton | Tab into group; Arrows/Home/End select | field |
| 5 | `segmented-control` | NorelSegmentedControl | Controls | controls | RadioGroup/RadioButton | Tab; Left/Right/Home/End select | toolbar, tabs |
| 6 | `badge` | NorelBadge | Controls | controls | none | none | list-row, nav-rail |
| 7 | `chip` | NorelChip | Controls | controls | Button | Tab; Enter/Space toggle; Backspace/Delete remove | combobox, toolbar |
| 8 | `kbd` | NorelKbd | Controls | controls | none | none | dropdown-menu, command-palette, tooltip |
| 9 | `field` | NorelField | Inputs | controls | Group | delegates to child control | input-frame, select, switch |
| 10 | `input-frame` | NorelInputFrame | Inputs | controls | TextInput | Tab; text editing & IME | field, toolbar |
| 11 | `textarea-frame` | NorelTextareaFrame | Inputs | controls | MultilineTextInput | Tab; multiline editing | field |
| 12 | `stepper` | NorelStepper | Inputs | controls | SpinButton | Tab; Up/Down step; PageUp/PageDown x10; Home/End | field |
| 13 | `select` | NorelSelect | Inputs | controls | ComboBox | Tab; Enter/Space/Down open; Up/Down; Enter select; Escape | field, toolbar |
| 14 | `combobox` | NorelCombobox | Inputs | controls | ComboBox | Tab; type to filter; Up/Down; Enter; Escape | field, chip |
| 15 | `tabs` | NorelTabs | Navigation | navigation | TabList/Tab | Tab; Left/Right/Home/End | surface, segmented-control |
| 16 | `nav-rail` | NorelNavRail | Navigation | navigation | Navigation/Tab | Tab; Up/Down/Home/End focus; Enter/Space activate | titlebar, split-layout, mini-workbench |
| 17 | `titlebar` | NorelTitlebar | Navigation | navigation | TitleBar | Tab through caption buttons | nav-rail, command-palette |
| 18 | `toolbar` | NorelToolbar | Navigation | navigation | Toolbar | Tab through child controls | button, segmented-control, input-frame |
| 19 | `status-bar` | NorelStatusBar | Navigation | navigation | Status | none | toolbar, progress |
| 20 | `breadcrumb` | NorelBreadcrumb | Navigation | navigation | Navigation/Link | Tab to links; Enter activate | toolbar, titlebar |
| 21 | `app` | NorelApp | AppShell | "" | none | binds standard keys (Ctrl/Cmd+K, Tab, Shift+Tab) | root, titlebar |
| 22 | `root` | NorelRoot | AppShell | "" | Window | Tab/Shift+Tab focus cycling; overlay focus traps | dialog, sheet, toast |
| 23 | `surface` | NorelSurface | DataDisplay | layout | none | none | scope-box, callout |
| 24 | `callout` | NorelCallout | DataDisplay | overlays | Note | none | surface, button |
| 25 | `divider` | NorelDivider | DataDisplay | layout | none | none | surface, toolbar |
| 26 | `progress` | NorelProgress | DataDisplay | overlays | ProgressIndicator | none | status-bar, callout |
| 27 | `skeleton` | NorelSkeleton | DataDisplay | lists | none | none | list-row, chart-card |
| 28 | `empty-state` | NorelEmptyState | DataDisplay | lists | Group | Tab to action button | button, surface |
| 29 | `avatar` | NorelAvatar | DataDisplay | lists | Image | none | list-row, chat-agent-pattern |
| 30 | `list-row` | NorelListRow | DataDisplay | lists | ListItem | Tab; Enter/Space activate | smooth-scroll, avatar, badge |
| 31 | `table-frame` | NorelTableFrame | DataDisplay | lists | Table | upstream DataTable arrows/Enter | surface, toolbar |
| 32 | `tree-frame` | NorelTreeFrame | DataDisplay | lists | Tree | upstream Tree arrows; Left/Right collapse/expand | file-browser-pattern, smooth-scroll |
| 33 | `chart-card` | NorelChartCard | DataDisplay | lists | Figure | none | surface, skeleton |
| 34 | `dialog` | NorelDialog | Overlays | overlays | Dialog | focus trap; Tab cycle; Escape close | button, callout |
| 35 | `sheet` | NorelSheet | Overlays | overlays | Dialog | focus trap; Escape close | list-row, button |
| 36 | `popover` | NorelPopover | Overlays | overlays | Group | Escape close | button, dropdown-menu |
| 37 | `tooltip` | NorelTooltip | Overlays | overlays | Tooltip | shows on keyboard focus & hover; Escape dismiss | button, kbd |
| 38 | `dropdown-menu` | NorelDropdownMenu | Overlays | overlays | Menu/MenuItem | Up/Down/Home/End; Enter/Space; Escape | button, kbd |
| 39 | `command-palette` | NorelCommandPalette | Overlays | overlays | Dialog/ListBox | Ctrl/Cmd+K; type to filter; Up/Down; Enter; Escape | kbd, titlebar |
| 40 | `toast` | NorelRoot::push_toast | Overlays | overlays | Alert | none (auto-dismiss) | button, root |
| 41 | `feedback-layer` | NorelFeedbackLayer | MotionLayout | motion | inherit | Enter/Space via on_click when focusable | button, list-row, chip |
| 42 | `expand` | NorelExpand | MotionLayout | layout | Group | host toggles via Enter/Space | surface, button |
| 43 | `drawer-reveal` | NorelDrawerReveal | MotionLayout | layout | none | none | split-layout, nav-rail |
| 44 | `smooth-scroll` | NorelSmoothScroll | MotionLayout | layout | ScrollView | PageUp/PageDown/arrows (upstream) | list-row, surface |
| 45 | `stable-slot` | NorelStableSlot | MotionLayout | layout | none | none | button, segmented-control |
| 46 | `scope-box` | NorelScopeBox | MotionLayout | materials | none | none | surface, switch |
| 47 | `inset-frame` | NorelInsetFrame | MotionLayout | layout | none | none | smooth-scroll, table-frame |
| 48 | `split-layout` | NorelSplitLayout | MotionLayout | layout | none | none | nav-rail, drawer-reveal |
| 49 | `mini-workbench` | MiniWorkbench | Patterns | workbench | Group | full keyboard via child controls | nav-rail, split-layout, tabs, list-row, status-bar |
| 50 | `settings-pattern` | SettingsPattern | Patterns | settings | Group | full keyboard via child controls | field, switch, select, segmented-control, nav-rail |
| 51 | `file-browser-pattern` | FileBrowserPattern | Patterns | files | Group | full keyboard via child controls | tree-frame, table-frame, breadcrumb, toolbar |
| 52 | `chat-agent-pattern` | ChatAgentPattern | Patterns | chat | Group | full keyboard via child controls | textarea-frame, avatar, smooth-scroll, button |
| 53 | `knowledge-pattern` | KnowledgePattern | Patterns | knowledge | Group | full keyboard via child controls | nav-rail, smooth-scroll, tabs, callout |

> 注：`app`/`root` 位于 `nav_shell_entries.rs`；`builtin()` 拼接 4 张表后按 `RegistryCategory::ALL` 顺序**稳定排序**（Controls → Inputs → Navigation → DataDisplay → Overlays → MotionLayout → Patterns → AppShell，类内保持表序）。测试与 Studio 不得依赖除此之外的顺序。

**`registry/tests.rs` 断言**：`len() == 53`；id 全唯一且匹配 `[a-z0-9-]+`；8 个类别均非空且 `by_category(Patterns).len() == 5`；每个 `recommended_compositions` 引用存在且 ≠ 自身；`studio_page_slug ∈ STUDIO_PAGE_SLUGS ∪ {""}`；`module_path.starts_with("norel_ui::")`；`summary.len() <= 140`；`props.len() <= 6`；`to_json_pretty()` 可被 `serde_json::from_str::<serde_json::Value>` 解析且 `components` 长度 53；`search("tab")[0].id == "tabs"`；`for_studio_page("controls")` 含 `button`；`find("BUTTON").is_some()`。

### 3.2 `norel.toml` 项目设计契约（`foundation/norel-design/src/contract/`）

| 文件 | 预算 | 内容 |
| --- | --- | --- |
| `mod.rs` | `<= 330` | 公开类型、`from_toml`/`to_toml`/`from_preset`/`to_preset`/`validate` 入口 |
| `toml_parse.rs` | `<= 300` | 零依赖严格 TOML 子集词法/语法 → `TomlDoc` |
| `mapping.rs` | `<= 380` | `TomlDoc` → `DesignContract` 字段校验、serde-slug 枚举助手、规范格式化 `to_toml` |
| `validator.rs` | `<= 300` | `ContractValidationReport` |
| `tests.rs` | `<= 420` | 单测 |

**Schema v1（键顺序即规范输出顺序；`*` 为必填）**：

| 段 | 键 | 类型 | 默认 / 取值 |
| --- | --- | --- | --- |
| `[project]` | `name`\* | string | 非空，`<= 64` 字符 |
| | `schema_version`\* | int | 必须 `1`（否则 `UnsupportedSchema`） |
| `[theme]` | `preset`\* | string | `precision\|tonal\|paper\|atmosphere\|tactile\|swiss\|terminal\|ceramic` |
| | `mode` | string | `dark\|light\|oled`；缺省 `preset.default_mode()` |
| | `seed` | string | 8 种子 slug；缺省 `preset.default_seed()`；与 `custom_seed_hex` **互斥**（`ConflictingKeys`） |
| | `custom_seed_hex` | string | `"#RRGGBB"` |
| | `density` | string | `compact\|standard\|comfortable`；缺省 = 预设默认（`None`） |
| | `backdrop` | string | `opaque\|mica\|mica_alt\|acrylic\|vibrancy`（`BackdropCapability::slug`）；缺省 `preset.default_backdrop()` |
| | `serif_headings` / `mono_ui` | bool | 可选覆写 |
| | `custom_name` | string | 可选品牌名（→ `DesignPresetBuilder::name`） |
| `[overrides]`（整段可选） | `shell_layout`, `nav_style`, `card_style`, `button_style`, `input_style`, `switch_style`, `border_style`, `card_shadow`, `overlay_shadow`, `interaction_signature` | string | 对应枚举 **serde snake_case slug**（如 `floating_island`, `raised_keycap`, `soft_sculpted`, `physical_detent`） |
| `[accessibility]` | `min_text_aa` / `min_text_aaa` / `min_data_contrast` | float（接受 int） | `4.5` / `7.0` / `3.0`，取值 `1.0..=21.0` |
| | `require_focus_ring` / `require_keyboard_nav` | bool | `true` / `true` |
| `[components]` | `preferred_patterns` / `disallowed_components` | string array | `[]`；元素为注册表 id |

```rust
#[derive(Debug, Clone, PartialEq)] pub struct DesignContract {
    pub project: ProjectSection, pub theme: ThemeSection, pub overrides: OverridesSection,
    pub accessibility: AccessibilitySection, pub components: ComponentsSection,
}
#[derive(Debug, Clone, PartialEq)] pub struct ProjectSection { pub name: String, pub schema_version: u32 }
#[derive(Debug, Clone, PartialEq)] pub struct ThemeSection {
    pub preset: PresetId, pub mode: ThemeMode, pub seed: SeedColor /* Custom(..) <=> custom_seed_hex */,
    pub density: Option<Density>, pub backdrop: BackdropCapability,
    pub serif_headings: Option<bool>, pub mono_ui: Option<bool>, pub custom_name: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Default)] pub struct OverridesSection {
    pub shell_layout: Option<ShellLayoutKind>, pub nav_style: Option<NavStyle>, pub card_style: Option<CardStyle>,
    pub button_style: Option<ButtonStyle>, pub input_style: Option<InputStyle>, pub switch_style: Option<SwitchStyle>,
    pub border_style: Option<BorderStyle>, pub card_shadow: Option<ShadowElevation>, pub overlay_shadow: Option<ShadowElevation>,
    pub interaction_signature: Option<InteractionSignature>,
}
#[derive(Debug, Clone, Copy, PartialEq)] pub struct AccessibilitySection { pub min_text_aa: f64, pub min_text_aaa: f64, pub min_data_contrast: f64, pub require_focus_ring: bool, pub require_keyboard_nav: bool }  // Default = 4.5/7.0/3.0/true/true
#[derive(Debug, Clone, PartialEq, Default)] pub struct ComponentsSection { pub preferred_patterns: Vec<String>, pub disallowed_components: Vec<String> }

impl DesignContract {
    #[must_use] pub fn new(project_name: impl Into<String>, preset: PresetId) -> Self;   // canonical defaults
    pub fn from_toml(src: &str) -> Result<Self, ContractParseError>;
    #[must_use] pub fn to_toml(&self) -> String;
    #[must_use] pub fn from_preset(preset: &DesignPreset, project_name: impl Into<String>) -> Self;
    #[must_use] pub fn to_preset(&self, caps: PlatformCapabilities) -> DesignPreset;
    #[must_use] pub fn validate(&self, caps: PlatformCapabilities) -> ContractValidationReport;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)] #[serde(rename_all = "snake_case")]
pub enum ContractParseErrorKind { Syntax, UnknownSection, UnknownKey, DuplicateSection, DuplicateKey, TypeMismatch, InvalidValue, MissingRequired, ConflictingKeys, UnsupportedSchema }
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContractParseError { pub line: usize /* 1-based; 0 = document-level (missing required) */, pub kind: ContractParseErrorKind, pub message: String }
impl std::fmt::Display for ContractParseError { /* "norel.toml:{line}: {kind:?}: {message}" */ }
impl std::error::Error for ContractParseError {}
```

**严格 TOML 子集文法（`toml_parse.rs`）**：逐行扫描，记录 1-based 行号。
- 空行；`#` 注释（字符串外，可行尾）；表头 `[name]`（`name` 为裸键，不支持 `[a.b]`/`[[arr]]`）；任何表头前的键值 ⇒ `Syntax`。
- 键值 `key = value`；裸键 `[A-Za-z0-9_-]+`（不支持点号键/引号键）；同表重复键 ⇒ `DuplicateKey`；重复表 ⇒ `DuplicateSection`。
- 值：基本字符串 `"..."`（转义仅 `\" \\ \n \t \r`，其他 ⇒ `Syntax`）、字面字符串 `'...'`、`true`/`false`、带符号整数（`i64`）、浮点（`1.5`, `-0.5`, `7.`⇒`Syntax`）、**字符串数组**（可单行或跨多行、允许尾逗号、元素间可有注释行）；行内表/日期/多行字符串 ⇒ `Syntax`。
- 未知段/键 ⇒ `UnknownSection`/`UnknownKey`，消息附最相近合法键（前缀/编辑距离 `<= 2`，零依赖手写）。

**规范格式化 `to_toml`**：首行 `# norel.toml - Norel design contract (schema v1)`；固定段序 `project, theme, overrides(仅当任一 Some), accessibility, components`；`theme` 总是显式写出 `preset, mode, seed|custom_seed_hex, density(仅 Some), backdrop`，再写 Some 的 `serif_headings, mono_ui, custom_name`；浮点 `{:.1}`（若非一位小数则 `{}`）；数组单行 `["a", "b"]`；段间空一行；`\n` 结尾。**性质**：`from_toml(&c.to_toml()) == Ok(c)`。

**`from_preset`**：`theme` 取 `preset.config`（preset/mode/seed/density/requested_backdrop）与 `custom_name`；以 `DesignPreset::resolve(preset.config, preset.capabilities)` 为基准，仅当 `style`/`interaction` 某轴**不同于基准**时写入 `overrides` 与 `serif_headings`/`mono_ui`；`accessibility` 取默认；`components` 为空。
**`to_preset`**：`DesignConfig::for_preset(theme.preset)` 覆写 mode/seed/density/requested_backdrop → `DesignPresetBuilder::from_preset(theme.preset, config, caps)` → 依次应用 `custom_name`、全部 Some 覆写、`typography_serif`、`mono_ui` → `build()`。**性质**：对 8 预设 × 3 模式，`DesignContract::from_preset(&p, "x").to_preset(p.capabilities).style == p.style`。
**enum slug 助手（`mapping.rs`）**：`fn enum_slug<T: Serialize>(v: T) -> String`（`serde_json::to_value` 取字符串）与 `fn parse_enum<T: Serialize + Copy>(all: &[T], raw: &str) -> Option<T>`（遍历 `ALL` 比较 slug）——**不修改** `differentiation.rs`/`behavior.rs`。

### 3.3 `ContractValidationReport`（`validator.rs`）

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)] #[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity { Error, Warning, Info }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContractDiagnostic { pub severity: DiagnosticSeverity, pub code: &'static str, pub field: String, pub message: String }
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContractValidationReport {
    pub preset_slug: String, pub contrast: ContrastReport, pub focus_ring: FocusRingSpec,
    pub diagnostics: Vec<ContractDiagnostic>,
}
impl ContractValidationReport {
    #[must_use] pub fn passed(&self) -> bool;          // zero Error
    #[must_use] pub fn error_count(&self) -> usize; #[must_use] pub fn warning_count(&self) -> usize;
    #[must_use] pub fn badge(&self) -> String;          // "PASS · AAA 12.3:1" | "WARN · 2 warnings" | "FAIL · 1 error"
}
```

| code | 严重度 | field | 规则 |
| --- | --- | --- | --- |
| `E001` | Error | `project.schema_version` | ≠ 1（`validate` 二次防御） |
| `E010` | Error | `accessibility.min_text_aaa` | `contrast.min_aaa_text_ratio < min_text_aaa` |
| `E011` | Error | `accessibility.min_text_aa` | `contrast.min_aa_text_ratio < min_text_aa` |
| `E012` | Error | `accessibility.min_data_contrast` | `contrast.min_data_graphical_ratio < min_data_contrast` |
| `E013` | Error | `theme.seed` | `primary / surface < 3.0` |
| `E020` | Error | `accessibility.require_focus_ring` | 要求焦点环但 `!style.show_focus_ring \|\| !interaction.keyboard_focus_ring` |
| `E021` | Error | `accessibility.require_focus_ring` | `focus_ring` 对 `gap_color.unwrap_or(surface)` 或 `surface_container` `< 3.0` |
| `E040` | Error | `components.*[i]` | id 不在 `ComponentRegistry::builtin()` |
| `E041` | Error | `components.preferred_patterns[i]` | 条目类别 ≠ `Patterns` |
| `E042` | Error | `components` | 同一 id 同时 preferred 与 disallowed |
| `W030` | Warning | `accessibility.require_keyboard_nav` | preferred pattern 的组合中含 `keyboard_nav == "none"` 且 `a11y_role != "none"` 的交互件 |
| `W043` | Warning | `components.disallowed_components[i]` | 被禁组件出现在某 preferred pattern 的 `recommended_compositions` |
| `W050` | Warning | `theme.backdrop` | `caps.explain_backdrop(requested, mode)` 发生降级 |
| `W060` | Warning | `accessibility.*` | 阈值低于 WCAG 默认（`< 4.5 / < 7.0 / < 3.0`） |
| `I051` | Info | `overrides.border_style` | `card_style` 覆写且 `border_style` 未与 `BorderStyle::for_card_style` 一致（跨范式混搭提示） |

### 3.4 参考契约与 Agent Skill 文档

- **`docs/examples/norel.toml`（NEW，规范格式，必须 `validate` PASS 0 warning）**：
  ```toml
  # norel.toml - Norel design contract (schema v1)
  [project]
  name = "atelier-notes"
  schema_version = 1

  [theme]
  preset = "ceramic"
  mode = "light"
  seed = "celadon"
  density = "comfortable"
  backdrop = "opaque"

  [accessibility]
  min_text_aa = 4.5
  min_text_aaa = 7.0
  min_data_contrast = 3.0
  require_focus_ring = true
  require_keyboard_nav = true

  [components]
  preferred_patterns = ["knowledge-pattern", "settings-pattern"]
  disallowed_components = []
  ```
- **`docs/agent/norel-ui-skill.md`（NEW，`<= 220` 行，英文，面向编码 Agent 一次成功）**：①两 crate 心智模型；②最小 `NorelApp` 启动（`DesignContract::from_toml(include_str!("../norel.toml"))?.to_preset(detect_host_capabilities())` → `NorelApp::custom_preset`）；③8 语言选型表（一句话 + 适用场景）；④注册表用法（`ComponentRegistry::builtin().search(..)`、`norel-studio --export-registry registry.json`、按 `recommended_compositions` 组合）；⑤`norel.toml` 全 schema + 诊断码修复指南；⑥铁律（零 `PresetId` 分支、Token 驱动、图标按钮必须 `.aria_label`、`<= 450` 行、零 unsafe/unwrap）；⑦验证闭环（`contract.validate(caps)` → 修到 PASS）。

---

## 4. 支柱四（Studio 集成）：8 语言标题栏/Inspector + 右侧 `Code & Contract` 抽屉

### 4.1 标题栏 & Inspector（8 预设）

- `studio_shell/chrome_switcher.rs`：切换 Tab 水平 padding `7.0 → 5.5`；`< FULL_PRESET_BAR_MIN_WIDTH_PX` 时紧凑按钮升级为 **`NorelDropdownMenu` 预设选择器**（触发器 `NorelButton` = 当前 `display_name()` + chevron，`aria_expanded`；菜单 8 项，当前项勾选 `MenuItemCheckBox`，尾部 `NorelKbd` 显示 `CyclePreset` 快捷键）——`720×520` 下 1 次点击直达 8 语言。
- `studio_shell/chrome.rs`：`FULL_PRESET_BAR_MIN_WIDTH_PX: 1040.0 → 1180.0`（8 Tab @5.5px ≈ 530–560px；`1200×760` 下中心拖拽区 `>= 60px`，含新增 Code 图标钮 ~30px）；右簇新增 **Code 图标按钮**（优先 `IconName::Code`，不存在则 `FileCode`/`Braces`，以实际存在为准），`aria_label("Code & Contract")`，抽屉处于 Code 页时 `selected`。
- `inspector/sections.rs`：预设网格 3×2 → **4×2**，改为 `PresetId::ALL.chunks(2)` 循环（净减行）。
- `inspector/seed_section.rs`：8 色单行色票，`24px` 方块 + `6px` 间距（总宽 234px，`272/284px` Inspector 内零换行）；Custom 输入保持。
- `pages/foundations/materials.rs`：文案 `"Six"/"6-Preset"`（`L44,116`）→ `"Eight"/"8-Preset"`；对比卡已循环 `PresetId::ALL` 自动换行。
- `studio_shell/stage_shells.rs`：岛屿阴影改 `island_box_shadows(style)`；测试表补 `Terminal (0,0)`、`Ceramic` 实测 `(radius, gap)`。

### 4.2 统一右侧抽屉（复用 `studio-inspector-reveal`，**禁止**第二个并排抽屉）

```rust
// inspector/state.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum RightDrawerTab { #[default] Customize, CodeAndContract }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum CodeView { #[default] Rust, PropsA11y, Toml, Json }
impl CodeView { pub const ALL: [Self; 4]; pub const fn label(self) -> &'static str /* "Rust","Props & A11y","norel.toml","JSON" */; pub fn parse_slug(raw: &str) -> Option<Self> /* rust|props|toml|json */ }
pub struct CodeContractState {
    pub show_all: bool, pub selected_id: Option<&'static str>, pub view: CodeView,
    pub cached_text: SharedString, pub cached_report: Option<ContractValidationReport>, pub dirty: bool,
}
// InspectorState 追加: pub right_tab: RightDrawerTab, pub code: CodeContractState
```

- **宽度**（`studio_shell/mod.rs:286`）：Customize 维持 `284px`（`< 1060px` → `272px`）；CodeAndContract：`viewport >= 1080px` → **`360px`**，否则 **`276px`**。切换时宽度直接落位，内容以 Tab 滑动指示器过渡。
- **触发**：Titlebar Code 钮 / `Primary+Shift+E`（Studio `CommandRegistry` 新描述符 `studio.toggle_code_contract`，沿用 `ToggleInspector` 绑定模式）/ 命令面板（"Toggle Code & Contract"、"Show norel.toml"）/ CLI `--open-export`。**切换语义**：关闭 ⇒ 打开并进 Code；打开且在 Customize ⇒ 切到 Code；打开且在 Code ⇒ 关闭。
- **布局**（自上而下）：
  1. Inspector 头部下方：`NorelSegmentedControl`（Small，满宽）`[ Customize | Code & Contract ]`，滑动指示器。
  2. 组件药丸区：标题 `"On this page"`（当前页 `PageMeta.label`）+ 右侧 `"All (53)"` 切换；药丸 = `NorelChip`（可选中，flex-wrap，`gap = spacing.xs`）；当前页无条目（colors/typography）时自动 `show_all = true`；默认选中列表首项。
  3. 条目头：`name`（标题字号）+ 类别 `NorelBadge` + `module_path`（mono，muted）。
  4. 视图 `NorelTabs`（`Rust | Props & A11y | norel.toml | JSON`）。
  5. 代码面：`NorelSmoothScroll`（纵向、slim scrollbar）内单块；背景 dark 模式 `surface_container_lowest`、light 模式 `surface_container_low`；圆角 `radius.md`；边框按 `BorderStyle`：`BoldInk` → 2px `outline`，`EditorialRule` → 仅上下 1px，`None` → 无边框纯色调，其余 1px `outline_variant`；`norel_mono_font` + `typography.mono_px`、行高 `1.55`、内边距 `spacing.sm × spacing.md`；**软换行，零水平溢出**。
  6. 页脚：左 = 契约徽章（`report.badge()`：PASS → `success_container`，WARN → `warning_container`，FAIL → `danger_container`）；右 = `Copy` `NorelButton`（`cx.write_to_clipboard(ClipboardItem::new_string(..))` + `NorelRoot::push_toast("Copied {view label}")`）。
- **4 视图内容**：
  - `Rust`：`entry.example_rust`。
  - `Props & A11y`：属性行（`name` mono semibold · `type_name` mono muted · `default_value` 小徽章 · `description` muted 正文），其下徽章行 `⌨ {keyboard_nav}`、`Role: {a11y_role}`、`Scope ✓/—`、`Reduce motion ✓/—`，再下 `"Works well with"` 药丸（点击跳转该条目）。
  - `norel.toml`：`DesignContract::from_preset(&active_preset, "my-norel-app").to_toml()`（激活预设含已应用的 Custom Mixer），下方列出 `<= 3` 条诊断（code · field · message）。
  - `JSON`：`entry.to_json_pretty()`。
- **性能**：仅当抽屉打开且 `right_tab == CodeAndContract` 时计算并缓存（复用 `refresh_derived_cache` 延迟模式）；预设/条目/视图变化置 `dirty`；关闭态与 resize 帧零序列化开销；静止 `0.00%` CPU。
- 既有 Customize 页 `CodeExportTab { Json, RustSnippet }` 导出折叠区**保持不变**（DesignConfig 导出，零风险）。

### 4.3 CLI（`cli.rs`）

- 帮助/错误文案列出 8 预设、8 种子；新增：`--open-export`（启动即打开抽屉 Code 页）、`--export-view rust|props|toml|json`、`--export-registry <path>`（**无头**：写 `ComponentRegistry::builtin().to_json_pretty()`，stdout 打印路径，exit 0，不建窗）、`--export-contract <path>`（无头：按其余 CLI 参数解析的预设写 `norel.toml`）。
- 无头逻辑封装 `pub fn run_headless_exports(args: &CliArgs) -> Option<std::process::ExitCode>`（位于 `cli.rs`），`main.rs` 1 行接入；写失败 `eprintln!` + `ExitCode::FAILURE`，零 `unwrap`。
- `commands_presets.rs`（NEW）：迁出 `PRESET_COMMAND_ENTRIES` 并扩为 8（Terminal 别名 `["terminal","mono","终端","命令"]`，Ceramic `["ceramic","porcelain","陶瓷","青瓷"]`）；`commands.rs` 种子中文名：`Phosphor => "磷光绿"`、`Celadon => "青瓷"`。

---

## 5. 支柱五：零重叠 Wave 2–4 执行计划与验收矩阵

```mermaid
flowchart LR
  A1["2A design-presets-s4"] --> B
  A2["2A design-registry-s4"] --> B
  A3["2A design-contract-s4"] --> B
  B{"2A all done"} --> C1["2B ui-styles-s4"]
  B --> C2["2B ui-a11y-controls-s4"]
  C2 -->|"a11y_focus.rs landed"| C3["2B ui-a11y-nav-s4"]
  B --> C4["2B ui-registry-tests-s4"]
  C1 --> D{"2B all done"}
  C2 --> D
  C3 --> D
  C4 --> D
  D --> E1["3 studio-presets-s4"]
  D --> E2["3 studio-drawer-s4"]
  E1 --> F["4 verifier-s4 + docs-s4"]
  E2 --> F
```

### 5.1 文件所有权（独占，严禁越界）

| Wave | Worker | 独占可修改/新建文件 | 前提 / 交接 |
| --- | --- | --- | --- |
| **2A** | `design-presets-s4` | `norel-design/src/preset/{mod.rs, seed.rs NEW, terminal.rs NEW, ceramic.rs NEW, config.rs, builder.rs, precision.rs, tonal.rs, paper.rs, atmosphere.rs, tactile.rs, swiss.rs, tests.rs, tests_slice2.rs, tests_slice3.rs, tests_wcag.rs, tests_slice4.rs NEW}`、`spec/{style.rs, elevation.rs NEW, focus.rs NEW, scope.rs, differentiation.rs, mod.rs}`、`norel-design/src/lib.rs`；**2A 收尾编译修复权**：仅为恢复 `cargo check --workspace --all-targets` 而在下游补**新增 match 分支/字面量字段**（`apps/norel-studio/src/commands.rs` 种子名、`norel-ui/src/picker_style.rs` 测试分支、`norel-ui/src/theme_bridge.rs` 将 `ShadowElevation::Subtle =>` 改为 `Subtle \| SoftSculpted =>` 零增行、examples 穷举分支），不得做其他改动 | 本契约。**第 0 步**：建 `registry/mod.rs` 与 `contract/mod.rs` 单行 `//!` 桩 + `lib.rs` 声明 `pub mod registry; pub mod contract;`，随即在 board `@design-registry-s4 @design-contract-s4` 交出桩文件所有权；最后在二者 `[done]` 后追加根重导出 |
| **2A** | `design-registry-s4` | `norel-design/src/registry/**` | 桩落地后开工；仅依赖现有 API |
| **2A** | `design-contract-s4` | `norel-design/src/contract/**` | 桩落地后开工；先做 parser/formatter，`validator.rs` 在 presets（`ShadowElevation::ALL`、`.mono_ui`、`FocusRingSpec`）与 registry 落地后接入 |
| **2B** | `ui-styles-s4` | `norel-ui/src/{theme_bridge.rs, theme_shadows.rs NEW, theme_bridge_tests.rs NEW, theme_fonts.rs, scope.rs, overlays_style.rs, surface_style.rs, surface_style_tests.rs NEW, picker_style.rs}`、`norel-ui/examples/*.rs`（仅 8 语言文案/穷举修复） | 2A 全 `[done]`；新符号经 `norel_ui::theme_bridge::*` / `norel_ui::scope::*` 可达，完成后 board 通告 `@ui-a11y-controls-s4` 需根重导出的符号清单 |
| **2B** | `ui-a11y-controls-s4` | `norel-ui/src/{a11y_focus.rs NEW, a11y_focus_tests.rs NEW, lib.rs, feedback.rs, feedback_tests.rs NEW, button.rs, button_style.rs, button_style_tests.rs NEW, switch.rs, form_controls.rs, form_controls_tests.rs NEW, form_controls_radio.rs, form_inputs.rs, badge.rs}`（**独占 `lib.rs`**） | 2A 全 `[done]`。**第 1 步**落地 `a11y_focus.rs` + `pub mod a11y_focus;` 并 board 通告 `@ui-a11y-nav-s4`；`button_style.rs::resolve_button_radius(style, spec: &StyleSpec, scope)`：scope 覆写 > `style == spec.button_style ? spec.radius.button : style.canonical_radius_px()`；收尾追加 ui-styles 与 a11y 根重导出 |
| **2B** | `ui-a11y-nav-s4` | `norel-ui/src/{segmented.rs, segmented_tests.rs NEW, tabs.rs, tabs_tests.rs NEW, nav_rail.rs, nav_rail_tests.rs NEW, nav_rail_items.rs, nav_rail_styles.rs, nav_rail_hardware_swiss.rs, menu.rs, data_primitives_rows.rs}` | `a11y_focus.rs` 落地通告后编译；`NorelFeedbackLayer::a11y/focus_ring` 按 §2.3 冻结签名使用 |
| **2B** | `ui-registry-tests-s4` | `norel-ui/tests/registry_snippets.rs NEW`、`norel-ui/tests/reference_contract.rs NEW`、`docs/examples/norel.toml NEW`、`docs/agent/norel-ui-skill.md NEW`；**交接权**：`norel-design/src/registry/*_entries.rs` 中 `example_rust` 字符串文本修正（2A 结束后独占，仅限该字段） | 2A 全 `[done]`；片段勿用 Slice 4 新 a11y API（避免与 2B 并行耦合） |
| **3** | `studio-presets-s4` | `apps/norel-studio/src/{studio_shell/chrome_switcher.rs, studio_shell/stage_shells.rs, inspector/sections.rs, inspector/seed_section.rs, pages/foundations/materials.rs, pages/foundations/materials_preview.rs, pages/foundations/materials_matrix.rs, pages/mixer_state.rs}` | 2B 全 `[done]` |
| **3** | `studio-drawer-s4` | `apps/norel-studio/src/{main.rs, cli.rs, cli_tests.rs, commands.rs, commands_presets.rs NEW, commands_tests.rs, studio_shell/mod.rs, studio_shell/chrome.rs, studio_shell/actions.rs, studio_shell/actions_slice4.rs NEW, studio_shell/palette.rs, inspector/mod.rs, inspector/state.rs, inspector/drawer_tabs.rs NEW, inspector/code_contract.rs NEW, inspector/code_contract_views.rs NEW}` | 2B 全 `[done]` |
| **4** | `verifier-s4` | 只读（截图/报告写入 `docs/assets/slice4/**`） | Wave 3 全 `[done]` |
| **4** | `docs-s4` | `docs/modules/08-slice4-agent-a11y-styles.md NEW`、`docs/modules/README.md`、`docs/BACKEND_QUIRKS.md`（如有登记） | `verifier-s4` 报告后 |

**Studio 新文件预算**：`drawer_tabs.rs <= 160`、`code_contract.rs <= 400`（状态 + 药丸 + 头部 + 页脚）、`code_contract_views.rs <= 400`（4 视图 + 代码面）、`actions_slice4.rs <= 200`、`commands_presets.rs <= 160`；`studio_shell/mod.rs <= 445`、`actions.rs <= 440`、`inspector/mod.rs <= 445`、`inspector/state.rs <= 260`、`cli.rs <= 330`。

### 5.2 `ui-registry-tests-s4` 集成测试规格

- `tests/registry_snippets.rs`：
  1. 运行期：`ComponentRegistry::builtin()` 53 项、id 唯一、JSON 有效、组合引用有效（与 design 单测互为冗余以守护下游）。
  2. **编译期片段**：`#[allow(dead_code)] mod snippets { fn button() -> impl IntoElement { <与 entry.example_rust 完全一致的表达式> } … }`，覆盖 `SNIPPET_VERIFIED_IDS`（`>= 14`：`button, switch, checkbox, radio-group, segmented-control, tabs, badge, chip, nav-rail, surface, callout, progress, dropdown-menu, smooth-scroll, expand, scope-box, settings-pattern`；需 `Entity` 的片段以函数参数注入）。
  3. **防漂移**：对每个 verified id，`normalize_ws(entry.example_rust)` 必须是 `normalize_ws(include_str!("registry_snippets.rs"))` 的子串。
  4. 双后端均编译运行（`cargo test -p norel-ui --test registry_snippets` + `--no-default-features --features backend-gpui-pre`）。
- `tests/reference_contract.rs`：`include_str!("../../../docs/examples/norel.toml")` → `from_toml` OK → `validate(PlatformCapabilities::detect_baseline())` `passed() && warning_count() == 0` → `to_toml()` 与源文件逐字节相等（规范格式）。

### 5.3 `verifier-s4` 验收矩阵（全部 PASS 方可结项）

1. **构建门禁**：`pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend` **17/17+ PASS**；`cargo test -p norel-ui --no-default-features --features backend-gpui-pre` 全绿；`norel-design` 依赖恰为 3 项；`0` syntect。
2. **静态红线**：`0` unsafe；`0` 非测试 unwrap/expect；`norel-ui/src` 非测试 `0` `PresetId::`；cfg 隔离；全仓 `.rs <= 450` 行、函数 `<= 100` 行；`0` `window.paint_path`；差异化 8 枚举变体数与 Slice 3 相同（零新增）。
3. **单测**：192 组合 WCAG/OLED 矩阵 + 焦点环 `>= 3.0`；注册表 53；契约 round-trip（TOML 与 preset 双向，8×3）；参考契约 PASS 0 warning；`a11y_focus` roving 纯函数（禁用跳过、wrap、Home/End、修饰键忽略）。
4. **CLI**：`norel-studio --export-registry target/slice4/registry.json` exit 0 且 JSON 53 项；`--export-contract target/slice4/norel.toml --preset terminal` 产物经 `from_toml` 解析 OK。
5. **Win11 真机截图（`1200×760`，另 `720×520` 窄窗复检，0px 裁剪）**：
   - `Terminal` Dark + Light（`--preset terminal --page controls`）：全等宽 UI、反白 `01/02` 索引导航、2px 倒角、方块开关拇指；
   - `Ceramic` Light + Dark（`--preset ceramic --page materials` 与 `--page controls`）：不透明暖岛 + `SoftSculpted` 双层柔影与顶缘釉光、12px 施釉键帽、压印凹井；
   - **键盘焦点环**：在 `controls` 页依次 Tab 经过 Button/Switch/Checkbox/Radio(方向键)/Segmented/Stepper，覆盖 `Swiss`（InkDouble）、`Ceramic`（SoftOffset）、`Terminal`（CrispPerimeter）、`Atmosphere`（LuminousHalo）；**鼠标点击后 0 焦点环**；NavRail Up/Down + Enter 切页；DropdownMenu Down/Enter/Escape；
   - **抽屉**：`--open-export --export-view rust|props|toml` 三张（Ceramic + Terminal 各至少一张），零水平溢出、Copy toast 可见、契约徽章 PASS；
   - `720×520`：标题栏预设下拉 1 次点击切换 8 语言；抽屉 276px 无裁剪。
6. **AccessKit 抽查**（Accessibility Insights for Windows 或 `inspect.exe`）：Button/CheckBox/RadioButton/Tab/MenuItem/SpinButton 角色与名称正确，折叠 NavRail 项具名。
7. **性能与稳定**：`controls` 页（抽屉 Code 页打开）Terminal 与 Ceramic 静止 **`0.00%` CPU**；`tools/stress_phase2.ps1` **4/4 PASS**，0 崩溃、0 孤儿进程。
8. **报告**：`docs-s4` 产出 `08-slice4-agent-a11y-styles.md`（验收结果、截图索引、残余风险），更新 `docs/modules/README.md`。
