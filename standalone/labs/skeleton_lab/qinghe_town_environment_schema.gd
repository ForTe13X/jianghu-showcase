class_name QingheTownEnvironmentSchema
extends RefCounted
## Pure detached validator for the accepted A38.2 Qinghe presentation schema.
## It deliberately has no filesystem, ResourceLoader, texture, runtime-binding,
## state, save, reducer, network, or RNG surface.

const ROOT := "res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/"
const EXTENSION_PATH := ROOT + "admission/environment_extension_v1.json"
const FLOOR_LEDGER_PATH := ROOT + "admission/floor_fit_ledger_v1.json"
const PACK_ID := "pack.qinghe.town.runtime.v1"
const EXTENSION_ID := "jianghu.qinghe_town_environment_extension"
const FLOOR_LEDGER_ID := "jianghu.qinghe_town_floor_fit_ledger"
const CONSUMER := "A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR"
const LAYOUT_HEAD := "15f0042bc9e8e451f25415ba07ef2456021b2043"
const LAYOUT_TREE := "11dfc932ee3ee824589ddee0b0179160fb511160"
const LAYOUT_PATH := "godot/labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd"
const LAYOUT_BLOB := "ccf6dc0706ffc1be6a5934835aebf6abe4353f5d"
const LAYOUT_SHA256 := "a86aaeefa44a7c0bdeeecbdba7d09b419327cf3e503f6ad7ce96f469707e9fd4"
const FLOOR_LEDGER_SHA256 := "7ce68ebbfe9de519f34ae5fad6bdd15171f88cf5d8b8479da32af21b74ac6fd2"
const FLOOR_LEDGER_BYTE_COUNT := 16876
const DECISION_QUESTION := "May these exact Qinghe Town Wang, door-connector, and modular-prop presentation bindings join a newly reviewed complete Town catalog without changing layout or gameplay authority?"
const STOP_LINE := "Presentation assets only; do not infer collision, interaction, state, save, RNG, simulation, runtime admission, gameplay completion, or Human Acceptance."

const EXTENSION_KEYS := ["schema_id", "schema_version", "pack_id", "classification",
	"consumer", "asset_root", "decision_question", "stop_line", "runtime_binding_status",
	"human_acceptance", "layout_authority", "floor_fit_ledger_ref", "common_import_policy",
	"counts", "files", "wang_topology", "wang_sets", "wang_bindings", "connector_atlas",
	"props"]
const FLOOR_LEDGER_KEYS := ["schema_id", "schema_version", "status", "pack_id", "authority",
	"coordinate_system", "closed_counts", "global_invariants", "floors", "admission_gates",
	"negative_cases", "evidence_ceiling", "human_acceptance", "handoff_token"]
const LAYOUT_AUTHORITY_KEYS := ["head_sha", "tree_sha", "path", "git_blob_sha1", "sha256"]
const REF_KEYS := ["path", "sha256", "byte_count"]
const IMPORT_POLICY_KEYS := ["compress_mode", "mipmaps_generate", "fix_alpha_border",
	"premult_alpha", "size_limit", "runtime_filter", "runtime_repeat"]
const COUNTS_KEYS := ["runtime_pngs", "runtime_import_sidecars", "semantic_bindings",
	"wang_sets", "wang_cells", "wang_bindings", "connector_cells", "prop_entries",
	"runtime_prop_files", "derivation_only_props"]
const FILE_KEYS := ["id", "path", "sha256", "byte_count", "width", "height", "alpha_mode",
	"import_path", "import_sha256", "import_byte_count", "role"]
const WANG_TOPOLOGY_KEYS := ["topology_id", "id_authority", "kind", "bit_assignment",
	"boundary_rule", "membership_rule", "diagonal_semantics", "mask_order", "cells"]
const WANG_CELL_KEYS := ["order", "mask", "north", "east", "south", "west", "atlas_cell",
	"region"]
const WANG_SET_KEYS := ["order", "wang_id", "category", "source_master_member_path",
	"runtime_file_id", "runtime_path", "png_px", "content_region", "cell_px", "pivot",
	"topology_id", "layer_role", "binding_state", "selection_authority",
	"semantic_key_pattern"]
const WANG_BINDING_KEYS := ["order", "pair", "semantic_key"]
const WANG_PAIR_KEYS := ["wang_set", "topology_cell"]
const CONNECTOR_ATLAS_KEYS := ["atlas_id", "id_authority", "source_master_member_path",
	"runtime_file_id", "runtime_path", "png_px", "content_region", "cell_px", "pivot",
	"composition_mode", "component_rule", "cells", "forbidden_variants"]
const CONNECTOR_CELL_KEYS := ["order", "connector_id", "edge", "context", "atlas_cell",
	"region", "placement_rule"]
const PROP_KEYS := ["order", "prop_id", "source_member_path", "disposition",
	"runtime_file_id", "runtime_path", "png_px", "region", "pivot", "z_index",
	"occlusion_mode", "binding_state", "placements", "gameplay_authority"]
const PLACEMENT_KEYS := ["order", "site_id", "floor_id", "draw_rect_world_px",
	"source_of_truth", "interaction_authority"]
const FLOOR_AUTHORITY_KEYS := ["a35_head_sha", "a35_tree_sha", "a35_role", "a36_head_sha",
	"a36_tree_sha", "a36_role", "a26_head_sha", "a26_tree_sha", "layout_path",
	"layout_git_blob_sha1", "layout_sha256", "town_screen_path",
	"town_screen_git_blob_sha1", "town_screen_sha256", "town_screen_role",
	"skeleton_contract_git_blob_sha1", "skeleton_spec_git_blob_sha1"]
const COORDINATE_KEYS := ["cell_size_px", "map_grid_cells", "map_px",
	"world_cell_rect_formula", "component_local_cell_formula", "rect_order", "ordering"]
const FLOOR_COUNT_KEYS := ["building_count", "floor_count", "partition_rect_count",
	"stair_floor_assignment_count", "rest_bed_assignment_count"]
const GLOBAL_INVARIANT_KEYS := ["collision_owner", "art_is_collision_authority",
	"floor_ring_rule", "floor_2_buildings", "stair_buildings", "bed_buildings",
	"stair_draw_offset_px", "stair_draw_offset_is_gameplay_authority",
	"floor_pixels_may_change_collision", "floor_pixels_may_create_interactions"]
const FLOOR_KEYS := ["order", "building_id", "floor_id", "footprint_world_cells",
	"floor_runtime_path", "door", "partitions", "stair", "bed", "reachable_cell_count"]
const DOOR_KEYS := ["world_cell", "edge", "floor_role", "world_rect_px",
	"component_local_rect_px", "connector_id"]
const PARTITION_KEYS := ["order", "world_cells", "component_local_cells", "world_rect_px",
	"component_local_rect_px"]
const STAIR_KEYS := ["state", "world_cell", "component_local_cell", "authority_world_rect_px",
	"component_local_rect_px", "consumer_draw_offset_px", "consumer_draw_rect_world_px",
	"interaction_zone_world_px", "prop_id"]
const BED_KEYS := ["state", "visual_rect_world_px", "component_local_rect_px",
	"interaction_zone_world_px", "prop_id"]

const ID_AUTHORITY := "CONSUMER_LOCAL_PRESENTATION_KEY_NOT_GLOBAL_CONTENT_ID_OR_TAG"
const TOPOLOGY_ID := "town_wang_topology.nesw_4bit_v1"
const CONNECTOR_COMPONENT_RULE := "The building component leaves the exact door rect transparent; exactly one connector cell supplies its pixels. Composite evidence, not the component alone, must make the door readable."

