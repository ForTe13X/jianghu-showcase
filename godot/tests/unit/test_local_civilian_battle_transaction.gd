extends GutTest

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Tx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const Source = preload("res://game/battle/local_civilian_source_v1.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol.gd")
const Catalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Arrivals = preload("res://tests/unit/support/civilian_source_test_world.gd")


func test_begin_allocates_one_existing_battle_seed_and_preserves_source_and_input() -> void:
	var world := Arrivals.world_at_resident_cell([48, 7])
	var before := StateHash.of(world)
	var planned := _begin(world)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if not planned.get("ok", false): return
	var candidate: Dictionary = planned["candidate_state"]
	assert_true(World.is_valid(candidate))
	assert_eq(StateHash.of(world), before)
	assert_eq(candidate[World.NEXT_ATTEMPT_SEQ_KEY], world[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	var seed: int = (rng.stream("battle") as RngStream).next_int(0, 2147483647)
	assert_eq(candidate[World.RNG_CURSORS_KEY], World.encode_rng_cursors(rng.snapshot_cursors()))
	assert_eq(candidate[World.ACTIVE_BATTLE_KEY]["seed"], seed)
	assert_eq(candidate["wanted"], world["wanted"])
	assert_eq(candidate["qinghe_town"], world["qinghe_town"])
	assert_true(Tx.prepare(candidate, QingheTownLayout.life_geometry())["ok"])
	assert_false(_begin(candidate).get("ok", true), "a second entry cannot allocate over the owner")


func test_opening_withdrawal_is_receipted_without_crime_battle_count_or_legacy_record() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var planned := Tx.settle(pending, QingheTownLayout.life_geometry(), true)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if not planned.get("ok", false): return
	var result: Dictionary = planned["candidate_state"]
	assert_true(result[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(result["wanted"], pending["wanted"])
	assert_eq(result["battles_fought"], pending["battles_fought"])
	assert_eq(result["record"], pending["record"])
	assert_eq(result[World.RNG_CURSORS_KEY], pending[World.RNG_CURSORS_KEY])
	assert_eq(planned["receipt"]["receipt_payload"]["result"], "withdrawal")
	var receipt: Dictionary = planned["receipt"]
	assert_true(Tx.lookup_receipt(result, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_false(Tx.lookup_receipt(result, receipt["battle_id"], receipt["attempt_seq"], "0".repeat(64))["ok"])


func test_genuine_optional_rng_cursor_absence_is_initialized_without_reseeding_a_live_attempt() -> void:
	var world := Arrivals.world_at_resident_cell([48, 7])
	world.erase(World.RNG_CURSORS_KEY)
	assert_true(World.is_valid(world))
	var planned := _begin(world)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if planned.get("ok", false):
		assert_true(planned["candidate_state"].has(World.RNG_CURSORS_KEY))
		assert_true(Tx.prepare(planned["candidate_state"], QingheTownLayout.life_geometry())["ok"])


func test_first_accepted_basic_start_commits_crime_once_before_hit_and_recovers() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var submission := _attack_submission(pending)
	var planned := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if not planned.get("ok", false): return
	var result: Dictionary = planned["candidate_state"]
	assert_eq(result["wanted"]["wanted_points"], pending["wanted"]["wanted_points"] + 30)
	assert_eq(result["wanted"]["crimes"].size(), pending["wanted"]["crimes"].size() + 1)
	assert_eq(result["world"]["tiles"]["tile.qinghe.town"]["law_heat"],
		mini(10000, int(pending["world"]["tiles"]["tile.qinghe.town"]["law_heat"]) + 800))
	assert_eq(submission["state"]["actors"]["resident"]["stats"]["hp"], 72, "offense is recorded at startup, before contact")
	assert_false(result[World.ACTIVE_BATTLE_KEY]["first_assault_commit"].is_empty())
	assert_true(Tx.prepare(result, QingheTownLayout.life_geometry())["ok"])
	assert_false(Tx.settle(result, QingheTownLayout.life_geometry(), true)["ok"], "post-offense cancellation is refused")
	var retry := Tx.checkpoint(result, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(retry.get("already_committed", false))
	assert_eq(retry.get("candidate_state"), result, "same submission cannot add another crime")
	var other: Dictionary = submission["segment"].duplicate(true)
	other["steps"][0]["diagnostics"].append("forged")
	assert_false(Tx.checkpoint(result, QingheTownLayout.life_geometry(), submission["payload"], other)["ok"])


func test_forged_start_event_cannot_authorize_crime_even_with_updated_transcript_hash() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var submission := _attack_submission(pending)
	var forged: Dictionary = submission["segment"].duplicate(true)
	var last: Dictionary = forged["steps"][-1]
	last["events"][0]["actor_id"] = "resident"
	last["event_hash"] = StateHash.of(last["events"])
	assert_false(Tx.checkpoint(pending, QingheTownLayout.life_geometry(), submission["payload"], forged)["ok"])
	assert_eq(pending["wanted"]["crimes"], [])


func test_unaccepted_attack_draft_and_guard_preserve_neutrality_and_law() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var prepared := Tx.prepare(pending, QingheTownLayout.life_geometry())
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands := _draft_commands(state, 0)
	var result := Step.step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	commands = [_command(state, 1, "basic_attack", {"target_id": "missing"})]
	result = Step.step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	commands = [_command(state, 2, "guard", {})]
	result = Step.step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	assert_eq(state["actors"]["resident"]["retaliation_started_tick"], -1)
	var planned := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), _payload(state), transcript)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if planned.get("ok", false):
		assert_eq(planned["candidate_state"]["wanted"], pending["wanted"])
		assert_true(planned["candidate_state"][World.ACTIVE_BATTLE_KEY]["first_assault_commit"].is_empty())


func test_recovery_refuses_unowned_law_or_source_mutation() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var submission := _attack_submission(pending)
	var planned := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if not planned.get("ok", false): return
	var tampered: Dictionary = planned["candidate_state"].duplicate(true)
	tampered["wanted"]["wanted_points"] += 1
	assert_false(Tx.prepare(tampered, QingheTownLayout.life_geometry())["ok"])
	tampered = planned["candidate_state"].duplicate(true)
	tampered["player"]["stats"]["attack"] += 1
	assert_false(Tx.prepare(tampered, QingheTownLayout.life_geometry())["ok"])
	var changed_geometry := QingheTownLayout.life_geometry()
	changed_geometry["planes"][0]["solid_cells"].append([1, 1])
	assert_false(Tx.prepare(planned["candidate_state"], changed_geometry)["ok"])


func test_self_hashed_neutral_opening_cannot_replace_the_source_factory() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var prepared := Tx.prepare(pending, QingheTownLayout.life_geometry())
	var forged: Dictionary = prepared["state"].duplicate(true)
	forged["actors"]["player"]["stats"]["hp"] -= 1
	pending["active_battle"]["checkpoint_payload"] = _payload(forged)
	assert_true(World.is_valid(pending), "structural save validity is not source admission")
	assert_false(Tx.prepare(pending, QingheTownLayout.life_geometry())["ok"])


func test_actual_drained_auto_terminal_settles_exact_resources_once_without_rewards() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var first := _attack_submission(pending)
	var accepted := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), first["payload"], first["segment"])
	assert_true(accepted.get("ok", false), str(accepted.get("diagnostic")))
	if not accepted.get("ok", false): return
	var world: Dictionary = accepted["candidate_state"]
	var state: Dictionary = first["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var seq := 2
	for index in range(4000):
		var commands: Array = []
		if state["phase"] == "draft":
			commands = _draft_commands(state, seq)
			seq += 1
		elif index == 0:
			commands = [_command(state, seq, "set_mode", {"mode": "auto"})]
			seq += 1
		var stepped := Step.step(state, commands)
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
		if not stepped.get("ok", false): return
		transcript = Codec.append_step(transcript, state, commands, stepped)["transcript"]
		state = stepped["state"]
		if not String(state["terminal_result"]).is_empty() and state["projectiles"].is_empty(): break
	assert_false(String(state["terminal_result"]).is_empty(), "actual source fight reaches a terminal within the bounded trace")
	if String(state["terminal_result"]).is_empty(): return
	var saved := Tx.checkpoint(world, QingheTownLayout.life_geometry(), _payload(state), transcript)
	assert_true(saved.get("ok", false), str(saved.get("diagnostic")))
	if not saved.get("ok", false): return
	world = saved["candidate_state"]
	var settled := Tx.settle(world, QingheTownLayout.life_geometry())
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var result: Dictionary = settled["candidate_state"]
	assert_eq(result["player"]["stats"]["hp"], state["actors"]["player"]["stats"]["hp"])
	assert_eq(result["player"]["current_qi"], state["actors"]["player"]["stats"]["qi"])
	assert_eq(result["battles_fought"], pending["battles_fought"] + 1)
	assert_eq(result["record"], pending["record"])
	assert_eq(result["next_seed"], pending["next_seed"])
	assert_eq(result["current_day"], pending["current_day"])
	assert_eq(result["inventory"], pending["inventory"])
	assert_eq(result["wanted"], world["wanted"], "settlement cannot recommit assault")
	assert_eq(result["qinghe_town"], pending["qinghe_town"], "NPC injury does not silently enter life state")
	var receipt: Dictionary = settled["receipt"]
	assert_true(Tx.lookup_receipt(result, receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])["found"])
	assert_false(Tx.settle(result, QingheTownLayout.life_geometry())["ok"], "cleared attempt cannot settle twice")


func test_all_eight_actual_residents_begin_and_withdraw_under_their_own_map_without_world_rewards() -> void:
	var world := World.new_hex_game(91)
	var geometry := QingheTownLayout.life_geometry()
	assert_eq(Protocol.SUPPORTED_RESIDENT_IDS, Catalog.NPC_IDS)
	for id: String in Catalog.NPC_IDS:
		var binding := _binding_for(world, id)
		assert_false(binding.is_empty(), id)
		if binding.is_empty(): continue
		var before := StateHash.of(world)
		var bookmark := _bookmark_for(binding)
		var planned := Tx.begin(world, geometry, binding, bookmark)
		assert_true(planned.get("ok", false), id + ": " + str(planned.get("diagnostic")))
		if not planned.get("ok", false): continue
		var pending: Dictionary = planned["candidate_state"]
		assert_eq(pending[World.ACTIVE_BATTLE_KEY]["participant_map"], {"player": "player", "resident": id})
		assert_true(Tx.prepare(pending, geometry).get("ok", false), id)
		var settled := Tx.settle(pending, geometry, true)
		assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
		if settled.get("ok", false):
			var result: Dictionary = settled["candidate_state"]
			assert_eq(result["wanted"], world["wanted"])
			assert_eq(result["battles_fought"], world["battles_fought"])
			assert_eq(result["record"], world["record"])
			assert_eq(result["next_seed"], world["next_seed"])
			assert_eq(result["current_day"], world["current_day"])
			assert_eq(result["qinghe_town"], world["qinghe_town"])
			assert_eq(settled["receipt"]["schema_version"], 5)
			assert_eq(settled["receipt"]["receipt_payload"]["return_context"], bookmark)
			assert_eq(settled["receipt"]["receipt_payload"]["resident"]["character_id"], id)
		assert_eq(StateHash.of(world), before, "each candidate is detached from the original world")


func test_actual_walk_to_reciprocal_door_settles_the_exact_physical_neighbor() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var submission := _escape_submission(pending)
	if submission.is_empty(): return
	var committed := Tx.checkpoint(pending, QingheTownLayout.life_geometry(), submission["payload"], submission["segment"])
	assert_true(committed.get("ok", false), str(committed.get("diagnostic")))
	if not committed.get("ok", false): return
	var settled := Tx.settle(committed["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var payload: Dictionary = settled["receipt"]["receipt_payload"]
	assert_eq(payload["result"], "escape")
	assert_eq(payload["return_context"]["site_id"], "street")
	assert_eq(payload["return_context"]["floor_id"], "exterior")
	assert_eq(payload["return_context"]["player_position_milli"], [856000, 312000])
	assert_eq(payload["return_context"]["transition"], "door_out")
	assert_eq(payload["return_evidence"]["terminal_source_cell"], [53, 18])
	assert_eq(payload["return_evidence"]["authorized_exit"]["id"], "qinghe.east_teahouse.door_out")
	assert_eq(payload["return_evidence"]["origin_bookmark"], _bookmark())
	assert_eq(settled["candidate_state"]["battles_fought"], pending["battles_fought"], "neutral physical escape is not an assault")


func test_generic_recovery_refuses_self_rebased_target_binding_exit_and_origin_changes() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	for field: String in ["target", "binding", "exit", "origin"]:
		var altered := pending.duplicate(true)
		var active: Dictionary = altered[World.ACTIVE_BATTLE_KEY]
		var setup: Dictionary = active["setup_snapshot"]
		match field:
			"target": setup["participant_map"]["resident"] = "npc.qinghe.lin_wan"
			"binding": setup["scene_binding"]["floor_id"] = "floor_2"
			"exit": setup["authorized_exits"][0]["to"]["cell"][0] += 1
			"origin": setup["geometry_projection"]["origin"][0] += 1
		active["setup_hash"] = StateHash.of(setup)
		assert_false(Tx.prepare(altered, QingheTownLayout.life_geometry()).get("ok", true), field)


func _escape_submission(pending: Dictionary) -> Dictionary:
	var prepared := Tx.prepare(pending, QingheTownLayout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return {}
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands := _draft_commands(state, 0)
	var stepped := Step.step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, stepped)["transcript"]
	state = stepped["state"]
	var occupied: Array = []
	for entry: String in state["occupancy"]:
		if not entry.ends_with("=player"): occupied.append(entry)
	var hero: Dictionary = state["actors"]["player"]
	var path := Grid.best_path(state["board"], [hero["cell_x"], hero["cell_y"]], state["escape_cells"], occupied)
	assert_false(path.is_empty(), "the actual source must provide a legal path to its authorized exit")
	if path.is_empty(): return {}
	var seq := 1
	for cell: Array in path["positions"].slice(1):
		commands = [_command(state, seq, "move", {"cell": cell})]
		seq += 1
		stepped = Step.step(state, commands)
		assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
		if not stepped.get("ok", false): return {}
		transcript = Codec.append_step(transcript, state, commands, stepped)["transcript"]
		state = stepped["state"]
		var movement_ticks := 0
		while state["actors"]["player"]["is_moving"] and movement_ticks < 60:
			stepped = Step.step(state, [])
			transcript = Codec.append_step(transcript, state, [], stepped)["transcript"]
			state = stepped["state"]
			movement_ticks += 1
		assert_false(state["actors"]["player"]["is_moving"], "the accepted step must finish within its source timing")
	for tick in range(90):
		if not String(state["terminal_result"]).is_empty(): break
		stepped = Step.step(state, [])
		transcript = Codec.append_step(transcript, state, [], stepped)["transcript"]
		state = stepped["state"]
	assert_eq(state["terminal_result"], "escape")
	if state["terminal_result"] != "escape": return {}
	assert_eq(state["actors"]["resident"]["retaliation_started_tick"], -1)
	return {"state": state, "segment": transcript, "payload": _payload(state)}


func _binding_for(world: Dictionary, id: String) -> Dictionary:
	var pose := {}
	for resident: Dictionary in Life.projection(world[World.QINGHE_TOWN_KEY]["life"]):
		if resident["id"] == id: pose = resident
	if pose.is_empty():
		var catalog := Catalog.load_catalog()
		if not catalog.get("ok", false) or not catalog["profiles"].has(id): return {}
		pose = catalog["profiles"][id]["authored_pose"].duplicate(true)
	var compiled := LifeCatalog.compile_geometry(QingheTownLayout.life_geometry())
	for direction: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
		var cell := [int(pose["cell"][0]) + int(direction[0]), int(pose["cell"][1]) + int(direction[1])]
		if compiled.address_valid({"site_id": pose["site_id"], "floor_id": pose["floor_id"], "cell": cell}):
			return {"schema_version": 2, "target_id": id, "site_id": pose["site_id"],
				"floor_id": pose["floor_id"], "player_source_cell": cell}
	return {}


func _bookmark_for(binding: Dictionary) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town", "site_id": binding["site_id"],
		"floor_id": binding["floor_id"], "player_position_milli": [int(binding["player_source_cell"][0]) * 16000 + 8000,
			int(binding["player_source_cell"][1]) * 16000 + 8000], "transition": "none", "facing_row": 0}


func _begin(world: Dictionary) -> Dictionary:
	return Tx.begin(world, QingheTownLayout.life_geometry(), {"schema_version": 2,
		"target_id": "npc.qinghe.a_he", "site_id": "qinghe.east_teahouse", "floor_id": "floor_1",
		"player_source_cell": [49, 7]}, _bookmark())


func _pending() -> Dictionary:
	var planned := _begin(Arrivals.world_at_resident_cell([48, 7]))
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	return planned.get("candidate_state", {})


func _bookmark() -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town",
		"site_id": "qinghe.east_teahouse", "floor_id": "floor_1",
		"player_position_milli": [792000, 120000], "transition": "door_in", "facing_row": 1}


func _attack_submission(pending: Dictionary) -> Dictionary:
	var prepared := Tx.prepare(pending, QingheTownLayout.life_geometry())
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var commands := _draft_commands(state, 0)
	var result := Step.step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	commands = [_command(state, 1, "basic_attack", {"target_id": "resident"})]
	result = Step.step(state, commands)
	transcript = Codec.append_step(transcript, state, commands, result)["transcript"]
	state = result["state"]
	return {"state": state, "segment": transcript, "payload": _payload(state)}


func _payload(state: Dictionary) -> String:
	return Codec.encode_checkpoint(Codec.capture_checkpoint(state)["checkpoint"])


func _draft_commands(state: Dictionary, player_seq: int) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var actor: Dictionary = state["actors"][id]
		var selected: Array = [] if id == "player" else actor["deck_state"]["candidates"].slice(0, 1)
		commands.append(_command(state, player_seq if id == "player" else int(actor["last_command_seq"]) + 1,
			"draft_commit", {"card_instance_ids": selected}, id))
	return commands


func _command(state: Dictionary, seq: int, kind: String, payload: Dictionary, actor_id := "player") -> Dictionary:
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "civilian_test_%s_%d" % [actor_id, seq], "actor_id": actor_id,
		"source": "manual" if actor_id == "player" else "npc", "kind": kind, "payload": payload}
