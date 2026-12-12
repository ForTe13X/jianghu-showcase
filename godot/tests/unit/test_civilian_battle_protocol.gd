extends GutTest
## Structural and historical compatibility tests, not source/replay/CAS admission evidence.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/civilian_battle_protocol.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const CrimeEvent = preload("res://labs/crime_law_lab/crime_event.gd")
const CrimeLedger = preload("res://labs/crime_law_lab/crime_ledger.gd")
const FIXTURES := {
	"save_v14_civilian_prestate_rich_common.json": "3e2a87fefc067b6d549b6e97a12e022f298786040d7fb576a0999254accbb9bd",
	"save_v14_civilian_prestate_rich_pending_active4.json": "e1d145e8fa5b0167a15b8c9291540515c90990462bdea719b2013e013055bf43",
	"save_v14_civilian_prestate_rich_settled_receipt3.json": "b5479b08156065e4aafcd0f9c1ae1211cd3637e296caddd0c067dfa160ac1044"}


func _bookmark() -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town", "site_id": "qinghe.east_teahouse",
		"floor_id": "floor_1", "player_position_milli": [808000, 184000], "transition": "none", "facing_row": 2}


func _pending() -> Dictionary:
	var world: Dictionary = World.new_hex_game(43)
	var revision := World.rt_battle_world_revision_hash(world)
	var setup := {"shape_only_fixture": true}
	var active := {"schema_version": 5, "battle_id": "rt.battle.civilian_a_he_tea_000001", "attempt_seq": 1,
		"seed": 43, "context_kind": Protocol.CONTEXT_KIND, "encounter_id": Protocol.ENCOUNTER_ID,
		"participant_map": Protocol.PARTICIPANT_MAP.duplicate(), "player_actor_id": "player", "world_revision_hash": revision,
		"mapping_version": 1, "setup_hash": StateHash.of(setup), "ruleset_id": Protocol.RULESET_ID, "ruleset_version": 1,
		"content_hash": "a".repeat(64), "content_directory": Protocol.CONTENT_DIRECTORY, "scenario_id": Protocol.SCENARIO_ID,
		"setup_snapshot": setup, "checkpoint_payload": "rtcp1:shape-only-opening", "checkpoint_seq": 0,
		"return_context": _bookmark(), "frozen_cost_policy": Protocol.frozen_cost_policy(),
		"source_admission_id": Protocol.SOURCE_ADMISSION_ID, "source_origin_world_revision_hash": revision,
		"origin_law_baseline": {"wanted_before": world["wanted"].duplicate(true), "tile_id": world["player_tile"],
			"tile_state_before": world["world"]["tiles"][world["player_tile"]].duplicate(true)},
		"first_assault_commit": {}, "last_checkpoint_commit": {}}
	# Deliberately structural data: this payload is not a replayable checkpoint.
	world[World.NEXT_ATTEMPT_SEQ_KEY] = 2
	world[World.ACTIVE_BATTLE_KEY] = active
	return world


