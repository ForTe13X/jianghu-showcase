extends GutTest
## B01: source-pin the detached Jin'gang statline without claiming the source arena.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/pareto_boss_elemental.json"
const STATUS_PATH := "res://labs/combat_lab/data/statuses/jingang_bufang.json"
const LOADOUT_PATH := "res://labs/combat_lab/data/loadouts/boss_jingang.json"
const SKILL_PATH := "res://labs/combat_lab/data/skills/pudao_kan.json"
const SCENARIO_ID := "rt.scenario.b01_jingang_source_statline_detached"
const BOSS_DECK_ID := "rt.deck.b01_jingang_source_statline"
const JINGANG_STATUS_ID := "status.qinghe.jingang_bufang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const CoreReducer = preload("res://core/reducer.gd")


func test_detached_boss_profile_maps_supported_fields_and_keeps_gaps_explicit() -> void:
	var encounter := _read_json(ENCOUNTER_PATH)
	var status := _read_json(STATUS_PATH)
	var loadout := _read_json(LOADOUT_PATH)
	var skill := _read_json(SKILL_PATH)
	assert_false(encounter.is_empty(), "the source encounter must load")
	assert_false(status.is_empty(), "the source boss status must load")
	assert_false(loadout.is_empty(), "the source boss loadout must load")
	assert_false(skill.is_empty(), "the source boss card must load")
	if encounter.is_empty() or status.is_empty() or loadout.is_empty() or skill.is_empty():
		return

	var source_boss := _find_dict(encounter.get("units", []), "id", "boss")
	var source_player := _find_dict(encounter.get("units", []), "id", "player")
	var source_character: Dictionary = source_boss.get("character", {})
	var source_stats: Dictionary = source_character.get("stats", {})
	assert_eq(String(source_character.get("id", "")), "npc.qinghe.boss_jingang")
	assert_eq(int(source_player.get("qi_regen", 0)), 6)
	assert_eq(int(source_boss.get("qi_regen", 0)), 4)
	assert_false(source_stats.has("poise"), "legacy world source has no poise stat")
	assert_eq(String(loadout.get("stance", "")), "kill",
		"the source's neutral stance treatment is covered by the real ActionExecutor test")
	assert_eq(String(loadout.get("passive_id", "")), "")
	assert_eq(String(loadout.get("slots", [])[0].get("skill_id", "")), String(skill.get("id", "")))

	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY, "detached bundle loads through the RT content loader")
	if typeof(content) != TYPE_DICTIONARY:
		return
	assert_true(content["scenarios"].has(SCENARIO_ID))
	assert_true(content["decks"].has(BOSS_DECK_ID))
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_jingang_source_statline_test", 71902)
	assert_typeof(state_value, TYPE_DICTIONARY, "the detached source statline scenario initializes")
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var actor: Dictionary = state["actors"]["world_boss_jingang"]
	assert_eq(String(actor.get("control_mode", "")), "npc",
		"the detached boss keeps the existing RT NPC policy; source kill adds no override")
	var mapped_stats: Dictionary = actor["stats"]
	assert_eq(int(mapped_stats["hp"]), int(source_stats["hp"]))
	assert_eq(int(mapped_stats["hp_max"]), int(source_stats["hp"]))
	assert_eq(int(mapped_stats["qi"]), int(source_stats["inner"]))
	assert_eq(int(mapped_stats["qi_max"]), int(source_stats["inner"]))
	assert_eq(int(mapped_stats["attack"]), floori(float(source_stats["attack"]) / 5.0))
	assert_eq(int(mapped_stats["defense"]), floori(float(source_stats["defense"]) / 5.0))
	assert_eq(int(mapped_stats["evasion"]), int(source_stats["evasion"]))
	assert_eq(int(mapped_stats["speed"]), int(source_stats["speed"]))
	assert_eq(int(mapped_stats["poise"]), 35, "35 is owner-approved candidate tuning, not source data")
	assert_eq(int(actor.get("qi_regen_per_legacy_turn", -1)), int(source_boss["qi_regen"]))
	assert_eq(actor.get("source_status_ids", []), [JINGANG_STATUS_ID])
	var control_toughness: Dictionary = actor.get("control_toughness_profile", {})
	var source_toughness: Dictionary = status.get("control_toughness", {})
	assert_eq(control_toughness, {
		"source_status_id": JINGANG_STATUS_ID,
		"threshold": int(source_toughness.get("threshold", -1)),
		"gain_per_attempt": int(source_toughness.get("gain_per_attempt", -1)),
		"decay_per_legacy_turn": int(source_toughness.get("decay_per_turn", -1)),
	})
	assert_eq(int(actor.get("control_toughness_meter", -1)), 0,
		"the source status starts with an empty candidate meter")
	var mapped_resists: Dictionary = actor.get("element_resists_bp", {})
	var source_resists: Dictionary = status.get("resists", {})
	assert_eq(float(mapped_resists.get("thunder", 0.0)),
		float(source_resists.get("thunder", 0.0)))
	assert_eq(int(actor.get("flat_damage_reduction", -1)), int(status.get("flat_reduction", -2)))

	var deck_state: Dictionary = actor["deck_state"]
	var cards_by_instance: Dictionary = deck_state["skill_by_instance"]
	assert_eq(cards_by_instance.size(), loadout.get("slots", []).size() * 2,
		"candidate frequency is two instances per unique source slot skill")
	for instance_id_value in cards_by_instance:
		assert_eq(String(cards_by_instance[instance_id_value]), "rt.skill.world_candidate_pudao_kan")
	assert_eq(int(state["ruleset"].get("legacy_turn_ticks", 0)), 30)
	assert_eq(int(state["actors"]["world_player"].get("qi_regen_per_legacy_turn", -1)),
		int(source_player["qi_regen"]))
	var observation: Dictionary = RtObservationRules.observe(state, "world_player")
	assert_eq(int(observation.get("schema_version", 0)), 8)
	assert_eq(int(observation.get("legacy_turn_ticks", 0)), 30)
	var observed_boss := _find_dict(observation.get("actors", []), "actor_id", "world_boss_jingang")
	assert_eq(int(observed_boss.get("control_toughness_meter", -1)), 0)
	assert_eq(int(source_character.get("statuses", [])[0].get("duration", 0)), -1,
		"the source status is permanent for this encounter")
	assert_eq(String(encounter.get("topology_id", "")), "topology.arena.standoff",
		"the source arena is retained as provenance but not projected onto the open RT board")


