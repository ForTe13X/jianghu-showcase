<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（五句）
>
> **① 第二个旋钮存在，而且不止一个 —— 用既有 42 份 fixture 就量得出来，不需要新内容。**
> 同槽两件装备在不同遭遇上排序相反、且**两个不重叠窗口（各 n=200）的配对 CI 都不跨 0** 的已存在实例，
> 实测 **18 组**（不是一两个孤例）。它们背后是三个互相正交的旋钮：
> **(a) 这一格有没有一条速度边界在你脚下**（S-2 那个开关的一般形式：静态边界 = 敌顶速恰等于你的有效速度；
> 动态边界 = 敌方 kit 能施加 speed 修正。没有边界时 `speed +2` 的值**恰好是 0**）、
> **(b) 战斗长度 → 内力续航**（`qi_steal_bp`：boss 格 16.7 回合里 `item.accessory.beiming_pei` 比 `liebao_hufu` 值 **−37.90**，
> 6.8 回合的格里值 **+29.62** —— 摆幅约 70 点）、
> **(c) 你被打掉的血量总额**（`reflect_bp` 的基数是 `hp_loss`：不挨打它就是 0，而 `speed −2` 的账照付）。
>
> **② 但真正该说的那句不是「有」，是「有一整条通道从来没有活样本」**：
> **改前 42 份 fixture 的敌方 kit 全部 `element: neutral`** —— 于是 `StatusDef.resists` /
> `DamagePipeline.GROUP_RESIST` 这个乘区在**玩家防御侧**一次都没被兑现过。
> 装备目录里两件甲的名字直接写着这件事（`item.armor.xuanwu_zhongjia`「金刚不坏（**罩门畏雷**）」
> `resists.thunder = −10000`、`item.armor.bugui_ruanjia`「避雷罡气」`resists.thunder = +3000`），
> **写了两个月，谁也没造过一个打雷的敌人。**
>
> **③ 造了两份新遭遇并挂上世界，分别落在竹林道的两个邻居上** —— 玩家在**出发前**就要决定
> 「今天去哪一格、穿哪件甲」：
> **废镖局·夺甲贼**（1v2 慢·厚·纯物理消耗战，敌速 7/6 → **这一格按构造与速度无关**）·
> **破庙·雷部护法**（1v2，护法用 `skill.blade.benlei_dao`，**全仓第一个对玩家打非 neutral 属性的敌人**）。
> `bamboo_ambush` 一个字节没动。
>
> **④ 第 2 项判据实测通过，四个 CI 全部不跨 0 且符号相反**（步龟软甲 − 玄武重甲，n=400×两个不重叠窗口，配对）：
> 废镖局 **+31.69 [+29.16, +34.22]** / **+31.23 [+28.83, +33.64]**（玄武重甲更好）；
> 破庙 **−64.66 [−69.47, −59.86]** / **−59.37 [−64.14, −54.61]**（步龟软甲更好）。
> 不是刀锋上的巧合：**轻竹甲/铁骨甲对玄武重甲也一样翻**（§四表二）。
>
> **⑤ `INITIATIVE_FLIP_LEDGER` 一条没变，而这不是运气，是我按着设计选的。**
> 两份新内容都不满足「玩家 raw 严格快过对侧上限 **且** 对侧可达的 speed 修正把它压到不快于」：
> 废镖局 14 > 7、cripple −2 后 12 仍 > 7；破庙 14 > 13 而敌方 kit **一条 speed 修正都没有**。
> 门是绿的，理由写在 §5.3。

# R-1 留档：第二个旋钮存在 —— 它一直在，只是没有敌人去按（2026-07-31）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `da64d36`（九道门全绿；开工时 GUT 实测 **2196 / 61 scripts**，与棒书一致） |
| 引擎 | Godot 4.6.2-stable (official) |
| 收尾 | 九道门全绿；**GUT 2198 / 2198 / 61 scripts**（= 基线 2196 + 本棒 2 条窄回归测试） |
| 本棒改动 | 新增 5 个内容文件（2 encounter + 1 loadout + 2 trigger）· 改 2 个 tile 的 `encounter_tables`（各 +1 条）· `docs/ids_and_tags.md` 登记 4 行 · 我 owns 的 2 份测试 · 本报告 · 两份 STATUS.md。**`tools/**` 零新增 · 零新门 · 零新台账/registry · `.gd` 只动 `godot/tests/unit/` 下我 owns 的两份** |
| 量测工具 | ① 入库 harness `combat_lab/sim/sim_runner.gd`（`--sim` / `--matrix`）② 一次性 SceneTree 探针（**刻意不入库、跑完已删**，照 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 / **S-2 §九** 先例；配方见 §六） |
| 失血口径 | `120 − max(final_hp, 0)`（不含 overkill），同 Y-1 / Z-1 / Z-3 / W-2 / S-2，故与那几份表可逐行对比 |

### 尺子自证（先证尺子，再报读数）

用本棒的探针复算 S-2 已发表的读数（同一条世界路径、同两个窗口、n=400），**四项逐位相同**：

| 读数（零装备打 `enc.qinghe.bamboo_ambush`） | S-2 §3.2 发表的 | 本棒复算 |
|---|---|---|
| W1（`1..400`）期望失血 · 中位 · sd · hp=0 | 66.86 · 70 · 38.98 · 16.25% | **66.8550 · 70 · 38.9788 · 16.25%** |
| W2（`1001..1400`）期望失血 · 中位 · sd · hp=0 | 65.47 · 64 · 39.61 · 18.00% | **65.4675 · 64 · 39.6074 · 18.00%** |

**本报告与 S-2 / W-2 / Z-3 / Y-1 是同一把尺子量的**（失血口径 `120 − max(final_hp,0)`，不含 overkill）。

---

## 一、作用域（缺一不可）

本报告里每一个数都属于下面这一组限定：

