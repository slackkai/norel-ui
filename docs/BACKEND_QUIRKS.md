# 上游后端版本局限与临时规避台账（Backend Quirks）

> **文档定位**：本文件专门记录与**特定上游 crate 版本**强绑定的实现局限、实测源码行号、在 Norel 中的隔离边界以及未来升级后的移除条件。  
> **治理原则**（见 [docs/ARCHITECTURE_RULES.md](ARCHITECTURE_RULES.md) §5）：后端临时规避绝不进入 `norel-design` 或永久架构规范；`foundation/norel-ui/src/backend.rs` 作为全库**唯一内部后端能力适配点**（`BackendCaps`、`caps()`、`prepare_backdrop_transition()`、`wrap_transient_rounded_clip()`）集中封装全部 `#[cfg(feature = "backend-gpui-*")]` 差异，其余所有组件与 Patterns 仅查询语义能力；每次升级 `gpui-kit` / `gpui-fast` / `gpui-pre` / `gpui-base` 时逐条复核并及时清理已过时的规避。

---

## 1. `gpui-fast` `FastRoundedClip` 场景拆分开销、深度范围 Bug（`0.1.22` 已修复）& `gpui-pre` 无圆角溢出裁剪

- **状态**：`FastRoundedClip` 后 `PrimitiveBatch::Quads` 深度范围破坏 Bug **已在 `gpui-fast-d3d11 0.1.22`（`src/fast/frame.rs:286-294`）由上游修复**，原临时 `patches/gpui-fast-windows` 已删除；静态场景拆分开销与 `gpui-pre` 矩形裁剪边界仍由 `norel-ui` 隔离。
- **影响版本**：`gpui-fast 0.1.20–0.1.22`、`gpui-pre 0.3.15–0.3.16`
- **核验源码**：
  - `gpui-fast-windows-0.1.20/src/fast/rounded_clip.rs:2-4, 70-103, 188-193`
  - `gpui-fast-windows-0.1.20/src/fast/frame.rs:288-295`（`restore_upload` 深度范围破坏 Bug）
  - `gpui-fast-0.1.20/src/fast/rounded_clip_scene.rs:26-169`
  - `gpui-pre-0.3.15/src/style.rs:638-685`、`gpui-pre-0.3.15/src/elements/div.rs:2478, 2649`
- **真实机制与影响**：
  - **`gpui-fast 0.1.20`**：并不分配全屏离屏 RenderTarget；它通过绑定每帧 `3 × N`（`48 B/clip`）的 `R32G32B32A32_FLOAT` 几何纹理到像素着色器槽位 15（`PSSetShaderResources(15)`）在片元着色器中做解析椭圆裁剪——**天然兼容 Mica / Acrylic / 透明层 / 渐变背景**。真正开销在于开启圆角裁剪作用域后会执行 `rounded_clip_scene::compile`（拆分根/子场景图）、禁用该区域深度预通并产生小额每帧 SRV 驱动页抖动。若在静态或高频 resize 控件上常驻嵌套多个（如 `TabBar::segmented()`），拖拽缩放期间可造成显著额外渲染时间与 UMA 内存峰值；但若仅在**短生命周期活跃动效期间**（如点击水波纹播放的 ~380ms 内）按需启用，则空闲与 resize 期间成本严格为 **0**。
  - **已补丁修复的 `frame.rs:288-295` 深度 Bug**：原版 `gpui-fast-windows 0.1.20` 在 `rounded_clip::draw_group` 设置 `restore_upload = true` 后，紧随其后的 `PrimitiveBatch::Quads` 批次会被错误覆盖为扁平视口深度 `[quad_depth(quad_cursor), quad_depth(quad_cursor)]`，导致下方不透明圆角 Quad（如 `Range Slider` 滑块）中心内接方形区域被先前轨道重绘覆盖；当前已由 `patches/gpui-fast-windows` 修复（恢复 `Quads` 批次的 `[0.0, 1.0]` 深度范围）。
  - **`gpui-pre 0.3.15`**：不支持圆角溢出裁剪，`.overflow_hidden()` 仅提交矩形 `ContentMask<Pixels>`。
- **Norel 隔离边界**：
  - `foundation/norel-ui/src/backend.rs` + `feedback_layers.rs`：单一适配点 `backend::wrap_transient_rounded_clip` 结合 `backend::caps().shader_rounded_clip`，仅在 `!snapshots.is_empty()` 活跃水波纹期间按需挂载临时圆角裁剪并绘制真圆形 `paint_quad`；无着色器圆角裁剪后端自动退回四圆角 GPU SDF `compute_ripple_quad`。
  - `foundation/norel-ui/src/tabs.rs` + `segmented.rs` + `patterns/`：`NorelTabs`、`NorelSegmentedControl` 与 `NorelSurface` 结构化内缩框（Structural Inset Framing）在 6 套风格下均不产生常驻 `.rounded(>0).overflow_hidden()` 裁剪层。
