extends Node
## Review-only Main-host tour of a PixelLab macro terrain and road atlas across the Bamboo loops.
## Bamboo tile access is staged in an isolated save; all travel inside the map
## uses the player's ordinary input and collision path.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_v50_macro_road_trial_saves"
const FOOT_OFFSET := Vector2(12, 33)
const MOVEMENT := ["move_left", "move_right", "move_up", "move_down"]
const ROAD_MASK_PATH := "res://labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"
const WAYPOINTS := [
	Vector2(978, 608), Vector2(480, 608), Vector2(480, 800),
	Vector2(608, 800), Vector2(608, 992), Vector2(1056, 992),
	Vector2(1056, 1120), Vector2(1056, 992), Vector2(1504, 992),
	Vector2(1504, 800), Vector2(1632, 800), Vector2(1632, 352),
	Vector2(1600, 352), Vector2(1600, 160), Vector2(1056, 160),
	Vector2(1056, 32), Vector2(1056, 160), Vector2(544, 160),
	Vector2(544, 352), Vector2(480, 352), Vector2(480, 608),
	Vector2(978, 608),
]
var _main: SkeletonMain
var _native: SkeletonBambooMovementPreview
var _before_hash := ""
var _before_rng: Dictionary = {}
var _failed := false


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(SAVE_DIR)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass":
		_fail("normal Main did not mount native Bamboo")
		return
	if not _apply_macro_road_preview():
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var prop := _native.get_node("BambooPass/Props/northwest_understory_v40") as SkeletonWorldProp
	if prop == null or prop.texture.resource_path != "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_understory_nw_v40.png":
		_fail("the normal map is missing the existing V40 scenic route marker")
		return
	var corridor_clump := _native.get_node("BambooPass/Props/southwest_bamboo") as SkeletonWorldProp
	if corridor_clump == null or corridor_clump.texture.resource_path != "res://labs/skeleton_lab/assets/bamboo_pass_v1/bamboo_lateral_corridor_v47.png":
		_fail("the normal map is missing the V50 southwest corridor art")
		return
	print("Bamboo V50 full-region tour: southwest corridor instance at ", corridor_clump.position,
		"; rooted footprint ", corridor_clump.footprints,
		"; ordinary Main movement will traverse west branch x=480")
	print("Bamboo V50 capture: Main-mounted PackedScene; tile staged in isolated save; initial foot ", _foot())
	for waypoint in WAYPOINTS:
		if not await _walk_to(waypoint):
			return
	var blocker := prop.position + Vector2(0, 0)
	var foot_before := _foot()
	if foot_before.distance_to(blocker) < 15.0:
		_fail("player stood inside the tree base instead of at its side")
		return
	if StateHash.of(_main._state) != _before_hash:
		_fail("transient traversal changed canonical state")
		return
	var rng_after: Dictionary = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if rng_after != _before_rng:
		_fail("transient traversal changed world RNG")
		return
	print("Bamboo V50 capture complete: foot ", foot_before, "; base ", blocker,
		"; normal player movement reached the forest prop; canonical state and world RNG unchanged")
	await _frames(120)
	get_tree().quit()


