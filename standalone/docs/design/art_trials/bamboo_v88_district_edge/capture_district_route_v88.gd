extends "res://docs/design/art_trials/bamboo_v88_district_edge/capture_all_routes_v88.gd"
## Short Main-host ordinary-input checks of the two former district shoulder sites.

const OUT_HUB := "res://docs/design/art_trials/bamboo_v88_district_edge/district_hub_moving_v88.png"
const OUT_SOUTH := "res://docs/design/art_trials/bamboo_v88_district_edge/district_south_moving_v88.png"
const OUT_GRASS := "res://docs/design/art_trials/bamboo_v88_district_edge/district_open_grass_moving_v88.png"
const ACTION_IDS := ["engage", "explore", "field_forage", "forage", "hidden_cache", "talk", "trail_clue", "wild_engage", "wild_forage"]


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("V88 staged Bamboo state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("V88 Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass" or not _install_candidate():
		_fail("V88 Main did not mount the corrected Bamboo candidate")
		return
	var map := _native.get_node("BambooPass") as Node2D
	var ids: Array[String] = []
	for anchor: Node in map.get_node("ActionAnchors").get_children():
		ids.append(String(anchor.name))
	ids.sort()
	if ids != ACTION_IDS:
		_fail("V88 did not retain all nine Bamboo anchors")
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if not await _walk_to(Vector2(1134, 570), "district_hub_center", 0):
		return
	if not await _walk_to(Vector2(1125.09, 534), "district_hub_outer_shoulder", 0):
		return
	_release()
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(OUT_HUB) != OK:
		_fail("V88 hub moving frame could not be saved")
		return
	print("V88 ordinary-input hub shoulder foot: ", _foot())
	for target: Vector2 in [Vector2(1134, 570), Vector2(1010, 570),
			Vector2(930, 630), Vector2(910, 700), Vector2(910, 746), Vector2(869.57, 746.3)]:
		if not await _walk_to(target, "district_south_route", 0):
			return
	_release()
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(OUT_SOUTH) != OK:
		_fail("V88 south moving frame could not be saved")
		return
	print("V88 ordinary-input south shoulder foot: ", _foot())
	if not await _walk_to(Vector2(760, 730), "district_south_open_grass", 0):
		return
	_release()
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(OUT_GRASS) != OK:
		_fail("V88 open grass moving frame could not be saved")
		return
	print("V88 ordinary-input open grass foot: ", _foot())
	if not await _walk_to(Vector2(910, 746), "district_south_road_return", 0):
		return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("V88 district movement changed canonical state or world RNG")
		return
	print("V88 district route PASS: both former outer shoulder contacts and the old open-grass blocker interior reached by ordinary input; nine anchors retained; state and RNG unchanged")
	await _frames(30)
	get_tree().quit()
