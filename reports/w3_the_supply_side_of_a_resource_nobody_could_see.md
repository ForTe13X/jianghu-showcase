<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 判据 ③ 落地了，落点是邻接按钮上的第五格。** 站在竹林道那个路口，两条路现在说两句不同的话：
> `破庙（… · 每回合内力 你+6 敌+2~6 · …）` / `废弃镖局（… · 每回合内力 你+0~6 敌+0~5 · …）`。
> 留档 `reports/shots/w3_world_two_roads_apart.png`（配方在 §5，**RECIPES.md 不在我 owns，那一行请你加**）。
> **零新节点 · 零新 ID/tag · `shot_runner.gd` 与 `tools/**` 零字节 · 零新测试文件 · 零 `docs/` 改动。**
>
> **② 我没有照抄你转给我的那句话，因为它在 tile 这一层是假的。** U-3 交下来的是
> 「**这一格双方内力都不回复**」。实扫内容：`enc.qinghe.escort_ironclad` 是废弃镖局
> **四张**遭遇表之一（另三张玩家侧全是 6、敌方 3/3/5），而 `TravelResolver` 是
> 「先按 `bandit_activity` 掷、再从 `encounter_tables` **等权**抽」——
> **单步进入废弃镖局撞上旱区的概率是 25% × 25% = 6.25%。**
> 屏因此报的是**两侧的上下界**（`你+0~6 敌+0~5`），那个 `0` 就是这条路与别处的全部差别。
>
> **③ 「玩家能据此改哪个战前决定」——两个，而其中一个在新游戏那一屏是死的。**
> 改得动的是**去哪**（无条件、每回合都在）与**换哪套 build**；后者被 `BUILD_UNLOCK_SKILL` 吊在秘籍后面，
> **第 0 天可选恰 1 项**（G1 定的，是对的）。即：**玩家第一次读到这一格时，他唯一能做的反应是换条路走。**
> 而「换 build」真正可用是在他参悟之后 —— 那时武学区**在折叠线以下**、这一格在以上（D-21 那条错位第三次出现）。
> **另外，装备/build 一个字都不改这一格的数**（`qi_regen` 是单位级字段，`assemble`/`augment` 都碰不到它）。
>
> **④ 屏只报供给，不报需求 —— 而需求那一半是 R2 那堵墙，原样立着。**
> 「我这套 build 每回合烧几点内力」要 `loadout_id → LoadoutDef → SkillDef.qi_cost`，
> `LoadoutDef` 不在 `check_lab_boundary` 白名单，放开要改 `tools/`，**第八轮判据 ④ 明令禁止、裁决未回**。
> 故按钮上**没有「难 / 易 / 推荐 / 不利 / 危险」任何一个字**，有一条门逐字扫这五个。
>
> **⑤ 变异钉分母（全量 GUT，基线 61 scripts / 2274 tests / 23716 asserts / 0 failing）**：
> **M1**（生产者返空）→ **13 条红**；**M2**（敌方那一侧读玩家的数）→ **9 条红**；
> **M3**（改成「难度：难」）→ **7 条红**（含那条逐字扫「难」的）。
> **⚠️ 第四颗钉 M3′ 是本报告最该被读的一条**：把文案换成一句**同样跟着内容变、只是更差**的话
> （`补给 %s/%s`）并同步改掉那一条 golden → **全量 2274 条全绿**。
> **「措辞好不好」这一半没有牙，我不假装它有。**
>
> **⑥ 那条「两个自变量被绑成一个」的假门我撞上了，并且是靠内容扫描而不是靠运气躲开的。**
> 全仓 46 份模板：**两侧全断 1 份、单侧全断 0 份**。
> 故任何「这一格断没断供」的**布尔**谓词，在「只读玩家侧 / 只读敌方侧 / 两侧读同一份」三个变异下
> **读数完全相同**。本棒每一条门比的都是**逐侧的整数表**，而这个前提本身已写成一条会红的断言。

# W3 留档：一份没人看得见的资源，它的供给侧（2026-08-01）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 起跑基线 HEAD | `9cc6191`（开工时工作树只有一份别人的未跟踪 journal） |
| 收尾 HEAD | `dd918b0`（并行棒推进了 4 个提交：`286a632` / `6759926` / `a81ce2c` / `dd918b0`，**逐个核过全是 `docs/` + `reports/`，零代码**，故本棒读数不受影响） |
| 引擎 | Godot 4.6.2-stable (official) |
| 本棒改动 | 4 个 `.gd`（`world_encounter` / `main` / `battle_log` / `screens/world_screen`）· 3 份测试（`test_world_screen` / `test_world_encounter` / `test_skeleton_main`）· 本 lab `CONTRACT.md` + `STATUS.md` · 10 张截图 + 1 支 gif 重产 · 本报告 |
| **没碰的** | `tools/**`（**一个字节没动**，机械复核见 §4.3）· `docs/**` · `README.md` / `ROADMAP.md` / `CLAUDE.md` · `combat_lab` / `world_tile_lab` / `crime_law_lab` / `loot_lab` / `core` 的任何文件 · **任何内容 JSON**（零 data 改动）· `shot_runner.gd`（零字节）· `.tscn`（零字节）· `sim/loop_sim_runner.gd`（零字节，理由见 §6-3） |
| 新增门/台账 | **零新建测试文件（61 scripts 不变）· 零新通用门 · 零新跨 fixture 台账/registry · 零新 ID/tag**。新增的 8 条测试全部加在既有的两份文件里 |
| GUT | **2266 / 23590 → 2274 / 23716**（+8 tests / +126 asserts，0 failing） |
| 未做 | **未 commit、未 push** |

---

## 一、A 阶段：先量，别改（四个答案）

### A-1 `world_context` 到底有几个 key，各自的生产者与渲染者

**改动前 14 个条目**（`main.gd:322-333`；那批注释按「不数 `state`」编号，故 `boss_exposure` 被称作「第 13 个」——
本棒的新键因此是「第 14 个」，而字典里是第 15 个条目。**这个编号错位是既有的，我沿用了它们的口径**）。

