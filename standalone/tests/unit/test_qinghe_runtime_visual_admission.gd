extends GutTest

const A9_MANIFEST_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/manifest.json"
const A9_MANIFEST_SHA256 := "0e2e39318221d6630c8e39c12fc7f9f300b2ca3f2dbe638da081e2fd2e2ea9a4"
const PNG_PATH := "res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/town_atlas.png"
const IMPORT_PATH := PNG_PATH + ".import"
const SOURCE_PATH := "res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/source/town_pack.zip"
const FILE_ID := "town.atlas"


func _sha256(bytes: PackedByteArray) -> String:
	var context := HashingContext.new()
	assert_eq(context.start(HashingContext.HASH_SHA256), OK)
	assert_eq(context.update(bytes), OK)
	return context.finish().hex_encode()


func _atlas_image(width: int = 512, height: int = 480) -> Image:
	var image := Image.create(width, height, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.0, 0.0, 0.0, 0.0))
	for y in min(height, 128):
		for x in min(width, 128):
			if (x + y) % 5 == 0:
				image.set_pixel(x, y, Color(0.22, 0.48, 0.31, 0.9))
	return image


func _import_bytes() -> PackedByteArray:
	return ("[remap]\n" +
		"importer=\"texture\"\n" +
		"[deps]\n" +
		"source_file=\"%s\"\n" % PNG_PATH +
		"[params]\n" +
		"compress/mode=0\n" +
		"mipmaps/generate=false\n" +
		"process/fix_alpha_border=true\n" +
		"process/premult_alpha=false\n" +
		"process/size_limit=0\n").to_utf8_buffer()


func _region(index: int) -> Array:
	return [(index % 32) * 16, (index / 32) * 16, 16, 16]


func _ref(index: int) -> Dictionary:
	return {"file_id": FILE_ID, "region": _region(index)}


