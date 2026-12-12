extends GutTest

const Schema = preload("res://labs/skeleton_lab/qinghe_town_environment_schema.gd")
const ROOT := "res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/"
const FLOOR_LEDGER_SHA256 := "7ce68ebbfe9de519f34ae5fad6bdd15171f88cf5d8b8479da32af21b74ac6fd2"
const EXPECTED_STOP_LINE := "Presentation assets only; do not infer collision, interaction, state, save, RNG, simulation, runtime admission, gameplay completion, or Human Acceptance."
const CANONICAL_EXTENSION_BYTES := 33401
const CANONICAL_EXTENSION_SHA256 := "036e3f85b8374816935522e856d3db98814874e140ea823be53977c1f1e6e407"
const CANONICAL_EXTENSION_GZIP_B64 := \
	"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"
const ADAM7_PASSES := [[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4],
	[0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]]

# Independent packet-derived file witness. Fixture construction never reads the
# production validator's FILE_ROWS or expected-value generators.
const FILE_ROWS := [
	["wang_terrain_nesw16", "terrain/wang/terrain_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_road_nesw16", "terrain/wang/road_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_water_nesw16", "terrain/wang/water_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_wall_nesw16", "terrain/wang/wall_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_interior_nesw16", "terrain/wang/interior_nesw16.png", 80, 80,
		"TOWN_WANG_ATLAS"],
	["connector_door_transitions", "terrain/connectors/door_transitions.png", 80, 32,
		"TOWN_CONNECTOR_ATLAS"],
	["prop_notice_board_blank", "props/notice_board_blank.png", 32, 32,
		"TOWN_MODULAR_PROP"],
	["prop_market_stall", "props/market_stall.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_cart", "props/cart.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_lantern", "props/lantern.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_crates", "props/crates.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_sacks", "props/sacks.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_barrel", "props/barrel.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_fence_post", "props/fence_post.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_tree", "props/tree.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_shrub", "props/shrub.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_sign_yunshang_cloth", "props/sign_yunshang_cloth.png", 32, 32,
		"TOWN_MODULAR_PROP"],
	["prop_sign_huichun_clinic", "props/sign_huichun_clinic.png", 32, 32,
		"TOWN_MODULAR_PROP"],
	["prop_sign_east_teahouse", "props/sign_east_teahouse.png", 32, 32,
		"TOWN_MODULAR_PROP"],
	["prop_sign_sihai_inn", "props/sign_sihai_inn.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_sign_post_station", "props/sign_post_station.png", 32, 32,
		"TOWN_MODULAR_PROP"],
	["prop_sign_six_doors", "props/sign_six_doors.png", 32, 32, "TOWN_MODULAR_PROP"],
]
const WANG_CATEGORIES := ["terrain", "road", "water", "wall", "interior"]
const CONNECTOR_IDS := ["town_connector.door_exterior_south",
	"town_connector.door_interior_south", "town_connector.door_exterior_north",
	"town_connector.door_interior_north"]
const RUNTIME_PROP_SUFFIXES := ["notice_board_blank", "market_stall", "cart", "lantern",
	"crates", "sacks", "barrel", "fence_post", "tree", "shrub", "sign_yunshang_cloth",
	"sign_huichun_clinic", "sign_east_teahouse", "sign_sihai_inn", "sign_post_station",
	"sign_six_doors"]

var _canonical_template := {}
const FLOOR_LEDGER_GZIP_B64 := \
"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" + \
"+F8W3v3x7n8AywzMruxBAAA="


func _floor_bytes() -> PackedByteArray:
	var zipped := Marshalls.base64_to_raw(FLOOR_LEDGER_GZIP_B64)
	return zipped.decompress_dynamic(16876, FileAccess.COMPRESSION_GZIP)


func _sha256(bytes: PackedByteArray) -> String:
	var hashing := HashingContext.new()
	assert_eq(hashing.start(HashingContext.HASH_SHA256), OK)
	assert_eq(hashing.update(bytes), OK)
	return hashing.finish().hex_encode()


func _png(width: int, height: int, role: String) -> PackedByteArray:
	var image := Image.create(width, height, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.0, 0.0, 0.0, 0.0))
	if role == "TOWN_WANG_ATLAS":
		for cell_y in 4:
			for cell_x in 4:
				image.fill_rect(Rect2i(9 + cell_x * 16, 9 + cell_y * 16, 14, 14),
					Color(0.2 + cell_x * 0.1, 0.3 + cell_y * 0.1, 0.4, 1.0))
	elif role == "TOWN_CONNECTOR_ATLAS":
		for cell_x in 4:
			image.fill_rect(Rect2i(9 + cell_x * 16, 9, 14, 14),
				Color(0.45, 0.25 + cell_x * 0.1, 0.15, 1.0))
	else:
		image.fill_rect(Rect2i(4, 4, 24, 24), Color(0.3, 0.55, 0.25, 1.0))
	return _closed_profile_png(image.save_png_to_buffer())


func _closed_profile_png(png: PackedByteArray) -> PackedByteArray:
	var result := png.slice(0, 8)
	var offset := 8
	while offset + 12 <= png.size():
		var length := _png_u32(png, offset)
		var type_offset := offset + 4
		var allowed := _png_chunk_is(png, type_offset, [73, 72, 68, 82]) \
			or _png_chunk_is(png, type_offset, [80, 76, 84, 69]) \
			or _png_chunk_is(png, type_offset, [73, 68, 65, 84]) \
			or _png_chunk_is(png, type_offset, [73, 69, 78, 68])
		if allowed:
			result.append_array(png.slice(offset, offset + 12 + length))
		if _png_chunk_is(png, type_offset, [73, 69, 78, 68]):
			break
		offset += 12 + length
	return result


func _import_bytes(path: String) -> PackedByteArray:
	return ("[remap]\nimporter=\"texture\"\n\n[deps]\nsource_file=%s\n\n[params]\n" %
		JSON.stringify(path) + "compress/mode=0\nmipmaps/generate=false\n" +
		"process/fix_alpha_border=true\nprocess/premult_alpha=false\n" +
		"process/size_limit=0\n").to_utf8_buffer()


func _canonical_extension(files: Array) -> Dictionary:
	if _canonical_template.is_empty():
		var zipped := Marshalls.base64_to_raw(CANONICAL_EXTENSION_GZIP_B64)
		var bytes := zipped.decompress_dynamic(
			CANONICAL_EXTENSION_BYTES, FileAccess.COMPRESSION_GZIP)
		assert_eq(bytes.size(), CANONICAL_EXTENSION_BYTES)
		assert_eq(_sha256(bytes), CANONICAL_EXTENSION_SHA256)
		var value: Variant = JSON.parse_string(bytes.get_string_from_utf8())
		assert_typeof(value, TYPE_DICTIONARY)
		_canonical_template = value
	var extension: Dictionary = _canonical_template.duplicate(true)
	extension.files = files
	return extension


func _fixture() -> Dictionary:
	var bundle := {}
	var files := []
	for row in FILE_ROWS:
		var path := ROOT + String(row[1])
		var png := _png(int(row[2]), int(row[3]), String(row[4]))
		var sidecar := _import_bytes(path)
		bundle[path] = png
		bundle[path + ".import"] = sidecar
		files.append({
			"id": row[0], "path": path, "sha256": _sha256(png), "byte_count": png.size(),
			"width": row[2], "height": row[3],
			"alpha_mode": "STRAIGHT_WITH_REAL_TRANSPARENCY",
			"import_path": path + ".import", "import_sha256": _sha256(sidecar),
			"import_byte_count": sidecar.size(), "role": row[4],
		})
	var extension := _canonical_extension(files)
	return {"extension": extension, "floor_bytes": _floor_bytes(), "bundle": bundle}


func _extension_bytes(fixture: Dictionary) -> PackedByteArray:
	return JSON.stringify(fixture.extension).to_utf8_buffer()


func _errors(fixture: Dictionary) -> PackedStringArray:
	return Schema.validate_bundle(_extension_bytes(fixture), fixture.floor_bytes, fixture.bundle)


func _ledger() -> Dictionary:
	var value: Variant = JSON.parse_string(_floor_bytes().get_string_from_utf8())
	assert_typeof(value, TYPE_DICTIONARY)
	return value


func _contains(errors: PackedStringArray, text: String) -> bool:
	for error in errors:
		if String(error).contains(text):
			return true
	return false