| # | key | 生产者（`main.gd`） | 渲染者（`world_screen.gd`） |
|---|---|---|---|
| — | `state` | `_goto_world` 直接透传 `_state` | `_refresh` / `_refresh_day_and_vitals` / `_refresh_wanted` / `_refresh_rally` … |
| 1 | `crimes` | `_crime_choices`（:682） | `_refresh_crimes`（:935） |
| 2 | `loot` | 参数（搜刮瞬态回执） | `_refresh_loot`（:963） |
| 3 | `scavenged_now` | 参数 | `_refresh_loot` |
| 4 | `equippables` | `_equip_choices`（:722） | `_refresh_equip`（:647） |
| 5 | `equipped_rows` | `_equipped_rows`（:780） | `_refresh_equip` |
| 6 | `builds` | `_build_choices`（:961） | `_refresh_build`（:785） |
| 7 | `boss` | `_boss_offer`（:1098） | `_refresh_boss`（:835） |
| 8 | `learnables` | `_learn_choices`（:986） | `_refresh_learn`（:814） |
| 9 | `learned_count` | `SkeletonGameState.learned_skills().size()` | `_refresh_learn` |
| 10 | `consumables` | `_consume_choices`（:1026） | `_refresh_equip` |
| 11 | `exposure` | `_exposure_rows`（:558） | `_refresh_exposure`（:452） |
| 12 | `tally` | `_tile_tally`（:386） | **`_tally_text`（邻接按钮循环里，不是 `_refresh_*`）** |
| 13 | `boss_exposure` | `_boss_exposure_rows`（:639） | `_refresh_boss_exposure`（:909） |
| **14** | **`qi_supply`（本棒）** | **`_tile_qi_supply`（:480）** | **`_qi_text`（同 `_tally_text`，在邻接按钮循环里）** |

**第 14 个该照谁的形状长：`tally`。** 三条理由，全是可核的：
① 它是**逐格**的数据（`{tile_id: …}`），而这一屏上唯一逐格存在的东西是那几颗按钮
（`_tally_text` 的注释原话）；`exposure`/`boss_exposure` 是**区级**的，落点是一个常态隐藏的 Label。
② 它的数据源是同一条链（`tile.encounter_tables → WorldEncounterTrigger → EncounterSetup`），
故**同样不需要第五份注入目录、`shot_runner` 同样零字节**。
③ 它要的那条「键不存在 ≠ 值为 0」的区分，`tally` 已经立过判例。

### A-2 `qi_regen` 在战前对屏**真的可见** —— 而且是三条同型链里的第三条

**可见。** 逐条核过：

- `qi_regen` 是 `EncounterSetup.UNIT_KEYS` 的成员（`encounter_setup.gd:35`），
  由 `_normalize_unit` 归一化成 int（:240，缺省 0），**进 `to_dict()`**（:258）。
- `EncounterSetup` 在 `check_lab_boundary` 的 skeleton→combat 白名单里；
  `data/encounters/*.json` 是 combat CONTRACT §内容存放 登记的公共面。
- `SkeletonWorldEncounter` **已经走过这条链两次**（`enemy_roster` 读 `character.id`、
  `enemy_status_ids` 读 `character.statuses[].status_id`），本棒只是第三次，且更浅一层
  （`qi_regen` 是**单位级**字段，不必进 `character`）。
- **关键的一条：玩家侧那个数在装配后仍然是模板值。** `SkeletonWorldEncounter.assemble`
  只覆盖玩家单位的 `character.stats` 与 `loadout_id`（`world_encounter.gd:217-218`），
  `LtBuildAssembler.augment` 只动 `character` —— **`qi_regen` 原样留模板值**。
  故它是一条**静态内容事实**，战前查得到、战后不会变。

**卡住的是另一半，我照实说清楚它卡在哪一层**：**需求**（「我这套 build 每回合烧几点」）够不着。
链断在 `loadout_id`（字符串）→ `LoadoutDef` 这一跳：`LoadoutDef` **不在** `check_lab_boundary`
的 skeleton→combat 白名单，本 lab `CLAUDE.md` 也明写「不准敲」。**这与 R2 §2.2 卡住的是同一块砖。**
`BattleAssembler.load_libs()` 虽然返回 `loadouts`，但本 lab 消费 libs 的既定口径是只碰白名单那三份
（`battle_log.gd` 的原话），绕过类名去啃 `libs["loadouts"]` 正是那道门自己点名的盲区 ——
**能过门不等于没越界。**

### A-3 断供的格子有几个、断的是哪一侧（**自己扫的，不信转述**）

**扫描口径**：`godot/labs/combat_lab/data/encounters/*.json` **46 份逐份**（不抽查）+
两个触发器目录 **13 份逐份** + `world_tile_lab/data/tiles/*.json` **7 份逐份**，解析原始 JSON。

**结论一：全仓 46 份模板里，「某一侧全员 `qi_regen == 0`」的恰 1 份，而且是两侧同时。**

| | 份数 | 是哪些 |
|---|---:|---|
| 两侧全断 | **1** | `encounter.qinghe.escort_ironclad`（玩家 `[0]` / 敌方 `[0, 0]`）—— U-3 改的那三行 |
| **单侧全断** | **0** | —— |
| 其余 | 45 | 玩家侧取值 **5..12**、敌方侧 **1..6** |

**结论二：那一份挂在废弃镖局的四张遭遇表之一，故「这一格双方内力都不回复」是假的。**

