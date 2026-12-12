# Multi-Agent 细化实施方案

状态：ready for planning review；尚未授权创建实现 repo

## 1. 并行模型

默认并发上限：**1 个 integrator + 最多 3 个 worker**。

- Integrator：冻结 contract、派包、检查 owns 交集、合并、运行全量验证、更新 gate 状态；
- Producer agent：只在 exclusive owns 内实现；
- Reviewer agent：只读生产物，输出 findings，不修改被审文件；
- Verifier agent：独立实现 mutation/oracle，不能复用 producer 的期望值 helper。

任何 wave 开始前先做集合检查：

```text
owns(agent_a) ∩ owns(agent_b) = ∅
```

共享 schema、manifest、root README 与 gate ledger 永远由 integrator 持有。需要改共享文件的 worker 只提交
`change_request.md`，不直接编辑。

## 2. 工作包格式

每个 task 必须包含：

```yaml
task_id:
objective:
depends_on:
owns:
must_not_touch:
inputs:
deliverables:
acceptance_commands:
required_evidence:
known_non_goals:
handoff_path:
```

缺 `acceptance_commands` 或 `required_evidence` 的任务不得派发。

## 3. Repo bootstrap（Integrator，串行）

### CW-000

- 创建独立 repo 与最小目录；
- 写 CHARTER、CONTRACT、STATUS；
- 固化 Python/依赖/编码/命令；
- 配 `.gitignore`，`artifacts/raw` 不入库；
- 导入本立项包快照并记录来源 main commit；
- 不创建 generator 模块占位海洋。

退出：clean test discovery、一个 failing contract test 被明确登记，而不是空测试套绿。

## 4. Wave 0 — Contract attack

目标：在写 generator 前证明契约可表达 hand-authored world，且不是万能 blob。

| Agent | Task | Exclusive owns | 产物 |
|---|---|---|---|
| A Contract | CW-010 schema draft | `proposal/schema_draft/**` | WorldSpec/WorldPackage schema change request + examples |
| B Domain | CW-011 ontology pressure test | `proposal/domain_review/**` | 10 个具体 Qinghe facts 映射、无法表达项、单位/关系语义 |
| C Red team | CW-012 contract adversary | `reviews/wave0/**` | generic blob、future cause、hidden fact、ID priority 等 P0/P1 probes |

Integrator CW-019：处理冲突并冻结 `schema_version=0`；共享 `schemas/**` 只由 integrator 写。

Gate 0 退出证据：

- tiny valid fixture；
- 至少 8 个 invalid fixtures；
- canonical hash golden；
- schema closure test；
- Wave 0 review 的所有 P0 已处置。

## 5. Wave 1 — Hand baseline / independent verifier / projection

| Agent | Task | Exclusive owns | 不能做 |
|---|---|---|---|
| A Fixture | CW-110 hand Qinghe package | `fixtures/hand_authored/**` | 不写 validator，不看 generated output |
| B Verifier | CW-111 semantic validator | `src/worldgen/validate/**`, `tests/validate/**` | 不把 fixture bytes 写成 expected 常量 |
| C Projection | CW-112 query + structured chronicle | `src/worldgen/query/**`, `src/worldgen/project/**`, `tests/project/**` | 不生成新事实，不用 LLM |

Integrator owns：`schemas/**`、CLI wiring、golden manifest、Gate ledger。

交叉验收：

1. B 校验 A 的 fixture；
2. C 只能经公开 package/query contract 消费 A；
3. A 不得为通过 B/C 修改 schema；只能提 change request；
4. Integrator 执行引用 mutation、future cause、valid-but-unrelated ref substitution；
5. 独立 reviewer 检查 chronicle 每条 factual claim。

## 6. Wave 2 — Deterministic generator

本 wave 先串行冻结 generation stages，再并行实现互不共享的阶段。

### Frozen stages

```text
normalize anchors
→ geography/resources
→ settlements
→ institutions/factions
→ historical events
→ persons/mysteries
→ reconcile/validate
```

线性顺序只是 compile 顺序，不声称社会因果只能单向。反馈通过显式 reconcile rule 或后续 event 表达，
不允许模块互相隐式回写。

| Agent | Task | Exclusive owns |
|---|---|---|
| A Physical | CW-210 geography/resource/settlement rules | `src/worldgen/stages/physical/**`, `tests/stages/physical/**` |
| B Social | CW-211 institution/faction/history rules | `src/worldgen/stages/social/**`, `tests/stages/social/**` |
| C Person | CW-212 person/mystery derivation | `src/worldgen/stages/person/**`, `tests/stages/person/**` |

