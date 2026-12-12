extends GutTest
## Synthetic flat projection fixtures are labelled separately from the actual
## source-materialized/Step-accepted trace. No Main, input, visual or feel claim.
const Cues = preload("res://game/battle/bamboo_battle_cues.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Hash = preload("res://core/state_hash.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Field = preload("res://game/world/bamboo_field_source.gd")
const Visit = preload("res://game/world/bamboo_field_visit.gd")
const Tx = preload("res://game/battle/bamboo_transaction.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
var _opening: Dictionary = {}


func before_all() -> void:
	var context := Field.compile()
	assert_not_null(context)
	if context == null: return
	var rich := World.plan_upgrade_rich_build(World.new_hex_game(91), Gear.load_v2())
	assert_true(rich.get("ok", false), str(rich.get("diagnostic")))
	if not rich.get("ok", false): return
	var placed: Dictionary = Reducer.apply(rich["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Field.TILE_ID,
		"source_system": "test", "reason": "disclosed_source_locality_for_cue_trace"})])
	var entered := World.plan_set_bamboo_field_visit(placed, context, Visit.create(context, "spawn"))
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	if not entered.get("ok", false): return
	var begun := Tx.begin(entered["candidate_state"])
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	var prepared := Tx.prepare(begun["candidate_state"])
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if prepared.get("ok", false): _opening = prepared["state"]


func test_single_melee_tracks_only_locked_live_opponent_and_never_invents_wall_los() -> void:
	var state := _flat()
	state["actors"]["enemy"]["cell_x"] = 4
	state["actors"]["player"]["action_range"] = 3
	state["board"]["terrain"][2] = "...#..."
	state["selected_target_id"] = "ally" # Local selection is not attack authority.
	assert_eq(Cues.melee_cells(state, "player"), [Vector2i(4, 2)])
	state["actors"]["player"]["action_target_id"] = "ally"
	assert_eq(Cues.melee_cells(state, "player"), [])
	state["actors"]["player"]["action_target_id"] = "enemy"
	for property: String in ["is_downed", "is_escaped"]:
		state["actors"]["enemy"][property] = true
		assert_eq(Cues.melee_cells(state, "player"), [])
		state["actors"]["enemy"][property] = false
	state["actors"]["enemy"]["cell_y"] = 3
	assert_eq(Cues.melee_cells(state, "player"), [], "no diagonal or retargeted area")
	state["actors"]["enemy"]["cell_y"] = 2
	state["actors"]["player"]["action_facing_x"] = -1
	assert_eq(Cues.melee_cells(state, "player"), [])


func test_adjacent_all_is_four_walkable_neighbors_even_with_long_range() -> void:
	var state := _flat()
	state["actors"]["player"]["action_shape"] = "adjacent_all"
	state["actors"]["player"]["action_range"] = 6
	assert_eq(Cues.melee_cells(state, "player"), [Vector2i(2, 1), Vector2i(3, 2), Vector2i(2, 3), Vector2i(1, 2)])
	state["board"]["terrain"][1] = "..#...."
	assert_eq(Cues.melee_cells(state, "player"), [Vector2i(3, 2), Vector2i(2, 3), Vector2i(1, 2)])
	state["actors"]["player"]["action_phase"] = "active"
	assert_eq(Cues.melee_cells(state, "player").size(), 3)


