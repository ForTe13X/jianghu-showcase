# 可行性分析

状态：v0.1 planning evidence，不是已验证实现

## 1. 执行结论

**窄问题可行，宽愿景不可行。**

可行问题是：

> 能否在独立 repo 中，把一个小型、版本化的清河县 `WorldSpec`，确定性地编译成
> 引用闭合、因果可追溯、可做反事实比较、可被多个只读 projection 消费的 `WorldPackage`？

当前不可接受的问题是：

> 能否一次建设完整文明模拟、历史生成、经济运行、NPC 日常、互动小说、SLG、RPG adapter、
> multi-agent evaluation 与通用 benchmark？

后者是多个产品的并集，没有共同的最小验收闭环。

当前裁决：

- **Go**：独立 contract-first spike；
- **Conditional Go**：EXP001 清河因果骨架；
- **No-Go**：生产集成、内容扩产、持续 runtime、真 LLM 进入事实链。

## 2. 四个选项

| 选项 | 优点 | 主要风险 | 裁决 |
|---|---|---|---|
| A. 直接放进 `Jianghu/godot/labs` | 适配近、可复用现有 core | 违反当前冻结区；继续挤压玩家侧闭环；Python/研究依赖污染主仓 | No-Go |
| B. 扩写 `jianghu-narrative-lab` | 已有事实锚定、claim/evidence、runner 经验 | 已有第二套 WorldState 倾向；内容与 gate 膨胀；narrative ownership 与 generator ownership 混写 | No-Go as-is |
| C. 新建 `jianghu-worldgen-lab` | 失败隔离；可选 Python；artifact 边界清楚；可被多个消费者验证 | 跨 repo drift；重复 ID/schema；容易自我平台化 | **Recommended with gates** |
| D. 不做 generator，只手工写 Qinghe | 最快服务游戏；无新技术面 | 无法验证生成/反事实研究问题 | 保留为 baseline，不作为最终答案 |

选 C 的前提是始终保留 D 作为对照，并且不让 C 成为 `Jianghu` 的运行时依赖。

## 3. 可行性分解

### 3.1 技术可行性：中高

一个县级离线编译器只需要：typed model、稳定 ID、阶段化规则、确定性 RNG、canonical JSON、
引用/因果 validator、少量 projection query。Python 足够，Godot 不应进入 lab core。

技术上最难的不是“生成 JSON”，而是：

- 修改上游条件后，变化能沿因果边传播，但不让无关世界全部随机漂移；
- 区分 authored anchor、generated fact、derived claim 与 presentation text；
- 跨语言 canonical hash 与整数语义；
- 证明 projection 没有补造事实；
- 未来 importer 不制造第二份状态权威。

默认技术选择：

- Python 3.12+；
- `pyproject.toml` 锁依赖；首版仅 `jsonschema` + `pytest`，property tests 需要时再加；
- JSON Schema Draft 2020-12；
- canonical payload 仅允许 String key、integer、boolean、null、array、object，不允许 float；
- CLI 是唯一首版入口，不建 server、数据库或 Web UI；
- kernel 无网络依赖，LLM renderer 是可卸载的外层 adapter。

### 3.2 产品可行性：未知，必须实验

“可解释世界”不自动等于“值得玩”。必须分别证明：

1. 结构正确；
2. 因果不是装饰字段；
3. projection 忠于事实；
4. 人能理解并对其中冲突产生兴趣；
5. 对 `Jianghu` 能产生玩家可感知的选择，而不是只增加背景百科。

前四项由 EXP001 检验；第五项在本 lab 通过前不进入主 repo。

### 3.3 内容与研究可行性：中低

`ming_like`、`east_asian` 不是足够的文化约束，只是风格标签。若没有来源政策，模型会把通用
fantasy trope 包装成“历史合理”。EXP001 应使用虚构清河县和少量明确研究锚点；每条历史/制度模板记录：

