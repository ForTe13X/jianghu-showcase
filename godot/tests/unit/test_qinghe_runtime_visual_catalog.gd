extends GutTest
## Entirely synthetic parser fixtures; never approved artwork or production pins.

const C = preload("res://labs/skeleton_lab/qinghe_runtime_visual_catalog.gd")
const L = preload("res://labs/skeleton_lab/qinghe_runtime_visual_manifest.gd")
const GEO = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
# Closed A38.2 membership. New live places do not extend this historical pack.
const HISTORICAL_BUILDING_IDS: PackedStringArray = [
	"qinghe.yunshang_cloth", "qinghe.huichun_clinic", "qinghe.east_teahouse",
	"qinghe.sihai_inn", "qinghe.post_station", "qinghe.six_doors",
]
const RECIPE := C.ROOT + "evidence/recipe.json"
const EVIDENCE := C.ROOT + "evidence/synthetic-review.txt"
const POLICY := C.ROOT + "evidence/synthetic-policy.txt"
var _seed_fixture: Dictionary


func before_all() -> void:
	_seed_fixture = _make_fixture()


func _hash(bytes: PackedByteArray) -> String:
	var hash := HashingContext.new()
	hash.start(HashingContext.HASH_SHA256)
	hash.update(bytes)
	return hash.finish().hex_encode()


func _json(value: Variant) -> PackedByteArray:
	return JSON.stringify(value).to_utf8_buffer()


func _ref(path: String, bundle: Dictionary) -> Dictionary:
	return {"path": path, "sha256": _hash(bundle[path]), "byte_count": bundle[path].size()}


func _base(id: String, with_pack: bool = true) -> Dictionary:
	var result := {"schema_id": id, "schema_version": 2, "consumer": C.CONSUMER,
		"exact_baseline": {"head_sha": C.HEAD, "tree_sha": C.TREE}}
	if with_pack: result.pack_id = C.PACK
	return result


func _receipt(id: String) -> Dictionary:
	var result := _base(id, false)
	result.merge({"decision_question": C.QUESTION, "stop_line": C.STOP,
		"human_acceptance": "NOT_RUN", "reviewed_on": "2026-09-03T00:00:00Z", "subject_ref": {}})
	return result


func _add_file(f: Dictionary, id: String, width: int, height: int, role: String = "town") -> Dictionary:
	var path: String = C.ROOT + id.replace(".", "/") + ".png"
	var image := Image.create(width, height, false, Image.FORMAT_RGBA8)
	image.fill(Color.TRANSPARENT)
	var n: int = f.candidate.files.size() + 1
	var color := Color(float(50 + n * 3) / 255.0, 0.37, 0.23, 1.0)
	var margin := 8 if width != 32 or height != 48 else 2
	image.fill_rect(Rect2i(margin, margin, width - margin * 2, height - margin * 2), color)
	var png := image.save_png_to_buffer()
	var import_bytes := ("[remap]\nimporter=\"texture\"\n[deps]\nsource_file=\"%s\"\n" % path +
		"[params]\ncompress/mode=0\nmipmaps/generate=false\nprocess/fix_alpha_border=true\n" +
		"process/premult_alpha=false\nprocess/size_limit=0\n").to_utf8_buffer()
	f.bundle[path] = png
	f.bundle[path + ".import"] = import_bytes
	var file := {"id": id, "path": path, "sha256": _hash(png), "byte_count": png.size(),
		"width": width, "height": height, "alpha_mode": "STRAIGHT_WITH_TRANSPARENCY",
		"import_path": path + ".import", "import_sha256": _hash(import_bytes),
		"import_byte_count": import_bytes.size(), "role": role}
	f.candidate.files.append(file)
	f.candidate.source_receipt.runtime_paths.append_array([path, path + ".import"])
	return {"file_id": id, "region": [8, 8, width - 16, height - 16]}


func _binding(f: Dictionary, semantic: String, pointer: String, ref: Dictionary) -> void:
	f.closure.bindings.append({"semantic_key": semantic, "candidate_pointer": pointer,
		"source_ids": ["synthetic.derived"], "derivation_recipe_ref": {},
		"output_file_id": ref.file_id, "output_region": ref.region})


