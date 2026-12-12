class_name SkeletonWorldScreen
extends SkeletonScreen

const Ui = preload("res://assets/themes/jianghu_ui.gd")
## 世界屏（WT7a：地基——「世界地图/出行循环」2026-07-19 用户拍板移入 skeleton 范围）。列出当前 tile
## 与其邻接 tile，玩家点邻接 tile 移动过去。**先不判定遭遇**：TravelResolver 内部仍会按 world 流真实
## 掷骰产生 events（tile 挂 encounter_tables 时），本屏与 `SkeletonGameState.move_to` 刻意不消费/不路由
## 到战斗屏——出行→战斗竖切归 WT7b。
##
## **本屏很薄，同 SkeletonBattleScreen 分工**：移动请求只发 `move_requested(tile_id)` 信号交给 Main，
## 自己不碰 TravelResolver/WorldTick/Reducer（那是「结算」，Main 算完新 state 后重新 `goto` 本屏，屏
## 只负责把已经算好的 state 摆出来）。读世界网格（`SkeletonGameState.assemble_world_grid`）只为
## **展示**当前 tile/邻接 tile 列表，是只读查询，不是结算——同 battle_screen 直接调
## `BattleSim.resolve()` 渲染战报是「查/播」不是「算」的同一分工原则。
##
## 屏不持有 SaveManager/RngService：state 经 `enter(context.state)` 收（Main 是 GameState 唯一持有者，
## 见 main.gd 类注释），本屏只存不再自己读盘/开流。
##
## ## `%Box` 的区块顺序（D-21，2026-07-26）——**它是这一屏的公共形状，不是排版细节**
##
## **病灶**：重排之前「可去之处」是 `%Box` 的**最后两个**节点，而内容最小高 488px vs 折叠线 y=332
## （滚动区可视底边）→ 它**恒在折叠线以下**。「去哪」是玩家**每一回合必做**的动作，他却每次都要
## 滚过装备/参悟/武学/作恶才找得到它。**这一屏的信息层级把最常用的东西放在了最不容易够到的位置。**
## 附带后果：D-18 的匪患披露做完了、数据也对，但**一张截图都拍不到**（截图不滚动）。
##
## **新顺序分两段，分界线就是「这一区会不会随行囊变长」**：
##
## 上半段（**全部固定高度**，故恒在折叠线以上——实测首颗邻接按钮顶边 y=68，三种行囊状态同值）：
##   1. `DayLabel` 天数 + 气血：**每回合第一件要读的事**。气血是整局的有限预算（D-2），
##      而力竭与否直接决定下面每一颗按钮按不按得动（D-13），所以它必须先于任何动作。
##   1b. `RecoveryPanel` 随身恢复（**DEMO-V1-RECOVERY-1**，`visible = false` 常态隐藏）：HP0 且现有
##      `consumables` 中真有可用回血药时，把原本住在下半段的同一颗服用动作临时提升到气血行之后；
##      不复制按钮、不选“最佳药”、不自动执行。另有一颗纯焦点导航通往既有行装/武学区。
##   1c. `Rally` 勉强起身（**X6**，`visible = false` 常态隐藏）：仍紧贴恢复面，因为它是永久折损
##      气血上限的另一条路。无药时它是首个恢复动作；有药时排在可逆恢复之后但同屏、价签一字不减。
##      两个隐藏节点在站得住的常态均不参与布局。
##   2. `WantedLabel` 通缉：**它是「去哪」这个决定的直接输入**，不是背景装饰 ——
##      wanted 档位 + 目的地 law_heat 决定移动时会不会被六扇门追捕（`ClLawSim.roll_pursuit`）。
##   3. `HereLabel` 所在：选路的**原点**（地名 + 可见度）。与下一区是一对：「你在 X」→「可去 Y、Z」。
##   3a. `HereEchoLabel` 此地（**Q-3**，`visible = false` 常态隐藏）：这一格与**另一格**之间那条
##      已经存在的机制关系（共用掉表的两个水龙头 / 秘籍的出处）。**紧贴「所在」**，因为它接着
##      那一行往下说同一件事：「你在乱葬岗」→「而乱葬岗打赢掉的就是废镖局搜出来的那一批」。
##      它点到的那一格今天恰好总是**下面「可去之处」里的一颗按钮**（两对格子都相邻），
##      于是这句话读完抬眼就能按 —— 本文件有一道门钉着这条性质。隐藏时不占布局。
##   3b. `ExposureLabel` 身上（**R2**，`visible = false` 常态隐藏）：行装带来的元素抗性/罩门。
##      **它排在这里而不是行装区，是 D-21 那条错位的正面处理**：「出门前该穿什么」这个决定读的是
##      折叠线**以上**的那几行，而行装区恒在**以下**。把 0~25 个按钮的行装区搬上来会顶掉「去哪」
##      （D-21 明令禁止），故搬上来的是**那身行装的一个后果**：一行、定高、只在真有敞口时出现。
##      读起来是一串：「你在哪」→「你身上带着什么」→「可去之处」。隐藏时不占布局（同 `Rally`）。
##   4. `NeighborsTitle` / `NeighborsBox` **可去之处**：本棒的落点。
##      它是这一屏**唯一无条件、每回合都在**的动作（搜刮可能此地无掉表/今日已搜过，行装可能空，
##      强敌可能不在此地），也是**唯一推进天数**的动作 —— 一切别的事都要靠它才发生。
##      紧跟上下文三行 = 玩家读完自己的状态，下一眼就是那份选择。
##      **W-1 起每颗按钮上第一格是这一步的价钱**（`路上 N 天`，见 `_travel_text`）——
##      上一条括号里那句「唯一推进天数的动作」此前只写在这段注释里，屏上一个字都没有。
##   5. `LootLabel` / `LootFound` / `Scavenge` 就地搜刮：同为高频，但**条件性**（此地可能没东西可搜、
##      或今日已搜过），故排在无条件动作之后。它那一行还带「行囊 N 件」，正好引出下半段的行装区。
##   6. `BossLabel` / `BossExposureLabel` / `BossFight` 强敌：固定三节点，且它**说的是一个去处**
##      （「强敌在黑风寨山脚」）—— 与出行决策同类信息，留在上半段；但真按得动只在站对格子那一次，
##      故排在搜刮之后。**AP1 起 `BossLabel` 那一行末尾多一格「曾放倒 N 人次」**（`≥1` 时才出现），
	##      它保留为可重复的历史行；R10-10 的明确切片结论另在固定 `%CompletionLabel`，两者都零新状态。
	##      人次早就在 `record.defeated` 里，见 `_refresh_boss` 与 `SkeletonBattleLog.UI["boss_cleared"]`。
##   6a. `BossExposureLabel` 强敌身上（**Q-4**，`visible = false` 常态隐藏）：那个 boss 自己挂着的词条
##      对各属性是几（`金刚不坏（罩门畏雷） 畏雷 -100%`）+ 一句诚实边界。**夹在名字与「挑战」之间**，
##      因为它注解的正是那颗按钮：读序是「强敌是谁」→「他身上有什么」→「打不打」。
##      **只在玩家站在 boss 那一格时出现**（判据 = 「挑战」按钮那同一个 `here`），理由见
##      `_refresh_boss_exposure`。隐藏时不占布局。
##   7. `BuildTitle` / `BuildLabel` / `BuildBox` **武学**（战前 build 选择）：**X1（2026-08-01）从下半段
##      第 9 区搬上来的**，理由见下面「X1 订正」那一段。**它是定长区**：按钮数恒等于
##      `SkeletonGameState.BUILD_CHOICES.size()`，与行囊里有什么、玩到第几天全都无关。
##      **紧跟「强敌」**是因为这两区连起来读正是 charter 那句核心乐趣验证句：
##      `强敌身上：金刚不坏（罩门畏雷） 畏雷 -100%` → `武学：… · 元素一击·奔雷破罡（需参悟 雷音拳谱）`
##      ——「打这个 boss 要换这套武学，而这套武学要那本秘籍」在同一眼里读得完。
##
## 下半段（**长度随行囊/进度变化**，允许滚动 —— 满目录时这一段有 25+ 个按钮）：
##   8. `Equip*` 行装（配上 / 卸下 / **服用**）：下半段里最常用的一区（受伤就要嗑药），故排第一。
##   9. `Learn*` 参悟：拿到秘籍才有得学，**长度随行囊变**（0~4 颗按钮，上界 = 目录里的秘籍本数）。
##  10. `Crime*` 作恶：**可选玩法**（犯案 → 通缉 → 被追捕），频率最低，且是唯一「主动给自己找麻烦」
##      的动作 —— 放在最后既符合频率，也让它不至于被误按。
##
## ## X1 订正（2026-08-01）：武学区被分错了半段，而分界判据自己就说得出这件事
##
## **D-21 立的分界线是「这一区会不会随行囊变长」**（上面那一句，也写在 CONTRACT）。
## 武学区**不会** —— 它恒有 `BUILD_CHOICES.size()` 颗按钮。它当初被放进下半段靠的是**另外两条**理由
## （「与参悟成对」「两者都是低频」），而那两条今天都站不住：
##   · **「低频」**：它正是 charter 核心乐趣验证句里的那个动作（「为了打一个 boss，愿意去刷一个地点、
##     **换一套 build**」）。一个被写进项目验收句的动作不能靠「频率低」排到滚动区外面。
##   · **「与参悟成对」**：参悟是**变长**区、武学是**定长**区，把定长的钉在变长的后面 =
##     **让定长区的位置随行囊漂移**。这正是 D-21 那条推论要防的事，只是当初防的是「可去之处」。
##
## **实测（X1，同一条 headless 量法）**：新游戏第 0 天四颗按钮在 y=300..342（折叠线 y=332，
## 第二行两颗被裁）；**行囊里只要有 1 件可装备的东西，四颗全部掉到 y=336 以下 = 一颗都看不见**；
## 2 件时连「武学」这个标题都没了。而新玩家**第一颗按得动的按钮**（清河镇「就地搜刮」）的掉表
## `loot.qinghe.market_common` **保底给一件 `item.curio.zhenlei_fu`**（镇雷符，trinket 槽，**同样可装备**）——
## ⚠️ 原为 `item.weapon.old_iron_sword`，NN1 `7d818eb` 换掉，因为那把剑对 boss 值 **+43pp**、
## 把 charter 那条核心假设打成假的。**「保底是可装备物」这个前提没变**（换成 curio 槽正是为了保住它），
## 故下面这一段的结论逐字仍然成立。
## 也就是说：**这一区只在玩家什么都还没做的那一屏可见，他做的第一件事就会把它推出视野。**
##
## **搬上来不违反 D-21 的推论**（「任何新的**可变长度**区块只准加在下半段」）：它不是可变长度区块。
## 搬完之后上半段仍全是定长节点，「可去之处」首颗按钮顶边 y=68 一位没动。
## **参悟与武学的因果不靠相邻维持，靠既有的重建路径维持**：按下「参悟」→ Main 重建世界屏 →
## 新的一屏从顶端开始 → 刚解锁的那颗「改练 …」就亮在折叠线以上（同 R2 那条闭环论证）。
## 门：`test_world_screen.test_switching_your_build_sits_above_the_fold`。
##
## **为什么这条顺序值得有一道自己的门**：`BOX_CHILDREN` 那道 drift 门（有序比对）确实会在换序时红，
## 但它的红字只说「清单漂了」，**不说「可去之处掉到折叠线以下了」** —— 那正是本仓库反复栽的
## 「门看起来在守、但给不出信号」。故另有 `test_world_screen.test_where_to_go_next_sits_above_the_fold`
## 直接断言那颗按钮的**坐标**。**注意它不能写成高度断言**：重排不改变 `%Box` 的内容总高
## （子节点一个不多一个不少），任何「总高 < 某值」的断言在重排前后逐值相同，永远不红。

## `stat_preview.changes` 里速度那一项的键（S1）。**属性键的权威在 `LtItemDef.STAT_MOD_KEYS`**
## （Main 的 `_projection_diff` 就是按那张表生成 `changes` 的），这里只是给「哪一项是速度」起个名字，
## 免得判据写成一个散落在函数体里的裸字符串。**不是中文，故不进 `SkeletonBattleLog`**
## （那张表只收 UI 文案；`STAT_TEXT` 收的是 `speed → 速` 的译名，不是判据）。
const SPEED_STAT: String = "speed"
const SECTION_GOLD := Ui.BRASS
const CHIP_INK := Ui.INK
const TAB_MAP := 0
const TAB_BUILD := 1
const TAB_INVENTORY := 2
const TAB_ACTIONS := 3


## Pure chrome: section captions get a gold rule, the rival chip gets an ink plate.
## Every box is zero-content-margin/expand-only so no node changes size and the
## D-21 fold coordinates stay exactly where their gates pin them.
func _section_rule() -> StyleBoxFlat:
	var rule := StyleBoxFlat.new()
	rule.draw_center = false
	rule.border_width_bottom = 1
	rule.border_color = Color(SECTION_GOLD.r, SECTION_GOLD.g, SECTION_GOLD.b, 0.45)
	rule.set_content_margin_all(0)
	rule.expand_margin_bottom = 1
	return rule


func _chip_plate() -> StyleBoxFlat:
	var plate := StyleBoxFlat.new()
	plate.bg_color = CHIP_INK
	plate.set_border_width_all(1)
	plate.border_color = Color(SECTION_GOLD.r, SECTION_GOLD.g, SECTION_GOLD.b, 0.5)
	# The chip owns a row of its own now, so it can afford real padding: it is no
	# longer a floating overlay whose box had to stay inside someone else's line.
	plate.content_margin_left = 4.0
	plate.content_margin_right = 4.0
	plate.content_margin_top = 2.0
	plate.content_margin_bottom = 2.0
	return plate


func _style_sections() -> void:
	var titles: Array[Node] = [%RecoveryTitle]
	for title_name in ["NeighborsTitle", "BuildTitle", "EquipTitle", "LearnTitle", "CrimeTitle"]:
		titles.append((%Box as Node).get_node(String(title_name)))
	for title in titles:
		var label := title as Label
		label.add_theme_font_override("font", Ui.TITLE_FONT)
		label.add_theme_font_size_override("font_size", Ui.HEADING_SIZE)
		label.add_theme_color_override("font_color", Ui.TEXT)
		label.add_theme_stylebox_override("normal", _section_rule())
	(%RivalLabel as Label).add_theme_stylebox_override("normal", _chip_plate())

## **教「改练武学」那几套的秘籍出自哪一张掉表**（Q-3；`此地` 那一行第三句的唯一输入）。
##
## **它是本屏唯一一处「写死的内容端点」，所以这段注释欠一个交代。** 另外两句话屏都推得出来
## （`BATTLE_SPOILS` × `WorldGrid` 里的 `loot_tables`，全在 `_state` 里），**这一句推不出来**：
## 「哪张掉表里有秘籍」要读 `loot_lab/data/loot/*.json` 的 `entries` 与 `items/*.json` 的
## `learn_skill_id`，而**屏不加载任何数据**（本文件从头到尾的分工：Main 持有内容、屏只摆已经算好的东西），
## 把那两份目录接进来要给 `SkeletonMain.world_context` 加一个键 + 一份注入目录 —— `main.gd` 不在本棒 owns。
##
## **于是这一句的强度靠一道门顶着，而不是靠这行常量本身**：
## `test_world_screen.test_q3_the_manual_line_names_a_table_that_really_teaches_those_builds`
## 拿**真 JSON** 逐条验：`SkeletonGameState.BUILD_UNLOCK_SKILL` 里每一个非空 `skill.*`，
## 都必须有一本 `learn_skill_id` 指向它的秘籍**真的躺在本表的 entries/guaranteed 里**。
## 把 `leiyin_quan_pu` 从 `temple_relic.json` 里删掉 → 那道门当场红，红字写的是「屏上那句话现在是假的」。
## **这就是「比对断言的强度 = 较弱那一侧离真身有多远」在这里的落地**：弱的那一侧就是本行，
## 而门比的正是本行与真内容 —— 不是拿我自己抄的第二张表去验第一张。
##
## **不是新增 ID**（`loot.qinghe.temple_relic` 是 loot_lab 既有内容，`docs/ids_and_tags.md` 早已登记）。
const BUILD_MANUAL_LOOT_TABLE: String = "loot.qinghe.temple_relic"

## Stable data-transfer vocabulary supplied by Main. The screen validates and
## renders this shape, but never reaches into combat definitions or libraries.
const BUILD_PREVIEW_KEYS: PackedStringArray = [
	"loadout_id", "strengths", "costs", "element", "qi",
]
const RECOVERY_ENTRY_KEYS: PackedStringArray = [
	"id", "display_name", "heal", "satiety", "usable", "count", "waste", "satiety_waste",
	"is_food", "hp_before", "hp_after", "hp_cap",
	"satiety_before", "satiety_after", "satiety_cap",
]
const PREVIEW_CODE_STANCE := "stance_mode"
const PREVIEW_CODE_SLOT := "slot_fact"
const PREVIEW_CODE_PASSIVE := "passive_fact"
const PREVIEW_CODE_SLOT_COST := "slot_cost"
const PREVIEW_CODE_PASSIVE_BUDGET := "passive_budget"
const PREVIEW_CODE_ELEMENTS := "declared_skill_elements"
const PREVIEW_CODE_QI := "per_slot_qi_cost"

## Request a read-only B01 source mapping inspection for the current rival tile.
signal rival_preflight_requested

@onready var _day_label: Label = %DayLabel
@onready var _hud_location: Label = %HudLocation
@onready var _hud_day: Label = %HudDay
@onready var _hud_vitals: Label = %HudVitals
@onready var _hud_resources: Label = %HudResources
@onready var _hud_law: Label = %HudLaw
@onready var _map_tab: Button = %MapTab
@onready var _build_tab: Button = %BuildTab
@onready var _inventory_tab: Button = %InventoryTab
@onready var _action_tab: Button = %ActionTab
@onready var _transition_overlay: ColorRect = %TransitionOverlay
@onready var _transition_text: Label = %TransitionText
## R10-10 completion is a dedicated fixed header outside `%Scroll`. It is normally hidden (zero layout cost),
## and it consumes only Main's `boss.completed` projection; this screen never reads record/state to infer it.
@onready var _completion_label: Label = %CompletionLabel
@onready var _intent_label: Label = %IntentLabel
## X6「勉强起身」按钮。**常态 `visible = false`**（`.tscn` 里就是隐藏的）：它只在玩家倒下那一刻出现。
## **隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算**，故它对「没倒下」的每一屏是**零布局成本**
## （实测：新游戏内容最小高仍 488px、「可去之处」首颗按钮顶边仍 y=68）。
@onready var _scroll: ScrollContainer = %Scroll
@onready var _recovery_panel: PanelContainer = %RecoveryPanel
@onready var _recovery_title: Label = %RecoveryTitle
@onready var _recovery_actions: VBoxContainer = %RecoveryActions
@onready var _recovery_prepare: Button = %RecoveryPrepare
@onready var _rally: Button = %Rally
@onready var _wanted_label: Label = %WantedLabel
@onready var _here_label: Label = %HereLabel
## Q-3「此地」一行（这一格与另一格之间那条已经存在的机制关系）。**常态 `visible = false`** ——
## 同 `%Rally` / `%ExposureLabel` 的处理：**隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算**，
## 故对「无话可说」的那几格（清河镇 / 竹林道 / 黑风寨山脚，见 `_echo_parts`）是零布局成本。
@onready var _here_echo_label: Label = %HereEchoLabel
## R2「身上」一行。**常态 `visible = false`**（`.tscn` 里就是隐藏的），只在玩家身上真有非零元素抗性
## 时出现 —— 同 `%Rally` 的处理：**隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算**，故它对
## 「没穿带抗性的东西」的每一屏是零布局成本（新游戏内容最小高与「可去之处」首颗按钮的顶边均逐值未变）。
@onready var _exposure_label: Label = %ExposureLabel
@onready var _crime_box: VBoxContainer = %CrimeBox
@onready var _neighbors_box: VBoxContainer = %NeighborsBox
@onready var _world_map_panel: Control = %WorldMapPanel
@onready var _map_viewport: Control = %MapViewport
@onready var _drawer_backdrop: Control = %DrawerBackdrop
@onready var _page_margin: Control = $Margin
@onready var _log_dialog: Control = %LogDialog
@onready var _map_context_copy: BoxContainer = %MapContextCopy
@onready var _scene_backdrop: TextureRect = %SceneBackdrop
@onready var _route_detail: Label = %RouteDetail
@onready var _loot_label: Label = %LootLabel
@onready var _loot_found_label: Label = %LootFound
@onready var _scavenge: Button = %Scavenge
@onready var _encounter_entry_button: Button = %EncounterEntry
@onready var _equip_label: Label = %EquipLabel
@onready var _equip_box: VBoxContainer = %EquipBox
@onready var _learn_label: Label = %LearnLabel
@onready var _learn_box: VBoxContainer = %LearnBox
@onready var _build_label: Label = %BuildLabel
## **HFlowContainer 而非 VBox**（同区其它按钮区是 VBox）：候选 build 是「四选一」的横向选择器，
## 竖排四个长按钮会把 640x360 的一屏顶掉一大截（实测 Box 最小高 464 > 可视 352），横排折行省两行。
@onready var _build_box: HFlowContainer = %BuildBox
@onready var _boss_label: Label = %BossLabel
## Q-4「强敌身上」一行。**常态 `visible = false`**（同 `%Rally`/`%ExposureLabel`/`%HereEchoLabel`）——
## 它只在玩家**站在 boss 那一格**且那个 boss 真挂着带 `resists` 的词条时出现，故没站在破庙的每一屏
## （新游戏站的清河镇也在内）零布局成本：隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算。
@onready var _boss_exposure_label: Label = %BossExposureLabel
@onready var _boss_preparation_label: Label = %BossPreparationLabel
@onready var _boss_fight: Button = %BossFight
@onready var _rival_label: Label = %RivalLabel
@onready var _rival_fight: Button = %RivalFight
@onready var _back: Button = %Back
@onready var _build_preview_overlay: ColorRect = %BuildPreviewOverlay
@onready var _build_preview_header: Label = %BuildPreviewHeader
@onready var _build_preview_note: Label = %BuildPreviewNote
@onready var _build_preview_tabs_box: HFlowContainer = %BuildPreviewTabs
@onready var _build_preview_scroll: ScrollContainer = %BuildPreviewScroll
@onready var _build_preview_strengths: Label = %BuildPreviewStrengths
@onready var _build_preview_costs: Label = %BuildPreviewCosts
@onready var _build_preview_elements: Label = %BuildPreviewElements
@onready var _build_preview_qi: Label = %BuildPreviewQi
@onready var _build_preview_apply: Button = %BuildPreviewApply
@onready var _build_preview_close: Button = %BuildPreviewClose
@onready var _rt_spar_receipt_overlay: ColorRect = %RtSparReceiptOverlay
@onready var _rt_spar_receipt_title: Label = %RtSparReceiptTitle
@onready var _rt_spar_receipt_meta: Label = %RtSparReceiptMeta
@onready var _rt_spar_receipt_hp: Label = %RtSparReceiptHp
@onready var _rt_spar_receipt_qi: Label = %RtSparReceiptQi
@onready var _rt_spar_receipt_rival: Label = %RtSparReceiptRival
@onready var _rt_spar_receipt_battle_id: Label = %RtSparReceiptBattleId
@onready var _rt_spar_receipt_close: Button = %RtSparReceiptClose

