# 矩阵扫描报告 · 九断言参数扫描（C8）

> # ⚠️ 头注（X5C 补，2026-07-29）：**下面第 66 行「不变量 ③ = 通过」那一格，当时不是判出来的。**
>
> 原文：
>
> > | ③ | 推演同构性（唯一结算路径，无简化估算器） | 1200 场全经 BattleSim.resolve_with | **通过** |
>
> 那一格的「通过」在生成它的代码里是**字面量**（`sim_analysis.gd` 里 `"verdict": V_PASS`，无任何条件），
> 「实测」列的 1200 也不是对「全经 resolve_with」的核验，而是 `agg["effective"]`（非错误场数）的复述。
> 换句话说：**没有任何输入能让这一格显示成别的字**——它与同表①②（`identical == checked`、
> `unannotated == 0`，两条都能判 FAIL）并排显示成一模一样的「通过」，读报告的人分不出哪一行被检查过。
> 病历见 [`reports/x5_overclaim_audit.md`](x5_overclaim_audit.md) M9。
>
> **它当时大概率是真的**（这一轮的驱动器确实只调 `resolve_with`），但那是「碰巧成立」不是「验过成立」；
> 而标题里「唯一结算路径、无简化估算器」是**全工程**的主张，本批次一个旁路也没去查。
>
> **2026-07-29 起这一行改成了两道真判据的合取**（源码门：结算入口面钉死 CONTRACT §核心入口 三条 +
> 全部汇入 `_resolve_core` + combat_lab 内无旁路 `BattleSim.` 调用；报告指纹：每份报告的 schema/键集/
> 自洽 `final_state_hash` 都得是 `BattleSim._build_report` 的产物），**且渲染器现在会把「它守不住什么」
> 一并印进报告**。变异实跑：往 `battle_sim.gd` 加一个不汇入 `_resolve_core` 的 `resolve_fast` → 红；
> 往 `sim_runner.gd` 加一句 `BattleSim.resolve_probe` 旁路 → 红；让 harness 吞掉报告的一个键
> → 同一条命令产出的 ③ 变成「3/6 场带指纹 · **未达**」。
>
> **本页其余读数不受影响**（①②与九断言的判据当时就是实测的）。本页是 2026-07-11 的历史留档，
> **不重跑、不改数**——今天的树早已多出十几个 scenario，重跑等于换一份别的报告。要看新口径下的 ③ 长什么样，
> 跑一次 `--sim` 或 `--matrix` 即可。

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
| 1v1·normal·standoff·kill | `duel_standoff` | 300 | 76.66% | 23.33% | 0.00% | 0.00% | 13 | 9.78 | 0.72 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 8.24 | 2.64 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 4 | 9.22 | 2.16 |
| 1v6·normal·encircle·kill | `encircle_1v6` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 2 | 9.26 | 3.76 |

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
| 4 | 1v3 对 1v1 每回合受击比 ≥ 3 | 1v3/1v1 同拓扑格对 | 每回合受击(1v3)/每回合受击(1v1) ≥ 3 | standoff：每回合 2.16/0.72 = 3.00×（场均 9.22/9.78 = 0.94×，供参考） | **通过** |
| 5 | 集火捕网手 vs 默认：escape 率差 ≥ 20pp | 两 loadout 变体对照 | — | — | **不适用** |
| 6 | surrounded 回合受击显著更高 | 被围/未围同对阵格对 | 被围/未围每回合受击比 ≥ 1.20（provisional 工作判据） | 1v3·kill：被围(encircle_1v3) 2.64/回合 vs 未围(skirmish_1v3) 2.16/回合 = 1.22× | **通过** |
| 7 | 认真配置 vs 朴素配置：结果差 ≥ 25pp | 两配置对照 | — | — | **不适用** |
| 8 | 技能顺序重排能改变结果 | 重排 loadout 三案例 | — | — | **不适用** |
| 9 | farm 遭遇中位战斗 ≤ N 回合 | defeat·farm（多格） | 各适用格逐一判定 | duel_standoff：中位 13 回合（min 11 / mean 13.41 / max 19）（实测）；encircle_1v3：中位 3 回合（min 3 / mean 3.12 / max 5）（实测）；encircle_1v6：中位 2 回合（min 2 / mean 2.46 / max 3）（实测）；skirmish_1v3：中位 4 回合（min 3 / mean 4.27 / max 6）（实测） | **实测** |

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
| ② | 每个 Action 标注来源（source/row_id + rule_fire） | 全矩阵 19792/19792 decision 事件均带来源与 rule_fire | **通过** |
| ③ | 推演同构性（唯一结算路径，无简化估算器） | ~~1200 场全经 BattleSim.resolve_with~~ 🔴 见头注：这一格的「通过」是字面量，1200 是非错误场数的复述，不是核验结果 | ~~**通过**~~ → **未判定（本页无证据）** |

- 引擎 4.6.2-stable (official) · 生成 2026-07-11T13:42:19 · 全矩阵耗时 14313 ms
