# Phase 3 垂直切片验收报告：五大生产级应用 Patterns 与窄屏响应式规范

> **状态**：已通过独立真机全量验收（2026-12-06，Windows 11 双后端视觉、实时交互、基准与回归门禁全绿）  
> **接口冻结契约**：[docs/modules/phase3-contracts.md](phase3-contracts.md)  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/PATCHES.md](../PATCHES.md)

---

## 1. 五大生产级应用 Patterns 交付总览

全部 5 个 Pattern 均作为真实可复用 GPUI `Entity` 沉淀在 `foundation/norel-ui/src/patterns/`（纯逻辑状态与测试独立于 `*_data.rs`，视图拆分子模块全部 `<= 450` 行），并由 `apps/norel-studio` 按需惰性挂载（11 页导航 `NorelNavRail` 支持 `.overflow_y_scroll()`）：

| Pattern | 模块位置 | 核心生产能力 | 窄屏响应式（`< 680px`，`720×520` 零裁剪） |
| --- | --- | --- | --- |
| **`MiniWorkbench`** | `foundation/norel-ui/src/patterns/mini_workbench*.rs` | 10,000 行虚拟化 `uniform_list` 诊断流、IME 实时检索、`TabBar::underline()` 过滤、分栏详情检查器（含 `NorelScope` 预览）、`NorelRoot` Dialog/Sheet/Toast | 自动收折内部侧栏、隐藏固定 `320px` 右检查器、列表全宽展示，工具栏 `Detail` 按钮按需打开右侧 `Sheet` |
| **`SettingsPattern`** | `foundation/norel-ui/src/patterns/settings*.rs` | 4 大分类（`Appearance`/`Behavior`/`Keybindings`/`Network`）、12 项真实可编辑设置（`NorelSwitch`、`NorelStableSlot` 分段胶囊、上游 `Slider`、`Input`）、中英双语跨分类搜索、`NorelExpand` 脏状态保存条（`Reset`/`Apply` + Toast） | 左侧分类栏自动切换为顶部 `TabBar::underline()` 分类条，设置行 `.flex_wrap()` 零溢出 |
| **`FileBrowserPattern`** | `foundation/norel-ui/src/patterns/file_browser*.rs` | 204 节点确定性嵌套工作区树（零每行堆分配）、可点击折行面包屑、实时过滤、`Name`/`Kind`/`Size`/`Modified` 多列排序（`NorelStableSlot` 箭头）、结构化内缩框虚拟列表 + `Scrollbar`、右侧元数据与源码预览栏 | 隐藏 `Size`/`Modified` 次要列与固定右预览栏，工具栏 `Preview` 按钮按需打开右侧 `Sheet` |
| **`ChatAgentPattern`** | `foundation/norel-ui/src/patterns/chat_agent*.rs` | 可折叠 `NorelFeedbackLayer` 会话列表 + `+ New Thread`、区分 `Precision`/`Tonal` 的 User/Assistant 气泡、单消息可打断 **`NorelExpand` Tool Call / Reasoning Trace**、剪贴板代码卡片（`NorelStableSlot` `Copy`/`Copied`）、回车发送 Composer + `Fast`/`Balanced`/`Deep` 模式 | 左侧会话栏折叠为顶部 `Threads` 按钮，打开左侧 `Sheet` 抽屉切换或新建线程 |
| **`KnowledgePattern`** | `foundation/norel-ui/src/patterns/knowledge*.rs` | 双语笔记目录树 + 实时搜索、居中最佳阅读宽度（`680px`）画布（标签、Callout、Markdown 渲染、可勾选 `Checkbox` 清单与实时进度条）、`NorelStableSlot` **`Read`/`Edit` 实时切换**（上游 `Textarea` 同步更新预览/TOC/字数）、右侧 TOC 与统计栏 | `< 960px` 隐藏右侧 TOC 栏；`< 680px` 折叠左笔记树为顶部 `Notes` 按钮打开左侧 `Sheet` |

---

## 2. Windows 11 双后端 Release 真机基准（`tools/bench_windows.ps1`）

测试口径：Windows 11（RTX 4060 独显主屏，`1518×959` @ 125% DPI），Release LTO 构建，3s 预热 + 5s 采样，`WM_CLOSE` 优雅退出并校验 5s 孤儿进程数：

