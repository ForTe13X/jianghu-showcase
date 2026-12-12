extends SceneTree
## `--shot`：把 skeleton 的一屏渲染成 PNG（W1 前置工具）。SceneTree 驱动脚本（非测试、非 core——
## 一次性 headless 编排器，同 combat_lab 的 sim_runner 惯例：置于 lab 下、受 check_gd/check_rng 双门覆盖）。
##
## **为什么存在**：W1 的验收标准「色块回放能否看出打法差异」是纯肉眼判定。没有可复算的截图，那个证伪
## 结论既留不了档、也回归不了。W0 三棒每一棒的版面缺陷（W0-b「命中 0」+被动错位、W0-c 流程）都只有
## 眼睛发现得了 —— 这工具把「跑一次真窗口截图」从一次性脚本变成可提交、可复算、可挂 CI 的命令。
##
## **必须真窗口，不能 --headless**：headless 无 framebuffer，`get_texture().get_image()` 截不到东西。
## 故本工具跑一个真窗口约 20 帧后截图退出（窗口一闪即走）。**要求有显示器** —— 它服务本地视觉验证/留档，
## 无头 CI 跑不了（截图本就是显示层的事）。
##
## 跑法（注意：**无 --headless**；`--` 后为用户参数，走 OS.get_cmdline_user_args）：
##   godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- \
##     --screen <menu|battle|world|journey|qinghe_town> --out <abs.png> [--seed N] [--encounter <名>] [--has-save] [--frames N]
##     [--audio-out <abs.wav>]  # opt-in Master-bus WAV capture; absent = unchanged screenshot path
##     [--scroll-to <按钮/标签文案前缀>] [--preview-build <loadout_id>]
##
##   --screen     必填，menu / battle / world（权威 = SkeletonScreen.SCREEN_IDS —— 这里**不另立第二份
##                名单**，故新增屏后 `--screen` 自动认它，本行文字只是抄写，以 SCREEN_IDS 为准）。
##   --out        必填，绝对路径，须 .png 结尾。
##   --seed       **本局的 run seed**（非负，默认 1 = `BASE_SEED`）。**D-17c 起口径与运行时合并**：
##                注入的 state 走 `SkeletonGameState.new_game(seed)`，于是它同时是**世界流的根**
##                （`--after-move` 的出行掷骰）**与首战的种子**（`next_seed`，`--after-battle` 打的那一场），
##                与运行时按「新游戏」时 `_fresh_run_seed()` 注入一个时钟值所发生的事逐行相同。
##                对 `--encounter <文件>` 那条固定模板路径它仍直接就是**那一场的战斗种子**
##                （同 seed+遭遇 → 逐位一致的战报，combat 不变量① → 同一张图）。
##                **D-17c 之前它只喂世界流**，于是 `--seed 6 --after-battle X` 摆出来的是一份
##                「世界 6 + 首战 1」的**嵌合体** —— 运行时产不出来的状态，正是本工具反复在封的那类产物。
##   --encounter  battle：遭遇名（data/encounters/<名>.json）。= `--scenario` 状态注入：W1 靠它对同一屏
##                注入五种打法（naive/control/盾系/dot/玻璃大炮）逐一截图对比，故**不**注入 GameState 玩家
##                （模板 units[] 内嵌的那五份 build 正是被测对象）。**不给它** = 截运行时的「菜单战斗」
##                （`SkeletonMain.menu_battle_setup`：duel_rival 模板 + 新游戏玩家 + 装备投影）。
##   --world-encounter  battle：WT7b 出行遭遇装配路径——给一个 `enc.*` 触发器 ID（如
##                enc.qinghe.bamboo_ambush），走真实 SkeletonWorldEncounter.build_setup（解析 enc →
##                encounter 模板 → 用 new_game 玩家状态装配），截下那场出行触发的战斗。与 --encounter 互斥。
##   --has-save   menu：让「继续」按钮出现（默认不出现）。
##   --after-move world/battle：WT7a 状态注入——注入一份 `new_game(--seed)` 起点 state，再经
##                `SkeletonGameState.move_to` 移动到给定 tile id 后的结果（世界 RngService 的根取
##                `SkeletonGameState.run_seed(state)`，即那一局自己的种子，同运行时 `_get_world_rng()`）。
##                不传 = 停在出生 tile 的起点状态。用于对比「移动前/后」两张截图证明天数推进 + 可见度雾提升。
##                journey 也可消费该 flag；配 `--journey-target <tile_id>` 可复现移动后从当前位置启程的
##                中途屏与改道活动。target 仍经 Main 的 live `journey_context` 验证，工具不自造报价。
##   --after-battle world/battle（D-5）：给一个 `enc.*` 触发器 ID，**真打一场**并把战果落进注入的 state
##                （hp / 胜负连败 / defeated / 追捕回写 / next_seed / **战利品（Q-2）** 全部照运行时落）。**没有它，
##                「带伤」与「力竭」这两个世界屏状态一张都截不出来** —— D-2 起 hp 跨场持久、D-13 起
##                力竭会禁掉四组按钮并给出两档死局文案，而在此之前 `shot_runner` 手上只有满血的
##                `new_game()`。**注入走运行时同一条路**（`world_battle_setup` → `battle_context` 那唯一
##                一次 resolve → `ClLawSim.resolve_pursuit` → `advance_after_battle`），不手搓 hp。
##                战斗种子 = 注入 state 的 `next_seed`（同运行时）—— **D-17c 起它的起点就是 `--seed`**
##                （`new_game(seed)` 播的），故换 `--seed` 换的是整整一局而不只是「什么时候撞上」。
##   --owned      world/battle（D3）：逗号分隔的 `item.*` 列表，预置进行囊（经真实 `LtLootLedger.grant` →
##                `Reducer.apply`）。**没有它，世界屏的「行装」区永远只能截到空背包**——搜刮是掷骰的，
##                截图工具不该靠碰运气摆出「背包里有东西」这个状态。
##   --equip      world/battle（D3）：逗号分隔的 `item.*` 列表，预置为已装备（槽位取物品自己的
##                `equip_slot`，同运行时「屏不指定槽」的纪律）。**蕴含 --owned**（ledger 对「未持有就装备」
##                是 fail-loud），故 `--equip x` 单独可用。battle 屏也吃它：装备经 `LtBuildAssembler.augment`
##                投影进那一场，截出来的战报反映装备后的战斗。
##   --learn      world/battle（D-5）：逗号分隔的 `item.manual.*` 列表，预置为**已参悟**（经真实
##                `LtLootLedger.learn` → `Reducer.apply`，写进 `inventory.learned_skills`）。**蕴含 --owned**
##                （ledger 对「未持有就参悟」是 fail-loud），故 `--learn x` 单独可用。**没有它，G1 那条
##                「秘籍 → 参悟 → 解锁 build」的核心机制只能截到前半截** —— `learned_skills` 在
##                `new_game()` 里恒为空，于是「武学」区的三套非起手 build 永远是 disabled 的
##                「需参悟 XX」，「解锁之后」那一半摆不出来。参悟**不消耗**秘籍（v1 惰性台账），故
##                同一本秘籍在「参悟前」那张图里出现在「参悟」区、在「参悟后」那张图里从该区消失、
##                而「武学」区对应的按钮由 disabled 变可点 —— 一对图即是 G1 的机制本身。
##   --steps      world/battle（**W1-gif，2026-07-30**）：逗号分隔的**有序动作脚本**，每一项 = 玩家在世界屏上
##                按下的一颗按钮（`verb[:arg]`，动词表见 `STEP_ENTRIES`）。排在上面所有预置参数之后跑。
##                **为什么需要它而不是再加几个 `--after-xxx`**：上面那些 flag 是**无序的一次性预置**，
##                摆得出「某一个状态」，摆不出「一串状态」——而演示 gif 要的恰恰是后者（*同一颗按钮的价签
##                在上一步之后变成了什么*）。`--steps a` / `--steps a,b` / `--steps a,b,c` 三次调用产出的
##                三张图，就是一条可复算的决定链，且第 k+1 张的前缀必然复现第 k 张（确定性的直接推论）。
##                **每个动词都走运行时那条真实入口**（`STEP_ENTRIES` 的值就是它经过的那条路），
##                **本文件不写一个 state 字段**——这是 D3 纪律对「走一步」这件事的唯一合法形状。
##                任何一步没走成（id 拼错 / ledger 拒绝 / 力竭 / 未解锁）→ 记 error → exit 3、不产图。
##   --scroll-to  world（**AN1，2026-08-02**）：一段**按钮/标签文案前缀**，把命中的那个节点滚进视口再截图。
##                **为什么需要它**：世界屏内容恒高于可视区（新游戏 488px / 满目录 1204px，而滚动区只画
##                328px），于是**折叠线（y=332）以下的东西一张都留不了档**——而那不是边角料：
##                「同槽换一件」那颗 `配上 X · … · 失去词条 Y` 的按钮**在任何行囊下都至少低 22px**
##                （AK1 实测的构造下界），「参悟」整区、行装区第二颗起的每一颗按钮，也都在下面。
##                **它有过真实后果**：AN1 逐张核了 `reports/shots/` 的 11 张世界屏 + 那支世界 gif 的 7 帧，
##                **7 件留档的描述里写着图里其实没有的句子**，无一例外全在折叠线以下那一截
##                （逐条账在 `reports/an1_*.md` 与 `reports/shots/RECIPES.md`）。
##                目标唯一命中才截图：0 个命中或 ≥2 个命中都 fail-loud、不产图（见 `scroll_target`）。
##   --preview-build world（R10-08）：按 loadout id 打开真实世界屏的 build 查看按钮，再截同一产品 modal。
##                只做查看，不改 state、不发 Apply；可与 `--scroll-to 属性证据` 组合滚 modal 内层。
##                未知/重复 id fail-loud、不产图。
##   --frames     渲染多少帧后截图（默认 20；战报是 RichTextLabel，需几帧布局）。
##   --beat       battle：W1 色块回放的确定性快照——跳过真时序 Timer 播放，直接把 beats[0..N] 应用完并
##                摆上第 N 个 beat 的飘字（不淡出）截图。不必猜 --frames 对应几个 beat；不传 = 原有真
##                时序播放（`--frames` 决定截到播放的第几帧）。
##
## **装配失败 = 非 0 退出 + 不产图（G5，2026-07-26）**：本工具此前在 `--world-encounter` 装配失败时
## **保留默认 context** → 战斗屏回落到它自己的默认遭遇（duel_rival）→ **照常出图、照常 quit(0)**。
## 于是请求「六扇门追捕」拿到的是一张**构图正常、内容完整、但其实是竞争者对决**的图。这是最难发现的一类
## 错——图本身毫无异常，而截图正是 README 与 reports/ 的证据来源。同类静默面一并封死（见 `context_for`
## 与 `SCREEN_FLAGS`）：遭遇文件不存在 / tile 走不到 / item id 不在目录 / ledger 拒绝装备 / 参数给错屏。
## **纪律：这类工具宁可一张图都不产，也不能产一张与请求无关却看不出问题的图。**
## 退出码：0 = 出图；2 = 参数错（含参数给错屏）；**3 = 装配失败（未产图）**；
## **4 = `--scroll-to` 够不着（未产图）**；1 = 出图阶段 IO 失败。
##
## **截图是给人看/留档的，不是跨机 golden**：GPU 字形栅格化跨驱动可能有亚像素差异，故不做跨机像素对比
## （符合 ADR-0002 §5：精确 golden 只保护确定性冻结层，视觉归人判）。同机同参应得同图。
##
## **只渲染单屏、不驱动 Main 路由**：instantiate 目标屏 → enter(注入 context) → add_child → 截图。
## 这正是「状态注入 hook」—— 直接把任意状态摆上屏截下来，不必把游戏导航到那个状态。屏是自包含 Control
## （SkeletonScreen extends Control，满锚点铺满视口），单独挂 root 即渲染；截图不需要 Main 的信号接线。
##
## **但下推的 context 必须与运行时逐键同源（D3，2026-07-26）**：不驱动 Main 路由 ≠ 自己另写一份下推。
## 本工具此前正是自己拼 context 的——world 分支只给 `{state}`，而世界屏经 S1/S2/S3 之后需要 5 类 Main
## 下推的数据（`crimes` / `equippables` + `equipped_rows` / `builds` / `boss`），于是**所有世界屏截图里
## 那几个区全是空的**（2026-07-25 实测：「武学」「作恶」标题下方无按钮、「强敌」整行不显示、「行装：」后
## 面空白），三张图因此删除不入库。同一个病的另一面在装配侧：`--world-encounter` 用 new_game 的默认 kill
## loadout 打追捕，而 Main 对追捕遭遇会换 `PURSUIT_PLAYER_LOADOUT`（`5d2a84d` 修「追捕必被擒」那一棒）
## —— 截出来的是**修复之前**的行为，是误导性素材（那支 pursuit gif 也已删除）。
## 现在两侧都只经 `SkeletonMain.world_context` / `world_battle_setup` / `menu_battle_setup` /
## `battle_context` 这四个共用静态入口（见 main.gd「共用下推构造」段），**本文件不再有第二份下推/装配
## 逻辑**。教训写在这里给后来者：**任何「留档/对比」类工具，只要它自己拼一份给产品代码看的输入，就会分叉。**
##
## **D3 的第二种形状：不是分叉，是落后（Q-2，2026-07-31）。** 上面那两次都是「工具自己拼了一份输入」；
## 第三次不是 —— **运行时长出了一条新通道（Q-1 的战后搜身：打赢一场出行遭遇 → 掷既有掉表 → 进行囊），
## 而本工具没跟上**。产出的东西完全同型：`--after-battle` 截出来的行囊**比真实游戏少一份战利品**，
## 而图看着毫无异常。**两者的判据因此要合成一句**：留档工具与运行时的那条路，不但不许各写一份，
## **还必须一起长** —— 「工具没有自己拼输入」只挡住了前一半。
## 这一次的接法与纪律原文一致：不在本文件写一条掉落规则，`after_battle` 走
## `SkeletonGameState.battle_spoils`（`BATTLE_SPOILS` → `LtLootSystem.roll`（loot 流）→
## `LtLootLedger.grant` → `Reducer.apply`），目录由调用方一路传进来（见 `STEP_ENTRIES` 那段
## 「共用函数不许自己去 load」）。**代价照实记**：战利品要掷 `loot` 流，故接上之后同一条配方的
## 产物会变（`reports/shots/RECIPES.md` 逐张记了账）。
##
## **D-10 追加**：`battle_context` 现在把 report 一起装进去（战斗屏不再自己 resolve），故本工具的三条
## 战斗分支都必须先拿到一份 `EncounterSetup` 再交给它 —— 「下推一个 seed 让屏自己跑」那条路没有了。
##
## **`--scroll-to` 为什么不破 D3，以及它为什么不是第 9 个 `--steps` 动词（AN1，2026-08-02）**：
## D3 禁的是「本工具自己拼一份给屏看的 context / 自己装配世界遭遇」。滚动**不产生任何 state、不写任何
## context 键**，它发生在 `enter(ctx)` + `add_child` **之后**，只改视口位置 —— 与「下推/装配」不同层。
## 但同族的两个陷阱是真的，故实现上各封死一条：
##   ① **不许自己算滚到哪**。若本文件写一句 `%Scroll.scroll_vertical = <某个数>`，那个数会随布局悄悄
##      陈旧（= D3 的第二种形状：不是分叉，是落后），而图看着完全正常。故这里调的是 **ScrollContainer
##      自己的 `ensure_control_visible`** —— `world_screen.tscn` 上那个 `follow_focus = true`
##      （`test_world_screen` 有一条门守着它）内部调的就是它，几何全由产品侧按当帧 rect 算，
##      **本文件一行滚动算术都没有**。
##   ② **不许自己拼那串字**。目标靠**屏自己产出的 `Button.text` / `Label.text` 前缀**匹配，本文件
##      不复算一次 `_preview_text`。复算一份就是 D3 病灶本身（两份抄件会一起停在旧版本上、一起全绿）。
## **它刻意不进 `STEP_ENTRIES`**：那张表的全部合法性论证是「每一项右边都是一条落到 `Reducer.apply`
## 的运行时入口」，而滚动一个 state 字段都不写。塞进去只能在 `_apply_step` 里写一个 no-op 分支，
## 而 `test_every_registered_step_verb_is_actually_implemented` 那条覆盖门**照样全绿**
## （它只看有没有落到兜底分支）—— 那正是「门测的是调用点、不是被调用者」的形状。
## 故它是一个**渲染侧 flag**，与 `--beat` 同层；`--steps` 那一串仍然只装「玩家按下的按钮」。
##
## **它自带一条落点校验，而那不是洁癖**：`ensure_control_visible` 哪天不灵了（follow_focus 被关、
## 目标比视口还高、帧数不够排版没落地），表现是**照常出一张构图正常、只是没滚到的图** —— G5 反复在杀的
## 那个形状，而这一次没有人会去逐像素核对。故存盘前那一刻要量一次目标在不在画面里，不在就退出码 4、不产图。

