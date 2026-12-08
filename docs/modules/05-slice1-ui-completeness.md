# Slice 1 + 1B 垂直切片验收报告：四预设体系、结构级视觉与交互分化、原生 Backdrop 与 Studio 完整性升级

> **状态**：已通过独立真机全量验收（Slice 1：2026-12-07；Slice 1B 结构级分化与视觉精修：2026-12-08；Windows 11 双后端静态、基准、压测、交互与 `13/13` + `14/14` 全窗视觉门禁全绿，剩余缺陷 `0`）  
> **接口冻结契约**：[docs/modules/slice1-contracts.md](slice1-contracts.md)（Slice 1）、[docs/modules/slice1b-differentiation-contracts.md](slice1b-differentiation-contracts.md)（Slice 1B）  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/PATCHES.md](../PATCHES.md)

---

## 1. Slice 1 + 1B 三层交付总览

全部新增与演进能力均严格遵守 `#![forbid(unsafe_code)]`、单文件 `<= 450` 行、单函数 `<= 100` 行、`0` 非测试 `.unwrap()`/`.expect()`/`todo!()`/`dbg!()` 与 `norel-design` 零 UI 四端隔离规范：

| 层级 / Crate | 核心模块与位置 | 关键交付能力 |
| --- | --- | --- |
| **`foundation/norel-design`**<br>*(零 UI 纯 Rust，四端可编译)* | `spec/{differentiation.rs, style.rs, behavior.rs, backdrop_alpha.rs}`、`pal/{mod.rs, backdrop.rs, fonts.rs}`、`preset/{precision.rs, tonal.rs, paper.rs, atmosphere.rs, mod.rs, tests.rs, tests_wcag.rs}`、`color.rs`、`keymap/registry.rs` | - **4 预设 8 维体系与 Slice 1B 结构级分化枚举**：保留并深化 `Precision` / `Tonal`，交付 `Paper`（默认 `Light` / `Terracotta` / `Comfortable`，暖纸 `#FAF7F1` + 碳墨 `#231F1A`，`14.5px` / `LH 1.65`）与 `Atmosphere`（默认 `Dark` / `Sage` / `Standard`，矿石玻璃色盘 Dark `#10141D`/`#171C27`、Light `#E7EDF5`/`#F2F5FA`、OLED 严格 `#000000` `Opaque` 不变量）；新增 `spec/differentiation.rs` 冻结 6 组 4 态分化枚举：`ShellLayoutKind`（`DockedGrid` / `TonalBlocks` / `EditorialCanvas` / `FloatingIsland`）、`CardStyle`（`HairlineBox` / `BorderlessTonal` / `EditorialRule` / `SpecularGlass`）、`ButtonStyle`（`SharpOutlined` / `TonalPill` / `InkStamp` / `FrostedGlass`）、`InputStyle`（`CrispBox` / `FilledPill` / `UnderlineRule` / `GlassField`）、`SwitchStyle`（`MechanicalCompact` / `MaterialElastic` / `EditorialInk` / `FrostedGlass`）、`InteractionSignature`（`MechanicalCrisp` / `ElasticRipple` / `InkCrossFade` / `SpecularSpotlight`），并将 `NavStyle` 扩展为 4 变体（`ExpandedSidebar` / `TonalNavRail` / `EditorialNav` / `FloatingGlassRail`）。<br>- **6 级真透气 Win11 Mica/Acrylic 阶梯与跨平台衬线栈**：重标定 `BackdropSurfaceAlpha` 6 级透气阶梯（Mica：`Chrome 16%` / `Canvas 24%` / `Island 42%` / `Card 58%` / `Elevated 78%` / `Specular Rim 22%` 及 `border_alpha 42%`；Acrylic：`18% / 28% / 48% / 62% / 80% / 26%`）与 `StyleSpec::{surface_bg_for_backdrop, island_bg_for_backdrop, use_serif_headings, specular_rim_color, specular_rim_alpha}`、`SpacingTokens::island_gap_px`（`Atmosphere 8px`）；`pal/fonts.rs` 冻结四端 `heading_serif` 栈（Windows `Georgia` / macOS `New York` / Linux & Android `Noto Serif`）；提供 `PlatformCapabilities::windows_runtime`、`BackdropFallbackReason`（8 种降级原因）、`RgbaColor::composite_over` 与扩展 `NorelScope` / `FeedbackSpec`（向后兼容旧 JSON）。<br>- **120 组 WCAG + 透气合成自动化证明**：`27` 项单测覆盖 **60 组内置矩阵**（`4 presets × 5 seeds × 3 modes`）+ **60 组极端 Custom Hex Seed** + `Atmosphere`（`Mica`/`MicaAlt`/`Acrylic`）6 级透气阶梯叠加极端 DWM 底色及 `Opaque` 降级对比度证明与分化契约单测。 |
| **`foundation/norel-ui`**<br>*(GPUI 双后端适配层)* | `theme_fonts.rs`、`theme_bridge.rs`、`backdrop.rs`、`feedback{, _geom, _effects, _layers}.rs`、`button{, _style}.rs`、`input_frame.rs`、`switch{, _physics}.rs`、`surface.rs`、`titlebar.rs`、`nav_rail{, _items, _motion, _styles}.rs`、`keymap_bridge.rs`、`command_palette.rs`、`kbd.rs`、`skeleton.rs`、`empty_state.rs`、`layout.rs`、`upstream.rs`、`root.rs` | - **零 `unsafe` Win11 Backdrop 探测与零枚举衬线快路径**：仅在 Windows 目标使用既有安全 crate `windows-version 0.1` + `windows-registry 0.6` 探测 Win11 Build `>= 22621`、`HighContrast\Flags`、`EnableTransparency`、`GPUI_DISABLE_DIRECT_COMPOSITION` 与 `window.appearance()` 极性冲突，自动安全回退至 `Opaque`；`theme_fonts.rs` 实现 Windows `Georgia` / macOS `New York` 平台快路径（**`0` 次 `all_font_names()` 同步字体枚举**），导出 `norel_serif_font`、`active_heading_font`、`active_island_bg`。<br>- **4 签名 `NorelFeedbackLayer`（含 18 环零色带 `SpecularSpotlight`）**：同一原语完整覆盖 `MechanicalCrisp`（瞬态 `1px` 机械框）、`ElasticRipple`（点击原点水波纹 + 解析式欠阻尼按压弹簧）、`InkCrossFade`（底部 `2px` 暖墨下划线渐显 + 柔和墨洗）与 `SpecularSpotlight`（事件驱动光标追踪 Fluent Reveal 聚光灯，精修升级至 **18 环高斯衰减同心 SDF 软光斑** `exp(-2.6·t²)` + 精确 Porter-Duff 增量步长 `alpha <= 0.015` 彻底消除色带 + 近光标 `1px` 边框高光亮段；**零 `paint_path`、零常驻 `FastRoundedClip`、`0.0000%` 静止 CPU**）。<br>- **4 态自适应核心控件与建筑外壳**：新增 **`NorelButton`**（4 种 `ButtonStyle` 内置 `NorelFeedbackLayer` 与 `1px` 弯曲顶高光棱）与 **`NorelInputFrame`**（包裹上游 `Input` 保留完整 IME，实现 `CrispBox` / `FilledPill` / 零垂直抖动 `UnderlineRule` / `GlassField`）；升级 **`NorelSwitch`**（4 种精确几何与物理：`34×18` 矩形 `MechanicalCompact`、`52×30` 弹性对勾 `MaterialElastic`、`40×22` 镂空 `1.5px` 暖墨 `EditorialInk`、`44×24` 珠光微晕 `FrostedGlass`）、**`NorelSurface`**（4 种 `CardStyle`，含去盒化无左右壁 `EditorialRule` 与带 `1px` 顶高光棱 `SpecularGlass`）、**`NorelNavRail`**（4 种 `NavStyle`，含零填充选框+暖书签刻痕 `EditorialNav` 与 Mica 浮空 `FloatingGlassRail`）与 **`NorelTitlebar`**（`32/42/44/40px`，Paper 衬线报头、Atmosphere 无硬底线透明顶栏）。<br>- **桌面高价值原语与安全 `upstream.rs`**：零 Panic `keymap_bridge.rs`（`KeyBinding::load`）、`NorelCommandPalette`（无边框 `Command` + `0.00%` 滚动穿透）、`NorelKbd`、`NorelSkeleton`（默认静态 `0.00%` CPU）、`NorelEmptyState`、`NorelInsetFrame`、`NorelSplitLayout`，并显式黑名单封禁 `ProgressCircle` 与裸 `Skeleton`（详见 [docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) §6）。 |
| **`apps/norel-studio`**<br>*(14 页三栏可视化工作台)* | `studio_shell/{mod, chrome, stage, palette, actions}.rs`、`theme_ext.rs`、`inspector/{mod, sections, seed_section, backdrop_section, controls, state}.rs`、`pages/foundations/{materials*, motion*, typography}.rs`、`pages/components/{controls*, lists*, layout*}.rs`、`commands.rs`、`cli*.rs` | - **4 种 `ShellLayoutKind` 空间拓扑壳层**：`DockedGrid`（`0px` 缝全停靠）、`TonalBlocks`（无框色调区 + 左上 `20px` 画布圆角切口）、`EditorialCanvas`（温纸画布 + `820px` 舒适阅读栏 + Georgia 衬线报头与页标题）、`FloatingIsland`（Mica 透气底床或深矿石 `#10141D` 降级底床 + `8px` [`<800px` 收窄至 `4px`] 浮空圆角 `14px` Stage & Inspector 玻璃岛 + `1px` 顶部高光棱与阴影）。<br>- **全量 14 页与 Slice 1B 示范升级**：`Controls & Inputs` 全面采用 `NorelButton`（含 4 `ButtonStyle` 并排对比）、`NorelInputFrame` 与 4 态 `NorelSwitch`/`NorelFeedbackLayer`；`Motion & Feedback` 升级为 **4-Signature 交互实验室**与 **4-Style 开关实验室**；`Styles & Materials` 4 预设对比卡按各自原生 `CardStyle` / `ButtonStyle` / 衬线 / 高光棱独立渲染且 `1200×760` 下零 `...` 截断，并展示 6 级透气 Alpha 阶梯与 8 行跨平台降级矩阵；`Typography & Density` 真实渲染 `Paper` Georgia 衬线标题并展示 `Heading Serif Font` 与 `Island Gap`；保留 `Lists & Data Views`、`Layout Primitives` 与 5 套 Patterns。<br>- **Inspector、命令面板与确定性 CLI**：布局自适应 Inspector（4 预设 2×2、Custom `#RRGGBB` Hex `NorelInputFrame`、实时 Backdrop 诊断与 4 语言变形分段控件）、42 条双语命令与 `Ctrl/Cmd+K` 全局面板、完整 `--preset` / `--seed` / `--theme` / `--backdrop` / `--open-palette` / `--page` / `--inspector` 标志。 |

