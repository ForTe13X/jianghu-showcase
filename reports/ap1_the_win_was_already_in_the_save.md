# AP1 · 那场胜利一直在存档里，只是没人把它印出来

> **做了。`final_hash` 一位没变**（两条 policy × 两个窗口 × 29 格 = **58/58 逐位相同**，
> 判据是「重跑 AJ2 留在 `reports/raw/aj2/` 的那条配方，结果相同」，见 §四）。
>
> **一句话**：阶段报告 §〇 第 3 条那句「破庙那个 boss 打赢之后什么都不会发生」，
> **实测把它砍成了两半，两半的答案相反** —— **状态那一半六棒前就成立了**
> （`record.defeated["npc.qinghe.boss_jingang"]` 从 D-2 起就在落账，还有一条真战斗的门钉着它，
> 连 `--loopsim` 都读了它 60 多棒）；**不成立的是「屏上看得见」那一半**：
> AP1 之前，**打赢之前与打赢之后的世界屏逐字相同**。
> 本棒接上的就是那条线：**零新节点 · 零新 `world_context` 顶层键 · 零新状态 · 零内容改动**。
>
> 基线 HEAD `c99d298`（AN1）。并行棒 **AQ1** 同期在 `test_shot_runner.gd` / `reports/demo/pursuit.gif` 里，
> 下面每一处差额都逐条归因。

---

## 一、A 段：我核过的路（**每一条都带 `文件:行号`**）

### A-1 今天打赢 boss 之后，状态里到底发生了什么

玩家路径：世界屏「挑战」按钮 → `world_screen.gd:1350 _on_boss_fight_pressed` → `boss_requested`
→ `main.gd:1802 _on_boss_requested` → `main.gd:1807 _enter_world_battle(BOSS_ENC)`。
那一条 `_enter_world_battle` 里**按顺序**发生的事：

| # | 行号 | 做了什么 | 对 boss 这一场的结果 |
|---|---|---|---|
| ① | `main.gd:1842` | 力竭闸（`can_act`） | 0 血不得迎战 |
| ② | `main.gd:1851` | `world_battle_setup` 装配（stats + build + 装备投影） | 正常 |
| ③ | `main.gd:1859` | **唯一一次** `BattleSim.resolve`（收在 `battle_context` 里） | 正常 |
| ④ | `main.gd:1865` | `_take_spoils(enc_id, result)` | **一件都不掉** —— `BATTLE_SPOILS`（`game_state.gd:431-442`）里**没有** `BOSS_ENC` 这个键，`battle_spoils`（`:1987`）返空串 |
| ⑤ | `main.gd:1868` | 追捕回写（`is_pursuit_enc`） | **不走** —— boss 不是追捕遭遇 |
| ⑥ | `main.gd:1883` | `advance_after_battle(_state, report.outcome)` | **见下** |
| ⑦ | `main.gd:1885` | `_persist()` | 落盘 |

⑥ 展开（`game_state.gd:801-1007`，全部经 `Reducer.apply` 一批原子）：

| delta | 行号 | 打赢 boss 时的值 |
|---|---|---|
| `battles_fought` `+1` | `:803-805` | +1 |
| `next_seed` `+1` | `:806-808` | +1 |
| `player.stats.hp` `set` | `:905-908` | 终局 hp（夹 `[0, hp_max]`） |
| `player.hp_max` `set`（谷底折损） | `:966-969` | **不发生**（赢了 `hp_v > 0`，`:959` 那道 `if` 不进） |
| `record.wins` `+1` | `:974-976` | **+1** |
| `record.loss_streak` `set 0` | `:981-984` | 归零 |
| **`record.defeated["npc.qinghe.boss_jingang"]` `set` 旧值+1** | **`:1003-1006`** | **+1 ← 这就是「你赢过这个 boss」在状态里的那一位** |

> **`defeated` 那一位是怎么来的**：`_defeated_counts`（`:1021-1042`）读
> `outcome.casualties.enemy`（**死亡的权威**，`battle_sim.gd:1063-1066` 收终局 hp≤0 的敌方 uid），
> 经 `outcome.units` 把 uid 翻成 `character_id`。而 boss 那一场敌方只有一个单位
> （`combat_lab/data/encounters/pareto_boss_control.json`，`character.id = npc.qinghe.boss_jingang`），
> 且 `RESULT_WIN ⟺ enemies_alive == 0`（`battle_sim.gd:963`）
> ⇒ **赢一场 boss ⟺ `defeated[boss] += 1`**，不是近似关系。

