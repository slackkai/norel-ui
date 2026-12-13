# Slice 6 · Markdown、画布与节点编辑器

如果应用只需要展示聊天或文档，用 `NorelMarkdown`。要自由摆放内容、控制缩放，用 `NorelCanvas`。需要端口、连线和撤销时，直接用 `NorelNodeEditor`。三者通过 `norel_ui` 公开导出，沿用当前主题。宿主应用负责数据请求、持久化和工作流执行。

## 从空白图开始

在 Norel 仓库根目录打开 PowerShell，指定一个新目录。

```powershell
cargo run -p norel -- init ../my-graph --layout graph --preset precision
cargo run --manifest-path ../my-graph/Cargo.toml
```

点击两次 **Add node**，从第一个节点的 **Out** 拖到第二个节点的 **In**。选中连线按 Delete 断开，按 Ctrl+Z 恢复。新增节点会寻找空位并移入视野。模板内的 [content.rs](../../tools/norel/templates/graph.rs.in) 展示了如何保留编辑器实体、订阅变更、插入节点和绑定工具栏。

生成的项目直接引用本地 Norel 仓库的 `norel-ui`（无需本地 `[patch.crates-io]` 补丁）。移动仓库或换开发机时同步修改该路径即可。常规单视图和多面板模板见[独立项目接入指南](10-slice5-workspace.md)。

## Markdown

短文本直接用 `NorelMarkdown::new("intro", "**Ready**")`。同一列表里每项都要有稳定且唯一的元素 ID。挂载期间，高亮器跟随文档复用，直到主题或局部样式改变。代码块与编辑器共用 128 KiB 单行扫描上限，超长行仍显示原文。长文档可以在有高度约束的父容器中使用 `.scrollable(true)`。外层已经滚动时，保持默认内联模式。

以下代码适合流式消息或会被局部更新的文档。初始化时创建状态并存入宿主视图，收到数据时更新它，渲染时复用同一个实体。

```rust
use norel_ui::{MarkdownState, NorelMarkdown};
use norel_ui::gpui_kit::{App, AppContext as _, Entity};

fn create(cx: &mut App) -> Entity<MarkdownState> {
    cx.new(|cx| MarkdownState::markdown("# Notes\n\n", cx))
}

fn append(doc: &Entity<MarkdownState>, chunk: &str, cx: &mut App) {
    doc.update(cx, |state, cx| state.push_str(chunk, cx));
}

fn preview(doc: &Entity<MarkdownState>) -> NorelMarkdown {
    NorelMarkdown::from_state(doc).scrollable(true)
}
```

- `set_text` 替换全文，`push_str` 追加增量。聊天中的助手消息已使用 Markdown，用户原文仍按纯文本显示。
- 链接默认不跳转，图片默认使用本地图标。通过 `on_link` 和 `image_source` 注入宿主允许的行为。原始 HTML 默认关闭。
- `on_task_toggle` 提供新的勾选状态和原始 Markdown 的 UTF-8 字节范围。用 `update_markdown_task(&mut source, event.marker_range(), event.checked())` 修改对应标记，再同步输入框与预览。若文档有并发编辑，宿主还应核对文档版本。
- `copy_code(false)` 隐藏代码复制按钮。完整的源码、分栏和预览切换见 [Markdown Lab](../../apps/norel-studio/src/pages/markdown_lab.rs)。

## 单独使用画布

`CanvasViewport` 存储缩放、偏移和视口尺寸。宿主持有它，`NorelCanvas` 接收当帧快照。下面的视图可直接放进有明确宽高的容器。

```rust
use norel_ui::{CanvasInput, CanvasPoint, CanvasViewport, NorelCanvas};
use norel_ui::gpui_kit::{Context, IntoElement, Render, Window};

#[derive(Default)]
struct Diagram {
    viewport: CanvasViewport,
}

impl Render for Diagram {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        NorelCanvas::new("surface", &self.viewport)
            .grid(24.0)
            .place(CanvasPoint::new(100., 80.), "Origin")
            .on_input(cx.listener(|host, event: &CanvasInput, _, cx| {
                if host.viewport.handle(*event) {
                    cx.notify();
                }
            }))
    }
}
```

`place` 把世界坐标映射到画布内的逻辑像素。它只定位锚点，内容尺寸由宿主控制。希望卡片和字体随画布缩放时，乘以 `viewport.scale()`。通过 `child` 放入的固定工具栏会在自身范围内拦截背景拖动和缩放。只负责绘制的背景或装饰层用 `decoration`。对于 `place` 里的交互控件，用 `.occlude()` 隔开画布事件。