- **玩家 build**：`SkeletonGameState.PLAYER_LOADOUT = npc.qinghe.chen_yu`（**本棒没有测过任何别的 build**）；
- **玩家属性**：`PLAYER_SEED_STATS`（hp120 / inner60 / atk24 / def12 / spd14 / eva8），满血入场；
- **装备**：逐行注明，一律**单件**（每次只装一个槽，故读数是「这一件相对于零装备」）；
- **遭遇**：逐行注明；
- **seed 取法**：§二用 `BattleSim.resolve(setup, s)`、s 逐场不同；§三/§四用
  `SkeletonGameState.new_game(s)`（`new_game(s)` 把 `next_seed` 也播成 `s`）→ **互不相同的战斗掷骰，不是一颗骰子用 N 次**；
- **窗口**：分布性陈述一律给**两个互不重叠的窗口**。§二用 `1..200` / `1001..1200`；§四用 `1..400` / `1001..1400`
  （= Z-3 / W-2 / S-2 用的那两个，为的是可逐行对比）；
- **配对**：同一批 seed 逐场相减 → 配对 Δ + 配对 95% CI + 逐场「同 / A 更好 / B 更好」的场数。

**三条必须一起读的限定：**

1. **§二是条件层**（已经打起来之后），**不是任何无条件风险**。本棒**没有量 policy 层**
   （出行触发率 × 空步那 70%）—— 那是 S-2 §四的事，本棒一个 policy 层的数都没报，**也请不要把 §二的数当成它**。
2. **§二把玩家侧归一化了**：`SkeletonWorldEncounter.assemble` 用 `PLAYER_SEED_STATS` + 起手 build
   覆盖每一份 fixture 自带的玩家占位单位。这是**故意的**（要让「遭遇」成为唯一自变量），
   但它的代价是：**§二的读数不是那些 fixture 自己的平衡读数**。
   `pareto_boss_control` / `_elemental` / `_legend` 三份在 §二里逐位相同（它们只差玩家 build），
   `beishui_duel_naive` / `_serious`、`chain_duel_*`、`escort_chain_grab{,_control}` 同理。
   **别拿 §二的数去驳任何一份 A/B fixture 的既有结论。**
3. **42 份 fixture 里只有 11 份在起手 build 下不是退化的**（见 §2.1）。这本身是一条读数。

---

## 二、A：先找旋钮（**不新增任何内容**）

### 2.0 做法

走运行时那条真实装配路径的**前半截**：
`SkeletonGameState.new_game` → `LtLootLedger.grant/equip → Reducer`（真装备）→
`SkeletonWorldEncounter.assemble`（= `SkeletonMain.world_battle_setup` 内部那一步，含
`LtBuildAssembler.augment` 装备投影）→ `BattleSim.resolve`（全 lab 唯一结算入口）。
玩家侧与 seed 无关（`new_game` 的 `player` 不含随机），故**每个装备集只装配一次**，
`--encs` 扫全部 42 份 fixture、`--sets` 扫 23 件可装备物品（五个槽全覆盖）+ 零装备。

### 2.1 第一条读数：**42 份 fixture 里只有 11 份对第 0 天的起手 build 不是退化的**

零装备扫全部 42 份（n=100，seed 1..100）：

- **25 份是 100.00% 必死**（期望失血恒 120，400 场终局 hp 向量指纹逐位相同 = 常量，不是分布）；
- 剩下 17 份里有 6 份是**逐位相同的孪生/三胞胎**（`beishui_duel_{naive,serious}` ·
  `chain_duel_{naive,serious}` · `escort_chain_grab{,_control}` · `skirmish_config_{naive,serious}` ·
  `pareto_boss_{control,elemental,legend}`）—— 它们**只差玩家 build，而玩家 build 被本节归一化了**；
- 于是**只剩 11 个互不相同、非饱和的格**：`bamboo_ambush` 63.09 · `beishui_duel` 18.61 ·
  `chain_duel` 19.20 · `duel_rival` 90.16 · `duel_standoff` 3.83 · `escort_chain_grab` 73.59 ·
  `escort_loot_split` 50.22 · `pareto_boss` 110.66 · `skirmish_config` 94.80 ·
  `skirmish_lifesteal_qisteal` 16.47 · `skirmish_thunder_ward` 23.40。**§2.2 起只在这 11 份上量。**

> **这一条必须带着限定读**：「必死」是**这个 build**（起手 `npc.qinghe.chen_yu` + `PLAYER_SEED_STATS`）
> 的性质，**不是那些 fixture 的性质** —— 它们自带的玩家占位往往是 hp160 的 boss 格 build 或专门的对照 build，
> 在自己的口径下完全平衡（`--matrix` 九断言全过就是证据）。
> 我要说的只有一句：**站在第 0 天玩家的位置上，今天的战斗内容库里能给他「选择」的格只有 11 个。**

### 2.2 三个旋钮，各给一个**两个窗口都 CI 不跨 0** 的实例

口径：起手 build、满血、**单件装备**、n = 200/窗口、两个互不重叠窗口（`1..200` / `1001..1200`）、配对。
Δ = 失血(A) − 失血(B)，**负 = A 更好**。

#### 旋钮 (a)：**这一格有没有一条速度边界在你脚下** —— S-2 那个开关的一般形式

A = **猎豹护符**（`atk+7 speed+2`）· B = **平安玉佩**（`def+2 eva+2`）—— 同为 `accessory` 槽，
两件 common/uncommon 首饰，**A 的全部卖点就是那 +2 速**。

| 遭遇 | 敌方最快 raw speed · kit 能不能施加 speed 修正 | 玩家 14→16 跨过边界了吗 | w1 Δ | w2 Δ | 判 |
|---|---|---|---|---|---|
| `bamboo_ambush` | **14** · 否 | **跨了**（14 并列→16 严格更快，抢回全场先手） | −10.68 [−18.61, −2.74] | −15.81 [−24.14, −7.49] | **猎豹护符更好** |
| `escort_chain_grab` | 12 · **是**（`qinna → status.cripple`，`speed −2`） | **跨了**（14−2=12 并列 → 16−2=14 严格更快 = **免疫那次翻转**） | −12.38 [−19.85, −4.92] | −16.30 [−23.66, −8.94] | **猎豹护符更好** |
| `escort_loot_split` | 12 · 否 | **没跨**（14 与 16 都严格快过 12） | +6.01 [+3.92, +8.10] | +5.70 [+3.14, +8.26] | **平安玉佩更好** |
| `skirmish_config_naive` | 11 · 否 | **没跨** | +4.61 [+2.25, +6.96] | +4.02 [+0.75, +7.29] | **平安玉佩更好** |