**已经有一条门拿真战斗钉着它**：`test_skeleton_main.gd:2852
test_beating_the_boss_is_recorded_in_state` —— 按「挑战」按钮、断言 `times_defeated(...) == 1`。

**而 `objective` 那条路 U3 已经判死，我复核属实**：`pareto_boss_control.json` 的
`"objective": "defeat"` 只出现在报告构造里，`advance_after_battle` 一个 `objective_result` 都不读
（`game_state.gd:872` 白纸黑字把它列在「刻意不守/不读」那一列）。

> 🔴 **棒书里那句「`BOSS_ENC` 在 state 里连一个记账位都没有（`game_state.gd:389`）」是错的，
> 而它错在一个具体的地方**：`:389` 是 `const BOSS_ENC`，它下面那段（`:404`）说的是
> **「`BATTLE_SPOILS` 里刻意不挂 boss」** —— 那是**掉表**那一位，不是**战绩**那一位。
> 两者在同一个文件里隔着 **600 行**，语义正交（一个是「打赢掉什么东西」，一个是「你打赢过谁」）。
> **这一处不是转述丢了作用域，是把两个不同的账本读成了同一个。**

### A-2 有没有既有的记账位可以直接用

**有，而且它已经在写了，还已经有三个消费者。**

| 消费者 | 行号 | 读的是什么 |
|---|---|---|
| `SkeletonMain._tile_tally`（世界屏邻接按钮第四格） | `main.gd:423` | `times_defeated`，但**刻意不含 boss**（`main.gd:381-384`：boss 不在任何 `tile.encounter_tables` 里，那一格说的是「赶路会撞上什么」） |
| `--loopsim` 的 `boss_defeated` 统计 | `sim/loop_sim_runner.gd:996` | **`times_defeated(state, "npc.qinghe.boss_jingang")`** —— 逐字就是这一位 |
| 同上，`defeated_count` | `sim/loop_sim_runner.gd:2797` | 同上 |

> ⭐ **这是 AN1 那条「是接上而不是发明」的第二个实例，而这次比 AN1 那次更难看**：
> **量具（`--loopsim`）读这一位读了几十棒，屏一次都没读过。**
> 于是「打赢 boss 什么都不会发生」这句话在**报告里**从来不成立、在**屏上**一直成立 ——
> 而写阶段报告的人读的是屏。

### A-3 加一个记账位会连带弄坏什么（**逐条，含硬门槛判定**）

| 要动的东西 | 连带弄坏什么 | 在不在 AP1 owns |
|---|---|---|
| `SkeletonGameState.STATE_KEYS` / `RECORD_KEYS` | 两道 drift 门（`test_record_keys_match_new_record_shape` 等）立刻红 | 在 |
| `is_valid` + `new_game`/`new_record` | 老档全部判非法 | 在 |
| `SCHEMA_VERSION` bump | 要写一步状态层迁移器 + 补一份旧版 fixture | 在 |
| **`core/save_manager.gd` + `save_envelope.schema.json` + `core_lab/CONTRACT.md`** | drift 门 `test_schema_matches_code` / `test_contract_documents_current_save_version` | **不在**（D-2 那次 owns 事故的同一个集合） |
| **`StateHash.of(state)`** | 它 canonical 化**整个 state dict**（`core/state_hash.gd:24` + `:33-36` 的 dict 产生式）⇒ **多一个键 = 每一格 `final_hash` 全变** | — |
| 一切 `reports/raw/**` 的 `--loopsim` 留档 | 逐格 `final_hash` 全部失去可比性 | — |

🔴 **硬门槛判定**：**加记账位会让 `final_hash` 全变 ⇒ 按棒书必须做成默认关的开关、或根本不进 state。**
**本棒选的是「根本不进 state」，而且不是妥协 —— 是 A-2 的直接后果：那一位本来就在，不必再加一个。**
（`world_context` 是纯查询：不进 state、不产 WorldDelta、`shot_runner` 也一个字节不用改。）

