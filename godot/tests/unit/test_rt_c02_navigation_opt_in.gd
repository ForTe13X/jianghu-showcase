extends GutTest
## C02 route opts into deterministic detours without changing the original bundle's policy.

const OLD_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const NEW_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c02_group_training_v2"
const SCENARIO_ID := "rt.scenario.c02_initial_auto"
const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")

var _old_content: Dictionary = {}
var _new_content: Dictionary = {}


func before_all() -> void:
	var old_loaded: Variant = ContentLoader.load_directory(OLD_CONTENT_DIR)
	var new_loaded: Variant = ContentLoader.load_directory(NEW_CONTENT_DIR)
	assert_typeof(old_loaded, TYPE_DICTIONARY)
	assert_typeof(new_loaded, TYPE_DICTIONARY)
	if typeof(old_loaded) == TYPE_DICTIONARY:
		_old_content = old_loaded
	if typeof(new_loaded) == TYPE_DICTIONARY:
		_new_content = new_loaded


func test_versioned_scenario_round_trips_and_exposes_public_board_policy() -> void:
	if _new_content.is_empty() or _old_content.is_empty():
		return
	var scenario: RtScenarioDef = _new_content["scenarios"].get(SCENARIO_ID) as RtScenarioDef
	assert_not_null(scenario)
	if scenario == null:
		return
	assert_eq(scenario.schema_version, 11)
	assert_eq(scenario.navigation_policy, "best_path_v1")
	var reparsed: RtScenarioDef = ScenarioDef.from_dict(scenario.to_dict(),
		_new_content["rulesets"], _new_content["decks"])
	assert_not_null(reparsed)
	if reparsed == null:
		return
	assert_eq(reparsed.to_dict(), scenario.to_dict(),
		"the versioned navigation choice survives a closed-schema round trip")
	var state_value: Variant = BattleFactory.begin(_new_content, SCENARIO_ID,
		"rt.battle.c02_navigation_opening", 1701)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	assert_eq(state["board"].get("navigation_policy", ""), "best_path_v1")
	var observation: Dictionary = ObservationRules.observe(state, "hero")
	assert_eq(observation.get("schema_version", -1),
		ObservationRules.NAVIGATION_POLICY_SCHEMA_VERSION)
	assert_eq(observation["board"].get("navigation_policy", ""), "best_path_v1",
		"policy selection sees only the public board configuration")
	assert_ne(String(_new_content["content_hash"]), String(_old_content["content_hash"]),
		"the revised training route has its own checkpoint/content identity")


func test_launcher_wrapper_mounts_the_new_bundle_and_keeps_its_menu_exit() -> void:
	if _new_content.is_empty():
		return
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	assert_eq(String(session.get("content_directory")), NEW_CONTENT_DIR,
		"the player-facing wrapper owns the revised route, not the old lab demo")
	var state: Dictionary = session.get("state")
	assert_eq(String(state.get("content_hash", "")), String(_new_content["content_hash"]))
	assert_eq(String(state.get("scenario_id", "")), SCENARIO_ID)
	assert_eq(state.get("board", {}).get("navigation_policy", ""), "best_path_v1")
	assert_eq(String(session.get("standalone_exit_scene_path")),
		"res://game/launch/jianghu_start.tscn")
	viewport.queue_free()
	await get_tree().process_frame


func test_v11_rejects_missing_or_unknown_navigation_policy_and_v9_rejects_new_key() -> void:
	if _new_content.is_empty():
		return
	var scenario: RtScenarioDef = _new_content["scenarios"].get(SCENARIO_ID) as RtScenarioDef
	assert_not_null(scenario)
	if scenario == null:
		return
	var unknown := scenario.to_dict()
	unknown["navigation_policy"] = "teleport"
	assert_null(ScenarioDef.from_dict(unknown, _new_content["rulesets"],
		_new_content["decks"]), "unknown path policies fail before a battle starts")
	assert_push_error("scenario.navigation_policy 不在允许集合内")
	var missing := scenario.to_dict()
	missing.erase("navigation_policy")
	assert_null(ScenarioDef.from_dict(missing, _new_content["rulesets"],
		_new_content["decks"]), "schema 11 keeps the explicit path policy")
	assert_push_error("缺少必填键 'navigation_policy'")
	var old_schema := scenario.to_dict()
	old_schema["schema_version"] = 9
	assert_null(ScenarioDef.from_dict(old_schema, _new_content["rulesets"],
		_new_content["decks"]), "older scenario schemas do not silently accept the new policy")
	assert_push_error("未知键 'navigation_policy'")


