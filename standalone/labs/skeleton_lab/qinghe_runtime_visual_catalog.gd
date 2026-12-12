class_name QingheRuntimeVisualCatalog
extends RefCounted
## Detached A17 A0 validation. Production approval is deliberately unavailable.
## No filesystem/network reads, texture creation, binding, or authority mutation.

const LEGACY = preload("res://labs/skeleton_lab/qinghe_runtime_visual_manifest.gd")
const LAYOUT = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const APPROVED_CATALOG_SHA256 := ""
const ROOT := "res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/"
const CATALOG_PATH := ROOT + "admission/catalog.json"
const SUBJECT_PATH := ROOT + "admission/subject.json"
const CANDIDATE_PATH := ROOT + "candidate_v1.json"
const CLOSURE_PATH := ROOT + "admission/source_closure.json"
const SOURCE_PATH := ROOT + "source/source_bundle.zip"
const VISUAL_PATH := ROOT + "admission/visual_review.json"
const RIGHTS_PATH := ROOT + "admission/rights_review.json"
const ADOPTION_PATH := ROOT + "admission/adoption.json"
const HEAD := "5d7819b1844b42677419d34dfb47d73eb0b3f21a"
const TREE := "9466acae3c9e753e07358e1a4b133caad9f1757d"
const PACK := "pack.qinghe.town.runtime.v1"
const CONSUMER := "A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR"
const QUESTION := "May this exact fully closed Town-only pack bind Qinghe presentation at the pinned A17 baseline?"
const STOP := "Town presentation only; do not admit battle, infer rules, claim gameplay completion, or mark Human Acceptance."
const INDEPENDENCE := "INDEPENDENT_OF_SOURCE_AND_RUNTIME_WRITERS"
const CRITERIA := ["canonical_identity_closure", "footprint_registration",
	"opaque_roof_floor_isolation", "sprite_direction_readability",
	"palette_perspective_coherence", "sparse_hud_life_readability"]
const DISPOSITION_HASH := "0f1f4f89d5793ef1b965ad89b90d9cd07074c7d4e155e05b3feeeafcec7e25ca"
const AUDIT_HASH := "7d438ab159c60b60c837ed6bb8ff0810d0679e8c0ac3e72a584115025ba63d45"

# Closed shape descriptors: unannotated fields are nonempty actual strings.
# :o dictionary; :a array; :i integral JSON number; :p positive; :b bool; :n null/array.
const SHAPES := {
	"ref": "path sha256 byte_count:p",
	"baseline": "head_sha tree_sha",
	"catalog": "schema_id schema_version:i pack_id classification exact_baseline:o consumer decision_question stop_line runtime_binding_status human_acceptance admitted_encounter_ids:a subject_ref:o visual_review_ref:o rights_review_ref:o adoption_ref:o",
	"subject": "schema_id schema_version:i pack_id exact_baseline:o consumer legacy_candidate_ref:o source_closure_ref:o payloads:a",
	"closure": "schema_id schema_version:i pack_id classification exact_baseline:o consumer coverage_status human_acceptance source_bundle_ref:o sources:a bindings:a building_fits:a actor_fits:a animation_timing:a eligibility_evidence_refs:a fit_evidence_refs:a legacy_visual_exclusions:a",
	"source": "source_id member_path sha256 byte_count:p media_type width:i height:i origin_type source_locator tool_or_author provenance ancestor_source_ids:a",
	"binding": "semantic_key candidate_pointer source_ids:a derivation_recipe_ref:o output_file_id output_region:a",
	"building": "building_id world_rect:a door_cell:a door_world_rect:a door_local_rect:a door_edge stair_cell:n floors:a component_region_origin:a component_pivot:a scale:a roof_required_opaque_rect_local:a",
	"floor": "floor_id partition_rects_cells:a reachable_cell_count:p",
	"actor": "actor_id role frame_size:a pivot:a",
	"timing": "animation_id frame_duration_ms:i",
	"receipt": "schema_id schema_version:i exact_baseline:o consumer subject_ref:o decision_question stop_line human_acceptance reviewed_on",
	"visual": "reviewer_id reviewer_role producer_ids:a independence_assertion verdict criteria:a evidence_refs:a",
	"criterion": "criterion status evidence_refs:a",
	"rights": "reviewer_id reviewer_role producer_ids:a independence_assertion status license:o ownership_basis ownership_limit source_bundle_ref:o source_ids:a runtime_paths:a reviewed_payloads:a evidence_refs:a historical_process_disposition_ref:o",
	"adoption": "decision_maker_id adopted:b rejected:b visual_review_ref:o rights_review_ref:o runtime_paths:a restrictions",
	"license": "name url reviewed_on status grant_summary restrictions",
	"candidate": "schema_id schema_version:i pack_id classification exact_baseline:o consumer source_receipt:o decision_question stop_line runtime_binding_status human_acceptance admitted_encounter_ids:a files:a terrain_bindings:a building_bindings:a silhouettes:a player_animation:o living_icon_bindings:a hud_bindings:a",
	"legacy_receipt": "source_locator retained_source_path source_sha256 byte_count:p tool_or_author provenance ownership_basis ownership_limit license:o decision_question adopted:b rejected:b runtime_paths:a stop_line",
	"file": "id path sha256 byte_count:p width:p height:p alpha_mode import_path import_sha256 import_byte_count:p role",
	"legacy_binding": "category file_id region:a",
	"legacy_building": "building_id exterior:o roof:o interiors:a",
	"legacy_ref": "file_id region:a",
	"legacy_floor": "floor_id file_id region:a",
	"legacy_actor": "actor_id role file_id region:a",
	"legacy_player": "actor_id file_id frame_width:p frame_height:p pivot:a animations:a",
	"legacy_animation": "id state direction row:i frame_start:i frame_count:p",
	"legacy_hud": "state file_id region:a",
}


static func load_verified(catalog_path: String, approved_catalog_sha256: String) -> Dictionary:
	var errors := PackedStringArray()
	if catalog_path != CATALOG_PATH:
		errors.append("production: fixed catalog path required")
	if APPROVED_CATALOG_SHA256.is_empty():
		errors.append("production: A0 approval pin is unconfigured")
	elif approved_catalog_sha256 != APPROVED_CATALOG_SHA256:
		errors.append("production: approval pin mismatch")
	# No A1 loader branch exists in A0, even if this constant is later changed.
	if errors.is_empty():
		errors.append("production: A1 real admission is not implemented")
	return {"ok": false, "status": "REJECTED", "errors": errors, "catalog": {}}


