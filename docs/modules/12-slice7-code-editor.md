# 通用代码编辑器

`NorelCodeEditor` 是可以直接放进面板的 GPUI 视图。应用持有每份文档的实体，决定何时读文件、如何保存、是否关掉有修改的标签页。组件本身不访问磁盘，不运行代码，也不依赖 `demo-data`。

![Precision 深色主题的编辑器布局](../assets/editor-precision.png)

上图是按 Precision 深色预设、示例文件和实际词法高亮结果绘制的布局示意，代码缩放为 120%。原生窗口的字形、抗锯齿与控件间距会随平台变化。

## 最小接入

在已有 Norel 窗口的构造函数里创建编辑器。保留返回的 `Entity`，在 `render` 中挂载它的克隆。

```rust
use norel_ui::{CodeLanguage, NorelCodeEditor};
use norel_ui::gpui_kit::{App, AppContext as _, Entity, Window};

fn open_source(
    path: &str,
    source: String,
    window: &mut Window,
    cx: &mut App,
) -> Entity<NorelCodeEditor> {
    let language = CodeLanguage::detect(path);
    cx.new(|cx| NorelCodeEditor::new(source, language, window, cx))
}
```

父容器需要有确定的高度。放在竖向布局时，可以用 `div().flex_1().min_h(px(0.)).w_full().child(self.editor.clone())`。在小型嵌入区域，可在创建时加 `.status_bar(false)`。每个标签页保留独立实体，切换时保留各自的撤销栈、光标和滚动位置。

## 工具栏与状态栏

在带标签页的面板中，宿主可用 `.framed(false)` 关闭编辑器外框，并用 `.status_label("In memory")` 标明文档来源。工具栏可单独挂载在同一窗口中。每份文档只需要构造一次，切换标签页时复用已有视图。

```rust
let editor = cx.new(|cx| {
    NorelCodeEditor::new(source, language, window, cx)
        .framed(false)
        .status_label("In memory")
});
let tools = NorelCodeEditor::toolbar(&editor, cx);
```

工具栏保留撤销、重做、查找和保存。更多菜单提供替换、行操作、换行、行号、折叠和缩放。工具栏遵守宿主设置的只读状态。状态栏显示行列、选区字符数、修改标记、缩进、编码、缩放和语言。标签页可在收到变更通知后读取 `modified()`，避免每次渲染时比较全文。

## 文档和保存

- `CodeEditorEvent::Changed` 通知宿主有已提交的编辑。用 `snapshot(cx)` 获取可共享的 Rope 快照，只在需要字符串时调用 `text(cx)`。另有 `Focus`、`Blur` 事件。
- 保存快捷键与 `request_save(cx)` 发出 `CodeEditorEvent::SaveRequested(snapshot)`。宿主应保留订阅，保存成功后在原文档上调用 `mark_saved(snapshot, cx)`。如果保存期间用户继续编辑，新内容仍显示为已修改。失败时保留原基线。同一文档有并行保存时，宿主应丢弃过期回执。
- `is_dirty(cx)` 按内容比较，撤销回已保存文本时会恢复干净状态。`load(source, language, window, cx)` 会清空历史、选区和查找状态，并重设保存基线。调用前应由宿主处理未保存修改。仅切换语言时使用 `set_language`。
- `go_to(line, column, window, cx)` 用从零开始的行号和 Unicode 字符列。状态栏从 1 开始显示。`select` 和 `selection` 使用 UTF-8 字节范围，尾端不包含在选区内。
- `set_line_numbers`、`set_soft_wrap`、`set_read_only` 和 `set_tab_size` 可运行时调整。缩进默认使用空格，JS、TS、JSON 为 2 格，其余为 4 格。`norel_ui::editor::TabSize` 可配置硬制表符和 1 到 16 的宽度。

## 编辑操作

| 操作 | Windows / Linux | 宿主入口 |
| --- | --- | --- |
| 查找、替换 | Ctrl+F、Ctrl+H | `find(false, cx)`、`find(true, cx)` |
| 上一处、下一处 | 查找框内 Shift+Enter、Enter，面板打开时也可按 Shift+F3、F3 | 原生匹配器 |
| 切换查找框与替换框 | Tab、Shift+Tab | 替换模式 |
| 替换当前项、全部替换 | 替换框内 Enter、Ctrl+Enter | 原生替换操作 |
| 关闭查找并返回正文 | Esc | `close_find(window, cx)` |
| 折叠、展开当前块 | Ctrl+Shift+[、Ctrl+Shift+] | `fold_at_cursor(true, cx)`、`fold_at_cursor(false, cx)` |
| 全部折叠、全部展开 | 更多菜单 | `fold_all(cx)`、`unfold_all(cx)` |
| 撤销、重做 | Ctrl+Z、Ctrl+Y 或 Ctrl+Shift+Z | `undo`、`redo` |
| 增减缩进 | Tab、Shift+Tab | 原生输入控件 |
| 行注释 | Ctrl+/ | `LineCommand::ToggleComment` |
| 在下方复制行 | Ctrl+D | `LineCommand::Duplicate` |
| 删除行 | Ctrl+Shift+K | `LineCommand::Delete` |
| 上下移动行 | Alt+↑、Alt+↓ | `LineCommand::MoveUp`、`MoveDown` |
| 请求保存 | Ctrl+S | `request_save` |
| 切换自动换行 | Alt+Z | `set_soft_wrap` |
| 放大、缩小 | Ctrl+=、Ctrl+- 或 Ctrl+滚轮（含触控板纵向滚动） | `set_zoom_percent` |
| 还原缩放 | Ctrl+0 | `set_zoom_percent(100, cx)` |