| tile | 挂着的 `enc.*` → 模板 | 玩家侧 | 敌方侧 |
|---|---|---|---|
| `tile.qinghe.abandoned_escort`（废弃镖局，`bandit_activity 2500`） | `escort_looter` → `duel_rival` | 6 | 5 |
| | `escort_loot_split` → `escort_loot_split` | 6 | 3, 3 |
| | `escort_chain_grab` → `escort_chain_grab` | 6 | 3, 3 |
| | **`escort_ironclad` → `escort_ironclad`** | **0** | **0, 0** |
| `tile.qinghe.ruined_temple`（破庙） | `temple_scavenger` → `duel_standoff` | 6 | 5 |
| | `temple_thunder_guard` → `temple_thunder_guard` | 6 | 6, 2 |
| `tile.qinghe.bamboo_road`（竹林道） | `bamboo_ambush` | 6 | 1, 1 |
| `tile.qinghe.mass_grave`（乱葬岗） | `grave_robbers` | 6 | 1, 1 |
| `tile.qinghe.blackwind_foothill`（黑风寨山脚） | `blackwind_patrol` → `skirmish_1v3` | 6 | 3, 3, 3 |
| `tile.qinghe.stone_buddha_cliff`（石佛崖） | `stone_arhat` | 6 | 6 |
| `tile.qinghe.town`（清河镇） | **无** | — | — |
| （不在任何 tile 上）`jingang_trial` → `pareto_boss_control` | | 6 | 4 |
| （追捕）`six_doors_pursuit` / `_dragnet` | | 12 | 4,3,3 / 4,3,5,3,3,3 |

**结论三：概率。** `TravelResolver` 的原话（`travel_resolver.gd:13`）是
「掷 `[1,10000]` 与 `bandit_activity` 比较判定是否触发；触发则从 `encounter_tables` **等权**抽一项」。
废弃镖局 `bandit_activity = 2500` → **P(单步撞上旱区) = 25% × 25% = 6.25%**。

**这三条合起来改掉了我的设计**：写「这一格双方内力都不回复」= 屏在骗人（3/4 的场次不是那样）。
故屏报的是**两侧上下界**。

### A-4 「足以区分」的验收面：一个玩家看到这行字，能据此改哪个战前决定？

**逐条核过世界屏上全部可按的动作**（`world_screen.gd` 的信号面）：

| 动作 | 这一格改不改得动它 | 可用性 |
|---|---|---|
| `move_requested`（去哪） | **改得动** —— 换一条路就换掉了这一格的读数 | **无条件、每回合都在**，且这一格就印在那颗按钮上 |
| `build_requested`（换武学） | **改得动，而且这是 U-3 机制论证的正主**（锁场流吃内力、速杀流不吃） | ⚠️ **第 0 天可选恰 1 项**（`BUILD_UNLOCK_SKILL`，G1 定的）→ **新游戏那一屏这条轴是死的** |
| `equip/unequip_requested`（行装） | **改不动** —— `qi_regen` 是单位级字段，`assemble` 只覆盖 `character.stats`/`loadout_id`，`augment` 只动 `character` | 有装备就能按 |
| `consume_requested`（服药） | **改不动** —— 药回的是气血不是内力 | — |
| `crime_requested` / `boss_requested` | 无关 | — |

**所以答案不是「改不了任何决定」，但也不是无保留的「能」，它是三句话：**

1. **「去哪」这条轴上，它立刻可用**（第一屏、第一颗按钮、无门限）。这一条足以支撑判据 ③。
2. **「换 build」这条轴上，它对新玩家是空的** —— 要先去破庙刷到秘籍、参悟，才有第二套可选。
   这不是 bug（G1 那道门限正是 charter 那句话的支点），但它意味着**这一格的全部价值在第 0 天只有一半**。
3. **而且第二条轴上还有一个位置问题**：这一格在折叠线**以上**（邻接按钮 y=68），
   武学区在折叠线**以下**（下半段第 9 区）—— **D-21 那条「读在上面、动手在下面」的错位第三次出现**
   （前两次是 R2 的「身上」与行装区、Z4 的属性预览）。**我没有动它**：把 0~25 个按钮的可变长度区搬上来
   是 D-21 明令禁止的事。记进 STATUS。

**还有一条更根本的，写在这里而不是藏在脚注**：屏说得出**供给**，说不出**需求**。
玩家要把 `你+0` 换算成「我打不出招了」，得知道自己那套 build 每回合烧多少 ——
**而那件事今天只能从打过的仗里学**（战报里那行「内力不足」，`ActionExecutor.R_INSUFFICIENT_QI` 真挡下来才印）。
即：**这一格是一条闭环的前半段，后半段在战报里，中间那一节（build 的内力开销）今天没有任何一处说得出来。**

---

## 二、B 阶段：改了什么（逐文件逐行意图）

### 2.1 `godot/labs/skeleton_lab/world_encounter.gd`（+1 个公共面）

```gdscript
static func unit_qi_regen(enc_id: String) -> Dictionary   # {"player": PackedInt32Array, "enemy": PackedInt32Array}
```

- **形状照 `enemy_roster` / `enemy_status_ids` 长**：解析触发器 → 载模板 → 遍历 `to_dict()["units"]`
  → 按 `side` 分两张表，保内容序、**不去重**。未装配/缺失/加载失败 → 两侧空表。
- **不去重是判据不是疏忽**：两个敌人各回 3 与一个敌人回 3 在上下界上等价，但去重会让
  「这一场有几个人」在钥匙这一层就丢掉，而 `temple_thunder_guard` 的 6 与 2 是两个不同的人。
- **返回值只含整数**（两个 `PackedInt32Array`）—— 与那两个姊妹同一条可机械检验的自律：
  多带一个战斗字段都要改签名。
- 不兜 `qi_regen` 的默认值（`EncounterSetup.from_dict` 已归一化）：兜了会把
  「哪天 loader 不再归一化」这件事悄悄咽掉。

### 2.2 `godot/labs/skeleton_lab/main.gd`（+1 生产者 +1 键 +1 工具函数）

- `_tile_qi_supply(state) -> {tile_id: {"player": [min,max], "enemy": [min,max]}}`
  —— 遍历 tile（**id 字典序**，同 `_tile_tally`）→ 逐张 `encounter_tables` 调 `unit_qi_regen`
  → 两侧各取上下界。**两侧都要有人才收这一格**（一侧为空 → 整格不印，同「空名册整格不印」）。
