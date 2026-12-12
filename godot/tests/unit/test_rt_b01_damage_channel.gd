extends GutTest
## RT action channel support preserves legacy skill bundles and follows hits through projectiles.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Reducer = preload("res://core/reducer.gd")


func test_legacy_skill_defaults_to_physical_without_changing_its_canonical_dict() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var raw := _skill_raw("single_adjacent", "")
	var skill := RtSkillDef.from_dict(raw, content["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null:
		return
	assert_eq(skill.damage_channel, "physical")
	assert_eq(skill.schema_version, 2)
	assert_eq(skill.to_dict(), raw,
		"a parsed schema-v2 skill round-trips without acquiring later-schema fields")
	assert_false(skill.to_dict().has("damage_channel"),
		"an old schema-v2 skill keeps its prior canonical shape and content pin")


func test_skill_rejects_an_unregistered_damage_channel() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var raw := _skill_raw("single_adjacent", "arcane")
	var rejected := RtSkillDef.from_dict(raw, content["rulesets"].values()[0])
	assert_push_error("skill.damage_channel")
	assert_null(rejected)


func test_internal_channel_halves_mapped_defense_for_melee_and_projectile_hits() -> void:
	var melee := _resolve_skill_hit("internal", "single_adjacent", "melee")
	assert_eq(int(melee.get("damage", -1)), 27,
		"24 base + 4 attack - floor(2 mapped defense / 2) = 27")
	var projectile := _resolve_skill_hit("internal", "line_projectile", "projectile")
	assert_eq(int(projectile.get("damage", -1)), 27,
		"projectile serialization preserves the same channel-specific mitigation")


func test_physical_channel_retains_the_existing_flat_defense_formula() -> void:
	var physical := _resolve_skill_hit("", "single_adjacent", "physical")
	assert_eq(int(physical.get("damage", -1)), 26,
		"24 base + 4 attack - 2 defense preserves the old physical result")


func _resolve_skill_hit(channel: String, shape: String, label: String) -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return {}
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_damage_channel_%s" % label, 31)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return {}
	state["occupancy"].erase("1,3=hero")
	state["occupancy"].erase("6,5=netter")
	state["occupancy"].append("4,5=hero")
	state["occupancy"].append("4,4=netter")
	state["actors"]["hero"]["cell_x"] = 4
	state["actors"]["hero"]["cell_y"] = 5
	state["actors"]["hero"]["stats"]["attack"] = 4
	state["actors"]["netter"]["cell_x"] = 4
	state["actors"]["netter"]["cell_y"] = 4
	state["actors"]["netter"]["stats"]["defense"] = 2
	state["phase"] = "action"
	var raw := _skill_raw(shape, channel)
	var skill := RtSkillDef.from_dict(raw, content["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null:
		return {}
	var started := ActionRules.start_skill_deltas(state, "hero", "netter", label, skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return {}
	state = Reducer.apply(state, started["deltas"])
	var expected_channel := channel if not channel.is_empty() else "physical"
	assert_eq(String(state["actors"]["hero"].get("action_damage_channel", "")), expected_channel)
	var phase := ActionRules.advance_phases(state, 1)
	state = Reducer.apply(state, phase["deltas"])
	if shape == "line_projectile":
		assert_eq(state["projectiles"].size(), 1)
	var impact_tick := 2 if shape == "line_projectile" else 1
	var hit := HitRules.resolve_tick(state, impact_tick)
	assert_true(bool(hit.get("ok", false)), String(hit.get("diagnostic", "")))
	if not bool(hit.get("ok", false)):
		return {}
	for event: Dictionary in hit["events"]:
		if String(event.get("kind", "")) == "hit" and String(event.get("target_id", "")) == "netter":
			return {"damage": int(event.get("damage", -1)), "state": hit["state"]}
	return {}


func _skill_raw(shape: String, channel: String) -> Dictionary:
	var raw := {"schema_version": 2, "id": "rt.skill.b01_damage_channel_test",
		"display_name": "Damage Channel Test", "action_kind": "attack", "qi_cost": 0,
		"startup_ticks": 1, "active_ticks": 1, "recovery_ticks": 0,
		"counter_window": [], "can_counter": false, "damage": 24, "poise_damage": 0,
		"shape": shape, "range_cells": 1, "rarity": "standard", "effects": []}
	if not channel.is_empty():
		raw["damage_channel"] = channel
	return raw
