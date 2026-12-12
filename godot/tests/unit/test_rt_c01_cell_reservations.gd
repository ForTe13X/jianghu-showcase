extends GutTest
## AC-37: contested destinations and exit occupancy stay unique through RtBattleStep.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")


func test_contested_exit_is_stable_and_reusable_after_escape() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c01_contested_exit", 193)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY:
		return
	state["objective"] = "escape"
	state["escape_cells"] = [[2, 4]]
	_quiet_enemies(state)
	_place_actor(state, "hero", [1, 4])
	_place_actor(state, "companion", [3, 4])

	var hero_command := _move_command(state, "hero", 0, [2, 4])
	var companion_command := _move_command(state, "companion", 0, [2, 4])
	var forward: Dictionary = BattleStep.step(state, [hero_command, companion_command])
	var reversed: Dictionary = BattleStep.step(state, [companion_command, hero_command])
	assert_true(forward.get("ok", false), "the real RT step should resolve both cell claims")
	assert_true(reversed.get("ok", false), "reversing input order should still resolve the claims")
	if not forward.get("ok", false) or not reversed.get("ok", false):
		return
	assert_eq(forward["state"], reversed["state"],
		"same-tick movement arbitration must not depend on command array order")
	state = forward["state"]
	assert_true(bool(state["actors"]["companion"]["is_moving"]),
		"equal wait age is resolved by stable actor ID")
	assert_false(bool(state["actors"]["hero"]["is_moving"]),
		"only one actor may reserve the contested destination")
	assert_eq(state["move_reservations"], ["2,4=companion"])
	assert_true(bool(state["actors"]["hero"]["has_move_intent"]),
		"the losing actor keeps its request while the winner crosses the cell")
	_assert_unique_cells(state)

	var occupied_diagnostic := false
	var escaped_tick := -1
	for index in 110:
		if bool(state["actors"]["companion"]["is_escaped"]):
			escaped_tick = int(state["combat_tick"])
			break
		var result: Dictionary = BattleStep.step(state, [])
		assert_true(result.get("ok", false), "the escape cell should remain valid during congestion")
		if not result.get("ok", false):
			return
		state = result["state"]
		occupied_diagnostic = occupied_diagnostic or result["diagnostics"].has(
			"destination occupied for hero")
		_assert_unique_cells(state)
	assert_true(bool(state["actors"]["companion"]["is_escaped"]),
		"the first claimant should finish escaping through the contested cell")
	assert_true(occupied_diagnostic,
		"the waiting actor should receive a concrete occupied-cell diagnostic when the winner arrives")
	assert_true(escaped_tick >= 0)
	assert_eq(GridRules.occupant_at(state["occupancy"], [2, 4]), "",
		"escape removes the actor's old occupancy")
	assert_eq(state["move_reservations"], [], "escape leaves no ghost reservation")

	var retry: Dictionary = BattleStep.step(state, [
		_move_command(state, "hero", int(state["combat_tick"]), [2, 4])])
	assert_true(retry.get("ok", false), "the second actor can retry once the exit clears")
	if retry.get("ok", false):
		state = retry["state"]
		assert_true(bool(state["actors"]["hero"]["is_moving"]),
			"a cleared exit can be reserved by the waiting party member")
		assert_eq(state["move_reservations"], ["2,4=hero"])
		_assert_unique_cells(state)
		var checkpoint := SnapshotCodec.capture_checkpoint(state)
		assert_true(bool(checkpoint.get("ok", false)),
			"the checkpoint codec should accept the resulting occupancy and reservation ledger")


