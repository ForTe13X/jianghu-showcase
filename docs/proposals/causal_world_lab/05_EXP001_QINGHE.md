# EXP001 — Qinghe Causal Skeleton

状态：NOT_RUN

## 1. 实验问题

> 一个受限、确定性的县级生成器，能否在不依赖自由文本补全的前提下，生成比散落 lore 更可追溯、
> 对上游干预有合理局部反应、并能被同一 projector 与手工 baseline 公平比较的世界 artifact？

EXP001 不回答“完整文明模拟是否可行”，也不回答“Jianghu 接入后是否好玩”。

## 2. 预注册假设

| ID | 假设 | 反证 |
|---|---|---|
| H1 | compile 是确定性的 | 同输入三跑 payload bytes/hash 任一不同 |
| H2 | 生成事实有真实 provenance | 存在 generated/derived claim 无法回到 source/assumption |
| H3 | 因果不是装饰 | 预登记 intervention 不改变 must-change，或改变 must-not-change |
| H4 | narrative 是忠实 projection | 存在事实句无 claim ref，或 player view 泄露隐藏 truth |
| H5 | 生成结果具有人可理解的冲突 | 非作者 reviewer 无法复述原因/负担/不确定性，或只评价文风 |
| H6 | 架构没有制造第二真相源 | runner 需要读写 Jianghu save/runtime 才能完成实验 |

任一 H1/H2/H3/H4/H6 失败即 hard No-Go；H5 失败触发 pivot，不允许用更多内容掩盖。

## 3. Gate 0 前置物

独立 repo 只创建以下最小结构：

```text
jianghu-worldgen-lab/
├── README.md
├── pyproject.toml
├── docs/
│   ├── CHARTER.md
│   └── CONTRACT.md
├── schemas/
│   ├── world_spec_v0.schema.json
│   └── world_package_v0.schema.json
├── src/worldgen/
├── fixtures/
│   ├── specs/
│   ├── hand_authored/
│   └── invalid/
├── experiments/exp001/
├── tests/
└── artifacts/              # gitignore；只选定 receipt/report 入库
```

禁止预建 economy/history/npc/agent 等十几个空模块。目录在第一个真实任务需要时再出现。

Gate 0 交付：

- closed `WorldSpec v0` schema；
- closed `WorldPackage v0` skeleton schema；
- 一个极小 hand-authored package（1 region、1 settlement、1 institution、2 claims）；
- `validate` CLI；
- positive + invalid mutation tests；
- canonical serialization/hash golden vector。

## 4. 固定输入

Baseline spec：`world_spec.qinghe.exp001`，seed `18273`。

Authored anchors 只允许：

- 一县、河网平原与一条跨区盐运通道；
- runtime epoch 与有限历史窗口；
- 资源/制度规则允许使用的闭集；
- 每条 anchor 的 source record 或明确 `design_assumption`；
- 禁推边界，例如“不据此生成真实朝代人物或声称复原明代制度”。

任何新 anchor 都必须 bump spec/source manifest，不能在 generator code 中藏常量。

## 5. 输出预算

| 类型 | 预算 |
|---|---:|
| region | 恰好 1 |
| settlements | 3–5 |
| institutions | 3–5 |
| factions | 2–4 |
| named persons | 8–12 |
| resources | 4–8 |
| historical events | 12–20 |
| mysteries | 2–3 |

除 region 外全部是区间/上限，不要求填满。少而闭合优于多而空洞。

## 6. 两个 baseline

### B0：Hand-authored package

人手按同一 schema 写一个最小 Qinghe。它不是“正确答案”，作用是：

- 验证 contract 是否只适合 generator 自己；
- 隔离 projector 质量与 generator 质量；
- 给 human review 提供无标签对照。

### B1：Generated package

generator 只能读取同一份 WorldSpec/source manifest，通过规则产生 facts。不得读取 B0 的实体或文案。

两者进入完全相同的 validator、query、projector 和 review packaging。

## 7. 运行矩阵

### 7.1 Determinism

对 B1 使用完全相同输入独立运行 3 次：

```text
compile A → payload hash H
compile B → payload hash H
compile C → payload hash H
```

必须比较 canonical bytes，而不是只比较对象语义或缓存 key。清空输出目录和进程内 cache 后再运行。

### 7.2 Seed diversity（诊断，不是 Go gate）

除 seed 18273 外再运行 3 个预登记 seed。报告：

- entity/claim/event 数；
- 规则命中分布；
- 重复结构/同义文案；
- why-chain 长度分布；
- 是否存在同模板只换名字。

不同 seed 不要求“越不同越好”；变化必须仍在同一 ruleset 语义内。

### 7.3 Counterfactual interventions

所有 branch 从相同 base spec/hash 创建，拥有独立 `branch_id`。不得原地修改 baseline。

