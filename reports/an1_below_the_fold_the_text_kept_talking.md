<!-- AN-1 屏棒。仓库改动五件：本报告 + `godot/labs/skeleton_lab/shot_runner.gd`
     + `godot/tests/unit/test_shot_runner.gd` + `reports/shots/RECIPES.md`
     + `reports/shots/an1_*.png`（三张新图）。
     零 `tools/`（`git status --porcelain tools/` 为空）· 零 `docs/**` · 零 `README.md` · 零 `data/**` ·
     零 `combat_lab/**` · 零 `loot_lab/**` · 零 `reports/demo/**` · 零 `world_screen.gd` · 零 `main.gd` ·
     零 `game_state.gd` · **零 `battle_log.gd`** · **零 `test_world_screen.gd`**（后两件是并行棒 AM1 的）·
     **零玩家看得见的字符串**。未 commit、未 push。 -->

# AN-1 留档：**折叠线以下拍得到了，而在那之前，文字已经替画面说了七次话**（2026-08-02）

> # 第一行（棒书点名要的那一句）
>
> ## **今天拍得到了。而既有留档里有 7 件的描述说了图里没有的话 —— AK1 找到的是第 1 件。**
>
> `shot_runner` 加了一个**渲染侧** flag `--scroll-to <按钮文案前缀>`：它把命中的那颗按钮
> **滚进画面**再截，唯一命中才出图，**存盘前量一次落点**，并把**机器读出来的那一行文案与它的
> y 区间印在 stdout 上**。AK1 报「任何行囊状态下都至少低 22px、截不出来」的那颗按钮
> —— `配上 青锋软剑 · 攻 32→34 · 速 13→14 · 闪 8→11 · 失去词条 背水` ——
> **实测滚前 y=[354,374]、滚后 y=[312,332]，第一次整颗在画面里。**
>
> 而 A 段逐张核完 `reports/shots/` 的 **11 张世界屏 + `world_decisions.gif` 的 7 帧原件**，
> 判定 **7 件留档的描述里写着图里其实没有的句子**（AK1 找到的 `r2` 是其中第 1 件）。
> **6 件是同一个形状**：引用了一句被折叠线（y=332）切掉的按钮文案。
> **最彻底的一件是 `z4_world_equip_downgrade.png` —— 它整条配方要证的那句
> 「同一把老铁剑，这里写 `攻 38→32`」，就不在它自己的图里。**
>
> **既有 10 张世界屏 PNG（连同 AK1 那张共 11 张）与 3 支 gif，一个字节没动 ——
> 而这次「没动」是量出来的**：11 张逐条重跑自己的配方，**11/11 逐字节相同**；
> `world_decisions.gif` **全部 7 帧原件重跑，7/7 相同**；`battle.gif` 首尾两拍 **2/2 相同**。
> 🔴 **`pursuit.gif` 首尾两拍都不同 —— 而那不是本棒干的，是 `246f68f`（Y2）**，
> 归因用「把 `shot_runner.gd` checkout 回 HEAD 再跑一次」量出来（两者逐位相同，都不等于仓库那一帧）。
>
> **口径**：Godot 4.6.2-stable · 640×360 视口 / 1280×720 截图窗口 · HEAD **`862ed21`**（AK1）·
> `data/**` 一个字节没动 · 全部几何读数来自 `instantiate → RUNNER.context_for → enter →
> add_child(SubViewport 640×360) → 同步排两遍版 → 读 rect`（headless），
> 与真窗口截图印出来的 y 区间**逐值一致**（滚前 354..374 / 滚后 312..332，两条路各量过一次）。

---

> # 结论先行（六句）
>
> **① 拍得到，而且不必改产品代码一行。** 产品侧的入口早就在：`world_screen.tscn` 的 `%Scroll`
> 写着 `follow_focus = true`（`test_world_screen:331-335` 有门守着），
> 而它内部调的就是 `ScrollContainer.ensure_control_visible` —— 本棒接的是这一个。
>
> **② 加这个动作不破 D3，但它不能是第 9 个 `--steps` 动词** —— 这一条我不同意棒书的措辞（§十一.1）。
>
> **③ 7 件留档在说图里没有的话，而它们的分布不是随机的**：**每一处都在折叠线以下那一截**，
> 或者是 X1 把武学区搬上折叠线之后失效的「唯一/全部」量词。**这不是七次笔误，是一个结构性缺口。**
>
> **④ 病灶可以一句话说清**：**写描述的人描述的是自己摆出来的那个状态，不是画面里实际有的东西** ——
> 而这两者相差整整一屏。RECIPES 开篇那条「文件名必须描述图里实际有什么」**只覆盖了名字那一列**。
>
> **⑤ 于是这一棒交回的不只是一个 flag，是一条可执行的对策**：工具自己把「图里那颗按钮叫什么、
> 在哪个 y 区间」印出来，写描述时**抄那一行**；再加一张 `SCROLL_SHOTS` 表把三条配方与三条断言绑起来。
> **这是 RECIPES.md 第一次有一句描述被一道会红的门钉着。**
>
> **⑥ 而变异钉抓到了我自己一次**：`--scroll-to` 第一版收隐藏节点（`%Rally` 的「勉强起身」
> 在没倒下时 `visible=false` 而 `text` 一直在）⇒ 它会命中一个**画面上不存在的节点**、滚过去、
> 落点校验照过、产出一张「构图正常、请求的那颗按钮不在里面」的图 ——
> **正是我这一棒在查的那个病，被我自己的工具复发了一次。**（M5 是它的回归钉。）

---

## 〇、开工时的账

| 项 | 值 |
|---|---|
| 起跑 HEAD | **`862ed21`**（AK1）。开工时 `git status --porcelain` **为空** |
| 作业中的基线变更 | **无提交**。但作业期间并行棒 **AM1** 在树上落了未提交改动（`battle_log.gd` / `test_world_screen.gd`）—— **我一个字节没碰它们**，收尾 porcelain 里那两行是它的 |
| 引擎 | Godot 4.6.2-stable (official)，AMD Radeon 8060S / OpenGL compat |
| 本棒留在树上的 | 本报告 · `shot_runner.gd` · `test_shot_runner.gd` · `reports/shots/RECIPES.md` · 三张 `reports/shots/an1_*.png` |
| 没碰的 | `tools/**`（porcelain 空）· `docs/**` · `README.md` · `data/**` · `combat_lab/**` · `loot_lab/**` · **`reports/demo/**`** · `world_screen.gd` / `world_screen.tscn` / `main.gd` / `game_state.gd` / `skeleton_screen.gd` · **`battle_log.gd`** · **`test_world_screen.gd`** · `CONTRACT.md` · `STATUS.md` |
| **玩家看得见的字** | **零改动**（`.tscn` 的 `text` 与 `SkeletonBattleLog` 的 const 表都没动）⇒ 按收口 checklist 不必重产 —— **但本棒仍然把 11 张 + 10 帧全重跑了一遍去证明这句话**，见 §五 |
| 变异钉 | **六颗**（M1 / M2 / M3a / M3b / M4 / M5），全部在一次性 `git worktree` 里跑；M2 另跑一次**全量**。已 `remove` + `prune`（`git worktree list` 里没有 `an1_mutwt`） |
| 未做 | 未 commit、未 push；**没重产 `pursuit.gif`**（不在 owns，账见 §五.3）；**没改 README**（`check_docs` 会红在 `[reports]`，§七.3） |