static func validate_bundle(catalog_bytes: PackedByteArray, approved_catalog_sha256: String,
		bundle_bytes: Dictionary) -> PackedStringArray:
	var errors := PackedStringArray()
	if not _hash_valid(approved_catalog_sha256) or _sha(catalog_bytes) != approved_catalog_sha256:
		errors.append("catalog: approved hash mismatch")
	var paths: Array = bundle_bytes.keys()
	paths.sort_custom(func(a: Variant, b: Variant) -> bool: return str(a) < str(b))
	for path in paths:
		if typeof(path) != TYPE_STRING or not _path(path):
			errors.append("bundle: unsafe path or alias: " + str(path))
		if typeof(bundle_bytes[path]) != TYPE_PACKED_BYTE_ARRAY:
			errors.append("bundle: PackedByteArray required: " + str(path))
	if not errors.is_empty(): return _sorted(errors)
	if typeof(bundle_bytes.get(CATALOG_PATH)) != TYPE_PACKED_BYTE_ARRAY or bundle_bytes[CATALOG_PATH] != catalog_bytes:
		errors.append("catalog: supplied bytes differ from bundle")
	if not errors.is_empty(): return _sorted(errors)
	var catalog := _json_object(catalog_bytes, "catalog", errors)
	if not _shape(catalog, "catalog", "catalog", errors): return _sorted(errors)
	_common(catalog, "jianghu.qinghe_town_admitted_catalog", "catalog", errors)
	_equal(catalog.classification, "ADMITTED_TOWN_CATALOG", "catalog.classification", errors)
	_equal(catalog.runtime_binding_status, "ADMITTED_NOT_BOUND", "catalog.binding", errors)
	_equal(catalog.human_acceptance, "NOT_RUN", "catalog.human", errors)
	_equal(catalog.admitted_encounter_ids, [], "catalog.encounters", errors)
	_decision(catalog, "catalog", errors)
	var fixed := {"subject_ref": SUBJECT_PATH, "visual_review_ref": VISUAL_PATH,
		"rights_review_ref": RIGHTS_PATH, "adoption_ref": ADOPTION_PATH}
	for key in fixed:
		_ref(catalog[key], {}, bundle_bytes, "catalog." + key, errors, fixed[key])
	if not errors.is_empty(): return _sorted(errors)
	var subject := _json_object(bundle_bytes[SUBJECT_PATH], "subject", errors)
	if not _shape(subject, "subject", "subject", errors): return _sorted(errors)
	_common(subject, "jianghu.qinghe_town_admission_subject", "subject", errors)
	var payloads := _payloads(subject.payloads, bundle_bytes, errors)
	_ref(subject.legacy_candidate_ref, payloads, bundle_bytes, "subject.candidate", errors, CANDIDATE_PATH)
	_ref(subject.source_closure_ref, payloads, bundle_bytes, "subject.closure", errors, CLOSURE_PATH)
	var wanted: Array = payloads.keys()
	wanted.append_array([CATALOG_PATH, SUBJECT_PATH, VISUAL_PATH, RIGHTS_PATH, ADOPTION_PATH])
	wanted.sort()
	_equal(paths, wanted, "bundle.exact_membership", errors)
	if not errors.is_empty(): return _sorted(errors)
	var candidate := _json_object(bundle_bytes[CANDIDATE_PATH], "candidate", errors)
	_legacy_preflight(candidate, payloads, bundle_bytes, errors)
	if not errors.is_empty(): return _sorted(errors)
	# Every possible legacy read is preflighted as PackedByteArray. No disk fallback.
	for issue in LEGACY.validate_dict(candidate, true, bundle_bytes):
		errors.append("candidate: " + issue)
	if not errors.is_empty(): return _sorted(errors)
	var closure := _json_object(bundle_bytes[CLOSURE_PATH], "closure", errors)
	if not _shape(closure, "closure", "closure", errors): return _sorted(errors)
	_common(closure, "jianghu.qinghe_town_source_closure", "closure", errors)
	_equal(closure.classification, "CANONICAL_TOWN_SOURCE_CLOSURE", "closure.classification", errors)
	_equal(closure.coverage_status, "COMPLETE", "closure.coverage", errors)
	_equal(closure.human_acceptance, "NOT_RUN", "closure.human", errors)
	_equal(closure.legacy_visual_exclusions, ["legacy_rival_spar_surface"], "closure.exclusions", errors)
	var used := {CANDIDATE_PATH: true, CLOSURE_PATH: true}
	_ref(closure.source_bundle_ref, payloads, bundle_bytes, "closure.source", errors, SOURCE_PATH, used)
	_equal(closure.source_bundle_ref, _source_ref(candidate.source_receipt), "closure.legacy_source", errors)
	if not errors.is_empty(): return _sorted(errors)
	var sources := _sources(closure.sources, bundle_bytes[SOURCE_PATH], errors)
	_bindings(closure.bindings, candidate, sources, payloads, bundle_bytes, used, errors)
	_geometry(closure, candidate, bundle_bytes, errors)
	_refs(closure.eligibility_evidence_refs, payloads, bundle_bytes, "closure.eligibility", used, errors)
	_refs(closure.fit_evidence_refs, payloads, bundle_bytes, "closure.fit", used, errors)
	if not errors.is_empty(): return _sorted(errors)
	var visual := _json_object(bundle_bytes[VISUAL_PATH], "visual", errors)
	var rights := _json_object(bundle_bytes[RIGHTS_PATH], "rights", errors)
	var adoption := _json_object(bundle_bytes[ADOPTION_PATH], "adoption", errors)
	_receipts(catalog, subject, closure, candidate, visual, rights, adoption,
		payloads, bundle_bytes, used, errors)
	for file in candidate.files:
		used[file.path] = true
		used[file.import_path] = true
	for path in payloads:
		if not used.has(path): errors.append("payload: unreferenced file: " + path)
	return _sorted(errors)


static func _payloads(values: Array, bundle: Dictionary, errors: PackedStringArray) -> Dictionary:
	var result := {}
	var ordered := []
	if values.is_empty(): errors.append("subject.payloads: empty")
	for value in values:
		if not _ref(value, {}, bundle, "subject.payload", errors): continue
		var path: String = value.path
		if path.ends_with(".json"):
			_json_value(bundle[path], path, errors)
		elif path.ends_with(".txt") or path.ends_with(".md") or path.ends_with(".import"):
			_utf8(bundle[path], path, errors)
		if result.has(path) or path in [CATALOG_PATH, SUBJECT_PATH, VISUAL_PATH, RIGHTS_PATH, ADOPTION_PATH]:
			errors.append("subject.payloads: duplicate or graph node: " + path)
		result[path] = value
		ordered.append(path)
	var sorted := ordered.duplicate()
	sorted.sort()
	_equal(ordered, sorted, "subject.payloads.order", errors)
	return result