- 来源类别：史料、二手研究、设计假设或纯虚构；
- 可生成范围；
- 禁止推断范围；
- 敏感表示风险与 reviewer。

首版不以“复原明代”作为声明，也不让 historian agent 代替来源审查。

### 3.4 运营可行性：取决于 scope gate

多-agent 可以并行生成 schema、fixture、validator 和 review，但共享文件上的并行会制造假进度。
执行必须采用 exclusive owns、冻结 contract、producer/reviewer 分离。

第一轮规划量级，以一个 session 为一份可独立验收的工作包：

| 阶段 | 规划量级 | 退出证据 |
|---|---:|---|
| Gate 0：repo + contract skeleton | 3–5 sessions | schema、手工最小 fixture、validator 均可运行 |
| Gate 1：hand-authored baseline | 3–5 sessions | package round-trip、why-chain、chronicle projection |
| Gate 2：deterministic generator | 8–12 sessions | 三次同参 byte-identical、golden vectors、无全局 RNG |
| Gate 3：counterfactual runner | 4–6 sessions | must-change / must-not-change probes |
| Gate 4：projection fidelity | 4–6 sessions | 每条 claim 有 evidence refs、零 unsupported claim |
| Gate 5：human blind review | 2–4 sessions | 固定材料、至少三名非作者 reviewer、原始记录 |

总计 24–38 sessions 才到“是否值得做 importer preflight”的决策点。该范围是规划假设，
Gate 1 后必须用真实吞吐重新估算，不能把估算写成承诺。

## 4. 主要风险与早期信号

| 风险 | 最早可见信号 | 强制处置 |
|---|---|---|
| 第二真相源 | package 与 Jianghu 同时拥有 day/inventory/runtime event | 停止集成；重写 ownership ADR |
| 漂亮文本洗白坏模拟 | prose 很顺，但 claim 无 fact/evidence refs | renderer 输出判无效 |
| 过早成熟化 | 连续两 wave 只增 schema/gate，没有新反事实或可读 projection | 冻结基础设施，做完整实验闭环 |
| 泛化过早 | EXP001 未过就新增文明/时代/全国地图 | No-Go；删除扩展任务 |
| 假确定性 | 同 seed 只在缓存命中时一致，或依赖 LLM/model version | 不得标 deterministic |
| 反事实全图漂移 | 改盐制却让无关人名、地理全部变化 | 改成阶段/实体派生 RNG，增加 must-not-change |
| schema 变万能 blob | 核心语义落进 `attributes: {}` | 拒绝 schema；新增 typed field/类型 |
| agent 自证 | 生成 agent 同时写 validator 与通过报告 | 报告无效，换独立 reviewer |
| 跨 repo drift | 只记录 HEAD 路径，不钉 commit/blob/hash | bridge 结果无效 |
| 玩家价值缺失 | human review 只能复述设定，说不出想介入什么 | 保持 No-Go for integration |

## 5. Kill / Pivot 条件

满足任一条，停止扩产并回到手工 WorldPackage：

1. Gate 2 后仍无法保证同输入 byte-identical；
2. 四个预登记 intervention 中两个以上无法产生预期局部变化；
3. projection 需要自由补造事实才能形成可读故事；
4. hand-authored baseline 在盲评中稳定优于 generator，且差距来自结构而非文案；
5. 两个开发 wave 没有增加可观察的因果、反事实或投影能力；
6. importer 需要让 lab 拥有 `Jianghu` runtime state 才能工作。

Pivot 后仍可保留有价值资产：WorldPackage schema、validator、hand-authored fixture、why-chain query、
projection fidelity 检查；不需要为了保住“engine”叙事继续模拟。

## 6. 可研最终判断

这个项目值得做的不是“通用文明引擎”，而是一个可证伪的问题：

> 结构化因果模型能否比手工散文更稳定地产出一个可解释、可反事实、可被游戏消费的县级世界？

该问题有明确输入、输出、baseline、失败条件和可保留资产，因此值得进入 contract-first spike。

