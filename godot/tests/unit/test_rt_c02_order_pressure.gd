extends GutTest
## The launcher C02 content gives Focus and Withdraw distinct spatial consequences.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c02_group_training_v2"
const SCENARIO_ID := "rt.scenario.c02_initial_auto"
const BATTLE_ID := "rt.battle.c02_order_pressure_same_seed"
const SEED := 1713
const END_TICK := 300
const WITHDRAW_CELL := [0, 5]
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_same_seed_focus_and_withdraw_change_companion_route_and_pressure() -> void:
	var wrapper: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	assert_not_null(wrapper)
	if wrapper == null:
		return
	assert_eq(wrapper.content_directory, CONTENT_DIR)
	assert_eq(wrapper.preview_seed, SEED)
	wrapper.free()
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var focus_opening := _opening_state(content)
	var withdraw_opening := _opening_state(content)
	if focus_opening.is_empty() or withdraw_opening.is_empty():
		return
	assert_eq(StateHash.of(focus_opening), StateHash.of(withdraw_opening),
		"both policies begin from the same C02 content, seed, actor state and cards")
	var focus := _run_order(focus_opening, "focus_target")
	var withdraw := _run_order(withdraw_opening, "withdraw")
	assert_true(bool(focus.get("ok", false)) and bool(withdraw.get("ok", false)),
		"both order traces must stay reducer-valid")
	if not bool(focus.get("ok", false)) or not bool(withdraw.get("ok", false)):
		return
	print("C02 order pressure: focus=%s withdraw=%s" % [str(focus), str(withdraw)])
	assert_eq(focus["order_kind"], "focus_target")
	assert_eq(focus["order_target_id"], "blade")
	assert_eq(withdraw["order_kind"], "withdraw")
	assert_eq(withdraw["order_cell"], WITHDRAW_CELL)
	assert_false(focus["companion_route"].is_empty())
	assert_false(withdraw["companion_route"].is_empty())
	assert_ne(focus["companion_route"], withdraw["companion_route"],
		"the real C02 companion takes different paths under the two orders")
	assert_eq(withdraw["companion_route"][0], WITHDRAW_CELL,
		"Withdraw begins toward the chosen walkable edge cell")
	assert_gt(int(focus["companion_damage_to_blade"]), 0,
		"Focus lets the companion put actual damage on the blade fighter")
	assert_eq(int(withdraw["companion_damage_to_blade"]), 0,
		"Withdraw spends this window reaching and holding its retreat cell")
	assert_ne(focus["incoming_damage"], withdraw["incoming_damage"],
		"different routes redistribute actual enemy pressure across hero and companion")


func _opening_state(content: Dictionary) -> Dictionary:
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, SEED)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = state_value
	assert_eq(int(state.get("world_seed", -1)), SEED)
	assert_eq(String(state.get("phase", "")), "draft")
	var pending: Array = state.get("draft_pending_actors", []).duplicate()
	pending.sort()
	var commands: Array[Dictionary] = []
	for actor_id_value in pending:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append(_command(state, actor_id,
			"npc" if String(actor["side"]) == "enemy" else "auto", "draft_commit",
			{"card_instance_ids": candidates.slice(0, count)},
			"c02_order_pressure_draft_%s" % actor_id))
	var result: Dictionary = BattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return {}
	state = result["state"]
	assert_eq(String(state.get("phase", "")), "action")
	return state


func _run_order(opening: Dictionary, order_kind: String) -> Dictionary:
	var state := opening
	var payload := {"order": order_kind}
	if order_kind == "focus_target":
		payload["target_id"] = "blade"
	else:
		payload["cell"] = WITHDRAW_CELL.duplicate()
	var order_result: Dictionary = BattleStep.step(state, [_command(state, "companion",
		"manual", "set_order", payload, "c02_order_pressure_%s" % order_kind)])
	if not bool(order_result.get("ok", false)):
		return {"ok": false, "diagnostic": str(order_result.get("diagnostics", []))}
	state = order_result["state"]
	var companion: Dictionary = state["actors"]["companion"]
	var route: Array = []
	var incoming_damage := {"hero": 0, "companion": 0}
	var companion_damage_to_blade := 0
	while int(state["combat_tick"]) < END_TICK \
			and String(state.get("terminal_result", "")).is_empty():
		var tick_result: Dictionary = BattleStep.step(state, [])
		if not bool(tick_result.get("ok", false)):
			return {"ok": false, "diagnostic": str(tick_result.get("diagnostics", []))}
		state = tick_result["state"]
		for event_value: Variant in tick_result.get("events", []):
			var event: Dictionary = event_value
			var actor_id := String(event.get("actor_id", ""))
			if String(event.get("kind", "")) == "move_started" and actor_id == "companion":
				route.append((event.get("to", []) as Array).duplicate())
			if String(event.get("kind", "")) in ["hit", "blocked"]:
				var attacker_id := String(event.get("attacker_id", ""))
				var target_id := String(event.get("target_id", ""))
				if attacker_id == "companion" and target_id == "blade":
					companion_damage_to_blade += int(event.get("damage", 0))
				if attacker_id in ["blade", "archer", "netter"] \
						and incoming_damage.has(target_id):
					incoming_damage[target_id] += int(event.get("damage", 0))
	companion = state["actors"]["companion"]
	return {"ok": true, "tick": int(state["combat_tick"]),
		"order_kind": String(companion["party_order_kind"]),
		"order_target_id": String(companion["party_order_target_id"]),
		"order_cell": [int(companion["party_order_cell_x"]),
			int(companion["party_order_cell_y"])],
		"companion_route": route, "incoming_damage": incoming_damage,
		"companion_damage_to_blade": companion_damage_to_blade,
		"companion_cell": [int(companion["cell_x"]), int(companion["cell_y"])],
		"terminal_result": String(state.get("terminal_result", ""))}


func _command(state: Dictionary, actor_id: String, source: String, kind: String,
		payload: Dictionary, request_id: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": source,
		"kind": kind, "payload": payload}
