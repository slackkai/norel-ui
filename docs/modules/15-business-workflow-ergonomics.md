# 15 — 业务页面开发体验、上游列表互操作与通用设置架构

本阶段围绕真实业务 CRUD 与主从详情页面（「搜索列表 → 选择记录 → 表单校验 / 草稿 / 撤销 → 并发安全异步保存 → 未保存切换提醒」）系统性补齐 `norel-ui` 的通用业务基础设施，并消除 `NorelListRow` 接入上游 `ListDelegate` 时的 trait 缺口。

## 1. 上游 GPUI Kit Trait 无缝互操作

- **`NorelListRow`**（[`data_primitives_list_row.rs`](../../foundation/norel-ui/src/data_primitives_list_row.rs)）：完整实现上游 `gpui_kit::component::Selectable`（含 `selected` / `is_selected` / 8 语言令牌驱动 `secondary_selected` 键盘聚焦高亮）与 `Disableable`，可直接作为 `ListDelegate::Item = NorelListRow` 嵌入上游虚拟滚动 `List` / `ListState`，彻底消除 `E0277`。
- **`NorelButton`**（[`button.rs`](../../foundation/norel-ui/src/button.rs)）：实现 `Selectable` 与 `Disableable`，可直接接入上游需要这两个 trait 的触发器与容器。
- **`NorelField`**（[`form_controls.rs`](../../foundation/norel-ui/src/form_controls.rs)）：在保留原有 `.optional_error(Option<SharedString>)` 向后兼容的基础上，新增 `.error_opt(Option<impl Into<SharedString>>)`，可直接绑定 `draft.field_error("email")` 无需 `.map(Into::into)`。

## 2. 通用业务工作流套件（`foundation/norel-ui/src/business/`）

| 模块 | 核心 API | 解决的业务痛点 |
| --- | --- | --- |
| [`validation.rs`](../../foundation/norel-ui/src/business/validation.rs) | `FieldErrors`, `FormValidate`, `require_non_empty`, `require_min_chars`, `require_max_chars`, `require_range`, `require_email`, `require_http_url` | 有序字段错误表与可组合纯 Rust 校验原语，自动生成单行摘要（`summary()`）供底栏与 Toast 使用。 |
| [`draft.rs`](../../foundation/norel-ui/src/business/draft.rs) | `DraftController<T>`, `SaveTicket`, `SaveState`, `DraftSaveBlocked`, `SaveOutcome` | 通用脏态追踪、有界撤销/重做（默认 64 步）、可撤销 Revert、保存前校验门控；**保存期间继续编辑**时自动推进 `saved` 基线同时保留新草稿并维持脏态（`CommittedWithPendingEdits`）；旧请求乱序/过期回调自动丢弃（`IgnoredStale`）；失败时无损保留草稿支持一键重试。 |
| [`navigation_guard.rs`](../../foundation/norel-ui/src/business/navigation_guard.rs) | `SelectionGuard<K>`, `SwitchDecision<K>`, `UnsavedDialogOptions`, `open_unsaved_changes_dialog` | 切换记录前拦截脏草稿，一行调用弹出 8 语言 `NorelDialog`；Cancel / Discard / Save 与 Esc/X/遮罩关闭均只结算一次，且仅在 `SaveOutcome::CommittedClean` 时放行切换。 |
| [`filtered_list.rs`](../../foundation/norel-ui/src/business/filtered_list.rs) | `FilteredListModel<K, T>`, `FilteredListDelegate<K, T>`, `sync_filtered_list`, `set_filtered_list_active`, `restore_filtered_list_selection`, `subscribe_filtered_list` | 用稳定业务键承接上游可搜索虚拟列表；筛选与刷新保留 query，游标与已提交记录分离，隐藏/删除 active key 不会误选首行。 |
| [`master_detail.rs`](../../foundation/norel-ui/src/business/master_detail.rs) & [`dirty_bar.rs`](../../foundation/norel-ui/src/business/dirty_bar.rs) | `NorelMasterDetail`, `NorelDirtyBar` | 8 语言响应式主从分栏（`< 680px` 自动单栏 + 返回按钮、未选中自动展示 `NorelEmptyState`）与 `NorelExpand` 脏态底栏（原生支持 `cx.listener`、`Undo` / `Revert` / `Save` / `Saving...` / `Retry Save`）。 |
| [`settings_schema.rs`](../../foundation/norel-ui/src/business/settings_schema.rs) | `SettingsSchema`, `CustomSettingsCategory`, `CustomSettingDescriptor`, `DynamicSettingsModel` | 宿主可定义任意分类与任意数量的 `Toggle` / `Choice` / `Slider` / `Text` 设置项（突破原 12 项静态目录限制），内置双语搜索、撤销重做与 `DraftController` 并发安全异步保存。 |

