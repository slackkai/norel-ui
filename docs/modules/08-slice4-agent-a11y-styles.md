# Slice 4 垂直切片验收报告（4A + 4C）：Agent-Native 组件注册表与 `norel.toml` 设计契约、8 语言键盘/AccessKit 无障碍与 `Terminal` / `Ceramic`

> **状态**：已通过独立 Windows 11 双后端全量验收与收口打磨复验（2026-12-08；`check_workspace.ps1 -RequireDualBackend` **17/17 PASS**、`backend-gpui-fast` **219/219** & `backend-gpui-pre` **128 + 38** 单测全绿、`230/230` `.rs` 文件全部 `<= 450 L`、`0.00%` 静止空闲 CPU、`stress_phase2.ps1` **4/4 PASS**、Win11 实机视觉/键盘焦点环/108 节点 UIA 审计全绿，阻塞缺陷 **`0`**）  
> **接口冻结契约**：[docs/modules/slice4-agent-a11y-styles-contracts.md](slice4-agent-a11y-styles-contracts.md)  
> **Agent 协作指南与参考契约**：[docs/agent/norel-ui-skill.md](../agent/norel-ui-skill.md) · [docs/examples/norel.toml](../examples/norel.toml)  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1+）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/PATCHES.md](../PATCHES.md)

---

## 1. Slice 4 架构与四大支柱交付总览

Slice 4 沿 **4C（双新美学语言 + 全栈键盘/AccessKit 无障碍）** 与 **4A（零外部依赖 Agent-Native 组件注册表 + `norel.toml` 设计契约）** 双主线推进，在严守 `foundation/norel-design` 恰好 **3 个外部依赖**、差异化 8 枚举 **零新变体**、单一 `backend.rs` 能力缝、`0` `syntect`、`0` `unsafe`、`0` 非测试 `PresetId::*` 分支与 `0.00%` 静止 CPU 底线的前提下，完成四大支柱端到端闭环交付：

### 1.1 支柱一（4C 美学）：第 7 / 8 套异质设计语言 `Terminal` & `Ceramic`（6 → 8 语言，零差异化枚举膨胀）

在**零新增** 8 大差异化枚举变体（`ShellLayoutKind` 6、`NavStyle` 6、`CardStyle` 6、`ButtonStyle` 6、`InputStyle` 6、`SwitchStyle` 6、`BorderStyle` 5、`InteractionSignature` 6）的前提下，仅通过外科式扩展 `PresetId` (+2)、`SeedColor` (+2)、`ShadowElevation::SoftSculpted` (+1) 与正交布尔轴 `StyleSpec::use_mono_ui` / `NorelScope::use_mono_ui`（使 `NorelScope` 达 **21 轴**），打造两套在材质、排版、阴影与微几何上完全异质的新语言：

- **#7 `Terminal`（`foundation/norel-design/src/preset/terminal.rs`）— 单色等宽指令工作室**：
  - **全域等宽排版**：`use_mono_ui: true` 经 `theme_bridge.rs` 与 `scope.rs`（`norel_ui_font` / `norel_sans_font` / `scoped_ui_font`）投影至全部标签、标题、导航、按钮、徽章与 Tab，支持在 `NorelScopeBox` 嵌套子树内按作用域无缝切换等宽/无衬线；
  - **磷光着色中性板 + 默认 `Phosphor`（`#16A34A`）**：中性色由活跃种子色相以低彩度派生（Phosphor 下呈深黑曜磷光板岩，Light 下呈工程绿条蓝图制图纸），配琥珀磷光第三色；
  - **结构与微几何**：`DockedGrid` + `GridIndex` **反白（reverse-video）**编号索引导航（`01–14`）+ `HairlineBox`（`0–2px` 微倒角、`1px` 暗网格）+ `SharpOutlined` @2px + `CrispBox` + `MechanicalCompact` + `radius.pill = 2.0`（刻意让开关拇指/头像/状态点呈方块“块光标”形态）+ 瞬时机械动效（`50/80/120ms`）。
