<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（三句）
>
> **① 「出清河镇的第一步是抛硬币」这个描述不准，而且不准的方向很重要。**
> 走出清河镇这一步，**69.50% 什么都没发生**（`tile.qinghe.bamboo_road.bandit_activity = 3000`
> → 进入时掷 `[1,10000]`，只有 30.50% 真的打起来）。**打完一步之后落在 0 血的概率是 12.75%**，
> 不是 46.4%。46.4%（本棒复测 46.00%）是**条件概率**——「已经打起来了」之后的。
> 400 个 run seed、走运行时同一条路，见 §二。
>
> **② 真正的缺陷不是「抛硬币」，是「这一步几乎没有中间态」。**
> 同一批 400 个 run seed：**69.50% 停在 120 血、12.75% 停在 0 血、只有 15.75% 落在 hp∈[1,90]**。
> 派棒人要的那一段（X4 全局 31.10%）在**第一格上只占 15.75%**。
> 而且这一格的仗**比任何一格可选支线都狠**（期望失血 91.64，vs 废镖局最轻的一档 44.84）——
> **必经之路比可选支线更狠 = 内容标定倒挂。**
>
> **③ 我做出了修复、量到了它有效、但它落不了地——因为第一场仗是四个我不拥有的测试文件的夹具。**
> 重制后（**血/攻/防/速/闪五项一个字没改**）：力竭 46.00% → **15.75%**、
> hp∈[1,90] 46.00% → **56.00%**、整步落 0 血 12.75% → **3.25%**（两个独立 seed 窗口互证，§四）。
> 但它**打红 10 条测试**，分布在 `test_skeleton_main` / `test_shot_runner` /
> `test_world_encounter` / `test_game_state` —— **全部不在本棒 owns 里**，且其中一个文件
> 此刻正被另一棒（Y4）改着。按棒书「停下来报告，不要去改那些测试」，
> **我已把工作树还原到干净（GUT 2153/2153 全绿），补丁完整留在 §六，等你裁决。**

# Z-1 留档：出清河镇的第一步（2026-07-30）

## 〇、产出条件

| 项 | 值 |
|---|---|
| HEAD | `89cdfcd`。**⚠️ 作业期间树上出现了另一棒（Y4）的未提交改动**——见 §七 第 1 条 |
| 本棒最终留在树上的 | **只有本文件**。代码/数据改动**已全部还原**（`git checkout --`），收尾时 `git diff` 对本棒名下文件为空 |
| 引擎 | Godot 4.6.2-stable (official) |
| 量测工具 | ① 入库 harness `combat_lab/sim/sim_runner.gd --matrix` ② 一次性 scratchpad SceneTree 脚本（**刻意不入库**，照 X4 §五 / Y-1 §十一 先例；配方见 §八） |
| 失血口径 | `120 − max(final_hp, 0)`，同 Y-1 §三（不含 overkill），故与 D-12 / Y-1 的表可逐行对比 |

---

## 一、先把作用域钉死（本仓已为此付过三次代价）

本报告里**每一个数**都属于下面这一组限定，缺一不可：

- **玩家 build**：起手 build `SkeletonGameState.PLAYER_LOADOUT = npc.qinghe.chen_yu`；
- **玩家属性**：`PLAYER_SEED_STATS`（hp120 / inner60 / atk24 / def12 / spd14 / eva8），满血入场；
- **装备**：逐表注明（零装备 / +老铁剑 / +老铁剑+轻竹甲）；
- **seed 取法**：`SkeletonGameState.new_game(s)`，`s` 逐场不同（`new_game(s)` 把 `next_seed`
  即首战种子也播成 `s`）→ **400 场互不相同的战斗掷骰，不是同一颗骰子用 400 次**。
  凡做分布陈述处均给**两个互不重叠的窗口**（`s ∈ 1..400` 与 `s ∈ 1001..1400`）。

**并且我必须带上派棒人点名的那条限定**：
`reports/x4_waste_band_reachability.md` §二那组 `hp∈[1,90] = 31.10%`
（以及 `47.15% 打到 0 血`）是「**旧 5 个触发器各等权 400 次、且 5 组共享同一批 400 个 seed**」
的**实验混合率**，**不是**当前世界的玩家遭遇率——它等权而非按真实遭遇率加权、独立抽样单位不是 2000、
且触发器集合此后已被 Y-1 改过。**它只能用来证伪「中间血量不可达」这个否定命题。**
本报告引用 31.10% 时，只当作「这一段是设计上想去的地方」的**目标口径**，
不当作「游戏分布」，也不与本报告任何一格的读数做数值比较。

