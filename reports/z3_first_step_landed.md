<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（四句）
>
> **① Z-1 的补丁落地了，读数逐位复现。**
> 竹林道那一场：期望失血 **91.65 → 60.52**、力竭 **46.00% → 15.75%**、hp∈[1,90] **46.00% → 56.00%**
> —— 与 Z-1 §4.4 的表**逐格相同**（血/攻/防/速/闪五项一位没动，仍 75/18/7/12/6）。
> 第二个窗口（`s ∈ 1001..1400`）同样逐格相同。**我的复现不是「差不多」，是同一个数。**
>
> **② 端到端第一步的无条件风险：12.75% → 3.25%（窗口一）· 13.75% → 5.25%（窗口二）。**
> 这是**无条件**的（含 69.50% / 72.25% 「什么都没发生」那一支），不是那 46% 的条件概率。
>
> **③ 「第一场仗必须能杀死玩家」这句话现在写下来了，而且它有名字、有一条断言守着。**
> 9 条测试不再各自赌「必经之路那一场够狠」，它们引用同一个常量
> `SPENT.KILLS_A_FRESH_PLAYER`；夹具软了，先红的是**点名它的那一条**，红字附替补名单。
>
> **④ 但我不认为这就消掉了那条隐性约束 —— 它只是从「九处无名」变成了「一处具名」。**
> 派棒人担心的「搬家」是**对的**，我在 §五 说明为什么今天只能做到这一步、
> 以及真正消掉它需要什么（不是加门）。

# Z-3 留档：第一步落地了，顺带给「我需要一个死人」这件事起了个名字（2026-07-30）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `789a13c`（九道门全绿、GUT **2153 / 61 scripts**，开工时独立复现） |
| 引擎 | Godot 4.6.2-stable (official) |
| 量测工具 | ① 入库 harness `combat_lab/sim/sim_runner.gd`（`--sim` / `--matrix`）② 一次性 scratchpad SceneTree 脚本（**刻意不入库**，照 X4 §五 / Y-1 §十一 / Z-1 §八 先例；配方见 §七） |
| 失血口径 | `120 − max(final_hp, 0)`，同 Y-1 §三 / Z-1（不含 overkill），故与 D-12 / Y-1 / Z-1 的表可逐行对比 |
| ⚠️ 并行棒 | 作业中途树上出现 Z-4 的未提交改动（`main.gd` / `world_screen.gd` / `battle_log.gd` / `test_world_screen.gd` / `test_battle_log.gd` / `skeleton_lab/CONTRACT.md`）。**收尾时的 GUT 2162 含它的 +8**（本棒 +1） |

## 一、作用域（本仓已为此付过四次代价，逐条钉死）

本报告里**每一个数**都属于下面这一组限定，缺一不可：

- **玩家 build**：起手 build `SkeletonGameState.PLAYER_LOADOUT = npc.qinghe.chen_yu`；
- **玩家属性**：`PLAYER_SEED_STATS`（hp120 / inner60 / atk24 / def12 / spd14 / eva8），满血入场；
- **装备**：逐行注明（零装备 / +老铁剑 / +老铁剑+轻竹甲）；
- **seed 取法**：`SkeletonGameState.new_game(s)`，`s` 逐场不同（`new_game(s)` 把 `next_seed`
  即首战种子也播成 `s`）→ **400 场互不相同的战斗掷骰，不是同一颗骰子用 400 次**。
  凡做分布陈述处均给**两个互不重叠的窗口**（`s ∈ 1..400` 与 `s ∈ 1001..1400`）。
- **0 命中的处理**：本报告只有一格是 0 命中 —— 探针窗口（run seed 1..40）里黑风寨巡逻队的
  **幸存者 0 例**。按 rule of three，该窗口上「幸存率」的 95% 上界是 `3/40 = 7.50%`；
  更宽的窗口（1..400）实测 1 例幸存（0.25%），故 7.50% 是一个**保守**上界而不是唯一证据。
  其余每一格都是非零计数。

