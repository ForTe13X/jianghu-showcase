# 矩阵扫描报告 · 九断言参数扫描（C8）

> **ST4b 控制内容留档（2026-07-11）**：本轮无全局旋钮改动（战斗常量全同 ST4a）。新增 = **控制流 build 内容 +
> 矩阵 grade 轴**：新招 `skill.fist.leiyin_quan`（雷音拳，AoE 群体眩晕 `apply_status status.stun duration 2`）+ 控制 build
> loadout `npc.qinghe.chen_yu.control`（`grade: control`）+ 控制遭遇 `encounter.qinghe.skirmish_control_1v3`（standoff 1v3，
> 与 skirmish_1v3 **同拓扑同敌、仅玩家 build 换控制流**）。`SimAnalysis.classify_cell` 从玩家 loadout 的 `grade` 派生格坐标，
> `on_matrix` 只认 `{normal,master}` → 控制 build 落 **off-matrix 批次**，不污染 #4/#6 的 normal 基线（设计 §5「赢 1v3 =
> 控制 build 成就，不同格不冲突」）。
>
> **vision 验证（用户「多打少取胜靠控制特效，不是硬拼 DPS」）：**
>
> | 1v3·standoff·kill 遭遇 | 玩家 build | 胜率 | 每回合受击 | 中位回合 | 解读 |
> |---|---|---:|---:|---:|---|
> | `skirmish_1v3`（#4 载体） | 朴素 chen_yu | **0.00%** | 2.10 | 4 | 清完前先死（无控制手段=正确群殴设计） |
> | `skirmish_control_1v3`（**ST4b**） | 控制 chen_yu.control | **76.33%** | **0.46** | 13 | 眩晕锁住敌方→少挨打→逐个击破 |
>
> **控制破群殴机制读数**：控制 build 的**每回合受击 0.46 次**（vs 朴素 2.10 次，降 78%）——赢不是靠 DPS 而是靠
> **雷音拳把敌人眩晕跳回合、玩家几乎不挨打**。76% 非 100%（眩晕漏怪 / 内力枯竭时翻车），是「控制流 build 打赢群殴成立」
> 的确证，同时保留失手空间。**朴素 build 同盘 0 胜**做干净 A/B → 差异全归控制机制（GUT `test_control_build_wins_1v3_nonzero`
> / `test_naive_build_still_loses_1v3` 守卫）。
>
> **对照 ST4a（常量全同，#1/#4/#6 逐位不变）**：控制 cell 是 off-matrix 新批次，**不入 36 格、不动任何 on-matrix 断言**——
> #4 仍 3.18×（skirmish_1v3 grade=normal，控制 cell grade=control 被 `_find_cell` 的 normal 过滤排除）· #6 仍 1.30× · #1 仍 0%。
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
| 1v3·control·standoff·kill | `skirmish_control_1v3` | 300 | 76.33% | 23.66% | 0.00% | 0.00% | 13 | 5.87 | 0.46 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 9.02 | 2.73 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 4 | 9.02 | 2.10 |
| 1v6·normal·encircle·kill | `encircle_1v6` | 300 | 0.00% | 100.00% | 0.00% | 0.00% | 3 | 9.98 | 3.33 |

缺格（32）：

- 18 格：master（备战 loadout）内容未建（C9+/status 内容 session）
- 9 格：breakout loadout + escape 遭遇未建（status 内容 session）
- 5 格：normal·kill 缺 scenario（可补 seed 遭遇，暂非断言载体）
- normal·kill 缺格清单：1v1·normal·encircle·kill、1v1·normal·narrow_alley·kill、1v3·normal·narrow_alley·kill、1v6·normal·standoff·kill、1v6·normal·narrow_alley·kill
- 矩阵外批次：skirmish_control_1v3（1v3·control·standoff·kill）← **ST4b 控制 build，off-matrix 不占格**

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
| 9 | farm 遭遇中位战斗 ≤ N 回合 | defeat·farm（多格） | 各适用格逐一判定 | duel_standoff：中位 7 回合（min 5 / mean 7.04 / max 12）（实测）；encircle_1v3：中位 3 回合（min 3 / mean 3.29 / max 5）（实测）；encircle_1v6：中位 3 回合（min 2 / mean 2.99 / max 3）（实测）；skirmish_1v3：中位 4 回合（min 3 / mean 4.29 / max 7）（实测）；skirmish_control_1v3：中位 13 回合（min 4 / mean 12.51 / max 20）（实测） | **实测** |

备注：
- **#2**：breakout loadout + escape 遭遇未建（status 内容 session）
- **#3**：master 备战 loadout 未建（C9+/status 内容 session）
- **#4**：口径定案 C8.1 = 每回合受击比（群殴压迫直读，结构上≈攻击者数比）；场均比被战斗时长摊薄（1v1 打满全场挨得多、1v3 速败挨得少）故仅附参考；超线性『被揍得更狠』归 #6 被围断言。**控制 cell（grade=control）off-matrix，不入 #4 分母**
- **#5**：需 [优先集火 controller] 与默认目标规则两份 loadout 变体 + escape seed（内容 session）
- **#6**：SPEC 只说「显著更高」——1.20 是第一轮工作判据（非 contract），后续调参轮可复议
- **#7**：需认真配置与 L0 模板朴素配置两份内容对照（内容 session）
- **#8**：需 buff 时序 / 阈值消耗位 / 资源曲线三份重排 loadout 变体（内容 session）
- **#9**：控制 build 中位 13 回合（靠续命磨杀）显著长于朴素速败 3–4 回合——控制流「拖时间换歼灭」的直读

## 结构不变量（三条，跨格聚合）

| # | 不变量 | 实测 | 结论 |
|:-:|---|---|---|
| ① | 扫荡等价性（同 seed 二次 resolve 逐位一致） | 全矩阵 160/160 抽检场 final_state_hash 一致 | **通过** |
| ② | 每个 Action 标注来源（source/row_id + rule_fire） | 全矩阵 22521/22521 decision 事件均带来源与 rule_fire | **通过** |
| ③ | 推演同构性（唯一结算路径，无简化估算器） | 1500 场全经 BattleSim.resolve_with | **通过** |

- 引擎 4.6.2-stable (official) · 生成 2026-07-11T19:38:57 · 全矩阵耗时 14237 ms
