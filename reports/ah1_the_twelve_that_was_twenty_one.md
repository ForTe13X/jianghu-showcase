<!-- AH-1。**仓库改动：本报告一份，别无他物。**
     `godot/tests/unit/test_skeleton_main.gd` 与 HEAD `d0a2623` **逐字节相同**
     （`git diff --stat -- godot/tests/unit/test_skeleton_main.gd` 空）。
     零产品代码 · 零 `tools/`（`git status --porcelain tools/` 空）· 零 `docs/**` · 零 `README.md` ·
     零 `data/**` · 零 `combat_lab/**` · 零 `loot_lab/**` · 零 `skeleton_lab/sim/**` · 零 `test_loop_sim.gd`。
     **五个变异全部落在两个一次性 `git worktree` 里**（`ah1_wt` @ `d0a2623` · `ah1_ff1wt` @ `d2632b6`），
     跑完 `worktree remove --force` + `prune`，主树全程只出现并行棒 AJ2 的在途改动。未 commit、未 push。 -->

# AH-1 留档：**那个 12 是 21，而且它一条都没瞎**（2026-08-02）

> # 第一行（棒书点名要的那两句）
>
> ## **① FF1 那「12 条红 / 3 个脚本」是错的 —— 真值是 21 条 / 4 个脚本 / 58 条断言，而今天还是 21 条 / 4 个脚本 / 58 条断言。**
> ## **一条都没瞎。逐条同名，一个不多一个不少。**
>
> 这不是推的：我在 **FF1 自己那个提交 `d2632b6`** 上先把它的基线复现到逐位
> （`61 / 2313 / 2312 绿 / 恰好 1 红 / 24001-24004`，与 FF1 §附录「全量 GUT（主工作树）」**六个数逐位相同**），
> 再原样跑它自己那颗 M1（`SkeletonWorldEncounter._augment` 恒返回原 `character`），
> 得到 **21 条红 / 4 个脚本 / 58 条断言**。FF1 报的是 12 / 3。
>
> ## **② `grant_status` 那一半今天有 17 条测试 / 22 条断言 / 4 个脚本看得见。**
> `LtBuildAssembler.augment` 掐掉 `grant_status` 半边 → 全量 **2323 / 2306 绿 / 17 红 / 24103-24125**。
> 其中落在 `test_skeleton_main.gd` 里的**恰好 1 条** = ①b 的词条臂
> （隔离 674/675，红字与 AG2 的 M1/M2 逐字相同）。
> **AG2 因为禁令只给了构造论证的那颗钉，我跑了，它成立。**
>
> ---
>
> **但棒书那句预判「凡靠『攻击力变了』看见装备通道的门，都跟 ①b 的属性臂一起瞎了」，实测不成立，
> 而不成立的原因很具体：那 20 道既有门一个都不读保底槽。**
> 它们要么按目录挑（`_first_attack_item()`：全目录里第一件加 attack 的可装备物），要么用手搓 fixture。
> **全链路上唯一以「第 0 天保底槽掉出来的那件东西」为输入的断言，只有 ①b 一条** ——
> 于是内容换件只可能打瞎 ①b 的一半，打不到别人。**AG2 的读数是对的，从它推出的那条预测是错的。**

---

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `d0a2623`（开工时 `git status --porcelain` **空**，我核过） |
| 引擎 | Godot 4.6.2-stable |
| 我改的 | **零。** 报告一份 |
| 变异环境 | 两个一次性 worktree：`ah1_wt`@`d0a2623`（今天）· `ah1_ff1wt`@`d2632b6`（FF1 自己的提交）。**收口已 `remove --force` + `prune`** |
| 变异动过的产品文件 | `godot/labs/skeleton_lab/world_encounter.gd`（M1）· `godot/labs/loot_lab/build_assembler.gd`（M4/M5）—— **只在 worktree 里，主树零字节** |
| GUT 运行 | 全量 **6 次**（各 275–334s）+ 隔离 **4 次**（`-gselect=test_skeleton_main.gd`） |
| ⚠️ 并行棒 | **AJ2**（`skeleton_lab/sim/loop_sim_runner.gd` + `test_loop_sim.gd`，在途 **+9 `func test_`**，见 §D-2）。**我的六次全量全部跑在钉死提交的 worktree 里，分母不含 AJ2** |
| 未做 | 未 commit / 未 push / 未动 README |

---

# 第一节 · 我核过的路

## A-1. 判据原样跑：今天的 M1 是什么读数

`_augment` 改成恒返回原 `character`（与 FF1 的 M1 同义，写法见附录 E-1），全量：

```
基线（worktree @ d0a2623）  Scripts 61 · Tests 2323 · Passing 2323 · Failing 0  · Asserts 24126
M1                          Scripts 61 · Tests 2323 · Passing 2302 · Failing 21 · Asserts 24086/24144
```

**21 条红，分布在 4 个脚本**（逐条，括号里是该测试红掉的断言数）：