func _valid_fixture() -> Dictionary:
	var image_bytes := _atlas_image().save_png_to_buffer()
	var import_bytes := _import_bytes()
	var source_bytes := PackedByteArray([0x51, 0x48, 0x41, 0x31, 0x34])
	var terrain := []
	var region_index := 0
	for category in QingheRuntimeVisualManifest.TERRAIN_CATEGORIES:
		terrain.append({
			"category": category,
			"file_id": FILE_ID,
			"region": _region(region_index),
		})
		region_index += 1
	var buildings := []
	for building_id in QingheRuntimeVisualManifest.REQUIRED_BUILDINGS:
		var exterior := _ref(region_index)
		region_index += 1
		var roof := _ref(region_index)
		region_index += 1
		var interiors := []
		for floor_id in QingheRuntimeVisualManifest.BUILDING_FLOORS[building_id]:
			interiors.append({
				"floor_id": floor_id,
				"file_id": FILE_ID,
				"region": _region(region_index),
			})
			region_index += 1
		buildings.append({
			"building_id": building_id,
			"exterior": exterior,
			"roof": roof,
			"interiors": interiors,
		})
	var silhouettes := []
	for actor_id in QingheRuntimeVisualManifest.REQUIRED_SILHOUETTES:
		silhouettes.append({
			"actor_id": actor_id,
			"role": "player" if actor_id == "npc.qinghe.chen_yu" else "resident",
			"file_id": FILE_ID,
			"region": _region(region_index),
		})
		region_index += 1
	var icons := []
	for category in QingheRuntimeVisualManifest.LIVING_ICON_CATEGORIES:
		icons.append({
			"category": category,
			"file_id": FILE_ID,
			"region": _region(region_index),
		})
		region_index += 1
	var hud := []
	for state in QingheRuntimeVisualManifest.HUD_STATES:
		hud.append({
			"state": state,
			"file_id": FILE_ID,
			"region": _region(region_index),
		})
		region_index += 1
	var animations := []
	var animation_index := 0
	for state in ["idle", "walk"]:
		for direction in QingheRuntimeVisualManifest.REQUIRED_DIRECTIONS:
			animations.append({
				"id": "%s_%s" % [state, direction],
				"state": state,
				"direction": direction,
				"row": animation_index,
				"frame_start": 0 if state == "idle" else 1,
				"frame_count": 1 if state == "idle" else 3,
			})
			animation_index += 1
	var decision_question := QingheRuntimeVisualManifest.DECISION_QUESTION
	var stop_line := QingheRuntimeVisualManifest.STOP_LINE
	return {
		"manifest": {
			"schema_id": QingheRuntimeVisualManifest.SCHEMA_ID,
			"schema_version": QingheRuntimeVisualManifest.SCHEMA_VERSION,
			"pack_id": QingheRuntimeVisualManifest.PACK_ID,
			"classification": QingheRuntimeVisualManifest.CLASSIFICATION,
			"exact_baseline": {
				"head_sha": QingheRuntimeVisualManifest.BASELINE_HEAD,
				"tree_sha": QingheRuntimeVisualManifest.BASELINE_TREE,
			},
			"consumer": QingheRuntimeVisualManifest.CONSUMER,
			"source_receipt": {
				"source_locator": "https://assets.example.invalid/qinghe-town-pack-v1.zip",
				"retained_source_path": SOURCE_PATH,
				"source_sha256": _sha256(source_bytes),
				"byte_count": source_bytes.size(),
				"tool_or_author": "fixture author",
				"provenance": "Original project-specific fixture; no copied third-party pixels.",
				"ownership_basis": "Project-authored test fixture.",
				"ownership_limit": "Runtime use only after separate positive admission.",
				"license": {
					"name": "Project runtime grant",
					"url": "https://example.invalid/license",
					"reviewed_on": "2026-09-02",
					"status": "VERIFIED_FOR_PROJECT_RUNTIME",
					"grant_summary": "Project may use and modify the exact retained bytes.",
					"restrictions": "No unrelated redistribution claim.",
				},
				"decision_question": decision_question,
				"adopted": true,
				"rejected": false,
				"runtime_paths": [PNG_PATH, IMPORT_PATH],
				"stop_line": stop_line,
			},
			"decision_question": decision_question,
			"stop_line": stop_line,
			"runtime_binding_status": "NOT_BOUND",
			"human_acceptance": "NOT_RUN",
			"admitted_encounter_ids": [],
			"files": [{
				"id": FILE_ID,
				"path": PNG_PATH,
				"sha256": _sha256(image_bytes),
				"byte_count": image_bytes.size(),
				"width": 512,
				"height": 480,
				"alpha_mode": "STRAIGHT_WITH_TRANSPARENCY",
				"import_path": IMPORT_PATH,
				"import_sha256": _sha256(import_bytes),
				"import_byte_count": import_bytes.size(),
				"role": "qinghe_town_atlas,player_animation",
			}],
			"terrain_bindings": terrain,
			"building_bindings": buildings,
			"silhouettes": silhouettes,
			"player_animation": {
				"actor_id": "npc.qinghe.chen_yu",
				"file_id": FILE_ID,
				"frame_width": 32,
				"frame_height": 48,
				"pivot": [16, 44],
				"animations": animations,
			},
			"living_icon_bindings": icons,
			"hud_bindings": hud,
		},
		"files": {
			PNG_PATH: image_bytes,
			IMPORT_PATH: import_bytes,
			SOURCE_PATH: source_bytes,
		},
	}


func _manifest(fixture: Dictionary) -> Dictionary:
	return fixture["manifest"] as Dictionary


func _files(fixture: Dictionary) -> Dictionary:
	return fixture["files"] as Dictionary


func _errors(fixture: Dictionary, verify_files: bool = true) -> PackedStringArray:
	return QingheRuntimeVisualManifest.validate_dict(_manifest(fixture), verify_files, _files(fixture))


func _contains_error(errors: PackedStringArray, needle: String) -> bool:
	for error in errors:
		if String(error).contains(needle):
			return true
	return false


func _replace_png(fixture: Dictionary, image: Image) -> void:
	var bytes := image.save_png_to_buffer()
	_files(fixture)[PNG_PATH] = bytes
	var file: Dictionary = (_manifest(fixture)["files"] as Array)[0]
	file["sha256"] = _sha256(bytes)
	file["byte_count"] = bytes.size()
	file["width"] = image.get_width()
	file["height"] = image.get_height()


