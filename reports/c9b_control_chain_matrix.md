# C9b 实测报告 · 控制链 build（先上 debuff → `target_has_status` 引爆）

> C9a 的 `target_has_status` 条件门第一次有真实用武之地：一套「先花一手上 debuff、再放引爆技」的控制链 build。
> 证明条件门让「等 debuff 上了再引爆」成为**有意义的 build 决策**（相对无脑先放有显著胜率/时长差）。
>
> 全部读数为**首轮定标（provisional）**，同 L-背水 `cap=60` / xuli `attack+280` 惯例，待用户拍；`--sim`/`--matrix` seed=1 runs=300。

## 机制 = 复用条件门 + 复用易伤（对带 debuff 目标高伤）

**最小新增**（同 L-背水/P0-A 精神，能复用就复用）：

- **引爆技 = 复用 `skill.blade.pofeng_dao`**（破风刀，power 90 physical，CD 1）——不新造引爆招，只在 loadout 槽加条件门。
- **易伤引爆 = S4b 既有 vulnerability fold group**（`damage_taken_mod_bp`，已接线）——「对带 debuff 目标高伤」是**既有机制的真实用武**、非新伤害字段：debuff 在目标身上时 detonator ×(1+V)，不带 debuff 时只有 ×1.0 = 打空/低效。
- **新增仅 2 内容文件**：
  - `status.qinghe.pozhao`（罩门洞开）：`damage_taken_mod_bp: 7000`（+70% 承伤，provisional）·`max_stacks 1`·`refresh_duration`。fold_group=vulnerability，因子 10000+7000=17000（×1.7）。
  - `skill.dianxue.pozhao`（洞门指）：单体近战·power 30·CD 2·qi 6·`effects:[damage, apply_status(status.qinghe.pozhao, dur 5, chance 10000)]`——debuff 上手招（复用已登记 tag `armor_break` + dianxue namespace，同 `skill.dianxue.ruodian` 惯例）。

**为何不复用 `status.qinghe.ruodian`（+30%/dur3）**：DPS 推演证 +30%/dur3 会让「引爆的 setup 税」恰好抵消易伤加成（serious ≈ naive）。控制链要**显著**差就需**更长持续**（少 setup 回合）+ **更高易伤**——故新造 pozhao（+70%/dur5）。这是本 build 的核心 provisional 旋钮。

## 条件门 = 决策序列器（引爆技触发率 > 0）

**认真（chain）loadout**：
```
槽 0：pofeng_dao  target=lowest_hp  条件=[target_has_status(status.qinghe.pozhao)]   ← 引爆（易伤开则放）
槽 1：dianxue.pozhao  target=nearest                                                  ← 上 debuff（引爆条件不满足才扫到）
```
**朴素（chain_naive）loadout**：同两招同顺序，**引爆槽无条件门**（无脑先放）。

`--sim chain_duel_serious --seed 1 --runs 1 --keep-events` 逐 decision rule_fire 追踪（引爆槽 pofeng）：

| 回合 | 引爆槽 outcome | reason |
|---:|---|---|
| 1–3 | **skipped** | `condition_false`（罩门未开 → 该槽不放，决策顺位扫下一行去上 debuff） |
| 4–7 | **fired** | `selected`（罩门洞开 → 引爆放行） |

→ **引爆技触发率 > 0**（条件门真放行过）；条件门 skip 时留完整 `condition_false` + `describe(cond)` rule_fire「为什么没放」trace（T2 硬约束）。**决策顺位契约不被绕过**：条件门只判「槽内是否释放」，插在 `_eval_skill_row` 单行求值里，不新造穿越 stance/槽序的特殊路径。

## 认真 vs 朴素（条件门有意义的实证）

**耐久 1v1（favorable cell）** = 陈羽（hp120/atk24）vs 白莲宿卫（hp150/def14，耐久靶）。**同两招同顺序、仅引爆槽条件门有无**：

