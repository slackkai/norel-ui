# Phase 3 核心接口冻结契约：应用级 Patterns 与窄屏响应式规范（Wave 3A Single Source of Truth）

> **状态**：已冻结（2026-12-06，Wave 3A 契约）  
> **适用范围**：`foundation/norel-ui/src/patterns/**` 与 `apps/norel-studio/**`  
> **上位规范**：[docs/ARCHITECTURE_RULES.md](../ARCHITECTURE_RULES.md)（v3.1）、[docs/BACKEND_QUIRKS.md](../BACKEND_QUIRKS.md)、[docs/modules/phase2-contracts.md](phase2-contracts.md)

---

## 0. Phase 3 通用工程与响应式铁律

1. **生产级复用组件**：全部 5 个 Pattern 均须作为真实可交互的 GPUI `Entity` / `Render` 组件沉淀在 `foundation/norel-ui/src/patterns/` 并从 `norel_ui::patterns` 与 crate 根重导出，严禁在 `apps/norel-studio` 内写演示专用假组件。
2. **代码与设计卫生**：
   - `#![forbid(unsafe_code)]`，零 `.unwrap()` / `.expect()` / `todo!()` / `dbg!()`；
   - 每文件 `<= 450` 行、每函数 `<= 100` 行；`backend-gpui-fast` 与 `backend-gpui-pre` 双后端 `clippy -D warnings` 0 警告；
   - **零动态文案硬编码像素宽**：所有多态标签/按钮/排序箭头/开关文案统一使用 `NorelStableSlot` 或 `flex_1().min_w(px(0.0)).text_right()` 槽；
   - 保持原生 `.SystemUIFont`、结构化内缩框（零不透明假圆角遮罩）、零 `paint_path`、零常驻 `FastRoundedClip`（所有标签栏统一使用 `TabBar::underline()`，禁止 `.segmented()` / `.pill()`）；
   - 100% 响应 `Precision` / `Tonal`、`Light` / `Dark` / `OLED`、5 套 HCT Seed Color、`Compact` / `Standard` / `Comfortable` 与 `Reduced Motion`。
3. **统一窄屏响应式断点（确保 `720×520` 最小窗 `0px` 裁剪）**：
   - 公共辅助常量（`foundation/norel-ui/src/patterns/mod.rs`）：
     * `pub const NARROW_PATTERN_BREAKPOINT_PX: f32 = 680.0;`（有效内容区宽度 `< 680px` 时进入单栏折叠布局，次级侧栏/详情检查器切换为按需 `NorelRoot::open_sheet` 或顶部 `TabBar::underline()`）；
     * `pub const WIDE_AUX_BREAKPOINT_PX: f32 = 960.0;`（低于该宽度自动隐藏三栏模式中的第三辅助栏，如知识库右侧 TOC）；
     * `pub fn is_narrow_stage(available_width_px: f32) -> bool { available_width_px < NARROW_PATTERN_BREAKPOINT_PX }`（方便纯逻辑单测）。
   - 所有容器列均须显式 `.min_w(px(0.0))` + `.min_h(px(0.0))`，顶部工具栏/面包屑使用 `.flex_wrap()`。

---

## 1. `foundation/norel-ui/src/patterns/` 模块布局与导出

```rust
// foundation/norel-ui/src/patterns/mod.rs
pub const NARROW_PATTERN_BREAKPOINT_PX: f32 = 680.0;
pub const WIDE_AUX_BREAKPOINT_PX: f32 = 960.0;

pub use chat_agent::ChatAgentPattern;
pub use file_browser::FileBrowserPattern;
pub use knowledge::KnowledgePattern;
pub use mini_workbench::MiniWorkbench;
pub use settings::SettingsPattern;
```
同步在 `foundation/norel-ui/src/lib.rs` 顶层 `pub use patterns::{ChatAgentPattern, FileBrowserPattern, KnowledgePattern, MiniWorkbench, SettingsPattern};`。

每个 Pattern 均拆分为**纯逻辑数据/状态模块（`*_data.rs`，零 GPUI 渲染代码，附完整单元测试）** + **视图模块（`*.rs`，必要时拆分辅助子视图保持 `<= 450` 行）**。

---

## 2. 五大 Pattern 冻结公开 API 与状态契约