func test_complete_town_candidate_passes_in_memory_without_runtime_admission() -> void:
	var fixture := _valid_fixture()
	var before := JSON.stringify(_manifest(fixture))
	assert_eq(_errors(fixture), PackedStringArray())
	assert_true(QingheRuntimeVisualManifest.is_candidate_valid(
		_manifest(fixture), true, _files(fixture)))
	assert_eq(JSON.stringify(_manifest(fixture)), before,
		"validation must not mutate detached candidate metadata")
	assert_eq(_manifest(fixture)["admitted_encounter_ids"], [])
	assert_eq(String(_manifest(fixture)["runtime_binding_status"]), "NOT_BOUND")
	assert_eq(String(_manifest(fixture)["human_acceptance"]), "NOT_RUN")
	var disabled := _valid_fixture()
	var disabled_errors := QingheRuntimeVisualManifest.validate_dict(
		_manifest(disabled), false, _files(disabled))
	assert_true(_contains_error(disabled_errors, "verification cannot be disabled"))
	assert_false(QingheRuntimeVisualManifest.is_candidate_valid(
		_manifest(disabled), false, _files(disabled)))


func test_closed_top_schema_consumer_baseline_and_stop_states_fail_closed() -> void:
	var missing := _valid_fixture()
	_manifest(missing).erase("consumer")
	assert_true(_contains_error(_errors(missing, false), "keys must match"))
	var extra := _valid_fixture()
	_manifest(extra)["undeclared_fallback"] = true
	assert_true(_contains_error(_errors(extra, false), "keys must match"))
	var wrong_consumer := _valid_fixture()
	_manifest(wrong_consumer)["consumer"] = "someone_else"
	assert_true(_contains_error(_errors(wrong_consumer, false), "exact A14 integrator"))
	var wrong_head := _valid_fixture()
	(_manifest(wrong_head)["exact_baseline"] as Dictionary)["head_sha"] = "0".repeat(40)
	assert_true(_contains_error(_errors(wrong_head, false), "sealed A14 baseline"))
	var bound := _valid_fixture()
	_manifest(bound)["runtime_binding_status"] = "BOUND"
	assert_true(_contains_error(_errors(bound, false), "remain NOT_BOUND"))
	var human := _valid_fixture()
	_manifest(human)["human_acceptance"] = "PASS"
	assert_true(_contains_error(_errors(human, false), "must remain NOT_RUN"))
	var weak_stop := _valid_fixture()
	_manifest(weak_stop)["stop_line"] = "Proceed with runtime binding."
	(_manifest(weak_stop)["source_receipt"] as Dictionary)["stop_line"] = \
		"Proceed with runtime binding."
	assert_true(_contains_error(_errors(weak_stop, false), "exact A14 stop line"))
	var wrong_question := _valid_fixture()
	_manifest(wrong_question)["decision_question"] = "Can anything be used?"
	(_manifest(wrong_question)["source_receipt"] as Dictionary)["decision_question"] = \
		"Can anything be used?"
	assert_true(_contains_error(_errors(wrong_question, false), "exact A14 question"))


func test_receipt_provenance_license_and_exact_source_bytes_fail_closed() -> void:
	var missing_provenance := _valid_fixture()
	var receipt: Dictionary = _manifest(missing_provenance)["source_receipt"]
	receipt["provenance"] = ""
	assert_true(_contains_error(_errors(missing_provenance), "provenance is empty"))
	var uncertain_license := _valid_fixture()
	var license: Dictionary = (_manifest(uncertain_license)["source_receipt"] as Dictionary)["license"]
	license["status"] = "UNKNOWN"
	assert_true(_contains_error(_errors(uncertain_license), "not verified"))
	var source_hash_drift := _valid_fixture()
	(_manifest(source_hash_drift)["source_receipt"] as Dictionary)["source_sha256"] = "0".repeat(64)
	assert_true(_contains_error(_errors(source_hash_drift), "retained source exact-byte hash drift"))
	var source_byte_drift := _valid_fixture()
	(_manifest(source_byte_drift)["source_receipt"] as Dictionary)["byte_count"] = 999
	assert_true(_contains_error(_errors(source_byte_drift), "retained source exact-byte count drift"))


