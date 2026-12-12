# C9c 留档 · 控制链纳入 Pareto/build 多样性断言 + 解 #8 抢槽（DP2 §15.4 / §0.5 收口硬门）

> combat_lab C9c。把 C9b 的控制链 build（`chen_yu.chain`，62%(duel)→0%(swarm) = 62pp 摆动）**正式纳入** DP2
> §15.4 的 build 多样性断言 + Pareto 支配检查 + 反制格门，证明它是「有反制、非全局最优」的合格 build；同时**解
> 接入张力**——防控制链的 debuff 上手招抢占 #8 debuff 时序子检查的 late 槽。`--matrix --seed 1 --runs 300`。

## 接入张力与解法（角色解耦门 `rearrange_role`）

控制链要进 Pareto 就必须登记 validation manifest（Pareto 分组需 `pair_id`+`archetype`+`threshold_bp`），且
`matrix_role` 必须为 `off_matrix`（否则 `power_tier=master` 会撞进 4 轴矩阵格污染 #4/#6）。但控制链的 debuff 上手招
`dianxue_pozhao` 落非 0 槽 → `_derive_debuff_timing=="late"`，文件名 `chain` < `debuff` 字典序在前 → 旧 `#8` 参与门
`_is_rearrange_variant`（判据 = `matrix_role=="off_matrix"`）下会**抢占 debuff 时序子检查的 late 槽**、顶掉真
fixture `debuff_timing_late` → 误判 #8。

**解法（精确排除，不弱化断言，同 fix8 纪律）**：把「Pareto 参与」与「#8 时序参与」两个被旧泛门混为一谈的角色
**解耦**。validation_case schema 加显式可选字段 `rearrange_role`（enum `curve`/`timing_debuff`/`timing_buff`）；
`SimAnalysis` 的 `#8` 三子检查改为**只认显式声明了对应 `rearrange_role` 的 fixture**（`_rearrange_role` 取代
`_is_rearrange_variant`）。

- `curve_*`/`debuff_timing_*`/`buff_timing_*`（8 个真 #8 fixture）→ 显式声明 `rearrange_role` → 进 #8。
- `chain_*`/`pareto_*`（Pareto 对抗集）→ 有 `pair_id`+`archetype`（进 Pareto）但**不声明** `rearrange_role`
  → 天然不进 #8。世界遭遇（无 case）/ 在格网格点（`matrix_role=="cell"`）同样无 `rearrange_role` → 更强地排除。

比旧泛门更精确：不再靠「`matrix_role==off_matrix`」的巧合，也不再靠 `DirAccess` 扫描序 + 字典序 first-match
的脆弱性（#7 早已改 pair_id 显式配对、Pareto 用 pair_id+archetype，同「显式声明取代扫描序推断」之因）。

## Pareto 收口硬门读数（新增 `control_chain`）

| 检查 | control_chain 读数 | 结论 |
|---|---|---|
| build 多样性 | 强格 `pair.dp2.chain_duel`(62.00%) − 弱格 `pair.dp2.chain_swarm`(0.00%) = **+62.00pp** ≥ 20pp | **通过**（本 archetype 行） |
| 反制格门 | 反制格 = `pair.dp2.chain_swarm`（`chain_swarm_serious`，0.00% < 预登记阈值 30.00%） | **通过** |
| Pareto 支配检查 | `control_chain` 与三角对抗集（control/elemental/momentum）**无共同 pair_id** → vacuous no-op，既不支配也不被支配 | **通过**（无 build 通吃，未撞 §15.4 红线） |

- **§15.4 红线复核**：控制链有干净失效格（swarm 0%），build 多样性 62pp 摆动坐实「非全局最优」；dominance 无新增
  支配关系 → 未撞「某 build 在全部配对格不差于其他 build」红线。**不停下报告，正常收口。**
- **build 多样性 overall verdict 仍 `未达`**——因**既有 `naive` archetype**（`beishui_ab` 28.00% vs `config_ab`
  15.33% = 12.67pp < 20pp）拖累，**与 C9c 无关、baseline（HEAD=7745bd4）即如此**（`naive` 是 L0 基线，L-背水
  session 给它添了第二个 pair_id 后被 build 多样性门收入判定）。C9c 只 ADD `control_chain` 一行 PASS，不碰 naive
  阈值（禁弱化断言）。见「留待后续」。

## #8 仍通过（控制链未抢槽）——关键行逐字不变