static func _legacy_preflight(candidate: Dictionary, payloads: Dictionary,
		bundle: Dictionary, errors: PackedStringArray) -> void:
	if not _shape(candidate, "candidate", "candidate", errors): return
	_shape(candidate.exact_baseline, "baseline", "candidate.baseline", errors)
	if _shape(candidate.source_receipt, "legacy_receipt", "candidate.receipt", errors):
		_shape(candidate.source_receipt.license, "license", "candidate.license", errors)
		_ref(_source_ref(candidate.source_receipt), payloads, bundle, "candidate.retained_source", errors, SOURCE_PATH)
		_strings(candidate.source_receipt.runtime_paths, "candidate.runtime_paths", errors)
	var files := {}
	for file in candidate.files:
		if not _shape(file, "file", "candidate.file", errors): continue
		if not _identifier(file.id): errors.append("candidate.file: lowercase ASCII identifier required")
		if files.has(file.id): errors.append("candidate.file: duplicate exact file ID")
		files[file.id] = file
		_ref({"path": file.path, "sha256": file.sha256, "byte_count": file.byte_count},
			payloads, bundle, "candidate.png", errors)
		_ref({"path": file.import_path, "sha256": file.import_sha256, "byte_count": file.import_byte_count},
			payloads, bundle, "candidate.import", errors)
	for key in ["terrain_bindings", "living_icon_bindings"]:
		for entry in candidate[key]:
			if _shape(entry, "legacy_binding", key, errors):
				_exact_file(entry, files, key, errors)
	for entry in candidate.hud_bindings:
		if _shape(entry, "legacy_hud", "hud", errors): _exact_file(entry, files, "hud", errors)
	for entry in candidate.silhouettes:
		if _shape(entry, "legacy_actor", "silhouette", errors): _exact_file(entry, files, "silhouette", errors)
	for building in candidate.building_bindings:
		if not _shape(building, "legacy_building", "building", errors): continue
		for key in ["exterior", "roof"]:
			if _shape(building[key], "legacy_ref", "building." + key, errors):
				_exact_file(building[key], files, "building." + key, errors)
		for floor in building.interiors:
			if _shape(floor, "legacy_floor", "floor", errors): _exact_file(floor, files, "floor", errors)
	if _shape(candidate.player_animation, "legacy_player", "player", errors):
		_exact_file(candidate.player_animation, files, "player_animation", errors)
		for animation in candidate.player_animation.animations:
			_shape(animation, "legacy_animation", "animation", errors)


static func _exact_file(ref: Dictionary, files: Dictionary, label: String,
		errors: PackedStringArray) -> Dictionary:
	var id: Variant = ref.get("file_id")
	if typeof(id) != TYPE_STRING or not _identifier(id):
		errors.append(label + ": lowercase exact file_id required; aliases rejected")
		return {}
	if not files.has(id) or typeof(files[id]) != TYPE_DICTIONARY:
		errors.append(label + ": absent exact file_id: " + id)
		return {}
	return files[id]


static func _sources(values: Array, archive: PackedByteArray, errors: PackedStringArray) -> Dictionary:
	var index := {}
	var members := {}
	if values.is_empty(): errors.append("sources: empty")
	for source in values:
		if not _shape(source, "source", "source", errors): continue
		if not _identifier(source.source_id) or index.has(source.source_id):
			errors.append("source: invalid or duplicate ID")
		if not _relative_path(source.member_path) or members.has(source.member_path):
			errors.append("source: unsafe or duplicate member")
		if not _hash_valid(source.sha256): errors.append("source: invalid hash")
		if source.origin_type not in ["PROVIDER_GENERATED", "PROJECT_AUTHORED", "DETERMINISTIC_DERIVATION"]:
			errors.append("source: unknown origin_type")
		if source.media_type == "image/png":
			if source.width <= 0 or source.height <= 0: errors.append("source: PNG dimensions must be positive")
		elif source.media_type not in ["application/octet-stream", "text/plain", "application/json"] or source.width != 0 or source.height != 0:
			errors.append("source: unsupported media or geometry")
		_strings(source.ancestor_source_ids, "source.ancestors", errors, false)
		index[source.source_id] = source
		members[source.member_path] = source
	if not errors.is_empty(): return index
	for id in index: _ancestry(id, index, {}, {}, errors)
	var decoded := _zip(archive, members, errors)
	for name in decoded:
		var source: Dictionary = members[name]
		var bytes: PackedByteArray = decoded[name]
		if bytes.size() != int(source.byte_count) or _sha(bytes) != source.sha256:
			errors.append("source: member byte mismatch: " + name)
		if source.media_type == "image/png":
			var image := Image.new()
			if image.load_png_from_buffer(bytes) != OK or image.get_width() != int(source.width) or image.get_height() != int(source.height):
				errors.append("source: PNG geometry/decode: " + name)
		elif source.media_type in ["text/plain", "application/json"]:
			_utf8(bytes, "source:" + name, errors)
			if source.media_type == "application/json": _json_value(bytes, "source:" + name, errors)
	return index


static func _ancestry(id: String, index: Dictionary, visiting: Dictionary,
		done: Dictionary, errors: PackedStringArray) -> void:
	if visiting.has(id):
		errors.append("source: ancestry cycle: " + id)
		return
	if done.has(id): return
	visiting[id] = true
	for ancestor in index[id].ancestor_source_ids:
		if not index.has(ancestor): errors.append("source: absent ancestor: " + str(ancestor))
		else: _ancestry(ancestor, index, visiting, done, errors)
	visiting.erase(id)
	done[id] = true


static func _bindings(values: Array, candidate: Dictionary, sources: Dictionary,
		payloads: Dictionary, bundle: Dictionary, used: Dictionary, errors: PackedStringArray) -> void:
	var expected := _canonical_bindings(candidate)
	if values.size() != 57: errors.append("bindings: exactly 57 canonical bindings required")
	var used_files := {}
	for i in values.size():
		var binding: Variant = values[i]
		if not _shape(binding, "binding", "binding[%d]" % i, errors): continue
		if i < expected.size():
			for key in ["semantic_key", "candidate_pointer", "output_file_id", "output_region"]:
				_equal(binding[key], expected[i][key], "binding[%d].%s" % [i, key], errors)
		_strings(binding.source_ids, "binding.sources", errors)
		for id in binding.source_ids:
			if not sources.has(id): errors.append("binding: absent source: " + str(id))
		if _ref(binding.derivation_recipe_ref, payloads, bundle, "binding.recipe", errors, "", used):
			if _utf8(bundle[binding.derivation_recipe_ref.path], "binding.recipe", errors).strip_edges().is_empty():
				errors.append("binding: empty recipe")
		used_files[binding.output_file_id] = true
	for file in candidate.files:
		if not used_files.has(file.id): errors.append("binding: unused candidate file: " + file.id)


