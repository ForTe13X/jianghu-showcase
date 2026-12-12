extends Node
## Controlled Main/Town evidence of Yunshang's rack, E, journal and equip.
## Local cloth armor is staged only in this separate evidence save; the actual equip
## button still sends its intent to Main's canonical ledger and save route.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const STAGED_ITEM := "item.armor.qingzhu_jia"

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_cloth_rack_tour_saves"
	add_child(_main)
	print("CLOTH RACK TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("CLOTH RACK TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.1:
		_main._state["inventory"]["owned"][STAGED_ITEM] = 1
		_main._persist()
		town.set_context(_main._town_context())
		town._enter_building(QingheTownLayout.building("qinghe.yunshang_cloth"))
		town._player = QingheTownLayout.cell_center(Vector2i(10, 11))
		town._update_actions()
		town.get_node("World").refresh()
		_before_hash = StateHash.of(_main._state)
		_phase = 2
		print("CLOTH RACK TOUR rack near: ", town._cloth_rack_near(),
			"; wardrobe ready: ", town._wardrobe_context_allowed(),
			"; focus kind: ", town._near_kind)
	elif _phase == 2 and _elapsed >= 3.6:
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 3
		print("CLOTH RACK TOUR E journal: ", town._journal.visible,
			"; page: ", town._journal.current_page(),
			"; state unchanged: ", StateHash.of(_main._state) == _before_hash)
	elif _phase == 3 and _elapsed >= 5.5:
		var choice: Button = null
		for node in town._journal.find_children("*", "Button", true, false):
			var button := node as Button
			if button != null and button.text.begins_with("配上") \
					and button.is_visible_in_tree() and not button.disabled:
				choice = button
				break
		if choice != null:
			choice.pressed.emit()
		_phase = 4
		print("CLOTH RACK TOUR equip button: ", choice != null,
			"; armor: ", _main._state["inventory"]["equipped"]["armor"],
			"; state changed: ", StateHash.of(_main._state) != _before_hash)
	elif _phase == 4 and _elapsed >= 8.5:
		var saved: Variant = SaveManager.load_latest(_main._save_dir,
			SkeletonGameState.save_state_migrations())
		print("CLOTH RACK TOUR final valid: ", SkeletonGameState.is_valid(_main._state),
			"; saved matches: ", saved == _main._state)
		get_tree().quit()
