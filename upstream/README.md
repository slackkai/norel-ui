# `upstream/` — 协议合规上游项目改造与适配区

当某项能力决定**深度改造或本地追踪**优秀开源上游项目（而非仅通过 crates.io 常规版本依赖）时，统一收纳于此目录，与自研代码清晰隔离。

入驻前提：
1. 已在 [docs/UPSTREAM_EVAL.md](../docs/UPSTREAM_EVAL.md) 完成许可证（兼容 `MIT OR Apache-2.0`，严禁 AGPL/传染性 GPL）与跨平台评估；
2. 记录清晰的上游源仓库地址、基线 commit 与本地改造说明，方便未来跟随上游升级。
