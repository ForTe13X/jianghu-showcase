# 行者江湖 · 阶段报告（2026-08-04）

## 阶段结论

项目的确定性内核和端到端机制链已经稳定：玩家能出行、搜刮、装备、参悟、换 build、服药、犯罪、逃脱或挑战 boss，
胜负与气血会进入存档。当前组合工作树已由 root 串行通过 `--import` 与 2354 条 full GUT。

但这轮最重要的结论不是「又多了多少测试」，而是：**游戏仍缺目标、可行动的失败反馈和明确终点；没有真人玩过。**

## 玩家今天能做什么

- 从菜单进入七格清河世界，按相邻路线移动；
- 看脚程、匪患、内力供给、装备差值与 boss 罩门等情报；
- 搜刮 31 件物品体系中的装备、秘籍与药品；
- 装备、参悟并在四套 build 之间切换；
- 经历普通遭遇、犯罪追捕与 boss 自动战斗；
- 把气血、通缉、掉落、战绩和倒地代价带回世界与存档。

## 仍然不成立的部分

- boss 首胜只有战绩，没有「清河切片完成」；
- 战报能解释招式没放的原因，但不能汇总下一次该调整什么；
- 新玩家没有一屏读懂目标、自动战斗语法和完成条件；
- 四 build 有大量测量证据，没有真人可理解性证据；
- 世界仍主要是灰底文字与纵向按钮，没有空间地图、统一美术、音效或人物连续性；
- local cell map、NPC 关系、剧情闭环与真人试玩仍为零。

## 这一阶段遇到的困难

1. **工程绿色太容易被误读成产品成立。** 2354 条回归能证明旧行为没静默坏，不能证明陌生人知道该做什么。
2. **规划自己腐烂。** `EXEC_PLAN` 还在把早已完成的 S0/S1/S2/S3 写成“现在可开跑”；live roadmap 混入了数百行历史纠错。
3. **集成热区过度集中。** 玩家侧改动都挤在 skeleton 的少数文件里，多 code agent 并行会制造不可归因冲突。
4. **内容多于解释能力。** 继续加 build、装备、遭遇、NPC 框架只会扩大未验证面。
5. **证据载体不等于真实操作。** 现有 gif 可复算，但世界决策 gif 是状态拼接；过去的素材还发生过“最后一拍不在图里”。

## 已采取的方案

- 把 Round 10 唯一产品目标收成一条 10–15 分钟可玩切片；
- 新的二十棒逐项固定 owns、排除面、依赖、负例、验收命令和产物路径；
- 同时只允许一个 code-writing agent，视觉方向、只读审计与隔离 spike 才可并行；
- 第 5/10/15/20 棒做整仓 checkpoint，平时跑窄测，降低重复验证成本；
- 地图、美术、local interior、NPC/storylet、wiki 分层进入，后三者必须带 kill gate；
- 第 20 棒立即启动 Review 11，并保留 3 名彼此独立的真人试玩（至少 2/3 通过）为不可替代的 human gate。

## 阶段产物

- 技术对抗评审：`reports/codex_review_round10.md`；
- 当前路线：`ROADMAP.md`；
- 二十棒执行面：`docs/EXEC_PLAN.md` 顶部 Round 10；
- 非技术进展：`reports/NONTECH_PROGRESS_2026-08-04.md`；
- 工程判断记录：`docs/journal/2026-08-04-the-plan-starts-where-the-player-can-see.md`；
- 当前视觉基线：`reports/shots/x3_world_fresh_no_medicine.png`、
  `reports/shots/an1_world_swap_costs_a_perk_in_frame.png`、`reports/shots/w1_duel_rival_breakdown.png`；
- 既有可复算演示：`reports/demo/battle.gif`、`reports/demo/pursuit.gif`、`reports/demo/world_decisions.gif`。

下一阶段要产的不是另一批状态截图，而是一支真输入从新游戏走到完成态的录屏，以及 4–6 张每张只证明一件事的截图。
