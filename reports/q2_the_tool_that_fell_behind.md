<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 那条测试全绿的原因不是它漏了一个断言，是它比的不是它自称的那个东西。**
> `test_after_battle_lands_exactly_what_the_runtime_battle_path_lands` 名字里写着「运行时那条路」，
> 而它**一次都没有调用过运行时那条路** —— `want` 那一侧是在**测试体里手抄**了一遍
> `SkeletonMain._enter_world_battle` 的非路由部分。**那是同一段顺序的第四份复制品**
> （前三份是 `loop_sim_runner.gd` 文件头点名的那三份）。于是它比的是「工具的抄件 == 测试的抄件」。
> Q-1 给运行时加第六步时，**两份抄件一起停在旧版本上 → 等式照样成立 → 全绿**。
>
> **② 一条比对断言的强度 = 它两侧中较弱的那一侧离真身有多远。**
> 这条断言的形状（整份 state JSON 逐字段比）看起来是全仓最强的一类，而它的实际强度是零 ——
> 因为**两侧都是复制品，复制品之间的一致性不构成任何关于真身的信息**。
>
> **③ 今天 `want` 就是运行时本身**：起一份真 `SkeletonMain`，调 `main._enter_world_battle(enc)`，
> 拿它自己的 `_state` 当 `want`。运行时再长第七步，本条当场红。
> **对照实测**：把 `want` 换回旧的手抄件、同时把工具那一步拿掉 → **全绿**（M0）；
> 只把工具那一步拿掉 → **3 条红 / 6 处断言红**（M1）。**同一个缺陷，同一份工具，两个读数。**
>
> **④ 接法：不抄一条掉落规则。** `after_battle` 走 `SkeletonGameState.battle_spoils`
> （`BATTLE_SPOILS` → `LtLootSystem.roll`（loot 流）→ `LtLootLedger.grant` → `Reducer.apply`），
> 目录由 `context_for` 加载一次、一路传进注入链。**`loot_tables` / `world_rng` 两个参数刻意没有缺省值。**
> **零新门 · `tools/**` 零字节 · 零新测试文件 · 零新 ID/tag · 零新跨 fixture 台账。**
>
> **⑤ 受影响的留档是量出来的，不是推的：全部 8 条会产生 state 的截图配方 + 那支 gif 的 7 帧 = 15 个
> state 指纹，在 `6e09f3d` 与本棒上各跑一遍，只有 1 个变了**（`x3_world_unscathed_one_medicine`，
> 行囊 1 件 → 2 件）。**那支 gif 一帧都没变**（seed 6 那条线上唯一打起来的一场是**输的**）。
>
> **⑥ 顺带抓到一条已经陈旧了一整棒的指纹，而它就写在这份纪律自己的文件里。**
> `RECIPES.md` 记着 `world_decisions.gif` 的帧指纹是 `d68e826b…`，**从 P-2（`272cede`）落地那天起
> 就对不上了** —— P-2 给世界屏邻接按钮加了回顾文案，没重产任何留档、也没动那份文件。
> 五张世界屏留档（4 PNG + gif）的**像素**因此全都是旧的，而它们的 **state 指纹一位没变**。
> **归因是量出来的**：`x3_world_fresh_no_medicine` 的配方里根本没有 `--after-battle`，它照样变了。

# Q-2 留档：工具没有分叉，它只是没跟上（2026-07-31）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `6e09f3d`（开工时工作树干净） |
| 引擎 | Godot 4.6.2-stable (official) |
| 本棒改动 | `skeleton_lab/shot_runner.gd` · `godot/tests/unit/test_shot_runner.gd`（**+2 条 GUT**，零新建测试文件）· `reports/shots/RECIPES.md` · 5 张 PNG + `reports/demo/world_decisions.gif` · 本报告 · `skeleton_lab/STATUS.md`。**`tools/**` 零字节 · 零新门 · 零新 ID/tag · 零新 state 字段 · 零新跨 fixture 台账/registry** |
| 量测工具 | 一次性 SceneTree 探针 `godot/tests/unit/_q2_probe.gd`（**刻意不入库、跑完已删**，照 X4 §五 / P-1 §九 / Q-1 §八 先例；配方见 §六） |

---

## 一、A 的第 2 问：那条测试为什么在运行时长出新通道之后仍然全绿

