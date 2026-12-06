# Step 1B 专项设计验收文档：共享底座（`foundation/`）与双后端控件实验室（`apps/showcase`）

> **文档状态**：已验收归档（2026-12-05，Windows 11 真机实测 + 静态/合规全量门禁通过）  
> **上游选型台账**：[docs/UPSTREAM_EVAL.md](../UPSTREAM_EVAL.md)  
> **架构纪律基线**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)

---

## 1. 目标与边界

Step 1B 落地 Norel Modular Suite 的最小共享基础设施，同时构建独立可运行的 Windows 交互式实验室 `norel-showcase`，用于：
1. 在同一套代码上以互斥 Cargo feature 真机对比 **`gpui-fast 0.1.20`**（`backend-gpui-fast`，默认）与 **`gpui-pre 0.3.15`**（`backend-gpui-pre`），彻底杜绝 `syntect` 引入；
2. 建立四端（Windows / macOS / Linux / Android）零 UI、零外部依赖的纯 Rust 核心底座；
3. 真机实测浮层防穿透、无边框客户端标题栏、双密度/明暗主题、DirectWrite CJK IME 渲染与 10,000 行虚拟列表性能，并沉淀“复用上游 `gpui-component 0.12.0` vs 自研 `suite-ui`”的明确边界。

---

## 2. 工作区与底座 Crate 架构

### 2.1 工程配置
- **空间路径隔离**：若在 Windows 含空格路径中克隆，可在本地 `.cargo/config.toml`（已纳入 `.gitignore`）将 `[build] target-dir` 指向无空格路径，避免 Windows C/C++ 构建脚本因目录名空格失败。
- **工作区清单**：根 [Cargo.toml](../../Cargo.toml) 采用 Rust `edition = "2024"`、`resolver = "3"`、`license = "MIT OR Apache-2.0"`、`[profile.release]`（`lto = "thin"`, `strip = "symbols"`, `codegen-units = 1`），全局强制：
  - `rust.unsafe_code = "forbid"`
  - `clippy`: `unwrap_used = "deny"`, `expect_used = "deny"`, `todo = "deny"`, `dbg_macro = "deny"`, `too_many_lines = "deny"`
  - `[workspace.dependencies]` 中 `gpui-kit = { version = "0.12", default-features = false }`，强制调用方显式勾选后端与组件，零 `syntect`。

### 2.2 Crate 划分与依赖分层（严禁倒置）

| Crate | 路径 | 层级 / 外部依赖 | 核心导出与职责 |
| --- | --- | --- | --- |
| `suite-pal` | `foundation/suite-pal` | 零 UI 纯 `std`（0 外部依赖） | `PlatformKind`（Win/macOS/Linux/Android）、`WindowControlsSide`（Left/Right/Hidden）、`PrimaryModifier`（Cmd/Ctrl + GPUI 前缀）、四端 CJK+Latin `FontStack`、`AppPaths` Trait + `StandardAppPaths` + `ScopedAppPaths` + `PalError` |
| `suite-theme` | `foundation/suite-theme` | 零 UI 纯 `std`（仅依赖 `suite-pal`） | `ThemeMode`（Light/Dark）、`Density`（Compact 28px / Comfortable 40px）、`RgbaColor`（含 WCAG 2.1 对比度计算）、`ColorTokens`、`SpacingTokens`（含 `760px` 侧栏折叠断点）、`RadiusTokens`、`TypographyTokens`、`SuiteTheme` 预设 |
| `suite-keymap` | `foundation/suite-keymap` | 零 UI 纯 `std`（仅依赖 `suite-pal`） | `KeyModifiers`、`LogicalKey`、`KeyChord`（基于 `PrimaryModifier`，自动格式化为 `⌘K` / `Ctrl+K` 及 GPUI `cmd-k` / `ctrl-k`）、`CommandId`、`CommandDescriptor`、`CommandRegistry`（支持中英多词排序检索） |
| `suite-pane` | `foundation/suite-pane` | 零 UI 纯 `std`（0 外部依赖） | `PaneId`、`PaneIdGenerator`、`PaneMeta`（`title`/`icon`/`dirty`）、`PaneDescriptor`、`ToastLevel`、`WorkspaceIntent`（`OpenFile`、`RevealInGit`、`RunCommand`、`NotifyFileChanged`、`ShowToast`）、FIFO `IntentQueue` |
| `suite-ui` | `foundation/suite-ui` | 桌面 GPUI 共享层（`gpui-kit 0.12.0` + 4 个核心 crate） | 互斥 feature `backend-gpui-fast` / `backend-gpui-pre`（编译期 `compile_error!` 守卫）；`SuiteTitlebar`、`frameless_window_options`、`SuiteOverlay`/`SuiteModal`/`SuitePopover` + `occluding_backdrop`/`occluding_surface`、`SuiteButton`、`SuiteBadge`、`SuiteSidebar`、`SuiteCommandPalette`、`SuiteToastStack`、`apply_suite_theme` 及上游 `gpui-component` 封装 |
| `norel-showcase` | `apps/showcase` | 极薄演示/验货外壳（依赖 `suite-ui`） | 4 个交互实验室视图（Overview & Controls、Overlay & Occlusion Lab、Text/Input & CJK IME、Virtual List & Split Stress）；CLI 自动化参数 `--tab`、`--theme`、`--density`、`--open-modal`、`--auto-exit-ms`；`build.rs` 嵌入 Windows ComCtl32 v6 Manifest |

