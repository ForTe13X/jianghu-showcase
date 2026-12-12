# 断言 #2 · 温和 breakout 基线（非 net 突围，escape 30–60%）留档

> 2026-07-12。断言 #2「normal + 突围方针 + 有 exit → escape 率 30–60%」（COMBAT_DESIGN §5.2）的**干净载体**。
> 断言 #5 session 让 #2 从 NA→计算，但两载体（focus 39% / default 7.33%）是 #5 的**极端 A/B 高低端**（集火 vs 被网封死），非 #2 的「合理配置」基线 → rollup 取未达（STATUS「待后续 #2 session 校准」）。本 session 补**温和基线内容 + net_gated 度量接线**，让 #2 读干净 **通过**。
> 常量未动（`DAMAGE_SCALE_BP=2000` 等一律沿用）；escape_threshold = 遭遇内容调参，非全局旋钮。矩阵 300 场/格（seed 1），raw 在 `reports/raw/assert2_baseline_matrix.*`。

## 做了什么

| 类 | 内容 | 说明 |
|---|---|---|
| 内容 | `encounter.qinghe.encircle_breakout_baseline` | encircle 1v3 breakout **无捕网手**（3 教众 hp 70）· objective=escape · **复用** 玩家 `npc.qinghe.chen_yu.breakout`（默认 `lowest_hp`）· `escape_threshold 2` |
| 接线 | `sim_runner._derive_net_gated` + `meta["player_net_gated"]` | 内容驱动派生「遭遇有无捕网敌」：敌 loadout 有招 `apply_status → immobilize 域状态`（域 = `libs["immobilize"]` = `StatusDef.immobilize` 派生，**不硬编码 net id**，与撤离门注入同源） |
| 接线 | `SimAnalysis` #2 gate + #5 pairing filter | 单格 #2 加 `not net_gated`（net-locked breakout = #5 压力载体，排除出 #2）；`_cross_assert_5` 配对**只认 net-gated**格（防非 net 基线被误当 #5 默认变体） |

**为何复用 chen_yu.breakout 而非新建 loadout**：同一玩家 build（默认 `lowest_hp` 突围）在 net-locked 遭遇（#5 default）读 escape **7.33%**，在无 net 遭遇（本基线）读 **43.33%**。
> **审查勘误（2026-07-12，对抗审查 F1）**：上两数之差 ~36pp 是**混杂对照**（两遭遇 escape_threshold 不同：基线 2 vs default 1，且敌方单位有一档差异），不可全归 net。**阈值对齐（thr 1）复跑实测：无 net = 62.00% → net 单因素压制效应 ≈ 55pp**（62.00 − 7.33）；36pp = 「net 效应 − 阈值加码效应」的混合数。#2/#5 判定不受影响（各自独立判；#5 的 focus/default A/B 同遭遇同阈值，本就干净）。
校准只走遭遇侧旋钮（escape_threshold / 敌 stats），**零改** `chen_yu.breakout` 与 #5 两遭遇 → #5 逐位不变。

## 机制：为什么是「温和」（30–60%，既非集火极端亦非被网封死）

encircle 双撤离闸中，本基线**只留 pin 门、拆掉 net 门**：3 教众全 hop-1 邻接 → 初始 pin=3 封 flee → 玩家 `lowest_hp` 攻倒 1 教众（~数回合）→ pin 3→2 → 撤离门开。无 net 恒锁，故撤离窗真的开；但玩家**不换 zone**（T1 move 惰性）故撤离期间仍被剩余 2 敌打，`escape_threshold 2` = 须坚守 2 个撤离回合才充满脱离值 → **能否在被击杀前累够 2** = 张力来源 → 落 30–60%。

对比三档同拓扑 breakout（矩阵实测）：

| 遭遇 | 玩家目标规则 | net? | escape | 定位 |
|---|---|---|---:|---|
| `encircle_breakout_focus` | `priority_controller`（先斩捕网手） | 有 | 39.00% | 断言 #5 **高端** |
| `encircle_breakout_baseline` | `lowest_hp`（默认） | **无** | **43.33%** | 断言 **#2 温和基线** |
| `encircle_breakout_default` | `lowest_hp`（默认） | 有 | 7.33% | 断言 #5 **低端**（被网封死） |

## 校准轨迹（1 步，只调遭遇 escape_threshold）

| 版 | escape_threshold | escape (seed 1) | 诊断 |
|---|---:|---:|---|
| v0 | 1 | 62.00% | 略高于 60% 上限（拆掉 net 后单回合撤离窗太宽松） |
| **v1** | **2** | **43.33%** | 落带内中段（定稿；须坚守 2 撤离回合 = 多一回合暴露拉低脱离率） |

**双 seed 复核**：seed 1 = 43.33%（130/300）· seed 1000 = 49.00%（147/300）→ 稳落带内，距上下界各 ≥7pp margin。

## 矩阵读数（6/36 覆盖，9 批次）

| # | 结论 | 读数 |
|---:|---|---|
| **2** | **通过** | 非 net 温和基线 `encircle_breakout_baseline` escape **43.33%** ∈ [30%,60%]（#5 两变体现 net-gated → #2 NA，不再拖 rollup） |
| 5 | 通过 | 集火 39.00% − 默认 7.33% = +31.67pp（**逐位不变**；net_gated 配对过滤后基线未混入，focus/default 正确配对） |
| 1 | 通过 | 1v6 硬刚 0.00% < 10%（逐位不变） |
| 4 | 通过 | standoff 每回合 2.10/0.66 = 3.18×（逐位不变——breakout 遭遇不入 kill 格） |
| 6 | 通过 | 被围 2.73 / 未围 2.10 = 1.30×（逐位不变——基线是**被围** encircle，未造未围 breakout 对照，#6 只配 kill 格不动） |
| 3/7/8 | 不适用 | 需 master 备战 / 认真vs朴素 / 重排三案例（后续 session） |
| 9 | 实测 | 各 defeat 格中位不变 |

**三不变量**：① **288/288** 抽检 final_state_hash 一致 · ② **52659/52659** decision 带来源+rule_fire · ③ **2700** 场全经 `resolve_with`（②③ 计数较断言 #5 增，因 +1 scenario × 300 场；#1/#4/#5/#6 **数值逐位不变**）。GUT **685**（+5：#2 pass/fail/net-gated-NA 单格 3 + matrix #2 rollup + #5 忽略非 net 基线鲁棒性）。

## 沿用纪律

- **只加内容 + 度量接线，零全局旋钮**：`DAMAGE_SCALE_BP` 等一律未动；escape_threshold / 敌 stats = 遭遇内容调参（同 ST4b/Bestiary v0/v1/断言 #5）。
- **不碰 #5 载体 / #4/#6 载体格**：复用 `chen_yu.breakout`、零改 #5 两遭遇；基线是 encircle·breakout·**被围**新 scenario（与 #4 kill 格、#6 未围对照无重叠）→ 全部逐位不变（矩阵实测确认）。
- **net_gated 内容驱动、不硬编码 net id**：immobilize 域唯一权威 = `StatusDef.immobilize`（ST3 收编，registry 已删）；派生同装配器撤离门注入。判别位与 #5 的 `player_focuses_controller` 同构（loadout/遭遇属性直读，零 schema 改动）。
- **#2 判在非 net 温和基线，net-locked breakout 归 #5**：net 是 escape 的硬锁机制（#5 域），判 net-locked 遭遇落 #2 的「健康张力」带 = 范畴错误；#2 认无硬锁的温和突围。
