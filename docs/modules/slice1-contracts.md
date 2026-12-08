# Slice 1 核心接口冻结契约：4 预设体系、原生 Backdrop、命令面板与 Studio 升级（Single Source of Truth）

> **状态**：已冻结（2026-12-07，Wave 1 架构定稿）  
> **适用范围**：`foundation/norel-design/**`、`foundation/norel-ui/**`、`apps/norel-studio/**` 与 `docs/BACKEND_QUIRKS.md`  
> **上位规范**：[docs/SUITE_BLUEPRINT.md](../SUITE_BLUEPRINT.md)（v3.0）、[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/modules/phase1-contracts.md](phase1-contracts.md)、[docs/modules/phase2-contracts.md](phase2-contracts.md)、[docs/modules/phase3-contracts.md](phase3-contracts.md)  
> **上游实证基线**：基于 `@upstream-scout`（board `#4`）对本机 Cargo 缓存中 `gpui-kit 0.12.0`、`gpui-fast 0.1.20`、`gpui-pre 0.3.15`、`gpui-pre-windows 0.3.15`、`gpui-component 0.12.0`、`gpui-base 0.12.0`、`windows-version 0.1.7`、`windows-registry 0.6.1` 及本地 `patches/gpui-fast-windows` 的逐行源码核验冻结。

---

## 0. Slice 1 全局工程红线与上游禁令（不可突破）

1. **安全与代码质量门禁**：
   - 全工作区强制 `#![forbid(unsafe_code)]`（Windows OS 版本 / 高对比度 / 透明效果探测一律通过 `Cargo.lock` 既有 `MIT OR Apache-2.0` 安全 crate `windows-version` + `windows-registry` 在 `norel-ui` 内完成；`norel-design` 保持 `0` OS / `0` UI 依赖并四端常绿）；
   - 零 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；`cargo clippy --workspace --all-targets -- -D warnings` 0 警告；
   - 单文件 `<= 450` 行、单函数 `<= 100` 行（超出必须拆分子模块，禁止事后豁免）；
   - 双后端 `backend-gpui-fast`（默认）与 `backend-gpui-pre` 同时编译与单测全绿；`0` `syntect`、`0` AGPL/GPL/LGPL/SSPL 依赖。
2. **渲染、内存与低功耗红线**：
   - **零 `window.paint_path`**（规避 `gpui-fast` 48 MiB `path_cache` 滞留）：严禁重导出或使用 `gpui_component::progress::ProgressCircle` 及 `Separator::{dashed, horizontal_dashed, vertical_dashed}`；
   - **零常驻 `FastRoundedClip`**：任何静态或高频重排节点严禁在同一元素上同时链式调用 `.rounded(...)` 与 `.overflow_hidden()` / `.truncate()`；挂载上游 `Command` 与 `Accordion` 时**强制传入 `.bordered(false)`**（两者默认 `bordered: true` 会触发常驻 `FastRoundedClip`），外部如需边框/圆角由 `NorelSurface` 或 `NorelInsetFrame` 承载；挂载 stateless `Table` 时严禁在 `Table` 自身叠加 `.rounded()`；
   - **严禁裸用上游 `gpui_component::skeleton::Skeleton`**：源码 `skeleton.rs:48-57` 无条件运行无限 `Animation::new(2s).repeat()` 且完全缺少 `cx.reduce_motion()` 与 `window.is_window_active()` 检查，直接破坏静止 `0.00%` CPU 红线。Slice 1 统一使用 `NorelSkeleton`（默认静态 `0.00%` CPU，显式开启脉冲时严守失焦/Reduced Motion 即刻停帧）；
   - **动态文案零硬编码像素宽**：多态标签/快捷键/排序指示器/切换按钮统一使用 `NorelStableSlot` 或弹性 `flex_1().min_w(px(0.0))` 槽；
   - **窗口尺寸与性能底线**：`1200×760` 与 `720×520` 最小窗下所有 14 页与弹窗 `0px` 裁剪；静止稳态 `0.00%` CPU；独立显卡基线 `Private WS <= 30 MiB`（集显 UMA 按 [BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md) 附注 §2 口径记录 `DXGI Adapter[0]`）；`0` 孤儿进程。
3. **上游键盘与 Backdrop 陷阱硬隔离**：
   - 严禁调用 `KeyBinding::new` 绑定逻辑快捷键（该函数仅接受 `&'static str`、解析失败直接 panic、且拒绝 `"secondary-"`）；所有快捷键统一通过 **`KeyBinding::load(..., cx)`**（返回 `Result`，0 panic）；
   - 严禁在未通过 `PlatformCapabilities` 校验前设置非 `Opaque` 的 `WindowBackgroundAppearance`（上游 `gpui-fast-windows` / `gpui-pre-windows` 在 Win10 `< 22621`、高对比度或 `GPUI_DISABLE_DIRECT_COMPOSITION=1` 下会将后缓冲清空为全透明或纯黑）；
   - 每次调用 `window.set_background_appearance(...)` 后**必须紧跟 `window.refresh()`**；当解析结果为 `Opaque` 时，窗口根壳层与表面必须绘制 `alpha = 1.0` 实色底（隔离 `gpui-pre-windows 0.3.15` 不重置 `DWMWA_SYSTEMBACKDROP_TYPE` 的缺陷）。

---

## 1. 契约一：`foundation/norel-design` 公开 API 扩展（零 UI、四端纯 Rust）

依赖保持不变（仅 `material-colors = "0.5"`, `serde`, `serde_json`），严禁引入任何 `windows*` 或 `gpui*` 依赖。

### 1.1 `color.rs`：Alpha 合成辅助（用于半透明 WCAG 数学证明）
```rust
impl RgbaColor {
    /// Standard Porter-Duff `src-over` alpha compositing of `self` over opaque `backdrop`.
    /// Used to prove WCAG 2.1 contrast of translucent `Atmosphere` surfaces over worst-case DWM colors.
    #[must_use]
    pub fn composite_over(self, backdrop: Self) -> Self;
}
```

### 1.2 `pal/mod.rs`：`BackdropCapability` 解析、`BackdropFallbackReason` 与运行时能力字段
```rust
impl BackdropCapability {
    /// All 5 backdrop capabilities in display order.
    pub const ALL: [Self; 5] = [
        Self::Opaque,
        Self::Mica,
        Self::MicaAlt,
        Self::Acrylic,
        Self::Vibrancy,
    ];

    /// Canonical CLI/config slug (`"opaque"`, `"mica"`, `"mica-alt"`, `"acrylic"`, `"vibrancy"`).
    #[must_use]
    pub const fn slug(self) -> &'static str;

    /// Parses `"opaque"`, `"mica"`, `"mica-alt"`/`"micaalt"`/`"mica_alt"`,
    /// `"acrylic"`/`"blur"`/`"blurred"`, or `"vibrancy"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self>;
}

