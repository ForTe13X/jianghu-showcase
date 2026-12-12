# 第十轮外部对抗评审 · 当前进展与转向判决

> 评审日：2026-08-04  
> 已提交基线：`7ed7184`  
> 当前工作树：AS1 + AR1 两批在途改动，以及本次规划/评审文档  
> 判据：先问玩家侧是否成立，再问工程证明是否充分；报告和测试不替玩家产出记账。

## 一句话判决

**Jianghu 已经是一个机制可跑、选择可量、回归稳定的文字原型；它还不是一个目标清楚、失败可学、胜利有终点、
陌生人愿意继续玩的切片。** 下一周期不应扩系统，而应把现有能力收成一条 10–15 分钟的可玩路径。

第九轮送审稿之后又走了 41 个提交，早已超过「约 20 棒复审」的节奏；与此同时，运行时代码和内容的增量远小于
reports、journal 与 tests 的增量。继续跑普通机制棒会再次让「发现与证明」跑在产品前面，所以本次 review 必须先发生。

## 1. 我实际核过的事实

| 面 | 当前能确认 | 不能据此推出 |
|---|---|---|
| 回归 | 当前组合工作树在本 session 串行跑过 `--import` 与 full GUT，2354/2354 green；七道 Python 门随后重跑 | 好玩、目标清楚、build 可理解 |
| 可玩链 | 菜单 → 七格世界 → 出行/搜刮/换装/参悟/改练/服药/作恶 → 自动战斗 → 结果回写/存档 | 这是一个完整游戏；boss 有正式结局 |
| 内容 | 37 loadout、48 combat encounter、11 world trigger、31 item、5 loot table、7 tile | 内容密度已转化成玩家理解；更多内容就是更多乐趣 |
| 情报 | 脚程、匪患、内力供给、装备差值、boss 罩门、战绩已能上屏 | 新玩家知道先看哪一项，或能解释四 build 风格 |
| 证据 | 现有 32 张截图、3 支可复算 gif、成体系的报告/变异钉 | `world_decisions.gif` 是真实输入录屏；截图里的每句说明都在画面内 |
| 真人 | 0 次 | 自动玩家或 fresh-context agent 能代替真人感受 |

视觉证据也很一致：`x3_world_fresh_no_medicine.png`、`an1_world_swap_costs_a_perk_in_frame.png`、
`q4_world_boss_weakness.png` 已经承载很多有用信息，但仍是灰底、长列表、按钮与正文同权重的开发者面板；
`w1_duel_rival_breakdown.png` 的战报解释充分，却缺少战斗结果、原因、下一步之间的视觉层级。

## 2. 五个高优先级缺口

### P0-1：没有明确完成态

boss 胜绩已经写入 `record.defeated` 并投影到世界屏，但「胜过几次」不等于「本次切片完成」。玩家可以继续重复挑战，
屏幕没有告诉他目标已经达成，也没有完成后的 CTA。这是闭环缺一条边，不是再加一条机制。

### P0-2：旧 D 只完成了一半

战后 hp、胜负、战绩已经落 state；未完成的是「败仗自动指出 1–3 条可调整原因」。现有 battle log 已能说明
招式为什么没放，却还没有把 outcome/events/rule_fire 汇成一组面向下一次准备的建议。正确边界是一个纯 projection：
结构化 code + priority + evidence refs；不重新模拟，不把中文经验判断写回 state。

### P0-3：目标与自动战斗语法没有首屏交代

游戏知道很多，玩家却必须先理解一整面板才能知道该做什么。新游戏首屏必须说明目标、第一步、战斗为何不操作、
怎样算完成，而且在 640×360 内不滚动可见。这比再加 encounter、item 或按钮杠杆更高。

### P0-4：四 build 的“可理解性”仍未验收

charter 已把「不换就打不过」退役为「换 build 是可选捷径」，并明确在可理解性补齐前不新增第五/第六套。
当前屏幕能显示不少局部数字，但缺一份由 combat 权威产生、skeleton 只消费的 Build Preview DTO：优势、代价、元素、
内力模式必须可比较，未知信息必须诚实说未知。

### P0-5：没有真实操作证据，也没有真人

三支 gif 可复算，但 `world_decisions.gif` 是状态拼接，不是从菜单一路真实点击到 boss 完成态的录制。
第十轮必须产一支真输入闭环录屏；之后仍需 3 名彼此独立的真人试玩，且至少 2/3 在 15 分钟内无帮助通过。agent 可以做 blind run，不能冒充真人。

## 3. 次优先级与 scope 裁决

