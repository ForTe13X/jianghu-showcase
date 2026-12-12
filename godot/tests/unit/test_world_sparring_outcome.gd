extends GutTest

## Detached B05 projection tests. The C01 bundle supplies valid RT definitions,
## but the in-memory two-actor scenario and terminal checkpoint are synthetic;
## they do not establish a production Qinghe world encounter or settlement.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const BATTLE_ID := "rt.battle.qinghe_sparring_000001"
const SEED := 71905
const Outcome = preload("res://game/battle/world_sparring_outcome.gd")
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


func test_terminal_projection_is_stable_read_only_and_side_effect_free() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var world_hash_before := StateHash.of(world)
	var rng := RngService.new(13579)
	(rng.stream("battle") as RngStream).next_int(0, 100)
	var rng_before := rng.snapshot_cursors()
	var first := Outcome.project(world)
	var second := Outcome.project(world)
	assert_true(bool(first.get("ok", false)), String(first.get("diagnostic", "")))
	assert_true(bool(second.get("ok", false)), String(second.get("diagnostic", "")))
	if not bool(first.get("ok", false)) or not bool(second.get("ok", false)):
		return
	var outcome: Dictionary = first["outcome"]
	assert_true(outcome.is_read_only(), "the projector returns an immutable flat value")
	assert_true(bool(outcome["candidate_only"]))
	assert_false(bool(outcome["world_settlement_allowed"]))
	assert_eq(String(outcome["battle_id"]), BATTLE_ID)
	assert_eq(String(outcome["player_actor_id"]), "world_player")
	assert_eq(String(outcome["rival_actor_id"]), "world_rival")
	assert_eq(String(outcome["world_player_id"]), "player")
	assert_eq(String(outcome["world_rival_id"]), "npc.qinghe.rival")
	assert_eq(String(outcome["result"]), "player_win")
	assert_eq(int(outcome["player_hp"]), 77)
	assert_eq(int(outcome["player_qi"]), 4)
	assert_eq(int(outcome["rival_hp"]), 0)
	assert_eq(String(first["outcome_hash"]), StateHash.of(outcome))
	assert_eq(String(first["outcome_hash"]), String(second["outcome_hash"]))
	assert_eq(outcome, second["outcome"])
	assert_eq(StateHash.of(world), world_hash_before,
		"projection does not alter the pending world or checkpoint bytes")
	assert_eq(rng.snapshot_cursors(), rng_before,
		"projection does not consume or reseed any named RNG stream")
	var other_terminal := world.duplicate(true)
	var other_state: Dictionary = fixture["battle"].duplicate(true)
	((other_state["actors"] as Dictionary)["world_player"]["stats"] as Dictionary)["hp"] = 76
	_set_checkpoint(other_terminal, other_state)
	var other := Outcome.project(other_terminal)
	assert_true(bool(other.get("ok", false)), String(other.get("diagnostic", "")))
	if bool(other.get("ok", false)):
		assert_ne(String(other["outcome_hash"]), String(first["outcome_hash"]),
			"a distinct terminal checkpoint projects a distinct outcome hash")


func test_terminal_projection_waits_for_released_projectiles_to_drain() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var early_state: Dictionary = fixture["battle"].duplicate(true)
	early_state["projectiles"] = ["synthetic_inflight_projectile"]
	_set_checkpoint(world, early_state)
	assert_true(WorldState.is_valid(world), "the host record remains structurally valid")
	var early := Outcome.project(world)
	assert_false(bool(early.get("ok", true)))
	assert_true(String(early.get("diagnostic", "")).contains("projectiles"))
	var no_result: Dictionary = fixture["battle"].duplicate(true)
	no_result["terminal_result"] = ""
	_set_checkpoint(world, no_result)
	var pending := Outcome.project(world)
	assert_false(bool(pending.get("ok", true)))
	assert_true(String(pending.get("diagnostic", "")).contains("terminal"))


func test_terminal_projection_rejects_forged_win_with_live_rival() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"].duplicate(true)
	var forged: Dictionary = fixture["battle"].duplicate(true)
	var rival: Dictionary = (forged["actors"] as Dictionary)["world_rival"]
	(rival["stats"] as Dictionary)["hp"] = 30
	rival["is_downed"] = false
	rival["downed_tick"] = -1
	_set_checkpoint(world, forged)
	assert_true(WorldState.is_valid(world), "a valid envelope and hash cannot authorize a forged result")
	var rejected := Outcome.project(world)
	assert_false(bool(rejected.get("ok", true)))
	assert_true(String(rejected.get("diagnostic", "")).contains("terminal facts"))


