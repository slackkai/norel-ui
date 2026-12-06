# 临时上游补丁登记与清理清单（`[patch.crates-io]`）

> **治理铁律**：所有临时上游补丁均严格隔离在 `patches/` 目录并通过根 [Cargo.toml](../Cargo.toml) 的 `[patch.crates-io]` 接入，**绝不加入 `[workspace.members]`**，且**绝不污染 `norel-design` / `norel-ui` / `norel-studio` 源码**。一旦上游合入修复并发布新版本，按本文第 3 节清单一步删除。

---

## 1. 当前激活补丁总表

| 补丁 Crate | 上游基线版本 | 开源协议 | 补丁目录与统一 Diff | 修改文件（`4 files, +159/-13`） | 关联台账 | 状态 |
| --- | --- | --- | --- | --- | --- | --- |
| **`gpui-fast-windows`** | `0.1.20`（crates.io） | `Apache-2.0` | [patches/gpui-fast-windows/](../patches/gpui-fast-windows/Cargo.toml)<br>[patches/gpui-fast-windows.patch](../patches/gpui-fast-windows.patch) | `src/fast/frame.rs`（`+6/-2`）<br>`src/vsync.rs`（`+17/-0`）<br>`src/window.rs`（`+84/-0`）<br>`src/events.rs`（`+52/-11`） | [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md) §1、§3 | **临时启用（待上游合入后删除）** |

> 统一补丁文件 [patches/gpui-fast-windows.patch](../patches/gpui-fast-windows.patch) 已经 `git apply --check` 对原始 `gpui-fast-windows 0.1.20` 源码校验通过（exit `0`），可直接用于审计或向上游 `longbridge/gpui-fast` 提交 PR。

---

## 2. 补丁详情与精确根因

### Patch 1：修复 `FastRoundedClip` 之后 `PrimitiveBatch::Quads` 的 D3D11 深度范围破坏
- **精确位置**：`patches/gpui-fast-windows/src/fast/frame.rs:289-299`（`+6/-2`）
- **实测根因**：
  1. `gpui-fast 0.1.20` 将不透明圆角 Quad（如 `Range Slider` 的 `14×14` 深色圆形滑块）拆分为中心内接不透明矩形（`~10×10`，在 `opaque_quad_pipeline` 深度预通写入 `z_buf`）与 4 条外缘圆角带；
  2. 当上方元素（如 `NorelFeedbackLayer` 活跃水波纹）开启 `FastRoundedClip` 时，`rounded_clip::draw_group` 设置 `restore_upload = true; continue;`；
  3. 紧随其后的 `PrimitiveBatch::Quads` 批次在设置好 `[0.0, 1.0]` 深度范围并推进 `quad_cursor` 后，`if restore_upload` 无条件将视口深度覆盖为扁平 `[quad_depth(quad_cursor), quad_depth(quad_cursor)]`，导致较早绘制的滑块轨道与半透明外圈通过 `D3D11_COMPARISON_GREATER` 深度测试，直接覆盖在圆形滑块正中的 `10×10` 方形区域上。
- **修复内容**：在 `if restore_upload` 分支内按批次类型区分——下一批次为 `PrimitiveBatch::Quads(_)` 时恢复完整 `[0.0, 1.0]` 视口深度范围，仅对非 `Quads` 批次设置扁平深度 `[quad_depth(quad_cursor), quad_depth(quad_cursor)]`。

### Patch 2：平滑 Win32 模态拖边缩放（合并 `ResizeBuffers` + 刷新率节拍同步绘制 + 防黑闪）
- **精确位置**：
  - `patches/gpui-fast-windows/src/vsync.rs:25-48`（`+17/-0`）
  - `patches/gpui-fast-windows/src/window.rs:24, 47-166, 274, 338-346, 1132, 1142, 1161`（`+84/-0`）
  - `patches/gpui-fast-windows/src/events.rs:2, 103-116, 238-365, 960, 1421-1423`（`+52/-11`）