static func _canonical_bindings(candidate: Dictionary) -> Array:
	var result := []
	for i in candidate.terrain_bindings.size():
		_add_binding(result, "terrain/" + candidate.terrain_bindings[i].category,
			"/terrain_bindings/%d" % i, candidate.terrain_bindings[i])
	for i in candidate.building_bindings.size():
		var building: Dictionary = candidate.building_bindings[i]
		for kind in ["exterior", "roof"]:
			_add_binding(result, "building/" + building.building_id + "/" + kind,
				"/building_bindings/%d/%s" % [i, kind], building[kind])
		for j in building.interiors.size():
			_add_binding(result, "building/" + building.building_id + "/" + building.interiors[j].floor_id,
				"/building_bindings/%d/interiors/%d" % [i, j], building.interiors[j])
	for i in candidate.silhouettes.size():
		_add_binding(result, "silhouette/" + candidate.silhouettes[i].actor_id,
			"/silhouettes/%d" % i, candidate.silhouettes[i])
	for i in candidate.player_animation.animations.size():
		var entry: Dictionary = candidate.player_animation.animations[i]
		_add_binding(result, "player_animation/" + entry.id, "/player_animation/animations/%d" % i,
			{"file_id": candidate.player_animation.file_id,
			"region": [int(entry.frame_start) * 32, int(entry.row) * 48, int(entry.frame_count) * 32, 48]})
	for i in candidate.living_icon_bindings.size():
		_add_binding(result, "living/" + candidate.living_icon_bindings[i].category,
			"/living_icon_bindings/%d" % i, candidate.living_icon_bindings[i])
	for i in candidate.hud_bindings.size():
		_add_binding(result, "hud/" + candidate.hud_bindings[i].state,
			"/hud_bindings/%d" % i, candidate.hud_bindings[i])
	return result


static func _add_binding(out: Array, key: String, pointer: String, entry: Dictionary) -> void:
	out.append({"semantic_key": key, "candidate_pointer": pointer,
		"output_file_id": entry.file_id, "output_region": entry.region})


static func _geometry(closure: Dictionary, candidate: Dictionary, bundle: Dictionary,
		errors: PackedStringArray) -> void:
	var files := {}
	for file in candidate.files: files[file.id] = file
	_equal(closure.building_fits.size(), 6, "building_fits.count", errors)
	for i in closure.building_fits.size():
		if i >= 6 or not _shape(closure.building_fits[i], "building", "building_fit", errors): continue
		var fit: Dictionary = closure.building_fits[i]
		var expected := _building_fit(i)
		_equal(fit, expected, "building_fit[%d].layout" % i, errors)
		for floor in fit.floors: _shape(floor, "floor", "floor_fit", errors)
		var refs := [candidate.building_bindings[i].exterior, candidate.building_bindings[i].roof]
		refs.append_array(candidate.building_bindings[i].interiors)
		var region := [8, 8, expected.world_rect[2], expected.world_rect[3]]
		var seen_hashes := {}
		for j in refs.size():
			var ref: Dictionary = refs[j]
			var suffix: String = ["exterior", "roof"][j] if j < 2 else ref.floor_id
			var path: String = ROOT + "buildings/" + expected.building_id.trim_prefix("qinghe.") + "_" + suffix + ".png"
			var file := _region_geometry(ref, files, bundle, region,
				[region[2] + 16, region[3] + 16], "building.component", errors, path)
			if file.is_empty(): continue
			var hash: String = file.sha256
			if seen_hashes.has(hash): errors.append("building: identical component/floor substitution")
			seen_hashes[hash] = true
		var roof := _exact_file(candidate.building_bindings[i].roof, files, "building.roof", errors)
		if roof.is_empty(): continue
		var image := Image.new()
		if image.load_png_from_buffer(bundle[roof.path]) == OK and image.get_width() == region[2] + 16 and image.get_height() == region[3] + 16:
			var opaque := true
			for y in range(24, int(region[3]) - 8):
				for x in range(24, int(region[2]) - 8):
					if image.get_pixel(x, y).a != 1.0: opaque = false
			if not opaque: errors.append("building: roof required interior must be alpha 255")
	_equal(closure.actor_fits.size(), 9, "actor_fits.count", errors)
	for i in closure.actor_fits.size():
		if i >= 9 or not _shape(closure.actor_fits[i], "actor", "actor_fit", errors): continue
		_equal(closure.actor_fits[i], {"actor_id": LEGACY.REQUIRED_SILHOUETTES[i],
			"role": "player" if i == 0 else "resident", "frame_size": [32, 48], "pivot": [16, 44]}, "actor_fit[%d]" % i, errors)
		var filename: String = LEGACY.REQUIRED_SILHOUETTES[i].trim_prefix("npc.qinghe.")
		if i == 0: filename += "_silhouette"
		_region_geometry(candidate.silhouettes[i], files, bundle, [0, 0, 32, 48], [32, 48], "silhouette", errors,
			ROOT + "actors/" + filename + ".png")
	_equal(closure.animation_timing.size(), 8, "animation_timing.count", errors)
	for i in closure.animation_timing.size():
		if i >= 8 or not _shape(closure.animation_timing[i], "timing", "animation_timing", errors): continue
		_equal(closure.animation_timing[i], {"animation_id": LEGACY.REQUIRED_PLAYER_ANIMATIONS[i],
			"frame_duration_ms": 0 if i < 4 else 120}, "animation_timing[%d]" % i, errors)
		if i < 4: _equal(candidate.player_animation.animations[i].frame_count, 1, "animation.idle_count", errors)
	var groups := [candidate.terrain_bindings, candidate.living_icon_bindings]
	for i in 2:
		for entry in groups[i]:
			var path: String = ROOT + ("terrain/" if i == 0 else "life/") + entry.category + ".png"
			_region_geometry(entry, files, bundle, [8, 8, 16, 16], [32, 32], "tile/icon", errors, path)
	for entry in candidate.hud_bindings:
		_region_geometry(entry, files, bundle, [8, 8, 24, 24], [40, 40], "hud", errors,
			ROOT + "hud/" + entry.state + ".png")
	var player_file := _exact_file(candidate.player_animation, files, "player_animation", errors)
	if not player_file.is_empty():
		_equal(player_file.path, ROOT + "actors/chen_yu_idle_walk.png", "player_animation.path", errors)


