extends Node
## Controlled evidence of the real Main -> Town -> inn rest transaction.
## The driver stages an injured player and coins in an isolated evidence save;
## the existing Main handler alone spends coins, restores HP, and persists.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_inn_bed_tour_saves"
	add_child(_main)
	print("INN BED TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("INN BED TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.1:
		_main._state["player"]["stats"]["hp"] = 40
		_main._state[SkeletonGameState.COIN_KEY] = 100
		_main._persist()
		town.set_context(_main._town_context())
		var entry := QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)
		town._player = QingheTownLayout.exterior_door_zone(entry).get_center()
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("INN BED TOUR staged HP 40 and coin 100; inn door")
	elif _phase == 2 and _elapsed >= 2.0:
		town._enter_building(QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
		town._player = QingheTownLayout.stair_zone(
			QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)).get_center()
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 3
		print("INN BED TOUR first floor")
	elif _phase == 3 and _elapsed >= 3.1:
		town._change_floor(QingheTownLayout.FLOOR_2)
		town._player = QingheTownLayout.sihai_inn_rest_zone().get_center()
		town._update_actions()
		town.get_node("World").refresh()
		town._interaction_sheet.hide()
		_phase = 4
		print("INN BED TOUR bed focus ready: ", town.housing_rest_context_allowed())
	elif _phase == 4 and _elapsed >= 4.3:
		town._update_actions()
		_phase = 5
		print("INN BED TOUR rest prompt visible")
	elif _phase == 5 and _elapsed >= 5.3:
		var before_coin := int(_main._state[SkeletonGameState.COIN_KEY])
		var before_hp := SkeletonGameState.player_hp(_main._state)
		print("INN BED TOUR focus at E: ", town._near_kind,
			"; allowed ", town.housing_rest_context_allowed(),
			"; visible ", town._housing_rest.visible,
			"; in tree ", town._housing_rest.is_visible_in_tree(),
			"; disabled ", town._housing_rest.disabled,
			"; detail ", town._detail.visible,
			"; journal ", town._journal.visible)
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 6
		print("INN BED TOUR E opened confirmation: ", town._detail.visible,
			"; coin still ", before_coin, "; HP still ", before_hp)
	elif _phase == 6 and _elapsed >= 6.5:
		if town._detail.visible and town._detail_action == town._housing_rest:
			town._housing_rest.pressed.emit()
		print("INN BED TOUR confirmed rest: coin ",
			_main._state[SkeletonGameState.COIN_KEY], ", HP ",
			SkeletonGameState.player_hp(_main._state))
		_phase = 7
	elif _phase == 7 and _elapsed >= 8.8:
		print("INN BED TOUR final state valid: ", SkeletonGameState.is_valid(_main._state))
		get_tree().quit()