- **移除条件**：当 `gpui-fast` 消除静态圆角裁剪的场景克隆/SRV 抖动，且 `gpui-pre`（或统一上游 GPUI）同步合入着色器圆角裁剪后，可移除 `backend-gpui-pre` 的 SDF 分支并放宽常驻圆角裁剪使用限制。

---

## 2. `gpui-fast 0.1.20` `path_cache.rs` 逐帧动画矢量路径 48 MiB 缓存滞留

- **影响版本**：`gpui-fast 0.1.20`
- **核验源码**：`gpui-fast-0.1.20/src/fast/path_cache.rs:24-150, 228-283`
- **真实机制与影响**：
  - `PathBuilder::build()` + `window.paint_path()` 将路径写入三级线程局部世代缓存（`BUILT` / `BINNED` / `MOVED`），以绝对坐标 `shape_key` 为键，每级上限 `2 × 8 MiB = 16 MiB`（合计最高滞留 **48 MiB** 才触发淘汰）。
  - 逐帧改变半径或坐标的矢量动画（如每帧重算 96 顶点水波纹多边形，或在 resize 中每像素重建的绝对坐标角标路径）会 100% 未命中并持续钉住数十 MiB 内存（实测连击水波纹曾引发 `+21.6 MiB` 漂移）。
- **Norel 隔离边界**：
  - `foundation/norel-ui/src/feedback_layers.rs` + `divider.rs`：水波纹与 `NorelDivider::dashed` 虚线分隔线全链路使用零路径缓存的 GPU SDF `window.paint_quad`（统一受 `backend::caps().avoids_animated_paint_path` 约束）——**未量化的逐帧动画多边形一律禁止 `paint_path`**。
  - `foundation/norel-ui/src/graph/stroke.rs` 将连线拆成 1 至 32 段（概览缩放降为 1 至 8 段，单段超过 160 设备像素时再细分以消除双线性端点溢色），绘制和命中测试共用同一条折线。两种后端都通过 `paint_svg` 复用固定大小的 `128×8` 线段蒙版与 `16×16` 方向箭头蒙版，端点和线宽只改变精灵变换。网格按设备像素对齐并按窗口可视面积调整绘制密度，上限为每个画布 2048 个点。以上是实现约束，实际帧耗时和显存占用需要在目标设备上测量。
- **唯一受控例外：`progress_render.rs` 环形进度**。旧版逐点盖章（`100..=512` 个 SDF 小圆）因 `snap_bounds` 整像素抖动 + `SrcOver` AA 边缘叠加导致锯齿/毛边。现采用混合方案：整圈轨道与 `>= 99.9%` 满环 = 1 个解析 SDF 环形 quad（`0` 路径）；部分弧与 indeterminate 扫描 = 1 条 `PathBuilder::stroke` 由两后端共有的 Slug GPU 二次 Bézier 覆盖率着色器解析抗锯齿。弧长量化为 `0.5%`（`<= 200` 桶）、indeterminate 相位量化为 `72` 档，原点吸附设备像素（`MOVED` 去重整像素平移），总形状 `<= 272` 个 × 约 1 KB `< 0.5 MiB`，远低于 `KEPT = 2048` / `8 MiB` 世代上限，不会触发 48 MiB 滞留。
- **移除条件**：当 `gpui-fast` 提供免缓存的瞬态路径绘制 API，或 `path_cache` 支持相对坐标归一化与短周期即时回收后，可重新评估动画级 `paint_path`。

---

## 3. `gpui-fast-windows` / `gpui-pre-windows` Win32 模态拖边缩放帧率上限与同步 `ResizeBuffers`

- **状态**：**追踪纯上游（已移除 `0.1.20` 临时补丁）**；`gpui-fast-windows 0.1.22` 与 `gpui-pre-windows 0.3.16` 在 `WM_ENTERSIZEMOVE` 下仍使用 `USER_TIMER_MINIMUM` 定时刷新，待上游原生改进。
- **影响版本**：`gpui-fast-windows 0.1.20–0.1.22`、`gpui-pre-windows 0.3.15–0.3.16`、`gpui-fast 0.1.20–0.1.22`
- **核验源码**：
  - `gpui-fast-windows-0.1.20/src/{events.rs:226-315, directx_renderer.rs:283,601-646,977-995,1384-1510, platform.rs:446-516}`
  - `gpui-pre-windows-0.3.15/src/{events.rs:223-277, directx_renderer.rs:571-614}`
  - `gpui-fast-0.1.20/src/{window.rs:2772-2776,3197-3215, fast/frame_schedule.rs:135-156}`