### 2.1 `MiniWorkbench`（升级窄屏响应式，`mini_workbench*.rs`）
- **保持既有公开接口不变**：`MiniWorkbench::new(window, cx)`、`open_inspector_sheet`、`open_action_dialog`、`total_rows`、`filtered_len`、`background_scroll_events`。
- **Phase 3 窄屏升级**：
  - 当工作台可用宽度 `< 680px`（如 `720×520` 窗口）时：自动隐藏固定 `320px` 右侧详情栏（且收折内部侧栏），主区域全宽展示 10,000 行 `uniform_list`，并在工具栏提供 `Detail` 按钮通过 `NorelRoot::open_sheet(Placement::Right, ...)` 按需打开选中行详情与 `NorelScope` 覆写预览，确保 `720×520` 下 `0px` 右缘裁剪。

### 2.2 `SettingsPattern`（`settings.rs` + `settings_data.rs` [+ `settings_rows.rs`]）
- **公开 API**：
  ```rust
  pub struct SettingsPattern { /* Entity state */ }
  impl SettingsPattern {
      pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self;
      pub fn dirty_count(&self) -> usize;
      pub fn active_category(&self) -> SettingsCategory;
  }
  // impl Render for SettingsPattern
  ```
- **纯逻辑模型（`settings_data.rs`）**：
  - `pub enum SettingsCategory { Appearance, Behavior, Keybindings, Network }`（含 `ALL` 与中英双语检索关键词）；
  - `SettingsModel`：内置 4 个分组的真实可修改配置项（含开关、多选选项、滑块数值、文本配置），提供 `filtered_items(category, query)`（搜索词非空时跨全部分组检索）、`dirty_count()`、`is_dirty()`、`reset()`、`apply()`。
- **交互与布局不变量**：
  - 顶部双语实时搜索 `Input`；配置项使用真实 `NorelSwitch`、`NorelStableSlot` 分段选项按钮、上游 `Slider` 与 `Input`；
  - 底部/顶部脏状态条使用 **`NorelExpand`** 包裹，脏项 `> 0` 时丝滑展开显示 `N unsaved` + `Reset` + `Apply`（点击 `Apply` 提交并触发 `NorelRoot::push_toast(ToastLevel::Success, ...)`）；
  - **窄屏（`< 680px`）**：左侧分类导航自动收起并切换为顶部 `TabBar::underline()` 分类条，各设置项行 `.flex_wrap()` 零溢出。

### 2.3 `FileBrowserPattern`（`file_browser.rs` + `file_browser_data.rs` [+ `file_browser_preview.rs`]）
- **公开 API**：
  ```rust
  pub struct FileBrowserPattern { /* Entity state */ }
  impl FileBrowserPattern {
      pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self;
      pub fn visible_count(&self) -> usize;
  }
  // impl Render for FileBrowserPattern
  ```
- **纯逻辑模型（`file_browser_data.rs`）**：
  - `pub enum FileSortKey { Name, Kind, Size, Modified }`、`pub enum SortDirection { Asc, Desc }`；
  - `FileBrowserModel`：确定性构建 `~200` 个嵌套目录与工作区文件节点（零每行堆字符串 churn），支持 `toggle_folder(id)`、`navigate_to(folder_id)`、`breadcrumbs()`、`set_filter(query)`、`toggle_sort(key)`、`visible_rows()`。
- **交互与布局不变量**：
  - 顶部可点击面包屑导航（`.flex_wrap()`）+ 实时过滤 `Input`；
  - 可排序表头（`Name` / `Kind` / `Size` / `Modified`，排序箭头采用 `NorelStableSlot` 防列跳动）+ 虚拟化 `gpui_kit::uniform_list` + 结构化内缩框 + 垂直 `Scrollbar`；
  - 右侧可折叠元数据与代码片段预览栏；
  - **窄屏（`< 680px`）**：隐藏右侧固定预览栏并隐藏次要列（`Size`/`Modified`），通过工具栏 `Preview` 按钮打开 `NorelRoot::open_sheet(Placement::Right, ...)` 展示当前选中文件元数据与代码预览。

### 2.4 `ChatAgentPattern`（`chat_agent.rs` + `chat_agent_data.rs` [+ `chat_agent_view.rs`]）
- **公开 API**：
  ```rust
  pub struct ChatAgentPattern { /* Entity state */ }
  impl ChatAgentPattern {
      pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self;
      pub fn thread_count(&self) -> usize;
      pub fn active_message_count(&self) -> usize;
  }
  // impl Render for ChatAgentPattern
  ```