---

## 二、第一步到底是什么（policy 层，端到端，400 个 run seed）

**做法**（走运行时逐行同一条路，不手搓 state）：

```gdscript
state = SkeletonGameState.new_game(s)                       # 满血 120、起手 build、空行囊、未装备
rng    = RngService.new(SkeletonGameState.run_seed(state))  # 同运行时 _get_world_rng()
# （p1 才做）先在清河镇搜刮一次 + 把搜到的穿上，走真实 ledger→Reducer，不手搓 inventory
moved  = SkeletonGameState.move_to(state, "tile.qinghe.bamboo_road", rng)   # 唯一的邻居
enc    = moved["encounter"]                                 # ← 30% 才非空
if enc != "": state = <shot_runner.gd>.after_battle(state, enc, item_defs, errors)
记 SkeletonGameState.player_hp(state)
```

两条 policy：**p0 = 直接走**；**p1 = 先搜清河镇、把搜到的按槽位穿上，再走**
（`loot.qinghe.market_common` 的 `guaranteed` 是 `item.weapon.old_iron_sword`，
搜刮**不推进天数**、每 tile 每天一次 → 第 0 天必得一把老铁剑 + 一次加权掉落）。

| policy | n | 遭遇触发 | 期望失血 | 中位 hp | **hp = 0** | **hp∈[1,90]** | hp∈[91,119] | hp = 120 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p0 直接走 | 400 | 122/400 = **30.50%** | 27.57 | **120** | **12.75%** | **15.75%** | 2.00% | **69.50%** |
| p1 先搜镇再走 | 400 | 122/400 = 30.50% | 25.75 | 120 | 11.00% | 16.50% | 2.00% | 70.50% |

**三件事从这张表里读得出来**：

1. **「每一局的第 1 步是抛硬币」不成立**：**中位数是「毫发无伤」**。
   这一步 69.50% 是空步。真正该说的是：**这一步是一次 30% 的抽奖，而奖池里只有一张牌，
   那张牌有 46% 的概率直接把你打到 0 血。**
2. **玩家侧真正的风险数是 12.75%**（每一局开局有八分之一强的概率第一步就被打到力竭）。
3. **「先搜镇再走」几乎不值钱**：12.75% → 11.00%（Δ 1.75pp，同一批 seed 配对）。
   为什么这么小，见 §五 —— 那是伤害公式的性质，不是内容的性质。

---

## 三、这一格为什么该改：内容标定是倒挂的（条件层，400 个 run seed）

「已经打起来了」之后（`enc.qinghe.bamboo_ambush` 真打一场），起手 build、满血：

| 装备 | seed 窗口 | n | 期望失血 (95% CI) | 中位 hp | hp=0 | hp∈[1,90] | hp∈[91,119] | hp=120 |
|---|---|---:|---|---:|---:|---:|---:|---:|
| 零装备 | 1..400 | 400 | **91.64** [88.17, 95.12] | 8 | **46.00%** | 46.00% | 6.25% | 1.75% |
| 零装备 | 1001..1400 | 400 | **95.95** [92.69, 99.21] | 0 | **52.00%** | 43.00% | 4.50% | 0.50% |
| +老铁剑 | 1..400 | 400 | 87.26 | 15 | 40.25% | 49.50% | 7.25% | 3.00% |
| +老铁剑+轻竹甲 | 1..400 | 400 | 83.66 | 22 | 35.75% | 50.75% | 10.25% | 3.25% |

> **零装备那两行的 46.00% / 52.00% 就是「窗口不是性质」这条纪律的现场例子**：
> 单窗口会让人以为「差不多一半」，两窗口告诉你这个 estimate 本身有 ±3pp 量级的窗口波动。
> Y-1 引用的 53.6%（`--sim --seed 1 --runs 500`）是**第三个窗口**，与这两个同量级。

**并排看 D-12 / Y-1 已接线的每一格**（同 harness 同口径，起手 build、零装备）：