func _assaulted() -> Dictionary:
	var world := _pending()
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var event := CrimeEvent.from_dict({"instance_id": "crime#000001", "crime_id": "crime.assault",
		"tile_id": world["player_tile"], "day": world["current_day"], "witnessed": true})
	var deltas: Array = CrimeLedger.commit(world, event, World.load_crime_defs())
	var law: Dictionary = Reducer.apply(world, deltas)
	var attack := {"kind": "action_started", "action_id": "fixture_actual-shaped_start", "actor_id": "player", "target_id": "a_he",
		"start_tick": 0, "windup_end_tick": 10, "active_end_tick": 13, "recovery_end_tick": 28}
	var segment := {"steps": [{"step_index": 0, "tick_before": 0, "events": [attack]}]}
	var first := {"schema_version": 1, "crime_event": event.to_dict(), "witness_rule": Protocol.WITNESS_RULE,
		"witness_npc_ids": ["npc.qinghe.a_he"], "world_revision_before": active["source_origin_world_revision_hash"],
		"world_revision_after": World.rt_battle_world_revision_hash(law),
		"accepted_attack_proof": {"base_checkpoint_payload": active["checkpoint_payload"], "proposed_checkpoint_payload": "rtcp1:shape-only-after",
			"replay_segment": segment, "segment_hash": StateHash.of(segment), "step_index": 0, "event_index": 0, "event": attack}}
	var next := active.duplicate(true)
	next["world_revision_hash"] = first["world_revision_after"]
	next["first_assault_commit"] = first
	next["checkpoint_payload"] = "rtcp1:shape-only-after"
	next["checkpoint_seq"] = 1
	next["last_checkpoint_commit"] = {"schema_version": 1, "base_checkpoint_hash": Protocol.checkpoint_payload_hash(active["checkpoint_payload"]),
		"proposed_checkpoint_hash": Protocol.checkpoint_payload_hash(next["checkpoint_payload"]), "segment_hash": StateHash.of(segment),
		"verified_state_hash": "b".repeat(64), "first_assault_hash": StateHash.of(first)}
	return Reducer.apply_with_dictionary_transitions(world, deltas,
		[{"target_path": "", "key": World.ACTIVE_BATTLE_KEY, "expected": active, "value": next}])


func _receipt(world: Dictionary = {}) -> Dictionary:
	if world.is_empty(): world = _pending()
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var pins := {}
	for key: String in Protocol.SOURCE_PIN_KEYS: pins[key] = active[key]
	var first: Dictionary = active["first_assault_commit"]
	var payload := {"schema_version": 1, "context_kind": Protocol.CONTEXT_KIND, "source_admission_id": Protocol.SOURCE_ADMISSION_ID,
		"participant_map": Protocol.PARTICIPANT_MAP.duplicate(), "result": "withdrawal" if first.is_empty() else "timeout",
		"combat_tick": 0 if first.is_empty() else 3600, "combat_tick_limit": 3600, "checkpoint_state_hash": "c".repeat(64),
		"source_pins": pins, "player": {"hp_before": 60, "hp_after": 90, "hp_max_before": 120, "hp_max_after": 120,
			"qi_before": 0, "qi_after": 3, "qi_max": 20, "downed_tick": -1},
		"resident": {"id": "a_he", "character_id": "npc.qinghe.a_he", "hp": 72, "hp_max": 72, "qi": 0, "qi_max": 0, "downed_tick": -1},
		"first_assault_commit": first.duplicate(true), "battles_fought_before": 0, "battles_fought_after": 0 if first.is_empty() else 1,
		"record_before": World.new_record(), "record_after": World.new_record(), "npc_persistence": Protocol.NPC_PERSISTENCE,
		"return_context": _bookmark()}
	return {"schema_version": 4, "battle_id": active["battle_id"], "attempt_seq": 1, "outcome_hash": StateHash.of(payload),
		"settlement_policy_version": Protocol.POLICY_ID, "receipt_payload": payload}


func _settled(receipt: Dictionary) -> Dictionary:
	var state: Dictionary = World.new_hex_game(43)
	state[World.NEXT_ATTEMPT_SEQ_KEY] = 2
	state[World.SETTLEMENT_RECEIPTS_KEY] = {receipt["battle_id"]: receipt}
	return state


func test_real_v14_native_writer_fixtures_preserve_every_fact_through_identity15() -> void:
	for name: String in FIXTURES:
		var path := "res://data/saves/fixtures/" + name
		assert_eq(FileAccess.get_sha256(path), FIXTURES[name], "fixture is exact original save14 bytes")
		var envelope: Dictionary = SaveManager.read_envelope(path)
		assert_eq(envelope["save_version"], 14)
		var old: Dictionary = envelope["state"]
		assert_true(World.is_valid(old))
		var before := StateHash.of(old)
		var migrated: Dictionary = SaveManager.migrate(old, 14, 15, World.save_state_migrations())
		assert_eq(migrated, old)
		assert_eq(StateHash.of(migrated), envelope["state_hash"])
		assert_eq(StateHash.of(old), before)
		assert_true(World.is_valid(migrated))
		migrated["player"]["stats"]["hp"] = 0
		assert_eq(StateHash.of(old), before, "migration is detached, including nested player facts")
		assert_eq(FileAccess.get_sha256(path), FIXTURES[name], "load/migration never rewrites original fixture")