### A 段末尾那个分叉点：**没有触发**

棒书写的是「若最小那一步也需要一次真正的设计决定，停手回报选项表」。
A 的读数说的是相反的事：**状态那一半已经做完了**，剩下的只有「读一个已有的数、印在一行既有文案后面」——
它与 `_tile_tally`（P2）走**同一条链、同一张表、同一个量词**，一条口径都不用新发明。
**故 B 段可做，且比棒书预设的还小。**

---

## 二、B 段：改了什么（**四个文件，产品代码净 +5 行可执行**）

| 文件 | 改了什么 |
|---|---|
| `godot/labs/skeleton_lab/main.gd` | `_boss_offer` 多产一个键 **`knockdowns`** = `enemy_roster(BOSS_ENC)` 逐个 `times_defeated` 求和（**3 行**，与 `_tile_tally` 同源） |
| `godot/labs/skeleton_lab/battle_log.gd` | const 表新增 **`UI["boss_cleared"] = " · 曾放倒 %d 人次"`**（中文只进 const 表，缺字门扫得到） |
| `godot/labs/skeleton_lab/screens/world_screen.gd` | `_refresh_boss` 在 `%BossLabel` 文本末尾接那一格（**3 行**，`> 0` 才接；屏一次算术都不做） |
| `godot/labs/skeleton_lab/CONTRACT.md` | 硬约束⑤：`boss` 子 dict 的形状 + 一整条 AP1 条目（由来 / 零状态 / 量法 / 三条 ⚠️ / 门清单） |

**屏上的结果**（实测输出，不是描述）：

```
打赢前   强敌：破庙·金刚尊者 · 就在此地
打赢后   强敌：破庙·金刚尊者 · 就在此地 · 曾放倒 1 人次
```

### 三条「刻意不做」，每一条都是判据不是口味

1. **`0` 不印。** `record` 里**没有**「你挑战过 boss 几次」这一位（败绩只有 `losses`/`loss_streak`
   两个**整局**计数，`main.gd:374-376` 与 `STATUS.md:2286` 都记着这个缺口）⇒ **0 分不出
   「还没去过」与「去了打不过」**，而这两种零要玩家做的事完全相反。
   P2 那一格靠 `battles_fought` 把两种零撬成 `tally_untested`/`tally_no_win` 两句话；
   **本区撬不开，故它闭嘴，不编第三句。**
2. **不挂 `here` 闸。** 紧挨着的 `%BossExposureLabel` 挂闸，理由是它说的是**破庙那一格的内容**；
   本格说的是**你自己干过什么**，那件事在清河镇也不是秘密。**主语不同，披露口径就不同。**
3. **一个字都不说「通关 / 结局 / 达成」。** 那是一次尚未做出的设计决定（阶段报告原话：
   「这不是漏做，是还没设计」）。**本棒没有引入任何终止语义。**

### 「接在既有那一行」这个决定是**重量过的**，不是照抄 Q-4 的结论

Q-4（`test_world_screen.gd:4249`）判「不能接在 `%BossLabel` 末尾」，理由是**它那一整句**接上要 **606px**、
真余量只剩 14px（全屏最薄）。**那是那一句的读数，不是这一行的。**
本棒重量了一次（门 `test_the_boss_line_with_the_record_is_measured` 印在 GUT 输出里）：

| 读数 | 值 |
|---|---|
| `%BossLabel` 不带战绩 | **192px** |
| 带**四位数**战绩（构造上界，屏上到不了） | **312px** |
| 实测可用宽（`_usable_width`，AK1/AM1 的 620 而不是 628） | **620px** |
| 余量 | **308px** |

⇒ 与 Q-4 那一句差了一个数量级，**结论相反是应该的**（AM1 立的「先量再决定」；X1 立的
「复用先例要连它的判据一起复用，不是连它的结论」）。

---

## 三、变异钉：双分母 + 逐条红字

**隔离分母**（`-gselect`）：`test_world_screen` **101 / 1447** · `test_skeleton_main` **132 / 684**，
两个文件基线全绿。**全量分母**：**2352 / 24574**（§五）。
⚠️ 并行棒 AQ1 同期在改 `test_shot_runner.gd`，**故下面每一颗钉都跑的是隔离分母**（X2 那条）。