func _make_fixture(include_unadmitted_residence: bool = false) -> Dictionary:
	var candidate := {
		"schema_id": L.SCHEMA_ID, "schema_version": 1, "pack_id": L.PACK_ID,
		"classification": L.CLASSIFICATION, "exact_baseline": {"head_sha": L.BASELINE_HEAD, "tree_sha": L.BASELINE_TREE},
		"consumer": L.CONSUMER, "decision_question": L.DECISION_QUESTION, "stop_line": L.STOP_LINE,
		"runtime_binding_status": "NOT_BOUND", "human_acceptance": "NOT_RUN", "admitted_encounter_ids": [],
		"source_receipt": {"source_locator": "project-authored synthetic parser fixture",
			"retained_source_path": C.SOURCE_PATH, "source_sha256": "", "byte_count": 1,
			"tool_or_author": "synthetic fixture producer", "provenance": "Procedural solid pixels for parser tests only.",
			"ownership_basis": "Synthetic test input, no production authority.", "ownership_limit": "No artwork or gameplay claim.",
			"license": {"name": "Synthetic fixture metadata", "url": "https://example.invalid/fixture",
				"reviewed_on": "2026-09-03", "status": "VERIFIED_FOR_PROJECT_RUNTIME",
				"grant_summary": "Synthetic test only, no release or ownership claim.",
				"restrictions": "No runtime approval, no model training/endorsement; third-party responsibilities remain."},
			"decision_question": L.DECISION_QUESTION, "adopted": true, "rejected": false,
			"runtime_paths": [], "stop_line": L.STOP_LINE},
		"files": [], "terrain_bindings": [], "building_bindings": [], "silhouettes": [],
		"player_animation": {}, "living_icon_bindings": [], "hud_bindings": []}
	var closure := _base("jianghu.qinghe_town_source_closure")
	closure.merge({"classification": "CANONICAL_TOWN_SOURCE_CLOSURE", "coverage_status": "COMPLETE",
		"human_acceptance": "NOT_RUN", "source_bundle_ref": {}, "sources": [], "bindings": [],
		"building_fits": [], "actor_fits": [], "animation_timing": [],
		"eligibility_evidence_refs": [], "fit_evidence_refs": [], "legacy_visual_exclusions": ["legacy_rival_spar_surface"]})
	var f := {"candidate": candidate, "closure": closure, "bundle": {}}
	for i in L.TERRAIN_CATEGORIES.size():
		var category: String = L.TERRAIN_CATEGORIES[i]
		var ref := _add_file(f, "terrain." + category, 32, 32)
		ref.category = category
		candidate.terrain_bindings.append(ref)
		_binding(f, "terrain/" + category, "/terrain_bindings/%d" % i, ref)
	var fixture_building_ids := Array(HISTORICAL_BUILDING_IDS)
	if include_unadmitted_residence:
		# Fully resealed negative control, not an extra production binding.
		fixture_building_ids.append(GEO.SOUTH_RESIDENCE_ID)
	for i in fixture_building_ids.size():
		var building := GEO.building(String(fixture_building_ids[i]))
		var w: int = building.footprint.size.x * 16
		var h: int = building.footprint.size.y * 16
		var entry := {"building_id": building.id, "interiors": []}
		for kind in ["exterior", "roof"]:
			entry[kind] = _add_file(f, "buildings." + building.id.trim_prefix("qinghe.") + "_" + kind, w + 16, h + 16)
			_binding(f, "building/" + building.id + "/" + kind,
				"/building_bindings/%d/%s" % [i, kind], entry[kind])
		for j in building.floors.size():
			var floor_id: String = building.floors[j]
			var ref := _add_file(f, "buildings." + building.id.trim_prefix("qinghe.") + "_" + floor_id, w + 16, h + 16)
			ref.floor_id = floor_id
			entry.interiors.append(ref)
			_binding(f, "building/" + building.id + "/" + floor_id,
				"/building_bindings/%d/interiors/%d" % [i, j], ref)
		candidate.building_bindings.append(entry)
		closure.building_fits.append(_expected_fit(building))
	for i in L.REQUIRED_SILHOUETTES.size():
		var actor: String = L.REQUIRED_SILHOUETTES[i]
		var filename := actor.trim_prefix("npc.qinghe.") + ("_silhouette" if i == 0 else "")
		var ref := _add_file(f, "actors." + filename, 32, 48)
		ref.region = [0, 0, 32, 48]
		ref.actor_id = actor
		ref.role = "player" if i == 0 else "resident"
		candidate.silhouettes.append(ref)
		_binding(f, "silhouette/" + actor, "/silhouettes/%d" % i, ref)
		closure.actor_fits.append({"actor_id": actor, "role": ref.role, "frame_size": [32, 48], "pivot": [16, 44]})
	var player_ref := _add_file(f, "actors.chen_yu_idle_walk", 96, 384, "player_animation")
	candidate.player_animation = {"actor_id": "npc.qinghe.chen_yu", "file_id": player_ref.file_id,
		"frame_width": 32, "frame_height": 48, "pivot": [16, 44], "animations": []}
	for i in 8:
		var id: String = L.REQUIRED_PLAYER_ANIMATIONS[i]
		var entry := {"id": id, "state": "idle" if i < 4 else "walk",
			"direction": L.REQUIRED_DIRECTIONS[i % 4], "row": i,
			"frame_start": 0, "frame_count": 1 if i < 4 else 2}
		candidate.player_animation.animations.append(entry)
		_binding(f, "player_animation/" + id, "/player_animation/animations/%d" % i,
			{"file_id": player_ref.file_id, "region": [0, i * 48, entry.frame_count * 32, 48]})
		closure.animation_timing.append({"animation_id": id, "frame_duration_ms": 0 if i < 4 else 120})
	for i in L.LIVING_ICON_CATEGORIES.size():
		var category: String = L.LIVING_ICON_CATEGORIES[i]
		var ref := _add_file(f, "life." + category, 32, 32)
		ref.category = category
		candidate.living_icon_bindings.append(ref)
		_binding(f, "living/" + category, "/living_icon_bindings/%d" % i, ref)
	for i in L.HUD_STATES.size():
		var state: String = L.HUD_STATES[i]
		var ref := _add_file(f, "hud." + state, 40, 40)
		ref.state = state
		candidate.hud_bindings.append(ref)
		_binding(f, "hud/" + state, "/hud_bindings/%d" % i, ref)
	var archive_members := {"original.txt": "Original synthetic input.".to_utf8_buffer(),
		"derived.txt": "Derived synthetic input; no actual art.".to_utf8_buffer()}
	for member in archive_members:
		var original: bool = member == "original.txt"
		closure.sources.append({"source_id": "synthetic.original" if original else "synthetic.derived",
			"member_path": member, "sha256": _hash(archive_members[member]),
			"byte_count": archive_members[member].size(), "media_type": "text/plain", "width": 0, "height": 0,
			"origin_type": "PROJECT_AUTHORED" if original else "DETERMINISTIC_DERIVATION",
			"source_locator": "synthetic test", "tool_or_author": "fixture producer",
			"provenance": "Test fixture; not a real source receipt.",
			"ancestor_source_ids": [] if original else ["synthetic.original"]})
	f.bundle[C.SOURCE_PATH] = _zip(archive_members)
	f.bundle[RECIPE] = _json({"tool": "Godot 4.6.2 synthetic Image.fill_rect",
		"source_regions": [], "transforms": ["synthetic solid pixels"], "bindings": closure.bindings,
		"script_sha256": "1".repeat(64), "config_sha256": "2".repeat(64)})
	f.bundle[EVIDENCE] = "Synthetic parser evidence only; not independent source, rights or gameplay approval.".to_utf8_buffer()
	f.bundle[POLICY] = "Synthetic project-authored input policy, no historical source claim.".to_utf8_buffer()
	f.subject = _base("jianghu.qinghe_town_admission_subject")
	f.visual = _receipt("jianghu.qinghe_town_source_visual_review")
	f.visual.merge({"reviewer_id": "synthetic.reviewer", "reviewer_role": "INDEPENDENT_VISUAL_REVIEWER",
		"producer_ids": ["synthetic.producer"], "independence_assertion": C.INDEPENDENCE,
		"verdict": "PASS", "criteria": [], "evidence_refs": []})
	for criterion in C.CRITERIA: f.visual.criteria.append({"criterion": criterion, "status": "PASS", "evidence_refs": []})
	f.rights = _receipt("jianghu.qinghe_town_runtime_rights_review")
	f.rights.merge({"reviewer_id": "synthetic.reviewer", "reviewer_role": "INDEPENDENT_RIGHTS_REVIEWER",
		"producer_ids": ["synthetic.producer"], "independence_assertion": C.INDEPENDENCE,
		"status": "VERIFIED_FOR_PROJECT_RUNTIME", "license": candidate.source_receipt.license.duplicate(true),
		"ownership_basis": candidate.source_receipt.ownership_basis, "ownership_limit": candidate.source_receipt.ownership_limit,
		"source_bundle_ref": {}, "source_ids": ["synthetic.original", "synthetic.derived"], "runtime_paths": [],
		"reviewed_payloads": [], "evidence_refs": [], "historical_process_disposition_ref": {}})
	f.adoption = _receipt("jianghu.qinghe_town_adoption")
	f.adoption.merge({"decision_maker_id": "coordinator/root", "adopted": true, "rejected": false,
		"visual_review_ref": {}, "rights_review_ref": {}, "runtime_paths": [],
		"restrictions": "Synthetic parser fixture; no real admission or Human Acceptance."})
	f.catalog = _base("jianghu.qinghe_town_admitted_catalog")
	f.catalog.merge({"classification": "ADMITTED_TOWN_CATALOG", "decision_question": C.QUESTION,
		"stop_line": C.STOP, "runtime_binding_status": "ADMITTED_NOT_BOUND", "human_acceptance": "NOT_RUN",
		"admitted_encounter_ids": [], "subject_ref": {}, "visual_review_ref": {}, "rights_review_ref": {}, "adoption_ref": {}})
	_seal(f)
	return f