func test_source_turn_qi_and_control_toughness_decay_follow_30_tick_candidate() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_source_turn_effects_test", 71902)
	assert_typeof(initial_value, TYPE_DICTIONARY)
	if typeof(initial_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = initial_value
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["combat_tick"] = 30
	state["next_draft_tick"] = 600
	state["actors"]["world_player"]["control_mode"] = "manual"
	state["actors"]["world_boss_jingang"]["control_mode"] = "manual"
	state["actors"]["world_player"]["stats"]["qi"] = 10
	state["actors"]["world_boss_jingang"]["stats"]["qi"] = 10
	state["actors"]["world_boss_jingang"]["control_toughness_meter"] = 35
	var rng_before := _actor_rng_cursors(state)
	var first := BattleStep.step(state, [])
	assert_true(bool(first.get("ok", false)), str(first.get("diagnostics", [])))
	if not bool(first.get("ok", false)):
		return
	state = first["state"]
	assert_eq(int(state["combat_tick"]), 31)
	assert_eq(int(state["actors"]["world_player"]["stats"]["qi"]), 16)
	assert_eq(int(state["actors"]["world_boss_jingang"]["stats"]["qi"]), 14)
	assert_eq(int(state["actors"]["world_boss_jingang"]["control_toughness_meter"]), 20)
	var player_regen := _find_event(first["events"], "qi_regenerated", "world_player")
	var boss_regen := _find_event(first["events"], "qi_regenerated", "world_boss_jingang")
	var decay := _find_event(first["events"], "control_toughness_decayed", "world_boss_jingang")
	assert_eq(String(player_regen.get("source", "")), "legacy_turn_source_candidate_v1")
	assert_eq(int(player_regen.get("amount", -1)), 6)
	assert_eq(int(boss_regen.get("amount", -1)), 4)
	assert_eq(int(decay.get("interval_ticks", 0)), 30)
	assert_eq(int(decay.get("decay", 0)), 15)
	assert_eq(_actor_rng_cursors(state), rng_before,
		"the source-turn effects are deterministic and do not move RNG cursors")
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var restored := SnapshotCodec.restore_checkpoint(captured["checkpoint"], content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	state = restored["state"]
	var between_turns := BattleStep.step(state, [])
	assert_true(bool(between_turns.get("ok", false)), str(between_turns.get("diagnostics", [])))
	if not bool(between_turns.get("ok", false)):
		return
	state = between_turns["state"]
	assert_eq(int(state["actors"]["world_player"]["stats"]["qi"]), 16,
		"the 30-tick profile does not regenerate Qi on adjacent RT ticks")
	assert_true(_find_event(between_turns["events"], "qi_regenerated", "world_player").is_empty())
	assert_true(_find_event(between_turns["events"], "control_toughness_decayed",
		"world_boss_jingang").is_empty())
	for _tick in range(28):
		var between_steps := BattleStep.step(state, [])
		assert_true(bool(between_steps.get("ok", false)), str(between_steps.get("diagnostics", [])))
		if not bool(between_steps.get("ok", false)):
			return
		state = between_steps["state"]
	assert_eq(int(state["combat_tick"]), 60)
	var second := BattleStep.step(state, [])
	assert_true(bool(second.get("ok", false)), str(second.get("diagnostics", [])))
	if not bool(second.get("ok", false)):
		return
	state = second["state"]
	assert_eq(int(state["actors"]["world_player"]["stats"]["qi"]), 22)
	assert_eq(int(state["actors"]["world_boss_jingang"]["stats"]["qi"]), 18)
	assert_eq(int(state["actors"]["world_boss_jingang"]["control_toughness_meter"]), 5)
	assert_eq(_actor_rng_cursors(state), rng_before,
		"repeated source-turn effects preserve the existing RNG streams")


func test_source_turn_effects_cap_qi_and_floor_toughness_at_zero() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_source_turn_saturation_test", 71902)
	assert_typeof(initial_value, TYPE_DICTIONARY)
	if typeof(initial_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = initial_value
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["combat_tick"] = 30
	state["next_draft_tick"] = 600
	for actor_id_value in state["actors"]:
		state["actors"][actor_id_value]["control_mode"] = "manual"
	var ruleset: Dictionary = state["ruleset"]
	assert_eq(int(ruleset.get("legacy_turn_ticks", 0)), 30)
	var player: Dictionary = state["actors"]["world_player"]
	var boss: Dictionary = state["actors"]["world_boss_jingang"]
	var player_qi_cap := mini(int(player["stats"]["qi_max"]), int(ruleset["qi_cap"]))
	var boss_qi_cap := mini(int(boss["stats"]["qi_max"]), int(ruleset["qi_cap"]))
	player["stats"]["qi"] = player_qi_cap - 2
	boss["stats"]["qi"] = boss_qi_cap - 1
	boss["control_toughness_meter"] = 5
	var rng_before := _actor_rng_cursors(state)
	var result := BattleStep.step(state, [])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	state = result["state"]
	assert_eq(int(state["actors"]["world_player"]["stats"]["qi"]), player_qi_cap)
	assert_eq(int(state["actors"]["world_boss_jingang"]["stats"]["qi"]), boss_qi_cap)
	assert_eq(int(state["actors"]["world_boss_jingang"]["control_toughness_meter"]), 0)
	assert_eq(int(_find_event(result["events"], "qi_regenerated", "world_player").get("amount", -1)), 2)
	assert_eq(int(_find_event(result["events"], "qi_regenerated", "world_boss_jingang").get("amount", -1)), 1)
	var decay_event := _find_event(result["events"], "control_toughness_decayed",
		"world_boss_jingang")
	assert_eq(int(decay_event.get("meter_before", -1)), 5)
	assert_eq(int(decay_event.get("meter_after", -1)), 0)
	assert_eq(int(decay_event.get("decay", -1)), 15,
		"the event retains the configured per-turn decay even when zero flooring limits the applied amount")
	assert_eq(_actor_rng_cursors(state), rng_before,
		"capped Qi and floored toughness preserve the existing RNG streams")


func test_source_turn_effects_run_before_a_draft_opening_at_the_same_boundary() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_source_turn_draft_boundary_test", 71902)
	assert_typeof(initial_value, TYPE_DICTIONARY)
	if typeof(initial_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = initial_value
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	for actor_id_value in state["actors"]:
		var actor_id := String(actor_id_value)
		var deck_state: Dictionary = state["actors"][actor_id]["deck_state"]
		deck_state["draw"].append_array(deck_state["candidates"])
		deck_state["candidates"] = []
	state["combat_tick"] = 30
	state["next_draft_tick"] = 30
	state["actors"]["world_player"]["control_mode"] = "manual"
	state["actors"]["world_boss_jingang"]["control_mode"] = "manual"
	state["actors"]["world_player"]["stats"]["qi"] = 10
	state["actors"]["world_boss_jingang"]["stats"]["qi"] = 10
	state["actors"]["world_boss_jingang"]["control_toughness_meter"] = 35
	var result := BattleStep.step(state, [])
	assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
	if not bool(result.get("ok", false)):
		return
	var next_state: Dictionary = result["state"]
	assert_eq(String(next_state["phase"]), "draft")
	assert_eq(int(next_state["combat_tick"]), 30,
		"the draft opens on the boundary tick after its source-turn effects are applied")
	assert_eq(int(next_state["actors"]["world_player"]["stats"]["qi"]), 16)
	assert_eq(int(next_state["actors"]["world_boss_jingang"]["stats"]["qi"]), 14)
	assert_eq(int(next_state["actors"]["world_boss_jingang"]["control_toughness_meter"]), 20)
	assert_false(_find_event(result["events"], "qi_regenerated", "world_player").is_empty())
	assert_false(_find_event(result["events"], "control_toughness_decayed",
		"world_boss_jingang").is_empty())


func test_jingang_toughness_resists_first_two_stuns_and_accepts_threshold_attempt() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var initial_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_toughness_attempts_test", 71902)
	assert_typeof(initial_value, TYPE_DICTIONARY)
	if typeof(initial_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = initial_value
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["next_draft_tick"] = 600
	state["actors"]["world_player"]["control_mode"] = "manual"
	state["actors"]["world_boss_jingang"]["control_mode"] = "manual"
	state["actors"]["world_boss_jingang"]["stats"]["evasion"] = 0
	var ruleset: RtRulesetDef = content["rulesets"]["rt.ruleset.b01_oneshot_detached_v1"]
	var stun := RtSkillDef.from_dict({"schema_version": 3,
		"id": "rt.skill.test_source_stun", "display_name": "Source Stun Test",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false, "damage": 0,
		"poise_damage": 0, "shape": "single_adjacent", "range_cells": 1,
		"rarity": "standard", "accuracy_mod_bp": 10000,
		"effects": [{"kind": "stun", "duration_ticks": 60, "chance_bp": 9500}]}, ruleset)
	assert_not_null(stun)
	if stun == null:
		return
	var expected_meters := [40, 80, 0]
	for attempt_index in range(3):
		var start_tick := int(state["combat_tick"])
		var started := ActionRules.start_skill_deltas(state, "world_player",
			"world_boss_jingang", "source_stun_%d" % attempt_index, stun)
		assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
		if started["deltas"].is_empty():
			return
		state = CoreReducer.apply(state, started["deltas"])
		var active := ActionRules.advance_phases(state, start_tick + 1)
		state = CoreReducer.apply(state, active["deltas"])
		var hit := HitRules.resolve_tick(state, start_tick + 1)
		assert_true(bool(hit.get("ok", false)), String(hit.get("diagnostic", "")))
		if not bool(hit.get("ok", false)):
			return
		state = hit["state"]
		var attempt_event := _find_event(hit["events"], "control_toughness_attempt",
			"world_boss_jingang")
		assert_false(attempt_event.is_empty(), "a successful source stun chance must reach the toughness gate")
		assert_eq(int(attempt_event.get("meter_after", -1)), expected_meters[attempt_index])
		assert_eq(bool(attempt_event.get("accepted_by_source_profile", false)), attempt_index == 2)
		var effect_event := _find_event(hit["events"], "skill_effect_resolved", "world_boss_jingang")
		assert_eq(bool(effect_event.get("applied", true)), attempt_index == 2)
		if attempt_index < 2:
			assert_true(bool(effect_event.get("resisted_by_control_toughness", false)))
			assert_eq(String(state["actors"]["world_boss_jingang"]["action_phase"]), "idle")
		else:
			assert_false(bool(effect_event.get("resisted_by_control_toughness", true)))
			assert_eq(String(state["actors"]["world_boss_jingang"]["action_phase"]), "hard_cc")
		var recovery := ActionRules.advance_phases(state, start_tick + 2)
		state = CoreReducer.apply(state, recovery["deltas"])
		state["combat_tick"] = start_tick + 2


func _find_event(events: Array, kind: String, actor_id: String) -> Dictionary:
	for event_value: Variant in events:
		if typeof(event_value) == TYPE_DICTIONARY:
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == kind \
					and String(event.get("actor_id", event.get("target_id", ""))) == actor_id:
				return event
	return {}


func _actor_rng_cursors(state: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for actor_id_value in state.get("actors", {}):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var cursors := {}
		for field: String in ["deck_rng_cursor", "effect_rng_cursor", "hit_rng_cursor"]:
			if actor.has(field):
				cursors[field] = String(actor[field])
		result[actor_id] = cursors
	return result


func _find_dict(values: Variant, key: String, expected: String) -> Dictionary:
	if typeof(values) != TYPE_ARRAY:
		return {}
	for value: Variant in values:
		if typeof(value) == TYPE_DICTIONARY and String(value.get(key, "")) == expected:
			return value
	return {}


func _read_json(path: String) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return {}
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return {}
	return parsed.data