---

## 2. 四大设计语言结构级分化总览（Slice 1B）

| 维度 | `Precision` | `Tonal` | `Paper` | `Atmosphere` |
| --- | --- | --- | --- | --- |
| **`ShellLayoutKind`** | `DockedGrid`（`0px` 缝，`1px` 细线全停靠） | `TonalBlocks`（无框 5 级色调块 + `20px` 画布切口） | `EditorialCanvas`（温纸无框画布，`820px` 阅读栏） | `FloatingIsland`（`8px` 浮空圆角 `14px` 玻璃主岛 & Inspector 岛） |
| **`NavStyle`** | `ExpandedSidebar`（`196/52px`，`2px` 锐利指示条） | `TonalNavRail`（`80px` 居中图标轨，`999px` 弹簧胶囊） | `EditorialNav`（`212/52px` **零填充选框**，`2px` 暖书签刻痕 + 底墨线） | `FloatingGlassRail`（`204/56px` Mica 透气轨 + 毛玻璃高光胶囊 + 聚光灯） |
| **`CardStyle`** | `HairlineBox`（四边 `1px` 细线，`6px` 圆角） | `BorderlessTonal`（无边框，`20px` 圆角，柔和阴影） | `EditorialRule`（**去盒化**，无左右盒壁，仅上下 `1px` 暖墨横线） | `SpecularGlass`（半透明毛玻璃，`14px` 圆角 + `1px` 顶部高光棱） |
| **`ButtonStyle` / `InputStyle`** | `SharpOutlined`（`4px` 细边） / `CrispBox` | `TonalPill`（`999px` 胶囊） / `FilledPill` | `InkStamp`（印章/悬停底墨线） / `UnderlineRule`（仅底边横线） | `FrostedGlass`（`10px` 顶高光棱） / `GlassField` |
| **`SwitchStyle`** | `MechanicalCompact`（`34×18px` 矩形槽） | `MaterialElastic`（`52×30px` 弹性拉伸 + 对勾） | `EditorialInk`（`40×22px` 镂空 `1.5px` 暖墨槽 + 实心墨点） | `FrostedGlass`（`44×24px` 雾面槽 + 珠光微晕滑块） |
| **`InteractionSignature`** | `MechanicalCrisp`（瞬态 `1px` 机械框） | `ElasticRipple`（点击水波纹 + 欠阻尼微压回弹） | `InkCrossFade`（`2px` 底墨下划线渐显 + 淡洗） | `SpecularSpotlight`（18 环零色带高斯 SDF 聚光灯 + 边框亮段） |
| **Titlebar & 排版** | `32px` 停靠栏 · 无衬线 `12.5px` / LH `1.45` | `42px` 无框顶栏 · 无衬线 `13.5px` / LH `1.55` | `44px` **Georgia/New York 衬线报头** · `24px` 衬线页题 · `14.5px` / LH `1.65` | `40px` 无硬底线 Mica 透明顶栏 · 无衬线 `13.5px` / LH `1.52` |