| 脚本 | 测试 | 断言 |
|---|---|---:|
| `test_shot_runner.gd` | `test_world_encounter_battle_eats_the_injected_equipment` | 1 |
| | `test_an_equip_step_reaches_the_battle_the_same_way_the_flag_does` | 1 |
| `test_skeleton_main.gd` | `test_equipped_weapon_reaches_the_setup_main_pushes_to_battle` | 1 |
| | **`test_charter_beating_the_boss_requires_farming_the_manual_first`（①b）** | **1** |
| | `test_menu_battle_now_eats_the_players_equipment` | 1 |
| `test_world_encounter.gd` | `test_assemble_equipment_raises_player_attack` | 1 |
| | `test_assemble_clamps_negative_stat_to_zero_instead_of_rejecting` | 1 |
| | `test_assemble_merges_status_granted_by_equipment_with_template_status` | 1 |
| | `test_assemble_appends_status_when_template_has_none` | 1 |
| | `test_assemble_never_writes_back_to_gamestate_player_stats` | 1 |
| | `test_assemble_fails_loud_when_equipped_item_missing_from_catalog` | 3 |
| | `test_assemble_fails_loud_on_bad_inventory_shape` | 3 |
| | `test_build_setup_applies_equipment_end_to_end` | 1 |
| `test_world_screen.gd` | `test_the_equip_button_promises_exactly_what_the_fight_will_get` | 2 |
| | `test_the_unequip_button_says_exactly_what_taking_it_off_costs` | 1 |
| | `test_a_strictly_worse_swap_stays_pressable_because_only_the_player_can_judge_it` | 1 |
| | `test_the_preview_never_hides_the_bad_half` | 1 |
| | `test_the_equip_button_names_exactly_the_perks_the_fight_will_grant` | 15 |
| | `test_taking_a_perk_item_off_says_which_perk_you_lose` | 2 |
| | `test_the_screen_says_it_cannot_price_the_speed_step_exactly_when_that_step_is_on_screen` | 15 |
| | `test_the_body_line_prints_exactly_the_resist_your_gear_really_carries` | 4 |

> ⚠️ **一个口径坑，我先自陈**：GUT 把每条失败**打印两遍**（跑到时一遍、末尾汇总一遍）。
> 我第一版计数脚本按「消息去重」统计，得 45 条 —— **而 45 是错的**：世界屏那两条全目录扫描里
> 有多件装备产生**逐字相同**的红字，去重把它们并掉了。正确做法是「出现次数 ÷ 2」，得 **58**，
> 与 GUT 自己的 `24144 − 24086 = 58` 对上。**两个数不一致时该改的是我的脚本，不是 GUT。**

## A-2. **去核那个 12** —— 不默认它对，也不默认它错

FF1 §C 原文：

> **M1 的全量分母（唯一跑了全量的一颗）：12 条红分布在 3 个脚本** ——
> `test_shot_runner` ×2 · `test_skeleton_main` ×3 · `test_world_encounter` ×6。
> 其中 **10 条是既有的门**，只有 1 条是我新加的。

**它自己内部就不自洽**：`2 + 3 + 6 = 11 ≠ 12`，而 `10 + 1 = 11`。
两处都指向 11，只有那个标题数字说 12。**但真值也不是 11。**

### A-2a. 先把 FF1 的树复现出来（**没这一步，下面每个数都是在比两棵不同的树**）

FF1 的基线是 `5205c09` + 它那一个测试文件；它的提交是 `d2632b6`。
`git log 5205c09..d2632b6` 只有两个提交：`88c71ea`（EE1，只动 `sim/loop_sim_runner.gd` + `test_loop_sim.gd`）与
FF1 自己（`README` + `test_skeleton_main.gd` + 报告）。**故 `d2632b6` = FF1 的主工作树状态。**

| | FF1 §附录「全量 GUT（主工作树，含并行棒 EE1 的在途改动）」 | 我在 `d2632b6` 上实测 |
|---|---|---|
| Scripts | 61 | **61** |
| Tests | 2313 | **2313** |
| Passing | 2312 | **2312** |
| Failing | 1 | **1** |
| Asserts | 24001/24004 | **24001/24004** |

**六个数逐位相同**，且那唯一 1 条红就是 charter 那条（3 条断言：起手 15 / 陷阱 4 / 差 5）。
⇒ **我手上这棵树就是 FF1 当时那棵。**

### A-2b. 在那棵树上跑 FF1 自己的 M1

```
FF1era + M1   Scripts 61 · Tests 2313 · Passing 2292 · Failing 21 · Asserts 23963/24021
```

**21 条红 / 4 个脚本 / 58 条断言。** 而 FF1 报的是 12 条 / 3 个脚本。

**它漏掉的是整整一个脚本**：`test_world_screen.gd` 的 **8 条**（它一个字都没提），
**并且把 `test_world_encounter` 数成了 6，实测 8。**
`test_world_screen.gd` 那 8 条测试在 `5205c09` 上**全部已存在**（我逐条 `git show 5205c09:… | grep` 核过），
`test_world_encounter.gd` 从 `5205c09` 到今天**一直是 29 条测试、一字未改**。
⇒ **不是它的树和我的树不同，是那次数错了。**

**顺带修正它那句「10 条是既有的门」**：FF1 基线下红着的只有 charter 一条；
M1 之后红的 21 条里，**20 条是基线绿着、被 M1 打红的既有门**（charter 那条前后都红，只是红的断言换了）。
**真值是 20，不是 10 —— 它把既有门的覆盖面低估了一半。**

