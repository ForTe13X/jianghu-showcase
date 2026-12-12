class_name QingheRuntimeVisualManifest
extends RefCounted
## Fail-closed validator for one Qinghe Town runtime visual-pack candidate.
##
## This class deliberately has no loader or binding API.  It validates detached
## metadata and exact bytes only; a later integrator must separately own runtime
## admission and wiring after this red gate is satisfied.

const SCHEMA_ID := "jianghu.qinghe_town_runtime_visual_manifest"
const SCHEMA_VERSION := 1
const CLASSIFICATION := "RUNTIME_TOWN_SOURCE_CANDIDATE"
const PACK_ID := "pack.qinghe.town.runtime.v1"
const CONSUMER := "A14_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR"
const ASSET_ROOT := "res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/"
const BASELINE_HEAD := "872f74c41d41224151b001bb7ac94f5b866883f1"
const BASELINE_TREE := "c04f8710f677fe2a0212c29ebeb7762ad7122f0f"
const DECISION_QUESTION := \
	"May this exact Town-only pack seed the later Qinghe runtime art integration?"
const STOP_LINE := \
	"Do not bind runtime assets, admit encounters, infer rules, or claim gameplay or Human Acceptance."
const PLAYER_ANIMATION_ROLE_TOKEN := "player_animation"

const TERRAIN_CATEGORIES: PackedStringArray = [
	"terrain", "road", "water", "wall", "door", "interior",
]
const BUILDING_FLOORS := {
	"qinghe.yunshang_cloth": ["floor_1", "floor_2"],
	"qinghe.huichun_clinic": ["floor_1"],
	"qinghe.east_teahouse": ["floor_1"],
	"qinghe.sihai_inn": ["floor_1", "floor_2"],
	"qinghe.post_station": ["floor_1"],
	"qinghe.six_doors": ["floor_1"],
}
const REQUIRED_BUILDINGS: PackedStringArray = [
	"qinghe.yunshang_cloth", "qinghe.huichun_clinic", "qinghe.east_teahouse",
	"qinghe.sihai_inn", "qinghe.post_station", "qinghe.six_doors",
]
const REQUIRED_SILHOUETTES: PackedStringArray = [
	"npc.qinghe.chen_yu", "npc.qinghe.liu_yunniang", "npc.qinghe.lin_wan",
	"npc.qinghe.a_he", "npc.qinghe.shen_shuoshu", "npc.qinghe.liang_sihai",
	"npc.qinghe.song_sao", "npc.qinghe.zhao_yicheng", "npc.qinghe.lu_qing",
]
const REQUIRED_PLAYER_ANIMATIONS: PackedStringArray = [
	"idle_down", "idle_left", "idle_right", "idle_up",
	"walk_down", "walk_left", "walk_right", "walk_up",
]
const REQUIRED_DIRECTIONS: PackedStringArray = ["down", "left", "right", "up"]
const LIVING_ICON_CATEGORIES: PackedStringArray = [
	"clothing", "food", "rest", "travel", "buy", "sell", "hp_recovery", "buff",
]
const HUD_STATES: PackedStringArray = [
	"normal", "focus", "pressed", "disabled", "danger", "success",
]
const FORBIDDEN_BATTLE_TOKENS: PackedStringArray = [
	"battle", "skill", "attack", "combat", "hit", "down", "encounter", "fx",
]

const TOP_KEYS: PackedStringArray = [
	"schema_id", "schema_version", "pack_id", "classification", "exact_baseline",
	"consumer", "source_receipt", "decision_question", "stop_line",
	"runtime_binding_status", "human_acceptance", "admitted_encounter_ids", "files",
	"terrain_bindings", "building_bindings", "silhouettes", "player_animation",
	"living_icon_bindings", "hud_bindings",
]
const BASELINE_KEYS: PackedStringArray = ["head_sha", "tree_sha"]
const RECEIPT_KEYS: PackedStringArray = [
	"source_locator", "retained_source_path", "source_sha256", "byte_count",
	"tool_or_author", "provenance", "ownership_basis", "ownership_limit", "license",
	"decision_question", "adopted", "rejected", "runtime_paths", "stop_line",
]
const LICENSE_KEYS: PackedStringArray = [
	"name", "url", "reviewed_on", "status", "grant_summary", "restrictions",
]
const FILE_KEYS: PackedStringArray = [
	"id", "path", "sha256", "byte_count", "width", "height", "alpha_mode",
	"import_path", "import_sha256", "import_byte_count", "role",
]
const BINDING_KEYS: PackedStringArray = ["category", "file_id", "region"]
const BUILDING_KEYS: PackedStringArray = ["building_id", "exterior", "roof", "interiors"]
const REF_KEYS: PackedStringArray = ["file_id", "region"]
const INTERIOR_KEYS: PackedStringArray = ["floor_id", "file_id", "region"]
const SILHOUETTE_KEYS: PackedStringArray = ["actor_id", "role", "file_id", "region"]
const PLAYER_ANIMATION_KEYS: PackedStringArray = [
	"actor_id", "file_id", "frame_width", "frame_height", "pivot", "animations",
]
const ANIMATION_KEYS: PackedStringArray = [
	"id", "state", "direction", "row", "frame_start", "frame_count",
]
const HUD_KEYS: PackedStringArray = ["state", "file_id", "region"]