**机制**：`speed` 在 `battle_sim.gd` 只有 `_act_order` 一个消费者（T-1 已把这条钉成门），故它是开关不是幅度。
上表把开关的**两种存在形式**分开了：
① **静态边界** —— 敌方 raw speed 恰好等于玩家有效速度（`bamboo_ambush` 的 14，S-2 亲手放的那一条）；
② **动态边界** —— 敌方 kit 能施加 speed 修正，于是边界随战斗浮动（`escort_chain_grab` 的
`cripple −2`，正是 `INITIATIVE_FLIP_LEDGER` 登记的那 5 条之一）。
**而在没有边界的两格里，那 +2 速的值恰好是 0** —— 于是 `atk+7` 对上 `def+2 eva+2` 输了 4~6 点。
**这就是 S-2 的那个旋钮，只是它有五档**：42 份 fixture 的敌方顶速取值 `{10,11,12,13,14,18}`，
而玩家有效速度可及区间是 `[10,16]`（装备 `speed ∈ [−4,+2]`）—— **五档全被占满了**。

#### 旋钮 (b)：**战斗长度 → 内力续航**（`qi_steal_bp`）

A = **北冥佩**（`atk+6 speed−3` + 北冥心法 `qi_steal_bp 5000`）· B = **猎豹护符**（`atk+7 speed+2`，无词条）

| 遭遇 | 中位回合 | w1 Δ | w2 Δ | 判 |
|---|---:|---|---|---|
| `pareto_boss_control` | **16.7** | **−37.90** [−41.51, −34.28] | **−39.21** [−43.31, −35.11] | **北冥佩更好** |
| `escort_chain_grab` | 6.8 | +29.62 [+20.58, +38.67] | +32.80 [+24.13, +41.48] | 猎豹护符更好 |
| `escort_loot_split` | 6.5 | +28.93 [+19.81, +38.04] | +23.12 [+13.17, +33.07] | 猎豹护符更好 |
| `skirmish_thunder_ward` | 5.2 | +21.36 [+14.15, +28.58] | +24.48 [+17.32, +31.63] | 猎豹护符更好 |

**摆幅约 70 点期望失血，方向由「这一场打多久」决定。** 机制：玩家 `inner 60 / qi_regen 6`，
四槽招式 qi 成本 15/10/0/5 —— 短仗里内力够用，`qi_steal` 一分钱不值，而 `speed −3` 的账照付；
长仗里内力见底、玩家掉回 `power 40` 的普攻，此时 50% 吸气把大招续上。
**这条与 speed 完全无关**（`pareto_boss` 敌顶速 10，玩家 14−3 = 11 仍严格更快）。

#### 旋钮 (c)：**你被打掉的血量总额 → 反弹**（`reflect_bp`，基数是 `hp_loss`）

A = **八卦盘**（`def+6 eva+3 speed−2` + 以彼之道 `reflect_bp 5000`）· B = **琥珀珠**（`def+4 eva+2`，无词条）

| 遭遇 | 零装备期望失血 | w1 Δ | w2 Δ | 判 |
|---|---:|---|---|---|
| `pareto_boss_control` | 110.66 | **−22.99** [−25.65, −20.33] | **−22.19** [−24.70, −19.68] | **八卦盘更好** |
| `skirmish_config_naive` | 94.80 | −20.70 [−23.64, −17.76] | −18.34 [−20.82, −15.85] | 八卦盘更好 |
| `duel_rival` | 90.16 | −13.54 [−19.38, −7.70] | −13.70 [−19.99, −7.40] | 八卦盘更好 |
| `skirmish_thunder_ward` | **23.40** | +7.18 [+0.70, +13.66] | +8.09 [+1.86, +14.32] | **琥珀珠更好** |

**机制**：`DamagePipeline.resolve` 的 S11 里 `reflected = mul_bp_floor(hp_loss, reflect_bp)` ——
**基数是你实际掉的血**。你不挨打，它就是 0，而 `speed −2` 的账照付。
所以八卦盘的价值是那一格「你会被打掉多少血」的**单调函数**，而这条与 (a)(b) 都正交。

### 2.3 汇总：**18 组同槽装备对，在两个窗口下都拿到了「方向相反且 CI 都不跨 0」**

判据：某对同槽装备 (A,B)，存在遭遇 X 使 **两个窗口的配对 CI 都严格 < 0**，
且存在遭遇 Y 使 **两个窗口的配对 CI 都严格 > 0**。全 23 件可装备物品 × 五槽内两两配对 × 11 个非退化格，
命中 **18 组**（逐组明细见 §六的复现配方；上面三节各取了一组做机制解释）。

**所以对「第二个旋钮存在吗」这个问题，答案是：存在，而且至少有三个，全部今天就活着。**
S-2 那次用的「速度阈值」不是唯一的旋钮，甚至不是一个旋钮 —— **它是一个五档旋钮的一档。**

### 2.4 但真正该交回的那句不是「有」，是这一句

**改前 42 份 fixture 的敌方 kit 全部 `element: neutral`**（静态枚举全部 `encounters × units[side=enemy] ×
loadout.slots × skill.element`，命中 0）。于是：

- `StatusDef.resists` 这个字段、`DamagePipeline.GROUP_RESIST` 这个乘区、
  `data/registries/element_registry.json` 这个词库（6 个 token）—— **在玩家防御侧一次都没被行使过**；
- 装备目录里**两件甲把这条通道写在名字里**：`item.armor.xuanwu_zhongjia`「金刚不坏（**罩门畏雷**）」
  （`resists.thunder = −10000`）、`item.armor.bugui_ruanjia`「**避雷罡气**」（`+3000`）——
  **它们写于两个月前，而在本棒之前，那两行字恒等于一句谎话**（没有任何敌人打雷）。
