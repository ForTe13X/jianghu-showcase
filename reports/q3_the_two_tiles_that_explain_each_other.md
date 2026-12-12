<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 世界屏多了一行「此地」，说的是这一格与**另一格**之间那条已经存在的机制关系。**
> 四句话，两对格子：乱葬岗↔废弃镖局（共用 `loot.qinghe.escort_scrap`）· 石佛崖↔破庙（共用 `loot.qinghe.temple_relic`），
> 外加破庙/石佛崖那句「**3 套武学要参悟的秘籍，就出在此地**」。
> **零新 context 键 · 零新信号/动作/WorldDelta · `main.gd`/`shot_runner.gd`/`tools/**` 零字节 · 零新测试文件 · 零新 ID。**
>
> **② 每一句都是屏在运行时**推**出来的，不是登记的台词。**
> `_echo_parts(grid, cur)` 读的是 `SkeletonGameState.BATTLE_SPOILS` × `WorldGrid` 里每一格的 `loot_tables`
> —— 改任何一侧的内容，屏上这句话**当场跟着变**。登记表会腐烂，推导不会。
>
> **③ 七格里只有四格有话说，而剩下三格不是漏做。**
> 清河镇 / 竹林道 / 黑风寨山脚的掉表**都只有一个水龙头**（全量点数见 §二.2），
> 它们在机制上确实与别的格子无关。**硬给它们编一句就是写氛围**，而判据第一条就是
> 「删掉它玩家会不会少知道一件用得上的事」。
>
> **④ 派棒书列的六个候选里，我做成两个、判掉两个、卡住两个 —— 而卡住的那两个卡在**不同的**东西上。**
> 「破庙的金刚尊者自己挂着雷罩门」**卡在 owns**（只差 `main.gd` 一个 `world_context` 键，两个类都在白名单里）；
> 「雷部护法打什么属性」**卡在 R2 那堵 `LoadoutDef` 墙**（裁决未回）。
> **把这两条并称「够不着」是我上一棒的前辈们容易犯的量纲错，本报告 §五 逐条分开写。**
>
> **⑤ 屏没有多少地方，而这一次「先量再决定」真的改变了做法。**
> 我原打算把这几句接在 `%LootLabel` 后面（本仓「优先塞进既有那一行」的既定路），
> **量下来接不动**：本行最长 480px，而 `%LootLabel` 自己已占约 170px → 撑破 628px 可用宽。
> 故走 `%Rally`/`%ExposureLabel` 那条既定路：`.tscn` 里常态隐藏，**无话可说的三格布局逐值不变**
> （新游戏站的正是清河镇 → 488px / y=68 一个像素没动）。
>
> **⑥ 变异钉 8 处捕获 8 处，两个方向都钉住了。**
> 「改数据不改文案」（清空 `abandoned_escort.loot_tables`）与「改文案不改数据」（改模板串）**都红**
> —— 后者能红是因为测试侧的 golden 是**写死的整句**；若它也用 `UI[...] % [从 JSON 读的地名]` 拼，
> 那个方向会两侧一起变、**永远不红**。**这是「比对断言的强度 = 较弱那一侧离真身有多远」在本棒的落地。**
> 另有一处「变异」实测**不红且不该红**（§六 M7），理由照实写了。