| ID | Intervention | must-change | must-not-change |
|---|---|---|---|
| I1 | historical year -8 河运通达度 8000→2000 | 河运依赖 settlement 的 market access；至少一条 trade/dependency relation；相关 institution pressure | calendar、terrain identity、year -8 之前的 historical facts |
| I2 | 盐引制度从未建立 | 盐引所与直接 control relation 不存在；盐商受益/黑市张力链发生变化 | 河流地理、非盐资源、无因果路径的 person 身份 |
| I3 | runtime epoch 前 5 年发生运输中断 | 当前供给压力、受影响 faction goal/constraint、至少一条 open tension | 中断前已成立的 settlement、person birth year、早期历史 |
| I4 | historical year -12 的预登记改革由失败改为成功 | 改革后的 institution/power relation 与受益/负担 claim | year -12 前全部事件、地理、无关资源 |

每个 intervention 另有 `may-change` 集合。出现表外变化不自动算错，但必须有 why-chain；无 why-chain 即失败。

## 8. Projection 实验

### P0 Structured chronicle

先生成 JSON ViewModel，每项包含：

```text
claim_id, subject_id, time, audience, fact_refs, inference_rule, visibility
```

### P1 Template chronicle

用确定性模板产生 Markdown。每个事实句后可展开 claim refs；模板可以难看，但不能补造。

### P2 Optional LLM wording

只在 P0/P1 全绿后运行。LLM 输入是固定 ViewModel；输出需通过：

- claim coverage；
- named entity allowlist；
- number/date exact match；
- hidden knowledge filter；
- no-new-fact classifier + 人工抽查。

P2 的结果不进入 deterministic hash，也不影响 EXP001 Go/No-Go。

## 9. 自动验收

| ID | 测试 | PASS 标准 |
|---|---|---|
| E-001 | schema closure | 每层 object `additionalProperties:false`，required/properties 一致 |
| E-002 | reference integrity | 0 dangling / wrong-type refs |
| E-003 | provenance closure | 100% generated/derived claims 可达 source/assumption |
| E-004 | temporal causality | 0 future-cause violations |
| E-005 | canonical round-trip | serialize→parse→serialize bytes 相同 |
| E-006 | deterministic replay | 同参 3 跑 payload bytes/hash 相同 |
| E-007 | ID rename metamorphic | 全量映射重命名不改变领域计算结果 |
| E-008 | intervention expectations | 4/4 must-change 与 must-not-change 通过 |
| E-009 | branch isolation | baseline bytes/hash 未被 branch 改写 |
| E-010 | projection support | 0 unsupported factual claims |
| E-011 | knowledge partition | player view 0 hidden-truth leaks |
| E-012 | mutation resistance | 删 ref、换合法但无关 ref、改时间、改 hash 均被独立 verifier 拒绝 |

生成器不能与 verifier 共用同一个“计算期望”的 helper 后宣称双重验证。至少 mutation verifier 由不同工作包实现。

## 10. Human blind review

至少 3 名非作者 reviewer。材料去除 hand/generated 标签，顺序随机但记录。每人分别阅读两份：

1. structured entity/why-chain 页面；
2. 同一 template chronicle；
3. 一组 baseline/branch diff。

固定问题：

- 这个县城为什么存在于这里？请指出证据链；
- 谁从一个制度受益、谁承担代价？
- 哪一项是事实、哪一项是不确定解释？
- 删除/改变该制度后，哪三件事应该变化，哪件不应变化？
- 你最想介入哪个冲突，为什么？现有信息是否支持行动？

记录原话，不让 reviewer 读 PRD。初始 Go threshold：

- 3/3 都能从每份 package 正确复述至少 2 条 why-chain；
- 3/3 都能指出至少 1 项仍不确定内容；
- 至少 2/3 能指出一个具体、非纯文风驱动的介入兴趣；
- generated candidate 在 causal coherence / traceability 两轴的中位评分不低于 4/5；
- 任一 reviewer 发现 unsupported claim，退回 E-010，不以平均分抵消。

三人只是方向性 pilot，不支持统计泛化，也不等于 `Jianghu` 玩家验收。

## 11. 统一证据记录

每项测试/评审保存：

```yaml
test_id:
test_kind: automated_invariant | simulation_metric | human_review
spec_id:
seed:
base_payload_hash:
branch_id:
ruleset_version:
generator_version:
command:
structural_oracle:
human_oracle:
coverage:
artifacts:
reviewer:
result: PASS | FAIL | NOT_RUN
notes:
```

只在 Markdown 打勾不算证据。

## 12. Gate 顺序

| Gate | 允许进入条件 | 当前状态 |
|---|---|---|
| Gate 0 Contract | schema + tiny fixture + validator + hash vector | NOT_RUN |
| Gate 1 Baseline | hand package + why-chain + template chronicle | NOT_RUN |
| Gate 2 Generator | H1/H2 + E-001–E-007 | NOT_RUN |
| Gate 3 Counterfactual | H3 + E-008/E-009 | NOT_RUN |
| Gate 4 Projection | H4 + E-010/E-011/E-012 | NOT_RUN |
| Gate 5 Human | H5 blind review threshold | NOT_RUN |
| Gate 6 Integration decision | 独立评审无 P0，重新论证 importer 价值 | NOT AUTHORIZED |

不能跳 Gate；后置成功不能追认前置证据。