---

# 第一节 · 我核过的路

## 一、A-1：**逐张核 —— 11 张世界屏 + gif 的 7 帧原件**

**量法**：直接读 PNG 的像素（同 AK1 核 R2 那张的做法），不是读代码推。
gif 那一支核的是 `reports/raw/demo_world_decisions/_s00N.png` ——
**它们的 mtime（2026-08-01 08:46）与仓库里那支 gif 逐秒相同，即那支 gif 的原件本身**，
不是我重跑出来的近似物（重跑的那 7 张另有用处，见 §五.2）。

### 1.1 判定表（**7 件有问题 / 5 件干净 / 2 支 gif 没有可证伪的描述**）

分两类，因为它们的成因不同：
- **α = 引用了一句被折叠线切掉的文案**（描述的是我摆出来的状态，不是画面）；
- **β = 「唯一 / 全部 / 只剩两颗」这类量词，在图重产之后变假**（图动了，散文留在原地）。

| # | 留档 | 类 | 描述里那句话 | **图里实际是什么** |
|---|---|---|---|---|
| 1 | `r2_world_exposure_thunder.png` | α | `配上 步龟软甲 …词条 金刚不坏（罩门畏雷）→避雷罡气` | 最后一行是 `卸下 玄武重甲（护身） · 防 26→12 · 速 10→14 · 失去词条 金刚不坏（罩门畏雷）` —— **AK1 已订正，我复核一致** |
| 2 | `x3_world_unscathed_one_medicine.png` | α | 「**新的是「参悟」区**：`参悟 吸魂掌谱` 那颗按钮**亮着**」+「这一张现在是 Q-1 那条通道**唯一的静态图证**」 | 最后一行是被裁一半的 `参悟：已习得 0 门`；**「参悟」区的按钮整个在折叠线以下**。`行囊：2 件` 在图里，是对的 |
| 3 | `z4_world_equip_price.png` | α | 三颗按钮 + 两个组标题（含 `配上 老铁剑 …词条 背水`、`护身：`、`配上 轻竹甲 …`） | 只有 `主手：` + **一颗** `配上 流风刀 · 攻 24→38 · 速 14→15`。「玩家读到 `速 14→13` 之前先读到它」——**`速 14→13` 不在图里** |
| 4 | `z4_world_equip_downgrade.png` | α | 三行：`卸下 流风刀` / `配上 流风刀 · 属性不变` / **`配上 老铁剑 · 攻 38→32 · 速 15→13`** | 只有 `卸下 流风刀（主手） · 攻 38→24 · 速 15→14` 与其下的组标题 `主手：`。**后两行全被切** ⇒ **这条配方整段论证的落点不在它自己的图里** |
| 5 | `x3_world_spent_one_medicine.png` | α+β | 引 `0/120（力竭，无法行动 · **服药方可再行**）`；「四组按钮 disabled，**唯独**服用可按 —— D-13 定的**唯一**出路」 | 图里是 `服药**或勉强起身**方可再行`（X6 改的）；**`勉强起身（…尚可起身 4 次）` 就在第二行、亮着**，`改练 …（在练）` 也亮着 |
| 6 | `x6_world_collapsed_can_rally.png` | β | 「**整屏唯一按得动的按钮**（竹林道/就地搜刮/挑战全 disabled）」 | 那三颗确实全灰，**而 `改练 通用·拳掌刀飞刀（在练）` 亮着**，`返回` 也一直可按 |
| 7 | `world_decisions.gif` 帧 0/1/2/5/6 | α+β | 见下表 | 见下表 |
| — | `x3_world_fresh_no_medicine.png` | ✅ | 四颗候选按钮 + 三句「（需参悟 …）」+ Y1 那一行 + charter 三个动词同屏 | **逐句对得上** |
| — | `x3_world_waste_23.png` | ✅ | `气血 113/120` + `服用 回魄丹 ×1（回气血 30 · 浪费 23）` | **对** |
| — | `q4_world_boss_weakness.png` | ✅ | 「此地」行 · 三个邻居的 `未曾交手` · 石佛崖 · 「强敌身上」 · 挑战 · `元素一击·奔雷破罡（需参悟 雷音拳谱）` · Y1 那条让位规则（武学行整截闭嘴） | **全部对得上，一句不多** |
| — | `w3_world_two_roads_apart.png` | ✅ | 三条路各自的内力供给（`你+6 敌+2~6` / `你+0~6 敌+0~5` / 清河镇不印） | **对** |
| — | `ak1_world_swap_costs_a_perk.png` | ✅ | 最后一行是那颗「卸下」+「另一半不在图里」 | **对**（AK1 自己就把边界写清了） |
| — | `battle.gif` / `pursuit.gif` | — | **本文件从没写过它们的画面内容**（只记帧数/fps/体积/命令） | **无可证伪**；`pursuit` 另有一条账见 §五.3 |

### 1.2 `world_decisions.gif` 那四帧，逐帧

| 帧 | 表里写着 | 帧里最后一行可读内容 | 判 |
|---|---|---|---|
| 0 | 「两把兵器的价签**并排**」+ `配上 老铁剑（主手） · 攻 24→32 · 速 14→13` | `配上 流风刀 · 攻 24→38 · 速 14→15`（**一颗**） | 老铁剑那颗被切 |
| 1 | 「**流风刀那行的价签被改写**成 `攻 32→38 · 速 13→15`」 | `卸下 老铁剑（主手） · … · 失去词条 背水` | 流风刀那一行不在帧里 |
| 2 | 「**老铁剑那行现在写 `攻 38→32 · 速 15→13`**」 | `卸下 流风刀（主手） · 攻 38→24 · 速 15→14` | 老铁剑那一行不在帧里 |
| 5 | 「只剩**两颗**亮着的按钮、**两个价钱**」+ `服用 回魄丹 ×1（回气血 30）` | `卸下 流风刀（主手） …`（半行） | 服用那颗不在帧里；且 `改练` 与那颗 `卸下` 都亮着 |
| 6 | 「按钮**全部**恢复可按」 | —— | `挑战 破庙·金刚尊者` 仍灰（boss 不在脚下） |
| 3 · 4 | 天数/所在/三个去处/`就在此地`/挑战第一次亮 | —— | **✅ 逐句对得上** |

