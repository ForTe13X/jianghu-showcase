# 断言 #3 · master 备战 breakout（win+escape ≥ 70%）留档

> 2026-07-12。断言 #3「master build + 备战 loadout（消耗品/情报/拓扑选择权落为 setup 字段）+ 突围方针 → win+escape ≥ 70%」（COMBAT_DESIGN §5.3）。此前 `_eval_assertions` 恒硬编码 NA。**两载体**：① `encircle_breakout_master`（1v3，escape 79.66%）② `encircle_breakout_1v6_master`（1v6，escape 78.66%，**传奇硬实力突围重围**）。补 **grade gate 度量前置 + master 备战内容 + #3 断言实装**，#3 读干净 **通过**。
> 常量未动（`DAMAGE_SCALE_BP=2000` 等全局旋钮一律沿用）；escape_threshold / 备战 buff / 单位 stats / 新内容数值 = 遭遇/内容调参，非全局旋钮。矩阵 300 场/格（seed 1），raw 在 `reports/raw/a3_matrix.*`。

## 做了什么

### ① grade gate 度量前置（#3 开工前必做，对抗审查 F2）

`sim_analysis.gd` 的 #2 单格 gate 与 `_cross_assert_5` 配对过滤原**均不查 grade** → master·breakout 内容一落地就会污染：非 net master 格被 #2 按 [30,60] 带误判（escape 超带 → FAIL 污染 rollup）、net-gated master 格按文件名序挤进 #5 配对。补一行 gate（`grade == "normal"`）：

| 位置 | 改动 |
|---|---|
| #2 单格（`_eval_assertions`） | 三分支：`normal·非net → #2` / `master → NA(判在#3)` / `net-gated → NA(判在#5)`；`ASSERT2_ESCAPE_MIN/MAX_BP` 命名常量 |
| #5 单格 + `_cross_assert_5` 配对 | 加 `grade == "normal"` 过滤（镜像 `_cross_assert_6` 已有的 grade gate） |
| #3 单格（`_eval_assertions`） | 实装：`stance==breakout ∧ has_exit ∧ grade==master → win+escape ≥ ASSERT3_MIN_COMBINED_BP(7000)`；矩阵 rollup 自动上浮 |

补测试缺口（GUT +9）：#2 master→NA、#3 pass/边界/fail/normal→NA/矩阵 rollup、#5「只有 default 变体」NA、#5 忽略 master 格、矩阵 #2 rollup FAIL 传播。

### ② master 备战内容（备战 = 消耗品/情报/拓扑选择权落为 setup 字段）

| 类 | 内容 | 说明 |
|---|---|---|
| 备战 buff（消耗品→setup 字段） | `status.tiaoxi`（运功调息，`stat_mods attack+3/defense+4/evasion+2`，duration -1 永久） | 战前起手 buff，经 `character.statuses` 落为 setup 字段（COMBAT_DESIGN §4「消耗品前移到备战层」）；`tags:[]`（准备态 buff 不属武器/元素/机制域，不改 core tag_registry） |
| master build | `npc.qinghe.chen_yu.master`（`grade: master`·stance breakout·护体神功） | slots = 雷音拳(AoE 眩晕)→破风刀→寒潭掌→朴刀劈；**控制 + 突围** = 眩晕锁敌少挨打、开 pin 后撤离 |
| 备战遭遇 | `encounter.qinghe.encircle_breakout_master`（encircle 1v3·objective escape·**intel_level 3**·escape_threshold 5） | 与 `encircle_breakout_baseline`（#2 载体）**同拓扑同敌（3 教众 hp70）仅换玩家 build + 备战 setup** = master 备战 vs normal 温和的干净对照；`intel_level 3`（情报→setup 字段）、拓扑=encircle（拓扑选择权） |

**为何 escape_threshold 5 而非沿用 baseline 的 2**：threshold 2 时 master 备战读 escape 98.67%（近乎必成，无失手空间）。抬到 5（须坚守 5 撤离回合）→ 玩家暴露更久 → **escape 79.66%（seed 1）/ 85.33%（seed 2000）** = 稳健 ≥70% 且留 ~15–20% 失手（lose）空间（漏怪/内力枯竭翻车，沿用 ST4b「76% 非 100%」taste）。校准只走遭遇侧旋钮，零改全局常量。

## 矩阵读数（8/36 格，300 场/格，seed 1）

| # | 断言 | 载体 | 实测 | 结论 |
|---:|---|---|---|---|
| 1 | 1v6 硬刚胜率 < 10% | encircle_1v6 | 0.00% | 通过 |
| 2 | normal breakout escape 30–60% | encircle_breakout_baseline | **43.33%**（130/300） | 通过 |
| 3 | **master 备战 win+escape ≥ 70%** | **encircle_breakout_master（1v3）+ encircle_breakout_1v6_master（1v6）** | **1v3 79.66% · 1v6 78.66%**（均 win 0 + escape） | **通过** |
| 4 | 1v3/1v1 每回合受击比 ≥ 3 | skirmish/duel | **3.18×**（2.10/0.66） | 通过 |
| 5 | 集火 vs 默认 escape 差 ≥ 20pp | breakout focus/default | **+31.67pp**（39.00% vs 7.33%） | 通过 |
| 6 | 被围回合受击显著更高 | encircle vs skirmish 1v3 | **1.30×**（2.73/2.10） | 通过 |
| 7/8 | 认真vs朴素 / 顺序重排 | — | 内容未建 | 不适用 |
| 9 | farm 中位 ≤ N | 多格 | 3–16 回合 | 实测 |

