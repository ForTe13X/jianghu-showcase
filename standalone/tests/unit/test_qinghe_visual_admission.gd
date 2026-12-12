extends GutTest

const MANIFEST_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/manifest.json"
const PIXELS_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/source/pixellab_qinghe_p0_traveller.png"
const IMPORT_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/source/pixellab_qinghe_p0_traveller.png.import"
const LAYOUT_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/source/pixellab_qinghe_p0_traveller.layout.json"
const RECEIPT_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/source/pixellab_qinghe_p0_traveller_idle_spritesheet.zip"
const PROVENANCE_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/PROVENANCE.md"
const SPATIAL_PATH := "res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const RESIDENT_PATH := "res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"
const A11_PLAYER_CUES := {
	"npc.qinghe.chen_yu.control": {
		"skill_id": "skill.fist.leiyin_quan", "cue": "fist_thunder_pulse",
	},
	"npc.qinghe.chen_yu.oneshot": {
		"skill_id": "skill.blade.benlei_dao", "cue": "blade_thunder_strike",
	},
}
const PLAYER_LOADOUT_PATHS: PackedStringArray = [
	"res://labs/combat_lab/data/loadouts/chen_yu.json",
	"res://labs/combat_lab/data/loadouts/chen_yu_control.json",
	"res://labs/combat_lab/data/loadouts/chen_yu_oneshot.json",
	"res://labs/combat_lab/data/loadouts/chen_yu_breakout_focus.json",
]


func _raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(MANIFEST_PATH))
	assert_typeof(parsed, TYPE_DICTIONARY)
	return (parsed as Dictionary).duplicate(true)


func _contains_error(errors: PackedStringArray, needle: String) -> bool:
	for error in errors:
		if String(error).contains(needle):
			return true
	return false


func _source(raw: Dictionary, index: int = 0) -> Dictionary:
	return (raw["sources"] as Array)[index] as Dictionary


func _closure(raw: Dictionary, index: int = 0) -> Dictionary:
	return (raw["encounter_closures"] as Array)[index] as Dictionary


func _setup_with_player_loadout(path: String, loadout_id: String) -> EncounterSetup:
	var parsed := EncounterSetup.from_json_string(FileAccess.get_file_as_string(path))
	assert_not_null(parsed)
	var raw := parsed.to_dict()
	for unit_v in raw["units"]:
		var unit: Dictionary = unit_v
		if String(unit["side"]) == "player":
			unit["loadout_id"] = loadout_id
			break
	return EncounterSetup.from_dict(raw)


func test_exact_a9_source_capsule_loads_verified_and_remains_candidate_only() -> void:
	var manifest := QingheVisualManifest.load_verified_manifest()
	assert_false(manifest.is_empty())
	assert_eq(String(manifest["schema_id"]), QingheVisualManifest.SCHEMA_ID)
	assert_eq(int(manifest["schema_version"]), QingheVisualManifest.SCHEMA_VERSION)
	assert_eq(String(manifest["classification"]), "SOURCE_CANDIDATE")
	assert_eq(String(manifest["exact_baseline"]["head_sha"]),
		"2f33091b3fbd091b13f60cbd4c6aca1fb0018dc1")
	assert_eq(String(manifest["exact_baseline"]["tree_sha"]),
		"549d2c2f59c891b33e39d4c09234be9a1d4fe670")
	assert_eq(manifest["runtime_admitted_encounter_ids"], [])
	assert_eq(String(manifest["human_acceptance"]), "NOT_RUN")
	assert_eq((manifest["sources"] as Array).size(), 3)
	assert_eq((manifest["encounter_closures"] as Array).size(), 2)
	assert_eq(QingheVisualManifest.validate_dict(manifest, true), PackedStringArray())