| 钉 | 变异 | 实测 | 判 |
|---|---|---|---|
| **M1** | `_refresh_boss` 里那 3 行整段删掉 | `test_world_screen` **97/101（4 红）** + `test_skeleton_main` **131/132（1 红）** = **本棒 5 条门全红**，零 `Unexpected Errors` | ✅ 红得对且干净 |
| **M2** | 分子换成 `record.wins` | **97/101（4 红）** | ✅ 但**四条一起红** ⇒ 它**不能**用来论证第三向的必要性 |
| **M2b** | 分子求和求到了**整张** `record.defeated`（忘了限定在 boss 的名册上） | **100/101 —— 只红 `..._says_nothing_until_you_have_actually_put_him_down` 一条，且只红第三向**，红字「曾放倒 **112** 人次」 | ✅ **这才是第三向唯一抓得住的那个变异** |
| **M3** | 顺手把 `%BossExposureLabel` 那道 `here` 闸抄过来 | **98/101（3 红）**，其中 `..._shows_wherever_you_stand` 点名 | ✅ |
| **M4（反空转钉，AB1）** | 让测试侧 fixture `_with_record` **静默写不进** `defeated` ⇒ 期望侧与实际侧**按构造**同为空串 ⇒ ② 的主断言恒真 | **93/101（8 红）**，② 以**两条前提**红：`[0] expected to be > than [0]`（「必须出现过非空的那一档」）+ `[0] expected to be > than [1]`（「必须出现过 >1 的人次」） | ✅ **等价类门没有静默变绿** |
| **M5** | 往 `UI["boss_cleared"]` 塞 25 个汉字 | **101/101 全绿** | 🔴 **见下** |
| **M5b** | 塞 33 个汉字（真的撑破） | **100/101（1 红）** | ✅ **但第一版红得不干净，见下** |
| **M6** | 把「0 不印」拆掉（`> 0` → `>= 0`） | **99/101（2 红）** | ✅ 那个决定被钉住了 |

### 🔴 M5 全绿 → 查覆盖面，查出来的是**我的估算错了**，不是门瞎了

X1 那条「钉第一次全绿 → 先怀疑分母/覆盖面」在这里的答案是**第三种**：门没问题，
**是我把 25 个汉字当成够了** —— 实测那一版整行 **600px < 620px**，根本没撑破。
加到 33 个汉字（M5b）就红了。**这一条值得记：变异钉本身也会「量得不够」，
而它的表现与「门瞎了」逐字相同（都是一行 `101/101 passed`）。**

### 🔴 M5b 第一版「红得对但不干净」，而它逼出了一处真修改

第一版 M5b 的红字是：

```
[696.0] expected to be < than [696.0] … 「**实测可用 696px，余 0px**」
```

**分母跟着分子一起长大了。** 溢出的 Label **不换行也不自截**（AK1 实测过这条几何），
它把 `%Box`/`%Scroll` **一起顶宽** ⇒ 同屏取分母时，读数恒为「刚好装满」。
它靠 `_usable_width` 的绝对锚 ①（`%Scroll` 必须正好 628）才没有静默变绿 ——
**红得对，但那个「可用 696px」是假话**，下一个人读到它会以为预算变宽了。

> **这是 Q2 那条「比对断言两侧都是复制品」换了个方向**：那次是两侧**一起落后**，
> 这次是两侧**一起长大**。

**修法（已落地）**：**分子量满载那一屏，分母量空载那一屏**（两屏同一份 `.tscn`、同一个 theme，
空载那一屏没有任何东西能顶宽它）。改完重跑 M5b，红字是 `696 < 620` —— **1 条断言，数字是真的。**

### 我第一版写错、被钉当场纠回来的一处

①（三向那条）的红字与文档，我第一版写的是
「这一向红了就说明分子接的是 `battles_fought` 或 `record.wins`（**前两向对那两种错接线全绿**）」——
**M2 实测那两种错接线四条门一起红**，那半句是假的。已改成 M2b 实测出来的那一个
（整张 `record.defeated` 求和），并把「M2 拦得住、故不能拿它论证」一起写进注释。
（AL1 那条「记号留下了，句子走了」的同族：**一句没被跑过的因果，读起来和被跑过的一模一样。**）