### 1.1 它比的是什么

Q-2 之前的原文（`test_shot_runner.gd`，`6e09f3d`）：

```gdscript
func test_after_battle_lands_exactly_what_the_runtime_battle_path_lands() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var base: Dictionary = SkeletonGameState.new_game()
	var setup := SkeletonMain.world_battle_setup(AMBUSH_ENC, base, defs)      # ← 手抄第 ②步
	var report: Dictionary = SkeletonMain.battle_context(setup, …)["report"]  # ← 手抄第 ③步
	var want: Dictionary = SkeletonGameState.advance_after_battle(base, report["outcome"])  # ← 手抄第 ⑤步
	var ctx: Dictionary = RUNNER.context_for(…)                               # ← 工具那一侧
	assert_eq(JSON.stringify(ctx["state"]), JSON.stringify(want), "…逐字段相同")
```

**`SkeletonMain._enter_world_battle` 这个名字在这段代码里只出现在注释里。**
`want` 那一侧是把它的非路由部分**逐行誊抄**进测试体的产物。于是这条断言的真实内容是：

> 「`shot_runner` 抄的那一份」 == 「`test_shot_runner` 抄的那一份」

**两份抄件的一致性，不包含任何关于被抄对象的信息。**

### 1.2 为什么它在 Q-1 之后仍然全绿

Q-1（`6e09f3d`）给运行时那段顺序加了**第 ④ 步「战后搜身」**（`_take_spoils`）。
真身长到六步；两份抄件**都停在五步**。等式的两侧同时少了同一项 → **等式仍然成立**。

**这不是「测试忘了断言战利品」**，那是另一种、弱得多的病（漏一条断言，加回来就好）。
这是**等式两侧同源**：无论运行时将来长出什么，只要写测试的人不同时改两处，这条断言永远绿。

### 1.3 它**不是**因为夹具不覆盖那一步而绿（这一条我特意查了，反直觉）

一个自然的猜测是「夹具那一场不掉东西，所以覆盖不到」。**实测不是**：
`AMBUSH_ENC = enc.qinghe.bamboo_ambush` **登记在 `BATTLE_SPOILS` 里**（→ `loot.qinghe.bamboo_common`），
而默认 run seed 那一场是**赢**的。**夹具是对的、遭遇是对的、结局是对的，它还是绿的。**
唯一的原因就是 §1.1 那一条。

> **这是本棒最要紧的一句**：这条断言选的是全仓最强的比对形状（整份 state JSON 逐字段），
> 用的是恰好覆盖到那条新通道的夹具，**而它的实际强度是零**。
> 强度不由形状决定，也不由夹具决定 —— **由两侧里较弱的那一侧离真身有多远决定。**

### 1.4 它还漏掉了第二样东西（这一条与 §1.1 独立）

即便 `want` 那一侧正确长出了第六步，**旧那一版仍然抓不到「工具用错了 RngService 实例」这类错**：
它只打**一场**，而 `loot` 是一条**跨场累积游标**的命名流 —— 只打一场时，
「共用一个实例」与「每场现开一个」都从游标 0 起掷，**产物完全相同**。
故新版打**两场**。这不是保险起见：**M3 那一格就是这个错，而它逃过了整份 state 比对**（见 §四）。

### 1.5 今天的形状

```gdscript
	var main := _boot_runtime(SURVIVED_AMBUSH_SEED)
	var base: Dictionary = (main.game_state() as Dictionary).duplicate(true)
	main._enter_world_battle(AMBUSH_ENC)          # ← 就是运行时那个函数
	main._enter_world_battle(AMBUSH_ENC)          # ← 第二场：loot 游标必须跨场累积
	var want: Dictionary = (main.game_state() as Dictionary).duplicate(true)
```

配四条**分母断言**（比对之前先证明这个夹具真的走过战利品那一步）：两场都赢 · enc 登记了表 ·
行囊真的涨了 · 运行时真的掷过 `loot` 流（游标被 `_persist` 存了下来）。
**缺了这四条，这条比对会在「夹具哪天变成一场输仗」的那一刻悄悄退化成 §1.3 的样子。**

游标那一键单独比（运行时由 `_persist` 写进 state，本工具零磁盘副作用故不写）：
`assert_eq(encode_rng_cursors(rng.snapshot_cursors()), want_cursors)`。