func test_terminal_projection_rejects_objective_and_unreachable_results() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var wrong_objective := world.duplicate(true)
	var objective_state: Dictionary = fixture["battle"].duplicate(true)
	objective_state["objective"] = "escape"
	_set_checkpoint(wrong_objective, objective_state)
	assert_true(WorldState.is_valid(wrong_objective))
	assert_false(bool(Outcome.project(wrong_objective).get("ok", true)),
		"the restored objective must match the pinned defeat setup")
	var forged_escape := world.duplicate(true)
	var escape_state: Dictionary = fixture["battle"].duplicate(true)
	escape_state["terminal_result"] = "escape"
	(escape_state["actors"]["world_player"] as Dictionary)["is_escaped"] = true
	_set_checkpoint(forged_escape, escape_state)
	assert_false(bool(Outcome.project(forged_escape).get("ok", true)),
		"escape cannot terminate a two-actor defeat objective")
	var forged_enemy_win := world.duplicate(true)
	var enemy_win_state: Dictionary = fixture["battle"].duplicate(true)
	enemy_win_state["terminal_result"] = "enemy_win"
	var player_actor: Dictionary = enemy_win_state["actors"]["world_player"]
	var rival_actor: Dictionary = enemy_win_state["actors"]["world_rival"]
	(player_actor["stats"] as Dictionary)["hp"] = 0
	player_actor["is_downed"] = true
	player_actor["downed_tick"] = 5
	(rival_actor["stats"] as Dictionary)["hp"] = 30
	rival_actor["is_downed"] = false
	rival_actor["downed_tick"] = -1
	_set_checkpoint(forged_enemy_win, enemy_win_state)
	assert_false(bool(Outcome.project(forged_enemy_win).get("ok", true)),
		"HitRules cannot emit enemy_win for this two-actor defeat state")


func test_terminal_projectiles_can_down_winner_after_first_result() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var state: Dictionary = fixture["battle"].duplicate(true)
	# This synthetic projectile is already released when the rival falls at tick 5.
	# The actual RT reducer handles its delayed terminal drain at ticks 6 and 7.
	state["projectiles"] = [
		"late_rival_bolt|world_rival|enemy|2|3|-1|0|7|1|1000|1|0|0",
	]
	var step_at_six := BattleStep.step(state, [])
	assert_true(bool(step_at_six.get("ok", false)), String(step_at_six.get("diagnostic", "")))
	if not bool(step_at_six.get("ok", false)):
		return
	var after_six: Dictionary = step_at_six["state"]
	assert_eq(String(after_six["terminal_result"]), "player_win")
	assert_eq(int(after_six["combat_tick"]), 7)
	assert_eq((after_six["projectiles"] as Array).size(), 1)
	var step_at_seven := BattleStep.step(after_six, [])
	assert_true(bool(step_at_seven.get("ok", false)), String(step_at_seven.get("diagnostic", "")))
	if not bool(step_at_seven.get("ok", false)):
		return
	var drained: Dictionary = step_at_seven["state"]
	assert_eq(String(drained["terminal_result"]), "player_win",
		"the RT reducer keeps the first terminal result after projectile impact")
	assert_true((drained["projectiles"] as Array).is_empty())
	assert_true(bool(drained["actors"]["world_player"]["is_downed"]))
	assert_eq(int(drained["actors"]["world_player"]["downed_tick"]), 7)
	var world: Dictionary = fixture["world"].duplicate(true)
	_set_checkpoint(world, drained)
	var projected := Outcome.project(world)
	assert_true(bool(projected.get("ok", false)), String(projected.get("diagnostic", "")))
	if bool(projected.get("ok", false)):
		assert_eq(String(projected["outcome"]["result"]), "player_win")
		assert_eq(int(projected["outcome"]["player_hp"]), 0)