### A-2c. 逐条对差（FF1 那棵树 vs 今天这棵树，同一颗 M1）

| 脚本 | 测试 | FF1era | 今天 | 判 |
|---|---|---:|---:|---|
| `test_shot_runner` | 2 条 | 1 · 1 | 1 · 1 | 不变 |
| `test_skeleton_main` | `test_equipped_weapon_reaches_the_setup_main_pushes_to_battle` | 1 | 1 | 不变 |
| | **`…charter…`（①b）** | **3** | **1** | 🟡 **−2（属性臂）** |
| | `test_menu_battle_now_eats_the_players_equipment` | 1 | 1 | 不变 |
| `test_world_encounter` | 8 条 | 1·1·1·3·3·1·1·1 | 逐条相同 | 不变 |
| `test_world_screen` | `…the_body_line_prints_exactly_the_resist…` | 3 | **4** | 🟢 **+1（镇雷符）** |
| | `…the_equip_button_names_exactly_the_perks…` | 14 | **15** | 🟢 **+1（镇雷符）** |
| | 其余 6 条 | 1·2·1·2·15·1 | 逐条相同 | 不变 |
| **合计** | | **21 测试 / 58 断言 / 4 脚本** | **21 测试 / 58 断言 / 4 脚本** | **净 0** |

- **没有一条测试从「红」变成「不红」。**
- **没有一条新红的测试。**
- 唯一的减法在 charter 内部：FF1era 红的是
  `attack 24≠32` · `speed 14≠13` · `词条 status.beishui …得到 []`；
  今天只剩 `词条 status.thunder_ward …得到 []`。
  **⇒ AG2 报的「属性臂零迭代」在这里以第二种方式被量到了**（不是「期望值改成 -999 仍全绿」，
  是「掐掉整条通道，那两条断言根本不发火」）。
- 唯一的加法在世界屏：镇雷符自己进了物品目录，
  于是那两条**全目录扫描**的门各多守一件东西（红字点名「配上 镇雷符 · 词条 避雷罡气」/「身上：避雷罡气 抗雷 +30%」）。
  **⇒ NN1 那次换件不但没削弱覆盖面，还给两道门各加了一件被测样本。**

## A-3. **对每一条「不再红的」说清它是怎么瞎的** —— 而符合条件的只有 2 条断言、0 条测试

棒书要我对每条不再红的判「是靠属性差看见通道（AG2 那一族）/ 内容换了 / 断言本来没在守它 / FF1 数错了」。
**四类里三类有样本，而它们的分布本身就是答案**：

| 类别 | 数量 | 是哪些 |
|---|---:|---|
| **靠属性差看见通道，今天瞎了** | **2 条断言、0 条测试** | ①b 属性臂的 `attack` 与 `speed`。**它守的那条测试仍然红**（词条臂），故门没瞎、门的一半瞎了 |
| **FF1 数错了** | **10 条测试** | `test_world_screen` 全部 8 条 + `test_world_encounter` 被少数的 2 条。**这 10 条从来没瞎过，是当初没被数进去** |
| 内容换了导致的变化 | **+2 条断言** | 世界屏两条全目录门各 +1（镇雷符进目录） |
| 断言本来就没在守它 | **0** | 21 条里没有一条属于这类 |

### **为什么那 20 道既有门没瞎 —— 一句可跑的判据**

它们**根本不读第 0 天保底槽**。抽两个我逐行读过的：

- `test_skeleton_main.test_equipped_weapon_reaches_the_setup_main_pushes_to_battle` 用
  `_first_attack_item()` = **全物品目录排序后第一件 `stat_mods.attack > 0` 的可装备物**，
  再 `_arrange_owned(main, item.id)` 直接塞进 owned。
  该 helper 的注释自己写着「**绕开「先搜到这件东西」的内容依赖**」。
- `test_world_screen` 那三条大门**扫的是全物品目录**，不是某一张掉表：
  `…cannot_price_the_speed_step…` 与 `…the_body_line_prints_exactly_the_resist…` 直接
  `var defs := SkeletonGameState.load_item_defs()` 起手；
  `…names_exactly_the_perks…` 走 `_perk_items()`（= 目录里全部带 `grant_status_ids` 的装备，
  前提断言写着「目录里有不止一件带词条的装备（否则这道门只扫到一格）」）。
  **镇雷符正是因为落进了 `_perk_items()` 这个筛子，才让那条门从 14 涨到 15。**

⇒ **`market_common.guaranteed` 换成什么，对这 20 道门是零效应**（它们连那张掉表都没加载）。
**全链路上唯一以保底槽为输入的断言是 ①b**，这也正是它唯一可能被内容打瞎的原因。

> **这一条我认为该落进棒书**：
> **「内容换件会不会打瞎一道门」不取决于那道门测的是不是属性，取决于它的输入是不是那件内容。**
> 棒书的预测（「凡靠攻击力变了看见通道的门都瞎了」）瞄的是**断言的观察面**，
> 而真正决定射程的是**断言的输入面** —— 这两个面在 ①b 上恰好重合，于是从一个样本推出去，推错了。

## A-4. 第三问：两条通道各自今天有几道门看得见（**AG2 那颗没跑成的钉**）