- **#8 `Ceramic`（`foundation/norel-design/src/preset/ceramic.rs`）— 雕塑感柔光陶瓷**：
  - **暖石器不透明浮岛 + 默认 `Celadon`（`#2E8B7A` 青瓷）**：采用固定暖石器（Light `#ECE7E0`/`#F6F3EE`/`#FBF9F6`）与哑光窑炭（Dark `#1A1918`/`#242220`）中性色，搭配不透明 `FloatingIsland` 拓扑与 `TonalNavRail`、`Comfortable` 呼吸感节奏与欠阻尼陶瓷弹簧；
  - **`ShadowElevation::SoftSculpted` 物理阴影（`spec/elevation.rs` + `norel-ui/src/theme_shadows.rs`）**：卡片采用三层合成阴影（接触阴影 + 暖色环境柔影 + 顶缘 `1px` `inset: true` 釉光高光），浮层追加第 4 层漫射柔影；岛屿容器统一经 `island_box_shadows(style)` 投影；
  - **跨范式工艺组合**：`16px` 卵石圆角 `BorderlessTonal` 卡片配暖色低对比 `BorderStyle::Hairline` 釉缘、`12px` 施釉 `RaisedKeycap` 按钮（`ButtonStyle::canonical_radius_px` 同步保留既有 6 语言按钮圆角零回归）、`RecessedWell` 压印凹井输入框与 `MaterialElastic` 卵石拇指。
- **全量自动化 WCAG / OLED 与焦点环证明（`preset/tests_wcag.rs`、`preset/tests_slice4.rs`）**：
  - **192/192 内置组合**（`8 预设 × 8 种子 × 3 模式`）+ **120/120 极端自定义 Hex 组合**（`8 × 5 × 3`，总计 **312 组**）全部通过 `ContrastReport::is_all_pass()` 与 OLED `#000000` `Opaque` 硬守卫；
  - **192/192 焦点环对比度证明**：全部内置组合 `FocusRingSpec::resolve(..)` 对 `gap_color.unwrap_or(surface)` 与 `surface_container` 均满足 **`>= 3.0:1`**（WCAG 2.2 焦点外观 `>= 2px`）。

### 1.2 支柱二（4C 键盘导航 & AccessKit 无障碍）：仅键盘可见焦点环与 11 交互控件全栈升级

- **6 态纯 Token 焦点环规格（`foundation/norel-design/src/spec/focus.rs`）**：`FocusRingKind::{InkDouble, HardwareLock, LuminousHalo, EditorialInk, SoftOffset, CrispPerimeter}` 100% 由 `(BorderStyle, CardStyle)` 推导（**0 `PresetId` 分支**），最小线宽 `>= 2.0px`：
  - `Swiss` → `InkDouble`（0 模糊双线实墨环）；`Tactile` → `HardwareLock`（1px 缝 + 强调锁环）；`Atmosphere` → `LuminousHalo`（发光主环 + 4px 外晕）；`Paper` → `EditorialInk`（1px 暖纸缝 + 精致墨环）；`Tonal` / `Ceramic` → `SoftOffset`（2px 缝随胶囊/卵石圆角偏移环）；`Precision` / `Terminal` → `CrispPerimeter`（2px 精确周界轮廓）。
- **统一焦点与无障碍底座（`foundation/norel-ui/src/a11y_focus.rs` + `a11y_focus_tests.rs`）**：
  - 提供 `is_keyboard_focused`、`use_keyed_focus_handle`、`focus_ring_box_shadows`（`Outset` / `Inset`）、`FocusRingExt::norel_focus_ring`（严格绑定 `.focus_visible(...)`，彻底根除鼠标点击出现残留焦点环缺陷）、`SuppressMouseFocusExt::suppress_mouse_focus`、`A11yProps` 以及 Roving Tabindex 纯函数（`RovingAxis` / `RovingMove` / `roving_move_for_key` / `roving_step_index` / `roving_tab_stop_index`，自动跳过禁用项、支持循环回绕与修饰键忽略）；
  - 全链路经 `gpui_kit::{Role, Toggled, Orientation, AccessibleAction}` 与 `A11yDisabledExt` 实现，**双后端 100% API 对等，零新增 `#[cfg(feature = "backend-gpui-*")]`，`norel-ui` 零直接 `accesskit` 依赖**。
- **11 大交互控件全量升级**：