---

## 四、`final_hash`：**58/58 逐位相同**（判据 = 重跑产出它的那条命令）

按棒书那条硬验收（AN1 立的：「一切『某某没变』的说法都要写成『重跑那条产出它的命令，结果相同』」），
拿 **AJ2 留在 `reports/raw/aj2/` 的两条配方**原样重跑（AJ2 `c6a3f89` 是最后一次动
`sim/loop_sim_runner.gd` 的提交；其后的 AK1/AM1/AN1 只动测试/注释/`shot_runner`）：

| 配方 | 命令 | 逐格 `final_hash` |
|---|---|---|
| `c00_winA_boss_naive` | `--loopsim --seeds 1..2001:71 --days 60 --policy boss_naive` | **29/29 逐位相同** |
| `c00_winB_boss_swapper` | `--loopsim --seeds 3001..5001:71 --days 60 --policy boss_swapper` | **29/29 逐位相同** |

⚠️ **而我要把这个证据自己的强度说清楚（否则它比它实际的分量看起来重）**：
`loop_sim_runner` **根本不调 `SkeletonMain.world_context`** —— 它有自己的 `read_ctx`
（`loop_sim_runner.gd:972`，`:1324` 那段注释明写「为什么不走公共的 `world_context`」）。
⇒ **这 58 格证明的是「没有回归」，不是「结构上不可能变」。**
**真正的理由是结构性的**：`world_context` 是纯查询、不产 WorldDelta、不进 state，
而 `StateHash` 只哈希 state。这一条另有一道门正着钉（e2e 里那两条键集断言，见 §五）。

---

## 五、门与 GUT 原始输出

### 七道 Python 门 + `--import`

```
check_gd                 exit=0   检查 125 个文件,0 个失败
check_rng                exit=0   扫描 123 个文件,0 处违规
check_lab_boundary       exit=0   扫描 63 个文件,0 处违规
check_content            exit=0   扫描 232 个内容文件,0 处违规
check_project            exit=0   校验 10 项,0 项不符
check_status_freshness   exit=0   6 个 lab，阈值 2，0 个超标
check_docs               exit=1   ← 见下
godot --headless --path godot --import --quit   exit=0
```

### 🔴 `check_docs` 红在**一族**：`[test_total]`（**棒书预告过，且我没改 README**）

```
FAIL  [test_total] README.md:297 : 文档写 2343，实测 2352
FAIL  [test_total] README.md:1089: 文档写 2343，实测 2352
check_docs: 扫描 6 份文档,2 处数字不一致,0 处门集合不全
```

**逐条归因（+9）**：

| 归属 | 新增测试函数 | 依据 |
|---|---|---|
| **AP1（我）** | **5** | `git diff -- test_world_screen.gd test_skeleton_main.gd \| grep -c "^+func test_"` = **5** |
| **AQ1（并行棒）** | **4** | `git diff -- test_shot_runner.gd \| grep -c "^+func test_"` = **4** |

**断言 +58（24516 → 24574）**：我 **37**（静态 27 个 `assert_` 调用，②那条 4×2 的循环 +7、
`_usable_width` 一次 +2），AQ1 **21**。

> ⚠️ **另一族现在还没红，但本留档落盘之后会红**（照 AG2 那条：预告某道门会红，要连**红在哪一行、
> 因为什么**一起写）：`README.md:299` 写「聚合报告 **94** 份」，而本文件落盘后实测是 **95**。
> 那一行是**故意留成会腐烂的形状**的（它自己的 HTML 注释写着：`tools/tests/test_check_docs.py`
> 的 D-20 回归钉要靠它证明这道门看得见 README 这张表）。
> **README 不在 AP1 owns，我一个字没改**，两族都交给 orchestrator 一次性改准。

### GUT（全量，最后一次）

```
Scripts              61
Tests              2352
Passing Tests      2352
Asserts           24574
Time              251.097s
---- All tests passed! ----
```

基线 **2343 / 61 / 24516** → **2352 / 61 / 24574**，差额 **+9 tests / +58 asserts**，逐条归因见上。
`git status --porcelain tools/` **为空**。