| 格 | 身份 | 期望失血 |
|---|---|---:|
| `duel_standoff`（破庙拾荒客） | 可选·安全练级点 | 3.66 |
| **`escort_loot_split`（废镖局·分赃，Y-1）** | **可选**支线·中等轻档 | **44.84** |
| **`escort_chain_grab`（废镖局·锁链手，Y-1）** | **可选**支线·中等重档 | **67.93** |
| `duel_rival`（废镖局盗宝贼） | **可选**支线·重档 | 88.74 |
| **`bamboo_ambush`（竹林道）** | **必经之路 · 每一局的第 1 步** | **91.64** |
| `skirmish_1v3`（黑风寨） | 可选·build 门 | 119.94 |

**出清河镇那一步，比玩家有权选择不去的每一格都狠**（只输给自觉设计成 build 门的黑风寨）。
这不是「难度高」，是**标定倒挂**：可选内容该覆盖难度谱，必经内容该在谱的低端。

---

## 四、我做的修复：**不许靠削血量**，实测有效

### 4.1 改了什么（`godot/labs/combat_lab/data/encounters/bamboo_ambush.json` 一个文件）

**判据先立**：hp / attack / defense / speed / evasion **五项逐位不变**（仍 75 / 18 / 7 / 12 / 6）。
改的全是**结构**与**资源曲线**：

| # | 改动 | 机制上为什么有效 |
|---|---|---|
| ① | `topology.arena.standoff` → **`topology.arena.narrow_alley`** | 窄路：`reinforce_zones` 非空（standoff 是空的），②才做得到 |
| ② | 第二个敌 → **`wave: 1`**（后到的增援） | 头一回合场上只有一个敌 → 不满足 `MobModifiers.PINCER_MIN_ATTACKERS = 2` → 那一回合没有 **+50% 夹击增伤**（`PINCER_DAMAGE_BONUS_BP = 5000`），也没有压制命中惩罚 |
| ③ | **先出场**的那个改挂既有捕网手 kit `npc.qinghe.bailian_netter` + `roles: ["controller"]` | 起手 build 第 3 槽 `skill.hidden_weapon.liuye_feidao` 的目标规则是 `priority_controller`（cd 0 / qi 0）。**controller 在前排 = 它与前三槽打同一个人（集火）；在后排 = 分火。** |
| ④ | 两敌 `inner` 25 → **16**、`qi_regen` 3 → **1** | 资源曲线（SPEC 断言 8a 那根轴）：朴刀砍 power 90 / 抛网 power 30 都要内力，耗尽后只剩普攻 `BASIC_ATTACK_POWER = 40` |

**零新 loadout / skill / status / tag**（`data/loadouts`、`data/skills`、`data/statuses` 一个字没动）。
新增两个内嵌 `character.id`（`npc.qinghe.bamboo_netter` / `npc.qinghe.bamboo_thug`，不 lint，
须登记 `docs/ids_and_tags.md`——补丁里有）；display_name「白莲捕网手」
**逐字取自既有 `display_name` 字符集**（白莲←白莲教众、捕网手←六扇门捕网手），**零新字**。

### 4.2 逐步拆解（每一步单独量过，n=200，seeds 1..200，零装备）

| 累积改动 | 期望失血 | hp=0 | hp∈[1,90] |
|---|---:|---:|---:|
| **原版**（standoff · 2× thug · inner25 · qr3）〔n=400〕 | 91.64 | 46.00% | 46.00% |
| ＋① 窄路 ＋② 第二个敌改 wave 1 | 83.03 | 36.00% | 49.50% |
| ＋③ 捕网手 role 放**前排** | **68.31** | **25.00%** | 49.00% |
| ＋④ 内力 16 / 回气 1（= 最终版） | **62.06** | **16.00%** | **57.00%** |

**③ 那一步是本棒最有意思的一格，它是纯目标规则的账**——同样两个敌、同样属性、同样窄路、
同样 wave 1，**只把捕网手 kit 与 `controller` role 从「后到的那个」换到「先出场的那个」**：

| 变体（其余逐字段相同，n=200） | 期望失血 | hp=0 |
|---|---:|---:|
| controller 在**后到**的那个身上（分火） | 84.78 | **40.50%** |
| controller 在**先出场**的那个身上（集火） | **68.31** | **25.00%** |

差 **15.5pp 力竭率**（≈3σ）。原因是执行器的槽 1→4 扫描：前三槽走 `nearest_enemy`/`all_adjacent_enemies`，
第 3 槽走 `priority_controller`。controller 在前排时四个槽打同一个目标；在后排时第 3 槽被拽走 →
**两个敌都活得更久 → 敌方总行动次数上升**。这与断言 #5（「优先集火捕网手」）是同一条机制的另一面。