在 `LtBuildAssembler.augment` 内部分别掐掉两个半边（写法见附录 E-1），全量：

| 掐哪半边 | Tests | Passing | Failing | Asserts | 脚本 |
|---|---:|---:|---:|---|---|
| **`grant_status`** | 2323 | 2306 | **17** | 24103/24125（**22 红**） | `test_build_assembler` 6 · `test_skeleton_main` 1 · `test_world_encounter` 2 · `test_world_screen` 8 |
| **`stat_mods`** | 2323 | 2306 | **17** | 24123/24143（**20 红**） | `test_build_assembler` 3 · `test_shot_runner` 2 · `test_skeleton_main` 2 · `test_world_encounter` 4 · `test_world_screen` 6 |

**两条通道都活着，且量级相当。** 落在我 owns 那个文件里的分解是干净的：

| | 隔离分母 `-gselect=test_skeleton_main.gd` | 红在哪 |
|---|---|---|
| 基线 | **131 tests / 675 asserts / 0 failing**（与 AE2/AG2 交回时逐位相同） | — |
| M1（整条） | **672/675 · 3 failing** | 属性 2 条（`equipped_weapon…` / `menu_battle…`）+ 词条 1 条（①b） |
| 掐 `grant_status` | **674/675 · 1 failing** | **只有 ①b**：「第 0 天那身授予的词条「status.thunder_ward」应当挂在这一场的玩家身上，得到 []」 |
| 掐 `stat_mods` | **673/675 · 2 failing** | **①b 不红**；红的是 `equipped_weapon…` 与 `menu_battle…` 两条 |

> **`1 + 2 = 3`，两半正好划分整条 M1，没有交叠、没有漏项。**
> **⇒ AG2 §A-2 那行「构造上必然：全链路上唯一往玩家 `statuses` 里写东西的是 `world_encounter.gd:272` 的 `_augment`」
> 是对的，我把它从构造论证变成了实测。**

**⚠️ 这次量出来一个 AB1 那条纪律直接管的东西，而它不在我 owns 里**：
`test_world_screen.test_the_equip_button_names_exactly_the_perks_the_fight_will_grant`
在 **M1 下红 15 条，在两个半边下各红 0 条**。
原因是它是一条「A 必须逐位等于 B」的门，而**两侧都经 `LtBuildAssembler.augment`**：
改 `augment` 会让两侧一起动，它看不见；只有让两条路**分叉**（M1 只掐战斗侧）它才红。
**这是设计使然、不是缺陷**（它守的就是「按钮说的 == 战斗给的」），
**但它按 AB1 需要一颗反空转钉，而它有**：同一脚本的
`test_a_ward_and_a_hole_do_not_read_as_the_same_sentence`（掐 `grant_status` 时红 2 条）
与那几条「前提：至少有一件装备真的带元素抗性 / 真的改速度」。**我核过，账是平的。**

## A-5. **分叉点**（棒书署 GG1／MM1 的那条）

> 「若 A 的读数说明『一条都没瞎』或『瞎的那些本来就不该守它』，停手回报。」

**A 的读数就是第一种**：21 条红逐条同名、净 0；唯一的减法是 ①b 内部 2 条断言，
而 AG2 上一棒已经量过它、判过它、给过理由，我复核后同意。
**故 B 段我一个字节都没改。**

---

# 第二节 · 我认为该做的事

> 每一条要么带可跑判据，要么显式标「（未量）」。

## B. 停手（零改动），以及我**没有**做的三件事和理由

| 候选动作 | 为什么不做 |
|---|---|
| 给 ①b 的属性臂加一条「至少跑 1 次迭代」的前提 | 🔴 它今天就是 0 次 ⇒ 当场红。且等于替 `loot_lab` 拍板「第 0 天保底槽必须放带属性的装备」。**判据**：`python -c "import json;print(json.load(open('godot/labs/loot_lab/data/items/zhenlei_fu.json')).get('stat_mods',{}))"` → `{}`。**理由与 AG2 同，我只是复核，不是新论证** |
| 删掉 ①b 的属性臂（「反正 stat_mods 通道另有 17 道门守着」） | 🔴 **这一步会踩 AG2 刚立的那条纪律**：判恒真的判据是「有没有一种改动能让它红」，**不是「它守的通道有没有别人守」**。AG2 的 M5 实测过：内容换回一件带 `stat_mods` 的装备，属性臂当场活过来、多守 2 条。**我这一棒新量到的「stat_mods 通道有 17 道门」不能被用来反推「所以那 2 条可以删」——那正是我最容易越的界，我明确不越** |
| 给 charter 那条测试补别的观察面 | 🔴 撞 VV1：换一格 = 换一个命题。而且 A 的读数说没有缺口 |

## 我认为下一棒该量的

1. **🔴 FF1 那个「12 / 3 / 10」已经被三份留档引用过，而它是错的（真值 21 / 4 / 20）。**
   引用它的至少有：FF1 §C 自己、AG2 §A-2b 与 §第二节.1、以及本棒的棒书。
   **判据（可跑，一条命令）**：`git worktree add --detach <tmp> d2632b6`，把 `_augment` 改成恒返回原
   `character`，全量 GUT → `Failing Tests 21`。**我跑了两遍**（FF1era 与今天），两遍都是 21。
   **该由谁改**：FF1 那份报告是留档不该改；**该被修正的是引用链**（AG2 §第二节.1 那条建议的前提数）。
   **不在我 owns，我没有改任何一份 `reports/*.md`。**