/// Deterministic diagnostic reason explaining why a translucent backdrop degraded to `Opaque`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackdropFallbackReason {
    /// Requested translucent material is active without degradation.
    #[default]
    None,
    /// Caller explicitly requested `BackdropCapability::Opaque`.
    ExplicitOpaque,
    /// `ThemeMode::Oled` mandates pure `#000000` opaque canvas.
    OledRequiresOpaque,
    /// OS High Contrast accessibility mode is enabled.
    HighContrastActive,
    /// OS transparency effects are disabled (or `GPUI_DISABLE_DIRECT_COMPOSITION` is set).
    TransparencyDisabledByOs,
    /// Windows build is below `WINDOWS_MICA_MIN_BUILD` (22621).
    UnsupportedOsVersion,
    /// Requested material is unsupported on this OS family (e.g. Mica on Linux/macOS, Vibrancy on Windows).
    UnsupportedPlatformMaterial,
    /// In-app Light/Dark polarity conflicts with OS DWM polarity (`DWMWA_USE_IMMERSIVE_DARK_MODE`).
    AppearancePolarityMismatch,
}

impl BackdropFallbackReason {
    /// Human-readable status sentence for Studio Inspector and `Styles & Materials`.
    #[must_use]
    pub const fn description(self) -> &'static str;
}
```

`PlatformCapabilities` 向后兼容扩展（全部新增字段带 `#[serde(default)]`）：
```rust
pub struct PlatformCapabilities {
    pub platform: PlatformKind,
    pub preferred_backdrop: BackdropCapability,
    pub supports_mica: bool,
    pub supports_mica_alt: bool,
    pub supports_acrylic: bool,
    pub supports_vibrancy: bool,
    pub high_contrast: bool,
    pub system_reduce_motion: bool,
    /// Whether OS compositor transparency effects are enabled (default `true` for legacy JSON).
    #[serde(default = "default_true")]
    pub transparency_enabled: bool,
    /// Optional detected Windows OS build number (e.g. `Some(26300)`), `None` on non-Windows/baseline.
    #[serde(default)]
    pub os_build_number: Option<u32>,
}

impl PlatformCapabilities {
    /// Full Windows runtime constructor: Mica/MicaAlt/Acrylic require
    /// `build_number >= WINDOWS_MICA_MIN_BUILD && !high_contrast && transparency_enabled`.
    #[must_use]
    pub const fn windows_runtime(
        build_number: u32,
        high_contrast: bool,
        transparency_enabled: bool,
    ) -> Self;

    /// Existing constructor preserved (delegates to `windows_runtime(build_number, high_contrast, true)`).
    #[must_use]
    pub const fn windows_build(build_number: u32, high_contrast: bool) -> Self;

    /// Resolves `requested` against host capabilities AND `mode` (OLED always forces `Opaque`),
    /// returning `(resolved_backdrop, diagnostic_reason)`.
    #[must_use]
    pub const fn explain_backdrop(
        self,
        requested: BackdropCapability,
        mode: ThemeMode,
    ) -> (BackdropCapability, BackdropFallbackReason);
}
```
> `resolve_backdrop(self, requested)` 同步检查 `!self.transparency_enabled` 并在禁用时返回 `BackdropCapability::Opaque`。

### 1.3 `spec/style.rs`：`BackdropSurfaceAlpha` 与 `StyleSpec` 透明表面辅助
```rust
/// Per-tier surface alpha multipliers applied ONLY when an active translucent backdrop is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BackdropSurfaceAlpha {
    /// Root window canvas (`SurfaceLevel::Canvas`). Opaque: `1.0`; Mica: `0.72`; Acrylic: `0.78`.
    pub canvas: f32,
    /// Titlebar / Sidebar chrome (`SurfaceLevel::Low`, `Lowest`). Opaque: `1.0`; Mica: `0.62`; Acrylic: `0.68`.
    pub chrome: f32,
    /// Standard cards & panels (`SurfaceLevel::Default`). Opaque: `1.0`; Mica: `0.82`; Acrylic: `0.86`.
    pub card: f32,
    /// Elevated popovers / modals / active controls (`SurfaceLevel::High`, `Highest`). Opaque: `1.0`; Mica: `0.90`; Acrylic: `0.92`.
    pub elevated: f32,
    /// Translucent specular rim hairline border opacity (`0.55` translucent / `1.0` opaque).
    pub border_alpha: f32,
}

impl BackdropSurfaceAlpha {
    pub const OPAQUE: Self = Self {
        canvas: 1.0,
        chrome: 1.0,
        card: 1.0,
        elevated: 1.0,
        border_alpha: 1.0,
    };
    pub const MICA: Self = Self {
        canvas: 0.72,
        chrome: 0.62,
        card: 0.82,
        elevated: 0.90,
        border_alpha: 0.55,
    };
    pub const ACRYLIC: Self = Self {
        canvas: 0.78,
        chrome: 0.68,
        card: 0.86,
        elevated: 0.92,
        border_alpha: 0.58,
    };

    #[must_use]
    pub const fn for_backdrop(backdrop: BackdropCapability) -> Self;

    #[must_use]
    pub const fn alpha_for_level(self, level: SurfaceLevel) -> f32;
}
```
在 `StyleSpec` 上新增字段与纯方法：
```rust
pub struct StyleSpec {
    // ... 原有全部字段保持不变 ...
    /// Surface alpha ladder synced to `resolved_backdrop` (`OPAQUE` whenever `resolved_backdrop == Opaque`).
    pub backdrop_alpha: BackdropSurfaceAlpha,
}

impl StyleSpec {
    /// Returns the surface color at `level` with `backdrop_alpha` applied when `translucent` is true,
    /// or fully opaque (`a = 255`) when `translucent` is false.
    #[must_use]
    pub fn surface_bg_for_backdrop(&self, level: SurfaceLevel, translucent: bool) -> RgbaColor;
}
```

### 1.4 `preset/mod.rs` + `paper.rs` + `atmosphere.rs`：完整 4 预设 8 维规格

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetId {
    #[default]
    Precision,
    Tonal,
    /// Warm paper/ink reading-first language tailored for long-form docs, notes, and `KnowledgePattern`.
    Paper,
    /// Translucent Mica/Acrylic/Vibrancy material language with soft diffused elevation & safe Opaque fallback.
    Atmosphere,
}

impl PresetId {
    pub const ALL: [Self; 4] = [Self::Precision, Self::Tonal, Self::Paper, Self::Atmosphere];