| 控件家族 | 焦点与键盘模型 | 焦点环 | AccessKit 角色与语义 |
| --- | --- | :---: | --- |
| `NorelButton` (`button.rs`) | Keyed handle + `suppress_mouse_focus` + `.tab_stop(bool)`；内建 Enter/Space | `Outset` | `Role::Button`、`.aria_label`、回退链、`aria_selected`、`a11y_disabled` |
| `NorelSwitch` (`switch.rs`) | 继承 `BaseSwitch` 焦点；Enter/Space | `Outset`（`is_keyboard_focused` 门控） | `Role::Switch`、`aria_toggled`、`.aria_label` |
| `NorelCheckbox` (`form_controls.rs`) | Keyed handle + `suppress_mouse_focus`；Enter/Space | `Outset`（方框处） | `Role::CheckBox`、`aria_toggled(True/False/Mixed)`、`aria_label`、`a11y_disabled` |
| `NorelRadioGroup` (`form_controls_radio.rs`) | Roving 单 tab stop；`Both` 方向键 + Home/End 选择跟随焦点 | `Outset`（圆点处） | `Role::RadioGroup` + `aria_orientation`；项 `Role::RadioButton` + `position` + `a11y_disabled` |
| `NorelStepper` (`form_inputs.rs`) | 容器唯一 tab stop（−/+ `tab_stop(false)`）；Up/Down/Left/Right ±step、PageUp/Down ±10×step、Home/End | `Outset` | `Role::SpinButton` + numeric value/min/max/step + `.aria_label`；−/+ `"Decrement"`/`"Increment"` |
| `NorelChip` (`badge.rs`) | 经 `NorelFeedbackLayer` 聚焦（移除钮 `tab_stop(false)`）；Enter/Space + Backspace/Delete 移除 | `Outset` | `Role::Button` + `aria_toggled` + `aria_label`；移除钮 `"Remove {label}"` |
| `NorelFeedbackLayer` (`feedback.rs`) | 既有 `track_focus_handle` | `.focus_ring(..)` | 新增 `.a11y(A11yProps)` 统一挂载 |
| `NorelSegmentedControl` (`segmented.rs`) | Roving 单 tab stop；Horizontal + Home/End 选择跟随焦点 | `Inset` | `Role::RadioGroup`（Horizontal）；段 `Role::RadioButton` + `aria_toggled` + `position` |
| `NorelTabs` (`tabs.rs`) | Roving 单 tab stop；Horizontal + Home/End 选择跟随焦点 | `Inset` | `Role::TabList` + `Role::Tab` + `aria_selected` + `position` |
| `NorelNavRail` (`nav_rail*.rs`) | Roving 单 tab stop = 激活项；Vertical + Home/End 移焦、Enter/Space 激活（全部 6 种 NavStyle 改用 `.on_click`） | `Inset` | `Role::Navigation`（`"Primary navigation"`）；项 `Role::Tab` + `aria_selected` + **始终具名 `aria_label`** + `position` |
| `NorelDropdownMenu` (`menu.rs`) + `NorelListRow`/`NorelBreadcrumb` (`data_primitives_rows.rs`) | 菜单开时聚焦勾选/首可用项 + Up/Down/Home/End/Enter/Space/Escape；行与面包屑支持 Enter/Space | `Inset` | `Role::Menu` / `MenuItem` / `MenuItemCheckBox` + `aria_keyshortcuts` + `aria_expanded`；`Role::ListItem`；`Role::Navigation` + `Role::Link` |

### 1.3 支柱三（4A Agent-Native）：53 项组件注册表 + 零依赖 `norel.toml` 设计契约

`foundation/norel-design/Cargo.toml` 严格保持**恰好 3 个外部依赖**（`material-colors`、`serde`、`serde_json`，零 `toml` / `regex` / 新 crate），在纯 Rust 四端内核中交付完整的机器可读规范体系：