---

## 3. Windows 11 Release 真机基准（`tools/bench_windows.ps1`）

测试口径：Windows 11 Build `26300`（`DXGI Adapter[0]` = `NVIDIA GeForce RTX 4060 Laptop GPU`，`7956 MiB` VRAM，适用独显 `<= 30 MiB` 门禁；`AppsUseLightTheme=0`、`EnableTransparency=1`、`HighContrast=Off`），`backend-gpui-fast` Release LTO 构建（Slice 1 二进制 `34.45 MB`；Slice 1B 二进制 `35.31 MB`），`WM_CLOSE` 优雅退出并校验孤儿进程数：

| 批次 | 场景（`1200×760`，`tools/bench_windows.ps1`） | 冷启 (ms) | Private WS 均值 / 峰值 (MiB) | 优雅退出（耗时） | 孤儿进程 |
| --- | --- | ---: | ---: | --- | ---: |
| Slice 1 | `--preset paper --page knowledge` | `453.4` | **`26.79` / `26.79`** | `True (99.4 ms)` | **`0`** |
| Slice 1 | `--preset atmosphere --theme dark --backdrop mica --page materials` | `309.4` *(首启 `477.8`)* | **`25.63` / `25.63`** | `True (81.9 ms)` | **`0`** |
| Slice 1 | `--preset precision --theme dark --page lists` | `448.1` | **`27.44` / `27.44`** | `True (98.2 ms)` | **`0`** |
| Slice 1 | `--preset tonal --theme dark --page layout` | `450.8` | **`25.17` / `25.17`** | `True (97.0 ms)` | **`0`** |
| Slice 1B | `--preset precision --theme dark --page controls` | `270.9` | **`27.71` / `27.71`** | `True (80.4 ms)` | **`0`** |
| Slice 1B | `--preset tonal --theme dark --page controls` | `274.1` | **`26.23` / `26.23`** | `True (78.1 ms)` | **`0`** |
| Slice 1B | `--preset paper --page controls` | `252.7` | **`26.96` / `26.96`** | `True (78.3 ms)` | **`0`** |
| Slice 1B | `--preset atmosphere --theme dark --backdrop mica --page controls` | `258.3` | **`27.09` / `27.09`** | `True (79.8 ms)` | **`0`** |
| Slice 1B | `--preset atmosphere --theme dark --backdrop mica --page workbench` | `277.7` | **`26.43` / `26.43`** | `True (77.7 ms)` | **`0`** |