⇒ 那句支撑整支 gif 的话 ——「**第 2 帧与第 1 帧的差别不是排版，是同一颗按钮的价签因为上一步而改写**」
—— **在可见像素里不成立**：两帧之间变的是 `行装：` 汇总行与那颗**卸下**按钮
（老铁剑 → 流风刀，**两颗不同的按钮**），被改写的那颗「配上」在两帧里都在折叠线以下。
**这不是说 gif 拍错了 —— 它拍的状态全对**；错的是描述它的那段文字。

### 1.3 β 那一类的判据不是眼力，是源码

`改练` 按钮是不是真的亮着？——**`world_screen.gd:847-851`：build 按钮只在「未解锁」时
`btn.disabled = true`，从不因力竭而灰。** 装备按钮同理（`:746` 署名 X3 的
「**一颗都不 disabled，哪怕这一步每一项属性都变差**」）。
⇒ 「唯一 / 只剩两颗 / 全部恢复」这三句，**在 X1（2026-08-01）把武学区搬到折叠线以上那天就变假了**，
而那之后这些图重产过两次（X1、Y1），**描述一次都没跟着动**。

### 1.4 一条我没有当成发现的（照实记）

「旧图（配方待补）」那 18 张（`world_wounded` / `wt7a_*` / `wt7b_*` …）**没有描述**，
本文件已经写着「不要直接引用它们去说明当前 UI」⇒ **无可证伪，不入表**。
把它们算进「有问题的留档」会让 7 变成一个更好看的数，**而那是把「没写」当成「写错」**。

---

## 二、A-2：**今天那八个动词是什么，以及加一个滚动动作会不会破 D3**

### 2.1 八个动词（= `shot_runner.STEP_ENTRIES` 的键，逐字）

| 动词 | 它经过的运行时入口（表里右边那一列） |
|---|---|
| `equip` | `LtLootLedger.equip → Reducer.apply` |
| `unequip` | `LtLootLedger.unequip → Reducer.apply` |
| `consume` | `SkeletonMain.consume_deltas → Reducer.apply` |
| `learn` | `LtLootLedger.learn → Reducer.apply` |
| `build` | `SkeletonGameState.set_loadout`（内含 `Reducer.apply`） |
| `rally` | `SkeletonGameState.rally`（内含 `Reducer.apply`） |
| `travel` | `move_to` +（触发即战）`after_battle` |
| `battle` | 本文件的 `after_battle` |

**八个全是结算动作** —— AK1 说的「零个滚动/聚焦动词」**核实无误**（`grep -n "scroll\|focus" shot_runner.gd`
在 HEAD 版本上零命中）。

### 2.2 破不破 D3：**不破，但我不同意「动词」这个词**（这是我与棒书的第一处分歧）

D3 禁的是「**本工具自己拼一份给屏看的 context / 自己装配世界遭遇**」。
滚动**不产生任何 state、不写任何 context 键**，它发生在 `enter(ctx)` + `add_child` **之后** ——
与「下推 / 装配」不在同一层。**棒书的判断（渲染侧动作，不是装配动作）我核过，成立。**

**但同族的两个陷阱是真的**，我在实现里各封死一条：

| 陷阱 | 它会长成什么样 | 本棒的封法 |
|---|---|---|
| **自己算滚到哪** | 写一句 `%Scroll.scroll_vertical = <某个数>` → 那个数随布局悄悄陈旧（**D3 的第二种形状：不是分叉，是落后**），而图看着完全正常 | 调 `ScrollContainer.ensure_control_visible`（`.tscn` 上那个 `follow_focus = true` 内部调的就是它）。**本文件零滚动算术** |
| **自己拼那串字** | 在 `shot_runner` 里复算一遍 `_preview_text` 去找按钮 → 两份抄件会一起停在旧版本上、一起全绿 | 只读屏**自己产出**的 `Button.text` / `Label.text` 做前缀匹配 |

### 2.3 ⚠️ **而它必须不是第 9 个 `--steps` 动词 —— 这一条是我加的，判据可跑**

`STEP_ENTRIES` 那张表的**全部合法性论证**是它自己写着的那句：
「每一项右边都是 `SkeletonGameState` 的动作或 `SkeletonMain` 的 static 入口，**最终都落到
`Reducer.apply`**」。**而滚动一个 state 字段都不写。**

塞进去只能在 `_apply_step` 里写一个 no-op 分支，而**既有的覆盖门
`test_every_registered_step_verb_is_actually_implemented` 会照常全绿** ——
它的断言是 `assert_false(ctx_error(ctx).contains("没实现"))`，**只看有没有落到兜底分支**。
⇒ **那正是「一条门只测到调用点」的形状。**
故 `--scroll-to` 是一个**渲染侧 flag**，与 `--beat` 同层。

---

## 三、A-3：**产品侧有没有现成入口 —— 有，两个，而且其中一个已经有门守着**

| 入口 | 在哪 | 状态 |
|---|---|---|
| `%Scroll.follow_focus = true` | `world_screen.tscn:34` | **已开**，且 `test_world_screen.gd:331-335` 有一条门钉着它（含变异钉说明） |
| `ScrollContainer.ensure_control_visible(Control)` | Godot 内置；**`follow_focus` 内部调的就是它** | 直接可用 |
| `_back.grab_focus()` | `world_screen.gd:254` | 屏自己在 `_ready` 里已经在用焦点这条路（`%Back` 在滚动区**外**，故默认不滚 —— 这正是既有十张图没被滚过的原因） |
| 「后续给本工具加 `--scroll`」 | `skeleton_lab/CONTRACT.md:472` | **契约里早就预留了这个口子**，本棒是去把它兑现 |

⇒ **按棒书 A3 的判据：产品侧已经有，这一棒是接上它，不是发明它。**

### 3.1 我为什么接的是 `ensure_control_visible` 而不是 `grab_focus`（**与 AK1 的建议不同，理由三条**）

AK1 的 STATUS 建议是 `--focus <按钮文案前缀>`（复用 `follow_focus`）。我改成了
`--scroll-to`，**同一条产品通道的下一层**，理由：

1. **`grab_focus` 拍不到 disabled 的按钮**，而世界屏上「玩家此刻按不动、但必须看得见」的按钮
   恰恰是一大类（`服用 …（气血已满）` · `挑战 …`（boss 不在脚下）· 三套未解锁 build）。
   —— 用焦点这条路会让这一整类**留不了档**，而那正是本棒要修的缺口。
2. **`grab_focus` 会把焦点环从 `%Back` 上挪走** ⇒ 图上多一件与「这颗按钮说了什么」无关的装饰。
3. `follow_focus` 内部就是 `ensure_control_visible`，**接哪一层都不是自己发明几何** ——
   而下面这一层少一个「这个控件可不可聚焦」的隐藏分支。

⚠️ **代价照实记**：图上因此**没有任何标记指出「本图是为哪颗按钮截的」**。
本棒的处置是让工具把那一行**印在 stdout 上**，配方里抄它（见 §四.3）。
**这是一个我做的取舍，不是一条中立事实。**