| 候选 | 判决 | 原因与边界 |
|---|---|---|
| 七格空间地图 | P1，值得做 | 只投影 coords/visibility/current/neighbors；不得改 TravelResolver 或偷泄隐藏格 |
| 统一视觉主题 | P1，值得做 | 先三屏方向稿与隔离 stylebench，再接现有 scene；美术 agent 不改按钮语义和 state |
| local interior | P2，先 ADR 后一张隔离 spike | charter 仍承诺 3 张手工图，但当前零实现；禁止直接建 generator/framework |
| 1 NPC / 3 storylets | P2，条件试验 | 只读既有清白/通缉/boss 已败状态；不建关系向量、任务图或 dialogue platform |
| 江湖志 / wiki | P2，最后做只读 projection | 只显示玩家已知事实；在地图/NPC 没有真实消费者前做 wiki 只会复制调试文字 |
| 37 个疑似死字段 | P1，先裁再删 | 每项给 consumer/delete/defer；数字有静态假阴性，不能把 37 当永恒真值 |
| 新 build / 新大批内容 | 拒绝 | 现有内容已超过当前 UX 的解释能力；扩内容只会扩大未验证面 |
| 新 gate/harness/registry | 拒绝 | 当前瓶颈不是缺门；除非绑定已发生的玩家缺陷，否则不新增验证基础设施 |

## 4. Contract 与多 agent 边界

五条仓库硬约束继续有效：Reducer 唯一状态写入、RNG 只走命名流、sim Node-free 且整数化、ID/tag 登记、跨 lab 只走
contract。Round 10 额外加一条调度硬约束：**同一时间最多一个 code-writing agent**。

原因不是 agent 能力，而是当前集成热区高度集中：`game_state.gd`、`main.gd`、`world_encounter.gd`、`battle_log.gd`、
`world_screen.*` 及三份共享测试几乎承接所有玩家侧改动。它们与 root docs、schemas/registries、core/save 联动组、
CONTRACT/WHITELIST 一起构成 integrator 红区。

可安全并行的是：blind run 报告、dead-surface 裁决、视觉方向稿，以及隔离组件的只读设计/fixture 准备。
产品代码写入仍走单 lane。正式派发前必须对 `owned_paths`（包括 tests）求交集；shared Godot import/full GUT/
截图窗口与变异测试串行。

## 5. 验证成本与 memory rot

二十棒每棒都跑 full GUT 会把约二十多分钟花在重复的整仓证明上，而且并行树的失败难归因。Round 10 采用：

- 每棒跑 changed-file gates + targeted GUT；
- 第 5/10/15/20 棒在稳定树上由 integrator 跑九门；
- 最终交付前再跑一次九门；
- 动态数字只写重算命令，不从上棒复制；
- worker handoff 固定分为 `achieved / contradicted / unverified`；
- 每五棒生成一张机器可读验收矩阵，下一 wave 不继承口头结论。

本 review 还抓到若干散文 contract 漂移：根 `CLAUDE.md` 的 RNG 流枚举落后、core STATUS 仍写 save v3、crime contract
页首仍称流待定、多个 lab contract 仍写 skeleton 接入前未冻结。它们已在本次由 integrator 做了**纯事实同步**：七流含
`crime`、save v4、公共面已被 skeleton 消费并冻结；代码、schema 与规则语义零改动。

## 6. Round 10 的执行判决

二十棒的唯一权威在 `docs/EXEC_PLAN.md` 顶部。排序是：

1. Slice Contract、blind run、死面裁决、视觉方向；
2. build preview、空间地图、首屏目标；
3. 完成态、CTA、败因 projection 与 UI；
4. 删除首批死面；
5. local map / NPC storylet / 江湖志只做带 kill gate 的隔离 spike；
6. 真输入证据包、fresh-context acceptance、非技术汇报与 Review 11。

每个 stride 都有独占 owns、must-not-touch、负例、verification 和 artifact。NPC/map/visual/wiki 不会并行长成四套框架；
它们先作为 disjoint hypothesis probes，只有玩家问题与 kill gate 都通过的工作才进入 skeleton。

## 7. 下一轮要攻击什么

Review 11 不再问「系统有没有」，而问：

- 陌生人第一次有意义决定发生在第几分钟；
- 四 build 是玩家自己解释的，还是报告替他说的；
- 完成态、败因和地图有没有改变行为；
- local map 是否增加决策，NPC/storylet/wiki 是否只是装饰；
- 二十棒的玩家可见产出占比；
- 哪项机制真的删掉过且体验没变；
- 录屏的最后一拍是否真的在画面里；
- 三名真人若仍说「不知道在干什么 / 没什么可选」，项目是否愿意停止扩系统。

## 结论

这次不是把 roadmap 再拉长，而是把它变窄：**先让玩家知道为什么来、怎样选、为什么输、何时算完；
地图与美术随后服务理解；人物与故事最后用最小实物争取进入主线的资格。**