func _replace_png(fixture: Dictionary, index: int, image: Image) -> void:
	var file: Dictionary = fixture.extension.files[index]
	var bytes := _closed_profile_png(image.save_png_to_buffer())
	fixture.bundle[file.path] = bytes
	file.sha256 = _sha256(bytes)
	file.byte_count = bytes.size()


func _replace_png_bytes(fixture: Dictionary, index: int, bytes: PackedByteArray) -> void:
	var file: Dictionary = fixture.extension.files[index]
	fixture.bundle[file.path] = bytes
	file.sha256 = _sha256(bytes)
	file.byte_count = bytes.size()


func _corrupt_first_idat_and_reseal_crc(png: PackedByteArray) -> PackedByteArray:
	var result := png.duplicate()
	var offset := 8
	while offset + 12 <= result.size():
		var length := _png_u32(result, offset)
		if _png_chunk_is(result, offset + 4, [73, 68, 65, 84]):
			var target := offset + 8 + length / 2
			result[target] = result[target] ^ 0x20
			var crc := _png_crc32(result, offset + 4, 4 + length)
			var crc_offset := offset + 8 + length
			result[crc_offset] = (crc >> 24) & 0xff
			result[crc_offset + 1] = (crc >> 16) & 0xff
			result[crc_offset + 2] = (crc >> 8) & 0xff
			result[crc_offset + 3] = crc & 0xff
			return result
		offset += 12 + length
	return result


func _png_be32(value: int) -> PackedByteArray:
	return PackedByteArray([(value >> 24) & 0xff, (value >> 16) & 0xff,
		(value >> 8) & 0xff, value & 0xff])


func _png_u32(bytes: PackedByteArray, offset: int) -> int:
	return (int(bytes[offset]) << 24) | (int(bytes[offset + 1]) << 16) \
		| (int(bytes[offset + 2]) << 8) | int(bytes[offset + 3])


func _png_chunk_is(bytes: PackedByteArray, offset: int, expected: Array) -> bool:
	for index in 4:
		if bytes[offset + index] != expected[index]:
			return false
	return true


func _png_crc32(bytes: PackedByteArray, offset: int, length: int) -> int:
	var crc := 0xffffffff
	for index in range(offset, offset + length):
		crc ^= int(bytes[index])
		for _bit in 8:
			crc = ((crc >> 1) ^ 0xedb88320) if (crc & 1) != 0 else crc >> 1
	return (crc ^ 0xffffffff) & 0xffffffff


func _png_chunk(type_bytes: Array, payload: PackedByteArray) -> PackedByteArray:
	var result := _png_be32(payload.size())
	for byte in type_bytes:
		result.append(int(byte))
	result.append_array(payload)
	result.append_array(_png_be32(_png_crc32(result, 4, 4 + payload.size())))
	return result


func _insert_png_chunk_after_ihdr(png: PackedByteArray, chunk: PackedByteArray) -> PackedByteArray:
	var result := png.slice(0, 33)
	result.append_array(chunk)
	result.append_array(png.slice(33))
	return result


func _insert_png_chunk_before_iend(png: PackedByteArray, chunk: PackedByteArray) -> PackedByteArray:
	var offset := 8
	while offset + 12 <= png.size():
		var length := _png_u32(png, offset)
		if _png_chunk_is(png, offset + 4, [73, 69, 78, 68]):
			var result := png.slice(0, offset)
			result.append_array(chunk)
			result.append_array(png.slice(offset))
			return result
		offset += 12 + length
	return png


func _adam7_rgba_png(png: PackedByteArray, width: int, height: int) -> PackedByteArray:
	var image := Image.new()
	assert_eq(image.load_png_from_buffer(png), OK)
	assert_eq(image.get_format(), Image.FORMAT_RGBA8)
	var rgba := image.get_data()
	var scanlines := PackedByteArray()
	for spec in ADAM7_PASSES:
		var pass_width := 0 if width <= spec[0] else int(
			(width - spec[0] + spec[2] - 1) / spec[2])
		var pass_height := 0 if height <= spec[1] else int(
			(height - spec[1] + spec[3] - 1) / spec[3])
		if pass_width == 0 or pass_height == 0:
			continue
		for pass_y in pass_height:
			scanlines.append(0)
			for pass_x in pass_width:
				var x := int(spec[0]) + pass_x * int(spec[2])
				var y := int(spec[1]) + pass_y * int(spec[3])
				for channel in 4:
					scanlines.append(rgba[(y * width + x) * 4 + channel])
	var ihdr := png.slice(16, 29)
	ihdr[12] = 1
	var result := png.slice(0, 8)
	result.append_array(_png_chunk([73, 72, 68, 82], ihdr))
	result.append_array(_png_chunk([73, 68, 65, 84],
		scanlines.compress(FileAccess.COMPRESSION_DEFLATE)))
	result.append_array(_png_chunk([73, 69, 78, 68], PackedByteArray()))
	return result


func _refresh_import(fixture: Dictionary, index: int, bytes: PackedByteArray) -> void:
	var file: Dictionary = fixture.extension.files[index]
	fixture.bundle[file.import_path] = bytes
	file.import_sha256 = _sha256(bytes)
	file.import_byte_count = bytes.size()


func _set_png_u32(bytes: PackedByteArray, offset: int, value: int) -> void:
	bytes[offset] = (value >> 24) & 0xff
	bytes[offset + 1] = (value >> 16) & 0xff
	bytes[offset + 2] = (value >> 8) & 0xff
	bytes[offset + 3] = value & 0xff


func _set_ihdr_width_and_reseal_crc(png: PackedByteArray, width: int) -> PackedByteArray:
	var result := png.duplicate()
	_set_png_u32(result, 16, width)
	_set_png_u32(result, 29, _png_crc32(result, 12, 17))
	return result


func _reverse_bundle(source: Dictionary) -> Dictionary:
	var keys := source.keys()
	keys.reverse()
	var result := {}
	for key in keys:
		result[key] = source[key]
	return result


func _resolve_pair_pointer(extension: Dictionary, pointer: String) -> Variant:
	var parts := pointer.split("/", true)
	if parts.size() == 3 and parts[0].is_empty() and parts[1] == "wang_sets" \
			and parts[2].is_valid_int():
		var set_index := int(parts[2])
		if set_index >= 0 and set_index < extension.wang_sets.size():
			return extension.wang_sets[set_index]
	if parts.size() == 4 and parts[0].is_empty() and parts[1] == "wang_topology" \
			and parts[2] == "cells" and parts[3].is_valid_int():
		var cell_index := int(parts[3])
		if cell_index >= 0 and cell_index < extension.wang_topology.cells.size():
			return extension.wang_topology.cells[cell_index]
	return null


func _resolve_candidate_pointer(extension: Dictionary, pointer: String) -> Variant:
	var parts := pointer.split("/", true)
	if parts.size() == 3 and parts[0].is_empty() and parts[1] == "wang_bindings" \
			and parts[2].is_valid_int():
		var binding_index := int(parts[2])
		if binding_index >= 0 and binding_index < extension.wang_bindings.size():
			return extension.wang_bindings[binding_index]
	if parts.size() == 4 and parts[0].is_empty() and parts[1] == "connector_atlas" \
			and parts[2] == "cells" and parts[3].is_valid_int():
		var connector_index := int(parts[3])
		if connector_index >= 0 and connector_index < extension.connector_atlas.cells.size():
			return extension.connector_atlas.cells[connector_index]
	if parts.size() == 3 and parts[0].is_empty() and parts[1] == "props" \
			and parts[2].is_valid_int():
		var prop_index := int(parts[2])
		if prop_index >= 0 and prop_index < extension.props.size():
			return extension.props[prop_index]
	return null