func test_exact_town_categories_six_buildings_and_used_floors_are_closed() -> void:
	var terrain_missing := _valid_fixture()
	(_manifest(terrain_missing)["terrain_bindings"] as Array).remove_at(2)
	assert_true(_contains_error(_errors(terrain_missing, false), "terrain categories are missing"))
	var terrain_duplicate := _valid_fixture()
	var terrain: Array = _manifest(terrain_duplicate)["terrain_bindings"]
	terrain[1] = (terrain[0] as Dictionary).duplicate(true)
	assert_true(_contains_error(_errors(terrain_duplicate, false), "terrain categories are missing"))
	var building_missing := _valid_fixture()
	(_manifest(building_missing)["building_bindings"] as Array).remove_at(5)
	assert_true(_contains_error(_errors(building_missing, false), "exact six Qinghe buildings"))
	var floor_missing := _valid_fixture()
	var first: Dictionary = (_manifest(floor_missing)["building_bindings"] as Array)[0]
	(first["interiors"] as Array).remove_at(1)
	assert_true(_contains_error(_errors(floor_missing, false), "used-floor interiors"))


func test_player_and_all_eight_resident_silhouettes_are_required() -> void:
	var missing := _valid_fixture()
	(_manifest(missing)["silhouettes"] as Array).remove_at(8)
	assert_true(_contains_error(_errors(missing, false), "player and eight Town residents"))
	var duplicate := _valid_fixture()
	var silhouettes: Array = _manifest(duplicate)["silhouettes"]
	silhouettes[8] = (silhouettes[7] as Dictionary).duplicate(true)
	assert_true(_contains_error(_errors(duplicate, false), "player and eight Town residents"))
	var wrong_role := _valid_fixture()
	((_manifest(wrong_role)["silhouettes"] as Array)[0] as Dictionary)["role"] = "resident"
	assert_true(_contains_error(_errors(wrong_role, false), "wrong player/resident role"))


func test_player_animation_requires_32x48_bottom_center_and_four_direction_states() -> void:
	var wrong_size := _valid_fixture()
	(_manifest(wrong_size)["player_animation"] as Dictionary)["frame_width"] = 68
	assert_true(_contains_error(_errors(wrong_size, false), "exactly 32x48"))
	var wrong_pivot := _valid_fixture()
	(_manifest(wrong_pivot)["player_animation"] as Dictionary)["pivot"] = [16, 47]
	assert_true(_contains_error(_errors(wrong_pivot, false), "bottom-center (16,44)"))
	var missing_direction := _valid_fixture()
	var animations: Array = (_manifest(missing_direction)["player_animation"] as Dictionary)["animations"]
	animations.remove_at(7)
	assert_true(_contains_error(_errors(missing_direction, false), "exact four-direction idle and walk"))
	var duplicate := _valid_fixture()
	var duplicate_animations: Array = (_manifest(duplicate)["player_animation"] as Dictionary)["animations"]
	duplicate_animations[7] = (duplicate_animations[6] as Dictionary).duplicate(true)
	assert_true(_contains_error(_errors(duplicate, false), "exact four-direction idle and walk"))


func test_frame_overflow_and_idle_as_walk_spoof_fail_closed() -> void:
	var overflow := _valid_fixture()
	var animations: Array = (_manifest(overflow)["player_animation"] as Dictionary)["animations"]
	(animations[4] as Dictionary)["frame_start"] = 15
	(animations[4] as Dictionary)["frame_count"] = 2
	assert_true(_contains_error(_errors(overflow, false), "frame range is out of bounds"))
	var one_frame_walk := _valid_fixture()
	var one_frame: Dictionary = ((_manifest(one_frame_walk)["player_animation"] as Dictionary)["animations"] as Array)[4]
	one_frame["frame_count"] = 1
	assert_true(_contains_error(_errors(one_frame_walk, false), "at least two frames"))
	var idle_spoof := _valid_fixture()
	var spoof_animations: Array = (_manifest(idle_spoof)["player_animation"] as Dictionary)["animations"]
	var idle: Dictionary = spoof_animations[0]
	var walk: Dictionary = spoof_animations[4]
	walk["row"] = idle["row"]
	walk["frame_start"] = idle["frame_start"]
	walk["frame_count"] = idle["frame_count"]
	var errors := _errors(idle_spoof, false)
	assert_true(_contains_error(errors, "idle frames cannot masquerade as walk"))
	var partial_overlap := _valid_fixture()
	var overlap_animations: Array = \
		(_manifest(partial_overlap)["player_animation"] as Dictionary)["animations"]
	var overlap_idle: Dictionary = overlap_animations[0]
	var overlap_walk: Dictionary = overlap_animations[4]
	overlap_walk["row"] = overlap_idle["row"]
	overlap_walk["frame_start"] = overlap_idle["frame_start"]
	overlap_walk["frame_count"] = 3
	assert_true(_contains_error(_errors(partial_overlap, false), "frame overlap"))
	var wrong_role := _valid_fixture()
	((_manifest(wrong_role)["files"] as Array)[0] as Dictionary)["role"] = \
		"qinghe_town_atlas"
	assert_true(_contains_error(_errors(wrong_role, false), "player_animation capability"))