- 唯一的元素活样本是 `skirmish_thunder_ward`，但它是**反过来的**：玩家挂 `npc.qinghe.chen_yu.thunder`
  打两个带/不带 `thunder_ward` 的教众 —— 量的是**玩家的攻**对**敌人的抗**，不是玩家的抗。

**同一个形状还有一份**：`damage_type: internal`（`INTERNAL_DEFENSE_DIV = 2`，内伤把防御减半）
在敌方侧同样**零活样本** —— 44 份 fixture（含本棒新增两份）的敌方 kit 里没有任何一招是 `internal`。

> **这才是本棒最该被带走的一句**：不是「战斗系统只有一个旋钮」，也不是「伤害公式太窄」，
> 而是 **有整条通道开着，没人往里放敌人**。
> 前者要动引擎，后者只要写一份 loadout —— **§三证明了后者一份就够。**

---

## 三、B：造了什么

### 3.1 两份新内容 + 它们挂在哪

| 文件 | ID | 内容 |
|---|---|---|
| `combat_lab/data/encounters/escort_ironclad.json` | `encounter.qinghe.escort_ironclad` | **废镖局·夺甲贼**（standoff，1v2）：夺甲贼·甲 hp68 / atk12 / **def14** / **spd7** / eva3（kit **复用** `npc.qinghe.bailian_controller`，`roles:["controller"]`）· 夺甲贼·乙 hp68 / atk12 / def14 / **spd6** / eva3（kit **复用** `npc.qinghe.bailian_thug`）|
| `combat_lab/data/encounters/temple_thunder_guard.json` | `encounter.qinghe.temple_thunder_guard` | **破庙·雷部护法**（standoff，1v2）：雷部护法 hp78 / inner90 / atk16 / def12 / **spd13** / eva5 / qi_regen6（kit = 新 loadout）· 雷部力士 hp55 / atk8 / def10 / spd9 / eva4（kit **复用** `bailian_thug`）|
| `combat_lab/data/loadouts/temple_thunder_guard.json` | `npc.qinghe.temple_thunder_guard` | 单槽 `skill.blade.benlei_dao`（奔雷刀，`element: thunder`，power 75，qi 6，cd 1）。**本棒唯一的新 loadout** |
| `world_tile_lab/data/encounter_triggers/escort_ironclad.json` | `enc.qinghe.escort_ironclad` | → `encounter.qinghe.escort_ironclad` |
| `world_tile_lab/data/encounter_triggers/temple_thunder_guard.json` | `enc.qinghe.temple_thunder_guard` | → `encounter.qinghe.temple_thunder_guard` |

挂上世界（判据 ①「沿 `tile.encounter_tables` → `trigger.encounter_id` → combat encounter 可静态追到」）：

```
tile.qinghe.abandoned_escort [6,6]  encounter_tables: [..., "enc.qinghe.escort_ironclad"]        (3 → 4 条)
tile.qinghe.ruined_temple    [7,5]  encounter_tables: [..., "enc.qinghe.temple_thunder_guard"]   (1 → 2 条)
```

**这两格是 `tile.qinghe.bamboo_road [6,5]` 的两个邻居** —— 玩家出清河镇、过竹林道之后的第一个岔路口。
静态链由 `test_world_encounter_trigger.TILE_ENCOUNTER_WIRING` 逐位（含顺序）钉住，
`test_every_mounted_tile_really_fights` 逐条走整张池子：4 格 / **8 条**会打起来的遭遇、触发器 **7 → 9** 全部 wired。

### 3.2 两格各把哪一维钉死、把哪一维打开

**这才是「方向相反」的机制来源，不是把数字调到相反。**

| | 废镖局·夺甲贼 | 破庙·雷部护法 |
|---|---|---|
| 敌方最快 raw speed | **7**（另一个 6） | **13** |
| 速度这一维 | **按构造无关**：玩家穿 `speed −4` 的玄武重甲（→10）、再被 `skill.grapple.qinna` 的 `status.cripple` 压 2 点（→8），**仍严格快过 7**。**没有任何一件装备能在这一格跨过速度边界** | **有关**：玄武重甲把玩家压到 10 < 13 → 交出先手；不穿或穿 `+1/+2` 都 ≥14 > 13 |
| 敌方伤害类型 | 全部 `physical` / **`neutral`**（`pudao_kan` power 90 + `qinna` power 40） | 护法 **`element: thunder`**（`benlei_dao` power 75）· 力士 `neutral` |
| 场次形状（`--sim` 500 场） | 中位 **8** 回合、场均玩家受击 **8.91** 次 | 中位 **8** 回合、场均受击 **7.64** 次，其中约一半带 thunder |
| 于是这一格奖励什么 | `defense` + `flat_reduction`（**重甲**） | `resists.thunder`（**避雷的软甲**），并双重惩罚 `resists.thunder < 0` 与 `speed −4` |

**为什么废镖局那一格我刻意把速度钉死**：如果两格都同时动速度和减伤，读数就说不清是哪一维在起作用。
把速度这一维在一格里压到**连 cripple 都够不着**（玩家最慢 10、再 −2 = 8，仍 > 7），
那一格的全部差异就只能由减伤解释 —— **这也是 `INITIATIVE_FLIP_LEDGER` 没有变的原因**（§5.3）。

**玄武重甲在破庙为什么比不穿还糟**：`status.qinghe.jingang_bufang` 的 `resists.thunder = −10000`
→ `DamagePipeline.fold_factor_bp(GROUP_RESIST)` = `10000 − (−10000) = 20000`，被 `RESIST_FACTOR_MAX_BP` 夹到 **×2**。
它的 `def +14` + `flat_reduction 10` 只在 raw 尺度上减掉 24，而 ×2 **乘在减完之后**：
`(75 + 16 − 26 − 10) × 2 = 110` vs 零装备 `(75 + 16 − 12) × 1 = 79`。**穿上它，雷伤反而涨了 39%。**

