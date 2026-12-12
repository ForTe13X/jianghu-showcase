extends GutTest
## AC-38: overlapping control sources stay bounded and protection does not erase damage.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Reducer = preload("res://core/reducer.gd")


func test_chained_stun_root_and_poise_break_remain_bounded_without_damage_immunity() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, "rt.battle.c01_control_pressure", 42)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	# Put three opposing sources around one real scenario actor on open cells.
	_place_actor(state, "hero", [4, 4])
	_place_actor(state, "blade", [4, 3])
	_place_actor(state, "archer", [3, 4])
	_place_actor(state, "netter", [5, 4])
	state["actors"]["hero"]["stats"]["poise"] = 1
	state["phase"] = "action"
	var ruleset: RtRulesetDef = content["rulesets"].values()[0]
	var blade_stun := _skill(ruleset, "rt.skill.test_pressure_stun_blade", "stun", 8, 1, 0)
	var archer_stun := _skill(ruleset, "rt.skill.test_pressure_stun_archer", "stun", 12, 1, 0)
	var net_root := _skill(ruleset, "rt.skill.test_pressure_root_netter", "root", 60, 1, 0)
	var blade_followup := _skill(ruleset, "rt.skill.test_pressure_root_poise", "root", 60, 2, 1)
	for skill: RtSkillDef in [blade_stun, archer_stun, net_root, blade_followup]:
		assert_not_null(skill, "all candidate actions must parse through the active C01 ruleset")
		if skill == null:
			return

	state = _start_skill(state, "blade", "hero", "stun_blade", blade_stun)
	state = _start_skill(state, "archer", "hero", "stun_archer", archer_stun)
	state = _start_skill(state, "netter", "hero", "root_netter", net_root)
	var active: Dictionary = ActionRules.advance_phases(state, 1)
	state = Reducer.apply(state, active["deltas"]) as Dictionary
	var first_hits: Dictionary = HitRules.resolve_tick(state, 1)
	assert_true(bool(first_hits.get("ok", false)), String(first_hits.get("diagnostic", "")))
	if not bool(first_hits.get("ok", false)):
		return
	state = first_hits["state"]
	var stun_sources: Array = []
	var accepted_hard_control: Dictionary = {}
	var accepted_root: Dictionary = {}
	for event: Dictionary in first_hits.get("events", []):
		if String(event.get("kind", "")) == "hard_cc_started" \
				and String(event.get("actor_id", "")) == "hero":
			accepted_hard_control = event
		if String(event.get("kind", "")) == "root_started" \
				and String(event.get("actor_id", "")) == "hero":
			accepted_root = event
	assert_eq(accepted_hard_control.get("duration_ticks", -1), 12,
		"simultaneous stuns use the longest accepted duration, not an additive stack")
	stun_sources = accepted_hard_control.get("sources", [])
	assert_eq(stun_sources, ["stun:archer", "stun:blade"])
	assert_eq(int(state["actors"]["hero"]["hard_cc_until_tick"]), 13)
	assert_eq(accepted_root.get("duration_ticks", -1), 60)
	assert_eq(int(state["actors"]["hero"]["root_until_tick"]), 61)

	# The stun expires at its tick boundary, but its protection and the net's root remain.
	var recovered: Dictionary = ActionRules.advance_phases(state, 13)
	state = Reducer.apply(state, recovered["deltas"]) as Dictionary
	assert_eq(String(state["actors"]["hero"]["action_phase"]), "idle")
	var followup_start := ActionRules.start_skill_deltas(state, "blade", "hero",
		"root_plus_poise_break", blade_followup)
	assert_false(followup_start["deltas"].is_empty(), String(followup_start.get("diagnostic", "")))
	if followup_start["deltas"].is_empty():
		return
	state = Reducer.apply(state, followup_start["deltas"]) as Dictionary
	active = ActionRules.advance_phases(state, 14)
	state = Reducer.apply(state, active["deltas"]) as Dictionary
	var hp_before := int(state["actors"]["hero"]["stats"]["hp"])
	var pressure_hit := HitRules.resolve_tick(state, 14)
	assert_true(bool(pressure_hit.get("ok", false)), String(pressure_hit.get("diagnostic", "")))
	if not bool(pressure_hit.get("ok", false)):
		return
	state = pressure_hit["state"]
	assert_lt(int(state["actors"]["hero"]["stats"]["hp"]), hp_before,
		"active protection rejects further control while ordinary hit damage still lands")
	assert_eq(int(state["actors"]["hero"]["stats"]["poise"]), 0,
		"the hit still resolves its poise break")
	assert_eq(int(state["actors"]["hero"]["hard_cc_until_tick"]), 13,
		"the rejected poise-break control does not extend the stun window")
	assert_eq(int(state["actors"]["hero"]["root_until_tick"]), 61,
		"a second source does not extend the active root")
	var rejected_hard_control := false
	var rejected_root := false
	for event: Dictionary in pressure_hit.get("events", []):
		if String(event.get("kind", "")) != "control_rejected" \
				or String(event.get("actor_id", "")) != "hero":
			continue
		if String(event.get("control", "")) == "hard_cc" \
				and String(event.get("reason", "")) == "protected":
			rejected_hard_control = true
		if String(event.get("control", "")) == "root" \
				and String(event.get("reason", "")) == "already_rooted":
			rejected_root = true
	assert_true(rejected_hard_control, "the poise-break rejection reports the active hard-control protection")
	assert_true(rejected_root, "the follow-up net effect reports that its target is already rooted")


func _start_skill(state: Dictionary, actor_id: String, target_id: String,
		request_id: String, skill: RtSkillDef) -> Dictionary:
	var started: Dictionary = ActionRules.start_skill_deltas(state, actor_id, target_id, request_id, skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return {}
	return Reducer.apply(state, started["deltas"]) as Dictionary


func _skill(ruleset: RtRulesetDef, skill_id: String, effect_kind: String,
		duration: int, damage: int, poise_damage: int) -> RtSkillDef:
	var effects: Array = []
	if not effect_kind.is_empty():
		effects.append({"kind": effect_kind, "duration_ticks": duration})
	var raw := {"schema_version": 2, "id": skill_id, "display_name": "Control pressure probe",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false,
		"damage": damage, "poise_damage": poise_damage, "shape": "single_adjacent",
		"range_cells": 1, "rarity": "standard", "effects": effects}
	return RtSkillDef.from_dict(raw, ruleset)


func _place_actor(state: Dictionary, actor_id: String, cell: Array) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	var old_key := "%d,%d=%s" % [int(actor["cell_x"]), int(actor["cell_y"]), actor_id]
	state["occupancy"].erase(old_key)
	state["occupancy"].append("%d,%d=%s" % [int(cell[0]), int(cell[1]), actor_id])
	actor["cell_x"] = int(cell[0])
	actor["cell_y"] = int(cell[1])
