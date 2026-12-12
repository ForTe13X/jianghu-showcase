extends GutTest
## Closed B01 content staging: compare executable definitions with the live
## source mapper without making a world-entry or balance-approval claim.

const STAGE_DIR := "res://labs/combat_rt_lab/data/rt_b01_qinghe_source_stage_v1"
const EXPERIMENT_DIR := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const SKILL_CATALOG := "res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const DECK_CATALOG := "res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const BASELINE_BUILD := "npc.qinghe.chen_yu"
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const RIVAL_BUILD := "npc.qinghe.rival"
const BASELINE_SCENARIO := "rt.scenario.b01_source_stage_baseline_v1"
const CONTROL_SCENARIO := "rt.scenario.b01_source_stage_control_v1"
const STAGE_RULESET := "rt.ruleset.b01_source_stage_v1"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const PendingBridge = preload("res://game/battle/world_sparring_pending_bridge.gd")

var _legacy_libs: Dictionary
var _item_defs: Dictionary
var _skill_catalog: Dictionary
var _deck_catalog: Dictionary
var _source_arena: TacticalMapSpec
var _authored_arena: TacticalMapSpec


func before_all() -> void:
	_legacy_libs = BattleAssembler.load_libs()
	_item_defs = SkeletonGameState.load_item_defs()
	_skill_catalog = _load_json(SKILL_CATALOG)
	_deck_catalog = _load_json(DECK_CATALOG)
	_source_arena = BattleAssembler.load_arena(WorldSparringMapper.SOURCE_TOPOLOGY_ID)
	_authored_arena = BattleAssembler.load_arena(
		WorldSparringGeometryProjection.AUTHORED_TOPOLOGY_ID)


