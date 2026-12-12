extends GutTest
## Arranged world locality is an explicit unit fixture. Actual source content,
## accepted RT steps and independently replayed checkpoints produce the result;
## no HP, occupancy, terminal flag or RNG cursor is patched to obtain an ending.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const FieldSource = preload("res://game/world/bamboo_field_source.gd")
const Visit = preload("res://game/world/bamboo_field_visit.gd")
const Region = preload("res://game/battle/bamboo_scene_region.gd")
const Source = preload("res://game/battle/bamboo_source_admission.gd")
const Protocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const Tx = preload("res://game/battle/bamboo_transaction.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Hash = preload("res://core/state_hash.gd")
const DIR := "user://test_bamboo_transaction"
var _base := {}
var _pending := {}
var _prepared := {}
var _played := {}


func before_all() -> void:
	var context := FieldSource.compile()
	assert_not_null(context)
	if context == null: return
	var adopted := World.plan_upgrade_rich_build(World.new_game(91), Gear.load_v2())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic")))
	if not adopted.get("ok", false): return
	var placed: Dictionary = Reducer.apply(adopted["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": FieldSource.TILE_ID,
		"source_system": "test", "reason": "arranged_bamboo_source_locality"})])
	var visit := Visit.create(context, "spawn")
	_base = Reducer.apply_with_dictionary_transitions(placed, [], [{"target_path": "", "key": World.BAMBOO_FIELD_VISIT_KEY,
		"expected": placed.get(World.BAMBOO_FIELD_VISIT_KEY), "value": visit}])
	assert_true(World.is_valid(_base), "actual owned build plus typed source visit")
	if not World.is_valid(_base): return
	var begun := Tx.begin(_base)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	_pending = begun["candidate_state"]
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic")))


func after_each() -> void:
	var directory := DirAccess.open(DIR)
	if directory != null:
		for name: String in directory.get_files(): directory.remove(name)
		DirAccess.remove_absolute(DIR)