    #[must_use]
    pub const fn label(self) -> &'static str; // "Precision" | "Tonal" | "Paper" | "Atmosphere"
    #[must_use]
    pub const fn description(self) -> &'static str;
    #[must_use]
    pub const fn default_density(self) -> Density;
    #[must_use]
    pub const fn default_seed(self) -> SeedColor;
    /// Default appearance mode (`Paper => Light`, others `=> Dark`).
    #[must_use]
    pub const fn default_mode(self) -> ThemeMode;
    /// Default requested backdrop (`Atmosphere => Mica` on Windows / `Vibrancy` on macOS / `Opaque` elsewhere; others `=> Opaque`).
    #[must_use]
    pub const fn default_backdrop(self) -> BackdropCapability;
    /// Parses `"precision"`, `"tonal"`, `"paper"`, or `"atmosphere"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self>;
}

impl DesignConfig {
    pub const fn precision() -> Self;
    pub const fn tonal() -> Self;
    pub const fn paper() -> Self;
    pub const fn atmosphere() -> Self;
    pub const fn for_preset(preset: PresetId) -> Self; // uses preset.default_mode(), default_seed(), default_backdrop()
}

impl DesignPreset {
    pub fn precision(mode: ThemeMode) -> Self;
    pub fn tonal(mode: ThemeMode, seed: SeedColor) -> Self;
    pub fn paper(mode: ThemeMode) -> Self;
    pub fn atmosphere(mode: ThemeMode, caps: PlatformCapabilities) -> Self;
}
```

#### 四大预设 8 维差异冻结对照表

| 维度 | `Precision`（既有） | `Tonal`（既有） | `Paper`（新增 `preset/paper.rs`） | `Atmosphere`（新增 `preset/atmosphere.rs`） |
| --- | --- | --- | --- | --- |
| **默认 Mode / Seed / Density** | `Dark` / `Cobalt` / `Compact` | `Dark` / `Indigo` / `Standard` | **`Light` / `Terracotta` / `Comfortable`** | **`Dark` / `Sage` / `Standard`** |
| **Surface Policy & Border** | `Hairline` · `1px` 描边 | `TonalElevation` · 无框 | **`Hairline` · 暖石色 `1px` 细边** | **支持时 `TranslucentBackdrop`（降级时 `TonalElevation`）· 霜面细边** |
| **Card / Overlay Shadow** | `None` / `Medium` | `Subtle` / `Floating` | **`None` / `Medium`** | **`Subtle` / `Floating`（柔和扩散）** |
| **Core Palette** | 冷中性石墨/纸白 + HCT Accent | `SchemeTonalSpot` 5 级同色相 | **Light 暖纸 `#FAF7F1` + 碳墨 `#231F1A`；Dark 暖深咖 `#181613` + 羊皮纸 `#EFEAE0`；OLED `#000000`；HCT 文学低饱和 Accent（`chroma 24..44`，Light `tone(38)` + `#FFFDF9`，Dark `tone(74)` + `tone(12)`）** | **Light 清透云雾 `#F5F7FA` + `#151820`；Dark 矿石深空 `#14171F` + `#ECEFF5`；OLED `#000000`；HCT 清透 Accent（Light `tone(40)` + `#FFFFFF`，Dark `tone(74)` + `tone(12)`）** |
| **Radii (`md / card / button`)** | `6 / 8 / 6` px | `12 / 20 / 999` px | **`8 / 10 / 8` px** | **`10 / 14 / 10` px** |
| **Typography（默认密度）** | `12.5px` · `LH 1.45` | `13.5px` · `LH 1.55` | **`14.5px` · `LH 1.65`（阅读优先宽行距，heading `22px`）** | **`13.5px` · `LH 1.52`（heading `19px`）** |
| **Motion (`fast/norm/slow`, springs)** | `100/150/220ms` · `150ms ζ=1.0` | `140/220/320ms` · `240ms ζ=0.80` | **`140/210/300ms` · 临界阻尼 `210ms ζ=1.0` / `240ms ζ=1.0`（零过冲沉静阅读感）** | **`130/200/290ms` · 轻盈阻尼 `200ms ζ=0.90` / `240ms ζ=0.88`** |
| **Feedback & NavStyle** | `ExpandedSidebar` · 无波纹/紧凑开关 | `TonalNavRail` · 水波纹+弹性开关 | **`ExpandedSidebar` · 低对比微交互（`hover 0.05`）、无波纹、紧凑开关** | **`ExpandedSidebar` · 霜面染色态（`use_state_layer_tint: true`）、无波纹、紧凑开关** |

> **OLED 强不变量（全 4 预设通用）**：当 `config.mode == ThemeMode::Oled` 时，`resolve_precision` / `resolve_tonal` / `resolve_paper` / `resolve_atmosphere` 均**必须**通过 `caps.explain_backdrop(config.requested_backdrop, config.mode)` 解析 `resolved_backdrop`（因此 OLED 永远产出 `BackdropCapability::Opaque` 与 `BackdropSurfaceAlpha::OPAQUE`，且 `surface == surface_container_lowest == #000000`）。

### 1.5 `preset/tests.rs`：60 组合 + Custom Seed + 半透明合成 WCAG 自动化门禁
1. **60 组合矩阵**：`PresetId::ALL` (4) × `SeedColor::BUILTIN` (5) × `[Light, Dark, Oled]` (3) = **60 组合**，每组合强制断言：
   - `on_surface` vs `surface` `>= 7.0:1`（AAA）；
   - `on_surface_muted` vs `surface` 与 `surface_container_low` `>= 4.5:1`（AA）；
   - 全部 11 组语义色对（`primary`, `primary_container`, `secondary_container`, `tertiary_container`, `danger*`, `success*`, `warning*`, `inverse_surface`）满足对应 `>= 4.5:1` / `>= 7.0:1`；
   - `primary` vs `surface` `>= 3.0:1`。
2. **Custom Hex Seed 极值矩阵**：针对极亮黄 `#EAB308`、青绿 `#0D9488`、深紫 `#4C1D95`、纯红 `#DC2626`、低饱和灰 `#64748B` 5 组 `SeedColor::Custom(...)` × 4 预设 × 3 模式（60 额外组合）执行同一 WCAG 断言，保证 Inspector 自定义 `#RRGGBB` 输入永不破坏可读性！
3. **`Atmosphere` 半透明最坏情况合成 WCAG 证明**：在 `PlatformCapabilities::windows_runtime(26_100, false, true)` 下分别测试 `Mica`、`MicaAlt`、`Acrylic`（Light & Dark），用 `RgbaColor::composite_over` 将 `surface_bg_for_backdrop(Canvas | Low | Default, true)` 叠加至最极端 DWM 底色（Dark DWM `#000000` & `#3A3A3A`；Light DWM `#C8C8C8` & `#FFFFFF`），断言 `on_surface >= 7.0:1`、`on_surface_muted >= 4.5:1`。
4. **回退矩阵单测**：覆盖 Win11 22621+、Win10 19045、高对比度、OS 透明禁用、OLED、macOS Vibrancy、Linux Opaque。