func _expected_fit(entry: Dictionary) -> Dictionary:
	var r: Rect2i = entry.footprint
	var d: Vector2i = entry.door_cell
	var floors := []
	for id in entry.floors:
		var partitions := []
		for p in entry.partitions[id]: partitions.append([p.position.x, p.position.y, p.size.x, p.size.y])
		floors.append({"floor_id": id, "partition_rects_cells": partitions,
			"reachable_cell_count": entry.expected_reachable[id]})
	var stair: Variant = null
	if entry.has("stair_cell"): stair = [entry.stair_cell.x, entry.stair_cell.y]
	return {"building_id": entry.id, "world_rect": [r.position.x * 16, r.position.y * 16, r.size.x * 16, r.size.y * 16],
		"door_cell": [d.x, d.y], "door_world_rect": [d.x * 16, d.y * 16, 16, 16],
		"door_local_rect": [(d.x - r.position.x) * 16, (d.y - r.position.y) * 16, 16, 16],
		"door_edge": "north" if d.y == r.position.y else "south", "stair_cell": stair, "floors": floors,
		"component_region_origin": [8, 8], "component_pivot": [0, 0], "scale": [1, 1],
		"roof_required_opaque_rect_local": [16, 16, r.size.x * 16 - 32, r.size.y * 16 - 32]}


func _seal(f: Dictionary) -> void:
	var b: Dictionary = f.bundle
	f.candidate.source_receipt.source_sha256 = _hash(b[C.SOURCE_PATH])
	f.candidate.source_receipt.byte_count = b[C.SOURCE_PATH].size()
	b[C.CANDIDATE_PATH] = _json(f.candidate)
	f.closure.source_bundle_ref = _ref(C.SOURCE_PATH, b)
	for binding in f.closure.bindings: binding.derivation_recipe_ref = _ref(RECIPE, b)
	f.closure.eligibility_evidence_refs = [_ref(EVIDENCE, b)]
	f.closure.fit_evidence_refs = [_ref(EVIDENCE, b)]
	b[C.CLOSURE_PATH] = _json(f.closure)
	var paths: Array = b.keys()
	paths.sort()
	var payloads := []
	for path in paths:
		if path not in [C.SUBJECT_PATH, C.VISUAL_PATH, C.RIGHTS_PATH, C.ADOPTION_PATH, C.CATALOG_PATH]:
			payloads.append(_ref(path, b))
	f.subject.merge({"legacy_candidate_ref": _ref(C.CANDIDATE_PATH, b),
		"source_closure_ref": _ref(C.CLOSURE_PATH, b), "payloads": payloads}, true)
	b[C.SUBJECT_PATH] = _json(f.subject)
	for doc in [f.visual, f.rights, f.adoption]: doc.subject_ref = _ref(C.SUBJECT_PATH, b)
	for criterion in f.visual.criteria: criterion.evidence_refs = [_ref(EVIDENCE, b)]
	f.visual.evidence_refs = [_ref(EVIDENCE, b)]
	f.rights.source_bundle_ref = _ref(C.SOURCE_PATH, b)
	f.rights.runtime_paths = f.candidate.source_receipt.runtime_paths.duplicate()
	f.rights.reviewed_payloads = payloads.duplicate(true)
	f.rights.evidence_refs = [_ref(EVIDENCE, b)]
	f.rights.historical_process_disposition_ref = _ref(POLICY, b)
	b[C.VISUAL_PATH] = _json(f.visual)
	b[C.RIGHTS_PATH] = _json(f.rights)
	f.adoption.visual_review_ref = _ref(C.VISUAL_PATH, b)
	f.adoption.rights_review_ref = _ref(C.RIGHTS_PATH, b)
	f.adoption.runtime_paths = f.candidate.source_receipt.runtime_paths.duplicate()
	b[C.ADOPTION_PATH] = _json(f.adoption)
	f.catalog.subject_ref = _ref(C.SUBJECT_PATH, b)
	f.catalog.visual_review_ref = _ref(C.VISUAL_PATH, b)
	f.catalog.rights_review_ref = _ref(C.RIGHTS_PATH, b)
	f.catalog.adoption_ref = _ref(C.ADOPTION_PATH, b)
	b[C.CATALOG_PATH] = _json(f.catalog)


