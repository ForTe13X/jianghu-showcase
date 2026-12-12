# 断言 #5 · 锁链手 net + breakout 突围（集火 vs 默认目标规则）留档

> 2026-07-12。Bestiary v1 续棒 = **断言 #5「[优先集火捕网手] vs 默认目标规则：escape 率差 ≥ 20pp」的内容载体 + 度量接线**。机制层 C5/C6（breakout stance 三行、net 禁轻功门）+ ST3（net 收编）+ EscapeModel/`_check_terminal`（escape 胜利）**早已就位**，本 session 只补**内容**（捕网手 kit + breakout+escape 遭遇 + 两玩家变体）与 **`SimAnalysis._cross_assert_5` 度量接线**（此前硬编码 `不适用`）。
> 常量未动（`DAMAGE_SCALE_BP=2000` 等一律沿用）；kit 数值 = 新内容调参，非全局旋钮。矩阵 300 场/格（seed 1），raw 在 `reports/raw/assert5_matrix.*`。

## 做了什么

| 内容 | id | 说明 |
|---|---|---|
| 抛网招 | `skill.net.pao_wang` | 捕网手施 `status.net`（immobilize，禁轻功）：range 1 · power 30 · CD 2 · **duration 2 · chance 10000** · qi 8 |
| 捕网手 kit | `npc.qinghe.bailian_netter` | 抛网 + 朴刀兜底；单位 `roles:[controller]`（`priority_controller` 集火靶）；**hp 80 > 教众 70 · speed 18 > 玩家 15** |
| 玩家 breakout·默认 | `npc.qinghe.chen_yu.breakout` | stance=breakout · 被动护体神功 · 3 招（寒潭掌/破风刀/朴刀）全 `lowest_hp_enemy`（**留着高血捕网手到最后**） |
| 玩家 breakout·集火 | `npc.qinghe.chen_yu.breakout_focus` | **同 kit**，3 招全 `priority_controller`（**先砍倒捕网手**）——与默认变体仅目标规则不同 = 干净 A/B |
| 突围遭遇 ×2 | `encounter.qinghe.encircle_breakout_{default,focus}` | encircle（三面围捕·被围）· objective=escape · 1v3（捕网手 + 2 教众）· 玩家 escape_threshold 1；两遭遇仅玩家 loadout_id 不同 |

**副带**：`skill.{palm.hantan_zhang, blade.pofeng_dao, blade.pudao_kan}` 的 `target_rules_allowed` 各加 `priority_controller`——集火变体让这三招瞄捕网手需要该声明（保持工程约定「slot 目标规则 ∈ 招 allowed 集」）。**非数值/非枚举改动**（该字段运行时未强制、linter 只查 12 规则 registry 成员），既有 loadout 逐槽显式指定目标规则故行为零变。

## 机制：为什么「砍倒捕网手 = 突围」

encircle 三面围捕的两道撤离闸：**pin 门**（`adjacent_enemy_count ≥ 3` 封 flee，C5）× **net 门**（`status.net` 禁轻功，C6/ST3）。所有敌方 zone 均 hop-1 邻接 player_pocket → 初始 pin=3（3 敌全邻接）→ 撤离双封。

- **集火变体**：`priority_controller` 把伤害全砸捕网手（hp 80）→ ~4 回合斩之 → pin 3→2 **且** 网源断 → 撤离门开 → 逃脱。
- **默认变体**：`lowest_hp` 先清教众（hp 70 < 捕网手 80）→ pin 也降，但**捕网手活着 = net 恒封 flee** → 撤离门始终关 → 打成歼灭（win）或被拖死（lose），**极少逃脱**。

关键 = **捕网手 speed 18 > 玩家 15 + chance 10000 + duration 2 = net 无空窗**：net 每回合到期时捕网手（更快）先手重施，玩家（更慢）行动时恒被网 → 默认变体**拿不到任何一个未被网的撤离窗**（除非斩了捕网手，而默认把它留到最后 = 那时已歼灭/已死）。归因直方图证实：默认 300 场 `immobilized`（撤离行被网拦）skip **2176 次**居首。

## 校准轨迹（5 版，只调 kit 内容）