---

## 3. 上游复用 vs 自研超越结论

- **直接复用上游 `gpui-component 0.12.0`**（通过 `apply_suite_theme` 同步 `SuiteTheme`）：`v_virtual_list` / `h_virtual_list` + `Scrollbar`、`h_resizable` / `v_resizable` / `ResizableState`、`Input` / `Textarea`、`Switch`、`Checkbox`、`Badge`（计数）、`Tag`、`Icon` / `IconName`。
- **在 `foundation/suite-ui` 自研超越**：
  - `SuiteTitlebar`（遵循 `suite_pal::WindowControlsSide`，三端按钮方向一致且图标清晰可辨）；
  - `SuiteOverlay` / `SuiteModal` / `SuitePopover`（统一封装 `.occlude()` + 左右键与滚轮 `cx.stop_propagation()`）；
  - `SuiteButton` & `SuiteBadge`（强密度切换 + 逻辑快捷键角标 + 柔和语义色）；
  - `SuiteSidebar`（`760px` 窄屏响应式折叠）、`SuiteCommandPalette`（直连 `CommandRegistry`）与 `SuiteToastStack`（直连 `WorkspaceIntent`）。

---

## 4. 真机双后端基准与 Windows 坑点实证

### 4.1 Windows 11 Release 基准表（`tools/bench_windows.ps1`）
测试口径：Windows 11（125% DPI，`1393×909` 窗口），`Win32_PROCESS_MEMORY_COUNTERS_EX2.PrivateWorkingSetSize`（与 CIM `WorkingSetPrivate` 及任务管理器内存 0 字节偏差），3s 预热 + 5s @ 250ms 采样，结束发送 `WM_CLOSE` 并审计 5s 内目标与子进程树 `orphan_count`：

| 后端与场景 | 二进制 (MB) | 启动到首窗 (ms) | Private WS 均值 / 峰值 (MiB) | Working Set 均值 / 峰值 (MiB) | Commit 均值 / 峰值 (MiB) | 优雅退出 (ms / code) | 孤儿进程 |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| `gpui-fast 0.1.20` — Idle Overview (`dark`) | `27.48` | `399.6`*（热启 `290.3`） | **`21.39` / `21.39`** | `75.41` / `75.41` | `83.61` / `83.61` | `92.1ms` (`0`) | **`0`** |
| `gpui-fast 0.1.20` — Stress 10k 虚拟列表 (`dark`) | `27.48` | `326.2`（热启 `314.1`） | **`22.95` / `23.00`** | `77.04` / `77.08` | `85.75` / `85.80` | `82.1ms` (`0`) | **`0`** |
| `gpui-pre 0.3.15` — Idle Overview (`dark`) | `23.68` | `395.5`*（热启 `314.1`） | **`20.78` / `20.79`** | `73.88` / `73.88` | `89.20` / `89.20` | `96.4ms` (`0`) | **`0`** |
| `gpui-pre 0.3.15` — Stress 10k 虚拟列表 (`dark`) | `23.68` | `374.7`（热启 `302.3`） | **`21.85` / `21.89`** | `75.06` / `75.11` | `90.65` / `90.71` | `82.1ms` (`0`) | **`0`** |

- **对比历史基线**：较 Electron T3 Code（`~604.6 MB`）轻量约 **28×**，约为蓝图常规预算（`<= 45 MiB`）的一半；10,000 行虚拟列表仅增加 `~1.1–1.6 MiB` Private WS，5s 稳态漂移 `< 0.05 MiB`。
- **首启说明**：`*` 首次链接后启动包含一次 Windows Defender 扫描（`~395–400ms`），二次热启稳定在 `290–326ms`。
- **引擎选型结论**：以 **`gpui-fast 0.1.20`** 作为默认渲染后端（Commit 内存低 ~5 MiB 且具备 Retained 增量布局 / Tile 缓存），同时持续在 CI 中守护 `backend-gpui-pre` 编译与测试。

