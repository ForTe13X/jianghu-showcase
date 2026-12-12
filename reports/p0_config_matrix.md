# 矩阵扫描报告 · 九断言参数扫描（C8）

> 多格驱动器：每格 300 场（seed 1 起），覆盖 8/36 格。**断言结论 = 本轮常量下的读数**，
> 调参循环每 session 只动一个旋钮（BACKLOG 纪律）；缺格逐条标注缺什么内容。

## 本轮常量（旋钮记录，跨轮对照用）

| 常量 | 值 | 说明 |
|---|---:|---|
| `BattleSim.DAMAGE_SCALE_BP` | 2000 | **← C8 第一轮所调旋钮**（全局伤害系数，10000=不缩放） |
| `BattleSim.BASE_HIT_BP` | 8500 | 基础命中 |
| `BattleSim.EVASION_TO_BP` | 100 | 闪避→命中扣减 |
| `BattleSim.INTERNAL_DEFENSE_DIV` | 2 | 内伤防御减免除数 |
| `BattleSim.MAX_ROUNDS` | 50 | 回合上限（timeout） |
| `BattleSim.ESCAPE_GAIN` | 1 | 每次撤离累积脱离值 |
| `EscapeModel.DEFAULT_ESCAPE_THRESHOLD` | 3 | 脱离阈值默认 |
| `MobModifiers.SURROUND_EVASION_PENALTY_BP` | 2000 | 被围闪避惩罚 |
| `MobModifiers.PINCER_DAMAGE_BONUS_BP` | 5000 | 夹击伤害加成 |
| `MobModifiers.SUPPRESSION_PER_EXTRA_PINNER_BP` | 1000 | 压制每档命中惩罚（封顶 3000） |

## 格覆盖（8/36）

| 格 | scenario | 场次 | win | lose | escape | timeout | 中位回合 | 场均受击 | 每回合受击 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1v1·normal·narrow_alley·kill | `duel_rival` | 300 | 71.33% | 28.66% | 0.00% | 0.00% | 15 | 10.93 | 0.74 |
| 1v1·normal·standoff·kill | `duel_standoff` | 300 | 100.00% | 0.00% | 0.00% | 0.00% | 7 | 4.66 | 0.66 |
| 1v2·normal·standoff·kill | `skirmish_config_naive` | 300 | 15.33% | 84.66% | 0.00% | 0.00% | 6 | 7.64 | 1.22 |
| 1v2·normal·standoff·kill | `skirmish_config_serious` | 300 | 53.66% | 46.33% | 0.00% | 0.00% | 5 | 5.98 | 1.20 |
| 1v3·control·standoff·kill | `skirmish_control_1v3` | 300 | 76.33% | 23.66% | 0.00% | 0.00% | 13 | 5.87 | 0.46 |
| 1v3·master·encircle·breakout | `encircle_breakout_master` | 300 | 0.00% | 20.33% | 79.66% | 0.00% | 12 | 12.31 | 0.96 |
| 1v3·normal·encircle·breakout | `encircle_breakout_baseline` | 300 | 0.00% | 56.66% | 43.33% | 0.00% | 6 | 13.75 | 2.37 |
| 1v3·normal·encircle·breakout | `encircle_breakout_default` | 300 | 11.66% | 81.00% | 7.33% | 0.00% | 7 | 17.82 | 2.26 |
| 1v3·normal·encircle·breakout | `encircle_breakout_focus` | 300 | 0.00% | 61.00% | 39.00% | 0.00% | 6 | 16.60 | 2.60 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 9.02 | 2.73 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 4 | 9.02 | 2.10 |
| 1v6·master·encircle·breakout | `encircle_breakout_1v6_master` | 300 | 0.00% | 21.33% | 78.66% | 0.00% | 16 | 10.11 | 0.69 |
| 1v6·normal·encircle·kill | `encircle_1v6` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 11.66 | 3.88 |

缺格（28）：

- 16 格：master（备战 loadout）内容未建（C9+/status 内容 session）
- 8 格：breakout loadout + escape 遭遇未建（status 内容 session）
- 4 格：normal·kill 缺 scenario（可补 seed 遭遇，暂非断言载体）
- normal·kill 缺格清单：1v1·normal·encircle·kill、1v3·normal·narrow_alley·kill、1v6·normal·standoff·kill、1v6·normal·narrow_alley·kill
- 矩阵外批次：skirmish_config_naive（1v2·normal·standoff·kill）、skirmish_config_serious（1v2·normal·standoff·kill）、skirmish_control_1v3（1v3·control·standoff·kill）

## 机制断言总览（九条）

