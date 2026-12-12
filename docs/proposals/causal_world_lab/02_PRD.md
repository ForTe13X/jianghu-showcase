# PRD — Causal World Model Lab v0

状态：proposal

## 1. Product definition

### 名称

工作名：`Causal World Model Lab`

未来 repo 候选名：`jianghu-worldgen-lab`

### 产品类型

面向设计与工程研究的离线 compiler + validation toolkit，不是游戏、在线服务或通用 narrative framework。

### 核心问题

现有世界内容可以写得丰富，却很难机械回答：

- 一个聚落为什么位于这里；
- 一个制度为何出现、谁受益、谁承担代价；
- 一个人为何拥有当前职业、关系和冲突；
- 改变一个上游条件后，哪些后果应该变化、哪些不应变化；
- 一段叙事究竟来自世界事实，还是 renderer 临时补写。

产品要把这些问题变成可查询、可测试、可审计的结构化 artifact。

## 2. 用户与工作

### Primary user：世界设计者/开发者

需要：

- 从小型 `WorldSpec` 生成候选世界；
- 查看因果链和孤立/矛盾内容；
- 对一个制度或资源条件做反事实实验；
- 与 hand-authored baseline 比较；
- 导出稳定 artifact 给外部消费者。

### Secondary user：独立 reviewer

需要：

- 不信任生成器自报指标；
- 从固定 fixture、manifest、hash 和原始日志重算结论；
- 区分 hard validity、diagnostic score 与 human judgment。

### Future consumer：narrative lab / Jianghu

- narrative lab 读取事实和 evidence，生成只读 projection proposal；
- `Jianghu` 通过自己拥有的 importer 把已批准 package 转成 canonical runtime state。

这两个消费者都不是 v0 的完成前提，也不能反向拥有 generator internals。

## 3. V0 目标

### G-01 Contract-first

定义一个跨语言、版本化、typed、引用闭合的 `WorldPackage v0`。

### G-02 Deterministic genesis

相同 `WorldSpec + seed + ruleset_version + generator_version` 产生 byte-identical canonical payload。

### G-03 Causal traceability

除显式 authored anchors 外，每个生成事实都能回指来源事实和 derivation rule。

### G-04 Counterfactual sensitivity

预登记 intervention 能改变预期后代，同时保持 must-not-change 集合稳定。

### G-05 Projection fidelity

ITP/chronicle 每条事实性 claim 都带 evidence refs；renderer 无权创造新事实。

### G-06 Honest comparison

同一个 projector 同时读取 hand-authored 与 generated package，支持盲评。

## 4. V0 非目标

- 不做全国、千年文明或实时开放世界；
- 不做 Year/Month/Day/Action 多尺度 runtime；
- 不模拟每个 NPC 的逐日行为；
- 不做自由互动小说、完整 SLG 或 Godot UI；
- 不接 `Jianghu` save/reducer；
- 不允许 LLM 输出成为 canonical fact；
- 不训练模型，不建立向量数据库或在线 agent server；
- 不用单一 `World Score` 决定 Go/No-Go；
- 不声明历史复原或学术真实性；
- 不为假设性 strategy/RPG/benchmark 消费者冻结公共 API。

## 5. 输入

`WorldSpec v0` 至少包含：

```json
{
  "schema_version": 0,
  "spec_id": "world_spec.qinghe.exp001",
  "seed": 18273,
  "ruleset_version": "qinghe_rules_v0",
  "scope": {
    "region_count": 1,
    "settlement_cap": 5,
    "person_cap": 12,
    "history_event_cap": 20
  },
  "authored_anchors": [],
  "intervention_id": null
}
```

计数是预算上限，不是必须填满的 KPI。输入使用合法 JSON；所有数值为整数。

## 6. 输出

一次 compile 输出一个 artifact directory：

```text
run/<run_id>/
├── world_package.json
├── validation_report.json
├── generation_receipt.json
├── causal_graph.json
└── projections/
    ├── chronicle.json
    └── chronicle.md
```

其中 `world_package.json` 是唯一可供消费者读取的领域 artifact；Markdown、评分和 report 都不是事实源。

## 7. 功能需求

| ID | 需求 | V0 验收 |
|---|---|---|
| FR-001 | 编译 WorldSpec | CLI 成功生成完整 artifact directory |
| FR-002 | 校验 schema 与引用 | 非法类型、未知字段、悬空引用均非零退出 |
| FR-003 | 记录 provenance | 每个 generated/derived claim 有 source refs + rule id |
| FR-004 | 查询 why-chain | 给定 entity/claim，返回到 authored anchor 的有向路径 |
| FR-005 | 运行 intervention | 从同一 base spec 产生独立 branch，不覆写 baseline |
| FR-006 | 比较 branch | 输出 changed / unchanged / added / removed 与因果解释 |
| FR-007 | 生成 chronicle projection | 只从 query model 读取，所有事实性句子带 claim refs |
| FR-008 | 生成 receipt | 记录版本、输入 hash、输出 hash、RNG derivation 与命令 |
| FR-009 | 校验 projection fidelity | 删除/伪造 claim ref 必须失败 |
| FR-010 | 支持 hand-authored baseline | 同一 schema、validator、query 与 projector 运行 |

## 8. 非功能需求

| ID | 需求 | V0 标准 |
|---|---|---|
| NFR-001 | 确定性 | 同参连续 3 次 canonical payload 与 hash 相同 |
| NFR-002 | Fail-loud | 未知字段/版本/引用返回非零，不静默忽略 |
| NFR-003 | 可移植 | core 不依赖 Godot、数据库、网络或 LLM |
| NFR-004 | 整数纪律 | canonical payload 无 float、NaN、Infinity |
| NFR-005 | 可审计 | 每项 PASS 指向 fixture、命令、artifact、oracle、reviewer |
| NFR-006 | 性能预算 | EXP001 单次 compile 初始预算 30 秒、artifact 5 MiB；Gate 1 后重估 |
| NFR-007 | 变更可见 | schema/ruleset 变更必须 bump version 或证明 byte-compatible |
| NFR-008 | 最小权限 | optional agent 只能产 proposal/evaluation/text，不写 canonical package |

## 9. 核心用户流程

### Flow A：生成与检查

```text
validate spec → compile → validate package → inspect why-chain → render chronicle
```

### Flow B：反事实

```text
select baseline → apply registered intervention → compile branch
→ compare hashes/claims/entities → inspect expected and unexpected changes
```

### Flow C：盲评

```text
hand-authored package + generated package
→ same projector → strip labels → reviewer rubric → retain raw responses
```

## 10. 成功标准

V0 只在以下条件全部成立时完成：

1. WorldPackage hard validator 零违规；
2. 同参三跑 byte-identical；
3. authored baseline 与 generated candidate 都能通过同一 contract；
4. 四个预登记 intervention 的 must-change / must-not-change 全部满足；
5. chronicle 零 unsupported factual claim；
6. 至少三名非作者 reviewer 完成盲评并留下原始记录；
7. reviewer 不读设计文档，也能从 artifact/projection 回答至少三条 why-chain；
8. 独立 adversarial review 没有未解决 P0；
9. 没有任何代码读取或写入 `Jianghu` production save；
10. 形成明确的 continue / pivot / stop 决策，不以“未来可能复用”替代证据。

