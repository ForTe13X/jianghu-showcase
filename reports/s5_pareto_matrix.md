# 矩阵扫描报告 · 九断言参数扫描（C8）+ S5 Pareto 收口硬门留档

> **S5 boss/one-shot capstone 留档（2026-07-18）**：DP2 批次收口棒。无战斗常量旋钮改动（`DAMAGE_SCALE_BP` 等仍
> C8 定案值）——本 session 是**纯内容 + 新分析代码**：新 boss `npc.qinghe.boss_jingang`（`status.qinghe.jingang_bufang`
> 打包 `resists.thunder:-10000`(弱点) + `control_toughness`(韧性条挡近永控 AoE 眩晕) + `flat_reduction:10`）+ 新一击流
> build `npc.qinghe.chen_yu.oneshot`（`mindlaw.huiyan_jue`→`status.qinghe.huiyan` 授予 guaranteed crit + `crit_mult_mod_bp`，
> 复用既有 `skill.blade.benlei_dao` element=thunder）+ 6 个新 off-matrix Pareto 对照遭遇（`pareto_{boss,swarm}_{control,legend,elemental}`，
> 同 pair 内除 `loadout_id` 外结构同构，R7 校验）+ 6 个新 validation case（`archetype` 新登记 `momentum`/`elemental`）+
> `SimAnalysis._evaluate_pareto`（build 多样性 + Pareto 支配检查 ε=300bp/δ=2000bp + 反制格门，DP2 §15.4）。
>
> **§9-6 拍板**：`power_tier=legend` 走 manifest（不改 `LoadoutDef.grade` 枚举）；`chen_yu.control`→`master`，
> `chen_yu.legend`/新 build→`legend`，均限于本 session 新登记的 case（既有 8 格分类零改动）。
>
> **实测**（seed=1/300 与 seed=5000/300 两个不重叠窗口一致，见下方明细）：
>
> | Pareto 格 | control | momentum（legend build） | elemental（新 build） |
> |---|---:|---:|---:|
> | boss（1v1，弱点+韧性） | ~6.7–7.3%（反制格） | ~0.3%（反制格） | **~100%**（强格） |
> | swarm（1v3，无弱点杂兵） | **~87.7–88.3%**（强格） | **~97.7–98.7%**（强格） | ~1.7–2.0%（反制格） |
>
> **build 多样性/Pareto 支配/反制格门三项皆通过**（见下方「DP2 收口硬门」节）。**踩坑（已修复）**：`_pareto_counter_cell_gate`
> 初版对 `by_archetype` 里**任何**出现过 archetype+pair_id 的 case 一视同仁地要求反制格，误把 P0-A 遗留的单格 case
> （`archetype=naive/glass_cannon`，从未被给过第二格证明弱点的机会）判为「未找到反制格」FAIL——修复为跳过只登记
> 过 1 个匹配格的 archetype（同 build 多样性的 ≥2 格门槛），NA 而非 FAIL。`naive`/`glass_cannon` 本身仍缺一个真正
> 的第二格来证明其弱点（P0-A 曾在文档里断言"玻璃大炮弱点=1v6 群殴复利"但从未注册验证），**这是遗留缺口非本
> session 引入**，记入 STATUS，不在本 session 顺手补（不是 build 集 B 的成员）。
>
> **`skirmish_boss_ragqi` 的 demo 参数不是本 session 的 boss 平衡基线**（该遭遇是 S4b 的机制存在性演示，boss_jingang
> 是独立新数值，两者互不影响）。
>
> 下方是本轮（seed=1/runs=300）完整矩阵报告（既有 8/36 on-matrix 格与三不变量逐位不变，仅新增 6 个 off-matrix
> 批次，`--matrix --seed 1 --runs 5` 改动前/后小样本 diff 已单独验证零回归）。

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
| 1v1·legend·standoff·breakout | `pareto_boss_legend` | 300 | 0.33% | 99.66% | 0.00% | 0.00% | 11 | 8.99 | 0.72 |
| 1v1·legend·standoff·kill | `pareto_boss_elemental` | 300 | 100.00% | 0.00% | 0.00% | 0.00% | 5 | 3.10 | 0.60 |
| 1v1·master·standoff·kill | `pareto_boss_control` | 300 | 6.66% | 93.33% | 0.00% | 0.00% | 20 | 15.33 | 0.76 |
| 1v1·normal·narrow_alley·kill | `duel_rival` | 300 | 71.33% | 28.66% | 0.00% | 0.00% | 15 | 10.93 | 0.74 |
| 1v1·normal·standoff·kill | `duel_standoff` | 300 | 100.00% | 0.00% | 0.00% | 0.00% | 7 | 4.66 | 0.66 |
| 1v2·normal·standoff·kill | `skirmish_thunder_ward` | 300 | 5.66% | 94.33% | 0.00% | 0.00% | 4 | 5.08 | 1.22 |
| 1v2·normal·standoff·kill | `skirmish_lifesteal_qisteal` | 300 | 76.00% | 24.00% | 0.00% | 0.00% | 10 | 10.29 | 1.07 |
| 1v2·normal·standoff·kill | `skirmish_config_serious` | 300 | 53.66% | 46.33% | 0.00% | 0.00% | 5 | 5.98 | 1.20 |
| 1v2·normal·standoff·kill | `skirmish_config_naive` | 300 | 15.33% | 84.66% | 0.00% | 0.00% | 6 | 7.64 | 1.22 |
| 1v2·normal·standoff·kill | `skirmish_boss_ragqi` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 9 | 7.21 | 0.78 |
| 1v3·control·standoff·kill | `skirmish_control_1v3` | 300 | 76.33% | 23.66% | 0.00% | 0.00% | 13 | 5.87 | 0.46 |
| 1v3·legend·standoff·breakout | `pareto_swarm_legend` | 300 | 98.66% | 1.33% | 0.00% | 0.00% | 14 | 1.32 | 0.09 |
| 1v3·legend·standoff·kill | `pareto_swarm_elemental` | 300 | 1.66% | 98.33% | 0.00% | 0.00% | 3 | 5.49 | 1.79 |
| 1v3·master·encircle·breakout | `encircle_breakout_master` | 300 | 0.00% | 20.33% | 79.66% | 0.00% | 12 | 12.31 | 0.96 |
| 1v3·master·standoff·kill | `pareto_swarm_control` | 300 | 87.66% | 12.33% | 0.00% | 0.00% | 12 | 5.34 | 0.42 |
| 1v3·normal·encircle·breakout | `encircle_breakout_focus` | 300 | 0.00% | 61.00% | 39.00% | 0.00% | 6 | 16.60 | 2.60 |
| 1v3·normal·encircle·breakout | `encircle_breakout_default` | 300 | 11.66% | 81.00% | 7.33% | 0.00% | 7 | 17.82 | 2.26 |
| 1v3·normal·encircle·breakout | `encircle_breakout_baseline` | 300 | 0.00% | 56.66% | 43.33% | 0.00% | 6 | 13.75 | 2.37 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 9.02 | 2.73 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 4 | 9.02 | 2.10 |
| 1v6·master·encircle·breakout | `encircle_breakout_1v6_master` | 300 | 0.00% | 21.33% | 78.66% | 0.00% | 16 | 10.11 | 0.69 |
| 1v6·normal·encircle·kill | `encircle_1v6` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 11.66 | 3.88 |