**并且必须带上派棒人点名的那条限定**：
`reports/x4_waste_band_reachability.md` §二那组 `hp∈[1,90] = 31.10%` / `47.15% 打到 0 血`
是「**旧 5 个触发器各等权 400 次、且 5 组共享同一批 400 个 seed**」的**实验混合率**，
**不是**当前世界的玩家遭遇率（等权而非按真实遭遇率加权、独立抽样单位不是 2000、触发器集合此后已被
Y-1 与本棒改过）。**它只能用来证伪「中间血量不可达」这个否定命题**，本报告不与它做任何数值比较。

---

## 二、A：给「我需要一个死人」这件事起个名字

### 2.1 病灶复述（Z-1 的诊断，本棒完全同意）

> **「第一场仗必须能杀死玩家」是一条没人声明过、却有 9 条测试在站岗的隐性约束。**

9 条分布在 `test_skeleton_main`(5) / `test_shot_runner`(3) / `test_game_state`(1)，
全部把「默认 `next_seed = 1` 打 `enc.qinghe.bamboo_ambush` = 阵亡」当作**制造力竭 state 的夹具**。
没有一条在测竹林道。约束不在任何 SPEC / CONTRACT / STATUS 里，
而红字只会说「hp 不是 0」——**没有一条说得出「你动了死亡制造器」**。

### 2.2 落地的形状

**一个不被 GUT 收集的助手文件**（文件名不以 `test_` 开头 → `gut.gd:_file_prefix` 不收它；
也因此**不会动 `check_docs` 的「61 个测试文件」**，那个数写死在 README 里而 README 不在本棒 owns）：

```
godot/tests/unit/spent_state_fixture.gd
```

三份测试各 `preload` 它一次，声明处就是一句话：

```gdscript
## **「我需要一个力竭（hp = 0）的 state」的唯一具名出处**（Z-3；病史与守不住什么见该文件头）。
const SPENT := preload("res://tests/unit/spent_state_fixture.gd")
```

它导出三样东西：

| 名字 | 是什么 |
|---|---|
| `KILLS_A_FRESH_PLAYER` | `"enc.qinghe.blackwind_patrol"`。**名字说的是用途，不是叙事身份。** |
| `deaths_over_run_seeds(enc, n)` | 「它还杀不杀得动人」**可被一条断言当场量出来**（走消费方同一条 `build_setup` + `BattleSim.resolve`，不另建估算器） |
| `lethality_report(n)` | **只在要红的时候才调**：同一台探针量遍全部世界遭遇，产出替补名单 |

### 2.3 守它的那条断言

`test_skeleton_main.test_the_death_fixture_still_kills_a_fresh_player`：

```gdscript
	var deaths: int = SPENT.deaths_over_run_seeds(SPENT.KILLS_A_FRESH_PLAYER, SPENT.PROBE_RUNS)
	# **名单只在要红的时候才扫**（每个候选各 PROBE_RUNS 场，比守卫本身贵一个数量级）。
	var replacements: String = "" if deaths >= SPENT.PROBE_MIN_DEATHS \
		else "\n            同一台探针下各世界遭遇的杀伤数（挑一个满的换上去）：" \
			+ SPENT.lethality_report(SPENT.PROBE_RUNS)
	assert_gte(deaths, SPENT.PROBE_MIN_DEATHS,
		("死亡制造器 '%s' 不再可靠：run seed 1..%d 里只有 %d 场把满血新游戏玩家打死。\n"
			+ "            **这不是这一条测试的问题** —— 本仓有 9 条用例需要一个力竭 state，"
			+ "它们全靠这一场；不换掉它，那 9 条会在接下来逐条转红，而红字只会说「hp 不是 0」。%s")
			% [SPENT.KILLS_A_FRESH_PLAYER, SPENT.PROBE_RUNS, deaths, replacements])
	# **对照**：同一台探针打竹林道埋伏必须数不满。
	var ambush_deaths: int = SPENT.deaths_over_run_seeds("enc.qinghe.bamboo_ambush", SPENT.PROBE_RUNS)
	assert_lt(ambush_deaths, SPENT.PROBE_RUNS, ...)
```