### 1.6 `keymap/registry.rs` 与 `lib.rs` 导出
- `CommandRegistry::with_standard_commands()` 更新 `norel.switch_preset` 描述与关键词（含 `"paper"`, `"atmosphere"`, `"纸张"`, `"半透明"`），并补充 `norel.reset_defaults`（`"Reset Preset Defaults"`, `"Appearance"`）。
- `foundation/norel-design/src/lib.rs` 追加顶层重导出：`BackdropFallbackReason`, `BackdropSurfaceAlpha`。

---

## 2. 契约二：`foundation/norel-ui` 原生 Backdrop、上游精选与桌面原语

### 2.1 `foundation/norel-ui/Cargo.toml`（Windows 安全探测依赖）
仅在 Windows 目标下添加 `Cargo.lock` 既有纯安全 Microsoft crate（0 `unsafe`、0 新传递 crate、MIT OR Apache-2.0）：
```toml
[target.'cfg(target_os = "windows")'.dependencies]
windows-registry = "0.6"
windows-version = "0.1"
```

### 2.2 `backdrop.rs`（NEW）：真实平台能力探测与双后端 `WindowBackgroundAppearance` 适配
```rust
/// Safe, zero-`unsafe` host capability probe (callable before `gpui_kit::application().run`).
///
/// - **Windows**: reads `windows_version::OsVersion::current().build`,
///   `HKCU\Control Panel\Accessibility\HighContrast\Flags` (bit `0x1`),
///   `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency`,
///   and env `GPUI_DISABLE_DIRECT_COMPOSITION` (forces `transparency_enabled = false` to prevent black frames).
/// - **macOS**: returns `PlatformCapabilities::for_platform(PlatformKind::MacOs)` (`Vibrancy`).
/// - **Linux / other**: conservative `Opaque` baseline.
#[must_use]
pub fn detect_host_capabilities() -> PlatformCapabilities;

/// Refines [`detect_host_capabilities`] with live GPUI `cx.reduce_motion()`.
#[must_use]
pub fn detect_runtime_capabilities(cx: &App) -> PlatformCapabilities;

/// Maps a safe resolved [`BackdropCapability`] + [`PlatformKind`] to GPUI [`WindowBackgroundAppearance`].
///
/// - Windows: `Mica -> MicaBackdrop`, `MicaAlt -> MicaAltBackdrop`, `Acrylic -> Blurred`, others -> `Opaque`.
/// - macOS: `Vibrancy -> Blurred`, all others -> `Opaque` (never passes `MicaBackdrop` on macOS).
/// - Linux / Android: always `Opaque`.
#[must_use]
pub const fn map_window_background(
    capability: BackdropCapability,
    platform: PlatformKind,
) -> WindowBackgroundAppearance;

/// Reconciles `preset` against live `window_appearance` (OS Light/Dark polarity).
///
/// On Windows, DWM's `DWMWA_USE_IMMERSIVE_DARK_MODE` follows OS appearance rather than app theme override;
/// if `preset.style.mode.is_dark() != os_is_dark`, degrades cleanly to
/// `(BackdropCapability::Opaque, BackdropFallbackReason::AppearancePolarityMismatch)`.
#[must_use]
pub fn resolve_window_backdrop(
    preset: &DesignPreset,
    window_appearance: WindowAppearance,
) -> (BackdropCapability, BackdropFallbackReason);

/// Applies the safe resolved [`WindowBackgroundAppearance`] to `window`, handling `gpui-pre`
/// transition hygiene and calling `window.refresh()`.
pub fn apply_window_backdrop(
    preset: &DesignPreset,
    window: &mut Window,
) -> (BackdropCapability, BackdropFallbackReason);
```
- **状态同步（`theme_bridge.rs`）**：
  - `NorelDesignState` 新增：
    ```rust
    pub struct NorelDesignState {
        pub preset: DesignPreset,
        pub ui_font: SharedString,
        pub mono_font: SharedString,
        pub effective_backdrop: BackdropCapability,
        pub backdrop_fallback_reason: BackdropFallbackReason,
    }
    ```
  - `apply_design_preset(preset, window, cx)` 在 `window: Some(w)` 时调用 `apply_window_backdrop(&preset, w)` 并将返回的 `(effective_backdrop, backdrop_fallback_reason)` 写入 `NorelDesignState`（当 `window: None` 时取 `preset.capabilities.explain_backdrop(preset.config.requested_backdrop, preset.style.mode)`）。
  - 新增公开只读查询：
    ```rust
    #[must_use]
    pub fn active_backdrop_status(cx: &App) -> (BackdropCapability, BackdropFallbackReason);

    /// Returns the effective surface background color for `level`: translucent RGBA ONLY when
    /// `active_backdrop_status(cx).0.is_translucent()`, otherwise strictly opaque (`a = 255`).
    #[must_use]
    pub fn active_surface_bg(level: SurfaceLevel, cx: &App) -> RgbaColor;
    ```
  - **`surface.rs` / `titlebar.rs` / `nav_rail.rs` 适配**：
    * `frameless_window_options` 将 `window_background` 设为 `map_window_background(preset.style.resolved_backdrop, preset.capabilities.platform)`；
    * `NorelSurface`、`NorelTitlebar`、`NorelNavRail` 使用 `active_surface_bg(level, cx)`，在 `effective_backdrop.is_translucent()` 时自然透出 Mica/Acrylic/Vibrancy（边框按 `backdrop_alpha.border_alpha` 柔化），在 `Opaque` 时保证 `alpha = 1.0` 全实色（彻底隔离 `gpui-pre-windows` 不重置 `DWMWA_SYSTEMBACKDROP_TYPE` 的缺陷）。

### 2.3 `upstream.rs`：经源码审计的 `gpui-component 0.12` 精选重导出清单
在保留 Phase 1–3 全部重导出的基础上，新增以下已核验 **SAFE** 控件：
```rust
// Select / Combobox / IndexPath
pub use gpui_kit::component::IndexPath;
pub use gpui_kit::component::combobox::{
    Combobox, ComboboxEvent, ComboboxState, ComboboxTriggerContext,
};
pub use gpui_kit::component::select::{
    Caret, SearchableVec, Select, SelectDelegate, SelectEvent, SelectGroup, SelectItem,
    SelectListItem, SelectState,
};
// ContextMenu / DropdownMenu / PopupMenu
pub use gpui_kit::component::menu::{
    ContextMenu, ContextMenuExt, ContextMenuState, DropdownMenu, PopupMenu, PopupMenuItem,
    ShowContextMenu,
};
// Tooltip
pub use gpui_kit::component::tooltip::{Tooltip, TooltipDefaults};
// Progress (determinate bar ONLY; ProgressCircle is EXPLICITLY BANNED)
pub use gpui_kit::component::progress::Progress;
// Table / DataTable / List / Tree
pub use gpui_kit::component::list::{
    List, ListDelegate, ListEvent, ListItem, ListSeparatorItem, ListSettings, ListState,
};
pub use gpui_kit::component::table::{
    Column, ColumnSort, DataTable, Table, TableBody, TableCaption, TableCell, TableDelegate,
    TableEvent, TableFooter, TableHead, TableHeader, TableRow, TableSelection, TableState,
};
pub use gpui_kit::component::tree::{Tree, TreeEntry, TreeEvent, TreeItem, TreeState, tree};
// Command Palette engine (MUST always pass `.bordered(false)`)
pub use gpui_kit::component::command::{
    Command, CommandEntry, CommandGroup, CommandItem, CommandState,
};
// Kbd / Alert / Separator (solid only!) / Empty / Accordion (borderless only!)
pub use gpui_kit::component::accordion::{Accordion, AccordionItem};
pub use gpui_kit::component::alert::{Alert, AlertVariant};
pub use gpui_kit::component::kbd::Kbd;
pub use gpui_kit::component::separator::{Separator, SeparatorStyle};
pub use gpui_kit::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
```
> **强制黑名单（严禁加入 `upstream.rs`）**：`gpui_component::progress::ProgressCircle`（`paint_path` + 无限未保护动画）、`gpui_component::skeleton::Skeleton`（无限未保护动画）。