func test_opted_in_policy_detours_around_wall_body_and_reservation() -> void:
	if _new_content.is_empty() or _old_content.is_empty():
		return
	var current: Dictionary = _stalled_observation(_new_content)
	var original: Dictionary = _stalled_observation(_old_content)
	if current.is_empty() or original.is_empty():
		return
	assert_eq(current["board"]["terrain"], original["board"]["terrain"],
		"the route keeps the same 8x7 arena and pillar positions")
	assert_eq(current["board"].get("navigation_policy", ""), "best_path_v1")
	assert_false(original["board"].has("navigation_policy"),
		"the original content remains on its old policy branch")
	var first: Dictionary = PolicyRules._choose_action(current, "hero", "auto")
	var repeated: Dictionary = PolicyRules._choose_action(current, "hero", "auto")
	assert_eq(first, repeated, "equal public observations choose the same detour")
	assert_eq(first.get("kind", ""), "move")
	assert_eq([first.get("x", -1), first.get("y", -1)], [2, 4],
		"the reachable route steps south when the wall, body and reservation block direct moves")
	assert_eq(first.get("target_id", ""), "archer")
	assert_eq(PolicyRules._choose_action(original, "hero", "auto"), {},
		"the original unweighted C02 board still follows its frozen greedy behavior")


func test_opted_in_policy_waits_for_a_moving_diagonal_target() -> void:
	if _new_content.is_empty():
		return
	var observation: Dictionary = _stalled_observation(_new_content)
	if observation.is_empty():
		return
	for actor_value in observation["actors"]:
		var actor: Dictionary = actor_value
		if String(actor["actor_id"]) == "archer":
			actor["is_moving"] = true
			break
	assert_eq(PolicyRules._choose_action(observation, "hero", "auto"), {},
		"the opt-in policy waits one evaluation window for the target's committed step")
	for actor_value in observation["actors"]:
		var actor: Dictionary = actor_value
		if String(actor["actor_id"]) == "archer":
			actor["is_moving"] = false
			break
	assert_eq(PolicyRules._choose_action(observation, "hero", "auto").get("kind", ""), "move",
		"the same actor resumes the deterministic detour after the target stops")


func test_original_group_bundle_remains_loadable_without_navigation_metadata() -> void:
	if _old_content.is_empty():
		return
	assert_true(_old_content["scenarios"].has("rt.scenario.rt10_2v3"),
		"the original C01 scenario remains in its established bundle")
	var scenario: RtScenarioDef = _old_content["scenarios"].get(SCENARIO_ID) as RtScenarioDef
	assert_not_null(scenario)
	if scenario == null:
		return
	assert_eq(scenario.schema_version, ScenarioDef.LEGACY_SCHEMA_VERSION)
	assert_false(scenario.to_dict().has("navigation_policy"))
	var state_value: Variant = BattleFactory.begin(_old_content, SCENARIO_ID,
		"rt.battle.c02_original_policy", 1701)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) == TYPE_DICTIONARY:
		assert_false((state_value as Dictionary)["board"].has("navigation_policy"))


func test_old_and_new_checkpoints_restore_only_against_their_own_content() -> void:
	if _old_content.is_empty() or _new_content.is_empty():
		return
	for content in [_old_content, _new_content]:
		var state: Dictionary = BattleFactory.begin(content, SCENARIO_ID,
			"rt.battle.c02_navigation_checkpoint", 1701)
		var captured: Dictionary = SnapshotCodec.capture_checkpoint(state)
		assert_true(bool(captured.get("ok", false)))
		if not bool(captured.get("ok", false)):
			return
		var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
		assert_false(encoded.is_empty())
		var restored: Dictionary = SnapshotCodec.decode_checkpoint(encoded, content)
		assert_true(bool(restored.get("ok", false)), str(restored.get("diagnostic", "")))
		if not bool(restored.get("ok", false)):
			return
		assert_eq(StateHash.of(restored["state"]), StateHash.of(state))
		var other: Dictionary = _new_content if content == _old_content else _old_content
		assert_false(bool(SnapshotCodec.decode_checkpoint(encoded, other).get("ok", false)),
			"the revised route cannot silently resume against the old bundle or vice versa")