- **53 项 `ComponentRegistry`（`foundation/norel-design/src/registry/`）**：
  - 按 `RegistryCategory` 8 类（`Controls`、`Inputs`、`Navigation`、`DataDisplay`、`Overlays`、`MotionLayout`、`Patterns`、`AppShell`）覆盖全部 **53** 个公开 `norel_ui` 组件、原语、Pattern 与启动壳，提供 `builtin()`、`find()`、`by_category()`、`for_studio_page()`、相关性加权 `search()` 与 `to_json_pretty()`（`schema_version = 1`）；
  - 每条目记录真实 `module_path`、关键 `props`（`<= 6`）、grep 核验的 `supports_scope` / `respects_reduce_motion`、`keyboard_nav`、`a11y_role`、`recommended_compositions`、`studio_page_slug` 与可编译表达式 `example_rust`；
  - **CI 逐字编译与防漂移守卫（`foundation/norel-ui/tests/registry_snippets.rs`）**：在双后端下真实编译验证 **`17` 条**核心组件 `example_rust` 表达式（`SNIPPET_VERIFIED_IDS`：`button`、`switch`、`checkbox`、`radio-group`、`segmented-control`、`tabs`、`badge`、`chip`、`nav-rail`、`surface`、`callout`、`progress`、`dropdown-menu`、`smooth-scroll`、`expand`、`scope-box`、`settings-pattern`），并通过去空白子串断言杜绝注册表文档与真实 API 漂移。
- **零依赖 `norel.toml` `DesignContract`（`foundation/norel-design/src/contract/`）**：
  - `toml_parse.rs` 实现严格 TOML 子集词法/语法解析器（1-based 行号定位、重复段/键拒绝、未知键编辑距离 `<= 2` 建议、`seed` 与 `custom_seed_hex` 互斥检测）；
  - `mapping.rs` 实现规范格式化 `to_toml()` 与 `from_preset` / `to_preset` 双向无损投影（全 8 预设 × 3 模式 `from_preset().to_preset().style == p.style` 且 `from_toml(&c.to_toml()) == Ok(c)`）；
  - `validator.rs` 实现 **15 条**诊断规则（`E001`、`E010–E013`、`E020–E021`、`E040–E042`、`W030`、`W043`、`W050`、`W060`、`I051`），汇总 WCAG 对比度、`FocusRingSpec`、`ComponentRegistry` 引用完整性与宿主 Backdrop 降级，输出 `ContractValidationReport::badge()`（如 `PASS · AAA 12.3:1`）。
- **参考契约与 Agent Skill**：
  - [docs/examples/norel.toml](../examples/norel.toml)（`atelier-notes` · `ceramic` / `light` / `celadon` / `comfortable` / `opaque`）由 `foundation/norel-ui/tests/reference_contract.rs` 在双后端验证解析成功、**0 error / 0 warning PASS** 且与 `DesignContract::to_toml()` **逐字节一致**；
  - [docs/agent/norel-ui-skill.md](../agent/norel-ui-skill.md)（`151` 行）为编码 Agent 提供端到端一次成功指南（双 crate 心智模型、`NorelApp` + `norel.toml` 启动、8 语言选型表、注册表与 CLI、15 条诊断修复表、架构铁律与验证闭环）。

### 1.4 支柱四（Studio 集成 & 无头 CLI）：8 语言导航/Inspector + 统一 `Code & Contract` 抽屉

- **8 预设顶栏与 Inspector**：
  - 顶栏完整切换栏阈值调优为 `1180px`（`chrome.rs`），窄屏（含 `720×520`）切换为 `NorelDropdownMenu` 8 预设选择器（含当前项勾选与 `Cycle Next Preset` `Ctrl+Shift+P` 快捷键提示，一次点击直达 8 语言）；
  - Inspector 预设区升级为 **4×2 网格**（`inspector/sections.rs`），8 个策展种子色票单行无折行排布（`24px` × 8 + `6px` 间距 = `234px`，`inspector/seed_section.rs`）；
  - 命令注册表扩至 **51 条**中英双语命令（命令面板 50 项，含 `Terminal` / `Ceramic`、`Phosphor` / `Celadon`、`Toggle Code & Contract` `Primary+Shift+E` 与 `Show norel.toml`）。
