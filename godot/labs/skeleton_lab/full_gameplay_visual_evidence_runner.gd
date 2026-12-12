extends SceneTree
## Continuous visual tour through the current playable vertical slice.  It owns
## no game rules: Main receives an isolated save directory and every durable
## transition uses its existing runtime handlers. Town/map presentation seeks
## only shorten long walking and camera demonstrations for the recording.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://visual_evidence/full_gameplay_v1"
const RUN_SEED: int = 4 # First audited seed with a clean Qinghe -> Liuxi route.
const END_FRAME: int = 2040

var _frame: int = 0
var _main: SkeletonMain = null


func _initialize() -> void:
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(640, 360))
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(SAVE_DIR)
	_main.set_run_seed(RUN_SEED)
	root.add_child(_main)


func _process(_delta: float) -> bool:
	_frame += 1
	if _frame == 60:
		_main.call("_on_new_game_requested")
	elif _frame > 90 and _frame < 210 and _main.current_screen_id() == SkeletonScreen.TOWN:
		# Real swept/collision-tested movement along Qinghe's west-east road.
		_main.current_screen().call("_move_with_presentation", Vector2(2, 0), 1.0 / 30.0, false)
	elif _frame == 230:
		_main.current_screen().call("_open_journal_from_button")
	elif _frame == 350:
		_main.current_screen().call("_close_journal")
	elif _frame == 380:
		_main.call("_enter_world_battle", SkeletonMain.MENU_ENCOUNTER,
			SkeletonMain.BATTLE_ROLE_MENU, SkeletonScreen.TOWN)
	elif _frame == 700:
		_main.call("_on_navigate_requested", SkeletonScreen.TOWN)
	elif _frame == 760:
		# Presentation seek back to the authored gate; the exit itself still goes
		# through the live-locality gate, signed offer and Main transaction.
		var town := _main.current_screen() as SkeletonQingheTownScreen
		town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))
		town.call("_sync_camera")
		town.call("_update_actions")
	elif _frame == 780:
		var exit := SkeletonMain.town_exit_projection(
			_main.game_state(), QingheTownLayout.EXIT_WEST_GATE)
		_main.call("_on_town_exit_requested", exit["exit_id"], exit["target_id"], exit["binding"])
	elif _frame == 930:
		_main.call("_on_move_requested", "tile.qinghe.bamboo_road")
	elif _frame == 995:
		_world_map().call("focus_qinghe_region")
	elif _frame == 1060:
		_world_map().call("zoom_in")
	elif _frame == 1100:
		_world_map().call("pan_camera", Vector2(-64, 24))
	elif _frame == 1145:
		_world_map().call("enter_atomic_tile", Vector2i(52, 18))
	elif _frame == 1235:
		(_world_map().get_node("%TileDive") as SkeletonWorldTileDivePanel).pan_local(Vector2i(14, 7))
	elif _frame == 1300:
		(_world_map().get_node("%TileDive") as SkeletonWorldTileDivePanel).close()
	elif _frame == 1345:
		_main.current_screen().call("_set_active_tab", 1)
	elif _frame == 1400:
		_main.current_screen().call("_set_active_tab", 2)
	elif _frame == 1455:
		_main.current_screen().call("_set_active_tab", 3)
	elif _frame == 1510:
		_main.current_screen().call("_set_active_tab", 0)
	elif _frame == 1550:
		_main.call("_on_move_requested", "tile.qinghe.ruined_temple")
	elif _frame == 1620:
		_main.call("_on_move_requested", QingheTownLayout.LIUXI_TEMPLATE_TILE_ID)
	elif _frame == 1690:
		_main.current_screen().call("_open_journal_from_button")
	elif _frame == 1810:
		_main.current_screen().call("_close_journal")
	elif _frame >= END_FRAME:
		print("[visual-evidence] full gameplay capture complete: %d frames" % _frame)
		quit(0)
	return false


func _world_map() -> Control:
	if _main.current_screen_id() != SkeletonScreen.WORLD:
		push_error("FullGameplayVisualEvidence: expected world screen at frame %d" % _frame)
		quit(1)
		return null
	return _main.current_screen().get_node("%WorldMapPanel") as Control
