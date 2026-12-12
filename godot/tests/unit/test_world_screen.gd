extends GutTest
## 世界屏**布局门**（G1 新建）。这一屏已经撞过一次真实事故（`2b92b00`：S3 加「武学」「强敌」两区后内容
## 最小高 398px > 640×360 一屏的可用 352px，按钮溢出屏外按不到），G1 又给它加了「参悟」一整区。
##
## **为什么另开一个文件而不是塞进 test_skeleton_main**：那份测的是「路由/信号/结算」，本份测的是
## **几何**——`get_combined_minimum_size()` / `get_global_rect()` / 视口高度。两类断言的失败原因完全不同
## （一个是逻辑坏了，一个是这屏放不下了），混在一起会让「加了一区导致溢出」淹没在 80 条行为断言里。
##
## **headless 也量得到**（skeleton_lab/CLAUDE.md「改 UI 的收尾动作是量一次真实布局」那条纪律的可执行版）：
## `instantiate → enter(context) → add_child → 排版 → 读几何`。不必开窗截图，故能进 CI、能当门用。
## **排版那一步不用等帧**：见 `_force_layout` —— lab CLAUDE.md 记的「等 2 帧」是给一次性脚本用的，
## 在 GUT 里 await 会踩上「push_error 归属不隔离」的坑（单跑绿、全量红），故本文件改用同步排版。
##
## 路线图面板没有 `class_name`（它只被自己的 .tscn 挂着），故要读它的常量/静态函数得先 preload。
const MapPanel := preload("res://labs/skeleton_lab/screens/world_map_panel.gd")
##
## **判据不是「一屏塞得下」**（那早就塞不下了，且内容只会更多），而是**两条「玩家不会被卡住」的性质**：
##   ① `%Back`（唯一的退出口）**恒在视口内**——它被钉在 ScrollContainer **外面**的底栏，滚多远都在；
##   ② 滚动区 `follow_focus == true`——键盘/手柄把焦点移到屏外的按钮时，视图跟着走（否则焦点在看不见的
##      地方，UI 对非鼠标输入等于失效）。
## 两条都是**结构性**的，不随「又加了一区」而失效——这正是这道门想守的东西。

const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")
const MENU_SCENE := preload("res://labs/skeleton_lab/screens/menu_screen.tscn")
## 截图工具（**只被 `test_the_screenshot_tool_shows_the_same_perk_names_the_game_does` 那一条用**）。
## **为什么一条截图工具的门落在这个文件里**：它守的性质是「屏上那串字两边一样」，读的是**屏上的按钮文案**
## —— 与本文件其余每一条同一种量法。`test_shot_runner` 那份守的是「context 键集/装配路径」，
## 而键集这一层看不见「词条名退回裸 ID」（键一个不少，只是值退化了）。
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")
## 一屏的设计尺寸（project.godot 的 `window/size/viewport_*`，ADR-0001 钉死；check_project.py 另有一道门守它）。
const VIEW_W: int = 640
const VIEW_H: int = 360
## A26 adds one real Qinghe shaobing market/consume row to the authoritative catalog.  On the
## neutral fresh-game world projection that is exactly one 18px control plus the existing 4px
## container separation.  Keep the shared baseline named so the three hidden-node guards fail
## together if a future content change moves the neutral projection again.
const NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING: float = 0.0


## 建一屏世界屏并把布局排好。`state` 决定内容多少（行囊里的东西越多，按钮越多）。
##
## **挂在一个 640×360 的 SubViewport 里**，而不是直接挂到测试节点下：世界屏根是锚定满屏的 Control，
## 尺寸由**父视口**决定 —— 挂在测试树上量到的是「GUT 那棵树碰巧多大」，而且直接写 `screen.size` 会被
## 引擎警告「锚点不对称的节点尺寸会在 _ready 后被覆盖」。SubViewport 让被量的那一屏**恒等于设计尺寸**，
## 与跑测试的机器/窗口无关（同 D2 的教训：留档/度量类产出，先把载体本身钉稳）。
## 副作用福利：`get_global_rect()` 的坐标就是相对这 640×360 的，可以直接跟 VIEW_H 比。
##
## **⚠ 不 `await get_tree().process_frame`**（lab CLAUDE.md 记的 headless 量法是「等 2 帧」，那是给
## **一次性脚本**用的；在 GUT 里不能这么写）：GUT 的 push_error 归属在 await 挂起期间**不隔离** ——
## 别的测试（如 `test_world_tile_state` 那些**故意**触发 fail-loud 的反例）在这段时间产生的 push_error
## 会被记到当前挂起的测试头上，于是本文件在**单跑 `-gselect` 时全绿、全量跑时莫名红**。
## 这是本仓库第二次踩 GUT 的时序归属坑（第一次是「orphans 在 queue_free 落地前就数」）。
## 改用**同步强制排版**（`_force_layout`）后本文件一个 await 都不用，既躲开归属坑也快得多。
func _mount(state: Dictionary, market_receipt: Dictionary = {}, transition: String = "") -> SkeletonWorldScreen:
	return _mount_with_status_catalogs(state,
		SkeletonGameState.load_status_names(), SkeletonGameState.load_status_resists(),
		SkeletonGameState.load_loot_tables(), market_receipt, transition)


## `_mount` 的**目录可注入版**（Q-4）。**它存在的唯一理由是那条降级路径要能被测到**：
## `world_context` 的两份词条目录有默认值 `{}`（Main `_ready` 加载失败时就是这个值），
## 而彼时「身上」与「强敌身上」两行的约定是**整行不出现**——不编数、不留半句话。
## 拿它喂一份空目录，是**唯一**能把「屏上那句话到底是查出来的、还是碰巧写对的常量」分开的量法：
## 全仓只有一个 boss，任何只读今天内容的期望值都与一句写死的正确句子逐字相同。
## **Y1 起还多一份掉表目录**（`world_context` 的第五份注入目录，「武学」那一行末尾的秘籍出处要它）。
## 缺省 `{}` 与 `status_resists` 同档：那一截**整格不出现**——这份缺省值本身就是本文件那条降级门的输入。
func _mount_with_status_catalogs(state: Dictionary, status_names: Dictionary,
		status_resists: Dictionary, loot_tables: Dictionary = {},
		market_receipt: Dictionary = {}, transition: String = "") -> SkeletonWorldScreen:
	var vp := SubViewport.new()
	vp.size = Vector2i(VIEW_W, VIEW_H)
	vp.disable_3d = true
	add_child_autofree(vp)   # 屏是它的子节点，随它一起释放（不再单独 autofree）

	var screen: SkeletonWorldScreen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	# **走 Main 的共用下推构造**（D3 纪律：世界屏 context 的唯一构造点），不手拼一份——手拼的那份
	# 迟早与运行时分叉，那正是 D3 修的病。
	screen.enter(SkeletonMain.world_context(state, SkeletonGameState.load_crime_defs(),
		SkeletonGameState.load_item_defs(), status_names, [], false, status_resists, loot_tables,
		BattleAssembler.load_libs(), market_receipt, transition))
	vp.add_child(screen)   # add_child 同步触发 _ready → 各区按钮当场建好
	_force_layout(screen)
	return screen


## 把容器树**同步**排一遍版。Godot 的容器排版走 `queue_sort()` → 延迟到帧尾的
## `NOTIFICATION_SORT_CHILDREN`，所以「加完子节点当帧」量到的 rect 还是旧的（这正是那条「等 2 帧」纪律
## 的由来）。而该通知**可以手动发**：**前序遍历**（父先排、把子节点摆到正确大小，再递归让子容器按新
## 尺寸排自己的孩子）等价于帧尾那次排版的结果 —— 实测与「等 2 帧」量到的几何逐值相同
## （新游戏内容高 488px、满目录 1098px、`%Back` 底边 356，两种量法一致）。
## **1098 这个数是 Z4 复量的**：这一行原写 1054，而 CONTRACT 的 D-21 条目自 G1 起记的就是 1098 ——
## 在 HEAD `789a13c` 的**干净工作树**上实测仍是 1098（Z4 加的是按钮上的字、不是节点，纵向一 px 没长），
## 故 1054 是一处早已陈旧的读数，不是本棒改出来的。
## `get_combined_minimum_size()` 本就是按需同步计算的（缓存失效即重算），不受此影响。
##
## **⚠ 必须跑两遍，而这是 X1 撞出来的（2026-08-01）**：`HFlowContainer`（`%BuildBox`）的最小高
## **依赖它自己的宽度**（要先知道宽才折得出行数），而前序遍历里父容器 `%Box` 排到它时它还没有宽 →
## 那一趟给它的高是 **0**。于是第一遍排完的几何里 `%BuildBox` 是 `y=204..204`，
## **它下面每一个节点都被上提了 42px**。第二遍时它的最小高已经算出来了（`update_minimum_size`
## 在第一遍结束时已经把缓存刷成 42），父容器据此重排 → 与「等 2 帧」量到的几何逐值相同。
##
## **为什么这条值得写这么长**：X1 的坐标门第一次跑就是**绿的**，而它量到的是那个 `204..204` ——
## 一个高度为 0 的容器**永远在折叠线以上**。**那是一道读了退化值还报绿的门**，
## 正是本仓反复栽的那一类。故 X1 的门另有一条前提断言直接钉 `%BuildBox` 的高 > 0：
## 排版没排到位时它先红，而不是让主判据虚假通过。
## （D-21 那条门躲过了这个坑纯属运气：`%NeighborsBox` 是 VBox，最小高与宽无关。）
func _force_layout(node: Node) -> void:
	_sort_pass(node)
	_sort_pass(node)
	if node is SkeletonWorldScreen:
		node.call("_fit_map_context")
		_sort_pass(node)
		_sort_pass(node)


func _sort_pass(node: Node) -> void:
	if node is Container:
		node.notification(Container.NOTIFICATION_SORT_CHILDREN)
	for c in node.get_children():
		_sort_pass(c)


## **压力场景：行囊里装下整个物品目录**（L7 的 seed 内容 = 30 件：23 件可装备 + 4 本秘籍 + 3 件消耗品，
## 其中 2 件有恢复效果）。这是「玩家玩到把东西都捡齐了」的真实上限——行装区长出 23 个「配上」
## **+ D-4b 起 2 个「服用」**、参悟区长出 4 个「参悟」。
## **不写死 30/23/4/2**：件数由目录自己算出来（同 test_skeleton_main 的 `_expected_drop_count` 手法），
## L7 之后再加内容也不会假红，只会让这道门压得更狠。
## **玩家是残血的**：满血时「服用」按钮仍在但 disabled（按钮数不变），设成残血只是让这份压力场景与
## 玩家真会遇到的那一屏一致（他会去嗑药，正是因为他残血）。
func _state_owning_the_whole_catalog() -> Dictionary:
	var state := SkeletonGameState.new_game()
	((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 1
	var owned: Dictionary = (state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"]
	for id in SkeletonGameState.load_item_defs():
		owned[String(id)] = 1
	return state


## 目录里可装备的件数 / 秘籍本数 / 有恢复效果的消耗品件数（各自决定行装区、参悟区会长出多少个按钮）。
## **行装区的按钮 = 可装备（「配上」）+ 有效果的消耗品（「服用」，D-4b）**——后者与「配上/卸下」同住
## 一区，是刻意的：世界屏内容早已高于可视区，新开一区要多一个标题 Label 且触 `%Box` 的结构 drift 门，
## 而「随身带的药」本就属于行装。**无效果的消耗品（毒药粉）不出按钮**（按了什么也不会发生 = 假按钮）。
func _catalog_counts() -> Dictionary:
	var defs := SkeletonGameState.load_item_defs()
	var out := {"equippable": 0, "manual": 0, "consumable": 0, "total": defs.size()}
	for id in defs:
		var d: LtItemDef = defs[id]
		if LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			out["equippable"] = int(out["equippable"]) + 1
		elif d.item_type == LtItemDef.MANUAL_TYPE:
			out["manual"] = int(out["manual"]) + 1
		elif d.item_type == LtItemDef.CONSUMABLE_TYPE and not d.consume_effects.is_empty():
			out["consumable"] = int(out["consumable"]) + 1
	return out


func _box(screen: SkeletonWorldScreen) -> VBoxContainer:
	return screen.get_node("%Box") as VBoxContainer


func _scroll(screen: SkeletonWorldScreen) -> ScrollContainer:
	return screen.get_node("%Scroll") as ScrollContainer


## 一屏**内容区**的真实可用宽（**实测这一屏自己的 `%Box`**），单位 px。
##
## 🔴 **它不是 `VIEW_W − 12`，而本文件此前十四处横向断言用的都是那个数**（AK1，2026-08-02 实测）：
## `%Scroll` 拿到 628px（640 − 左右 margin 各 6），而它里面的 `%Box` 只有 **620px** ——
## 世界屏内容**恒**高于一屏（新游戏 488px · 满目录 1204px，而可视只有 328px）⇒ **竖滚动条恒在**，
## 它吃掉 8px。**旧口径因此比真可用宽宽 8px。**
##
## **那 8px 不是四舍五入误差，是一条静默的假绿带 —— 而它正开在「失去词条」那一截上。**
## AK1 量了「撑破之后到底发生什么」（往真 `%EquipBox` 里塞按构造过宽的按钮，逐档读几何）：
##   · 按钮**不换行也不自截**（实测 `clip_text=false` · `text_overrun_behavior=0` 不裁剪 ·
##     `autowrap_mode=0`），它把 `%Box`/`%Scroll`/整条 `Margin` **一起顶宽**
##     （文字 +12px → `%Scroll` 从 628 涨到 682），**超出 640 的那一截由视口切掉**；
##   · 按钮左沿钉在 x=6、而按钮宽度已被文字撑出 ⇒ 文字在按钮内居中也只剩 4px 边距
##     ⇒ **被切掉的恒是尾部**。而行装按钮的尾部**恰好是「失去词条 X」**（顺序固定：先属性、再词条）。
##   · ⚠ **更早一步被牺牲的是竖滚动条本身**：溢出吃掉右 margin 那 6px 之后它整条移出视口
##     （文字 +12px 时它落在 x=[680,688]）—— 「下面还有东西」这个唯一提示先没，字才轮到被切。
##
## **为什么本棒只改行装那一道门**：AK1 的题目是「玩家看不看得见他即将丢掉的那条词条」，
## 而守那句话的就是 `test_longest_equip_button_is_measured`（本棒改掉它那三处）。其余**十一处**同样宽 8px 的断言
## （以及它们今天各自的真余量）逐条记在 skeleton_lab/STATUS.md 的「下次建议」里 —— **点名，不顺手改。**
func _content_width(screen: SkeletonWorldScreen) -> float:
	return _box(screen).get_global_rect().size.x


## 一屏内容区的可用宽 **+ 它的三条前提**。AK1 把这三条写在 `test_longest_equip_button_is_measured`
## 里；**AM1 提成公共函数**，因为本文件此后有 **十二个** 调用点（AK1 那一处 + AM1 改的十一处），
## 而「每个调用点各抄一份前提」正是本仓反复栽的那一类（抄件会各自腐烂）。
## `where` 只进红字，用来指出红的是哪一屏。
##
## ⚠ **三条前提缺一不可，而第一条是变异钉当场逼出来的**（AK1 的 M3，原文抄在这里）：
## 只写「usable > 0」（X1 那条「高度为 0 的容器」的横向照搬）+「usable 与滚动区之差 = 竖滚动条宽」时，
## **一个没排过版的屏照样全绿** —— 实测那时 `%Scroll` = 64px、`%Box` = 56px，`> 0` 成立、
## 「差 8px」**也**成立，因为那两个数是同一次未完成排版的两个切面
## （Q2 那条「比对断言两侧都是复制品，于是它们一起落后而等式照样成立」）。
## **故必须有一个绝对锚：滚动区 == 640 − 12。**
##
## **「十二处量的是同一个容器」这句话是量出来的，不是从 `.tscn` 推的**（AM1 一次性探针，跑完删）：
## 三种 fixture（满目录 / 破庙 / 穿着带抗性的装备）× 八个被量节点
## （`%DayLabel` `%HereEchoLabel` `%ExposureLabel` `%BossExposureLabel` `%LootLabel` `%BuildLabel`
## `%NeighborsBox` `%EquipBox`，以及后两者的第一个孩子）—— **凡 `visible` 的，rect 宽逐个 == `%Box` 宽 == 620，
## 差 0**（隐藏的那几个 rect=1，不参与布局）。⇒ 嵌套那两层 VBox **没有**任何横向缩进
## （`.tscn` 里只覆盖了 `separation`），十二处偏的确实是同一个 8px。
## 同一支探针另一半：**26 种 fixture 的 `%Box` 宽全是 620，竖滚动条 26/26 屏都可见，内容最小高 min=488 > 可视 328。**
##
## 🔴 **AS1 订正（2026-08-02，第九轮评审 §P2 点名 ② 那条红字）：那句「626px 在屏上真的被裁 6px」是错的，
## 已改成「而它其实已经越过分配线 620」。判据不是措辞，是 AM1 的复量**（`reports/am1_*.md` §28/§30）：
## 把一行做到 **624px** 时实测 `%Box`=624 / `%Scroll`=632 ⇒ 滚动区占 [6, 638]，
## **右 margin 从 6px 缩到 2px，一个字都没被裁**。
## > **620 是分配线，不是裁字线。** 越过它先花掉的是右 margin，然后是竖滚动条的位置。
## （字真正开始变少约在 638px —— **那一位是从表反推的，未量**。）
## **判据保留、诊断改口**：这三条断言（① 绝对锚 / ② 反空转 / ③ 让掉的正是滚动条宽）**一个字没动、
## 阈值没放宽** —— 改的只是 ② 红字里那半句错误的因果，它此前会把读到红字的人指向「有字被裁掉了」，
## 而真相是「排版开始变形」。**把「排版开始变形」读成「字开始变少」，是两个不同的阈值**（AM1 立的）。
## `skeleton_lab/STATUS.md:856` 早已接受这条订正，**本行是仓库里最后一处还在断言那个因果的活红字**。
##
## 🔴 **而「提成公共函数」本身要付一笔学费**（AF2 的 M5：钉全绿先怀疑门测的是调用点而不是被调用者）：
## 这段注释担保不了「十二个调用点真的都被守住」。**AM1 的变异钉 M2 实测**：摘掉 `_mount` 的
## `_force_layout` 之后**十条门一起以 ① 的红字失败**（不是只红一条），红字里逐屏点名 —— 见 AM1 留档 §六。
func _usable_width(screen: SkeletonWorldScreen, where: String) -> float:
	if int(screen.get("_active_tab")) == 0:
		screen.call("_set_active_tab", 2)
		_force_layout(screen)
	var usable := _content_width(screen)
	var scroll: ScrollContainer = _scroll(screen)
	var scroll_w: float = scroll.get_global_rect().size.x
	assert_almost_eq(scroll_w, 616.0, 0.5,
		"%s：内容抽屉视口应为 616px，得到 %.0f" % [where, scroll_w])
	var vbar_w := scroll.get_v_scroll_bar().get_combined_minimum_size().x \
		if scroll.get_v_scroll_bar().visible else 0.0
	assert_almost_eq(usable, scroll_w - vbar_w, 0.5,
		"%s：内容宽应只让出真实可见的纵向滚动条" % [where])
	return usable


func _map_buttons(screen: SkeletonWorldScreen) -> Array[Button]:
	var out: Array[Button] = []
	var panel := screen.get_node_or_null("%WorldMapPanel") as Control
	if panel == null:
		return out
	var canvas := panel.get_node_or_null("%Canvas") as Control
	if canvas == null:
		return out
	for child in canvas.get_children():
		if child is Button and String(child.get_meta("hex_role", "")) == "route" \
				and not (child as Button).accessibility_name.is_empty():
			out.append(child as Button)
	return out


func _map_button_to(screen: SkeletonWorldScreen, tile_id: String) -> Button:
	for button in _map_buttons(screen):
		if String(button.get_meta("tile_id", "")) == tile_id:
			return button
	return null


func _hex_button_to(screen: SkeletonWorldScreen, tile_id: String) -> Button:
	var canvas := screen.get_node("%WorldMapPanel/%Canvas") as Control
	for child in canvas.get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
			return child as Button
	return null


func _push_mouse_button(control: Control, pressed: bool) -> void:
	var event := InputEventMouseButton.new()
	var center := control.get_global_rect().get_center()
	event.position = center
	event.global_position = center
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
	control.get_viewport().push_input(event, true)


func _push_action(control: Control, action: String, pressed: bool) -> void:
	var event := InputEventAction.new()
	event.action = action
	event.pressed = pressed
	control.get_viewport().push_input(event, true)


func _map_edge_keys(screen: SkeletonWorldScreen) -> Array:
	var panel := screen.get_node("%WorldMapPanel") as Control
	var model_v: Variant = panel.get("_model")
	if not model_v is Dictionary:
		return []
	var out: Array = []
	for edge_v in (model_v as Dictionary).get("edges", []):
		var edge := edge_v as Array
		out.append("%s|%s" % [edge[0], edge[1]])
	out.sort()
	return out


func _route_copy(button: Button) -> String:
	return "" if button == null else button.accessibility_name


func _descendant_controls(root: Node) -> Array[Control]:
	var out: Array[Control] = []
	for child in root.get_children():
		if child is Control:
			out.append(child as Control)
		out.append_array(_descendant_controls(child))
	return out


## **性质 ①（新游戏）**：退出口恒在视口内。`%Back` 被钉在滚动区外的底栏，故无论内容多高都按得到。
func test_back_button_stays_inside_the_viewport_on_a_fresh_game() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var back := screen.get_node("%Back") as Button
	var r := back.get_global_rect()
	assert_true(r.end.y <= float(VIEW_H),
		"「返回」的底边须落在 %d 高的视口内，得到 %.1f（内容一多就被顶出屏外 = 玩家退不出去）" % [VIEW_H, r.end.y])
	assert_true(r.position.y >= 0.0, "「返回」的顶边不该被顶到视口上方，得到 %.1f" % [r.position.y])
	assert_gt(r.size.y, 0.0, "「返回」得真有高度（不是被压成 0 的隐形按钮）")


func test_travel_transition_is_transient_visual_feedback_only() -> void:
	var state := SkeletonGameState.new_game(77)
	var before_hash := StateHash.of(state)
	var before_cursors: Dictionary = (state[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary).duplicate(true)
	var screen := _mount(state, {}, "travel")
	var overlay := screen.get_node("%TransitionOverlay") as ColorRect
	assert_true(overlay.visible, "travel context 应在首帧给出抵达遮罩，而不是瞬间跳屏")
	var transition_text := (screen.get_node("%TransitionText") as Label).text
	assert_true(transition_text.begins_with("已抵达 "),
		"抵达反馈应是短而可读的顶部回执，得到 '%s'" % [transition_text])
	assert_lt(overlay.get_global_rect().size.y, 40.0,
		"抵达回执不得再用全屏遮罩盖住玩家下一步")
	assert_eq(StateHash.of(state), before_hash, "表现 tween 不得改 canonical state")
	assert_eq(state[SkeletonGameState.RNG_CURSORS_KEY], before_cursors, "表现 tween 不得实例化 RNG")


func test_full_screen_vignette_uses_the_same_current_tile_art_as_the_map() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	await wait_process_frames(2)
	var scene_backdrop := screen.get_node("%SceneBackdrop") as TextureRect
	var map_backdrop := screen.get_node("%WorldMapPanel/%Backdrop") as TextureRect
	assert_true(scene_backdrop.visible)
	assert_true(map_backdrop.visible)
	assert_eq(scene_backdrop.texture.resource_path, map_backdrop.texture.resource_path)
	assert_true(scene_backdrop.texture.resource_path.ends_with("qinghe_town.png"))


## **性质 ①（压力场景：行囊里装下整个物品目录 = 30 件）**——L7 的 seed 内容共 30 件（23 可装备 +
## 4 秘籍 + 3 消耗品），这是「玩家把东西都捡齐了」的真实上限：行装区 23 个「配上」+ 参悟区 4 个「参悟」。
## 内容高度必然远超一屏，而退出口必须仍在视口内。
## **这条是 `2b92b00` 那次事故的回归门**：当时 `%Back` 在滚动区**里面**，内容一长就滚出屏外。
## **变异实测**：把 `%Back` 挪回 `Scroll/Box` 里 → 它的底边跑到 y=1062（视口高 360，内容高 1078）→ 本条转红。
func test_back_button_survives_a_bag_holding_the_whole_catalog() -> void:
	var counts := _catalog_counts()
	assert_gt(int(counts["total"]), 25, "前提：物品目录有 25 件以上（实测 L7 seed 内容 30 件），得到 %d" % [counts["total"]])

	var screen := _mount(_state_owning_the_whole_catalog())
	screen.call("_set_active_tab", 2)
	_force_layout(screen)

	var content_h: float = _box(screen).get_combined_minimum_size().y
	assert_gt(content_h, float(VIEW_H),
		"前提：这个压力场景的内容确实超过一屏（否则这道门没在测东西），得到 %.1f" % [content_h])
	var r := (screen.get_node("%Back") as Button).get_global_rect()
	assert_true(r.end.y <= float(VIEW_H),
		"行囊 %d 件时「返回」仍须在 %d 高的视口内，得到 %.1f（内容高 %.1f）" % [counts["total"], VIEW_H, r.end.y, content_h])
	# **V2 起再加「按槽分组」的组标题**：`%EquipBox` 里除了按钮还有 5 行 Label（每个有候选的槽一行），
	# 故这里数的是 **Button**，不是子节点总数 —— 子节点总数会把组标题算进来，那条断言就不再说明
	# 「每件东西都长出了一颗按钮」这件事。
	var equip_buttons := 0
	var market_buttons := 0
	var widest_market: float = 0.0
	for c in (screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if c is Button:
			if c.has_meta("market_side"):
				market_buttons += 1
				widest_market = maxf(widest_market, (c as Button).get_combined_minimum_size().x)
			else:
				equip_buttons += 1
	assert_eq(equip_buttons,
		int(counts["equippable"]) + int(counts["consumable"]),
		"前提：%d 件可装备的各长出了一个「配上」、%d 件恢复品各长出了一个「服用」（不然压力场景是假的）" % [
			counts["equippable"], counts["consumable"]])
	assert_gt(market_buttons, 0, "同一压力屏还必须真实承载 M4 的动态买卖按钮")
	assert_lt(widest_market, _usable_width(screen, "满目录交易区"),
		"最长交易按钮不得撑破 620px；价格必须放在独立短行而非追加到装备预览")
	assert_eq((screen.get_node("%LearnBox") as VBoxContainer).get_child_count(), int(counts["manual"]),
		"前提：%d 本秘籍各长出了一个「参悟」按钮" % [counts["manual"]])


## **性质 ②**：滚动区跟随焦点。没有它，键盘/手柄把焦点移到屏外的按钮时视图不动 —— 焦点在看不见的地方，
## 对非鼠标输入等于按不到。**变异钉**：把 `.tscn` 里的 `follow_focus` 去掉 → 本条转红。
func test_scroll_container_follows_focus() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	assert_true(_scroll(screen).follow_focus,
		"内容高于一屏的滚动区必须 follow_focus，否则键盘/手柄焦点会跑到看不见的地方")
	assert_eq(_scroll(screen).horizontal_scroll_mode, ScrollContainer.SCROLL_MODE_DISABLED,
		"横向不滚（640 宽是设计宽度，出现横向滚动条说明有东西撑破了宽度）")


func test_market_closed_and_terminal_statuses_render_without_trade_buttons() -> void:
	var closed_state := SkeletonGameState.new_game()
	closed_state["player_tile"] = "tile.qinghe.stone_buddha_cliff"
	var closed := _mount(closed_state)
	var closed_copy: PackedStringArray = []
	var closed_market_buttons: int = 0
	for child in (closed.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Label:
			closed_copy.append((child as Label).text)
		elif child is Button and child.has_meta("market_side"):
			closed_market_buttons += 1
	assert_true(closed_copy.has(String(SkeletonBattleLog.UI["market_no_access"])))
	assert_eq(closed_market_buttons, 0, "market_access=0 must render no executable trade intent")

	var terminal_state := SkeletonGameState.new_game()
	terminal_state[SkeletonGameState.SATIETY_KEY] = 0
	var terminal := _mount(terminal_state)
	var terminal_copy: PackedStringArray = []
	var terminal_market_buttons: int = 0
	for child in (terminal.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Label:
			terminal_copy.append((child as Label).text)
		elif child is Button and child.has_meta("market_side"):
			terminal_market_buttons += 1
	assert_true(terminal_copy.has(String(SkeletonBattleLog.UI["market_terminal"]) % [0]))
	assert_eq(terminal_market_buttons, 0, "terminal total gate must not leak a market button")


func test_illicit_liquidation_is_blackwind_only_discloses_consequences_and_emits_no_price() -> void:
	var item_id := "item.consumable.duyao_fen"
	var state := SkeletonGameState.new_game()
	state["player_tile"] = "tile.qinghe.blackwind_foothill"
	((state["inventory"] as Dictionary)["owned"] as Dictionary)[item_id] = 1
	assert_true(SkeletonGameState.is_valid(state))
	var before_hash: String = StateHash.of(state)
	var screen := _mount(state)
	var liquidate_buttons: Array[Button] = []
	for child in (screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_LIQUIDATE:
			liquidate_buttons.append(child as Button)
	assert_eq(liquidate_buttons.size(), 1)
	var button: Button = liquidate_buttons[0]
	assert_false(button.disabled)
	assert_eq(String(button.get_meta("item_id", "")), item_id)
	assert_string_contains(button.text, "隐蔽出手 毒药粉")
	assert_string_contains(button.text, "得 1")
	assert_string_contains(button.text, "罪值+20")
	assert_string_contains(button.text, "热度+500")
	assert_false(button.text.contains("夜当") or button.text.contains("赃物"),
		"neutral player copy must not invent lore or provenance")
	assert_lt(button.get_combined_minimum_size().x, _usable_width(screen, "M6a enabled row"))
	watch_signals(screen)
	button.pressed.emit()
	assert_signal_emitted_with_parameters(screen, "market_requested",
		[SkeletonMarket.SIDE_LIQUIDATE, item_id])
	assert_eq(StateHash.of(state), before_hash, "screen emits side+item intent and never settles")

	var town := state.duplicate(true)
	town["player_tile"] = "tile.qinghe.town"
	var town_screen := _mount(town)
	for child in (town_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button:
			assert_ne(String(child.get_meta("market_side", "")),
				SkeletonMarket.SIDE_LIQUIDATE,
				"A=9000 without black_market must not become an illicit venue")


func test_illicit_liquidation_hp_terminal_clamp_and_full_catalog_layout_gates() -> void:
	var item_id := "item.consumable.duyao_fen"
	var spent := _floored(SkeletonGameState.new_game())
	spent["player_tile"] = "tile.qinghe.blackwind_foothill"
	((spent["inventory"] as Dictionary)["owned"] as Dictionary)[item_id] = 1
	var spent_screen := _mount(spent)
	var spent_button: Button = null
	for child in (spent_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_LIQUIDATE:
			spent_button = child as Button
	assert_not_null(spent_button)
	assert_true(spent_button.disabled)
	assert_string_contains(spent_button.text, "力竭，无法出手")
	assert_string_contains(spent_button.text, "得 1")
	assert_string_contains(spent_button.text, "罪值+20")
	assert_string_contains(spent_button.text, "热度+500")
	assert_false(spent_button.text.contains("得 0") or spent_button.text.contains("罪值+0") \
		or spent_button.text.contains("热度+0"),
		"disabled action must disclose the real preview rather than placeholder zeroes")

	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var needle: LtItemDef = defs["item.hidden_weapon.dumang_zhen"]
	var equipped := state_for_illicit_layout(needle.id)
	equipped = Reducer.apply(equipped, LtLootLedger.equip(equipped, needle, needle.equip_slot))
	var equipped_screen := _mount(equipped)
	var equipped_button: Button = null
	for child in (equipped_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_LIQUIDATE:
			equipped_button = child as Button
	assert_not_null(equipped_button)
	assert_true(equipped_button.disabled)
	assert_string_contains(equipped_button.text, "身上占用，无余件")
	assert_string_contains(equipped_button.text, "得 6")
	assert_string_contains(equipped_button.text, "罪值+20")
	assert_string_contains(equipped_button.text, "热度+500")

	var terminal := spent.duplicate(true)
	terminal[SkeletonGameState.SATIETY_KEY] = 0
	var terminal_screen := _mount(terminal)
	for child in (terminal_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button:
			assert_ne(String(child.get_meta("market_side", "")),
				SkeletonMarket.SIDE_LIQUIDATE, "terminal must project no illicit action")

	var clamped := state_for_illicit_layout(item_id)
	((((clamped["world"] as Dictionary)["tiles"] as Dictionary)
		["tile.qinghe.blackwind_foothill"] as Dictionary)["law_heat"]) = 9900
	var clamped_screen := _mount(clamped)
	var clamped_button: Button = null
	for child in (clamped_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_LIQUIDATE:
			clamped_button = child as Button
	assert_not_null(clamped_button)
	assert_string_contains(clamped_button.text, "热度+100",
		"UI must render the actual clamped CrimeLedger delta")

	var full := _state_owning_the_whole_catalog()
	full["player_tile"] = "tile.qinghe.blackwind_foothill"
	var full_screen := _mount(full)
	var liquidation_count: int = 0
	var widest: float = 0.0
	for child in (full_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_LIQUIDATE:
			liquidation_count += 1
			widest = maxf(widest, (child as Button).get_combined_minimum_size().x)
	assert_eq(liquidation_count, 3, "all three existing illegal items get one deterministic row")
	assert_lt(widest, _usable_width(full_screen, "M6a full catalog"))
	assert_true((full_screen.get_node("%Back") as Button).get_global_rect().end.y <= VIEW_H)
	assert_true(_scroll(full_screen).follow_focus)
	var last_liquidation: Button = null
	for child in (full_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_LIQUIDATE:
			last_liquidation = child as Button
	assert_not_null(last_liquidation)
	last_liquidation.grab_focus()
	_force_layout(full_screen)
	var scroll_rect: Rect2 = _scroll(full_screen).get_global_rect()
	var focused_rect: Rect2 = last_liquidation.get_global_rect()
	assert_true(focused_rect.position.y < scroll_rect.end.y \
		and focused_rect.end.y > scroll_rect.position.y,
		"follow_focus must bring the lowest illicit row into the visible scroll viewport")

	var receipt := {
		"side": SkeletonMarket.SIDE_LIQUIDATE,
		"display_name": "腐骨掌谱",
		"coin_before": 9223372036854775800,
		"coin_after": 9223372036854775806,
		"wanted_points_after": 9999,
		"law_heat_after": 10000,
	}
	var receipt_screen := _mount(state_for_illicit_layout(item_id), receipt)
	var receipt_label: Label = null
	for child in (receipt_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Label and (child as Label).text.begins_with("隐蔽出手 腐骨掌谱"):
			receipt_label = child as Label
	assert_not_null(receipt_label)
	assert_string_contains(receipt_label.text, "罪值 9999")
	assert_false(receipt_label.text.contains("通缉 9999"),
		"wanted_points must never be mislabeled as the wanted tier")
	assert_lt(receipt_label.get_combined_minimum_size().x,
		_usable_width(receipt_screen, "M6a post-commit receipt"))
	assert_true((receipt_screen.get_node("%Back") as Button).get_global_rect().end.y <= VIEW_H)
	assert_eq(String(SkeletonBattleLog.MARKET_REASON_TEXT[SkeletonMarket.REASON_CRIME_UNAVAILABLE]),
		"状态不可用", "player copy must not expose contract implementation terminology")


func state_for_illicit_layout(item_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game()
	state["player_tile"] = "tile.qinghe.blackwind_foothill"
	((state["inventory"] as Dictionary)["owned"] as Dictionary)[item_id] = 1
	return state


## 区域图成为世界屏主决策面后，正常状态首焦点落在可行路线；恢复动作仍优先。
func test_world_initial_focus_prefers_the_named_above_fold_action_over_back() -> void:
	var fresh := _mount(SkeletonGameState.new_game())
	var route := fresh.get_node("%WorldMapPanel/%RegionEntry") as Button
	assert_true(route.has_focus(), "fresh macro view focuses the explicit Qinghe region action")
	assert_false((fresh.get_node("%Back") as Button).has_focus(), "有可执行动作时不得默认落到底栏 Back")
	var scroll_rect := (fresh.get_node("%MapViewport") as Control).get_global_rect()
	var action_rect := route.get_global_rect()
	assert_true(scroll_rect.encloses(action_rect),
		"initial travel focus must be wholly inside the dedicated map viewport")

	var down := _mount(_knocked_down(SkeletonGameState.new_game()))
	var rally := down.get_node("%Rally") as Button
	assert_true(rally.visible and not rally.disabled, "前提：这一档真的可以勉强起身")
	assert_true(rally.has_focus(), "Rally 可按时必须是命名优先级的第一项")
	assert_false(_first_neighbor_button(down).has_focus(),
		"路线不得越过可逆的起身出口抢焦点")


## DEMO-V1-RECOVERY-1：普通败局返回 HP0 时，真实服药按钮必须在折叠线以上、先于永久旧伤的 Rally。
## 这里不造新恢复规则：按钮文案与 intent 仍是既有 consumables DTO / consume_requested。
func test_spent_with_medicine_focuses_reversible_recovery_before_rally() -> void:
	var pill := _a_pill()
	assert_not_null(pill, "前提：目录里有回血消耗品")
	if pill == null:
		return
	var state := _knocked_down(_state_with_pills(0, 2))
	var before := StateHash.of(state)
	var screen := _mount(state)
	var panel := screen.get_node_or_null("%RecoveryPanel") as PanelContainer
	var actions := screen.get_node_or_null("%RecoveryActions") as VBoxContainer
	var rally := screen.get_node("%Rally") as Button
	assert_not_null(panel)
	assert_not_null(actions)
	if panel == null or actions == null:
		return
	assert_true(panel.visible, "HP0 且有可用回血药时，首屏必须出现随身恢复托盘")
	var medicines: Array[Button] = []
	for child in actions.get_children():
		if child is Button and String((child as Button).get_meta("recovery_kind", "")) == "medicine":
			medicines.append(child as Button)
	assert_eq(medicines.size(), 1, "同一种真实药品只应有一颗首屏恢复按钮")
	if medicines.is_empty():
		return
	assert_true(medicines[0].has_focus(), "随身服药必须先于永久折损 Rally 获得首焦点")
	assert_eq(medicines[0].text,
		String(SkeletonBattleLog.UI["consume_action"]) % [pill.display_name, 2,
			int(pill.consume_effects["hp"])],
		"首屏按钮必须复用既有真实药效与存量文案")
	assert_true(rally.visible and not rally.disabled, "Rally 仍保留为玩家主动选择")
	assert_lt(panel.get_index(), rally.get_index(), "随身恢复必须在视觉读序上先于永久 Rally")
	var viewport := _scroll(screen).get_global_rect()
	assert_true(medicines[0].get_global_rect().position.y >= viewport.position.y \
		and medicines[0].get_global_rect().end.y <= viewport.end.y,
		"首焦的服药按钮必须真的落在 640x360 可见滚动视口内")
	assert_true(rally.get_global_rect().position.y >= viewport.position.y \
		and rally.get_global_rect().end.y <= viewport.end.y,
		"药品与永久折损的完整价签必须同屏，玩家才能知情比较")
	assert_lt(medicines[0].get_global_rect().position.y, rally.get_global_rect().position.y,
		"可逆恢复在视觉读序上必须先于永久折损")
	assert_eq(StateHash.of(state), before, "展示与首焦不得写 canonical state")


func test_spent_recovery_emits_the_existing_consume_intent_once_without_duplicate_button() -> void:
	var pill := _a_pill()
	assert_not_null(pill)
	if pill == null:
		return
	var state := _knocked_down(_state_with_pills(0, 1))
	var screen := _mount(state)
	watch_signals(screen)
	var recovery_button: Button = null
	for child in (screen.get_node("%RecoveryActions") as VBoxContainer).get_children():
		if child is Button and String((child as Button).get_meta("item_id", "")) == pill.id:
			recovery_button = child as Button
	assert_not_null(recovery_button)
	if recovery_button == null:
		return
	recovery_button.pressed.emit()
	assert_signal_emitted_with_parameters(screen, "consume_requested", [pill.id])
	assert_signal_emit_count(screen, "consume_requested", 1)
	var copies: int = 0
	for parent in [screen.get_node("%RecoveryActions"), screen.get_node("%EquipBox")]:
		for child in (parent as Container).get_children():
			if child is Button \
					and String((child as Button).get_meta("recovery_kind", "")) == "medicine" \
					and String((child as Button).get_meta("item_id", "")) == pill.id:
				copies += 1
	assert_eq(copies, 1, "提升到首屏的药品按钮不得在长行装区再复制一颗")


func test_spent_without_medicine_hides_recovery_panel_and_keeps_rally_first() -> void:
	var screen := _mount(_knocked_down(SkeletonGameState.new_game()))
	assert_false((screen.get_node("%RecoveryPanel") as PanelContainer).visible,
		"没有真实可用药时不得画一个空的恢复托盘或假按钮")
	assert_true((screen.get_node("%Rally") as Button).has_focus(),
		"无药但还能起身时，Rally 才应成为首个恢复动作")


func test_recovery_prepare_only_navigates_to_existing_equipment_and_mutates_nothing() -> void:
	var pill := _a_pill()
	var equipment_ids := _equippable_ids()
	assert_not_null(pill)
	assert_gt(equipment_ids.size(), 0)
	if pill == null or equipment_ids.is_empty():
		return
	var state := _state_carrying([pill.id, String(equipment_ids[0])])
	state = _knocked_down(state)
	var before := StateHash.of(state)
	var screen := _mount(state)
	watch_signals(screen)
	var prepare := screen.get_node("%RecoveryPrepare") as Button
	prepare.pressed.emit()
	var focus := screen.get_viewport().gui_get_focus_owner() as Control
	assert_not_null(focus)
	if focus != null:
		assert_true((screen.get_node("%EquipBox") as Control).is_ancestor_of(focus),
			"查看整备只应把焦点送到既有行装控件")
	assert_signal_emit_count(screen, "consume_requested", 0)
	assert_signal_emit_count(screen, "equip_requested", 0)
	assert_signal_emit_count(screen, "build_requested", 0)
	assert_eq(StateHash.of(state), before, "纯导航不得自动服药、装备或改练")


func test_recovery_panel_fails_closed_on_malformed_consumable_projection() -> void:
	var screen := _mount(_knocked_down(_state_with_pills(0, 1)))
	screen.set("_consumables", [{"id": "item.fake", "display_name": "伪药", "heal": 999}])
	screen.call("_refresh_recovery")
	assert_false((screen.get_node("%RecoveryPanel") as PanelContainer).visible,
		"缺 exact keys/type 的投影不得画成可信恢复按钮")
	assert_eq((screen.get_node("%RecoveryActions") as VBoxContainer).get_child_count(), 0)


func test_spent_recovery_keeps_main_order_and_does_not_choose_a_best_medicine() -> void:
	var defs := SkeletonGameState.load_item_defs()
	var healing_ids: Array[String] = []
	var ids: Array = defs.keys()
	ids.sort()
	for id_v in ids:
		var item := defs[id_v] as LtItemDef
		if item.item_type == LtItemDef.CONSUMABLE_TYPE \
				and int(item.consume_effects.get("hp", 0)) > 0:
			healing_ids.append(String(id_v))
	assert_gt(healing_ids.size(), 1, "前提：目录中至少有两种回血药")
	if healing_ids.size() < 2:
		return
	var state := _knocked_down(_state_carrying([healing_ids[0], healing_ids[1]]))
	var screen := _mount(state)
	var actual: Array[String] = []
	for child in (screen.get_node("%RecoveryActions") as VBoxContainer).get_children():
		if child is Button and String((child as Button).get_meta("recovery_kind", "")) == "medicine":
			actual.append(String((child as Button).get_meta("item_id", "")))
	assert_eq(actual, Array([healing_ids[0], healing_ids[1]]),
		"首屏恢复必须保持 Main 的 item-id 顺序，不按治疗量或浪费替玩家排序")


func test_spent_medicine_precedes_a_floored_rally_but_never_reopens_a_terminal_run() -> void:
	var floored := _mount(_floored(_state_with_pills(0, 1)))
	var medicine := (floored.get_node("%RecoveryActions") as VBoxContainer).get_child(0) as Button
	var rally := floored.get_node("%Rally") as Button
	assert_true((floored.get_node("%RecoveryPanel") as PanelContainer).visible)
	assert_true(medicine.has_focus(), "气血上限触底时，只要还有药就仍先聚焦真实恢复")
	assert_true(rally.visible and rally.disabled,
		"触底 Rally 仍须同屏并诚实显示不可再折损，不能被恢复面板藏掉")

	var terminal_state := _knocked_down(_state_with_pills(0, 1))
	terminal_state[SkeletonGameState.SATIETY_KEY] = 0
	var terminal := _mount(terminal_state)
	assert_false((terminal.get_node("%RecoveryPanel") as PanelContainer).visible,
		"本局终止后不得把持有药品伪装成可继续 CTA")
	assert_false((terminal.get_node("%Rally") as Button).visible)
	var terminal_consume := _consume_button(terminal)
	assert_not_null(terminal_consume)
	if terminal_consume != null:
		assert_true(terminal_consume.disabled)


func test_recovery_panel_is_zero_layout_cost_while_alive() -> void:
	var screen := _mount(_state_with_pills(10, 1))
	var panel := screen.get_node("%RecoveryPanel") as PanelContainer
	assert_false(panel.visible, "站得住时首屏恢复托盘必须完全隐藏")
	assert_true(_consume_button(screen) != null, "常态服药仍住在既有行装区，不能被新托盘吞掉")


func test_world_mouse_click_and_return_keep_the_visible_scavenge_intent() -> void:
	var screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	watch_signals(screen)
	var initial_focus := screen.get_viewport().gui_get_focus_owner() as Control
	assert_eq(initial_focus, screen.get_node("%Scavenge"),
		"破庙尚可搜时，当前地点整备必须先于高后果的主线决战")
	var intent := screen.get_node("%IntentLabel") as Label
	var scavenge := screen.get_node("%Scavenge") as Button
	assert_true(scavenge.visible and not scavenge.disabled, "前提：破庙当下确有可见搜刮行动")
	assert_string_contains(intent.text, scavenge.text,
		"固定底栏必须逐字复述 Return 当前会执行的整备动作")
	_push_mouse_button(scavenge, true)
	assert_true(scavenge.has_focus(), "mouse-down 必须把焦点交给玩家实际命中的搜刮按钮")
	assert_string_contains(intent.text, scavenge.text,
		"鼠标命中的动作必须同步成为固定底栏中的当前操作")
	assert_signal_emit_count(screen, "scavenge_requested", 0,
		"只有按下、尚未抬起时不得提交搜刮 intent")
	assert_signal_emit_count(screen, "move_requested", 0)
	_push_mouse_button(scavenge, false)
	assert_signal_emit_count(screen, "scavenge_requested", 1)
	assert_signal_emit_count(screen, "move_requested", 0,
		"完整点击搜刮不得误发默认焦点上的出行 intent")
	assert_true(scavenge.has_focus(), "完整点击后焦点必须与刚提交的搜刮 intent 一致")
	_push_action(scavenge, "ui_accept", true)
	_push_action(scavenge, "ui_accept", false)
	assert_signal_emit_count(screen, "scavenge_requested", 2,
		"随后 Return 只能重放当前可见焦点的同一 intent")
	assert_signal_emit_count(screen, "move_requested", 0)


func test_boss_tile_spent_scavenge_restores_challenge_as_initial_focus() -> void:
	var state := _q4_standing_at(SkeletonGameState.BOSS_TILE)
	(state[SkeletonGameState.SCAVENGED_KEY] as Dictionary)[SkeletonGameState.BOSS_TILE] = int(
		state.get("current_day", 0))
	var screen := _mount(state)
	assert_true((screen.get_node("%Scavenge") as Button).disabled,
		"前提：这一格的整备机会当下确实已经用过")
	assert_true((screen.get_node("%BossFight") as Button).has_focus(),
		"当前地点没有可执行整备时，挑战仍应先于离开此地，不能把主线入口藏掉")


func test_boss_preparation_summary_replays_existing_facts_without_mutating_state() -> void:
	var state := _q4_standing_at(SkeletonGameState.BOSS_TILE)
	var before := StateHash.of(state)
	var screen := _mount(state)
	var label := screen.get_node("%BossPreparationLabel") as Label
	var build_id := SkeletonGameState.current_loadout_id(state)
	var build_name := String(SkeletonBattleLog.BUILD_NAME.get(build_id, build_id))
	var expected := String(SkeletonBattleLog.UI["boss_prepare"]) % [
		build_name, 0, LtInventory.EQUIP_SLOTS.size(), 0,
		String(SkeletonBattleLog.UI["boss_prepare_scavenge_ready"])]
	assert_true(label.visible, "准备摘要只在玩家真站到 boss 所在格时出现")
	assert_eq(label.text, expected,
		"摘要只复述当前武学、五槽配装、行囊可配数与既有搜刮闸，不得生成胜算/推荐")
	assert_false(label.text.contains("胜率"))
	assert_false(label.text.contains("推荐"))
	assert_lt(label.get_combined_minimum_size().x,
		_usable_width(screen, "boss preparation summary"))
	assert_lt(label.get_combined_minimum_size().y, 24.0, "准备摘要在 640x360 下必须保持单行")
	assert_eq(StateHash.of(state), before, "准备摘要是 derived presentation，不得写 canonical state")
	assert_eq((screen.get_node("%BossPreparationLabel") as Label).text,
		(_mount(state).get_node("%BossPreparationLabel") as Label).text,
		"同一 StateHash 重放必须逐字相同")


func test_boss_preparation_summary_tracks_spent_scavenge_and_real_equipment() -> void:
	var spent := _q4_standing_at(SkeletonGameState.BOSS_TILE)
	(spent[SkeletonGameState.SCAVENGED_KEY] as Dictionary)[SkeletonGameState.BOSS_TILE] = int(
		spent.get("current_day", 0))
	var spent_text := (_mount(spent).get_node("%BossPreparationLabel") as Label).text
	assert_string_contains(spent_text,
		String(SkeletonBattleLog.UI["boss_prepare_scavenge_done"]))

	var item_id := String(_equippable_ids()[0])
	var equipped := _really_equip(_state_carrying([item_id]), item_id)
	equipped["player_tile"] = SkeletonGameState.BOSS_TILE
	var equipped_text := (_mount(equipped).get_node("%BossPreparationLabel") as Label).text
	assert_string_contains(equipped_text,
		"配装 1/%d" % [LtInventory.EQUIP_SLOTS.size()],
		"摘要的配装数必须跟随真 LtLootLedger→Reducer 后态，不从按钮或物品名猜")


func test_boss_preparation_summary_fails_closed_on_malformed_rows() -> void:
	var screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	var label := screen.get_node("%BossPreparationLabel") as Label
	screen.set("_equipped_rows", [{"slot": "main_hand", "id": ""},
		{"slot": "main_hand", "id": ""}])
	screen.call("_refresh_boss_preparation", true)
	assert_eq(label.text, String(SkeletonBattleLog.UI["boss_prepare_unverified"]),
		"槽位重复/缺行时必须明确不可核定，不能默认成 0/5")
	screen.set("_builds", [{"display_name": "伪造", "current": true},
		{"display_name": "冲突", "current": true}])
	screen.call("_refresh_boss_preparation", true)
	assert_eq(label.text, String(SkeletonBattleLog.UI["boss_prepare_unverified"]),
		"current build 不唯一时不得任挑一个显示")


func test_boss_challenge_requires_two_matching_activations_and_is_pure() -> void:
	var state := _q4_standing_at(SkeletonGameState.BOSS_TILE)
	var before := StateHash.of(state)
	var screen := _mount(state)
	watch_signals(screen)
	var fight := screen.get_node("%BossFight") as Button
	fight.grab_focus()
	_push_action(fight, "ui_accept", true)
	_push_action(fight, "ui_accept", false)
	assert_signal_emit_count(screen, "boss_requested", 0,
		"第一次 Return 只应建立可见确认态，不能开始结算")
	assert_string_contains(fight.text, String(SkeletonBattleLog.UI["boss_action_confirm"]).split("%")[0])
	assert_string_contains((screen.get_node("%IntentLabel") as Label).text,
		String(SkeletonBattleLog.UI["intent_boss_confirm"]).split("%")[0])
	assert_eq(StateHash.of(state), before, "确认态只活在 Screen，不得写 state/save")
	_push_action(fight, "ui_accept", true)
	_push_action(fight, "ui_accept", false)
	assert_signal_emit_count(screen, "boss_requested", 1,
		"同一按钮的第二次 Return 才能恰好提交一次既有 boss intent")
	assert_true(fight.text.begins_with(String(SkeletonBattleLog.UI["boss_action"]).split("%")[0]),
		"提交后 presentation arm 必须复位，第三次激活应重新开始确认")
	assert_eq(StateHash.of(state), before)


func test_boss_mouse_and_keyboard_share_the_same_two_stage_protocol() -> void:
	var screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	watch_signals(screen)
	var fight := screen.get_node("%BossFight") as Button
	_scroll(screen).ensure_control_visible(fight)
	await wait_frames(2)
	_push_mouse_button(fight, true)
	_push_mouse_button(fight, false)
	assert_true(fight.has_focus(), "mouse click must make its own challenge intent visible in the focus footer")
	assert_signal_emit_count(screen, "boss_requested", 0)
	_push_action(fight, "ui_accept", true)
	_push_action(fight, "ui_accept", false)
	assert_signal_emit_count(screen, "boss_requested", 1,
		"mouse→Return must be the same confirmation protocol, not two unrelated counters")


## 视觉：对手提示原本压在首行气血上（两者都靠右上角）。它现在是页脚上方的独立墨牌，
## 不再与 `%DayLabel` 相交；区块标题统一金色 + 下划线，但用零内容边距的 StyleBox，
## 故 D-21 的折叠线坐标一位不动（本文件另有那道坐标门）。
func test_rival_chip_clears_the_vitals_line_and_section_titles_are_ruled() -> void:
	var world := _mount(SkeletonGameState.new_game())
	world.call("_set_active_tab", 3)
	_force_layout(world)
	var chip := world.get_node("%RivalLabel") as Label
	assert_true(chip.is_visible_in_tree(), "rival facts remain available in Actions")
	assert_eq(chip.get_parent().name, "ActionPage")
	assert_false((world.get_node("%LogDialog") as Control).is_visible_in_tree(),
		"rival and inventory copy cannot stack inside the map context")
	assert_eq(chip.autowrap_mode, TextServer.AUTOWRAP_WORD_SMART)
	assert_not_null(chip.get_theme_stylebox("normal") as StyleBoxFlat)
	var box := world.get_node("%Box") as Control
	for title_name in ["NeighborsTitle", "BuildTitle", "EquipTitle", "LearnTitle", "CrimeTitle"]:
		var title := box.find_child(String(title_name), true, false) as Label
		var rule := title.get_theme_stylebox("normal") as StyleBoxFlat
		assert_not_null(rule)
		assert_eq(rule.get_content_margin(SIDE_TOP), 0.0)
		assert_eq(rule.get_content_margin(SIDE_BOTTOM), 0.0)


func test_map_chips_carry_terrain_reliefs_and_never_leak_unknown_terrain() -> void:
	var world := _mount(SkeletonGameState.new_game())
	var panel := world.get_node("%WorldMapPanel") as Control
	var redacted_by_id := {}
	var model := panel.get("_model") as Dictionary
	for node_v in model.get("nodes", []):
		var node := node_v as Dictionary
		redacted_by_id[String(node["tile_id"])] = bool(node["redacted"])
	var buttons := panel.find_children("MapNode*", "Button", true, false)
	assert_gt(buttons.size(), 2)
	for button_v in buttons:
		var button := button_v as Button
		assert_eq(button.size, button.custom_minimum_size, "地貌 icon 不得撑大按钮")
		var tile_id := String(button.get_meta("tile_id", ""))
		if not bool(redacted_by_id.get(tile_id, true)):
			var icon := MapPanel.terrain_art(tile_id, false) as Texture2D
			assert_not_null(icon, "已探明节点应显示自己的 PixelLab relief：%s" % tile_id)
			if icon != null:
				assert_eq(Vector2i(icon.get_width(), icon.get_height()), Vector2i(64, 64))
				var expected := MapPanel.terrain_art(tile_id, false) as Texture2D
				assert_eq((icon as AtlasTexture).region, (expected as AtlasTexture).region)
				assert_null(button.icon, "terrain is rendered in the ground cells, not a floating button")
		else:
			assert_null(button.icon, "新游戏仍未探明的地块不得从 icon 泄露 terrain：%s" % tile_id)
			assert_eq(button.text, "?")


## A218-S3：路线图早就按真实世界坐标摆位，缺的是「这些地方不一样」。现在每颗已探明的节点
## 坐在自己 biome 的色地上；**未探明的一律同一片灰雾**——节点字形早就为此强制成问号，
## 再给它一块有颜色的地就等于把字形扣住的那件事还回去（ADR-0017：呈现不得抬高未见格子的信息量）。
func test_map_terrain_fields_never_raise_what_an_unexplored_tile_reveals() -> void:
	var fog: Color = MapPanel.MAP_FOG_TINT
	var seen := {}
	var art_paths := {}
	for tile_id_v in MapPanel.MAP_TERRAIN_TINT:
		var tile_id := String(tile_id_v)
		var revealed := MapPanel.terrain_tint(tile_id, false)
		assert_ne(revealed, fog, "%s 已探明就不该画成灰雾" % tile_id)
		assert_eq(MapPanel.terrain_tint(tile_id, true), fog,
			"%s 未探明时必须和其他未探明格子一模一样" % tile_id)
		assert_false(seen.has(revealed), "两格地形色撞车了，读不出区别：%s" % tile_id)
		seen[revealed] = true
		var art := MapPanel.terrain_art(tile_id, false) as Texture2D
		assert_not_null(art, "%s 已探明时必须有 PixelLab 地貌 relief" % tile_id)
		if art != null:
			assert_eq(Vector2i(art.get_width(), art.get_height()), Vector2i(64, 64))
			assert_false(art_paths.has((art as AtlasTexture).region), "每格须有自己的地貌，不复用别处图：%s" % tile_id)
			art_paths[(art as AtlasTexture).region] = true
		assert_null(MapPanel.terrain_art(tile_id, true),
			"%s 未探明时不得加载能泄露 biome 的地貌图" % tile_id)
	# 没登记的地块也走灰雾：漏登记只是难看，永远不会变成泄露。
	assert_eq(MapPanel.terrain_tint("tile.qinghe.not_registered", false), fog)
	assert_null(MapPanel.terrain_art("tile.qinghe.not_registered", false))
	# 每一颗有 relief 的地块都该有地形色，否则地图上会出现「有图却没有地」的洞。
	for tile_id_v in MapPanel.MAP_TERRAIN_ART:
		assert_true(MapPanel.MAP_TERRAIN_TINT.has(tile_id_v),
			"%s 有 PixelLab relief 却没有地形色" % tile_id_v)
	# 色地画在面板自己的 _draw 里，不占布局：世界图使用全幅 620x250 视口。
	var world := _mount(SkeletonGameState.new_game())
	var panel := world.get_node("%WorldMapPanel") as Control
	assert_eq(panel.custom_minimum_size, Vector2.ZERO,
		"map dimensions come from the dedicated viewport rather than a scrolling minimum")


func test_world_rival_opens_only_the_read_only_realtime_preflight_request() -> void:
	var world := _mount(SkeletonGameState.new_game())
	watch_signals(world)
	var rival := world.get_node("%RivalFight") as Button
	assert_true(rival.visible, "the current Qinghe tile exposes its read-only B01 inspection")
	assert_false(rival.disabled, "inspection does not require battle readiness")
	var label := world.get_node("%RivalLabel") as Label
	assert_string_contains(label.text, String(SkeletonBattleLog.UI["rival_name"]))
	assert_string_contains(label.text, "曾胜 0 次")
	assert_string_contains(label.text, "映射只读")
	assert_string_contains(rival.text, "查看切磋条件")
	assert_string_contains(rival.tooltip_text, "不会开始战斗")
	assert_string_contains(rival.tooltip_text, "改动存档")
	rival.pressed.emit()
	rival.pressed.emit()
	assert_signal_emit_count(world, "rival_preflight_requested", 2,
		"the world button requests inspection without invoking the legacy Town battle signal")
	assert_signal_emit_count(world, "rival_requested", 0)
	var elsewhere := SkeletonGameState.new_game()
	elsewhere["player_tile"] = "tile.qinghe.bamboo_road"
	var other_screen := _mount(elsewhere)
	assert_false((other_screen.get_node("%RivalFight") as Button).visible)


func test_boss_confirmation_clears_on_focus_change_and_competes_with_route_confirmation() -> void:
	var screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	watch_signals(screen)
	var fight := screen.get_node("%BossFight") as Button
	var scavenge := screen.get_node("%Scavenge") as Button
	var route := _map_buttons(screen)[0] as Button
	route.pressed.emit()
	assert_string_contains(route.text, String(SkeletonBattleLog.UI["travel_press_again"]))
	fight.grab_focus()
	fight.pressed.emit()
	assert_false(route.text.contains(String(SkeletonBattleLog.UI["travel_press_again"])),
		"确认挑战时必须清掉旧路线的可见 arm，屏上只能有一个下一次会提交的 intent")
	assert_signal_emit_count(screen, "boss_requested", 0)
	scavenge.grab_focus()
	assert_true(fight.text.begins_with(String(SkeletonBattleLog.UI["boss_action"]).split("%")[0]),
		"离开挑战焦点必须撤销确认，避免稍后一次误触直接开战")
	fight.grab_focus()
	fight.pressed.emit()
	route.pressed.emit()
	assert_true(fight.text.begins_with(String(SkeletonBattleLog.UI["boss_action"]).split("%")[0]),
		"选择路线同样必须撤销挑战确认")
	assert_signal_emit_count(screen, "boss_requested", 0)


func test_world_initial_focus_falls_back_to_back_only_when_no_action_is_available() -> void:
	var state := SkeletonGameState.new_game()
	var before := StateHash.of(state)
	var screen := _mount(state)
	watch_signals(screen)
	for node_name in ["%Rally", "%Scavenge", "%RivalFight", "%BossFight"]:
		(screen.get_node(node_name) as Button).disabled = true
	for button in _map_buttons(screen):
		button.disabled = true
	for box_name in ["%BuildBox", "%EquipBox", "%LearnBox", "%CrimeBox"]:
		for child in screen.get_node(box_name).get_children():
			if child is BaseButton:
				(child as BaseButton).disabled = true
	_scroll(screen).scroll_vertical = 100
	screen.call("_grab_initial_focus")
	var region_entry := screen.get_node("%WorldMapPanel/%RegionEntry") as Button
	assert_true(region_entry.has_focus(),
		"read-only Qinghe entry remains accessible when journey actions are disabled")
	assert_false((screen.get_node("%Back") as Button).has_focus())
	assert_eq(_scroll(screen).scroll_vertical, 0)
	assert_eq(StateHash.of(state), before)
	assert_signal_emit_count(screen, "move_requested", 0)
	# Also retain the original final fallback when the region action is unavailable.
	region_entry.hide()
	screen.call("_grab_initial_focus")
	assert_true((screen.get_node("%Back") as Button).has_focus(),
		"Back remains the final focus fallback when every named action is unavailable")
	assert_eq(_scroll(screen).scroll_vertical, 0, "fallback 同样必须把滚动位置归零")
	assert_eq(StateHash.of(state), before)
	assert_signal_emit_count(screen, "move_requested", 0)


## 滚动区自己**撑满剩余高度**（`size_flags_vertical = 3`）：否则它会缩成内容高，底栏被顶下去，
## 性质 ① 靠「内容碰巧不高」侥幸成立。把这条前提也钉住。
func test_scroll_area_fills_the_screen_above_the_back_bar() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	screen.call("_set_active_tab", 3)
	_force_layout(screen)
	var scroll_rect := _scroll(screen).get_global_rect()
	var back_rect := (screen.get_node("%Back") as Button).get_global_rect()
	assert_true(Rect2(Vector2.ZERO, Vector2(VIEW_W, VIEW_H)).encloses(back_rect),
		"图标化返回键必须完整留在视口内")
	assert_gt(scroll_rect.size.y, float(VIEW_H) / 2.0,
		"滚动区应占掉一屏的大半（得到 %.1f），否则它没在撑满剩余高度" % [scroll_rect.size.y])


## 空行囊那一屏的**内容高度读数**（留个数字在这里，下次有人要往世界屏加区时先看它还剩多少余量）。
## S3 那次实测 398px（可视 352），G1 加「参悟」一区后实测 488px —— 早就得靠滚动，故性质 ①② 才是判据。
## **D-2 把气血塞进既有的「第 N 天」那一行、没有新开区块**，故读数不变（488px）——「优先塞进既有区块」
## 这条选择的可验证形式就在这里：加了显示、高度一px 没长。
## **不设上界**：内容早就超一屏了，超多少不是错——真正的错是「退出口按不到 / 焦点跑到看不见的地方」，
## 那两条已由性质 ①② 守着。本条只保证这个读数**被量出来、写在测试输出里**，不让它悄悄膨胀到没人知道。
## （D-2 起真的 `gut.p` 出来 —— 此前只在断言失败时才印，「写在测试输出里」这句话是空的。）
func test_fresh_world_screen_content_height_is_measured() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var map_view := screen.get_node("%MapViewport") as Control
	var panel := screen.get_node("%WorldMapPanel") as Control
	assert_gt(map_view.size.y, 200.0, "regional travel owns the dominant visible surface")
	assert_true(map_view.get_global_rect().encloses(panel.get_global_rect()))
	assert_false(_scroll(screen).is_ancestor_of(panel), "map camera cannot share the content scroll")
	assert_almost_eq(_box(screen).get_combined_minimum_size().y, 0.0, 0.5,
		"the empty Map tab leaves no duplicate map-sized spacer in the drawer")


func test_world_screen_with_a_pill_in_the_bag_is_measured() -> void:
	var pill_id := ""
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.CONSUMABLE_TYPE and not d.consume_effects.is_empty():
			pill_id = String(id)
			break
	assert_ne(pill_id, "", "前提：内容库里至少有一件有恢复效果的消耗品")

	var state := SkeletonGameState.new_game()
	((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 50
	((state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[pill_id] = 1
	var screen := _mount(state)

	var content_h: float = _box(screen).get_combined_minimum_size().y
	var back_bottom: float = (screen.get_node("%Back") as Button).get_global_rect().end.y
	gut.p("[layout] 残血+一瓶药的世界屏内容最小高 = %.0fpx（可视 %d - 上下 margin 8 = 352px）· %%Back 底边 y = %.0f · %%Box 直接子节点 %d 个"
		% [content_h, VIEW_H, back_bottom, _box(screen).get_child_count()])
	assert_eq(_box(screen).get_child_count(), BOX_CHILDREN.size(),
		"「服用」按钮塞进了既有的行装区 → `%Box` 这一层的子节点数只随冻结清单走（X6 起是 22，含隐藏的 Rally）")
	var equip_box := screen.get_node("%EquipBox") as VBoxContainer
	var consume_buttons: Array[Button] = []
	for child in equip_box.get_children():
		if child is Button and not child.has_meta("market_side") \
				and (child as Button).text.begins_with(
					String(SkeletonBattleLog.UI["consume_action"]).split("%")[0]):
			consume_buttons.append(child as Button)
	assert_eq(consume_buttons.size(), 1,
		"行囊里只有那一瓶药 → 原有动作仍恰一个「服用」，交易按钮另按 meta 计")
	assert_true(back_bottom <= float(VIEW_H), "「返回」仍须在视口内，得到 %.1f" % [back_bottom])


## **D-2 的布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）：气血显示塞进了
## 既有的 `%DayLabel`，故 ① 那一行仍是**一行**（没被撑到换行 → 不会把底下的区往下顶）；
## ② 整屏内容高**不因加了气血而增长**（与不带气血的同屏对照量）。
## 判据用「行高 ≈ 单行字号」而非绝对像素：ADR-0006 钉死字号 12，换行会让这个 Label 直接翻倍到 ≥24。
##
## **D-13 换了 fixture 里那句提示**：新游戏的行囊是空的，故 0 血挂的是**死局**那一档
## （`hp_dead_end`，比可救那档 `hp_spent` 长得多）——也就是说这条量的仍是**最长的一行**，
## 而且是 D-13 新写的那句。整屏最长行的宽度余量由本条守着。
## **X6 又给它加了一格「· 旧伤 N」**，而死局那一档的旧伤恰恰是**最大值**（上限折到底 = 折掉 96）——
## 故这一行仍然是整屏最长的那一行，只是又长了一截；余量读数印在下面的 `gut.p` 里。
func test_vitals_line_stays_a_single_line() -> void:
	# 最长的一种：三位数天数 + 「力竭·死局」那句 + X6 的旧伤读数（上限折到底 = 旧伤取最大值）。
	var state := _floored(SkeletonGameState.new_game())
	state["current_day"] = 999
	var screen := _mount(state)
	var day := screen.get_node("%DayLabel") as Label
	# 🔴 **AM1（2026-08-02）：分母从写死的 `VIEW_W − 12` 换成实测的 `%Box`**（见 `_usable_width`）。
	# 这一行今天 546px / 620px，余 74px —— `battle_log.gd` 的 `vitals_next_defeat` 那段注释
	# （「那一行恰好是全屏最长的一行」）读的就是这个数，AK1 已把它那一处的余量从 82 订正成 74。
	var usable := _usable_width(screen, "死局那一档的气血行")
	gut.p("[layout] 最长气血行 = '%s'，行高 %.0fpx，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）"
		% [day.text, day.get_combined_minimum_size().y, day.get_combined_minimum_size().x,
			usable, usable - day.get_combined_minimum_size().x])
	assert_true(day.text.contains(String(SkeletonBattleLog.UI["hp_dead_end"])),
		"前提：空行囊 + 0 血 = 死局那一档提示（它也是最长的一行）")
	assert_lt(day.get_combined_minimum_size().y, 24.0,
		"气血行必须仍是单行（≥24px = 12 号字换了行 → 会把底下每一区都往下顶一行）")
	var hud_vitals := screen.get_node("%HudVitals") as Label
	assert_lt(hud_vitals.get_combined_minimum_size().x, hud_vitals.get_global_rect().size.x,
		"常驻 HUD 只保留气血与温饱余额，并须放得进自己的固定槽")

	# **Y3：另一条候选最长行 —— 站得住那一侧的最长形态。**
	# 死局那一行（上面）挂的是「力竭 + 死局 + 旧伤」，而 Y3 的预警**只在站得住时挂**，
	# 故两者互斥、各自有自己的上界。这一行 = 三位数天数 + 重伤 + 旧伤（大） + 再败预警 + 伤药存量。
	# **本行必须单独量**：只量死局那一行的话，Y3 加的这句话在任何测试里都不会被看见宽度。
	# 起身一次拿到非零旧伤（否则这一行少了 `vitals_scar` 那一段，量出来的不是上界）。
	var warned := _hp_at(SkeletonGameState.rally(_knocked_down(_state_with_pills(100, 9))), 1)
	warned["current_day"] = 999
	# **分母要量这一屏自己的**（不是拿上面那一屏的读数复用）：两屏的内容高不同（512 vs 496），
	# 竖滚动条在不在是**这一屏**的性质 —— 拿别屏的分母来量，就又是一次「把一个没量过的数当分母」。
	var warned_screen := _mount(warned)
	var warned_label := warned_screen.get_node("%DayLabel") as Label
	var warned_usable := _usable_width(warned_screen, "「站得住」那一档的气血行")
	gut.p("[layout] 最长「站得住」气血行（含 Y3 预警）= '%s'，行高 %.0fpx，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）"
		% [warned_label.text, warned_label.get_combined_minimum_size().y,
			warned_label.get_combined_minimum_size().x, warned_usable,
			warned_usable - warned_label.get_combined_minimum_size().x])
	assert_true(warned_label.text.contains("再败"), "前提：这一行真的挂上了 Y3 的预警")
	assert_lt(warned_label.get_combined_minimum_size().y, 24.0,
		"这一行也必须仍是单行 —— 换行会把底下每一区都往下顶一行")
	var warned_hud := warned_screen.get_node("%HudVitals") as Label
	assert_lt(warned_hud.get_combined_minimum_size().x, warned_hud.get_global_rect().size.x,
		"伤势警告留在地图页详情，固定 HUD 仍只显示紧凑余额")
	_assert_satiety_balance_and_terminal_copy_are_on_the_existing_vitals_line()


func _assert_satiety_balance_and_terminal_copy_are_on_the_existing_vitals_line() -> void:
	var fresh := _mount(SkeletonGameState.new_game())
	var fresh_label := fresh.get_node("%DayLabel") as Label
	assert_true(fresh_label.text.contains(String(SkeletonBattleLog.UI["satiety_vitals"]) % [
		SkeletonGameState.satiety(SkeletonGameState.new_game())]))
	assert_lt(fresh_label.get_combined_minimum_size().y, 24.0,
		"satiety must stay on the existing single-line vitals projection")

	var terminal := _state_with_pills(0, 1)
	terminal["satiety"] = 0
	var screen := _mount(terminal)
	var label := screen.get_node("%DayLabel") as Label
	assert_true(label.text.contains(String(SkeletonBattleLog.UI["satiety_vitals"]) % [0]))
	assert_true(label.text.contains(String(SkeletonBattleLog.UI["satiety_terminal"])),
		"terminal copy must win over recoverable-hp messaging")
	assert_false((screen.get_node("%Rally") as Button).visible,
		"satiety terminal is not an hp collapse and must not expose rally")
	var consume := _consume_button(screen)
	assert_not_null(consume, "the owned pill remains visible for inventory legibility")
	if consume != null:
		assert_true(consume.disabled, "terminal inventory actions must be disabled")
	assert_eq((screen.get_node("%Back") as Button).tooltip_text,
		String(SkeletonBattleLog.UI["back_dead_end"]))


## **「塞进既有区块而不是新开一区」的可验证形式 = 结构断言，不是几何断言（D-2R 重写）**。
##
## **为什么原来那条量不出这条性质**：它挂两屏、把其中一屏的 `%DayLabel.text` 改回「只有天数」，再比两屏
## 的 `%Box` 内容高。但**两屏挂的是同一份 `world_screen.tscn`** —— 对照组与实验组的节点集合恒等，
## **任何**新增节点在两边都存在、相互抵消，差值恒为 0。实测：在 `Box` 下插一个带文本的 `VitalsLabel`
## （正是这条测试声称要拦的改动），`%Box` 最小内容高 488px → 504px，而本文件 `-gselect` 仍是 **7/7 全绿**。
## 换言之它测的是「同一棵树减自己」，不是「有没有多一区」。
##
## **故改成对 `%Box` 直接子节点的冻结清单做 drift 门**：「有没有新开一区」本来就是**结构**事实
## （`Box` 下多没多一个直接子节点），不是几何量 —— 几何只能事后描述它的**后果**（高了 16px），
## 而且那后果与「某一区的文案换行了」「字号变了」混在一起，既拦不住也归不了因。
## 清单里写的是**节点名**而非只写个数：多一个节点时失败信息直接指出多的是谁。
##
## **加区块本身不是错**（世界屏早就要滚动了，性质 ①② 才是「玩家会不会被卡住」的判据）——本条只要求
## 它**被看见**：改了这个清单 = 一次显式的决定，而不是某次「顺手加一行显示」的副产品。
## **变异实测**：在 `.tscn` 的 `Margin/Outer/Scroll/Box` 下插一个 `VitalsLabel` → 本条转红
## （22 != 21，且清单比对指出多出来的那个名字）。
##
## **D-4b 也没有新开一区**（这道门在那一棒又拦了一次「顺手加个『服药』区」的冲动）：「服用」按钮
## 挂进了既有的 `%EquipBox`，理由写在 `_catalog_counts` 与 `world_screen.gd._refresh_equip` 里。
## **D-21 重排（2026-07-26）**：清单**有序**（下面第二条断言比的是 `Array` 而非集合），故这份常量
## 同时是「区块顺序」的冻结件。次序理由逐条写在 `world_screen.gd` 类注释与 CONTRACT §世界屏区块顺序，
## 一句话版：**上半段全是固定高度**（状态 → 可去之处 → 就地搜刮 → 强敌 → **武学**），
## **下半段全是随行囊变长的**（行装 → 参悟 → 作恶）。
## **X1（2026-08-01）把武学区从下半段第 9 位挪到上半段末位**（`BossFight` 与 `EquipTitle` 之间）——
## 这是本清单第一次**换序**（前四次都是加节点）。理由一句话：**它是定长区**
## （按钮数恒 = `BUILD_CHOICES.size()`，与行囊无关），当初放进下半段靠的是「与参悟成对 · 低频」
## 两条**非分界判据**的理由，而实测后果是「行囊里有 1 件可装备的东西 → 四颗按钮全部掉出视野」。
## 完整论证见 `world_screen.gd` 类注释「X1 订正」段与 CONTRACT；坐标门见
## `test_switching_your_build_sits_above_the_fold`。
## 「可去之处」排在所有可变长度区块之前，是 `test_where_to_go_next_sits_above_the_fold`
## 那条性质的**结构前提**——顺序反了它当场红。
## **X6（2026-07-29）新开了一个节点，这是 21 → 22 的那一次**，也正是这道门存在的意义：加区块不是错，
## 但必须是一次**显式的决定**而不是某次「顺手加个按钮」的副产品。这一次的决定与理由：
##   · 加的是 `Rally`（勉强起身），`.tscn` 里 `visible = false`；
##   · **它必须在上半段**（紧贴气血行）：玩家倒下的那一屏，它是**唯一按得动的世界动作**，
##     排到折叠线以下等于让他滚动去找他唯一能做的事 —— 正是 D-21 立项时那个病灶的原型；
##   · **它不能塞进既有的 `%EquipBox`**（D-4b「服用」按钮那条省节点的路）：那一区在下半段、恒在折叠线以下；
##   · **隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算**，故没倒下的每一屏布局逐值不变
##     （488/496 · 首颗邻接按钮顶边 y=68 —— 三条既有读数由本文件其它几条门实测钉着）。
## **R2（2026-07-31）新开了第二个节点，22 → 23**，同样是一次显式决定。这一次的决定与理由：
##   · 加的是 `ExposureLabel`（「身上：…畏雷 −100%」），`.tscn` 里 `visible = false`；
##   · **它必须在上半段、且在「可去之处」之前**：它注解的是下面那几条路（「今天带着这身家伙去哪」），
##     而行装区恒在折叠线以下 —— D-21 那条错位的正面处理是把**行装的一个后果**搬上来，
##     不是把行装本身搬上来（后者会让 0~25 个按钮顶掉「去哪」，D-21 明令禁止）；
##   · **它不能塞进 `%NeighborsBox`**：那个容器至今只有 Button，`test_skeleton_main` 有五处
##     `get_child(0) as Button` 靠着这一点 —— 加一个节点比让五个既有调用点变脆弱便宜；
##   · 隐藏时零布局成本，故没穿带抗性装备的每一屏读数逐值不变（同 `Rally` 的理由，本文件实测钉着）。
## **Q-3（2026-07-31）新开了第三个节点，23 → 24**，同样是一次显式决定。这一次的决定与理由：
##   · 加的是 `HereEchoLabel`（「此地：打赢这里的人，掉的是废弃镖局搜出来的那一批」），
##     `.tscn` 里 `visible = false`；
##   · **它必须紧贴 `HereLabel`**：它接着「你在哪」往下说同一件事（「而这一格与隔壁那一格是这么连的」），
##     排到别处就得把地名重写一遍才说得清主语；
##   · **它不能接在 `%HereLabel` 或 `%LootLabel` 的文本末尾**（本仓「优先塞进既有那一行」的既定路）——
##     **量下来接不动**：本行最长那一格（石佛崖，两句）实测 500px 上下，而 `%LootLabel` 自己已占约 170px，
##     接上去撑破 628px 可用宽，横向滚动是关掉的（撑破 = 被裁掉，比换行更坏）。**这是「先量再决定」
##     那条纪律真的改变了做法的一次**，不是事后补一句量过了；
##   · 隐藏时零布局成本，故**无话可说的那三格**（清河镇/竹林道/黑风寨山脚）读数逐值不变 ——
##     而新游戏那一屏站的正是清河镇，故 488/496 · y=68 三条既有读数一个没动（本文件实测钉着）。
## **Q-4（2026-07-31）新开了第四个节点，24 → 25**，同样是一次显式决定。这一次的决定与理由：
##   · 加的是 `BossExposureLabel`（「强敌身上：金刚不坏（罩门畏雷） 畏雷 -100% · 你这一套打不打得出雷，此处不知」），
##     `.tscn` 里 `visible = false`；
##   · **它必须夹在 `BossLabel` 与 `BossFight` 之间**：它注解的正是那颗「挑战」按钮 ——
##     读序是「强敌是谁」→「他身上有什么」→「打不打」。排到别处（比如跟着「身上」那一行）就得
##     把 boss 的名字重写一遍才说得清主语，而且会离那颗按钮更远；
##   · **它不能接在 `%BossLabel` 的文本末尾**（本仓「优先塞进既有那一行」的既定路）——
##     **量下来接得动、但余量不够**：实测接上去 **606px**，而独立一行 **450px**；
##     ⚠ **这两个余量此前都是拿 628 当分母算的**（AK1 实测真分母 620，AM1 复量确认）：
##     606 的真余量是 **14px**、450 的真余量是 **170px**，此前写的 22px / 178px 各宽了 8px。
##     14px 装不下「内容再给 boss 加一条带 resists 的词条」（那会当场多约 190px 直接撑破），
##     且比 S1 记的行装按钮那一档（真余量 18px）还窄 —— **它是全屏最薄的一处，
##     而它不是一条断言**（`joined` 只进 `gut.p` 与一条 `assert_gt`，没有任何门拿它比过可用宽）。
##     两个数都由
##     `test_q4_the_boss_line_is_measured_and_so_is_the_line_it_did_not_join` 印在测试输出里；
##   · **只在玩家站在 boss 那一格时出现**（判据 = 「挑战」按钮那同一个 `here`），故没走到破庙的每一屏
##     零布局成本 —— 488/496/y=68 三条既有读数逐值不变（本文件实测钉着）。
const BOX_CHILDREN: PackedStringArray = [
	"DayLabel", "HereLabel", "MapPage", "BuildPage", "InventoryPage", "ActionPage",
]


func test_showing_vitals_did_not_add_a_section_to_the_box() -> void:
	var box := _box(_mount(SkeletonGameState.new_game()))
	var names: Array = []
	for c in box.get_children():
		names.append(String(c.name))
	assert_eq(box.get_child_count(), BOX_CHILDREN.size(),
		"`%%Box` 的直接子节点数须为 %d（气血塞进了既有的 %%DayLabel，没新开一区）。**这是结构断言不是几何断言**："
		% [BOX_CHILDREN.size()] + "对照两屏量高度量不出这条性质——两屏挂的是同一份 .tscn，新增节点在两边都存在、差值恒为 0。得到 %s" % [names])
	assert_eq(names, Array(BOX_CHILDREN),
		"`%Box` 的子节点清单漂了（新开一区/改名/换序都会红一次——加区块不是错，但必须是一次显式的决定）")
	# 运行时长出来的按钮一律挂在各区自己的子容器里（EquipBox/LearnBox/BuildBox/CrimeBox/NeighborsBox），
	# 故 `Box` 这一层的子节点数**与 state 无关**：满目录那一屏也是同一个数。两者一起钉，防「有人把按钮
	# 直接 add 到 Box 上」——那会让本清单随行囊内容漂移，drift 门自己先失效。
	var loaded := _box(_mount(_state_owning_the_whole_catalog()))
	assert_eq(loaded.get_child_count(), BOX_CHILDREN.size(),
		"行囊装满整个目录时 `%Box` 这一层的子节点数也不该变（新按钮属于各区自己的子容器）")


# ---------- D-18：匪患披露 + 死局屏的退出口文案 ----------
#
# 外部对抗评审的原话：「邻接按钮只显示地名和可见度，**不显示遭遇率、难度或推荐 build**……
# 玩家没有侦察、撤退或确认窗口」。设计评议否掉了「退走通道」（第四次免费机制），保留了**披露**。
# 本组钉的是「披露真的出现在按钮上」与「它随可见度分档」——**纯信息**：一颗新按钮、一条新信号都没有。


## 邻接 tile 的按钮文本（`%NeighborsBox` 下第 i 个）。取不到返回空串（同 test_skeleton_main 的兜底哲学：
## 变异之后按钮可能根本不存在，空串让断言带着自己的话判红，而不是变成一行引擎 null 错误）。
func _neighbor_texts(screen: SkeletonWorldScreen) -> Array:
	var out: Array = []
	for button in _map_buttons(screen):
		out.append(_route_copy(button))
	return out


## 把某个 tile 的可见度改成指定档（**测试侧 fixture**，不是产品路径——产品侧只能经
## `_arrival_visibility_deltas` 单调提升，这里要的是「同一格在三种可见度下屏上长什么样」）。
func _with_visibility(state: Dictionary, tile_id: String, vis: String) -> Dictionary:
	var out := state.duplicate(true)
	(((out["world"] as Dictionary)["tiles"] as Dictionary)[tile_id] as Dictionary)["visibility"] = vis
	return out


## 玩家走到竹林道之后的真实 state（**走真实入口 `move_to`**，不手搓：竹林道是新游戏唯一的邻居，
## 也是第一个「有得选」的路口——它的三个邻居分别是清河镇（已探）/ 破庙 / 废弃镖局）。
func _state_standing_in_the_bamboo() -> Dictionary:
	var r := SkeletonGameState.move_to(SkeletonGameState.new_game(), "tile.qinghe.bamboo_road",
		RngService.new(SkeletonGameState.BASE_SEED))
	return r["state"]


## **变异钉 ②**：邻接按钮不显示匪患（把 `%s（%s · %s）` 改回 `%s（%s）` + 去掉 `_bandit_text`）→ 本条红。
##
## 新游戏第一屏：清河镇唯一的邻居竹林道此刻是「粗知」（D-18 的出生到达），故按钮上该有粗略档。
## 断言的是**整串**而不是「含『匪患』二字」——后者会被「三档都印同一句」满足（见下一条）。
func test_neighbor_buttons_disclose_the_ambush_risk() -> void:
	var texts := _neighbor_texts(_mount(SkeletonGameState.new_game()))
	assert_eq(texts.size(), 1, "前提：清河镇只有一个邻接 tile（竹林道）")
	# **P2 起按钮有第四格**（回顾式战绩）：新游戏一场仗都没打过 → 「未曾交手」。
	# **W-1 起括号里第一格是脚程**（竹林道 `travel_cost = 2`）。
	# **W3 起匪患与战绩之间多一格内力供给**（竹林道只挂 `bamboo_ambush`：玩家 6 / 两个敌人各 1）。
	# 断言仍是**整串**（不是「含某某二字」）—— 少一格、多一格、顺序颠倒都在这里红一次。
	assert_eq(String(texts[0]), "%s（%s · %s · %s · %s · %s）" % [
			"竹林道",
			String(SkeletonBattleLog.UI["travel_days"]) % [2],
			String(SkeletonBattleLog.VISIBILITY_TEXT["rough"]),
			String(SkeletonBattleLog.BANDIT_BAND_TEXT["common"]),
			String(SkeletonBattleLog.UI["qi_flow"]) % [
				String(SkeletonBattleLog.UI["qi_flow_one"]) % [6],
				String(SkeletonBattleLog.UI["qi_flow_one"]) % [1]],
			String(SkeletonBattleLog.UI["tally_untested"])],
		"新游戏第一屏那颗唯一的按钮须写明「去那里会不会打起来」与「这一步要付几天」，得到 '%s'" % [texts[0]])


## **变异钉 ③（本组最容易写成假门的一条）**：可见度分档失效（所有档位印同一句）→ 必须红。
##
## **写法要点**：三档的期望值**互不相同**（`匪患不明` / `匪患常有` / `匪患 30%`），且额外做一次
## 两两 `assert_ne`。若只断言「每档都含『匪患』」，恒返任一句都能全绿 —— 那道门等于没有。
## 竹林道 3000bp 是刻意选的：它在粗略档是「常有」、在准数档是「30%」，两者**不是同一个字符串**
## （换一个 0bp 的格子就会退化成「太平」vs「匪患 0%」这种险些同义的对照）。
func test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar() -> void:
	var base := SkeletonGameState.new_game()
	var seen: Dictionary = {}
	var expected := {
		"unknown": String(SkeletonBattleLog.UI["bandit_hidden"]),
		"rough": String(SkeletonBattleLog.BANDIT_BAND_TEXT["common"]),
		"known": String(SkeletonBattleLog.UI["bandit_exact"]) % [30],
		"insight": String(SkeletonBattleLog.UI["bandit_exact"]) % [30],
	}
	for vis in ["unknown", "rough", "known", "insight"]:
		var texts := _neighbor_texts(_mount(_with_visibility(base, "tile.qinghe.bamboo_road", String(vis))))
		assert_eq(texts.size(), 1, "前提：仍是那一颗竹林道按钮")
		# **P2：战绩那一格与匪患共用同一道可见度闸** —— `unknown` 那一档两格一起闭嘴。
		# （理由写在 `world_screen._tally_text`：战绩本身不必藏，要藏的是它顺带承认的
		# 「这一格有人」；`unknown` 那一档连匪患都还在说「我不知道」。）
		# **W-1：脚程那一格在括号里最前面，且它不挂可见度闸** —— 四档都印同一个 `路上 2 天`。
		# 那正是它与右边两格的分界：可见度闸住的是「那一格是什么」，不是「这一步要付什么」。
		# **W3：内力那一格也被同一道闸闸着**（`unknown` 一档三格一起闭嘴）。
		var toll := String(SkeletonBattleLog.UI["travel_days"]) % [2]
		var qi := String(SkeletonBattleLog.UI["qi_flow"]) % [
			String(SkeletonBattleLog.UI["qi_flow_one"]) % [6],
			String(SkeletonBattleLog.UI["qi_flow_one"]) % [1]]
		var want := "%s（%s · %s · %s）" % [
			"竹林道", toll, String(SkeletonBattleLog.VISIBILITY_TEXT[vis]), String(expected[vis])]
		if String(vis) == "unknown":
			want = "?"
		else:
			want = "%s（%s · %s · %s · %s · %s）" % [
				"竹林道", toll, String(SkeletonBattleLog.VISIBILITY_TEXT[vis]), String(expected[vis]),
				qi, String(SkeletonBattleLog.UI["tally_untested"])]
		assert_eq(String(texts[0]), want, "可见度 '%s' 那一档的按钮文案不对" % [vis])
		seen[vis] = _disclosure_of(String(texts[0]))
	# 三档必须**真的不同**，且比的是**剥掉可见度词之后的披露那一段**——
	# 直接比整串按钮文本是一道假门：`未知`/`粗知`/`明知` 三个词本来就不同，
	# 于是即使披露恒为同一句，整串比较也照样三三不等。这正是本会清理过的
	# 「断言被失败值满足」的形状，只不过这次的失败值是「对照组里混进了另一个变量」。
	assert_ne(String(seen["unknown"]), String(seen["rough"]), "未知与粗知的披露不该是同一句（分档失效）")
	assert_ne(String(seen["rough"]), String(seen["known"]), "粗知与明知的披露不该是同一句（分档失效）")
	assert_ne(String(seen["unknown"]), String(seen["known"]), "未知与明知的披露不该是同一句（分档失效）")
	assert_eq(String(seen["known"]), String(seen["insight"]), "明知与洞悉同属「准数」档，披露相同是对的")


## 从邻接按钮文本 `地名（脚程 · 可见度 · 匪患[ · 战绩]）` 里取出**匪患披露那一段**
## （剥掉地名、脚程与可见度词）。
##
## **P2 改：取的是定位而不是「最后一段」。** 此前按钮只有三格，「最后一段」恰好就是匪患；
## P2 在后面挂了第四格（回顾式战绩）之后，「最后一段」会变成战绩 ——
## 于是 `test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar` 那三条分档断言
## 会**在一个与它无关的量上**做比较（那正是本文件 D-23 那次修的形状：投影里混进了别的变量）。
## 两个投影从此各取各的那一格，互不越界。
##
## **W-1 改：两个投影各 +1 段。** W-1 在括号里**最前面**插了脚程那一格（`路上 N 天`），
## 于是原来的 `parts[1]`/`parts[2]` 各自往后挪了一格。**这类「定位式投影」对插入天然脆弱**——
## 忘了挪就会让分档断言去比一个与它无关的量（正是 P2 那次的形状），
## 故三个投影（脚程/披露/战绩）都在这里挨着写，改一个就看得见另外两个。
##
## **W3 改：战绩那个投影再 +1 段，并新增第四个投影。** W3 把内力供给那一格插在**匪患与战绩之间**
## （分组理由见 `world_screen._refresh` 那段注释：匪患/内力都是「这一格是什么」，战绩是「你干过什么」），
## 于是 `_tally_of` 从 `parts[3]` 挪到 `parts[4]`。**这正是上一段预告过的那种脆弱** ——
## 而它这次被实测抓住了：不挪的话 `_tally_of` 会返回内力那一格，
## 六条战绩断言当场红成「期望『未曾交手』、屏上『每回合内力 你+6 敌+1』」。**四个投影仍然挨着写。**
func _disclosure_of(button_text: String) -> String:
	var parts := button_text.split(" · ")
	return "" if parts.size() < 3 else String(parts[2]).trim_suffix("）")


## 同上，取**内力供给那一格**（W3）。没有那一格（此路无装配好的遭遇 / 可见度不足）→ 空串。
func _qi_of(button_text: String) -> String:
	var parts := button_text.split(" · ")
	return "" if parts.size() < 4 else String(parts[3]).trim_suffix("）")


## 同上，取**回顾式战绩那一格**（P2）。没有那一格（此路无名册 / 可见度不足）→ 空串。
func _tally_of(button_text: String) -> String:
	var parts := button_text.split(" · ")
	return "" if parts.size() < 5 else String(parts[4]).trim_suffix("）")


## 同上，取**脚程那一格**（W-1，括号里第一格）。取不到 → 空串。
func _travel_of(button_text: String) -> String:
	var head := String(button_text.split(" · ")[0])
	var open: int = head.find("（")
	return "" if open < 0 else head.substr(open + 1).trim_suffix("）")


## 脚程那一格里的**那个数**（W-1）。取不到 → -1。
##
## **刻意不拿 `UI["travel_days"]` 去反解**：那样这个投影就与被测的模板同源，
## 「改文案不改数据」那个方向会两侧一起变、永远不红（Q-3 §六 M3 的教训）。
## 这里只认阿拉伯数字，与模板长什么样无关。
func _travel_days_of(button_text: String) -> int:
	var seg := _travel_of(button_text)
	var digits := ""
	for i in seg.length():
		var ch := seg[i]
		if ch >= "0" and ch <= "9":
			digits += ch
	return -1 if digits.is_empty() else int(digits)


## **「按钮上多了一串字」不等于「玩家能据此做决定」**（journal `precisely-answering-the-wrong-question`
## 那条纪律的可执行形式）。故本条不问「有没有字」，问的是：**站在第一个真正有得选的路口，
## 三条路的披露是不是三句不同的话**——若三颗按钮说同样的话，玩家看完仍然只能瞎选。
##
## 那个路口是竹林道（新游戏走一步就到）：清河镇已探（准数·太平）/ 破庙（粗知，一档）/
## 废弃镖局（粗知，另一档）。三句互不相同 = 这一屏第一次能支撑一次有依据的选择。
##
## **D-23 换 key（W2-G）**：原来这里对**整串按钮文本**去重 —— 那是**零信息**，被上一行的
## `texts.size() == 3` **完全蕴含**：三个地名本来就不同，披露那一段恒为同一句也照样三三不等。
## **实测坐实**：把 `_bandit_text` 的粗略档写死成「常有」（破庙 20% 与废弃镖局 25% 塌成同一句），
## 本文件 **15/15、67 条断言一条都没红**，gut.p 甚至把坏掉的读数原样印了出来
## （`["破庙（粗知 · 匪患常有）", "废弃镖局（粗知 · 匪患常有）", ...]`）而没有任何人表态。
## 修法**不是加断言**（那只会让噪音变多），是把去重的 key 换成同文件现成的投影 `_disclosure_of()` ——
## 先**投影掉与被测性质无关的变量**（地名、可见度词），再去重。
func test_the_neighbour_panel_separates_the_roads_a_player_actually_has() -> void:
	var texts := _neighbor_texts(_mount(_state_standing_in_the_bamboo()))
	gut.p("[D-18] 站在竹林道时的三条路：%s" % [texts])
	assert_eq(texts.size(), 3, "前提：竹林道有三个邻居（破庙 / 废弃镖局 / 清河镇）")
	# **变异钉**：`_bandit_text` 的粗略档不再看 bp（写死成任一档，如 `bandit_band(bp)` → `BANDIT_BAND_COMMON`）
	# → 破庙（2000bp·稀少）与废弃镖局（2500bp·常有）塌成同一句 → distinct 从 3 掉到 2 → 本条红。
	var distinct: Dictionary = {}
	var disclosures: Array = []
	for t in texts:
		var d := _disclosure_of(String(t))
		disclosures.append(d)
		distinct[d] = true
	assert_eq(distinct.size(), 3,
		"三条路必须给出三句**不同的披露**，否则玩家看完仍然只能瞎选。得到披露 %s（按钮全文 %s）"
			% [disclosures, texts])
	# 而且「回镇上」那条必须是准数档（走过一次 = 探明），另外两条是粗略档 —— 分档在真实局面里生效。
	var joined := "".join(PackedStringArray(texts))
	assert_true(joined.contains(String(SkeletonBattleLog.UI["bandit_exact"]) % [0]),
		"走过来的那一格（清河镇，无遭遇表）须给准数「太平」的读数：%s" % [texts])
	assert_false(joined.contains(String(SkeletonBattleLog.UI["bandit_hidden"])),
		"这三格都已至少「粗知」，不该还有「匪患不明」：%s" % [texts])


## **变异钉 ④**：死局屏 `%Back` 文案改回原样（拿掉 `_refresh_day_and_vitals` 末尾那一行）→ 本条红。
##
## 带**正反对照**：能动的那一屏必须仍是那两个字。只钉死局那一半的话，「无条件把长文案写上去」
## 也能全绿 —— 而那会让每一屏的退出口都在说「此局已成死局」。
func test_the_dead_end_screen_says_where_the_way_out_is() -> void:
	# **X6：死局的判据从「无药」收紧成「无药**且**起不来」** —— 空行囊 + 0 血在 X6 之后还有一条
	# 明码标价的出路（勉强起身），要把上限折到底才是真死局。
	var dead := _floored(SkeletonGameState.new_game())          # 空行囊 + 上限折到底
	var dead_back := (_mount(dead).get_node("%Back") as Button)
	assert_true(_day_text(dead).contains(String(SkeletonBattleLog.UI["hp_dead_end"])),
		"前提：空行囊 + 0 血 = 死局那一档（否则本条测的不是死局屏）")
	assert_eq(dead_back.tooltip_text, String(SkeletonBattleLog.UI["back_dead_end"]),
		"死局屏的退出口要写明按下去之后该干什么（「只能重开一局」而重开的入口在菜单）")

	var alive := SkeletonGameState.new_game()
	((alive["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 50
	assert_eq((_mount(alive).get_node("%Back") as Button).tooltip_text, String(SkeletonBattleLog.UI["back"]),
		"还动得了的那一屏，退出口仍是那两个字（否则每一屏都在说「此局已成死局」）")
	assert_ne(String(SkeletonBattleLog.UI["back"]), String(SkeletonBattleLog.UI["back_dead_end"]),
		"两句必须真的不同，否则上面两条断言互相满足")


func _day_text(state: Dictionary) -> String:
	return (_mount(state).get_node("%DayLabel") as Label).text


## 把当前气血写成一个具体值（**经真 Reducer**，同 `_knocked_down` 的纪律）。
func _hp_at(state: Dictionary, hp: int) -> Dictionary:
	var d := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": hp,
		"source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta（hp = %d）" % [hp])
	return next


## 把气血**上限**写成一个具体值（**经真 Reducer**，同 `_hp_at`）。**只有 Y4 那条对照用得上**：
## 它要摆出一个「刻度之间」的上限，而那是 Y4 之后的规则**再也产不出来的**（只有老档有）。
func _hp_max_at(state: Dictionary, hp_max: int) -> Dictionary:
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["player", SkeletonGameState.PLAYER_HP_MAX_KEY]),
		"op": "set", "value": hp_max, "source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta（hp_max = %d）" % [hp_max])
	return next


## **Y3 的预警：「再败必添旧伤 N」**（`vitals_next_defeat`）。
##
## **为什么这一句非有不可**：Y3 让「扣掉的血少于一次起身价钱」的败仗折损**永久**气血上限 ——
## 也就是说带着薄血出门多了一笔钱。X3 立的原则：**屏负责让玩家知道代价，不负责替他决定**
## （所以只多一句话，出行按钮一颗都没 disabled —— 明知要落旧伤也可能该拼那一趟）。
## 没有这一句，Y3 就是「在玩家看不见的地方收钱」，正是 X3 那一整棒在修的东西。
##
## **三向对照**（缺任何一向，剩下的都能被「哪一屏都挂」或「哪一屏都不挂」满足）：
##   · 薄血且**站得住** → 挂，且数必须等于 `SkeletonGameState.bruise_if_knocked_out_now`（不另算一份）；
##   · 血够厚（≥ 一次起身的价钱）→ **不挂**（恒为 0 的读数是噪音）；
##   · **已经倒下** → **不挂**（此刻「再败」不是他面对的问题，且力竭那几档里最长的一行已经占到 546px）。
##
## **Y4（2026-07-30）又给它加了一层，本条随之多一向对照**：折损改成按「一次起身」的面额收之后，
## 这一句要把代价**换算成玩家真正在数的那个单位**（`vitals_next_defeat_rally`「…（少一次起身）」）。
## 第六轮评审那个角的病灶正是这一步没人替玩家做：「再败必添旧伤 23」与「尚可起身 1 次」
## 两个数各自都对，中间那步除法屏上没有。**第四向对照 = 老档的非刻度上限**（那一档挂裸句），
## 少了它，「无条件挂括号」也能全绿 —— 而那句话在那一档是假的。
func test_the_vitals_line_warns_that_the_next_defeat_will_leave_a_bruise() -> void:
	var thin := _hp_at(SkeletonGameState.new_game(), 1)
	var due: int = SkeletonGameState.bruise_if_knocked_out_now(thin)
	assert_gt(due, 0, "前提：1 点血时此刻被打倒真的会折上限（否则本条在测一个不存在的状态）")
	assert_eq(SkeletonGameState.rallies_lost_if_knocked_out_now(thin), 1,
		"前提：满血上限上薄血被打倒恰好折掉一次起身（Y4 的面额）")
	var thin_text := _day_text(thin)
	assert_true(thin_text.contains(String(SkeletonBattleLog.UI["vitals_next_defeat_rally"]) % [due]),
		"薄血且站得住的那一屏必须把「再败必添旧伤 %d（少一次起身）」说出来，得到 '%s'" % [due, thin_text])

	# **Y4 的第四向：老档才有的非刻度上限** —— 那 1 点余量本来就买不到任何东西，
	# 故此刻被打倒虽然还是要折（把它清干净），却**不会**少一次起身，屏上不许说那句话。
	var legacy := _hp_at(_hp_max_at(SkeletonGameState.new_game(),
		SkeletonGameState.COLLAPSE_HP_MAX_FLOOR + 1), 1)
	var legacy_due: int = SkeletonGameState.bruise_if_knocked_out_now(legacy)
	assert_gt(legacy_due, 0, "前提：那点零头此刻被打倒确实还要折（清账）")
	assert_eq(SkeletonGameState.rallies_lost_if_knocked_out_now(legacy), 0,
		"前提：清零头那一步不减少任何一次起身（它本来就是 0 次）")
	assert_false(_day_text(legacy).contains("少一次起身"),
		"这一档不许说「少一次起身」—— 那是假话，得到 '%s'" % [_day_text(legacy)])
	assert_true(_day_text(legacy).contains(String(SkeletonBattleLog.UI["vitals_next_defeat"]) % [legacy_due]),
		"但那笔钱照旧要报出来（裸句），得到 '%s'" % [_day_text(legacy)])

	# 血够厚：不挂（判据是 `collapse_bruise` 恒为 0，不是屏自定的阈值）。
	var thick := _hp_at(SkeletonGameState.new_game(), SkeletonGameState.COLLAPSE_HP_MAX_COST)
	assert_eq(SkeletonGameState.bruise_if_knocked_out_now(thick), 0,
		"前提：恰好付得起一次起身价钱的血 → 此刻被打倒不折上限（边界值）")
	assert_false(_day_text(thick).contains("再败"),
		"血够厚就整句不挂 —— 恒为 0 的读数是噪音，得到 '%s'" % [_day_text(thick)])

	# 已经倒下：不挂（那几档力竭文案里最长的一行是全屏最长的一行，见 `test_vitals_line_stays_a_single_line`）。
	var down := _knocked_down(SkeletonGameState.new_game())
	assert_false(_day_text(down).contains("再败"),
		"倒下之后不挂这一句 —— 「再败」不是他此刻面对的问题，得到 '%s'" % [_day_text(down)])


## **屏上那个数与真正落盘的数是同一条规则算出来的**（X3 的 `_heal_waste` 那条纪律：
## 要一个派生读数就去问算它的人，别在屏里抄第二份）。
## **这一条是差值形式的**：真跑一场「谷底被打倒」的战果落盘，比对「屏事先报的数」与「上限真的掉了多少」。
## 屏里若自己写一份算术（哪怕今天算得对），这条门会在两份口径分叉的那一天红。
func test_the_warned_number_is_exactly_what_the_defeat_really_costs() -> void:
	var thin := _hp_at(SkeletonGameState.new_game(), 3)
	var warned: int = SkeletonGameState.bruise_if_knocked_out_now(thin)
	assert_true(_day_text(thin).contains(String(SkeletonBattleLog.UI["vitals_next_defeat_rally"]) % [warned]),
		"前提：屏上报的就是 `bruise_if_knocked_out_now` 那个数")

	var before: int = SkeletonGameState.player_hp_max(thin)
	var n_before: int = SkeletonGameState.rallies_left(thin)
	var after := SkeletonGameState.advance_after_battle(thin, _lost_from(3))
	assert_eq(SkeletonGameState.player_hp(after), 0, "前提：那一场真的把玩家打倒了")
	assert_eq(before - SkeletonGameState.player_hp_max(after), warned,
		"事先报的数（%d）必须**恰好**等于事后真掉的数（%d → %d）—— 不等 = 屏在抄第二份规则" % [
			warned, before, SkeletonGameState.player_hp_max(after)])
	# **Y4：那句「少一次起身」也必须是真的**（差值形式的第二半 —— 屏上换算出来的「次」
	# 必须等于事后真的少掉的「次」。少了这一条，那句定语就是一句没人核过的话）。
	assert_eq(n_before - SkeletonGameState.rallies_left(after), 1,
		"屏上说「少一次起身」，那就必须真的少一次：败前 %d 次 → 败后 %d 次" % [
			n_before, SkeletonGameState.rallies_left(after)])


## 一份「带 `entry_hp` 点血入场、被打倒」的 outcome（形状同 combat `_build_outcome` 的投影）。
## **只在本节用**：本文件其余测试不碰战果落盘，故不把它提到文件头。
func _lost_from(entry_hp: int) -> Dictionary:
	return {
		"schema_version": BattleSim.OUTCOME_SCHEMA_VERSION,
		"result": BattleSim.RESULT_LOSE, "objective_result": "", "turns": 2,
		"units": [{
			"id": "p1", "side": "player", "character_id": SkeletonGameState.PLAYER_LOADOUT,
			"alive": false, "onfield": true,
			"hp": 0, "hp_start": entry_hp, "hp_max": maxi(entry_hp, 1), "hp_lost": entry_hp,
			"qi": 0, "qi_max": 60, "statuses": [], "escaped": false, "killed_by": "",
		}],
		"casualties": {"player": ["p1"], "enemy": []},
		"kills": {"player": [], "enemy": ["p1"]},
	}


## 把玩家打到 0 血（**走真实 Reducer**，不手搓 state —— 手搓的 state 可能根本过不了 `is_valid`，
## 那样量的就不是真实形状；同 `test_loop_sim._hp_set` 的做法）。
func _knocked_down(state: Dictionary) -> Dictionary:
	var d := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": 0,
		"source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta")
	return next


## **X6 之后「真死局」的必要条件**：反复「倒下 → 勉强起身」直到气血上限折到底（`can_rally` 转 false）。
##
## **为什么本文件三条死局用例都得先过这一道**：X6 之前 `hp = 0 + 空行囊` 就是死局；X6 插进来一条
## 明码标价的出路，于是那个 fixture 变成了「还能起身」那一档 —— 若不改，那三条测的就不再是死局屏。
##
## **不手搓 `player.hp_max = 24`，而是把真实的 `rally` 跑到底**：手搓一个数同样让下游断言成立，
## 但它跳过了「上限真的是被一次次起身折掉的」这条因果；且**循环上界 100 本身就是一颗小钉子** ——
## 若 `rally` 哪天不再收费（正是本棒变异钉要抓的那件事），这个循环会转不出来并带着自己的话判红。
func _floored(state: Dictionary) -> Dictionary:
	var s := _knocked_down(state)
	for _i in 100:
		if not SkeletonGameState.can_rally(s):
			return s
		s = _knocked_down(SkeletonGameState.rally(s))
	assert_true(false, "「勉强起身」应当是有限次的 —— 倒下 100 次还没把上限折到底 = 它根本没在收费")
	return s


## **D-18 的布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）。
## 邻接按钮多了一格文字 = **横向**变长（纵向仍是单行），故要量的是**最长那颗按钮的宽度**有没有
## 撑破可用宽（横向滚动是关掉的，撑破就是内容被裁）。
## 🔴 **可用宽是实测的 620px，不是 `VIEW_W − 12 = 628`**（AK1 立、AM1 改到这里；见 `_usable_width`）。
## 扫的是「每个 tile 站一遍 × 三种可见度」的真实上限，不是挑一个看着最长的猜。
##
## **P2 起第三层枚举：战绩那一格的人次量级。** R2 的教训（S-1 §二那条继承下来的）是
## 「上界只对**枚举到的那个基底**成立」—— 而 P2 给这颗按钮加的那一格长度**随位数变**
## （`曾放倒 9 人次` 与 `曾放倒 9999 人次` 差三个字）。故本条把「一场没打过 / 打过没赢 /
## 一位数 / 两位数 / 三位数 / 四位数」六种都跑一遍。
## **四位数是刻意的越界样本**：`defeated` 没有上界（同一个敌人打一次记一次），
## 今天玩不到四位数，但本条要回答的是「印到四位数会不会裁字」，不是「今天有多长」。
## **W-1 起第四层枚举：脚程那一格的位数。** `travel_cost` 在 schema 里**只有下界 1、没有上界**
## （`world_tile_state.schema.json` 的 doc 原话：「非万分比，无上界」），而这一格的长度随位数变
## —— `路上 3 天` 与 `路上 9999 天` 差三个字。今天内容只有 1/2/3 三档，
## 故本条在**已经最长的那一档战绩**（9999 人次）上另扫四种量级。
## **9999 是刻意的越界样本**，与战绩那一格同一个理由：本条要回答的是「印到四位数会不会裁字」，
## 不是「今天有多长」。**基底因此是 126 + 84 = 210 屏**，两段各自的构成写在 gut.p 里。
func test_longest_neighbor_button_is_measured() -> void:
	var base := SkeletonGameState.new_game()
	var tile_ids: Array = ((base["world"] as Dictionary)["tiles"] as Dictionary).keys()
	tile_ids.sort()
	var widest := 0.0
	var widest_text := ""
	var tallest := 0.0
	var cases: int = 0
	# **两个上界分开记**：`real_*` 只收「脚程是今天内容里那个数」的那 126 屏 —— 那是玩家今天真看得到的
	# 上界；`widest` 收全部 210 屏（含越界样本），回答的是「印到四位数会不会裁字」。
	# **不把两者混成一个数**：混了就等于拿一个玩不到的局面去描述今天这一屏（同 R2 那条量纲纪律）。
	var real_widest := 0.0
	var real_widest_text := ""
	var real_cases: int = 0
	# 🔴 **AM1：分母跟着「产出最宽那颗按钮的那一屏」走，不是一个常量**（见 `_usable_width`）。
	# **为什么不在循环里逐屏调 `_usable_width`**：那是 210 屏 × 3 条前提 = 630 条断言，
	# 而它们全在测同一件事。**改成记住那一屏、循环结束后量一次** —— 断言数 +3 而不是 +630。
	# ⚠ 这条便宜是有条件的，条件已被 AM1 实测钉住：26 种 fixture 的 `%Box` 宽逐屏都是 620
	# （内容最小高 min=488 > 可视 328 ⇒ 竖滚动条在**每一屏**都在）。条件变了（某屏内容低于一屏）
	# 就该改回逐屏量 —— 而那时 `_usable_width` 的前提 ② 会当场红，不会静默。
	var widest_screen: SkeletonWorldScreen = null
	var real_widest_screen: SkeletonWorldScreen = null
	var tallest_screen: SkeletonWorldScreen = null
	# `travel = -1` = 用内容里真实的 `travel_cost`（今天 1/2/3）；其余是刻意的越界位数样本。
	for travel in [-1, 9, 99, 999, 9999]:
		for per_enemy in [-1, 0, 9, 99, 999, 9999]:
			# 越界脚程那几档只跑**已经最长**的那一档战绩（否则 5×6 组合是 630 屏的空跑）。
			if int(travel) >= 0 and int(per_enemy) != 9999:
				continue
			for stand_at in tile_ids:
				for vis in ["unknown", "rough", "known"]:
					var state := base.duplicate(true)
					state["player_tile"] = String(stand_at)
					for tid in tile_ids:
						var t: Dictionary = ((state["world"] as Dictionary)["tiles"] as Dictionary)[tid]
						t["visibility"] = String(vis)
						if int(travel) >= 0:
							t["travel_cost"] = int(travel)
					# `-1` = 一场未打（`未曾交手` 那一档）；其余档位都先把「打过仗」这件事记上，
					# 再给**每一个**已知敌人记同样的人次 —— 名册最长那一格因此拿到最大的和。
					if int(per_enemy) >= 0:
						state["battles_fought"] = 1
						var rec: Dictionary = (state["record"] as Dictionary)["defeated"]
						for cid in _every_roster_character(state):
							rec[String(cid)] = int(per_enemy)
					cases += 1
					if int(travel) < 0:
						real_cases += 1
					var screen := _mount(state)
					var detail := screen.get_node("%RouteDetail") as Label
					for btn in _map_buttons(screen):
						detail.text = _route_copy(btn)
						_force_layout(screen)
						var sz := detail.get_combined_minimum_size()
						if sz.y > tallest:
							tallest = sz.y
							tallest_screen = screen
						if sz.x > widest:
							widest = sz.x
							widest_text = detail.text
							widest_screen = screen
						if int(travel) < 0 and sz.x > real_widest:
							real_widest = sz.x
							real_widest_text = detail.text
							real_widest_screen = screen
	assert_gt(real_widest, 0.0, "前提：今天内容那一档也真的量到了（否则上面那个读数是空的）")
	assert_gt(widest, 0.0, "前提：至少量到了一颗邻接按钮（否则本条什么也没测）")
	assert_not_null(widest_screen, "前提：记住了产出最宽那颗按钮的那一屏（分母要量它自己的）")
	var usable := (widest_screen.get_node("%RouteDetail") as Control).size.x
	var real_usable: float = usable if real_widest_screen == null \
		else (real_widest_screen.get_node("%RouteDetail") as Control).size.x
	gut.p("[layout] 最长邻接按钮（**今天内容**的真上界）= '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 枚举 %d 屏（7 格站位 × 3 档可见度 × 6 档人次）"
		% [real_widest_text, real_widest, real_usable, real_usable - real_widest, real_cases])
	gut.p("[layout] 最长邻接按钮（含**越界脚程**样本）= '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 最高 %.0fpx · 枚举 %d 屏（基底 = 上面那 %d 屏 + [4 档越界脚程 9/99/999/9999 × 7 格 × 3 档可见度 @ 9999 人次]）"
		% [widest_text, widest, usable, usable - widest, tallest, cases, real_cases])
	assert_lt(widest, usable,
		"最长的邻接按钮 '%s' 宽 %.0fpx，撑破了**实测**可用宽 %.0fpx（横向滚动是关掉的 → 会被裁掉）"
			% [widest_text, widest, usable])
	assert_not_null(tallest_screen)
	var context := tallest_screen.get_node("%LogDialog") as Control
	assert_true(context.get_global_rect().encloses(
		(tallest_screen.get_node("%RouteDetail") as Control).get_global_rect()))
	assert_true(context.get_global_rect().encloses(
		(tallest_screen.get_node("%IntentLabel") as Control).get_global_rect()),
		"fitted route facts leave visible space for the separate confirmation intent")


# ---------- D-21：区块顺序 —— 每回合必做的那件事得在折叠线以上 ----------
#
# **这一组守的性质与上面所有几何门都不同**：那些守「屏会不会把玩家卡住」（退出口够不够得到、
# 焦点跑不跑得丢、行会不会换行），本组守的是**信息层级**——「去哪」是玩家每一回合必做的动作，
# 它必须落在**不用滚动就看得见**的那一段里。
#
# **⚠ 为什么不能拿高度量这条性质**（本组最容易写错的地方，也是 D-21 立项时点名的坑）：
# 重排区块**不改变内容总高**（`%Box` 的子节点一个不多一个不少，只是换了个次序），
# 故任何形如「内容总高 < 某值」「两屏高度差 == 0」的断言在重排前后**逐值相同**，永远不红。
# 同理 `BOX_CHILDREN` 那道 drift 门只回答「清单动没动」，**不回答「新次序好不好」**——
# 它在下面那颗变异钉里确实会跟着红一次，但它的红字说的是「清单漂了」，
# 而玩家真正撞上的问题是「可去之处在折叠线以下」。**故这条性质要有自己的门，且必须断言坐标。**


## 折叠线 = 滚动区可视范围的**底边**（`%Scroll` 的 global rect 底）。
## **不写死 352**：352 是「上下 margin 之间」的高度，而滚动区还要给底栏的 `%Back` 让位，
## 真正看得见的那一段比 352 更矮。读实测 rect 而不是抄一个常数，能让这道门在
## 「底栏改高 / margin 改了 / 视口改了」时自动跟着走，而不是守着一个过期的数字。
func _fold_line(screen: SkeletonWorldScreen) -> float:
	if int(screen.get("_active_tab")) == 0:
		return (screen.get_node("%MapViewport") as Control).get_global_rect().end.y
	return _scroll(screen).get_global_rect().end.y


## 「可去之处」的第一颗按钮（`%NeighborsBox` 下第一个 Button）。没有则返回 null
## （同 `_neighbor_texts` 的兜底哲学：让断言带着自己的话判红，而不是变成一行引擎 null 错误）。
func _first_neighbor_button(screen: SkeletonWorldScreen) -> Button:
	var buttons := _map_buttons(screen)
	return null if buttons.is_empty() else buttons[0]


## **D-21 的验收核心**：三种行囊状态下，「可去之处」第一颗按钮都整颗落在折叠线以上。
##
## **三个场景是刻意的**：新游戏（空行囊）是玩家看见的第一屏；带一瓶药是 D-4b 的典型态；
## **满目录**（23 个「配上」+ 2 个「服用」+ 4 个「参悟」）是压力上限——它证明这条性质
## **不依赖行囊有多空**。把「行装/参悟」排在「可去之处」之前的任何次序都会在第三个场景当场爆掉，
## 也就是说这道门顺带钉死了「不准把可变长度的区块塞到可去之处上面」。
##
## **变异钉**：把 `.tscn` 的区块顺序改回 D-21 之前（「可去之处」是最后两个节点）→ 本条红，
## 红字直接说「可去之处在折叠线以下」。
func test_where_to_go_next_sits_above_the_fold() -> void:
	var pill_state := SkeletonGameState.new_game()
	((pill_state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 50
	((pill_state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[_a_pill_id()] = 1
	var cases := {
		"新游戏（空行囊）": SkeletonGameState.new_game(),
		"残血+一瓶药": pill_state,
		"行囊装下整个目录": _state_owning_the_whole_catalog(),
	}
	var names: Array = cases.keys()
	names.sort()
	var tops: Dictionary = {}
	for case_name in names:
		var screen := _mount(cases[case_name])
		var btn := _first_neighbor_button(screen)
		assert_not_null(btn, "前提：'%s' 那一屏得有「可去之处」按钮（清河镇的邻居竹林道）" % [case_name])
		if btn == null:
			continue
		var r := btn.get_global_rect()
		var fold := _fold_line(screen)
		var content_h: float = _box(screen).get_combined_minimum_size().y
		gut.p("[D-21] %s：「可去之处」首颗按钮 顶边 y=%.0f 底边 y=%.0f · 折叠线 y=%.0f · 内容最小高 %.0fpx"
			% [case_name, r.position.y, r.end.y, fold, content_h])
		assert_lt(r.position.y, fold,
			"'%s'：「可去之处」第一颗按钮的顶边 y=%.0f 落在折叠线 y=%.0f **以下** —— 玩家每一回合必做的那件事被埋在滚动区外面了（%%Box 的区块顺序把它排到了后面）"
				% [case_name, r.position.y, fold])
		assert_true(r.end.y <= fold,
			"'%s'：「可去之处」第一颗按钮的底边 y=%.0f 越过了折叠线 y=%.0f —— 按钮被裁掉一半，仍要滚动才点得全"
				% [case_name, r.end.y, fold])
		tops[String(case_name)] = r.position.y
	# **位置不随行囊漂移**：它上面只有固定高度的三行状态 + 一个标题，故三种行囊状态下顶边 y **同一个数**。
	# 这条比「都在折叠线以上」更强，也更像玩家真实感受到的东西——「去哪」永远在同一个地方，
	# 不必每屏重新找一遍。**它也是把可变长度区块全部压到下半段那个决定的可验证形式**：
	# 一旦有人把「行装」（0~25 个按钮）挪回上面，三个读数立刻分叉。
	var distinct: Dictionary = {}
	for k in tops:
		distinct[tops[k]] = true
	assert_eq(distinct.size(), 1,
		"三种行囊状态下「可去之处」的顶边 y 应当是同一个数（它上面只有固定高度的区块），得到 %s" % [tops])


## 目录里第一件 **hp-only** 消耗品 id（按 id 字典序）。X3 这组只量气血存量/浪费；mixed 的两维文案
## 由 `test_skeleton_main.test_full_hp_can_consume_a_mixed_pill_for_satiety` 单独守，避免两种模板互相污染前提。
func _a_pill_id() -> String:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if (d.item_type == LtItemDef.CONSUMABLE_TYPE
				and d.consume_effects.size() == 1 and d.consume_effects.has("hp")):
			return String(id)
	return ""


## The map is now the default information surface. Detailed balances remain available
## through the icon menu and accessibility tree, while the old header costs no pixels.
func test_the_map_owns_the_screen_instead_of_a_fixed_header() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var hud := screen.get_node("HudBar") as Control
	var map_view := screen.get_node("%MapViewport") as Control
	var panel := screen.get_node("%WorldMapPanel") as Control
	assert_true(hud.visible)
	assert_true(map_view.visible and map_view.clip_contents)
	assert_true(map_view.is_ancestor_of(panel))
	assert_true(map_view.get_global_rect().position.y >= hud.get_global_rect().end.y)
	assert_false(_scroll(screen).is_visible_in_tree(), "the menu drawer is closed on Map")
	assert_false((screen.get_node("%DayLabel") as Label).visible)
	assert_false((screen.get_node("%HereLabel") as Label).visible)


func _build_buttons(screen: SkeletonWorldScreen) -> Array:
	var out: Array = []
	var box := screen.get_node_or_null("%BuildBox") as Container
	if box == null:
		return out
	for c in box.get_children():
		if c is Button:
			out.append(c as Button)
	return out


## **X1 的验收核心**：三种行囊状态下，「武学」标题与第一排候选明确露出，余下候选可由
## 键盘/手柄焦点跟随抵达。地图成为可操作的图形投影后，强行把四颗长文案按钮都塞在折叠线以上
## 会反过来埋掉玩家每回合真正要做的「此地行动 → 选路」；这里守的是可发现性与可达性，不是像素堆叠。
##
## **三个场景与 D-21 那条门刻意同一组**（新游戏 / 残血带一瓶药 / 满目录），因为要守的正是
## 「**位置不随行囊漂移**」——满目录那一屏行装区有 25+ 颗按钮，武学区只要还排在它后面就必然出局。
##
## **变异钉**：把 `.tscn` 的三个 `Build*` 节点搬回 `LearnBox` 之后（= X1 之前的顺序）→ 本条红，
## 红字直接说「第 N 颗武学按钮在折叠线以下」，且满目录那一屏的读数会与新游戏那一屏分叉。
func test_switching_your_build_is_discoverable_and_focus_reachable() -> void:
	var pill_state := SkeletonGameState.new_game()
	((pill_state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 50
	((pill_state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[_a_pill_id()] = 1
	var cases := {
		"新游戏（空行囊）": SkeletonGameState.new_game(),
		"残血+一瓶药": pill_state,
		"行囊装下整个目录": _state_owning_the_whole_catalog(),
	}
	var names: Array = cases.keys()
	names.sort()
	var tops: Dictionary = {}
	for case_name in names:
		var screen := _mount(cases[case_name])
		screen.call("_set_active_tab", 1)
		_force_layout(screen)
		var fold := _fold_line(screen)
		var title := screen.get_node("%Box").get_node("BuildPage/BuildTitle") as Control
		var candidates := screen.get_node("%BuildBox") as Control
		var buttons: Array = _build_buttons(screen)
		assert_eq(buttons.size(), SkeletonGameState.BUILD_CHOICES.size(),
			"前提：'%s' 那一屏得有全部 %d 颗候选 build 按钮" % [case_name, SkeletonGameState.BUILD_CHOICES.size()])
		# **前提：排版真的排到位了**（见 `_force_layout` 那段 ⚠）。`%BuildBox` 是 HFlowContainer，
		# 只排一遍的话它的高是 0 —— 而**高度为 0 的容器永远在折叠线以上**，主判据会读着退化值报绿。
		assert_gt(candidates.get_global_rect().size.y, 0.0,
			"'%s'：%%BuildBox 的高是 0 —— 排版没排到位，下面那几条「在折叠线以上」的断言此刻毫无意义" % [case_name])
		gut.p("[X1] %s：「武学」标题顶边 y=%.0f · 候选区 y=%.0f..%.0f · 折叠线 y=%.0f · 内容最小高 %.0fpx"
			% [case_name, title.get_global_rect().position.y,
				(screen.get_node("%BuildBox") as Control).get_global_rect().position.y,
				(screen.get_node("%BuildBox") as Control).get_global_rect().end.y,
				fold, _box(screen).get_combined_minimum_size().y])
		assert_true(title.get_global_rect().end.y <= fold,
			"'%s'：「武学」这个标题的底边 y=%.0f 越过了折叠线 y=%.0f —— 玩家连「有这么一区」都不知道"
				% [case_name, title.get_global_rect().end.y, fold])
		for i in buttons.size():
			var r := (buttons[i] as Button).get_global_rect()
			assert_eq((buttons[i] as Button).focus_mode, Control.FOCUS_ALL,
				"'%s'：第 %d 颗武学按钮必须可由焦点导航抵达" % [case_name, i])
			if i == 0:
				assert_true(r.end.y <= fold,
					"'%s'：第一颗武学按钮底边 y=%.0f 落在折叠线 y=%.0f 以下 —— 玩家看不出这里可以换 build"
						% [case_name, r.end.y, fold])
		assert_true(_scroll(screen).follow_focus,
			"'%s'：折叠线下的武学候选依赖结构性的 focus-follow，不能让焦点跑出可视区" % [case_name])
		tops[String(case_name)] = title.get_global_rect().position.y
	# **位置不随行囊漂移**（同 D-21 那条门的第二段断言）：它上面只有固定高度的区块，
	# 故三种行囊状态下「武学」标题的顶边是**同一个数**。一旦有人把它挪回可变长度区之后，
	# 三个读数立刻分叉 —— 而那正是 X1 之前的实况（268 / 304 / 962）。
	var distinct: Dictionary = {}
	for k in tops:
		distinct[tops[k]] = true
	assert_eq(distinct.size(), 1,
		"三种行囊状态下「武学」标题的顶边 y 应当是同一个数（它上面只有固定高度的区块），得到 %s" % [tops])
	# **「够得到」不等于「读序对」——这条是第四颗变异钉逼出来的**（X1 §C-M4）：
	# 把三个 `Build*` 节点搬到 `%Box` 的**最顶上**（在天数气血、通缉、所在、可去之处全部之前），
	# 上面每一条断言**都是绿的**（顶边 y=4、三种行囊同值、整区在折叠线以上），
	# 而那一屏对玩家是坏的 —— 他第一眼读到的是「我练的是哪套武学」，不是「我还有多少血、今天第几天」。
	# **坐标门天然只会说「够不够得到」，方向要另一条断言来守**（同 D-21 立
	# `test_the_context_a_player_needs_comes_before_the_choice` 的理由：位置门单独立不住读序）。
	# 判据取**最小的那一条**：武学是「换一套家伙」，而「去哪」是每回合必做且唯一推进天数的动作 ——
	# 后者必须先被读到。**不写成「必须紧跟强敌」**：那是本棒的一个设计判断，不是可机械判定的性质，
	# 硬钉它等于把一次取舍伪装成一条定理（记 STATUS）。
	var order: Array = []
	for c in _box(_mount(SkeletonGameState.new_game())).get_children():
		order.append(String(c.name))
	var go: int = order.find("MapPage")
	var build: int = order.find("BuildPage")
	assert_gt(go, -1, "前提：清单里有「可去之处」的标题")
	assert_gt(build, go,
		"「武学」区（索引 %d）排到了「可去之处」（索引 %d）**前面** —— 够得到不等于读序对：玩家每回合必做、且唯一推进天数的那件事应当先被读到，换家伙是它的注脚"
			% [build, go])


## **它凭什么住在上半段**：这一区是**定长**的 —— 按钮数恒等于 `BUILD_CHOICES.size()`，
## 与行囊里有什么、玩到第几天无关。**这条不是上一条的重复，是上一条的许可证**：
## 上一条只说「今天它在折叠线以上」，本条说「它有资格一直在那里」。
## 哪天候选表变成随进度长出来的（例如按已学功法动态拼 build），本条当场红，
## 提醒的正是「那你得把它搬回下半段，否则可去之处会被顶掉」。
##
## **变异钉**：让 `SkeletonMain._build_choices` 只返回已解锁的那几套（= 随进度变长）→ 本条红。
func test_the_build_section_is_the_same_length_no_matter_what_is_in_the_bag() -> void:
	var pill_state := SkeletonGameState.new_game()
	((pill_state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[_a_pill_id()] = 1
	var learned_state := SkeletonGameState.new_game()
	for skill in SkeletonGameState.BUILD_UNLOCK_SKILL.values():
		if not String(skill).is_empty():
			((learned_state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["learned_skills"] as Array) \
				.append(String(skill))
	var cases := {
		"新游戏（空行囊）": SkeletonGameState.new_game(),
		"带一瓶药": pill_state,
		"四套武学全解锁": learned_state,
		"行囊装下整个目录": _state_owning_the_whole_catalog(),
	}
	var names: Array = cases.keys()
	names.sort()
	for case_name in names:
		var buttons: Array = _build_buttons(_mount(cases[case_name]))
		assert_eq(buttons.size(), SkeletonGameState.BUILD_CHOICES.size(),
			"'%s'：武学区长出了 %d 颗按钮，而候选表有 %d 套 —— 这一区一旦随进度变长，它就不再有资格待在折叠线以上（见 D-21 的分界判据）"
				% [case_name, buttons.size(), SkeletonGameState.BUILD_CHOICES.size()])


# ---------- X3：把「药要紧」这件事摆到屏上（2026-07-29）----------
#
# **由来**（`reports/x2_death_triage.md`）：同一个 seed 上的三策略分解把 21 次死亡拆成
# 「脚本不好 16 · 信息不够 3 · 内容太难 0 · 真的缺终局语义 2」——**16 条只差「用药纪律」这一件事**
# （那条脚本「不满血就吃」，把回血 30 的药灌进 1 点擦伤；换成「力竭必喝 / 重伤且不浪费才喝」就活满 60 天）。
# 而在此之前，游戏**唯一**提到药的地方是 D-13 那两句力竭文案 —— 也就是说它只在玩家
# **已经动不了**的那一屏才开口。本组把两个读数摆到玩家做决定的那一眼里：
#   · **还有几瓶**（服用按钮此前只有名字与回血量；X2 的观察面白名单把 `medicines` 记成「无 count」，
#     记的就是这个缺口）；
#   · **这一口浪费多少**（缺 1 血时开一瓶回 30 的药，浪费 29 —— 此前屏上完全看不出这是亏本买卖）。
#
# **⚠ 本组每一条的判据都是「不同的输入产出不同的话」，不是「按钮上有没有字」**
# （同 `test_the_neighbour_panel_separates_the_roads_a_player_actually_has` 那条纪律：
# 「按钮上多了一串字」不等于「玩家能据此做决定」）。故「印一个常数」「恒真」一律满足不了。


## 目录里第一件 hp-only 消耗品的 def（`_a_pill_id()` 的 def 版，两者同一口径 = 同一件东西）。
func _a_pill() -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var id := _a_pill_id()
	return null if not defs.has(id) else (defs[id] as LtItemDef)


## 「缺 `gap` 点血、身上有 `n` 瓶那种药」的 state。`gap` = 上限 − 当前血（0 = 满血）。
func _state_with_pills(gap: int, n: int) -> Dictionary:
	var state := SkeletonGameState.new_game()
	((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = (
		SkeletonGameState.player_hp_max(state) - gap)
	((state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[_a_pill_id()] = n
	return state


## 行装区里那颗「服用 …」按钮（三种文案 `consume_action`/`consume_waste`/`consume_full` 共用同一前缀）。
## 没有 → null（同 `_first_neighbor_button` 的兜底哲学：让断言带着自己的话判红）。
func _consume_button(screen: SkeletonWorldScreen) -> Button:
	var prefix := String(SkeletonBattleLog.UI["consume_action"]).split("%")[0]
	var box := screen.get_node_or_null("%EquipBox") as VBoxContainer
	if box == null:
		return null
	for c in box.get_children():
		if c is Button and (c as Button).text.begins_with(prefix):
			return c as Button
	return null


## 那一屏上服用按钮的文本（没有 → 空串）。
func _consume_text(state: Dictionary) -> String:
	var btn := _consume_button(_mount(state))
	return "" if btn == null else btn.text


## **变异钉 ①**：服用按钮不报存量（文案退回「服用 %s（回气血 %d）」）→ 本条红。
##
## **两层判据，少一层就能被失败值满足**：
##   ① 三个不同的存量必须在按钮上说出**三句互不相同**的话 —— 这一层**不依赖文案长什么样**，
##      「印一个常数」「把存量写死成 1」「压根不印」全都过不去；
##   ② 每一句还必须**恰好**等于拿真实存量格式化出来的那一串 —— 这一层挡住「印了个别的数」
##      （比如印成了行囊总件数、或印成了回血量）。
## 三格的缺口都恰等于回血量 → 这一口一点不浪费，把「浪费」那一档隔离到下一条去测。
func test_the_medicine_button_counts_the_bottles_you_actually_have() -> void:
	var pill := _a_pill()
	assert_not_null(pill, "前提：目录里有恢复品")
	if pill == null:
		return
	var heal := int(pill.consume_effects["hp"])
	var seen: Dictionary = {}
	for n in [1, 3, 12]:
		var text := _consume_text(_state_with_pills(heal, int(n)))
		assert_eq(text, String(SkeletonBattleLog.UI["consume_action"]) % [pill.display_name, int(n), heal],
			"存量 %d 瓶时的服用按钮文案不对" % [n])
		seen[text] = true
	assert_eq(seen.size(), 3,
		"1 / 3 / 12 瓶必须在按钮上说出三句**不同**的话，否则玩家仍然看不到自己有几瓶。得到 %s" % [seen.keys()])


## **变异钉 ②**：浪费提示失效（缺 1 血时不再提示浪费）→ 本条红。
##
## **差值形式**（比任何阈值都强）：每一格的期望浪费量都由 `回血量 − 缺口` **算出来**，不是抄字面量 ——
## 于是「恒印同一个数」「印回血量本身」「印 0」全部对不上，而 no-op（干脆不显示浪费）在前三格
## 连整串都对不上。**边界那两格反过来要求不显示浪费**：缺口 ≥ 回血量时这一口一点不亏，
## 这一半挡住「无条件挂一句浪费」—— 那个失败值同样能让前三格全绿。
func test_the_medicine_button_says_exactly_how_much_a_dose_would_waste() -> void:
	var pill := _a_pill()
	assert_not_null(pill, "前提：目录里有恢复品")
	if pill == null:
		return
	var heal := int(pill.consume_effects["hp"])
	assert_gt(heal, 2, "前提：回血量 > 2（否则下面几个缺口彼此分不开），得到 %d" % [heal])
	for gap in [1, 2, heal - 1]:
		assert_eq(_consume_text(_state_with_pills(int(gap), 1)),
			String(SkeletonBattleLog.UI["consume_waste"]) % [pill.display_name, 1, heal, heal - int(gap)],
			"缺 %d 点血时开一瓶回 %d 的药 = 浪费 %d，屏上必须说出来" % [gap, heal, heal - int(gap)])
	for gap in [heal, heal + 1]:
		assert_eq(_consume_text(_state_with_pills(int(gap), 1)),
			String(SkeletonBattleLog.UI["consume_action"]) % [pill.display_name, 1, heal],
			"缺 %d 点血 ≥ 回血量 %d → 这一口一点不浪费，不该挂浪费提示" % [gap, heal])


## **变异钉 ③**：把「会浪费」的按钮 `disabled` 掉 → 本条红。
##
## **这一条守的是「不替玩家做决定」，不是某个字符串**。缺 1 血时开一瓶回 30 的药在常态下是亏，
## 但在「身上只剩这一瓶、下一格匪患 30%」的局面下可能恰恰是对的 —— 屏的职责是让玩家**知道**代价，
## 不是替他把路封上。（那正是 X2 里 `greedy_near` 死法的镜像：那条脚本替自己定死了「不满血就吃」。）
##
## **三条断言构成一个连接式，每一种失败值至少踩到一条**：
##   ① 那颗按钮**确实被判成了浪费**（否则「压根没做浪费提示」也能让 ② 全绿）；
##   ② 它**不是 disabled 的**（这一条就是变异钉本身）；
##   ③ 满血那一档**确实是 disabled 的**（否则 ② 会被「这屏从不 disable 任何东西」满足）。
func test_a_wasteful_dose_stays_pressable_because_only_the_player_can_judge_it() -> void:
	var pill := _a_pill()
	assert_not_null(pill, "前提：目录里有恢复品")
	if pill == null:
		return
	var heal := int(pill.consume_effects["hp"])
	var btn := _consume_button(_mount(_state_with_pills(1, 2)))
	assert_not_null(btn, "前提：缺 1 血且身上有药 → 该有一颗服用按钮")
	if btn != null:
		assert_eq(btn.text,
			String(SkeletonBattleLog.UI["consume_waste"]) % [pill.display_name, 2, heal, heal - 1],
			"① 前提：屏确实把「缺 1 血开这一瓶」判成了浪费（不成立则 ② 什么也没守）")
		assert_false(btn.disabled,
			"② 会浪费的服用按钮**不得** disabled —— 那是替玩家做决定。得到 '%s'" % [btn.text])
	var full := _consume_button(_mount(_state_with_pills(0, 2)))
	assert_not_null(full, "满血时按钮仍在（不藏，只禁用）")
	if full != null:
		assert_true(full.disabled,
			"③ 对照：满血那一档才是真该 disabled 的 —— 没有这一条，② 会被「从不禁用任何按钮」满足")


## **气血那一行报得出伤药存量**（X3 的「提前告诉」那一半）。
##
## **为什么非得也放在这一行**：服用按钮住在下半段的行装区、**恒在折叠线以下**（D-21 的分界线），
## 玩家要滚动才看得到 —— 而它回答的是「现在要不要喝」。真正致命的那个决定是「要不要出这趟门」，
## 读的是折叠线以上的天数气血行；此前那一行对「身上还有没有药」一个字都不说。
##
## 三条判据，每一条都要求**不同的家底说不同的话**：
##   ① 第 0 天满血空行囊那一屏（玩家看见的第一屏，也是这条信息唯一还来得及起作用的时刻）明说没药；
##   ② 1 瓶与 4 瓶是两句不同的话，且各自等于拿真实瓶数格式化出来的那一串；
##   ③ **数的是瓶数不是品类数** —— 两种药各 3 瓶 = 6。这一格是专门造来把两个数分开的：
##      「每种一瓶」的 fixture 上 `瓶数 == 品类数`，于是把 `_cure_count()` 写成 `_consumables.size()`
##      也能全绿（本会清理过的「对照组里混进了另一个变量」的同型陷阱）。
func test_the_vitals_line_says_how_much_medicine_is_left() -> void:
	var fresh := _day_text(SkeletonGameState.new_game())
	gut.p("[X3] 新游戏第一屏的气血行 = '%s'" % [fresh])
	assert_true(fresh.ends_with(String(SkeletonBattleLog.UI["vitals_no_cure"])),
		"新游戏第一屏（满血 · 空行囊）就该说明身上一瓶药都没有，得到 '%s'" % [fresh])

	var texts: Dictionary = {}
	for n in [1, 4]:
		var t := _day_text(_state_with_pills(10, int(n)))
		assert_true(t.ends_with(String(SkeletonBattleLog.UI["vitals_cure"]) % [int(n)]),
			"身上 %d 瓶药时气血行须报出这个数，得到 '%s'" % [n, t])
		texts[t] = true
	assert_eq(texts.size(), 2, "1 瓶与 4 瓶必须是两句不同的话，得到 %s" % [texts.keys()])

	var mixed := SkeletonGameState.new_game()
	((mixed["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 50
	var owned: Dictionary = (mixed[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"]
	var kinds := 0
	var defs := SkeletonGameState.load_item_defs()
	for id in defs:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.CONSUMABLE_TYPE and not d.consume_effects.is_empty():
			owned[String(id)] = 3
			kinds += 1
	assert_gt(kinds, 1, "前提：目录里有不止一种恢复品（只有一种的话瓶数与品类数分不开），得到 %d" % [kinds])
	var mixed_text := _day_text(mixed)
	assert_true(mixed_text.ends_with(String(SkeletonBattleLog.UI["vitals_cure"]) % [kinds * 3]),
		"%d 种药各 3 瓶 = %d 瓶（不是 %d 个品类），得到 '%s'" % [kinds, kinds * 3, kinds, mixed_text])


## **死局那一屏不重复挂伤药读数**：`hp_dead_end` 里已经写死了「行囊无药」，再挂一句「无伤药」
## 是同一件事说两遍，而那一行恰恰是整屏**最长**的一行（`test_vitals_line_stays_a_single_line`
## 守的就是它的宽度余量）。**带正反对照**：力竭但**有药**那一档必须照常报出瓶数 ——
## 只钉「死局不挂」的话，「哪一屏都不挂」也能全绿。
func test_the_dead_end_line_does_not_say_no_medicine_twice() -> void:
	var dead := _floored(SkeletonGameState.new_game())          # 空行囊 + 上限折到底（X6：真死局）
	var dead_text := _day_text(dead)
	assert_true(dead_text.contains(String(SkeletonBattleLog.UI["hp_dead_end"])),
		"前提：空行囊 + 0 血 = 死局那一档，得到 '%s'" % [dead_text])
	assert_false(dead_text.contains(String(SkeletonBattleLog.UI["vitals_no_cure"])),
		"死局那句话里已经有「行囊无药」，不该再挂一句，得到 '%s'" % [dead_text])

	# 对照组：**有药 + 上限也折到底**（X6：还能起身时走的是 `hp_spent_rally`，那一档不是本条要对照的）。
	var spent := _floored(_state_with_pills(0, 2))
	var spent_text := _day_text(spent)
	assert_true(spent_text.contains(String(SkeletonBattleLog.UI["hp_spent"])),
		"前提：0 血 + 有药 + 起不来 = 「服药方可再行」那一档，得到 '%s'" % [spent_text])
	assert_true(spent_text.ends_with(String(SkeletonBattleLog.UI["vitals_cure"]) % [2]),
		"力竭但有药时仍须报出还剩几瓶（否则「死局不挂」会被「哪一屏都不挂」满足），得到 '%s'" % [spent_text])


# ---------- X6：气血归零的最小可逆占位语义（勉强起身）在屏上的那一半 ----------


func _rally_button(state: Dictionary) -> Button:
	return _mount(state).get_node("%Rally") as Button


## **常态：这颗按钮根本不在**（`visible = false`），故没倒下的每一屏布局逐值不变。
## **两条一起断言**：不可见 **且** `%Box` 的最小高与「可去之处」首颗按钮的坐标与 X6 之前同值 ——
## 后者由本文件既有的三条几何门实测（488 / 496 / y=68），这里只钉「隐藏节点不吃布局」这条前提。
func test_the_rally_button_is_absent_until_the_player_actually_goes_down() -> void:
	var alive := SkeletonGameState.new_game()
	assert_false(_rally_button(alive).visible, "满血那一屏不该摆一颗永远灰着的自伤按钮")
	var hidden_h: float = _box(_mount(alive)).get_combined_minimum_size().y
	assert_eq(hidden_h, NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING,
		("隐藏的 `%%Rally` 不得参与 VBox 的最小尺寸计算 —— 含清河烧饼真实目录行的"
			+ "中性基线为 %.0fpx，得到 %.0f")
			% [NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING, hidden_h])

	var down := _knocked_down(alive)
	assert_true(_rally_button(down).visible, "倒下那一屏它必须出现（否则玩家唯一能做的事看不见）")


## **按钮把价钱写全**：折损多少 + 含这次还剩几次。
## **明码标价是这颗按钮存在的全部理由** —— 自动扶起来也能满足「恢复到最低可行动状态」，
## 但那样代价就发生在玩家看不见的地方。
##
## **差值形式的可读性钉**：第一次倒下与第二次倒下必须说**两句不同的话**（剩余次数在减少）。
## 少了这一条，「无条件写死一句『尚可起身 4 次』」也能全绿 —— 而那正是在骗玩家。
func test_the_rally_button_prints_the_price_and_how_many_are_left() -> void:
	var first := _knocked_down(SkeletonGameState.new_game())
	var first_text := _rally_button(first).text
	gut.p("[X6] 第一次倒下时的起身按钮 = '%s'" % [first_text])
	assert_eq(first_text, String(SkeletonBattleLog.UI["rally_action"]) % [
		SkeletonGameState.COLLAPSE_HP_MAX_COST, SkeletonGameState.rallies_left(first)],
		"按钮文案须由 GameState 的常量与读数拼出来（屏不自己编价钱）")
	assert_false(_rally_button(first).disabled, "还起得来时按钮必须真能按")

	var second := _knocked_down(SkeletonGameState.rally(first))
	var second_text := _rally_button(second).text
	assert_ne(second_text, first_text,
		"起过一次之后按钮必须改口（剩余次数少了一次）—— 两次说同一句话 = 那个数是写死的，'%s'" % [second_text])


## **折到底那一档：按钮仍在、但 disabled 且改口**（同未解锁 build / 满血服药的既定处理）。
## **正反对照**：还起得来那一档必须是可按的 —— 只钉「折到底 disabled」的话，
## 「一律 disabled」也能全绿，而那会把这层占位语义整条变成装饰。
##
## **⚠ 只有直接读 `disabled` 的断言拦得住这一类退化**（X3 实测的覆盖边界，STATUS 有记）：
## `pressed.emit()` 不理会 `disabled`，故所有走信号的 e2e 用例在该变异下逐条全绿。
func test_the_rally_button_stays_visible_but_dead_once_the_cap_hits_the_floor() -> void:
	var floored := _floored(SkeletonGameState.new_game())
	var btn := _rally_button(floored)
	assert_true(btn.visible, "折到底时按钮仍摆在那里 —— 玩家要知道这条路存在过")
	assert_true(btn.disabled, "折到底时它必须按不动（能按 = 无限次的第二条命）")
	assert_eq(btn.text, String(SkeletonBattleLog.UI["rally_floored"]),
		"折到底时要说清为什么按不动，得到 '%s'" % [btn.text])
	assert_false(_rally_button(_knocked_down(SkeletonGameState.new_game())).disabled,
		"对照：还起得来那一档必须可按（否则「一律 disabled」也能满足上面那条）")

	# **这层语义的真正边界：折到底之后再归零，屏上必须同时说清两件事** ——
	# ① 为什么起不来了（那颗 disabled 按钮，上面已断言）；
	# ② **这一局到此为止**（无药那一档：死局文案 + `%Back` 指出重开的入口在哪）。
	# 少了 ②，玩家会盯着一颗灰按钮猜自己是不是还有别的办法 —— 那是把边界留在未定义状态。
	var screen := _mount(floored)
	assert_true((screen.get_node("%DayLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["hp_dead_end"])),
		"折到底 + 无药 = 真死局，气血行必须明说这一局到此为止")
	assert_eq((screen.get_node("%Back") as Button).tooltip_text, String(SkeletonBattleLog.UI["back_dead_end"]),
		"死局那一屏的退出口要写明重开的入口在菜单（那颗灰按钮只说「起不来了」，不说该去哪）")

	# **对照：折到底但**有药**时，这一局并没有结束** —— 屏不该说「死局」（那会是假话），
	# 但仍要用那颗灰按钮说清「起不来了」。两个读数各管一件事，互不替代。
	var floored_with_pill := _floored(_state_with_pills(0, 1))
	var pill_screen := _mount(floored_with_pill)
	assert_false((pill_screen.get_node("%DayLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["hp_dead_end"])),
		"折到底但有药 ≠ 死局（说成死局 = 假话，玩家会去按重开而其实他还能玩）")
	assert_true((pill_screen.get_node("%Rally") as Button).disabled,
		"但那颗按钮仍然是灰的（有药不会让上限折得动）")


## **四档力竭文案互不相同，且各自出现在对的那一档**（X6 把 D-13 的两档拆成四档）。
##
## **为什么这条非有不可**：X6 之前「0 血 + 空行囊」就被说成「此局已成死局，只能重开一局」，
## 而 X6 之后那一档还有一条明码标价的出路 —— **不改的话屏会说假话，而且是会让玩家关掉游戏的那种**。
## 四份 fixture 只在两个自变量上不同（有没有药 × 起不起得来），故差异只可能来自这两条判据。
func test_the_four_tiers_of_being_down_each_say_their_own_thing() -> void:
	var cases := {
		"hp_spent_rally": _knocked_down(_state_with_pills(0, 2)),          # 有药 + 还能起身
		"hp_spent_rally_only": _knocked_down(SkeletonGameState.new_game()),# 无药 + 还能起身
		"hp_spent": _floored(_state_with_pills(0, 2)),                     # 有药 + 起不来
		"hp_dead_end": _floored(SkeletonGameState.new_game()),             # 无药 + 起不来 = 真死局
	}
	var seen: Dictionary = {}
	var keys: Array = cases.keys()
	keys.sort()
	for key in keys:
		var text := _day_text(cases[key])
		gut.p("[X6] %s → '%s'" % [key, text])
		assert_true(text.contains(String(SkeletonBattleLog.UI[key])),
			"这一档该挂 `%s`，得到 '%s'" % [key, text])
		for other in keys:
			if String(other) == String(key):
				continue
			assert_false(text.contains(String(SkeletonBattleLog.UI[other])),
				"'%s' 那一档不该同时挂上 `%s` 的话" % [key, other])
		seen[text] = true
	assert_eq(seen.size(), keys.size(),
		"四档必须是四句**不同**的话（塌成同一句 = 上面每条断言互相满足），得到 %s" % [seen.keys()])


## **旧伤读数出现在气血行上**（「主动归零在账面上亏在哪」的那个量）。
## **差值形式**：起身一次与两次必须是两个不同的数，且恰好差一份折损 —— 挡住「印一个写死的数」。
## **没折损过就整格不挂**：新游戏那一屏不该出现恒为 0 的读数。
func test_the_vitals_line_prints_what_standing_up_has_cost_so_far() -> void:
	var fresh := _day_text(SkeletonGameState.new_game())
	assert_false(fresh.contains("旧伤"),
		"没折损过的那一屏不该出现旧伤读数（恒为 0 的格子是噪音），得到 '%s'" % [fresh])

	var once := SkeletonGameState.rally(_knocked_down(SkeletonGameState.new_game()))
	var twice := SkeletonGameState.rally(_knocked_down(once))
	var t1 := _day_text(once)
	var t2 := _day_text(twice)
	gut.p("[X6] 起身一次 = '%s'；两次 = '%s'" % [t1, t2])
	assert_true(t1.contains(String(SkeletonBattleLog.UI["vitals_scar"]) % [
		SkeletonGameState.COLLAPSE_HP_MAX_COST]), "起身一次须报出一份旧伤，得到 '%s'" % [t1])
	assert_true(t2.contains(String(SkeletonBattleLog.UI["vitals_scar"]) % [
		2 * SkeletonGameState.COLLAPSE_HP_MAX_COST]), "起身两次须报出两份旧伤，得到 '%s'" % [t2])
	assert_ne(t1, t2, "两次的读数必须不同（相同 = 那个数是写死的）")


# ---------- Z4：行装按钮必须在按下之前说出「这一步会把我的数字变成什么」 ----------
#
# **病灶（Z1 §五第 3 条）**：世界屏此前只写「配上 老铁剑（主手）」——玩家看不见「攻 +8 / 速 −1」。
# Z1 量到那把剑值 1.75pp，并点名三个杠杆：物品数值、伤害公式的属性权重、以及**屏根本不显示 stat_mods**。
# 前两个都要动平衡，第三个不用；而**第三个是前两个的前提**：数值改大了而屏上仍不显示，玩家依旧在盲拍。
#
# **本组的判据是「差值」，不是「有没有那串字」**：屏上那个数是一句对玩家的**承诺**
# （「装上去就会变成 32」）。故每一条都拿**真装配路径**（`SkeletonMain.menu_battle_setup` →
# `SkeletonWorldEncounter.assemble` → `LtBuildAssembler.augment` → `EncounterSetup.from_dict`）
# 算出「真装上去之后到底是几」，再要求屏上那一串**逐字符**等于它。
# **测试里一个属性字面量都没有** —— 期望值全部从真实结算路径现算，故「把展示侧改成硬编码/近似」
# 无处可藏（变异钉见各条注释）。


## 目录里**不带词条**（`grant_status_ids` 为空）的可装备物品，按槽分组、组内按 id 字典序。
##
## **差值门只用这一类**：不带词条 → 按钮末尾那一截**只有属性**，可以整串对拍。
## 词条那半边（`stat_extra`）由 `test_the_preview_admits_the_perk_channel_it_cannot_name` 单独守 ——
## 两件事混在一格里，任一边坏了都会被另一边的噪音盖住。
func _plain_items_by_slot() -> Dictionary:
	var out: Dictionary = {}
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if not LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			continue
		if not (d.grant_status_ids as Array).is_empty():
			continue
		if (d.stat_mods as Dictionary).is_empty():
			continue
		if not out.has(d.equip_slot):
			out[d.equip_slot] = []
		(out[d.equip_slot] as Array).append(d)
	return out


## 玩家**真进这场仗时**的那份 `character`（走运行时同一条装配路径，不手搓、不自己调 augment）。
## 用 `menu_battle_setup` 而不是世界遭遇：它的模板是固定的 `MENU_ENCOUNTER`，不经触发器解析，
## 故这道门不随「哪一格挂了哪个遭遇」漂移；三条装配入口吃的是同一个 `assemble → augment`。
## 返回整份 character（`stats` + `statuses`）而不是只有 `stats`：**V2 的词条那条通道就住在 `statuses` 里**，
## 只取 `stats` 会让「屏承诺的词条 = 真授予的词条」这条性质无从对拍。
func _player_in_the_fight(state: Dictionary) -> Dictionary:
	var setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, SkeletonGameState.load_item_defs())
	assert_not_null(setup, "前提：这份 state 装配得出一场仗（装配失败则本条什么也没测）")
	if setup == null:
		return {}
	for u in (setup.to_dict()["units"] as Array):
		var unit: Dictionary = u
		if String(unit["side"]) == "player":
			return unit["character"] as Dictionary
	assert_true(false, "前提：模板里有玩家侧单位")
	return {}


## 上面那份 character 里的四维（几条只关心属性的断言仍用它）。
func _stats_in_the_fight(state: Dictionary) -> Dictionary:
	return _player_in_the_fight(state).get("stats", {})


## 上面那份 character 里的**词条 id 集合**（`statuses` 是 `[{status_id, stacks, duration, source}]`，
## 形状权威 = `LtBuildAssembler._merge_status` / core `StatusEffect`）。
## **只取 id、不看层数**：产品侧也只比 id 集合，理由写在 `SkeletonMain._projection_diff` 的注释里。
func _perks_in_the_fight(state: Dictionary) -> Array:
	var out: Array = []
	for e in (_player_in_the_fight(state).get("statuses", []) as Array):
		var sid := String((e as Dictionary).get("status_id", ""))
		if not sid.is_empty() and not out.has(sid):
			out.append(sid)
	return out


## **真的把它装上去**（走 `LtLootLedger.equip` + `Reducer.apply`，与按下那颗按钮之后 Main 做的事逐行相同）。
func _really_equip(state: Dictionary, item_id: String) -> Dictionary:
	var item: LtItemDef = SkeletonGameState.load_item_defs()[item_id]
	var deltas: Variant = LtLootLedger.equip(state, item, item.equip_slot)
	assert_true(deltas is Array and not (deltas as Array).is_empty(),
		"前提：这一步真的会改 inventory（%s）" % [item_id])
	var next: Variant = Reducer.apply(state, deltas as Array)
	assert_true(next is Dictionary, "前提：Reducer 收下了这批 delta")
	return next if next is Dictionary else state


## **真的把它卸下来**（走 `LtLootLedger.unequip` + `Reducer.apply`）。
func _really_unequip(state: Dictionary, slot: String) -> Dictionary:
	var deltas: Variant = LtLootLedger.unequip(state, slot)
	assert_true(deltas is Array and not (deltas as Array).is_empty(),
		"前提：这一步真的会腾空槽 %s" % [slot])
	var next: Variant = Reducer.apply(state, deltas as Array)
	assert_true(next is Dictionary, "前提：Reducer 收下了这批 delta")
	return next if next is Dictionary else state


## 两份「真进战斗时的四维」→ 屏上那一截**应该**长什么样（按 `LtItemDef.STAT_MOD_KEYS` 序）。
## **这是本组全部期望值的唯一来源**：它只读真实结算路径的两个读数并相减，不含任何属性字面量。
func _expected_preview(before: Dictionary, after: Dictionary) -> String:
	return _expected_full_preview(before, after, [], [])


## 同上，**再把词条那两截接上**（V2）：`before_perks`/`after_perks` = 真装配路径给的两份 status id 列表。
## 词条名从 `SkeletonGameState.load_status_names()` 查 —— 与产品同一个 loader，故这一格**不是**在验名字
## 对不对（那是 `test_game_state` 那道 drift 门的活儿，它拿 `BattleAssembler.load_libs()` 这条独立路径对拍），
## 本函数验的是**哪几条词条被写上按钮**：集合与顺序都得对得上真装配算出来的差。
func _expected_full_preview(before: Dictionary, after: Dictionary,
		before_perks: Array, after_perks: Array) -> String:
	var parts: PackedStringArray = []
	for k in LtItemDef.STAT_MOD_KEYS:
		var key := String(k)
		var b := int(before.get(key, 0))
		var a := int(after.get(key, 0))
		if a != b:
			parts.append(String(SkeletonBattleLog.UI["stat_change"]) % [
				String(SkeletonBattleLog.STAT_TEXT[key]), b, a])
	var gained := _perk_diff_names(after_perks, before_perks)
	var lost := _perk_diff_names(before_perks, after_perks)
	if not gained.is_empty() and not lost.is_empty():
		parts.append(String(SkeletonBattleLog.UI["stat_perk_swapped"]) % [lost, gained])
	elif not gained.is_empty():
		parts.append(String(SkeletonBattleLog.UI["stat_perk_gained"]) % [gained])
	elif not lost.is_empty():
		parts.append(String(SkeletonBattleLog.UI["stat_perk_lost"]) % [lost])
	if parts.is_empty():
		return String(SkeletonBattleLog.UI["stat_unchanged"])
	return String(SkeletonBattleLog.UI["stat_preview"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]


## `mine` 里有、`theirs` 里没有的那几条词条 → 「破釜、慧眼（识破罩门）」（空串 = 一条都没有）。
func _perk_diff_names(mine: Array, theirs: Array) -> String:
	var names := SkeletonGameState.load_status_names()
	var got: PackedStringArray = []
	for sid in mine:
		if theirs.has(sid):
			continue
		got.append(String(names.get(String(sid), String(sid))))
	return String(SkeletonBattleLog.UI["loot_sep"]).join(got)


## 一份 state 装出来的行装区里，前缀匹配的那颗按钮（「配上 …」/「卸下 …」）。
func _equip_area_button(state: Dictionary, prefix: String) -> Button:
	var box := _mount(state).get_node_or_null("%EquipBox") as VBoxContainer
	if box == null:
		return null
	for c in box.get_children():
		if c is Button and (c as Button).text.begins_with(prefix):
			return c as Button
	return null


## **V2：「配上」按钮上不再有槽名**（槽名收进了组标题，见 `SkeletonBattleLog.UI["equip_action"]`）。
func _equip_prefix(item: LtItemDef) -> String:
	return String(SkeletonBattleLog.UI["equip_action"]) % [item.display_name]


func _unequip_prefix(item: LtItemDef) -> String:
	return String(SkeletonBattleLog.UI["unequip_action"]) % [
		item.display_name, String(SkeletonBattleLog.EQUIP_SLOT_TEXT[item.equip_slot])]


## 一份新游戏 state，行囊里按 id 放进这几件（不装备）。
func _state_carrying(ids: Array) -> Dictionary:
	var state := SkeletonGameState.new_game()
	var owned: Dictionary = (state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"]
	for id in ids:
		owned[String(id)] = 1
	return state


## **出口判据 —— 屏上写的属性变化，必须等于真装上去之后 `augment` 算出来的变化。**
##
## **两个场景，第二个才是本条真正的牙**：
##   ① **空槽新配上**（Z1 那一刻：第 0 天搜完清河镇，主手空着、行囊里一把老铁剑）；
##   ② **同槽换一件**（主手已经挂着另一把）—— 这一格是「照抄 `stat_mods` 就够了」这个想法的坟墓：
##      换装的账面是**净差**，写这件物品自己的「+8」在这一刻是**假话**。
##
## **变异钉**：把展示侧的数字改成硬编码 / 近似 / 直接抄 `item.stat_mods` -> 本条红，
## 红字说的是「屏在骗人」，不是「某个数字变了」。
func test_the_equip_button_promises_exactly_what_the_fight_will_get() -> void:
	var by_slot := _plain_items_by_slot()
	var slot := ""
	for s in LtInventory.EQUIP_SLOTS:
		if by_slot.has(s) and (by_slot[s] as Array).size() >= 2:
			slot = String(s)
			break
	assert_ne(slot, "", "前提：目录里某个槽有 2 件以上不带词条的装备（否则换装那一格没法造）")
	if slot == "":
		return
	var a: LtItemDef = (by_slot[slot] as Array)[0]
	var b: LtItemDef = (by_slot[slot] as Array)[1]

	# 场景一：空槽新配上。
	var bare := _state_carrying([b.id])
	var btn := _equip_area_button(bare, _equip_prefix(b))
	assert_not_null(btn, "前提：行囊里那件东西出得来一颗「配上」按钮")
	if btn == null:
		return
	var want_bare := _expected_preview(_stats_in_the_fight(bare),
		_stats_in_the_fight(_really_equip(bare, b.id)))
	gut.p("[Z4] 空槽新配上：'%s'" % [btn.text])
	assert_eq(btn.text, _equip_prefix(b) + want_bare,
		"「配上」按钮承诺的属性变化，必须逐字等于真装上去之后 augment 算出来的变化 —— 不等 = **屏在骗人**")

	# 场景二：同槽换一件（a 在身上，b 在包里）。
	var swap := _really_equip(_state_carrying([a.id, b.id]), a.id)
	var swap_btn := _equip_area_button(swap, _equip_prefix(b))
	assert_not_null(swap_btn, "前提：换装那一屏也有「配上 %s」按钮" % [b.display_name])
	if swap_btn == null:
		return
	var want_swap := _expected_preview(_stats_in_the_fight(swap),
		_stats_in_the_fight(_really_equip(swap, b.id)))
	gut.p("[Z4] 同槽换一件（身上 %s 换成 %s）：'%s'" % [a.display_name, b.display_name, swap_btn.text])
	assert_eq(swap_btn.text, _equip_prefix(b) + want_swap,
		"换装按钮承诺的是**净差**，必须逐字等于真换上去之后 augment 算出来的变化 —— 不等 = **屏在骗人**")

	# **两个场景必须说出两句不同的话**：否则「无视身上穿的、恒印这件物品自己的 stat_mods」
	# 也能让上面两条全绿 —— 那正是本条要杀死的那个失败值。
	assert_ne(btn.text, swap_btn.text,
		"空槽配上与同槽换装必须给出**不同**的读数（相同 = 展示侧在照抄物品自己的 stat_mods，没看身上穿的）")


## **卸下那一半也要说出代价**（对称条：只做「配上」会让「要不要脱掉这件换个轻的」仍然是盲拍）。
## 期望值同样从真实结算路径现算，零字面量。
func test_the_unequip_button_says_exactly_what_taking_it_off_costs() -> void:
	var by_slot := _plain_items_by_slot()
	var slot := ""
	for s in LtInventory.EQUIP_SLOTS:
		if by_slot.has(s) and not (by_slot[s] as Array).is_empty():
			slot = String(s)
			break
	assert_ne(slot, "", "前提：目录里至少有一件不带词条的装备")
	if slot == "":
		return
	var item: LtItemDef = (by_slot[slot] as Array)[0]
	var worn := _really_equip(_state_carrying([item.id]), item.id)
	var btn := _equip_area_button(worn, _unequip_prefix(item))
	assert_not_null(btn, "前提：穿着它的那一屏有「卸下」按钮")
	if btn == null:
		return
	var want := _expected_preview(_stats_in_the_fight(worn),
		_stats_in_the_fight(_really_unequip(worn, slot)))
	gut.p("[Z4] 卸下：'%s'" % [btn.text])
	assert_eq(btn.text, _unequip_prefix(item) + want,
		"「卸下」按钮承诺的属性变化，必须逐字等于真脱下来之后 augment 算出来的变化 —— 不等 = **屏在骗人**")


## **变异钉（X3 那条原则的守卫）：把「属性更差的」装备按钮 disabled 掉 -> 本条红。**
##
## **这一条守的不是某个字符串，是「屏的职责是让他知道代价，判断留给他」。**
## 「攻 38 变 32 · 速 15 变 13」在常态下当然是亏，但「速 −1 在某些局面是对的」——
## 玩家可能正要换掉一件带反噬词条的主手、可能在为某条 build 凑属性。替他把路封上，
## 就是 X2 里 `greedy_near` 死法的镜像（那条脚本替自己定死了「不满血就吃」，21 次死亡里 16 次栽在这）。
##
## **三条断言构成连接式，每一种失败值至少踩到一条**：
##   ① 这一步**确实每一项都不更好、且至少一项更差**（否则「压根没有更差的候选」也能让 ② 空转全绿）；
##   ② 那颗按钮**不是 disabled 的**（这一条就是变异钉本身）；
##   ③ 同一屏上**确实存在**别的 disabled 按钮（尚未到格的强敌）—— 否则 ② 会被
##      「这一屏从不 disable 任何东西」满足，而那是另一个 bug，不是本条要证的性质。
func test_a_strictly_worse_swap_stays_pressable_because_only_the_player_can_judge_it() -> void:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	var worn: LtItemDef = null
	var worse: LtItemDef = null
	for wid in ids:
		var w: LtItemDef = defs[wid]
		if not LtItemDef.EQUIPPABLE_TYPES.has(w.item_type):
			continue
		for cid in ids:
			var c: LtItemDef = defs[cid]
			if String(cid) == String(wid) or c.equip_slot != w.equip_slot:
				continue
			if not LtItemDef.EQUIPPABLE_TYPES.has(c.item_type):
				continue
			if not (c.grant_status_ids as Array).is_empty():
				continue
			# 「每一项都不更好」= 对每个属性键，候选给的增量都不大于在身上那件，且至少有一项严格更小。
			var any_worse := false
			var all_le := true
			for k in LtItemDef.STAT_MOD_KEYS:
				var dw := int((w.stat_mods as Dictionary).get(String(k), 0))
				var dc := int((c.stat_mods as Dictionary).get(String(k), 0))
				if dc > dw:
					all_le = false
				elif dc < dw:
					any_worse = true
			if all_le and any_worse:
				worn = w
				worse = c
				break
		if worn != null:
			break
	assert_not_null(worn, "前提：目录里找得出一对同槽装备，换过去每一项都不更好（否则本条没在测东西）")
	if worn == null or worse == null:
		return

	var state := _really_equip(_state_carrying([worn.id, worse.id]), worn.id)
	var screen := _mount(state)
	var box := screen.get_node("%EquipBox") as VBoxContainer
	var btn: Button = null
	for c in box.get_children():
		if c is Button and (c as Button).text.begins_with(_equip_prefix(worse)):
			btn = c as Button
	assert_not_null(btn, "前提：那颗「配上 %s」按钮在屏上" % [worse.display_name])
	if btn == null:
		return
	gut.p("[Z4] 严格更差的一步：'%s'（身上是 %s）" % [btn.text, worn.display_name])

	# ① 屏确实把它画成了「更差」——每一条变差的属性都写在了按钮上，且没有任何一项变好。
	var before := _stats_in_the_fight(state)
	var after := _stats_in_the_fight(_really_equip(state, worse.id))
	var went_down := 0
	var went_up := 0
	for k in LtItemDef.STAT_MOD_KEYS:
		var key := String(k)
		var nm := String(SkeletonBattleLog.STAT_TEXT[key])
		var b := int(before.get(key, 0))
		var a := int(after.get(key, 0))
		if a < b:
			went_down += 1
			assert_true(btn.text.contains(String(SkeletonBattleLog.UI["stat_change"]) % [nm, b, a]),
				"① 变差的那一项（%s %d 变 %d）必须写在按钮上，得到 '%s'" % [nm, b, a, btn.text])
		elif a > b:
			went_up += 1
	assert_gt(went_down, 0, "① 前提：这一步真的有属性变差（否则 ② 什么也没守）")
	assert_eq(went_up, 0, "① 前提：这一步没有任何一项变好（fixture 挑错了，②③ 就不是在守这条原则）")

	# ② 变异钉本身。
	assert_false(btn.disabled,
		"② **属性更差的装备按钮不得 disabled** —— 那是替玩家做决定（X3 立的原则）。得到 '%s'" % [btn.text])
	for c in box.get_children():
		if c is Button and ((c as Button).text.begins_with(
				String(SkeletonBattleLog.UI["equip_action"]).split("%")[0])
				or (c as Button).text.begins_with(
					String(SkeletonBattleLog.UI["unequip_action"]).split("%")[0])):
			assert_false((c as Button).disabled,
				"② 行装区的「配上/卸下」一颗都不许 disabled（会浪费的「服用」尚且照样可按），得到 '%s'"
					% [(c as Button).text])

	# ③ 对照：同一屏上确实有别的按钮是 disabled 的（尚未站到强敌所在格），故 ② 不是被
	# 「从不禁用」满足的。R10-08 起锁定武学的查看入口刻意始终可按，门限落在 modal Apply 上。
	assert_true((screen.get_node("%BossFight") as Button).disabled,
		"③ 对照组：这一屏本来就有 disabled 的「挑战」按钮 —— 没有这一条，② 会被「从不禁用任何按钮」满足")


## **变异钉：只报喜不报忧（把负项藏掉 / 只列变好的那几项）-> 本条红。**
##
## **为什么它要单独成一条**：上面那条差值门是**整串对拍**，藏掉负项当然也会红 ——
## 但它的红字说的是「屏在骗人」，而这一条要让红字直接说出**骗在哪**：
## 一件带代价的装备，代价那一半被吞了。这正是「屏看起来在守、但给不出信号」那个老毛病的解药。
##
## 挑的是目录里**同时有正项和负项**的那件（背水残剑 攻 +16 / 防 −8 / 闪 −4 那一类，
## 而它们恰是 loot_lab build 宪法要求的「不做无代价的 epic」的产物 —— 也就是说这类装备**只会更多**）。
func test_the_preview_never_hides_the_bad_half() -> void:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	var mixed: LtItemDef = null
	for id in ids:
		var d: LtItemDef = defs[id]
		if not LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			continue
		var pos := false
		var neg := false
		for k in LtItemDef.STAT_MOD_KEYS:
			var v := int((d.stat_mods as Dictionary).get(String(k), 0))
			if v > 0:
				pos = true
			elif v < 0:
				neg = true
		if pos and neg:
			mixed = d
			break
	assert_not_null(mixed, "前提：目录里有既给好处又收代价的装备（loot_lab build 宪法要求 rare 以上必须如此）")
	if mixed == null:
		return

	var state := _state_carrying([mixed.id])
	var btn := _equip_area_button(state, _equip_prefix(mixed))
	assert_not_null(btn, "前提：那件东西出得来一颗「配上」按钮")
	if btn == null:
		return
	var before := _stats_in_the_fight(state)
	var after := _stats_in_the_fight(_really_equip(state, mixed.id))
	gut.p("[Z4] 有代价的装备：'%s'" % [btn.text])
	var worse_shown := 0
	for k in LtItemDef.STAT_MOD_KEYS:
		var key := String(k)
		var b := int(before.get(key, 0))
		var a := int(after.get(key, 0))
		if a >= b:
			continue
		worse_shown += 1
		assert_true(btn.text.contains(String(SkeletonBattleLog.UI["stat_change"]) % [
			String(SkeletonBattleLog.STAT_TEXT[key]), b, a]),
			"**代价那一半被吞了**：配上「%s」会让 %s 从 %d 掉到 %d，按钮上却没有这句话 —— 得到 '%s'"
				% [mixed.display_name, String(SkeletonBattleLog.STAT_TEXT[key]), b, a, btn.text])
	assert_gt(worse_shown, 0, "前提：这一步真的有属性变差（fixture 挑错了）")


# ---------- V2：词条那条通道要说得出它**是什么** ----------
#
# **病灶**：Z4 的按钮只说得出「另附词条 1」。而 W2 拿 400 seed × 两窗口逐件对拍量出来，
# 词条那条通道的中位值是 **−13.25pp 力竭率**（12/13 件 ≥5pp、最大 −27.25pp），
# 而屏上写着的 `attack` 那一维只值 **−0.75pp（+8）/ −3.25pp（+16）** —— 大一个量级的那条通道
# 在按钮上是一个数字「1」，小的那条占了整行字。「1」说不出「破釜」与「避雷罡气」的区别
# （后者在竹林道 400/400 场终局 hp 逐位相同 = 那一格值 0）。
#
# **本组的判据仍是「差值」，不是「有没有那串字」**（同 Z4 那组）：期望值全部由**真装配路径**
# （`menu_battle_setup → assemble → augment → EncounterSetup.from_dict`）的 `character.statuses`
# 现算，测试里一个 `status.*` 字面量、一个中文词条名都没有。


## 目录里带词条的可装备物品（按 id 字典序）。
func _perk_items() -> Array:
	var out: Array = []
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if LtItemDef.EQUIPPABLE_TYPES.has(d.item_type) and not (d.grant_status_ids as Array).is_empty():
			out.append(d)
	return out


## **出口判据 —— 屏上写的词条，必须等于真装上去之后 `augment` 实际授予的那几条 status。**
##
## **逐件扫全部带词条的装备**（不是挑一件）：13 件挂着 8 条不同的词条，其中三条的中文名带括号
## （「慧眼（识破罩门）」「金刚不坏（罩门畏雷）」），而 `%s` 拼串这种写法最容易在某一件上崩。
## **断言的是整串逐字符相等**（属性那几截 + 词条那一截一起），故「多印一条」「漏印一条」「印错名字」
## 「把属性那半边挤掉」四种坏法都落在同一条红字上。
##
## **变异钉**：把展示侧的词条改成硬编码、或改成照抄 `item.grant_status_ids`（不看身上已经有什么）→ 本条红。
func test_the_equip_button_names_exactly_the_perks_the_fight_will_grant() -> void:
	var perky := _perk_items()
	assert_gt(perky.size(), 1, "前提：目录里有不止一件带词条的装备（否则这道门只扫到一格）")
	var ids: Array = []
	for d in perky:
		ids.append((d as LtItemDef).id)
	# **一屏装下全部带词条的装备**：每一件的预览各自相对「什么都没穿」这同一个基线算，
	# 故一次 mount 就能逐件对拍（而不是 13 次 mount）。
	var bag := _state_carrying(ids)
	var screen := _mount(bag)
	var box := screen.get_node("%EquipBox") as VBoxContainer
	var before_stats := _stats_in_the_fight(bag)
	var before_perks := _perks_in_the_fight(bag)
	for d in perky:
		var item: LtItemDef = d
		var prefix := _equip_prefix(item)
		var btn: Button = null
		for c in box.get_children():
			if c is Button and (c as Button).text.begins_with(prefix):
				btn = c as Button
		assert_not_null(btn, "前提：「%s」出得来一颗「配上」按钮" % [item.display_name])
		if btn == null:
			continue
		var worn := _really_equip(bag, item.id)
		var want := prefix + _expected_full_preview(before_stats, _stats_in_the_fight(worn),
			before_perks, _perks_in_the_fight(worn))
		gut.p("[V2] %s" % [btn.text])
		assert_eq(btn.text, want,
			"「配上」按钮写的词条，必须逐字等于真装上去之后 augment 实际授予的那几条 —— "
			+ "多一条 = **屏在骗人**，少一条 = **屏漏报了一条玩家会得到的东西**。得到 '%s'" % [btn.text])

	# **对照：不带词条的那件按钮上一个词条字都不许有**（否则「无条件挂一句」也能让上面全绿）。
	var by_slot := _plain_items_by_slot()
	var plain: LtItemDef = null
	for s in LtInventory.EQUIP_SLOTS:
		if by_slot.has(s) and not (by_slot[s] as Array).is_empty():
			plain = (by_slot[s] as Array)[0]
			break
	assert_not_null(plain, "前提：目录里也有不带词条的装备（对照组）")
	if plain != null:
		var plain_btn := _equip_area_button(_state_carrying([plain.id]), _equip_prefix(plain))
		assert_not_null(plain_btn, "前提：对照组那颗按钮在屏上")
		if plain_btn != null:
			assert_false(plain_btn.text.contains(_perk_marker("stat_perk_gained")),
				"不带词条的「%s」不该挂词条那一截，得到 '%s'" % [plain.display_name, plain_btn.text])


## 一个词条模板去掉 `%s` 之后的固定前缀（「词条 」/「失去词条 」）—— 用来断言「有没有那一截」。
func _perk_marker(key: String) -> String:
	return String(SkeletonBattleLog.UI[key]).split("%")[0]


## **卸下那一半也要说出丢掉哪条词条（本棒补的另一半）。**
##
## **Z4 那个 `statuses: N` 是 `after − before` 再夹到 ≥0，于是卸下时恒为 0、屏一个字都不说。**
## 「卸下 玄铁令（随身） · 攻 32→24 · 速 11→14」看着只是属性回落，实际同时丢掉 `status.poyao`
## （W2 实测那条词条值 −9.75pp / −13.75pp）—— 那就是 Z4 自己立的变异钉 ③「只报喜不报忧」，
## 只不过发生在词条这条通道上，而 Z4 那条整串对拍**扫不到**它（它挑的 fixture 刻意不带词条）。
##
## **变异钉**：把 `perks_lost` 那一截吞掉 → 本条红，红字直接说「丢掉的那条词条被吞了」。
func test_taking_a_perk_item_off_says_which_perk_you_lose() -> void:
	var perky := _perk_items()
	assert_gt(perky.size(), 0, "前提：目录里有带词条的装备")
	if perky.is_empty():
		return
	var item: LtItemDef = perky[0]
	var worn := _really_equip(_state_carrying([item.id]), item.id)
	var btn := _equip_area_button(worn, _unequip_prefix(item))
	assert_not_null(btn, "前提：穿着它的那一屏有「卸下」按钮")
	if btn == null:
		return
	var bare := _really_unequip(worn, item.equip_slot)
	var want := _unequip_prefix(item) + _expected_full_preview(
		_stats_in_the_fight(worn), _stats_in_the_fight(bare),
		_perks_in_the_fight(worn), _perks_in_the_fight(bare))
	gut.p("[V2] 卸下带词条的：'%s'" % [btn.text])
	# ① 这一步真的丢词条（否则 ② 什么也没守）。
	var lost: Array = []
	for sid in _perks_in_the_fight(worn):
		if not _perks_in_the_fight(bare).has(sid):
			lost.append(String(sid))
	assert_gt(lost.size(), 0, "① 前提：脱下「%s」真的会丢词条（fixture 挑错了）" % [item.display_name])
	# ② 按钮上必须有「失去词条 …」那一截。
	assert_true(btn.text.contains(_perk_marker("stat_perk_lost")),
		"**丢掉的那条词条被吞了**：脱下「%s」会失去 %s，按钮上却没有这句话 —— 得到 '%s'"
			% [item.display_name, ", ".join(PackedStringArray(lost)), btn.text])
	# ③ 整串仍要逐字对得上真装配算出来的差。
	assert_eq(btn.text, want,
		"「卸下」按钮写的词条与属性，必须逐字等于真脱下来之后 augment 算出来的差 —— 得到 '%s'" % [btn.text])


## **同一条词条的第二个来源，不许被说成「你会多一条词条」。**
##
## **这一条是「照抄 `item.grant_status_ids` 就够了」这个想法的坟墓**，与 Z4 那条「换装是净差、
## 写 `+8` 是假话」在结构上是同一个洞、只是换了通道：`poyao_zhandao`（主手）与 `xuantie_ling`（随身）
## 都授予 `status.poyao`，**槽不同 → 可以同时穿**。此时 `augment._merge_status` 把两份合并成一条
## （层数 1→2），**玩家身上的词条集合一条都没多**。抄贴纸的实现会在这一格写「词条 破釜」= 假话。
##
## **屏对「多一层」保持沉默是本棒的判断，不是遗漏**（理由见 `SkeletonMain._projection_diff`：
## 「多一层有没有用」取决于 `StatusDef.max_stacks` 与 battle_sim 的运行时夹取 = 战斗规则，
## 在场景树侧判它就是现场模拟）。本条把那个判断钉住，免得下一棒把它当 bug「顺手修」成一句假话。
func test_a_second_source_of_the_same_perk_is_not_advertised_as_a_new_one() -> void:
	var perky := _perk_items()
	var worn: LtItemDef = null
	var twin: LtItemDef = null
	for a in perky:
		for b in perky:
			var x: LtItemDef = a
			var y: LtItemDef = b
			if x.id == y.id or x.equip_slot == y.equip_slot:
				continue
			var shared := false
			for sid in x.grant_status_ids:
				if (y.grant_status_ids as Array).has(sid):
					shared = true
			if shared:
				worn = x
				twin = y
				break
		if worn != null:
			break
	assert_not_null(worn, "前提：目录里有两件**不同槽**却授予同一条词条的装备（否则本条没在测东西）")
	if worn == null or twin == null:
		return
	var state := _really_equip(_state_carrying([worn.id, twin.id]), worn.id)
	var btn := _equip_area_button(state, _equip_prefix(twin))
	assert_not_null(btn, "前提：那颗「配上 %s」按钮在屏上" % [twin.display_name])
	if btn == null:
		return
	# ① 前提：这一步在真装配路径上确实**一条词条都没多**（层数变了，集合没变）。
	var before := _perks_in_the_fight(state)
	var after := _perks_in_the_fight(_really_equip(state, twin.id))
	assert_eq(after, before,
		"① 前提：身上已有「%s」时再配「%s」，词条**集合**不该变（变了说明 fixture 挑错了）"
			% [worn.display_name, twin.display_name])
	gut.p("[V2] 同一条词条的第二个来源（身上 %s，再配 %s）：'%s'" % [
		worn.display_name, twin.display_name, btn.text])
	# ② 变异钉本身。
	assert_false(btn.text.contains(_perk_marker("stat_perk_gained")),
		"**屏在骗人**：身上已经有「%s」给的那条词条了，再配「%s」一条都不会多，按钮却写着会多 —— "
		% [worn.display_name, twin.display_name]
		+ "这就是「照抄 item.grant_status_ids、不看身上穿的」那种实现。得到 '%s'" % [btn.text])


## **变异钉（X3 那条原则的词条版）：把「会丢词条的」那颗按钮 disabled 掉 -> 本条红。**
##
## Z4 那条变异钉守的是「属性更差不许禁用」，挑的 fixture 刻意**不带词条**。
## 本条守的是同一条原则在词条通道上的那一半：**换掉一件带词条的装备，屏得让他知道会丢什么，
## 但不许替他决定「丢词条一定是错的」** —— 「破釜」在这一格值 −9.75pp，可玩家可能正要换上
## 一件速度不掉的主手（W2 §3.1：`speed` 是一道台阶，−2 那一步值 +15.50pp 力竭）。
## 两件事孰轻孰重取决于他下一格要去哪，屏算不出来、也不该算。
func test_a_swap_that_costs_you_a_perk_stays_pressable() -> void:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	var worn: LtItemDef = null
	var replacement: LtItemDef = null
	for a in ids:
		var x: LtItemDef = defs[a]
		if not LtItemDef.EQUIPPABLE_TYPES.has(x.item_type) or (x.grant_status_ids as Array).is_empty():
			continue
		for b in ids:
			var y: LtItemDef = defs[b]
			if String(a) == String(b) or y.equip_slot != x.equip_slot:
				continue
			if not LtItemDef.EQUIPPABLE_TYPES.has(y.item_type):
				continue
			# 换过去之后一条词条都不剩（y 自己不带、也不带 x 那条）→ 这一步纯亏词条。
			if not (y.grant_status_ids as Array).is_empty():
				continue
			worn = x
			replacement = y
			break
		if worn != null:
			break
	assert_not_null(worn, "前提：目录里有一对同槽装备，换过去会丢掉词条（否则本条没在测东西）")
	if worn == null or replacement == null:
		return
	var state := _really_equip(_state_carrying([worn.id, replacement.id]), worn.id)
	var screen := _mount(state)
	var box := screen.get_node("%EquipBox") as VBoxContainer
	var btn: Button = null
	for c in box.get_children():
		if c is Button and (c as Button).text.begins_with(_equip_prefix(replacement)):
			btn = c as Button
	assert_not_null(btn, "前提：那颗「配上 %s」按钮在屏上" % [replacement.display_name])
	if btn == null:
		return
	gut.p("[V2] 会丢词条的一步：'%s'（身上是 %s）" % [btn.text, worn.display_name])
	# ① 这一步真的丢词条，而且屏把它写出来了（否则 ② 守的是空气）。
	assert_true(btn.text.contains(_perk_marker("stat_perk_lost")),
		"① 这一步会丢词条，按钮上必须写出来，得到 '%s'" % [btn.text])
	# ② 变异钉本身。
	assert_false(btn.disabled,
		"② **会丢词条的装备按钮不得 disabled** —— 那是替玩家做决定（X3 立的原则）。得到 '%s'" % [btn.text])
	# ③ 对照改用「挑战」：R10-08 起锁定武学仍可查看，只禁 modal Apply。
	assert_true((screen.get_node("%BossFight") as Button).disabled,
		"③ 对照组：这一屏本来就有 disabled 的「挑战」按钮 —— 没有它，② 会被「从不禁用任何按钮」满足")


## **留档与游戏不许分叉：截图工具装出来的那一屏，词条名必须与运行时逐字相同（D3）。**
##
## `SkeletonMain.world_context` 的 `status_names` 有一个空默认值（理由见该函数注释：
## `test_shot_runner.gd` 里有一处三参调用而那文件不在本棒 owns 里）。**那个默认值就是这道门的存在理由**：
## 漏传不会编译红，屏会退回裸 `status.*` id —— 于是留档里印「词条 status.beishui」而游戏里印「词条 背水」。
## 那正是 D3 那次事故的形状（截图看起来完全正常，只是与真实游戏不同），粒度从「整区空掉」缩到「一串裸 ID」。
##
## **变异钉**：把 `shot_runner` 那一行的 `load_status_names()` 删掉（走默认 `{}`）→ 本条红。
func test_the_screenshot_tool_shows_the_same_perk_names_the_game_does() -> void:
	var perky := _perk_items()
	assert_gt(perky.size(), 0, "前提：目录里有带词条的装备")
	if perky.is_empty():
		return
	var item: LtItemDef = perky[0]
	var spec: Dictionary = SHOT.parse_args(["--screen", "world", "--out", "a.png", "--owned", item.id])
	var ctx: Dictionary = SHOT.context_for(spec)
	assert_false(ctx.has(SHOT.CONTEXT_ERROR),
		"前提：截图工具装得出这一屏（得到 %s）" % [ctx.get(SHOT.CONTEXT_ERROR, "")])
	var screen: SkeletonWorldScreen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(ctx)
	add_child_autofree(screen)
	var shot_text := ""
	for c in (screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if c is Button and (c as Button).text.begins_with(_equip_prefix(item)):
			shot_text = (c as Button).text
	assert_ne(shot_text, "", "前提：截图那一屏上有「配上 %s」按钮" % [item.display_name])
	var live_btn := _equip_area_button(_state_carrying([item.id]), _equip_prefix(item))
	assert_not_null(live_btn, "前提：运行时那一屏上也有同一颗按钮")
	if live_btn == null:
		return
	gut.p("[V2] 截图工具：'%s'" % [shot_text])
	assert_eq(shot_text, live_btn.text,
		"截图工具与运行时必须印出同一串字 —— 不等 = 留档在展示一个游戏里不存在的界面（D3）。得到 '%s' vs '%s'"
			% [shot_text, live_btn.text])
	# 反向哨兵：真名不该长得像裸 ID（否则「两边都退回裸 ID」也能让上面那条全绿）。
	assert_false(shot_text.contains(_perk_marker("stat_perk_gained") + "status."),
		"两边都退回裸 `status.*` id 也能让上面那条相等 —— 故这里另钉一次「印的是中文名」。得到 '%s'" % [shot_text])


## **什么都不变的那一步，要明说「属性不变」而不是沉默。**
## 场景 = 同一件东西已经穿在身上、行囊里那一份仍列在「配上」表里（既定行为：再配一次是 ledger 的幂等退化）。
## **沉默会被读成「屏还没算」**，而本棒立的性质是「屏上写的 = 真装上去之后算出来的」——
## 「一位都不变」同样是那个性质的一部分，必须说出口。
func test_a_step_that_changes_nothing_says_so_instead_of_going_quiet() -> void:
	var by_slot := _plain_items_by_slot()
	var item: LtItemDef = null
	for s in LtInventory.EQUIP_SLOTS:
		if by_slot.has(s) and not (by_slot[s] as Array).is_empty():
			item = (by_slot[s] as Array)[0]
			break
	assert_not_null(item, "前提：目录里至少有一件不带词条的装备")
	if item == null:
		return
	var worn := _really_equip(_state_carrying([item.id]), item.id)
	var btn := _equip_area_button(worn, _equip_prefix(item))
	assert_not_null(btn, "前提：已装备的那件仍列在「配上」表里（既定行为，同槽换一件正要靠它）")
	if btn == null:
		return
	gut.p("[Z4] 幂等的一步：'%s'" % [btn.text])
	assert_eq(btn.text, _equip_prefix(item) + String(SkeletonBattleLog.UI["stat_unchanged"]),
		"再配一次同一件 = 一位都不变，按钮必须明说「属性不变」（沉默会被读成「屏还没算」），得到 '%s'" % [btn.text])


## ---- S1（2026-07-31）：屏承认它给不出速度那一步的价钱 ----
##
## **背景（为什么这一区需要一句额外的话）**：`攻 24→32` 与 `速 14→13` 走的是同一个模板
## （`stat_change`），于是后者读起来像「一小格代价」。T-1（`567bec3`）实测证明它不是：`speed` 在整个
## `battle_sim.gd` 只有 `_act_order` 一个消费者，而那个消费者只做比较 —— 三种毫不相干的改法产出同一个
## 400 场指纹。W-2 §3.1 在读数侧给了同一件事的两端：`enc.qinghe.bamboo_ambush` / 起手 build / 满血 /
## 400 seed 两窗口下，`speed −1` 是 **400/400 场逐位无影响**，`speed −2` 是 **+15.50pp 力竭**。
##
## **而屏说不出这一步落在哪一端**（S1 核过，结论写在 `UI["equip_speed_note"]` 上面）：
## 玩家速度够得着、可撞上的敌方速度也够得着，**唯独把两者变成「谁先出手」的那条规则没有公共入口**。
## 所以这句话只说到「可能……也可能……」，并说明它是屏的极限。
##
## **这三条门钉的就是那个形状**（不是措辞）：① 那句话出现 **当且仅当** 这一屏真的有某一步会改速度；
## ② 它站在它要注解的那几个数**之前**；③ 它赖以成立的那个前提**还在 combat 那边**。
func _speed_note_index(screen: SkeletonWorldScreen) -> int:
	var want := String(SkeletonBattleLog.UI["equip_speed_note"])
	var box := screen.get_node("%EquipBox") as VBoxContainer
	for i in box.get_child_count():
		var c := box.get_child(i)
		if c is Label and (c as Label).text == want:
			return i
	return -1


## **真值那一侧**：走**真实结算路径**（`LtLootLedger` → `Reducer` → `menu_battle_setup` → `assemble` →
## `augment`）逐个候选算「这一步之后玩家进战斗的 speed 会不会变」。**一个 `stat_preview` 都不读** ——
## 读了就变成拿屏验屏。
func _a_step_here_really_changes_battle_speed(state: Dictionary) -> bool:
	var base := int(_stats_in_the_fight(state).get("speed", 0))
	var equipped: Dictionary = (state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["equipped"]
	for slot in LtInventory.EQUIP_SLOTS:
		if String(equipped.get(slot, "")).is_empty():
			continue
		if int(_stats_in_the_fight(_after_unequipping(state, String(slot))).get("speed", 0)) != base:
			return true
	var defs := SkeletonGameState.load_item_defs()
	var owned: Dictionary = (state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"]
	var ids: Array = owned.keys()
	ids.sort()
	for id in ids:
		if int(owned[id]) < 1 or not defs.has(String(id)):
			continue
		var d: LtItemDef = defs[String(id)]
		if not LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			continue
		if int(_stats_in_the_fight(_after_equipping(state, d.id)).get("speed", 0)) != base:
			return true
	return false


## `_really_equip` / `_really_unequip` 的**容忍版**（幂等退化返回原 state 而不是断言失败）：
## 上面那趟穷举里「同槽已装同一件」是合法且必然出现的一格。
func _after_equipping(state: Dictionary, item_id: String) -> Dictionary:
	var item: LtItemDef = SkeletonGameState.load_item_defs()[item_id]
	var deltas: Variant = LtLootLedger.equip(state, item, item.equip_slot)
	if not (deltas is Array) or (deltas as Array).is_empty():
		return state
	var next: Variant = Reducer.apply(state, deltas as Array)
	return next as Dictionary if next is Dictionary else state


func _after_unequipping(state: Dictionary, slot: String) -> Dictionary:
	var deltas: Variant = LtLootLedger.unequip(state, slot)
	if not (deltas is Array) or (deltas as Array).is_empty():
		return state
	var next: Variant = Reducer.apply(state, deltas as Array)
	return next as Dictionary if next is Dictionary else state


## **出口判据（差值形式）：屏上关于速度的那句话，出现当且仅当这一屏真的有一步会改战斗里的速度。**
##
## 穷举「行囊里只有某一件可装备物品」的每一种局面（两极都会出现：`stat_mods.speed` 为 0 的那几件是
## 「不改」那一侧），外加空行囊与满目录两屏。**期望值全部来自真实结算路径**，测试里没有一个物品 id
## 字面量、也没有一个速度数字面量。
##
## **变异钉**：把条件去掉改成恒显示 → 空行囊/纯 0 速度那几屏红（「屏在给一个不存在的数写注脚」）；
## 把那句话删掉 → 满目录那屏红（「屏漏报了它给不出价钱这件事」）；
## 把判据从 speed 换成 attack → 两侧都会有屏对不上。
func test_the_screen_says_it_cannot_price_the_speed_step_exactly_when_that_step_is_on_screen() -> void:
	var states: Array = [SkeletonGameState.new_game(), _state_owning_the_whole_catalog()]
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		if LtItemDef.EQUIPPABLE_TYPES.has((defs[String(id)] as LtItemDef).item_type):
			states.append(_state_carrying([String(id)]))
	var shown_true := 0
	var shown_false := 0
	for s in states:
		var state: Dictionary = s
		var truth := _a_step_here_really_changes_battle_speed(state)
		var screen := _mount(state)
		var shown := _speed_note_index(screen) >= 0
		assert_eq(shown, truth,
			"「%s」这句话必须出现在**且仅出现在**真有一步会改战斗速度的那一屏 —— 真值 %s，屏上 %s"
				% [String(SkeletonBattleLog.UI["equip_speed_note"]), truth, shown])
		if truth:
			shown_true += 1
		else:
			shown_false += 1
	gut.p("[S1] 差值门：%d 屏真的有速度步、%d 屏没有（共 %d 屏，期望值全来自真实结算路径）"
		% [shown_true, shown_false, states.size()])
	assert_gt(shown_true, 0, "前提：至少有一屏真的会改速度（否则这道门只测到了「从不显示」）")
	assert_gt(shown_false, 0, "前提：至少有一屏不会改速度（否则这道门只测到了「恒显示」）")


## **那句话得站在它要注解的那几个数之前。** 放在按钮堆末尾等于让玩家读完 23 个数之后才被告知
## 其中一列不可信 —— 那是「说了但没说到」，同 D-21 那条「可去之处掉到折叠线以下」的病灶同型。
func test_the_speed_note_stands_in_front_of_the_numbers_it_qualifies() -> void:
	var screen := _mount(_state_owning_the_whole_catalog())
	var idx := _speed_note_index(screen)
	assert_eq(idx, 0, "满目录那一屏必须有那句速度注脚，且它是行装区的第一行（得到位次 %d）" % [idx])
	var box := screen.get_node("%EquipBox") as VBoxContainer
	assert_gt(box.get_child_count(), 1, "前提：它后面真的还有东西要注解")
	# **布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）：那一行也得是单行、也得装得下。
	if idx >= 0:
		var sz := (box.get_child(idx) as Label).get_combined_minimum_size()
		# 🔴 **AM1：分母换成实测**（见 `_usable_width`）。这一行今天 462px / 620px，余 158px。
		var usable := _usable_width(screen, "满目录那一屏的速度注脚")
		gut.p("[layout] 速度注脚 = '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 高 %.0fpx"
			% [(box.get_child(idx) as Label).text, sz.x, usable, usable - sz.x, sz.y])
		assert_lt(sz.x, usable,
			"那一行注脚自己也不许撑破**实测**可用宽 %.0fpx" % [usable])
		assert_lt(sz.y, 24.0, "那一行注脚须仍是单行（换行会把底下每一颗按钮再往下顶一行）")


## **那句话的前提还在不在 combat 那边** —— 它是一道「等条件变了就回来重判」的门，不是一条实现约束。
##
## 屏之所以只敢说「可能改掉谁先动手」，是因为今天 combat **没有**任何公共入口能把
## 「一份 `EncounterSetup` + 我的速度」变成「谁先出手」：规则本身是
## `BattleSim.ACT_ORDER_TIE_RULE`（同速不算快），而它唯一的实现 `_act_order` 是私有的，
## `act_order_side_rank` 又要一份 skeleton 造不出来的运行时 battle state。
## **这两条断言中任意一条红了，都意味着那个前提动了** —— 那时该回到
## `SkeletonBattleLog.UI["equip_speed_note"]` 重判一次这句话能不能升级成真话
## （同 Z4 那条 `test_the_preview_admits_the_perk_channel_it_cannot_name` 在 V2 拿到词条名之后被删掉的先例）。
func test_the_premise_behind_the_speed_note_still_holds_in_combat() -> void:
	assert_eq(BattleSim.ACT_ORDER_TIE_RULE, &"strictly_faster_wins_initiative",
		"屏上那句速度注脚依据的是「速度买的是严格更快」这条具名规则；它换了名字/换了语义，这句话就得重判")
	var src := FileAccess.get_file_as_string("res://labs/combat_lab/battle_sim.gd")
	assert_gt(src.length(), 0, "前提：读得到 battle_sim.gd")
	assert_true(src.contains("static func _act_order("),
		"出手序今天只有 `_act_order` 这一个私有实现 —— 它一旦变成公共入口，世界屏就可能真的算得出先手了，"
		+ "那时请回到 `UI[\"equip_speed_note\"]` 把「可能」换成真话，而不是留着这句话不管")



# ---------- V2：满目录那一屏的可扫描性 —— 按槽分组（结构事实，不是推荐） ----------
#
# **病灶（Z4 §六.3 的原话）**：「不排序、不禁用、不推荐」在满目录那一屏是有代价的 ——
# 25 个按钮、每个后面挂 3~4 个数，玩家要横着扫过 434px 再纵向比 25 行。
# **「不替他决定」在这里正在滑向「不帮他」。** Z4 自己提的解法是**按槽分组**（结构事实、非价值判断）。
#
# **它凭什么不越 X3 那条线**：槽已经印在每一颗按钮上了（`配上 老铁剑（主手）`）——
# 分组只是让**那个已经写着的事实**决定相邻关系，不引入任何新信息、更不引入「哪件更好」；
# 而**组内仍是纯 item id 字典序**（下面第二条断言），也就是说任何一组里都没有排序含义。


## **每个槽恰好一行组标题，且候选都在自己那一组里**（= 一次决定只需要扫一段，而不是整张 23 行的表）。
##
## **量的是屏上那一列节点的真实次序**（Label 组标题 + Button 候选交替），不是 context 里的数组 ——
## 这道门守的正是「玩家眼睛看到的顺序」。
## **变异钉**：把 `_equip_choices` 改回纯 item id 字典序 → 组标题会出现重复（本条第一句断言红）。
##
## 🔴 **S1 订正一处「看着在筛、其实没筛」的写法**：这里原本用
## `UI["equip_group"].split("%")[0]` 当组标题前缀，而那个模板是 `"%s："` —— **split 出来的第一段是空串**，
## 于是 `text.ends_with("")` 对**任何** Label 都为真。V2 那会儿 `%EquipBox` 里恰好只有组标题一种 Label，
## 所以它一直是绿的；S1 往这一区顶上加了一行速度注脚，它当场把那行注脚当成了第 6 个「组标题」。
## 改成**按 `EQUIP_SLOT_TEXT` 生成的整串精确比对**（组标题的集合本来就是有限闭集，没有理由用前缀猜）。
func test_candidates_for_the_same_slot_sit_under_one_slot_heading() -> void:
	var screen := _mount(_state_owning_the_whole_catalog())
	var head_texts: Dictionary = {}
	for slot in LtInventory.EQUIP_SLOTS:
		head_texts[String(SkeletonBattleLog.UI["equip_group"]) % [
			String(SkeletonBattleLog.EQUIP_SLOT_TEXT[slot])]] = true
	var btn_prefix := String(SkeletonBattleLog.UI["equip_action"]).split("%")[0]
	var heads: Array = []          # 组标题出现的次序（中文槽名）
	var per_head: Array = []       # 每组底下有几颗「配上」
	var buttons := 0
	for c in (screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if c is Label and head_texts.has((c as Label).text):
			heads.append((c as Label).text)
			per_head.append(0)
		elif c is Button and (c as Button).text.begins_with(btn_prefix):
			assert_gt(heads.size(), 0, "「配上」按钮出现在任何组标题之前 —— 那一颗属于哪个槽玩家看不出来")
			if not per_head.is_empty():
				per_head[per_head.size() - 1] = int(per_head[per_head.size() - 1]) + 1
			buttons += 1
	assert_gt(buttons, 20, "前提：满目录那一屏真的有 20 颗以上「配上」按钮，得到 %d" % [buttons])
	gut.p("[V2] 满目录行装区：%d 颗「配上」分在 %d 组 —— %s（每组 %s 颗）" % [
		buttons, heads.size(), ", ".join(PackedStringArray(heads)), per_head])

	# ① 每个槽只出现一次（出现两次 = 分组被隔断了，玩家挑一个槽仍要纵扫整张表）。
	var seen: Dictionary = {}
	for h in heads:
		assert_false(seen.has(String(h)),
			"组标题 '%s' 出现了两次 —— 分组没生效。实际组序：%s" % [String(h), heads])
		seen[String(h)] = true
	# ② 组的先后必须照 `LtInventory.EQUIP_SLOTS`（顺序权威在 loot_lab，展示侧不许另定一个）。
	var want: Array = []
	for slot in LtInventory.EQUIP_SLOTS:
		var text := String(SkeletonBattleLog.UI["equip_group"]) % [
			String(SkeletonBattleLog.EQUIP_SLOT_TEXT[slot])]
		if seen.has(text):
			want.append(text)
	assert_eq(heads, want, "组的先后必须照 `LtInventory.EQUIP_SLOTS`（权威在 loot_lab，不许在展示侧另定一个）")
	# ③ **这就是这一棒买到的东西**：一次决定要扫的行数 = 最大那一组，远小于全表。
	var biggest := 0
	for n in per_head:
		biggest = maxi(biggest, int(n))
	assert_lt(biggest, buttons,
		"最大一组（%d 行）必须真的小于全表（%d 行），否则分组什么也没省" % [biggest, buttons])
	gut.p("[V2] 一次「这个槽该穿哪件」的决定：要扫 %d 行，而不是 %d 行" % [biggest, buttons])


## **组内不许有任何排序含义**（仍是纯 item id 字典序）。
##
## **这一条是上面那条的配套刹车，不是重复**：「分组」一旦被接受，下一棒很容易借它之名往组内塞
## 「攻 + 2×防 降序」那种排法 —— 那就真的是替玩家排序（X3 那条线）。本条让那种改动当场红。
func test_within_a_slot_the_order_carries_no_ranking() -> void:
	var choices: Array = SkeletonMain.world_context(_state_owning_the_whole_catalog(), {},
		SkeletonGameState.load_item_defs(), SkeletonGameState.load_status_names())["equippables"]
	var by_slot: Dictionary = {}
	for row in choices:
		var r: Dictionary = row
		var slot := String(r["slot"])
		if not by_slot.has(slot):
			by_slot[slot] = []
		(by_slot[slot] as Array).append(String(r["id"]))
	var checked := 0
	for slot in by_slot:
		var got: Array = by_slot[slot]
		var want: Array = got.duplicate()
		want.sort()
		if got.size() >= 2:
			checked += 1
		assert_eq(got, want,
			"槽 '%s' 组内必须仍是纯 item id 字典序（任何别的次序都是在替玩家排优劣），得到 %s"
				% [String(slot), got])
	assert_gt(checked, 0, "前提：至少有一个槽里有 2 件以上候选（否则本条什么也没测）")


## **Z4 的布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）。
## 行装按钮多了一截文字 = **横向**变长（纵向仍是单行），故要量的是**最长那颗**有没有撑破可用宽
## （横向滚动是关掉的，撑破就是内容被裁）。扫的是满目录压力场景 = 真实上限，不是挑一个看着最长的猜。
## 🔴 **AK1（2026-08-02）：可用宽本身此前是猜的（`VIEW_W − 12 = 628`），实测是 620** ——
## 差的那 8px 是竖滚动条，而它开出的假绿带正落在「失去词条 X」那一截上（见 `_content_width`）。
## 顺带把三个结构读数印出来留档（内容最小高 / `%Box` 直接子节点 / `%Back` 底边）。
## **V2 起量两屏，而不是一屏** —— 原来那一屏（满目录、**什么都没穿**）有一个盲区：
## 它一颗「卸下」按钮都没有，也不会出现「换一件 → 得一条词条同时失一条」那种**最长**的形态。
## 换装那一格的按钮要同时写下两个属性区间 + 两条词条名，而目录里最长的词条名是「金刚不坏（罩门畏雷）」
## （10 个汉字 = 120px），所以真正的横向上界只在**穿着东西**的那一屏才量得到。
func test_longest_equip_button_is_measured() -> void:
	var screen := _mount(_state_owning_the_whole_catalog())
	screen.call("_set_active_tab", 2)
	_force_layout(screen)
	var usable := _usable_width(screen, "满目录行装页")
	var buttons: Array[Button] = []
	for node in (screen.get_node("%EquipBox") as Control).find_children("*", "Button", true, false):
		buttons.append(node as Button)
	assert_gt(buttons.size(), 20, "满目录应真实形成可滚动的行装压力页")
	for button in buttons:
		assert_eq(button.text_overrun_behavior, TextServer.OVERRUN_TRIM_ELLIPSIS)
		assert_eq(button.tooltip_text, button.text,
			"紧凑行只可省略屏上副本，完整装备比较必须留在 tooltip")
		assert_lte(button.get_global_rect().size.x, usable + 0.5,
			"行装按钮不得把侧栏后的内容区横向撑开")
	assert_true(_scroll(screen).get_v_scroll_bar().visible,
		"满目录行装页应纵向滚动，而不是把管理信息堆回地图页")

## 一屏行装区里最宽的那颗按钮 → `{text, w, h}`（h = 全区最高，用来验「仍是单行」）。
func _widest_equip_button(screen: SkeletonWorldScreen) -> Dictionary:
	var out := {"text": "", "w": 0.0, "h": 0.0}
	for c in (screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if not (c is Button):
			continue
		var sz := (c as Button).get_combined_minimum_size()
		out["h"] = maxf(float(out["h"]), sz.y)
		if sz.x > float(out["w"]):
			out["w"] = sz.x
			out["text"] = (c as Button).text
	return out


## **穷举**：目录里每一件可装备物品**单独**穿在身上（其余槽空着）、满目录摆在行囊里，
## 逐屏量最宽的那颗行装按钮 → 全局最宽的那一颗 `{text, w, h, cases}`。
##
## **单穿而不是穿满五槽**：穿满会让不同槽授予的同一条词条互相抵消（见调用点那段注释），
## 从而把「得一条 + 失一条」这个最长形态藏起来。单穿则每个槽的换装形态都摆得出来。
func _widest_equip_button_across_every_single_worn_item() -> Dictionary:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	var out := {"text": "", "w": 0.0, "h": 0.0, "cases": 0}
	for id in ids:
		var d: LtItemDef = defs[String(id)]
		if not LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			continue
		out["cases"] = int(out["cases"]) + 1
		var got := _widest_equip_button(_mount(_really_equip(_state_owning_the_whole_catalog(), d.id)))
		out["h"] = maxf(float(out["h"]), float(got["h"]))
		if float(got["w"]) > float(out["w"]):
			out["w"] = got["w"]
			out["text"] = got["text"]
	return out


## **真上界**（S1）：穷举**五个槽各自「穿某一件 或 空着」**的全部组合，逐屏拿到行装区每一颗按钮的文案，
## 量最宽的那一颗 → `{text, w, h, cases}`。
##
## **为什么单穿法不是上界**：按钮上的 `X→Y` 里，`X` 是玩家**当下**的四维；多槽在身时它会从一位数变成
## 两位数，而每多一位数字就是 6px。单穿一件的局面**造不出**「四维全是两位数、同时还在换一件带词条的」
## 那一格。（同时它也不能改成「穿满五槽」：穿满会让跨槽授予的同一条词条互相抵消，把「得一条 + 失一条」
## 这个最长形态藏起来 —— 那正是 V2 记下的坑。**只有全组合两头都覆盖得到。**）
##
## **量法：字体尺子，不是逐屏 mount 真按钮**。4800 种组合 × 20+ 颗按钮 = 十万量级，逐屏 mount 跑不动。
## 尺子从**一颗真按钮**上取（同一个 theme 的 font + font_size + 该按钮的水平内边距），故它量到的与
## `get_combined_minimum_size().x` 同口径；**最后再把冠军那一屏真的 mount 出来复核一次**，
## 免得尺子本身悄悄漂掉（一道自证：尺子说 602 而真按钮说别的 → 当场红）。
func _widest_equip_button_across_every_worn_combination() -> Dictionary:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	var by_slot: Dictionary = {}
	var slots: Array = []
	for s in LtInventory.EQUIP_SLOTS:
		by_slot[String(s)] = [""]      # "" = 这个槽空着
		slots.append(String(s))
	for id in ids:
		var d: LtItemDef = defs[String(id)]
		if LtItemDef.EQUIPPABLE_TYPES.has(d.item_type) and by_slot.has(d.equip_slot):
			(by_slot[d.equip_slot] as Array).append(String(id))

	# 尺子：从满目录那一屏取一颗真按钮，反解出 padding = min_size.x − 字符串宽。
	var ruler_screen := _mount(_state_owning_the_whole_catalog())
	var ruler: Button = null
	for c in (ruler_screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if c is Button:
			ruler = c as Button
			break
	assert_not_null(ruler, "前提：满目录那一屏至少有一颗行装按钮（尺子取不到就没法量）")
	if ruler == null:
		return {"text": "", "w": 0.0, "h": 0.0, "cases": 0}
	var font: Font = ruler.get_theme_font("font")
	var fsize: int = ruler.get_theme_font_size("font_size")
	var pad: float = ruler.get_combined_minimum_size().x - font.get_string_size(
		ruler.text, HORIZONTAL_ALIGNMENT_LEFT, -1, fsize).x

	var names := SkeletonGameState.load_status_names()
	var base := _state_owning_the_whole_catalog()
	var out := {"text": "", "w": 0.0, "h": float(ruler.get_combined_minimum_size().y), "cases": 0,
		"worn": []}
	# 五重循环里**逐层把状态穿好**（不是每格从头穿五件）：内层 4800 次里省下 4/5 的 ledger+Reducer。
	for a in (by_slot[slots[0]] as Array):
		var sa := _wearing(base, [String(a)])
		for b in (by_slot[slots[1]] as Array):
			var sb := _wearing(sa, [String(b)])
			for c2 in (by_slot[slots[2]] as Array):
				var sc := _wearing(sb, [String(c2)])
				for d2 in (by_slot[slots[3]] as Array):
					var sd := _wearing(sc, [String(d2)])
					for e2 in (by_slot[slots[4]] as Array):
						var worn: Array = [String(a), String(b), String(c2), String(d2), String(e2)]
						var state := _wearing(sd, [String(e2)])
						out["cases"] = int(out["cases"]) + 1
						for t in _equip_button_texts(state, defs, names):
							var w: float = font.get_string_size(String(t),
								HORIZONTAL_ALIGNMENT_LEFT, -1, fsize).x + pad
							if w > float(out["w"]):
								out["w"] = w
								out["text"] = String(t)
								out["worn"] = worn
	# 复核：把冠军那一屏真的装出来，拿真按钮的 min size 对一次尺子。
	var champ := _widest_equip_button(_mount(_wearing(base, out["worn"] as Array)))
	assert_eq(String(champ["text"]), String(out["text"]),
		"尺子挑出来的冠军必须就是真屏上最宽的那一颗（不等 = 尺子与真排版漂了）")
	assert_almost_eq(float(champ["w"]), float(out["w"]), 0.5,
		"尺子量到 %.1fpx，真按钮的 min size 是 %.1fpx —— 不等 = 这一趟穷举的数不可信"
			% [float(out["w"]), float(champ["w"])])
	out["h"] = champ["h"]
	return out


## 一份 state，把这五件（空串 = 空着）依 `EQUIP_SLOTS` 序真的穿上（走 ledger + Reducer，不手搓 inventory）。
func _wearing(state: Dictionary, worn: Array) -> Dictionary:
	var out := state
	for id in worn:
		if String(id).is_empty():
			continue
		out = _after_equipping(out, String(id))
	return out


## 一份 state 下，行装区**每一颗按钮**的文案（「卸下」+「配上」）—— 与 `_refresh_equip` 拼串的方式逐字相同，
## 但不 mount 场景（穷举十万量级时 mount 跑不动）。「服用」不含在内：它没有 `stat_preview`，与行宽上界无关。
##
## **只取 `world_context` 里行装那两张表**（`_equip_choices` / `_equipped_rows`），不整份构造 ——
## 4800 次里另外那六个区（作恶/武学/强敌/参悟/服用）一次都用不上，而 `_boss_offer` 每次都要装配一遍世界网格。
## **这不是在绕开 D3 那条「world_context 是唯一构造点」**：真屏仍然只走 `world_context`，本函数只是量测侧
## 的取样口，且冠军那一屏最后会被真的 mount 出来逐字复核（见调用点末尾那两条断言）——
## 尺子与真屏一旦分叉，当场红。
func _equip_button_texts(state: Dictionary, item_defs: Dictionary,
		status_names: Dictionary) -> PackedStringArray:
	var ctx := {
		"equippables": SkeletonMain._equip_choices(state, item_defs, status_names),
		"equipped_rows": SkeletonMain._equipped_rows(state, item_defs, status_names),
	}
	var out: PackedStringArray = []
	for row in (ctx["equipped_rows"] as Array):
		var r: Dictionary = row
		if String(r.get("id", "")).is_empty():
			continue
		out.append(String(SkeletonBattleLog.UI["unequip_action"]) % [
			String(r.get("display_name", "")),
			String(SkeletonBattleLog.EQUIP_SLOT_TEXT.get(String(r.get("slot", "")), ""))
		] + SkeletonWorldScreen._preview_text(r.get("stat_preview", {})))
	for row in (ctx["equippables"] as Array):
		var r2: Dictionary = row
		out.append(String(SkeletonBattleLog.UI["equip_action"]) % [
			String(r2.get("display_name", ""))
		] + SkeletonWorldScreen._preview_text(r2.get("stat_preview", {})))
	return out


# ---------- R2：「身上」一行 —— 行装带来的元素抗性/罩门，摆在折叠线以上 ----------
#
# ## 这一组守的是什么，以及它**没有**守什么（先说清楚，免得下一棒把它读成一条它不是的门）
#
# 第八轮评审判据 ③ 要的是「世界屏给出足以区分两种处境的信息」，而 R-1 造的那两格差在**元素**上：
# 破庙的护法打雷、废镖局全是无属性的物理。要在出发前说清这件事，屏要两个静态内容事实：
#   ① **我身上这几条词条，对哪个属性是加成、对哪个是罩门** —— `StatusDef.resists`，**够得着**；
#   ② **我要去的那一格，敌人打什么属性** —— `SkillDef.element`，**够不着**。
# ② 够不着不是因为它是结算（它是彻头彻尾的静态内容），而是那条链**在中间断了一节**：
# `EncounterSetup.UNIT_KEYS` 里敌方单位只带一个 `loadout_id` **字符串**，而
# `loadout_id → slots[].skill_id → element` 那一步要 `LoadoutDef` —— 它不在 `check_lab_boundary` 的
# skeleton→combat 白名单里，本 lab CLAUDE.md 也明写「不准敲」。
#
# **故本组只钉 ①，并另有一条门钉住「② 今天仍然够不着」**（`test_the_other_half_...`）——
# 那条门是「等条件变了就回来重判」型的，同 S1 的 `test_the_premise_behind_the_speed_note_still_holds_in_combat`。
# **测试目录不受 `check_lab_boundary` 覆盖**（该门文件头明写），所以「本可以在测试里走 `LoadoutDef` 把
# ② 算出来」是真的 —— 但那样产品侧就得**抄**一份，而抄正是本仓库付过六次代价的那件事（X5a/X5d）。


## 「身上」那一行的 Label（`%ExposureLabel`）。取不到返回 null（同 `_first_neighbor_button` 的兜底哲学）。
func _exposure_label(screen: SkeletonWorldScreen) -> Label:
	return screen.get_node_or_null("%ExposureLabel") as Label


## 屏上「身上」那一行的**实际文案**（隐藏 = 空串 —— 隐藏且残留旧文案与「没有这一行」对玩家是同一件事，
## 但对门不是：故这里把 `visible` 也算进投影，隐藏一律读成空串）。
func _exposure_text(screen: SkeletonWorldScreen) -> String:
	var lbl := _exposure_label(screen)
	if lbl == null or not lbl.visible:
		return ""
	return lbl.text


## **真值那一侧**：这一份 state 下，屏上那一行**应该**长什么样。
##
## 两个读数都走**独立于产品的路径**：
##   · 「玩家真进这场仗时身上有哪几条词条」= `_perks_in_the_fight`（`menu_battle_setup → assemble →
##     augment`，与真打一场用的是同一条装配路径）——**一个 `exposure` 行都不读**，读了就成了拿屏验屏；
##   · 「那条词条对哪个属性是几」= `BattleAssembler.load_libs()["statuses"]` 里那份 `StatusDef` 的
##     `resists` 与 `display_name` —— 这是**产品没走的那条路**（产品走 `SkeletonGameState
##     .load_status_resists` / `load_status_names` 自己钉的目录常量）。目录搬了、字段改名了、
##     或有人把系数写死进 skeleton，本函数与产品当场分叉。
## 文案模板本身仍取自 `SkeletonBattleLog.UI`（同 `_expected_full_preview` 的分工）：本门验的是**数据**，
## 不是措辞——换个说法不该红，换个数字必须红。
## 万分比 → 屏上那个**带符号**百分数的**独立复算**。
##
## **为什么这里手算而不是调 `SkeletonGameState.resist_percent`**（这一条是变异钉逼出来的）：
## 最初本函数调的就是产品那一个，于是「把符号丢掉（取绝对值）」这个变异**全绿通过** ——
## 期望值与屏上那个数被同一处改动同时移动，两边永远相等。而符号恰恰是这一行**唯一**载着
## 「这是加成还是罩门」的那一位：`畏雷 +100%` 读起来像一件好事。
## 判据在这里独立写一遍（符号保留 + 绝对值非零向上取整）**正是差值门的定义**：
## 期望值必须来自被测实现之外。换取整策略是一次真实的显示决策，本条会红——那是对的。
func _percent_of(bp: int) -> int:
	var mag: int = (absi(bp) + 99) / 100
	return -mag if bp < 0 else mag


func _expected_exposure_text(state: Dictionary) -> String:
	var status_defs: Dictionary = BattleAssembler.load_libs().get("statuses", {})
	var parts: PackedStringArray = []
	for sid in _perks_in_the_fight(state):
		var raw: Variant = status_defs.get(String(sid), null)
		if not (raw is StatusDef):
			continue
		var def: StatusDef = raw
		var elements: Array = (def.resists as Dictionary).keys()
		elements.sort()
		for e in elements:
			var bp: int = int((def.resists as Dictionary)[e])
			if bp == 0:
				continue
			parts.append(String(SkeletonBattleLog.UI[
					"exposure_ward" if bp > 0 else "exposure_flaw"]) % [
				def.display_name,
				String(SkeletonBattleLog.ELEMENT_TEXT.get(String(e), e)),
				_percent_of(bp)])
	if parts.is_empty():
		return ""
	return String(SkeletonBattleLog.UI["exposure"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]


## 目录里全部可装备物品的 id（按字典序，确定性）。
func _equippable_ids() -> Array:
	var out: Array = []
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		if LtItemDef.EQUIPPABLE_TYPES.has((defs[String(id)] as LtItemDef).item_type):
			out.append(String(id))
	return out


## 目录里**授予了带 resists 词条**的可装备物品，按槽分组（`{slot: [id...]}`，组内 id 字典序）。
## **判据从真实内容算**（`BattleAssembler.load_libs()["statuses"]` 那条独立路径），
## 测试里没有一个 `item.*`/`status.*`/元素 token 的字面量 —— 内容里再加一件带抗性的甲，
## 下面几条门自动把它扫进去。
func _resist_bearing_by_slot() -> Dictionary:
	var status_defs: Dictionary = BattleAssembler.load_libs().get("statuses", {})
	var out: Dictionary = {}
	var defs := SkeletonGameState.load_item_defs()
	for id in _equippable_ids():
		var d: LtItemDef = defs[String(id)]
		for sid in d.grant_status_ids:
			var raw: Variant = status_defs.get(String(sid), null)
			if not (raw is StatusDef) or ((raw as StatusDef).resists as Dictionary).is_empty():
				continue
			if not out.has(d.equip_slot):
				out[d.equip_slot] = []
			if not (out[d.equip_slot] as Array).has(String(id)):
				(out[d.equip_slot] as Array).append(String(id))
	return out


## **出口判据（差值形式）：屏上「身上」那一行，逐字等于「玩家真进这场仗时身上那几条词条对各属性的真实系数」。**
##
## 穷举「真的把目录里某一件穿上去」的每一种局面（走 `LtLootLedger.equip` + `Reducer`，不手搓 inventory）
## 外加空行囊那一屏。**两个方向都有样本**：绝大多数装备不带 resists（那几屏这一行必须整行不出现），
## 两件甲带（那两屏必须逐字相同）。
##
## **测试里没有一个物品 id、没有一个元素 token、没有一个百分数字面量** —— 期望值全部从真实内容与真实
## 装配路径算出来。
##
## **变异钉**（每一条都必须红）：
##   · 把那一行写死成任一句常量 → 不带 resists 的那 21 屏当场红（「屏在给一个不存在的敞口写注脚」）；
##   · 把 `_exposure_rows` 的 `ward` 判据反过来（`bp < 0`）→ 「抗」与「畏」互换 → 两件甲那两屏红；
##   · 把 `resist_percent` 的符号丢掉（取绝对值）→ 玄武重甲那一屏红（−100% 变成 +100%）；
##   · 把 `_exposure_rows` 从「身上穿着的」改成「行囊里有的」→ 只是持有那两件甲的屏会多出这一行 → 红；
##   · 指错格（把系数换成另一件装备的）→ 逐字对拍当场红。
func test_the_body_line_prints_exactly_the_resist_your_gear_really_carries() -> void:
	var states: Dictionary = {"（空行囊，什么都没穿）": SkeletonGameState.new_game()}
	var defs := SkeletonGameState.load_item_defs()
	for id in _equippable_ids():
		var name: String = (defs[String(id)] as LtItemDef).display_name
		# **两种局面都要枚举，而且「只揣着」那一半是本条的牙**（这一条是变异钉逼出来的：
		# 最初只枚举「真穿上」，于是把 `_exposure_rows` 从「身上穿着的」改成「行囊里有的」这个变异
		# **全绿通过** —— 因为每一屏里那件东西恰好既在包里也在身上，两种读法给出同一个答案。
		# 「敞口」说的是**穿在身上的**：一件躺在行囊里的甲不会让你在挨雷时多掉一分血，
		# 而屏若因为它在包里就报警，玩家会为一件他根本没穿的东西改主意）。
		states["只揣着 " + name] = _state_carrying([String(id)])
		states["穿上 " + name] = _really_equip(_state_carrying([String(id)]), String(id))
	var names: Array = states.keys()
	names.sort()
	var with_line := 0
	var without_line := 0
	var shown: Array = []
	for case_name in names:
		var state: Dictionary = states[case_name]
		var want := _expected_exposure_text(state)
		var got := _exposure_text(_mount(state))
		assert_eq(got, want,
			("'%s' 这一屏的「身上」一行必须逐字等于**真进战斗时**身上那几条词条的真实抗性系数 —— 期望 '%s'，屏上 '%s'。"
			+ "这一行说反了、说漏了或说多了，玩家就会带着一个本来脱得下来的罩门出门 —— "
			+ "屏把他送去挨了一顿本可以避免的伤害，而屏上没有任何一个字告诉过他")
				% [case_name, want, got])
		if want.is_empty():
			without_line += 1
		else:
			with_line += 1
			shown.append("%s → %s" % [case_name, want])
	gut.p("[R2] 差值门：%d 屏有「身上」一行 / %d 屏没有（共 %d 屏，期望值全来自真实内容 + 真实装配路径）"
		% [with_line, without_line, names.size()])
	for s in shown:
		gut.p("      " + String(s))
	assert_gt(with_line, 0,
		"前提：至少有一件装备真的带元素抗性（否则这道门只测到了「从不显示」——"
		+ "而这正是 R-1 之前那两个月的状态：`resists` 这个乘区在玩家侧零活样本）")
	assert_gt(without_line, 0, "前提：至少有一屏不带（否则这道门只测到了「恒显示」）")


## **两个方向都要有样本，而且必须是两句不同的话** —— 「加成」与「罩门」印成同一句，
## 玩家读完仍然只能瞎猜。**判据从真实内容取符号**，不写死哪件甲是哪一侧。
##
## **这一条与上一条的分工**：上一条钉「逐字相等」，它在「全仓只有一个方向的样本」时照样全绿；
## 本条钉「两个方向真的都在」+「它们说的不是同一句」，是那道门的**前提检查**
## （同 `test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar` 里那三条 `assert_ne` 的形状）。
func test_a_ward_and_a_hole_do_not_read_as_the_same_sentence() -> void:
	var status_defs: Dictionary = BattleAssembler.load_libs().get("statuses", {})
	var defs := SkeletonGameState.load_item_defs()
	var wards: Array = []
	var holes: Array = []
	for slot in _resist_bearing_by_slot():
		for id in (_resist_bearing_by_slot()[slot] as Array):
			var d: LtItemDef = defs[String(id)]
			var worst := 0
			for sid in d.grant_status_ids:
				var raw: Variant = status_defs.get(String(sid), null)
				if not (raw is StatusDef):
					continue
				for e in ((raw as StatusDef).resists as Dictionary):
					worst = int(((raw as StatusDef).resists as Dictionary)[e])
			var text := _exposure_text(_mount(_really_equip(_state_carrying([String(id)]), String(id))))
			if worst > 0:
				wards.append(text)
			elif worst < 0:
				holes.append(text)
	gut.p("[R2] 加成侧 %s · 罩门侧 %s" % [wards, holes])
	assert_gt(wards.size(), 0, "前提：内容里至少有一件装备给正抗性（加成侧）")
	assert_gt(holes.size(), 0,
		"前提：内容里至少有一件装备给负抗性（罩门侧）—— 没有它，这一行就只是一条报喜的装饰")
	for w in wards:
		for h in holes:
			assert_ne(String(w), String(h),
				"「加成」与「罩门」不能印成同一句话，否则玩家读完仍然分不出方向：'%s' vs '%s'" % [w, h])


## **它得站在「你在哪」与「你可以去哪」之间 —— 而且不许把「可去之处」顶到折叠线以下。**
##
## **这一条是本棒对 D-21 那条错位的正面交代**：「出门前该穿什么」这个决定读的是折叠线**以上**那几行，
## 而行装区恒在**以下**。解法不是把行装搬上来（0~25 个按钮会当场顶掉「去哪」），
## 而是把**那身行装的一个后果**搬上来——一行、定高、只在真有敞口时出现。
##
## **变异钉**：把 `%ExposureLabel` 挪到 `%Box` 末尾（或挪进行装区）→ 位次断言红；
## 让它常驻显示 → 上一条差值门红；把它做成会换行的多行文案 → 高度断言红。
func test_the_body_line_stands_between_where_you_are_and_where_you_can_go() -> void:
	var worn := ""
	for slot in _resist_bearing_by_slot():
		worn = String((_resist_bearing_by_slot()[slot] as Array)[0])
	assert_ne(worn, "", "前提：目录里至少有一件带元素抗性的装备")
	var screen := _mount(_really_equip(_state_carrying([worn]), worn))
	var lbl := _exposure_label(screen)
	assert_not_null(lbl, "前提：`%ExposureLabel` 这个节点还在")
	assert_true(lbl != null and lbl.visible, "穿着带抗性的装备时那一行必须出现")
	var box := _box(screen)
	assert_eq(lbl.get_parent().name, "BuildPage",
		"装备形成的战斗抗性属于武学决策页，不应挤占默认地图页")
	assert_false(lbl.is_visible_in_tree(), "默认地图页不重复展示配装细节")
	screen.call("_set_active_tab", 1)
	_force_layout(screen)
	assert_true(lbl.is_visible_in_tree(), "打开武学页后必须看得到装备抗性")
	# **布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）。
	var sz := lbl.get_combined_minimum_size()
	var fold := _fold_line(screen)
	# 🔴 **AM1：分母换成实测**（见 `_usable_width`）。这一屏那一行今天 144px / 620px，余 476px
	# —— 全屏余量最厚的一处，而它与最薄的那一处（Q-4 606px / 余 14px）此前用的是同一个错分母。
	var usable := _usable_width(screen, "穿着带抗性装备的那一屏")
	gut.p("[layout] 「身上」一行 = '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 高 %.0fpx · 内容最小高 %.0fpx · 首颗邻接按钮顶边 y=%.0f · 折叠线 y=%.0f"
		% [lbl.text, sz.x, usable, usable - sz.x, sz.y, box.get_combined_minimum_size().y,
			-1.0, fold])
	assert_lt(sz.x, usable,
		"那一行自己也不许撑破**实测**可用宽 %.0fpx（横向滚动是关掉的 → 会被裁掉）" % [usable])
	assert_lt(sz.y, 24.0, "那一行须仍是单行（换行会把「可去之处」再往下顶一行）")
	assert_true(lbl.get_global_rect().end.y <= fold,
		"武学页的核心抗性摘要应在首屏内")


## **零布局成本**：没穿带抗性的东西时，那一行是隐藏的，而**隐藏的子节点不参与 VBox 的最小尺寸计算** ——
## 故 D-21 的三条既有读数（内容最小高 / 「可去之处」首颗按钮顶边 / 三种行囊状态同一个 y）**逐值未变**。
## 本条与 `test_where_to_go_next_sits_above_the_fold` 的分工：那条守「在折叠线以上」，
## 本条守「本棒没有把它往下推」——两屏做差，差必须恰好是 0。
func test_a_hidden_body_line_costs_the_layout_nothing() -> void:
	var bare := _mount(SkeletonGameState.new_game())
	assert_eq(_exposure_text(bare), "", "前提：新游戏那一屏什么都没穿，这一行不该出现")
	var h: float = _box(bare).get_combined_minimum_size().y
	var y: float = _first_neighbor_button(bare).get_global_rect().position.y
	gut.p("[R2] 新游戏那一屏：内容最小高 %.0fpx · 「可去之处」首颗按钮顶边 y=%.0f（R2 之前同值）" % [h, y])
	assert_eq(_box(_mount(_state_owning_the_whole_catalog())).get_child_count(), BOX_CHILDREN.size(),
		"满目录那一屏 `%Box` 的子节点数也不该变（新节点是 .tscn 里的固定一个，不是运行时长出来的）")


## **X3 那条原则的第 N 个落点：屏把代价摆出来，但一颗按钮都不许禁掉。**
##
## 「身上：…畏雷 −100%」印出来之后，最自然的下一步冲动是「那就别让他穿这件」——
## 而那正是 X2 里 `greedy_near` 的死法（脚本自己替自己定了一条规则，21 次死亡里 16 次栽在这上面）。
## **罩门是不是代价，取决于他今天要去哪** —— 而屏恰恰**说不出**哪一格有雷（见本组开头那段），
## 所以这里连「屏比玩家知道得多」这个借口都不成立。
##
## **变异钉**：给带负抗性的那件装备的「配上」按钮加 `disabled = true` → 本条红。
func test_the_armor_with_a_hole_in_it_stays_pressable() -> void:
	var status_defs: Dictionary = BattleAssembler.load_libs().get("statuses", {})
	var defs := SkeletonGameState.load_item_defs()
	var checked := 0
	for slot in _resist_bearing_by_slot():
		for id in (_resist_bearing_by_slot()[slot] as Array):
			var d: LtItemDef = defs[String(id)]
			var negative := false
			for sid in d.grant_status_ids:
				var raw: Variant = status_defs.get(String(sid), null)
				if not (raw is StatusDef):
					continue
				for e in ((raw as StatusDef).resists as Dictionary):
					if int(((raw as StatusDef).resists as Dictionary)[e]) < 0:
						negative = true
			if not negative:
				continue
			var btn := _equip_area_button(_state_carrying([String(id)]), _equip_prefix(d))
			assert_not_null(btn, "前提：行装区有「配上 %s」这颗按钮" % [d.display_name])
			if btn != null:
				assert_false(btn.disabled,
					"「%s」带着一条负抗性词条，但**这只在挨那一属性的时候才是代价** —— 屏负责让他知道，不负责替他锁死（X3）"
						% [d.display_name])
				checked += 1
			# 穿上之后，「可去之处」那几颗路也一颗都不许因此禁掉（力竭那条闸另说，这里是满血的）。
			var screen := _mount(_really_equip(_state_carrying([String(id)]), String(id)))
			for button in _map_buttons(screen):
				assert_false(button.disabled,
						"穿着带罩门的装备时，通往任何一格的路都不许被禁掉 —— 屏不知道哪一格有雷，更没资格替他挑路")
	assert_gt(checked, 0, "前提：至少有一件带负抗性的装备（否则本条什么也没测）")


## **另一半今天仍然够不着 —— 这是一道「等条件变了就回来重判」的门，不是一条实现约束。**
##
## 屏之所以只印「身上：…」而**不印「破庙有雷」**，是因为那条链在 `loadout_id` 那一节断了：
## `EncounterSetup` 的单位键集里没有任何招式/属性字段，而把 `loadout_id` 变成 `skill.element` 要
## `LoadoutDef` —— 它不在 skeleton→combat 白名单里。
##
## **三条断言中任意一条红了，都意味着那个前提动了**：
##   ① combat 给遭遇模板的单位加了招式/属性字段；② `BattleAssembler` 开始认识 element（多半是开了一个
##   「这场遭遇打什么属性」的公共查询）；③ 屏自己开始在这一行里点名某一格。
## 那一刻请回到 `%ExposureLabel`，把「身上：…」接到目的地上（一行「此去或遇雷」+ 你身上的系数），
## 而不是留着这半句不管。
func test_the_other_half_of_the_element_story_is_still_out_of_reach() -> void:
	for forbidden in ["skills", "skill_ids", "element", "elements"]:
		assert_false(EncounterSetup.UNIT_KEYS.has(forbidden),
			("遭遇模板的单位如果开始带 '%s' 字段，世界屏就**够得着**「这一格的敌人打什么属性」了 —— "
			+ "那时请回到 `%%ExposureLabel`，把「身上：…」接到目的地上") % [forbidden])
	var src := FileAccess.get_file_as_string("res://labs/combat_lab/battle_assembler.gd")
	assert_gt(src.length(), 0, "前提：读得到 battle_assembler.gd")
	assert_false(src.contains("element"),
		"`BattleAssembler`（skeleton 唯一放行的那个内容装配入口）今天一次都没提过 element —— "
		+ "它一旦开出「这场遭遇打什么属性」的纯查询，本行就该从「只说你自己」升级成「说这一格对你意味着什么」")
	# ③ 屏这一行里不许出现任何 tile 的名字：「你畏雷」印在某一格旁边会被读成「这一格有雷」，
	#    而屏并不知道那件事。**半句真话在这一格比不说更坏**（S1 那条速度注脚立的同一条纪律）。
	var worn := ""
	for slot in _resist_bearing_by_slot():
		worn = String((_resist_bearing_by_slot()[slot] as Array)[0])
	var text := _exposure_text(_mount(_really_equip(_state_carrying([worn]), worn)))
	assert_ne(text, "", "前提：这一屏真有那一行")
	var grid: Variant = SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game())
	assert_true(grid != null, "前提：世界网格装配得出来")
	for t in (grid as WorldGrid).all_tiles():
		var tile: WorldTileState = t
		assert_false(text.contains(tile.display_name),
			"「身上」那一行里出现了地名「%s」—— 屏说不出哪一格有什么属性（`loadout_id → skill.element` 那一步要 `LoadoutDef`，不在白名单里），印上去就是在骗人：'%s'"
				% [tile.display_name, text])


## **行宽真上界：穷举「能同时穿在身上的带抗性词条」的全部组合，不是挑一件看着最长的猜。**
##
## **枚举的完备性来自结构而不是抽样**（S1 §二那条教训的直接继承：V-2 量的是「单穿一件」的 23 种局面，
## 而真上界要多槽在身才够得到，两棒之内同一份文件踩了两次同一个坑）：
## 这一行的长度只由「身上有哪几条带 `resists` 的词条」决定 —— 与别的装备、与站在哪一格、与可见度都无关
## （它一个 tile 字都不印，上一条门钉着）。故**按槽取「该槽里带抗性的物品 ∪ 空」的笛卡尔积**就是全集。
## 内容里再加一件带抗性的甲/佩饰，这道门的枚举自动变大，而不是悄悄漏掉它。
##
## **变异钉**：往 `UI["exposure_ward"]/["exposure_flaw"]` 里多塞几个汉字 → 撑破**实测**可用宽（620px）时本条红。
func test_longest_body_line_is_measured() -> void:
	var by_slot := _resist_bearing_by_slot()
	var slots: Array = by_slot.keys()
	slots.sort()
	var combos: Array = [[]]
	for s in slots:
		var next: Array = []
		for c in combos:
			for pick in ([""] + (by_slot[s] as Array)):
				var c2: Array = (c as Array).duplicate()
				if not String(pick).is_empty():
					c2.append(String(pick))
				next.append(c2)
		combos = next
	assert_gt(combos.size(), 1, "前提：至少枚举出「什么都不穿」以外的一种组合")
	var widest := 0.0
	var widest_text := ""
	var tallest := 0.0
	# 🔴 **AM1：分母跟着产出最宽那一行的那一屏走**（理由与「不在循环里逐屏量」的取舍同
	# `test_longest_neighbor_button_is_measured`，见 `_usable_width`）。
	var widest_screen: SkeletonWorldScreen = null
	for combo in combos:
		var state := _state_carrying(combo as Array)
		for id in (combo as Array):
			state = _really_equip(state, String(id))
		var screen := _mount(state)
		var lbl := _exposure_label(screen)
		if lbl == null or not lbl.visible:
			continue
		var sz := lbl.get_combined_minimum_size()
		tallest = maxf(tallest, sz.y)
		if sz.x > widest:
			widest = sz.x
			widest_text = lbl.text
			widest_screen = screen
	assert_gt(widest, 0.0, "前提：至少量到了一行（否则本条什么也没测）")
	assert_not_null(widest_screen, "前提：记住了产出最长那一行的那一屏（分母要量它自己的）")
	var usable := _usable_width(widest_screen, "产出最长「身上」一行的那一屏")
	gut.p("[layout] 最长「身上」一行 = '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 最高 %.0fpx · 枚举 %d 种在身组合"
		% [widest_text, widest, usable, usable - widest, tallest, combos.size()])
	assert_lt(widest, usable,
		"最长的「身上」一行 '%s' 宽 %.0fpx，撑破了**实测**可用宽 %.0fpx（横向滚动是关掉的 → 会被裁掉）"
			% [widest_text, widest, usable])
	assert_lt(tallest, 24.0, "那一行须仍是单行（换行会把「可去之处」再往下顶一行）")


# ---------- P2：回顾式战绩 —— 「这条路上会撞见的人，你放倒过几次」（2026-07-31）----------
#
# ## 这一组守的性质，与它上面那两组（D-18 匪患 / R2「身上」）**方向相反**
#
# 匪患与「身上」都是**出发前的预告**：前者复述一条掷骰规则，后者印一个静态内容标量。
# R2 卡在那条路的中段（`loadout_id → skill.element` 要 `LoadoutDef`，不在白名单上，
# 放开要改 `tools/`，第八轮判据 ④ 明令禁止），于是它只说得出「你身上带着一个畏雷的罩门」，
# 说不出「破庙会打雷」。
#
# **本组走的是另一条路：不预测，只回顾。** 屏上那个数来自 `record.defeated` ——
# 它是 `BattleSim.resolve` 真跑完之后由 `_outcome_deltas` ③ 从 `outcome.casualties.enemy` 落进存档的。
# **测量而非建模**：没有任何一步推断，故它不可能算错，也不需要任何新的跨 lab 入口。
#
# ## 本组的判据（缺一不可，前两条是出口判据的两半）
#
#   ① **差值**：屏上那个数 == state 里真实战绩记录（期望值走**独立路径**：直接读原始 JSON，
#      自己走一遍 tile → trigger → encounter → 敌方 `character.id`，再自己求和）。
#   ② **两种「零」不是同一句话**：「一场没打过」与「打过、这一格一个没放倒」必须显示成两句。
#      把它们印成同一句 = 屏把「你还没开始」与「你打不过这里」说成同一件事。
#   ③ **它读的是 `defeated` 而不是别的**：动 `wins`/`losses`/`loss_streak` 屏上一个字不许变，
#      动 `defeated` 必须变。这一条挡的是「拿一个碰巧也在长大的数糊过去」。
#   ④ **一场真仗打完，屏上那个数跟着动**（`resolve` → `advance_after_battle` → 屏，整条真路径）。
#   ⑤ **X3**：输得再惨那条路也按得动。
#
# ## 它守不到什么（诚实记账）
#
#   · **「你在这一格输过几次」这道门里一条断言都没有** —— 因为 state 里没有这个数
#     （`losses`/`loss_streak` 是整局计数，不按对手也不按格子）。屏上一个字都没提败绩，
#     故这里也无从钉起。**要它就要新增一条 WorldDelta 通道，那越过了本棒的零经济硬线。**
#   · **`defeated` 的键是「人」不是「格」**：`npc.qinghe.bailian_thug_b` 同时在竹林道埋伏与
#     黑风寨巡逻队的名册里，故这个数精确的说法是「这一格会撞见的人里你放倒过的总人次」。
#     本组的期望值也是按这个口径算的 —— 两边同一口径，不是互相掩盖：
#     `test_a_face_you_meet_on_two_roads_is_counted_once_per_road` 拿真实内容把这件事摆出来。

## 内容目录（**测试侧独立声明**，刻意不引 `SkeletonWorldEncounter` 那三个常量）：
## 期望值这一侧要走一条与产品无关的路，产品若把目录挪了而这里没跟，本组该红一次 ——
## 那正是一次显式决定，不是「两边一起悄悄搬家」。同 R2 的期望值走 `BattleAssembler` 而
## 产品走 `SkeletonGameState` 自己那份目录常量的先例。
const P2_TILES_DIR := "res://labs/world_tile_lab/data/tiles/"
const P2_TRIGGER_DIRS: PackedStringArray = [
	"res://labs/world_tile_lab/data/encounter_triggers/",
	"res://labs/crime_law_lab/data/encounter_triggers/",
]
const P2_ENCOUNTERS_DIR := "res://labs/combat_lab/data/encounters/"


## 一份原始 JSON（**不经任何产品 loader**——本组期望值那一侧的独立性就建在这一行上）。
func _raw_json(path: String) -> Dictionary:
	if not FileAccess.file_exists(path):
		return {}
	var v: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return v if typeof(v) == TYPE_DICTIONARY else {}


## 内容 ID 末段（文件名定位约定；测试侧自己写一遍，同上「独立路径」的理由）。
func _last_segment(content_id: String) -> String:
	var n: int = content_id.get_slice_count(".")
	return content_id.get_slice(".", n - 1) if n > 0 else content_id


## `enc.*` → 那一场仗**敌方**单位的 `character.id`（原始 JSON 路径，**不去重**——去重是被测行为之一，
## 在这里先去掉的话就没法证明产品真去了重）。未装配 / 触发器缺失 → 空表。
func _raw_enemies_of(enc_id: String) -> Array:
	var out: Array = []
	var trig: Dictionary = {}
	for d in P2_TRIGGER_DIRS:
		var j := _raw_json(String(d) + _last_segment(enc_id) + ".json")
		if String(j.get("id", "")) == enc_id:
			trig = j
			break
	var wired: Variant = trig.get("encounter_id", null)
	if typeof(wired) != TYPE_STRING or (wired as String).is_empty():
		return out
	var enc := _raw_json(P2_ENCOUNTERS_DIR + _last_segment(String(wired)) + ".json")
	for u in (enc.get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "enemy":
			continue
		out.append(String((unit.get("character", {}) as Dictionary).get("id", "")))
	return out


func _tile_files() -> Array:
	var dir := DirAccess.open(P2_TILES_DIR)
	if dir == null:
		return []
	var out: Array = []
	for f in dir.get_files():
		if String(f).ends_with(".json"):
			out.append(String(f))
	out.sort()
	return out


## 一格的**名册**：它挂的每张遭遇表里的敌方 `character.id`，跨遭遇去重（首次出现序）。
## 直接读磁盘上的 tile 内容而不是 state 里那份 —— 两者在本组用到的 fixture 里同源，
## 但读磁盘那份使本函数不依赖「state 是怎么造出来的」。
func _roster_of(tile_id: String) -> Array:
	var out: Array = []
	var seen: Dictionary = {}
	for fname in _tile_files():
		var t := _raw_json(P2_TILES_DIR + String(fname))
		if String(t.get("id", "")) != tile_id:
			continue
		for enc_id in (t.get("encounter_tables", []) as Array):
			for cid in _raw_enemies_of(String(enc_id)):
				if String(cid).is_empty() or seen.has(String(cid)):
					continue
				seen[String(cid)] = true
				out.append(String(cid))
	return out


## 全部 tile 名册的并集（行宽门用：给每一个可能出现的敌人都记上人次，才够得到最长那一格）。
func _every_roster_character(state: Dictionary) -> Array:
	var out: Array = []
	var seen: Dictionary = {}
	var ids: Array = ((state["world"] as Dictionary)["tiles"] as Dictionary).keys()
	ids.sort()
	for tid in ids:
		for cid in _roster_of(String(tid)):
			if seen.has(String(cid)):
				continue
			seen[String(cid)] = true
			out.append(String(cid))
	return out


## **期望的「战绩」那一格**（独立复算：名册走原始 JSON、人次直接读 `record.defeated` 的裸 dict，
## 一次都不经 `SkeletonMain._tile_tally` / `SkeletonGameState.times_defeated` / `enemy_roster`）。
func _expected_tally(state: Dictionary, tile_id: String) -> String:
	var tile: Dictionary = ((state["world"] as Dictionary)["tiles"] as Dictionary)[tile_id]
	if SkeletonGameState.bandit_disclosure(String(tile.get("visibility", ""))) == SkeletonGameState.BANDIT_HIDDEN:
		return ""
	var roster := _roster_of(tile_id)
	if roster.is_empty():
		return ""
	if int(state.get("battles_fought", 0)) <= 0:
		return String(SkeletonBattleLog.UI["tally_untested"])
	var defeated: Dictionary = (state["record"] as Dictionary)["defeated"]
	var knockdowns: int = 0
	for cid in roster:
		knockdowns += int(defeated.get(String(cid), 0))
	if knockdowns <= 0:
		return String(SkeletonBattleLog.UI["tally_no_win"])
	return String(SkeletonBattleLog.UI["tally_wins"]) % [knockdowns]


## 屏上每颗邻接按钮的 `{tile 显示名: 战绩那一格}`（用显示名当键，因为按钮上没有 tile id）。
func _tally_by_name(screen: SkeletonWorldScreen) -> Dictionary:
	var out: Dictionary = {}
	for t in _neighbor_texts(screen):
		var head := String(t).split("（")
		out[String(head[0])] = _tally_of(String(t))
	return out


## tile id → 磁盘上的 display_name（按钮上印的就是它）。
func _tile_name(tile_id: String) -> String:
	for fname in _tile_files():
		var t := _raw_json(P2_TILES_DIR + String(fname))
		if String(t.get("id", "")) == tile_id:
			return String(t.get("display_name", tile_id))
	return tile_id


## **测试侧 fixture**：把「打过 n 场」与一批战绩直接写进 state。
## 产品路径（`resolve → advance_after_battle`）另有一条门专门跑
## （`test_a_real_fight_moves_the_number_on_the_button`）—— 这里要的是**穷举**，
## 而穷举每一格都真打一仗既慢又会把「屏对不对」和「那一仗打成什么样」搅在一起。
func _with_record(state: Dictionary, fought: int, defeated: Dictionary) -> Dictionary:
	var out := state.duplicate(true)
	out["battles_fought"] = fought
	var rec: Dictionary = (out["record"] as Dictionary)["defeated"]
	for cid in defeated:
		rec[String(cid)] = int(defeated[cid])
	return out


## 本组穷举用的四份战绩 fixture（**从真实内容里取敌人 id，一个字面量都不写**）。
func _record_fixtures(base: Dictionary) -> Dictionary:
	var everyone := _every_roster_character(base)
	assert_gt(everyone.size(), 2, "前提：内容里至少有三个敌人（否则下面的 fixture 分不出档）")
	var one: Dictionary = {}
	if everyone.size() > 0:
		one[String(everyone[0])] = 1
	var many: Dictionary = {}
	for i in range(everyone.size()):
		many[String(everyone[i])] = i + 1
	return {
		"一场没打过": _with_record(base, 0, {}),
		"打过一场、谁也没放倒": _with_record(base, 1, {}),
		"放倒过一个": _with_record(base, 3, one),
		"每个敌人都放倒过若干次": _with_record(base, 40, many),
	}


## **出口判据（差值形式）**：屏上关于「你和这一格交过几次手」的说法，
## 必须逐字等于 state 里真实的战绩记录。
##
## 穷举 **4 份战绩 fixture × 5 个站位 × 3 档可见度**，每一屏上的每一颗邻接按钮都对一次。
## 期望值走**独立路径**（原始 JSON + 自己求和，见 `_expected_tally`），
## 故「产品把名册查错了」「忘了跨遭遇去重」「把 `wins` 当成 `defeated`」三种错各自都对不上。
##
## **末尾三条前提检查**：三档文案必须都真的出现过。少了任何一档，上面那一大堆 `assert_eq`
## 就是在一个恒定的失败值上互相满足 —— 那正是本仓库反复清理的「门看起来在守、但被失败值满足」。
func test_the_tally_on_a_road_equals_the_knockdowns_the_state_really_holds() -> void:
	var base := SkeletonGameState.new_game()
	var tile_ids: Array = ((base["world"] as Dictionary)["tiles"] as Dictionary).keys()
	tile_ids.sort()
	var fixtures := _record_fixtures(base)
	var fixture_names: Array = fixtures.keys()
	fixture_names.sort()
	var screens: int = 0
	var buttons: int = 0
	var seen: Dictionary = {}
	for fx_name in fixture_names:
		for stand_at in tile_ids:
			for vis in ["unknown", "rough", "known"]:
				var state: Dictionary = (fixtures[fx_name] as Dictionary).duplicate(true)
				state["player_tile"] = String(stand_at)
				for tid in tile_ids:
					(((state["world"] as Dictionary)["tiles"] as Dictionary)[tid] as Dictionary)["visibility"] = String(vis)
				screens += 1
				var got := _tally_by_name(_mount(state))
				for tid in tile_ids:
					var tname := _tile_name(String(tid))
					if not got.has(tname):
						continue     # 那一格不是本屏的邻居
					buttons += 1
					var want := _expected_tally(state, String(tid))
					seen[want] = true
					assert_eq(String(got[tname]), want,
						("'%s' · 站在 %s · 可见度 %s：通往「%s」那颗按钮上的战绩必须逐字等于"
							+ " state 里真实的战绩记录 —— 期望 '%s'，屏上 '%s'。"
							+ "这个数一旦不是查出来的，屏就在替玩家编一段他没经历过的过去")
							% [fx_name, stand_at, vis, tname, want, String(got[tname])])
	gut.p("[P2] 差值门：%d 屏 · %d 颗按钮 · 出现过的战绩文案 %s" % [screens, buttons, seen.keys()])
	assert_true(seen.has(String(SkeletonBattleLog.UI["tally_untested"])),
		"前提：枚举里必须真的出现过「一场没打过」那一档，否则上面的断言在一个空档位上互相满足")
	assert_true(seen.has(String(SkeletonBattleLog.UI["tally_no_win"])),
		"前提：枚举里必须真的出现过「打过、没放倒过」那一档")
	var had_number: bool = false
	for k in seen:
		if String(k).begins_with(String(SkeletonBattleLog.UI["tally_wins"]).split("%")[0]):
			had_number = true
	assert_true(had_number, "前提：枚举里必须真的出现过「曾放倒 N 人次」那一档")


## **判据 ②：两种「零」必须是两句不同的话。**
##
## 「一场没打过」与「打过、但这一格一个都没放倒」在 `defeated` 里都是 0 —— 这正是**最容易
## 被同一句话糊过去**的地方，而两者要玩家做的事恰好相反（去打一次 / 换套家伙再来）。
## **变异钉**：把 `tally_untested` 与 `tally_no_win` 印成同一句（或 `_tally_text` 去掉
## `battles_fought` 那一档）→ 本条红。
##
## 第三档（放倒过）一并放进来做正对照：三句必须两两不同。
func test_never_having_fought_does_not_read_like_never_having_won() -> void:
	var here := _state_standing_in_the_bamboo()
	var target := "tile.qinghe.ruined_temple"
	var roster := _roster_of(target)
	assert_gt(roster.size(), 0, "前提：破庙挂得到敌人（否则这一格根本不印战绩）")
	var tname := _tile_name(target)

	var untested := _tally_by_name(_mount(_with_record(here, 0, {})))
	var no_win := _tally_by_name(_mount(_with_record(here, 7, {})))
	var won := _tally_by_name(_mount(_with_record(here, 7, {String(roster[0]): 2})))
	gut.p("[P2] 「%s」三档：未打过='%s' · 打过没赢='%s' · 放倒过='%s'"
		% [tname, untested.get(tname, ""), no_win.get(tname, ""), won.get(tname, "")])
	for d in [untested, no_win, won]:
		assert_true((d as Dictionary).has(tname), "前提：三屏上都有通往「%s」的按钮" % [tname])
		assert_ne(String((d as Dictionary).get(tname, "")), "",
			"前提：这一格真的印了战绩（空串说明可见度闸把它挡掉了，那本条什么也没测）")
	assert_ne(String(untested[tname]), String(no_win[tname]),
		("「一场仗都没打过」与「打过、但这一格一个都没放倒」不能是同一句话 —— 两个都得到 '%s'。"
			+ "把它们说成同一件事，等于告诉一个刚被打回来的玩家「你还没试过」")
			% [untested[tname]])
	assert_ne(String(no_win[tname]), String(won[tname]),
		"「没放倒过」与「放倒过」不能是同一句话，两个都得到 '%s'" % [no_win[tname]])
	assert_ne(String(untested[tname]), String(won[tname]),
		"「没打过」与「放倒过」不能是同一句话，两个都得到 '%s'" % [untested[tname]])


## **判据 ③：它读的是 `defeated`，不是别的会长大的数。**
##
## `wins` / `losses` / `loss_streak` 三个计数在真实玩下去时**一起变大** ——
## 拿其中任何一个当那个人次，屏上照样会「有个数在长」，而那个数说的根本不是
## 「你放倒过这条路上几个人」。**变异钉**：把 `times_defeated` 换成
## `battle_record(state)["wins"]` → 本条红（前两屏应当逐字相同，实测会分叉）。
func test_the_number_moves_with_knockdowns_and_with_nothing_else() -> void:
	var here := _state_standing_in_the_bamboo()
	var target := "tile.qinghe.ruined_temple"
	var roster := _roster_of(target)
	assert_gt(roster.size(), 0, "前提：破庙挂得到敌人")
	var tname := _tile_name(target)

	var quiet := _with_record(here, 9, {})
	var noisy := quiet.duplicate(true)
	var rec: Dictionary = noisy["record"]
	rec["wins"] = 12
	rec["losses"] = 34
	rec["loss_streak"] = 5
	assert_eq(String(_tally_by_name(_mount(noisy)).get(tname, "")),
		String(_tally_by_name(_mount(quiet)).get(tname, "")),
		"胜场/败场/连败三个数一起动，这一格**一个字都不该变** —— 它说的是「放倒过谁」，不是「打过几场」")

	var knocked := _with_record(quiet, 9, {String(roster[0]): 1})
	assert_ne(String(_tally_by_name(_mount(knocked)).get(tname, "")),
		String(_tally_by_name(_mount(quiet)).get(tname, "")),
		"往 `record.defeated` 里真记一次战果，这一格必须跟着变（不变 = 它读的根本不是那张表）")


## **同一个人出现在两条路上时，两条路各记各的 —— 而同一条路上出现两次只算一次。**
##
## 这不是防御性写法，是今天的内容里**真的会发生的两件事**：
##   · `npc.qinghe.escort_looter_b` 同时挂在废弃镖局的 `escort_loot_split` 与 `escort_chain_grab` 上
##     → 不去重就把同一个人的战绩在**同一颗按钮上**算两遍；
##   · `npc.qinghe.bailian_thug_b` 同时在竹林道埋伏与黑风寨巡逻队的名册里
##     → 那是「同一个人两条路上都会遇到」，两颗按钮**都该**记上（`defeated` 的键是人不是格子）。
## **本条先从真实内容里把这两种样本找出来，找不到就前提红**（内容变了它会告诉你，而不是静默空转）。
##
## **变异钉**：`_tile_tally` 去掉 `seen` 去重 → 废镖局那一格翻倍 → 本条红。
func test_a_face_you_meet_on_two_roads_is_counted_once_per_road() -> void:
	var base := SkeletonGameState.new_game()
	var tile_ids: Array = ((base["world"] as Dictionary)["tiles"] as Dictionary).keys()
	tile_ids.sort()
	# ① 找一格：它的两张遭遇表里出现同一个 character_id（跨遭遇重复）。
	var dup_tile := ""
	var dup_cid := ""
	for tid in tile_ids:
		var raw: Array = []
		for fname in _tile_files():
			var t := _raw_json(P2_TILES_DIR + String(fname))
			if String(t.get("id", "")) != String(tid):
				continue
			for enc_id in (t.get("encounter_tables", []) as Array):
				raw.append_array(_raw_enemies_of(String(enc_id)))
		var seen: Dictionary = {}
		for cid in raw:
			if seen.has(String(cid)):
				dup_tile = String(tid)
				dup_cid = String(cid)
				break
			seen[String(cid)] = true
		if not dup_tile.is_empty():
			break
	assert_ne(dup_tile, "",
		"前提：内容里得有一格的两张遭遇表共用同一个敌人（今天是废弃镖局的 escort_looter_b）—— 没有的话这道去重门测不到东西")
	# ② 找一个人：他出现在**两格**的名册里。
	var shared_cid := ""
	var shared_tiles: Array = []
	for tid in tile_ids:
		for cid in _roster_of(String(tid)):
			var homes: Array = []
			for other in tile_ids:
				if _roster_of(String(other)).has(String(cid)):
					homes.append(String(other))
			if homes.size() >= 2:
				shared_cid = String(cid)
				shared_tiles = homes
				break
		if not shared_cid.is_empty():
			break
	assert_ne(shared_cid, "", "前提：内容里得有一个敌人出现在两格的名册里（今天是 bailian_thug_b）")
	gut.p("[P2] 跨遭遇重复：%s 的 %s · 跨格同名：%s 出现在 %s" % [dup_tile, dup_cid, shared_cid, shared_tiles])

	# ③ 去重：只记一次，不是两次。
	var one := _with_record(base, 5, {dup_cid: 3})
	var tally: Dictionary = SkeletonMain.world_context(one, {}, {})["tally"]
	assert_eq(int(tally[dup_tile]), 3,
		("「%s」在「%s」的两张遭遇表里各出现一次，但他只是**一个人** —— 放倒 3 次就是 3 人次，不是 6。"
			+ "得到 %d") % [dup_cid, dup_tile, int(tally[dup_tile])])
	# ④ 跨格：同一个人两条路上都记（他两条路上都真的会出现）。
	var shared := _with_record(base, 5, {shared_cid: 2})
	var t2: Dictionary = SkeletonMain.world_context(shared, {}, {})["tally"]
	for tid in shared_tiles:
		assert_eq(int(t2[String(tid)]), 2,
			"「%s」在「%s」的名册里，放倒过他 2 次就该在这一格记 2 人次，得到 %d"
				% [shared_cid, tid, int(t2[String(tid)])])


## **一条没人拦你的路上，不该有战绩这一格。**
##
## 两道闸各有各的理由，故各有各的断言：
##   · **`encounter_tables` 空**（清河镇）→ 那条路上根本没有可记账的人。用「未逢一胜」表达它
##     就是把「没人拦你」说成了「你打不过」——`_tile_tally` 因此用**键在不在**而不是值 0 区分。
##   · **可见度 `unknown`** → 与匪患共用同一道闸：那一档连「匪患不明」都还在说「我不知道」，
##     这时冒出一句「未逢一胜」等于替它承认了那里有敌人。
## **变异钉**：把 `_tally_text` 那两道 `return ""` 去掉任一条 → 本条红。
func test_a_road_with_nobody_on_it_keeps_quiet_about_records() -> void:
	var here := _with_record(_state_standing_in_the_bamboo(), 6, {})
	# 清河镇（无遭遇表）此刻是「明知」，与破庙（有遭遇表、粗知）同屏 —— 一个印、一个不印。
	var got := _tally_by_name(_mount(here))
	var town := _tile_name("tile.qinghe.town")
	var temple := _tile_name("tile.qinghe.ruined_temple")
	assert_true(_roster_of("tile.qinghe.town").is_empty(), "前提：清河镇挂不到任何遭遇（否则本条测的不是这件事）")
	assert_false(_roster_of("tile.qinghe.ruined_temple").is_empty(), "前提：破庙挂得到遭遇")
	assert_eq(String(got.get(town, "!")), "",
		"「%s」那条路上没有任何会拦你的人 —— 它不该印任何战绩，得到 '%s'" % [town, got.get(town, "")])
	assert_ne(String(got.get(temple, "")), "",
		"「%s」那条路上有人，这一格该印（对照组；它若也是空的，上面那条断言什么也没证明）" % [temple])

	# 可见度那道闸：把破庙压回 unknown，同一份战绩下那一格必须闭嘴。
	var hidden := _with_visibility(here, "tile.qinghe.ruined_temple", "unknown")
	assert_false(_tally_by_name(_mount(hidden)).has(temple),
		"可见度 unknown 的那一格连地名都必须隐去，战绩与匪患一起闭嘴")


## **判据 ④：打完一场真仗，屏上那个数跟着动 —— 整条路径一步不省。**
##
## `SkeletonMain.world_battle_setup`（运行时装配那份 setup 的唯一入口）
## → `SkeletonMain.battle_context`（全 lab 唯一的 `BattleSim.resolve` 调用点）
## → `SkeletonGameState.advance_after_battle`（战果落账）→ 世界屏。
## **一个 fixture 都不手搓**：屏上那个数与 `outcome.casualties.enemy` 的实际条数对账。
##
## 这一条才是「测量而非建模」的证据本身：上面那些差值门证明的是「屏没算错 state」，
## 本条证明的是「state 里那个数真的是一场仗打出来的」。
## **变异钉**：`_tile_tally` 改成返回常量 → 本条红（打完之后那个数不动）。
func test_a_real_fight_moves_the_number_on_the_button() -> void:
	var items := SkeletonGameState.load_item_defs()
	var here := _state_standing_in_the_bamboo()
	var target := "tile.qinghe.ruined_temple"
	var tname := _tile_name(target)
	var enc_id := "enc.qinghe.temple_scavenger"
	var encs: Array = (((here["world"] as Dictionary)["tiles"] as Dictionary)[target] as Dictionary).get(
		"encounter_tables", [])
	assert_true(encs.has(enc_id),
		"前提：破庙的遭遇表里挂着 %s（内容改了就该在这里红一次，而不是让下面对着空气打一仗）" % [enc_id])
	assert_eq(String(_tally_by_name(_mount(here)).get(tname, "")),
		String(SkeletonBattleLog.UI["tally_untested"]),
		"前提：开打之前那一格是「未曾交手」")

	# 找一个真能打倒对面的种子（**不写死**：内容/平衡一动，写死的种子会变成一场打不赢的仗，
	# 而那时本条会以一句莫名其妙的话红掉）。
	var fought: Dictionary = {}
	var killed: int = 0
	var used_seed: int = -1
	var roster := _roster_of(target)
	for battle_seed in range(1, 80):
		var setup := SkeletonMain.world_battle_setup(enc_id, here, items)
		assert_not_null(setup, "前提：这场遭遇装配得出来")
		if setup == null:
			return
		var report: Dictionary = SkeletonMain.battle_context(
			setup, battle_seed, SkeletonMain.BATTLE_ROLE_FIXTURE)["report"]
		var outcome: Dictionary = report.get("outcome", {})
		var by_uid: Dictionary = {}
		for u in (outcome.get("units", []) as Array):
			by_uid[String((u as Dictionary).get("id", ""))] = String((u as Dictionary).get("character_id", ""))
		var n: int = 0
		for uid in ((outcome.get("casualties", {}) as Dictionary).get("enemy", []) as Array):
			if roster.has(String(by_uid.get(String(uid), ""))):
				n += 1
		if n > 0:
			killed = n
			used_seed = battle_seed
			fought = SkeletonGameState.advance_after_battle(here, outcome)
			break
	assert_gt(killed, 0, "前提：1..79 里得有一个种子能真的打倒对面（一个都没有的话本条测不到「数会动」）")
	if killed <= 0:
		return
	var after := String(_tally_by_name(_mount(fought)).get(tname, ""))
	gut.p("[P2] seed %d 那一仗放倒 %d 人 → 「%s」那颗按钮：'%s'" % [used_seed, killed, tname, after])
	assert_eq(after, String(SkeletonBattleLog.UI["tally_wins"]) % [killed],
		("打完那一仗之后，屏上那个数必须**恰好**等于这场仗真放倒的人数（%d）——"
			+ "得到 '%s'。它多一个少一个，都是屏在替玩家改写他刚刚经历的事") % [killed, after])
	assert_ne(after, String(SkeletonBattleLog.UI["tally_untested"]),
		"打过之后不该还写着「未曾交手」")


## **X3：输得再惨，那条路也按得动。**
##
## 这一格是唯一一个会在按钮上写「你在这儿没赢过」的东西 —— 而「屏负责让他知道，
## 不负责替他决定」正是 X3 立的原则（X2 里 `greedy_near` 那条脚本自己替自己锁死了一件事，
## 21 次死亡里 16 次栽在这）。**变异钉**：给「未逢一胜」那一格的按钮加 `disabled = true` → 本条红。
func test_the_road_that_has_beaten_you_every_time_stays_pressable() -> void:
	var here := _with_record(_state_standing_in_the_bamboo(), 30, {})
	var screen := _mount(here)
	var buttons := _map_buttons(screen)
	assert_gt(buttons.size(), 0, "前提：竹林道有可去之处")
	var no_win: int = 0
	for btn in buttons:
		if _tally_of(_route_copy(btn)) == String(SkeletonBattleLog.UI["tally_no_win"]):
			no_win += 1
		assert_false(btn.disabled,
			("「%s」上写着你从没在那儿赢过 —— 那是**代价**，不是**禁令**。"
				+ "屏负责让他知道，不负责替他锁死（X3）") % [_route_copy(btn)])
	assert_gt(no_win, 0, "前提：这一屏上真的有一条写着「未逢一胜」的路（没有的话上面的断言什么也没证明）")


# ---------- Q-3：让相邻的两格互相解释（2026-07-31）----------
#
# **由来**（`reports/STAGE_REPORT_2026-07-31.md` §三「没有剧情」那一条里**做得动**的那一半）：
# 七格之间互相解释不了。屏上逐格能读到的全是**这一格自己的属性**，没有一句话把两格连起来。
# 后果最刺眼的是 P-1 加的那两格（乱葬岗 / 石佛崖）：`loot_tables` 为空 → 屏上只写「此地无可搜之物」，
# **它们是纯粹的谜**。而 Q-1 早就给过答案（`BATTLE_SPOILS` 第 ③ 条纪律：「他刚从哪儿弄来的东西」），
# 那个答案至今只活在一段注释里。
#
# ## 本组的判据形状（与 P2 战绩那一组同型，但被测的是**跨格**关系）
#
#   · **屏侧是推导，不是台词**：`_echo_parts` 在运行时从 `BATTLE_SPOILS` × `WorldGrid.loot_tables`
#     推出每一句（唯一例外 `BUILD_MANUAL_LOOT_TABLE`，它有自己那道读真 JSON 的门）。
#   · **测试侧是写死的整句 golden**，逐格逐字对。**两个方向的变异因此都红**：
#     ① 改数据不改文案（把 `abandoned_escort.json` 的 `loot_tables` 清空）→ 屏上少一句 → 红；
#     ② 改文案不改数据（把 `echo_spoils_from` 的模板改成别的意思）→ golden 对不上 → 红。
#     **这正是「比对断言的强度 = 较弱那一侧离真身有多远」要的形状**：若 golden 也用
#     `UI[...] % [从 JSON 读的地名]` 拼出来，方向 ② 会两侧一起变、永远不红。
#   · **golden 里有中文，而那不是第二份 UI 文案**：它一个字都不会被渲染（测试期望值，同 golden replay），
#     真正上屏的模板只有 `SkeletonBattleLog.UI` 那一份，缺字门扫的也是那一份。
#
# ## 分母写全套
#
# **七格一格不落**（四格有话说、三格无话可说），三格的期望值是空串 + 节点不可见 ——
# 少了那三格，「无条件挂一句」也能全绿。


## 七格的 `此地` 一行**逐字**期望值。空串 = 那一格无话可说（节点须不可见）。
##
## **为什么这里写死整句**：见本节头。**为什么覆盖全部七格**：只列有话说的四格，
## 一个「无条件对每一格都印点什么」的实现照样全绿。
const Q3_EXPECTED_HERE_ECHO := {
	"tile.qinghe.town": "",
	"tile.qinghe.bamboo_road": "",
	"tile.qinghe.blackwind_foothill": "",
	"tile.qinghe.abandoned_escort": "此地：这里搜出来的，乱葬岗打赢也掉",
	"tile.qinghe.mass_grave": "此地：打赢这里的人，掉的是废弃镖局搜出来的那一批",
	"tile.qinghe.ruined_temple": "此地：这里搜出来的，石佛崖打赢也掉 · 3 套武学要参悟的秘籍，就出在此地",
	"tile.qinghe.stone_buddha_cliff": "此地：打赢这里的人，掉的是破庙搜出来的那一批 · 3 套武学要参悟的秘籍，就出在此地",
}

const Q3_LOOT_DIR := "res://labs/loot_lab/data/loot"
const Q3_ITEM_DIR := "res://labs/loot_lab/data/items"


func _q3_echo(screen: SkeletonWorldScreen) -> Label:
	return screen.get_node("%HereEchoLabel") as Label


func _q3_standing_at(tile_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game()
	state["player_tile"] = tile_id
	return state


## **出口判据（差值形式）**：屏上关于某一格的每一句话，都必须与那一格的真实内容一致。
##
## 七格全跑，逐字对 golden。**变异钉的红字**：屏上那句话现在是假的（或者该说的那句没说）。
func test_q3_each_tile_says_exactly_what_its_own_content_says() -> void:
	var ids: Array = Q3_EXPECTED_HERE_ECHO.keys()
	ids.sort()
	var world: Dictionary = (SkeletonGameState.new_game()["world"] as Dictionary)["tiles"]
	assert_eq(ids.size(), world.size(),
		"前提：本表必须覆盖**全部** %d 格（少一格，「无条件对每一格都印点什么」的实现照样全绿）" % [world.size()])
	var spoke: int = 0
	for tid in ids:
		assert_true(world.has(String(tid)), "前提：'%s' 是真的 tile（内容改名了就该来改这张表）" % [tid])
		var label := _q3_echo(_mount(_q3_standing_at(String(tid))))
		var want: String = String(Q3_EXPECTED_HERE_ECHO[tid])
		assert_eq(label.text, want,
			("站在 %s：「此地」那一行必须逐字等于这一格真实内容推出来的那句话 —— "
				+ "期望 '%s'，屏上 '%s'。这一行一旦不是推出来的，屏就在讲一个与内容脱钩的故事")
				% [tid, want, label.text])
		assert_eq(label.visible, not want.is_empty(),
			"站在 %s：无话可说时那一行必须整行不出现（可见性与内容须同进同出）" % [tid])
		if not want.is_empty():
			spoke += 1
	gut.p("[Q3] 差值门：%d 格全跑 · %d 格有话说 · %d 格无话可说" % [ids.size(), spoke, ids.size() - spoke])
	assert_eq(spoke, 4,
		"前提：今天恰好四格有跨格关系可说（两对共用掉表）。这个数变了说明内容动了 —— 来改 golden，别改门")


## **每一句话点到的那一格，必须是玩家此刻按得到的那颗按钮。**
##
## 这是「**互相**解释」与「一条冷知识」的分界：`打赢这里的人，掉的是废弃镖局搜出来的那一批`
## 之所以是一条**能当场用**的话，是因为「废弃镖局」就在下面那份「可去之处」里 ——
## 读完抬眼就能按。若哪天有人把某一格挪远了，这句话仍然是真的，但它不再指路。
## **故这条门断言的不是真假，是可用性**，红字要照实这么说。
func test_q3_a_named_tile_is_always_one_the_player_can_walk_to_right_now() -> void:
	var base := SkeletonGameState.new_game()
	var tiles: Dictionary = (base["world"] as Dictionary)["tiles"]
	var ids: Array = tiles.keys()
	ids.sort()
	var names: Dictionary = {}          # display_name -> tile_id
	for tid in ids:
		names[String((tiles[tid] as Dictionary)["display_name"])] = String(tid)
	var mentions: int = 0
	for tid in ids:
		var state := _q3_standing_at(String(tid))
		var text: String = _q3_echo(_mount(state)).text
		if text.is_empty():
			continue
		var grid: Variant = SkeletonGameState.assemble_world_grid(state)
		assert_ne(grid, null, "前提：世界装得起来")
		var cur: WorldTileState = SkeletonGameState.find_tile(grid as WorldGrid, String(tid))
		var reachable: Dictionary = {}
		for n in (grid as WorldGrid).neighbors(cur.coords[0], cur.coords[1]):
			reachable[(n as WorldTileState).id] = true
		for nm in names:
			var other: String = String(names[nm])
			if other == String(tid) or not text.contains(String(nm)):
				continue
			mentions += 1
			assert_true(reachable.has(other),
				("站在 %s，「此地」那一行点了「%s」（%s）的名，而它**不在**此刻的「可去之处」里 —— "
					+ "那句话仍然是真的，但玩家读完够不着它，这条关系就退化成一条冷知识了。全文：'%s'")
					% [tid, nm, other, text])
	gut.p("[Q3] 相邻性门：共 %d 处点名，全部落在当屏的「可去之处」里" % [mentions])
	assert_eq(mentions, 4, "前提：今天恰好四处点名（两对格子各说一次对方）")


## **秘籍那一句的另一侧 —— 拿真 JSON 验，而不是拿我自己抄的第二张表。**
##
## 屏上那句「%d 套武学要参悟的秘籍，就出在此地」的内容端点是一行写死的常量
## （`SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE`，理由见它自己的注释：屏不加载数据）。
## 本条把它与**真内容**对上：`SkeletonGameState.BUILD_UNLOCK_SKILL` 里每一个非空 `skill.*`，
## 都必须有一本 `learn_skill_id` 指向它的秘籍**真的躺在那张掉表里**。
##
## **变异钉**：把 `leiyin_quan_pu` 从 `loot_lab/data/loot/temple_relic.json` 里删掉 →
## 本条红，红字写的是「屏上那句话现在是假的」。
func test_q3_the_manual_line_names_a_table_that_really_teaches_those_builds() -> void:
	var table_id: String = SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE
	var item_ids := _q3_items_in_loot_table(table_id)
	assert_gt(item_ids.size(), 0,
		"没在 %s 里找到 id 为 '%s' 的掉表 —— 屏上那句话指着一张不存在的表" % [Q3_LOOT_DIR, table_id])
	var taught := _q3_skills_taught_by(item_ids)
	var gated: Array = []
	for build_id in SkeletonGameState.BUILD_UNLOCK_SKILL:
		var skill: String = String(SkeletonGameState.BUILD_UNLOCK_SKILL[build_id])
		if skill.is_empty():
			continue
		gated.append(String(build_id))
		assert_true(taught.has(skill),
			("屏上那句话现在是假的：它说「要参悟的秘籍就出在此地」，而 '%s' 要的 '%s' "
				+ "在 '%s' 那张表里没有任何一本秘籍教它（表里教得了的：%s）")
				% [build_id, skill, table_id, taught.keys()])
	gated.sort()
	gut.p("[Q3] 秘籍门：'%s' 的 %d 件物品教得了 %s；挂了门限的 build %s" % [
		table_id, item_ids.size(), taught.keys(), gated])
	assert_gt(gated.size(), 0,
		"一套 build 都没挂参悟门限 —— 那句话说的「要参悟的武学」不存在，屏不该印它")
	# 屏上印的那个数就是这里数出来的这个数（屏不写死它，见 `_gated_build_count`）。
	assert_true(String(Q3_EXPECTED_HERE_ECHO["tile.qinghe.ruined_temple"]).contains(
		String(SkeletonBattleLog.UI["echo_manual_source"]) % [gated.size()]),
		"屏上那个数（%d）必须等于真的挂了门限的 build 数" % [gated.size()])


## **共用掉表那两句的另一侧 —— 直接读 tile JSON 与 `BATTLE_SPOILS`，把两条腿分开验。**
##
## 上面那条差值门已经会因为这两条腿任一条断掉而红，但它的红字说的是「屏上那句话变了」；
## 本条的红字说得出**哪一条腿断了**（同 D-21 那对门的分工：一道说清单漂了、一道说可去之处掉出去了）。
##
## **两条腿**：① 那一格打赢真的掉那张表（`BATTLE_SPOILS` × tile 的 `encounter_tables`）；
## ② 被点名的那一格真的把同一张表挂在 `loot_tables` 上（**tile JSON 原文**，不经 GameState 的装配）。
func test_q3_the_shared_faucet_claim_has_both_legs_in_real_content() -> void:
	# 「用血换」的那一格 → 「用天数换」的那一格。两对，写死是为了让**内容**这一侧动了就红。
	var pairs := {
		"tile.qinghe.mass_grave": "tile.qinghe.abandoned_escort",
		"tile.qinghe.stone_buddha_cliff": "tile.qinghe.ruined_temple",
	}
	var keys: Array = pairs.keys()
	keys.sort()
	for blood_tile in keys:
		var days_tile: String = String(pairs[blood_tile])
		var blood_raw := _q3_tile_json(String(blood_tile))
		var days_raw := _q3_tile_json(days_tile)
		var shared: Array = []
		for enc in (blood_raw["encounter_tables"] as Array):
			var table: String = String(SkeletonGameState.BATTLE_SPOILS.get(String(enc), ""))
			if not table.is_empty() and not shared.has(table):
				shared.append(table)
		assert_gt(shared.size(), 0,
			("第一条腿断了：'%s' 的遭遇一张战利品表都没挂（`BATTLE_SPOILS` 里查不到 %s）—— "
				+ "屏上「打赢这里的人，掉的是…」那句话没有依据了") % [blood_tile, blood_raw["encounter_tables"]])
		var hit: bool = false
		for table in shared:
			if (days_raw["loot_tables"] as Array).has(table):
				hit = true
		assert_true(hit,
			("第二条腿断了：'%s' 打赢掉的是 %s，而 '%s' 的 `loot_tables` 是 %s —— 两格不再共用同一张表，"
				+ "屏上那句「掉的是%s搜出来的那一批」现在是假的")
				% [blood_tile, shared, days_tile, days_raw["loot_tables"], days_raw["display_name"]])
		# 「用血换」那一格自己搜不出这张表，正是这句话值得说的原因（否则玩家没必要跑一趟）。
		assert_false((blood_raw["loot_tables"] as Array).has(shared[0]),
			"'%s' 自己就搜得出 %s 了 —— 那这句话不再是「第二个水龙头」，措辞该跟着改" % [blood_tile, shared[0]])


## **布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）。
## 七格各量一次：这一行必须仍是**单行**，且不许撑破可用宽（横向滚动是关掉的 → 撑破 = 被裁掉）。
## 🔴 **可用宽是实测的 620px，不是 `VIEW_W − 12 = 628`**（AK1 立、AM1 改到这里；见 `_usable_width`）。
func test_q3_the_here_echo_line_fits_on_one_line_everywhere() -> void:
	var ids: Array = Q3_EXPECTED_HERE_ECHO.keys()
	ids.sort()
	var widest: float = 0.0
	var widest_text: String = ""
	var tallest: float = 0.0
	var widest_screen: SkeletonWorldScreen = null
	for tid in ids:
		var screen := _mount(_q3_standing_at(String(tid)))
		var label := _q3_echo(screen)
		if label.text.is_empty():
			continue
		var sz := label.get_combined_minimum_size()
		tallest = maxf(tallest, sz.y)
		if sz.x > widest:
			widest = sz.x
			widest_text = label.text
			widest_screen = screen
	assert_gt(widest, 0.0, "前提：至少量到了一行（否则本条什么也没测）")
	assert_not_null(widest_screen, "前提：记住了产出最长那一行的那一格（分母要量它自己的）")
	var usable := _usable_width(widest_screen, "产出最长「此地」行的那一格")
	gut.p("[layout] 最长「此地」行 = '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 最高 %.0fpx"
		% [widest_text, widest, usable, usable - widest, tallest])
	assert_lt(widest, usable,
		"最长的「此地」行 '%s' 宽 %.0fpx，撑破了**实测**可用宽 %.0fpx" % [widest_text, widest, usable])
	assert_lt(tallest, 24.0, "「此地」行须仍是单行（≥24px = 12 号字换了行 → 会把底下每一区往下顶一行）")


## **无话可说的那三格，一个像素都不该多花**（`visible = false` 的子节点不参与 VBox 的最小尺寸计算）。
##
## 新游戏那一屏站的正是清河镇 —— 它是三格里的一格，故本文件既有的三条读数
## （新游戏内容最小高 488px / 「可去之处」首颗按钮顶边 y=68）在 Q-3 之后逐值不变。
## 这里把「隐藏节点不吃布局」这条前提单独钉一次，并顺手量出**有话说**的那一格多花了多少。
func test_q3_saying_nothing_costs_nothing() -> void:
	var quiet := _box(_mount(SkeletonGameState.new_game())).get_combined_minimum_size().y
	assert_eq(quiet, NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING,
		("清河镇无话可说 → 隐藏的 `%%HereEchoLabel` 不得参与 VBox；含清河烧饼真实目录行的"
			+ "中性基线为 %.0fpx，得到 %.0f")
			% [NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING, quiet])
	var loud := _box(_mount(_q3_standing_at("tile.qinghe.mass_grave"))).get_combined_minimum_size().y
	gut.p("[layout] 有话说的那一格（乱葬岗）内容最小高 = %.0fpx（无话可说 %.0fpx，多 %.0fpx）" % [loud, quiet, loud - quiet])
	var loud_label := _q3_echo(_mount(_q3_standing_at("tile.qinghe.mass_grave")))
	assert_true(loud_label.visible and not loud_label.text.is_empty(),
		"乱葬岗必须真的长出此地行；两格 market_access 不同，不能拿整屏高度跨格相减")


# ---------- Q-3 的读数来源：真 JSON（不经任何一层 skeleton 的装配） ----------

## tile JSON 原文（`world_tile_lab/data/tiles/`）。**刻意不走 `SkeletonGameState`**：
## 那条路会把 tile 过一遍 `WorldTileState` 的归一化，而本节要的正是「内容文件里到底写了什么」。
func _q3_tile_json(tile_id: String) -> Dictionary:
	for path in _q3_json_files("res://labs/world_tile_lab/data/tiles"):
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if parsed is Dictionary and String((parsed as Dictionary).get("id", "")) == tile_id:
			return parsed
	fail_test("在 world_tile_lab/data/tiles 里找不到 tile '%s'" % [tile_id])
	return {}


## 一张掉表里会掉出来的全部 `item.*`（`entries[].item_id` + `guaranteed[]`）。找不到该表 → 空。
func _q3_items_in_loot_table(table_id: String) -> Array:
	for path in _q3_json_files(Q3_LOOT_DIR):
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if not (parsed is Dictionary) or String((parsed as Dictionary).get("id", "")) != table_id:
			continue
		var out: Array = []
		for e in ((parsed as Dictionary).get("entries", []) as Array):
			var iid: String = String((e as Dictionary).get("item_id", ""))
			if not iid.is_empty() and not out.has(iid):
				out.append(iid)
		for iid in ((parsed as Dictionary).get("guaranteed", []) as Array):
			if not out.has(String(iid)):
				out.append(String(iid))
		out.sort()
		return out
	return []


## 这几件物品里，秘籍教得了哪几门功法（`learn_skill_id`）→ `{skill_id: item_id}`。
func _q3_skills_taught_by(item_ids: Array) -> Dictionary:
	var out: Dictionary = {}
	for path in _q3_json_files(Q3_ITEM_DIR):
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if not (parsed is Dictionary):
			continue
		var iid: String = String((parsed as Dictionary).get("id", ""))
		if not item_ids.has(iid):
			continue
		var skill: String = String((parsed as Dictionary).get("learn_skill_id", ""))
		if not skill.is_empty():
			out[skill] = iid
	return out


func _q3_json_files(dir: String) -> Array[String]:
	var out: Array[String] = []
	var da := DirAccess.open(dir)
	if da == null:
		return out
	da.list_dir_begin()
	var fn := da.get_next()
	while fn != "":
		if not da.current_is_dir() and fn.ends_with(".json"):
			out.append(dir.path_join(fn))
		fn = da.get_next()
	da.list_dir_end()
	out.sort()
	return out


# ---------- Q-4：让玩家在挑战 boss 之前，知道它怕什么（2026-07-31）----------
#
# ## 由来：一条早就存在、却从来没上过屏的机制关系
#
# `npc.qinghe.chen_yu.oneshot`（元素一击·奔雷破罡）之所以打得动金刚尊者，机制来源是
# **boss 单位自己挂着 `status.qinghe.jingang_bufang`**（`resists.thunder = −10000`）。
# R2 把这条词条挂在**玩家**身上时的那个数印出来了（「身上：…畏雷 −100%」）；
# 挂在 **boss** 身上的那一份 —— 也就是唯一真正撑起 charter 那句「换一套 build」的那一份 ——
# 直到本棒之前一个字都没上过屏。Q-3 §五把它判成「最便宜的一棒」：链是通的、只差一个 `world_context` 键。
#
# ## 这一组与 R2 那一组的关系：**同一条读法、两个主语**
#
# 两行的正文（词条名 + 抗/畏 + 带符号百分数）是**同一段代码**产的
# （`SkeletonMain._resist_rows` + `SkeletonWorldScreen._resist_parts`），唯一的差别是谁提供 status id：
# 玩家那边是装备投影，boss 那边是 `SkeletonWorldEncounter.enemy_status_ids` 读遭遇模板。
# **故本组不重复验换算与措辞**（R2 那七条门已经在验了），只验三件 R2 验不到的事：
#   ① **主语没串**（那一行说的是 boss 挂着的，不是玩家挂着的）；
#   ② **它是查出来的**（11 个 `enc.*` 逐个对真 JSON，且空目录时整行消失）；
#   ③ **诚实边界真的印在屏上**（「你这一套打不打得出雷，此处不知」与那个数同生共死）。
#
# ## 分母写全套，以及一条**做不到**的事（照实说在这里，不藏在报告里）
#
# 差值门的分母：**7 格 × 站位**（只有破庙印，其余六格必须整行不出现）
# ＋ **13 个装配好的 `enc.*`**（`_encounter_resist_rows` 逐个对原始 JSON，实测 1 有 / 12 无）。
#
# ## 🔴 一条我先做错、被变异钉逼出来的事（这一段是本组最该被读的部分）
#
# 上面那两条差值门**验的是「今天对不对」，验不到「有没有在查」**：全仓只有**一个** boss，
# 于是一张**逐场照抄今天内容**的写死表（只对 boss 那一场返今天正确的那一条、其余返空）与真值逐条相同。
# **变异钉 M2 实测：那种表在七格门与 13 遭遇门上全绿。**
# 站位那一条也挡不住它（它照抄 `here` 闸就行），空目录那一条也挡不住（它照抄那道早退就行）——
# **M10 把这两道闸都照抄进一句写死的整句，实测只被一条门抓到。**
#
# 那一条是 `test_q4_the_numbers_follow_the_catalog_they_were_looked_up_from`：
# **换一份词条目录喂进去**（那两份本来就是 `world_context` 的参数，从真实注入口喂一份不同的内容），
# 屏上那个名字/属性/正负/百分数必须**整句跟着换**。一句常量在它面前活不下来，
# 无论它把别的闸抄得多像。**「多输入」不等于「多内容」——这是本组学到的东西。**


func _q4_label(screen: SkeletonWorldScreen) -> Label:
	return screen.get_node_or_null("%BossExposureLabel") as Label


## 屏上「强敌身上」那一行的**实际文案**（隐藏 = 空串，同 `_exposure_text` 的口径）。
func _q4_text(screen: SkeletonWorldScreen) -> String:
	var lbl := _q4_label(screen)
	if lbl == null or not lbl.visible:
		return ""
	return lbl.text


## 一份站在指定格上的 state（同 `_q3_standing_at`；站在破庙 = 「挑战」按钮可按的那一屏）。
func _q4_standing_at(tile_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game()
	state["player_tile"] = tile_id
	return state


## **独立路径**：一份 `enc.*` 里**敌方**单位挂着的 `status.*`（原始 JSON，一次都不经
## `SkeletonWorldEncounter` / `EncounterSetup` / 任何一层 skeleton 的装配）。**刻意不去重** ——
## 去重是被测行为之一，在这里先去掉就没法证明产品真去了重。
func _q4_raw_enemy_status_ids(enc_id: String) -> Array:
	var out: Array = []
	var trig: Dictionary = {}
	for d in P2_TRIGGER_DIRS:
		var j := _raw_json(String(d) + _last_segment(enc_id) + ".json")
		if String(j.get("id", "")) == enc_id:
			trig = j
			break
	var wired: Variant = trig.get("encounter_id", null)
	if typeof(wired) != TYPE_STRING or (wired as String).is_empty():
		return out
	var enc := _raw_json(P2_ENCOUNTERS_DIR + _last_segment(String(wired)) + ".json")
	for u in (enc.get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "enemy":
			continue
		for s in ((unit.get("character", {}) as Dictionary).get("statuses", []) as Array):
			out.append(String((s as Dictionary).get("status_id", "")))
	return out


## 全部 `enc.*` 触发器 id（两个 lab 的 `data/encounter_triggers/` 原文，按 id 字典序 = 确定性）。
## **分母就是它**：本组那条遭遇差值门跑满这张表，而不是只跑 boss 那一个。
func _q4_every_enc_id() -> Array:
	var out: Array = []
	for d in P2_TRIGGER_DIRS:
		var da := DirAccess.open(String(d))
		if da == null:
			continue
		for f in da.get_files():
			if not String(f).ends_with(".json"):
				continue
			var j := _raw_json(String(d) + String(f))
			var id: String = String(j.get("id", ""))
			if not id.is_empty() and not out.has(id):
				out.append(id)
	out.sort()
	return out


## **独立路径**：一份 `enc.*` 的敌方词条 → 屏上那几截应该长什么样（`[[perk_name, element, percent]]`）。
## `StatusDef` 走 `BattleAssembler.load_libs()["statuses"]`（**产品走 `SkeletonGameState.load_status_resists`
## 自己钉的目录常量**，两条路），百分数走 `_percent_of`（**独立复算，不调产品那个函数** ——
## R2 的 M3 变异钉证明过：调了它，「丢掉符号」这个变异会两边一起动、永远不红）。
func _q4_expected_rows(enc_id: String) -> Array:
	var status_defs: Dictionary = BattleAssembler.load_libs().get("statuses", {})
	var out: Array = []
	var seen: Dictionary = {}
	for sid in _q4_raw_enemy_status_ids(enc_id):
		if seen.has(String(sid)):
			continue
		seen[String(sid)] = true
		var raw: Variant = status_defs.get(String(sid), null)
		if not (raw is StatusDef):
			continue
		var def: StatusDef = raw
		var elements: Array = (def.resists as Dictionary).keys()
		elements.sort()
		for e in elements:
			var bp: int = int((def.resists as Dictionary)[e])
			if bp == 0:
				continue
			out.append([def.display_name, String(e), _percent_of(bp)])
	return out


## 那几截 → 屏上那一整行应该长什么样（含末尾那半句诚实边界）。空 = 整行不该出现。
## 模板本身仍取自 `SkeletonBattleLog.UI`（同 `_expected_exposure_text` 的分工：本门验的是**数据**，
## 换个说法不该红、换个数字必须红；「措辞改了要红」那一半由下面那条写死整句的 golden 门担）。
func _q4_expected_text(enc_id: String) -> String:
	var rows := _q4_expected_rows(enc_id)
	if rows.is_empty():
		return ""
	var parts: PackedStringArray = []
	var elements: PackedStringArray = []
	for r in rows:
		var row: Array = r
		var el: String = String(SkeletonBattleLog.ELEMENT_TEXT.get(String(row[1]), row[1]))
		parts.append(String(SkeletonBattleLog.UI[
				"exposure_ward" if int(row[2]) > 0 else "exposure_flaw"]) % [String(row[0]), el, int(row[2])])
		if not elements.has(el):
			elements.append(el)
	parts.append(String(SkeletonBattleLog.UI["boss_exposure_blind"]) % [
		String(SkeletonBattleLog.UI["loot_sep"]).join(elements)])
	return String(SkeletonBattleLog.UI["boss_exposure"]) % [
		String(SkeletonBattleLog.UI["equip_sep"]).join(parts)]


## **出口判据（差值形式）·第一条腿：屏上关于「boss 怕什么」的说法，逐字等于那个 boss 单位
## 真实挂着的 status 与它的 `resists` 系数。**
##
## **七格一格不落**（分母写全套）：只有破庙那一屏该有这一行，其余六格必须整行不出现 ——
## 少了那六格，「无条件印一句」也能全绿。
##
## **变异钉**：把这一行写死成常量且恒显示 → 六格红；`ward` 判据反过来（抗/畏互换）→ 破庙那格红；
## `resist_percent` 丢符号 → 破庙那格红（−100% 变 +100%）；
## `enemy_status_ids` 取 player 侧而不是 enemy 侧 → 破庙那格红（陈羽身上没有那条词条）。
func test_q4_the_screen_says_exactly_what_the_boss_really_carries() -> void:
	var tiles: Dictionary = (SkeletonGameState.new_game()["world"] as Dictionary)["tiles"]
	var ids: Array = tiles.keys()
	ids.sort()
	var want_here := _q4_expected_text(SkeletonGameState.BOSS_ENC)
	assert_ne(want_here, "",
		("前提：'%s' 那一场的敌方单位真的挂着带 `resists` 的词条 —— 若哪天不挂了，Q-3 §五说的那条"
			+ "「最便宜的一棒」就不成立了，该来改这道门（并把这件事写进报告），而不是让它对着空气全绿")
			% [SkeletonGameState.BOSS_ENC])
	var spoke: int = 0
	for tid in ids:
		var here: bool = String(tid) == SkeletonGameState.BOSS_TILE
		var want: String = want_here if here else ""
		var got := _q4_text(_mount(_q4_standing_at(String(tid))))
		assert_eq(got, want,
			("站在 %s：「强敌身上」那一行必须逐字等于**那个 boss 单位真实挂着的 status 与它的 resists 系数** —— "
				+ "期望 '%s'，屏上 '%s'。这一行说反了、指错了人或凭空多出来，屏就在骗人："
				+ "玩家会为了一个不存在的罩门去刷一本秘籍、换一套 build")
				% [tid, want, got])
		if not got.is_empty():
			spoke += 1
	gut.p("[Q4] 差值门：%d 格全跑 · %d 格印了「强敌身上」· 那一行 = '%s'" % [ids.size(), spoke, want_here])
	assert_eq(spoke, 1,
		"前提：今天恰好只有 boss 那一格印这一行（`here` 那道闸）。这个数变了 = 闸动了，来改门是一次显式决定")


## **出口判据·第二条腿：那句话的措辞一旦与内容脱钩，也要红。**
##
## 上一条的期望值是用 `SkeletonBattleLog.UI` 的模板拼出来的 —— 于是「改文案不改数据」那个方向
## **两侧会一起变、永远不红**（Q-3 §六 M3 记的正是这件事）。本条的 golden 是**写死的整句**，
## 它一个字都不会被渲染（测试期望值，同 golden replay），真正上屏的模板仍只有 `battle_log.gd` 那一份。
##
## **变异钉**：把 `UI["exposure_flaw"]` 的「畏」改成「抗」、或删掉 `boss_exposure_blind` 那半句 → 本条红。
func test_q4_the_sentence_on_screen_is_the_one_we_meant_to_write() -> void:
	var got := _q4_text(_mount(_q4_standing_at(SkeletonGameState.BOSS_TILE)))
	assert_eq(got, "强敌身上：金刚不坏（罩门畏雷） 畏雷 -100% · 你这一套打不打得出雷，此处不知",
		("屏上那一整句变了。**这不是一道措辞洁癖门**：它守的是「改文案不改数据」那个方向 —— "
			+ "上一条的期望值也是拿 `UI` 模板拼的，模板一改两侧一起变、永远不红。得到 '%s'") % [got])


## **它是查出来的，不是碰巧写对的常量（之一）：11 个 `enc.*` 逐个对真 JSON。**
##
## `SkeletonMain._encounter_resist_rows` 刻意收 `enc_id` 而不是「boss」，正是为了让这道门跑满全部触发器：
## 绝大多数遭遇的敌人**不挂任何带 `resists` 的词条**（那几条必须是空表），
## 而 boss 那一场必须逐字对上。**两个方向都要有样本**（否则这道门可能只测到了「恒空」或「恒非空」）。
##
## ⚠️ **它抓得到什么、抓不到什么**（变异钉实测，别把它读成一道它不是的门）：
## 抓得到「只对某几场返回常量」「取错了 side」「漏了跨单位去重」；
## **抓不到「逐场照抄今天内容」的写死表**（M2 实测全绿 —— 全仓只有一个 boss，那张表与真值逐条相同）。
## 那一种由 `test_q4_the_numbers_follow_the_catalog_they_were_looked_up_from` 独家承担。
func test_q4_every_encounter_reports_exactly_the_perks_its_own_template_carries() -> void:
	var names := SkeletonGameState.load_status_names()
	var resists := SkeletonGameState.load_status_resists()
	var enc_ids := _q4_every_enc_id()
	assert_gt(enc_ids.size(), 1, "前提：读得到不止一个 `enc.*` 触发器（分母塌成 1 的话本条什么也没测）")
	var with_rows: int = 0
	var without_rows: int = 0
	var shown: Array = []
	for enc_id in enc_ids:
		var want := _q4_expected_rows(String(enc_id))
		var got: Array = SkeletonMain._encounter_resist_rows(String(enc_id), names, resists)
		var flat: Array = []
		for row in got:
			var e: Dictionary = row
			flat.append([String(e.get("perk_name", "")), String(e.get("element", "")),
				int(e.get("percent", 0))])
		assert_eq(flat, want,
			("'%s' 这一场的敌方词条抗性必须逐条等于它自己那份模板里写的 —— 期望 %s，得到 %s。"
				+ "对不上 = 那张表不是查出来的（写死了、指错了侧、或漏了跨单位去重）")
				% [enc_id, want, flat])
		if want.is_empty():
			without_rows += 1
		else:
			with_rows += 1
			shown.append("%s → %s" % [enc_id, want])
	gut.p("[Q4] 遭遇门：%d 个 `enc.*` 全跑 · %d 个敌方带抗性词条 / %d 个不带" % [
		enc_ids.size(), with_rows, without_rows])
	for s in shown:
		gut.p("      " + String(s))
	assert_gt(with_rows, 0, "前提：至少有一场遭遇的敌人带抗性词条（否则这道门只测到了「恒空」）")
	assert_gt(without_rows, 0, "前提：至少有一场不带（否则这道门只测到了「恒非空」）")


## **它是查出来的，不是碰巧写对的常量（之二）：词条目录读不出来时，这一行必须整行消失。**
##
## `world_context` 的两份词条目录有默认值 `{}`（Main `_ready` 加载失败时就是这个值），
## 约定是**不编数、不留半句话**（同 `_preview_of` 的空 dict 档 / R2 那一行的降级）。
## **这是本组唯一能把「一句写死的整句」逼出来的量法**：一个常量不会因为目录空了就消失。
##
## `status_names` 单独空掉是另一档：词条名退回裸 `status.*` id（`_perk_name` 的兜底哲学），
## **那一行仍在**（漏一份中文要在界面上一眼可见，而不是变成一句沉默的谎）。两档都钉。
func test_q4_a_missing_catalog_makes_the_line_vanish_instead_of_lying() -> void:
	var state := _q4_standing_at(SkeletonGameState.BOSS_TILE)
	assert_ne(_q4_text(_mount(state)), "", "前提：正常目录下那一行是在的")
	var blind := _q4_text(_mount_with_status_catalogs(state, SkeletonGameState.load_status_names(), {}))
	assert_eq(blind, "",
		("词条抗性目录读不出来时，「强敌身上」那一行必须**整行不出现** —— 不编数、不留半句话。"
			+ "得到 '%s'（非空 = 屏上那句话根本不是从目录里查出来的）") % [blind])
	var nameless := _q4_text(_mount_with_status_catalogs(state, {}, SkeletonGameState.load_status_resists()))
	assert_ne(nameless, "",
		"只有中文名表缺失时那一行仍该在（词条名退回裸 `status.*` id）—— 漏一份中文要一眼可见，不是静默消失")
	assert_true(nameless.contains("status."),
		"名字表缺失时应当看得见裸 `status.*` id（那是刺眼的、可发现的降级），得到 '%s'" % [nameless])


## **诚实边界：屏说得出「他挂着一条对雷 −100% 的词条」，说不出「你打不打得出雷」。**
##
## 这两句的差别是**一次建模**：后者要 `loadout_id → LoadoutDef → SkillDef.element`（`LoadoutDef`
## 不在白名单，R2 撞的那堵墙，裁决未回）、要 `DamagePipeline` 把万分比换算成伤害（禁入名单）、
## 要真跑一场（ADR-0005 #9 红线）。**三样都不在展示链上。**
## 不印那半句，上一句就会被读成「换套 build 就能赢」—— 而屏并不知道那件事。
##
## 两条断言各挡一种滑坡：① 那半句与那个数同生共死；② 屏不提任何武学的名字（那等于在推荐一套）。
##
## **变异钉**：把 `boss_exposure_blind` 那一截从 `_refresh_boss_exposure` 里删掉 → ① 红。
func test_q4_the_screen_admits_it_does_not_know_whether_you_can_exploit_it() -> void:
	var text := _q4_text(_mount(_q4_standing_at(SkeletonGameState.BOSS_TILE)))
	assert_ne(text, "", "前提：破庙那一屏真有这一行")
	var blind_head: String = String(SkeletonBattleLog.UI["boss_exposure_blind"]).split("%")[0]
	assert_true(text.contains(blind_head),
		("那一行印了 boss 的罩门，却没印「你这一套打不打得出它，此处不知」那半句 —— "
			+ "少了它，这句话会被读成「换套 build 就能赢」，而屏说不出那件事"
			+ "（`loadout_id → SkillDef.element` 要 `LoadoutDef`，不在白名单上）。全文：'%s'") % [text])
	for build_id in SkeletonBattleLog.BUILD_NAME:
		assert_false(text.contains(String(SkeletonBattleLog.BUILD_NAME[build_id])),
			("「强敌身上」那一行里出现了武学名「%s」 —— 那是在替玩家挑一套 build，"
				+ "而屏连「那一套打不打得出雷」都不知道。全文：'%s'")
				% [SkeletonBattleLog.BUILD_NAME[build_id], text])


## **主语没串：这一行说的是 boss 挂着的，不是玩家挂着的。**
##
## 两行的正文是**同一段代码**产的（`_resist_rows` + `_resist_parts`），故「读错了对象」这种错
## 在这里长这样：玩家什么都没穿，而「强敌身上」一并空掉；或者玩家穿上授予同一条词条的那件甲之后，
## 两行**变成了同一句**。本条把这两种都钉住，并顺手验一件正面的事 ——
## 同一条词条在两行里的那一截**逐字相同**（共用那段代码的可观测后果）。
func test_q4_the_boss_line_and_the_body_line_do_not_swap_subjects() -> void:
	var bare := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	assert_eq(_exposure_text(bare), "", "前提：新游戏什么都没穿，「身上」那一行不该出现")
	assert_ne(_q4_text(bare), "",
		"玩家什么都没穿，而「强敌身上」那一行说的是 boss —— 它必须照样在（不在 = 它读的是玩家那份投影）")
	# 找一件授予「boss 也挂着的那条词条」的装备：穿上它之后两行都在，且**不是同一句**。
	var boss_perks: Dictionary = {}
	for row in SkeletonMain._encounter_resist_rows(SkeletonGameState.BOSS_ENC,
			SkeletonGameState.load_status_names(), SkeletonGameState.load_status_resists()):
		boss_perks[String((row as Dictionary).get("perk_id", ""))] = true
	var defs := SkeletonGameState.load_item_defs()
	var twin := ""
	for id in _equippable_ids():
		for sid in (defs[String(id)] as LtItemDef).grant_status_ids:
			if boss_perks.has(String(sid)):
				twin = String(id)
	assert_ne(twin, "",
		"前提：目录里得有一件装备授予 boss 也挂着的那条词条（今天是玄武重甲 ↔ 金刚不坏）—— 没有它，「两行会不会串成一句」这件事没有样本")
	var state := _really_equip(_state_carrying([twin]), twin)
	state["player_tile"] = SkeletonGameState.BOSS_TILE
	var worn := _mount(state)
	var mine := _exposure_text(worn)
	var his := _q4_text(worn)
	gut.p("[Q4] 同一条词条两个主语：身上 = '%s' · 强敌身上 = '%s'" % [mine, his])
	assert_ne(mine, "", "前提：穿上那件之后「身上」那一行出现了")
	assert_ne(his, "", "前提：「强敌身上」那一行仍在")
	assert_ne(mine, his,
		("玩家身上与 boss 身上挂着同一条词条时，两行**不能是同一句话** —— "
			+ "分不出主语的话，玩家会以为屏在说他自己（或反过来）。两行都得到 '%s'") % [mine])
	# 正面：共用那段渲染的可观测后果 —— 同一条词条的那一截逐字相同。
	var his_body: String = his.substr(String(SkeletonBattleLog.UI["boss_exposure"]).split("%")[0].length())
	var mine_body: String = mine.substr(String(SkeletonBattleLog.UI["exposure"]).split("%")[0].length())
	assert_true(his_body.begins_with(mine_body),
		("同一条词条在两行里的那一截应当逐字相同（两行共用 `_resist_rows` + `_resist_parts`）—— "
			+ "不同 = 有人给其中一行另写了一份换算或措辞。身上 '%s' vs 强敌身上 '%s'") % [mine_body, his_body])


## **布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」），
## 并且**把「没走的那条路要花多少」也量出来** —— 本仓「优先塞进既有那一行」的既定路在这里是
## `%BossLabel`。Q-3 §9.3 的教训是：同一条纪律在短读数上对、在整句上可能给相反答案，**所以要量两次**。
##
## **变异钉**：往 `UI["boss_exposure"]`/`["boss_exposure_blind"]` 里多塞十几个汉字 → 撑破**实测**可用宽（620px）时本条红。
func test_q4_the_boss_line_is_measured_and_so_is_the_line_it_did_not_join() -> void:
	var screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	var lbl := _q4_label(screen)
	assert_not_null(lbl, "前提：`%BossExposureLabel` 这个节点还在")
	if lbl == null:
		return
	assert_true(lbl.visible, "前提：破庙那一屏这一行是可见的")
	var sz := lbl.get_combined_minimum_size()
	# 「接在 `%BossLabel` 末尾会是多宽」—— 拿**同一个 Label** 当尺子量一次（同字体同 theme 同口径），
	# 量完把文案放回去，屏上一个字都不变。
	var boss_label := screen.get_node("%BossLabel") as Label
	var alone: float = boss_label.get_combined_minimum_size().x
	var kept: String = boss_label.text
	boss_label.text = kept + String(SkeletonBattleLog.UI["equip_sep"]) + lbl.text.substr(
		String(SkeletonBattleLog.UI["boss_exposure"]).split("%")[0].length())
	var joined: float = boss_label.get_combined_minimum_size().x
	boss_label.text = kept
	var box := _box(screen)
	var first := _first_neighbor_button(screen)
	var fold := _fold_line(screen)
	# 🔴 **AM1：分母换成实测**（见 `_usable_width`）。
	# ⚠ **下面第二行印的那个 `joined` 是全屏余量最薄的一处（606px ⇒ 真余量 14px），
	#    而它至今不是一条断言** —— 本条只 `assert_gt(joined, sz.x)`（「接上去确实更宽」），
	#    从来没有任何门拿它比过可用宽。**AM1 没有把它变成断言**：它量的是一条**没有走的**排版
	#    （屏上不存在这一行），拿一条不存在的行去红一道门，是给未来的人一个读不懂的红字。
	#    它是「下一次有人想把这半句接回 `%BossLabel`」时要先读的那个数，故只印、不判。
	var usable := _usable_width(screen, "破庙那一屏")
	gut.p("[layout] 「强敌身上」一行 = '%s'，宽 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 最高 %.0fpx"
		% [lbl.text, sz.x, usable, usable - sz.x, sz.y])
	gut.p("[layout] 没走的那条路（接在 %%BossLabel 末尾）：那一行自己 %.0fpx → 接上之后 %.0fpx（**实测可用 %.0fpx，余 %.0fpx —— 全屏最薄，且它不是一条断言**）"
		% [alone, joined, usable, usable - joined])
	gut.p("[layout] 破庙那一屏：内容最小高 %.0fpx · 「可去之处」首颗按钮顶边 y=%.0f · 折叠线 y=%.0f · %%Back 底边 y=%.0f"
		% [box.get_combined_minimum_size().y,
			-1.0 if first == null else first.get_global_rect().position.y, fold,
			(screen.get_node("%Back") as Button).get_global_rect().end.y])
	# **「强敌」这一区在折叠线的哪一侧** —— 这是「玩家在哪一刻读到它」那个问题的可测形式。
	# **它不是本棒造成的**（`%BossLabel`/`%BossFight` 自 S3 起就在这个位次上），但本棒把一句话
	# 挂在了那里，故必须把这个位置照实量出来、写进报告，而不是含糊说「就在挑战按钮旁边」。
	# **刻意不写成断言**：这一区在折叠线以下是 D-21 重排时的**既定结论**（上半段只保证
	# 「可去之处」在线上），拿它当门会把一条既有设计判成回归。
	var y_boss: float = boss_label.get_global_rect().position.y
	var y_fight: float = (screen.get_node("%BossFight") as Button).get_global_rect().position.y
	gut.p("[layout] 「强敌」这一区：名字行顶边 y=%.0f · 「强敌身上」顶边 y=%.0f · 「挑战」按钮顶边 y=%.0f（折叠线 y=%.0f → %s）"
		% [y_boss, lbl.get_global_rect().position.y, y_fight, fold,
			"三行都在线上" if y_fight <= fold else "要往下滚一段才看得到"])
	assert_lt(sz.x, usable,
		"「强敌身上」那一行 '%s' 宽 %.0fpx，撑破了**实测**可用宽 %.0fpx（横向滚动是关掉的 → 会被裁掉）"
			% [lbl.text, sz.x, usable])
	assert_lt(sz.y, 24.0, "那一行须仍是单行（换行会把「挑战」按钮再往下顶一行）")
	assert_gt(joined, sz.x,
		"前提：接在既有那一行末尾**确实更宽**（不然「为什么不接」这个决定没有依据）")
	assert_not_null(first, "前提：这一屏有「可去之处」按钮")
	if first != null:
		assert_true(first.get_global_rect().end.y <= fold,
			"多了这一行之后，「可去之处」第一颗按钮的底边 y=%.0f 越过了折叠线 y=%.0f"
				% [first.get_global_rect().end.y, fold])


## **没站在 boss 那一格的每一屏，一个像素都不该多花**（`visible = false` 的子节点不参与
## VBox 的最小尺寸计算）。新游戏站的是清河镇，故本文件既有的三条读数（488 / 496 / y=68）逐值不变；
## 这里把「隐藏节点不吃布局」这条前提单独钉一次，并顺手量出**站到破庙**多花了多少。
##
## **变异钉**：去掉 `here` 那道闸（改成 `has_boss and not _boss_exposure.is_empty()`）→ 本条红
## （新游戏那一屏会从 488 长到 504），同时上面那条七格差值门也红。
func test_q4_standing_somewhere_else_costs_nothing() -> void:
	var quiet := _box(_mount(SkeletonGameState.new_game())).get_combined_minimum_size().y
	assert_eq(quiet, NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING,
		("没站在破庙 → 隐藏的 `%%BossExposureLabel` 不得参与 VBox 的最小尺寸计算，"
			+ "含清河烧饼真实目录行的中性基线为 %.0fpx，得到 %.0f")
			% [NEUTRAL_WORLD_CONTENT_HEIGHT_WITH_SHAOBING, quiet])
	var loud_screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	var loud := _box(loud_screen).get_combined_minimum_size().y
	var boss_detail := loud_screen.get_node("%BossExposureLabel") as Label
	var one_line := boss_detail.get_theme_font("font").get_height(
		boss_detail.get_theme_font_size("font_size"))
	var row_gap := (boss_detail.get_parent() as VBoxContainer).get_theme_constant("separation")
	# **破庙那一屏与新游戏那一屏的差不全是本棒的** —— 那两格的邻居数不同、Q-3 的「此地」一行在破庙
	# 也是显示的。**故本棒那一行真正的纵向成本要在同一格上做 A/B**：同一份 state，只把词条抗性目录
	# 换成空的（= 这一行的真实降级路径），两屏做差。**不这么量就会把别人的账记到自己头上**
	# —— 本仓点名过的那种「拿 A 通路的表答 B 通路的问题」。
	var same_tile_without := _box(_mount_with_status_catalogs(_q4_standing_at(SkeletonGameState.BOSS_TILE),
		SkeletonGameState.load_status_names(), {})).get_combined_minimum_size().y
	gut.p("[layout] 站在破庙那一屏内容最小高 = %.0fpx（别处 %.0fpx；**同格 A/B**：没有这一行时 %.0fpx，本行净成本 %.0fpx）"
		% [loud, quiet, same_tile_without, loud - same_tile_without])
	assert_eq(boss_detail.get_line_count(), 1, "强敌详情须保持单行")
	assert_eq(loud - same_tile_without, one_line + row_gap,
		"事务菜单里的强敌详情应恰好占活动字体的一行加容器间距，得到 %.0f" % [loud - same_tile_without])


## **它是查出来的，不是碰巧写对的常量（之三，也是唯一一条真的堵死这件事的）：
## 换一份目录喂进去，屏上那个数、那个字、那个方向必须跟着换。**
##
## **为什么非要有这一条**（变异钉 M2 逼出来的）：全仓只有**一个** boss，于是一张
## 「只对 boss 那一场返回今天正确答案」的写死表，与真值**逐条相同** ——
## 上面那两条差值门（七格 / 13 个 `enc.*`）**全绿放行**，M2 实测只红在「名字表缺失」那一条上。
## 也就是说前面那些门验的是「今天对不对」，验不到「它到底有没有在查」。
##
## **本条把两份目录换成人造的**（那两份本来就是 `world_context` 的参数，Main `_ready` 注入 ——
## 这不是 mock 一个内部实现，是从真实注入口喂一份不同的内容），于是：
##   · 词条名换了 → 屏上那个名字必须跟着换（写死名字 → 红）；
##   · 属性换了（雷 → 寒）→ 屏上那个字**与末尾那半句诚实边界里的那个字**都必须跟着换（写死 → 红）；
##   · 系数换了正负与量级 → 「抗/畏」与百分数都必须跟着换（写死 → 红）。
## **一句写死的整句在这三条上都活不下来**，无论它把 `here` 与「空目录」两道闸抄得多像。
##
## 顺带补上 R2 §七-5 记的一个缺口：`ELEMENT_TEXT` 登记了六个 token，而在此之前
## **只有 `thunder` 一个真的被渲染过**（另外五个「印出来长什么样」是推理不是实测）。
## 本条让 `cold` 走完整条渲染链，这一行的宽度也一并量了。
func test_q4_the_numbers_follow_the_catalog_they_were_looked_up_from() -> void:
	var real_rows: Array = SkeletonMain._encounter_resist_rows(SkeletonGameState.BOSS_ENC,
		SkeletonGameState.load_status_names(), SkeletonGameState.load_status_resists())
	assert_gt(real_rows.size(), 0, "前提：boss 那一场真有词条（否则本条什么也没测）")
	if real_rows.is_empty():
		return
	var perk_id: String = String((real_rows[0] as Dictionary).get("perk_id", ""))
	# **人造目录**：换一个名字、换一个属性、换一个正负与量级。
	# `4200bp → +42%`（`resist_percent` 的向上取整对它是恒等），方向为「抗」。
	var token := ""
	for e in SkeletonBattleLog.ELEMENT_TEXT:
		if String(e) != String((real_rows[0] as Dictionary).get("element", "")) and String(e) != "neutral":
			token = String(e)
			break
	assert_ne(token, "", "前提：`ELEMENT_TEXT` 里除了 boss 今天那个属性之外还有别的 token")
	var fake_name := "PERK-SENTINEL"
	var screen := _mount_with_status_catalogs(_q4_standing_at(SkeletonGameState.BOSS_TILE),
		{perk_id: fake_name}, {perk_id: {token: 4200}})
	var got := _q4_text(screen)
	var want: String = String(SkeletonBattleLog.UI["boss_exposure"]) % [
		(String(SkeletonBattleLog.UI["exposure_ward"]) % [
			fake_name, String(SkeletonBattleLog.ELEMENT_TEXT[token]), 42])
		+ String(SkeletonBattleLog.UI["equip_sep"])
		+ (String(SkeletonBattleLog.UI["boss_exposure_blind"]) % [
			String(SkeletonBattleLog.ELEMENT_TEXT[token])])]
	gut.p("[Q4] 换一份目录喂进去（%s → '%s' / %s 4200bp）：屏上 '%s'" % [perk_id, fake_name, token, got])
	assert_eq(got, want,
		("换一份词条目录喂进去，屏上那一行必须**整句跟着换** —— 期望 '%s'，屏上 '%s'。"
			+ "不跟着换 = 那句话根本不是查出来的，而是一句碰巧写对的常量"
			+ "（全仓只有一个 boss，前面那两条差值门放得过它）") % [want, got])
	var lbl := _q4_label(screen)
	if lbl != null:
		gut.p("[layout] 第二个属性 token 走完整条渲染链（此前只有 thunder 量过）：宽 %.0fpx · 高 %.0fpx"
			% [lbl.get_combined_minimum_size().x, lbl.get_combined_minimum_size().y])


# =================================================================================================
# W-1：**这一步要花几天** —— 把主货币的价钱印在按下去之前（2026-07-31）
# =================================================================================================
#
# ## 病灶：屏上只有天数的**余额**，没有天数的**价钱**
#
# 几乎所有「随时间变好」的机制都按天算（通缉衰减 / 资源恢复 / 搜刮冷却），
# 而**推进天数唯一的通道是出行**（全仓只有 `move_to` 里那个逐日循环会产 `day_advance`）。
# 在 W-1 之前，屏上关于天数只有最上面那行 `第 N 天`；
# 黑风寨山脚要 3 天、清河镇只要 1 天这件事，玩家**按下去之后才知道**。
#
# ## 本组的判据（三条，第一条是出口判据）
#
#   ① **差值形式，而且比对的另一侧是「真走一步」**：屏上那个数必须**恰好等于**
#      真调一次 `SkeletonGameState.move_to` 之后 `current_day` 的增量，12 条邻接边一条不落。
#      **两侧不许都是我自己写的常量**（Q-2 那条：比对断言的强度 = 较弱那一侧离真身有多远）——
#      故弱的那一侧是屏，强的那一侧是**真的结算路径**，中间没有任何一份抄件。
#   ② **换一份内容喂进去，屏上那个数必须跟着换**（Q-4 §四.2 的教训：「多输入」≠「多内容」）。
#      七格 12 条边看着是 12 个样本，但它们背后只有**一份**内容 ——
#      一张逐格照抄今天 `travel_cost` 的写死表在 ① 上**全绿**。堵住它的只能是换输入。
#      同一条门里还钉着「**指错格**」：`travel_cost` 是**目的地**的，不是**当前格**的 ——
#      改当前格的那个字段，屏上一个数都不许动。
#   ③ **不替玩家做决定**：按钮次序仍是**地理序**（不按天数排）、一颗都不 disabled（能动的时候）、
#      不多不少正好每个邻居一颗。**今天有一个可证伪的样本**：站在竹林道时最便宜的那条路
#      （清河镇 1 天）排在**最后**一颗 —— 一旦有人加了「按价钱排序」，这条当场红。


const W1_NEIGHBOR_OFFSETS: Array = [[1, 0], [0, 1], [-1, 0], [0, -1]]


## 七格网格的**全部有向邻接边** `[{from, to}]`，**从磁盘上 tile JSON 的 `coords` 直接算**
## （4 邻，偏移序东南西北）。**它是一条与产品无关的路**：本函数一次都不调
## `assemble_world_grid` / `WorldGrid.neighbors`，故「屏漏印了一条路」与「网格自己少了一条边」
## 是两种不同的红（同 P2 期望值走原始 JSON 的既定分工）。
func _w1_edges() -> Array:
	var by_coord: Dictionary = {}
	var tiles: Array = []
	for fname in _tile_files():
		var t := _raw_json(P2_TILES_DIR + String(fname))
		if t.is_empty():
			continue
		tiles.append(t)
		var c: Array = t["coords"]
		by_coord["%d,%d" % [int(c[0]), int(c[1])]] = String(t["id"])
	tiles.sort_custom(func(a, b): return String((a as Dictionary)["id"]) < String((b as Dictionary)["id"]))
	var out: Array = []
	for t in tiles:
		var c: Array = (t as Dictionary)["coords"]
		for d in W1_NEIGHBOR_OFFSETS:
			var key := "%d,%d" % [int(c[0]) + int(d[0]), int(c[1]) + int(d[1])]
			if by_coord.has(key):
				out.append({"from": String((t as Dictionary)["id"]), "to": String(by_coord[key])})
	return out


## tile id → 磁盘上的 `travel_cost`（**期望值那一侧的独立路径**：不经 `WorldTileState`、
## 不经 `assemble_world_grid`，就是那份 JSON 里写的那个数）。缺省 1 = schema 的默认值，
## **它住在 `world_tile_lab` 那边**，这里写它只是为了在内容真的省略该字段时不假红。
func _w1_disk_travel_cost(tile_id: String) -> int:
	for fname in _tile_files():
		var t := _raw_json(P2_TILES_DIR + String(fname))
		if String(t.get("id", "")) == tile_id:
			return int(t.get("travel_cost", 1))
	return -1


## **真走一步**：拿这份 state 调一次真实的 `SkeletonGameState.move_to`，返回 `current_day` 的实际增量。
##
## **这是本组「另一侧」的全部** —— 不是我抄的第二张表，是玩家按下那颗按钮之后真的会跑的那条路
## （`TravelResolver.travel` → 逐日 `WorldTick.day_tick` → `Reducer.apply`）。
func _w1_days_really_paid(before: Dictionary, to_id: String) -> int:
	var r := SkeletonGameState.move_to(before, to_id, RngService.new(SkeletonGameState.BASE_SEED))
	var after: Dictionary = r["state"]
	return int(after.get("current_day", 0)) - int(before.get("current_day", 0))


## 屏上通往 `to_id` 那颗按钮（按地名前缀定位；地名走 `_tile_name` 那条磁盘 JSON 的独立路径）。
## 找不到 → null（同 `_first_neighbor_button` 的兜底哲学：让断言带着自己的话判红）。
func _w1_button_to(screen: SkeletonWorldScreen, to_id: String) -> Button:
	return _map_button_to(screen, to_id)


func _w1_standing_at(tile_id: String) -> Dictionary:
	var state := _q3_standing_at(tile_id)
	for id_v in ((state["world"] as Dictionary)["tiles"] as Dictionary):
		(((state["world"] as Dictionary)["tiles"] as Dictionary)[id_v] as Dictionary)["visibility"] = "known"
	return state


## **测试侧 fixture**：把某一格的 `travel_cost` 写成指定值（同 `_with_visibility` 的定位 ——
## 产品路径里这个字段是内容，只会从 tile JSON 装配进来，改它是「换一份内容」而不是 mock 一个实现）。
func _w1_with_travel_cost(state: Dictionary, tile_id: String, cost: int) -> Dictionary:
	var out := state.duplicate(true)
	(((out["world"] as Dictionary)["tiles"] as Dictionary)[tile_id] as Dictionary)["travel_cost"] = cost
	return out


## **出口判据（差值形式）**：屏上写的天数 == 真走一步之后 `current_day` 的实际增量。
##
## 12 条邻接边一条不落。**另一侧是真的 `move_to`**，不是第二份常量表。
##
## ⚠ **这条门的前提是「玩家走得动」**：力竭时 `move_to` 会拒绝出行（增量 0），
## 而那一屏的按钮是 disabled 的 —— 那种局面归
## `test_w1_a_road_you_cannot_walk_still_shows_what_it_would_cost`。
func test_w1_the_days_on_the_button_are_the_days_the_step_really_costs() -> void:
	var edges := _w1_edges()
	assert_eq(edges.size(), 12,
		"前提：今天这张七格网格有 12 条有向邻接边（从 tile JSON 的 coords 数出来的）。内容加了格子就来改这个数，别改门")
	var by_value: Dictionary = {}
	var shown: Array = []
	for e in edges:
		var from_id := String((e as Dictionary)["from"])
		var to_id := String((e as Dictionary)["to"])
		var btn := _w1_button_to(_mount(_w1_standing_at(from_id)), to_id)
		assert_not_null(btn, "前提：站在 %s 时屏上得有一颗通往 %s 的按钮" % [from_id, to_id])
		if btn == null:
			continue
		var copy := _route_copy(btn)
		var printed: int = _travel_days_of(copy)
		var really: int = _w1_days_really_paid(_w1_standing_at(from_id), to_id)
		by_value[printed] = true
		shown.append("%s→%s %d 天" % [_tile_name(from_id), _tile_name(to_id), printed])
		assert_eq(printed, really,
			("站在 %s，屏上那颗「%s」按钮写着 %d 天，而真走一步之后 current_day 只涨了 %d 天 —— "
				+ "**屏在骗人**：玩家会为这一步多付/少付一天而事先不知道，"
				+ "而天数是这一屏上**唯一只能靠出行推进**的量（搜刮冷却 / 通缉衰减 / 资源恢复都按它计时）。"
				+ "按钮全文 '%s'")
				% [_tile_name(from_id), _tile_name(to_id), printed, really, copy])
	gut.p("[W1] 差值门：%d 条邻接边全跑，屏上的数 == 真走一步的 current_day 增量 · %s" % [edges.size(), shown])
	gut.p("[W1] 今天出现的脚程档位：%s（清河镇 1 天是唯一的特例，其余 2 天、黑风寨山脚 3 天）" % [by_value.keys()])
	assert_gte(by_value.size(), 2,
		("前提：今天内容里至少有两种不同的脚程（否则这道门被「恒印同一个数」满足）。得到 %s")
			% [by_value.keys()])


## **换一份内容喂进去，屏上那个数必须跟着换** —— 挡「一张逐格照抄今天内容的写死表」。
##
## **为什么上一条挡不住它**（Q-4 §四.2 的教训，本仓已经付过一次账）：
## 七格 12 条边看着是 12 个样本，但它们背后**只有一份内容**；
## 任何「只读今天内容」的期望值都与一张今天恰好写对的表逐条相同。**堵住它的只能是换输入。**
##
## 同一条门里还钉着**指错格**：`travel_cost` 是**目的地**那一格的（`TravelResolver` 只按
## 「进入」的 tile 累加、起点不计），故改**当前格**自己的那个字段，屏上一个数都不许动。
func test_w1_the_number_follows_the_tile_it_was_read_from() -> void:
	var from_id := "tile.qinghe.bamboo_road"
	var to_id: String = SkeletonGameState.WORLD_START_TILE     # 清河镇，内容里 travel_cost = 1
	var others: PackedStringArray = ["tile.qinghe.ruined_temple", "tile.qinghe.abandoned_escort"]
	assert_eq(_w1_disk_travel_cost(to_id), 1, "前提：清河镇今天是那个 1 天的特例（内容改了就来改这条）")
	# ① 把目的地的 travel_cost 换成四个不同的值 → 屏上那个数与真走一步**同时**跟着换。
	for cost in [1, 3, 7, 999]:
		var state := _w1_with_travel_cost(_w1_standing_at(from_id), to_id, int(cost))
		var btn := _w1_button_to(_mount(state), to_id)
		assert_not_null(btn, "前提：仍有那颗通往清河镇的按钮（cost=%d）" % [cost])
		if btn == null:
			continue
		var copy := _route_copy(btn)
		assert_eq(_travel_days_of(copy), int(cost),
			("换一份内容喂进去（清河镇的 travel_cost = %d），屏上那个数必须跟着换 —— 屏上却是 '%s'。"
				+ "**不跟着换 = 那个数根本不是查出来的，而是一张碰巧写对的表**，"
				+ "而内容一动它就开始骗人（玩家会为一步多付几天而事先不知道）") % [cost, copy])
		assert_eq(_w1_days_really_paid(state, to_id), int(cost),
			"前提：改了 travel_cost 之后真走一步确实付 %d 天（否则本条比的不是同一件事）" % [cost])
		# 同屏另外两颗按钮**不许跟着动**（只改了一格的内容）。
		for other in others:
			var ob := _w1_button_to(_mount(state), String(other))
			assert_eq(_travel_days_of(_route_copy(ob)), _w1_disk_travel_cost(String(other)),
				"只改了清河镇那一格的内容，'%s' 那颗按钮上的天数不该跟着动（得到 '%s'）" % [other, _route_copy(ob)])
	# ② **指错格**：改**当前格自己**的 travel_cost（起点不计成本），屏上一个数都不许动。
	var moved := _w1_with_travel_cost(_w1_standing_at(from_id), from_id, 777)
	for e in _neighbor_texts(_mount(moved)):
		var name_of := String(String(e).split("（")[0])
		assert_ne(_travel_days_of(String(e)), 777,
			("屏把**当前格**的 travel_cost 印在了通往「%s」的按钮上 —— 指错格了。"
				+ "`TravelResolver` 只按**进入**的 tile 累加（起点已在，不计其成本），"
				+ "**屏在骗人**：玩家会照着一个与这一步无关的数做决定。按钮全文 '%s'") % [name_of, e])
	gut.p("[W1] 换内容门：清河镇 travel_cost ∈ [1,3,7,999] 屏上逐值跟随 · 改起点那一格 777 天屏上零变化")


## 站在竹林道那一屏的三颗按钮，**逐字**写死的 golden。
##
## **这一屏走的是真实出行**（`_state_standing_in_the_bamboo()` = 从清河镇真调一次 `move_to`），
## 不是把 `player_tile` 挪过去 —— 两者的可见度不同（真走过去会把邻居提到「粗知」），
## 而 golden 要对的是**玩家真会看到的那一屏**。
##
## **为什么必须是写死的整句**（Q-3 §六 M3 的教训）：本组别处的期望值都是拿 `UI` 模板拼的
## （`UI["travel_days"] % 磁盘上的 travel_cost`）—— 那种写法挡得住「改数据不改文案」，
## 但**挡不住「改文案不改数据」**：模板一改，两侧一起变，永远不红。
## 这三句里的中文是 **golden 期望值，不是第二份 UI 文案**（它一个字都不会被渲染，同 golden replay 的期望串），
## 真正上屏的模板仍只有 `battle_log.gd` 那一份。
##
## **W3 起这三句同时是判据 ③ 的 golden**（第八轮外部评审：「世界屏给出足以区分这两种处境的信息」）：
## 站在竹林道，通往废弃镖局那颗按钮写着 `你+0~6 敌+0~5`（那一格挂着的四场里有一场两侧全断），
## 通往破庙那颗写着 `你+6 敌+2~6`。**两句话不同，而且不同的正是那个 0。**
## 清河镇挂不到任何遭遇 → 那一格连同战绩一起整格不印（键不存在，不是印 `+0`）。
const W1_EXPECTED_BUTTONS_AT_BAMBOO: PackedStringArray = [
	"破庙（路上 1 天 · 粗知 · 匪患稀少 · 每回合内力 你+6 敌+2~6 · 未曾交手）",
	"废弃镖局（路上 2 天 · 粗知 · 匪患常有 · 每回合内力 你+0~6 敌+0~5 · 未曾交手）",
	"清河镇（路上 1 天 · 明知 · 匪患 0%）",
]


## **改文案不改数据**那个方向的唯一捕获者。整屏三颗按钮逐字对 golden。
func test_w1_the_price_tag_is_the_sentence_we_meant_to_write() -> void:
	var got := _neighbor_texts(_mount(_state_standing_in_the_bamboo()))
	assert_eq(got, Array(W1_EXPECTED_BUTTONS_AT_BAMBOO),
		("站在竹林道那一屏的三颗按钮必须逐字是这三句 —— 期望 %s，屏上 %s。"
			+ "**这不是措辞洁癖门**：它守的是「改文案不改数据」那个方向 —— "
			+ "本组别处的期望值也是拿 `UI` 模板拼的，模板一改两侧一起变、永远不红")
			% [Array(W1_EXPECTED_BUTTONS_AT_BAMBOO), got])


## **每一条路都带着自己的价钱，而且价钱排在最前面（读到它不需要先探明什么）。**
##
## 期望值那一侧走磁盘 JSON（`_w1_disk_travel_cost`），产品那一侧走 `WorldTileState`，两条路。
## **位置也断言**：脚程必须是括号里**第一格** —— 它右边的可见度那一格是一道闸
## （匪患/战绩都被它闸着），价钱排到闸的右边会被读成「探明了才知道」。
func test_w1_every_road_out_carries_its_price_and_carries_it_first() -> void:
	var edges := _w1_edges()
	var checked: int = 0
	for e in edges:
		var from_id := String((e as Dictionary)["from"])
		var to_id := String((e as Dictionary)["to"])
		var btn := _w1_button_to(_mount(_w1_standing_at(from_id)), to_id)
		assert_not_null(btn, "前提：站在 %s 时屏上得有一颗通往 %s 的按钮" % [from_id, to_id])
		if btn == null:
			continue
		checked += 1
		var want_toll: String = String(SkeletonBattleLog.UI["travel_days"]) % [_w1_disk_travel_cost(to_id)]
		var copy := _route_copy(btn)
		assert_eq(_travel_of(copy), want_toll,
			"站在 %s 通往 %s 的那颗按钮：脚程那一格须逐字是 '%s'，屏上 '%s'" % [
				from_id, to_id, want_toll, copy])
		assert_true(copy.begins_with(_tile_name(to_id) + "（" + want_toll + " · "),
			("价钱必须是括号里第一格（可见度那一格是一道闸，闸右边的每一格都被它闸着 —— "
				+ "价钱排到闸右边会被读成「探明了才知道」）。屏上 '%s'") % [copy])
	assert_eq(checked, edges.size(),
		"**每一条**路都得带价钱：%d 条边里只有 %d 条量到了" % [edges.size(), checked])
	gut.p("[W1] 覆盖门：%d 条邻接边全部带着自己的价钱，且价钱都在括号里第一格" % [checked])


## **不排序 · 不推荐 · 不禁用**（棒书硬性要求 #3 的可执行形式）。
##
## 今天有一个**可证伪的样本**：站在破庙时，地理序第一颗是黑风寨山脚 3 天，后面仍有 2 天路线。
## 一旦有人加了「按价钱排序」，这条当场红。破庙入场成本的 R10 correction 不改变离场目的地成本。
func test_w1_the_price_does_not_rank_or_lock_the_roads() -> void:
	var from_id := "tile.qinghe.ruined_temple"
	var state := _w1_standing_at(from_id)
	var screen := _mount(state)
	# 期望次序走**磁盘 coords + 东南西北偏移**那条独立路（不问 `WorldGrid.neighbors`）。
	var want_order: Array = []
	for e in _w1_edges():
		if String((e as Dictionary)["from"]) == from_id:
			want_order.append(_tile_name(String((e as Dictionary)["to"])))
	var got_order: Array = []
	var days: Array = []
	for button in _map_buttons(screen):
		var copy := _route_copy(button)
		got_order.append(_tile_name(String(button.get_meta("tile_id", ""))))
		days.append(_travel_days_of(copy))
		assert_false(button.disabled,
			"玩家还走得动时，一颗按钮都不该因为价钱而按不下去（屏负责让他知道代价，不负责替他决定）：'%s'"
				% [copy])
	assert_eq(got_order, want_order,
		("按钮次序必须仍是**地理序**，不是按天数排的 —— 期望 %s，屏上 %s。"
			+ "按价钱排序 = 屏替玩家做了「便宜的先看」这个决定") % [want_order, got_order])
	assert_eq(got_order.size(), want_order.size(),
		"不多不少正好每个邻居一颗按钮（多一颗 = 屏在推荐，少一颗 = 屏藏了一条路）")
	var cheapest: int = days.min()
	assert_gt(int(days[0]), cheapest,
		("前提兼判据：今天站在破庙时最便宜的那条路（%d 天）**不在第一颗** —— "
			+ "这是「没有按价钱排序」唯一的可证伪样本。得到 %s") % [cheapest, days])
	gut.p("[W1] 不排序门：站在破庙 → %s，天数 %s（最便宜的 %d 天排在第 %d 颗）" % [
		got_order, days, cheapest, days.find(cheapest) + 1])


## **走不动的时候，那条路的价钱照样写在按钮上。**
##
## 价钱是**这条路**的属性，不是玩家状态的属性 —— D-13 的既定处理是「力竭时按钮 disabled 但仍在」
## （让玩家看得见路，而不是路凭空消失了），本行跟着同一条纪律。
## ⚠ **这一屏上「屏上的数 == 真走一步的增量」不成立且不该成立**：`move_to` 会拒绝出行（增量 0），
## 因为这一步根本走不出去。差值门那条的前提写的正是「玩家走得动」。
func test_w1_a_road_you_cannot_walk_still_shows_what_it_would_cost() -> void:
	var from_id := "tile.qinghe.bamboo_road"
	var able := _w1_standing_at(from_id)
	var spent := _hp_at(able, 0)
	assert_false(SkeletonGameState.can_act(spent), "前提：0 血 = 力竭（否则本条测的不是那一屏）")
	var to_id: String = SkeletonGameState.WORLD_START_TILE
	var able_btn := _w1_button_to(_mount(able), to_id)
	var spent_btn := _w1_button_to(_mount(spent), to_id)
	assert_not_null(spent_btn, "前提：力竭那一屏按钮仍在（D-13：让玩家看得见路）")
	if spent_btn == null or able_btn == null:
		return
	assert_true(spent_btn.disabled, "前提：力竭时那颗按钮是 disabled 的")
	assert_eq(_route_copy(spent_btn), _route_copy(able_btn),
		("走不动的时候那条路的价钱也得照写 —— 价钱是**这条路**的属性，不是玩家状态的属性。"
			+ "能动时 '%s' / 力竭时 '%s'") % [_route_copy(able_btn), _route_copy(spent_btn)])


# =================================================================================================
# V-1b（2026-07-31）：搜刮那一行第一次给「天数」标了价
# =================================================================================================
#
# 机制侧的差值门在 `test_game_state`（两条真走的路线）。**这里守的是另一件事**：
# 那条代价**在按下之前**就写在屏上，而且屏上那个日子与真正的闸门 `can_scavenge` **同源**。
# X3 立的原则：屏负责让玩家**知道**代价，不负责替他**决定**（故搜刮按钮的 `disabled` 判据一位没改）。

## 把 `此地已搜过（第 %d 天可再搜）` 这句里的那个日子抠出来。
## **模板从 const 表现取**（不写死中文），故改文案不会假红；抠不出来返回 -1。
func _v1b_promised_day(text: String) -> int:
	var parts: PackedStringArray = String(SkeletonBattleLog.UI["scavenge_done"]).split("%d")
	if parts.size() != 2 or not text.contains(String(parts[0])):
		return -1
	var tail: String = text.substr(text.find(String(parts[0])) + String(parts[0]).length())
	var digits: String = ""
	for i in tail.length():
		if tail[i] < "0" or tail[i] > "9":
			break
		digits += tail[i]
	return -1 if digits.is_empty() else int(digits)


## 在第 `day` 天、在出生格搜过一次之后的那份 state（**经真实 `scavenge` 入口**，不手搓台账）。
func _v1b_scavenged_at(day: int) -> Dictionary:
	var s := SkeletonGameState.new_game()
	s["current_day"] = day
	var tables: Dictionary = SkeletonGameState.load_loot_tables()
	var table_id: String = SkeletonGameState.tile_loot_table_id(s, SkeletonGameState.WORLD_START_TILE)
	var r: Dictionary = SkeletonGameState.scavenge(s, tables[table_id],
		RngService.new(SkeletonGameState.BASE_SEED))
	return r["state"]


## **差值形式**：同一格、同一颗按钮，玩家在第 0 天读到的价钱与他磨了 44 天之后读到的价钱必须不同，
## 而且是**变贵**。这一条红了就说明「磨时间」在屏上仍然是免费的。
func test_v1b_the_loot_line_prices_a_day_before_you_press() -> void:
	var early := _mount(SkeletonGameState.new_game())
	var early_text: String = (early.get_node("%LootLabel") as Label).text
	assert_true(early_text.contains(String(SkeletonBattleLog.UI["scavenge_ready"]) % [1]),
		"第 0 天站在出生格：那一行必须在**按下之前**写出「搜过之后须隔 1 天」，得到 '%s'" % [early_text])

	var ground_down := SkeletonGameState.new_game()
	ground_down["current_day"] = 44
	var late := _mount(ground_down)
	var late_text: String = (late.get_node("%LootLabel") as Label).text
	assert_false(late_text.contains(String(SkeletonBattleLog.UI["scavenge_ready"]) % [1]),
		("磨了 44 天之后，那一行仍写着「须隔 1 天」（'%s'）—— " % [late_text])
		+ "**磨时间又变回最优解了**：这一屏上唯一按天计价的东西没有随天数变贵，"
		+ "于是「只磨时间不冒险」在玩家看得见的地方一分钱代价都没有。")
	assert_true(late_text.contains(String(SkeletonBattleLog.UI["scavenge_ready"]) % [
			SkeletonGameState.scavenge_cooldown_days(44)]),
		"第 44 天那一行应写出当天的冷却（%d 天），得到 '%s'" % [
			SkeletonGameState.scavenge_cooldown_days(44), late_text])


## **屏上承诺的那一天，就是按钮真正解禁的那一天。**
## 两侧都是真的：一侧是屏**渲染出来**的字（抠出那个数字），另一侧是把 `current_day` 推到那前后各一天
## 之后**按钮自己的 `disabled`**。屏若另抄一份冷却规则（哪怕抄对了），差一天就会被这一条抓住。
func test_v1b_the_day_the_screen_promises_is_the_day_the_button_wakes_up() -> void:
	var spent := _v1b_scavenged_at(40)
	var text: String = (_mount(spent).get_node("%LootLabel") as Label).text
	var promised: int = _v1b_promised_day(text)
	assert_gt(promised, 40, "第 40 天搜过之后，屏上必须写出一个未来的日子，得到 '%s'" % [text])

	var eve: Dictionary = spent.duplicate(true)
	eve["current_day"] = promised - 1
	var eve_screen := _mount(eve)
	assert_true((eve_screen.get_node("%Scavenge") as Button).disabled,
		"屏承诺第 %d 天可再搜 → 第 %d 天按钮必须仍是灰的（屏说的日子比闸门早 = 屏在骗人）" % [
			promised, promised - 1])
	assert_eq(_v1b_promised_day((eve_screen.get_node("%LootLabel") as Label).text), promised,
		"倒计时期间那个日子不许自己往后跑（会往后跑的期限不是期限）")

	var due: Dictionary = spent.duplicate(true)
	due["current_day"] = promised
	var due_screen := _mount(due)
	assert_false((due_screen.get_node("%Scavenge") as Button).disabled,
		"到了屏承诺的第 %d 天，按钮必须真的按得动（屏说的日子比闸门晚 = 白等）" % [promised])
	assert_true((due_screen.get_node("%LootLabel") as Label).text.contains(
			String(SkeletonBattleLog.UI["scavenge_ready"]) % [
				SkeletonGameState.scavenge_cooldown_days(promised)]),
		"到了那一天，那一行要改口成「此地可搜（…）」并写出**新的**价钱")


## 横向余量：这一行加了「货资 / 余材」之后仍是单行，且离可用宽还有多少。
## 枚举基底 = **行囊/货资/余材数 4 档 × 天数 4 档 × 两种冷却状态**（可搜 / 冷却中），
## 天数档含一个越界样本（第 9999 天）—— 同 W-1 给脚程加四位数样本的理由：这一格的长度随位数变。
func test_v1b_loot_line_stays_a_single_line() -> void:
	var widest: float = 0.0
	var widest_text: String = ""
	# 🔴 **AM1：分母跟着产出最长那一行的那一屏走**（见 `_usable_width`）。
	var widest_screen: SkeletonWorldScreen = null
	for day in [0, 44, 999, 9999]:
		for items in [0, 9, 99, 9999]:
			for spent in [false, true]:
				var s := SkeletonGameState.new_game()
				s["current_day"] = day
				((s[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)["item.consumable.jinchuang_yao"] = items
				(s[SkeletonGameState.COMMODITIES_KEY] as Dictionary)["grain"] = items
				var pools := ((((s["world"] as Dictionary)["tiles"] as Dictionary)[
					SkeletonGameState.WORLD_START_TILE] as Dictionary)["resource_pools"] as Dictionary)
				var capacity := ((((s["world"] as Dictionary)["tiles"] as Dictionary)[
					SkeletonGameState.WORLD_START_TILE] as Dictionary)["resource_capacity"] as Dictionary)
				pools["grain"] = items
				pools["cloth"] = items
				# Schema-v2 persists capacity as the hard ceiling: this width fixture raises
				# both displayed stocks and their matching authored ceilings together.
				capacity["grain"] = items
				capacity["cloth"] = items
				if spent:
					(s[SkeletonGameState.SCAVENGED_KEY] as Dictionary)[SkeletonGameState.WORLD_START_TILE] = day
				var screen := _mount(s)
				var lbl := screen.get_node("%LootLabel") as Label
				var sz := lbl.get_combined_minimum_size()
				assert_lt(sz.y, 24.0, "「行囊」那一行必须仍是单行（换行 = 顶掉下面一行），得到 %.1f：'%s'" % [sz.y, lbl.text])
				if sz.x > widest:
					widest = sz.x
					widest_text = lbl.text
					widest_screen = screen
	assert_not_null(widest_screen, "前提：记住了产出最长那一行的那一屏（分母要量它自己的）")
	var usable := _usable_width(widest_screen, "产出最长「行囊」行的那一屏")
	assert_lt(widest, usable,
		"最长的「行囊」行 %.1fpx 必须放得进**实测**可用宽 %.0fpx：'%s'" % [widest, usable, widest_text])
	gut.p("V-1b 实测：最长「行囊」行 %.1fpx / **实测可用 %.0fpx（余 %.0fpx）** —— '%s'"
		% [widest, usable, usable - widest, widest_text])
	_assert_m3_resource_only_tile_is_a_scavenge_source_on_screen()
	_assert_m3_depleted_resources_do_not_erase_an_independent_loot_table()


func _assert_m3_resource_only_tile_is_a_scavenge_source_on_screen() -> void:
	var state := SkeletonGameState.new_game()
	state["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(SkeletonGameState.tile_loot_table_id(state, state["player_tile"]).is_empty(),
		"fixture must prove the button is not being enabled by an item loot table")
	var remaining := SkeletonGameState.scavenge_resource_total(state, state["player_tile"])
	assert_gt(remaining, 0)
	var screen := _mount(state)
	var line := (screen.get_node("%LootLabel") as Label).text
	var hud := (screen.get_node("%HudResources") as Label).text
	assert_false((screen.get_node("%Scavenge") as Button).disabled,
		"positive resource pools are a real scavenge source even without an item table")
	assert_true(hud.contains("余材 %d" % [remaining]))
	assert_true(line.contains(String(SkeletonBattleLog.UI["scavenge_ready"]) % [
		SkeletonGameState.scavenge_cooldown_days(0)]))


func _assert_m3_depleted_resources_do_not_erase_an_independent_loot_table() -> void:
	var resource_only := SkeletonGameState.new_game()
	resource_only["player_tile"] = "tile.qinghe.mass_grave"
	var grave_pools := ((((resource_only["world"] as Dictionary)["tiles"] as Dictionary)[
		"tile.qinghe.mass_grave"] as Dictionary)["resource_pools"] as Dictionary)
	for commodity_id in grave_pools.keys():
		grave_pools[commodity_id] = 0
	var dry_screen := _mount(resource_only)
	assert_true((dry_screen.get_node("%Scavenge") as Button).disabled)
	assert_true((dry_screen.get_node("%LootLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["scavenge_none"])),
		"resource-only tiles must stop offering the action when every pool is empty")

	var with_loot := SkeletonGameState.new_game()
	var town_pools := ((((with_loot["world"] as Dictionary)["tiles"] as Dictionary)[
		SkeletonGameState.WORLD_START_TILE] as Dictionary)["resource_pools"] as Dictionary)
	for commodity_id in town_pools.keys():
		town_pools[commodity_id] = 0
	var loot_screen := _mount(with_loot)
	assert_false((loot_screen.get_node("%Scavenge") as Button).disabled,
		"depleting commodities must not silently delete an independently authored item table")
	var line := (loot_screen.get_node("%LootLabel") as Label).text
	assert_true((loot_screen.get_node("%HudResources") as Label).text.contains("余材 0"))
	assert_true(line.contains(String(SkeletonBattleLog.UI["scavenge_ready"]) % [
		SkeletonGameState.scavenge_cooldown_days(0)]))


# ---------- W3：内力供给（第八轮外部评审判据 ③ 的落点）----------
#
# 判据原文：「**世界屏给出足以区分这两种处境的信息**，玩家能在交战前作出选择；
# **报告和测试不计作第三份玩家产出**」。故本组每一条断言读的都是**屏上真的渲染出来的那串字**
# （`%NeighborsBox` 里那颗按钮的 `text`），不是 context、不是产品函数的返回值。
#
# **「这两种处境」今天的实体**：`encounter.qinghe.escort_ironclad` 两侧 `qi_regen` 全 0
# （U-3 改的那三行，全仓 46 份模板独此一份），它挂在废弃镖局四张遭遇表之一；
# 而破庙/竹林道/乱葬岗/石佛崖/黑风寨山脚五格两侧都回气。
#
# **本组几条门各守一件不同的事，别把其中任何一条读成「已经够了」**：
#   ① `..._tells_the_two_roads_apart`：屏上那两句话**真的不同**，且不同的正是那个 0（判据 ③ 本身）；
#   ② `..._numbers_follow_the_encounters_the_tile_really_hangs`：**换一份内容喂进去屏上跟着换**
#      —— 它同时是「写死一句常量」（含「难度：难」那一类）唯一的自动捕获者；
#   ③ `..._reading_one_side_would_be_visible`：**两侧不是同一个数** —— 拿它挡「只读一侧」那个变异。
#      ⚠️ 这一条**必须靠数值而不是靠「断没断供」**：今天唯一那份断供是两侧同时断的，
#      任何基于布尔谓词的门在取错侧的变异下都会全绿（这正是本仓抓到过的第 2 类假门的形状）。


## 一份 `enc.*` 的两侧 `qi_regen`，**走原始 JSON**（不经 `EncounterSetup`、不经产品那条链）——
## 期望值那一侧必须离真身更近，否则比的是两份抄件（EXEC_PLAN 那条「比对断言的强度」）。
func _w3_raw_regen(enc_id: String) -> Dictionary:
	var wired: String = SkeletonWorldEncounter.resolve_trigger(enc_id)
	var out: Dictionary = {"player": [], "enemy": []}
	if wired.is_empty():
		return out
	var n: int = wired.get_slice_count(".")
	var path: String = "res://labs/combat_lab/data/encounters/%s.json" % [
		wired.get_slice(".", n - 1) if n > 0 else wired]
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if typeof(parsed) != TYPE_DICTIONARY:
		return out
	for u in ((parsed as Dictionary).get("units", []) as Array):
		var unit: Dictionary = u
		var side: String = String(unit.get("side", ""))
		if out.has(side):
			(out[side] as Array).append(int(unit.get("qi_regen", 0)))
	return out


## 若干个 `enc.*` 的两侧上下界 → 屏上那一格该长什么样（**期望值自己拼一遍，不调产品那个**）。
func _w3_want_line(enc_ids: Array) -> String:
	var player: Array = []
	var enemy: Array = []
	for e in enc_ids:
		var raw := _w3_raw_regen(String(e))
		player.append_array(raw["player"] as Array)
		enemy.append_array(raw["enemy"] as Array)
	if player.is_empty() or enemy.is_empty():
		return ""
	return String(SkeletonBattleLog.UI["qi_flow"]) % [_w3_side(player), _w3_side(enemy)]


func _w3_side(values: Array) -> String:
	var lo: int = int(values[0])
	var hi: int = int(values[0])
	for v in values:
		lo = mini(lo, int(v))
		hi = maxi(hi, int(v))
	if lo == hi:
		return String(SkeletonBattleLog.UI["qi_flow_one"]) % [lo]
	return String(SkeletonBattleLog.UI["qi_flow_span"]) % [lo, hi]


## 站在某一屏、通往 `to_id` 的那颗按钮（取不到 → null）。
func _w3_button_to(state: Dictionary, to_id: String) -> Button:
	return _map_button_to(_mount(state), to_id)


## 把玩家挪到某一格、并把全图可见度提到 `known`（**测试侧 fixture**：本组要量的是「说得出话的时候
## 说了什么」，可见度那道闸另有 `..._is_gated_exactly_like_the_ambush_line` 单独守）。
func _w3_standing_at(tile_id: String) -> Dictionary:
	var s := SkeletonGameState.new_game()
	s["player_tile"] = tile_id
	for tid in ((s["world"] as Dictionary)["tiles"] as Dictionary).keys():
		(((s["world"] as Dictionary)["tiles"] as Dictionary)[tid] as Dictionary)["visibility"] = "known"
	return s


## **判据 ③ 本身：站在竹林道那个路口，两条路上那句话不是同一句，而且不同的正是那个 0。**
##
## 这是本棒全部工作的验收面 —— 在它之前，玩家关于「那一格打起来是什么样」在屏上**一个字都读不到**，
## 只能按下去、打完一场、从战报那行「内力不足」里反推。
##
## **不断言「谁更难」**：屏一个判断都不下（`LoadoutDef` 不在白名单 → 需求那一半屏说不出来，
## 见 `world_screen._qi_text`）。本条断言的是**信息量**：两句话可区分，且断供那一侧两端都是 0。
func test_w3_the_screen_tells_the_two_roads_apart_before_the_player_commits() -> void:
	var at_bamboo := _state_standing_in_the_bamboo()
	var dry := _w3_button_to(at_bamboo, "tile.qinghe.abandoned_escort")
	var wet := _w3_button_to(at_bamboo, "tile.qinghe.ruined_temple")
	assert_not_null(dry, "前提：站在竹林道时屏上有一颗通往废弃镖局的按钮")
	assert_not_null(wet, "前提：站在竹林道时屏上有一颗通往破庙的按钮")
	if dry == null or wet == null:
		return
	var dry_copy := _route_copy(dry)
	var wet_copy := _route_copy(wet)
	var dry_qi := _qi_of(dry_copy)
	var wet_qi := _qi_of(wet_copy)
	gut.p("[W3] 竹林道路口：废弃镖局 '%s' · 破庙 '%s'" % [dry_qi, wet_qi])
	assert_ne(dry_qi, "", "废弃镖局那颗按钮上必须真的有内力那一格，得到 '%s'" % [dry_copy])
	assert_ne(wet_qi, "", "破庙那颗按钮上必须真的有内力那一格，得到 '%s'" % [wet_copy])
	assert_ne(dry_qi, wet_qi,
		("两条路的内力那一格印成了同一句 '%s' —— 那等于屏没有区分这两种处境。"
			+ "**判据 ③ 要的正是这一句能把它们分开**：废弃镖局挂着的四场里有一场两侧 `qi_regen` 全 0，"
			+ "而破庙没有；U-3 实测这件事把控制流在那一格的优势从 +67.92 压到 +25.26、"
			+ "对速杀 build 却只动了 0.23 —— **同一格内容对两套 build 的含义方向不同**") % [dry_qi])
	# **两侧各自的 0 都要说出来**（断供是两侧同时发生的，只说一侧 = 只讲了半句）。
	assert_true(dry_qi.contains(String(SkeletonBattleLog.UI["qi_flow_span"]) % [0, 6]),
		"废弃镖局那一格必须说出「你这一侧最低回 0」（那是这条路与别处的全部差别），得到 '%s'" % [dry_qi])
	assert_true(dry_qi.contains(String(SkeletonBattleLog.UI["qi_flow_span"]) % [0, 5]),
		"废弃镖局那一格必须说出「对手那一侧最低也回 0」（定价那一半），得到 '%s'" % [dry_qi])
	assert_false(wet_qi.contains("0"),
		"破庙那一格今天两侧都回气，不该出现任何 0（出现了 = 对照组本身坏了），得到 '%s'" % [wet_qi])
	# **屏一个判断都不下**：这几个字出现在按钮上就是外部评审点名禁止的那件事。
	for banned in ["难", "易", "推荐", "不利", "危险"]:
		assert_false(dry_copy.contains(String(banned)),
			("按钮上出现了「%s」—— 外部评审原话是邻接按钮**不显示难度或推荐 build**，"
				+ "而这一格对两套 build 的方向不同，任何把它压成一个词的写法都会对一半玩家说反话。"
				+ "按钮全文 '%s'") % [banned, dry_copy])


## **换一份内容喂进去，屏上那两个数必须跟着换**（Q-3/W-1 那条「改数据不改文案」的形状）。
##
## 做法：把竹林道的 `encounter_tables` 换成**只挂一场**，逐个 `enc.*` 试一遍；
## 期望值走**原始 JSON**（`_w3_raw_regen`，不经 `EncounterSetup`、不经产品那条链）。
##
## **它同时是 M3 那个变异（「把这一格改成一句写死的常量」，含「难度：难」那一类）唯一的自动捕获者**：
## 一句不随内容变的常量在这条门上必然红 —— 全 13 份遭遇里两侧的读数互不相同的有好几组。
## ⚠️ 但它挡不住「换一句同样跟着内容变、只是措辞更差的话」—— **那一半没有牙，照实写在这里**
## （`W1_EXPECTED_BUTTONS_AT_BAMBOO` 那条 golden 挡的是模板本身被改写，也仍然判不了「好不好」）。
func test_w3_the_numbers_follow_the_encounters_the_tile_really_hangs() -> void:
	var host := "tile.qinghe.bamboo_road"   # 站在清河镇看它；换掉它挂的表，屏上那一格必须跟着换
	var seen: Dictionary = {}
	var checked: int = 0
	for enc_id in _w3_every_wired_enc_id():
		var s := _w3_standing_at(SkeletonGameState.WORLD_START_TILE)
		(((s["world"] as Dictionary)["tiles"] as Dictionary)[host] as Dictionary)["encounter_tables"] = [enc_id]
		var btn := _w3_button_to(s, host)
		assert_not_null(btn, "前提：站在清河镇时屏上有一颗通往竹林道的按钮（enc=%s）" % [enc_id])
		if btn == null:
			continue
		checked += 1
		var want := _w3_want_line([enc_id])
		var copy := _route_copy(btn)
		assert_eq(_qi_of(copy), want,
			("把竹林道挂的遭遇换成 '%s' 之后，屏上那一格必须逐字是 '%s'，屏上却是 '%s'。"
				+ "**不跟着换 = 那句话根本不是查出来的**，而内容一动它就开始骗人") % [enc_id, want, copy])
		seen[want] = true
	gut.p("[W3] 换内容门：%d 份遭遇 → %d 句互不相同的内力行" % [checked, seen.size()])
	assert_gt(checked, 10, "前提：至少扫到 11 份装配好的遭遇（否则这道门几乎什么也没扫）")
	assert_gt(seen.size(), 3,
		("前提：这 %d 份遭遇至少要产出 4 句互不相同的话 —— 否则「写死一句常量」这个变异"
			+ "在这道门上也可能全绿") % [checked])


## **只读一侧那个变异必须可见** —— 而挡住它的**不是**「断没断供」这个谓词。
##
## ⚠️ **这一条是本组最容易写成假门的地方，理由写在这里而不是只写在报告里**：
## 今天全仓唯一那份断供（`escort_ironclad`）是**两侧同时断**的，故任何形如「这一格断不断供」的
## 布尔判据，在「只读玩家侧」「只读敌方侧」「两侧读同一份」三个变异下**读数完全相同**——
## 两个自变量被内容绑成了一个。**抓得住它的只有数值本身**：竹林道 6 / 1、石佛崖 6 / 6、
## 破庙 6 / 2~6、黑风寨山脚 6 / 3 …… 故本条先找出**两侧真的不同**的那几份，再逐份断言。
## 找不到就前提红（内容变了它会告诉你，而不是静默空转）。
func test_w3_reading_one_side_would_be_visible() -> void:
	var differing: Array = []
	var same: Array = []
	for enc_id in _w3_every_wired_enc_id():
		var raw := _w3_raw_regen(String(enc_id))
		if (raw["player"] as Array) == (raw["enemy"] as Array):
			same.append(String(enc_id))
			continue
		differing.append(String(enc_id))
		var host := "tile.qinghe.bamboo_road"
		var s := _w3_standing_at(SkeletonGameState.WORLD_START_TILE)
		(((s["world"] as Dictionary)["tiles"] as Dictionary)[host] as Dictionary)["encounter_tables"] = [enc_id]
		var btn := _w3_button_to(s, host)
		if btn == null:
			continue
		var got := _qi_of(_route_copy(btn))
		assert_eq(got, _w3_want_line([enc_id]),
			("'%s' 两侧回气不同（玩家 %s / 敌方 %s）—— 屏必须两侧各印各的。"
				+ "只读一侧 / 两侧读同一份，这一格就会把「你」和「他」说成同一件事，"
				+ "而 U-3 的 2×2 实测这两半是**方向不同的两个效应**（玩家侧断供 = 失效面、"
				+ "敌方侧断供 = 定价）。屏上 '%s'") % [enc_id, raw["player"], raw["enemy"], got])
	gut.p("[W3] 两侧回气不同的遭遇 %d 份 · 两侧相同的 %d 份（%s）" % [
		differing.size(), same.size(), same])
	assert_gt(differing.size(), 3,
		("前提：内容里得有至少四份遭遇两侧回气不同 —— 没有它们，「只读一侧」这个变异"
			+ "在全部模板上都对得上，本组每一条门都抓不到它"))


## **那道可见度闸：与匪患/战绩同一道。**
## `unknown` 那一档连「匪患不明」都还在说「我不知道」，这时冒出一句「每回合内力 你+6 敌+1」
## 等于替它承认了「那里有敌人，而且有几场仗」。
func test_w3_the_qi_line_is_gated_exactly_like_the_ambush_line() -> void:
	var host := "tile.qinghe.bamboo_road"
	for vis in ["unknown", "rough", "known", "insight"]:
		var texts := _neighbor_texts(_mount(_with_visibility(SkeletonGameState.new_game(), host, String(vis))))
		assert_eq(texts.size(), 1, "前提：仍是那一颗竹林道按钮")
		var qi := _qi_of(String(texts[0]))
		if String(vis) == "unknown":
			assert_eq(qi, "",
				("可见度 unknown 那一档，内力那一格必须与匪患/战绩一起闭嘴 —— "
					+ "印出来等于替「匪患不明」承认了那里有敌人。屏上 '%s'") % [texts[0]])
		else:
			assert_ne(qi, "", "可见度 '%s' 那一档，内力那一格该说话了，屏上 '%s'" % [vis, texts[0]])


## **「这条路上根本没人拦你」与「有人拦你、而且他们内力不回」是两句话。**
## 清河镇 `encounter_tables` 为空 → `qi_supply` 里**键不存在** → 那一格整格不印，
## 而**不是**印 `每回合内力 你+0 敌+0`（后者是把「没人」说成了「有人且断供」）。
func test_w3_a_road_with_nobody_on_it_keeps_quiet_about_qi() -> void:
	var s := _w3_standing_at("tile.qinghe.bamboo_road")
	var btn := _w3_button_to(s, SkeletonGameState.WORLD_START_TILE)
	assert_not_null(btn, "前提：站在竹林道时屏上有一颗通往清河镇的按钮")
	if btn == null:
		return
	var copy := _route_copy(btn)
	assert_eq(_qi_of(copy), "",
		("清河镇挂不到任何遭遇，那一格必须整格不印 —— 印 `+0` 就是把「没人拦你」"
			+ "说成了「有人拦你、而且两边都回不了气」。屏上 '%s'") % [copy])
	var supply: Dictionary = SkeletonMain.world_context(s, {}, {})["qi_supply"]
	assert_false(supply.has(SkeletonGameState.WORLD_START_TILE),
		"下推数据里也必须是**键不存在**，不是值为 [0,0]（同 `tally` 那条区分）")


## 全部**装配好**的 `enc.*` id，按字典序（同 `test_world_encounter._every_wired_enc_id` 的口径）。
func _w3_every_wired_enc_id() -> Array:
	var out: Array = []
	for d in SkeletonWorldEncounter.TRIGGER_DIRS:
		var da := DirAccess.open(String(d))
		if da == null:
			continue
		for f in da.get_files():
			if not String(f).ends_with(".json"):
				continue
			var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(d) + String(f)))
			if typeof(parsed) != TYPE_DICTIONARY:
				continue
			var id: String = String((parsed as Dictionary).get("id", ""))
			if id.is_empty() or out.has(id):
				continue
			if SkeletonWorldEncounter.resolve_trigger(id).is_empty():
				continue
			out.append(id)
	out.sort()
	return out



# ============================================================================
# Y1（2026-08-01）：「那几本秘籍下一步在哪」—— 「武学」那一行末尾那一截
#
# ## 病灶（A 阶段实测，读数抄在下面的 golden 表里）
#
# G1 让三套 build 各自吊在一本秘籍后面，屏上因此有三颗灰按钮写着「（需参悟 雷音拳谱）」。
# 而**全游戏说得出「雷音拳谱从哪来」的只有一处** —— Q-3 的 `echo_manual_source`，
# 它的判据是 `reachable_here`（`world_screen.gd` 的 `_echo_parts` ③）：
# **只在玩家已经站在破庙/石佛崖上时才开口**。站在清河镇的新玩家离破庙 **4 天**
# （本组的天数差值门实测）。于是 charter 那句「为了打一个 boss，愿意**去刷一个地点**、
# 找一条线索、换一套 build」的第一个动词在屏上是空的。
#
# ## 这一组门的分工（**四条腿分开钉**，理由同 Q-3 那一组：整串比对红了说不清哪条腿断了）
#
#   · **说了什么** —— 七格逐格 golden（本节第一条），差值形式。
#   · **说得对不对** —— 天数拿**真走一趟** `move_to` 验、占比拿**真 JSON 权重**验。
#   · **是查出来的还是碰巧写对的** —— 换四份内容喂进去（空目录 / 抽掉出处 / 改脚程 / 改权重）。
#   · **该不该说** —— 与 Q-3 那一行**恰有一个开口**；行囊里已经有书时改口；四套全解锁时闭嘴。
#
# ⚠ **本节的测试函数刻意不带 `y1_` 前缀**：代号 Y-1 在本仓**已经被 2026-07-30 那一棒用过一次**
# （`test_world_encounter_trigger.test_y1_mid_band_wiring_targets` / `reports/y1_mid_band_encounters.md`
# ——「中等难度那两格」）。本棒做变异钉时**已经差点把那一条的红算到自己头上**，
# 故这一节改用描述性函数名（同 X1 那两条门的写法），只在 `gut.p` 的 `[Y1]` 标记与本节标题里留代号。
# ============================================================================

## 七格的「武学」那一行**逐字**期望值（`%BuildLabel` 全文，含 Y1 那一截）。
##
## **为什么覆盖全部七格**（同 `Q3_EXPECTED_HERE_ECHO` 的理由）：只列有话说的五格，
## 一个「无条件对每一格都印同一句」的实现照样全绿 —— 而破庙/石佛崖那两格**必须闭嘴**
## 才是本行与 Q-3 的分界（那两格由 Q-3 说「就出在此地」）。
##
## **数字的来源**：`路上 N 天` = 从那一格到破庙的最短天数（本节的真走一趟差值门实测）；
## `30%` = `temple_relic` 里三本能解锁 build 的秘籍权重 6+5+4=15 / 总权重 50（本节的占比门实测）。
const Y1_EXPECTED_BUILD_LINE := {
	"tile.qinghe.town": "武学：通用·拳掌刀飞刀 · 秘籍线索：破庙（路上 3 天 · 30%）",
	"tile.qinghe.bamboo_road": "武学：通用·拳掌刀飞刀 · 秘籍线索：破庙（路上 1 天 · 30%）",
	"tile.qinghe.abandoned_escort": "武学：通用·拳掌刀飞刀 · 秘籍线索：破庙（路上 3 天 · 30%）",
	"tile.qinghe.mass_grave": "武学：通用·拳掌刀飞刀 · 秘籍线索：破庙（路上 5 天 · 30%）",
	"tile.qinghe.blackwind_foothill": "武学：通用·拳掌刀飞刀 · 秘籍线索：破庙（路上 1 天 · 30%）",
	"tile.qinghe.ruined_temple": "武学：通用·拳掌刀飞刀",
	"tile.qinghe.stone_buddha_cliff": "武学：通用·拳掌刀飞刀",
}

## 教着某套 build 门槛功法的秘籍今天全在这张表里。**本组不读屏里那行写死的常量**
## （`SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE`）—— 它从掉表目录里自己推出来，
## 再拿两者比（见 `test_the_hardcoded_table_in_the_screen_is_the_one_main_derives`）。
const Y1_MANUAL_TABLE := "loot.qinghe.temple_relic"


func _y1_build_label(screen: SkeletonWorldScreen) -> Label:
	return screen.get_node("%BuildLabel") as Label


## 站在某一格时屏上那一行「武学：…」的全文。
func _y1_line_at(tile_id: String) -> String:
	return _y1_build_label(_mount(_q3_standing_at(tile_id))).text


## Main 真下推的那份 `manual_trail`（**走 `world_context` 这个唯一构造点**，不手拼一份）。
func _y1_trail_data(state: Dictionary) -> Dictionary:
	return SkeletonMain.world_context(state, {}, SkeletonGameState.load_item_defs(),
		{}, [], false, {}, SkeletonGameState.load_loot_tables())["manual_trail"]


## Y1 那一截（把 `UI["build"]` 那个前缀与 build 中文名剥掉）。空串 = 那一截没出现。
func _y1_trail_of(line: String) -> String:
	var head: String = String(SkeletonBattleLog.UI["build"]).replace("%s", "")
	var i: int = line.find(head)
	var rest: String = line.substr(i + head.length()) if i >= 0 else line
	var sep: String = String(SkeletonBattleLog.UI["equip_sep"])
	var j: int = rest.find(sep)
	return rest.substr(j) if j >= 0 else ""


## **出口判据（差值形式）**：七格逐格，屏上「武学」那一行必须逐字等于那一格该说的话。
##
## **变异钉的红字**：站在清河镇的玩家读不到「那几本秘籍在哪」（或者屏在某一格说了不该说的话）。
func test_each_tile_says_where_the_missing_manuals_are() -> void:
	var ids: Array = Y1_EXPECTED_BUILD_LINE.keys()
	ids.sort()
	var world: Dictionary = (SkeletonGameState.new_game()["world"] as Dictionary)["tiles"]
	assert_eq(ids.size(), world.size(),
		"前提：本表必须覆盖**全部** %d 格（少一格，「无条件对每一格都印同一句」的实现照样全绿）" % [world.size()])
	var spoke: int = 0
	for tid in ids:
		var got: String = _y1_line_at(String(tid))
		if not _y1_trail_of(got).is_empty():
			spoke += 1
		assert_eq(got, String(Y1_EXPECTED_BUILD_LINE[tid]),
			("站在 %s，「武学」那一行应当是 '%s'，屏上却是 '%s' —— "
				+ "这一行是全游戏唯一告诉玩家「那几本秘籍下一步在哪」的地方：少了它，"
				+ "三颗灰按钮上的「（需参悟 雷音拳谱）」就是一个没有地址的要求，"
				+ "而 charter 那句「愿意去刷一个地点」的第一个动词在屏上是空的")
				% [_tile_name(String(tid)), String(Y1_EXPECTED_BUILD_LINE[tid]), got])
	gut.p("[Y1] 七格逐格：%d 格说得出出处、%d 格让位给 Q-3 的「就出在此地」" % [spoke, ids.size() - spoke])
	assert_gt(spoke, 0, "前提：至少有一格真的说了出处（否则整表被「永远闭嘴」满足）")
	assert_lt(spoke, ids.size(), "前提：至少有一格闭嘴（否则整表被「永远开口」满足）")


## **本行与 Q-3 那一行恰有一个开口** —— 只要还有练不了的武学，七格里每一格都必须恰好
## 有一处告诉玩家秘籍在哪：站在出处上是 Q-3 的「就出在此地」，站在别处是本行的「出在 X，路上 N 天」。
##
## **为什么这条值得单独有一道门**：两行各自的门都只看自己那一行 —— 两边同时闭嘴（玩家两处都读不到）
## 与两边同时开口（同一件事说两遍）**都会全绿**。本条是那两道门中间那块没人管的地。
func test_exactly_one_line_tells_the_player_where_the_manuals_are() -> void:
	var ids: Array = Y1_EXPECTED_BUILD_LINE.keys()
	ids.sort()
	var here_marker: String = String(SkeletonBattleLog.UI["echo_manual_source"]).replace("%d", "")
	var rows: PackedStringArray = []
	for tid in ids:
		var screen := _mount(_q3_standing_at(String(tid)))
		var trail_spoke: bool = not _y1_trail_of(_y1_build_label(screen).text).is_empty()
		var echo := _q3_echo(screen)
		var echo_spoke: bool = echo.visible and echo.text.contains(here_marker)
		rows.append("%s[%s%s]" % [_tile_name(String(tid)), "出处" if trail_spoke else "",
			"此地" if echo_spoke else ""])
		assert_ne(trail_spoke, echo_spoke,
			("站在 %s：「武学」那一行%s，Q-3 的「此地」那一行%s —— 两者必须恰有一个开口。"
				+ "两边都闭嘴 = 玩家在这一格无处读到秘籍在哪；两边都开口 = 同一件事说两遍（噪音）")
				% [_tile_name(String(tid)), "说了" if trail_spoke else "没说",
					"说了" if echo_spoke else "没说"])
	gut.p("[Y1] 恰一处开口：%s" % [" ".join(rows)])


## **出口判据（差值形式）：屏上那个「路上 N 天」== 真走一趟之后 `current_day` 的实际增量。**
##
## **另一侧是两条互相独立的路**，都不是我抄的第二张表：
##   ① **穷举**（本文件侧）：从磁盘 tile JSON 的 coords/travel_cost 枚举全部简单路径取最小
##      —— 与产品侧那个 Dijkstra（`SkeletonMain.travel_days_from`）是两种算法；
##   ② **真走一趟**：拿 ① 找到的那条路，一步一步调真实的 `SkeletonGameState.move_to`
##      （`TravelResolver.travel` → 逐日 `WorldTick.day_tick` → `Reducer.apply`）。
## **为什么非要它不可**：`travel_days_from` 是全仓第二处「一次出行要付几天」的算法
## （第一处是 `TravelResolver` 那行 `days_elapsed +=`），而 W-1 当初刻意没有复制它。
## 复制品必须有一道把它按回真身上的门，否则屏上那个数会在 travel_cost 规则变化的那天开始骗人。
func test_the_days_to_the_manual_are_the_days_a_real_walk_costs() -> void:
	var shown: PackedStringArray = []
	var checked: int = 0
	for tid in Y1_EXPECTED_BUILD_LINE.keys():
		var from_id: String = String(tid)
		var state := _q3_standing_at(from_id)
		var trail: Dictionary = _y1_trail_data(state)
		if trail.is_empty() or trail.has("in_bag"):
			continue
		checked += 1
		var to_id: String = String(trail["tile_id"])
		var printed: int = int(trail["days"])
		var path := _y1_cheapest_path(from_id, to_id)
		assert_gt(path.size(), 0, "前提：从 %s 到 %s 得有一条路（穷举侧）" % [from_id, to_id])
		var enumerated: int = 0
		for step in path:
			enumerated += _w1_disk_travel_cost(String(step))
		var walked: int = 0
		var cur := state
		for step in path:
			var before: int = int(cur.get("current_day", 0))
			var r: Dictionary = SkeletonGameState.move_to(cur, String(step),
				RngService.new(SkeletonGameState.BASE_SEED))
			cur = r["state"]
			walked += int(cur.get("current_day", 0)) - before
		shown.append("%s→%s 屏%d 穷举%d 真走%d" % [_tile_name(from_id), _tile_name(to_id),
			printed, enumerated, walked])
		assert_eq(printed, enumerated,
			("站在 %s，屏上写着到 %s 要 %d 天，而穷举全部路径的最小值是 %d 天 —— "
				+ "屏在骗人：玩家会照这个数安排这一趟，而天数是这一屏上唯一只能靠出行推进的量")
				% [_tile_name(from_id), _tile_name(to_id), printed, enumerated])
		assert_eq(walked, printed,
			("站在 %s，屏上写着到 %s 要 %d 天，而真的一步步走过去 current_day 只涨了 %d 天 —— "
				+ "屏上那条算法与 TravelResolver 已经分叉了")
				% [_tile_name(from_id), _tile_name(to_id), printed, walked])
	gut.p("[Y1] 天数差值门：%s" % [" · ".join(shown)])
	assert_gte(checked, 3, "前提：至少三格真的印了出处（否则这道门几乎什么都没走）")


## **换四份内容喂进去，屏上那句话必须跟着换** —— 挡「一张逐格照抄今天内容的写死表」。
##
## **为什么上面那些门挡不住它**（Q-4 那次的教训，本仓已经付过一次账）：七格看着是七个样本，
## 但它们背后只有一份内容；任何「只读今天内容」的期望值都与一张今天恰好写对的表逐条相同。
## **堵住它的只能是换输入。**
func test_the_manual_trail_follows_the_content_it_was_read_from() -> void:
	var base := SkeletonGameState.new_game()
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()

	# ① **目录没注入 → 那一截整格不出现**（`world_context` 的空默认值那条降级路径）。
	#    这是唯一能把「屏上那句话是查出来的」与「它是一句碰巧写对的常量」分开的量法。
	var blind := _mount_with_status_catalogs(base, SkeletonGameState.load_status_names(),
		SkeletonGameState.load_status_resists(), {})
	assert_eq(_y1_trail_of(_y1_build_label(blind).text), "",
		("掉表目录没注入时那一截必须整格消失（不编数、不留半句话）—— 屏上却是 '%s'。"
			+ "它还在 = 那句话根本不是从掉表里查出来的") % [_y1_build_label(blind).text])

	# ② **把破庙那一格的两条通道都抽掉 → 出处必须改口成石佛崖**（今天唯一的第二个水龙头）。
	var no_temple := base.duplicate(true)
	var temple: Dictionary = ((no_temple["world"] as Dictionary)["tiles"] as Dictionary)["tile.qinghe.ruined_temple"]
	temple["loot_tables"] = []
	temple["encounter_tables"] = []
	var moved: String = _y1_trail_of(_y1_build_label(_mount(no_temple)).text)
	assert_true(moved.contains(_tile_name("tile.qinghe.stone_buddha_cliff")),
		("破庙不再产那张表之后，屏上该改口指石佛崖（今天唯一的第二个水龙头）—— 得到 '%s'。"
			+ "不改口 = 那个地名是写死的") % [moved])
	assert_false(moved.contains(_tile_name("tile.qinghe.ruined_temple")),
		"破庙已经不产那张表了，屏上不该再提它 —— 得到 '%s'" % [moved])

	# ③ **改一格的脚程 → 天数跟着换**（而且指的还得是同一条路上那一格）。
	var slow := _w1_with_travel_cost(base, "tile.qinghe.bamboo_road", 9)
	var slow_line: String = _y1_trail_of(_y1_build_label(_mount(slow)).text)
	assert_true(slow_line.contains(String(SkeletonBattleLog.UI["travel_days"]) % [10]),
		("把竹林道的脚程改成 9 天之后，到破庙就是 9+1=10 天，屏上却是 '%s' —— "
			+ "那个数不跟着内容换 = 它不是算出来的") % [slow_line])

	# ④ **改掉表权重 → 那个百分数跟着换**（把三本能解锁 build 的秘籍权重加倍）。
	var heavier := tables.duplicate()
	heavier[Y1_MANUAL_TABLE] = _y1_table_with_manual_weight_doubled(
		tables[Y1_MANUAL_TABLE] as LtLootTableDef, items)
	var rich := _mount_with_status_catalogs(base, SkeletonGameState.load_status_names(),
		SkeletonGameState.load_status_resists(), heavier)
	var rich_line: String = _y1_trail_of(_y1_build_label(rich).text)
	var base_line: String = _y1_trail_of(_y1_build_label(_mount(base)).text)
	gut.p("[Y1] 换内容：原表 '%s' · 秘籍权重加倍 '%s'" % [base_line, rich_line])
	assert_ne(rich_line, base_line,
		("把那张表里三本秘籍的权重加倍之后，屏上那个百分数必须跟着涨 —— 两句话却逐字相同（'%s'）。"
			+ "不跟着换 = 那个数是抄的，不是从权重算的，而它一旦抄错就是在承诺一个不存在的掉率")
			% [base_line])
	# **这一份内容的占比恰好不是 100 的整数倍**（30/65 = 4615bp），故它是本文件里**唯一**
	# 能把「向上取整」与「截断」分开的那个样本：47 vs 46。**这条断言是 M4 变异钉逼出来的** ——
	# 今天真内容的两个读数（3000bp / 1800bp）都是整百，两种取整逐值相同，
	# 于是「把 1..99bp 印成 0%」这类谎话在本节其余每一条门下面都是全绿的。
	# 玩家侧后果：一张只有 0.5% 出秘籍的表会被屏印成「0% 是你缺的」= 「这地方不出」，那是假话。
	assert_true(rich_line.contains(String(SkeletonBattleLog.UI["build_trail"]) % [
			_tile_name("tile.qinghe.ruined_temple"),
			String(SkeletonBattleLog.UI["travel_days"]) % [3], 47]),
		("秘籍权重加倍之后那张表的占比是 30/65 = 4615bp，向上取整 = 47%%（截断会给 46%%）—— "
			+ "屏上却是 '%s'") % [rich_line])


## **占比那个数的算法本身**（不经屏，直接对 Main 那个静态量口径）：
## 一次 `LtLootSystem.roll` 的**期望占比** = `(roll_count × 命中权重 + 保底命中数 × 总权重)
## ÷ ((roll_count + 保底件数) × 总权重)`。今天 `temple_relic` 是 roll_count 1 / guaranteed []，
## 故它退化成加权占比 15/50 = 30%。**保底那一项必须算进来**：内容哪天把一本秘籍放进 guaranteed，
## 屏上那个数就该跳，否则「白送」的那一天它仍然印着 30% —— 那是这一行最不能说错的一件事。
func test_the_manual_share_is_computed_from_the_real_weights() -> void:
	var raw := _y1_raw_loot_table(Y1_MANUAL_TABLE)
	assert_false(raw.is_empty(), "前提：磁盘上得有 '%s' 这张表" % [Y1_MANUAL_TABLE])
	var taught := _q3_skills_taught_by(_q3_items_in_loot_table(Y1_MANUAL_TABLE))
	var total_w: int = 0
	var hit_w: int = 0
	for e in (raw.get("entries", []) as Array):
		var w: int = int((e as Dictionary).get("weight", 0))
		total_w += w
		var iid: String = String((e as Dictionary).get("item_id", ""))
		for skill in taught:
			if String(taught[skill]) == iid and _y1_is_gate_skill(String(skill)):
				hit_w += w
				break
	assert_eq(int(raw.get("roll_count", 0)), 1,
		"前提：这条期望值是按 roll_count=1 手算的（内容改了就来改这一段，别改产品）")
	assert_eq((raw.get("guaranteed", []) as Array).size(), 0,
		"前提：这张表今天没有保底（有了保底，下面那个手算的分母就不再是总权重）")
	assert_gt(hit_w, 0, "前提：那张表里真的有能解锁 build 的秘籍")
	# **取整规则在这里手写一遍，刻意不调 `SkeletonGameState.percent_ceil`**（M4 变异钉逼出来的）：
	# 拿被测那一侧的函数去算期望值，等于让门跟着变异一起动 —— 实测把 `percent_ceil` 改成截断之后，
	# 本条与本节其余每一条**全绿**。较弱的那一侧必须离真身足够远，否则它量的是「两边一致」不是「对」。
	var want_pct: int = 0 if 10000 * hit_w / total_w <= 0 else (10000 * hit_w / total_w + 99) / 100
	var trail: Dictionary = _y1_trail_data(SkeletonGameState.new_game())
	gut.p("[Y1] 占比：能解锁 build 的秘籍权重 %d / 总权重 %d → %d%%（屏上 %d%%）"
		% [hit_w, total_w, want_pct, int(trail.get("chance_percent", -1))])
	assert_eq(int(trail.get("chance_percent", -1)), want_pct,
		"屏上那个百分数必须等于按真权重算出来的那个数（得到 %s）" % [trail])
	assert_lt(want_pct, 100,
		"这个数不许是 100 —— 那就是把掉率说成了保证，而秘籍白送正是 G1 修掉的那个洞")


## **那个数随玩家已学的功法缩小** —— 它说的是「你还缺的那几本」，不是「表里有几本秘籍」。
## 学掉寒潭掌（权重 6）之后：15/50 = 30% → 9/50 = 18%。
## **变异钉的红字**：屏上那个数不动 = 它数的是内容里有几本书，而不是玩家还缺几本 ——
## 那会让一个已经学了两门的玩家以为出货率跟第一天一样高。
func test_the_manual_share_shrinks_as_the_player_learns() -> void:
	var before: String = _y1_trail_of(_y1_line_at(SkeletonGameState.WORLD_START_TILE))
	var learned := SkeletonGameState.new_game()
	((learned["inventory"] as Dictionary)["learned_skills"] as Array).append("skill.palm.hantan_zhang")
	var after: String = _y1_trail_of(_y1_build_label(_mount(learned)).text)
	gut.p("[Y1] 学一门之前 '%s' · 之后 '%s'" % [before, after])
	assert_false(before.is_empty(), "前提：新游戏那一屏真的印了出处")
	assert_false(after.is_empty(), "前提：还剩两套没解锁，那一行不该闭嘴")
	assert_ne(after, before,
		("学掉一门功法之后，屏上那个占比必须变小（分子里少了一本）—— 两句话却逐字相同（'%s'）。"
			+ "不变 = 它数的是「表里有几本书」而不是「你还缺几本」") % [before])


## **书已经在行囊里时，这一行改口说「参悟」而不是支使玩家再走一趟。**
##
## **为什么这一档非有不可**：`is_build_unlocked` 读的是 `learned_skills`，故一个刚搜到雷音拳谱、
## 还没参悟的玩家，那套 build 仍然是灰的。此时印「秘籍出在破庙（路上 4 天）」是一句真话，
## 却把他支使去走一趟他不必走的路 —— 而「参悟」区在折叠线以下，他滚不到那儿去自己发现。
##
## 三档一起钉（差值形式）：没有书 → 出处；有书没学 → 「行囊里已有 N 本」；全学完 → 整截消失。
func test_a_manual_already_in_the_bag_is_not_a_journey() -> void:
	var away: String = _y1_trail_of(_y1_line_at(SkeletonGameState.WORLD_START_TILE))
	assert_true(away.contains(_tile_name("tile.qinghe.ruined_temple")),
		"前提：空行囊时这一行指的是破庙，得到 '%s'" % [away])

	var holding := SkeletonGameState.new_game()
	((holding["inventory"] as Dictionary)["owned"] as Dictionary)["item.manual.leiyin_quan_pu"] = 1
	var in_bag: String = _y1_trail_of(_y1_build_label(_mount(holding)).text)
	assert_eq(in_bag, String(SkeletonBattleLog.UI["build_trail_in_bag"]) % [1],
		("行囊里已经躺着一本待参悟的秘籍时，这一行必须改口说「参悟」（0 天）而不是指路（4 天）—— "
			+ "得到 '%s'") % [in_bag])

	var done := SkeletonGameState.new_game()
	var ls: Array = (done["inventory"] as Dictionary)["learned_skills"]
	for lid in SkeletonGameState.BUILD_CHOICES:
		var req: String = String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(String(lid), ""))
		if not req.is_empty():
			ls.append(req)
	for lid in SkeletonGameState.BUILD_CHOICES:
		assert_true(SkeletonGameState.is_build_unlocked(done, String(lid)),
			"前提：四套 build 现在全解锁了（'%s' 没有）" % [lid])
	assert_eq(_y1_trail_of(_y1_build_label(_mount(done)).text), "",
		"四套武学全解锁之后这一截必须整格消失 —— 一条恒在的告示会退化成背景噪音")


## **屏上那句话与 Q-3 那行写死的常量指的是同一张表**（两份真相源的 drift 门）。
##
## Q-3 在屏里写死了 `BUILD_MANUAL_LOOT_TABLE`，并在自己的注释里承认「它是本屏唯一一处写死的内容端点」。
## Y1 这一侧是**推**出来的（Main 拿掉表目录 × 物品目录 × `BUILD_UNLOCK_SKILL` 现算）。
## 两者今天必须指同一张表 —— 不然屏上两行会各说各话：一行说「就出在此地」，另一行说「出在别处」。
func test_the_hardcoded_table_in_the_screen_is_the_one_main_derives() -> void:
	var trail: Dictionary = _y1_trail_data(SkeletonGameState.new_game())
	assert_eq(String(trail.get("table_id", "")), SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE,
		("Main 推出来的秘籍出处表是 '%s'，而屏里 Q-3 那行写死的是 '%s' —— 两行会各说各话")
			% [trail.get("table_id", ""), SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE])
	assert_eq(String(trail.get("table_id", "")), Y1_MANUAL_TABLE,
		"本文件那个常量也该跟着（它只是给红字一个人读得懂的名字）")
	# **「那儿的收获里 X%」这句话的前提**：被点名那一格只产一张掉表。
	# 一格挂两张表时，那半句会把两张表的收获混成一句 —— 那时该把这半句拆开，而不是改这道门。
	var grid: WorldGrid = SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game())
	var tile: WorldTileState = SkeletonGameState.find_tile(grid, String(trail["tile_id"]))
	var yields: Array = []
	for t in tile.loot_tables:
		if not yields.has(String(t)):
			yields.append(String(t))
	for enc in tile.encounter_tables:
		var tb: String = String(SkeletonGameState.BATTLE_SPOILS.get(String(enc), ""))
		if not tb.is_empty() and not yields.has(tb):
			yields.append(tb)
	assert_eq(yields.size(), 1,
		("前提：被点名的 %s 今天只产一张掉表（得到 %s）—— 一格产两张表时「那儿的收获里 X%%」"
			+ "会把两张表混成一句，那时该拆这半句话，不是改这道门") % [_tile_name(tile.id), yields])


## **横向余量**（同 `test_longest_neighbor_button_is_measured` / `test_vitals_line_stays_a_single_line`）：
## 这一行是塞进既有那一行的，塞不下就会撑破可用宽（横向滚动是关掉的 → 撑破 = 被裁掉）。
## 🔴 **可用宽是实测的 620px，不是 `VIEW_W − 12 = 628`**（AK1 立、AM1 改到这里；见 `_usable_width`）。
## **两个数都量**：今天的实际形态（510px），与「最长 build 名 × 最长地名 × 两位数天数」的构造上界（564px）。
## **两个数共用同一个分母**：它们是同一个 Label 在同一屏上的两种文案（第二种是就地改 `text` 量出来的），
## 故这里只量一次 —— 不是省，是**本来就只有一屏**。
func test_the_build_line_stays_a_single_line() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var lbl := _y1_build_label(screen)
	var usable := _usable_width(screen, "新游戏那一屏的「武学」行")
	gut.p("[Y1] 今天的「武学」行 = '%s'，宽 %.0fpx 高 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）"
		% [lbl.text, lbl.get_combined_minimum_size().x, lbl.get_combined_minimum_size().y,
			usable, usable - lbl.get_combined_minimum_size().x])
	assert_false(_y1_trail_of(lbl.text).is_empty(),
		"前提：量的那一行真的挂着 Y1 那一截（否则这道门量的是 Y1 之前的那一行）")
	assert_lt(lbl.get_combined_minimum_size().y, 24.0,
		"「武学」那一行必须仍是单行（≥24px = 换了行 → 四颗候选按钮跟着往下掉一行）")
	assert_lt(lbl.get_combined_minimum_size().x, usable,
		"「武学」那一行不得撑破**实测**可用宽 %.0fpx" % [usable])
	# 构造上界：最长的 build 中文名 + 最长的 tile 中文名 + 两位数天数 + 两位数百分比。
	var longest_build: String = ""
	for k in SkeletonBattleLog.BUILD_NAME:
		var n: String = String(SkeletonBattleLog.BUILD_NAME[k])
		if n.length() > longest_build.length():
			longest_build = n
	var longest_tile: String = ""
	for fname in _tile_files():
		var n: String = String(_raw_json(P2_TILES_DIR + String(fname)).get("display_name", ""))
		if n.length() > longest_tile.length():
			longest_tile = n
	lbl.text = String(SkeletonBattleLog.UI["build"]) % [longest_build] \
		+ String(SkeletonBattleLog.UI["build_trail"]) % [
			longest_tile, String(SkeletonBattleLog.UI["travel_days"]) % [99], 99]
	gut.p("[Y1] 构造上界 = '%s'，宽 %.0fpx 高 %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）"
		% [lbl.text, lbl.get_combined_minimum_size().x, lbl.get_combined_minimum_size().y,
			usable, usable - lbl.get_combined_minimum_size().x])
	assert_lt(lbl.get_combined_minimum_size().y, 24.0, "构造上界也必须是单行")
	assert_lt(lbl.get_combined_minimum_size().x, usable,
		("最长形态撑破了**实测**可用宽 %.0fpx —— 内容再加一个更长的地名就会被裁掉。" % [usable])
		+ "到那一步该把这一截挪进一个自己的 Label（代价：%Box 多一个子节点 + 内容最小高 +16px）")


## `from_id → to_id` 的**最省天数的那条简单路径**（返回沿途**进入**的 tile 序列，不含起点）。
## **穷举全部简单路径**，与产品侧那个 Dijkstra 是两种算法 —— 期望值那一侧不许抄被测那一侧。
## 走的是磁盘 tile JSON（`_w1_edges` / `_w1_disk_travel_cost`），不经 `assemble_world_grid`。
func _y1_cheapest_path(from_id: String, to_id: String) -> Array:
	var adj: Dictionary = {}
	for e in _w1_edges():
		var f: String = String((e as Dictionary)["from"])
		if not adj.has(f):
			adj[f] = []
		(adj[f] as Array).append(String((e as Dictionary)["to"]))
	var best: Array = []
	var best_cost: int = -1
	var stack: Array = [{"at": from_id, "path": [], "cost": 0}]
	while not stack.is_empty():
		var node: Dictionary = stack.pop_back()
		if String(node["at"]) == to_id and not (node["path"] as Array).is_empty():
			if best_cost < 0 or int(node["cost"]) < best_cost:
				best_cost = int(node["cost"])
				best = (node["path"] as Array).duplicate()
			continue
		for nb in (adj.get(String(node["at"]), []) as Array):
			if (node["path"] as Array).has(String(nb)) or String(nb) == from_id:
				continue
			var path: Array = (node["path"] as Array).duplicate()
			path.append(String(nb))
			stack.append({"at": String(nb), "path": path,
				"cost": int(node["cost"]) + _w1_disk_travel_cost(String(nb))})
	return best


## 磁盘上那张掉表的原始 JSON（期望值那一侧的独立路径，不经 `LtLootTableDef`）。
func _y1_raw_loot_table(table_id: String) -> Dictionary:
	for path in _q3_json_files(Q3_LOOT_DIR):
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if parsed is Dictionary and String((parsed as Dictionary).get("id", "")) == table_id:
			return parsed
	return {}


## 这门功法是不是某套 build 的参悟门限（`BUILD_UNLOCK_SKILL` 里非空的那几条）。
func _y1_is_gate_skill(skill_id: String) -> bool:
	for lid in SkeletonGameState.BUILD_UNLOCK_SKILL:
		if String(SkeletonGameState.BUILD_UNLOCK_SKILL[lid]) == skill_id:
			return true
	return false


## **测试侧 fixture**：把一张掉表里「教得了某套 build」的那几本秘籍权重加倍（换一份内容喂进去）。
func _y1_table_with_manual_weight_doubled(table: LtLootTableDef, item_defs: Dictionary) -> LtLootTableDef:
	var raw: Dictionary = table.to_dict()
	for e in (raw["entries"] as Array):
		var entry: Dictionary = e
		var def: Variant = item_defs.get(String(entry.get("item_id", "")), null)
		if def == null:
			continue
		var item: LtItemDef = def
		if item.item_type == LtItemDef.MANUAL_TYPE and _y1_is_gate_skill(item.learn_skill_id):
			entry["weight"] = int(entry["weight"]) * 2
	return LtLootTableDef.from_dict(raw)


# ---------- AP1（2026-08-02）：「强敌」那一行末尾的战绩 ----------
#
# ## 病灶：阶段报告 §〇 第 3 条，每一版都写着，从来没人动
#
# > 破庙那个 boss 打赢之后什么都不会发生 —— 没有胜利判定、没有通关、没有期限，
# > 而且那颗按钮可以无限次再按。**这不是漏做，是还没设计。**
#
# **而实测把这句话砍成了两半，两半的答案相反：**
#   · **状态那一半六棒前就成立了** —— `SkeletonGameState._outcome_deltas` ③ 把
#     `npc.qinghe.boss_jingang` 从 `outcome.casualties.enemy` 落进 `record.defeated`
#     （`game_state.gd:986-1006`），`test_skeleton_main.test_beating_the_boss_is_recorded_in_state`
#     拿一场**真战斗**钉着它。**「BOSS_ENC 在 state 里连一个记账位都没有」那句话说的是
#     `BATTLE_SPOILS`（掉表）那一位**（`game_state.gd:389`/`:404`），不是战绩那一位。
#   · **不成立的是「屏上看得见」那一半** —— `SkeletonMain._tile_tally` **刻意**不收 boss
#     （它挂在「匪患披露」旁边，说的是「赶路会撞上什么」，而 boss 撞不上），
#     `%BossLabel` 则无条件印「强敌：…」：**打赢之前与打赢之后，全屏逐字相同。**
#
# 故本组守的是那条**接上去的线**，而不是一个新机制：`_boss_offer.knockdowns` → `%BossLabel` 末尾。
# **AP1 当时零新节点**（R10-10 后来的 `%CompletionLabel` 在固定 header，`BOX_CHILDREN` 仍 25 项）·
# **零新 `world_context` 顶层键**（两键都在 `boss` 子 dict 里）·
# **零新状态**（`StateHash` 逐位不变，故一切 `--loopsim` 留档的 `final_hash` 一位不动）。
#
# ## 本组四条门各自要抓的东西（写在这里，免得下一棒以为它们在测同一件事）
#
#   ① `..._says_nothing_until_you_have_actually_put_him_down`：**三向**，第三向
#      （打过很多仗、赢过很多场、但**从没放倒过 boss**）挡的是「把分子接成 `battles_fought`
#      或 `record.wins`」这一整类错接线 —— 那两个数在今天的任何 fixture 里都会跟着涨。
#   ② `..._counts_the_same_way_the_tile_buttons_do`：**差值形式**，期望值走原始 JSON 名册 +
#      裸 `record.defeated`，一次都不经 `enemy_roster`/`times_defeated`/`_boss_offer`。
#      **反空转前提**：期望值必须真的非空、且真的 > 1（否则「恒印 1」也能全绿）。
#   ③ `..._shows_wherever_you_stand`：站在破庙与站在别处**两屏都要印** —— 挡「顺手把它挂上
#      `%BossExposureLabel` 那道 `here` 闸」。主语不同（你干过什么 vs 那一格的内容），
#      披露口径就不同，而这条差别在源码里只有一行，肉眼极易抄错。
#   ④ `..._is_measured`：横向余量，分母走 `_usable_width`（实测 620px，不是 628）。


## 屏上「强敌」那一行的实际文案（隐藏 = 空串，同 `_q4_text` 的口径）。
func _ap1_boss_text(screen: SkeletonWorldScreen) -> String:
	var lbl := screen.get_node_or_null("%BossLabel") as Label
	if lbl == null or not lbl.visible:
		return ""
	return lbl.text


## 屏上那一行里**属于战绩的那一截**（没有就是空串）。按 `UI["boss_cleared"]` 的前缀切。
func _ap1_record_tail(screen: SkeletonWorldScreen) -> String:
	var text := _ap1_boss_text(screen)
	var head := String(SkeletonBattleLog.UI["boss_cleared"]).split("%")[0]
	var at := text.find(head)
	return "" if at < 0 else text.substr(at)


## **独立路径**：boss 那一场的敌方名册（原始 JSON，经 `_raw_enemies_of`，**不去重**）→
## 拿裸 `record.defeated` 求和 → 期望的那一截文案（0 → 空串）。
## 一次都不经 `SkeletonWorldEncounter.enemy_roster` / `SkeletonGameState.times_defeated` /
## `SkeletonMain._boss_offer`，故「名册查错了」「把 wins 当成 defeated」「忘了求和」各自都对不上。
func _ap1_expected_record_tail(state: Dictionary) -> String:
	var seen: Dictionary = {}
	var knockdowns: int = 0
	for cid in _raw_enemies_of(SkeletonGameState.BOSS_ENC):
		if String(cid).is_empty() or seen.has(String(cid)):
			continue
		seen[String(cid)] = true
		knockdowns += int(((state["record"] as Dictionary)["defeated"] as Dictionary).get(String(cid), 0))
	if knockdowns <= 0:
		return ""
	return String(SkeletonBattleLog.UI["boss_cleared"]) % [knockdowns]


## ① **三向对照**：没放倒过 → 那一行一个字都不多；放倒过 → 多一格；
## **打过很多仗、赢过很多场、但从没碰过 boss → 仍然一个字都不多。**
##
## **第三向是本条真正的判据**（前两向只证明「有反应」），而**它唯一抓得住、别的门都抓不住的那个
## 变异是实测出来的、不是我猜的**：
##   · **`_boss_offer` 把 `record.defeated` 整张表求了和**（忘了限定在 boss 的名册上 —— 一行 `for`
##     的写法差别）：实测 **只有本条红，②③④ 全绿**，红字是「曾放倒 112 人次」。
##     它在前两向上**逐字正确**（新游戏 0、只放倒过 boss 一次时也恰好 1），故那两向看不见它。
##   · 对照：把分子换成 `record.wins` 时**四条一起红**（前两向也拦得住）—— 故那个变异**不能**用来
##     论证第三向的必要性。**这一条我第一版写反了，是变异钉当场纠的**（AL1 那条「记号留下了，
##     句子走了」的同族：一句没被跑过的因果，读起来和被跑过的一模一样）。
##
## **⚠ 0 刻意不印，而这是判据不是省字**：`record` 里没有「你挑战过 boss 几次」这一位
## （败绩只有 `losses`/`loss_streak` 两个**整局**计数），故 0 分不出「还没去过」与「去了打不过」——
## 而这两种零要玩家做的事完全相反。P2 那一格靠 `battles_fought` 把两种零撬成两句话；
## **本区撬不开，故它闭嘴，不编第三句。** 本条第三向同时把这个决定钉住：
## 有人将来给 0 补一句「未曾取胜」，本条会红一次 —— **那正是一次显式决定该有的样子。**
func test_the_boss_line_says_nothing_until_you_have_actually_put_him_down() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_gt(boss_cids.size(), 0,
		"前提：boss 那一场真挂得到敌方名册（空名册 ⇒ 这个数恒为 0 ⇒ 下面三向在同一个空档位上互相满足）")
	if boss_cids.is_empty():
		return
	var boss_cid := String(boss_cids[0])

	var fresh := _mount(SkeletonGameState.new_game())
	var beaten := _mount(_with_record(SkeletonGameState.new_game(), 3, {boss_cid: 1}))
	# 第三向：打过 40 场、赢过一大堆、放倒过**别人**很多次 —— 唯独没碰过 boss。
	var others: Dictionary = {}
	for cid in _every_roster_character(SkeletonGameState.new_game()):
		if String(cid) != boss_cid:
			others[String(cid)] = 7
	assert_gt(others.size(), 0, "前提：内容里存在 boss 之外的敌人（否则第三向与第一向是同一个 fixture）")
	var busy_state := _with_record(SkeletonGameState.new_game(), 40, others)
	((busy_state["record"] as Dictionary))["wins"] = 12
	var busy := _mount(busy_state)

	gut.p("[AP1] 三向：新游戏='%s' · 放倒过一次='%s' · 打过40场没碰过他='%s'"
		% [_ap1_boss_text(fresh), _ap1_boss_text(beaten), _ap1_boss_text(busy)])

	assert_eq(_ap1_record_tail(fresh), "",
		("还没放倒过他时，「强敌」那一行不许多说一个字 —— 印一句「未曾取胜」会把「还没去过」"
			+ "和「去了打不过」说成同一件事，而这两种零要玩家做的事完全相反。得到 '%s'")
			% [_ap1_boss_text(fresh)])
	assert_eq(_ap1_record_tail(beaten), String(SkeletonBattleLog.UI["boss_cleared"]) % [1],
		"放倒过一次之后那一行必须改口，得到 '%s'" % [_ap1_boss_text(beaten)])
	assert_eq(_ap1_record_tail(busy), "",
		("打过 40 场、赢过 12 场、放倒过 %d 个**别的**敌人，但一次都没放倒过金刚尊者 —— "
			+ "那一行仍然不许多说一个字。**这一向红了，最可能是 `_boss_offer` 把 `record.defeated` "
			+ "整张表求了和（忘了限定在 boss 那一场的名册上）** —— 实测那个变异只红本条、"
			+ "②③④ 全绿，因为它在前两向上逐字正确。得到 '%s'")
			% [others.size(), _ap1_boss_text(busy)])
	assert_ne(_ap1_boss_text(fresh), _ap1_boss_text(beaten),
		"前提：整行文案在两向之间确实变了（不然上面比的是一段不存在的尾巴）")
	assert_eq(_ap1_boss_text(fresh), _ap1_boss_text(busy),
		"第一向与第三向的整行文案必须逐字相同（两者都是「还没放倒过他」）")


## ② **差值形式**：屏上那一截必须逐字等于 state 里真实的战绩记录，期望值走**独立路径**。
##
## 穷举 4 档人次 × 2 个站位（破庙 / 清河镇），每一屏都对一次。
##
## **⚠ 反空转前提（AB1 那条：等价类的门要问「有没有一种改动能让两侧按构造相等」）**：
## 若 boss 名册恰好为空、或全部 fixture 的人次都是 0，两侧会**按构造**同为空串而主断言恒真。
## 故末尾三条前提：名册非空 · 至少出现过一档非空文案 · 至少出现过一个 **> 1** 的人次
## （只有 1 的话，「恒印 1」这种实现也能全绿 —— 那正是 Y1 的 M4 撞到的「真实内容只产生一个值」）。
func test_the_boss_line_counts_the_same_way_the_tile_buttons_do() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_gt(boss_cids.size(), 0, "前提：boss 那一场真挂得到敌方名册")
	if boss_cids.is_empty():
		return
	var boss_cid := String(boss_cids[0])
	var seen_tails: Dictionary = {}
	var max_count: int = 0
	for count in [0, 1, 2, 9]:
		for stand_at in [SkeletonGameState.BOSS_TILE, SkeletonGameState.WORLD_START_TILE]:
			var state := SkeletonGameState.new_game()
			state["player_tile"] = String(stand_at)
			state = _with_record(state, 5, {} if int(count) <= 0 else {boss_cid: int(count)})
			var want := _ap1_expected_record_tail(state)
			var got := _ap1_record_tail(_mount(state))
			if not want.is_empty():
				seen_tails[want] = true
				max_count = maxi(max_count, int(count))
			assert_eq(got, want,
				("人次 %d · 站在 %s：「强敌」那一行的战绩那一截必须逐字等于 `record.defeated` 里"
					+ "真实的数（期望值走原始 JSON 名册 + 裸 dict 求和，一次都不经 `enemy_roster`/"
					+ "`times_defeated`/`_boss_offer`）—— 期望 '%s'，屏上 '%s'")
					% [int(count), stand_at, want, got])
	gut.p("[AP1] 差值门：出现过的战绩文案 %s" % [seen_tails.keys()])
	assert_gt(seen_tails.size(), 0,
		"前提（反空转）：枚举里必须真的出现过非空的那一档，否则上面每一条都在 '' == '' 上互相满足")
	assert_gt(max_count, 1,
		("前提（反空转）：枚举里必须真的出现过 **> 1** 的人次 —— 只有 0/1 两个值时，"
			+ "「有就恒印 1」这种实现也会全绿（Y1 的 M4：真实样本只产生一个值 ⇒ 这条轴上零样本）"))


## ③ **站在哪里都印** —— 它说的是**你**干过什么，不是破庙那一格的内容。
##
## **它挡的是一行代码级别的抄错**：紧挨着的 `%BossExposureLabel` 挂着 `here` 那道闸
## （理由见 `world_screen._refresh_boss_exposure`：boss 身上挂什么是**那一格的内容**，
## 对没走到跟前的人还不是他探明的事）。**主语不同，披露口径就不同** —— 而两者在
## `_refresh_boss` 里只隔几行，顺手挂上去在阅读时看不出任何异常。
##
## 正对照一并放进来：同一份 state 下，**「强敌身上」那一行必须仍然只在破庙那一屏出现** ——
## 否则本条会在「两道闸一起被拆掉」时静默通过。
func test_the_boss_record_shows_wherever_you_stand() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_gt(boss_cids.size(), 0, "前提：boss 那一场真挂得到敌方名册")
	if boss_cids.is_empty():
		return
	var want := String(SkeletonBattleLog.UI["boss_cleared"]) % [2]
	var here_state := _with_record(_q4_standing_at(SkeletonGameState.BOSS_TILE), 5, {String(boss_cids[0]): 2})
	var away_state := _with_record(_q4_standing_at(SkeletonGameState.WORLD_START_TILE), 5, {String(boss_cids[0]): 2})
	var here := _mount(here_state)
	var away := _mount(away_state)
	gut.p("[AP1] 在场='%s' · 不在场='%s'" % [_ap1_boss_text(here), _ap1_boss_text(away)])
	assert_eq(_ap1_record_tail(here), want, "站在破庙那一屏须印战绩，得到 '%s'" % [_ap1_boss_text(here)])
	assert_eq(_ap1_record_tail(away), want,
		("站在清河镇那一屏**同样**须印战绩 —— 这一格说的是你自己干过什么，不是破庙那一格的内容，"
			+ "故它不挂 `%%BossExposureLabel` 那道 `here` 闸。得到 '%s'") % [_ap1_boss_text(away)])
	# 正对照：`here` 那道闸本身必须还在（否则本条会在「两道闸一起没了」时静默通过）。
	assert_ne(_q4_text(here), "", "前提：破庙那一屏「强敌身上」那一行仍然出现")
	assert_eq(_q4_text(away), "",
		("对照：「强敌身上」那一行**必须仍然**只在破庙那一屏出现 —— 它与本格的披露口径不同，"
			+ "两者一起放开就说明有人把两道闸当成了一道。得到 '%s'") % [_q4_text(away)])


## ④ **布局收尾动作**（lab CLAUDE.md：「改 UI 的收尾动作是量一次真实布局」）。
##
## **本条是重量的，不是照抄 Q-4 的结论**（AM1 立的「先量再决定」）：Q-4 判「不能接在
## `%BossLabel` 末尾」用的是**它那一整句**的读数（接上 606px、真余量 14px），
## 而本棒接上去的是一格 8 个字符宽的短读数 —— **同一条纪律在短读数上对、在整句上可能给相反答案**
## （Q-3 §9.3 那条教训的直接继承）。故这里把两个数都量出来印在测试输出里。
##
## 取**最宽的那一屏**：站在破庙（那一行同时带「就在此地」与战绩）× 人次取一个四位数
## —— 屏上真到得了这个数吗？到不了，**故它是上界不是现状**，这一点写在红字里，
## 免得下一个人把它当成一句现状陈述。
##
## **变异钉**：往 `UI["boss_cleared"]` 里多塞三十几个汉字 → 撑破**实测**可用宽（620px）时本条红。
##
## 🔴 **分母必须取「不带战绩的那一屏」，而这是变异钉当场逼出来的**（AK1「量具的分母也会腐烂」
## 那条的下一个实例）。第一版拿**同一屏**当分母，M5b 跑出来的红字是：
## > `[696.0] expected to be < than [696.0]` … 「**实测可用 696px，余 0px**」
## 溢出的 Label **不换行也不自截**，它把 `%Box`/`%Scroll` **一起顶宽**（AK1 实测过这条几何）——
## 于是分子与分母**手拉手一起变大**，读数恒为「刚好装满」。**那正是 Q2 那条「比对断言两侧都是
## 复制品，于是它们一起落后而等式照样成立」换了个方向**：这里不是一起落后，是一起长大。
## 它靠 `_usable_width` 的绝对锚 ①（`%Scroll` 必须正好 628）才没有静默变绿 —— **红得对，但那个
## 「可用 696px」是假话**，下一个人读到它会以为预算变宽了。
## → 改法：**分子量满载那一屏，分母量空载那一屏**（两屏是同一份 `.tscn`、同一个 theme，
## 空载那一屏的 `%Box` 没有任何东西能顶宽它）。改完再跑 M5b，红字是 `696 < 620`。
func test_the_boss_line_with_the_record_is_measured() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_gt(boss_cids.size(), 0, "前提：boss 那一场真挂得到敌方名册")
	if boss_cids.is_empty():
		return
	var plain := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	var plain_w: float = (plain.get_node("%BossLabel") as Label).get_combined_minimum_size().x
	var screen := _mount(_with_record(
		_q4_standing_at(SkeletonGameState.BOSS_TILE), 9999, {String(boss_cids[0]): 9999}))
	var lbl := screen.get_node("%BossLabel") as Label
	var sz := lbl.get_combined_minimum_size()
	# 🔴 分母取 `plain`（**空载那一屏**）而不是 `screen` —— 理由整段写在函数上面那段 🔴 里：
	# 溢出的 Label 会把 `%Box` 与 `%Scroll` 一起顶宽，同屏取分母 ⇒ 分子分母手拉手长大 ⇒ 红字里那个
	# 「可用 NNNpx」是假话。空载那一屏没有任何东西能顶宽它，故它是这一屏真正的横向预算。
	var usable := _usable_width(plain, "破庙那一屏（空载 —— 它是分母，不是被量的那一屏）")
	gut.p("[AP1][layout] 「强敌」行：不带战绩 %.0fpx → 带四位数战绩 '%s' %.0fpx（**实测可用 %.0fpx，余 %.0fpx**）· 最高 %.0fpx"
		% [plain_w, lbl.text, sz.x, usable, usable - sz.x, sz.y])
	assert_gt(sz.x, plain_w,
		"前提：这一格**确实**把那一行加长了（不然下面那条余量断言测的是一段不存在的字）")
	assert_lt(sz.x, usable,
		("「强敌」那一行 '%s' 宽 %.0fpx，撑破了**实测**可用宽 %.0fpx（横向滚动是关掉的 → 会被裁掉，"
			+ "而被裁掉的恒是尾巴 = 恰好是这一格）。**注意人次 9999 是构造出来的上界、不是现状**")
			% [lbl.text, sz.x, usable])
	assert_lt(sz.y, 24.0, "那一行须仍是单行（换行会把「强敌身上」与「挑战」按钮一起往下顶）")


# ---------- R10-09: accepted macro map on the real product screen ----------


func _hex_world_state(current_id: String = "tile.qinghe.bamboo_road",
		visibility: String = "known") -> Dictionary:
	var state := SkeletonGameState.new_hex_game(1713)
	state["player_tile"] = current_id
	for tile_v in (state["world"]["tiles"] as Dictionary).values():
		(tile_v as Dictionary)["visibility"] = visibility
	(state["world"]["tiles"][current_id] as Dictionary)["visibility"] = "known"
	return state


func test_expanded_product_map_uses_all_19_cells_and_the_exact_source_graph() -> void:
	var state := _hex_world_state()
	var before := StateHash.of(state)
	var screen := _mount(state)
	var panel := screen.get_node("%WorldMapPanel") as Control
	var model := panel.get("_model") as Dictionary
	assert_eq((panel.get_node("%Canvas") as Control).get_child_count(), 19)
	assert_eq(model["topology_id"], "hex_axial_6_v1")
	assert_eq(model["region_id"], "region.qinghe.hex19_v1")
	assert_eq(_map_buttons(screen).size(), 6, "the central hex has six source-authorized offers")
	var expected_edges: Array = []
	var tiles: Dictionary = state["world"]["tiles"]
	for first_id_v in tiles:
		var first_id := String(first_id_v)
		var ac: Array = tiles[first_id]["coords"]
		for second_id_v in tiles:
			var second_id := String(second_id_v)
			if first_id >= second_id:
				continue
			var bc: Array = tiles[second_id]["coords"]
			var dq := int(bc[0]) - int(ac[0])
			var dr := int(bc[1]) - int(ac[1])
			if maxi(maxi(absi(dq), absi(dr)), absi(dq + dr)) == 1:
				expected_edges.append("%s|%s" % [first_id, second_id])
	expected_edges.sort()
	var actual_edges: Array = []
	for edge in model["edges"]:
		actual_edges.append("%s|%s" % [edge[0], edge[1]])
	assert_eq(actual_edges, expected_edges)
	assert_eq(actual_edges.size(), 42)
	assert_not_null(_map_button_to(screen, "tile.qinghe.ruined_temple"),
		"the diagonal axial neighbor cannot disappear behind Manhattan inference")
	panel.call("focus_qinghe_region")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(StateHash.of(state), before, "camera and map projection remain read-only")


func test_expanded_all_19_current_hex_entries_preserve_parent_identity_and_world_bytes() -> void:
	var base := _hex_world_state()
	for tile_id_v in (base["world"]["tiles"] as Dictionary):
		var tile_id := String(tile_id_v)
		var state := base.duplicate(true)
		state["player_tile"] = tile_id
		var before := StateHash.of(state)
		var screen := _mount(state)
		var current := _hex_button_to(screen, tile_id)
		assert_not_null(current, "%s must have a current local entry" % tile_id)
		if current == null:
			continue
		assert_false(current.disabled, tile_id)
		var local: Array[String] = []
		var travel: Array[String] = []
		screen.encounter_enter_requested.connect(func() -> void: local.append("encounter"))
		screen.navigate_requested.connect(func(target: String) -> void: local.append(target))
		screen.move_requested.connect(func(target: String) -> void: travel.append(target))
		current.pressed.emit()
		assert_eq(local, [SkeletonScreen.TOWN] if tile_id == QingheTownLayout.TILE_ID else ["encounter"], tile_id)
		assert_eq(travel, [], "local places belong to the parent hex without another world travel")
		assert_eq(StateHash.of(state), before)


func test_expanded_full_hex_polygons_fit_the_actual_short_world_map_viewport() -> void:
	var state := _hex_world_state()
	var before := StateHash.of(state)
	var screen := _mount(state)
	var panel := screen.get_node("%WorldMapPanel") as Control
	var viewport := screen.get_node("%MapViewport") as Control
	assert_eq(panel.size, viewport.size, "measure the product viewport rather than the standalone panel")
	assert_lt(panel.size.y, 300.0, "the real 640x360 HUD leaves a shorter map surface")
	# The macro overview owns whole-grid containment; regional focus deliberately
	# magnifies the same surface and may crop distant cells.
	panel.call("reset_camera")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("view_lod"), "world")
	var safe: Rect2 = panel.call("expanded_hex_safe_rect")
	assert_gte(safe.position.y, 36.0, "the top chrome has its own reading band")
	assert_lte(safe.end.y, panel.size.y - 40.0, "the camera controls have their own lower band")
	var centers: Dictionary = {}
	for tile_id_v in state["world"]["tiles"]:
		var tile_id := String(tile_id_v)
		var points: PackedVector2Array = panel.call("playable_hex_screen_points", tile_id)
		assert_eq(points.size(), 6, tile_id + " has the complete rendered hex hull")
		var center := Vector2.ZERO
		for point in points:
			assert_true(safe.grow(0.01).has_point(point), tile_id + " full polygon stays inside safe viewport bounds")
			center += point / 6.0
		centers[tile_id] = center
		var label := _hex_button_to(screen, tile_id)
		assert_lt((label.position + label.size * 0.5).distance_to(center), 1.0,
			"label and full hex use the same fitted projection")
	var origin: Vector2 = centers["tile.qinghe.bamboo_road"]
	assert_lt(origin.distance_to(safe.get_center()), 0.01)
	var independent_scale := minf(safe.size.x / (52.0 * 5.0), safe.size.y / (34.0 * 4.0)) * 0.90
	var eastern: Vector2 = centers["tile.qinghe.eastern_fields"]
	assert_lt((eastern - origin).distance_to(Vector2(52.0 * independent_scale, 0.0)), 0.01,
		"source q+1 moves horizontally by the viewport-fitted axial pitch")
	var terrain: Dictionary = panel.get("_organic_scene")
	assert_eq(terrain["cells"].size(), 19,
		"terrain is composed from the same nineteen source polygons, not a background painting")
	panel.call("focus_qinghe_region")
	panel.call("_advance_camera_transition", 1.0)
	assert_eq(panel.call("view_lod"), "region")
	var region_origin_points: PackedVector2Array = panel.call("playable_hex_screen_points", "tile.qinghe.bamboo_road")
	var region_eastern_points: PackedVector2Array = panel.call("playable_hex_screen_points", "tile.qinghe.eastern_fields")
	assert_eq(region_origin_points.size(), 6)
	assert_eq(region_eastern_points.size(), 6)
	var region_origin := Vector2.ZERO
	var region_eastern := Vector2.ZERO
	for point in region_origin_points:
		region_origin += point / 6.0
	for point in region_eastern_points:
		region_eastern += point / 6.0
	var regional_pitch := 52.0 * independent_scale * (1.60 / 0.90)
	assert_lt((region_eastern - region_origin).distance_to(Vector2(regional_pitch, 0.0)), 0.01,
		"regional focus magnifies the same source axial pitch rather than fitting every distant cell")
	assert_gt((region_eastern - region_origin).length(), (eastern - origin).length(),
		"regional entry produces actual terrain magnification on the short product viewport")
	assert_eq(StateHash.of(state), before)


func test_expanded_atlas_removes_remote_environment_text_actions_but_retains_management() -> void:
	var state := _hex_world_state()
	state["player_tile"] = "tile.qinghe.ruined_temple"
	var before := StateHash.of(state)
	var screen := _mount(state)
	for name: String in ["LootLabel", "LootFound", "Scavenge", "EncounterEntry", "HereEchoLabel",
			"BossLabel", "BossExposureLabel", "BossPreparationLabel", "BossFight", "CrimeBox"]:
		assert_false((screen.get_node("%" + name) as Control).visible, name + " is not a remote atlas action")
	var action_page := (screen.get("_tab_pages") as Array)[3] as Control
	assert_false((action_page.get_node("CrimeTitle") as Control).visible)
	assert_true((screen.get_node("%BuildTab") as Control).visible)
	assert_true((screen.get_node("%InventoryTab") as Control).visible)
	watch_signals(screen)
	screen.call("_on_scavenge_pressed")
	screen.call("_on_crime_pressed", "crime.test")
	screen.call("_on_boss_fight_pressed")
	screen.call("_on_boss_fight_pressed")
	assert_signal_not_emitted(screen, "scavenge_requested")
	assert_signal_not_emitted(screen, "crime_requested")
	assert_signal_not_emitted(screen, "boss_requested")
	assert_eq(StateHash.of(state), before)
	assert_eq(screen.get("_active_tab"), 0, "an active hex atlas opens on its map")


func test_expanded_product_map_requires_explicit_source_graph_in_context() -> void:
	var state := _hex_world_state()
	var context := SkeletonMain.world_context(state, {}, {})
	assert_true(context.has("map_graph"), "composition root supplies the source graph")
	context.erase("map_graph")
	var viewport := SubViewport.new()
	viewport.size = Vector2i(VIEW_W, VIEW_H)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(context)
	viewport.add_child(screen)
	_force_layout(screen)
	assert_eq((screen.get_node("%WorldMapPanel/%Canvas") as Control).get_child_count(), 0,
		"a missing graph cannot fall back to the old coordinate-derived route map")
	assert_eq(_map_buttons(screen).size(), 0)
	assert_eq((screen.get_node("%RouteDetail") as Label).text, String(SkeletonBattleLog.UI["world_broken"]))


func test_expanded_product_map_fog_and_forged_remote_press_cannot_reveal_or_travel() -> void:
	var state := _hex_world_state("tile.qinghe.bamboo_road", "unknown")
	var before := StateHash.of(state)
	var screen := _mount(state)
	var remote_id := "tile.qinghe.east_hills"
	var remote := _hex_button_to(screen, remote_id)
	assert_not_null(remote)
	if remote == null:
		return
	assert_eq(remote.text, "?")
	assert_true(remote.disabled)
	assert_eq(remote.focus_mode, Control.FOCUS_NONE)
	assert_eq(remote.tooltip_text, "")
	assert_eq(remote.accessibility_name, "")
	var travel: Array[String] = []
	var local: Array[String] = []
	screen.move_requested.connect(func(target: String) -> void: travel.append(target))
	screen.encounter_enter_requested.connect(func() -> void: local.append("encounter"))
	var panel := screen.get_node("%WorldMapPanel") as Control
	var legitimate := _map_buttons(screen)[0]
	legitimate.pressed.emit()
	var selected_id := String(legitimate.get_meta("tile_id", ""))
	assert_eq(String(screen.get("_pending_route_id")), selected_id,
		"a legitimate source offer can arm its local route selection")
	var selected_detail := (screen.get_node("%RouteDetail") as Label).text
	panel.emit_signal("move_requested", remote_id)
	panel.emit_signal("current_hex_enter_requested", remote_id)
	assert_eq(travel, [])
	assert_eq(local, [])
	assert_eq(String(screen.get("_pending_route_id")), selected_id,
		"forged remote selection cannot replace the valid pending offer")
	assert_eq((screen.get_node("%RouteDetail") as Label).text, selected_detail)
	assert_eq(StateHash.of(state), before)


func test_expanded_field_entry_stays_disabled_when_downed() -> void:
	var state := _hp_at(_hex_world_state("tile.qinghe.eastern_fields"), 0)
	var before := StateHash.of(state)
	var screen := _mount(state)
	var current := _hex_button_to(screen, "tile.qinghe.eastern_fields")
	assert_not_null(current)
	if current == null:
		return
	assert_true(current.disabled)
	assert_eq(current.focus_mode, Control.FOCUS_NONE)
	assert_string_contains(current.accessibility_name, "当前无法进入")
	var local: Array[String] = []
	screen.encounter_enter_requested.connect(func() -> void: local.append("encounter"))
	current.pressed.emit()
	(screen.get_node("%WorldMapPanel") as Control).emit_signal("current_hex_enter_requested",
		"tile.qinghe.eastern_fields")
	assert_eq(local, [])
	assert_eq(StateHash.of(state), before)


func test_qinghe_seven_current_hexes_enter_their_real_local_scene_intent() -> void:
	var ids: Array[String] = [
		"tile.qinghe.town",
		"tile.qinghe.bamboo_road",
		"tile.qinghe.abandoned_escort",
		"tile.qinghe.mass_grave",
		"tile.qinghe.ruined_temple",
		"tile.qinghe.blackwind_foothill",
		"tile.qinghe.stone_buddha_cliff",
	]
	for tile_id in ids:
		var state := _w1_standing_at(tile_id)
		var before := StateHash.of(state)
		var screen := _mount(state)
		var panel := screen.get_node("%WorldMapPanel") as Control
		var current := _hex_button_to(screen, tile_id)
		assert_not_null(current, "%s must have a focusable current hex" % tile_id)
		if current == null:
			continue
		assert_false(current.disabled, "%s local entry must be an actual control" % tile_id)
		var travel: Array[String] = []
		var local: Array[String] = []
		screen.move_requested.connect(func(target: String) -> void: travel.append(target))
		screen.encounter_enter_requested.connect(func() -> void: local.append("encounter"))
		screen.navigate_requested.connect(func(target: String) -> void: local.append(target))
		current.pressed.emit()
		assert_eq(travel, [], "entering %s cannot travel or spend days" % tile_id)
		assert_eq(local, [SkeletonScreen.TOWN] if tile_id == QingheTownLayout.TILE_ID \
			else ["encounter"], "%s must route to its existing local scene" % tile_id)
		assert_eq(StateHash.of(state), before, "entering %s must be read-only" % tile_id)
		local.clear()
		panel.emit_signal("current_hex_enter_requested", "tile.qinghe.false_site")
		assert_eq(local, [], "a forged hex id cannot route a local scene")


func test_downed_field_current_hex_blocks_entry_while_town_recovery_remains_available() -> void:
	var bamboo_id := "tile.qinghe.bamboo_road"
	var downed := _hp_at(_w1_standing_at(bamboo_id), 0)
	var before := StateHash.of(downed)
	var screen := _mount(downed)
	var panel := screen.get_node("%WorldMapPanel") as Control
	var current := _hex_button_to(screen, bamboo_id)
	assert_not_null(current)
	if current == null:
		return
	assert_true((screen.get_node("%EncounterEntry") as Button).disabled,
		"the existing encounter action confirms the same downed eligibility")
	assert_true(current.disabled, "the current field hex cannot advertise an enterable scene")
	assert_eq(current.focus_mode, Control.FOCUS_NONE)
	assert_string_contains(current.tooltip_text, "当前无法进入")
	assert_string_contains(current.accessibility_name, "当前无法进入")
	assert_false(bool(panel.call("focus_current_hex")))
	var local: Array[String] = []
	var travel: Array[String] = []
	screen.encounter_enter_requested.connect(func() -> void: local.append("encounter"))
	screen.navigate_requested.connect(func(target: String) -> void: local.append(target))
	screen.move_requested.connect(func(target: String) -> void: travel.append(target))
	current.pressed.emit()
	panel.emit_signal("current_hex_enter_requested", bamboo_id)
	assert_eq(local, [], "both disabled UI and forged signal must refuse a downed field entry")
	assert_eq(travel, [])
	assert_eq(StateHash.of(downed), before)
	var town_state := _hp_at(SkeletonGameState.new_game(), 0)
	var town := _mount(town_state)
	var town_hex := _hex_button_to(town, QingheTownLayout.TILE_ID)
	assert_not_null(town_hex)
	if town_hex == null:
		return
	assert_false(town_hex.disabled, "the existing Town scene remains a local recovery destination")
	assert_eq(_map_buttons(town).size(), 1, "Town still projects its one neighboring route")
	assert_true(_map_buttons(town)[0].disabled, "being downed still blocks travel")
	var town_local: Array[String] = []
	town.navigate_requested.connect(func(target: String) -> void: town_local.append(target))
	town_hex.pressed.emit()
	assert_eq(town_local, [SkeletonScreen.TOWN])


func test_product_map_input_uses_all_runtime_tiles_and_authoritative_neighbor_order() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var canvas := screen.get_node("%WorldMapPanel/%Canvas") as Control
	assert_eq(canvas.get_child_count(), 7, "runtime seven-tile grid must produce seven silhouettes")
	assert_eq(_map_buttons(screen).size(), 1)
	assert_eq(String(_map_buttons(screen)[0].get_meta("tile_id", "")), "tile.qinghe.bamboo_road")
	var bamboo := _mount(_state_standing_in_the_bamboo())
	var ids: Array = []
	for button in _map_buttons(bamboo):
		ids.append(String(button.get_meta("tile_id", "")))
	assert_eq(ids, [
		"tile.qinghe.ruined_temple",
		"tile.qinghe.abandoned_escort",
		"tile.qinghe.town",
	], "bamboo product focus/action order must remain authoritative E,S,W")


func test_product_map_replaces_vertical_neighbor_buttons_without_a_second_action_surface() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var box := screen.get_node("%NeighborsBox") as VBoxContainer
	assert_eq(box.get_child_count(), 1)
	assert_eq(String(box.get_child(0).name), "WorldMapPanel")
	var direct_buttons := 0
	for child in box.get_children():
		if child is Button:
			direct_buttons += 1
	assert_eq(direct_buttons, 0, "the retired vertical route actions must not coexist with the map")
	assert_eq(_map_buttons(screen).size(), 3, "the sole action surface has one control per runtime neighbor")
	var detail := screen.get_node("%RouteDetail") as Label
	assert_true((screen.get_node("%LogDialog") as Control).is_ancestor_of(detail),
		"route text belongs in the compact lower-left dialog, outside map layout")


func test_product_map_requires_selection_then_one_explicit_travel_confirmation() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var received: Array = []
	screen.move_requested.connect(func(tile_id: String) -> void: received.append(tile_id))
	var route := _map_button_to(screen, "tile.qinghe.bamboo_road")
	var intent := screen.get_node("%IntentLabel") as Label
	route.pressed.emit()
	assert_eq(received, [], "a map press selects a route but cannot spend time or satiety")
	assert_true(route.has_focus(), "mouse route activation must own keyboard focus before it arms travel")
	assert_string_contains(route.text, "再按一次")
	assert_string_contains(intent.text, "确认前往")
	assert_string_contains(intent.text, "再按一次执行")
	route.pressed.emit()
	assert_eq(received, ["tile.qinghe.bamboo_road"],
		"the separate confirmation forwards exactly one unchanged intent")


func test_product_map_preserves_every_existing_route_fact_in_detail_and_accessibility() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var detail := screen.get_node("%RouteDetail") as Label
	for button in _map_buttons(screen):
		button.grab_focus()
		assert_true(detail.text.begins_with("地图预览："))
		assert_true(detail.text.ends_with(
			button.accessibility_name + "\n" + button.accessibility_description),
			"route identity and travel consequence must share one visible detail projection")
		assert_eq(button.tooltip_text, button.accessibility_name)
		assert_string_contains(button.accessibility_description, "温饱")
		assert_true(detail.text.contains(String(SkeletonBattleLog.UI["travel_days"]).split("%")[0]))
	var last_button: Button = _map_buttons(screen)[-1]
	assert_true(detail.text.ends_with(
		last_button.accessibility_name + "\n" + last_button.accessibility_description))


func test_product_map_selection_is_not_travel_and_confirmation_tracks_the_selected_route() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var received: Array = []
	screen.move_requested.connect(func(tile_id: String) -> void: received.append(tile_id))
	var escort := _map_button_to(screen, "tile.qinghe.abandoned_escort")
	escort.pressed.emit()
	assert_eq(received, [])
	assert_string_contains(escort.text, "再按一次")
	assert_string_contains((screen.get_node("%RouteDetail") as Label).text, "再按一次前往")
	escort.pressed.emit()
	assert_eq(received, ["tile.qinghe.abandoned_escort"])


func test_terminal_route_clears_a_previously_armed_visual_choice() -> void:
	var state := _state_standing_in_the_bamboo()
	state[SkeletonGameState.SATIETY_KEY] = 40
	var screen := _mount(state)
	var escort := _map_button_to(screen, "tile.qinghe.abandoned_escort")
	var temple := _map_button_to(screen, "tile.qinghe.ruined_temple")
	temple.pressed.emit()
	assert_string_contains(temple.text, "再按一次")
	escort.pressed.emit()
	assert_false(temple.text.contains("再按一次"),
		"a blocked selection must clear the old visual arm state together with internal pending state")
	assert_false(escort.text.contains("再按一次"))
	assert_string_contains((screen.get_node("%IntentLabel") as Label).text, "不能执行")


func test_route_that_would_arrive_terminal_stays_visible_but_cannot_commit() -> void:
	var state := _state_standing_in_the_bamboo()
	state[SkeletonGameState.SATIETY_KEY] = 20
	var screen := _mount(state)
	var temple := _map_button_to(screen, "tile.qinghe.ruined_temple")
	var received: Array = []
	screen.move_requested.connect(func(tile_id: String) -> void: received.append(tile_id))
	temple.pressed.emit()
	temple.pressed.emit()
	assert_eq(received, [], "presentation guard cannot commit an arrival-terminal route")
	assert_string_contains((screen.get_node("%RouteDetail") as Label).text,
		String(SkeletonBattleLog.UI["travel_blocked"]))
	assert_false(temple.disabled, "the route remains visible/readable; executor is still authoritative")


func test_terminal_world_exposes_no_route_that_can_be_armed() -> void:
	var terminal := _state_standing_in_the_bamboo()
	terminal[SkeletonGameState.SATIETY_KEY] = 0
	var screen := _mount(terminal)
	for button in _map_buttons(screen):
		assert_true(button.disabled)
		assert_false(button.text.contains("再按一次"))


func test_product_map_shows_the_corrected_day5_temple_arrival_reserve() -> void:
	var state := SkeletonGameState.new_game(1786528854170)
	state[SkeletonGameState.SATIETY_KEY] = 40
	state["current_day"] = 5
	state["player_tile"] = "tile.qinghe.bamboo_road"
	var screen := _mount(state)
	var temple := _map_button_to(screen, "tile.qinghe.ruined_temple")
	assert_not_null(temple)
	temple.grab_focus()
	var consequence: String = temple.accessibility_description
	assert_eq(consequence, "温饱 40→20")
	assert_true((screen.get_node("%RouteDetail") as Label).text.ends_with(
		temple.accessibility_name + "\n" + consequence))
	assert_false(consequence.contains("路上"),
		"后果行不能重复路线第一行已经从 TravelQuote 读取的天数")
	assert_false(temple.disabled,
		"一日抵达保留行动余量，路线仍走既有 intent 与 executor")


func test_product_map_redacts_unknown_non_neighbors_across_all_control_properties() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var section := screen.get_node("%NeighborsBox")
	var hidden_names := ["黑风寨山脚", "废弃镖局", "乱葬岗", "破庙", "石佛崖"]
	for control in _descendant_controls(section):
		var visible_text := (control as Button).text if control is Button else \
			((control as Label).text if control is Label else "")
		var haystack := visible_text + "|" + control.tooltip_text \
			+ "|" + control.accessibility_name + "|" + control.accessibility_description
		for hidden in hidden_names:
			assert_false(haystack.contains(String(hidden)),
				"unknown place '%s' leaked through %s" % [hidden, control.get_path()])


func test_unknown_reachable_route_stays_redacted_but_can_emit_its_internal_id() -> void:
	var state := SkeletonGameState.new_game()
	(((state["world"] as Dictionary)["tiles"] as Dictionary)["tile.qinghe.bamboo_road"] as Dictionary)["visibility"] = "unknown"
	var screen := _mount(state)
	var button := _map_button_to(screen, "tile.qinghe.bamboo_road")
	assert_eq(button.accessibility_name, "?",
		"unknown destination copy stays as terse as the visible hex label")
	assert_eq(button.tooltip_text, "")
	assert_false((screen.get_node("%RouteDetail") as Label).text.contains("竹林道"))
	var received: Array = []
	screen.move_requested.connect(func(tile_id: String) -> void: received.append(tile_id))
	button.pressed.emit()
	assert_eq(received, [], "even a redacted route requires a separate player confirmation")
	button.pressed.emit()
	assert_eq(received, ["tile.qinghe.bamboo_road"])


func test_runtime_coordinate_swap_moves_product_nodes_and_rewires_edges_without_id_hardcoding() -> void:
	var state := _w1_standing_at("tile.qinghe.bamboo_road")
	for tile_v in ((state["world"] as Dictionary)["tiles"] as Dictionary).values():
		(tile_v as Dictionary)["visibility"] = "known"
	var baseline := _mount(state)
	var temple_before := _map_button_to(baseline, "tile.qinghe.ruined_temple").position
	var escort_before := _map_button_to(baseline, "tile.qinghe.abandoned_escort").position
	var edges_before := _map_edge_keys(baseline)
	var swapped := state.duplicate(true)
	var tiles := (swapped["world"] as Dictionary)["tiles"] as Dictionary
	var temple_coords: Array = (tiles["tile.qinghe.ruined_temple"] as Dictionary)["coords"]
	var escort_coords: Array = (tiles["tile.qinghe.abandoned_escort"] as Dictionary)["coords"]
	(tiles["tile.qinghe.ruined_temple"] as Dictionary)["coords"] = escort_coords.duplicate()
	(tiles["tile.qinghe.abandoned_escort"] as Dictionary)["coords"] = temple_coords.duplicate()
	var product := _mount(swapped)
	assert_eq(_map_button_to(product, "tile.qinghe.ruined_temple").position, escort_before)
	assert_eq(_map_button_to(product, "tile.qinghe.abandoned_escort").position, temple_before)
	assert_true(_map_button_to(product, "tile.qinghe.ruined_temple").accessibility_name.begins_with("破庙"))
	assert_true(_map_button_to(product, "tile.qinghe.abandoned_escort").accessibility_name.begins_with("废弃镖局"))
	assert_ne(_map_edge_keys(product), edges_before,
		"runtime coordinate truth must rewire visible edges instead of preserving an ID table")


func test_invalid_map_entry_clears_actions_and_never_falls_back_to_vertical_buttons() -> void:
	var state := SkeletonGameState.new_game()
	var tiles := (state["world"] as Dictionary)["tiles"] as Dictionary
	var extra := (tiles["tile.qinghe.town"] as Dictionary).duplicate(true)
	extra["id"] = "tile.qinghe.extra_probe"
	extra["display_name"] = "Extra Probe"
	extra["coords"] = [19, 19]
	tiles["tile.qinghe.extra_probe"] = extra
	var screen := _mount(state)
	assert_push_error("exactly 7 rows")
	var box := screen.get_node("%NeighborsBox") as VBoxContainer
	assert_eq(box.get_child_count(), 1, "invalid input must retain only the static map shape")
	for child in box.get_children():
		assert_false(child is Button, "a retired vertical movement action must never reappear")
	assert_eq((screen.get_node("%WorldMapPanel/%Canvas") as Control).get_child_count(), 0)
	assert_eq(_map_buttons(screen), [])
	assert_eq((screen.get_node("%RouteDetail") as Label).text,
		String(SkeletonBattleLog.UI["world_broken"]))


func test_world_map_tab_exit_and_reverse_entry_are_deterministic() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var routes := _map_buttons(screen)
	var last := routes[-1]
	var reset_view := screen.get_node("%WorldMapPanel/%ResetView") as Button
	assert_eq(last.get_node(last.focus_next), reset_view,
		"macro routes hand off to the first enabled camera control")
	assert_eq(reset_view.get_node(reset_view.focus_previous), last)
	var spent := _mount(_hp_at(_state_standing_in_the_bamboo(), 0))
	for button in _map_buttons(spent):
		assert_true(button.disabled)
		assert_eq(button.focus_mode, Control.FOCUS_NONE)


func test_world_map_and_one_route_detail_fit_above_the_fold_at_640x360() -> void:
	for state in [SkeletonGameState.new_game(), _state_standing_in_the_bamboo(),
			_q4_standing_at(SkeletonGameState.BOSS_TILE)]:
		var screen := _mount(state)
		screen.call("_set_active_tab", 0)
		_force_layout(screen)
		var panel := screen.get_node("%WorldMapPanel") as Control
		var map_view := screen.get_node("%MapViewport") as Control
		var detail := screen.get_node("%RouteDetail") as Label
		var context := screen.get_node("%LogDialog") as Control
		assert_almost_eq(panel.size.x, 628.0, 0.5)
		assert_true(map_view.get_global_rect().encloses(panel.get_global_rect()))
		assert_gt(panel.size.y, 200.0)
		assert_true(map_view.get_global_rect().end.y <= context.get_global_rect().position.y)
		assert_true(context.get_global_rect().encloses(detail.get_global_rect()))
		assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(context.get_global_rect()))
		assert_true(context.get_theme_stylebox("panel") is StyleBoxFlat,
			"text context uses one bounded ink plate without interior decorative dividers")
		assert_eq(detail.autowrap_mode, TextServer.AUTOWRAP_WORD_SMART)
		assert_true((screen.get_node("%Back") as Button).get_global_rect().end.y <= 358.5)


func test_boss_action_and_fixed_back_remain_reachable_after_map_integration() -> void:
	var screen := _mount(_q4_standing_at(SkeletonGameState.BOSS_TILE))
	var fight := screen.get_node("%BossFight") as Button
	var back := screen.get_node("%Back") as Button
	assert_true(fight.visible and not fight.disabled, "standing at the boss tile must keep Challenge actionable")
	assert_true(fight.text.begins_with("主线目标 · 挑战"),
		"抵达 boss 地点后，主动作必须自报它是当前目标，而不是和普通地点操作同权重")
	assert_false(fight.has_focus(),
		"破庙仍可搜时挑战不得抢走首焦点；玩家应先看见一次既有整备机会")
	assert_true(_scroll(screen).follow_focus, "the lower challenge action relies on the structural focus-follow gate")
	fight.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true(fight.has_focus())
	assert_string_contains((screen.get_node("%IntentLabel") as Label).text, fight.text,
		"玩家主动聚焦挑战后，固定底栏必须逐字复述 Return 当前会按谁")
	var scroll_rect := _scroll(screen).get_global_rect()
	var fight_rect := fight.get_global_rect()
	assert_true(fight_rect.position.y >= scroll_rect.position.y and fight_rect.end.y <= scroll_rect.end.y,
		"focusing Challenge must scroll it fully into the real viewport")
	var back_rect := back.get_global_rect()
	assert_true(back.visible and not back.disabled)
	assert_true(back_rect.position.y >= 0.0 and back_rect.end.y <= 360.0,
		"fixed Back remains visible while the scrolled boss action is focused")


# ---------- R10-10: first boss defeat projects a separate slice conclusion ----------


func _completion_text(screen: SkeletonWorldScreen) -> String:
	var label := screen.get_node_or_null("%CompletionLabel") as Label
	return label.text if label != null and label.visible else ""


func test_completion_label_projects_only_the_single_real_boss_defeat() -> void:
	# Independent raw-data contract: changing this encounter to an empty roster or
	# entourage must stop the stride instead of silently redefining completion.
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_eq(boss_cids, ["npc.qinghe.boss_jingang"],
		"completion is frozen to one identifiable enemy in the raw trigger/template")
	if boss_cids != ["npc.qinghe.boss_jingang"]:
		return
	var boss_id := String(boss_cids[0])
	var expected := String(SkeletonBattleLog.UI["slice_completed"]) % [
		String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[SkeletonGameState.BOSS_ENC])]

	var tile_only := SkeletonGameState.new_game()
	tile_only["player_tile"] = SkeletonGameState.BOSS_TILE
	var loss := _with_record(tile_only, 7, {})
	(loss["record"] as Dictionary)["losses"] = 7
	(loss["record"] as Dictionary)["loss_streak"] = 3
	var generic_wins := _with_record(SkeletonGameState.new_game(), 40, {})
	(generic_wins["record"] as Dictionary)["wins"] = 12
	var others: Dictionary = {}
	for cid in _every_roster_character(SkeletonGameState.new_game()):
		if String(cid) != boss_id:
			others[String(cid)] = 99
	assert_gt(others.size(), 0, "前提：至少有一个非 boss 敌人供假阳性对照")
	var other_defeats := _with_record(SkeletonGameState.new_game(), 40, others)
	(other_defeats["record"] as Dictionary)["wins"] = 12
	var boss_defeat := _with_record(SkeletonGameState.new_game(), 1, {boss_id: 1})
	var missing_boss_context := WORLD_SCENE.instantiate() as SkeletonWorldScreen
	missing_boss_context.enter({"state": SkeletonGameState.new_game()})
	add_child_autofree(missing_boss_context)

	assert_eq(_completion_text(_mount(SkeletonGameState.new_game())), "", "fresh game stays incomplete")
	assert_eq(_completion_text(missing_boss_context), "", "missing boss context fails closed")
	assert_eq(_completion_text(_mount(tile_only)), "", "standing at the boss tile is not completion")
	assert_eq(_completion_text(_mount(loss)), "", "a boss loss without its casualty stays incomplete")
	assert_eq(_completion_text(_mount(generic_wins)), "", "generic wins are not boss completion")
	assert_eq(_completion_text(_mount(other_defeats)), "",
		"large defeated counts for every non-boss character are not completion")
	assert_eq(_completion_text(_mount(boss_defeat)), expected,
		"only the recorded single real boss defeat projects the exact conclusion")


func test_completion_copy_is_first_win_idempotent_while_history_keeps_counting() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_eq(boss_cids, ["npc.qinghe.boss_jingang"])
	if boss_cids != ["npc.qinghe.boss_jingang"]:
		return
	var boss_id := String(boss_cids[0])
	var one_state := _with_record(
		_q4_standing_at(SkeletonGameState.BOSS_TILE), 1, {boss_id: 1})
	var nine_state := _with_record(
		_q4_standing_at(SkeletonGameState.BOSS_TILE), 9, {boss_id: 9})
	var one_hash := StateHash.of(one_state)
	var nine_hash := StateHash.of(nine_state)
	var one := _mount(one_state)
	var nine := _mount(nine_state)
	var expected := String(SkeletonBattleLog.UI["slice_completed"]) % [
		String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[SkeletonGameState.BOSS_ENC])]

	assert_eq(_completion_text(one), expected)
	assert_eq(_completion_text(nine), expected,
		"counts 1 and 9 must produce byte-identical completion copy")
	assert_eq(one.find_children("CompletionLabel", "Label", true, false).size(), 1,
		"the completed screen has one dedicated conclusion label")
	assert_eq(nine.find_children("CompletionLabel", "Label", true, false).size(), 1)
	assert_ne(_ap1_boss_text(one), _ap1_boss_text(nine),
		"AP1 history remains separate and continues counting repeat knockdowns")
	assert_eq(_ap1_record_tail(one), String(SkeletonBattleLog.UI["boss_cleared"]) % [1])
	assert_eq(_ap1_record_tail(nine), String(SkeletonBattleLog.UI["boss_cleared"]) % [9])
	assert_false((one.get_node("%BossFight") as Button).disabled,
		"completion must not disable the repeatable boss challenge")
	assert_false((nine.get_node("%BossFight") as Button).disabled)

	one.call("_refresh")
	nine.call("_refresh")
	assert_eq(StateHash.of(one_state), one_hash,
		"completion projection and redraw must not mutate canonical state")
	assert_eq(StateHash.of(nine_state), nine_hash)


func test_completion_label_is_above_the_fold_at_640_by_360() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_eq(boss_cids, ["npc.qinghe.boss_jingang"])
	if boss_cids.is_empty():
		return
	var completed := _mount(_with_record(SkeletonGameState.new_game(), 1, {String(boss_cids[0]): 1}))
	var label := completed.get_node("%CompletionLabel") as Label
	var context := completed.get_node("%LogDialog") as Control
	assert_true(label.is_visible_in_tree() and not label.text.is_empty())
	assert_true(context.is_ancestor_of(label), "completion remains in fixed map context")
	assert_false(_scroll(completed).is_ancestor_of(label))
	assert_true(context.get_global_rect().encloses(label.get_global_rect()))
	var fresh := _mount(SkeletonGameState.new_game())
	assert_false((fresh.get_node("%CompletionLabel") as Label).visible)
	assert_eq((fresh.get_node("%CompletionLabel") as Label).text, "")


func _action_surface(screen: SkeletonWorldScreen) -> Dictionary:
	var out: Dictionary = {}
	for node in screen.find_children("*", "Button", true, false):
		var button := node as Button
		if button == screen.get_node("%Back") or not button.is_visible_in_tree():
			continue
		# Dynamically created buttons receive process-global `@Button@N` names;
		# parent path + sibling index is the stable authored action slot.
		var key := "%s/#%d" % [String(screen.get_path_to(button.get_parent())), button.get_index()]
		out[key] = {
			"disabled": button.disabled,
			"text": button.text,
			"tile_id": String(button.get_meta("tile_id", "")),
		}
	return out


func _enabled_action_count(screen: SkeletonWorldScreen) -> int:
	var enabled: Dictionary = {}
	var build_box := screen.get_node("%BuildBox") as Control
	var preview_overlay := screen.get_node("%BuildPreviewOverlay") as Control
	var side_rail := screen.get_node("SideRail") as Control
	var map_panel := screen.get_node("%WorldMapPanel") as Control
	var rival_preflight := screen.get_node("%RivalFight") as Button
	for tab in 4:
		screen.call("_set_active_tab", tab)
		for node in screen.find_children("*", "Button", true, false):
			var button := node as Button
			if side_rail.is_ancestor_of(button):
				continue
			# R10-08's View controls are read-only explanations, not journey actions;
			# they deliberately remain readable in a dead-end.
			if build_box.is_ancestor_of(button) or preview_overlay.is_ancestor_of(button):
				continue
			# Planet camera chrome changes presentation only. Real map actions are
			# exactly the landmark buttons carrying a tile_id.
			if map_panel.is_ancestor_of(button) and not button.has_meta("tile_id"):
				continue
			# Entering the current submap only changes the mounted scene. It does
			# not travel, consume a recovery option or break a terminal world state.
			if map_panel.is_ancestor_of(button) \
					and String(button.get_meta("hex_role", "")) == "current":
				continue
			# DEMO-V1-RECOVERY-1's prepare control only navigates to an existing
			# equipment/build control and emits no journey intent.
			if button == screen.get_node("%RecoveryPrepare"):
				continue
			# The rival button opens only the read-only B01 mapping preflight; it does
			# not advance or recover a dead-ended world journey.
			if button == rival_preflight:
				continue
			if button != screen.get_node("%Back") and button.is_visible_in_tree() and not button.disabled:
				enabled[button.get_instance_id()] = true
	screen.call("_set_active_tab", 0)
	return enabled.size()


func _focus_signature(screen: SkeletonWorldScreen) -> String:
	var focus := screen.get_viewport().gui_get_focus_owner() as Control
	if focus == null:
		return ""
	return "%s|%s" % [String(screen.get_path_to(focus)), String(focus.get_meta("tile_id", ""))]


func _ui_cancel_event(pressed: bool = true, echo: bool = false) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = KEY_ESCAPE
	event.pressed = pressed
	event.echo = echo
	return event


func test_world_ui_cancel_matches_back_once_and_leaves_fresh_state_unchanged() -> void:
	var state := SkeletonGameState.new_game()
	var before_hash := StateHash.of(state)
	var before_cursors: Dictionary = (state[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary).duplicate(true)
	var screen := _mount(state)
	watch_signals(screen)

	# Release and key-repeat are not activations; one ordinary press must use the
	# same pure route as the existing fixed Back control.
	screen.call("_unhandled_key_input", _ui_cancel_event(false))
	screen.call("_unhandled_key_input", _ui_cancel_event(true, true))
	screen.call("_unhandled_key_input", _ui_cancel_event())

	assert_signal_emit_count(screen, "navigate_requested", 1)
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.MENU])
	assert_eq(StateHash.of(state), before_hash)
	assert_eq(state[SkeletonGameState.RNG_CURSORS_KEY], before_cursors)


func test_world_ui_cancel_is_pure_in_the_rally_1_of_72_wounded_state() -> void:
	var first_rally := SkeletonGameState.rally(_knocked_down(SkeletonGameState.new_game()))
	var state := SkeletonGameState.rally(_knocked_down(first_rally))
	assert_eq(SkeletonGameState.player_hp(state), SkeletonGameState.MIN_ACTION_HP)
	assert_eq(SkeletonGameState.player_hp_max(state), 72)
	var before_hash := StateHash.of(state)
	var screen := _mount(state)
	watch_signals(screen)

	screen.call("_unhandled_key_input", _ui_cancel_event())

	assert_signal_emit_count(screen, "navigate_requested", 1)
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.MENU])
	assert_eq(StateHash.of(state), before_hash)


func test_world_ui_cancel_handles_input_before_menu_navigation_can_detach_the_screen() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var viewport := screen.get_parent()
	var callback_state := {"detached": false}
	screen.navigate_requested.connect(func(_destination: String) -> void:
		viewport.remove_child(screen)
		callback_state["detached"] = true
	)

	# The real Main consumer may replace the current scene synchronously when it
	# receives the existing Back intent. Detaching here makes a later viewport
	# dereference fail exactly as the runtime did before this ordering repair.
	screen.call("_unhandled_key_input", _ui_cancel_event())

	assert_true(bool(callback_state["detached"]))
	add_child_autofree(screen)


func test_world_ui_cancel_closes_build_preview_before_navigating_and_restores_focus() -> void:
	var state := SkeletonGameState.new_game()
	var before_hash := StateHash.of(state)
	var screen := _mount(state)
	var opener := (screen.get_node("%BuildBox") as Control).get_child(0) as Button
	assert_not_null(opener)
	if opener == null:
		return
	opener.grab_focus()
	opener.pressed.emit()
	var overlay := screen.get_node("%BuildPreviewOverlay") as Control
	assert_true(overlay.visible)
	watch_signals(screen)

	screen.call("_unhandled_key_input", _ui_cancel_event())

	assert_false(overlay.visible)
	assert_true(opener.has_focus(), "modal cancel must restore focus to its exact opener")
	assert_signal_emit_count(screen, "navigate_requested", 0)
	assert_eq(StateHash.of(state), before_hash)

	screen.call("_unhandled_key_input", _ui_cancel_event())
	assert_signal_emit_count(screen, "navigate_requested", 1)
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.MENU])


func test_completed_world_keeps_the_same_executable_actions_and_named_initial_focus() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_eq(boss_cids, ["npc.qinghe.boss_jingang"])
	if boss_cids != ["npc.qinghe.boss_jingang"]:
		return
	var base := _with_record(_q4_standing_at(SkeletonGameState.BOSS_TILE), 1, {})
	var completed := _with_record(base, 1, {String(boss_cids[0]): 1})
	var base_hash := StateHash.of(base)
	var completed_hash := StateHash.of(completed)
	var before := _mount(base)
	var before_surface := _action_surface(before)
	var before_focus := _focus_signature(before)
	var after := _mount(completed)
	var after_surface := _action_surface(after)
	assert_eq(after_surface, before_surface,
		"completion may change only its fixed label, AP1 history, and Back copy; it must not lock an action")
	assert_eq(_focus_signature(after), before_focus,
		"completion must retain R10-07's named initial-focus priority")
	assert_false((after.get_node("%BossFight") as Button).disabled,
		"the authored boss remains repeatable after completion")
	assert_false((after.get_node("%Back") as Button).has_focus(),
		"continue playing, not the menu exit, remains the safe default")
	assert_eq(StateHash.of(base), base_hash)
	assert_eq(StateHash.of(completed), completed_hash)


func test_completed_world_back_is_a_safe_menu_exit_only() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_eq(boss_cids, ["npc.qinghe.boss_jingang"])
	if boss_cids != ["npc.qinghe.boss_jingang"]:
		return
	var state := _with_record(SkeletonGameState.new_game(), 1, {String(boss_cids[0]): 1})
	var before := StateHash.of(state)
	var screen := _mount(state)
	watch_signals(screen)
	var back := screen.get_node("%Back") as Button
	assert_eq(back.tooltip_text, String(SkeletonBattleLog.UI["back_completed"]))
	back.pressed.emit()
	assert_signal_emit_count(screen, "navigate_requested", 1)
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.MENU])
	assert_eq(StateHash.of(state), before, "Back is a pure navigation intent and must not mutate state")


func test_dead_end_back_copy_wins_over_completed_copy() -> void:
	var boss_cids := _raw_enemies_of(SkeletonGameState.BOSS_ENC)
	assert_eq(boss_cids, ["npc.qinghe.boss_jingang"])
	if boss_cids != ["npc.qinghe.boss_jingang"]:
		return
	var incomplete_dead := _floored(SkeletonGameState.new_game())
	var completed_dead := _with_record(incomplete_dead, 1, {String(boss_cids[0]): 1})
	var completed_recoverable := _with_record(
		SkeletonGameState.new_game(), 1, {String(boss_cids[0]): 1})
	var a := _mount(incomplete_dead)
	var a_back_focused := (a.get_node("%Back") as Button).has_focus()
	var b := _mount(completed_dead)
	var b_back_focused := (b.get_node("%Back") as Button).has_focus()
	var c := _mount(completed_recoverable)
	assert_eq((a.get_node("%Back") as Button).tooltip_text, String(SkeletonBattleLog.UI["back_dead_end"]))
	assert_eq((b.get_node("%Back") as Button).tooltip_text, String(SkeletonBattleLog.UI["back_dead_end"]),
		"completed && dead_end must not promise free roam")
	assert_eq((c.get_node("%Back") as Button).tooltip_text, String(SkeletonBattleLog.UI["back_completed"]))
	assert_true(a_back_focused, "true dead-end falls back to the fixed exit")
	assert_true(b_back_focused)


func test_world_and_menu_share_one_dead_end_projection() -> void:
	var item_defs := SkeletonGameState.load_item_defs()
	var can_act := SkeletonGameState.new_game()
	var can_rally_only := _knocked_down(SkeletonGameState.new_game())
	var medicine_only := _floored(SkeletonGameState.new_game())
	((medicine_only[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[
		"item.consumable.jinchuang_yao"] = 1
	var market_buy_only := _floored(SkeletonGameState.new_game())
	market_buy_only[SkeletonGameState.COIN_KEY] = 100
	var true_dead_end := _floored(SkeletonGameState.new_game())
	var satiety_terminal := _state_with_pills(0, 1)
	satiety_terminal["satiety"] = 0
	var arms: Array = [
		{"name": "can_act", "state": can_act, "dead": false, "recovery": "route"},
		{"name": "can_rally_only", "state": can_rally_only, "dead": false, "recovery": "rally"},
		{"name": "medicine_only", "state": medicine_only, "dead": false, "recovery": "medicine"},
		{"name": "market_buy_only", "state": market_buy_only, "dead": false, "recovery": "market"},
		{"name": "true_dead_end", "state": true_dead_end, "dead": true, "recovery": "none"},
		{"name": "satiety_terminal", "state": satiety_terminal, "dead": true, "recovery": "terminal"},
	]
	for arm_v in arms:
		var arm: Dictionary = arm_v
		var state: Dictionary = arm["state"]
		var expected: bool = bool(arm["dead"])
		var context := SkeletonMain.world_context(state, {}, item_defs)
		assert_eq(bool(context.get("dead_end", not expected)), expected,
			"Main projection drifted for %s" % [arm["name"]])
		var screen := _mount(state)
		assert_eq(_enabled_action_count(screen) == 0, expected,
			"the projected verdict must match the real world action surface for %s" % [arm["name"]])
		if expected:
			var preflight := screen.get_node("%RivalFight") as Button
			assert_true(preflight.visible, "read-only B01 inspection remains available in %s" % [arm["name"]])
			assert_false(preflight.disabled,
				"read-only inspection does not turn into a world action in %s" % [arm["name"]])
		if String(arm["recovery"]) == "rally":
			assert_true((screen.get_node("%Rally") as Button).visible)
			assert_false((screen.get_node("%Rally") as Button).disabled)
		elif String(arm["recovery"]) == "medicine":
			var medicine_buttons: Array[Button] = []
			for node in screen.get_node("%RecoveryActions").find_children("*", "Button", true, false):
				if String((node as Button).get_meta("recovery_kind", "")) == "medicine":
					medicine_buttons.append(node as Button)
			assert_eq(medicine_buttons.size(), 1)
			assert_false(medicine_buttons[0].disabled)
		elif String(arm["recovery"]) == "market":
			var market_buttons: Array[Button] = []
			for node in screen.get_node("%EquipBox").find_children("*", "Button", true, false):
				if (node as Button).has_meta("market_side") and not (node as Button).disabled:
					market_buttons.append(node as Button)
			assert_gt(market_buttons.size(), 0,
				"a market-only recovery arm must expose at least one executable trade")
			var market_recovery_copy: String = (screen.get_node("%DayLabel") as Label).text
			assert_true(market_recovery_copy.contains(
				String(SkeletonBattleLog.UI["hp_spent_market"])),
				"market-only recovery must name the live route instead of declaring a dead run")
			assert_false(market_recovery_copy.contains(
				String(SkeletonBattleLog.UI["hp_dead_end"])),
				"an executable market route must never render the true-dead-end copy")
		elif String(arm["recovery"]) == "terminal":
			var terminal_consume := _consume_button(screen)
			assert_not_null(terminal_consume)
			if terminal_consume != null:
				assert_true(terminal_consume.disabled)
			assert_false((screen.get_node("%Rally") as Button).visible)

		var menu := MENU_SCENE.instantiate() as SkeletonMenuScreen
		menu.enter({"has_save": true, "completed": false, "dead_end": context["dead_end"]})
		add_child_autofree(menu)
		assert_eq((menu.get_node("%FirstStepDeadEnd") as Label).visible, expected,
			"menu must consume the same Main verdict for %s" % [arm["name"]])


func test_committed_rt_sparring_receipt_is_one_screen_read_only_view() -> void:
	var state := SkeletonGameState.new_game()
	var before_hash := StateHash.of(state)
	var screen := _mount(state)
	var receipt := {
		"battle_id": "rt.battle.qinghe_sparring_000001",
		"attempt_seq": 1,
		"result": "player_win",
		"combat_tick": 1603,
		"player_hp_before": 120,
		"player_hp_after": 30,
		"player_qi_before": 50,
		"player_qi_after": 8,
		"rival_hp_after": 0,
		"rival_qi_after": 4,
	}
	var overlay := screen.get_node("%RtSparReceiptOverlay") as ColorRect
	assert_false(overlay.visible)
	assert_true(screen.show_rt_sparring_receipt(receipt))
	assert_true(overlay.visible)
	assert_eq((screen.get_node("%RtSparReceiptTitle") as Label).text, "切磋胜利")
	assert_eq((screen.get_node("%RtSparReceiptMeta") as Label).text, "第 1 次切磋 · 实时刻 1603")
	assert_eq((screen.get_node("%RtSparReceiptHp") as Label).text, "气血  120 → 30")
	assert_eq((screen.get_node("%RtSparReceiptQi") as Label).text, "内力  50 → 8")
	assert_eq((screen.get_node("%RtSparReceiptRival") as Label).text,
		"对手终局  气血 0 · 内力 4")
	assert_true((screen.get_node("%RtSparReceiptBattleId") as Label).text.contains(
		"rt.battle.qinghe_sparring_000001"))
	receipt["player_hp_after"] = 999
	assert_eq((screen.get_node("%RtSparReceiptHp") as Label).text, "气血  120 → 30",
		"the view must copy its flat projection")
	assert_eq(StateHash.of(state), before_hash,
		"rendering a committed receipt cannot mutate the world state")
	var close := screen.get_node("%RtSparReceiptClose") as Button
	assert_true(close.has_focus())
	close.pressed.emit()
	assert_false(overlay.visible)
	assert_false(screen.show_rt_sparring_receipt(receipt),
		"a dismissed receipt cannot re-open in the same World view")
	assert_eq(StateHash.of(state), before_hash)


func test_rt_sparring_receipt_rejects_incomplete_or_unrecognized_projection() -> void:
	var screen := _mount(SkeletonGameState.new_game())
	var receipt := {
		"battle_id": "rt.battle.qinghe_sparring_000002",
		"attempt_seq": 2,
		"result": "draw",
		"combat_tick": 0,
		"player_hp_before": 120,
		"player_hp_after": 120,
		"player_qi_before": 50,
		"player_qi_after": 50,
		"rival_hp_after": 200,
		"rival_qi_after": 20,
	}
	var incomplete := receipt.duplicate()
	incomplete.erase("rival_qi_after")
	assert_false(screen.show_rt_sparring_receipt(incomplete))
	assert_false((screen.get_node("%RtSparReceiptOverlay") as ColorRect).visible)
	var invalid_result := receipt.duplicate()
	invalid_result["result"] = "claimed_reward"
	assert_false(screen.show_rt_sparring_receipt(invalid_result))
	assert_true(screen.show_rt_sparring_receipt(receipt),
		"rejected data must not consume the one-shot display")
	assert_eq((screen.get_node("%RtSparReceiptTitle") as Label).text, "切磋平局")


func test_world_drawers_hide_map_context_and_keep_anchored_exit() -> void:
	var state := _state_owning_the_whole_catalog()
	var before := StateHash.of(state)
	var screen := _mount(state)
	for tab in [1, 2, 3]:
		screen.call("_set_active_tab", tab)
		_force_layout(screen)
		assert_false((screen.get_node("%LogDialog") as Control).is_visible_in_tree())
		assert_false((screen.get_node("%MapViewport") as Control).is_visible_in_tree())
		assert_true((screen.get_node("%DrawerBackdrop") as Control).is_visible_in_tree())
		assert_true(_scroll(screen).is_visible_in_tree() and _scroll(screen).follow_focus)
		assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(
			(screen.get_node("%Back") as Control).get_global_rect()))
	assert_eq(StateHash.of(state), before)


func test_world_tab_handoff_never_leaves_focus_in_a_hidden_page() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var route := _map_buttons(screen)[0]
	route.grab_focus()
	screen.call("_set_active_tab", 2)
	assert_true((screen.get_node("%InventoryTab") as Button).has_focus())
	var tab := screen.get_node("%InventoryTab") as Button
	assert_false(tab.focus_neighbor_bottom.is_empty())
	var first := tab.get_node(tab.focus_neighbor_bottom) as Control
	assert_true(first.is_visible_in_tree())
	assert_true(first == screen.get_node("%Scroll") or \
		(screen.get_node("%Scroll") as Control).is_ancestor_of(first))


func test_committed_receipt_suspends_map_focus_and_camera_until_dismissed() -> void:
	var state := SkeletonGameState.new_game()
	var before := StateHash.of(state)
	var screen := _mount(state)
	var panel := screen.get_node("%WorldMapPanel") as Control
	var route := _map_buttons(screen)[0]
	var receipt := {
		"battle_id": "rt.battle.qinghe_sparring_000001", "attempt_seq": 1,
		"result": "player_win", "combat_tick": 10,
		"player_hp_before": 120, "player_hp_after": 110,
		"player_qi_before": 50, "player_qi_after": 40,
		"rival_hp_after": 0, "rival_qi_after": 4,
	}
	assert_true(screen.show_rt_sparring_receipt(receipt))
	assert_eq(route.focus_mode, Control.FOCUS_NONE)
	assert_eq((screen.get_node("%MapTab") as Control).focus_mode, Control.FOCUS_NONE)
	assert_false(panel.is_processing_unhandled_input())
	var close := screen.get_node("%RtSparReceiptClose") as Button
	assert_true(close.has_focus())
	assert_eq(close.get_node(close.focus_next), close)
	close.pressed.emit()
	assert_eq(route.focus_mode, Control.FOCUS_ALL)
	assert_true(panel.is_processing_unhandled_input())
	assert_true((screen.get_node("%WorldMapPanel/%RegionEntry") as Button).has_focus())
	assert_eq(StateHash.of(state), before)


func test_macro_micro_camera_controls_preserve_canonical_world_and_route_projection() -> void:
	var state := _state_standing_in_the_bamboo()
	var before := StateHash.of(state)
	var screen := _mount(state)
	var panel := screen.get_node("%WorldMapPanel") as Control
	var projection: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	assert_eq(panel.call("view_lod"), "world")
	(panel.get_node("%RegionFocus") as Button).pressed.emit()
	panel.call("_advance_camera_transition", 0.60)
	assert_eq(panel.call("view_lod"), "region")
	panel.call("pan_camera", Vector2(-40, 20))
	(panel.get_node("%ResetView") as Button).pressed.emit()
	panel.call("_advance_camera_transition", 0.60)
	assert_eq(panel.call("view_lod"), "world")
	assert_eq(StateHash.of(state), before)
	assert_eq(panel.get("_model"), projection)


func test_region_zoom_completion_does_not_steal_focus_after_switching_world_tab() -> void:
	var state := _state_standing_in_the_bamboo()
	var before := StateHash.of(state)
	var screen := _mount(state)
	var panel := screen.get_node("%WorldMapPanel") as Control
	assert_true(bool(panel.call("focus_region_action")))
	(panel.get_node("%RegionEntry") as Button).pressed.emit()
	assert_true(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	screen.call("_set_active_tab", 2)
	var inventory_tab := screen.get_node("%InventoryTab") as Button
	assert_true(inventory_tab.has_focus(), "the player intentionally switched to inventory")
	panel.call("_advance_camera_transition", 0.60)
	assert_true(inventory_tab.has_focus(), "a completed map zoom cannot reclaim focus from another tab")
	assert_eq(int(screen.get("_active_tab")), 2)
	assert_eq(StateHash.of(state), before)


func test_native_tab_graph_can_reach_region_camera_after_route_focus_and_macro_return() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var panel := screen.get_node("%WorldMapPanel") as Control
	(panel.get_node("%RegionFocus") as Button).pressed.emit()
	panel.call("_advance_camera_transition", 0.60)
	var route := _map_buttons(screen)[0]
	route.grab_focus()
	(panel.get_node("%ResetView") as Button).pressed.emit()
	panel.call("_advance_camera_transition", 0.60)
	screen.call("_wire_tab_focus")
	var target := panel.get_node("%RegionFocus") as Control
	var reached := false
	var cursor: Control = route
	for index in 24:
		if cursor == target:
			reached = true
			break
		cursor = cursor.find_next_valid_focus()
		if cursor == null:
			break
	assert_true(reached, "native Tab can reach the region camera through the actual focus graph")
	assert_true((screen.get_node("%Back") as Button).is_visible_in_tree())


func test_short_map_context_yields_height_and_long_copy_stays_inside_its_panel() -> void:
	var screen := _mount(_state_standing_in_the_bamboo())
	var detail := screen.get_node("%RouteDetail") as Label
	var intent := screen.get_node("%IntentLabel") as Label
	var context := screen.get_node("%LogDialog") as Control
	var map_view := screen.get_node("%MapViewport") as Control
	var short_copy := "地图预览：竹林道\n温饱 100→80"
	var intent_copy := "当前操作：前往竹林道"
	detail.text = short_copy
	intent.text = intent_copy
	_force_layout(screen)
	assert_eq(detail.text, short_copy, "compact layout preserves complete route text")
	assert_eq(intent.text, intent_copy, "compact layout preserves complete intent text")
	assert_eq(detail.get_line_count(), 2, "short route keeps its two complete source lines")
	assert_eq(intent.get_line_count(), 1, "short intent remains one readable line")
	assert_lte(context.size.y, 50.0, "two route lines and one intent need no large empty block")
	assert_gte(map_view.size.y, 254.0, "short context returns at least24 logical pixels to the map")
	assert_true(context.get_global_rect().encloses(detail.get_global_rect()))
	assert_true(context.get_global_rect().encloses(intent.get_global_rect()))
	var long_copy := "地图预览：竹林道 · 路上 9999 天 · 当前已有战绩 · 可能遭遇拦路之人\n温饱 100→80"
	detail.text = long_copy
	_force_layout(screen)
	assert_eq(detail.text, long_copy, "long layout preserves complete route text")
	assert_eq(intent.text, intent_copy, "long layout preserves complete intent text")
	assert_lte(detail.get_line_count(), detail.max_lines_visible,
		"long route must fit without losing lines to the existing ellipsis limit")
	assert_true(context.get_global_rect().encloses(detail.get_global_rect()))
	assert_true(context.get_global_rect().encloses(intent.get_global_rect()))
	assert_lte(context.size.y, 76.0)
	assert_true(map_view.get_global_rect().end.y <= context.get_global_rect().position.y)
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(
		(screen.get_node("%Back") as Control).get_global_rect()))
