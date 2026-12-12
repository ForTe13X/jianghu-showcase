extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_world_entry_v1.gd"
## Ordinary New Game and Town market interaction; no state fixture is staged.


func _ready() -> void:
	var evidence_seed := 4
	for arg in OS.get_cmdline_user_args():
		if String(arg).begins_with("seed="):
			evidence_seed = int(String(arg).trim_prefix("seed="))
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir("user://journey_natural_market_seed_%d_saves" % evidence_seed)
	_main.set_run_seed(evidence_seed)
	add_child(_main)
	print("Natural market probe: seed=", evidence_seed)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("did not start at Menu")
		return
	if not await _activate(_main.current_screen().get_node("%NewGame") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("New Game did not enter Town")
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	for _step in 120:
		if String(town.get("_near_kind")) == "market":
			break
		await _tap_key(KEY_D)
	if String(town.get("_near_kind")) != "market":
		_fail("market approach blocked at " + str(town.get("_player")))
		return
	print("Natural market probe: reached market at ", town.get("_player"))
	await _tap_key(KEY_E)
	await _hold(2)
	print("Natural market probe: receipt=", town.get("_scavenge_receipt"),
		" inventory=", _main._state.get("inventory", {}), " satiety=", _main._state.get("satiety"))
	if _main._peek_save() != _main._state:
		_fail("market action did not persist exact state")
		return
	get_tree().quit()