- **统一右侧抽屉 `Customize | Code & Contract`（复用单一 `studio-inspector-reveal`）**：
  - 顶部分段器切换 `Customize`（`284px` / `<1060px → 272px`）与 `Code & Contract`（`>=1080px → 360px` / 窄窗 `276px`）；
  - 支持 `"On this page"` 与 `"All (53)"` 药丸过滤、`Rust | Props & A11y | norel.toml | JSON` 四视图切换（`Props & A11y` 含属性明细、键盘提示、`Role` / `Scope ✓` / `Reduce motion ✓` 徽章与可点击跳转的 `"Works well with"` 组合药丸）、底部实时契约验证徽章与 `Copy` 按钮（写剪贴板 + `NorelRoot::push_toast` 提示）；
  - 严格延迟缓存：抽屉关闭态与 resize 帧零序列化开销，打开态稳态 **`0.00%` 空闲 CPU**。
- **无头 CLI 导出与抽屉锚点（`apps/norel-studio/src/cli.rs`）**：
  - `--export-registry <path>`（无头写出 53 项 JSON，`exit 0`，不建窗）、`--export-contract <path>`（按当前 CLI 参数解析预设写出规范 `norel.toml`，`exit 0`，不建窗）；
  - `--open-export` 与 `--export-view rust|props|toml|json` 确定性启动抽屉视图。

---

## 2. Windows 11 Release 真机实证、无头 CLI、键盘/UIA 审计与压测基准

独立复验口径来自 `verifier-s4` 终验报告（board `#174`）及收口打磨后的完整双后端复跑：

### 2.1 Release 体积、无头 CLI 与 `Code & Contract` 稳态空闲 CPU

| 实测项 | 实测结果 | 门禁要求 | 结论 |
| --- | --- | --- | :---: |
| Release 产物（`backend-gpui-fast` LTO `norel-studio.exe`） | **`40.34 MiB`**（`42,303,488` bytes） | 稳定无膨胀 | **PASS** |
| 无头 `--export-registry` | `exit 0`、合法 JSON、**`53` components**、`schema_version = 1`、未建窗、`0` 孤儿进程 | 无头成功、53 项 | **PASS** |
| 无头 `--export-contract --preset terminal` | `exit 0`、合法 `norel.toml`（`schema_version = 1`、`preset = "terminal"`、`mode = "dark"`、`seed = "phosphor"`）、`0` 孤儿进程 | 无头成功、可回读 | **PASS** |
| 前台稳态空闲 CPU（`ceramic/light/controls --open-export --export-view toml`） | **`0.00%`** total / **`0.00%`** 1-core（`0.000000s / 4.008s` 采样） | `< 1.0%` | **PASS** |
| 前台稳态空闲 CPU（`terminal/dark/controls --open-export --export-view rust`） | **`0.00%`** total / **`0.00%`** 1-core（`0.000000s / 4.001s` 采样） | `< 1.0%` | **PASS** |

### 2.2 `tools/stress_phase2.ps1` 稳定性与防穿透回归（4/4 PASS）

| 压测项 | 实测结果 | 门禁要求 | 结论 |
| --- | --- | --- | :---: |
| Test 1 · 交互动效 / 导航内存漂移 & 前台空闲 CPU | `MotionDrift = -1.38 MiB`、`NavDrift = +0.30 MiB`、`IdleCPU = 0%` | 漂移 `<= +3.0 MiB`、`IdleCPU < 1.0%` | **PASS** |
| Test 2 · 最小化后台 CPU | `BgCPU = 0%` | `< 1.0%` | **PASS** |
| Test 3a & 3b · Sheet / Dialog 滚轮防穿透 & Esc 退出 | `ListDiff = 0%`、Esc 关闭 PASS | `ListDiff < 0.5%` | **PASS** |
| 崩溃与进程清理 | **`0`** 崩溃、**`0`** 孤儿进程 | `0` | **PASS** |

### 2.3 Windows 11 实机键盘焦点环、鼠标零环与 AccessKit UIA 审计