func test_real_v14_d01_source3_pending_and_receipt3_meanings_remain_approved() -> void:
	var pending: Dictionary = SaveManager.read_envelope("res://data/saves/fixtures/save_v14_civilian_prestate_rich_pending_active4.json")["state"]
	var before := StateHash.of(pending)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["schema_version"], 4)
	assert_true(Registry.can_offer_resume(pending), "new civilian union cannot replace historical D01 source3")
	assert_eq(StateHash.of(pending), before)
	var settled: Dictionary = SaveManager.read_envelope("res://data/saves/fixtures/save_v14_civilian_prestate_rich_settled_receipt3.json")["state"]
	assert_true(World.is_valid(settled))
	assert_eq(settled[World.SETTLEMENT_RECEIPTS_KEY].values()[0]["schema_version"], 3)


func test_active5_is_a_separate_structural_union_and_does_not_authorize_an_opaque_checkpoint() -> void:
	assert_eq(Protocol.COMMON_ACTIVE_KEYS, World.RT_ACTIVE_BATTLE_KEYS)
	var state := _pending()
	assert_true(World.is_valid(state), "shape acceptance alone is deliberately not replay/source authorization")
	var projected := World.civilian_origin_world(state)
	assert_true(projected["ok"])
	assert_true(projected["origin_world"][World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(World.rt_battle_world_revision_hash(projected["origin_world"]), state[World.ACTIVE_BATTLE_KEY]["source_origin_world_revision_hash"])
	projected["origin_world"]["wanted"]["wanted_points"] = 999
	assert_eq(state["wanted"]["wanted_points"], 0)


func test_owned_crime_world_reconstructs_origin_but_cannot_hide_an_unrelated_world_change() -> void:
	var state := _assaulted()
	assert_true(World.is_valid(state))
	assert_eq(state["wanted"]["wanted_points"], 30)
	assert_eq(state["wanted"]["crimes"], ["crime#000001"])
	var projected := World.civilian_origin_world(state)
	assert_true(projected["ok"])
	assert_eq(projected["origin_world"]["wanted"]["wanted_points"], 0)
	var altered := state.duplicate(true)
	altered["coin"] += 1
	altered[World.ACTIVE_BATTLE_KEY]["world_revision_hash"] = World.rt_battle_world_revision_hash(altered)
	assert_false(World.is_valid(altered), "refreshing owned hash cannot rebase the immutable origin")
	assert_eq(state["wanted"]["crimes"], ["crime#000001"])


func test_structural_attack_proof_rejects_retargeting_segment_drift_and_duplicate_crime() -> void:
	var state := _assaulted()
	var a: Dictionary = state[World.ACTIVE_BATTLE_KEY]
	var changed: Dictionary = a["first_assault_commit"].duplicate(true)
	changed["accepted_attack_proof"]["event"]["target_id"] = "player"
	assert_false(Protocol.first_assault_diagnostic(changed, a).is_empty())
	changed = a["first_assault_commit"].duplicate(true)
	changed["accepted_attack_proof"]["segment_hash"] = "d".repeat(64)
	assert_false(Protocol.first_assault_diagnostic(changed, a).is_empty())
	var duplicate := state.duplicate(true)
	duplicate["wanted"]["crimes"].append("crime#000001")
	duplicate[World.ACTIVE_BATTLE_KEY]["world_revision_hash"] = World.rt_battle_world_revision_hash(duplicate)
	duplicate[World.ACTIVE_BATTLE_KEY]["first_assault_commit"]["world_revision_after"] = duplicate[World.ACTIVE_BATTLE_KEY]["world_revision_hash"]
	duplicate[World.ACTIVE_BATTLE_KEY]["last_checkpoint_commit"]["first_assault_hash"] = StateHash.of(duplicate[World.ACTIVE_BATTLE_KEY]["first_assault_commit"])
	assert_false(World.is_valid(duplicate))


func test_exact_canonical_bookmark_rejects_float_position_extra_camera_and_wrong_plane() -> void:
	assert_eq(Protocol.return_context_diagnostic(_bookmark()), "")
	var changed := _bookmark()
	changed["player_position_milli"][0] = 808000.5
	assert_false(Protocol.return_context_diagnostic(changed).is_empty())
	changed = _bookmark()
	changed["camera"] = [0, 0]
	assert_false(Protocol.return_context_diagnostic(changed).is_empty())
	changed = _bookmark()
	changed["floor_id"] = "floor_2"
	assert_false(Protocol.return_context_diagnostic(changed).is_empty())


func test_receipt4_preserves_healing_but_no_farm_record_or_unaccepted_battle_count() -> void:
	var r := _receipt()
	assert_eq(Protocol.receipt_diagnostic(r, r["battle_id"], 2), "")
	assert_true(World.is_valid(_settled(r)), "terminal healing stays within frozen cap")
	var changed := r.duplicate(true)
	changed["receipt_payload"]["record_after"]["wins"] = 1
	changed["outcome_hash"] = StateHash.of(changed["receipt_payload"])
	assert_false(World.is_valid(_settled(changed)), "civilian victories cannot farm ordinary records")
	changed = r.duplicate(true)
	changed["receipt_payload"]["battles_fought_after"] = 1
	changed["outcome_hash"] = StateHash.of(changed["receipt_payload"])
	assert_false(World.is_valid(_settled(changed)), "unaccepted offense cannot increment battle count")
	changed = r.duplicate(true)
	changed["receipt_payload"]["player"]["hp_after"] = 121
	changed["outcome_hash"] = StateHash.of(changed["receipt_payload"])
	assert_false(World.is_valid(_settled(changed)))


func test_receipt4_uses_existing_player_collapse_arithmetic_and_rejects_post_assault_withdrawal() -> void:
	var r := _receipt(_assaulted())
	r["receipt_payload"]["result"] = "defeat"
	var hero: Dictionary = r["receipt_payload"]["player"]
	hero["hp_before"] = 10
	hero["hp_after"] = 0
	hero["hp_max_after"] = 120 - World.collapse_bruise(10, 120)
	hero["downed_tick"] = 3599
	r["outcome_hash"] = StateHash.of(r["receipt_payload"])
	assert_true(World.is_valid(_settled(r)))
	hero["hp_max_after"] += 1
	r["outcome_hash"] = StateHash.of(r["receipt_payload"])
	assert_false(World.is_valid(_settled(r)))
	r = _receipt(_assaulted())
	r["receipt_payload"]["result"] = "withdrawal"
	r["outcome_hash"] = StateHash.of(r["receipt_payload"])
	assert_false(World.is_valid(_settled(r)))


func test_v14_migration_rejects_future_civilian_records_without_synthesizing_a_new_lineage() -> void:
	var step: Callable = World.save_state_migrations()[14]
	var pending := _pending()
	assert_true(World.is_valid(pending))
	var before := StateHash.of(pending)
	assert_null(step.call(pending))
	assert_push_error("historical envelope cannot claim civilian active5")
	assert_eq(StateHash.of(pending), before)
	var settled := _settled(_receipt())
	assert_true(World.is_valid(settled))
	before = StateHash.of(settled)
	assert_null(step.call(settled))
	assert_push_error("historical envelope cannot claim civilian receipt4")
	assert_eq(StateHash.of(settled), before)