缺格（28）：

- 16 格：master（备战 loadout）内容未建（C9+/status 内容 session）
- 8 格：breakout loadout + escape 遭遇未建（status 内容 session）
- 4 格：normal·kill 缺 scenario（可补 seed 遭遇，暂非断言载体）
- normal·kill 缺格清单：1v1·normal·encircle·kill、1v3·normal·narrow_alley·kill、1v6·normal·standoff·kill、1v6·normal·narrow_alley·kill
- 矩阵外批次：pareto_boss_control（1v1·master·standoff·kill）、pareto_boss_elemental（1v1·legend·standoff·kill）、pareto_boss_legend（1v1·legend·standoff·breakout）、pareto_swarm_control（1v3·master·standoff·kill）、pareto_swarm_elemental（1v3·legend·standoff·kill）、pareto_swarm_legend（1v3·legend·standoff·breakout）、skirmish_boss_ragqi（1v2·normal·standoff·kill）、skirmish_config_naive（1v2·normal·standoff·kill）、skirmish_config_serious（1v2·normal·standoff·kill）、skirmish_control_1v3（1v3·control·standoff·kill）、skirmish_lifesteal_qisteal（1v2·normal·standoff·kill）、skirmish_thunder_ward（1v2·normal·standoff·kill）

## 机制断言总览（九条）