### 2.4 `keymap_bridge.rs`（NEW）：`norel_design::keymap` → GPUI `KeyBinding::load` 桥接
```rust
gpui_kit::actions!(
    norel_ui,
    [
        OpenCommandPalette,
        FocusSearch,
        CloseActivePane,
        CyclePreset,
        CycleThemeMode,
        ToggleInspector,
        ToggleSidebar,
        ResetPresetDefaults,
    ]
);

/// Converts a logical [`KeyChord`] into a GPUI keystroke specification using `primary`
/// (`"cmd-k"` on macOS, `"ctrl-k"` on Windows/Linux).
#[must_use]
pub fn chord_to_gpui_spec(chord: KeyChord, primary: PrimaryModifier) -> String;

/// Builds a GPUI [`KeyBinding`] via `KeyBinding::load` (zero panics, parses optional context predicate safely).
pub fn build_key_binding(
    chord: KeyChord,
    action: Box<dyn Action>,
    context: Option<&str>,
    cx: &App,
) -> Result<KeyBinding, String>;

/// Binds `(CommandId, Box<dyn Action>)` entries whose shortcuts exist in `registry` via `cx.bind_keys`.
/// Returns the number of bindings registered.
pub fn bind_registry_actions(
    registry: &CommandRegistry,
    bindings: Vec<(CommandId, Box<dyn Action>)>,
    context: Option<&str>,
    cx: &mut App,
) -> usize;

/// Binds Norel's standard suite actions (`OpenCommandPalette` -> `Primary+K`, `FocusSearch`,
/// `CloseActivePane`, `CyclePreset`, `CycleThemeMode`, `ToggleInspector`, `ToggleSidebar`)
/// from `registry` globally (`context: None`).
pub fn bind_standard_norel_keys(registry: &CommandRegistry, cx: &mut App) -> usize;
```

### 2.5 五个高价值极简 Norel 原语（绝不重复造已有成熟上游轮子）

#### (1) `NorelKbd`（`foundation/norel-ui/src/kbd.rs`）
面向 `norel_design::KeyChord` 与四预设风格统一的键帽徽章（自动按 `PlatformKind` 格式化 `⌘K` vs `Ctrl`+`K`）。
```rust
#[derive(IntoElement)]
pub struct NorelKbd { /* private */ }

impl NorelKbd {
    #[must_use]
    pub fn chord(chord: KeyChord) -> Self;
    #[must_use]
    pub fn label(label: impl Into<SharedString>) -> Self;
    /// Override display platform (defaults to `active_design_preset(cx).capabilities.platform`).
    #[must_use]
    pub fn platform(self, platform: PlatformKind) -> Self;
    /// Compact badge sizing for tight titlebars / palette rows (default `false`).
    #[must_use]
    pub fn compact(self, compact: bool) -> Self;
    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;

    /// Pure helper splitting a `KeyChord` into discrete keycap tokens (unit-testable).
    #[must_use]
    pub fn split_chord_tokens(chord: KeyChord, platform: PlatformKind) -> Vec<String>;
}
// impl Styled, RenderOnce
```

#### (2) `NorelSkeleton`（`foundation/norel-ui/src/skeleton.rs`）
安全替代裸上游 `Skeleton`，默认静态 `0.00%` CPU，可选脉冲严格遵守失焦与 `reduce_motion` 停帧。
```rust
#[derive(IntoElement)]
pub struct NorelSkeleton { /* private */ }

impl NorelSkeleton {
    #[must_use]
    pub fn new() -> Self;
    /// Single text-line placeholder (`h(px(14.0))`, configurable via `.w(...)` / `Styled`).
    #[must_use]
    pub fn line() -> Self;
    /// Circular avatar/icon placeholder (`size(diameter)` + `rounded_full()`).
    #[must_use]
    pub fn circle(diameter: Pixels) -> Self;
    /// Rectangular card/media placeholder (`w_full().h(height)`).
    #[must_use]
    pub fn card(height: Pixels) -> Self;
    /// Default `false` (strict 0.00% idle CPU). When `true`, smoothly pulses opacity ONLY while
    /// `window.is_window_active() && !cx.reduce_motion()`, pausing immediately on blur or reduced motion.
    #[must_use]
    pub fn animate(self, animate: bool) -> Self;
    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;
}
// impl Default, Styled, RenderOnce
```

#### (3) `NorelEmptyState`（`foundation/norel-ui/src/empty_state.rs`）
响应 4 预设与 `NorelScope` 的零冗余空状态视图（用于列表/搜索无命中、空文件夹与数据占位）。
```rust
#[derive(IntoElement)]
pub struct NorelEmptyState { /* private */ }

impl NorelEmptyState {
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self;
    #[must_use]
    pub fn description(self, description: impl Into<SharedString>) -> Self;
    #[must_use]
    pub fn icon(self, icon: IconName) -> Self;
    #[must_use]
    pub fn action(self, action: impl IntoElement) -> Self;
    #[must_use]
    pub fn compact(self, compact: bool) -> Self;
    /// Wraps content in a subtle framed `NorelSurface` (default `true`).
    #[must_use]
    pub fn framed(self, framed: bool) -> Self;
    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;
}
// impl Styled, RenderOnce
```