func test_pixel_source_hash_bytes_dimensions_and_directional_layout_are_exact() -> void:
	assert_true(FileAccess.file_exists(PIXELS_PATH))
	assert_true(FileAccess.file_exists(IMPORT_PATH))
	assert_true(FileAccess.file_exists(LAYOUT_PATH))
	assert_true(FileAccess.file_exists(RECEIPT_PATH))
	assert_true(FileAccess.file_exists(PROVENANCE_PATH))
	assert_eq(FileAccess.get_sha256(RECEIPT_PATH),
		"2c60db996de853a8956cadab82c8b99c9629c3944ef52777285e0844563f5f0b")
	var receipt := FileAccess.open(RECEIPT_PATH, FileAccess.READ)
	assert_not_null(receipt)
	assert_eq(receipt.get_length(), 21306)
	assert_eq(FileAccess.get_sha256(PIXELS_PATH),
		"18e48669a97e401a20b815078cba2b581b3f1a6e1fafbbede2ebaab3d23254e7")
	assert_eq(FileAccess.get_sha256(IMPORT_PATH),
		"b3f43b33df0021cebd8202c7401c296426983b4b66735fcf3c57a0ccc96b7cd5")
	assert_eq(FileAccess.get_sha256(LAYOUT_PATH),
		"9e5e075a45c5840e912816ee88f6211d8b4fba637fb2c6c16ddc0d49bf7785e5")
	assert_eq(FileAccess.get_sha256(PROVENANCE_PATH),
		"0ba739247acbc2c96a335c974e96a6ed62301046b82c41e15fe34a64b28b250a")
	var texture := load(PIXELS_PATH) as Texture2D
	assert_not_null(texture)
	assert_eq(Vector2i(texture.get_width(), texture.get_height()), Vector2i(256, 160))
	var import_text := FileAccess.get_file_as_string(IMPORT_PATH)
	assert_true(import_text.contains("compress/mode=0"))
	assert_true(import_text.contains("mipmaps/generate=false"))
	var layout: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(LAYOUT_PATH))
	assert_eq(layout["sheet"]["cell_width"], 32.0)
	assert_eq(layout["sheet"]["cell_height"], 32.0)
	assert_eq(layout["sheet"]["columns"], 8.0)
	assert_eq(layout["sheet"]["rows"], 5.0)
	var walks := []
	for animation_v in layout["animations"]:
		var animation: Dictionary = animation_v
		if String(animation["id"]).begins_with("walk_"):
			walks.append([String(animation["directions"][0]), int(animation["frame_count"])])
	assert_eq(walks, [["south", 6], ["east", 6], ["north", 6], ["west", 6]])


func test_loader_returns_detached_metadata_without_state_or_rng_mutation() -> void:
	var state := SkeletonGameState.new_game(9090)
	var state_hash := StateHash.of(state)
	var rng := RandomNumberGenerator.new()
	var control := RandomNumberGenerator.new()
	rng.seed = 404
	control.seed = 404
	var user_files_before := DirAccess.get_files_at("user://")
	var first := QingheVisualManifest.load_verified_manifest()
	(first["sources"] as Array).clear()
	var second := QingheVisualManifest.load_verified_manifest()
	assert_eq(StateHash.of(state), state_hash)
	assert_eq(rng.randi(), control.randi())
	assert_eq((second["sources"] as Array).size(), 3,
		"mutating one detached receipt must not mutate the next load")
	assert_eq(DirAccess.get_files_at("user://"), user_files_before,
		"the loader has no save-write API or save path")


func test_missing_source_fields_and_hash_or_byte_drift_fail_closed() -> void:
	var missing := _raw()
	_source(missing).erase("source_sha256")
	assert_true(_contains_error(QingheVisualManifest.validate_dict(missing),
		"source keys must match"))
	var bad_hash := _raw()
	_source(bad_hash)["source_sha256"] = "not-a-hash"
	assert_true(_contains_error(QingheVisualManifest.validate_dict(bad_hash),
		"source_sha256 is invalid"))
	var byte_drift := _raw()
	((_source(byte_drift)["files"] as Array)[0] as Dictionary)["byte_count"] = 19003
	assert_true(_contains_error(QingheVisualManifest.validate_dict(byte_drift, true),
		"byte_count drift"))
	var receipt_drift := _raw()
	_source(receipt_drift)["byte_count"] = 21307
	assert_true(_contains_error(QingheVisualManifest.validate_dict(receipt_drift, true),
		"source receipt byte_count drift"))


func test_path_escape_casefold_duplicate_and_rejected_runtime_path_fail_closed() -> void:
	var escaped := _raw()
	_source(escaped)["runtime_paths"] = ["res://labs/skeleton_lab/assets/qinghe_visual_v2/../secret.png"]
	assert_true(_contains_error(QingheVisualManifest.validate_dict(escaped), "escapes"))
	var duplicated := _raw()
	var source := _source(duplicated)
	(source["runtime_paths"] as Array).append(PIXELS_PATH.to_upper())
	var copied_file: Dictionary = ((source["files"] as Array)[0] as Dictionary).duplicate(true)
	copied_file["path"] = PIXELS_PATH.to_upper()
	(source["files"] as Array).append(copied_file)
	assert_true(_contains_error(QingheVisualManifest.validate_dict(duplicated),
		"duplicated case-insensitively"))
	var rejected := _raw()
	var rejected_source := _source(rejected, 1)
	rejected_source["runtime_paths"] = [PIXELS_PATH]
	rejected_source["files"] = [((_source(rejected)["files"] as Array)[0] as Dictionary).duplicate(true)]
	assert_true(_contains_error(QingheVisualManifest.validate_dict(rejected),
		"rejected source") and _contains_error(QingheVisualManifest.validate_dict(rejected),
		"cannot expose runtime paths"))