> 全部 9 组 Slice 1 + Slice 1B 真机基准均稳定位于 **`25.17 – 27.71 MiB`**（Slice 1B 实测 `26.23 – 27.71 MiB`），严格低于独显 `<= 30 MiB` Private WS 门禁，`CleanExit = True`，`orphan_count = 0`。在 Intel UHD 等集显 UMA 环境下 D3D11 交换链与驱动池计入进程 `Private WS` 的口径差异见 [docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) 附注 §2。

---

## 4. 静态卫生、双后端门禁、空闲 CPU、交互与全窗视觉实证

1. **双后端自动化工作区门禁（`pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend`）：14/14 PASS**
   - `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`（双后端均为 `0` 警告）；
   - `cargo test --workspace`：**109/109 PASS**（`norel-design` 27、`norel-ui` 64、`norel-studio` 18；含 120 组 WCAG + 透气 Mica/Acrylic/Opaque 合成证明、18 环高斯聚光灯 SDF 内含与单调衰减、4 种 `SwitchStyle` 物理与分化契约；`backend-gpui-fast` 与 `backend-gpui-pre` 双后端均 109/109 全绿）；
   - `zero-syntect`、`zero-agpl/gpl`（`785 / 780 / 780` crates，`0` 违规协议）、`patch-policy`（[docs/PATCHES.md](../PATCHES.md) 校验通过）、`norel-ui` & `norel-studio` 双后端检查、`norel-design` 零 UI 隔离及 3 端跨平台目标检查（`aarch64-apple-darwin`、`aarch64-linux-android`、`x86_64-unknown-linux-gnu`）。