**对照组是这条测试的一半。** 只钉「40/40 全死」会被「探针把每一场都数成阵亡」满足
（`deaths_over_run_seeds` 数错、`final_player_hp` 读不到玩家单位都会产出那个失败值 ——
后者的默认返回值刻意写成 **999** 而不是 0，正因为 0 同时是「读取失败」与「被打空了血」的值）。
故同一台探针必须在**重制后的竹林道**上数不满：实测 **4/40**。

**零新门、零新台账、零新 `tools/check_*.py`、零新测试文件。** 一个常量 + 一条普通 GUT 断言。

### 2.4 选它的实测依据

| 遭遇 | run seed 1..400 打死满血新游戏玩家 | run seed 1..40（探针窗口） |
|---|---:|---:|
| **`enc.qinghe.blackwind_patrol`（选中）** | **399 / 400 = 99.75%** | **40 / 40** |
| `enc.qinghe.jingang_trial`（破庙 boss） | 252 / 400 = 63.00% | — |
| `enc.qinghe.escort_looter` | 108 / 400 = 27.00% | — |
| `enc.qinghe.escort_chain_grab` | 94 / 400 = 23.50% | — |
| `enc.qinghe.bamboo_ambush`（**重制后**） | 63 / 400 = 15.75% | 4 / 40 |
| `enc.qinghe.escort_loot_split` | 43 / 400 = 10.75% | — |
| `enc.qinghe.temple_scavenger` | 0 / 400 = 0.00% | — |

口径：起手 build、满血、**零装备**、`build_setup` 装配、战斗种子 = run seed。
黑风寨那 1 例幸存出现在 **run seed 389**（终局 hp 29）—— 不在探针窗口内，故 40/40 不是运气。

**为什么门限是「全中」而不是给容差**：本夹具要挡的失败模式正是**悄悄变软**。
「40 场里有 1 场活下来了」是那件事的第一个信号，此时消费方那 9 条还没开始零星转红。

### 2.5 可读性：一条改前 / 改后对照

`test_skeleton_main.test_a_spent_player_can_neither_travel_nor_scavenge`（D-13 的验收核心）。

**改前**：

```gdscript
	# ---- 走进埋伏，被打到 0 血（**经真实结算路径**，不手搓 state）----
	(fresh_neighbors.get_child(0) as Button).pressed.emit()   # 清河镇 → 竹林道，seed 1 触发埋伏
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：这一步真的打起来了")
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "前提：打完回世界屏")
	assert_eq(SkeletonGameState.player_hp(main.game_state()), 0,
		"前提：默认 build 打竹林道埋伏（next_seed=1）实测阵亡 → hp 落盘 0。…")
```

**改后**：

```gdscript
	# ---- 走到竹林道（真出行），在那里打一场**赢不了的仗**被打到 0 血（**经真实结算路径**，不手搓 state）----
	# **Z-3：「制造一个死人」这件事从此有名字**，不再指望必经之路那一场恰好够狠 —— 竹林道重制之后
	# 默认 run seed 那一场玩家带伤活着走出来（hp 65），而本条要的从来就不是竹林道，是一个力竭 state。
	(fresh_neighbors.get_child(0) as Button).pressed.emit()   # 清河镇 → 竹林道
	if main.current_screen_id() == SkeletonScreen.BATTLE:
		await get_tree().process_frame
		(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "前提：真出行已落位竹林道")
	main._enter_world_battle(SPENT.KILLS_A_FRESH_PLAYER)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：夹具那一场真的打起来了")
	…
	assert_eq(SkeletonGameState.player_hp(main.game_state()), 0,
		"前提：夹具那一场（%s）把玩家打到 0 血 …；"
		+ "而「夹具还杀不杀得动人」由 `test_the_death_fixture_still_kills_a_fresh_player` 单独钉")
```

**可读性上真正变了的是三件事**（不是行数）：

1. **意图从注释升进了代码。** 改前「为什么这一步会死人」只存在于注释与一个隐式事实里；
   改后 `_enter_world_battle(SPENT.KILLS_A_FRESH_PLAYER)` 这一行**自己**说出了它在干什么。
2. **arrange 与被测性质分离了。** 「走到竹林道」是这条测试真需要的（它接着要断言那一格可搜），
   「制造一个死人」不是 —— 改前两件事挤在同一次按钮点击里，改后是两行。