const ENCOUNTERS_DIR := "res://labs/combat_lab/data/encounters/"
const DEFAULT_FRAMES := 20
const RichInventory = preload("res://labs/loot_lab/inventory_v2.gd")
const RichCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")

## `context_for` 的失败哨兵键：值非空 = 这次请求装配不出来，`_initialize` 据此**非 0 退出且不产图**。
## 走返回值而不是 push_error+null：`context_for` 是纯逻辑（可单测、无 SceneTree），把「失败原因」当数据
## 返回，才能在单测里直接断言那句话说清了是哪个 id 失败——而不是靠 GUT 消费 push_error 间接验证。
## **哨兵键不会与任何屏的真 context 键相撞**（menu={has_save} / battle={seed,encounter|setup,…} /
## world=`SkeletonMain.world_context` 的键集），`test_shot_runner` 有一条门钉住这件事。
const CONTEXT_ERROR := "error"

## 装配失败的退出码（区别于参数错 2 与出图阶段 IO 失败 1，让批量脚本能分辨「没这张图」的原因）。
const EXIT_ASSEMBLY_FAILED := 3

## `--scroll-to` 够不着目标的退出码。**为什么不复用 3**（理由同 3 当初为什么不复用 2）：
## 3 的修法是「查你的 enc / tile / item id」，4 的修法是「查你给的那串按钮文案，或者这一屏根本没那颗按钮」
## —— 两件完全不同的事，批量脚本要分得开。
const EXIT_SCROLL_FAILED := 4

## `--preview-build` 找不到唯一真实查看入口，或入口没有打开产品 modal。
const EXIT_PREVIEW_FAILED := 5

## `--scroll-to` 在第几帧执行。`_ready` 在首帧跑、容器排版落在帧尾，故第 3 帧时几何已是最终值。
## **它不是「滚完就截」**：`ensure_control_visible` 只写滚动值，子节点 rect 要到下一次排版才更新，
## 故截图仍等到第 `--frames` 帧，而**落点校验放在存盘前那一刻** —— 校验的是「我正要存的这一帧里它在不在」，
## 不是「我刚才请求过一次滚动」。这也是为什么 `--scroll-to` 要求 `--frames > 3`（见 `_scroll_to_error`）。
const SCROLL_TO_FRAME := 3
const PREVIEW_SCROLL_FRAME := SCROLL_TO_FRAME + 1

## 每屏真正**消费**的注入参数（`--out`/`--frames`/`--help` 全屏通用，不入表）。
## **为什么要有这张表**：给错屏的参数此前被静默丢弃——`--screen menu --after-move X` 照样产一张正常的
## 菜单图、`--screen battle --encounter duel_rival --equip <剑>` 产的是一张**没穿那把剑**的正常战斗图。
## 这与「装配失败静默回落」是同一类错（图看着完全正常，却与请求无关），故一律 fail-loud 挡在渲染前。
## 表里是 flag 字面量而非 spec 键：报错要能把用户**原样敲的那个词**回显给他。
const SCREEN_FLAGS := {
	SkeletonScreen.MENU: ["--has-save"],
	SkeletonScreen.BATTLE: ["--seed", "--encounter", "--world-encounter", "--beat", "--after-move",
		"--after-battle", "--owned", "--equip", "--learn", "--steps"],
	# **`--scroll-to` 只登记给 world**，而这不是随手划的范围：全 lab **只有世界屏有 ScrollContainer**
	# （`test_shot_runner.test_scroll_to_is_registered_for_the_only_screen_that_can_scroll` 拿三份 .tscn
	# 实测这件事，不是抄这行注释）。给菜单/战斗屏它只会产一张「构图正常、滚动请求没人消费」的图。
	SkeletonScreen.WORLD: ["--seed", "--after-move", "--after-battle", "--owned", "--equip", "--learn",
		"--steps", "--scroll-to", "--preview-build"],
	SkeletonScreen.JOURNEY: ["--seed", "--after-move", "--journey-target"],
	SkeletonScreen.TOWN: ["--seed"],
	SkeletonScreen.ENCOUNTER: ["--seed", "--after-move", "--steps", "--encounter-walk", "--encounter-patrol"],
	# No CLI injection establishes a durable indoor visit; context_for refuses before rendering.
	SkeletonScreen.ESCORT_LEDGER: [],
	# Companion admission also requires the actual saved assignment and visit.
	SkeletonScreen.MASS_GRAVE_COMPANION: [],
}

## battle 屏上「只有走 `--world-encounter` 装配路径才生效」的那几个状态注入参数。普通 `--encounter <文件>`
## 是 combat 的**固定模板**（units[] 内嵌玩家快照，`battle_screen` 直接 from_json_string 打），移动/行囊/
## 装备一个字都进不去那份 setup —— 给了也只是产一张没有它们的正常图。
const BATTLE_INJECTION_FLAGS := ["--after-move", "--after-battle", "--owned", "--equip", "--learn",
	"--steps"]

## `--steps` 的动词表：**动词 → 它经过的那条运行时入口**（值是给人读的，逻辑在 `_apply_step` 的 match；
## 两者漂了由 `_apply_step` 末尾那条 fail-loud 与 `test_shot_runner` 的覆盖门一起报）。
##
## **这张表就是「走一步」这件事的全部合法性论证**：每一项右边都是 `SkeletonGameState` 的动作或
## `SkeletonMain` 的 static 入口，最终都落到 `Reducer.apply` —— 与运行时那颗按钮按下去发生的事同一条路。
## 少了任何一项右边的东西（自己写 `state.player.stats.hp = 0` 之类）就是 D3 病灶的复发。
##
## **`travel` 是一颗按钮而不是两颗**：运行时 `_on_move_requested` 是「移动 →（触发了遭遇就）打那一场」，
## 两件事同一次点击。若这里只做移动、再让配方自己接一条 `battle:<enc>`，配方就得**自己声明**那一格
## 会触发哪一场 —— 一旦内容/掷骰变了，产出的是「移动到 A、却打了 B 那一场」的嵌合体（G5 要杀的形状，
## 而且这一张看起来完全正常）。故让触发的那一场由 `move_to` 的返回值决定，配方无从指定。
##
## **`scavenge` / `crime` 刻意不在表里**（诚实记账）：`crime` 要 `load_crime_defs()` 才结算得动，
## 而本函数链没带那份目录。要加就把它一路传进来，不是在这里偷偷 load（「共用函数不许自己去 load」
## 是 `SkeletonMain` 那段下推纪律的原话）。行囊要有东西走 `--owned`。
## ⚠ **`scavenge` 缺的那份目录已经不缺了**（Q-2）：战利品把 `load_loot_tables()` 一路带进了本函数链，
## 于是上一句对它已经是陈旧事实。**本棒仍然没加这个动词** —— 加动词是 gif 表达力的事，
## 不是本棒要修的那个病（工具落后于运行时），记在 skeleton_lab/STATUS.md 的「下次建议」。
const STEP_ENTRIES := {
	"equip": "LtLootLedger.equip → Reducer.apply（同 SkeletonMain._on_equip_requested 的非路由部分）",
	"unequip": "LtLootLedger.unequip → Reducer.apply（同 _on_unequip_requested）",
	"consume": "SkeletonMain.consume_deltas → Reducer.apply（同 _on_consume_requested）",
	"learn": "LtLootLedger.learn → Reducer.apply（同 _on_learn_requested）",
	"build": "SkeletonGameState.set_loadout（内含 Reducer.apply，同 _on_build_requested）",
	"rally": "SkeletonGameState.rally（内含 Reducer.apply，同 _on_rally_requested）",
	"travel": "SkeletonGameState.move_to +（触发即战）after_battle（同 _on_move_requested 的非路由部分）",
	"battle": "本文件的 after_battle（= `--after-battle`，同 _enter_world_battle 的非路由部分）",
}