func _materialized_targets(extension: Dictionary) -> Array:
	var targets := [
		{"object": extension.common_import_policy, "label": "extension.common_import_policy",
			"field": "compress_mode", "stratum": "roots"},
		{"object": extension.wang_topology, "label": "extension.wang_topology",
			"field": "topology_id", "stratum": "roots"},
	]
	for index in extension.wang_topology.cells.size():
		targets.append({"object": extension.wang_topology.cells[index],
			"label": "extension.wang_topology.cells[%d]" % index, "field": "order",
			"stratum": "wang_cells_sets"})
	for index in extension.wang_sets.size():
		targets.append({"object": extension.wang_sets[index],
			"label": "extension.wang_sets[%d]" % index, "field": "order",
			"stratum": "wang_cells_sets"})
	for index in extension.wang_bindings.size():
		var binding: Dictionary = extension.wang_bindings[index]
		targets.append({"object": binding,
			"label": "extension.wang_bindings[%d]" % index, "field": "order",
			"stratum": "bindings"})
		targets.append({"object": binding.pair,
			"label": "extension.wang_bindings[%d].pair" % index, "field": "wang_set",
			"stratum": "pairs"})
	targets.append({"object": extension.connector_atlas,
		"label": "extension.connector_atlas", "field": "atlas_id", "stratum": "roots"})
	for index in extension.connector_atlas.cells.size():
		targets.append({"object": extension.connector_atlas.cells[index],
			"label": "extension.connector_atlas.cells[%d]" % index, "field": "order",
			"stratum": "connector_cells"})
	for index in extension.props.size():
		var prop: Dictionary = extension.props[index]
		targets.append({"object": prop, "label": "extension.props[%d]" % index,
			"field": "order", "stratum": "props"})
		for placement_index in prop.placements.size():
			targets.append({"object": prop.placements[placement_index],
				"label": "extension.props[%d].placements[%d]" % [index, placement_index],
				"field": "order", "stratum": "placements"})
	return targets


func _apply_materialized_mutations(extension: Dictionary, family: String,
		stratum: String) -> PackedStringArray:
	var expected_errors := PackedStringArray()
	for target in _materialized_targets(extension):
		if target["stratum"] != stratum:
			continue
		var object: Dictionary = target["object"]
		var label := String(target["label"])
		var field := String(target["field"])
		var value: Variant = object[field]
		match family:
			"remove":
				object.erase(field)
				expected_errors.append(label + ": exact keys required")
			"add":
				object.unexpected_contract_key = true
				expected_errors.append(label + ": exact keys required")
			"wrong_type":
				object[field] = {}
				expected_errors.append(label + "." + field + ": exact type required")
			"value_drift":
				if typeof(value) == TYPE_INT or typeof(value) == TYPE_FLOAT:
					object[field] = float(value) + 1.0
					expected_errors.append(label + "." + field + ": exact integer required")
				else:
					object[field] = str(value) + ".drift"
					expected_errors.append(label + "." + field + ": exact value required")
	return expected_errors


func test_complete_synthetic_22_plus_22_bundle_and_exact_ledger_pass_without_mutation() -> void:
	var fixture := _fixture()
	assert_eq(fixture.floor_bytes.size(), 16876)
	assert_eq(_sha256(fixture.floor_bytes), FLOOR_LEDGER_SHA256)
	var ledger: Variant = JSON.parse_string(fixture.floor_bytes.get_string_from_utf8())
	assert_typeof(ledger, TYPE_DICTIONARY)
	assert_eq(Schema.validate_floor_ledger(ledger), PackedStringArray())
	var extension_before := JSON.stringify(fixture.extension)
	var ledger_before := JSON.stringify(ledger)
	var bundle_before: Dictionary = fixture.bundle.duplicate(true)
	assert_eq(_errors(fixture), PackedStringArray())
	assert_eq(JSON.stringify(fixture.extension), extension_before)
	assert_eq(JSON.stringify(ledger), ledger_before)
	assert_eq(fixture.bundle, bundle_before)
	assert_eq(fixture.extension.files.size(), 22)
	assert_eq(fixture.bundle.size(), 44)
	assert_eq(fixture.extension.wang_bindings.size(), 80)
	assert_eq(fixture.extension.props.size(), 28)
	assert_eq(fixture.extension.stop_line, EXPECTED_STOP_LINE)
	assert_eq(_materialized_targets(fixture.extension).size(), 228)


func test_strict_utf8_json_duplicate_keys_nonfinite_and_root_types_fail_closed() -> void:
	var fixture := _fixture()
	var duplicate := ("{\"schema_id\":\"x\",\"schema_id\":\"y\"}").to_utf8_buffer()
	var errors := Schema.validate_bundle(duplicate, fixture.floor_bytes, fixture.bundle)
	assert_true(_contains(errors, "duplicate key schema_id"))
	var malformed := PackedByteArray([0xc3, 0x28])
	errors = Schema.validate_bundle(malformed, fixture.floor_bytes, fixture.bundle)
	assert_true(_contains(errors, "malformed UTF-8"))
	var nonfinite := "{\"schema_version\":1e99999}".to_utf8_buffer()
	errors = Schema.validate_bundle(nonfinite, fixture.floor_bytes, fixture.bundle)
	assert_true(_contains(errors, "nonfinite number"), "errors=%s" % [errors])
	var zero_exponent := JSON.stringify(fixture.extension).replace(
		"\"compress_mode\":0.0", "\"compress_mode\":0e309")
	assert_true(zero_exponent.contains("\"compress_mode\":0e309"))
	assert_eq(Schema.validate_bundle(zero_exponent.to_utf8_buffer(), fixture.floor_bytes,
		fixture.bundle), PackedStringArray())
	for zero_token in ["0." + "0".repeat(400), "-0." + "0".repeat(400)]:
		var long_zero_json := JSON.stringify(fixture.extension).replace(
			"\"compress_mode\":0.0", "\"compress_mode\":" + zero_token)
		assert_true(long_zero_json.contains("\"compress_mode\":" + zero_token))
		assert_eq(Schema.validate_bundle(long_zero_json.to_utf8_buffer(),
			fixture.floor_bytes, fixture.bundle), PackedStringArray(), "token=%s" % zero_token)
	for duplicate_json in ["{\"x\":1,\"\\u0078\":2}",
			"{\"outer\":{\"deep\":1,\"deep\":2}}"]:
		errors = Schema.validate_bundle(String(duplicate_json).to_utf8_buffer(),
			fixture.floor_bytes, fixture.bundle)
		assert_true(_contains(errors, "duplicate key"), "json=%s errors=%s" % [
			duplicate_json, errors])
	var bom := PackedByteArray([0xef, 0xbb, 0xbf])
	bom.append_array("{}".to_utf8_buffer())
	assert_false(Schema.validate_bundle(bom, fixture.floor_bytes, fixture.bundle).is_empty())
	for malformed_utf8 in [PackedByteArray([0xc0, 0xaf]),
			PackedByteArray([0xed, 0xa0, 0x80]), PackedByteArray([0xe2, 0x82]),
			PackedByteArray([0xf0, 0x9f, 0x92])]:
		errors = Schema.validate_bundle(malformed_utf8, fixture.floor_bytes, fixture.bundle)
		assert_true(_contains(errors, "malformed UTF-8"), "bytes=%s errors=%s" % [
			malformed_utf8, errors])
	for malformed_json in ["{", "{\"x\" 1}", "{\"x\":1 \"y\":2}",
			"{\"x\":1,}", "{\"x\":tru}"]:
		errors = Schema.validate_bundle(String(malformed_json).to_utf8_buffer(),
			fixture.floor_bytes, fixture.bundle)
		assert_true(_contains(errors, "invalid JSON or duplicate key"), "json=%s errors=%s" % [
			malformed_json, errors])
	errors = Schema.validate_bundle("[]".to_utf8_buffer(), fixture.floor_bytes, fixture.bundle)
	assert_true(_contains(errors, "strict JSON object required"))
	errors = Schema.validate_bundle(_extension_bytes(fixture), "[]".to_utf8_buffer(), fixture.bundle)
	assert_true(_contains(errors, "strict JSON object required"))


func test_extension_closed_shape_version_authority_and_no_mixed_schema_keys() -> void:
	var missing := _fixture()
	missing.extension.erase("consumer")
	assert_true(_contains(_errors(missing), "extension: exact keys required"))
	var packet_revision := _fixture()
	packet_revision.extension.contract_packet_revision = "A38.2"
	assert_true(_contains(_errors(packet_revision), "extension: exact keys required"))
	var mixed_v2 := _fixture()
	mixed_v2.extension.catalog_ref = {"sha256": "0".repeat(64)}
	assert_true(_contains(_errors(mixed_v2), "extension: exact keys required"))
	var coerced := _fixture()
	coerced.extension.schema_version = "1"
	assert_true(_contains(_errors(coerced), "extension.schema_version: exact type required"))
	var bound := _fixture()
	bound.extension.runtime_binding_status = "BOUND"
	assert_true(_contains(_errors(bound), "extension.runtime_binding_status: exact value required"))
	var layout_drift := _fixture()
	layout_drift.extension.layout_authority.git_blob_sha1 = "0".repeat(40)
	assert_true(_contains(_errors(layout_drift), "layout_authority.git_blob_sha1"))