---

## 二、B：怎么接的

### 2.1 一步，走既有公共入口

`shot_runner.after_battle` 在**运行时同一个位置**（追捕回写与战果落账之前）插入第 ④ 步：

```gdscript
	var spoils_table_id: String = SkeletonGameState.battle_spoils_table_id(enc_id)
	if not spoils_table_id.is_empty():
		if not loot_tables.has(spoils_table_id):
			errors.append("…不在 loot 目录…—— 接着截出来的行囊会比真实游戏少一份")
			return state
		state = SkeletonGameState.battle_spoils(
			state, enc_id, String(report.get("result", "")), loot_tables[spoils_table_id],
			world_rng)["state"]
```

**本文件一条掉落规则都没写**：谁掉、掉几件、赢没赢才掉、游标怎么回滚，全在
`SkeletonGameState.battle_spoils` 里（Q-1 建的那条真路径）。

### 2.2 需不需要新公共入口 —— **不需要新的，但缺一个「该有的」**

- **不需要**：`battle_spoils_table_id` 与 `battle_spoils` 都是 `SkeletonGameState` 上的公共 static，
  Q-1 已经把它们做成了公共面（`loop_sim_runner._fight` 正是这么调的）。**本棒没有新增任何入口。**
- **但缺一个**：`_enter_world_battle` 那**六步的整体**仍然没有公共入口。
  `loop_sim_runner.gd` 的文件头、Q-1 的 §9.4、STATUS 的「下次建议」都写着正确收口是
  `SkeletonMain.fight_world_encounter(state, enc_id, item_defs, loot_tables, rng)` 一个 static，
  **三个调用点全部退化成一行委托**。它要动 `main.gd`（不在本棒 owns）与 `test_loop_sim`（同）。
  **本棒把这件事从「第四次记它」推到「第五次记它」，但这一次它有了一条会红的门**：
  §1.5 那条比对现在直接调运行时，第七步一长出来就红。**门不能代替收口，但它能让漏掉这件事有代价。**

### 2.3 目录怎么进来的

`context_for` 的两条分支各 `SkeletonGameState.load_loot_tables()` 一次，一路传进
`injected_state → apply_steps → _apply_step → _travel_step → after_battle`。
**不在下游偷偷 load**（`STEP_ENTRIES` 那段纪律的原话：「共用函数不许自己去 load」）。

**`loot_tables` / `world_rng` 刻意没有缺省值**（同 Q-1 §9.4 给 `loop_sim_runner._fight` 定的规矩）：
缺省值 = 「这条工具上战利品静默不发生」，那是**一个能编译、能出图、只是行囊少一份的调用点**，
而九道门里没有一道看得见它 —— 正是本棒在修的那个东西。

### 2.4 一处刻意的分歧（照实记）

「登记了却在 loot 目录里查不到那张表」：**运行时**是 push_error 之后照常把仗打完（对的 ——
不该因为内容缺一张表就让玩家白打一场）；**本工具**是记 error → exit 3 → **不产图**。
理由与 `_travel_step` 那处既有分歧逐字相同：留档工具产出的会是一张
**行囊比真实游戏少一份的正常图**，而那正是本棒要修的形状。

---

## 三、C：哪些留档变了（15 个 state 指纹，1 个变了）

判据用 **state 指纹**（`StateHash.of(context_for(...)["state"])`）而不是 PNG 字节 ——
理由见 §3.2：PNG 字节这一轮**不是**一把干净的尺子。

同一支探针在 `6e09f3d`（`git stash` 掉本棒改动）与本棒上各跑一遍，
覆盖 `RECIPES.md` 里**全部 8 条会产生 state 的配方**（menu 那两张无 state）**+ 那支 gif 的全部 7 帧**：

| 留档 | `6e09f3d` | 本棒 | 判 |
|---|---|---|---|
| `x3_world_unscathed_one_medicine` | `7031d9ea…` bag=1 | **`b76cb590…` bag=2** | **变了** |
| `x3_world_fresh_no_medicine` · `x3_world_spent_one_medicine` · `x3_world_waste_23` · `x6_world_collapsed_can_rally` · `z4_world_equip_price` · `z4_world_equip_downgrade` · `r2_world_exposure_thunder` | — | **逐位相同** | 没变 |
| `world_decisions.gif` 第 0–6 帧（**全部 7 帧**） | — | **逐位相同** | 没变 |