## `STEP_ENTRIES` 里**不收参数**的动词（`rally` 没有宾语——起身就是起身）。给了参数要 fail-loud：
## `rally:24` 看着像「起身 24 点」，而那个数是 `COLLAPSE_HP_MAX_COST`、不接受调用方指定。
const ARGLESS_STEP_VERBS := ["rally"]

## 收「逗号分隔 id 列表」的三个 flag → 它们在 spec 里的键。**一张表而不是三段 if**：加第四张单子时
## 只改这里，`parse_args` 的解析分支一个字不动（`--learn` 就是这么加进来的）。
const LIST_FLAG_KEYS := {"--owned": "owned", "--equip": "equip", "--learn": "learn"}

## 截图窗口尺寸，与 project.godot 的 window_width_override / window_height_override 同值
## （= 640x360 视口的 2 倍整数缩放，ADR-0006）。**截图前强制回钉**：实测窗口会被外部因素
## 最大化（1920x1010 = 屏幕减任务栏），把工程配置覆盖掉——同一次批量截图里前半 1280x720、
## 后半 1920x1010，导致跨次留档与 gif 帧尺寸不可比。root.get_texture() 截的是根视口，
## 尺寸跟随窗口，故这里钉死窗口即钉死截图分辨率。
const SHOT_WINDOW_SIZE := Vector2i(1280, 720)

var _spec: Dictionary = {}
var _frame: int = 0
## 挂上去的那一屏（`--scroll-to` 要在它的子树里找目标）。
var _screen: SkeletonScreen = null
## `--scroll-to` 命中的那个节点。**非空 = 这一次请求过滚动**，于是存盘前必须过一次落点校验。
var _scroll_target: Control = null
var _audio_effect: AudioEffectRecord = null
var _audio_bus_index: int = -1
var _audio_effect_index: int = -1


func _initialize() -> void:
	_spec = parse_args(OS.get_cmdline_user_args())
	if not String(_spec.get("error", "")).is_empty():
		_print_usage(String(_spec["error"]))
		quit(2)
		return
	if bool(_spec.get("help", false)):
		_print_usage("")
		quit(0)
		return

	# **装配先于开窗**：装配失败要 fail-loud 退出（见类注释 G5 段），此时连窗口都不该闪一下，更不该产图。
	var ctx: Dictionary = context_for(_spec)
	var assembly_error: String = String(ctx.get(CONTEXT_ERROR, ""))
	if not assembly_error.is_empty():
		# push_error 走 stderr（带脚本/行号），print 走 stdout 给人读；两处都要说清是哪个 id 失败了。
		push_error("ShotRunner: 装配失败，未产图 —— %s" % [assembly_error])
		print("[shot] 失败（未产图）：", assembly_error)
		quit(EXIT_ASSEMBLY_FAILED)
		return

	# 钉死窗口尺寸——必须在建屏前做，让布局按最终尺寸算一次即可。
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(640, 360) if bool(_spec.get("native", false)) else SHOT_WINDOW_SIZE)

	var scene: PackedScene = SkeletonMain.SCREENS[_spec["screen"]]
	var screen: SkeletonScreen = scene.instantiate() as SkeletonScreen
	# enter 须在 add_child 之前（屏只存不用；battle 的 _ready 会据 seed/encounter 跑战斗）。
	screen.enter(ctx)
	if not String(_spec.get("audio_out", "")).is_empty():
		var audio_error: String = _start_audio_capture(String(_spec["audio_out"]))
		if not audio_error.is_empty():
			push_error("ShotRunner: 音频录制失败，未产出 WAV —— %s" % audio_error)
			print("[shot] 失败（未产出 WAV）：", audio_error)
			quit(1)
			return
	root.add_child(screen)
	_screen = screen
	# _ready 在首帧才跑（_initialize 里 add_child 不同步触发 _ready，见 memory / STATUS），
	# 故战斗解算与布局在随后几帧发生，截图等到第 frames 帧。


func _process(_delta: float) -> bool:
	_frame += 1
	if _frame == SCROLL_TO_FRAME and not (_spec.get("encounter_walk", Vector2.ZERO) as Vector2).is_zero_approx():
		if not _screen is SkeletonEncounterTileScreen \
				or not (_screen as SkeletonEncounterTileScreen).try_move(_spec["encounter_walk"] as Vector2):
			push_error("ShotRunner: --encounter-walk 无法在当前地点推进")
			quit(EXIT_ASSEMBLY_FAILED)
			return true
	if _frame == SCROLL_TO_FRAME and float(_spec.get("encounter_patrol", 0.0)) > 0.0:
		if not _screen is SkeletonEncounterTileScreen \
				or not (_screen as SkeletonEncounterTileScreen).advance_actors(float(_spec["encounter_patrol"])):
			push_error("ShotRunner: --encounter-patrol 无法在当前地点推进")
			quit(EXIT_ASSEMBLY_FAILED)
			return true
	# **`--scroll-to` 在第 SCROLL_TO_FRAME 帧发起**（此时 `_ready` 已跑完、容器已排过版），
	# 之后仍留 `--frames − 3` 帧让滚动落地。参数层已保证 `--frames > SCROLL_TO_FRAME`。
	var scroll_frame: int = PREVIEW_SCROLL_FRAME \
		if not String(_spec.get("preview_build", "")).is_empty() else SCROLL_TO_FRAME
	if _frame == scroll_frame and not String(_spec.get("scroll_to", "")).is_empty():
		var pick_error: String = _request_scroll(String(_spec["scroll_to"]))
		if not pick_error.is_empty():
			return _bail_scroll(pick_error)
	if _frame == SCROLL_TO_FRAME and not String(_spec.get("preview_build", "")).is_empty():
		var preview_error: String = open_build_preview(_screen, String(_spec["preview_build"]))
		if not preview_error.is_empty():
			return _bail_preview(preview_error)
	if _frame < int(_spec["frames"]):
		return false  # 继续跑，让 _ready + 布局落地
	# **落点校验就在存盘前那一刻**（见 `landing_error` 的注释）：没滚到就一张图都不产，
	# 而不是产一张「构图正常、只是那颗按钮不在里面」的图 —— 后者恰恰是本工具存在的理由。
	if _scroll_target != null:
		var land: String = landing_error(_scroll_target)
		if not land.is_empty():
			return _bail_scroll(land)
		var tr: Rect2 = _scroll_target.get_global_rect()
		# **把「图里到底有什么」由工具自己印出来**：本仓已有 7 处留档的描述写着图里其实没有的句子，
		# 病灶是「描述的是我摆出来的那个状态，不是画面里实际有的东西」。这一行是机器读出来的那一半。
		print("[shot] --scroll-to 落点：'%s' y=[%.0f, %.0f]" % [
			String(_scroll_target.get("text")), tr.position.y, tr.end.y])
	var img: Image = root.get_texture().get_image()
	var out_path: String = _spec["out"]
	var audio_error: String = _finish_audio_capture()
	if not audio_error.is_empty():
		push_error("ShotRunner: 音频录制失败，PNG/WAV 结果不完整 —— %s" % audio_error)
		print("[shot] 失败：", audio_error)
		quit(1)
		return true
	if not _ensure_parent_dir(out_path):
		print("[shot] 失败：无法创建输出目录 ", out_path.get_base_dir())
		quit(1)
		return true
	var err: int = img.save_png(out_path)
	if err != OK:
		push_error("ShotRunner: save_png 失败（err %d）%s" % [err, out_path])
		print("[shot] 失败：save_png err=", err, " ", out_path)
		quit(1)
		return true
	print("[shot] %s seed=%d → %s（%dx%d）" % [
		_spec["screen"], int(_spec["seed"]), out_path, img.get_width(), img.get_height()])
	quit(0)
	return true


# ---------- 纯逻辑（可单测；无 SceneTree 依赖）----------