---

# 第二节 · 我改了什么

## 四、B 段：`--scroll-to`

**只改了两个文件**：`shot_runner.gd` 与 `test_shot_runner.gd`。
**没有动 `world_screen.gd` / `main.gd` / 任何 `.tscn`** —— 棒书那条「要动产品代码就照实说并停手」
没有被触发，因为产品侧的入口本来就在（§三）。

### 4.1 语义（一句话）

`--scroll-to <按钮/标签文案前缀>` → 在屏子树里找**当前可见**且 text 以该前缀开头的节点 →
**唯一命中**才继续 → 交给它所在 `ScrollContainer` 的 `ensure_control_visible` → **存盘前量一次落点**。

### 4.2 五条纪律，各自对应一个会静默出图的形状

| 纪律 | 不这么做会产出什么 |
|---|---|
| **0 个命中 → 退出码 4、不产图** | 一张「压根没滚、构图正常」的图 |
| **≥2 个命中 → 退出码 4、不产图** | 一张「滚到了另一颗按钮上、构图正常」的图 |
| **只收 `is_visible_in_tree()` 的节点** | 命中一个**画面上不存在**的隐藏节点（`%Rally`），滚过去、校验照过、出一张正常图 |
| **存盘前量落点，不产图就红** | 滚动哪天不灵了 → 照常出一张「只是没滚到」的图 |
| **`--frames` 必须 > `SCROLL_TO_FRAME`（=3）** | 图在滚动发起之前就存了 → 请求一个字没被消费的正常图 |

**第三条是变异钉之外、实跑第一版时抓到的**：`--scroll-to 勉强起身` 在一个没倒下的局面上
命中了 `%Rally`（`visible = false` 而 `text` 一直在）。
**我这一棒在查的病，被我自己的工具复发了一次。**

### 4.3 一条给「写描述的人」的输出（**这是本棒真正的对策，flag 只是载体**）

```
[shot] --scroll-to 命中：'配上 青锋软剑 · 攻 32→34 · 速 13→14 · 闪 8→11 · 失去词条 背水'
[shot] --scroll-to 落点：'配上 青锋软剑 · 攻 32→34 · 速 13→14 · 闪 8→11 · 失去词条 背水' y=[312, 332]
```

§一 那 7 处的病灶是**「我描述的是我摆出来的那个状态，不是画面里实际有的东西」**。
一个 flag 修不了这个 —— **一行机器读出来的文案可以**：写 RECIPES 时抄它，别抄自己的意图。

### 4.4 三张新截图（**每一张都是 §一 某一处的补图，不是重产**）

| 文件 | 补的是哪一处 | 图里那一行（工具印的） |
|---|---|---|
| `an1_world_swap_costs_a_perk_in_frame.png` | AK1 §五 报的「截不出来」 | `配上 青锋软剑 · 攻 32→34 · 速 13→14 · 闪 8→11 · 失去词条 背水` |
| `an1_world_looted_manual_can_be_learned.png` | §一 表 #2（Q-2 那句「屏上当场多一件能做的事」） | `参悟 吸魂掌谱` |
| `an1_world_same_sword_reads_38_to_32.png` | §一 表 #4（Z4 整条论证的落点） | `配上 老铁剑 · 攻 38→32 · 速 15→13 · 词条 背水` |

指纹与逐字配方在 `reports/shots/RECIPES.md` 的 AN-1 一节。
⚠️ 第三张顺带暴露一处 §一 没算进去的小差：**真按钮上还多一截 `· 词条 背水`**，
Z4 的描述里没有（V2 之后加的）。**我把它记在 RECIPES 的订正框里，没有单独计成第 8 件。**

### 4.5 门（新增 11 条，`test_shot_runner.gd`）

**最要紧的一条是那张 `SCROLL_SHOTS` 表**：三条配方的 argv **与 RECIPES.md 里那三条命令逐字相同**，
配三条断言 —— ① 前缀今天**唯一**命中一个可见节点 · ② 那节点上真的印着这张图要证的那句话 ·
**③ 它今天真的在折叠线以下**。
**③ 不是装饰**：少了它，`--scroll-to` 什么都没做时这道门照样全绿（M3b 实测，§六）。

前提配了一个**绝对锚**（滚动区宽必须正好 `640 − 12 = 628`），理由是 AK1 §六.3 那条教训：
只写「高 > 0 / 差 8px」这类相对前提，**在没排到位的屏上会一起通过**。

---

## 五、既有留档：**逐字节对比（这次是量出来的）**

### 5.1 11 张世界屏 PNG —— **逐条重跑自己的配方，11/11 逐字节相同**

| 文件 | sha256（重跑 == 仓库） |
|---|---|
| `x3_world_fresh_no_medicine.png` | `7d261cf1e37a832fc44a3508a817842d8f2c612afe845899fd18584d6a32360b` |
| `x3_world_spent_one_medicine.png` | `06c71ce1fbba7970072773dd93020606ea06de83e0a39d4933d7d834aa76f3bd` |
| `x3_world_waste_23.png` | `f519f7de3e74ef89b254e2994693a3fd0a11516900e939b2349817d32bf859e0` |
| `x3_world_unscathed_one_medicine.png` | `3a55d4d4fa7b7606752823160c8316413dd7feebcc474992f5c8853053df2ecf` |
| `x6_world_collapsed_can_rally.png` | `1985412c5e798c4c978f302e58cc8f6f1cb33b9de1d282963773292ac519f9a9` |
| `q4_world_boss_weakness.png` | `3cd3030e8dc9b255b9b4f86a5891fbb3435fb5c624273f017861f1ce83be42bf` |
| `r2_world_exposure_thunder.png` | `994ea9b56474420518043f1cf2c1399af705ec0913b39331dc24762b0e5b0f24` |
| `z4_world_equip_price.png` | `9d5280a422e61398301b0eac350097ddb112dfc22c21306b7ed4a132dfa26e59` |
| `z4_world_equip_downgrade.png` | `4ed91d0d2a3a885676169328158e4729f9ff66b17152b17bf5633a9e6523d472` |
| `w3_world_two_roads_apart.png` | `1240cb35473f7bbdc3d0bc636030ef1d312ce79faf2ba290f54c665cc32b73aa` |
| `ak1_world_swap_costs_a_perk.png` | `f7aafec4a8b3c8bc564e548d729ee353738f401e4fcf75daf16fb2a248362963` |

**这一列同时兑现两件事**：① `--scroll-to` 的默认路径一位都没动；
② 这 11 张今天**没有 P2 那种静默漂移**（重跑得出的就是仓库里那张）。

### 5.2 三支 gif —— 比的是**它们自己的原件帧**

原件 = `reports/raw/demo_<名>/_s%03d.png`，mtime 与各自的 gif 逐秒相同。