func test_terminal_projection_refuses_changed_checkpoint_and_setup_pins() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	var world: Dictionary = fixture["world"]
	var changed_seed := world.duplicate(true)
	(changed_seed["active_battle"] as Dictionary)["seed"] = SEED + 1
	assert_true(WorldState.is_valid(changed_seed))
	assert_false(bool(Outcome.project(changed_seed).get("ok", true)))
	var changed_content := world.duplicate(true)
	(changed_content["active_battle"] as Dictionary)["content_hash"] = "a".repeat(64)
	assert_true(WorldState.is_valid(changed_content))
	assert_false(bool(Outcome.project(changed_content).get("ok", true)))
	var changed_ruleset := world.duplicate(true)
	(changed_ruleset["active_battle"] as Dictionary)["ruleset_version"] = \
		int((changed_ruleset["active_battle"] as Dictionary)["ruleset_version"]) + 1
	assert_true(WorldState.is_valid(changed_ruleset))
	assert_false(bool(Outcome.project(changed_ruleset).get("ok", true)))
	var changed_scenario := world.duplicate(true)
	(changed_scenario["active_battle"] as Dictionary)["scenario_id"] = \
		"rt.scenario.c02_initial_auto"
	assert_true(WorldState.is_valid(changed_scenario))
	assert_false(bool(Outcome.project(changed_scenario).get("ok", true)))
	var changed_setup := world.duplicate(true)
	var active: Dictionary = changed_setup["active_battle"]
	var setup: Dictionary = active["setup_snapshot"]
	var scenario: Dictionary = setup["scenario"]
	var units: Array = scenario["units"]
	(units[1] as Dictionary)["unit_id"] = "other_rival"
	active["setup_hash"] = StateHash.of(setup)
	assert_true(WorldState.is_valid(changed_setup))
	assert_false(bool(Outcome.project(changed_setup).get("ok", true)),
		"a different authored enemy actor cannot be projected from the old checkpoint")
	var changed_battle := world.duplicate(true)
	var checkpoint_state: Dictionary = fixture["battle"].duplicate(true)
	checkpoint_state["battle_id"] = "rt.battle.qinghe_sparring_000002"
	_set_checkpoint(changed_battle, checkpoint_state)
	assert_false(bool(Outcome.project(changed_battle).get("ok", true)))
	var changed_world := world.duplicate(true)
	changed_world["coin"] = int(changed_world["coin"]) + 1
	assert_false(bool(Outcome.project(changed_world).get("ok", true)),
		"a modified frozen world revision is rejected")


func test_terminal_projection_rejects_fixture_and_experiment_content_paths() -> void:
	var fixture := _synthetic_pending_world()
	assert_true(bool(fixture.get("ok", false)), String(fixture.get("diagnostic", "")))
	if not bool(fixture.get("ok", false)):
		return
	for path: String in [
		"res://labs/combat_rt_lab/data/fixtures/contract_smoke",
		"res://labs/combat_rt_lab/data/ExPeRiMeNtS/b01_world_sparring_duel_v1",
		"res://labs/combat_rt_lab/data/production/../rt_c01_group_decisions",
	]:
		var changed: Dictionary = fixture["world"].duplicate(true)
		(changed["active_battle"] as Dictionary)["content_directory"] = path
		var projected := Outcome.project(changed)
		assert_false(bool(projected.get("ok", true)),
			"nonproduction path cannot become a world terminal outcome: %s" % path)


func _synthetic_pending_world() -> Dictionary:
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
	scenario["units"] = [player, rival]
	scenario["reinforcements"] = []
	var battle_value: Variant = BattleFactory.begin_with_scenario(content, scenario,
		BATTLE_ID, SEED)
	if typeof(battle_value) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "synthetic two-actor RT state failed construction"}
	var battle: Dictionary = battle_value
	battle["combat_tick"] = 6
	battle["terminal_result"] = "player_win"
	var actors: Dictionary = battle["actors"]
	var player_actor: Dictionary = actors["world_player"]
	var rival_actor: Dictionary = actors["world_rival"]
	(player_actor["stats"] as Dictionary)["hp"] = 77
	(player_actor["stats"] as Dictionary)["qi"] = 4
	(rival_actor["stats"] as Dictionary)["hp"] = 0
	rival_actor["is_downed"] = true
	rival_actor["downed_tick"] = 5
	var world: Dictionary = WorldState.new_game(127)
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
	_set_checkpoint(world, battle)
	if not WorldState.is_valid(world):
		return {"ok": false, "diagnostic": "synthetic pending world failed GameState validation"}
	return {"ok": true, "world": world, "battle": battle}


func _set_checkpoint(world: Dictionary, battle: Dictionary) -> void:
	var captured := SnapshotCodec.capture_checkpoint(battle)
	if not bool(captured.get("ok", false)):
		return
	(world[WorldState.ACTIVE_BATTLE_KEY] as Dictionary)["checkpoint_payload"] = \
		SnapshotCodec.encode_checkpoint(captured["checkpoint"])