## argv → spec dict，或 {error:非空}。**权威 screen 集 = SkeletonScreen.SCREEN_IDS**（不另立第二份）。
static func parse_args(argv: Array) -> Dictionary:
	var out := {
		"screen": "", "out": "", "audio_out": "", "seed": SkeletonBattleScreen.BATTLE_SEED,
		"encounter": "", "world_encounter": "", "has_save": false, "frames": DEFAULT_FRAMES, "beat": -1,
		"after_move": "", "after_battle": "", "owned": [], "equip": [], "learn": [], "steps": [],
		"journey_target": "tile.qinghe.bamboo_road",
		"scroll_to": "", "preview_build": "", "encounter_walk": Vector2.ZERO, "encounter_patrol": 0.0,
		"native": false, "help": false, "error": "",
	}
	# 用户**原样敲过**的 flag（去重，保持首次出现顺序）——给错屏的参数要按他敲的那个词回显（见 SCREEN_FLAGS）。
	var given: Array = []
	var i := 0
	while i < argv.size():
		var a: String = argv[i]
		if a.begins_with("--") and not given.has(a):
			given.append(a)
		match a:
			"--screen", "--out", "--audio-out", "--seed", "--encounter", "--world-encounter", "--frames", "--beat", \
			"--after-move", "--after-battle", "--owned", "--equip", "--learn", "--steps", "--scroll-to", \
			"--preview-build", "--journey-target", "--encounter-walk", "--encounter-patrol":
				if i + 1 >= argv.size():
					out["error"] = "%s 缺参数值" % a
					return out
				var val: String = argv[i + 1]
				i += 2
				match a:
					"--screen": out["screen"] = val
					"--out": out["out"] = val
					"--audio-out":
						var audio_error: String = _audio_out_error(val)
						if not audio_error.is_empty():
							out["error"] = audio_error
							return out
						out["audio_out"] = val
					"--encounter": out["encounter"] = val
					"--world-encounter": out["world_encounter"] = val
					"--after-move": out["after_move"] = val
					"--journey-target": out["journey_target"] = val
					"--after-battle": out["after_battle"] = val
					"--encounter-walk":
						var walk_v: Variant = _parse_walk(val)
						if walk_v == null:
							out["error"] = "--encounter-walk 须为非零有限 dx,dy，得到 '%s'" % val
							return out
						out["encounter_walk"] = walk_v
					"--encounter-patrol":
						if not val.is_valid_float() or not is_finite(val.to_float()) \
								or val.to_float() <= 0.0 or val.to_float() > SkeletonEncounterTileScreen.MAX_PATROL_ADVANCE_SECONDS:
							out["error"] = "--encounter-patrol 须为 0~60 内的正有限秒数，得到 '%s'" % val
							return out
						out["encounter_patrol"] = val.to_float()
					"--scroll-to":
						# **空前缀不是「不滚」，是拼错了**（同 `--owned ""` 那条的理由）：空串是每一颗
						# 按钮的前缀 ⇒ 一路走下去会以「命中 N 个」报错，而那句话对一个只是漏了引号的人
						# 毫无指向。故挡在参数层，报得出「你给的那个值是什么」。
						var prefix: String = val.strip_edges()
						if prefix.is_empty():
							out["error"] = "--scroll-to 的值须是非空的按钮/标签文案前缀，得到 '%s'" % [val]
							return out
						out["scroll_to"] = prefix
					"--preview-build":
						var preview_id: String = val.strip_edges()
						if preview_id.is_empty():
							out["error"] = "--preview-build 的值须是非空 loadout id，得到 '%s'" % [val]
							return out
						out["preview_build"] = preview_id
					"--owned", "--equip", "--learn":
						var ids: Variant = _split_ids(val)
						if ids == null:
							out["error"] = "%s 的值须是逗号分隔的非空 item id，得到 '%s'" % [a, val]
							return out
						# 同一个 flag 给两次 = 追加（`--owned a --owned b` 与 `--owned a,b` 等价，
						# 免得批量脚本还得自己先把列表拼成一个串）。
						(out[LIST_FLAG_KEYS[a]] as Array).append_array(ids as Array)
					"--steps":
						# 同上三张单子的逗号切分与「给两次 = 追加」语义（`--steps a --steps b` ≡ `--steps a,b`
						# ——批量脚本按帧递增地追加步骤时用得上）。**顺序是语义的一部分**，故这里绝不排序、
						# 也不去重（`equip:x,unequip:main_hand,equip:x` 是三次真实按键，不是一次）。
						var raw_steps: Variant = _split_ids(val)
						if raw_steps == null:
							out["error"] = "--steps 的值须是逗号分隔的非空 `verb[:arg]`，得到 '%s'" % [val]
							return out
						(out["steps"] as Array).append_array(raw_steps as Array)
					"--seed":
						if not val.is_valid_int():
							out["error"] = "--seed 须为整数，得到 '%s'" % val
							return out
						# **负数挡在这里**（D-17c）：`--seed` 现在会喂进 `new_game(run_seed)`，而那里对负数是
						# 「push_error + 回落 BASE_SEED」—— 于是产出的是**常量那一局**的图，而不是你要的那一局。
						# 又一张「构图正常却与请求无关」的图，故按参数错 fail-loud（exit 2）而不是让它降级出图。
						if val.to_int() < 0:
							out["error"] = "--seed 须为非负整数（run seed 不得为负），得到 '%s'" % val
							return out
						out["seed"] = val.to_int()
					"--frames":
						if not val.is_valid_int() or val.to_int() < 1:
							out["error"] = "--frames 须为正整数，得到 '%s'" % val
							return out
						out["frames"] = val.to_int()
					"--beat":
						if not val.is_valid_int() or val.to_int() < 0:
							out["error"] = "--beat 须为非负整数，得到 '%s'" % val
							return out
						out["beat"] = val.to_int()
			"--has-save":
				out["has_save"] = true
				i += 1
			"--native":
				out["native"] = true
				i += 1
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "未知参数 '%s'" % a
				return out
	if bool(out["help"]):
		return out
	if not SkeletonScreen.SCREEN_IDS.has(String(out["screen"])):
		out["error"] = "--screen 须是 %s 之一，得到 '%s'" % [", ".join(SkeletonScreen.SCREEN_IDS), out["screen"]]
	elif String(out["out"]).is_empty():
		out["error"] = "缺 --out <abs.png>"
	elif not String(out["out"]).to_lower().ends_with(".png"):
		out["error"] = "--out 须以 .png 结尾，得到 '%s'" % out["out"]
	else:
		out["error"] = _applicability_error(String(out["screen"]), given, String(out["world_encounter"]))
		if String(out["error"]).is_empty():
			out["error"] = _steps_error(out["steps"] as Array)
		if String(out["error"]).is_empty():
			out["error"] = _scroll_to_error(String(out["scroll_to"]), int(out["frames"]))
		if String(out["error"]).is_empty():
			out["error"] = _preview_build_error(
				String(out["preview_build"]), String(out["scroll_to"]), int(out["frames"]))
	return out


static func _parse_walk(raw: String) -> Variant:
	var parts := raw.split(",", false)
	if parts.size() != 2 or not parts[0].strip_edges().is_valid_float() \
			or not parts[1].strip_edges().is_valid_float():
		return null
	var walk := Vector2(parts[0].strip_edges().to_float(), parts[1].strip_edges().to_float())
	return walk if walk.is_finite() and not walk.is_zero_approx() else null


static func _audio_out_error(path: String) -> String:
	if path.is_empty():
		return "--audio-out 须为非空绝对 WAV 路径"
	if not path.is_absolute_path():
		return "--audio-out 须为绝对路径，得到 '%s'" % path
	if not path.to_lower().ends_with(".wav"):
		return "--audio-out 须以 .wav 结尾，得到 '%s'" % path
	return ""


static func _preview_build_error(preview_id: String, scroll_prefix: String, frames: int) -> String:
	if preview_id.is_empty():
		return ""
	if frames <= SCROLL_TO_FRAME:
		return "--preview-build 须配 --frames > %d（第 %d 帧打开 modal；默认 %d 就够），得到 %d" % [
			SCROLL_TO_FRAME, SCROLL_TO_FRAME, DEFAULT_FRAMES, frames]
	if not scroll_prefix.is_empty() and frames <= PREVIEW_SCROLL_FRAME:
		return "--preview-build 配 --scroll-to 须配 --frames > %d（modal 打开后的第 %d 帧滚内层），得到 %d" % [
			PREVIEW_SCROLL_FRAME, PREVIEW_SCROLL_FRAME, frames]
	return ""


## 「`--scroll-to` 配的帧数够不够让那次滚动落地」——不够就 fail-loud（**纯 argv 逻辑**，同 `_steps_error`）。
##
## **为什么这条必须在参数层红，而不是让它降级出图**：滚动在第 `SCROLL_TO_FRAME` 帧发起，`--frames`
## 若不大于它，`_process` 会在发起之前就把图存了 —— 产出的是一张**没滚到、构图完全正常**的图，
## 而请求里那个 `--scroll-to` 一个字都没被消费。那正是 G5 与 `SCREEN_FLAGS` 反复在杀的同一个形状。
static func _scroll_to_error(prefix: String, frames: int) -> String:
	if prefix.is_empty():
		return ""
	if frames <= SCROLL_TO_FRAME:
		return "--scroll-to 须配 --frames > %d（滚动在第 %d 帧发起，之后还要留帧让排版落地；默认 %d 就够），得到 %d" % [
			SCROLL_TO_FRAME, SCROLL_TO_FRAME, DEFAULT_FRAMES, frames]
	return ""


## 「这串动作脚本的每一项都是本工具认得的一颗按钮吗」——认不得就 fail-loud（**纯 argv 逻辑，不读盘**，
## 故与 `_applicability_error` 同层；`item.*` / `tile.*` / `enc.*` 存不存在归 `_apply_step` 查）。
##
## **为什么动词拼错必须挡在这里**：不挡的话 `--steps equipp:item.x` 会一路走到 `_apply_step` 的兜底分支，
## 而那条分支的红字说的是「动作未实现」——一句指向本文件内部漂移的话，对着一个只是敲错了字母的人。
## 挡在参数层则报得出「可用动词是这几个」。返回空串 = 全部认得。
static func _steps_error(steps: Array) -> String:
	var verbs: PackedStringArray = PackedStringArray(STEP_ENTRIES.keys())
	for raw in steps:
		var s: String = String(raw)
		var colon: int = s.find(":")
		var verb: String = s if colon < 0 else s.substr(0, colon)
		var arg: String = "" if colon < 0 else s.substr(colon + 1).strip_edges()
		if not STEP_ENTRIES.has(verb):
			return "--steps 的 '%s' 不是已知动作（可用：%s）" % [s, ", ".join(verbs)]
		if ARGLESS_STEP_VERBS.has(verb):
			if colon >= 0:
				return "--steps 的 '%s' 不收参数（写成 '%s'）" % [s, verb]
		elif arg.is_empty():
			return "--steps 的 '%s' 缺参数（写成 '%s:<id>'）" % [s, verb]
	return ""


## 「这些参数在这一屏真的会被消费吗」——不会消费就 fail-loud（见 SCREEN_FLAGS 的病灶说明）。
## 返回空串 = 全部适用。**纯 argv 逻辑**（不读盘），故留在 parse_args 层，与「id 存不存在」那类
## 内容校验（`context_for`）分开。
static func _applicability_error(screen: String, given: Array, world_encounter: String) -> String:
	var allowed: Array = SCREEN_FLAGS.get(screen, [])
	for f in given:
		var flag: String = String(f)
		# `--screen`/`--out`/`--frames`/`--help` 全屏通用，不入表。
		if flag in ["--screen", "--out", "--audio-out", "--frames", "--help", "--native"]:
			continue
		if not allowed.has(flag):
			return "%s 对 --screen %s 无效（该屏不消费它，给了也不会反映在图里）；该屏可用：%s" % [
				flag, screen, ", ".join(PackedStringArray(allowed))]
	if screen == SkeletonScreen.BATTLE and world_encounter.is_empty():
		for f in given:
			if BATTLE_INJECTION_FLAGS.has(String(f)):
				return "%s 只在 --world-encounter 那条装配路径上生效（普通 --encounter 是内嵌玩家快照的固定模板，注入进不去）" % [f]
	return ""