func test_committed_shot_ray_passes_ally_stops_wall_or_opposing_even_downed_occupancy() -> void:
	var state := _flat()
	state["actors"]["player"]["action_shape"] = "line_projectile"
	state["actors"]["player"]["action_range"] = 5
	state["actors"]["ally"]["cell_x"] = 3
	state["actors"]["enemy"]["cell_x"] = 5
	state["occupancy"] = [Grid.occupancy_entry([2, 2], "player"), Grid.occupancy_entry([3, 2], "ally"), Grid.occupancy_entry([5, 2], "enemy")]
	var ray := Cues.windup_segments(state, "player")
	assert_eq(ray.size(), 3)
	assert_eq(ray[0]["target_id"], "")
	assert_eq(ray.back()["target_id"], "enemy")
	assert_eq(ray.back()["to"], Vector2(5, 2))
	state["actors"]["enemy"]["is_downed"] = true
	assert_eq(Cues.windup_segments(state, "player"), ray, "occupying downed enemy still consumes actual flat shot")
	state["board"]["terrain"][2] = "....#.."
	ray = Cues.windup_segments(state, "player")
	assert_eq(ray.size(), 2)
	assert_eq(ray.back()["to"], Vector2(3.5, 2))
	assert_true(ray.back()["blocked"])
	assert_eq(ray.back()["target_id"], "")
	state["actors"]["player"]["action_phase"] = "active"
	assert_eq(Cues.windup_segments(state, "player"), [], "released shot is read from ledger, not retained startup ray")


func test_synthetic_flat_record_interpolation_wall_cap_and_terminal_drain_ignore_owner_state() -> void:
	var state := _flat()
	state["combat_tick"] = 103
	state["projectiles"] = ["p1|player|player|2|2|1|0|104|3|7|4|2|1"]
	var rows := Cues.projectiles(state)
	assert_eq(rows.size(), 1)
	assert_eq(rows[0]["projectile_id"], "p1")
	assert_eq(rows[0]["cell"], Vector2(2.75, 2))
	assert_eq(rows[0]["progress"], 0.75)
	state["board"]["terrain"][2] = "...#..."
	assert_eq(Cues.projectiles(state)[0]["cell"], Vector2(2.5, 2))
	assert_true(Cues.projectiles(state)[0]["blocked"])
	state["terminal_result"] = "player_win"
	state["actors"]["player"]["is_downed"] = true
	state["actors"]["player"]["action_phase"] = "hard_cc"
	assert_eq(Cues.projectiles(state).size(), 1, "only actual ledger removal ends released shot, including drain")
	state["projectiles"] = []
	assert_eq(Cues.projectiles(state), [])


func test_phase_progress_and_exact_counter_interval_do_not_claim_counter_success() -> void:
	var state := _flat()
	for tick: int in [107, 108, 111, 112]:
		state["combat_tick"] = tick
		var facts := Cues.phase(state, "player")
		assert_eq(facts["counter_window"], tick >= 108 and tick < 112)
		assert_eq(facts["text"], "破招窗" if tick >= 108 and tick < 112 else "起手")
		assert_almost_eq(facts["progress"], float(tick - 100) / 20.0, 0.00001)
	state["combat_tick"] = 109
	state["actors"]["player"]["action_can_counter"] = false
	assert_false(Cues.phase(state, "player")["counter_window"], "window alone cannot claim counter capability")
	assert_eq(Cues.phase(state, "player")["text"], "起手")
	state["actors"]["player"]["action_phase"] = "active"; state["combat_tick"] = 122
	assert_eq(Cues.phase(state, "player")["text"], "出招")
	assert_eq(Cues.phase(state, "player")["progress"], 0.5)
	state["actors"]["player"]["action_phase"] = "recovery"; state["combat_tick"] = 128
	assert_eq(Cues.phase(state, "player")["text"], "收势")
	assert_eq(Cues.phase(state, "player")["progress"], 0.5)
	state["actors"]["player"].merge({"action_phase": "hard_cc", "action_id": "", "hard_cc_until_tick": 140}, true)
	var facts := Cues.phase(state, "player")
	assert_eq(facts["text"], "受制")
	assert_false(facts["has_progress"], "no invented start/duration for hard control")
	state["combat_tick"] = 140
	assert_false(Cues.phase(state, "player")["visible"], "hard control expiry is half open")


