extends GutTest
## Arranged source entry is a unit fixture, not evidence of Main reach/input.
## All battle content below is independently materialized from actual sources.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Field = preload("res://game/world/bamboo_field_source.gd")
const Visit = preload("res://game/world/bamboo_field_visit.gd")
const Source = preload("res://game/battle/bamboo_source_admission.gd")
const Tx = preload("res://game/battle/bamboo_transaction.gd")
const Protocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const Region = preload("res://game/battle/bamboo_scene_region.gd")
const Encounter = preload("res://labs/skeleton_lab/world_encounter.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const MartialRules = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Session = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const Hash = preload("res://core/state_hash.gd")
var _base: Dictionary = {}
var _admitted: Dictionary = {}
var _materialized: Dictionary = {}


func before_all() -> void:
	var upgraded := World.plan_upgrade_rich_build(World.new_hex_game(91), Gear.load_v2())
	assert_true(upgraded.get("ok", false), str(upgraded.get("diagnostic")))
	if not upgraded.get("ok", false): return
	var placed: Dictionary = Reducer.apply(upgraded["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Field.TILE_ID,
		"source_system": "test", "reason": "arranged_actual_bamboo_source_tile"})])
	var context := Field.compile()
	assert_not_null(context)
	if context == null: return
	var entered := World.plan_set_bamboo_field_visit(placed, context, Visit.create(context, "spawn"))
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	if not entered.get("ok", false): return
	_base = entered["candidate_state"]
	_admitted = Source.plan_start(_base, Source.TRIGGER_ID)
	assert_true(_admitted.get("ok", false), str(_admitted.get("diagnostic")))
	if not _admitted.get("ok", false): return
	_materialized = Source.content_for_setup(_base, _admitted["request"]["setup_snapshot"])
	assert_true(_materialized.get("ok", false), str(_materialized.get("diagnostic")))


func test_actual_bamboo_roster_and_original_wave_provenance_are_explicitly_concurrent() -> void:
	if not _source_ready(): return
	var request: Dictionary = _admitted["request"]
	var setup: Dictionary = request["setup_snapshot"]
	assert_eq(request["context_kind"], "ordinary_field_encounter")
	assert_eq(request["source_admission_id"], "bamboo_field_source_v1")
	assert_eq(request["trigger_id"], "enc.qinghe.bamboo_ambush")
	assert_eq(request["encounter_id"], "encounter.qinghe.bamboo_ambush")
	assert_eq(setup["participation_policy"], "concurrent_source_roster_v1")
	assert_eq(setup["source_participant_map"], Source.PARTICIPANT_MAP)
	assert_eq(setup["source_template_hash"], Hash.of(Encounter.load_template(Source.ENCOUNTER_ID).to_dict()))
	var profiles: Array = setup["enemy_profiles"]
	assert_eq(profiles.size(), 2)
	for index in 2:
		var id := "netter" if index == 0 else "thug"
		assert_eq(profiles[index]["actor_id"], id)
		assert_eq(profiles[index]["character_id"], Source.PARTICIPANT_MAP[id])
		assert_eq(profiles[index]["source_unit"]["id"], "bandit_a" if index == 0 else "bandit_b")
		assert_eq(profiles[index]["source_unit"]["wave"], index, "actual original wave is retained, not equated to RT timing")
		assert_eq(profiles[index]["authored_role_profile"], {})
	var ids: Array = []
	for unit: Dictionary in setup["scenario"]["units"]: ids.append(unit["unit_id"])
	assert_eq(ids, ["player", "netter", "thug"])
	assert_eq(setup["scenario"]["reinforcements"], [])
	assert_false(ids.has("herbalist"), "neutral field sprite grants no invented combat profile")
	assert_false(ids.has("lu_qing"), "reusing mechanics never admits a companion")
	assert_eq(Protocol.setup_diagnostic(setup, request["content_hash"]), "")


