extends GutTest

## Detached B05 transaction preview. The C01 content definitions and two-actor
## in-memory scenario are synthetic; no live world entry or save is exercised.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.qinghe_sparring_000001"
const SEED := 71905
const Candidate = preload("res://game/battle/world_sparring_settlement_candidate.gd")
const Outcome = preload("res://game/battle/world_sparring_outcome.gd")
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


func test_exact_terminal_healing_and_qi_gain_are_detached_and_deterministic() -> void:
	var fixture := _synthetic_pending_world(60, 3, 77, 4, "player_win")
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var before := world.duplicate(true)
	var first := Candidate.plan(world)
	var second := Candidate.plan(world)
	assert_true(bool(first.get("ok", false)), String(first.get("diagnostic", "")))
	assert_true(bool(second.get("ok", false)), String(second.get("diagnostic", "")))
	if not bool(first.get("ok", false)) or not bool(second.get("ok", false)):
		return
	assert_true(bool(first["candidate_only"]))
	assert_false(bool(first["world_settlement_allowed"]))
	assert_true(first.is_read_only())
	assert_true((first["candidate_state"] as Dictionary).is_read_only())
	assert_true((first["receipt"] as Dictionary).is_read_only())
	assert_eq(first["pre_state_hash"], StateHash.of(before))
	assert_eq(first["outcome_hash"], Outcome.project(world)["outcome_hash"])
	assert_eq(first["candidate_state"], second["candidate_state"])
	assert_eq(first["receipt"], second["receipt"])
	assert_eq(world, before, "planning must not change the frozen world or checkpoint")

	var candidate: Dictionary = first["candidate_state"]
	assert_true(WorldState.is_valid(candidate))
	assert_eq(candidate["player"]["stats"]["hp"], 77,
		"in-battle healing above the entry HP must persist exactly")
	assert_eq(candidate["player"][WorldState.PLAYER_CURRENT_QI_KEY], 4,
		"in-battle Qi gain above the entry Qi must persist exactly")
	assert_eq(candidate["player"][WorldState.PLAYER_HP_MAX_KEY], 120)
	assert_eq(candidate["player"]["stats"]["inner"], 10)
	assert_eq(candidate["battles_fought"], int(world["battles_fought"]) + 1)
	assert_eq(candidate["next_seed"], world["next_seed"])
	assert_true((candidate[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty())
	var receipt: Dictionary = candidate[WorldState.SETTLEMENT_RECEIPTS_KEY][BATTLE_ID]
	assert_eq(receipt, first["receipt"])
	assert_eq(receipt["outcome_hash"], first["outcome_hash"])
	assert_eq(receipt["receipt_payload"]["result"], "player_win")
	assert_eq(receipt["receipt_payload"]["player_hp_before"], 60)
	assert_eq(receipt["receipt_payload"]["player_hp_after"], 77)
	assert_eq(receipt["receipt_payload"]["player_qi_before"], 3)
	assert_eq(receipt["receipt_payload"]["player_qi_after"], 4)
	var expected := before.duplicate(true)
	expected["player"]["stats"]["hp"] = 77
	expected["player"][WorldState.PLAYER_CURRENT_QI_KEY] = 4
	expected["battles_fought"] = int(before["battles_fought"]) + 1
	expected[WorldState.ACTIVE_BATTLE_KEY] = {}
	expected[WorldState.SETTLEMENT_RECEIPTS_KEY][BATTLE_ID] = receipt.duplicate(true)
	assert_eq(candidate, expected,
		"RNG, legacy seed, record, rival world facts, crime and resources outside HP/Qi stay intact")
	assert_false(bool(Candidate.plan(candidate).get("ok", true)),
		"a receipted battle cannot be planned or counted a second time")


func test_defeat_persists_zero_terminal_resources_without_legacy_seed_advance() -> void:
	var fixture := _synthetic_pending_world(80, 8, 0, 0, "defeat")
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var planned := Candidate.plan(world)
	assert_true(bool(planned.get("ok", false)), String(planned.get("diagnostic", "")))
	if not bool(planned.get("ok", false)):
		return
	var candidate: Dictionary = planned["candidate_state"]
	assert_eq(candidate["player"]["stats"]["hp"], 0)
	assert_eq(candidate["player"][WorldState.PLAYER_CURRENT_QI_KEY], 0)
	assert_eq(candidate["next_seed"], world["next_seed"])
	assert_eq(candidate["battles_fought"], int(world["battles_fought"]) + 1)
	assert_eq(planned["receipt"]["receipt_payload"]["result"], "defeat")
	assert_eq(candidate["record"], world["record"],
		"legacy injury and record semantics are not inferred from an RT result")


func test_first_win_result_can_carry_zero_terminal_hp_after_late_contact() -> void:
	var fixture := _synthetic_pending_world(80, 8, 0, 2, "player_win", true)
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var planned := Candidate.plan(fixture["world"])
	assert_true(bool(planned.get("ok", false)), String(planned.get("diagnostic", "")))
	if bool(planned.get("ok", false)):
		assert_eq(planned["receipt"]["receipt_payload"]["result"], "player_win")
		assert_eq(planned["candidate_state"]["player"]["stats"]["hp"], 0,
			"the drained terminal resource wins over any result-based healing guess")
		assert_eq(planned["candidate_state"]["player"][WorldState.PLAYER_CURRENT_QI_KEY], 2)


func test_nonterminal_stale_and_mismatched_source_resources_are_refused() -> void:
	var fixture := _synthetic_pending_world(60, 3, 77, 4, "player_win")
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var nonterminal := world.duplicate(true)
	var nonterminal_battle: Dictionary = fixture["battle"].duplicate(true)
	nonterminal_battle["terminal_result"] = ""
	_set_checkpoint(nonterminal, nonterminal_battle)
	assert_false(bool(Candidate.plan(nonterminal).get("ok", true)),
		"a pending battle cannot produce a settlement candidate")
	var stale := world.duplicate(true)
	stale["coin"] = int(stale["coin"]) + 1
	assert_false(bool(Candidate.plan(stale).get("ok", true)),
		"a changed frozen world must fail projection")
	var changed_source := world.duplicate(true)
	var active: Dictionary = changed_source[WorldState.ACTIVE_BATTLE_KEY]
	var setup: Dictionary = active["setup_snapshot"]
	var scenario: Dictionary = setup["scenario"]
	((scenario["units"] as Array)[0]["stats"] as Dictionary)["hp"] = 59
	active["setup_hash"] = StateHash.of(setup)
	assert_true(WorldState.is_valid(changed_source))
	var refused := Candidate.plan(changed_source)
	assert_false(bool(refused.get("ok", true)))
	assert_true(String(refused.get("diagnostic", "")).contains("starting resources"),
		"a valid but mismapped source setup cannot write terminal resources to the world")
	var cap_mismatch := world.duplicate(true)
	cap_mismatch["player"][WorldState.PLAYER_HP_MAX_KEY] = 119
	(cap_mismatch[WorldState.ACTIVE_BATTLE_KEY] as Dictionary)["world_revision_hash"] = \
		WorldState.rt_battle_world_revision_hash(cap_mismatch)
	assert_true(WorldState.is_valid(cap_mismatch))
	assert_false(bool(Candidate.plan(cap_mismatch).get("ok", true)),
		"terminal values must not be silently clamped to changed world caps")


func _synthetic_pending_world(world_hp: int, world_qi: int, terminal_hp: int,
		terminal_qi: int, result: String, late_contact: bool = false) -> Dictionary:
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "C01 test bundle is unavailable"}
	var content: Dictionary = content_value
	var base_scenario: RtScenarioDef = content["scenarios"][SCENARIO_ID]
	var scenario: Dictionary = base_scenario.to_dict().duplicate(true)
	var source_units: Array = scenario["units"]
	var player: Dictionary = (source_units[0] as Dictionary).duplicate(true)
	var rival: Dictionary = (source_units[2] as Dictionary).duplicate(true)
	player["unit_id"] = "world_player"
	rival["unit_id"] = "world_rival"
	(player["stats"] as Dictionary)["hp"] = world_hp
	(player["stats"] as Dictionary)["qi"] = world_qi
	scenario["units"] = [player, rival]
	scenario["reinforcements"] = []
	var battle_value: Variant = BattleFactory.begin_with_scenario(content, scenario,
		BATTLE_ID, SEED)
	if typeof(battle_value) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "synthetic two-actor RT state failed construction"}
	var battle: Dictionary = battle_value
	battle["combat_tick"] = 8 if late_contact else 6
	battle["terminal_result"] = result
	var actors: Dictionary = battle["actors"]
	var player_actor: Dictionary = actors["world_player"]
	var rival_actor: Dictionary = actors["world_rival"]
	(player_actor["stats"] as Dictionary)["hp"] = terminal_hp
	(player_actor["stats"] as Dictionary)["qi"] = terminal_qi
	if terminal_hp == 0:
		player_actor["is_downed"] = true
		player_actor["downed_tick"] = 7 if late_contact else 5
	if result == "player_win":
		(rival_actor["stats"] as Dictionary)["hp"] = 0
		rival_actor["is_downed"] = true
		rival_actor["downed_tick"] = 5
	var world: Dictionary = WorldState.new_game(127)
	world["player"]["stats"]["hp"] = world_hp
	world["player"]["stats"]["inner"] = 10
	world["player"][WorldState.PLAYER_CURRENT_QI_KEY] = world_qi
	world[WorldState.RNG_CURSORS_KEY] = {"battle": "123", "world": "456"}
	world[WorldState.NEXT_ATTEMPT_SEQ_KEY] = 2
	var setup := {"schema_version": 1, "scenario": scenario.duplicate(true)}
	world[WorldState.ACTIVE_BATTLE_KEY] = {
		"schema_version": WorldState.RT_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": BATTLE_ID,
		"attempt_seq": 1,
		"seed": SEED,
		"context_kind": WorldState.RT_SPARRING_CONTEXT_KIND,
		"encounter_id": WorldState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player", "world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player",
		"world_revision_hash": WorldState.rt_battle_world_revision_hash(world),
		"mapping_version": 1,
		"setup_hash": StateHash.of(setup),
		"ruleset_id": String(battle["ruleset_id"]),
		"ruleset_version": int(battle["ruleset_version"]),
		"content_hash": String(content["content_hash"]),
		"content_directory": CONTENT_DIRECTORY,
		"scenario_id": SCENARIO_ID,
		"setup_snapshot": setup,
		"checkpoint_payload": "",
		"checkpoint_seq": 0,
		"return_context": {"screen_id": "world", "tile_id": String(world["player_tile"])},
		"frozen_cost_policy": WorldState.rt_sparring_frozen_cost_policy(),
	}
	if not _set_checkpoint(world, battle) or not WorldState.is_valid(world):
		return {"ok": false, "diagnostic": "synthetic pending world failed validation"}
	return {"ok": true, "world": world, "battle": battle}


func _set_checkpoint(world: Dictionary, battle: Dictionary) -> bool:
	var captured := SnapshotCodec.capture_checkpoint(battle)
	if not bool(captured.get("ok", false)):
		return false
	(world[WorldState.ACTIVE_BATTLE_KEY] as Dictionary)["checkpoint_payload"] = \
		SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	return true