func test_all_228_materialized_objects_reject_closed_shape_and_scalar_mutations() -> void:
	var strata := ["roots", "wang_cells_sets", "bindings", "pairs",
		"connector_cells", "props", "placements"]
	for family in ["remove", "add", "wrong_type", "value_drift"]:
		var covered := 0
		for stratum in strata:
			var fixture := _fixture()
			var expected_errors := _apply_materialized_mutations(
				fixture.extension, String(family), String(stratum))
			covered += expected_errors.size()
			var errors := _errors(fixture)
			for expected_error in expected_errors:
				assert_true(errors.has(expected_error), "%s %s missing: %s\nactual=%s" % [
					family, stratum, expected_error, errors])
		assert_eq(covered, 228, "family=%s" % family)


func test_file_order_member_graph_paths_hashes_counts_and_byte_types_fail_closed() -> void:
	var reordered := _fixture()
	var first: Variant = reordered.extension.files[0]
	reordered.extension.files[0] = reordered.extension.files[1]
	reordered.extension.files[1] = first
	assert_true(_contains(_errors(reordered), "extension.files[0].id"))
	var extra_key := _fixture()
	extra_key.extension.files[0].source_path = "source/not-authority.png"
	assert_true(_contains(_errors(extra_key), "extension.files[0]: exact keys required"))
	var missing := _fixture()
	var missing_path: String = missing.extension.files[0].path
	missing.bundle.erase(missing_path)
	assert_true(_contains(_errors(missing), "bundle: missing exact member"))
	var extra := _fixture()
	extra.bundle[ROOT + "props/EXTRA.png"] = PackedByteArray([1])
	assert_true(_contains(_errors(extra), "unsafe, extra, or case-aliased path"))
	var traversal := _fixture()
	traversal.bundle[ROOT + "props/../escape.png"] = PackedByteArray([1])
	assert_true(_contains(_errors(traversal), "unsafe, extra, or case-aliased path"))
	var wrong_type := _fixture()
	var png_path: String = wrong_type.extension.files[0].path
	wrong_type.bundle[png_path] = "not bytes"
	assert_true(_contains(_errors(wrong_type), "PackedByteArray required"))
	var bad_hash := _fixture()
	bad_hash.extension.files[0].sha256 = "0".repeat(64)
	assert_true(_contains(_errors(bad_hash), "PNG exact-byte hash/count mismatch"))
	var bad_count := _fixture()
	bad_count.extension.files[0].byte_count = 0
	assert_true(_contains(_errors(bad_count), "positive integer required"))
	var count_object := _fixture()
	count_object.extension.files[0].byte_count = {}
	assert_true(_contains(_errors(count_object), "positive integer required"))
	var ref_count_object := _fixture()
	ref_count_object.extension.floor_fit_ledger_ref.byte_count = {}
	assert_true(_contains(_errors(ref_count_object),
		"extension.floor_fit_ledger_ref.byte_count: exact type required"))
	var uppercase_alias := _fixture()
	var original_path: String = uppercase_alias.extension.files[1].path
	var aliased_path := original_path.replace("road_nesw16", "ROAD_nesw16")
	uppercase_alias.bundle[aliased_path] = uppercase_alias.bundle[original_path]
	uppercase_alias.bundle.erase(original_path)
	assert_true(_contains(_errors(uppercase_alias), "case-aliased path"))


func test_global_member_type_preflight_blocks_json_import_and_png_decoders() -> void:
	var missing := _fixture()
	var png: PackedByteArray = missing.bundle[missing.extension.files[0].path]
	_replace_png_bytes(missing, 0, _corrupt_first_idat_and_reseal_crc(png))
	var import_path: String = missing.extension.files[0].import_path
	missing.bundle.erase(import_path)
	var errors := _errors(missing)
	assert_true(errors.has("bundle: missing exact member: " + import_path), "errors=%s" % [errors])
	assert_false(_contains(errors, "PNG decode failed"))
	var wrong_type := _fixture()
	png = wrong_type.bundle[wrong_type.extension.files[0].path]
	_replace_png_bytes(wrong_type, 0, _corrupt_first_idat_and_reseal_crc(png))
	import_path = wrong_type.extension.files[0].import_path
	wrong_type.bundle[import_path] = "not bytes"
	errors = _errors(wrong_type)
	assert_true(errors.has("bundle: PackedByteArray required: " + import_path),
		"errors=%s" % [errors])
	assert_false(_contains(errors, "PNG decode failed"))
	# The graph/type phase is before even strict JSON parsing.
	errors = Schema.validate_bundle(PackedByteArray([0xc3, 0x28]),
		PackedByteArray([0xc3, 0x28]), missing.bundle)
	assert_true(errors.has("bundle: missing exact member: " + String(
		missing.extension.files[0].import_path)))
	assert_false(_contains(errors, "malformed UTF-8"))


func test_png_decode_geometry_rgba_alpha_gutters_and_declared_cells_fail_closed() -> void:
	var undecodable := _fixture()
	var corrupt: PackedByteArray = undecodable.bundle[undecodable.extension.files[0].path].duplicate()
	corrupt.resize(corrupt.size() - 6)
	_replace_png_bytes(undecodable, 0, corrupt)
	assert_true(_contains(_errors(undecodable), "PNG decode failed"))
	var corrupt_idat := _fixture()
	var png: PackedByteArray = corrupt_idat.bundle[corrupt_idat.extension.files[0].path]
	_replace_png_bytes(corrupt_idat, 0, _corrupt_first_idat_and_reseal_crc(png))
	assert_true(_contains(_errors(corrupt_idat), "PNG decode failed"))
	assert_engine_error("IDAT: incorrect data check")
	assert_engine_error("Returning: ERR_FILE_CORRUPT")
	assert_engine_error("Returning: Ref<Image>()")
	assert_engine_error("Returning: ERR_PARSE_ERROR")
	var unknown_critical := _fixture()
	png = unknown_critical.bundle[unknown_critical.extension.files[0].path]
	_replace_png_bytes(unknown_critical, 0, _insert_png_chunk_after_ihdr(
		png, _png_chunk([65, 66, 67, 68], PackedByteArray())))
	assert_true(_contains(_errors(unknown_critical), "PNG decode failed"))
	var optional_plte := _fixture()
	png = optional_plte.bundle[optional_plte.extension.files[0].path]
	_replace_png_bytes(optional_plte, 0, _insert_png_chunk_after_ihdr(
		png, _png_chunk([80, 76, 84, 69], PackedByteArray([32, 64, 96]))))
	assert_eq(_errors(optional_plte), PackedStringArray())
	var zero_length_idat := _fixture()
	png = zero_length_idat.bundle[zero_length_idat.extension.files[0].path]
	_replace_png_bytes(zero_length_idat, 0, _insert_png_chunk_before_iend(
		png, _png_chunk([73, 68, 65, 84], PackedByteArray())))
	assert_eq(_errors(zero_length_idat), PackedStringArray())
	var adam7 := _fixture()
	png = adam7.bundle[adam7.extension.files[0].path]
	_replace_png_bytes(adam7, 0, _adam7_rgba_png(png, 80, 80))
	assert_eq(_errors(adam7), PackedStringArray())
	var wrong_geometry := _fixture()
	var image := Image.create(79, 80, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.0, 0.0, 0.0, 0.0))
	image.set_pixel(8, 8, Color.WHITE)
	_replace_png(wrong_geometry, 0, image)
	assert_true(_contains(_errors(wrong_geometry), "PNG geometry mismatch"))
	var opaque := _fixture()
	image = Image.create(32, 32, false, Image.FORMAT_RGBA8)
	image.fill(Color.WHITE)
	_replace_png(opaque, 6, image)
	assert_true(_contains(_errors(opaque), "real transparency and visible pixels required"))
	var invisible := _fixture()
	image = Image.create(32, 32, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.0, 0.0, 0.0, 0.0))
	_replace_png(invisible, 6, image)
	assert_true(_contains(_errors(invisible), "real transparency and visible pixels required"))
	var wang_gutter := _fixture()
	image = Image.new()
	assert_eq(image.load_png_from_buffer(wang_gutter.bundle[wang_gutter.extension.files[0].path]), OK)
	image.set_pixel(0, 0, Color.WHITE)
	_replace_png(wang_gutter, 0, image)
	assert_true(_contains(_errors(wang_gutter), "transparent 8 px gutter required"))
	var empty_wang_cell := _fixture()
	image = Image.new()
	assert_eq(image.load_png_from_buffer(
		empty_wang_cell.bundle[empty_wang_cell.extension.files[0].path]), OK)
	image.fill_rect(Rect2i(8, 8, 16, 16), Color(0.0, 0.0, 0.0, 0.0))
	_replace_png(empty_wang_cell, 0, image)
	assert_true(_contains(_errors(empty_wang_cell), "every declared atlas cell must be nonempty"))
	var connector_gutter := _fixture()
	image = Image.new()
	assert_eq(image.load_png_from_buffer(
		connector_gutter.bundle[connector_gutter.extension.files[5].path]), OK)
	image.set_pixel(79, 31, Color.WHITE)
	_replace_png(connector_gutter, 5, image)
	assert_true(_contains(_errors(connector_gutter), "transparent 8 px gutter required"))