```
| 8 | 技能顺序重排能改变结果（8a 槽序/资源曲线+debuff 时序 + 8b buff 时序；8c blocked） | ... |
  资源曲线·1v3：burst(curve_1v3_burst) 6.00% vs sustain(curve_1v3_sustain) 0.00% = +6.00pp（通过）；
  资源曲线·1v6：burst(curve_1v6_burst) 11.33% vs sustain(curve_1v6_sustain) 0.33% = +11.00pp（通过）；
  debuff 时序：早槽(debuff_timing_early) 6.00% vs 晚槽(debuff_timing_late) 0.00% = +6.00pp（通过）；   ← late 槽仍配真 fixture，未被控制链抢
  buff 时序：早槽(buff_timing_early) 63.66% vs 晚槽(buff_timing_late) 12.66% = +51.00pp（通过） | **通过** |
```

debuff 时序 late 槽仍配对真 fixture `debuff_timing_late`（0.00%），**未被 `chain_*` 的 62% 抢占** → 解耦门生效。

## identity：#1–9 + 三不变量 + 既有 Pareto 逐位不变

对 baseline（HEAD=7745bd4，改动前同 seed/runs）逐行 diff（剥时间戳），**全部差异仅 4 处、全部是 C9c 预期新增**：

1. `chain_duel_serious` 格键 `1v1·control·standoff·kill` → `1v1·master·standoff·kill`（登记 manifest `power_tier=master`
   的必然结果；**胜率读数 62.00%/38.00%、回合、受击逐位不变**）。
2. `chain_swarm_serious` 格键 `1v3·control·standoff·kill` → `1v3·master·standoff·kill`（同上；**0.00%/100.00% 不变**）。
3. build 多样性 ADD 一行 `control_chain … +62.00pp（通过）`——既有 naive/baseline/control/elemental/momentum 五行逐字不变。
4. 反制格门 ADD 一行 `control_chain 的反制格 = chain_swarm …`——既有五行逐字不变。

**零差异项**（diff 无任何行）：九断言 #1–#9（尤其 #8）、三结构不变量（①1184/1184 hash ②249429/249429 decision
③11100 场）、Pareto 支配检查（仍 `desperation 支配 {naive}；glass_cannon 支配 {naive}` → 通过）、其余全部格读数。
既有 8 on-matrix 格、既有 Pareto pareto_boss/swarm 的读数、#7（`beishui_ab +33.66pp` / `config_ab +38.33pp`）均
**未误伤**。

- `power_tier=master` 之选：与既有 Pareto 控制 build（`pareto_*_control` 亦 `power_tier=master`）同惯例，使控制链落
  `*·master·*` 坐标桶、与 `pareto_*_control`（同为 serious）同桶而无 naive 对照 → **不触发 #7 坐标 fallback 配对**
  （若用 `normal` 会撞 `duel_standoff`/`skirmish_1v3` 的 normal 坐标桶、造出伪 #7 对——实测规避）。控制链 stance=kill +
  `matrix_role=off_matrix` 天然不入 #2/#3/#5（breakout）/#4/#6（`on_matrix` 门）。

## 变异验证（回归钉可捕获）

- `test_pareto_control_chain_enters_diversity_and_counter_cell`：控制链进 build 多样性（+62.00pp）+ 反制格门（swarm
  失效格），与三角对抗集共存不倒退。
- `test_matrix_assert8_excludes_pareto_offmatrix_from_timing` + `test_matrix_assert8_pareto_cell_stays_out_of_timing`：
  把 #8 参与门从 `rearrange_role` 退回旧 `matrix_role=="off_matrix"`（删解耦门）→ 两测**红**（off_matrix 诱饵抢 late
  槽 → verdict 翻 `未达`）；解耦门在则绿。世界遭遇/在格网格点两既有排除钉仍绿。

## 门与规模

七门全绿：check_gd 92/0 · check_rng 90/0 · check_lab_boundary 49/0 · check_content **155**/0（+2 chain manifest）·
check_project 10/0 · GUT **1150/1150**（+3 新测：control_chain Pareto + 两解耦门变异钉）· linter self-test 67+21。

## 留待后续

- **既有 `naive` archetype 拖累 build 多样性 overall = 未达**（非 C9c 引入）：`naive` 是 L0 基线，本不该被 build 多样性
  门当作「须自带 20pp 弱格」的研究对象；L-背水 session 给它添第二 pair_id（`beishui_ab`）后落入判定、28%/15%=12.67pp
  判 FAIL。修法（后续 session）：或让 build 多样性/反制格门同 counter_cell 一样对 `archetype=="naive"`/`baseline` 之类
  非研究对象豁免，或复议 naive 是否应有独立 pair_id。**C9c 不碰**（禁弱化阈值 + 不顺手扩 scope）。
- C9d（可选）：扩充条件白名单余 11 项（`self_hp_below`/`target_hp_below`/… 各带 rule_fire 的有界原语）。
