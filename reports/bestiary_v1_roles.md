# Bestiary v1 · encircle 三角色差异化 kit（留档）

> 2026-07-12。敌方 per-archetype kit 分化第二棒（接 Bestiary v0 竞争 rival）。**做了什么**：让 `encircle_1v6` 的三个初始敌方角色（锁链手/弩手/头目）不再全共用教众 kit，各挂**专属 loadout**——使 `roles` 与目标规则 `priority_controller`/`priority_crossbow`/`enemy_leader` 真正有集火价值。
> 常量未动（`DAMAGE_SCALE_BP=2000` 等一律沿用）；kit 数值 = 新内容调参，非全局旋钮。矩阵 300 场/格（seed 1），raw json/md 在 `reports/raw/bestiary_v1_matrix.*`。

## 改了什么

| 角色（role） | 前（全共用 `bailian_thug`：单招朴刀，无被动） | 后（专属 kit） | 差异化点 |
|---|---|---|---|
| 锁链手 controller | 朴刀 | **`npc.qinghe.bailian_controller`**：新招 `skill.grapple.qinna`（擒拿手，施 `status.cripple` 削玩家 攻−3/速−2，duration 3，chance 8000）+ 朴刀兜底 | 战斗相关控制（**cripple 非 net**——net 在 defeat 场景惰性，只 gate flee；net+断言#5 归耦合的 breakout session）→ 玩家 `priority_controller` 集火有意义 |
| 弩手 crossbow | 朴刀 | **`npc.qinghe.bailian_crossbow`**：`skill.hidden_weapon.liuye_feidao`（range 3、power 60、CD 0） | back-line archer（远程 poke，per-hit 弱但可达半径大——kiting/`priority_crossbow` 价值待 breakout/走位闭合兑现） |
| 头目 leader | 朴刀 | **`npc.qinghe.bailian_leader`**：被动 `mindlaw.huti_shengong`（血低护盾）+ 破风刀/朴刀轮换 | 耐久重击 anchor（护盾 + 双招无 CD 空窗 + hp 120）→ `enemy_leader` 集火价值 |

增援教众（wave 1–3）**保持 `bailian_thug`**（generic 教众，不差异化）。

## 为何只碰 encircle_1v6（红线）

`encircle_1v6` 是 `1v6·normal·encircle·kill` 格 = **断言 #1 载体**，与 #4/#6 载体（`skirmish_1v3`/`encircle_1v3`/`duel_standoff`）无拓扑/对阵重叠。差异化只改本格敌 kit → #4/#6 逐位不变（见下）。**新增精英/差异化敌 kit 一律落非 #4/#6 对照格**（同 Bestiary v0 拓扑分格、ST4b grade 分格纪律）。锁链手用 cripple 而非 net：defeat 场景 net 惰性（immobilize 只 gate breakout 撤离行），断言 #5 需 controller kit + breakout+escape 遭遇 + 集火变体，与 status/breakout 内容 session 耦合 → 归后续。

## 矩阵读数（5/36 覆盖）

| 格 | scenario | 场次 | win | 中位回合 | 每回合受击 | vs v0 |
|---|---|---:|---:|---:|---:|---|
| 1v1·normal·narrow_alley·kill | `duel_rival` | 300 | 71.33% | 15 | 0.74 | 逐位同 |
| 1v1·normal·standoff·kill | `duel_standoff`（#4 单教众基线） | 300 | 100.00% | 7 | 0.66 | 逐位同 |
| 1v3·control·standoff·kill | `skirmish_control_1v3`（off-matrix） | 300 | 76.33% | 13 | 0.46 | 逐位同 |
| 1v3·normal·encircle·kill | `encircle_1v3` | 300 | 0.00% | 3 | 2.73 | 逐位同 |
| 1v3·normal·standoff·kill | `skirmish_1v3` | 300 | 0.00% | 4 | 2.10 | 逐位同 |
| 1v6·normal·encircle·kill | `encircle_1v6`（**本次改** ） | 300 | 0.00% | 3 | **3.88** | 3.33 → **3.88** ↑ |

**唯一变化 = encircle_1v6**：每回合受击 3.33→3.88（敌更强——头目护盾更肉、锁链手 cripple 削玩家使清怪更慢 → 更多敌存活更久打玩家），胜率仍 0.00%。差异化把 1v6 变**更难**而非更易，#1 更稳固。

## 断言（全部维持，无新增覆盖——本次是同格内容深化非新格）

| # | 结论 | 读数 |
|---:|---|---|
| 1 | **通过** | 1v6 硬刚 0.00% < 10%（差异化后敌更强，仍 0/300 胜） |
| 4 | **通过** | standoff 每回合 2.10/0.66 = **3.18×**（与 v0/ST4a 逐位同 → encircle_1v6 改动未污染 #4 分母） |
| 6 | **通过** | 被围 2.73 / 未围 2.10 = **1.30×**（与 v0 逐位同） |
| 9 | 实测 | encircle_1v6 中位 3（min/mean/max 3/3.00/3）· 其余不变 |
| 2/3/5/7/8 | 不适用 | 需 breakout/master/集火变体/重排内容（后续 session） |

**三不变量**：① 192/192 抽检 final_state_hash 一致 · ② **31678/31678** decision 带来源+rule_fire（v0 为 31161——差异化 kit 产更多 decision 事件，全数带 trace）· ③ 1800 场全经 `resolve_with`。

## 沿用纪律

- kit 数值 = 内容设计（同 ST4a/ST4b/Bestiary v0），**非 C8 全局旋钮**；调参循环仍只转过 `DAMAGE_SCALE_BP=2000` 一个。
- 只碰 encircle_1v6（#1 载体），#4/#6 载体不动 → 逐位不变。**新增差异化敌 kit 一律落非 #4/#6 对照格。**
- 差异化目标 = 让 roles/priority_* 有意义，**非特定胜率靶**（故首选参数一次过、无调参迭代循环）。
- 新招 `skill.grapple.qinna` 只用已登记 combat tag `control`（不新增 tag 词库，避免触及 core `tag_registry` + golden）。