3. **红字有了归属。** 改前 9 条一起红、每条说「hp 不是 0」；改后先红的是点名夹具的那一条，
   且它带着替补名单。**其余 9 条的断言 message 里现在都写着「本条不该是第一个红的」。**

**代价，如实记**：改后这条测试里，「在竹林道被黑风寨巡逻队打倒」**叙事上是假的**
（那支巡逻队不会出现在竹林道）。它换来的是**机制事实为真**：一场经 `_enter_world_battle`
真结算的败仗，`record` / `next_seed` / `battles_fought` 全部真落账 —— 而这正是该测试要的东西
（手搓 `hp = 0` 会绕过它们，那是 D3/G5 病灶的形状）。我认为这笔交换划算，但它是一笔交换。

---

## 三、B：Z-1 补丁的复现

### 3.1 改了什么（`godot/labs/combat_lab/data/encounters/bamboo_ambush.json` 一个文件）

**hp / attack / defense / speed / evasion 五项逐位不变**（仍 75 / 18 / 7 / 12 / 6）。

| # | 改动 | 机制上为什么有效 |
|---|---|---|
| ① | `topology.arena.standoff` → **`topology.arena.narrow_alley`** | 窄路的 `reinforce_zones` 非空（standoff 是空的），② 才做得到 |
| ② | 第二个敌 → **`wave: 1`** | 头一回合场上只有一个敌 → 不满足 `MobModifiers.PINCER_MIN_ATTACKERS = 2` → 那一回合没有 +50% 夹击增伤（`PINCER_DAMAGE_BONUS_BP = 5000`） |
| ③ | **先出场**那个改挂既有捕网手 kit `npc.qinghe.bailian_netter` + `roles: ["controller"]` | 起手 build 第 3 槽 `skill.hidden_weapon.liuye_feidao` 的目标规则是 `priority_controller` → controller 在前排 = 四个槽集火同一人 |
| ④ | 两敌 `inner` 25 → **16**、`qi_regen` 3 → **1** | 资源曲线（断言 8a 那根轴）：朴刀砍 power 90 / 抛网 power 30 都要内力，耗尽后只剩普攻 `BASIC_ATTACK_POWER = 40` |

**零新 ID**（这一条与 Z-1 的补丁不同，是本棒的收紧）：
Z-1 的补丁新增了两个内嵌 `character.id`（`npc.qinghe.bamboo_netter` / `bamboo_thug`）并要求登记
`docs/ids_and_tags.md`。本棒**改用既有 ID**：捕网手用 `npc.qinghe.bailian_netter`
（既有 loadout `character_id`，已登记）+ 既有 display_name「白莲捕网手」（逐字取自
`encircle_breakout_default.json`，**零新字** → 缺字门不受影响）；第二个敌沿用
`npc.qinghe.bailian_thug_b`。于是**硬约束 ④ 无需任何登记动作**，
`docs/ids_and_tags.md`（不在本棒 owns）一个字不用改。

### 3.2 条件层：已经打起来了之后（起手 build、满血）

**改前**（我在动手之前先跑的基线）：

| 装备 | 窗口 | n | 期望失血 [95% CI] · sd | 中位 hp | hp=0 | hp∈[1,90] | hp∈[91,119] | hp=120 |
|---|---|---:|---|---:|---:|---:|---:|---:|
| 零装备 | 1..400 | 400 | **91.65** [88.17, 95.12] · sd 35.43 | 8 | **46.00%** | 46.00% | 6.25% | 1.75% |
| 零装备 | 1001..1400 | 400 | **95.95** [92.69, 99.21] · sd 33.29 | 0 | **52.00%** | 43.00% | 4.50% | 0.50% |
| +老铁剑 | 1..400 | 400 | 87.26 · sd 37.41 | 15 | 40.25% | 49.50% | 7.25% | 3.00% |
| +老铁剑+轻竹甲 | 1..400 | 400 | 83.66 · sd 38.52 | 22 | 35.75% | 50.75% | 10.25% | 3.25% |

**改后**：

