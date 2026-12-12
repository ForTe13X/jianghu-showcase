extends Node
## Controlled Main/Town evidence of the Six Doors docket and its read-only record.
## Only Town's transient presentation coordinates are staged in this separate save.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""
var _expected_heat := -1
var _detail_verified := false
var _away_verified := false


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_six_doors_docket_tour_saves"
	add_child(_main)
	print("DOCKET TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("DOCKET TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.1:
		town._enter_building(QingheTownLayout.building("qinghe.six_doors"))
		town._player = QingheTownLayout.cell_center(Vector2i(80, 42))
		town._update_actions()
		town.get_node("World").refresh()
		_before_hash = StateHash.of(_main._state)
		var grid := SkeletonGameState.assemble_world_grid(_main._state) as WorldGrid
		var tile := SkeletonGameState.find_tile(grid, String(_main._state["player_tile"]))
		_expected_heat = tile.law_heat if tile != null else -1
		_phase = 2
		print("DOCKET TOUR focused: ", town._docket_near(),
			"; kind: ", town._near_kind,
			"; heat: ", _expected_heat,
			"; unchanged: ", StateHash.of(_main._state) == _before_hash)
		if not town._docket_near() or town._near_kind != "docket" or _expected_heat < 0:
			get_tree().quit(1)
	elif _phase == 2 and _elapsed >= 3.5:
		_phase = 3
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		Input.parse_input_event(event)
	elif _phase == 3 and _elapsed >= 4.0:
		_detail_verified = town._detail.visible \
			and town._detail_text.text.contains("六扇门案牍") \
			and town._detail_text.text.contains("镇中热度 %d" % _expected_heat) \
			and StateHash.of(_main._state) == _before_hash
		_phase = 4
		print("DOCKET TOUR E detail: ", town._detail.visible,
			"; title: ", town._detail_text.text.contains("六扇门案牍"),
			"; heat: ", town._detail_text.text.contains("镇中热度 %d" % _expected_heat),
			"; unchanged: ", StateHash.of(_main._state) == _before_hash)
		if not _detail_verified:
			get_tree().quit(1)
	elif _phase == 4 and _elapsed >= 5.8:
		town._close_detail()
		town._player = QingheTownLayout.cell_center(Vector2i(77, 43))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 5
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		Input.parse_input_event(event)
	elif _phase == 5 and _elapsed >= 6.2:
		_away_verified = not town._docket_near() and not town._detail.visible
		_phase = 6
		print("DOCKET TOUR away: ", not town._docket_near(),
			"; detail stays closed: ", not town._detail.visible,
			"; kind: ", town._near_kind)
		if not _away_verified:
			get_tree().quit(1)
	elif _phase == 6 and _elapsed >= 8.5:
		var saved: Variant = SaveManager.load_latest(_main._save_dir,
			SkeletonGameState.save_state_migrations())
		var verified: bool = SkeletonGameState.is_valid(_main._state) \
			and StateHash.of(_main._state) == _before_hash \
			and saved == _main._state and _detail_verified and _away_verified
		print("DOCKET TOUR final valid: ", SkeletonGameState.is_valid(_main._state),
			"; unchanged: ", StateHash.of(_main._state) == _before_hash,
			"; saved matches: ", saved == _main._state)
		get_tree().quit(0 if verified else 1)
