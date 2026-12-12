class_name QingheVisualManifest
extends RefCounted
## Fail-closed loader for the first Qinghe visual source-admission capsule.
##
## The loader returns detached presentation metadata only. It receives no GameState,
## SaveManager, reducer, or RNG object and cannot promote a source into runtime use.

const MANIFEST_PATH := "res://labs/skeleton_lab/assets/qinghe_visual_v2/manifest.json"
const ASSET_ROOT := "res://labs/skeleton_lab/assets/qinghe_visual_v2/"
const SCHEMA_ID := "jianghu.qinghe_visual_asset_manifest"
const SCHEMA_VERSION := 1
const REQUIRED_ENCOUNTERS: PackedStringArray = [
	"encounter.qinghe.spatial_duel",
	"encounter.qinghe.a_he_teahouse_assault",
]
const REQUIRED_PLAYER_LOADOUTS: PackedStringArray = [
	"npc.qinghe.chen_yu",
	"npc.qinghe.chen_yu.control",
	"npc.qinghe.chen_yu.oneshot",
	"npc.qinghe.chen_yu.breakout_focus",
]
const REQUIRED_ACTOR_STATES: PackedStringArray = [
	"battle_idle", "move_south", "move_east", "move_north", "move_west",
	"basic_attack", "hit", "down",
]
const REQUIRED_WALK_DIRECTIONS: PackedStringArray = ["south", "east", "north", "west"]
const EXPECTED_UNRESOLVED_CATEGORIES: PackedStringArray = [
	"town_tiles", "exterior_buildings", "interiors", "roof_cutaway",
	"living_action_props", "hud_and_tabs", "obstacle_environment",
	"battle_actor_sprites", "battle_actor_states", "skill_animation_fx",
	"legacy_skill_cue_contract", "arena_loadout_compatibility",
	"state_loadout_domain_validation",
]
const TOP_KEYS: PackedStringArray = [
	"schema_id", "schema_version", "pack_id", "classification", "exact_baseline",
	"provenance_path", "provenance_sha256", "decision_question", "stop_line",
	"human_acceptance", "required_encounter_ids", "runtime_admitted_encounter_ids",
	"unresolved_categories", "sources", "encounter_closures",
]
const BASELINE_KEYS: PackedStringArray = ["head_sha", "tree_sha"]
const SOURCE_KEYS: PackedStringArray = [
	"id", "source_locator", "source_sha256", "byte_count", "tool_or_author",
	"provenance", "ownership_basis", "ownership_limit", "source_receipt_path",
	"source_receipt_status", "license", "decision_question", "adopted", "rejected",
	"adopted_use", "rejection_reason", "runtime_paths", "stop_line", "files",
	"animation_set",
]
const LICENSE_KEYS: PackedStringArray = [
	"name", "url", "reviewed_on", "grant_summary", "restrictions",
]
const FILE_KEYS: PackedStringArray = [
	"path", "sha256", "byte_count", "width", "height", "media_type", "role",
]
const ANIMATION_SET_KEYS: PackedStringArray = [
	"sheet_width", "sheet_height", "cell_width", "cell_height", "columns", "rows",
	"animations",
]
const ANIMATION_KEYS: PackedStringArray = [
	"id", "row", "frame_start", "frame_count", "directions",
]
const CLOSURE_KEYS: PackedStringArray = [
	"encounter_id", "status", "required_unit_ids", "required_player_loadout_ids",
	"required_loadout_ids", "player_loadout_domain_status", "state_domain_blocker",
	"required_actor_ids", "required_actor_states", "required_skill_ids", "required_animation_cues",
	"blocked_skill_ids_without_animation_cue", "runtime_incompatible_player_loadout_ids",
	"actor_requirements", "skill_requirements", "environment_requirements",
	"missing_requirements",
]
const ACTOR_REQUIREMENT_KEYS: PackedStringArray = [
	"actor_id", "status", "source_id", "required_compatible_cues",
	"compatible_animation_cues", "required_animation_states",
	"compatible_animation_states", "frame_range",
]
const SKILL_REQUIREMENT_KEYS: PackedStringArray = [
	"skill_id", "animation_cue", "status", "source_id", "required_actor_ids",
	"compatible_actor_ids", "frame_range",
]
const ENVIRONMENT_REQUIREMENT_KEYS: PackedStringArray = ["category", "status", "source_id"]