| # | 断言 | 适用格 | 判据 | 实测 | 结论 |
|---:|---|---|---|---|---|
| 1 | normal+kill 1v6 硬刚胜率 < 10% | 1v6·normal·kill·defeat（encircle_1v6） | 玩家胜率 < 10% | 0.00%（0/300 胜） | **通过** |
| 2 | normal+breakout+exit escape 率 30–60% | 有 exit·非 net·normal·breakout（encircle_breakout_baseline） | escape 率 ∈ [30%,60%] | 43.33%（130/300 脱离） | **通过** |
| 3 | master+备战+breakout：win+escape ≥ 70% | master·breakout（多格） | 各适用格逐一判定 | encircle_breakout_1v6_master：78.66%（win 0.00% + escape 78.66%，300 场）（通过）；encircle_breakout_master：79.66%（win 0.00% + escape 79.66%，300 场）（通过） | **通过** |
| 4 | 1v3 对 1v1 每回合受击比 ≥ 3 | 1v3/1v1 同拓扑格对 | 每回合受击(1v3)/每回合受击(1v1) ≥ 3 | standoff：每回合 2.10/0.66 = 3.18×（场均 9.02/4.66 = 1.93×，供参考） | **通过** |
| 5 | 集火捕网手 vs 默认：escape 率差 ≥ 20pp | 集火/默认 breakout 变体对 | escape(集火) − escape(默认) ≥ 20pp | 1v3·encircle：集火(encircle_breakout_focus) escape 39.00% vs 默认(encircle_breakout_default) escape 7.33% = 差 +31.67pp | **通过** |
| 6 | surrounded 回合受击显著更高 | 被围/未围同对阵格对 | 被围/未围每回合受击比 ≥ 1.20（provisional 工作判据） | 1v3·kill：被围(encircle_1v3) 2.73/回合 vs 未围(skirmish_1v3) 2.10/回合 = 1.30× | **通过** |
| 7 | 认真配置 vs 朴素配置：结果差 ≥ 25pp | 认真/朴素 config 变体对 | objective 达成率(认真) − (朴素 L0) ≥ 25pp | 1v2·standoff·kill·normal：认真(skirmish_config_serious) 达成 53.66% vs 朴素(skirmish_config_naive) 达成 15.33% = 差 +38.33pp | **通过** |
| 8 | 技能顺序重排能改变结果 | 重排 loadout 三案例 | — | — | **不适用** |
| 9 | farm 遭遇中位战斗 ≤ N 回合 | defeat·farm（多格） | 各适用格逐一判定 | duel_rival：中位 15 回合（min 11 / mean 14.75 / max 20）（实测）；duel_standoff：中位 7 回合（min 5 / mean 7.04 / max 12）（实测）；encircle_1v3：中位 3 回合（min 3 / mean 3.29 / max 5）（实测）；encircle_1v6：中位 3 回合（min 3 / mean 3.00 / max 3）（实测）；skirmish_1v3：中位 4 回合（min 3 / mean 4.29 / max 7）（实测）；skirmish_config_naive：中位 6 回合（min 4 / mean 6.22 / max 11）（实测）；skirmish_config_serious：中位 5 回合（min 3 / mean 4.98 / max 9）（实测）；skirmish_control_1v3：中位 13 回合（min 4 / mean 12.51 / max 20）（实测） | **实测** |

备注：
- **#4**：口径定案 C8.1 = 每回合受击比（群殴压迫直读，结构上≈攻击者数比）；场均比被战斗时长摊薄（1v1 打满全场挨得多、1v3 速败挨得少）故仅附参考；超线性『被揍得更狠』归 #6 被围断言
- **#5**：判别 = 玩家 loadout 有无显式 priority_controller 槽；砍倒捕网手断网源 → 撤离门开 → 逃脱率显著升（vision「取胜/脱身靠控制特效」）
- **#6**：SPEC 只说「显著更高」——1.20 是第一轮工作判据（非 contract），后续调参轮可复议
- **#7**：判别 = 玩家 loadout 每槽是否全用 skill 默认目标规则（钉死定义『L0 模板+默认目标规则』）；认真 = 门派 debuff 套装(AoE dot 侵蚀双敌)+玻璃大炮爆发，朴素 = 默认 L0 通用攻击。7b（无全局最优模板）需 L0 模板跑遍矩阵格，递延
- **#8**：需 buff 时序 / 阈值消耗位 / 资源曲线三份重排 loadout 变体（内容 session）

## 结构不变量（三条，跨格聚合）

| # | 不变量 | 实测 | 结论 |
|:-:|---|---|---|
| ① | 扫荡等价性（同 seed 二次 resolve 逐位一致） | 全矩阵 416/416 抽检场 final_state_hash 一致 | **通过** |
| ② | 每个 Action 标注来源（source/row_id + rule_fire） | 全矩阵 76747/76747 decision 事件均带来源与 rule_fire | **通过** |
| ③ | 推演同构性（唯一结算路径，无简化估算器） | 3900 场全经 BattleSim.resolve_with | **通过** |

- 引擎 4.6.2-stable (official) · 生成 2026-07-14T17:50:42 · 全矩阵耗时 54375 ms