- `_span(values) -> [lo, hi]` —— **这一格的算术只有这一处，故它在 Main 不在屏上**。
- `world_context` 加第 14 个顶层键 `"qi_supply"`。**签名一个参数都没加** → `shot_runner` 零字节，
  `test_shot_runner` 的键集同源门自动跟随（两侧都从同一个函数取 keys）。
- 生产者上方那一大段注释写了三件事：病灶（U-3 的读数）、**够得着与够不着各是哪条链**、
  以及**刻意不做的四半**（概率说不出来 / boss 不计入 / 装备不改它 / 需求侧够不着）。

### 2.3 `godot/labs/skeleton_lab/battle_log.gd`（+3 条 UI 文案）

```gdscript
"qi_flow":      "每回合内力 你%s 敌%s",
"qi_flow_one":  "+%d",
"qi_flow_span": "+%d~%d",     # 下界在前
```

- 进 `UI` 表 → 自动进 `all_display_text()` → 缺字门自动扫到（本棒零白名单改动，`test_font_coverage` 全绿）。
- 注释里写死了**两条判据**：两侧分开印（合成一个词 = 把两个自变量绑成一个）、
  以及**不许出现任何评价词**（外部评审原话「不显示难度或推荐 build」）。

### 2.4 `godot/labs/skeleton_lab/screens/world_screen.gd`（+1 字段 +2 函数 +3 行接线）

- `var _qi_supply: Dictionary = {}` + `enter()` 里一行读取。
- `_qi_text(tile)`：两道闸（可见度 `BANDIT_HIDDEN` → 空串；`_qi_supply` 无此 tile → 空串），
  然后查表 → 选模板 → 拼字。**屏一次算术都不做。**
- `_qi_side_text(span)`：`lo == hi` 印 `+6`，否则印 `+0~6`。
  （`+6~6` 是一句会让人以为「这一格有几场不一样」的假话。）
- `_refresh` 的邻接按钮循环里插一行，**位置在匪患与战绩之间**：
  D-18/P2 立的分组是「这一格**是什么**」在前、「**你**干过什么」在后；
  匪患与内力都是目的地的内容事实，战绩读的是玩家自己的存档。接在最后会把这条分组打散。

### 2.5 三份测试（+8 条 · 3 处既有断言随文案改口）

| 文件 | 新增 | 意图 |
|---|---|---|
| `test_world_screen.gd` | `test_w3_the_screen_tells_the_two_roads_apart_before_the_player_commits` | **判据 ③ 本身**：竹林道路口两颗按钮上那句话必须不同，且断供那一格**两侧各自**说出 0；顺带逐字扫「难/易/推荐/不利/危险」 |
| | `test_w3_the_numbers_follow_the_encounters_the_tile_really_hangs` | **换内容门**：把 tile 的 `encounter_tables` 换成单场逐个试（13 份 → **9 句互不相同的话**），期望值走**原始 JSON** |
| | `test_w3_reading_one_side_would_be_visible` | **只读一侧可见**：12 份两侧不同的遭遇逐份钉（屏这一层） |
| | `test_w3_the_qi_line_is_gated_exactly_like_the_ambush_line` | 可见度闸与匪患/战绩同一道 |
| | `test_w3_a_road_with_nobody_on_it_keeps_quiet_about_qi` | 清河镇整格不印，且下推数据里是**键不存在**不是 `[0,0]` |
| `test_world_encounter.gd` | `test_the_qi_regen_is_exactly_what_the_template_writes_on_each_side` | 13 份逐份对原始 JSON（钥匙这一层） |
| | `test_w3_reading_the_wrong_side_would_be_visible` | 读错侧可见（钥匙这一层） |
| | `test_w3_exactly_one_template_pays_no_stipend_and_it_pays_neither_side` | **把「今天没有单侧断供」这个前提本身写成会红的断言** |
| 既有改口 | `W1_EXPECTED_BUTTONS_AT_BAMBOO`（golden，3 句） · `test_neighbor_buttons_disclose_the_ambush_risk` · `test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar` · `test_skeleton_main.test_the_first_world_screen_a_player_sees_already_discloses_the_only_road_out` | 按钮多一格 |
| **投影挪位** | `_tally_of` `parts[3] → parts[4]`，新增 `_qi_of` = `parts[3]` | **W-1 那条注释预告过的脆弱，这次被实测抓住**：不挪 → 6 条战绩断言红成「期望『未曾交手』、屏上『每回合内力 你+6 敌+1』」 |

**没改的**：`sim/loop_sim_runner.gd`（观察面刻意没追平，理由见 §6-3）· `shot_runner.gd` · `.tscn` ·
`test_shot_runner.gd` / `test_loop_sim.gd`（都在我 owns 里，实测不需要动，全绿）。

### 2.6 实测读数（屏上真的印出来的那几句）

| 站在 → 去 | 内力那一格 |
|---|---|
| 竹林道 → 废弃镖局 | `每回合内力 你+0~6 敌+0~5` |
| 竹林道 → 破庙 | `每回合内力 你+6 敌+2~6` |
| 竹林道 → 清河镇 | **整格不印** |
| 清河镇 → 竹林道 | `每回合内力 你+6 敌+1` |
| 破庙 → 黑风寨山脚 | `每回合内力 你+6 敌+3` |
| 破庙 → 石佛崖 | `每回合内力 你+6 敌+6` |
| 废弃镖局 → 乱葬岗 | `每回合内力 你+6 敌+1` |

**布局**（`test_longest_neighbor_button_is_measured` 的原样读数，枚举基底仍是 W-1 那 210 屏）：

```
[layout] 最长邻接按钮（**今天内容**的真上界）= '废弃镖局（路上 2 天 · 粗知 · 匪患常有 · 每回合内力 你+0~6 敌+0~5 · 曾放倒 59994 人次）'，宽 548px（可视宽 640 - 左右 margin 12 = 628px，余 80px）· 枚举 126 屏（7 格站位 × 3 档可见度 × 6 档人次）
[layout] 最长邻接按钮（含**越界脚程**样本）= '废弃镖局（路上 9999 天 · 粗知 · 匪患常有 · 每回合内力 你+0~6 敌+0~5 · 曾放倒 59994 人次）'，宽 566px（余 62px）· 最高 20px · 枚举 210 屏
```