static func validate_dict(raw: Variant, verify_files: bool = true,
		file_overrides: Dictionary = {}) -> PackedStringArray:
	var errors := PackedStringArray()
	if typeof(raw) != TYPE_DICTIONARY:
		errors.append("runtime visual manifest must be a Dictionary")
		return errors
	if not verify_files:
		errors.append("runtime visual manifest exact-byte verification cannot be disabled")
	var manifest: Dictionary = raw
	if manifest.has("battle_cues") or manifest.has("cue_bindings"):
		errors.append("battle cues are rejected from the Town-only runtime pack")
	_exact_keys(manifest, TOP_KEYS, "runtime visual manifest", errors)
	if not _has_all(manifest, TOP_KEYS):
		return errors
	var prior_errors := errors.size()
	_validate_input_types(manifest, errors)
	if errors.size() > prior_errors:
		return errors
	if String(manifest["schema_id"]) != SCHEMA_ID:
		errors.append("runtime visual manifest schema_id is unknown")
	if not _is_integer(manifest["schema_version"]) \
			or int(manifest["schema_version"]) != SCHEMA_VERSION:
		errors.append("runtime visual manifest schema_version is unknown")
	if String(manifest["pack_id"]) != PACK_ID:
		errors.append("runtime visual manifest pack_id is not the one Qinghe Town pack")
	if String(manifest["classification"]) != CLASSIFICATION:
		errors.append("runtime visual validator accepts Town source candidates only")
	if String(manifest["consumer"]) != CONSUMER:
		errors.append("runtime visual manifest consumer is not the exact A14 integrator")
	if String(manifest["runtime_binding_status"]) != "NOT_BOUND":
		errors.append("runtime binding must remain NOT_BOUND in the red gate")
	if String(manifest["human_acceptance"]) != "NOT_RUN":
		errors.append("HUMAN_ACCEPTANCE must remain NOT_RUN in the red gate")
	if String(manifest["decision_question"]) != DECISION_QUESTION:
		errors.append("runtime visual manifest decision_question is not the exact A14 question")
	if String(manifest["stop_line"]) != STOP_LINE:
		errors.append("runtime visual manifest stop_line is not the exact A14 stop line")
	_validate_baseline(manifest["exact_baseline"], errors)
	_validate_empty_encounters(manifest["admitted_encounter_ids"], errors)
	var file_index := _validate_files(manifest["files"], verify_files, file_overrides, errors)
	_validate_receipt(manifest["source_receipt"], manifest, file_index,
		verify_files, file_overrides, errors)
	var used_regions := {}
	_validate_category_bindings(manifest["terrain_bindings"], TERRAIN_CATEGORIES,
		"terrain", file_index, used_regions, errors)
	_validate_buildings(manifest["building_bindings"], file_index, used_regions, errors)
	_validate_silhouettes(manifest["silhouettes"], file_index, used_regions, errors)
	_validate_player_animation(manifest["player_animation"], file_index, errors)
	_validate_category_bindings(manifest["living_icon_bindings"], LIVING_ICON_CATEGORIES,
		"living icon", file_index, used_regions, errors)
	_validate_hud(manifest["hud_bindings"], file_index, used_regions, errors)
	return errors


static func is_candidate_valid(raw: Variant, verify_files: bool = true,
		file_overrides: Dictionary = {}) -> bool:
	return validate_dict(raw, verify_files, file_overrides).is_empty()