| gif | 文件 sha256（**未重产，仓库原样**） | 重跑了哪几帧 | 结果 |
|---|---|---|---|
| `world_decisions.gif` | `89756b091e0939950d42f68a0fae4ba1497de997dfdcfdcb1e09adedea530653` | **全部 7 帧**（`--steps` 逐步） | **7/7 逐字节相同** |
| `battle.gif` | `ed40cdac802abec8375396433fd4194038bd86cb961b7d06646a682884db1c93` | `--beat 0` / `--beat 31` | **2/2 逐字节相同** |
| `pursuit.gif` | `9b6e7f1d5b0c1143b1b14e6a4888b7c27814fe936e58858c7293c02f0c3592a7` | `--beat 0` / `--beat 23` | 🔴 **2/2 都不同** |

**三支 gif 的文件字节一位没动**（本棒从未跑过 `make_demo_gif.py`）。

### 5.3 🔴 `pursuit.gif` 已经复现不出来了 —— **归因是跑出来的，不是推的**

| 跑法 | `--beat 0` 的 sha256 |
|---|---|
| 本棒改动后的 `shot_runner.gd` | `47824f7b29fba6a37eb21c20f0fdbc2af089e5153bab86caa8742f091b135ce0` |
| 同一条命令再跑一遍（确定性核） | `47824f7b…`（**逐位相同**） |
| **`git checkout` 回 HEAD 原版的 `shot_runner.gd`** | `47824f7b…`（**与本棒逐位相同**） |
| 仓库里那一帧 `reports/raw/demo_pursuit/_s000.png` | `b2e555a995760b588957d80dc112c71c14a2bf3b7ffce18cc226100535e09f34` |

⇒ **变的不是工具，是内容。** 画面差异逐行可读：今天的第 1 拍多出
`六扇门捕快 的「寻缝诀」发动（回合起）` + `中「甲隙」1 层 / 长驻`，伤害随之改
（`命中 25 → 31` · `盾挡 25 → 30`）。
`git log -S "寻缝诀" -- godot` **只命中一条**：**`246f68f`（Y2，2026-08-01 09:13，combat_lab）**，
而这支 gif 产于 **2026-07-31 12:20** ⇒ **它从 Y2 落地那天起就与自己的配方对不上了。**

**本棒没有重产它**：`reports/demo/**` 不在 AN-1 的 owns 里。账记在 RECIPES 与这里。
（这是 Q-2 那条「指纹史会腐烂而没有门盯着」的**第三次**兑现 —— 前两次是 P2 与 W3。）

---

## 六、变异钉：**六颗 · 双分母 · 红字**

**隔离方式**：`git worktree add --detach <scratchpad>/an1_mutwt HEAD` → **先在 HEAD 原样跑一次**
（拿到改动前的分母）→ 复制本棒两个文件进去 → 再跑一次确认复现本棒基线 → 在里面做全部变异 →
`git worktree remove` + `rm -rf` + `prune`（已核 `git worktree list` 里没有 `an1_mutwt`）。
**主树在整个变异期间零字节变化。**

**分母**（`-gselect=test_shot_runner.gd`）：
**HEAD 原样 80 tests / 234 asserts → 本棒 91 tests / 281 asserts**（+11 条 / +47 断言，全部是我）。

| 钉 | 变异 | 隔离分母 | 红在哪（**我写的红字**） |
|---|---|---|---|
| **M1** | **门**：`scroll_target` 的 `hits.size() > 1` 改成 `> 99`（歧义时取第一个） | **90/91 绿，1 红，278/281** | `[0] expected to equal [-1]: 说不清要哪一颗就一张图都不产` |
| **M2** | **工具**：`scroll_into_view` 里的 `ensure_control_visible` 换成 `pass`（`--scroll-to` 变 no-op） | **90/91 绿，1 红，280/281** | `["--scroll-to 的目标 '配上 青锋软剑 … 失去词条 背水' 没能整个进画面：它在 y=[354, 374]，而滚动区只画 y=[4, 332]（高 328）"] expected to equal [""]` |
| **M3a** | **门自身前提**：`_force_layout` 整个变成 `pass`（完全不排版） | **89/91 绿，2 红，274/281** | 绝对锚：`[64.0] expected to equal [628.0] +/- [0.5]: 前提（绝对锚）：滚动区宽须正好是 640 − 左右 margin 12 = 628，量到 64 说明版没排到位` |
| **🟢 M3b** | **同上，但只排一遍版**（X1 那个 `HFlowContainer` 退化值） | **89/91 绿，2 红，276/281** | **③ 那一条**：`前提：它今天**真的**在折叠线以下（底边 316 vs 滚动区底 332）` |
| **M4** | **产品**：`SkeletonBattleLog.UI["stat_perk_lost"]` 从 `"失去词条 %s"` 改成 `"少了 %s"` | **90/91 绿，1 红，280/281** | `Expected '配上 青锋软剑 · … · 少了 背水' to contain '失去词条'：② 这张图要证的那句话必须真的印在那个节点上` |
| **M5** | **工具**：`texted_controls` 去掉 `is_visible_in_tree()`（= 我自己写的第一版） | **90/91 绿，1 红，280/281** | `隐藏节点不该出现在可滚目标里（它按定义就不在图里）` |

**六颗全部以我写的红字失败，零 Unexpected Errors。**

### 6.1 **M2 是「测被调用者而不是调用点」那一条的实证**

M2 把滚动变成 no-op 之后，**`assert_eq(RUNNER.scroll_into_view(target), "")` 那一条仍然全绿** ——
它只证明「我调用过那个函数」。**红的是落点断言**，而落点是这三张图能不能存在的全部内容。
⇒ AF2 的 M5 那条教训在这里有一个正面用例：**门要断言副作用，不是断言调用发生过。**

### 6.2 ⭐ **M3b 才是这一组里最值钱的一颗，而它抓的是我的前提**

只排**一遍**版时：**绝对锚（628）过、「高 > 0」过** —— 而那颗按钮落在 **y=[296,316] / [312,332]**，
即**折叠线以上**。若我的前提只有 AK1 那两条（`> 0` + 绝对锚），
**这道门会在一个「`--scroll-to` 根本没必要存在」的屏上全绿。**
是 ③（「它今天真的在折叠线以下」）把它红了。
> **一般形式**：**一道「我把 X 挪进画面」的门，必须先证明 X 本来不在画面里。**
> 这与 AB1 那条「凡『A 必须逐位等于 B』的门要配反空转钉」同族。

### 6.3 M3a / M3b 红得对，但**不完全干净**（照实记）

两颗下面都有第二条测试跟着红（`test_scrolling_to_it_actually_puts_it_inside_the_frame` 的
「滚之前它不在画面里」那条前提）。**它们不是两个独立信号，是同一个坏布局的两次回声。**
我没有为了让输出好看去改（把前提写成 early-return 会让这道门在别的变异下静默少测）。
M1 同理：一条测试里 3 个断言红，后两个是「错误串变空了」的回声。