const ADAM7_PASSES := [[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4],
	[0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]]

# id, relative path, width, height, role
const FILE_ROWS := [
	["wang_terrain_nesw16", "terrain/wang/terrain_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_road_nesw16", "terrain/wang/road_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_water_nesw16", "terrain/wang/water_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_wall_nesw16", "terrain/wang/wall_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["wang_interior_nesw16", "terrain/wang/interior_nesw16.png", 80, 80, "TOWN_WANG_ATLAS"],
	["connector_door_transitions", "terrain/connectors/door_transitions.png", 80, 32,
		"TOWN_CONNECTOR_ATLAS"],
	["prop_notice_board_blank", "props/notice_board_blank.png", 32, 32, "TOWN_MODULAR_PROP"],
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
	["prop_sign_post_station", "props/sign_post_station.png", 32, 32, "TOWN_MODULAR_PROP"],
	["prop_sign_six_doors", "props/sign_six_doors.png", 32, 32, "TOWN_MODULAR_PROP"],
]

# wang id, category, master, file id, layer, state, selection authority
const WANG_SET_ROWS := [
	["town_wang.terrain", "TERRAIN", "source/terrain/terrain_wang_master.png",
		"wang_terrain_nesw16", "EXTERIOR_BASE", "BOUND_EXISTING_LAYOUT",
		"QingheTownLayout.is_road(cell)==false on exterior ground cells; building component coverage remains separate"],
	["town_wang.road", "ROAD", "source/terrain/road_wang_master.png",
		"wang_road_nesw16", "EXTERIOR_SURFACE", "BOUND_EXISTING_LAYOUT",
		"QingheTownLayout.is_road(cell)==true"],
	["town_wang.water", "WATER", "source/terrain/water_wang_master.png",
		"wang_water_nesw16", "EXTERIOR_DECOR", "CATALOG_ONLY_UNPLACED",
		"NONE_UNTIL_SEPARATE_PRESENTATION_CELL_LEDGER; never collision authority"],
	["town_wang.wall", "WALL", "source/terrain/wall_wang_master.png",
		"wang_wall_nesw16", "EXTERIOR_DECOR", "CATALOG_ONLY_UNPLACED",
		"NONE_UNTIL_SEPARATE_PRESENTATION_CELL_LEDGER; never collision authority"],
	["town_wang.interior", "INTERIOR", "source/terrain/interior_wang_master.png",
		"wang_interior_nesw16", "INTERIOR_BASE", "CATALOG_ONLY_UNPLACED",
		"NONE_WHILE_COMPLETE_FLOOR_RASTERS_OWN_INTERIOR_PRESENTATION"],
]

# connector id, edge, context, exact placement rule
const CONNECTOR_ROWS := [
	["town_connector.door_exterior_south", "SOUTH", "EXTERIOR",
		"Replace the exact south-edge door_world_rect while exterior+roof is active."],
	["town_connector.door_interior_south", "SOUTH", "INTERIOR_FLOOR_1",
		"Replace the exact south-edge door_world_rect only on validated floor_1."],
	["town_connector.door_exterior_north", "NORTH", "EXTERIOR",
		"Replace the exact north-edge door_world_rect while exterior+roof is active."],
	["town_connector.door_interior_north", "NORTH", "INTERIOR_FLOOR_1",
		"Replace the exact north-edge door_world_rect only on validated floor_1."],
]

# suffix, disposition, runtime file id, z, occlusion, binding state
const PROP_ROWS := [
	["tea_counter", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["tea_table", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["bed", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["food_table", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["clothing_rack", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["clinic_shelf", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["medicine_counter", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["inn_counter", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["stairs_up", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["stairs_down", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["post_desk", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["six_doors_desk", "EMBEDDED_DERIVATION_ONLY", null, 0, "NONE", "DERIVATION_ONLY"],
	["notice_board_blank", "STANDALONE_PRESENTATION", "prop_notice_board_blank", 15,
		"NONE", "CATALOG_ONLY_UNPLACED"],
	["market_stall", "STANDALONE_PRESENTATION", "prop_market_stall", 30,
		"DRAW_ORDER_ONLY", "BOUND_EXISTING_LAYOUT"],
	["cart", "STANDALONE_PRESENTATION", "prop_cart", 20, "NONE", "CATALOG_ONLY_UNPLACED"],
	["lantern", "STANDALONE_PRESENTATION", "prop_lantern", 40, "DRAW_ORDER_ONLY",
		"CATALOG_ONLY_UNPLACED"],
	["crates", "STANDALONE_PRESENTATION", "prop_crates", 20, "NONE",
		"CATALOG_ONLY_UNPLACED"],
	["sacks", "STANDALONE_PRESENTATION", "prop_sacks", 20, "NONE",
		"CATALOG_ONLY_UNPLACED"],
	["barrel", "STANDALONE_PRESENTATION", "prop_barrel", 20, "NONE",
		"CATALOG_ONLY_UNPLACED"],
	["fence_post", "STANDALONE_PRESENTATION", "prop_fence_post", 20, "NONE",
		"CATALOG_ONLY_UNPLACED"],
	["tree", "STANDALONE_PRESENTATION", "prop_tree", 40, "DRAW_ORDER_ONLY",
		"CATALOG_ONLY_UNPLACED"],
	["shrub", "STANDALONE_PRESENTATION", "prop_shrub", 20, "NONE",
		"CATALOG_ONLY_UNPLACED"],
	["sign_yunshang_cloth", "STANDALONE_PRESENTATION", "prop_sign_yunshang_cloth", 15,
		"NONE", "BOUND_EXISTING_LAYOUT"],
	["sign_huichun_clinic", "STANDALONE_PRESENTATION", "prop_sign_huichun_clinic", 15,
		"NONE", "BOUND_EXISTING_LAYOUT"],
	["sign_east_teahouse", "STANDALONE_PRESENTATION", "prop_sign_east_teahouse", 15,
		"NONE", "BOUND_EXISTING_LAYOUT"],
	["sign_sihai_inn", "STANDALONE_PRESENTATION", "prop_sign_sihai_inn", 15,
		"NONE", "BOUND_EXISTING_LAYOUT"],
	["sign_post_station", "STANDALONE_PRESENTATION", "prop_sign_post_station", 15,
		"NONE", "BOUND_EXISTING_LAYOUT"],
	["sign_six_doors", "STANDALONE_PRESENTATION", "prop_sign_six_doors", 15,
		"NONE", "BOUND_EXISTING_LAYOUT"],
]

const PROP_PLACEMENTS := {
	2: [["qinghe.sihai_inn", "floor_2", [180, 607, 32, 32],
		"FLOOR_FIT_LEDGER order 5; embed into sihai_inn_floor_2",
		"QingheTownLayout.sihai_inn_rest_zone=[164,591,64,64]"]],
	8: [
		["qinghe.yunshang_cloth", "floor_1", [306, 114, 16, 16],
			"FLOOR_FIT_LEDGER order 0; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review",
			"QingheTownLayout.stair_zone([19,7]).grow(8)"],
		["qinghe.sihai_inn", "floor_1", [370, 770, 16, 16],
			"FLOOR_FIT_LEDGER order 4; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review",
			"QingheTownLayout.stair_zone([23,48]).grow(8)"],
	],
	9: [
		["qinghe.yunshang_cloth", "floor_2", [306, 114, 16, 16],
			"FLOOR_FIT_LEDGER order 1; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review",
			"QingheTownLayout.stair_zone([19,7]).grow(8)"],
		["qinghe.sihai_inn", "floor_2", [370, 770, 16, 16],
			"FLOOR_FIT_LEDGER order 5; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review",
			"QingheTownLayout.stair_zone([23,48]).grow(8)"],
	],
	13: [["street", "exterior", [824, 440, 32, 32],
		"QingheTownLayout.JUNCTION_POSITION-[16,16]",
		"QingheTownLayout.JUNCTION_POSITION and existing market radius"]],
	22: [["street", "exterior", [216, 272, 32, 32],
		"yunshang door_world_rect.position+[-8,-16]", "NONE"]],
	23: [["street", "exterior", [520, 272, 32, 32],
		"huichun door_world_rect.position+[-8,-16]", "NONE"]],
	24: [["street", "exterior", [840, 272, 32, 32],
		"east_teahouse door_world_rect.position+[-8,-16]", "NONE"]],
	25: [["street", "exterior", [264, 560, 32, 32],
		"sihai door_world_rect.position+[-8,-16]", "NONE"]],
	26: [["street", "exterior", [648, 560, 32, 32],
		"post_station door_world_rect.position+[-8,-16]", "NONE"]],
	27: [["street", "exterior", [1192, 560, 32, 32],
		"six_doors door_world_rect.position+[-8,-16]", "NONE"]],
}

# building, floor, footprint, door cell, edge, role, connector, partitions,
# stair state/cell, bed, reachable count
const FLOOR_ROWS := [
	["qinghe.yunshang_cloth", "floor_1", [8, 5, 13, 14], [14, 18], "south",
		"ENTRY_EXIT", "town_connector.door_interior_south",
		[[15, 6, 1, 4], [15, 11, 1, 5]], "STAIRS_UP", [19, 7], false, 124],
	["qinghe.yunshang_cloth", "floor_2", [8, 5, 13, 14], [14, 18], "south",
		"SOLID_BOUNDARY", null, [[13, 10, 2, 1], [16, 10, 2, 1]],
		"STAIRS_DOWN", [19, 7], false, 128],
	["qinghe.huichun_clinic", "floor_1", [27, 5, 13, 14], [33, 18], "south",
		"ENTRY_EXIT", "town_connector.door_interior_south",
		[[34, 11, 2, 1], [37, 11, 2, 1]], "NONE", null, false, 129],
	["qinghe.east_teahouse", "floor_1", [46, 4, 15, 15], [53, 18], "south",
		"ENTRY_EXIT", "town_connector.door_interior_south",
		[[53, 5, 1, 4], [53, 10, 1, 4]], "NONE", null, false, 162],
	["qinghe.sihai_inn", "floor_1", [10, 36, 15, 15], [17, 36], "north",
		"ENTRY_EXIT", "town_connector.door_interior_north",
		[[17, 39, 1, 4], [17, 44, 1, 6]], "STAIRS_UP", [23, 48], false, 160],
	["qinghe.sihai_inn", "floor_2", [10, 36, 15, 15], [17, 36], "north",
		"SOLID_BOUNDARY", null, [[18, 39, 1, 4], [18, 44, 1, 3]],
		"STAIRS_DOWN", [23, 48], true, 162],
	["qinghe.post_station", "floor_1", [34, 36, 15, 14], [41, 36], "north",
		"ENTRY_EXIT", "town_connector.door_interior_north",
		[[35, 42, 6, 1], [42, 42, 2, 1]], "NONE", null, false, 149],
	["qinghe.six_doors", "floor_1", [68, 36, 16, 15], [75, 36], "north",
		"ENTRY_EXIT", "town_connector.door_interior_north",
		[[75, 40, 1, 4], [75, 45, 1, 5]], "NONE", null, false, 174],
]

const FLOOR_GATES := [
	"Every scalar and ordered rectangle must equal QingheTownLayout at the pinned layout blob.",
	"Every world/local/pixel rectangle conversion must recompute exactly at 16 px per cell.",
	"Exhaustive is_solid/flood tests must retain reachable counts [124,128,129,162,160,162,149,174].",
	"Only Yunshang and Sihai may have floor_2 or stairs; only Sihai floor_2 may bind REST_BED.",
	"Floor art must depict the ledger but cannot change or become the collision, transition, reachability, or rest authority.",
	"Any authority head/blob drift requires a newly reviewed ledger; no silent regeneration or best-effort fallback.",
]
const FLOOR_NEGATIVES := [
	"reorder, merge, split, omit, or add a partition rectangle",
	"convert the stair +2,+2 draw offset into a gameplay cell or interaction anchor",
	"round the Sihai bed's [20,31] component-local pixel anchor to a 16 px cell",
	"depict a functional floor_2 door even though the ring is solid there",
	"add stairs or floor_2 to any other building",
	"add a rest bed to Yunshang or any floor other than Sihai floor_2",
	"change geometry or reachable counts to fit final art",
	"infer collision, door, stair, bed, focus, interaction, or save state from pixels",
]
const FLOOR_EVIDENCE_CEILING := "Machine-checkable design ledger copied from exact current layout and renderer only. It does not prove any production raster exists, fits visually, is admitted, is bound, or has Human Acceptance."


static func validate_floor_ledger(ledger: Variant) -> PackedStringArray:
	var errors := PackedStringArray()
	if typeof(ledger) != TYPE_DICTIONARY:
		errors.append("ledger: exact object required")
		return errors
	_compare_closed(ledger, _expected_floor_ledger(), "ledger", errors)
	return _stable(errors)


static func validate_bundle(extension_bytes: PackedByteArray, floor_ledger_bytes: PackedByteArray,
		bundle_bytes: Dictionary) -> PackedStringArray:
	var errors := PackedStringArray()
	# The complete detached graph is a hard phase boundary. No JSON/import parser or
	# native PNG decoder is reachable until all 44 paths and value types are closed.
	_validate_bundle_members(bundle_bytes, _expected_bundle_paths(), errors)
	if not errors.is_empty():
		return _stable(errors)
	var extension_error_count := errors.size()
	var extension := _json_object(extension_bytes, "extension", errors)
	var extension_ok := errors.size() == extension_error_count
	var ledger_error_count := errors.size()
	var ledger := _json_object(floor_ledger_bytes, "ledger", errors)
	var ledger_ok := errors.size() == ledger_error_count
	if ledger_ok:
		errors.append_array(validate_floor_ledger(ledger))
	if extension_ok:
		_validate_extension(extension, bundle_bytes, errors)
	if extension_ok:
		var ref_value: Variant = extension.get("floor_fit_ledger_ref")
		if typeof(ref_value) != TYPE_DICTIONARY:
			errors.append("extension.floor_fit_ledger_ref: exact Ref object required")
		else:
			var ref: Dictionary = ref_value
			if typeof(ref.get("sha256")) == TYPE_STRING \
					and _sha256(floor_ledger_bytes) != ref.get("sha256"):
				errors.append("extension.floor_fit_ledger_ref: supplied floor bytes hash mismatch")
			if _positive_integer(ref.get("byte_count")) \
					and floor_ledger_bytes.size() != int(ref.get("byte_count")):
				errors.append("extension.floor_fit_ledger_ref: supplied floor byte count mismatch")
	return _stable(errors)


static func _validate_extension(extension: Dictionary, bundle: Dictionary,
		errors: PackedStringArray) -> void:
	if not _exact_keys(extension, EXTENSION_KEYS, "extension", errors):
		return
	var files: Variant = extension.get("files")
	var expected := _expected_extension(files)
	for key in EXTENSION_KEYS:
		if key != "files":
			_compare_closed(extension[key], expected[key], "extension." + key, errors)
	_validate_files(files, bundle, errors)


static func _validate_files(value: Variant, bundle: Dictionary,
		errors: PackedStringArray) -> void:
	if typeof(value) != TYPE_ARRAY:
		errors.append("extension.files: exact ordered Array[22] required")
		return
	var files: Array = value
	if files.size() != FILE_ROWS.size():
		errors.append("extension.files: exactly 22 ordered files required")
	for index in mini(files.size(), FILE_ROWS.size()):
		var item: Variant = files[index]
		var label := "extension.files[%d]" % index
		if typeof(item) != TYPE_DICTIONARY:
			errors.append(label + ": exact File object required")
			continue
		var file: Dictionary = item
		if not _exact_keys(file, FILE_KEYS, label, errors):
			continue
		var row: Array = FILE_ROWS[index]
		var path := ROOT + String(row[1])
		var fixed := {
			"id": row[0], "path": path, "width": row[2], "height": row[3],
			"alpha_mode": "STRAIGHT_WITH_REAL_TRANSPARENCY",
			"import_path": path + ".import", "role": row[4],
		}
		for key in fixed:
			_compare_closed(file[key], fixed[key], label + "." + key, errors)
		for key in ["sha256", "import_sha256"]:
			if typeof(file[key]) != TYPE_STRING or not _valid_hash(String(file[key]), 64):
				errors.append(label + "." + key + ": lowercase SHA-256 required")
		for key in ["byte_count", "import_byte_count"]:
			if not _positive_integer(file[key]):
				errors.append(label + "." + key + ": positive integer required")
		if typeof(file.path) == TYPE_STRING and typeof(file.import_path) == TYPE_STRING \
				and typeof(file.sha256) == TYPE_STRING \
				and typeof(file.import_sha256) == TYPE_STRING \
				and _positive_integer(file.byte_count) \
				and _positive_integer(file.import_byte_count):
			_verify_file_bytes(file, row, bundle, label, errors)


static func _expected_bundle_paths() -> Dictionary:
	var expected := {}
	for row in FILE_ROWS:
		var path := ROOT + String(row[1])
		expected[path] = true
		expected[path + ".import"] = true
	return expected


static func _validate_bundle_members(bundle: Dictionary, expected: Dictionary,
		errors: PackedStringArray) -> void:
	if bundle.size() != expected.size():
		errors.append("bundle: exact 44-member PNG/import graph required")
	for key in bundle:
		if typeof(key) != TYPE_STRING:
			errors.append("bundle: string path key required: " + str(key))
			continue
		var path := String(key)
		if not _safe_runtime_path(path) or not expected.has(path):
			errors.append("bundle: unsafe, extra, or case-aliased path: " + path)
		if typeof(bundle[key]) != TYPE_PACKED_BYTE_ARRAY:
			errors.append("bundle: PackedByteArray required: " + path)
	for path in expected:
		if not bundle.has(path):
			errors.append("bundle: missing exact member: " + String(path))


static func _verify_file_bytes(file: Dictionary, row: Array, bundle: Dictionary,
		label: String, errors: PackedStringArray) -> void:
	var png_path := String(file.path)
	var import_path := String(file.import_path)
	if typeof(bundle.get(png_path)) != TYPE_PACKED_BYTE_ARRAY:
		errors.append(label + ": missing PNG PackedByteArray")
	else:
		var png: PackedByteArray = bundle[png_path]
		if png.size() != int(file.byte_count) or _sha256(png) != String(file.sha256):
			errors.append(label + ": PNG exact-byte hash/count mismatch")
		_verify_png(png, int(row[2]), int(row[3]), String(row[4]), label, errors)
	if typeof(bundle.get(import_path)) != TYPE_PACKED_BYTE_ARRAY:
		errors.append(label + ": missing import PackedByteArray")
	else:
		var sidecar: PackedByteArray = bundle[import_path]
		if sidecar.size() != int(file.import_byte_count) \
				or _sha256(sidecar) != String(file.import_sha256):
			errors.append(label + ": import exact-byte hash/count mismatch")
		_verify_import(sidecar, png_path, label, errors)


static func _verify_png(bytes: PackedByteArray, width: int, height: int, role: String,
		label: String, errors: PackedStringArray) -> void:
	if not _valid_png_structure(bytes):
		errors.append(label + ": PNG decode failed")
		return
	if _png_u32(bytes, 16) != width or _png_u32(bytes, 20) != height:
		errors.append(label + ": PNG geometry mismatch")
		return
	if bytes[24] != 8 or bytes[25] != 6:
		errors.append(label + ": RGBA8 PNG required")
		return
	var image := Image.new()
	if image.load_png_from_buffer(bytes) != OK:
		errors.append(label + ": PNG decode failed")
		return
	if image.get_width() != width or image.get_height() != height:
		errors.append(label + ": PNG geometry mismatch")
		return
	if image.get_format() != Image.FORMAT_RGBA8:
		errors.append(label + ": RGBA8 PNG required")
	var transparent := false
	var visible := false
	for y in height:
		for x in width:
			var alpha := image.get_pixel(x, y).a
			transparent = transparent or alpha == 0.0
			visible = visible or alpha > 0.0
	if not transparent or not visible:
		errors.append(label + ": real transparency and visible pixels required")
	if role == "TOWN_WANG_ATLAS":
		_verify_gutter_and_cells(image, Rect2i(8, 8, 64, 64), 4, label, errors)
	elif role == "TOWN_CONNECTOR_ATLAS":
		_verify_gutter_and_cells(image, Rect2i(8, 8, 64, 16), 4, label, errors)


static func _valid_png_structure(bytes: PackedByteArray) -> bool:
	const SIGNATURE := [137, 80, 78, 71, 13, 10, 26, 10]
	if bytes.size() < 45:
		return false
	for index in SIGNATURE.size():
		if bytes[index] != SIGNATURE[index]:
			return false
	var offset := 8
	var chunk_order := 0
	var saw_ihdr := false
	var saw_idat := false
	var saw_plte := false
	var idat_closed := false
	var idat_payload_size := 0
	while offset + 12 <= bytes.size():
		var length := _png_u32(bytes, offset)
		if length < 0 or length > bytes.size() - offset - 12:
			return false
		var type_offset := offset + 4
		var data_offset := offset + 8
		var crc_offset := data_offset + length
		if not _png_chunk_type_valid(bytes, type_offset):
			return false
		if _png_crc32(bytes, type_offset, 4 + length) != _png_u32(bytes, crc_offset):
			return false
		var is_ihdr := _png_chunk_is(bytes, type_offset, [73, 72, 68, 82])
		var is_plte := _png_chunk_is(bytes, type_offset, [80, 76, 84, 69])
		var is_idat := _png_chunk_is(bytes, type_offset, [73, 68, 65, 84])
		var is_iend := _png_chunk_is(bytes, type_offset, [73, 69, 78, 68])
		# This pixel-only contract has a deliberately closed PNG chunk profile.
		# Metadata can be added only with a future legality/order/diagnostic contract.
		if not is_ihdr and not is_plte and not is_idat and not is_iend:
			return false
		if saw_idat and not is_idat:
			idat_closed = true
		if is_ihdr:
			if chunk_order != 0 or saw_ihdr or length != 13:
				return false
			saw_ihdr = true
			if _png_u32(bytes, data_offset) <= 0 or _png_u32(bytes, data_offset + 4) <= 0:
				return false
			if bytes[data_offset + 10] != 0 or bytes[data_offset + 11] != 0 \
					or bytes[data_offset + 12] > 1:
				return false
		elif is_plte:
			if not saw_ihdr or saw_plte or saw_idat or length == 0 or length > 768 \
					or length % 3 != 0:
				return false
			saw_plte = true
		elif is_idat:
			if not saw_ihdr or idat_closed:
				return false
			saw_idat = true
			idat_payload_size += length
		elif is_iend:
			return saw_ihdr and saw_idat and idat_payload_size > 0 and length == 0 \
				and crc_offset + 4 == bytes.size()
		offset = crc_offset + 4
		chunk_order += 1
	return false


static func _png_chunk_is(bytes: PackedByteArray, offset: int, expected: Array) -> bool:
	for index in 4:
		if bytes[offset + index] != expected[index]:
			return false
	return true


static func _png_chunk_type_valid(bytes: PackedByteArray, offset: int) -> bool:
	for index in 4:
		var byte := int(bytes[offset + index])
		if not (byte >= 65 and byte <= 90) and not (byte >= 97 and byte <= 122):
			return false
	# PNG reserves the third type bit; a lowercase third letter is invalid.
	return int(bytes[offset + 2]) >= 65 and int(bytes[offset + 2]) <= 90


static func _png_u32(bytes: PackedByteArray, offset: int) -> int:
	return (int(bytes[offset]) << 24) | (int(bytes[offset + 1]) << 16) \
		| (int(bytes[offset + 2]) << 8) | int(bytes[offset + 3])


static func _png_crc32(bytes: PackedByteArray, offset: int, length: int) -> int:
	var crc := 0xffffffff
	for index in range(offset, offset + length):
		crc ^= int(bytes[index])
		for _bit in 8:
			crc = ((crc >> 1) ^ 0xedb88320) if (crc & 1) != 0 else crc >> 1
	return (crc ^ 0xffffffff) & 0xffffffff


static func _verify_gutter_and_cells(image: Image, content: Rect2i, columns: int,
		label: String, errors: PackedStringArray) -> void:
	for y in image.get_height():
		for x in image.get_width():
			if not content.has_point(Vector2i(x, y)) and image.get_pixel(x, y).a != 0.0:
				errors.append(label + ": transparent 8 px gutter required")
				return
	var rows := content.size.y / 16
	for cell_y in rows:
		for cell_x in columns:
			var nonempty := false
			for y in range(content.position.y + cell_y * 16,
					content.position.y + (cell_y + 1) * 16):
				for x in range(content.position.x + cell_x * 16,
						content.position.x + (cell_x + 1) * 16):
					nonempty = nonempty or image.get_pixel(x, y).a > 0.0
			if not nonempty:
				errors.append(label + ": every declared atlas cell must be nonempty")


static func _verify_import(bytes: PackedByteArray, png_path: String, label: String,
		errors: PackedStringArray) -> void:
	# Sidecar proof covers importer/source plus the five Godot 4 encoded parameters.
	# Consumer filter/repeat declarations are closed in the extension, not sidecar claims.
	var text := _utf8(bytes, label + ".import", errors)
	if text.is_empty():
		return
	var values := {}
	var section := ""
	for raw_line in text.split("\n"):
		var line := String(raw_line).trim_suffix("\r").strip_edges()
		if line.is_empty() or line.begins_with(";") or line.begins_with("#"):
			continue
		if line.begins_with("[") and line.ends_with("]"):
			section = line.substr(1, line.length() - 2)
			if section.is_empty():
				errors.append(label + ": malformed import section")
				return
			continue
		var equals := line.find("=")
		if section.is_empty() or equals <= 0:
			errors.append(label + ": malformed import assignment")
			return
		var key := section + "/" + line.substr(0, equals).strip_edges()
		if values.has(key):
			errors.append(label + ": duplicate import key: " + key)
			return
		values[key] = line.substr(equals + 1).strip_edges()
	var required := {
		"remap/importer": "\"texture\"", "deps/source_file": JSON.stringify(png_path),
		"params/compress/mode": "0", "params/mipmaps/generate": "false",
		"params/process/fix_alpha_border": "true",
		"params/process/premult_alpha": "false", "params/process/size_limit": "0",
	}
	for key in values:
		if not required.has(key):
			errors.append(label + ": unknown import assignment: " + String(key))
	for key in required:
		if values.get(key) != required[key]:
			errors.append(label + ": exact import policy missing: " + key)


static func _expected_extension(files: Variant) -> Dictionary:
	return {
		"schema_id": EXTENSION_ID,
		"schema_version": 1,
		"pack_id": PACK_ID,
		"classification": "RUNTIME_TOWN_PRESENTATION_EXTENSION_CANDIDATE",
		"consumer": CONSUMER,
		"asset_root": ROOT,
		"decision_question": DECISION_QUESTION,
		"stop_line": STOP_LINE,
		"runtime_binding_status": "NOT_BOUND",
		"human_acceptance": "NOT_RUN",
		"layout_authority": {
			"head_sha": LAYOUT_HEAD,
			"tree_sha": LAYOUT_TREE,
			"path": LAYOUT_PATH,
			"git_blob_sha1": LAYOUT_BLOB,
			"sha256": LAYOUT_SHA256,
		},
		"floor_fit_ledger_ref": {
			"path": FLOOR_LEDGER_PATH,
			"sha256": FLOOR_LEDGER_SHA256,
			"byte_count": FLOOR_LEDGER_BYTE_COUNT,
		},
		"common_import_policy": {
			"compress_mode": 0,
			"mipmaps_generate": false,
			"fix_alpha_border": true,
			"premult_alpha": false,
			"size_limit": 0,
			# Consumer-runtime declaration pins; Godot 4 .import encodes the five above.
			"runtime_filter": "nearest",
			"runtime_repeat": "disabled",
		},
		"counts": {
			"runtime_pngs": 22,
			"runtime_import_sidecars": 22,
			"semantic_bindings": 100,
			"wang_sets": 5,
			"wang_cells": 16,
			"wang_bindings": 80,
			"connector_cells": 4,
			"prop_entries": 28,
			"runtime_prop_files": 16,
			"derivation_only_props": 12,
		},
		"files": files,
		"wang_topology": _expected_wang_topology(),
		"wang_sets": _expected_wang_sets(),
		"wang_bindings": _expected_wang_bindings(),
		"connector_atlas": _expected_connector_atlas(),
		"props": _expected_props(),
	}


static func _expected_wang_topology() -> Dictionary:
	var cells := []
	var masks := []
	for mask in 16:
		masks.append(mask)
		var cell_x := mask % 4
		var cell_y := mask / 4
		cells.append({
			"order": mask,
			"mask": mask,
			"north": bool(mask & 1),
			"east": bool(mask & 2),
			"south": bool(mask & 4),
			"west": bool(mask & 8),
			"atlas_cell": [cell_x, cell_y],
			"region": [8 + cell_x * 16, 8 + cell_y * 16, 16, 16],
		})
	return {
		"topology_id": TOPOLOGY_ID,
		"id_authority": ID_AUTHORITY,
		"kind": "ORTHOGONAL_NESW_SAME_SET_MASK",
		"bit_assignment": {"north": 1, "east": 2, "south": 4, "west": 8},
		"boundary_rule": "OUT_OF_BOUNDS_IS_NOT_MEMBER",
		"membership_rule": "BIT_IS_ONE_ONLY_WHEN_CARDINAL_NEIGHBOR_HAS_THE_SAME_EXPLICIT_PRESENTATION_SET_ID",
		"diagonal_semantics": "NONE",
		"mask_order": masks,
		"cells": cells,
	}


static func _expected_wang_sets() -> Array:
	var sets := []
	for order in WANG_SET_ROWS.size():
		var row: Array = WANG_SET_ROWS[order]
		var category := String(row[1]).to_lower()
		sets.append({
			"order": order,
			"wang_id": row[0],
			"category": row[1],
			"source_master_member_path": row[2],
			"runtime_file_id": row[3],
			"runtime_path": _file_path_for_id(String(row[3])),
			"png_px": [80, 80],
			"content_region": [8, 8, 64, 64],
			"cell_px": [16, 16],
			"pivot": [0, 0],
			"topology_id": TOPOLOGY_ID,
			"layer_role": row[4],
			"binding_state": row[5],
			"selection_authority": row[6],
			"semantic_key_pattern": "wang/" + category + "/mask_%02d",
		})
	return sets


static func _expected_wang_bindings() -> Array:
	var bindings := []
	for order in 80:
		var set_order := order / 16
		var cell_order := order % 16
		var category := String(WANG_SET_ROWS[set_order][1]).to_lower()
		bindings.append({
			"order": order,
			"pair": {
				"wang_set": "/wang_sets/%d" % set_order,
				"topology_cell": "/wang_topology/cells/%d" % cell_order,
			},
			"semantic_key": "wang/%s/mask_%02d" % [category, cell_order],
		})
	return bindings


static func _expected_connector_atlas() -> Dictionary:
	var cells := []
	for order in CONNECTOR_ROWS.size():
		var row: Array = CONNECTOR_ROWS[order]
		cells.append({
			"order": order,
			"connector_id": row[0],
			"edge": row[1],
			"context": row[2],
			"atlas_cell": [order, 0],
			"region": [8 + order * 16, 8, 16, 16],
			"placement_rule": row[3],
		})
	return {
		"atlas_id": "town_connector_atlas.door_transition_v1",
		"id_authority": ID_AUTHORITY,
		"source_master_member_path": "source/terrain/door_transition_master.png",
		"runtime_file_id": "connector_door_transitions",
		"runtime_path": _file_path_for_id("connector_door_transitions"),
		"png_px": [80, 32],
		"content_region": [8, 8, 64, 16],
		"cell_px": [16, 16],
		"pivot": [0, 0],
		"composition_mode": "EXCLUSIVE_REPLACEMENT_OF_EXACT_DOOR_RECT",
		"component_rule": CONNECTOR_COMPONENT_RULE,
		"cells": cells,
		"forbidden_variants": ["east door", "west door", "open state", "closed state",
			"locked state", "secret door", "floor_2 door"],
	}


static func _expected_props() -> Array:
	var props := []
	for order in PROP_ROWS.size():
		var row: Array = PROP_ROWS[order]
		var suffix := String(row[0])
		var runtime_id: Variant = row[2]
		var placements := []
		for placement_order in PROP_PLACEMENTS.get(order, []).size():
			var placement: Array = PROP_PLACEMENTS[order][placement_order]
			placements.append({
				"order": placement_order,
				"site_id": placement[0],
				"floor_id": placement[1],
				"draw_rect_world_px": placement[2],
				"source_of_truth": placement[3],
				"interaction_authority": placement[4],
			})
		props.append({
			"order": order,
			"prop_id": "visual_prop.qinghe." + suffix,
			"source_member_path": "source/props/" + suffix + ".png",
			"disposition": row[1],
			"runtime_file_id": runtime_id,
			"runtime_path": null if runtime_id == null else _file_path_for_id(String(runtime_id)),
			"png_px": [32, 32],
			"region": [8, 8, 16, 16] if order in [8, 9] else [0, 0, 32, 32],
			"pivot": [0, 0],
			"z_index": row[3],
			"occlusion_mode": row[4],
			"binding_state": row[5],
			"placements": placements,
			"gameplay_authority": "NONE",
		})
	return props


static func _file_path_for_id(file_id: String) -> String:
	for row in FILE_ROWS:
		if row[0] == file_id:
			return ROOT + String(row[1])
	return ""


static func _expected_floor_ledger() -> Dictionary:
	var floors := []
	for order in FLOOR_ROWS.size():
		var row: Array = FLOOR_ROWS[order]
		var footprint: Array = row[2]
		var door_cell: Array = row[3]
		var partitions := []
		for partition_order in (row[7] as Array).size():
			var world_cells: Array = row[7][partition_order]
			var local_cells := [world_cells[0] - footprint[0], world_cells[1] - footprint[1],
				world_cells[2], world_cells[3]]
			partitions.append({
				"order": partition_order,
				"world_cells": world_cells,
				"component_local_cells": local_cells,
				"world_rect_px": _cell_rect(world_cells),
				"component_local_rect_px": _cell_rect(local_cells),
			})
		var stair := _none_stair()
		if row[8] != "NONE":
			var stair_cell: Array = row[9]
			var local_cell := [stair_cell[0] - footprint[0], stair_cell[1] - footprint[1]]
			var authority := [stair_cell[0] * 16, stair_cell[1] * 16, 16, 16]
			stair = {
				"state": row[8],
				"world_cell": stair_cell,
				"component_local_cell": local_cell,
				"authority_world_rect_px": authority,
				"component_local_rect_px": [local_cell[0] * 16, local_cell[1] * 16, 16, 16],
				"consumer_draw_offset_px": [2, 2],
				"consumer_draw_rect_world_px": [authority[0] + 2, authority[1] + 2, 16, 16],
				"interaction_zone_world_px": [authority[0] - 8, authority[1] - 8, 32, 32],
				"prop_id": "visual_prop.qinghe.stairs_up" if row[8] == "STAIRS_UP" \
					else "visual_prop.qinghe.stairs_down",
			}
		var bed := _none_bed()
		if row[10]:
			bed = {
				"state": "REST_BED",
				"visual_rect_world_px": [180, 607, 32, 32],
				"component_local_rect_px": [20, 31, 32, 32],
				"interaction_zone_world_px": [164, 591, 64, 64],
				"prop_id": "visual_prop.qinghe.bed",
			}
		var local_door := [door_cell[0] - footprint[0], door_cell[1] - footprint[1], 1, 1]
		floors.append({
			"order": order,
			"building_id": row[0],
			"floor_id": row[1],
			"footprint_world_cells": footprint,
			"floor_runtime_path": ROOT + "buildings/" \
				+ String(row[0]).trim_prefix("qinghe.") + "_" + String(row[1]) + ".png",
			"door": {
				"world_cell": door_cell,
				"edge": row[4],
				"floor_role": row[5],
				"world_rect_px": [door_cell[0] * 16, door_cell[1] * 16, 16, 16],
				"component_local_rect_px": _cell_rect(local_door),
				"connector_id": row[6],
			},
			"partitions": partitions,
			"stair": stair,
			"bed": bed,
			"reachable_cell_count": row[11],
		})
	return {
		"schema_id": FLOOR_LEDGER_ID,
		"schema_version": 1,
		"status": "PROPOSAL_READY_FOR_INDEPENDENT_REVIEW",
		"pack_id": PACK_ID,
		"authority": {
			"a35_head_sha": "d07d07175b094995cc3773416af70badc59eb50c",
			"a35_tree_sha": "28b74dc456c29955a69f96d272adee2b87d6183e",
			"a35_role": "SIBLING_SCREEN_UI_CONSUMER_REFERENCE_ONLY_NOT_WRITER_BASELINE",
			"a36_head_sha": LAYOUT_HEAD,
			"a36_tree_sha": LAYOUT_TREE,
			"a36_role": "LATEST_SHARED_AUTHORITY_AND_WRITER_BASELINE",
			"a26_head_sha": "fcad939aa0c027f88629960aaed996bb709b76cd",
			"a26_tree_sha": "fca720bf474b287c5ede77ddc91066fbacdea12b",
			"layout_path": LAYOUT_PATH,
			"layout_git_blob_sha1": LAYOUT_BLOB,
			"layout_sha256": LAYOUT_SHA256,
			"town_screen_path": "godot/labs/skeleton_lab/screens/qinghe_town/qinghe_town.gd",
			"town_screen_git_blob_sha1": "61d0ff4f96334ba88573cd4c26fd4facf4f1d476",
			"town_screen_sha256": "ce91b77567c432d2f320524bef6af622c20aa19de04048eb76e188968a3155ad",
			"town_screen_role": "A35_SIBLING_CONSUMER_REFERENCE_ONLY_NOT_PRESENT_IN_A36_WRITER_BASELINE",
			"skeleton_contract_git_blob_sha1": "e89c808136965feaee7eac893bc48b886b8d578c",
			"skeleton_spec_git_blob_sha1": "9fd9397870c37756224a9e7563b2b8adec835894",
		},
		"coordinate_system": {
			"cell_size_px": [16, 16],
			"map_grid_cells": [96, 56],
			"map_px": [1536, 896],
			"world_cell_rect_formula": "[cell_x*16,cell_y*16,width_cells*16,height_cells*16]",
			"component_local_cell_formula": "[world_x-footprint_x,world_y-footprint_y,width_cells,height_cells]",
			"rect_order": ["x", "y", "width", "height"],
			"ordering": "BUILDINGS order, then each building floors order, then partition array order",
		},
		"closed_counts": {
			"building_count": 6,
			"floor_count": 8,
			"partition_rect_count": 16,
			"stair_floor_assignment_count": 4,
			"rest_bed_assignment_count": 1,
		},
		"global_invariants": {
			"collision_owner": "QingheTownLayout.is_solid and its exact BUILDINGS constants",
			"art_is_collision_authority": false,
			"floor_ring_rule": "Every interior floor has a one-cell solid footprint ring; only floor_1 door_cell is an opening.",
			"floor_2_buildings": ["qinghe.yunshang_cloth", "qinghe.sihai_inn"],
			"stair_buildings": ["qinghe.yunshang_cloth", "qinghe.sihai_inn"],
			"bed_buildings": ["qinghe.sihai_inn"],
			"stair_draw_offset_px": [2, 2],
			"stair_draw_offset_is_gameplay_authority": false,
			"floor_pixels_may_change_collision": false,
			"floor_pixels_may_create_interactions": false,
		},
		"floors": floors,
		"admission_gates": FLOOR_GATES,
		"negative_cases": FLOOR_NEGATIVES,
		"evidence_ceiling": FLOOR_EVIDENCE_CEILING,
		"human_acceptance": "NOT_RUN",
		"handoff_token": "A38_FLOOR_FIT_LEDGER_READY_FOR_INDEPENDENT_REVIEW",
	}


static func _cell_rect(cells: Array) -> Array:
	return [cells[0] * 16, cells[1] * 16, cells[2] * 16, cells[3] * 16]


static func _none_stair() -> Dictionary:
	return {"state": "NONE", "world_cell": null, "component_local_cell": null,
		"authority_world_rect_px": null, "component_local_rect_px": null,
		"consumer_draw_offset_px": null, "consumer_draw_rect_world_px": null,
		"interaction_zone_world_px": null, "prop_id": null}


static func _none_bed() -> Dictionary:
	return {"state": "NONE", "visual_rect_world_px": null,
		"component_local_rect_px": null, "interaction_zone_world_px": null,
		"prop_id": null}


static func _exact_keys(value: Dictionary, wanted: Array, label: String,
		errors: PackedStringArray) -> bool:
	var actual: Array = value.keys()
	actual.sort()
	var expected := wanted.duplicate()
	expected.sort()
	if actual != expected:
		errors.append(label + ": exact keys required")
		return false
	return true


static func _compare_closed(actual: Variant, expected: Variant, label: String,
		errors: PackedStringArray) -> void:
	if _integer(actual) and _integer(expected):
		if actual != expected:
			errors.append(label + ": exact integer required")
		return
	if typeof(actual) != typeof(expected):
		errors.append(label + ": exact type required")
		return
	match typeof(expected):
		TYPE_DICTIONARY:
			var actual_dict: Dictionary = actual
			var expected_dict: Dictionary = expected
			var keys: Array = expected_dict.keys()
			keys.sort()
			var actual_keys: Array = actual_dict.keys()
			actual_keys.sort()
			if actual_keys != keys:
				errors.append(label + ": exact keys required")
			for key in keys:
				if actual_dict.has(key):
					_compare_closed(actual_dict[key], expected_dict[key],
						label + "." + String(key), errors)
		TYPE_ARRAY:
			var actual_array: Array = actual
			var expected_array: Array = expected
			if actual_array.size() != expected_array.size():
				errors.append(label + ": exact array count/order required")
			for index in mini(actual_array.size(), expected_array.size()):
				_compare_closed(actual_array[index], expected_array[index],
					"%s[%d]" % [label, index], errors)
		_:
			if actual != expected:
				errors.append(label + ": exact value required")


static func _integer(value: Variant) -> bool:
	return typeof(value) == TYPE_INT or (typeof(value) == TYPE_FLOAT and is_finite(value)
		and value == floor(value) and abs(value) <= 9007199254740991.0)


static func _positive_integer(value: Variant) -> bool:
	return _integer(value) and value > 0


static func _valid_hash(value: String, length: int) -> bool:
	if value.length() != length:
		return false
	for character in value:
		if character not in "0123456789abcdef":
			return false
	return true


static func _safe_runtime_path(path: String) -> bool:
	if not path.begins_with(ROOT) or path != path.to_lower() or "\\" in path:
		return false
	var relative := path.trim_prefix(ROOT)
	if relative.is_empty() or "//" in relative:
		return false
	for segment in relative.split("/", true):
		if segment.is_empty() or segment in [".", ".."]:
			return false
		for character in segment:
			if character not in "abcdefghijklmnopqrstuvwxyz0123456789_.-":
				return false
	return true


static func _sha256(bytes: PackedByteArray) -> String:
	var hashing := HashingContext.new()
	if hashing.start(HashingContext.HASH_SHA256) != OK:
		return ""
	if hashing.update(bytes) != OK:
		return ""
	return hashing.finish().hex_encode()


static func _stable(errors: PackedStringArray) -> PackedStringArray:
	errors.sort()
	return errors


static func _json_object(bytes: PackedByteArray, label: String,
		errors: PackedStringArray) -> Dictionary:
	if bytes.is_empty():
		errors.append(label + ": nonempty UTF-8 JSON bytes required")
		return {}
	var text := _utf8(bytes, label, errors)
	if text.is_empty():
		return {}
	var scan := {"pos": 0, "error": "", "zero_ranges": []}
	_scan_json_value(text, scan, 0)
	_scan_space(text, scan)
	if scan.error != "" or int(scan.pos) != text.length():
		errors.append(label + ": invalid JSON or duplicate key: " + String(scan.error))
		return {}
	var parse_text := text
	var zero_ranges: Array = scan.zero_ranges
	for range_index in range(zero_ranges.size() - 1, -1, -1):
		var zero_range: Array = zero_ranges[range_index]
		parse_text = parse_text.substr(0, int(zero_range[0])) + "0" + parse_text.substr(
			int(zero_range[0]) + int(zero_range[1]))
	var json := JSON.new()
	if json.parse(parse_text) != OK or typeof(json.data) != TYPE_DICTIONARY:
		errors.append(label + ": strict JSON object required")
		return {}
	return json.data


static func _utf8(bytes: PackedByteArray, label: String,
		errors: PackedStringArray) -> String:
	if not _valid_utf8(bytes):
		errors.append(label + ": malformed UTF-8")
		return ""
	return bytes.get_string_from_utf8()


static func _valid_utf8(bytes: PackedByteArray) -> bool:
	var index := 0
	while index < bytes.size():
		var first: int = bytes[index]
		var continuation_count := 0
		var codepoint := 0
		var minimum := 0
		if first < 0x80:
			index += 1
			continue
		elif first >= 0xc2 and first <= 0xdf:
			continuation_count = 1
			codepoint = first & 0x1f
			minimum = 0x80
		elif first >= 0xe0 and first <= 0xef:
			continuation_count = 2
			codepoint = first & 0x0f
			minimum = 0x800
		elif first >= 0xf0 and first <= 0xf4:
			continuation_count = 3
			codepoint = first & 0x07
			minimum = 0x10000
		else:
			return false
		if index + continuation_count >= bytes.size():
			return false
		for offset in range(1, continuation_count + 1):
			var next: int = bytes[index + offset]
			if next < 0x80 or next > 0xbf:
				return false
			codepoint = (codepoint << 6) | (next & 0x3f)
		if codepoint < minimum or codepoint > 0x10ffff \
				or (codepoint >= 0xd800 and codepoint <= 0xdfff):
			return false
		index += continuation_count + 1
	return true


static func _scan_space(text: String, scan: Dictionary) -> void:
	while int(scan.pos) < text.length() and text[int(scan.pos)] in " \t\r\n":
		scan.pos += 1


static func _scan_json_value(text: String, scan: Dictionary, depth: int) -> void:
	_scan_space(text, scan)
	if scan.error != "":
		return
	if depth > 128 or int(scan.pos) >= text.length():
		scan.error = "depth or truncated value"
		return
	var character := text[int(scan.pos)]
	if character == "\"":
		_scan_json_string(text, scan)
		return
	if character in "[{":
		var is_object := character == "{"
		var closing := "}" if is_object else "]"
		var keys := {}
		scan.pos += 1
		_scan_space(text, scan)
		if int(scan.pos) < text.length() and text[int(scan.pos)] == closing:
			scan.pos += 1
			return
		while scan.error == "":
			if is_object:
				_scan_space(text, scan)
				var key := _scan_json_string(text, scan)
				if scan.error != "":
					return
				if keys.has(key):
					scan.error = "duplicate key " + key
					return
				keys[key] = true
				_scan_space(text, scan)
				if int(scan.pos) >= text.length() or text[int(scan.pos)] != ":":
					scan.error = "missing colon"
					return
				scan.pos += 1
			_scan_json_value(text, scan, depth + 1)
			if scan.error != "":
				return
			_scan_space(text, scan)
			if int(scan.pos) >= text.length():
				scan.error = "truncated container"
				return
			var separator := text[int(scan.pos)]
			scan.pos += 1
			if separator == closing:
				return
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
	if matched == null or not _finite_json_number(matched.get_string()):
		scan.error = "invalid/nonfinite number"
	elif not _integral_json_number(matched.get_string()):
		scan.error = "exact integer required: nonintegral JSON number"
	else:
		var token := matched.get_string()
		if _zero_json_significand(token) and (_json_exponent_too_large(token) \
				or token.length() > 310):
			scan.zero_ranges.append([int(scan.pos), token.length()])
		scan.pos += token.length()


static func _finite_json_number(token: String) -> bool:
	if _zero_json_significand(token):
		# JSON.parse can map a huge exponent or significand to NaN. The scanner
		# records long mathematical-zero tokens and normalizes them before parse.
		return true
	if _json_exponent_too_large(token):
		return false
	var exponent_parts := token.to_lower().split("e")
	if exponent_parts[0].length() > 310:
		return false
	return is_finite(token.to_float())


static func _integral_json_number(token: String) -> bool:
	# All numbers in this closed schema must be mathematically integral before
	# JSON.parse rounds decimal tokens to floating point (e.g. 1.00000000000000001).
	if _zero_json_significand(token):
		return true
	var parts := token.to_lower().split("e")
	var mantissa: String = parts[0].trim_prefix("-")
	var exponent := 0
	if parts.size() == 2:
		# Called only after the finite-number gate bounds nonzero exponents.
		exponent = String(parts[1]).to_int()
	var point := mantissa.find(".")
	var fraction_digits := 0 if point < 0 else mantissa.length() - point - 1
	var needed_zeros := fraction_digits - exponent
	if needed_zeros <= 0:
		return true
	var digits := mantissa.replace(".", "")
	var trailing_zeros := 0
	for index in range(digits.length() - 1, -1, -1):
		if digits[index] != "0":
			break
		trailing_zeros += 1
	return trailing_zeros >= needed_zeros


static func _zero_json_significand(token: String) -> bool:
	var significand := token.to_lower().split("e")[0].trim_prefix("-").replace(".", "")
	if significand.is_empty():
		return false
	for digit in significand:
		if digit != "0":
			return false
	return true


static func _json_exponent_too_large(token: String) -> bool:
	var exponent_parts := token.to_lower().split("e")
	if exponent_parts.size() != 2:
		return false
	var exponent: String = exponent_parts[1].trim_prefix("+").trim_prefix("-")
	while exponent.begins_with("0"):
		exponent = exponent.substr(1)
	return exponent.length() > 3 or (not exponent.is_empty() and exponent.to_int() > 308)


static func _scan_json_string(text: String, scan: Dictionary) -> String:
	var start := int(scan.pos)
	if start >= text.length() or text[start] != "\"":
		scan.error = "string required"
		return ""
	scan.pos += 1
	while int(scan.pos) < text.length():
		var character := text[int(scan.pos)]
		scan.pos += 1
		if character == "\"":
			var json := JSON.new()
			if json.parse(text.substr(start, int(scan.pos) - start)) != OK \
					or typeof(json.data) != TYPE_STRING:
				scan.error = "invalid string escape"
				return ""
			return json.data
		if character.unicode_at(0) < 32:
			scan.error = "control in string"
			return ""
		if character == "\\":
			if int(scan.pos) >= text.length():
				break
			var escape := text[int(scan.pos)]
			scan.pos += 1
			if escape == "u":
				if int(scan.pos) + 4 > text.length():
					break
				var digits := text.substr(int(scan.pos), 4)
				for hexadecimal in digits:
					if hexadecimal not in "0123456789abcdefABCDEF":
						scan.error = "invalid unicode escape"
						return ""
				scan.pos += 4
				var unit := digits.hex_to_int()
				if unit >= 0xd800 and unit <= 0xdbff:
					if text.substr(int(scan.pos), 2) != "\\u" \
							or int(scan.pos) + 6 > text.length():
						scan.error = "unpaired high surrogate"
						return ""
					var low_digits := text.substr(int(scan.pos) + 2, 4)
					for hexadecimal in low_digits:
						if hexadecimal not in "0123456789abcdefABCDEF":
							scan.error = "invalid low surrogate"
							return ""
					var low := low_digits.hex_to_int()
					if low < 0xdc00 or low > 0xdfff:
						scan.error = "unpaired high surrogate"
						return ""
					scan.pos += 6
				elif unit >= 0xdc00 and unit <= 0xdfff:
					scan.error = "unpaired low surrogate"
					return ""
			elif escape not in "\"\\/bfnrt":
				scan.error = "invalid escape"
				return ""
	scan.error = "unterminated string"
	return ""