| 装备 | 窗口 | n | 期望失血 [95% CI] · sd | 中位 hp | hp=0 | hp∈[1,90] | hp∈[91,119] | hp=120 |
|---|---|---:|---|---:|---:|---:|---:|---:|
| 零装备 | 1..400 | 400 | **60.52** [56.48, 64.56] · sd 41.21 | 64 | **15.75%** | **56.00%** | 17.25% | 11.00% |
| 零装备 | 1001..1400 | 400 | **57.50** [53.39, 61.61] · sd 41.95 | 67 | **15.75%** | 54.25% | 16.00% | 14.00% |
| +老铁剑 | 1..400 | 400 | 58.85 · sd 40.77 | 65 | 15.00% | 55.75% | 18.00% | 11.25% |
| +老铁剑+轻竹甲 | 1..400 | 400 | 53.93 · sd 40.42 | 71 | 12.50% | 54.50% | 19.25% | 13.75% |

### 3.3 与 Z-1 的逐格比对：**八格里七格逐位相同，第八格差 0.01**

| 格 | Z-1 报的 | 本棒实测 | 差 |
|---|---|---|---|
| 改前 · 零装备 · 1..400 · 期望失血 | 91.64 | **91.65** | +0.01（四舍五入；CI 与四档占比逐位相同） |
| 改前 · 零装备 · 1001..1400 | 95.95 / 52.00% / 43.00% | **同** | 0 |
| 改前 · +剑 / +剑+甲 | 87.26 / 83.66 | **同** | 0 |
| **改后 · 零装备 · 1..400** | **60.52** [56.48, 64.56] · 15.75% · 56.00% | **同** | **0** |
| **改后 · 零装备 · 1001..1400** | **57.50** [53.39, 61.61] · 15.75% · 54.25% | **同** | **0** |
| 改后 · +剑 / +剑+甲 | 58.85 / 53.93 | **同** | 0 |
| 端到端 p0 · 改前 / 改后（窗口一） | 27.57 / 16.29 · 12.75% → 3.25% | **同** | 0 |

**Z-1 的读数经得起复现。** 唯一的 0.01 是显示取整，不是实验差异
（CI 上下界与四档占比若有实质差异，它们也会跟着变，而它们逐位相同）。

**`--sim` 同 harness 的胜率**（D-12 口径，`--sim --seed 1 / 1001`，各 500 场）：
**84.60% / 84.80%**（此前 53.6%）；中位回合 **9**（此前 7）。

### 3.4 九断言矩阵：`--matrix --seed 1 --runs 120`

| 项 | 读数 |
|---|---|
| 格覆盖 | 9/36（42 批次） |
| 断言 #1..#8 | **全部通过** |
| 断言 #9 | 实测（`bamboo_ambush` 中位 9 回合，此前 7） |
| 不变量 ① | 通过（1344/1344 抽检 hash 一致） |
| 不变量 ② | 通过（110283/110283 decision 带来源与 rule_fire） |
| 不变量 ③ | 通过（源码门 19 份 `.gd` + 报告指纹 5040/5040） |

**与 Z-1 §4.5 的「after」列逐格相同**（含 110283 与 5040 这两个计数）。
机制上本该如此：cell key 由 `1v2·normal·standoff·kill` 变成 `1v2·normal·narrow_alley·kill`，
两者都因 `1v2 ∉ MATRIX_MATCHUPS{1v1,1v3,1v6}` 判 off-matrix，不占矩阵格；且它无 validation case。

---

## 四、C：第一步的端到端数（**无条件**，不是条件概率）

走运行时逐行同一条路（`new_game(s)` → `RngService.new(run_seed(state))` → `move_to("tile.qinghe.bamboo_road")`
→ 触发才打），**含 70% 那一支「什么都没发生」**。policy = p0（直接走，不先搜镇）。

| 窗口 | n | 遭遇触发 | 期望失血 · sd | 中位 hp | **hp = 0** | hp∈[1,90] | hp∈[91,119] | hp = 120 |
|---|---:|---:|---|---:|---:|---:|---:|---:|
| **改前** 1..400 | 400 | 122/400 = 30.50% | 27.57 · 45.81 | 120 | **12.75%** | 15.75% | 2.00% | 69.50% |
| **改前** 1001..1400 | 400 | 111/400 = 27.75% | 25.82 · 45.66 | 120 | **13.75%** | 12.75% | 1.00% | 72.50% |
| **改后** 1..400 | 400 | 122/400 = 30.50% | 16.29 · 32.93 | 120 | **3.25%** | 17.25% | 6.00% | 73.50% |
| **改后** 1001..1400 | 400 | 111/400 = 27.75% | 16.54 · 34.66 | 120 | **5.25%** | 15.00% | 3.25% | 76.50% |