#### (4) `NorelCommandPalette`（`foundation/norel-ui/src/command_palette.rs`）+ `NorelRoot::open_command_palette`
直接复用上游 `gpui_component::command::{Command, CommandGroup, CommandItem, CommandState}`（强制 `.bordered(false)` 消除 `FastRoundedClip`）并托管于 `NorelRoot::open_dialog`（自动获得 `FocusTrap`、`Presence`、`NorelOverlayScrollGuard` 的 0 滚动/点击穿透）。
```rust
pub type CommandExecuteHandler = Rc<dyn Fn(&CommandId, &mut Window, &mut App)>;

pub struct NorelCommandPalette;

impl NorelCommandPalette {
    /// Opens a modal command palette backed by `NorelRoot::open_dialog` + borderless upstream `Command`.
    ///
    /// - Groups commands by `CommandDescriptor::category` preserving first-seen order;
    /// - Passes title, category, description, id, and all keywords into upstream `CommandItem`;
    /// - Renders each row via `CommandItem::child` with title, muted description, and right-aligned `NorelKbd`;
    /// - On `Enter`/click (`on_confirm`), closes dialog cleanly via `NorelRoot::close_dialog` and invokes `on_execute(&cmd_id, window, cx)`;
    /// - Auto-focuses the search field via `window.defer` so typing starts immediately after `Ctrl/Cmd+K`;
    /// - `Esc` clears non-empty query or dismisses the dialog.
    pub fn open(
        registry: CommandRegistry,
        placeholder: impl Into<SharedString>,
        on_execute: impl Fn(&CommandId, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    );

    /// Pure grouping helper preserving deterministic first-seen category order (unit-tested).
    #[must_use]
    pub fn group_commands(registry: &CommandRegistry) -> Vec<(String, Vec<CommandDescriptor>)>;

    /// Pure coordinate resolver mapping upstream `IndexPath` (`section`, `row`) back to `CommandId`.
    #[must_use]
    pub fn resolve_command_id(
        groups: &[(String, Vec<CommandDescriptor>)],
        path: IndexPath,
    ) -> Option<CommandId>;
}
```
并在 `foundation/norel-ui/src/root.rs` 增加便捷入口：
```rust
impl NorelRoot {
    pub fn open_command_palette(
        registry: CommandRegistry,
        placeholder: impl Into<SharedString>,
        on_execute: impl Fn(&CommandId, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    );
}
```

#### (5) `NorelInsetFrame` & `NorelSplitLayout`（`foundation/norel-ui/src/layout.rs`）
```rust
/// Structural Inset Framing container over [`NorelSurface`] for rounded scrollable lists/tables.
/// Zero `FastRoundedClip`, zero opaque corner masks, 100% Mica/Acrylic translucent compatible.
#[derive(IntoElement)]
pub struct NorelInsetFrame { /* private */ }

impl NorelInsetFrame {
    #[must_use]
    pub fn new(level: SurfaceLevel) -> Self;
    #[must_use]
    pub fn header(self, header: impl IntoElement) -> Self;
    #[must_use]
    pub fn footer(self, footer: impl IntoElement) -> Self;
    /// Vertical structural inset protecting rounded corners (defaults to `6.0px` or `radius.card * 0.45`).
    #[must_use]
    pub fn inset_y(self, inset_px: f32) -> Self;
    #[must_use]
    pub fn scope(self, scope: NorelScope) -> Self;
}
// impl ParentElement, Styled, RenderOnce

/// Responsive 2-pane split layout wrapping upstream `h_resizable` / `v_resizable` with automatic
/// narrow-viewport collapse (`720x520` zero clipping guarantee).
#[derive(IntoElement)]
pub struct NorelSplitLayout { /* private */ }

impl NorelSplitLayout {
    #[must_use]
    pub fn horizontal(
        id: impl Into<ElementId>,
        primary: impl IntoElement,
        secondary: impl IntoElement,
    ) -> Self;
    #[must_use]
    pub fn vertical(
        id: impl Into<ElementId>,
        primary: impl IntoElement,
        secondary: impl IntoElement,
    ) -> Self;
    #[must_use]
    pub fn primary_size(self, size: Pixels) -> Self;
    #[must_use]
    pub fn primary_min(self, min: Pixels) -> Self;
    #[must_use]
    pub fn secondary_min(self, min: Pixels) -> Self;
    /// Viewport width below which a horizontal split collapses/stacks (default `NARROW_PATTERN_BREAKPOINT_PX`).
    #[must_use]
    pub fn collapse_below(self, width_px: f32) -> Self;
    /// When narrow (`< collapse_below`), stack `primary` above `secondary` instead of hiding `secondary` (default `true`).
    #[must_use]
    pub fn stack_when_narrow(self, stack: bool) -> Self;
}
// impl Styled, RenderOnce
```

### 2.6 `foundation/norel-ui/src/lib.rs` 顶层导出增补
新增模块：`pub mod backdrop;`, `pub mod command_palette;`, `pub mod empty_state;`, `pub mod kbd;`, `pub mod keymap_bridge;`, `pub mod layout;`, `pub mod skeleton;`。  
新增顶层 `pub use`：
- `backdrop::{apply_window_backdrop, detect_host_capabilities, detect_runtime_capabilities, map_window_background, resolve_window_backdrop}`
- `command_palette::{CommandExecuteHandler, NorelCommandPalette}`
- `empty_state::NorelEmptyState`
- `kbd::NorelKbd`
- `keymap_bridge::{CloseActivePane, CyclePreset, CycleThemeMode, FocusSearch, OpenCommandPalette, ResetPresetDefaults, ToggleInspector, ToggleSidebar, bind_registry_actions, bind_standard_norel_keys, build_key_binding, chord_to_gpui_spec}`
- `layout::{NorelInsetFrame, NorelSplitLayout}`
- `skeleton::NorelSkeleton`
- `theme_bridge::{active_backdrop_status, active_surface_bg}`

---

## 3. 契约三：`apps/norel-studio` 升级规格

### 3.1 14 页三层导航树与确定性 CLI 契约（`cli.rs` + `cli_tests.rs`）
```rust
pub enum FoundationsPage {
    ColorsAndElevation,   // index 0,  slug: "colors"
    StylesAndMaterials,   // index 1,  slug: "materials" (aliases: "styles", "backdrop", "presets") [NEW]
    TypographyAndDensity, // index 2,  slug: "typography"
    MotionAndFeedback,    // index 3,  slug: "motion"
}

pub enum ComponentsPage {
    ControlsAndInputs,    // index 4,  slug: "controls"
    NavigationAndTabs,    // index 5,  slug: "navigation"
    ListsAndData,         // index 6,  slug: "lists"     (aliases: "data", "table", "lists-data") [NEW]
    OverlaysAndFeedback,  // index 7,  slug: "overlays"
    LayoutPrimitives,     // index 8,  slug: "layout"    (aliases: "splits", "surfaces", "primitives") [NEW]
}

pub enum PatternsPage {
    MiniWorkbench,        // index 9,  slug: "workbench"
    Settings,             // index 10, slug: "settings"
    Files,                // index 11, slug: "files"
    Chat,                 // index 12, slug: "chat"
    Knowledge,            // index 13, slug: "knowledge"
}
```
- **已核验的 `gpui_component::IconName` 映射**（`theme_ext.rs`，全部核对自 `gpui-kit-assets-0.12.0/default-icons.txt`）：
  * `StylesAndMaterials` → `IconName::GalleryVerticalEnd`
  * `ListsAndData` → `IconName::Menu`
  * `LayoutPrimitives` → `IconName::PanelLeft`
  * Titlebar Command Palette 按钮 → `IconName::Search`；`NorelEmptyState` 示例 → `IconName::Inbox`。
