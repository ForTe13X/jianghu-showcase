# 架构与 Ownership 决策

状态：v0.1 proposed ADR bundle

## 1. 决策摘要

### ADR-CW-001：v0 是 offline compiler，不是 runtime service

```text
WorldSpec + seed + ruleset
              ↓
       Genesis Compiler
              ↓
        WorldPackage v0
```

生成结束后，lab 不保持进程、不接收玩家 command、不推进主游戏时间。

### ADR-CW-002：artifact boundary，不共享实现代码

跨 repo 只交换版本化 JSON artifact、schema、golden vectors 与验证 receipt；不使用 Git submodule
共享 Python/GDScript 实现，也不让 `Jianghu` import worldgen internals。

### ADR-CW-003：三仓只有一个 runtime authority

`Jianghu` 导入 artifact 后拥有唯一 GameState、Reducer、SaveManager、StateHash、RNG cursor 与玩家后果。
worldgen 和 narrative lab 均不得保存一份需要与主游戏“尽量同步”的镜像 runtime。

### ADR-CW-004：projection 是只读派生物

Projection 可以筛选、聚合、排序、解释和措辞；不能新增 entity、fact、event、relation 或 consequence。
可互动的 ITP/SLG 一旦提交 command，就属于未来 client，不再是 projection，须另立 command contract。

### ADR-CW-005：LLM 不在 deterministic claim 内

确定性只覆盖 rule-based compiler、validator、query、structured projection 与 hash。LLM 可以：

- 提议 authored anchors；
- 对 artifact 写评审意见；
- 把已有 structured claims verbalize 成文本。

LLM 输出必须标 `proposal` 或 `presentation` authority，不得直接进入 canonical payload。

## 2. 组件图

```text
authoring/
  WorldSpec + source records
          │
          ▼
compiler/
  normalize → derive geography/resources → settlements
            → institutions/factions → history/persons → reconcile
          │
          ├──────────────► generation receipt / causal graph
          ▼
WorldPackage payload ────► hard validator ────► validation report
          │
          ├──────────────► query/read model ──► chronicle / why-chain / SLG dashboard
          │
          ├──────────────► counterfactual runner ──► isolated branch package
          │
          └──────────────► external consumer-owned adapter
```

`reconcile` 不是 LLM critic，而是一组确定性、不变量驱动的修正/拒绝步骤。无法满足约束时 compile 失败，
不得用生成文本解释过去。

## 3. 四层真相模型

| 层 | 内容 | 权威 | 能否被 projection 改写 |
|---|---|---|---:|
| Source record | 研究来源、设计假设、禁推范围 | 人工审核 manifest | 否 |
| Authored anchor | 河流、初始地理、指定历史前提 | WorldSpec | 否，intervention 只能建 branch |
| Generated/derived fact | 聚落、制度、关系、事件及因果 | compiler + validator | 否 |
| Presentation claim | 年表句子、人物视角、传闻措辞 | projector/renderer | 可改措辞，不可改 fact refs |

未来 `Jianghu` 导入后还会增加第五层 `runtime fact`。它只属于主游戏；lab 中的 historical event
不能冒充当前 `GameEvent`。

### Authority 枚举

所有 claim 必须标明：

```text
authored_anchor | generated_fact | derived_fact | presentation_only | proposal_only
```

只有前三种可以被 deterministic query 当作世界事实。`presentation_only` 不能成为下一轮生成输入；
`proposal_only` 必须经人工或规则 promotion，生成新的 source/anchor version 后才有权威。

## 4. 三仓 ownership

| 领域 | worldgen lab | narrative lab | Jianghu |
|---|---:|---:|---:|
| WorldSpec / source policy | **owns** | proposes | references |
| Offline generated history | **owns** | reads | imports selected subset |
| WorldPackage schema | **owns** | consumes pinned version | consumes pinned version |
| Narrative storylets / wording | facts-only input | **owns proposals** | accepts/rejects via future adapter |
| Runtime day/tick | none | none in production | **owns** |
| Player inventory/HP/crime/combat | none | none | **owns** |
| Runtime GameEvent/WorldDelta | none | proposes intent only | **owns and reduces** |
| Save/version migration | none | none | **owns** |
| Projection fidelity schema | **owns base claim refs** | owns narrative-specific extensions | validates imported presentation |
| Godot importer mapping | exports neutral package | none | **owns** |

### 不能共享的名字不代表同一个类型