- **实机键盘 Tab vs 鼠标点击**：
  - 真实 Win32 `Tab` 顺畅穿行顶栏 → 单一 Roving `NorelNavRail` 停靠点 → 表单与控件；实拍验证 **`Swiss`**（`InkDouble` 零模糊双线墨环）、**`Ceramic`**（`SoftOffset` 青瓷卵石偏移环）、**`Terminal`**（`CrispPerimeter` 2px 磷光周界环）与 **`Atmosphere`**（`LuminousHalo` 发光外晕环）四种独立 `>= 2px` 焦点环形态；
  - 真实鼠标点击 Ceramic `Primary` 按钮触发回调（`"NorelButton (Raised Keycap) clicked: Primary"`）且呈现 **0 焦点环**（UIA `HasKeyboardFocus = <none>`），彻底验证 `.focus_visible` 仅键盘门控；
  - 实机 `NorelNavRail` `Down + Enter` 切页（`Controls → Nav`），窄窗 `720×520` 顶栏 `NorelDropdownMenu` 展示全部 8 预设 + `Cycle Next Preset`（`Ctrl+Shift+P`）并响应 `Down + Escape`。
- **实机 Windows 11 UIA 节点树抽查（`ceramic/light/controls`）**：
  - `Norel Studio`（`GpuiFast::Window`）下共暴露 **`108` 个 UIA 后代节点**：`Button`（36，含禁用项 `en=False, kb=False`、`Code & Contract`、`Decrement` / `Increment`）、`CheckBox`（7，含禁用项）、`Edit`（3）、`Group`（14，含 `'Primary navigation'`）、`RadioButton`（32）、`Slider`（1）、`Spinner`（1，收口打磨后已显式赋名 `'Workspace step count'`）、`TabItem`（14，全部 14 个 NavRail 项具名 `'Colors'..'Notes'`），打开下拉菜单时正确呈现 `MenuItem`。
- **`Code & Contract` 抽屉实拍核验**：
  - `Customize | Code & Contract` 分段切换、`"On this page"` / `"All (53)"` 药丸、`norel.toml` 零水平溢出软换行、`PASS · AAA 12.3:1` / `15.3:1` 实时徽章、`Props & A11y` 属性/角色/组合跳转与 `Copy` 剪贴板提示（`"Copied Props & A11y"`），以及 `720×520` 窄窗下 `276px` 抽屉零水平裁剪全部实拍通过。

---

## 3. 双后端门禁、静态红线审计与收口打磨复验

### 3.1 工作区自动化门禁与双后端单测（收口打磨后终验全绿）

1. **`pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend`**：**`17/17 PASS`**（`0 FAIL`, `0 SKIP`）：
   - 全量通过 `cargo fmt --check`、`cargo clippy -D warnings`、`cargo test --workspace`、`zero-syntect`（`0` 命中）、`zero-agpl/gpl`（`default: 785`、`norel-ui-pre: 780`、`norel-studio-pre: 780` crates，0 违规）、`patch policy`、双后端 `norel-ui` & `norel-studio` 检查、`norel-ui` 3 独立示例双后端编译、`zero-ui core isolation`（`norel-design` 洁净），以及 `aarch64-apple-darwin` / `aarch64-linux-android` / `x86_64-unknown-linux-gnu` 三端交叉检查。
2. **双后端全量测试结果**：
   - **`backend-gpui-fast`（默认）**：**`219/219 PASS`**（`norel-design` **`53`**、`norel-ui` **`128`** [`125` 单元 + `1` `reference_contract` + `2` `registry_snippets`]、`norel-studio` **`38`**）；
   - **`backend-gpui-pre`（备选）**：`norel-ui` **`128/128 PASS`**（`125` + `1` + `2`）& `norel-studio` **`38/38 PASS`**，`0` 失败，`0` 警告。

### 3.2 静态红线、依赖与规模硬审计（全工作区 `230` 个 `.rs` 文件）