> **一条诚实的话**：`status.net`（抛网 → immobilize）在这一场里**只挡移动，而这一场没有需要移动的理由**
> （两个 zone 都与玩家接触），故它今天是「看得见、但不咬人」的。捕网手在这里的真实作用有两条：
> **它带 `controller` role**（③）与**它的抛网 power 只有 30**（朴刀砍是 90）。别把它写成「网很凶」。

### 4.3 被我否掉的几个方向（都量过，留档以免下一棒重跑）

| 方向 | 读数（n=200） | 为什么否 |
|---|---|---|
| 两敌 hp 75→60 | 43.41 / hp=0 13.50% / **[1,90] 只剩 39.00% · hp=120 34.00%** | **派棒人那条判断是对的**：削血量把质量搬去了 120，不是搬进 [1,90]——第一步从抛硬币变成走过场 |
| 内力 10 / 回气 1 | 39.70 / 6.50% / [1,90] 45.50% | 同上，过软 |
| 两敌 hp 65 + ①②③ | 54.78 / 15.50% / [1,90] 48.50% | 每次过路期望代价掉到 ≈16.7 ≈ D-4a 记的每 2 天恢复 ≈15 → 走廊变成免费，破 D-2「hp 是有限预算」 |
| standoff 下只加捕网手（无窄路/无波次） | **97.62 / 54.50%** | **比原版更糟**——证明「加个捕网手」本身不是改善，方向完全由它在哪个位置决定 |

### 4.4 最终读数（两个独立窗口 × 三档装备 × 一个换 build 轴，各 400 个 run seed）

| 装备/build | 窗口 | 期望失血 (95% CI) | 中位 hp | hp=0 | **hp∈[1,90]** | hp∈[91,119] | hp=120 |
|---|---|---|---:|---:|---:|---:|---:|
| 零装备 | 1..400 | **60.52** [56.48, 64.56] | 64 | **15.75%** | **56.00%** | 17.25% | 11.00% |
| 零装备 | 1001..1400 | **57.50** [53.39, 61.61] | 67 | **15.75%** | **54.25%** | 16.00% | 14.00% |
| +老铁剑 | 1..400 | 58.85 | 65 | 15.00% | 55.75% | 18.00% | 11.25% |
| +老铁剑 | 1001..1400 | 54.62 | 70 | 13.25% | 55.00% | 16.50% | 15.25% |
| +老铁剑+轻竹甲 | 1..400 | 53.93 | 71 | 12.50% | 54.50% | 19.25% | 13.75% |
| +老铁剑+轻竹甲 | 1001..1400 | 49.87 | 76 | 10.00% | 54.25% | 17.25% | 18.50% |
| **换控制流 build**（腐骨掌谱 → `chen_yu.control`，零装备） | 1..400 | **1.99** | 120 | **0.25%** | 2.00% | 5.75% | **92.00%** |

**端到端（policy 层，与 §二 同法同 seed）**：

| policy | hp=0 | hp∈[1,90] | hp=120 | 期望失血 |
|---|---:|---:|---:|---:|
| p0 直接走 · **改前** | 12.75% | 15.75% | 69.50% | 27.57 |
| p0 直接走 · **改后** | **3.25%** | 17.25% | 73.50% | 16.29 |
| p1 先搜镇再走 · 改前 | 11.00% | 16.50% | 70.50% | 25.75 |
| p1 先搜镇再走 · 改后 | **3.00%** | 17.25% | 74.00% | 15.65 |

**一句话**：**这一格从「46% 当场打死你」变成「84% 打得赢、但平均要付 60 血」，
而 hp∈[1,90] 从 46% 升到 55%——两个独立窗口都是。**

### 4.5 九断言矩阵：改动前后逐条比对

`--matrix --seed 1 --runs 120`（42 批次），改动前后各跑一次：

| 项 | before | after |
|---|---|---|
| 断言 #1..#8 verdict | 全部通过 | **逐条相同** |
| 断言 #9（实测项） | `bamboo_ambush` 中位 7 回合 | 中位 9 回合（**唯一变化，且 #9 本就是「实测」不是「判定」**） |
| 不变量 ①②③ | 全部通过 | **全部通过** |
| ① 抽检场数 | 1344/1344 | 1344/1344 |
| ② decision 事件 | 109985/109985 | 110283/110283（战斗变长 → 事件变多） |
| ③ 报告指纹 | 5040/5040 | 5040/5040 |