static func _validate_baseline(value: Variant, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("exact_baseline must be a Dictionary")
		return
	var baseline: Dictionary = value
	_exact_keys(baseline, BASELINE_KEYS, "exact_baseline", errors)
	if not _has_all(baseline, BASELINE_KEYS):
		return
	if String(baseline["head_sha"]) != BASELINE_HEAD:
		errors.append("exact_baseline head_sha is not the sealed A14 baseline")
	if String(baseline["tree_sha"]) != BASELINE_TREE:
		errors.append("exact_baseline tree_sha is not the sealed A14 baseline tree")


static func _validate_empty_encounters(value: Variant, errors: PackedStringArray) -> void:
	_validate_string_array(value, "admitted_encounter_ids", errors)
	if typeof(value) == TYPE_ARRAY and not value.is_empty():
		errors.append("admitted_encounter_ids must remain empty in the Town-only red gate")


static func _validate_receipt(value: Variant, manifest: Dictionary, file_index: Dictionary,
		verify_files: bool, file_overrides: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("source_receipt must be a Dictionary")
		return
	var receipt: Dictionary = value
	_exact_keys(receipt, RECEIPT_KEYS, "source_receipt", errors)
	if not _has_all(receipt, RECEIPT_KEYS):
		return
	for field in [
		"source_locator", "tool_or_author", "provenance", "ownership_basis",
		"ownership_limit", "decision_question", "stop_line",
	]:
		if not _nonempty_string(receipt[field]):
			errors.append("source_receipt %s is empty" % field)
	if String(receipt["decision_question"]) != String(manifest["decision_question"]):
		errors.append("source_receipt decision_question must match the manifest")
	if String(receipt["stop_line"]) != String(manifest["stop_line"]):
		errors.append("source_receipt stop_line must match the manifest")
	if typeof(receipt["adopted"]) != TYPE_BOOL or typeof(receipt["rejected"]) != TYPE_BOOL \
			or not bool(receipt["adopted"]) or bool(receipt["rejected"]):
		errors.append("source_receipt must be adopted=true and rejected=false")
	_validate_license(receipt["license"], errors)
	var retained_path := String(receipt["retained_source_path"])
	if not _valid_asset_path(retained_path):
		errors.append("retained_source_path escapes the Qinghe runtime asset root")
	if not _valid_sha256(String(receipt["source_sha256"])):
		errors.append("source_receipt source_sha256 is invalid")
	if not _is_positive_integer(receipt["byte_count"]):
		errors.append("source_receipt byte_count must be a positive integer")
	if verify_files and _valid_asset_path(retained_path):
		_verify_exact_bytes(retained_path, String(receipt["source_sha256"]),
			int(receipt["byte_count"]), file_overrides, "retained source", errors)
	_validate_string_array(receipt["runtime_paths"], "source_receipt runtime_paths", errors)
	var expected_paths: Array[String] = []
	for file_v in manifest["files"]:
		if typeof(file_v) == TYPE_DICTIONARY and file_v.has("path") and file_v.has("import_path"):
			expected_paths.append(String(file_v["path"]))
			expected_paths.append(String(file_v["import_path"]))
	if _strings(receipt["runtime_paths"]) != expected_paths:
		errors.append("source_receipt runtime_paths must match every PNG/import pair exactly in order")
	var path_owners := {retained_path.to_lower(): "retained source"}
	for file_id_v in file_index:
		var file: Dictionary = file_index[file_id_v]
		for path_v in [String(file["path"]), String(file["import_path"])]:
			var path := String(path_v)
			var folded := path.to_lower()
			if path_owners.has(folded):
				errors.append("asset path is duplicated case-insensitively: %s" % path)
			else:
				path_owners[folded] = String(file_id_v)


static func _validate_license(value: Variant, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("source_receipt license must be a Dictionary")
		return
	var license: Dictionary = value
	_exact_keys(license, LICENSE_KEYS, "source_receipt license", errors)
	if not _has_all(license, LICENSE_KEYS):
		return
	for field in LICENSE_KEYS:
		if not _nonempty_string(license[field]):
			errors.append("source_receipt license %s is empty" % field)
	if not String(license["url"]).begins_with("https://"):
		errors.append("source_receipt license url must use https")
	if String(license["status"]) != "VERIFIED_FOR_PROJECT_RUNTIME":
		errors.append("source_receipt license is not verified for project runtime use")


static func _validate_files(value: Variant, verify_files: bool, file_overrides: Dictionary,
		errors: PackedStringArray) -> Dictionary:
	var index := {}
	if typeof(value) != TYPE_ARRAY or value.is_empty():
		errors.append("files must be a non-empty Array")
		return index
	for file_v in value:
		if typeof(file_v) != TYPE_DICTIONARY:
			errors.append("file entry must be a Dictionary")
			continue
		var file: Dictionary = file_v
		_exact_keys(file, FILE_KEYS, "runtime visual file", errors)
		if not _has_all(file, FILE_KEYS):
			continue
		var file_id := String(file["id"])
		if not _nonempty_string(file_id) or index.has(file_id.to_lower()):
			errors.append("runtime visual file id is empty or duplicated: %s" % file_id)
			continue
		index[file_id.to_lower()] = file
		var path := String(file["path"])
		var import_path := String(file["import_path"])
		if not _valid_asset_path(path) or not path.ends_with(".png"):
			errors.append("runtime PNG path escapes the Qinghe runtime asset root: %s" % path)
		if not _valid_asset_path(import_path) or import_path != "%s.import" % path:
			errors.append("runtime import path must be the exact PNG .import sidecar: %s" % import_path)
		if not _valid_sha256(String(file["sha256"])):
			errors.append("runtime PNG sha256 is invalid: %s" % path)
		if not _valid_sha256(String(file["import_sha256"])):
			errors.append("runtime import sha256 is invalid: %s" % import_path)
		for field in ["byte_count", "width", "height", "import_byte_count"]:
			if not _is_positive_integer(file[field]):
				errors.append("runtime visual file %s must be a positive integer: %s" % [field, path])
		if String(file["alpha_mode"]) != "STRAIGHT_WITH_TRANSPARENCY":
			errors.append("runtime PNG must declare straight alpha with real transparency: %s" % path)
		if not _nonempty_string(file["role"]):
			errors.append("runtime visual file role is empty: %s" % path)
		elif _contains_forbidden_battle_token(String(file["role"])):
			errors.append("battle/skill material is rejected from the Town-only pack: %s" % file_id)
		if verify_files and _valid_asset_path(path):
			_verify_png(file, file_overrides, errors)
		if verify_files and _valid_asset_path(import_path):
			_verify_import(file, file_overrides, errors)
	return index


static func _verify_png(file: Dictionary, file_overrides: Dictionary,
		errors: PackedStringArray) -> void:
	var path := String(file["path"])
	var bytes := _read_bytes(path, file_overrides)
	if bytes.is_empty():
		errors.append("runtime PNG is missing or empty: %s" % path)
		return
	if _sha256(bytes) != String(file["sha256"]):
		errors.append("runtime PNG exact-byte hash drift: %s" % path)
	if bytes.size() != int(file["byte_count"]):
		errors.append("runtime PNG exact-byte count drift: %s" % path)
	var image := Image.new()
	if image.load_png_from_buffer(bytes) != OK:
		errors.append("runtime PNG cannot be decoded: %s" % path)
		return
	if image.get_width() != int(file["width"]) or image.get_height() != int(file["height"]):
		errors.append("runtime PNG dimension drift: %s" % path)
	if not _has_real_transparency(image):
		errors.append("runtime PNG is opaque and cannot satisfy alpha admission: %s" % path)
	if _looks_like_baked_checkerboard(image):
		errors.append("runtime PNG contains a baked checkerboard background: %s" % path)


static func _verify_import(file: Dictionary, file_overrides: Dictionary,
		errors: PackedStringArray) -> void:
	var path := String(file["import_path"])
	var bytes := _read_bytes(path, file_overrides)
	if bytes.is_empty():
		errors.append("runtime import sidecar is missing or empty: %s" % path)
		return
	if _sha256(bytes) != String(file["import_sha256"]):
		errors.append("runtime import exact-byte hash drift: %s" % path)
	if bytes.size() != int(file["import_byte_count"]):
		errors.append("runtime import exact-byte count drift: %s" % path)
	var config := ConfigFile.new()
	if config.parse(bytes.get_string_from_utf8()) != OK:
		errors.append("runtime import policy cannot be parsed: %s" % path)
		return
	var png_path := String(file["path"])
	var requirements := [
		["remap", "importer", "texture"],
		["deps", "source_file", png_path],
		["params", "compress/mode", 0],
		["params", "mipmaps/generate", false],
		["params", "process/fix_alpha_border", true],
		["params", "process/premult_alpha", false],
		["params", "process/size_limit", 0],
	]
	for requirement in requirements:
		var section := String(requirement[0])
		var key := String(requirement[1])
		var expected: Variant = requirement[2]
		if not config.has_section_key(section, key) \
				or typeof(config.get_value(section, key)) != typeof(expected) \
				or config.get_value(section, key) != expected:
			errors.append("runtime import policy is missing exact %s/%s=%s: %s" % [
				section, key, expected, path])


static func _validate_category_bindings(value: Variant, required: PackedStringArray,
		label: String, file_index: Dictionary, used_regions: Dictionary,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("%s bindings must be an Array" % label)
		return
	var categories: Array[String] = []
	for binding_v in value:
		if typeof(binding_v) != TYPE_DICTIONARY:
			errors.append("%s binding must be a Dictionary" % label)
			continue
		var binding: Dictionary = binding_v
		_exact_keys(binding, BINDING_KEYS, "%s binding" % label, errors)
		if not _has_all(binding, BINDING_KEYS):
			continue
		var category := String(binding["category"])
		categories.append(category)
		_validate_ref(binding, "%s %s" % [label, category], file_index, used_regions, errors)
	if categories != Array(required):
		errors.append("%s categories are missing, duplicated, reordered, or unknown" % label)


static func _validate_buildings(value: Variant, file_index: Dictionary,
		used_regions: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("building_bindings must be an Array")
		return
	var ids: Array[String] = []
	for building_v in value:
		if typeof(building_v) != TYPE_DICTIONARY:
			errors.append("building binding must be a Dictionary")
			continue
		var building: Dictionary = building_v
		_exact_keys(building, BUILDING_KEYS, "building binding", errors)
		if not _has_all(building, BUILDING_KEYS):
			continue
		var building_id := String(building["building_id"])
		ids.append(building_id)
		_validate_ref_dict(building["exterior"], "building %s exterior" % building_id,
			file_index, used_regions, errors)
		_validate_ref_dict(building["roof"], "building %s roof" % building_id,
			file_index, used_regions, errors)
		if typeof(building["interiors"]) != TYPE_ARRAY:
			errors.append("building %s interiors must be an Array" % building_id)
			continue
		var floors: Array[String] = []
		for interior_v in building["interiors"]:
			if typeof(interior_v) != TYPE_DICTIONARY:
				errors.append("building %s interior must be a Dictionary" % building_id)
				continue
			var interior: Dictionary = interior_v
			_exact_keys(interior, INTERIOR_KEYS, "building interior", errors)
			if not _has_all(interior, INTERIOR_KEYS):
				continue
			floors.append(String(interior["floor_id"]))
			_validate_ref(interior, "building %s interior %s" % [building_id,
				String(interior["floor_id"])], file_index, used_regions, errors)
		if not BUILDING_FLOORS.has(building_id) or floors != _strings(BUILDING_FLOORS.get(building_id, [])):
			errors.append("building %s used-floor interiors are missing, duplicated, or unknown" % building_id)
	if ids != Array(REQUIRED_BUILDINGS):
		errors.append("building_bindings must close the exact six Qinghe buildings in order")


static func _validate_silhouettes(value: Variant, file_index: Dictionary,
		used_regions: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("silhouettes must be an Array")
		return
	var ids: Array[String] = []
	for silhouette_v in value:
		if typeof(silhouette_v) != TYPE_DICTIONARY:
			errors.append("silhouette binding must be a Dictionary")
			continue
		var silhouette: Dictionary = silhouette_v
		_exact_keys(silhouette, SILHOUETTE_KEYS, "silhouette binding", errors)
		if not _has_all(silhouette, SILHOUETTE_KEYS):
			continue
		var actor_id := String(silhouette["actor_id"])
		ids.append(actor_id)
		var expected_role := "player" if actor_id == "npc.qinghe.chen_yu" else "resident"
		if String(silhouette["role"]) != expected_role:
			errors.append("silhouette %s has the wrong player/resident role" % actor_id)
		_validate_ref(silhouette, "silhouette %s" % actor_id, file_index, used_regions, errors)
	if ids != Array(REQUIRED_SILHOUETTES):
		errors.append("silhouettes must close the exact player and eight Town residents in order")


static func _validate_player_animation(value: Variant, file_index: Dictionary,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("player_animation must be a Dictionary")
		return
	var animation_set: Dictionary = value
	_exact_keys(animation_set, PLAYER_ANIMATION_KEYS, "player_animation", errors)
	if not _has_all(animation_set, PLAYER_ANIMATION_KEYS):
		return
	if String(animation_set["actor_id"]) != "npc.qinghe.chen_yu":
		errors.append("player_animation actor_id must be npc.qinghe.chen_yu")
	var file_id := String(animation_set["file_id"]).to_lower()
	if not file_index.has(file_id):
		errors.append("player_animation references an unknown file")
		return
	if not _is_integer(animation_set["frame_width"]) or int(animation_set["frame_width"]) != 32 \
			or not _is_integer(animation_set["frame_height"]) or int(animation_set["frame_height"]) != 48:
		errors.append("player_animation frames must be exactly 32x48")
	if not _exact_int_array(animation_set["pivot"], [16, 44]):
		errors.append("player_animation pivot must be bottom-center (16,44)")
	if typeof(animation_set["animations"]) != TYPE_ARRAY:
		errors.append("player_animation animations must be an Array")
		return
	var file: Dictionary = file_index[file_id]
	if not _role_has_token(String(file["role"]), PLAYER_ANIMATION_ROLE_TOKEN):
		errors.append("player_animation file role must declare the player_animation capability")
	var columns := int(file["width"]) / 32
	var rows := int(file["height"]) / 48
	if int(file["width"]) % 32 != 0 or int(file["height"]) % 48 != 0:
		errors.append("player animation sheet dimensions must close on the 32x48 frame grid")
	var ids: Array[String] = []
	var signatures := {}
	var claimed_frames := {}
	for animation_v in animation_set["animations"]:
		if typeof(animation_v) != TYPE_DICTIONARY:
			errors.append("player animation entry must be a Dictionary")
			continue
		var animation: Dictionary = animation_v
		_exact_keys(animation, ANIMATION_KEYS, "player animation entry", errors)
		if not _has_all(animation, ANIMATION_KEYS):
			continue
		var animation_id := String(animation["id"])
		ids.append(animation_id)
		var state := String(animation["state"])
		var direction := String(animation["direction"])
		if animation_id != "%s_%s" % [state, direction] \
				or state not in ["idle", "walk"] or not Array(REQUIRED_DIRECTIONS).has(direction):
			errors.append("player animation id/state/direction is invalid: %s" % animation_id)
		if not _is_integer(animation["row"]) or not _is_integer(animation["frame_start"]) \
				or not _is_positive_integer(animation["frame_count"]):
			errors.append("player animation frame range must use integers: %s" % animation_id)
			continue
		var row := int(animation["row"])
		var start := int(animation["frame_start"])
		var count := int(animation["frame_count"])
		if row < 0 or row >= rows or start < 0 or start > columns or count > columns - start:
			errors.append("player animation frame range is out of bounds: %s" % animation_id)
		else:
			for column in range(start, start + count):
				var frame_signature := "%s:%s" % [row, column]
				if claimed_frames.has(frame_signature):
					errors.append("player animation frame overlap: %s reuses %s" % [
						animation_id, String(claimed_frames[frame_signature])])
				else:
					claimed_frames[frame_signature] = animation_id
		if state == "walk" and count < 2:
			errors.append("walk animation must contain at least two frames: %s" % animation_id)
		signatures[animation_id] = "%s:%s:%s" % [row, start, count]
	if ids != Array(REQUIRED_PLAYER_ANIMATIONS):
		errors.append("player_animation must close exact four-direction idle and walk states in order")
	for direction in REQUIRED_DIRECTIONS:
		var idle_id := "idle_%s" % direction
		var walk_id := "walk_%s" % direction
		if signatures.has(idle_id) and signatures.has(walk_id) \
				and signatures[idle_id] == signatures[walk_id]:
			errors.append("idle frames cannot masquerade as walk animation: %s" % direction)


static func _validate_hud(value: Variant, file_index: Dictionary,
		used_regions: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("hud_bindings must be an Array")
		return
	var states: Array[String] = []
	for binding_v in value:
		if typeof(binding_v) != TYPE_DICTIONARY:
			errors.append("HUD binding must be a Dictionary")
			continue
		var binding: Dictionary = binding_v
		_exact_keys(binding, HUD_KEYS, "HUD binding", errors)
		if not _has_all(binding, HUD_KEYS):
			continue
		var state := String(binding["state"])
		states.append(state)
		_validate_ref(binding, "HUD %s" % state, file_index, used_regions, errors)
	if states != Array(HUD_STATES):
		errors.append("HUD states are missing, duplicated, reordered, or unknown")


static func _validate_ref_dict(value: Variant, label: String, file_index: Dictionary,
		used_regions: Dictionary, errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append("%s must be a Dictionary" % label)
		return
	var ref: Dictionary = value
	_exact_keys(ref, REF_KEYS, label, errors)
	if _has_all(ref, REF_KEYS):
		_validate_ref(ref, label, file_index, used_regions, errors)


static func _validate_ref(ref: Dictionary, label: String, file_index: Dictionary,
		used_regions: Dictionary, errors: PackedStringArray) -> void:
	var file_id := String(ref["file_id"]).to_lower()
	if not file_index.has(file_id):
		errors.append("%s references an unknown file" % label)
		return
	var region := _region(ref["region"])
	if region.is_empty():
		errors.append("%s region must be four non-negative/positive integers" % label)
		return
	var file: Dictionary = file_index[file_id]
	if region[0] > int(file["width"]) or region[2] > int(file["width"]) - region[0] \
			or region[1] > int(file["height"]) or region[3] > int(file["height"]) - region[1]:
		errors.append("%s region is out of bounds" % label)
	var signature := "%s:%s:%s:%s:%s" % [file_id, region[0], region[1], region[2], region[3]]
	if used_regions.has(signature):
		errors.append("semantic bindings duplicate one atlas region: %s and %s" % [
			String(used_regions[signature]), label])
	else:
		used_regions[signature] = label


static func _region(value: Variant) -> Array[int]:
	var result: Array[int] = []
	if typeof(value) != TYPE_ARRAY or value.size() != 4:
		return result
	for index in 4:
		if not _is_integer(value[index]):
			return []
		var component := int(value[index])
		if component < 0 or (index >= 2 and component <= 0):
			return []
		result.append(component)
	return result


static func _verify_exact_bytes(path: String, expected_hash: String, expected_count: int,
		file_overrides: Dictionary, label: String, errors: PackedStringArray) -> void:
	var bytes := _read_bytes(path, file_overrides)
	if bytes.is_empty():
		errors.append("%s is missing or empty: %s" % [label, path])
		return
	if _sha256(bytes) != expected_hash:
		errors.append("%s exact-byte hash drift: %s" % [label, path])
	if bytes.size() != expected_count:
		errors.append("%s exact-byte count drift: %s" % [label, path])


static func _read_bytes(path: String, file_overrides: Dictionary) -> PackedByteArray:
	if file_overrides.has(path) and typeof(file_overrides[path]) == TYPE_PACKED_BYTE_ARRAY:
		return (file_overrides[path] as PackedByteArray).duplicate()
	if not FileAccess.file_exists(path):
		return PackedByteArray()
	return FileAccess.get_file_as_bytes(path)


static func _has_real_transparency(image: Image) -> bool:
	var transparent_pixels := 0
	var visible_pixels := 0
	var total := image.get_width() * image.get_height()
	for y in image.get_height():
		for x in image.get_width():
			var alpha := image.get_pixel(x, y).a
			if alpha <= 0.01:
				transparent_pixels += 1
			if alpha >= 0.5:
				visible_pixels += 1
	return total > 0 and transparent_pixels * 100 >= total \
		and visible_pixels * 100 >= total


static func _looks_like_baked_checkerboard(image: Image) -> bool:
	for block_size in [1, 2, 4, 8, 16, 32]:
		if image.get_width() < block_size * 4 or image.get_height() < block_size * 4:
			continue
		var even_colours := {}
		var odd_colours := {}
		var visible_pixels := 0
		for y in image.get_height():
			for x in image.get_width():
				var pixel := image.get_pixel(x, y)
				if pixel.a < 0.5:
					continue
				visible_pixels += 1
				var colour := pixel.to_html(false)
				if ((x / block_size) + (y / block_size)) % 2 == 0:
					even_colours[colour] = int(even_colours.get(colour, 0)) + 1
				else:
					odd_colours[colour] = int(odd_colours.get(colour, 0)) + 1
		var total := image.get_width() * image.get_height()
		if visible_pixels * 100 < total * 50:
			continue
		var even_peak := _dominant_colour(even_colours)
		var odd_peak := _dominant_colour(odd_colours)
		if not even_peak.is_empty() and not odd_peak.is_empty() \
				and String(even_peak[0]) != String(odd_peak[0]) \
				and (int(even_peak[1]) + int(odd_peak[1])) * 100 >= visible_pixels * 65:
			return true
	return false


static func _dominant_colour(counts: Dictionary) -> Array:
	var colour := ""
	var count := 0
	for candidate_v in counts:
		var candidate_count := int(counts[candidate_v])
		if candidate_count > count:
			colour = String(candidate_v)
			count = candidate_count
	return [] if colour.is_empty() else [colour, count]


static func _role_has_token(role: String, expected: String) -> bool:
	for token in role.split(",", false):
		if String(token).strip_edges() == expected:
			return true
	return false


static func _contains_forbidden_battle_token(value: String) -> bool:
	var folded := value.to_lower()
	for token in FORBIDDEN_BATTLE_TOKENS:
		if folded.contains(token):
			return true
	return false


static func _exact_keys(value: Dictionary, expected: PackedStringArray, label: String,
		errors: PackedStringArray) -> void:
	var actual: Array[String] = []
	for key in value.keys():
		if typeof(key) != TYPE_STRING:
			errors.append("%s keys must match the frozen schema exactly" % label)
			return
		actual.append(key)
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


static func _exact_int_array(value: Variant, expected: Array) -> bool:
	if typeof(value) != TYPE_ARRAY or value.size() != expected.size():
		return false
	for index in expected.size():
		if not _is_integer(value[index]) or int(value[index]) != int(expected[index]):
			return false
	return true


static func _is_positive_integer(value: Variant) -> bool:
	return _is_integer(value) and int(value) > 0


static func _is_integer(value: Variant) -> bool:
	return typeof(value) == TYPE_INT or (typeof(value) == TYPE_FLOAT \
		and is_finite(value) and value >= -9223372036854775808.0 \
		and value < 9223372036854775808.0 and value == floor(value))


static func _nonempty_string(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and not String(value).strip_edges().is_empty()


static func _valid_asset_path(path: String) -> bool:
	if not path.begins_with(ASSET_ROOT) or path.contains("\\") or path.contains(".."):
		return false
	return not path.trim_prefix(ASSET_ROOT).is_empty() \
		and not path.trim_prefix(ASSET_ROOT).contains("//")


static func _valid_sha256(value: String) -> bool:
	if value.length() != 64 or value != value.to_lower():
		return false
	for index in value.length():
		if not "0123456789abcdef".contains(value.substr(index, 1)):
			return false
	return true


static func _sha256(bytes: PackedByteArray) -> String:
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		return ""
	if context.update(bytes) != OK:
		return ""
	return context.finish().hex_encode()


# Reject malformed public data before any conversion, iteration or byte access.
# Schema shape is separate from the semantic and exact-key checks above.
static func _validate_input_types(manifest: Dictionary, errors: PackedStringArray) -> void:
	var ref_shape := {"file_id": TYPE_STRING, "region": [TYPE_INT]}
	var binding_shape := {"category": TYPE_STRING, "file_id": TYPE_STRING, "region": [TYPE_INT]}
	var file_shape := {}
	for key in FILE_KEYS:
		file_shape[key] = TYPE_INT if key in ["width", "height", "byte_count", "import_byte_count"] else TYPE_STRING
	var license_shape := {}
	for key in LICENSE_KEYS:
		license_shape[key] = TYPE_STRING
	var receipt_shape := {}
	for key in RECEIPT_KEYS:
		receipt_shape[key] = TYPE_STRING
	receipt_shape["byte_count"] = TYPE_INT
	receipt_shape["adopted"] = TYPE_BOOL
	receipt_shape["rejected"] = TYPE_BOOL
	receipt_shape["runtime_paths"] = [TYPE_STRING]
	receipt_shape["license"] = license_shape
	var shape := {}
	for key in TOP_KEYS:
		shape[key] = TYPE_STRING
	shape["schema_version"] = TYPE_INT
	shape["exact_baseline"] = {"head_sha": TYPE_STRING, "tree_sha": TYPE_STRING}
	shape["source_receipt"] = receipt_shape
	shape["admitted_encounter_ids"] = [TYPE_STRING]
	shape["files"] = [file_shape]
	shape["terrain_bindings"] = [binding_shape]
	shape["living_icon_bindings"] = [binding_shape]
	shape["building_bindings"] = [{"building_id": TYPE_STRING,
		"exterior": ref_shape, "roof": ref_shape,
		"interiors": [{"floor_id": TYPE_STRING, "file_id": TYPE_STRING, "region": [TYPE_INT]}]}]
	shape["silhouettes"] = [{"actor_id": TYPE_STRING, "role": TYPE_STRING,
		"file_id": TYPE_STRING, "region": [TYPE_INT]}]
	shape["hud_bindings"] = [{"state": TYPE_STRING, "file_id": TYPE_STRING, "region": [TYPE_INT]}]
	shape["player_animation"] = {"actor_id": TYPE_STRING, "file_id": TYPE_STRING,
		"frame_width": TYPE_INT, "frame_height": TYPE_INT, "pivot": [TYPE_INT],
		"animations": [{"id": TYPE_STRING, "state": TYPE_STRING, "direction": TYPE_STRING,
			"row": TYPE_INT, "frame_start": TYPE_INT, "frame_count": TYPE_INT}]}
	_check_shape(manifest, shape, "manifest", errors)


static func _check_shape(value: Variant, shape: Variant, label: String,
		errors: PackedStringArray) -> void:
	if typeof(shape) == TYPE_DICTIONARY:
		if typeof(value) != TYPE_DICTIONARY:
			errors.append("%s must be a Dictionary" % label)
			return
		for key in value:
			if typeof(key) != TYPE_STRING:
				errors.append("%s keys must be strings" % label)
		for key in shape:
			if value.has(key):
				_check_shape(value[key], shape[key], "%s.%s" % [label, key], errors)
	elif typeof(shape) == TYPE_ARRAY:
		if typeof(value) != TYPE_ARRAY:
			errors.append("%s must be an Array" % label)
			return
		for index in value.size():
			_check_shape(value[index], shape[0], "%s[%s]" % [label, index], errors)
	elif (shape == TYPE_INT and not _is_integer(value)) \
			or (shape != TYPE_INT and typeof(value) != shape):
		errors.append("%s has invalid scalar type or integer range" % label)