### 本棒新增的五条门

| 门 | 文件 | 抓什么 |
|---|---|---|
| `test_the_boss_line_says_nothing_until_you_have_actually_put_him_down` | `test_world_screen.gd` | 三向；第三向唯一抓得住 M2b |
| `test_the_boss_line_counts_the_same_way_the_tile_buttons_do` | 同上 | 差值形式（期望值走原始 JSON + 裸 dict）+ **两条反空转前提** |
| `test_the_boss_record_shows_wherever_you_stand` | 同上 | 不挂 `here` 闸；并**正对照**「`%BossExposureLabel` 仍然挂着」 |
| `test_the_boss_line_with_the_record_is_measured` | 同上 | 横向余量，分母走**空载那一屏**的 `_usable_width` |
| `test_the_world_screen_admits_it_after_you_beat_the_boss` | `test_skeleton_main.gd` | **端到端零 fixture**（真按按钮、真打赢、回世界屏）+ **两条键集断言钉「零新状态」** |

---

## 六、哪几张截图会变（**我不产图**，AQ1 持有 `shot_runner.gd` 与 `reports/shots/**`）

| 留档 | 判 | 依据 |
|---|---|---|
| **`reports/shots/x3_world_waste_23.png`** | 🔴 **会变** | 它的配方是 `--screen world --seed 6 --after-battle enc.qinghe.jingang_trial --owned item.consumable.huipo_dan`（`RECIPES.md:473`）。`RECIPES.md:184` 记着这条是**打赢**（描述里也写着「打完金刚尊者剩 113/120」）；而 `RESULT_WIN ⟺ enemies_alive == 0`（`battle_sim.gd:963`）+ `casualties.enemy` 收终局 hp≤0 的敌方 uid（`:1063-1066`）⇒ `defeated[boss] = 1` ⇒ `%BossLabel` 多一格。**`%BossLabel` 顶边 y=192、折叠线 y=332，它在画面里。** |
| 其余 **9 张** `--screen world` PNG | 🟢 不变 | 逐条核过配方：`blackwind_patrol` 两张是**打输**、`temple_scavenger` 三张打的是杂兵、其余四张不带 `--after-battle` ⇒ `defeated[boss]` 恒 0 ⇒ 那一格不出现 |
| `menu_*` / `w1_*` / `wt7b_battle_*` / `pursuit_breakout` | 🟢 不变 | 不是世界屏 |
| `reports/demo/world_decisions.gif` | 🟢 不变 | `DEMOS` 里那 7 步是 equip×2 / travel×3 / rally，**没有一步打 boss**（`RECIPES.md:94-` 那张逐帧表） |
| `reports/demo/battle.gif` · `pursuit.gif` | 🟢 不变 | 同上，不是世界屏 |

> ⚠️ **这一整张表是（未量）的** —— 标记写在句子里：**我没有重跑任何一条 `shot_runner` 配方**
> （它不在 AP1 owns，且截图需要真 framebuffer、不能 `--headless`）。
> 上面每一格都是**从配方 + 源码推出来的**，不是从像素读出来的。
> 唯一被我**量过**的是那条因果的最后一跳（「`defeated[boss] ≥ 1` ⇒ 那一行改口」），
> 它由 §五那五条门钉着。**布局不受影响**（横向 192→294px，纵向一 px 没长），故只有那一行的像素会变。

---

## 七、我最该被质疑的几处

1. **「曾放倒 N 人次」这个量词，对一个单人 boss 战读起来别扭。**
   我选它的理由是**数据源**不是措辞（`defeated` 记的是被放倒的敌方**单位**数，
   与 `tally_wins` 逐字同源，换量词就要换数据源）。
   但**今天真实内容只产生一个值**（boss 那一场敌方恒 1 个单位）
   ⇒ **「人次」与「次」在今天的任何屏上不可区分** —— 这正是 Y1 的 M4 那条
   「先问真实内容能产生几个不同的值」。**这条轴上我有零个真实样本，选择是我拍的。**
2. **`0` 不印这个决定，我给的理由是「撬不开两种零」，而它还有一个我没量的后果**：
   一个打输过五次的玩家，屏上**一个字都不会变** —— 他得不到任何「你来过、你输了」的确认。
   我认为那比「印一句会骗人的话」好，**但这是价值判断，不是读数**。