## spec → 下推给屏 enter() 的 context，**或** `{CONTEXT_ERROR: 原因}`（装配失败 → 调用方非 0 退出、不产图）。
## **world 与 world-encounter 两条路径一个字都不自己拼**，全部委托 `SkeletonMain` 的共用静态入口（见类注释
## D3 段）；本函数只负责「把命令行参数翻成一份 state + 目录」+「装不出来就说清哪一步、哪个 id 失败了」。
## menu / 普通 battle 两条仍按屏裁剪（它们的 context 本来就与 Main 下推的逐键相同，见下方各分支注释）。
##
## **失败一律回 CONTEXT_ERROR，绝不降级出图**（G5）：静默回落产出的是「看起来完全正常却与请求无关」的图。
static func context_for(spec: Dictionary) -> Dictionary:
	match String(spec["screen"]):
		SkeletonScreen.BATTLE:
			# **D-10：战斗屏不再自己 resolve**，故本工具也不能再只下推 `{seed, encounter}` 让屏去跑
			# ——三条战斗分支一律「先拿到一份 EncounterSetup → 交 `SkeletonMain.battle_context` 装 report」，
			# 而那里那一次 resolve 是全 lab 唯一的一次（见 main.gd 该函数注释）。seed 仍由 `--seed` 给
			# （本工具的存在意义就是直接摆状态，不必把游戏打到第 N 场），只是现在它喂的是那一次 resolve。
			var setup: EncounterSetup = null
			var return_screen: String = SkeletonScreen.MENU
			var presentation_role: String = SkeletonMain.BATTLE_ROLE_FIXTURE
			# WT7b：`--world-encounter <enc.* id>` 走真实装配路径；与 `--encounter <文件>` 互斥（前者优先）。
			# **D3 起经 `SkeletonMain.world_battle_setup`**：追捕换 flee loadout + 装备投影 + 世界叙事名
			# 三件事与运行时同源（此前这里只 `build_setup(enc, new_game().player)`，追捕截图复现的是
			# `5d2a84d` 修复之前的「用错 build 必被擒」）。
			var wenc: String = String(spec.get("world_encounter", ""))
			if not wenc.is_empty():
				presentation_role = SkeletonMain.battle_role_for_world(wenc)
				var item_defs: Dictionary = SkeletonGameState.load_item_defs()
				# **Q-2 第三份目录 `load_loot_tables()`**（战后搜身的唯一输入）：目录在这里加载一次、一路传进
				# 注入链，**不在下游偷偷 load**（同 `STEP_ENTRIES` 那段纪律与 Main 在 `_ready` 只加载一次的惯例）。
				var loot_tables: Dictionary = SkeletonGameState.load_loot_tables()
				var errors: Array = []
				var state: Dictionary = injected_state(spec, item_defs, loot_tables, errors)
				if not errors.is_empty():
					return _failed(errors)
				# **D-5：力竭前置也要在这里守一遍**（`_enter_world_battle` 的第一行，D-13）。
				# 在 `--after-battle` 之前这条守不到任何东西——注入的 state 恒是满血的 `new_game()`；
				# 有了它之后 `--world-encounter X --after-battle Y`（先打一场打空血、再截下一场）就能摆出
				# 一场**运行时根本不许开始**的仗：0 血入场 `hp_max` 被夹成 1，开局即死。
				# 那正是本工具反复在封的形状——**图完全正常，只是那个状态在真实游戏里不存在**。
				if not SkeletonGameState.can_act(state):
					return _failed(["--world-encounter '%s' 打不成：注入的玩家已力竭（气血 %d/%d），运行时同样挡住（D-13）" % [
						wenc, SkeletonGameState.player_hp(state), SkeletonGameState.player_hp_max(state)]])
				setup = SkeletonMain.world_battle_setup(wenc, state, item_defs)
				# **G5 的病灶就在这个 if 上**：原来是 `if setup != null: ctx = ...`，null 时静默留着
				# `{"seed": N}` → 战斗屏回落到它自己的默认遭遇（duel_rival）→ 照常出图、照常 quit(0)。
				# 失败原因（触发器缺失/未装配/模板加载失败/装备投影 fail-loud）由下层 push_error 说明，
				# 这里补上「是哪个 enc id」这条上下文——批量截图时那才是唯一能定位到人的信息。
				if setup == null:
					return _failed(["--world-encounter '%s' 装配失败（见上方 push_error：触发器缺失 / 未装配 / 模板加载失败 / 装备投影被拒）" % [wenc]])
				return_screen = SkeletonScreen.WORLD   # 世界遭遇打完回世界屏（同运行时）
			else:
				var name: String = String(spec["encounter"])
				if name.is_empty():
					presentation_role = SkeletonMain.BATTLE_ROLE_MENU
					# **不给 `--encounter` = 截「菜单那条战斗路径」**，故走运行时同一个 `menu_battle_setup`
					# （D3 纪律的又一处兑现：D-10 之前这里下推 `{seed}` 让屏加载固定文件，而运行时的菜单战斗
					# 从 D-10 起是「固定模板 + GameState 玩家 + 装备投影」—— 两边不同源就又是一次分叉）。
					# `new_game(--seed)` 同 `injected_state`（D-17c：全工具只有一种「开一局」的口径）。
					# 对这一支它**不改变任何产物**——`menu_battle_setup` 只读 `player`/`inventory`，而
					# run seed 碰不到它们；写成一致只是不给后来者留一个「这里为什么不传」的问号。
					setup = SkeletonMain.menu_battle_setup(
						SkeletonGameState.new_game(int(spec["seed"])), SkeletonGameState.load_item_defs())
					if setup == null:
						return _failed(["默认菜单战斗装配失败（模板 '%s'，见上方 push_error）" % [SkeletonMain.MENU_ENCOUNTER]])
				else:
					# 遭遇文件不存在 → 此前照样下推，battle_screen 渲染一页错误文本后**照常出图 quit(0)**。
					# 那张图肉眼能看出不对（不像 world-encounter 回落那样致命），但留档工具不该把「文件名
					# 打错了」变成一张要人去看才发现的图。挡在渲染前。
					var path: String = resolve_encounter(name)
					if not FileAccess.file_exists(path):
						return _failed(["--encounter '%s' 找不到遭遇文件 %s" % [name, path]])
					# `--encounter` 给的是 combat 的**固定平衡模板**（units[] 内嵌玩家快照），刻意**不**注入
					# GameState 玩家：W1 靠它对同一屏注入五种打法逐一截图对比，注进去就把那五份 build 冲掉了。
					setup = EncounterSetup.from_json_string(FileAccess.get_file_as_string(path))
					if setup == null:
						return _failed(["--encounter '%s' 的遭遇文件加载失败 %s（见上方 push_error）" % [name, path]])
			# 地点跟着 `--world-encounter` 走；`--encounter` 给的是脱离世界的平衡模板，没有地点。
			var ctx: Dictionary = SkeletonMain.battle_context(
				setup, int(spec["seed"]), presentation_role, return_screen,
				String(spec.get("world_encounter", "")))
			if int(spec.get("beat", -1)) >= 0:
				ctx["beat"] = int(spec["beat"])
			return ctx
		SkeletonScreen.MENU:
			# 与 Main `_open_menu()` 下推的逐键相同（`has_save` 那边查存档、这里由 `--has-save` 直给）。
			return {"has_save": bool(spec["has_save"])}
		SkeletonScreen.TOWN:
			# Town fails closed unless both the canonical state and its location projection agree.
			# Keep the capture on the same public projection seam used by Main and the town tests;
			# an empty context only paints the clear color and is therefore misleading evidence.
			var state := SkeletonGameState.new_game(int(spec["seed"]))
			return {
				"state": state,
				"location_projection": SkeletonMain.town_location_projection(state),
				"consumables": [],
			}
		SkeletonScreen.JOURNEY:
			var errors: Array = []
			var state := injected_state(spec, SkeletonGameState.load_item_defs(),
				SkeletonGameState.load_loot_tables(), errors)
			if not errors.is_empty():
				return _failed(errors)
			return SkeletonMain.journey_context(
				state, String(spec["journey_target"]), SkeletonScreen.WORLD)
		SkeletonScreen.ENCOUNTER:
			var item_defs := SkeletonGameState.load_item_defs()
			var loot_tables := SkeletonGameState.load_loot_tables()
			var errors: Array = []
			var state := injected_state(spec, item_defs, loot_tables, errors)
			if not errors.is_empty():
				return _failed(errors)
			var ctx := SkeletonMain.encounter_context(state)
			return ctx if not ctx.is_empty() else _failed(["当前 tile 没有 encounter template"])
		SkeletonScreen.ESCORT_LEDGER:
			# The CLI has no saved-visit input. Never paint an unrelated/empty room context.
			return _failed(["escort_ledger 需要实际已保存的账房 visit；请使用 Main Continue 录制，本工具不构造该现场"])
		SkeletonScreen.MASS_GRAVE_COMPANION:
			# The standalone CLI cannot establish the real Lu assignment or current visit.
			return _failed(["mass_grave_companion 需要实际已保存的同行 assignment 与 visit；请使用 Main Continue 录制，本工具不构造该现场"])
		SkeletonScreen.WORLD:
			# **唯一构造点** = Main 的 `world_context`。目录由本工具自己加载一次后传进去（共用函数不读盘，
			# 同 Main 在 `_ready` 加载、只读全程不变的纪律）。`loot`/`scavenged_now` 走默认（不展示搜刮回执：
			# 那是「刚按过搜刮」那一次重建才有的瞬态，截图工具没有「刚按过」这回事）。
			# **V2 起第三份目录 `load_status_names()`**（装备词条的中文名）：`world_context` 对它**没有默认值**
			# ——刻意的。给它一个空默认值就等于让截图里印「词条 status.beishui」而运行时印「词条 背水」，
			# 那是 D3 病灶的复发（留档与游戏分叉），只不过分叉的粒度从「整区空掉」缩到「一串裸 ID」。
			var item_defs: Dictionary = SkeletonGameState.load_item_defs()
			# **Q-2 第四份目录 `load_loot_tables()`**：理由同 world-encounter 分支那一段（战后搜身要它，
			# 而共用函数不许自己去 load）。~~世界屏本身不读它 —— 它是给注入链里那几场仗用的。~~
			# **Y1 起世界屏也读它**（「武学」那一行末尾的秘籍出处 + 那儿的收获占比，见
			# `SkeletonMain._manual_trail`）：这次连多 load 一份目录都不必，它早就在这儿了 ——
			# 而少传它不会编译红（`world_context` 给了空默认值），只会让截图里那一行**整行消失**
			# 而运行时有，那是 D3 病灶的复发。故它与 `status_resists` 同档：必须传，且有门钉着。
			var loot_tables: Dictionary = SkeletonGameState.load_loot_tables()
			var errors: Array = []
			var state: Dictionary = injected_state(spec, item_defs, loot_tables, errors)
			if not errors.is_empty():
				return _failed(errors)
			# **R2 起第四份目录 `load_status_resists()`**（「身上：…畏雷 −100%」那一行的唯一输入）：
			# 理由与上一段逐字相同 —— 给它空默认值就等于让截图里那一行**整行消失**而运行时有，
			# 那是 D3 病灶的复发（留档与游戏分叉），粒度回到「整区空掉」那一档。
			# 本棒新增的区**恰好是 D3 纪律正文说的那种**（往世界屏加区 = 往 `world_context` 加键），
			# 故这里仍然只多 load 一份目录、传进去，**一行下推逻辑都没加**。
			return SkeletonMain.world_context(
				state, SkeletonGameState.load_crime_defs(), item_defs,
				SkeletonGameState.load_status_names(), [], false,
				SkeletonGameState.load_status_resists(), loot_tables,
				BattleAssembler.load_libs())
		_:
			return {}


## 一组失败原因 → `context_for` 的失败返回值（多条就串起来，别只报第一条：批量截图时一次看全省一轮往返）。
static func _failed(errors: Array) -> Dictionary:
	return {CONTEXT_ERROR: "; ".join(PackedStringArray(errors))}