**W-1 的 398px → 548px（+150px），仍单行、仍余 80px。纵向零增长（零新节点）。**

---

## 三、C 阶段：变异钉（全套分母）

**隔离**：一次性 `git worktree`（`<scratchpad>/w3_mutwt`，跑完 `git worktree remove` + 目录清空），
**先跑一次确认它复现基线**：`61 scripts / 2274 tests / 2274 passing / 23716 asserts`（exit 0，246.9s）——
与主树逐值相同。**全部变异只在 worktree 里做，主树零污染**；回滚用系统临时目录里带唯一前缀的备份
（`<scratchpad>/w3_bak/`），**没有用 `git checkout`，仓库里没有建 `scratchpad/`**。

| # | 变异 | 全量结果 | 红在哪 |
|---|---|---|---|
| **M1** | `_tile_qi_supply` 直接 `return out`（生产者返空） | **2261 passing / 13 failing · 23583 / 23716 asserts** | 见下 |
| **M2** | `unit_qi_regen` 返回 `{"player": player, "enemy": player}`（敌方那一侧读玩家的数） | **2265 passing / 9 failing · 23663 / 23716** | 见下 |
| **M3** | `_qi_text` 恒返 `"难度：难"` | **2267 passing / 7 failing · 23681 / 23716** | 见下 |
| **M3′** | `UI["qi_flow"]` 改成 `"补给 %s/%s"`（措辞退化但**仍跟着内容变**）+ 同步改掉那一条 golden | **2274 passing / 0 failing · 23716 / 23716（全绿）** | **无 —— 这一半没有牙** |

### M1 —— 13 条红，但**只有 6 条是真信号**，另 7 条是投影塌位的连带

真信号（读得出玩家侧后果的）：

```
[Failed]:  ["未曾交手"] expected to not equal ["未曾交手"]:  两条路的内力那一格印成了同一句 '未曾交手' —— 那等于屏没有区分这两种处境。**判据 ③ 要的正是这一句能把它们分开**：废弃镖局挂着的四场里有一场两侧 `qi_regen` 全 0，而破庙没有；U-3 实测这件事把控制流在那一格的优势从 +67.92 压到 +25.26、对速杀 build 却只动了 0.23 —— **同一格内容对两套 build 的含义方向不同**

[Failed]:  ["未曾交手"] expected to equal ["每回合内力 你+6 敌+1"]:  把竹林道挂的遭遇换成 'enc.qinghe.bamboo_ambush' 之后，屏上那一格必须逐字是 '每回合内力 你+6 敌+1'，屏上却是 '竹林道（路上 2 天 · 明知 · 匪患 30% · 未曾交手）'。**不跟着换 = 那句话根本不是查出来的**，而内容一动它就开始骗人
```

红的 13 条：`test_w3_the_screen_tells_the_two_roads_apart_before_the_player_commits` ·
`test_w3_the_numbers_follow_the_encounters_the_tile_really_hangs` · `test_w3_reading_one_side_would_be_visible` ·
`test_w1_the_price_tag_is_the_sentence_we_meant_to_write`（golden） ·
`test_neighbor_buttons_disclose_the_ambush_risk` · `test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar` ·
`test_the_first_world_screen_a_player_sees_already_discloses_the_only_road_out`（端到端）
**+ 7 条 P2 战绩门**（`test_the_tally_on_a_road_equals_…` 等）。

**⚠️ 那 7 条我不算作本棒的牙，照实说**：它们红是因为 `_tally_of` 用的是位置 `parts[4]`，
内力那一格没了之后位置塌回去了 —— 那是**投影**在红，不是**战绩**在红。
（`test_w3_the_screen_tells_the_two_roads_apart` 那条红字里 `'未曾交手'` 出现在内力位上，就是同一件事的正面证据。）
**这类位置投影每被插入一次就会脆一次，W-1 的注释已经预告过，本棒把它第三次实测出来并写进了注释。**

### M2 —— 9 条红，钥匙层与屏层**各自**都有牙

```
[Failed]:  ["每回合内力 你+6 敌+6"] expected to equal ["每回合内力 你+6 敌+1"]:  'enc.qinghe.bamboo_ambush' 两侧回气不同（玩家 [6] / 敌方 [1, 1]）—— 屏必须两侧各印各的。只读一侧 / 两侧读同一份，这一格就会把「你」和「他」说成同一件事，而 U-3 的 2×2 实测这两半是**方向不同的两个效应**（玩家侧断供 = 失效面、敌方侧断供 = 定价）。屏上 '每回合内力 你+6 敌+6'
[Failed]:  ARRAY([6]) != ARRAY([1, 1]).        ← test_the_qi_regen_is_exactly_what_the_template_writes_on_each_side
```

红的 9 条：`test_the_qi_regen_is_exactly_what_the_template_writes_on_each_side` ·
`test_w3_reading_the_wrong_side_would_be_visible`（钥匙层） ·
`test_w3_reading_one_side_would_be_visible` · `test_w3_the_screen_tells_the_two_roads_apart_…` ·
`test_w3_the_numbers_follow_the_encounters_…`（屏层） · 三条按钮文案门 + 端到端那条。

**🔴 这一颗是本棒最该被检查的一颗，因为它差一点就是一道假门。**
你在棒书里预警的正是它：*「如果它全绿，先怀疑分母不怀疑变异」*。
**我在 A 阶段扫内容时先撞上了那个陷阱的前提**：全仓唯一那份断供是**两侧同时**断的
（46 份里 1 份，单侧 **0** 份）。也就是说 —— **如果我把这一格设计成「断供 / 不断供」的布尔标签
（只在断供时印一句话），那么「只读玩家侧」「只读敌方侧」「两侧读同一份」三个变异下屏上的字逐字相同，
M2 会全绿，而门看起来是有的。** 两个自变量被内容绑成了一个。
**避开它的不是运气，是把展示形状从布尔换成逐侧的整数**（今天六格产出五句互不相同的话，
13 份遭遇产出 9 句）。这条前提本身现在是一条会红的断言：
`test_w3_exactly_one_template_pays_no_stipend_and_it_pays_neither_side`
（红字里写着「这一条红了不是坏事：它说明内容侧终于有了单侧断供的样本，于是那两条门可以收紧了」）。