三不变量：**①352/352**（抽检 final_state_hash 一致）· **②68051/68051**（decision 全标注）· **③3300 场**全经 `BattleSim.resolve_with`。#2/#4/#5/#6 逐位不变（两 master 格靠 grade gate 排除出 #2/#5、与 #4/#6 kill 格不重叠）。

## 1v6 硬实力突围（第二载体，用户 vision）

**发现**：encircle 1v6 breakout **不能靠蛮力**——需 kill 4/6 才把 6 宽 pin 降到撤离阈值以下（PIN_THRESHOLD 3），T1 伤害系数（`DAMAGE_SCALE_BP=2000`）下玩家被 6 人碾死前只杀 ~1 个（hp 230+强 stats 仍 2/300 escape）。用户裁决：**不借地形（narrow_alley 排队）**，1v6 靠**强大硬实力 = build/机制协同**（越战越勇累积战意、暂时封印敌人等 OP 稀有传奇武学）。

**落地（纯内容组合现机制，零 core/执行器/契约/T3 改动）**：

| 类 | 内容 | 机制 |
|---|---|---|
| 封印保命 | `skill.fist.leishen_yin` 雷神印 | AoE `adjacent_all`·`stun chance 10000·dur 3`·CD 2 → 100% 群体眩晕 + dur3≥CD2 近连续锁全场（玩家 speed 17 恒先手，续封覆盖到位）→ 受击降到 0.66/回合 |
| 越战越勇 | `mindlaw.zhanshen_jue` 战神诀 + `status.zhanyi` 战意 | `on_kill` → 叠 `status.zhanyi`（`stat_mods attack+12`·linear ×stacks，最高 +72）+ 护盾 50 → 每杀一人 attack 雪球，加速 thin 4 |
| 备战精英 | `npc.qinghe.chen_yu.legend`（grade=master·breakout）+ 遭遇 `encircle_breakout_1v6_master`（与 #1 `encircle_1v6` **同六敌 roster**：锁链手/弩手/头目 + 3 波教众，仅换 objective=escape + 传奇 build + 备战 stats） |

**为什么这样赢**：雷神印封印 → 玩家近乎不挨打（0.66/回合）→ 熬过 thin 4 的长磨（中位 16 回合）；战神诀越战越勇 → 每杀加攻、雪球加速第 4 杀落地 → 撤离窗开 → 逃脱。**瓶颈是杀速非生存**（封印保命够，但 6 敌偏肉 + 控制拖慢，早期杀速慢）→ 校准落在**玩家 attack**（早期杀速 bootstrap 雪球）。

**校准**（遭遇/内容侧，零全局旋钮）：seal CD 3 破连续覆盖（275 lose）→ 回 CD 2；attack 28→40（78%）→ 44 求跨 seed 稳健。**escape 78.67%（seed1）/ 74.67%（seed2000）/ 77.33%（seed5000）** = 稳健 ≥70% 留 ~22–25% lose 空间。win=0（breakout flee 优先，thin 4 即撤，鲜少打全灭 6）。

**递延（用户 vision 里需新机制、本 session 未做）**：一回合多次攻击（需改执行器决策顺位契约）· 暂时无敌/反弹（需 StatusDef 加伤害免疫/反射语义 + battle_sim 读取）· 完整势/momentum（T3 冻结待议）。见 STATUS「下次建议」。

**逐位不变靠 grade gate + 载体格不重叠**：#3 master 格 = `1v3·master·encircle·breakout`，与 #2（normal 基线）同拓扑同 stance 仅 grade 不同 → grade gate 把它排除出 #2/#5、独判于 #3。#1/#2/#4/#5/#6 逐位同断言 #2 baseline session（invariant 增量纯为新格自身的 +32 抽检/+7720 decision/+300 场，非扰动）。

## 边界（本 session 不做）

- master 其余 16 格（{1v1}×{3 拓扑}×{kill,breakout} + 1v6 其余拓扑 等）仍缺内容——本 session 立 **1v3·encircle·breakout + 1v6·encircle·breakout** 两 #3 载体，词汇/度量已就位，成型后照挂。
- win=0（breakout stance 天然 flee 优先，开 pin 即撤，鲜少打到全灭）——#3 只认 win+escape 合并，escape-dominant 是突围方针的正确形态，非 bug。
- `status.tiaoxi` 仅 stat_mods 定值 buff；备战品的更丰富形态（起手护盾/内力/情报差异化庙算）归后续。