### 4.2 已攻克的 Windows `gpui-fast` Manifest 坑点
- `gpui-kit 0.12.0` 启用 `gpui-fast` 时会传递开启 `gpui-fast/windows-manifest-provided-by-host`，未嵌入 ComCtl32 v6 清单的 Windows 可执行文件会在加载期触发 `0xC0000139`（缺失 `comctl32.dll!TaskDialogIndirect`）。
- 通过零依赖 `apps/showcase/build.rs` 向 MSVC 链接器传递 `/MANIFEST:EMBED`，嵌入 `PerMonitorV2` + `SegmentHeap` + `Microsoft.Windows.Common-Controls 6.0.0.0` 清单后，`gpui-fast` 与 `gpui-pre` 双 Release 二进制均正常起窗并以 `0` 退出。

---

## 5. 防穿透实测、合规与质量门禁结果

1. **浮层防穿透真机交互验证**：在打开 `SuiteModal` 的 Overlay Lab 中，通过真机 Win32 鼠标/滚轮消息对弹窗及半透明遮罩下方的背景按钮与 40 行滚动列表施加左键/右键/滚轮事件：
   - 弹窗开启期间：`Modal Clicks: 1`、`Bg Clicks: 0`、`Bg Scrolls: 0`；
   - 点击遮罩（正上方覆盖 `Background Target #5`）关闭弹窗后：`Bg Clicks` 仍为 `0`（零误触穿透）；
   - 关闭后直接点击/滚动背景：`Bg Clicks: 1`、`Bg Scrolls: 3`（正常恢复交互）。
2. **工作区静态与跨平台门禁**：
   - `tools/check_workspace.ps1 -RequireDualBackend`：**12/12 PASS**（`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings` 0 警告、`cargo test --workspace` 21/21 通过、零 `syntect`、双后端 `cargo check`、核心 4 crate 零 UI 隔离）。
   - `backend-gpui-pre` 专项门禁：`clippy --all-targets -- -D warnings` **0 警告**，单元测试 **6/6 PASS**。
   - **四端交叉检查常绿**：4 个零 UI 核心 crate 在 `x86_64-pc-windows-msvc`、`aarch64-apple-darwin`、`x86_64-unknown-linux-gnu`、`aarch64-linux-android` 全部 `cargo check` 通过。
3. **依赖与许可证审计**：
   - **0 `syntect`**、**0 `fancy-regex`**、**0 `onig`**；
   - 全量解析依赖（`gpui-fast` `450` 个 / `gpui-pre` `448` 个）**0 AGPL / GPL / LGPL / SSPL / 无证 crate**，仅含 1 个文件级弱 copyleft `option-ext 0.2.0`（`MPL-2.0`，来自 `dirs-sys` 传递依赖）。
4. **代码卫生与截图验收**：
   - 全仓 **0 `unsafe`**、**0** `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`、**0** 个超过 `450` 行的源码文件（核心最大 `446` 行，UI 最大 `440` 行）。
   - 经 `tools/capture_window.ps1`（Per-Monitor DPI v2 + `PrintWindow(PW_RENDERFULLCONTENT)`，全窗 `1377×901`，`InteriorNonBlack = 100%`）采集并逐张人工核验 5 张真机截图（Dark Overview、Light Overview、Overlay Modal、Stress 10k 列表、Text CJK IME）：标题栏 `— □ ×`、中英混排、明暗对比、2×3 色板、3×2 遮罩靶区及 10k 列表单行省略与列对齐均验收通过。

---

## 6. Step 2 后续优化清单（非阻塞）

1. **共享 Windows Manifest 辅助**：将 `apps/showcase/build.rs` 中的 `PerMonitorV2` + `SegmentHeap` + `ComCtl32 v6` Manifest 生成逻辑抽为共享 build helper（或模板），确保后续所有桌面独立 App（`norel-term`、`norel-git`、`norel-reader` 等）在默认 `gpui-fast` 后端下开箱即用。
2. **`SuiteCommandPalette` 键盘导航补齐**：补充 `Up` / `Down` 方向键切换选中项（当前支持搜索过滤、鼠标点击与 `Enter` 执行）。
3. **暗色实心按钮对比度微调（可选）**：当前暗色 `accent`（`#4F8CFF`，`3.2:1`）与 `danger`（`#F05D5E`，`3.3:1`）搭配白字已满足 WCAG AA UI/大字标准（`>= 3.0:1`），亮色模式已达 `5.2:1` / `4.8:1`；如后续希望暗色实心按钮正文严格满足 `>= 4.5:1`，可适度加深暗色按钮填充色。
4. **由第 1 款独立软件拉动演进**：不再脱离业务空造泛用控件，后续由真实独立软件拉动沉淀终端网格、Diff 视图、跨段落富文本划词复制等高阶共享组件。