func test_stage_bundle_is_closed_loadable_and_checkpoint_pinned() -> void:
	var loaded: Variant = ContentLoader.load_directory(STAGE_DIR)
	var experiment: Variant = ContentLoader.load_directory(EXPERIMENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	assert_typeof(experiment, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY or typeof(experiment) != TYPE_DICTIONARY:
		return
	var content: Dictionary = loaded
	assert_eq(content["rulesets"].keys(), [STAGE_RULESET])
	assert_eq(content["skills"].size(), 6)
	assert_eq(content["decks"].size(), 3)
	assert_eq(content["scenarios"].size(), 2,
		"hold/projection variants are experiment records, not staged source encounters")
	assert_ne(content["content_hash"], experiment["content_hash"],
		"the versioned stage has its own immutable content-byte identity")
	assert_eq(content["content_hash"], ContentLoader.load_directory(STAGE_DIR)["content_hash"])
	var staged_skill_ids: Array = content["skills"].keys()
	var experiment_skill_ids: Array = experiment["skills"].keys()
	staged_skill_ids.sort()
	experiment_skill_ids.sort()
	assert_eq(staged_skill_ids, experiment_skill_ids,
		"only the six source-backed baseline/control/rival candidate skill profiles are staged")
	for skill_id_value: Variant in staged_skill_ids:
		var skill_id := String(skill_id_value)
		assert_eq(content["skills"][skill_id].to_dict(),
			experiment["skills"][skill_id].to_dict(),
			"staging must not silently retune %s" % skill_id)
		assert_string_contains(content["skills"][skill_id].display_name, "试招",
			"the staged action remains visibly labeled as a playtest value")
	var ruleset: RtRulesetDef = content["rulesets"][STAGE_RULESET]
	assert_eq(ruleset.schema_version, 8)
	assert_eq(ruleset.hit_chance_policy, "legacy_skill_evasion_v1")
	assert_eq(ruleset.action_speed_policy, "source_ratio_v1")
	assert_eq(ruleset.action_speed_reference, 14)
	assert_eq(ruleset.legacy_turn_ticks, 30)
	assert_eq(ruleset.deck_size, 8)
	assert_eq(ruleset.draft_offer_size, 5)
	for scenario_id: String in [BASELINE_SCENARIO, CONTROL_SCENARIO]:
		var begun: Variant = BattleFactory.begin(content, scenario_id,
			"rt.battle.b01_stage_content_check", 71011)
		assert_typeof(begun, TYPE_DICTIONARY)
		if typeof(begun) != TYPE_DICTIONARY:
			continue
		var state: Dictionary = begun
		assert_eq(state["board"], {"width": 3, "height": 3,
			"terrain": ["#..", "E..", "#.."],
			"tile_metadata": {"traversal_costs": [
				{"cell": [1, 0], "cost": 2}, {"cell": [1, 2], "cost": 2}],
				"cover_cells": []}})
		assert_eq(state["actors"]["world_player"]["deck_state"]["all_instances"].size(), 8)
		assert_eq(state["actors"]["world_rival"]["deck_state"]["all_instances"].size(), 4)
		var captured := SnapshotCodec.capture_checkpoint(state)
		assert_true(bool(captured.get("ok", false)))
		if not bool(captured.get("ok", false)):
			continue
		var payload := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
		var restored := SnapshotCodec.decode_checkpoint(payload, content)
		assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
		if bool(restored.get("ok", false)):
			assert_eq(StateHash.of(restored["state"]), StateHash.of(state))


func test_stage_scenarios_match_the_current_source_pair_and_authored_geometry() -> void:
	var loaded: Variant = ContentLoader.load_directory(STAGE_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return
	var content: Dictionary = loaded
	for case: Dictionary in [
		{"state": SkeletonGameState.new_game(SkeletonGameState.BASE_SEED),
			"build": BASELINE_BUILD, "scenario": BASELINE_SCENARIO},
		{"state": _unlocked_control_state(), "build": CONTROL_BUILD,
			"scenario": CONTROL_SCENARIO},
	]:
		var world_state: Dictionary = case["state"]
		assert_true(SkeletonGameState.is_valid(world_state))
		if not SkeletonGameState.is_valid(world_state):
			continue
		var world_hash := StateHash.of(world_state)
		var inspection := _inspect_source(world_state, content, _legacy_libs)
		assert_false(bool(inspection.get("ok", true)),
			"staged definitions do not grant production world entry")
		assert_eq(String(inspection.get("source_hash", "")), world_hash)
		assert_eq(String(inspection.get("setup_preview", {}).get("world_identity", {})
			.get("selected_loadout_id", "")), String(case["build"]))
		assert_eq(_stage_source_mismatch(inspection, content, String(case["scenario"])), "",
			"staged skills, cards, stats, passives and geometry must match the selected live source")
		assert_eq(StateHash.of(world_state), world_hash,
			"source inspection and stage comparison must be read-only")
	assert_eq(content["content_hash"], ContentLoader.load_directory(STAGE_DIR)["content_hash"],
		"source inspection cannot mutate the staged bundle")


func test_changed_legacy_skill_cannot_pass_the_stage_source_equivalence_check() -> void:
	var loaded: Variant = ContentLoader.load_directory(STAGE_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return
	var content: Dictionary = loaded
	var world_state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var source_id := "skill.palm.hantan_zhang"
	var altered_raw: Dictionary = (_legacy_libs["skills"][source_id] as SkillDef).to_dict()
	altered_raw["power"] = int(altered_raw["power"]) + 5
	var altered_skill := SkillDef.from_dict(altered_raw)
	assert_not_null(altered_skill)
	if altered_skill == null:
		return
	var altered_libs := _legacy_libs.duplicate()
	altered_libs["skills"] = (_legacy_libs["skills"] as Dictionary).duplicate()
	altered_libs["skills"][source_id] = altered_skill
	var drifted := _inspect_source(world_state, content, altered_libs)
	var reason_found := false
	for reason_value: Variant in drifted.get("reasons", []):
		if typeof(reason_value) == TYPE_DICTIONARY:
			var reason: Dictionary = reason_value
			if String(reason.get("code", "")) == "unmapped_world_skill" \
					and String(reason.get("source_id", "")) == source_id:
				reason_found = true
	assert_true(reason_found, "a changed source power invalidates its candidate profile pin")
	assert_ne(_stage_source_mismatch(drifted, content, BASELINE_SCENARIO), "",
		"the stage comparison must reject a source definition that no longer matches")


func test_stage_actor_identity_fits_the_pending_opening_checkpoint_bridge() -> void:
	var loaded: Variant = ContentLoader.load_directory(STAGE_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return
	var content: Dictionary = loaded
	var ruleset: RtRulesetDef = content["rulesets"][STAGE_RULESET]
	for case: Dictionary in [
		{"state": SkeletonGameState.new_game(SkeletonGameState.BASE_SEED),
			"build": BASELINE_BUILD, "scenario": BASELINE_SCENARIO},
		{"state": _unlocked_control_state(), "build": CONTROL_BUILD,
			"scenario": CONTROL_SCENARIO},
	]:
		var world_state: Dictionary = case["state"]
		assert_true(SkeletonGameState.is_valid(world_state))
		if not SkeletonGameState.is_valid(world_state):
			continue
		var scenario: RtScenarioDef = content["scenarios"][case["scenario"]]
		var scenario_data: Dictionary = scenario.to_dict()
		var plan := {"battle_id": "rt.battle.b01_stage_bridge_check", "seed": 71011}
		var intent := {
			"content_directory": STAGE_DIR,
			"content_hash": String(content["content_hash"]),
			"mapping_version": 1,
			"player_actor_id": "world_player",
			"ruleset_id": STAGE_RULESET,
			"ruleset_version": ruleset.version,
			"scenario_id": String(case["scenario"]),
			"setup_snapshot": {"mapping_version": 1,
				"player_loadout_id": String(case["build"]),
				"scenario": scenario_data},
		}
		var opening: Dictionary = PendingBridge.build_opening_checkpoint(
			plan, intent, world_state)
		assert_true(bool(opening.get("ok", false)), String(opening.get("diagnostic", "")))
		if bool(opening.get("ok", false)):
			var checkpoint: Dictionary = SnapshotCodec.inspect_checkpoint(
				String(opening["checkpoint_payload"]))
			assert_true(bool(checkpoint.get("ok", false)))
			if bool(checkpoint.get("ok", false)):
				assert_true(checkpoint["state"]["actors"].has(
					WorldSparringMapper.WORLD_RIVAL_ACTOR_ID))
		var wrong_scenario := scenario_data.duplicate(true)
		for unit_value: Variant in wrong_scenario["units"]:
			var unit: Dictionary = unit_value
			if String(unit["unit_id"]) == WorldSparringMapper.WORLD_RIVAL_ACTOR_ID:
				unit["unit_id"] = "rival"
		var wrong_intent := intent.duplicate(true)
		wrong_intent["setup_snapshot"]["scenario"] = wrong_scenario
		var rejected: Dictionary = PendingBridge.build_opening_checkpoint(
			plan, wrong_intent, world_state)
		assert_false(bool(rejected.get("ok", true)),
			"the detached experiment rival actor ID cannot pass a pending world bridge")


func _inspect_source(world_state: Dictionary, content: Dictionary,
		legacy_libs: Dictionary) -> Dictionary:
	var setup: EncounterSetup = SkeletonMain.menu_battle_setup(world_state, _item_defs)
	if setup == null:
		return {}
	return WorldSparringMapper.inspect_duel(world_state, setup, legacy_libs,
		_item_defs, String(content["content_hash"]), _skill_catalog, _deck_catalog,
		_source_arena, _authored_arena)


func _stage_source_mismatch(inspection: Dictionary, content: Dictionary,
		scenario_id: String) -> String:
	var preview_value: Variant = inspection.get("setup_preview", null)
	if typeof(preview_value) != TYPE_DICTIONARY:
		return "source preview is missing"
	var preview: Dictionary = preview_value
	var geometry: Dictionary = preview.get("geometry_projection", {})
	var scenario_value: Variant = content.get("scenarios", {}).get(scenario_id, null)
	if not bool(geometry.get("ok", false)) or not (scenario_value is RtScenarioDef):
		return "authored geometry or stage scenario is missing"
	var scenario: RtScenarioDef = scenario_value
	var scenario_data: Dictionary = scenario.to_dict()
	var board: Dictionary = geometry["board"]
	if scenario_data["terrain"] != board["terrain"] \
			or scenario_data["tile_metadata"] != board["tile_metadata"] \
			or int(scenario_data["width"]) != int(board["width"]) \
			or int(scenario_data["height"]) != int(board["height"]):
		return "stage board differs from the source-authored projection"
	var ruleset_value: Variant = content.get("rulesets", {}).get(STAGE_RULESET, null)
	if not (ruleset_value is RtRulesetDef):
		return "stage ruleset is missing"
	var ruleset: RtRulesetDef = ruleset_value
	var requirements: Dictionary = preview.get("duel_ruleset_requirements", {})
	if ruleset.schema_version < int(requirements.get("minimum_ruleset_schema_version", 0)) \
			or ruleset.qi_cap < int(requirements.get("qi_cap_min", 0)) \
			or ruleset.hit_chance_policy != String(requirements.get("hit_chance_policy", "")) \
			or ruleset.action_speed_policy != String(requirements.get("action_speed_policy", "")) \
			or ruleset.action_speed_reference != int(requirements.get("action_speed_reference", 0)) \
			or ruleset.legacy_turn_ticks != int(requirements.get("legacy_turn_ticks", 0)):
		return "stage ruleset differs from the source requirements"
	for kind_value: Variant in requirements.get("enabled_effect_kinds", []):
		if not ruleset.enabled_effect_kinds.has(String(kind_value)):
			return "stage ruleset is missing a source effect gate"
	var found: Dictionary = {}
	for unit_value: Variant in scenario_data["units"]:
		var unit: Dictionary = unit_value
		var actor_id := String(unit["unit_id"])
		if actor_id not in ["world_player", "world_rival"]:
			return "stage actor is outside the source duel"
		var source_id := "player" if actor_id == "world_player" else "rival"
		var participant: Dictionary = preview if source_id == "player" else preview.get("opponent_preview", {})
		if participant.is_empty() or found.has(actor_id):
			return "stage participant is missing or duplicated"
		found[actor_id] = true
		var expected_loadout := (BASELINE_BUILD if scenario_id == BASELINE_SCENARIO
			else CONTROL_BUILD) if actor_id == "world_player" else RIVAL_BUILD
		if String(participant.get("world_identity", {}).get("selected_loadout_id", "")) \
				!= expected_loadout:
			return "stage deck is bound to another source loadout"
		if unit["cell"] != board["actor_cells"].get(source_id, []) \
				or unit["stats"] != participant.get("rt_actor_stat_preview", {}) \
				or unit.get("passive_reaction", {}) != participant.get("rt_passive_reaction", {}) \
				or int(unit.get("qi_regen_per_legacy_turn", -1)) \
					!= int(participant.get("rt_legacy_turn_profile", {}).get("source_qi_regen", -2)):
			return "stage actor differs from the source participant"
		var deck_value: Variant = content["decks"].get(String(unit["deck_id"]), null)
		var deck_preview: Dictionary = participant.get("rt_deck_candidate_preview", {})
		var candidate_deck: Dictionary = deck_preview.get("candidate_deck", {})
		if not (deck_value is RtDeckDef) or candidate_deck.is_empty():
			return "source-backed stage deck is missing"
		var deck: RtDeckDef = deck_value
		if deck.cards != candidate_deck.get("cards", []):
			return "stage card instances or target policies differ from source slots"
		var profiles: Dictionary = participant.get("rt_skill_candidate_profile_preview", {})
		if profiles.is_empty():
			return "source skill profiles are missing"
		for source_skill_id_value: Variant in profiles:
			var profile: Dictionary = profiles[source_skill_id_value]
			var candidate_skill: Dictionary = profile.get("candidate_skill", {})
			var parsed := RtSkillDef.from_dict(candidate_skill, ruleset)
			if parsed == null or not content["skills"].has(parsed.id) \
					or content["skills"][parsed.id].to_dict() != parsed.to_dict():
				return "stage skill differs from its source-checked profile"
	if found.size() != 2 or not found.has("world_player") or not found.has("world_rival"):
		return "stage roster differs from the source duel"
	return ""


func _unlocked_control_state() -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var required_skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(CONTROL_BUILD, ""))
	if required_skill.is_empty():
		return {}
	var matching_manual: LtItemDef = null
	for item_value: Variant in _item_defs.values():
		var item: LtItemDef = item_value
		if item.learn_skill_id == required_skill:
			matching_manual = item
			break
	if matching_manual == null:
		return {}
	state["inventory"]["owned"][matching_manual.id] = 1
	var learned: Variant = Reducer.apply(state, LtLootLedger.learn(state, matching_manual))
	if typeof(learned) != TYPE_DICTIONARY:
		return {}
	return SkeletonGameState.set_loadout(learned, CONTROL_BUILD)


func _load_json(path: String) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return {}
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return {}
	return parsed.data
