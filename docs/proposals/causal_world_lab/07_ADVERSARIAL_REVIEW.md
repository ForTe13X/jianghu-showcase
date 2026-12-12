# Proposal Adversarial Review

状态：Round 0 synthesis

评审对象：本目录 v0.1 立项包与两份用户原始 proposal

## 1. Evidence boundary

本轮核对了：

- `Jianghu` 当前工作树，HEAD `7ed7184ae01647be50e7f26e4f36c43b99f84726`；
- 主仓 Charter 的冻结/短期非目标、core contract、LLM ADR、lab template、当前 ROADMAP 的过早成熟化裁决；
- `jianghu-narrative-lab` tracked HEAD `b69e069c885b50071bcb3ca7e90b5f3782253386`；
- narrative lab 的 README、round-2 synthesis、runtime boundary 与 acceptance plan；
- narrative lab 当前另有未跟踪 N352 工作，因此本轮没有把未跟踪文件当稳定证据，也没有修改兄弟仓。

这是设计评审，不是实现验收。所有实验 Gate 当前仍为 `NOT_RUN`。

## 2. 总裁决

> **Go for a new isolated contract-first spike. No-Go for a civilization runtime,
> production integration, content scale-up, free-form ITP, SLG game, or benchmark.**

通过的是一个问题和实验，不是“通用引擎”产品承诺。

## 3. P0 findings 与已纳入修正

### P0-01 Genesis / runtime 混写

原案既说主游戏只消费 snapshot，又设计 Year/Month/Day/Action tick。若不修正，会出现两个世界时钟和
状态权威。

处置：v0 固定 offline compiler；持续 simulation 删除。反事实 runner 只产生隔离 branch artifact。

### P0-02 WorldSnapshot 契约丢失核心语义

最终示例遗漏 institutions、economy、history、mysteries、version、seed、provenance 和 hash；同时把 event
当成可消费状态。

处置：改为 typed `WorldPackage`；historical event 与 runtime GameEvent 分型；consumer-owned importer。

### P0-03 ITP/SLG/RPG 被错误统一为 projection

只读展示才是 projection。可互动 ITP、可经营 SLG 和 Jianghu 都会提交 command，不能作为同一只读层处理。

处置：ITP v0 改为 Causal Chronicle Explorer；未来互动必须另立 command contract。

### P0-04 LLM deterministic 自相矛盾

多-agent 生成不能承诺同 seed 可重算；缓存只能重放旧结果。

处置：LLM 退出 canonical compile。可重复只覆盖规则内核；LLM artifact 标 proposal/presentation authority。

### P0-05 Narrative laundering

一篇合理故事可能由 renderer 对坏模拟临时圆谎，无法作为 acceptance oracle。

处置：structured ViewModel 先于 prose；每条事实句有 claim/evidence refs；template renderer 先行；
unsupported claim 零容忍。

### P0-06 第二真相源

现有 narrative lab 已有 WorldState/半日 tick/账本提案，若再让 worldgen 和 Jianghu 各自演化，会形成三份状态。

处置：三仓 ownership 表；worldgen 无 runtime，narrative 只 projection/proposal，Jianghu 唯一 runtime。

### P0-07 自证式验收

生成器、validator、报告若共享同一实现，可一起接受同一个错误。

处置：producer/verifier/reviewer 分离；valid-but-unrelated mutation；从 serialized artifact 经 CLI 攻击；
PASS 必须有独立 evidence record。

### P0-08 计数驱动垃圾生成

“50 NPC / 100 event / 20 mystery”会把 filler 变成 KPI。

处置：数量改成小范围预算/上限；hard gate 检查引用与 provenance；人工盲评关注理解和介入兴趣。

## 4. P1 findings 与控制措施