**三件要连着读的事**：

1. **第一步的无条件风险从 12.75%/13.75% 降到 3.25%/5.25%。**
   （条件概率是 46.00%/52.00% → 15.75%/15.75%，两组数**不是同一件事**，别混用。）
2. **中位结果仍然是「毫发无伤」** —— 改前就是，改后更是（73.50%/76.50% 停在 120 血）。
   「每一局的第 1 步是抛硬币」这句话在改前就不成立，改后离得更远。
3. **hp∈[1,90] 只从 15.75% 升到 17.25%（窗口二：12.75% → 15.00%）。**
   派棒人要的那一段在第一格上仍然稀薄，**而限制它的不是那一场有多狠，是那一场 70% 压根不发生**
   —— 这条 Z-1 说过，本棒的两个窗口再次证实。要动的是 `bandit_activity`（3000），
   而那条路撞的钉子今天仍在（见 §六）。

**一条要如实记的代价**（沿用 Z-1 §4.6，本棒复核）：每次过竹林道的期望代价 **27.57 → 16.29**（−41%）。
Y-1 记的「竹林道↔废镖局装备 farm 环（4 天）」因此从 44.44 → 33.08，即每 2 天 22.22 → 16.54，
而 D-4a 记的每 2 天恢复 ≈15 —— **仍净负，但只剩 −1.5（原为 −7.2）**。
**为装备去刷废镖局这条环，现在几乎是免费的了。** 我同意 Z-1 的判断（这笔账该由废镖局那一格自己承担，
不该由每一局都必须走的走廊承担），但它是本次改动的真实副作用，不该藏。

---

## 五、我不同意派棒人的一条 —— **而且正是他最担心的那一条**

> 「如果你认为把那 9 条改指 `blackwind_patrol` 只是把同一个隐性约束搬了个家
> （下次有人调软黑风寨就又炸一遍），说出来并给更好的做法。」

**担心是对的，但结论要分成三段说，因为三段的答案不一样。**

### 5.1 它确实还是搬家 —— 但搬家本身就是全部收益

改完之后，「有一场仗必须能杀死玩家」这条约束**仍然存在，仍然指着一份具体内容**。
调软黑风寨，测试还是会红。**这一点我不狡辩。**

但**红的形状变了，而这就是要买的东西**：

| | 改前 | 改后 |
|---|---|---|
| 红几条 | **9 条**，散在 3 个文件 | **1 条**（守卫），其余 9 条的 message 都写着「本条不该是第一个红的」 |
| 红字说什么 | 「`[65] expected to equal [0]`：hp 不是 0」×9 | 「死亡制造器 `X` 不再可靠：40 场里只有 N 场打死人」+ **替补名单** |
| 修法 | 逐条去猜「这条到底要什么」（Z-1 花了一整棒才把这件事说清楚） | 改**一个常量** |
| 谁知道这条约束存在 | 没有人（Z-1 之前它不在任何文档里） | 一个文件头 + 一条测试名 |

**「把隐性约束变成显式约束」不等于「消除约束」，但它是消除约束的前提**——
今天连「这条约束存在」都要靠一整棒的考古才发现得了。

### 5.2 我试过一个真正能消掉它的做法，它今天不成立

**思路**：让夹具不依赖任何一场仗的强度，只依赖伤害公式 ——
**1 点血入场任意一场真战斗**（`MIN_ACTION_HP = 1` 是 X6 的 `rally` 落点，是合法可达的运行时状态）。
那样它失效的条件会弱得多：「敌人一次都打不中」，而不是「这一场够不够狠」。

**实测（400 个 run seed，入场 hp = 1）**：

| 遭遇 | 1 点血入场的阵亡数 |
|---|---:|
| `enc.qinghe.blackwind_patrol` | **400 / 400 = 100.00%** |
| `enc.qinghe.bamboo_ambush`（重制后） | **356 / 400 = 89.00%**（幸存 seed 3/6/9/10/26/44/80/86…） |

