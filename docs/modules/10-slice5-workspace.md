# Slice 5 · 从 Norel 创建独立桌面项目

Norel 提供 Rust / GPUI 视图、主题、交互和窗口布局。宿主应用持有业务模型、网络和磁盘访问、异步任务、权限以及持久化策略。Studio 用于选择设计语言、查看示例和验证交互，生成的项目无需依赖 Studio。

## 用模板起步

在 Norel 仓库根目录运行以下命令。选项可以写在目录前后，例如 `norel init --layout workspace my-app`。运行 `norel init --help` 查看完整选项。目标路径必须是新目录。已有目录会原样保留。

```powershell
cargo run -p norel -- init ../my-tool --layout workspace --preset precision
cargo run --manifest-path ../my-tool/Cargo.toml -- --check
cargo run --manifest-path ../my-tool/Cargo.toml
```

选择 `--layout minimal` 或省略该参数即可从单个内容区开始。选择 `--layout workspace` 可得到侧栏、两个中心标签、预览分离与布局重置。目录名包含空格或中文时用 `--name my-tool` 指定 ASCII 包名。可用 `cargo install --path tools/norel` 安装本地生成器，再执行 `norel init <新目录>`。

| 新项目文件 | 何时修改 |
| --- | --- |
| `src/content.rs` | 首先替换内容区或面板回调，将已有视图的实体传进来 |
| `src/main.rs` | 调整窗口启动、主题切换或全局命令 |
| `norel.toml` | 修改初始主题、密度、种子等设计决策，重新运行 `--check` |
| `Cargo.toml` | 增加业务依赖、调整本地路径和后端 |
| `build.rs`、`resources/norel-app.manifest` | Windows MSVC 启动配置，通常无需改动 |

生成项目有独立的 Cargo 工作区，直接引用当前检出目录的 `norel-ui`（无需本地 `[patch.crates-io]` 补丁）。可在生成时用 `--source <Norel 根目录>` 指定其他检出。生成器同时从该检出读取 Windows 构建脚本和应用清单，支持本机路径和 UNC 共享路径。移动仓库或换开发机后只需调整 `norel-ui` 本地路径。后续重新生成请使用新目录。生成器不会自动合并升级。

默认启用 `backend-gpui-fast`。另一后端可在新项目下用 `cargo run --no-default-features --features backend-gpui-pre` 启动。两个后端互斥。生成项目关闭了 `norel-ui` 的默认特性，显式选择后端。现有使用默认特性的项目仍可访问 `demo-data`。Studio 单独启用它。涉及真实数据时请显式使用下方的宿主构造方法，即使启用了演示数据也能避免生成示例回复。

## 组合和保存布局

在创建宿主视图时初始化一次。下面的 `editor` 和 `preview` 是宿主已创建的 GPUI 实体。把 `area` 和 `workspace` 放进宿主状态，渲染时使用 `NorelDockFrame::new(&area).fill_height(true)`。完整可编译示例见 [workspace 模板](../../tools/norel/templates/workspace.rs.in)。

```rust
use norel_ui::{NorelDockSkin, NorelPanel, NorelWorkspace};
use norel_ui::upstream::DockLayout;

let (area, _handle) = NorelDockSkin::dock_area("main", Some(1), None, window, cx);
let a = NorelPanel::new("editor", "Editor", cx, move |_, _| editor.clone())
    .closable(false)
    .mount(cx);
let b = NorelPanel::new("preview", "Preview", cx, move |_, _| preview.clone()).mount(cx);
let tabs = DockLayout::tabs().panel_view(a, cx).panel_view(b, cx);
area.update(cx, |dock, cx| {
    dock.set_center(DockLayout::h_split().child(tabs, None), window, cx);
});
let workspace = NorelWorkspace::attach(&area, window, cx)?;
```