2. **静态代码卫生审计（`foundation/` + `apps/`，126 个 `.rs` 文件）**：
   - 全部 3 个 crate 根文件启用 `#![forbid(unsafe_code)]`，`0` `unsafe`，`0` 非测试 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；
   - 单文件最大 `450` 行（`0` 文件 `> 450`，含精修后的 `feedback_effects.rs` 447 行、`feedback_geom_tests.rs` 429 行、`materials_preview.rs` 345 行）；全部 Slice 1 与 Slice 1B 新增/修改的非测试函数均 `<= 100` 行（最大 `98` 行）；
   - 上游与渲染红线零触犯：`0` `syntect`、`0` `paint_path`、`0` `ProgressCircle`、`0` 裸 `Skeleton`、`0` `Separator::*dashed*`、`0` `KeyBinding::new`、全部 `Command::new` / `Accordion::new` 均传入 `.bordered(false)`；`0` 常驻 `.rounded().overflow_hidden()`（仅 `feedback_layers.rs:240` 在 `backend-gpui-fast` 有活跃水波纹期间按需挂临时裁剪）；`0` Windows/macOS `all_font_names()`（`theme_fonts.rs:89` 严格限定非 Win/macOS 平台）。
3. **静止空闲 CPU 与 Phase 2 压测回归**：
   - **`SpecularSpotlight` 18 环聚光灯与动效实验室空闲 CPU（`atmosphere` Dark Mica `--page motion`，2026-12-08 精修复测）**：
     * 扫过 `SpecularSpotlight` 垫并在垫内保持悬停静止 3 秒：**`0.0000%` CPU（`0.00 ms`）**；
     * 依次触发 `ElasticRipple` 点击 + `InkCrossFade` 悬停 + `NorelSwitch` 切换并移开光标静止 3 秒：**`0.0000%` CPU（`0.00 ms`）**，`CleanExit = True`，`0` 孤儿；
   - `--page lists` 静态 `NorelSkeleton` 稳态前台空闲 CPU：**`0.00%`**（`0.00 ms / 3000.5 ms`）；
   - `tools/stress_phase2.ps1`（Slice 1B 回归）：**4/4 PASS**（Motion 内存漂移 **`-0.96 MiB`**、Nav 漂移 **`0.00 MiB`** [`<= +3.0 MiB`]、前台空闲 **`0.016%`**、最小化后台空闲 **`0.024%`**、`Sheet`/`Dialog` 滚轮穿透 `0%` [`< 0.5%`]、`Esc` 关闭验证通过、`0` 孤儿）。
