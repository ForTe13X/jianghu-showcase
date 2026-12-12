extends GutTest
## Adjacent-all attacks select opponents from live cardinal neighbors at contact.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const SkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Reducer = preload("res://core/reducer.gd")


func test_contact_positions_select_cardinal_enemies_each_target_once() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_adjacent_all_contact", 61)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	_place_test_formation(state)
	state["phase"] = "action"
	var ruleset = content["rulesets"].values()[0]
	var skill = SkillDef.from_dict(_skill_raw(), ruleset)
	assert_not_null(skill)
	if skill == null:
		return
	var archer_hp_before_first := int(state["actors"]["archer"]["stats"]["hp"])
	var companion_hp_before_first := int(state["actors"]["companion"]["stats"]["hp"])
	var effect_cursor := String(state["actors"]["hero"]["effect_rng_cursor"])
	var deck_cursor := String(state["actors"]["hero"]["deck_rng_cursor"])
	var started := ActionRules.start_skill_deltas(state, "hero", "netter",
		"adjacent_all_contact", skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	state = _apply(state, started["deltas"])

	var first_phase := ActionRules.advance_phases(state, 1)
	state = _apply(state, first_phase["deltas"])
	var first_contact := HitRules.resolve_tick(state, 1)
	assert_true(bool(first_contact.get("ok", false)), String(first_contact.get("diagnostic", "")))
	if not bool(first_contact.get("ok", false)):
		return
	state = first_contact["state"]
	assert_eq(_hero_hit_targets(first_contact["events"]), ["blade", "netter"],
		"the west target is hit although the action began facing north; diagonal and friendly targets are skipped")
	var blade_hp_after_first := int(state["actors"]["blade"]["stats"]["hp"])
	var netter_hp_after_first := int(state["actors"]["netter"]["stats"]["hp"])
	assert_eq(int(state["actors"]["archer"]["stats"]["hp"]), archer_hp_before_first)
	assert_eq(int(state["actors"]["companion"]["stats"]["hp"]), companion_hp_before_first)

	_relocate_actor(state, "netter", 6, 5)
	_relocate_actor(state, "companion", 4, 4)
	_relocate_actor(state, "archer", 5, 3)
	state["combat_tick"] = 1
	var second_phase := ActionRules.advance_phases(state, 2)
	state = _apply(state, second_phase["deltas"])
	assert_eq(String(state["actors"]["hero"]["action_phase"]), "active")
	var second_contact := HitRules.resolve_tick(state, 2)
	assert_true(bool(second_contact.get("ok", false)), String(second_contact.get("diagnostic", "")))
	if not bool(second_contact.get("ok", false)):
		return
	state = second_contact["state"]
	assert_eq(_hero_hit_targets(second_contact["events"]), ["archer"],
		"a new contact target is found live while prior targets remain protected by the per-action ledger")
	assert_eq(int(state["actors"]["blade"]["stats"]["hp"]), blade_hp_after_first)
	assert_eq(int(state["actors"]["netter"]["stats"]["hp"]), netter_hp_after_first)
	assert_lt(int(state["actors"]["archer"]["stats"]["hp"]), archer_hp_before_first)
	assert_eq(int(state["actors"]["companion"]["stats"]["hp"]), companion_hp_before_first)
	assert_eq(String(state["actors"]["hero"]["effect_rng_cursor"]), effect_cursor,
		"area target enumeration adds no effect RNG draws")
	assert_eq(String(state["actors"]["hero"]["deck_rng_cursor"]), deck_cursor,
		"area target enumeration adds no deck RNG draws")


func test_adjacent_all_requires_exactly_one_cell_range() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_adjacent_all_range", 61)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	_place_test_formation(state)
	state["phase"] = "action"
	var raw := _skill_raw()
	raw["range_cells"] = 2
	var skill = SkillDef.from_dict(raw, content["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null:
		return
	var started := ActionRules.start_skill_deltas(state, "hero", "netter",
		"adjacent_all_range", skill)
	assert_true(started["deltas"].is_empty())
	assert_true(String(started.get("diagnostic", "")).contains("unsupported or invalid"))


func _place_test_formation(state: Dictionary) -> void:
	var cells := {
		"hero": Vector2i(4, 3),
		"netter": Vector2i(4, 2),
		"blade": Vector2i(3, 3),
		"archer": Vector2i(5, 2),
		"companion": Vector2i(5, 3),
	}
	state["occupancy"] = []
	for actor_id_value in cells:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var cell: Vector2i = cells[actor_id]
		actor["cell_x"] = cell.x
		actor["cell_y"] = cell.y
		state["occupancy"].append("%d,%d=%s" % [cell.x, cell.y, actor_id])
	state["occupancy"].sort()


func _relocate_actor(state: Dictionary, actor_id: String, cell_x: int, cell_y: int) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase("%d,%d=%s" % [actor["cell_x"], actor["cell_y"], actor_id])
	actor["cell_x"] = cell_x
	actor["cell_y"] = cell_y
	state["occupancy"].append("%d,%d=%s" % [cell_x, cell_y, actor_id])
	state["occupancy"].sort()


func _hero_hit_targets(events: Array) -> Array[String]:
	var targets: Array[String] = []
	for event_value in events:
		var event: Dictionary = event_value
		if String(event.get("attacker_id", "")) == "hero" \
				and String(event.get("kind", "")) in ["hit", "blocked"]:
			targets.append(String(event["target_id"]))
	return targets


func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	var next_state: Variant = Reducer.apply(state, deltas)
	assert_typeof(next_state, TYPE_DICTIONARY)
	return next_state if typeof(next_state) == TYPE_DICTIONARY else state


func _skill_raw() -> Dictionary:
	return {"schema_version": 2, "id": "rt.skill.b01_adjacent_all_probe",
		"display_name": "Adjacent All Probe", "action_kind": "attack", "qi_cost": 0,
		"startup_ticks": 1, "active_ticks": 2, "recovery_ticks": 0,
		"counter_window": [], "can_counter": false, "damage": 1, "poise_damage": 0,
		"shape": "adjacent_all", "range_cells": 1, "rarity": "standard", "effects": []}