static func _building_fit(i: int) -> Dictionary:
	var entry: Dictionary = LAYOUT.BUILDINGS[i]
	var rect: Rect2i = entry.footprint
	var door: Vector2i = entry.door_cell
	var floors := []
	for floor in entry.floors:
		var partitions := []
		for p in entry.partitions[floor]:
			partitions.append([p.position.x, p.position.y, p.size.x, p.size.y])
		floors.append({"floor_id": floor, "partition_rects_cells": partitions,
			"reachable_cell_count": entry.expected_reachable[floor]})
	var stair: Variant = null
	if entry.has("stair_cell"): stair = [entry.stair_cell.x, entry.stair_cell.y]
	return {"building_id": entry.id,
		"world_rect": [rect.position.x * 16, rect.position.y * 16, rect.size.x * 16, rect.size.y * 16],
		"door_cell": [door.x, door.y], "door_world_rect": [door.x * 16, door.y * 16, 16, 16],
		"door_local_rect": [(door.x - rect.position.x) * 16, (door.y - rect.position.y) * 16, 16, 16],
		"door_edge": "north" if door.y == rect.position.y else "south", "stair_cell": stair,
		"floors": floors, "component_region_origin": [8, 8], "component_pivot": [0, 0],
		"scale": [1, 1], "roof_required_opaque_rect_local": [16, 16, rect.size.x * 16 - 32, rect.size.y * 16 - 32]}


static func _region_geometry(ref: Dictionary, files: Dictionary, bundle: Dictionary,
		region: Array, size: Array, label: String, errors: PackedStringArray,
		expected_path: String = "") -> Dictionary:
	var file := _exact_file(ref, files, label, errors)
	if file.is_empty(): return {}
	_equal(ref.region, region, label + ".region", errors)
	_equal([file.width, file.height], size, label + ".image_size", errors)
	if not expected_path.is_empty():
		_equal(file.path, expected_path, label + ".canonical_path", errors)
	# All canonical non-actor regions have the specified eight-pixel gutter.
	# Inspect the complete outside region, not a transparency percentage.
	if region[0] == 8 and region[1] == 8:
		if typeof(bundle.get(file.path)) != TYPE_PACKED_BYTE_ARRAY:
			errors.append(label + ": missing PackedByteArray for gutter")
			return file
		var image := Image.new()
		if image.load_png_from_buffer(bundle[file.path]) != OK:
			errors.append(label + ": gutter PNG decode failed")
		elif [image.get_width(), image.get_height()] != size:
			errors.append(label + ": gutter PNG dimensions mismatch")
		elif not _transparent_gutter(image, Rect2i(8, 8, int(region[2]), int(region[3]))):
			errors.append(label + ": every gutter pixel must be alpha 0: " + file.path)
	return file


static func _transparent_gutter(image: Image, region: Rect2i) -> bool:
	for y in image.get_height():
		if y < region.position.y or y >= region.end.y:
			for x in image.get_width():
				if image.get_pixel(x, y).a != 0.0: return false
		else:
			for x in region.position.x:
				if image.get_pixel(x, y).a != 0.0: return false
			for x in range(region.end.x, image.get_width()):
				if image.get_pixel(x, y).a != 0.0: return false
	return true


static func _receipts(catalog: Dictionary, subject: Dictionary, closure: Dictionary,
		candidate: Dictionary, visual: Dictionary, rights: Dictionary, adoption: Dictionary,
		payloads: Dictionary, bundle: Dictionary, used: Dictionary, errors: PackedStringArray) -> void:
	var docs := [visual, rights, adoption]
	var names := ["visual", "rights", "adoption"]
	var ids := ["jianghu.qinghe_town_source_visual_review", "jianghu.qinghe_town_runtime_rights_review", "jianghu.qinghe_town_adoption"]
	for i in 3:
		if not _shape(docs[i], "receipt " + names[i], names[i], errors): continue
		_common(docs[i], ids[i], names[i], errors, false)
		_decision(docs[i], names[i], errors)
		_equal(docs[i].subject_ref, catalog.subject_ref, names[i] + ".subject_ref", errors)
		_equal(docs[i].human_acceptance, "NOT_RUN", names[i] + ".human", errors)
		if not _timestamp(docs[i].reviewed_on): errors.append(names[i] + ": invalid UTC timestamp")
	if not errors.is_empty(): return
	for i in 2:
		var doc: Dictionary = docs[i]
		_strings(doc.producer_ids, names[i] + ".producers", errors)
		for producer in doc.producer_ids:
			if typeof(producer) == TYPE_STRING and doc.reviewer_id.to_lower() == producer.to_lower():
				errors.append(names[i] + ": reviewer is a producer")
				break
		_equal(doc.independence_assertion, INDEPENDENCE, names[i] + ".independence", errors)
	_equal(visual.reviewer_role, "INDEPENDENT_VISUAL_REVIEWER", "visual.role", errors)
	_equal(visual.verdict, "PASS", "visual.verdict", errors)
	_equal(visual.criteria.size(), CRITERIA.size(), "visual.criteria_count", errors)
	var union := {}
	for i in visual.criteria.size():
		var criterion: Variant = visual.criteria[i]
		if not _shape(criterion, "criterion", "visual.criterion", errors): continue
		if i < CRITERIA.size(): _equal(criterion.criterion, CRITERIA[i], "visual.criterion.order", errors)
		_equal(criterion.status, "PASS", "visual.criterion.status", errors)
		_refs(criterion.evidence_refs, payloads, bundle, "visual.criterion.evidence", used, errors)
		for ref in criterion.evidence_refs:
			if typeof(ref) == TYPE_DICTIONARY and typeof(ref.get("path")) == TYPE_STRING:
				union[ref.path] = ref
	var union_paths: Array = union.keys()
	union_paths.sort()
	var union_refs := []
	for path in union_paths: union_refs.append(union[path])
	_equal(visual.evidence_refs, union_refs, "visual.evidence_union", errors)
	_refs(visual.evidence_refs, payloads, bundle, "visual.evidence", used, errors)
	_equal(rights.reviewer_role, "INDEPENDENT_RIGHTS_REVIEWER", "rights.role", errors)
	_equal(rights.status, "VERIFIED_FOR_PROJECT_RUNTIME", "rights.status", errors)
	if _shape(rights.license, "license", "rights.license", errors):
		if not rights.license.url.begins_with("https://"): errors.append("rights.license: HTTPS URL required")
		if not _date(rights.license.reviewed_on): errors.append("rights.license: ISO date required")
		_equal(rights.license.status, "VERIFIED_FOR_PROJECT_RUNTIME", "rights.license.status", errors)
	_equal(rights.license, candidate.source_receipt.license, "rights.legacy_license", errors)
	for key in ["ownership_basis", "ownership_limit", "runtime_paths"]:
		_equal(rights[key], candidate.source_receipt[key], "rights." + key, errors)
	_equal(rights.source_bundle_ref, closure.source_bundle_ref, "rights.source_bundle", errors)
	var source_ids := []
	for source in closure.sources: source_ids.append(source.source_id)
	_equal(rights.source_ids, source_ids, "rights.source_ids", errors)
	_equal(rights.reviewed_payloads, subject.payloads, "rights.reviewed_payloads", errors)
	_refs(rights.evidence_refs, payloads, bundle, "rights.evidence", used, errors)
	_ref(rights.historical_process_disposition_ref, payloads, bundle, "rights.disposition", errors, "", used)
	if typeof(rights.historical_process_disposition_ref.get("sha256")) == TYPE_STRING and rights.historical_process_disposition_ref.sha256 == DISPOSITION_HASH:
		var has_audit := false
		for ref in rights.evidence_refs:
			if typeof(ref) == TYPE_DICTIONARY and typeof(ref.get("sha256")) == TYPE_STRING and ref.sha256 == AUDIT_HASH: has_audit = true
		if not has_audit: errors.append("rights: audited-source disposition needs exact audit evidence")
	_equal(adoption.decision_maker_id, "coordinator/root", "adoption.authority", errors)
	_equal(adoption.adopted, true, "adoption.adopted", errors)
	_equal(adoption.rejected, false, "adoption.rejected", errors)
	_equal(adoption.visual_review_ref, catalog.visual_review_ref, "adoption.visual", errors)
	_equal(adoption.rights_review_ref, catalog.rights_review_ref, "adoption.rights", errors)
	_equal(adoption.runtime_paths, rights.runtime_paths, "adoption.runtime_paths", errors)


