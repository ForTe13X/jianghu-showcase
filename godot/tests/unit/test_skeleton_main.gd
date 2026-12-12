extends GutTest
## W0-a 场景路由单测。覆盖：
##   1) 启动即挂菜单屏（main.tscn 是 run/main_scene，故这条 == "游戏能起来"）；
##   2) goto 换屏 / 未知 id fail-loud 且**不动当前屏**；
##   3) 按钮 → 信号 → 路由 的真实链路（不是直接调 goto，而是 press 按钮）；
##   4) **换屏不泄漏**（旧屏真被释放）；
##   5) SCREENS 映射 vs SCREEN_IDS 的 drift 门（新增屏漏登记 → 红）。
##
## **为什么不测 quit_game() 本身**：它调 get_tree().quit()，在测试里跑等于自杀掉整个 GUT run。
## 故拆成两半测：菜单侧「按退出 → 发 quit_requested」（真按按钮）+ Main 侧「quit_requested 已接到
## _on_quit_requested」（只验接线不触发）。剩下未被覆盖的只有 `get_tree().quit()` 这一行引擎调用。
##
## **不管的事**：渲染出来长什么样（headless 无帧缓冲）。字形覆盖归 test_font_coverage；观感归 W1。

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const MENU_SCENE := preload("res://labs/skeleton_lab/screens/menu_screen.tscn")
## **「我需要一个力竭（hp = 0）的 state」的唯一具名出处**（Z-3；病史与守不住什么见该文件头）。
## 本文件用它的地方一律写成 `SPENT.KILLS_A_FRESH_PLAYER`，而不是「碰巧打了必经之路那一场」。
const SPENT := preload("res://tests/unit/spent_state_fixture.gd")
## 测试专用存档目录 —— **绝不能用默认 user://saves**：那是玩家的真存档。不注入的话 ① 测试会覆写真档；
## ② 真档存在与否会改变菜单行为（继续按钮）→ 测试结果取决于这台机器玩没玩过 = 非确定性。
const TEST_SAVE_DIR := "user://test_skeleton_saves"
const CivilProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const LifeCatalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const RichInventory := preload("res://labs/loot_lab/inventory_v2.gd")
const RichLedger := preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const RichCatalog := preload("res://labs/loot_lab/rich_build_catalog.gd")
const RtSnapshotCodec := preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const RtContentLoader := preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RtBattleFactory := preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const RtBattleStep := preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const RtBattleSession := preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const BambooProtocol := preload("res://game/battle/bamboo_battle_protocol.gd")
const BambooField := preload("res://game/world/bamboo_field_source.gd")
const BambooVisit := preload("res://game/world/bamboo_field_visit.gd")
const RtRecoveryEligibility := preload(
	"res://game/battle/world_sparring_recovery_eligibility.gd")
const RT_SPARRING_TEST_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const RT_SPARRING_TEST_SCENARIO_ID := "rt.scenario.rt10_2v3"
const QINGHE_TOWN_HEX_ROUTES: PackedStringArray = [
	"tile.qinghe.bamboo_road", "tile.qinghe.north_bamboo", "tile.qinghe.upper_west_hills",
	"tile.qinghe.western_riverbank", "tile.qinghe.lower_river", "tile.qinghe.south_fields",
]


## **D-17a：`_boot()` 注入 `BASE_SEED`，使既有约 185 个用例逐位不变。**
##
## 运行时的 `new_game` 现在吃 `_fresh_run_seed()`（未注入 = 现取时钟），而本文件几乎每条用例都依赖
## 「新游戏 = 那条已知的世界线」（最典型的是「seed 1 走出清河镇会撞上竹林道埋伏」这个被反复用作
## arrange 的事实；**Z-3 起「那一场会不会杀死玩家」不再是 arrange 的一部分** —— 需要一个死人的用例
## 一律走具名夹具 `SPENT.KILLS_A_FRESH_PLAYER`）。
## 不注入 = 每次跑测试都换一条世界线 = **整份测试变成抛硬币**。
## 想验「换一局真的换了世界线」的用例走 `_boot_with_run_seed()`（显式注入两个不同的值），
## **不要写成「两次新游戏种子不同」** —— 那依赖真实时钟推进，而 Windows 计时器 15.6 ms 分辨率会让它
## 间歇性变红，而**一条会随机变红的门会训练所有人忽略它**。
func _boot() -> SkeletonMain:
	return _boot_with_run_seed(SkeletonGameState.BASE_SEED)


## Historical text-panel consumer fixture. Production/menu/Continue stays hex.
## The committed winner and Main CAS image match; no live hex graph is stripped
## and no write-authority gate is bypassed to regain remote environment actions.
func _boot_legacy_world() -> SkeletonMain:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	return _mount_committed_legacy_world(state)


func _resume_legacy_world() -> SkeletonMain:
	var state: Dictionary = SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations())
	return _mount_committed_legacy_world(state)


## Current boss/completion consumers retain V1 equipment with the adopted
## hex/eight-resident world. Complete public source plans before first save/mount
## so later cold Continue has no content adoption left to change completion facts.
func _boot_legacy_hex_world() -> SkeletonMain:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var expanded: Variant = SkeletonGameState.plan_qinghe_hex_expansion(state)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary: return null
	state = expanded["candidate_state"]
	var civil := SkeletonGameState.plan_upgrade_civil_life(state)
	assert_true(civil["ok"], civil.get("diagnostic", ""))
	if not civil["ok"]: return null
	state = civil["candidate_state"]
	var four_life := state.duplicate(true)
	var roster_plan := SkeletonGameState.plan_expand_civil_roster(state, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), str(roster_plan.get("diagnostic", "")))
	if not roster_plan.get("ok", false): return null
	assert_eq(state, four_life, "roster planning preserves the complete historical V1 input")
	assert_eq(roster_plan["pre_state_hash"], StateHash.of(four_life))
	state = roster_plan["candidate_state"]
	var unchanged := state.duplicate(true)
	unchanged[SkeletonGameState.QINGHE_TOWN_KEY] = four_life[SkeletonGameState.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(unchanged, four_life, "only the explicit Town population source changes")
	assert_eq(state[SkeletonGameState.QINGHE_TOWN_KEY]["schema_version"], SkeletonGameState.QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION)
	assert_eq((state[SkeletonGameState.QINGHE_TOWN_KEY]["life"]["residents"] as Array).size(), 8)
	assert_true(LtInventory.is_valid(state["inventory"]))
	assert_false(state.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	var main := _boot()
	main.set("_state", state.duplicate(true))
	main.set("_last_saved_state", state.duplicate(true))
	main.call("_goto_world")
	return main


## Synthetic source-backed ownership setup for the actual production V2 cases.
## Public owner plans/reducer create complete records; no acquisition is claimed.
func _arrange_rich_owned(main: SkeletonMain, item_id: String) -> Array:
	var state := main.game_state()
	var catalog := RichCatalog.load()
	var granted := RichLedger.plan_grant(state["inventory"], [
		{"definition_id": item_id, "quantity": 1, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.main.rich_ownership", "transaction_id": "synthetic.grant"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(granted["ok"], granted.get("diagnostic", ""))
	if not granted["ok"]: return []
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": "inventory", "expected": state["inventory"], "value": granted["inventory_after"]}])
	assert_true(candidate is Dictionary and SkeletonGameState.is_valid(candidate))
	if not candidate is Dictionary: return []
	main._state = candidate
	return granted["receipt"]["assigned_instance_ids"].duplicate()


func _mount_committed_legacy_world(state: Dictionary) -> SkeletonMain:
	assert_true(SkeletonGameState.is_valid(state))
	assert_eq((state["world"] as Dictionary).keys(), ["tiles"],
		"fixture must remain the recognized historical square profile")
	var tile_ids: Array = (state["world"]["tiles"] as Dictionary).keys()
	tile_ids.sort()
	var expected := Array(WorldQingheHexRegion.LEGACY_TILE_IDS)
	expected.sort()
	assert_eq(tile_ids, expected)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), state)
	var main := _boot()
	main.set("_state", state.duplicate(true))
	main.set("_last_saved_state", state.duplicate(true))
	main._goto_world()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	return main


## Source/transaction evidence through the real field's existing signal.
## Physical boss locality/input coverage belongs to the dedicated action tests;
## historical World button-confirmation tests stay separate.
func _request_live_hex_boss(main: SkeletonMain) -> void:
	assert_eq(String(main.game_state()["world"]["topology_id"]), WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(String(main.game_state()["player_tile"]), SkeletonGameState.BOSS_TILE)
	main._on_encounter_enter_requested()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_true(main.current_screen() is SkeletonEncounterTileScreen)
	main.current_screen().boss_requested.emit()


func _dispatch_town_interact(screen: SkeletonQingheTownScreen) -> void:
	var root := screen.get_tree().root
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.pressed = true
	root.push_input(press, true)
	var release := InputEventKey.new()
	release.keycode = KEY_E
	release.pressed = false
	root.push_input(release, true)


func _dispatch_ui_accept(root: Window) -> void:
	var press := InputEventAction.new()
	press.action = "ui_accept"
	press.pressed = true
	root.push_input(press, true)
	var release := InputEventAction.new()
	release.action = "ui_accept"
	release.pressed = false
	root.push_input(release, true)


func _walk_town(screen: SkeletonQingheTownScreen, action: StringName, steps: int) -> void:
	Input.action_press(action)
	for _i in range(steps):
		screen.call("_process", 0.1)
	Input.action_release(action)


func _stand_with_town_npc(screen: SkeletonQingheTownScreen, npc_id: String) -> Vector2:
	for npc in QingheTownLayout.NPCS:
		if String(npc["id"]) != npc_id:
			continue
		screen.call("_enter_building", QingheTownLayout.building(String(npc["site_id"])))
		var position := QingheTownLayout.npc_position(npc)
		screen.set("_player", position)
		screen.call("_update_actions")
		return position
	return Vector2(-1, -1)


## Current child2 recovery fixture: the real planner moves all residents and
## accounts for finite grain before the existing injury fixture is installed.
## Test-local physics pause isolates the service transaction, not host-clock UX.
func _arrange_civil_lin_wan_at_clinic(main: SkeletonMain) -> bool:
	main.set_physics_process(false)
	assert_true(CivilProjection.enabled(main.game_state()))
	if not CivilProjection.enabled(main.game_state()):
		return false
	var life: Dictionary = main.game_state()["qinghe_town"]["life"]
	assert_eq(int(life["minute_of_day"]), 480, "this witness begins with the real fresh home poses")
	if int(life["minute_of_day"]) != 480:
		return false
	var current: Dictionary = CivilProjection.npc(main.game_state(), "npc.qinghe.lin_wan")
	var home_cell: Vector2i = current["cell"]
	var from := {"site_id": current["site_id"], "floor_id": current["floor_id"],
		"cell": [home_cell.x, home_cell.y]}
	var work: Dictionary = LifeCatalog.anchor("work_lin_wan")
	var goal := {"site_id": work["site_id"], "floor_id": work["floor_id"], "cell": work["cell"]}
	var geometry := QingheTownLayout.life_geometry()
	var source: LifeCatalog.SourceContext = LifeCatalog.compile_geometry(geometry)
	assert_not_null(source)
	if source == null:
		return false
	var route: Array = source.route(from, goal)
	assert_false(route.is_empty(), "the authored home-to-clinic commute must be traversable")
	if route.is_empty():
		return false
	# No resident can reach the full source route before this lower bound.
	# Shared-door occupancy can delay it; inspect every following committed minute.
	var minutes: int = ceili(route.size() / 2.0)
	var cursors_before: Dictionary = main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}).duplicate(true)
	var day_before := int(main.game_state()["current_day"])
	for _attempt in 61:
		var working_rng := main.call("_working_world_rng") as RngService
		var plan: Dictionary = SkeletonGameState.plan_advance_civil_time(main.game_state(), minutes, geometry, working_rng)
		assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
		if not bool(plan.get("ok", false)):
			return false
		var committed := bool(main.call("_commit_civil_plan", plan))
		assert_true(committed, "the complete civil candidate must pass Main's owning CAS")
		if not committed:
			return false
		assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), main.game_state())
		if CivilProjection.at_legacy_anchor(main.game_state(), "npc.qinghe.lin_wan"):
			assert_eq(int(main.game_state()["current_day"]), day_before)
			assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}), cursors_before,
				"the same-day commute does not draw a random stream")
			return true
		minutes = 1
	assert_true(false, "Lin Wan did not legally reach her clinic within the bounded commute witness")
	return false


## This places only the player near the current committed NPC projection.
## Resident cell/route/needs are never overwritten by the locality fixture.
func _stand_with_current_town_npc(main: SkeletonMain, npc_id: String) -> Vector2:
	var screen := main.current_screen() as SkeletonQingheTownScreen
	var npc: Dictionary = CivilProjection.npc(main.game_state(), npc_id)
	assert_false(npc.is_empty())
	if screen == null or npc.is_empty():
		return Vector2(-1, -1)
	screen.call("_enter_building", QingheTownLayout.building(String(npc["site_id"])))
	if String(screen.get("_floor_id")) != String(npc["floor_id"]):
		screen.call("_change_floor", String(npc["floor_id"]))
	var position := QingheTownLayout.npc_position(npc)
	screen.set("_player", position)
	screen.call("_update_actions")
	return position


func _stand_with_town_rival(main: SkeletonMain) -> SkeletonQingheTownScreen:
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town, "rival locality fixture requires the live Town screen")
	if town == null:
		return null
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.rival_context_allowed())
	return town


## 注入指定 run seed 的 Main（D-17a）。两处注入都须在 add_child（触发 `_ready`）之前，同 `set_save_dir` 惯例。
func _boot_with_run_seed(run_seed: int) -> SkeletonMain:
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)   # 须在 add_child（触发 _ready → 读存档）之前
	main.set_run_seed(run_seed)
	add_child_autofree(main)
	return main


func before_each() -> void:
	_wipe_test_saves()


## 换屏用 queue_free（延迟到帧尾，见 SkeletonMain._drop_current 的 use-after-free 注释），而 GUT 数孤儿
## 的时机早于帧尾 → 每个换过屏的测试都会报 7~13 个"孤儿"。它们不是真泄漏（test_old_screen_is_freed_on_switch
## 证明了 await 一帧后确实被释放），但放任这份噪音 = 训练所有人忽略孤儿报告，将来真泄漏就被淹没。
## 故在此让延迟释放先兑现，把孤儿数压回 0 —— 之后再报孤儿就是真的。
func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var abs_dir := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	_remove_test_dir(abs_dir)


func _remove_test_dir(abs_dir: String) -> void:
	if not DirAccess.dir_exists_absolute(abs_dir):
		return
	var da := DirAccess.open(abs_dir)
	if da == null:
		return
	for f in da.get_files():
		da.remove(f)
	for subdir in da.get_directories():
		_remove_test_dir(abs_dir.path_join(subdir))
	DirAccess.remove_absolute(abs_dir)


## 当前屏上某个 `%unique` 节点的 `text`，**取不到就返回空串而不是崩**（D-15）。
## **为什么不直接 `get_node("%X").text`**：变异钉要求红字说得出「进世界时不该是残血」，而变异之后当前屏
## 是战斗屏、`%DayLabel`/`%HereLabel` 根本不存在 —— `get_node` 会抛 null 访问把用例打断在第一条断言上，
## 于是那句话永远印不出来。空串让屏侧断言**照常判红**并带着自己的话，而不是变成一行引擎错误。
func _screen_text(main: SkeletonMain, unique_name: String) -> String:
	var n: Node = main.current_screen().get_node_or_null(unique_name)
	return "" if n == null else String(n.get("text"))


## 当前屏上某个 `%unique` 容器的子节点数，**取不到返回 −1**（同 `_screen_text` 的理由；−1 不是任何
## 合法子节点数，故它既判得了红、又不会被「恰好 0 个」这种真实状态冒充）。
func _screen_child_count(main: SkeletonMain, unique_name: String) -> int:
	var n: Node = main.current_screen().get_node_or_null(unique_name)
	return -1 if n == null else n.get_child_count()


func _map_buttons(screen: Node) -> Array[Button]:
	var out: Array[Button] = []
	var panel := screen.get_node_or_null("%WorldMapPanel") as Control
	if panel == null:
		return out
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("hex_role", "")) == "route" \
				and not (child as Button).accessibility_name.is_empty():
			out.append(child as Button)
	return out


func _map_button(screen: Node, tile_id: String) -> Button:
	for button in _map_buttons(screen):
		if String(button.get_meta("tile_id", "")) == tile_id:
			return button
	return null


func _assert_fresh_town_hex_routes(screen: Node) -> void:
	var ids: Array = []
	for button in _map_buttons(screen):
		ids.append(String(button.get_meta("tile_id", "")))
	assert_eq(ids, Array(QINGHE_TOWN_HEX_ROUTES),
		"fresh Qinghe exposes its six exact source neighbors in deterministic axial order")


func _hex_button(screen: Node, tile_id: String) -> Button:
	var panel := screen.get_node_or_null("%WorldMapPanel") as Control
	if panel == null:
		return null
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
			return child as Button
	return null


func _press_neighbor(main: SkeletonMain, tile_id: String) -> void:
	var panel := main.current_screen().get_node("%WorldMapPanel") as Control
	var button := _map_button(main.current_screen(), tile_id)
	assert_not_null(button, "邻接里未找到 tile_id=%s 的地图按钮" % [tile_id])
	if button == null:
		return
	assert_true(bool(panel.call("focus_tile", tile_id)), "真实地图应能按精确 tile id 聚焦")
	assert_true(button.has_focus() and String(button.get_meta("tile_id", "")) == tile_id)
	var tile_before := String(main.game_state()["player_tile"])
	button.pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), tile_before,
		"第一次激活只选中路线，不得立即花天数出行")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD,
		"第一次激活仍留在世界屏，让玩家读取路线后果并再次确认")
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY,
		"第二次激活进入可折返的中途地貌，不得直接跳过旅程")
	assert_eq(String(main.game_state()["player_tile"]), tile_before,
		"进入中途地貌仍未提交世界移动")
	(main.current_screen().get_node("%Continue") as Button).pressed.emit()


# ---------- 1) 启动 ----------

func test_boots_to_menu_screen() -> void:
	var main := _boot()
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU, "启动屏须是菜单")
	assert_true(main.current_screen() is SkeletonMenuScreen, "启动屏实例类型不对")
	assert_eq(main.get_child_count(), 1, "Main 同时只挂一屏")


func test_future_save_is_visible_but_cannot_be_overwritten_or_loaded() -> void:
	var future := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	assert_true(SaveManager.save(TEST_SAVE_DIR, future, SaveManager.CURRENT_SAVE_VERSION + 2))
	var path := ProjectSettings.globalize_path(TEST_SAVE_DIR).path_join("save.json")
	var bytes_before := FileAccess.get_file_as_bytes(path)
	var main := _boot()
	var menu := main.current_screen()
	assert_true((menu.get_node("%UnsupportedSave") as Label).visible)
	assert_false((menu.get_node("%NewGame") as Button).visible)
	assert_false((menu.get_node("%World") as Button).visible)
	assert_false((menu.get_node("%Continue") as Button).visible)
	main.call("_on_new_game_requested")
	assert_push_error("拒绝新游戏覆盖")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(FileAccess.get_file_as_bytes(path), bytes_before, "future save bytes must remain exact")


# ---------- 2) goto ----------

func test_goto_switches_screen() -> void:
	var main := _boot()
	assert_true(main.goto(SkeletonScreen.BATTLE), "goto 应返回 true")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_true(main.current_screen() is SkeletonBattleScreen)
	assert_eq(main.get_child_count(), 1, "换屏后仍只挂一屏（旧屏须已摘下）")


func test_goto_unknown_id_fails_loud_and_keeps_current_screen() -> void:
	var main := _boot()
	assert_false(main.goto("nope"), "未知 id 应返回 false")
	assert_push_error("未知屏幕")
	# 关键：失败不能把 Main 变成"没有屏"的状态 —— 宁可停在原屏。
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU, "goto 失败后须停在原屏")
	assert_eq(main.get_child_count(), 1, "goto 失败后原屏须还在")


# ---------- 3) 按钮 → 信号 → 路由（真实链路） ----------

## 这条同时是 **use-after-free 回归门**：按钮回调里换屏 = 在旧屏自己的信号处理中把旧屏摘掉。
## 若 _drop_current 用 free() 而非 queue_free()，引擎会返回到已析构对象 → 原生 signal 11 崩溃
## （不是 SCRIPT ERROR，grep 不到）。这里能跑完不崩就是它的证据。
##
## **D-15：落点离开战斗屏；现行直达清河镇**（「新游戏」= 开一局新的世界，不是「开一局、先打一场」）。
## 真正的基线断言在 `test_new_game_starts_a_fresh_town_run_at_full_hp_without_fighting`，本条只钉路由。
func test_new_game_button_routes_to_town() -> void:
	var main := _boot()
	var menu := main.current_screen()
	(menu.get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "按「新游戏」应到清河镇行动屏")


## R10-07 端到端：世界动作后 Main 会替换整张屏；新屏先聚焦宏观图的清河入口，不能回到底栏 Back。
## 进入区域后再交给真实可行路线；组件层守 named priority，本条守 Main → 新 World 实例这条接缝。
func test_rebuilding_world_after_scavenge_never_resets_focus_to_back() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := main.current_screen()
	var before_entry := before.get_node("%WorldMapPanel/%RegionEntry") as Button
	assert_true(before_entry.has_focus() and before_entry.is_visible_in_tree() and not before_entry.disabled,
		"新局世界首焦点应是可见可用的清河区域入口")
	assert_false((before.get_node("%Back") as Button).has_focus())
	(before.get_node("%ActionTab") as Button).pressed.emit()
	var scavenge := before.get_node("%Scavenge") as Button
	scavenge.grab_focus()
	assert_true(scavenge.has_focus() and scavenge.is_visible_in_tree() and not scavenge.disabled,
		"搜刮须从真实事务页上的可用动作提交")
	scavenge.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "搜刮后仍在重建的世界屏")
	var after := main.current_screen()
	assert_ne(after, before, "前提：Main 确实替换了世界屏实例")
	var after_panel := after.get_node("%WorldMapPanel") as Control
	var after_entry := after_panel.get_node("%RegionEntry") as Button
	assert_eq(after_panel.call("view_lod"), "world", "重建的世界屏须从宏观图进入")
	assert_true(after_entry.has_focus() and after_entry.is_visible_in_tree() and not after_entry.disabled,
		"搜刮提交后本地行动进入冷却，重建应落到可用的清河区域入口")
	assert_false((after.get_node("%Back") as Button).has_focus(), "重建后不得把焦点重置到底栏 Back")
	await get_tree().process_frame
	await get_tree().process_frame  # 地图视口与固定 HUD 均完成布局。
	var map_rect := (after.get_node("%MapViewport") as Control).get_global_rect()
	var day := after.get_node("%HudDay") as Label
	assert_eq((after.get_node("%Scroll") as ScrollContainer).scroll_vertical, 0,
		"地图首焦点不应滚动隐藏的管理页")
	assert_true(day.is_visible_in_tree() and (after as Control).get_global_rect().encloses(day.get_global_rect()),
		"重建后固定日期 HUD 必须完整可见")
	assert_true(map_rect.encloses(after_entry.get_global_rect()), "宏观首焦点必须完整落在地图视口内")
	var hash_before_region := StateHash.of(main.game_state())
	var save_before_region := _save_bytes()
	after_entry.pressed.emit()
	after_panel.call("_advance_camera_transition", 0.60)
	var route := _map_buttons(after)[0]
	assert_eq(after_panel.call("view_lod"), "region")
	assert_true(route.has_focus() and route.is_visible_in_tree() and not route.disabled,
		"激活清河入口后，焦点须交给第一颗真实可行路线")
	assert_true(map_rect.encloses(route.get_global_rect()), "进入区域后的路线焦点必须完整可见")
	assert_eq(StateHash.of(main.game_state()), hash_before_region, "进入区域只改变镜头，不提交世界动作")
	assert_eq(_save_bytes(), save_before_region)


func test_back_button_returns_to_menu() -> void:
	var main := _boot()
	main.goto(SkeletonScreen.BATTLE)
	var battle := main.current_screen()
	(battle.get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU, "按「返回」应回菜单")


func test_menu_quit_button_emits_quit_requested() -> void:
	# 单独实例化菜单（不接 Main）→ 可以真按退出而不会真的退出进程。
	var menu: SkeletonMenuScreen = MENU_SCENE.instantiate() as SkeletonMenuScreen
	add_child_autofree(menu)
	watch_signals(menu)
	(menu.get_node("%Quit") as Button).pressed.emit()
	assert_signal_emitted(menu, "quit_requested", "按「退出」须发 quit_requested")


func test_main_wires_all_screen_signals() -> void:
	var main := _boot()
	var menu := main.current_screen()
	# quit 只验接线，不触发（触发 = get_tree().quit() = 杀掉本次 GUT run）。其余有各自的行为测试。
	assert_true(menu.quit_requested.is_connected(main._on_quit_requested), "Main 未接 quit_requested")
	assert_true(menu.navigate_requested.is_connected(main._on_navigate_requested), "Main 未接 navigate_requested")
	assert_true(menu.new_game_requested.is_connected(main._on_new_game_requested), "Main 未接 new_game_requested")
	assert_true(menu.continue_requested.is_connected(main._on_continue_requested), "Main 未接 continue_requested")
	assert_true(menu.world_requested.is_connected(main._on_resume_current_world_requested), "Main 未接 world_requested")
	assert_false(menu.world_requested.is_connected(main._on_world_requested),
		"Menu resume must not also run the explicit atlas callback")
	assert_true(menu.move_requested.is_connected(main._on_move_requested), "Main 未接 move_requested")
	assert_true(menu.caravan_activity_requested.is_connected(main._on_caravan_activity_requested),
		"Main 未接 caravan_activity_requested")
	assert_true(menu.scavenge_requested.is_connected(main._on_scavenge_requested), "Main 未接 scavenge_requested")
	assert_true(menu.market_requested.is_connected(main._on_market_requested), "Main 未接 market_requested")


# ---------- 4) 换屏不泄漏 ----------

func test_old_screen_is_freed_on_switch() -> void:
	var main := _boot()
	var old := main.current_screen()
	main.goto(SkeletonScreen.BATTLE)
	assert_false(old.is_inside_tree(), "旧屏须立即离树（remove_child 是同步的）")
	await get_tree().process_frame  # queue_free 在帧尾兑现
	assert_false(is_instance_valid(old), "旧屏未被释放 → 每换一次屏泄漏一屏")


func test_old_screen_signals_are_disconnected_before_drop() -> void:
	var main := _boot()
	var old := main.current_screen()
	main.goto(SkeletonScreen.BATTLE)
	# 摘屏时若不断开，旧屏（帧尾才死）仍能触发路由/游戏流 → 幽灵跳转、幽灵存档。
	assert_false(old.navigate_requested.is_connected(main._on_navigate_requested), "旧屏信号未断开")
	assert_false(old.quit_requested.is_connected(main._on_quit_requested), "旧屏信号未断开")
	assert_false(old.new_game_requested.is_connected(main._on_new_game_requested), "旧屏信号未断开")
	assert_false(old.continue_requested.is_connected(main._on_continue_requested), "旧屏信号未断开")
	assert_false(old.world_requested.is_connected(main._on_resume_current_world_requested), "retired Menu resume signal must disconnect")
	assert_false(old.world_requested.is_connected(main._on_world_requested), "旧屏信号未断开")
	assert_false(old.move_requested.is_connected(main._on_move_requested), "旧屏信号未断开")
	assert_false(old.caravan_activity_requested.is_connected(main._on_caravan_activity_requested),
		"旧屏 caravan_activity_requested 未断开")
	assert_false(old.scavenge_requested.is_connected(main._on_scavenge_requested), "旧屏信号未断开（只连不断 = 幽灵搜刮）")
	assert_false(old.market_requested.is_connected(main._on_market_requested), "旧屏 market_requested 未断开")


# ---------- 5) drift 门 ----------

func test_screens_map_covers_every_screen_id() -> void:
	var expected: Array = Array(SkeletonScreen.SCREEN_IDS)
	expected.sort()
	var actual: Array = SkeletonMain.SCREENS.keys()
	actual.sort()
	assert_eq(actual, expected, "SkeletonMain.SCREENS 与 SkeletonScreen.SCREEN_IDS 不同步（新增屏漏登记？）")


func test_every_screen_scene_roots_a_skeleton_screen() -> void:
	# 每个登记的屏都必须真能实例化成 SkeletonScreen —— 否则 goto 到它时才 fail，等于把错误推到运行时。
	for id in SkeletonScreen.SCREEN_IDS:
		var scene: PackedScene = SkeletonMain.SCREENS[id]
		var inst: Node = scene.instantiate()
		assert_true(inst is SkeletonScreen, "屏 '%s' 的根节点不是 SkeletonScreen" % [id])
		inst.free()


func test_main_scene_is_the_project_main_scene() -> void:
	# The realtime-first launcher owns app startup; the legacy Main remains an explicit route.
	assert_eq(ProjectSettings.get_setting("application/run/main_scene", ""),
		"res://labs/skeleton_lab/main.tscn",
		"project.godot must open the unified save-owning journey entry")


# ---------- 6) 存档流（W0-c）：新游戏 → 打一场 → 继续 → 跨实例持久 ----------

## **R10-07 集成布局门**：菜单改成 16px safe area 内的 608×328 no-scroll 两栏。
## 精确 rect 与两种 variant 归专属 `test_menu_screen`；本条保留 Main 测试里的低成本接缝门，确认场景实例化后
## 新 stable unique container 存在，且最小尺寸既非 0、也没有超出 640×360。
func test_menu_fits_the_640x360_screen_with_the_honest_labels() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var menu: SkeletonMenuScreen = MENU_SCENE.instantiate() as SkeletonMenuScreen
	menu.enter({"has_save": true})
	viewport.add_child(menu)
	await get_tree().process_frame
	await get_tree().process_frame
	var frame := menu.get_node("%ActionFrame") as Control
	var layout := menu.get_node("%MenuLayout") as Control
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(frame.get_global_rect()))
	assert_true(frame.get_global_rect().encloses(layout.get_global_rect()))
	assert_between(layout.size.x, 200.0, 256.0)
	assert_between(layout.size.y, 200.0, 328.0)


func test_menu_hides_continue_when_no_save() -> void:
	var main := _boot()
	var menu := main.current_screen()
	assert_false((menu.get_node("%Continue") as Button).visible, "无存档时「继续」不该出现（假按钮纪律）")
	assert_true((menu.get_node("%NewGame") as Button).visible)


## **D-15 的主门：「新游戏」的真实入口基线**。
##
## 病灶（外部对抗评审 ⑤ + 一次组合式回归）：`_on_new_game_requested` 一直是 `new_game() → _enter_battle()`
## —— W0-c 时世界屏还不存在，那是唯一合理的语义；WT7a 长出世界屏、D-10 让菜单那一场**真的扣血**之后，
## 它变成「按新游戏 → 打一场 duel_rival → 带着实测 27/120 的残血进世界」。于是 **D-12 那一整套以满血
## 120 起算的难度实测，描述的不是主入口的真实基线**；D-13 之后更疼：27 血出门一场埋伏就到 0，而那时
## 行囊是空的 = 直接进死局。
##
## **⚠ 为什么不能只断言 `hp == 120`**（本仓库花三棒清理的「断言被失败值满足」那一类，见
## `docs/journal/2026-07-26-assertions-satisfied-by-failure.md`）：满血 120 同时也是
## **`new_game()` 刚发下来、但根本没路由或没播种世界**那份 state 的 hp —— 一条只看 hp 的断言分不出
## 「正确进镇且世界可续」与「只造了一份 state」。故本条把三件事**一起**钉住，缺一件都能被失败态满足：
##   ① **先进清河镇，再显式进世界屏**，且世界屏画出来的是**被正确播种的世界**（出生 tile 是清河镇 + 它恰有 6 个
##      邻接 tile —— 网格没装配起来时这两条都不成立；邻接**叫什么**由既有的
##      `test_world_screen_shows_start_tile_and_six_hex_neighbors` 钉，本条不复述）；
##   ② **玩家在那块屏上看见的那一行**就是满血 —— 断言的是 `%DayLabel` 的**整串文本**
##      （`第 0 天 · 气血 120/120`），残血会变成 `气血 27/120`，力竭还会多一截「（力竭…）」后缀；
##   ③ **战绩/种子一格没动**（battles_fought 0 / next_seed BASE_SEED / record 全零）——
##      光有 ①② 而 battles_fought=1，说明那一场仍然打了，只是结果没落到血上。
## 另加一条：**盘上那份档也是同一个基线**（否则「按新游戏 → 退出 → 世界」又会拿到残血起点）。
##
## **变异钉**：把 `_on_new_game_requested` 的 `_goto_town()` 改回 `_enter_battle()` → 本条转红，
## 且红字直说「按『新游戏』进清河镇时不该是残血」。
func test_new_game_starts_a_fresh_town_run_at_full_hp_without_fighting() -> void:
	var main := _boot()
	var hp_max: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	assert_false(main.has_save(), "干净目录不该有档")
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "新游戏先进入清河镇行动屏")
	main._on_world_requested()

	# ② 先钉血 —— **顺序是刻意的**：变异（改回先打一场）时落点是战斗屏，若把屏侧断言排在前面，
	# 一条读不到的节点会把测试打断，红字就只说得出「屏不对」，说不出「进世界时不该是残血」。
	assert_eq(SkeletonGameState.player_hp(main.game_state()), hp_max,
		"按「新游戏」进清河镇时不该是残血：气血须是满的 %d" % [hp_max])

	# ① 落点是世界屏，且世界真的被播种了（分不出「进没进世界」的话，②的满血会被「没进世界」满足）。
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "清河镇仍可进入宏观世界屏")
	assert_true(_screen_text(main, "%HereLabel").contains("清河镇"),
		"世界屏应画出播种好的出生 tile（清河镇）—— 否则「到了世界屏」只是个空壳")
	_assert_fresh_town_hex_routes(main.current_screen())
	assert_eq((main.game_state()["world"]["tiles"] as Dictionary).size(), 19,
		"the production fresh run initializes the complete authored hex region")

	# ②b 玩家在那块屏上**看见的那一行**也是满血（整串比对：残血 27/120、力竭后缀都分得出来）。
	# **X3 起这一行末尾还挂着伤药存量**：新游戏行囊是空的 → 「无伤药」。整串比对照旧，
	# 于是它顺带钉住「第 0 天满血那一屏就已经在提醒玩家身上没药」（本棒的「提前告诉」那一半）。
	assert_eq(_screen_text(main, "%DayLabel"),
		String(SkeletonBattleLog.UI["day_vitals"]) % [0, hp_max, hp_max]
			+ String(SkeletonBattleLog.UI["satiety_vitals"]) % [SkeletonSurvivalTick.SATIETY_INITIAL]
			+ String(SkeletonBattleLog.UI["vitals_no_cure"]),
		"按「新游戏」进清河镇时不该是残血：起始状态须是「第 0 天 · 气血 %d/%d · 无伤药」" % [hp_max, hp_max])

	# ③ 战绩/种子一格没动 —— 「新游戏不该先打一场」的直接读数。
	assert_eq(int(main.game_state()["battles_fought"]), 0, "「新游戏」不该先打一场：battles_fought 须仍是 0")
	# **D-17a 重新指向**：本条原本是 `next_seed == BASE_SEED`，而 `_boot()` 现在注入的正是 `BASE_SEED`
	# → 它会退化成「对注入值的同义反复」，正是本 lab 反复栽的「断言被失败值满足」再往前一格
	# （journal 2026-07-26）。改成钉住**关系**：没打过仗 ⇒ 首战种子仍等于本局的种子。
	# 关系对「注入值是多少」不敏感，故另有一条注入 424242 的用例（`test_a_fresh_run_seeds_both_lines`）
	# 证明这个关系不是只在 BASE_SEED 上碰巧成立。
	assert_eq(int(main.game_state()["next_seed"]), SkeletonGameState.run_seed(main.game_state()),
		"没打过仗，战斗种子不该被消费 —— 它须仍等于**本局的**种子（D-17a：不再是编译期常量）")
	assert_eq(int(main.game_state()["run_seed"]), SkeletonGameState.BASE_SEED,
		"本条用例注入的是 BASE_SEED（`_boot()`），故这一局的种子就是它")
	assert_eq(SkeletonGameState.battle_record(main.game_state()), SkeletonGameState.new_record(),
		"没打过仗，胜负/连败/打倒过谁都该是新局的零值")
	assert_eq(int(main.game_state()["current_day"]), 0, "开局是第 0 天")

	# ④ 盘上那份档也是同一个基线（否则「新游戏 → 退出 → 世界」又会拿到残血起点）。
	assert_true(main.has_save(), "「新游戏」是一次已定的状态推进，须当场落盘（同移动/搜刮/犯案的进入即定）")
	var on_disk: Dictionary = main._peek_save()
	assert_eq(SkeletonGameState.player_hp(on_disk), hp_max, "存档里的起点也须是满血")
	assert_eq(int(on_disk["battles_fought"]), 0, "存档里也不该记着一场没发生的仗")


func test_back_to_menu_shows_continue_after_starting_a_new_game() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	main.current_screen().navigate_requested.emit(SkeletonScreen.MENU)
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var menu := main.current_screen()
	assert_true((menu.get_node("%Continue") as Button).visible, "开一局回菜单，「继续」应从无到有 —— 这就是存档生效的可见证据")


## **D-15 起要打两场才分得出**：新游戏不再消费种子，故「新游戏 → 继续」两边都会是 seed 1 ——
## 一条只跑一场的断言分不出「读档拿到的种子」与「重开一局的种子」。改为连按两次「继续」：
## 第一场用存档里的 seed 1，第二场必须用**推进后**的 seed 2（假读档会退回 1）。
func test_continue_loads_save_and_resumes_town_with_saved_seed() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()   # 开一局（不打仗）：存档 next_seed 1
	var saved := main.game_state().duplicate(true)
	main.current_screen().navigate_requested.emit(SkeletonScreen.MENU)
	(main.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "继续应回到清河镇，而非自动开战")
	assert_eq(int(main.game_state()["battles_fought"]), int(saved["battles_fought"]), "继续不得凭空增加战斗")
	assert_eq(int(main.game_state()["next_seed"]), int(saved["next_seed"]), "继续须保留存档战斗种子")
	assert_eq(StateHash.of(main.game_state()), StateHash.of(saved),
		"继续只能读档返镇：气血、行囊、战绩与 RNG 游标都不得被菜单改写")


func test_town_scavenge_refresh_preserves_screen_position_and_cold_reload_resets_only_position() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	var spawn := Vector2(town.get("_player"))
	var teahouse := QingheTownLayout.building("qinghe.east_teahouse")
	town.call("_enter_building", teahouse)
	var a_he: Dictionary = QingheTownLayout.NPCS[2]
	town.set("_player", QingheTownLayout.npc_position(a_he))
	town.call("_update_actions")
	var fresh_a_he: Dictionary = CivilProjection.npc(main.game_state(), "npc.qinghe.a_he")
	assert_eq(String(fresh_a_he["site_id"]), QingheTownLayout.SOUTH_RESIDENCE_ID,
		"fresh08:00 AHe is at the authored residence, not a duplicate at her old work cell")
	assert_ne(String(town.get("_near_actor_id")), "npc.qinghe.a_he")
	assert_false(CivilProjection.at_legacy_anchor(main.game_state(), "npc.qinghe.a_he"))
	town.call("_exit_building", teahouse)
	assert_true(bool(town.call("_try_move", SkeletonQingheTownScreen.MARKET_POS - Vector2(town.get("_player")))))
	var market_pos := Vector2(town.get("_player"))
	assert_eq(String(town.get("_near_kind")), "market")
	assert_ne(market_pos, spawn)
	var before_hash := StateHash.of(main.game_state())
	_dispatch_town_interact(town)
	assert_eq(main.current_screen(), town, "Town 搜刮刷新不得重建屏幕")
	assert_eq(Vector2(town.get("_player")), market_pos, "搜刮回执刷新不得把玩家传回出生点")
	assert_true((town.get("_scavenge") as Button).disabled, "搜刮仍须单次提交")
	assert_ne(StateHash.of(main.game_state()), before_hash, "搜刮须提交 canonical state")
	var committed_hash := StateHash.of(main.game_state())
	var receipt := String(town.get("_scavenge_receipt"))
	assert_false(receipt.is_empty(), "Town 搜刮成功须显示回执")
	_dispatch_town_interact(town)
	assert_eq(StateHash.of(main.game_state()), committed_hash, "重复输入不得重复搜刮或推进 RNG")
	assert_eq(Vector2(town.get("_player")), market_pos)
	var cold := _boot()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	var cold_town := cold.current_screen() as SkeletonQingheTownScreen
	assert_eq(Vector2(cold_town.get("_player")),
		QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL),
		"冷读档只重置 transient Town 坐标")
	assert_eq(StateHash.of(cold.game_state()), committed_hash,
		"冷读档须保留 canonical 搜刮结果")
	assert_true(bool(town.call("_try_move",
		Vector2(SkeletonQingheTownScreen.RIVAL["pos"]) - Vector2(town.get("_player")))))
	assert_eq(main.current_screen(), town, "移动到对手前仍应停留在同一 Town")
	assert_eq(String(town.get("_near_kind")), "rival", "保留市场坐标后真实移动应到达校场对手")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "到达对手不得自动开战")
	_dispatch_town_interact(town)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "明确 E 后才进入 BattleReport")
	var report := (main.current_screen().get("_report") as Dictionary)
	assert_false(report.is_empty(), "对手确认须进入真实 BattleReport 回放")


## 存档的意义在跨进程存活。测试进程杀不得，用「第二个 Main 实例 + 同一存档目录」等价模拟冷启动
## （Main 无全局状态 —— 不用 autoload 的红利，见 main.gd 类注释 —— 故新实例 ≡ 新进程的诚实近似）。
func test_save_persists_across_main_instances() -> void:
	var a := _boot()
	# **D-15**：「新游戏」不再打仗，故要 battles_fought=1 这个可区分的进度得再按一次「继续」
	# （只写一份 battles_fought=0 的档，「续上了」与「重开一局」读数相同 = 断言分不出对错）。
	(a.current_screen().get_node("%NewGame") as Button).pressed.emit()
	a.current_screen().navigate_requested.emit(SkeletonScreen.MENU)
	var saved_battles := int(a.game_state()["battles_fought"])
	remove_child(a)
	a.free()

	var b := _boot()   # 同 TEST_SAVE_DIR 的"冷启动"
	var menu := b.current_screen()
	assert_true((menu.get_node("%Continue") as Button).visible, "重启后「继续」应仍在（存档真的落了盘）")
	(menu.get_node("%Continue") as Button).pressed.emit()
	assert_eq(b.current_screen_id(), SkeletonScreen.TOWN, "冷启动继续应进入清河镇")
	assert_eq(int(b.game_state()["battles_fought"]), saved_battles, "接着上一实例的进度，不是从零开始")


func test_corrupt_save_means_no_continue() -> void:
	# 直接把损坏文件写进存档位：完整性校验（core）应拦下 → 菜单按"无档"处理，不给假按钮。
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(TEST_SAVE_DIR))
	var f := FileAccess.open(TEST_SAVE_DIR.path_join("save.json"), FileAccess.WRITE)
	f.store_string("{ not json at all")
	f.close()
	var main := _boot()
	assert_push_error("JSON 解析失败")   # SaveManager 对损坏档的 fail-loud，消费掉
	assert_push_error("无可用存档")
	var menu := main.current_screen()
	assert_false((menu.get_node("%Continue") as Button).visible, "损坏档 = 无档：不给一个按了没反应的假按钮")


## 形状不符（过了完整性校验、但不是 GameState v0）：skeleton 层的第二道门（core 只管没损坏）。
func test_wrong_shape_save_means_no_continue() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(TEST_SAVE_DIR))
	assert_true(SaveManager.save(TEST_SAVE_DIR, {"some_other_game": 1}), "canonical 的陌生 state 能通过 core 存盘")
	var main := _boot()
	assert_push_error("不是 GameState v0 形状")
	var menu := main.current_screen()
	assert_false((menu.get_node("%Continue") as Button).visible, "形状不符 = 无档（双层校验的 skeleton 层）")


func test_hash_valid_save_with_enemy_loadout_means_no_continue() -> void:
	var invalid_player_state := SkeletonGameState.new_game(42)
	invalid_player_state["player"]["loadout_id"] = "npc.qinghe.rival"
	assert_false(SkeletonGameState.is_valid(invalid_player_state),
		"前提：真实敌方 loadout 不是玩家 BUILD_CHOICES 成员")
	assert_true(SaveManager.save(TEST_SAVE_DIR, invalid_player_state),
		"core 只管 canonical/hash，故这份 current-version 信封必须能写入")
	var main := _boot()
	assert_push_error("不是 GameState v0 形状")
	var menu := main.current_screen()
	assert_false((menu.get_node("%Continue") as Button).visible,
		"冷启动须在进入 Town 前拒绝候选表外玩家 loadout，不给假继续按钮")


# ---------- 7) 世界屏（WT7a）：菜单入口 → 展示 → 移动 ----------

func test_primary_continue_resumes_current_map_and_retired_menu_cannot_open_atlas() -> void:
	var main := _boot()
	var fresh_menu := main.current_screen()
	(fresh_menu.get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "actual New owns fresh world initialization")
	if main.current_screen_id() != SkeletonScreen.TOWN: return
	var initialized := main.game_state().duplicate(true)
	var initialized_slots := _remote_intent_slot_bytes()
	var opening_town := main.current_screen()
	(opening_town.get("_menu") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var menu := main.current_screen()
	var primary := menu.get_node("%Continue") as Button
	assert_true(primary.visible, "saved ordinary Menu exposes primary Continue")
	assert_false(primary.disabled)
	assert_false((menu.get_node("%World") as Button).visible, "ordinary Continue supersedes the separate legacy World button")
	assert_eq(main.game_state(), initialized, "opening Menu is read-only")
	assert_eq(_remote_intent_slot_bytes(), initialized_slots)
	primary.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "primary Continue resumes the actual current Town map")
	assert_true(main.current_screen() is SkeletonQingheTownScreen)
	if not main.current_screen() is SkeletonQingheTownScreen: return
	assert_eq(main.game_state(), initialized, "Continue preserves the exact accepted fresh source")
	assert_eq(_remote_intent_slot_bytes(), initialized_slots, "already-adopted Continue does not save again")
	assert_false(menu.world_requested.is_connected(main._on_resume_current_world_requested),
		"retired Menu cannot resume or replace the new live map")
	assert_false(menu.continue_requested.is_connected(main._on_continue_requested),
		"retired primary Continue has no owner listener")
	var town := main.current_screen()
	assert_true(town.world_requested.is_connected(main._on_world_requested),
		"the live Town's map intent remains the explicit atlas path")
	var before := StateHash.of(main.game_state())
	var saved_before := _remote_intent_slot_bytes()
	town.world_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_true(main.current_screen() is SkeletonWorldScreen)
	assert_eq(StateHash.of(main.game_state()), before, "opening the explicit atlas is read-only")
	assert_eq(_remote_intent_slot_bytes(), saved_before)
	menu.world_requested.emit()
	menu.continue_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "retired Menu signals have no listeners")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_remote_intent_slot_bytes(), saved_before)


func _remote_intent_slot_bytes() -> Dictionary:
	var result: Dictionary = {}
	var directory := DirAccess.open(TEST_SAVE_DIR)
	if directory != null:
		for filename in directory.get_files():
			result[filename] = FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join(filename))
	return result


func test_hex_atlas_rejects_environment_intents_without_live_save_or_rng_changes() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(String(main.game_state()["world"]["topology_id"]), WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	main._on_world_requested()
	var atlas := main.current_screen()
	assert_true(atlas is SkeletonWorldScreen)
	for unique_name in ["%Scavenge", "%BossFight", "%CrimeBox"]:
		assert_false((atlas.get_node(unique_name) as Control).is_visible_in_tree(),
			"new hex atlas has no remote environment action surface: " + unique_name)
	var rng := main._get_world_rng()
	var before := StateHash.of(main.game_state())
	var committed_before := StateHash.of(main.get("_last_saved_state") as Dictionary)
	var cursors_before := rng.snapshot_cursors().duplicate(true)
	var slots_before := _remote_intent_slot_bytes()
	assert_false(slots_before.is_empty(), "negative control pins a real committed new-game save")
	for request in [["_on_scavenge_requested", []], ["_on_crime_requested", ["crime.theft"]],
			["_on_boss_requested", []]]:
		main.callv(String(request[0]), request[1] as Array)
		assert_push_error("世界地图不执行环境行动")
		assert_eq(main.current_screen(), atlas, "refusal cannot remount or reroute the live atlas")
		assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
		assert_eq(StateHash.of(main.game_state()), before)
		assert_eq(StateHash.of(main.get("_last_saved_state") as Dictionary), committed_before)
		assert_eq(rng.snapshot_cursors(), cursors_before)
		assert_eq(_remote_intent_slot_bytes(), slots_before, "primary/backup/temp slots remain byte-identical")


## Fresh Menu retains a hidden compatibility World control; it has no
## initialization authority. Only the actual New action allocates a fresh world.
func test_hidden_legacy_world_cannot_create_fresh_state_and_new_game_owns_initialization() -> void:
	var main := _boot()
	var menu := main.current_screen()
	assert_true(main.game_state().is_empty(), "startup has no allocated world")
	assert_false(SaveManager.save_exists(TEST_SAVE_DIR))
	var legacy_world := menu.get_node("%World") as Button
	assert_false(legacy_world.visible)
	assert_eq(legacy_world.focus_mode, Control.FOCUS_NONE)
	var slots_before := _remote_intent_slot_bytes()
	var saved_before: Dictionary = (main.get("_last_saved_state") as Dictionary).duplicate(true)
	var rng_before: Variant = main.get("_world_rng")
	assert_null(rng_before, "startup keeps named runtime RNG lazy")
	watch_signals(menu)
	legacy_world.pressed.emit()
	assert_same(main.current_screen(), menu)
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_true(main.game_state().is_empty(), "hidden compatibility activation cannot allocate a world")
	assert_eq(main.get("_last_saved_state"), saved_before)
	assert_eq(main.get("_world_rng"), rng_before, "hidden activation cannot allocate or draw runtime RNG")
	assert_false(SaveManager.save_exists(TEST_SAVE_DIR))
	assert_eq(_remote_intent_slot_bytes(), slots_before, "all durable/temp slots remain exact")
	assert_signal_emit_count(menu, "world_requested", 0)
	var new_game := menu.get_node("%NewGame") as Button
	assert_true(new_game.visible)
	assert_false(new_game.disabled)
	new_game.pressed.emit()
	assert_true(SkeletonGameState.is_valid(main.game_state()), "actual New creates the complete valid source")
	if not SkeletonGameState.is_valid(main.game_state()): return
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), _expected_current_rich_town(SkeletonGameState.new_hex_game(SkeletonGameState.BASE_SEED)))
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), main.game_state())
	assert_eq(String(main.game_state()["world"]["topology_id"]), WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(int(main.game_state()["battles_fought"]), 0, "fresh owner initialization has no battle count")


## 有存档时按「世界」应续上已有进度（同「继续」语义），不是静默新开一局丢掉进度。
func test_world_button_loads_existing_save_when_state_empty() -> void:
	var a := _boot()
	# **D-15**：同 test_save_persists_across_main_instances —— 「新游戏」不再打仗，故用「继续」
	# 打出一个 battles_fought=1 的可区分进度（0 的话「续上了」与「新开一局」读数相同）。
	(a.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var progressed := SkeletonGameState.advance_after_battle(a.game_state())
	assert_true(SaveManager.save(TEST_SAVE_DIR, progressed), "预置一份已推进存档")
	remove_child(a)
	a.free()

	var b := _boot()   # 冷启动，_state 又是空的
	(b.current_screen().get_node("%World") as Button).pressed.emit()
	assert_eq(b.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(b.game_state(), progressed, "Menu resume adopts the exact saved hex world")
	assert_eq(int(b.game_state()["battles_fought"]), 1, "有存档时按「世界」应续上，不是新开一局")


## Fresh production runs use the authored nineteen-cell, six-neighbor region.
func test_world_screen_shows_start_tile_and_six_hex_neighbors() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	var here := world.get_node("%HereLabel") as Label
	assert_true(here.text.contains("清河镇"), "出生 tile 应是清河镇")
	_assert_fresh_town_hex_routes(world)
	var bamboo := _map_button(world, "tile.qinghe.bamboo_road")
	assert_not_null(bamboo)
	if bamboo != null:
		assert_true(bamboo.accessibility_name.contains("竹林道"))


func test_qinghe_rival_is_a_real_world_battle_and_persists_consequence() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := _stand_with_town_rival(main)
	var before_hash := StateHash.of(main.game_state())
	var declared_seed := SkeletonGameState.next_seed(main.game_state())
	var expected_setup := SkeletonMain.menu_battle_setup(main.game_state(), main._item_defs)
	assert_not_null(expected_setup, "清河镇切磋必须能从当前玩家状态装配生产 EncounterSetup")
	var expected_report := BattleSim.resolve(expected_setup, declared_seed)
	assert_eq(StateHash.of(main.game_state()), before_hash, "到达对手不等于输入，不得提前结算")
	_dispatch_town_interact(town)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "Town 中明确输入一次才进入真实 BattleReport")
	var played_report := (main.current_screen() as SkeletonBattleScreen)._report
	assert_eq(JSON.stringify(played_report), JSON.stringify(expected_report),
		"切磋屏必须播放 Main 从当前状态和声明种子只结算一次所得的同一份报告")
	var move_index := -1
	var damage_index := -1
	for i in range((played_report["events"] as Array).size()):
		var event: Dictionary = (played_report["events"] as Array)[i]
		if move_index < 0 and String(event.get("type", "")) == BattleSim.EV_MOVE:
			move_index = i
		if damage_index < 0 and String(event.get("type", "")) == BattleSim.EV_DAMAGE:
			damage_index = i
	assert_true(move_index >= 0 and damage_index > move_index,
		"生产 Town 切磋报告必须先自然移动，再出现第一次伤害")
	assert_eq(int(main.game_state()["battles_fought"]), 1, "切磋必须沿既有战斗结算推进一次")
	assert_eq(SkeletonGameState.next_seed(main.game_state()), declared_seed + 1,
		"既有战斗 seed 只推进一次")
	assert_ne(StateHash.of(main.game_state()), before_hash, "真实战斗后 HP/战绩或种子必须产生已提交后果")
	assert_eq(String((main.current_screen() as SkeletonBattleScreen)._presentation_role),
		SkeletonMain.BATTLE_ROLE_RIVAL, "战报 provenance 应标为清河镇自愿切磋")
	assert_string_contains(String((main.current_screen().get_node("%EncounterHeader") as Label).text),
		"清河镇自愿切磋", "清河镇切磋不得伪装成途中遭遇")
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "Town 切磋战报返回 Town")
	var post_state := main.game_state()
	var post_hp := int((post_state["player"] as Dictionary)["stats"].get("hp", -1))
	var post_battles := int(post_state.get("battles_fought", -1))
	var post_wins := SkeletonGameState.times_defeated(post_state, "npc.qinghe.rival")
	var saved := main._peek_save()
	assert_eq(saved, main.game_state(), "切磋后存档应与已提交 state 相同")
	remove_child(main)
	main.free()

	var reloaded := _boot()
	(reloaded.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(reloaded.current_screen_id(), SkeletonScreen.TOWN, "冷启动 Continue 按 canonical tile 回到 Town")
	var reloaded_state := reloaded.game_state()
	assert_eq(int((reloaded_state["player"] as Dictionary)["stats"].get("hp", -1)), post_hp,
		"冷重载必须保留切磋后的精确 HP")
	assert_eq(int(reloaded_state.get("battles_fought", -1)), post_battles,
		"冷重载必须保留切磋后的 battles_fought")
	assert_eq(SkeletonGameState.times_defeated(reloaded_state, "npc.qinghe.rival"), post_wins,
		"冷重载必须保留 rival 精确胜场")
	assert_eq(StateHash.of(reloaded_state), StateHash.of(post_state),
		"冷重载必须保留已提交 canonical consequence")


func test_qinghe_rival_rejects_wrong_screen_direct_forgery_and_bad_live_locality() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var base_hash := StateHash.of(main.game_state())
	var base_save := _save_bytes()
	main._on_rival_requested()
	assert_push_error("live 互动范围")
	assert_eq(main.current_screen(), town, "direct forged handler call must not rebuild Town")
	assert_eq(StateHash.of(main.game_state()), base_hash)
	assert_eq(_save_bytes(), base_save)

	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]) + Vector2(58.0, 0.0))
	town.set("_near_kind", "rival")
	main._on_rival_requested()
	assert_push_error("live 互动范围")
	assert_eq(StateHash.of(main.game_state()), base_hash, "radius boundary must not resolve")
	assert_eq(_save_bytes(), base_save)

	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	town.set("_near_kind", "rival")
	town.set("_site_id", "qinghe.east_teahouse")
	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	main._on_rival_requested()
	assert_push_error("live 互动范围")
	assert_eq(StateHash.of(main.game_state()), base_hash, "building/wrong floor must not resolve")
	assert_eq(_save_bytes(), base_save)

	main.call("_goto_world")
	main._on_rival_requested()
	assert_push_error("当前不是清河镇 Town 屏")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(StateHash.of(main.game_state()), base_hash, "wrong screen must not resolve")
	assert_eq(_save_bytes(), base_save)


func test_qinghe_rival_rejects_malformed_away_spent_and_terminal_state_without_side_effects() -> void:
	var cases := [
		{"name": "away", "mutate": func(state: Dictionary) -> void:
			state["player_tile"] = "tile.qinghe.bamboo_road"},
		{"name": "malformed", "mutate": func(state: Dictionary) -> void:
			state.erase("record")},
		{"name": "hp0", "mutate": func(state: Dictionary) -> void:
			((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0},
		{"name": "terminal", "mutate": func(state: Dictionary) -> void:
			state["satiety"] = 0},
	]
	for case in cases:
		_wipe_test_saves()
		var main := _boot()
		(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
		_stand_with_town_rival(main)
		var state := main.game_state().duplicate(true)
		(case["mutate"] as Callable).call(state)
		main._state = state
		var hash_before := StateHash.of(state)
		var save_before := _save_bytes()
		var hp_before := SkeletonGameState.player_hp(state)
		var battles_before := int(state.get("battles_fought", -1))
		var seed_before := int(state.get("next_seed", -1))
		var record_before: Variant = state.get("record", null)
		var cursors_before: Variant = state.get(SkeletonGameState.RNG_CURSORS_KEY, null)
		main._on_rival_requested()
		if String(case["name"]) in ["away", "malformed"]:
			assert_push_error("GameState 非法或玩家不在清河镇")
		else:
			assert_push_error("力竭")
		assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "%s stays in Town" % case["name"])
		assert_eq(StateHash.of(main.game_state()), hash_before, "%s preserves StateHash" % case["name"])
		assert_eq(_save_bytes(), save_before, "%s emits no save" % case["name"])
		assert_eq(SkeletonGameState.player_hp(main.game_state()), hp_before)
		assert_eq(int(main.game_state().get("battles_fought", -1)), battles_before)
		assert_eq(int(main.game_state().get("next_seed", -1)), seed_before)
		assert_eq(main.game_state().get("record", null), record_before)
		assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, null), cursors_before)


func test_qinghe_rival_reject_preserves_named_rng_cursors_and_duplicate_after_commit() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var rng := main.call("_get_world_rng") as RngService
	(rng.stream("world") as RngStream).next_int(1, 9)
	(rng.stream("loot") as RngStream).next_int(1, 9)
	main.call("_persist")
	var town := main.current_screen() as SkeletonQingheTownScreen
	var hash_before := StateHash.of(main.game_state())
	var save_before := _save_bytes()
	var live_cursors_before := rng.snapshot_cursors()
	var named_before := (main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary).duplicate(true)
	main._on_rival_requested()
	assert_push_error("live 互动范围")
	assert_eq(main.current_screen(), town)
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_eq(_save_bytes(), save_before)
	assert_eq(rng.snapshot_cursors(), live_cursors_before)
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY], named_before)

	town = _stand_with_town_rival(main)
	_dispatch_town_interact(town)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var committed_hash := StateHash.of(main.game_state())
	var committed_save := _save_bytes()
	var committed_battles := int(main.game_state()["battles_fought"])
	var committed_seed := int(main.game_state()["next_seed"])
	main._on_rival_requested()
	assert_push_error("当前不是清河镇 Town 屏")
	assert_eq(StateHash.of(main.game_state()), committed_hash, "duplicate/direct replay resolves no second battle")
	assert_eq(_save_bytes(), committed_save)
	assert_eq(int(main.game_state()["battles_fought"]), committed_battles)
	assert_eq(int(main.game_state()["next_seed"]), committed_seed)


func test_qinghe_rival_assembly_failure_resolves_and_commits_nothing() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	_stand_with_town_rival(main)
	assert_true(RichInventory.is_valid(main.game_state()["inventory"]))
	var assigned := _arrange_rich_owned(main, "item.armor.qingzhu_jia")
	assert_eq(assigned.size(), 1)
	if assigned.size() != 1: return
	var state := main.game_state().duplicate(true)
	var catalog := RichCatalog.load()
	var equipped := RichLedger.plan_equip(state["inventory"], assigned[0], "armor", catalog["item_defs"], catalog["affix_defs"])
	assert_true(equipped["ok"], equipped.get("diagnostic", ""))
	if not equipped["ok"]: return
	state = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": "inventory", "expected": state["inventory"], "value": equipped["inventory_after"]}])
	assert_not_null(SkeletonMain.menu_battle_setup(state, main._item_defs), "the actual source is admissible before the single source-pin forgery")
	# Explicit malformed-source fixture: structural ownership stays canonical,
	# but the real independently loaded equipment catalog must refuse its pin.
	state["inventory"]["instances"][assigned[0]]["definition_hash"] = "f".repeat(64)
	assert_false(RichInventory.validate_source(state["inventory"], catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_true(SkeletonGameState.is_valid(state), "assembly failure fixture remains a valid canonical state")
	main._state = state
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var hash_before := StateHash.of(state)
	var save_before := _save_bytes()
	var hp_before := SkeletonGameState.player_hp(state)
	var battle_before := int(state["battles_fought"])
	var seed_before := int(state["next_seed"])
	var record_before := (state["record"] as Dictionary).duplicate(true)
	main._on_rival_requested()
	assert_push_error("没有完整旧战斗映射")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_eq(_save_bytes(), save_before)
	assert_eq(SkeletonGameState.player_hp(main.game_state()), hp_before)
	assert_eq(int(main.game_state()["battles_fought"]), battle_before)
	assert_eq(int(main.game_state()["next_seed"]), seed_before)
	assert_eq(main.game_state()["record"], record_before)
	assert_eq(main.get("_world_rng"), rng)
	assert_eq(rng.snapshot_cursors(), cursors, "actual source refusal precedes every named RNG draw")


# ---------- 8) 世界屏（WT7b）：出行触发遭遇 → 自动进战斗 → 回世界屏（竖切端到端） ----------

## **BACKLOG WT7b 验收（GUT 版）**：世界屏走到埋伏 tile（清河镇→竹林道，世界 rng seed 1 触发
## bamboo_ambush）→ 世界状态先推进（天数+2、落位竹林道）→ 自动进战斗屏（装配了玩家真实状态的一场）→
## 按「返回」回世界屏，天数在战斗前后正确推进（战斗不改世界状态，仍是推进后的 day 2 / 竹林道）。
## 也是 use-after-free 回归门（按钮回调里换屏，见 test_new_game_button_routes_to_battle 注释）。
func test_move_to_ambush_routes_to_battle_then_back_to_world() -> void:
	# This case owns the historical square automatic-report consumer.
	var main := _boot_legacy_world()
	main._on_world_requested()
	_press_neighbor(main, "tile.qinghe.bamboo_road")   # 清河镇 → 竹林道，触发埋伏

	# 战斗前：世界已由 move_to 推进完（无论是否打仗），且触发遭遇 → 自动进战斗屏 + 进入即定推进。
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "走到埋伏 tile 应自动进战斗屏")
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "战斗前世界已落位竹林道")
	assert_eq(int(main.game_state()["current_day"]), 2, "战斗前天数已 +2（竹林道 travel_cost=2）")
	assert_eq(int(main.game_state()["battles_fought"]), 1, "出行触发的战斗进入即定，已计一场")

	# 竖切最关键一环：屏上摆的确实是装配好的 bamboo_ambush（玩家真实状态注入的 1v2），而不是 `setup`
	# 键被丢/错键之后的某个退化产物。埋伏两个敌人，敌方列方块数直接区分——上面 4 条断言在 setup 键丢失时
	# 仍全绿，锁不住这条集成缝。**D-10 起退化产物不再是「兜底 duel_rival（1v1）」而是「一页错误文本、
	# 0 个方块」**（屏没有 report 与 setup 就演不出任何东西），故这条断言从「2 而非 1」变成「2 而非 0」，
	# 挡的缝没变。方块由战斗屏 _ready 的 await 之前 _build_blocks 同步填充，此刻已就位。
	assert_eq((main.current_screen().get_node("%EnemyCol") as Container).get_child_count(), 2,
		"战斗屏摆的应是装配好的竹林道埋伏（1v2 两敌）")

	# 让战斗屏 _ready 的 await（布局帧）落地后再按「返回」，避免旧屏帧尾释放期间恢复协程（同换屏纪律）。
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "战斗打完按「返回」应回世界屏")
	assert_eq(int(main.game_state()["current_day"]), 2, "战斗后天数仍是推进后的 2（战斗不改世界状态）")
	var here := main.current_screen().get_node("%HereLabel") as Label
	assert_true(here.text.contains("竹林道"), "回到世界屏应显示所在为竹林道")


func test_pressing_a_product_map_node_uses_the_existing_move_persist_and_encounter_path() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	main._on_world_requested()
	var screen := main.current_screen()
	var panel := screen.get_node("%WorldMapPanel") as Control
	var entry := panel.get_node("%RegionEntry") as Button
	assert_eq(panel.call("view_lod"), "world", "fresh world begins on the macro map")
	assert_true(entry.has_focus() and entry.is_visible_in_tree() and not entry.disabled,
		"fresh world focuses its visible, usable Qinghe region entry")
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true((screen.get_node("%MapViewport") as Control).get_global_rect().encloses(entry.get_global_rect()))
	var hash_before_region := StateHash.of(main.game_state())
	entry.pressed.emit()
	assert_true(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	panel.call("_advance_camera_transition", 0.60)
	var button := _map_button(screen, "tile.qinghe.bamboo_road")
	assert_not_null(button, "real product screen must expose bamboo by exact tile_id metadata")
	assert_eq(panel.call("view_lod"), "region")
	assert_true(button.has_focus() and button.is_visible_in_tree() and not button.disabled,
		"entering Qinghe hands focus to the enabled bamboo route")
	assert_true((screen.get_node("%MapViewport") as Control).get_global_rect().encloses(button.get_global_rect()),
		"the route reached from the macro entry is fully visible")
	assert_eq(StateHash.of(main.game_state()), hash_before_region, "camera entry leaves the world unchanged")
	assert_true(bool(panel.call("focus_tile", "tile.qinghe.bamboo_road")))
	button.pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.town",
		"first product activation selects the route without spending days")
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.town",
		"the midpoint map opens before the existing movement transaction")
	(main.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(int(main.game_state()["current_day"]), 2)
	assert_true(main.has_save(), "unchanged Main settlement path must persist the move")
	assert_eq(main.current_screen_id(), "rt_pending",
		"modern product travel admits the actual Bamboo realtime source")
	var pending := main.game_state()
	var active: Dictionary = pending[SkeletonGameState.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], BambooProtocol.ACTIVE_SCHEMA_VERSION)
	assert_eq(active["trigger_id"], BambooProtocol.TRIGGER_ID)
	assert_eq(active["context_kind"], BambooProtocol.CONTEXT_KIND)
	assert_eq(active["participant_map"], {"player": "player", "netter": "npc.qinghe.bailian_netter", "thug": "npc.qinghe.bailian_thug_b"})
	assert_eq(pending["battles_fought"], 0, "arrival allocates a pending attempt without settling a battle")
	assert_eq(pending["next_seed"], SkeletonGameState.BASE_SEED, "RT allocation leaves the legacy seed untouched")
	assert_true(pending["settlement_receipts"].is_empty(), "arrival cannot grant terminal rewards")
	assert_eq(SkeletonGameState.bamboo_field_visit(pending), BambooVisit.create(BambooField.compile(), "spawn"))
	var session := main.mounted_rt_session()
	assert_not_null(session)
	if session != null:
		var actor_ids: Array = session.state["actors"].keys(); actor_ids.sort()
		assert_eq(actor_ids, BambooProtocol.ACTOR_IDS)
		assert_eq(session.state["phase"], "draft")
		assert_eq(session.state["actors"]["netter"]["stats"]["hp"], 65)
		assert_eq(session.state["actors"]["thug"]["stats"]["hp"], 85)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), pending)


## 装配不出遭遇 → 不打，直接回世界屏（世界照常推进过）。
## 直调 _enter_world_battle 隔离该分支（从清河镇单步走不到这些 tile，多跳导航依赖 rng，不便端到端）。
##
## **D-12 之后换了 fixture**：本条原先拿 `enc.qinghe.temple_scavenger`（当时 `encounter_id` 是 null）
## 当「未装配」样本，而 D-12 把全仓**最后三个**未装配触发器都接上了真遭遇 —— 内容里再没有
## `is_wired()==false` 的样本了。改用「触发器根本查不到」，它走的是**同一条** `build_setup → null`
## 降级路径。**诚实记账**：`resolve_trigger` 的 `is_wired()==false → ""` 那个子分支，**整链层面
## 已无内容 fixture**（loader 层仍有覆盖，见 `test_world_encounter_trigger.gd`）——这是内容补全的
## 正常代价，写在这里免得后人以为它从没测过。**不要因为"没内容了"就删掉这条降级路径的测试。**
##
## **正对照不能省**（D-2R/D-4b 反复踩到的那一类）：进入本函数时**本来就在世界屏**，所以
## 「仍在世界屏」这条断言会被「`_enter_world_battle` 根本没被调用」满足 —— 它分不出
## 「正确地拒绝了」与「压根没跑」。补一个装配得出的遭遇作对照，两者结果不同，断言才有判别力。
func test_current_qinghe_hex_enters_town_or_field_without_rewriting_world() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.call("_on_navigate_requested", SkeletonScreen.WORLD)
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	var before_town := StateHash.of(main.game_state())
	var town_hex := _hex_button(main.current_screen(), QingheTownLayout.TILE_ID)
	assert_not_null(town_hex)
	if town_hex == null:
		return
	assert_eq(String(town_hex.get_meta("hex_role", "")), "current")
	town_hex.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN,
		"current Town hex must mount the existing explorable Town scene")
	assert_eq(StateHash.of(main.game_state()), before_town,
		"Town hex entry cannot advance travel, save or battle")
	main.call("_on_navigate_requested", SkeletonScreen.WORLD)
	# This local-entry case deliberately removes the ambush threshold. The actual
	# paid trip still runs; RT admission/cold terminal return is tested by the Bamboo bridge.
	main.game_state()["world"]["tiles"][BambooField.TILE_ID]["bandit_activity"] = 0
	_press_neighbor(main, "tile.qinghe.bamboo_road")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_true(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	assert_false(SkeletonGameState.bamboo_field_visit(main.game_state()).is_empty(), "paid field entry owns a saved Visit")
	main.call("_on_encounter_exit_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	var before_field := StateHash.of(main.game_state())
	var saved_before := _save_bytes()
	var bamboo_hex := _hex_button(main.current_screen(), "tile.qinghe.bamboo_road")
	assert_not_null(bamboo_hex)
	if bamboo_hex == null:
		return
	assert_eq(String(bamboo_hex.get_meta("hex_role", "")), "current")
	bamboo_hex.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"current Bamboo Road hex must mount its authored local encounter scene")
	assert_eq(StateHash.of(main.game_state()), before_field)
	assert_eq(_save_bytes(), saved_before, "local entry must not rewrite the save")
	main.call("_on_navigate_requested", SkeletonScreen.TOWN)
	assert_push_error("Town is not the current tile")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"an unrelated screen request cannot teleport from Bamboo Road into Town")


func test_unwired_encounter_stays_on_world() -> void:
	var main := _boot()
	main._on_world_requested()   # 备好 state
	main._enter_world_battle("enc.qinghe.no_such_trigger")                # 触发器查不到
	assert_push_error("均无匹配触发器")   # 预期的 fail-loud：查不到要喊出来，不是静默降级
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "装配不出的遭遇不进战斗，停在世界屏")

	main._enter_world_battle("enc.qinghe.bamboo_ambush")                  # 正对照：装配得出
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE,
		"对照：装配得出的遭遇确实会换到战斗屏（没有这一半，上一条会被「函数没被调用」满足）")


# ---------- 9) 世界进度存档持久化（WT7c）：移动 → 退出 → 重启恢复正确 tile/day ----------

## **BACKLOG WT7c 验收（GUT 版）**：世界屏移动（清河镇→竹林道）→ 世界进度写盘（WT7c 新增）→ 杀掉实例
## （冷启动近似，同 W0-c 用第二个 Main 实例——Main 无全局状态故新实例 ≡ 新进程的诚实近似）→ 新实例按「世界」
## 读回存档 → 恢复到正确的所在（竹林道）/ 天数（2）/ 世界状态。这是 WT7c 的端到端证据：世界移动不再只活内存。
func test_world_move_persists_across_instances() -> void:
	# This case owns the historical square automatic-report consumer.
	var a := _boot_legacy_world()
	a._on_world_requested()
	_press_neighbor(a, "tile.qinghe.bamboo_road")   # 清河镇→竹林道（seed 1 触发埋伏→进战斗，世界已推进 + WT7c 存盘）
	assert_eq(String(a.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "前提：移动已落位竹林道")
	assert_true(a.has_save(), "WT7c：世界移动后应已写盘（WT7b 只活内存，此断言在加存盘前会红）")
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()   # New host initialized from the actual saved historical source.
	b._on_world_requested()   # Explicit historical consumer; production Continue retains its modern adoption.
	assert_eq(String(b.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "重启后世界位置应恢复到竹林道")
	assert_eq(int(b.game_state()["current_day"]), 2, "重启后天数应恢复到 2（竹林道 travel_cost=2）")
	var here := b.current_screen().get_node("%HereLabel") as Label
	assert_true(here.text.contains("竹林道"), "世界屏应显示恢复后的所在（竹林道）")


## AR1 端到端事故链：新局第一次出行（pristine RngService）在 travel 已消费 world 流后、
## ClLawSim.day_tick 因未来锚点 fail-loud。Main 仍会无条件 `_persist()`，所以必须把「原 state +
## 起点游标」落盘；杀掉 Main、重载、修复坏锦标后重试，应与一条 fresh baseline 同步。
## 单元层 `test_move_to_failure_rolls_back_world_cursor_on_pristine_rng` 已钉精确 encounter/cursor；
## 本条专门补它够不着的 Main → save → reload → retry 接缝。
func test_failed_first_move_persists_rollback_cursor_and_reload_retry_matches_fresh() -> void:
	# This case owns the historical square automatic-report consumer.
	var a := _boot_legacy_world()
	a._on_world_requested()
	var wanted_a := a.game_state()["wanted"] as Dictionary
	wanted_a["last_crime_day"] = 99999
	var failed_state := a.game_state().duplicate(true)

	var pristine := RngService.new(SkeletonGameState.run_seed(a.game_state()))
	pristine.stream(TravelResolver.WORLD_STREAM)
	var pristine_world_cursor: int = int(pristine.snapshot_cursors()[TravelResolver.WORLD_STREAM])

	_press_neighbor(a, "tile.qinghe.bamboo_road")
	assert_push_error("未来锚点")
	assert_push_error("ClLawSim.day_tick 失败")
	var failed_without_cursor := a.game_state().duplicate(true)
	failed_without_cursor[SkeletonGameState.RNG_CURSORS_KEY] = {}
	failed_state[SkeletonGameState.RNG_CURSORS_KEY] = {}
	assert_eq(StateHash.of(failed_without_cursor), StateHash.of(failed_state),
		"除序列化游标外，失败的首次出行必须把玩法 state 整体回滚")
	var failed_save := a._peek_save()
	var failed_cursors := SkeletonGameState.decode_rng_cursors(
		failed_save.get(SkeletonGameState.RNG_CURSORS_KEY, {}))
	assert_true(failed_cursors.has(TravelResolver.WORLD_STREAM),
		"Main 无条件存盘时必须把预实例化的 world 起点游标带上")
	assert_eq(int(failed_cursors.get(TravelResolver.WORLD_STREAM, 0)), pristine_world_cursor,
		"落盘的必须是 fresh 起点，不是 travel 已推进的游标")

	remove_child(a)
	a.free()
	var b := _resume_legacy_world()
	b._on_world_requested()
	var reloaded_cursors := SkeletonGameState.decode_rng_cursors(
		b.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}))
	assert_eq(int(reloaded_cursors.get(TravelResolver.WORLD_STREAM, 0)), pristine_world_cursor,
		"冷启动必须读回回滚后的起点游标")
	(b.game_state()["wanted"] as Dictionary)["last_crime_day"] = 0

	var baseline_state := b.game_state().duplicate(true)
	var baseline_rng := RngService.new(SkeletonGameState.run_seed(baseline_state))
	baseline_rng.restore_cursors(reloaded_cursors)
	var baseline := SkeletonGameState.move_to(
		baseline_state, "tile.qinghe.bamboo_road", baseline_rng, QingheTownLayout.life_geometry())
	var expected_world_cursor: int = int(
		baseline_rng.snapshot_cursors()[TravelResolver.WORLD_STREAM])

	_press_neighbor(b, "tile.qinghe.bamboo_road")
	var retry_save := b._peek_save()
	var retry_cursors := SkeletonGameState.decode_rng_cursors(
		retry_save.get(SkeletonGameState.RNG_CURSORS_KEY, {}))
	assert_eq(String(b.game_state()["player_tile"]), String((baseline["state"] as Dictionary)["player_tile"]),
		"重载后重试应与 fresh baseline 落在同一格")
	assert_eq(int(b.game_state()["current_day"]), int((baseline["state"] as Dictionary)["current_day"]),
		"重载后重试应与 fresh baseline 推进同样天数")
	assert_eq(int(retry_cursors.get(TravelResolver.WORLD_STREAM, 0)), expected_world_cursor,
		"重载后重试的 world 游标应与 fresh baseline 逐位一致")
	assert_eq(b.current_screen_id(),
		SkeletonScreen.WORLD if String(baseline["encounter"]).is_empty() else SkeletonScreen.BATTLE,
		"重试应与 fresh baseline 一样地触发或不触发遭遇")


## WT7c 存盘锚点回归门：_on_move_requested 在**触发战斗之前**就无条件 _persist()（main.gd:189），保证「走到
## 不触发战斗的 tile 也不丢移动进度」。5-tile 网格里从出生地单步只能走竹林道（必触发埋伏 → 战斗屏 line 212
## 也存盘、掩盖 189），故先走出去再走一步「不进战斗」的路：清河镇 encounter_tables 为空 → 回它确定性无遭遇，
## 此刻唯一写盘点就是 189。删掉 189 则回清河镇这步不写盘、盘上仍是上一步战斗存的竹林道，冷启动重载会恢复到
## 竹林道而非清河镇 → 本测试红（变异可捕获）。补 wt7c-review 坐实的「189 可删而全绿」空转缺口。
func test_no_battle_world_move_still_persists() -> void:
	# This case owns the historical square automatic-report consumer.
	var a := _boot_legacy_world()
	a._on_world_requested()
	# **D-13**：本条要走**两步**，故第一步撞上的那场埋伏必须是玩家活着走出来的那个 seed ——
	# 力竭之后 `move_to` 会把第二步挡下（默认 `next_seed=1` 那一场实测阵亡）。
	a.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED
	_press_neighbor(a, "tile.qinghe.bamboo_road")  # 清河镇→竹林道 触发埋伏进战斗
	assert_eq(a.current_screen_id(), SkeletonScreen.BATTLE, "前提：清河镇→竹林道触发埋伏进战斗")
	await get_tree().process_frame   # 战斗屏 _ready 布局帧落地后再换屏（同换屏纪律）
	(a.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(a.current_screen_id(), SkeletonScreen.WORLD, "前提：打完回世界屏（竹林道）")
	# 竹林道→清河镇：town encounter_tables 为空 → 确定性无遭遇 → 走 _on_move_requested 的「无遭遇」分支不进战斗。
	assert_not_null(_map_button(a.current_screen(), "tile.qinghe.town"), "竹林道邻接里应有清河镇")
	_press_neighbor(a, "tile.qinghe.town")
	assert_eq(a.current_screen_id(), SkeletonScreen.TOWN, "回清河镇（空 encounter_tables）确定性不触发战斗，进入手工镇屏")
	assert_eq(String(a.game_state()["player_tile"]), "tile.qinghe.town", "已落位清河镇")
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()   # 冷启动重载：盘上应是「回清河镇」这步（若 189 被删则仍是竹林道）
	b._on_world_requested()
	assert_eq(String(b.game_state()["player_tile"]), "tile.qinghe.town",
		"重载应恢复到最后一步（清河镇），非上一步战斗存的竹林道——锁 main.gd:189 无条件存盘")


func test_qinghe_to_liuxi_town_template_is_a_complete_world_travel_loop() -> void:
	var main := _boot()
	# Explicit legacy-seven compatibility fixture. Fresh hex content treats this
	# historical template alias as Stone Buddha Cliff, with an encounter scene.
	main.set("_state", SkeletonGameState.new_game(SkeletonGameState.BASE_SEED))
	assert_true(main.call("_persist"))
	main.call("_goto_town")
	var world_tiles := (main.game_state()["world"] as Dictionary)["tiles"] as Dictionary
	for tile_id in ["tile.qinghe.bamboo_road", "tile.qinghe.ruined_temple",
			QingheTownLayout.LIUXI_TEMPLATE_TILE_ID]:
		var tile := world_tiles[tile_id] as Dictionary
		tile["encounter_tables"] = []
		tile["bandit_activity"] = 0

	main.call("_on_move_requested", "tile.qinghe.bamboo_road")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	main.call("_on_move_requested", "tile.qinghe.ruined_temple")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	main.call("_on_move_requested", QingheTownLayout.LIUXI_TEMPLATE_TILE_ID)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN,
		"arriving at the second regional town must enter the reused town template")
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_eq(String(town.location_projection()["tile_id"]),
		QingheTownLayout.LIUXI_TEMPLATE_TILE_ID)
	assert_eq(String(town.location_projection()["tile_name"]),
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_liuxi_name"]))
	var exit := SkeletonMain.town_exit_projection(
		main.game_state(), QingheTownLayout.EXIT_WEST_GATE)
	assert_eq(String(exit.get("target_id", "")), "tile.qinghe.ruined_temple",
		"the reused town gate must return to its real adjacent world tile")


## An intact envelope can still contain an unreadable world image. Hidden
## World cannot dispatch; the owner New guard also preserves that occupied image.
func test_playerless_save_is_unreadable_and_hidden_world_or_direct_new_preserve_it() -> void:
	# Explicit invalid canonical fixture: intact envelope, absent required player.
	var old_shape := SkeletonGameState.new_game()
	old_shape.erase("player")
	assert_false(SkeletonGameState.is_valid(old_shape))
	var source_before := old_shape.duplicate(true)
	assert_true(SaveManager.save(TEST_SAVE_DIR, old_shape), "core preserves an intact canonical envelope")
	var slots_before := _remote_intent_slot_bytes()
	var main := _boot()
	assert_push_error("SkeletonMain: 存档过了完整性校验但不是 GameState v0 形状，按无档处理")
	var menu := main.current_screen()
	assert_false((menu.get_node("%Continue") as Button).visible, "unreadable world cannot expose Continue")
	assert_false((menu.get_node("%NewGame") as Button).visible, "unreadable occupied save cannot expose New overwrite")
	assert_false((menu.get_node("%World") as Button).visible)
	var state_before := main.game_state().duplicate(true)
	var committed_before: Dictionary = (main.get("_last_saved_state") as Dictionary).duplicate(true)
	var rng_before: Variant = main.get("_world_rng")
	assert_true(state_before.is_empty())
	assert_null(rng_before)
	assert_eq(_remote_intent_slot_bytes(), slots_before, "startup inspection cannot rotate the invalid image")
	watch_signals(menu)
	(menu.get_node("%World") as Button).pressed.emit()
	assert_signal_emit_count(menu, "world_requested", 0)
	assert_same(main.current_screen(), menu, "hidden World is ignored before owner dispatch")
	assert_eq(main.game_state(), state_before)
	assert_eq(main.get("_last_saved_state"), committed_before)
	assert_eq(main.get("_world_rng"), rng_before)
	assert_eq(_remote_intent_slot_bytes(), slots_before)
	# Exercise the owner guard directly. It rechecks via _peek_save and then
	# remounts Menu, whose own projection performs the second identical check.
	main.call("_on_new_game_requested")
	assert_push_error("SkeletonMain: 存档过了完整性校验但不是 GameState v0 形状，按无档处理")
	assert_push_error("SkeletonMain: 存档过了完整性校验但不是 GameState v0 形状，按无档处理")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(main.game_state(), state_before, "direct New cannot initialize over an unreadable image")
	assert_eq(main.get("_last_saved_state"), committed_before)
	assert_eq(main.get("_world_rng"), rng_before, "refusal cannot allocate or consume runtime RNG")
	assert_eq(_remote_intent_slot_bytes(), slots_before, "all primary/backup/temp bytes remain exact")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), source_before)
	assert_eq(old_shape, source_before, "the original invalid fixture remains untouched")


# ---------- 10) codex 评审 finding #2：_peek_save 多槽回退（不只查 slot 0） ----------

## **finding #2 回归钉**：_peek_save 走 `SaveManager.save_exists` 多槽回退（非只查 slot 0）——主槽 save.json
## 缺失（提交前崩溃）但 save.1.json 是有效档时，has_save 仍为 true 且「继续」能真加载到那份回退档。
## **变异可捕获**：把 _peek_save 改回只查 slot 0（`FileAccess.file_exists(save.json)`）则 has_save→false、
## 「继续」隐藏、按继续留在菜单 → 本测试红。
func test_continue_falls_back_to_second_slot_when_primary_missing() -> void:
	# 写两代有效 GameState：save.json(第二代 bf=1) + save.1.json(第一代 bf=0)，随后删主槽模拟提交前崩溃。
	var s1 := SkeletonGameState.new_game()                    # battles_fought=0
	var s2 := SkeletonGameState.advance_after_battle(s1)      # battles_fought=1（合法第二代）
	assert_true(SaveManager.save(TEST_SAVE_DIR, s1))          # → save.json = s1
	assert_true(SaveManager.save(TEST_SAVE_DIR, s2))          # 轮转：save.json=s2, save.1.json=s1
	var da := DirAccess.open(TEST_SAVE_DIR)
	assert_eq(da.remove(SaveManager.BASENAME + SaveManager.EXT), OK, "删主槽 save.json（模拟提交前崩溃）")

	var fallback_slots := _remote_intent_slot_bytes()
	var source_hash := StateHash.of(s1)
	var main := _boot()   # Source inspection reads the real save.1 generation.
	assert_true(main.has_save(), "仅剩有效 save.1.json 时 has_save 须为 true（_peek_save 多槽回退，非只查 slot 0）")
	assert_eq(main._peek_save(), s1, "reading the historical fallback preserves its exact seven-tile image")
	assert_true(main.game_state().is_empty(), "reading fallback does not yet adopt a live world")
	assert_eq(_remote_intent_slot_bytes(), fallback_slots, "fallback inspection writes no slot")
	assert_null(main.get("_world_rng"), "fallback inspection keeps runtime RNG lazy")
	var expansion_v: Variant = SkeletonGameState.plan_qinghe_hex_expansion(s1)
	assert_true(expansion_v is Dictionary, "ordinary legacy fallback has a separate public expansion plan")
	if not expansion_v is Dictionary:
		return
	var expanded: Dictionary = (expansion_v as Dictionary)["candidate_state"]
	var civil_upgrade: Dictionary = SkeletonGameState.plan_upgrade_civil_life(expanded)
	assert_true(bool(civil_upgrade.get("ok", false)), String(civil_upgrade.get("diagnostic", "")))
	if not bool(civil_upgrade.get("ok", false)):
		return
	var four_life: Dictionary = civil_upgrade["candidate_state"]
	var roster_plan := SkeletonGameState.plan_expand_civil_roster(four_life, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), str(roster_plan.get("diagnostic", "")))
	if not roster_plan.get("ok", false): return
	assert_eq(roster_plan["pre_state_hash"], StateHash.of(four_life))
	var expected: Dictionary = roster_plan["candidate_state"]
	assert_eq(StateHash.of(s1), source_hash, "detached plans preserve the recovered source generation")
	assert_eq(_remote_intent_slot_bytes(), fallback_slots, "none of the three detached plans can write")
	var menu := main.current_screen()
	assert_true((menu.get_node("%Continue") as Button).visible, "有可回退存档 →「继续」应出现")
	(menu.get_node("%Continue") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "继续应能从 save.1.json 加载并回到清河镇")
	assert_eq(int(main.game_state()["battles_fought"]), 0, "加载的是回退槽 save.1.json（bf=0），继续不得自动开战")
	assert_eq(main.game_state(), expected,
		"Continue commits exact hex, four-life and eight-roster plans for the recovered generation")
	assert_eq(main._peek_save(), expected, "the complete recovered/expanded/roster image is durable before Town is shown")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), expected)
	var prior_civil: Dictionary = SaveManager.read_envelope(TEST_SAVE_DIR.path_join("save.1.json"))
	var prior_hex: Dictionary = SaveManager.read_envelope(TEST_SAVE_DIR.path_join("save.2.json"))
	assert_eq(prior_civil["state"], four_life, "four-life is the immediately prior committed generation")
	assert_eq(prior_hex["state"], expanded, "hex-only is the third retained committed generation")
	for key: String in [SkeletonGameState.ACTIVE_BATTLE_KEY, SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY,
			SkeletonGameState.SETTLEMENT_RECEIPTS_KEY, SkeletonGameState.RNG_CURSORS_KEY, "next_seed"]:
		assert_eq(main.game_state()[key], s1[key], "Continue cannot allocate a battle: " + key)
	assert_null(main.get("_world_rng"), "nonpending adoption cannot allocate or draw runtime RNG")


# ---------- 11) codex 评审 finding #1：世界 RNG 游标持久化（Main 集成路径） ----------

## **finding #1 回归钉**：世界移动消费世界流游标；游标随世界进度落盘、读档时恢复，使**重载后未来的遭遇掷骰**
## 续接退出前游标（而非从 BASE_SEED 重置）。场景：清河镇→竹林道（触发埋伏，游标 0→C_A、进战斗）→ 存盘 →
## 冷启动读档（恢复 C_A）→ 竹林道→清河镇（空 encounter_tables 不掷骰，游标停 C_A）→ 清河镇→竹林道（在游标
## C_A 处掷骰）。**本地已核**：游标 C_A 处这一掷 **不** 触发埋伏（enc=''）→ 停世界屏、不再打一场；而从初始
## 游标（BASE_SEED）这一掷 **会** 触发埋伏（同首战）→ 进战斗屏 + battles_fought+1。**变异可捕获**：删掉游标
## 存（_persist 的 fold）或取（_get_world_rng 的 restore），读档后世界流从初始游标起 → 第三步误触发埋伏进
## 战斗屏、battles_fought=2 → 本测试红。
func test_world_rng_cursor_persists_and_continues_across_reload() -> void:
	# This case owns the historical square automatic-report consumer.
	var a := _boot_legacy_world()
	a._on_world_requested()
	# **D-13**：后面还要再走两步，故第一场埋伏取玩家活着走出来的那个战斗 seed（力竭之后 `move_to` 会把
	# 后续步数全挡下）。**战斗 seed 与世界流游标是两条独立的轴**，改它不影响本条要钉的游标续接性质。
	a.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED
	# Presentation 的 terminal-route guard 会诚实阻止「抵达即温饱 0」的第三步。此条只验证 RNG 游标续接，
	# 不验证 authored travel budget；把测试 fixture 的竹林进入成本收窄为 1，使三步后仍有温饱，且不改变
	# encounter table、stream 或 draw 次数。真实成本另由 TravelQuote/GameState/WorldScreen 契约门覆盖。
	((((a.game_state()["world"] as Dictionary)["tiles"] as Dictionary)
		["tile.qinghe.bamboo_road"] as Dictionary)["travel_cost"]) = 1
	# 清河镇→竹林道：世界流游标 0 触发埋伏进战斗（游标 0→C_A），按精确来源 tile id 选路。
	_press_neighbor(a, "tile.qinghe.bamboo_road")
	assert_eq(a.current_screen_id(), SkeletonScreen.BATTLE, "前提：清河镇→竹林道触发埋伏进战斗")
	assert_eq(int(a.game_state()["battles_fought"]), 1, "前提：埋伏战已计一场（存盘含游标 C_A）")
	remove_child(a)   # 杀实例模拟冷启动（Main 无全局状态，新实例 ≡ 新进程的诚实近似）
	a.free()

	var b := _resume_legacy_world()   # 冷启动读档（游标须从存档 C_A 恢复）
	b._on_world_requested()   # The saved historical Bamboo source carries cursor C_A into a new host.
	assert_eq(String(b.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "前提：读档回到竹林道")
	_press_neighbor(b, "tile.qinghe.town")   # 竹林道→清河镇（town 空 encounter_tables → 不掷骰，游标停 C_A）
	assert_eq(b.current_screen_id(), SkeletonScreen.TOWN, "前提：回清河镇不触发战斗并进入手工镇屏")
	assert_eq(String(b.game_state()["player_tile"]), "tile.qinghe.town", "前提：已回到清河镇")
	var exit_projection := SkeletonMain.town_exit_projection(
		b.game_state(), QingheTownLayout.EXIT_WEST_GATE)
	b.call("_on_town_exit_requested", QingheTownLayout.EXIT_WEST_GATE,
		"tile.qinghe.bamboo_road", String(exit_projection["binding"]))
	assert_eq(b.current_screen_id(), SkeletonScreen.JOURNEY)
	(b.current_screen().get_node("%Continue") as Button).pressed.emit()
	# 声明出口：清河镇→竹林道（在恢复的游标 C_A 处掷骰）
	# Cursor C_A yields no ambush; the historical square consumer stays on World.
	# The modern owned Bamboo field and its pending RT return have separate bridge coverage.
	assert_eq(b.current_screen_id(), SkeletonScreen.WORLD,
		"historical square resume keeps its no-ambush World consumer at cursor C_A")
	assert_true(b.current_screen() is SkeletonWorldScreen)
	assert_eq(int(b.game_state()["battles_fought"]), 1,
		"未再触发战斗，battles_fought 仍为 1（删游标存/取→误触发→2，红）")
	assert_eq(String(b.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "第三步已落位竹林道")


# ---------- 12) CL7b：追捕 move → 路由到 battle 屏 → 回世界（犯罪接入的动态阶段端到端） ----------

## 高通缉（kill_on_sight）+ 到达 tile 高 law_heat 的 GameState：到达后 roll_pursuit 掷 crime 流必触发追捕。
func _high_wanted_state() -> Dictionary:
	var s := SkeletonGameState.new_hex_game()
	s["wanted"] = {
		"wanted_points": 800, "wanted_tier": "kill_on_sight", "bounty": 2000,
		"heat_by_faction": {}, "crimes": [], "last_crime_day": 0,
	}
	var tiles: Dictionary = (s["world"] as Dictionary)["tiles"]
	(tiles["tile.qinghe.bamboo_road"] as Dictionary)["law_heat"] = 10000
	return s


## **CL7b 验收（GUT 版）**：高通缉 + 到达 tile 高 law_heat → 世界移动到达后 ClLawSim.roll_pursuit（Main 世界 rng
## seed 1，crime 首 roll 7496 ≤ chance 9800）触发追捕 → 追捕优先覆盖出行遭遇 → 自动进战斗屏（装配天罗地网追捕
## 遭遇：6 敌 = 3 主 + 3 增援）→ 进入即定推进 → 按「返回」回世界屏。也是 use-after-free 回归门（按钮回调里换屏）。
func test_pursuit_move_routes_to_battle_then_back_to_world() -> void:
	var main := _boot()
	main._on_world_requested()   # 备好 new_game state（_world_rng=null，惰性首用据存档游标重建）
	main._state = _high_wanted_state()   # 注入高通缉 + 到达 tile 高 law_heat（覆盖世界屏当前展示的 new_game）
	# 清河镇→竹林道：Main 世界 rng seed 1，crime 首 roll 7496 ≤ chance(9800) → 追捕触发（覆盖竹林道埋伏）→ 进战斗屏。
	_press_neighbor(main, "tile.qinghe.bamboo_road")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "追捕触发应自动进战斗屏")
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "战斗前世界已落位竹林道")
	assert_eq(int(main.game_state()["battles_fought"]), 1, "追捕战进入即定，已计一场")
	# 装配的应是天罗地网追捕遭遇（6 敌），非兜底退回的 duel_rival（1 敌）——锁住「追捕 enc 真被路由装配」这条集成缝
	# （同 test_move_to_ambush_routes...的敌方方块数判据；退回 duel_rival 时上面断言仍全绿，锁不住缝）。
	assert_eq((main.current_screen().get_node("%EnemyCol") as Container).get_child_count(), 6,
		"战斗屏结算的应是装配的天罗地网追捕（1v6：3 主 + 3 增援），非兜底退回的 duel_rival（1v1）")
	# 让战斗屏 _ready 的 await（布局帧）落地后再按「返回」（同换屏纪律）。
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "追捕战打完按「返回」应回世界屏")
	var here := main.current_screen().get_node("%HereLabel") as Label
	assert_true(here.text.contains("竹林道"), "回到世界屏应显示所在为竹林道")


# ---------- 12b) 追捕战斗结算回写：打完追捕战按胜负回写 wanted/law_heat（追捕有后果） ----------

## **追捕回写（直调隔离）**：模拟 move_to 已落位追捕 tile（player_tile=竹林道、law_heat 10000、kill_on_sight
## 800），直调 _enter_world_battle 打天罗地网追捕（seed=1 探针实测 result="lose" 被擒）→ 回写：wanted_points
## -PURSUIT_CAPTURE_WANTED_CLEAR(100)=700、tier 降档 kill_on_sight→notorious、所在 tile law_heat
## -PURSUIT_CAPTURE_HEAT_RELIEF(3000)=7000。常量经符号引用（retune provisional 不破断言）。
## **变异钉**：去掉追捕检测 / 回写不施加 / result 读错字段（空 result → resolve_pursuit 返 []）→ 下列断言转红。
func test_pursuit_battle_capture_writes_back_wanted_and_heat() -> void:
	var main := _boot()
	main._on_world_requested()   # 备好 state（_ready 已载 crime_defs）
	var s := _high_wanted_state()                     # kill_on_sight 800/bounty 2000，竹林道 law_heat 10000，next_seed 1
	s["player_tile"] = "tile.qinghe.bamboo_road"      # 模拟 move_to 已落位到追捕发生的 tile
	main._state = s
	const BAMBOO := "tile.qinghe.bamboo_road"
	var heat_before := int((((main._state["world"] as Dictionary)["tiles"] as Dictionary)[BAMBOO] as Dictionary)["law_heat"])
	assert_eq(heat_before, 10000, "前提：追捕 tile law_heat 10000")

	main._enter_world_battle("enc.qinghe.six_doors_pursuit_dragnet")       # seed=1 → 实测 result "lose"（被擒）
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "追捕遭遇装配成功 → 进战斗屏")
	var wanted: Dictionary = main.game_state()["wanted"]
	assert_eq(int(wanted["wanted_points"]), 800 - ClLawSim.PURSUIT_CAPTURE_WANTED_CLEAR, "被擒 → wanted_points 800-100=700")
	assert_eq(String(wanted["wanted_tier"]), "notorious", "700 降档 kill_on_sight→notorious（回写同批重算 tier）")
	var heat_after := int((((main.game_state()["world"] as Dictionary)["tiles"] as Dictionary)[BAMBOO] as Dictionary)["law_heat"])
	assert_eq(heat_after, heat_before - ClLawSim.PURSUIT_CAPTURE_HEAT_RELIEF, "被擒 → 追捕 tile law_heat 10000-3000=7000")
	assert_true(main.has_save(), "回写随进度落盘（回写在 _persist 前）")
	await get_tree().process_frame   # 战斗屏 _ready 布局帧落地（同换屏纪律，压孤儿）


## **回写经 move→追捕路由端到端**：高通缉 + 到达 tile 高 law_heat → 世界移动到达触发追捕 → 自动进战斗屏
## → Main 上前 resolve（seed=1 lose）回写。断言 wanted 按 lose 回写（2 天内 wanted 不衰减，grace 10 天，故
## 700 稳）。law_heat 经 WorldTick 衰减 + 回写(-3000) → ≤7000（松断言，不耦合衰减常量）。
func test_pursuit_via_move_writes_back_wanted() -> void:
	var main := _boot()
	main._on_world_requested()
	main._state = _high_wanted_state()   # 清河镇，kill_on_sight 800，竹林道 law_heat 10000，next_seed 1
	_press_neighbor(main, "tile.qinghe.bamboo_road")        # 清河镇→竹林道：crime 首 roll 7496 ≤ chance 9800 → 追捕触发 → 进战斗屏
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：追捕触发进战斗屏")
	var wanted: Dictionary = main.game_state()["wanted"]
	assert_eq(int(wanted["wanted_points"]), 800 - ClLawSim.PURSUIT_CAPTURE_WANTED_CLEAR,
		"经 move→追捕路由：被擒回写 wanted_points 800-100=700")
	assert_eq(String(wanted["wanted_tier"]), "notorious", "700 降档 kill_on_sight→notorious")
	var heat_after := int((((main.game_state()["world"] as Dictionary)["tiles"] as Dictionary)["tile.qinghe.bamboo_road"] as Dictionary)["law_heat"])
	assert_true(heat_after <= 10000 - ClLawSim.PURSUIT_CAPTURE_HEAT_RELIEF,
		"追捕 tile law_heat 经衰减 + 被擒回写(-3000) → ≤7000")
	await get_tree().process_frame


## **flee 模式装配（CL5b flee 修复的变异钉）**：追捕遭遇的玩家用 breakout 脱离 loadout（`PURSUIT_PLAYER_LOADOUT`），
## 非 GameState 常态 kill loadout（`PLAYER_LOADOUT`）——追捕=走脱离（encircle/escape）而非硬拼，stats 保留当下值。
## **变异钉**：flee 修复被回退（追捕装配用回 kill loadout / PURSUIT_PLAYER_LOADOUT 改回 PLAYER_LOADOUT）→ 断言转红
## （运行时 kill stance 不产 escape → 玩家又必被擒）。
func test_pursuit_assembles_breakout_flee_loadout() -> void:
	assert_ne(SkeletonMain.PURSUIT_PLAYER_LOADOUT, SkeletonGameState.PLAYER_LOADOUT,
		"flee loadout 须区别于常态 kill loadout（否则 flee 修复无效）")
	var player := {"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(), "loadout_id": SkeletonGameState.PLAYER_LOADOUT}
	var pursued := SkeletonMain._pursuit_player(player)
	assert_eq(String(pursued["loadout_id"]), SkeletonMain.PURSUIT_PLAYER_LOADOUT, "追捕装配换 breakout 脱离 loadout")
	assert_eq(int((pursued["stats"] as Dictionary)["hp"]), int((player["stats"] as Dictionary)["hp"]),
		"flee 模式保留玩家当下 stats（血量不变）")
	# 端到端：flee player 喂 build_setup → 装配出的玩家单位挂 breakout flee loadout（证 flee player 流进真实追捕装配链）。
	var setup := SkeletonWorldEncounter.build_setup("enc.qinghe.six_doors_pursuit", pursued)
	assert_not_null(setup, "追捕遭遇 + flee player → 可装配 setup")
	var ploadout := ""
	for u in setup.units:
		if String((u as Dictionary)["side"]) == "player":
			ploadout = String((u as Dictionary)["loadout_id"])
	assert_eq(ploadout, SkeletonMain.PURSUIT_PLAYER_LOADOUT, "追捕 setup 玩家单位挂 breakout flee loadout（非默认 kill）")


## **罪案实例 ID 生成用 max+1 非 size+1（codex#3 finding 1 修）**：is_valid 只验 crime#NNNNNN 格式、不验唯一/
## 连续，坏档（空洞/重复）+ size+1 会撞既有 ID。max+1 恒大于任何既有编号 → 唯一。台账满（>999999）→ ""（调用方停）。
## **变异钉**：改回 size+1 → 空洞档的 assert 转红（撞既有 ID）。
func test_next_crime_instance_id_uses_max_plus_one() -> void:
	assert_eq(SkeletonMain._next_crime_instance_id([]), "crime#000001", "空台账 → 首案 crime#000001")
	assert_eq(SkeletonMain._next_crime_instance_id(["crime#000001", "crime#000002"]), "crime#000003", "连续台账 → max+1")
	# 空洞档：size+1==2 会撞既有 crime#000002；max+1==3 才唯一。
	assert_eq(SkeletonMain._next_crime_instance_id(["crime#000002"]), "crime#000003",
		"空洞台账 max+1（size+1 会撞既有 crime#000002）")
	assert_eq(SkeletonMain._next_crime_instance_id(["crime#000001", "crime#000003"]), "crime#000004",
		"非连续台账取 max(3)+1，不撞既有 crime#000003")
	# 台账满：max 999999 → next 1000000 > 六位上限 → ""（调用方停在原状态、不生成 7 位被格式门拒的 ID）。
	assert_eq(SkeletonMain._next_crime_instance_id(["crime#999999"]), "", "台账满 → 空串（调用方 fail-loud 停）")


## **回归：非追捕战斗（出行遭遇 bamboo_ambush）不回写 wanted/law_heat（现有行为不变）**。高通缉状态下打
## 一场非追捕战斗，wanted 与所在 tile law_heat 全程不变——追捕检测只对 TIER_PURSUIT_ENC 生效。
## **变异钉**：若把回写误加到所有世界战斗（去掉 TIER_PURSUIT_ENC 门）→ wanted 断言转红。
func test_non_pursuit_battle_does_not_write_back_wanted() -> void:
	var main := _boot()
	main._on_world_requested()
	var s := _high_wanted_state()
	s["player_tile"] = "tile.qinghe.bamboo_road"
	main._state = s
	const BAMBOO := "tile.qinghe.bamboo_road"
	var wanted_before: Dictionary = (main._state["wanted"] as Dictionary).duplicate(true)
	var heat_before := int((((main._state["world"] as Dictionary)["tiles"] as Dictionary)[BAMBOO] as Dictionary)["law_heat"])

	main._enter_world_battle("enc.qinghe.bamboo_ambush")   # 出行遭遇（非 TIER_PURSUIT_ENC）→ 打完不回写
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "出行遭遇装配成功 → 进战斗屏")
	assert_eq(main.game_state()["wanted"], wanted_before, "非追捕战斗不回写 wanted（现有行为不变）")
	var heat_after := int((((main.game_state()["world"] as Dictionary)["tiles"] as Dictionary)[BAMBOO] as Dictionary)["law_heat"])
	assert_eq(heat_after, heat_before, "非追捕战斗不回写 law_heat")
	await get_tree().process_frame


# ---------- 13) 玩家犯案入口：世界屏「作恶」→ 犯案 → wanted/law_heat 升 → 通缉面板更新 ----------

## 在世界屏「作恶」区里按显示名子串找到对应罪行按钮并按下（同 _press_neighbor 手法）。
func _press_crime(main: SkeletonMain, name_substr: String) -> void:
	var box := main.current_screen().get_node("%CrimeBox") as VBoxContainer
	for child in box.get_children():
		if child is Button and (child as Button).text.contains(name_substr):
			(child as Button).pressed.emit()
			return
	assert_true(false, "作恶区里未找到含「%s」的罪行按钮" % [name_substr])


## 世界屏「作恶」区列出全部 6 种罪行（crime_defs 经 context 下推 → 每罪一按钮）。
func test_world_screen_lists_crime_buttons() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var box := main.current_screen().get_node("%CrimeBox") as VBoxContainer
	assert_eq(box.get_child_count(), 6, "作恶区应列出全部 6 种罪行按钮（crime_defs 经 context 下推）")


## **玩家犯案入口端到端**：世界屏（出生 tile 清河镇）按「盗窃」→ ClCrimeLedger.commit → Reducer.apply →
## wanted_points 升 theft.wanted_delta(10)、出生 tile law_heat 升 theft.law_heat_delta(300, 4000→4300)、
## crimes 台账 +1（crime#000001）、bounty 重算(20)、tier 仍 clean（10 < suspect 阈值 30）。犯案**不推进日**
## （仍 day 0）、**不掷 RNG**。犯案后仍在世界屏、已存盘、通缉面板文案更新。也是 use-after-free 回归门
## （按钮回调里换屏，见 test_new_game_button_routes_to_battle 注释）。
func test_crime_raises_wanted_and_law_heat() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()   # recognized historical panel consumer, born in Qinghe
	var saved_before := _remote_intent_slot_bytes()
	var tiles_before: Dictionary = (main.game_state()["world"] as Dictionary)["tiles"]
	var before_heat := int((tiles_before["tile.qinghe.town"] as Dictionary).get("law_heat", 0))
	_press_crime(main, "盗窃")

	var st := main.game_state()
	var wanted: Dictionary = st["wanted"]
	assert_eq(int(wanted["wanted_points"]), 10, "盗窃 wanted_delta=10 → wanted_points 升到 10")
	assert_eq(String(wanted["wanted_tier"]), "clean", "10 < suspect 阈值(30) → tier 仍 clean")
	assert_eq(int(wanted["bounty"]), 20, "盗窃 bounty_delta=20 → bounty 重算为 20")
	assert_eq((wanted["crimes"] as Array).size(), 1, "crimes 台账 +1")
	assert_eq(String((wanted["crimes"] as Array)[0]), "crime#000001", "首案 instance_id = crime#000001（crimes.size()+1）")
	var after_heat := int((((st["world"] as Dictionary)["tiles"] as Dictionary)["tile.qinghe.town"] as Dictionary).get("law_heat", 0))
	assert_eq(after_heat, before_heat + 300, "出生 tile law_heat 升 theft.law_heat_delta(300)")
	assert_eq(int(st["current_day"]), 0, "犯案不推进日（仍是当前日 0）")
	assert_true(main.has_save(), "犯案后应已存盘（同 move 后存盘）")
	assert_ne(_remote_intent_slot_bytes(), saved_before, "crime must commit a new durable image")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), st)
	assert_eq(main.get("_last_saved_state"), st, "Main CAS image follows the durable crime commit")
	# 犯案后仍在世界屏（就地重建），通缉面板文案已更新（罪值升到 10）。
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "犯案后仍在世界屏")
	var wanted_label := main.current_screen().get_node("%WantedLabel") as Label
	assert_true(wanted_label.text.contains("罪值 10"), "通缉面板文案应反映升后罪值（10）")


## 连犯两案：instance_id 单调递增（crime#000001 → crime#000002）、wanted_points 累加（斗殴 30 → 累计 40，
## 跨过 suspect 阈值 30 → tier 升 suspect）。证 crimes.size()+1 生成的 instance_id 随台账增长唯一。
func test_two_crimes_accumulate_and_id_increments() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_press_crime(main, "盗窃")        # +10 → 10
	_press_crime(main, "斗殴")        # +30 → 40（跨 suspect 阈值 30）
	var wanted: Dictionary = main.game_state()["wanted"]
	assert_eq(int(wanted["wanted_points"]), 40, "盗窃(10)+斗殴(30) 累加 = 40")
	assert_eq(String(wanted["wanted_tier"]), "suspect", "40 ≥ suspect 阈值(30) → tier 升 suspect")
	var crimes: Array = wanted["crimes"]
	assert_eq(crimes.size(), 2, "两案台账")
	assert_eq(String(crimes[1]), "crime#000002", "第二案 instance_id 递增到 crime#000002")


## **犯案失败不崩**（commit null → push_error + 停在原状态，最小首拍）：未知 crime_id（不在 crime_defs）
## → event 构造合法（crime.* 格式过）但 commit 查表 fail-loud 返 null → _on_crime_requested 停在原状态。
func test_crime_with_unknown_id_fails_loud_and_keeps_state() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_crime_requested("crime.does_not_exist")
	assert_push_error("不在 crime_defs")   # ClCrimeLedger.commit 自己的 fail-loud
	assert_push_error("commit 失败")        # SkeletonMain._on_crime_requested 外层归因
	assert_eq(StateHash.of(main.game_state()), before, "犯案失败停在原状态，不改 state（不吞不编不崩）")


## Main 接了世界屏的 crime_requested（补全 _connect 的信号词汇），换屏时也断开（防幽灵犯案）。
func test_main_wires_and_disconnects_crime_requested() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.crime_requested.is_connected(main._on_crime_requested), "Main 未接 crime_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.crime_requested.is_connected(main._on_crime_requested), "换屏后旧世界屏 crime_requested 未断开")


# ---------- 14) L9a：世界屏「就地搜刮」→ 掉落进背包 → 存盘（loot 接到玩家面前的端到端） ----------
#
# **不硬编码具体掉落物 id / 掉率**：seed 掉表内容仍在演进（L7 会改候选与权重）。凡涉及件数的断言一律
# 由**被测那张表自己**算出（roll_count + guaranteed），凡涉及文案的断言一律经 SkeletonBattleLog 的 const
# 符号引用 —— 内容一动也不会假红。

## 背包件数总和（结构性口径，与是哪几件无关）。
func _owned_total(main: SkeletonMain) -> int:
	var owned: Dictionary = (main.game_state().get("inventory", {}) as Dictionary).get("owned", {})
	var total: int = 0
	for iid in owned:
		total += int(owned[iid])
	return total


## 当前所在 tile 搜刮一次应得的件数 = 该 tile 掉表的 `roll_count + guaranteed.size()`（entries 空则只发保底）。
## 从**内容本身**算出来，不写死数字。
func _expected_drop_count(main: SkeletonMain) -> int:
	var st := main.game_state()
	var table_id := SkeletonGameState.tile_loot_table_id(st, String(st["player_tile"]))
	assert_ne(table_id, "", "前提：当前 tile 挂了掉表")
	var tables := SkeletonGameState.load_loot_tables()
	assert_true(tables.has(table_id), "前提：掉表 '%s' 在 loot 目录里" % [table_id])
	var t: LtLootTableDef = tables[table_id]
	var picks: int = t.roll_count if not t.entries.is_empty() else 0
	return picks + t.guaranteed.size()


## 世界屏搜刮面板：新游戏在清河镇（挂 loot_tables）→ 行囊 0 件、状态「此地可搜」、按钮可按、
## 上次所得那行不显示（不是搜刮回来的）。
func test_world_screen_shows_scavenge_panel() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var world := main.current_screen()
	var loot_label := world.get_node("%LootLabel") as Label
	# **V-1b 起「此地可搜」那一档带一个数**（此刻搜下去要隔几天才能再来），故期望值要拿同一份模板 +
	# **`SkeletonGameState` 算出来的那个数**拼 —— 不是写死一句话（写死了内容一改就骗人）。
	assert_true(loot_label.text.contains(String(SkeletonBattleLog.UI["scavenge_ready"]) % [
			SkeletonGameState.scavenge_cooldown_days(int(main.game_state()["current_day"]))]),
		"出生 tile 挂了掉表且冷却已过 → 应显示「此地可搜（搜过之后须隔 N 天）」，得到 '%s'" % [loot_label.text])
	assert_false((world.get_node("%Scavenge") as Button).disabled, "可搜时按钮不该禁用（假按钮纪律的反面：能按的必须能按）")
	assert_false((world.get_node("%LootFound") as Label).visible, "没搜过 → 不显示「搜得」回执行")
	assert_eq(_owned_total(main), 0, "新游戏行囊是空的")
	var resources := (world.get_node("%HudResources") as Label).text
	assert_true(resources.contains("货资 0"), "新游戏货资余额须显式为 0，得到 '%s'" % [resources])
	assert_true(resources.contains("余材 80"), "清河镇当前资源池 30+50 的状态须可见，得到 '%s'" % [resources])


## **L9a 端到端验收**：世界屏按「就地搜刮」→ 信号 → Main → `LtLootSystem.roll`（loot 流）→
## `LtLootLedger.grant` → `Reducer.apply` → `_persist` → 重建世界屏。
## 断言：背包件数按该 tile 掉表应得的件数增加（且严格变多）· 台账记下今日 · 已写盘 · 仍在世界屏 ·
## 面板改口「今日已搜过」且按钮禁用 · 「搜得」回执行出现。
## 也是 use-after-free 回归门（按钮回调里换屏，见 test_new_game_button_routes_to_battle 注释）。
func test_scavenge_button_grants_loot_and_persists() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var saved_before := _remote_intent_slot_bytes()
	var expected := _expected_drop_count(main)
	var before := _owned_total(main)
	(main.current_screen().get_node("%Scavenge") as Button).pressed.emit()

	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "搜刮后仍在世界屏（就地重建）")
	assert_eq(_owned_total(main), before + expected, "搜刮后 owned 计数总和按该 tile 掉表应得件数增加")
	assert_gt(_owned_total(main), before, "搜刮后背包必须真的变多")
	var st := main.game_state()
	assert_eq(SkeletonGameState.commodity_total(st), 2, "清河镇两种正数资源各沉淀 1 份货资")
	assert_eq(int((st["scavenged"] as Dictionary)[String(st["player_tile"])]), int(st["current_day"]),
		"当前 tile 记进今日搜刮台账（冷却：每 tile 每天一次）")
	assert_true(SkeletonGameState.is_valid(st), "搜刮后仍是合法 GameState")
	assert_true(main.has_save(), "搜刮进度应已写盘（同 move/犯案后存盘的纪律）")
	assert_ne(_remote_intent_slot_bytes(), saved_before, "scavenge must commit a new durable image")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), st)
	assert_eq(main.get("_last_saved_state"), st, "Main CAS image follows the durable scavenge commit")

	var world := main.current_screen()
	var loot_label := world.get_node("%LootLabel") as Label
	# **V-1b：改口那一句现在带着「第几天可再搜」**，而那个日子由 `scavenge_ready_day` 算
	# （屏与 `can_scavenge` 同源，故印出来的期限与按钮 disabled 与否不可能各说各话）。
	assert_true(loot_label.text.contains(String(SkeletonBattleLog.UI["scavenge_done"]) % [
			SkeletonGameState.scavenge_ready_day(st, String(st["player_tile"]))]),
		"搜过之后面板应改口「此地已搜过（第 N 天可再搜）」，得到 '%s'" % [loot_label.text])
	assert_true((world.get_node("%Scavenge") as Button).disabled, "冷却中 → 按钮禁用（不给按了没反应的假按钮）")
	var found := world.get_node("%LootFound") as Label
	assert_true(found.visible, "搜刮回来应显示「搜得」回执行")
	assert_true(found.text.contains(String(SkeletonBattleLog.UI["loot_found"]).split("%")[0]),
		"回执行应用 const 表的「搜得：」模板，得到 '%s'" % [found.text])
	assert_true(found.text.contains(String(SkeletonBattleLog.UI["commodity_found"]) % [2]),
		"同一次回执须诚实列出本次取得的货资份数，得到 '%s'" % [found.text])
	_assert_resource_only_tile_scavenges_commodities_end_to_end()


## M3 玩家可达出口：乱葬岗没有 loot table，但有两种正数 resource_pools；同一颗既有按钮须完成
## resource-only 转移、存盘和中文聚合回执，且不能编造 item 或推进 loot RNG。
func _assert_resource_only_tile_scavenges_commodities_end_to_end() -> void:
	# The parent assertion has just persisted a town scavenge.  Start this second
	# scenario from a genuinely fresh save so its precondition remains
	# resource-only (no carried commodities and no pre-existing loot cursor).
	_wipe_test_saves()
	var main := _boot_legacy_world()
	main._on_world_requested()
	main.game_state()["player_tile"] = "tile.qinghe.mass_grave"
	main._goto_world()
	var before_items: int = _owned_total(main)
	var before_resources: int = SkeletonGameState.scavenge_resource_total(main.game_state(), "tile.qinghe.mass_grave")
	var button := main.current_screen().get_node("%Scavenge") as Button
	assert_false(button.disabled, "无掉表但有资源的格仍是可搜 source")
	button.pressed.emit()
	assert_eq(_owned_total(main), before_items, "resource-only 不得编 item")
	assert_eq(SkeletonGameState.commodity_total(main.game_state()), 2, "两种资源各取一份")
	assert_eq(SkeletonGameState.scavenge_resource_total(main.game_state(), "tile.qinghe.mass_grave"),
		before_resources - 2, "资源池与货资逐腿同批落账")
	assert_false((main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary).has(LtLootSystem.STREAM_NAME),
		"resource-only 不得实例化 loot 流")
	var found := main.current_screen().get_node("%LootFound") as Label
	assert_true(found.visible and found.text.contains(String(SkeletonBattleLog.UI["commodity_found"]) % [2]),
		"resource-only 也须给一份真实回执，得到 '%s'" % [found.text])
	assert_true(main.has_save(), "资源转移与冷却台账须持久化")


## **冷却的第二道闸（Main/GameState 侧，不只是禁用按钮）**：同一天再发一次 scavenge_requested（信号可绕过
## disabled）→ state 逐位不变、背包不进货、不崩。**变异可捕获**：删 `SkeletonGameState.scavenge` 的
## can_scavenge 闸 → 第二次也进货 → 本测试红（无限刷回归门）。
func test_second_scavenge_in_same_day_changes_nothing() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	(main.current_screen().get_node("%Scavenge") as Button).pressed.emit()
	var after_first := StateHash.of(main.game_state())
	var total_first := _owned_total(main)

	main.current_screen().scavenge_requested.emit()   # 绕过 disabled 直发信号
	assert_eq(StateHash.of(main.game_state()), after_first, "同日二次搜刮不得改变 state（冷却在结算侧也拦得住）")
	assert_eq(_owned_total(main), total_first, "同日二次搜刮不进货")
	assert_false((main.current_screen().get_node("%LootFound") as Label).visible,
		"committed=false 的冷却绕过不得被伪装成一次『一无所获』回执")


## 走一步世界（推进天数）后同一 tile 重新可搜 —— 冷却是「每天一次」，不是「永久锁死」。
## 竹林道→清河镇（town encounter_tables 空，确定性无遭遇），清河镇在第 0 天搜过、此刻已是第 4 天。
func test_scavenge_unlocks_again_after_travelling() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	(main.current_screen().get_node("%Scavenge") as Button).pressed.emit()   # 第 0 天搜清河镇
	var total_after_first := _owned_total(main)
	assert_eq(int(main.game_state()["current_day"]), 0, "前提：搜刮不推进日")
	# **D-13**：走出去再走回来共两步 + 回来还要再搜一次，故那场埋伏必须是活着走出来的那个 seed
	# （力竭之后出行与搜刮都被挡）。
	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED

	_press_neighbor(main, "tile.qinghe.bamboo_road")            # 清河镇→竹林道（触发埋伏进战斗，天数 +2）
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	_press_neighbor(main, "tile.qinghe.town")            # 竹林道→清河镇（空 encounter_tables，确定性不打）
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "前提：回清河镇不触发战斗并进入镇屏")
	assert_gt(int(main.game_state()["current_day"]), 0, "前提：出行推进了天数")
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_update_actions")
	var scavenge := town.get("_scavenge") as Button
	assert_true(scavenge.visible and not scavenge.disabled, "隔天回到清河镇市场应重新可搜")
	scavenge.pressed.emit()
	assert_gt(_owned_total(main), total_after_first, "隔天再搜同一 tile 应再次进货（冷却按天解锁）")


## Main 接了世界屏的 scavenge_requested，换屏时也断开（防幽灵搜刮 —— 只连不断 = 旧屏帧尾前仍能触发结算）。
func test_main_wires_and_disconnects_scavenge_requested() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.scavenge_requested.is_connected(main._on_scavenge_requested), "Main 未接 scavenge_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.scavenge_requested.is_connected(main._on_scavenge_requested), "换屏后旧世界屏 scavenge_requested 未断开")


## 搜刮进度跨实例存活（同 WT7c 世界进度的冷启动近似）：搜完杀实例 → 新实例按「世界」读档 → 背包件数与
## 「今日已搜」台账都恢复（走 _peek_save 注入的状态层迁移器路径）。
func test_scavenged_loot_persists_across_instances() -> void:
	var a := _boot_legacy_world()
	(a.current_screen().get_node("%Scavenge") as Button).pressed.emit()
	var total := _owned_total(a)
	var commodities: int = SkeletonGameState.commodity_total(a.game_state())
	var resources: int = SkeletonGameState.scavenge_resource_total(a.game_state(), SkeletonGameState.WORLD_START_TILE)
	assert_gt(total, 0, "前提：已搜到东西")
	assert_gt(commodities, 0, "前提：已沉淀货资")
	var committed := a.game_state().duplicate(true)
	var saved_before := _remote_intent_slot_bytes()
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()
	assert_eq(b.game_state(), committed, "historical consumer resumes the exact committed image")
	assert_eq(_remote_intent_slot_bytes(), saved_before, "fixture adoption cannot rewrite primary or backup slots")
	assert_eq(_owned_total(b), total, "重启后背包件数应恢复")
	assert_eq(SkeletonGameState.commodity_total(b.game_state()), commodities, "重启后货资余额应恢复")
	assert_eq(SkeletonGameState.scavenge_resource_total(b.game_state(), SkeletonGameState.WORLD_START_TILE), resources,
		"重启后被 drain 的当前格资源池应恢复")
	assert_true((b.current_screen().get_node("%Scavenge") as Button).disabled, "重启后「今日已搜」台账也应恢复（按钮仍禁用）")


# ---------- 15) S0 的另一半：老存档经消费层注册的迁移器重新可载（集成版） ----------

## **老档不再作废（集成端到端）**：一份 v1 戳的 W0-c genesis 三键档（`schema_version`/`battles_fought`/
## `next_seed`——WT7a/WT7b/游标/CL7a/L9a 五次叠加的子树全缺）落在存档目录里 → 启动时 `_peek_save` 经
## `SkeletonGameState.save_state_migrations()` 补齐 →「继续」出现且真能读进去接着打，**进度不被冲掉**。
## 对比 `test_playerless_save_is_unreadable_and_hidden_world_or_direct_new_preserve_it`：
## 当前版本的缺 player 档不经旧版补缺迁移，仍是不可读的占用存档；不能编造其缺失事实。
## **变异可捕获**：把 `_peek_save` 的 `load_latest` 改回不传迁移器 → v1 档补不齐 → 「继续」消失 → 本测试红。
func test_v1_genesis_save_is_migrated_and_continuable() -> void:
	var genesis := {"schema_version": 1, "battles_fought": 3, "next_seed": 4}   # commit 1c38c5c 的真实形状
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(TEST_SAVE_DIR))
	assert_true(SaveManager.save(TEST_SAVE_DIR, genesis, 1), "v1 戳的历史档能过 core 存盘")
	var genesis_hash := StateHash.of(genesis)
	var genesis_slots := _remote_intent_slot_bytes()
	var genesis_envelope: Dictionary = SaveManager.read_envelope(TEST_SAVE_DIR.path_join("save.json"))
	assert_eq(genesis_envelope["save_version"], 1)
	assert_eq(genesis_envelope["state"], genesis)
	assert_eq(genesis_envelope["state_hash"], genesis_hash)

	var main := _boot()
	assert_true(main.has_save(), "v1 老档经迁移器补齐后应算「有档」（S0 之前它是被当无档丢弃的）")
	var legacy_loaded := main._peek_save()
	var migrated_hash := StateHash.of(legacy_loaded)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), legacy_loaded)
	assert_eq(StateHash.of(genesis), genesis_hash, "consumer migration preserves the original v1 input")
	assert_eq(_remote_intent_slot_bytes(), genesis_slots, "migration reads preserve the actual v1 envelope bytes")
	assert_eq((legacy_loaded["world"]["tiles"] as Dictionary).size(), 7,
		"envelope migrations retain the historical world before the separate expansion transaction")
	var expansion_v: Variant = SkeletonGameState.plan_qinghe_hex_expansion(legacy_loaded)
	assert_true(expansion_v is Dictionary)
	if not expansion_v is Dictionary:
		return
	var expanded: Dictionary = (expansion_v as Dictionary)["candidate_state"]
	var civil_upgrade: Dictionary = SkeletonGameState.plan_upgrade_civil_life(expanded)
	assert_true(bool(civil_upgrade.get("ok", false)), String(civil_upgrade.get("diagnostic", "")))
	if not bool(civil_upgrade.get("ok", false)):
		return
	var four_life: Dictionary = civil_upgrade["candidate_state"]
	var roster_plan := SkeletonGameState.plan_expand_civil_roster(four_life, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), str(roster_plan.get("diagnostic", "")))
	if not roster_plan.get("ok", false): return
	assert_eq(roster_plan["pre_state_hash"], StateHash.of(four_life))
	var expected: Dictionary = roster_plan["candidate_state"]
	assert_eq(StateHash.of(legacy_loaded), migrated_hash, "adoption planning preserves the complete migrated source")
	assert_eq(_remote_intent_slot_bytes(), genesis_slots, "all adoption planning remains detached from storage")
	var menu := main.current_screen()
	assert_true((menu.get_node("%Continue") as Button).visible, "「继续」应出现")
	(menu.get_node("%Continue") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "继续应能加载 v1 老档并回到清河镇")
	assert_eq(int(main.game_state()["battles_fought"]), 3, "继续不得自动推进老档战绩")
	assert_eq(main.game_state()["inventory"], LtInventory.new_empty(), "补上的是空背包")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "补齐后的 state 须合法")
	assert_eq(main.game_state(), expected,
		"Continue publishes exact hex, four-life and eight-roster plans after successful v1 migration")
	assert_eq(main._peek_save(), expected, "all source adoptions are committed before ordinary play resumes")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), expected)
	assert_eq(StateHash.of(genesis), genesis_hash, "live adoption never mutates the original v1 input")
	var migrated := main.game_state().duplicate(true)
	var crime_ids: Array = main._crime_defs.keys()
	crime_ids.sort()
	assert_false(crime_ids.is_empty(), "a migrated world must retain the authored crime catalog")
	if crime_ids.is_empty():
		return
	main._on_crime_requested(String(crime_ids[0]))
	assert_eq((main.game_state()["wanted"]["crimes"] as Array).size(), 1,
		"ordinary CAS must compare the separately expanded/civil committed image before writing a crime")
	assert_eq(int(main.game_state()["battles_fought"]), 3)
	assert_eq(int(main.game_state()["next_seed"]), 4)
	assert_ne(StateHash.of(main.game_state()), StateHash.of(migrated))
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), main.game_state())


# ---------- 16) L9b：世界屏行装面板 → 装备/卸下 → Reducer → 存盘（loot 真的改变战斗） ----------
#
# **不硬编码任何 item id**：被测物品从**物品目录里按结构挑**（第一件可装备的 / 第一件能加 attack 的，
# 均按 id 字典序取，确定性），断言写成结构性的（「该槽记下的正是这件」「attack 比未装备时高」）——
# 另一 session 的 L7 改内容数值也不会假红。
# **owned 用直写布置**（`_arrange_owned`）：让测试不依赖「某张掉表恰好会掉出一件可装备物品」这个内容前提；
# 被测的**动作**（装备/卸下）仍走完整的 按钮 → 信号 → `LtLootLedger` → `Reducer.apply` → `_persist` 链。


## 物品目录里第一件可装备的（按 id 字典序）。consumable/manual 装不了，跳过。
func _first_equippable() -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			return d
	return null


## 物品目录里第一件「装上会抬 attack」的可装备物品（按 id 字典序）——用于「装备真的改变战斗」那条端到端。
func _first_attack_item() -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if LtItemDef.EQUIPPABLE_TYPES.has(d.item_type) and int(d.stat_mods.get("attack", 0)) > 0:
			return d
	return null


## 测试**布置**：把一件物品塞进当前 state 的 owned（`game_state()` 返回的是 Main 持有的那份 dict 本体）。
## 这是 arrange 不是 act —— 绕开「先搜到这件东西」的内容依赖，被测行为（装备）仍全程走 reducer。
func _arrange_owned(main: SkeletonMain, item_id: String) -> void:
	((main.game_state()["inventory"] as Dictionary)["owned"] as Dictionary)[item_id] = 1


## 重建世界屏（Main 会重算行装两表）——`world_requested` 是屏基类已有的信号，Main 已接。
func _refresh_world(main: SkeletonMain) -> void:
	main.current_screen().world_requested.emit()


## 在 %EquipBox 里按下第一个 text 以 prefix 打头的按钮；找不到 → 断言失败。
func _press_equip_box_button(main: SkeletonMain, prefix: String) -> void:
	var box := main.current_screen().get_node("%EquipBox") as VBoxContainer
	for child in box.get_children():
		if child is Button and (child as Button).text.begins_with(prefix):
			(child as Button).pressed.emit()
			return
	assert_true(false, "行装区里未找到以「%s」打头的按钮" % [prefix])


## 文案模板的字面前缀（`"配上 %s（%s）"` → `"配上 "`）——按 const 表取，不在测试里内联中文。
func _text_prefix(key: String) -> String:
	return String(SkeletonBattleLog.UI[key]).split("%")[0]


## Main 下推给战斗屏的那份 setup 里，玩家单位的某维属性。
func _pushed_setup_stat(main: SkeletonMain, key: String) -> int:
	var sd: Dictionary = (main.current_screen() as SkeletonBattleScreen)._setup_dict
	for u in (sd.get("units", []) as Array):
		if String((u as Dictionary)["side"]) == "player":
			return int((((u as Dictionary)["character"] as Dictionary)["stats"] as Dictionary)[key])
	return -1


## 空背包时的行装面板：五槽全「空」、无任何按钮、一行「行囊中无可配之物」。
func test_world_screen_shows_empty_equip_panel() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var world := main.current_screen()
	var label := world.get_node("%EquipLabel") as Label
	for slot in LtInventory.EQUIP_SLOTS:
		assert_true(label.text.contains(String(SkeletonBattleLog.EQUIP_SLOT_TEXT[slot])),
			"行装汇总应列出槽「%s」，得到 '%s'" % [slot, label.text])
	assert_true(label.text.contains(String(SkeletonBattleLog.UI["equip_empty"])), "空槽应显示「空」")
	var box := world.get_node("%EquipBox") as VBoxContainer
	var found_empty := false
	for child in box.get_children():
		if child is Label and (child as Label).text == String(SkeletonBattleLog.UI["equip_none"]):
			found_empty = true
	assert_true(found_empty, "没东西可配时给一行说明，而不是让新增交易区掩掉它")


## **L9b 端到端验收（装备）**：行装区「配上」按钮 → 信号 → Main → `LtLootLedger.equip` → `Reducer.apply`
## → `_persist` → 重建世界屏。断言：该槽记下这件物品 · state 仍合法 · 已写盘 · 仍在世界屏 · 汇总行改口 ·
## 出现对应的「卸下」按钮。
func test_equip_button_puts_item_into_slot_through_reducer() -> void:
	var item := _first_equippable()
	assert_not_null(item, "前提：物品目录里至少有一件可装备的物品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, item.id)
	_refresh_world(main)

	_press_equip_box_button(main, _text_prefix("equip_action"))

	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "装备后仍在世界屏（就地重建）")
	var equipped: Dictionary = (main.game_state()["inventory"] as Dictionary)["equipped"]
	assert_eq(String(equipped[item.equip_slot]), item.id, "装备后该槽记下正是这件物品（经 ledger → Reducer）")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "装备后仍是合法 GameState")
	assert_true(main.has_save(), "装备后应已写盘（同 move/犯案/搜刮后存盘的纪律）")
	var label := main.current_screen().get_node("%EquipLabel") as Label
	assert_true(label.text.contains(item.display_name if not item.display_name.is_empty() else item.id),
		"行装汇总行应显示穿上的这件，得到 '%s'" % [label.text])
	var box := main.current_screen().get_node("%EquipBox") as VBoxContainer
	var has_unequip := false
	for c in box.get_children():
		if c is Button and (c as Button).text.begins_with(_text_prefix("unequip_action")):
			has_unequip = true
	assert_true(has_unequip, "穿上之后应出现对应的「卸下」按钮")


## **L9b 端到端验收（卸下）**：装上再卸下 → 槽回到**空串**（不是删键——Reducer 无删键 op，
## `LtLootLedger.unequip` 走 `op:set` 空串），五槽结构不变、state 仍合法。
func test_unequip_button_clears_slot_to_empty_string() -> void:
	var item := _first_equippable()
	assert_not_null(item, "前提：物品目录里至少有一件可装备的物品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, item.id)
	_refresh_world(main)
	_press_equip_box_button(main, _text_prefix("equip_action"))

	_press_equip_box_button(main, _text_prefix("unequip_action"))

	var equipped: Dictionary = (main.game_state()["inventory"] as Dictionary)["equipped"]
	assert_eq(String(equipped[item.equip_slot]), "", "卸下 = 槽置空串（不是把键删掉）")
	assert_eq(equipped.size(), LtInventory.EQUIP_SLOTS.size(), "五槽固定集不因卸下而少一个键")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "卸下后仍是合法 GameState")


## 装备结果跨实例存活（同搜刮进度的冷启动近似）：装上 → 杀实例 → 新实例按「世界」读档 → 该槽仍是那件。
func test_equipped_item_persists_across_instances() -> void:
	var item := _first_equippable()
	assert_not_null(item, "前提：物品目录里至少有一件可装备的物品")
	var a := _boot_legacy_world()
	a._on_world_requested()
	_arrange_owned(a, item.id)
	_refresh_world(a)
	_press_equip_box_button(a, _text_prefix("equip_action"))
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()
	b._on_world_requested()
	assert_eq(String(((b.game_state()["inventory"] as Dictionary)["equipped"] as Dictionary)[item.equip_slot]),
		item.id, "重启后装备槽应恢复（存盘里带着 equipped）")


## **这一棒的核心验收：loot 真的改变战斗**。同一局里先打一场空手的世界遭遇（记下 Main 下推给战斗屏的
## setup 里玩家 attack），回世界屏装上一件加 attack 的武器，再打同一场 —— 下推的 setup 里 attack 更高。
## 走的是 Main 真实路径（`_enter_world_battle` → `SkeletonWorldEncounter.build_setup(enc, player, inventory, items)`），
## 故这条同时钉住「Main 确实把 inventory + 物品目录喂进了装配路径」。
## **并且验投影纪律**：`GameState.player.stats.attack` 仍是基础值（augment 不回写持久层）。
func test_equipped_weapon_reaches_the_setup_main_pushes_to_battle() -> void:
	var item := _first_attack_item()
	assert_not_null(item, "前提：物品目录里至少有一件能加 attack 的可装备物品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	# **D-13**：连打两场，故第一场取玩家活着走出来的那个 seed（力竭之后打不了下一场，见该常量注释）。
	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED

	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：这场遭遇能装配出来")
	var bare_attack := _pushed_setup_stat(main, "attack")
	assert_gt(bare_attack, 0, "前提：装配出的玩家单位有 attack")
	assert_true(SkeletonGameState.can_act(main.game_state()), "前提：第一场活着走出来了（否则第二场进不去）")

	(main.current_screen().get_node("%Back") as Button).pressed.emit()   # 回世界屏
	_arrange_owned(main, item.id)
	_refresh_world(main)
	# **按名字找那颗按钮，不要按「第一颗『配上』」**（Q-1 起打赢一场仗会往行囊里放东西，
	# 于是「行囊里只有这一件可装备物」这条隐性前提不再成立，第一颗按钮可能是刚捡到的一件甲）。
	_press_equip_box_button(main, _text_prefix("equip_action") + item.display_name)

	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	assert_gt(_pushed_setup_stat(main, "attack"), bare_attack,
		"装上加 attack 的武器后，Main 下推给战斗屏的 setup 里玩家 attack 应更高（装备真的进了战斗）")
	assert_eq(int(((main.game_state()["player"] as Dictionary)["stats"] as Dictionary)["attack"]),
		int(SkeletonGameState.PLAYER_SEED_STATS["attack"]),
		"每战投影：GameState.player.stats.attack 仍是基础值（装备加成永不回写持久层）")


## Main 接了世界屏的 equip/unequip_requested，换屏时也断开（防幽灵装备 —— 只连不断 = 旧屏帧尾前仍能改状态）。
func test_main_wires_and_disconnects_equip_signals() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.equip_requested.is_connected(main._on_equip_requested), "Main 未接 equip_requested")
	assert_true(world.unequip_requested.is_connected(main._on_unequip_requested), "Main 未接 unequip_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.equip_requested.is_connected(main._on_equip_requested), "换屏后旧世界屏 equip_requested 未断开")
	assert_false(world.unequip_requested.is_connected(main._on_unequip_requested), "换屏后旧世界屏 unequip_requested 未断开")


## 目录里没有的 item → fail-loud 停在原状态、不崩、仍回世界屏（同犯案/搜刮失败路径的纪律）。
func test_equip_unknown_item_stays_put() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_equip_requested("item.weapon.does_not_exist")
	assert_push_error("不在物品目录")
	assert_eq(StateHash.of(main.game_state()), before, "未知物品的装备请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "失败也要回世界屏（按了必须有反应）")


## 槽本来就空时卸下 = 合法退化：state 一位不变、不 push_error、仍回世界屏。
func test_unequip_empty_slot_is_a_noop() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_unequip_requested(LtInventory.EQUIP_SLOTS[0])
	assert_eq(StateHash.of(main.game_state()), before, "空槽卸下是幂等退化（ledger 返 []），state 不变")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)


## drift 门：中文槽名表须**恰好**覆盖 loot_lab 的 EQUIP_SLOTS 闭集（对方加槽而这里没跟 → 界面显示英文枚举）。
func test_equip_slot_text_covers_every_slot() -> void:
	assert_eq(SkeletonBattleLog.EQUIP_SLOT_TEXT.size(), LtInventory.EQUIP_SLOTS.size(),
		"EQUIP_SLOT_TEXT 与 LtInventory.EQUIP_SLOTS 数量须一致（多/少都是漂移）")
	for slot in LtInventory.EQUIP_SLOTS:
		assert_true(SkeletonBattleLog.EQUIP_SLOT_TEXT.has(slot), "槽 '%s' 缺中文文案" % [slot])


# ---------- 16) S3：战前 build 选择 + 一个够得着的 boss（charter 核心乐趣验证句的落地） ----------
#
# charter 的验收句：「为了打一个 **boss**，愿意去刷一个地点、找一条线索、**换一套 build**、尝试一个逃课方案」。
# 本节把「换一套 build」「打一个 boss」两个名词变成可跑的断言，末尾那节 charter 度量是整句话的读数。

## Main 下推给战斗屏的那份 setup 里，玩家单位挂的 loadout（= 这场仗实际用的是哪套 build）。
func _pushed_setup_loadout(main: SkeletonMain) -> String:
	var sd: Dictionary = (main.current_screen() as SkeletonBattleScreen)._setup_dict
	for u in (sd.get("units", []) as Array):
		if String((u as Dictionary)["side"]) == "player":
			return String((u as Dictionary).get("loadout_id", ""))
	return ""


## Main 下推给战斗屏的那份 setup 里，敌侧单位的 character.id 列表。
func _pushed_setup_enemy_ids(main: SkeletonMain) -> Array:
	var sd: Dictionary = (main.current_screen() as SkeletonBattleScreen)._setup_dict
	var out: Array = []
	for u in (sd.get("units", []) as Array):
		if String((u as Dictionary)["side"]) == "enemy":
			out.append(String(((u as Dictionary)["character"] as Dictionary)["id"]))
	return out


## 世界屏「武学」区里先按「查看」，再按 modal 的独立 Apply。
func _press_build_button(main: SkeletonMain, loadout_id: String) -> void:
	var build_name: String = String(SkeletonBattleLog.BUILD_NAME[loadout_id])
	var box := main.current_screen().get_node("%BuildBox") as Container
	for child in box.get_children():
		if child is Button and (child as Button).text.contains(build_name):
			(child as Button).pressed.emit()
			var apply := main.current_screen().get_node("%BuildPreviewApply") as Button
			assert_false(apply.disabled, "要改练的 fixture 须已解锁、非当前且 preview 有效")
			if not apply.disabled:
				apply.pressed.emit()
			return
	assert_true(false, "武学区里未找到「%s」的按钮" % [build_name])


## 测试**布置**：把玩家挪到 boss 那格（arrange，不是 act——「怎么走过去」由既有出行测试覆盖，
## 同 `_arrange_owned` 绕开「先搜到这件东西」的手法）。
func _arrange_at_boss_tile(main: SkeletonMain) -> void:
	main.game_state()["player_tile"] = SkeletonGameState.BOSS_TILE
	_refresh_world(main)


## Player-facing challenge is deliberately a two-stage confirmation. Main still
## receives the same single boss_requested intent; this helper exercises both real
## Button emissions so positive e2e tests cannot bypass the presentation protocol.
func _confirm_boss_challenge(main: SkeletonMain) -> void:
	var button := main.current_screen().get_node("%BossFight") as Button
	var state_before := StateHash.of(main.game_state())
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD,
		"第一次挑战激活只建立可见确认态，不得提前切屏/结算")
	assert_eq(StateHash.of(main.game_state()), state_before,
		"第一次确认是 presentation-only，不得改 GameState")
	assert_string_contains(button.text,
		String(SkeletonBattleLog.UI["boss_action_confirm"]).split("%")[0])
	button.pressed.emit()


## 物品目录里教 `skill_id` 的那本秘籍（按 id 字典序取第一本，同 Main `_manual_name_for_skill` 的口径）。
func _manual_teaching(skill_id: String) -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.MANUAL_TYPE and d.learn_skill_id == skill_id:
			return d
	return null


## 在世界屏「参悟」区按下含某名字的按钮；找不到 → 断言失败。
func _press_learn_button(main: SkeletonMain, name_substr: String) -> void:
	var box := main.current_screen().get_node("%LearnBox") as VBoxContainer
	for child in box.get_children():
		if child is Button and (child as Button).text.contains(name_substr):
			(child as Button).pressed.emit()
			return
	assert_true(false, "参悟区里未找到含「%s」的按钮" % [name_substr])


## **布置 + 真实动作的混合（G1）**：把解锁 `loadout_id` 所需的那本秘籍塞进行囊（arrange，绕开
## 「先刷到它」的掷骰依赖，同 `_arrange_owned`），然后**真按世界屏的「参悟」按钮**（act，全程走
## `learn_requested` → `LtLootLedger.learn` → `Reducer.apply` → `_persist`）。
## 无需秘籍的（起手那套）直接返回。
func _unlock_build(main: SkeletonMain, loadout_id: String) -> void:
	var skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(loadout_id, ""))
	if skill.is_empty():
		return
	var manual := _manual_teaching(skill)
	assert_not_null(manual, "前提：内容库里有教 '%s' 的秘籍" % [skill])
	_arrange_owned(main, manual.id)
	_refresh_world(main)
	_press_learn_button(main, manual.display_name)
	assert_true(SkeletonGameState.is_build_unlocked(main.game_state(), loadout_id),
		"前提：参悟「%s」之后 '%s' 应已解锁" % [manual.display_name, loadout_id])


## 世界屏「武学」区：一行「武学：<在练的中文名>」+ 每个候选一个按钮，在练的那个带「（在练）」标记。
func test_world_screen_shows_build_panel() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var world := main.current_screen()
	var label := world.get_node("%BuildLabel") as Label
	assert_true(label.text.contains(String(SkeletonBattleLog.BUILD_NAME[SkeletonGameState.PLAYER_LOADOUT])),
		"武学行应显示起手在练的那套，得到 '%s'" % [label.text])
	var box := world.get_node("%BuildBox") as Container
	assert_eq(box.get_child_count(), SkeletonGameState.BUILD_CHOICES.size(),
		"每个候选 build 一个按钮（候选表就是按钮的唯一来源）")
	# 「（在练）」标记 = build_current 模板去掉 %s 之后的字面尾巴（不在测试里内联中文）。
	var mark: String = String(SkeletonBattleLog.UI["build_current"]).replace("%s", "")
	var marked: int = 0
	for c in box.get_children():
		if (c as Button).text.contains(mark):
			marked += 1
	assert_eq(marked, 1, "恰有一个按钮带「在练」标记")


## **S3 端到端验收（换 build）**：世界屏按「改练 …」→ 信号 → Main → `SkeletonGameState.set_loadout`
## → `Reducer.apply` → `_persist` → 重建世界屏。断言：state 改了 · 仍合法 · 已写盘 · 仍在世界屏 · 面板改口。
## 也是 use-after-free 回归门（按钮回调里换屏，见 test_new_game_button_routes_to_battle 注释）。
func test_build_button_changes_loadout_through_reducer_and_persists() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var target := String(SkeletonGameState.BUILD_CHOICES[1])
	_unlock_build(main, target)   # G1：先参悟它的秘籍（未解锁的按钮是 disabled 的）

	_press_build_button(main, target)

	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "改练后仍在世界屏（就地重建）")
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), target, "改练后 state 里在练的是新选那套")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "改练后仍是合法 GameState")
	assert_true(main.has_save(), "改练后应已写盘（同 move/犯案/搜刮/装备后存盘的纪律）")
	assert_true((main.current_screen().get_node("%BuildLabel") as Label).text.contains(
		String(SkeletonBattleLog.BUILD_NAME[target])), "武学行应改口显示新选那套")


## 改练结果跨实例存活（同装备/搜刮进度的冷启动近似）：改练 → 杀实例 → 新实例读档 → 仍是那套。
func test_chosen_build_persists_across_instances() -> void:
	var target := String(SkeletonGameState.BUILD_CHOICES[2])
	var a := _boot_legacy_world()
	a._on_world_requested()
	_unlock_build(a, target)
	var before: String = SkeletonGameState.current_loadout_id(a.game_state())
	var world := a.current_screen()
	var build_name: String = String(SkeletonBattleLog.BUILD_NAME[target])
	var view: Button = null
	for child in (world.get_node("%BuildBox") as Container).get_children():
		if child is Button and (child as Button).text.contains(build_name):
			view = child as Button
			break
	assert_not_null(view, "real world screen exposes the unlocked target preview")
	view.pressed.emit()
	assert_true((world.get_node("%BuildPreviewOverlay") as Control).visible,
		"the real path opens the read-only preview before applying")
	assert_eq(SkeletonGameState.current_loadout_id(a.game_state()), before,
		"viewing alone has not reached Reducer or persistence")
	var apply := world.get_node("%BuildPreviewApply") as Button
	assert_false(apply.disabled, "the unlocked noncurrent real target can be applied")
	apply.pressed.emit()
	assert_ne(a.current_screen(), world, "Apply rebuilds the world screen through Main")
	assert_eq(SkeletonGameState.current_loadout_id(a.game_state()), target,
		"Apply reaches set_loadout and Reducer")
	assert_true(a.has_save(), "the reducer result is persisted before the cold reload")
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()
	b._on_world_requested()
	assert_eq(SkeletonGameState.current_loadout_id(b.game_state()), target,
		"重启后仍在练那套（存盘里带着 player.loadout_id）")
	assert_true((b.current_screen().get_node("%BuildLabel") as Label).text.contains(build_name),
		"reload 后重建的世界屏也显示目标武学")


## **玩家选的 build 真的进了战斗**：改练之后打一场出行遭遇，Main 下推给战斗屏的 setup 里
## 玩家单位挂的正是新选那套（遭遇模板里内嵌的占位 loadout 被顶掉）。
func test_chosen_build_reaches_the_setup_main_pushes_to_battle() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var target := String(SkeletonGameState.BUILD_CHOICES[2])
	_unlock_build(main, target)
	_press_build_button(main, target)

	main._enter_world_battle("enc.qinghe.bamboo_ambush")

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：这场遭遇能装配出来")
	assert_eq(_pushed_setup_loadout(main), target, "下推给战斗屏的 setup 里玩家挂的应是玩家选的那套 build")


## **与追捕强制覆盖的交互（钉死）**：玩家改练成任何一套，被六扇门追上时**仍**强制换成脱离 kit
## （`PURSUIT_PLAYER_LOADOUT`）——追捕该走脱离而非拿常态 kill build 硬拼（`5d2a84d` 修「追捕必被擒」的结论）。
## 且这条覆盖是**战斗装配期的临场投影**：打完之后 GameState 里在练的仍是玩家自己选的那套，没被写坏。
## **变异钉**：把 `_enter_world_battle` 里的 `_pursuit_player()` 分支去掉 → 第一条断言转红。
func test_pursuit_still_forces_breakout_loadout_over_the_players_choice() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var chosen := String(SkeletonGameState.BUILD_CHOICES[2])
	assert_ne(chosen, SkeletonMain.PURSUIT_PLAYER_LOADOUT, "前提：玩家选的不是脱离 kit（否则这道门没意义）")
	_unlock_build(main, chosen)
	_press_build_button(main, chosen)

	main._enter_world_battle("enc.qinghe.six_doors_pursuit_dragnet")

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：追捕遭遇能装配出来")
	assert_eq(_pushed_setup_loadout(main), SkeletonMain.PURSUIT_PLAYER_LOADOUT,
		"追捕仍须强制脱离 kit，不受玩家选的常态 build 影响")
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), chosen,
		"追捕的覆盖只作用于那一份 setup 副本，不回写玩家在练的 build")


## 候选表外的 id → fail-loud 停在原状态、不崩、仍回世界屏（同装备/犯案失败路径的纪律）。
func test_build_requested_with_unknown_id_stays_put() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_build_requested("npc.qinghe.does_not_exist")
	assert_push_error("不在候选表")
	assert_eq(StateHash.of(main.game_state()), before, "越界 build 请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "失败也要回世界屏（按了必须有反应）")


## 世界屏「强敌」区：不在 boss 那格 → 一行「在 <破庙>」+ 按钮禁用（知道它存在、也知道该去哪，
## 但按不动）；挪过去之后 → 改口「就在此地」+ 按钮可按。
func test_world_screen_boss_panel_points_at_the_boss_tile() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var boss_name := String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[SkeletonGameState.BOSS_ENC])
	var label := main.current_screen().get_node("%BossLabel") as Label
	assert_true(label.text.contains(boss_name), "强敌行应报出 boss 的名字，得到 '%s'" % [label.text])
	assert_true((main.current_screen().get_node("%BossFight") as Button).disabled,
		"不在 boss 那格时挑战按钮须禁用（假按钮纪律）")

	_arrange_at_boss_tile(main)

	assert_true((main.current_screen().get_node("%BossLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["boss_here"]).split("%")[0]), "站在 boss 那格 → 改口「就在此地」")
	assert_false((main.current_screen().get_node("%BossFight") as Button).disabled, "站在 boss 那格 → 按钮可按")


## **S3 端到端验收（boss 够得着）**：站在破庙按「挑战」→ 信号 → Main → 与出行遭遇同一条装配/路由/存盘路径
## → 进战斗屏打金刚尊者。断言：进了战斗屏 · 敌侧是 boss_jingang · 用的是玩家在练的 build ·
## 进入即定已推进并写盘 · 战报抬头用的是世界叙事名而非 S5 平衡测试模板的开发期名字。
func test_boss_button_routes_to_a_real_boss_battle() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_at_boss_tile(main)

	_confirm_boss_challenge(main)

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "按「挑战」应进战斗屏")
	assert_has(_pushed_setup_enemy_ids(main), "npc.qinghe.boss_jingang", "打的应该是金刚尊者")
	assert_eq(_pushed_setup_loadout(main), SkeletonGameState.PLAYER_LOADOUT, "boss 战用的是玩家在练的 build")
	var sd: Dictionary = (main.current_screen() as SkeletonBattleScreen)._setup_dict
	assert_eq(String(sd.get("display_name", "")),
		String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[SkeletonGameState.BOSS_ENC]),
		"战报抬头须是世界叙事名，而不是 S5 平衡测试模板的开发期名字")
	assert_eq(int(main.game_state()["battles_fought"]), 1, "boss 战进入即定，已计一场")
	assert_true(main.has_save(), "boss 战进入的瞬间即已存盘（同其它战斗）")


## boss **明显强于普通遭遇**（否则「为了打它换 build」没有理由）：boss 单体血量是出行遭遇里最厚那个
## 杂兵的两倍以上。**用血量而非胜负判**——胜负是平衡读数（每次 retune 都会挪动），
## 「boss 这一个体比任何杂兵厚得多」是**遭遇设计的定性**，稳得多。
## **口径是单体最厚而非全场总和**：出行遭遇是 1v2、boss 是 1v1，比总和等于在比人数，那测的是别的东西。
func test_boss_is_clearly_tougher_than_an_ordinary_travel_encounter() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	# **D-13**：本条要连打两场，故第一场必须是玩家**活着走出来**的那一个 seed —— 力竭之后打不了下一场
	# （`_enter_world_battle` 的力竭闸）。默认 `next_seed=1` 那一场实测阵亡，会把第二场挡在门外。
	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED
	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	var mob_hp := _toughest_enemy_hp(main)
	assert_gt(mob_hp, 0, "前提：出行遭遇装配出了敌人")
	assert_true(SkeletonGameState.can_act(main.game_state()), "前提：第一场活着走出来了（否则第二场进不去）")

	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	_arrange_at_boss_tile(main)
	_confirm_boss_challenge(main)

	assert_gt(_toughest_enemy_hp(main), mob_hp * 2,
		"boss 单体血量应是出行遭遇最厚杂兵的两倍以上（不然它不配叫 boss）")


## Main 下推给战斗屏的那份 setup 里，最厚那个敌人的血量。
func _toughest_enemy_hp(main: SkeletonMain) -> int:
	var sd: Dictionary = (main.current_screen() as SkeletonBattleScreen)._setup_dict
	var most: int = 0
	for u in (sd.get("units", []) as Array):
		if String((u as Dictionary)["side"]) == "enemy":
			most = max(most, int((((u as Dictionary)["character"] as Dictionary)["stats"] as Dictionary)["hp"]))
	return most


## 不在 boss 那格时直发信号（绕过 disabled 的按钮）→ fail-loud 停在原状态、不进战斗屏。
func test_boss_request_off_tile_fails_loud_and_stays_put() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_boss_requested()
	assert_push_error("无强敌可挑战")
	assert_eq(StateHash.of(main.game_state()), before, "不在 boss 那格的挑战请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "停在世界屏，不进战斗屏")


## Main 接了世界屏的 build/boss_requested，换屏时也断开（只连不断 = 旧屏帧尾前仍能改练/开打 = 幽灵跳转）。
func test_main_wires_and_disconnects_build_and_boss_signals() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.build_requested.is_connected(main._on_build_requested), "Main 未接 build_requested")
	assert_true(world.boss_requested.is_connected(main._on_boss_requested), "Main 未接 boss_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.build_requested.is_connected(main._on_build_requested), "换屏后旧世界屏 build_requested 未断开")
	assert_false(world.boss_requested.is_connected(main._on_boss_requested), "换屏后旧世界屏 boss_requested 未断开")


# ---------- 17) G1：秘籍 → 参悟 → 解锁 build（把「刷一个地点」接到「换一套 build」上） ----------
#
# `LtLootLedger.learn` + `learned_skills` 台账在 L4 就实现好了，此前**全仓零调用点**——本节是它的第一个
# 玩家可达出口，也是 S3 遗留的结构性问题（四套 build 第 0 天全部免费可选 → 不刷也一样赢）的修复。
# **不硬编码任何 item id / skill id**：被测秘籍一律从 `BUILD_UNLOCK_SKILL` 出发反查目录（`_manual_teaching`），
# 文案一律经 `SkeletonBattleLog` 的 const 符号引用 —— 内容改名/换本秘籍都不会假红。


## 空行囊时的「参悟」区：一行「已习得 0 门」+ 一行说明，没有按钮（假按钮纪律）。
func test_world_screen_shows_empty_learn_panel() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var world := main.current_screen()
	assert_eq((world.get_node("%LearnLabel") as Label).text,
		String(SkeletonBattleLog.UI["learn_status"]) % [0], "新游戏一门功法都没参悟")
	var box := world.get_node("%LearnBox") as VBoxContainer
	assert_eq(box.get_child_count(), 1, "行囊空 → 参悟区只有一行说明，没有按钮")
	assert_eq((box.get_child(0) as Label).text, String(SkeletonBattleLog.UI["learn_none"]),
		"没秘籍可参悟时给一行说明，而不是留一片空白")


## **G1 端到端验收（参悟）**：行囊里有一本秘籍 → 参悟区出现按钮 → 按下 → 信号 → Main →
## `LtLootLedger.learn` → `Reducer.apply` → `_persist` → 重建世界屏。
## 断言：台账记下那门功法 · state 仍合法 · 已写盘 · 仍在世界屏 · 汇总行改口 · 按钮消失（已学过不再列）。
## 也是 use-after-free 回归门（按钮回调里换屏）。
func test_learn_button_records_the_skill_through_reducer_and_persists() -> void:
	var manual := _manual_teaching(String(SkeletonGameState.BUILD_UNLOCK_SKILL["npc.qinghe.chen_yu.oneshot"]))
	assert_not_null(manual, "前提：内容库里有那本秘籍")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, manual.id)
	_refresh_world(main)

	_press_learn_button(main, manual.display_name)

	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "参悟后仍在世界屏（就地重建）")
	assert_eq(SkeletonGameState.learned_skills(main.game_state()), [manual.learn_skill_id],
		"参悟后台账里记下的正是这本教的那门功法（经 ledger → Reducer）")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "参悟后仍是合法 GameState")
	assert_true(main.has_save(), "参悟后应已写盘（同 move/犯案/搜刮/装备后存盘的纪律）")
	var world := main.current_screen()
	assert_eq((world.get_node("%LearnLabel") as Label).text,
		String(SkeletonBattleLog.UI["learn_status"]) % [1], "汇总行应改口「已习得 1 门」")
	for c in (world.get_node("%LearnBox") as VBoxContainer).get_children():
		assert_false(c is Button and (c as Button).text.contains(manual.display_name),
			"已参悟的秘籍不再出按钮（再学一次是幂等退化 = 假按钮）")


## **G1 的核心闭环（世界屏侧）**：参悟前仍可查看，但 modal Apply disabled 且写着「需参悟 <秘籍名>」；
## 参悟之后同一套详情的 Apply 当场可按。**这条钉住的是「玩家看得见要去找什么」**——没有它，门限就成了
## 一个没有线索的死路（charter 那句话里的「找一条线索」）。
## **变异可捕获**：删 modal Apply 的 `unlocked` 闸 → 第一条断言转红。
func test_locked_build_button_names_its_manual_and_unlocks_after_learning() -> void:
	var target := "npc.qinghe.chen_yu.oneshot"
	var manual := _manual_teaching(String(SkeletonGameState.BUILD_UNLOCK_SKILL[target]))
	assert_not_null(manual, "前提：内容库里有那本秘籍")
	var main := _boot_legacy_world()
	main._on_world_requested()

	var btn := _find_build_button(main, target)
	assert_not_null(btn, "前提：未解锁的 build 也照样列出按钮（不藏起来）")
	assert_false(btn.disabled, "未解锁 → 查看入口仍可按，玩家须能先比较事实")
	assert_true(btn.text.contains(manual.display_name),
		"未解锁的查看入口须报出要参悟哪本秘籍（线索），得到 '%s'" % [btn.text])
	btn.pressed.emit()
	var locked_apply := main.current_screen().get_node("%BuildPreviewApply") as Button
	assert_true(locked_apply.disabled, "未解锁 → modal Apply disabled")
	assert_true(locked_apply.text.contains(manual.display_name),
		"modal Apply 须报出要参悟哪本秘籍，得到 '%s'" % [locked_apply.text])
	(main.current_screen().get_node("%BuildPreviewClose") as Button).pressed.emit()

	_unlock_build(main, target)

	var after := _find_build_button(main, target)
	assert_not_null(after, "参悟后按钮仍在")
	assert_false(after.disabled, "参悟后 → 查看入口仍可按")
	after.pressed.emit()
	var unlocked_apply := main.current_screen().get_node("%BuildPreviewApply") as Button
	assert_false(unlocked_apply.disabled, "参悟后 → modal Apply 可按")
	assert_eq(unlocked_apply.text, String(SkeletonBattleLog.UI["build_preview_apply"]),
		"解锁后 Apply 文案回到普通改练动作")


## 世界屏「武学」区里某套 build 的按钮（按中文名子串找，同 `_press_build_button` 的口径）。
func _find_build_button(main: SkeletonMain, loadout_id: String) -> Button:
	var build_name: String = String(SkeletonBattleLog.BUILD_NAME[loadout_id])
	for child in (main.current_screen().get_node("%BuildBox") as Container).get_children():
		if child is Button and (child as Button).text.contains(build_name):
			return child
	return null


## **门限的第二道闸（Main/GameState 侧，不只是禁用按钮）**：直发 `build_requested`（信号绕得过 disabled）
## → fail-loud、state 逐位不变、`player.loadout_id` 仍是起手那套、仍回世界屏。
## **变异可捕获**：删 `SkeletonGameState.set_loadout` 的 `is_build_unlocked` 闸 → 本测试红。
func test_build_requested_for_a_locked_build_stays_put() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())

	main.current_screen().build_requested.emit("npc.qinghe.chen_yu.oneshot")   # 绕过 disabled 直发信号

	assert_push_error("尚未解锁")
	assert_eq(StateHash.of(main.game_state()), before, "未解锁的改练请求不得改变 state")
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), SkeletonGameState.PLAYER_LOADOUT,
		"player.loadout_id 逐位不变")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "失败也要回世界屏（按了必须有反应）")


## **⚠ 追捕的强制覆盖不受解锁门限约束**：`PURSUIT_PLAYER_LOADOUT`（脱离 kit）是系统在追捕时**强制换**的
## 战斗装配，**不是玩家的选择** —— 玩家一本秘籍都没参悟（连这套 build 都还锁着）时被六扇门追上，仍必须
## 拿到脱离 kit 去打。**否则 `5d2a84d` 修的「追捕必被擒」当场复发**，而且是以「新手最容易被追捕」的最坏
## 形式复发。**变异可捕获**：给 `_pursuit_player`/`world_battle_setup` 加一道 `is_build_unlocked` 判断 → 本测试红。
func test_pursuit_override_ignores_the_unlock_gate() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	assert_false(SkeletonGameState.is_build_unlocked(main.game_state(), SkeletonMain.PURSUIT_PLAYER_LOADOUT),
		"前提：脱离 kit 此刻作为「玩家可选 build」是锁着的（否则这道门没意义）")
	assert_eq(SkeletonGameState.learned_skills(main.game_state()), [], "前提：一门功法都没参悟")

	main._enter_world_battle("enc.qinghe.six_doors_pursuit_dragnet")

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：追捕遭遇能装配出来")
	assert_eq(_pushed_setup_loadout(main), SkeletonMain.PURSUIT_PLAYER_LOADOUT,
		"没学任何秘籍时被追捕，仍必须用脱离 kit（系统强制覆盖 ≠ 玩家选择，不受门限约束）")


## 同一本秘籍参悟两次 = 合法退化：state 逐位不变、不 push_error、仍回世界屏（`LtLootLedger.learn` 的 `[]`）。
func test_learning_the_same_manual_twice_changes_nothing() -> void:
	var manual := _manual_teaching(String(SkeletonGameState.BUILD_UNLOCK_SKILL["npc.qinghe.chen_yu.control"]))
	assert_not_null(manual, "前提：内容库里有那本秘籍")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, manual.id)
	_refresh_world(main)
	_press_learn_button(main, manual.display_name)
	var after_first := StateHash.of(main.game_state())

	main.current_screen().learn_requested.emit(manual.id)   # 按钮已消失，直发信号

	assert_eq(StateHash.of(main.game_state()), after_first, "重复参悟不得改变 state（ledger 返 [] 的幂等退化）")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)


## 目录里没有的 item → fail-loud 停在原状态、不崩、仍回世界屏（同装备/犯案失败路径的纪律）。
func test_learn_unknown_item_stays_put() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_learn_requested("item.manual.does_not_exist")
	assert_push_error("不在物品目录")
	assert_eq(StateHash.of(main.game_state()), before, "未知秘籍的参悟请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "失败也要回世界屏（按了必须有反应）")


## 拿一件**非 manual** 的装备去参悟 → `LtLootLedger.learn` fail-loud → 停在原状态（品类校验归 ledger，
## Main 不复述那条内容规则；本条钉住「Main 把 ledger 的 null 当失败处理」而不是静默吞掉）。
func test_learn_a_non_manual_item_fails_loud() -> void:
	var item := _first_equippable()
	assert_not_null(item, "前提：物品目录里至少有一件可装备的物品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, item.id)
	var before := StateHash.of(main.game_state())

	main._on_learn_requested(item.id)

	assert_push_error("非 manual")
	assert_push_error("参悟秘籍")
	assert_eq(StateHash.of(main.game_state()), before, "非秘籍的参悟请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)


## 未持有该秘籍（只是知道它的 id）→ ledger 的 owned 前置校验 fail-loud，停在原状态。
## 钉住「参悟 = 从**已搜到的**秘籍里学」，而不是知道名字就能学（否则「刷一个地点」这一步可以跳过）。
func test_learn_a_manual_not_in_the_bag_fails_loud() -> void:
	var manual := _manual_teaching(String(SkeletonGameState.BUILD_UNLOCK_SKILL["npc.qinghe.chen_yu.oneshot"]))
	assert_not_null(manual, "前提：内容库里有那本秘籍")
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())

	main._on_learn_requested(manual.id)   # 没搜到过，行囊里没有

	assert_push_error("不在 owned")
	assert_push_error("参悟秘籍")
	assert_eq(StateHash.of(main.game_state()), before, "没搜到就参悟不了（state 一位不变）")
	assert_false(SkeletonGameState.is_build_unlocked(main.game_state(), "npc.qinghe.chen_yu.oneshot"),
		"更不该因此解锁 build")


## 参悟结果跨实例存活（同装备/搜刮进度的冷启动近似）：参悟 → 杀实例 → 新实例读档 → 台账与解锁都还在。
func test_learned_skill_and_unlock_persist_across_instances() -> void:
	var target := "npc.qinghe.chen_yu.oneshot"
	var a := _boot_legacy_world()
	a._on_world_requested()
	_unlock_build(a, target)
	var learned := SkeletonGameState.learned_skills(a.game_state()).duplicate()
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()
	b._on_world_requested()
	assert_eq(SkeletonGameState.learned_skills(b.game_state()), learned, "重启后功法台账应恢复")
	assert_true(SkeletonGameState.is_build_unlocked(b.game_state(), target), "重启后解锁状态也随台账恢复")
	assert_false(_find_build_button(b, target).disabled, "重启后那个按钮仍是可按的")


## Main 接了世界屏的 learn_requested，换屏时也断开（防幽灵参悟 —— 只连不断 = 旧屏帧尾前仍能改状态）。
func test_main_wires_and_disconnects_learn_requested() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.learn_requested.is_connected(main._on_learn_requested), "Main 未接 learn_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.learn_requested.is_connected(main._on_learn_requested), "换屏后旧世界屏 learn_requested 未断开")


# ---------- 17b) D-4b：服药（把 D-4a 造好的恢复通道接到玩家面前） ----------
#
# **这一段修的是一个真实死局**：hp 自 D-2 起跨场持久，而 v1 **没有任何恢复通道** → hp 归 0 的存档
# 每一场必败（0 血入场时 `BattleAssembler._unit_state` 给 hp 0 / hp_max 1，玩家单位开局即死）。
# D-4a 在 loot_lab 造好了内核（`consume_effects` + `LtLootLedger.consume`）但**全仓零调用点**。
#
# 链路：`consume_requested(item_id)` → `SkeletonMain.consume_deltas`（ledger 的「owned −1」+ 本 lab 补的
# 「回血」）→ **同一批** `Reducer.apply` → `_persist` → 重建世界屏。**不推进日、不掷 RNG。**


## 物品目录里第一件**有恢复效果**的消耗品（按 id 字典序，同 `_manual_teaching` 的确定性口径）。
func _first_consumable(with_effect: bool) -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.CONSUMABLE_TYPE and d.consume_effects.is_empty() != with_effect:
			return d
	return null


## 第一件带指定效果维的消耗品（按 id 字典序）。M5 用它隔离 satiety 通道，不把具体物品 ID
## 写进用例，也不让测试自己造一份绕过 loader 的假 LtItemDef。
func _consumable_with_effect(effect_key: String) -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.CONSUMABLE_TYPE and d.consume_effects.has(effect_key):
			return d
	return null


## 测试**布置**：把玩家血量设成给定值（arrange —— 「怎么被打成这样」由既有战斗测试覆盖，
## 同 `_arrange_owned` 绕开「先搜到这件东西」的手法）。
func _arrange_hp(main: SkeletonMain, hp: int) -> void:
	((main.game_state()["player"] as Dictionary)["stats"] as Dictionary)["hp"] = hp


## 测试**布置（X6）**：把气血上限**折到底**（`can_rally` 转 false）—— 这是 X6 之后「真死局」的必要条件。
##
## **为什么每一条死局用例都要先过这一道**：X6 之前 `hp = 0 + 空行囊` 就是死局；X6 插进来一条明码标价
## 的出路（勉强起身），于是那个 fixture 变成了「还能起身」那一档。不改的话，那些测试测的就不再是死局屏。
##
## **走的是真实入口**（世界屏那颗按钮的信号 → Main → `SkeletonGameState.rally`），不手搓 `player.hp_max`：
## 手搓一个数同样让下游断言成立，却跳过了「上限是被一次次起身折掉的」这条因果 —— 正是 D3/D-5 反复
## 记的那个病（自己拼一份给产品代码看的输入，就会分叉）。**循环上界本身是一颗小钉子**：
## 起身若哪天不再收费，这里会转不出来并带着自己的话判红。
func _grind_cap_to_the_floor(main: SkeletonMain) -> void:
	for _i in 100:
		_arrange_hp(main, 0)
		_refresh_world(main)
		if not SkeletonGameState.can_rally(main.game_state()):
			return
		main.current_screen().rally_requested.emit()
	assert_true(false, "「勉强起身」应当是有限次的 —— 倒下 100 次还没把上限折到底 = 它根本没在收费")


## 测试**布置**：造一个**计数为 0 的墓碑键**（= `LtLootLedger.consume` 用掉最后一个之后的样子）。
func _arrange_tombstone(main: SkeletonMain, item_id: String) -> void:
	((main.game_state()["inventory"] as Dictionary)["owned"] as Dictionary)[item_id] = 0


## 当前世界屏上的那件「服用」按钮（找不到 → null）。站得住时住在行装区；DEMO-V1-RECOVERY-1
## 起，HP0 时同一颗真实动作提升到首屏恢复区且不重复。按 item/display 双条件找，避免依赖容器位置。
func _find_consume_button(main: SkeletonMain, name_substr: String) -> Button:
	var prefix := _text_prefix("consume_action")
	for parent_name in ["%RecoveryActions", "%EquipBox"]:
		var parent := main.current_screen().get_node(parent_name) as Container
		for child in parent.get_children():
			if child is Button and (child as Button).text.begins_with(prefix) \
					and (child as Button).text.contains(name_substr):
				return child as Button
	return null


func _press_consume_button(main: SkeletonMain, name_substr: String) -> void:
	var btn := _find_consume_button(main, name_substr)
	assert_not_null(btn, "世界屏上未找到「%s」的服用按钮" % [name_substr])
	if btn != null:
		btn.pressed.emit()


func _find_town_recovery_button(main: SkeletonMain, name_substr: String) -> Button:
	var town := main.current_screen() as SkeletonQingheTownScreen
	if town == null:
		return null
	var actions := town.get("_recovery_actions") as VBoxContainer
	for child in actions.get_children():
		if child is Button and (child as Button).text.contains(name_substr):
			return child as Button
	return null


func _owned_count(main: SkeletonMain, item_id: String) -> int:
	return int(((main.game_state()["inventory"] as Dictionary)["owned"] as Dictionary).get(item_id, -1))


## **D-4b 端到端验收**：行装区「服用 …」按钮 → 信号 → Main → `LtLootLedger.consume` + 回血 delta
## → **一批** `Reducer.apply` → `_persist` → 重建世界屏。断言钉的是**具体的数**而不是区间。
func test_consume_button_heals_through_reducer_and_persists() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var heal := int(pill.consume_effects["hp"])
	var main := _boot_legacy_world()
	main._on_world_requested()
	var hp_max := SkeletonGameState.player_hp_max(main.game_state())
	var start_hp := hp_max - heal - 5     # 留 5 点余量 → 回完仍不满 → 与「一律写满」可区分
	assert_gt(start_hp, 0, "前提：这份 fixture 的起手血量为正（%d/%d，治疗 %d）" % [start_hp, hp_max, heal])
	_arrange_owned(main, pill.id)
	_arrange_hp(main, start_hp)
	_refresh_world(main)
	var day_before := int(main.game_state()["current_day"])
	var seed_before := int(main.game_state()["next_seed"])

	_press_consume_button(main, pill.display_name)

	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "服药后仍在世界屏（就地重建）")
	assert_eq(SkeletonGameState.player_hp(main.game_state()), start_hp + heal,
		"血量应恰好是 %d（没生效会是 %d，一律写满会是 %d）" % [start_hp + heal, start_hp, hp_max])
	assert_eq(_owned_count(main, pill.id), 0,
		"用掉最后一瓶 → 计数落到 0 并**保留键**（墓碑；Reducer 没有删键 op）")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "服药后仍是合法 GameState")
	assert_true(main.has_save(), "服药后应已写盘（同装备/参悟/搜刮后存盘的纪律）")
	assert_eq(int(main.game_state()["current_day"]), day_before, "服药不推进日（它是当前日内的动作）")
	assert_eq(int(main.game_state()["next_seed"]), seed_before, "服药不掷 RNG、不动战斗种子")
	assert_true((main.current_screen().get_node("%DayLabel") as Label).text.contains(
		"%d/%d" % [start_hp + heal, hp_max]), "气血行应当场改口显示新血量，得到 '%s'" % [
			(main.current_screen().get_node("%DayLabel") as Label).text])


func test_town_recovery_consumes_in_place_and_cold_reload_preserves_consequence() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：清河镇恢复需要真实内容库伤药")
	if pill == null:
		return
	var heal := int(pill.consume_effects["hp"])
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	if not _arrange_civil_lin_wan_at_clinic(main):
		return
	assert_true(RichInventory.is_valid(main.game_state()["inventory"]))
	_arrange_rich_owned(main, pill.id)
	var hp_max := SkeletonGameState.player_hp_max(main.game_state())
	var start_hp := hp_max - heal - 5
	assert_gt(start_hp, 0)
	_arrange_hp(main, start_hp)
	main.call("_goto_town")
	var town := main.current_screen() as SkeletonQingheTownScreen
	var position_before := _stand_with_current_town_npc(main, "npc.qinghe.lin_wan")
	assert_eq(String(town.get("_near_actor_id")), "npc.qinghe.lin_wan")
	(town.get("_talk") as Button).pressed.emit()
	var button := _find_town_recovery_button(main, pill.display_name)
	assert_not_null(button, "受伤 Town 首屏必须有真实伤药按钮")
	if button == null:
		return
	button.pressed.emit()
	await get_tree().process_frame
	assert_eq(main.current_screen(), town, "清河镇服药不得离开当前 Town 实例")
	assert_eq(Vector2(town.get("_player")), position_before, "恢复刷新不得传送玩家")
	assert_eq(SkeletonGameState.player_hp(main.game_state()), start_hp + heal)
	assert_eq(RichInventory.count(main.game_state()["inventory"], pill.id), 0, "服药须经现有 reducer 扣除一瓶")
	assert_true(main.has_save(), "服药后必须沿现有存档路径落盘")
	var committed_hash := StateHash.of(main.game_state())
	var cold := _boot()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	var cold_town := cold.current_screen() as SkeletonQingheTownScreen
	assert_eq(Vector2(cold_town.get("_player")),
		QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL),
		"冷读档只重置 Town 瞬时坐标")
	assert_eq(StateHash.of(cold.game_state()), committed_hash, "冷读档须保留回血与库存后果")
	assert_eq(SkeletonGameState.player_hp(cold.game_state()), start_hp + heal)
	assert_eq(RichInventory.count(cold.game_state()["inventory"], pill.id), 0)


## ADR-0012 M5：满血不等于整瓶药都无效。只要温饱还有缺口，mixed 消耗品就必须可按，
## 同批只落能推进的维度；按钮还要诚实说出 hp 那半会浪费、satiety 那半会生效。
func test_town_no_medicine_route_preserves_state_then_world_rally_persists() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	if not _arrange_civil_lin_wan_at_clinic(main):
		return
	_arrange_hp(main, 0)
	main.call("_persist")
	main.call("_goto_town")
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_current_town_npc(main, "npc.qinghe.lin_wan")
	assert_eq(String(town.get("_near_actor_id")), "npc.qinghe.lin_wan")
	if not _commit_town_recovery_locality(main): return
	(town.get("_talk") as Button).pressed.emit()
	var route := _find_town_recovery_button(main, String(
		SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]))
	assert_not_null(route)
	if route == null:
		return
	assert_true(route.has_focus())
	var state_before := StateHash.of(main.game_state())
	var rng_before: Dictionary = main.game_state().get(
		SkeletonGameState.RNG_CURSORS_KEY, {}).duplicate(true)
	var runtime_rng_before: Variant = main.get("_world_rng")
	var save_before := _save_bytes()
	_dispatch_ui_accept(get_tree().root)
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(StateHash.of(main.game_state()), state_before, "Town→World 恢复路由只换投影，不改 canonical state")
	assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}), rng_before,
		"路由不得改写已持久化 RNG 游标")
	assert_same(main.get("_world_rng"), runtime_rng_before, "路由不得惰性创建或消费世界 RNG")
	assert_eq(_save_bytes(), save_before, "仅查看世界恢复面不得写盘")
	var rally := main.current_screen().get_node("%Rally") as Button
	assert_true(rally.visible and not rally.disabled and rally.has_focus(), "无药 HP0 时 World 必须聚焦既有明码标价 Rally")
	var hp_max_before := SkeletonGameState.player_hp_max(main.game_state())
	rally.pressed.emit()
	assert_eq(SkeletonGameState.player_hp(main.game_state()), SkeletonGameState.MIN_ACTION_HP)
	assert_eq(SkeletonGameState.player_hp_max(main.game_state()),
		hp_max_before - SkeletonGameState.COLLAPSE_HP_MAX_COST)
	assert_true(main.has_save())
	var committed_hash := StateHash.of(main.game_state())
	var cold := _boot()
	assert_eq(StateHash.of(cold._peek_save()), committed_hash)
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(cold.game_state()), committed_hash, "Rally 代价与结果必须冷读档保留")


func test_town_no_medicine_route_cannot_enable_a_floored_rally() -> void:
	var main := _boot()
	main._on_world_requested()
	if not _arrange_civil_lin_wan_at_clinic(main):
		return
	_grind_cap_to_the_floor(main)
	_arrange_hp(main, 0)
	main.call("_persist")
	main.call("_goto_town")
	var town := main.current_screen() as SkeletonQingheTownScreen
	var local_position := _stand_with_current_town_npc(main, "npc.qinghe.lin_wan")
	assert_eq(String(town.get("_near_actor_id")), "npc.qinghe.lin_wan")
	if not _commit_town_recovery_locality(main): return
	(town.get("_talk") as Button).pressed.emit()
	var route := _find_town_recovery_button(main, String(
		SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]))
	assert_not_null(route)
	if route == null:
		return
	var state_before := StateHash.of(main.game_state())
	route.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(StateHash.of(main.game_state()), state_before)
	var rally := main.current_screen().get_node("%Rally") as Button
	assert_true(rally.visible and rally.disabled, "折损触底时只可如实展示不可 Rally，不得凭 Town 路由重开")
	assert_true((main.current_screen().get_node("%DayLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["hp_dead_end"])), "World 必须保留既有真实死局解释")


func test_full_hp_can_consume_a_mixed_pill_for_satiety() -> void:
	var pill := _consumable_with_effect("satiety")
	assert_not_null(pill, "前提：真实内容里至少有一件补温饱的消耗品")
	if pill == null:
		return
	var heal: int = int(pill.consume_effects.get("hp", 0))
	var satiety_gain: int = int(pill.consume_effects["satiety"])
	assert_gt(heal, 0, "当前 seed 内容应覆盖 mixed hp+satiety 路径")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, pill.id)
	var start_satiety: int = maxi(SkeletonSurvivalTick.SATIETY_MAX - satiety_gain, 0)
	main.game_state()[SkeletonGameState.SATIETY_KEY] = start_satiety
	_refresh_world(main)

	var btn := _find_consume_button(main, pill.display_name)
	assert_not_null(btn, "mixed 补给须出现在行装区")
	if btn != null:
		assert_false(btn.disabled, "气血虽满，但温饱有缺口时仍须可按")
		assert_eq(btn.text, String(SkeletonBattleLog.UI["consume_mixed_waste"]) % [
			pill.display_name, 1, heal, heal, satiety_gain, 0],
			"按钮须同时披露气血全浪费与温饱真生效")
		btn.pressed.emit()

	assert_eq(SkeletonGameState.player_hp(main.game_state()), SkeletonGameState.player_hp_max(main.game_state()),
		"满血那一维不应被改写到上限之外")
	assert_eq(SkeletonGameState.satiety(main.game_state()), SkeletonSurvivalTick.SATIETY_MAX,
		"温饱应按真实内容值补到上限")
	assert_eq(_owned_count(main, pill.id), 0, "两维效果与库存扣减须在同一批落账")
	assert_true(SkeletonGameState.is_valid(main.game_state()))
	_assert_satiety_terminal_is_dead_even_with_food_and_rejects_every_write_path()


func _assert_satiety_terminal_is_dead_even_with_food_and_rejects_every_write_path() -> void:
	var pill := _consumable_with_effect("satiety")
	var gear := _first_equippable()
	assert_not_null(pill)
	assert_not_null(gear)
	if pill == null or gear == null:
		return
	var main := _boot()
	main._on_world_requested()
	_arrange_owned(main, pill.id)
	_arrange_owned(main, gear.id)
	main.game_state()[SkeletonGameState.SATIETY_KEY] = 0
	_refresh_world(main)

	assert_true(SkeletonMain._journey_dead_end(main.game_state(), SkeletonGameState.load_item_defs()),
		"终局优先于行囊里仍有恢复品")
	var consume := _find_consume_button(main, pill.display_name)
	assert_not_null(consume)
	if consume != null:
		assert_true(consume.disabled, "终局恢复品应可见但不可按")
		assert_eq(consume.text, String(SkeletonBattleLog.UI["consume_terminal"]) % [pill.display_name, 1],
			"终局按钮必须说已终止，不能把 total gate 误报成两维已满")
		assert_false(consume.text.contains("已满"), "温饱为 0 的终局不得与‘温饱已满’自相矛盾")
	var before: String = StateHash.of(main.game_state())
	main._on_consume_requested(pill.id)
	assert_push_error("本局已终止")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_owned_count(main, pill.id), 1, "绕过 disabled 发信号也不得扣库存")
	main._on_equip_requested(gear.id)
	assert_push_error("本局已终止")
	assert_eq(StateHash.of(main.game_state()), before, "终局不只挡恢复，也挡其它写入动作")


## **一份 hp 归 0 但行囊里有药的存档，能靠那瓶药爬回来**（D-4b 交付的恢复通道，端到端）。
##
## **⚠ D-13 改名并拆成两条，因为原来那一条是「断言被失败值满足」的又一个实例**：它原名
## `test_a_spent_save_can_climb_back_out_of_the_death_spiral`，自称证明「死局有出路」——但它
## **自己先把药注入了行囊**再把血设成 0，于是证明的其实只是「有药能服」。**「无药的死档能不能找到药」
## 它一个字都没测**，而那才是「死局」这个词的意思。更糟的是：在 D-13 之前，无药死档**真的**能一路
## 出行+搜刮下去（HP=0 免费吸收态），于是这条测试的名字在描述一件与代码无关的事。
## 现在拆成两条，各自只说自己证明得了的话：
##   · 本条 = **有药 → 能翻身**（原测试真正覆盖的那一半，名字改成它实际测的东西）；
##   · `test_a_spent_bag_with_no_medicine_is_named_a_dead_end` = **无药 → 确实是死局，且 UI 如实说明**。
func test_a_spent_save_with_medicine_can_climb_back_out() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var heal := int(pill.consume_effects["hp"])
	var main := _boot_legacy_world()
	main._on_world_requested()
	# **X6：先把上限折到底**——否则 0 血那一屏挂的是「服药**或勉强起身**」那一档，
	# 而本条要证的是「药是出路」，得让药成为**唯一**的出路才说得清（同下一条的处理）。
	_grind_cap_to_the_floor(main)
	_arrange_owned(main, pill.id)
	_arrange_hp(main, 0)
	_refresh_world(main)
	var curable_mark := String(SkeletonBattleLog.UI["hp_spent"])
	assert_true((main.current_screen().get_node("%DayLabel") as Label).text.contains(curable_mark),
		"前提：0 血 + 行囊里有药 那一屏挂的是「力竭 · 服药方可再行」（**不是**死局那一档）")
	assert_false((main.current_screen().get_node("%DayLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["hp_dead_end"])),
		"前提：有药就不该被说成死局（两档文案必须分得开，否则本条与下一条测的是同一件事）")

	_press_consume_button(main, pill.display_name)

	# **X6 起这里要夹一层上限**：上限被折到底之后（24），一瓶回 30 的药会**溢出**——这不是本条的
	# 被测行为，而是 X6 的一个真实推论（旧伤越重，大药越浪费；世界屏那颗按钮本来就会把浪费量印出来）。
	# 夹取权威仍是 `heal_deltas`，测试不另抄一份规则，只用 `mini` 表达「回到 heal 或上限，取小」。
	var cap := SkeletonGameState.player_hp_max(main.game_state())
	assert_eq(SkeletonGameState.player_hp(main.game_state()), mini(heal, cap),
		"0 血服一瓶回 %d 点、夹到上限 %d（不是仍旧 0）" % [heal, cap])
	assert_false((main.current_screen().get_node("%DayLabel") as Label).text.contains(curable_mark),
		"力竭提示应消失 —— 这就是「有药就有出路」的肉眼形式")
	# **翻身的可操作证据**（D-13）：不只是提示消失了，而是**动作真的解禁了**——回了血之后邻接按钮
	# 从 disabled 变回可按。没有这一半，「爬回来」只是换了一行字。
	for button in _map_buttons(main.current_screen()):
		assert_false(button.disabled,
			"回血之后邻接按钮应重新可按（力竭闸解除），得到 '%s' 仍是 disabled" % [button.accessibility_name])


## DEMO-V1-RECOVERY-1：同一条恢复结算必须能从败局首屏的新入口完成，而不只从长行装区完成。
func test_spent_first_screen_medicine_uses_the_existing_main_consume_path() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill)
	if pill == null:
		return
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, pill.id)
	_arrange_hp(main, 0)
	_refresh_world(main)
	var panel := main.current_screen().get_node("%RecoveryPanel") as PanelContainer
	var actions := main.current_screen().get_node("%RecoveryActions") as VBoxContainer
	assert_true(panel.visible)
	var buttons: Array[Button] = []
	for child in actions.get_children():
		if child is Button and String((child as Button).get_meta("item_id", "")) == pill.id:
			buttons.append(child as Button)
	assert_eq(buttons.size(), 1)
	if buttons.is_empty():
		return
	var before_count := _owned_count(main, pill.id)
	buttons[0].pressed.emit()
	assert_gt(SkeletonGameState.player_hp(main.game_state()), 0,
		"首屏服药必须走真 reducer 恢复气血")
	assert_eq(_owned_count(main, pill.id), before_count - 1,
		"同一批 reducer 必须只扣一瓶")
	assert_false((main.current_screen().get_node("%RecoveryPanel") as PanelContainer).visible,
		"恢复到可行动状态后临时面板必须收起")
	assert_false((main.current_screen().get_node("%Rally") as Button).visible,
		"可行动后不可残留永久折损入口")


## **原测试假装覆盖、实际从没测过的那一半（D-13）**：行囊里**一件恢复品都没有**的 0 血存档 —— 世界屏
## 必须**明说这是死局**并说明玩家能做什么（重开一局），而不是写一句模棱两可的鼓励话。
##
## **判别力从哪来**：同一份 fixture 上「无药」与「有药」必须产出**两句不同的话**。若有人把死局那句改回
## 「力竭，再战必败」这种既不说动不了、也不说没出路的文案，或干脆两档合一，本条当场红
## （变异实测见报告：删掉 `_refresh_day_and_vitals` 里的 `_has_cure()` 分支 → 红）。
## **不断言中文字面量**：一律经 const 符号引用（同全 lab 纪律），故改文案不会假红，删分支才会红。
func test_a_spent_bag_with_no_medicine_is_named_a_dead_end() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var dead_end := String(SkeletonBattleLog.UI["hp_dead_end"])
	var curable := String(SkeletonBattleLog.UI["hp_spent"])
	assert_ne(dead_end, curable, "前提：两档力竭文案不是同一句话（是同一句 = 这条测试什么也没测）")

	var main := _boot_legacy_world()
	main._on_world_requested()
	# **X6 把「死局」的判据收紧成「无药**且**起不来」**（此前只看「无药」）。空行囊 + 0 血在 X6 之后
	# 还有一条明码标价的出路，把它说成死局就是**假话** —— 且是会让玩家直接关掉游戏的那种假话。
	# 故先把上限折到底，再断言死局。
	_grind_cap_to_the_floor(main)
	_arrange_hp(main, 0)                      # 行囊空着 + 上限折到底——这才是「无药死档」
	_refresh_world(main)

	var text := (main.current_screen().get_node("%DayLabel") as Label).text
	assert_true(text.contains(dead_end), "无药的 0 血档必须被明说成死局，得到 '%s'" % [text])
	assert_false(text.contains(curable), "无药时不得挂「服药方可再行」——那是句假话，得到 '%s'" % [text])
	# 死局是**真的**死局：四组世界动作全部按不动（不是「文案吓唬人、其实还能刷」）。
	for button in _map_buttons(main.current_screen()):
		assert_true(button.disabled, "死局屏上邻接按钮须 disabled")
	assert_true((main.current_screen().get_node("%Scavenge") as Button).disabled, "死局屏上搜刮须 disabled")

	# **对照：捡到一瓶药，同一屏立刻改口**（没有这一半，上面两条会被「屏永远只会说死局」满足）。
	_arrange_owned(main, pill.id)
	_refresh_world(main)
	var text2 := (main.current_screen().get_node("%DayLabel") as Label).text
	assert_true(text2.contains(curable), "行囊里有药之后应改口为「服药方可再行」，得到 '%s'" % [text2])
	assert_false(text2.contains(dead_end), "有药就不再是死局，得到 '%s'" % [text2])


## **变异钉①（回血夹取）**：残血一点时嗑一瓶大药，血量必须**恰好**是上限，不能超过。
## 超过的后果不是崩：`is_valid` 不校验 hp ≤ hp_max，世界屏会照实显示「气血 149/120」、
## `is_wounded` 从此永远为假，而超额血会存进档、跨场累积。
## **变异实测**：去掉 `SkeletonGameState.heal_deltas` 里 `clampi` 的上界 → 本条转红。
## 三个数互不相等：正确 = hp_max / 不夹 = hp_max−1+heal / 没做 = hp_max−1。
func test_consuming_at_one_hp_below_full_cannot_overheal() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var heal := int(pill.consume_effects["hp"])
	assert_gt(heal, 1, "前提：治疗量 > 1，否则「夹住」与「不夹」在这份 fixture 上是同一个数")
	var main := _boot_legacy_world()
	main._on_world_requested()
	var hp_max := SkeletonGameState.player_hp_max(main.game_state())
	_arrange_owned(main, pill.id)
	_arrange_hp(main, hp_max - 1)
	_refresh_world(main)

	_press_consume_button(main, pill.display_name)

	assert_eq(SkeletonGameState.player_hp(main.game_state()), hp_max,
		"须恰好回到上限 %d（不夹会是 %d，没生效会是 %d）" % [hp_max, hp_max - 1 + heal, hp_max - 1])
	assert_true(SkeletonGameState.is_valid(main.game_state()), "仍是合法 GameState")


## **变异钉②（两条 delta 必须同一批 apply）**：把回血那条的落点弄坏（`player.stats` 变成数组 →
## Reducer 导航到中间段就拒），整批放弃 → **药必须还在**。
## 拆成两批 apply 时，第一批（消耗）会先落地 → 药没了血没回 —— 而这个半成功状态「看着完全合法」
## （`is_valid` 不校验 owned 与 hp 的任何关系），没有任何一环会对它表态。
## **变异实测**：把 `_on_consume_requested` 改成先 apply 消耗、再 apply 回血 → 本条转红（owned 变 0）。
func test_consume_and_heal_land_in_one_batch_so_a_rejected_heal_cannot_eat_the_pill() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, pill.id)
	# 弄坏回血那条 delta 的落点；同时抬高上限，让「满血闸」放行（stats 读不到时 player_hp 退回出生值）。
	var player: Dictionary = main.game_state()["player"]
	player["stats"] = []
	player[SkeletonGameState.PLAYER_HP_MAX_KEY] = 200

	main._on_consume_requested(pill.id)

	assert_push_error("非对象")        # Reducer 拒了回血那条（中间段 'stats' 不是对象）
	assert_push_error("Reducer 拒绝")  # Main 把整批当失败处理，停在原状态
	assert_eq(_owned_count(main, pill.id), 1,
		"回血被拒 → 药也不能少（两条 delta 必须同一批 apply；拆成两批就是「药没了血没回」）")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "失败也要回世界屏（按了必须有反应）")


## **变异钉④（满血不给嗑）**：满血时发 `consume_requested`（绕过 disabled 的按钮）→ fail-loud
## 停在原状态。**否则就是白烧一瓶药**：`consume` 照常 −1，而回血 delta 是空的。
## **变异实测**：去掉 `consume_deltas` 里的满血闸 → 药被扣掉、本条转红。
func test_consuming_at_full_hp_is_refused_so_no_pill_is_wasted() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, pill.id)
	_refresh_world(main)   # 新游戏就是满血
	var before := StateHash.of(main.game_state())

	main.current_screen().consume_requested.emit(pill.id)   # 按钮是 disabled 的，直发信号绕过它

	assert_push_error("气血已满")
	assert_push_error("服用")
	assert_eq(StateHash.of(main.game_state()), before, "满血服药不得改变 state（血没变、药也没少）")
	assert_eq(_owned_count(main, pill.id), 1, "药必须还在行囊里")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)


## 满血时**按钮仍在、但 disabled**（同 G1 未解锁 build 的处理：让玩家知道有这条路、也知道此刻
## 为什么按不动，而不是把按钮藏起来 → 免得他以为「这游戏没有恢复手段」）。受伤后当场变可按。
func test_consume_button_is_there_but_disabled_at_full_hp() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, pill.id)
	_refresh_world(main)

	var full := _find_consume_button(main, pill.display_name)
	assert_not_null(full, "满血时「服用」按钮仍须在（假按钮纪律的反面：不藏，只禁用）")
	if full != null:
		assert_true(full.disabled, "满血时它须是 disabled 的")

	_arrange_hp(main, 50)
	_refresh_world(main)

	var wounded := _find_consume_button(main, pill.display_name)
	assert_not_null(wounded, "受伤后按钮仍在")
	if wounded != null:
		assert_false(wounded.disabled, "受伤后同一个按钮须变可按")
		assert_true(wounded.text.contains(str(int(pill.consume_effects["hp"]))),
			"可按时文案要报出这一瓶回多少气血，得到 '%s'" % [wounded.text])


## Main 下推给世界屏的那一行「可服用」数据（找不到 → `{}`）。**走 `world_context` 这个唯一构造点**
## （D3），不去读屏里的私有成员 —— 同 test_shot_runner 那几道下推同源门的口径。
func _consume_row(main: SkeletonMain, item_id: String) -> Dictionary:
	var ctx := SkeletonMain.world_context(main.game_state(), {}, SkeletonGameState.load_item_defs())
	for e in (ctx["consumables"] as Array):
		if String((e as Dictionary).get("id", "")) == item_id:
			return e
	return {}


## **X3：屏上写的「浪费」必须与真喝下去之后蒸发掉的那一截逐位相等。**
##
## **为什么这一条比「按钮上有没有字」重要得多**：显示与结算是两套代码，两边各自的单测都可以全绿，
## 而两边说的不是一回事 —— 玩家据以做决定的偏偏是显示那一边。X2 那整份报告的教训就是这个形状
## （测量是真的，解读是错的）。
##
## **判据写成差值形式**：`真回上来的血 == 按钮写的回血量 − 按钮写的浪费量`，逐个缺口验。
## 差值形式天然把 no-op 排除在外：`waste` 恒 0 时前三格对不上，恒 = `heal` 时四格全对不上。
## 另有一条「前提」断言钉住分母（`真回上来的 == mini(回血量, 缺口)`），免得两边一起是 0 也算通过。
## **它把这个读数焊在 `SkeletonGameState.heal_deltas` 的上界夹取上**：任何一侧改了规则而另一侧没跟，
## 本条当场红 —— 而两侧各自的单测都不会。
func test_the_waste_reading_equals_what_the_dose_actually_loses() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var heal := int(pill.consume_effects["hp"])
	assert_gt(heal, 2, "前提：回血量 > 2（否则下面几个缺口彼此分不开），得到 %d" % [heal])
	var main := _boot_legacy_world()
	main._on_world_requested()
	var hp_max := SkeletonGameState.player_hp_max(main.game_state())
	for g in [1, heal - 1, heal, heal + 7]:
		var gap := int(g)
		_arrange_owned(main, pill.id)              # 每一格都重新摆一瓶（上一格已经喝掉了）
		_arrange_hp(main, hp_max - gap)
		_refresh_world(main)

		var row := _consume_row(main, pill.id)
		assert_false(row.is_empty(), "缺口 %d：下推的可服用表里该有这瓶药" % [gap])
		if row.is_empty():
			continue
		assert_eq(int(row.get("waste", -1)), maxi(heal - gap, 0),
			"缺口 %d：浪费量该是 %d（回血 %d 塞进 %d 的缺口）" % [gap, maxi(heal - gap, 0), heal, gap])

		var before := SkeletonGameState.player_hp(main.game_state())
		_press_consume_button(main, pill.display_name)
		var landed := SkeletonGameState.player_hp(main.game_state()) - before
		assert_eq(landed, mini(heal, gap),
			"前提（差值的分母）：缺口 %d 时这一口真正补上来的应是 %d 点，得到 %d" % [gap, mini(heal, gap), landed])
		assert_eq(landed, int(row.get("heal", -1)) - int(row.get("waste", -1)),
			"缺口 %d：屏上写着「回气血 %d · 浪费 %d」，而真喝下去只回了 %d 点 —— 显示在骗人"
				% [gap, int(row.get("heal", -1)), int(row.get("waste", -1)), landed])
		await get_tree().process_frame # A26 single-flight releases only after refreshed controls exist.


## **X3：下推的存量是「还有几瓶」，不是「有没有」。** 世界屏那一行与每颗服用按钮都读它，
## 而它此前根本不存在（X2 的观察面白名单 `OBSERVABLE_CTX_KEYS` 把 `medicines` 记成「无 count」，
## 记的就是这个缺口）。**判据是三个不同的持有量给出三个不同的数** —— 写死成 1 / 写成 `has()` 的 0-1
## 都过不去；同时钉住**墓碑键（计数 0）根本不该出现在表里**（D-4a 的既定语义，本键不得把它复活）。
func test_the_pushed_stock_is_a_count_not_a_flag() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_hp(main, 50)   # 残血 → 排除「满血时表里没有它」这个混淆解释
	var seen: Array = []
	for n in [1, 2, 7]:
		((main.game_state()["inventory"] as Dictionary)["owned"] as Dictionary)[pill.id] = int(n)
		var row := _consume_row(main, pill.id)
		assert_eq(int(row.get("count", -1)), int(n), "持有 %d 件时下推的 count 该是 %d" % [n, n])
		seen.append(int(row.get("count", -1)))
	assert_eq(seen, [1, 2, 7], "三个不同的持有量必须给出三个不同的数（写死成 1 或退化成 0/1 都在这里红）")
	_arrange_tombstone(main, pill.id)
	assert_true(_consume_row(main, pill.id).is_empty(),
		"计数 0 的墓碑键不得因为「现在要报存量了」而重新出现在可服用表里（会变成「服用 … ×0」的假按钮）")


## **变异钉③（墓碑键）**：计数为 0 的键是「曾经有过、现在没有」，**不得**再出现在
## 「可配上 / 可参悟 / 可服用」三张候选表里 —— 那是按下去就被 ledger fail-loud 的假按钮。
## **变异实测**：去掉 `_equip_choices`/`_learn_choices`/`_consume_choices` 里的 `_holds` 跳过 →
## 三种按钮全部重新出现，本条转红。
func test_tombstone_keys_are_never_offered_again() -> void:
	var gear := _first_equippable()
	var manual := _manual_teaching(String(SkeletonGameState.BUILD_UNLOCK_SKILL["npc.qinghe.chen_yu.control"]))
	var pill := _first_consumable(true)
	assert_not_null(gear, "前提：目录里有可装备物")
	assert_not_null(manual, "前提：目录里有秘籍")
	assert_not_null(pill, "前提：目录里有恢复品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_hp(main, 50)   # 受伤 → 排除「服用按钮只是因为满血才没出现」这个混淆解释
	for id in [gear.id, manual.id, pill.id]:
		_arrange_tombstone(main, String(id))
	_refresh_world(main)

	var equip_box := main.current_screen().get_node("%EquipBox") as VBoxContainer
	var buttons: Array = []
	for c in equip_box.get_children():
		if c is Button and not c.has_meta("market_side"):
			buttons.append((c as Button).text)
	assert_eq(buttons.size(), 0, "行装区不该有任何按钮（三件东西都只剩墓碑），却有：%s" % [buttons])
	# **不能只断言「参悟区恰 1 个子节点」**：墓碑秘籍重新冒出来时那也是 1 个（一个按钮顶替了那行说明）
	# —— 断言会被失败值满足（本棒自查时实测踩到）。故数的是**按钮**，不是子节点。
	var learn_box := main.current_screen().get_node("%LearnBox") as VBoxContainer
	var learn_buttons: Array = []
	for c in learn_box.get_children():
		if c is Button:
			learn_buttons.append((c as Button).text)
	assert_eq(learn_buttons.size(), 0, "参悟区不该有任何按钮（那本秘籍只剩墓碑），却有：%s" % [learn_buttons])
	assert_eq(learn_box.get_child_count(), 1, "参悟区应只剩那一行「无待参悟秘籍」的说明")
	assert_null(_find_consume_button(main, pill.display_name), "用光的药不该还能服用")
	# 「行囊 N 件」是**求和**，0 计数贡献 0 —— 墓碑不会让它显示「持有 0 件某物」。
	assert_true((main.current_screen().get_node("%HudResources") as Label).text.contains("行囊 0"),
		"行囊件数应是 0（三个墓碑各贡献 0），得到 '%s'" % [
			(main.current_screen().get_node("%HudResources") as Label).text])


## 无恢复效果的消耗品（毒药粉那类 v1 无使用通道的纯库存 token）**不出「服用」按钮**：
## `LtLootLedger.consume` 对它返回 `[]` 不产 delta（刻意的，不白烧玩家的东西），出按钮就是假按钮。
func test_a_consumable_without_effects_is_not_offered_for_use() -> void:
	var token := _first_consumable(false)
	assert_not_null(token, "前提：内容库里有一件无效果的消耗品（毒药粉那类纯库存 token）")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, token.id)
	_arrange_hp(main, 50)
	_refresh_world(main)
	assert_null(_find_consume_button(main, token.display_name),
		"无效果的消耗品不该出「服用」按钮（按了什么也不会发生 = 假按钮）")


## 目录里没有的 item → fail-loud 停在原状态、不崩、仍回世界屏（同装备/参悟失败路径的纪律）。
func test_consume_unknown_item_stays_put() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := StateHash.of(main.game_state())
	main._on_consume_requested("item.consumable.does_not_exist")
	assert_push_error("不在物品目录")
	assert_eq(StateHash.of(main.game_state()), before, "未知消耗品的服用请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "失败也要回世界屏（按了必须有反应）")


## 非消耗品在消费内容预检时明确拒绝；不进入事务或用非法目录刷新当前界面。
func test_consuming_a_non_consumable_fails_loud() -> void:
	var gear := _first_equippable()
	assert_not_null(gear, "前提：物品目录里至少有一件可装备的物品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, gear.id)
	_arrange_hp(main, 50)
	var before := StateHash.of(main.game_state())
	var screen := main.current_screen()
	var receipt: Dictionary = (main.get("_qinghe_consume_receipt") as Dictionary).duplicate(true)

	main._on_consume_requested(gear.id)

	assert_push_error("不可服用")
	assert_eq(StateHash.of(main.game_state()), before, "非消耗品的服用请求不得改变 state")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_same(main.current_screen(), screen, "early content rejection retains the existing screen")
	assert_eq(main.get("_qinghe_consume_receipt"), receipt)
	assert_false(bool(main.get("_consume_pending")))


## 服药结果跨实例存活（冷启动近似）：嗑一瓶 → 杀实例 → 新实例读档 → 血量与墓碑键都还在。
func test_healed_hp_and_the_tombstone_persist_across_instances() -> void:
	var pill := _first_consumable(true)
	assert_not_null(pill, "前提：内容库里至少有一件有恢复效果的消耗品")
	var heal := int(pill.consume_effects["hp"])
	var a := _boot_legacy_world()
	a._on_world_requested()
	_arrange_owned(a, pill.id)
	_arrange_hp(a, 40)
	_refresh_world(a)
	_press_consume_button(a, pill.display_name)
	remove_child(a)
	a.free()

	var b := _resume_legacy_world()
	b._on_world_requested()
	assert_eq(SkeletonGameState.player_hp(b.game_state()), 40 + heal, "重启后血量应是嗑过药的那个数")
	assert_eq(_owned_count(b, pill.id), 0, "重启后墓碑键仍在（计数 0，不是被删掉）")


## Main 接了世界屏的 consume_requested，换屏时也断开（防幽灵服药 —— 只连不断 = 旧屏帧尾前仍能改状态）。
func test_main_wires_and_disconnects_consume_requested() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.consume_requested.is_connected(main._on_consume_requested), "Main 未接 consume_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.consume_requested.is_connected(main._on_consume_requested),
		"换屏后旧世界屏 consume_requested 未断开")


# ---------- SE2-M4：单件交易 → 同源报价 → 原子 reducer → 瞬态回执 ----------


func _arrange_coin(main: SkeletonMain, amount: int) -> void:
	main.game_state()[SkeletonGameState.COIN_KEY] = amount


func _market_button(main: SkeletonMain, side: String, item_id: String) -> Button:
	for child in (main.current_screen().get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Button and String(child.get_meta("market_side", "")) == side \
				and String(child.get_meta("item_id", "")) == item_id:
			return child as Button
	return null


func _equip_box_has_text(main: SkeletonMain, needle: String) -> bool:
	for child in (main.current_screen().get_node("%EquipBox") as VBoxContainer).get_children():
		if child is Label and (child as Label).text.contains(needle):
			return true
	return false


func test_market_projection_has_exact_real_buy_catalog_and_signal_carries_no_price() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_coin(main, 100)
	_refresh_world(main)
	var ctx: Dictionary = SkeletonMain.world_context(
		main.game_state(), {}, SkeletonGameState.load_item_defs())
	var rows: Array = (ctx["market"] as Dictionary)["buy_rows"]
	var ids: Array = []
	for row in rows:
		ids.append(String((row as Dictionary)["item_id"]))
	assert_eq(ids, ["item.consumable.huipo_dan", "item.consumable.jinchuang_yao",
		"item.consumable.qinghe_shaobing"],
		"真实买入货目只能由已有 consumable+effects+nonillegal 内容推得")
	var first: Dictionary = rows[0]
	var keys: Array = first.keys()
	keys.sort()
	assert_eq(keys, ["allowed", "display_name", "equipped_count", "item_id", "owned",
		"reason", "sellable_count", "side", "unit_price"],
		"Main/world public row DTO must match the frozen contract exactly")
	assert_eq(String(first["side"]), SkeletonMarket.SIDE_BUY)
	assert_true(bool(first["allowed"]))

	var poor_ctx: Dictionary = SkeletonMain.world_context(
		SkeletonGameState.new_game(), {}, SkeletonGameState.load_item_defs())
	var poor_row: Dictionary = ((poor_ctx["market"] as Dictionary)["buy_rows"] as Array)[0]
	assert_false(bool(poor_row["allowed"]))
	assert_eq(String(poor_row["reason"]), SkeletonMarket.REASON_INSUFFICIENT_COIN)

	var world := main.current_screen()
	watch_signals(world)
	var button := _market_button(main, SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao")
	assert_not_null(button)
	assert_false(button.disabled)
	button.pressed.emit()
	assert_signal_emitted_with_parameters(world, "market_requested",
		[SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao"])


func test_market_buy_then_sell_commits_two_atomic_legs_and_receipt_is_transient() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_coin(main, 100)
	main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] = {
		"world": "123456789", "loot": "-42"}
	assert_true(SkeletonGameState.is_valid(main.game_state()))
	_refresh_world(main)
	var before_cursors: Dictionary = main.game_state().get(
		SkeletonGameState.RNG_CURSORS_KEY, {}).duplicate(true)
	var item_id := "item.consumable.jinchuang_yao"
	var buy := _market_button(main, SkeletonMarket.SIDE_BUY, item_id)
	assert_not_null(buy)
	buy.pressed.emit()
	assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 94)
	assert_eq(_owned_count(main, item_id), 1)
	assert_true(_equip_box_has_text(main, "钱 100→94"), "apply 成功后才应出现精确回执")
	var receipt: Dictionary = (main.current_screen() as SkeletonWorldScreen)._market["receipt"]
	assert_eq(String(receipt["side"]), SkeletonMarket.SIDE_BUY)
	assert_eq(String(receipt["item_id"]), item_id)
	assert_eq(int(receipt["quantity"]), 1)
	assert_eq(int(receipt["unit_price"]), 6)
	assert_eq(int(receipt["coin_before"]), 100)
	assert_eq(int(receipt["coin_after"]), 94)
	assert_true(SkeletonGameState.is_valid(main.game_state()))
	assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}), before_cursors,
		"交易零 RNG")
	assert_true(main.has_save(), "成交须存盘")

	_refresh_world(main)
	assert_false(_equip_box_has_text(main, "钱 100→94"), "无关刷新要清掉一次性回执")
	var sell := _market_button(main, SkeletonMarket.SIDE_SELL, item_id)
	assert_not_null(sell)
	assert_false(sell.disabled)
	sell.pressed.emit()
	assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 98,
		"真实市况 A=9000 下 ask 6 / bid 4，往返严格亏 2")
	assert_eq(_owned_count(main, item_id), 0)
	assert_true(_equip_box_has_text(main, "钱 94→98"))


func test_market_rejected_second_leg_keeps_state_and_never_promotes_a_receipt() -> void:
	var state: Dictionary = SkeletonGameState.new_game()
	state[SkeletonGameState.COIN_KEY] = 100
	state[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "123456789", "loot": "-42"}
	assert_true(SkeletonGameState.is_valid(state))
	var item_id := "item.consumable.jinchuang_yao"
	var plan: Dictionary = SkeletonMarket.plan(state, item_id, SkeletonMarket.SIDE_BUY)
	var broken_deltas: Array = (plan["deltas"] as Array).duplicate()
	broken_deltas[1] = WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(
			["inventory", "owned", item_id, "invalid_child"]),
		"op": "set", "value": 1,
		"source_system": "test", "reason": "force_second_leg_rejection",
	})
	assert_not_null(broken_deltas[1])
	var broken_plan := {"deltas": broken_deltas, "settlement": plan["settlement"]}
	var before_hash: String = StateHash.of(state)
	var before_cursors: Dictionary = state[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
	assert_null(SkeletonMain._commit_market_plan(state, broken_plan),
		"a rejected second asset leg must return no state and no promotable settlement")
	assert_push_error("Reducer: target_path")
	assert_push_error("Reducer 拒绝整笔交易")
	assert_eq(StateHash.of(state), before_hash,
		"Reducer batch rejection must roll back the already-valid coin leg")
	assert_eq(state[SkeletonGameState.RNG_CURSORS_KEY], before_cursors,
		"failed settlement must preserve a non-empty RNG snapshot")


func test_illicit_liquidation_projection_intent_commit_and_receipt_are_single_source() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var item_id := "item.consumable.duyao_fen"
	main.game_state()["player_tile"] = "tile.qinghe.blackwind_foothill"
	((main.game_state()["inventory"] as Dictionary)["owned"] as Dictionary)[item_id] = 1
	main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] = {
		"world": "123456789", "loot": "-42"}
	assert_true(SkeletonGameState.is_valid(main.game_state()))
	_refresh_world(main)
	var before_cursors: Dictionary = main.game_state()[
		SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
	var ctx: Dictionary = SkeletonMain.world_context(main.game_state(),
		SkeletonGameState.load_crime_defs(), SkeletonGameState.load_item_defs())
	var rows: Array = (ctx["market"] as Dictionary)["liquidation_rows"]
	assert_eq(rows.size(), 1)
	var row: Dictionary = rows[0]
	var keys: Array = row.keys()
	keys.sort()
	assert_eq(keys, ["allowed", "consequence_available", "crime_id", "display_name",
		"equipped_count", "item_id", "law_heat_delta", "owned", "reason", "sellable_count", "side",
		"unit_price", "wanted_delta"])
	assert_eq(String(row["side"]), SkeletonMarket.SIDE_LIQUIDATE)
	assert_eq(int(row["unit_price"]), 1)
	assert_eq(int(row["wanted_delta"]), 20)
	assert_eq(int(row["law_heat_delta"]), 500)
	assert_true(bool(row["consequence_available"]))
	assert_true(bool(row["allowed"]))

	var world := main.current_screen()
	watch_signals(world)
	var button := _market_button(main, SkeletonMarket.SIDE_LIQUIDATE, item_id)
	assert_not_null(button)
	assert_false(button.disabled)
	assert_string_contains(button.text, "得 1")
	assert_string_contains(button.text, "罪值+20")
	assert_string_contains(button.text, "热度+500")
	button.pressed.emit()
	assert_signal_emitted_with_parameters(world, "market_requested",
		[SkeletonMarket.SIDE_LIQUIDATE, item_id])
	assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 1)
	assert_eq(_owned_count(main, item_id), 0)
	var wanted: Dictionary = main.game_state()["wanted"]
	assert_eq(int(wanted["wanted_points"]), 20)
	assert_eq(int(wanted["bounty"]), 50, "own bounty is post-state liability, not payout")
	assert_eq(wanted["crimes"], ["crime#000001"])
	assert_eq(wanted["heat_by_faction"], {"faction.six_doors": 20})
	assert_eq(int((((main.game_state()["world"] as Dictionary)["tiles"] as Dictionary)
		["tile.qinghe.blackwind_foothill"] as Dictionary)["law_heat"]), 500)
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY], before_cursors)
	assert_true(_equip_box_has_text(main, "钱 0→1"))
	assert_true(_equip_box_has_text(main, "罪值 20"))
	assert_true(_equip_box_has_text(main, "热度 500"))
	var receipt: Dictionary = (main.current_screen() as SkeletonWorldScreen)._market["receipt"]
	assert_eq(String(receipt["crime_instance_id"]), "crime#000001")
	assert_eq(int(receipt["bounty_after"]), 50)
	assert_true(main.has_save())
	_refresh_world(main)
	assert_false(_equip_box_has_text(main, "钱 0→1"), "liquidation receipt is transient")


func test_illicit_commit_gate_contains_exactly_one_reducer_apply() -> void:
	var source: String = FileAccess.get_file_as_string("res://labs/skeleton_lab/main.gd").replace("\r\n", "\n")
	var start: int = source.find("static func _commit_liquidation_plan")
	var finish: int = source.find("\n\n## 服一瓶药", start)
	assert_gte(start, 0)
	assert_gt(finish, start)
	var body: String = source.substr(start, finish - start)
	assert_eq(body.count("Reducer.apply("), 1,
		"asset and CrimeLedger legs must never split into separate commits")
	assert_gte(body.find("return {\"state\": next, \"settlement\": receipt}"), 0,
		"receipt is promoted only after the single apply and post-state gates")


func test_main_wires_and_disconnects_market_requested() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.market_requested.is_connected(main._on_market_requested))
	main.goto(SkeletonScreen.MENU)
	assert_false(world.market_requested.is_connected(main._on_market_requested),
		"换屏后旧世界屏不得保留幽灵交易入口")


# ---------- 18) charter 核心乐趣验证句 → 可跑的断言 ----------
#
# 「我为了打一个 boss，愿意去……换一套 build……」——**这句话只有在「不换 build 打不过、换了就打得过」
# 时才成立**。下面把它变成一组 seed 上的胜率读数。
#
# **为什么是一组 seed 而不是单 seed**：单 seed 是碰运气，随便挑一个都能编出想要的故事；一组 seed 上的
# 胜场数才是「这套 build 行不行」的说法。
# **判据写成有余量的阈值而非等号**：boss 平衡是 provisional（S5 定标后未再调参），战斗常量任何一次
# retune 都会挪动读数——阈值留够余量，让这条门只在**结论真的翻转**时才红，而不是每次微调都假红。
#
# **G1 补上了这句话的前半截**：S3 版只证明了「换 build 能翻盘」，而当时四套 build 第 0 天全部免费可选
# —— 「愿意去**刷一个地点**」在结构上是空的。现在克制 build 吊在「破庙掉表里的雷音拳谱」后面，
# 于是整句话（刷一个地点 → 找到线索 → 换一套 build → 打赢 boss）才第一次成立。
#
# ---------------------------------------------------------------------------------------------
# **FF1（2026-08-01）把这一节测量的那个「玩家」换掉了 —— 从一个不穿装备的人，换成第 0 天真实的那个人。**
#
# 病灶（`docs/journal/2026-08-01-the-gate-said-in-writing-it-was-safe.md` §三）：`_boss_wins_for` 自称
# 「走玩家真实会走的装配路径」，**而它不传 `inventory`** —— 装备投影通道 `116fd7d`（22:33）落地、
# 这条断言 `d72dded`（23:24）写下，**相隔 51 分钟，通道在断言出生前就开着，而断言选择了不用它**。
# 于是它守的是一个「玩家永远不穿装备」的世界，而那个世界只在第 0 天按下第一颗搜刮按钮之前存在过。
#
# **FF1 实测（seed 1..20 / 括号内 seed 1..200；两侧都经 `SkeletonMain.world_battle_setup`，
# 即玩家按下「挑战强敌」时 `_enter_world_battle` 调的同一个 static）**：
#
# | build | 裸装（S3 那一版测的） | 穿上第 0 天保底必得的老铁剑 |
# |---|---|---|
# | 通用默认 `chen_yu`         | **6**/20（38.5%） | **15**/20（82.0%） |
# | 控制流 `chen_yu.control`   | **0**/20（0.5%）  | **4**/20（21.0%）  ← 群殴之王，boss 陷阱 |
# | 元素一击 `chen_yu.oneshot` | **20**/20（98.5%）| **20**/20（99.5%） ← 打雷弱点的克制解 |
#
# 裸装那一列与 S3 写下的读数**逐位相同**（6 / 0 / 20 与 38.5% / 0.5% / 98.5%）——
# 即这一节今天变红**不是因为谁 retune 了战斗常量**，是因为测量对象换成了真实的那个玩家。
# 那把剑不是运气：清河镇（出生地）掉表 `loot.qinghe.market_common` 的 `guaranteed[]` 就是它，
# 而「就地搜刮」零天数代价、无前置、新游戏第一屏就摆在那儿。
#
# **于是 charter 那句话的前半截「不换 build 打不过」当时是假的**：起手那套 15/20 = 75%。
# 本节的三条断言据此转红（②默认 15 > 8 · ②b 陷阱 4 > 2 · ④ 差只剩 5 < 10）。
# **红是它的功能**：这条断言存在的意义就是在这句话不再成立时喊出来。**修法是设计/内容决定，不是改阈值。**
#
# **⚠️ 上面那张表与那三条红都是历史，不是现状**（AE2 补，2026-08-02 —— 陈旧事实那一族）：
# NN1（`7d818eb`）把清河镇保底槽从老铁剑换成 `item.curio.zhenlei_fu`（无 `stat_mods`、只授
# `status.thunder_ward`，而 boss 只有一招 neutral 的 `pudao_kan`）⇒ **三条红当场全绿，而门限一个字没动。**
# **今天第 0 天那身对 boss 的读数是逐位 0**：dressed 与 bare 在 9 档入场血 × 3 套 build = 27 格上
# **逐位相同**，n=200 的 hp120 一档是 **77/1/197 = 38.5% / 0.5% / 98.5%**，与上表「裸装」那一列逐位相同。
# ⇒ **FF1 的 ①b 仍然该留着**（内容随时会让那一位重新非 0，那正是它存在的理由），
# **但「①b 绿着」这件事今天不携带任何关于 ②/②b/④ 读数的信息** —— 这是 DD2 那句话的第三个实例：
# **上一次那一位藏在常量里，这一次藏在内容里。**
# ---------------------------------------------------------------------------------------------
#
# 🔴 **AS1（2026-08-02）：这一节的第一句话（第 2229 行）今天只剩半句成立，产品口径撤销了另外半句。**
#
# `PROJECT_CHARTER.md` §核心乐趣验证 2026-08-02 口径修订（用户拍板，第九轮外部评审推到路口）：
# **「换一套 build」从必经降为可选捷径**，并写明 🔴「**不再以『不换就打不过』作为任何门的判据**」。
# 推翻它的是实测而不是措辞（`--loopsim --days 60`，29 格 × 两个不重叠种子窗口，配对 CI + 精确
# McNemar，见 `reports/ae1_*.md`）：**从不换 53.4% / 临阵换 56.9%（只高 3.4pp，区间跨零）/
# 等整条链走完 41.4%（反而更差）。**
#
# **于是本节第 2229-2230 行那句「这句话只有在『不换 build 打不过、换了就打得过』时才成立」
# 是历史，不是现状**（照 `3e8ed5e`／AE2 的先例：原话留在原地 + 标成历史 + 补一句现状）。
# **今天的口径**：换 build 是若干解法之一；验收重心是**可理解性与风格选择**
# ——「玩家看得懂四套各自擅长什么」。
#
# **本节据此退役了两条断言，保留其余九条**，逐条判据写在各自位置上，一句话汇总：
# **「克制 build 在 boss 那一格更强」（相对）仍然为真、仍然值得守；
#   假的只是「所以玩家必须去拿它」（绝对上界）。**
# | 断言 | 判 | 它守的是什么 |
# |---|---|---|
# | ① 第 0 天克制 build 锁着 + 信号绕不过去 | ✅ **留** | 解锁闸这个**机制**还在（`BUILD_UNLOCK_SKILL` + `set_loadout` 的闸），与「必不必经」无关 |
# | ①b 读数取自一个穿着第 0 天那身的玩家 | ✅ **留** | **测量对象**，不是产品主张。它今天守的是 ④a/④b/⑤ 的测量对象（AG2 §A-3 ③：删了它，FF1 怕的那件事没有任何人守） |
# | ② 起手 build 打 boss ≤ 8/20 | 🔴 **退役（删）** | **就是「不换就打不过」本身**。讣告与接手人写在删除处 |
# | ②b 控制流 build 打 boss ≤ 2/20 | ✅ **留** | 控制流**不是「不换」的那一套**（它第 0 天同样锁着），故它说的不是必经，是「群殴之王在 boss 那格是陷阱」= 风格取舍，正是新口径抬上来的那一侧 |
# | ③ 秘籍就在 boss 那格掉表里 | ✅ **留** | 内容接线：这条捷径**有确切去处、找得到**（可理解性），不是「必须去」 |
# | ④ 参悟之后才改得动 | ✅ **留** | 同 ①，机制 |
# | ④a 克制 build ≥ 18/20（满血） | ✅ **留** | 「克制 build 在 boss 那一格更强」的**绝对**那一半，棒书点名仍成立 |
# | ④b 克制 − 起手 ≥ 10/20 | ✅ **留** | 同上的**相对**那一半。⚠️ 它另外**接手了 ② 退役后的可覆盖部分**，见删除处的讣告 |
# | ⑤ 前提（读数确实取自带伤入场的玩家） | ✅ **留** | 测量对象，同 ①b |
# | ⑤ 带伤时起手 build ≤ 8/20 | 🔴 **退役（删）** | 与 ② 同族，且更字面：「带伤也打不过」 |
# | ⑤ 带伤时克制 − 起手 ≥ 10/20 | ✅ **留** | **关于 build 强弱的事实，不是关于「必经」的主张**；且它是全仓唯一抓得住 `7130f8d` 那次真实事故的断言 |
#
# ✅ **integrator 收口（2026-08-04）**：旧名里的 `requires` 已与 `PROJECT_CHARTER.md`
# 同棒退役，现名只陈述剩下的真判据：秘籍路线会解锁一个更强的 boss 选项，但不是通关过路费。
# **它今天仍然走完的那条链是**「刷 → 参悟 → 换 → 更强」，退役掉的只有「**必须**」。
# ---------------------------------------------------------------------------------------------

const CHARTER_SEEDS: int = 20
## 🔴 **`CHARTER_DEFAULT_MAX_WINS: int = 8` 在这里活过 S3→AS1，AS1（2026-08-02）随它那两条断言一起删掉。**
## 它是「起手 build 打 boss 的胜场上界」（S3 写下时裸装实测 6/20，留 +2 的余量到 8/20），
## 即 charter 口径修订撤销掉的那半句「不换 build 打不过」的**数值化身**。
## **完整讣告（当初守什么 / 为什么退役 / 谁接手 / 接手覆盖不到哪一段）写在 ② 原来那个位置**，
## 搜 `【已退役 ②】`。**这条注释存在的唯一理由**：`CHARTER_DEFAULT_MAX_WINS` 被 FF1/AE2 两份报告
## 按名字引用过，grep 它的人必须落在讣告上，而不是落在「查无此符号」上。
## 克制 build 的胜场下界（实测 20/20，留 −2 的余量到 18/20）。
const CHARTER_COUNTER_MIN_WINS: int = 18
## 陷阱 build 的胜场上界（**FF1 新增**）。原文是 `assert_eq(trap, 0)` —— 一个钉在极值上的等号，
## 与本节自己第 2234 行写下的「**判据写成有余量的阈值而非等号**」直接冲突（DD1 在 `counter == 20`
## 上量过同一个病：hp380 时 19/20 转红，**而它红时设计并没有变坏**）。
## 余量取 **+2**，与另外两条门限同一个单位（6→8 / 20→18 都是 ±2），不是挑一个能过的数：
## **今天的真实读数是 4/20，本条照样是红的。**
const CHARTER_TRAP_MAX_WINS: int = 2
const CHARTER_TRAP_BUILD := "npc.qinghe.chen_yu.control"
const CHARTER_COUNTER_BUILD := "npc.qinghe.chen_yu.oneshot"

## **玩家真实站到 boss 面前时的入场气血**（AE2，2026-08-02）。**这个数是量出来的，不是挑的。**
##
## 出处：`reports/raw/mm1/mm1_win{A,B}_boss_{naive,opportunist,rush,swapper}.json` ——
## 四条 boss 策略 × 58 条 run seed × 两个不重叠窗口，`chain.boss_attempt_hp` 一共 **378 次**
## 真实按下「挑战强敌」时的入场气血：**中位 69**、p25 62、p75 120、min 15、max 120；
## **64.6% 的挑战发生在入场血 < 96**（35.4% ≥ 96）。逐策略中位：naive 70 / opportunist 74 /
## rush 66 / swapper 70 —— **四条都落在 61–90 那一档，不是某一条策略的偏好。**
## （MM1 §7.1 报的「中位 65」只数了克制 build 的 46 次，其中 43 次来自 `boss_rush` 一条策略；
## 本常量把分母放大到全部四条策略的全部 378 次。**结论同向、口径更宽。**）
##
## ⚠️ **它不是「最坏情况」，也不是唯一真实的那个状态。同一批数据的另一半必须一起读**：
## **只看「这一局第一次按下挑战键」那 193 次，中位是 120**（naive/opportunist/swapper 三条各 54 次、
## 中位都是 120，只有 `boss_rush` 是 67）——而 GG1 已经量过 **40/58 格是第一次按就赢的**。
## **故满血 120 与带伤 69 是同一条曲线上两个都真实的点**：④a/④b 那一组量的是前者（第一次按），
## 本条量的是后者（全部 378 次的中位）。**两个都留着，才是这条链今天的实况。**
##
## **为什么门限恰好落在这里管用**（不是为了让某条断言红/绿而选的，见本文件同名报告 §C-M6）：
## 实测阶梯（seeds 1..20，第 0 天那身，n=200 括号内）——
## | 入场血 | 起手 | 陷阱 | 克制 | 差 |
## |---|---|---|---|---|
## | 120 | 6 (38.5%) | 0 (0.5%) | **20** (98.5%) | 14 |
## | 96  | 2 (17.0%) | 0 | **18** (91.5%) | 16 |
## | 84  | 1 | 0 | 17 | 16 |
## | 72  | 1 (8.0%)  | 0 | 14 (70.0%) | 13 |
## | **69** | **1** (7.5%) | **0** | **13** (69.0%) | **12** |
## | 60  | 1 | 0 | 13 | 12 |
## | 55  | 1 | 0 | 10 | **9** ← ④b 的 ≥10 在这里断 |
## | 48  | 1 (2.0%)  | 0 | 7 (31.5%) | 6 |
## | 24  | 1 (0.5%)  | 0 | 1 (7.0%)  | 0 ← 钥匙在这里一分不值 |
## → **② 与 ②b 在整条带上都成立且越往下越宽松；④a（克制 ≥18）只在入场血 ≥96 那一段成立；
## ④b（差 ≥10）撑到入场血 60，55 断。** 这三句都是实测，不是推断。
## ⚠️ **AS1（2026-08-02）：上面那句里的「②」今天已经没有对应的断言了** —— 它随 charter 口径修订
## 一起退役（搜 `【已退役 ②】`）。**读数那一列（起手 6/2/1/1/1/1/1/1/1）原样留着**：
## 它今天是一份**事实留档**（「起手 build 在整条血带上都很难打过 boss」），不再是一条判据。
## ②b / ④a / ④b 那三句仍然既是实测也是判据。
##
## ⚠️ **这是写死内容读数的典型风险**：
## 内容一变，69 就不再是那个中位。**它的缓解不是「不会烂」，是「烂了也不至于把断言掀翻」** ——
## 读数在 60..69 整段恒为 13、72 是 14（见上表），故 **±9 点入场血不改变 ⑤ 的任何一条判据**；
## 真正会掀翻它的是「读数曲线本身换了形状」，而那正是 ⑤ 该红的时候。
const CHARTER_WOUNDED_ENTRY_HP: int = 69


## **第 0 天真实可得的那身装备**（FF1）：在出生地按一次「就地搜刮」，再把那张掉表 `guaranteed[]` 里
## **穿得上的**东西穿上。全程走真实链路 —— `%Scavenge` 按钮 → `LtLootSystem.roll` → `Reducer`；
## `_on_equip_requested` → `LtLootLedger.equip` → `Reducer`。返回真正穿上身的那几个 item id。
##
## **为什么只穿 `guaranteed[]`、不穿这一局掷骰掉出来的那件**：保底是**每一局都有**的下界，掷骰件随
## `run_seed` 变（清河镇那张表 5 个 entry、`roll_count` 1）。只认保底 = 这条断言测的是**每个玩家都拿得到
## 的那身**，而不是「这一局恰好掉出来的那身」。代价写明白：本局掷骰另掉了青竹甲，把它也穿上会让起手
## build 从 15/20 变 16/20 —— **方向一致、量级更大，故取保底这一侧是更保守的选择，不是更宽松的。**
##
## ⚠️ **今天这张表的保底里恰好只有 1 件可装备物**（`item.weapon.old_iron_sword`）。故「穿全部保底件」
## 与「穿第一件保底件」在真实内容上**不可区分**（Y1 那条：一个由内容推出来的数，先问真实内容今天能
## 产生几个不同的值）。写成遍历是为了内容长出第二件时自动跟上，**但今天它没有正样本。**
func _arrange_day0_kit(main: SkeletonMain) -> PackedStringArray:
	var out: PackedStringArray = []
	(main.current_screen().get_node("%Scavenge") as Button).pressed.emit()
	var kit: Array = _day0_guaranteed_equippables(main.game_state())
	assert_false(kit.is_empty(),
		"前提：出生地那张掉表的保底里至少有一件穿得上的东西 —— 一件都没有的话，本节测的又是一个不穿装备的玩家")
	for d in kit:
		var item: LtItemDef = d
		# **先判、再穿**：搜刮没给到就在这里以一句人话红掉，而不是让 `_on_equip_requested` 打一条
		# push_error 把用例变成 "Unexpected Error"（X2 那条：门必须活过它自己要抓的那个变异）。
		if _owned_count(main, item.id) < 1:
			assert_true(false, "前提：第 0 天在出生地搜一次应当必得保底件「%s」" % [item.id])
			continue
		main._on_equip_requested(item.id)
		out.append(item.id)
	return out


## 玩家当前所在 tile 的掉表 `guaranteed[]` 里**可装备**的那几件（按内容序，`LtItemDef` 数组）。
## 内容驱动，不硬编码任何 item id —— 掉表改了、物品改了，这里跟着变。
func _day0_guaranteed_equippables(state: Dictionary) -> Array:
	var out: Array = []
	var table_id: String = SkeletonGameState.tile_loot_table_id(state, String(state["player_tile"]))
	if table_id.is_empty():
		return out
	var tables := SkeletonGameState.load_loot_tables()
	if not tables.has(table_id):
		return out
	var defs := SkeletonGameState.load_item_defs()
	for id in (tables[table_id] as LtLootTableDef).guaranteed:
		var item_id: String = String(id)
		if not defs.has(item_id):
			continue
		var d: LtItemDef = defs[item_id]
		if LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			out.append(d)
	return out


## **这一节测的确实是一个穿着装备的玩家**（FF1 的主门）。
##
## 上一次这条 charter 断言失效**不是因为门坏了，是因为它少传了一个参数** —— 而「少传一个参数」这一族
## 挡不住既有那条「我这一侧是不是一份复制品？」：它就是从真身实例化的，只是真身少了一只手。
## 故这里把「测量对象身上真的挂着东西」钉成独立的一条：属性按内容逐键对上、装备授予的词条真的在场。
##
## **期望值手写一遍，不调 `LtBuildAssembler`**（R2-M3 那条：拿被测实现当尺子）。夹取只手写 floor 0
## （`STAT_FLOOR`，装备负项如 speed −1 靠它落地）；`STAT_CAP = 10000` 在今天的内容上够不着，故不镜像。
##
## **变异钉**：`_boss_wins_for` 改回不带 inventory 的装配 / `SkeletonWorldEncounter._augment` 摘掉 /
## 把老铁剑从 `market_common.guaranteed` 挪走 → 本条红，且红字说得出「测的是一个不穿装备的玩家」。
func _assert_measured_on_a_dressed_player(main: SkeletonMain, kit: PackedStringArray) -> void:
	assert_false(kit.is_empty(), "前提：第 0 天那身装备真的穿上了（空 = 下面每一条都会被真空满足）")
	var defs := SkeletonGameState.load_item_defs()
	var base: Dictionary = (main.game_state()["player"] as Dictionary)["stats"]
	var deltas: Dictionary = {}
	var want_status: PackedStringArray = []
	for id in kit:
		var d: LtItemDef = defs[String(id)]
		for k in LtItemDef.STAT_MOD_KEYS:
			if (d.stat_mods as Dictionary).has(k):
				deltas[k] = int(deltas.get(k, 0)) + int(d.stat_mods[k])
		for sid in d.grant_status_ids:
			if not want_status.has(String(sid)):
				want_status.append(String(sid))
	assert_false(deltas.is_empty() and want_status.is_empty(),
		"前提：穿上的这身至少改变一样东西 —— 全 0 的装备会让下面每一条都真空成立")

	var setup := SkeletonMain.world_battle_setup(
		SkeletonGameState.BOSS_ENC, main.game_state(), main._item_defs)
	assert_not_null(setup, "前提：穿着这身能装配出 boss 战")
	var ch: Dictionary = _player_character_of(setup)
	var stats: Dictionary = ch.get("stats", {})
	for k in deltas:
		assert_eq(int(stats.get(k, -1)), maxi(int(base[k]) + int(deltas[k]), 0),
			"这一场里玩家的「%s」应当是「基础 %d + 第 0 天那身 %+d」—— 对不上就说明测的是一个不穿装备的玩家" % [
				k, int(base[k]), int(deltas[k])])
	var got_status: PackedStringArray = []
	for s in (ch.get("statuses", []) as Array):
		got_status.append(String((s as Dictionary).get("status_id", "")))
	for sid in want_status:
		assert_true(got_status.has(sid),
			"第 0 天那身授予的词条「%s」应当挂在这一场的玩家身上，得到 %s" % [sid, got_status])


## 一份 setup 里玩家侧那个单位的 `character` dict（没有玩家侧单位 → 空 dict）。
func _player_character_of(setup: EncounterSetup) -> Dictionary:
	for u in (setup.to_dict()["units"] as Array):
		if String((u as Dictionary)["side"]) == "player":
			return (u as Dictionary)["character"]
	return {}


## 某套 build 在 seed 1..CHARTER_SEEDS 上打赢 boss 几场。
##
## **走的是运行时那一个入口**：`SkeletonMain.world_battle_setup` —— 玩家按下世界屏「挑战强敌」时
## `_on_boss_requested` → `_enter_world_battle` 调的就是这个 static（D3 收口的共用装配路径）。
## 于是触发器解析 + 模板加载 + 玩家状态覆盖 + **装备投影** + 世界叙事名，一步不少，**同源是构造上的
## 而不是靠比对来的**（FF1 改：原文调的是 `SkeletonWorldEncounter.build_setup` 且只传 stats/loadout_id，
## 那一条支路把 `inventory`/`items` 两个入参留空 → 装备永远进不了这一场仗）。
##
## `loadout_id` 覆盖在 state 的副本上（不动 main 手里那份），因为「换 build」在 ② 那一步还没发生。
##
## **`entry_hp`（AE2 追加，默认 −1 = 不动，逐位保持 FF1 那一版的行为）**：把玩家入场气血压到指定值。
## 同样只改副本。**为什么可以直写 `stats.hp` 而不是真去挨一顿打**：`_enter_world_battle` → `advance_after_battle`
## 那条「打完一场血真的掉了、下一场从那个血开打」的端到端由 `test_hp_persists_into_the_next_battle` 单独钉住
## （连「落盘写成 0」那种失败都钉了），本条测的是**在给定入场血上那三套 build 各自打得过打不过**，
## 与「血怎么掉到这个数」正交 —— 同 `_arrange_hp` / `_arrange_at_boss_tile` 的既有惯例。
## ⚠️ **入场血这一位在战斗内部同时也是 `hp_max`**（`battle_assembler.gd:131` `"hp_max": max(hp, 1)`），
## 即造出来的是「一个血上限较低的满血人」而不是「一个受伤的人」。**这在本节这三套 build 上无后果，
## 而这是查出来的不是假设的**：全 `battle_sim`/`passive_resolver` 只有三个 `hp_max` 消费点 ——
## 背水攻击爬坡（唯一载体 `status.beishui`）· 吸血回血夹取（唯一载体 `skill.palm.xihun_zhang`）·
## `on_hp_below` 心法触发（唯一载体 `mindlaw.huti_shengong`）。**三者在 `chen_yu` / `.control` /
## `.oneshot` 与第 0 天那身装备上的活输入都是 0**（心法是 `tiebushan` / `huiyan_jue`）。
## 内容长出第四个消费点、或哪套 build 挂上这三样中的任何一个时，这段话就不再成立 —— 那时该重量。
func _boss_wins_for(main: SkeletonMain, loadout_id: String, entry_hp: int = -1) -> int:
	var setup := _boss_setup_for(main, loadout_id, entry_hp)
	assert_not_null(setup, "前提：build '%s' 能装配出 boss 战" % [loadout_id])
	return _wins_over_seeds(setup)


## **④ 与 ⑤ 两条臂唯一的装配入口。**
##
## **它是一个函数而不是两处相同的代码，理由是反空转**（AB1 那条：凡「A 与 B 必须相关」的门，
## 都要配一颗让两侧按构造相同的钉）：⑤ 的前提断言（`_assert_measured_on_a_wounded_player`）
## 与 ⑤ 的读数（`_boss_wins_for`）若各自装配一次，**摘掉 `entry_hp` 那一支只会让读数退化、
## 而前提照样绿** —— ⑤ 就静默变成 ④ 的复制品。两者共用本函数之后，那一刀会先把前提打红。
func _boss_setup_for(main: SkeletonMain, loadout_id: String, entry_hp: int) -> EncounterSetup:
	var state: Dictionary = main.game_state().duplicate(true)
	(state["player"] as Dictionary)["loadout_id"] = loadout_id
	if entry_hp >= 0:
		((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = entry_hp
	return SkeletonMain.world_battle_setup(SkeletonGameState.BOSS_ENC, state, main._item_defs)


## **这一组读数确实取自一个带伤入场的玩家**（AE2 的反空转钉）。
##
## 与 `_assert_measured_on_a_dressed_player` 同一个职责、同一族病灶：**上一次这条 charter 断言失效
## 不是因为门坏了，是因为它少传了一个参数** —— 而「少传一个参数」的下一格是「**参数传了、但没生效**」。
## 若哪天 `_boss_setup_for` 的 `entry_hp` 分支被误删、或 `world_battle_setup` 不再把 `player.stats.hp`
## 下推给战斗，⑤那两条会**静默退化成 ④ 的复制品**（同样的 setup、同样的读数、照样全绿）。
## 故这里断言的是**测量对象**（下推的 setup 里玩家入场 hp 到底是几），不是结果，
## **并且走的是 ⑤ 读数用的同一个装配函数**（见 `_boss_setup_for` 的说明）。
func _assert_measured_on_a_wounded_player(main: SkeletonMain, entry_hp: int) -> void:
	var full: int = SkeletonGameState.player_hp(main.game_state())
	assert_lt(entry_hp, full,
		"前提：带伤那一档必须真的比满血低（%d vs %d）—— 不低的话⑤只是④的复制品" % [entry_hp, full])
	var setup := _boss_setup_for(main, CHARTER_COUNTER_BUILD, entry_hp)
	assert_not_null(setup, "前提：带伤也能装配出 boss 战")
	var ch: Dictionary = _player_character_of(setup)
	assert_eq(int((ch.get("stats", {}) as Dictionary).get("hp", -1)), entry_hp,
		"这一场里玩家的入场气血应当是 %d —— 对不上就说明⑤测的还是那个满血的人" % [entry_hp])


## 一份 setup 在 seed 1..CHARTER_SEEDS 上的胜场数。
func _wins_over_seeds(setup: EncounterSetup) -> int:
	var wins: int = 0
	for s in range(1, CHARTER_SEEDS + 1):
		if String(BattleSim.resolve(setup, s).get("result", "")) == "win":
			wins += 1
	return wins


## boss 所在那格（破庙）挂的掉表里有没有这件东西 —— 「去**刷一个地点**」那半句的内容侧判据。
## 走 `tile_loot_table_id`（玩家真实搜刮时查的同一条路），不是直接读文件。
func _boss_tile_loot_has(item_id: String) -> bool:
	var state := SkeletonGameState.new_hex_game()
	state["player_tile"] = SkeletonGameState.BOSS_TILE
	var table_id := SkeletonGameState.tile_loot_table_id(state, SkeletonGameState.BOSS_TILE)
	if table_id.is_empty():
		return false
	var tables := SkeletonGameState.load_loot_tables()
	if not tables.has(table_id):
		return false
	var t: LtLootTableDef = tables[table_id]
	if t.guaranteed.has(item_id):
		return true
	for e in t.entries:
		if String((e as Dictionary).get("item_id", "")) == item_id:
			return true
	return false


## **charter 那句话的度量（G1 改写版）**：S3 那一版只测了「换 build 能翻盘」，但四套 build 当时**第 0 天
## 全部免费可选** —— 于是「愿意去**刷一个地点**」在结构上是空的：不刷也一样赢。本版把整条链钉死：
##   ① 第 0 天克制 build **锁着**，能选的只有起手那套，且直发信号也改不动（门限有第二道闸）；
##   ①b（**FF1 新增**）**把第 0 天真实可得的那身装备穿上**，并钉住「下面的读数确实取自一个穿着的玩家」；
##   ② ~~起手那套打 boss 打不过~~（**AS1 退役，见函数体里的 `【已退役 ②】`**），
##      **保留的是 ②b**：群殴之王控制流在 boss 那格是陷阱（反面锚点）；
##   ③ 那本秘籍**就在 boss 自己那格（破庙）的掉表里** —— 「去刷一个地点」有确切去处；
##   ④ 搜到 + 参悟 → 解锁 → 改练 → 同一组 seed 上稳定打得过，且比不换多出至少半数场次。
##   ⑤（**AE2 新增**）**同一句话在玩家真实会站到 boss 面前的那条入场血带上再问一遍**
##      —— ②④ 那一组量的是满血 120（= 193 次「第一次按挑战键」的中位），⑤ 量的是
##      **378 次真实挑战的中位 69**（64.6% 的挑战发生在 <96）。两个都是真实的点，两个都留着。
## 即：~~**先在破庙搜到并参悟雷音拳谱，才可能打赢金刚尊者**~~ —— **AS1 订正（2026-08-02）：
## 「才可能」已被产品口径撤销**（charter 把「换一套 build」从必经降为可选捷径）。
## 今天这条链读作：**在破庙搜到并参悟雷音拳谱，是打赢金刚尊者的一条真实且明显更好走的路**
## —— 「更好走」由 ④a/④b/⑤ 守着（读数在下），「必须走」不再由任何断言守。
##
## ⚠️ ~~**本条今天是红的，而红的是 ② 与 ④**（FF1，2026-08-01）~~ —— **AE2 订正（2026-08-02）：
## 本条今天是绿的。** 让它变绿的是 NN1（`7d818eb`）的内容改动（清河镇保底槽 老铁剑 → 镇雷符），
## **不是有人调了这里的阈值** —— 四条门限自 FF1 起一个字没动（8 / 2 / 18 / 10）。
## 今天实测：② 起手 **6**/20 · ②b 陷阱 **0**/20 · ④a 克制 **20**/20 · ④b 差 **14**。
## 上一段那张裸装/穿装对照表是**历史**，读它时连着本节顶部那条 ⚠️ 一起读。
## **AS1 补（2026-08-02）**：上面那句「四条门限一个字没动」今天仍然为真，**而门限只剩三条**
## —— 8 那一条随它的两条断言一起退役了（②/⑤-绝对），2 / 18 / 10 三条**原样未动**。
## **退役不是放宽**：没有任何一条仍然成立的断言被松开，读数 6 / 0 / 20 / 14 一位没变。
##
## **变异钉**：删 `set_loadout` 的解锁闸 → ① 红；把 `BUILD_UNLOCK_SKILL` 里 oneshot 那条改成空串 → ① 红；
## 把那本秘籍从破庙掉表挪走 → ③ 红；把克制 build 换成控制流 → ④ 红；
## **`_boss_wins_for` 改回不带 inventory 的装配 / `SkeletonWorldEncounter._augment` 摘掉装备投影 /
## 把保底槽里那件可装备物挪走 → ①b 红**（这三条就是 FF1 补上的那一族：
## 「断言从真身实例化，只是真身少了一只手」）；
## **`chen_yu_oneshot.json` 回退到 `7130f8d` 那两槽 → ⑤ 红而 ④ 全绿**（AE2 实测，M1；
## 原文写的是「②④全绿」，② 已于 AS1 退役，此处照实改成 ④）；
## **摘掉 `_boss_setup_for` 的 `entry_hp` 分支 / 把 `CHARTER_WOUNDED_ENTRY_HP` 调成满血 → ⑤ 的前提红**
## （AE2 实测，M2/M3 —— 那两颗是⑤的反空转钉，缺了它们 ⑤ 会静默退化成 ④ 的复制品）。
##
## **AS1 补的五颗（2026-08-02，全部 test-local，跑在一次性 worktree 里；
## 隔离分母 132 tests / 682 asserts，全量分母 61 scripts / 2352 tests / 24572 asserts）**：
## **M1（接手证明）** 把 ② 那一步的起手 build 直接换成克制 build ——
##   模拟「玩家在换 build 之前就免费拿到了战力」，正是 FF1 抓到的那一类 →
##   **④b 红「得到 0」，且全量只红这一条**（24571/24572 · 1 failing）。
##   ⇒ **② 退役之后，它要抓的那个变异确实被 ④b 接住了**，不是没人管了。
## **M2** 把 ④a 那条读数的入场血压到 84 → **只有 ④a 红（17 < 18）**，④b 照常绿（17−6=11）。
##   ⇒ 退役没有顺手把 ④a 放宽。
## **M3** `CHARTER_TRAP_BUILD` 换成克制 build → **②b 红（得到 20 > 2）**。⇒ ②b 不恒真。
##   （连带红两处，因为这个常量是三个用例共用的：反面锚点那条与「输掉 boss」那条夹具。照实记。）
## **M4** 摘掉 `_boss_setup_for` 的 `entry_hp` 分支 → **只有 ⑤ 的前提红**（「得到 120，应当是 69」）。
##   ⇒ 删掉 ⑤ 那条绝对上界之后，⑤ **仍然不会静默退化成 ④ 的复制品**（AE2 的 M2 逐字复现）。
## **M5（第四颗之后的第五颗，X1 那条：全红要查覆盖面）——⚠️ 它是绿的，而绿本身是读数**：
##   把 ② 那条读数臂换成陷阱 build（人为把「起手」这一侧压弱到 0/20）→ **132/132 全绿**。
##   ⇒ **差值断言可以被一条人为压弱的对照臂满足** —— 这是一个真实的洞。
##   **但它不是这次退役造成的**：退役掉的 ② 是 `default <= 8`，`0 <= 8` 同样绿。
##   **退役前后这个洞逐位相同**，故本棒不据此改任何断言，只把它记在这里。
func test_charter_manual_route_unlocks_a_stronger_boss_option() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()

	# ① 第 0 天：可选的只有起手那套，克制 build 锁着且信号也绕不过去。
	assert_eq(SkeletonGameState.unlocked_builds(main.game_state()), [SkeletonGameState.PLAYER_LOADOUT],
		"新游戏可选的 build 恰是起手那一套（S3 的「四套全免费」正是复盘揪出的结构性问题）")
	main.current_screen().build_requested.emit(CHARTER_COUNTER_BUILD)
	assert_push_error("尚未解锁")
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), SkeletonGameState.PLAYER_LOADOUT,
		"没参悟就改练克制 build —— 一位都改不动")

	# ①b **FF1：把第 0 天真实可得的那身穿上** —— 下面每一条读数都在这个玩家身上取，
	# 而不是在一个「永远不穿装备」的玩家身上取。理由与代价见 `_arrange_day0_kit`。
	var kit := _arrange_day0_kit(main)
	_assert_measured_on_a_dressed_player(main, kit)

	# ② 反面锚点：群殴之王控制流在 boss 那一格是陷阱。
	var default_build := _boss_wins_for(main, SkeletonGameState.PLAYER_LOADOUT)
	var trap := _boss_wins_for(main, CHARTER_TRAP_BUILD)
	# ----------------------------------------------------------------------------------------
	# 🔴 **【已退役 ②】`assert_true(default_build <= CHARTER_DEFAULT_MAX_WINS)`
	#     ——「起手 build 打 boss 的胜场应 ≤ 8/20」，AS1（2026-08-02）删除。**
	#
	# **它当初守什么**：charter 验收句的前半截「**不换 build 打不过**」。S3（`d72dded`）写下时裸装
	# 实测 6/20，门限留 +2 到 8/20。FF1（2026-08-01）把测量对象换成穿着第 0 天那身的真人之后，
	# 它读到 15/20 并**真的红了一整轮**，直到 NN1（`7d818eb`）换掉保底件才回绿 —— **门限一个字没动。**
	# 即：它不是一条从没红过的装饰断言，它是这一节最近一次真实红过的那一条。
	#
	# **为什么退役**：`PROJECT_CHARTER.md` §核心乐趣验证 2026-08-02 口径修订把「换一套 build」
	# 从**必经**降为**可选捷径**，并写明 🔴「不再以『不换就打不过』作为任何门的判据」。
	# 依据是实测不是措辞（整局 60 天：从不换 **53.4%** vs 临阵换 **56.9%**，只高 3.4pp 且区间跨零；
	# 等整条链走完反而 41.4%）。**这条断言是那半句话的数值化身** —— 它一个字都不是在说
	# 「克制 build 更强」，它说的是「起手那套必须打不过」，而后者已被产品撤销。
	#
	# **谁接手**：④b（`counter - default_build >= CHARTER_SEEDS / 2`，本函数下方）。
	# **不是「差不多也能抓到」，是按构造覆盖**：`counter` 的上界恒为 `CHARTER_SEEDS = 20`
	# （`_wins_over_seeds` 最多跑 20 个 seed），故 `counter - default >= 10` ⇒ **`default <= 10` 恒成立**。
	# ⇒ **凡起手 build 涨到 ≥ 11/20 的改动，④b 必红**，包含 FF1 当初抓到的那一类
	# （「玩家在换 build 之前就免费拿到了战力」：老铁剑把它抬到 15/20 ⇒ 差只剩 5 ⇒ ④b 红）。
	#
	# ⚠️ **接手覆盖不到的那一段，我把它写死在这里**（算术，不是估计）：
	# ② 红 ⟺ `default >= 9`；④b 红 ⟺ `default >= counter - 9`。
	# ⇒ **丢掉的恰是 `default ∈ {9, 10}` 且 `counter >= default + 10` 这一格**（counter = 19 或 20）。
	# `counter` 掉到 ④a 的门限 18 时，两者的红区**逐值重合**（都是 `default >= 9`），丢失为零。
	# **那一格今天不再是 charter 违规**：起手 build 在 boss 那格 45–50% 的单场胜率，
	# 与「整局 60 天从不换 53.4%」是同一个世界。**若哪天产品要重新守它，改法是把这七行改回一条
	# `assert_true(default_build <= 8)`，读数今天是 6/20。**
	#
	# **没有被这次退役放宽的**：②b（下一条，控制流仍钉在 ≤ 2/20）· ④a（克制仍钉在 ≥ 18/20）·
	# ④b（差仍钉在 ≥ 10）· ⑤ 的差（同）。**四条门限一个字没动。**
	# ----------------------------------------------------------------------------------------
	# ②b **保留**：控制流 build 第 0 天同样锁着，故这一条说的**不是**「不换就打不过」，
	# 而是「群殴之王在 boss 那一格是陷阱」= 四套 build 各自擅长什么 —— 正是新口径抬上来的那一侧。
	assert_true(trap <= CHARTER_TRAP_MAX_WINS,
		"控制流 build 打 boss 的胜场应 ≤ %d/%d（裸装 0/20，穿上第 0 天保底那把剑 4/20），得到 %d" % [
			CHARTER_TRAP_MAX_WINS, CHARTER_SEEDS, trap])

	# ③ 破解它的那本秘籍就在 boss 自己那格的掉表里 —— 「为了打 boss 去刷一个地点」有确切去处。
	var manual := _manual_teaching(String(SkeletonGameState.BUILD_UNLOCK_SKILL[CHARTER_COUNTER_BUILD]))
	assert_not_null(manual, "前提：内容库里有教克制 build 那门功法的秘籍")
	assert_true(_boss_tile_loot_has(manual.id),
		"解锁克制 build 的秘籍「%s」必须掉在 boss 那格（%s）的掉表里，否则「去刷那个地点」没有去处" % [
			manual.display_name, SkeletonGameState.BOSS_TILE])

	# ④ 搜到它、参悟它 → 解锁 → 改练 → 同一组 seed 上全胜。
	_unlock_build(main, CHARTER_COUNTER_BUILD)
	_press_build_button(main, CHARTER_COUNTER_BUILD)
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), CHARTER_COUNTER_BUILD,
		"参悟之后才改得动（这一步正是 S3 缺的那一环）")
	var counter := _boss_wins_for(main, CHARTER_COUNTER_BUILD)
	# **FF1 删掉了原本紧挨在下一行上面的 `assert_eq(counter, CHARTER_SEEDS)`**：它是一个钉在极值上的
	# 等号，与本节第 2234 行自己写下的「判据写成有余量的阈值而非等号」直接冲突，且它守的东西
	# **紧接着那条 `>= CHARTER_COUNTER_MIN_WINS` 已经在守**（DD1 实测：hp380/400 时 19/20 会让等号转红，
	# **而它红时设计并没有变坏**）。删掉之后这条链在什么变化下仍然会红，写在下面两条的注释里。
	# **它在这些变化下会红**：克制 build 在 seed 1..20 上掉到 ≤17 胜（= 真的不再「换了就打得过」）。
	# **它在这些变化下不会红**：一次让读数从 20 掉到 18/19 的战斗常量微调 —— 那正是它该放过的那一类。
	# ⚠️ **它的作用域是「满血 120 入场」，而这一位以前没写下来**（AE2 补，实测阶梯见
	# `CHARTER_WOUNDED_ENTRY_HP` 的注释）：**入场血 96 时读数就已经是 18/20（刚好压线）、84 时 17/20。**
	# 即本条是一条**满血才成立的绝对性质**，不是「克制 build 在任何处境下都打得过」。
	# 满血这一档不是假人（193 次「第一次按挑战键」的中位正是 120），**但也不是全部** —— 另一端由 ⑤ 守。
	assert_true(counter >= CHARTER_COUNTER_MIN_WINS,
		"克制 build 打 boss 的胜场应 ≥ %d/%d（实测 20/20），得到 %d" % [CHARTER_COUNTER_MIN_WINS, CHARTER_SEEDS, counter])
	# ④b —— **这条今天是「克制 build 在 boss 那一格更强」的主门，也是 ② 退役之后的接手人。**
	# **它在这些变化下会红**：起手那套变强到与克制那套只差 <10 场 —— 无论那是因为 boss 变弱、
	# 起手 build 变强，还是**玩家在换 build 之前就免费拿到了足够的战力**（FF1 抓到的正是第三种：
	# 第 0 天保底那把老铁剑把起手那套抬到 15/20，差只剩 5 场）。
	# **它在这些变化下不会红**：两套 build 一起变强/变弱而差值不变。
	# ⚠️ **AS1 追记它作为接手人的射程（算术，不是估计）**：`counter <= CHARTER_SEEDS = 20` 是构造上界，
	# 故本条成立 ⇒ `default_build <= 10` **恒成立** ⇒ **起手 build 涨到 ≥11/20 的任何改动本条必红**。
	# 退役掉的 ② 红区是 `default >= 9`，**两者只差 `{9, 10}` 那一格**（且仅当 `counter >= 19`；
	# `counter` 落到 ④a 门限 18 时两者红区逐值重合）。**这一位在 ② 的讣告里也写了一遍**（搜 `【已退役 ②】`）
	# —— 两处都写不是冗余：一处答「删了什么」，这一处答「我今天多背了什么」。
	# **本条的门限没有因为接手而改动**：仍是 `CHARTER_SEEDS / 2 = 10`，与 FF1/AE2 那版逐字相同。
	assert_true(counter - default_build >= CHARTER_SEEDS / 2,
		"刷到秘籍换 build 带来的胜场差应 ≥ %d/%d 场（≥50pp），得到 %d" % [CHARTER_SEEDS / 2, CHARTER_SEEDS, counter - default_build])

	# ⑤ **同一句话，在玩家真实会站到 boss 面前的那条入场血带上再问一遍**（AE2）。
	# **AS1 注**：AE2 原文这里写「②/④ 那一组」，② 已退役，今天该读作 **②b/④** 那一组。
	# 上面 ②b/④ 那一组量的是**满血 120** —— 那是「这一局第一次按下挑战键」的中位（193 次里三条策略
	# 各 54 次、中位都是 120），**是一个真实且典型的状态，故本棒不动它**。但它只是曲线的一端：
	# 全部 **378 次**真实挑战的中位是 **69**，**64.6% 发生在入场血 <96**（出处见 `CHARTER_WOUNDED_ENTRY_HP`）。
	#
	# **为什么这不是「又加一条今天会绿的断言」**：它绑着一次真实发生过、且四棒之后才被量清的事故 ——
	# `7130f8d`（HH1 往克制 build 插了一槽寒潭掌）。**在满血 120 上它读起来几乎免费**（克制 20→19、
	# 差 14→13，②④那四条**全绿**（AS1 后是 ②b/④a/④b 三条，结论不变），九道门也全绿，当场判 ✅）；
	# **而在本条这一档上它是 13→10、差 12→9**
	# —— **本条会红，上面那一组不会。** 实测（AE2 把 `chen_yu_oneshot.json` 回退到 `7130f8d` 那两槽复跑）：
	# n=200 时 hp120 是 98.5%→98.0%（−0.5pp），hp69 是 69.0%→**35.5%**（**−33.5pp**）。
	# ⚠️ **档位不是为了抓它而挑的**：69 先从 378 次挑战的中位量出来，**然后**才拿那次事故去验它看不看得见。
	# 顺带记清楚它的邻居：**入场血 96 那一档抓不到这次事故**（差 16→14，仍 ≥10）。
	#
	# **它在这些变化下会红**：克制 build 的优势变成「只有满血付得起」的那一类（`7130f8d` 就是）·
	# 起手 build 在带伤时反超 · `_boss_wins_for` 的 `entry_hp` 分支被摘掉（那时红的是⑤的前提，
	# 红字直说「测的还是那个满血的人」）。
	# **它在这些变化下不会红**：两套 build 在整条血带上一起变强/变弱而差值不变 ·
	# 克制 build 的**绝对**胜场在带伤时下滑（那是已量过的既定性质，见常量注释那张阶梯表，
	# **本条刻意不在这一档上钉绝对门限** —— 钉它等于把 ④a 那条满血性质搬到一个它本来就不成立的地方）。
	_assert_measured_on_a_wounded_player(main, CHARTER_WOUNDED_ENTRY_HP)
	var wounded_default := _boss_wins_for(main, SkeletonGameState.PLAYER_LOADOUT, CHARTER_WOUNDED_ENTRY_HP)
	var wounded_counter := _boss_wins_for(main, CHARTER_COUNTER_BUILD, CHARTER_WOUNDED_ENTRY_HP)
	# 🔴 **【已退役 ⑤-绝对】`assert_true(wounded_default <= CHARTER_DEFAULT_MAX_WINS)`
	#     ——「带伤时起手 build 打 boss 的胜场仍应 ≤ 8/20（实测 1/20）」，AS1（2026-08-02）删除。**
	# **它当初守什么 / 为什么退役**：与 ② 同族，且比 ② 更字面 —— 它说的是「带伤**也**打不过」，
	# 即被 charter 口径修订撤销掉的那半句「不换就打不过」的第二个实例。完整讣告见上方 `【已退役 ②】`。
	# **谁接手**：紧接着的这条差值断言（`wounded_counter - wounded_default >= 10`）。
	# 按构造同 ②：`wounded_counter <= CHARTER_SEEDS = 20` ⇒ 差 ≥10 ⇒ **`wounded_default <= 10` 恒成立**。
	# ⚠️ **接手覆盖不到 `wounded_default ∈ {9, 10}` 那一格**（今天实测 1/20，离它 8 格远）。
	# ⚠️ **本条退役不动 ⑤ 的其余两条**：前提断言（测量对象）与差值断言（`7130f8d` 的唯一捕手）
	# **原样保留、门限一个字没动** —— 那条差值是**关于 build 强弱的事实**，不是关于「必经」的主张。
	assert_true(wounded_counter - wounded_default >= CHARTER_SEEDS / 2,
		"带伤（入场血 %d，= 378 次真实挑战的中位）时换 build 带来的胜场差仍应 ≥ %d/%d 场"
			% [CHARTER_WOUNDED_ENTRY_HP, CHARTER_SEEDS / 2, CHARTER_SEEDS]
			+ "（实测 13−1=12；`7130f8d` 那一版在这里是 10−1=9），得到 %d−%d=%d" % [
				wounded_counter, wounded_default, wounded_counter - wounded_default])


## 反面锚点（防「那套 build 只是单纯更强」的误读）：同一套克制 boss 的 build 在**普通出行遭遇**里
## 反被控制流压过 —— 证明这是**反制关系**（打对弱点），不是「这套 build 就是强」。
## 没有这条，上面那条也可以由「加一套碾压一切的 build」满足，而那恰恰会杀死 build 多样性。
## **变异钉**：若将来出现一套哪都最强的 build 并被选进候选表 → 本条转红。
##
## ⚠️ **本条这一侧仍然测的是一个不穿装备的玩家，FF1 明知而不动**（照实记，别当成「已经修过了」）。
## 理由：它的判据是**两套 build 在同一格上的相对高下**，而 FF1 实测那个高下**穿不穿都不翻**——
## 裸装 20/20 vs 11/20，穿上第 0 天保底那把老铁剑 19/20 vs 13/20，两侧都是控制流胜出。
## 真正被装备击穿的是 charter 那条**绝对门限**（上一条），不是这条相对锚点。
## ⚠️ 顺带更正一处陈旧读数：本条红字原写「实测 20/20 vs **13**/20」，FF1 逐字复跑得到 **11**/20
## （`trap_wins > counter_wins` 照样成立，故这个数烂了两轮没人看见 —— 与 AA2 抓到的那一族同型）。
## ⚠️ **同一个数第三次烂了，这次是 AB1 挪的**（AE2 复跑，2026-08-02）：`a234b3c` 给克制 build 的槽 0
## 加了那条 `target_has_status` 条件之后，本格实测是 **20/20 vs 15/20**（不再是 11）。
## **符号照旧没翻，所以又一次没有任何断言会红** —— AB1 自己在 commit body 里把这一格记成
## 「端到端未量、在 `skeleton_lab` 不在它 owns」，本条就是那笔账的落点。
## ⚠️ **顺带把「穿不穿都不翻」推广一格：血多血少也不翻**（AE2 实测，同一格、同一组 seed，
## 入场血 120/96/72/69/60/48/24 七档的 `trap vs counter` = 20/15 · 19/12 · 19/11 · 19/11 · 19/11 ·
## 19/10 · 17/6 —— **七档全是控制流胜出**）。故本条今天仍是一条安全的反面锚点，
## **而这句话是量出来的、不是它自己保证的**（同 FF1 那条自陈，照抄不改）。
func test_counter_build_is_a_counter_not_a_strictly_better_build() -> void:
	var template := SkeletonWorldEncounter.load_template("encounter.qinghe.bamboo_ambush")
	assert_not_null(template, "前提：出行遭遇模板在库")
	var counter_wins := _wins_over_seeds(SkeletonWorldEncounter.assemble(
		{"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(), "loadout_id": CHARTER_COUNTER_BUILD}, template))
	var trap_wins := _wins_over_seeds(SkeletonWorldEncounter.assemble(
		{"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(), "loadout_id": CHARTER_TRAP_BUILD}, template))
	assert_true(trap_wins > counter_wins,
		"普通出行遭遇（群殴）里控制流应胜过克制 boss 的一击流（AE2 复跑实测 20/20 vs 15/20；"
		+ "FF1 那一版是 20 vs 11，AB1 `a234b3c` 之后变 15），得到 %d vs %d" % [trap_wins, counter_wins])


# ---------- D3：运行时与截图工具共用同一条下推/装配路径 ----------
#
# D3 的病灶不在 Main 而在「Main 之外还有第二份」：`shot_runner` 自己拼 world context（只给 `{state}`）、
# 自己装配世界遭遇（不换追捕 flee loadout、不投影装备、不改世界叙事名）。修法是把两件事各收成一个
# **静态、纯数据、不碰场景树**的入口，Main 与截图工具都只准经它。下面两条门守住那个「静态且纯」的前提
# ——它不是风格偏好，而是 `shot_runner`（SceneTree 脚本，**不实例化 Main**）能不能调用的硬条件。


## **不实例化 Main 也要能构造 world context**。**变异钉**：把 `world_context` 改回读 `_state`/`_crime_defs`
## 成员（即退回实例方法）→ 本测试当场编译不过/调不通，截图工具也就再次拿不到那五类数据。
func test_world_context_is_callable_without_a_main_instance() -> void:
	# Retained V1 preset/definition-slot consumer, constructed without a Main.
	var historical := SkeletonGameState.new_game()
	var historical_before := historical.duplicate(true)
	var ctx: Dictionary = SkeletonMain.world_context(historical, {}, {})
	assert_true(ctx.has("state"), "context 须带 state")
	assert_eq((ctx["builds"] as Array).size(), SkeletonGameState.BUILD_CHOICES.size(), "「武学」区候选表")
	assert_false((ctx["boss"] as Dictionary).is_empty(), "「强敌」区挂点")
	assert_eq((ctx["equipped_rows"] as Array).size(), LtInventory.EQUIP_SLOTS.size(), "「行装」五槽")
	# 目录传空 dict = 内容加载失败时的降级（同 Main 的空 dict 降级）：不崩、只是那一区没东西。
	assert_eq(ctx["crimes"], [], "空 crime 目录 → 「作恶」区无按钮（降级不崩）")
	assert_false(bool(ctx.get("build_workspace_ready", false)))
	assert_eq(historical, historical_before, "static V1 projection does not mutate its caller")

	# Production V2 keeps the same pure entry and exposes its own workspace seam.
	var rich := SkeletonGameState.new_hex_game()
	var rich_before := rich.duplicate(true)
	assert_true(RichInventory.is_valid(rich[SkeletonGameState.INVENTORY_KEY]))
	assert_true(rich.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	var rich_ctx: Dictionary = SkeletonMain.world_context(rich, {}, {})
	assert_true(rich_ctx.has("state"))
	assert_true(bool(rich_ctx.get("build_workspace_ready", false)))
	assert_eq(rich_ctx["builds"], [], "rich worlds must not expose legacy preset selection")
	assert_eq(rich_ctx["equipped_rows"], [], "rich instances are configured through the owning workspace")
	assert_false((rich_ctx["boss"] as Dictionary).is_empty())
	assert_eq(rich_ctx["crimes"], [])
	assert_eq(rich, rich_before, "static rich projection does not mutate its caller")


## **同源门**：Main 路由进战斗屏时下推的那份 setup，须与共用静态 `world_battle_setup` 对同一 state 的产出
## **逐字段相同**（此处用 JSON 串比对：两份都由 `EncounterSetup.to_dict()` 产出，键序一致）。两者一旦分叉，
## 基于 `shot_runner` 的截图/gif 就又开始展示与真实游戏不同的战斗——正是 D3 修的那个病。
## 取追捕遭遇作被测样本，因为它同时吃到三件事：flee loadout 覆盖 + 装备投影 + 世界叙事名。
## **变异钉**：把 `_enter_world_battle` 改回自己调 `SkeletonWorldEncounter.build_setup(...)` → 转红。
func test_enter_world_battle_pushes_exactly_the_shared_assembly() -> void:
	var main := _boot()
	main._on_world_requested()
	var enc := "enc.qinghe.six_doors_pursuit"
	var state_before: Dictionary = main.game_state().duplicate(true)
	var expected := SkeletonMain.world_battle_setup(enc, state_before, main._item_defs)
	assert_not_null(expected, "前提：这场追捕能装配出来")

	main._enter_world_battle(enc)

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：装配成功即进战斗屏")
	assert_eq(JSON.stringify((main.current_screen() as SkeletonBattleScreen)._setup_dict),
		JSON.stringify(expected.to_dict()),
		"下推给战斗屏的 setup 须与共用装配入口的产出逐字段相同")


# ---------- 18) D-2：hp 落盘 + 战果存档（「拖时间优于赶路」的第一副解药） ----------
#
# **为什么这一节重要**：wanted 衰减 / resource_pools 恢复 / 搜刮冷却**全部随天数变好**，而在 D-2 之前
# hp 不落盘、胜负不存 → **玩家的最优解是磨时间**（与 P1 修掉的「被擒优于逃脱」同型，只换了一个轴）。
# hp 落盘之后 hp 成了整局的有限预算：**搜刮要推进天数 → 推进天数要出行 → 出行会遭遇 → 遭遇扣血**，
# 磨时间第一次开始花钱。对应的设计纪律：**给每条随时间变好的机制，配一条随时间变差的。**
#
# 单元层（advance_after_battle 的口径、hp_max 不棘轮、迁移）在 `test_game_state.gd` 的同名节；
# 本节测的是**集成缝**：真打一场世界战斗 → hp 真的落进 state、真的写盘、真的进下一场的 setup。


## **玩家在竹林道埋伏里带伤活着走出来的那个 seed（D-2R；Z-3 重挑）**。
##
## D-2 那几条真战斗测试要的是一个**中间值** —— 既不是满血 120、也不是 0（0 同时是「打空了血」与
## 「根本没读到 hp」的值，`assert_lt(hp, 满血)` 在那种场上**原理上**分不出两者）。
##
## **Z-3 为什么重挑**：竹林道那一场重制之后（`reports/z3_first_step_landed.md`），
## 旧值 seed 6 的终局是**满血 120**（win / 零失血）——「掉了血」当场不成立。
## 实测（起手 build、满血、零装备、战斗种子 = 这个数）：
## seed 6 → hp 120 ｜ **seed 7 → hp 50** ｜ seed 8 → hp 93 —— 三场都是 win，
## 故拿终局 hp 判「屏上那一场 == 落账那一场」仍分得出来（拿胜负判则三场都一样）。
## 换 seed 而不是换 build：一行 arrange，不牵进「参悟秘籍 → 解锁 build → 换 build」那串与本条无关的机制。
##
## **它不是死亡制造器**：需要一个死人的用例走 `SPENT.KILLS_A_FRESH_PLAYER`（那才是那件事的具名出处）。
const SURVIVED_AMBUSH_SEED: int = 7


## Main 下推给战斗屏的那份 setup 里，玩家单位的入场 hp（= 下一场从多少血开打）。
func _pushed_setup_hp(main: SkeletonMain) -> int:
	return _pushed_setup_stat(main, "hp")


## 玩家当前 hp / 上限（走 GameState 的只读查询，测试不自己刨路径）。
func _hp(main: SkeletonMain) -> int:
	return SkeletonGameState.player_hp(main.game_state())


## **变异钉 ①：hp 真的跨场持久**。打一场竹林道埋伏（必掉血）→ state 里的 hp 掉了 → **再打一场时
## Main 下推的 setup 里玩家入场 hp 就是那个残血值**（不是满血）。
## **变异钉**：把 `_enter_world_battle` 传给 `advance_after_battle` 的 `outcome` 改回不传（或删
## `_outcome_deltas` 里那条 `player.stats.hp` delta）→ 「第二场从残血开打」当场转红。
##
## **D-2R：本条是本文件里那条「0 会打红」的断言**（`assert_gt(after_first, 0)`）。此前四条真战斗测试
## 一律只写 `assert_lt(hp, full)` —— **0 也小于满血**，于是把 combat 的 `"hp"` 改名（落盘那行的
## `.get("hp", 0)` 每场把玩家写成 0）四条全绿。
##
## **而且不是「碰巧没抓到」**：默认 build 打竹林道埋伏在 `_boot()` 那个 seed（next_seed=1）上**实测
## 玩家阵亡**（终局 hp −8 → 夹取落盘 0）—— 也就是说这四条真战斗测试此前跑的都是「hp 真值恰好 == 读取
## 失败值」的那一场，区间断言在这种场上**原理上**就区分不了两者。故本条 arrange 一个**玩家活着走出来**
## 的 seed（下方 `SURVIVED_AMBUSH_SEED`），让「>0」成为真判据、并让「第二场从残血开打」这条性质
## 第一次真的在一个**中间值**上被验证（此前它验的是「从 0 开打」）。
func test_hp_persists_into_the_next_battle() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var full: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	assert_eq(_hp(main), full, "前提：新游戏满血")

	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED   # arrange（同 _arrange_at_boss_tile 直写 state 的手法）
	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：这场遭遇能装配出来")
	var after_first: int = _hp(main)
	assert_lt(after_first, full, "打完一场埋伏必然掉血 —— 掉了就得落进 state（这一条不成立则整棒白做）")
	assert_gt(after_first, 0,
		"这一场玩家是**活着**走出来的（得到 %d）—— 0 说明 hp 根本没读出来：`assert_lt(hp, 满血)` 对 0 同样成立，"
		% [after_first] + "光靠区间断言，落盘写 0 这种失败会全程静默")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "落 hp 后仍是合法 GameState")

	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	assert_eq(_pushed_setup_hp(main), after_first,
		"第二场必须从上一场的终局 hp 开打（下推的 setup 里玩家入场 hp == 落盘的 hp）")


## **变异钉 ②：`hp_max` 也落了**。带伤之后世界屏那行必须显示 `残血/满上限`，而不是「满血/残上限」。
## 坑：`BattleAssembler._unit_state` 把 hp_max 设成 `max(entry_hp, 1)` —— 拿它当持久上限，
## 上限就会跟着伤害逐场往下棘轮，比值判断全错且**测试全绿**。
## **变异钉**：让 `SkeletonGameState.player_hp_max` 退回读 `stats.hp` → 「上限仍是满值」转红
## （屏上会变成「气血 57/57」这种永远满血的读数）。
func test_world_screen_shows_hp_over_an_unratcheted_max() -> void:
	var main := _boot()
	main._on_world_requested()
	var full: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	assert_eq((main.current_screen().get_node("%DayLabel") as Label).text,
		String(SkeletonBattleLog.UI["day_vitals"]) % [0, full, full]
			+ String(SkeletonBattleLog.UI["satiety_vitals"]) % [SkeletonSurvivalTick.SATIETY_INITIAL]
			+ String(SkeletonBattleLog.UI["vitals_no_cure"]),
		"新游戏那一行应是「第 0 天 · 气血 满/满 · 无伤药」")

	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED   # arrange：玩家活着走出来的那一场（见常量注释）
	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	(main.current_screen().get_node("%Back") as Button).pressed.emit()   # 打完回世界屏
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "前提：回到世界屏")

	var hp: int = _hp(main)
	assert_lt(hp, full, "前提：这一场掉了血")
	assert_eq(SkeletonGameState.player_hp_max(main.game_state()), full,
		"hp 上限不得跟着伤害走（跟着走 = 「满血但上限 57」= 所有比值判断静默失效）")
	var day_text: String = (main.current_screen().get_node("%DayLabel") as Label).text
	assert_true(day_text.begins_with(String(SkeletonBattleLog.UI["day_vitals"]) % [0, hp, full]),
		"世界屏那一行须显示「当前血/满上限」，得到 '%s'" % [day_text])
	# **D-2R：屏上的 0 检测器**（与 `test_hp_persists_into_the_next_battle` 的 `assert_gt(hp, 0)` 同一件事、
	# 换一种写法）。上面那条 `begins_with` 是**自指的**——它拿 state 里的 hp 去比对屏上的 hp，state 里写的
	# 若是 0，屏上照样是 0，两边一起错、断言照绿。这一场玩家活着走出来，故这一行**不该**挂「力竭」。
	assert_false(day_text.contains(String(SkeletonBattleLog.UI["hp_spent"])),
		"活着走出来的一场不该在屏上显示「力竭」，得到 '%s'（挂了 = hp 落盘成 0）" % [day_text])
	await get_tree().process_frame


## 残血时**给出明确提示文案**（重伤 = 预警，力竭 = 「动不了」的定性，D-13 起两者的语义真的不同）。
## 文案一律经 `SkeletonBattleLog.UI` 的 const 符号引用（测试里不内联中文，同全 lab 纪律）。
## **D-13**：这里的 fixture 行囊是空的，故 0 血挂的是**死局**那一档（`hp_dead_end`）——两档力竭文案
## 各自的判别力由 `test_a_spent_bag_with_no_medicine_is_named_a_dead_end` 单独钉，本条只管「力竭优先于重伤」。
func test_world_screen_warns_when_wounded_and_when_spent() -> void:
	var main := _boot()
	main._on_world_requested()
	assert_false((main.current_screen().get_node("%DayLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["hp_wounded"])), "满血不该挂重伤提示")

	# arrange：直接把血压到重伤区（怎么掉到这个血量由上面那条端到端覆盖，这里只测提示文案）。
	((main.game_state()["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 1
	_refresh_world(main)
	assert_true((main.current_screen().get_node("%DayLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["hp_wounded"])), "1 血必须挂「重伤」提示")

	# **X6：先把上限折到底**，否则 0 血 + 空行囊挂的是「唯有勉强起身」那一档而不是死局那一档
	# （死局判据自 X6 起是「无药**且**起不来」）。本条要管的仍只是「力竭优先于重伤」。
	_grind_cap_to_the_floor(main)
	((main.game_state()["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
	_refresh_world(main)
	var text := (main.current_screen().get_node("%DayLabel") as Label).text
	assert_true(text.contains(String(SkeletonBattleLog.UI["hp_dead_end"])),
		"0 血 + 空行囊 + 起不来必须挂「力竭·死局」提示，得到 '%s'" % [text])
	assert_false(text.contains(String(SkeletonBattleLog.UI["hp_wounded"])),
		"力竭优先于重伤（两条同时挂 = 一行里两个括号，读起来像出了 bug）")


## **战果真的落进 state**（答「打赢过什么」「连败几场」）：打赢 boss → `record.defeated` 里出现金刚尊者、
## 胜场 +1、连败归零。走的是玩家真实路径（站在破庙按「挑战」），用**克制 build** 保证这一场稳赢
## （`test_charter_...` 已实测 20/20，不依赖单个 seed 的运气）。
## **变异钉**：删 `_outcome_deltas` 的 ③ 段 → 「打倒过金刚尊者」转红；删 ② 段 → 胜场那条转红。
func test_beating_the_boss_is_recorded_in_state() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_unlock_build(main, CHARTER_COUNTER_BUILD)
	_press_build_button(main, CHARTER_COUNTER_BUILD)
	_arrange_at_boss_tile(main)
	assert_eq(SkeletonGameState.times_defeated(main.game_state(), "npc.qinghe.boss_jingang"), 0,
		"前提：还没打倒过金刚尊者")

	_confirm_boss_challenge(main)

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：进了 boss 战")
	assert_eq(SkeletonGameState.times_defeated(main.game_state(), "npc.qinghe.boss_jingang"), 1,
		"打倒金刚尊者须记进 record.defeated（这就是「打赢过什么」的答案）")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["wins"]), 1, "胜场 +1")
	assert_eq(SkeletonGameState.loss_streak(main.game_state()), 0, "赢了不连败")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "战果落账后仍是合法 GameState")
	await get_tree().process_frame


## **AP1 端到端（2026-08-02）：打赢之后，世界屏第一次改口。**
##
## ## 它补的是阶段报告 §〇 第 3 条的后半句，而前半句今天已经不成立了
##
## > 破庙那个 boss 打赢之后什么都不会发生。
##
## **状态那一半六棒前就成立了** —— 上一条（`test_beating_the_boss_is_recorded_in_state`）
## 拿同一条真实路径钉着 `record.defeated`。**不成立的是「屏上看得见」那一半**：
## AP1 之前，打赢前与打赢后的世界屏**逐字相同**。本条把那条新接上的线端到端钉住。
##
## **本条与 `test_world_screen` 那四条的分工**（免得被当成重复）：那四条喂的是**手写 fixture**
## （`_with_record` 直接写 `record.defeated`），证明的是「屏读得对」；**本条一个 fixture 都不写** ——
## 它走玩家真实路径（站在破庙 → 按「挑战」→ 打赢 → 回世界屏），
## 证明的是「**产品那条链真的接通了**」。Q2 那条纪律的直接应用：
## 比对断言的强度 = 两侧中较弱那一侧离真身有多远，故这一侧必须是真身。
##
## **`StateHash` 那条断言是本棒最要紧的一条**：本棒的全部合法性建立在「一位状态都不加」上
## （加了就要 bump schema + 迁移链 + 旧档 fixture，且会让每一格 `final_hash` 全变）。
## 这里把它钉成可执行的：**打完之后的 state，与「同一条路径在 AP1 之前会产出的 state」
## 键集逐键相同** —— 用 `STATE_KEYS` 与 `RECORD_KEYS` 两张既有权威表对，不另抄一份。
##
## **变异钉**：`_refresh_boss` 里那三行删掉 → 打赢之后那一行文案与打赢之前逐字相同 → 本条红。
func test_the_world_screen_admits_it_after_you_beat_the_boss() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_unlock_build(main, CHARTER_COUNTER_BUILD)
	_press_build_button(main, CHARTER_COUNTER_BUILD)
	_arrange_at_boss_tile(main)
	var before := (main.current_screen().get_node("%BossLabel") as Label).text
	var tail_head := String(SkeletonBattleLog.UI["boss_cleared"]).split("%")[0]
	assert_false(before.contains(tail_head),
		"前提：还没打赢过时那一行不提战绩，得到 '%s'" % [before])

	_confirm_boss_challenge(main)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：进了 boss 战")
	assert_eq(SkeletonGameState.times_defeated(main.game_state(), "npc.qinghe.boss_jingang"), 1,
		"前提：这一场真的赢了（战果已落进 record.defeated）")
	_refresh_world(main)

	var after := (main.current_screen().get_node("%BossLabel") as Label).text
	assert_true(after.contains(tail_head),
		("打赢之后 AP1 历史行必须改口；R10-10 的明确完成结论另在固定 header。"
			+ "打赢前 '%s' / 打赢后 '%s'") % [before, after])
	assert_eq(after, before + (String(SkeletonBattleLog.UI["boss_cleared"]) % [1]),
		("改口的方式必须是「在原句末尾接一格」，前半句一个字都不许动 —— "
			+ "打赢前 '%s' / 打赢后 '%s'") % [before, after])

	# **零新状态**：键集必须与两张既有权威表逐键相同（多一个键 = 存档 schema 变了 =
	# 要 bump + 迁移器 + 旧档 fixture，而那是另一棒的事，且会让每一格 `final_hash` 全变）。
	var keys: Array = main.game_state().keys()
	keys.sort()
	var want_keys: Array = Array(SkeletonGameState.STATE_KEYS)
	want_keys.sort()
	assert_eq(keys, want_keys,
		"本棒不许给 state 加任何一个顶层键（`world_context` 是纯查询，不进 state）。得到 %s" % [keys])
	var rec_keys: Array = SkeletonGameState.battle_record(main.game_state()).keys()
	rec_keys.sort()
	var want_rec: Array = Array(SkeletonGameState.RECORD_KEYS)
	want_rec.sort()
	assert_eq(rec_keys, want_rec,
		"战果台账也不许多一个键（`record.faced` 那类是 STATUS 记着的另一棒）。得到 %s" % [rec_keys])
	await get_tree().process_frame


## **连败真的累加**（答「连败几场」）：拿必输的 build 连打两场 boss → `loss_streak == 2`。
## 用 `CHARTER_TRAP_BUILD`（控制流打 boss 实测 0/20 全负）保证稳定，不赌单个 seed。
func test_consecutive_losses_accumulate_in_state() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_unlock_build(main, CHARTER_TRAP_BUILD)
	_press_build_button(main, CHARTER_TRAP_BUILD)
	_arrange_at_boss_tile(main)

	main._enter_world_battle(SkeletonGameState.BOSS_ENC)
	assert_eq(SkeletonGameState.loss_streak(main.game_state()), 1, "输一场 → 连败 1")
	# **D-13**：输掉的那一场把 hp 打到 0，而力竭之后**打不了下一场**（`_enter_world_battle` 的力竭闸）。
	# 「连败」这个读数因此在玩法上多了一个前提：中间得先把血弄回来。这里 arrange 一口药的效果
	# （怎么回血由 D-4b 那组端到端覆盖），本条测的仍是「连败会不会累加」。
	assert_eq(SkeletonGameState.player_hp(main.game_state()), 0, "前提：输掉 boss = 被打到 0 血")
	_arrange_hp(main, 30)
	main._enter_world_battle(SkeletonGameState.BOSS_ENC)
	assert_eq(SkeletonGameState.loss_streak(main.game_state()), 2, "再输一场 → 连败 2")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["losses"]), 2, "败场累计 2")
	assert_eq(SkeletonGameState.times_defeated(main.game_state(), "npc.qinghe.boss_jingang"), 0,
		"输了当然没打倒它")
	await get_tree().process_frame


## hp 与战果**跨实例存活**（冷启动近似：杀掉 Main → 新实例读档）。存档形状变了却没 bump/没登记迁移步，
## 这条会以「新实例读不到档」的形式当场红。
##
## **D-2R 刻意保留区间断言**（`assert_lt(hp_before, 满血)`）：本条测的是「存下去的那个数原样回来」，
## 那是**两个数相等**的性质，与「那个数是不是 0」正交；四条真战斗测试全改成同一种写法反而丢覆盖面。
## 「0 会打红」的职责落在 `test_hp_persists_into_the_next_battle`（`assert_gt(hp, 0)`）与
## `test_world_screen_shows_hp_over_an_unratcheted_max`（屏上不得挂「力竭」）两条上。
func test_hp_and_record_survive_a_restart() -> void:
	var a := _boot()
	a._on_world_requested()
	a._enter_world_battle("enc.qinghe.bamboo_ambush")
	var hp_before := SkeletonGameState.player_hp(a.game_state())
	var record_before: Dictionary = SkeletonGameState.battle_record(a.game_state()).duplicate(true)
	assert_lt(hp_before, int(SkeletonGameState.PLAYER_SEED_STATS["hp"]), "前提：打完这场掉了血")
	await get_tree().process_frame
	remove_child(a)
	a.free()

	var b := _boot()
	b._on_world_requested()
	assert_eq(SkeletonGameState.player_hp(b.game_state()), hp_before, "重启后仍是那个残血（存盘里带着 stats.hp）")
	assert_eq(SkeletonGameState.player_hp_max(b.game_state()), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
		"重启后上限仍是满值（存盘里带着 player.hp_max）")
	assert_eq(SkeletonGameState.battle_record(b.game_state()), record_before, "重启后战果台账逐字段还原")


## **追捕不再复算**（D-2 顺手接上的浪费点）：追捕分支此前为了拿 result 自己 resolve 一次、用完即弃；
## 现在全体世界战斗共用**同一次** resolve 的 report —— 故追捕战必须**同时**做到 wanted 回写（老行为）
## 与 hp/战绩落账（新行为）。两者同时成立 = 那一份 report 被两个消费者共用了。
## **变异钉**：把 `advance_after_battle` 的 outcome 参数拿掉 → hp 那条转红；把追捕回写删掉 → wanted 那条转红。
##
## **D-2R 这一条的 hp 断言只能是区间**：seed=1 实测**被擒**（result "lose"），玩家终局 hp 本来就可能是 0 ——
## 在这一场上写 `assert_gt(hp, 0)` 会钉死一个不成立的性质。它的「读取失败」防线改由产品代码那侧的
## fail-loud 守卫兜底（读不到 `hp` 键 → 整批不施加 → hp 停在满血 → 本条的 `assert_lt` 当场红）。
func test_pursuit_battle_writes_back_wanted_and_hp_from_one_resolve() -> void:
	var main := _boot()
	main._on_world_requested()
	var s := _high_wanted_state()
	s["player_tile"] = "tile.qinghe.bamboo_road"
	main._state = s
	var full: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])

	main._enter_world_battle("enc.qinghe.six_doors_pursuit_dragnet")   # seed=1 实测 result "lose"（被擒）

	assert_eq(int((main.game_state()["wanted"] as Dictionary)["wanted_points"]),
		800 - ClLawSim.PURSUIT_CAPTURE_WANTED_CLEAR, "老行为仍在：被擒回写 wanted")
	assert_lt(SkeletonGameState.player_hp(main.game_state()), full, "新行为：同一份 report 的 hp 也落了盘")
	assert_eq(SkeletonGameState.loss_streak(main.game_state()), 1, "新行为：被擒记一场连败")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "两侧回写后仍是合法 GameState")
	await get_tree().process_frame


# ---------- 19) D-10：一场战斗只 resolve 一次，「渲染 = 播放 BattleReport」成为字面事实 ----------
#
# **病灶**：D-2 让 `_enter_world_battle` 恒 resolve 一次（落 hp/战绩 + 追捕回写），而战斗屏
# `_run_and_render` **仍自己 resolve 同一场** —— 每场非追捕世界战斗跑两次完整结算。两份 report 实测
# 逐位相同，故这不是正确性问题，是白烧：boss 路径 ≈ 2×35 ms 同步压在按钮回调里。
# 修法：report 随 `SkeletonMain.battle_context` 一起下推，**屏侧不再持有任何结算入口**。
#
# 本节四条门守两件事（正对应本棒的两条变异钉）：
#   ① **屏没有 report 就演不出战报**（不是「那我自己算一场」）—— 有人把 resolve 加回屏，那条错误分支
#      就再也走不到 → `test_battle_screen_cannot_conjure_a_battle_without_a_report` 红；
#      结构面另有源码扫描门 `test_no_screen_holds_a_battle_resolution_entry_point`。
#   ② **屏拿到的那一份 report 与落进存档的那一份是同一场** —— 最坏的失败模式是
#      「屏上打赢了、存档记了输」，`test_the_report_on_screen_and_the_one_in_the_save_are_the_same_battle`
#      正是它的门（拿 hp 这个**中间值**判，不拿胜负——胜负只有两档，撞对的概率一半）。


## 战斗屏源码所在（源码扫描门用）。
const BATTLE_SCREEN_SRC := "res://labs/skeleton_lab/screens/battle_screen.gd"
const SCREENS_DIR := "res://labs/skeleton_lab/screens/"

## ~~`SURVIVED_AMBUSH_SEED`（=7）那一场的**实测**终局 hp。~~
## 🔴 **S1（2026-07-31）删除**：它是一个写死的内容读数，而拿它当期望值的那条断言
## （`test_the_report_on_screen_and_the_one_in_the_save_are_the_same_battle`）**根本不是在测竹林道** ——
## 它只是拿那一场当夹具。2026-07-31 并行棒 S2 调了 `bamboo_ambush.json` 里四个敌方整数，这个 50 当场变成 82。
## **已改写成关系式**（期望值用 `BattleSim.resolve` 同一入口现算，前提写成「打赢 + 带伤活着 + 与相邻 seed 可分辨」），
## 见那条测试上方的注释。duel_rival 的 legacy helper 回归也已同样改为从实际报告导出。


## 一份 BattleReport 里玩家侧单位的终局 hp（`outcome.units[side=player].hp`）。
## 读不到 → 返回一个**不可能**的哨兵值而不是 0：0 恰好是「读取失败」与「被打空了血」的共同值，
## 用它当默认就等于把两种情况混成一个数（D-2R 那一整类缺陷的形状）。
func _report_player_hp(report: Dictionary) -> int:
	for u in (report.get("outcome", {}) as Dictionary).get("units", []):
		if String((u as Dictionary).get("side", "")) == "player":
			return int((u as Dictionary).get("hp", -99999))
	return -99999


## **D-10：菜单那条战斗路径终于与世界战斗同形**。此前它「既吃不到装备、也不落 hp/战绩」——因为
## 战斗屏自己加载 duel_rival 自己 resolve，Main 手上没有那一场的 report（STATUS 记了两轮的缺口，
## 旧门 `test_menu_battle_path_still_has_no_outcome_to_consume` 钉的正是这个缺口本身）。本条是它的
## **正面改写**：现在 Main 装配 setup → `battle_context` 里那唯一一次 resolve → 同一份 report 落账。
##
## 期望 hp 与战绩从 Main 即将使用的同一 setup + seed 结算报告导出，避免把内容读数
## 写成伪合同。同时仍钉住它不是读取失败哨兵，且 state 落账与该报告逐项一致。
##
## 现行菜单没有战斗调用方；这是保留内部 helper 的历史回归门。新游戏建立 next_seed 1 后
## 直接调 helper，明确与「继续」返镇的产品语义分开。
func test_legacy_menu_battle_helper_consumes_the_outcome_like_every_other_battle() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()   # 开一局（不打仗）→ 落盘 next_seed 1
	var declared_seed := SkeletonGameState.next_seed(main.game_state())
	var expected_setup := SkeletonMain.menu_battle_setup(main.game_state(), main._item_defs)
	assert_not_null(expected_setup, "前提：内部演武 helper 能从当前状态装配 EncounterSetup")
	if expected_setup == null:
		return
	var expected_report := BattleSim.resolve(expected_setup, declared_seed)
	var expected_hp := _report_player_hp(expected_report)
	var expected_result := String(expected_report.get("result", ""))
	assert_true(expected_result == "win" or expected_result == "lose",
		"前提：结算报告必须有合法终局结果")
	assert_ne(expected_hp, -99999, "前提：报告必须有玩家终局 hp")
	main._enter_battle()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：内部演武 helper 仍能进战斗屏")

	assert_eq(SkeletonGameState.player_hp(main.game_state()), expected_hp,
		"内部演武 helper 落盘 hp 必须与它实际播放的同一份报告一致")
	assert_eq(SkeletonGameState.player_hp_max(main.game_state()),
		int(SkeletonGameState.PLAYER_SEED_STATS["hp"]), "上限不跟着伤害走（同世界战斗）")
	var expected_wins := 1 if expected_result == "win" else 0
	var expected_losses := 1 if expected_result == "lose" else 0
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["wins"]), expected_wins,
		"胜场必须与同一份报告结果一致")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["losses"]), expected_losses,
		"败场必须与同一份报告结果一致")
	assert_eq(SkeletonGameState.loss_streak(main.game_state()), expected_losses,
		"新局首战的连败数必须与同一份报告结果一致")
	assert_eq(int(main.game_state()["battles_fought"]), 1, "+1/+1 照旧（进入即定）")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "落账后仍是合法 GameState")


## 缺口的另一半：**内部菜单演武 helper 也吃装备**。走完整真实链路：装上一件加攻武器
## （经 ledger + Reducer + 存盘），再直接调 helper；不借「继续」伪装产品入口。
## **变异钉**：把 `menu_battle_setup` 传给 `assemble` 的 `_inventory(state)` 改回 `{}` → 转红。
func test_legacy_menu_battle_helper_eats_the_players_equipment() -> void:
	var item := _first_attack_item()
	assert_not_null(item, "前提：物品目录里至少有一件能加 attack 的可装备物品")
	var main := _boot_legacy_world()
	main._on_world_requested()
	var bare: EncounterSetup = SkeletonMain.menu_battle_setup(main.game_state(), main._item_defs)
	assert_not_null(bare, "前提：菜单战斗能装配出来")
	var bare_attack: int = _setup_player_stat(bare, "attack")

	_arrange_owned(main, item.id)
	_refresh_world(main)
	_press_equip_box_button(main, _text_prefix("equip_action"))
	main._enter_battle()

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：内部演武 helper 进战斗屏")
	assert_gt(_pushed_setup_stat(main, "attack"), bare_attack,
		"菜单战斗也该吃装备：下推的 setup 里玩家 attack 须高于空手的 %d" % [bare_attack])


## 一份已装配 setup 里玩家单位的某维属性（`_pushed_setup_stat` 的 setup 版）。
func _setup_player_stat(setup: EncounterSetup, key: String) -> int:
	for u in setup.to_dict()["units"]:
		if String((u as Dictionary)["side"]) == "player":
			return int((((u as Dictionary)["character"] as Dictionary)["stats"] as Dictionary)[key])
	return -1


## **变异钉①：屏没有 report 就演不出战报**（而不是「那我自己算一场」）。给它一份合法 setup、**不给
## report** —— 屏必须出错误行、不摆方块、`_report` 保持空。
## **变异钉**：把 `BattleSim.resolve` 加回 `battle_screen._render()`（即回到 D-10 之前）→ 屏会凭空造出
## 一份 report、摆出方块、渲染出真战报 → 本条三个断言全红。
func test_battle_screen_cannot_conjure_a_battle_without_a_report() -> void:
	var setup: EncounterSetup = SkeletonMain.menu_battle_setup(SkeletonGameState.new_hex_game(), {})
	assert_not_null(setup, "前提：菜单战斗能装配出来")
	var screen := (SkeletonMain.SCREENS[SkeletonScreen.BATTLE] as PackedScene).instantiate() as SkeletonBattleScreen
	screen.enter({"setup": setup.to_dict()})   # 有 setup、**没有 report**
	add_child_autofree(screen)

	assert_true(screen._report.is_empty(),
		"屏不该凭空造出一份 report —— 造得出就说明它还留着结算入口（ADR-0005 #9）")
	assert_eq((screen.get_node("%EnemyCol") as Container).get_child_count(), 0,
		"没 report 就没得播，不该摆出方块")
	assert_string_contains((screen.get_node("%Log") as RichTextLabel).text,
		SkeletonBattleScreen.NO_REPORT_HINT, "该出「没东西可播」的错误行")


## **同源门**：屏播放的那一份 report，必须就是 Main 用**落账那个 seed + 那份共用装配** 算出来的那一份。
## **变异钉（本棒第 2 条）**：让 Main 传给屏的 report 与落账用的不是同一份（如 `resolve(setup, seed + 1)`
## 再算一遍下推给屏）→ 转红（seed 6 与 7 都是 win，但终局 hp 50 vs 20，report 逐位不同）。
## **变异钉（本棒第 1 条）**：让屏自己 resolve —— 它拿不到 seed，只能用兜底 `BATTLE_SEED`=1，
## 而 seed 1 那一场实测是 lose/hp −8 → 同样转红。
func test_battle_screen_plays_exactly_the_report_main_resolved() -> void:
	var main := _boot()
	main._on_world_requested()
	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED   # arrange（同 D-2 那几条的手法）
	var state_before: Dictionary = main.game_state().duplicate(true)
	var setup: EncounterSetup = SkeletonMain.world_battle_setup(
		"enc.qinghe.bamboo_ambush", state_before, main._item_defs)
	assert_not_null(setup, "前提：这场遭遇能装配出来")
	var expected: Dictionary = BattleSim.resolve(setup, SURVIVED_AMBUSH_SEED)

	main._enter_world_battle("enc.qinghe.bamboo_ambush")

	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：装配成功即进战斗屏")
	assert_eq(JSON.stringify((main.current_screen() as SkeletonBattleScreen)._report),
		JSON.stringify(expected),
		"屏播放的必须是 Main 用**落账那个 seed** 算出来的那一份 report，逐位相同")


## **最坏失败模式的门：屏上打赢了、存档记了输。** 屏上那一场的终局 hp / 胜负，必须与落进 state 的
## hp / 战绩说的是同一场。**用 hp 这个中间值判而不是只判胜负**：胜负只有两档，换成另一场也有一半概率撞对。
##
## 🔴 **S1（2026-07-31）：把写死的期望 hp 换成关系式。**
## 这条断言原本写 `assert_eq(…, SURVIVED_AMBUSH_HP)`，而 `SURVIVED_AMBUSH_HP = 50` 是一个**内容读数的字面量**
## —— 并行棒 S2 调了四个 `bamboo_ambush.json` 里的敌方整数（`bailian_netter` hp 75→65 · speed 12→14，
## `bailian_thug_b` hp 75→85 · speed 12→13），这一条与 `test_world_encounter.gd:163` 当场一起红，
## **而这两条断言没有一条是在测竹林道** —— 它们只是拿那一场当夹具。
## **本条要测的性质从来不是「那个数是 50」，是这三件事**（现在逐条写成关系式，一个内容读数都不写死）：
##   ① 这一场必须是**打赢且带伤活着**（`0 < hp < hp_max`）—— 满血或 0 血都会让下面那条 hp 断言分不出对错
##      （满血 = 「没落盘」也是这个值；0 = 「读取失败」也是这个值。D-2R 那条教训）；
##   ② 它的终局 hp 必须与**相邻两个 seed** 的那两场都不同 —— 否则「屏上那一场」与「落账那一场」被换成
##      不同 seed 时，hp 这个中间值也分辨不出来（那正是本门存在的理由，胜负只有两档、分不出来）；
##   ③ 屏上的 hp == 存档里的 hp == **走真实结算路径重算出来的那一份**（三方相等，才是「同一场」）。
## **期望值全部现算**（`BattleSim.resolve` 同一入口），故内容再怎么调，红的只会是①②这两条**前提**，
## 且红字会直接说「换一个 seed」，而不是让人去猜某个 50 从哪来。
func test_the_report_on_screen_and_the_one_in_the_save_are_the_same_battle() -> void:
	var main := _boot()
	main._on_world_requested()
	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED
	# **期望值那一侧**：用 Main 会用的同一份装配 + 同一个 seed 现算一遍（不写死任何内容读数）。
	var state_before: Dictionary = main.game_state().duplicate(true)
	var setup: EncounterSetup = SkeletonMain.world_battle_setup(
		"enc.qinghe.bamboo_ambush", state_before, main._item_defs)
	assert_not_null(setup, "前提：这场遭遇能装配出来")
	if setup == null:
		return
	var expected: Dictionary = BattleSim.resolve(setup, SURVIVED_AMBUSH_SEED)
	var want_hp: int = _report_player_hp(expected)
	var hp_max: int = SkeletonGameState.player_hp_max(state_before)
	# 前提①：打赢 + 带伤活着。
	assert_eq(String(expected.get("result", "")), "win",
		"前提：seed %d 那一场得是**打赢的** —— 本门要挡的最坏失败模式是「屏上赢了、存档记了输」，"
			% [SURVIVED_AMBUSH_SEED]
		+ "所以夹具必须是一场胜仗。内容调到它不再是胜仗了 → 换一个 seed（得到 '%s'）"
			% [String(expected.get("result", ""))])
	assert_true(want_hp > 0 and want_hp < hp_max,
		"前提：seed %d 那一场得是「带伤活着」（0 < hp < %d）—— 满血与 0 各自都与一种失败值同值，"
			% [SURVIVED_AMBUSH_SEED, hp_max]
		+ "拿它当期望值就分不出「hp 真的落盘了」。内容调到它满血/团灭了 → 换一个 seed（得到 %d）" % [want_hp])
	# 前提②：相邻 seed 的终局 hp 与它不同 —— 否则 hp 这个中间值也分辨不出「被换成了另一场」。
	var neighbours: Array = []
	for s in [SURVIVED_AMBUSH_SEED - 1, SURVIVED_AMBUSH_SEED + 1]:
		neighbours.append(_report_player_hp(BattleSim.resolve(setup, int(s))))
	assert_false(neighbours.has(want_hp),
		"前提：相邻 seed（%d / %d）的终局 hp %s 必须都不等于本场的 %d —— 相等则「屏上那一场被换成另一场」"
			% [SURVIVED_AMBUSH_SEED - 1, SURVIVED_AMBUSH_SEED + 1, neighbours, want_hp]
		+ "这件事连 hp 也分辨不出来，本门就退化成只判胜负（两档，一半概率撞对）")

	main._enter_world_battle("enc.qinghe.bamboo_ambush")

	var screen := main.current_screen() as SkeletonBattleScreen
	assert_eq(String(screen._report.get("result", "")), String(expected.get("result", "")),
		"屏上那一场的胜负必须等于真实结算路径重算出来的那一份")
	assert_eq(_report_player_hp(screen._report), want_hp,
		"屏上那一场的终局 hp 必须等于**用落账那个 seed 重算**出来的那一场（不等 = 屏播的不是那一场）")
	assert_eq(SkeletonGameState.player_hp(main.game_state()), want_hp,
		"存档里的 hp 必须等于**屏上这一场**的终局 hp —— 不等 = 两个消费者拿到了不同的 report")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["wins"]), 1, "屏上赢了，存档就得记胜")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["losses"]), 0,
		"屏上赢了却记进败场 = 本棒要挡的最坏失败模式")


## **结构门：一个屏都不准持有战斗结算入口**（ADR-0005 #9 从纪律变成可机械检查的事实）。
## 扫 `screens/` 下每份 `.gd` 的**代码**（`#` 之后的注释剥掉——本 lab 的注释里就写着 `BattleSim.resolve`
## 这个词，不剥就是假红）。**变异钉**：把 `BattleSim.resolve` 加回战斗屏 → 本条红。
func test_no_screen_holds_a_battle_resolution_entry_point() -> void:
	var dir := DirAccess.open(SCREENS_DIR)
	assert_not_null(dir, "前提：打得开屏目录 %s" % [SCREENS_DIR])
	var scanned: Array = []
	var offenders: Array = []
	for f in dir.get_files():
		var name: String = String(f)
		if not name.ends_with(".gd"):
			continue
		scanned.append(name)
		var src: String = FileAccess.get_file_as_string(SCREENS_DIR + name)
		var lineno: int = 0
		for raw in src.split("\n"):
			lineno += 1
			if String(raw).split("#")[0].contains("BattleSim"):
				offenders.append("%s:%d" % [name, lineno])
	# 没这一条，扫到 0 个文件时下面那条断言恒绿（空集里当然找不到违规）。
	assert_true(scanned.has("battle_screen.gd"), "前提：真扫到了战斗屏源码，扫到的是 %s" % [scanned])
	assert_eq(offenders, [],
		"屏的代码里不该出现 BattleSim（渲染 = 播放 BattleReport，不是现场模拟），违规处：%s" % [offenders])


## Main preloads BattleScreen, so the screen must not import Main back for
## playback labels or any other dependency.
func test_battle_screen_does_not_depend_on_main() -> void:
	var path := SCREENS_DIR + "battle_screen.gd"
	var src := FileAccess.get_file_as_string(path)
	assert_ne(src, "", "前提：能读取战斗屏源码 %s" % [path])
	var offenders: Array[String] = []
	var lineno := 0
	for raw in src.split("\n"):
		lineno += 1
		if String(raw).split("#")[0].contains("SkeletonMain"):
			offenders.append("%s:%d" % [path, lineno])
	assert_eq(offenders, [], "BattleScreen must not depend on the Main that preloads it: %s" % [offenders])


# ---------- 20) D-13：杀掉「HP=0 免费吸收态」 ----------
#
# **病灶（外部对抗评审打穿的那一条）**：D 组六棒围绕同一条论证展开 ——「hp 是整局的有限预算：搜刮要
# 推进天数 → 推进天数要出行 → 出行会遭遇 → 遭遇扣血」。但战果落盘的下界是 **0**
# （`_outcome_deltas` 的 `maxi(hp, 0)`），而 `move_to`/`can_scavenge`/`scavenge` 函数体内**零 hp 判据**、
# 世界屏邻接按钮**无条件生成**、全 lab 唯一与 hp 相关的门是「满血时禁用服药按钮」（方向正好相反）。
# 于是 hp 归 0 之后**再也扣不动**：玩家进入永久免费的生产态（保持 0 血、不服药、来回刷两格，
# 每 3 天净得 4 件物品而 HP 收支恒为 0）。**把遭遇率调到 100% 也治不了** —— 没有可扣的血了。
# 而 UI 那句「力竭，再战必败」恰恰是在告诉玩家「在这儿刷是安全的」。
#
# **修法是「答案无关」的**：hp 归 0 之后该发生什么（死亡重开 / 被擒送医 / 强制休养）仍未定，
# 但**无论定成哪一个，「0 血还能自由行动」都是错的**。故先把行动挡住 —— 双保险：UI disabled + 结算层
# fail-loud（只做 UI = 又一个「靠调用方守纪律」的洞）。


## **守着那个死亡制造器本身**（Z-3）。
##
## 本文件（以及 `test_shot_runner` / `test_game_state`）有 9 条用例需要**一个力竭的 state**，
## 它们全都从「打一场赢不了的仗」拿到它。在 Z-3 之前那一场是 `enc.qinghe.bamboo_ambush`（出清河镇的
## 必经之路），而**没有任何一处声明过「第一场仗必须能杀死玩家」** —— 于是一份让第一步变得可活的
## 内容改动会同时打红 9 条测试，红字全都在说「hp 不是 0」，没有一条说得出「你动了死亡制造器」。
## Z-1 因此把一份已量到有效的改动整份还原（`reports/z1_first_step_out_of_town.md` §六）。
##
## **本条就是那句从来没人写下来的话。** 它红 = 夹具软了，红字带**替补名单**（同一台探针量出的
## 每个世界遭遇的杀伤数），改的是 `SPENT.KILLS_A_FRESH_PLAYER` 一个常量，不是九处 arrange。
##
## **对照组是这条测试的一半**：只钉「%d/%d 全死」会被「探针把每一场都数成阵亡」满足
## （`deaths_over_run_seeds` 数错、`final_player_hp` 读不到玩家单位都会产出那个失败值）。
## 故同一台探针必须在竹林道那一场上**数不满** —— 那是一场重制后大多数 seed 都活得下来的仗。
##
## **它守不住什么**：见 `spent_state_fixture.gd` 文件头末段（一句话：它把隐性约束变成了**一条显式的、
## 会自己报出替补的断言**，但那份约束仍然指着一份具体内容；真正消掉它要等「带伤入场」口径落地）。
func test_the_death_fixture_still_kills_a_fresh_player() -> void:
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
	assert_lt(ambush_deaths, SPENT.PROBE_RUNS,
		("对照组：同一台探针打竹林道埋伏应当**数不满**（实测 %d/%d）。它满了 = 探针把每一场都数成阵亡，"
			+ "上面那条「全死」就什么也没证明") % [ambush_deaths, SPENT.PROBE_RUNS])


## **本棒的验收核心：吸收态已死。**
##
## 玩家**经真实结算路径**被打到 hp=0（新游戏 → 世界 → 走竹林道 → 打一场赢不了的仗 →
## `advance_after_battle` 落盘），
## 然后断言 **移动与搜刮都做不到**：
##   ① UI 层：邻接按钮与搜刮按钮 **disabled**（且**按钮仍在** —— 「disabled」与「按钮根本不存在」是
##      两回事，故先断言数量 > 0 再断言 disabled）；
##   ② 结算层：直发 `move_requested`/`scavenge_requested`（信号绕得过 disabled）→ push_error + **状态
##      一位没变**。
##
## **对照组是这条测试的一半**（否则「按钮 disabled」会被「按钮永远 disabled」满足、「状态没变」会被
## 「函数根本没被调用」满足）：进埋伏之前先量一次同样的两个按钮，那时它们必须**可按**。
##
## **「状态没变」不拿 hp 判**：hp 本来就是 0 —— 那是失败值本身，拿它当证据等于没证据。改用
## `StateHash.of` 逐位比对整份 GameState，再对三个**会被这两个动作改动**的字段单独断言（所在 tile /
## 天数 / 行囊件数），这样失败信息能直接指出是谁动了。
func test_a_spent_player_can_neither_travel_nor_scavenge() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()

	# ---- 对照组：还有血的时候，这两个按钮是**可按**的 ----
	var fresh_neighbors := _map_buttons(main.current_screen())
	assert_gt(fresh_neighbors.size(), 0, "前提：清河镇有可去之处")
	assert_false(fresh_neighbors[0].disabled,
		"对照：满血时邻接按钮可按（若它本来就 disabled，下面「力竭时 disabled」什么也没证明）")
	assert_false((main.current_screen().get_node("%Scavenge") as Button).disabled,
		"对照：满血站在清河镇时搜刮按钮可按")

	# ---- 走到竹林道（真出行），在那里打一场**赢不了的仗**被打到 0 血（**经真实结算路径**，不手搓 state）----
	# **Z-3：「制造一个死人」这件事从此有名字**，不再指望必经之路那一场恰好够狠 —— 竹林道重制之后
	# 默认 run seed 那一场玩家带伤活着走出来（hp 65），而本条要的从来就不是竹林道，是一个力竭 state。
	# 出行本身会顺带触发那一场（默认 run seed 下 3000bp 命中），先打完回世界屏；随后调
	# `_enter_world_battle`（运行时打世界遭遇的**唯一**入口，同下一条 crime/boss 用例的手法）打夹具那一场。
	_press_neighbor(main, String(fresh_neighbors[0].get_meta("tile_id", "")))   # 清河镇 → 竹林道（二次确认）
	if main.current_screen_id() == SkeletonScreen.BATTLE:
		await get_tree().process_frame
		(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road", "前提：真出行已落位竹林道")
	main._enter_world_battle(SPENT.KILLS_A_FRESH_PLAYER)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：夹具那一场真的打起来了")
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "前提：打完回世界屏")
	assert_eq(SkeletonGameState.player_hp(main.game_state()), 0,
		"前提：夹具那一场（%s）把玩家打到 0 血 → hp 落盘 0。这个 0 是**真值**不是读取失败值："
			% [SPENT.KILLS_A_FRESH_PLAYER]
		+ "上一屏刚从战斗回来，`test_hp_persists_into_the_next_battle` 另有一条活着走出来的 seed 钉着读取通路；"
		+ "而「夹具还杀不杀得动人」由 `test_the_death_fixture_still_kills_a_fresh_player` 单独钉")
	var tile: String = String(main.game_state()["player_tile"])
	assert_eq(tile, "tile.qinghe.bamboo_road", "前提：人在竹林道")

	# ---- 前提：这一格**本来是可搜的**（否则「搜刮按钮 disabled」会被「此地无可搜之物」满足）----
	assert_ne(SkeletonGameState.tile_loot_table_id(main.game_state(), tile), "",
		"前提：竹林道挂着掉表（不挂表的话搜刮按钮本来就该 disabled，这条测试就测不到力竭闸）")
	assert_true(SkeletonGameState.can_scavenge(main.game_state(), tile),
		"前提：今天还没在竹林道搜过（冷却也会让按钮 disabled，得先排除）")

	# ---- ① UI 层：按钮**仍在**，但按不动 ----
	var neighbors := _map_buttons(main.current_screen())
	assert_gt(neighbors.size(), 0,
		"力竭时**路还得看得见** —— 按钮消失 ≠ 按钮 disabled（前者让玩家以为世界没了）")
	for button in neighbors:
		assert_true(button.disabled,
			"力竭时邻接按钮须 disabled，得到可按的 '%s'" % [button.accessibility_name])
	var scavenge_btn := main.current_screen().get_node("%Scavenge") as Button
	assert_true(scavenge_btn.disabled, "力竭时搜刮按钮须 disabled（这一格明明可搜，禁的是「你搜不动」）")
	assert_true((main.current_screen().get_node("%LootLabel") as Label).text.contains(
		String(SkeletonBattleLog.UI["scavenge_spent"])),
		"搜刮那行得说明**为什么**按不动（显示成「今日已搜过」是假话——明天来还是搜不动）")

	# ---- ② 结算层：绕过 disabled 直发信号，两个动作都必须被拒且**一位状态都不动** ----
	var before := StateHash.of(main.game_state())
	var day_before := int(main.game_state()["current_day"])
	var bag_before := _bag_size(main)

	main.current_screen().move_requested.emit("tile.qinghe.town")
	assert_push_error("无法出行")
	assert_eq(String(main.game_state()["player_tile"]), tile, "被拒的移动不得挪动玩家")
	assert_eq(int(main.game_state()["current_day"]), day_before, "被拒的移动不得推进天数（天数是整个免费循环的计时器）")

	main.current_screen().scavenge_requested.emit()
	assert_push_error("搜刮不动")
	assert_eq(_bag_size(main), bag_before, "被拒的搜刮不得进货")
	assert_eq(int(main.game_state()["current_day"]), day_before, "被拒的搜刮同样不得推进天数")
	assert_eq(StateHash.of(main.game_state()), before,
		"两次被拒之后整份 GameState 须逐位不变（**不拿 hp 判**——hp 本来就是 0，那是失败值本身）")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "被拒也要停在世界屏（按了必有反应）")


## 行囊里所有物品的件数总和（`_holds` 口径外的粗计数，只用来判「有没有多出东西」）。
func _bag_size(main: SkeletonMain) -> int:
	var owned: Dictionary = (main.game_state()["inventory"] as Dictionary)["owned"]
	var total: int = 0
	for id in owned:
		total += int(owned[id])
	return total


## **力竭时另外两个「消耗世界资源」的入口也挡住**：作恶（改 wanted/law_heat）与迎战（boss/世界遭遇）。
## 两者都是结算层 fail-loud + 停在世界屏；UI 那侧的 disabled 由下一条量。
## **对照组**：把血补回 1 点，同样两次调用就都放行了 —— 没有它，「被拒」会被「这两个入口本来就不通」满足。
func test_a_spent_player_can_neither_commit_crimes_nor_pick_a_fight() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var crime_id: String = String((SkeletonMain._crime_choices(
		SkeletonGameState.load_crime_defs())[0] as Dictionary)["id"])
	_arrange_hp(main, 0)
	_refresh_world(main)
	var before := StateHash.of(main.game_state())

	main._on_crime_requested(crime_id)
	assert_push_error("作恶不动")
	assert_eq(StateHash.of(main.game_state()), before, "被拒的作恶不得抬 wanted/law_heat")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "被拒也要停在世界屏")

	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	assert_push_error("无法迎战")
	assert_eq(StateHash.of(main.game_state()), before,
		"被拒的迎战不得推进 battles_fought/next_seed/连败（0 血入场 = 开局即死的一按必输）")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "被拒也要停在世界屏，不进战斗屏")

	# ---- 对照：补回 1 点血，两个入口立刻都通 ----
	_arrange_hp(main, 1)
	main._on_crime_requested(crime_id)
	assert_ne(StateHash.of(main.game_state()), before, "对照：1 血时作恶确实会改 state（否则上面测的是空气）")
	main._enter_world_battle("enc.qinghe.bamboo_ambush")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "对照：1 血时迎战确实进得了战斗屏")
	await get_tree().process_frame


## 力竭时**作恶与强敌两组按钮也 disabled**（UI 那一半，补齐上一条的结算层）。
## 强敌要站在破庙那格才谈得上 disabled 的原因是「力竭」而不是「不在这格」，故先把人放到 boss 格上。
func test_spent_world_screen_disables_crime_and_boss_buttons() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_at_boss_tile(main)
	_refresh_world(main)
	var crime_box := main.current_screen().get_node("%CrimeBox") as VBoxContainer
	assert_gt(crime_box.get_child_count(), 0, "前提：作恶区有按钮")
	assert_false((crime_box.get_child(0) as Button).disabled, "对照：有血时作恶按钮可按")
	assert_false((main.current_screen().get_node("%BossFight") as Button).disabled,
		"对照：站在破庙且有血时「挑战」可按")

	_arrange_hp(main, 0)
	_refresh_world(main)

	assert_eq((main.current_screen().get_node("%CrimeBox") as VBoxContainer).get_child_count(),
		crime_box.get_child_count(), "力竭时作恶按钮仍在（disabled，不是消失）")
	for child in (main.current_screen().get_node("%CrimeBox") as VBoxContainer).get_children():
		assert_true((child as Button).disabled, "力竭时作恶按钮须 disabled")
	var boss_btn := main.current_screen().get_node("%BossFight") as Button
	assert_true(boss_btn.visible, "力竭时「挑战」按钮仍摆在那里（同未解锁 build 的处理）")
	assert_true(boss_btn.disabled, "力竭时「挑战」须 disabled —— 0 血入场开局即死，那不是难度是骗点击")


## **力竭挡的是「消耗世界资源」的动作，不是所有动作** —— 服药/换装/参悟/改练**照常可做**。
## 没有这一条，D-13 就可能把玩家锁进一个连药都嗑不了的真死锁（那才是最坏的形态）。
## 断言钉的是**具体后果**（血真回了 / 槽真装上了 / 台账真多了一门），不是「按钮存在」。
func test_being_spent_never_blocks_the_way_out() -> void:
	var pill := _first_consumable(true)
	var manual := _manual_teaching_any()
	var weapon := _first_equippable()
	assert_not_null(pill, "前提：内容库里有恢复品")
	assert_not_null(manual, "前提：内容库里有秘籍")
	assert_not_null(weapon, "前提：内容库里有可装备的东西")
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_owned(main, manual.id)
	_arrange_owned(main, weapon.id)
	_arrange_hp(main, 0)
	_refresh_world(main)

	# 换装：力竭照样穿得上（备好下一步）。
	main._on_equip_requested(weapon.id)
	assert_eq(String(((main.game_state()["inventory"] as Dictionary)["equipped"] as Dictionary)[weapon.equip_slot]),
		weapon.id, "力竭不该挡住换装")
	# 参悟：力竭照样看得懂书。
	main._on_learn_requested(manual.id)
	assert_true(SkeletonGameState.learned_skills(main.game_state()).has(manual.learn_skill_id),
		"力竭不该挡住参悟")
	# 改练：力竭照样改得了在练的那套（改成刚解锁的那一套，证明它真的换了）。
	var unlocked: Array = SkeletonGameState.unlocked_builds(main.game_state())
	assert_gt(unlocked.size(), 1, "前提：参悟之后不止一套 build 可选")
	main._on_build_requested(String(unlocked[1]))
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), String(unlocked[1]),
		"力竭不该挡住改练")
	# 服药：**唯一的出路**，必须畅通。
	_arrange_owned(main, pill.id)
	_refresh_world(main)
	main._on_consume_requested(pill.id)
	assert_eq(SkeletonGameState.player_hp(main.game_state()), int(pill.consume_effects["hp"]),
		"服药是力竭的唯一出路 —— 它要是也被挡住，D-13 就把玩家锁进了真死锁")
	assert_true(SkeletonGameState.can_act(main.game_state()), "喝完药人就该动得了")


## 目录里字典序第一本教得了功法的秘籍（同 `_first_consumable` 的确定性口径）。
func _manual_teaching_any() -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.MANUAL_TYPE and not d.learn_skill_id.is_empty() \
				and SkeletonGameState.BUILD_UNLOCK_SKILL.values().has(d.learn_skill_id):
			return d
	return null


# ---------- 21) D-17a：把 run seed 从编译期常量提升为 GameState 的一等输入 ----------
#
# **病灶（D-16 实测，`reports/d16_loopsim_seed1.md`）**：`new_game()` 恒播 `next_seed = BASE_SEED = 1`，
# 且 `_get_world_rng()` 也恒用 `BASE_SEED` 开世界流 → **每个玩家的每一局都逐位相同**。于是这条链是
# **确定性的**：新游戏满血 120、行囊空 → 清河镇只有竹林道一个邻居 → 必触 `enc.qinghe.bamboo_ambush`
# → 战斗种子 1 → seed 1 是必败那场（本文件凡需玩家活着走出来的地方都显式改用 `SURVIVED_AMBUSH_SEED`
# = 6，正是这条的佐证）→ 0 血 → D-13 力竭闸 → 空行囊 → **无任何合法动作**。
#
# **本节只钉「①每一局都相同」这一件事，不钉「②第 2–7 天死锁」。** ② 的真修法是 STATUS 顶部那张
# A/B/C 三候选表（用户拍板）或内容侧，都不在 skeleton 一家范围内。**但 ① 是 ② 的任何一个答案能生效的
# 前置条件**：今天即使加一颗「重开一局」按钮，按下去也是逐位相同的那场必败。

## D-17a 的两个测试用种子（**都不是 `BASE_SEED`**，故「值从本局的种子来」与「值是编译期常量」分得开）。
## 前者取一个毫秒量级的值（≈2026 年的 `run_seed_from_clock()` 读数），使它同时充当「毫秒量级能安全
## round-trip 过存档」的实证 —— 存档是 JSON，量级必须 < 2^53（见 `SkeletonMain.run_seed_from_clock`）。
const RUN_SEED_A: int = 1782000042001
const RUN_SEED_B: int = 424242
const SKELETON_LAB_DIR := "res://labs/skeleton_lab/"
const MAIN_SRC := "res://labs/skeleton_lab/main.gd"


## **D-17a 的主门：两局不同种子 = 两局不同的游戏。**
##
## 四件事各钉一条，缺哪一条都能被一种失败态满足：
##   ① 值从**本局的种子**来，不是编译期常量（`new_game()` 没吃到注入值 → 红）；
##   ②（同一条的另一半）**首战种子也是它** —— 只改世界流不改 `next_seed`，那场必败的埋伏原封不动；
##   ③ 它真的到了**世界流**，不只是战斗线（缺这半条 = 世界线仍逐位相同，只有战斗换了）；
##   ④ **盘上那份档也带着它**（否则退出重进又退回常量世界线）。
##
## **⚠ 不写成「两次新游戏种子不同」**：那依赖真实时钟推进，而 Windows 计时器 15.6 ms 分辨率会让它
## **间歇性变红** —— 而一条会随机变红的门会训练所有人忽略它。故两局的种子都是**注入**的。
##
## **⚠ ④ 那条要在 `b` 开局之前读**：两个 Main 共用 `TEST_SAVE_DIR`，而 `_peek_save` 走
## `SaveManager.load_latest`（取最新槽）—— `b` 的 `_on_new_game_requested` 一 `_persist`，
## `a._peek_save()` 读到的就是 `b` 那一局了（**本棒实测确认**：按「先 boot b 再读 a 的盘」写，
## 该断言红字为 `424242 != 1782000042001`）。
func test_two_new_games_with_different_run_seeds_are_two_different_runs() -> void:
	var a := _boot_with_run_seed(RUN_SEED_A)
	(a.current_screen().get_node("%NewGame") as Button).pressed.emit()

	# ① 值从本局的种子来，不是编译期常量
	assert_eq(int(a.game_state()["run_seed"]), RUN_SEED_A,
		"「新游戏」须把本局的种子播进 GameState（还是 %d = 编译期常量没被换掉）" % [SkeletonGameState.BASE_SEED])
	assert_eq(int(a.game_state()["next_seed"]), RUN_SEED_A, "首战种子必须是本局的种子")

	# ④ 盘上那份档也带着它（**在 b 覆盖同一个存档目录之前读**，见本函数注释）。
	# **`.get(键, -1)` 而不是 `[键]`**：`_persist` 漏掉这个键时，`["run_seed"]` 抛的是一行引擎错误
	# （`Invalid access to property or key`），红字说不出这条断言要说的话；`-1` 不是任何合法 run_seed
	# （`is_valid` 要求 ≥0），故它既判得了红、又不会被真实值冒充（同 `_screen_child_count` 的 −1 手法）。
	assert_eq(int(a._peek_save().get(SkeletonGameState.RUN_SEED_KEY, -1)), RUN_SEED_A,
		"存档里也得带着本局的种子 —— 否则退出重进又退回那条常量世界线")

	var b := _boot_with_run_seed(RUN_SEED_B)
	(b.current_screen().get_node("%NewGame") as Button).pressed.emit()
	(b.current_screen().get_node("%ConfirmNewJourney") as Button).pressed.emit()

	# ③ 它真的到了世界流，不只是战斗线（缺这半条 = 世界线仍逐位相同）
	assert_eq(a.world_rng_seed(), RUN_SEED_A, "世界 RngService 的根种子须是本局的种子，不是 BASE_SEED")
	assert_eq(b.world_rng_seed(), RUN_SEED_B, "同上（另一局）")
	assert_ne(a.world_rng_seed(), b.world_rng_seed(),
		"两局的世界流必须分叉 —— 相等 = 「什么时候撞上遭遇」仍是同一个剧本")
	assert_ne(int(a.game_state()["next_seed"]), int(b.game_state()["next_seed"]),
		"两局的首战也必须分叉 —— 相等 = 「出城第一场」仍是同一场")


## **世界线那一半单独再钉一次**（主门钉的是「两局分叉」，本条钉「这一局的世界流读的是 state 里那个值」）。
##
## **arrange 走真存档而不是直写 `_state`**：注入的 run seed（`_boot()` = `BASE_SEED`）与档里的 7 **不同**，
## 于是「世界流读的是 state 里的值」与「读的是 Main 缓存的注入值」这两种实现在本条上给出不同读数 ——
## 直写 `_state` 也能测，但那样就少证明了一件事：读档续玩的那一局用的是**档里**那条世界线。
func test_a_run_seed_reaches_the_world_stream_not_only_the_battle_line() -> void:
	assert_true(SaveManager.save(TEST_SAVE_DIR, SkeletonGameState.new_hex_game(7)), "前提：写得进测试存档目录")

	var main := _boot()   # 注入 BASE_SEED（1）—— 与档里的 7 不同，故两种实现分得开
	main._on_world_requested()

	assert_eq(SkeletonGameState.run_seed(main.game_state()), 7, "前提：「世界」按钮在无进行中 state 时读了那份档")
	assert_eq(main.world_rng_seed(), 7,
		"世界流的根种子须来自 **state 里的 run_seed**（读到 %d = 它读的是编译期常量或 Main 的注入值）"
			% [SkeletonGameState.BASE_SEED])


## **老档兼容：v4 档没有 `run_seed` 键，仍然是一份能玩的、与今天逐位相同的档。**
##
## `run_seed` 是**可选键**（同 `world_rng_cursors` 的既定模式）：本键不进迁移链、不 bump 任何版本，
## 缺失即降级为 `BASE_SEED`。**为什么是降级而不是判损坏**：判损坏 = 所有历史存档立刻变「无档」；
## 而降级的语义恰好是「这份老档就是那条写死的世界线」—— 它本来也确实是。
func test_a_v4_save_without_run_seed_still_plays_the_authored_run() -> void:
	var old_save: Dictionary = SkeletonGameState.new_game(RUN_SEED_A)
	old_save.erase(SkeletonGameState.RUN_SEED_KEY)   # ← v4 老档的形状：这个键那时还不存在
	assert_true(SkeletonGameState.is_valid(old_save),
		"缺 run_seed 的老档必须仍过形状门 —— 判损坏 = 所有历史存档立刻变「无档」")
	assert_eq(SkeletonGameState.run_seed(old_save), SkeletonGameState.BASE_SEED,
		"缺键须降级为 BASE_SEED（= 今天那条世界线），不是 0、不是随便一个值")
	assert_true(SaveManager.save(TEST_SAVE_DIR, old_save), "前提：写得进测试存档目录")

	var main := _boot_with_run_seed(RUN_SEED_B)      # 注入一个**不同**的值，证明老档没被它顶掉
	assert_true(main.has_save(), "缺 run_seed 的老档必须仍被当成可用存档（否则「继续」变成假按钮）")
	main._on_world_requested()
	assert_false(main.game_state().has(SkeletonGameState.RUN_SEED_KEY),
		"读档不该凭空给老档补上一个种子（本键不进迁移链）")
	assert_eq(main.world_rng_seed(), SkeletonGameState.BASE_SEED,
		"老档的世界流须与今天同根（BASE_SEED）—— 读到 %d 说明新开的种子把老档那一局顶掉了" % [RUN_SEED_B])


## **护栏：重开一局什么也带不过去。**
##
## 拿一份第 30 天、有物品/已学功法/带 wanted/带伤/打过仗的 state，走**真实入口**（菜单「新游戏」按钮）
## 重开一局，结果必须与从零 `new_hex_game(k)` **深度逐位相等**。
##
## **为什么这条是护栏而不是重复**：run seed 让「重开一局」第一次变成一个**有意义**的动作（此前重开一百次
## 都是同一场必败），于是它也第一次成为一条玩家会反复走的路径 —— 而本阶段栽过三次的「免费机制」
## （P1 被擒优于逃脱 · D-13 的 HP=0 吸收态 · D-16「不吃药」落进吸收态）共同形状正是
## 「**可重复的动作，收益为正、代价为零 → 状态线性累积**」。本条把「重开 = reset 而不是 accumulate」
## 钉成结构事实：只要 `new_game` 哪天开始「继承」任何东西（保留物品/保留已学功法/保留战绩），本条即红。
func test_restarting_carries_nothing_across_runs() -> void:
	var main := _boot_with_run_seed(RUN_SEED_B)
	main._state = _a_run_in_progress()
	assert_ne(int(main._state["current_day"]), 0, "前提：这是一局进行了一阵子的游戏")

	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()

	var from_scratch: Dictionary = _expected_current_rich_town(SkeletonGameState.new_hex_game(RUN_SEED_B))
	assert_eq(main.game_state(), from_scratch,
		"重开一局的结果必须与从零开一局逐位相等 —— 任何「继承」都会让「重开」从 reset 变成 accumulate")
	assert_eq(main._peek_save(), from_scratch, "盘上那份档同理（内存里重开了、盘上还留着上一局 = 分裂状态）")


## 测试**布置**：一份「进行了一阵子」的 state（第 30 天、打过仗、带伤、有物品、学过功法、带通缉、换过 build）。
## 逐个字段都是护栏要盯的「可能被继承的东西」。
func _a_run_in_progress() -> Dictionary:
	# Deliberately historical prior run: restart must discard these V1 holdings
	# and preset facts while the resulting fresh constructor stays production V2.
	var s: Dictionary = SkeletonGameState.new_game()
	s["wanted"] = _high_wanted_state()["wanted"].duplicate(true)
	s["current_day"] = 30
	s["battles_fought"] = 9
	s["next_seed"] = 10
	s["player_tile"] = SkeletonGameState.BOSS_TILE
	((s["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 17
	(s["player"] as Dictionary)["loadout_id"] = SkeletonGameState.BUILD_CHOICES[1]
	var manual: LtItemDef = _manual_teaching_any()
	assert_not_null(manual, "前提：目录里有教得了 build 的秘籍")
	((s["inventory"] as Dictionary)["owned"] as Dictionary)[manual.id] = 3
	(s["inventory"] as Dictionary)["learned_skills"] = [manual.learn_skill_id]
	(s["record"] as Dictionary)["wins"] = 4
	(s["scavenged"] as Dictionary)[SkeletonGameState.BOSS_TILE] = 29
	return s


## **结构门：`run_seed` 从不经 Reducer 被写。**
##
## 硬约束 #1 的正确读法是「状态**变化**必须经 reducer」，而 `run_seed` 不是变化 —— 它是 `new_game`
## 播种的初始值，同 `schema_version`：一局开始时定下、此后一位不变。故正确的钉法不是「让它走 WorldDelta」，
## 而是**证明它永远不走**：任何一条 `target_path` 指向它，就说明有人开始把它当可变玩法字段改了。
##
## 扫法沿用 `test_no_screen_holds_a_battle_resolution_entry_point`（剥 `#` 之后的注释——本 lab 的注释里
## 就写着这些词，不剥就是假红）。
func test_run_seed_is_never_written_through_a_world_delta() -> void:
	var files: Array = _gd_files_under(SKELETON_LAB_DIR)
	assert_gt(files.size(), 3, "前提：真扫到了本 lab 的源码（扫到 %d 份）" % [files.size()])
	var delta_lines: int = 0
	var offenders: Array = []
	for path in files:
		var lineno: int = 0
		for raw in FileAccess.get_file_as_string(String(path)).split("\n"):
			lineno += 1
			var code: String = String(raw).split("#")[0]
			if not code.contains("target_path"):
				continue
			delta_lines += 1
			if code.contains("run_seed") or code.contains("RUN_SEED_KEY"):
				offenders.append("%s:%d" % [path, lineno])
	# 没这一条，源码里一条 target_path 都扫不到时下面那条断言恒绿（空集里当然找不到违规）。
	assert_gt(delta_lines, 0, "前提：真扫到了 WorldDelta 的 target_path 构造点")
	assert_eq(offenders, [],
		"run_seed 是 new_game 播种的初始值，永不经 Reducer 写（同 schema_version）；违规处：%s" % [offenders])


## **结构门：`main.gd` 里只有一处读时钟，且没有无参 `new_game()`。**
##
## **为什么需要它**：`check_rng.py` 的文件头 §已知边界 明写「非 RNG 不确定源（`Time.*`/`hash()`）本门不拦」
## —— 也就是说随机守卫**看不见**时钟。而「将来第三个开局入口忘了传种子」这种缺陷**要跑满一局才看得见**
## （那一局会安静地退回常量世界线），行为断言抓不到它。故用源码扫描兜底：
##   ① `Time.` 只准出现在 `run_seed_from_clock`（多一处 = 多一个不落存档、不可复现的不确定源）；
##   ② 一处无参 `new_game()` 都不准有（= 一个忘了传种子的开局入口）。
func test_only_one_place_in_main_reads_the_clock() -> void:
	var src: String = FileAccess.get_file_as_string(MAIN_SRC)
	assert_true(src.contains("run_seed_from_clock"), "前提：真读到了 main.gd 源码")
	var clock_sites: Array = []
	var bare_new_game: Array = []
	var current_func: String = "<顶层>"
	var lineno: int = 0
	for raw in src.split("\n"):
		lineno += 1
		var code: String = String(raw).split("#")[0]
		var stripped: String = code.strip_edges()
		if stripped.begins_with("func ") or stripped.begins_with("static func "):
			current_func = stripped.split("(")[0].split(" ")[-1]
		if code.contains("Time."):
			clock_sites.append("%d(%s)" % [lineno, current_func])
		if code.contains("new_game()"):
			bare_new_game.append("%d(%s)" % [lineno, current_func])
	assert_eq(clock_sites.size(), 1, "main.gd 里只准有一处读时钟，实测：%s" % [clock_sites])
	assert_true(String(clock_sites[0] if clock_sites.size() > 0 else "").contains("(run_seed_from_clock)"),
		"那一处必须在 run_seed_from_clock 里，实测：%s" % [clock_sites])
	assert_eq(bare_new_game, [],
		"main.gd 不准出现无参 new_game()（= 一个忘了传种子、会安静退回常量世界线的开局入口）；违规处：%s"
			% [bare_new_game])


# ---------- D-18：匪患披露真的走到了运行时那一屏 ----------

## **端到端那一段**（`test_world_screen` 量的是屏本身，这一条量的是「按下『新游戏』之后玩家真看到的」）。
## 病灶形状是 D3 的那一个：一条数据在**某一层**接对了，却没接进玩家实际走的那条路 ——
## 世界屏的 context 由 `SkeletonMain.world_context` 下推，而匪患披露刻意**没有新增 context 键**
## （它从既有的 `state` 现算，同 D-2 的气血行），故这条链一旦断，只会断在「新游戏没跑那次到达」上。
##
## 断言的是整串：只断言「按钮上有『匪患』二字」会被「三档印同一句」满足（见 test_world_screen 那条）。
func test_the_first_world_screen_a_player_sees_discloses_the_source_bamboo_route() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	main._on_world_requested()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "前提：按「新游戏」后显式进入世界屏")

	_assert_fresh_town_hex_routes(main.current_screen())
	var bamboo := _map_button(main.current_screen(), "tile.qinghe.bamboo_road")
	assert_not_null(bamboo, "the existing bamboo route remains a real source neighbor")
	if bamboo == null:
		return
	# **P2 起这颗按钮上有第四格**（回顾式战绩）。新游戏 `battles_fought == 0` → 「未曾交手」，
	# 而那正是这条通道的诚实边界：**第一次路过时它是空的，而那恰恰是最需要经验的时刻。**
	# 端到端这一条把它钉在玩家真会看到的第一屏上 —— 屏本身那几条差值门在 `test_world_screen`。
	# **W-1 起括号里第一格是脚程**（`路上 2 天` —— 竹林道 `travel_cost = 2`）。
	# 这一条是它的端到端那一半：玩家按下「新游戏」看到的**第一屏第一颗按钮**上就有价钱。
	# **W3 起匪患与战绩之间多一格内力供给**（竹林道只挂 `bamboo_ambush`：玩家 6 / 两个敌人各 1）。
	# 它是这一屏上**第一句关于「打起来会是什么样」的话**——在此之前屏只说得出「会不会打起来」
	# 与「你打赢过谁」。**这一条走的是玩家真按的那条路**（`world_context` 第 14 个键要真的
	# 被 `_goto_world` 带下去；只在 `test_world_screen` 里挂上是 D3 那个病的形状）。
	assert_eq(bamboo.accessibility_name, "%s（%s · %s · %s · %s · %s）" % [
			"竹林道",
			String(SkeletonBattleLog.UI["travel_days"]) % [2],
			String(SkeletonBattleLog.VISIBILITY_TEXT["rough"]),
			String(SkeletonBattleLog.BANDIT_BAND_TEXT["common"]),
			String(SkeletonBattleLog.UI["qi_flow"]) % [
				String(SkeletonBattleLog.UI["qi_flow_one"]) % [6],
				String(SkeletonBattleLog.UI["qi_flow_one"]) % [1]],
			String(SkeletonBattleLog.UI["tally_untested"])],
		"新游戏第一屏的竹林路线：出生格的邻居须已是「粗知」、写明匪患、并写明这一步要付几天 —— "
		+ "在 D-18 之前它是「竹林道（未知）」，玩家对唯一那条路一无所知")


## **Y1 端到端：按下「新游戏」的那一屏，必须说得出「那几本秘籍在哪」。**
##
## **这一条为什么不能只挂在 `test_world_screen` 上**（D3 那个病的形状，本棒是它的第 N 次）：
## 那边的 `_mount` **自己把掉表目录传给了 `world_context`**，而运行时那份是 `_goto_world` 从
## Main 的 `_loot_tables` 带下去的 —— **`loot_tables` 有空默认值，漏传不会编译红**，
## 只会让这一整句话在玩家真按的那条路上悄悄消失，而屏层每一条门照绿。
## 故这一条走的是玩家真按的那条路：`%NewGame` → `_goto_world` → `world_context` → `%BuildLabel`。
##
## **断言整串而不只是「含破庙二字」**：只断言地名会被「印一句写死的话」满足，
## 而这一行的三格（地名 / 路上几天 / 那儿的收获里几成是你缺的）各担一件事，少一格意思就变了 ——
## 只有地名 = 「去破庙拿书」，加上占比才是 charter 那个动词：**刷**。
func test_the_first_world_screen_a_player_sees_says_where_the_other_builds_come_from() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	main._on_world_requested()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "前提：按「新游戏」后显式进入世界屏")
	var label := main.current_screen().get_node("%BuildLabel") as Label
	var context := SkeletonMain.world_context(main.game_state(), main._crime_defs,
		main._item_defs, {}, [], false, {}, main._loot_tables)
	var trail := context["manual_trail"] as Dictionary
	assert_false(trail.is_empty(), "the public world context must disclose a manual source")
	if trail.is_empty():
		return
	var source_id := String(trail["tile_id"])
	var source_offer := SkeletonGameState.travel_offer(main.game_state(), source_id)
	assert_true(SkeletonGameState.is_valid_travel_offer(source_offer,
		String(main.game_state()["player_tile"]), source_id))
	assert_eq(int(trail["days"]), int((source_offer["quote"] as Dictionary)["days_elapsed"]),
		"the disclosed manual-source distance must equal the live public travel quote")
	assert_eq(int(trail["chance_percent"]), 30)
	var want: String = "装备、心法、经脉与牌组" \
		+ String(SkeletonBattleLog.UI["build_trail"]) % [
			String(trail["display_name"]), String(SkeletonBattleLog.UI["travel_days"]) % [
				int((source_offer["quote"] as Dictionary)["days_elapsed"])], int(trail["chance_percent"])]
	assert_eq(label.text, want,
		("新游戏第一屏的「武学」那一行须写明那几本秘籍出在哪、走过去几天、那儿的收获里几成是他缺的 —— "
			+ "得到 '%s'。在 Y1 之前，屏上只有三颗写着「（需参悟 雷音拳谱）」的灰按钮，"
			+ "而全游戏说得出「雷音拳谱从哪来」的那一行（Q-3）只在玩家已经站到破庙上时才开口 —— "
			+ "而第一屏也必须显示当前世界报价") % [label.text])


	assert_true(bool(context.get("build_workspace_ready", false)))
	assert_not_null(main.current_screen().find_child("BuildWorkspaceOpen", true, false))
	assert_true(RichInventory.is_valid(main.game_state()[SkeletonGameState.INVENTORY_KEY]))

	# The historical exact prefix remains promised. Initialize V1 through public
	# upgrades, persist it in a separate fixture directory, and press real Continue.
	var legacy_state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var expanded: Variant = SkeletonGameState.plan_qinghe_hex_expansion(legacy_state)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary: return
	legacy_state = expanded["candidate_state"]
	var civil := SkeletonGameState.plan_upgrade_civil_life(legacy_state)
	assert_true(civil["ok"], str(civil.get("diagnostic", "")))
	if not civil["ok"]: return
	legacy_state = civil["candidate_state"]
	assert_true(LtInventory.is_valid(legacy_state[SkeletonGameState.INVENTORY_KEY]))
	assert_false(legacy_state.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	var legacy_dir := TEST_SAVE_DIR.path_join("manual_trail_historical")
	var saved := SaveManager.save(legacy_dir, legacy_state)
	assert_true(saved)
	if not saved: return
	# Keep the actual first saved Town2/V1 image and derive what real Continue
	# will adopt; the definition-ID/manual-prefix owner itself stays unchanged.
	assert_eq(legacy_state[SkeletonGameState.QINGHE_TOWN_KEY]["schema_version"], SkeletonGameState.QINGHE_CIVIL_SCHEMA_VERSION)
	assert_eq(SaveManager.load_latest(legacy_dir, SkeletonGameState.save_state_migrations()), legacy_state)
	var legacy_hash := StateHash.of(legacy_state)
	var legacy_path := legacy_dir.path_join(SaveManager.BASENAME + SaveManager.EXT)
	var legacy_bytes := FileAccess.get_file_as_bytes(legacy_path)
	var roster_plan := SkeletonGameState.plan_expand_civil_roster(legacy_state, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), str(roster_plan.get("diagnostic", "")))
	if not roster_plan.get("ok", false): return
	assert_eq(roster_plan["pre_state_hash"], legacy_hash)
	var expected: Dictionary = roster_plan["candidate_state"]
	var unchanged := expected.duplicate(true)
	unchanged[SkeletonGameState.QINGHE_TOWN_KEY] = legacy_state[SkeletonGameState.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(unchanged, legacy_state, "roster adoption preserves all non-Town owner facts")
	assert_true(LtInventory.is_valid(expected[SkeletonGameState.INVENTORY_KEY]))
	assert_false(expected.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	assert_eq(StateHash.of(legacy_state), legacy_hash)
	assert_eq(FileAccess.get_file_as_bytes(legacy_path), legacy_bytes, "detached roster plan cannot rewrite the saved source")
	var legacy_main := MAIN_SCENE.instantiate() as SkeletonMain
	legacy_main.set_save_dir(legacy_dir)
	legacy_main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(legacy_main)
	var continue_button := legacy_main.current_screen().get_node("%Continue") as Button
	assert_false(continue_button.disabled)
	continue_button.pressed.emit()
	assert_eq(legacy_main.game_state(), expected, "actual Continue adopts the roster and preserves the complete V1 equipment/manual owner")
	assert_eq(SaveManager.load_latest(legacy_dir, SkeletonGameState.save_state_migrations()), expected)
	assert_eq(StateHash.of(legacy_state), legacy_hash, "the original Town2/V1 source remains untouched")
	legacy_main._on_world_requested()
	assert_eq(legacy_main.current_screen_id(), SkeletonScreen.WORLD)
	var legacy_context := SkeletonMain.world_context(legacy_main.game_state(), legacy_main._crime_defs,
		legacy_main._item_defs, {}, [], false, {}, legacy_main._loot_tables)
	assert_false(bool(legacy_context.get("build_workspace_ready", false)))
	var legacy_trail := legacy_context["manual_trail"] as Dictionary
	assert_false(legacy_trail.is_empty())
	if legacy_trail.is_empty(): return
	var legacy_source_id := String(legacy_trail["tile_id"])
	var legacy_offer := SkeletonGameState.travel_offer(legacy_main.game_state(), legacy_source_id)
	assert_true(SkeletonGameState.is_valid_travel_offer(legacy_offer,
		String(legacy_main.game_state()["player_tile"]), legacy_source_id))
	assert_eq(int(legacy_trail["days"]), int((legacy_offer["quote"] as Dictionary)["days_elapsed"]))
	assert_eq(int(legacy_trail["chance_percent"]), 30)
	var legacy_want: String = String(SkeletonBattleLog.UI["build"]) % [
		String(SkeletonBattleLog.BUILD_NAME[SkeletonGameState.PLAYER_LOADOUT])] \
		+ String(SkeletonBattleLog.UI["build_trail"]) % [String(legacy_trail["display_name"]),
			String(SkeletonBattleLog.UI["travel_days"]) % [int((legacy_offer["quote"] as Dictionary)["days_elapsed"])],
			int(legacy_trail["chance_percent"])]
	var legacy_label := legacy_main.current_screen().get_node("%BuildLabel") as Label
	assert_eq(legacy_label.text, legacy_want, "the retained V1 first-world label keeps its complete source-backed prefix and trail")


# ---------- X6：气血归零的最小可逆占位语义（勉强起身）的端到端那一半 ----------
#
# 状态层的判据（重复归零不得有净收益）钉在 `test_game_state`，屏层的（按钮文案/disabled/四档文案）
# 钉在 `test_world_screen`。**本节钉的是中间那一段**：按钮 → 信号 → Main → Reducer → 存盘 → 重绘。


## Main 接了世界屏的 `rally_requested`，换屏时也断开（防幽灵起身 —— 旧屏帧尾才死）。
func test_main_wires_and_disconnects_the_rally_signal() -> void:
	var main := _boot()
	main._on_world_requested()
	var world := main.current_screen()
	assert_true(world.rally_requested.is_connected(main._on_rally_requested), "Main 未接 rally_requested")
	main.goto(SkeletonScreen.MENU)
	assert_false(world.rally_requested.is_connected(main._on_rally_requested),
		"旧屏的 rally_requested 未断开（只连不断 = 幽灵起身，而它会真的扣掉气血上限）")


## **端到端**：0 血那一屏按下「勉强起身」→ 气血回到最低可行动线、上限少一份、**落盘**、屏当场改口。
##
## **走真按钮而不是直调 `rally`**：本条要证的正是「玩家够得着这条出路」——X2 实测 29 条 run seed 里
## 有 2 条是**一个动作都改不动**的真死局，而 X6 存在的理由就是把那两条变成「够得着但要付钱」。
##
## **落盘那一半非钉不可**：不落盘 = 退出重进就把代价洗掉了 = 又一条免费机制
## （同 D-2 把 hp 落盘那一棒的理由）。
func test_pressing_stand_up_costs_the_cap_persists_and_the_screen_changes_its_tune() -> void:
	var main := _boot()
	main._on_world_requested()
	_arrange_hp(main, 0)
	_refresh_world(main)
	var before_max := SkeletonGameState.player_hp_max(main.game_state())
	var btn := main.current_screen().get_node("%Rally") as Button
	assert_true(btn.visible and not btn.disabled, "前提：倒下那一屏有一颗按得动的「勉强起身」")

	btn.pressed.emit()

	var st := main.game_state()
	assert_eq(SkeletonGameState.player_hp(st), SkeletonGameState.MIN_ACTION_HP, "起身回到最低可行动线")
	assert_eq(SkeletonGameState.player_hp_max(st), before_max - SkeletonGameState.COLLAPSE_HP_MAX_COST,
		"上限须当场少一份（没少 = 起身是免费的）")
	assert_true(SkeletonGameState.can_act(st), "起身之后世界动作解禁（这就是那份收益）")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "按完仍在世界屏（按了必有反应）")
	assert_false((main.current_screen().get_node("%Rally") as Button).visible,
		"起来之后那颗按钮就该收起来（还摆着 = 一颗随时可按的自伤按钮）")
	# **动作真的解禁了**：不只是文案变了，邻接按钮从 disabled 变回可按（同 D-13 那条端到端的判据）。
	for button in _map_buttons(main.current_screen()):
		assert_false(button.disabled,
			"起身之后邻接按钮应重新可按，得到 '%s' 仍是 disabled" % [button.accessibility_name])

	# **落盘**：另起一个 Main 实例读同一个目录（诚实模拟冷启动，同本文件既有的跨实例持久手法）。
	var reloaded := _boot()
	assert_eq(SkeletonGameState.player_hp_max(reloaded._peek_save()), before_max - SkeletonGameState.COLLAPSE_HP_MAX_COST,
		"折损后的上限必须落盘 —— 不落盘 = 退出重进就把代价洗掉了")


## **X6 的目的地：一场真战斗把玩家打到 0 血之后，他仍然有一个够得着、且明码标价的动作。**
##
## **这一条正对着 X2 那两条 seed**（`observable_greedy` 与 `oracle_rollout` 都活不下来、
## `dead_end_sweep` 报「能按的 0 个」）。走的是玩家真实路径：新游戏 → 世界 → 打一场赢不了的仗 → 回世界屏。
##
## **Z-3：那一场从「必经之路的埋伏」换成了具名夹具** `SPENT.KILLS_A_FRESH_PLAYER`。
## 本条要的从来不是竹林道，是「一场**真结算**的败仗」这个机制事实（对照：手搓 `hp = 0` 会绕过
## `record`/`next_seed`/`battles_fought`，那正是 D3/G5 病灶的形状）。夹具还杀不杀得动人，
## 由 `test_the_death_fixture_still_kills_a_fresh_player` 单独钉 —— **它红的时候点名的是夹具本身**。
##
## **它同时钉住「不是白送」**：起身之后上限严格更低（差值形式）。少了这一半，「按下去有反应」
## 会被「一颗免费的复活按钮」满足 —— 那正是评审判据里判出局的形状。
func test_after_a_real_fight_knocks_the_player_out_there_is_still_a_priced_way_forward() -> void:
	var main := _boot()
	main._on_world_requested()
	var full := SkeletonGameState.player_hp_max(main.game_state())
	main._enter_world_battle(SPENT.KILLS_A_FRESH_PLAYER)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：那一场赢不了的仗真的打起来了")
	await get_tree().process_frame
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "前提：打完回世界屏")
	assert_eq(SkeletonGameState.player_hp(main.game_state()), 0,
		"前提：夹具那一场（%s）把满血玩家打到 0 血（不再成立时**本条不该是第一个红的** ——"
			% [SPENT.KILLS_A_FRESH_PLAYER]
		+ "`test_the_death_fixture_still_kills_a_fresh_player` 会带着替补名单先红）")
	assert_false(SkeletonGameState.can_act(main.game_state()), "前提：D-13 的力竭闸照常把世界动作全挡住")

	var btn := main.current_screen().get_node("%Rally") as Button
	assert_true(btn.visible and not btn.disabled,
		"打到 0 血之后必须有一个够得着的动作 —— X2 实测的那两条 seed 上，此刻能按的动作是 0 个")
	btn.pressed.emit()

	assert_true(SkeletonGameState.can_act(main.game_state()), "按下去之后这一局能继续了")
	assert_lt(SkeletonGameState.player_hp_max(main.game_state()), full,
		"但它不是白送的：气血上限必须严格更低（相等 = 一颗免费的复活按钮）")


## `dir_path` 下（含子目录）全部 `.gd` 的 res:// 路径，**按路径字典序**（确定性）。
func _gd_files_under(dir_path: String) -> Array:
	var out: Array = []
	var dir := DirAccess.open(dir_path)
	if dir == null:
		return out
	for f in dir.get_files():
		if String(f).ends_with(".gd"):
			out.append(dir_path + String(f))
	for sub in dir.get_directories():
		out.append_array(_gd_files_under(dir_path + String(sub) + "/"))
	out.sort()
	return out


# ---------- Q-1：战利品（打赢一场仗本身产生收益）的端到端竖切 ----------

## 这一场按登记该掉几件（由那张**真表**自己算出，不写死数字 —— 同 `_expected_drop_count` 的口径）。
func _expected_spoils_count(enc_id: String) -> int:
	var table_id := SkeletonGameState.battle_spoils_table_id(enc_id)
	assert_ne(table_id, "", "前提：'%s' 登记了战利品表" % [enc_id])
	var tables := SkeletonGameState.load_loot_tables()
	assert_true(tables.has(table_id), "前提：战利品表 '%s' 在 loot 目录里" % [table_id])
	var t: LtLootTableDef = tables[table_id]
	return (t.roll_count if not t.entries.is_empty() else 0) + t.guaranteed.size()


## **Q-1 端到端验收（正例）**：走一步撞上埋伏 → **打赢** → `SkeletonMain._take_spoils` →
## `SkeletonGameState.battle_spoils`（loot 流掷骰）→ `LtLootLedger.grant` → `Reducer.apply` → `_persist`，
## 而战报最后一行把搜出来的东西**印给玩家看**（否则这条通道对玩家是不存在的）。
##
## **为什么必须端到端而不是只测 `battle_spoils`**：这条通道有三个接缝，每一个断掉都产出「看着正常」的局面 ——
## Main 忘了调（背包不动、战报正常）· ctx 少了 `spoils` 键（背包动了、战报不说）· 没存盘（重开就没了）。
## 单元层一条也看不见。
##
## **种子**：默认 `next_seed = 1` 那一场是**必败**的（见文件尾那段说明），故显式换成
## `SURVIVED_AMBUSH_SEED` —— 打赢才有战利品，这正是本条要证的那件事。
func test_q1_a_won_world_battle_fills_the_bag_and_the_report_says_so() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	main.game_state()["next_seed"] = SURVIVED_AMBUSH_SEED   # arrange：玩家活着走出来的那一场
	var before := _owned_total(main)
	var expected := _expected_spoils_count("enc.qinghe.bamboo_ambush")

	_press_neighbor(main, "tile.qinghe.bamboo_road")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：撞上了埋伏并进了战斗屏")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["wins"]), 1,
		"前提：这一场打赢了（本条测的正是「赢了才有战利品」）")
	assert_eq(_owned_total(main), before + expected,
		"打赢之后行囊须按该遭遇登记的那张表应得的件数增加 —— 这就是「打赢一场仗本身产生收益」的全部证据")
	assert_true(SkeletonGameState.is_valid(main.game_state()), "战后搜身之后仍是合法 GameState")
	assert_true(main.has_save(), "战利品须随战果一并写盘（同 move/搜刮后存盘的纪律）")

	var screen := main.current_screen() as SkeletonBattleScreen
	var committed_hash := StateHash.of(main.game_state())
	var saved_before: Variant = SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(StateHash.of(saved_before), committed_hash, "inventory and canonical consequences already persisted")
	var spoils := screen.get("_spoils") as Array
	assert_false(spoils.is_empty(), "same Main context must carry the awarded item names")
	var prefix := String(SkeletonBattleLog.UI["spoils_found"]).split("%")[0]
	assert_false((screen.get_node("%Log") as RichTextLabel).text.contains(prefix))
	assert_eq((screen.get_node("%ReportDetail") as RichTextLabel).text, "")
	assert_true((screen.get_node("%Report") as Button).disabled)
	screen.call("_on_report_pressed")
	assert_false((screen.get_node("%ReportDialog") as Control).visible)
	await get_tree().process_frame
	await get_tree().process_frame
	(screen.get("_beat_timer") as Timer).stop()
	screen.call("_apply_beats_up_to", (screen.get("_beats") as Array).size() - 1)
	(screen.get_node("%Report") as Button).pressed.emit()
	assert_true((screen.get_node("%ReportDialog") as Control).visible)
	var detail := (screen.get_node("%ReportDetail") as RichTextLabel).text
	assert_true(detail.contains(prefix))
	for item in spoils:
		assert_true(detail.contains(String(item)), "post-result detail contains the exact committed spoils")
	assert_eq(StateHash.of(main.game_state()), committed_hash)
	assert_eq(StateHash.of(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations())), committed_hash)
	(screen.get_node("%ReportClose") as Button).pressed.emit()
	assert_eq(main.current_screen(), screen)



## **负对照（同一条通道、同一张已登记的表、只换了结局）**：打**输**一场 → 一件不掉、战报也不提。
## **没有这一条，上一条会被「每场仗都发东西」满足** —— 而那正是这条通道最容易滑成的形状。
##
## 用具名夹具 `SPENT.KILLS_A_FRESH_PLAYER`（黑风寨巡逻队，满血新游戏玩家赢不了的那一场）而不是
## 「某个碰巧会输的种子」：理由全文见那个夹具自己的文件头（Z-1 的诊断）。它**恰好也在 `BATTLE_SPOILS` 里**
## （登记的是 `loot.qinghe.blackwind_stash`），故本条测的确实是「赢没赢」这一个变量，不是「登不登记」。
func test_q1_a_lost_world_battle_pays_out_nothing_and_the_report_stays_quiet() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	var before := _owned_total(main)
	assert_ne(SkeletonGameState.battle_spoils_table_id(SPENT.KILLS_A_FRESH_PLAYER), "",
		"前提：这一场**登记了**战利品表 —— 否则本条测的就成了「没登记所以不掉」，与「赢没赢」无关")

	main._enter_world_battle(SPENT.KILLS_A_FRESH_PLAYER)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE, "前提：进了战斗屏")
	assert_eq(int(SkeletonGameState.battle_record(main.game_state())["losses"]), 1,
		"前提：这一场是输的（本条测的正是「输了什么也没有」）")
	assert_eq(_owned_total(main), before, "打输了一件都不该掉")

	var log := main.current_screen().get_node("%Log") as RichTextLabel
	assert_false(log.text.contains(String(SkeletonBattleLog.UI["spoils_found"]).split("%")[0]),
		"没掉东西时战报不该出现「战利品：」那一行（也不印「一无所获」—— 见 UI 表那一段的理由）")

	var screen := main.current_screen() as SkeletonBattleScreen
	assert_eq((screen.get_node("%ReportDetail") as RichTextLabel).text, "")
	await get_tree().process_frame
	await get_tree().process_frame
	(screen.get("_beat_timer") as Timer).stop()
	screen.call("_apply_beats_up_to", (screen.get("_beats") as Array).size() - 1)
	(screen.get_node("%Report") as Button).pressed.emit()
	assert_true((screen.get_node("%ReportDialog") as Control).visible)
	assert_false((screen.get_node("%ReportDetail") as RichTextLabel).text.contains(
		String(SkeletonBattleLog.UI["spoils_found"]).split("%")[0]))
	assert_eq(_owned_total(main), before)
	await get_tree().process_frame


## **boss 那颗按钮打赢了也不掉。** 它不是「boss 特殊」，而是「零天数代价、可无限重按」那一类的唯一实例
## （判据全文见 `SkeletonGameState.BATTLE_SPOILS` 的纪律 ① 与 `test_game_state` 的那条登记表门）。
## 本条是它的**行为侧**证据：站在破庙上反复按「挑战强敌」，行囊一件都不多。
##
## **变异钉**：往 `BATTLE_SPOILS` 加一行 `BOSS_ENC` → 本条当场红（且红字说得出为什么不许）。
func test_q1_the_boss_button_never_fills_the_bag_no_matter_how_often_it_is_pressed() -> void:
	var main := _boot_legacy_world()
	main._on_world_requested()
	_arrange_at_boss_tile(main)
	var day_before := int(main.game_state()["current_day"])
	var before := _owned_total(main)
	main._on_boss_requested()
	await get_tree().process_frame
	assert_gt(int(SkeletonGameState.battle_record(main.game_state())["wins"])
		+ int(SkeletonGameState.battle_record(main.game_state())["losses"]), 0,
		"前提：真的打了一场 boss")
	assert_eq(int(main.game_state()["current_day"]), day_before,
		"**这条通道全部危险的来源**：boss 是零天数代价的按钮 —— 打完一场，日子一天没走")
	assert_eq(_owned_total(main), before,
		"boss 打完不许掉东西：它零天数代价、不设次数/冷却，挂上掉表就是一台不受天数封顶的印钞机，"
		+ "而战利品这条通道的全部安全性正建立在「产出速率被天数封顶」上")
	var battle := main.current_screen() as SkeletonBattleScreen
	assert_eq(battle.get("_spoils"), [])
	assert_eq((battle.get_node("%ReportDetail") as RichTextLabel).text, "")
	await get_tree().process_frame
	(battle.get("_beat_timer") as Timer).stop()
	battle.call("_apply_beats_up_to", (battle.get("_beats") as Array).size() - 1)
	(battle.get_node("%Report") as Button).pressed.emit()
	assert_true((battle.get_node("%ReportDialog") as Control).visible)
	assert_false((battle.get_node("%ReportDetail") as RichTextLabel).text.contains(
		String(SkeletonBattleLog.UI["spoils_found"]).split("%")[0]))
	main.goto(SkeletonScreen.WORLD)
	assert_true(SkeletonGameState.can_fight_boss(main.game_state()),
		"「可无限重按」这半句也要是实测的：打完一场之后 can_fight_boss 仍为真（不设次数/冷却）")


# ---------- R10-10: real boss win -> Return -> cold menu World reload ----------


func test_beating_the_boss_shows_completion_and_a_cold_world_reload_keeps_it() -> void:
	var a := _boot_legacy_hex_world()
	a._on_world_requested()
	_unlock_build(a, CHARTER_COUNTER_BUILD)
	_press_build_button(a, CHARTER_COUNTER_BUILD)
	_arrange_at_boss_tile(a)
	var expected := String(SkeletonBattleLog.UI["slice_completed"]) % [
		String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[SkeletonGameState.BOSS_ENC])]
	assert_eq(_screen_text(a, "%CompletionLabel"), "",
		"merely standing at the boss tile must not project completion")

	_request_live_hex_boss(a)
	assert_eq(a.current_screen_id(), SkeletonScreen.BATTLE, "the real Challenge action must enter battle")
	assert_eq(SkeletonGameState.times_defeated(a.game_state(), "npc.qinghe.boss_jingang"), 1,
		"the exact report consumed by Main must record the first real boss defeat")
	assert_eq(int(SkeletonGameState.battle_record(a.game_state())["wins"]), 1,
		"the stable counter build must win this authored boss fight")

	# The real nearby boss action returns to its local map. Explicit atlas
	# inspection then shows completion and the separate AP1 history line.
	(a.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(a.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var returned_boss_hash := StateHash.of(a.game_state())
	a._on_world_requested()
	assert_eq(a.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(StateHash.of(a.game_state()), returned_boss_hash)
	assert_eq(_screen_text(a, "%CompletionLabel"), expected,
		"Return must reveal the exact slice completion copy above the fold")
	assert_true(_screen_text(a, "%BossLabel").contains(
		String(SkeletonBattleLog.UI["boss_cleared"]) % [1]),
		"the separate AP1 history line must still report one knockdown")

	var state_keys: Array = a.game_state().keys()
	state_keys.sort()
	var expected_state_keys: Array = Array(SkeletonGameState.STATE_KEYS)
	expected_state_keys.sort()
	assert_eq(state_keys, expected_state_keys,
		"R10-10 is a projection and must not add a GameState key")
	var record_keys: Array = SkeletonGameState.battle_record(a.game_state()).keys()
	record_keys.sort()
	var expected_record_keys: Array = Array(SkeletonGameState.RECORD_KEYS)
	expected_record_keys.sort()
	assert_eq(record_keys, expected_record_keys,
		"R10-10 must not add a record/completion field")
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23,
		"current writer is Save23; Bamboo visits are an explicit additive boundary")
	var envelope: Variant = SaveManager.read_envelope(TEST_SAVE_DIR.path_join("save.json"))
	assert_not_null(envelope, "the committed boss outcome must have a readable save envelope")
	if envelope != null:
		assert_eq(int((envelope as Dictionary).get("save_version", -1)), SaveManager.CURRENT_SAVE_VERSION)
	var committed_hash := StateHash.of(a.game_state())

	remove_child(a)
	a.free()
	var b := _boot()
	assert_eq(b.current_screen_id(), SkeletonScreen.MENU, "cold Main starts at the menu")
	(b.current_screen().get_node("%World") as Button).pressed.emit()
	assert_eq(b.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"cold Menu resume enters the real saved boss-tile map")
	assert_eq(StateHash.of(b.game_state()), committed_hash)
	b._on_world_requested()
	assert_eq(b.current_screen_id(), SkeletonScreen.WORLD, "inspect completion through explicit atlas")
	assert_eq(_screen_text(b, "%CompletionLabel"), expected,
		"_peek_save -> _boss_offer.completed -> _refresh_completion must survive a cold reload")
	assert_eq(SkeletonGameState.times_defeated(b.game_state(), "npc.qinghe.boss_jingang"), 1)
	assert_eq(StateHash.of(b.game_state()), committed_hash,
		"querying and rendering completion after reload must not mutate the saved state")


# ---------- R10-11: completed-save menu and cancel-first new journey ----------


func _complete_real_boss_and_return_to_world(main: SkeletonMain) -> void:
	main._on_world_requested()
	_unlock_build(main, CHARTER_COUNTER_BUILD)
	_press_build_button(main, CHARTER_COUNTER_BUILD)
	_arrange_at_boss_tile(main)
	assert_eq(SkeletonGameState.current_loadout_id(main.game_state()), CHARTER_COUNTER_BUILD)
	assert_eq(SkeletonGameState.player_hp(main.game_state()),
		int(SkeletonGameState.PLAYER_SEED_STATS["hp"]))
	assert_eq(int(main.game_state()["next_seed"]), SkeletonGameState.BASE_SEED)
	_request_live_hex_boss(main)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_gt(SkeletonGameState.times_defeated(main.game_state(), "npc.qinghe.boss_jingang"), 0)
	(main.current_screen().get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var returned_boss_hash := StateHash.of(main.game_state())
	main._on_world_requested()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(StateHash.of(main.game_state()), returned_boss_hash)
	assert_false(_screen_text(main, "%CompletionLabel").is_empty())


func _save_bytes() -> PackedByteArray:
	return _save_bytes_at(TEST_SAVE_DIR)


func _save_bytes_at(dir_path: String) -> PackedByteArray:
	return FileAccess.get_file_as_bytes(ProjectSettings.globalize_path(
		dir_path.path_join("save.json")))


func _completed_dead_end_fixture() -> Dictionary:
	var state := _expected_current_rich_town(SkeletonGameState.new_hex_game(RUN_SEED_A))
	var boss_roster := SkeletonWorldEncounter.enemy_roster(SkeletonGameState.BOSS_ENC)
	assert_eq(Array(boss_roster), ["npc.qinghe.boss_jingang"])
	if boss_roster.size() != 1:
		return state
	state["battles_fought"] = 1
	state["next_seed"] = RUN_SEED_A + 1
	var record: Dictionary = state["record"]
	record["wins"] = 1
	(record["defeated"] as Dictionary)[String(boss_roster[0])] = 1
	for _i in 100:
		((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
		if not SkeletonGameState.can_rally(state):
			return state
		state = SkeletonGameState.rally(state)
	assert_true(false, "completed dead-end fixture must reach the finite rally floor")
	return state


func test_completed_cold_save_can_cancel_new_journey_and_resume_exact_state() -> void:
	var a := _boot_legacy_hex_world()
	_complete_real_boss_and_return_to_world(a)
	var committed := a.game_state().duplicate(true)
	var committed_hash := StateHash.of(committed)
	remove_child(a)
	a.free()

	var b := _boot_with_run_seed(RUN_SEED_B)
	var menu := b.current_screen()
	assert_true((menu.get_node("%FirstStepCompleted") as Label).visible)
	assert_eq((menu.get_node("%World") as Button).text,
		"继续游历")
	var memory_before := StateHash.of(b.game_state())
	var loaded_before := StateHash.of(b._peek_save())
	var bytes_before := _save_bytes()
	(menu.get_node("%NewGame") as Button).pressed.emit()
	(menu.get_node("%CancelNewJourney") as Button).pressed.emit()
	assert_eq(StateHash.of(b.game_state()), memory_before,
		"opening/cancelling confirmation must not adopt or mutate a Main state")
	assert_eq(StateHash.of(b._peek_save()), loaded_before)
	assert_eq(_save_bytes(), bytes_before, "Cancel must leave the primary save byte-identical")

	(b.current_screen().get_node("%World") as Button).pressed.emit()
	assert_eq(b.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq(StateHash.of(b.game_state()), committed_hash)
	assert_eq(b.game_state(), committed)
	b._on_world_requested()
	assert_eq(StateHash.of(b.game_state()), committed_hash)
	assert_false(_screen_text(b, "%CompletionLabel").is_empty())


func test_confirming_new_journey_uses_the_existing_fresh_start_without_carryover() -> void:
	var a := _boot_legacy_hex_world()
	_complete_real_boss_and_return_to_world(a)
	assert_false(SkeletonGameState.battle_record(a.game_state())["defeated"].is_empty())
	assert_gt(int(a.game_state()["battles_fought"]), 0)
	remove_child(a)
	a.free()

	var b := _boot_with_run_seed(RUN_SEED_B)
	(b.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(b.current_screen_id(), SkeletonScreen.MENU,
		"the first press is menu-local and must not start a run")
	(b.current_screen().get_node("%ConfirmNewJourney") as Button).pressed.emit()
	var expected := _expected_current_rich_town(SkeletonGameState.new_hex_game(RUN_SEED_B))
	assert_eq(b.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(b.game_state(), expected,
		"confirmed new journey must reuse the authoritative fresh constructor with zero carryover")
	assert_eq(b._peek_save(), expected)
	assert_false(bool(SkeletonMain._boss_offer(b.game_state()).get("completed", true)))
	assert_eq(SkeletonGameState.battle_record(b.game_state())["defeated"], {})
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
	var state_keys: Array = b.game_state().keys()
	state_keys.sort()
	var expected_keys: Array = Array(SkeletonGameState.STATE_KEYS)
	expected_keys.append(SkeletonGameState.MARTIAL_BUILD_KEY)
	expected_keys.append(SkeletonGameState.COMPANIONS_KEY)
	expected_keys.append(SkeletonGameState.RESIDENT_RESOURCES_KEY)
	expected_keys.sort()
	assert_eq(state_keys, expected_keys)
	for forbidden in ["reward", "meta", "ending", "new_game_plus", "completion"]:
		assert_false(b.game_state().has(forbidden), "R10-11 must not invent persistent carryover key '%s'" % [forbidden])


func test_completed_dead_end_menu_does_not_loop_through_a_false_continue() -> void:
	var dead := _completed_dead_end_fixture()
	assert_true(bool(SkeletonMain._boss_offer(dead).get("completed", false)))
	assert_true(SkeletonMain._journey_dead_end(dead, SkeletonGameState.load_item_defs()))
	assert_true(SaveManager.save(TEST_SAVE_DIR, dead))
	var committed_hash := StateHash.of(dead)
	var b := _boot()
	var menu := b.current_screen()
	assert_true((menu.get_node("%FirstStepDeadEnd") as Label).visible)
	assert_false((menu.get_node("%FirstStepCompleted") as Label).visible,
		"dead-end must take precedence over completion")
	assert_false((menu.get_node("%Continue") as Button).visible,
		"the battle Continue path is not a recovery action")
	assert_true((menu.get_node("%NewGame") as Button).has_focus())
	(menu.get_node("%NewGame") as Button).pressed.emit()
	assert_true((menu.get_node("%CancelNewJourney") as Button).has_focus())
	(menu.get_node("%CancelNewJourney") as Button).pressed.emit()
	assert_eq(StateHash.of(b._peek_save()), committed_hash)
	(b.current_screen().get_node("%World") as Button).pressed.emit()
	assert_eq(b.current_screen_id(), SkeletonScreen.TOWN,
		"a Town save resumes its real local recovery scene even when the journey is terminal")
	assert_eq(StateHash.of(b.game_state()), committed_hash)
	assert_eq(int(b.game_state()["battles_fought"]), 1,
		"viewing a dead-end save must not auto-battle")
	b._on_world_requested()
	assert_eq(b.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(StateHash.of(b.game_state()), committed_hash)
	assert_eq((b.current_screen().get_node("%Back") as Button).tooltip_text,
		String(SkeletonBattleLog.UI["back_dead_end"]))
	assert_false(_screen_text(b, "%CompletionLabel").is_empty(),
		"dead-end precedence changes the CTA, not the stored completion record")


func test_town_location_projection_is_closed_read_only_and_resets_to_exterior() -> void:
	var state := SkeletonGameState.new_hex_game(9090)
	var before := StateHash.of(state)
	var projection := SkeletonMain.town_location_projection(state)
	var keys: Array = projection.keys()
	keys.sort()
	assert_eq(keys, ["floor_id", "floor_name", "site_id", "site_name", "tile_id",
		"tile_name", "transition"])
	assert_eq(String(projection["tile_id"]), QingheTownLayout.TILE_ID)
	assert_eq(String(projection["site_id"]), QingheTownLayout.SITE_STREET)
	assert_eq(String(projection["floor_id"]), QingheTownLayout.FLOOR_EXTERIOR)
	assert_eq(String(projection["transition"]), "none")
	assert_eq(String(projection["tile_name"]),
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_qinghe_name"]))
	assert_eq(StateHash.of(state), before, "presentation projection must not mutate canonical state")
	var away := state.duplicate(true)
	away["player_tile"] = "tile.qinghe.bamboo_road"
	var away_projection := SkeletonMain.town_location_projection(away)
	assert_eq(String(away_projection["tile_id"]), "tile.qinghe.bamboo_road")
	assert_eq(String(away_projection["site_id"]), QingheTownLayout.SITE_STREET)
	assert_eq(String(away_projection["floor_id"]), QingheTownLayout.FLOOR_EXTERIOR)


# ---------- ADR-0015 Following A1 transaction boundary ----------

func _tea_state(day: int = 3) -> Dictionary:
	var state := SkeletonGameState.new_hex_game(4242)
	state["current_day"] = day
	state["commodities"]["grain"] = 2
	state["satiety"] = 70
	return state


func test_a_he_tea_commit_rejects_stale_tampered_and_replayed_plans() -> void:
	var state := _tea_state()
	var plan: Dictionary = SkeletonGameState.plan_a_he_tea(state)
	var stale_state := state.duplicate(true)
	stale_state["current_day"] = 4
	assert_null(SkeletonMain._commit_a_he_tea_plan(stale_state, plan))
	assert_push_error("stale/tampered plan")
	var tampered := plan.duplicate(true)
	(tampered["deltas"] as Array)[0] = WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["commodities", "grain"]),
		"op": "set", "value": 2, "source_system": "skeleton", "reason": "qinghe_a_he_tea",
	})
	assert_null(SkeletonMain._commit_a_he_tea_plan(state, tampered))
	assert_push_error("stale/tampered plan")
	var committed: Dictionary = SkeletonMain._commit_a_he_tea_plan(state, plan)
	assert_not_null(committed)
	assert_eq(committed.keys(), ["state", "plan", "post_state_hash"])
	assert_eq(committed["post_state_hash"], StateHash.of(committed["state"]))
	assert_null(SkeletonMain._commit_a_he_tea_plan(committed["state"], plan))
	assert_push_error("stale/tampered plan")


func test_a_he_tea_saves_candidate_before_promoting_and_preserves_rng() -> void:
	var main := _boot()
	var state := _expected_current_rich_town(_tea_state())
	var rng := RngService.new(4242)
	(rng.stream("world") as RngStream).next_int(1, 9)
	var rng_before := rng.snapshot_cursors()
	state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(rng_before)
	main.set("_state", state)
	main.set("_world_rng", rng)
	main.call("_goto_town")
	main.call("_on_a_he_tea_requested")
	var after := main.game_state()
	assert_eq(after["commodities"]["grain"], 1)
	assert_eq(after["satiety"], 90)
	assert_eq(after["qinghe_town"]["a_he_tea_last_day"], 3)
	assert_eq(rng.snapshot_cursors(), rng_before, "zero-RNG tea must not advance instantiated world RNG")
	assert_eq(after["world_rng_cursors"], SkeletonGameState.encode_rng_cursors(rng_before))
	var cold: Variant = SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(cold, after, "promoted live state must be the exact candidate already persisted")
	assert_true(String(main.current_screen().get("_tea_receipt")).contains("粮食 2→1"))


func test_a_he_tea_save_failure_keeps_live_state_hash_rng_and_receipt_unchanged() -> void:
	var main := _boot()
	var state := _expected_current_rich_town(_tea_state())
	var rng := RngService.new(4242)
	(rng.stream("world") as RngStream).next_int(1, 9)
	var rng_before := rng.snapshot_cursors()
	state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(rng_before)
	main.set("_state", state)
	main.set("_world_rng", rng)
	main.call("_goto_town")
	var hash_before := StateHash.of(state)
	assert_eq(DirAccess.make_dir_recursive_absolute(
		ProjectSettings.globalize_path(TEST_SAVE_DIR)), OK)
	var blocker := TEST_SAVE_DIR.path_join("not_a_directory")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(file)
	file.store_string("block save directory creation")
	file.close()
	main.set_save_dir(blocker)
	main.call("_on_a_he_tea_requested")
	assert_push_error("存档路径已是文件")
	assert_push_error("存盘失败")
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		SkeletonGameState.encode_rng_cursors(rng_before))
	assert_eq(rng.snapshot_cursors(), rng_before)
	assert_eq(String(main.current_screen().get("_tea_receipt")), "")


func test_a_he_tea_replay_and_save_failure_preserve_the_last_committed_receipt() -> void:
	var main := _boot()
	var state := _expected_current_rich_town(_tea_state())
	var rng := RngService.new(4242)
	(rng.stream("world") as RngStream).next_int(1, 9)
	var rng_before := rng.snapshot_cursors()
	state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(rng_before)
	main.set("_state", state)
	main.set("_world_rng", rng)
	main.call("_goto_town")

	# Begin from a real committed transaction so the receipt is neither injected nor
	# presentation-only test data.
	main.call("_on_a_he_tea_requested")
	var committed_receipt := String(main.current_screen().get("_tea_receipt"))
	assert_true(committed_receipt.contains("粮食 2→1"), "前提：已有一张真实落盘的非空收据")

	# Same-day replay is rejected by the canonical planner.  The screen must still get
	# the latest unavailable projection without erasing the last committed receipt.
	main.call("_on_a_he_tea_requested")
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_eq(String(town.get("_tea_receipt")), committed_receipt)
	assert_false(bool((town.get("_context") as Dictionary)["a_he_tea_available"]),
		"same-day replay refreshes truthful unavailability")

	# On the next day tea is available again, but a failed save is not a transaction.
	# Preserve the old receipt while refreshing availability from the unchanged live state.
	var next_day := main.game_state()
	next_day["current_day"] = 4
	main.set("_state", next_day)
	var next_day_hash := StateHash.of(next_day)
	assert_eq(DirAccess.make_dir_recursive_absolute(
		ProjectSettings.globalize_path(TEST_SAVE_DIR)), OK)
	var blocker := TEST_SAVE_DIR.path_join("receipt_failure_not_a_directory")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(file)
	file.store_string("block save directory creation after a committed receipt")
	file.close()
	main.set_save_dir(blocker)
	main.call("_on_a_he_tea_requested")
	assert_push_error("存档路径已是文件")
	assert_push_error("存盘失败")
	town = main.current_screen() as SkeletonQingheTownScreen
	assert_eq(StateHash.of(main.game_state()), next_day_hash)
	assert_eq(rng.snapshot_cursors(), rng_before)
	assert_eq(String(town.get("_tea_receipt")), committed_receipt)
	assert_true(bool((town.get("_context") as Dictionary)["a_he_tea_available"]),
		"save failure refreshes truthful next-day availability from the unpromoted live state")



func _tea_slot_bytes() -> Dictionary:
	var result := {}
	for slot in ["save.json", "save.1.json", "save.2.json", SaveManager.TMP_NAME]:
		var path := TEST_SAVE_DIR.path_join(slot)
		result[slot] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else null
	return result


func _boot_tea_in_town(state: Dictionary) -> SkeletonMain:
	var main := _boot()
	var rng := RngService.new(4242)
	(rng.stream("world") as RngStream).next_int(1, 9)
	state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(rng.snapshot_cursors())
	main.set("_state", state)
	main.set("_world_rng", rng)
	main.call("_goto_town")
	return main


func test_a_he_tea_terminal_rejection_preserves_ui_live_slots_and_rng() -> void:
	var state := _expected_current_rich_town(_tea_state())
	state["satiety"] = 0
	var main := _boot_tea_in_town(state)
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	var before := StateHash.of(state)
	var slots := _tea_slot_bytes()
	var rng := main.get("_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_town_npc(town, "npc.qinghe.a_he")
	assert_null(SkeletonGameState.plan_a_he_tea(state))
	assert_true((town.get("_tea") as Button).disabled)
	main.call("_on_a_he_tea_requested")
	assert_eq(main.current_screen(), town)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_tea_slot_bytes(), slots)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(String(main.get("_a_he_tea_receipt")), "")
	assert_eq(StateHash.of(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations())), before)


func test_a_he_tea_nonterminal_spent_player_remains_eligible() -> void:
	var state := _expected_current_rich_town(_tea_state())
	state["player"]["stats"]["hp"] = 0
	assert_false(SkeletonGameState.is_run_terminal(state))
	assert_not_null(SkeletonGameState.plan_a_he_tea(state))
	var main := _boot_tea_in_town(state)
	main.call("_on_a_he_tea_requested")
	assert_eq(main.game_state()["satiety"], 90)
	assert_eq(main.game_state()["player"]["stats"]["hp"], 0)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), main.game_state())


func test_a_he_tea_non_town_requests_preserve_route_and_all_transaction_state() -> void:
	for tile in [QingheTownLayout.TILE_ID, "tile.qinghe.bamboo_road"]:
		for screen in [SkeletonScreen.MENU, SkeletonScreen.WORLD]:
			var state := _expected_current_rich_town(_tea_state())
			state["player_tile"] = tile
			var main := _boot_tea_in_town(state)
			if screen == SkeletonScreen.WORLD:
				main.call("_goto_world")
			else:
				main.goto(SkeletonScreen.MENU)
			assert_eq(main.current_screen_id(), screen)
			assert_true(SaveManager.save(TEST_SAVE_DIR, state))
			var before := StateHash.of(main.game_state())
			var slots := _tea_slot_bytes()
			var current := main.current_screen()
			var rng := main.get("_world_rng") as RngService
			var cursors := rng.snapshot_cursors()
			main.call("_on_a_he_tea_requested")
			assert_eq(main.current_screen(), current, "rejection must not replace the current route")
			assert_eq(StateHash.of(main.game_state()), before)
			assert_eq(_tea_slot_bytes(), slots)
			assert_eq(rng.snapshot_cursors(), cursors)
			assert_eq(String(main.get("_a_he_tea_receipt")), "")


func test_a_he_tea_json_precision_rejects_before_any_save_write() -> void:
	var state := _expected_current_rich_town(_tea_state())
	state["commodities"]["grain"] = 9007199254740994
	var main := _boot_tea_in_town(state)
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), state, "prestate is exactly cold-readable")
	var before := StateHash.of(state)
	var pending := FileAccess.open(TEST_SAVE_DIR.path_join(SaveManager.TMP_NAME), FileAccess.WRITE)
	assert_not_null(pending)
	pending.store_string("prior interrupted write sentinel")
	pending.close()
	var slots := _tea_slot_bytes()
	var rng := main.get("_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	main.call("_on_a_he_tea_requested")
	assert_push_error("JSON round-trip")
	assert_push_error("存盘失败")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_tea_slot_bytes(), slots, "unrepresentable candidate must not even replace tmp")
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(String(main.get("_a_he_tea_receipt")), "")
	assert_eq(StateHash.of(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations())), before)


func test_a_he_tea_adjacent_exact_json_candidate_cold_loads() -> void:
	var state := _expected_current_rich_town(_tea_state())
	state["commodities"]["grain"] = 9007199254740992
	var main := _boot_tea_in_town(state)
	main.call("_on_a_he_tea_requested")
	assert_eq(main.game_state()["commodities"]["grain"], 9007199254740991)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), main.game_state())


func test_a_he_tea_late_rotation_failure_retains_latest_committed_state() -> void:
	var state := _expected_current_rich_town(_tea_state())
	var main := _boot_tea_in_town(state)
	for _i in 3:
		assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	var slots := _tea_slot_bytes()
	var blocked_slot := ProjectSettings.globalize_path(TEST_SAVE_DIR.path_join("save.1.json"))
	assert_eq(DirAccess.remove_absolute(blocked_slot), OK)
	assert_eq(DirAccess.make_dir_absolute(blocked_slot), OK)
	var before := StateHash.of(state)
	var rng := main.get("_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	main.call("_on_a_he_tea_requested")
	assert_push_error("轮转")
	assert_push_error("存盘失败")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(String(main.get("_a_he_tea_receipt")), "")
	assert_eq(_tea_slot_bytes()["save.json"], slots["save.json"])
	assert_false(FileAccess.file_exists(TEST_SAVE_DIR.path_join("save.2.json")),
		"late failure has consumed the oldest slot: no claim of whole-directory rollback")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), state)
	assert_eq(DirAccess.remove_absolute(blocked_slot), OK)


# ---------- ADR-0015 Following B1 declared Town exit ----------

func test_town_exit_caravan_no_ambush_return_and_cold_reload_preserve_living_state() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	main.game_state()["current_day"] = 3
	main.game_state()["commodities"]["grain"] = 2
	main.game_state()["satiety"] = 80
	main.call("_refresh_town_after_inventory")
	main.call("_on_a_he_tea_requested")
	assert_eq(main.game_state()["qinghe_town"]["a_he_tea_last_day"], 3)
	assert_eq(main.game_state()["commodities"]["grain"], 1)
	# Isolate Town-life persistence through an ordinary paid trip and return.
	# This fixture removes only the arrival danger threshold; it makes no battle/settlement claim.
	main.game_state()["world"]["tiles"][BambooField.TILE_ID]["bandit_activity"] = 0
	var town := main.current_screen() as SkeletonQingheTownScreen
	_walk_town(town, &"ui_left", 1)
	var exit_action := town.get("_site_action") as Button
	assert_true(exit_action.visible and not exit_action.disabled,
		"one real movement step reaches the authored west-gate interaction zone")
	var before_quote_hash := StateHash.of(main.game_state())
	var before_quote_save := _save_bytes()
	watch_signals(town)
	exit_action.pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true((town.get("_detail") as Control).visible)
	assert_true((town.get("_detail_text") as Label).text.contains(
		(town.get("_dialogue") as Label).text), "complete travel consequence quote precedes intent")
	assert_true((town.get("_detail_panel") as Control).get_global_rect().encloses(
		exit_action.get_global_rect()), "the existing explicit confirmation stays visible")
	assert_eq(StateHash.of(main.game_state()), before_quote_hash)
	assert_eq(_save_bytes(), before_quote_save)
	assert_signal_emit_count(town, "town_exit_requested", 0)
	exit_action.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)
	assert_eq(String(main.game_state()["player_tile"]), QingheTownLayout.TILE_ID,
		"midpoint map opens before the canonical move is committed")
	(main.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"the declared Town exit enters the real owned Bamboo field when no ambush is rolled")
	assert_true(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	main.call("_on_encounter_exit_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	_press_neighbor(main, QingheTownLayout.TILE_ID)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN,
		"returning to tile.qinghe.town must restore the handcrafted Town screen")
	assert_eq(String(main.game_state()["player_tile"]), QingheTownLayout.TILE_ID)
	assert_eq(main.game_state()["qinghe_town"]["a_he_tea_last_day"], 3,
		"durable Town state survives the no-ambush departure and return")
	assert_eq(main.game_state()["commodities"]["grain"], 1)
	var committed := main.game_state().duplicate(true)
	remove_child(main)
	main.free()

	var cold := _boot()
	var continue_button := cold.current_screen().get_node("%Continue") as Button
	assert_true(continue_button.visible)
	continue_button.pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(cold.game_state(), committed,
		"cold reload after return must restore the exact committed Town/world state")


func test_town_exit_revalidates_exact_declaration_and_target_without_side_effects() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var before_hash := StateHash.of(main.game_state())
	var save_before := main._peek_save()
	var live := SkeletonMain.town_exit_projection(
		main.game_state(), QingheTownLayout.EXIT_WEST_GATE)
	main.call("_on_town_exit_requested", "forged_gate", "tile.qinghe.bamboo_road",
		String(live["binding"]))
	assert_push_error("exit/target/offer 非法或已过期")
	main.call("_on_town_exit_requested", QingheTownLayout.EXIT_WEST_GATE,
		"tile.qinghe.town", String(live["binding"]))
	assert_push_error("exit/target/offer 非法或已过期")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(main._peek_save(), save_before, "rejected exit intents must not write a save")

	var forged := live.duplicate(true)
	forged["target_name"] = "伪造目的地"
	forged["binding"] = QingheTownLayout.exit_projection_binding(forged)
	main.call("_on_town_exit_requested", QingheTownLayout.EXIT_WEST_GATE,
		"tile.qinghe.bamboo_road", String(forged["binding"]))
	assert_push_error("exit/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), before_hash,
		"a publicly rebound forged display DTO must not pass Main's live authority")
	assert_eq(main._peek_save(), save_before)

	var stale_binding := String(live["binding"])
	main.game_state()[SkeletonGameState.SATIETY_KEY] = 80
	var drift_hash := StateHash.of(main.game_state())
	main.call("_on_town_exit_requested", QingheTownLayout.EXIT_WEST_GATE,
		"tile.qinghe.bamboo_road", stale_binding)
	assert_push_error("exit/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), drift_hash,
		"a stale visible quote must not commit against newer live state")
	assert_eq(main._peek_save(), save_before, "stale quote rejection must not write a save")


func test_caravan_ambush_activity_commits_the_existing_travel_world_deltas() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.call("_goto_journey", "tile.qinghe.bamboo_road", SkeletonScreen.WORLD)
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)
	var journey := main.current_screen() as SkeletonJourneyScreen
	var context := journey.journey_context()
	var activity := context["activity"] as Dictionary
	assert_eq(String(activity["id"]), SkeletonJourneyScreen.AMBUSH_ACTIVITY_ID)
	assert_eq(String(activity["delta_path"]), "player_tile")
	assert_eq(String(activity["delta_value"]), "tile.qinghe.bamboo_road")
	var before_day := int(main.game_state()["current_day"])
	var before_satiety := int(main.game_state()[SkeletonGameState.SATIETY_KEY])

	main.call("_on_caravan_activity_requested", String(activity["id"]),
		"tile.qinghe.bamboo_road", String(context["binding"]))

	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road",
		"activity branch must land through the existing player_tile WorldDelta")
	assert_gt(int(main.game_state()["current_day"]), before_day)
	assert_lt(int(main.game_state()[SkeletonGameState.SATIETY_KEY]), before_satiety)
	assert_true(main.has_save(), "the existing move persistence seam remains authoritative")


func test_caravan_ambush_activity_rejects_forged_and_stale_quotes_without_side_effects() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.call("_goto_journey", "tile.qinghe.bamboo_road", SkeletonScreen.WORLD)
	var journey := main.current_screen() as SkeletonJourneyScreen
	var context := journey.journey_context()
	var activity := context["activity"] as Dictionary
	var before_hash := StateHash.of(main.game_state())
	var before_save := _save_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var before_rng := rng.snapshot_cursors()
	main.call("_on_caravan_activity_requested", "caravan.activity.forged",
		"tile.qinghe.bamboo_road", String(context["binding"]))
	assert_push_error("activity/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(_save_bytes(), before_save)
	assert_eq(rng.snapshot_cursors(), before_rng)

	main.game_state()[SkeletonGameState.SATIETY_KEY] = 90
	var drift_hash := StateHash.of(main.game_state())
	var drift_rng := rng.snapshot_cursors()
	main.call("_on_caravan_activity_requested", String(activity["id"]),
		"tile.qinghe.bamboo_road", String(context["binding"]))
	assert_push_error("activity/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), drift_hash,
		"a stale activity quote cannot commit against newer live state")
	assert_eq(_save_bytes(), before_save, "rejected activity quotes never write a save")
	assert_eq(rng.snapshot_cursors(), drift_rng, "rejected activity quotes never consume RNG")
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)


func test_caravan_reroute_commits_the_alternative_live_travel_offer() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.game_state()["player_tile"] = "tile.qinghe.bamboo_road"
	main.game_state()["world"]["tiles"]["tile.qinghe.abandoned_escort"]["visibility"] = "rough"
	assert_true(bool(main.call("_persist")), "arranged departure state must be durable before rerouting")
	main.call("_goto_journey", "tile.qinghe.abandoned_escort", SkeletonScreen.WORLD)
	var journey := main.current_screen() as SkeletonJourneyScreen
	var context := journey.journey_context()
	var reroute := context["reroute"] as Dictionary
	assert_eq(String(reroute["id"]), SkeletonJourneyScreen.REROUTE_ACTIVITY_ID)
	assert_eq(String(reroute["delta_path"]), "player_tile")
	var alternative_id := String(reroute["delta_value"])
	var before_state := main.game_state().duplicate(true)
	var before_save := _save_bytes()
	var alternative_offer := SkeletonGameState.travel_offer(before_state, alternative_id)
	assert_true(SkeletonGameState.is_valid_travel_offer(alternative_offer,
		String(before_state["player_tile"]), alternative_id))
	assert_true(bool(alternative_offer["allowed"]))
	assert_false(bool(alternative_offer["terminal_on_arrival"]))
	var alternative_quote := alternative_offer["quote"] as Dictionary
	var expected_rng := RngService.new(SkeletonGameState.run_seed(before_state))
	expected_rng.restore_cursors((main.call("_get_world_rng") as RngService).snapshot_cursors())
	var expected_move := SkeletonGameState.move_to(before_state, alternative_id, expected_rng, QingheTownLayout.life_geometry())
	assert_eq(String(expected_move["encounter"]), "", "this safe alternative must not mount combat")
	var expected_state := (expected_move["state"] as Dictionary).duplicate(true)
	expected_state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
		expected_rng.snapshot_cursors())

	main.call("_on_caravan_activity_requested", String(reroute["id"]),
		alternative_id, String(context["binding"]))

	assert_eq(String(main.game_state()["player_tile"]), alternative_id)
	assert_eq(int(main.game_state()["current_day"]), int(before_state["current_day"])
		+ int(alternative_quote["days_elapsed"]))
	assert_eq(int(main.game_state()[SkeletonGameState.SATIETY_KEY]), int(alternative_offer["satiety_after"]))
	assert_eq(int(before_state[SkeletonGameState.SATIETY_KEY])
		- int(main.game_state()[SkeletonGameState.SATIETY_KEY]), int(alternative_offer["satiety_cost"]))
	assert_eq(main.game_state(), expected_state, "reroute commits exactly the public movement candidate")
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), expected_rng.snapshot_cursors())
	assert_eq(main.call("_peek_save"), expected_state, "the paid reroute and RNG cursors are durable together")
	assert_ne(_save_bytes(), before_save, "a successful reroute must write the committed arrival")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN
		if alternative_id == SkeletonGameState.WORLD_START_TILE else SkeletonScreen.ENCOUNTER,
		"a paid safe reroute enters the authored destination's actual local map")
	assert_true(main.has_save())


func test_caravan_reroute_rejects_forged_destination_without_state_save_or_rng_changes() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.game_state()["player_tile"] = "tile.qinghe.bamboo_road"
	main.game_state()["world"]["tiles"]["tile.qinghe.abandoned_escort"]["visibility"] = "rough"
	main.call("_goto_journey", "tile.qinghe.abandoned_escort", SkeletonScreen.WORLD)
	var context := (main.current_screen() as SkeletonJourneyScreen).journey_context()
	var alternative_id := String((context["reroute"] as Dictionary)["delta_value"])
	assert_ne(alternative_id, "tile.qinghe.ruined_temple", "the forged target must differ from the live alternative")
	var before_hash := StateHash.of(main.game_state())
	var before_save := _save_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var before_rng := rng.snapshot_cursors()

	main.call("_on_caravan_activity_requested", SkeletonJourneyScreen.REROUTE_ACTIVITY_ID,
		"tile.qinghe.ruined_temple", String(context["binding"]))

	assert_push_error("activity/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(_save_bytes(), before_save)
	assert_eq(rng.snapshot_cursors(), before_rng)
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)

	main.game_state()["world"]["tiles"][alternative_id]["travel_cost"] = 7
	var drift_hash := StateHash.of(main.game_state())
	var drift_rng := rng.snapshot_cursors()
	main.call("_on_caravan_activity_requested", SkeletonJourneyScreen.REROUTE_ACTIVITY_ID,
		alternative_id, String(context["binding"]))
	assert_push_error("activity/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), drift_hash,
		"a changed alternative offer invalidates the original binding")
	assert_eq(_save_bytes(), before_save)
	assert_eq(rng.snapshot_cursors(), drift_rng)


func test_continue_while_away_enters_actual_field_not_an_invalid_town_projection() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	# This ordinary exploration Continue case has no pending battle. The real RT
	# pending/cold resume is covered by test_bamboo_world_bridge, not an old Back button.
	main.game_state()["world"]["tiles"][BambooField.TILE_ID]["bandit_activity"] = 0
	_walk_town(main.current_screen() as SkeletonQingheTownScreen, &"ui_left", 1)
	var town := main.current_screen() as SkeletonQingheTownScreen
	var exit_action := town.get("_site_action") as Button
	var before_quote_hash := StateHash.of(main.game_state())
	var before_quote_save := _save_bytes()
	watch_signals(town)
	exit_action.pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true((town.get("_detail") as Control).visible)
	assert_true((town.get("_detail_text") as Label).text.contains(
		(town.get("_dialogue") as Label).text))
	assert_true((town.get("_detail_panel") as Control).get_global_rect().encloses(
		exit_action.get_global_rect()))
	assert_eq(StateHash.of(main.game_state()), before_quote_hash)
	assert_eq(_save_bytes(), before_quote_save)
	assert_signal_emit_count(town, "town_exit_requested", 0)
	exit_action.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)
	(main.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_true(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	var committed := main.game_state().duplicate(true)
	var visit := SkeletonGameState.bamboo_field_visit(committed)
	assert_false(visit.is_empty(), "an ordinary Bamboo entry has its saved source Visit")
	remove_child(main)
	main.free()

	var cold := _boot()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_true(cold.current_screen() is SkeletonEncounterTileScreen)
	assert_eq(String(cold.game_state()["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(cold.game_state(), committed, "cold exploration Continue preserves the complete committed source")
	assert_eq(SkeletonGameState.bamboo_field_visit(cold.game_state()), visit)


func test_a171_main_rejects_live_terminal_exit_without_state_rng_or_save_changes() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.game_state()["current_day"] = 3
	main.game_state()["satiety"] = 40
	main.call("_refresh_town_after_inventory")
	var live := SkeletonMain.town_exit_projection(main.game_state(), QingheTownLayout.EXIT_WEST_GATE)
	assert_true(live["offer"]["allowed"])
	assert_true(live["offer"]["terminal_on_arrival"])
	var before_hash := StateHash.of(main.game_state())
	var save_before := main._peek_save()
	var rng_before: Variant = main.get("_world_rng")
	main.call("_on_town_exit_requested", live["exit_id"],live["target_id"],live["binding"])
	assert_push_error("exit/target/offer 非法或已过期")
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(main._peek_save(), save_before)
	assert_same(main.get("_world_rng"), rng_before)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)


func test_a171_exit_intent_from_world_does_not_reroute_or_mutate() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var live := SkeletonMain.town_exit_projection(main.game_state(), QingheTownLayout.EXIT_WEST_GATE)
	main.call("_goto_world")
	var original_screen := main.current_screen()
	var before_hash := StateHash.of(main.game_state())
	var save_before := main._peek_save()
	main.call("_on_town_exit_requested", live["exit_id"], live["target_id"], live["binding"])
	assert_push_error("Town context 不成立")
	assert_same(main.current_screen(), original_screen)
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(main._peek_save(), save_before)

# ---------- ADR-0015 Following A3 bounded 四海客栈 short rest ----------

func _place_main_at_sihai_rest(main: SkeletonMain) -> SkeletonQingheTownScreen:
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
	town.call("_change_floor", QingheTownLayout.FLOOR_2)
	town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
	town.call("_update_actions")
	return town


func test_qinghe_inn_rest_rejects_stale_tampered_extra_missing_and_replayed_plans() -> void:
	var state := SkeletonGameState.new_hex_game(42)
	state["coin"] = 10
	state["player"]["stats"]["hp"] = 40
	var plan: Dictionary = SkeletonGameState.plan_qinghe_inn_rest(state)
	var stale := state.duplicate(true)
	stale["coin"] = 9
	assert_null(SkeletonMain._commit_qinghe_inn_rest_plan(stale, plan))
	assert_push_error("stale/tampered plan")
	var extra := plan.duplicate(true)
	extra["price"] = 5
	assert_null(SkeletonMain._commit_qinghe_inn_rest_plan(state, extra))
	assert_push_error("stale/tampered plan")
	var missing := plan.duplicate(true)
	missing.erase("hp_max")
	assert_null(SkeletonMain._commit_qinghe_inn_rest_plan(state, missing))
	assert_push_error("stale/tampered plan")
	for tamper in ["coin", "hp", "order", "duplicate", "op", "source", "reason"]:
		var forged := plan.duplicate(true)
		var ds: Array = forged["deltas"].duplicate()
		if tamper == "coin": forged["coin_after"] = 6
		elif tamper == "hp": forged["hp_after"] = 99
		elif tamper == "order": ds.reverse()
		elif tamper == "duplicate": ds[1] = ds[0]
		else:
			var raw := (ds[0] as WorldDelta).to_dict()
			if tamper == "op": raw["op"] = "add"
			if tamper == "source": raw["source_system"] = "screen"
			if tamper == "reason": raw["reason"] = "forged"
			ds[0] = WorldDelta.from_dict(raw)
		forged["deltas"] = ds
		assert_null(SkeletonMain._commit_qinghe_inn_rest_plan(state, forged), tamper)
		assert_push_error("stale/tampered plan")
	var committed: Dictionary = SkeletonMain._commit_qinghe_inn_rest_plan(state, plan)
	assert_eq(committed["post_state_hash"], StateHash.of(committed["state"]))
	assert_null(SkeletonMain._commit_qinghe_inn_rest_plan(committed["state"], plan), "replay")
	assert_push_error("stale/tampered plan")


func test_qinghe_inn_rest_saves_before_promote_and_cold_reload_restores_coin_hp() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.game_state()["coin"] = 12
	main.game_state()["player"]["stats"]["hp"] = 43
	var rng := RngService.new(SkeletonGameState.run_seed(main.game_state()))
	(rng.stream("world") as RngStream).next_int(1, 9)
	(rng.stream("loot") as RngStream).next_int(1, 9)
	var rng_before := rng.snapshot_cursors()
	main.set("_world_rng", rng)
	main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] = \
		SkeletonGameState.encode_rng_cursors(rng_before)
	main.call("_refresh_town_after_inventory")
	var town := _place_main_at_sihai_rest(main)
	var day_before := int(main.game_state()["current_day"])
	var before_quote_hash := StateHash.of(main.game_state())
	var before_quote_save := _save_bytes()
	watch_signals(town)
	_dispatch_town_interact(town)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true((town.get("_detail") as Control).visible)
	assert_true((town.get("_detail_text") as Label).text.contains(
		SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]))
	assert_eq(StateHash.of(main.game_state()), before_quote_hash)
	assert_eq(_save_bytes(), before_quote_save)
	assert_eq(rng.snapshot_cursors(), rng_before)
	assert_signal_emit_count(town, "qinghe_inn_rest_requested", 0)
	var confirm := town.get("_housing_rest") as Button
	assert_true((town.get("_detail_panel") as Control).get_global_rect().encloses(confirm.get_global_rect()))
	confirm.pressed.emit()
	assert_eq([main.game_state()["coin"], SkeletonGameState.player_hp(main.game_state())], [7, 73])
	assert_eq(main.game_state()["current_day"], day_before)
	assert_same(main.get("_world_rng"), rng)
	assert_eq(rng.snapshot_cursors(), rng_before, "short rest consumes no live RNG")
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		SkeletonGameState.encode_rng_cursors(rng_before))
	assert_true(String(town.get("_housing_rest_receipt")).contains("钱 12→7"))
	var committed_hash := StateHash.of(main.game_state())
	assert_eq(StateHash.of(main._peek_save()), committed_hash)
	remove_child(main)
	main.free()
	var cold := _boot()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(StateHash.of(cold.game_state()), committed_hash)
	assert_eq([cold.game_state()["coin"], SkeletonGameState.player_hp(cold.game_state())], [7, 73])
	assert_eq(String((cold.current_screen() as SkeletonQingheTownScreen).get("_housing_rest_receipt")), "",
		"receipt is transient")


func test_qinghe_inn_rest_wrong_live_context_and_save_failure_preserve_everything() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.game_state()["coin"] = 20
	main.game_state()["player"]["stats"]["hp"] = 20
	var rng := RngService.new(SkeletonGameState.run_seed(main.game_state()))
	(rng.stream("world") as RngStream).next_int(1, 9)
	var rng_before := rng.snapshot_cursors()
	main.set("_world_rng", rng)
	main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] = \
		SkeletonGameState.encode_rng_cursors(rng_before)
	main.call("_refresh_town_after_inventory")
	var hash_before := StateHash.of(main.game_state())
	var bytes_before := _save_bytes()
	main.call("_on_qinghe_inn_rest_requested")
	assert_eq(StateHash.of(main.game_state()), hash_before, "exterior direct handler fails closed")
	assert_eq(_save_bytes(), bytes_before)

	var town := _place_main_at_sihai_rest(main)
	main.set("_qinghe_inn_rest_receipt", "previous truthful receipt")
	main.call("_refresh_town_after_inn_rest")
	var blocker := TEST_SAVE_DIR.path_join("not_a_directory")
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(TEST_SAVE_DIR))
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	file.store_string("block nested save directory")
	file.close()
	main.set_save_dir(blocker)
	hash_before = StateHash.of(main.game_state())
	var attempted_save_path := blocker.path_join("save.json")
	assert_false(FileAccess.file_exists(ProjectSettings.globalize_path(attempted_save_path)))
	bytes_before = _save_bytes_at(blocker)
	var original_save_bytes := _save_bytes()
	main.call("_on_qinghe_inn_rest_requested")
	assert_push_error("存档路径已是文件")
	assert_push_error("存盘失败")
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_false(FileAccess.file_exists(ProjectSettings.globalize_path(attempted_save_path)),
		"failed transaction must not create its actual target save")
	assert_eq(_save_bytes_at(blocker), bytes_before,
		"actual attempted target bytes stay absent/unchanged")
	assert_eq(_save_bytes(), original_save_bytes, "the prior save remains byte-identical too")
	assert_same(main.get("_world_rng"), rng)
	assert_eq(rng.snapshot_cursors(), rng_before)
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		SkeletonGameState.encode_rng_cursors(rng_before))
	assert_eq(String(town.get("_housing_rest_receipt")), "previous truthful receipt")


func test_rival_inactive_live_screen_rejects_without_state_or_save_changes() -> void:
	for mode in ["hidden", "modal", "detached", "queued"]:
		_wipe_test_saves()
		var main := _boot()
		main.call("_on_new_game_requested")
		var town := _stand_with_town_rival(main)
		var before := StateHash.of(main.game_state())
		var bytes_before := _save_bytes()
		var parent := town.get_parent()
		match mode:
			"hidden": town.hide()
			"modal": (town.get("_journal") as Control).show()
			"detached": parent.remove_child(town)
			"queued": town.queue_free()
		assert_false(town.rival_context_allowed(), mode)
		main.call("_on_rival_requested")
		assert_push_error("live 互动范围")
		assert_same(main.current_screen(), town)
		assert_eq(StateHash.of(main.game_state()), before)
		assert_eq(_save_bytes(), bytes_before)
		if mode == "detached": parent.add_child(town)


func test_rival_failed_save_preserves_live_report_rng_position_and_allows_retry() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var town := _stand_with_town_rival(main)
	var rng := main.call("_get_world_rng") as RngService
	(rng.stream("world") as RngStream).next_int(1, 9)
	main.call("_persist")
	var before := main.game_state().duplicate(true)
	var before_hash := StateHash.of(before)
	var bytes_before := _save_bytes()
	var cursors := rng.snapshot_cursors()
	var position_before: Vector2 = town.get("_player")
	var blocker := TEST_SAVE_DIR.path_join("rival_blocker")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	file.store_string("not a directory")
	file.close()
	main.set_save_dir(blocker)
	_dispatch_town_interact(town)
	assert_push_error("存档路径已是文件")
	assert_push_error("存盘失败")
	assert_same(main.current_screen(), town, "failed candidate must not publish BattleScreen")
	assert_eq(town.get("_player"), position_before)
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(_save_bytes(), bytes_before)
	assert_eq(_save_bytes_at(blocker), PackedByteArray())
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_false((town.get("_rival") as Button).disabled, "failed action rearms without moving the player")
	main.set_save_dir(TEST_SAVE_DIR)
	_dispatch_town_interact(town)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_eq(main.game_state()["battles_fought"], before["battles_fought"] + 1)
	assert_eq(main.game_state()["next_seed"], before["next_seed"] + 1)
	assert_eq(StateHash.of(main._peek_save()), StateHash.of(main.game_state()))
	assert_eq(rng.snapshot_cursors(), cursors)


func test_world_rival_preflight_is_live_read_only_and_keeps_battle_entry_closed() -> void:
	# This is the historical text-panel consumer. The expanded hex atlas hides
	# remote environment controls; that visibility is tested separately.
	var main := _boot_legacy_world()
	var world := main.current_screen()
	var before := StateHash.of(main.game_state())
	var source_before := main.game_state().duplicate(true)
	var bytes_before := _save_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var rng_before := rng.snapshot_cursors()
	var rival := world.get_node("%RivalFight") as Button
	assert_true(rival.visible)
	assert_false(rival.disabled)
	rival.pressed.emit()
	var preflight := main._world_sparring_preflight_view
	assert_not_null(preflight, "live world input opens the integrated B01 preflight overlay")
	if preflight == null:
		return
	watch_signals(preflight)
	var start_button := preflight.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var state_label := preflight.get_node("Center/Panel/Content/StateLabel") as Label
	var notice_label := preflight.get_node("Center/Panel/Content/NoticeLabel") as Label
	var blockers := preflight.get_node(
		"Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var close_button := preflight.get_node("Center/Panel/Content/Actions/CloseButton") as Button
	assert_true(start_button.disabled, "B01 inspection cannot open B02 battle entry")
	assert_true(close_button.has_focus(), "opening the overlay moves keyboard focus into the modal")
	assert_string_contains(state_label.text, "已拒绝")
	assert_string_contains(notice_label.text, "你 8 张/对手 4 张",
		"the live Main route must show both source-matched experiment deck sizes")
	assert_string_contains(notice_label.text, "未纳入正式内容",
		"live preflight must keep experiment decks separate from production content")
	assert_eq(close_button.text, "返回世界地图")
	assert_gt(blockers.get_child_count(), 0, "real source build retains actionable mapping blockers")
	assert_string_contains((blockers.get_child(0) as Label).text, "离线候选映射")
	var inspection: Dictionary = preflight.get("_inspection")
	var geometry: Dictionary = inspection.get("setup_preview", {}).get("geometry_projection", {})
	assert_eq(String(geometry.get("authored_topology_id", "")),
		WorldSparringGeometryProjection.AUTHORED_TOPOLOGY_ID,
		"live preflight now pins the separately authored B01 geometry")
	assert_false(String(geometry.get("authored_arena_hash", "")).is_empty())
	for reason_value: Variant in inspection.get("reasons", []):
		if typeof(reason_value) == TYPE_DICTIONARY:
			assert_ne(String((reason_value as Dictionary).get("code", "")),
				"unmapped_world_topology", "the approved B01 cell map clears this one blocker")
	start_button.pressed.emit()
	assert_signal_emit_count(preflight, "start_requested", 0,
		"disabled Start never emits an intent")
	close_button.pressed.emit()
	await get_tree().process_frame
	assert_same(main.current_screen(), world)
	assert_true(rival.has_focus(), "closing preflight returns focus to its opener")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(main.game_state(), source_before, "opening and closing the overlay preserve canonical state")
	assert_eq(_save_bytes(), bytes_before)
	assert_eq(rng.snapshot_cursors(), rng_before, "inspection does not consume world RNG")
	assert_eq(main._world_sparring_preflight_view, null)


func test_world_rival_preflight_rejects_forged_screen_and_away_state() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var town := main.current_screen()
	main._on_world_rival_preflight_requested()
	assert_push_error("当前不是 live 世界屏")
	assert_same(main.current_screen(), town)
	assert_eq(main._world_sparring_preflight_view, null)

	main.call("_goto_world")
	var state := main.game_state().duplicate(true)
	state["player_tile"] = "tile.qinghe.bamboo_road"
	main._state = state
	main._on_world_rival_preflight_requested()
	assert_push_error("不在清河镇或对手不可用")
	assert_eq(main._world_sparring_preflight_view, null)
	assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.bamboo_road",
		"forged preflight request cannot relocate the canonical player")


func test_world_preflight_overlay_is_dropped_with_its_retired_screen() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.call("_goto_world")
	var old_world := main.current_screen()
	assert_true(RichInventory.is_valid(main.game_state()[SkeletonGameState.INVENTORY_KEY]), "this remains the actual production rich NewGame")
	var before := main.game_state().duplicate(true)
	var before_bytes := _save_bytes()
	var before_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	(old_world.get_node("%RivalFight") as Button).pressed.emit()
	var old_view := main._world_sparring_preflight_view
	assert_not_null(old_view)
	if old_view == null: return
	var inspection: Dictionary = old_view.get("_inspection")
	assert_false(bool(inspection.get("ok", true)))
	assert_eq(inspection.get("source_hash", ""), StateHash.of(before))
	assert_eq(inspection.get("setup_preview", {"unexpected": true}), {}, "unsupported rich B01 inventory cannot fabricate a V1 preview")
	var unsupported := false
	for reason: Dictionary in inspection.get("reasons", []):
		if reason.get("code", "") == "unsupported_world_inventory":
			unsupported = true
	assert_true(unsupported, "the actual rich refusal must carry its structured inventory reason")
	var start_button := old_view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	assert_true(start_button.disabled)
	var starts: Array[bool] = []
	old_view.start_requested.connect(func() -> void: starts.append(true))
	start_button.pressed.emit()
	assert_true(starts.is_empty(), "a held preflight cannot request a battle")
	assert_same(main.current_screen(), old_world)
	assert_eq(main.game_state(), before)
	assert_eq(_save_bytes(), before_bytes)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), before_rng)
	main.call("_goto_town")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main._world_sparring_preflight_view, null,
		"screen replacement clears its parent-owned read-only overlay")
	await get_tree().process_frame
	assert_false(is_instance_valid(old_world))
	assert_false(is_instance_valid(old_view))


# ---------- Qinghe targeted violence: one battle + one witnessed assault ----------

func _qinghe_disturb_fixture() -> Dictionary:
	var state := SkeletonGameState.new_hex_game(SkeletonGameState.BASE_SEED)
	var defs := SkeletonGameState.load_crime_defs()
	var setup := SkeletonMain.qinghe_disturb_battle_setup(
		state, SkeletonGameState.load_item_defs())
	assert_not_null(setup)
	var ctx := SkeletonMain.battle_context(setup, SkeletonGameState.next_seed(state),
		SkeletonMain.BATTLE_ROLE_QINGHE_DISTURB, SkeletonScreen.TOWN)
	var plan: Variant = SkeletonMain._plan_qinghe_disturb(state, ctx, defs)
	assert_true(plan is Dictionary)
	return {"state": state, "defs": defs, "ctx": ctx, "plan": plan}


func test_qinghe_disturb_plan_commits_one_battle_and_one_canonical_assault() -> void:
	var fixture := _qinghe_disturb_fixture()
	var state: Dictionary = fixture["state"]
	var plan: Dictionary = fixture["plan"]
	var defs: Dictionary = fixture["defs"]
	var ctx: Dictionary = fixture["ctx"]
	var before_wanted: Dictionary = state["wanted"]
	var before_tile: Dictionary = ((state["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	var assault := defs[SkeletonMain.QINGHE_DISTURB_CRIME_ID] as ClCrimeDef
	var committed_v: Variant = SkeletonMain._commit_qinghe_disturb_plan(state, plan, defs)
	assert_true(committed_v is Dictionary)
	var committed: Dictionary = committed_v
	var next: Dictionary = committed["state"]
	var wanted: Dictionary = next["wanted"]
	var tile: Dictionary = ((next["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	assert_eq(int(next["battles_fought"]), int(state["battles_fought"]) + 1)
	assert_eq(int(next["next_seed"]), int(state["next_seed"]) + 1)
	assert_eq(wanted["crimes"], ["crime#000001"])
	assert_eq(int(wanted["wanted_points"]), int(before_wanted["wanted_points"]) + assault.wanted_delta)
	assert_eq(int(tile["law_heat"]), int(before_tile["law_heat"]) + assault.law_heat_delta)
	assert_eq(int(wanted["bounty"]), assault.bounty_delta,
		"assault bounty uses the existing wanted-tier formula")
	assert_eq(int((wanted["heat_by_faction"] as Dictionary)[ClCrimeEvent.DEFAULT_VICTIM_FACTION]),
		assault.wanted_delta, "victim_faction=null keeps Six Doors as the existing effective default")
	assert_same(committed["battle_context"], ctx)
	assert_same((committed["battle_context"] as Dictionary)["report"], ctx["report"])
	var receipt: Dictionary = committed["receipt"]
	for key in ["pre_state_hash", "crime_instance_id", "target_id", "intent", "angry",
			"witnessed", "tile_id", "day", "encounter_id", "battle_seed", "report_hash"]:
		assert_true(receipt.has(key), "receipt binds %s" % key)
	assert_eq(receipt["crime_instance_id"], "crime#000001")
	assert_eq(receipt["target_id"], SkeletonMain.QINGHE_DISTURB_TARGET_ID)
	assert_eq(receipt["intent"], SkeletonMain.QINGHE_DISTURB_INTENT)
	assert_eq(receipt["encounter_id"], SkeletonMain.QINGHE_DISTURB_ENCOUNTER,
		"the committed crime receipt binds the exact spatial battle carrier")
	assert_true(receipt["angry"])
	assert_true(receipt["witnessed"])
	assert_eq(receipt["report_hash"], StateHash.of(ctx["report"]))
	assert_eq(receipt["wanted_points_after"], wanted["wanted_points"])
	assert_eq(receipt["law_heat_after"], tile["law_heat"])
	assert_eq(receipt["bounty_after"], wanted["bounty"])


func test_voluntary_qinghe_spar_remains_crime_free() -> void:
	var state := SkeletonGameState.new_hex_game(SkeletonGameState.BASE_SEED)
	var item_defs := SkeletonGameState.load_item_defs()
	var spatial := SkeletonMain.qinghe_disturb_battle_setup(state, item_defs)
	assert_not_null(spatial)
	assert_eq(spatial.id, SkeletonMain.QINGHE_DISTURB_ENCOUNTER)
	assert_eq(spatial.topology_id, SkeletonMain.QINGHE_DISTURB_TOPOLOGY)
	var spatial_report := BattleSim.resolve(spatial, SkeletonGameState.next_seed(state))
	assert_eq(int(spatial_report["schema_version"]), BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	assert_eq(String(spatial_report["encounter_id"]), SkeletonMain.QINGHE_DISTURB_ENCOUNTER)
	assert_eq(String(spatial_report["topology_id"]), SkeletonMain.QINGHE_DISTURB_TOPOLOGY)
	var spatial_arena := BattleAssembler.load_arena(spatial.topology_id)
	assert_not_null(spatial_arena)
	assert_eq(spatial_arena.id, SkeletonMain.QINGHE_DISTURB_TOPOLOGY)
	assert_not_null(SkeletonBattleReplay.project(spatial_report, spatial_arena),
		"the exact production v3 report must project only against its exact arena")

	var setup := SkeletonMain.menu_battle_setup(state, item_defs)
	var ctx := SkeletonMain.battle_context(setup, SkeletonGameState.next_seed(state),
		SkeletonMain.BATTLE_ROLE_RIVAL, SkeletonScreen.TOWN)
	assert_eq(setup.id, SkeletonMain.MENU_ENCOUNTER,
		"voluntary spar remains on the established duel_rival carrier")
	assert_ne(setup.id, SkeletonMain.QINGHE_DISTURB_ENCOUNTER)
	assert_eq(int((ctx["report"] as Dictionary)["schema_version"]), BattleSim.REPORT_SCHEMA_VERSION,
		"voluntary spar remains an ordinary v2 report")
	var next := SkeletonGameState.advance_after_battle(state, ctx["report"]["outcome"])
	assert_eq(next["wanted"], state["wanted"])
	assert_eq(((next["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]["law_heat"],
		((state["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]["law_heat"])
	var ambient := SkeletonMain.world_battle_setup("enc.qinghe.bamboo_ambush", state, item_defs)
	var ambient_report := BattleSim.resolve(ambient, SkeletonGameState.next_seed(state))
	assert_eq(ambient.id, "encounter.qinghe.bamboo_ambush")
	assert_eq(int(ambient_report["schema_version"]), BattleSim.REPORT_SCHEMA_VERSION,
		"an unrelated ordinary world encounter remains v2")


func test_qinghe_disturb_consumer_rejects_stale_forged_and_replayed_plans() -> void:
	var fixture := _qinghe_disturb_fixture()
	var state: Dictionary = fixture["state"]
	var defs: Dictionary = fixture["defs"]
	var plan: Dictionary = fixture["plan"]
	var baseline := StateHash.of(state)
	var fields := {
		"pre_state_hash": "stale", "crime_instance_id": "crime#000999",
		"target_id": "npc.qinghe.a_he", "intent": "spar", "angry": false,
		"witnessed": false, "victim_faction": "faction.black_wind",
		"wanted_delta": int(plan["wanted_delta"]) + 1, "crime_def_hash": "tampered",
		"tile_id": "tile.qinghe.bamboo_road", "day": int(plan["day"]) + 1,
		"encounter_id": "encounter.qinghe.ambush", "battle_seed": int(plan["battle_seed"]) + 1,
		"setup_hash": "tampered", "report_hash": "tampered",
	}
	for field in fields:
		var forged := plan.duplicate(true)
		forged[field] = fields[field]
		assert_null(SkeletonMain._commit_qinghe_disturb_plan(state, forged, defs), String(field))
		assert_push_error("report/context 绑定失配" if field in ["setup_hash", "report_hash"] \
			else "stale/tampered plan")
		assert_eq(StateHash.of(state), baseline)
	var committed: Dictionary = SkeletonMain._commit_qinghe_disturb_plan(state, plan, defs)
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(committed["state"], plan, defs),
		"old plan cannot recommit after Town return or cold reload of the post-state")
	assert_push_error("stale/tampered plan")


func test_qinghe_disturb_rejects_tampered_catalog_report_and_duplicate_crime_identity() -> void:
	var fixture := _qinghe_disturb_fixture()
	var state: Dictionary = fixture["state"]
	var plan: Dictionary = fixture["plan"]
	var defs: Dictionary = fixture["defs"]
	var tampered_defs := defs.duplicate()
	var raw := (defs[SkeletonMain.QINGHE_DISTURB_CRIME_ID] as ClCrimeDef).to_dict()
	raw["law_heat_delta"] = int(raw["law_heat_delta"]) + 1
	tampered_defs[SkeletonMain.QINGHE_DISTURB_CRIME_ID] = ClCrimeDef.from_dict(raw)
	assert_null(SkeletonMain._plan_qinghe_disturb(state, fixture["ctx"], tampered_defs),
		"a same-id altered crime definition cannot author a new transaction")
	assert_push_error("定义缺失或被篡改")
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(state, plan, tampered_defs))
	assert_push_error("state/crime def 非法")

	var bad_report_plan := plan.duplicate(true)
	var bad_ctx: Dictionary = bad_report_plan["battle_context"]
	var bad_report: Dictionary = bad_ctx["report"]
	bad_report["seed"] = int(bad_report["seed"]) + 1
	bad_report_plan["report_hash"] = StateHash.of(bad_report)
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(state, bad_report_plan, defs))
	assert_push_error("report/context 绑定失配")

	var missing_setup_plan := plan.duplicate(true)
	var missing_setup_ctx: Dictionary = missing_setup_plan["battle_context"]
	missing_setup_ctx.erase("setup")
	var before_missing_setup := StateHash.of(state)
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(state, missing_setup_plan, defs),
		"a missing setup key fails closed without an engine error")
	assert_push_error("report/context 绑定失配")
	assert_eq(StateHash.of(state), before_missing_setup)

	var swapped_setup_plan := plan.duplicate(true)
	var swapped_setup_ctx: Dictionary = swapped_setup_plan["battle_context"]
	var swapped_setup: Dictionary = swapped_setup_ctx["setup"]
	swapped_setup["topology_id"] = "topology.arena.standoff"
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(state, swapped_setup_plan, defs),
		"a different valid arena cannot be substituted under the spatial transaction")
	assert_push_error("report/context 绑定失配")

	var same_topology_setup_plan := plan.duplicate(true)
	var same_topology_ctx: Dictionary = same_topology_setup_plan["battle_context"]
	var same_topology_setup: Dictionary = same_topology_ctx["setup"]
	var same_topology_units: Array = same_topology_setup["units"]
	var enemy: Dictionary = same_topology_units[1]
	var enemy_character: Dictionary = enemy["character"]
	var enemy_stats: Dictionary = enemy_character["stats"]
	enemy_stats["attack"] = int(enemy_stats["attack"]) + 1
	assert_not_null(EncounterSetup.from_dict(same_topology_setup),
		"the adversarial setup remains schema-valid and keeps the same ids/topology")
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(
		state, same_topology_setup_plan, defs),
		"a same-id/topology setup snapshot cannot be paired with the original report")
	assert_push_error("report/context 绑定失配")

	var swapped_report_plan := plan.duplicate(true)
	var swapped_report_ctx: Dictionary = swapped_report_plan["battle_context"]
	var swapped_report: Dictionary = swapped_report_ctx["report"]
	swapped_report["topology_id"] = "topology.arena.standoff"
	swapped_report_plan["report_hash"] = StateHash.of(swapped_report)
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(state, swapped_report_plan, defs),
		"a report claiming a different arena is rejected even with a matching forged hash")
	assert_push_error("report/context 绑定失配")

	var duplicate_state := state.duplicate(true)
	(duplicate_state["wanted"] as Dictionary)["crimes"] = [String(plan["crime_instance_id"])]
	var duplicate_plan := plan.duplicate(true)
	duplicate_plan["pre_state_hash"] = StateHash.of(duplicate_state)
	assert_null(SkeletonMain._commit_qinghe_disturb_plan(duplicate_state, duplicate_plan, defs))
	assert_push_error("stale/tampered plan")


func test_qinghe_disturb_live_town_path_is_one_witnessed_assault_and_truthful_replay() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var town := _stand_with_town_rival(main)
	var disturb := town.get("_disturb") as Button
	assert_true(disturb.visible)
	assert_false(disturb.disabled)
	var before := main.game_state().duplicate(true)
	var expected_setup := SkeletonMain.qinghe_disturb_battle_setup(before, main._item_defs)
	var expected_ctx := SkeletonMain.battle_context(expected_setup,
		SkeletonGameState.next_seed(before), SkeletonMain.BATTLE_ROLE_QINGHE_DISTURB,
		SkeletonScreen.TOWN)
	var expected_hash := StateHash.of(expected_ctx["report"])
	var assault := main._crime_defs[SkeletonMain.QINGHE_DISTURB_CRIME_ID] as ClCrimeDef
	disturb.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var battle := main.current_screen() as SkeletonBattleScreen
	assert_eq(StateHash.of(battle._report), expected_hash,
		"the automatic battle replays the deterministic report staged from the pre-state")
	assert_eq(String(battle._presentation_role), SkeletonMain.BATTLE_ROLE_QINGHE_DISTURB)
	assert_string_contains(String((battle.get_node("%EncounterHeader") as Label).text), "对手已被激怒")
	assert_eq(battle._setup.id, SkeletonMain.QINGHE_DISTURB_ENCOUNTER,
		"the player-visible violent signal must not fall back to duel_rival")
	assert_eq(battle._setup.topology_id, SkeletonMain.QINGHE_DISTURB_TOPOLOGY)
	assert_eq(int(battle._report["schema_version"]), BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	assert_eq(String(battle._report["encounter_id"]), SkeletonMain.QINGHE_DISTURB_ENCOUNTER)
	assert_eq(String(battle._report["topology_id"]), SkeletonMain.QINGHE_DISTURB_TOPOLOGY)
	assert_true(bool(battle._spatial_mode), "BattleScreen must select its real v3 playback path")
	assert_not_null(battle._arena)
	assert_eq(battle._arena.id, SkeletonMain.QINGHE_DISTURB_TOPOLOGY,
		"BattleScreen must load the exact arena named by the production report")
	assert_eq(String(battle._projection_error), "")
	var replay_source: Dictionary = battle._replay["source"]
	assert_eq(int(replay_source["report_schema_version"]), BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	assert_eq(String(replay_source["encounter_id"]), SkeletonMain.QINGHE_DISTURB_ENCOUNTER)
	assert_eq(String(replay_source["topology_id"]), SkeletonMain.QINGHE_DISTURB_TOPOLOGY)
	var beat_kinds: Array[String] = []
	for beat_v in battle._replay["beats"]:
		beat_kinds.append(String((beat_v as Dictionary)["kind"]))
	for required_kind in ["deploy", "path", "obstacle_use", "contact", "technique"]:
		assert_true(beat_kinds.has(required_kind),
			"fresh supported Town input must expose the real v3 %s beat" % required_kind)
	var next := main.game_state()
	var wanted: Dictionary = next["wanted"]
	var tile: Dictionary = ((next["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	assert_eq(int(next["battles_fought"]), int(before["battles_fought"]) + 1)
	assert_eq(int(next["next_seed"]), int(before["next_seed"]) + 1)
	assert_eq(wanted["crimes"], ["crime#000001"])
	assert_eq(int(wanted["wanted_points"]), int((before["wanted"] as Dictionary)["wanted_points"]) + assault.wanted_delta)
	var before_tile: Dictionary = ((before["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	assert_eq(int(tile["law_heat"]), int(before_tile["law_heat"]) + assault.law_heat_delta)
	assert_eq(int((wanted["heat_by_faction"] as Dictionary)[ClCrimeEvent.DEFAULT_VICTIM_FACTION]),
		int(((before["wanted"] as Dictionary)["heat_by_faction"] as Dictionary).get(
			ClCrimeEvent.DEFAULT_VICTIM_FACTION, 0)) + assault.wanted_delta)
	assert_eq(main._peek_save(), next, "battle and witnessed assault persist as one promoted candidate")
	var receipt: Dictionary = main.get("_qinghe_disturb_receipt")
	assert_eq(String(receipt["crime_instance_id"]), "crime#000001")
	assert_eq(String(receipt["report_hash"]), expected_hash)
	assert_true(bool(receipt["angry"]))
	assert_true(bool(receipt["witnessed"]))

	var committed_hash := StateHash.of(next)
	var committed_bytes := _save_bytes()
	main._on_qinghe_disturb_requested()
	assert_push_error("当前不是 live 清河镇 Town 屏")
	assert_eq(StateHash.of(main.game_state()), committed_hash, "direct replay cannot duplicate the transaction")
	assert_eq(_save_bytes(), committed_bytes)
	(battle.get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var returned := main.current_screen() as SkeletonQingheTownScreen
	assert_true((main.get("_qinghe_disturb_receipt") as Dictionary).is_empty(),
		"Main transfers its one-shot receipt to the returned Town")
	var town_receipt: Dictionary = returned.get("_disturb_receipt")
	assert_eq(String(town_receipt["crime_instance_id"]), "crime#000001")
	assert_eq(String(town_receipt["report_hash"]), expected_hash)
	var town_notice := String(returned.get("_notice"))
	assert_string_contains(town_notice, "最近落账")
	assert_false(town_notice.contains("crime#000001"),
		"the sparse Town HUD points to Ledger instead of repeating crime detail")
	assert_false(town_notice.contains(expected_hash),
		"the sparse Town HUD points to Ledger instead of repeating the report hash")
	returned.call("_open_journal")
	var journal := returned.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	var ledger_text := String(journal.call("_ledger_text"))
	assert_string_contains(ledger_text, "crime#000001")
	assert_string_contains(ledger_text, expected_hash)
	assert_true((returned.get("_disturb") as Button).disabled,
		"the receipt-bearing Town screen cannot submit the same intent again")

	remove_child(main)
	main.free()
	var cold := _boot()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(cold.game_state()), committed_hash,
		"cold reload preserves HP/battle/seed/crime/wanted/law heat without recommit")
	assert_eq((cold.game_state()["wanted"] as Dictionary)["crimes"], ["crime#000001"])
	assert_true((cold.current_screen() as SkeletonQingheTownScreen).get("_disturb_receipt").is_empty(),
		"a cold load does not fabricate or replay the transient receipt")


func test_qinghe_disturb_save_failure_releases_identical_retry_without_side_effects() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var town := _stand_with_town_rival(main)
	var expected_setup := SkeletonMain.qinghe_disturb_battle_setup(
		main.game_state(), main._item_defs)
	var expected_ctx := SkeletonMain.battle_context(expected_setup,
		SkeletonGameState.next_seed(main.game_state()), SkeletonMain.BATTLE_ROLE_QINGHE_DISTURB,
		SkeletonScreen.TOWN)
	var expected_report_hash := StateHash.of(expected_ctx["report"])
	var state_hash_before := StateHash.of(main.game_state())
	var save_before := _save_bytes()
	var receipt_before := (main.get("_qinghe_disturb_receipt") as Dictionary).duplicate(true)
	var rng := main.call("_get_world_rng") as RngService
	var rng_before := rng.snapshot_cursors()
	var blocker := TEST_SAVE_DIR.path_join("qinghe_disturb_not_a_directory")
	var file := FileAccess.open(ProjectSettings.globalize_path(blocker), FileAccess.WRITE)
	assert_not_null(file)
	file.store_string("block nested save directory")
	file.close()
	main.set_save_dir(blocker)
	var disturb := town.get("_disturb") as Button
	disturb.pressed.emit()
	assert_push_error("存档路径已是文件")
	assert_push_error("存盘失败，整笔交易未提升")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(main.game_state()), state_hash_before)
	assert_eq(_save_bytes(), save_before, "old save bytes stay byte-identical")
	assert_eq(main.get("_qinghe_disturb_receipt"), receipt_before)
	assert_eq(rng.snapshot_cursors(), rng_before)
	assert_eq(int(main.game_state()["battles_fought"]), 0)
	assert_eq(int(main.game_state()["next_seed"]), SkeletonGameState.BASE_SEED)
	assert_true((main.game_state()["wanted"] as Dictionary)["crimes"].is_empty())
	assert_false(disturb.disabled, "failed save releases the exact Town intent for retry")

	main.set_save_dir(TEST_SAVE_DIR)
	disturb.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var report := (main.current_screen() as SkeletonBattleScreen)._report
	assert_eq(StateHash.of(report), expected_report_hash,
		"retry from the unchanged pre-state yields the same staged report")
	assert_eq((main.game_state()["wanted"] as Dictionary)["crimes"], ["crime#000001"])
	assert_eq(int(main.game_state()["battles_fought"]), 1)
	assert_eq(int(main.game_state()["next_seed"]), SkeletonGameState.BASE_SEED + 1)


func test_qinghe_disturb_live_handler_rejects_unknown_defeated_and_nonlocal_targets() -> void:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var town := _stand_with_town_rival(main)
	var baseline := StateHash.of(main.game_state())
	var save_before := _save_bytes()
	town.set("_near_actor_id", "npc.qinghe.unknown")
	main._on_qinghe_disturb_requested()
	assert_push_error("live 互动范围")
	assert_eq(StateHash.of(main.game_state()), baseline)
	assert_eq(_save_bytes(), save_before)

	town.set("_near_actor_id", SkeletonMain.QINGHE_DISTURB_TARGET_ID)
	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]) + Vector2(58.0, 0.0))
	main._on_qinghe_disturb_requested()
	assert_push_error("live 互动范围")
	assert_eq(StateHash.of(main.game_state()), baseline)
	assert_eq(_save_bytes(), save_before)

	var defeated := main.game_state().duplicate(true)
	(defeated["record"] as Dictionary)["defeated"] = {SkeletonMain.QINGHE_DISTURB_TARGET_ID: 1}
	assert_true(SkeletonGameState.is_valid(defeated))
	main.set("_state", defeated)
	town.set_context(main._town_context())
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	town.call("_update_actions")
	assert_true((town.get("_disturb") as Button).disabled)
	var defeated_hash := StateHash.of(defeated)
	main._on_qinghe_disturb_requested()
	assert_push_error("对手已被击败")
	assert_eq(StateHash.of(main.game_state()), defeated_hash)
	assert_eq(_save_bytes(), save_before)
	assert_null(SkeletonMain._plan_qinghe_disturb(defeated,
		SkeletonMain.battle_context(SkeletonMain.qinghe_disturb_battle_setup(
			defeated, main._item_defs),
			SkeletonGameState.next_seed(defeated), SkeletonMain.BATTLE_ROLE_QINGHE_DISTURB,
			SkeletonScreen.TOWN), main._crime_defs))


func _rt_sparring_prepare_detached_world(main: SkeletonMain) -> void:
	# The C01 test ruleset caps Qi at 10. This fixture changes a synthetic world
	# save, not the production B01 world character or geometry gate.
	var state: Dictionary = main.game_state()
	(state["player"]["stats"] as Dictionary)["inner"] = 10
	(state["player"] as Dictionary)[SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 10
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SaveManager.save(TEST_SAVE_DIR, state),
		"the detached world fixture must be committed before planning")


func _rt_sparring_transaction_request(main: SkeletonMain) -> Dictionary:
	var base: Dictionary = main.call("_rt_sparring_transaction_base")
	var content_value: Variant = RtContentLoader.load_directory(RT_SPARRING_TEST_CONTENT_DIR)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return {}
	var content: Dictionary = content_value
	var source: RtScenarioDef = content["scenarios"][RT_SPARRING_TEST_SCENARIO_ID]
	var scenario := source.to_dict()
	var player_unit: Dictionary = {}
	var rival_unit: Dictionary = {}
	for unit: Dictionary in scenario["units"]:
		if String(unit["unit_id"]) == "hero":
			player_unit = unit.duplicate(true)
		elif String(unit["unit_id"]) == "blade":
			rival_unit = unit.duplicate(true)
	assert_false(player_unit.is_empty())
	assert_false(rival_unit.is_empty())
	if player_unit.is_empty() or rival_unit.is_empty():
		return {}
	player_unit["unit_id"] = "world_player"
	rival_unit["unit_id"] = "world_rival"
	var world_player: Dictionary = base["player"]
	var world_stats: Dictionary = world_player["stats"]
	var rt_stats: Dictionary = player_unit["stats"]
	rt_stats["hp"] = int(world_stats["hp"])
	rt_stats["hp_max"] = int(world_player[SkeletonGameState.PLAYER_HP_MAX_KEY])
	rt_stats["qi"] = int(world_player[SkeletonGameState.PLAYER_CURRENT_QI_KEY])
	rt_stats["qi_max"] = int(world_stats["inner"])
	scenario["units"] = [player_unit, rival_unit]
	var ruleset: RtRulesetDef = content["rulesets"][source.ruleset_id]
	return {
		"source_world_hash": StateHash.of(base),
		"encounter_id": SkeletonGameState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player", "world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player",
		"mapping_version": 30,
		"ruleset_id": source.ruleset_id,
		"ruleset_version": ruleset.version,
		"content_hash": content["content_hash"],
		"content_directory": RT_SPARRING_TEST_CONTENT_DIR,
		"scenario_id": source.id,
		"setup_snapshot": {"scenario": scenario,
			"player_loadout_id": String(world_player["loadout_id"]),
			"mapping_version": 30},
		"return_context": {"screen_id": SkeletonScreen.WORLD,
			"tile_id": SkeletonGameState.WORLD_START_TILE},
	}


func _rt_sparring_step_segment(checkpoint: String, commands: Array = []) -> Dictionary:
	var content_value: Variant = RtContentLoader.load_directory(RT_SPARRING_TEST_CONTENT_DIR)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return {}
	var restored: Dictionary = RtSnapshotCodec.decode_checkpoint(checkpoint, content_value)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return {}
	var state: Dictionary = restored["state"]
	var begun: Dictionary = RtSnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	if not bool(begun.get("ok", false)):
		return {}
	var result: Dictionary = RtBattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return {}
	var appended: Dictionary = RtSnapshotCodec.append_step(begun["transcript"], state,
		commands, result)
	assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
	if not bool(appended.get("ok", false)):
		return {}
	var capture: Dictionary = RtSnapshotCodec.capture_checkpoint(result["state"])
	assert_true(bool(capture.get("ok", false)), String(capture.get("diagnostic", "")))
	if not bool(capture.get("ok", false)):
		return {}
	return {"checkpoint": RtSnapshotCodec.encode_checkpoint(capture["checkpoint"]),
		"segment": appended["transcript"], "state": result["state"]}


func _rt_sparring_draft_commands(checkpoint: String,
		prefer_qi_cost: bool = false) -> Array:
	var inspected: Dictionary = RtSnapshotCodec.inspect_checkpoint(checkpoint)
	assert_true(bool(inspected.get("ok", false)))
	if not bool(inspected.get("ok", false)):
		return []
	var state: Dictionary = inspected["state"]
	var commands: Array = []
	for actor_id_value in state["draft_pending_actors"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var selected: Array = candidates.slice(0, mini(3, candidates.size()))
		if prefer_qi_cost and String(actor["side"]) == "player":
			var paid_card := ""
			for candidate_value in candidates:
				var candidate_id := String(candidate_value)
				var skill_id := String(actor["deck_state"]["skill_by_instance"].get(
					candidate_id, ""))
				var skill: Dictionary = state["skills"].get(skill_id, {})
				if int(skill.get("qi_cost", 0)) > 0:
					paid_card = candidate_id
					break
			assert_false(paid_card.is_empty(),
				"C01 offer must include a paid card for resource settlement evidence")
			if not paid_card.is_empty():
				selected.erase(paid_card)
				selected.push_front(paid_card)
				while selected.size() > 3:
					selected.pop_back()
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "main_lineage_draft_%s" % actor_id,
			"actor_id": actor_id,
			"source": "npc" if String(actor["side"]) == "enemy" else (
				"auto" if String(actor["control_mode"]) == "auto" else "manual"),
			"kind": "draft_commit",
			"payload": {"card_instance_ids": selected}})
	return commands


func _rt_sparring_factory_opening(main: SkeletonMain, plan: Dictionary,
		request: Dictionary) -> String:
	var built: Dictionary = WorldSparringPendingBridge.build_opening_checkpoint(
		plan, request, main.game_state())
	assert_true(bool(built.get("ok", false)), String(built.get("diagnostic", "")))
	return String(built.get("checkpoint_payload", ""))


func _rt_sparring_fast_terminal_request(main: SkeletonMain) -> Dictionary:
	var request := _rt_sparring_transaction_request(main)
	if request.is_empty():
		return {}
	# This remains a detached C01 two-actor scenario. A nearby rival survives
	# the first free strike, requiring a real exchange before settlement.
	var scenario: Dictionary = request["setup_snapshot"]["scenario"]
	var units: Array = scenario["units"]
	var hero: Dictionary = units[0]
	var rival: Dictionary = units[1]
	hero["control_mode"] = "auto"
	rival["cell"] = [2, 3]
	var rival_stats: Dictionary = rival["stats"]
	rival_stats["hp"] = 12
	rival_stats["hp_max"] = 12
	return request


func _rt_sparring_committed_terminal_fixture(main: SkeletonMain) -> Dictionary:
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var before := main.game_state().duplicate(true)
	var request := _rt_sparring_fast_terminal_request(main)
	if request.is_empty():
		return {}
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)):
		return {}
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(started.get("ok", false)), String(started.get("diagnostic", "")))
	if not bool(started.get("ok", false)):
		return {}
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var content_value: Variant = RtContentLoader.load_directory(RT_SPARRING_TEST_CONTENT_DIR)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return {}
	var restored: Dictionary = RtSnapshotCodec.decode_checkpoint(opening, content_value)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return {}
	var state: Dictionary = restored["state"]
	var begun: Dictionary = RtSnapshotCodec.begin(state)
	assert_true(bool(begun.get("ok", false)))
	if not bool(begun.get("ok", false)):
		return {}
	var transcript: Dictionary = begun["transcript"]
	var step_count := 0
	while (String(state.get("terminal_result", "")).is_empty() \
			or not (state.get("projectiles", []) as Array).is_empty()) and step_count < 1200:
		var commands: Array = []
		if String(state.get("phase", "")) == "draft":
			var interim_capture: Dictionary = RtSnapshotCodec.capture_checkpoint(state)
			assert_true(bool(interim_capture.get("ok", false)))
			if not bool(interim_capture.get("ok", false)):
				return {}
			commands = _rt_sparring_draft_commands(RtSnapshotCodec.encode_checkpoint(
				interim_capture["checkpoint"]), true)
		var result: Dictionary = RtBattleStep.step(state, commands)
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return {}
		var appended: Dictionary = RtSnapshotCodec.append_step(transcript, state,
			commands, result)
		assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
		if not bool(appended.get("ok", false)):
			return {}
		transcript = appended["transcript"]
		state = result["state"]
		step_count += 1
	assert_false(String(state.get("terminal_result", "")).is_empty(),
		"the detached C01 duel must reach a reducer-owned terminal within 1200 steps")
	assert_true((state.get("projectiles", []) as Array).is_empty(),
		"released projectiles must drain before Main settlement")
	if String(state.get("terminal_result", "")).is_empty() \
			or not (state.get("projectiles", []) as Array).is_empty():
		return {}
	var capture: Dictionary = RtSnapshotCodec.capture_checkpoint(state)
	assert_true(bool(capture.get("ok", false)), String(capture.get("diagnostic", "")))
	if not bool(capture.get("ok", false)):
		return {}
	var terminal_payload := RtSnapshotCodec.encode_checkpoint(capture["checkpoint"])
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", String(plan["battle_id"]))
	assert_true(bool(sink.call(terminal_payload, transcript)),
		"Main accepts the terminal only after replaying every reducer step")
	if String(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"]) \
			!= terminal_payload:
		return {}
	var settlement_plan := WorldSparringSettlementCandidate.plan(main.game_state())
	assert_true(bool(settlement_plan.get("ok", false)),
		String(settlement_plan.get("diagnostic", "")))
	if not bool(settlement_plan.get("ok", false)):
		return {}
	return {"before": before, "plan": plan, "terminal_state": state,
		"terminal_checkpoint": terminal_payload, "steps": step_count,
		"outcome_hash": String(settlement_plan["outcome_hash"])}


func _different_valid_outcome_hash(outcome_hash: String) -> String:
	assert_eq(outcome_hash.length(), 64)
	return ("0" if outcome_hash.substr(0, 1) != "0" else "1") \
		+ outcome_hash.substr(1)


func _rt_sparring_pending_gate_fixture(main: SkeletonMain) -> Dictionary:
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	if request.is_empty():
		return {}
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)):
		return {}
	var committed: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(committed.get("ok", false)), String(committed.get("diagnostic", "")))
	return {"plan": plan, "active_battle": committed.get("active_battle", {})} \
		if bool(committed.get("ok", false)) else {}


func test_rt_recovery_approval_requires_exact_code_owned_source_descriptor() -> void:
	var main := _boot()
	if _rt_sparring_pending_gate_fixture(main).is_empty():
		return
	var pending := main.game_state().duplicate(true)
	var active: Dictionary = pending[SkeletonGameState.ACTIVE_BATTLE_KEY]
	assert_false(RtRecoveryEligibility.can_offer_resume(pending),
		"synthetic C01 schema-3 lineage has no production source approval")
	var descriptor := {"approval_id": RtRecoveryEligibility.APPROVAL_ID}
	for key: String in RtRecoveryEligibility.DESCRIPTOR_PINS:
		descriptor[key] = active[key].duplicate(true) if active[key] is Dictionary \
			else active[key]
	assert_true(RtRecoveryEligibility.matches_approved_descriptor(pending, descriptor),
		"the pure classifier accepts only an explicitly pinned exact descriptor")
	for key in ["content_hash", "content_directory", "scenario_id", "setup_hash",
			"world_revision_hash", "mapping_version", "participant_map", "return_context"]:
		var mismatched: Dictionary = descriptor.duplicate(true)
		mismatched[key] = "changed"
		assert_false(RtRecoveryEligibility.matches_approved_descriptor(pending, mismatched),
			"a changed %s pin cannot authorize recovery" % key)
	var incomplete: Dictionary = descriptor.duplicate(true)
	incomplete.erase("setup_hash")
	assert_false(RtRecoveryEligibility.matches_approved_descriptor(pending, incomplete))
	var historical := pending.duplicate(true)
	(historical[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["schema_version"] = 2
	assert_true(SkeletonGameState.is_valid(historical))
	assert_false(RtRecoveryEligibility.matches_approved_descriptor(historical, descriptor),
		"historical schema-2 lineage cannot resume even with matching pins")


func test_rt_sparring_rejects_unmountable_content_paths_before_any_save() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var valid_plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(valid_plan.get("ok", false)))
	if not bool(valid_plan.get("ok", false)):
		return
	var checkpoint := _rt_sparring_factory_opening(main, valid_plan, request)
	var initial_state_hash := StateHash.of(main.game_state())
	var initial_save_bytes := _save_bytes()
	var world_rng := main.call("_get_world_rng") as RngService
	var initial_rng_cursors := world_rng.snapshot_cursors()
	var blocked_paths: Array[String] = [
		"res://labs/combat_rt_lab/data/ExPeRiMeNtS/b01",
		"res://labs/combat_rt_lab/data/FiXtUrEs/contract_smoke",
		"res://labs/combat_rt_lab/data/production/../world_sparring_v1",
	]
	for blocked_path: String in blocked_paths:
		var pending_context := {
			"schema_version": 1,
			"content_directory": blocked_path,
			"content_hash": request["content_hash"],
			"scenario_id": request["scenario_id"],
			"battle_id": valid_plan["battle_id"],
			"seed": valid_plan["seed"],
			"checkpoint": checkpoint,
			"player_actor_id": request["player_actor_id"],
		}
		assert_false(bool(RtBattleSession.validate_pending_entry_context(
			pending_context).get("ok", true)),
			"the RT session refuses this path: %s" % blocked_path)
		var invalid_request := request.duplicate(true)
		invalid_request["content_directory"] = blocked_path
		var rejected_plan: Dictionary = main.call("_plan_rt_sparring_attempt", invalid_request)
		assert_false(bool(rejected_plan.get("ok", true)),
			"planning rejects an RT session-unmountable path: %s" % blocked_path)
		var invalid_plan := valid_plan.duplicate(true)
		(invalid_plan["intent"] as Dictionary)["content_directory"] = blocked_path
		var rejected_commit: Dictionary = main.call("_commit_rt_sparring_pending",
			invalid_plan)
		assert_false(bool(rejected_commit.get("ok", true)),
			"pending commit rejects an RT session-unmountable path: %s" % blocked_path)
		assert_eq(StateHash.of(main.game_state()), initial_state_hash,
			"refused path leaves canonical world unchanged")
		assert_eq(_save_bytes(), initial_save_bytes,
			"refused path never writes or rewrites the save")
		assert_eq(world_rng.snapshot_cursors(), initial_rng_cursors,
			"refused path never consumes Main's live RNG")


func test_rt_sparring_start_planning_is_deterministic_and_consumes_no_live_rng() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var rng := RngService.new(SkeletonGameState.run_seed(main.game_state()))
	(rng.stream("world") as RngStream).next_int(1, 99)
	(rng.stream("loot") as RngStream).next_int(1, 99)
	main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] = \
		SkeletonGameState.encode_rng_cursors(rng.snapshot_cursors())
	assert_true(SaveManager.save(TEST_SAVE_DIR, main.game_state()), "fixture cursor state is committed")
	main.set("_world_rng", rng)
	var before_state_hash := StateHash.of(main.game_state())
	var before_cursors := rng.snapshot_cursors()
	var request := _rt_sparring_transaction_request(main)
	var first: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	var repeated: Dictionary = main.call("_plan_rt_sparring_attempt", request)

	assert_true(first.get("ok", false), "valid detached candidate must plan")
	assert_eq(repeated, first, "repeated confirmation must reuse the identical attempt identity and seed")
	assert_eq(StateHash.of(main.game_state()), before_state_hash, "planning must not mutate canonical world state")
	assert_eq(rng.snapshot_cursors(), before_cursors, "planning must not consume Main's live named streams")
	assert_eq(main._peek_save(), main.game_state(), "planning must not write the save")
	assert_eq(first.get("attempt_seq", -1), 1)
	assert_eq(first.get("battle_id", ""), "rt.battle.qinghe_sparring_000001")
	# The existing public factory must accept Main's allocated identity. This
	# validated lab bundle checks ID grammar only; it is not a world setup.
	var lab_content: Variant = RtContentLoader.load_directory(
		"res://labs/combat_rt_lab/data/rt_c01_group_decisions")
	assert_typeof(lab_content, TYPE_DICTIONARY)
	if typeof(lab_content) == TYPE_DICTIONARY:
		var lab_battle: Variant = RtBattleFactory.begin(lab_content,
			"rt.scenario.rt10_2v3", String(first["battle_id"]), int(first["seed"]))
		assert_typeof(lab_battle, TYPE_DICTIONARY,
			"Main's new battle ID must pass the public RT factory validation")
		if typeof(lab_battle) == TYPE_DICTIONARY:
			assert_eq(String(lab_battle["battle_id"]), String(first["battle_id"]))


func test_rt_sparring_pending_commit_saves_before_promotion_and_is_idempotent() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var before: Dictionary = main.game_state().duplicate(true)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(plan.get("ok", false), "valid detached candidate must plan")
	var result: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(result.get("ok", false), "pending candidate must publish")
	if not result.get("ok", false):
		return
	assert_false(result.get("already_pending", true), "first publication installs one attempt")
	var active: Dictionary = main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]
	assert_eq(active["battle_id"], plan["battle_id"])
	assert_eq(active["seed"], plan["seed"])
	assert_eq(active["schema_version"], SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION)
	assert_eq(active["checkpoint_seq"], 0, "attempt begins at the factory opening checkpoint")
	var inspected: Dictionary = RtSnapshotCodec.inspect_checkpoint(String(active["checkpoint_payload"]))
	assert_true(bool(inspected.get("ok", false)))
	if not bool(inspected.get("ok", false)):
		return
	assert_eq(inspected["state"]["actors"].keys().size(), 2)
	assert_eq(int(inspected["state"]["actors"]["world_player"]["stats"]["hp"]),
		int(before["player"]["stats"]["hp"]))
	assert_eq(int(inspected["state"]["actors"]["world_player"]["stats"]["qi"]),
		int(before["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY]))
	assert_eq(main.game_state()[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY], 2)
	assert_eq(active["world_revision_hash"],
		SkeletonGameState.rt_battle_world_revision_hash(main.game_state()))
	assert_eq(main._peek_save(), main.game_state(), "pending state and world share one committed save")
	assert_eq(main.game_state()["player"]["stats"], before["player"]["stats"],
		"start does not apply future combat damage or death")
	assert_eq(main.game_state()["record"], before["record"], "start does not publish a future battle result")
	assert_eq(main.game_state()["battles_fought"], before["battles_fought"])
	assert_eq(main.game_state()["next_seed"], before["next_seed"], "RT seed allocation is separate from legacy battle counters")
	assert_eq(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], {}, "start creates no settlement receipt")

	var save_bytes := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))
	var duplicate_plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(duplicate_plan.get("already_pending", false), "duplicate confirmation sees the durable attempt")
	var duplicate_commit: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(duplicate_commit.get("already_pending", false), "duplicate commit returns the existing pending attempt")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), save_bytes,
		"idempotent retry must not rotate or rewrite the save")
	assert_eq(main.game_state()[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY], 2)

	var cold := _boot()
	cold.call("_on_world_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], active,
		"cold host load retains the recoverable pending record")


func test_rt_sparring_cold_pending_entry_context_uses_only_committed_pins() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	assert_false(bool(main.call("_rt_sparring_pending_entry_context").get("ok", true)),
		"a world without an active attempt has no pending session entry")
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(plan.get("ok", false))
	if not plan.get("ok", false):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(started.get("ok", false))
	if not started.get("ok", false):
		return
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var draft: Dictionary = _rt_sparring_step_segment(opening,
		_rt_sparring_draft_commands(opening))
	if draft.is_empty():
		return
	var latest := String(draft["checkpoint"])
	assert_eq(int(draft["state"]["combat_tick"]), 0,
		"the opening draft has a real state transition without a tick increase")
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", String(plan["battle_id"]))
	assert_true(bool(sink.call(latest, draft["segment"])),
		"the same-tick draft checkpoint is committed before the cold load")
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	var before_hash := StateHash.of(cold.game_state())
	var before_rng := (cold.call("_get_world_rng") as RngService).snapshot_cursors()
	var before_save := _save_bytes()
	var entry: Dictionary = cold.call("_rt_sparring_pending_entry_context")
	assert_true(entry.get("ok", false), "cold Main reconstructs a pending RT entry")
	if not entry.get("ok", false):
		return
	var context: Dictionary = entry["context"]
	var context_keys: Array = context.keys()
	context_keys.sort()
	var session_keys: Array = RtBattleSession.PENDING_ENTRY_REQUIRED_FIELDS.duplicate()
	session_keys.sort()
	assert_eq(context_keys, session_keys, "entry carries precisely the public session pins")
	assert_true(bool(RtBattleSession.validate_pending_entry_context(context).get("ok", false)),
		"the public session accepts the reconstructed entry shape")
	assert_eq(context["battle_id"], plan["battle_id"])
	assert_eq(context["seed"], plan["seed"])
	assert_eq(context["content_hash"], request["content_hash"])
	assert_eq(context["checkpoint"], latest, "resume uses the latest durable checkpoint")
	assert_eq(StateHash.of(cold.game_state()), before_hash, "entry inspection does not mutate the world")
	assert_eq((cold.get("_world_rng") as RngService).snapshot_cursors(), before_rng,
		"entry inspection does not consume a named world RNG stream")
	assert_eq(_save_bytes(), before_save, "entry inspection does not rewrite the save")
	context["checkpoint"] = "changed local copy"
	assert_eq(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"],
		latest, "session-facing context is detached from the durable attempt")


func test_rt_sparring_pending_entry_context_refuses_unmountable_loaded_records() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(plan.get("ok", false))
	if not plan.get("ok", false):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(started.get("ok", false))
	if not started.get("ok", false):
		return
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var committed := main.game_state().duplicate(true)
	var before_save := _save_bytes()
	var before_rng := (main.get("_world_rng") as RngService).snapshot_cursors()
	var old_id := committed.duplicate(true)
	(old_id[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["battle_id"] = "qinghe-sparring-000001"
	assert_true(SkeletonGameState.is_valid(old_id), "older ID format stays save-load compatible")
	main.set("_state", old_id)
	var old_entry: Dictionary = main.call("_rt_sparring_pending_entry_context")
	assert_false(old_entry.get("ok", true), "the old factory-invalid ID cannot mount")
	assert_true(String(old_entry.get("diagnostic", "")).contains("battle ID"))
	var blocked_path := committed.duplicate(true)
	(blocked_path[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["content_directory"] = \
		"res://labs/combat_rt_lab/data/FiXtUrEs/contract_smoke"
	assert_true(SkeletonGameState.is_valid(blocked_path),
		"save compatibility leaves old path validation unchanged")
	main.set("_state", blocked_path)
	var path_entry: Dictionary = main.call("_rt_sparring_pending_entry_context")
	assert_false(path_entry.get("ok", true), "session-unmountable content path cannot resume")
	assert_true(String(path_entry.get("diagnostic", "")).contains("content directory"))
	var wrong_pin := committed.duplicate(true)
	var inspected: Dictionary = RtSnapshotCodec.inspect_checkpoint(opening)
	assert_true(inspected.get("ok", false))
	if not inspected.get("ok", false):
		return
	var checkpoint_state: Dictionary = inspected["state"].duplicate(true)
	checkpoint_state["world_seed"] = int(checkpoint_state["world_seed"]) + 1
	var wrong_capture: Dictionary = RtSnapshotCodec.capture_checkpoint(checkpoint_state)
	assert_true(wrong_capture.get("ok", false))
	if not wrong_capture.get("ok", false):
		return
	(wrong_pin[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["checkpoint_payload"] = \
		RtSnapshotCodec.encode_checkpoint(wrong_capture["checkpoint"])
	assert_true(SkeletonGameState.is_valid(wrong_pin),
		"the save schema alone does not validate RT checkpoint identity")
	main.set("_state", wrong_pin)
	var pin_entry: Dictionary = main.call("_rt_sparring_pending_entry_context")
	assert_false(pin_entry.get("ok", true), "a checkpoint with a different seed cannot resume")
	assert_true(String(pin_entry.get("diagnostic", "")).contains("checkpoint identity"))
	var bad_encoding := committed.duplicate(true)
	(bad_encoding[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["checkpoint_payload"] = \
		"rtcp1:AA=="
	assert_true(SkeletonGameState.is_valid(bad_encoding),
		"an older save can contain a structurally present but undecodable checkpoint")
	main.set("_state", bad_encoding)
	var encoding_entry: Dictionary = main.call("_rt_sparring_pending_entry_context")
	assert_false(encoding_entry.get("ok", true), "undecodable pending bytes cannot resume")
	assert_true(String(encoding_entry.get("diagnostic", "")).contains("checkpoint is invalid"))
	var changed_world := committed.duplicate(true)
	changed_world["coin"] = int(changed_world["coin"]) + 1
	main.set("_state", changed_world)
	var world_entry: Dictionary = main.call("_rt_sparring_pending_entry_context")
	assert_false(world_entry.get("ok", true), "a changed frozen world cannot resume")
	assert_true(String(world_entry.get("diagnostic", "")).contains("world revision"))
	assert_eq(_save_bytes(), before_save, "failed recovery inspections do not write a save")
	assert_eq((main.get("_world_rng") as RngService).snapshot_cursors(), before_rng,
		"failed recovery inspections do not consume world RNG")
	main.set("_state", committed)
	assert_true(main.call("_rt_sparring_pending_entry_context").get("ok", false),
		"the valid committed attempt remains available after refused probes")


func test_rt_sparring_legacy_pending_id_loads_without_reallocating_attempt() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(plan.get("ok", false))
	if not plan.get("ok", false):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(started.get("ok", false))
	if not started.get("ok", false):
		return
	var checkpoint := String(started["active_battle"]["checkpoint_payload"])

	# Model a save published by the earlier Main allocator, including its
	# matching checkpoint identity. Existing pending records must not be renamed.
	var legacy_id := "qinghe-sparring-000001"
	var old_state := main.game_state().duplicate(true)
	var old_active: Dictionary = old_state[SkeletonGameState.ACTIVE_BATTLE_KEY]
	var inspected: Dictionary = RtSnapshotCodec.inspect_checkpoint(checkpoint)
	assert_true(inspected.get("ok", false))
	if not inspected.get("ok", false):
		return
	var old_checkpoint_state: Dictionary = inspected["state"]
	old_checkpoint_state["battle_id"] = legacy_id
	var old_capture: Dictionary = RtSnapshotCodec.capture_checkpoint(old_checkpoint_state)
	assert_true(old_capture.get("ok", false))
	if not old_capture.get("ok", false):
		return
	var old_payload := RtSnapshotCodec.encode_checkpoint(old_capture["checkpoint"])
	old_active["schema_version"] = 2
	old_active["battle_id"] = legacy_id
	old_active["checkpoint_payload"] = old_payload
	assert_true(SkeletonGameState.is_valid(old_state), "the old pending identity remains save-valid")
	assert_true(SaveManager.save(TEST_SAVE_DIR, old_state), "the old-format pending save is durable")
	var saved_bytes := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))

	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], old_active,
		"cold load retains the original pending identity and checkpoint")
	assert_false(cold.call("_rt_sparring_pending_entry_context").get("ok", true),
		"older factory-invalid pending IDs remain loadable but cannot mount")
	var repeated_request := _rt_sparring_transaction_request(cold)
	var repeated: Dictionary = cold.call("_plan_rt_sparring_attempt", repeated_request)
	assert_true(repeated.get("already_pending", false), "old pending save remains idempotent")
	var repeated_active: Dictionary = repeated.get("active_battle", {})
	assert_eq(repeated_active.get("battle_id", ""), legacy_id)
	var old_plan := plan.duplicate(true)
	old_plan["battle_id"] = legacy_id
	var repeated_commit: Dictionary = cold.call("_commit_rt_sparring_pending", old_plan)
	assert_true(repeated_commit.get("already_pending", false),
		"replayed old-format confirmation does not allocate a new RT attempt")
	var old_sink: Callable = cold.call("_rt_sparring_checkpoint_sink", legacy_id)
	assert_false(bool(old_sink.call(old_payload, {})),
		"schema-2 pending data remains readable but has no verified lineage for checkpoint writes")
	assert_push_error("legacy pending battle has no verified lineage")
	assert_eq(cold.game_state()[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY], 2)
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), saved_bytes,
		"old pending replay must not rewrite or rotate the committed save")


func test_rt_sparring_failed_pending_save_keeps_world_and_old_save_for_identical_retry() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	var state_hash_before := StateHash.of(main.game_state())
	var save_before := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))
	var blocker := TEST_SAVE_DIR.path_join("not_a_directory")
	var blocker_file := FileAccess.open(blocker, FileAccess.WRITE)
	blocker_file.store_string("slot path blocker")
	blocker_file.close()
	main.set_save_dir(blocker)

	var failed: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_false(failed.get("ok", true), "a slot path failure must refuse pending publication")
	assert_push_error("存档路径已是文件")
	assert_eq(StateHash.of(main.game_state()), state_hash_before, "failed write leaves live world unchanged")
	assert_eq(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], {}, "failed write creates no active attempt")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), save_before,
		"failed write leaves the previous save byte-identical")

	main.set_save_dir(TEST_SAVE_DIR)
	var retried: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(retried.get("ok", false), "same deterministic plan can be retried after storage recovers")
	assert_eq(retried["active_battle"]["battle_id"], plan["battle_id"])
	assert_eq(retried["active_battle"]["seed"], plan["seed"])


func test_rt_sparring_pending_commit_rejects_stale_disk_candidate_and_retries_after_reload() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var rng := RngService.new(SkeletonGameState.run_seed(main.game_state()))
	(rng.stream("world") as RngStream).next_int(1, 9)
	(rng.stream("loot") as RngStream).next_int(1, 9)
	main.game_state()[SkeletonGameState.RNG_CURSORS_KEY] = \
		SkeletonGameState.encode_rng_cursors(rng.snapshot_cursors())
	assert_true(SaveManager.save(TEST_SAVE_DIR, main.game_state()),
		"fixture world and named RNG cursors are committed before planning")
	main.set("_world_rng", rng)

	var plan_rng_before := rng.snapshot_cursors()
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(plan.get("ok", false), "valid detached candidate must plan")
	var live_hash_before := StateHash.of(main.game_state())

	# Model another cooperating writer committing a legitimate world update after this
	# host planned, but before it publishes the pending battle record.
	var newer_world := main.game_state().duplicate(true)
	newer_world[SkeletonGameState.COIN_KEY] = int(newer_world[SkeletonGameState.COIN_KEY]) + 1
	assert_true(SkeletonGameState.is_valid(newer_world), "the concurrent world commit remains canonical")
	assert_true(SaveManager.save(TEST_SAVE_DIR, newer_world), "the newer world revision is durable")
	var latest_bytes := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))
	var previous_bytes := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.1.json"))

	var rejected: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_false(rejected.get("ok", true), "stale pending candidate must be refused")
	assert_push_error("latest committed state changed")
	assert_eq(StateHash.of(main.game_state()), live_hash_before,
		"failed compare-and-save must not promote the stale candidate in memory")
	assert_eq(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], {},
		"the stale candidate must not install an active battle")
	assert_eq(rng.snapshot_cursors(), plan_rng_before,
		"a rejected pending commit must not advance Main's live RNG")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), latest_bytes,
		"the newer committed save remains byte-identical")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.1.json")), previous_bytes,
		"compare rejection must not rotate the save history")
	assert_false(DirAccess.dir_exists_absolute(ProjectSettings.globalize_path(TEST_SAVE_DIR)
		+ SaveManager.WRITE_LOCK_SUFFIX), "compare rejection releases the slot writer lock")

	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(StateHash.of(cold.game_state()), StateHash.of(newer_world),
		"cold reload adopts the winning world revision before retry")
	var refreshed_request := _rt_sparring_transaction_request(cold)
	var refreshed_plan: Dictionary = cold.call("_plan_rt_sparring_attempt", refreshed_request)
	assert_true(refreshed_plan.get("ok", false), "the winning world revision can be inspected again")
	assert_eq(refreshed_plan["seed"], plan["seed"],
		"world-only concurrent update does not consume the saved battle RNG stream")
	var retried: Dictionary = cold.call("_commit_rt_sparring_pending", refreshed_plan)
	assert_true(retried.get("ok", false), "the re-inspected candidate publishes after reload")
	assert_eq(cold.game_state()[SkeletonGameState.COIN_KEY], newer_world[SkeletonGameState.COIN_KEY],
		"retry preserves the concurrent world update")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()),
		cold.game_state(), "pending ledger and winning world state share the recovered durable save")


func test_rt_sparring_checkpoint_sink_persists_pins_and_retries_after_disk_failure() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(plan.get("ok", false), "valid detached candidate must plan")
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(started.get("ok", false), "pending attempt must be durable before checkpoint updates")
	if not started.get("ok", false):
		return
	var battle_id := String(started["active_battle"]["battle_id"])
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", battle_id)
	assert_true(sink.is_valid(), "Main supplies a checkpoint sink bound to the attempt identity")
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var draft: Dictionary = _rt_sparring_step_segment(opening,
		_rt_sparring_draft_commands(opening))
	if draft.is_empty():
		return
	var draft_payload := String(draft["checkpoint"])
	assert_eq(int(draft["state"]["combat_tick"]), 0,
		"draft state changes at the opening tick")
	var rng := main.get("_world_rng") as RngService
	var rng_before := rng.snapshot_cursors()
	var frozen_world_hash := SkeletonGameState.rt_battle_world_revision_hash(main.game_state())

	assert_true(bool(sink.call(draft_payload, draft["segment"])),
		"the reducer-replayed same-tick draft checkpoint must publish")
	var active: Dictionary = main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]
	assert_eq(active["checkpoint_seq"], 1)
	assert_eq(active["checkpoint_payload"], draft_payload)
	assert_eq(active["world_revision_hash"], frozen_world_hash,
		"checkpoint publication changes only the durable RT ledger")
	assert_eq(rng.snapshot_cursors(), rng_before, "checkpoint saves do not consume world RNG")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()),
		main.game_state(), "checkpoint payload and sequence are committed to the world save")

	var saved_bytes := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))
	assert_true(bool(sink.call(draft_payload, {})), "an exact duplicate sink delivery is idempotent")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), saved_bytes,
		"duplicate checkpoint delivery must not rewrite or rotate the save")
	assert_false(bool(sink.call(opening, draft["segment"])),
		"the stale opening cannot replace the same-tick committed draft")
	assert_push_error("submitted segment differs from the saved checkpoint")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), saved_bytes,
		"stale checkpoint rejection leaves the durable attempt unchanged")
	var forged_state: Dictionary = (draft["state"] as Dictionary).duplicate(true)
	(forged_state["actors"]["world_player"]["stats"] as Dictionary)["hp"] -= 1
	var forged_capture: Dictionary = RtSnapshotCodec.capture_checkpoint(forged_state)
	assert_true(bool(forged_capture.get("ok", false)))
	if not bool(forged_capture.get("ok", false)):
		return
	var forged_payload := RtSnapshotCodec.encode_checkpoint(forged_capture["checkpoint"])
	var empty_base: Dictionary = RtSnapshotCodec.begin(draft["state"])
	assert_true(bool(empty_base.get("ok", false)))
	if not bool(empty_base.get("ok", false)):
		return
	assert_false(bool(sink.call(forged_payload, empty_base["transcript"])),
		"a self-hashed equal-tick HP edit is not a reducer transition")
	assert_push_error("submitted checkpoint is not the reducer-replayed final state")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), saved_bytes)
	var forged_terminal: Dictionary = (draft["state"] as Dictionary).duplicate(true)
	forged_terminal["terminal_result"] = "player_win"
	var terminal_capture: Dictionary = RtSnapshotCodec.capture_checkpoint(forged_terminal)
	assert_true(bool(terminal_capture.get("ok", false)))
	if not bool(terminal_capture.get("ok", false)):
		return
	var terminal_payload := RtSnapshotCodec.encode_checkpoint(terminal_capture["checkpoint"])
	assert_false(bool(sink.call(terminal_payload, empty_base["transcript"])),
		"a self-hashed terminal victory cannot be published without a reducer transition")
	assert_push_error("submitted checkpoint is not the reducer-replayed final state")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), saved_bytes)

	var later: Dictionary = _rt_sparring_step_segment(draft_payload)
	if later.is_empty():
		return
	var later_payload := String(later["checkpoint"])
	var state_hash_before_failure := StateHash.of(main.game_state())
	var blocker := TEST_SAVE_DIR.path_join("checkpoint_not_a_directory")
	var blocker_file := FileAccess.open(blocker, FileAccess.WRITE)
	blocker_file.store_string("slot path blocker")
	blocker_file.close()
	main.set_save_dir(blocker)
	assert_false(bool(sink.call(later_payload, later["segment"])),
		"a disk error must refuse a valid replay checkpoint publication")
	assert_push_error("存档路径已是文件")
	assert_eq(StateHash.of(main.game_state()), state_hash_before_failure,
		"failed checkpoint write does not promote the new payload in memory")
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), saved_bytes,
		"failed checkpoint write preserves the last committed payload byte-for-byte")
	assert_eq(rng.snapshot_cursors(), rng_before, "failed checkpoint write leaves RNG unchanged")

	main.set_save_dir(TEST_SAVE_DIR)
	assert_true(bool(sink.call(later_payload, later["segment"])),
		"the identical transcript and checkpoint retry publishes after storage recovers")
	assert_eq(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"], 2)
	assert_eq(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"], later_payload)
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY],
		main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY],
		"cold host load retains the latest checkpoint and its attempt pins")


func test_rt_sparring_duplicate_checkpoint_refuses_a_newer_disk_revision() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)))
	if not bool(plan.get("ok", false)):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(started.get("ok", false)))
	if not bool(started.get("ok", false)):
		return
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var draft: Dictionary = _rt_sparring_step_segment(opening,
		_rt_sparring_draft_commands(opening))
	if draft.is_empty():
		return
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", String(plan["battle_id"]))
	assert_true(bool(sink.call(draft["checkpoint"], draft["segment"])))
	var stale_memory := main.game_state().duplicate(true)
	var stale_hash := StateHash.of(stale_memory)
	var newer_world := stale_memory.duplicate(true)
	newer_world[SkeletonGameState.COIN_KEY] = int(newer_world[SkeletonGameState.COIN_KEY]) + 1
	(newer_world[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["world_revision_hash"] = \
		SkeletonGameState.rt_battle_world_revision_hash(newer_world)
	assert_true(SkeletonGameState.is_valid(newer_world),
		"the competing slot revision is a valid, distinct world state")
	assert_true(SaveManager.save(TEST_SAVE_DIR, newer_world))
	var newer_bytes := _save_bytes()
	assert_ne(StateHash.of(newer_world), stale_hash)
	assert_false(bool(sink.call(draft["checkpoint"], {})),
		"an identical checkpoint cannot acknowledge over a newer committed slot")
	var stale_confirmation: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_false(bool(stale_confirmation.get("ok", true)),
		"a duplicate attempt confirmation cannot acknowledge the stale Main")
	assert_true(String(stale_confirmation.get("diagnostic", "")).contains("save changed"))
	var stale_commit: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_false(bool(stale_commit.get("ok", true)),
		"a duplicate commit retry cannot acknowledge the stale Main")
	assert_true(String(stale_commit.get("diagnostic", "")).contains("save changed"))
	assert_eq(main.game_state(), stale_memory,
		"the stale Main does not adopt or rewrite a conflicting world revision")
	assert_eq(_save_bytes(), newer_bytes,
		"a refused duplicate does not rotate or overwrite the newer save")


func test_rt_sparring_pending_commit_rejects_tampering_and_invalid_factory_setup_before_write() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	var before_hash := StateHash.of(main.game_state())
	var before_save := FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))
	var forged := plan.duplicate(true)
	forged["seed"] = int(forged["seed"]) + 1
	var rejected: Dictionary = main.call("_commit_rt_sparring_pending", forged)
	assert_false(rejected.get("ok", true), "tampered seed must not be published")
	var mismatched_request := request.duplicate(true)
	var scenario: Dictionary = mismatched_request["setup_snapshot"]["scenario"]
	var units: Array = scenario["units"]
	var player_stats: Dictionary = units[0]["stats"]
	player_stats["hp"] = int(player_stats["hp"]) - 1
	mismatched_request["source_world_hash"] = request["source_world_hash"]
	var mismatched_plan: Dictionary = main.call("_plan_rt_sparring_attempt", mismatched_request)
	assert_true(bool(mismatched_plan.get("ok", false)),
		"a structurally valid but resource-mismatched setup reaches factory validation")
	var invalid_setup: Dictionary = main.call("_commit_rt_sparring_pending", mismatched_plan)
	assert_false(bool(invalid_setup.get("ok", true)),
		"the factory refuses a player HP that differs from the committed world")
	assert_true(String(invalid_setup.get("diagnostic", "")).contains("player resources"))
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json")), before_save)


func test_rt_sparring_main_settles_replayed_terminal_once_and_cold_retry_reads_receipt() -> void:
	var main := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(main)
	if fixture.is_empty():
		return
	var pending := main.game_state().duplicate(true)
	var terminal: Dictionary = fixture["terminal_state"]
	var battle_id := String(fixture["plan"]["battle_id"])
	var attempt_seq := int(fixture["plan"]["attempt_seq"])
	var expected_hash := String(fixture["outcome_hash"])
	var pending_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var result: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, expected_hash)
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	assert_false(bool(result.get("already_settled", true)))
	if not bool(result.get("ok", false)):
		return
	var settled: Dictionary = main.game_state()
	var terminal_player: Dictionary = terminal["actors"]["world_player"]
	var terminal_stats: Dictionary = terminal_player["stats"]
	print("B05 Main terminal fixture: result=%s steps=%d HP=%d/%d Qi=%d/%d" % [
		String(terminal["terminal_result"]), int(fixture["steps"]),
		int(terminal_stats["hp"]), int(pending["player"]["stats"]["hp"]),
		int(terminal_stats["qi"]),
		int(pending["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY])])
	var receipt: Dictionary = result["receipt"]
	var payload: Dictionary = receipt["receipt_payload"]
	assert_eq(int(settled["player"]["stats"]["hp"]), int(terminal_stats["hp"]),
		"durable HP uses the exact drained terminal value")
	assert_eq(int(settled["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
		int(terminal_stats["qi"]), "durable Qi uses the exact drained terminal value")
	assert_eq(int(payload["player_hp_after"]), int(terminal_stats["hp"]))
	assert_eq(int(payload["player_qi_after"]), int(terminal_stats["qi"]))
	assert_eq(int(payload["player_hp_before"]),
		int(pending["player"]["stats"]["hp"]))
	assert_eq(int(payload["player_qi_before"]),
		int(pending["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY]))
	assert_true(int(terminal_stats["hp"]) != int(pending["player"]["stats"]["hp"]) \
		or int(terminal_stats["qi"]) != int(pending["player"][
			SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
		"the reducer terminal must exercise a nontrivial resource settlement")
	assert_lt(int(terminal_stats["qi"]),
		int(pending["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
		"the paid C01 action must make exact terminal Qi settlement observable")
	assert_eq(int(settled["battles_fought"]), int(pending["battles_fought"]) + 1)
	assert_eq(int(settled["next_seed"]), int(pending["next_seed"]),
		"the realtime attempt never advances the legacy next_seed")
	assert_eq((settled[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary), {})
	assert_eq(settled[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id], receipt)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), pending_rng)
	assert_eq(settled["world"], pending["world"], "settlement does not mutate the map")
	assert_eq(settled["record"], pending["record"],
		"voluntary sparring does not rewrite the legacy battle record")
	assert_eq(main._peek_save(), settled, "world values and receipt share one durable save")
	var settled_bytes := _save_bytes()
	var duplicate: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, expected_hash)
	assert_true(bool(duplicate.get("ok", false)))
	assert_true(bool(duplicate.get("already_settled", false)))
	assert_eq(duplicate.get("receipt", {}), receipt)
	assert_eq(_save_bytes(), settled_bytes, "same-process retry performs no write")
	var cold := _boot()
	cold.call("_on_continue_requested")
	var cold_retry: Dictionary = cold.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, expected_hash)
	assert_true(bool(cold_retry.get("ok", false)))
	assert_true(bool(cold_retry.get("already_settled", false)))
	assert_eq(cold_retry.get("receipt", {}), receipt)
	assert_eq(cold.game_state(), settled)
	assert_eq(_save_bytes(), settled_bytes, "cold retry cannot rotate the receipt save")


func test_rt_sparring_main_rejects_conflicting_first_outcome_warm_and_cold() -> void:
	var main := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(main)
	if fixture.is_empty():
		return
	var battle_id := String(fixture["plan"]["battle_id"])
	var attempt_seq := int(fixture["plan"]["attempt_seq"])
	var expected_hash := String(fixture["outcome_hash"])
	var other_hash := _different_valid_outcome_hash(expected_hash)
	assert_ne(other_hash, expected_hash)
	var pending := main.game_state().duplicate(true)
	var slots := _tea_slot_bytes()
	var live_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var rejected: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, other_hash)
	assert_false(bool(rejected.get("ok", true)))
	assert_true(String(rejected.get("diagnostic", "")).contains("outcome hash"))
	assert_eq(main.game_state(), pending, "conflicting first claim cannot mutate the world")
	assert_eq(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		pending[SkeletonGameState.RNG_CURSORS_KEY])
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), live_rng)
	assert_eq(_tea_slot_bytes(), slots, "conflicting first claim cannot touch any slot")
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(cold.game_state(), pending)
	assert_null(cold.get("_world_rng"))
	var cold_rejected: Dictionary = cold.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, other_hash)
	assert_false(bool(cold_rejected.get("ok", true)))
	assert_true(String(cold_rejected.get("diagnostic", "")).contains("outcome hash"))
	assert_eq(cold.game_state(), pending, "cold conflicting claim cannot mutate the world")
	assert_eq(cold.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(cold.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		pending[SkeletonGameState.RNG_CURSORS_KEY])
	assert_null(cold.get("_world_rng"), "cold conflicting claim cannot instantiate RNG")
	assert_eq(_tea_slot_bytes(), slots, "cold conflicting claim cannot touch any slot")
	var accepted: Dictionary = cold.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, expected_hash)
	assert_true(bool(accepted.get("ok", false)), String(accepted.get("diagnostic", "")))
	assert_false(bool(accepted.get("already_settled", true)))


func test_rt_sparring_main_rejects_conflicting_duplicate_outcome_warm_and_cold() -> void:
	var main := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(main)
	if fixture.is_empty():
		return
	var battle_id := String(fixture["plan"]["battle_id"])
	var attempt_seq := int(fixture["plan"]["attempt_seq"])
	var expected_hash := String(fixture["outcome_hash"])
	var committed: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, expected_hash)
	assert_true(bool(committed.get("ok", false)), String(committed.get("diagnostic", "")))
	if not bool(committed.get("ok", false)):
		return
	var settled := main.game_state().duplicate(true)
	var receipt: Dictionary = settled[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id]
	assert_eq(String(receipt["outcome_hash"]), expected_hash)
	var other_hash := _different_valid_outcome_hash(expected_hash)
	var slots := _tea_slot_bytes()
	var live_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var rejected: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, other_hash)
	assert_false(bool(rejected.get("ok", true)))
	assert_true(String(rejected.get("diagnostic", "")).contains("outcome hash"))
	assert_eq(main.game_state(), settled, "conflicting duplicate cannot mutate the world")
	assert_eq(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id], receipt)
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		settled[SkeletonGameState.RNG_CURSORS_KEY])
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), live_rng)
	assert_eq(_tea_slot_bytes(), slots, "conflicting duplicate cannot touch any slot")
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(cold.game_state(), settled)
	var cold_rng := cold.get("_world_rng") as RngService
	var cold_rng_cursors := cold_rng.snapshot_cursors() if cold_rng != null else {}
	var cold_rejected: Dictionary = cold.call("_settle_rt_sparring_terminal",
		battle_id, attempt_seq, other_hash)
	assert_false(bool(cold_rejected.get("ok", true)))
	assert_true(String(cold_rejected.get("diagnostic", "")).contains("outcome hash"))
	assert_eq(cold.game_state(), settled, "cold conflicting duplicate cannot mutate the world")
	assert_eq(cold.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id],
		receipt)
	assert_eq(cold.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		settled[SkeletonGameState.RNG_CURSORS_KEY])
	assert_eq(cold.get("_world_rng"), cold_rng)
	if cold_rng != null:
		assert_eq(cold_rng.snapshot_cursors(), cold_rng_cursors)
	assert_eq(_tea_slot_bytes(), slots, "cold conflicting duplicate cannot touch any slot")
	var duplicate: Dictionary = cold.call("_settle_rt_sparring_terminal", battle_id,
		attempt_seq, expected_hash)
	assert_true(bool(duplicate.get("ok", false)))
	assert_true(bool(duplicate.get("already_settled", false)))
	assert_eq(_tea_slot_bytes(), slots, "matching duplicate also leaves slots unchanged")


func test_rt_sparring_main_settlement_retries_same_terminal_after_failed_save() -> void:
	var main := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(main)
	if fixture.is_empty():
		return
	var pending := main.game_state().duplicate(true)
	var pending_bytes := _save_bytes()
	var pending_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var battle_id := String(fixture["plan"]["battle_id"])
	var seq := int(fixture["plan"]["attempt_seq"])
	var expected_hash := String(fixture["outcome_hash"])
	var blocker := TEST_SAVE_DIR.path_join("settlement_not_a_directory")
	var blocker_file := FileAccess.open(blocker, FileAccess.WRITE)
	blocker_file.store_string("slot path blocker")
	blocker_file.close()
	main.set_save_dir(blocker)
	var failed: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id, seq,
		expected_hash)
	assert_false(bool(failed.get("ok", true)), "failed save cannot publish a receipt")
	assert_push_error("存档路径已是文件")
	assert_eq(main.game_state(), pending, "failed settlement does not promote world memory")
	assert_eq(_save_bytes(), pending_bytes, "failed settlement does not rotate the prior slot")
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), pending_rng)
	main.set_save_dir(TEST_SAVE_DIR)
	var retried: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id, seq,
		expected_hash)
	assert_true(bool(retried.get("ok", false)), String(retried.get("diagnostic", "")))
	assert_false(bool(retried.get("already_settled", true)))
	assert_eq(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id],
		retried.get("receipt", {}))
	assert_eq(int(main.game_state()["battles_fought"]), int(pending["battles_fought"]) + 1)


func test_rt_sparring_main_settlement_rejects_stale_disk_without_promotion() -> void:
	var main := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(main)
	if fixture.is_empty():
		return
	var pending := main.game_state().duplicate(true)
	var battle_id := String(fixture["plan"]["battle_id"])
	var seq := int(fixture["plan"]["attempt_seq"])
	var expected_hash := String(fixture["outcome_hash"])
	var newer_world := pending.duplicate(true)
	newer_world[SkeletonGameState.COIN_KEY] = int(newer_world[SkeletonGameState.COIN_KEY]) + 1
	(newer_world[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["world_revision_hash"] = \
		SkeletonGameState.rt_battle_world_revision_hash(newer_world)
	assert_true(SkeletonGameState.is_valid(newer_world))
	assert_true(SaveManager.save(TEST_SAVE_DIR, newer_world))
	var newer_bytes := _save_bytes()
	var failed: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id, seq,
		expected_hash)
	assert_false(bool(failed.get("ok", true)),
		"a stale host cannot replace a newer cooperating world commit")
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), pending, "stale settlement cannot promote memory")
	assert_eq(_save_bytes(), newer_bytes, "stale settlement cannot rotate the winning slot")
	assert_eq(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], {})


func test_rt_sparring_main_settlement_requires_matching_replayed_terminal_lineage() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(main)
	var request := _rt_sparring_transaction_request(main)
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)))
	if not bool(plan.get("ok", false)):
		return
	var started: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(started.get("ok", false)))
	if not bool(started.get("ok", false)):
		return
	var battle_id := String(plan["battle_id"])
	var seq := int(plan["attempt_seq"])
	var opening := String(started["active_battle"]["checkpoint_payload"])
	var pending_before := main.game_state().duplicate(true)
	var bytes_before := _save_bytes()
	# No terminal outcome exists yet; identity and lineage rejection precede the
	# comparison, so this syntactically valid token cannot authorize a result.
	var unavailable_outcome_hash := "0".repeat(64)
	assert_false(bool(main.call("_settle_rt_sparring_terminal", "wrong_battle", seq,
		unavailable_outcome_hash).get(
		"ok", true)), "a foreign battle ID cannot settle")
	assert_false(bool(main.call("_settle_rt_sparring_terminal", battle_id, seq + 1,
		unavailable_outcome_hash).get(
		"ok", true)), "a foreign attempt sequence cannot settle")
	var nonterminal: Dictionary = main.call("_settle_rt_sparring_terminal", battle_id,
		seq, unavailable_outcome_hash)
	assert_false(bool(nonterminal.get("ok", true)),
		"factory opening is not a terminal outcome")
	var inspected: Dictionary = RtSnapshotCodec.inspect_checkpoint(opening)
	assert_true(bool(inspected.get("ok", false)))
	if not bool(inspected.get("ok", false)):
		return
	var forged_state: Dictionary = (inspected["state"] as Dictionary).duplicate(true)
	forged_state["terminal_result"] = "player_win"
	var forged_capture: Dictionary = RtSnapshotCodec.capture_checkpoint(forged_state)
	assert_true(bool(forged_capture.get("ok", false)))
	if not bool(forged_capture.get("ok", false)):
		return
	var forged_payload := RtSnapshotCodec.encode_checkpoint(forged_capture["checkpoint"])
	var base_recording: Dictionary = RtSnapshotCodec.begin(inspected["state"])
	assert_true(bool(base_recording.get("ok", false)))
	if not bool(base_recording.get("ok", false)):
		return
	var sink: Callable = main.call("_rt_sparring_checkpoint_sink", battle_id)
	assert_false(bool(sink.call(forged_payload, base_recording["transcript"])),
		"a self-hashed terminal claim has no reducer lineage")
	assert_push_error("submitted checkpoint is not the reducer-replayed final state")
	assert_eq(main.game_state(), pending_before)
	assert_eq(_save_bytes(), bytes_before)
	assert_eq(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], {})
	var old_pending := pending_before.duplicate(true)
	(old_pending[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["schema_version"] = 2
	assert_true(SkeletonGameState.is_valid(old_pending),
		"schema-2 pending attempts remain valid migration input")
	assert_true(SaveManager.save(TEST_SAVE_DIR, old_pending))
	var old_bytes := _save_bytes()
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	var old_result: Dictionary = cold.call("_settle_rt_sparring_terminal", battle_id,
		seq, unavailable_outcome_hash)
	assert_false(bool(old_result.get("ok", true)),
		"schema-2 pending data lacks host replay lineage for world settlement")
	assert_true(String(old_result.get("diagnostic", "")).contains("verified RT lineage"))
	assert_eq(cold.game_state(), old_pending)
	assert_eq(_save_bytes(), old_bytes, "legacy pending refusal does not rewrite the save")


func test_rt_sparring_pending_gate_freezes_warm_world_handlers_before_side_effects() -> void:
	var main := _boot()
	var fixture := _rt_sparring_pending_gate_fixture(main)
	if fixture.is_empty():
		return
	assert_true(RichInventory.is_valid(main.game_state()[SkeletonGameState.INVENTORY_KEY]), "the warm pending gate must guard actual rich ownership")
	assert_false(LtInventory.is_valid(main.game_state()[SkeletonGameState.INVENTORY_KEY]))
	assert_true(main.game_state().has(SkeletonGameState.MARTIAL_BUILD_KEY))
	var pending := main.game_state().duplicate(true)
	var pending_bytes := _save_bytes()
	var pending_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var pending_seq := int(pending[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY])
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN,
		"detached pending commit leaves the previous live Town screen until the hold gate acts")
	var direct_actions: Array = [
		["_on_move_requested", ["bogus_tile"]],
		["_on_crime_requested", ["crime.robbery"]],
		["_on_scavenge_requested", []],
		["_on_equip_requested", ["item.unknown"]],
		["_on_unequip_requested", ["weapon"]],
		["_on_build_requested", ["loadout.unknown"]],
		["_on_learn_requested", ["item.unknown"]],
		["_on_market_requested", ["buy", "item.unknown"]],
		["_on_rally_requested", []],
		["_on_consume_requested", ["item.unknown"]],
		["_on_a_he_tea_requested", []],
		["_on_qinghe_inn_rest_requested", []],
		["_on_qinghe_disturb_requested", []],
		["_on_qinghe_resident_violent_requested", ["npc.qinghe.a_he", "stale"]],
		["_enter_world_battle", [SkeletonGameState.BOSS_ENC]],
		["_enter_battle", []],
		["_commit_rival_battle", [{}]],
		["_persist", []],
		["_on_new_game_requested", []],
	]
	for action: Array in direct_actions:
		main.callv(StringName(action[0]), action[1])
		assert_push_error("尚有待结算战斗")
		assert_eq(main.game_state(), pending, "blocked %s cannot change world memory" % action[0])
		assert_eq(_save_bytes(), pending_bytes, "blocked %s cannot rewrite the save" % action[0])
		assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(),
			pending_rng, "blocked %s cannot draw world RNG" % action[0])
		assert_eq(main.get("_build_workspace"), null, "blocked %s cannot mount a rich workspace" % action[0])
		assert_eq(main.get("_build_session_id"), "", "blocked %s cannot allocate a rich UI session" % action[0])
	assert_eq(int(main.game_state()[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY]), pending_seq)
	assert_eq(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY],
		fixture["active_battle"])
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU,
		"the first rejected stale Town action moves to the holding Menu")
	assert_true((main.current_screen().get_node("%FirstStepPending") as Label).visible)
	assert_false(main.goto(SkeletonScreen.WORLD), "direct goto cannot bypass the hold")
	assert_push_error("尚有待结算战斗")
	main.call("_on_navigate_requested", SkeletonScreen.WORLD)
	assert_push_error("尚有待结算战斗")
	main.call("_on_world_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(main.game_state(), pending)
	assert_eq(_save_bytes(), pending_bytes)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), pending_rng)
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_true(bool(main.call("_rt_sparring_pending_entry_context").get("ok", false)),
		"the internal schema-3 recovery context remains available under the hold")


func test_rt_sparring_pending_gate_holds_cold_schema_3_and_schema_2_without_overwrite() -> void:
	var main := _boot()
	var fixture := _rt_sparring_pending_gate_fixture(main)
	if fixture.is_empty():
		return
	for lineage_schema in [3, 2]:
		var pending := main.game_state().duplicate(true)
		(pending[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["schema_version"] = \
			lineage_schema
		assert_true(SkeletonGameState.is_valid(pending))
		assert_true(SaveManager.save(TEST_SAVE_DIR, pending))
		var pending_bytes := _save_bytes()
		var cold := _boot()
		assert_true(cold.game_state().is_empty(), "cold Menu has no adopted live world")
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
		assert_true((cold.current_screen().get_node("%FirstStepPending") as Label).visible,
			"both saved pending lineage schemas show the holding Menu")
		var resume_button := cold.current_screen().get_node("%ResumeRt") as Button
		assert_false(resume_button.visible,
			"neither synthetic schema-3 nor historical schema-2 is source-approved")
		assert_eq(resume_button.focus_mode, Control.FOCUS_NONE)
		resume_button.pressed.emit()
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
		assert_eq(_save_bytes(), pending_bytes)
		cold.call("_on_resume_rt_requested")
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU,
			"a direct host handler call cannot bypass source approval")
		assert_null(cold.mounted_rt_session())
		assert_true(cold.game_state().is_empty())
		assert_eq(_save_bytes(), pending_bytes)
		assert_true((cold.current_screen().get_node("%FirstStepPending") as Label).text \
			.contains("这场战斗尚未结算"),
			"ineligible saves must keep the Quit-only notice after a rejected direct call")
		assert_false(cold.goto(SkeletonScreen.WORLD),
			"direct cold goto cannot bypass the disk-backed pending hold")
		assert_push_error("尚有待结算战斗")
		cold.call("_on_navigate_requested", SkeletonScreen.WORLD)
		assert_push_error("尚有待结算战斗")
		cold.call("_on_move_requested", "bogus_tile")
		assert_push_error("尚有待结算战斗")
		assert_true(cold.game_state().is_empty())
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
		assert_null(cold.get("_world_rng"))
		assert_eq(_save_bytes(), pending_bytes)
		cold.call("_on_new_game_requested")
		assert_push_error("尚未结算")
		assert_true(cold.game_state().is_empty(),
			"cold New Game refuses the saved pending attempt before seeding a new world")
		assert_null(cold.get("_world_rng"))
		assert_eq(_save_bytes(), pending_bytes)
		cold.call("_on_continue_requested")
		assert_push_error("尚有待结算战斗")
		assert_eq(cold.game_state(), pending, "Continue adopts the pending save only")
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
		assert_eq(_save_bytes(), pending_bytes)
		assert_null(cold.get("_world_rng"), "cold hold does not instantiate world RNG")
		assert_eq(bool(cold.call("_rt_sparring_pending_entry_context").get("ok", false)),
			lineage_schema == 3, "only schema-3 lineage can reconstruct an internal RT session")
		var cold_world := _boot()
		cold_world.call("_on_world_requested")
		assert_push_error("尚有待结算战斗")
		assert_eq(cold_world.game_state(), pending)
		assert_eq(cold_world.current_screen_id(), SkeletonScreen.MENU)
		assert_eq(_save_bytes(), pending_bytes)


func test_rt_sparring_pending_gate_keeps_internal_terminal_settlement_available() -> void:
	var main := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(main)
	if fixture.is_empty():
		return
	main.call("_open_menu")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_true((main.current_screen().get_node("%FirstStepPending") as Label).visible)
	var result: Dictionary = main.call("_settle_rt_sparring_terminal",
		String(fixture["plan"]["battle_id"]), int(fixture["plan"]["attempt_seq"]),
		String(fixture["outcome_hash"]))
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	assert_eq(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], {})
	main.call("_open_menu")
	assert_false((main.current_screen().get_node("%FirstStepPending") as Label).visible,
		"a successful internal settlement releases the next Menu projection")


func test_rt_sparring_pending_gate_preserves_ordinary_cold_continue() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var ordinary := main.game_state().duplicate(true)
	assert_eq(ordinary[SkeletonGameState.ACTIVE_BATTLE_KEY], {})
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(cold.game_state(), ordinary)
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN,
		"an ordinary save still resumes to its canonical Qinghe location")


func test_stale_main_cas_cannot_replace_another_mains_pending_rt_checkpoint() -> void:
	var winner := _boot()
	winner.call("_on_new_game_requested")
	_rt_sparring_prepare_detached_world(winner)
	var stale := _boot()
	stale.call("_on_continue_requested")
	assert_eq(stale.current_screen_id(), SkeletonScreen.TOWN)
	var stale_world := stale.game_state().duplicate(true)
	var stale_town := _boot()
	stale_town.call("_on_continue_requested")
	assert_eq(stale_town.current_screen_id(), SkeletonScreen.TOWN)
	var town_before := stale_town.game_state().duplicate(true)
	var live_rng := stale.call("_get_world_rng") as RngService
	var live_cursors := live_rng.snapshot_cursors()
	# Capture the ordinary candidate and its RNG result before the other Main
	# commits. This interleave reaches the locked compare after preflight.
	var working_rng := stale.call("_working_world_rng") as RngService
	var moved := SkeletonGameState.move_to(
		stale_world, "tile.qinghe.bamboo_road", working_rng, QingheTownLayout.life_geometry())
	assert_eq(String(moved["state"]["player_tile"]), "tile.qinghe.bamboo_road")
	var request := _rt_sparring_transaction_request(winner)
	var plan: Dictionary = winner.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)):
		return
	var begun: Dictionary = winner.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	if not bool(begun.get("ok", false)):
		return
	var pending_slots := _tea_slot_bytes()
	var pending := winner.game_state().duplicate(true)
	stale_town.call("_on_a_he_tea_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(stale_town.game_state(), town_before)
	assert_eq(stale_town.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(_tea_slot_bytes(), pending_slots,
		"stale Town tea action cannot replace the pending slot")
	assert_false(bool(stale.call("_commit_ordinary", moved["state"], working_rng)))
	assert_push_error("latest committed state changed")
	assert_eq(_tea_slot_bytes(), pending_slots, "failed CAS cannot rotate or replace any slot")
	assert_eq(stale.game_state(), stale_world, "losing Main keeps its old world image")
	assert_eq(live_rng.snapshot_cursors(), live_cursors,
		"the precomputed move cannot advance the live named RNG streams")
	assert_eq(stale.current_screen_id(), SkeletonScreen.MENU)
	assert_true((stale.current_screen().get_node("%FirstStepPending") as Label).visible)
	# A save-before-promote caller can complete its failure cleanup after CAS
	# projected the Menu; refresh helpers must leave that route intact.
	stale.call("_refresh_after_consume", true)
	stale.call("_refresh_town_after_inn_rest")
	stale.call("_refresh_after_market")
	assert_eq(stale.current_screen_id(), SkeletonScreen.MENU)
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("尚有待结算战斗")
	assert_eq(cold.game_state(), pending)
	assert_true(bool(cold.call("_rt_sparring_pending_entry_context").get("ok", false)),
		"the winning pending record remains cold-remountable")


func test_second_legacy_battle_save_failure_keeps_first_movement_visible() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var working_rng := main.call("_working_world_rng") as RngService
	var moved := SkeletonGameState.move_to(
		main.game_state(), "tile.qinghe.bamboo_road", working_rng, QingheTownLayout.life_geometry())
	var encounter_id := String(moved.get("encounter", ""))
	assert_false(encounter_id.is_empty(), "seed 1 route must trigger the known ambush")
	if encounter_id.is_empty():
		return
	assert_true(bool(main.call("_commit_ordinary", moved["state"], working_rng)))
	var movement := main.game_state().duplicate(true)
	var movement_slots := _tea_slot_bytes()
	var live_cursors := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var blocker := TEST_SAVE_DIR.path_join("ordinary_second_stage_blocker")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(file)
	if file == null:
		return
	file.store_string("not a save directory")
	file.close()
	main.set_save_dir(blocker)
	main.call("_enter_world_battle", encounter_id,
		SkeletonMain.BATTLE_ROLE_WORLD, SkeletonScreen.WORLD)
	assert_push_error("存档路径已是文件")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD,
		"the failed second write must show the committed movement, never a battle report")
	assert_eq(main.game_state(), movement)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), live_cursors)
	assert_eq(_tea_slot_bytes(), movement_slots)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), movement)


func test_mounted_rt_nonterminal_exit_returns_to_pending_menu_and_rejects_old_callbacks() -> void:
	var main := _boot()
	var fixture := _rt_sparring_pending_gate_fixture(main)
	if fixture.is_empty():
		return
	main.call("_open_menu")
	var mounted: Dictionary = main.call("_mount_saved_rt_sparring")
	assert_true(bool(mounted.get("ok", false)), String(mounted.get("diagnostic", "")))
	if not bool(mounted.get("ok", false)):
		return
	var session: RtBattleSession = mounted["session"]
	assert_true(session.is_inside_tree())
	assert_eq(main.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID)
	assert_null(main.current_screen(), "the RT Control has its own guarded lifecycle")
	assert_eq(main.mounted_rt_session(), session)
	var pending := main.game_state().duplicate(true)
	var battle_id := String(mounted["battle_id"])
	var attempt_seq := int(mounted["attempt_seq"])
	var generation := int(main.get("_rt_mount_generation"))
	assert_eq(String(session.state["battle_id"]), battle_id)
	assert_gt(int(pending[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]), 0,
		"the mounted session's _ready step reaches Main's guarded sink")
	var cursors: Dictionary = pending[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)
	var mounted_bytes := _save_bytes()
	assert_false(main.goto(SkeletonScreen.MENU),
		"direct Menu routing cannot discard an unsaved mounted segment")
	assert_push_error("mounted realtime sparring must Exit")
	assert_eq(main.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID)
	assert_eq(main.mounted_rt_session(), session)
	assert_eq(main.game_state(), pending)
	assert_eq(_save_bytes(), mounted_bytes)
	main.call("_on_continue_requested")
	assert_push_error("mounted realtime sparring must Exit before Continue")
	assert_eq(main.mounted_rt_session(), session)
	assert_eq(main.game_state(), pending)
	assert_eq(_save_bytes(), mounted_bytes)
	main.call("_on_quit_requested")
	assert_push_error("mounted realtime sparring must Exit before Quit")
	assert_eq(main.mounted_rt_session(), session)
	assert_eq(main.game_state(), pending)
	assert_eq(_save_bytes(), mounted_bytes)
	session.call("_request_exit")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_null(main.mounted_rt_session())
	assert_true((main.current_screen().get_node("%FirstStepPending") as Label).visible)
	assert_false(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	assert_true(main.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY].is_empty())
	assert_eq(main.game_state()[SkeletonGameState.RNG_CURSORS_KEY], cursors)
	var held_bytes := _save_bytes()
	assert_false(bool(main.call("_mounted_rt_checkpoint_sink", "forged", {},
		generation, session, battle_id, attempt_seq)))
	main.call("_on_mounted_rt_exit_requested", generation, session, battle_id, attempt_seq)
	assert_eq(_save_bytes(), held_bytes, "queued old callbacks cannot write or settle")
	var cold := _boot()
	var remount: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(bool(remount.get("ok", false)), String(remount.get("diagnostic", "")))
	if bool(remount.get("ok", false)):
		assert_eq(cold.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID)
		assert_eq(String((remount["session"] as RtBattleSession).state["battle_id"]), battle_id)
		(remount["session"] as RtBattleSession).call("_request_exit")
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)


func test_mounted_rt_cold_terminal_exit_commits_one_receipt_and_returns_to_world() -> void:
	var warm := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(warm)
	if fixture.is_empty():
		return
	var pending := warm.game_state().duplicate(true)
	var battle_id := String(fixture["plan"]["battle_id"])
	var cold := _boot()
	assert_true(cold.game_state().is_empty())
	var mounted: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(bool(mounted.get("ok", false)), String(mounted.get("diagnostic", "")))
	if not bool(mounted.get("ok", false)):
		return
	var session: RtBattleSession = mounted["session"]
	assert_eq(cold.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID)
	assert_null(cold.get("_world_rng"), "cold mount does not draw world RNG")
	assert_true(session.status_label.text.contains("战局已定")
		and session.status_label.text.contains("按退出结算返回"),
		"a saved terminal checkpoint points to Exit settlement rather than checkpoint retry")
	session.call("_request_exit")
	assert_eq(cold.current_screen_id(), SkeletonScreen.WORLD)
	assert_null(cold.mounted_rt_session())
	var settled: Dictionary = cold.game_state()
	assert_true(settled[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(int(settled["battles_fought"]), int(pending["battles_fought"]) + 1)
	assert_eq(int(settled["next_seed"]), int(pending["next_seed"]))
	assert_eq(settled[SkeletonGameState.RNG_CURSORS_KEY],
		pending[SkeletonGameState.RNG_CURSORS_KEY])
	assert_eq((cold.call("_get_world_rng") as RngService).snapshot_cursors(),
		SkeletonGameState.decode_rng_cursors(pending[SkeletonGameState.RNG_CURSORS_KEY]))
	var receipt: Dictionary = settled[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id]
	assert_eq(receipt, cold._peek_save()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY][battle_id])
	var payload: Dictionary = receipt["receipt_payload"]
	assert_eq(int(settled["player"]["stats"]["hp"]), int(payload["player_hp_after"]))
	assert_eq(int(settled["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
		int(payload["player_qi_after"]))
	assert_eq(int(receipt["attempt_seq"]), int(fixture["plan"]["attempt_seq"]))
	assert_eq(String(payload["result"]), String(fixture["terminal_state"]["terminal_result"]))
	assert_eq(String(cold.get("_rt_displayed_receipt_id")),
		"%s:%d" % [battle_id, int(receipt["attempt_seq"])])
	var receipt_overlay := cold.current_screen().get_node("%RtSparReceiptOverlay") as Control
	assert_not_null(receipt_overlay)
	assert_true(receipt_overlay.visible,
		"the committed ledger receipt is actually visible on World return")
	var settled_bytes := _save_bytes()
	assert_true(bool(cold.call("_settle_rt_sparring_terminal", battle_id,
		int(receipt["attempt_seq"]), String(receipt["outcome_hash"])).get(
		"already_settled", false)))
	assert_eq(_save_bytes(), settled_bytes)


func test_mounted_rt_rejects_schema_two_and_content_pin_without_slot_write() -> void:
	var warm := _boot()
	var fixture := _rt_sparring_pending_gate_fixture(warm)
	if fixture.is_empty():
		return
	var base := warm.game_state().duplicate(true)
	for variant in ["schema_two", "wrong_content"]:
		var altered := base.duplicate(true)
		var active: Dictionary = altered[SkeletonGameState.ACTIVE_BATTLE_KEY]
		if variant == "schema_two":
			active["schema_version"] = 2
		else:
			active["content_hash"] = "0".repeat(64)
		assert_true(SkeletonGameState.is_valid(altered))
		assert_true(SaveManager.save(TEST_SAVE_DIR, altered))
		var saved_bytes := _save_bytes()
		var cold := _boot()
		var denied: Dictionary = cold.call("_mount_saved_rt_sparring")
		assert_false(bool(denied.get("ok", true)), variant)
		assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
		assert_null(cold.mounted_rt_session())
		assert_eq(_save_bytes(), saved_bytes)
		assert_true((cold.current_screen().get_node("%FirstStepPending") as Label).visible)


func test_mounted_rt_failed_checkpoint_keeps_session_and_retries_same_segment() -> void:
	var main := _boot()
	var fixture := _rt_sparring_pending_gate_fixture(main)
	if fixture.is_empty():
		return
	main.call("_open_menu")
	var mounted: Dictionary = main.call("_mount_saved_rt_sparring")
	assert_true(bool(mounted.get("ok", false)), String(mounted.get("diagnostic", "")))
	if not bool(mounted.get("ok", false)):
		return
	var session: RtBattleSession = mounted["session"]
	session.set_physics_process(false)
	var committed := main.game_state().duplicate(true)
	var saved_bytes := _save_bytes()
	# Commit the session's current player draft through its recorded reducer
	# path so the failed write holds a meaningful new canonical checkpoint.
	var commands: Array = _rt_sparring_draft_commands(session.export_checkpoint()) \
		if String(session.state.get("phase", "")) == "draft" else []
	var stepped: Dictionary = session.call("_run_recorded_step", commands)
	assert_true(bool(stepped.get("ok", false)), str(stepped.get("diagnostics", [])))
	if not bool(stepped.get("ok", false)):
		return
	session.state = stepped["state"]
	var changed: Dictionary = session.state.duplicate(true)
	assert_ne(StateHash.of(changed), StateHash.of(
		RtSnapshotCodec.inspect_checkpoint(String(committed[
			SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_payload"])).get("state", {})))
	var blocker := TEST_SAVE_DIR.path_join("mounted_checkpoint_blocker")
	var blocker_file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(blocker_file)
	if blocker_file == null:
		return
	blocker_file.store_string("not a directory")
	blocker_file.close()
	main.set_save_dir(blocker)
	assert_false(bool(session.call("_request_checkpoint")))
	assert_push_error("存档路径已是文件")
	assert_true(bool(session.get("_checkpoint_failed")))
	assert_true(bool(session.get("paused")))
	assert_eq(main.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID)
	assert_eq(main.game_state(), committed)
	assert_eq(_save_bytes(), saved_bytes)
	main.set_save_dir(TEST_SAVE_DIR)
	session.call("_toggle_pause")
	assert_false(bool(session.get("_checkpoint_failed")))
	assert_eq(session.state, changed, "retry does not regenerate battle outcomes")
	assert_eq(int(main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]),
		int(committed[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]) + 1)
	session.call("_request_exit")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)


func test_mounted_rt_terminal_exit_holds_on_unavailable_slot_then_retries_receipt() -> void:
	var warm := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(warm)
	if fixture.is_empty():
		return
	var cold := _boot()
	var mounted: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(bool(mounted.get("ok", false)), String(mounted.get("diagnostic", "")))
	if not bool(mounted.get("ok", false)):
		return
	var session: RtBattleSession = mounted["session"]
	var pending_bytes := _save_bytes()
	var generation := int(cold.get("_rt_mount_generation"))
	var blocker := TEST_SAVE_DIR.path_join("mounted_settlement_blocker")
	var blocker_file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(blocker_file)
	if blocker_file == null:
		return
	blocker_file.store_string("not a directory")
	blocker_file.close()
	# Simulate a host storage failure after the session's checkpoint is current.
	# The direct callback exercises Main's failure and visible retry path; the
	# regular Exit button also refuses to emit while its own sink cannot save.
	cold.set_save_dir(blocker)
	cold.call("_on_mounted_rt_exit_requested", generation, session,
		String(mounted["battle_id"]), int(mounted["attempt_seq"]))
	assert_push_error("存档路径已是文件")
	assert_eq(cold.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID)
	assert_eq(cold.mounted_rt_session(), session)
	assert_true(cold.mounted_rt_diagnostic().contains("exit held"))
	assert_true(session.status_label.text.contains("exit held"))
	assert_eq(_save_bytes(), pending_bytes)
	assert_false(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	cold.set_save_dir(TEST_SAVE_DIR)
	session.call("_request_exit")
	assert_eq(cold.current_screen_id(), SkeletonScreen.WORLD)
	assert_true(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(cold.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY].size(), 1)


func test_mounted_rt_terminal_return_context_mismatch_keeps_committed_receipt_on_menu() -> void:
	var warm := _boot()
	var fixture := _rt_sparring_committed_terminal_fixture(warm)
	if fixture.is_empty():
		return
	var altered := warm.game_state().duplicate(true)
	altered[SkeletonGameState.ACTIVE_BATTLE_KEY]["return_context"]["tile_id"] = \
		"tile.qinghe.unrelated"
	assert_true(SkeletonGameState.is_valid(altered))
	assert_true(SaveManager.save(TEST_SAVE_DIR, altered))
	var cold := _boot()
	var mounted: Dictionary = cold.call("_mount_saved_rt_sparring")
	assert_true(bool(mounted.get("ok", false)), String(mounted.get("diagnostic", "")))
	if not bool(mounted.get("ok", false)):
		return
	(mounted["session"] as RtBattleSession).call("_request_exit")
	assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
	assert_true(cold.mounted_rt_diagnostic().contains("return tile"))
	assert_true(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY].is_empty(),
		"a valid terminal settles before the return route is checked")
	assert_eq(cold.game_state()[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY].size(), 1)


func _expected_current_rich_town(world: Dictionary) -> Dictionary:
	# Derive the ordinary supported-rich Town entry through public owner plans.
	# This is detached setup; it does not alter old pending/source fixtures.
	var cell := QingheTownLayout.EXTERIOR_SPAWN_CELL
	var pose: Dictionary = world.get("qinghe_town", {}).get("player_local_pose", {
		"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}).duplicate(true)
	var response: Dictionary = SkeletonGameState.plan_enable_civil_response(world, QingheTownLayout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return {}
	var located: Dictionary = SkeletonGameState.plan_set_player_local_pose(response["candidate_state"], QingheTownLayout.life_geometry(), pose)
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return {}
	var pursuit: Dictionary = SkeletonGameState.plan_enable_civil_pursuit(located["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	if not pursuit.get("ok", false): return {}
	var lu: Dictionary = SkeletonGameState.plan_enable_lu_qing_companion(pursuit["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = SkeletonGameState.plan_enable_resident_injury(lu["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})


## Initialization-only source-valid locality for current Town recovery routes.
## No human walk is claimed; only the public pose planner and owning CAS commit.
func _commit_town_recovery_locality(main: SkeletonMain) -> bool:
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return false
	var plan: Dictionary = SkeletonGameState.plan_set_player_local_pose(main.game_state(),
		QingheTownLayout.life_geometry(), town.current_civilian_act_bookmark())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic", "")))
	if not plan.get("ok", false): return false
	var committed: bool = bool(main.call("_commit_civil_plan", plan))
	assert_true(committed, "the source-valid clinic pose must already be durably committed before the no-write route baseline")
	if not committed: return false
	assert_eq(main.game_state(), plan["candidate_state"])
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), main.game_state())
	return true


func test_recovery_route_pose_save_retires_the_emitting_button_before_deferred_delete() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	if not _arrange_civil_lin_wan_at_clinic(main): return
	_arrange_hp(main, 0)
	main.call("_persist")
	main.call("_goto_town")
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_current_town_npc(main, "npc.qinghe.lin_wan")
	var before: Dictionary = main.game_state().duplicate(true)
	var plan: Dictionary = SkeletonGameState.plan_set_player_local_pose(before,
		QingheTownLayout.life_geometry(), town.current_civilian_act_bookmark())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic", "")))
	if not plan.get("ok", false): return
	assert_ne(plan["candidate_state"], before, "this regression must exercise the actual pose CAS and synchronous recovery refresh")
	(town.get("_talk") as Button).pressed.emit()
	var route := _find_town_recovery_button(main, String(
		SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]))
	assert_not_null(route)
	if route == null: return
	assert_true(route.has_focus())
	# Actual local Button signal -> Main pose plan/CAS -> same Town refresh.
	# This is component input evidence, not a native-controller claim.
	route.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.game_state(), plan["candidate_state"], "only the previously previewed actual pose may commit")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), plan["candidate_state"])
	assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}), before.get(SkeletonGameState.RNG_CURSORS_KEY, {}))
	assert_true(is_instance_valid(route), "the emitter survives until its current signal has unwound")
	if not is_instance_valid(route): return
	assert_false(route.is_inside_tree())
	assert_true(route.disabled)
	assert_eq(route.focus_mode, Control.FOCUS_NONE)
	assert_eq(route.pressed.get_connections().size(), 0, "the detached prior button cannot keep an authorization callback")
	var slots: Dictionary = _tea_slot_bytes()
	route.pressed.emit()
	assert_eq(main.game_state(), plan["candidate_state"])
	assert_eq(_tea_slot_bytes(), slots, "a stale retired button cannot dispatch another route or write")
	var rally := main.current_screen().get_node("%Rally") as Button
	assert_true(rally.visible and not rally.disabled and rally.has_focus())
	await get_tree().process_frame
	assert_false(is_instance_valid(route), "the retired emitter is reclaimed after signal completion")


func test_refused_downed_self_trip_stays_on_atlas_without_adoption_and_able_self_trip_still_enters_town() -> void:
	# Initialization-only supported rich Town3 plus an actual serialized cursor.
	# This low-level Main intent is component evidence, not a physical journey.
	var initial: Dictionary = SkeletonGameState.new_hex_game(9321)
	var seeded_rng := RngService.new(SkeletonGameState.run_seed(initial))
	seeded_rng.stream(TravelResolver.WORLD_STREAM).next_int(1, 9)
	var initialized: Variant = Reducer.apply_with_dictionary_transitions(initial, [WorldDelta.from_dict({
		"target_path": "player.stats.hp", "op": "set", "value": 0,
		"source_system": "test", "reason": "initialized_downed_self_trip_boundary"})], [{
		"target_path": "", "key": SkeletonGameState.RNG_CURSORS_KEY,
		"expected": initial[SkeletonGameState.RNG_CURSORS_KEY],
		"value": SkeletonGameState.encode_rng_cursors(seeded_rng.snapshot_cursors())}])
	assert_true(initialized is Dictionary and SkeletonGameState.is_valid(initialized))
	if not initialized is Dictionary: return
	var downed: Dictionary = initialized
	assert_eq(downed["qinghe_town"]["schema_version"], 3)
	assert_false(downed.has(SkeletonGameState.RESIDENT_RESOURCES_KEY))
	assert_true(SaveManager.save(TEST_SAVE_DIR, downed))
	var main := _boot()
	main.set_physics_process(false)
	main.call("_on_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.game_state(), downed)
	var before: Dictionary = main.game_state().duplicate(true)
	var slots_before: Dictionary = _tea_slot_bytes()
	assert_null(slots_before["save.1.json"])
	assert_null(slots_before["save.2.json"])
	var cursors_before: Dictionary = (main.call("_get_world_rng") as RngService).snapshot_cursors()
	main.call("_on_move_requested", SkeletonGameState.WORLD_START_TILE)
	assert_push_error("玩家力竭")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "a refused same-tile request must rerender Atlas without Town adoption")
	assert_eq(main.game_state(), before, "the entire failed self-trip World remains exact")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), before)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), cursors_before)
	# Existing ordinary commit is intentionally preserved even for this refusal.
	# Exactly one identical-image rotation is expected, never a second adoption.
	var expected_slots: Dictionary = slots_before.duplicate(true)
	expected_slots["save.1.json"] = slots_before["save.json"]
	expected_slots["save.2.json"] = slots_before["save.1.json"]
	expected_slots[SaveManager.TMP_NAME] = null
	assert_eq(_tea_slot_bytes(), expected_slots, "the preserved ordinary CAS rotates only the same source image once")
	assert_false(main.game_state().has(SkeletonGameState.RESIDENT_RESOURCES_KEY))
	remove_child(main)
	main.free()
	_wipe_test_saves()

	# Independent able control: the public resolver's legitimate zero-day trip
	# still reaches ordinary Town admission rather than being blanket-rejected.
	var able_source: Dictionary = SkeletonGameState.new_hex_game(9322)
	assert_true(SaveManager.save(TEST_SAVE_DIR, able_source))
	var able := _boot()
	able.set_physics_process(false)
	able.call("_on_world_requested")
	assert_eq(able.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(able.game_state(), able_source)
	var expected_rng := RngService.new(SkeletonGameState.run_seed(able_source))
	expected_rng.restore_cursors(SkeletonGameState.decode_rng_cursors(able_source[SkeletonGameState.RNG_CURSORS_KEY]))
	var moved: Dictionary = SkeletonGameState.move_to(able_source, SkeletonGameState.WORLD_START_TILE,
		expected_rng, QingheTownLayout.life_geometry())
	assert_eq(moved["encounter"], "", "clean able self-trip has its actual zero-event resolver result")
	var expected: Dictionary = _expected_current_rich_town(moved["state"])
	assert_false(expected.is_empty())
	if expected.is_empty(): return
	expected[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(expected_rng.snapshot_cursors())
	assert_true(SkeletonGameState.is_valid(expected))
	able.call("_on_move_requested", SkeletonGameState.WORLD_START_TILE)
	assert_eq(able.current_screen_id(), SkeletonScreen.TOWN, "able self-trip preserves the supported existing success route")
	assert_eq(able.game_state(), expected)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), expected)
	assert_eq(able.game_state()["current_day"], able_source["current_day"])
	assert_eq(able.game_state()["qinghe_town"]["schema_version"], 7)
	assert_eq((able.call("_get_world_rng") as RngService).snapshot_cursors(), expected_rng.snapshot_cursors())