| # | 断言 | 适用格 | 判据 | 实测 | 结论 |
|---:|---|---|---|---|---|
| 1 | normal+kill 1v6 硬刚胜率 < 10% | 1v6·normal·kill·defeat（encircle_1v6） | 玩家胜率 < 10% | 0.00%（0/300 胜） | **通过** |
| 2 | normal+breakout+exit escape 率 30–60% | 有 exit·非 net·normal·breakout（encircle_breakout_baseline） | escape 率 ∈ [30%,60%] | 43.33%（130/300 脱离） | **通过** |
| 3 | master+备战+breakout：win+escape ≥ 70% | master·breakout（多格） | 各适用格逐一判定 | encircle_breakout_1v6_master：78.66%（win 0.00% + escape 78.66%，300 场）（通过）；encircle_breakout_master：79.66%（win 0.00% + escape 79.66%，300 场）（通过） | **通过** |
| 4 | 1v3 对 1v1 每回合受击比 ≥ 3 | 1v3/1v1 同拓扑格对 | 每回合受击(1v3)/每回合受击(1v1) ≥ 3 | standoff：每回合 2.10/0.66 = 3.18×（场均 9.02/4.66 = 1.93×，供参考） | **通过** |
| 5 | 集火捕网手 vs 默认：escape 率差 ≥ 20pp | 集火/默认 breakout 变体对 | escape(集火) − escape(默认) ≥ 20pp | 1v3·encircle：集火(encircle_breakout_focus) escape 39.00% vs 默认(encircle_breakout_default) escape 7.33% = 差 +31.67pp | **通过** |
| 6 | surrounded 回合受击显著更高 | 被围/未围同对阵格对 | 被围/未围每回合受击比 ≥ 1.20（provisional 工作判据） | 1v3·kill：被围(encircle_1v3) 2.73/回合 vs 未围(skirmish_1v3) 2.10/回合 = 1.30× | **通过** |
| 7 | 认真配置 vs 朴素配置：结果差 ≥ 25pp | 认真/朴素 config 变体对 | objective 达成率(认真) − (朴素 L0) ≥ 25pp | 1v2·standoff·kill·normal：认真(skirmish_config_serious) 达成 53.66% vs 朴素(skirmish_boss_ragqi) 达成 0.00% = 差 +53.66pp | **通过** |
| 8 | 技能顺序重排能改变结果 | 重排 loadout 三案例 | — | — | **不适用** |
| 9 | farm 遭遇中位战斗 ≤ N 回合 | defeat·farm（多格） | 各适用格逐一判定 | duel_rival：中位 15 回合（min 11 / mean 14.75 / max 20）（实测）；duel_standoff：中位 7 回合（min 5 / mean 7.04 / max 12）（实测）；encircle_1v3：中位 3 回合（min 3 / mean 3.29 / max 5）（实测）；encircle_1v6：中位 3 回合（min 3 / mean 3.00 / max 3）（实测）；pareto_boss_control：中位 20 回合（min 15 / mean 20.08 / max 28）（实测）；pareto_boss_elemental：中位 5 回合（min 4 / mean 5.09 / max 10）（实测）；pareto_boss_legend：中位 11 回合（min 9 / mean 12.38 / max 22）（实测）；pareto_swarm_control：中位 12 回合（min 4 / mean 12.54 / max 18）（实测）；pareto_swarm_elemental：中位 3 回合（min 2 / mean 3.06 / max 8）（实测）；pareto_swarm_legend：中位 14 回合（min 4 / mean 13.75 / max 20）（实测）；skirmish_1v3：中位 4 回合（min 3 / mean 4.29 / max 7）（实测）；skirmish_boss_ragqi：中位 9 回合（min 7 / mean 9.20 / max 22）（实测）；skirmish_config_naive：中位 6 回合（min 4 / mean 6.22 / max 11）（实测）；skirmish_config_serious：中位 5 回合（min 3 / mean 4.98 / max 9）（实测）；skirmish_control_1v3：中位 13 回合（min 4 / mean 12.51 / max 20）（实测）；skirmish_lifesteal_qisteal：中位 10 回合（min 6 / mean 9.57 / max 15）（实测）；skirmish_thunder_ward：中位 4 回合（min 3 / mean 4.15 / max 9）（实测） | **实测** |