const VALUE_SHAPES := {
	"layout": {
		"schema_id": "string",
		"schema_version": "integer",
		"source_character_id": "string",
		"animation_group_id": "string",
		"sheet": "layout_sheet",
		"animations": "animation[]"
	},
	"layout_sheet": {
		"width": "integer",
		"height": "integer",
		"cell_width": "integer",
		"cell_height": "integer",
		"columns": "integer",
		"rows": "integer",
		"pivot": "string"
	},
	"manifest": {
		"schema_id": "string",
		"schema_version": "integer",
		"pack_id": "string",
		"classification": "string",
		"exact_baseline": "baseline",
		"provenance_path": "string",
		"provenance_sha256": "string",
		"decision_question": "string",
		"stop_line": "string",
		"human_acceptance": "string",
		"required_encounter_ids": "string[]",
		"runtime_admitted_encounter_ids": "string[]",
		"unresolved_categories": "string[]",
		"sources": "source[]",
		"encounter_closures": "closure[]"
	},
	"baseline": {
		"head_sha": "string",
		"tree_sha": "string"
	},
	"source": {
		"id": "string",
		"source_locator": "string",
		"source_sha256": "string",
		"byte_count": "integer",
		"tool_or_author": "string",
		"provenance": "string",
		"ownership_basis": "string",
		"ownership_limit": "string",
		"source_receipt_path": "string",
		"source_receipt_status": "string",
		"license": "license",
		"decision_question": "string",
		"adopted": "boolean",
		"rejected": "boolean",
		"adopted_use": "string",
		"rejection_reason": "string",
		"runtime_paths": "string[]",
		"stop_line": "string",
		"files": "file[]",
		"animation_set": "animation_set?"
	},
	"license": {
		"name": "string",
		"url": "string",
		"reviewed_on": "string",
		"grant_summary": "string",
		"restrictions": "string"
	},
	"file": {
		"path": "string",
		"sha256": "string",
		"byte_count": "integer",
		"width": "integer",
		"height": "integer",
		"media_type": "string",
		"role": "string"
	},
	"animation_set": {
		"sheet_width": "integer",
		"sheet_height": "integer",
		"cell_width": "integer",
		"cell_height": "integer",
		"columns": "integer",
		"rows": "integer",
		"animations": "animation[]"
	},
	"animation": {
		"id": "string",
		"row": "integer",
		"frame_start": "integer",
		"frame_count": "integer",
		"directions": "string[]"
	},
	"closure": {
		"encounter_id": "string",
		"status": "string",
		"required_unit_ids": "string[]",
		"required_player_loadout_ids": "string[]",
		"required_loadout_ids": "string[]",
		"player_loadout_domain_status": "string",
		"state_domain_blocker": "string",
		"required_actor_ids": "string[]",
		"required_actor_states": "string[]",
		"required_skill_ids": "string[]",
		"required_animation_cues": "string[]",
		"blocked_skill_ids_without_animation_cue": "string[]",
		"runtime_incompatible_player_loadout_ids": "string[]",
		"actor_requirements": "actor[]",
		"skill_requirements": "skill[]",
		"environment_requirements": "environment[]",
		"missing_requirements": "string[]"
	},
	"actor": {
		"actor_id": "string",
		"status": "string",
		"source_id": "string",
		"required_compatible_cues": "string[]",
		"compatible_animation_cues": "string[]",
		"required_animation_states": "string[]",
		"compatible_animation_states": "string[]",
		"frame_range": "integer[]"
	},
	"skill": {
		"skill_id": "string",
		"animation_cue": "string",
		"status": "string",
		"source_id": "string",
		"required_actor_ids": "string[]",
		"compatible_actor_ids": "string[]",
		"frame_range": "integer[]"
	},
	"environment": {
		"category": "string",
		"status": "string",
		"source_id": "string"
	}
}

const EXPECTED_CLOSURES := {
	"encounter.qinghe.spatial_duel": {
		"units": ["player", "rival"],
		"actors": ["npc.qinghe.chen_yu", "npc.qinghe.rival"],
		"loadouts": [
			"npc.qinghe.chen_yu", "npc.qinghe.chen_yu.control",
			"npc.qinghe.chen_yu.oneshot", "npc.qinghe.chen_yu.breakout_focus",
			"npc.qinghe.rival",
		],
		"skills": [
			"basic_attack", "skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang",
			"skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao",
			"skill.fist.leiyin_quan", "skill.blade.benlei_dao",
			"skill.blade.pudao_kan",
		],
		"cues": [
			"basic_attack", "fist_sweeping_arc", "palm_cold_wave",
			"hidden_knife_flight", "blade_wind_cleave", "blade_pudao_chop",
		],
		"blocked_skills": ["skill.fist.leiyin_quan", "skill.blade.benlei_dao"],
		"incompatible_loadouts": [
			"npc.qinghe.chen_yu.control", "npc.qinghe.chen_yu.oneshot",
			"npc.qinghe.chen_yu.breakout_focus",
		],
		"environments": ["obstacle_environment", "battle_hud"],
		"missing": [
			"Chen Yu actor sprite, eight required actor states, and cue compatibility",
			"rival actor sprite, eight required actor states, and cue compatibility",
			"all six declared battle cue animations or FX",
			"animation_cue contract for leiyin_quan and benlei_dao",
			"arena compatibility for control, oneshot, and breakout_focus player loadouts",
			"GameState player.loadout_id domain constraint to BUILD_CHOICES before encounter assembly",
			"arena obstacle art", "sparse battle HUD",
			"runtime import and exact-head native-frame evidence",
		],
	},
	"encounter.qinghe.a_he_teahouse_assault": {
		"units": ["player", "a_he"],
		"actors": ["npc.qinghe.chen_yu", "npc.qinghe.a_he"],
		"loadouts": [
			"npc.qinghe.chen_yu", "npc.qinghe.chen_yu.control",
			"npc.qinghe.chen_yu.oneshot", "npc.qinghe.chen_yu.breakout_focus",
			"npc.qinghe.a_he",
		],
		"skills": [
			"basic_attack", "skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang",
			"skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao",
			"skill.fist.leiyin_quan", "skill.blade.benlei_dao",
			"skill.blade.pudao_kan",
		],
		"cues": [
			"basic_attack", "fist_sweeping_arc", "palm_cold_wave",
			"hidden_knife_flight", "blade_wind_cleave", "blade_pudao_chop",
		],
		"blocked_skills": ["skill.fist.leiyin_quan", "skill.blade.benlei_dao"],
		"incompatible_loadouts": [
			"npc.qinghe.chen_yu.control", "npc.qinghe.chen_yu.oneshot",
			"npc.qinghe.chen_yu.breakout_focus",
		],
		"environments": ["east_teahouse_floor_1", "roof_cutaway", "battle_hud"],
		"missing": [
			"Chen Yu actor sprite, eight required actor states, and cue compatibility",
			"A He actor sprite, eight required actor states, and basic-attack compatibility",
			"all six declared battle cue animations or FX",
			"animation_cue contract for leiyin_quan and benlei_dao",
			"arena compatibility for control, oneshot, and breakout_focus player loadouts",
			"GameState player.loadout_id domain constraint to BUILD_CHOICES before encounter assembly",
			"teahouse interior and roof-cutaway art", "sparse battle HUD",
			"runtime import and exact-head native-frame evidence",
		],
	},
}


static func load_verified_manifest(path: String = MANIFEST_PATH) -> Dictionary:
	if not FileAccess.file_exists(path):
		return {}
	var parser := JSON.new()
	if parser.parse(FileAccess.get_file_as_string(path)) != OK:
		return {}
	if typeof(parser.data) != TYPE_DICTIONARY:
		return {}
	var raw: Dictionary = parser.data
	if not validate_dict(raw, true).is_empty():
		return {}
	return raw.duplicate(true)