var _state: Dictionary = {}
var _active_tab: int = TAB_MAP
var _tab_pages: Array[VBoxContainer] = []
## R10-11's transient Main projection. The screen still derives the detailed
## four-way HP copy from its display rows, but it does not own the definition
## used to choose the journey-level menu exit.
var _dead_end: bool = false
## 可犯罪行列表（玩家犯案入口）：Main goto WORLD 时经 context 下推的 `[{id, display_name}]`（Main 持有
## crime_defs、屏保持无数据加载，同 state 经 enter 下推的纪律）。每项一个「作恶」按钮，按下发
## crime_requested(id)。缺省空 → 无「作恶」按钮（crime_defs 加载失败时的降级，不崩）。
var _crimes: Array = []
## 上一次搜刮的**瞬态回执**（L9a/M3）：`loot` = 这次搜到的物品名与聚合货资份数（Main 已翻成玩家文案），
## `scavenged_now` = 本次重建世界屏是否紧跟着一次搜刮。两者只用于展示「搜得：…／一无所获」这一行，
## **不入 GameState**（是一次动作的结果，不是世界状态）。默认 []/false = 不是搜刮回来的，那行不显示。
var _loot: Array = []
var _scavenged_now: bool = false
## 行装面板的两份下推数据（L9b）：Main 持有 item_defs、屏保持无数据加载（同 `_crimes` 的分工）。
## `_equippables` = 行囊里可装备的物品 `[{id, display_name, slot}]`（Main 已按 id 字典序排好，确定性）；
## `_equipped_rows` = 五个固定槽的当前状态 `[{slot, id, display_name}]`（按 `LtInventory.EQUIP_SLOTS` 序，
## 空槽的 id/display_name 为空串）。**屏不查 item 目录、不判可装备性**——那是内容规则，归 Main/loot_lab。
var _equippables: Array = []
var _equipped_rows: Array = []
## S3 的两份下推数据（同 `_crimes`/`_equippables` 的分工：Main 持有内容与规则、屏保持无数据加载）。
## `_builds` = 候选 build 表 `[{id, display_name, current}]`（Main 已按 `BUILD_CHOICES` 序排好 = 确定性）；
## `_boss` = 常驻强敌挂点 `{enc_id, display_name, tile_id, here, knockdowns, completed}`（`here` = 玩家此刻是否站在
## boss 那格；**`knockdowns`（AP1）= 这一局把那一场里的人放倒过几人次**；`completed`（R10-10）= Main 已判好的
## 单一 boss 首胜投影。屏不查 state、不重算两个判据）。
## 空 = 不显示该区（Main 未下推时的降级，同 `_crimes` 空 → 无「作恶」按钮）。
var _builds: Array = []
var _build_preview_index: int = -1
var _build_preview_opener: Control = null
var _build_preview_tab_buttons: Array[Button] = []
## A full-screen ColorRect stops pointer input, but it does not remove the
## controls behind it from Godot's keyboard focus search. Preserve each exact
## mode while the build preview is open so direct grabs and directional focus
## cannot escape the modal, then restore before returning focus to the opener.
var _build_preview_outside_focus_modes: Dictionary = {}
var _boss: Dictionary = {}
var _rival: Dictionary = {}
var _rival_confirmation_armed: bool = false
## UI-local confirmation only. It never enters context/state/save and is cleared
## whenever the player leaves the challenge control or chooses another intent.
var _boss_confirmation_armed: bool = false
## G1「参悟」区的两份下推数据（同上分工）。`_learnables` = 行囊里**还没参悟过**的秘籍
## `[{id, display_name}]`（Main 已按 id 字典序排好 = 确定性，且已把「已习得的」剔掉——屏不判「学没学过」，
## 那是台账规则）；`_learned_count` = 已习得功法门数（只用于那一行汇总文案）。
var _learnables: Array = []
var _learned_count: int = 0
## D-4b「服用」按钮的下推数据（同上分工）：`[{id, display_name, heal, usable}]` —— 行囊里**能服用的**
## 恢复品（Main 已按 id 字典序排好 = 确定性，且已把「墓碑键 / 非消耗品 / 无效果的消耗品」剔干净——
## 屏不查物品目录、不判「这瓶药有没有效果」，那是内容规则）。`heal` 只用于按钮文案（回多少气血），
## `usable` = 此刻还没满血（false → 按钮仍在但 disabled，同未解锁 build 的处理）。
var _consumables: Array = []
## Item ids promoted into the first-screen recovery surface for the current
## read-only projection. They are omitted from the long equipment list so one
## physical inventory action never appears as two executable buttons.
var _recovery_item_ids: Dictionary = {}
## R2「身上」那一行的下推数据（同上分工：Main 持有内容目录与换算、屏保持无数据加载、屏一次算术都不做）：
## `[{element, bp, percent, perk_id, perk_name, ward}]` —— 玩家**此刻穿在身上**的词条对各属性的抗性/罩门，
## 按「装备遍历序 × 属性键字典序」排好（确定性）。空 = 那一行整行不出现（新游戏、没穿带抗性的东西、
## 或 Main 没下推目录时的降级）。**屏不查 status def、不判正负的含义、不换算万分比**。
var _exposure: Array = []
## Q-4「强敌身上」那一行的下推数据（形状与 `_exposure` **逐键相同** —— 两者是同一个
## `SkeletonMain._resist_rows` 产的，只是 status id 的来源不同：一边是玩家的装备投影，
## 一边是 boss 那份遭遇模板里敌方单位挂着的 `statuses`）。空 = 那一行整行不出现
## （没有进行中的游戏 / 词条目录加载失败 / 那个 boss 身上没有任何带 `resists` 的词条）。
## **屏不查遭遇模板、不查 status def、不判正负的含义、不换算万分比**（同 `_exposure` 的分工）。
var _boss_exposure: Array = []
## P2 邻接按钮那一格**回顾式战绩**的下推数据（同上分工：Main 持有内容与查表、屏只挑一句话）：
## `{tile_id: 放倒过的人次}` —— **只含真有敌方名册的 tile**（清河镇那种挂不到任何遭遇的格子
## **键根本不存在**，不是值为 0；两者对玩家是两件事，见 `SkeletonMain._tile_tally`）。
## 空 = 那一格整格不印（Main 未下推时的降级，同 `_crimes` 空 → 无「作恶」按钮）。
var _tally: Dictionary = {}
## W3 邻接按钮那一格**内力供给**的下推数据（同上分工：Main 持有内容与上下界、屏只挑一句话）：
## `{tile_id: {"player": [min, max], "enemy": [min, max]}}` —— 这一格挂着的那几场仗里，
## **两侧每回合各回多少内力**。**只含真有装配好遭遇的 tile**（清河镇那种键根本不存在，
## 不是值为 `[0,0]` —— 两者对玩家是两件事，同 `_tally` 那条区分，见 `SkeletonMain._tile_qi_supply`）。
## 空 = 那一格整格不印（Main 未下推时的降级）。**屏不查遭遇模板、不取 min/max、不判「这算不算难」**。
var _qi_supply: Dictionary = {}
## Y1「武学」那一行末尾那一截的下推数据（同上分工：Main 持有内容、查表与全部算术，屏只挑一个模板拼中文）。
## 三种形状，**互斥**（构造与理由全在 `SkeletonMain._manual_trail`，屏不判它们的优先级）：
##   · `{}` —— 那一截整格不出现（四套武学全解锁 / 没有进行中的游戏 / **脚下这一格就是出处**——
##     那一档由 Q-3 的 `%HereEchoLabel` 说「就出在此地」，两行不重复说同一件事 / 目录未注入时的降级）；
##   · `{"in_bag": N}` —— 那几本里有 N 本已经在行囊里，只差参悟；
##   · `{tile_id, display_name, days, table_id, chance_bp, chance_percent}` —— 最近的那个出处。
## **屏不取 min、不算天数、不换算万分比、也不判「哪一档该说话」**。
var _manual_trail: Dictionary = {}
var _travel_offers: Dictionary = {}
## Main supplies the expanded world's actual source graph. Local camera and
## label placement never infer an edge from a painted hex or coordinate gap.
var _map_graph: Dictionary = {}
## SE2-M4 transient market DTO.  Main owns quoting/eligibility; this screen only renders
## rows and emits side+item intent.  The receipt is one-refresh-only and never enters state.
var _market: Dictionary = {}
var _route_descriptions: Dictionary = {}
var _route_consequences: Dictionary = {}
var _map_action_buttons: Array[Button] = []
var _current_hex_display_name := ""
var _pending_route_id: String = ""
var _vignette: Dictionary = {}
var _transition: String = ""
var _encounter_entry: Dictionary = {}
## A committed Main receipt is only a one-screen presentation. It never enters
## world state, save data, RNG, or battle authority from this screen.
var _rt_spar_receipt_projection: Dictionary = {}
var _rt_spar_receipt_shown: bool = false
var _navigation_restore_request: int = 0
var _build_workspace_ready := false
var _build_workspace_open := false
var _build_workspace_modal: Control
var _build_workspace_navigation: Dictionary = {}


func enter(context: Dictionary) -> void:
	_build_workspace_ready = typeof(context.get("build_workspace_ready", false)) == TYPE_BOOL \
		and context.get("build_workspace_ready", false) == true
	_state = context.get("state", {})
	_dead_end = bool(context.get("dead_end", false))
	_crimes = context.get("crimes", [])
	_loot = context.get("loot", [])
	_scavenged_now = bool(context.get("scavenged_now", false))
	_equippables = context.get("equippables", [])
	_equipped_rows = context.get("equipped_rows", [])
	_builds = context.get("builds", [])
	_boss = context.get("boss", {})
	_rival = context.get("rival", {})
	_learnables = context.get("learnables", [])
	_learned_count = int(context.get("learned_count", 0))
	_consumables = context.get("consumables", [])
	_exposure = context.get("exposure", [])
	_boss_exposure = context.get("boss_exposure", [])
	_tally = context.get("tally", {})
	_qi_supply = context.get("qi_supply", {})
	_manual_trail = context.get("manual_trail", {})
	_travel_offers = context.get("travel_offers", {})
	var map_graph_v: Variant = context.get("map_graph", {})
	_map_graph = (map_graph_v as Dictionary).duplicate(true) if map_graph_v is Dictionary \
		else {"invalid": true}
	_vignette = context.get("vignette", {})
	_transition = String(context.get("transition", ""))
	_market = context.get("market", {})
	_encounter_entry = context.get("encounter_entry", {})


## Main may carry this local navigation across an inventory/save remount. It is
## not a world context fact and cannot authorize any inventory operation.
func navigation_snapshot() -> Dictionary:
	if not is_node_ready() or not is_inside_tree() or is_queued_for_deletion():
		return {}
	var snapshot := {"tab": _active_tab, "scroll": _scroll.scroll_vertical}
	var focused := get_viewport().gui_get_focus_owner() as Control
	if focused != null and focused.name == "BuildWorkspaceOpen":
		snapshot["build_workspace_opener"] = true
	if focused != null and _equip_box.is_ancestor_of(focused) \
			and focused.has_meta("equipment_action"):
		snapshot["equipment_action"] = String(focused.get_meta("equipment_action"))
		snapshot["item_id"] = String(focused.get_meta("item_id", ""))
		snapshot["slot"] = String(focused.get_meta("equipment_slot", ""))
	return snapshot


## Restore the same page, with the same equipment intent when it still exists.
## After unequipping, the corresponding equip row is a useful focus fallback;
## restoring focus never presses that row. Other missing controls use the tab.
func restore_navigation(snapshot: Dictionary) -> void:
	if not is_node_ready() or not is_inside_tree() or is_queued_for_deletion():
		return
	_set_active_tab(int(snapshot.get("tab", TAB_MAP)))
	var tabs: Array[Button] = [_map_tab, _build_tab, _inventory_tab, _action_tab]
	var target: Control = tabs[_active_tab]
	if _active_tab == TAB_BUILD and snapshot.get("build_workspace_opener", false) == true:
		var open := _build_box.get_node_or_null("BuildWorkspaceOpen") as Control
		if open != null and _is_focus_candidate(open):
			target = open
	if _active_tab == TAB_INVENTORY:
		var same_item: Control = null
		for child: Node in _equip_box.get_children():
			var candidate := child as Control
			if candidate == null or not _is_focus_candidate(candidate) \
					or not candidate.has_meta("equipment_action"):
				continue
			var action := String(candidate.get_meta("equipment_action"))
			var item_id := String(candidate.get_meta("item_id", ""))
			if action == "equip" and item_id == String(snapshot.get("item_id", "")):
				same_item = candidate
			if action == String(snapshot.get("equipment_action", "")) \
					and item_id == String(snapshot.get("item_id", "")) \
					and String(candidate.get_meta("equipment_slot", "")) \
						== String(snapshot.get("slot", "")):
				target = candidate
				break
		if target == tabs[_active_tab] and same_item != null:
			target = same_item
	_navigation_restore_request += 1
	target.grab_focus()
	_restore_navigation_scroll(_navigation_restore_request, _active_tab,
		maxi(0, int(snapshot.get("scroll", 0))), target.get_instance_id())


func _restore_navigation_scroll(request: int, tab: int, scroll: int, target_id: int) -> void:
	await get_tree().process_frame
	if not is_inside_tree() or is_queued_for_deletion() or not is_visible_in_tree() \
			or request != _navigation_restore_request or tab != _active_tab:
		return
	var target := instance_from_id(target_id) as Control
	if target == null or not _is_focus_candidate(target) or not target.has_focus():
		return
	_scroll.scroll_vertical = scroll
	if _scroll.is_ancestor_of(target):
		_scroll.ensure_control_visible(target)


func _ready() -> void:
	_style_sections()
	_wire_hud_tabs()
	_back.pressed.connect(_on_back_pressed)
	_scavenge.pressed.connect(_on_scavenge_pressed)
	_encounter_entry_button.pressed.connect(func() -> void: encounter_enter_requested.emit())
	_boss_fight.pressed.connect(_on_boss_fight_pressed)
	_rival_fight.pressed.connect(_on_rival_fight_pressed)
	_rally.pressed.connect(_on_rally_pressed)
	_recovery_prepare.pressed.connect(_on_recovery_prepare_pressed)
	_build_preview_apply.pressed.connect(_on_build_preview_apply_pressed)
	_build_preview_close.pressed.connect(_close_build_preview)
	_rt_spar_receipt_close.pressed.connect(_close_rt_sparring_receipt)
	_world_map_panel.connect("move_requested", _on_neighbor_pressed)
	_world_map_panel.connect("action_highlighted", _on_map_action_highlighted)
	_world_map_panel.connect("current_hex_enter_requested", _on_current_hex_enter_requested)
	get_viewport().gui_focus_changed.connect(_on_gui_focus_changed)
	_build_preview_note.text = String(SkeletonBattleLog.UI["build_preview_note"])
	_build_preview_close.text = String(SkeletonBattleLog.UI["build_preview_close"])
	_recovery_title.text = String(SkeletonBattleLog.UI["recovery_title"])
	_recovery_prepare.text = String(SkeletonBattleLog.UI["recovery_prepare"])
	_refresh()
	_fit_tab_content()
	_apply_active_tab()
	_play_entry_feedback()
	_grab_initial_focus()
	_update_intent_from_focus()
	if not _rt_spar_receipt_projection.is_empty():
		_render_rt_sparring_receipt()


## Main calls this after its terminal settlement has committed and the World
## screen has mounted. A valid projection may also arrive before _ready. This
## screen only formats the supplied immutable snapshot and shows it once.
func show_rt_sparring_receipt(view_data: Dictionary) -> bool:
	if _rt_spar_receipt_shown or not _valid_rt_sparring_receipt(view_data):
		return false
	_rt_spar_receipt_projection = view_data.duplicate(true)
	_rt_spar_receipt_shown = true
	if is_node_ready():
		_render_rt_sparring_receipt()
	return true


## Ordinary encounter view carries multiple enemies and actual loot. This is
## presentation only; Main supplies it after the complete save transaction.
func show_rt_ordinary_receipt(view_data: Dictionary) -> bool:
	if _rt_spar_receipt_shown or not _valid_rt_ordinary_receipt(view_data):
		return false
	_rt_spar_receipt_projection = view_data.duplicate(true)
	_rt_spar_receipt_projection["context_kind"] = "ordinary_encounter"
	_rt_spar_receipt_shown = true
	if is_node_ready():
		_render_rt_sparring_receipt()
	return true


static func _valid_rt_ordinary_receipt(view_data: Dictionary) -> bool:
	if typeof(view_data.get("battle_id")) != TYPE_STRING or String(view_data["battle_id"]).is_empty() \
			or not ["player_win", "defeat", "draw", "timeout"].has(view_data.get("result")):
		return false
	for key: String in ["attempt_seq", "enemy_count", "downed_count"]:
		if typeof(view_data.get(key)) != TYPE_INT or int(view_data[key]) < 0:
			return false
	if int(view_data["attempt_seq"]) < 1 or int(view_data["enemy_count"]) < 1 \
			or int(view_data["downed_count"]) > int(view_data["enemy_count"]) \
			or typeof(view_data.get("player")) != TYPE_DICTIONARY \
			or typeof(view_data.get("loot_names")) != TYPE_ARRAY:
		return false
	for key: String in ["hp_before", "hp_after", "qi_before", "qi_after"]:
		if typeof(view_data["player"].get(key)) != TYPE_INT or int(view_data["player"][key]) < 0:
			return false
	for item: Variant in view_data["loot_names"]:
		if typeof(item) != TYPE_STRING or String(item).is_empty():
			return false
	return true


static func _valid_rt_sparring_receipt(view_data: Dictionary) -> bool:
	if typeof(view_data.get("battle_id")) != TYPE_STRING or String(view_data["battle_id"]).is_empty():
		return false
	if not ["player_win", "defeat", "draw", "timeout"].has(view_data.get("result")):
		return false
	for key in ["attempt_seq", "combat_tick", "player_hp_before", "player_hp_after",
			"player_qi_before", "player_qi_after", "rival_hp_after", "rival_qi_after"]:
		if typeof(view_data.get(key)) != TYPE_INT or int(view_data[key]) < 0:
			return false
	return int(view_data["attempt_seq"]) > 0


func _render_rt_sparring_receipt() -> void:
	if _build_preview_overlay.visible:
		_close_build_preview()
	var receipt: Dictionary = _rt_spar_receipt_projection
	if String(receipt.get("context_kind", "")) == "ordinary_encounter":
		_render_rt_ordinary_receipt(receipt)
		return
	var result_names := {
		"player_win": "切磋胜利",
		"defeat": "切磋落败",
		"draw": "切磋平局",
		"timeout": "切磋时限已到",
	}
	_rt_spar_receipt_title.text = String(result_names[String(receipt["result"])])
	_rt_spar_receipt_meta.text = "第 %d 次切磋 · 实时刻 %d" % [
		int(receipt["attempt_seq"]), int(receipt["combat_tick"])]
	_rt_spar_receipt_hp.text = "气血  %d → %d" % [
		int(receipt["player_hp_before"]), int(receipt["player_hp_after"])]
	_rt_spar_receipt_qi.text = "内力  %d → %d" % [
		int(receipt["player_qi_before"]), int(receipt["player_qi_after"])]
	_rt_spar_receipt_rival.text = "对手终局  气血 %d · 内力 %d" % [
		int(receipt["rival_hp_after"]), int(receipt["rival_qi_after"])]
	_rt_spar_receipt_battle_id.text = "战斗编号：%s" % String(receipt["battle_id"])
	_rt_spar_receipt_overlay.show()
	_suspend_world_focus(_rt_spar_receipt_overlay)
	_world_map_panel.set_process_unhandled_input(false)
	_rt_spar_receipt_close.focus_next = NodePath(".")
	_rt_spar_receipt_close.focus_previous = NodePath(".")
	_rt_spar_receipt_close.grab_focus()


func _render_rt_ordinary_receipt(receipt: Dictionary) -> void:
	var result_names := {"player_win": "迎战获胜", "defeat": "迎战落败",
		"draw": "战斗结束", "timeout": "战斗时限已到"}
	var player: Dictionary = receipt["player"]
	_rt_spar_receipt_title.text = String(result_names[String(receipt["result"])])
	_rt_spar_receipt_meta.text = "乱葬岗 · 击倒 %d / %d" % [receipt["downed_count"], receipt["enemy_count"]]
	_rt_spar_receipt_hp.text = "气血  %d → %d" % [player["hp_before"], player["hp_after"]]
	_rt_spar_receipt_qi.text = "内力  %d → %d" % [player["qi_before"], player["qi_after"]]
	var names: Array = receipt["loot_names"]
	_rt_spar_receipt_rival.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_rt_spar_receipt_rival.text = "收获：" + ("、".join(names) if not names.is_empty() else "无")
	_rt_spar_receipt_battle_id.text = "已收入行囊" if not names.is_empty() else "进度已保存"
	_rt_spar_receipt_overlay.show()
	_suspend_world_focus(_rt_spar_receipt_overlay)
	_world_map_panel.set_process_unhandled_input(false)
	_rt_spar_receipt_close.focus_next = NodePath(".")
	_rt_spar_receipt_close.focus_previous = NodePath(".")
	_rt_spar_receipt_close.grab_focus()


func _close_rt_sparring_receipt() -> void:
	_rt_spar_receipt_overlay.hide()
	_restore_world_focus()
	_rt_spar_receipt_projection.clear()
	_rt_spar_receipt_title.text = ""
	_rt_spar_receipt_meta.text = ""
	_rt_spar_receipt_hp.text = ""
	_rt_spar_receipt_qi.text = ""
	_rt_spar_receipt_rival.text = ""
	_rt_spar_receipt_battle_id.text = ""
	_apply_active_tab()
	_grab_initial_focus()


## Fixed HUD + side rail. Tabs only partition already projected controls; they do
## not request data, alter state, or change any gameplay intent.
func _wire_hud_tabs() -> void:
	var tabs: Array[Button] = [_map_tab, _build_tab, _inventory_tab, _action_tab]
	for i in tabs.size():
		tabs[i].toggle_mode = true
		tabs[i].pressed.connect(_set_active_tab.bind(i))
	var page_nodes: Array = [
		["NeighborsTitle"],
		["BuildTitle", "BuildLabel", "BuildBox", "ExposureLabel"],
		["EquipTitle", "EquipLabel", "EquipBox", "LearnTitle", "LearnLabel", "LearnBox"],
		[
			"RecoveryPanel", "Rally", "LootLabel", "LootFound", "Scavenge", "EncounterEntry", "HereEchoLabel",
			"BossLabel", "BossExposureLabel", "BossPreparationLabel", "BossFight",
			"WantedLabel", "CrimeTitle", "CrimeBox",
		],
	]
	var box := %Box as VBoxContainer
	_neighbors_box.reparent(_map_viewport)
	_neighbors_box.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_neighbors_box.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_world_map_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	for page_index in page_nodes.size():
		var page := VBoxContainer.new()
		page.name = ["MapPage", "BuildPage", "InventoryPage", "ActionPage"][page_index]
		page.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		page.add_theme_constant_override("separation", 4)
		box.add_child(page)
		_tab_pages.append(page)
		for node_name_v in page_nodes[page_index] as Array:
			var node := box.get_node(String(node_name_v)) as Control
			node.reparent(page)
	_rival_label.reparent(_tab_pages[TAB_ACTIONS])
	_rival_fight.reparent(_tab_pages[TAB_ACTIONS])
	_rival_fight.set_anchors_and_offsets_preset(Control.PRESET_TOP_LEFT)
	_rival_fight.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_completion_label.reparent(_log_dialog.get_node("LogMargin/LogLines"))
	_completion_label.get_parent().move_child(_completion_label, 0)
	_completion_label.add_theme_font_size_override("font_size", 9)
	_completion_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS


func _set_active_tab(tab: int) -> void:
	_navigation_restore_request += 1
	var old_focus := get_viewport().gui_get_focus_owner() as Control
	var moving_from_page := old_focus != null and (
		_map_viewport.is_ancestor_of(old_focus) or _page_margin.is_ancestor_of(old_focus))
	_active_tab = clampi(tab, TAB_MAP, TAB_ACTIONS)
	_apply_active_tab()
	_scroll.scroll_vertical = 0
	if moving_from_page:
		var tabs: Array[Button] = [_map_tab, _build_tab, _inventory_tab, _action_tab]
		tabs[_active_tab].grab_focus()


func _process(_delta: float) -> void:
	_fit_map_context()


## Only local presentation geometry changes. Short context yields space to the map;
## wrapped route/confirmation/completion text can expand within a bounded footer.
func _fit_map_context() -> void:
	if not is_node_ready() or not _log_dialog.is_visible_in_tree():
		return
	# Share a row only when every explicit line fits without rewrapping either
	# full string. Longer context keeps its original full-width vertical layout.
	var route_width := _map_context_copy_width(_route_detail)
	var intent_width := _map_context_copy_width(_intent_label)
	var compact := _map_context_copy.size.x > 0.0 \
		and route_width + intent_width + 6.0 <= _map_context_copy.size.x
	_map_context_copy.vertical = not compact
	_route_detail.custom_minimum_size.x = route_width if compact else 0.0
	_intent_label.custom_minimum_size.x = intent_width if compact else 0.0
	var gap := 6 if compact else 1
	if _map_context_copy.get_theme_constant("separation") != gap:
		_map_context_copy.add_theme_constant_override("separation", gap)
	var height := clampf(ceilf(_log_dialog.get_combined_minimum_size().y), 42.0, 76.0)
	if not is_equal_approx(_log_dialog.offset_top, -height - 6.0):
		_log_dialog.offset_top = -height - 6.0
		_map_viewport.offset_bottom = -height - 10.0