func test_direction_omission_and_frame_overflow_fail_closed() -> void:
	var missing_direction := _raw()
	var animations: Array = _source(missing_direction)["animation_set"]["animations"]
	animations.remove_at(4)
	assert_true(_contains_error(QingheVisualManifest.validate_dict(missing_direction),
		"must close south/east/north/west"))
	var overflow := _raw()
	var walk_south: Dictionary = _source(overflow)["animation_set"]["animations"][1]
	walk_south["frame_start"] = 4
	walk_south["frame_count"] = 6
	assert_true(_contains_error(QingheVisualManifest.validate_dict(overflow),
		"frame range is out of bounds"))


func test_candidate_cannot_self_admit_or_hide_required_visual_categories() -> void:
	var bad := _raw()
	bad["runtime_admitted_encounter_ids"] = ["encounter.qinghe.spatial_duel"]
	assert_true(_contains_error(QingheVisualManifest.validate_dict(bad),
		"SOURCE_CANDIDATE cannot self-admit"))
	assert_true(_contains_error(QingheVisualManifest.validate_dict(bad),
		"admitted encounter has unresolved closure"))
	var premature := _raw()
	premature["classification"] = "RUNTIME_ADMITTED"
	premature["runtime_admitted_encounter_ids"] = premature["required_encounter_ids"].duplicate(true)
	premature["unresolved_categories"] = []
	var premature_errors := QingheVisualManifest.validate_dict(premature)
	assert_true(_contains_error(premature_errors, "accepts SOURCE_CANDIDATE only"))
	assert_true(_contains_error(premature_errors, "admitted encounter has unresolved closure"))


func test_missing_wave_actor_reachable_skill_and_duplicate_cue_fail_closed() -> void:
	var no_actor := _raw()
	(_closure(no_actor)["actor_requirements"] as Array).remove_at(1)
	assert_true(_contains_error(QingheVisualManifest.validate_dict(no_actor),
		"missing or has unknown wave actor bindings"))
	var no_skill := _raw()
	(_closure(no_skill)["skill_requirements"] as Array).remove_at(2)
	assert_true(_contains_error(QingheVisualManifest.validate_dict(no_skill),
		"missing or has unknown reachable skill bindings"))
	var duplicate_cue := _raw()
	(_closure(duplicate_cue)["required_animation_cues"] as Array).append("basic_attack")
	assert_true(_contains_error(QingheVisualManifest.validate_dict(duplicate_cue),
		"duplicate entry"))
	assert_true(_contains_error(QingheVisualManifest.validate_dict(duplicate_cue),
		"incomplete or unknown"))


func test_ready_bindings_reject_partial_compatibility_unknown_sources_and_frame_overflow() -> void:
	var partial_actor := _raw()
	var actor: Dictionary = (_closure(partial_actor)["actor_requirements"] as Array)[0]
	actor["status"] = "READY"
	actor["source_id"] = "source.pixellab.qinghe_p0_traveller"
	actor["compatible_animation_cues"] = ["basic_attack"]
	actor["frame_range"] = [0, 1]
	assert_true(_contains_error(QingheVisualManifest.validate_dict(partial_actor),
		"partial animation-cue compatibility"))
	var unknown_source := _raw()
	var unknown_actor: Dictionary = (_closure(unknown_source)["actor_requirements"] as Array)[0]
	unknown_actor["status"] = "READY"
	unknown_actor["source_id"] = "source.unknown"
	unknown_actor["frame_range"] = [0, 1]
	assert_true(_contains_error(QingheVisualManifest.validate_dict(unknown_source),
		"unknown source"))
	var bad_skill := _raw()
	var skill: Dictionary = (_closure(bad_skill)["skill_requirements"] as Array)[0]
	skill["status"] = "READY"
	skill["source_id"] = "source.pixellab.qinghe_p0_traveller"
	skill["compatible_actor_ids"] = []
	skill["frame_range"] = [39, 2]
	var errors := QingheVisualManifest.validate_dict(bad_skill)
	assert_true(_contains_error(errors, "partial actor compatibility"))
	assert_true(_contains_error(errors, "frame range is out of bounds"))
	assert_true(_contains_error(errors, "cannot carry READY bindings"))