机制上本该如此：`bamboo_ambush` 的 cell key 由 `1v2·normal·standoff·kill` 变成
`1v2·normal·narrow_alley·kill`，**两者都因 `1v2 ∉ MATRIX_MATCHUPS{1v1,1v3,1v6}` 判 off-matrix**
（同 `skirmish_config_*` / Y-1 两格先例），不占矩阵格；且它无 validation case → 不进 Pareto、不进 #8。

### 4.6 一条要如实记的代价

每次过竹林道的期望失血 **27.57 → 16.29**（−41%）。
Y-1 记的「竹林道↔废镖局装备 farm 环（4 天）」因此从 **44.44 → 33.08**，即每 2 天 **22.22 → 16.54**，
而 D-4a 记的每 2 天恢复 ≈15 —— **仍净负，但只剩 −1.5（原为 −7.2）**。
也就是说：**为装备去刷废镖局这条环，现在几乎是免费的了。**
我认为这个代价该由**废镖局那一格自己**（Y-1 的标定）承担，而不是由**每一局都必须走的走廊**承担，
但这条账不该藏起来——它是本次改动的真实副作用。

---

## 五、为什么「出门前先做准备」在 v1 里天然不值钱（这条比上面的修复更要紧）

派棒人的第 1 条要求是「玩家在第一次出门之前要有可做的准备或选择」。
**准备是存在的**：第 0 天站在清河镇可以搜刮一次（**不推进天数**），
`loot.qinghe.market_common` 的 `guaranteed` 是老铁剑，外加一次加权掉落
（金创药 60 / 回魄丹 14 / 老铁剑 12 / 轻竹甲 10 / 流风刀 6，共 102 权重）。
**问题是它几乎不改变任何东西**——而原因在伤害公式里，不在内容里：

`DamagePipeline.resolve` 的 S5：`raw = max(power + eff_attack − eff_defense, 1)`，
`power ∈ [30, 120]`（普攻 40 / 朴刀砍 90 / 寒潭掌 120），`attack ≈ 24`、`defense ≈ 12`。

- 老铁剑 `attack +8` → 玩家一击的 `atk_side` 由 `90+24=114` 变成 `122`，**+7.0%**；
- 轻竹甲 `defense +3` → 敌人一击的 `raw` 由 `90+18−12=96` 变成 `93`，**−3.1%**。

**装备的 stat_mods 相对 power 是个位数百分比。** 实测吻合：三档装备在**改前**是
46.00% → 40.25% → 35.75%（相对 −22%），在**改后**是 15.75% → 15.00% → 12.50%（相对 −21%）——
**相对杠杆没变，因为它由公式决定，不由这一场的设计决定。**

而且第 0 天真正拿得到的只有**老铁剑**（轻竹甲要么是 10/102 的市集掉落、
要么挂在竹林道自己的掉表上 = 得先过这一步才搜得到）。所以 p1 相对 p0 只值 **1.75pp**。

**推论（我认为这是本棒最该被记住的一条）**：
**在当前伤害公式与当前物品数值下，任何遭遇内容层面的设计都无法让「出门前的准备」变得重要。**
杠杆有且只有三处，**全都不在本棒 owns 里**：

1. **物品数值**（`loot_lab/data/items/*.json` 的 `stat_mods` 量级）——+8 攻要变成 +30 攻才够；
2. **伤害公式的属性权重**（`DamagePipeline` S5 里 `power` 与 `attack/defense` 的相对量级）；
3. **世界屏不显示 stat_mods**（`world_screen.gd` 的按钮文案只有「配上 <名字>（<槽位>）」）——
   **玩家看不见老铁剑是 `攻+8/速−1`**，所以哪怕数值够大，「装还是不装」今天也不是一个**可判断**的选择。

第 3 条尤其要紧：**没有第 3 条，前两条做了也只是运气。**

---

## 六、为什么落不了地：第一场仗是四个测试文件的夹具

把 §4.1 那份改动放进树里跑全量 GUT：**10 条红，分布在 4 个文件，全部不在本棒 owns 里。**

