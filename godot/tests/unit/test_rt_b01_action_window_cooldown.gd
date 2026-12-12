extends GutTest
## RT skill cooldowns count the actor's future foreground-action windows.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Reducer = preload("res://core/reducer.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


func test_zero_default_preserves_existing_skill_and_battle_state_shapes() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var legacy_skill: RtSkillDef = content["skills"].values()[0]
	assert_eq(legacy_skill.cooldown_action_windows, 0)
	assert_false(legacy_skill.to_dict().has("cooldown_action_windows"),
		"old skill bundles keep their canonical serialized shape")
	var state: Dictionary = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_cooldown_legacy_shape", 31)
	assert_typeof(state, TYPE_DICTIONARY)
	if state.is_empty():
		return
	assert_false(state["actors"]["hero"]["deck_state"].has("skill_cooldown_windows"),
		"decks without a nonzero cooldown do not gain new checkpoint state")


func test_hard_control_exit_opens_one_cooldown_window() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Dictionary = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_cooldown_hard_control", 31)
	assert_typeof(state, TYPE_DICTIONARY)
	if state.is_empty():
		return
	var hero: Dictionary = state["actors"]["hero"]
	hero["action_phase"] = "hard_cc"
	hero["action_id"] = "stun_cooldown_test"
	hero["hard_cc_until_tick"] = 3
	hero["deck_state"]["skill_cooldown_windows"] = ["rt.skill.b01_hard_control|2"]

	state = _advance(state, 2)
	assert_eq(state["actors"]["hero"]["action_phase"], "hard_cc")
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"],
		["rt.skill.b01_hard_control|2"], "cooldown waits until hard control ends")
	state = _advance(state, 3)
	assert_eq(state["actors"]["hero"]["action_phase"], "idle")
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"],
		["rt.skill.b01_hard_control|1"], "ending hard control opens one future actor window")
	state = _advance(state, 4)
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"],
		["rt.skill.b01_hard_control|1"], "an idle actor does not consume additional windows")