3. **我没有量「玩家会不会注意到这一格」。** 它接在一行已有 192px 文案的末尾、在折叠线以上（y=192），
   但**没有任何东西提示它是新的**（不闪、不换色、不置顶）。**（未量）**
4. **§四那 58 格的证据强度我自己降级了**（loop_sim 根本不走这条代码），
   但我**没有**去找一条真正会经过 `world_context` 的确定性 harness 来加固 ——
   `--loopsim` 是仓库里唯一一个产 `final_hash` 的世界侧 harness。**这个缺口留着。**
5. **M5 第一版全绿，我最初的反应是「门可能瞎了」** —— 查下来是我的字数估算差了 8 个汉字。
   **如果我当时没去查而是直接加字，这份报告里会有一句「M5 一次就红」，读起来完全正常。**

---

## 八、我丢掉过哪个更好看的读数、为什么丢

**丢掉的那个版本更「有结局感」，而它是假的。**
我第一版写下的候选文案是 **「· 已击败」**（不带数字，布尔式）。它更短、更像一句「你通关了」，
放进截图里也更好看。**丢掉它有两个判据，不是口味：**

1. **它是终止语义的第一块砖。** 棒书明令「不准顺手加通关/游戏结束」，而
   「已击败」读起来就是一个**完成态** —— 而 boss 那颗按钮今天**可以无限次再按**
   （`can_fight_boss` 不设次数/冷却，`_on_boss_requested` 不推进日、不掷 RNG）。
   **一句说「完成了」的话挂在一颗按不完的按钮上面，是屏在撒谎。**
2. **它把一个整数压成一位布尔，而那一位丢掉的正是 GG1 量出来的那件事**：
   58 局里 **108 次按键有 47 次发生在首胜之后** —— 玩家**真的**会反复打。
   带数字的版本对这件事有说法，布尔版没有。

**另一个被丢掉的更好看的东西**：我一度想把这一格也接进 `_tile_tally`（那样破庙那颗邻接按钮上的
「曾放倒 N 人次」会**变大**，看起来「boss 终于被计入世界」）。
丢掉的判据在 `main.gd:381-384` 里写着：那一格挂在**匪患披露**旁边，说的是「赶路会不会撞上」，
而 boss 撞不上。**把一个撞不上的人算进去，那两格就不再说同一件事。**

---

## 九、我不同意棒书哪几条（**带判据**）

1. 🔴 **「`BOSS_ENC` 在 state 里连一个记账位都没有（`game_state.gd:389`）」—— 不成立。**
   判据：`game_state.gd:1003-1006` 那条 delta；`test_skeleton_main.gd:2852` 那条真战斗门；
   `loop_sim_runner.gd:996` 那个已经读了几十棒的统计。`:389`/`:404` 说的是 **`BATTLE_SPOILS`（掉表）**，
   与战绩是两个账本。**这不是措辞问题**：照棒书字面执行（「让『赢了』第一次在状态里存在」）
   会去加一个 `record` 键 —— 而那会 bump 存档 schema、动 `core/save_manager.gd`（**不在 owns**）、
   并让每一格 `final_hash` 全变，**正好撞上棒书自己那条 🔴 硬门槛**。
2. 🟡 **「A 段末尾的分叉点」这个结构，只给了「需要设计决定 → 停手」这一个出口。**
   实测撞到的是**另一个方向**：A 的读数说 B 比预设的**更小**（状态那一半已经做完）。
   照 GG1 那条形状（「A 的读数是否已把 B 的效应上界压到 CI 半宽以下？是 → 停手」）字面读，
   这一棒既没触发停手、也没有一个「B 缩小了」的出口可走。
   → 建议的形状：**分叉点要三个出口 —— 停手 / 照做 / 「B 的边界被 A 改写了，这是新的 B」**，
   第三个出口要求交回时**逐条写清 B 从什么变成了什么**（本报告 §一末尾那一段就是它）。