func test_png_preflight_rejects_crc_chunks_trailing_trns_and_oversized_ihdr_without_noise() -> void:
	var bad_crc := _fixture()
	var png: PackedByteArray = bad_crc.bundle[bad_crc.extension.files[0].path].duplicate()
	png[29] = png[29] ^ 1
	_replace_png_bytes(bad_crc, 0, png)
	assert_true(_contains(_errors(bad_crc), "PNG decode failed"))
	var duplicate_ihdr := _fixture()
	png = duplicate_ihdr.bundle[duplicate_ihdr.extension.files[0].path]
	_replace_png_bytes(duplicate_ihdr, 0, _insert_png_chunk_after_ihdr(
		png, png.slice(8, 33)))
	assert_true(_contains(_errors(duplicate_ihdr), "PNG decode failed"))
	var duplicate_iend := _fixture()
	png = duplicate_iend.bundle[duplicate_iend.extension.files[0].path]
	_replace_png_bytes(duplicate_iend, 0, _insert_png_chunk_before_iend(
		png, _png_chunk([73, 69, 78, 68], PackedByteArray())))
	assert_true(_contains(_errors(duplicate_iend), "PNG decode failed"))
	var trailing := _fixture()
	png = trailing.bundle[trailing.extension.files[0].path].duplicate()
	png.append(0)
	_replace_png_bytes(trailing, 0, png)
	assert_true(_contains(_errors(trailing), "PNG decode failed"))
	var reserved_bit := _fixture()
	png = reserved_bit.bundle[reserved_bit.extension.files[0].path]
	_replace_png_bytes(reserved_bit, 0, _insert_png_chunk_after_ihdr(
		png, _png_chunk([97, 98, 99, 100], PackedByteArray())))
	assert_true(_contains(_errors(reserved_bit), "PNG decode failed"))
	var illegal_trns := _fixture()
	png = illegal_trns.bundle[illegal_trns.extension.files[0].path]
	_replace_png_bytes(illegal_trns, 0, _insert_png_chunk_after_ihdr(
		png, _png_chunk([116, 82, 78, 83], PackedByteArray([0, 0]))))
	assert_true(_contains(_errors(illegal_trns), "PNG decode failed"))
	var generic_ancillary := _fixture()
	png = generic_ancillary.bundle[generic_ancillary.extension.files[0].path]
	var text_payload := PackedByteArray([110, 111, 116, 101, 0, 118, 97, 108, 117, 101])
	_replace_png_bytes(generic_ancillary, 0, _insert_png_chunk_after_ihdr(
		png, _png_chunk([116, 69, 88, 116], text_payload)))
	assert_true(_contains(_errors(generic_ancillary), "PNG decode failed"))
	var empty_idat_stream := _fixture()
	png = empty_idat_stream.bundle[empty_idat_stream.extension.files[0].path]
	var all_empty := png.slice(0, 33)
	all_empty.append_array(_png_chunk([73, 68, 65, 84], PackedByteArray()))
	all_empty.append_array(_png_chunk([73, 68, 65, 84], PackedByteArray()))
	all_empty.append_array(_png_chunk([73, 69, 78, 68], PackedByteArray()))
	_replace_png_bytes(empty_idat_stream, 0, all_empty)
	assert_true(_contains(_errors(empty_idat_stream), "PNG decode failed"))
	var oversized := _fixture()
	png = oversized.bundle[oversized.extension.files[0].path]
	_replace_png_bytes(oversized, 0, _set_ihdr_width_and_reseal_crc(png, 0x7fffffff))
	assert_true(_contains(_errors(oversized), "PNG geometry mismatch"))


func test_every_declared_wang_and_connector_atlas_cell_must_be_nonempty() -> void:
	for cell_index in 16:
		var fixture := _fixture()
		var image := Image.new()
		assert_eq(image.load_png_from_buffer(
			fixture.bundle[fixture.extension.files[0].path]), OK)
		image.fill_rect(Rect2i(8 + (cell_index % 4) * 16,
			8 + int(cell_index / 4) * 16, 16, 16), Color(0.0, 0.0, 0.0, 0.0))
		_replace_png(fixture, 0, image)
		assert_true(_contains(_errors(fixture), "every declared atlas cell must be nonempty"),
			"wang cell=%d" % cell_index)
	for cell_index in 4:
		var fixture := _fixture()
		var image := Image.new()
		assert_eq(image.load_png_from_buffer(
			fixture.bundle[fixture.extension.files[5].path]), OK)
		image.fill_rect(Rect2i(8 + cell_index * 16, 8, 16, 16),
			Color(0.0, 0.0, 0.0, 0.0))
		_replace_png(fixture, 5, image)
		assert_true(_contains(_errors(fixture), "every declared atlas cell must be nonempty"),
			"connector cell=%d" % cell_index)


func test_import_policy_source_utf8_and_duplicate_assignment_fail_closed() -> void:
	var parameter_drifts := [
		["compress/mode=0", "compress/mode=1", "params/compress/mode"],
		["mipmaps/generate=false", "mipmaps/generate=true", "params/mipmaps/generate"],
		["process/fix_alpha_border=true", "process/fix_alpha_border=false",
			"params/process/fix_alpha_border"],
		["process/premult_alpha=false", "process/premult_alpha=true",
			"params/process/premult_alpha"],
		["process/size_limit=0", "process/size_limit=64", "params/process/size_limit"],
	]
	for mutation in parameter_drifts:
		var drift := _fixture()
		var sidecar: PackedByteArray = drift.bundle[drift.extension.files[0].import_path]
		var text := sidecar.get_string_from_utf8().replace(mutation[0], mutation[1])
		_refresh_import(drift, 0, text.to_utf8_buffer())
		assert_true(_contains(_errors(drift), "exact import policy missing: " + mutation[2]),
			"mutation=%s" % [mutation])
	var wrong_source := _fixture()
	var sidecar: PackedByteArray = wrong_source.bundle[wrong_source.extension.files[0].import_path]
	var text := sidecar.get_string_from_utf8().replace(
		JSON.stringify(String(wrong_source.extension.files[0].path)), "\"res://other.png\"")
	_refresh_import(wrong_source, 0, text.to_utf8_buffer())
	assert_true(_contains(_errors(wrong_source), "exact import policy missing: deps/source_file"))
	var duplicate := _fixture()
	sidecar = duplicate.bundle[duplicate.extension.files[0].import_path]
	text = sidecar.get_string_from_utf8().replace(
		"compress/mode=0", "compress/mode=0\ncompress/mode=0")
	_refresh_import(duplicate, 0, text.to_utf8_buffer())
	assert_true(_contains(_errors(duplicate), "duplicate import key"))
	var malformed := _fixture()
	_refresh_import(malformed, 0, PackedByteArray([0xc3, 0x28]))
	assert_true(_contains(_errors(malformed), "malformed UTF-8"))
	var semantic_extra := _fixture()
	sidecar = semantic_extra.bundle[semantic_extra.extension.files[0].import_path]
	text = sidecar.get_string_from_utf8() + "process/channel_remap/alpha=9\n"
	_refresh_import(semantic_extra, 0, text.to_utf8_buffer())
	assert_true(_contains(_errors(semantic_extra),
		"unknown import assignment: params/process/channel_remap/alpha"))
	var metadata_extra := _fixture()
	sidecar = metadata_extra.bundle[metadata_extra.extension.files[0].import_path]
	text = sidecar.get_string_from_utf8() + "\n[remap]\npath=\"res://unexpected.ctex\"\n"
	_refresh_import(metadata_extra, 0, text.to_utf8_buffer())
	assert_true(_contains(_errors(metadata_extra),
		"unknown import assignment: remap/path"))
	var filter_declaration := _fixture()
	filter_declaration.extension.common_import_policy.runtime_filter = "linear"
	assert_true(_contains(_errors(filter_declaration),
		"extension.common_import_policy.runtime_filter"))
	var repeat_declaration := _fixture()
	repeat_declaration.extension.common_import_policy.runtime_repeat = "enabled"
	assert_true(_contains(_errors(repeat_declaration),
		"extension.common_import_policy.runtime_repeat"))
	var comments := _fixture()
	sidecar = comments.bundle[comments.extension.files[0].import_path]
	_refresh_import(comments, 0, ("# harmless comment\n" + sidecar.get_string_from_utf8()).to_utf8_buffer())
	assert_eq(_errors(comments), PackedStringArray())


