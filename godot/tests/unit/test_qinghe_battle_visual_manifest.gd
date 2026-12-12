extends GutTest

const MANIFEST_PATH := QingheBattleVisualManifest.MANIFEST_PATH


func _raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(MANIFEST_PATH))
	assert_typeof(parsed, TYPE_DICTIONARY)
	return (parsed as Dictionary).duplicate(true)


func _all_payload_bytes() -> Dictionary:
	var out := {}
	for path_v in QingheBattleVisualManifest.EXPECTED_PATH_BY_ID.values():
		var path := String(path_v)
		out[path] = FileAccess.get_file_as_bytes(path)
	return out


func _has_error(errors: PackedStringArray, code: String) -> bool:
	for error_v in errors:
		if String(error_v).begins_with(code):
			return true
	return false


func test_exact_closed_pack_loads_atomically() -> void:
	assert_eq(FileAccess.get_sha256(MANIFEST_PATH), QingheBattleVisualManifest.MANIFEST_SHA256)
	var loaded := QingheBattleVisualManifest.load_default()
	assert_true(bool(loaded["admitted"]), "all exact payload bytes must admit as one pack")
	assert_eq(loaded["errors"], PackedStringArray())
	var manifest: Dictionary = loaded["manifest"]
	assert_eq(int(manifest["schema_version"]), 2)
	assert_eq(String(manifest["classification"]), "RUNTIME_BATTLE_VISUAL_ADMISSION")
	assert_eq(String(manifest["consumer"]),
		"QINGHE_REPORT_ONLY_BATTLE_VISUAL_RUNTIME_CONSUMER")
	assert_eq(int(manifest["report_schema_version"]), 3)
	assert_eq(int(manifest["arena_schema_version"]), 2)
	assert_eq(String(manifest["runtime_binding"]), "ADMITTED")
	assert_eq(String(manifest["HUMAN_ACCEPTANCE"]), "NOT_RUN")
	assert_eq((manifest["files"] as Array).size(), 12)
	assert_eq((loaded["catalog"] as Dictionary).keys().size(), 4)


func test_exact_atlas_dimensions_import_policy_and_identity_files_are_distinct() -> void:
	var loaded := QingheBattleVisualManifest.load_default()
	assert_true(bool(loaded["admitted"]))
	var catalog: Dictionary = loaded["catalog"]
	var paths: Array[String] = []
	var hashes: Array[String] = []
	for character_id in QingheBattleVisualManifest.ACTOR_IDS:
		var actor: Dictionary = (catalog["actors"] as Dictionary)[character_id]
		assert_eq(int(actor["frame_size"][0]), 48)
		assert_eq(int(actor["frame_size"][1]), 48)
		assert_eq(int(actor["pivot"][0]), 24)
		assert_eq(int(actor["pivot"][1]), 44)
		assert_eq(actor["facings"], ["south", "west", "east", "north"])
		var file: Dictionary = (catalog["files"] as Dictionary)[actor["file_id"]]
		paths.append(String(file["path"]))
		hashes.append(String(file["sha256"]))
		var texture := load(String(file["path"])) as Texture2D
		assert_not_null(texture)
		assert_eq(Vector2i(texture.get_width(), texture.get_height()), Vector2i(768, 576))
		var import_file: Dictionary = (catalog["files"] as Dictionary)[
			"import." + String(actor["file_id"])]
		var import_text := FileAccess.get_file_as_string(String(import_file["path"]))
		assert_true(import_text.contains("compress/mode=0"))
		assert_true(import_text.contains("mipmaps/generate=false"))
		assert_true(import_text.contains("process/premult_alpha=false"))
	assert_eq(paths.size(), 3)
	assert_ne(paths[1], paths[2], "A-He and Shen must not share an identity path")
	assert_ne(hashes[1], hashes[2], "A-He and Shen must not share atlas bytes")