| seed 窗 | 朴素（无条件门）win | 认真（条件门）win | 差 | 中位回合 |
|---|---:|---:|---:|---:|
| 1..300 | 33.67% | **62.00%** | **+28.33pp** | 朴素 8 / 认真 7 |
| 5000..5299（跨窗稳健） | 29.00% | **58.00%** | **+29.00pp** | — |

**干净隔离**：朴素 build 的引爆槽（无条件门，CD 1 每回合可放）**永久顶掉** debuff 上手槽 → debuff 从不落地 → 引爆全程 ×1.0（打空）。实证 = 把 pozhao 的易伤从 +50% 提到 +70%，**朴素胜率逐位不变（恒 101/300）**——证朴素从不施加 debuff、+28.33pp 差**全部归因于条件门让 debuff 落地并引爆**。认真同时也更快（中位 7 vs 8 回合）。

## §0.5 build 哲学收口问答（必答）

**① 定价通道 = 时序成本 tempo（条件门的自定价）**。控制链要拿易伤引爆，必须**先花一手上 debuff** = 慢一拍、这一手低输出（洞门指 power 30 << 破风刀 power 90）、且这一手若被打断/打死则链断。引爆技**无 debuff 时废/低效**（×1.0 打空）——条件门把「什么时候值得放引爆」编码成布尔门 = 自定价：威力只在「已花 setup 手」后可用。附加定价 = **双槽占用**（引爆 + 上手各占一槽）+ **单体易伤只增伤不增存活**（罩门洞开挂目标身上、只放大你对它的输出，一点不帮你活）。对齐 DP2 §0.5 律 1 明列的「前置条件」定价渠道。

**② 失效格（可观察反制）= 群殴分散 / 速攻局（慢一拍来不及引爆）**。实测 1v3 群殴（3 教众 hp75/atk18，standoff）：

| 对局 | 认真（条件门）win | 朴素 win | 差 | 中位回合 |
|---|---:|---:|---:|---:|
| **耐久 1v1**（favorable） | **62.00%** | 33.67% | **+28.33pp** | 7 |
| **群殴 1v3**（失效格） | **0.00%** | 0.00% | **+0.00pp** | **2** |

同一「认真 vs 朴素」对照在耐久 1v1 给 +28.33pp、在群殴 1v3 归零——**控制链的优势彻底蒸发**：中位 2 回合暴毙，setup 手（先上 debuff）来不及、单体易伤覆不住 3 个分散多敌（罩门洞开 `max_stacks 1` 只开一个目标的门），慢一拍 = 引爆没兑现你已经死了。控制链 build 跨格胜率 **62%(duel)→0%(swarm) = 62pp 摆动 = 绝非全局最优模板**——满足 §15.4 反制格门 form (b)：在该格远低于自身达标阈值（0% << 25%）。这是玻璃大炮 1v6 复利暴毙 / L-背水 1v多群殴的**同族对偶**（爆发向 build 天然弱群殴）。

## §15.4 红线守卫（build 多样性 / Pareto）

**未撞红线**：控制链 build 有干净的可观察反制格（群殴 1v3，0% << favorable 62%）。C9b 不把控制链纳入正式 Pareto 对抗集（`_evaluate_pareto` 需 manifest `pair_id`+`archetype`，本 build **刻意不登记 manifest**——见下「off-matrix 隔离」），Pareto 支配 + 反制格门的正式接线归 **C9c**。本 session 只报数据坐实「有失效格」，无「全格最优」征兆。

## off-matrix 隔离（不占矩阵格、不污染既有断言）

4 个控制链遭遇均 **grade=control → `SimAnalysis.classify_cell` 判 off_matrix**（同 `skirmish_control_1v3` 惯例），且**刻意不登记 validation manifest**（`data/validation/*.json`）：