### 3.3 玩家在这两格前面各该带什么

| 你要去 | 该穿 | 为什么 | 代价 |
|---|---|---|---|
| **废镖局** | **玄武重甲**（rare，`def+14 spd−4` + 金刚不坏 `flat 10`） | 两个慢而厚的对手、场次长、你会挨 9 下 —— 每一下减 24 raw | 它让你慢 4 点；**这一格恰好不在乎** |
| **破庙** | **步龟软甲**（uncommon，`def+8 eva−2` + 避雷罡气 `resists.thunder +3000`） | 护法的每一刀都是雷，30% 抗性**乘**在伤害上 | 少 6 点防、少 10 点 flat；**在废镖局要为此多挨 31 点** |
| 两格都不确定 | **铁骨甲**（uncommon，`def+6` + 铁骨神功 `flat 6` + 控制韧性） | 两格都排第二 | 两格都不是最优（相对各自最优件：废镖局 +21.7、破庙 +9.4） |

**两件甲同槽（`armor`）、同一张掉表（`loot.qinghe.escort_scrap`，权重 4 / 10）** ——
这是一个**真的二选一**，不是「攒够了两件都穿」。而那张掉表正挂在废镖局那一格上：
**在这里挨的打，买的是在这里掉的甲。**

---

## 四、判据 ② 的实测（四个 CI 全贴）

### 4.1 口径

走**运行时全路径**（不是 `--sim`）：
`SkeletonGameState.new_game(s)` → `LtLootLedger.grant/equip → Reducer`（真装备）→
`SkeletonMain.world_battle_setup(enc_id, state, item_defs)`（**触发器解析** + 玩家覆盖 + `LtBuildAssembler.augment` 装备投影）
→ `SkeletonMain.battle_context`（全 lab 唯一的 `BattleSim.resolve` 调用点）→ `advance_after_battle`（hp 落盘）
→ `SkeletonGameState.player_hp`。
**每场景 n = 400 × 两个互不重叠窗口**（`1..400` / `1001..1400`，= Z-3 / W-2 / S-2 用的那两个，可逐行对比），
`new_game(s)` 的 `s` 逐场不同（它同时播 `next_seed`）→ **互不相同的战斗掷骰，不是一颗骰子用 400 次**。
**配对**：两个装备集跑同一批 seed，逐场相减。
**用的是既有 runner + 一次性探针，没有新造任何通用 harness。**

### 4.2 表一：判据 ② 要求的那一对（A = 步龟软甲，B = 玄武重甲）

| 场景 | 窗口 | 配对 Δ（A − B） | 配对 95% CI | 同 / A 更好 / B 更好 | 判 |
|---|---|---:|---|---|---|
| 废镖局·夺甲贼 | `1..400` | **+31.69** | **[+29.16, +34.22]** | 54 / 9 / **337** | **玄武重甲更好** |
| 废镖局·夺甲贼 | `1001..1400` | **+31.23** | **[+28.83, +33.64]** | 73 / 8 / **319** | **玄武重甲更好** |
| 破庙·雷部护法 | `1..400` | **−64.66** | **[−69.47, −59.86]** | 9 / **353** / 38 | **步龟软甲更好** |
| 破庙·雷部护法 | `1001..1400` | **−59.37** | **[−64.14, −54.61]** | 6 / **344** / 50 | **步龟软甲更好** |

**四个 CI 全部严格不含 0，且两场景符号相反。**（Δ = 失血(A) − 失血(B)；负 = A 更好。）

### 4.3 表二：不是刀锋上的巧合 —— 另外两件甲对玄武重甲也一样翻

| A（B 都是玄武重甲） | 废镖局 w1 | 废镖局 w2 | 破庙 w1 | 破庙 w2 |
|---|---|---|---|---|
| 轻竹甲（`def+3 spd+1`） | +37.89 [+35.71, +40.06] | +37.07 [+34.87, +39.27] | −43.09 [−48.66, −37.52] | −34.56 [−40.26, −28.87] |
| 铁骨甲（`def+6` + flat 6） | +21.71 [+20.23, +23.18] | +21.61 [+20.11, +23.12] | −55.32 [−60.51, −50.13] | −47.85 [−53.17, −42.53] |
| **步龟软甲**（`def+8` + 避雷罡气） | **+31.69** | **+31.23** | **−64.66** | **−59.37** |

**12 个 CI 里一个跨 0 的都没有**，且每一行的两场景符号相反。

### 4.4 表三：绝对读数（期望失血 · 力竭率，n=400/窗口，起手 build、满血、单件装备）

| 装备 | 废镖局 `1..400` | 废镖局 `1001..1400` | 破庙 `1..400` | 破庙 `1001..1400` |
|---|---|---|---|---|
| 零装备 | 68.37 · 23.50% | 65.32 · 21.25% | 40.64 · 7.25% | 48.30 · 12.50% |
| 轻竹甲 | 63.17 · 18.00% | 60.39 · 19.50% | 36.21 · 6.25% | 43.94 · 11.25% |
| 铁骨甲 | 46.99 · 10.00% | 44.93 · 8.25% | 23.98 · 3.00% | 30.65 · 3.50% |
| **步龟软甲** | 56.98 · 15.50% | 54.55 · 13.25% | **14.63 · 1.50%** | **19.13 · 1.00%** |
| **玄武重甲** | **25.28 · 2.00%** | **23.32 · 1.50%** | 79.30 · 29.75% | 78.50 · 27.75% |

**读法**：在废镖局，穿对甲把力竭率从 23.50% 压到 2.00%；在破庙，穿错甲把它从 7.25% 抬到 29.75%
—— **同一件甲，同一个玩家，两格之间是十倍与四倍两个方向的死亡率差。**

### 4.5 入库 harness 的读数（`--sim`，各 500 场）

| | seed 1 | seed 1001 | 中位回合 | 场均玩家受击 |
|---|---|---|---|---|
| `escort_ironclad` | 胜 **76.80%** | 胜 **78.40%** | 8（均 7.73 · min 6 · max 12） | 8.91 次 · 每回合 1.15 |
| `temple_thunder_guard` | 胜 **93.00%** | 胜 **88.20%** | 8（均 7.74 · min 6 · max 13） | 7.64 次 · 每回合 0.98 |

