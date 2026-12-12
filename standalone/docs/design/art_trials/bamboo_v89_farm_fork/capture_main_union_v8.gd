extends "res://docs/design/art_trials/bamboo_v88_action_gate/capture_action_v88.gd"
## Natural Town -> Bamboo travel, then opt-in mount of the serialized V88 map.
## Reuses the proven ordinary-input action walker without running its V88 installer.

const CANDIDATE := preload("res://docs/design/art_trials/bamboo_v89_farm_fork/bamboo_pass_v89_farm_union_v8.tscn")
const SHOT_ROOT := "res://docs/design/art_trials/bamboo_v89_farm_fork/"
const VISIT_ACTIONS := ["forage", "explore"]


func _ready() -> void:
	candidate_save_dir = "user://bamboo_v89_union_v8_main_%d" % Time.get_ticks_usec()
	# Set the isolated save location before Main builds Menu; otherwise Menu
	# can see an unrelated default save and open New Game confirmation.
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(candidate_save_dir)
	_main.set_run_seed(4)
	add_child(_main)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("fresh Main did not start at Menu")
		return
	if not await _activate(_main.current_screen().get_node("%NewGame") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("New Game did not open Town")
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	for _step in 4:
		await _press_key(KEY_A)
	await _press_key(KEY_E)
	if _main.current_screen_id() == SkeletonScreen.TOWN and bool(town.get("_detail").visible):
		if not await _activate(town.get("_site_action") as Button):
			return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("ordinary Town west gate did not open Bamboo Journey")
		return
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	print("V89 UNION V8 MAIN arrival diagnostic screen=", _main.current_screen_id(),
		" tile=", _main._state.get("player_tile"), " saved=", _main._peek_save().get("player_tile", ""))
	if not _saved_at(BAMBOO_TILE) or _main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("ordinary Town-to-Bamboo travel did not save a World arrival")
		return
	print("V89 UNION V8 MAIN natural Town -> Bamboo saved; satiety=", _main._state.get("satiety"))
	if not await _save_frame("world_arrival"):
		return
	# The override affects only the upcoming encounter mount. The preceding
	# New Game, Town exit, Journey, travel transaction and World are normal Main.
	var before_mount_hash := StateHash.of(_main._state)
	var before_mount_save := _main._peek_save() as Dictionary
	var before_mount_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	_main.set_encounter_map_override(BAMBOO_TILE, CANDIDATE)
	var world := _main.current_screen() as SkeletonWorldScreen
	world.encounter_enter_requested.emit()
	await _frames(3)
	if not _mount_and_check():
		return
	if StateHash.of(_main._state) != before_mount_hash or _main._peek_save() != before_mount_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_mount_rng:
		_fail("opt-in PackedScene mount changed canonical state, save, or world RNG")
		return
	print("V89 UNION V8 MAIN mounted ", CANDIDATE.resource_path,
		" at foot=", _foot(), " state/save=", StateHash.of(_main._state),
		" RNG unchanged")
	await _frames(15)
	if not await _save_frame("entry"):
		return
	for visit in VISIT_ACTIONS:
		action_id = visit
		var action := SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, action_id)
		if action.is_empty():
			_fail("catalog action missing: " + action_id)
			return
		_before_hash = StateHash.of(_main._state)
		_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
		var before_save := _main._peek_save() as Dictionary
		if not await _approach_action():
			return
		if not await _follow_live_anchor():
			return
		_release()
		if StateHash.of(_main._state) != _before_hash or _main._peek_save() != before_save \
				or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
			_fail(action_id + " ordinary approach changed state, save, or world RNG")
			return
		if not _native.interaction_available(action_id):
			_fail(action_id + " unavailable at reached anchor")
			return
		if not await _save_frame("approach"):
			return
		print("V89 UNION V8 MAIN reached ", action_id, " foot=", _foot(),
			" anchor=", _anchor().global_position,
			" state/save/RNG unchanged")
		await _press_key(KEY_E)
		if not await _check_encounter_result(action):
			return
		print("V89 UNION V8 MAIN E receipt ", action_id, " kind=", action["kind"],
			" state=", StateHash.of(_main._state), " save matches")
		await _frames(20)
	print("V89 UNION V8 MAIN complete: natural arrival, two ordinary-input anchors, canonical receipts")
	await _frames(35)
	get_tree().quit()


func _mount_and_check() -> bool:
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview if encounter != null else null
	if _native == null or _native.biome_profile() != "bamboo_pass":
		_fail("Main did not mount a native Bamboo encounter")
		return false
	var map := _native.get("_map") as Node2D
	if map == null or map.name != "BambooPass" \
			or map.scene_file_path != CANDIDATE.resource_path \
			or map.get_node_or_null("BambooV88BakedLayers/MacroVegetation") == null:
		_fail("Main did not mount the serialized V88 candidate")
		return false
	var ids: Array[String] = []
	for child in map.get_node("ActionAnchors").get_children():
		var anchor := child as SkeletonInteractionAnchor
		if anchor == null:
			_fail("non-anchor under ActionAnchors")
			return false
		ids.append(String(anchor.name))
		var catalog := SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, String(anchor.name))
		if catalog.is_empty() or anchor.action_id != String(anchor.name) \
				or anchor.action_label != String(catalog["label"]) \
				or anchor.action_kind != String(catalog["kind"]):
			_fail("anchor differs from catalog: " + String(anchor.name))
			return false
	ids.sort()
	if ids != ACTION_IDS:
		_fail("nine anchor IDs differ from Bamboo catalog: " + str(ids))
		return false
	return true


func _saved_at(tile_id: String) -> bool:
	return String(_main._state.get("player_tile", "")) == tile_id \
		and SkeletonGameState.is_valid(_main._state) \
		and _main._peek_save() == _main._state


func _save_frame(stage: String) -> bool:
	_release()
	await RenderingServer.frame_post_draw
	var path := SHOT_ROOT + "main_%s_%s_v8.png" % [stage, action_id]
	if get_viewport().get_texture().get_image().save_png(path) != OK:
		_fail("native screenshot could not be saved: " + path)
		return false
	return true


func _activate(button: Button) -> bool:
	if button == null or not button.is_visible_in_tree() or button.disabled:
		_fail("requested UI button unavailable")
		return false
	button.grab_focus()
	await get_tree().process_frame
	await _press_key(KEY_ENTER)
	return true
