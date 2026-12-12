# PURSUIT-POLICY-FINITE-HORIZON-1：追捕结果分支的 30 日执法压力审计

> 基线：`main@8432dcc7f810424f32289caa3ba20c23e484a1bc`。本证据只量化
> `crime_law_lab` 已有的 `escape` / `lose` 追捕结算分支，不修改规则、数值、内容或产品循环。

2026-09-11 维护说明：下方源码 SHA 与测试数量是初始候选的历史收据。当前 CLI 在整数转换前增加
signed-int64 范围检查，拒绝越界输入后夹值或回绕成另一个 seed；合法端点、正号与前导零仍可用。
当前目标兼容性与重新运行结果以 [PR #17](https://github.com/ForTe13X/Jianghu/pull/17) 的精确提交记录为准，
不能把历史收据自动计作新提交通过；本报告的有限窗口及产品验收限制保持。

## 结论

在固定 authored crime schedule、seed `1..100`、每 seed `30` 日的窗口内，两个固定结果分支形成了
真实的多轴 tradeoff，不能压成“被擒总是更好”或“逃脱总是更好”的单轴故事：

- 固定 `lose`（被擒）分支把期末 wanted points 总和从 `27340` 降至 `415`，追捕触发/处置总数从
  `566` 降至 `393`；
- 同时，它把期末本地 law heat 总和从 `70500` 抬至 `734000`，30 日 decay-wait AUC 从
  `11200` 增至 `16315`；
- `lose` 的期末档位是 `93 clean / 7 suspect`，`escape` 则是 `100 wanted`。

这些是 `finite_horizon_law_pressure_policy_audit` 的读数。它们不证明长期净亏、经济最优、玩家应选哪条，
也不包含真实战斗结果是如何产生的。

## 固定 fixture 与日内顺序

初态只含 `tile.qinghe.town`、`law_heat=0` 和 canonical wanted state。固定 schedule 使用真实 authored
`CrimeDef`，不是从 skeleton 产品循环采样出来的玩家行为：

| Day | Crime | `wanted_delta` | `law_heat_delta` |
|---:|---|---:|---:|
| 1 | `crime.jailbreak` | +150 | +5000 |
| 3 | `crime.murder` | +100 | +3000 |
| 5 | `crime.robbery` | +50 | +1500 |
| 7 | `crime.murder` | +100 | +3000 |

公开 fixture 中的四个 typed `ClCrimeEvent` 会从同 ID authored `CrimeDef` 重新冻结
`wanted_delta=[150,100,50,100]`。缺少对应定义或 event normalization 失败时直接
`push_error + null`，不会发布与 Ledger 实际消费值不一致的零值快照。

每一日严格按以下顺序执行：

```text
advance current_day
  -> commit 当日 authored crime(s)
  -> ClLawSim.roll_pursuit
  -> 若触发，ClLawSim.resolve_pursuit(state, fixed_policy, tile)
  -> ClLawSim.day_tick
```

因此“先 commit、再 roll、再 resolve、最后 decay”的先后关系是证据的一部分。末步只运行
`ClLawSim.day_tick` 的 wanted decay；本 harness 没有运行 `WorldTick` 的区域 `law_heat` baseline decay。
未来 skeleton/product loop 若采用不同调度，必须另行验证，不能把本曲线直接搬过去。

## 配对协议不是逐事件配对

`escape` 与 `lose` 两臂从相同初态、相同 schedule 和相同 world seed 开始，故是 paired seed。
但第一次触发后的结算会改变 wanted、law heat 与 `last_crime_day`，继而改变后续 chance gate；当 gate
不再掷骰时，`crime` stream 也不消费。两臂之后的追捕日与游标消费会分叉，所以 scope 明确为：

```text
paired_seed_not_event_paired_after_state_divergence
```

下表是两臂各 100 条轨迹的总和，再做 raw `lose − escape`；它不是逐场 pursuit 的配对效应，也没有
置信区间或显著性检验。

## Raw aggregate axes

| Axis（100 seeds × 30 days 的总和） | escape | lose | lose − escape |
|---|---:|---:|---:|
| `rolled_days` | 2490 | 1368 | -1122 |
| `triggered` | 566 | 393 | -173 |
| `resolved` | 566 | 393 | -173 |
| `wanted_points_auc` | 932850 | 214360 | -718490 |
| `law_heat_auc` | 10341500 | 22709000 | +12367500 |
| `decay_wait_auc` | 11200 | 16315 | +5115 |
| `final_wanted_points` | 27340 | 415 | -26925 |
| `final_law_heat` | 70500 | 734000 | +663500 |
| `final_last_crime_day` | 700 | 1343 | +643 |

`triggered == resolved` 在两臂都成立：harness 没留下未结算 intent。AUC 分别是 point-days、
law-heat-basis-point-days 与 wait-days 的 raw sum；不要把不同量纲相加成一个“优劣分”。

## 关键日曲线

`wp/heat/wait` 均为 100 seeds 的当日状态总和；`r/t/x` 是 rolled/triggered/resolved 数量。

| Day | Arm | wp | heat | wait | r/t/x | wanted tiers |
|---:|---|---:|---:|---:|---:|---|
| 1 | escape | 14860 | 472000 | 1000 | 100/14/14 | wanted 100 |
| 1 | lose | 13600 | 486000 | 1000 | 100/14/14 | suspect 14, wanted 86 |
| 3 | escape | 24530 | 706000 | 1000 | 100/17/17 | wanted 100 |
| 3 | lose | 20400 | 754000 | 1000 | 100/18/18 | suspect 7, wanted 93 |
| 5 | escape | 28960 | 742000 | 1000 | 100/45/45 | notorious 19, wanted 81 |
| 5 | lose | 19700 | 847000 | 1000 | 100/44/44 | clean 4, notorious 19, wanted 77 |
| 7 | escape | 38030 | 802500 | 1000 | 100/68/68 | notorious 100 |
| 7 | lose | 20800 | 935000 | 1000 | 100/60/60 | clean 2, notorious 29, wanted 69 |
| 17 | escape | 34660 | 230000 | 0 | 89/16/16 | notorious 100 |
| 17 | lose | 2390 | 751000 | 521 | 29/10/10 | clean 79, wanted 21 |
| 30 | escape | 27340 | 70500 | 0 | 44/1/1 | wanted 100 |
| 30 | lose | 415 | 734000 | 15 | 0/0/0 | clean 93, suspect 7 |

这些方向与已有分支语义一致：`lose` 每次清 `100` wanted、只清 `1000` heat，并把
`last_crime_day` 前推到当前日；`escape` 每次只清 `10` wanted、清 `2000` heat，且不重置 decay grace。
本报告只说三条 raw 轴如何演化，不把“更少追捕”解释成经济收益或产品体验。

## 冻结 receipt 与复现

| 项目 | 结果 |
|---|---|
| Runner SHA-256 | `5aee6583ffd291848834a17a945a9e1f58f3ec3d81e1d1a6f457db7c22418abb` |
| Test SHA-256 | `5ed5589127f345b15672dc4fa2a0955344cb3d7fc1520a7c3edd9ce0fa332f53` |
| JSON SHA-256 | `fdc5648b918dcc65bb2ab3711153457fd6ff3f223e2db2e7848865c793b9231d` |
| JSON 大小 | `120388` bytes |
| CLI A/B | 两次 exit 0；`cmp` exit 0，逐字节相同 |
| 内部重跑 | `rerun_identical=true`；不一致则在 DTO/写盘前 `push_error + null` |
| Godot import / 两文件 direct `--check-only` | 均 exit 0 |
| Full `check_gd.py` | `140` files，0 fail |
| RNG / lab-boundary / content / project gates | `138/0` · `70/0` · `232/0` · `10/0` |
| Docs facts + default | `6` docs，0 mismatch |
| Status freshness | `6` statuses，0 stale |
| Native Windows Python unittest | `321/321`，`32.028s` |
| Focused GUT | `13/13` tests，`233` assertions，0 failing，`0.482s` |
| Full GUT | `69` scripts，`2517/2517` tests，`29704` assertions，0 failing，`155.381s` |
| Full GUT log SHA-256 | `3cf4d4fe6a47a3fab8b0e08eb1356c3c89ae7d3ce5b7fcf73fbd9d06e851d84f` |

```text
python tools/check_gd.py --no-import godot/labs/crime_law_lab/sim/pursuit_policy_audit_runner.gd godot/tests/unit/test_pursuit_policy_audit_runner.gd
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_pursuit_policy_audit_runner -gexit
godot --headless --path godot -s res://labs/crime_law_lab/sim/pursuit_policy_audit_runner.gd -- --pursuit-policy-audit --seed-start 1 --seed-count 100 --days 30 --out <absolute-output.json>
```

Seed 与 RNG cursor 在 JSON 中均是无损 signed-int64 十进制字符串；跨工具消费时不得先转成
JavaScript `number`。其余公开整数 metrics 保持 JSON number，并限制在 `[0, 2^53-1]`：timeline
和 aggregate 采用 checked nonnegative addition，超范围的 `days`、`seed_count` 或 state metric
直接 fail-closed，不把 float64/JavaScript 已舍入的数字写入证据。

## 子 lab 复用入口

- `load_authored_fixture(days)`：加载 typed authored crime defs、固定 events 与 canonical initial state。
- `run_policy(seed, days, policy, events, defs)`：复用单 seed 完整 timeline、summary、cursor 与 state hash。
- `collect_audit(seed_start, seed_count, days)`：复用 paired-seed 两臂、daily curve、per-seed receipt 与 raw delta。
- JSON 可作为 crime-law 规则 drift oracle，或作为未来 skeleton harness 的 law-pressure 子证据；不能替代产品循环。

## No-Go / exclusions

DTO 明确排除：

- `battle_outcome_generation`：每次触发都被强制送入指定结果分支，没有运行战斗；
- `hp_coin_inventory_or_prison_costs`：没有气血、金钱、背包、牢狱时间或机会成本；
- `skeleton_product_loop`：没有 UI、旅行、搜刮、遭遇编排或 save/continue；
- `economy_or_closed_loop_profit`：没有收益、消费、结算或长期闭环；
- `parameter_retuning`：读数不授权改 chance、relief、grace 或 crime 数值；
- `human_or_product_acceptance`：不构成可玩性、平衡性或发布验收。

因此，不得从本报告推出“被抓更划算”“逃跑必亏”“30 日后必然稳定”或任何 economics/product verdict。
要回答这些问题，owner 需在 skeleton 权威循环中加入真实 battle outcome、完整成本与收益、明确 policy、
WorldTick 调度和更长/多窗口 seed 协议；本审计只可作为其中的 crime-law 局部基线。