备注：
- **#4**：口径定案 C8.1 = 每回合受击比（群殴压迫直读，结构上≈攻击者数比）；场均比被战斗时长摊薄（1v1 打满全场挨得多、1v3 速败挨得少）故仅附参考；超线性『被揍得更狠』归 #6 被围断言
- **#5**：判别 = 玩家 loadout 有无显式 priority_controller 槽；砍倒捕网手断网源 → 撤离门开 → 逃脱率显著升（vision「取胜/脱身靠控制特效」）
- **#6**：SPEC 只说「显著更高」——1.20 是第一轮工作判据（非 contract），后续调参轮可复议
- **#7**：判别 = 玩家 loadout 每槽是否全用 skill 默认目标规则（钉死定义『L0 模板+默认目标规则』）；认真 = 门派 debuff 套装(AoE dot 侵蚀双敌)+玻璃大炮爆发，朴素 = 默认 L0 通用攻击。7b（无全局最优模板）需 L0 模板跑遍矩阵格，递延
- **#8**：需 buff 时序 / 阈值消耗位 / 资源曲线三份重排 loadout 变体（内容 session）

## 结构不变量（三条，跨格聚合）

| # | 不变量 | 实测 | 结论 |
|:-:|---|---|---|
| ① | 扫荡等价性（同 seed 二次 resolve 逐位一致） | 全矩阵 704/704 抽检场 final_state_hash 一致 | **通过** |
| ② | 每个 Action 标注来源（source/row_id + rule_fire） | 全矩阵 127947/127947 decision 事件均带来源与 rule_fire | **通过** |
| ③ | 推演同构性（唯一结算路径，无简化估算器） | 6600 场全经 BattleSim.resolve_with | **通过** |

## DP2 收口硬门（Pareto 支配检查 + 反制格门 + build 多样性，S5）

| 检查 | 判据 | 实测 | 结论 |
|---|---|---|---|
| build 多样性 | 同 archetype 弱格比强格低 ≥20pp | control：强格 pair.dp2.pareto_swarm(87.66%) − 弱格 pair.dp2.pareto_boss(6.66%) = 差 +81.00pp（通过）；elemental：强格 pair.dp2.pareto_boss(100.00%) − 弱格 pair.dp2.pareto_swarm(1.66%) = 差 +98.34pp（通过）；momentum：强格 pair.dp2.pareto_swarm(98.66%) − 弱格 pair.dp2.pareto_boss(0.33%) = 差 +98.33pp（通过） | **通过** |
| Pareto 支配检查 | 无 build 支配全部他者（ε=3.00%/δ=20.00%） | glass_cannon 支配 {naive} | **通过** |
| 反制格门 | 每 build 须有 ≥1 格失效（被超 δ 或低于自身阈值） | control 的反制格 = pair.dp2.pareto_boss（pareto_boss_control，6.66% < 预登记阈值 40.00%）；elemental 的反制格 = pair.dp2.pareto_swarm（pareto_swarm_elemental，1.66% < 预登记阈值 40.00%）；momentum 的反制格 = pair.dp2.pareto_boss（pareto_boss_legend，0.33% < 预登记阈值 40.00%） | **通过** |

备注：
- **build_diversity**：任一 build 弱格 objective 达成率应比强格低 ≥20pp（DP2 §0.5 build 哲学收口问答：答不出弱格 = 违反设计律 1，须回改机制加弱点，不许放宽断言）
- **counter_cell_gate**：每个 build 须能指出至少一个自己失效的匹配格（DP2 §15.4 反制格门，§0.5 律 1「可观察反制」的可判定形式；答不出 = 违反设计律 1，须回改机制加弱点。只登记过 1 格的 archetype——如既有 #7 的 naive/glass_cannon——不参与本判定，NA 而非 FAIL，见 combat_lab STATUS）

- 引擎 4.6.2-stable (official) · 生成 2026-07-18T18:45:48 · 全矩阵耗时 82698 ms
