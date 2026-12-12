# L-背水实测报告 · 血少攻高连续 hp-派生心法（DP2 §9-3）

> 独立小机制（不需 S0）：玩家 hp 越低、有效 attack 越高（武侠垂死反扑）。**连续 hp-派生版**——
> 每次 `_eff_stat("attack")` 读当前 hp 叠加一个随缺血线性增长的整数加成，靠 `mindlaw.beishui_jue`
> 开局施 `status.beishui` 开启。与玻璃大炮（一次性 self-buff）不同：这是连续项。
>
> 全部读数为**首轮定标（provisional）**，同 `DAMAGE_SCALE_BP` 惯例；`--sim`/`--matrix` seed=1 runs=300。

## 机制 = 定值加性曲线（§8.1）

新增 `StatusDef.low_hp_attack_ramp`（int，identity 0=未激活，非负，**单载体**——攻击方 build 固有特质，
普攻/任意招都吃）。`BattleSim._eff_stat("attack")` 处叠加纯函数 `low_hp_attack_ramp_bonus(hp, hp_max, cap)`：

```
满血(hp>=hp_max) → 0        # 前置条件定价：满血不触发
濒死(hp<=0)      → cap       # 满额（hp<0 也 clamp 到 cap）
中间            → cap*missing_hp/hp_max   # 线性，单次整除 floor，无超越函数（硬约束 #3）
```

**为何合 §8.1（定值加性）**：加成是**加到 attack 属性上的定值整数**（曲线线性、全整数、跨平台位级确定），
**非**对最终 attack 施 bp 乘性（那会被小整数属性取整吃掉——§8.1 拒绝的病灶）。内部虽用缺血比例
`missing/hp_max`，但产物是一个定值整数加数，与 `stat_mods` 的定值加性同族、可复算。

**曲线系数（本 session 选）**：`status.beishui.low_hp_attack_ramp = 60`（cap）。选它的理由——
玩家基础 attack≈24，cap=60 使濒死时 +60（≈2.5×基础）、一场对峙均缺血 ~40–50% → 均摊 +24–30 attack，
恰好把一场势均力敌的 1v1 从劣势翻成优势（+33pp，见下），不至于离谱（非 +90pp 碾压）。schema 上界
`LOW_HP_ATTACK_RAMP_MAX=10000` 仅防溢出、非平衡旋钮。

**S3 snapshot 交互（DP2 §2.2）**：`eff_attack` 在 S3 冻结快照时读一次当前 hp → 同一击内攻击方自身扣血
**不自我放大**（S0-pre 立 snapshot 的原因）；跨回合随缺血累进（垂死反扑）。

## §0.5 build 哲学收口问答（必答）

**① 定价通道 = 前置条件（满血不触发）**。加成只在低血（危险区）生效——满血 = 0 加成（identity）；要拿加成
必须先挨打，而挨打 = 更接近死亡。**自定价**：威力只在危险区可用，天然把玩家推向高风险打法。附加定价 =
**槽位占用**（passive_id 单槽，装背水 = 不装铁布衫/玻璃大炮等）+ **只增伤不增存活**（纯 attack 项，低血=脆，
背水在你最可能暴毙时放大你的输出、却一点不帮你活）。对齐 DP2 §0.5 律 1 明列的「前置条件（背水→满血不触发）」。

**② 失效格（可观察反制）= 1v多群殴（低血=暴毙前伤害未兑现）**。玻璃大炮 1v6 复利暴毙的**对偶**：
低血高攻，但低血 = 脆，被群殴速杀之。实测 1v3 群殴（3 教众 hp75/atk18，standoff）：

| 对局 | 背水(认真) win | 朴素 win | 差 | 中位回合 |
|---|---:|---:|---:|---:|
| **1v1 苦战**（favorable） | **61.66%** | 28.00% | **+33.66pp** | 7–8 |
| **1v3 群殴**（失效格） | **0.00%** | 0.00% | **+0.00pp** | **2** |

同一「认真 vs 朴素」对照在 1v1 给 +33.66pp、在 1v3 群殴归零——**背水的优势彻底蒸发**：中位 2 回合暴毙，
低血 ramp 还没兑现（ramp 只在濒死才接近 cap = 你死的同一回合）你已经死了。背水 build 跨格胜率
62%(duel)→0%(swarm) = 62pp 摆动 = **绝非全局最优模板**。满足 §15.4 反制格门 form (b)：在该格远低于自身
达标阈值（0% << 25%）。（失效格为 report-only 度量，不入矩阵——避免在已被 `bamboo_ambush` 撞坏 #8 的
拥挤 1v3·standoff 坐标上再加 config_naive 内容、扩大坐标碰撞面；原始 `--sim` 留 `reports/raw/beishui_swarm_*`。）