func test_auto_with_companion_focus_reaches_a_drained_win() -> void:
	if _new_content.is_empty():
		return
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var state: Dictionary = session.get("state")
	assert_eq(String(state.get("phase", "")), "action")
	while int(state.get("combat_tick", -1)) < 6:
		session.call("_advance_tick")
		state = session.get("state")
	var orders := session.get_node_or_null("%PartyOrders")
	assert_not_null(orders)
	if orders == null:
		viewport.queue_free()
		return
	var order_picker := orders.get_node_or_null("%OrderPicker") as OptionButton
	var target_picker := orders.get_node_or_null("%TargetPicker") as OptionButton
	var issue_button := orders.get_node_or_null("%IssueButton") as Button
	assert_not_null(order_picker)
	assert_not_null(target_picker)
	assert_not_null(issue_button)
	if order_picker == null or target_picker == null or issue_button == null:
		viewport.queue_free()
		return
	order_picker.select(2)
	order_picker.item_selected.emit(2)
	for index in target_picker.item_count:
		if String(target_picker.get_item_metadata(index)) == "blade":
			target_picker.select(index)
			issue_button.pressed.emit()
			break
	state = session.get("state")
	assert_eq(String(state["actors"]["companion"].get("party_order_kind", "")), "focus_target")
	assert_eq(String(state["actors"]["companion"].get("party_order_target_id", "")), "blade")
	var limit := 3000
	while int(state.get("combat_tick", 0)) < limit \
			and not bool(session.call("_is_terminal_drained", state)):
		session.call("_advance_tick")
		state = session.get("state")
	assert_true(bool(session.call("_is_terminal_drained", state)),
		"auto plus Focus must finish after pathing around the blocked lane")
	assert_eq(String(state.get("terminal_result", "")), "player_win")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")
	print("C02 auto+Focus navigation: result=%s drained_tick=%d" % [
		String(state.get("terminal_result", "")), int(state.get("combat_tick", -1))])
	viewport.queue_free()
	await get_tree().process_frame


func test_auto_without_orders_reaches_a_drained_win() -> void:
	if _new_content.is_empty():
		return
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = GROUP_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var state: Dictionary = session.get("state")
	assert_eq(String(state.get("phase", "")), "action")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")
	assert_eq(String(state["actors"]["companion"]["control_mode"]), "assist")
	while int(state.get("combat_tick", 0)) < 3000 \
			and not bool(session.call("_is_terminal_drained", state)):
		session.call("_advance_tick")
		state = session.get("state")
	assert_true(bool(session.call("_is_terminal_drained", state)),
		"auto hero and assist companion should finish without an explicit order")
	assert_eq(String(state.get("terminal_result", "")), "player_win")
	print("C02 auto without orders: result=%s drained_tick=%d" % [
		String(state.get("terminal_result", "")), int(state.get("combat_tick", -1))])
	viewport.queue_free()
	await get_tree().process_frame


func _stalled_observation(content: Dictionary) -> Dictionary:
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c02_navigation_detour", 1701)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = state_value
	var observation: Dictionary = ObservationRules.observe(state, "hero")
	for actor_value in observation["actors"]:
		var actor: Dictionary = actor_value
		match String(actor["actor_id"]):
			"hero":
				actor["cell_x"] = 2
				actor["cell_y"] = 3
			"companion":
				actor["cell_x"] = 1
				actor["cell_y"] = 4
				actor["is_moving"] = true
			"blade":
				actor["cell_x"] = 2
				actor["cell_y"] = 2
				actor["is_downed"] = true
			"archer":
				actor["cell_x"] = 3
				actor["cell_y"] = 2
			"netter":
				actor["is_downed"] = true
	observation["occupied_cells"] = ["1,4=companion", "2,2=blade",
		"2,3=hero", "3,2=archer"]
	observation["reserved_cells"] = ["1,3=companion"]
	observation["self_cards"]["prepared"] = []
	return observation