func test_assist_follow_advances_through_a_one_cell_corridor() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c01_corridor_follow", 197)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	state = _commit_opening_drafts(state)
	if typeof(state) != TYPE_DICTIONARY:
		return
	state["objective"] = "escape"
	state["escape_cells"] = [[7, 3]]
	var terrain: Array[String] = []
	for y in int(state["board"]["height"]):
		terrain.append("........" if y == 3 else "########")
	state["board"]["terrain"] = terrain
	_quiet_enemies(state)
	_place_actor(state, "hero", [2, 3])
	_place_actor(state, "companion", [1, 3])

	var tick := int(state["combat_tick"])
	var begin_commands := [
		_move_command(state, "hero", tick, [3, 3]),
		{"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": tick,
			"seq": int(state["actors"]["companion"]["last_command_seq"]) + 1,
			"request_id": "c01_corridor_follow", "actor_id": "companion", "source": "manual",
			"kind": "set_order", "payload": {"order": "follow", "target_id": "hero"}},
	]
	var begin: Dictionary = BattleStep.step(state, begin_commands)
	assert_true(begin.get("ok", false), "follow and lead movement should enter through RtBattleStep")
	if not begin.get("ok", false):
		return
	state = begin["state"]
	var companion_moves := 0
	for index in 100:
		if int(state["actors"]["hero"]["cell_x"]) >= 6:
			break
		var commands: Array[Dictionary] = []
		var hero: Dictionary = state["actors"]["hero"]
		if not bool(hero["is_moving"]) and int(hero["cell_x"]) < 6:
			commands.append(_move_command(state, "hero", int(state["combat_tick"]),
				[int(hero["cell_x"]) + 1, 3]))
		var result: Dictionary = BattleStep.step(state, commands)
		assert_true(result.get("ok", false), "the party should keep progressing through the corridor")
		if not result.get("ok", false):
			return
		state = result["state"]
		for event: Dictionary in result.get("events", []):
			if String(event.get("kind", "")) == "move_started" \
					and String(event.get("actor_id", "")) == "companion":
				companion_moves += 1
		_assert_unique_cells(state)
	assert_gt(companion_moves, 0,
		"the assist companion should resume along the corridor after the lead vacates cells")
	assert_eq(state["board"]["terrain"].size(), 7)
	assert_eq(state["occupancy"].size(), 2,
		"the two living party members retain separate occupied cells")


func _commit_opening_drafts(state: Dictionary) -> Variant:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var count: int = mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": 0, "seq": 0, "request_id": "c01_cell_draft_%s" % actor_id,
			"actor_id": actor_id, "source": "session", "kind": "draft_commit",
			"payload": {"card_instance_ids": candidates.slice(0, count)}})
	var result: Dictionary = BattleStep.step(state, commands)
	assert_true(result.get("ok", false), "opening drafts should be accepted through RtBattleStep")
	assert_eq(String(result.get("state", {}).get("phase", "")), "action")
	return result.get("state", {})


func _quiet_enemies(state: Dictionary) -> void:
	for actor_id in state["actors"].keys():
		var actor: Dictionary = state["actors"][actor_id]
		if String(actor["side"]) == "player":
			continue
		state["occupancy"].erase(GridRules.occupancy_entry(
			[int(actor["cell_x"]), int(actor["cell_y"])], String(actor_id)))
		actor["is_downed"] = true
		actor["downed_tick"] = 0
		actor["stats"]["hp"] = 0
		actor["action_phase"] = "downed"


func _place_actor(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase(GridRules.occupancy_entry(
		[int(actor["cell_x"]), int(actor["cell_y"])], actor_id))
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
	state["occupancy"].append(GridRules.occupancy_entry(cell, actor_id))
	state["occupancy"].sort()


func _move_command(state: Dictionary, actor_id: String, tick: int, cell: Array) -> Dictionary:
	return {"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": tick,
		"seq": int(state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": "c01_cell_%s_%d" % [actor_id, tick], "actor_id": actor_id,
		"source": "manual", "kind": "move", "payload": {"cell": cell}}


func _assert_unique_cells(state: Dictionary) -> void:
	var occupied_cells: Dictionary = {}
	for entry in state["occupancy"]:
		var key := String(entry).get_slice("=", 0)
		assert_false(occupied_cells.has(key), "two actors may not occupy %s" % key)
		occupied_cells[key] = true
	var reserved_cells: Dictionary = {}
	for entry in state["move_reservations"]:
		var key := String(entry).get_slice("=", 0)
		assert_false(reserved_cells.has(key), "two actors may not reserve %s" % key)
		assert_false(occupied_cells.has(key), "an occupied cell cannot also be reserved: %s" % key)
		reserved_cells[key] = true
