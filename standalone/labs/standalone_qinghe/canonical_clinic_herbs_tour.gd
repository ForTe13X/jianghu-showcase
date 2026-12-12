extends Node
## Controlled evidence: the herb display opens Lin Wan's canonical recovery UI.
## HP and one medicine item are staged so the interaction can be observed.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const MEDICINE_ID := "item.consumable.jinchuang_yao"

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_clinic_herbs_tour_saves"
	add_child(_main)
	print("HERBS TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("HERBS TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.2:
		_main._state["player"]["stats"]["hp"] = 40
		_main._state["inventory"]["owned"][MEDICINE_ID] = 1
		_main._persist()
		town.set_context(_main._town_context())
		var entry := QingheTownLayout.building("qinghe.huichun_clinic")
		town._player = QingheTownLayout.exterior_door_zone(entry).get_center()
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("HERBS TOUR staged HP 40 and one medicine; clinic door")
	elif _phase == 2 and _elapsed >= 2.1:
		town._enter_building(QingheTownLayout.building("qinghe.huichun_clinic"))
		town._player = QingheTownLayout.cell_center(Vector2i(29, 8))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 3
		print("HERBS TOUR herb display near: ", town._clinic_herb_near())
	elif _phase == 3 and _elapsed >= 4.2:
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 4
		print("HERBS TOUR E opens recovery: ", town._recovery_panel.visible,
			"; HP remains ", _main._state["player"]["stats"]["hp"])
	elif _phase == 4 and _elapsed >= 5.5:
		for child in town._recovery_actions.get_children():
			if child is Button and not (child as Button).disabled \
					and (child as Button).text.contains("金创药"):
				(child as Button).pressed.emit()
				print("HERBS TOUR selected medicine")
				break
		_phase = 5
	elif _phase == 5 and _elapsed >= 7.5:
		print("HERBS TOUR final HP: ", _main._state["player"]["stats"]["hp"],
			"; medicine remaining: ", _main._state["inventory"]["owned"].get(MEDICINE_ID, 0),
			"; state valid: ", SkeletonGameState.is_valid(_main._state))
		get_tree().quit()