func test_new_bamboo_rules_and_crop_use_actual_flat_source_without_invented_heights_or_links() -> void:
	if not _source_ready(): return
	var setup: Dictionary = _admitted["request"]["setup_snapshot"]
	var content: Dictionary = _materialized["content"]
	assert_eq(content["rulesets"].keys(), ["rt.ruleset.bamboo_field_v1"])
	assert_eq(content["scenarios"].keys(), ["rt.scenario.bamboo_field_v1"])
	var ruleset: RtRulesetDef = content["rulesets"][Source.RULESET_ID]
	assert_eq(ruleset.board_cell_limit, 4096)
	assert_eq(ruleset.movement_policy, "fixed")
	assert_eq(ruleset.minimum_walk_ticks, 0)
	assert_eq(ruleset.move_ticks_per_cell, 20)
	assert_eq(ruleset.movement_commit_policy, "midpoint_v1")
	assert_eq(ruleset.lightness_policy, "none")
	assert_eq(ruleset.npc_action_policy, "flat_roles_ready_v1")
	var geometry: Dictionary = setup["geometry"]
	assert_true(Region.validate(Field.compile(), geometry))
	assert_eq(geometry["source_grid_bounds"], [0, 0, 96, 64])
	assert_lte(geometry["width"] * geometry["height"], 4096)
	assert_eq(setup["scenario"]["terrain"], geometry["terrain"])
	assert_eq(setup["scenario"]["objective"], "defeat")
	assert_false(setup["scenario"].has("elevation"))
	assert_false(setup["scenario"].has("lightness_links"))
	assert_eq(setup["scenario"]["tile_metadata"], {"traversal_costs": [], "cover_cells": [], "walk_costs_bp": []})
	assert_eq(setup["field_source"], Field.compile().snapshot())
	for unit: Dictionary in setup["scenario"]["units"]:
		assert_eq(unit["cell"], geometry["actor_anchors"][Source.FIELD_ACTOR_IDS[unit["unit_id"]]]["cell"])
		assert_false(unit.has("lightness_tags"), "flat parser excludes even empty lightness capability")
		assert_false(unit.has("move_rate_bp"), "fixed movement excludes terrain movement multipliers")
	assert_eq(content["content_hash"], Source.materialized_content_hash(content))
	assert_ne(content["content_hash"], Source.BASE_CONTENT_HASH, "mechanics bundle is not Bamboo materialized identity")


func test_actual_player_build_and_enemy_resources_are_sourced_without_art_or_free_cards() -> void:
	if not _source_ready(): return
	var built := Source.project_build(_base)
	assert_true(built.get("ok", false), str(built.get("diagnostic")))
	if not built.get("ok", false): return
	var setup: Dictionary = _admitted["request"]["setup_snapshot"]
	assert_eq(setup["build_snapshot"]["selection"], MartialRules.selection(_base[World.MARTIAL_BUILD_KEY],
		_base[World.INVENTORY_KEY]["equipped"]))
	assert_eq(setup["build_snapshot"]["inventory_hash"], Hash.of(_base[World.INVENTORY_KEY]))
	assert_eq(setup["build_snapshot"]["martial_hash"], Hash.of(_base[World.MARTIAL_BUILD_KEY]))
	assert_eq(setup["player_deck"], built["deck"].to_dict())
	var units: Array = setup["scenario"]["units"]
	assert_eq(units[0]["stats"], built["actor_profile"]["stats"])
	assert_eq(units[0]["stats"]["hp"], _base["player"]["stats"]["hp"])
	assert_eq(units[0]["stats"]["qi"], _base["player"][World.PLAYER_CURRENT_QI_KEY])
	assert_eq(units[1]["stats"]["hp"], 65)
	assert_eq(units[2]["stats"]["hp"], 85)
	for index in [1, 2]:
		assert_eq(units[index]["stats"]["qi"], 16)
		assert_eq(units[index]["qi_regen_per_legacy_turn"], 1)
		assert_eq(units[index]["stats"]["poise"], 35, "explicit reused RT tuning; not a source world stat")
	for card: Dictionary in setup["player_deck"]["cards"]:
		assert_ne(card["skill_id"], "rt.skill.escort_zhuifeng_v1")
	assert_eq(_materialized["content"]["decks"]["rt.deck.bamboo_netter_v1"].cards.size(), 4)
	assert_eq(_materialized["content"]["decks"]["rt.deck.bamboo_thug_v1"].cards.size(), 2)


func test_opening_round_trips_against_independent_source_without_advancing_world_rng() -> void:
	if not _source_ready(): return
	var before := Hash.of(_base)
	var opened := Source.build_opening(_base, _admitted["request"], "rt.battle.bamboo_000001", 913)
	assert_true(opened.get("ok", false), str(opened.get("diagnostic")))
	if not opened.get("ok", false): return
	var decoded := Codec.decode_checkpoint(opened["checkpoint_payload"], _materialized["content"])
	assert_true(decoded.get("ok", false), str(decoded.get("diagnostic")))
	if decoded.get("ok", false): assert_eq(decoded["state"], opened["state"])
	assert_eq(opened["state"]["actors"].size(), 3)
	assert_eq(opened["state"]["ruleset_id"], Source.RULESET_ID)
	assert_eq(opened["state"]["scenario_id"], Source.SCENARIO_ID)
	assert_eq(Hash.of(_base), before, "source factory construction owns no live seed, record, loot or visit write")
	assert_false(Source.build_opening(_base, _admitted["request"], "rt.battle.lu_qing_mass_grave_000001", 913)["ok"])
	assert_false(Source.build_opening(_base, _admitted["request"], "rt.battle.bamboo_000001", -1)["ok"])