### M3 —— 7 条红，**这一条能被自动检出，但只检出得了一半**

```
[Failed]:  ["竹林道（路上 2 天 · 粗知 · 匪患常有 · 难度：难 · 未曾交手）"] expected to equal ["竹林道（路上 2 天 · 粗知 · 匪患常有 · 每回合内力 你+6 敌+1 · 未曾交手）"]:  新游戏第一屏那颗唯一的按钮…
[Failed]:  按钮上出现了「难」—— 外部评审原话是邻接按钮**不显示难度或推荐 build**，而这一格对两套 build 的方向不同，任何把它压成一个词的写法都会对一半玩家说反话。按钮全文 '废弃镖局（路上 2 天 · 粗知 · 匪患常有 · 难度：难 · 未曾交手）'
[Failed]:  ["难度：难"] expected to not equal ["难度：难"]:  两条路的内力那一格印成了同一句 '难度：难' —— 那等于屏没有区分这两种处境…
```

**三道不同的门各自抓到它**：① 逐字扫五个评价词；② 「两条路必须说两句不同的话」；
③ 换内容门（常量不随内容变）。加上 golden 与三条按钮文案门，共 7 条。

**⚠️ 但「这一条能不能被自动检出」的诚实答案是「一半能」，我用第四颗钉把那一半量出来了。**
**M3′**：把 `UI["qi_flow"]` 换成 `"补给 %s/%s"`（**仍然跟着内容变**、仍然两侧分开、只是更差的一句话），
并同步更新那一条写死的 golden → **全量 2274 条全绿**。

→ **所以我的结论是**：这几道门守得住的是「**这句话必须是查出来的**」与「**改动必须是可见的**」
（golden 让任何文案改写都无法静默发生）；**它们守不住的是「新的措辞是不是更好」——
那件事没有门，只有人。** 我不假装有。这一句已经写进 STATUS「不要做」。

### C 阶段的机械复核

```
$ git worktree list        # 收尾后，w3_mutwt 已不在列
$ git status --porcelain   # 主树只有本棒的改动，见 §4.3
```

---

## 四、九道门 + GUT 原始输出

### 4.1 九道门（收尾实测，全部本棒复跑）

```
=== check_gd ===
check_gd: 检查 125 个文件,0 个失败
exit=0
=== check_rng ===
check_rng: 扫描 123 个文件,0 处违规
exit=0
=== check_lab_boundary ===
check_lab_boundary: 扫描 63 个文件,0 处违规
exit=0
=== check_content ===
check_content: 扫描 224 个内容文件,0 处违规,44 处引用因类别无内容跳过
exit=0
=== check_project ===
check_project: 校验 10 项,0 项不符
exit=0
=== check_status_freshness ===
check_status_freshness: 6 个 lab，阈值 2，0 个超标
exit=0
=== check_docs ===
check_docs: 扫描 6 份文档,0 处数字不一致,0 处门集合不全
           实测：GUT 2274 条 · 门 9 道（7 道 Python + --import + GUT）· 测试文件 61 个（其中 34 个带 refcounted 约定测试） · ADR 6 份 · 聚合报告 67 份
exit=0
=== import ===
exit=0
=== tools clean ===
（git status --porcelain tools/ 输出为空）
```

⚠️ **`check_docs` 因本报告落盘而红两处，且那两处不在我 owns —— 这是预告过的、也已经实测过的。**
上面那次实测是**写本报告之前**跑的（聚合报告 **67** 份）。本报告落盘 → **68** 份，实测：

```
$ python tools/check_docs.py ; echo $?
  FAIL  [reports] README.md:229: 文档写 67，实测 68 · 依据 reports/*.md 份数
  FAIL  [reports] README.md:730: 文档写 67，实测 68 · 依据 reports/*.md 份数
check_docs: 扫描 6 份文档,2 处数字不一致,0 处门集合不全
           实测：GUT 2274 条 · 门 9 道 · 测试文件 61 个 · ADR 6 份 · 聚合报告 68 份
1
```

**README 不在本棒 owns，棒书明说门驱动数字交派棒人。两行 67 → 68，交给你。**
（那一行自己带着注释声明它是**故意留成会腐烂的** —— `tools/tests/test_check_docs.py` 的 D-20
回归钉要用它证明这道门看得见 README 这张表。同 U-3 §5.2 / W-2 §5.5 / V-2b §5.6。）

### 4.2 GUT 全量

```
Totals
------
Scripts              61
Tests              2274
Passing Tests      2274
Asserts           23716
Time              175.756s

---- All tests passed! ----      (exit 0)
```

**基线（本棒开工前实测，同一台机）**：`61 / 2266 / 2266 / 23590`（218.5s，exit 0）。
→ **净增 +8 条测试、+126 条断言，测试文件数仍是 61（零新建）。**

⚠️ **诚实记账：第一次全量跑出了 3 条红，我判它是那个已知的假红并复跑确认。**
第一次全量：`2271 passing / 3 failing`，三条全部落在 `test_skeleton_main` 的存档/`run_seed` 那一族
（`test_a_run_seed_reaches_the_world_stream_not_only_the_battle_line` 期望 7 读到 1、
`test_a_v4_save_without_run_seed_still_plays_the_authored_run`、`test_restarting_carries_nothing_across_runs`）。
**判据不是「重跑绿了所以没事」**，而是三条：① 它们读的是 `user://test_skeleton_saves`，
正是 EXEC_PLAN 记载的那个共享资源；② 本棒**一个字节都没碰** state / save / `run_seed` 任何一条路径；
③ 单跑 `-gselect=test_skeleton_main.gd` **130/130 全绿**（改动落地后跑的），复跑全量 **2274/2274 全绿**。
**这是 orchestrator 侧需要自行复跑确认的那一类，我照棒书要求点名报告，不当它没发生。**

