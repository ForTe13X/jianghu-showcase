extends GutTest
## AC-35: a released crossbow technique remains live after its archer is interrupted.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Reducer = preload("res://core/reducer.gd")


func test_released_heart_arrow_hits_after_archer_is_interrupted() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.c01_ac35_arrow_interrupt", 35)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	_relocate_actor(state, "hero", 1, 0)
	_relocate_actor(state, "archer", 6, 0)
	state["phase"] = "action"
	var skill: Variant = content["skills"].get("rt.skill.causeway_heart_arrow", null)
	assert_not_null(skill, "use the C01 archer's shipped heart-arrow skill")
	if skill == null:
		return
	assert_eq(String(skill.shape), "line_projectile")
	var hero_hp_before := int(state["actors"]["hero"]["stats"]["hp"])
	var started := ActionRules.start_skill_deltas(state, "archer", "hero",
		"c01_heart_arrow", skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return
	state = _apply(state, started["deltas"])

	# Advance to the actual release window; the row is clear of blockers.
	var release_tick := int(skill.startup_ticks)
	var phase := ActionRules.advance_phases(state, release_tick)
	state = _apply(state, phase["deltas"])
	var launch := HitRules.resolve_tick(state, release_tick)
	assert_true(bool(launch.get("ok", false)), String(launch.get("diagnostic", "")))
	if not bool(launch.get("ok", false)):
		return
	state = launch["state"]
	assert_eq(state["projectiles"].size(), 1,
		"the crossbow technique has been emitted before the interruption")
	if state["projectiles"].is_empty():
		return
	var released_projectile_id := String(state["projectiles"][0]).split("|", false)[0]
	var archer_action_id := String(state["actors"]["archer"]["action_id"])

	var interrupted := ActionRules.resolve_hard_control_requests(state,
		{"archer": {"duration": 8, "sources": ["ac35_test"],
		"action_ids": [archer_action_id]}}, release_tick)
	state = _apply(state, interrupted["deltas"])
	assert_eq(String(state["actors"]["archer"]["action_phase"]), "hard_cc")
	assert_eq(state["projectiles"].size(), 1,
		"interrupting the source does not cancel the already released projectile")
	assert_eq(String(state["projectiles"][0]).split("|", false)[0], released_projectile_id)

	var impact_events: Array = []
	for tick in range(release_tick + 1, release_tick + 10):
		var next_phase := ActionRules.advance_phases(state, tick)
		state = _apply(state, next_phase["deltas"])
		var impact := HitRules.resolve_tick(state, tick)
		assert_true(bool(impact.get("ok", false)), String(impact.get("diagnostic", "")))
		if not bool(impact.get("ok", false)):
			return
		state = impact["state"]
		impact_events.append_array(impact.get("events", []))
		if state["projectiles"].is_empty():
			break

	var arrow_hit := false
	for event_value in impact_events:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "hit" \
				and String(event.get("attacker_id", "")) == "archer" \
				and String(event.get("target_id", "")) == "hero":
			arrow_hit = true
	assert_true(arrow_hit, "the released heart arrow resolves its hit after archer interruption")
	assert_lt(int(state["actors"]["hero"]["stats"]["hp"]), hero_hp_before)
	assert_true(state["projectiles"].is_empty(), "the projectile is removed after its normal impact")
	assert_eq(String(state["actors"]["archer"]["action_phase"]), "hard_cc",
		"projectile resolution is independent from the interrupted archer's action")


func _relocate_actor(state: Dictionary, actor_id: String, cell_x: int, cell_y: int) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase("%d,%d=%s" % [actor["cell_x"], actor["cell_y"], actor_id])
	actor["cell_x"] = cell_x
	actor["cell_y"] = cell_y
	state["occupancy"].append("%d,%d=%s" % [cell_x, cell_y, actor_id])
	state["occupancy"].sort()


func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	var next_state: Variant = Reducer.apply(state, deltas)
	assert_typeof(next_state, TYPE_DICTIONARY)
	return next_state if typeof(next_state) == TYPE_DICTIONARY else state