func test_queued_or_terminal_or_non_action_state_never_becomes_committed_action_ink() -> void:
	for property: String in ["phase", "terminal_result", "is_downed", "is_escaped", "action_id"]:
		var state := _flat()
		match property:
			"phase": state["phase"] = "draft"
			"terminal_result": state["terminal_result"] = "player_win"
			"is_downed", "is_escaped": state["actors"]["player"][property] = true
			"action_id": state["actors"]["player"][property] = ""
		assert_false(Cues.phase(state, "player")["visible"], property)
		assert_eq(Cues.melee_cells(state, "player"), [], property)
		state["actors"]["player"]["action_shape"] = "line_projectile"
		assert_eq(Cues.windup_segments(state, "player"), [], property)
	var state := _flat()
	state["combat_tick"] = -1
	assert_false(Cues.phase(state, "player")["visible"])
	assert_eq(Cues.melee_cells(state, "player"), [])
	state["combat_tick"] = 100
	state["projectiles"] = ["not_a_record", "p|player|player|2.0|2|1|0|104|3|7|4|2|1", "p|player|player|2|2|1|1|104|3|7|4|2|1"]
	assert_eq(Cues.projectiles(state), [])


func test_projection_functions_do_not_mutate_any_dictionary_or_ledger() -> void:
	var state := _flat()
	state["projectiles"] = ["p|player|player|2|2|1|0|104|3|7|4|2|1"]
	var before := Hash.of(state)
	Cues.melee_cells(state, "player"); Cues.windup_segments(state, "player")
	Cues.projectiles(state); Cues.phase(state, "player")
	assert_eq(Hash.of(state), before)