2. **🟡 AG2 §第二节.2 那条「属性臂零迭代这件事仓库里没有任何东西在记账」—— 半对，我把另一半查掉了。**
   NN1 交的 `test_loot_table_def.test_nn1_day0_guaranteed_combat_payload_ledger` 的 golden **字面写着
   `"stat_mods": {}`**（我读过源码 `test_loot_table_def.gd:364-372`）。
   ⇒ **「第 0 天保底件今天不带属性」这一位是有账的**，任何人改它都会红并被要求先跑配对读数。
   **没有账的是它的推论**：「所以 ①b 的属性臂执行 0 次迭代」。
   **判据（可跑）**：把 `zhenlei_fu.json` 加一条 `stat_mods {attack: 8}` → 那道登记表当场红（NN1 §七.1 M3 实测过）。
   ⇒ AG2 建议的那条 `python -c` 单行检查**已经有等价物在跑了**，不需要新加。**（这是我这一棒少数几个「反而该少做一件事」的结论。）**
3. **🟡 `test_the_equip_button_names_exactly_the_perks_the_fight_will_grant` 那条 A==B 门，在两个半边变异下各红 0 条（本棒实测）。**
   它的反空转钉存在且有效（§A-4），**但没有任何一处文字记下「它对 `augment` 内部的改动是盲的」** ——
   下一个人读它的红字（「屏在骗人」）会以为它守着装备通道，**而它守的是两条路的一致性**。
   **判据（可跑）**：`LtBuildAssembler.augment` 掐任一半边 → 该测试全绿；只掐 `SkeletonWorldEncounter._augment` → 红 15 条。
   **属 `test_world_screen.gd` owns，不在我这里，我没有碰。**
4. **🟡 AG2/FF1/AE2 连续三棒记账的那条「反面锚点 `test_counter_build_is_a_counter_not_a_strictly_better_build` 没有 ①b 那种前提断言」，今天是第四次记。（未量它今天的读数）**
   它在我 owns 的文件里，**我做得到而没做** —— 理由：A 段分叉点判「停手」，加断言属另一件事。
   **我照实记这是我的裁决不是执行**，与 AG2 §「我最该被质疑的几处」第 1 条同型。
   **判据不变**：加一条同形状的 `_assert_measured_on_a_dressed_player` 调用即可。

---

## C. 变异钉（五颗，**四颗给了双分母**，零次 `Unexpected Errors`）

**两个分母**
- **全量**：钉死提交的一次性 worktree（`ah1_wt`@`d0a2623` / `ah1_ff1wt`@`d2632b6`）。
  **AJ2 在结构上够不到这两棵树** —— 这是我用隔离环境换掉「主树全量」，**与 FF1 §D-6 / AG2 §质疑 3 同一笔债，我继承它**。
- **隔离**：`-gselect=test_skeleton_main.gd`，基线 **131 tests / 675 asserts / 0 failing**。

| 钉 | 变异 | 全量分母 | 隔离分母 | 红在哪 |
|---|---|---|---|---|
| **M1** 🎯 | `SkeletonWorldEncounter._augment` 恒返回原 `character`（今天的树） | **2323 / 2302 绿 / 21 红 / 24086-24144** | **672/675 · 3 failing** | §A-1 那张 21 行表 |
| **M2** 🎯 | 同上，跑在 **FF1 自己的提交 `d2632b6`** 上 | **2313 / 2292 绿 / 21 红 / 23963-24021** | 未跑（该树只用来对差） | 与 M1 逐条同名，charter 那条是 3 条断言而非 1 条 |
| **M3**（反空转 / 基线校准） | **无变异**，`d2632b6` 原样全量 | **2313 / 2312 绿 / 1 红 / 24001-24004** | — | **只有 charter 一条（3 断言）** ⇒ M2 的 21 条里有 **20 条是基线绿着被打红的既有门** |
| **M4** | `LtBuildAssembler.augment` 掐 **`grant_status`** 半边 | **2323 / 2306 绿 / 17 红 / 24103-24125** | **674/675 · 1 failing** | 隔离侧**只有 ①b**：「第 0 天那身授予的词条「status.thunder_ward」应当挂在这一场的玩家身上，得到 []」 |
| **M5** | `LtBuildAssembler.augment` 掐 **`stat_mods`** 半边 | **2323 / 2306 绿 / 17 红 / 24123-24143** | **673/675 · 2 failing** | 隔离侧**①b 不红**；红的是「装上加 attack 的武器后…setup 里玩家 attack 应更高」与「菜单战斗也该吃装备…」 |

### 棒书直接管这一棒的那几条，逐条对账

- **「凡『A 必须逐位等于 B』的门，必须配一颗让 A 与 B 按构造相同的反空转钉」（AB1）**：
  **本棒的 M3 就是这颗钉，而它钉的是我自己**。「今天还剩几条红」是一句拿今天去比 FF1 的比对结论，
  两侧必须是同一棵树上的同一颗变异 —— **M3（复现 FF1 基线到六位逐同）证明我拿来比的确实是它那棵树**。
  没有 M3，「21 vs 12」可以被读成「树变了」而不是「它数错了」。