**为什么只有一张**：战利品只在**打赢** ∧ **该 `enc.*` 登记在 `BATTLE_SPOILS`** 时才掉。
四条 `--after-battle` 配方里：`blackwind_patrol` 两张是**输**（hp 0）、`jingang_trial` 那张是
**boss（刻意不登记**，Q-1 纪律 ①），只有 `temple_scavenger` 那张「赢了 + 登记了」。

**那支 gif 更彻底**：seed 6 那条线上，前两次 `travel` 根本没撞上遭遇（`battles_fought` 直到第 5 帧才是 1），
唯一打起来的那一场（黑风寨山脚）是**输的** → `battle_spoils` 在 `result != WIN` 那一行就返回、
**连 `rng.stream(loot)` 都没实例化** → 7 帧一个指纹都没动。

### 3.1 `x3_world_unscathed_one_medicine` 现在是什么样

`行囊：2 件`，多出来的那一件让**「参悟」区第一次因为一场仗而长出一颗亮着的按钮**：`参悟 吸魂掌谱`
（`loot.qinghe.temple_relic` 掉的秘籍；Q-2 之前这一屏写的是「行囊中无待参悟的秘籍」）。
**打赢一个杂兵 → 从他身上搜出一本秘籍 → 屏上当场多一件能做的事** ——
这是 Q-1 那条通道今天唯一的静态图证。

### 3.2 ⚠ 另外四张 PNG 与那支 gif 的**像素**也变了，而那不是本棒干的

- **不可能是本棒**：`x3_world_fresh_no_medicine` 的配方里**根本没有 `--after-battle`**
  （`--screen world --seed 6`，一场仗都不打），而本棒只改了那条路径；**它照样变了。**
- **是 P-2（`272cede`）**：`git log -S "未曾交手" -- godot/labs/skeleton_lab/` **只命中它一条**。
  P-2 给邻接按钮加了回顾文案（`竹林道（粗知 · 匪患常有 · 未曾交手）`），
  **每一张世界屏留档因此都多了一段字**，而 P-2 那一棒没有重产任何留档、也没有动 `RECIPES.md`。
- **渲染层今天是确定的，变的是内容**：同机连跑两遍同一条配方，两张 PNG **逐字节相同**（`c0592fc3…` ×2）。

**五张已一并重产**（4 PNG + gif），逐张肉眼核过：四条老配方在图里说的那句话今天**全都还成立**
（113/120 那张仍写着「浪费 23」；力竭那两张的按钮分档仍是 X6 定的两档）。

**gif 指纹史续一行**：`55261a45…` 初版 → `edbc9e3d…` V2 → `d68e826b…` S1/S2 后 →
**`1a5e0e06…` 本次**（122 → 111 KB，21 帧 / 2 fps 未变）。`--verify` 跑过，**逐帧字节一致**。
**这一次变的原因不是 Q-2**（7 帧 state 指纹逐位未变，实测），是 P-2 那段文案。

### 3.3 回归证据（改了共用注入链，别的东西没被碰）

`python tools/make_demo_gif.py --demo pursuit --verify` 重跑后**与仓库里那张逐字节相同**
（`git status` 不显示它被改动，帧指纹 `64523763fa097de4…`）。
这一支走的正是本棒改过签名的 `--world-encounter` 装配路径，
而它的 enc（六扇门追捕）**刻意不在 `BATTLE_SPOILS` 里** —— 这条是量过的，不是假定的。

---

## 四、变异钉：6 处变异，5 处必红全红 + 1 处对照按预期全绿

改一处 → 只跑 `-gselect=test_shot_runner.gd` → 复原。备份在系统临时目录，收尾已逐份还原并复跑全量绿。