func test_candidate_rejects_all_ready_locomotion_spoof_and_environment_alias() -> void:
	var spoof := _raw()
	var closure := _closure(spoof)
	closure["status"] = "CLOSED"
	closure["missing_requirements"] = []
	for actor_v in closure["actor_requirements"]:
		var actor: Dictionary = actor_v
		actor["status"] = "READY"
		actor["source_id"] = "source.pixellab.qinghe_p0_traveller"
		actor["compatible_animation_cues"] = actor["required_compatible_cues"].duplicate(true)
		actor["compatible_animation_states"] = actor["required_animation_states"].duplicate(true)
		actor["frame_range"] = [0, 1]
	for skill_v in closure["skill_requirements"]:
		var skill: Dictionary = skill_v
		skill["status"] = "READY"
		skill["source_id"] = "source.pixellab.qinghe_p0_traveller"
		skill["compatible_actor_ids"] = skill["required_actor_ids"].duplicate(true)
		skill["frame_range"] = [0, 1]
	for environment_v in closure["environment_requirements"]:
		var environment: Dictionary = environment_v
		environment["status"] = "READY"
		environment["source_id"] = "source.pixellab.qinghe_p0_traveller"
	(closure["environment_requirements"][0] as Dictionary)["category"] = "town_tiles"
	var errors := QingheVisualManifest.validate_dict(spoof)
	assert_true(_contains_error(errors, "cannot carry READY bindings"))
	assert_true(_contains_error(errors, "carries a non-missing"))
	assert_true(_contains_error(errors, "environment categories are incomplete or unknown"))
	assert_true(_contains_error(errors, "must remain UNRESOLVED"))


func test_manifest_closures_match_live_reachable_encounter_actor_and_loadout_ids() -> void:
	var manifest := _raw()
	var spatial: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SPATIAL_PATH))
	var resident: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(RESIDENT_PATH))
	assert_eq(String(spatial["id"]), String(_closure(manifest, 0)["encounter_id"]))
	assert_eq(String(resident["id"]), String(_closure(manifest, 1)["encounter_id"]))
	var spatial_actors := []
	for unit_v in spatial["units"]:
		spatial_actors.append(String(unit_v["character"]["id"]))
	var resident_actors := []
	for unit_v in resident["units"]:
		resident_actors.append(String(unit_v["character"]["id"]))
	assert_eq(spatial_actors, _closure(manifest, 0)["required_actor_ids"])
	assert_eq(resident_actors, _closure(manifest, 1)["required_actor_ids"])
	assert_eq(String(spatial["units"][0]["loadout_id"]), "npc.qinghe.chen_yu")
	assert_eq(String(spatial["units"][1]["loadout_id"]), "npc.qinghe.rival")
	assert_eq(String(resident["units"][1]["loadout_id"]), "npc.qinghe.a_he")
	var reachable_loadouts := Array(SkeletonGameState.BUILD_CHOICES)
	var reachable_skills := ["basic_attack"]
	for path in PLAYER_LOADOUT_PATHS:
		var loadout: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path))
		assert_true(reachable_loadouts.has(String(loadout["character_id"])))
		for slot_v in loadout["slots"]:
			var skill_id := String((slot_v as Dictionary)["skill_id"])
			if not reachable_skills.has(skill_id):
				reachable_skills.append(skill_id)
	for closure_index in [0, 1]:
		var closure := _closure(manifest, closure_index)
		assert_eq(closure["required_player_loadout_ids"], reachable_loadouts)
		assert_eq(String(closure["player_loadout_domain_status"]), "UNBOUNDED_NONEMPTY")
		assert_true(String(closure["state_domain_blocker"]).contains("BUILD_CHOICES"))
		assert_eq((closure["required_skill_ids"] as Array).size(), reachable_skills.size())
		for skill_id in reachable_skills:
			assert_true((closure["required_skill_ids"] as Array).has(skill_id),
				"every runtime-reachable player slot skill must be frozen")
		assert_eq(closure["blocked_skill_ids_without_animation_cue"],
			["skill.fist.leiyin_quan", "skill.blade.benlei_dao"])
		assert_eq(closure["required_actor_states"],
			["battle_idle", "move_south", "move_east", "move_north", "move_west",
			"basic_attack", "hit", "down"])
	assert_eq(_closure(manifest, 0)["required_unit_ids"], ["player", "rival"])
	assert_eq(_closure(manifest, 0)["required_loadout_ids"],
		["npc.qinghe.chen_yu", "npc.qinghe.chen_yu.control",
		"npc.qinghe.chen_yu.oneshot", "npc.qinghe.chen_yu.breakout_focus",
		"npc.qinghe.rival"])
	assert_eq(_closure(manifest, 1)["required_unit_ids"], ["player", "a_he"])
	assert_eq(_closure(manifest, 1)["required_loadout_ids"],
		["npc.qinghe.chen_yu", "npc.qinghe.chen_yu.control",
		"npc.qinghe.chen_yu.oneshot", "npc.qinghe.chen_yu.breakout_focus",
		"npc.qinghe.a_he"])