- **「一条门必须活过它自己要抓的那个变异；红得对 ≠ 红得干净」（X2）**：
  五颗钉零次 `Unexpected Errors`，所有红字都是测试自己写的中文人话或 GUT 的值比较，无一是异常炸掉。
- **「钉第一次全绿 → 先怀疑分母」**：本棒没有一颗钉全绿。**但我怀疑过一次分母并且它救了我**：
  M1 的 `Asserts 24144` 比基线 `24126` **多 18**，我第一反应是分母漂了；
  实测是内容驱动的循环（世界屏全目录扫描 + fail-loud 分支）在变异下多跑了几轮 —— **总数会涨是正常的，
  「Asserts 分母恒定」这个默认假设本身是错的**，这一位以前没人写下来。
- **「前三颗全红 → 去找第四颗」（X1）**：M1/M2/M4/M5 都红。**M3 是那颗「预期不红」的**，
  而它答的是另一件事（不是「门会不会红」，是「我比的是不是同一棵树」）。
- **「并行期间存档/文件系统类的红必须先复跑再当真」（AE2）**：**本棒零次撞到。**
  十次 GUT 运行（6 全量 + 4 隔离）里没有出现过 `user://test_skeleton_saves` 那一族的红。
  **照实记：作业期间我没有独占 godot，我只是没撞上** —— 我全部跑在 worktree 里，且从未同时起两个 godot 进程。

---

## D. 门与 GUT 原始输出

### D-1. 七道 Python 门 + `--import` + 六份自测（主树，收口）

见附录 E-2。**七道全绿一道红**：`check_docs` exit 1，**两族，逐条归因见 D-2**。

### D-2. ⚠️ `check_docs` 的两族红 —— **棒书点名要两族都点名，这里就是**

**报告落盘前**实测（`ah1_checkdocs_pre.txt`）：

```
FAIL [test_total] README.md:297   文档写 2323，实测 2332 · 依据 godot/tests/unit/ 的 `func test_` 计数
FAIL [test_total] README.md:1089  文档写 2323，实测 2332
check_docs: 扫描 6 份文档,2 处数字不一致,0 处门集合不全
```

**报告落盘后**再跑一次（`ah1_checkdocs_post.txt`），多出第二族：

```
FAIL [reports]    README.md:299   文档写 89，实测 90 · 依据 reports/*.md 份数
FAIL [reports]    README.md:1091  文档写 89，实测 90
```

| 族 | 差 | 归因 | 独立验证 |
|---|---|---|---|
| **`[test_total]`** | 2323 → **2332（+9）** | **全部是并行棒 AJ2 的** | `git diff -- godot/tests/unit/test_loop_sim.gd \| grep -c "^+func test_"` = **9**，`^-func test_` = **0**，与 +9 逐位相符。**我新增/删除的 `func test_` = 0 / 0**（我那个文件与 HEAD 逐字节相同），且隔离实测 `test_skeleton_main.gd` = **131 tests / 675 asserts**，与 AE2/AG2 交回时逐位相同 |
| **`[reports]`** | 89 → **90（+1）** | **本报告，且只有这一份** | `ls reports/*.md \| wc -l` 落盘前 **89**、落盘后 **90** |

> ⚠️ **这正是 AG2 上一棒记下的那条陷阱的第二个实例，我照它的要求两族都点名**：
> 棒书预判会红的是 `[reports]`，而**先红的、且数目更大的是 `[test_total]`，它跟我无关**。
> 一个「预期会红、原因已知」的门，第二个红因很容易被读成同一件事读过去。
> **两族都不该我改** —— 按棒书「owns 外的门驱动数字同步交给 orchestrator」，**README 一个字节没动。**

### D-3. `drift_partners`

`python tools/drift_partners.py godot/tests/unit/test_skeleton_main.gd` → 7 个伙伴
（`main.gd` / `main.tscn` / `menu_screen.tscn` / `spent_state_fixture.gd` / `battle_screen.gd` / `screens/` / `skeleton_lab/`）。
**收口时我这个文件与 HEAD 逐字节相同，7 个伙伴一个都没碰。**

---

## 我最该被质疑的几处

1. 🔴 **我把 FF1 判成「数错了」，而我给不出它是怎么数错的。**
   我证明的是：同一棵树（六个数逐位复现）+ 同一颗变异 = 21 而不是 12。
   **我没有证明的是它当时看到的输出长什么样。** 一个我排除不掉的可能：它读的是 GUT 汇总段而那段被它的终端截断了。
   **「读数不同」是实测，「它数错了」是我的解释。**
2. 🔴 **我的 M1 与 FF1 的 M1 是「同义」不是「同一行代码」。**
   FF1 只写了「恒返回原 `character`」，没贴源码。我写的是「吃掉两个入参 + `return character`」（附录 E-1）。
   语义我认为等价，**但等价是我判的**。
3. 🔴 **五颗钉里只有 M1/M4/M5 有隔离分母，M2/M3 只有全量。**
   理由是 M2/M3 跑在 FF1 那棵树上、目的就是取全量对差。**这是理由不是满足。**