- **`StudioCliArgs` 新增与语义升级**：
  * `--preset <precision|tonal|paper|atmosphere>`；
  * `--theme <light|dark|oled>`（未显式传参时继承 `preset.default_mode()`：`Paper => Light`，其余 `=> Dark`）；
  * `--backdrop <opaque|mica|mica-alt|acrylic|vibrancy>`（未显式传参时继承 `preset.default_backdrop()`）；
  * `--open-palette`（新增 `pub open_palette: bool`，启动后通过 `window.defer` 弹出 `NorelCommandPalette`）；
  * `--page` 支持全部 14 页 slug 及别名，并附全量 `cli_tests.rs` 单元测试。

### 3.2 Inspector 升级（`inspector/mod.rs`, `sections.rs`, `backdrop_section.rs`）
- **新增 `InspectorAction` 变体**：
  ```rust
  pub enum InspectorAction {
      // ... 原有变体全部保留 ...
      SetBackdrop(BackdropCapability),
      ApplyCustomSeedHex(RgbaColor),
  }
  ```
- **4 预设 2×2 网格切换器**：`[Precision | Tonal]` + `[Paper | Atmosphere]`（避免 4 按钮挤在 `248px` 单行内造成截断）。
- **Custom Hex Seed (`#RRGGBB`) 实时输入框**：位于 5 枚精选色块下方，懒初始化 `Entity<InputState>`（由 `StudioShell` 持有并在色块点击/Reset 时同步回写文本），实时校验 `RgbaColor::from_hex_str`，合法时立即触发 `SetSeed(SeedColor::Custom(rgb))` 并展示实时色块预览；不合法输入显示轻量校验提示而不崩溃。
- **Backdrop 能力与降级诊断区**（`inspector/backdrop_section.rs`）：
  * 提供 `Opaque` / `Mica` / `MicaAlt` / `Acrylic`（macOS 显示 `Opaque` / `Vibrancy`）切换；
  * 实时展示：`Host OS & Build`、`OS Transparency / High Contrast`、`Effective Backdrop`、`Fallback Reason`（调用 `active_backdrop_status(cx)`）。

### 3.3 Shell、全局快捷键与命令面板集成（`main.rs`, `commands.rs`, `studio_shell/*`）
- `main.rs` 启动时调用 `norel_ui::detect_host_capabilities()`（替代 `detect_baseline()`），并在 `init_norel_ui` 后立即调用 `norel_ui::bind_standard_norel_keys(&build_studio_command_registry(), cx)`；窗口打开后立刻在 `window.defer` 中执行一次 `apply_design_preset(..., Some(window), cx)` 使 `effective_backdrop` 与实时 `window.appearance()` 对齐，并按 `--open-dialog` / `--open-sheet` / `--open-palette` 触发启动浮层。
- `StudioShell` 根视图：
  * 根容器背景改用 `rgba_hsla(active_surface_bg(SurfaceLevel::Canvas, cx))`（半透明有效时透出 Mica/Acrylic，降级 `Opaque` 时保证 `alpha = 1.0`）；
  * 绑定 `.key_context("NorelStudio")`、`.track_focus(&self.focus_handle)` 及 `.on_action` 响应 `OpenCommandPalette` (`Ctrl/Cmd+K`)、`CyclePreset` (`Ctrl/Cmd+Shift+P`)、`CycleThemeMode` (`Ctrl/Cmd+Shift+T`)、`ToggleInspector` (`Ctrl/Cmd+I`)、`ToggleSidebar` (`Ctrl/Cmd+B`)、`ResetPresetDefaults`；
  * `commands.rs` 构建覆盖全部 14 页导航、4 预设切换、3 明暗模式、4 Backdrop、5 精选 Seed、3 密度、Inspector/Sidebar 切换与 Reset 的 `CommandRegistry`（中英双语关键词）及纯执行路由函数。
- `chrome.rs`（`720×520` 零裁剪保障）：
  * 视口 `>= 920px` 时标题栏中央显示紧凑 4 预设胶囊条；`< 920px` 自动收折为单个预设循环胶囊（`NorelStableSlot` 包裹全部 4 预设名）并隐藏后端副标题；
  * 标题栏右侧新增 Command Palette 触发按钮（`IconName::Search` + `NorelKbd::chord(KeyChord::primary('k')).compact(true)`，`< 820px` 隐藏键帽保留图标）。

### 3.4 三大新增生产级页面接口冻结（`pages/`）

共享 `DemoAction` 新增变体与 `StudioDemoState` 懒实体接口（冻结供 `studio-shell` 与 `studio-pages` 并行对接）：
```rust
// apps/norel-studio/src/pages/mod.rs
#[derive(Clone)]
pub struct ListsEntities {
    pub category_select: Entity<SelectState<SearchableVec<SharedString>>>,
    pub filter_input: Entity<InputState>,
}

pub enum DemoAction {
    // ... 原有变体保持不变 ...
    // Foundations / Styles & Materials
    SelectPresetFromMaterials(PresetId),
    SelectBackdropFromMaterials(BackdropCapability),
    // Components / Lists & Data Views
    SetListsProgress(f32),
    ToggleListsSkeleton(bool),
    ToggleListsEmptyDemo(bool),
    CycleListsSort(usize),
    ListsRowAction(SharedString),
    // Components / Layout Primitives
    ToggleLayoutStackNarrow(bool),
    ToggleLayoutAccordion(usize),
    CycleLayoutNestedScope,
}
```
对应三个渲染入口签名：
1. **`pages/foundations/materials.rs`**（`Foundations → Styles & Materials`）：
   ```rust
   pub fn render_styles_and_materials(
       preset: &DesignPreset,
       caps: PlatformCapabilities,
       effective_backdrop: BackdropCapability,
       fallback_reason: BackdropFallbackReason,
       mono_font: &SharedString,
       on_action: DemoActionHandler,
   ) -> Div;
   ```
   展示：4 预设实时并排对比卡片（现场 `DesignPreset::resolve` 呈现各自真实色盘/圆角/边框/阴影/弹簧参数 + 一键切换按钮）、3 种 `SurfacePolicy` 与 `BackdropSurfaceAlpha` 透明阶梯、实时宿主机 Backdrop 能力与多平台降级矩阵表。