func _crc(bytes: PackedByteArray) -> int:
	var result := 0xffffffff
	for byte in bytes:
		result ^= byte
		for _bit in 8:
			if result & 1: result = (result >> 1) ^ 0xedb88320
			else: result >>= 1
	return result ^ 0xffffffff


func _zip(members: Dictionary, method: int = 0, descriptor: bool = false) -> PackedByteArray:
	var data := PackedByteArray()
	var central := PackedByteArray()
	for name in members:
		var original: PackedByteArray = members[name]
		var compressed := original
		if method == 8:
			var gz: PackedByteArray = original.compress(FileAccess.COMPRESSION_GZIP)
			compressed = gz.slice(10, gz.size() - 8)
		var name_bytes: PackedByteArray = name.to_utf8_buffer()
		var local := PackedByteArray()
		local.resize(30)
		local.encode_u32(0, 0x04034b50)
		local.encode_u16(4, 20)
		local.encode_u16(6, 8 if descriptor else 0)
		local.encode_u16(8, method)
		if not descriptor:
			local.encode_u32(14, _crc(original))
			local.encode_u32(18, compressed.size())
			local.encode_u32(22, original.size())
		local.encode_u16(26, name_bytes.size())
		var cd := PackedByteArray()
		cd.resize(46)
		cd.encode_u32(0, 0x02014b50)
		cd.encode_u16(4, 20)
		cd.encode_u16(6, 20)
		cd.encode_u16(8, 8 if descriptor else 0)
		cd.encode_u16(10, method)
		cd.encode_u32(16, _crc(original))
		cd.encode_u32(20, compressed.size())
		cd.encode_u32(24, original.size())
		cd.encode_u16(28, name_bytes.size())
		cd.encode_u32(42, data.size())
		cd.append_array(name_bytes)
		central.append_array(cd)
		data.append_array(local)
		data.append_array(name_bytes)
		data.append_array(compressed)
		if descriptor:
			var tail := PackedByteArray()
			tail.resize(16)
			tail.encode_u32(0, 0x08074b50)
			tail.encode_u32(4, _crc(original))
			tail.encode_u32(8, compressed.size())
			tail.encode_u32(12, original.size())
			data.append_array(tail)
	var eocd := PackedByteArray()
	eocd.resize(22)
	eocd.encode_u32(0, 0x06054b50)
	eocd.encode_u16(8, members.size())
	eocd.encode_u16(10, members.size())
	eocd.encode_u32(12, central.size())
	eocd.encode_u32(16, data.size())
	data.append_array(central)
	data.append_array(eocd)
	return data


func _fixture() -> Dictionary:
	return _seed_fixture.duplicate(true)


func _errors(f: Dictionary) -> PackedStringArray:
	var bytes: PackedByteArray = f.bundle[C.CATALOG_PATH]
	return C.validate_bundle(bytes, _hash(bytes), f.bundle)


func _reject(f: Dictionary, needle: String = "") -> void:
	var errors := _errors(f)
	assert_false(errors.is_empty(), "malformed synthetic bundle must reject: " + needle)
	if not needle.is_empty():
		assert_true("\n".join(errors).contains(needle), "expected " + needle + " in " + str(errors))


func test_full_synthetic_bundle_is_pure_not_production_authority() -> void:
	var f := _fixture()
	var before := f.duplicate(true)
	assert_eq(_errors(f), PackedStringArray())
	assert_eq(f, before, "metadata and all input bytes unchanged")
	var bad := f.duplicate(true)
	bad.bundle.erase(EVIDENCE)
	assert_eq(_errors(bad), _errors(bad), "error ordering is deterministic")
	assert_eq(f.closure.bindings.size(), 57)
	# Validate the actual JSON candidate, whose keys are strings. The in-memory
	# fixture also contains StringName keys from GDScript layout constants.
	var legacy_json: Dictionary = JSON.parse_string(f.bundle[C.CANDIDATE_PATH].get_string_from_utf8())
	assert_eq(L.validate_dict(legacy_json, true, f.bundle), PackedStringArray())
	assert_eq(C.APPROVED_CATALOG_SHA256, "")
	for path in [C.CATALOG_PATH, "res://wrong.json", "https://example.invalid", ""]:
		for pin in ["", _hash(f.bundle[C.CATALOG_PATH]), "0".repeat(64)]:
			var result := C.load_verified(path, pin)
			assert_eq(result.keys(), ["ok", "status", "errors", "catalog"])
			assert_false(result.ok)
			assert_eq(result.status, "REJECTED")
			assert_false(result.errors.is_empty())
			assert_eq(result.catalog, {})


func test_historical_pack_membership_stays_six_buildings_and_eight_floors() -> void:
	assert_eq(Array(L.REQUIRED_BUILDINGS), Array(HISTORICAL_BUILDING_IDS))
	var f := _fixture()
	var ids: Array[String] = []
	var floor_count := 0
	for binding: Dictionary in f.candidate.building_bindings:
		ids.append(String(binding.building_id))
		floor_count += (binding.interiors as Array).size()
	assert_eq(ids, Array(HISTORICAL_BUILDING_IDS))
	assert_eq(floor_count, 8)
	assert_eq(f.closure.building_fits.size(), 6)
	assert_eq(f.closure.bindings.size(), 57)
	assert_eq(_errors(f), PackedStringArray())
	var injected := _make_fixture(true)
	assert_eq(injected.candidate.building_bindings.size(), 7,
		"the negative control really adds the live residence and its own files")
	assert_eq(String(injected.candidate.building_bindings[6].building_id), GEO.SOUTH_RESIDENCE_ID)
	assert_eq(injected.candidate.building_bindings[6].interiors.size(), 1)
	_reject(injected, "exact six Qinghe buildings")


