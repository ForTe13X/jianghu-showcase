extends GutTest
## C01 net card applies a bounded root only when its projectile reaches a target.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const NET_SKILL_ID := "rt.skill.c01_snare_net"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Reducer = preload("res://core/reducer.gd")


func test_c01_net_projectile_roots_on_contact_and_survives_owner_interrupt() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, "rt.battle.c01_net_test", 27)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	# Fixture placement puts a legal opposing target in the netter's clear leftward lane.
	state["occupancy"].erase("1,5=companion")
	state["occupancy"].append("5,5=companion")
	state["actors"]["companion"]["cell_x"] = 5
	state["actors"]["companion"]["cell_y"] = 5
	state["phase"] = "action"
	var net_skill: RtSkillDef = content["skills"][NET_SKILL_ID] as RtSkillDef
	assert_not_null(net_skill)
	if net_skill == null:
		return
	assert_true(RtSkillDef.effects_are_supported(net_skill.effects))
	assert_false(RtSkillDef.effects_are_supported([{"kind": "slow", "duration_ticks": 60}]))
	var started: Dictionary = ActionRules.start_skill_deltas(state, "netter", "companion",
		"c01_net", net_skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	state = Reducer.apply(state, started["deltas"])
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	var launch: Dictionary = ActionRules.advance_phases(state, 14)
	state = Reducer.apply(state, launch["deltas"])
	assert_eq(state["projectiles"].size(), 1, "net card should become an independent projectile")
	var control: Dictionary = ActionRules.resolve_hard_control_requests(state,
		{"netter": {"duration": 6, "sources": ["test_interrupt"], "action_ids": []}}, 14)
	state = Reducer.apply(state, control["deltas"])
	var impact: Dictionary = HitRules.resolve_tick(state, 15)
	assert_true(bool(impact.get("ok", false)))
	if not bool(impact.get("ok", false)):
		return
	state = impact["state"]
	assert_true(state["projectiles"].is_empty(), "the projectile should be consumed on contact")
	assert_eq(int(state["actors"]["companion"]["root_until_tick"]), 75,
		"root lasts 60 ticks from impact, even after the netter is interrupted")
	var root_event := false
	for event: Dictionary in impact["events"]:
		if String(event.get("kind", "")) == "root_started" \
				and String(event.get("actor_id", "")) == "companion":
			root_event = true
	assert_true(root_event, "the hit trace must identify the rooted target")
	state["combat_tick"] = 16
	var move_attempt: Dictionary = BattleStep.step(state, [{
		"schema_version": 1, "battle_id": state["battle_id"], "delivery_tick": 16,
		"seq": 0, "request_id": "root_move", "actor_id": "companion",
		"source": "manual", "kind": "move", "payload": {"cell": [5, 4]}}])
	assert_true(bool(move_attempt.get("ok", false)))
	if bool(move_attempt.get("ok", false)):
		assert_false(bool(move_attempt["state"]["actors"]["companion"]["is_moving"]),
			"root should deny the companion's retreat move")
		assert_has(move_attempt["diagnostics"], "rooted actor companion cannot move")
