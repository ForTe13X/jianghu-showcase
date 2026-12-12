# S0 双跑等价证明（Damage Pipeline v2 · §14）

> 自动产物，`equiv_runner.gd` 生成。设计权威 `docs/design/DAMAGE_PIPELINE_V2_DESIGN.md` §14。

## 判定：**PASS —— canonical path 相对 legacy path 行为零变**

| 项 | 值 |
|---|---|
| 路径 A（基线） | `legacy` |
| 路径 B（被证） | `canonical` |
| corpus | 13 scenario × seed 1..64 = **832 场对拍**（×2 路径 = 1664 次 resolve） |
| 三件全同 | **832/832** |
| 耗时 | 21831 ms |
| engine | 4.6.2-stable (official) |
| 生成时间 | 2026-07-16T12:07:05 |

## 比三件（缺一不可）

| # | 件 | 证明了什么 | 为什么不能省 |
|---|---|---|---|
| 1 | 稳定事件投影 | 逐事件、逐旧字段逐位相同 | 六断言是统计聚合——不同事件序列可得相同胜率 |
| 2 | 终态 hash | `StateHash.of(final_state)` 相同 | 事件相同不蕴含 state 落账相同 |
| 3 | **battle 流 cursor** | 掷骰次数与顺序完全一致 | **唯一**能证明「没多消耗一格 RNG」的量；终态巧合相同完全可能 |

投影排除表（铁则 7 的新增解释层，不是行为变化）：`hp_loss`, `overkill`, `damage_breakdown`

## 逐 scenario

| scenario | 场次 | 事件投影 | 终态 hash | RNG cursor | 判定 |
|---|---:|---:|---:|---:|---|
| `duel_rival` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `duel_standoff` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_1v3` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_1v6` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_breakout_1v6_master` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_breakout_baseline` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_breakout_default` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_breakout_focus` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `encircle_breakout_master` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `skirmish_1v3` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `skirmish_config_naive` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `skirmish_config_serious` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |
| `skirmish_control_1v3` | 64 | 64/64 | 64/64 | 64/64 | ✅ 逐位相同 |

## diff

无。全部 832 场三件逐位相同。

---

## harness 灵敏度验证（变异测试 · 手工追加）

> 本节由 S0 session 手工追加（`equiv_runner` 重跑会覆盖本文件的自动部分——legacy path 与 harness 已随 S0
> 收口删除，故本文件自此为静态留档）。

**为什么必须做**：上面的 PASS 只在「harness 抓得到差异」时才有意义。一个恒 PASS 的证明仪器等于没有仪器。
故对 canonical path 注入两类**已知缺陷**、确认 harness 判 FAIL：

| 变异 | 注入 | 结果 | 证明了哪条腿在承重 |
|---|---|---|---|
| A · RNG 流扰动 | `crit_chance_bp: 0 → 5000`（守卫失效 → 每次命中多掷一格 battle 流） | **0/26 场三件全同 → FAIL** | 铁则 2 的头号断言杀手可被抓到 |
| B · 纯数值改动 | `damage_taken_delta_bp: 0 → 1000`（vulnerability 组因子 10000 → 11000，**不动掷骰次数**） | **0/26 场三件全同 → FAIL** | 见下 |

**变异 B 是关键的一条**：其多个 seed（如 `duel_rival` seed=1、`duel_standoff` seed=1/2）呈现
**事件投影异 / 终态 hash 异 / cursor 同** —— 即一个真实的行为改变，**cursor 这条腿完全抓不到**。
这实证了 §14「比三件、缺一不可」不是保守修辞：只比 cursor 会漏掉全部纯数值回归，而只比统计聚合（六断言）
连 A 都可能漏掉。三条腿各自覆盖不同的失效面。

（对照组：`--a legacy --b legacy` 自比 104/104 全同 → harness 本身不产生假阳性。）

## 六断言逐位 diff（铁则 4 · 对照 P0-A 留档 `reports/p0_config_matrix.md`）

`--matrix --seed 1 --runs 300`（13 批次 / 8 格覆盖 / 3900 场）。**S0 是可测重构 → 全部读数必须逐位不变**；
本表是 §14 等价证明之外的**独立佐证**（统计聚合证明不了行为零变，故它不是收口判据 —— 见上文）。

| # | 判据 | P0-A 读数 | S0 读数 | diff |
|---|---|---|---|---|
| 1 | 1v6 硬刚胜率 < 10% | 0.00% | 0.00% | 逐位同 |
| 2 | 非 net·normal·breakout escape ∈ [30,60]% | 43.33% | 43.33% | 逐位同 |
| 3 | master·breakout win+escape ≥ 70% | 79.66%（1v3）/ 78.66%（1v6） | 79.66% / 78.66% | 逐位同 |
| 4 | 1v3/1v1 每回合受击比 ≥ 3 | 3.18× | 3.18×（2.10/0.66） | 逐位同 |
| 5 | 集火 vs 默认 escape 差 ≥ 20pp | +31.67pp | +31.67pp（39.00 vs 7.33） | 逐位同 |
| 6 | 被围/未围每回合受击比 ≥ 1.20 | 1.30× | 1.30×（2.73/2.10） | 逐位同 |
| 7 | 认真 vs 朴素达成率差 ≥ 25pp | +38.33pp | +38.33pp（53.66 vs 15.33） | 逐位同 |

三不变量：① 416/416 抽检 `final_state_hash` 一致 · ② 76747/76747 decision 带来源与 rule_fire · ③ 3900 场全经
`resolve_with` —— 与 P0-A 逐位相同。
