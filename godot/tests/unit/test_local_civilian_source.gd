extends GutTest
## Detached source/content evidence; not world admission, crime, CAS or native input.

const Source := preload("res://game/battle/local_civilian_source_v1.gd")
const Catalog := preload("res://game/battle/local_civilian_combat_catalog.gd")
const World := preload("res://labs/skeleton_lab/game_state.gd")
const Life := preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const LifeCatalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Loader := preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Codec := preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Arrivals := preload("res://tests/unit/support/civilian_source_test_world.gd")
const OldSource := preload("res://game/battle/civilian_a_he_tea_source_v1.gd")
const Hash := preload("res://core/state_hash.gd")


func test_catalog_preserves_two_genuine_profiles_and_explicitly_authors_six_distinct_new_profiles() -> void:
	var catalog := Catalog.load_catalog()
	assert_true(catalog["ok"], catalog["diagnostic"])
	if not catalog["ok"]: return
	assert_eq(catalog["catalog_hash"], Catalog.CATALOG_HASH)
	assert_eq(catalog["profiles"].keys(), Catalog.NPC_IDS)
	for id: String in ["npc.qinghe.a_he", "npc.qinghe.shen_shuoshu"]:
		var profile: Dictionary = catalog["profiles"][id]
		assert_eq(profile["source_kind"], "legacy_encounter_v1")
		assert_eq(profile["character"]["stats"], {"hp": 72, "stamina": 0, "inner": 0,
			"attack": 7, "defense": 4, "speed": 10, "evasion": 4})
		assert_eq(profile["character"]["id"], id)
		assert_false(String(profile["legacy_template_hash"]).is_empty())
		assert_eq(profile["authored_stats"], {})
	var expected := {"npc.qinghe.lin_wan": [64, 6, 4, 12, 6],
		"npc.qinghe.lu_qing": [96, 12, 10, 12, 6], "npc.qinghe.liu_yunniang": [58, 5, 3, 12, 5],
		"npc.qinghe.liang_sihai": [88, 10, 6, 10, 4], "npc.qinghe.song_sao": [64, 7, 3, 10, 4],
		"npc.qinghe.zhao_yicheng": [76, 8, 5, 11, 4]}
	for id: String in expected:
		var profile: Dictionary = catalog["profiles"][id]
		var stats: Dictionary = profile["character"]["stats"]
		assert_eq(profile["source_kind"], "authored_provisional_v1")
		assert_eq([stats["hp"], stats["attack"], stats["defense"], stats["speed"], stats["evasion"]], expected[id])
		assert_eq(stats["inner"], 0)
		assert_eq(profile["legacy_source"], {})
		assert_eq(profile["legacy_template_hash"], "")
		assert_true(String(profile["content_note"]).contains("New deliberately authored"))
	for id: String in Catalog.NPC_IDS:
		var profile: Dictionary = catalog["profiles"][id]
		assert_eq(profile["loadout"]["character_id"], id)
		assert_eq(profile["loadout"]["slots"], [])
		assert_eq(profile["poise"], 25)
		assert_eq(profile["qi_regen"], 0)
		assert_eq(profile["character"]["skills"], [], "explicit RT self-defense is not a learned source skill")
	assert_eq(catalog["source_json_pins"].size(), 5)