调用 `edit_lines(command, window, cx)` 操作主选区触及的整行。选区末端恰好位于下一行行首时，下一行保持原样。无选区时只处理当前行。每个行命令产生一次替换，可一次撤销。原生控件负责鼠标选择、剪贴板、滚动、括号配对、回车缩进和输入法组合。只读时可以选中、复制和查找。宿主仍可通过 `load` 载入内容。

代码区可在 75% 到 200% 之间独立缩放。关闭自动换行时，缩放会尽量保留视口顶行。鼠标滚轮逐格滚动时有短缓动，反向滚动、点击或按键可打断。触控板像素滚动、横向滚动和滚动条拖动使用原生行为。开启减少动态效果时，滚轮也使用原生行为。

## 光标与选区

原生光标立即定位。光标移动后，编辑器直接读取这一帧的光标坐标，在落点短暂加宽并淡出强调色。减少动态效果、输入法组合、窗口失焦和非空选区都会停用这一层。宿主的全局闪烁策略保持不变。

选中不超过 128 字节的单个标识符，会框出可见区域和附近几行内大小写一致的同名项。匹配按完整单词边界进行，中文、下划线和美元符号均可参与匹配。这里比较的是文本，无法判断两个名称是否引用同一个变量。装饰层独立于宿主标注，每次最多标记 256 处。查找期间以搜索结果为准。状态栏显示主选区的字符数和跨越的行数。

## 查找面板

调用 `find(replace, cx)` 或使用快捷键。面板优先采用不超过 256 字节的单行选区，否则沿用该文档上一次的查询。支持字面量搜索、匹配计数和大小写切换，忽略大小写适用于 ASCII 字母。只读文档保留查找与导航功能，隐藏替换入口。在 256 KiB 及以上的文档中，连续输入查询时等待 80 ms 再运行匹配。关闭面板或加载新文档会取消等待。

通过 `find_open(cx)` 查询面板状态。底层 `state().read(cx).search_session()` 提供实际查询、匹配范围和当前下标，其中 `open` 仅代表底层内置面板。宿主可以使用 `matcher.current()` 和 `matcher.len()` 获取当前结果和总数。

## 代码折叠

行命令以当前主选区为准，每次操作对应一个撤销步骤。撤销恢复操作前的选区，重做恢复操作后的选区。`go_to` 会聚焦编辑器，行和列从 0 开始，列按 Unicode 标量计数，越界列停在整个换行符之前。

行号栏的箭头控制单块折叠，点击带隐藏行数的省略标记可展开。折叠时保留块首和闭合括号所在行。光标落入被折叠区域时，会归到可见的块首行。查找、`go_to` 和 `select` 会先展开挡住目标的层级。折叠仅改变视图，可用于只读文件，不产生文档修改或撤销记录。

- 宿主可用 `set_folded(row, folded, cx)` 操作指定块首，`row` 从零开始。通过 `state().read(cx).fold_candidates()` 和 `display_map().folded_ranges()` 读取候选块与已折叠范围。
- 候选来自高亮器缓存的行结构，支持跨行花括号、方括号、圆括号、块注释与 Python 缩进块。词法扫描已识别的字符串和注释内的分隔符不会参与配对。同一行有多个候选时优先显示外层。
- 折叠依赖词法和缩进信息。未配对的括号、复杂模板表达式以及尚未识别的语言语法可能缺少或产生不准确的候选。纯文本默认没有候选。

## 高亮范围

支持 Rust、JavaScript、TypeScript、Python、JSON、C 和 C++。未知文件名回退为纯文本。JSON 和纯文本不提供行注释。编辑器与 Markdown 围栏共享词法规则，颜色由当前明暗主题提供。编辑时缓存每行的局部范围和行尾状态，重算从变更行开始，直至跨行状态稳定。

JS 和 TS 的正则按表达式起始位置识别，复杂的除法歧义仍可能着色不准。Rust 支持 `cr` 原始字符串，C++ 支持带分隔符的原始字符串。词法高亮不会进行类型推断或语法诊断，模板字符串整体着色，JSX 与 TSX 按对应的脚本语言处理。原生编辑器跳过超过 10,000 字节的行的高亮绘制。内置扫描器对超过 128 KiB 的单行跳过扫描并重置跨行状态。需要替换高亮器或接入诊断时，可通过 `state()` 获取底层 `EditorState`。通过底层接口直接写入时，宿主自行负责同步只读状态和保存基线。

## 验证入口

```sh
cargo run -p norel-studio -- --page editor
cargo test -p norel-ui --lib editor::
cargo run -p norel-studio -- --check-renderers
```

Studio 示例提供四份独立的内存文档。编辑区聚焦时可用 `Ctrl+PageUp` 和 `Ctrl+PageDown` 切换。面板较窄时，标签页自动收进文件菜单。`Save` 只确认内存快照。桌面交互检查涵盖注释、撤销重做、保存通知、查找替换快捷键、只读保护、模拟输入法组合提交、滚轮缩放、还原缩放、自动换行及嵌套折叠中的查找与跳转。真实输入法候选窗与平台剪贴板仍需在相应桌面环境验证。
