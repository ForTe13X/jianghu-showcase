extends GutTest
## C01 order contrast: verify a real assist order changes the live 2v3 command trace.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")


func test_companion_focus_order_changes_the_actual_assist_policy_target() -> void:
	var uncontrolled := _first_companion_policy_target("")
	var focused := _first_companion_policy_target("blade")
	assert_eq(uncontrolled, "netter",
		"without an order the assist policy should initially pursue its nearest threat")
	assert_eq(focused, "blade",
		"the actual set_order command should redirect the companion's first delivered policy move")
	assert_ne(uncontrolled, focused,
		"the player's companion order must produce a materially different target decision")


func test_same_seed_focus_and_withdraw_change_route_and_pressure_distribution() -> void:
	var focus_run := _simulate_ordered_pressure("focus_target")
	var retreat_run := _simulate_ordered_pressure("withdraw")
	assert_true(focus_run["ok"] and retreat_run["ok"], "both real C01 simulations must reach valid steps")
	assert_ne(focus_run["companion_route"], retreat_run["companion_route"],
		"focus and withdraw must produce different companion routes")
	assert_gt(int(focus_run["companion_damage_to_netter"]), 0,
		"a companion ordered to focus the netter should create pressure on that controller")
	assert_eq(int(retreat_run["companion_route"][0][0]), 0,
		"withdraw should start toward the explicitly chosen safe edge cell")
	assert_ne(focus_run["incoming_damage"], retreat_run["incoming_damage"],
		"the changed companion route should alter who absorbs enemy pressure")


func _first_companion_policy_target(focus_target_id: String) -> String:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return ""
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c01_order_%s" % ("focus" if not focus_target_id.is_empty() else "nearest"), 37)
	assert_true(typeof(state) == TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return ""
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY:
		return ""
	if not focus_target_id.is_empty():
		var order_command := _command(state, "companion", 0, "set_order", {
			"order": "focus_target", "target_id": focus_target_id}, "manual")
		var order_step: Dictionary = BattleStep.step(state, [order_command])
		assert_true(order_step.get("ok", false), "C01 battle should accept a valid assist focus order")
		if not order_step.get("ok", false):
			return ""
		state = order_step["state"]
	for index in 3:
		var target_id := String(state["actors"]["companion"].get("policy_pending_target_id", ""))
		if not target_id.is_empty():
			return target_id
		var result: Dictionary = BattleStep.step(state, [])
		assert_true(result.get("ok", false), "the C01 step should evaluate the companion policy")
		if not result.get("ok", false):
			return ""
		state = result["state"]
	return String(state["actors"]["companion"].get("policy_pending_target_id", ""))


func _simulate_ordered_pressure(order_kind: String) -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		return {"ok": false}
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c01_pressure_same_seed", 811)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false}
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false}
	var order_payload := {"order": order_kind}
	if order_kind == "focus_target":
		order_payload["target_id"] = "netter"
	else:
		order_payload["cell"] = [0, 5]
	var order_result: Dictionary = BattleStep.step(state, [
		_command(state, "companion", 0, "set_order", order_payload, "manual")])
	if not order_result.get("ok", false):
		return {"ok": false}
	state = order_result["state"]
	var route: Array = []
	var incoming_damage := {"hero": 0, "companion": 0}
	var netter_damage := 0
	for index in 240:
		if not String(state.get("terminal_result", "")).is_empty():
			break
		var result: Dictionary = BattleStep.step(state, [])
		if not result.get("ok", false):
			return {"ok": false}
		state = result["state"]
		for event: Dictionary in result.get("events", []):
			var actor_id := String(event.get("actor_id", ""))
			if event.get("kind") == "move_started" and actor_id == "companion":
				route.append(event.get("to", []).duplicate())
			if event.get("kind") in ["hit", "blocked"]:
				var attacker_id := String(event.get("attacker_id", ""))
				var target_id := String(event.get("target_id", ""))
				if attacker_id == "companion" and target_id == "netter":
					netter_damage += int(event.get("damage", 0))
				if attacker_id in ["blade", "archer", "netter"] and incoming_damage.has(target_id):
					incoming_damage[target_id] += int(event.get("damage", 0))
	return {"ok": true, "companion_route": route,
		"companion_damage_to_netter": netter_damage, "incoming_damage": incoming_damage,
		"terminal_result": String(state.get("terminal_result", ""))}


func _commit_opening_drafts(state: Dictionary) -> Variant:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count: int = mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append(_command(state, actor_id, 0, "draft_commit", {
			"card_instance_ids": candidates.slice(0, count)}, "session"))
	var result: Dictionary = BattleStep.step(state, commands)
	assert_true(result.get("ok", false), "opening drafts should commit through the battle step")
	assert_eq(String(result.get("state", {}).get("phase", "")), "action")
	return result.get("state", {})


func _command(state: Dictionary, actor_id: String, tick: int, kind: String,
		payload: Dictionary, source: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": tick,
		"seq": int(state.get("actors", {}).get(actor_id, {}).get("last_command_seq", -1)) + 1,
		"request_id": "c01_%s_%s" % [actor_id, kind],
		"actor_id": actor_id, "source": source, "kind": kind, "payload": payload}
