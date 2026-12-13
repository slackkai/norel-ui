# 14 — Windows 桌面生产基座基础设施（`norel-ui::desktop`）

本阶段在 `v0.1.0-foundation`（纯上游 `gpui-kit 0.13.0`、`0` 本地补丁、`norel-ui` 双后端 Windows + Android 交叉编译基线）之上，补齐 Windows 生产级桌面应用日常必需的四项基础设施，并保持 `norel-design` 严格零 GPUI、双后端无分叉、以及 `aarch64-linux-android` 零警告交叉编译。

## 1. 架构与新增 API（`foundation/norel-ui/src/desktop/`）

| 模块 | 核心 API | 职责与安全保证 |
| --- | --- | --- |
| [`window_state.rs`](../../foundation/norel-ui/src/desktop/window_state.rs) | `WindowPlacement`, `WindowStateSnapshot`, `WindowStateStore`, `collect_display_bounds`, `track_window_state` | 版本化 JSON（`schema_version = 1`）保存 `Windowed` / `Maximized` / `Fullscreen` 及其逻辑像素恢复矩形。运行期通过 `Context::observe_window_bounds` 仅在内存中记录最新合法坐标（拖动/缩放期间 **零磁盘 I/O**，忽略 Windows 最小化 `-32000` 哨兵值），并在 `App::on_window_closed` 同步原子落盘（覆盖标题栏 X 按钮 `remove_window()`、`Alt+F4`、`WM_CLOSE`）。启动还原时对照在线显示器 `visible_bounds()` 校验标题栏可拖拽区域，外接屏拔出或超界时自动居中钳位至主屏。 |
| [`system_theme.rs`](../../foundation/norel-ui/src/desktop/system_theme.rs) | `SystemThemePolicy` (`Manual` / `FollowSystem` / `FollowSystemPreferOled`), `resolve_mode_for_appearance`, `resolve_preset_for_appearance`, `apply_system_appearance`, `watch_system_theme`, `watch_system_theme_with` | 通过 `Window::observe_window_appearance` 监听系统深浅色切换（Windows `WM_SETTINGCHANGE` / `ImmersiveColorSet`），重新探测 `detect_runtime_capabilities`（高对比度、透明开关、减少动效）并刷新 6 通道主题与 DWM Mica 极性；即使在 `Manual` 模式下也保证 Mica 极性实时自洽，且自定义品牌预设切换深浅色时完整保留结构/动效/排版覆写。 |
| [`file_dialogs.rs`](../../foundation/norel-ui/src/desktop/file_dialogs.rs) | `NorelFileDialog` (`open_file`, `open_files`, `open_folder`, `open_paths`, `save_file`, `reveal_in_explorer`, `open_with_system`), `FileDialogError` | 薄封装 GPUI 原生对话框（Windows `IFileOpenDialog` / `IFileSaveDialog`、`explorer.exe /select`），用户取消语义统一映射为 `Ok(None)` / `Ok(Vec::new())`，无额外依赖与 `unsafe`。 |
| [`file_drop.rs`](../../foundation/norel-ui/src/desktop/file_drop.rs) | `NorelFileDropZone`, `filter_dropped_paths` | 封装原生外部文件拖放（Windows OLE `IDropTarget` -> `ExternalPaths`），支持大小写不敏感扩展名白名单过滤，悬停高亮完全由当前 `StyleSpec` 令牌驱动（零 `PresetId` 分支、零 `FastRoundedClip` 开销）。 |

### `NorelApp` 启动器集成（[`app.rs`](../../foundation/norel-ui/src/app.rs)）

```rust
NorelApp::new(contract.project.name.clone())
    .custom_preset(contract.to_preset(caps))
    .persist_window_state(contract.project.name.clone())
    .follow_system_theme(SystemThemePolicy::Manual)
    .run(|window, cx| MyView::new(window, cx));
```

- `.persist_window_state(app_id)` / `.persist_window_state_at(path)`：Windows 默认落盘于 `%APPDATA%\<app_id>\config\window-state.json`（由 `norel_design::paths::StandardAppPaths` 解析）。
- `.follow_system_theme(policy)`：启动后及运行期响应系统外观变化，自动重调 6 通道主题和窗口材质。

## 2. Studio 与脚手架接入

- **`apps/norel-studio/src/studio_shell/mod.rs`**：窗口打开后注册 `cx.observe_window_appearance`，系统外观变化时即时重探运行时能力并同步 Mica/高对比度/减少动效状态（不覆盖 Studio 基准测试的 CLI 窗口尺寸参数）。
- **`apps/norel-studio/src/pages/editor_lab.rs` + `editor_lab_io.rs`**：代码编辑器工具栏新增原生 **Open** 与 **Save As** 按钮、`Ctrl+S` 真实本地写回、以及整区 `NorelFileDropZone` 外部文件拖入打开（4 MiB 体积保护 + UTF-8 校验 + `NorelRoot::push_toast` 反馈）。
- **`tools/norel/templates/main.rs.in`**：生成的独立桌面项目默认启用 `.persist_window_state(contract.project.name.clone())`，`--check` 校验模式提前返回不触碰文件系统。

## 3. 验收结果（Windows 11 + Android 双后端）

| 验收项 | 结果 | 关键证据 |
| --- | --- | --- |
| `tools/test_interaction_metrics.ps1` | **PASS** | 96 性能 + 136 视觉矩阵校验通过 |
| `tools/check_workspace.ps1 -RequireDualBackend` | **30/30 PASS** | `cargo fmt`、`clippy -D warnings`、双后端测试、3 套脚手架模板（含 `.persist_window_state`）、0 `syntect`、0 AGPL/GPL、0 `[patch.crates-io]`、Android `norel-design` + `norel-ui` 双后端全绿 |
| Android 双后端 `cargo clippy --target aarch64-linux-android -- -D warnings` | **PASS (0 warnings)** | `backend-gpui-fast` 与 `backend-gpui-pre` 均零警告 |
| Windows 双后端真机 `--check-workspace` & `--check-renderers` | **4/4 PASS** | `gpui-fast 0.1.22` 与 `gpui-pre 0.3.16` 均通过 |
| Studio `EditorLab` 真机截图 (`--page editor --visual-state E0`) | **PASS** | `PrintWindow` 非空校验 100%，`Open` / `Save As` 图标对齐无截断，光标与高亮行正常，`CleanExit` 0 孤儿进程 |
| 独立脚手架 Windows HiDPI（125%）窗口状态双轮端到端测试 | **PASS** | 第 1 轮退出后自动写入 `%APPDATA%\...\config\window-state.json`（`x=810.4, y=196.0, 1180.0×760.0`），第 2 轮启动精确还原为完全一致坐标（`0.0 px` DPI 漂移），0 孤儿进程 |