func test_all_eight_named_residents_materialize_one_generic_role_from_actual_supported_pose_authority() -> void:
	var world := World.new_hex_game(91)
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var before := Hash.of(world)
	var life_ids: Array = []
	for row: Dictionary in Life.projection(world[World.QINGHE_TOWN_KEY]["life"]): life_ids.append(row["id"])
	for id: String in Catalog.NPC_IDS:
		var binding := _binding_for(world, id)
		assert_false(binding.is_empty(), id)
		if binding.is_empty(): return
		var projected := Source.project_source(world, geometry, binding)
		assert_true(projected["ok"], id + ": " + projected["diagnostic"])
		if not projected["ok"]: return
		var setup: Dictionary = projected["setup_snapshot"]
		assert_eq(setup["source_admission_id"], Source.SOURCE_ADMISSION_ID)
		assert_eq(setup["schema_version"], 1)
		assert_eq(setup["mapping_version"], 1)
		assert_eq(setup["participant_map"], {"player": "player", "resident": id})
		assert_eq(setup["resident_pose_authority"], "canonical_life_projection_v1" if life_ids.has(id) else "authored_named_town_pose_v1")
		assert_eq(setup["resident_life"]["id"], id)
		assert_eq(setup["npc_source"]["id"], id)
		assert_eq(setup["scenario"]["units"][1]["unit_id"], "resident")
		assert_eq(setup["scenario"]["units"][1]["retaliation_trigger_actor_id"], "player")
		assert_eq(setup["scenario"]["units"][1]["stats"]["hp"], setup["npc_source"]["stats"]["hp"])
		assert_eq(setup["scenario"]["units"][0]["stats"]["hp"], World.player_hp(world))
		assert_eq(setup["scenario"]["units"][0]["stats"]["qi"], world["player"]["current_qi"])
		assert_eq(setup["scenario"]["units"][0]["cell"], setup["geometry_projection"]["starts"]["player"]["cell"])
		assert_eq(setup["scenario"]["units"][1]["cell"], setup["geometry_projection"]["starts"]["resident"]["cell"])
		assert_eq(projected["setup_hash"], Hash.of(setup))
		assert_eq(setup["materialized_content_hash"], projected["content"]["content_hash"])
	assert_eq(Hash.of(world), before)


func test_actual_cook_arrival_preserves_full_rich_build_and_real_door_with_new_role_ids() -> void:
	var world := Arrivals.world_at_resident_cell([48, 7])
	assert_false(world.is_empty())
	if world.is_empty(): return
	var binding := {"schema_version": 2, "target_id": "npc.qinghe.a_he", "site_id": "qinghe.east_teahouse",
		"floor_id": "floor_1", "player_source_cell": [49, 7]}
	var projected := Source.project_source(world, QingheTownLayout.life_geometry(), binding)
	assert_true(projected["ok"], projected["diagnostic"])
	if not projected["ok"]: return
	var setup: Dictionary = projected["setup_snapshot"]
	assert_eq(setup["resident_life"]["cell"], [48, 7])
	assert_eq(setup["geometry_projection"]["source_bounds"], [46, 4, 15, 15])
	assert_eq(setup["geometry_projection"]["blocked_cells"].size(), 80)
	assert_eq(setup["scenario"]["terrain"][14].substr(7, 1), "E")
	assert_eq(setup["geometry_projection"]["terrain"][14].substr(7, 1), ".")
	assert_eq(setup["authorized_exits"], [{"id": "qinghe.east_teahouse.door_out", "policy": "reciprocal_door_v1",
		"cell": [7, 14], "from": {"site_id": "qinghe.east_teahouse", "floor_id": "floor_1", "cell": [53, 18]},
		"to": {"site_id": "street", "floor_id": "exterior", "cell": [53, 19]}, "direction": [0, 1]}])
	var old_binding := binding.duplicate(true)
	old_binding["schema_version"] = 1
	var old := OldSource.project_source(world, QingheTownLayout.life_geometry(), old_binding)
	assert_true(old["ok"], old["diagnostic"])
	if old["ok"]:
		assert_eq(setup["build_snapshot"], old["setup_snapshot"]["build_snapshot"])
		assert_eq(setup["npc_source"], old["setup_snapshot"]["npc_source"])
		assert_ne(projected["content"]["content_hash"], old["content"]["content_hash"])
	var selection: Dictionary = setup["build_snapshot"]["selection"]
	var cards: Array = setup["player_deck"]["cards"]
	assert_eq(cards.size(), selection["cards"].size())
	for index in range(cards.size()):
		assert_eq(cards[index]["instance_id"], selection["cards"][index]["occurrence_id"])
		assert_eq(cards[index]["skill_id"], Source.SOURCE_TO_RT[selection["cards"][index]["technique_id"]])
	var opening := Source.build_opening(world, QingheTownLayout.life_geometry(), binding, setup, "rt.battle.local_civilian_source_test", 47)
	assert_true(opening["ok"], opening["diagnostic"])
	if not opening["ok"]: return
	assert_eq(opening["state"]["actors"].keys(), ["player", "resident"])
	assert_eq(opening["state"]["actors"]["resident"]["retaliation_started_tick"], -1)
	assert_eq(opening["state"]["escape_cells"], [[7, 14]])
	assert_eq(opening["state"]["escape_actor_id"], "player")
	var restored := Codec.decode_checkpoint(opening["checkpoint_payload"], projected["content"])
	assert_true(restored["ok"], restored.get("diagnostic", ""))
	if restored["ok"]: assert_eq(restored["state"], opening["state"])


