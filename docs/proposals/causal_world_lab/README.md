# Causal World Model Lab 立项包

状态：**v0.1 proposal · Go for contract-first spike · No-Go for production integration / content scale-up**

日期：2026-08-04

## 一句话定位

`Causal World Model Lab` 是一个独立、离线、确定性的世界编译实验室：把版本化
`WorldSpec + seed` 编译成可校验、可解释、可复现的 `WorldPackage`。它不运行
《行者江湖》，不拥有玩家运行时状态，也不让 LLM/agent 直接创造权威事实。

## 本轮裁决

1. **独立 repo：Go only for Gate 0 bootstrap。** Gate 0 通过前只允许最小 schema/fixture/validator；
   独立的理由是生命周期、依赖和失败隔离，不是“系统很大”。
2. **离线 genesis compiler：Go。** v0 只生成一个县的初始世界与历史 provenance。
3. **持续 Civilization runtime：No-Go。** Year/Month/Day/Action tick 不进入 v0。
4. **ITP：Go as read-only projection。** 首版是 Causal Chronicle Explorer，不是自由互动小说。
5. **SLG：No-Go as game，Go as diagnostic projection。** 只读面板可以验证宏观因果。
6. **Jianghu 集成：No-Go。** Gate 5 完成后仍须由 Gate 6 单独授权；lab 只提供中立 artifact，
   `Jianghu` 自己拥有 importer。
7. **LLM multi-agent：只用于 proposal/critic/renderer。** generator、validator、hash 和事实提交路径
   不依赖 LLM。
8. **Benchmark：递延。** 至少出现两个真实 projection 消费者与一个固定 corpus 后再立项。

## 为什么不是扩写现有 narrative lab

兄弟仓 `jianghu-narrative-lab` 已经形成事实锚定、claim/evidence、隔离 runner 和对抗评审方法，
这些模式值得复用；但它自己的裁决仍是 production No-Go，而且其 `WorldState`/时钟/账本不能成为
主游戏之外的第二真相源。

三仓边界因此定为：

- `jianghu-worldgen-lab`：离线生成 `WorldPackage` 与 causal provenance；
- `jianghu-narrative-lab`：只消费 package，产 storylet/projection proposal，不拥有世界事实；
- `Jianghu`：导入 package 后拥有唯一 runtime GameState、Reducer、Save、RNG 与玩家后果。

## 立项包目录

1. [`01_FEASIBILITY.md`](01_FEASIBILITY.md)：替代方案、成本、风险、Go/No-Go。
2. [`02_PRD.md`](02_PRD.md)：用户、需求、非目标、成功标准。
3. [`03_ARCHITECTURE_AND_OWNERSHIP.md`](03_ARCHITECTURE_AND_OWNERSHIP.md)：组件、真相层、三仓 ownership。
4. [`04_WORLD_PACKAGE_CONTRACT.md`](04_WORLD_PACKAGE_CONTRACT.md)：跨语言 artifact v0 草案。
5. [`05_EXP001_QINGHE.md`](05_EXP001_QINGHE.md)：第一个可证伪实验。
6. [`06_MULTI_AGENT_EXECUTION.md`](06_MULTI_AGENT_EXECUTION.md)：可由 3 worker + 1 integrator 推进的工作包。
7. [`07_ADVERSARIAL_REVIEW.md`](07_ADVERSARIAL_REVIEW.md)：预演失败、强制修正、当前裁决。

## 当前允许做的事

- 评审和修改本立项包；
- 建独立空 repo，完成 schema + 手工 fixture + validator 的 Gate 0/1 spike；
- 复用 narrative lab 的**方法**，不复制其第二套状态模型或批量内容；
- 用固定 artifact 做只读的 timeline / why-chain projection。

## 当前禁止做的事

- 在 `Jianghu` 主 repo 内实现 worldgen runtime；
- 生成整个明代式文明、全国经济或数百 NPC；
- 让 agent 写入 canonical package 而不经确定性规则与 validator；
- 用一篇顺滑的故事、一个 `World Score` 或 schema 全绿宣称世界“有生命力”；
- 在没有 importer decision 和真实玩家证据前接入主游戏存档。

## 完成定义

本 proposal 不是实现完成报告。只有 [`05_EXP001_QINGHE.md`](05_EXP001_QINGHE.md)
定义的 Gate 0–5 都有可复核 artifact，且独立评审没有未解决 P0，才允许讨论：

- 是否建立长期 worldgen repo；
- 是否扩大到江南区域；
- 是否让 narrative lab 成为正式 projection consumer；
- 是否编写 `Jianghu` importer preflight。