| 文件 | 红的用例 | 根因 |
|---|---|---|
| `godot/tests/unit/test_skeleton_main.gd` | `test_hp_persists_into_the_next_battle` · `test_world_screen_shows_hp_over_an_unratcheted_max` · `test_the_report_on_screen_and_the_one_in_the_save_are_the_same_battle` · `test_a_spent_player_can_neither_travel_nor_scavenge` · `test_after_a_real_fight_knocks_the_player_out_there_is_still_a_priced_way_forward` | 5 条都把「**默认 `next_seed=1` 打竹林道埋伏 = 阵亡**」当**前提夹具**（用它构造一个力竭 state 去测 D-13 力竭闸 / X6 起身）。改后 seed 1 的终局是 hp **65** |
| `godot/tests/unit/test_shot_runner.gd` | `test_after_battle_reaches_the_spent_state_the_dead_end_shot_needs` · `test_a_spent_player_cannot_be_posed_starting_another_world_battle` · `test_after_battle_refuses_to_fight_while_spent` | 同上（截图配方依赖「默认种子这场埋伏必阵亡」） |
| `godot/tests/unit/test_game_state.gd` | `test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp` | 同上。**⚠️ 这个文件此刻正被另一棒（Y4）改着** |
| `godot/tests/unit/test_world_encounter.gd` | `test_assemble_keeps_player_identity_and_position` | 断言 `assemble` 保留模板玩家站位，而**站位字面量写死成 `"player_line"`**（standoff 的 zone 名）。改成窄路后是 `"player_stand"` |

**两组红的性质完全不同，要分开说**：

- **后一组（1 条）是真耦合**：那条测试要证的性质（「assemble 保留模板站位」）是对的，
  只是它把「模板站位」这个**内容值**抄成了字面量。正确修法是从模板读期望值，或换一个 fixture 模板。
- **前一组（9 条）不是在测竹林道**：它们要测的是 D-13 力竭闸、X6 起身、hp 跨场持久、
  存档与屏读同一份战报。「竹林道 seed 1 会把人打死」只是它们**顺手拿来的一个死亡制造器**。
  **而且这些测试自己就写明了该怎么修**：

  > `test_skeleton_main.gd:3316` —「前提：默认种子那一场埋伏玩家阵亡（**不再成立时本条要红着提醒换 seed/遭遇**）」
  > `test_shot_runner.gd:552` —「截图配方依赖「默认 next_seed 下这场埋伏必阵亡」——**不再成立时本条要红着提醒重挑遭遇/种子**」

  **它们正在按设计工作**：红了，并且指着「换 seed 或换遭遇」。只是那个动作的执行者不是我。

### 这条路的两个替代走法我也试了，**都被别的钉子挡住**

| 走法 | 结果 |
|---|---|
| **① 往 `bamboo_road.encounter_tables` 加第二条触发器**（Y-1 记的那笔债） | **打红**：`test_skeleton_main.test_world_rng_cursor_persists_and_continues_across_reload`（`["battle"] expected to equal ["world"]` + `[2] expected to equal [1]`）。**Y-1 那条 30% 概率的预测是对的，而且这一次命中了**。隔离实验：把池子改成 `["enc.qinghe.bamboo_ambush", "enc.qinghe.bamboo_ambush"]`（同一条重复一次，只让 `RngStream.pick_weighted` 多消费一次），单跑该文件 126 条里恰好红这一条 |
| **② 抬 `bamboo_road.bandit_activity`**（3000 → 5000，让第一步不再是 70% 空步） | `test_skeleton_main` **绿**、`test_game_state` **绿**，但 **`test_world_screen` 红**：它把邻居按钮文案的期望值写死成「竹林道（明知 · 匪患 **30%**）」（`test_world_screen.gd:389-390` 的 `% [30]`）。**⚠️ 这个文件此刻也正被 Y4 改着** |

**所以三条路——加牌、抬遭遇率、改这一场——各自撞上一枚不同的、都不在本棒 owns 里的钉子。**
这三枚钉子加起来就是「竹林道为什么一直没人动」的完整答案。

### 补丁在哪

完整改动（3 个文件：遭遇模板 + `docs/ids_and_tags.md` 登记 + `test_world_encounter_trigger.gd`
的形状钉与实测更新）已存为 `git diff` 补丁：

```
C:/Users/yp/AppData/Local/Temp/claude/E--Documents-Dev-Jianghu/296ecfa7-e789-4ed6-9089-af3f604034b1/scratchpad/z1_change.patch
```