4. **`NorelCommandPalette` 真机交互验证（`--open-palette --page workbench`）**：
   - 弹窗及 10,000 行列表区域右键 + 8× 滚轮验证：**`0.00%` 滚轮穿透**；`Esc` 关闭画面差异 `99.98%`；
   - 标题栏入口点击自动聚焦 → 输入 `"Preset: Paper"` 实时过滤至 `1 command` → `Enter` 关闭并由 `Tonal Dark` 实时切换至 `Paper Light`（整窗亮度均值 `35.23 -> 231.44`，`0` 孤儿）。
5. **全窗视觉审图与缺陷闭环记录（Slice 1 `13/13` + Slice 1B `14/14`）**：
   - **Slice 1（13/13 全窗审图）**：覆盖 4 预设核心页面、OLED 纯黑 `#000000` 强制 `Opaque`、Light 极性冲突回退、Custom Hex `#0D9488`、`NorelCommandPalette` 及 3 组 `720×520` 窄窗 `0px` 裁剪；闭环清零 `materials.rs` 预览卡原生按钮对比度（提升至 `12.15:1` / `12.47:1` WCAG AAA）、`titlebar.rs`/`mini_workbench_list.rs` 函数长度与 `layout.rs` 文案反引号 3 项问题。
   - **Slice 1B（14/14 全窗分化审图）**：
     * **4 预设 `--page controls`（`1200×760`）+ `Atmosphere Opaque` 回退**：灰度下亦可瞬间辨识 4 个独立世界——`Precision` `32px` 停靠格与 `34×18` 矩形机械开关；`Tonal` `80px` 图标轨、`20px` 画布切口、`999px` 胶囊与 `52×30` 对勾开关；`Paper` `44px` Georgia 衬线报头、零填充选框 `EditorialNav`（`2px` 暖书签刻痕+底墨线）、去盒化上下横线卡片、底线输入框与镂空 `40×22` 暖墨开关；`Atmosphere` Mica（`Effective: Mica` 无降级）与 Opaque（`#10141D` 矿石底床 + `#171C27` 浮岛）均清晰呈现 `8px` 浮空圆角 `14px` 玻璃主/副岛、`1px` 顶部高光棱与 `44×24` 珠光开关；
     * **`--page motion` + 实时悬停 `SpecularSpotlight`、`--page materials`（`atmosphere` & `paper`）、`--page typography`（`paper`）**：确认 4 签名交互垫与 4 开关并排分化、真实 Georgia 衬线与 `Heading Serif Font: Georgia (active)` / `Island Gap: 0px · Editorial Canvas` 读数、6 级透气 Alpha 阶梯（`16%/24%/42%/58%/78%/22%`）；
     * **4 组 `720×520 --inspector closed` 窄窗**：4 预设全部 **`0px` 裁剪**，侧栏平滑收折至 `52/80/52/56px`，`FloatingIsland` 浮空内缩平稳收窄至 `4px`；
     * **首轮审图后完成的 2 项视觉精修（均已复验清零）**：
       1. `SpecularSpotlight` 由 4 环升级为 **18 环高斯衰减同心 SDF**（`feedback_effects.rs` 447 行，单环步长 `<= 0.015`），复抓 `motion-spotlight-hover-1200` 确认丝滑零色带径向柔光 + `1px` 顶部高光亮段，且悬停静止与交互后均保持 **`0.0000%` CPU**；
       2. `materials_preview.rs`（345 行）精简指标列标签为 `Shell` / `Controls` / `Radii` / `Feel`（`10.5px` 等宽字），复抓确认 4 张预设对比卡在 `1200×760` 下 **零 `...` 文本截断**。
   - 归档代表性真机截图：[docs/assets/studio-materials-atmosphere.png](../assets/studio-materials-atmosphere.png)、[docs/assets/studio-controls-paper.png](../assets/studio-controls-paper.png)、[docs/assets/studio-controls-atmosphere.png](../assets/studio-controls-atmosphere.png)、[docs/assets/studio-palette-tonal.png](../assets/studio-palette-tonal.png)。