func test_actual_street_life_pose_uses_source_neighbors_and_explicit_disengagement_not_fake_doors() -> void:
	var world := _world_at_first_street_pose()
	assert_false(world.is_empty(), "actual minute simulation must bring A-He outside")
	if world.is_empty(): return
	var binding := _binding_for(world, "npc.qinghe.a_he")
	var projected := Source.project_source(world, QingheTownLayout.life_geometry(), binding)
	assert_true(projected["ok"], projected["diagnostic"])
	if not projected["ok"]: return
	var setup: Dictionary = projected["setup_snapshot"]
	var geometry: Dictionary = setup["geometry_projection"]
	assert_eq(geometry["selection_kind"], "participant_window")
	assert_eq(geometry["width"] * geometry["height"], 768)
	assert_eq(setup["resident_pose_authority"], "canonical_life_projection_v1")
	assert_gt(setup["authorized_exits"].size(), 0)
	var seen: Dictionary = {}
	for exit: Dictionary in setup["authorized_exits"]:
		assert_eq(exit["policy"], "local_disengage_v1")
		assert_eq(exit["from"]["site_id"], "street")
		assert_eq(exit["to"]["site_id"], "street")
		assert_eq(exit["from"]["floor_id"], "exterior")
		assert_eq(exit["to"]["floor_id"], "exterior")
		var key := str(exit["cell"])
		assert_false(seen.has(key), "one source-admitted direction per terminal cell")
		seen[key] = true
		var expected: Dictionary = {}
		for edge: Dictionary in geometry["boundary_neighbors"]:
			if edge["cell"] == exit["cell"]:
				expected = edge
				break
		assert_false(expected.is_empty())
		if not expected.is_empty():
			for field: String in ["from", "to", "direction", "cell"]: assert_eq(exit[field], expected[field])
		var cell: Array = exit["cell"]
		assert_eq(geometry["terrain"][cell[1]].substr(cell[0], 1), ".")
		assert_eq(setup["scenario"]["terrain"][cell[1]].substr(cell[0], 1), "E")
	for row: String in geometry["terrain"]: assert_false(row.contains("E"))


func test_frozen_setup_rebuild_rejects_changed_profile_pose_map_geometry_exit_or_content() -> void:
	var world := World.new_hex_game(91)
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var binding := _binding_for(world, "npc.qinghe.shen_shuoshu")
	var projected := Source.project_source(world, geometry, binding)
	assert_true(projected["ok"], projected["diagnostic"])
	if not projected["ok"]: return
	var original: Dictionary = projected["setup_snapshot"]
	for kind: String in ["stats", "pose", "map", "geometry", "exit", "content"]:
		var bad := original.duplicate(true)
		match kind:
			"stats": bad["npc_source"]["stats"]["attack"] += 1
			"pose": bad["resident_life"]["cell"][0] += 1
			"map": bad["participant_map"]["resident"] = "npc.qinghe.a_he"
			"geometry": bad["geometry_projection"]["source_geometry_hash"] = "0".repeat(64)
			"exit": bad["authorized_exits"][0]["to"]["cell"][0] += 1
			"content": bad["scenario"]["units"][1]["stats"]["hp"] += 1
		assert_false(Source.content_for_setup(world, geometry, binding, bad)["ok"], kind)
		assert_false(Source.build_opening(world, geometry, binding, bad, "rt.battle.local_forgery", 47)["ok"], kind)
	assert_true(Source.content_for_setup(world, geometry, binding, original)["ok"])
	var changed: Dictionary = geometry.duplicate(true)
	for plane: Dictionary in changed["planes"]:
		if plane["site_id"] == "qinghe.east_teahouse": plane["solid_cells"].erase([55, 6])
	assert_true(LifeCatalog.geometry_valid(changed))
	assert_false(Source.content_for_setup(world, changed, binding, original)["ok"], "full geometry hash pins even unselected plane facts")