Integrator owns stage interfaces, RNG derivation, pipeline orchestration、receipt 与 EXP001 spec。

Wave 2 强制评审：

- 同参 clean-process 三跑；
- 文件遍历/Dictionary 插入顺序 mutation；
- entity ID 全量 rename；
- 新增无关 entity 不移动既有 subject RNG；
- 所有 generated claims provenance closure；
- 不允许 agent 生成 prose 掩盖 compile failure。

## 7. Wave 3 — Counterfactual / fidelity / independent attack

| Agent | Task | Exclusive owns |
|---|---|---|
| A Branch | CW-310 intervention + branch diff | `src/worldgen/counterfactual/**`, `tests/counterfactual/**` |
| B Fidelity | CW-311 projection manifest verifier | `src/worldgen/fidelity/**`, `tests/fidelity/**` |
| C Adversary | CW-312 independent mutation suite | `tests/adversarial/**`, `reviews/wave3/**` |

C 不允许 import A/B 的 private helper。它从 CLI/serialized artifacts 攻击：

- 删除/重复/换序 source ref；
- 替换成全局合法但与本 claim 无关的 ID；
- 伪造 payload hash 后重算 file hash；
- 把 hidden claim 放进 player view；
- 用同 snapshot id 搭配不同 payload；
- 把 branch output 冒充 baseline；
- 在 presentation text 中加入未登记数字/人物/年份。

## 8. Wave 4 — Human evidence package

代码冻结后再准备盲评；避免 evaluator 为了让故事更顺而改 generator。

| Agent | Task | Exclusive owns |
|---|---|---|
| A Packaging | CW-410 去标签材料与顺序随机化 | `experiments/exp001/review_packets/**` |
| B Audit | CW-411 检查去标签与 claim coverage | `reviews/wave4_packet_audit/**` |
| C Analysis | CW-412 预建不含结论的统计模板 | `experiments/exp001/analysis_templates/**` |

Human 原始答卷进入不可改目录；分析脚本只读。作者不得现场解释术语或引导 reviewer 找 why-chain。

## 9. Wave 5 — 独立综合评审

三个 reviewer 互相独立：

1. Architecture reviewer：第二真相源、contract、version、determinism；
2. Causal/domain reviewer：因果伪装、制度/经济语义、counterfactual；
3. Product reviewer：projection 是否产生理解/兴趣，是否值得打断 Jianghu 主线。

Integrator 只做 synthesis，不能把 2 个 No-Go 用平均分改成 Go。任一未解决 P0 → Gate 6 保持未授权。

## 10. Acceptance commands（目标形状）

Repo bootstrap 后应收敛到以下稳定入口：

```powershell
python -m pytest
python -m worldgen.cli validate-spec fixtures/specs/qinghe_exp001.json
python -m worldgen.cli compile fixtures/specs/qinghe_exp001.json --out artifacts/raw/base
python -m worldgen.cli validate-package artifacts/raw/base/world_package.json
python -m worldgen.cli why artifacts/raw/base/world_package.json claim.qinghe.guild_control
python -m worldgen.cli intervene fixtures/specs/qinghe_exp001.json interventions/no_salt_license.json --out artifacts/raw/i2
python -m worldgen.cli compare artifacts/raw/base/world_package.json artifacts/raw/i2/world_package.json
python -m worldgen.cli project artifacts/raw/base/world_package.json --mode chronicle --out artifacts/raw/base/projections
python -m worldgen.cli verify-exp001 experiments/exp001/manifest.json --out reports/EXP001_REPORT.md
```

报告生成器只能重算已有 artifacts，不得把报告中的预期值当 oracle。

## 11. Handoff 标准

每个 agent handoff 必须写：

- changed files；
- requirement → evidence 映射；
- 运行过的完整命令与 exit code；
- 未运行项与原因；
- known failure / scope stop；
- 是否触碰共享 contract（预期为否）；
- 下一任务的最小输入。

提交信息建议：

```text
[cw-<task>] short outcome

Why:
What:
Evidence:
Non-goals:
Next:
```

“tests pass”不够；必须点名覆盖了哪个 requirement，不能用窄门支撑宽结论。

## 12. 多-agent 守则

- 不并行修改同一文件；
- 不让 producer review 自己；
- 不让 schema 和 fixture 为彼此同时移动；
- 不因 agent 空闲预派未来模块；
- 不在 wave 中途新增长期 gate，除非它对应本 wave 真实发生、影响结论的缺陷；
- 连续两个 wave 验证基础设施增长而实验能力不增长，自动触发 scope review；
- agent 输出的 markdown 不是证据，fixture/bytes/命令/退出码才是；
- 人类决策点不能伪装成 agent consensus。