func test_exact_png_hash_bytes_dimensions_and_import_policy_fail_closed() -> void:
	var hash_drift := _valid_fixture()
	((_manifest(hash_drift)["files"] as Array)[0] as Dictionary)["sha256"] = "0".repeat(64)
	assert_true(_contains_error(_errors(hash_drift), "PNG exact-byte hash drift"))
	var byte_drift := _valid_fixture()
	((_manifest(byte_drift)["files"] as Array)[0] as Dictionary)["byte_count"] = 1
	assert_true(_contains_error(_errors(byte_drift), "PNG exact-byte count drift"))
	var dimension_drift := _valid_fixture()
	((_manifest(dimension_drift)["files"] as Array)[0] as Dictionary)["width"] = 511
	assert_true(_contains_error(_errors(dimension_drift), "PNG dimension drift"))
	var import_drift := _valid_fixture()
	_files(import_drift)[IMPORT_PATH] = "[params]\ncompress/mode=1\n".to_utf8_buffer()
	var import_file: Dictionary = (_manifest(import_drift)["files"] as Array)[0]
	import_file["import_sha256"] = _sha256(_files(import_drift)[IMPORT_PATH])
	import_file["import_byte_count"] = (_files(import_drift)[IMPORT_PATH] as PackedByteArray).size()
	assert_true(_contains_error(_errors(import_drift), "runtime import policy is missing"))
	var comment_spoof := _valid_fixture()
	var spoof_bytes := ("; importer=\"texture\" source_file=\"%s\" compress/mode=0 " +
		"mipmaps/generate=false process/fix_alpha_border=true " +
		"process/premult_alpha=false process/size_limit=0\n[params]\ncompress/mode=1\n") \
		% PNG_PATH
	_files(comment_spoof)[IMPORT_PATH] = spoof_bytes.to_utf8_buffer()
	var spoof_file: Dictionary = (_manifest(comment_spoof)["files"] as Array)[0]
	spoof_file["import_sha256"] = _sha256(_files(comment_spoof)[IMPORT_PATH])
	spoof_file["import_byte_count"] = \
		(_files(comment_spoof)[IMPORT_PATH] as PackedByteArray).size()
	assert_true(_contains_error(_errors(comment_spoof), "runtime import policy is missing"))


func test_opaque_and_baked_checkerboard_pngs_are_rejected() -> void:
	var opaque := _valid_fixture()
	var opaque_image := Image.create(8, 8, false, Image.FORMAT_RGB8)
	opaque_image.fill(Color(0.2, 0.4, 0.6))
	_replace_png(opaque, opaque_image)
	assert_true(_contains_error(_errors(opaque), "PNG is opaque"))
	var checker := _valid_fixture()
	var checker_image := Image.create(8, 8, false, Image.FORMAT_RGB8)
	for y in 8:
		for x in 8:
			checker_image.set_pixel(x, y,
				Color(0.82, 0.82, 0.82) if (x + y) % 2 == 0 else Color(0.62, 0.62, 0.62))
	_replace_png(checker, checker_image)
	var errors := _errors(checker)
	assert_true(_contains_error(errors, "baked checkerboard"))
	var transparent := _valid_fixture()
	var transparent_image := Image.create(8, 8, false, Image.FORMAT_RGBA8)
	transparent_image.fill(Color(0.0, 0.0, 0.0, 0.0))
	_replace_png(transparent, transparent_image)
	assert_true(_contains_error(_errors(transparent), "PNG is opaque"))
	var translucent_checker := _valid_fixture()
	var translucent_image := Image.create(8, 8, false, Image.FORMAT_RGBA8)
	for y in 8:
		for x in 8:
			translucent_image.set_pixel(x, y,
				Color(0.82, 0.82, 0.82, 0.99) if (x + y) % 2 == 0 \
				else Color(0.62, 0.62, 0.62, 0.99))
	_replace_png(translucent_checker, translucent_image)
	var translucent_errors := _errors(translucent_checker)
	assert_true(_contains_error(translucent_errors, "baked checkerboard"))