（`--sim` 打的是模板自带的玩家占位 = `PLAYER_SEED_STATS` + 起手 build **且零装备**，
**不走 loot 管线、不落 hp**，故与 §4.4 的「零装备」行同族而不同口径。
结局仍只有 `{win, lose}`（零 escape / 零 timeout）—— 这是 `objective: defeat` + kill 档 kit 的性质。）

### 4.6 `--matrix --seed 1 --runs 120`：九断言与三不变量逐条同 verdict

| 项 | S-2 §5.2 发表的 | 本棒 |
|---|---|---|
| 格覆盖 | 9/36（42 批次） | **9/36（44 批次）** |
| 断言 #1..#8 | 全部通过 | **全部通过** |
| 断言 #9 | 实测 | 实测 |
| 不变量 ① | 1344/1344 | **1408/1408** |
| 不变量 ② | 110428/110428 | **114951/114951** |
| 不变量 ③ | 源码门 19 份 .gd + 5040/5040 | **源码门 19 份 .gd + 5280/5280** |

**唯一差异是样本量**（+2 批次 × 120 场 = +240 场 → 5280；抽检 +2×32 → 1408）。
机制上本该如此：两份新内容的 cell key 都是 `1v2·normal·standoff·kill`，
而 `1v2 ∉ MATRIX_MATCHUPS{1v1,1v3,1v6}` → off-matrix、不占矩阵格；
且它们没有 validation case → 不进 Pareto、不进 #8 子检查。

---

## 五、门与测试

### 5.1 九道门

| 命令 | exit |
|---|---|
| `python tools/check_gd.py` | **0** |
| `python tools/check_rng.py` | **0** |
| `python tools/check_lab_boundary.py` | **0** |
| `python tools/check_content.py` | **0**（215 文件 0 违规，44 处 SKIP 与基线同构成） |
| `python tools/check_project.py` | **0**（未动 `project.godot`） |
| `python tools/check_docs.py` | **1** ⚠️ 见 §5.2 |
| `python tools/check_status_freshness.py` | **0** |
| `godot --headless --path godot --import --quit` | **0** |
| GUT 全量 | **2198 / 2198 passing / 0 failing / 61 scripts / 22290 asserts** |

**GUT 2196 → 2198**：本棒只加了 2 条测试，都是随内容提交的窄回归测试（§5.4）。
`61 scripts` 不变（一次性探针不以 `test_` 开头 → GUT 不收集）。

### 5.2 `check_docs` 的那一处红：**每棒都要付的税，不是缺陷**

收尾实测 **exit 1 · 2 处不一致**：`README.md:229`（中文表）与 `README.md:730`（英文表）都写死 `51 份`，
实测 **52** —— **那 +1 就是本报告，没有别的原因。**
`README.md` 不在本棒 owns，且棒书明说「门驱动数字不要自己同步，报告出来交给我改」。
**README 那一行自己带着注释声明这个数字是故意留成会腐烂的**（`tools/tests/test_check_docs.py` 的 D-20
回归钉要用它证明门看得见 README 这张表），并已明确回绝过四次「换成下界」的建议。
**一行 `51 → 52`，交给派棒人。**

### 5.3 `INITIATIVE_FLIP_LEDGER`：**一条没变，而这是设计选的，不是运气**

棒书预警「新增带 speed 的内容会让它红 —— 那是设计意图」。**本棒没有让它红，理由是我按着它的谓词选的敌方速度。**

登记表判「某单位 raw speed **严格大于**对侧 raw speed 上限，**且**对侧**内容可达**的某条 speed 修正把它压到**不大于**」。

- **废镖局**：玩家 raw 14 > 敌方上限 7（严格大于 ✓）。敌方 kit 可达的唯一 speed 修正是
  `bailian_controller` 的 `skill.grapple.qinna` → `status.cripple`（`speed −2`，`reach 1`）
  → 14−2 = **12，仍 > 7** ✗ → 不入表。
  **这是刻意的**（§3.2）：我要让那一格的读数只能由减伤解释，故把速度边界放到连穿满负重的玩家
  （10，再被 cripple 压到 8）都够不着的地方。
- **破庙**：玩家 raw 14 > 敌方上限 13（严格大于 ✓），但两个敌人的 kit（`benlei_dao` / `pudao_kan`）
  **一条 speed 修正都没有** ✗ → 不入表。

`SPEED_STATUS_CATALOG`（3 条）同样不变（本棒没碰 `data/statuses/`）。
**S-2 §6.3 点名的那个盲区仍然存在**（登记表看不见「并列 → 严格更慢」这个方向），本棒没碰它。

### 5.4 两条窄回归测试（随内容提交，判据 ④）

都在 `godot/tests/unit/test_world_encounter_trigger.gd`（本棒 owns），**没有新建任何跨 fixture 台账/registry/门**：

| 测试 | 钉什么 |
|---|---|
| `test_r1_opposite_direction_wiring_targets` | 两条 `enc.*` 各指向哪份 combat 模板（同 `test_d12_wiring_targets` / `test_y1_mid_band_wiring_targets` 的分工），红字里带本报告 §4.4 的读数 |
| `test_the_thunder_guard_actually_deals_thunder` | 雷部护法 kit 的**每一槽**都是 `element: thunder`。**没有它，把 `benlei_dao` 换成 `pudao_kan`（同为 blade·近战·单体，读数还挺像）会让「两格方向相反」这件事的唯一机制来源静默消失，而上一条测试照样全绿** |

另有三处既有断言随内容同步（都在本棒 owns）：
`test_encounter_setup.test_seed_content_loads`（42 → **44**）·
`test_world_encounter_trigger.test_seed_triggers_load`（7 → **9**）·
`test_every_mounted_tile_really_fights` 的 `checked_entries`（6 → **8**）。

---

## 六、复现

### 判据 ① / ④ 的复核命令（评审给的骨架，按本棒基线 `da64d36` 代入）

