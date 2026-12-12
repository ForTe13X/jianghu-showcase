extends GutTest
## Historical V1 UI navigation through real inventory intents and storage CAS.
## Owned items below are initialization fixtures, not a loot or journey claim.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TEST_DIR := "user://test_main_equipment_navigation"
const SWORD := "item.weapon.old_iron_sword"


func before_each() -> void:
	_wipe_slots()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_slots()


func test_equip_and_unequip_keep_the_visible_inventory_and_usable_controller_focus() -> void:
	var main := _boot_owned()
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	var before := main.game_state().duplicate(true)
	await _open_inventory(main)
	var equip := _equipment_button(main, "equip", SWORD)
	assert_not_null(equip)
	if equip == null:
		return
	equip.grab_focus()
	await get_tree().process_frame
	var old_scroll := (main.current_screen().get_node("%Scroll") as ScrollContainer).scroll_vertical
	_accept(main)
	await _settle()
	_assert_inventory_focus(main, "equip", SWORD)
	var after := main.game_state().duplicate(true)
	assert_eq(after["inventory"]["equipped"]["main_hand"], SWORD)
	assert_eq(_loaded(), after, "only the durable equipment result is projected")
	var expected := before.duplicate(true)
	expected["inventory"]["equipped"]["main_hand"] = SWORD
	assert_eq(after, expected, "navigation does not alter time, items, stats or RNG facts")
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_gte((main.current_screen().get_node("%Scroll") as ScrollContainer).scroll_vertical,
		old_scroll, "the existing row remains in view when an unequip row is inserted above it")
	var unequip := _equipment_button(main, "unequip", SWORD)
	assert_not_null(unequip)
	if unequip == null:
		return
	unequip.grab_focus()
	_accept(main)
	await _settle()
	_assert_inventory_focus(main, "equip", SWORD)
	assert_eq(main.game_state(), before, "unequip only clears the slot")
	assert_eq(_loaded(), before)
	assert_eq(rng.snapshot_cursors(), cursors)


func test_same_equipment_noop_keeps_the_page_focus_and_all_save_slots() -> void:
	var main := _boot_owned(true)
	await _open_inventory(main)
	var equip := _equipment_button(main, "equip", SWORD)
	assert_not_null(equip)
	if equip == null:
		return
	equip.grab_focus()
	var before := main.game_state().duplicate(true)
	var slots := _slots()
	_accept(main)
	await _settle()
	_assert_inventory_focus(main, "equip", SWORD)
	assert_eq(main.game_state(), before)
	assert_eq(_slots(), slots, "reapplying the same equipment cannot rotate the save")


func test_losing_equipment_cas_keeps_live_inventory_focus_state_rng_and_winning_slots() -> void:
	var main := _boot_owned()
	await _open_inventory(main)
	var equip := _equipment_button(main, "equip", SWORD)
	assert_not_null(equip)
	if equip == null:
		return
	equip.grab_focus()
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	var before := main.game_state().duplicate(true)
	var winner := before.duplicate(true)
	winner["coin"] += 1
	assert_true(SaveManager.save_if_latest_matches(TEST_DIR, StateHash.of(before), winner,
		SkeletonGameState.save_state_migrations()))
	var slots := _slots()
	_accept(main)
	assert_push_error("latest committed state changed")
	assert_push_error("存档失败")
	await _settle()
	_assert_inventory_focus(main, "equip", SWORD)
	assert_eq(main.game_state(), before, "a failed save cannot promote the equip candidate")
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)
	assert_eq(_loaded(), winner)