### 6.4 全量分母（M2 一颗，**因为「别并行跑第二个 godot」而只跑一颗**）

```
Scripts 61 · Tests 2343 · Passing 2342 · Failing 1 · Asserts 24481/24482 · Time 242.761s
```
**全量下也只有那一条红，且红字逐字相同。** 其余五颗只有隔离分母 —— **这是一条我打了折的证据**，
理由（棒书那条「别并行跑第二个 godot」+ 全量一次 ~4 分钟）写在这里而不是省略。

### 6.5 我**没有**做的一颗钉，理由照实写

我没有为「7 处描述与图不符」做一道常驻门（那需要 OCR 或一份人工维护的「这张图里有哪些行」清单）。
按 🔺（新增门要先绑一个真实发生过、且影响过**玩家体验**的缺陷类别）：
**这 7 处影响的是读留档的人，不是玩家**。
我能做到、也做了的是**次一级的东西**：`SCROLL_SHOTS` 那张表让**三条新配方的描述**有门钉着。
**既有那 7 处仍然只有订正，没有门。**（这一位写进「下次建议」。）

---

## 七、门与 GUT 的原始输出

**全部读数在 §7.4**（本报告 + RECIPES + 三张 PNG 全部落盘之后重跑的那一次，AA1 那条），
差额归因、`check_docs` 两族的逐条点名、并行撞出来的那 3 条假红的处置，也都在那里。

### 7.4 收尾复跑（**最后一次编辑之后**，AA1 那条）

```
$ python tools/check_gd.py                → 检查 125 个文件,0 个失败                                exit=0
$ python tools/check_rng.py               → 扫描 123 个文件,0 处违规                                exit=0
$ python tools/check_lab_boundary.py      → 扫描 63 个文件,0 处违规                                 exit=0
$ python tools/check_content.py           → 扫描 232 个内容文件,0 处违规,44 处引用因类别无内容跳过   exit=0
$ python tools/check_project.py           → 校验 10 项,0 项不符                                     exit=0
$ python tools/check_status_freshness.py  → 6 个 lab，阈值 2，0 个超标                               exit=0
$ python tools/check_docs.py                                                                        exit=1
  FAIL  [test_total] README.md:297 : 文档写 2332，实测 2343 · 依据 godot/tests/unit/ 的 `func test_` 计数
  FAIL  [reports]    README.md:299 : 文档写 92，实测 93 · 依据 reports/*.md 份数
  FAIL  [test_total] README.md:1089: 文档写 2332，实测 2343
  FAIL  [reports]    README.md:1091: 文档写 92，实测 93
  check_docs: 扫描 6 份文档,4 处数字不一致,0 处门集合不全
  实测：GUT 2343 条 · 门 9 道 · 测试文件 61 个 · ADR 6 份 · 聚合报告 93 份
```

**两族逐条报给 orchestrator（棒书要的，含「红在别的族也一并报」）**：
- **`[reports]` 2 行（92 → 93）**：**+1 全部是本报告**。
- **`[test_total]` 2 行（2332 → 2343）**：**+11 全部是我**，实测依据：
  `git show HEAD:godot/tests/unit/test_shot_runner.gd | grep -c "^func test_"` = **80**，
  现 = **91**；同法量 `test_world_screen.gd` **HEAD 97 / 现 97（delta 0）**
  ⇒ **并行棒 AM1 一条测试函数都没增删**，这一族与它无关。
- **README 不在本棒 owns，我没改。**
- ⚠️ **交回前又跑了一次，`[reports]` 已经从 93 变成 94** —— **那多出来的 1 份是并行棒 AM1 的
  `reports/am1_eleven_line_numbers_were_right_and_the_thinnest_one_was_never_a_gate.md`**
  （它在我跑完之后落盘的，同时还落了 `docs/EXEC_PLAN.md` 与 `skeleton_lab/STATUS.md`）。
  ⇒ **给 orchestrator 的最终口径：`[reports]` 红在 92 → 94，其中 +1 是我、+1 是 AM1；
  `[test_total]` 红在 2332 → 2343，+11 全部是我。** `tools/` 仍为空。

```
$ godot --headless --path godot --import --quit                                exit=0

$ godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
Scripts              61
Tests              2343
Passing Tests      2343
Failing Tests         0
Asserts           24516
Time            233.509s
---- All tests passed! ----                                                    exit=0
```

**⚠️ 这是第二次跑。第一次全量红了 3 条，而那是并行撞的，不是真红 —— 处置照实记（AE2 那条）**：

| | 读数 |
|---|---|
| 第一次全量 | **2340/2343，3 红**，全在 `test_skeleton_main.test_healed_hp_and_the_tombstone_persist_across_instances` 一带，红字是 `<push_error>SaveManager.save: 提交失败（save.tmp.json → save.json）` |
| 当时的机器状态 | `Get-Process` 实测**另有一个不是我的 godot 在跑**（pid 39464，10:46 起、累计 183s CPU）= 并行棒 AM1 |
| 隔离复跑 | `-gselect=test_skeleton_main.gd` → **131/131 全绿** |
| 等它退出后全量复跑 | `Get-Process` 实测 godot **count=0** → 全量 **2343/2343 全绿** |

⇒ **这是棒书那条「并行期间存档/文件系统类的红必须先复跑再当真」的一次真实触发**：
两个 godot 同时往 `user://` 写 `save.tmp.json` → 提交失败。**我没有改任何代码去追它。**

**差额逐条归因（棒书基线 2332 / 2332 / 61 / 24435）—— 全部实测，不是推理**：

| 项 | 基线 → 实测 | 归属 | 依据 |
|---|---|---|---|
| Scripts | 61 → **61** | — | 零新建测试文件 |
| Tests | 2332 → **2343（+11）** | **全部是我** | `test_shot_runner.gd` 隔离 **80 → 91**；`test_world_screen.gd` 隔离 **97 → 97** |
| Asserts | 24435 → **24516（+81）** | **我 +47 · AM1 +34** | `test_shot_runner.gd` 隔离 **234 → 281（+47）**；`test_world_screen.gd` 隔离 **1383（AK1 收尾读数）→ 1417（+34）**。**47 + 34 = 81，与全量差额逐位相符** |
| 红 | 0 → **0** | — | 见上（第一次那 3 条已归因并复跑） |

**六份门自测**（清单以 `ls tools/tests/test_*.py` 为准）：

```
test_check_content  OK   test_check_docs             OK   test_check_lab_boundary  OK
test_drift_partners OK   test_check_status_freshness OK   test_hooks               OK
```

### 7.5 工作树（收尾）