⚠️ **本棒不 commit**（棒书明令），故 `da64d36..HEAD` 是空区间；下面用「基线 → 工作树」的等价形式，
并另列 `git status --porcelain` 覆盖**未跟踪的新文件**（`git diff` 看不见它们，只看 diff 会漏掉全部 5 个新内容文件）。

```powershell
git diff --name-status da64d36 -- godot/labs/combat_lab/data/encounters godot/labs/world_tile_lab/data
git status --porcelain          -- godot/labs/combat_lab/data/encounters godot/labs/world_tile_lab/data
git diff --name-status da64d36 -- tools
git status --porcelain          -- tools
rg -n '"encounter_id"|"encounter_tables"' godot/labs/world_tile_lab/data
```

### 入库 harness

```powershell
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim escort_ironclad       --seed 1    --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim temple_thunder_guard  --seed 1001 --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs.json>
```

### 一次性探针（**刻意不入库、跑完已删**）

理由同 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 / S-2 §九。
放在 `godot/tests/unit/_r1_probe.gd` 跑（三条约束的交集，同 S-2 的 `_s2_measure.gd`）：
PostToolUse 编译门拒绝工程外的 `.gd`；`check_lab_boundary` 不扫 `godot/tests/`（脚本要 `preload` skeleton 的
`shot_runner`）；文件名不以 `test_` 开头 → GUT 不收集、`check_docs` 的「61 个测试文件」不受影响。

```gdscript
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")

# —— §二（找旋钮）：玩家侧与 seed 无关（new_game 的 player 不含随机），故每个装备集只装配一次
var state := SHOT.injected_state({"seed": 1, "owned": eq, "equip": eq}, item_defs, errors)
var template := EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENC_DIR + name + ".json"))
var setup := SkeletonWorldEncounter.assemble(state["player"], template, state["inventory"], item_defs)
for s in range(1 + offset, n + 1 + offset):     # offset 0 / 1000 = 两个不重叠窗口
    记 BattleSim.resolve(setup, s)["outcome"] 里 side=="player" 那一条的 hp_lost

# —— §四（判据 ②）：走运行时全路径，逐 seed 重新 new_game
for s in range(1 + offset, n + 1 + offset):
    var st := SHOT.injected_state({"seed": s, "owned": eq, "equip": eq}, item_defs, errors)
    st = SHOT.after_battle(st, "<enc.* 触发器 ID>", item_defs, errors)   # 内部走 world_battle_setup → battle_context
    记 120 - maxi(SkeletonGameState.player_hp(st), 0)

# 配对：两个装备集跑同一批 seed，逐场相减 → Δ 均值 + 配对 95% CI（t≈1.96）+ 逐场「同/A 更好/B 更好」场数
# §2.3 的「18 组」= 对全 23 件可装备物品做同槽两两配对 × 11 个非退化格，
#        筛「存在遭遇 X 两窗口 CI 都 <0 且存在遭遇 Y 两窗口 CI 都 >0」
```

### 验收

```powershell
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
```

---

## 七、我不同意评审或派棒人的几条

### 1. 判据 ② 本身：**它比评审以为的更容易被平凡构造满足 —— 我交的这一份就有一半是平凡的**

判据要的是「A 在场景一优于 B、在场景二次于 A，两边配对 CI 都不跨 0」。
**这个条件可以被一个纯粹的抗性标签满足，而不产生任何有趣的决策。**
极端反例：造两个敌人，一个只打雷、一个只打火，再给两件甲各挂一条对应抗性 —— 四个 CI 立刻全绿，
但玩家学到的东西是零（「看敌人的属性图标，穿对应的甲」）。**判据挡不住这个。**

**我交的这一份，破庙那一格正是这个形状。** 我仍然认为它值得做，理由有三条，**而这三条判据一条都没写**：

1. **它兑现的是已经印在界面上、却零活样本的东西** —— 「金刚不坏（罩门畏雷）」写于两个月前、
   玩家在装备面板上读得到，**而它此前恒等于一句谎话**（§2.4）。兑现一句已经印出去的话，
   与凭空发明一组抗性标签，**不是同一件事**。
2. **另一格是非平凡的**：废镖局那一格**没有任何标签可认**，它靠的是「场次长 → 挨打次数多 →
   每次挨打的定值减免线性生效」，而这条对**所有**堆防装备一致成立，不需要认出任何图标。
3. **代价是双向的且可读**：玄武重甲在废镖局值 −31，在破庙值 +64。
   **它不是「带错了没用」，是「带错了比不穿还糟」**（§3.2 的算式）。

**所以我建议下一轮的判据加一句**：不只要方向相反，还要**至少一个方向不是由单一标签匹配产生的**
—— 可以要求那一侧的机制解释是「一个连续量的积累」而不是「一个布尔命中」。
这条我做到了（废镖局），**但那是我自己加的，不是判据要求的**；换个人做同样四个 CI 全绿而毫无内容，判据分不出来。

### 2. 判据 ④「零新增通用门」：**它挡住了本棒最要紧的那条发现被守住**

本棒最硬的一条发现是「**改前 42 份 fixture 的敌方 kit 全是 `neutral`**」——
一条**跨全部 fixture 的静态事实**，而它今天**由一次性脚本量出、跑完就删了**。
判据 ④ 明令「新的跨 fixture ledger/registry/通用门零新增」，故我**没有**把它做成 T-1 那种
「从真实内容重算 + 逐位比对」的登记表。

后果是具体的：**下一个人把 `benlei_dao` 换成 `pudao_kan`，破庙那一格的两件甲会静默同向，
而 `test_r1_opposite_direction_wiring_targets` 照样全绿。**
我退而求其次加了一条**窄**测试（只钉这一份 kit 的 element），它守住了这一格，
**但守不住「全仓元素分布」这条事实**。

**我同意判据 ④ 的意图**（别再给占位产品建审计制度），**但不同意它的绝对形式**：
「随内容提交的窄测试」与「跨 fixture 台账」之间的界线，判据画在了「跨不跨 fixture」上，
而更该画的地方是「**这条事实是不是这批内容的存在理由**」。本棒这一条恰好是 ——
两格能相反的全部理由就是它。**记进 STATUS「下次建议」，本棒不做。**