**89% 撑不起夹具。** 而且更根本的障碍是接口：三条 `test_shot_runner` 的用例走的是
`--after-battle <enc>` 这条 CLI，它从满血 `new_game()` 起步、**没有「带伤入场」的入口**；
要加一个 `--hp` 注入 flag 就得改 `shot_runner.gd`（不在本棒 owns，且那是截图工具的契约面）。

**所以真正能消掉它的东西是已经被记在 combat_lab STATUS 里的那条**：
`EncounterSetup` 的「带伤入场」口径（`unit` 显式 `hp_max`）。有了它，夹具可以写成
「**任意**一场真战斗 + 1 点血入场」，依赖的就是 `DamagePipeline` 而不是某一份内容。
**那是一次装配器契约变更，值得单独一棒 —— 不是本棒能顺手做的，也不该靠加一道门代替。**

### 5.3 我不建议为此加门 —— 加门会把耦合固化成制度

最省事的「彻底解法」看起来是：加一道 `tools/check_*.py`，扫描「有没有一场遭遇的杀伤率 ≥ 95%」。
**我认为那是错的**，理由是本仓自己的三条先例：

- 它会把「必须存在一场几乎必死的仗」从一条**测试的便利**升格成一条**产品约束**——
  而那句话作为产品约束**是假的**（游戏没有任何理由必须永远拥有一场 99.75% 致死的遭遇）；
- 它会是又一道「红了就加白名单」的门（combat_lab STATUS「不要做」第 1 条记着这个形状）；
- 第六轮评审的直接指令是「下一周期若继续为 Y2/Y3 加台账、变异钉、journal 和策略评分位，
  我们仍是在给占位产品建审计制度」。**这一棒是内容棒。**

**一个常量 + 一条会自己报出替补的断言，是我认为在今天这棵树上正确的深度。**
它把 Z-1 花一整棒才诊断出来的东西，压缩成下一个人读一行代码就能看见的东西。

---

## 六、留给别人的：本棒 owns 外的三处陈旧事实

本棒**没有**改这三处（不在 owns），但它们从本次改动落地的那一刻起就是错的：

| 位置 | 现在写着 | 实际 |
|---|---|---|
| `godot/labs/world_tile_lab/CONTRACT.md:18` | `enc.qinghe.bamboo_ambush` … 胜 **53.6%** / 期望失血 **92.18** | 胜 **84.60% / 84.80%** · 期望失血 **60.52 / 57.50** |
| `godot/labs/skeleton_lab/CONTRACT.md:105` | 「必触 `enc.qinghe.bamboo_ambush` → 战斗种子 1 → **seed 1 是必败那场**」（D-16 死锁链的一环） | seed 1 现在是 **win / 终局 hp 65**。**那条 D-16 死锁链的论证需要重跑**（`--loopsim`），它可能已经不成立 |
| `docs/ids_and_tags.md:92` | `encounter.qinghe.bamboo_ambush`：「**standoff** 1v2…敌 = 2 白莲教众（复用 `bailian_thug_a/b`）…seed 1 玩家负」 | 现在是 narrow_alley、波次、捕网手 + 教众乙、seed 1 玩家胜。**零新 ID，故不需要新增登记行**，但这一行的描述该更新 |

**第二条最要紧**：D-16「四条策略在第 2–7 天全部死锁」这个结论的第一环
（「出城必败 → 0 血 → 力竭闸 → 空行囊 → 无任何合法动作」）已经被本次改动打断了。
**没有人跑过改动之后的 `--loopsim`。** 我不认为死锁一定消失了（`bandit_activity` 与
恢复通道都没变），但**那条论证今天缺一个复现**。

另外：`reports/` 下多份留档（`d12_encounter_wiring.md` / `y1_mid_band_encounters.md` /
`x4_waste_band_reachability.md` / `docs/journal/2026-07-26-the-third-link.md` 等）里的
`bamboo_ambush = 53.6% / 92.18` 一律是**历史读数**，按本仓惯例不追改，但引用时须知它属于改动之前的树。