func test_begin_allocates_only_existing_battle_stream_and_freezes_actual_visit() -> void:
	if _pending.is_empty(): fail_test("source fixture did not begin"); return
	var before := Hash.of(_base)
	var rng := RngService.new(World.run_seed(_base))
	rng.restore_cursors(World.decode_rng_cursors(_base[World.RNG_CURSORS_KEY]))
	var expected: int = rng.stream("battle").next_int(0, 2147483647)
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], 14)
	assert_eq(active["seed"], expected)
	assert_eq(active["attempt_seq"], _base[World.NEXT_ATTEMPT_SEQ_KEY])
	assert_eq(_pending[World.NEXT_ATTEMPT_SEQ_KEY], _base[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	assert_eq(_pending[World.RNG_CURSORS_KEY], World.encode_rng_cursors(rng.snapshot_cursors()))
	assert_eq(_pending[World.RNG_CURSORS_KEY].get("loot", ""), _base[World.RNG_CURSORS_KEY].get("loot", ""))
	assert_eq(_pending["next_seed"], _base["next_seed"])
	assert_eq(active["setup_snapshot"]["visit_before"], _base[World.BAMBOO_FIELD_VISIT_KEY])
	assert_eq(active["participant_map"], Protocol.PARTICIPANT_MAP)
	assert_eq(active["setup_snapshot"]["participation_policy"], "concurrent_source_roster_v1")
	assert_eq(_prepared["state"]["actors"].size(), 3)
	for id: String in Protocol.ACTOR_IDS:
		var actor: Dictionary = _prepared["state"]["actors"][id]
		assert_gt(actor["stats"]["hp"], 0, "all actual participants start alive concurrently")
		assert_false(actor.has("lightness_phase"), "actual flat source does not invent lightness state")
		assert_eq(Grid.occupant_at(_prepared["state"]["occupancy"], [actor["cell_x"], actor["cell_y"]]), id,
			"all actual participants own opening occupancy")
	assert_eq(_prepared["state"]["reinforcement_queue"], [], "legacy wave metadata does not silently delay one RT participant")
	assert_false(Tx.begin(_pending)["ok"], "an existing attempt cannot allocate another seed")
	assert_false(Tx.begin(_base, "enc.qinghe.grave_robbers")["ok"], "Bamboo never aliases the D01 admission")
	assert_eq(Hash.of(_base), before)


func test_source_reconstruction_rejects_forged_opening_build_geometry_or_visit() -> void:
	if _pending.is_empty(): fail_test("source fixture did not begin"); return
	var before := Hash.of(_pending)
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	for key: String in ["scenario", "visit_before", "geometry"]:
		var changed: Dictionary = active["setup_snapshot"].duplicate(true)
		match key:
			"scenario": changed["scenario"]["units"][0]["stats"]["hp"] += 1
			"visit_before": changed["visit_before"]["elapsed_ticks"] += 1
			"geometry":
				var row: String = changed["geometry"]["terrain"][0]
				changed["geometry"]["terrain"][0] = ("." if row.begins_with("#") else "#") + row.substr(1)
		assert_false(Source.content_for_setup(_pending, changed)["ok"], key + " must be independently rebuilt")
	var forged: Dictionary = _pending.duplicate(true)
	forged[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"] = "forged"
	assert_false(Tx.prepare(forged)["ok"])
	assert_eq(Hash.of(_pending), before)


func test_replay_checkpoint_cold_save23_and_duplicate_submission_preserve_exact_lineage() -> void:
	if _pending.is_empty(): fail_test("source fixture did not begin"); return
	var before := Hash.of(_pending)
	var opening: Dictionary = _prepared["state"]
	var commands: Array[Dictionary] = []
	for id: String in opening["draft_pending_actors"]:
		commands.append(_command(opening, id, "draft_commit", {"card_instance_ids": []}))
	var stepped := Step.step(opening, commands)
	assert_true(stepped.get("ok", false), str(stepped.get("diagnostics")))
	if not stepped.get("ok", false): return
	var transcript := Codec.append_step(Codec.begin(opening)["transcript"], opening, commands, stepped)
	assert_true(transcript.get("ok", false))
	var captured := Codec.capture_checkpoint(stepped["state"])
	assert_true(captured.get("ok", false))
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var committed := Tx.checkpoint(_pending, payload, transcript["transcript"])
	assert_true(committed.get("ok", false), str(committed.get("diagnostic")))
	if not committed.get("ok", false): return
	var bad: Dictionary = transcript["transcript"].duplicate(true)
	bad["steps"][0]["state_hash"] = "0".repeat(64)
	assert_false(Tx.checkpoint(_pending, payload, bad)["ok"])
	assert_eq(Hash.of(_pending), before)
	assert_true(SaveManager.save(DIR, committed["candidate_state"]))
	assert_eq(SaveManager.read_envelope(DIR.path_join("save.json"))["save_version"], 23)
	var cold: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(cold, committed["candidate_state"])
	var restored := Tx.prepare(cold)
	assert_true(restored.get("ok", false), str(restored.get("diagnostic")))
	if restored.get("ok", false): assert_eq(restored["state"], stepped["state"])
	assert_true(Tx.checkpoint(cold, payload, transcript["transcript"])["already_committed"])
	assert_false(Tx.project_terminal(cold)["ok"], "a valid nonterminal checkpoint cannot settle")


func test_unreplayed_hp_patch_cannot_be_saved_even_with_valid_checkpoint_encoding() -> void:
	if _pending.is_empty(): fail_test("source fixture did not begin"); return
	var state: Dictionary = _prepared["state"].duplicate(true)
	var stepped := Step.step(state, [])
	assert_true(stepped.get("ok", false))
	if not stepped.get("ok", false): return
	var transcript := Codec.append_step(Codec.begin(state)["transcript"], state, [], stepped)
	var forged: Dictionary = stepped["state"].duplicate(true)
	forged["actors"]["player"]["stats"]["hp"] -= 1
	var captured := Codec.capture_checkpoint(forged)
	if captured.get("ok", false):
		assert_false(Tx.checkpoint(_pending, Codec.encode_checkpoint(captured["checkpoint"]), transcript["transcript"])["ok"])
	else:
		assert_false(captured["ok"], "codec may itself reject the forged state")


func test_actual_terminal_settles_exact_hp_qi_source_return_and_ordinary_receipt_once() -> void:
	var played := _actual_terminal()
	assert_false(played.is_empty())
	if played.is_empty(): return
	var world: Dictionary = played["world"]
	var terminal: Dictionary = played["state"]
	for id: String in Protocol.ACTOR_IDS:
		assert_false(terminal["actors"][id].has("lightness_phase"), "real flat terminal retains its actual actor shape")
	assert_eq(Tx.terminal_drain_diagnostic(terminal), "", "missing flat lightness state is idle, not a live commitment")
	var before := Hash.of(world)
	var projected := Tx.project_terminal(world)
	assert_true(projected.get("ok", false), str(projected.get("diagnostic")))
	if not projected.get("ok", false): return
	var outcome: Dictionary = projected["outcome"]
	var settled := Tx.settle(world)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var after: Dictionary = settled["candidate_state"]
	assert_true(World.is_valid(after))
	assert_eq(after[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(settled["receipt"]["schema_version"], 13)
	assert_eq(after["battles_fought"], world["battles_fought"] + 1)
	assert_eq(after["next_seed"], world["next_seed"])
	assert_eq(after["current_day"], world["current_day"])
	assert_eq(after["wanted"], world["wanted"], "ordinary hostiles invent no civilian assault")
	assert_eq(World.player_hp(after), terminal["actors"]["player"]["stats"]["hp"])
	assert_eq(after["player"][World.PLAYER_CURRENT_QI_KEY], terminal["actors"]["player"]["stats"]["qi"])
	assert_eq(after[World.BAMBOO_FIELD_VISIT_KEY], outcome["visit_after"])
	assert_eq(outcome["visit_after"]["elapsed_ticks"], outcome["visit_before"]["elapsed_ticks"])
	var actor: Dictionary = terminal["actors"]["player"]
	var inverse := Region.terminal_body(FieldSource.compile(), outcome["geometry"], [actor["cell_x"], actor["cell_y"]], "player")
	assert_true(inverse.get("ok", false), str(inverse.get("diagnostic")))
	if inverse.get("ok", false):
		assert_eq(outcome["visit_after"]["player_body_subpx"], inverse["body_subpx"])
		assert_eq(outcome["return_evidence"]["source_body_subpx"], inverse["body_subpx"])
	assert_eq(Tx.settle(world)["candidate_state"], after, "same base produces identical loot and inventory IDs")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var retry := Tx.lookup_receipt(after, active["battle_id"], active["attempt_seq"], projected["outcome_hash"])
	assert_true(retry.get("already_settled", false))
	assert_eq(retry["receipt"], settled["receipt"])
	assert_false(Tx.lookup_receipt(after, active["battle_id"], active["attempt_seq"], "0".repeat(64))["ok"])
	assert_false(Tx.settle(after)["ok"], "cleared active cannot settle again")
	if outcome["world_result"] != "win":
		assert_eq(after[World.INVENTORY_KEY], world[World.INVENTORY_KEY])
		assert_eq(after[World.RNG_CURSORS_KEY], world[World.RNG_CURSORS_KEY])
	assert_eq(Hash.of(world), before)


func test_saved_terminal_refuses_forged_visit_or_unsettled_commitments() -> void:
	var played := _actual_terminal()
	if played.is_empty(): return
	var terminal: Dictionary = played["state"]
	var fake: Dictionary = terminal.duplicate(true)
	fake["actors"]["player"]["is_moving"] = true
	assert_ne(Tx.terminal_drain_diagnostic(fake), "")
	fake = terminal.duplicate(true)
	fake["pending_terminal_result"] = "player_win"
	assert_ne(Tx.terminal_drain_diagnostic(fake), "")
	var world: Dictionary = played["world"].duplicate(true)
	world[World.BAMBOO_FIELD_VISIT_KEY]["elapsed_ticks"] += 1
	assert_false(Tx.project_terminal(world)["ok"], "visit cannot advance underneath active14")


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = state["actors"][id]["last_command_seq"] + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "bamboo_test_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _checkpoint(world: Dictionary, state: Dictionary, transcript: Dictionary) -> Dictionary:
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): fail_test("actual checkpoint capture refused"); return {}
	var result := Tx.checkpoint(world, Codec.encode_checkpoint(captured["checkpoint"]), transcript)
	if not result.get("ok", false): fail_test(str(result.get("diagnostic"))); return {}
	return result["candidate_state"]


func _actual_terminal() -> Dictionary:
	if not _played.is_empty(): return _played
	if _pending.is_empty(): fail_test("source fixture did not begin"); return {}
	var world := _pending.duplicate(true)
	var state: Dictionary = _prepared["state"].duplicate(true)
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var segment_steps := 0
	for index in 24000:
		if Tx.terminal_drain_diagnostic(state).is_empty():
			if segment_steps > 0: world = _checkpoint(world, state, transcript)
			if world.is_empty(): return {}
			_played = {"world": world, "state": state, "steps": index}
			return _played
		var commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			for id: String in state["draft_pending_actors"]:
				var offered: Array = state["actors"][id]["deck_state"]["candidates"]
				commands.append(_command(state, id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
		elif state["actors"]["player"]["control_mode"] != "auto":
			commands.append(_command(state, "player", "set_mode", {"mode": "auto"}))
		var result := Step.step(state, commands)
		if not result.get("ok", false): fail_test(str(result.get("diagnostics"))); return {}
		var recorded := Codec.append_step(transcript, state, commands, result)
		if not recorded.get("ok", false): fail_test(str(recorded.get("diagnostic"))); return {}
		transcript = recorded["transcript"]
		state = result["state"]
		segment_steps += 1
		if segment_steps >= 120:
			world = _checkpoint(world, state, transcript)
			if world.is_empty(): return {}
			transcript = Codec.begin(state)["transcript"]
			segment_steps = 0
	fail_test("actual Bamboo source did not reach a drained terminal within 24000 accepted steps")
	return {}