# Q-3 留档：让相邻的两格互相解释（2026-07-31）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `d52d719`（开工时工作树干净，收尾时仍只含本棒改动） |
| 引擎 | Godot 4.6.2-stable (official) |
| 本棒改动 | `skeleton_lab/{battle_log.gd, screens/world_screen.gd, screens/world_screen.tscn}` · `godot/tests/unit/test_world_screen.gd`（**+6 条 GUT**）· `skeleton_lab/{CONTRACT,STATUS}.md` · `world_tile_lab/STATUS.md` · 本报告。**零内容文件改动**（`world_tile_lab/data/**` 与 `combat_lab/data/encounters/**` 收尾 `git diff` 为空）· **零新 ID/tag**（`docs/ids_and_tags.md` 未动）· **`tools/**` 零字节** · 零新门 · 零新测试文件 · 零新 state 字段 |
| 变异钉备份 | 系统临时目录 `…\scratchpad\q3_bak\`（**不在仓库内**），收尾已逐份还原并复跑全量绿 |

---

## 一、我把「让这七格互相解释」翻译成了什么

派棒书的病灶原文是：

> 这七格互相解释不了。……玩家不知道为什么破庙有个金刚尊者，也不知道乱葬岗是干嘛的。

**「乱葬岗是干嘛的」这个问题今天在屏上有一个刺眼的形状**：那一格的 `loot_tables` 是 `[]`，
于是 `%LootLabel` 写着「此地无可搜之物」、搜刮按钮灰着 —— **它是一个纯粹的谜**。
而 Q-1 早就给过答案（`SkeletonGameState.BATTLE_SPOILS` 第 ③ 条纪律的原文）：

> 乱葬岗 `[6,7]` 在废弃镖局 `[6,6]` **正南**，他们扒的正是镖师的尸首 ——
> 于是那一格成为**四件甲那张表的第二个水龙头**，而它收的是血不是天数。

**那个答案至今只活在一段注释里，一个字都没上过屏。** 本棒做的就是把它印出来，
并把同一条规则的另外三个落点一起印出来。

### 1.1 判据（逐句过一遍派棒书那把尺子）

> 判据：**把那句话删掉，玩家会不会少知道一件他用得上的事？** 答案是「不会」就别写。

| 句 | 出现在 | 删掉之后玩家少知道什么 | 判 |
|---|---|---|---|
| `打赢这里的人，掉的是废弃镖局搜出来的那一批` | 乱葬岗 | **我为什么来这儿** —— 这一格搜不出东西，屏上此前对「那来干嘛」一个字都没有 | ✅ |
| `这里搜出来的，乱葬岗打赢也掉` | 废弃镖局 | **「今日已搜过」之后还能干什么** —— 同一批东西有第二个水龙头，那个收血不收天数 | ✅ |
| `打赢这里的人，掉的是破庙搜出来的那一批` | 石佛崖 | 同上（另一对） | ✅ |
| `这里搜出来的，石佛崖打赢也掉` | 破庙 | 同上（另一对） | ✅ |
| `3 套武学要参悟的秘籍，就出在此地` | 破庙 · 石佛崖 | **那本秘籍到底在哪。** 武学区那颗灰按钮写着「元素一击·奔雷破罡（**需参悟 雷音拳谱**）」，而**全游戏此前没有任何一处说过雷音拳谱从哪来** | ✅ |

**被同一把尺子判掉的三句**（写在这里免得下一棒重写）：

- **「强敌就守在这一格」** —— 下面两行的 `%BossLabel` 已经在说「强敌：破庙·金刚尊者 · 就在此地」。
  玩家不会少知道任何事。**判掉。**
- **「此地是死路」**（黑风寨山脚 / 石佛崖 / 乱葬岗）—— 「可去之处」下面只有一颗按钮，
  **那本身就是这句话**。判掉。
- **「黑风寨山脚 99.75% 打到 0 血」**（派棒书候选之一）—— 那是**实测难度**，
  ① 不在任何一份运行时数据里（屏推不出来，只能写死一个会腐烂的数），
  ② 正是外部评审点名禁止的东西（邻接按钮不显示难度），
  ③ 而那一格的匪患披露**已经在说 100%** 了。判掉。

---

## 二、四句话是怎么推出来的（以及为什么只有四句）

### 2.1 推导规则（`SkeletonWorldScreen._echo_parts`）

对当前格 `cur`：

- `spoils(t)` = `{BATTLE_SPOILS[e] | e ∈ t.encounter_tables}`（这一格**打赢**能掉的表）
- **① 用血换的那一侧**：`L ∈ spoils(cur)` 且 `∃ S ≠ cur, L ∈ S.loot_tables` → 「打赢这里的人，掉的是 `S` 搜出来的那一批」
- **② 用天数换的那一侧**：`L ∈ cur.loot_tables` 且 `∃ U ≠ cur, L ∈ spoils(U)` → 「这里搜出来的，`U` 打赢也掉」
- **③ 秘籍**：`BUILD_MANUAL_LOOT_TABLE ∈ (cur.loot_tables ∪ spoils(cur))` → 「`N` 套武学要参悟的秘籍，就出在此地」（`N` = `BUILD_UNLOCK_SKILL` 里非空的条数，**屏不写死这个数**）

**`other.id == cur.id` 那道跳过是 load-bearing 的**：废镖局与破庙自己也满足「打赢掉的表 = 自己搜刮的表」，
不跳就会印出「掉的是破庙搜出来的那一批」而玩家正站在破庙上 —— **一句真话，零信息**。
（变异钉 M6 打的就是这一处，同时打红了行宽门：那一屏会长到 **672px > 628px**。）

### 2.2 七格全量点数（这是「只有四句」那个断言的依据，不是抽查）

| 格 | `loot_tables` | `spoils(格)` | 有没有别格共用 | 屏上那一行 |
|---|---|---|---|---|
| 清河镇 | `market_common` | — | ❌ 没有任何 `enc.*` 把 `market_common` 当战利品 | （整行不出现） |
| 竹林道 | `bamboo_common` | `bamboo_common` | ❌ 两侧都只有自己 | （整行不出现） |
| 黑风寨山脚 | `blackwind_stash` | `blackwind_stash` | ❌ 两侧都只有自己 | （整行不出现） |
| **废弃镖局** | `escort_scrap` | `escort_scrap` | ✅ **乱葬岗**打赢也掉 | 「此地：这里搜出来的，乱葬岗打赢也掉」 |
| **乱葬岗** | **`[]`** | `escort_scrap` | ✅ **废弃镖局**搜得出 | 「此地：打赢这里的人，掉的是废弃镖局搜出来的那一批」 |
| **破庙** | `temple_relic` | `temple_relic` | ✅ **石佛崖**打赢也掉 | 「此地：这里搜出来的，石佛崖打赢也掉 · 3 套武学要参悟的秘籍，就出在此地」 |
| **石佛崖** | **`[]`** | `temple_relic` | ✅ **破庙**搜得出 | 「此地：打赢这里的人，掉的是破庙搜出来的那一批 · 3 套武学要参悟的秘籍，就出在此地」 |

**这张表是逐格枚举出来的，不是抽查**：`BATTLE_SPOILS` 全部 10 条 × 7 格的 `loot_tables`/`encounter_tables` 全读，
门 `test_q3_each_tile_says_exactly_what_its_own_content_says` **七格一格不落**逐字对 golden
（三格的期望值是空串 **且**节点须不可见 —— 少了那三格，「无条件对每一格都印点什么」也能全绿）。

### 2.3 那句话点的名，总是玩家此刻按得到的那颗按钮

两对格子**都相邻**（乱葬岗 `[6,7]`↔废镖局 `[6,6]`、石佛崖 `[7,4]`↔破庙 `[7,5]`），
于是「此地」那一行点到的地名**总是在下面那份「可去之处」里** —— 读完抬眼就能按。

**这是「互相解释」与「一条冷知识」的分界，故它有一道自己的门**
（`test_q3_a_named_tile_is_always_one_the_player_can_walk_to_right_now`，实测 **4 处点名全部落在当屏邻居里**）。
**它断言的不是真假，是可用性**：把某一格挪远，那句话仍然是真的，但它不再指路 ——
红字照实这么写（变异钉 M5）。

### 2.4 唯一一个写死的内容端点，以及它的强度靠什么顶着

`SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE = "loot.qinghe.temple_relic"`（**不是新 ID**，loot_lab 既有内容）。

**它推不出来**：「哪张掉表里有秘籍」要读 `loot_lab/data/{loot,items}/*.json`，
而**屏不加载任何数据**（本文件从头到尾的分工：Main 持有内容、屏只摆已经算好的东西）；
接进来要给 `SkeletonMain.world_context` 加一个键 + 一份注入目录，而 `main.gd` 不在本棒 owns。

**故它的强度靠一道读真 JSON 的门顶着，而不是靠那行常量本身**：

> `test_q3_the_manual_line_names_a_table_that_really_teaches_those_builds`
> —— `SkeletonGameState.BUILD_UNLOCK_SKILL` 里**每一个**非空 `skill.*`，
> 都必须有一本 `learn_skill_id` 指向它的秘籍**真的躺在那张表的 `entries`/`guaranteed` 里**。

实测读数：`loot.qinghe.temple_relic` 的 **9 件物品**教得了
`skill.palm.fugu_zhang` · `skill.palm.hantan_zhang` · `skill.fist.leiyin_quan` · `skill.palm.xihun_zhang`；
挂了门限的 build 是 `chen_yu.control` · `chen_yu.oneshot` · `chen_yu.breakout_focus` **三套，全部命中**。
（第四本 `xihun_zhang_pu` 不解锁任何 build —— 那是 `BUILD_UNLOCK_SKILL` 注释里写明的刻意设计，
故门验的是「每个门限都有秘籍教」而不是「每本秘籍都解锁一套」。）

**这正是派棒书那条纪律要的形状**：弱的那一侧就是这行常量，而门比的正是**它与真内容**，
不是拿我自己抄的第二张表去验第一张。变异钉 M4（把它改指 `escort_scrap`）实测红，
红字是「屏上那句话现在是假的：……在 `loot.qinghe.escort_scrap` 那张表里没有任何一本秘籍教它」。

---

## 三、放在哪，为什么是那儿，量到的余量

### 3.1 位置：`%Box` 新增常态隐藏节点 `HereEchoLabel`（23 → 24），紧跟 `HereLabel`

读起来是一串：
`所在：乱葬岗（明知）` → **`此地：打赢这里的人，掉的是废弃镖局搜出来的那一批`** → `身上：…畏雷 −100%` → `可去之处`。
前两行是「这一格是什么」，第三行是「我带着什么」，然后才是选择 —— 与 D-21 那条「先读状态、再做决定」同向。

### 3.2 为什么**不是**接在既有那一行后面（本仓「优先塞进既有区块」的既定路）

**因为量下来接不动。** 这是本棒唯一一处「先量再决定」真的改变了做法的地方：

| 候选宿主 | 它自己占多少 | 加上「此地」最长那一句之后 | 判 |
|---|---|---|---|
| `%LootLabel`（`行囊：99 件 · 此地今日已搜过`） | 约 170px⁺ | **> 628px** | ❌ 撑破可用宽 |
| `%HereLabel`（`所在：石佛崖（明知）`） | 约 120px⁺ | 约 590px⁺（**余量只剩个位数汉字**） | ❌ 一个字都不敢再加 |
| **新增常态隐藏 Label** | 0px（隐藏不参与最小尺寸） | **480px / 628px（余 148px）** ← **实测** | ✅ |

> ⁺ **前两行是按 ADR-0006 的 2:1 网格算的估值**（汉字 12px / 拉丁 6px），不是量出来的 ——
> 我没有为了报一个数去真的把它们接上再拆掉。**唯一的实测是第三行的 480px。**
> 但两者的结论不依赖精度：`%LootLabel` 那一格差着 **一百多 px**，
> `%HereLabel` 那一格余量小于「以后再加半句话」所需的量，而这一行**本来就还会长**
> （内容一多第三对关系，它就多一截）。

横向滚动是关掉的（`horizontal_scroll_mode = 0`），**撑破 = 被裁掉，比换行更坏**。

### 3.3 我量到的那一行的真上界与余量（**每一个都是本棒实测，不是抄的**）

| 读数 | 值 | 与 Q-3 之前 |
|---|---|---|
| **最长「此地」行**（七格穷举） | **480px**（可用 628px，**余 148px**），行高 12px 单行 | 新增 |
| 新游戏内容最小高（站清河镇 = 无话可说） | **488px** | **逐值不变** |
| 残血 + 一瓶药 | **496px** | **逐值不变** |
| 「可去之处」首按钮顶边 | **y=68**（折叠线 y=332） | **逐值不变** |
| `%Back` 底边 | **y=356** | **逐值不变** |
| 满目录内容最小高 | **1182px** | **逐值不变**（那一屏也站清河镇） |
| **有话说的那一格**（乱葬岗） | **504px**（+16 = 12px 行高 + 4px 间距） | 新增 |
| 气血行两个上界 | **546px / 504px** | **未碰** |
| 最长邻接按钮 | **320px**（枚举 126 屏） | **未碰** |
| 行装按钮**真上界** | **602px**（可用 628px，**余量 26px**，穷举 4800 种多槽在身组合） | **未碰** |

> **「余量 26px」那个数我复跑了，没有引用 R2 报的 590**（派棒书点名的那个教训）：
> 590 是 V2「穷举单穿 23 件」那一档，S1 穷举 4800 组合才发现真值是 **602**。
> **本棒一个字都没往行装按钮上加**，故那 26px 原样还在。

### 3.4 那三格无话可说时，一个像素都没多花

`.tscn` 里 `visible = false`，而**隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算** ——
新游戏那一屏站的正是清河镇（三个无话可说的格之一），故 488 / 496 / y=68 三条既有读数逐值不变。
这条前提单独有一道门（`test_q3_saying_nothing_costs_nothing`，含「有话说的那一格真的长出了一行」的正对照，
否则那个 488 可能是被一个**恒不可见**的节点满足的）。

---

## 四、缺字门读数（**没有换过字**）

`godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_font_coverage.gd -glog=3 -gexit`

```
11/11 passed.
[Passed]: 517 个 display_name 的全部字形均覆盖
[Passed]: 15 张含非 ASCII 的 const 表全部已进 all_display_text()（共 176 条已登记文案）
[Passed]: 字体缺 0 个可打印 ASCII 字形
```

**缺字 0 个，一个字都没换过。** 本棒往 `SkeletonBattleLog.UI` 加了 **4 条**模板
（`here_echo` / `echo_spoils_from` / `echo_spoils_to` / `echo_manual_source`），
它们随 `UI` 自动进 `all_display_text()`，故 G4 那道反射门（「新增中文 const 表必须登记」）也自动覆盖到。

**地名不进 const 表**：屏上那几个「废弃镖局 / 乱葬岗 / 破庙 / 石佛崖」是 tile 的 `display_name`，
权威在 `world_tile_lab/data/tiles/`，缺字门扫 `data/` 已覆盖 —— 同物品名/词条名的既定分工。
**抄一份进 const 表就等于内容改名之后屏上还印着旧名字。**

> ⚠️ **一处要照实说**：`test_world_screen.Q3_EXPECTED_HERE_ECHO` 里有**整句中文**。
> 那是 **golden 期望值不是第二份 UI 文案**（它一个字都不会被渲染，同 golden replay 的期望串），
> 真正上屏的模板仍只有 `battle_log.gd` 那一份。**而且它必须是写死的整句** ——
> 若也用 `UI[...] % [从 JSON 读的地名]` 拼，「改文案不改数据」那个方向的变异会两侧一起变、永远不红（§六 M3）。

---

## 五、我够不着的那几条（**两堵不同的墙，别把它们混成一句「够不着」**）

派棒书列了六个现成候选。逐条交代：

| # | 候选 | 结果 |
|---|---|---|
| 1 | 乱葬岗与废镖局共用 `escort_scrap` | ✅ **做了**（两个方向各一句） |
| 2 | 石佛崖与破庙共用 `temple_relic`（秘籍表 = 三套 build 的解锁前置） | ✅ **做了**（共用 + 秘籍出处两句） |
| 3 | 破庙有金刚尊者、而它自己挂着雷罩门 | 🟡 **卡在 owns，不是卡在门** —— 见下 |
| 4 | 雷部护法是全仓第一个对玩家打属性的敌人 | 🔴 **卡在 R2 那堵墙**（裁决未回）—— 见下 |
| 5 | 竹林道埋伏方先出手（敌方最快单位速度 = 玩家基础速度） | 🔴 **要复述 `BattleSim.ACT_ORDER_TIE_RULE`，在禁入名单上**（S1 已逐条核过） |
| 6 | 黑风寨山脚是死路支线，99.75% 打到 0 血 | ⬜ **判掉**（见 §1.1：死路 = 「可去之处」自己在说；99.75% 是实测难度，禁止且不可推导；100% 匪患已在披露） |

### 5.1 候选 3 与候选 4 是**两条不同的链**，卡在**两个不同的东西**上

这是本棒最要紧的一条交代，因为把它们并称「够不着」正是本仓反复付账的那种量纲错。

- **候选 3「他**怕**什么」**：`BOSS_ENC → SkeletonWorldEncounter → EncounterSetup → boss 单位的 `statuses` → `StatusDef.resists``。
  **`EncounterSetup` 与 `StatusDef` 都在 `check_lab_boundary` 的 skeleton→combat 白名单里**，
  而 R2 已经把最后一段做好了（`SkeletonGameState.load_status_resists`，`world_context` 已经在注入它）。
  **缺的只是 `SkeletonMain.world_context` 的一个键** —— 照 `exposure` 的形状再来一份。
  **`main.gd` 不在本棒 owns，故报告而不做。**
  ⚠️ **它不需要动 `tools/`、不触第八轮判据 ④、也不等任何裁决。** 我认为它是眼下最便宜、
  也最接近 charter 那句话的一棒（已写进两份 STATUS 的「下次建议」第一条）。
- **候选 4「他**打**什么」**：`loadout_id → LoadoutDef → slots[].skill_id → SkillDef.element`。
  **`LoadoutDef` 不在白名单上**，放开它要改 `tools/check_lab_boundary.py` 的 `WHITELIST`，
  而第八轮判据 ④ 明令 `tools/**` 一个字节不许动，**裁决未回**（阶段报告 §三末尾那条冲突）。
  **本棒没有自行绕过，也没有假装它是同一件事。**

### 5.2 顺带排除掉的一条：`nearby_factions` / `owner_faction` 不能担任何机制事实

看起来它们能把黑风寨山脚（`owner_faction: faction.black_wind`）与竹林道/破庙（`nearby_factions` 含它）连起来。
**不行**：全仓 `grep` 逐条核过，这两个字段的消费者**只有 `WorldTileState` 的 loader 与它自己的测试**
—— 没有任何玩法读它。`check_content` 的输出也是同一条事实的另一面：
`faction×7（tile.nearby_factions[]、tile.owner_faction）` **因类别无内容而 SKIP**。
**把它印出来就是纯氛围**，判据第一条当场判掉。

---

## 六、变异钉：8 处变异，捕获 8 处（另有 1 处实测不红且不该红）

改一处 → 只跑 `test_world_screen.gd`（`-gselect`）→ 复原。备份在系统临时目录，收尾已逐份还原并复跑全量绿。
**基线 63/63 passing。**

| # | 变异 | 红了几条 | **红字原文（截断到第一句）** |
|---|---|---:|---|
| **M1** | 清空 `abandoned_escort.json` 的 `loot_tables`（**改数据不改文案 ①**） | 4 | 「第二条腿断了：'tile.qinghe.mass_grave' 打赢掉的是 ["loot.qinghe.escort_scrap"]，而 'tile.qinghe.abandoned_escort' 的 `loot_tables` 是 [] —— 两格不再共用同一张表，**屏上那句「掉的是废弃镖局搜出来的那一批」现在是假的**」 |
| **M2** | 把 `mass_grave.json` 的 `encounter_tables` 换成 `enc.qinghe.bamboo_ambush`（**改数据不改文案 ②**） | 4 | 「站在 tile.qinghe.mass_grave：……期望 '此地：打赢这里的人，掉的是**废弃镖局**搜出来的那一批'，屏上 '……掉的是**竹林道**搜出来的那一批'」＋「站在 tile.qinghe.mass_grave，「此地」那一行点了「竹林道」的名，而它**不在**此刻的「可去之处」里」 |
| **M3** | 把 `echo_spoils_from` 模板改成「掉的是%s**打赢掉**的那一批」（**改文案不改数据**） | 2 | 「期望 '……掉的是废弃镖局**搜出来**的那一批'，屏上 '……掉的是废弃镖局**打赢掉**的那一批'。这一行一旦不是推出来的，屏就在讲一个与内容脱钩的故事」 |
| **M4** | `BUILD_MANUAL_LOOT_TABLE` 改指 `escort_scrap`（秘籍那句与真身解耦） | 3 | 「**屏上那句话现在是假的**：它说「要参悟的秘籍就出在此地」，而 'npc.qinghe.chen_yu.oneshot' 要的 'skill.fist.leiyin_quan' 在 'loot.qinghe.escort_scrap' 那张表里没有任何一本秘籍教它（表里教得了的：[]）」 |
| **M5** | `mass_grave.json` 的 `coords` `[6,7] → [9,9]`（点名的那一格不再走得到） | 2 | 「站在 tile.qinghe.abandoned_escort，「此地」那一行点了「乱葬岗」的名，而它**不在**此刻的「可去之处」里 —— 那句话仍然是真的，但玩家读完够不着它，**这条关系就退化成一条冷知识了**」 |
| **M6** | 去掉 `other.id == cur.id` 那道跳过（印出零信息的真话） | 3 | 「站在 tile.qinghe.ruined_temple：……屏上 '此地：打赢这里的人，掉的是**破庙**搜出来的那一批 · 这里搜出来的，石佛崖打赢也掉 · …'」＋「最长的「此地」行……宽 **672px**，撑破了 628px 可用宽」 |
| **M7b** | 把 `visible = not parts.is_empty()` 改成恒 `true`（隐藏节点那条性质解耦） | 3 | 「清河镇无话可说 → 隐藏的 `%HereEchoLabel` 不得参与 VBox 的最小尺寸计算，新游戏内容最小高须仍是 488px，**得到 504**」（并连带打红 X6 那条 `%Rally` 的同源前提） |
| **M8** | `BOX_CHILDREN` 回退到 23（结构 drift 门） | 4 | 「`%Box` 的直接子节点数须为 23……得到 [… "HereLabel", "HereEchoLabel", "ExposureLabel" …]」 |

**分母 8 / 捕获 8。**

> ⚠️ **另有一处我先当成变异、实测不红、而它不该红，照实记**（M7）：
> 把 `.tscn` 里 `HereEchoLabel` 的 `visible = false` 删掉 → **63/63 全绿**。
> **这不是漏洞，是「两个分支都写」那条纪律的直接后果**：`_refresh_here_echo` 在 `_ready` 里
> 无条件地按内容重设可见性，`.tscn` 的默认值在第一帧之后不再有任何影响。
> 真正的解耦是 M7b（去掉那次赋值），它红。
> **我把这一格留在报告里，是因为「一处改动不红」有两种完全不同的原因，而只有一种是坏消息。**

---

## 七、门与测试

### 7.1 九道门（收尾实测）

| 命令 | exit |
|---|---|
| `python tools/check_gd.py` | **0**（125 文件 0 失败） |
| `python tools/check_rng.py` | **0**（123 文件 0 违规） |
| `python tools/check_lab_boundary.py` | **0**（63 文件 0 违规） |
| `python tools/check_content.py` | **0**（222 文件 0 违规，44 处 SKIP 与基线同构成） |
| `python tools/check_project.py` | **0**（未动 `project.godot`） |
| `python tools/check_docs.py` | 见 §7.3 ⚠️（**本报告落盘造成，都在 `README.md`，不在本棒 owns**） |
| `python tools/check_status_freshness.py` | **0**（6 个 lab 全部 ≤ 阈值 2） |
| `godot --headless --path godot --import --quit` | **0** |
| GUT 全量 | **2239 / 2239 passing / 0 failing / 61 scripts / 22999 asserts** |

**GUT 2233 → 2239 全部是本棒的 +6**（全在既有的 `test_world_screen.gd` 里），**测试文件数仍是 61**。

### 7.2 六条门（全在本棒 owns 的一份测试文件里，零新建文件、零新门）

| 测试 | 钉什么 |
|---|---|
| `test_q3_each_tile_says_exactly_what_its_own_content_says` | **出口判据·差值形式**：**七格一格不落**逐字对 golden（三格 = 空串 + 节点不可见）。M1/M2/M3/M4/M6/M7b 都从这里红 |
| `test_q3_a_named_tile_is_always_one_the_player_can_walk_to_right_now` | 点到名的那一格必须在**当屏的「可去之处」**里（实测 4 处点名全中）。M5 的钉 |
| `test_q3_the_manual_line_names_a_table_that_really_teaches_those_builds` | **拿真 JSON 验那行写死的常量**：`BUILD_UNLOCK_SKILL` 每个非空 `skill.*` 都要有秘籍真的在那张表里。M4 的钉 |
| `test_q3_the_shared_faucet_claim_has_both_legs_in_real_content` | 共用掉表那两句的**两条腿分开验**（`BATTLE_SPOILS` 一条、tile JSON 原文一条），红字说得出**哪条断了** |
| `test_q3_the_here_echo_line_fits_on_one_line_everywhere` | 七格穷举行宽 + 单行。M6 的第二个钉（672px） |
| `test_q3_saying_nothing_costs_nothing` | 隐藏节点零布局成本（488px）+ 有话说那一格真的长出了一行（504px）。M7b 的钉 |

另有一处既有常量随之更新（同在 owns 内）：`BOX_CHILDREN` **23 → 24**（M8 验证它有牙）。
**没有改动任何一条既有断言的语义。**

### 7.3 `check_docs` 的红（自己造成的，明写交派棒人）

写本报告**之前**实测 **exit 0 / 0 处不一致**（聚合报告 **58** 份）。
本报告落盘使 `reports/*.md` **58 → 59**，故 `check_docs` 会在 `README.md` 那两行（中文表 + 英文表）报不一致。

**`README.md` 不在本棒 owns，棒书明说「门驱动数字不要自己同步」。两行 58 → 59，交派棒人。**
（这是同一处**第八次**因新报告落盘而红 —— P-1 记第五、Q-1 第六、Q-2 第七，本棒第八，逐份查过；
README 那一行自己带着注释声明它是**故意留成会腐烂的**，且那条注释点名说「已有四棒建议换写法，答复就是这句」。）

### 7.4 `tools/**` 零改动（第八轮判据 ④ 的机械复核）

`git status --porcelain -- tools` 与 `git diff --name-status d52d719 -- tools` **均为空**。
**零新门 · 零新跨 fixture 台账/registry · 零新测试文件 · 零新 ID/tag（`docs/ids_and_tags.md` 未动）。**
**内容文件零改动**：`godot/labs/world_tile_lab/data/**` 与 `godot/labs/combat_lab/data/encounters/**` 收尾 `git diff` 为空。

---

## 八、复现

```powershell
# 只跑本棒那一份
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_screen.gd -gexit
# 缺字门读数（含 517 / 176 那两个数）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_font_coverage.gd -glog=3 -gexit
# 验收
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
```

**屏上那四行长什么样**（照 `-gselect` 的 `gut.p` 原样抄，非手写）：

```
[Q3] 差值门：7 格全跑 · 4 格有话说 · 3 格无话可说
[Q3] 相邻性门：共 4 处点名，全部落在当屏的「可去之处」里
[Q3] 秘籍门：'loot.qinghe.temple_relic' 的 9 件物品教得了 ["skill.palm.fugu_zhang",
     "skill.palm.hantan_zhang", "skill.fist.leiyin_quan", "skill.palm.xihun_zhang"]；
     挂了门限的 build ["npc.qinghe.chen_yu.breakout_focus", "npc.qinghe.chen_yu.control",
     "npc.qinghe.chen_yu.oneshot"]
[layout] 最长「此地」行 = '此地：打赢这里的人，掉的是破庙搜出来的那一批 · 3 套武学要参悟的秘籍，就出在此地'，
     宽 480px（可视宽 640 - 左右 margin 12 = 628px，余 148px）· 最高 12px
[layout] 有话说的那一格（乱葬岗）内容最小高 = 504px（无话可说 488px，多 16px）
```

---

## 九、我不同意派棒人的几条

### 9.1 **「让这七格互相解释」今天只做得到四格，而那不是我偷懒 —— 硬做剩下三格就是写氛围**

派棒书的题目是「让这**七**格互相解释」。**我交的是四格。**

理由是 §2.2 那张全量表：清河镇 / 竹林道 / 黑风寨山脚的掉表**都只有一个水龙头**，
它们与别的格子之间**今天不存在任何机制关系**。要给它们写一句「互相解释」的话，
只能写「竹林道靠近黑风寨的地盘」那种 —— 而 §5.2 已经证明 `nearby_factions` **零消费者**，
那句话删掉玩家一件用得上的事都不会少。**判据第一条当场判掉它。**

**这一条我认为比多写三句更有价值**：它把「七格互相解释不了」这个观察**量化**成了
「今天全仓只有两对共用掉表 + 一条秘籍解锁链」。要多两对关系，得先有第二对共用掉表 ——
**那是内容的活，不是屏的活**（world_tile_lab STATUS「下次建议」第一条那张新掉表正是这件事）。

### 9.2 **「破庙有个金刚尊者」这个问题我只答了一半，而剩下那一半是最便宜的一棒**

屏现在说得出「破庙这一批里出秘籍，而那三套武学要参悟的就是它们」，
也说得出「强敌就在此地」（`%BossLabel`，既有）。**但它没说「那几本秘籍教的正是打得过他的路数」**
—— 因为 98.5% 那个数不在任何一份运行时数据里，印它就是把一个实测结论写死成会腐烂的文案。

**能印的那半句是「他怕雷」**，而它卡在 `main.gd` 一个 `world_context` 键上（§5.1）。
**我认为这比再写三句氛围值钱得多**，已写进两份 STATUS 的「下次建议」第一条。

### 9.3 **派棒书说「若量下来没地方，加行就不是选项」—— 我量下来是「接不动，但加得起」**

棒书给的两个选项是「接进既有行」与「加行」，并暗示后者应当被审慎对待。
**我的实测把这两个选项的排序反过来了**：接进既有行会**撑破 628px**（§3.2 那张表），
而加一个**常态隐藏**的节点对无话可说的三格是**零布局成本**（488/496/y=68 逐值不变，实测钉着）。

**也就是说「塞进既有那一行」这条既定路在这一格是更贵的那条**，而这件事只有量过才知道。
（本仓从 D-2 到 Y-4 一直在走那条路并且一直是对的 —— 但那几次挂的都是 10~20px 的短读数，
这一次挂的是 480px 的整句。**同一条纪律在不同量级上给出相反的答案，这本身值得记一笔。**）

### 9.4 **我自己这一棒最该被质疑的四处**

- **`BUILD_MANUAL_LOOT_TABLE` 是一行写死的内容端点。** 门验的是它与真 JSON 的关系（§2.4），
  但**屏在运行时验不了它** —— 若有人只改 `temple_relic.json` 而不跑测试，屏会印一句假话直到 CI 红。
  **能推导的做法要 `main.gd`，不在 owns。这是一个真实的表达力缺口，不是我把它说成了设计。**
- **「三格无话可说」是今天内容的事实，不是一条会自己维持的性质。** 我用
  `assert_eq(spoke, 4)` 把这个数钉住了（内容一变就红、来改 golden），
  **但我没有也不该阻止内容长出第三对关系** —— 那时该做的是改 golden，不是改门。红字里写了这句。
- **本棒一次玩家侧的实测都没有。** 屏上这四句话「有没有用」是一个**设计判断**，
  我给出的全部证据是「删掉它玩家会少知道 X」，而 X 是我自己认定的。
  **阶段报告那句「从来没有真人试过」在本棒上原样成立。**
- **相邻性那道门钉的是今天的坐标，而它的红不代表「屏在骗人」。** 我把红字写成
  「那句话仍然是真的，但玩家读完够不着它」正是为了不让下一棒把它误读成正确性回归 ——
  **但一道「红了不代表坏了」的门天然更容易被训练成「红了就改数字」。** 照实记。

---

## 十、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| **「全部/无一」的断言先跑全量点数** | §2.2 那张七格表是 `BATTLE_SPOILS` 全 10 条 × 7 格全读，不是抽查；「四处点名全部落在当屏邻居里」是门里遍历 7 格 × 7 个 display_name 数出来的（`mentions == 4`）；`nearby_factions` 零消费者是全仓 `grep` + `check_content` 的 SKIP 行两条独立证据 |
| **引用别人报告的数字前先查它是不是陈旧事实** | §3.3 明写**没有**引用 R2 报的 590，用的是 S1 穷举 4800 组合得到的 **602**（派棒书点名的那个教训）；488/496/y=68 三个数是本棒复跑的读数，不是抄 STATUS |
| 一条比对断言的强度 = **较弱那一侧**离真身有多远 | §2.4 与 §四末尾各写了一遍：golden 是写死的整句（不是用同一份模板拼），`BUILD_MANUAL_LOOT_TABLE` 的对面是真 JSON（不是我抄的第二张表） |
| **量纲错自查** | §5.1 整节：候选 3（他**怕**什么）与候选 4（他**打**什么）是两条不同的链、卡在两个不同的东西上，**不并称「够不着」** |
| **「一处不红」要分清两种原因** | §六末尾 M7：`.tscn` 默认可见性改了不红，是「两个分支都写」的直接后果，不是门有洞；真正的解耦 M7b 红 |
| 自己造成的红不许推给别人 | §7.3：`check_docs` 会因本报告落盘而红（58 → 59），**我占 +1**，明写交派棒人 |
| 分布性陈述必须报样本数 | 本报告**没有任何分布性陈述**（全是确定性读数：逐格文案、像素宽度、门的 exit）。**引用到的两个实测比率（98.5% / 99.75%）都被判掉、一个字都没印上屏** |
| 改 UI 的收尾动作是量一次真实布局 | §3.3 那张表，九个读数全部本棒实测；另有两道门（行宽 + 隐藏成本）把它们钉在测试输出里 |