func test_materialized_bundle_is_admitted_by_actual_pending_session_consumer() -> void:
	if not _source_ready(): return
	var before := Hash.of(_base)
	var begun := Tx.begin(_base)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	var pending: Dictionary = begun["candidate_state"]
	var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	var rebuilt := Source.content_for_setup(pending, active["setup_snapshot"])
	assert_true(rebuilt.get("ok", false), str(rebuilt.get("diagnostic")))
	if not rebuilt.get("ok", false): return
	var content: Dictionary = rebuilt["content"]
	var context := {"schema_version": 1, "content_directory": active["content_directory"],
		"content_hash": active["content_hash"], "scenario_id": active["scenario_id"],
		"battle_id": active["battle_id"], "seed": active["seed"],
		"checkpoint": active["checkpoint_payload"], "player_actor_id": active["player_actor_id"]}
	var context_result := Session.validate_pending_entry_context(context)
	assert_true(context_result.get("ok", false), str(context_result.get("diagnostic")))
	assert_eq(content["schema_version"], Loader.BUNDLE_SCHEMA_VERSION)
	assert_eq(content["content_hash"], active["content_hash"])
	assert_eq(content["content_hash"], Source.materialized_content_hash(content),
		"bundle admission metadata preserves the existing four-group content identity")
	assert_eq(Session.materialized_pending_content_diagnostic(context, content), "")
	var missing_schema := content.duplicate()
	missing_schema.erase("schema_version")
	assert_eq(Session.materialized_pending_content_diagnostic(context, missing_schema),
		"materialized content bundle schema is invalid")
	var wrong_schema := content.duplicate()
	wrong_schema["schema_version"] = Loader.BUNDLE_SCHEMA_VERSION + 1
	assert_eq(Session.materialized_pending_content_diagnostic(context, wrong_schema),
		"materialized content bundle schema is invalid")
	assert_eq(Hash.of(_base), before, "the arranged pending candidate does not mutate its source world")


func test_rehashed_frozen_geometry_visit_roster_or_build_forgery_cannot_authorize_itself() -> void:
	if not _source_ready(): return
	var setup: Dictionary = _admitted["request"]["setup_snapshot"]
	var candidates: Array = []
	var changed := setup.duplicate(true)
	changed["field_source"]["actors"]["scout"]["speed_subpx_per_second"] += 1
	candidates.append(changed)
	changed = setup.duplicate(true)
	changed["visit_before"]["elapsed_ticks"] += 1
	candidates.append(changed)
	changed = setup.duplicate(true)
	changed["geometry"]["terrain"][0] = ".".repeat(changed["geometry"]["width"])
	candidates.append(changed)
	changed = setup.duplicate(true)
	changed["enemy_profiles"][1]["source_unit"]["wave"] = 0
	candidates.append(changed)
	changed = setup.duplicate(true)
	changed["scenario"]["units"][1]["stats"]["hp"] = 999
	candidates.append(changed)
	changed = setup.duplicate(true)
	changed["build_snapshot"]["projection_hash"] = "f".repeat(64)
	candidates.append(changed)
	for candidate: Dictionary in candidates:
		assert_false(Source.content_for_setup(_base, candidate)["ok"], "independent source proof defeats a new self-hash " + Hash.of(candidate))
	var stale: Dictionary = _admitted["request"].duplicate(true)
	stale["source_world_hash"] = "0".repeat(64)
	assert_false(Source.build_opening(_base, stale, "rt.battle.bamboo_000001", 913)["ok"])


func test_locality_source_visit_and_trigger_are_required_before_any_allocation() -> void:
	if not _source_ready(): return
	var before := Hash.of(_base)
	assert_false(Source.plan_start(_base, "enc.qinghe.mass_grave_companion")["ok"])
	assert_false(Source.plan_start({}, Source.TRIGGER_ID)["ok"])
	var outside := _base.duplicate(true)
	outside["player_tile"] = World.WORLD_START_TILE
	assert_false(Source.plan_start(outside, Source.TRIGGER_ID)["ok"])
	var missing := _base.duplicate(true)
	missing.erase(World.BAMBOO_FIELD_VISIT_KEY)
	assert_false(Source.plan_start(missing, Source.TRIGGER_ID)["ok"])
	var bad_visit := _base.duplicate(true)
	bad_visit[World.BAMBOO_FIELD_VISIT_KEY]["source_hash"] = "0".repeat(64)
	assert_false(Source.plan_start(bad_visit, Source.TRIGGER_ID)["ok"])
	assert_eq(Source.return_context(World.bamboo_field_visit(_base)), _admitted["request"]["return_context"])
	assert_eq(Hash.of(_base), before)


func test_selected_lightness_is_explicitly_unsupported_instead_of_dropped_or_granted() -> void:
	if not _source_ready(): return
	var before := Hash.of(_base)
	var selection: Dictionary = _admitted["request"]["setup_snapshot"]["build_snapshot"]["selection"].duplicate(true)
	selection["cards"][0]["technique_id"] = "skill.lightness.zhuifeng_zong"
	var result := Source.project_build(_base, selection)
	assert_false(result["ok"])
	assert_true(String(result["diagnostic"]).contains("no authored lightness route"))
	assert_eq(Hash.of(_base), before)


func _source_ready() -> bool:
	if _base.is_empty() or not _admitted.get("ok", false) or not _materialized.get("ok", false):
		fail_test("canonical Bamboo source fixture did not materialize")
		return false
	return true