| # | 变异 | 读数 | 红字原文（截断） |
|---|---|---|---|
| **M0**（对照）| 工具去掉战利品那一步 **且** 把 `want` 换回旧的手抄件 | **全绿**（新加的两条测试红，那两条 Q-2 之前不存在）| —— **这就是「旧测试抓不到」的直接读数** |
| **M1** | 只去掉工具那一步（`want` 是运行时） | **3 条测试红 / 6 处断言红** | 「行囊要逐位相同 —— 差一份战利品，`--after-battle` 的每一张留档就都在展示一个**这游戏里不存在的行囊**」／「`{}` != `{ "loot": "-6416529307517522224" }`」 |
| **M2** | `context_for` 传一份空 `loot_tables` 下去 | **5 条红** | 「--after-battle 'enc.qinghe.bamboo_ambush' 登记的战利品表 'loot.qinghe.bamboo_common' 不在 loot 目录（内容缺失/加载失败）—— 接着截出来的行囊会比真实游戏少一份」 |
| **M3** | 每场现开一个 `RngService`（= 每场从 loot 游标 0 起掷）| **1 条红（只红了游标那一处断言）** | 「DICTIONARY({ }) != DICTIONARY({ "loot": "-6416529307517522224" })：工具的 loot 游标须与运行时逐位相同（差一格 = 少掷了一次，或多开了一个 RngService 实例）」 |
| **M4** | 去掉「登记了却查不到」那道闸（改成静默不掉）| **1 条红** | 「空 loot 目录 → 须记 error（调用方 exit 3、不产图）」 |
| **M5** | 短路「只有打赢才掉」（写死 `RESULT_WIN`）| **1 条红** | 「[3] expected to equal [0]：打输了一件都不该掉（截出来的行囊也不许多一份）」 |

**分母 6 / 必红 5 / 捕获 5 / 对照 1 按预期绿。**

**M0 与 M1 是同一个缺陷的两个读数**，差别只在测试那一侧：
**同一份少了一整条通道的工具，旧测试说「一切正常」，新测试说「3 条红」。**
这就是本棒交付的全部东西。

**M3 值得单说**：它**没有**被整份 state JSON 比对抓到 —— 两场掷出来的东西碰巧相同
（`{qingzhu_jia: 2, jinchuang_yao: 2}`），**只有游标那一条断言红了**。
这正是 §1.4 那一段存在的理由：**「行囊里多了几件」比「游标走到哪」好糊弄**，
而一条留档工具用错随机流实例的后果，恰恰是「东西发了、只是发的不是那一局该发的那批」。

---

## 五、门与测试

### 5.1 九道门（收尾实测）

| 命令 | exit |
|---|---|
| `python tools/check_gd.py` | **0**（125 文件 0 失败） |
| `python tools/check_rng.py` | **0**（123 文件 0 违规） |
| `python tools/check_lab_boundary.py` | **0**（63 文件 0 违规） |
| `python tools/check_content.py` | **0**（222 文件 0 违规） |
| `python tools/check_project.py` | **0**（未动 `project.godot`） |
| `python tools/check_docs.py` | **2 处不一致**（`README.md:229` 中文表与 `README.md:730` 英文表都写 **57**，实测 **58**）· **0 处门集合不全**；见 §5.3 |
| `python tools/check_status_freshness.py` | **0** |
| `godot --headless --path godot --import --quit` | **0** |
| GUT 全量 | **2233 / 2233 passing / 0 failing / 61 scripts / 22942 asserts** |

**GUT 2231 → 2233 = 本棒的 +2**，`test_shot_runner.gd` 78 → 80 条，**测试文件数仍是 61**。

### 5.2 三条测试（一条重写、两条新增，全在 `test_shot_runner.gd` 里）

| 测试 | 钉什么 |
|---|---|
| `test_after_battle_lands_exactly_what_the_runtime_battle_path_lands`（**重写**）| `want` = 真 `SkeletonMain._enter_world_battle` ×2 之后的 `_state`；整份 state + `loot` 游标逐位比；四条分母前提 |
| `test_the_after_battle_flag_fills_the_bag_on_the_command_line_path`（新）| 命令行那条完整路径（目录真的接在 `context_for` 上）；**正反两面**：赢了行囊涨 / 输了（同样登记了表）一件不掉 |
| `test_a_registered_spoils_table_missing_from_the_catalog_is_loud`（新）| 空 loot 目录 → 记 error → exit 3 不产图；红字要说得出「少一份」这个后果 |

**上一条钉不住下一条**：第一条自己喂了一份 `load_loot_tables()`，故「`context_for` 忘了 load」在它那里
照样全绿（M2 的读数正是这么来的：它红的是第二条，不是第一条）。