func test_new_residence_is_live_geometry_without_historical_pack_admission() -> void:
	var residence := GEO.building(GEO.SOUTH_RESIDENCE_ID)
	assert_false(residence.is_empty())
	assert_eq(residence.floors, [GEO.FLOOR_1])
	var live_ids: Array[String] = []
	var live_floor_count := 0
	for building: Dictionary in GEO.BUILDINGS:
		live_ids.append(String(building.id))
		live_floor_count += (building.floors as Array).size()
	assert_has(live_ids, GEO.SOUTH_RESIDENCE_ID)
	assert_eq(live_floor_count, 9)
	assert_does_not_have(Array(HISTORICAL_BUILDING_IDS), GEO.SOUTH_RESIDENCE_ID)
	assert_false(GEO.is_solid(GEO.pixel_cell(GEO.interior_spawn(residence)),
		GEO.SOUTH_RESIDENCE_ID, GEO.FLOOR_1), "the separate live residence still has a legal entrance")
	# The existing geometry/flood test below continues to cover every live
	# building, including the residence's87reachable cells; it is not narrowed.


func test_catalog_pins_schema_types_and_nonfinite_json_reject() -> void:
	for pair in [["schema_id", L.SCHEMA_ID], ["schema_version", 1], ["schema_version", "2"],
		["schema_version", true], ["classification", L.CLASSIFICATION], ["consumer", L.CONSUMER],
		["human_acceptance", "PASS"], ["runtime_binding_status", "BOUND"],
		["admitted_encounter_ids", ["battle"]], ["stop_line", "none"]]:
		var f := _fixture()
		f.catalog[pair[0]] = pair[1]
		_seal(f)
		_reject(f)
	var f := _fixture()
	assert_false(C.validate_bundle(f.bundle[C.CATALOG_PATH], "", f.bundle).is_empty())
	for raw in ['{"a":1,"a":2}', '{"a":{"x":1,"\\u0078":2}}',
		'{"a":NaN}', '{"a":1e999}', '{"a":01}', '{"a":1,}', '{"a":"bad\n"}',
		'{"a":"\\ud800"}', '{"a":"\\udc00"}']:
		var errors := PackedStringArray()
		C._json_value(raw.to_utf8_buffer(), "fixture", errors)
		assert_false(errors.is_empty(), raw)
	for raw in [PackedByteArray([0xff]), PackedByteArray([0xc0, 0xaf]),
		PackedByteArray([0xed, 0xa0, 0x80]), PackedByteArray([0xf4, 0x90, 0x80, 0x80])]:
		var errors := PackedStringArray()
		C._json_value(raw, "utf8 fixture", errors)
		assert_true("\n".join(errors).contains("malformed UTF-8"))


func test_unicode_hex_rejections_are_clean_and_surrogate_pairs_remain_valid() -> void:
	# Any Godot ERROR/SCRIPT ERROR in this test is a regression, even on exit 0.
	for digits in ["zzzz", "z000", "0z00", "00z0", "000z", "-123", " 123"]:
		for raw in ['{"a":"\\u%s"}' % digits, '{"a":"\\ud800\\u%s"}' % digits]:
			var errors := PackedStringArray()
			C._json_value(raw.to_utf8_buffer(), "unicode regression", errors)
			assert_false(errors.is_empty(), raw)
	for raw in ['{"a":"\\ud83d\\ude00"}', '{"a":"\\ud800\\udc00"}', '{"a":"\\uDBFF\\uDFFF"}']:
		var errors := PackedStringArray()
		var value: Variant = C._json_value(raw.to_utf8_buffer(), "paired surrogate", errors)
		assert_eq(errors, PackedStringArray(), raw)
		assert_eq(value.a.length(), 1)
	var duplicate_errors := PackedStringArray()
	C._json_value('{"a":1,"\\u0061":2}'.to_utf8_buffer(), "duplicate escaped key", duplicate_errors)
	assert_false(duplicate_errors.is_empty())


func test_static_and_animation_reference_aliases_reject_before_legacy_lookup() -> void:
	for kind in ["terrain", "living", "hud", "silhouette", "exterior", "roof", "floor", "animation"]:
		for spelling in ["upper", "mixed", "absent"]:
			var f := _fixture()
			var entry: Dictionary
			match kind:
				"terrain": entry = f.candidate.terrain_bindings[0]
				"living": entry = f.candidate.living_icon_bindings[0]
				"hud": entry = f.candidate.hud_bindings[0]
				"silhouette": entry = f.candidate.silhouettes[0]
				"exterior": entry = f.candidate.building_bindings[0].exterior
				"roof": entry = f.candidate.building_bindings[0].roof
				"floor": entry = f.candidate.building_bindings[0].interiors[0]
				"animation": entry = f.candidate.player_animation
			var old_id: String = entry.file_id
			entry.file_id = old_id.to_upper() if spelling == "upper" else old_id.left(1).to_upper() + old_id.substr(1)
			if spelling == "absent": entry.file_id = "absent.file"
			for binding in f.closure.bindings:
				if binding.output_file_id == old_id: binding.output_file_id = entry.file_id
			_seal(f)
			var before := f.duplicate(true)
			var errors := _errors(f)
			assert_false(errors.is_empty(), kind + "/" + spelling)
			assert_true("\n".join(errors).contains("exact file_id"), str(errors))
			assert_eq(errors, _errors(f), "stable public rejection")
			assert_eq(f, before, "rejection must not normalize or mutate input")
	# Guard remains fail-closed even if a later caller skips the public preflight.
	for bad_id in ["TERRAIN.TERRAIN", "absent.file", 1, null]:
		var errors := PackedStringArray()
		var file := C._region_geometry({"file_id": bad_id, "region": [8, 8, 16, 16]},
			{}, {}, [8, 8, 16, 16], [32, 32], "guard regression", errors)
		assert_eq(file, {})
		assert_false(errors.is_empty())