## spec → 要摆上屏的那份 GameState：`new_game()` 起点 →（`--after-move`）走一步世界 →（`--owned`/`--equip`/
## `--learn`）预置行囊、装备与已参悟功法 →（`--after-battle`）真打一场把战果落进去。world 屏与
## `--world-encounter` 战斗共用（同一份状态既决定世界屏怎么画，也决定那场仗玩家带什么装备上场——
## 两者不同源就又是一次分叉）。
##
## **预置走真实结算路径**（`LtLootLedger.grant/equip/learn` → `Reducer.apply`，硬约束 #1；`--after-battle`
## 走 `SkeletonMain.world_battle_setup`+`battle_context`+`advance_after_battle`），**不手搓 inventory dict、
## 也不手写 hp**：手搓的背包可能过不了 `LtInventory.is_valid`（或过了但语义不对，如装了件 `equip_slot`
## 不匹配的），而截图的全部意义就是「摆出来的状态与玩家真会遇到的一模一样」。
##
## **任何一步没成，都往 `errors` 追加一条并立刻停下**（G5）——调用方据此非 0 退出、不产图。此前这里是
## 「push_error 后停在原状态继续走」：`--after-move` 的 tile 不存在就摆出**起点**状态、`--equip` 的 id 拼错
## 就摆出**没穿那件**的状态，两者产出的都是一张构图正常、与请求无关的图。**「少截一件装备」不是可接受的
## 降级**——留档图没人会去逐像素核对它该有什么。
static func injected_state(spec: Dictionary, item_defs: Dictionary, loot_tables: Dictionary,
		errors: Array = []) -> Dictionary:
	# **D-17c：`--seed` 是本局的 run seed**，两条线共用它 —— `new_game(seed)` 播 `next_seed`（首战种子）
	# 与顶层 `run_seed`，世界 RngService 的根再从 `run_seed(state)` 取（**不是**直接拿 `spec["seed"]` 开流）。
	# 多绕这一手不是洁癖：直接开流会在「state 的 run seed 与世界流的根不是同一个数」时照常出图，
	# 而那正是 D-17c 要删掉的那份嵌合体口径。经 state 取 = 两者物理上不可能分叉。
	var state: Dictionary = SkeletonGameState.new_game(int(spec["seed"]))
	# **世界流整条注入链只开一次**（`--steps` 引入的要求，对既有配方逐位不变——此前 `--after-move` 也是
	# 用同一个种子现开一个、只消费一次）。**为什么必须共用一个实例**：运行时的世界流是 Main 持有的
	# `_world_rng`，**跨多次出行累积游标**（TravelResolver CONTRACT 的原话）。每走一步现开一个新实例 =
	# 每一步都从游标 0 起掷 = 走两步撞见的东西必然与运行时不同 —— 又一份「构图正常却不是那一局」的产物。
	var world_rng := RngService.new(SkeletonGameState.run_seed(state))
	var after: String = String(spec.get("after_move", ""))
	if not after.is_empty():
		# move_to 返回 {state, encounter}（WT7b）——截图只要移动后的 state；出行遭遇的路由是 Main 的活。
		state = SkeletonGameState.move_to(state, after, world_rng)["state"]
		# move_to 的失败语义是「push_error + 返回原 state 深拷贝」（`_move_bail`，不吞不崩），**返回值本身
		# 分辨不出成没成** → 用「人到没到那个 tile」判定（tile 不存在 / 不可达 / day_tick 或 reducer 拒绝
		# 全都落在这里）。移动到自己脚下那格是恒真的退化情形，也确实该出起点那张图，故不误伤。
		if String(state.get("player_tile", "")) != after:
			errors.append("--after-move '%s' 没走成（tile 不存在 / 不可达 / 世界结算被拒，见上方 push_error）" % [after])
			return state

	var owned: Array = spec.get("owned", [])
	var equip: Array = spec.get("equip", [])
	var learn: Array = spec.get("learn", [])
	# `--equip`/`--learn` 都蕴含持有：ledger 对「未持有就装备/参悟」是 fail-loud，故先把三张单子并起来
	# 一次 grant（去重后交给 grant，它按 distinct id 聚合计数——同一件给两次会变成持有 2 件，那不是本参数的语义）。
	var to_grant: Array = []
	for iid in (owned + equip + learn):
		if not to_grant.has(iid):
			to_grant.append(iid)
	# **目录校验必须在 grant 之前**：`LtLootLedger.grant` 不查目录（它只认 LootReport 里的 id 串），拼错的
	# `item.*` 会**成功**进 owned，然后被世界屏的「查不到 def 就跳过」过滤掉 —— 一张空背包的正常图。
	var unknown: Array = []
	for iid in to_grant:
		if not item_defs.has(String(iid)):
			unknown.append(String(iid))
	if not unknown.is_empty():
		errors.append("--owned/--equip/--learn 的这些 id 不在物品目录（拼错了？）：%s" % [", ".join(PackedStringArray(unknown))])
		return state
	if not to_grant.is_empty():
		# LootReport 形状 `{items, from_table}`；`from_table` 是掉表出处，grant 不读它，这里也不是真掉落，故空串。
		state = _apply(state, LtLootLedger.grant(state, {"items": to_grant, "from_table": ""}), "预置行囊", errors)
		if not errors.is_empty():
			return state

	for iid in equip:
		var item_id: String = String(iid)
		var item: LtItemDef = item_defs[item_id]   # 上面的目录校验已保证键存在
		# **槽位取物品自己的 `equip_slot`**，同运行时 `_on_equip_requested` 的「不由调用方指定槽」纪律；
		# 不可装备的品类（consumable/manual 无 equip_slot）由 ledger fail-loud 挡下，本处不重复那条规则。
		state = _apply(state, LtLootLedger.equip(state, item, item.equip_slot), "装备 '%s'" % [item_id], errors)
		if not errors.is_empty():
			return state

	for iid in learn:
		var manual_id: String = String(iid)
		var manual: LtItemDef = item_defs[manual_id]   # 上面的目录校验已保证键存在
		# **品类/`learn_skill_id`/已持有三条前置全归 ledger**（同运行时 `_on_learn_requested`：Main 不复述
		# 内容规则）。非 manual / 无 learn_skill_id → ledger fail-loud 返 null → `_apply` 记 error → exit 3。
		state = _apply(state, LtLootLedger.learn(state, manual), "参悟 '%s'" % [manual_id], errors)
		if not errors.is_empty():
			return state

	# **打一场再截**（D-5）：装备先穿上、秘籍先参悟，再打（同运行时——投影与 build 门限吃的都是打之前的
	# 那一份 inventory），故排在 equip/learn 之后。
	var enc: String = String(spec.get("after_battle", ""))
	if not enc.is_empty():
		state = after_battle(state, enc, item_defs, loot_tables, world_rng, errors)
		if not errors.is_empty():
			return state

	# **`--steps` 排在最后**（W1-gif）：上面全是「摆一个起点」的无序预置，这一串是「从那个起点开始走」。
	# 反过来（先走再预置）会让「第 3 步捡到的东西在第 1 步就在包里」，那不是任何一局真实发生过的事。
	var steps: Array = spec.get("steps", [])
	if not steps.is_empty():
		state = apply_steps(state, steps, item_defs, loot_tables, world_rng, errors)
	return state


## 一串**有序动作脚本**依次落进 state（`--steps`）。每一项 = 玩家在世界屏上按下的一颗按钮，
## 每一项都经 `STEP_ENTRIES` 记着的那条运行时入口（**本函数与 `_apply_step` 一个 state 字段都不写**）。
##
## **它为什么是「留档工具」这一类里唯一合法的「走一步」形状**（D3 纪律的直接推论）：演示 gif 要的是
## *一串*状态（第 k+1 帧是第 k 帧按下一颗按钮的结果），而在它之前 `shot_runner` 只摆得出**一个**状态。
## 缺了它，做一支世界屏 gif 的唯一办法是让脚本自己拼 N 份 state —— 那正是 D3 病灶原文说的
## 「任何『留档/对比』类工具，只要它自己拼一份给产品代码看的输入，就会分叉」。
##
## **任何一步没走成即刻停下并记 error**（G5）→ 调用方 exit 3、不产图。**尤其不许「跳过这一步接着走」**：
## 那会产出一张少走了一步、却与请求的第 k 帧长得几乎一样的图，而 gif 里没人看得出少了哪一帧。
##
## `world_rng` 由调用方持有并跨步复用（= 运行时 Main 的 `_world_rng`，见 `injected_state` 里那段注释）。
static func apply_steps(state: Dictionary, steps: Array, item_defs: Dictionary,
		loot_tables: Dictionary, world_rng: RngService, errors: Array = []) -> Dictionary:
	for raw in steps:
		state = _apply_step(state, String(raw), item_defs, loot_tables, world_rng, errors)
		if not errors.is_empty():
			return state
	return state


## 一步 `verb[:arg]` 落进 state。**每个分支只做两件事**：把参数翻成那条真实入口要的东西、把返回值交给
## `_apply`（或对「fail-loud 返回原件深拷贝」那几个入口做一次「到底成没成」的判定）。
##
## **三个入口的失败语义是「push_error + 返回原 state 深拷贝」**（`set_loadout` / `rally` / `move_to`，
## 与 `advance_after_battle` 同族）——**返回值本身分辨不出成没成**，故各用一个「成功必然发生的副作用」判：
## 改练看 `loadout_id`、起身看 `hp_max` 降了、出行看人到没到那个 tile（同 `--after-move` 那段的判据）。
## 拿它们当「成功」会产出一张**上一步的图**：gif 里那是两帧一模一样，比一张错图更难发现。
static func _apply_step(state: Dictionary, raw: String, item_defs: Dictionary,
		loot_tables: Dictionary, world_rng: RngService, errors: Array) -> Dictionary:
	var colon: int = raw.find(":")
	var verb: String = raw if colon < 0 else raw.substr(0, colon)
	var arg: String = "" if colon < 0 else raw.substr(colon + 1).strip_edges()
	var what: String = "步骤 '%s'" % [raw]
	match verb:
		"equip":
			var eq: Variant = _step_item(item_defs, arg, what, errors)
			if eq == null:
				return state
			var eq_item: LtItemDef = eq
			return _apply(state, LtLootLedger.equip(state, eq_item, eq_item.equip_slot), what, errors)
		"unequip":
			# 槽名闭集与「该槽已空 = 幂等退化」都归 ledger（同运行时 `_on_unequip_requested` 不查目录）。
			return _apply(state, LtLootLedger.unequip(state, arg), what, errors)
		"consume":
			var cs: Variant = _step_item(item_defs, arg, what, errors)
			if cs == null:
				return state
			# **走 `SkeletonMain.consume_deltas` 而不是 `LtLootLedger.consume`**：「消耗一瓶」与「回血」
			# 必须在同一批 delta 里（那个函数存在的唯一理由，见其注释的原子性警告）。
			return _apply(state, SkeletonMain.consume_deltas(state, cs as LtItemDef), what, errors)
		"learn":
			var mn: Variant = _step_item(item_defs, arg, what, errors)
			if mn == null:
				return state
			return _apply(state, LtLootLedger.learn(state, mn as LtItemDef), what, errors)
		"build":
			var built: Dictionary = SkeletonGameState.set_loadout(state, arg)
			if SkeletonGameState.current_loadout_id(built) != arg:
				errors.append("%s 没改成（不在 BUILD_CHOICES / 尚未解锁，见上方 push_error）" % [what])
			return built
		"rally":
			var risen: Dictionary = SkeletonGameState.rally(state)
			if SkeletonGameState.player_hp_max(risen) == SkeletonGameState.player_hp_max(state):
				errors.append("%s 没起成（玩家还站得起来 / 上限已折到底，见上方 push_error）" % [what])
			return risen
		"travel":
			return _travel_step(state, arg, item_defs, loot_tables, world_rng, errors)
		"battle":
			return after_battle(state, arg, item_defs, loot_tables, world_rng, errors)
	# `STEP_ENTRIES` 里有、这里没实现（两处漂了）。参数层已挡掉「动词拼错」，故走到这里只可能是本文件内部
	# 不一致 —— 报得像内部不一致，别报成用户的错。`test_shot_runner` 有一条覆盖门先红。
	errors.append("%s 的动词在 STEP_ENTRIES 里有登记、但 _apply_step 没实现它（两处漂了）" % [what])
	return state


## `travel:<tile_id>` = **玩家按下一颗邻接按钮**：走过去，途中触发了遭遇就把那一场打完
## （`SkeletonMain._on_move_requested` 的非路由部分逐行同构 —— 那里也是 `move_to` 之后立刻
## `_enter_world_battle(result.encounter)`）。
##
## **触发哪一场不由配方指定**（见 `STEP_ENTRIES` 的 `travel` 段）：`move_to` 的返回值说是哪一场就是哪一场，
## 追捕覆盖出行遭遇那条规则也照它的（`ClLawSim.roll_pursuit`，`move_to` 内部）。
##
## **未装配的遭遇在这里是 error、而运行时是「不打、回世界屏」**（唯一一处刻意的分歧，照实记）：运行时那样
## 处理是对的（不该因为内容缺一个 `encounter_id` 就让玩家走不了路），但对留档工具，「请求的那一帧本该有一场
## 仗、结果没打」正是 G5 要杀的静默降级 —— 宁可一张图都不产。
static func _travel_step(state: Dictionary, tile_id: String, item_defs: Dictionary,
		loot_tables: Dictionary, world_rng: RngService, errors: Array) -> Dictionary:
	var result: Dictionary = SkeletonGameState.move_to(state, tile_id, world_rng)
	var moved: Dictionary = result["state"]
	if String(moved.get("player_tile", "")) != tile_id:
		errors.append("步骤 'travel:%s' 没走成（tile 不存在 / 不可达 / 玩家力竭 / 世界结算被拒，见上方 push_error）" % [tile_id])
		return moved
	var enc: String = String(result.get("encounter", ""))
	if enc.is_empty():
		return moved          # 一路太平（运行时此时也只是回世界屏）
	return after_battle(moved, enc, item_defs, loot_tables, world_rng, errors)


## 一个 `item.*` 参数 → 目录里的 def，**或 null 且记一条 error**（拼错的 id 在这里就得停，理由同
## `injected_state` 里那段「目录校验必须在 grant 之前」：不查目录的话拼错的 id 会一路成功、只是什么都没发生）。
static func _step_item(item_defs: Dictionary, item_id: String, what: String, errors: Array) -> Variant:
	var def: Variant = item_defs.get(item_id, null)
	if def == null:
		errors.append("%s 的 '%s' 不在物品目录（拼错了？）" % [what, item_id])
		return null
	return def