## 3. `SettingsPattern` 并发保存冲突修复

- [`settings_data.rs`](../../foundation/norel-ui/src/patterns/settings_data.rs) 与 [`settings.rs`](../../foundation/norel-ui/src/patterns/settings.rs) 新增 `begin_commit` / `confirm_commit` / `fail_commit` / `commit_snapshot`：外部异步保存确认时只推进已落盘快照为基线，绝不覆盖保存期间用户新输入的修改，并丢弃过期保存票据（100% 兼容原有 `on_apply` / `on_apply_request`）。

## 4. 完整独立业务示例与编译/单测验收

- **联系人 CRUD 示例**（[`foundation/norel-ui/examples/contacts_crud.rs`](../../foundation/norel-ui/examples/contacts_crud.rs)）：基于 `FormState<T>` + `RecordCoordinator<K, T>` + `FilteredListModel`/`FilteredListDelegate` 构建，包含搜索、排序、新建、复制、删除、同步/异步邮箱唯一性校验、撤销/重做、模拟保存失败重试、未保存切换与关闭窗口保护、以及本地 JSON 持久化；运行：`cargo run -p norel-ui --example contacts_crud`。
- **设备监控与实时遥测示例**（[`foundation/norel-ui/examples/device_monitor.rs`](../../foundation/norel-ui/examples/device_monitor.rs)）：使用可控模拟遥测源验证 `ResourceState<T>`、`PagedResourceState<T>`、`FormState<T>`（含条件 `Optional<f32>` 与跨字段校验）、`NorelChartCard` + `AreaChart` 及保存与轮询一致性；运行：`cargo run -p norel-ui --example device_monitor`。
- **专业工作台示例**（[`foundation/norel-ui/examples/pro_workbench.rs`](../../foundation/norel-ui/examples/pro_workbench.rs)）：组合 `NorelNavRail`、`NorelWorkspace` + `NorelDockFrame`、多标签 `NorelCodeEditor`、属性检查器 `FormState`、`CommandHub` 快捷键与冲突诊断、实时 8 预设 + `en`/`zh-CN` 设置页、工作区持久化与统一关闭保护；运行：`cargo run -p norel-ui --example pro_workbench`。
- **测试边界**：纯 Rust 单元测试与 `tests/boundary_regressions.rs` 覆盖过滤稳定键、刷新重排、隐藏/删除 active key、连续快速切换、异步乱序与防抖、保存中继续编辑、失败后重试、关闭窗口期间存在异步任务、重复关闭弹窗等核心边界。它们不替代真实窗口中的键盘、鼠标和焦点回归；双后端编译也只证明编译兼容，不等同 GUI 验收。
- **Slice 8 台账明确区分**：保留 `100% DPI / 60–120 Hz` 正式模板 [slice8-matrix.csv](assets/slice8-matrix.csv)，并新增真实 Windows 11 实测台账 [slice8-win11-diagnostics.csv](assets/slice8-win11-diagnostics.csv)。