func test_all_padded_non_actor_gutters_reject_single_opaque_or_partial_pixels() -> void:
	for size in [Vector2i(32, 32), Vector2i(40, 40), Vector2i(256, 256)]:
		var image := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)
		var region := Rect2i(8, 8, size.x - 16, size.y - 16)
		image.fill(Color.TRANSPARENT)
		image.fill_rect(region, Color.WHITE)
		assert_true(C._transparent_gutter(image, region), "complete transparent gutter")
		var points := [Vector2i(0, 0), Vector2i(size.x - 1, 0),
			Vector2i(0, size.y - 1), size - Vector2i.ONE,
			Vector2i(size.x / 2, 0), Vector2i(size.x / 2, size.y - 1),
			Vector2i(0, size.y / 2), Vector2i(size.x - 1, size.y / 2),
			Vector2i(7, 8), Vector2i(8, 7), Vector2i(size.x - 8, 8), Vector2i(8, size.y - 8)]
		for point in points:
			for alpha in [1.0 / 255.0, 128.0 / 255.0, 1.0]:
				image.set_pixelv(point, Color(1, 1, 1, alpha))
				assert_false(C._transparent_gutter(image, region), str(size) + "/" + str(point) + "/" + str(alpha))
				image.set_pixelv(point, Color.TRANSPARENT)
		assert_true(C._transparent_gutter(image, region), "restored transparent gutter")
	# R1 independent reproductions, plus both building shell and floor families,
	# must reject through the full public hash graph, not just the pixel helper.
	for id in ["terrain.terrain", "buildings.sihai_inn_exterior", "buildings.sihai_inn_roof",
		"buildings.sihai_inn_floor_1", "buildings.sihai_inn_floor_2", "life.food", "hud.normal"]:
		var f := _fixture()
		for file in f.candidate.files:
			if file.id != id: continue
			var image := Image.new()
			assert_eq(image.load_png_from_buffer(f.bundle[file.path]), OK)
			image.set_pixel(0, 0, Color(1, 1, 1, 1.0 / 255.0))
			f.bundle[file.path] = image.save_png_to_buffer()
			file.sha256 = _hash(f.bundle[file.path])
			file.byte_count = f.bundle[file.path].size()
		_seal(f)
		_reject(f, "every gutter pixel must be alpha 0")


func test_visual_and_rights_reviewer_producer_case_aliases_reject() -> void:
	for name in ["visual", "rights"]:
		for spelling in ["SYNTHETIC.PRODUCER", "Synthetic.Producer", "reverse"]:
			var f := _fixture()
			f[name].reviewer_id = spelling
			if spelling == "reverse":
				f[name].reviewer_id = "synthetic.producer"
				f[name].producer_ids = ["SYNTHETIC.PRODUCER"]
			_seal(f)
			_reject(f, name + ": reviewer is a producer")


func test_full_graph_membership_hashes_ref_order_and_missing_overrides_reject() -> void:
	for path in [C.CANDIDATE_PATH, C.CLOSURE_PATH, C.SOURCE_PATH, RECIPE, EVIDENCE,
		C.VISUAL_PATH, C.RIGHTS_PATH, C.ADOPTION_PATH, _seed_fixture.candidate.files[0].path,
		_seed_fixture.candidate.files[0].import_path]:
		var missing := _fixture()
		missing.bundle.erase(path)
		_reject(missing)
		var wrong_type := _fixture()
		wrong_type.bundle[path] = "not bytes"
		_reject(wrong_type, "PackedByteArray")
		var drift := _fixture()
		drift.bundle[path] = "changed bytes".to_utf8_buffer()
		_reject(drift)
	for suffix in ["cache.tmp", ".hidden", "catalog.json.sha256", "../escape", "UPPER.png", "a//b", "a%2fb"]:
		var extra := _fixture()
		extra.bundle[C.ROOT + suffix] = PackedByteArray([1])
		_reject(extra)
	var unused := _fixture()
	unused.bundle[C.ROOT + "unused.txt"] = PackedByteArray([1])
	_seal(unused)
	_reject(unused, "unreferenced")


func test_legacy_pins_and_disk_fallback_are_not_upgraded_or_reachable() -> void:
	for pair in [["consumer", C.CONSUMER], ["runtime_binding_status", "ADMITTED_NOT_BOUND"],
		["battle_cues", []], ["source_receipt", false], ["player_animation", []]]:
		var f := _fixture()
		f.candidate[pair[0]] = pair[1]
		if pair[0] == "source_receipt":
			f.bundle[C.CANDIDATE_PATH] = _json(f.candidate)
			f.subject.legacy_candidate_ref = _ref(C.CANDIDATE_PATH, f.bundle)
			var errors := PackedStringArray()
			C._legacy_preflight(f.candidate, {}, f.bundle, errors)
			assert_false(errors.is_empty())
		else:
			_seal(f)
			_reject(f)
	var f := _fixture()
	f.candidate.files[0].path = "res://labs/skeleton_lab/assets/qinghe_visual_v2/manifest.json"
	var errors := PackedStringArray()
	C._legacy_preflight(f.candidate, {}, f.bundle, errors)
	assert_true("\n".join(errors).contains("missing PackedByteArray"))
	var legacy_bytes := _json(_seed_fixture.candidate)
	assert_false(C.validate_bundle(legacy_bytes, _hash(legacy_bytes), {C.CATALOG_PATH: legacy_bytes}).is_empty())
	assert_false(L.validate_dict(_seed_fixture.catalog, true, _seed_fixture.bundle).is_empty())


func test_closed_binding_order_aliases_floor_and_layout_geometry_reject() -> void:
	for kind in ["omit", "duplicate", "reorder", "alias", "pointer", "region", "source"]:
		var f := _fixture()
		match kind:
			"omit": f.closure.bindings.remove_at(5)
			"duplicate": f.closure.bindings[1] = f.closure.bindings[0].duplicate(true)
			"reorder": f.closure.bindings.reverse()
			"alias": f.closure.bindings[6].semantic_key = "building/qinghe.food_shop/exterior"
			"pointer": f.closure.bindings[0].candidate_pointer = "/files/0"
			"region": f.closure.bindings[0].output_region = [0, 0, 16, 16]
			"source": f.closure.bindings[0].source_ids = ["absent"]
		_seal(f)
		_reject(f)
	for field in ["world_rect", "door_cell", "door_local_rect", "scale", "stair_cell",
		"roof_required_opaque_rect_local", "component_region_origin"]:
		var f := _fixture()
		f.closure.building_fits[3][field] = [0, 0]
		_seal(f)
		_reject(f, "layout")
	var missing_floor := _fixture()
	missing_floor.candidate.building_bindings[3].interiors.remove_at(1)
	_seal(missing_floor)
	_reject(missing_floor, "used-floor")