func test_a38_nonexistent_pointer_and_a38_1_shape_regressions_reject() -> void:
	var old_a38_root := _fixture()
	old_a38_root.extension.erase("wang_bindings")
	assert_true(_contains(_errors(old_a38_root), "extension: exact keys required"))
	var old_a38_pointer := _fixture()
	old_a38_pointer.extension.wang_bindings[0].pair.topology_cell = "/wang_sets/0/cells/0"
	assert_true(_contains(_errors(old_a38_pointer),
		"extension.wang_bindings[0].pair.topology_cell"))
	var seven_key_topology := _fixture()
	seven_key_topology.extension.wang_topology.erase("id_authority")
	seven_key_topology.extension.wang_topology.erase("diagonal_semantics")
	assert_true(_contains(_errors(seven_key_topology),
		"extension.wang_topology: exact keys required"))
	var ten_key_connector := _fixture()
	ten_key_connector.extension.connector_atlas.erase("id_authority")
	ten_key_connector.extension.connector_atlas.erase("component_rule")
	ten_key_connector.extension.connector_atlas.erase("forbidden_variants")
	assert_true(_contains(_errors(ten_key_connector),
		"extension.connector_atlas: exact keys required"))
	var nine_key_counts := _fixture()
	nine_key_counts.extension.counts.erase("wang_bindings")
	assert_true(_contains(_errors(nine_key_counts), "extension.counts: exact keys required"))
	var old_wang_cell_count := _fixture()
	old_wang_cell_count.extension.counts.wang_cells = 80
	assert_true(_contains(_errors(old_wang_cell_count), "extension.counts.wang_cells"))
	var wrong_wang_binding_count := _fixture()
	wrong_wang_binding_count.extension.counts.wang_bindings = 79
	assert_true(_contains(_errors(wrong_wang_binding_count),
		"extension.counts.wang_bindings"))
	var missing_binding_array := _fixture()
	missing_binding_array.extension.wang_bindings = []
	assert_true(_contains(_errors(missing_binding_array),
		"extension.wang_bindings: exact array count/order required"))
	var down_alias := _ledger()
	down_alias.floors[1].stair.state = "DOWN"
	assert_true(_contains(Schema.validate_floor_ledger(down_alias),
		"ledger.floors[1].stair.state"))
	var paraphrase := _fixture()
	paraphrase.extension.stop_line = EXPECTED_STOP_LINE.trim_suffix(".")
	assert_true(_contains(_errors(paraphrase), "extension.stop_line"))


func test_wang_pair_pointers_reject_relative_fragment_escape_dash_zero_and_wrong_kind() -> void:
	var fixture := _fixture()
	var pair: Dictionary = fixture.extension.wang_bindings[0].pair
	var invalid_set_pointers := [
		"", "/", "wang_sets/0", "../wang_sets/0", "#/wang_sets/0",
		"https://example.invalid/wang_sets/0", "/wang_sets/0?query", "/wang_sets/0#fragment",
		"/wang_sets/~0", "/wang_sets/~1", "/wang_sets/~2", "/wang_sets/-",
		"/wang_sets/+0", "/wang_sets/-0", "/wang_sets/00", "/wang_sets/0.0",
		"/wang_sets/0e0", "/wang_sets/%30", "/wang_sets/０", "／wang_sets/0",
		"/wang_sets/ 0", "/wang_sets/0 ", "/wang_sets//0", "/wang_sets/0/extra",
		"/wang_sets/5", "/wang_topology/cells/0", "/wang_sets\\0",
	]
	for pointer in invalid_set_pointers:
		pair.wang_set = pointer
		assert_true(_contains(_errors(fixture),
			"extension.wang_bindings[0].pair.wang_set"), "pointer=%s" % pointer)
	pair.wang_set = "/wang_sets/0"
	var invalid_cell_pointers := [
		"", "/", "wang_topology/cells/0", "../wang_topology/cells/0",
		"#/wang_topology/cells/0", "/wang_topology/cells/0?query",
		"/wang_topology/cells/0#fragment", "/wang_topology/~1cells/0",
		"/wang_topology/~0cells/0", "/wang_topology/~2cells/0",
		"/wang_topology/cells/-", "/wang_topology/cells/+0",
		"/wang_topology/cells/-0", "/wang_topology/cells/00",
		"/wang_topology/cells/0.0", "/wang_topology/cells/0e0",
		"/wang_topology/cells/%30", "/wang_topology/cells/０",
		"/wang_topology/cells/ 0", "/wang_topology/cells/0 ",
		"/wang_topology//cells/0", "/wang_topology/cells/0/extra",
		"/wang_topology/cells/16", "/wang_sets/0", "/wang_topology\\cells\\0",
	]
	for pointer in invalid_cell_pointers:
		pair.topology_cell = pointer
		assert_true(_contains(_errors(fixture),
			"extension.wang_bindings[0].pair.topology_cell"), "pointer=%s" % pointer)