## `--after-battle <enc.* id>`：**真打一场**，把战果落进注入的 state（返回打完之后的 state）。
##
## **为什么必须是一个注入参数而不是手搓 hp**（D3 纪律的直接推论）：D-2 让 hp 跨场持久、D-13 让力竭禁掉
## 出行/搜刮/作恶/迎战四组按钮并给出两档死局文案 —— 这两个状态是本阶段最值得留档的，而在此之前
## `shot_runner` 手上只有满血的 `new_game()`，**摆不出来**。手写一句 `state.player.stats.hp = 0` 能出图，
## 但那是「留档工具自己拼一份给产品代码看的输入」的又一次复发（D3 病灶原文）：它绕过 `record`/`next_seed`/
## `defeated`/追捕回写，产出的是一份**真实游戏里不存在**的 state —— 血是 0，战绩却是 0 胜 0 负 0 场。
##
## **走的是运行时逐行同一条路**（`SkeletonMain._enter_world_battle` 的非路由部分）：
##   ① 力竭前置 `can_act`（D-13 的结算闸——0 血迎战是一按必输，运行时挡它，注入也必须挡）
##   ② `SkeletonMain.world_battle_setup`（追捕 flee 换 kit + 装备投影 + 世界叙事名）
##   ③ `SkeletonMain.battle_context`（**全 lab 唯一的 `BattleSim.resolve` 调用点**，D-10；本函数不另调）
##   ④ **战后搜身**（Q-2）：`SkeletonGameState.battle_spoils`（`BATTLE_SPOILS` 登记的那张既有掉表 →
##      `LtLootSystem.roll`（**loot 命名流**）→ `LtLootLedger.grant` → `Reducer.apply`），同 `_take_spoils`
##   ⑤ 追捕遭遇 → `ClLawSim.resolve_pursuit` 回写 wanted/law_heat
##   ⑥ `SkeletonGameState.advance_after_battle(state, report.outcome)`（hp 落盘 + 战绩 + +1/+1）
## 不做的只有两件**属于场景树/磁盘**的事：`goto(BATTLE)` 与 `_persist()`（本工具零磁盘副作用）。
##
## **④ 是 2026-07-31 补接的，而它落后了整整一棒（Q-1 → Q-2）** —— 病灶与判据见类注释「D3 的第二种
## 形状：不是分叉，是落后」。**`loot_tables` / `world_rng` 刻意没有缺省值**（同 `loop_sim_runner._fight`
## 那两个必填参数的理由，Q-1 §9.4）：缺省值 = 「这条工具上战利品静默不发生」，而那正是本次修掉的东西 ——
## 一个能编译、能出图、只是行囊少一份的调用点，没有任何门看得见它。
## **`world_rng` 必须是调用方跨步复用的那一个实例**（= 运行时 Main 的 `_world_rng`）：战利品掷的是
## `loot` 流，每次现开一个新实例 = 每一场都从游标 0 起掷 —— 走两步之后搜出来的东西必然与运行时不同。
##
## 战斗种子 = `next_seed(state)`（同运行时；`--seed` 是**世界流**的种子，不喂这一场——两者混用会让
## 「移动到哪里」与「那一场怎么打」互相牵连，`--after-move` 一改战果就变）。
##
## **每一步装不出来都往 `errors` 追加并原样退回**（G5）→ 调用方 exit 3、不产图。**尤其不许**在打输/
## 打不成时静默回落到「没打过」的满血 state：那正是 G5 要杀的「构图正常但不是你要的那个状态」。
static func after_battle(state: Dictionary, enc_id: String, item_defs: Dictionary,
		loot_tables: Dictionary, world_rng: RngService, errors: Array = []) -> Dictionary:
	var rich := RichInventory.is_valid(state.get(SkeletonGameState.INVENTORY_KEY))
	if not SkeletonGameState.can_act(state):
		errors.append("--after-battle '%s' 打不成：注入的玩家已力竭（气血 %d/%d），运行时同样挡住（D-13）" % [
			enc_id, SkeletonGameState.player_hp(state), SkeletonGameState.player_hp_max(state)])
		return state
	var setup: EncounterSetup = SkeletonMain.world_battle_setup(enc_id, state, item_defs)
	if setup == null:
		errors.append("--after-battle '%s' 装配失败（见上方 push_error：触发器缺失 / 未装配 / 模板加载失败 / 装备投影被拒）" % [enc_id])
		return state
	var ctx: Dictionary = SkeletonMain.battle_context(setup, SkeletonGameState.next_seed(state),
		SkeletonMain.battle_role_for_world(enc_id))
	var report_v: Variant = ctx.get("report", null)
	if typeof(report_v) != TYPE_DICTIONARY or (report_v as Dictionary).is_empty():
		errors.append("--after-battle '%s' 没跑出战报（BattleSim.resolve 返回空）" % [enc_id])
		return state
	var report: Dictionary = report_v
	# **④ 战后搜身（Q-2 补接）** —— 逐行同 `SkeletonMain._take_spoils`：`enc.*` → `BATTLE_SPOILS` 登记的
	# `loot.*` → 目录里查得那张表 → `SkeletonGameState.battle_spoils`（打赢才掷；`LtLootSystem.roll` 走
	# **loot 命名流** → `LtLootLedger.grant` → `Reducer.apply`）。**本文件不写一条掉落规则**——
	# 另抄一份判据（谁掉、掉几件、赢没赢才掉）就是 D3 病灶本身，而这一次的病正是「没抄，但也没跟上」。
	# 位置与运行时相同（追捕回写与战果落账**之前**）。三批 delta 路径两两不相交（本步只碰
	# `inventory.owned`），故顺序对终态无影响；写成一样只是不给后来者留一个「这里为什么换了顺序」的问号。
	var spoils_table_id: String = SkeletonGameState.battle_spoils_table_id(enc_id)
	if not spoils_table_id.is_empty():
		# **「登记了却查不到」在这里是 error，而运行时只是 push_error 后照常把仗打完**（第二处刻意的
		# 分歧，同 `_travel_step` 那一处，理由也同）：运行时那样处理是对的（不该因为 loot 目录缺一张表
		# 就让玩家白打一场），但对留档工具，产出的会是一张**行囊比真实游戏少一份**的正常图 ——
		# 正是本函数这次要修的那个形状，故宁可一张图都不产（G5）。
		if not loot_tables.has(spoils_table_id):
			errors.append("--after-battle '%s' 登记的战利品表 '%s' 不在 loot 目录（内容缺失/加载失败）—— 接着截出来的行囊会比真实游戏少一份" % [
				enc_id, spoils_table_id])
			return state
		# `battle_spoils` 的三条合法退化（没赢 / 空表 / 玩家形状不对）与 fail-loud 回滚都在它自己里面，
		# 且两者都返回「原 state 深拷贝 + 空 items」——**返回值分辨不出是哪一种**，故这里不另立判据
		# （立了就得替它复述一遍「什么时候该掉」，那正是上面那条纪律禁的）。真出错时它自己 push_error。
		state = SkeletonGameState.battle_spoils(
			state, enc_id, String(report.get("result", "")), loot_tables[spoils_table_id],
			world_rng, RichCatalog.load() if rich else {})["state"]
	# 追捕回写（仅追捕遭遇，同 `_enter_world_battle`：排在战果落账之前）。
	if SkeletonMain.is_pursuit_enc(enc_id):
		var tile_id: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
		state = _apply(state,
			ClLawSim.resolve_pursuit(state, String(report.get("result", "")), tile_id),
			"追捕战后回写 '%s'" % [enc_id], errors)
		if not errors.is_empty():
			return state
	var outcome: Variant = report.get("outcome", {})
	var fought_before: int = int(state.get("battles_fought", 0))
	var next: Dictionary = SkeletonGameState.advance_after_battle(
		state, outcome if outcome is Dictionary else {})
	# `advance_after_battle` 的失败语义是「push_error + 返回原件**深拷贝**」——返回值本身分辨不出成没成
	# （同 `move_to`，见上面 `--after-move` 那段）。故用「场次有没有 +1」这个必然副作用判定：整批原子，
	# 战果没落账时 `battles_fought` 也一定没动。**不能拿 hp 判**：打赢且零伤时 hp 本来就不变。
	if int(next.get("battles_fought", -1)) != fought_before + 1:
		errors.append("--after-battle '%s' 的战果没落账（见上方 push_error：outcome 契约字段读不出来 / Reducer 拒绝）" % [enc_id])
		return state
	if rich and (next.has(SkeletonGameState.RNG_CURSORS_KEY) or not spoils_table_id.is_empty()):
		# Rich instance provenance hashes the complete pre-state. Carry the same
		# cursor image that Main saves, so the next injected battle has that source.
		# This is a detached reducer candidate; the tool still performs no save.
		var recorded: Variant = Reducer.apply_with_dictionary_transitions(next, [], [{
			"target_path": "", "key": SkeletonGameState.RNG_CURSORS_KEY,
			"expected": next.get(SkeletonGameState.RNG_CURSORS_KEY, null),
			"value": SkeletonGameState.encode_rng_cursors(world_rng.snapshot_cursors())}])
		if not recorded is Dictionary or not SkeletonGameState.is_valid(recorded):
			errors.append("--after-battle '%s' 的掉落游标记录被拒" % [enc_id])
			return state
		return recorded
	return next


## 一批 inventory delta 落进 state（ledger 三值语义逐条落地，照 `SkeletonMain._commit_inventory`）：
## null = fail-loud（往 `errors` 记一条，调用方据此退出）；`[]` = 合法退化（已装同物）原样返回；
## 非空 = `Reducer.apply`。
##
## **本处不再 push_error**（G5）：真正的原因由 ledger/Reducer 自己 push_error 说过一遍，这里只把「哪一步
## 失败」当数据交回去 —— 让 `_initialize` 一处统一报告 + 决定退出码，也免得同一件事在 stderr 里说三遍。
static func _apply(state: Dictionary, deltas: Variant, what: String, errors: Array = []) -> Dictionary:
	if deltas == null:
		errors.append("%s 失败（见上方 push_error）" % [what])
		return state
	if (deltas as Array).is_empty():
		return state
	var next: Variant = Reducer.apply(state, deltas as Array)
	if next == null:
		errors.append("Reducer 拒绝「%s」的 delta" % [what])
		return state
	return next


## `"a,b , c"` → `["a", "b", "c"]`（顺手 strip 空白）；有空元素 / 整串为空 → null（调用方报参数错误）。
## **不校验 id 存在性**：parse_args 保持纯逻辑（不读盘、可单测），拼错的 id 由 `injected_state` 查目录后
## fail-loud（G5 起是「记 error → 非 0 退出、不产图」，不再是 push_error 后接着摆个没那件东西的状态）。
static func _split_ids(raw: String) -> Variant:
	# **allow_empty 必须留 true**（默认）：`split(",", false)` 会把空元素直接丢掉，于是 `a,,b` 静默变成
	# `[a, b]`、`""` 变成 `[]` —— 拼错的参数当作没写，人对着一张没变化的图纳闷。这里要的是 fail-loud。
	var out: Array = []
	for part in raw.split(","):
		var s: String = String(part).strip_edges()
		if s.is_empty():
			return null
		out.append(s)
	return out


## 遭遇名 → res:// 路径（同 sim_runner 的 scenario→文件惯例）。已是 res://.../.json 则原样透传。
static func resolve_encounter(name: String) -> String:
	if name.begins_with("res://") or name.ends_with(".json"):
		return name
	return ENCOUNTERS_DIR + name + ".json"


# ---------- `--scroll-to`：把折叠线以下的东西滚进画面（**渲染侧**，见类注释那一段）----------
#
# 这四个函数**全是 static 且不碰 SceneTree 的全局状态**，故 `test_shot_runner` 直接拿一棵真的世界屏
# （SubViewport 640×360 + 同步排版）调它们 —— 与「实际跑一次出图」共用同一条判据，而不是各写一份。