func _apply_macro_road_preview() -> bool:
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("native BambooPass scene is missing")
		return false
	var terrain := map.get_node_or_null("Terrain") as TileMapLayer
	var old_road := map.get_node_or_null("CurvedRoadDetail") as Sprite2D
	if terrain == null or old_road == null:
		_fail("native terrain or road layer is missing")
		return false
	var atlas_texture := load("res://docs/design/art_trials/bamboo_v50_macro_road/bamboo_v50_path_tileset_atlas.png") as Texture2D
	if atlas_texture == null or atlas_texture.get_size() != Vector2(192, 96):
		_fail("PixelLab macro atlas is missing or has unexpected dimensions")
		return false
	var atlas := TileSetAtlasSource.new()
	atlas.texture = atlas_texture
	atlas.texture_region_size = Vector2i(32, 32)
	for tile_y: int in range(3):
		for tile_x: int in range(6):
			atlas.create_tile(Vector2i(tile_x, tile_y))
	var tile_set := TileSet.new()
	tile_set.tile_size = Vector2i(32, 32)
	tile_set.add_source(atlas, 0)
	terrain.clear()
	terrain.tile_set = tile_set
	terrain.position = Vector2(-16, -16)
	terrain.modulate = Color.WHITE
	old_road.visible = false
	var road_image := Image.new()
	if road_image.load(ProjectSettings.globalize_path(ROAD_MASK_PATH)) != OK:
		_fail("existing route mask could not be loaded")
		return false
	var road_cells: Dictionary = {}
	for cell_y: int in range(-1, 37):
		for cell_x: int in range(-1, 65):
			var center := Vector2i(cell_x * 32, cell_y * 32)
			var found_path := false
			for oy: int in [-6, -3, 0, 3, 6]:
				for ox: int in [-6, -3, 0, 3, 6]:
					var sample := center + Vector2i(ox, oy)
					if Rect2i(Vector2i.ZERO, road_image.get_size()).has_point(sample) \
						and road_image.get_pixelv(sample).a > 0.5:
						found_path = true
						break
				if found_path:
					break
			if found_path:
				road_cells[Vector2i(cell_x, cell_y)] = true
	var atlas_by_mask := {
		1: Vector2i(2, 0), 2: Vector2i(3, 0), 4: Vector2i(4, 0), 8: Vector2i(5, 0),
		10: Vector2i(0, 1), 5: Vector2i(1, 1), 6: Vector2i(2, 1), 12: Vector2i(3, 1),
		3: Vector2i(4, 1), 9: Vector2i(5, 1), 14: Vector2i(0, 2), 13: Vector2i(1, 2),
		11: Vector2i(2, 2), 7: Vector2i(3, 2), 15: Vector2i(4, 2),
	}
	var isolated_or_diagonal := 0
	for cell_y: int in range(-1, 37):
		for cell_x: int in range(-1, 65):
			var cell := Vector2i(cell_x, cell_y)
			var atlas_coords := Vector2i(0, 0) if ((cell_x * 37 + cell_y * 19) % 17 == 0) else Vector2i(1, 0)
			if road_cells.has(cell):
				var mask := 0
				if road_cells.has(cell + Vector2i(0, -1)): mask |= 1
				if road_cells.has(cell + Vector2i(1, 0)): mask |= 2
				if road_cells.has(cell + Vector2i(0, 1)): mask |= 4
				if road_cells.has(cell + Vector2i(-1, 0)): mask |= 8
				if atlas_by_mask.has(mask):
					atlas_coords = atlas_by_mask[mask]
				else:
					isolated_or_diagonal += 1
					atlas_coords = Vector2i(5, 2)
			terrain.set_cell(cell, 0, atlas_coords)
	print("V50 PixelLab 18-tile atlas preview: ", road_cells.size(), " road cells; ",
		isolated_or_diagonal, " diagonal-only cells use the stamp tile; route mask remains unchanged")
	return road_cells.size() > 80 and road_cells.size() < 1000
func _walk_to(target: Vector2) -> bool:
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 600:
		var delta := target - _foot()
		if delta.length() <= 6.0:
			_release_movement()
			print("Bamboo V50 waypoint reached ", target, " at ", _foot())
			return true
		var action := "move_right" if delta.x >= 0.0 else "move_left"
		if absf(delta.x) < 2.5 or absf(delta.y) > absf(delta.x):
			action = "move_down" if delta.y >= 0.0 else "move_up"
		_hold_only(action)
		await get_tree().physics_frame
		var now := _foot()
		if now.distance_to(previous) < 0.01:
			stalled_frames += 1
		else:
			stalled_frames = 0
		previous = now
		if stalled_frames > 45:
			_release_movement()
			_fail("collision stopped the ordinary route at " + str(now) + " before " + str(target))
			return false
	_release_movement()
	_fail("waypoint deadline reached at " + str(_foot()) + " before " + str(target))
	return false


func _foot() -> Vector2:
	return _native.player_position() + FOOT_OFFSET


func _hold_only(action: String) -> void:
	for key in MOVEMENT:
		if key == action:
			Input.action_press(key)
		else:
			Input.action_release(key)


func _release_movement() -> void:
	for key in MOVEMENT:
		Input.action_release(key)


func _frames(count: int) -> void:
	for _index in count:
		await get_tree().process_frame


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release_movement()
	push_error("Bamboo V50 capture failed: " + reason)
	get_tree().quit(1)