---

## 七、复现

### 入库 harness

```powershell
# 单场（§3.3 的胜率）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim bamboo_ambush --seed 1 --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim bamboo_ambush --seed 1001 --runs 500 --out <abs.json>
# 九断言矩阵（§3.4）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --matrix --seed 1 --runs 120 --out <abs.json>
```

### 世界路径量测（§3.2 / §4 / §2.4）—— 一次性 scratchpad SceneTree 脚本，**刻意不入库**

理由同 X4 §五 / Y-1 §十一 / Z-1 §八：它调的全是既有 public 入口，
把它变成第八个 harness 只会多一份要维护的东西。
（本棒把它临时放进 `godot/labs/skeleton_lab/_z3_measure*.gd` 跑完即删 —— PostToolUse 的编译门
拒绝工程外的 `.gd`，故不能留在 scratchpad 目录里跑。）

```gdscript
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")

# —— 条件层（§3.2）：满血新游戏玩家 × 指定装备 × 打这一场
for s in range(1 + offset, runs + 1 + offset):          # offset 0 / 1000 = 两个独立窗口
    var state := SHOT.injected_state({"seed": s, "owned": equip, "equip": equip}, item_defs, errors)
    state = SHOT.after_battle(state, "enc.qinghe.bamboo_ambush", item_defs, errors)
    记 SkeletonGameState.player_hp(state)

# —— policy 层（§4）：端到端第一步，含「没触发」那一支
for s in range(1 + offset, runs + 1 + offset):
    var state := SkeletonGameState.new_game(s)
    var rng := RngService.new(SkeletonGameState.run_seed(state))
    var moved := SkeletonGameState.move_to(state, "tile.qinghe.bamboo_road", rng)
    state = moved["state"]
    if String(moved["encounter"]) != "":
        state = SHOT.after_battle(state, String(moved["encounter"]), item_defs, errors)
    记 SkeletonGameState.player_hp(state)

# —— 死亡制造器候选（§2.4）：与入库的守卫断言同一台探针
SpentStateFixture.deaths_over_run_seeds(enc_id, n)      # godot/tests/unit/spent_state_fixture.gd
```

### 验收

```powershell
# 九道门
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
# 六份门自测
python -m unittest tools.tests.test_check_content tools.tests.test_check_docs `
  tools.tests.test_check_lab_boundary tools.tests.test_check_status_freshness `
  tools.tests.test_drift_partners tools.tests.test_hooks
```

**收尾实测**：九道门全绿 · 六份门自测全绿（107 / 64 / 21 / 28 / 43 / 49）·
GUT **2162 / 2162 / 61 scripts**（基线 2153 + 本棒 1 + 并行 Z-4 的 8）。

---

## 八、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 `n`；条件层/policy 层各 400/窗口，`--sim` 各 500 |
| 必须报 **seed 的取法** | §一：`new_game(s)`，`s` 逐场不同（`next_seed` 被播成 `s`）→ 互不相同的骰子 |
| **不许用少量共享 seed 的样本做分布陈述** | 主结论一律给**两个互不重叠窗口**（`1..400` / `1001..1400`）；§4 的端到端表两个窗口都列 |
| **0 命中报 rule of three 95% 上界** | 唯一的 0 命中格（探针窗口 1..40 幸存 0 例）在 §一末与 §2.4 报了 `3/40 = 7.50%` 上界，并注明更宽窗口实测 1 例 |
| **策略/build 相关读数必须写成「某 build 下的」** | §一整节是作用域声明；每张表都带 build + 装备状态；§4 两行都带 policy 名（p0） |
| **不许把条件概率当无条件风险** | §4 第 1 条把两组数并排写明「**不是同一件事**」；结论先行 ② 明写「无条件」 |
| **引用 X4 那组数必须带限定** | §一末：等权 / 共享 seed / 触发器集合已被 Y-1 与本棒改过，只能用来证伪否定命题；本报告不与它做数值比较 |
| 均值精度要交代 | 主表给 95% CI **与 sd**（Y-1 那条「只报均值会让人误以为它是典型值」） |
| 复现路径 | §七 给了入库命令 + 一次性脚本配方 + 验收命令 |