func test_roof_opacity_floor_substitution_and_animation_timing_reject() -> void:
	var f := _fixture()
	var roof_id: String = f.candidate.building_bindings[3].roof.file_id
	for file in f.candidate.files:
		if file.id != roof_id: continue
		var image := Image.new()
		image.load_png_from_buffer(f.bundle[file.path])
		image.set_pixel(24, 24, Color.TRANSPARENT)
		f.bundle[file.path] = image.save_png_to_buffer()
		file.sha256 = _hash(f.bundle[file.path])
		file.byte_count = f.bundle[file.path].size()
	_seal(f)
	_reject(f, "alpha 255")
	for kind in ["one_walk", "idle_count", "overlap", "pivot", "timing", "missing"]:
		var bad := _fixture()
		match kind:
			"one_walk": bad.candidate.player_animation.animations[4].frame_count = 1
			"idle_count": bad.candidate.player_animation.animations[0].frame_count = 2
			"overlap": bad.candidate.player_animation.animations[4].row = 0
			"pivot": bad.candidate.player_animation.pivot = [16, 43]
			"timing": bad.closure.animation_timing[4].frame_duration_ms = 121
			"missing": bad.candidate.player_animation.animations.remove_at(7)
		_seal(bad)
		_reject(bad)


func test_sources_zip_ancestry_bytes_and_archive_names_reject() -> void:
	for kind in ["cycle", "missing", "wrong_hash", "bad_media", "zero_size", "id_alias"]:
		var f := _fixture()
		match kind:
			"cycle": f.closure.sources[0].ancestor_source_ids = ["synthetic.derived"]
			"missing": f.closure.sources[1].ancestor_source_ids = ["absent"]
			"wrong_hash": f.closure.sources[0].sha256 = "0".repeat(64)
			"bad_media": f.closure.sources[0].media_type = "image/jpeg"
			"zero_size": f.closure.sources[0].byte_count = 0
			"id_alias": f.closure.sources[0].source_id = "SYNTHETIC.original"
		_seal(f)
		_reject(f, "source")
	for archive in [PackedByteArray([1, 2]), _zip({"../escape": PackedByteArray([1])}),
		_zip({"Original.txt": PackedByteArray([1]), "original.txt": PackedByteArray([1])}),
		_zip({"original.txt": PackedByteArray([1]), "derived.txt": PackedByteArray([2]), "extra": PackedByteArray([3])})]:
		var f := _fixture()
		f.bundle[C.SOURCE_PATH] = archive
		_seal(f)
		_reject(f, "zip")


func test_in_memory_stored_deflate_and_descriptor_zip_variants_pass() -> void:
	var members := {"a.txt": "plain fixture text".to_utf8_buffer(), "b.txt": "second source".to_utf8_buffer()}
	var expected := {}
	for name in members: expected[name] = {"byte_count": members[name].size()}
	for method in [0, 8]:
		for descriptor in [false, true]:
			var errors := PackedStringArray()
			assert_eq(C._zip(_zip(members, method, descriptor), expected, errors), members)
			assert_eq(errors, PackedStringArray())


func test_independent_review_criteria_receipts_and_adoption_reject() -> void:
	for which in ["visual", "rights", "adoption"]:
		for field in ["consumer", "human_acceptance", "decision_question", "reviewed_on"]:
			var f := _fixture()
			f[which][field] = "bad"
			_seal(f)
			_reject(f)
	for kind in ["producer", "pending", "criteria", "source_subset", "license",
		"self_adoption", "rejected", "unknown", "independence"]:
		var f := _fixture()
		match kind:
			"producer": f.visual.reviewer_id = "synthetic.producer"
			"pending": f.rights.status = "PENDING"
			"criteria": f.visual.criteria.remove_at(0)
			"source_subset": f.rights.source_ids = ["synthetic.original"]
			"license": f.rights.license.reviewed_on = "2026-02-30"
			"self_adoption": f.adoption.decision_maker_id = "synthetic.producer"
			"rejected": f.adoption.rejected = true
			"unknown": f.rights.trust_me = true
			"independence": f.visual.independence_assertion = "SELF_REVIEW"
		_seal(f)
		_reject(f)


func test_geometry_records_match_unchanged_collision_authority() -> void:
	assert_eq(_seed_fixture.closure.building_fits[3].door_local_rect, [112, 0, 16, 16])
	for building in GEO.BUILDINGS:
		for floor_id in building.floors:
			var entry: Vector2i = building.stair_cell if floor_id == "floor_2" else building.door_cell
			var queue := [entry]
			var seen := {entry: true}
			var cursor := 0
			while cursor < queue.size():
				var cell: Vector2i = queue[cursor]
				cursor += 1
				for delta in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
					var next: Vector2i = cell + delta
					if not seen.has(next) and not GEO.is_solid(next, building.id, floor_id):
						seen[next] = true
						queue.append(next)
			assert_eq(seen.size(), building.expected_reachable[floor_id])


func _repack_receipts(f: Dictionary) -> void:
	f.bundle[C.VISUAL_PATH] = _json(f.visual)
	f.bundle[C.RIGHTS_PATH] = _json(f.rights)
	f.adoption.visual_review_ref = _ref(C.VISUAL_PATH, f.bundle)
	f.adoption.rights_review_ref = _ref(C.RIGHTS_PATH, f.bundle)
	f.bundle[C.ADOPTION_PATH] = _json(f.adoption)
	f.catalog.visual_review_ref = _ref(C.VISUAL_PATH, f.bundle)
	f.catalog.rights_review_ref = _ref(C.RIGHTS_PATH, f.bundle)
	f.catalog.adoption_ref = _ref(C.ADOPTION_PATH, f.bundle)
	f.bundle[C.CATALOG_PATH] = _json(f.catalog)