拖出画布后在窗口内松手会提交拖动。窗口失活、丢失按键状态或按下 Esc 会取消正在进行的节点操作。再次按 Esc 可清除选区。没有手势和选区时，外层弹窗能收到 Esc。网格按可视区域逐级降低密度，每个画布最多绘制 8192 个点，吸附间距不受影响。

| 方法 | 用途 |
| --- | --- |
| `to_world` / `to_screen` | 在世界坐标和画布局部坐标之间转换 |
| `handle` | 处理尺寸变化、拖动平移和指针位置缩放 |
| `intersects` | 跳过视野外的内容 |
| `fit` | 按给定留白居中显示内容，缩放范围为 12.5% 至 400% |
| `reveal` | 保持缩放，只平移到目标矩形可见的位置 |
| `grid(0.)` | 隐藏网格 |

## 使用节点编辑器

图数据可以在创建窗口前独立构建和校验。宿主用节点 ID 关联自己的业务模型。输入端口只能连接一个输出，输出端口可以分支。端口名称在同一节点的同一方向内唯一。

```rust
use norel_ui::{CanvasPoint, GraphDocument, GraphEdit, GraphError, GraphLink,
               GraphNode, NorelNodeEditor};
use norel_ui::gpui_kit::{App, AppContext as _, Entity};

fn create_editor(cx: &mut App) -> Result<Entity<NorelNodeEditor>, GraphError> {
    let mut graph = GraphDocument::new();
    graph.apply(GraphEdit::Insert(
        GraphNode::new(1, "Source", CanvasPoint::ZERO).output("Out"),
    ))?;
    graph.apply(GraphEdit::Insert(
        GraphNode::new(2, "Preview", CanvasPoint::new(320., 0.)).input("In"),
    ))?;
    graph.apply(GraphEdit::Connect(GraphLink::new(1, "Out", 2, "In")))?;
    Ok(cx.new(|cx| NorelNodeEditor::new(graph, cx).snap_to_grid(16.0)))
}
```

- 用 `insert_near_center` 添加由用户创建的节点，已有坐标的节点用 `edit(GraphEdit::Insert(...), cx)`。一次拖动生成一条撤销记录，删除节点时会一并记住相关连线。编辑历史最多保留 128 步。
- `node_body(height, render)` 可在端口下方插入自定义内容。回调接收节点、缩放比例、窗口和应用上下文。缩放低于 40% 时省略自定义内容。`read_only(true)` 保留导航和选择并禁用修改。
- 订阅 `GraphEvent` 并保留返回的 `Subscription`。在 `Changed` 事件后读取 `editor.read(cx).document().to_json()?`，由宿主决定存储位置。`Selected`、`Activate`、`Rejected` 和 `ViewportChanged` 分别用于同步选择、打开详情、提示错误和更新缩放显示。
- JSON 保存节点、世界坐标、端口和连线。视口、选区、撤销历史及业务数据由宿主另行管理。使用 `GraphDocument::from_json` 校验后，再通过 `set_document` 替换。此操作清空历史，不触发 `Changed`。
- 默认按有向无环图校验。如需反馈回路，先用 `GraphDocument::new().allowing_cycles()` 创建文档，再用它的 `load_json` 导入。校验失败会保留当前图。

| 操作 | 键鼠 |
| --- | --- |
| 平移、缩放、适配 | 拖动空白区、滚轮、F 或 0 |
| 连接、断开 | 在输入和输出端口之间拖动，选中连线后按 Delete |
| 轮换选择、激活 | 左右方括号键、Enter 或双击 |
| 移动节点 | 拖动或方向键，Shift 加方向键放大步长 |
| 取消、撤销、重做 | Esc、Ctrl/Cmd+Z、Ctrl/Cmd+Shift+Z |

## 验证入口

```powershell
cargo run -p norel-studio -- --page markdown
cargo run -p norel-studio -- --page graph
cargo run -p norel-studio -- --check-renderers
cargo run -p norel-studio --no-default-features --features backend-gpui-pre -- --check-renderers
```

`--check-renderers` 需要可用桌面，在获得焦点的 GPUI 窗口里派发滚轮、鼠标和键盘事件，验证连线、跨越画布边界的拖动、撤销、富文本增量解析和全文替换。模板的 `--check` 只校验设计契约。