| 审计项 | 实测结果 | 门禁要求 |
| --- | --- | --- |
| `foundation/norel-design/Cargo.toml` 外部依赖 | 恰好 **`3` 个**（`material-colors`、`serde`、`serde_json`） | `== 3` |
| `norel-ui` 直接 `accesskit` 依赖 / `Cargo.lock` `syntect` | **`0`** / **`0`** | `0` |
| 8 大差异化枚举新增变体数 | **`0`**（`ShellLayoutKind` 6 / `NavStyle` 6 / `CardStyle` 6 / `ButtonStyle` 6 / `InputStyle` 6 / `SwitchStyle` 6 / `BorderStyle` 5 / `InteractionSignature` 6） | `0` |
| `unsafe` / 非测试 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()` | **`0`** / **`0`** | `0` |
| `foundation/norel-ui/src/` 非测试 `PresetId::*` 分支 | **`0`** | `0` |
| `#[cfg(feature = "backend-gpui-*")]` 隔离 | 除 `backend.rs` / `lib.rs` 与 Studio 根互斥守卫（`main.rs:5-11`）外 **`0`** 命中 | 单一适配缝 |
| 常驻 `.rounded().overflow_hidden()` / 未批准 `paint_path` | **`0`**（仅 `backend.rs:79` 瞬态动画与 `progress_render.rs:311` 量化 Slug Bézier） | `0` |
| 单文件行数门禁（`foundation/` + `apps/` 共 **230** 个 `.rs` 文件） | **`230/230` 全部 `<= 450 L`**（最大 **`449 L`**，`0` 文件超限） | `<= 450 L` |
| 单函数行数门禁（`clippy::too_many_lines` + 物理行数收口） | `clippy::too_many_lines` **`0` 警告**；Slice 4 新增/修改函数全数 **`<= 90` 物理行**（收口提取 `materials_matrix.rs::live_host_telemetry_rows` 后 `render_live_host_card` 降至 **`43 L`**） | `<= 100 L` |

### 3.3 `#174` 后两项轻量收口打磨与透明残余观察

- **已在终版提交前闭环的 2 项收口打磨**：
  1. `apps/norel-studio/src/pages/foundations/materials_matrix.rs`（`424 L`）：自 `render_live_host_card`（原 `103` 物理行）拆出 `live_host_telemetry_rows`（`46 L`），`render_live_host_card` 降至 **`43` 物理行**；
  2. `apps/norel-studio/src/pages/components/controls.rs:100` 将页头副标题更新为 `"Adaptive 8-language..."`，并在 `apps/norel-studio/src/pages/components/controls_forms.rs:108` 为 `controls-kit-stepper` 补充 `.aria_label("Workspace step count")`，使 UIA `Spinner` 直接呈现可读名称。
- **保留记录的 2 项非阻塞未来观察**：
  1. **`Terminal` `CrispPerimeter` 在 `Primary` 实底按钮与开启态 `NorelSwitch` 上的融合**：按冻结契约 §2.1（`offset_px = 0, gap_color = None, color = primary`），在 `Secondary`/`Outline`/`Ghost` 控件上呈现锐利 2px 磷光框，在 `Primary` 实绿填充控件上外缘与背景同色融合；后续可视需要考虑为 `CrispPerimeter` 引入暗色内缝或高亮度外环；
  2. **极窄 `720×520` 视口下抽屉纵向紧凑度**：水平 `0px` 裁剪且页脚完整，但在 `520px` 极低高度下第 3 行组件药丸贴近滚动裁剪边、`NorelTabs` 中 `JSON` 项折行至第二行；属极低视口纵向空间取舍，不影响交互。

---

## 4. 归档代表性真机截图索引

以下 4 张 Windows 11 Release 实拍截图已归档至 `docs/assets/` 并链接至根 [README.md](../../README.md)：

- [docs/assets/studio-controls-terminal.png](../assets/studio-controls-terminal.png) — `Terminal` Dark 全等宽控件页（`Phosphor` 磷光板岩、反白 `01–14` `GridIndex` 导航、2px 微倒角、方块“块光标”开关拇指）
- [docs/assets/studio-controls-ceramic.png](../assets/studio-controls-ceramic.png) — `Ceramic` Light 雕塑感陶瓷控件页（暖石器不透明浮岛、`SoftSculpted` 双层暖影 + 顶缘釉光、`12px` 施釉键帽、`Celadon` 青瓷强调色）
- [docs/assets/studio-drawer-contract.png](../assets/studio-drawer-contract.png) — 统一右侧抽屉 `Customize | Code & Contract`（`Ceramic` 下 `norel.toml` 规范视图、零水平溢出、`PASS · AAA 12.3:1` 徽章与 `Copy` 按钮）
- [docs/assets/studio-focus-swiss.png](../assets/studio-focus-swiss.png) — `Swiss` Light 实机键盘 `Tab` 焦点环（`InkDouble` 零模糊双线实墨环，鼠标点击零焦点环）