授权后要一并改的**不在本棒 owns 里**的东西（共 4 个文件、约 10 处）：

1. `test_world_encounter.gd:145` —— `"player_line"` → 从模板读，或换 fixture；
2. `test_skeleton_main.gd` 5 处 / `test_shot_runner.gd` 3 处 / `test_game_state.gd` 1 处 ——
   把「制造一个死亡」的 fixture 换掉：最省事的是改用 `enc.qinghe.blackwind_patrol`
   （X4 实测新游戏玩家 **399/400 阵亡**，是全世界最稳的死亡制造器，且它是死路支线、
   不承担「第一步」的设计责任），或改 seed；
3. `godot/labs/world_tile_lab/CONTRACT.md:18` 那一行的
   「`bamboo_ambush` … 胜 53.6% / 期望失血 92.18」会立即变成陈旧事实（本棒无权改它）。

---

## 七、我不同意派棒人的四条

### 1. 「主树归你，没有别的 agent 在跑」——**作业期间不成立了**

本棒开工时 `git status` 为空（HEAD `89cdfcd`）。作业中途树上出现了另一棒（自称 Y4，
在 `battle_log.gd` 的注释里署名）的未提交改动：
`skeleton_lab/battle_log.gd` · `skeleton_lab/game_state.gd` · `skeleton_lab/screens/world_screen.gd` ·
`tests/unit/test_game_state.gd` · `tests/unit/test_world_screen.gd`。
**这直接影响了本棒的收尾决策**：我原本可以把改动留在树上让你裁决，
但那样会给 Y4 留下 10 条与它无关的红（其中一条正落在它自己正在改的 `test_game_state.gd` 上）。
**故我选择还原工作树**。另外，棒书给的基线「GUT 2151 条」在开工时实测已是 2153（Y4 的 +2），
本报告里所有「全绿」都是指 **2153/2153**。

### 2. 「起手 build 胜率 53.6%，而 46.4% 当场打到 0 血 —— 也就是每一局的第 1 步是抛硬币」——**这句话缺一个乘数**

46.4% 是**条件概率**。第一步的**无条件**风险是 `30.50% × 46.00% = 12.75%`（实测 12.75%，§二）。
差 3.6 倍。而且第一步的**中位结果是毫发无伤**（69.50% 停在 120 血）。
**这不是措辞问题**：如果按「第 1 步是抛硬币」去设计，你会去削那一场的难度；
而按实测去设计，你会发现**更该动的是「70% 什么都不发生」**——因为派棒人自己的第 2 条要求
（落在 hp∈[1,90]）在第一格上只有 **15.75%**，而**限制它的不是那一场有多狠，是那一场压根不发生**。
（抬 `bandit_activity` 正是那条路，被 §六 的钉子②挡住。）

### 3. 「玩家还没有任何装备、任何秘籍、任何选择余地」——**装备那一半不成立，但结论比你说的更糟**

第 0 天站在清河镇**可以**搜刮（不花天数），且老铁剑是 `guaranteed`。所以
「零装备」是一个**玩家不必落入的配置**，而 D-12/Y-1/X4 至今所有「起手 build」读数都测在那上面。
**但这不构成反驳你**——因为我量了：那把剑值 **1.75pp**（§二 p0 vs p1）。
**真相不是「玩家有选择」，是「玩家有一个不值钱的动作」**，而它不值钱的原因在伤害公式里（§五）。
**这比「没有选择」更糟**：一个存在、免费、且必须做（无下行风险）、但几乎无效的动作，
是一份**摆设**，它会训练玩家认为准备无用。

### 4. 「不要发明新的验证机制」——**我遵守了，但要指出这一棒被挡住恰恰是因为旧机制没有分层**

本棒零新门、零新台账、零方法论文档；新增的唯一一条断言是普通 GUT
（`test_the_first_step_out_of_town_is_not_a_pile_of_hp`，钉住 §4.1 那四条结构决定 +
「五项属性逐位不变」这条判据），在我 owns 的文件里。
但 §六 说明了一件事：**这个仓库把「游戏内容的具体数值」直接焊进了「测机制的测试」的前提里。**
9 条红没有一条是在测竹林道——它们只是需要一个死人。
**这不是要加门能解决的问题，恰恰相反**：它是「测试把内容当夹具」的耦合，
解法是内容层给这些测试提供一个**稳定的死亡制造器**（黑风寨 399/400 就是现成的），
而不是让「第一场仗必须能杀死玩家」成为一条没人声明过的隐性约束。
**今天它是隐性的**：没有任何一处文档写着「竹林道 seed 1 必须阵亡」，
但树上有 9 条测试在替它站岗。

