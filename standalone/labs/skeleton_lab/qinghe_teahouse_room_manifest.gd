class_name QingheTeahouseRoomManifest
extends RefCounted
## Strict optional presentation-only A63 room admission; no gameplay authority.

const ROOT := "res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/"
const SOURCE_IMPORT_ROOT := "res://runtime_receipts/source_imports/"
const TOPOLOGY_ID := "topology.arena.qinghe_east_teahouse_floor_1"
const FILE_PINS := {
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_east_tea_table.png": [230, "7f9ef92c1094e3a4109e00987076c94dc49ef102b6a29dda58c952e53bc7fa94"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_east_tea_table.png.import": [1049, "988c50d02d5441d5ebda62025eccc42cc8f1213a71eab599e8594cf6596c3528"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_tea_counter.png": [212, "f28b048d7e4ec91129e160714b36ffa90528df4b27cc09b6e75c9a951ff4421d"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_tea_counter.png.import": [1039, "32115fdf9186cac1fccbf0a93b19c007288ea0b9094249947931abc86940a46c"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_teahouse_partition_lower.png": [202, "906ea149e79754ea8597975a90e82a4b3c71372b5b9d09bd72712350ac007ab8"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_teahouse_partition_lower.png.import": [1079, "9ede77ae01504fa1af86c78bf86739b9ca29b86ff6aa25280752e22da8222140"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_teahouse_partition_upper.png": [202, "906ea149e79754ea8597975a90e82a4b3c71372b5b9d09bd72712350ac007ab8"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/contact_shadow_teahouse_partition_upper.png.import": [1078, "de75384673ac2fce8e363bf910f7f2421fdc7be4a0906002f74bc3b4466bfb9e"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/floor_material.png": [3600, "02226ff3085db837229726430e174ff3e24981778c3c2c3d2fcb70605cd7ae93"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/floor_material.png.import": [1004, "0d86580bb5d57008beb19deaaeeb1f113d7bcdf2cb43c6fc9a2818d73f5df191"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_east_tea_table.png": [896, "c26db879fcf73c3159c59ae829b3719af6f58e9ffe8e689713735c6e9d3cdd36"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_east_tea_table.png.import": [1033, "1a8ebfd70429881ba281a52c1c742b5bca7281bfc7e34398bdf6de387eff6b5a"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_tea_counter.png": [738, "00fae2d1d3be6466cddaff0ec9f93e2aed51829f436942f662f9dc0bf8ac6378"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_tea_counter.png.import": [1025, "08553a00b883b377f1eea1fce140ae2275333fbfc7417d925078c192eea7ed41"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_teahouse_partition_lower.png": [660, "613ccd7c13375507befe6ab9bba659e00645bcf469caf873dc9ac0409c9f63bc"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_teahouse_partition_lower.png.import": [1063, "78e4d8aec47845b306786fbabf0c039964f061241651eee45467f632520b8b23"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_teahouse_partition_upper.png": [651, "4b316820e4300d087db64b7c61c063f16f660a4ee8821e8a4a00715427b3526e"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/furniture_teahouse_partition_upper.png.import": [1064, "d37227b9644002f73ec9dfc5677e5ec34ec2b7cfd6f6b12dc0576fc74a8b0dbf"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/manifest.json": [9696, "0ff06b17e0225fe1b8c92766771ecaf102fe642e08ad59252ca05d9b424b3fb7"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/PROVENANCE.md": [1135, "97942e6ebe09d13da76ecfedc92402a81d4c6fb95f1ae887ae79647a9b13fff1"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/SELECTED_SOURCE_MEMBERS.json": [9306, "57dc13f037e9fb197ac442ce32207e7acd46b146b4ef20dac9c46c4564bce61a"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/wall_perimeter.png": [1974, "6e66283734ee2703d83c3e07a8a2fe451ed77d40d78887dbc511543976138af5"],
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/wall_perimeter.png.import": [1004, "7e1afe9b9846269db1783217fa15d770b7d2178a72549c33a47860660d3ca935"],
}
const ARENA_JSON := "{\"schema_version\":2,\"id\":\"topology.arena.qinghe_east_teahouse_floor_1\",\"display_name\":\"清河东门茶棚·一层\",\"zones\":[{\"id\":\"teahouse_west\",\"owner\":\"player\",\"width\":5,\"height\":5,\"tags\":[\"indoor\",\"teahouse\"],\"origin\":[0,0]},{\"id\":\"teahouse_east\",\"owner\":\"enemy\",\"width\":5,\"height\":5,\"tags\":[\"indoor\",\"teahouse\"],\"origin\":[5,0]}],\"contact_edges\":[{\"a\":\"teahouse_west\",\"b\":\"teahouse_east\",\"portals\":[{\"a_cell\":[4,2],\"b_cell\":[0,2]}]}],\"exit_zone\":\"teahouse_west\",\"enemy_max_onfield\":1,\"reinforce_zones\":[\"teahouse_east\"],\"deployment_bands\":[{\"side\":\"player\",\"boundary\":\"west\",\"positions\":[{\"zone\":\"teahouse_west\",\"cell\":[0,0]},{\"zone\":\"teahouse_west\",\"cell\":[0,2]},{\"zone\":\"teahouse_west\",\"cell\":[0,4]}],\"min_opponent_distance\":6},{\"side\":\"enemy\",\"boundary\":\"east\",\"positions\":[{\"zone\":\"teahouse_east\",\"cell\":[4,0]},{\"zone\":\"teahouse_east\",\"cell\":[4,2]},{\"zone\":\"teahouse_east\",\"cell\":[4,4]}],\"min_opponent_distance\":6}],\"obstacles\":[{\"key\":\"tea_counter\",\"zone\":\"teahouse_west\",\"cell\":[2,2],\"traversal\":\"costly\",\"move_cost\":5,\"use_kind\":\"none\",\"use_cells\":[],\"modifiers\":{}},{\"key\":\"teahouse_partition_upper\",\"zone\":\"teahouse_west\",\"cell\":[4,1],\"traversal\":\"blocked\",\"move_cost\":0,\"use_kind\":\"chokepoint\",\"use_cells\":[[4,2]],\"modifiers\":{\"attack_flat\":1}},{\"key\":\"teahouse_partition_lower\",\"zone\":\"teahouse_west\",\"cell\":[4,3],\"traversal\":\"blocked\",\"move_cost\":0,\"use_kind\":\"none\",\"use_cells\":[],\"modifiers\":{}},{\"key\":\"east_tea_table\",\"zone\":\"teahouse_east\",\"cell\":[2,1],\"traversal\":\"blocked\",\"move_cost\":0,\"use_kind\":\"cover\",\"use_cells\":[[2,2]],\"modifiers\":{\"defense_flat\":1,\"evasion_bp\":200}}]}"


## The installed root observes inherited Field/ancestor transforms. Control's
## item_rect_changed only observes rect layout, not scale/rotation changes.
class RoomLayer extends Node2D:
	signal geometry_changed

	func _init() -> void:
		set_notify_transform(true)

	func _notification(what: int) -> void:
		if what == NOTIFICATION_TRANSFORM_CHANGED and is_inside_tree():
			geometry_changed.emit()


## Complete detached bytes are used by regression tests; production always reads
## the fixed inventory below. There is no caller-selected root or trust pin.
static func read_bundle() -> Dictionary:
	var directory := DirAccess.open(ROOT)
	if directory == null:
		return {}
	directory.include_hidden = true
	if not directory.get_directories().is_empty():
		return {}
	var names := directory.get_files()
	if names.size() != FILE_PINS.size():
		return {}
	var bundle := {}
	for name in names:
		var path := ROOT + name
		if not FILE_PINS.has(path):
			return {}
		var read_path := path
		if name.ends_with(".png.import"):
			var preserved := SOURCE_IMPORT_ROOT + path.trim_prefix("res://")
			if FileAccess.file_exists(preserved):
				read_path = preserved
		bundle[path] = FileAccess.get_file_as_bytes(read_path)
	return bundle


static func validate_bundle(bundle: Dictionary) -> Dictionary:
	var rejected := {"admitted": false, "files": []}
	if bundle.size() != FILE_PINS.size():
		return rejected
	for path in FILE_PINS:
		if not bundle.has(path) or typeof(bundle[path]) != TYPE_PACKED_BYTE_ARRAY:
			return rejected
		var bytes: PackedByteArray = bundle[path]
		var pin: Array = FILE_PINS[path]
		if bytes.size() != pin[0] or sha256(bytes) != pin[1]:
			return rejected
	# The exact fixed-LF manifest pin closes every field, type, ordered resource,
	# lineage and geometry value, including duplicate/extra/path aliases. No
	# partial parse or a caller's rehashed replacement can supply trusted data.
	var manifest: Dictionary = JSON.parse_string((bundle[ROOT + "manifest.json"] as PackedByteArray).get_string_from_utf8())
	for entry in manifest["files"]:
		var image := Image.new()
		if image.load_png_from_buffer(bundle[entry["path"]]) != OK:
			return rejected
		image.convert(Image.FORMAT_RGBA8)
		if not _image_matches(image, entry):
			return rejected
	return {"admitted": true, "files": (manifest["files"] as Array).duplicate(true)}


static func load_default() -> Dictionary:
	var admitted := validate_bundle(read_bundle())
	var rejected := {"admitted": false, "textures": {}, "files": []}
	if not admitted["admitted"]:
		return rejected
	var textures := {}
	for entry in admitted["files"]:
		var resource: Resource = load(entry["path"])
		if not resource is Texture2D:
			return rejected
		var image := (resource as Texture2D).get_image()
		if image == null:
			return rejected
		image.convert(Image.FORMAT_RGBA8)
		if not _image_matches(image, entry):
			return rejected
		textures[entry["id"]] = resource
	return {"admitted": true, "textures": textures, "files": admitted["files"]}


static func _image_matches(image: Image, entry: Dictionary) -> bool:
	return image.get_width() == entry["dimensions"][0] \
		and image.get_height() == entry["dimensions"][1] \
		and sha256(image.get_data()) == entry["rgba_sha256"]


static func sha256(bytes: PackedByteArray) -> String:
	var hashing := HashingContext.new()
	if hashing.start(HashingContext.HASH_SHA256) != OK or hashing.update(bytes) != OK:
		return ""
	return hashing.finish().hex_encode()


## Exact recursive semantics permit only equal finite integral JSON numbers;
## booleans never compare as integers. Arrays and all closed keys are retained.
static func typed_equal(actual: Variant, expected: Variant) -> bool:
	var expected_type := typeof(expected)
	var actual_type := typeof(actual)
	if expected_type in [TYPE_INT, TYPE_FLOAT]:
		return actual_type in [TYPE_INT, TYPE_FLOAT] and is_finite(float(actual)) \
			and float(actual) == floor(float(actual)) and actual == expected
	if actual_type != expected_type:
		return false
	if expected_type == TYPE_DICTIONARY:
		if actual.size() != expected.size():
			return false
		for key in expected:
			if not actual.has(key) or not typed_equal(actual[key], expected[key]):
				return false
		return true
	if expected_type == TYPE_ARRAY:
		if actual.size() != expected.size():
			return false
		for index in range(expected.size()):
			if not typed_equal(actual[index], expected[index]):
				return false
		return true
	return actual == expected


static func supports_arena(arena: TacticalMapSpec, replay: Dictionary) -> bool:
	var source: Variant = replay.get("source")
	# The existing parser canonicalizes an undirected edge's endpoints and swaps
	# both portal cells together. Normalize the frozen expected source through
	# that same public parser; compare every resulting typed semantic field.
	var expected := TacticalMapSpec.from_json_string(ARENA_JSON)
	return arena != null and typeof(source) == TYPE_DICTIONARY \
		and typeof(source.get("topology_id")) == TYPE_STRING \
		and source["topology_id"] == TOPOLOGY_ID \
		and typeof(source.get("report_schema_version")) == TYPE_INT \
		and source["report_schema_version"] == 3 \
		and expected != null and typed_equal(arena.to_dict(), expected.to_dict())


static func supports_geometry(screen: Control, field: Control, layout: Dictionary) -> bool:
	if not screen.is_inside_tree() or not field.is_inside_tree():
		return false
	if screen.get_viewport_rect().size != Vector2(640, 360) \
			or screen.size != Vector2(640, 360) \
			or field.get_global_rect() != Rect2(62, 51, 516, 260):
		return false
	for item in [screen, field]:
		var transform: Transform2D = item.get_global_transform()
		if transform.x != Vector2.RIGHT or transform.y != Vector2.DOWN:
			return false
	return layout.get("cell_size") == Vector2(50, 50) \
		and layout.get("board_origin") == Vector2(8, 3) \
		and layout.get("board_size") == Vector2(500, 250) \
		and layout.get("grid_columns") == 10 and layout.get("grid_rows") == 5