- 先填充所有可用面板再调用 `attach`。每个面板的键在同一工作区内唯一，显示标题可以本地化。控制器在绑定时记录面板集合。自定义上游面板需在 `dump` 中返回稳定的 `panel_name`。
- 从主窗口调用 `detach("preview", window, cx)`，也可以在放置目标上把 `DragPanel::panel()` 交给 `detach_panel`。保留至少一个中心标签。快照中的每个分组都必须有内容，空分栏和空标签组会在更改布局前被拒绝。每个分离窗口承载一个面板，关闭时面板回到原区域。关闭和恢复布局发生在同一帧时，以显式恢复的布局为准。用 `show` 主动回收或重新打开已关闭的面板，用 `reset` 回到初始布局。
- 用 `workspace.snapshot(cx).to_json()?` 得到分割方向、尺寸、标签顺序和选择、侧栏开关、分离面板及回收区域。面板内容和分离窗口的屏幕坐标不写入快照。宿主决定保存位置和保存时机。
- 启动时先创建同一组面板，再用 `WorkspaceSnapshot::from_json(&text)?` 和 `workspace.restore(&snapshot, window, cx)?` 恢复。调整面板集合时可递增 `dock_area` 的版本。遇到未知键、重复键或版本不符时保留当前布局，宿主可提示用户重置。

## 五套视图的数据接口

| 视图 | 初始化 | 事件与回写 |
| --- | --- | --- |
| `MiniWorkbench` | `with_entries` 和 `with_labels` | `on_select`、`on_change`。用 `set_entries` 刷新，按唯一的 `seq` 保留选择 |
| `SettingsPattern` | `with_model(SettingsModel::with_values(…), …)` | `on_change` 接收草稿。同步提交用 `on_apply`，等待外部保存用 `on_apply_request` |
| `FileBrowserPattern` | `with_model(FileBrowserModel::from_nodes(…), …)` | `on_select`、`set_model`。文件 ID 会被规范化为本次快照内的索引，跨刷新可用 `model.find_id_by_path(full_path)` 映射 |
| `ChatAgentPattern` | `with_model(ChatAgentModel::from_threads(…), …)` | `on_submit`、`on_select_thread`、`set_model`，支持按会话增量回写 |
| `KnowledgePattern` | `with_model(KnowledgeModel::from_docs(…), …)` | `on_select`、`on_change`、`set_model` 同步查询和编辑区 |

保存设置时，`on_apply_request` 在本次视图更新结束后接收提交时的草稿快照，可以在回调中安全地更新同一实体。克隆请求时的快照并交给保存任务。保存成功后，对快照执行 `apply()`，再通过 `set_model` 回写。若用户已继续编辑，宿主应先合并新修改或丢弃过期确认。失败时保留草稿。

聊天的 `on_submit` 提供 `ChatSubmission`，内含会话 ID、用户消息 ID、正文和模式。宿主自行发起请求。在回调结束后更新视图实体，避免在同一实体的更新中再次借用它。以下步骤可分别在请求开始、分块到达和完成时执行。

```rust
let stream = model.begin_reply(event.thread_id, event.mode, "10:45");
if let Some(stream) = stream {
    model.push_delta(stream, "Hello");
    model.push_delta(stream, " world");
    model.finish_reply(stream, vec![], None);
}
```

通过 `view.model_mut()` 写入后调用 `cx.notify()`。用户切换会话后继续使用原请求的 `ChatStream`。取消时由宿主停止传输并调用 `cancel_reply`。已完成、已取消或来自被替换模型的旧分块会被忽略。

## 验证

```powershell
cargo run -p norel-studio -- --page workspace
cargo run -p norel-studio -- --check-workspace
cargo run -p norel-studio --no-default-features --features backend-gpui-pre -- --check-workspace
pwsh -File tools/check_workspace.ps1 -RequireDualBackend
```

Workspace Lab 的保存按钮只保留本次会话中的快照。可拖到面板边缘分屏，拖到指定区域创建窗口，关闭或点击返回按钮回收。当前没有任意原生窗口间直接拖放。`--check-workspace` 需要可用桌面，会创建并关闭真实窗口。生成项目的 `--check` 只校验设计契约，适合无桌面的 CI。