### 5.3 `check_docs` 与 `tools/**`

`git status --porcelain -- tools` 与 `git diff --name-status 6e09f3d -- tools` **均为空**。
**零新门 · 零新跨 fixture 台账/registry · 零新测试文件。**
`check_docs` 的两处红全部来自本报告落盘（聚合报告 57 → 58，**那 +1 就是本报告**）——
README 不在本棒 owns，棒书明说「门驱动数字不要自己同步」，**两行 57 → 58，交派棒人**。
（这是同一处第七次因新报告落盘而红；README 那一行自己带着注释声明它是**故意留成会腐烂的**。）
五份门自测复跑 **269 passed / OK**（`test_check_content` · `test_check_docs` · `test_check_lab_boundary` ·
`test_check_status_freshness` · `test_hooks`）。

---

## 六、复现

```powershell
# 单条测试
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_shot_runner.gd -gexit

# 受影响的那张截图（本棒重产的唯一一张「因本棒而变」的图）
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 `
  --after-battle enc.qinghe.temple_scavenger --owned item.consumable.huipo_dan `
  --out $PWD/reports/shots/x3_world_unscathed_one_medicine.png

# 演示 gif（只跑不改 tools/）
python tools/make_demo_gif.py --demo world_decisions --verify
python tools/make_demo_gif.py --demo pursuit --verify        # 回归：应与仓库里那张逐字节相同
```

### 一次性探针（**刻意不入库、跑完已删**）

`godot/tests/unit/_q2_probe.gd`（三条约束的交集，同 P-1/Q-1 先例：PostToolUse 编译门拒绝工程外的 `.gd`；
`check_lab_boundary` 不扫 `godot/tests/`；文件名不以 `test_` 开头 → GUT 不收集、`check_docs` 的
「61 个测试文件」不受影响）。**它只调 `RUNNER.context_for`** —— 那个签名在 `6e09f3d` 与本棒上同形，
故**同一份文件可以在两个版本上各跑一次**（中间 `git stash`），指纹直接对比。
**这是「哪几张留档变了」是量出来的而不是推出来的全部机制。**

---

## 七、我不同意 / 我最该被质疑的

### 7.1 **我同意这条该接，而反对的那个理由是可以直接量掉的**

棒书问：会不会「截图工具就该展示不含随机掉落的确定性状态，接上反而让留档更难复现」。
**不会，而这不是判断，是读数**：

- **确定性一位没丢**：`--verify` 逐帧字节一致（`1a5e0e06…`），`pursuit` 重跑逐字节相同。
  `loot` 是 `RngService` 的一条命名流，**给定 run seed 与游标位置，掷出来的东西是唯一的**。
  「随机」在这里不是不可复现，它只是**多了一个必须一起被复现的输入**，而那个输入已经在 state 里。
- **不接才是真的不可复现**：不接的话，`--after-battle` 那张图展示的行囊
  **在真实游戏里根本不存在** —— 它不对应任何一局、任何一颗种子。
  **「可复现」和「复现的是这个游戏」是两件事，而后者才是留档的意义。**
  一张能被稳定复算出来的、错的图，正是 G5 那条纪律（宁可一张图都不产）反复在杀的形状。

### 7.2 **我不同意「战利品掷骰会让留档变脆」这个说法的量纲**

本棒的实测是：**15 个 state 指纹里只有 1 个因为这条通道而变**。
真正让留档变脆的是**内容改动**（P-2 一段文案就让 5 份留档的像素全旧了，见 §3.2），
而那与随机掉落无关。**把「脆」记在掷骰头上是记错了账。**

### 7.3 **我没有接 `--world-encounter` 那条战斗屏留档，这是一处已知的、同型的缺口**

运行时 `_enter_world_battle` 在 `goto(BATTLE, ctx)` **之前**把战利品塞进 `ctx["spoils"]`，
战报末尾因此印得出「战利品：…」那一行。**本工具的 `--world-encounter` 分支没有这一步** ——
`--screen battle --world-encounter <已登记的 enc>` 截出来的战报**少最后一行**。
**这与 `--after-battle` 少一份行囊是同一个病，只是换了一块屏。**