- **真实机制与影响**：
  - 进入 Win32 模态缩放循环（`WM_ENTERSIZEMOVE`）后，两后端均调用 `SetTimer(hwnd, 1, USER_TIMER_MINIMUM, None)`（Windows 默认时钟粒度 `15.625 ms` ≈ **64 Hz** 上限，且在高回报率鼠标移动下易被 `WM_MOUSEMOVE`/`WM_SIZE` 饿死），因此在 240 Hz 显示器上拖边缩放会有明显低帧率感。
  - 每次 `WM_SIZE` 同步调用 `swap_chain.ResizeBuffers(3, w, h, BGRA8, 0)` 并重建全屏 `D32_FLOAT` 深度缓冲（约 `2.0–2.4 ms`/次）而不立即绘制；`bounds_changed` 调用 `self.refresh()` 设置 `refreshing = true` 旁路 Retained 缓存触发全树重绘。
  - 已核验全量 `GPUI_*` 环境变量与 `WindowDecorations::Server/Client`，不存在可调整该行为的公开开关；`GPUI_DISABLE_DIRECT_COMPOSITION=1` 经实测在全部场景均更慢。
- **Norel 隔离边界**：
  - 不在应用层编写 `unsafe` Win32 `WndProc` 劫持；通过 `foundation/norel-ui` 与 `apps/norel-studio` 保持单帧绘制轻量（`uniform_list`、`.fixed()` 固定分栏、惰性缓存），将自身单帧绘制压缩到最小。
- **移除条件**：当上游 `gpui-*-windows` 改为 VSync/Waitable SwapChain 对齐的缩放绘制或合并 `ResizeBuffers` 节流并支持跨尺寸局部保留后，可更新基准并归档此项。

---

## 4. `gpui-base 0.12.0` + `gpui-fast 0.12.0` 中文 IME 预编辑下划线断 Run（`font_size.next_up()`）与 DirectWrite 行度量回退

- **影响版本**：`gpui-base 0.12.0`、`gpui-fast 0.12.0`、`gpui-fast-windows 0.1.20`
- **核验源码**：
  - `gpui-base-0.12.0/src/input/base/element.rs:4017`（`split_run_for_ime_underline`）
  - `gpui-fast-0.12.0/src/text_system.rs:896`（`decoration_changed`）
  - `gpui-fast-windows-0.1.20/src/direct_write.rs:542-550, 566-571`、`gpui-fast-0.12.0/src/text_system/line.rs:556-557`
- **真实机制与影响**：
  - **预编辑下划线断 Run**：中文 IME 组合态为 `ime_marked_range` 添加下划线时，`gpui-base` 切分样式 Run，`gpui-fast` 因 `decoration_changed` 拆分 `font_runs`，随后 DirectWrite 层在相邻 Run 边界交替使用 `font_size.next_up()` 刻意打断跨 Run 字偶距/连字整形，造成预编辑期光标邻近文本出现轻微像素跳动（与所选字体无关）。
  - **DirectWrite 行基线度量**：`GetLineMetrics` 汇总整行实际命中字体族的 `ascent/descent` 后以 `baseline_offset.y = (line_height + ascent - descent) / 2.0` 定位；在 `Segoe UI`（`zh-CN`）下，纯 ASCII 与中英混排差异仅 `-0.024px`（不可察觉），但空行/纯中文（0 个拉丁字形）与含拉丁字形切换时存在约 `-0.468px`（~1 物理像素）微跳。
- **Norel 隔离边界**：
  - `foundation/norel-ui/src/theme_bridge.rs` 保持系统原生 `.SystemUIFont`（`SPI_GETICONTITLELOGFONT`），不以全局强制替换 `Microsoft YaHei UI` 为代价牺牲原生英文字体排版质感；仅在确需零跳动纯中文表单的场景保留实例级字体覆写能力。
- **移除条件**：当上游 `gpui-fast`/`gpui-base` 在下划线装饰时不拆分 `font_runs`（取消 `font_size.next_up()` 边界黑魔法）并基于主字体固定行基线度量后，彻底消除此局限。

---

## 5. `gpui-fast-windows 0.1.20` 宿主 ComCtl32 v6 Manifest 强制依赖

