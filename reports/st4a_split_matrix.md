# 矩阵扫描报告 · 九断言参数扫描（C8）

> **ST4a 复测留档（2026-07-11）**：本轮无旋钮改动，唯一变化 = **拆分玩家/敌 loadout**（§8.6，「共用 chen_yu 是
> 模板混杂根源」）。敌方全部改挂新的教众 loadout `npc.qinghe.bailian_thug`（单招 `skill.blade.pudao_kan` 朴刀劈砍
> power 90 + 普攻兜底，无被动心法、无 AoE/寒气/内伤爆发），玩家保留 chen_yu。**顺带完成 ST2/ST3 后的首次矩阵复测**
> （chill 现真减速，但 seed 无 stun/dot 内容故 #4 基线未被侵蚀——见下 #4）。
>
> **对照三轮读数（常量全同：DAMAGE_SCALE_BP=2000 等未动）：**
>
> | 断言 | round1（C8，chen_yu 共用·chill inert） | ST4 baseline 复测（chill 已生效·仍共用） | **ST4a（本轮·拆分后）** | 结论 |
> |---|---|---|---|---|
> | #1 1v6 硬刚胜率 | 0% | 0% | **0%** | 通过（贴 <10%） |
> | #4 每回合受击比 | 3.00× | 3.00× | **3.18×**（2.10/0.66） | 通过（≥3，margin 变大） |
> | #6 被围对照 | 1.22× | 1.22× | **1.30×** | 通过（≥1.20，margin 变大） |
> | naive 1v3 胜率 | 0% | 0% | **0%** | 群殴设计正确（赢 1v3 = 控制 build 成就，归 ST4b） |
> | duel 1v1 胜率 | 76.7% | 77.3% | **100%** | 非断言：rival 改挂弱化教众 kit → 单挑变 trivial（专属 rival/头目 kit 归后续 bestiary session） |
>
> **读数解读**：拆分让敌方逐击更弱（教众 kit 丢了 hero 的横扫 AoE + 寒潭掌内伤爆发 + 铁布衫护盾），故 1v1 分母下降、
> #4/#6 反而更宽裕；1v3/1v6 仍 0% 胜（玩家在清完前先死，控制特效 inert → 无翻盘手段）。**无需调教众 kit**——首选
> 参数（pudao 90 / 无被动）一次过全断言。**round1 报告 `reports/c8_round1_matrix.md` 保留不动**，本文为拆分后新基线。
>
> ---
>
> 多格驱动器：每格 300 场（seed 1 起），覆盖 4/36 格。**断言结论 = 本轮常量下的读数**，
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

## 格覆盖（4/36）

| 格 | scenario | 场次 | win | lose | escape | timeout | 中位回合 | 场均受击 | 每回合受击 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1v1·normal·standoff·kill | `duel_standoff` | 300 | 100.00% | 0.00% | 0.00% | 0.00% | 7 | 4.66 | 0.66 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 9.02 | 2.73 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 4 | 9.02 | 2.10 |
| 1v6·normal·encircle·kill | `encircle_1v6` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 9.98 | 3.33 |

缺格（32）：

- 18 格：master（备战 loadout）内容未建（C9+/status 内容 session）
- 9 格：breakout loadout + escape 遭遇未建（status 内容 session）
- 5 格：normal·kill 缺 scenario（可补 seed 遭遇，暂非断言载体）
- normal·kill 缺格清单：1v1·normal·encircle·kill、1v1·normal·narrow_alley·kill、1v3·normal·narrow_alley·kill、1v6·normal·standoff·kill、1v6·normal·narrow_alley·kill

## 机制断言总览（九条）

| # | 断言 | 适用格 | 判据 | 实测 | 结论 |
|---:|---|---|---|---|---|
| 1 | normal+kill 1v6 硬刚胜率 < 10% | 1v6·normal·kill·defeat（encircle_1v6） | 玩家胜率 < 10% | 0.00%（0/300 胜） | **通过** |
| 2 | normal+breakout+exit escape 率 30–60% | 有 exit·breakout | — | — | **不适用** |
| 3 | master+备战+breakout：win+escape ≥ 70% | master·breakout | — | — | **不适用** |
| 4 | 1v3 对 1v1 每回合受击比 ≥ 3 | 1v3/1v1 同拓扑格对 | 每回合受击(1v3)/每回合受击(1v1) ≥ 3 | standoff：每回合 2.10/0.66 = 3.18×（场均 9.02/4.66 = 1.93×，供参考） | **通过** |
| 5 | 集火捕网手 vs 默认：escape 率差 ≥ 20pp | 两 loadout 变体对照 | — | — | **不适用** |
| 6 | surrounded 回合受击显著更高 | 被围/未围同对阵格对 | 被围/未围每回合受击比 ≥ 1.20（provisional 工作判据） | 1v3·kill：被围(encircle_1v3) 2.73/回合 vs 未围(skirmish_1v3) 2.10/回合 = 1.30× | **通过** |
| 7 | 认真配置 vs 朴素配置：结果差 ≥ 25pp | 两配置对照 | — | — | **不适用** |
| 8 | 技能顺序重排能改变结果 | 重排 loadout 三案例 | — | — | **不适用** |
| 9 | farm 遭遇中位战斗 ≤ N 回合 | defeat·farm（多格） | 各适用格逐一判定 | duel_standoff：中位 7 回合（min 5 / mean 7.04 / max 12）（实测）；encircle_1v3：中位 3 回合（min 3 / mean 3.29 / max 5）（实测）；encircle_1v6：中位 3 回合（min 2 / mean 2.99 / max 3）（实测）；skirmish_1v3：中位 4 回合（min 3 / mean 4.29 / max 7）（实测） | **实测** |

备注：
- **#2**：breakout loadout + escape 遭遇未建（status 内容 session）
- **#3**：master 备战 loadout 未建（C9+/status 内容 session）
- **#4**：口径定案 C8.1 = 每回合受击比（群殴压迫直读，结构上≈攻击者数比）；场均比被战斗时长摊薄（1v1 打满全场挨得多、1v3 速败挨得少）故仅附参考；超线性『被揍得更狠』归 #6 被围断言
- **#5**：需 [优先集火 controller] 与默认目标规则两份 loadout 变体 + escape seed（内容 session）
- **#6**：SPEC 只说「显著更高」——1.20 是第一轮工作判据（非 contract），后续调参轮可复议
- **#7**：需认真配置与 L0 模板朴素配置两份内容对照（内容 session）
- **#8**：需 buff 时序 / 阈值消耗位 / 资源曲线三份重排 loadout 变体（内容 session）

## 结构不变量（三条，跨格聚合）

| # | 不变量 | 实测 | 结论 |
|:-:|---|---|---|
| ① | 扫荡等价性（同 seed 二次 resolve 逐位一致） | 全矩阵 128/128 抽检场 final_state_hash 一致 | **通过** |
| ② | 每个 Action 标注来源（source/row_id + rule_fire） | 全矩阵 16519/16519 decision 事件均带来源与 rule_fire | **通过** |
| ③ | 推演同构性（唯一结算路径，无简化估算器） | 1200 场全经 BattleSim.resolve_with | **通过** |

- 引擎 4.6.2-stable (official) · 生成 2026-07-11T18:50:09 · 全矩阵耗时 19738 ms