- **不登记 = 不成为 `_is_rearrange_variant`**（该判据 = `manifest_matrix_role=="off_matrix"`）→ **#8 子检查完全忽略控制链内容**（否则引爆前 debuff 上手招 = `_derive_debuff_timing=="late"`，会抢占 #8 debuff 时序子检查的 late 槽、误判 #8）。
- **引爆/上手两槽均用非默认目标规则**（引爆槽 `lowest_hp_enemy`，1v1 里 ≡ `nearest_enemy` 纯形式）→ `player_config_naive=false` → **不落 #7 的「朴素」槽**（否则 grade=control 的控制链会与同坐标 `1v3·control·standoff·kill` 的 `skirmish_control_1v3` 在 #7 坐标 fallback 里被误配成认真/朴素对——这是 STATUS 已知「坐标碰撞误配」脆弱性在新内容上的复现，本 session 用纯形式 flip 规避，同 L-背水 beishui build 的 config_naive flip 手法）。

## `--matrix` 九断言 + 三不变量（seed=1，runs=300，8/36 格 on-matrix + off-matrix 批次）

| 断言 | 结论 | 关键读数（identity 证：与 C9a 基线一致） |
|---|---|---|
| #1 硬刚 1v6 胜率<10% | **通过** | encircle_1v6 0.00%（逐位不变） |
| #2 breakout escape 30–60% | **通过** | encircle_breakout_baseline 43.33%（逐位不变） |
| #3 master win+escape≥70% | **通过** | 1v3 79.66% / 1v6 78.66%（逐位不变） |
| #4 1v3 对 1v1 每回合受击≥3 | **通过** | standoff 2.10/0.66 = 3.18×（逐位不变） |
| #5 集火捕网手 escape 差≥20pp | **通过** | +31.67pp（逐位不变） |
| #6 被围回合受击显著更高 | **通过** | 1.30×（逐位不变） |
| #7 认真 vs 朴素 ≥25pp | **通过** | beishui_ab +33.66pp / config_ab +38.33pp（**控制链不入 #7**——config_naive=false，identity 零变） |
| #8 技能顺序重排（8a+8b） | **通过** | 资源曲线 1v3 +6.00 / 1v6 +11.00·debuff 时序 +6.00·buff 时序 +51.00pp（**控制链不入 #8**——非 rearrange variant） |
| #9 farm 中位≤N 回合 | 实测 | chain_duel_naive 中位 8 / serious 7；chain_swarm_* 中位 2 |
| 不变量①扫荡等价 | **通过** | 全矩阵 1184/1184 抽检 final_state_hash 一致 |
| 不变量②Action 溯源 | **通过** | 249429/249429 decision 带来源+rule_fire |
| 不变量③推演同构 | **通过** | 11100 场全经 BattleSim.resolve_with |

**identity 零变**：控制链内容 grade=control（off-matrix）+ config_naive=false（不入 #7）+ 无 manifest（不入 #8/Pareto）→ 既有 8 on-matrix 格断言读数与三不变量**逐位不变**，仅新增 4 个 off-matrix 控制链批次。

## provisional 数值清单（待用户拍）

| 内容 | 字段 | 值 | 依据 |
|---|---|---:|---|
| `status.qinghe.pozhao` | `damage_taken_mod_bp` | 7000（+70%） | 使认真在耐久 1v1 从 ~34% 翻到 62%（+28pp 显著），不至碾压（非 +90pp） |
| `status.qinghe.pozhao` | `duration`（施加招定） | 5 | 少 setup 回合（4/5 引爆），盖过引爆前上手手的机会成本 |
| `skill.dianxue.pozhao` | power / CD / qi | 30 / 2 / 6 | 上手招低输出（<< 引爆 90）= tempo 定价；镜像 `dianxue.ruodian` |
| 耐久靶 `bailian_veteran` | hp / def | 150 / 14 | 使朴素 ~34%（苦战），认真 +28pp 翻盘窗口 |

**留给用户的 balance 决策**：控制链的易伤幅度（+70% 是否过强）、失效格严苛度、是否把控制链纳入 C9c 的 build 多样性/Pareto 对抗集（届时须过反制格门）。
