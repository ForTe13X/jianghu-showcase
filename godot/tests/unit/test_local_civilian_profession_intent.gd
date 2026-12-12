extends GutTest
## Town's fresh read-only intent binds the new source, without Main admission,
## save/RNG mutation, fabricated NPC poses or changes to historical seed DTOs.

const TOWN = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Source = preload("res://game/battle/local_civilian_source_v2.gd")
const OldSource = preload("res://game/battle/local_civilian_source_v1.gd")
const CivilProjection = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Catalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Hash = preload("res://core/state_hash.gd")


func _town(world: Dictionary) -> SkeletonQingheTownScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var town := TOWN.instantiate() as SkeletonQingheTownScreen
	town.enter({"state": world, "location_projection": Layout.location_projection()})
	viewport.add_child(town)
	town.set_process(false)
	return town


func _near(town: SkeletonQingheTownScreen, world: Dictionary, id: String) -> bool:
	var npc := CivilProjection.npc(world, id)
	for direction: Vector2i in [Vector2i.RIGHT, Vector2i.LEFT, Vector2i.DOWN, Vector2i.UP]:
		var cell: Vector2i = npc["cell"] + direction
		if Layout.is_solid(cell, npc["site_id"], npc["floor_id"]):
			continue
		if not town.restore_navigation({"tile_id": Layout.TILE_ID, "site_id": npc["site_id"],
			"floor_id": npc["floor_id"], "player_position": Layout.cell_center(cell), "transition": "none", "facing_row": 0}):
			continue
		var locality := town.violent_locality(id)
		if locality.get("focused", false) and locality.get("reachable", false):
			return true
	return false


func test_all_eight_actual_current_pose_intents_pin_v2_and_cannot_be_reused_as_v1_bindings() -> void:
	var world := World.new_hex_game(2417)
	var before := var_to_bytes(world)
	var town := _town(world)
	for id: String in Catalog.NPC_IDS:
		assert_true(_near(town, world, id), id + ": actual legal focused neighbor")
		var npc := CivilProjection.npc(world, id)
		var locality := town.violent_locality(id)
		var dto := town.violent_target_dto(id)
		assert_true(dto.get("allowed", false), id + ": " + str(dto))
		if not dto.get("allowed", false): return
		assert_eq(dto["encounter_id"], Source.ENCOUNTER_ID)
		var scene_binding := {"schema_version": 2, "target_id": id, "site_id": npc["site_id"],
			"floor_id": npc["floor_id"], "player_source_cell": [locality["player_cell"].x, locality["player_cell"].y]}
		var expected := {"source_admission_id": Source.SOURCE_ADMISSION_ID,
			"pre_state_hash": Hash.of(world), "scene_binding": scene_binding,
			"resident_source_cell": [npc["cell"].x, npc["cell"].y]}
		assert_eq(dto["binding"], Hash.of(expected))
		expected["source_admission_id"] = OldSource.SOURCE_ADMISSION_ID
		assert_ne(dto["binding"], Hash.of(expected), "old and new admitted source identities cannot alias")
	assert_eq(var_to_bytes(world), before)
	assert_eq(var_to_bytes((town.get("_context") as Dictionary)["state"]), before)


func test_v2_intent_keeps_actual_same_cell_and_wrong_plane_rejections() -> void:
	var world := World.new_hex_game(2417)
	var town := _town(world)
	var id := "npc.qinghe.lu_qing"
	assert_true(_near(town, world, id))
	var npc := CivilProjection.npc(world, id)
	assert_true(town.restore_navigation({"tile_id": Layout.TILE_ID, "site_id": npc["site_id"],
		"floor_id": npc["floor_id"], "player_position": Layout.npc_position(npc), "transition": "none", "facing_row": 0}))
	var occupied := town.violent_target_dto(id)
	assert_false(occupied.get("allowed", true))
	assert_eq(occupied.get("reason"), "occupied_start")
	assert_true(town.restore_navigation({"tile_id": Layout.TILE_ID, "site_id": "street", "floor_id": "exterior",
		"player_position": Layout.cell_center(Vector2i(53, 19)), "transition": "none", "facing_row": 0}))
	var other_plane := town.violent_target_dto(id)
	assert_false(other_plane.get("allowed", true))
	assert_false(other_plane.get("same_floor", true))
	assert_eq(town.violent_target_dto("npc.unknown"), {})
