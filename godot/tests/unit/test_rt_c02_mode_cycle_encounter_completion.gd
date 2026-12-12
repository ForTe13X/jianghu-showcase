extends GutTest
## C02: a real mixed-control 2v3 encounter reaches its reducer-owned result.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.c02_initial_auto"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const MAX_ACTIVE_TICKS := 6000


func test_auto_manual_assist_auto_cycle_finishes_the_same_encounter() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c02_mode_cycle_completion", 1701)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var battle_id := String(state["battle_id"])
	state = _commit_non_player_drafts(state)
	if state.is_empty():
		return
	assert_eq(String(state["phase"]), "action")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")

	var manual_step := BattleStep.step(state, [_command(state, "hero", "session", "set_mode",
		{"mode": "manual"}, "c02_mode_manual")])
	assert_true(bool(manual_step.get("ok", false)), str(manual_step.get("diagnostics", [])))
	if not bool(manual_step.get("ok", false)):
		return
	state = manual_step["state"]
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "manual")
	var manual_move := BattleStep.step(state, [_command(state, "hero", "manual", "move",
		{"cell": [2, 3]}, "c02_manual_move")])
	assert_true(bool(manual_move.get("ok", false)), str(manual_move.get("diagnostics", [])))
	if not bool(manual_move.get("ok", false)):
		return
	state = manual_move["state"]
	assert_true(bool(state["actors"]["hero"].get("is_moving", false)),
		"the manual mode window contributes a real movement command")

	for expected_mode in ["assist", "auto"]:
		var mode_step := BattleStep.step(state, [_command(state, "hero", "session", "set_mode",
			{"mode": expected_mode}, "c02_mode_%s" % expected_mode)])
		assert_true(bool(mode_step.get("ok", false)), str(mode_step.get("diagnostics", [])))
		if not bool(mode_step.get("ok", false)):
			return
		state = mode_step["state"]
		assert_eq(String(state["actors"]["hero"]["control_mode"]), expected_mode)
		assert_true(bool(state["actors"]["hero"].get("is_moving", false)),
			"mode takeover preserves the same committed movement")
		assert_eq(String(state["battle_id"]), battle_id,
			"control changes stay inside the original canonical battle")

	var simulated_ticks := int(state["combat_tick"])
	while String(state.get("terminal_result", "")).is_empty() and simulated_ticks < MAX_ACTIVE_TICKS:
		if String(state.get("phase", "")) == "draft":
			state = _commit_non_player_drafts(state)
			if state.is_empty():
				return
			continue
		var tick_result: Dictionary = BattleStep.step(state, [])
		assert_true(bool(tick_result.get("ok", false)), str(tick_result.get("diagnostics", [])))
		if not bool(tick_result.get("ok", false)):
			return
		state = tick_result["state"]
		simulated_ticks += 1

	assert_false(String(state.get("terminal_result", "")).is_empty(),
		"the same factory-loaded 2v3 should reach a reducer-owned result by tick %d (phase=%s)"
		% [MAX_ACTIVE_TICKS, String(state.get("phase", ""))])
	assert_eq(String(state["battle_id"]), battle_id)
	assert_eq(String(state["scenario_id"]), SCENARIO_ID)
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")
	print("C02 mixed-control completion: result=%s tick=%d party_hp=%d enemy_hp=%d" % [
		String(state["terminal_result"]), int(state["combat_tick"]),
		_sum_hp(state, "player"), _sum_hp(state, "enemy")])
	assert_eq(String(state["terminal_result"]), "player_win",
		"the deterministic mixed-control C02 route should win before the tick limit")


func _commit_non_player_drafts(state: Dictionary) -> Dictionary:
	if String(state.get("phase", "")) != "draft":
		return state
	var commands: Array[Dictionary] = []
	var pending: Array = state.get("draft_pending_actors", []).duplicate()
	pending.sort()
	for actor_id_value in pending:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if actor_id == "hero" and String(actor.get("control_mode", "manual")) != "auto":
			continue
		var candidates: Array = actor["deck_state"]["candidates"]
		var count := mini(3, candidates.size())
		commands.append(_command(state, actor_id,
			"npc" if String(actor["side"]) == "enemy" else "auto", "draft_commit",
			{"card_instance_ids": candidates.slice(0, count)}, "c02_draft_%s_%d" % [actor_id,
				int(state["combat_tick"])]))
	if commands.is_empty():
		return {}
	var result: Dictionary = BattleStep.step(state, commands)
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return {}
	assert_eq(String(result["state"].get("phase", "")), "action",
		"the same non-player draft policy used by the scene returns the fight to action")
	return result["state"]


func _sum_hp(state: Dictionary, side: String) -> int:
	var total := 0
	for actor_value in state.get("actors", {}).values():
		var actor: Dictionary = actor_value
		if String(actor.get("side", "")) == side:
			total += int(actor.get("stats", {}).get("hp", 0))
	return total


func _command(state: Dictionary, actor_id: String, source: String, kind: String,
		payload: Dictionary, request_id: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": source,
		"kind": kind, "payload": payload}