3. 🟡 **「改了玩家看得见的字就要重产截图」这条纪律，与「你不产图」这条边界，合起来会产生一笔挂账。**
   本棒的处置是把「哪一张、为什么、依据是哪一行」写清（§六），
   **但整张表是（未量）的** —— 而 AN1 刚证明过「描述留档的文字会说图里没有的话，而没有任何门会红」。
   → 建议：**跨棒的「该重产哪几张」不要只靠一份报告传递**，
   至少要有一条能机械跑的判据（例如「凡配方含 `--after-battle enc.qinghe.jingang_trial` 且
   本轮动过 `%BossLabel` 的文案 ⇒ 必须重产」）。这条我**没有**做成门（`tools/` 零字节，
   且按 🔺 它现在也不该有 —— 真实事故只发生过一次）。
4. 🟢 **同意但要加一句**：棒书说「屏一次算术都不做」。本棒的求和在 `main.gd`（静态、纯数据），
   屏只做 `%` 格式化 —— **但 `_boss_offer` 现在每次重绘都会读两份 JSON**
   （`enemy_roster` → 触发器 + 遭遇模板）。**这与 `_tile_tally` 已有的行为同型**
   （它每屏读 7 格 × N 份），故不是新开销类别；**但我没有量它**。**（未量）**

---

## 附：我核过的路 / 我认为该做的事

### A. 我核过的路（全部带行号，可原样复核）

见 §一。另外两条顺手核到、**与本棒无关但值得下一棒知道**的事实：

- `objective` 四个值里 `defeat` 与通配 `_` 逐字相同、`escape` 真实现、`seize`/`rescue` 无分支
  （U3 的结论，我在 `game_state.gd:872` 复核属实：`advance_after_battle` 一个 `objective_result` 都不读）。
- `BATTLE_SPOILS` 那三条纪律的第①条（「绝不挂玩家能按的按钮」）**今天仍然成立且仍然是算出来的**：
  boss 按钮不推进日、不掷世界 RNG ⇒ 挂掉表 = 不受天数约束的印钞机。**本棒一个字没动它。**

### B. 我认为该做的事（**每句要么带可跑判据、要么句内标「（未量）」**）

1. **`record.faced: {character_id: 场次}`** —— STATUS.md:2286 记着的那一条。
   **它是把「未逢一胜」升级成「交手 5 次、未逢一胜」的唯一路**，也是本棒 §七.2 那个缺口的解。
   **判据（可跑）**：加完之后 `test_the_boss_line_says_nothing_until_you_have_actually_put_him_down`
   的第一向必须**改成两句话**（「未曾挑战」/「挑战过、未曾放倒」），且 `check_status_freshness` 与
   `test_record_keys_match_new_record_shape` 各红一次。
   ⚠️ **它改存档形状** ⇒ 要 bump `SCHEMA_VERSION` + 迁移器 + 旧档 fixture + 动 `core/`，
   **并让每一格 `final_hash` 全变** ⇒ **必须单独一棒，且要先决定那 58 格留档怎么办。**
2. **给 `--loopsim` 加一条「屏上说了什么」的观察量**（不进 state、只进扫描行的仪表，
   GG1 那条「产品侧撤、仪表侧留」的对偶）。**判据（可跑）**：加完之后六条旧 policy 的
   `final_hash` 与逐步日志必须逐位不变（`loop_sim_runner.gd:2740` 那段注释就是这条判据的模板）。
   **它要解的是本报告 §四那个自陈的缺口：今天没有任何 harness 走 `world_context`。**
3. **重产 `reports/shots/x3_world_waste_23.png`**（§六）。**判据（可跑）**：重产后那一张里
   `%BossLabel` 必须出现 `曾放倒 1 人次`；其余 9 张 `--screen world` 重跑后必须**逐字节相同**
   （AN1 那条形状：不是「不去碰它」，是「重跑它自己的配方，结果相同」）。
4. **（未量）我怀疑「曾放倒 N 人次」这个量词在 boss 这一格上读起来别扭到值得换一套说法**，
   但换法要连数据源一起换（见 §七.1），**故它不是一次文案编辑，是一次口径决定。**
5. **（未量）我没有查「首胜」这件事值不值得单独有一位** —— GG1 量过「108 次按键里 47 次发生在
   首胜之后」，那说明**首胜是一个真实的行为分水岭**；而今天屏上 1 次与 9 次只差一个数字。