| 版 | 关键改动 | focus escape | default escape | 差 | 诊断 |
|---|---|---:|---:|---:|---|
| v0 | dur 2 · thr 2 · netter speed 12 · hp 90 · chance 90% | 31.3% | 41.7% | **−10pp** | **反了**：教众才是伤害威胁，集火低伤捕网手反而先死；且玩家更快、可钻 net 到期空窗 |
| v1 | dur 2→3 · thr 2→1 | 33.7% | 25.0% | +8.7pp | net 更长但玩家仍钻到期窗（玩家更快先行动） |
| v2 | netter speed 12→18 | 33.0% | 22.3% | +10.7pp | 快捕网手堵住期窗，但 90% chance 的 10% 漏网仍给默认逃脱窗 |
| v3 | dur 3→2 · chance 90%→100% | 34.3% | 7.3% | **+27.0pp** | net 无空窗 → 默认几乎封死；**过线** |
| **v4** | netter hp 90→80（斩得更快，margin 更宽） | **39.0%** | **7.3%** | **+31.7pp** | 定稿 |

**v4 双 seed 复核**：seed 1 = 39.0%/7.3%（+31.7pp）· seed 1000 = 38.3%/8.7%（+29.6pp）→ ~30pp，稳过 20pp 线约 10pp margin。

## 矩阵读数（6/36 覆盖，8 批次）

| 格 | scenario | escape | win | lose | 说明 |
|---|---|---:|---:|---:|---|
| 1v3·normal·encircle·**breakout** | `encircle_breakout_focus` | **39.00%** | 0% | 61% | 集火捕网手（#5 高端 + #2 落 30–60% 带内） |
| 1v3·normal·encircle·**breakout** | `encircle_breakout_default` | **7.33%** | 11.67% | 81.00% | 默认目标规则（#5 低端，被网封死；win/lose 经审查勘误 2026-07-12） |

两 breakout 遭遇同格 key（focus/default 由 `player_focuses_controller` 判别位区分，非格坐标），`_cross_assert_5` 据此配对。

| # | 结论 | 读数 |
|---:|---|---|
| **5** | **通过** | 集火 39.00% − 默认 7.33% = **+31.67pp ≥ 20pp** |
| 1 | 通过 | 1v6 硬刚 0.00% < 10%（逐位不变） |
| 4 | 通过 | standoff 每回合 2.10/0.66 = **3.18×**（与 Bestiary v1 逐位同 → breakout 遭遇未污染 #4） |
| 6 | 通过 | 被围 2.73 / 未围 2.10 = **1.30×**（逐位同） |
| 2 | **未达** | breakout escape 30–60%：**focus 39% 达标 / default 7.33% 未达** → rollup 取未达。default 是 #5 的「被网封死」低端**故意低**，非 #2 基线；#2 的合理载体 = focus 变体（39% 在带内）或后续专建 loadout。**只报数不调参**。 |
| 3/7/8 | 不适用 | 需 master 备战 / 认真vs朴素 / 重排三案例（后续 session） |
| 9 | 实测 | 各 defeat 格中位不变 |

**三不变量**：① **256/256** 抽检 final_state_hash 一致 · ② **46624/46624** decision 带来源+rule_fire · ③ **2400** 场全经 `resolve_with`（②③ 计数较 Bestiary v1 增，因 +2 scenario × 300 场；#4/#6 **比值**逐位不变——它们只配对 kill 格，breakout 遭遇不入）。

## 沿用纪律

- **只加内容 + 度量接线，零全局旋钮**：`DAMAGE_SCALE_BP` 等一律未动；net 的 dur/CD/chance、捕网手 hp/speed、玩家 hp/threshold = 新内容调参（同 ST4b/Bestiary v0/v1）。
- **不碰 #4/#6 载体格**：breakout 遭遇是 encircle·**breakout** 新格，与 #4（skirmish/duel·kill）/#6（encircle vs skirmish·kill）无 stance/对阵重叠 → 逐位不变（矩阵实测确认）。
- **net 只用于 breakout（非 defeat）**：Bestiary v1 定案「defeat 场景 net 惰性」——encircle_1v6 锁链手仍用 cripple；本 session 的 net 落 breakout escape 场景（撤离门真被封），两者不冲突。
- **judge 用判别位而非格坐标**：两变体同拓扑同 stance 撞同格 key，`player_focuses_controller`（loadout 有无显式 `priority_controller` 槽）是干净判别 = 「优先集火捕网手 build」的语义直读，零 schema 改动。
- 新招 `skill.net.pao_wang` 只用已登记 combat tag `control`（不新增 tag 词库）。