static func validate_dict(raw: Variant, verify_files: bool = false) -> PackedStringArray:
	var errors := PackedStringArray()
	_validate_shape(raw, "manifest", "manifest", errors)
	if not errors.is_empty():
		return errors
	if typeof(raw) != TYPE_DICTIONARY:
		errors.append("manifest must be a Dictionary")
		return errors
	var manifest: Dictionary = raw
	_exact_keys(manifest, TOP_KEYS, "manifest", errors)
	if not _has_all(manifest, TOP_KEYS):
		return errors
	if String(manifest["schema_id"]) != SCHEMA_ID:
		errors.append("manifest schema_id is unknown")
	if int(manifest["schema_version"]) != SCHEMA_VERSION:
		errors.append("manifest schema_version is unknown")
	if not _nonempty_string(manifest["pack_id"]):
		errors.append("manifest pack_id is empty")
	var classification := String(manifest["classification"])
	if classification != "SOURCE_CANDIDATE":
		errors.append("A9 loader accepts SOURCE_CANDIDATE only")
	if String(manifest["human_acceptance"]) != "NOT_RUN":
		errors.append("HUMAN_ACCEPTANCE must remain NOT_RUN in this loader")
	for field in ["decision_question", "stop_line"]:
		if not _nonempty_string(manifest[field]):
			errors.append("manifest %s is empty" % field)
	_validate_baseline(manifest["exact_baseline"], errors)
	_validate_provenance(manifest, verify_files, errors)
	_validate_string_array(manifest["required_encounter_ids"], "required_encounter_ids", errors)
	if _strings(manifest["required_encounter_ids"]) != Array(REQUIRED_ENCOUNTERS):
		errors.append("required_encounter_ids must close the exact two reachable Town encounters")
	_validate_string_array(manifest["runtime_admitted_encounter_ids"],
		"runtime_admitted_encounter_ids", errors)
	_validate_string_array(manifest["unresolved_categories"], "unresolved_categories", errors)
	if _strings(manifest["unresolved_categories"]) != Array(EXPECTED_UNRESOLVED_CATEGORIES):
		errors.append("unresolved_categories must preserve the exact A9 gap set")
	var admitted := _strings(manifest["runtime_admitted_encounter_ids"])
	if not admitted.is_empty():
		errors.append("SOURCE_CANDIDATE cannot self-admit an encounter")
	var source_index := _validate_sources(manifest["sources"], verify_files, errors)
	_validate_closures(manifest["encounter_closures"], source_index, admitted, errors)
	return errors