2. **`pages/components/lists.rs` + `lists_data.rs`**（`Components → Lists & Data Views`）：
   ```rust
   pub fn render_lists_and_data(
       preset: &DesignPreset,
       state: &StudioDemoState,
       entities: &ListsEntities,
       mono_font: &SharedString,
       on_action: DemoActionHandler,
   ) -> Div;
   ```
   展示：上游 `Select`（可搜索下拉）、`DropdownMenu`、`Tooltip`、确定性 `Progress`（禁 `ProgressCircle`）、`NorelSkeleton`（默认静态 `0.00%` CPU，可切态对比）、`NorelEmptyState`、`NorelKbd` 跨平台键帽对照，以及基于 `NorelInsetFrame` + `uniform_list`（或无边框 `Table`）+ 行右键 `ContextMenuExt` + 实线 `Separator::horizontal()` + `NorelStableSlot` 排序箭头的可排序过滤结构化数据视图。
3. **`pages/components/layout.rs`**（`Components → Layout Primitives`）：
   ```rust
   pub fn render_layout_primitives(
       preset: &DesignPreset,
       state: &StudioDemoState,
       mono_font: &SharedString,
       on_action: DemoActionHandler,
   ) -> Div;
   ```
   展示：`NorelSplitLayout`（可拖拽水平/垂直双栏 + 窄屏折叠演示）、`NorelInsetFrame`（圆角可滚动结构化内缩框，支持透明 Backdrop 无假遮罩）、嵌套 5 级 `NorelSurface` + 局部 `NorelScope` 金字塔、无边框 `Accordion::bordered(false)` + `Alert` + 实线 `Separator`。

---

## 4. Wave 2 分阶段并行实现分工与严格文件所有权矩阵

为遵守 Cargo Crate 依赖拓扑（`norel-design -> norel-ui -> norel-studio`）同时最大化并行度、保证 **0 文件冲突**，Wave 2 按 `2A -> 2B(并行) -> 2C(并行)` 推进，随后进入 `Wave 3` 独立验收：

| 阶段 | Worker | 独占拥有文件（严禁跨界编辑） | 完成门禁 |
| --- | --- | --- | --- |
| **Wave 2A** | `design-core` | `foundation/norel-design/src/{lib.rs, color.rs, pal/mod.rs, spec/mod.rs, spec/style.rs, keymap/registry.rs, preset/mod.rs, preset/precision.rs, preset/tonal.rs, preset/paper.rs, preset/atmosphere.rs, preset/tests.rs}` | `cargo test -p norel-design` + `cargo clippy -p norel-design --all-targets -- -D warnings` 全绿（含 60 组合 + Custom Seed + Atmosphere 半透明合成 WCAG 门禁） |
| **Wave 2B** *(并行 1)* | `ui-backdrop` | `foundation/norel-ui/Cargo.toml`、`foundation/norel-ui/src/{backdrop.rs, theme_bridge.rs, theme_colors.rs, surface.rs, titlebar.rs, nav_rail.rs, patterns/chat_agent_view.rs}`、`docs/BACKEND_QUIRKS.md`（追加 §6） | 不触碰 `norel-ui/src/lib.rs`；完成后通知 `@ui-primitives` 汇总接入 |
| **Wave 2B** *(并行 2)* | `ui-primitives` | `foundation/norel-ui/src/{upstream.rs, keymap_bridge.rs, kbd.rs, skeleton.rs, empty_state.rs, command_palette.rs, layout.rs, root.rs}` + *(待 `@ui-backdrop` 完成后统一更新)* `foundation/norel-ui/src/lib.rs` | `norel-ui` 在 `backend-gpui-fast` 与 `backend-gpui-pre` 双后端 `cargo check --all-targets` + `cargo test -p norel-ui` + `clippy -D warnings` 全绿 |
| **Wave 2C** *(并行 1)* | `studio-shell` | `apps/norel-studio/src/{main.rs, cli.rs, cli_tests.rs, commands.rs, theme_ext.rs, inspector/mod.rs, inspector/sections.rs, inspector/backdrop_section.rs, studio_shell/mod.rs, studio_shell/actions.rs, studio_shell/chrome.rs, pages/foundations/motion_expand.rs}` | 待 `@studio-pages` 落盘新页面签名后联合编译 |
| **Wave 2C** *(并行 2)* | `studio-pages` | `apps/norel-studio/src/pages/{mod.rs, foundations/mod.rs, foundations/materials.rs, components/mod.rs, components/lists_data.rs, components/lists.rs, components/layout.rs}` | 严格实现 §3.4 冻结签名；完成后由 `@studio-shell` 触发全工作区双后端编译与单测验收 |

---

## 5. Wave 3 独立验收清单（`@verifier`）

1. **自动化工作区总门禁**：
   - 运行 `pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend`，确认 `fmt`、`clippy -D warnings`、`test`、`zero-syntect`、`zero-agpl/gpl`、`patch-policy`、双后端 `check`、`zero-ui-isolation` 与已安装交叉目标全部 `PASS`。
2. **静态架构卫生扫描**：
   - 0 处 `unsafe`（`foundation/` + `apps/`）；
   - 0 处非测试 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；
   - 全部新增/修改 `.rs` 文件 `<= 450` 行、函数 `<= 100` 行；
   - 非测试代码 `0` 处 `paint_path`、`0` 处 `ProgressCircle`、`0` 处裸 `gpui_component::skeleton::Skeleton`、`0` 处 `Separator::*dashed*`、`0` 处 `KeyBinding::new`、`0` 处未传 `.bordered(false)` 的 `Command`/`Accordion`、`0` 处常驻 `.rounded().overflow_hidden()`。
3. **Windows 11 真机视觉与功能实测（Release 构建 + 截图核验）**：
   - `Paper` Light 阅读体验：`--preset paper --page knowledge` 与 `--preset paper --page materials`；
   - `Atmosphere` Dark + Mica 实机效果：`--preset atmosphere --theme dark --backdrop mica --page materials` 与 `--page workbench`（确认 DWM Mica 透出且正文/次文清晰可读）；
   - `Atmosphere` 安全降级验证：`--preset atmosphere --theme oled`（强制 Opaque 纯黑）与 `--preset atmosphere --theme light`（与 Dark OS 极性冲突时安全回退 Opaque 并在 Inspector 显示原因）；
   - `NorelCommandPalette`：`--open-palette` 与实机 `Ctrl+K`（关键词过滤、上下键/Enter/Esc、`NorelKbd` 徽章、覆盖 `MiniWorkbench` 10,000 行列表时 **0 滚动穿透 / 0 点击穿透**）；
   - Custom Hex Seed：Inspector 输入 `#0D9488` 及 CLI `--seed #0D9488 --preset tonal --page colors` 实时换色且 WCAG 读数达标；
   - 新增三页双尺寸验证：`--page materials`、`--page lists`、`--page layout` 在 `1200×760` 与 `720×520` 均 **0px 裁剪**；
   - 性能与资源卫生：静止 `0.00%` CPU（含打开 `Lists & Data Views` 的 `NorelSkeleton` 默认静态态）、记录 `DXGI Adapter[0]` 下的 `Private WS`（dGPU `<= 30 MiB`）、`0` 残留孤儿进程。