---

## 八、复现

### 入库 harness（§4.5 的矩阵对比）

```powershell
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --matrix --seed 1 --runs 120 --out <abs.json>
```

### 世界路径量测（§二 / §三 / §4.2 / §4.4）—— 一次性 scratchpad SceneTree 脚本，**刻意不入库**

理由同 X4 §五 / Y-1 §十一：它调的全是既有 public 入口，把它变成第八个 harness 只会多一份要维护的东西。

```gdscript
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")

# —— 条件层（§三/§4.4）：满血新游戏玩家 × 指定装备 × 打这一场
for s in range(1 + offset, runs + 1 + offset):          # offset 0 / 1000 = 两个独立窗口
    var spec := {"seed": s, "equip": [...]}             # 换 build 轴：spec["learn"] = ["item.manual.fugu_zhang_pu"]
    var state := SHOT.injected_state(spec, item_defs, errors)   # 走真实 LtLootLedger→Reducer
    # 换 build 轴：state = SkeletonGameState.set_loadout(state, "npc.qinghe.chen_yu.control")   # 吃 G1 门限
    state = SHOT.after_battle(state, "enc.qinghe.bamboo_ambush", item_defs, errors)  # 运行时同一条路
    记 SkeletonGameState.player_hp(state)

# —— policy 层（§二）：端到端第一步，含「没触发」那一支
for s in range(1, 401):
    var state := SkeletonGameState.new_game(s)
    var rng := RngService.new(SkeletonGameState.run_seed(state))
    # p1：SkeletonGameState.scavenge(state, loot_tables[tile_loot_table_id(state, "tile.qinghe.town")], rng)
    #     → 按槽位取「攻+2×防」最高的那件，LtLootLedger.equip → Reducer.apply
    var moved := SkeletonGameState.move_to(state, "tile.qinghe.bamboo_road", rng)
    if String(moved["encounter"]) != "":
        state = SHOT.after_battle(moved["state"], String(moved["encounter"]), item_defs, errors)
    记 SkeletonGameState.player_hp(state)
```

### 游标钉的隔离实验（§六 走法①）

```powershell
# 把 bamboo_road.json 的 encounter_tables 改成 ["enc.qinghe.bamboo_ambush", "enc.qinghe.bamboo_ambush"]
# （同一条重复一次 —— 只让 pick_weighted 从「单项池零消费」变成「多项池多抽一次」，别的什么都不变）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gselect=test_skeleton_main.gd -gdir=res://tests/unit -gexit
# → 126 条里恰好红 test_world_rng_cursor_persists_and_continues_across_reload
```

---

## 九、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 `n`；主表 400/格，变体扫描 200/格且逐表注明 |
| 必须报 **seed 的取法** | §一：`new_game(s)`，`s` 逐场不同（`next_seed` 被播成 `s`）→ 400 场互不相同的骰子 |
| **不许用少量共享 seed 的样本做分布陈述** | 主结论（§三 零装备 / §4.4）都给**两个互不重叠的窗口**；§三第二行 52.00% vs 第一行 46.00% 就是本报告自己给出的「窗口不是性质」的证据 |
| **0 命中报 rule of three 95% 上界** | 本报告**没有任何一格是 0 命中**（最低的是换控制流 build 的 1/400 = 0.25%，是实测计数不是 0），故未用到该写法 |
| **策略/build 相关读数必须写成「某 build 下的」** | §一整节是作用域声明；每张表都带 build + 装备状态；§二两行都带 policy 名（p0/p1） |
| **引用 X4 那组数必须带派棒人点名的限定** | §一末：等权 / 共享 seed / 触发器集合已变，只能用来证伪否定命题 |
| 均值精度要交代 | §三 / §4.4 给 95% CI；变体扫描表刻意不给 CI（n=200，只用来排序不用来定值） |
| hp 跨场持久（D-2）要体现 | §二 / §4.4 全部报**终局 hp 分布**而不只是胜负；§4.6 把「每次过路的期望代价」换算进 D-4a 的恢复账 |