- **纯逻辑模型（`chat_agent_data.rs`）**：
  - `pub enum AgentMode { Fast, Balanced, Deep }`；
  - `ChatAgentModel`：管理多会话线程、用户/助手消息、可选代码块与工具调用轨迹（`Vec<ToolTraceStep>` + `trace_expanded: bool`），支持 `create_thread()`、`select_thread(id)`、`toggle_trace(msg_id)`、`send_message(text, mode)`（追加用户消息并同步生成结构化模拟助手回复与可折叠 Tool Trace）。
- **交互与布局不变量**：
  - 左侧可折叠会话列表（`NorelFeedbackLayer` 行项 + `+ New Thread` 按钮）；
  - 中央消息流区分 User 与 Assistant 视觉层级（`Precision` 1px 细线区块 vs `Tonal` 柔和 `primary_container` / `surface_container` 容器）；
  - **工具调用 / 推理轨迹使用 `NorelExpand`** 可中途打断展开/折叠；等宽代码片段区提供 `Copy` / `Copied` 按钮（`NorelStableSlot` + `cx.write_to_clipboard`）；
  - 底部 Composer 包含 `Input` + `Fast`/`Balanced`/`Deep` 模式切换（`NorelStableSlot`）+ `Send` 按钮（支持回车发送）；
  - **窄屏（`< 680px`）**：左侧会话栏自动折叠为顶部 `Threads` 按钮，点击后以 `NorelRoot::open_sheet(Placement::Left, ...)` 抽屉切换或新建会话。

### 2.5 `KnowledgePattern`（`knowledge.rs` + `knowledge_data.rs` [+ `knowledge_view.rs`]）
- **公开 API**：
  ```rust
  pub struct KnowledgePattern { /* Entity state */ }
  impl KnowledgePattern {
      pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self;
      pub fn active_mode(&self) -> KnowledgeMode;
  }
  // impl Render for KnowledgePattern
  ```
- **纯逻辑模型（`knowledge_data.rs`）**：
  - `pub enum KnowledgeMode { Read, Edit }`；
  - `KnowledgeModel`：管理笔记/文档目录树、实时搜索、文档标签、Callout 提示框、章节标题（TOC）、Markdown 正文与可交互任务清单（`toggle_check(item_id)`、`checklist_progress() -> (done, total)`、`reading_stats() -> (words, minutes)`、`update_markdown(text)` 同步预览正文）。
- **交互与布局不变量**：
  - 左侧可折叠笔记目录树 + 实时搜索 `Input`；
  - 中央居中最佳阅读宽度（`max_w(px(680.0))`）正文区：展示标题、标签、Callout、正文段落与可勾选 Checklist（实时更新完成进度条与计数）；顶部 **`Read` / `Edit` 切换（`NorelStableSlot`）** 可无缝切至上游 `Textarea` 实时编辑 Markdown，切回 `Read` 立即反映最新正文；
  - 右侧可折叠目录大纲（TOC）与字数/阅读时长统计面板；
  - **响应式折叠**：`< 960px` 隐藏右侧 TOC 栏；`< 680px` 同时收折左侧笔记树，通过顶部 `Notes` 按钮以 `NorelRoot::open_sheet(Placement::Left, ...)` 抽屉选择文档，确保 `720×520` 阅读/编辑主列零裁剪。

---

## 3. `apps/norel-studio` 集成与 CLI 契约

1. **`PatternsPage` 枚举扩展（`apps/norel-studio/src/cli.rs`）**：
   ```rust
   pub enum PatternsPage {
       MiniWorkbench, // slug: "workbench"
       Settings,      // slug: "settings"
       Files,         // slug: "files" (aliases: "file-browser", "browser")
       Chat,          // slug: "chat"  (alias: "agent")
       Knowledge,     // slug: "knowledge" (aliases: "notes", "docs")
   }
   ```
   `StudioPage::ALL` 扩展至 `11` 页（Foundations 3 + Components 3 + Patterns 5），CLI `--page` 完整解析并附单元测试。
2. **严格惰性初始化**：`StudioShell` 以 `Option<Entity<...>>` 持有全部 5 个 Pattern，仅在首次访问对应页面时构造，确保未访问页面零额外启动耗时与内存占用。
3. **窄窗壳层配合**：`StudioShell` 在 `< 960px` 窗口自动收折外侧侧栏（在 multi-pane Pattern 上 `< 1400px` 收折外侧 Precision 侧栏），并将 Inspector 保持可收折，保证在 `1200×760` 与 `720×520` 下所有 5 个 Pattern 均有充裕空间且零溢出。