func test_all_160_pair_pointers_80_tuples_and_100_candidates_are_independent() -> void:
	var fixture := _fixture()
	var extension: Dictionary = fixture.extension
	var seen_pairs := {}
	var actual_candidate_pointers := PackedStringArray()
	var expected_candidate_pointers := PackedStringArray()
	var actual_semantic_keys := PackedStringArray()
	var expected_semantic_keys := PackedStringArray()
	var resolved_pointer_count := 0
	var resolved_candidate_count := 0
	for order in 80:
		var binding: Dictionary = extension.wang_bindings[order]
		var set_order := int(order / 16)
		var cell_order := order % 16
		var set_pointer := "/wang_sets/%d" % set_order
		var cell_pointer := "/wang_topology/cells/%d" % cell_order
		assert_eq(int(binding.order), order)
		assert_eq(binding.pair.wang_set, set_pointer)
		assert_eq(binding.pair.topology_cell, cell_pointer)
		assert_eq(_resolve_pair_pointer(extension, binding.pair.wang_set),
			extension.wang_sets[set_order])
		resolved_pointer_count += 1
		assert_eq(_resolve_pair_pointer(extension, binding.pair.topology_cell),
			extension.wang_topology.cells[cell_order])
		resolved_pointer_count += 1
		var tuple_key := "%d:%d" % [set_order, cell_order]
		assert_false(seen_pairs.has(tuple_key), "duplicate tuple=" + tuple_key)
		seen_pairs[tuple_key] = true
		var semantic_key := "wang/%s/mask_%02d" % [WANG_CATEGORIES[set_order], cell_order]
		assert_eq(binding.semantic_key, semantic_key)
		var candidate_pointer := "/wang_bindings/%d" % int(binding.order)
		actual_candidate_pointers.append(candidate_pointer)
		expected_candidate_pointers.append("/wang_bindings/%d" % order)
		assert_eq(_resolve_candidate_pointer(extension, candidate_pointer), binding)
		resolved_candidate_count += 1
		actual_semantic_keys.append(str(binding.semantic_key))
		expected_semantic_keys.append(semantic_key)
	assert_eq(resolved_pointer_count, 160)
	assert_eq(seen_pairs.size(), 80)
	for order in CONNECTOR_IDS.size():
		var cell: Dictionary = extension.connector_atlas.cells[order]
		assert_eq(int(cell.order), order)
		assert_eq(cell.connector_id, CONNECTOR_IDS[order])
		var candidate_pointer := "/connector_atlas/cells/%d" % int(cell.order)
		actual_candidate_pointers.append(candidate_pointer)
		expected_candidate_pointers.append("/connector_atlas/cells/%d" % order)
		assert_eq(_resolve_candidate_pointer(extension, candidate_pointer), cell)
		resolved_candidate_count += 1
		actual_semantic_keys.append("connector/" + str(cell.connector_id).trim_prefix(
			"town_connector."))
		expected_semantic_keys.append("connector/" + str(CONNECTOR_IDS[order]).trim_prefix(
			"town_connector."))
	for offset in RUNTIME_PROP_SUFFIXES.size():
		var prop_index := offset + 12
		var prop: Dictionary = extension.props[prop_index]
		var prop_id := "visual_prop.qinghe." + String(RUNTIME_PROP_SUFFIXES[offset])
		assert_eq(int(prop.order), prop_index)
		assert_eq(prop.prop_id, prop_id)
		assert_eq(prop.runtime_file_id, FILE_ROWS[offset + 6][0])
		var candidate_pointer := "/props/%d" % int(prop.order)
		actual_candidate_pointers.append(candidate_pointer)
		expected_candidate_pointers.append("/props/%d" % prop_index)
		assert_eq(_resolve_candidate_pointer(extension, candidate_pointer), prop)
		resolved_candidate_count += 1
		actual_semantic_keys.append("prop/" + str(prop.prop_id).trim_prefix(
			"visual_prop.qinghe."))
		expected_semantic_keys.append("prop/" + String(RUNTIME_PROP_SUFFIXES[offset]))
	assert_eq(resolved_candidate_count, 100)
	assert_eq(actual_candidate_pointers, expected_candidate_pointers)
	assert_eq(actual_semantic_keys, expected_semantic_keys)
	assert_eq(actual_candidate_pointers.size(), 100)
	assert_eq(actual_semantic_keys.size(), 100)
	var unique_pointers := {}
	var unique_keys := {}
	for index in 100:
		var pointer := actual_candidate_pointers[index]
		var semantic_key := actual_semantic_keys[index]
		assert_false(unique_pointers.has(pointer), "duplicate candidate pointer=" + pointer)
		assert_false(unique_keys.has(semantic_key), "duplicate semantic key=" + semantic_key)
		unique_pointers[pointer] = true
		unique_keys[semantic_key] = true
	assert_eq(unique_pointers.size(), 100)
	assert_eq(unique_keys.size(), 100)


func test_wang_cartesian_order_uniqueness_association_only_and_derived_key_reject() -> void:
	var reordered := _fixture()
	var first: Variant = reordered.extension.wang_bindings[0]
	reordered.extension.wang_bindings[0] = reordered.extension.wang_bindings[1]
	reordered.extension.wang_bindings[1] = first
	assert_true(_contains(_errors(reordered), "extension.wang_bindings[0].order"))
	var duplicate := _fixture()
	duplicate.extension.wang_bindings[1].pair = \
		duplicate.extension.wang_bindings[0].pair.duplicate(true)
	assert_true(_contains(_errors(duplicate), "extension.wang_bindings[1].pair.topology_cell"))
	var missing := _fixture()
	missing.extension.wang_bindings.pop_back()
	assert_true(_contains(_errors(missing), "extension.wang_bindings: exact array count/order"))
	var copied_authority := _fixture()
	copied_authority.extension.wang_bindings[0].category = "TERRAIN"
	assert_true(_contains(_errors(copied_authority),
		"extension.wang_bindings[0]: exact keys required"))
	var semantic := _fixture()
	semantic.extension.wang_bindings[0].semantic_key = "wang/terrain/mask_01"
	assert_true(_contains(_errors(semantic), "extension.wang_bindings[0].semantic_key"))


func test_wang_mask_bits_regions_diagonals_sets_and_cell_order_reject() -> void:
	var bit_order := _fixture()
	bit_order.extension.wang_topology.bit_assignment.north = 8
	assert_true(_contains(_errors(bit_order), "wang_topology.bit_assignment.north"))
	var mask_boolean := _fixture()
	mask_boolean.extension.wang_topology.cells[1].north = false
	assert_true(_contains(_errors(mask_boolean), "wang_topology.cells[1].north"))
	var region := _fixture()
	region.extension.wang_topology.cells[15].region[0] += 1
	assert_true(_contains(_errors(region), "wang_topology.cells[15].region[0]"))
	var diagonal := _fixture()
	diagonal.extension.wang_topology.diagonal_semantics = "MATCH_DIAGONALS"
	assert_true(_contains(_errors(diagonal), "wang_topology.diagonal_semantics"))
	var cell_order := _fixture()
	var cell: Variant = cell_order.extension.wang_topology.cells[0]
	cell_order.extension.wang_topology.cells[0] = cell_order.extension.wang_topology.cells[1]
	cell_order.extension.wang_topology.cells[1] = cell
	assert_true(_contains(_errors(cell_order), "wang_topology.cells[0].order"))
	var unplaced_set := _fixture()
	unplaced_set.extension.wang_sets[2].binding_state = "BOUND_EXISTING_LAYOUT"
	assert_true(_contains(_errors(unplaced_set), "wang_sets[2].binding_state"))


func test_connector_component_cells_placement_and_forbidden_variants_reject() -> void:
	var component := _fixture()
	component.extension.connector_atlas.component_rule = "component owns door pixels"
	assert_true(_contains(_errors(component), "connector_atlas.component_rule"))
	var placement := _fixture()
	placement.extension.connector_atlas.cells[0].placement_rule = "close enough"
	assert_true(_contains(_errors(placement), "connector_atlas.cells[0].placement_rule"))
	var forbidden := _fixture()
	forbidden.extension.connector_atlas.forbidden_variants.pop_back()
	assert_true(_contains(_errors(forbidden), "connector_atlas.forbidden_variants"))
	var reordered := _fixture()
	var first: Variant = reordered.extension.connector_atlas.cells[0]
	reordered.extension.connector_atlas.cells[0] = reordered.extension.connector_atlas.cells[1]
	reordered.extension.connector_atlas.cells[1] = first
	assert_true(_contains(_errors(reordered), "connector_atlas.cells[0].order"))
	var wrong_context := _fixture()
	wrong_context.extension.connector_atlas.cells[3].context = "INTERIOR_FLOOR_2"
	assert_true(_contains(_errors(wrong_context), "connector_atlas.cells[3].context"))


func test_props_reject_unplaced_draw_runtime_derivation_gameplay_and_placement_drift() -> void:
	var unplaced_draw := _fixture()
	unplaced_draw.extension.props[12].placements.append({
		"order": 0, "site_id": "street", "floor_id": "exterior",
		"draw_rect_world_px": [0, 0, 32, 32], "source_of_truth": "invented",
		"interaction_authority": "NONE",
	})
	assert_true(_contains(_errors(unplaced_draw), "extension.props[12].placements"))
	var derivation_runtime := _fixture()
	derivation_runtime.extension.props[2].runtime_file_id = "prop_bed"
	assert_true(_contains(_errors(derivation_runtime), "extension.props[2].runtime_file_id"))
	var gameplay := _fixture()
	gameplay.extension.props[13].gameplay_authority = "MARKET_INTERACTION"
	assert_true(_contains(_errors(gameplay), "extension.props[13].gameplay_authority"))
	var stair_rounding := _fixture()
	stair_rounding.extension.props[8].placements[0].draw_rect_world_px = [304, 112, 16, 16]
	assert_true(_contains(_errors(stair_rounding),
		"extension.props[8].placements[0].draw_rect_world_px"))
	var authority := _fixture()
	authority.extension.props[8].placements[0].interaction_authority = ""
	assert_true(_contains(_errors(authority),
		"extension.props[8].placements[0].interaction_authority"))
	var placement_order := _fixture()
	var first: Variant = placement_order.extension.props[8].placements[0]
	placement_order.extension.props[8].placements[0] = \
		placement_order.extension.props[8].placements[1]
	placement_order.extension.props[8].placements[1] = first
	assert_true(_contains(_errors(placement_order),
		"extension.props[8].placements[0].order"))
	var promoted_claim := _fixture()
	promoted_claim.extension.human_acceptance = "PASSED"
	assert_true(_contains(_errors(promoted_claim), "extension.human_acceptance"))