func test_actual_source_kernel_trace_produces_flat_windup_melee_and_released_shot_facts() -> void:
	assert_false(_opening.is_empty(), "actual source fixture must initialize")
	if _opening.is_empty(): return
	var state := _opening.duplicate(true)
	var saw_windup := false; var saw_melee := false; var saw_shot := false
	var accepted_actions: Dictionary = {}; var emitted_shots: Dictionary = {}
	var observed_shots: Dictionary = {}; var saw_shot_end := false
	var saw_draft_close := false
	for _index in 1800:
		var commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			for id: String in state["draft_pending_actors"]:
				var offered: Array = state["actors"][id]["deck_state"]["candidates"]
				var selected := offered.slice(0, mini(3, offered.size()))
				if id == "player":
					# Deliberately choose an actually offered projectile first. Keep
					# the hero manual/stationary so this projection fixture does not
					# depend on two moving policies eventually making contact.
					for instance: String in offered:
						var skill_id: String = state["actors"][id]["deck_state"]["skill_by_instance"][instance]
						if state["skills"][skill_id]["shape"] == "line_projectile":
							selected = [instance]
							for other: String in offered:
								if other != instance and selected.size() < 3: selected.append(other)
							break
				commands.append(_command(state, id, "draft_commit", {"card_instance_ids": selected}))
		elif not saw_shot:
			var prepared: Array = state["actors"]["player"]["deck_state"]["prepared"]
			if not prepared.is_empty():
				var head: String = prepared[0]
				var skill_id: String = state["actors"]["player"]["deck_state"]["skill_by_instance"][head]
				if state["skills"][skill_id]["shape"] == "line_projectile":
					for target: String in ["netter", "thug"]:
						# Read public authorization only; apply no preview deltas.
						if Deck.start_prepared_deltas(state, "player", head, target, "cue_preview").get("ok", false):
							commands.append(_command(state, "player", "play_prepared", {"card_instance_id": head, "target_id": target}))
							break
		var stepped := Step.step(state, commands)
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
		if not stepped.get("ok", false): return
		assert_eq(stepped.get("diagnostics", []), [], "ok alone must not hide rejected commands")
		state = stepped["state"]
		var ended_shots: Array[String] = []
		for event: Dictionary in stepped.get("events", []):
			if event.get("kind") == "draft_closed": saw_draft_close = true
			if event.get("kind") == "action_started": accepted_actions[event["action_id"]] = event["actor_id"]
			if event.get("kind") == "projectile_spawned": emitted_shots[event["projectile_id"]] = event["actor_id"]
			if event.get("kind") in ["projectile_contact", "projectile_expired"] and observed_shots.has(event["projectile_id"]):
				ended_shots.append(event["projectile_id"])
		var before := Hash.of(state)
		for id: String in state["actors"]:
			var actor: Dictionary = state["actors"][id]
			var facts := Cues.phase(state, id)
			if actor["action_phase"] == "windup" and facts["visible"]:
				saw_windup = true
				assert_eq(facts["phase"], "windup")
				assert_eq(accepted_actions.get(actor["action_id"]), id, "phase belongs to an accepted action_started event")
			if not Cues.melee_cells(state, id).is_empty():
				saw_melee = true
				assert_eq(accepted_actions.get(actor["action_id"]), id)
			if not Cues.windup_segments(state, id).is_empty():
				assert_eq(actor["action_shape"], "line_projectile")
		var shots := Cues.projectiles(state)
		var visible_shot_ids: Array[String] = []
		if not shots.is_empty():
			saw_shot = true
			assert_false(state["projectiles"].is_empty())
			assert_false(shots[0].has("z0"), "actual flat source has no fabricated height line")
			for shot: Dictionary in shots:
				visible_shot_ids.append(shot["projectile_id"])
				observed_shots[shot["projectile_id"]] = true
				assert_eq(emitted_shots.get(shot["projectile_id"]), shot["owner_id"], "released ledger row belongs to an accepted spawn event")
		for ended_id: String in ended_shots:
			assert_false(visible_shot_ids.has(ended_id), "accepted contact/expiry removes that exact released shot from presentation")
			saw_shot_end = true
		assert_eq(Hash.of(state), before, "accepted source/kernel state is unchanged by all cue queries")
		if saw_windup and saw_melee and saw_shot and saw_shot_end: break
	assert_true(saw_draft_close, "the actual offered draft was accepted")
	assert_gt(state["combat_tick"], 0, "accepted ACTION ticks really advanced")
	assert_true(saw_windup, "actual accepted Bamboo action, not a patched live action")
	assert_true(saw_melee, "actual accepted melee coverage")
	assert_true(saw_shot, "actual emitted flat projectile ledger")
	assert_true(saw_shot_end, "that observed real shot subsequently contacts/expires through accepted Step events")


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = state["actors"][id]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "bamboo_cue_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _flat() -> Dictionary:
	# Synthetic read-only projection fixture; not a saved or kernel-accepted trace.
	var hero := {"cell_x": 2, "cell_y": 2, "side": "player", "is_downed": false, "is_escaped": false,
		"action_phase": "windup", "action_id": "fixture_committed", "action_start_tick": 100,
		"action_windup_ticks": 20, "action_active_ticks": 4, "action_recovery_ticks": 8,
		"action_shape": "single_adjacent", "action_target_id": "enemy", "action_range": 3,
		"action_facing_x": 1, "action_facing_y": 0, "action_can_counter": true,
		"action_counter_window_start": 8, "action_counter_window_end": 12}
	return {"phase": "action", "terminal_result": "", "combat_tick": 100,
		"board": {"width": 7, "height": 5, "terrain": [".......", ".......", ".......", ".......", "......."]},
		"actors": {"player": hero, "enemy": {"cell_x": 3, "cell_y": 2, "side": "enemy", "is_downed": false, "is_escaped": false},
			"ally": {"cell_x": 1, "cell_y": 2, "side": "player", "is_downed": false, "is_escaped": false}},
		"occupancy": [Grid.occupancy_entry([2, 2], "player"), Grid.occupancy_entry([3, 2], "enemy"), Grid.occupancy_entry([1, 2], "ally")], "projectiles": []}