**我没接它，理由是接得不对比不接更糟**：那一场的战利品必须用
**注入链跑完之后的那个 `loot` 游标**去掷，而 `injected_state` 内部持有的那个 `RngService` 实例
**没有交出来**。用一个新开的实例掷 → 游标为 0 → 在「`--world-encounter X --after-battle Y`」这类
组合上掷出的是**另一局的东西**，那是「构图正常却不是那一局」的老形状。
**正确修法**：把那个 `RngService` 提到调用方持有（= 运行时 Main 持有 `_world_rng` 的形状），
是一次注入链的重构，不是顺手。
**今天没有任何留档走这条路**（`pursuit.gif` 的 enc 不在登记表内；`battle.gif` 走的是
`--encounter` 固定模板），故它今天不污染任何东西 —— **但下一个截这条路的人会中招。**
已写进 STATUS「下次建议」。

### 7.4 **我自己这一棒最该被质疑的四处**

- **那条比对现在依赖「起一份真 `SkeletonMain`」**，而 `test_shot_runner.gd` 此前是一份纯逻辑测试。
  代价：这一条不再是纯静态调用，要 SceneTree、要注入测试存档目录、要等一帧。
  **我认为这个代价必须付**（不付就是 §1.1 那个病），但它确实让这份文件多了一类依赖。
- **`_enter_world_battle` 是私有约定的方法**（前导下划线），测试直接调它。
  `test_skeleton_main` 已有同样的先例，但这仍然是「测试伸进了实现」。
  **它是当前唯一能让等式一侧等于真身的办法** —— 真正的修法是 §2.2 那个 static 收口。
- **五张留档我重产了，其中四张的变化与本棒无关。** 我认为补账比留着旧图好（`RECIPES.md` 开篇
  那句话就是这个意思），但**这确实让本棒的 diff 里混进了另一棒的债**。
  归因我逐条量过并写在 §3.2，不靠读者相信我。
- **我没有量过「接上之后长期收益读数会不会变」** —— 那条路（`loop_sim_runner`）Q-1 已经接过了，
  本棒一个字没动它。但「截图工具接上」与「harness 早就接上」这两件事之间**我没有做一致性比对**
  （比如同一条路线，`shot_runner` 的 `--steps` 与 `loop_sim._fight` 掷出来的东西是不是同一批）。
  **那是第四份复制品与第三份之间的一致性，今天没有门盯着。**

---

## 八、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述报**样本数 + seed 取法** | 本报告**没有任何分布性陈述**：§三是 15 个指纹的**逐一枚举**（全量，不是抽查），§四是 6 处变异的逐一读数，§3.3 是一次逐字节比对 |
| **「全部/无一」的断言先跑全量点数** | 「只有 1 张变了」= 探针枚举了 `RECIPES.md` 里**全部 8 条会产生 state 的配方 + gif 全部 7 帧**，不是抽查；「`tools/**` 零字节」= `git status` + `git diff --name-status` 两条命令的原样读数 |
| **0 命中的 rule of three** | 本报告的「0」全是**精确相等**（指纹逐位相同 / 字节相同），不是「没抽到」，故不适用 rule of three |
| **引用别人报告的数字前先查它是不是陈旧事实** | §3.2 抓到的正是这一条：`RECIPES.md` 里 `d68e826b…` 那个指纹**已经陈旧了一整棒**，我没有引用它，而是重量了一遍 |
| **「上限→可达」「都是 X→一致选了 X」「A 表答 B 问」三种量纲错自查** | ① §1.3 特意查了「是不是夹具覆盖不到」这个更省事的解释，**实测不是**，没有拿它当答案；② §四的 M3 明写「整份 state 比对**没有**抓到它，只有游标那条抓到了」，不拿一条断言的红去替另一条邀功；③ §三用的是 **state 指纹**而不是 PNG 字节，因为后者这一轮被 P-2 的内容改动污染了 —— **拿 PNG 字节答「哪张受本棒影响」正是「A 表答 B 问」** |
| 改前/改后必须是同一把尺子 | §三的两次探针**是同一个文件**（只调 `context_for`，签名两版同形），中间只 `git stash` |
| 自己造成的红不许推给别人 | §5.3：`check_docs` 会因本报告落盘而红，**我占 +1**，明写交派棒人 |