func test_nonzero_cooldown_blocks_until_the_nth_future_actor_window() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var baseline: Dictionary = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_cooldown_baseline", 31)
	var hero_deck_state: Dictionary = baseline["actors"]["hero"]["deck_state"]
	var skill_id := String(hero_deck_state["skill_by_instance"].values()[0])
	var source_skill: RtSkillDef = content["skills"][skill_id]
	var cooldown_raw := source_skill.to_dict()
	cooldown_raw["cooldown_action_windows"] = 2
	cooldown_raw["action_kind"] = "attack"
	cooldown_raw["shape"] = "single_adjacent"
	cooldown_raw["range_cells"] = 1
	cooldown_raw["startup_ticks"] = 1
	cooldown_raw["active_ticks"] = 1
	cooldown_raw["recovery_ticks"] = 0
	cooldown_raw["counter_window"] = []
	cooldown_raw["can_counter"] = false
	cooldown_raw["qi_cost"] = 0
	cooldown_raw["damage"] = 1
	cooldown_raw["poise_damage"] = 0
	cooldown_raw["effects"] = []
	var cooldown_skill := RtSkillDef.from_dict(cooldown_raw, content["rulesets"].values()[0])
	assert_not_null(cooldown_skill)
	if cooldown_skill == null:
		return
	assert_eq(cooldown_skill.cooldown_action_windows, 2)
	assert_eq(cooldown_skill.to_dict().get("cooldown_action_windows"), 2)
	content["skills"][skill_id] = cooldown_skill

	var state: Dictionary = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_cooldown_windows", 31)
	state["occupancy"].erase("1,3=hero")
	state["occupancy"].erase("6,5=netter")
	state["occupancy"].append("4,5=hero")
	state["occupancy"].append("4,4=netter")
	state["actors"]["hero"]["cell_x"] = 4
	state["actors"]["hero"]["cell_y"] = 5
	state["actors"]["netter"]["cell_x"] = 4
	state["actors"]["netter"]["cell_y"] = 4
	state["phase"] = "action"
	assert_true(state["actors"]["hero"]["deck_state"].has("skill_cooldown_windows"))
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"], [])
	var deck_cursor := String(state["actors"]["hero"]["deck_rng_cursor"])
	var effect_cursor := String(state["actors"]["hero"]["effect_rng_cursor"])

	var started := ActionRules.start_skill_deltas(state, "hero", "netter", "cooldown_start", cooldown_skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	state = _apply(state, started["deltas"])
	var entry := "%s|2" % skill_id
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"], [entry])

	state = _advance(state, 1)
	assert_eq(state["actors"]["hero"]["action_phase"], "active")
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"], [entry],
		"elapsed RT ticks do not decrement an action-window cooldown")
	state = _advance(state, 2)
	assert_eq(state["actors"]["hero"]["action_phase"], "idle")
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"], ["%s|1" % skill_id],
		"the first future actor window decrements before its skill checks")
	state["combat_tick"] = 2
	var blocked := ActionRules.start_skill_deltas(state, "hero", "netter", "cooldown_blocked", cooldown_skill)
	assert_true(blocked["deltas"].is_empty())
	assert_true(String(blocked.get("diagnostic", "")).contains("cooling down"))

	var followup_skill := RtSkillDef.from_dict(_skill_raw(), content["rulesets"].values()[0])
	assert_not_null(followup_skill)
	if followup_skill == null:
		return
	var followup := ActionRules.start_skill_deltas(state, "hero", "netter", "followup", followup_skill)
	assert_false(followup["deltas"].is_empty(), String(followup.get("diagnostic", "")))
	state = _apply(state, followup["deltas"])
	state = _advance(state, 3)
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"], ["%s|1" % skill_id])
	state = _advance(state, 4)
	assert_eq(state["actors"]["hero"]["action_phase"], "idle")
	assert_eq(state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"], [],
		"the second future actor window clears a two-window cooldown")
	state["combat_tick"] = 4

	var ready := ActionRules.start_skill_deltas(state, "hero", "netter", "cooldown_ready", cooldown_skill)
	assert_false(ready["deltas"].is_empty(), String(ready.get("diagnostic", "")))
	state = _apply(state, ready["deltas"])
	assert_eq(String(state["actors"]["hero"]["deck_rng_cursor"]), deck_cursor)
	assert_eq(String(state["actors"]["hero"]["effect_rng_cursor"]), effect_cursor)
	var checkpoint := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(checkpoint.get("ok", false)), String(checkpoint.get("diagnostic", "")))
	var encoded := SnapshotCodec.encode_checkpoint(checkpoint.get("checkpoint", {}))
	var restored := SnapshotCodec.decode_checkpoint(encoded, content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if bool(restored.get("ok", false)):
		assert_eq(restored["state"]["actors"]["hero"]["deck_state"]["skill_cooldown_windows"],
			state["actors"]["hero"]["deck_state"]["skill_cooldown_windows"],
			"checkpoint round-trip preserves the active cooldown ledger")


func _advance(state: Dictionary, tick: int) -> Dictionary:
	var phase_update := ActionRules.advance_phases(state, tick)
	return _apply(state, phase_update["deltas"])


func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	var next_state: Variant = Reducer.apply(state, deltas)
	assert_typeof(next_state, TYPE_DICTIONARY)
	return next_state if typeof(next_state) == TYPE_DICTIONARY else state


func _skill_raw() -> Dictionary:
	return {"schema_version": 2, "id": "rt.skill.b01_cooldown_followup",
		"display_name": "Cooldown Follow-up", "action_kind": "attack", "qi_cost": 0,
		"startup_ticks": 1, "active_ticks": 1, "recovery_ticks": 0,
		"counter_window": [], "can_counter": false, "damage": 1, "poise_damage": 0,
		"shape": "single_adjacent", "range_cells": 1, "rarity": "standard", "effects": []}