- `HistoricalEvent`：worldgen 中的过去事实，可用负数 historical year；
- `GameEvent`：Jianghu runtime “发生了什么”的记录，runtime day 从 0 开始；
- `StoryletDef`：narrative proposal，不自动成为上述任一类型。

三个类型必须使用不同 schema name 和 ID category，禁止为了“统一”塞进一个 event blob。

## 5. 时间模型

`WorldPackage` 使用两个显式坐标：

```json
{
  "calendar_id": "great_jing_v0",
  "historical_origin_year": -120,
  "runtime_epoch_year": 0
}
```

- `HistoricalEvent.historical_year` 允许负数；同年由 `sequence` 形成稳定全序；
- package 只描述 runtime epoch 之前的历史与 day-0 初始状态；
- `Jianghu GameEvent.day` 仍由主游戏从 0 计数；
- importer 必须保存 origin/epoch 映射，不能把 `year:-50` 直接写进 runtime `day`；
- v0 不定义半日、月、年 tick 之间的同步。

## 6. 确定性模型

### 输入闭包

一次 canonical compile 的全部输入是：

```text
(WorldSpec bytes, seed, ruleset_version, generator_version, source manifest bytes)
```

机器时间、文件遍历顺序、网络响应、模型名称、环境变量和绝对路径不得进入 payload。

### RNG

- 禁用全局随机；
- 每个 generation stage 使用稳定命名流；
- 对需要 counterfactual locality 的生成，派生键至少包含 `stage + stable subject id + rule id`；
- 新增无关 entity 不应移动既有 entity 的随机序列；
- receipt 记录 derivation algorithm version，不必记录或暴露私密绝对路径。

### Canonicalization

- Dictionary key 按 UTF-8 code point 排序；
- array 顺序有语义，生成前必须显式排序或说明排序规则；
- 数字只允许整数；
- canonical JSON 无多余空白，UTF-8，无 BOM；
- payload hash 不包含自身，也不包含非确定性运行元数据；
- 跨 Python/Godot 的 golden vectors 是唯一声称 cross-language determinism 的证据。

## 7. Projection architecture

Projection 分两步：

```text
WorldPackage → deterministic ViewModel → renderer → artifact
```

ViewModel 包含结构化 claim、时间、subject、audience knowledge、fact refs 与 inference rule。
首版 renderer 使用模板，以便证明 fidelity；LLM renderer 只能替换措辞，并必须保留同一 claim manifest。

### Debug projection

`Causal Chronicle Explorer` 首版不是自由小说，而是：

- timeline；
- entity lens；
- why-chain；
- claim → evidence 展开；
- baseline/branch diff；
- unsupported/hidden fact 告警。

Debug 时必须能同时看到 structured trace。单独阅读 prose 不能替代 log 和变量检查。

## 8. Bridge 与外部事实锚定

任何 cross-repo preflight 都必须记录：

```json
{
  "consumer_repo": "Jianghu",
  "consumer_commit": "<full git commit>",
  "relative_path": "<consumer-owned path>",
  "git_blob_id": "<blob>",
  "sha256": "<bytes hash>",
  "json_pointer": "<optional pointer>",
  "expected_value": "<optional value>",
  "mapping_status": "unmapped"
}
```

校验读取 pinned commit 的 Git blob，不读取“刚好在当前工作树里”的文件后假装锚定。首版所有
`mapping_status` 必须是 `unmapped`；只有 consumer-owned importer 通过后才可升为 `experimental`。

## 9. Schema 与变更策略

- `schema_version`：WorldPackage 结构；
- `ruleset_version`：因果/生成规则语义；
- `generator_version`：实现版本；
- `projection_version`：ViewModel 与 renderer 行为。

变更其中任一项必须在 receipt 中可见。Schema 破坏性变更要求新 major；添加 optional field 也不得
在 v0 默认使用——`additionalProperties:false`，字段集合必须显式更新。公共 contract 在出现两个真实
消费者前保持 `0.x`，允许经迁移说明做破坏性修订。

## 10. 不做

- 不建共享数据库；
- 不让 narrative lab 回写 WorldPackage；
- 不让 worldgen 读取主游戏 save；
- 不把 Godot schema 复制成 worldgen domain model；
- 不用 free-form `attributes`/`current_state` 逃避 typed schema；
- 不用缓存命中冒充确定性；
- 不把 projection 文本重新喂给 generator 形成无来源事实循环。