- **实测根因**：
  1. 原版在每次 `WM_SIZE` 中同步执行 `swap_chain.ResizeBuffers(3)` + 重建全屏 `D32_FLOAT` 深度缓冲（`~2.0ms`/次）而不立即绘制，在 240 Hz 鼠标移动下产生 `0%` 合并率并吃满单核 CPU；
  2. 原版在 `WM_ENTERSIZEMOVE` 内依赖低优先级 `SetTimer(hwnd, 1, USER_TIMER_MINIMUM)`（Windows 默认 `15.625 ms` ≈ 64 Hz 且易被高频鼠标事件饿死），叠加 DirectComposition `DXGI_SCALING_STRETCH` 造成明显拉伸橡皮筋与卡顿感；
  3. 未处理 `WM_ERASEBKGND`，缩放边缘易出现 GDI 背景闪烁。
- **修复内容**：
  1. **延迟并合并 `ResizeBuffers`**：`WM_SIZE` 仅登记 `pending_size`（最小化 `SIZE_MINIMIZED` 时清零），在 `PlatformWindow::{draw, draw_composed, render_to_image}` / `draw_window` 入口统一调用 `flush_pending_renderer_resize()`，确保每帧绘制最多执行 1 次 `ResizeBuffers`；
  2. **显示节拍驱动的 `WM_SIZE` 同步绘制**：`vsync::display_refresh_interval()` 读取 `DwmGetCompositionTimingInfo` 刷新间隔（`< 8ms` 的高刷屏如 240 Hz 自动倍频至整数分频 `>= 8ms` 即 `8.333ms` / ~120 Hz，上限 `16ms`，扣除 `500µs` 抖动余量）；处于 `in_size_move` 且达到节拍间隔时，在 `WM_SIZE` 内原子完成 `ResizeBuffers + draw + Present + DComp::Commit`，否则合并跳过并调用 `validate_current_paint`；
  3. **尾帧补齐与零泄漏定时器生命周期**：`ResizeLoopState` 将 `timeBeginPeriod(1)`/`timeEndPeriod(1)` 严格限定在 `WM_ENTERSIZEMOVE` 到 `WM_EXITSIZEMOVE` 之间，并在 `WM_DESTROY` 与 `Drop` 中双重兜底释放；`WM_TIMER` 按节拍补绘拖拽停顿尾帧，`WM_EXITSIZEMOVE` 立即刷出残留 `pending_size`；
  4. **`WM_ERASEBKGND`**：返回 `Some(LRESULT(1))`，彻底消除 GDI 背景闪烁。

---

## 3. 上游修复后的标准删除清单（Removal Checklist）

当 `longbridge/gpui-fast` 发布包含上述两项修复的新版 `gpui-fast-windows`（及配套 `gpui-kit`）后，严格按以下 3 步清理：

1. **升级上游依赖版本**：
   - 更新根 [Cargo.toml](../Cargo.toml) 中的 `gpui-kit`（或 `gpui-fast`）版本至包含修复的上游版本。
2. **移除本地补丁接入与文件**：
   - 删除根 [Cargo.toml](../Cargo.toml) 中的整个 `[patch.crates-io]` 段（`gpui-fast-windows = { path = "patches/gpui-fast-windows" }`）；
   - 删除 `patches/gpui-fast-windows/` 目录与 `patches/gpui-fast-windows.patch` 文件；
   - 更新 [docs/BACKEND_QUIRKS.md](BACKEND_QUIRKS.md) 中 §1 与 §3 的状态为“上游已修复”，并归档或清空本文件。
3. **执行全量回归验收**：
   - 运行 `pwsh -NoLogo -NoProfile -File tools/check_workspace.ps1 -RequireDualBackend`，确认 `Cargo.lock` 重新解析自 crates.io 且全部门禁 PASS；
   - 重新编译 Release 二进制，复测：
     * **Slider 水波纹深度回归**：在 `--preset tonal --seed indigo --theme dark --page controls` 点击 `NorelFeedbackLayer` 水波纹，确认下方 `Range Slider` 圆形滑块像素差仍为 `0.0000%`；
     * **拖边缩放回归**：运行 `tools/bench_resize.ps1`（Tests A/B/C 120Hz & 240Hz）与 `tools/stress_phase2.ps1`，确认平滑合并、无拉伸闪烁、`0.00%` 空闲/后台 CPU 与 `0` 孤儿进程。