func test_path_escape_casefold_duplicate_unknown_and_region_alias_fail_closed() -> void:
	var escaped := _valid_fixture()
	var escaped_file: Dictionary = (_manifest(escaped)["files"] as Array)[0]
	escaped_file["path"] = QingheRuntimeVisualManifest.ASSET_ROOT + "../escape.png"
	assert_true(_contains_error(_errors(escaped, false), "escapes"))
	var casefold := _valid_fixture()
	var copied_file: Dictionary = ((_manifest(casefold)["files"] as Array)[0] as Dictionary).duplicate(true)
	copied_file["id"] = "town.second"
	copied_file["path"] = PNG_PATH.to_upper()
	copied_file["import_path"] = IMPORT_PATH.to_upper()
	(_manifest(casefold)["files"] as Array).append(copied_file)
	var receipt: Dictionary = _manifest(casefold)["source_receipt"]
	receipt["runtime_paths"] = [PNG_PATH, IMPORT_PATH, PNG_PATH.to_upper(), IMPORT_PATH.to_upper()]
	assert_true(_contains_error(_errors(casefold, false), "duplicated case-insensitively"))
	var unknown := _valid_fixture()
	((_manifest(unknown)["terrain_bindings"] as Array)[0] as Dictionary)["file_id"] = "missing"
	assert_true(_contains_error(_errors(unknown, false), "references an unknown file"))
	var alias := _valid_fixture()
	var terrain: Array = _manifest(alias)["terrain_bindings"]
	(terrain[1] as Dictionary)["region"] = (terrain[0] as Dictionary)["region"]
	assert_true(_contains_error(_errors(alias, false), "duplicate one atlas region"))
	var out_of_bounds := _valid_fixture()
	((_manifest(out_of_bounds)["hud_bindings"] as Array)[0] as Dictionary)["region"] = [510, 479, 16, 16]
	assert_true(_contains_error(_errors(out_of_bounds, false), "region is out of bounds"))


func test_living_trade_icons_and_hud_states_are_exact() -> void:
	var icon_missing := _valid_fixture()
	(_manifest(icon_missing)["living_icon_bindings"] as Array).remove_at(4)
	assert_true(_contains_error(_errors(icon_missing, false), "living icon categories are missing"))
	var hud_missing := _valid_fixture()
	(_manifest(hud_missing)["hud_bindings"] as Array).remove_at(5)
	assert_true(_contains_error(_errors(hud_missing, false), "HUD states are missing"))
	var hud_duplicate := _valid_fixture()
	var hud: Array = _manifest(hud_duplicate)["hud_bindings"]
	hud[5] = (hud[4] as Dictionary).duplicate(true)
	assert_true(_contains_error(_errors(hud_duplicate, false), "HUD states are missing"))


func test_encounter_admission_and_battle_cues_are_rejected_from_town_pack() -> void:
	var encounter := _valid_fixture()
	_manifest(encounter)["admitted_encounter_ids"] = ["encounter.qinghe.spatial_duel"]
	assert_true(_contains_error(_errors(encounter, false), "must remain empty"))
	var cue := _valid_fixture()
	_manifest(cue)["battle_cues"] = [{"cue": "basic_attack"}]
	var cue_errors := _errors(cue, false)
	assert_true(_contains_error(cue_errors, "battle cues are rejected"))
	assert_true(_contains_error(cue_errors, "keys must match"))
	var battle_role := _valid_fixture()
	((_manifest(battle_role)["files"] as Array)[0] as Dictionary)["role"] = "battle_skill_fx"
	assert_true(_contains_error(_errors(battle_role, false), "rejected from the Town-only pack"))