## 一棵屏子树里所有**当前可见且带文案**的 Control（Button / Label），前序遍历（= 屏上从上到下的顺序）。
##
## **匹配用的是屏自己产出的那串 `text`，本文件不复算一份**（D3，见类注释 ②）：`配上 X · 攻 a→b ·
## 失去词条 Y` 那串字是 `SkeletonWorldScreen._preview_text` 拼的，这里只读它拼完的结果。
## 在本文件里重写一遍「那颗按钮应该叫什么」= 两份抄件，而两份抄件会一起停在旧版本上、一起全绿。
##
## ⚠️ **`is_visible_in_tree()` 那一条是实跑第一版时补的，它不是洁癖**：世界屏有四个**常态隐藏**却
## 带着文案的节点（`%Rally` 的「勉强起身」/ `%HereEchoLabel` / `%ExposureLabel` / `%BossExposureLabel`），
## 第一版把它们也收了 —— 于是在一个没倒下的局面上 `--scroll-to 勉强起身` 会**命中一个画面上不存在的
## 节点**，滚过去、落点校验也照过，最后产出一张「构图正常、而请求的那颗按钮根本不在里面」的图。
## 那正是本工具存在的理由本身（G5），也正是 AN1 这一棒在 `RECIPES.md` 里查出 7 处的那个病。
## **一个隐藏节点从定义上就不在图里，故它不该是 `--scroll-to` 的合法目标。**
static func texted_controls(node: Node) -> Array:
	var out: Array = []
	if node is Button or node is Label:
		var c: Control = node
		if c.is_visible_in_tree() and not String(c.get("text")).is_empty():
			out.append(node)
	for child in node.get_children():
		out.append_array(texted_controls(child))
	return out


## 一串文案 + 前缀 → `{index, error}`。**0 命中与 ≥2 命中都是 fail-loud**，理由是同一个（G5）：
## 前者会截出一张「压根没滚、构图正常」的图，后者会截出一张「滚到了另一颗按钮上、构图正常」的图。
## 两张都看不出问题，而截图正是 README 与 reports/ 的证据来源。
## 报错把屏上的文案**原样列出来**——差一个字（全角/半角、`·` 与 `・`）时那是唯一能定位到人的信息。
static func scroll_target(prefix: String, texts: Array) -> Dictionary:
	var hits: Array = []
	for i in texts.size():
		if String(texts[i]).begins_with(prefix):
			hits.append(i)
	if hits.is_empty():
		return {"index": -1, "error": "--scroll-to '%s' 在这一屏上一个都没命中；屏上的文案是：%s" % [
			prefix, _quote_all(texts)]}
	if hits.size() > 1:
		var got: Array = []
		for i in hits:
			got.append(texts[int(i)])
		return {"index": -1, "error": "--scroll-to '%s' 命中 %d 个，说不清要滚到哪一个（把前缀写长一点）：%s" % [
			prefix, hits.size(), _quote_all(got)]}
	return {"index": int(hits[0]), "error": ""}


static func _quote_all(texts: Array) -> String:
	var parts := PackedStringArray()
	for t in texts:
		parts.append("'%s'" % [String(t)])
	return ", ".join(parts)


## 目标节点所在的滚动区（最近的 `ScrollContainer` 祖先），没有就 null。
static func scroll_of(target: Node) -> ScrollContainer:
	var p: Node = target.get_parent()
	while p != null:
		if p is ScrollContainer:
			return p as ScrollContainer
		p = p.get_parent()
	return null


## 把目标滚进视口。**几何全由 ScrollContainer 自己算** —— `ensure_control_visible` 正是 `.tscn` 上那个
## `follow_focus = true` 内部调用的同一个函数（`test_world_screen` 有一条门守着那条性质）。
## **本函数一行滚动算术都没有**，理由见类注释 ①。
##
## 返回错误串（空 = 请求发出去了）。**「滚没滚到」不由本函数声称**，由存盘前的 `landing_error` 量。
static func scroll_into_view(target: Control) -> String:
	var scroll: ScrollContainer = scroll_of(target)
	if scroll == null:
		return "--scroll-to 命中的 '%s' 不在任何滚动区里（它本来就钉在视口里，既滚不动也不必滚）" % [
			String(target.get("text"))]
	scroll.ensure_control_visible(target)
	return ""


## **存盘前那一刻**的落点校验：我正要存下的这一帧里，那个节点到底整个在不在画面里。
##
## **为什么不在请求滚动之后立刻量**：`ensure_control_visible` 只写滚动值，子节点 rect 要到下一次排版
## （帧尾）才更新 —— 立刻量到的是**上一帧**的位置，那条断言会以「滚动前」的几何通过或失败，两种都不算数。
## **为什么必须有它**：没有它，「滚动哪天不灵了」的表现是**照常出一张构图正常、只是没滚到的图**，
## 而这正是本工具反复在封的那一类（G5）。有了它，那种情况是退出码 4 + 一张图都不产。
static func landing_error(target: Control) -> String:
	var scroll: ScrollContainer = scroll_of(target)
	if scroll == null:
		return ""
	var t: Rect2 = target.get_global_rect()
	var v: Rect2 = scroll.get_global_rect()
	if t.position.y >= v.position.y - 0.5 and t.end.y <= v.end.y + 0.5:
		return ""
	return "--scroll-to 的目标 '%s' 没能整个进画面：它在 y=[%.0f, %.0f]，而滚动区只画 y=[%.0f, %.0f]（高 %.0f）" % [
		String(target.get("text")), t.position.y, t.end.y, v.position.y, v.end.y, v.size.y]


# ---------- SceneTree 胶水（不单测，同 sim_runner 惯例）----------

## `--scroll-to <前缀>` → 找到唯一命中的那个节点并请求把它滚进视口。返回错误串（空 = 请求发出去了）。
## **本函数只做「翻译 + 转交」**：文案从屏自己身上读、滚动交给 ScrollContainer 自己算 —— 中间没有
## 一步是本文件在替产品代码做决定（D3，见类注释 ①②）。
func _request_scroll(prefix: String) -> String:
	if _screen == null:
		return "--scroll-to 没有可搜的屏（内部不一致）"
	var nodes: Array = texted_controls(_screen)
	var texts: Array = []
	for n in nodes:
		texts.append(String((n as Control).get("text")))
	var pick: Dictionary = scroll_target(prefix, texts)
	# A tabbed WorldScreen deliberately keeps inactive pages out of the visible
	# tree. Screenshot recipes still name the product control they need, so walk
	# the four presentation tabs before declaring that the requested copy vanished.
	if not String(pick["error"]).is_empty() and _screen is SkeletonWorldScreen:
		for tab in range(1, 4):
			_screen.call("_set_active_tab", tab)
			nodes = texted_controls(_screen)
			texts.clear()
			for n in nodes:
				texts.append(String((n as Control).get("text")))
			pick = scroll_target(prefix, texts)
			if String(pick["error"]).is_empty():
				break
	if not String(pick["error"]).is_empty():
		return String(pick["error"])
	var target: Control = nodes[int(pick["index"])]
	var err: String = scroll_into_view(target)
	if not err.is_empty():
		return err
	_scroll_target = target
	print("[shot] --scroll-to 命中：'%s'" % [String(target.get("text"))])
	return ""


## 用真实产品查看按钮打开 R10-08 modal。按钮的 id metadata 由 WorldScreen 与信号连接同处创建；runner
## 不按中文名猜、不直接调用屏的私有 formatter，也不碰 Apply/state。
static func open_build_preview(screen: SkeletonScreen, loadout_id: String) -> String:
	if not (screen is SkeletonWorldScreen):
		return "--preview-build 只适用于真实 WorldScreen"
	screen.call("_set_active_tab", 1)
	var hits: Array[Button] = []
	var available := PackedStringArray()
	for node in _buttons_below(screen):
		var button := node as Button
		if not button.has_meta("build_preview_id"):
			continue
		var candidate_id: String = String(button.get_meta("build_preview_id"))
		available.append(candidate_id)
		if candidate_id == loadout_id:
			hits.append(button)
	if hits.size() != 1:
		return "--preview-build '%s' 命中 %d 个真实查看入口；可用 id：%s" % [
			loadout_id, hits.size(), ", ".join(available)]
	hits[0].pressed.emit()
	var overlay := screen.get_node_or_null("%BuildPreviewOverlay") as Control
	if overlay == null or not overlay.visible:
		return "--preview-build '%s' 的查看入口没有打开 BuildPreviewOverlay" % [loadout_id]
	print("[shot] --preview-build 已打开：", loadout_id)
	return ""


static func _buttons_below(node: Node) -> Array[Button]:
	var out: Array[Button] = []
	if node is Button:
		out.append(node as Button)
	for child in node.get_children():
		out.append_array(_buttons_below(child))
	return out


## `--scroll-to` 这一路的失败出口（同 `_initialize` 里装配失败那一段：stderr 一句、stdout 一句、不产图）。
func _bail_scroll(err: String) -> bool:
	push_error("ShotRunner: --scroll-to 失败，未产图 —— %s" % [err])
	print("[shot] 失败（未产图）：", err)
	quit(EXIT_SCROLL_FAILED)
	return true


func _bail_preview(err: String) -> bool:
	push_error("ShotRunner: --preview-build 失败，未产图 —— %s" % [err])
	print("[shot] 失败（未产图）：", err)
	quit(EXIT_PREVIEW_FAILED)
	return true


func _ensure_parent_dir(path: String) -> bool:
	var dir: String = path.get_base_dir()
	if dir.is_empty() or DirAccess.dir_exists_absolute(dir):
		return true
	return DirAccess.make_dir_recursive_absolute(dir) == OK


func _start_audio_capture(path: String) -> String:
	var audio_error: String = _audio_out_error(path)
	if not audio_error.is_empty():
		return audio_error
	if not _ensure_parent_dir(path):
		return "无法创建输出目录 '%s'" % path.get_base_dir()
	_audio_bus_index = AudioServer.get_bus_index("Master")
	if _audio_bus_index < 0:
		return "找不到 Master 音频总线"
	_audio_effect = AudioEffectRecord.new()
	_audio_effect.format = AudioStreamWAV.FORMAT_16_BITS
	_audio_effect_index = AudioServer.get_bus_effect_count(_audio_bus_index)
	AudioServer.add_bus_effect(_audio_bus_index, _audio_effect)
	_audio_effect.set_recording_active(true)
	return ""


func _finish_audio_capture() -> String:
	if _audio_effect == null:
		return ""
	_audio_effect.set_recording_active(false)
	var recording: AudioStreamWAV = _audio_effect.get_recording()
	var save_error: String = ""
	if recording == null or recording.data.is_empty():
		save_error = "Master 录音为空"
	else:
		var path: String = String(_spec.get("audio_out", ""))
		if recording.save_to_wav(path) != OK:
			save_error = "无法写入 '%s'" % path
	if _audio_bus_index >= 0 and _audio_effect_index >= 0:
		AudioServer.remove_bus_effect(_audio_bus_index, _audio_effect_index)
	_audio_effect = null
	_audio_bus_index = -1
	_audio_effect_index = -1
	return save_error


func _print_usage(err: String) -> void:
	if not err.is_empty():
		print("[shot] 参数错误：", err)
	print("用法：godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- \\")
	print("       --screen <menu|battle|world|journey|qinghe_town> --out <abs.png> [--seed N（本局 run seed，非负）] [--encounter <名>] [--world-encounter <enc.* id>]")
	print("       [--has-save] [--frames N] [--beat N] [--after-move <tile_id>] [--after-battle <enc.* id>]")
	print("       [--encounter-walk <dx,dy>]  (encounter_tile only; transient local movement before capture)")
	print("       [--encounter-patrol <seconds>]  (encounter_tile only; advance deterministic NPC patrols)")
	print("       [--audio-out <absolute.wav>]  (opt-in Master-bus capture; absent = no recording)")
	print("       [--owned <item.*[,item.*...]>] [--equip <item.*[,item.*...]>] [--learn <item.manual.*[,...]>]")
	print("       [--steps <verb[:arg][,verb[:arg]...]>]  动词：", ", ".join(PackedStringArray(STEP_ENTRIES.keys())))
	print("       [--scroll-to <按钮/标签文案前缀>]（world；把折叠线以下的那一颗滚进画面再截）")
	print("       [--preview-build <loadout_id>]（world；打开真实 build 查看 modal，不 Apply）")
	print("  注意：不要加 --headless（截图需真 framebuffer）。")
	print("  退出码：0 出图 / 2 参数错 / 3 装配失败 / 4 --scroll-to 失败 / 5 --preview-build 失败 / 1 IO 失败。")