4. **我的「20 道既有门不读保底槽」是抽样 + 一条构造论据，不是逐条读了 20 个测试的源码。**
   我逐行读的是 `test_skeleton_main` 的 2 条与它的 helper `_first_attack_item`，
   外加 `test_world_screen` 那两条 `for id in load_item_defs()` 的循环头。
   **另外 16 条我是从「它们在 M1 下红、在内容换件前后逐条同名同数」倒推的。**
   倒推很强（同名同数 = 输入没变），**但它不是把 16 个测试读了一遍。**
5. **我没有量「AJ2 的 +9 条测试会不会碰装备通道」。**
   我的分母全在 worktree 里，结构上不含它；**但「今天全仓有几道门看得见这条通道」这个数，
   严格说少了 AJ2 那 9 条**（我判它在 `sim/` 里、与装备投影无关，**这是判断不是实测**）。
6. **我第一版计数脚本给出 45 条断言，错了**（去重把逐字相同的红字并掉了，§A-1 的黄框）。
   **它错的方向恰好是「让今天看起来覆盖更少」** —— 如果我没去核 `24144−24086=58`，
   我会交出一份「今天只剩 45 条」的报告，而那是我这一棒最容易犯的错。

## 我丢掉过哪个更好看的读数、为什么丢

1. 🔴 **我丢掉的最好看的一版，是「棒书预判命中：那些门果然瞎了」。**
   它当时有真实支撑：M1 之后 charter 那条从 3 条断言掉到 1 条，**而这是真的**。
   只要我在这一步停下、把「①b 少了 2 条」写成「靠属性看见通道的门瞎了」，
   这份报告就会读起来是「预测被证实」——**派我的人是对的，AG2 是对的，我只是量了一下**。
   **我把它丢掉，是因为我先去核了那个 12。** 核完之后 21 = 21，净 0。
   代价我认：这份报告的头条从「果然瞎了」变成「一条都没瞎，而且原来那个数就是错的」——
   **后者对派我的人和对 FF1 都不好看，包括对我自己：这一棒的产出是一个否定结果加一次算术更正。**
2. **我丢掉过「今天还剩 45 条断言（FF1era 也是 45）」这个读数。**
   它同样是「两侧相等」的漂亮结论，**而两侧同时错了 13 条**（去重 bug）。
   我丢它是因为它对不上 GUT 自己的 `24144−24086`。
   **两个错的数相等，读起来和两个对的数相等一模一样** —— 这一位值得单记。
3. **我丢掉过「所以 ①b 的属性臂可以删了，因为 stat_mods 通道另有 17 道门守着」。**
   这是本棒新数据支持的、最像「交付」的一个动作。
   **我丢它是因为它直接违反 AG2 刚立、且棒书原文点名的那条判据**：
   判恒真看「有没有一种改动能让它红」，不看「通道有没有别人守」。
   **我这颗新读数量的恰好是后者。** 用它去删断言，等于我拿一个被明令排除的判据做了一次减弱。

## 我不同意派我这一棒的人哪几条

1. 🔴 **「FF1 报的 12 红 / 3 脚本」被当成了已知事实写进判据（「与 FF1 报的 12 红 / 3 脚本逐条对差」）。**
   棒书同时写了「别默认 FF1 那个 12 是对的 —— 去核」，**这两句在同一份棒书里**，
   而前一句给了后一句一个默认值。**实测：12 错、3 错、10 错，三个数全错**（真值 21 / 4 / 20）。
   → 建议落进棒书：**转述一个数字时，别在同一段里既拿它当判据又要求去核它** ——
   要么写成「FF1 声称 12/3（未核）」，要么先核。**这次是我核了；下一个人可能只做了对差。**
2. 🔴 **「凡靠『攻击力变了』看见装备通道的门，都跟 ①b 的属性臂一起瞎了」这条预测的形状不对。**
   它按「断言的观察面」分类（看不看属性），**而决定射程的是「断言的输入面」**（读不读那件内容）。
   实测：`test_world_encounter.test_assemble_equipment_raises_player_attack` 是一条**纯靠攻击力差**看见通道的门，
   **它今天照红不误** —— 因为它的输入是自己搓的 fixture，不是保底槽。
   **两个面在 ①b 上重合，于是从一个样本推出去就推错了。**
3. **「这颗钉 AG2 因为我的禁令没跑成，只剩构造论证」这句里，「只剩」这个词对 AG2 不公平。**
   AG2 的构造论证**是对的**（我实测确认：掐 `grant_status` → 隔离侧只有 ①b 红）。
   它不是「没验成」，是「验成了一半、并且明确标了哪一半是推理」。
   **这是 AG2 自己提过的 AB2 那条的又一实例**（「判了不做」与「忘了做」读起来一样）——
   这次的变体是：**「给了构造论证」与「没跑」读起来也一样，而前者已经把答案说对了。**
4. **棒书把「基线 ≥ 2323 / 61 / 24126」写成验收条件，而它对**一个变异棒**是不可直接满足的。**
   我的六次全量里只有一次是 2323 全绿（worktree 基线），其余五次**按设计就是红的**。
   我满足它的方式是「主树零改动 + 收口全量」，**但那一次全量测的不是我做过的任何事**。
   → 建议：**纯量测棒的验收该写成「主树 diff 为空 + 每颗钉的两个分母都可归因」**，
   而不是「最后一次全量全绿」——后者对一个零改动的棒是同义反复。