func test_validator_is_pure_and_never_binds_runtime_or_mutates_state_rng_or_files() -> void:
	var fixture := _valid_fixture()
	var state := SkeletonGameState.new_game(1414)
	var state_hash := StateHash.of(state)
	var rng := RandomNumberGenerator.new()
	var control := RandomNumberGenerator.new()
	rng.seed = 1414
	control.seed = 1414
	var files_before := _files(fixture).duplicate(true)
	var user_files_before := DirAccess.get_files_at("user://")
	assert_eq(_errors(fixture), PackedStringArray())
	assert_eq(StateHash.of(state), state_hash)
	assert_eq(rng.randi(), control.randi())
	assert_eq(_files(fixture), files_before)
	assert_eq(DirAccess.get_files_at("user://"), user_files_before)
	assert_false(_manifest(fixture).has("runtime_binding"))
	assert_eq(String(_manifest(fixture)["runtime_binding_status"]), "NOT_BOUND")


func test_a9_historical_manifest_remains_byte_exact_and_zero_admission() -> void:
	assert_true(FileAccess.file_exists(A9_MANIFEST_PATH))
	assert_eq(FileAccess.get_sha256(A9_MANIFEST_PATH), A9_MANIFEST_SHA256)
	var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string(A9_MANIFEST_PATH))
	assert_typeof(raw, TYPE_DICTIONARY)
	assert_eq((raw as Dictionary)["runtime_admitted_encounter_ids"], [])


func test_integer_overflow_cannot_admit_outside_regions_or_animation_frames() -> void:
	var fixture := _valid_fixture()
	_manifest(fixture)["terrain_bindings"][0]["region"] = [9223372036854775807, 0, 16, 16]
	assert_true(_contains_error(_errors(fixture), "region is out of bounds"))
	fixture = _valid_fixture()
	_manifest(fixture)["player_animation"]["animations"][4]["frame_start"] = 9223372036854775807
	assert_true(_contains_error(_errors(fixture), "frame range is out of bounds"))


func test_malformed_public_values_return_rejection_without_conversion_errors() -> void:
	var fixture := _valid_fixture()
	for bad in [[], {}, null, true, 42]:
		_manifest(fixture)["schema_id"] = bad
		assert_false(_errors(fixture).is_empty())
		assert_false(QingheRuntimeVisualManifest.is_candidate_valid(_manifest(fixture), true, _files(fixture)))
	fixture = _valid_fixture()
	_manifest(fixture)["files"] = 42
	assert_false(_errors(fixture).is_empty())
	fixture = _valid_fixture()
	_manifest(fixture)["source_receipt"]["byte_count"] = []
	assert_false(_errors(fixture).is_empty())
	fixture = _valid_fixture()
	_manifest(fixture)["files"][0]["width"] = {}
	assert_false(_errors(fixture).is_empty())
	fixture = _valid_fixture()
	_manifest(fixture)["player_animation"]["animations"][0]["id"] = []
	assert_false(_errors(fixture).is_empty())
	fixture = _valid_fixture()
	_manifest(fixture)["terrain_bindings"][0]["region"] = [0, 0, INF, 16]
	assert_false(_errors(fixture).is_empty())
	for bad in [INF, -INF, NAN, 9223372036854775808.0, 1.5, true]:
		assert_false(QingheRuntimeVisualManifest._is_integer(bad))
	assert_true(QingheRuntimeVisualManifest._is_integer(32.0))


func test_import_policy_rejects_boolean_integer_coercion() -> void:
	var fixture := _valid_fixture()
	var bytes := _import_bytes().get_string_from_utf8().replace("mipmaps/generate=false", "mipmaps/generate=0").to_utf8_buffer()
	_files(fixture)[IMPORT_PATH] = bytes
	_manifest(fixture)["files"][0]["import_sha256"] = _sha256(bytes)
	_manifest(fixture)["files"][0]["import_byte_count"] = bytes.size()
	assert_true(_contains_error(_errors(fixture), "runtime import policy is missing exact"))