static func _common(doc: Dictionary, id: String, label: String,
		errors: PackedStringArray, has_pack: bool = true) -> void:
	_equal(doc.schema_id, id, label + ".schema_id", errors)
	_equal(doc.schema_version, 2, label + ".version", errors)
	if has_pack: _equal(doc.pack_id, PACK, label + ".pack", errors)
	_equal(doc.consumer, CONSUMER, label + ".consumer", errors)
	if _shape(doc.exact_baseline, "baseline", label + ".baseline", errors):
		_equal(doc.exact_baseline, {"head_sha": HEAD, "tree_sha": TREE}, label + ".baseline", errors)


static func _decision(doc: Dictionary, label: String, errors: PackedStringArray) -> void:
	_equal(doc.decision_question, QUESTION, label + ".question", errors)
	_equal(doc.stop_line, STOP, label + ".stop", errors)


static func _source_ref(receipt: Dictionary) -> Dictionary:
	return {"path": receipt.retained_source_path, "sha256": receipt.source_sha256,
		"byte_count": receipt.byte_count}


static func _refs(values: Array, payloads: Dictionary, bundle: Dictionary, label: String,
		used: Dictionary, errors: PackedStringArray) -> void:
	if values.is_empty(): errors.append(label + ": nonempty evidence required")
	var seen := {}
	for value in values:
		if not _ref(value, payloads, bundle, label, errors, "", used): continue
		if seen.has(value.path): errors.append(label + ": duplicate ref")
		seen[value.path] = true


static func _ref(value: Variant, payloads: Dictionary, bundle: Dictionary, label: String,
		errors: PackedStringArray, fixed_path: String = "", used: Dictionary = {}) -> bool:
	if not _shape(value, "ref", label, errors): return false
	var path: String = value.path
	var valid := true
	if not _path(path) or (not fixed_path.is_empty() and path != fixed_path) or not _hash_valid(value.sha256):
		errors.append(label + ": unsafe path or wrong fixed path/hash")
		valid = false
	if not payloads.is_empty() and (not payloads.has(path) or not _equivalent(payloads[path], value)):
		errors.append(label + ": ref does not equal payload")
		valid = false
	if not bundle.has(path) or typeof(bundle[path]) != TYPE_PACKED_BYTE_ARRAY:
		errors.append(label + ": missing PackedByteArray: " + path)
		return false
	var bytes: PackedByteArray = bundle[path]
	if bytes.size() != int(value.byte_count) or _sha(bytes) != value.sha256:
		errors.append(label + ": raw byte hash/count mismatch: " + path)
		valid = false
	if valid: used[path] = true
	return valid


static func _shape(value: Variant, shape: String, label: String, errors: PackedStringArray) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		errors.append(label + ": object required")
		return false
	var schema := {}
	for name in shape.split(" "):
		for field in SHAPES[name].split(" "):
			var parts: PackedStringArray = field.split(":")
			schema[parts[0]] = parts[1] if parts.size() == 2 else "s"
	var actual: Array = value.keys()
	actual.sort()
	var wanted: Array = schema.keys()
	wanted.sort()
	var valid := actual == wanted
	if not valid: errors.append(label + ": exact keys required")
	for key in wanted:
		if not value.has(key): continue
		var item: Variant = value[key]
		var ok := false
		match schema[key]:
			"s": ok = typeof(item) == TYPE_STRING and not item.strip_edges().is_empty()
			"i": ok = _integer(item)
			"p": ok = _integer(item) and item > 0
			"b": ok = typeof(item) == TYPE_BOOL
			"a": ok = typeof(item) == TYPE_ARRAY
			"o": ok = typeof(item) == TYPE_DICTIONARY
			"n": ok = item == null or typeof(item) == TYPE_ARRAY
		if not ok:
			errors.append(label + "." + key + ": wrong type/value")
			valid = false
	return valid


static func _strings(values: Array, label: String, errors: PackedStringArray, nonempty: bool = true) -> void:
	if nonempty and values.is_empty(): errors.append(label + ": nonempty list required")
	var seen := {}
	for value in values:
		if typeof(value) != TYPE_STRING or value.strip_edges().is_empty():
			errors.append(label + ": string required")
			continue
		if seen.has(value.to_lower()): errors.append(label + ": duplicate ID")
		seen[value.to_lower()] = true


static func _equal(actual: Variant, expected: Variant, label: String, errors: PackedStringArray) -> void:
	if not _equivalent(actual, expected): errors.append(label + ": exact value/order required")


static func _equivalent(a: Variant, b: Variant) -> bool:
	if _integer(a) and _integer(b): return a == b
	if typeof(a) != typeof(b): return false
	if typeof(a) == TYPE_ARRAY:
		if a.size() != b.size(): return false
		for i in a.size():
			if not _equivalent(a[i], b[i]): return false
		return true
	if typeof(a) == TYPE_DICTIONARY:
		if a.size() != b.size(): return false
		for key in b:
			if not a.has(key) or not _equivalent(a[key], b[key]): return false
		return true
	return a == b


static func _integer(value: Variant) -> bool:
	return typeof(value) == TYPE_INT or (typeof(value) == TYPE_FLOAT and is_finite(value)
		and value == floor(value) and abs(value) <= 9007199254740991.0)


static func _hash_valid(value: String) -> bool:
	if value.length() != 64: return false
	for c in value:
		if c not in "0123456789abcdef": return false
	return true