- **影响版本**：`gpui-kit 0.12.0` + `gpui-fast 0.1.20` / `gpui-fast-windows 0.1.20`
- **核验源码**：`gpui-kit 0.12.0` 特性链自动启用 `gpui-fast/windows-manifest-provided-by-host`
- **真实机制与影响**：
  - 宿主 Windows 可执行文件若未嵌入声明 `Microsoft.Windows.Common-Controls 6.0.0.0` 的 Win32 Application Manifest，启动会在 Windows Loader 直接报 `0xC0000139`（`STATUS_ENTRYPOINT_NOT_FOUND`：`comctl32.dll!TaskDialogIndirect`）。
- **Norel 隔离边界**：
  - 集中隔离在 `foundation/norel-ui/src/windows_manifest.rs` 与各桌面应用 `build.rs`（仅在 `target_os = "windows" && target_env = "msvc" && backend-gpui-fast` 时向链接器传递 `/MANIFEST:EMBED` + `/MANIFESTINPUT`）。
- **移除条件**：当 `gpui-kit` / `gpui-fast-windows` 默认安全内嵌 ComCtl32 v6 清单或取消对 `TaskDialogIndirect` 的硬性加载期符号依赖后，可移除宿主 `build.rs` 注入。

---

## 6. Slice 1 上游核验局限：DWM Backdrop 生命周期、`KeyBinding::new` 陷阱与 `gpui-component 0.12` 隐性红线控件

- **影响版本**：`gpui-fast 0.1.20`、`patches/gpui-fast-windows`、`gpui-pre 0.3.15`、`gpui-pre-windows 0.3.15`、`gpui-component 0.12.0`、`gpui-base 0.12.0`
- **核验源码**：
  - **DWM Backdrop 复位与无安全降级**：
    - `gpui-pre-windows-0.3.15/src/window.rs:923-940, 1604-1626`、`gpui-pre-windows-0.3.15/src/directx_renderer.rs:376-379`
    - `patches/gpui-fast-windows/src/window.rs:1008-1026, 1720-1742`、`patches/gpui-fast-windows/src/fast/backdrop.rs:33-48`、`directx_renderer.rs:403-406`、`fast/partial.rs:1241-1244`
    - `gpui-fast-0.1.20/src/window.rs:3503-3506` / `gpui-pre-0.3.15/src/window.rs:3475-3478`（`set_background_appearance` 不主动触发重绘）
    - `util.rs:130-144`、`window.rs:663`、`events.rs:1300`（`DWMWA_USE_IMMERSIVE_DARK_MODE` 仅跟随 OS 外观，无应用级覆写接口）
  - **快捷键 `KeyBinding::new` 陷阱**：
    - `gpui-fast-0.1.20` / `gpui-pre-0.3.15`：`keymap/binding.rs:35-68`、`platform/keystroke.rs:158-161`
  - **控件隐性红线**：
    - `gpui-component-0.12.0/src/skeleton.rs:48-57`（无保护无限 `Animation::new(2s).repeat()`）
    - `gpui-component-0.12.0/src/progress/progress_circle.rs:183-193` + `gpui-base-0.12.0/src/plot/shape/arc.rs:237, 250`（`window.paint_path` + 无保护无限动画）
    - `gpui-component-0.12.0/src/separator.rs:90-117`（虚线模式调用 `window.paint_path`）
    - `gpui-component-0.12.0/src/command/state.rs:960-967`、`accordion.rs:109-114`（默认 `bordered: true` 链式 `.rounded().overflow_hidden()`）、`table/table.rs:113`
