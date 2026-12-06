# 阶段验收报告与接口契约目录

本目录归档 Norel UI 演进过程中各阶段的**接口冻结契约**与**真机验收报告**（含双后端性能、压测、防穿透与合规审计记录）。

## 阶段验收报告

- [01-foundation-showcase.md](01-foundation-showcase.md) — Step 1B 历史归档：早期共享底座与双后端实验基线
- [02-phase1-norel-studio.md](02-phase1-norel-studio.md) — Phase 1：精简 3-Crate 架构（`norel-design` + `norel-ui` + `norel-studio`）、`Precision` / `Tonal` 双预设与 `MiniWorkbench`
- [03-phase2-motion-feedback.md](03-phase2-motion-feedback.md) — Phase 2：差异化交互原语（`NorelFeedbackLayer` / `NorelSwitch` / `NorelExpand` / 弹簧导航）与零空闲 CPU 压测
- [04-phase3-patterns.md](04-phase3-patterns.md) — Phase 3：五大生产级应用 Patterns、`720×520` 窄屏响应式与双后端基准实证

## 接口冻结契约

- [phase1-contracts.md](phase1-contracts.md) — Phase 1 公开 API 与 6 通道主题投影契约
- [phase2-contracts.md](phase2-contracts.md) — Phase 2 差异化交互原语与动效不变量契约
- [phase3-contracts.md](phase3-contracts.md) — Phase 3 应用级 Patterns 与窄屏响应式断点契约

## 新增独立模块设计模板

每启动一款独立领域模块（例如 `norel-term`、`norel-git`、`norel-reader`）前，在此目录新建对应文档，统一包含：
1. 上游调研结论（直接复用 / 改造 / 自研超越）；
2. 核心架构、跨平台边界（PAL）与公共契约对接方式；
3. 硬骨头攻关清单与真机验收标准（含内存 / 冷启动 / 截图记录）。