func _map_context_copy_width(label: Label) -> float:
	var font: Font = label.get_theme_font("font")
	var font_size := label.get_theme_font_size("font_size")
	var width := 0.0
	for line: String in label.text.split("\n"):
		width = maxf(width, font.get_string_size(line,
			HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x)
	return ceilf(width)


func _apply_active_tab() -> void:
	_apply_hex_atlas_boundary()
	var tabs: Array[Button] = [_map_tab, _build_tab, _inventory_tab, _action_tab]
	for i in tabs.size():
		tabs[i].button_pressed = i == _active_tab
		tabs[i].theme_type_variation = &"WorldTabActiveButton" if i == _active_tab \
			else &"WorldTabButton"
		tabs[i].self_modulate = Color.WHITE
	for i in _tab_pages.size():
		_tab_pages[i].visible = i == _active_tab
	_map_viewport.visible = _active_tab == TAB_MAP
	_page_margin.visible = _active_tab != TAB_MAP
	_drawer_backdrop.visible = _active_tab != TAB_MAP
	_log_dialog.visible = _active_tab == TAB_MAP
	_world_map_panel.set_process_unhandled_input(_active_tab == TAB_MAP \
		and not _rt_spar_receipt_overlay.visible and not _build_preview_overlay.visible \
		and not _build_workspace_open)
	_world_map_panel.set_process(not _build_workspace_open)
	_route_detail.visible = _active_tab == TAB_MAP
	# These values now live in the fixed HUD and should never consume scroll space.
	_day_label.visible = false
	_here_label.visible = false
	_wire_tab_focus()


## The expanded-world atlas is travel and personal management. Environmental
## actions belong to proximity-checked local maps, not a remote text drawer.
## Recovery remains available for downed saves, and legacy consumers keep their UI.
func _apply_hex_atlas_boundary() -> void:
	if not _is_hex_atlas():
		return
	for control: Control in [_loot_label, _loot_found_label, _scavenge, _encounter_entry_button,
			_here_echo_label, _boss_label, _boss_exposure_label, _boss_preparation_label,
			_boss_fight, _crime_box, _rival_label, _rival_fight]:
		control.hide()
	if _tab_pages.size() > TAB_ACTIONS:
		(_tab_pages[TAB_ACTIONS].get_node("CrimeTitle") as Control).hide()
	_action_tab.text = "恢复"
	_scavenge.disabled = true
	_boss_fight.disabled = true
	_encounter_entry_button.disabled = true


func _is_hex_atlas() -> bool:
	var world_v: Variant = _state.get("world", {})
	return world_v is Dictionary and String((world_v as Dictionary).get("topology_id", "")) == "hex_axial_6_v1"


func _wire_tab_focus() -> void:
	if _build_workspace_open:
		return
	var tabs: Array[Button] = [_map_tab, _build_tab, _inventory_tab, _action_tab]
	var content: Array[Control] = []
	if _active_tab == TAB_MAP:
		var entry := _world_map_panel.get_node("%RegionEntry") as Control
		if _is_focus_candidate(entry):
			content.append(entry)
		var current_hex := _current_hex_button()
		if current_hex != null and _is_focus_candidate(current_hex):
			content.append(current_hex)
		for route in _map_action_buttons:
			if _is_focus_candidate(route):
				content.append(route)
		for name: String in ["ZoomOut", "ResetView", "RegionFocus", "ZoomIn"]:
			var camera_control := _world_map_panel.get_node("%" + name) as Control
			if _is_focus_candidate(camera_control):
				content.append(camera_control)
	elif _active_tab < _tab_pages.size():
		for candidate in _tab_pages[_active_tab].find_children("*", "Button", true, false):
			if _is_focus_candidate(candidate as Control):
				content.append(candidate as Control)
		if content.is_empty():
			_scroll.focus_mode = Control.FOCUS_ALL
			content.append(_scroll)
	var chain: Array[Control] = []
	for tab in tabs:
		chain.append(tab)
	chain.append_array(content)
	chain.append(_back)
	for index in chain.size():
		chain[index].focus_previous = chain[index].get_path_to(chain[(index + chain.size() - 1) % chain.size()])
		chain[index].focus_next = chain[index].get_path_to(chain[(index + 1) % chain.size()])
	for index in tabs.size():
		var tab := tabs[index]
		tab.focus_neighbor_left = tab.get_path_to(tabs[(index + tabs.size() - 1) % tabs.size()])
		tab.focus_neighbor_right = tab.get_path_to(tabs[(index + 1) % tabs.size()])
		tab.focus_neighbor_bottom = tab.get_path_to(content[0]) if not content.is_empty() else tab.get_path_to(_back)
	if _active_tab == TAB_MAP:
		var current_hex := _current_hex_button()
		if current_hex != null and _is_focus_candidate(current_hex):
			for name: String in ["ZoomOut", "ResetView", "RegionFocus", "ZoomIn"]:
				var camera_control := _world_map_panel.get_node("%" + name) as Control
				if _is_focus_candidate(camera_control):
					camera_control.focus_neighbor_bottom = camera_control.get_path_to(current_hex)


func _fit_tab_content() -> void:
	for page_index in range(1, _tab_pages.size()):
		for node in _tab_pages[page_index].find_children("*", "Button", true, false):
			var button := node as Button
			if button.tooltip_text.is_empty():
				button.tooltip_text = button.text
			if button.accessibility_name.is_empty():
				button.accessibility_name = button.text
			button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
			button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rival_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_rival_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL


## A downed player must compare reversible medicine with the permanent rally
## cost at the top of the action menu. Reordering existing controls changes only
## visual priority; the full-screen map remains a separate, uncluttered page.
func _order_map_page_for_recovery(downed: bool) -> void:
	if _tab_pages.size() <= TAB_ACTIONS:
		return
	var page := _tab_pages[TAB_ACTIONS] as VBoxContainer
	var regular: Array[Control] = [
		_recovery_panel, _rally, _loot_label, _loot_found_label, _scavenge,
		_here_echo_label, _boss_label, _boss_exposure_label, _boss_preparation_label,
		_boss_fight, _wanted_label, page.get_node("CrimeTitle") as Control, _crime_box,
	]
	var ordered: Array[Control] = regular
	if downed:
		ordered = [_recovery_panel, _rally]
		for control in regular:
			if control != _recovery_panel and control != _rally:
				ordered.append(control)
	for index in ordered.size():
		if ordered[index].get_parent() == page:
			page.move_child(ordered[index], mini(index, page.get_child_count() - 1))


## 纯表现反馈：它只消费 Main 已下推的动作标签与 committed receipt，不读取规则、
## 不推进状态/RNG，也不把动画相位写进存档。切屏后旧节点整体释放，因此 tween 不跨屏。
func _play_entry_feedback() -> void:
	if _transition == "travel":
		SkeletonPresentationAudio.play(self, "travel")
		var destination := String(SkeletonBattleLog.UI["travel_destination_unknown"])
		var grid: Variant = SkeletonGameState.assemble_world_grid(_state)
		if grid != null:
			var current := SkeletonGameState.find_tile(grid as WorldGrid,
				String(_state.get("player_tile", SkeletonGameState.WORLD_START_TILE)))
			if current != null:
				destination = current.display_name
		_transition_text.text = String(SkeletonBattleLog.UI["travel_arrived"]) % [destination]
		_transition_overlay.visible = true
		_transition_overlay.modulate.a = 1.0
		var travel_tween: Tween = create_tween()
		travel_tween.tween_interval(0.35)
		travel_tween.tween_property(_transition_overlay, "modulate:a", 0.0, 0.45)
		travel_tween.tween_callback(func() -> void:
			_transition_overlay.visible = false
			_transition_overlay.modulate.a = 1.0
		)
	if _scavenged_now and _loot_found_label.visible:
		SkeletonPresentationAudio.play(self, "receipt")
		_loot_found_label.modulate = Ui.TEXT
		var receipt_tween: Tween = create_tween()
		receipt_tween.tween_property(_loot_found_label, "modulate", Color.WHITE, 0.45)
	if _recovery_panel.visible:
		_recovery_panel.modulate = Ui.TEXT
		var recovery_tween: Tween = create_tween()
		recovery_tween.tween_property(_recovery_panel, "modulate", Color.WHITE, 0.45)


## R10-07：Main 的每一次世界动作都会用当前 state 新建本屏；旧顺序在内容建好前先抓 `%Back`，于是
## 搜刮、配装、参悟或改练后都会把键盘玩家送到底栏。先完成只读重绘，再从既有控件里选第一个真能按的
## 动作；没有新增 context、signal 或规则。优先级由 playable-slice 的动作顺序固定，Back 只作无动作兜底。
func _grab_initial_focus() -> void:
	_scroll.scroll_vertical = 0
	# A true journey dead-end may still expose read-only build explanations, but
	# the safe default is the fixed exit rather than an informational modal.
	if _dead_end:
		_back.grab_focus()
		return
	var recovery: Control = null
	if _recovery_panel.visible:
		_set_active_tab(TAB_ACTIONS)
		recovery = _first_recovery_action()
	if recovery != null:
		recovery.grab_focus()
		# Recovery has just been promoted to the top of MapPage. Focus-follow may
		# still see its pre-sort position in this frame, so pin the top now; the
		# deferred settle below verifies the post-layout geometry.
		_scroll.scroll_vertical = 0
		_settle_initial_focus_scroll(recovery)
		return
	if _rally.visible and not _rally.disabled:
		_set_active_tab(TAB_ACTIONS)
		_rally.grab_focus()
		_settle_initial_focus_scroll(_rally)
		return
	# At the boss location, preparation and the challenge remain the safe priority.
	# Elsewhere the regional atlas is the primary decision surface.
	if _boss_fight.visible and not _boss_fight.disabled:
		_set_active_tab(TAB_ACTIONS)
		for local_candidate in [_scavenge, _boss_fight]:
			if local_candidate.visible and not local_candidate.disabled \
					and local_candidate.focus_mode != Control.FOCUS_NONE:
				local_candidate.grab_focus()
				_settle_initial_focus_scroll(local_candidate)
				return
	# A closed modal can return from Build after its opener disappeared. Reveal
	# the atlas before restoring its region/route focus under the Map viewport.
	_set_active_tab(TAB_MAP)
	if String(_world_map_panel.call("view_lod")) == "world" \
			and bool(_world_map_panel.call("focus_region_action")):
		return
	if bool(_world_map_panel.call("focus_first_reachable")):
		var focused := get_viewport().gui_get_focus_owner() as Control
		if focused != null:
			_settle_initial_focus_scroll(focused)
		return
	var candidates: Array[Control] = [_encounter_entry_button, _scavenge]
	_set_active_tab(TAB_ACTIONS)
	for candidate in candidates:
		if candidate.visible and candidate.focus_mode != Control.FOCUS_NONE \
				and not (candidate is BaseButton and (candidate as BaseButton).disabled):
			_set_active_tab(TAB_ACTIONS)
			candidate.grab_focus()
			_settle_initial_focus_scroll(candidate)
			return
	_set_active_tab(TAB_MAP)
	candidates.clear()
	_append_focus_children(candidates, _build_box)
	_append_focus_children(candidates, _equip_box)
	_append_focus_children(candidates, _learn_box)
	_append_focus_children(candidates, _crime_box)
	for candidate in candidates:
		if _is_focus_candidate(candidate):
			candidate.grab_focus()
			_settle_initial_focus_scroll(candidate)
			return
	_back.grab_focus()


## `follow_focus` can react before the first container layout has settled. On a fresh screen that used to move the
## scroll by about 20px even though the first route fits at scroll=0, clipping the day/vitals line in real captures.
## Recheck one frame later: reset only when the focused control would be fully visible at zero. A genuinely lower
## candidate keeps the ScrollContainer's automatic offset, so focus never becomes invisible just to preserve the top.
func _settle_initial_focus_scroll(candidate: Control) -> void:
	await get_tree().process_frame
	if not is_instance_valid(candidate) or not candidate.has_focus():
		return
	var scroll_rect := _scroll.get_global_rect()
	var candidate_rect := candidate.get_global_rect()
	var top_at_zero: float = candidate_rect.position.y - scroll_rect.position.y \
		+ float(_scroll.scroll_vertical)
	var bottom_at_zero: float = top_at_zero + candidate_rect.size.y
	if top_at_zero >= -0.5 and bottom_at_zero <= scroll_rect.size.y + 0.5:
		_scroll.scroll_vertical = 0


func _append_focus_children(out: Array[Control], parent: Container) -> void:
	for child in parent.get_children():
		if child is Control:
			out.append(child as Control)


func _is_focus_candidate(control: Control) -> bool:
	if not control.is_visible_in_tree() or control.focus_mode == Control.FOCUS_NONE:
		return false
	if control is BaseButton and (control as BaseButton).disabled:
		return false
	return true


## 按当前 _state 重绘：天数 + 所在 tile（名/可见度）+ 邻接 tile 按钮（各自名/可见度，按即
## `move_requested`）。世界数据装配失败（形状不符/tile 缺失）→ 退回 `world_broken` 文案，不崩。
func _refresh() -> void:
	_apply_scene_vignette()
	_refresh_completion()
	_refresh_day_and_vitals()
	_refresh_recovery()
	_refresh_rally()
	_refresh_wanted()
	_refresh_exposure()
	_refresh_build()
	_refresh_equip()
	_refresh_learn()
	_refresh_crimes()
	_refresh_encounter_entry()

	_route_descriptions.clear()
	_route_consequences.clear()
	_map_action_buttons.clear()
	_pending_route_id = ""
	_route_detail.text = ""

	var grid: Variant = SkeletonGameState.assemble_world_grid(_state)
	_refresh_boss(grid)   # grid 可为 null（世界装配失败）——boss 区退到裸 tile id，不崩
	_refresh_rival()
	if grid == null:
		_clear_product_map()
		_here_label.text = String(SkeletonBattleLog.UI["world_broken"])
		_refresh_here_echo(null, null)
		_refresh_loot(null)
		_refresh_hud(null)
		return

	var cur_id: String = String(_state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var cur: WorldTileState = SkeletonGameState.find_tile(grid as WorldGrid, cur_id)
	if cur == null:
		_clear_product_map()
		_here_label.text = String(SkeletonBattleLog.UI["world_broken"])
		_refresh_here_echo(null, null)
		_refresh_loot(null)
		_refresh_hud(null)
		return
	_current_hex_display_name = cur.display_name
	_here_label.text = String(SkeletonBattleLog.UI["here"]) % [cur.display_name, _vis_text(cur.visibility)]
	_refresh_here_echo(grid as WorldGrid, cur)
	_refresh_loot(cur)
	_refresh_hud(cur)

	var neighbors: Array = (grid as WorldGrid).neighbors(cur.coords[0], cur.coords[1])
	var safe_rows: Array = []
	for tile_v in (grid as WorldGrid).all_tiles():
		var tile := tile_v as WorldTileState
		safe_rows.append({
			"tile_id": tile.id,
			"display_name": tile.display_name,
			"coords": [int(tile.coords[0]), int(tile.coords[1])],
			"visibility": tile.visibility,
		})
	var neighbor_ids: Array = []
	for neighbor_v in neighbors:
		var tile := neighbor_v as WorldTileState
		var offer_v: Variant = _travel_offers.get(tile.id, null)
		if typeof(offer_v) != TYPE_DICTIONARY or not SkeletonGameState.is_valid_travel_offer(
				offer_v as Dictionary, cur.id, tile.id):
			_clear_product_map()
			_route_detail.text = String(SkeletonBattleLog.UI["world_broken"])
			return
		var offer := offer_v as Dictionary
		neighbor_ids.append(tile.id)
		_route_descriptions[tile.id] = _route_text(tile, offer)
		_route_consequences[tile.id] = _travel_consequence_text(offer)
	var map_input := {
		"tiles": safe_rows,
		"current_tile_id": cur.id,
		"current_entry_enabled": cur.id == QingheTownLayout.TILE_ID \
			or (String(_encounter_entry.get("tile_id", "")) == cur.id \
				and bool(_encounter_entry.get("enabled", false))),
		"neighbor_ids": neighbor_ids,
		"movement_enabled": SkeletonGameState.can_act(_state),
	}
	var world: Dictionary = _state.get("world", {})
	if String(world.get("topology_id", "")) == "hex_axial_6_v1":
		var graph_keys: Array = _map_graph.keys()
		graph_keys.sort()
		if graph_keys != ["edges", "region_id", "topology_id"] \
				or _map_graph.get("topology_id") != world.get("topology_id") \
				or _map_graph.get("region_id") != world.get("region_id"):
			_clear_product_map()
			return
		map_input["topology_id"] = _map_graph["topology_id"]
		map_input["region_id"] = _map_graph["region_id"]
		map_input["source_edges"] = _map_graph["edges"]
	if not bool(_world_map_panel.call("enter", map_input)):
		_route_descriptions.clear()
		_route_detail.text = String(SkeletonBattleLog.UI["world_broken"])
		return
	if not bool(_world_map_panel.call("set_vignette", _vignette)):
		_clear_product_map()
		_route_detail.text = String(SkeletonBattleLog.UI["world_broken"])
		return
	if not bool(_world_map_panel.call("set_action_descriptions", _route_descriptions)):
		_clear_product_map()
		_route_detail.text = String(SkeletonBattleLog.UI["world_broken"])
		return
	if not bool(_world_map_panel.call("set_action_consequences", _route_consequences)):
		_clear_product_map()
		_route_detail.text = String(SkeletonBattleLog.UI["world_broken"])
		return
	_collect_map_action_buttons(neighbor_ids)
	var current_entry_enabled := bool(map_input["current_entry_enabled"])
	_route_detail.text = String(SkeletonBattleLog.UI["local_entry_blocked"]) if not current_entry_enabled else \
		(String(SkeletonBattleLog.UI["no_neighbors"]) if neighbor_ids.is_empty() \
		else String(SkeletonBattleLog.UI["route_preview_hint"]))
	_wire_map_tab_handoff()


## Full-screen art and the macro-map panel consume the same read-only vignette DTO. The screen does not infer
## a location from an image and never writes animation or art selection back into GameState.
func _apply_scene_vignette() -> void:
	_scene_backdrop.texture = null
	_scene_backdrop.visible = false
	var projected: Variant = SkeletonTileVignettePresenter.project(_vignette)
	if projected == null:
		return
	var path := String((projected as Dictionary)["backdrop"])
	if path.is_empty() or not ResourceLoader.exists(path, "Texture2D"):
		return
	_scene_backdrop.texture = load(path) as Texture2D
	_scene_backdrop.visible = true


func _clear_product_map() -> void:
	_route_descriptions.clear()
	_route_consequences.clear()
	_map_action_buttons.clear()
	_current_hex_display_name = ""
	_pending_route_id = ""
	_world_map_panel.call("clear")
	_route_detail.text = String(SkeletonBattleLog.UI["world_broken"])


func _collect_map_action_buttons(neighbor_ids: Array) -> void:
	var canvas := _world_map_panel.get_node("%Canvas") as Control
	for tile_id_v in neighbor_ids:
		var tile_id := String(tile_id_v)
		for child in canvas.get_children():
			if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
				var button := child as Button
				if not button.disabled and button.focus_mode == Control.FOCUS_ALL:
					_map_action_buttons.append(button)
				break


func _current_hex_button() -> Button:
	var canvas := _world_map_panel.get_node("%Canvas") as Control
	var current_id := String(_state.get("player_tile", ""))
	for child in canvas.get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == current_id:
			return child as Button
	return null


func _wire_map_tab_handoff() -> void:
	_wire_tab_focus()


func _on_map_action_highlighted(tile_id: String) -> void:
	if tile_id == String(_state.get("player_tile", "")):
		var entry := _current_hex_button()
		_route_detail.text = String(SkeletonBattleLog.UI["local_entry_blocked"]) \
			if entry != null and entry.disabled else \
			("当前地点 · %s · 确认进入" % _current_hex_display_name)
		return
	if _route_descriptions.has(tile_id):
		_route_detail.text = String(SkeletonBattleLog.UI["route_preview"]) % [_route_detail_text(tile_id)]


func _on_current_hex_enter_requested(tile_id: String) -> void:
	# A hex is a presentation address, never authority for a different location.
	# Town and the source-authorized local scenes are rebuilt from live Main state.
	if tile_id != String(_state.get("player_tile", "")):
		return
	if tile_id == QingheTownLayout.TILE_ID:
		SkeletonPresentationAudio.play(self, "confirm")
		navigate_requested.emit(SkeletonScreen.TOWN)
		return
	if String(_encounter_entry.get("tile_id", "")) != tile_id \
			or not bool(_encounter_entry.get("enabled", false)):
		return
	SkeletonPresentationAudio.play(self, "confirm")
	encounter_enter_requested.emit()


## Fixed footer projection of the one control that ui_accept will activate.
## This reads only presentation text/metadata; gameplay authority stays in Main.
func _on_gui_focus_changed(control: Control) -> void:
	if not _build_preview_overlay.visible and not _rt_spar_receipt_overlay.visible:
		_wire_tab_focus()
	if _boss_confirmation_armed and control != _boss_fight:
		_clear_boss_confirmation()
	if _rival_confirmation_armed and control != _rival_fight:
		_clear_rival_confirmation()
	_update_intent(control)


func _update_intent_from_focus() -> void:
	_update_intent(get_viewport().gui_get_focus_owner() as Control)


func _update_intent(control: Control) -> void:
	if control == null or not (control is BaseButton):
		_intent_label.text = ""
		return
	var button := control as BaseButton
	var action_text: String = button.text.replace("\n", " ").strip_edges()
	if action_text.is_empty():
		action_text = button.accessibility_name
	var tile_id := String(button.get_meta("tile_id", ""))
	if not tile_id.is_empty():
		if tile_id == String(_state.get("player_tile", "")):
			_intent_label.text = String(SkeletonBattleLog.UI["local_entry_blocked"]) if button.disabled else \
				("确认进入 · %s" % _current_hex_display_name)
			return
		var destination := String(button.get_meta("intent_label", action_text))
		var offer_v: Variant = _travel_offers.get(tile_id, null)
		if offer_v is Dictionary and bool((offer_v as Dictionary).get("terminal_on_arrival", false)):
			_intent_label.text = String(SkeletonBattleLog.UI["intent_route_blocked"]) % [destination]
		elif _pending_route_id == tile_id:
			_intent_label.text = String(SkeletonBattleLog.UI["intent_route_confirm"]) % [destination]
		else:
			_intent_label.text = String(SkeletonBattleLog.UI["intent_route_select"]) % [destination]
		return
	if button == _boss_fight and _boss_confirmation_armed:
		_intent_label.text = String(SkeletonBattleLog.UI["intent_boss_confirm"]) % [
			String(_boss.get("display_name", ""))]
		return
	_intent_label.text = String(SkeletonBattleLog.UI["intent_execute"]) % [action_text]


func _route_detail_text(tile_id: String) -> String:
	var route: String = String(_route_descriptions.get(tile_id, ""))
	var consequence: String = String(_route_consequences.get(tile_id, ""))
	return route if consequence.is_empty() else route + "\n" + consequence


## **Q-3「此地」一行（`%HereEchoLabel`）：这一格与另一格之间那条已经存在的机制关系。**
##
## ## 病灶：七格互相解释不了
##
## 这一屏逐格能读到的东西**全是这一格自己的属性**（地名 / 可见度 / 匪患 / 战绩 / 有没有东西可搜），
## 没有一句话把两格连起来。P-1 加的两格没有 authored 掉表；M3 后正资源池会让按钮可用，
## 但它仍不会解释「为何这里打赢的人会掉隔壁那一批物品」—— **资源余额不是机制关系说明**。
## 而 Q-1 早就给过答案（`SkeletonGameState.BATTLE_SPOILS` 的第 ③ 条纪律）：那两格打赢掉的，
## 正是隔壁那一格搜刮掉的同一张表。**那个答案至今只写在一段注释里，一个字都没上过屏。**
##
## ## 三句话，每一句担一个已经存在的机制事实（判据：删掉它，玩家会不会少知道一件用得上的事）
##
##   · `echo_spoils_from`（乱葬岗 / 石佛崖）：**「我为什么来这儿」** —— 这一格搜不出东西，
##     但打赢这里的人掉的就是废镖局 / 破庙搜出来的那一批。删掉 → 玩家不知道这一趟能拿到什么。
##   · `echo_spoils_to`（废弃镖局 / 破庙）：**「今日已搜过之后还能干什么」** —— 同一批东西有第二个
##     水龙头，那个收血不收天数。删掉 → 玩家只知道「明天再来」这一条路。
##   · `echo_manual_source`（破庙 / 石佛崖）：**「那本秘籍到底在哪」** —— 武学区那颗灰按钮写着
##     「（需参悟 雷音拳谱）」，而**全游戏此前没有任何一处说过雷音拳谱从哪来**。
##     删掉 → charter 那句「为了打一个 boss，愿意去刷一个地点、换一套 build」在屏上仍然缺一节。
##
## **被判掉的那几句**（同一把尺子量的，照实记在这里免得下一棒重写）：
##   · 「强敌就守在这一格」→ 下面两行的 `%BossLabel` 已经在说「强敌：… · 就在此地」，玩家不会少知道；
##   · 「此地是死路」→ 「可去之处」下面只有一颗按钮，那本身就是这句话；
##   · 「黑风寨山脚 99.75% 打到 0 血」→ 那是**实测难度**，既不在任何一份运行时数据里，
##     也正是外部评审点名禁止的东西（邻接按钮不显示难度）；匪患那一格已经在说 100%。
##
## ## 为什么它敢不挂可见度闸（与邻接按钮那两格的判据不同）
##
## 匪患披露与战绩都挂着 `bandit_disclosure` 那道闸，因为它们说的是**别处**的内容
## （「那一格有人」是玩家还没探明的事）。本行说的是**脚下这一格** —— 而玩家站在这儿，
## `_arrival_visibility_deltas` 已经把它提到 `known`；何况 `%LootLabel` 早就无条件地直说
## 「此地可搜 / 此地无可搜之物」了。**当前格的内容对站在上面的人不是秘密**，这是既有口径。
##
## ## 为什么是一个常态隐藏的节点，而不是接在「所在」或「行囊」那一行后面
##
## **量下来接不动**：`%LootLabel` 最长那一屏（「行囊：99 件 · 此地今日已搜过」）本身占掉约 170px，
## 而本行最长的一格（石佛崖，两句）实测就要 500px 上下 —— 接上去撑破 628px 可用宽，而横向滚动是关掉的
## （撑破 = 被裁掉，比换行更坏）。故走 `%Rally`/`%ExposureLabel` 那条既定路：**`.tscn` 里常态隐藏**，
## 隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算 → 无话可说的那三格（清河镇/竹林道/黑风寨山脚）
## 布局逐值不变（新游戏内容最小高仍 488px、「可去之处」首颗按钮顶边仍 y=68 —— 本文件的门实测钉着，
## 而新游戏那一屏站的正是清河镇）。
##
## ## 位置：「所在」之后、「身上」之前
##
## 读起来是一串：`所在：乱葬岗（明知）` → `此地：打赢这里的人，掉的是废弃镖局搜出来的那一批`
## → `身上：…畏雷 −100%` → `可去之处`。前两行是「这一格是什么」，第三行是「我带着什么」，
## 然后才是选择 —— 与 D-21 那条「先读状态、再做决定」的读序同向。
func _refresh_here_echo(grid: Variant, cur: WorldTileState) -> void:
	# 两个分支都写（不是只在有话可说时单向设值）：同 `_refresh_exposure` / `_refresh_day_and_vitals`
	# 末尾那条纪律 —— 单向覆盖会在「将来有人改成状态变化时重刷」那一天静默留下一行过期的读数。
	var parts: PackedStringArray = []
	if grid != null and cur != null:
		parts = _echo_parts(grid as WorldGrid, cur)
	_here_echo_label.visible = not parts.is_empty()
	if parts.is_empty():
		_here_echo_label.text = ""
		return
	_here_echo_label.text = String(SkeletonBattleLog.UI["here_echo"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]


## 这一格**打赢一场能掉哪几张表**（`SkeletonGameState.BATTLE_SPOILS` 是那张登记表的唯一权威，
## 屏不另抄一份）。去重、保 `encounter_tables` 的原序 = 确定性、可整串断言。
##
## **注意它与 `tile.loot_tables` 是两条不同的通道**（Q-1 §四那条纪律的原话：搜刮付天数、战利品付血），
## 本函数只答前者的对偶面 —— 「在这一格打赢，会掉什么」。
static func _spoils_tables(tile: WorldTileState) -> PackedStringArray:
	var out: PackedStringArray = []
	for enc in tile.encounter_tables:
		var table: String = String(SkeletonGameState.BATTLE_SPOILS.get(String(enc), ""))
		if not table.is_empty() and not out.has(table):
			out.append(table)
	return out


## 「此地」那一行的若干句。**全部由屏在运行时从真数据推出来**（唯一的例外是
## `BUILD_MANUAL_LOOT_TABLE`，见那行常量的注释），故内容一改屏上这句话当场跟着变 ——
## 这正是它比一张「tile_id → 台词」的登记表强的地方：**登记表会腐烂，推导不会。**
##
## 遍历序：`grid.all_tiles()`（按坐标字典序，WorldGrid 自己保证确定性）× 这一格自己的表序。
## 逐句去重（同一格可能通过两张表被点到两次 —— 今天不会，但它一旦发生就是同一句话说两遍）。
static func _echo_parts(grid: WorldGrid, cur: WorldTileState) -> PackedStringArray:
	var parts: PackedStringArray = []
	var spoils_here: PackedStringArray = _spoils_tables(cur)

	# ① 打赢这里的人，掉的是 <另一格> 搜出来的那一批。
	#    **`other.id == cur.id` 必须跳过**：废镖局/破庙自己也满足「打赢掉的表 = 自己搜刮的表」，
	#    不跳就会印出「掉的是破庙搜出来的那一批」而玩家正站在破庙上 —— 一句真话，零信息。
	for table in spoils_here:
		for t in grid.all_tiles():
			var other := t as WorldTileState
			if other.id == cur.id or not (other.loot_tables as Array).has(table):
				continue
			var line: String = String(SkeletonBattleLog.UI["echo_spoils_from"]) % [other.display_name]
			if not parts.has(line):
				parts.append(line)
	# ② 这里搜出来的，<另一格> 打赢也掉。（同上跳过自己：同格那半句既不指路也不必记。）
	for table in cur.loot_tables:
		for t in grid.all_tiles():
			var other := t as WorldTileState
			if other.id == cur.id or not _spoils_tables(other).has(String(table)):
				continue
			var line: String = String(SkeletonBattleLog.UI["echo_spoils_to"]) % [other.display_name]
			if not parts.has(line):
				parts.append(line)
	# ③ 秘籍的出处。**两条通道都算**（搜刮掉这张表的破庙 / 打赢掉这张表的石佛崖），
	#    故判据是「这一格能不能拿到那张表」，不是「这一格搜不搜得出它」。
	var reachable_here: bool = (cur.loot_tables as Array).has(BUILD_MANUAL_LOOT_TABLE) \
		or spoils_here.has(BUILD_MANUAL_LOOT_TABLE)
	if reachable_here:
		var gated: int = _gated_build_count()
		if gated > 0:   # 一套都没挂门限时这句话是假的（没有「要参悟的武学」）→ 整句不出
			parts.append(String(SkeletonBattleLog.UI["echo_manual_source"]) % [gated])
	return parts


## 真的挂了参悟门限的 build 数（`BUILD_UNLOCK_SKILL` 里非空的那几条）。
## **屏不写死这个数**：起手那套的门限是空串（无条件可选），将来增删 build 时这一句自己跟着变。
static func _gated_build_count() -> int:
	var n: int = 0
	for k in SkeletonGameState.BUILD_UNLOCK_SKILL:
		if not String(SkeletonGameState.BUILD_UNLOCK_SKILL[k]).is_empty():
			n += 1
	return n


## **R2「身上」一行（`%ExposureLabel`）：行装带来的元素抗性/罩门。**
##
## ## 为什么它落在「所在」与「可去之处」之间，而不是在行装区（这是本棒最要紧的一个位置判断）
##
## 它注解的**不是**行装区那几颗按钮，而是**下面那几条路**：玩家在这里问的是「今天带着这身家伙去哪」。
## 而 D-21 立的那条错位正是本棒要处理的东西 —— 「可去之处」恒在折叠线以上、**行装区恒在以下**，
## 于是「出门前该穿什么」这个决定读的是上面那一行、动手的地方却在下面。
## **解法不是把行装搬上来**（那会让 0~25 个按钮的可变长度区块顶掉「去哪」，D-21 明令禁止），
## **而是把「你身上这身家伙的一个后果」搬上来**：一行、定高、只在真有敞口时出现。
## 位置读起来是一串：`所在：竹林道（粗知）` → `身上：…畏雷 −100%` → `可去之处` → 三条路。
## 闭环靠的是既有路径：按下行装区任一颗按钮 → Main 重建世界屏 → 新的一屏从顶端开始 →
## 这一行当场改口。**玩家不必记住它，他只要来回一趟就看得见差别。**
##
## ## 为什么是 `.tscn` 里一个常态隐藏的节点，而不是运行时长出来的 Label
##
## 同 `%Rally` 的处理：**隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算**，故它对「没穿带抗性的
## 东西」的每一屏是零布局成本（新游戏那一屏的读数逐值未变）。而放在 `%NeighborsBox` 里会让那个容器
## 从「只有按钮」变成「按钮 + 一个 Label」—— `test_skeleton_main` 有五处 `get_child(0) as Button`
## 靠着前者。**加一个节点比让五个既有调用点变脆弱便宜。**
##
## ## 为什么它只说玩家自己那一半
##
## 另一半（「我要去的那一格，敌人打什么属性」）**仍够不着**：R10-08 只把四套玩家候选 build 经
## `CbtBuildPreview` 投影成 DTO；本屏没有目的地敌方 roster/preview，也不持有 combat libs。故不能把
## 玩家 build 的属性页反过来冒充某一格敌人的属性。
## **故这一行刻意不出现任何 tile/遭遇的名字**：把「你畏雷」印在某一格旁边，会被读成「这一格有雷」，
## 而屏并不知道那件事。**半句真话在这一格比不说更坏**（S1 那条速度注脚立的同一条纪律）。
##
## ## 为什么有出现条件
##
## 同 S1 的速度注脚三条理由：① 恒在的告示会退化成背景噪音；② 有条件它才是「这身行装的注脚」而不是
## 一条与上下文无关的说明；③ **有条件才写得出差值形式的门**（无条件的东西只能测「它在不在」，
## 而「它永远在」这个失败值会让门全绿）。
func _refresh_exposure() -> void:
	# 两个分支都写（不是只在非空时单向设值）：同 `_refresh_day_and_vitals` 末尾那条纪律 ——
	# 单向覆盖会让「将来有人改成状态变化时重刷」这件事静默留下一行过期的读数。
	_exposure_label.visible = not _exposure.is_empty()
	if _exposure.is_empty():
		_exposure_label.text = ""
		return
	_exposure_label.text = String(SkeletonBattleLog.UI["exposure"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(_resist_parts(_exposure))]


## 若干条抗性/罩门行 → 屏上那几截（`金刚不坏（罩门畏雷） 畏雷 -100%`）。
##
## **「身上」与「强敌身上」共用本函数**（Q-4）：两行问的是同一个问题（「这个单位对这个属性是几」），
## 差别只在主语，而主语由外层模板带（`UI["exposure"]` / `UI["boss_exposure"]`）。
## 共用不是为了省几行 —— **它使「玩家那一行印 −100% 而强敌那一行印 +100%」在结构上不可能发生**，
## 也使「抗/畏」这个方向词在两条线上永远同一个判据。
##
## **正负各一句、词不同**（`抗` / `畏`）：理由写在 `UI["exposure_flaw"]` 上面。
## 判据是 Main 下推的 `ward`（= `bp > 0`），**屏不自己判符号的含义**，也不换算万分比。
static func _resist_parts(rows: Array) -> PackedStringArray:
	var parts: PackedStringArray = []
	for row in rows:
		var e: Dictionary = row
		parts.append(String(SkeletonBattleLog.UI[
				"exposure_ward" if bool(e.get("ward", false)) else "exposure_flaw"]) % [
			String(e.get("perk_name", "")),
			String(SkeletonBattleLog.ELEMENT_TEXT.get(String(e.get("element", "")), e.get("element", ""))),
			int(e.get("percent", 0))])
	return parts


## D-2 天数 + 气血行（**塞进既有的那一行，不新开区块**）：`第 N 天 · 气血 hp/hp_max[（重伤）|（力竭…）]`。
## **为什么非显示不可**：hp 从这一棒起跨场持久 —— 它是整局的有限预算（搜刮要推进天数 → 推进天数要出行 →
## 出行会遭遇 → 遭遇扣血），玩家看不见它就等于在盲拍。**为什么塞进既有行**：世界屏内容早已高于可视区
## （640×360 减 margin = 352px 可用，G1 后实测内容 488px），新开一区就再往下顶一行（lab CLAUDE.md：
## 「再往世界屏加区块时先量、别猜」——本行走的是「先量，量完发现该塞不该加」那条路）。
## **上限读 `player.hp_max` 而非 `stats.hp`**：后者是当前血，拿它当上限则比值恒为满血（正是 D-2 要修的坑）。
## **所有中文经 SkeletonBattleLog const**（禁 world_screen 内联，同 VISIBILITY_TEXT 纪律）。
func _refresh_day_and_vitals() -> void:
	var hp: int = SkeletonGameState.player_hp(_state)
	var hp_max: int = SkeletonGameState.player_hp_max(_state)
	var terminal: bool = SkeletonGameState.is_run_terminal(_state)
	var text: String = String(SkeletonBattleLog.UI["day_vitals"]) % [
		int(_state.get("current_day", 0)), hp, hp_max]
	text += String(SkeletonBattleLog.UI["satiety_vitals"]) % [SkeletonGameState.satiety(_state)]
	# 三档提示。**力竭优先于重伤**——力竭不只是「血少」，它是「动不了」（D-13 起出行/搜刮/作恶/迎战
	# 全部挡住，判据 `SkeletonGameState.can_act`，与结算层那几道闸同一个）。判据一律在 GameState，
	# 屏不自己定 hp 阈值（`is_wounded` 走万分比整数比较，硬约束 #3）。
	# **D-18：死局那一屏，退出口要写明按下去之后该干什么。**「只能重开一局」这句话在 D-13 就写出来了，
	# 但**重开的入口不在这一屏**（在菜单的「新游戏」，得先按「返回」才看得到）——玩家读完那句话仍然
	# 不知道下一步按哪里。**改的是 `%Back` 而不是新造一颗「重开一局」按钮**：`%Back` 在 `%Box` 之外
	# （`BOX_CHILDREN` 那 21 项不含它），零结构 drift、零布局增长；而一键、无警告、直接毁档的重开按钮
	# 会把 D-15 记的那条代价（「新游戏」无确认覆盖旧档）放大，且它等于替用户拍板了 STATUS 顶部那张
	# A/B/C 表里的候选 A —— 那是用户的决策，不是本屏的。
	var dead_end: bool = _dead_end
	if not SkeletonGameState.can_act(_state):
		# **D-13 定了两档、X6 拆成四档、M4 加入市场恢复后成为五档**，不能用同一句话糊过去：
		#   · 有药 + 还能起身 → 两条路都摆出来（不替玩家排序，同 X3「会浪费的药照样可按」那条纪律）；
		#   · 无药 + 还能起身 → 唯有起身。**这一档在 X6 之前根本不存在**，而它此前会被说成「死局」——
		#     那是假话，且是会让玩家直接关掉游戏的那种假话；
		#   · 有药 + 起不来 → D-13 原样那句「服药方可再行」；
		#   · 无药 + 起不来、但 `_dead_end == false` → M4 的市场仍有可执行交易，只诚实提示「尚可交易筹药」；
		#   · 无药 + 起不来 → **真死局**（这才是 A/B/C 要接管的那个终局态）。
		# **不写模棱两可的鼓励话**——诚实优先，同 D-2 当初把 0 血照实写出来的处理。
		# 判据一律在 GameState（`can_rally` 与按钮 disabled、`rally` 的第二道闸共用），屏不自定阈值。
		var can_rally: bool = SkeletonGameState.can_rally(_state)
		var has_cure: bool = _has_cure()
		var key: String = "hp_dead_end"
		if can_rally:
			key = "hp_spent_rally" if has_cure else "hp_spent_rally_only"
		elif has_cure:
			key = "hp_spent"
		elif not dead_end:
			key = "hp_spent_market"
		text += String(SkeletonBattleLog.UI[key])
	elif SkeletonGameState.is_wounded(_state):
		text += String(SkeletonBattleLog.UI["hp_wounded"])
	# **X3：伤药存量跟在气血后面** —— 此前游戏**唯一**提到药的地方是上面那两句力竭文案，也就是说它只在
	# 玩家**已经动不了**的那一屏才开口（X2：21 次死亡里 16 次只差用药纪律）。服药按钮在下半段的行装区、
	# 恒在折叠线以下（D-21），够不到「要不要出这趟门」的那一眼；这一行够得到。
	# **死局那一档不挂**：`hp_dead_end` 里已经写死了「行囊无药」，再挂一次是同一句话说两遍。
	# 有无走 `_has_cure()`（判据与死局文案同一个），数量走 `_cure_count()` —— 两者分工使得「Main 忘了
	# 下推 count」会显示成刺眼的「伤药 0」（本文件测试会红），而不是静默把有药说成无药。
	# **X6：旧伤读数（已经永久折损掉的气血上限总量）** —— 「主动归零在账面上亏在哪」的那个量。
	# 分母（`气血 1/96`）本身已经在变，但玩家不会记得出生上限是 120，故把差额直接写出来。
	# **没折损过就整格不挂**：新游戏那一屏不该出现一个恒为 0 的读数（噪音，且像个会自己涨的东西）。
	# **死局那一档照挂**（区别于伤药那两句的处理）：`hp_dead_end` 一个字都没提上限，不构成重复；
	# 而在真死局那一刻，「这一局一共亏掉了多少」恰恰是玩家唯一还能带走的信息。
	# **排在伤药之前**：它注解的是上一格那个分母（身上的伤），而伤药说的是行囊 —— 两件事各归各的一段。
	var scar: int = SkeletonGameState.hp_max_scar(_state)
	if scar > 0:
		text += String(SkeletonBattleLog.UI["vitals_scar"]) % [scar]
	# **Y3：预警 —— 「此刻被打倒会额外折多少永久上限」。**
	# Y3 让「扣掉的血少于一次起身价钱」的那种败仗折损永久上限，于是**带着薄血出门**多了一笔
	# 事前看不见的钱。X3 的原则：屏负责让他**知道**，不负责替他**决定**（故出行按钮一颗都不 disabled）。
	# **只在他还站得住的时候挂**（`not down`）：倒下之后「再败」不是他此刻面对的问题，
	# 而那几档力竭文案里最长的一行已经占到 546px/628px —— 再挂一句会顶出可视宽（实测在下）。
	# **判据与数都去问 `SkeletonGameState`**（`bruise_if_knocked_out_now` → `collapse_bruise`）：
	# 屏不复述那条算术，否则屏上的数与真正落盘的数会静默分叉（X3 的 `_heal_waste` 那条纪律）。
	# **Y4：同一句话再多说一层 —— 那笔钱换算成「次」是多少。**
	# 第六轮评审抓到的角，病灶不是玩家失去了那次起身，而是**他没法从屏上推出它会失去**：
	# 「再败必添旧伤 23」与「尚可起身 1 次」两个数各自都对，中间那步除法没人替他做。
	# Y4 让折损按整份收（`collapse_bruise`），于是这一步除法**有确定答案了**；本屏把答案直接印出来。
	# **次数同样去问 `SkeletonGameState`**（`rallies_lost_if_knocked_out_now`）——屏一次除法都不做。
	if SkeletonGameState.can_act(_state):
		var next_defeat: int = SkeletonGameState.bruise_if_knocked_out_now(_state)
		if next_defeat > 0:
			var costs_a_rally: bool = SkeletonGameState.rallies_lost_if_knocked_out_now(_state) == 1
			text += String(SkeletonBattleLog.UI[
				"vitals_next_defeat_rally" if costs_a_rally else "vitals_next_defeat"]) % [next_defeat]
	if not dead_end:
		if _has_cure():
			text += String(SkeletonBattleLog.UI["vitals_cure"]) % [_cure_count()]
		else:
			text += String(SkeletonBattleLog.UI["vitals_no_cure"])
	if terminal:
		text = String(SkeletonBattleLog.UI["day_vitals"]) % [
			int(_state.get("current_day", 0)), hp, hp_max]
		text += String(SkeletonBattleLog.UI["satiety_vitals"]) % [SkeletonGameState.satiety(_state)]
	if terminal:
		text += String(SkeletonBattleLog.UI["satiety_terminal"])
	_day_label.text = text
	# 两个分支都写（不是只在死局分支单向覆盖）：`_refresh` 今天只在 `_ready` 里跑一次，但单向覆盖
	# 会让「将来有人改成状态变化时重刷」这件事静默留下一颗回不去的按钮。
	var back_key: String = "back"
	if dead_end:
		back_key = "back_dead_end"
	elif bool(_boss.get("completed", false)):
		back_key = "back_completed"
	var back_copy := String(SkeletonBattleLog.UI[back_key])
	_back.text = ""
	_back.tooltip_text = back_copy
	_back.accessibility_name = back_copy


## X6「勉强起身」按钮（**气血归零的最小可逆占位语义的玩家入口**）。
##
## **只在玩家倒下那一刻出现**（`visible = not can_act`）——这与本屏其它按钮「永远摆着、按不动就 disabled」
## 的既定处理**故意不同**，理由是那条纪律要解决的问题在这里不存在：那些按钮藏起来会让玩家以为
## 「这游戏没有搜刮/没有强敌/没有恢复手段」；而「起身」这件事**只有倒下的人才需要知道它存在**，
## 常驻反而是在满血那一屏摆一颗永远灰着的自伤按钮。**代价（诚实记账）**：一个从没倒下过的玩家
## 不会提前知道倒下要付什么价 —— 那属于「预警」，不在这层最小占位语义的范围（记 STATUS）。
##
## **文案把价钱写全**（折损多少 + 含这次还剩几次）：自动扶起来也能满足「恢复到最低可行动状态」，
## 但那样代价就发生在玩家看不见的地方。**明码标价 = 每一次都要他知情同意一次。**
## 折到底那一档**按钮仍在但 disabled**（同未解锁 build / 满血服药的处理）：他要知道这条路存在过、
## 也要知道此刻为什么按不动。判据全在 `SkeletonGameState.can_rally`，屏不自定阈值。
func _refresh_rally() -> void:
	var down: bool = not SkeletonGameState.is_run_terminal(_state) \
		and SkeletonGameState.player_hp(_state) < SkeletonGameState.MIN_ACTION_HP
	_rally.visible = down
	if not down:
		return
	if SkeletonGameState.can_rally(_state):
		_rally.text = String(SkeletonBattleLog.UI["rally_action"]) % [
			SkeletonGameState.COLLAPSE_HP_MAX_COST, SkeletonGameState.rallies_left(_state)]
		_rally.disabled = false
	else:
		_rally.text = String(SkeletonBattleLog.UI["rally_floored"])
		_rally.disabled = true


## A defeat may leave both a finite medicine and the permanent Rally cost
## available. Promote only strict, already-usable healing rows into a compact
## first-screen surface. This is a projection move, not a new recovery rule:
## the button emits the existing consume intent and Main remains authoritative.
func _refresh_recovery() -> void:
	_recovery_item_ids.clear()
	for child in _recovery_actions.get_children():
		child.free()
	_recovery_panel.visible = false
	_order_map_page_for_recovery(SkeletonGameState.player_hp(_state) <= 0)
	if SkeletonGameState.is_run_terminal(_state) \
			or SkeletonGameState.player_hp(_state) >= SkeletonGameState.MIN_ACTION_HP:
		return
	for raw in _consumables:
		if not _recovery_entry_shape_is_valid(raw):
			for child in _recovery_actions.get_children():
				child.free()
			_recovery_item_ids.clear()
			return
		if not _recovery_entry_is_eligible(raw as Dictionary):
			continue
		var entry := raw as Dictionary
		var item_id := String(entry["id"])
		var button := Button.new()
		button.custom_minimum_size.y = 24.0
		button.text = _consume_text(entry)
		button.set_meta("recovery_kind", "medicine")
		button.set_meta("item_id", item_id)
		button.pressed.connect(_on_consume_pressed.bind(item_id))
		_recovery_actions.add_child(button)
		_recovery_item_ids[item_id] = true
	_recovery_panel.visible = not _recovery_item_ids.is_empty()
	_recovery_prepare.visible = _recovery_panel.visible


static func _recovery_entry_shape_is_valid(raw: Variant) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		return false
	var entry := raw as Dictionary
	if not _has_exact_keys(entry, RECOVERY_ENTRY_KEYS):
		return false
	if typeof(entry["id"]) != TYPE_STRING or String(entry["id"]).is_empty() \
			or typeof(entry["display_name"]) != TYPE_STRING or String(entry["display_name"]).is_empty():
		return false
	for key in [
		"heal", "satiety", "count", "waste", "satiety_waste",
		"hp_before", "hp_after", "hp_cap", "satiety_before", "satiety_after", "satiety_cap",
	]:
		if typeof(entry[key]) != TYPE_INT:
			return false
	if typeof(entry["usable"]) != TYPE_BOOL or typeof(entry["is_food"]) != TYPE_BOOL:
		return false
	return int(entry["heal"]) >= 0 and int(entry["satiety"]) >= 0 \
		and int(entry["count"]) >= 0 and int(entry["waste"]) >= 0 \
		and int(entry["satiety_waste"]) >= 0


static func _recovery_entry_is_eligible(entry: Dictionary) -> bool:
	return int(entry["heal"]) > 0 and int(entry["count"]) > 0 and bool(entry["usable"])


func _first_recovery_action() -> Button:
	if not _recovery_panel.visible:
		return null
	for child in _recovery_actions.get_children():
		if child is Button and child.visible and not (child as Button).disabled \
				and (child as Button).focus_mode != Control.FOCUS_NONE:
			return child as Button
	return null


## 行囊里还有没有**真能回血**的东西（D-13：「有出路」与「死局」的分界）。
##
## **判据用 Main 已下推的 `consumables`，不新开 context 键**：那张表已经把「墓碑键 / 非消耗品 /
## 无效果的消耗品」剔干净了（`SkeletonMain._consume_choices`），屏只需再看一眼「这瓶到底回不回血」——
## `heal <= 0` 的（将来若出现只补内力的丹药）不算出路，否则死局文案会在真死局时说反话。
## **不新开键 = 截图工具零改动**（D3 纪律：往世界屏加区 = 往 `world_context` 加键；这里加的是一句文案，
## 用的全是既有数据，故一个键都不必加）。
func _has_cure() -> bool:
	for entry in _consumables:
		if int((entry as Dictionary).get("heal", 0)) > 0:
			return true
	return false


## 行囊里真能回血的东西**总共有几瓶**（X3；`_has_cure()` 的计数版，判据同上：只算 `heal > 0` 的）。
##
## **为什么与 `_has_cure()` 并存而不是把它换成 `_cure_count() > 0`**：两者回答的是两个问题 ——
## 「还有没有出路」（死局文案的分界，D-13 定的语义）与「还剩多少」（本棒要摆出来的读数）。
## 让前者继续只看 `heal`，则「Main 忘了下推 `count`」这种回归会显示成刺眼的「伤药 0」并被测试逮住，
## 而**不会**把一份还有药的存档静默说成死局 —— 后者是会毁掉一局的错，前者只是难看。
## **不新开 context 键**（D3 纪律）：`consumables` 那张表已经把墓碑键 / 非消耗品 / 无效果的剔干净了。
func _cure_count() -> int:
	var n: int = 0
	for entry in _consumables:
		var e: Dictionary = entry
		if int(e.get("heal", 0)) > 0:
			n += int(e.get("count", 0))
	return n


## CL7b 通缉面板（最小）：读 `_state.wanted`，展示 wanted_tier（中文经 WANTED_TIER_TEXT 查）/ wanted_points /
## bounty。**所有中文经 SkeletonBattleLog const**（禁 world_screen 内联，同 UI["day_vitals"]/VISIBILITY_TEXT 纪律）。
## clean 档也照常显示（wanted 缺失时防御性默认 clean/0/0——世界屏是只读展示，不因数据缺失崩）。
func _refresh_wanted() -> void:
	var wanted: Dictionary = _state.get("wanted", {})
	var tier: String = String(wanted.get("wanted_tier", "clean"))
	var tier_text: String = String(SkeletonBattleLog.WANTED_TIER_TEXT.get(tier, tier))
	_wanted_label.text = String(SkeletonBattleLog.UI["wanted"]) % [
		tier_text, int(wanted.get("wanted_points", 0)), int(wanted.get("bounty", 0))]


func _refresh_hud(cur: WorldTileState) -> void:
	var hp := SkeletonGameState.player_hp(_state)
	var hp_max := SkeletonGameState.player_hp_max(_state)
	_hud_day.text = String(SkeletonBattleLog.UI["hud_day"]) % [
		int(_state.get("current_day", 0))]
	_hud_vitals.text = String(SkeletonBattleLog.UI["hud_vitals"]) % [
		hp, hp_max, SkeletonGameState.satiety(_state)]
	_hud_location.text = String(SkeletonBattleLog.UI["world_broken"]) \
		if cur == null else cur.display_name
	var owned: Dictionary = (_state.get("inventory", {}) as Dictionary).get("owned", {})
	var item_total := 0
	for item_id in owned:
		item_total += int(owned[item_id])
	var resource_total := 0 if cur == null else \
		SkeletonGameState.scavenge_resource_total(_state, cur.id)
	_hud_resources.text = String(SkeletonBattleLog.UI["hud_resources"]) % [
		item_total, SkeletonGameState.commodity_total(_state), resource_total]
	var wanted: Dictionary = _state.get("wanted", {})
	var tier := String(wanted.get("wanted_tier", "clean"))
	var tier_text := String(SkeletonBattleLog.WANTED_TIER_TEXT.get(tier, tier))
	_hud_law.text = String(SkeletonBattleLog.UI["hud_law"]) % [tier_text]
	_hud_law.self_modulate = Ui.SUCCESS if tier == "clean" else Ui.DANGER


## L9b 行装面板（最小 UI）：一行五槽汇总（`%EquipLabel`）+ 一组按钮（`%EquipBox`）——每个非空槽一个
## 「卸下」、行囊里每件可装备物品一个「配上」、**D-4b 起再加每件恢复品一个「服用」**。
## **只读展示 + 发意图**，校验/结算全归 Main
## （`LtLootLedger.equip/unequip` → `Reducer.apply`，同 move/crime/scavenge 的分工——屏不认识 ledger）。
## **所有中文经 SkeletonBattleLog const**（槽名走 `EQUIP_SLOT_TEXT`，模板走 `UI[...]`；禁 world_screen 内联，
## 连 `equip_sep` 那个分隔符也在 const 表里——函数体里 join 一个中文分隔符会绕过缺字门）。
## 物品名（可能是 data 侧中文 display_name，也可能是 Main 兜底的裸 ID）由 Main 下推，同「作恶」按钮惯例。
## **Z4：「配上」/「卸下」两类按钮的文案末尾各接一截属性预览**（`_preview_text`）——「按下去会把我的
## 数字变成什么」。数由 Main 算（`stat_preview`），屏只查中文拼串；**零新节点、零新区**（同 D-4b 把
## 「服用」塞进本区、D-2 把气血塞进天数行的既定处理）。
func _refresh_equip() -> void:
	var parts: PackedStringArray = []
	for row in _equipped_rows:
		var r: Dictionary = row
		var slot: String = String(r.get("slot", ""))
		var name: String = String(r.get("display_name", ""))
		parts.append(String(SkeletonBattleLog.UI["equip_slot_line"]) % [
			String(SkeletonBattleLog.EQUIP_SLOT_TEXT.get(slot, slot)),
			name if not name.is_empty() else String(SkeletonBattleLog.UI["equip_empty"])])
	_equip_label.text = String(SkeletonBattleLog.UI["equipped"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]

	for c in _equip_box.get_children():
		c.queue_free()
	# **S1：这一区里唯一一个屏自己定不了价的数，得由屏自己说出来。**
	# `攻 24→32` 与 `速 14→13` 此前用同一个语法，于是后者读起来像「一小格代价」——而 T-1 实测
	# `speed` 在 battle_sim 只有 `_act_order` 一个消费者、只做比较，所以它没有幅度，只有跨没跨过对方。
	# 那句话为什么只说到这个程度（缺的是 combat 侧一个「把 setup 变成开局出手序」的公共入口）、
	# 为什么写成「可能……也可能……」、为什么是区级一行而不是每颗按钮挂一截（实测余量只有 26px），
	# 三条理由都写在 `SkeletonBattleLog.UI["equip_speed_note"]` 上面。
	# **条件 = 这一屏真的有某一步会改速度**（判据只读 Main 已下推的 `stat_preview`，不新开 context 键、
	# 也不另算一遍属性——同 `_has_cure()` 复用 `consumables` 的分工）。没有速度数就没有这句话：
	# 一句恒在的告示会退化成背景噪音，而且那样它就不再是「这几个数的注脚」了。
	if _any_step_changes_speed():
		var note := Label.new()
		note.text = String(SkeletonBattleLog.UI["equip_speed_note"])
		_equip_box.add_child(note)
	# 先「卸下」（当前穿在身上的，按槽序）再「配上」（行囊里的，按 id 序）——固定顺序 = 确定性、可断言。
	for row in _equipped_rows:
		var r: Dictionary = row
		if String(r.get("id", "")).is_empty():
			continue
		var slot: String = String(r.get("slot", ""))
		var btn := Button.new()
		btn.text = String(SkeletonBattleLog.UI["unequip_action"]) % [
			String(r.get("display_name", "")), String(SkeletonBattleLog.EQUIP_SLOT_TEXT.get(slot, slot))
		] + _preview_text(r.get("stat_preview", {}))
		btn.disabled = SkeletonGameState.is_run_terminal(_state)
		btn.set_meta("equipment_action", "unequip")
		btn.set_meta("item_id", String(r.get("id", "")))
		btn.set_meta("equipment_slot", slot)
		btn.pressed.connect(_on_unequip_pressed.bind(slot))
		_equip_box.add_child(btn)
	# **V2：候选按槽分组，每组一行组标题**（`UI["equip_group"]`，Label 不是 Button）。
	# **分组与组序都不是屏的决定**：`_equippables` 已经由 Main 按 `LtInventory.EQUIP_SLOTS` 排好
	# （见 `SkeletonMain._equip_choices` 那段「为什么这不违反不许替玩家排序」），屏只在 slot 变化时插一行
	# 标题 —— 于是 Main 那边一旦漏排，屏上会出现重复的组标题（看得见），而不是静默失效。
	# **为什么值得加这 5 个 Label**（Z4 §六.3：「不替他决定」正在滑向「不帮他」）：玩家在这一区问的问题
	# 从来是按槽的（「我主手该拿哪把」），而此前 6 件主手候选被 17 件穿不到同一位置的东西打散在 23 行里。
	# 分组把一次决定要扫的行数从 23 降到 ≤6，**且因为槽名从每行收成每组一次，整屏的字反而更少**。
	var group: String = ""
	for entry in _equippables:
		var e: Dictionary = entry
		var slot: String = String(e.get("slot", ""))
		if slot != group:
			group = slot
			var head := Label.new()
			head.text = String(SkeletonBattleLog.UI["equip_group"]) % [
				String(SkeletonBattleLog.EQUIP_SLOT_TEXT.get(slot, slot))]
			_equip_box.add_child(head)
		var btn := Button.new()
		btn.text = String(SkeletonBattleLog.UI["equip_action"]) % [
			String(e.get("display_name", ""))
		] + _preview_text(e.get("stat_preview", {}))
		btn.disabled = SkeletonGameState.is_run_terminal(_state)
		btn.set_meta("equipment_action", "equip")
		btn.set_meta("item_id", String(e.get("id", "")))
		btn.set_meta("equipment_slot", slot)
		# **一颗都不 disabled，哪怕这一步每一项属性都变差**（X3 立的原则，本行是它的第二个落点）。
		# 「攻 38→32 · 速 15→13」在常态下当然是亏，但在「主手那把的词条正在反噬」「下一格要拼速度」
		# 之类的局面下可能恰恰是对的。屏的职责是让他**知道**代价 —— 替他排序或替他锁死，就是
		# X2 里 `greedy_near` 那条脚本的死法（它自己替自己定了「不满血就吃」，21 次死亡里 16 次栽在这）。
		# 同理**不重排**：候选表的顺序是 Main 按 item id 字典序给的确定性序，不是「推荐度」。
		btn.pressed.connect(_on_equip_pressed.bind(String(e.get("id", ""))))
		_equip_box.add_child(btn)
	# 最后是「服用」（D-4b）——行囊里的恢复品。**与「配上/卸下」同住行装区、不新开一区**：世界屏内容
	# 早已高于可视区（G1 后实测 488px vs 可用 352px），新开一区要多一个标题 Label 且触结构 drift 门；
	# 而「随身带的药」本就属于行装。顺序固定（卸下 → 配上 → 服用）= 确定性、可断言。
	for entry in _consumables:
		var e: Dictionary = entry
		var item_id := String(e.get("id", ""))
		if _recovery_item_ids.has(item_id):
			continue
		var btn := Button.new()
		var item_name: String = String(e.get("display_name", ""))
		# **X3：存量印在每一颗服用按钮上**（此前只有名字与回血量 —— 玩家看不到自己有几瓶）。
		# 缺省 0：Main 是 `consumables` 的唯一构造点（D3），下推里少了这个键该看得见，不该由屏编一个数。
		var count: int = int(e.get("count", 0))
		# 可用与否、两维各会浪费多少都由 Main 下推；屏只选文案，不重算 hp/satiety 上限规则。
		btn.text = _consume_text(e, SkeletonGameState.is_run_terminal(_state))
		btn.disabled = not bool(e.get("usable", true))
		btn.set_meta("recovery_kind", "medicine")
		btn.set_meta("item_id", item_id)
		btn.pressed.connect(_on_consume_pressed.bind(item_id))
		_equip_box.add_child(btn)
	# 一个按钮都没有（行囊里既没穿着的、也没可配的、也没可服的）→ 一行说明，而不是空白区（同 no_neighbors）。
	if _equip_box.get_child_count() == 0:
		var lbl := Label.new()
		lbl.text = String(SkeletonBattleLog.UI["equip_none"])
		_equip_box.add_child(lbl)
	_refresh_market()


## Dynamic, one-item market UI in the existing scrollable equipment container.  It adds no
## scene node and performs no price arithmetic; every button carries only side+item id.
func _refresh_market() -> void:
	if _market.is_empty():
		return
	var status: String = String(_market.get("status", "catalog_unavailable"))
	var head := Label.new()
	match status:
		"open":
			head.text = String(SkeletonBattleLog.UI["market_open"]) % [int(_market.get("coin", 0))]
		"no_access":
			head.text = String(SkeletonBattleLog.UI["market_no_access"])
		"terminal":
			head.text = String(SkeletonBattleLog.UI["market_terminal"]) % [int(_market.get("coin", 0))]
		_:
			head.text = String(SkeletonBattleLog.UI["market_catalog_unavailable"])
	_equip_box.add_child(head)

	var receipt: Dictionary = _market.get("receipt", {})
	if not receipt.is_empty():
		var receipt_label := Label.new()
		var side: String = String(receipt.get("side", ""))
		if side == SkeletonMarket.SIDE_LIQUIDATE:
			receipt_label.text = String(SkeletonBattleLog.UI["market_liquidation_receipt"]) % [
				String(receipt.get("display_name", receipt.get("item_id", ""))),
				int(receipt.get("coin_before", 0)), int(receipt.get("coin_after", 0)),
				int(receipt.get("wanted_points_after", 0)), int(receipt.get("law_heat_after", 0))]
		else:
			receipt_label.text = String(SkeletonBattleLog.UI["market_receipt"]) % [
				String(SkeletonBattleLog.MARKET_SIDE_TEXT.get(side, side)),
				String(receipt.get("display_name", receipt.get("item_id", ""))),
				int(receipt.get("quantity", 1)), int(receipt.get("unit_price", 0)),
				int(receipt.get("coin_before", 0)), int(receipt.get("coin_after", 0))]
		_equip_box.add_child(receipt_label)
	if status != "open":
		return
	for row_v in (_market.get("buy_rows", []) as Array):
		_add_market_button(row_v as Dictionary)
	for row_v in (_market.get("sell_rows", []) as Array):
		_add_market_button(row_v as Dictionary)
	for row_v in (_market.get("liquidation_rows", []) as Array):
		_add_market_button(row_v as Dictionary)


func _add_market_button(row: Dictionary) -> void:
	var btn := Button.new()
	var side: String = String(row.get("side", ""))
	var enabled: bool = bool(row.get("allowed", false))
	var name: String = String(row.get("display_name", row.get("item_id", "")))
	var price: int = int(row.get("unit_price", 0))
	if side == SkeletonMarket.SIDE_BUY:
		btn.text = String(SkeletonBattleLog.UI["market_buy"]) % [name, price] if enabled else \
			String(SkeletonBattleLog.UI["market_buy_disabled"]) % [name, price,
				_market_disabled_text(String(row.get("reason", "")))]
	elif side == SkeletonMarket.SIDE_SELL:
		var count: int = int(row.get("sellable_count", 0))
		btn.text = String(SkeletonBattleLog.UI["market_sell"]) % [name, count, price] if enabled else \
			String(SkeletonBattleLog.UI["market_sell_disabled"]) % [name, count, price,
				_market_disabled_text(String(row.get("reason", "")))]
	elif side == SkeletonMarket.SIDE_LIQUIDATE:
		var wanted_delta: int = int(row.get("wanted_delta", 0))
		var heat_delta: int = int(row.get("law_heat_delta", 0))
		var consequence_available: bool = bool(row.get("consequence_available", false))
		if enabled:
			btn.text = String(SkeletonBattleLog.UI["market_liquidate"]) % [
				name, price, wanted_delta, heat_delta]
		elif consequence_available:
			btn.text = String(SkeletonBattleLog.UI["market_liquidate_disabled"]) % [name, price,
				wanted_delta, heat_delta, _market_disabled_text(String(row.get("reason", "")))]
		else:
			btn.text = String(SkeletonBattleLog.UI["market_liquidate_unavailable"]) % [name,
				_market_disabled_text(String(row.get("reason", "")))]
	else:
		btn.text = _market_disabled_text(SkeletonMarket.REASON_BAD_SIDE)
		enabled = false
	btn.disabled = not enabled
	btn.set_meta("market_side", side)
	btn.set_meta("item_id", String(row.get("item_id", "")))
	btn.pressed.connect(_on_market_pressed.bind(side, String(row.get("item_id", ""))))
	_equip_box.add_child(btn)


static func _market_disabled_text(reason: String) -> String:
	return String(SkeletonBattleLog.MARKET_REASON_TEXT.get(reason, reason))


## 消耗品按钮的纯展示拼装。hp-only 继续走 X3 的三条原模板；M5 新增的 satiety-only / mixed
## 形状各自走具名 const，避免隐藏第二维、也避免在屏里内联中文。
static func _consume_text(entry: Dictionary, terminal: bool = false) -> String:
	var item_name: String = String(entry.get("display_name", ""))
	var count: int = int(entry.get("count", 0))
	if bool(entry.get("is_food", false)):
		if terminal:
			return String(SkeletonBattleLog.UI["consume_food_terminal"]) % [item_name, count]
		var food_values: Array = [
			item_name, count,
			int(entry.get("hp_before", 0)), int(entry.get("hp_after", 0)),
			int(entry.get("hp_cap", 0)), int(entry.get("waste", 0)),
			int(entry.get("satiety_before", 0)), int(entry.get("satiety_after", 0)),
			int(entry.get("satiety_cap", 0)), int(entry.get("satiety_waste", 0)),
		]
		return String(SkeletonBattleLog.UI[
			"consume_food_action" if bool(entry.get("usable", true)) else "consume_food_full"
		]) % food_values
	if terminal:
		return String(SkeletonBattleLog.UI["consume_terminal"]) % [item_name, count]
	var heal: int = int(entry.get("heal", 0))
	var satiety_gain: int = int(entry.get("satiety", 0))
	var hp_waste: int = int(entry.get("waste", 0))
	var satiety_waste: int = int(entry.get("satiety_waste", 0))
	var usable: bool = bool(entry.get("usable", true))
	if heal > 0 and satiety_gain > 0:
		if not usable:
			return String(SkeletonBattleLog.UI["consume_mixed_full"]) % [item_name, count]
		if hp_waste > 0 or satiety_waste > 0:
			return String(SkeletonBattleLog.UI["consume_mixed_waste"]) % [
				item_name, count, heal, hp_waste, satiety_gain, satiety_waste]
		return String(SkeletonBattleLog.UI["consume_mixed_action"]) % [
			item_name, count, heal, satiety_gain]
	if satiety_gain > 0:
		if not usable:
			return String(SkeletonBattleLog.UI["consume_satiety_full"]) % [item_name, count]
		if satiety_waste > 0:
			return String(SkeletonBattleLog.UI["consume_satiety_waste"]) % [
				item_name, count, satiety_gain, satiety_waste]
		return String(SkeletonBattleLog.UI["consume_satiety_action"]) % [item_name, count, satiety_gain]
	if not usable:
		return String(SkeletonBattleLog.UI["consume_full"]) % [item_name, count]
	if hp_waste > 0:
		return String(SkeletonBattleLog.UI["consume_waste"]) % [item_name, count, heal, hp_waste]
	return String(SkeletonBattleLog.UI["consume_action"]) % [item_name, count, heal]


## 本屏行装区里，**是否至少有一步真的会改速度**（S1；`equip_speed_note` 那一行的出现条件）。
##
## **只读 Main 已下推的 `stat_preview`**（`_preview_of` → `LtBuildAssembler.augment` 前后的差）——
## 屏不另算一遍、也不新开 context 键（同 `_has_cure()` 复用 `consumables` 的分工、D3 那条「往世界屏
## 加区 = 往 world_context 加键」的反面：这里加的是一句注脚，用的全是既有数据，故一个键都不必加）。
## **这一点是本行的判据不是实现细节**：那句话是给屏上那几个 `速 X→Y` 当注脚的，若它的出现条件走另一条
## 数据路径，就会出现「有速度数却没有注脚」或「有注脚却没有速度数」——两者都是屏自己跟自己不一致。
static func _preview_changes_speed(preview: Variant) -> bool:
	if not (preview is Dictionary):
		return false
	for c in ((preview as Dictionary).get("changes", []) as Array):
		if String((c as Dictionary).get("stat", "")) == SPEED_STAT:
			return true
	return false


func _any_step_changes_speed() -> bool:
	for row in _equipped_rows:
		if _preview_changes_speed((row as Dictionary).get("stat_preview", {})):
			return true
	for row in _equippables:
		if _preview_changes_speed((row as Dictionary).get("stat_preview", {})):
			return true
	return false


## S3「武学」区（战前 build 选择）：一行「武学：<在练的中文名>」+ 每个候选一个「改练 …」按钮。
## **只读展示 + 发意图**，校验/结算全归 Main（`SkeletonGameState.set_loadout → Reducer.apply`，同
## move/crime/scavenge/equip 的分工——屏不认识 Reducer，也不判 loadout 合不合法）。
## **所有中文经 SkeletonBattleLog const**（build 名走 Main 下推的 display_name——那也是从
## `SkeletonBattleLog.BUILD_NAME` 查的；模板走 `UI[...]`；禁 world_screen 内联）。
## 正在练的那一套仍出按钮（再点一次是幂等退化，同「已装备的物品仍列在配上表里」的既定处理），
## 但名字带「（在练）」标记——否则玩家看不出哪一套生效。空列表 → 无按钮（Main 未下推时的降级）。
## **G1 起：未解锁的那几套仍出按钮，但 disabled 且文案改成「（需参悟 <秘籍名>）」** —— 同「强敌」按钮
## 不在场时也照摆的处理：玩家得先看见「有这么一套武学、要去找那本秘籍」，才谈得上为了它去刷一个地点。
## 解锁与否/缺哪本由 Main 下推（`unlocked`/`requirement`），**屏不判解锁规则**（那是玩法规则，归 GameState）。
##
## **X1（2026-08-01）起本区住在上半段**（`%BossFight` 之后、`%EquipTitle` 之前）。**这不是排版偏好，
## 是一条可机械检验的性质**：本函数长出来的按钮数恒等于 `_builds.size()` = `BUILD_CHOICES.size()`，
## 与行囊里有什么、玩到第几天一个字都无关 —— 这一区是**定长**的，符合 D-21 那条分界判据的上半段一侧。
## **改这个函数时唯一要守的就是这条**：若哪天候选表变成「随行囊/进度长出来的」（例如按已学功法
## 动态拼 build），本区就必须搬回下半段，否则「可去之处」会重新变成「行囊碰巧还空着」的侥幸。
## 门 `test_world_screen.test_switching_your_build_sits_above_the_fold` 的第三个场景（满目录）钉着它。
func _refresh_build() -> void:
	if _build_workspace_ready:
		_build_label.text = "装备、心法、经脉与牌组" + _trail_text()
		for child in _build_box.get_children():
			child.queue_free()
		var open := Button.new()
		open.name = "BuildWorkspaceOpen"
		open.text = "打开构筑"
		open.custom_minimum_size.y = 28
		open.pressed.connect(_on_build_workspace_pressed)
		_build_box.add_child(open)
		return
	var current_name: String = ""
	for entry in _builds:
		if bool((entry as Dictionary).get("current", false)):
			current_name = String((entry as Dictionary).get("display_name", ""))
	_build_label.text = String(SkeletonBattleLog.UI["build"]) % [current_name] + _trail_text()

	for c in _build_box.get_children():
		c.queue_free()
	for i in range(_builds.size()):
		var entry: Variant = _builds[i]
		var e: Dictionary = entry
		var name: String = String(e.get("display_name", ""))
		if bool(e.get("current", false)):
			name = String(SkeletonBattleLog.UI["build_current"]) % [name]
		elif not bool(e.get("unlocked", true)):
			name = String(SkeletonBattleLog.UI["build_locked"]) % [
				name, String(e.get("requirement", ""))]
		var btn := Button.new()
		# All four fixed choices remain viewable and focusable. Unlock/current
		# eligibility belongs only to the modal's independent Apply action.
		btn.text = String(SkeletonBattleLog.UI["build_view"]) % [name]
		btn.set_meta("build_preview_id", String(e.get("id", "")))
		btn.pressed.connect(_on_build_view_pressed.bind(i, btn))
		_build_box.add_child(btn)
	_refresh_build_preview_tabs()


func _refresh_build_preview_tabs() -> void:
	_build_preview_tab_buttons.clear()
	for child in _build_preview_tabs_box.get_children():
		child.queue_free()
	for i in range(_builds.size()):
		var entry: Dictionary = _builds[i]
		var tab := Button.new()
		tab.toggle_mode = true
		tab.text = String(entry.get("display_name", ""))
		tab.pressed.connect(_select_build_preview.bind(i))
		_build_preview_tabs_box.add_child(tab)
		_build_preview_tab_buttons.append(tab)


func _select_build_preview(index: int) -> void:
	if index < 0 or index >= _builds.size():
		push_error("SkeletonWorldScreen: build preview tab index is out of range")
		return
	_build_preview_index = index
	for i in range(_build_preview_tab_buttons.size()):
		_build_preview_tab_buttons[i].button_pressed = i == index
	var entry: Dictionary = _builds[index]
	_build_preview_header.text = String(SkeletonBattleLog.UI["build_preview_title"]) % [
		String(entry.get("display_name", ""))]
	_build_preview_scroll.scroll_vertical = 0

	var copy: Dictionary = build_preview_copy(entry)
	_build_preview_strengths.text = String(copy["strengths"])
	_build_preview_costs.text = String(copy["costs"])
	_build_preview_elements.text = String(copy["elements"])
	_build_preview_qi.text = String(copy["qi"])
	_build_preview_apply.disabled = true
	if SkeletonGameState.is_run_terminal(_state):
		_build_preview_apply.text = String(SkeletonBattleLog.UI["build_preview_apply_terminal"])
	elif not bool(copy["valid"]):
		_build_preview_apply.text = String(SkeletonBattleLog.UI["build_preview_apply_invalid"])
	elif bool(entry.get("current", false)):
		_build_preview_apply.text = String(SkeletonBattleLog.UI["build_preview_apply_current"])
	elif not bool(entry.get("unlocked", true)):
		_build_preview_apply.text = String(SkeletonBattleLog.UI["build_preview_apply_locked"]) % [
			String(entry.get("requirement", ""))]
	else:
		_build_preview_apply.disabled = false
		_build_preview_apply.text = String(SkeletonBattleLog.UI["build_preview_apply"])
	_update_build_preview_focus_loop()


## Build row -> display-only category copy. This is intentionally public and
## static so the DTO refusal/translation behavior can be tested without a tree.
static func build_preview_copy(build: Dictionary) -> Dictionary:
	if not _build_preview_is_valid(build):
		var invalid: String = String(SkeletonBattleLog.UI["build_preview_invalid"])
		return {
			"valid": false,
			"strengths": invalid,
			"costs": invalid,
			"elements": invalid,
			"qi": invalid,
		}
	var preview: Dictionary = build["preview"]
	return {
		"valid": true,
		"strengths": _preview_strengths(preview["strengths"]),
		"costs": _preview_costs(preview["costs"]),
		"elements": _preview_elements(preview["element"]),
		"qi": _preview_qi(preview["qi"]),
	}


static func _build_preview_is_valid(build: Dictionary) -> bool:
	var raw: Variant = build.get("preview", null)
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("SkeletonWorldScreen: build preview DTO must be a Dictionary")
		return false
	var preview: Dictionary = raw
	if not _has_exact_keys(preview, BUILD_PREVIEW_KEYS):
		push_error("SkeletonWorldScreen: build preview DTO has unexpected top-level keys")
		return false
	if typeof(preview["loadout_id"]) != TYPE_STRING \
			or String(preview["loadout_id"]) != String(build.get("id", "")):
		push_error("SkeletonWorldScreen: build preview DTO loadout_id mismatch")
		return false
	if typeof(preview["strengths"]) != TYPE_ARRAY or typeof(preview["costs"]) != TYPE_ARRAY:
		push_error("SkeletonWorldScreen: build preview fact groups must be Arrays")
		return false
	for fact in preview["strengths"]:
		if not _preview_fact_is_valid(fact, true):
			push_error("SkeletonWorldScreen: malformed build preview strength fact '%s'" % [
				String((fact as Dictionary).get("code", "")) if fact is Dictionary else ""])
			return false
	for fact in preview["costs"]:
		if not _preview_fact_is_valid(fact, false):
			push_error("SkeletonWorldScreen: malformed build preview cost fact '%s'" % [
				String((fact as Dictionary).get("code", "")) if fact is Dictionary else ""])
			return false
	if not _preview_element_is_valid(preview["element"]):
		return false
	if not _preview_qi_is_valid(preview["qi"]):
		return false
	return true


static func _has_exact_keys(value: Dictionary, expected: PackedStringArray) -> bool:
	var actual: Array = value.keys()
	var wanted: Array = []
	for key in expected:
		wanted.append(key)
	actual.sort()
	wanted.sort()
	return actual == wanted


static func _preview_fact_is_valid(raw: Variant, strength: bool) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("SkeletonWorldScreen: build preview fact must be a Dictionary")
		return false
	var fact: Dictionary = raw
	if not _has_exact_keys(fact, PackedStringArray(["code", "evidence_id", "values"])) \
			or typeof(fact["code"]) != TYPE_STRING \
			or typeof(fact["evidence_id"]) != TYPE_STRING \
			or typeof(fact["values"]) != TYPE_DICTIONARY:
		push_error("SkeletonWorldScreen: malformed build preview fact")
		return false
	var values: Dictionary = fact["values"]
	match String(fact["code"]):
		PREVIEW_CODE_STANCE:
			return strength and _has_typed(values, "stance", TYPE_STRING)
		PREVIEW_CODE_SLOT:
			return strength and _slot_fact_values_are_valid(values)
		PREVIEW_CODE_PASSIVE:
			return strength and _passive_fact_values_are_valid(values)
		PREVIEW_CODE_SLOT_COST:
			return not strength and _has_ints(values, ["slot_index", "qi_cost", "cooldown"])
		PREVIEW_CODE_PASSIVE_BUDGET:
			return not strength and _has_ints(values, ["charges_per_battle"])
		_:
			# A structurally valid future code remains inspectable as unknown(raw).
			return true


static func _slot_fact_values_are_valid(values: Dictionary) -> bool:
	if not _has_ints(values, ["slot_index", "range", "power"]):
		return false
	for key in ["damage_type", "element", "target_rule"]:
		if not _has_typed(values, key, TYPE_STRING):
			return false
	if not _has_typed(values, "conditions", TYPE_ARRAY) \
			or not _has_typed(values, "effects", TYPE_ARRAY):
		return false
	for condition in values["conditions"]:
		if typeof(condition) != TYPE_DICTIONARY \
				or not _has_typed(condition as Dictionary, "kind", TYPE_STRING):
			return false
	for effect in values["effects"]:
		if not _preview_effect_is_valid(effect):
			return false
	return true


static func _passive_fact_values_are_valid(values: Dictionary) -> bool:
	if not _has_typed(values, "trigger", TYPE_STRING) or not values.has("trigger_param") \
			or not [TYPE_NIL, TYPE_INT, TYPE_STRING].has(typeof(values["trigger_param"])) \
			or not _has_typed(values, "effects", TYPE_ARRAY):
		return false
	for effect in values["effects"]:
		if not _preview_effect_is_valid(effect):
			return false
	return true


static func _preview_effect_is_valid(raw: Variant) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		return false
	var effect: Dictionary = raw
	if not _has_typed(effect, "type", TYPE_STRING):
		return false
	match String(effect["type"]):
		"apply_status":
			return _has_ints(effect, ["stacks", "duration", "chance"])
		"shield":
			return _has_typed(effect, "amount", TYPE_INT)
		_:
			return true


static func _preview_element_is_valid(raw: Variant) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("SkeletonWorldScreen: build preview element group must be a Dictionary")
		return false
	var group: Dictionary = raw
	if not _has_exact_keys(group, PackedStringArray(["code", "values", "evidence"])) \
			or not _has_typed(group, "code", TYPE_STRING) \
			or not _has_typed(group, "values", TYPE_DICTIONARY) \
			or not _has_typed(group, "evidence", TYPE_ARRAY):
		push_error("SkeletonWorldScreen: malformed build preview element group")
		return false
	var values: Dictionary = group["values"]
	if not _string_array_at(values, "declared") or not _string_array_at(values, "non_neutral"):
		return false
	for raw_fact in group["evidence"]:
		if not _evidence_is_valid(raw_fact, "element"):
			return false
	return true


static func _preview_qi_is_valid(raw: Variant) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("SkeletonWorldScreen: build preview qi group must be a Dictionary")
		return false
	var group: Dictionary = raw
	if not _has_exact_keys(group, PackedStringArray(["code", "evidence"])) \
			or not _has_typed(group, "code", TYPE_STRING) \
			or not _has_typed(group, "evidence", TYPE_ARRAY):
		push_error("SkeletonWorldScreen: malformed build preview qi group")
		return false
	for raw_fact in group["evidence"]:
		if not _evidence_is_valid(raw_fact, "qi_cost"):
			return false
	return true


static func _evidence_is_valid(raw: Variant, value_key: String) -> bool:
	if typeof(raw) != TYPE_DICTIONARY:
		return false
	var fact: Dictionary = raw
	if not _has_exact_keys(fact, PackedStringArray(["evidence_id", "values"])) \
			or not _has_typed(fact, "evidence_id", TYPE_STRING) \
			or not _has_typed(fact, "values", TYPE_DICTIONARY):
		return false
	var values: Dictionary = fact["values"]
	if not _has_typed(values, "slot_index", TYPE_INT):
		return false
	return _has_typed(values, value_key, TYPE_STRING if value_key == "element" else TYPE_INT)


static func _has_typed(value: Dictionary, key: String, type: int) -> bool:
	return value.has(key) and typeof(value[key]) == type


static func _has_ints(value: Dictionary, keys: Array) -> bool:
	for key in keys:
		if not _has_typed(value, String(key), TYPE_INT):
			return false
	return true


static func _string_array_at(value: Dictionary, key: String) -> bool:
	if not _has_typed(value, key, TYPE_ARRAY):
		return false
	for item in value[key]:
		if typeof(item) != TYPE_STRING:
			return false
	return true


static func _preview_strengths(facts: Array) -> String:
	var lines: Array[String] = []
	for raw in facts:
		var fact: Dictionary = raw
		var values: Dictionary = fact["values"]
		match String(fact["code"]):
			PREVIEW_CODE_STANCE:
				lines.append(String(SkeletonBattleLog.UI["build_preview_stance"]) % [
					_preview_enum(SkeletonBattleLog.STANCE_TEXT, values["stance"])])
			PREVIEW_CODE_SLOT:
				lines.append(String(SkeletonBattleLog.UI["build_preview_slot"]) % [
					int(values["slot_index"]) + 1,
					_preview_enum(SkeletonBattleLog.DMG_TYPE_TEXT, values["damage_type"]),
					_preview_enum(SkeletonBattleLog.ELEMENT_TEXT, values["element"]),
					int(values["range"]), int(values["power"]),
					_preview_enum(SkeletonBattleLog.TARGET_RULE_TEXT, values["target_rule"]),
					_preview_conditions(values["conditions"]),
					_preview_effects(values["effects"]),
				])
			PREVIEW_CODE_PASSIVE:
				var trigger: String = _preview_enum(
					SkeletonBattleLog.TRIGGER_TEXT, values["trigger"])
				var effects: String = _preview_effects(values["effects"])
				match typeof(values["trigger_param"]):
					TYPE_INT:
						lines.append(String(SkeletonBattleLog.UI[
							"build_preview_passive_int_param"]) % [
							trigger, int(values["trigger_param"]), effects])
					TYPE_STRING:
						lines.append(String(SkeletonBattleLog.UI[
							"build_preview_passive_status_param"]) % [trigger, effects])
					_:
						lines.append(String(SkeletonBattleLog.UI["build_preview_passive"]) % [
							trigger, effects])
			_:
				lines.append(_preview_unknown(fact["code"]))
	return String(SkeletonBattleLog.UI["build_preview_strengths"]) % [_preview_lines(lines)]


static func _preview_costs(facts: Array) -> String:
	var lines: Array[String] = []
	for raw in facts:
		var fact: Dictionary = raw
		var values: Dictionary = fact["values"]
		match String(fact["code"]):
			PREVIEW_CODE_SLOT_COST:
				lines.append(String(SkeletonBattleLog.UI["build_preview_slot_cost"]) % [
					int(values["slot_index"]) + 1, int(values["cooldown"]),
				])
			PREVIEW_CODE_PASSIVE_BUDGET:
				lines.append(String(SkeletonBattleLog.UI["build_preview_passive_budget"]) % [
					int(values["charges_per_battle"]),
				])
			_:
				lines.append(_preview_unknown(fact["code"]))
	return String(SkeletonBattleLog.UI["build_preview_costs"]) % [_preview_lines(lines)]


static func _preview_elements(group: Dictionary) -> String:
	var lines: Array[String] = []
	if String(group["code"]) != PREVIEW_CODE_ELEMENTS:
		lines.append(_preview_unknown(group["code"]))
	else:
		var values: Dictionary = group["values"]
		lines.append(String(SkeletonBattleLog.UI["build_preview_element_declared"]) % [
			_preview_element_list(values["declared"]),
		])
		lines.append(String(SkeletonBattleLog.UI["build_preview_element_nonneutral"]) % [
			_preview_element_list(values["non_neutral"]),
		])
		for raw in group["evidence"]:
			var fact: Dictionary = raw
			var fact_values: Dictionary = fact["values"]
			lines.append(String(SkeletonBattleLog.UI["build_preview_element_slot"]) % [
				int(fact_values["slot_index"]) + 1,
				_preview_enum(SkeletonBattleLog.ELEMENT_TEXT, fact_values["element"]),
			])
	return String(SkeletonBattleLog.UI["build_preview_elements"]) % [_preview_lines(lines)]


static func _preview_qi(group: Dictionary) -> String:
	var lines: Array[String] = []
	if String(group["code"]) != PREVIEW_CODE_QI:
		lines.append(_preview_unknown(group["code"]))
	else:
		for raw in group["evidence"]:
			var fact: Dictionary = raw
			var values: Dictionary = fact["values"]
			lines.append(String(SkeletonBattleLog.UI["build_preview_qi_slot"]) % [
				int(values["slot_index"]) + 1, int(values["qi_cost"]),
			])
	return String(SkeletonBattleLog.UI["build_preview_qi"]) % [_preview_lines(lines)]


static func _preview_conditions(conditions: Array) -> String:
	var parts: Array[String] = []
	for raw in conditions:
		var condition: Dictionary = raw
		parts.append(_preview_enum(
			SkeletonBattleLog.CONDITION_KIND_TEXT, condition["kind"]))
	return _preview_join_or_none(parts)


static func _preview_effects(effects: Array) -> String:
	var parts: Array[String] = []
	for raw in effects:
		var effect: Dictionary = raw
		var effect_type: String = String(effect["type"])
		var translated: String = _preview_enum(SkeletonBattleLog.EFFECT_TYPE_TEXT, effect_type)
		match effect_type:
			"apply_status":
				parts.append(String(SkeletonBattleLog.UI["build_preview_effect_status"]) % [
					translated, int(effect["stacks"]), int(effect["duration"]),
					int(effect["chance"]),
				])
			"shield":
				parts.append(String(SkeletonBattleLog.UI["build_preview_effect_shield"]) % [
					translated, int(effect["amount"]),
				])
			_:
				parts.append(_preview_unknown(effect_type))
	return _preview_join_or_none(parts)


static func _preview_element_list(values: Array) -> String:
	var parts: Array[String] = []
	for value in values:
		parts.append(_preview_enum(SkeletonBattleLog.ELEMENT_TEXT, value))
	return _preview_join_or_none(parts)


static func _preview_enum(table: Dictionary, raw: Variant) -> String:
	var value: String = String(raw)
	return String(table[value]) if table.has(value) else _preview_unknown(value)


static func _preview_unknown(raw: Variant) -> String:
	return String(SkeletonBattleLog.UI["build_preview_unknown"]) % [String(raw)]


static func _preview_join_or_none(parts: Array[String]) -> String:
	return String(SkeletonBattleLog.UI["build_preview_none"]) \
		if parts.is_empty() else String(SkeletonBattleLog.UI["build_preview_separator"]).join(
			PackedStringArray(parts))


static func _preview_lines(lines: Array[String]) -> String:
	return String(SkeletonBattleLog.UI["build_preview_none"]) \
		if lines.is_empty() else "\n".join(PackedStringArray(lines))


func _update_build_preview_focus_loop() -> void:
	var controls: Array[Control] = []
	for tab in _build_preview_tab_buttons:
		controls.append(tab)
	controls.append(_build_preview_scroll)
	if not _build_preview_apply.disabled:
		controls.append(_build_preview_apply)
	controls.append(_build_preview_close)
	if controls.is_empty():
		return
	for i in range(controls.size()):
		var control: Control = controls[i]
		var previous: Control = controls[(i - 1 + controls.size()) % controls.size()]
		var next: Control = controls[(i + 1) % controls.size()]
		control.focus_previous = control.get_path_to(previous)
		control.focus_next = control.get_path_to(next)
		control.focus_neighbor_left = control.get_path_to(previous)
		control.focus_neighbor_top = control.get_path_to(previous)
		control.focus_neighbor_right = control.get_path_to(next)
		control.focus_neighbor_bottom = control.get_path_to(next)


func _suspend_world_focus(modal: Control = null) -> void:
	_build_preview_outside_focus_modes.clear()
	_suspend_world_focus_below(self, _build_preview_overlay if modal == null else modal)


func _suspend_world_focus_below(node: Node, modal: Control) -> void:
	for child in node.get_children():
		if child == modal:
			continue
		if child is Control:
			var control := child as Control
			if control.focus_mode != Control.FOCUS_NONE:
				_build_preview_outside_focus_modes[control] = control.focus_mode
				control.focus_mode = Control.FOCUS_NONE
		_suspend_world_focus_below(child, modal)


func _restore_world_focus() -> void:
	for raw in _build_preview_outside_focus_modes:
		if is_instance_valid(raw):
			var control := raw as Control
			control.focus_mode = int(_build_preview_outside_focus_modes[raw])
	_build_preview_outside_focus_modes.clear()


## **Y1「武学」那一行末尾那一截：那几本还缺的秘籍，下一步在哪。**
##
## ## 病灶：屏上有「要什么」，没有「在哪」
##
## `_refresh_build` 上面那几颗灰按钮写着「（需参悟 雷音拳谱）」——**而全游戏说得出「雷音拳谱从哪来」
## 的只有一处**：Q-3 的 `echo_manual_source`，它的判据是 `reachable_here`（见 `_echo_parts` ③），
## **只在玩家已经站在破庙/石佛崖上时才开口**。站在清河镇的新玩家离那儿最近 **4 天**。
## 于是 charter 那句「为了打一个 boss，愿意**去刷一个地点**、找一条线索、换一套 build」
## 的第一个动词在屏上是空的。**这一截补的就是那个空。**
##
## ## 为什么它塞进既有那一行，而不是新开一个常态隐藏的 Label（本仓两条路都有先例，这次靠量的）
##
## 新开节点是 `%Rally`/`%HereEchoLabel`/`%ExposureLabel`/`%BossExposureLabel` 走过四次的路，
## 但那四个**在它们该出现的那一屏之外全是隐藏的**，故零布局成本；**本行恰恰要在新游戏第一屏就出现**，
## 于是它会把 `%Box` 内容最小高从 488 顶到 504 —— 而本文件有**四条**既有的门拿 `488.0` 当读数
## （X6 的隐藏 `%Rally` / Q-3 的清河镇无话可说 / Q-4 的没站在破庙 / D-21 的三态同值），
## 那四条守的是**别的功能**「隐藏节点不吃布局」这条性质。**为了给我这一行让路去改那四个数字，
## 等于拿别人的门给自己的改动开路。** 塞进既有那一行则一位都不用动。
## **量下来也接得动**（同 Q-4 那次两个数都实测的做法）：今天最长形态 **510px**、
## 换上最长地名与两位数天数的构造上界 **564px**，可用 628px（`test_world_screen` 有一道行宽门钉着）。
##
## ## 三档，且**每一档都是 Main 判的**（屏不判优先级、不取 min、不算天数、不换算万分比）
##
##   · 空 dict → 整截不出现。**其中一种是刻意让位**：脚下这一格就是出处时，Q-3 那一行会说
##     「N 套武学要参悟的秘籍，就出在此地」——两行说同一件事就是噪音。
##   · `in_bag` → 「行囊里已有 N 本待参悟」。**0 天，故它排在出处前面**：把一个已经拿到书的玩家
##     支使去再走一趟，比不说还坏，而「参悟」区在折叠线以下、他滚不到。
##   · 否则 → 地名 + 路上几天 + **那儿的收获里有几成是他缺的**。第三格是这一截的诚实边界：
##     没有它，前两格读起来是「去破庙拿书」；有了它才是「去那儿刷」。
##     **天数复用 `_travel_text` 那同一句话**（邻接按钮上印的就是它）—— 一步的价钱与整趟的价钱
##     同词汇同单位，屏上不会出现两套「天」的说法。
func _trail_text() -> String:
	if _manual_trail.is_empty():
		return ""
	var in_bag: int = int(_manual_trail.get("in_bag", 0))
	if in_bag > 0:
		return String(SkeletonBattleLog.UI["build_trail_in_bag"]) % [in_bag]
	return String(SkeletonBattleLog.UI["build_trail"]) % [
		String(_manual_trail.get("display_name", "")),
		String(SkeletonBattleLog.UI["travel_days"]) % [int(_manual_trail.get("days", 0))],
		int(_manual_trail.get("chance_percent", 0))]


## G1「参悟」区：一行「参悟：已习得 N 门」+ 行囊里每本待参悟秘籍一个「参悟 …」按钮。
## **只读展示 + 发意图**，结算全归 Main（`LtLootLedger.learn → Reducer.apply`，同 move/crime/equip 的分工
## ——屏不认识 ledger，也不判「这本教的功法学没学过」）。**所有中文经 SkeletonBattleLog const**。
## 一本可参悟的都没有 → 一行说明而不是空白区（同 `equip_none`/`no_neighbors` 的处理）。
func _refresh_learn() -> void:
	_learn_label.text = String(SkeletonBattleLog.UI["learn_status"]) % [_learned_count]
	for c in _learn_box.get_children():
		c.queue_free()
	for entry in _learnables:
		var e: Dictionary = entry
		var btn := Button.new()
		btn.text = String(SkeletonBattleLog.UI["learn_action"]) % [String(e.get("display_name", ""))]
		btn.disabled = SkeletonGameState.is_run_terminal(_state)
		btn.pressed.connect(_on_learn_pressed.bind(String(e.get("id", ""))))
		_learn_box.add_child(btn)
	if _learn_box.get_child_count() == 0:
		var lbl := Label.new()
		lbl.text = String(SkeletonBattleLog.UI["learn_none"])
		_learn_box.add_child(lbl)


## R10-10 清河切片结论。可见性只消费 Main 下推的 `boss.completed`；AP1 的可重复人次仍只在
## `%BossLabel` 里展示，不参与本屏的完成判定。`display_name` 只填模板，不是第二道完成闸。
func _refresh_completion() -> void:
	var completed: bool = bool(_boss.get("completed", false))
	_completion_label.visible = completed
	if not completed:
		_completion_label.text = ""
		return
	_completion_label.text = String(SkeletonBattleLog.UI["slice_completed"]) % [
		String(_boss.get("display_name", ""))]


## S3「强敌」区（boss 入口）：一行「强敌：<名> · 就在此地／在 <tile 名>[ · 曾放倒 N 人次]」+ 一个「挑战 …」按钮
## （**只在玩家站在 boss 那格时可按**，同「就地搜刮」按钮 disabled 的处理——按钮永远在，让玩家知道
## 这件事存在、且知道要去哪；不是藏起来）。Main 未下推 boss（`_boss` 空）→ 整区隐藏。
## tile 中文名从**本屏已有的 grid** 查（屏本来就为展示装配了一次，不必让 Main 再装配一遍）；
## grid 为 null / 查不到 → 退回裸 tile id（同 `SkeletonBattleLog._label` 的兜底哲学）。
func _refresh_boss(grid: Variant) -> void:
	var has_boss: bool = not _boss.is_empty()
	_boss_label.visible = has_boss
	_boss_fight.visible = has_boss
	_refresh_boss_exposure(has_boss)
	_refresh_boss_preparation(has_boss)
	_clear_boss_confirmation()
	if not has_boss:
		return
	var name: String = String(_boss.get("display_name", ""))
	var here: bool = bool(_boss.get("here", false))
	if here:
		_boss_label.text = String(SkeletonBattleLog.UI["boss_here"]) % [name]
	else:
		var tile_id: String = String(_boss.get("tile_id", ""))
		var tile_name: String = tile_id
		if grid != null:
			var t: WorldTileState = SkeletonGameState.find_tile(grid as WorldGrid, tile_id)
			if t != null and not t.display_name.is_empty():
				tile_name = t.display_name
		_boss_label.text = String(SkeletonBattleLog.UI["boss_elsewhere"]) % [name, tile_name]
	# **AP1：把「你放倒过他几人次」接在这一行末尾** —— 数由 Main 求好（`_boss_offer.knockdowns`，
	# 屏一次算术都不做）。**接在既有那一行而不是新开节点**，两条理由都是量出来的、不是省事：
	#   · **量得下**：这一行自己 192px、接上之后仍远在实测可用宽 620px 以内（Q-4 那次没接上去，
	#     是因为它那一整句接上去要 606px、真余量只剩 14px —— **那是那一句的读数，不是这一行的**；
	#     AM1 立的纪律正是「先量再决定」，故本棒重量了一次，没有照抄那个结论）。有门印着这两个数。
	#   · **主语相同**：上一句刚说完「强敌：<名>」，这一句接着说的是同一个人 ——
	#     新开一行就得把他的名字再写一遍才说得清主语（Q-4 那一行是因为主语从「你身上」换成了
	#     「他身上」才必须独立，这里没有换主语）。
	# **两个分支都要接**（不是只在 `here` 那一支）：这句话说的是**你**干过什么，不是破庙那一格的内容，
	# 故它不挂 `_boss_exposure_label` 那道 `here` 闸 —— 主语不同，披露口径就不同。
	# **0 不印**：state 里没有「挑战过 boss 几次」这一位，0 会把「还没去过」和「去了打不过」
	# 说成同一句（见 `UI["boss_cleared"]` 那段）。
	var knockdowns: int = int(_boss.get("knockdowns", 0))
	if knockdowns > 0:
		_boss_label.text += String(SkeletonBattleLog.UI["boss_cleared"]) % [knockdowns]
	_boss_fight.text = String(SkeletonBattleLog.UI["boss_action"]) % [name]
	# **D-13**：站对地方**且**动得了才按得动（力竭 = 开局即死的一按必输，见 `_enter_world_battle` 的闸）。
	_boss_fight.disabled = not here or not SkeletonGameState.can_act(_state)


## 清河镇私有切磋投影：只消费 Main 已核定的地点闸门、可行动闸门与既有战绩。
## 屏不装配 EncounterSetup、不计算结果，也不维护 UI 计数。
func _refresh_rival() -> void:
	var available: bool = not _rival.is_empty()
	_rival_label.visible = available
	_rival_fight.visible = available
	_rival_fight.disabled = false
	_clear_rival_confirmation()
	if not available:
		return
	var name: String = String(_rival.get("display_name", SkeletonBattleLog.UI["rival_name"]))
	_rival_label.text = String(SkeletonBattleLog.UI["rival_here"]) % [name, int(_rival.get("wins", 0))] \
		+ String(SkeletonBattleLog.UI["rival_preflight_note"])
	_rival_fight.text = String(SkeletonBattleLog.UI["rival_preflight_action"])
	_rival_fight.accessibility_name = _rival_fight.text
	_rival_fight.tooltip_text = String(SkeletonBattleLog.UI["rival_preflight_tooltip"])



## Skeleton-private, read-only preparation summary. Every fact already exists in
## the current world context; this helper does not score readiness, recommend a
## build, inspect combat libraries, or infer a victory probability.
func _refresh_boss_preparation(has_boss: bool) -> void:
	var show: bool = has_boss and bool(_boss.get("here", false))
	_boss_preparation_label.visible = show
	if not show:
		_boss_preparation_label.text = ""
		return
	var current_builds: Array[String] = []
	for raw in _builds:
		if not (raw is Dictionary):
			_boss_preparation_label.text = String(SkeletonBattleLog.UI["boss_prepare_unverified"])
			return
		var row: Dictionary = raw
		if bool(row.get("current", false)):
			var name: String = String(row.get("display_name", ""))
			if not name.is_empty():
				current_builds.append(name)
	if current_builds.size() != 1 or _equipped_rows.is_empty():
		_boss_preparation_label.text = String(SkeletonBattleLog.UI["boss_prepare_unverified"])
		return
	var equipped_count: int = 0
	var equipped_slots: Dictionary = {}
	for raw in _equipped_rows:
		if not (raw is Dictionary):
			_boss_preparation_label.text = String(SkeletonBattleLog.UI["boss_prepare_unverified"])
			return
		var equipped_row := raw as Dictionary
		var slot: String = String(equipped_row.get("slot", ""))
		if slot.is_empty() or equipped_slots.has(slot) or not equipped_row.has("id"):
			_boss_preparation_label.text = String(SkeletonBattleLog.UI["boss_prepare_unverified"])
			return
		equipped_slots[slot] = true
		if not String(equipped_row.get("id", "")).is_empty():
			equipped_count += 1
	var equippable_count: int = 0
	for raw in _equippables:
		if not (raw is Dictionary) or String((raw as Dictionary).get("id", "")).is_empty():
			_boss_preparation_label.text = String(SkeletonBattleLog.UI["boss_prepare_unverified"])
			return
		equippable_count += 1
	var scavenge_text: String
	if not SkeletonGameState.can_act(_state):
		scavenge_text = String(SkeletonBattleLog.UI["boss_prepare_scavenge_blocked"])
	else:
		var here_id: String = String(_state.get(
			"player_tile", SkeletonGameState.WORLD_START_TILE))
		if not SkeletonGameState.has_scavenge_source(_state, here_id):
			scavenge_text = String(SkeletonBattleLog.UI["boss_prepare_scavenge_none"])
		elif SkeletonGameState.can_scavenge(_state, here_id):
			scavenge_text = String(SkeletonBattleLog.UI["boss_prepare_scavenge_ready"])
		else:
			scavenge_text = String(SkeletonBattleLog.UI["boss_prepare_scavenge_done"])
	_boss_preparation_label.text = String(SkeletonBattleLog.UI["boss_prepare"]) % [
		current_builds[0], equipped_count, _equipped_rows.size(), equippable_count, scavenge_text]


## **Q-4「强敌身上」一行（`%BossExposureLabel`）：那个 boss 自己挂着的词条对各属性是几。**
##
## ## 病灶：`chen_yu.oneshot` 打得动金刚尊者是有机制原因的，而玩家没有任何一处读得到它
##
## 那个原因就是 boss 单位自己挂着 `status.qinghe.jingang_bufang`（`resists.thunder = −10000`）。
## 「金刚不坏（**罩门畏雷**）」这句话写在词条名里两个月，**而它从来只挂在玩家那一侧的装备上**
## （R2 把玩家侧那半个印出来了）；挂在 boss 身上的那一份 —— 也就是**唯一真正影响 charter 那句话的
## 那一份** —— 一个字都没上过屏。Q-3 §五把这一条判成「最便宜的一棒」：链是通的、只差一个 context 键。
##
## ## 它只说静态内容事实，**不算战斗**（这是判据不是措辞）
##
## 屏说得出的：「他身上挂着一条词条，那条词条对雷是 −100%」——`EncounterSetup` 里躺着的静态内容，
## 与印 `LtItemDef.stat_mods` 的「防 +14」同类。
## 屏说**不出**、本行一个字都不许暗示的：「所以你打得赢」。那要三样东西，一样都不在展示链上 ——
## R10-08 后，玩家可在独立说明窗读到自己这套 build 是否声明雷属性；**本行仍说不出「所以能赢」**：
## 那个乘区换算成多少伤害要 `DamagePipeline`（禁入名单），这一场怎么走则要真跑一遍
## （ADR-0005 #9 红线），且本行没有把两份事实做推荐/胜率式合并。
## **故 `UI["boss_exposure_blind"]` 那半句与那个数同生共死**（本函数无条件把它接在末尾，
## 有一道门钉着这件事）：没有它，上一句会被读成「换套 build 就能赢」。
##
## ## 为什么挂 `here` 这道闸（**这是本行唯一一处「屏自己做的决定」，所以它欠一个交代**）
##
## 判据 = `_boss.here`（`SkeletonGameState.can_fight_boss`，与「挑战」按钮**同一个**判据，屏不另定一个）。
## 三条理由：
##   ① **与本屏既有的披露口径一致**：邻接按钮那两格（匪患 / 战绩）挂可见度闸，因为它们说的是**别处**
##      的内容；Q-3 那一行不挂闸，因为它说的是**脚下这一格**（「当前格的内容对站在上面的人不是秘密」）。
##      boss 身上挂着什么，是**破庙那一格的内容** —— 按同一条口径，它对站在破庙的人不是秘密，
##      对站在清河镇的人则还不是他探明了的事。**不挂闸就等于给了一条无需走到跟前的情报**，
##      而 charter 那句话里「**找一条线索**」正是这一步。
##   ② **它把决定与信息摆在同一屏**：站在破庙时，这一行的上一行是「强敌：… · 就在此地」、
##      下一行就是「挑战」按钮；同一屏再往上是 Q-3 那句「3 套武学要参悟的秘籍，就出在此地」，
##      再往下是「参悟」与「武学」两区。**charter 那句话的四个动作（刷一个地点 / 找一条线索 /
##      换一套 build / 挑战）第一次全部落在同一屏上。**
##   ③ **零布局成本**：没站在破庙的每一屏（新游戏站的清河镇也在内）这一行是隐藏的，
##      而隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算 —— 488 / 496 / y=68 三条既有读数逐值不变。
## **代价（诚实记账）**：没走到破庙的玩家读不到这件事；`%BossLabel` 仍然无条件告诉他「强敌在破庙」，
## 故这条路是通的，但它确实**多要求一次出行**。若将来判定这一步太贵，去掉的是这道闸而不是这一行
## （本文件有一道门枚举七格，那时它会红一次 —— 那正是一次显式决定该有的样子）。
##
## ## 为什么是新节点，而不是接在 `%BossLabel` 那一行末尾（本仓「优先塞进既有那一行」的既定路）
##
## **量下来接得动，但余量不够**（Q-3 §9.3 那条教训的直接继承：同一条纪律在短读数上对、在整句上
## 可能给相反答案）。**两个数都是实测**（`test_q4_the_boss_line_is_measured_and_so_is_the_line_it_did_not_join`
## 拿同一个 Label 当尺子量的，两次同口径）：
##   · `%BossLabel` 那一行「强敌：破庙·金刚尊者 · 就在此地」自己 **192px**，接上这一整句之后 **606px**
##     —— 可用 628px，**余量只剩 22px**（比 S1 记的行装按钮那 26px 还窄）；
##   · **独立一行 450px，余 178px。**
## 22px 装不下「内容再给 boss 加一条带 `resists` 的词条」——那会当场多约 190px 直接撑破，
## 而横向滚动是关掉的（撑破 = 被裁掉，比换行更坏）。
## **代价（诚实记账）**：换来的是 `%Box` 多一个子节点（24 → 25，drift 门跟着改一次 = 一次显式决定），
## 与破庙那一屏 **+16px** 内容高（同格 A/B 实测，非推算；那一屏本来就要滚动）。
func _refresh_boss_exposure(has_boss: bool) -> void:
	# 两个分支都写（不是只在有话可说时单向设值）：同 `_refresh_here_echo` / `_refresh_exposure` 末尾
	# 那条纪律 —— 单向覆盖会在「将来有人改成状态变化时重刷」那一天静默留下一行过期的读数。
	var show: bool = has_boss and bool(_boss.get("here", false)) and not _boss_exposure.is_empty()
	_boss_exposure_label.visible = show
	if not show:
		_boss_exposure_label.text = ""
		return
	var parts: PackedStringArray = _resist_parts(_boss_exposure)
	# 诚实边界：把这一行提到的属性原样列出来，说「你打不打得出它，此处不知」。
	# **属性名从同一批行里取**（不是另写一个 token）：内容再加一个属性，这半句自己跟着长。
	var elements: PackedStringArray = []
	for row in _boss_exposure:
		var name: String = String(SkeletonBattleLog.ELEMENT_TEXT.get(
			String((row as Dictionary).get("element", "")), (row as Dictionary).get("element", "")))
		if not elements.has(name):
			elements.append(name)
	parts.append(String(SkeletonBattleLog.UI["boss_exposure_blind"]) % [
		String(SkeletonBattleLog.UI["loot_sep"]).join(elements)])
	_boss_exposure_label.text = String(SkeletonBattleLog.UI["boss_exposure"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]


## 玩家犯案入口「作恶」区（最小 UI）：清空重建每罪一个按钮（同 %NeighborsBox 的邻接按钮模式）。text =
## ClCrimeDef.display_name（data 侧中文，缺字门扫 data/ 已覆盖，可直接显示——同 HereLabel 显示 tile
## display_name 的先例），按下发 `crime_requested(id)` 交 Main 结算。空列表（crime_defs 加载失败）→ 无按钮，不崩。
func _refresh_crimes() -> void:
	for c in _crime_box.get_children():
		c.queue_free()
	# **D-13：力竭时作恶按钮 disabled，但按钮仍在**（同移动/搜刮/强敌四组的统一处理）。作恶也是一次
	# 改变世界的行动（wanted/bounty/law_heat 全被抬起来），判据经 `can_act` 与 Main 那道结算闸共用。
	var able: bool = SkeletonGameState.can_act(_state)
	for entry in _crimes:
		var e: Dictionary = entry
		var btn := Button.new()
		btn.text = String(e.get("display_name", ""))
		btn.disabled = not able
		btn.pressed.connect(_on_crime_pressed.bind(String(e.get("id", ""))))
		_crime_box.add_child(btn)


## L9a/M3 搜刮面板（最小）：一行「行囊 N · 货资 N · 余材 N · <可搜/冷却/无来源>」+ 一个按钮 +
## 一行上次所得回执。**只读展示 + 发意图**，掷骰/结算全归 Main（同 move/crime 的分工）。
## 按钮 `disabled` 的两个条件正交：**无 authored 掉表且资源池已空**（`has_scavenge_source`）与**冷却未过**
## （`SkeletonGameState.can_scavenge`）——分开显示，玩家才知道是「这地方没东西」
## 还是「过几天再来」。**所有中文经 SkeletonBattleLog const**（禁 world_screen 内联，同 UI["day_vitals"] 纪律）。
## cur 为 null（世界装配失败）→ 无可搜、按钮禁用（世界屏是只读展示，不因数据缺失崩）。
##
## **V-1b：那两档现在各带一个数，而它是这一屏上「天数」第一次有价钱。**
## 「可搜」那一档印**此刻搜下去要隔几天才能再来**（`scavenge_cooldown_days`）、
## 「已搜过」那一档印**第几天可再搜**（`scavenge_ready_day`）。
## **屏一次算术都不做**（同 W-1 的脚程、Q-4 的罩门换算）：两个数各去问 `SkeletonGameState` 上那两个
## static，而 `can_scavenge` 自己就是拿 `scavenge_ready_day` 判的 —— 屏上印的那个期限与按钮
## enabled 与否**同源**，不可能各说各话。
func _refresh_loot(cur: WorldTileState) -> void:
	var has_source: bool = cur != null and SkeletonGameState.has_scavenge_source(_state, cur.id)
	var ready_to_scavenge: bool = has_source and SkeletonGameState.can_scavenge(_state, cur.id)
	var status: String = String(SkeletonBattleLog.UI["scavenge_none"])
	if has_source:
		status = String(SkeletonBattleLog.UI["scavenge_ready"]) % [
			SkeletonGameState.scavenge_cooldown_days(int(_state.get("current_day", 0)))
		] if ready_to_scavenge else String(SkeletonBattleLog.UI["scavenge_done"]) % [
			SkeletonGameState.scavenge_ready_day(_state, cur.id)]
	# **D-13：第三个正交条件——玩家动不动得了**（`can_act`，与 `SkeletonGameState.scavenge` 的结算层闸
	# 共用同一判据）。**力竭的文案优先**：上面三条说的是「这地方有没有东西可搜」，这一条说的是
	# 「你搜不动」——显示成「此地已搜过」会是**假话**（过几天来还是搜不动）。按钮仍摆着不藏起来。
	var terminal: bool = SkeletonGameState.is_run_terminal(_state)
	var able: bool = SkeletonGameState.can_act(_state)
	if terminal:
		status = String(SkeletonBattleLog.UI["satiety_terminal"])
	elif not able:
		status = String(SkeletonBattleLog.UI["scavenge_spent"])
	_loot_label.text = status
	_scavenge.disabled = not ready_to_scavenge or not able

	# 上次所得回执：只在「刚搜过」这一次重建时显示（空手而归也要说一声，否则玩家分不清「没搜成」和「没搜到」）。
	_loot_found_label.visible = _scavenged_now
	if _scavenged_now:
		_loot_found_label.text = String(SkeletonBattleLog.UI["loot_none"]) if _loot.is_empty() else (
			String(SkeletonBattleLog.UI["loot_found"]) % [
				String(SkeletonBattleLog.UI["loot_sep"]).join(PackedStringArray(_loot))])
	else:
		_loot_found_label.text = ""


## **Z4：把「按下去会把我的数字变成什么」拼成按钮末尾那一截**（`配上 老铁剑（主手） · 攻 24→32 · 速 14→13`）。
##
## **屏一次算术都不做**：`{changes: [{stat, from, to}...], perks_gained: [{id, display_name}], perks_lost: [同]}`
## 由 Main 用 `LtBuildAssembler.augment(之后) − augment(之前)` 算好下推（见 `SkeletonMain._preview_of`）。
## 这里只做「查中文 + 拼串」——同 `_bandit_text` 只查表不定阈值、`consume_waste` 的浪费量由 Main 算的分工。
## **词条名连屏都不查**（V2）：它由 Main 从 combat 的 `StatusDef.display_name` 翻好放进 `display_name`，
## 屏只负责用 `loot_sep` 串起来 —— 屏侧一个 `status.*` 字面量都没有。
## **为什么这条纪律在这一格特别要紧**：屏上这个数是一句**对玩家的承诺**（「装上去就会变成 32」），
## 屏若自己算一遍，它与真进战斗时 `assemble → augment` 算出来的数就会静默分叉 —— 那不是显示 bug，
## 是**屏在骗人**。X3 的 `_heal_waste` 已经为同一条纪律付过一次账。
##
## 三档输出：**空 dict = Main 算不出来**（坏档/目录缺失 → 退回原按钮文案，不编数也不留半句话）·
## **空 changes = 真的什么都不变**（明说，见 `stat_unchanged` 为什么不能沉默）· 否则逐项列出。
static func _preview_text(preview: Variant) -> String:
	if not (preview is Dictionary) or (preview as Dictionary).is_empty():
		return ""
	var p: Dictionary = preview
	var parts: PackedStringArray = []
	for c in (p.get("changes", []) as Array):
		var e: Dictionary = c
		var stat: String = String(e.get("stat", ""))
		parts.append(String(SkeletonBattleLog.UI["stat_change"]) % [
			String(SkeletonBattleLog.STAT_TEXT.get(stat, stat)), int(e.get("from", 0)), int(e.get("to", 0))])
	# **词条那条通道也要出现在这一行，而且要说得出它是什么**（V2；Z4 只说得出条数，见 `stat_perk_gained`
	# 的注释为什么值得补名字）。**得与失两边都报**：只报「得」会让「卸下 玄铁令 · 防 12→10」把丢掉
	# `status.poyao` 这件事吞掉 —— 那正是 Z4 变异钉 ③「只报喜不报忧」，只不过换了一条通道。
	# **得失成对时合成一截 `A→B`**（同槽换一件、两件都带词条）：与属性那几截同一个语法，且比拆成两句
	# 省 66px —— 而那 66px 是本棒实测唯一能让最长那颗按钮从 704px 落回可用宽以内的三处减之一
	# （见 `UI["equip_action"]` 的注释；⚠ 那段原写「628px」，AK1 实测真可用宽是 **620px**）。
	# **顺序固定：先属性、再词条** = 确定性、可断言。
	# ⚠ **AK1 记一条给下一个动这一行的人**：这个顺序把词条放在**尾部**，而 AK1 实测撑破时被切掉的
	# 恰是尾部（按钮不换行不自截，是整条滚动区被顶出视口）⇒ **词条那一截是最先失去的那一截**。
	# 今天余量 18px，撑不破；**要是哪天余量变负，处置是把词条挪到属性之前，不是删字**
	# （词条通道 W2 实测中位 −13.25pp 力竭率，而屏上那个 `attack` 维只值 −0.75/−3.25pp
	#  —— 该活下来的是大的那条通道）。**今天不动**：改印法要重产全部行装截图，而它此刻不解决任何问题。
	var gained: Array = p.get("perks_gained", [])
	var lost: Array = p.get("perks_lost", [])
	if not gained.is_empty() and not lost.is_empty():
		parts.append(String(SkeletonBattleLog.UI["stat_perk_swapped"]) % [
			_perk_names(lost), _perk_names(gained)])
	else:
		_append_perks(parts, gained, "stat_perk_gained")
		_append_perks(parts, lost, "stat_perk_lost")
	if parts.is_empty():
		return String(SkeletonBattleLog.UI["stat_unchanged"])
	return String(SkeletonBattleLog.UI["stat_preview"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]


## 一截词条名（`[{id, display_name}]` → 「词条 破釜、慧眼（识破罩门）」）追加进预览。空列表 = 不追加。
## **名字直接用 Main 翻好的 `display_name`**（权威 = combat 的 `StatusDef`，见 `SkeletonMain._perk_name`）：
## 屏侧不查表、不兜底、也没有一份 `status.*` → 中文的表。**连接符复用 `loot_sep`**（「、」）——
## 它已经是本表里那个「若干件东西的列举分隔符」（搜刮回执用的同一个），不为同一件事再登记第二个字。
static func _append_perks(parts: PackedStringArray, perks: Variant, template_key: String) -> void:
	if not (perks is Array) or (perks as Array).is_empty():
		return
	parts.append(String(SkeletonBattleLog.UI[template_key]) % [_perk_names(perks as Array)])


## `[{id, display_name}]` → 「破釜、慧眼（识破罩门）」。名字直接用 Main 翻好的（权威见 `_append_perks`）。
static func _perk_names(perks: Array) -> String:
	var names: PackedStringArray = []
	for row in perks:
		names.append(String((row as Dictionary).get("display_name", "")))
	return String(SkeletonBattleLog.UI["loot_sep"]).join(names)


static func _vis_text(vis: String) -> String:
	return String(SkeletonBattleLog.VISIBILITY_TEXT.get(vis, vis))


## **W-1 脚程：按下这颗按钮要付几天。**
##
## ## 病灶：天数是这一屏上唯一只能靠出行推进的量，而它在屏上只有余额、没有价钱
##
## 几乎所有「随时间变化」的东西都按天算（通缉衰减 `ClLawSim.day_tick` / 资源恢复 `WorldTick` /
## 搜刮冷却 `can_scavenge`），而**推进天数唯一的通道是出行**（全仓只有 `move_to` 里那个逐日循环
## 会产 `day_advance`）。于是「去哪」这颗按钮同时是**唯一的时钟**。
## 在 W-1 之前，屏上关于天数只有最上面那一行 `第 N 天`（**余额**）——
## **价钱一个字都没有**：黑风寨山脚 3 天、清河镇 1 天、其余 2 天，玩家按下去才知道。
##
## ⚠ **一句照实说的话（W-1 量下来的，写在这里免得下一棒把它当成经济设计）**：
## 上面那三条**全部是随天数变好**的（通缉降、资源涨、搜刮冷却重置），
## 而全仓**没有任何一条机制随天数变坏、也没有任何期限**（`current_day` 的全部消费点逐条点过，
## 留档 `reports/w1_the_price_that_was_not_a_price.md` §六）。
## 也就是说 **`travel_cost` 今天是「延迟」而不是「代价」** —— 一步 3 天与一步 2 天的机制差别是 0
## （出行遭遇按**进入的 tile** 掷一次、追捕按**到达**掷一次，两者都与 `travel_cost` 无关）。
## **这一行仍然值得印**：它是一个真的、可验证的、玩家此前看不见的数，而它一旦成为代价
## （ROADMAP 那条「给每条随时间变好的机制配一条随时间变差的」落地时），屏这一侧一个字都不用改。
## **不值得的是把「天数是主货币」当成继续往这一格加东西的理由。**
##
## ## 真相源只有一份，屏在这里做的是「读」不是「算」
##
## `travel_cost` 的权威是 **tile 内容**（`world_tile_lab/data/tiles/*.json` → `WorldTileState.travel_cost`，
## 默认值 1 也住在 `world_tile_lab` 那边，屏**不抄默认值**），
## 而「一次出行要付几天」的规则是 **`TravelResolver.travel`**：`days_elapsed += t.travel_cost`，
## **只按「进入」的 tile 累加，起点不计**。
## 本函数读的正是那个字段本身（`tile` 就是屏为展示装配的那张 `WorldGrid` 里的同一个对象）——
## **零算术、零默认值、零第二张表**。
##
## ⚠ **诚实边界：屏在这里复述了 `TravelResolver` 那条规则的一个退化情形。**
## 「这一步 = 进入一个相邻格 = 付它一格的 `travel_cost`」这句话是**单跳**下的 travel 规则，
## R10 起 `TravelResolver.quote` 是零 RNG 的公共权威；Main 把 quote 与 survival 预演组合成
## exact-key TravelOffer。按钮里的天数与第二行温饱后果都只读该 DTO，屏不再碰 tile.travel_cost，
## executor 则重新报价并让真实 travel 执行同一 plan。
##
## ## 为什么它不挂可见度闸（与匪患/战绩那两格判据不同）
##
## 那两格说的是**目的地的内容**（「那一格有人」是玩家还没探明的事）；
## 脚程说的是**这一步的价钱**，而 D-13/X3 立的口径是「屏负责让他**知道**代价，不负责替他**决定**」
## —— 一个连价钱都不告诉他的选项，玩家没法「知情同意」。
## 何况这条路他此刻就站在路口上：**「从这儿走到那儿有多远」不是目的地的秘密**。
static func _travel_text(offer: Dictionary) -> String:
	if not SkeletonGameState.is_valid_travel_offer(offer):
		return String(SkeletonBattleLog.UI["travel_unavailable"])
	return String(SkeletonBattleLog.UI["travel_days"]) % [
		int((offer["quote"] as Dictionary)["days_elapsed"])]


static func _travel_consequence_text(offer: Dictionary) -> String:
	if not SkeletonGameState.is_valid_travel_offer(offer):
		return String(SkeletonBattleLog.UI["travel_unavailable"])
	var template: String = String(SkeletonBattleLog.UI[
		"travel_terminal" if bool(offer.get("terminal_on_arrival", false)) else "travel_budget"])
	return template % [
		int(offer["satiety_before"]), int(offer["satiety_after"])]


func _route_text(tile: WorldTileState, offer: Dictionary) -> String:
	if tile.visibility == "unknown":
		# The hex already encodes fog through one neutral fill and question-mark
		# glyph. Keep its visible and accessibility names equally terse so the
		# compact atlas cannot leak or duplicate destination information.
		return "?"
	var disclosure: String = _bandit_text(tile)
	var qi: String = _qi_text(tile)
	if not qi.is_empty():
		disclosure += String(SkeletonBattleLog.UI["equip_sep"]) + qi
	var tally: String = _tally_text(tile)
	if not tally.is_empty():
		disclosure += String(SkeletonBattleLog.UI["equip_sep"]) + tally
	return String(SkeletonBattleLog.UI["neighbor"]) % [
		tile.display_name,
		_travel_text(offer), _vis_text(tile.visibility), disclosure]


## D-18 匪患披露：这一格的遭遇几率，**按它的可见度分档说到什么程度**。
##   · `unknown` → 「匪患不明」（没探过就是不知道，不编）
##   · `rough`   → 粗略档（太平／稀少／常有／猖獗）
##   · `known` / `insight` → 准数（「匪患 30%」）
## **屏不定任何阈值、也不判「这一格会不会掷骰」**：三条判据（披露模式 / 粗略档门限 / 有效遭遇率）
## 全在 `SkeletonGameState`，本函数只做「查表 → 拼中文」，中文全部来自 `SkeletonBattleLog` const
## （同 `_vis_text` / `EQUIP_SLOT_TEXT` 的既定分工）。
static func _bandit_text(tile: WorldTileState) -> String:
	var bp: int = SkeletonGameState.tile_ambush_bp(tile)
	match SkeletonGameState.bandit_disclosure(tile.visibility):
		SkeletonGameState.BANDIT_EXACT:
			return String(SkeletonBattleLog.UI["bandit_exact"]) % [SkeletonGameState.bandit_percent(bp)]
		SkeletonGameState.BANDIT_BAND:
			var band: String = SkeletonGameState.bandit_band(bp)
			return String(SkeletonBattleLog.BANDIT_BAND_TEXT.get(band, band))
		_:
			return String(SkeletonBattleLog.UI["bandit_hidden"])


## **P2 回顾式战绩：这条路上会撞见的人，你放倒过几次。**
##
## ## 为什么它长在邻接按钮上，而不是又一行「身上」那样的区级说明
##
## 它是**逐格不同**的一句话 —— 而这一屏上唯一逐格存在的东西就是那几颗按钮。
## R2 那一行说的是玩家自己（一句话对所有格子成立），故它是区级的；本格说的是「这一条路」，
## 印在区级就必须把地名写进去，而一旦写进去就得为「三条路三句话」另造一套排版。
## **按钮本来就是那个排版。**（余量也够：邻接按钮此前 194px / 可用 628px，见本文件那道行宽门。）
##
## ## 三档，且**两种「零」是两句不同的话**（这是判据不是措辞）
##
##   · **一场仗都没打过** → 「未曾交手」。**第一次路过时它就是这句** —— 这条通道的诚实边界
##     不写在注释里，写在玩家眼前那颗按钮上。判据走 `SkeletonGameState.battles_fought`
##     （**不是** `wins + losses`：脱离与打满回合两侧都不计，用它会把「每次都逃出来」说成「没打过」）。
##   · **打过、但这一格名册里一个都没放倒** → 「未逢一胜」。
##   · **放倒过** → 「曾放倒 N 人次」。
## 把前两档说成同一句 = 屏把「你还没开始」与「你打不过这里」说成了同一件事，
## 而这两种处境要玩家做的事恰好相反（去打一次 / 换套家伙再来）。
##
## ## 两道闸，各自的理由不同
##
##   · **`_tally` 里没有这个 tile → 不印**：那是「这条路上根本没人拦你」（清河镇挂不到任何遭遇表）。
##     它与「有人拦你、你一个没放倒过」是两件事，`_tile_tally` 刻意用**键在不在**而非值 0 区分。
##   · **可见度不足（`BANDIT_HIDDEN` 档）→ 不印**：与匪患披露**同一道闸，同一个判据函数**。
##     战绩本身是玩家自己的事、不必藏；要藏的是它顺带泄露的那件内容事实——
##     「这一格有人」。`unknown` 那一档连「匪患不明」都还在说「我不知道」，
##     这时冒出一句「未逢一胜」等于替它承认了那里有敌人。**两格共用一道闸 = 它们不会说反话。**
##
## **屏一次算术都不做**：人次总和与跨遭遇去重都在 `SkeletonMain._tile_tally`，
## 分档判据在 `SkeletonGameState`（同 `_bandit_text` 只查表不定阈值的既定分工）。
func _tally_text(tile: WorldTileState) -> String:
	if SkeletonGameState.bandit_disclosure(tile.visibility) == SkeletonGameState.BANDIT_HIDDEN:
		return ""
	if not _tally.has(tile.id):
		return ""
	if SkeletonGameState.battles_fought(_state) <= 0:
		return String(SkeletonBattleLog.UI["tally_untested"])
	var knockdowns: int = int(_tally[tile.id])
	if knockdowns <= 0:
		return String(SkeletonBattleLog.UI["tally_no_win"])
	return String(SkeletonBattleLog.UI["tally_wins"]) % [knockdowns]


## **W3 内力供给：这一格打起来，两边每回合各回多少内力。**
##
## ## 为什么它是这一屏上第一句「打起来会是什么样」的话
##
## 在本棒之前，邻接按钮上关于「那一格的仗」只有两种话：**会不会打起来**（匪患 %）与
## **你打赢过谁**（战绩）。**一场仗内部长什么样，屏上一个字都没有。**
## 而内容里已经有一格不一样了：`encounter.qinghe.escort_ironclad` 两侧 `qi_regen` 全 0
## （全仓 46 份模板独此一份），U-3 实测它把控制流在那一格的优势从 +67.92 压到 +25.26，
## 对速杀 build 却几乎没动（80.47 → 80.24）。**这是屏上说得出、玩家用得上、而此前完全不可见的差别。**
##
## ## 三条自律，每一条都对应一个具体的坏写法
##
##   · **不写「难度」。** 那一格对两套 build 的方向不同，任何一个把它压成标量的词
##     （「难」「不利」「推荐带…」）都会对其中一半玩家说反话；而「不显示难度或推荐 build」
##     正是第八轮外部评审对邻接按钮的原话。**印数，不印判断。**
##   · **两侧分开印。** 你这一侧回不回 = 「我的招还打不打得出来」，他那一侧回不回 =
##     「我还挨不挨得着打」。U-3 的 2×2 把这两半量成了两个独立效应，合成一句就是把两个自变量绑成一个。
##   · **屏一次算术都不做。** 上下界在 `SkeletonMain._tile_qi_supply`（同 `_tile_tally` 的求和去重、
##     `_bandit_text` 的分档判据）。本函数只做「查表 → 选一个模板 → 拼中文」。
##
## ## 那道可见度闸：与匪患/战绩**同一道**
##
## 这一格说的是**目的地的内容**（「那一场仗里两边的内力怎么走」），而 `unknown` 那一档连
## 「匪患不明」都还在说「我不知道」—— 这时冒出一句「每回合内力 你+6 敌+1」等于替它承认了
## 那里有敌人、而且有几场仗。**三格共用一道闸 = 它们不会说反话。**（脚程不挂闸，理由见 `_travel_text`：
## 那说的是**这一步的价钱**，不是目的地的秘密。）
func _qi_text(tile: WorldTileState) -> String:
	if SkeletonGameState.bandit_disclosure(tile.visibility) == SkeletonGameState.BANDIT_HIDDEN:
		return ""
	if not _qi_supply.has(tile.id):
		return ""
	var row: Dictionary = _qi_supply[tile.id]
	return String(SkeletonBattleLog.UI["qi_flow"]) % [
		_qi_side_text(row.get("player", [])), _qi_side_text(row.get("enemy", []))]


## 一侧的 `[min, max]` → `+6` / `+0~6`。**上下界相同时不印区间**：`+6~6` 是一句让人以为
## 「这一格有几场不一样」的假话（今天六格里有四格两侧各自恒定）。
func _qi_side_text(span: Variant) -> String:
	var s: Array = span as Array if span is Array else []
	if s.size() < 2:
		return ""
	var lo: int = int(s[0])
	var hi: int = int(s[1])
	if lo == hi:
		return String(SkeletonBattleLog.UI["qi_flow_one"]) % [lo]
	return String(SkeletonBattleLog.UI["qi_flow_span"]) % [lo, hi]


func _on_neighbor_pressed(tile_id: String) -> void:
	# Recheck the supplied direct offer and its rendered action before changing
	# selection. A forged remote signal must not arm a route or clear valid intent.
	var offer_v: Variant = _travel_offers.get(tile_id, null)
	var current_id := String(_state.get("player_tile", ""))
	if not offer_v is Dictionary or not SkeletonGameState.is_valid_travel_offer(
			offer_v as Dictionary, current_id, tile_id) \
			or not bool((offer_v as Dictionary).get("allowed", false)) \
			or not _route_descriptions.has(tile_id) or not _route_consequences.has(tile_id):
		return
	var source_control: Button = null
	for button in _map_action_buttons:
		if String(button.get_meta("tile_id", "")) == tile_id and not button.disabled:
			source_control = button
			break
	if source_control == null:
		return
	_clear_boss_confirmation()
	# First activation selects and marks the route; repeating the activation on
	# that same node commits. Focus and hover never arm travel. This preserves the
	# compact 640x360 layout while keeping exploratory clicks from spending days.
	if typeof(offer_v) == TYPE_DICTIONARY and bool((offer_v as Dictionary).get("terminal_on_arrival", false)):
		_pending_route_id = ""
		_world_map_panel.call("clear_pending_route")
		_route_detail.text = String(SkeletonBattleLog.UI["travel_blocked"]) \
			+ " · " + _route_detail_text(tile_id)
		SkeletonPresentationAudio.play(self, "cancel")
		_update_intent_from_focus()
		return
	if _pending_route_id != tile_id:
		_pending_route_id = tile_id
		_world_map_panel.call("set_pending_route", tile_id)
		_route_detail.text = String(SkeletonBattleLog.UI["route_selected"]) % [
			String(SkeletonBattleLog.UI["travel_press_again"]) + " · " + _route_detail_text(tile_id)]
		_update_intent_from_focus()
		return
	SkeletonPresentationAudio.play(self, "confirm")
	move_requested.emit(tile_id)


func _on_scavenge_pressed() -> void:
	if _is_hex_atlas():
		return
	_clear_boss_confirmation()
	SkeletonPresentationAudio.play(self, "confirm")
	scavenge_requested.emit()


func _refresh_encounter_entry() -> void:
	_encounter_entry_button.visible = not _encounter_entry.is_empty()
	if _encounter_entry.is_empty():
		_encounter_entry_button.text = ""
		_encounter_entry_button.tooltip_text = ""
		return
	_encounter_entry_button.text = "进入地点 · " + String(_encounter_entry.get("display_name", ""))
	_encounter_entry_button.tooltip_text = String(_encounter_entry.get("subtitle", ""))
	_encounter_entry_button.disabled = not bool(_encounter_entry.get("enabled", false))


func _on_crime_pressed(crime_id: String) -> void:
	if _is_hex_atlas():
		return
	_clear_boss_confirmation()
	crime_requested.emit(crime_id)


func _on_equip_pressed(item_id: String) -> void:
	_clear_boss_confirmation()
	equip_requested.emit(item_id)


func _on_unequip_pressed(slot: String) -> void:
	_clear_boss_confirmation()
	unequip_requested.emit(slot)


func build_workspace_context_allowed() -> bool:
	return _build_workspace_ready and is_inside_tree() and is_visible_in_tree() \
		and not is_queued_for_deletion() and not _build_workspace_open \
		and not _build_preview_overlay.visible and not _rt_spar_receipt_overlay.visible


func _on_build_workspace_pressed() -> void:
	if build_workspace_context_allowed():
		_clear_boss_confirmation()
		_clear_rival_confirmation()
		build_workspace_requested.emit()


## The workspace host owns one modal; atlas input and focus remain local here.
func set_build_workspace_open(open: bool, modal: Control = null) -> void:
	if open == _build_workspace_open:
		return
	if open:
		_build_workspace_navigation = navigation_snapshot()
		_build_workspace_modal = modal
		_build_workspace_open = true
		_navigation_restore_request += 1
		_suspend_world_focus(modal)
	else:
		_build_workspace_open = false
		_build_workspace_modal = null
		_restore_world_focus()
	_apply_active_tab()
	if not open:
		restore_navigation(_build_workspace_navigation)
		_build_workspace_navigation.clear()


## Same host, same camera. Rebuild parent-projected facts without remounting it.
func refresh_build_context(context: Dictionary) -> void:
	if not is_node_ready() or not is_inside_tree() or is_queued_for_deletion():
		enter(context)
		return
	var navigation := _build_workspace_navigation if _build_workspace_open else navigation_snapshot()
	if _build_workspace_open:
		_restore_world_focus()
	enter(context)
	_refresh()
	_fit_tab_content()
	_apply_active_tab()
	if _build_workspace_open:
		_suspend_world_focus(_build_workspace_modal)
	else:
		restore_navigation(navigation)


func _on_build_view_pressed(index: int, opener: Control) -> void:
	_clear_boss_confirmation()
	if index < 0 or index >= _builds.size():
		push_error("SkeletonWorldScreen: build preview index is out of range")
		return
	_build_preview_opener = opener
	if not _build_preview_overlay.visible:
		_suspend_world_focus()
	_build_preview_overlay.visible = true
	_select_build_preview(index)
	_update_build_preview_focus_loop()
	if index < _build_preview_tab_buttons.size():
		_build_preview_tab_buttons[index].grab_focus()


func _on_build_preview_apply_pressed() -> void:
	if _build_preview_apply.disabled or _build_preview_index < 0 \
			or _build_preview_index >= _builds.size():
		return
	var entry: Dictionary = _builds[_build_preview_index]
	build_requested.emit(String(entry.get("id", "")))


func _close_build_preview() -> void:
	if not _build_preview_overlay.visible:
		return
	_build_preview_overlay.visible = false
	var opener: Control = _build_preview_opener
	_build_preview_opener = null
	_restore_world_focus()
	_set_active_tab(TAB_BUILD)
	if is_instance_valid(opener) and _is_focus_candidate(opener):
		opener.grab_focus()
	else:
		_grab_initial_focus()


func _unhandled_key_input(event: InputEvent) -> void:
	if _build_workspace_open:
		return
	if not event.is_action_pressed("ui_cancel"):
		return
	# `_on_back_pressed()` synchronously emits the existing navigation intent.
	# Its consumer may replace the scene before this method resumes, so the
	# viewport must be marked while this screen is still attached.
	get_viewport().set_input_as_handled()
	if _rt_spar_receipt_overlay.visible:
		_close_rt_sparring_receipt()
	elif _build_preview_overlay.visible:
		_close_build_preview()
	else:
		_on_back_pressed()


func _on_learn_pressed(item_id: String) -> void:
	_clear_boss_confirmation()
	learn_requested.emit(item_id)


func _on_consume_pressed(item_id: String) -> void:
	_clear_boss_confirmation()
	consume_requested.emit(item_id)


## Pure navigation from the defeat surface into existing equipment/build
## controls. It deliberately emits no gameplay signal; the player still has to
## activate the actual equip or build action after inspecting it.
func _on_recovery_prepare_pressed() -> void:
	_set_active_tab(TAB_INVENTORY)
	var candidates: Array[Control] = []
	_append_focus_children(candidates, _equip_box)
	for candidate in candidates:
		if not _is_focus_candidate(candidate):
			continue
		candidate.grab_focus()
		_settle_initial_focus_scroll(candidate)
		return
	_set_active_tab(TAB_BUILD)
	_append_focus_children(candidates, _build_box)
	for candidate in candidates:
		if _is_focus_candidate(candidate):
			candidate.grab_focus()
			_settle_initial_focus_scroll(candidate)
			return


func _on_market_pressed(side: String, item_id: String) -> void:
	_clear_boss_confirmation()
	market_requested.emit(side, item_id)


func _on_boss_fight_pressed() -> void:
	if _is_hex_atlas():
		return
	_clear_rival_confirmation()
	if not _boss_confirmation_armed:
		# A challenge confirmation and a route confirmation must never both look
		# armed. They are competing player intents, not independent toggles.
		_pending_route_id = ""
		_world_map_panel.call("clear_pending_route")
		_boss_confirmation_armed = true
		_boss_fight.text = String(SkeletonBattleLog.UI["boss_action_confirm"]) % [
			String(_boss.get("display_name", ""))]
		_update_intent_from_focus()
		SkeletonPresentationAudio.play(self, "confirm")
		return
	_clear_boss_confirmation()
	SkeletonPresentationAudio.play(self, "confirm")
	boss_requested.emit()


func _on_rival_fight_pressed() -> void:
	_clear_rival_confirmation()
	rival_preflight_requested.emit()


func focus_rival_preflight_button() -> void:
	_set_active_tab(TAB_ACTIONS)
	if is_instance_valid(_rival_fight) and _is_focus_candidate(_rival_fight):
		_rival_fight.grab_focus()


func _clear_boss_confirmation() -> void:
	if not _boss_confirmation_armed:
		return
	_boss_confirmation_armed = false
	if is_instance_valid(_boss_fight):
		_boss_fight.text = String(SkeletonBattleLog.UI["boss_action"]) % [
			String(_boss.get("display_name", ""))]


func _clear_rival_confirmation() -> void:
	if not _rival_confirmation_armed:
		return
	_rival_confirmation_armed = false
	if is_instance_valid(_rival_fight):
		_rival_fight.text = String(SkeletonBattleLog.UI["rival_action"]) % [
			String(_rival.get("display_name", SkeletonBattleLog.UI["rival_name"]))]


func _on_rally_pressed() -> void:
	rally_requested.emit()


func _on_back_pressed() -> void:
	navigate_requested.emit(SkeletonScreen.MENU)