```
$ git status --porcelain tools/                       → （空）
$ git status --porcelain          # ← 交回那一刻；AM1 在我跑完门之后又落了三件
   M docs/EXEC_PLAN.md                            ← **AM1 的，我没碰**
   M godot/labs/skeleton_lab/STATUS.md            ← **AM1 的，我没碰**
   M godot/labs/skeleton_lab/battle_log.gd        ← **AM1 的，我没碰**
   M godot/labs/skeleton_lab/shot_runner.gd       ← 我
   M godot/tests/unit/test_shot_runner.gd         ← 我
   M godot/tests/unit/test_world_screen.gd        ← **AM1 的，我没碰**
   M reports/shots/RECIPES.md                     ← 我
  ?? reports/am1_eleven_line_numbers_were_right_and_the_thinnest_one_was_never_a_gate.md  ← **AM1 的**
  ?? reports/an1_below_the_fold_the_text_kept_talking.md                                  ← 我
  ?? reports/shots/an1_world_looted_manual_can_be_learned.png                             ← 我
  ?? reports/shots/an1_world_same_sword_reads_38_to_32.png                                ← 我
  ?? reports/shots/an1_world_swap_costs_a_perk_in_frame.png                               ← 我
$ git worktree list | grep -c an1_mutwt               → 0（已 remove + prune）
```

⚠️ **顺带记两条与我无关的观察**：
① `git worktree list` 里有并行棒 AM1 的 `<scratchpad>/am1_mutwt`，
以及 AJ2/AK1 都报过的、**别的 session 遗留的** `<scratchpad>/z4_mutwt`（detached `789a13c`）——
**两个我都没碰**。
② 我这份读数是在 AM1 也在改仓库的时候跑的，两边文件不相交（§〇），但**这一句照实记**。

---

## 八、我最该被质疑的几处

1. **🔴 「7 件」这个数是我一双眼睛看出来的，没有任何机器参与判定。**
   我读的是 PNG 像素与 gif 原件帧，判据是「这句话的字在不在画面里」——
   **而「在不在」在被裁掉一半的那一行上是我在裁决**（如 `参悟：已习得 0 门` 只剩上半截，
   我判它「在」；`卸下 流风刀（主手）…` 在帧 5 只剩上半截，我判它「在」）。
   **换一个人可能数出 6 或 8。** 我把逐张的依据全列了（§一），但**这个数没有可复算的判据**。
2. **🔴 我没有核 `battle.gif` / `pursuit.gif` 的中间帧，只核了首尾两拍。**
   battle 的结论「2/2 相同」**不等于 32 帧全同**（虽然同 seed 同遭遇下这是极强的推论）。
   pursuit 那条结论（「不能复现」）**只需要一帧不同就成立**，不受此影响。
3. **🟡 `--scroll-to` 的落点校验只查纵向。**
   `landing_error` 比的是 y 区间。**横向没查** —— 理由是世界屏 `horizontal_scroll_mode = 0`
   （关掉），撑破时是把整条 Margin 顶宽、由视口切（AK1 §二.2 实测），
   **那不是滚动能救的事**，归 AK1 改的那道宽度门管。**但这是我划的边界，不是一条中立事实。**
4. **🟡 我给三张新图选的三条配方，是我挑的三处「最该有图」的。**
   §一 表里 7 件，我补了 3 件（#2 / #4 / AK1 的 #-）。
   **#3（`z4_world_equip_price` 的护身组）与 gif 那四帧我没有补图** ——
   前者与 #4 同型（补一张够说明问题），后者要动 `reports/demo/**`（不在 owns）。
   **「补哪三处」是编辑判断，不是判据。**
5. **🟡 §六.4 只跑了一颗全量。** 其余五颗的「不会连累别人」是**隔离分母 + 变异面很窄**推的，
   不是全量实测的。棒书写的是「全量 + 隔离双分母」，**我打了折并说明了理由**。
6. **🟡 我把 `grab_focus` 换成 `ensure_control_visible`，代价是图上没有「本图为哪颗按钮而截」的标记。**
   我用 stdout 那一行补了，**而 stdout 不进仓库** —— 它只在写配方那一刻存在。
   ⇒ **如果三个月后有人只看图，他仍然不知道该看哪一行。**（下次建议第 3 条。）
7. **🟡 我这份读数是在并行棒 AM1 也在改仓库的时候跑的。**
   我的两个文件与它的两个文件不相交，六颗钉全在隔离 worktree 里跑；
   **但最终全量 GUT 是在主树跑的，而主树此刻带着 AM1 的未提交改动。**
   §7.4 的读数因此**不是「只有我一个人的改动」的读数** —— 差额归因见 §7.1 最后一行。

---

## 九、我丢掉过哪个更好看的读数、为什么丢

1. **丢掉的是「留档体系有洞，十张世界屏全不可信」这个更重的说法。**
   实测 **11 张里 5 张逐句干净**（`x3_world_fresh_no_medicine` / `x3_world_waste_23` /
   `q4_world_boss_weakness` / `w3_world_two_roads_apart` / `ak1_world_swap_costs_a_perk`），
   **而 `q4` 那张连 Y1 那条「让位规则」的负向断言都对得上**。
   把 7 说成「全部」是把一半说成全部 —— **同 AK1 §九.3 丢掉的那个说法，同一个形状。**
2. **丢掉的是「`pursuit.gif` 对不上 = 我的改动出事了」这个第一反应。**
   第一次比对出 DIFF 时，最省事的解释是「我改坏了什么」。
   **两条命令就否掉了它**（同参数复跑一次确定性 + `git checkout` 回 HEAD 再跑一次），
   而**如果我没跑第二条，我会把一条别人的账记在自己头上，或者更糟：改一堆代码去追一个不存在的 bug。**
   ⇒ 棒书那条「并行期间的红先复跑再当真」这一次真的被触发了，**而它救的不是时间，是归因。**
3. **丢掉的是「我加了一个门，所以这一类错以后不会再发生」。**
   `SCROLL_SHOTS` 只钉**三条新配方**。**既有那 7 处只有订正，没有门。**
   一句散文与一张会被重产的图之间**今天仍然没有任何自动关系**。
4. **丢掉的是把 `x3_world_spent_one_medicine` 那处算成「两件」。**
   它同时有 α（引了一句已被 X6 改掉的 hp 行）与 β（「唯独…可按」）。
   按「件」计我算 1，**按「句」计是 2** —— 我选了对我不利的那种计法并写明口径。
5. **丢掉的是「加了 `--scroll-to` 就等于折叠线以下的东西都留得了档」。**
   它一次只滚**一个**目标。`z4_world_equip_price` 那种「三颗按钮 + 两个组标题都想要」的场面，
   **一张图仍然装不下** —— 滚到最后一颗时前面那颗又出画面了。
   **这个 flag 买的是「某一句话可以被留档」，不是「那一区可以被留档」。**
6. **丢掉的是「隐藏节点那个洞是设计时想到的」。** 它是实跑第一版的报错清单里
   `'勉强起身'` 那一行让我看见的 —— **写在 §四.2 与源码注释里，而不是说成先见之明。**

---

# 第三节 · 我认为该做的事