| 后端 | Pattern 场景 | 二进制 (MB) | 冷启 (ms) | Private WS 均值 / 峰值 (MiB) | WS 均值 (MiB) | Commit 均值 (MiB) | 孤儿进程 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `gpui-fast` | `workbench`（Precision Dark，10k 行） | `31.62` | `547.2` | **`25.52` / `25.52`** | `81.66` | `85.27` | **`0`** |
| `gpui-fast` | `settings`（Tonal Dark） | `31.62` | `465.1` | **`22.89` / `22.89`** | `78.76` | `81.07` | **`0`** |
| `gpui-fast` | `files`（Precision Dark，210 树节点） | `31.62` | `456.7` | **`25.85` / `25.85`** | `81.23` | `84.36` | **`0`** |
| `gpui-fast` | `chat`（Tonal Dark） | `31.62` | `458.8` | **`26.02` / `26.02`** | `81.78` | `85.78` | **`0`** |
| `gpui-fast` | `knowledge`（Tonal Light Sage） | `31.62` | `456.4` | **`25.91` / `25.91`** | `81.91` | `83.38` | **`0`** |
| `gpui-pre` | `workbench`（Precision Dark，10k 行） | `27.32` | `482.1` | **`23.53` / `23.53`** | `78.46` | `94.07` | **`0`** |
| `gpui-pre` | `settings`（Tonal Dark） | `27.32` | `453.5` | **`20.80` / `20.80`** | `75.54` | `89.90` | **`0`** |
| `gpui-pre` | `files`（Precision Dark，210 树节点） | `27.32` | `447.1` | **`23.82` / `23.82`** | `78.10` | `93.89` | **`0`** |
| `gpui-pre` | `chat`（Tonal Dark） | `27.32` | `452.0` | **`23.03` / `23.03`** | `77.76` | `91.86` | **`0`** |
| `gpui-pre` | `knowledge`（Tonal Light Sage） | `27.32` | `459.9` | **`23.44` / `23.44`** | `78.40` | `92.09` | **`0`** |

> 全部 10 组双后端运行均远低于 `<= 30 MiB` Private WS 门禁，`CleanExit = True (code = 0)`，`orphan_count = 0`，且严格惰性初始化确保新增 4 套生产 Pattern 对默认启动内存几乎零增量。

---

## 3. 缩放、压测、实时交互与静态门禁实证

1. **拖边缩放回归（`tools/bench_resize.ps1`，`gpui-fast` + `patches/gpui-fast-windows`，120 Hz 显示器）**：
   - `colors`：Test B `1.36 ms` / Test C **`103 Hz`** 同步绘制（`postIdle 0%`，PWS `24.8 -> 25.1 MiB`）；
   - `overlays`：Test B `1.12 ms` / Test C **`100 Hz`** 同步绘制（`postIdle 0%`，PWS `24.9 -> 25.4 MiB`）；
   - `workbench`：Test B `1.37 ms` / Test C **`105 Hz`** 同步绘制（`postIdle 0%`，PWS `32.8 -> 32.6 MiB`）。
2. **Phase 2 压测全项回归（`tools/stress_phase2.ps1`）**：
   - `gpui-fast`（4/4 PASS）：Motion 漂移 `-0.92 MiB`、Nav 漂移 `-0.11 MiB`、静止空闲 CPU **`0.00%`（`0ms`）**、最小化后台 CPU **`0.00%`（`0ms`）**、`Sheet`/`Dialog` 滚轮穿透 `0.0%`、`0` 孤儿；
   - `gpui-pre`（4/4 PASS）：Motion 漂移 `-1.35 MiB`、Nav 漂移 `-0.35 MiB`、静止 CPU `0.033%`、后台 CPU `0.268%`、`Sheet`/`Dialog` 滚轮穿透 `0.0%`、`0` 孤儿。
3. **真机交互与 `720×520` 窄窗审图（12 视觉 + 6 交互抓图全绿）**：
   - 全部 5 套 Pattern 在 `1200×760`（`Precision Dark` / `Tonal Dark` / `Tonal Light Sage` / `gpui-pre`）与最小窗 `720×520 --inspector closed` 均达成 **`0px` 裁剪/重叠**；
   - 实测通过：`SettingsPattern` 脏状态 `NorelExpand` 与跨分类 `"proxy"` 过滤、`FileBrowserPattern` `Size ↑` 排序与 `".md"` 实时预览、`ChatAgentPattern` `Tool Trace` 折叠与新消息发送生成 3 步轨迹、`KnowledgePattern` 任务勾选联动进度条与 `Read`/`Edit` `Textarea` 实时切换。
4. **静态与合规全绿**：
   - `tools/check_workspace.ps1 -RequireDualBackend`：**14/14 PASS**（含 `docs/PATCHES.md` 补丁治理门禁、0 `syntect`、0 AGPL/GPL/LGPL/SSPL、4 端 `norel-design` 交叉检查）；
   - 单元测试：**54/54 PASS**（`backend-gpui-fast`：`norel-design` 15、`norel-ui` 32、`norel-studio` 7）；**39/39 PASS** 与 `0` clippy 警告（`backend-gpui-pre`）；
   - 代码卫生：86 个 `.rs` 文件最大 `450` 行，`0` `unsafe`，`0` `.unwrap()`/`.expect()`/`todo!()`/`dbg!()`，`0` `paint_path`，`0` 常驻 `FastRoundedClip`。