func test_current_saved_loadout_domain_is_closed_while_a9_receipt_stays_historical() -> void:
	var state := SkeletonGameState.new_game(9091)
	state["player"]["loadout_id"] = "npc.qinghe.unbounded_probe"
	assert_false(SkeletonGameState.is_valid(state),
		"current shared authority rejects saved loadout ids outside BUILD_CHOICES")
	var manifest := _raw()
	for closure_index in [0, 1]:
		var closure := _closure(manifest, closure_index)
		assert_eq(String(closure["player_loadout_domain_status"]), "UNBOUNDED_NONEMPTY")
		assert_true((closure["missing_requirements"] as Array).has(
			"GameState player.loadout_id domain constraint to BUILD_CHOICES before encounter assembly"),
			"the immutable A9 exact-baseline receipt must preserve the blocker it actually observed")


func test_a11_live_spatial_blocker_is_only_breakout_while_a9_receipt_stays_byte_exact() -> void:
	assert_eq(FileAccess.get_sha256(MANIFEST_PATH),
		"0e2e39318221d6630c8e39c12fc7f9f300b2ca3f2dbe638da081e2fd2e2ea9a4")
	var libs := BattleAssembler.load_libs()
	for loadout_id_v in A11_PLAYER_CUES:
		var expected: Dictionary = A11_PLAYER_CUES[loadout_id_v]
		var skill: SkillDef = (libs["skills"] as Dictionary)[expected["skill_id"]]
		assert_eq(skill.schema_version, SkillDef.SCHEMA_VERSION)
		assert_eq(skill.animation_cue, expected["cue"])
	for path in [SPATIAL_PATH, RESIDENT_PATH]:
		var incompatible: Array[String] = []
		for loadout_id_v in SkeletonGameState.BUILD_CHOICES:
			var loadout_id := String(loadout_id_v)
			var setup := _setup_with_player_loadout(path, loadout_id)
			assert_not_null(setup)
			if setup == null:
				continue
			var arena := BattleAssembler.load_arena(setup.topology_id)
			var setup_before := setup.to_dict()
			var arena_before := arena.to_dict()
			var report := BattleSim.resolve(setup, 7)
			if report.has("error"):
				incompatible.append(loadout_id)
				assert_eq(report["events"], [])
				assert_push_error("legacy breakout/flee stance")
			else:
				assert_eq(int(report["schema_version"]), BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
				assert_not_null(SkeletonBattleReplay.project(report, arena))
			assert_eq(setup.to_dict(), setup_before)
			assert_eq(arena.to_dict(), arena_before)
		assert_eq(incompatible, ["npc.qinghe.chen_yu.breakout_focus"],
			"the current runtime admission ledger leaves only breakout_focus blocked")
	var manifest := _raw()
	for closure_index in [0, 1]:
		var closure := _closure(manifest, closure_index)
		assert_eq(closure["blocked_skill_ids_without_animation_cue"],
			["skill.fist.leiyin_quan", "skill.blade.benlei_dao"])
		assert_eq(closure["runtime_incompatible_player_loadout_ids"],
			["npc.qinghe.chen_yu.control", "npc.qinghe.chen_yu.oneshot",
			"npc.qinghe.chen_yu.breakout_focus"],
			"the frozen A9 receipt preserves all three historical incompatibilities")


func test_rejected_trials_and_evidence_ceiling_are_explicit() -> void:
	var manifest := _raw()
	for index in [1, 2]:
		var source := _source(manifest, index)
		assert_true(bool(source["rejected"]))
		assert_false(bool(source["adopted"]))
		assert_eq(source["runtime_paths"], [])
		assert_eq(source["files"], [])
		assert_eq(String(source["source_receipt_status"]), "EXTERNAL_REJECTED_ONLY")
		assert_eq(String(source["source_receipt_path"]), "")
		assert_null(source["animation_set"])
		assert_true(String(source["rejection_reason"]).contains("4x7"))
	assert_eq(manifest["runtime_admitted_encounter_ids"], [])
	assert_gt((manifest["unresolved_categories"] as Array).size(), 0)
	assert_eq(String(manifest["human_acceptance"]), "NOT_RUN")


func test_schema_numeric_coercion_and_unsafe_animation_integers_reject() -> void:
	for value in [true, "1", 1.9, null, [], {}, INF, NAN]:
		var raw := _raw()
		raw["schema_version"] = value
		assert_false(QingheVisualManifest.validate_dict(raw, true).is_empty())
	for value in [1.9, "1", true, -1, 9223372036854775807]:
		var raw := _raw()
		_source(raw)["animation_set"]["animations"][1]["row"] = value
		assert_false(QingheVisualManifest.validate_dict(raw, true).is_empty())
	var overflow := _raw()
	_source(overflow)["animation_set"]["animations"][1]["frame_start"] = 9223372036854775807
	_source(overflow)["animation_set"]["animations"][1]["frame_count"] = 2
	assert_false(QingheVisualManifest.validate_dict(overflow, true).is_empty())


func test_retained_sheet_geometry_and_animation_rows_cannot_diverge() -> void:
	var dimensions := _raw()
	_source(dimensions)["animation_set"]["sheet_width"] = 512
	_source(dimensions)["animation_set"]["cell_width"] = 64
	assert_false(QingheVisualManifest.validate_dict(dimensions, true).is_empty())
	var row := _raw()
	_source(row)["animation_set"]["animations"][1]["row"] = 2
	assert_false(QingheVisualManifest.validate_dict(row, true).is_empty())
	var missing := _raw()
	_source(missing)["animation_set"] = null
	assert_false(QingheVisualManifest.validate_dict(missing, true).is_empty())


func test_retained_export_cannot_be_replaced_by_png_or_layout_only() -> void:
	var receipt := _raw()
	_source(receipt)["source_receipt_path"] = PIXELS_PATH
	_source(receipt)["source_sha256"] = FileAccess.get_sha256(PIXELS_PATH)
	_source(receipt)["byte_count"] = FileAccess.get_file_as_bytes(PIXELS_PATH).size()
	assert_false(QingheVisualManifest.validate_dict(receipt, true).is_empty())
	var incomplete := _raw()
	var files: Array = _source(incomplete)["files"]
	var layout: Dictionary = {}
	for file in files:
		if file["path"] == LAYOUT_PATH:
			layout = file
	_source(incomplete)["files"] = [layout]
	_source(incomplete)["runtime_paths"] = [LAYOUT_PATH]
	assert_false(QingheVisualManifest.validate_dict(incomplete, true).is_empty())


func test_missing_bindings_have_no_compatibility_or_nonarray_frame_claim() -> void:
	for value in ["not_empty_array", {}, true, [0, 1]]:
		var raw := _raw()
		_closure(raw)["actor_requirements"][0]["frame_range"] = value
		assert_false(QingheVisualManifest.validate_dict(raw, true).is_empty())
	for field in ["compatible_animation_cues", "compatible_animation_states"]:
		var raw := _raw()
		_closure(raw)["actor_requirements"][0][field] = ["basic_attack"]
		assert_false(QingheVisualManifest.validate_dict(raw, true).is_empty())
	var skill := _raw()
	_closure(skill)["skill_requirements"][0]["compatible_actor_ids"] = ["npc.qinghe.chen_yu"]
	assert_false(QingheVisualManifest.validate_dict(skill, true).is_empty())


func test_nested_wrong_types_reject_without_casting_or_external_file_reads() -> void:
	for value in [false, 7, [], "source"]:
		var raw := _raw()
		raw["sources"][0] = value
		assert_false(QingheVisualManifest.validate_dict(raw, true).is_empty())
	var path := _raw()
	_source(path)["files"][0]["path"] = "res://project.godot"
	assert_false(QingheVisualManifest.validate_dict(path, true).is_empty())
	var key := _raw()
	key[17] = "unexpected"
	assert_false(QingheVisualManifest.validate_dict(key, true).is_empty())