### 4.3 `tools/` 零字节 + 工作树全貌

```
$ git status --porcelain
 M godot/labs/skeleton_lab/CONTRACT.md
 M godot/labs/skeleton_lab/STATUS.md
 M godot/labs/skeleton_lab/battle_log.gd
 M godot/labs/skeleton_lab/main.gd
 M godot/labs/skeleton_lab/screens/world_screen.gd
 M godot/labs/skeleton_lab/world_encounter.gd
 M godot/tests/unit/test_skeleton_main.gd
 M godot/tests/unit/test_world_encounter.gd
 M godot/tests/unit/test_world_screen.gd
 M reports/demo/world_decisions.gif
 M reports/shots/*.png（9 张）
?? reports/shots/w3_world_two_roads_apart.png
?? reports/w3_the_supply_side_of_a_resource_nobody_could_see.md

$ git status --porcelain tools/        # 空
```

---

## 五、截图与 gif 指纹变化

**判据**：这一棒改的是**邻接按钮**上的字，而「可去之处」恒在折叠线以上（D-21）→
**每一张 `--screen world` 的截图都改了像素**。逐张按 `reports/shots/RECIPES.md` 的配方重产
（**不加 `--headless`**，需真 framebuffer）。

| 文件 | 旧指纹（sha256 前 16） | 新指纹 |
|---|---|---|
| `x3_world_fresh_no_medicine.png` | `c0592fc3883a7f21` | `bb540a201e67a7d6` |
| `x3_world_spent_one_medicine.png` | `c42d29bb3cb3d3d1` | `1c3b4a83108b9a6c` |
| `x3_world_unscathed_one_medicine.png` | `9f56e7e01065eae8` | `90af377eed25e0d8` |
| `x3_world_waste_23.png` | `831b8fb8c5c009b2` | `e76efe9e31bcf1b7` |
| `x6_world_collapsed_can_rally.png` | `e020a70a67fe0294` | `7745d3135bada697` |
| `q4_world_boss_weakness.png` | `0de5f983af880020` | `133597c369c6422d` |
| `r2_world_exposure_thunder.png` | `ec71b76ad9933abb` | `d2043d7843b3d483` |
| `z4_world_equip_price.png` | `8e15ee740718a9f9` | `bfe8d096f76d32e2` |
| `z4_world_equip_downgrade.png` | `bcd879b069679ccf` | `d42b15ee2e8fdc18` |
| **`w3_world_two_roads_apart.png`（新）** | — | `a8d8ad74dabdafb0` |
| `reports/demo/world_decisions.gif` | `1269621e5e6b32f7` | `fbd01f4d390a4505`（145 280 B / 21 帧；`--verify` 逐帧字节一致 `sha256=ea10d97a76d3770b…`） |

**没重产的**：`battle.gif` / `pursuit.gif`（战斗屏，本棒零像素改动）· `menu_*.png` ·
`w1_*.png`（战报屏）· **配方已丢失的那批旧图**（`world_full_loop` / `world_insight_*` /
`world_spent_*` / `world_wounded` / `wt7a_*` / `wt7b_world_*`）——
RECIPES.md 自己写着它们**早于 X3 就已过时、命令行已丢失、不要直接引用**。**我没有去猜它们的配方。**

### 交给你的三件（都不在我 owns）