func test_actor_clip_sets_and_all_seven_skill_tuples_are_exact_and_distinct() -> void:
	var loaded := QingheBattleVisualManifest.load_default()
	var catalog: Dictionary = loaded["catalog"]
	var actors: Dictionary = catalog["actors"]
	for character_id in QingheBattleVisualManifest.ACTOR_IDS:
		var clips: Dictionary = (actors[character_id] as Dictionary)["clips_by_id"]
		for clip_id in QingheBattleVisualManifest.RESIDENT_CLIPS:
			assert_true(clips.has(clip_id))
			assert_eq((clips[clip_id] as Dictionary)["facings_by_id"].keys().size(), 4)
	assert_eq(((actors["npc.qinghe.chen_yu"] as Dictionary)["clips_by_id"] as Dictionary).size(), 12)
	assert_eq(((actors["npc.qinghe.a_he"] as Dictionary)["clips_by_id"] as Dictionary).size(), 5)
	assert_eq(((actors["npc.qinghe.shen_shuoshu"] as Dictionary)["clips_by_id"] as Dictionary).size(), 5)
	var body_ids := {}
	var body_hashes := {}
	var fx_ids := {}
	var fx_hashes := {}
	for pair_v in QingheBattleVisualManifest.TECHNIQUE_PAIRS:
		var pair: Array = pair_v
		var cue: Dictionary = (catalog["cues"] as Dictionary)[
			String(pair[0]) + "\u001f" + String(pair[1])]
		assert_eq(String(cue["body_clip_id"]), String(pair[2]))
		assert_eq(String(cue["fx_clip_id"]), String(pair[3]))
		body_ids[cue["body_clip_id"]] = true
		body_hashes[cue["body_ordered_frame_rgba_sha256"]] = true
		fx_ids[cue["fx_clip_id"]] = true
		fx_hashes[cue["fx_ordered_frame_rgba_sha256"]] = true
	assert_eq(body_ids.size(), 7)
	assert_eq(body_hashes.size(), 7)
	assert_eq(fx_ids.size(), 7)
	assert_eq(fx_hashes.size(), 7)


func test_atlas_map_is_exhaustive_and_receipts_preserve_source_chains() -> void:
	var atlas_map: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
		QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["receipt.atlas_map"]))
	assert_eq((atlas_map["cells"] as Array).size(), 363)
	assert_eq((atlas_map["atlases"] as Array).size(), 5)
	assert_eq((atlas_map["source_packets"] as Array).size(), 5)
	var kinds := {"actor": 0, "fx": 0, "obstacle": 0}
	for cell_v in atlas_map["cells"]:
		var cell: Dictionary = cell_v
		assert_eq((cell["translation"] as Array).size(), 2)
		assert_eq((cell["destination_rect"] as Array).size(), 4)
		assert_eq(String(cell["source_png_sha256"]).length(), 64)
		assert_eq(String(cell["source_rgba_sha256"]).length(), 64)
		assert_eq(String(cell["destination_rgba_sha256"]).length(), 64)
		kinds[String(cell["kind"])] = int(kinds[String(cell["kind"])]) + 1
	assert_eq(kinds, {"actor": 328, "fx": 28, "obstacle": 7})
	var provenance := FileAccess.get_file_as_string(
		QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["receipt.provenance"])
	for chain_v in QingheBattleVisualManifest.SOURCE_CHAINS:
		for item in chain_v["evidence"]:
			assert_true(provenance.contains(String(item["sha256"])))
			assert_true(provenance.contains(String(item["role"])))
	assert_true(provenance.contains("A57_BASIC_ACTION_V1_SUPERSEDED_BY_ACCEPTED_R1"))
	assert_true(provenance.contains("A59_CHEN_SKILL_V1_VISUAL_HOLD_SUPERSEDED_ONLY_BY_ACCEPTED_R1"))
	assert_true(provenance.contains(QingheBattleVisualManifest.LICENSE_DECISION))
	assert_true(provenance.contains("Decision question:"))
	assert_true(provenance.contains("Stop line:"))
	assert_true(provenance.contains("HUMAN_ACCEPTANCE = NOT_RUN"))


func test_schema_path_hash_byte_and_namespace_faults_reject_whole_pack() -> void:
	var extra := _raw()
	extra["partial_actor"] = true
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(extra), "E_EXACT_KEYS"))
	var wrong_consumer := _raw()
	wrong_consumer["consumer"] = "not_the_consumer"
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(wrong_consumer), "E_CONSUMER"))
	var traversal := _raw()
	(traversal["files"][2] as Dictionary)["path"] = \
		"res://labs/skeleton_lab/assets/qinghe_battle_runtime_v1/actors/../chen_yu.png"
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(traversal), "E_PATH_TRAVERSAL"))
	var bad_hash := _raw()
	(bad_hash["files"][2] as Dictionary)["sha256"] = "0".repeat(64)
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(bad_hash), "E_FILE_HASH"))
	var bad_bytes := _raw()
	(bad_bytes["files"][2] as Dictionary)["byte_count"] = 1
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(bad_bytes), "E_FILE_BYTES"))
	var overrides := _all_payload_bytes()
	overrides[QingheBattleVisualManifest.ASSET_ROOT + "undeclared.bin"] = PackedByteArray([1])
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(_raw(), overrides),
		"E_NAMESPACE_CLOSURE"))