| ID | Finding | 控制 |
|---|---|---|
| P1-01 | `attributes/relations/history/current_state` 万能 blob 逃避 schema | typed entity + first-class relation/claim |
| P1-02 | environment→economy→institution 单向链过度简化 | compile stage 与 causal graph 分离；反馈只走显式 reconcile/event |
| P1-03 | 10^4/10^3 尺度标签制造伪精确 | 改用 named scope；v0 只有 county/history window |
| P1-04 | “历史合理”可能只是风格 stereotype | source policy、禁推边界、文化 reviewer；不声明复原明代 |
| P1-05 | 单一 World Score 会掩盖致命短板 | hard gates + vector diagnostics + raw human evidence |
| P1-06 | Player Critic agent 冒充玩家 | 至少三名非作者 human pilot；agent 只辅助诊断 |
| P1-07 | same snapshot id 不能证明同一世界 | payload hash + schema/rules/projection version + branch id |
| P1-08 | One Seed Many Lives 混淆观察与分支 | 分成 frozen Many Views 与 base-hash Counterfactual Branches |
| P1-09 | Godot exporter 让上游依赖下游 | worldgen 只输出中立 package；Jianghu owns importer |
| P1-10 | 多 projection 诱发 framework 过早冻结 | 两个真实消费者前 contract 保持 0.x；benchmark 递延 |
| P1-11 | 跨 repo 文档很快漂移 | commit/blob/sha256/json pointer 的 external fact anchors |
| P1-12 | 过早成熟化重演 | 两 wave 无实验能力增长即停 gate/tool 建设 |

## 5. 没有被文档解决的未知项

以下问题只能通过 EXP001 产生证据：

1. 小型 causal rules 是否能生成不显模板化的世界；
2. counterfactual locality 与真正的社会反馈能否同时成立；
3. typed schema 是否在真实 Qinghe 内容压力下仍不过度僵硬；
4. why-chain 对非作者是否真的可读；
5. 人是否对结构产生介入兴趣，而不是只欣赏解释；
6. hand-authored baseline 与 generated candidate 的差异来自模型还是 renderer；
7. 这些世界信息对 `Jianghu` 的实际选择密度是否有边际价值。

因此任何“方案已经正确”的表述都应改为“问题已被正确地切成可以验证”。

## 6. Gate 0 前必须由人确认的决策

### D-01 Repo 关系

推荐：新建 sibling `jianghu-worldgen-lab`，不 rename/merge narrative lab。后者冻结为可借鉴方法和未来
projection consumer，不把现有 WorldState 搬入新 repo。

### D-02 历史声明

推荐：虚构 Great Jing/Qinghe，使用 historical inspiration records；不声明明代复原。

### D-03 LLM

推荐：EXP001 canonical path 完全禁用；只保留 optional post-projection wording experiment。

### D-04 Jianghu 优先级

推荐：worldgen 使用独立时间预算，不改变主仓“让内核变成游戏”的当前焦点。Gate 5 前主仓只允许保留本立项包，
不接受 importer/runtime 代码。

这些是推荐默认值；若改变任一项，应修改本目录所有受影响的 scope、contract、experiment 与 agent plan，
不能只改 README 一句话。

## 7. Review checklist

进入每个 Gate 前，reviewer 必答：

- 这次变化增加了哪一个可观察实验能力？
- 新增 gate 对应哪一个真实发生或预注册的失败？
- 是否出现第二份 runtime truth、时钟、RNG cursor 或 save？
- 是否有 presentation text 被当成 fact 输入？
- 是否有一个合法但无关的引用能骗过 validator？
- 是否用缓存、同 helper 或同 agent 冒充独立复现？
- 是否改了 baseline/contract 来迁就 candidate？
- 是否产生了 raw artifact、命令、退出码和 reviewer，而不只是报告？
- 如果今天停止，哪些资产仍独立有用？
- 是否有充分证据允许进入下一 Gate，而不是只“没发现问题”？

## 8. 最终建议

现在最值得执行的不是 generator，而是 Gate 0：

> 用一个 tiny hand-authored package 压测 WorldPackage contract，写独立 validator 和 canonical hash vector，
> 然后主动用错误引用、未来因果、隐藏事实和合法但无关 ID 攻击它。

如果这一步无法以很小的 artifact 闭合，扩到文明、经济和 NPC 只会让问题更难看清。若 Gate 0 成立，
再由本方案的 multi-agent Wave 1 继续，而不是一次性派发完整“文明引擎”。