### 3. 不同意派棒书的一处预设：「若找不到第二个旋钮，那意味着这个战斗系统今天只有一个有效旋钮」

**找到了，而且不止一个**（§二：18 组、三个互相正交的机制）。
但我要指出，**「找不到」这个假设本身有一个更可能的形状，而它比「只有一个旋钮」更糟**：
不是旋钮少，而是**内容库只用了旋钮的一档**。实测支持：

| 维度 | 42 份 fixture 的敌方侧取值 | 玩家装备可及区间 | 判 |
|---|---|---|---|
| `speed` | `{10, 11, 12, 13, 14, 18}` | 有效速度 `[10, 16]` | **五档全被占满** → 每一档 `speed ±N` 都在某一格上跨线 |
| `element` | **`{neutral}`** | `resists.thunder ∈ {−10000, +3000}` | **一档，且是 identity 那一档** → 整条乘区零活样本 |
| `damage_type` | **`{physical}`** | 甲的 `def` 与 `flat_reduction` | **一档** → `INTERNAL_DEFENSE_DIV` 从未生效 |

**所以真正的诊断不是「伤害公式/属性通道太窄」，而是「通道开着，没人往里放敌人」。**
这两个诊断指向完全不同的动作：前者要动引擎、要一次大决定；后者只要写一份 loadout ——
**本棒证明了后者一份就够**（`temple_thunder_guard.json` 共 11 行）。

### 4. 我自己这一棒最该被质疑的三处（先说在前面）

- **§二的读数把玩家侧归一化了**（`assemble` 用起手 build + `PLAYER_SEED_STATS` 覆盖每份 fixture
  自带的玩家占位）。这让「遭遇」成了唯一自变量，**代价是那些读数不是那些 fixture 自己的平衡读数** ——
  `pareto_boss_{control,elemental,legend}` 三份在 §二里**逐位相同**，因为它们只差玩家 build。
  **别拿 §二的数去驳任何一份 A/B fixture 的既有结论**（`--matrix` 九断言全过，那才是它们的口径）。
- **本棒一个 policy 层的数都没报**。§二/§四全部是**条件层**（已经打起来之后），
  没有乘那 70% 的空步。world_tile_lab STATUS 里写的「破庙每次进入约 10% 概率打到雷部护法」
  是 `bandit_activity 2000 × 池子 1/2` 的**算术**，**不是实测** —— 它没有经过 `TravelResolver`
  的 400 次真实出行复核，我在那里标注了这一点。
- **两份新内容的数值是手工首拍**（provisional），只按「零装备力竭率落在既有世界内容的带内」调过一轮：
  废镖局 23.50% / 21.25%（对照 `duel_rival` 28.50%、`escort_chain_grab` 22.50%）、
  破庙 7.25% / 12.50%（对照 `bamboo_ambush` 9.50%）。
  **没有跑过 `--lootsim`、没有跨 build 扫描、没有 policy 层复核。**

---

## 八、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 n：§二 200/格·窗口，§四 400/格·窗口，`--sim` 500/窗口，`--matrix` 120/格 |
| 必须报 **seed 的取法** | §一：§二是 `BattleSim.resolve(setup, s)`、s 逐场不同；§四是 `new_game(s)`（同时播 `next_seed`）→ 互不相同的骰子 |
| **不许用少量共享 seed 的样本做分布陈述** | 一律两个**互不重叠**窗口（§二 `1..200`/`1001..1200`；§四 `1..400`/`1001..1400`）；§2.3 的「18 组」判据**要求两个窗口都 CI 不跨 0**，单窗口命中的不算 |
| **0 命中报 rule of three 95% 上界** | 本报告的 0 命中只有一处：§2.1「25 份 fixture 100.00% 必死」。它是**指纹恒等**（终局 hp 向量恒为全 120 的常量）而不是点估计，故按构造结论报、不换算上界；且 §2.2 起不使用这 25 份 |
| **策略/build 相关读数必须写成「某 build 下的」** | §一整节是作用域声明；每张表都带 build + 装备 + 遭遇；§2.1 专门加了一段「必死是这个 build 的性质，不是 fixture 的性质」 |
| **不许把条件概率当无条件风险** | §一末明写「本棒一个 policy 层的数都没报」；§七-4 把 STATUS 里那个 10% 明标为**算术不是实测** |
| **引用别人报告的数字前先查它是不是陈旧事实** | §〇 的尺子自证逐位复算了 S-2 §3.2 的两行（四项全中）；§4.6 与 S-2 §5.2 逐行对照；**主动点名**本棒把 `reports/wt6_worldsim.md` 的 golden `StateHash` 改陈旧了（tile 内容进 `world.tiles`），已记进 world_tile_lab STATUS 已知问题第一条 |
| 均值精度要交代 | §四每一格都给配对 95% CI **与逐场「同/A 更好/B 更好」场数**（后者能说出 CI 说不出的事：废镖局那一格 337/400 场变好，是压倒性而非均值上的领先） |
| 改前/改后必须是同一把尺子 | §〇 末：先复算 S-2 已发表读数，四项逐位相同 |
| **「上限→可达」「都是 X→一致选了 X」「A 表答 B 问」三种量纲错自查** | ① §2.1 的「11 个非退化格」是**这个 build 下**的，不是 fixture 的性质（明写）；② §2.4 的「element 取值 `{neutral}`」我说的是**唯一的取值 = 没人选过**，**没有**把它说成「一致的选择」；③ §四是**装备通路**，`INITIATIVE_FLIP_LEDGER` 是 **status 通路**，§5.3 只用后者答后者的问题（T-1 §五-1 已声明登记表覆盖不到装备通路，本棒不越界引用） |
| 自己造成的红不许推给别人 | §5.2：`check_docs` 那一处红 **+1 就是本报告**，没有别的原因，也不是并行棒 R2 的在途改动 |