func test_pixel_or_import_drift_cannot_partially_admit() -> void:
	var overrides := _all_payload_bytes()
	var actor_path := String(QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["actor.a_he"])
	var drifted: PackedByteArray = (overrides[actor_path] as PackedByteArray).duplicate()
	drifted[drifted.size() - 1] = drifted[drifted.size() - 1] ^ 1
	overrides[actor_path] = drifted
	var errors := QingheBattleVisualManifest.validate_dict(_raw(), overrides)
	assert_true(_has_error(errors, "E_FILE_HASH"))
	var bad_import := _raw()
	var import_file: Dictionary = bad_import["files"][3]
	import_file["sha256"] = "0".repeat(64)
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(bad_import), "E_FILE_HASH"))


func test_duplicate_identity_or_cue_and_missing_clip_fail_closed() -> void:
	var alias := _raw()
	(alias["actors"][1] as Dictionary)["file_id"] = \
		String((alias["actors"][2] as Dictionary)["file_id"])
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(alias), "E_ACTOR_IDENTITY"))
	var missing_clip := _raw()
	(missing_clip["actors"][0] as Dictionary)["clips"].remove_at(11)
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(missing_clip), "E_CLIP_SET"))
	var duplicate_cue := _raw()
	(duplicate_cue["cue_bindings"][1] as Dictionary)["animation_cue"] = \
		String((duplicate_cue["cue_bindings"][0] as Dictionary)["animation_cue"])
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(duplicate_cue), "E_CUE_PAIR"))


func _map() -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string(
		QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["receipt.atlas_map"]))


func _semantic_map_errors(atlas_map: Dictionary, overrides: Dictionary = {}) -> PackedStringArray:
	# Exercise the production semantic gate directly, independently of outer file pins.
	var raw := _raw()
	var files: Dictionary = QingheBattleVisualManifest.build_catalog(raw)["files"]
	var errors := PackedStringArray()
	var images := QingheBattleVisualManifest._load_images(files, overrides, errors)
	var cells := {}
	var actors := QingheBattleVisualManifest._validate_actors(raw["actors"], files, images, cells, errors)
	QingheBattleVisualManifest._validate_cues(raw["cue_bindings"], actors, files, images, cells, errors)
	QingheBattleVisualManifest._validate_obstacles(raw["obstacle_bindings"], files, images, cells, errors)
	QingheBattleVisualManifest._validate_map_cells(atlas_map["cells"], images, cells, errors)
	return errors


func test_schema2_exact_file_sources_and_five_named_evidence_chains() -> void:
	assert_eq(_semantic_map_errors(_map()), PackedStringArray())
	var raw := _raw()
	for file in raw["files"]:
		assert_eq(file["source_id"], QingheBattleVisualManifest.EXPECTED_SOURCE_ID_BY_FILE[file["id"]])
	var old := _raw()
	old["schema_version"] = 1
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(old), "E_SCHEMA_VERSION"))
	var wrong_source := _raw()
	wrong_source["files"][3]["source_id"] = "A29_GODOT_IMPORT_POLICY"
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(wrong_source), "E_FILE_SOURCE_ID"))
	for mutation in ["provider", "selected_scope", "packet_id"]:
		var bad := _raw()
		bad["provenance"]["source_chains"][0][mutation] = "incorrect"
		assert_true(_has_error(QingheBattleVisualManifest.validate_dict(bad), "E_SOURCE_CHAIN_VALUE"))
	for field in ["role", "sha256", "byte_count"]:
		var bad := _raw()
		bad["provenance"]["source_chains"][0]["evidence"][0][field] = 1 if field == "byte_count" else "incorrect"
		assert_true(_has_error(QingheBattleVisualManifest.validate_dict(bad), "E_SOURCE_EVIDENCE_PIN"))
	var wrong_type := _raw()
	wrong_type["provenance"]["source_chains"][0]["evidence"][0]["byte_count"] = true
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(wrong_type), "E_SOURCE_EVIDENCE_PIN"))
	var extra := _raw()
	extra["provenance"]["source_chains"][0]["evidence"][0]["generic_release"] = "incorrect"
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(extra), "E_EXACT_KEYS"))