---

## 附录

### E-1. 三颗变异的源码原文（只在 worktree 里）

```gdscript
# M1 / M2 —— godot/labs/skeleton_lab/world_encounter.gd
static func _augment(character: Dictionary, inventory: Dictionary, items: Dictionary) -> Variant:
	var _unused_inv: Dictionary = inventory
	var _unused_items: Dictionary = items
	return character

# M4（掐 grant_status 半边）—— godot/labs/loot_lab/build_assembler.gd
		for sid in item.grant_status_ids:
			var _unused_sid: String = String(sid)      # 原：_merge_status(statuses, String(sid))

# M5（掐 stat_mods 半边）—— 同上
		for k in LtItemDef.STAT_MOD_KEYS:
			var _unused_k: String = String(k)          # 原：if item.stat_mods.has(k): stat_deltas[k] += ...
```

三处都过了编译门（`python tools/check_gd.py <文件>` → `0 个失败`），
**故所有红字都是断言红，不是语法/运行时炸掉**（X2 那条收口检查）。

### E-2. 七道 Python 门 + `--import` + 六份自测（主树，收口）

```
check_gd                 检查 125 个文件,0 个失败                                     exit 0
check_rng                扫描 123 个文件,0 处违规                                     exit 0
check_lab_boundary       扫描 63 个文件,0 处违规                                      exit 0
check_content            扫描 232 个内容文件,0 处违规,44 处引用因类别无内容跳过        exit 0
check_project            校验 10 项,0 项不符                                          exit 0
check_status_freshness   6 个 lab，阈值 2，0 个超标                                   exit 0
check_docs               扫描 6 份文档,4 处数字不一致,0 处门集合不全                   exit 1  ← 两族，见 §D-2
godot --headless --path godot --import --quit                                         exit 0

tools.tests.test_check_docs / test_check_content / test_check_lab_boundary /
test_check_status_freshness / test_hooks / test_drift_partners                        全部 OK
git status --porcelain tools/                                                         空
```

### E-3. 六次全量 GUT 的 Totals 原样

```
R1  worktree @ d0a2623   基线            Scripts 61 · Tests 2323 · Passing 2323 · Failing  0 · Asserts 24126        · 312.442s
R2  worktree @ d0a2623   M1              Scripts 61 · Tests 2323 · Passing 2302 · Failing 21 · Asserts 24086/24144  · 333.677s
R3  worktree @ d2632b6   M1（FF1 那棵树） Scripts 61 · Tests 2313 · Passing 2292 · Failing 21 · Asserts 23963/24021  · 274.637s
R4  worktree @ d0a2623   掐 grant_status Scripts 61 · Tests 2323 · Passing 2306 · Failing 17 · Asserts 24103/24125  · 278.254s
R5  worktree @ d0a2623   掐 stat_mods    Scripts 61 · Tests 2323 · Passing 2306 · Failing 17 · Asserts 24123/24143  · 309.615s
R6  worktree @ d2632b6   基线（FF1 那棵树）Scripts 61 · Tests 2313 · Passing 2312 · Failing  1 · Asserts 24001/24004  · 284.623s
```

### E-4. 隔离 GUT（`-gselect=test_skeleton_main.gd`，均在 `ah1_wt` @ `d0a2623`）

```
基线              Scripts 1 · Tests 131 · Passing 131 · Failing 0 · Asserts 675
M1                Scripts 1 · Tests 131 · Passing 128 · Failing 3 · Asserts 672/675
掐 grant_status   Scripts 1 · Tests 131 · Passing 130 · Failing 1 · Asserts 674/675
掐 stat_mods      Scripts 1 · Tests 131 · Passing 129 · Failing 2 · Asserts 673/675
```

### E-5. 收口全量（主树，含并行棒 AJ2 的在途改动）

```
Totals
------
Scripts              61
Tests              2332
Passing Tests      2332
Failing Tests         0
Asserts           24422
Time              247.571s

---- All tests passed! ----
```

**⇒ 仓库现在是绿的。** 相对棒书基线（**2323 / 61 scripts / 24126 asserts**）为
**+9 tests / +0 scripts / +296 asserts，全部归因到并行棒 AJ2**（`test_loop_sim.gd`）：

| 项 | 棒书基线 | 收口实测 | 差 | 归因 |
|---|---:|---:|---:|---|
| scripts | 61 | 61 | 0 | — |
| tests | 2323 | **2332** | **+9** | `git diff -- godot/tests/unit/test_loop_sim.gd \| grep -c "^+func test_"` = **9**（`^-func test_` = 0）。**我新增/删除的 `func test_` = 0 / 0** |
| asserts | 24126 | **24422** | **+296** | 同上，AJ2 那 9 条测试 |
| **独立验证** | — | — | — | 隔离 `-gselect=test_skeleton_main.gd` = **131 tests / 675 asserts / 0 failing**，与 AE2 / AG2 交回时**逐位相同** ⇒ **我对分母的贡献是 0**，+9/+296 只可能来自另一个脚本 |