func test_pending_navigation_layout_cannot_steal_focus_after_an_immediate_screen_exit() -> void:
	var main := _boot_owned()
	await _open_inventory(main)
	var equip := _equipment_button(main, "equip", SWORD)
	assert_not_null(equip)
	if equip == null:
		return
	equip.grab_focus()
	_accept(main)
	var equipped := main.game_state().duplicate(true)
	var slots := _slots()
	main.call("_open_menu")
	await _settle()
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var focused := main.get_viewport().gui_get_focus_owner()
	assert_not_null(focused)
	if focused != null:
		assert_true(main.current_screen().is_ancestor_of(focused),
			"queued inventory layout cannot grab focus from the new Menu")
	assert_eq(main.game_state(), equipped)
	assert_eq(_slots(), slots)


func _boot_owned(equipped: bool = false) -> SkeletonMain:
	# Retained definition-ID/five-slot UI is a historical V1 consumer. Build its
	# hex/civil variant through the public upgrades without stripping V2 state.
	var state := SkeletonGameState.new_game(1)
	var expanded: Variant = SkeletonGameState.plan_qinghe_hex_expansion(state)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary: return null
	state = expanded["candidate_state"]
	var civil := SkeletonGameState.plan_upgrade_civil_life(state)
	assert_true(civil["ok"], civil.get("diagnostic", ""))
	if not civil["ok"]: return null
	state = civil["candidate_state"]
	assert_true(LtInventory.is_valid(state["inventory"]))
	assert_false(state.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	state["player_tile"] = "tile.qinghe.south_fields"
	var items := SkeletonGameState.load_item_defs()
	for item: LtItemDef in items.values():
		if LtItemDef.EQUIPPABLE_TYPES.has(item.item_type):
			state["inventory"]["owned"][item.id] = 1
	if equipped:
		state["inventory"]["equipped"]["main_hand"] = SWORD
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SaveManager.save(TEST_DIR, state))
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_DIR)
	main.set_run_seed(1)
	viewport.add_child(main)
	main.call("_on_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	return main


func _open_inventory(main: SkeletonMain) -> void:
	(main.current_screen().get_node("%InventoryTab") as Button).pressed.emit()
	await _settle()
	assert_true((main.current_screen().get_node("%InventoryTab") as Button).button_pressed)


func _equipment_button(main: SkeletonMain, action: String, item_id: String) -> Button:
	for child: Node in main.current_screen().get_node("%EquipBox").get_children():
		if child is Button and String(child.get_meta("equipment_action", "")) == action \
				and String(child.get_meta("item_id", "")) == item_id:
			return child as Button
	return null


func _assert_inventory_focus(main: SkeletonMain, action: String, item_id: String) -> void:
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_true((main.current_screen().get_node("%InventoryTab") as Button).button_pressed)
	assert_false((main.current_screen().get_node("%MapViewport") as Control).visible)
	var focused := main.get_viewport().gui_get_focus_owner() as Control
	assert_same(focused, _equipment_button(main, action, item_id))
	if focused != null:
		assert_true(focused.is_visible_in_tree())
		var scroll := main.current_screen().get_node("%Scroll") as ScrollContainer
		assert_true(scroll.get_global_rect().grow(1).encloses(focused.get_global_rect()),
			"the retained controller action must be visible after the remount")


func _accept(main: SkeletonMain) -> void:
	var press := InputEventAction.new()
	press.action = "ui_accept"
	press.pressed = true
	main.get_viewport().push_input(press, true)
	var release := InputEventAction.new()
	release.action = "ui_accept"
	release.pressed = false
	main.get_viewport().push_input(release, true)


func _settle() -> void:
	await get_tree().process_frame
	await get_tree().process_frame


func _loaded() -> Dictionary:
	return SaveManager.load_latest(TEST_DIR, SkeletonGameState.save_state_migrations())


func _slots() -> Dictionary:
	var bytes: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := TEST_DIR.path_join(name)
		bytes[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else PackedByteArray()
	return bytes


func _wipe_slots() -> void:
	var path := ProjectSettings.globalize_path(TEST_DIR)
	if not path.replace("\\", "/").ends_with("/test_main_equipment_navigation"):
		return
	var directory := DirAccess.open(path)
	if directory == null:
		return
	for filename: String in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(path)
