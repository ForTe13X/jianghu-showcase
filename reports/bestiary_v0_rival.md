# Bestiary v0 · rival 专属 kit + #4 基线解耦（留档）

> 2026-07-12。敌方 kit 分化第一棒。**做了什么**：给"校场对手"一份**竞争 rival 专属 kit**（还 duel 1v1 竞争性，原共用教众 kit → 100% 玩家速胜），并把它与断言 #4 的 1v1 统计基线**解耦**（用户裁决："保留竞争 rival，另建单教众基线"）。
> 常量未动（`DAMAGE_SCALE_BP=2000` 等一律沿用）；rival kit 数值 = 新内容调参，非全局旋钮。矩阵 300 场/格，raw json/md 在 `reports/raw/`。

## 改了什么

| 项 | 前 | 后 |
|---|---|---|
| 敌方 loadout | 全共用 `npc.qinghe.bailian_thug`（单招朴刀，无被动） | 新增 `npc.qinghe.rival`（铁布衫 + 破风刀/朴刀，靠**耐久**竞争） |
| `duel_standoff`（standoff） | "校场对手"（rival，hp 110，共用教众 kit）→ 100% 胜 | **#4 的 1v1 单教众统计基线**（校场教众 hp 110，教众 kit）→ 100% 胜（基线本就 trivial） |
| `duel_rival`（**新**，narrow_alley） | — | **竞争 rival 会武**（rival hp 135 + rival kit）→ **71.3% 胜**，填 `1v1·normal·narrow_alley·kill` 空格 |

**为何解耦**：`duel_standoff` 同时充当 #4 的 1v1 分母。竞争 rival 靠耐久（更高 hp + 护盾被动）拖长 1v1 → 玩家 per-turn 受击从 0.66 抬到 0.74 → #4 由 3.18× 掉到 2.83×（破）。**竞争 duel 与干净 #4 基线不能是同一遭遇**——#4 要 1v1 与 1v3 敌人同模板（比值=攻击者数比 3:1），耐久 rival 天然抬高分母。故把竞争 rival 移到 narrow_alley 独立格（不与 skirmish_1v3 同拓扑 → 不入 #4），`duel_standoff` 复原为单教众基线。

## 矩阵读数（5/36 覆盖）

| 格 | scenario | 场次 | win | 中位回合 | 每回合受击 |
|---|---|---:|---:|---:|---:|
| 1v1·normal·narrow_alley·kill | `duel_rival`（竞争 rival） | 300 | **71.33%** | 15 | 0.74 |
| 1v1·normal·standoff·kill | `duel_standoff`（#4 单教众基线） | 300 | 100.00% | 7 | 0.66 |
| 1v3·control·standoff·kill | `skirmish_control_1v3`（off-matrix） | 300 | 76.33% | 13 | 0.46 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 3 | 2.73 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 4 | 2.10 |
| 1v6·normal·encircle·kill | `encircle_1v6` | 300 | 0.00% | 3 | 3.33 |

## 断言（全部维持，仅新增覆盖）

| # | 结论 | 读数 |
|---:|---|---|
| 1 | **通过** | 1v6 硬刚 0% < 10% |
| 4 | **通过** | standoff 每回合 2.10/0.66 = **3.18×**（与 ST4a 逐位同 → rival kit 未污染 #4 分母） |
| 6 | **通过** | 被围 2.73 / 未围 2.10 = 1.30× |
| 9 | 实测 | duel_rival 中位 15 · duel_standoff 中位 7 · 其余不变 |
| 2/3/5/7/8 | 不适用 | 需 breakout/master/controller/重排内容（后续 session） |

**三不变量**：① 192/192 抽检 final_state_hash 一致 · ② 31161/31161 decision 带来源+rule_fire · ③ 1800 场全经 `resolve_with`。

## rival kit 定标（5 次 `--sim` 迭代，护 #4 的设计约束）

竞争要靠**耐久**不靠**每回合更狠**（每回合受击是 #4 分母，per-hit 伤害不是）：

| 变体 | 玩家胜率 | 备注 |
|---|---:|---|
| 铁布衫 + 寒潭掌(120内)/破风刀 | 55% | 内伤 + 寒气减速偏强，且 chill-on-player 污染 #4 叙事 |
| 铁布衫 + 破风刀/朴刀（纯物理，hp 110） | 85% | 干净但偏易 |
| **护体神功** + 破风刀/朴刀（hp 110） | 13% | 240 护盾过肉，大幅过冲 |
| **铁布衫 + 破风刀/朴刀，hp 135** ✓ | **71%** | 采用：protagonist-favored、rival 赢 29%、纯物理无 chill 污染、hp 是 #4 中性杠杆 |

## 沿用纪律

- rival kit 数值 = 内容设计（同 ST4a pudao / ST4b leiyin），**非 C8 全局旋钮**；调参循环仍只转过 `DAMAGE_SCALE_BP=2000` 一个。
- 竞争 rival 落 narrow_alley 独立格，`duel_standoff` 复原单教众基线——**新增竞争敌方 kit 一律另建遭遇，别挂到 #4/#6 的 normal 基线格**（同 ST4b 控制 build 的 grade 分格纪律，此处用拓扑分格）。