func test_unknown_old_malformed_wrong_plane_blocked_or_overlapping_bindings_fail_closed() -> void:
	var world := World.new_hex_game(91)
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var binding := _binding_for(world, "npc.qinghe.a_he")
	var resident: Dictionary = _resident_pose(world, "npc.qinghe.a_he")
	var before := Hash.of(world)
	for change: Dictionary in [{"schema_version": 1}, {"target_id": "npc.qinghe.unknown"},
		{"site_id": "qinghe.east_teahouse"}, {"floor_id": "floor_2"},
		{"player_source_cell": [11.0, 96]}, {"player_source_cell": resident["cell"]}, {"player_source_cell": [-1, -1]}]:
		var bad := binding.duplicate(true)
		bad.merge(change, true)
		var failed := Source.project_source(world, geometry, bad)
		assert_false(failed["ok"])
		assert_eq(failed["setup_snapshot"], {})
		assert_eq(failed["content"], {})
		assert_false(String(failed["diagnostic"]).is_empty())
	var extra := binding.duplicate(true)
	extra["resident_source_cell"] = resident["cell"].duplicate()
	assert_false(Source.project_source(world, geometry, extra)["ok"], "the view cannot nominate the resident pose")
	var partial: Dictionary = geometry.duplicate(true)
	partial["planes"] = [partial["planes"][0]]
	assert_false(Source.project_source(world, partial, binding)["ok"])
	assert_eq(Hash.of(world), before)


func test_source_ignores_allocated_seed_cursor_and_detaches_all_materialized_setup_data() -> void:
	var world := World.new_hex_game(91)
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var binding := _binding_for(world, "npc.qinghe.lin_wan")
	var first := Source.project_source(world, geometry, binding)
	assert_true(first["ok"], first["diagnostic"])
	if not first["ok"]: return
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world[World.RNG_CURSORS_KEY]))
	rng.stream("battle").next_int(0, 2147483647)
	var allocated: Variant = Reducer.apply_with_dictionary_transitions(world, [], [
		{"target_path": "", "key": World.RNG_CURSORS_KEY, "expected": world[World.RNG_CURSORS_KEY],
			"value": World.encode_rng_cursors(rng.snapshot_cursors())}])
	assert_true(allocated is Dictionary)
	if not allocated is Dictionary: return
	var repeated := Source.project_source(allocated, geometry, binding)
	assert_true(repeated["ok"], repeated["diagnostic"])
	if not repeated["ok"]: return
	assert_eq(first["setup_snapshot"], repeated["setup_snapshot"])
	assert_eq(first["setup_hash"], repeated["setup_hash"])
	var before := Hash.of(world)
	repeated["setup_snapshot"]["participant_map"]["resident"] = "npc.qinghe.a_he"
	repeated["setup_snapshot"]["npc_source"]["stats"]["hp"] = 1
	repeated["setup_snapshot"]["geometry_projection"]["blocked_cells"].clear()
	repeated["setup_snapshot"]["authorized_exits"][0]["to"]["cell"][0] = -1
	assert_eq(Hash.of(world), before)
	assert_eq(first["setup_hash"], Hash.of(first["setup_snapshot"]))
	assert_eq(first["setup_snapshot"]["npc_source"]["stats"]["hp"], 64)
	assert_ne(binding["player_source_cell"][0], -1)