1. **`reports/shots/RECIPES.md` 要加一行配方**（新增截图的规矩是「没有配方的截图视为不可信证据」）：
   ```
   | `w3_world_two_roads_apart.png` | **判据 ③ 的验收面**：站在竹林道那个路口，三条路各说各的内力供给 —— 破庙 `你+6 敌+2~6` / 废弃镖局 `你+0~6 敌+0~5` / 清河镇整格不印（那条路上没人拦你）。**「这两种处境」第一次在屏上可区分。** | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-move tile.qinghe.bamboo_road --out $PWD/reports/shots/w3_world_two_roads_apart.png` |
   ```
2. **`world_decisions.gif` 的指纹史要续一格**：RECIPES 里记的最后一个是 Q-2 的 `1a5e0e06…`，
   **而我重产之前仓库里那支的指纹已经是 `1269621e…`** —— 也就是说 **Q-2 之后又有一棒改了进屏的字
   而没有续指纹史**（不是本棒造成的，但本棒的重产会把它盖掉，故点名）。
   新的一格：`ea10d97a…`（逐帧）/ `fbd01f4d…`（gif 文件）。
3. **`README.md` 那两行「聚合报告 67 份」→ 68**（本报告落盘导致）。

---

## 六、我最该被质疑的几处

1. **🔴「上下界」是我选的展示形状，而它抹掉了「四场里的一场」这条最有用的信息。**
   `你+0~6` 说的是「这条路上有一场你回不了气」，**没说是四场里的一场**（6.25%）。
   玩家可能把它读成「这一格经常断供」。
   我拒绝印概率的理由是「屏不复述 `TravelResolver` 的等权抽取规则」——
   **但那条理由的强度取决于你认不认「`encounter_tables.size()` 求个倒数」算复述结算规则。**
   我认为算（W-1 已经为同型的事立过纪律：屏不复述 `days_elapsed +=`），
   **但这是一个判断，不是一个事实**，你完全可以推翻它并要求我印分布。
   缺的那个零副作用入口已写进 STATUS 交 world_tile_lab。

2. **🔴 M2 那颗钉的牙，来自「我选了数值而不是布尔」这个设计决定，不来自门本身。**
   换句话说：**这三条门的强度是被展示形状决定的，而展示形状是我定的。**
   如果下一棒觉得「恒印两侧的数太吵，改成只在断供时印一句」，
   **它会在不碰任何一条门的情况下把这三条门一起废掉**（因为唯一的断供样本是两侧同时的）。
   我把这条写进了 STATUS「不要做」和 CONTRACT 的 🔴 段，**但那是文字不是门** —— 这一层没有机械保护。

3. **🟡 M1 的 13 条红里有 7 条是投影塌位的连带，不是内力这件事在红。**
   我在 §三 里拆开报了，但如果只看「13 条红」这个数字，会高估这颗钉的分辨率。
   **真正只由内力驱动的是 6 条。**

4. **🟡「两侧上下界」跨遭遇又跨单位，而这两层聚合的语义不一样。**
   破庙敌方 `+2~6` 里，`6` 与 `2` 是**同一场**里的两个人（`temple_thunder_guard`），
   而废弃镖局敌方 `+0~5` 里 `0` 与 `5` 是**两场不同的仗**。
   **屏上这两种情况长得一模一样。** 我认为在按钮那一格的宽度预算里分不开（且分开要先决定
   「一场敌方算几」，那是个建模决定），但这是一处真实的语义压扁。

5. **🟡 我给「新游戏第一屏」那条端到端门加了整串断言，于是它现在同时钉着五件事**
   （地名 / 脚程 / 可见度 / 匪患 / 内力 / 战绩）。**好处是任何一格塌了都红；
   坏处是它红的时候你要读整串才知道是谁塌了。** D-18 当年选整串断言是为了挡「三档印同一句」，
   我沿用了，但格数从 4 涨到 6 之后这个权衡的性价比在下降。

6. **🟡 我没有量「这一行真的改变了玩家的选择」，因为本棒没有这样的实验面。**
   `observable_greedy` 是唯一「只吃屏上真渲染字段」的策略，而我**刻意没给它加这个字段**（§6-3）。
   于是「判据 ③ 落地了」在本棒里是一句**关于信息可得性**的话，
   **不是**一句关于「玩家（或策略）真的因此换了路」的话。后者要一整棒，且要先声明预期。

---

## 七、我不同意你哪几条

1. **「世界屏该显示什么：**这一格双方内力都不回复**」—— 这句话我判它不成立，并且没有照做。**
   理由在 §A-3：`escort_ironclad` 是废弃镖局**四张**遭遇表之一，等权抽取，
   单步撞上的概率 6.25%。**把它写成一句关于「这一格」的断言，屏就在 3/4 的场次上骗人。**
   （这一条不是 U-3 的错 —— 它量的是**那一场仗**，那一层它全对；错在从「那一场」到「那一格」这一跳，
   而那一跳恰好是我这一棒的全部工作面。）

2. **「参照 `_tile_tally` / `_boss_exposure_rows` 的做法」—— 我只照了前者，并且认为后者是错的参照。**
   `boss_exposure` 是**区级**的（一个常态隐藏的 Label），因为 boss 只有一个；
   内力供给是**逐格**的，落点只能是按钮。照 `boss_exposure` 会需要一个新节点 + 改 `.tscn` +
   动 `BOX_CHILDREN` 那道 drift 门，而且要为「三条路三句话」另造一套排版
   （`_tally_text` 的注释已经把这条路走过一遍并否掉了）。**零新节点是这条选择的直接后果。**

3. **「M3：把屏上那行文案改成『难度：难』→ 想清楚这条能不能被自动检出」——
   能，但你问的问题比你自己以为的更值钱，所以我多跑了一颗钉。**
   「难度：难」这个**具体**变异被三道门抓到（§三）；
   但「把它改成一句同样跟着内容变、只是更差的话」**全量全绿**（M3′，2274/2274）。
   → **正确的说法不是「这一条有牙」也不是「这一半没有牙」，而是：
   门守得住「必须是查出来的」和「改动必须可见」，守不住「新措辞是不是更好」。**

4. **关于「别写成难度标签」这条约束本身，我要加一句：它今天成立，但它成立的理由会过期。**
   屏不下判断的**真正**理由不是「评审禁止」，而是**屏说不出需求那一半**（`LoadoutDef` 那堵墙）。
   等那堵墙倒了（判据 ④ 裁决回来、或 combat 给一个纯静态的 `loadout_qi_cost` 入口），
   「这一格对你这套 build 是什么意思」就会变成一件**屏真的知道**的事。
   **到那天，「不许下判断」这条纪律要重新论证一次，不能靠今天这份 CONTRACT 里的措辞自动续期。**
   我把这条写进了 STATUS「下次建议」。

5. **一条更小的、但我认为你会想知道的**：棒书把 `test_shot_runner.gd` / `test_loop_sim.gd` 列进了我的 owns，
   **而这一棒一个字都不需要改它们** —— 键集同源门两侧都从同一个函数取 keys（加键自动跟随），
   观察面刻意没追平。**owns 划得比需要的宽不是错**，但值得记一笔：
   这两份文件本可以留给并行棒。

---

## 八、复现

```powershell
# 本棒那 8 条门
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_screen.gd -glog=3 -gexit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_encounter.gd -glog=3 -gexit
# 九道门
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
# 判据 ③ 的那张图（**不能加 --headless**）
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 `
  --after-move tile.qinghe.bamboo_road --out $PWD/reports/shots/w3_world_two_roads_apart.png
# 「tools 零字节」复核（本棒不 commit，故用工作树形式）
git status --porcelain -- tools     # 必须为空
```

### A 阶段那次内容扫描（一次性，不入库）

```python
# 46 份模板 × 两侧 qi_regen；13 份触发器 → 模板；7 份 tile → encounter_tables
import json, glob, os
for p in sorted(glob.glob('godot/labs/combat_lab/data/encounters/*.json')):
    j = json.load(open(p, encoding='utf-8'))
    pl = [u.get('qi_regen', 0) for u in j['units'] if u.get('side') == 'player']
    en = [u.get('qi_regen', 0) for u in j['units'] if u.get('side') == 'enemy']
    print(os.path.basename(p), pl, en)
```

（这份扫描的结论现在**同时**是一条会红的断言：
`test_world_encounter.test_w3_exactly_one_template_pays_no_stipend_and_it_pays_neither_side`
—— 逐份扫 46 份模板，两侧全断必须恰 1 份、单侧全断必须 0 份。**扫描会腐烂，门不会。**）