func test_review_hash_graph_order_disposition_and_evidence_cannot_be_spoofed() -> void:
	for kind in ["runtime_order", "payload_order", "subject_hash", "subject_count",
		"missing_evidence", "wrong_disposition", "criterion_evidence", "wrong_baseline"]:
		var f := _fixture()
		match kind:
			"runtime_order": f.rights.runtime_paths.reverse()
			"payload_order": f.rights.reviewed_payloads.reverse()
			"subject_hash": f.visual.subject_ref.sha256 = "0".repeat(64)
			"subject_count": f.rights.subject_ref.byte_count += 1
			"missing_evidence": f.rights.evidence_refs = []
			"wrong_disposition": f.rights.historical_process_disposition_ref = {}
			"criterion_evidence": f.visual.criteria[0].evidence_refs = []
			"wrong_baseline": f.visual.exact_baseline.head_sha = L.BASELINE_HEAD
		_repack_receipts(f)
		_reject(f)


func test_every_closed_object_rejects_unknown_missing_and_wrong_field_types() -> void:
	# Structural oracle across all nested shapes, independently of expensive PNG checks.
	for name in C.SHAPES:
		var sample := {}
		for field in C.SHAPES[name].split(" "):
			var parts: PackedStringArray = field.split(":")
			var kind: String = parts[1] if parts.size() == 2 else "s"
			match kind:
				"s": sample[parts[0]] = "fixture"
				"i", "p": sample[parts[0]] = 1
				"b": sample[parts[0]] = true
				"a": sample[parts[0]] = []
				"o": sample[parts[0]] = {}
				"n": sample[parts[0]] = null
		var errors := PackedStringArray()
		assert_true(C._shape(sample, name, name, errors))
		assert_eq(errors, PackedStringArray())
		var extra := sample.duplicate(true)
		extra.extra_key = true
		assert_false(C._shape(extra, name, name, PackedStringArray()))
		for key in sample:
			var missing := sample.duplicate(true)
			missing.erase(key)
			assert_false(C._shape(missing, name, name, PackedStringArray()), name + "." + key)
			var wrong := sample.duplicate(true)
			wrong[key] = false if typeof(sample[key]) != TYPE_BOOL else "true"
			assert_false(C._shape(wrong, name, name, PackedStringArray()), name + "." + key)


func test_zip_duplicate_encrypted_symlink_crc_and_local_conflicts_reject() -> void:
	var members := {"aa.txt": PackedByteArray([1]), "bb.txt": PackedByteArray([2])}
	var expected := {"aa.txt": {"byte_count": 1}, "bb.txt": {"byte_count": 1}}
	var archive := _zip(members)
	var central := archive.decode_u32(archive.size() - 6)
	for kind in ["encrypted", "symlink", "reparse", "local_method", "crc", "offset", "duplicate"]:
		var bad := archive.duplicate()
		match kind:
			"encrypted": bad.encode_u16(central + 8, 1)
			"symlink": bad.encode_u32(central + 38, 0xa000 << 16)
			"reparse": bad.encode_u32(central + 38, 0x400)
			"local_method": bad.encode_u16(8, 8)
			"crc": bad.encode_u32(central + 16, 0)
			"offset": bad.encode_u32(central + 42, 1)
			"duplicate":
				var second := central + 46 + 6
				bad[second + 46] = 97
				bad[second + 47] = 97
		var errors := PackedStringArray()
		C._zip(bad, expected, errors)
		assert_false(errors.is_empty(), kind)


func test_identical_floor_bytes_and_bad_import_policy_reject() -> void:
	var f := _fixture()
	var first_id: String = f.candidate.building_bindings[3].interiors[0].file_id
	var second_id: String = f.candidate.building_bindings[3].interiors[1].file_id
	var first: Dictionary
	var second: Dictionary
	for file in f.candidate.files:
		if file.id == first_id: first = file
		if file.id == second_id: second = file
	f.bundle[second.path] = f.bundle[first.path].duplicate()
	second.sha256 = first.sha256
	second.byte_count = first.byte_count
	_seal(f)
	_reject(f, "substitution")
	var bad := _fixture()
	var file: Dictionary = bad.candidate.files[0]
	bad.bundle[file.import_path] = bad.bundle[file.import_path].get_string_from_utf8().replace(
		"compress/mode=0", "compress/mode=1").to_utf8_buffer()
	file.import_sha256 = _hash(bad.bundle[file.import_path])
	file.import_byte_count = bad.bundle[file.import_path].size()
	_seal(bad)
	_reject(bad, "import policy")


func test_wrong_catalog_bundle_types_reject_without_cross_type_comparison() -> void:
	var bytes := "{}".to_utf8_buffer()
	for value in [null, 0, false, {}, [], "{}", 1.0, PackedStringArray()]:
		var bundle := {C.CATALOG_PATH: value}
		var before := bundle.duplicate(true)
		var errors := C.validate_bundle(bytes, _hash(bytes), bundle)
		assert_false(errors.is_empty(), "invalid catalog member must never return success")
		assert_eq(bundle, before, "rejection preserves input")
	assert_false(C.validate_bundle(bytes, _hash(bytes), {}).is_empty(), "missing catalog member rejects")


func test_malformed_rights_hashes_reject_without_script_errors() -> void:
	for kind in ["disposition", "evidence"]:
		var f := _fixture()
		f.rights.historical_process_disposition_ref.sha256 = []
		if kind == "evidence":
			f.rights.historical_process_disposition_ref.sha256 = C.DISPOSITION_HASH
			f.rights.evidence_refs[0].sha256 = []
		_repack_receipts(f)
		var bytes: PackedByteArray = f.bundle[C.CATALOG_PATH]
		assert_false(C.validate_bundle(bytes, _hash(bytes), f.bundle).is_empty())