static func _validate_baseline(value: Variant, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("exact_baseline must be a Dictionary")
		return
	var baseline: Dictionary = value
	_exact_keys(baseline, BASELINE_KEYS, "exact_baseline", errors)
	if not _has_all(baseline, BASELINE_KEYS):
		return
	for field in BASELINE_KEYS:
		if not _valid_object_id(String(baseline[field])):
			errors.append("exact_baseline %s must be a lowercase SHA-1 object id" % field)
		elif String(baseline[field]).length() != 40:
			errors.append("exact_baseline %s must have 40 hex characters" % field)


static func _validate_provenance(manifest: Dictionary, verify_files: bool,
		errors: PackedStringArray) -> void:
	var path := String(manifest["provenance_path"])
	if not _valid_asset_path(path):
		errors.append("provenance_path escapes the A9 asset root")
	if not _valid_sha256(String(manifest["provenance_sha256"])):
		errors.append("provenance_sha256 is invalid")
	if verify_files and _valid_asset_path(path):
		if not FileAccess.file_exists(path):
			errors.append("provenance file is missing")
		elif FileAccess.get_sha256(path) != String(manifest["provenance_sha256"]):
			errors.append("provenance file hash drift")


static func _validate_sources(value: Variant, verify_files: bool,
		errors: PackedStringArray) -> Dictionary:
	var index := {}
	if typeof(value) != TYPE_ARRAY:
		errors.append("sources must be an Array")
		return index
	if value.is_empty():
		errors.append("sources must not be empty")
		return index
	var path_owners := {}
	var adopted_count := 0
	for source_v in value:
		if typeof(source_v) != TYPE_DICTIONARY:
			errors.append("source entry must be a Dictionary")
			continue
		var source: Dictionary = source_v
		_exact_keys(source, SOURCE_KEYS, "source", errors)
		if not _has_all(source, SOURCE_KEYS):
			continue
		var source_id := String(source["id"])
		if not _nonempty_string(source_id) or index.has(source_id):
			errors.append("source id is empty or duplicated: %s" % source_id)
			continue
		index[source_id] = source
		for field in [
			"source_locator", "tool_or_author", "provenance", "ownership_basis",
			"ownership_limit", "decision_question", "stop_line",
		]:
			if not _nonempty_string(source[field]):
				errors.append("source %s %s is empty" % [source_id, field])
		if not _valid_sha256(String(source["source_sha256"])):
			errors.append("source %s source_sha256 is invalid" % source_id)
		if int(source["byte_count"]) <= 0:
			errors.append("source %s byte_count must be positive" % source_id)
		_validate_license(source["license"], source_id, errors)
		if typeof(source["adopted"]) != TYPE_BOOL or typeof(source["rejected"]) != TYPE_BOOL:
			errors.append("source %s adopted/rejected must be booleans" % source_id)
			continue
		var is_adopted := bool(source["adopted"])
		var is_rejected := bool(source["rejected"])
		if is_adopted == is_rejected:
			errors.append("source %s must be exactly one of adopted or rejected" % source_id)
		if is_adopted:
			adopted_count += 1
			if not _nonempty_string(source["adopted_use"]):
				errors.append("adopted source %s has no adopted_use" % source_id)
			if not String(source["rejection_reason"]).is_empty():
				errors.append("adopted source %s carries a rejection_reason" % source_id)
		else:
			if not String(source["adopted_use"]).is_empty():
				errors.append("rejected source %s carries adopted_use" % source_id)
			if not _nonempty_string(source["rejection_reason"]):
				errors.append("rejected source %s has no rejection_reason" % source_id)
		_validate_source_receipt(source, verify_files, errors)
		_validate_source_paths_and_files(source, path_owners, verify_files, errors)
		_validate_animation_set(source, errors)
		if bool(source["adopted"]) and errors.is_empty():
			_validate_sheet_binding(source, verify_files, errors)
	if adopted_count <= 0:
		errors.append("at least one source candidate must be adopted")
	return index


static func _validate_source_receipt(source: Dictionary, verify_files: bool,
		errors: PackedStringArray) -> void:
	var source_id := String(source["id"])
	var status := String(source["source_receipt_status"])
	var path := String(source["source_receipt_path"])
	if bool(source["adopted"]):
		if source["source_sha256"] != "2c60db996de853a8956cadab82c8b99c9629c3944ef52777285e0844563f5f0b" \
				or source["byte_count"] != 21306:
			errors.append("A9 requires the exact reviewed PixelLab export receipt")
		if status != "RETAINED_EXACT":
			errors.append("adopted source %s must retain an exact source receipt" % source_id)
		if not _valid_asset_path(path):
			errors.append("adopted source %s receipt path escapes the A9 asset root" % source_id)
		elif verify_files:
			if not FileAccess.file_exists(path):
				errors.append("adopted source receipt is missing: %s" % path)
			else:
				if FileAccess.get_sha256(path) != String(source["source_sha256"]):
					errors.append("adopted source receipt hash drift: %s" % path)
				var handle := FileAccess.open(path, FileAccess.READ)
				if handle == null or handle.get_length() != int(source["byte_count"]):
					errors.append("adopted source receipt byte_count drift: %s" % path)
	else:
		if status != "EXTERNAL_REJECTED_ONLY":
			errors.append("rejected source %s receipt status must remain external-only" % source_id)
		if not path.is_empty():
			errors.append("rejected source %s cannot claim a retained receipt" % source_id)


static func _validate_license(value: Variant, source_id: String,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("source %s license must be a Dictionary" % source_id)
		return
	var license: Dictionary = value
	_exact_keys(license, LICENSE_KEYS, "source %s license" % source_id, errors)
	if not _has_all(license, LICENSE_KEYS):
		return
	for field in LICENSE_KEYS:
		if not _nonempty_string(license[field]):
			errors.append("source %s license %s is empty" % [source_id, field])
	if not String(license["url"]).begins_with("https://"):
		errors.append("source %s license url must use https" % source_id)


static func _validate_source_paths_and_files(source: Dictionary, path_owners: Dictionary,
		verify_files: bool, errors: PackedStringArray) -> void:
	var source_id := String(source["id"])
	_validate_string_array(source["runtime_paths"], "source %s runtime_paths" % source_id, errors)
	if typeof(source["files"]) != TYPE_ARRAY:
		errors.append("source %s files must be an Array" % source_id)
		return
	var runtime_paths := _strings(source["runtime_paths"])
	var file_paths: Array[String] = []
	for path in runtime_paths:
		if not _valid_asset_path(path):
			errors.append("source %s runtime path escapes the A9 asset root: %s" % [source_id, path])
		var folded := path.to_lower()
		if path_owners.has(folded):
			errors.append("runtime path is duplicated case-insensitively: %s" % path)
		else:
			path_owners[folded] = source_id
	for file_v in source["files"]:
		if typeof(file_v) != TYPE_DICTIONARY:
			errors.append("source %s file entry must be a Dictionary" % source_id)
			continue
		var file: Dictionary = file_v
		_exact_keys(file, FILE_KEYS, "source %s file" % source_id, errors)
		if not _has_all(file, FILE_KEYS):
			continue
		var path := String(file["path"])
		file_paths.append(path)
		if not _valid_asset_path(path):
			errors.append("source %s file path escapes the A9 asset root: %s" % [source_id, path])
		if not _valid_sha256(String(file["sha256"])):
			errors.append("source %s file sha256 is invalid: %s" % [source_id, path])
		if int(file["byte_count"]) <= 0:
			errors.append("source %s file byte_count must be positive: %s" % [source_id, path])
		var media_type := String(file["media_type"])
		if media_type not in ["image/png", "application/json", "text/godot-import"]:
			errors.append("source %s file media_type is unknown: %s" % [source_id, media_type])
		if not _nonempty_string(file["role"]):
			errors.append("source %s file role is empty" % source_id)
		if verify_files:
			_verify_file(file, errors)
	if runtime_paths != file_paths:
		errors.append("source %s runtime_paths and file paths must match exactly in order" % source_id)
	if bool(source["adopted"]) and (runtime_paths.is_empty() or file_paths.is_empty()):
		errors.append("adopted source %s must retain at least one runtime artifact" % source_id)
	if bool(source["rejected"]) and (not runtime_paths.is_empty() or not file_paths.is_empty()):
		errors.append("rejected source %s cannot expose runtime paths" % source_id)


static func _verify_file(file: Dictionary, errors: PackedStringArray) -> void:
	var path := String(file["path"])
	if not _valid_asset_path(path):
		errors.append("admission path is outside the source capsule")
		return
	if not FileAccess.file_exists(path):
		errors.append("admission file is missing: %s" % path)
		return
	if FileAccess.get_sha256(path) != String(file["sha256"]):
		errors.append("admission file hash drift: %s" % path)
	var handle := FileAccess.open(path, FileAccess.READ)
	if handle == null or handle.get_length() != int(file["byte_count"]):
		errors.append("admission file byte_count drift: %s" % path)
	if String(file["media_type"]) == "image/png":
		var texture := load(path) as Texture2D
		if texture == null:
			errors.append("admission PNG cannot be imported: %s" % path)
		elif texture.get_width() != int(file["width"]) or texture.get_height() != int(file["height"]):
			errors.append("admission PNG dimension drift: %s" % path)
	elif String(file["media_type"]) == "text/godot-import":
		var import_text := FileAccess.get_file_as_string(path)
		if not import_text.contains("compress/mode=0") \
				or not import_text.contains("mipmaps/generate=false"):
			errors.append("admission import policy is not lossless: %s" % path)
		if int(file["width"]) != 0 or int(file["height"]) != 0:
			errors.append("non-image admission file dimensions must be zero: %s" % path)
	elif int(file["width"]) != 0 or int(file["height"]) != 0:
		errors.append("non-image admission file dimensions must be zero: %s" % path)


static func _validate_animation_set(source: Dictionary, errors: PackedStringArray) -> void:
	var source_id := String(source["id"])
	var value: Variant = source["animation_set"]
	if bool(source["rejected"]):
		if value != null:
			errors.append("rejected source %s cannot carry an animation_set" % source_id)
		return
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("adopted source %s animation_set must be a Dictionary" % source_id)
		return
	var animation_set: Dictionary = value
	_exact_keys(animation_set, ANIMATION_SET_KEYS, "source %s animation_set" % source_id, errors)
	if not _has_all(animation_set, ANIMATION_SET_KEYS):
		return
	var columns := int(animation_set["columns"])
	var rows := int(animation_set["rows"])
	var cell_width := int(animation_set["cell_width"])
	var cell_height := int(animation_set["cell_height"])
	if columns <= 0 or rows <= 0 or cell_width <= 0 or cell_height <= 0:
		errors.append("source %s animation sheet geometry must be positive" % source_id)
	if int(animation_set["sheet_width"]) != columns * cell_width \
			or int(animation_set["sheet_height"]) != rows * cell_height:
		errors.append("source %s animation sheet geometry does not close" % source_id)
	if typeof(animation_set["animations"]) != TYPE_ARRAY:
		errors.append("source %s animations must be an Array" % source_id)
		return
	var ids := {}
	var walk_directions: Array[String] = []
	for animation_v in animation_set["animations"]:
		if typeof(animation_v) != TYPE_DICTIONARY:
			errors.append("source %s animation must be a Dictionary" % source_id)
			continue
		var animation: Dictionary = animation_v
		_exact_keys(animation, ANIMATION_KEYS, "source %s animation" % source_id, errors)
		if not _has_all(animation, ANIMATION_KEYS):
			continue
		var animation_id := String(animation["id"])
		if not _nonempty_string(animation_id) or ids.has(animation_id):
			errors.append("source %s animation id is empty or duplicated: %s" % [source_id, animation_id])
		ids[animation_id] = true
		var row := int(animation["row"])
		var frame_start := int(animation["frame_start"])
		var frame_count := int(animation["frame_count"])
		if row < 0 or row >= rows or frame_start < 0 or frame_count <= 0 \
				or frame_start + frame_count > columns:
			errors.append("source %s animation frame range is out of bounds: %s" % [source_id, animation_id])
		_validate_string_array(animation["directions"],
			"source %s animation %s directions" % [source_id, animation_id], errors)
		if animation_id.begins_with("walk_"):
			var directions := _strings(animation["directions"])
			if directions.size() != 1:
				errors.append("source %s walk animation must name one direction: %s" % [source_id, animation_id])
			elif animation_id != "walk_%s" % directions[0]:
				errors.append("source %s walk animation id/direction mismatch: %s" % [source_id, animation_id])
			else:
				walk_directions.append(directions[0])
	if walk_directions != Array(REQUIRED_WALK_DIRECTIONS):
		errors.append("source %s must close south/east/north/west walk animations in order" % source_id)


static func _validate_closures(value: Variant, source_index: Dictionary,
		admitted: Array[String], errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("encounter_closures must be an Array")
		return
	var ids: Array[String] = []
	for closure_v in value:
		if typeof(closure_v) != TYPE_DICTIONARY:
			errors.append("encounter closure must be a Dictionary")
			continue
		var closure: Dictionary = closure_v
		_exact_keys(closure, CLOSURE_KEYS, "encounter closure", errors)
		if not _has_all(closure, CLOSURE_KEYS):
			continue
		var encounter_id := String(closure["encounter_id"])
		ids.append(encounter_id)
		if not EXPECTED_CLOSURES.has(encounter_id):
			errors.append("encounter closure id is unknown: %s" % encounter_id)
			continue
		var expected: Dictionary = EXPECTED_CLOSURES[encounter_id]
		_validate_exact_required_array(closure, "required_unit_ids",
			expected["units"], encounter_id, errors)
		_validate_exact_required_array(closure, "required_player_loadout_ids",
			Array(REQUIRED_PLAYER_LOADOUTS), encounter_id, errors)
		_validate_exact_required_array(closure, "required_loadout_ids",
			expected["loadouts"], encounter_id, errors)
		if String(closure["player_loadout_domain_status"]) != "UNBOUNDED_NONEMPTY":
			errors.append("closure %s must preserve the unbounded GameState loadout-domain blocker" % encounter_id)
		if not _nonempty_string(closure["state_domain_blocker"]):
			errors.append("closure %s state_domain_blocker is empty" % encounter_id)
		_validate_exact_required_array(closure, "required_actor_ids", expected["actors"], encounter_id, errors)
		_validate_exact_required_array(closure, "required_actor_states",
			Array(REQUIRED_ACTOR_STATES), encounter_id, errors)
		_validate_exact_required_array(closure, "required_skill_ids", expected["skills"], encounter_id, errors)
		_validate_exact_required_array(closure, "required_animation_cues", expected["cues"], encounter_id, errors)
		_validate_exact_required_array(closure, "blocked_skill_ids_without_animation_cue",
			expected["blocked_skills"], encounter_id, errors)
		_validate_exact_required_array(closure, "runtime_incompatible_player_loadout_ids",
			expected["incompatible_loadouts"], encounter_id, errors)
		_validate_actor_requirements(closure, source_index, errors)
		_validate_skill_requirements(closure, source_index, errors)
		_validate_environment_requirements(closure, source_index,
			_strings(expected["environments"]), errors)
		_validate_string_array(closure["missing_requirements"],
			"closure %s missing_requirements" % encounter_id, errors)
		if _strings(closure["missing_requirements"]) != _strings(expected["missing"]):
			errors.append("closure %s missing_requirements must match the exact A9 gap ledger" % encounter_id)
		var status := String(closure["status"])
		if status != "UNRESOLVED":
			errors.append("A9 source candidate closure must remain UNRESOLVED: %s" % encounter_id)
		if admitted.has(encounter_id) and status != "CLOSED":
			errors.append("admitted encounter has unresolved closure: %s" % encounter_id)
		_require_all_missing(closure, errors)
	if ids != Array(REQUIRED_ENCOUNTERS):
		errors.append("encounter_closures must match both required encounters exactly in order")


static func _validate_exact_required_array(closure: Dictionary, field: String,
		expected: Variant, encounter_id: String, errors: PackedStringArray) -> void:
	_validate_string_array(closure[field], "closure %s %s" % [encounter_id, field], errors)
	var actual := _strings(closure[field])
	if actual != _strings(expected):
		errors.append("closure %s %s is incomplete or unknown" % [encounter_id, field])


static func _validate_actor_requirements(closure: Dictionary, source_index: Dictionary,
		errors: PackedStringArray) -> void:
	var encounter_id := String(closure["encounter_id"])
	if typeof(closure["actor_requirements"]) != TYPE_ARRAY:
		errors.append("closure %s actor_requirements must be an Array" % encounter_id)
		return
	var ids: Array[String] = []
	for requirement_v in closure["actor_requirements"]:
		if typeof(requirement_v) != TYPE_DICTIONARY:
			errors.append("closure %s actor requirement must be a Dictionary" % encounter_id)
			continue
		var requirement: Dictionary = requirement_v
		_exact_keys(requirement, ACTOR_REQUIREMENT_KEYS, "actor requirement", errors)
		if not _has_all(requirement, ACTOR_REQUIREMENT_KEYS):
			continue
		var actor_id := String(requirement["actor_id"])
		ids.append(actor_id)
		_validate_string_array(requirement["required_compatible_cues"],
			"actor %s required cues" % actor_id, errors)
		_validate_string_array(requirement["compatible_animation_cues"],
			"actor %s compatible cues" % actor_id, errors)
		_validate_exact_required_array(requirement, "required_animation_states",
			Array(REQUIRED_ACTOR_STATES), encounter_id, errors)
		_validate_string_array(requirement["compatible_animation_states"],
			"actor %s compatible states" % actor_id, errors)
		_validate_requirement_binding(requirement, "actor %s" % actor_id, source_index, errors)
		if String(requirement["status"]) == "READY" and not _contains_all(
				_strings(requirement["compatible_animation_cues"]),
				_strings(requirement["required_compatible_cues"])):
				errors.append("actor %s has partial animation-cue compatibility" % actor_id)
		if String(requirement["status"]) == "READY" and not _contains_all(
				_strings(requirement["compatible_animation_states"]),
				_strings(requirement["required_animation_states"])):
			errors.append("actor %s has partial required-state compatibility" % actor_id)
	if ids != _strings(closure["required_actor_ids"]):
		errors.append("closure %s is missing or has unknown wave actor bindings" % encounter_id)


static func _validate_skill_requirements(closure: Dictionary, source_index: Dictionary,
		errors: PackedStringArray) -> void:
	var encounter_id := String(closure["encounter_id"])
	var blocked_skills := _strings(closure["blocked_skill_ids_without_animation_cue"])
	if typeof(closure["skill_requirements"]) != TYPE_ARRAY:
		errors.append("closure %s skill_requirements must be an Array" % encounter_id)
		return
	var ids: Array[String] = []
	var cues: Array[String] = []
	for requirement_v in closure["skill_requirements"]:
		if typeof(requirement_v) != TYPE_DICTIONARY:
			errors.append("closure %s skill requirement must be a Dictionary" % encounter_id)
			continue
		var requirement: Dictionary = requirement_v
		_exact_keys(requirement, SKILL_REQUIREMENT_KEYS, "skill requirement", errors)
		if not _has_all(requirement, SKILL_REQUIREMENT_KEYS):
			continue
		var skill_id := String(requirement["skill_id"])
		ids.append(skill_id)
		var cue := String(requirement["animation_cue"])
		if cue.is_empty():
			if not blocked_skills.has(skill_id):
				errors.append("skill %s is missing a declared animation cue" % skill_id)
		else:
			if blocked_skills.has(skill_id):
				errors.append("blocked legacy skill %s unexpectedly declares an animation cue" % skill_id)
			cues.append(cue)
		_validate_string_array(requirement["required_actor_ids"],
			"skill %s required actors" % skill_id, errors)
		_validate_string_array(requirement["compatible_actor_ids"],
			"skill %s compatible actors" % skill_id, errors)
		_validate_requirement_binding(requirement, "skill %s" % skill_id, source_index, errors)
		if String(requirement["status"]) == "READY" and not _contains_all(
				_strings(requirement["compatible_actor_ids"]), _strings(requirement["required_actor_ids"])):
			errors.append("skill %s has partial actor compatibility" % skill_id)
	if ids != _strings(closure["required_skill_ids"]):
		errors.append("closure %s is missing or has unknown reachable skill bindings" % encounter_id)
	if cues != _strings(closure["required_animation_cues"]):
		errors.append("closure %s has missing, unknown, or duplicate animation cues" % encounter_id)


static func _validate_environment_requirements(closure: Dictionary, source_index: Dictionary,
		expected_categories: Array[String], errors: PackedStringArray) -> void:
	var encounter_id := String(closure["encounter_id"])
	if typeof(closure["environment_requirements"]) != TYPE_ARRAY \
			or closure["environment_requirements"].is_empty():
		errors.append("closure %s environment_requirements must be a non-empty Array" % encounter_id)
		return
	var categories := {}
	var ordered_categories: Array[String] = []
	for requirement_v in closure["environment_requirements"]:
		if typeof(requirement_v) != TYPE_DICTIONARY:
			errors.append("closure %s environment requirement must be a Dictionary" % encounter_id)
			continue
		var requirement: Dictionary = requirement_v
		_exact_keys(requirement, ENVIRONMENT_REQUIREMENT_KEYS, "environment requirement", errors)
		if not _has_all(requirement, ENVIRONMENT_REQUIREMENT_KEYS):
			continue
		var category := String(requirement["category"])
		ordered_categories.append(category)
		if not _nonempty_string(category) or categories.has(category):
			errors.append("closure %s environment category is empty or duplicated: %s" % [encounter_id, category])
		categories[category] = true
		_validate_requirement_binding(requirement, "environment %s" % category,
			source_index, errors, false)
	if ordered_categories != expected_categories:
		errors.append("closure %s environment categories are incomplete or unknown" % encounter_id)


static func _validate_requirement_binding(requirement: Dictionary, label: String,
		source_index: Dictionary, errors: PackedStringArray, require_frames: bool = true) -> void:
	var status := String(requirement["status"])
	if status not in ["MISSING", "READY"]:
		errors.append("%s status is unknown" % label)
		return
	if status == "READY":
		errors.append("A9 SOURCE_CANDIDATE cannot carry READY bindings: %s" % label)
	var source_id := String(requirement["source_id"])
	if status == "MISSING":
		for field in ["compatible_animation_cues", "compatible_animation_states", "compatible_actor_ids"]:
			if requirement.has(field) and not requirement[field].is_empty():
				errors.append("MISSING binding cannot claim compatibility: %s" % field)
		if not source_id.is_empty():
			errors.append("%s MISSING binding carries a source_id" % label)
		if require_frames and typeof(requirement["frame_range"]) == TYPE_ARRAY \
				and not requirement["frame_range"].is_empty():
			errors.append("%s MISSING binding carries a frame range" % label)
		return
	if not source_index.has(source_id):
		errors.append("%s READY binding references an unknown source" % label)
		return
	var source: Dictionary = source_index[source_id]
	if not bool(source["adopted"]) or bool(source["rejected"]):
		errors.append("%s READY binding references a rejected source" % label)
	if require_frames:
		_validate_frame_range(requirement["frame_range"], source, label, errors)


static func _validate_frame_range(value: Variant, source: Dictionary, label: String,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY or value.size() != 2:
		errors.append("%s frame_range must be [start, count]" % label)
		return
	var start := int(value[0])
	var count := int(value[1])
	var animation_set: Variant = source["animation_set"]
	if typeof(animation_set) != TYPE_DICTIONARY:
		errors.append("%s source has no animation geometry" % label)
		return
	var capacity := int(animation_set["columns"]) * int(animation_set["rows"])
	if start < 0 or count <= 0 or start + count > capacity:
		errors.append("%s frame range is out of bounds" % label)


static func _require_all_missing(closure: Dictionary, errors: PackedStringArray) -> void:
	var encounter_id := String(closure["encounter_id"])
	for field in ["actor_requirements", "skill_requirements", "environment_requirements"]:
		if typeof(closure[field]) != TYPE_ARRAY:
			continue
		for requirement_v in closure[field]:
			if typeof(requirement_v) == TYPE_DICTIONARY \
					and String(requirement_v.get("status", "")) != "MISSING":
				errors.append("A9 candidate closure %s carries a non-missing %s binding" % [encounter_id, field])


static func _exact_keys(value: Dictionary, expected: PackedStringArray, label: String,
		errors: PackedStringArray) -> void:
	var actual: Array[String] = []
	for key in value.keys():
		actual.append(String(key))
	actual.sort()
	var wanted := Array(expected)
	wanted.sort()
	if actual != wanted:
		errors.append("%s keys must match the frozen schema exactly" % label)


static func _has_all(value: Dictionary, expected: PackedStringArray) -> bool:
	for key in expected:
		if not value.has(key):
			return false
	return true


static func _validate_string_array(value: Variant, label: String,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("%s must be an Array" % label)
		return
	var seen := {}
	for entry in value:
		if typeof(entry) != TYPE_STRING or String(entry).is_empty():
			errors.append("%s entries must be non-empty strings" % label)
			continue
		var folded := String(entry).to_lower()
		if seen.has(folded):
			errors.append("%s contains a duplicate entry: %s" % [label, entry])
		seen[folded] = true


static func _strings(value: Variant) -> Array[String]:
	var result: Array[String] = []
	if typeof(value) != TYPE_ARRAY:
		return result
	for entry in value:
		result.append(String(entry))
	return result


static func _contains_all(actual: Array[String], required: Array[String]) -> bool:
	for entry in required:
		if not actual.has(entry):
			return false
	return true


static func _nonempty_string(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and not String(value).strip_edges().is_empty()


static func _valid_asset_path(path: String) -> bool:
	if not path.begins_with(ASSET_ROOT) or path.contains("\\") or path.contains(".."):
		return false
	return not path.trim_prefix(ASSET_ROOT).contains("//")


static func _valid_sha256(value: String) -> bool:
	return _valid_hex(value, 64)


static func _valid_object_id(value: String) -> bool:
	return _valid_hex(value, 40)


static func _valid_hex(value: String, expected_length: int) -> bool:
	if value.length() != expected_length or value != value.to_lower():
		return false
	for index in value.length():
		if not "0123456789abcdef".contains(value.substr(index, 1)):
			return false
	return true


static func _validate_shape(value: Variant, kind: String, path: String,
		errors: PackedStringArray) -> void:
	if kind.ends_with("?"):
		if value == null:
			return
		_validate_shape(value, kind.trim_suffix("?"), path, errors)
		return
	if kind.ends_with("[]"):
		if typeof(value) != TYPE_ARRAY:
			errors.append("%s must be an Array" % path)
			return
		for index in value.size():
			_validate_shape(value[index], kind.trim_suffix("[]"), "%s[%d]" % [path, index], errors)
		return
	if kind == "integer":
		if typeof(value) not in [TYPE_INT, TYPE_FLOAT]:
			errors.append("%s must be an integer number" % path)
		elif not is_finite(float(value)) or float(value) != floor(float(value)) \
				or value < 0 or value > 2147483647:
			errors.append("%s must be a bounded nonnegative integer" % path)
		return
	if kind == "string" or kind == "boolean":
		if typeof(value) != (TYPE_STRING if kind == "string" else TYPE_BOOL):
			errors.append("%s must be %s" % [path, kind])
		return
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("%s must be a Dictionary" % path)
		return
	var shape: Dictionary = VALUE_SHAPES[kind]
	for key in value:
		if typeof(key) != TYPE_STRING or not shape.has(key):
			errors.append("%s has an unknown field" % path)
	for key in shape:
		if not value.has(key):
			errors.append("%s keys must match; %s is missing %s" % [kind, path, key])
		else:
			_validate_shape(value[key], shape[key], "%s.%s" % [path, key], errors)


static func _validate_sheet_binding(source: Dictionary, verify_files: bool,
		errors: PackedStringArray) -> void:
	var sheet: Dictionary = source["animation_set"]
	var images: Array = []
	var layouts: Array = []
	var imports: Array = []
	for file in source["files"]:
		if file["media_type"] == "image/png":
			images.append(file)
		elif file["media_type"] == "application/json":
			layouts.append(file)
		elif file["media_type"] == "text/godot-import":
			imports.append(file)
	if images.size() != 1 or layouts.size() != 1 or imports.size() != 1 or source["files"].size() != 3:
		errors.append("source capsule requires exactly one PNG, layout and import")
		return
	if images[0]["width"] != sheet["sheet_width"] or images[0]["height"] != sheet["sheet_height"]:
		errors.append("animation geometry disagrees with PNG descriptor")
	if imports[0]["path"] != images[0]["path"] + ".import":
		errors.append("import descriptor must belong to the retained PNG")
	if not verify_files:
		return
	var config := ConfigFile.new()
	if config.load(imports[0]["path"]) != OK or config.get_value("deps", "source_file", null) != images[0]["path"] \
			or config.get_value("params", "compress/mode", null) != 0 \
			or config.get_value("params", "mipmaps/generate", null) != false:
		errors.append("retained import settings or source binding disagree")
	var path: String = layouts[0]["path"]
	if not _valid_asset_path(path) or not FileAccess.file_exists(path):
		errors.append("retained layout unavailable inside capsule")
		return
	var layout: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	_validate_shape(layout, "layout", "retained layout", errors)
	if not errors.is_empty():
		errors.append("retained layout shape invalid")
		return
	for key in ["cell_width", "cell_height", "columns", "rows"]:
		if layout["sheet"].get(key) != sheet[key]:
			errors.append("animation geometry disagrees with retained layout: %s" % key)
	if layout["sheet"].get("width") != sheet["sheet_width"] \
			or layout["sheet"].get("height") != sheet["sheet_height"] \
			or layout["animations"] != sheet["animations"]:
		errors.append("animation dimensions or frames disagree with retained layout")

	_validate_export_binding(source, images[0], layout, errors)


static func _validate_export_binding(source: Dictionary, image: Dictionary, layout: Dictionary,
		errors: PackedStringArray) -> void:
	var archive := ZIPReader.new()
	if archive.open(source["source_receipt_path"]) != OK:
		errors.append("reviewed source receipt is not a readable ZIP")
		return
	var names := archive.get_files()
	if names != PackedStringArray(["qinghe_p0_traveller-Idle.png", "qinghe_p0_traveller-Idle.json"]):
		archive.close()
		errors.append("source ZIP must retain the exact PNG and metadata entries")
		return
	var pixels := archive.read_file(names[0])
	var meta_bytes := archive.read_file(names[1])
	archive.close()
	if pixels != FileAccess.get_file_as_bytes(image["path"]):
		errors.append("retained PNG differs from source ZIP pixels")
	var meta: Variant = JSON.parse_string(meta_bytes.get_string_from_utf8())
	if typeof(meta) != TYPE_DICTIONARY or typeof(meta.get("character")) != TYPE_DICTIONARY \
			or typeof(meta.get("spritesheet")) != TYPE_DICTIONARY:
		errors.append("source ZIP metadata shape invalid")
		return
	var exported: Dictionary = meta["spritesheet"]
	var normalized: Dictionary = layout["sheet"]
	if layout.get("schema_id") != "jianghu.pixellab_sprite_layout" or layout.get("schema_version") != 1 \
			or layout.get("source_character_id") != meta["character"].get("id"):
		errors.append("layout schema or character disagrees with source ZIP")
	if exported.get("cell_size") != {"width": normalized.get("cell_width"), "height": normalized.get("cell_height")} \
			or exported.get("sheet_size") != {"width": normalized.get("width"), "height": normalized.get("height")} \
			or exported.get("columns") != normalized.get("columns") or exported.get("pivot") != normalized.get("pivot"):
		errors.append("layout geometry disagrees with source ZIP")
	var rows: Variant = exported.get("rows")
	if typeof(rows) != TYPE_ARRAY or rows.size() != layout["animations"].size() or rows.size() != normalized.get("rows"):
		errors.append("layout row count disagrees with source ZIP")
		return
	for index in rows.size():
		var row: Dictionary = rows[index]
		var expected := {"id": "idle_rotations" if index == 0 else "walk_" + row["direction"],
			"row": row["row"], "frame_start": 0.0, "frame_count": row["frame_count"],
			"directions": row["directions"] if index == 0 else [row["direction"]]}
		if layout["animations"][index] != expected:
			errors.append("layout animation disagrees with source ZIP row %d" % index)
		if index > 0 and layout.get("animation_group_id") != row.get("animation_group_id"):
			errors.append("layout animation group disagrees with source ZIP")