func test_map_rejects_safe_source_alias_and_wrong_packet_beyond_file_hash() -> void:
	for field in ["source_path", "source_packet", "source_png_sha256"]:
		var atlas_map := _map()
		atlas_map["cells"][0][field] = "frames/chen_yu/same_pixel_alias.png" if field == "source_path" else "incorrect"
		assert_true(_has_error(_semantic_map_errors(atlas_map), "E_ATLAS_MAP_SOURCE_TUPLE"), field)
	var index_drift := _map()
	index_drift["cells"][4]["frame_index"] = 4
	assert_true(_has_error(_semantic_map_errors(index_drift), "E_ATLAS_MAP_SEMANTIC"),
		"west frame is local ordinal 0, not atlas column 4")
	var translated := _map()
	translated["cells"][0]["translation"] = [0, -1]
	assert_true(_has_error(_semantic_map_errors(translated), "E_ATLAS_MAP_TRANSLATION"))
	var identity := _map()
	identity["cells"][0]["destination_rgba_sha256"] = "a".repeat(64)
	assert_true(_has_error(_semantic_map_errors(identity), "E_ATLAS_MAP_SOURCE_IDENTITY"))


func test_both_body_bottom45_gates_reject_actual_shifted_bottom44_pixels() -> void:
	var path := String(QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["actor.chen_yu"])
	var image := Image.new()
	assert_eq(image.load_png_from_buffer(FileAccess.get_file_as_bytes(path)), OK)
	image.convert(Image.FORMAT_RGBA8)
	var original := image.get_region(Rect2i(0, 0, 48, 48))
	var positive := PackedStringArray()
	QingheBattleVisualManifest._validate_visible_cell(original, [0, 0, 48, 48], true, "positive", positive)
	assert_eq(positive, PackedStringArray())
	image.fill_rect(Rect2i(0, 0, 48, 48), Color(0, 0, 0, 0))
	image.blit_rect(original, Rect2i(0, 1, 48, 47), Vector2i.ZERO)
	assert_eq(QingheBattleVisualManifest._cell_alpha_bottom(image, [0, 0, 48, 48]), 44)
	var overrides := _all_payload_bytes()
	overrides[path] = image.save_png_to_buffer()
	var errors := _semantic_map_errors(_map(), overrides)
	assert_true(_has_error(errors, "E_ACTOR_PIVOT_ROW"))
	assert_true(_has_error(errors, "E_ATLAS_MAP_ACTOR_PIVOT"))
	assert_true(_has_error(errors, "E_ATLAS_MAP_DESTINATION_HASH"))


func test_unused_transparent_cell_rejects_hidden_rgb_beyond_file_hash() -> void:
	var path := String(QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["actor.a_he"])
	var image := Image.new()
	assert_eq(image.load_png_from_buffer(FileAccess.get_file_as_bytes(path)), OK)
	image.convert(Image.FORMAT_RGBA8)
	assert_true(QingheBattleVisualManifest._cell_is_zero(image, [48, 0, 48, 48]))
	image.set_pixel(48, 0, Color8(7, 0, 0, 0))
	assert_false(QingheBattleVisualManifest._cell_is_zero(image, [48, 0, 48, 48]))
	var overrides := _all_payload_bytes()
	overrides[path] = image.save_png_to_buffer()
	assert_true(_has_error(_semantic_map_errors(_map(), overrides), "E_UNDECLARED_ACTOR_CELL"))


func test_obstacle_pixels_and_override_namespace_remain_closed() -> void:
	var overrides := _all_payload_bytes()
	var path := String(QingheBattleVisualManifest.EXPECTED_PATH_BY_ID["environment.obstacles"])
	var image := Image.new()
	assert_eq(image.load_png_from_buffer(overrides[path]), OK)
	image.convert(Image.FORMAT_RGBA8)
	image.set_pixel(0, 0, Color8(13, 0, 0, 0))
	overrides[path] = image.save_png_to_buffer()
	assert_true(_has_error(_semantic_map_errors(_map(), overrides), "E_ATLAS_MAP_DESTINATION_HASH"))
	var missing := _all_payload_bytes()
	missing.erase(path)
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(_raw(), missing), "E_NAMESPACE_CLOSURE"))
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(_raw(), missing), "E_FILE_MISSING"))
	var alias := _all_payload_bytes()
	alias[path.to_upper()] = alias[path]
	assert_true(_has_error(QingheBattleVisualManifest.validate_dict(_raw(), alias), "E_NAMESPACE_CLOSURE"))