func test_new_bundle_is_separate_and_ruleset_cap_admits_768_without_changing_legacy_source() -> void:
	var loaded: Variant = Loader.load_directory(Source.CONTENT_DIRECTORY)
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return
	assert_eq(loaded["content_hash"], Source.BASE_CONTENT_HASH)
	assert_eq(loaded["rulesets"][Source.RULESET_ID].board_cell_limit, 768)
	assert_eq(loaded["rulesets"][Source.RULESET_ID].civilian_retaliation_policy, "player_offensive_start_v1")
	assert_eq(loaded["rulesets"][Source.RULESET_ID].legacy_turn_ticks, 30)
	assert_eq(loaded["rulesets"][Source.RULESET_ID].move_ticks_per_cell, 20)
	var old: Variant = Loader.load_directory(OldSource.CONTENT_DIRECTORY)
	assert_true(old is Dictionary)
	if old is Dictionary:
		assert_eq(old["content_hash"], OldSource.BASE_CONTENT_HASH)
		assert_eq(old["rulesets"][OldSource.RULESET_ID].board_cell_limit, 225)
	assert_false(Source.CONTENT_DIRECTORY == OldSource.CONTENT_DIRECTORY)
	assert_false(Source.SOURCE_ADMISSION_ID == OldSource.SOURCE_ADMISSION_ID)


func _resident_pose(world: Dictionary, id: String) -> Dictionary:
	for row: Dictionary in Life.projection(world[World.QINGHE_TOWN_KEY]["life"]):
		if row["id"] == id: return row.duplicate(true)
	var catalog := Catalog.load_catalog()
	if not catalog["ok"] or not catalog["profiles"].has(id): return {}
	var pose: Dictionary = catalog["profiles"][id]["authored_pose"].duplicate(true)
	pose["id"] = id
	return pose


func _binding_for(world: Dictionary, id: String) -> Dictionary:
	var resident := _resident_pose(world, id)
	if resident.is_empty(): return {}
	var compiled := LifeCatalog.compile_geometry(QingheTownLayout.life_geometry())
	for direction: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
		var cell := [int(resident["cell"][0]) + int(direction[0]), int(resident["cell"][1]) + int(direction[1])]
		if compiled.address_valid({"site_id": resident["site_id"], "floor_id": resident["floor_id"], "cell": cell}):
			return {"schema_version": 2, "target_id": id, "site_id": resident["site_id"],
				"floor_id": resident["floor_id"], "player_source_cell": cell}
	return {}


func _world_at_first_street_pose() -> Dictionary:
	var world := World.new_hex_game(91)
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var compiled := Life.compile_source(geometry)
	var initial: Dictionary = world[World.QINGHE_TOWN_KEY]["life"]
	var life: Dictionary = initial
	var initial_grain: int = world["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"]
	var grain := initial_grain
	for minute in range(120):
		var advanced := Life.advance_minute_compiled(life, int(world["current_day"]),
			(int(life["minute_of_day"]) + 1) % 1440, compiled, grain)
		if not advanced["ok"]: return {}
		life = advanced["life"]
		grain -= int(advanced["grain_consumed"])
		for row: Dictionary in Life.projection(life):
			if row["id"] != "npc.qinghe.a_he" or row["site_id"] != "street": continue
			var delta := WorldDelta.from_dict({"target_path": WorldDelta.join_segments(
				["world", "tiles", World.WORLD_START_TILE, "resource_pools", "grain"]), "op": "add",
				"value": grain - initial_grain, "source_system": "skeleton_lab", "reason": "actual source life test advance"})
			var committed: Variant = Reducer.apply_with_dictionary_transitions(world, [delta], [
				{"target_path": World.QINGHE_TOWN_KEY, "key": "life", "expected": initial, "value": life}])
			return committed if committed is Dictionary and World.is_valid(committed) else {}
	return {}