## 反哺断言 #7（认真 vs 朴素 ≥25pp）

**#7 载体** = `pair.dp2.beishui_ab`（validation manifest，off_matrix，1v1 standoff·defeat）。同敌同玩家属性，
**仅换玩家 loadout**（R7 配对同构）：

- 朴素 `beishui_duel_naive` = `chen_yu.naive`（全默认目标规则，无 passive）→ `player_config_naive=true`
- 认真 `beishui_duel_serious` = `chen_yu.beishui`（`passive_id: mindlaw.beishui_jue` + `pudao_kan` 用 `lowest_hp_enemy`）→ `config_naive=false`

**干净隔离**：两 loadout 用**同一组技能**（pofeng_dao + pudao_kan）；1v1 里 `lowest_hp_enemy ≡ nearest_enemy`
（单敌，逐回合选同一目标）——target-rule flip 是**纯形式**满足 `config_naive` 判别位，**背水是唯一实质杠杆**，
+33.66pp 全部归因于背水机制。

| seed 窗 | 朴素 win | 背水 win | 差 |
|---|---:|---:|---:|
| 1..300 | 28.00% | 61.66% | **+33.66pp** ✅ |
| 5000..5299（跨窗稳健） | 25.00% | 59.67% | **+34.67pp** ✅ |

`SimAnalysis._cross_assert_7`（`--matrix`）读数：`pair.dp2.beishui_ab：认真 61.66% vs 朴素 28.00% = 差 +33.66pp`
→ **#7 通过**（与既有 `pair.dp2.config_ab` +38.33pp 并列）。

## `--matrix` 九断言 + 三不变量（seed=1，runs=300，8/36 格，33 批次）

| 断言 | 结论 | 关键读数 |
|---|---|---|
| #1 硬刚 1v6 胜率<10% | **通过** | 逐位不变 |
| #2 breakout escape 30–60% | **通过** | 逐位不变 |
| #3 master win+escape≥70% | **通过** | 逐位不变 |
| #4 1v3 对 1v1 每回合受击≥3 | **通过** | 逐位不变 |
| #5 集火捕网手 escape 差≥20pp | **通过** | 逐位不变 |
| #6 被围回合受击显著更高 | **通过** | 逐位不变 |
| **#7 认真 vs 朴素 ≥25pp** | **通过** | **beishui_ab +33.66pp**（本 session 新增载体）+ config_ab +38.33pp |
| #8 技能顺序重排（8a+8b） | **未达（pre-existing）** | debuff 时序被 `bamboo_ambush`(WT7b 出行遭遇)撞坏——见下 |
| #9 farm 中位≤N 回合 | 实测 | beishui_duel_naive 中位 8 / serious 中位 7 |
| 不变量①扫荡等价 | **通过** | 全矩阵 1056/1056 抽检 final_state_hash 一致 |
| 不变量②Action 溯源 | **通过** | 234841/234841 decision 带来源+rule_fire |
| 不变量③推演同构 | **通过** | 9900 场全经 BattleSim.resolve_with |

**行为零变实证**：clean 基线（本 session 全 stash）与本 session 树的 `--matrix` 逐 scenario diff（剥离 volatile 字段）——
**31 个既有 scenario 逐位相同**，仅新增 2 个 beishui_duel 批次。`low_hp_attack_ramp` identity 0 → 既有内容
（含 crit fold 端点）零扰动，符合「加字段 = 行为零变」纪律。

## #8「未达」= 本 session 前既存回归（非本 session 引入）

`--matrix` #8 的 debuff 时序子检查把 `debuff_timing_early`(6.00%) 配了 `bamboo_ambush`(52.66%) 而非
`debuff_timing_late` → 差 -46.66pp 判未达。根因：`bamboo_ambush`（skeleton_lab **WT7b** commit `bed4972` 加的
出行遭遇模板）玩家 loadout 用 `hantan_zhang`（chill debuff）落槽 1 → `_derive_debuff_timing`=="late"、且字典序
`bamboo` < `debuff` → 抢占 debuff-late 配对槽，是 #7/#8 坐标-fallback 分组的**已知脆弱性**在新内容上的复现。

**证明非本 session 引入**：把本 session 全部改动 `git stash -u` 后跑 clean 树 `--matrix`（31 批次，无 beishui 内容）
→ **#8 同样未达**。本 session 改动 = identity-0 字段（既有内容 bit-identical）+ 1v1 beishui 遭遇（不进 1v3
debuff 分组），provably 不触及 #8 载体。记入 STATUS「下次建议」，本 session 不顺手扩 scope 修它。