> 每一条要么带可跑判据、要么显式标「（未量）」——**标记写在句子里面。**

## 十、下一棒该做的四条

1. **🔴 `reports/demo/pursuit.gif` 要么重产、要么在 RECIPES 里降级成「历史素材」。**
   **判据（可跑，两条命令）**：
   `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen battle --seed 1 --beat 0 --world-encounter enc.qinghe.six_doors_pursuit --out <tmp>.png`
   → 与 `reports/raw/demo_pursuit/_s000.png` 比 sha256。**不同 = 它仍然复现不出来。**
   重产命令：`python tools/make_demo_gif.py --demo pursuit --verify`（24 次 shot_runner，约 3 分钟）。
   ⚠️ **归因已经查完（`246f68f` Y2 的「寻缝诀/甲隙」），别再查一遍。**
   ⚠️ 它要动 `reports/demo/**`，**排 owns 时把 `reports/raw/demo_*/` 一起排进去**（重产会重写那批原件帧）。
2. **🟡 给「一句描述与一张图」之间加一条**能红的关系，**而现在有一条便宜的做法了**：
   把 `--scroll-to` 印出来的那一行**写进 RECIPES 的「图里是什么」一列并加引号**，
   然后让一道门去跑那条配方、比对引号里的串。
   **判据（可跑）**：对 `SCROLL_SHOTS` 那三条已经成立（本棒实现的就是这个形状）；
   把它推广到既有 11 条配方需要先给每条配方声明「这张图里该有哪几行」。
   ⚠️ **先算成本**：那等于给每张图维护一份行清单，而清单本身也会腐烂 ——
   **（未量）我没有估过这份清单的维护成本，也没有找到一个不需要人工清单的判据。**
3. **🟡 图上没有「本图为哪颗按钮而截」的标记，考虑加一个 `--mark`。**
   **判据（可跑）**：给 `--scroll-to` 命中的那个 Control 加一层 `theme_override` 边框或
   调 `grab_focus()`（焦点环在本仓主题下是可见的 —— `返回` 在既有每一张图上都带白框，那就是它）。
   ⚠️ **`grab_focus` 拍不到 disabled 按钮**（§三.1），故这两条路不能互相替代。
   ⚠️ 加它会**改变新图的像素**，但**不改变任何既有图**（默认路径不变）。
4. **⚫ 一条不该做的**：不要把 `--scroll-to` 做成第 9 个 `--steps` 动词。
   判据在 §二.3：`STEP_ENTRIES` 那张表的合法性论证是「每一项落到 `Reducer.apply`」，
   而滚动一个 state 字段都不写；**塞进去之后既有的覆盖门会照常全绿。**

---

## 十一、你不同意我哪几条（棒书）

1. **🟡 棒书说「加一个『滚动到某处』的**动词**」，而在本仓「动词」有确切所指
   （`STEP_ENTRIES` 的键），照字面做会破那张表自己的论证。**
   棒书同时写了「D3 禁的是自己拼 context；滚动是渲染侧动作 —— **但这是我的判断，你要自己核并可以推翻**」。
   **我核了，那一半是对的**（§二.2）；**我推翻的是「动词」这个位置**（§二.3）。
   → **一般形式（我认为该进棒书）**：**派棒时点名一个既有结构里的词（「动词」「区」「键」），
   要么写明是不是那个结构里的那个词，要么换一个中性词。**
   这与本会记过的「作用域在传递中丢掉」同族，只是丢的是**词的所指**。
2. **🟡 棒书的 A-1 写「AK1 找到 1 处，别默认只有 1 处」，这条提醒是对的且必要 ——
   但它把分母定成了「`reports/shots/` 下每一张世界屏 PNG 与那三支 gif」，而那个分母含两类
   **本来就无可证伪**的东西。**
   ① `battle.gif` / `pursuit.gif` **本文件从没写过它们的画面内容**；
   ② 「旧图（配方待补）」那 18 张**没有描述**。
   把它们算进分母会让「7/14」变成一个看起来更小的比例，或者诱人去把「没写」当成「写错」。
   → **建议**：**「有没有说错」这类审计，分母是「写过的断言条数」，不是「文件数」。**
   本棒的口径写在 §一.4。
3. **🟡 棒书的硬判据「既有 10 张世界屏 PNG 与 3 支 gif 必须逐字节不变」，
   字面上只要「不去碰它们」就自动成立 —— 而那什么都不证明。**
   我把它做成了**能失败的形式**：逐条**重跑配方**再比 sha256（11/11 + 7/7 + 2/2 + 2/2）。
   **而正因为做成了这个形式，才顺带查出 `pursuit.gif` 早就复现不出来了** ——
   一条「不去碰就成立」的判据**永远查不出这件事**。
   → **建议**：**凡「产物必须不变」的判据，写成「重跑它自己的配方，逐字节相同」。**
4. **🟡 棒书列的 owns 里有 `reports/shots/**`，而 `RECIPES.md` 明写「`reports/demo/` 的演示 gif
   也归本文件记账」** ⇒ **「记 gif 的账」在 owns 里，「重产 gif」不在。**
   本棒按这个边界做（记了 `pursuit.gif` 的账、没重产它），**但这条边界是我判的，不是棒书写的**。
   → 同 Y1 报过的那处（它判断相反、重产了并报备）。**建议棒书对 `reports/demo/**` 明确表态。**
5. **同意且照做**：`tools/**` 零字节（porcelain 空）· `docs/**` / `README.md` / `data/**` /
   `combat_lab/**` / `loot_lab/**` / `world_screen.gd` / `main.gd` / `game_state.gd` /
   **`battle_log.gd`** / **`test_world_screen.gd`**（AM1 的那两件）零字节 · 未 commit 未 push ·
   **只改 `shot_runner.gd` 与它的测试**（没要动产品代码，故那条停手条款未触发）·
   **既有留档逐字节不变并给出 sha256 对比** · **新增截图有配方** ·
   **gif 指纹两个数各自标名**（文件 sha / 逐帧原件比对，§五.2）· 截图**不加 `--headless`** ·
   变异钉全量+隔离双分母、在一次性 worktree 里跑（全量只跑一颗并说明理由，§六.4）·
   **一条门必须活过它自己要抓的那个变异**（六颗全部以我写的红字失败，零 Unexpected）·
   **红得对 ≠ 红得干净**（§六.3 照实记了回声）·
   **钉第一次全绿先怀疑门测的是调用点**（M2 正是这条的实证，§六.1）·
   **量布局的门先断言容器高 > 0 并配绝对锚**（照做了，**而 M3b 证明这两条仍然不够，我据此加了 ③**）·
   **并行期间的红先复跑再当真**（`pursuit.gif` 那处触发了，救的是归因，§九.2）·
   **「（未量）」写在句子里面**（§十.2）· `check_docs` 点名报给你、**没改 README** ·
   交回分「我核过的路」与「我认为该做的事」两节。