- **真实机制与影响**：
  - **`gpui-pre-windows` DWM Backdrop 重置缺失与无降级保护**：
    - `gpui-pre-windows 0.3.15` 在切换回 `Opaque`/`Transparent` 时只调 `set_window_composition_attribute(hwnd, None, 0/2)` 而**从不重置 `DWMWA_SYSTEMBACKDROP_TYPE`**，导致运行期 `Mica -> Opaque` 后底层 Mica 滞留；`Blurred` 始终走未文档化 Win10 WCA `state=4`，直接 `Blurred -> Mica` 会残留 WCA accent；
    - 两后端在 `dwBuildNumber < 22621`、系统高对比度开启、OS 透明效果关闭或 `GPUI_DISABLE_DIRECT_COMPOSITION=1|true` 时均不主动回退 `Opaque`，仍将后缓冲清空为 `[0.0; 4]`，引发透穿或纯黑帧；且 `DWMWA_USE_IMMERSIVE_DARK_MODE` 仅跟随系统明暗，应用内极性冲突时会产生严重灰雾/对比度劣化；
    - `Window::set_background_appearance` 仅修改状态而不请求重绘，调用方必须紧跟 `window.refresh()`。
  - **`KeyBinding::new` Panic 与 `"secondary-"` 拒绝**：`KeyBinding::new` 仅接受 `&'static str`、解析失败直接 panic，且因向 `Keystroke::parse_internal` 传入 `os: None` 而直接拒绝 `"secondary-"` 跨平台主修饰符。
  - **`gpui-component 0.12` 控件性能与内存陷阱**：
    - 裸 `Skeleton` 无条件无限重绘且缺少 `cx.reduce_motion()` 与 `window.is_window_active()` 守卫，直接破坏静止 `0.00%` CPU 红线；
    - `ProgressCircle` 同时触犯 `paint_path`（48 MiB `path_cache`）与无保护无限动画红线；`Separator::{dashed, horizontal_dashed, vertical_dashed}` 触犯 `paint_path` 红线；
    - `Command` 与 `Accordion` 默认 `bordered: true` 在同一节点链式 `.rounded(radius_lg).overflow_hidden()` 造成常驻 `FastRoundedClip`；stateless `Table` 自带 `.overflow_hidden()`，外部叠加 `.rounded()` 同样触发 `FastRoundedClip`。
- **Norel 隔离边界**：
  - `foundation/norel-ui/src/backend.rs` + `backdrop.rs` + `theme_bridge.rs`：零 `unsafe` 结合 `windows-version 0.1` + `windows-registry 0.6` 探测 Win11 Build `>= 22621`、`HighContrast\Flags` bit `0x1`、`EnableTransparency` 与 `GPUI_DISABLE_DIRECT_COMPOSITION`，结合 `window.appearance()` 极性冲突校验自动回退 `Opaque`；过渡前统一调用 `backend::prepare_backdrop_transition(window, target)`（仅当 `caps().needs_pre_backdrop_reset` 时先经 `Opaque` 清除 WCA 残留）并紧跟 `window.refresh()`；`active_surface_bg` 在 `Opaque` 下强制 `a = 255` 实色底彻底遮蔽 `gpui-pre` DWM 滞留。
  - `foundation/norel-ui/src/keymap_bridge.rs`：全链路使用零 panic 的 `KeyBinding::load(..., cx)`，禁止 `KeyBinding::new`。
  - `foundation/norel-ui/src/upstream.rs` + `progress.rs` + `divider.rs` + `skeleton.rs` + `command_palette.rs` + `layout.rs`：屏蔽上游 `ProgressCircle` 与裸 `Skeleton`，改为对外提供全功能引擎安全的 `NorelProgress`（线性 + GPU-SDF 环形 + 受窗体活跃度与 `reduce_motion` 门控的可选不确定态）、`NorelDivider`（实线 + GPU-quad 虚线 + 标签）与 `NorelSkeleton`（默认静态）；`Command` 与 `Accordion` 强制 `.bordered(false)` 并由 `NorelSurface` / `NorelInsetFrame` 承载边框与圆角。
- **移除条件**：当 `gpui-pre-windows` 合入 `DWMSBT_AUTO` 复位与 Win11 Acrylic 路径、两后端内置 Build/HighContrast/DComp 安全降级、上游 `Skeleton` 具备 `reduce_motion` + 失焦停帧、`Command`/`Accordion` 将 `.rounded()` 与 `.overflow_hidden()` 分离至独立节点后，可逐项收缩对应规避层。

---

## 附注：帧调度栈约束与集显 UMA 内存口径说明

1. **`Window::request_animation_frame()` 栈约束**（`gpui-fast-0.1.20/src/window.rs:3131, 6008`）：`request_animation_frame()` 依赖 `rendered_entity_stack.last()`，在 `on_mouse_down`/`on_click` 等输入分发阶段调用会直接 panic；所有交互原语在事件回调中仅触发 keyed state `cx.notify()` + `window.refresh()`，严格在 `render`/`prepaint` 阶段请求动画帧。
2. **集显 UMA vs 独显 VRAM 的 `Private WS` 测量口径**：在 Intel UHD 等 UMA 核显主屏（如 `2560×1600 @ 150% DPI`）上，D3D11 三重缓冲交换链、深度目标与 Intel UMD 驱动池计入进程 `Private WS`（约占 **`+38–41 MiB`**，表现为 `54–60 MiB`），而在独立显卡（如 RTX 4060）主屏上该部分位于独立显存（同二进制表现 **`21–28 MiB`**）。跨机器或跨外接屏对比内存基准时，必须先记录 `DXGI Adapter[0]` 名称与窗口物理像素尺寸，避免误判为应用层内存泄漏。