static func _identifier(value: String) -> bool:
	if value.is_empty(): return false
	for c in value:
		if c not in "abcdefghijklmnopqrstuvwxyz0123456789_.-": return false
	return true


static func _relative_path(value: String) -> bool:
	if value.is_empty(): return false
	for segment in value.split("/", true):
		if not _identifier(segment) or segment in [".", ".."] or segment.ends_with("."): return false
	return true


static func _path(value: String) -> bool:
	return value.begins_with(ROOT) and _relative_path(value.trim_prefix(ROOT))


static func _sha(bytes: PackedByteArray) -> String:
	var hash := HashingContext.new()
	if hash.start(HashingContext.HASH_SHA256) != OK or hash.update(bytes) != OK: return ""
	return hash.finish().hex_encode()


static func _sorted(errors: PackedStringArray) -> PackedStringArray:
	errors.sort()
	return errors


static func _date(value: String) -> bool:
	var regex := RegEx.new()
	regex.compile("^[0-9]{4}-[0-9]{2}-[0-9]{2}$")
	if regex.search(value) == null: return false
	var year := int(value.substr(0, 4))
	var month := int(value.substr(5, 2))
	var day := int(value.substr(8, 2))
	if year < 1 or month < 1 or month > 12: return false
	var days := [31, 29 if year % 4 == 0 and (year % 100 != 0 or year % 400 == 0) else 28,
		31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
	return day >= 1 and day <= days[month - 1]


static func _timestamp(value: String) -> bool:
	var regex := RegEx.new()
	regex.compile("^[0-9]{4}-[0-9]{2}-[0-9]{2}T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\\.[0-9]+)?Z$")
	return regex.search(value) != null and _date(value.substr(0, 10))


static func _utf8(bytes: PackedByteArray, label: String, errors: PackedStringArray) -> String:
	if not _valid_utf8(bytes):
		errors.append(label + ": malformed UTF-8")
		return ""
	return bytes.get_string_from_utf8()


static func _valid_utf8(bytes: PackedByteArray) -> bool:
	var i := 0
	while i < bytes.size():
		var first: int = bytes[i]
		var count := 0
		var code := 0
		var minimum := 0
		if first < 128:
			i += 1
			continue
		elif first >= 0xc2 and first <= 0xdf:
			count = 1
			code = first & 31
			minimum = 128
		elif first >= 0xe0 and first <= 0xef:
			count = 2
			code = first & 15
			minimum = 2048
		elif first >= 0xf0 and first <= 0xf4:
			count = 3
			code = first & 7
			minimum = 65536
		else: return false
		if i + count >= bytes.size(): return false
		for j in range(1, count + 1):
			var next: int = bytes[i + j]
			if next < 128 or next > 191: return false
			code = (code << 6) | (next & 63)
		if code < minimum or code > 0x10ffff or (code >= 0xd800 and code <= 0xdfff): return false
		i += count + 1
	return true


static func _json_object(bytes: PackedByteArray, label: String, errors: PackedStringArray) -> Dictionary:
	var value: Variant = _json_value(bytes, label, errors)
	if typeof(value) != TYPE_DICTIONARY:
		errors.append(label + ": JSON object required")
		return {}
	return value


static func _json_value(bytes: PackedByteArray, label: String, errors: PackedStringArray) -> Variant:
	var text := _utf8(bytes, label, errors)
	var scan := {"pos": 0, "error": ""}
	_scan_value(text, scan, 0)
	_space(text, scan)
	if scan.error != "" or int(scan.pos) != text.length():
		errors.append(label + ": invalid JSON or duplicate key: " + str(scan.error))
		return null
	var json := JSON.new()
	if json.parse(text) != OK:
		errors.append(label + ": invalid JSON parse")
		return null
	return json.data


static func _space(text: String, scan: Dictionary) -> void:
	while int(scan.pos) < text.length() and text[int(scan.pos)] in " \t\r\n": scan.pos += 1


static func _scan_value(text: String, scan: Dictionary, depth: int) -> void:
	_space(text, scan)
	if scan.error != "": return
	if depth > 128 or int(scan.pos) >= text.length():
		scan.error = "depth or truncated value"
		return
	var c := text[int(scan.pos)]
	if c == "\"":
		_scan_string(text, scan)
		return
	if c in "[{":
		var object := c == "{"
		var end := "}" if object else "]"
		var keys := {}
		scan.pos += 1
		_space(text, scan)
		if int(scan.pos) < text.length() and text[int(scan.pos)] == end:
			scan.pos += 1
			return
		while scan.error == "":
			if object:
				_space(text, scan)
				var key := _scan_string(text, scan)
				if keys.has(key): scan.error = "duplicate key " + key
				keys[key] = true
				_space(text, scan)
				if int(scan.pos) >= text.length() or text[int(scan.pos)] != ":":
					scan.error = "missing colon"
					return
				scan.pos += 1
			_scan_value(text, scan, depth + 1)
			_space(text, scan)
			if int(scan.pos) >= text.length():
				scan.error = "truncated container"
				return
			var separator := text[int(scan.pos)]
			scan.pos += 1
			if separator == end: return
			if separator != ",":
				scan.error = "missing comma"
				return
		return
	for literal in ["true", "false", "null"]:
		if text.substr(int(scan.pos), literal.length()) == literal:
			scan.pos += literal.length()
			return
	var regex := RegEx.new()
	regex.compile("^-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?")
	var matched := regex.search(text.substr(int(scan.pos)))
	if matched == null or not _finite_number_token(matched.get_string()):
		scan.error = "invalid/nonfinite number"
	else: scan.pos += matched.get_string().length()


static func _finite_number_token(token: String) -> bool:
	var exponent_parts := token.to_lower().split("e")
	if exponent_parts.size() == 2:
		var exponent: String = exponent_parts[1].trim_prefix("+").trim_prefix("-")
		while exponent.begins_with("0"): exponent = exponent.substr(1)
		if exponent.length() > 3 or exponent.to_int() > 308: return false
	if exponent_parts[0].length() > 310: return false
	return is_finite(token.to_float())


static func _scan_string(text: String, scan: Dictionary) -> String:
	var start := int(scan.pos)
	if start >= text.length() or text[start] != "\"":
		scan.error = "string required"
		return ""
	scan.pos += 1
	while int(scan.pos) < text.length():
		var c := text[int(scan.pos)]
		scan.pos += 1
		if c == "\"":
			var json := JSON.new()
			if json.parse(text.substr(start, int(scan.pos) - start)) != OK or typeof(json.data) != TYPE_STRING:
				scan.error = "invalid string escape"
				return ""
			return json.data
		if c.unicode_at(0) < 32:
			scan.error = "control in string"
			return ""
		if c == "\\":
			if int(scan.pos) >= text.length(): break
			var escape := text[int(scan.pos)]
			scan.pos += 1
			if escape == "u":
				if int(scan.pos) + 4 > text.length(): break
				var digits := text.substr(int(scan.pos), 4)
				for h in digits:
					if h not in "0123456789abcdefABCDEF":
						scan.error = "invalid unicode escape"
						return ""
				scan.pos += 4
				var unit := digits.hex_to_int()
				if unit >= 0xd800 and unit <= 0xdbff:
					if text.substr(int(scan.pos), 2) != "\\u" or int(scan.pos) + 6 > text.length():
						scan.error = "unpaired high surrogate"
						return ""
					var low_digits := text.substr(int(scan.pos) + 2, 4)
					for h in low_digits:
						if h not in "0123456789abcdefABCDEF":
							scan.error = "invalid low surrogate"
							return ""
					var low := low_digits.hex_to_int()
					if low < 0xdc00 or low > 0xdfff: scan.error = "unpaired high surrogate"
					scan.pos += 6
				elif unit >= 0xdc00 and unit <= 0xdfff:
					scan.error = "unpaired low surrogate"
			elif escape not in "\"\\/bfnrt": scan.error = "invalid escape"
	scan.error = "unterminated string"
	return ""


static func _zip(bytes: PackedByteArray, expected: Dictionary, errors: PackedStringArray) -> Dictionary:
	# ZIPReader requires a filesystem path, so parse and decompress detached bytes.
	# Raw DEFLATE is wrapped in a gzip envelope with its original CRC and size.
	var result := {}
	var eocd := -1
	for p in range(bytes.size() - 22, maxi(-1, bytes.size() - 65558), -1):
		if _u32(bytes, p) == 0x06054b50 and p + 22 + _u16(bytes, p + 20) == bytes.size():
			eocd = p
			break
	if eocd < 0 or _u16(bytes, eocd + 4) != 0 or _u16(bytes, eocd + 6) != 0:
		errors.append("zip: missing/split end directory")
		return result
	var count := _u16(bytes, eocd + 10)
	var central := _u32(bytes, eocd + 16)
	if count != _u16(bytes, eocd + 8) or count != expected.size() or central + _u32(bytes, eocd + 12) != eocd:
		errors.append("zip: central membership/size mismatch")
		return result
	var cursor := central
	var spans := []
	for _i in count:
		if cursor + 46 > eocd or _u32(bytes, cursor) != 0x02014b50:
			errors.append("zip: malformed central record")
			return result
		var flags := _u16(bytes, cursor + 8)
		var method := _u16(bytes, cursor + 10)
		var crc := _u32(bytes, cursor + 16)
		var packed_size := _u32(bytes, cursor + 20)
		var size := _u32(bytes, cursor + 24)
		var name_size := _u16(bytes, cursor + 28)
		var extra_size := _u16(bytes, cursor + 30)
		var comment_size := _u16(bytes, cursor + 32)
		var offset := _u32(bytes, cursor + 42)
		var finish := cursor + 46 + name_size + extra_size + comment_size
		if finish > eocd:
			errors.append("zip: truncated central name")
			return result
		var name_bytes := bytes.slice(cursor + 46, cursor + 46 + name_size)
		if not _valid_utf8(name_bytes):
			errors.append("zip: malformed UTF-8 member name")
			return result
		var name := name_bytes.get_string_from_utf8()
		var unix_mode := (_u32(bytes, cursor + 38) >> 16) & 0xf000
		var dos_attributes := _u32(bytes, cursor + 38) & 0xffff
		if not _relative_path(name) or result.has(name) or not expected.has(name) or flags & ~0x0808 != 0 or method not in [0, 8] or unix_mode not in [0, 0x8000] or dos_attributes & 0x410 != 0 or _u16(bytes, cursor + 34) != 0:
			errors.append("zip: unsafe/duplicate/encrypted/unsupported member: " + name)
			return result
		if size != int(expected[name].byte_count) or size <= 0 or offset + 30 > central or _u32(bytes, offset) != 0x04034b50:
			errors.append("zip: member size/local header mismatch: " + name)
			return result
		var local_name := _u16(bytes, offset + 26)
		var local_extra := _u16(bytes, offset + 28)
		var data_start := offset + 30 + local_name + local_extra
		var data_end := data_start + packed_size
		if data_end > central or data_start > central or _u16(bytes, offset + 6) != flags or _u16(bytes, offset + 8) != method or bytes.slice(offset + 30, offset + 30 + local_name) != name_bytes:
			errors.append("zip: conflicting local header: " + name)
			return result
		var end := data_end
		if flags & 8:
			var descriptor := data_end
			if _u32(bytes, descriptor) == 0x08074b50: descriptor += 4
			if descriptor + 12 > central or _u32(bytes, descriptor) != crc or _u32(bytes, descriptor + 4) != packed_size or _u32(bytes, descriptor + 8) != size:
				errors.append("zip: invalid data descriptor: " + name)
				return result
			end = descriptor + 12
		elif _u32(bytes, offset + 14) != crc or _u32(bytes, offset + 18) != packed_size or _u32(bytes, offset + 22) != size:
			errors.append("zip: local CRC/size conflict: " + name)
			return result
		spans.append([offset, end])
		var data := bytes.slice(data_start, data_end)
		if method == 8:
			var gzip := PackedByteArray([31, 139, 8, 0, 0, 0, 0, 0, 0, 3])
			gzip.append_array(data)
			var footer := PackedByteArray()
			footer.resize(8)
			footer.encode_u32(0, crc)
			footer.encode_u32(4, size)
			gzip.append_array(footer)
			data = gzip.decompress_dynamic(size, FileAccess.COMPRESSION_GZIP)
		if data.size() != size or _crc32(data) != crc:
			errors.append("zip: decode/CRC failure: " + name)
			return result
		result[name] = data
		cursor = finish
	spans.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	var prior_end := 0
	for span in spans:
		if span[0] != prior_end: errors.append("zip: overlapping or unlisted local bytes")
		prior_end = span[1]
	if prior_end != central or cursor != eocd: errors.append("zip: unlisted archive bytes")
	return result


static func _u16(bytes: PackedByteArray, offset: int) -> int:
	return bytes.decode_u16(offset) if offset >= 0 and offset + 2 <= bytes.size() else -1


static func _u32(bytes: PackedByteArray, offset: int) -> int:
	return bytes.decode_u32(offset) if offset >= 0 and offset + 4 <= bytes.size() else -1


static func _crc32(bytes: PackedByteArray) -> int:
	var crc := 0xffffffff
	for byte in bytes:
		crc ^= byte
		for _bit in 8: crc = (crc >> 1) ^ (0xedb88320 if crc & 1 else 0)
	return crc ^ 0xffffffff