func test_floor_ledger_closed_authority_geometry_stair_bed_and_reachability_reject() -> void:
	var missing := _ledger()
	missing.erase("negative_cases")
	assert_true(_contains(Schema.validate_floor_ledger(missing), "ledger: exact keys required"))
	var role := _ledger()
	role.authority.a36_role = "WRITER_SELF_AUTHORITY"
	assert_true(_contains(Schema.validate_floor_ledger(role), "ledger.authority.a36_role"))
	var collision := _ledger()
	collision.global_invariants.art_is_collision_authority = true
	assert_true(_contains(Schema.validate_floor_ledger(collision),
		"ledger.global_invariants.art_is_collision_authority"))
	var floor_order := _ledger()
	var first: Variant = floor_order.floors[0]
	floor_order.floors[0] = floor_order.floors[1]
	floor_order.floors[1] = first
	assert_true(_contains(Schema.validate_floor_ledger(floor_order), "ledger.floors[0].order"))
	var partition := _ledger()
	partition.floors[0].partitions.reverse()
	assert_true(_contains(Schema.validate_floor_ledger(partition),
		"ledger.floors[0].partitions[0].world_cells"))
	var stair_alias := _ledger()
	stair_alias.floors[0].stair.state = "UP"
	assert_true(_contains(Schema.validate_floor_ledger(stair_alias),
		"ledger.floors[0].stair.state"))
	var stair_offset := _ledger()
	stair_offset.floors[0].stair.consumer_draw_offset_px = [0, 0]
	assert_true(_contains(Schema.validate_floor_ledger(stair_offset),
		"ledger.floors[0].stair.consumer_draw_offset_px"))
	var bed_rounding := _ledger()
	bed_rounding.floors[5].bed.component_local_rect_px = [16, 32, 32, 32]
	assert_true(_contains(Schema.validate_floor_ledger(bed_rounding),
		"ledger.floors[5].bed.component_local_rect_px"))
	var floor_two_door := _ledger()
	floor_two_door.floors[5].door.connector_id = "town_connector.door_interior_north"
	assert_true(_contains(Schema.validate_floor_ledger(floor_two_door),
		"ledger.floors[5].door.connector_id"))
	var reachable := _ledger()
	reachable.floors[7].reachable_cell_count = 175
	assert_true(_contains(Schema.validate_floor_ledger(reachable),
		"ledger.floors[7].reachable_cell_count"))
	var extra_floor := _ledger()
	extra_floor.floors.append(extra_floor.floors[7].duplicate(true))
	assert_true(_contains(Schema.validate_floor_ledger(extra_floor),
		"ledger.floors: exact array count/order required"))
	var coordinate_missing := _ledger()
	coordinate_missing.coordinate_system.erase("ordering")
	assert_true(_contains(Schema.validate_floor_ledger(coordinate_missing),
		"ledger.coordinate_system: exact keys required"))
	var coordinate_extra := _ledger()
	coordinate_extra.coordinate_system.future_key = true
	assert_true(_contains(Schema.validate_floor_ledger(coordinate_extra),
		"ledger.coordinate_system: exact keys required"))
	var coordinate_wrong_type := _ledger()
	coordinate_wrong_type.coordinate_system = []
	assert_true(_contains(Schema.validate_floor_ledger(coordinate_wrong_type),
		"ledger.coordinate_system: exact type required"))
	var counts_missing := _ledger()
	counts_missing.closed_counts.erase("floor_count")
	assert_true(_contains(Schema.validate_floor_ledger(counts_missing),
		"ledger.closed_counts: exact keys required"))
	var counts_extra := _ledger()
	counts_extra.closed_counts.future_key = true
	assert_true(_contains(Schema.validate_floor_ledger(counts_extra),
		"ledger.closed_counts: exact keys required"))
	var counts_wrong_type := _ledger()
	counts_wrong_type.closed_counts = []
	assert_true(_contains(Schema.validate_floor_ledger(counts_wrong_type),
		"ledger.closed_counts: exact type required"))


func test_floor_public_gates_negatives_evidence_and_exact_byte_reference_reject_drift() -> void:
	var gate := _ledger()
	gate.admission_gates[0] = "approximately matches layout"
	assert_true(_contains(Schema.validate_floor_ledger(gate), "ledger.admission_gates[0]"))
	var negative := _ledger()
	negative.negative_cases.pop_back()
	assert_true(_contains(Schema.validate_floor_ledger(negative), "ledger.negative_cases"))
	var ceiling := _ledger()
	ceiling.evidence_ceiling = "production art accepted"
	assert_true(_contains(Schema.validate_floor_ledger(ceiling), "ledger.evidence_ceiling"))
	var changed_bytes := _fixture()
	changed_bytes.floor_bytes.append(10)
	var errors := _errors(changed_bytes)
	assert_true(_contains(errors, "supplied floor bytes hash mismatch"))
	assert_true(_contains(errors, "supplied floor byte count mismatch"))
	var stale_ref := _fixture()
	stale_ref.extension.floor_fit_ledger_ref.sha256 = "0".repeat(64)
	assert_true(_contains(_errors(stale_ref), "extension.floor_fit_ledger_ref.sha256"))


func test_errors_are_stably_sorted_and_invalid_inputs_remain_unmodified() -> void:
	var fixture := _fixture()
	fixture.extension.counts.semantic_bindings = 99
	fixture.extension.props[13].gameplay_authority = "COLLISION"
	var extension_before := JSON.stringify(fixture.extension)
	var floor_before: PackedByteArray = fixture.floor_bytes.duplicate()
	var bundle_before: Dictionary = fixture.bundle.duplicate(true)
	var first := _errors(fixture)
	var second := _errors(fixture)
	assert_eq(first, second)
	var sorted := first.duplicate()
	sorted.sort()
	assert_eq(first, sorted)
	var reverse_fixture := {
		"extension": fixture.extension.duplicate(true),
		"floor_bytes": fixture.floor_bytes.duplicate(),
		"bundle": _reverse_bundle(fixture.bundle),
	}
	assert_eq(_errors(reverse_fixture), first)
	var expected_reverse_keys: Array = fixture.bundle.keys()
	expected_reverse_keys.reverse()
	assert_eq(reverse_fixture.bundle.keys(), expected_reverse_keys)
	assert_eq(JSON.stringify(fixture.extension), extension_before)
	assert_eq(fixture.floor_bytes, floor_before)
	assert_eq(fixture.bundle, bundle_before)


func test_decimal_integer_identity_is_checked_before_float_rounding() -> void:
	var fixture := _fixture()
	var source := _extension_bytes(fixture).get_string_from_utf8()
	var marker := "\"schema_version\":1.0"
	assert_true(source.contains(marker))
	for token in ["1.00000000000000001", "0.99999999999999999", "100000000000000001e-17"]:
		var changed := source.replace(marker, "\"schema_version\":" + token)
		var errors := Schema.validate_bundle(changed.to_utf8_buffer(), fixture.floor_bytes,
			fixture.bundle)
		assert_true(_contains(errors, "nonintegral JSON number"), "token=%s errors=%s" % [token, errors])
	for token in ["1.0", "100e-2", "10e-1", "0.01e2", "1e+000000000000000000000"]:
		var changed := source.replace(marker, "\"schema_version\":" + token)
		assert_eq(Schema.validate_bundle(changed.to_utf8_buffer(), fixture.floor_bytes,
			fixture.bundle), PackedStringArray(), "token=%s" % token)
	var count: int = fixture.extension.files[0].byte_count
	var count_marker := "\"byte_count\":%d" % count
	assert_true(source.contains(count_marker))
	var fractional_count := source.replace(count_marker, count_marker + ".00000000000000001")
	assert_true(_contains(Schema.validate_bundle(fractional_count.to_utf8_buffer(),
		fixture.floor_bytes, fixture.bundle), "nonintegral JSON number"))
	assert_eq(_extension_bytes(fixture).get_string_from_utf8(), source)
