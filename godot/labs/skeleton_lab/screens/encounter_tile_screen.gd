class_name SkeletonEncounterTileScreen
extends SkeletonScreen

const Ui = preload("res://assets/themes/jianghu_ui.gd")
## Walkable local view of one atomic world cell. Movement, collision, camera and
## proximity are transient presentation state. The screen still emits only an
## authored action id; Main rebuilds the live template before any state change.

signal rt_readiness_requested(action_id: String)
signal escort_ledger_enter_requested()
signal adjacent_edge_requested(port_id: String)

const ESCORT_LEDGER_DOOR_LOCAL := Vector2(340, 170)

const PLAYER_SIZE := SkeletonEncounterTileCatalog.LOCAL_PLAYER_SIZE
const MOVE_SPEED := 118.0
const RUN_SPEED_MULTIPLIER := 1.65
const MOVE_STEP := 4.0
const LocalActorMotion := preload("res://labs/skeleton_lab/presentation/local_actor_motion.gd")
const KeeperModelView := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const EasternFieldsView := preload("res://labs/skeleton_lab/presentation/eastern_fields_model_view.gd")
const EasternFieldsLayout := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const BambooRoadView := preload("res://labs/skeleton_lab/presentation/bamboo_road_model_view.gd")
const BambooRoadLayout := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const OUTDOOR_SCENE_NORMAL_SCALE := 0.75
const EASTERN_FIELDS_KEEPER_CAMERA_ANCHOR := Vector2(0.5, 0.92)
const PLAYER_WALK_ATLAS: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
const PLAYER_RUN_ATLAS: Texture2D = preload("res://labs/skeleton_lab/assets/local_actor_motion/chen_yu_run6.png")
const ACTOR_WALK_ATLASES := {
	"res://labs/skeleton_lab/assets/sprites/a_he.png": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he.png"),
	"res://labs/skeleton_lab/assets/sprites/shen_shuoshu.png": preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_storyteller.png"),
}
const INTERACTION_RADIUS := 58.0
const MAX_VISIBLE_ACTION_MARKERS := 2
const MAX_PATROL_ADVANCE_SECONDS := 60.0
const EDGE_MARGIN := SkeletonEncounterTileCatalog.LOCAL_EDGE_MARGIN
const EDGE_FADE_SECONDS := 0.18
const EDGE_CUE_DISTANCE := 144.0
const CAMERA_ANCHOR := Vector2(0.5, 0.58)
const ROUTE_TERRAIN_TEXTURE_PATH := "res://labs/skeleton_lab/assets/qinghe_town_v3/terrain_dirt_grass_wang16.png"
const DISTRICT_TRANSITION_SHADER := preload(
	"res://labs/skeleton_lab/assets/encounter_tiles/district_transition.gdshader")
const BIOME_PROP_PATHS := {
	"bamboo": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_grove_160.png",
	"canopy": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_canopy_192.png",
	"rock": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png",
	"pond": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_pond_192x144.png",
	"farm": "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/farmstead_192.png",
}
const BIOME_PROFILES := {
	"bamboo_pass": {
		"road_column": 16,
		"route_paths": [
			{"half_width": 36.0, "points": [
				Vector2(992, -64), Vector2(992, 192), Vector2(992, 320),
				Vector2(950, 384), Vector2(920, 444), Vector2(920, 560),
				Vector2(944, 560), Vector2(944, 620), Vector2(944, 740), Vector2(992, 784),
				Vector2(992, 960), Vector2(992, 1216),
			]},
			{"half_width": 32.0, "points": [
				Vector2(992, 320), Vector2(900, 280), Vector2(800, 250),
				Vector2(690, 274), Vector2(590, 320), Vector2(520, 390),
				Vector2(550, 450), Vector2(640, 470), Vector2(640, 420),
				Vector2(640, 360), Vector2(690, 320), Vector2(800, 300),
				Vector2(920, 320), Vector2(992, 320),
			]},
			{"half_width": 32.0, "points": [
				Vector2(992, 320), Vector2(1110, 280), Vector2(1240, 250),
				Vector2(1390, 255), Vector2(1530, 300), Vector2(1630, 370),
				Vector2(1670, 440), Vector2(1610, 510), Vector2(1480, 540),
				Vector2(1360, 530), Vector2(1280, 550), Vector2(1160, 560),
				Vector2(1050, 560), Vector2(944, 560),
			]},
			{"half_width": 32.0, "points": [
				Vector2(992, 784), Vector2(900, 805), Vector2(800, 845),
				Vector2(690, 890), Vector2(550, 920), Vector2(430, 900),
				Vector2(350, 850), Vector2(335, 790), Vector2(410, 780),
				Vector2(520, 790), Vector2(650, 800), Vector2(780, 800),
				Vector2(900, 790), Vector2(992, 784),
			]},
			{"half_width": 32.0, "points": [
				Vector2(992, 784), Vector2(1120, 815), Vector2(1260, 870),
				Vector2(1400, 930), Vector2(1540, 950), Vector2(1680, 920),
				Vector2(1770, 850), Vector2(1770, 790), Vector2(1660, 770),
				Vector2(1520, 780), Vector2(1380, 790), Vector2(1240, 790),
				Vector2(1120, 790), Vector2(992, 784),
			]},
		],
		"grove_kind": "bamboo", "grove_count": 48, "tint": Color(0.91, 1.0, 0.88),
		"landmarks": [["pond", 112, 948], ["farm", 1760, 118], ["rock", 1430, 690],
			["rock", 1810, 642], ["bamboo", 280, 72]],
	},
	"temple_wood": {
		"road_column": 12,
		"grove_kind": "canopy", "grove_count": 22, "tint": Color(0.88, 0.94, 0.84),
		"landmarks": [["pond", 1580, 214], ["rock", 286, 720], ["rock", 1514, 822], ["bamboo", 420, 128]],
	},
	"bandit_foothill": {
		"road_column": 20,
		"grove_kind": "canopy", "grove_count": 15, "tint": Color(0.96, 0.88, 0.78),
		"landmarks": [["farm", 166, 170], ["farm", 1458, 792], ["rock", 412, 884], ["rock", 1572, 230]],
	},
	"escort_farmland": {
		"road_column": 9,
		"grove_kind": "bamboo", "grove_count": 13, "tint": Color(1.0, 0.94, 0.82),
		"landmarks": [["farm", 154, 754], ["farm", 1456, 182], ["farm", 1510, 824], ["pond", 310, 180]],
	},
	"burial_wetland": {
		"road_column": 23,
		"grove_kind": "canopy", "grove_count": 20, "tint": Color(0.82, 0.9, 0.82),
		"landmarks": [["pond", 184, 764], ["pond", 1488, 192], ["rock", 466, 212], ["rock", 1516, 846]],
	},
	"cliff_approach": {
		"road_column": 15,
		"grove_kind": "rock", "grove_count": 18, "tint": Color(0.83, 0.88, 0.9),
		"landmarks": [["rock", 210, 154], ["rock", 390, 824], ["rock", 1468, 178], ["rock", 1582, 806], ["bamboo", 1210, 870]],
	},
}

@onready var _world_viewport: Control = %WorldViewport
@onready var _world_root: Control = %WorldRoot
@onready var _terrain_layer: Control = %TerrainLayer
@onready var _backdrop: TextureRect = %Backdrop
@onready var _prop_layer: Control = %PropLayer
@onready var _shade: ColorRect = %Shade
@onready var _actor_layer: Control = %ActorLayer
@onready var _action_layer: Control = %ActionLayer
@onready var _player: TextureRect = %Player
@onready var _title: Label = %Title
@onready var _subtitle: Label = %Subtitle
@onready var _detail: Label = %Detail
@onready var _receipt: Label = %Receipt
@onready var _controls_hint: Control = %ControlsHint
@onready var _footer_secondary_rule: Control = %FooterSecondaryRule
@onready var _exit: Button = %Exit
@onready var _rt_readiness: Button = %RtReadiness
@onready var _map_toggle: Button = %MapToggle
@onready var _edge_fade: ColorRect = %EdgeTransitionFade

var _template: Dictionary = {}
var _receipt_text := ""
var _requested_position: Variant = null
var _can_act := false
var _scavenge_ready := false
var _rt_readiness_action_id := ""
var _world_size := Vector2(768.0, 432.0)
var _district_origin := Vector2.ZERO
var _player_position := Vector2.ZERO
var _blockers: Array[Rect2] = []
var _action_buttons: Array[Button] = []
var _actors_by_name: Dictionary = {}
var _hostile_warning := ""
var _local_area_id := "exterior"
var _requested_area_id := "exterior"
var _door_buttons: Array[Button] = []
var _depth_props: Array[Control] = []
var _overview := false
var _overlay_open := false
var _location_labels: Array[Label] = []
var _overview_pin: Label = null
var _camera_scroll := Vector2.ZERO
var _player_motion := LocalActorMotion.new()
var _player_visual: TextureRect = null
var _run_keyboard_held := false
var _run_trigger_devices: Dictionary = {}
var _window_focused := true
var _civil_time_held := false
var _civil_clock := ""
var _build_workspace_ready := false
var _build_workspace_open := false
var _build_workspace_button: Button
var _build_workspace_focus_states: Dictionary = {}
var _movement_rearm := false
var _requested_edge_arrival_port_id := ""
var _edge_arrival_port_id := ""
var _edge_pending_id := ""
var _edge_fade_remaining := 0.0
var _edge_arrival_inward := Vector2.ZERO
var _edge_arrival_continuation := false
var _edge_header_states: Dictionary = {}
var _edge_destination_labels: Dictionary = {}
var _local_edge_ports: Array[Dictionary] = []
var _keeper_model_view: KeeperHutModelView
var _keeper_source_sprite: TextureRect
var _keeper_inspector: Control
var _keeper_inspect_close: Button
var _keeper_inspect_focus_return: Control
var _last_keeper_retirement: Dictionary = {}
var _outdoor_scene_view: OutdoorSceneModelView
var _outdoor_scene_active := false
var _outdoor_scene_syncing := false
var _outdoor_scene_legacy_visibility: Dictionary = {}
var _last_outdoor_scene_retirement: Dictionary = {}
## Bamboo Main supplies accepted fixed-step poses. This view only reads input
## and animates those poses; other exterior/interior consumers retain theirs.
var _bamboo_owned := false


func enter(context: Dictionary) -> void:
	_build_workspace_ready = typeof(context.get("build_workspace_ready", false)) == TYPE_BOOL \
		and context.get("build_workspace_ready", false) == true
	_civil_clock = String(context.get("civil_clock", ""))
	var template_v: Variant = context.get("template", {})
	_template = (template_v as Dictionary).duplicate(true) if template_v is Dictionary else {}
	_receipt_text = String(context.get("receipt", ""))
	_can_act = bool(context.get("can_act", false))
	_scavenge_ready = bool(context.get("scavenge_ready", false))
	_rt_readiness_action_id = String(context.get("rt_readiness_action_id", ""))
	_requested_position = context.get("player_position", null)
	_requested_area_id = String(context.get("local_area_id", "exterior"))
	_requested_edge_arrival_port_id = String(context.get("edge_arrival_port_id", ""))
	_bamboo_owned = context.get("bamboo_owned", false) == true


func encounter_template() -> Dictionary:
	return _template.duplicate(true)


## Main independently rebuilds this template before accepting the nearby intent.
## The source door remains separate from random travel encounters and the old hut.
func escort_ledger_entry_available() -> bool:
	if not _can_act or _civil_time_held or _edge_input_held() or _overlay_open or _overview or _local_area_id != "exterior": return false
	if String(_template.get("local_definition_id", "")) != "tile.qinghe.abandoned_escort": return false
	for door: Button in _door_buttons:
		if door.get_meta("local_door", "") == "escort_ledger": return _distance_to_button(door) <= INTERACTION_RADIUS
	return false


func player_position() -> Vector2:
	return _player_position


func bamboo_owned_exterior() -> bool:
	return _bamboo_owned and _local_area_id == "exterior" and _bamboo_road_context_allowed()


## Intent only. Main supplies the accepted tick and all resulting poses.
func bamboo_command() -> Dictionary:
	if not bamboo_owned_exterior() or civil_time_paused(): return {}
	var axis := _raw_movement_axis()
	if _movement_rearm:
		_movement_rearm = not axis.is_zero_approx()
		axis = Vector2.ZERO
	if not axis.is_zero_approx(): _release_hud_focus()
	return {"move": [int(signf(axis.x)), int(signf(axis.y))], "run": _run_requested()}


func apply_bamboo_projection(projection: Dictionary, running := false, move: Array = [0, 0]) -> bool:
	if not bamboo_owned_exterior() or not projection.get("player") is Dictionary \
			or not projection.get("actors") is Dictionary: return false
	var hero: Dictionary = projection["player"]
	var body: Array = hero.get("body_subpx", [])
	if body.size() != 2: return false
	var before := _player_position
	_player_position = Vector2(body[0], body[1]) / 1000.0
	_player_motion.accept_displacement(_player_position - before, running)
	_player_motion.face_cardinal(String(hero.get("facing", "south")))
	for id: String in {"herbalist": "采药人", "scout": "林间哨探", "raider": "巡林劫匪"}:
		var names := {"herbalist": "采药人", "scout": "林间哨探", "raider": "巡林劫匪"}
		var actor := _actors_by_name.get(names[id]) as TextureRect
		var pose: Dictionary = projection["actors"].get(id, {})
		var point: Array = pose.get("body_subpx", [])
		if actor == null or point.size() != 2: return false
		var motion := actor.get_meta("motion") as SkeletonLocalActorMotion
		var previous := actor.position
		actor.position = Vector2(point[0], point[1]) / 1000.0
		motion.accept_displacement(actor.position - previous)
		motion.face_cardinal(String(pose.get("facing", "south")))
		_sync_motion_visual(actor)
	_sync_bound_actions()
	_sync_player()
	_refresh_action_reach()
	# Request only after Main's accepted pose has reached the actual port.
	if move.size() == 2 and (move[0] != 0 or move[1] != 0):
		var axis := Vector2(move[0], move[1])
		var next := _player_position + axis
		if next != next.clamp(EDGE_MARGIN, _world_size - PLAYER_SIZE - EDGE_MARGIN):
			_try_adjacent_edge(axis, _player_position - before, running)
	return true


## A port request is local input, never a destination/cost/save authority.
## Own pending state is excluded so Main can independently revalidate the latch.
func adjacent_edge_context_allowed() -> bool:
	return _adjacent_edge_source_context_allowed() and _edge_fade_remaining <= 0.0


## Main may retain its existing fractional exploration minute only when this
## presentation handoff is the sole reason the ordinary clock is paused.
func adjacent_edge_clock_hold() -> bool:
	return _edge_input_held() and _adjacent_edge_source_context_allowed()


func _adjacent_edge_source_context_allowed() -> bool:
	return is_inside_tree() and is_visible_in_tree() and not is_queued_for_deletion() \
		and _window_focused and _can_act and _local_area_id == "exterior" \
		and not _civil_time_held and not _build_workspace_open and not _overlay_open and not _overview and not _keeper_inspecting()


func adjacent_edge_request_available(port_id: String) -> bool:
	if port_id.is_empty() or port_id != _edge_pending_id or not adjacent_edge_context_allowed():
		return false
	var port := SkeletonEncounterTileCatalog.edge_port_for(_template, port_id)
	if port.is_empty() or not _position_is_walkable(_player_position):
		return false
	return not SkeletonEncounterTileCatalog.edge_port_at_position(_template,
		_player_position, _edge_direction(String(port["edge"]))).is_empty()


## Denial leaves the exact source pose. A held direction cannot resubmit it.
func release_edge_transition() -> void:
	_edge_pending_id = ""
	_edge_fade_remaining = 0.0
	_edge_arrival_continuation = false
	_movement_rearm = true
	_clear_run_input()
	_stop_local_motion()
	_edge_fade.color.a = 0.0
	_set_edge_header_hold(false)
	_refresh_action_reach()


func edge_transition_snapshot() -> Dictionary:
	return {
		"pending": not _edge_pending_id.is_empty(),
		"requested_port_id": _edge_pending_id,
		"arrival_port_id": _edge_arrival_port_id,
		"fade_alpha": _edge_fade.color.a,
		"movement_rearm": _movement_rearm,
	}


func movement_presentation() -> Dictionary:
	var result := _player_motion.snapshot()
	result["run_requested"] = _run_requested()
	return result


func actor_presentation(actor_name: String) -> Dictionary:
	var actor := _actors_by_name.get(actor_name, null) as TextureRect
	if actor == null:
		return {}
	var motion := actor.get_meta("motion") as SkeletonLocalActorMotion
	var result := motion.snapshot()
	result["directional_art"] = actor.has_meta("motion_visual")
	return result


func local_area_id() -> String:
	return _local_area_id


func overview_open() -> bool:
	return _overview


func camera_offset() -> Vector2:
	return _camera_scroll


func interaction_available(action_id: String) -> bool:
	if _civil_time_held or _edge_input_held() or _keeper_inspecting():
		return false
	var button := _action_button(action_id)
	return button != null and not button.disabled


func focus_rt_readiness_button() -> void:
	if _rt_readiness.visible and not _rt_readiness.disabled:
		_rt_readiness.grab_focus()


func set_readiness_overlay_open(open: bool) -> void:
	# Only local input/patrol stops while the close-only overlay has focus.
	_overlay_open = open
	if open:
		_dismiss_keeper_inspector(false)
		_cancel_edge_arrival_continuation()
		_clear_run_input()
		_stop_local_motion()
	set_process(not open and _can_act)
	set_process_unhandled_key_input(not open)
	_exit.disabled = open
	_exit.focus_mode = Control.FOCUS_NONE if open else Control.FOCUS_ALL
	_rt_readiness.focus_mode = Control.FOCUS_NONE if open else Control.FOCUS_ALL
	_rt_readiness.disabled = open or not interaction_available(_rt_readiness_action_id)
	if _edge_input_held():
		_set_edge_header_hold(true)
	_refresh_footer_secondary()


func actor_position(actor_name: String) -> Vector2:
	var actor := _actors_by_name.get(actor_name, null) as TextureRect
	return actor.position if actor != null else Vector2.INF


func hostile_warning() -> String:
	return _hostile_warning


func biome_profile() -> String:
	return String(_template.get("biome_profile", ""))


func advance_actors(seconds: float) -> bool:
	if _civil_time_held or _edge_input_held() or (_bamboo_owned and _local_area_id == "exterior"):
		return false
	if not is_finite(seconds) or seconds <= 0.0 or seconds > MAX_PATROL_ADVANCE_SECONDS:
		return false
	var moved := false
	for actor_v in _actors_by_name.values():
		var actor := actor_v as TextureRect
		var motion := actor.get_meta("motion") as SkeletonLocalActorMotion
		var route := actor.get_meta("patrol", []) as Array
		var remaining := float(actor.get_meta("speed", 0.0)) * seconds
		if route.size() < 2 or remaining <= 0.0:
			motion.stop()
			_sync_motion_visual(actor)
			continue
		var route_index := int(actor.get_meta("route_index", 1))
		var guard := 0
		while remaining > 0.0 and guard < 512:
			var previous_position := actor.position
			var target := route[route_index] as Vector2
			var distance := actor.position.distance_to(target)
			if distance <= remaining + 0.001:
				actor.position = target
				remaining -= distance
				route_index = (route_index + 1) % route.size()
				guard += 1
			else:
				actor.position = actor.position.move_toward(target, remaining)
				remaining = 0.0
			var accepted := actor.position - previous_position
			if not accepted.is_zero_approx():
				motion.accept_displacement(accepted)
				moved = true
		actor.set_meta("route_index", route_index)
		_sync_motion_visual(actor)
	if moved:
		_sync_bound_actions()
		_refresh_action_reach()
		_sync_outdoor_scene_model()
	return moved


func _ready() -> void:
	visibility_changed.connect(_on_edge_visibility_changed)
	resized.connect(_layout_keeper_inspector)
	resized.connect(_on_outdoor_scene_resized)
	_build_keeper_inspector()
	_build_workspace_button = Button.new()
	_build_workspace_button.name = "BuildWorkspaceOpen"
	_build_workspace_button.position = Vector2(394, 5)
	_build_workspace_button.size = Vector2(52, 32)
	_build_workspace_button.text = "构筑"
	_build_workspace_button.tooltip_text = "行装与武学 · C / X"
	_build_workspace_button.accessibility_name = "打开构筑"
	_build_workspace_button.visible = _build_workspace_ready
	_build_workspace_button.focus_mode = Control.FOCUS_NONE
	_build_workspace_button.pressed.connect(_on_build_workspace_pressed)
	get_node("Header").add_child(_build_workspace_button)
	_exit.pressed.connect(_leave_local_view)
	_map_toggle.pressed.connect(toggle_overview)
	_rt_readiness.pressed.connect(_on_rt_readiness_pressed)
	_exit.focus_mode = Control.FOCUS_NONE
	_map_toggle.focus_mode = Control.FOCUS_NONE
	_rt_readiness.focus_mode = Control.FOCUS_NONE
	if not SkeletonEncounterTileCatalog.is_valid_template(_template):
		_title.text = "地点装配失败"
		_subtitle.text = "返回区域地图后重试"
		_detail.text = "此地模板缺失或结构不完整。"
		_map_toggle.disabled = true
		_exit.grab_focus()
		return
	_local_area_id = _requested_area_id if _interiors().has(_requested_area_id) else "exterior"
	if _local_area_id != _requested_area_id:
		_requested_position = null
	_player_motion.set_run_art_available(true)
	_player_visual = _add_motion_visual(_player, PLAYER_WALK_ATLAS,
		SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET)
	_apply_template()
	set_process(true)
	_rt_readiness.disabled = not interaction_available(_rt_readiness_action_id)


func _on_rt_readiness_pressed() -> void:
	if _rt_readiness_action_id.is_empty() or not interaction_available(_rt_readiness_action_id):
		return
	rt_readiness_requested.emit(_rt_readiness_action_id)


func _process(delta: float) -> void:
	var arrival_frame := _edge_fade_remaining > 0.0
	_advance_edge_fade(delta)
	# The completion frame still belongs to the fade. Walking resumes on the
	# next ordinary frame, never with the whole fade delta as displacement.
	if arrival_frame:
		return
	if civil_time_paused() \
			or not is_finite(delta) or delta <= 0.0:
		return
	if _bamboo_owned and _local_area_id == "exterior":
		return
	if _local_area_id == "exterior":
		advance_actors(delta)
	var axis := _raw_movement_axis()
	if _movement_rearm:
		_movement_rearm = not axis.is_zero_approx()
		axis = Vector2.ZERO
	if not axis.is_zero_approx():
		_release_hud_focus()
		var running := _run_requested()
		var speed := MOVE_SPEED * (RUN_SPEED_MULTIPLIER if running else 1.0)
		_move_player_displacement(axis * speed * delta, running)
	else:
		_player_motion.stop()
		_sync_player_visual()
	_sync_outdoor_scene_model()


func _raw_movement_axis() -> Vector2:
	var axis := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	var wasd := Vector2(
		float(Input.is_key_pressed(KEY_D)) - float(Input.is_key_pressed(KEY_A)),
		float(Input.is_key_pressed(KEY_S)) - float(Input.is_key_pressed(KEY_W)))
	return wasd.normalized() if not wasd.is_zero_approx() else axis


func civil_time_paused() -> bool:
	return _civil_time_held or _edge_input_held() or _build_workspace_open or not _can_act or _overview or _overlay_open or not _window_focused \
		or _keeper_inspecting() or not is_visible_in_tree() or is_queued_for_deletion()


func set_civil_time_hold(held: bool) -> void:
	if held == _civil_time_held:
		return
	_civil_time_held = held
	if held:
		_dismiss_keeper_inspector(false)
		_cancel_edge_arrival_continuation()
		_movement_rearm = true
		_clear_run_input()
		_stop_local_motion()
	else:
		_movement_rearm = not _raw_movement_axis().is_zero_approx()
	_refresh_footer_secondary()


func build_workspace_context_allowed() -> bool:
	return _build_workspace_ready and is_inside_tree() and is_visible_in_tree() \
		and not is_queued_for_deletion() and not _civil_time_held \
		and not _build_workspace_open and not _overview and not _overlay_open and not _edge_input_held() and not _keeper_inspecting()


func _on_build_workspace_pressed() -> void:
	if build_workspace_context_allowed():
		_clear_run_input()
		_stop_local_motion()
		build_workspace_requested.emit()


## Main owns civil hold composition; this seam preserves each HUD control's state.
func set_build_workspace_open(open: bool, _modal: Control = null) -> void:
	if open == _build_workspace_open:
		return
	_build_workspace_open = open
	if open:
		_dismiss_keeper_inspector(false)
		_cancel_edge_arrival_continuation()
		for control: Button in [_exit, _map_toggle, _rt_readiness, _build_workspace_button]:
			var previous := [control.focus_mode, control.disabled]
			if _edge_header_states.has(control):
				var edge_previous := _edge_header_states[control] as Array
				previous = [edge_previous[1], edge_previous[0]]
			_build_workspace_focus_states[control] = previous
			control.focus_mode = Control.FOCUS_NONE
			control.disabled = true
		_clear_run_input()
		_stop_local_motion()
	else:
		for value in _build_workspace_focus_states:
			if is_instance_valid(value):
				var control := value as Button
				var previous: Array = _build_workspace_focus_states[value]
				control.focus_mode = int(previous[0])
				control.disabled = bool(previous[1])
		_build_workspace_focus_states.clear()
		_movement_rearm = not _raw_movement_axis().is_zero_approx()
		if _edge_input_held():
			_set_edge_header_hold(true)
	_refresh_footer_secondary()


func refresh_civil_context(context: Dictionary) -> void:
	_build_workspace_ready = typeof(context.get("build_workspace_ready", false)) == TYPE_BOOL \
		and context.get("build_workspace_ready", false) == true
	if _build_workspace_button != null:
		_build_workspace_button.visible = _build_workspace_ready
	_civil_clock = String(context.get("civil_clock", ""))
	_can_act = bool(context.get("can_act", false))
	if not _can_act:
		_dismiss_keeper_inspector(false)
		_cancel_edge_arrival_continuation()
	_scavenge_ready = bool(context.get("scavenge_ready", false))
	_refresh_action_reach()
	_update_location_heading()


func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		_window_focused = false
		_dismiss_keeper_inspector(false)
		_cancel_edge_arrival_continuation()
		_clear_run_input()
		_stop_local_motion()
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN:
		_window_focused = true
	if what in [NOTIFICATION_APPLICATION_FOCUS_OUT, NOTIFICATION_APPLICATION_FOCUS_IN]:
		_refresh_footer_secondary()


func _input(event: InputEvent) -> void:
	if _handle_keeper_inspection_input(event):
		return
	if _civil_time_held or _build_workspace_open or _edge_input_held() or _movement_rearm \
			or not _window_focused or not is_visible_in_tree() or is_queued_for_deletion():
		return
	# Run is screen-local: no project settings or global InputMap additions.
	# Release/motion events must be handled before the pressed-only action gate.
	if event is InputEventKey and (event as InputEventKey).keycode == KEY_SHIFT:
		_run_keyboard_held = event.is_pressed() and _can_act and not _overlay_open and not _overview
		get_viewport().set_input_as_handled()
		return
	if event is InputEventJoypadMotion and (event as InputEventJoypadMotion).axis == JOY_AXIS_TRIGGER_RIGHT:
		var trigger := event as InputEventJoypadMotion
		if trigger.axis_value >= 0.55 and _can_act and not _overlay_open and not _overview:
			_run_trigger_devices[trigger.device] = true
		else:
			_run_trigger_devices.erase(trigger.device)
		get_viewport().set_input_as_handled()
		return
	if _overlay_open or not event.is_pressed() or event.is_echo():
		return
	if event.is_action("ui_left") or event.is_action("ui_right") \
			or event.is_action("ui_up") or event.is_action("ui_down"):
		# Cardinal input belongs to local walking, including after a modal has
		# restored a header control's focus. It must not also navigate that HUD.
		_release_hud_focus()
		get_viewport().set_input_as_handled()
		return
	var interact := false
	var back := false
	var map_pressed := false
	var inspect := false
	var build := false
	if event is InputEventKey:
		var key := (event as InputEventKey).keycode
		interact = key == KEY_E or key == KEY_ENTER
		back = key == KEY_ESCAPE
		map_pressed = key == KEY_TAB
		inspect = key == KEY_R
		build = _build_workspace_ready and key == KEY_C
	elif event is InputEventJoypadButton:
		var button := (event as InputEventJoypadButton).button_index
		interact = button == JOY_BUTTON_A
		back = button == JOY_BUTTON_B
		map_pressed = button == JOY_BUTTON_BACK
		inspect = button == JOY_BUTTON_Y
		build = _build_workspace_ready and button == JOY_BUTTON_X
	if not (interact or back or map_pressed or inspect or build):
		return
	if not _can_act and not back and not build:
		return
	get_viewport().set_input_as_handled()
	if build:
		_on_build_workspace_pressed()
	elif map_pressed:
		toggle_overview()
	elif _overview:
		if interact or back:
			toggle_overview()
	elif back:
		_leave_local_view()
	elif inspect:
		_on_rt_readiness_pressed()
	elif interact:
		var focused := get_viewport().gui_get_focus_owner()
		var accept_focused := event is InputEventJoypadButton or (event is InputEventKey \
			and (event as InputEventKey).keycode == KEY_ENTER)
		if accept_focused and focused in [_exit, _rt_readiness, _map_toggle, _build_workspace_button] and focused is Button:
			if not (focused as Button).disabled:
				(focused as Button).pressed.emit()
			return
		var nearest := _nearest_interaction()
		if nearest != null and not nearest.disabled:
			if nearest.has_meta("local_door"):
				_use_door(String(nearest.get_meta("local_door")))
			else:
				_request_action(String(nearest.get_meta("action_id", "")))


func _release_hud_focus() -> void:
	var focused := get_viewport().gui_get_focus_owner()
	if focused in [_exit, _rt_readiness, _map_toggle, _build_workspace_button]:
		(focused as Control).release_focus()


func _unhandled_key_input(event: InputEvent) -> void:
	_input(event)


func toggle_overview() -> void:
	if _civil_time_held or _edge_input_held() or _keeper_inspecting():
		return
	if _overlay_open:
		return
	_overview = not _overview
	_clear_run_input()
	_stop_local_motion()
	_sync_player()


func _leave_local_view() -> void:
	if _civil_time_held or _edge_input_held() or _keeper_inspecting():
		return
	if _overlay_open:
		return
	if _overview:
		toggle_overview()
	elif _local_area_id != "exterior":
		_use_door("exterior")
	else:
		encounter_exit_requested.emit()


func _edge_input_held() -> bool:
	return not _edge_pending_id.is_empty() or _edge_fade_remaining > 0.0


func _try_adjacent_edge(outward_axis: Vector2, accepted_displacement: Vector2, running: bool) -> bool:
	if not adjacent_edge_context_allowed() or _movement_rearm or not _edge_pending_id.is_empty():
		return false
	var port := SkeletonEncounterTileCatalog.edge_port_at_position(_template,
		_player_position, outward_axis)
	if port.is_empty() or not _position_is_walkable(_player_position):
		return false
	_edge_pending_id = String(port["id"])
	_movement_rearm = true
	_clear_run_input()
	_player_motion.accept_displacement(accepted_displacement, running)
	_stop_local_motion()
	_sync_player()
	_set_edge_header_hold(true)
	_edge_fade.color.a = 1.0
	adjacent_edge_requested.emit(_edge_pending_id)
	return true


func _apply_edge_arrival() -> void:
	var port_id := _requested_edge_arrival_port_id
	_requested_edge_arrival_port_id = ""
	if port_id.is_empty() or _local_area_id != "exterior":
		return
	var port := SkeletonEncounterTileCatalog.edge_port_for(_template, port_id)
	if port.is_empty():
		return
	var position := _vector(port["entry_position"] as Array)
	if not _position_is_walkable(position):
		return
	_player_position = position
	_edge_arrival_port_id = port_id
	_edge_arrival_inward = _edge_direction(String(port["entry_facing"]))
	_edge_arrival_continuation = true
	_player_motion.accept_displacement(_edge_arrival_inward)
	_player_motion.stop()
	_movement_rearm = true
	_edge_fade_remaining = EDGE_FADE_SECONDS
	_edge_fade.color.a = 1.0
	_set_edge_header_hold(true)


func _advance_edge_fade(delta: float) -> void:
	if _edge_fade_remaining > 0.0 and not _adjacent_edge_source_context_allowed():
		_cancel_edge_arrival_continuation()
	if _edge_fade_remaining <= 0.0 or not is_finite(delta) or delta <= 0.0 \
			or not _window_focused or not is_visible_in_tree() or is_queued_for_deletion():
		return
	_edge_fade_remaining = maxf(0.0, _edge_fade_remaining - delta)
	_edge_fade.color.a = _edge_fade_remaining / EDGE_FADE_SECONDS
	if _edge_fade_remaining <= 0.0:
		if _edge_arrival_continuation and _adjacent_edge_source_context_allowed():
			var axis := _raw_movement_axis()
			# The old outward input points into the reciprocal map. Only that
			# safe continuation (or released direction) bypasses modal rearming.
			if axis.is_zero_approx() or axis.dot(_edge_arrival_inward) > 0.0:
				_movement_rearm = false
				_resample_edge_run_input()
		_edge_arrival_continuation = false
		_set_edge_header_hold(false)
		_refresh_action_reach()


func _cancel_edge_arrival_continuation() -> void:
	if _edge_fade_remaining > 0.0:
		_edge_arrival_continuation = false
		_movement_rearm = true
		_clear_run_input()


func _on_edge_visibility_changed() -> void:
	if not is_visible_in_tree():
		_dismiss_keeper_inspector(false)
		if is_instance_valid(_keeper_model_view):
			_keeper_model_view.clear_projection()
		if is_instance_valid(_keeper_source_sprite):
			_keeper_source_sprite.show()
		_cancel_edge_arrival_continuation()
		if is_instance_valid(_outdoor_scene_view): _outdoor_scene_view.clear_projection()
		_set_outdoor_scene_active(false)
	elif is_node_ready():
		_sync_keeper_model()
		_sync_outdoor_scene_model()
	_refresh_footer_secondary()


func _resample_edge_run_input() -> void:
	_clear_run_input()
	_run_keyboard_held = Input.is_key_pressed(KEY_SHIFT)
	for device: int in Input.get_connected_joypads():
		if Input.get_joy_axis(device, JOY_AXIS_TRIGGER_RIGHT) >= 0.55:
			_run_trigger_devices[device] = true


func _set_edge_header_hold(held: bool) -> void:
	if held:
		for button: Button in [_exit, _map_toggle, _rt_readiness, _build_workspace_button]:
			if not _edge_header_states.has(button):
				_edge_header_states[button] = [button.disabled, button.focus_mode]
			button.disabled = true
			button.focus_mode = Control.FOCUS_NONE
		_release_hud_focus()
	else:
		for value in _edge_header_states:
			if is_instance_valid(value):
				var button := value as Button
				var previous := _edge_header_states[value] as Array
				button.disabled = bool(previous[0])
				button.focus_mode = int(previous[1])
		_edge_header_states.clear()
		if _build_workspace_open:
			for button: Button in [_exit, _map_toggle, _rt_readiness, _build_workspace_button]:
				button.disabled = true
				button.focus_mode = Control.FOCUS_NONE
		elif _overlay_open:
			_exit.disabled = true
			_rt_readiness.disabled = true
			_exit.focus_mode = Control.FOCUS_NONE
			_rt_readiness.focus_mode = Control.FOCUS_NONE


func _cache_edge_destination_labels() -> void:
	_edge_destination_labels.clear()
	_local_edge_ports = SkeletonEncounterTileCatalog.edge_ports(_template)
	for port: Dictionary in _local_edge_ports:
		var destination := SkeletonEncounterTileCatalog.template_for(String(port["destination_tile_id"]))
		_edge_destination_labels[String(port["id"])] = String(destination.get("display_name", "邻区"))


func _edge_cue_text() -> String:
	if not adjacent_edge_context_allowed() or _movement_rearm:
		return ""
	for port: Dictionary in _local_edge_ports:
		var edge_position := _vector(port["edge_position"] as Array)
		var direction := _edge_direction(String(port["edge"]))
		var to_edge := edge_position - _player_position
		var sideways := absf(to_edge.y) if direction.x != 0.0 else absf(to_edge.x)
		if sideways <= 24.0 and to_edge.dot(direction) >= 0.0 \
				and to_edge.dot(direction) <= EDGE_CUE_DISTANCE:
			var arrow := String({"east": "→", "west": "←", "north": "↑", "south": "↓"}.get(String(port["edge"]), ""))
			return "%s %s · 继续前行" % [arrow, _edge_destination_labels.get(String(port["id"]), "邻区")]
	return ""


static func _edge_direction(edge: String) -> Vector2:
	match edge:
		"east": return Vector2.RIGHT
		"west": return Vector2.LEFT
		"north": return Vector2.UP
		"south": return Vector2.DOWN
	return Vector2.ZERO


func try_move(displacement: Vector2) -> bool:
	return _move_player_displacement(displacement, false)


func _move_player_displacement(displacement: Vector2, running: bool) -> bool:
	if _bamboo_owned and _local_area_id == "exterior": return false
	if civil_time_paused() or _movement_rearm or not displacement.is_finite() or displacement.is_zero_approx():
		_player_motion.stop()
		_sync_player_visual()
		_sync_outdoor_scene_model()
		return false
	var previous_position := _player_position
	var steps := maxi(1, int(ceil(displacement.length() / MOVE_STEP)))
	var step := displacement / float(steps)
	var moved := false
	for _index in steps:
		# Fractional travel along bent paths must still stop at the exact body
		# margin. Clamp only the world edge; every <=4px step still checks solids.
		var proposed := _player_position + step
		var candidate := proposed.clamp(EDGE_MARGIN, _world_size - PLAYER_SIZE - EDGE_MARGIN)
		if not _position_is_walkable(candidate):
			break
		var advanced := candidate != _player_position
		if advanced:
			_player_position = candidate
			moved = true
		if proposed != candidate:
			# The accepted prefix reaches the real edge even for diagonal input.
			# All sync happens before emit; Main may retire this screen immediately.
			if _try_adjacent_edge(step, _player_position - previous_position, running):
				return moved
		if not advanced:
			break
	_player_motion.accept_displacement(_player_position - previous_position, running)
	if moved:
		_sync_player()
	else:
		_sync_player_visual()
		_sync_outdoor_scene_model()
	return moved


func _apply_template() -> void:
	_clear_run_input()
	_player_motion.stop()
	_clear_local_layers()
	_title.text = String(_template["display_name"])
	_receipt.text = _receipt_text
	_receipt.visible = not _receipt_text.is_empty()
	_district_origin = _vector(_template["district_origin"] as Array)
	_blockers.clear()
	if _local_area_id == "exterior":
		_build_exterior()
	else:
		_build_interior(_interiors()[_local_area_id] as Dictionary)
	if _requested_position is Array and (_requested_position as Array).size() == 2:
		var requested := _vector(_requested_position as Array)
		if requested.is_finite() and _position_is_walkable(requested):
			_player_position = requested
	_requested_position = null
	_apply_edge_arrival()
	_cache_edge_destination_labels()
	for node in [_world_root, _terrain_layer, _prop_layer, _shade, _actor_layer, _action_layer]:
		(node as Control).size = _world_size
	var accent := Color.from_string(String(_template["accent"]), Color(0.68, 0.52, 0.32))
	_title.add_theme_font_override("font", Ui.TITLE_FONT)
	_title.add_theme_color_override("font_color", Ui.TEXT)
	_add_actions(accent)
	_add_doors(accent)
	_sync_player()


func _clear_local_layers() -> void:
	_outdoor_scene_syncing = true
	_dismiss_keeper_inspector(false)
	_retire_outdoor_scene_model()
	_retire_keeper_model()
	_action_buttons.clear()
	_door_buttons.clear()
	_depth_props.clear()
	_actors_by_name.clear()
	_location_labels.clear()
	_overview_pin = null
	for layer in [_terrain_layer, _prop_layer, _actor_layer, _action_layer]:
		for child in (layer as Control).get_children():
			(layer as Control).remove_child(child)
			child.queue_free()
	_outdoor_scene_syncing = false


func _build_exterior() -> void:
	_terrain_layer.clip_contents = false
	_world_size = _vector(_template["world_size"] as Array)
	_player_position = _district_origin + _vector(_template["player_spawn"] as Array)
	var continuous := _template.has("continuous_landscape")
	if not continuous:
		_append_blockers(_template["blockers"] as Array, _district_origin)
		_append_blockers(_template.get("region_blockers", []) as Array, Vector2.ZERO)
	_build_terrain()
	_backdrop.visible = not continuous
	if not continuous:
		var backdrop_path := String(_template["backdrop"])
		if ResourceLoader.exists(backdrop_path, "Texture2D"):
			_backdrop.texture = load(backdrop_path) as Texture2D
			_backdrop.position = _district_origin
			_backdrop.size = (_backdrop.texture as Texture2D).get_size()
			_backdrop.material = _district_material(_backdrop.size)
	for district_v in _template.get("extra_districts", []) as Array:
		var district := district_v as Dictionary
		var origin := _vector(district["origin"] as Array)
		if not continuous:
			var scenery := _texture_rect(String(district["backdrop"]), origin,
				_vector(district["size"] as Array))
			if scenery != null:
				scenery.material = _district_material(scenery.size)
				scenery.z_index = -3500
				scenery.z_as_relative = false
				_prop_layer.add_child(scenery)
			_append_blockers(district.get("blockers", []) as Array, origin)
	if continuous:
		_build_continuous_landscape()
	else:
		_build_biome_props()
		_add_region_blocker_scenery()
	var region_props := _template.get("region_props", []) as Array
	for prop_index in region_props.size():
		_add_authored_prop(region_props[prop_index] as Dictionary, prop_index)
	_add_location_labels()
	_add_actors()


func _build_continuous_landscape() -> void:
	var layout := _template["continuous_landscape"] as Dictionary
	_append_blockers(layout["water_blockers"] as Array, Vector2.ZERO)
	var ground := SkeletonContinuousFieldPainter.new()
	ground.name = "ContinuousFieldGround"
	ground.z_as_relative = false
	ground.z_index = -3900
	ground.configure(layout, _template["landscape_kit"]["field_patches"] as Array,
		SkeletonContinuousFieldLayout.normalized_routes(_template["route_paths"] as Array))
	_terrain_layer.add_child(ground)
	for feature_v: Variant in layout["solid_features"] as Array:
		_append_blockers([feature_v["rect"]], Vector2.ZERO)
		_add_continuous_feature(feature_v as Dictionary)
	for prop_v: Variant in layout["landmark_props"] as Array:
		_add_authored_prop(prop_v as Dictionary)
	for prop_v: Variant in layout["scenery"] as Array:
		_add_authored_prop(prop_v as Dictionary)


func _add_continuous_feature(feature: Dictionary) -> void:
	if String(feature["kind"]) in ["bamboo", "orchard", "cliff", "grave"]:
		# Individual native alpha sprites preserve full canopy/rock silhouettes
		# and foot depth. A clipped opaque feature rectangle recreates collage.
		for prop_v: Variant in SkeletonContinuousFieldPainter.natural_instances(feature):
			_add_authored_prop(prop_v as Dictionary)
		return
	var rect := _rect(feature["rect"] as Array)
	var sprite := TextureRect.new()
	sprite.name = "FieldSolid_%03d" % _depth_props.size()
	sprite.texture = SkeletonContinuousFieldPainter.feature_texture(feature)
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	sprite.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	sprite.stretch_mode = TextureRect.STRETCH_KEEP
	sprite.position = rect.position - Vector2(0, 32)
	sprite.size = sprite.texture.get_size()
	sprite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var foot := Vector2(rect.size.x * 0.5, sprite.size.y)
	sprite.set_meta("feet_anchor", foot)
	sprite.set_meta("solid_footprint", rect)
	_set_depth(sprite, rect.end.y)
	_prop_layer.add_child(sprite)
	_depth_props.append(sprite)


func _add_region_blocker_scenery() -> void:
	# Existing solids receive one native landform or the legacy outcrop fill.
	# Appearance never extends their physical footprint or changes walking.
	var kit := _template.get("landscape_kit", {}) as Dictionary
	var patches := kit.get("bank_patches", []) as Array
	var bank_index := 0
	for rect_v in _template.get("region_blockers", []) as Array:
		var footprint := _rect(rect_v as Array)
		var bank := Control.new()
		bank.name = "RegionBank_%02d" % bank_index
		bank.position = footprint.position
		bank.size = footprint.size
		bank.clip_contents = true
		bank.mouse_filter = Control.MOUSE_FILTER_IGNORE
		bank.z_as_relative = false
		bank.z_index = -3300
		var native_patch := false
		if bank_index < patches.size() and ResourceLoader.exists(String(patches[bank_index]), "Texture2D"):
			var texture := load(String(patches[bank_index])) as Texture2D
			if texture != null and texture.get_size() == footprint.size:
				# One original landform per solid. Repeating short raised modules
				# made mechanical shelves; the native patch is never tiled/scaled.
				bank.add_child(_texture_rect(String(patches[bank_index]), Vector2.ZERO, footprint.size))
				native_patch = true
		if not native_patch:
			for y in range(0, int(footprint.size.y), 72):
				for x in range(0, int(footprint.size.x), 88):
					var rock := _texture_rect(String(BIOME_PROP_PATHS["rock"]),
						Vector2(x - 16, y - 24), Vector2(128, 112))
					if rock != null:
						bank.add_child(rock)
		bank_index += 1
		_prop_layer.add_child(bank)


func _build_interior(interior: Dictionary) -> void:
	# The native64 floor's last row exceeds the416px room by32px. Clip its
	# presentation instead of stretching the texture or changing room geometry.
	_terrain_layer.clip_contents = true
	_world_size = _vector(interior["world_size"] as Array)
	_player_position = _vector(interior["player_spawn"] as Array)
	_backdrop.hide()
	_append_blockers(interior.get("blockers", []) as Array, Vector2.ZERO)
	var floor_path := String(interior["floor_texture"])
	if ResourceLoader.exists(floor_path, "Texture2D"):
		# AtlasTexture repetition stretches an atlas region on this renderer.
		# Native cells retain the authored floor pixels without stretching them.
		var tile_size := Vector2i(_vector(interior.get("floor_tile_size", [16, 16]) as Array))
		var source_rect := _rect(interior.get("floor_region", [0, 0, tile_size.x, tile_size.y]) as Array)
		var atlas_coords := Vector2i(source_rect.position) / tile_size
		var atlas := TileSetAtlasSource.new()
		atlas.texture = load(floor_path) as Texture2D
		atlas.texture_region_size = tile_size
		atlas.create_tile(atlas_coords)
		var tiles := TileSet.new()
		tiles.tile_size = tile_size
		tiles.add_source(atlas, 0)
		var floor := TileMapLayer.new()
		floor.name = "RoomFloor"
		floor.tile_set = tiles
		floor.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		floor.z_as_relative = false
		floor.z_index = -4000
		for y in int(ceil(_world_size.y / float(tile_size.y))):
			for x in int(ceil(_world_size.x / float(tile_size.x))):
				floor.set_cell(Vector2i(x, y), 0, atlas_coords)
		_terrain_layer.add_child(floor)
	for prop_v in interior.get("props", []) as Array:
		_add_authored_prop(prop_v as Dictionary)
	for boundary in [false, true]:
		var geometry := Control.new()
		geometry.size = _world_size
		geometry.mouse_filter = Control.MOUSE_FILTER_IGNORE
		geometry.z_as_relative = false
		geometry.z_index = -2550 if boundary else -2900
		geometry.draw.connect(_draw_room_geometry.bind(geometry, interior, boundary))
		_prop_layer.add_child(geometry)
		geometry.queue_redraw()


func _draw_room_geometry(canvas: Control, interior: Dictionary, boundary: bool) -> void:
	# Authored solid footprints also supply visible wall/furniture bases. The
	# native floor and furnishing sprites retain their original pixels.
	for rect_v in interior.get("blockers", []) as Array:
		var rect := _rect(rect_v as Array)
		if rect.position.y == 0.0 and rect.size.x == _world_size.x \
				and not String(interior.get("north_wall_texture", "")).is_empty() \
				and ResourceLoader.exists(String(interior.get("north_wall_texture", "")), "Texture2D"):
			continue
		var is_boundary := rect.position.x <= 0.0 or rect.position.y <= 0.0 \
			or rect.end.x >= _world_size.x or rect.end.y >= _world_size.y
		if is_boundary != boundary:
			continue
		canvas.draw_rect(Rect2(rect.position + Vector2(3, 5), rect.size), Color(0.05, 0.035, 0.025, 0.4))
		canvas.draw_rect(rect, Color("6c4c32") if boundary else Color("5c3f29"))
		canvas.draw_rect(Rect2(rect.position + Vector2(3, 3), (rect.size - Vector2(6, 8)).max(Vector2.ONE)),
			Color("b9a37c") if boundary else Color("8c6842"))
		canvas.draw_rect(Rect2(rect.position, Vector2(rect.size.x, minf(8.0, rect.size.y))), Color("34291f"))
		for x in range(int(rect.position.x) + 16, int(rect.end.x), 64):
			canvas.draw_line(Vector2(x, rect.position.y + 8), Vector2(x, rect.end.y - 3),
				Color(0.18, 0.13, 0.08, 0.6), 2.0)


func _append_blockers(rects: Array, origin: Vector2) -> void:
	for rect_v in rects:
		var rect := _rect(rect_v as Array)
		rect.position += origin
		_blockers.append(rect)


func _add_authored_prop(definition: Dictionary, region_prop_index: int = -1) -> void:
	# The source owns occupied ground even if either visual fails to load.
	_append_blockers(definition.get("blockers", []) as Array, _vector(definition["position"] as Array))
	var prop := _texture_rect(String(definition["texture"]),
		_vector(definition["position"] as Array), _vector(definition["size"] as Array))
	if prop == null:
		if region_prop_index == 0:
			_add_keeper_model(null)
		return
	if definition.has("source_rect"):
		var atlas := AtlasTexture.new()
		atlas.atlas = prop.texture
		atlas.region = _rect(definition["source_rect"] as Array)
		prop.texture = atlas
	var foot := _vector(definition.get("feet_anchor", [prop.size.x * 0.5, prop.size.y * 0.85]) as Array)
	prop.set_meta("feet_anchor", foot)
	if definition.has("solid_footprint"):
		prop.set_meta("solid_footprint", definition["solid_footprint"])
	var ground_decal := bool(definition.get("ground_decal", false))
	if ground_decal:
		prop.z_as_relative = false
		prop.z_index = -3400
	else:
		_set_depth(prop, prop.position.y + foot.y)
	_prop_layer.add_child(prop)
	if not ground_decal:
		_depth_props.append(prop)
	if region_prop_index == 0:
		_add_keeper_model(prop)


func _add_keeper_model(source_sprite: TextureRect) -> void:
	if _local_area_id == "exterior" and _template.get("local_definition_id", "") == KeeperModelView.SOURCE_TILE:
		_keeper_source_sprite = source_sprite
	if not keeper_hut_model_projection().get("enabled", false):
		return
	_keeper_model_view = KeeperModelView.new()
	_keeper_model_view.name = "KeeperHutModel"
	_prop_layer.add_child(_keeper_model_view)
	_depth_props.append(_keeper_model_view)
	_sync_keeper_model()


func _texture_rect(path: String, origin: Vector2, dimensions: Vector2) -> TextureRect:
	if not ResourceLoader.exists(path, "Texture2D"):
		return null
	var sprite := TextureRect.new()
	sprite.texture = load(path) as Texture2D
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	sprite.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	sprite.stretch_mode = TextureRect.STRETCH_SCALE
	sprite.position = origin
	sprite.size = dimensions
	sprite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return sprite


func _district_material(dimensions: Vector2) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = DISTRICT_TRANSITION_SHADER
	material.set_shader_parameter("texture_size", dimensions)
	return material


func _interiors() -> Dictionary:
	return _template.get("interiors", {}) as Dictionary


func _add_doors(accent: Color) -> void:
	if _local_area_id == "exterior" and String(_template.get("local_definition_id", "")) == "tile.qinghe.abandoned_escort":
		_add_door("escort_ledger", _district_origin + ESCORT_LEDGER_DOOR_LOCAL, "进入账房高廊", accent)
	if _local_area_id == "exterior":
		for id_v in _interiors():
			var id := String(id_v)
			var interior := _interiors()[id] as Dictionary
			_add_door(id, _vector(interior["entrance"] as Array),
				"进入" + String(interior["display_name"]), accent)
	else:
		var interior := _interiors()[_local_area_id] as Dictionary
		var spawn := _vector(interior["player_spawn"] as Array)
		_add_door("exterior", _vector(interior.get("exit_position",
			[spawn.x + 12.0, spawn.y + 30.0]) as Array), "离开小屋", accent)
	_overview_pin = Label.new()
	_overview_pin.text = "●"
	_overview_pin.add_theme_color_override("font_color", Ui.FOCUS)
	_overview_pin.add_theme_font_size_override("font_size", 14)
	_overview_pin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_overview_pin.z_as_relative = false
	_overview_pin.z_index = -1
	_action_layer.add_child(_overview_pin)


func _add_door(id: String, position: Vector2, label: String, accent: Color) -> void:
	var button := Button.new()
	button.text = "门"
	button.tooltip_text = label
	button.accessibility_name = label
	button.set_meta("local_door", id)
	button.set_meta("label", label)
	button.set_meta("world_position", position)
	button.position = position - Vector2(12, 12)
	button.size = Vector2(24, 24)
	button.focus_mode = Control.FOCUS_NONE
	button.z_as_relative = false
	button.z_index = -10
	button.add_theme_color_override("font_color", Ui.TEXT)
	_style_outdoor_scene_interaction_marker(button)
	button.pressed.connect(_use_door.bind(id))
	_action_layer.add_child(button)
	_door_buttons.append(button)


func _style_outdoor_scene_interaction_marker(button: Button) -> bool:
	if _outdoor_scene_source_tile().is_empty(): return false
	# The existing hit rectangle and source anchor remain independent of this
	# small glyph. Build its transparent styles once, never on a camera tick.
	var empty := StyleBoxEmpty.new()
	for state: String in ["normal", "hover", "pressed", "disabled", "focus"]:
		button.add_theme_stylebox_override(state, empty)
	button.add_theme_font_size_override("font_size", 12)
	button.add_theme_color_override("font_color", Ui.TEXT)
	button.add_theme_color_override("font_hover_color", Ui.FOCUS)
	button.add_theme_color_override("font_pressed_color", Ui.FOCUS)
	button.add_theme_color_override("font_disabled_color", Ui.DISABLED)
	button.add_theme_color_override("font_outline_color", Ui.INK)
	button.add_theme_constant_override("outline_size", 1)
	return true


func _use_door(id: String) -> void:
	if _civil_time_held or _edge_input_held() or _keeper_inspecting():
		return
	if not _can_act or _overlay_open or _overview:
		return
	var door: Button = null
	for candidate in _door_buttons:
		if String(candidate.get_meta("local_door", "")) == id:
			door = candidate
	if door == null or _distance_to_button(door) > INTERACTION_RADIUS:
		_detail.text = "沿道路靠近门口后再进出。"
		return
	if id == "escort_ledger":
		if escort_ledger_entry_available(): escort_ledger_enter_requested.emit()
		return
	if _local_area_id == "exterior":
		if not _interiors().has(id):
			return
		_local_area_id = id
		_requested_position = (_interiors()[id] as Dictionary)["player_spawn"]
	else:
		if id != "exterior":
			return
		_requested_position = (_interiors()[_local_area_id] as Dictionary)["return_position"]
		_local_area_id = "exterior"
	_apply_template()


func _add_location_labels() -> void:
	for location_v in _template.get("local_locations", []) as Array:
		var location := location_v as Dictionary
		var label := Label.new()
		label.text = String(location["display_name"])
		label.size = Vector2(140, 22)
		label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		label.add_theme_font_size_override("font_size", Ui.CAPTION_SIZE)
		label.add_theme_color_override("font_color", Ui.TEXT)
		label.add_theme_color_override("font_outline_color", Ui.INK)
		label.add_theme_constant_override("outline_size", 3)
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		label.set_meta("anchor", _vector(location["anchor"] as Array))
		label.z_as_relative = false
		label.z_index = -30
		_action_layer.add_child(label)
		_location_labels.append(label)


func _nearest_interaction() -> Button:
	var nearest: Button = null
	var distance := INF
	var available: Button = null
	var available_distance := INF
	for button in _interaction_buttons():
		var candidate := _distance_to_button(button)
		if candidate < distance:
			distance = candidate
			nearest = button
		if not button.disabled and candidate < available_distance:
			available_distance = candidate
			available = button
	return available if available != null else nearest


func _interaction_buttons() -> Array[Button]:
	var buttons: Array[Button] = []
	buttons.append_array(_action_buttons)
	buttons.append_array(_door_buttons)
	return buttons


func _set_depth(item: CanvasItem, feet_y: float) -> void:
	item.z_as_relative = false
	item.z_index = clampi(int(round(feet_y)) - 3000, -3400, -100)


static func _rect(value: Array) -> Rect2:
	return Rect2(float(value[0]), float(value[1]), float(value[2]), float(value[3]))


func _add_actors() -> void:
	_actors_by_name.clear()
	var all_actors: Array = (_template["actors"] as Array).duplicate(true)
	all_actors.append_array(_template["wilderness_actors"] as Array)
	for actor_v in all_actors:
		var actor := actor_v as Dictionary
		var texture_path := String(actor["texture"])
		if not ResourceLoader.exists(texture_path, "Texture2D"):
			continue
		var sprite := TextureRect.new()
		sprite.name = "Actor_" + String(actor["name"])
		sprite.texture = load(texture_path) as Texture2D
		sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		sprite.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		sprite.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		sprite.mouse_filter = Control.MOUSE_FILTER_IGNORE
		sprite.position = _item_position(actor)
		sprite.size = Vector2(32, 48)
		sprite.modulate = Color(1.0, 0.82, 0.72) if String(actor["role"]) == "hostile" else Color.WHITE
		sprite.set_meta("actor_name", String(actor["name"]))
		sprite.set_meta("role", String(actor["role"]))
		sprite.set_meta("speed", float(actor["speed"]))
		sprite.set_meta("awareness", float(actor["awareness"]))
		var route: Array[Vector2] = []
		for point_v in actor["patrol"] as Array:
			route.append(_space_position(actor, _vector(point_v as Array)))
		sprite.set_meta("patrol", route)
		sprite.set_meta("route_index", 1 if route.size() > 1 else 0)
		sprite.set_meta("motion", LocalActorMotion.new())
		if ACTOR_WALK_ATLASES.has(texture_path):
			var visual := _add_motion_visual(sprite, ACTOR_WALK_ATLASES[texture_path] as Texture2D,
				SkeletonEncounterTileCatalog.LOCAL_ACTOR_FOOT_OFFSET)
			sprite.set_meta("motion_visual", visual)
		_actor_layer.add_child(sprite)
		_set_depth(sprite, sprite.position.y + sprite.size.y * 0.85)
		_actors_by_name[String(actor["name"])] = sprite
		sprite.tooltip_text = String(actor["name"])


func _add_actions(accent: Color) -> void:
	var all_actions: Array = (_template["actions"] as Array).duplicate(true)
	all_actions.append_array(_template["wilderness_actions"] as Array)
	for action_v in all_actions:
		var action := action_v as Dictionary
		if String(action.get("area_id", "exterior")) != _local_area_id:
			continue
		var button := Button.new()
		button.text = _action_glyph(String(action["kind"]))
		button.tooltip_text = String(action["detail"])
		button.accessibility_name = String(action["label"])
		button.set_meta("action_id", String(action["id"]))
		button.set_meta("kind", String(action["kind"]))
		button.set_meta("detail", String(action["detail"]))
		button.set_meta("label", String(action["label"]))
		button.set_meta("actor_name", String(action.get("actor_name", "")))
		var pos := _item_position(action)
		button.set_meta("world_position", pos)
		button.focus_mode = Control.FOCUS_NONE
		button.z_as_relative = false
		button.z_index = -10
		button.mouse_entered.connect(_show_action.bind(button))
		button.pressed.connect(_request_action.bind(String(action["id"])))
		if not _style_outdoor_scene_interaction_marker(button):
			var normal := StyleBoxFlat.new()
			normal.bg_color = Ui.SURFACE
			normal.border_color = Ui.LINE
			normal.set_border_width_all(1)
			normal.set_corner_radius_all(12)
			button.add_theme_stylebox_override("normal", normal)
			var active := normal.duplicate() as StyleBoxFlat
			active.bg_color = Ui.RAISED
			active.border_color = accent.lightened(0.22)
			button.add_theme_stylebox_override("hover", active)
			button.add_theme_stylebox_override("pressed", active)
			button.add_theme_stylebox_override("disabled", normal)
		_action_layer.add_child(button)
		button.position = pos - Vector2(12.0, 12.0)
		button.size = Vector2(24, 24)
		_action_buttons.append(button)
	_sync_bound_actions()


func _build_terrain() -> void:
	for child in _terrain_layer.get_children():
		child.queue_free()
	var tileset_path := String(_template["terrain_tileset"])
	if not ResourceLoader.exists(tileset_path, "Texture2D"):
		return
	var texture := load(tileset_path) as Texture2D
	var tile_size := int(_template["terrain_tile_size"])
	var columns := int(ceil(_world_size.x / float(tile_size)))
	var rows := int(ceil(_world_size.y / float(tile_size)))
	var seed := int(_template["biome_seed"])
	var profile := BIOME_PROFILES[String(_template["biome_profile"])] as Dictionary
	var route_paths := _route_paths(profile)
	if not route_paths.is_empty():
		_build_route_terrain(seed, profile, route_paths)
		return
	var road_column := int(profile["road_column"])
	for y in rows:
		for x in columns:
			var tile := TextureRect.new()
			var atlas := AtlasTexture.new()
			atlas.atlas = texture
			atlas.region = _terrain_region(x, road_column, tile_size)
			tile.texture = atlas
			tile.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			tile.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			tile.stretch_mode = TextureRect.STRETCH_SCALE
			tile.position = Vector2(x * tile_size, y * tile_size)
			tile.size = Vector2(tile_size, tile_size)
			var is_transition := x == road_column - 1 or x == road_column + 1
			tile.flip_h = not is_transition and posmod(x * 17 + y * 31 + seed, 2) == 0
			tile.flip_v = not is_transition and posmod(x * 11 + y * 23 + seed, 3) == 0
			var shade_step := float(posmod(x * 13 + y * 19 + seed, 5) - 2) * 0.018
			var tint := profile["tint"] as Color
			tile.modulate = Color(tint.r + shade_step, tint.g + shade_step, tint.b + shade_step)
			tile.set_meta("terrain_kind", "road" if x == road_column else "edge" if is_transition else "ground")
			tile.mouse_filter = Control.MOUSE_FILTER_IGNORE
			_terrain_layer.add_child(tile)


func _build_route_terrain(seed: int, profile: Dictionary, route_paths: Array) -> void:
	var kit := _template.get("landscape_kit", {}) as Dictionary
	if _template.has("continuous_landscape"):
		# Match the admitted Town material scale. The old32 kit remains a
		# compatibility consumer; whole scene paintings are not placed here.
		var shared_ground := SkeletonEncounterRoutePainter.new()
		shared_ground.name = "FlatRouteTerrain"
		shared_ground.configure_continuous(load(ROUTE_TERRAIN_TEXTURE_PATH) as Texture2D,
			_world_size, route_paths, seed)
		_terrain_layer.add_child(shared_ground)
		return
	var atlas_path := String(kit.get("dirt_atlas", ROUTE_TERRAIN_TEXTURE_PATH))
	if not ResourceLoader.exists(atlas_path, "Texture2D"):
		push_error("Qinghe Bamboo Pass flat Wang atlas could not be loaded")
		return
	var route_texture := load(atlas_path) as Texture2D
	var painter := SkeletonEncounterRoutePainter.new()
	painter.name = "FlatRouteTerrain"
	if not kit.is_empty():
		var field_path := String(kit["field_atlas"])
		var crop_path := String(kit["crop_overlay"])
		if not ResourceLoader.exists(field_path, "Texture2D") \
				or not ResourceLoader.exists(crop_path, "Texture2D"):
			painter.free()
			push_error("Qinghe compound field Wang atlas could not be loaded")
			return
		painter.configure_compound(route_texture, load(field_path) as Texture2D,
			_world_size, route_paths, kit["field_patches"] as Array,
			load(crop_path) as Texture2D, kit["crop_positions"] as Array)
	else:
		painter.configure(route_texture, _world_size, route_paths,
			profile["tint"] as Color, seed)
	_terrain_layer.add_child(painter)


func _point_on_route(point: Vector2, route_paths: Array) -> bool:
	return SkeletonEncounterRoutePainter.point_on_route(point, route_paths)


func _near_biome_route(point: Vector2, route_paths: Array, clearance: float) -> bool:
	return SkeletonEncounterRoutePainter.point_on_route(point, route_paths, clearance)


func _terrain_region(x: int, road_column: int, tile_size: int) -> Rect2:
	var atlas_position := Vector2(128, 128)
	if x == road_column - 1:
		atlas_position = Vector2(192, 256)
	elif x == road_column:
		atlas_position = Vector2(0, 320)
	elif x == road_column + 1:
		atlas_position = Vector2(64, 64)
	return Rect2(atlas_position, Vector2(tile_size, tile_size))


func _build_biome_props() -> void:
	var seed := int(_template["biome_seed"])
	var profile := BIOME_PROFILES[String(_template["biome_profile"])] as Dictionary
	var route_paths := _route_paths(profile)
	var placements: Array[Dictionary] = []
	for landmark_v in profile["landmarks"] as Array:
		if _template.has("local_locations"):
			continue
		var landmark := landmark_v as Array
		placements.append({"kind": String(landmark[0]), "position": Vector2(landmark[1], landmark[2])})
	var district_guard := Rect2(_district_origin - Vector2(120, 96), Vector2(928, 576))
	var activity_guards: Array[Vector2] = []
	for actor_v in _template["wilderness_actors"] as Array:
		activity_guards.append(_item_position(actor_v as Dictionary) + Vector2(16, 24))
	for action_v in _template["wilderness_actions"] as Array:
		activity_guards.append(_item_position(action_v as Dictionary))
	for action_v in _template["actions"] as Array:
		var action := action_v as Dictionary
		if String(action.get("area_id", "exterior")) == "exterior":
			activity_guards.append(_item_position(action))
	for interior_v in _interiors().values():
		var interior := interior_v as Dictionary
		activity_guards.append(_vector(interior["entrance"] as Array))
		activity_guards.append(_vector(interior["return_position"] as Array))
	var road_x := float(int(profile["road_column"]) * int(_template["terrain_tile_size"]))
	for index in 12:
		var band := index % 6
		var y := 54 + band * 54 if index < 6 else 770 + band * 52
		var offset := 250 + posmod(seed + index * 43, 150)
		var x := road_x - offset if index % 2 == 0 else road_x + offset - 120
		var position := Vector2(clampf(x, 20.0, _world_size.x - 210.0), float(y))
		var center := position + Vector2(90, 90)
		if not _in_authored_guard(center, district_guard) and not _near_any(center, activity_guards, 150.0) \
				and not _near_biome_route(center, route_paths, 112.0):
			placements.append({"kind": String(profile["grove_kind"]), "position": position})
	var density_scale := _world_size.x * _world_size.y / (2048.0 * 1152.0)
	for index in int(float(profile["grove_count"]) * density_scale):
		var x := 34 + posmod(seed * 7 + index * 337, maxi(1, int(_world_size.x) - 238))
		var y := 58 + posmod(seed * 11 + index * 193, maxi(1, int(_world_size.y) - 232))
		var position := Vector2(x, y)
		var center := position + Vector2(90, 90)
		if _in_authored_guard(center, district_guard) or abs(center.x - 1024.0) < 125.0 \
				or abs(center.y - 560.0) < 96.0 or _near_any(center, activity_guards, 150.0) \
				or _near_biome_route(center, route_paths, 112.0):
			continue
		placements.append({
			"kind": String(profile["grove_kind"]),
			"position": position,
		})
	placements.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return (a["position"] as Vector2).y < (b["position"] as Vector2).y)
	for index in placements.size():
		var placement := placements[index]
		var kind := String(placement["kind"])
		var path := String(BIOME_PROP_PATHS[kind])
		if not ResourceLoader.exists(path, "Texture2D"):
			continue
		var prop := TextureRect.new()
		prop.texture = load(path) as Texture2D
		prop.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		prop.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		prop.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		prop.position = placement["position"] as Vector2
		prop.size = (prop.texture as Texture2D).get_size()
		prop.flip_h = posmod(index + seed, 2) == 0
		prop.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_prop_layer.add_child(prop)
		prop.set_meta("feet_anchor", prop.size * Vector2(0.5, 0.85))
		_set_depth(prop, prop.position.y + prop.size.y * 0.85)
		_depth_props.append(prop)
		_add_prop_blocker(kind, prop.position, prop.size)


func _route_paths(profile: Dictionary) -> Array:
	var raw: Array = _template.get("route_paths", profile.get("route_paths", [])) as Array
	var paths: Array = []
	for path_v in raw:
		var path := path_v as Dictionary
		var points: Array[Vector2] = []
		for point_v in path["points"] as Array:
			points.append(point_v as Vector2 if point_v is Vector2 else _vector(point_v as Array))
		paths.append({"half_width": float(path["half_width"]), "points": points})
	return paths


func _in_authored_guard(point: Vector2, primary: Rect2) -> bool:
	if primary.has_point(point):
		return true
	for district_v in _template.get("extra_districts", []) as Array:
		var district := district_v as Dictionary
		if Rect2(_vector(district["origin"] as Array),
				_vector(district["size"] as Array)).grow(112.0).has_point(point):
			return true
	for prop_v in _template.get("region_props", []) as Array:
		var prop := prop_v as Dictionary
		if Rect2(_vector(prop["position"] as Array),
				_vector(prop["size"] as Array)).grow(72.0).has_point(point):
			return true
	return false


func _add_prop_blocker(kind: String, position: Vector2, prop_size: Vector2) -> void:
	var footprint := Rect2(position + Vector2(prop_size.x * 0.2, prop_size.y * 0.68),
		Vector2(prop_size.x * 0.6, prop_size.y * 0.25))
	if kind == "pond" or kind == "farm":
		footprint = Rect2(position + Vector2(prop_size.x * 0.08, prop_size.y * 0.3),
			Vector2(prop_size.x * 0.84, prop_size.y * 0.62))
	_blockers.append(footprint)


func _item_position(item: Dictionary) -> Vector2:
	return _space_position(item, _vector(item["position"] as Array))


func _space_position(item: Dictionary, position: Vector2) -> Vector2:
	# Interior positions are local to their room. Only exterior district items
	# inherit the native outdoor backdrop's origin, matching catalog validation.
	return position if String(item.get("area_id", "exterior")) != "exterior" \
		or String(item.get("space", "district")) == "region" else _district_origin + position


static func _near_any(point: Vector2, anchors: Array[Vector2], radius: float) -> bool:
	for anchor in anchors:
		if point.distance_to(anchor) < radius:
			return true
	return false


func _request_action(action_id: String) -> void:
	if _civil_time_held or _edge_input_held() or _keeper_inspecting():
		return
	var button := _action_button(action_id)
	if _overview or _overlay_open or button == null or button.disabled:
		_detail.text = "还够不到此处；沿道路靠近标记后再互动。"
		return
	encounter_action_requested.emit(action_id)


func _show_action(button: Button) -> void:
	var detail := "%s · %s" % [String(button.get_meta("label", "")), String(button.get_meta("detail", ""))]
	if button.disabled:
		if String(button.get_meta("kind", "")) == "scavenge" and not _scavenge_ready:
			detail += "  此地今日已搜过，或已经无物可取。"
		else:
			detail += "  靠近后可互动。"
	_detail.text = detail


func _sync_player() -> void:
	_player.position = _player_position
	_sync_player_visual()
	_set_depth(_player, _player_position.y + PLAYER_SIZE.y - 3.0)
	_update_camera()
	_update_location_heading()
	var player_rect := Rect2(_player_position, PLAYER_SIZE)
	for prop in _depth_props:
		var foot := prop.get_meta("feet_anchor", prop.size * Vector2(0.5, 0.85)) as Vector2
		var covered := Rect2(prop.position, prop.size).intersects(player_rect) \
			and _player_position.y + PLAYER_SIZE.y < prop.position.y + foot.y
		prop.modulate.a = 0.45 if covered and not _overview else 1.0
	_sync_keeper_model()
	_refresh_action_reach()
	_sync_outdoor_scene_model()




## Detached presentation source for this exact existing outdoor prop.
func keeper_hut_model_projection() -> Dictionary:
	return _keeper_prop_projection(KeeperModelView.SOURCE_TILE)


## The caller supplies one of the two exact authored source identities. This
## detached binding cannot enable the Eastern-only inspector on Bamboo Road.
func _keeper_prop_projection(expected_tile: String) -> Dictionary:
	var disabled := {"schema_version": 1, "enabled": false}
	if expected_tile not in [KeeperModelView.SOURCE_TILE, BambooRoadView.SOURCE_TILE] \
			or _local_area_id != "exterior" or _template.get("local_definition_id", "") != expected_tile:
		return disabled
	var props: Array = _template.get("region_props", [])
	if props.is_empty() or not props[0] is Dictionary:
		return disabled
	var prop := props[0] as Dictionary
	if prop.get("texture", "") != KeeperModelView.SOURCE_TEXTURE \
			or prop.get("position", []) != [384, 960] or prop.get("size", []) != [192, 176] \
			or prop.get("blockers", []) != [[18, 44, 156, 112]] \
			or not prop.has("feet_anchor"):
		return disabled
	var source_draw := Rect2(_vector(prop["position"] as Array), _vector(prop["size"] as Array))
	var source_base := _rect((prop["blockers"] as Array)[0] as Array)
	source_base.position += source_draw.position
	var source_depth := source_draw.position + _vector(prop["feet_anchor"] as Array)
	var rooms := _interiors()
	if not rooms.has("keeper_hut"):
		return disabled
	var room := rooms["keeper_hut"] as Dictionary
	if room.get("entrance", []) != [480, 1140] or room.get("return_position", []) != [468, 1168] \
			or source_depth != KeeperModelView.SOURCE_DEPTH:
		return disabled
	var source_door := _vector(room["entrance"] as Array)
	var source_return := _vector(room["return_position"] as Array)
	var anchors := {
		"SourcePropOrigin": source_draw.position,
		"SourceVisualNE": Vector2(source_draw.end.x, source_draw.position.y),
		"SourceVisualSE": source_draw.end,
		"SourceVisualSW": Vector2(source_draw.position.x, source_draw.end.y),
		"SourceBaseNW": source_base.position,
		"SourceBaseNE": Vector2(source_base.end.x, source_base.position.y),
		"SourceBaseSE": source_base.end,
		"SourceBaseSW": Vector2(source_base.position.x, source_base.end.y),
		"SourceBaseCenter": source_base.get_center(), "SourceDepthAnchor": source_depth,
		"SourceDoorHotspot": source_door, "SourceReturnPlayerOrigin": source_return,
	}
	return {"schema_version": 1, "enabled": true, "source_tile_id": String(_template["local_definition_id"]),
		"local_area_id": _local_area_id, "prop_index": 0, "source_draw_rect": source_draw,
		"source_collision_rect": source_base, "source_depth_anchor": source_depth,
		"source_door_hotspot": source_door, "source_return_player_origin": source_return,
		"source_anchors": anchors}


func keeper_hut_model_snapshot() -> Dictionary:
	if _outdoor_scene_active and _eastern_fields_context_allowed() and not _keeper_inspecting() and is_instance_valid(_outdoor_scene_view):
		var shared := _outdoor_scene_view.keeper_snapshot()
		shared["inspector_visible"] = false
		shared["source_eligible"] = bool(keeper_hut_model_projection().get("enabled", false))
		shared["inspection_available"] = _keeper_inspect_context_allowed()
		shared["fallback_visible"] = false
		shared["source_collision_rect"] = KeeperModelView.SOURCE_BASE_RECT
		shared["source_door_hotspot"] = KeeperModelView.SOURCE_DOOR
		shared["source_return_player_origin"] = KeeperModelView.SOURCE_RETURN
		shared["movement_rearm"] = _movement_rearm
		shared["last_retired_projection"] = _last_keeper_retirement.duplicate(true)
		return shared.duplicate(true)
	var result := _keeper_model_view.inspection_snapshot() if is_instance_valid(_keeper_model_view) \
		else {"schema_version": 1, "enabled": false, "model_loaded": false, "model_visible": false,
			"diagnostic": "", "mesh_count": 0, "triangle_count": 0, "source_anchor_count": 0,
			"visible_groups": [], "normal_visual_rect": Rect2(), "projected_anchors": {},
			"normal_registration": Transform2D.IDENTITY, "projection_mode": "registered_cardinal_2_5d",
			"inspecting": false, "camera_yaw": 0.0, "camera_zoom": 1.0, "occlusion_alpha": 1.0,
			"viewport_live": false, "viewport_instance_id": 0, "viewport_inside_tree": false,
			"viewport_update_mode": SubViewport.UPDATE_DISABLED}
	result["renderer_kind"] = "keeper_private_inspector" if _keeper_inspecting() else "keeper_private_fallback"
	result["inspector_visible"] = _keeper_inspecting()
	result["source_eligible"] = bool(keeper_hut_model_projection().get("enabled", false))
	result["inspection_available"] = _keeper_inspect_context_allowed()
	result["fallback_visible"] = is_instance_valid(_keeper_source_sprite) and _keeper_source_sprite.visible
	result["source_collision_rect"] = KeeperModelView.SOURCE_BASE_RECT
	result["source_door_hotspot"] = KeeperModelView.SOURCE_DOOR
	result["source_return_player_origin"] = KeeperModelView.SOURCE_RETURN
	result["movement_rearm"] = _movement_rearm
	result["last_retired_projection"] = _last_keeper_retirement.duplicate(true)
	return result.duplicate(true)


func _sync_keeper_model() -> void:
	if not is_instance_valid(_keeper_model_view):
		return
	if _outdoor_scene_active and _eastern_fields_context_allowed() and not _keeper_inspecting():
		_keeper_model_view.clear_projection()
		if is_instance_valid(_keeper_source_sprite): _keeper_source_sprite.hide()
		return
	if not is_inside_tree() or not is_visible_in_tree() or is_queued_for_deletion():
		_keeper_model_view.clear_projection()
		if is_instance_valid(_keeper_source_sprite):
			_keeper_source_sprite.show()
		return
	_keeper_model_view.present(keeper_hut_model_projection())
	var facts := _keeper_model_view.inspection_snapshot()
	var admitted := bool(facts["enabled"]) and bool(facts["model_loaded"])
	if is_instance_valid(_keeper_source_sprite):
		_keeper_source_sprite.visible = not admitted
	if _keeper_inspecting():
		if not admitted:
			_dismiss_keeper_inspector(true)
		else:
			_keeper_model_view.modulate.a = 1.0
	else:
		_set_depth(_keeper_model_view, KeeperModelView.SOURCE_DEPTH.y)
		_keeper_model_view.set_meta("feet_anchor", KeeperModelView.SOURCE_DEPTH - _keeper_model_view.position)


func _keeper_inspecting() -> bool:
	return is_instance_valid(_keeper_inspector) and _keeper_inspector.visible


func _keeper_inspect_context_allowed() -> bool:
	if not is_inside_tree() or not is_visible_in_tree() or is_queued_for_deletion() \
			or not _can_act or not _window_focused or _civil_time_held or _build_workspace_open \
			or _overlay_open or _overview or _edge_input_held() or not is_instance_valid(_keeper_model_view):
		return false
	var frame := keeper_hut_model_projection()
	var model := _outdoor_scene_view.keeper_snapshot() if _outdoor_scene_active and _eastern_fields_context_allowed() and is_instance_valid(_outdoor_scene_view) else _keeper_model_view.inspection_snapshot()
	if not frame.get("enabled", false) or not model.get("enabled", false) or not model.get("model_loaded", false):
		return false
	for door: Button in _door_buttons:
		if door.get_meta("local_door", "") == "keeper_hut":
			return _distance_to_button(door) <= INTERACTION_RADIUS
	return false


func _build_keeper_inspector() -> void:
	_keeper_inspector = Control.new()
	_keeper_inspector.name = "KeeperBuildingInspector"
	_keeper_inspector.mouse_filter = Control.MOUSE_FILTER_STOP
	_keeper_inspector.z_as_relative = false
	_keeper_inspector.z_index = 4000
	add_child(_keeper_inspector)
	_keeper_inspector.set_anchors_and_offsets_preset(Control.PRESET_TOP_LEFT)
	var background := ColorRect.new()
	background.color = Ui.INK
	background.mouse_filter = Control.MOUSE_FILTER_STOP
	_keeper_inspector.add_child(background)
	background.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var heading := Label.new()
	heading.text = "守路人小舍"
	heading.position = Vector2(16, 12)
	heading.add_theme_font_override("font", Ui.TITLE_FONT)
	heading.add_theme_font_size_override("font_size", Ui.HEADING_SIZE)
	heading.add_theme_color_override("font_color", Ui.TEXT)
	heading.z_as_relative = false
	heading.z_index = 4002
	_keeper_inspector.add_child(heading)
	var hint := Label.new()
	hint.name = "InspectionHint"
	hint.text = "← → 转向    ↑ ↓ 缩放"
	hint.add_theme_font_size_override("font_size", Ui.CAPTION_SIZE)
	hint.add_theme_color_override("font_color", Ui.MUTED)
	hint.z_as_relative = false
	hint.z_index = 4002
	_keeper_inspector.add_child(hint)
	_keeper_inspect_close = Button.new()
	_keeper_inspect_close.text = "返回 · B"
	_keeper_inspect_close.tooltip_text = "Q / Esc / B / A / R3"
	_keeper_inspect_close.z_as_relative = false
	_keeper_inspect_close.z_index = 4002
	_keeper_inspect_close.pressed.connect(_dismiss_keeper_inspector.bind(true))
	_keeper_inspector.add_child(_keeper_inspect_close)
	_keeper_inspector.hide()
	_layout_keeper_inspector()


func _layout_keeper_inspector() -> void:
	if not is_instance_valid(_keeper_inspector):
		return
	_keeper_inspector.size = size
	_keeper_inspect_close.position = Vector2(maxf(16, size.x - 100), 8)
	_keeper_inspect_close.size = Vector2(84, 30)
	var hint := _keeper_inspector.get_node("InspectionHint") as Label
	hint.position = Vector2(16, maxf(48, size.y - 32))
	if _keeper_inspecting() and is_instance_valid(_keeper_model_view):
		_keeper_model_view.size = (size - Vector2(32, 96)).max(Vector2(128, 128))


func _open_keeper_inspector() -> void:
	if not _keeper_inspect_context_allowed() or _keeper_inspecting():
		return
	_keeper_inspect_focus_return = get_viewport().gui_get_focus_owner()
	_clear_run_input()
	_stop_local_motion()
	_cancel_edge_arrival_continuation()
	_keeper_inspector.show()
	_keeper_model_view.reparent(_keeper_inspector, false)
	# Reparent exits/re-enters the tree: the view correctly retires its old
	# projection. Rebind only this owner's actual source before local orbit.
	_keeper_model_view.present(keeper_hut_model_projection())
	var rebound := _keeper_model_view.inspection_snapshot()
	if not rebound.get("enabled", false) or not rebound.get("model_loaded", false):
		_dismiss_keeper_inspector(true)
		return
	_keeper_model_view.z_as_relative = false
	_keeper_model_view.z_index = 4001
	_keeper_model_view.modulate.a = 1.0
	_keeper_model_view.set_inspecting(true)
	_keeper_inspect_close.grab_focus()
	_refresh_action_reach()
	_sync_outdoor_scene_model()


func _dismiss_keeper_inspector(restore_focus: bool) -> void:
	if not _keeper_inspecting():
		return
	if _keeper_inspect_close.is_inside_tree():
		_keeper_inspect_close.release_focus()
	_keeper_inspector.hide()
	if is_instance_valid(_keeper_model_view):
		if is_inside_tree() and _prop_layer.is_inside_tree() and _keeper_model_view.is_inside_tree():
			_keeper_model_view.reparent(_prop_layer, false)
			_keeper_model_view.present(keeper_hut_model_projection())
			_keeper_model_view.set_inspecting(false)
			_set_depth(_keeper_model_view, KeeperModelView.SOURCE_DEPTH.y)
			_keeper_model_view.set_meta("feet_anchor", KeeperModelView.SOURCE_DEPTH - _keeper_model_view.position)
		else:
			_keeper_model_view.clear_projection()
	_clear_run_input()
	_stop_local_motion()
	_movement_rearm = not _raw_movement_axis().is_zero_approx()
	if is_node_ready() and is_inside_tree():
		_sync_keeper_model()
		_refresh_action_reach()
	if restore_focus and is_instance_valid(_keeper_inspect_focus_return) \
			and _keeper_inspect_focus_return.is_visible_in_tree() \
			and _keeper_inspect_focus_return.focus_mode != Control.FOCUS_NONE:
		_keeper_inspect_focus_return.grab_focus()
	_keeper_inspect_focus_return = null
	_sync_outdoor_scene_model()


func _handle_keeper_inspection_input(event: InputEvent) -> bool:
	var toggle := event is InputEventKey and (event as InputEventKey).keycode == KEY_Q \
		or event is InputEventJoypadButton and (event as InputEventJoypadButton).button_index == JOY_BUTTON_RIGHT_STICK
	if not _keeper_inspecting():
		if toggle and event.is_pressed() and not event.is_echo() and _keeper_inspect_context_allowed():
			_open_keeper_inspector()
			get_viewport().set_input_as_handled()
			return true
		return false
	if event is InputEventMouse:
		# Let the modal GUI receive pointer events; stop field input here.
		return true
	get_viewport().set_input_as_handled()
	if not event.is_pressed() or event.is_echo():
		return true
	var close := toggle or event.is_action("ui_cancel") or event.is_action("ui_accept")
	var left := event.is_action("ui_left")
	var right := event.is_action("ui_right")
	var up := event.is_action("ui_up")
	var down := event.is_action("ui_down")
	if event is InputEventKey:
		var key := (event as InputEventKey).keycode
		close = close or key in [KEY_ESCAPE, KEY_E, KEY_ENTER]
	elif event is InputEventJoypadButton:
		var button := (event as InputEventJoypadButton).button_index
		close = close or button in [JOY_BUTTON_A, JOY_BUTTON_B]
		left = left or button == JOY_BUTTON_DPAD_LEFT
		right = right or button == JOY_BUTTON_DPAD_RIGHT
		up = up or button == JOY_BUTTON_DPAD_UP
		down = down or button == JOY_BUTTON_DPAD_DOWN
	if close:
		_dismiss_keeper_inspector(true)
	elif left or right or up or down:
		_keeper_model_view.adjust_inspection((float(right) - float(left)) * PI / 12.0,
			(float(up) - float(down)) * 0.1)
	return true


func _retire_keeper_model() -> void:
	if is_instance_valid(_keeper_model_view):
		_keeper_model_view.clear_projection()
		_last_keeper_retirement = _keeper_model_view.inspection_snapshot()
		_last_keeper_retirement["retired"] = true
		_keeper_model_view.queue_free()
	_keeper_model_view = null
	_keeper_source_sprite = null


func _exit_tree() -> void:
	_outdoor_scene_syncing = true
	# Children have already exited: retire render owners without restoring or
	# resynchronizing the GUI that is being dismantled.
	_retire_outdoor_scene_model(false)
	if is_instance_valid(_keeper_inspector): _keeper_inspector.hide()
	_retire_keeper_model()


func _add_motion_visual(body: TextureRect, atlas: Texture2D, feet: Vector2) -> TextureRect:
	var visual := TextureRect.new()
	visual.name = "MotionVisual"
	var frame := AtlasTexture.new()
	frame.atlas = atlas
	frame.region = Rect2(Vector2.ZERO, LocalActorMotion.CELL_SIZE)
	visual.texture = frame
	visual.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	visual.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	visual.stretch_mode = TextureRect.STRETCH_KEEP
	visual.mouse_filter = Control.MOUSE_FILTER_IGNORE
	visual.position = feet - LocalActorMotion.FEET_PIVOT
	visual.size = LocalActorMotion.CELL_SIZE
	body.texture = null
	body.add_child(visual)
	return visual


func _sync_player_visual() -> void:
	if is_instance_valid(_player_visual):
		var frame := _player_visual.texture as AtlasTexture
		frame.atlas = PLAYER_RUN_ATLAS if _player_motion.uses_run_art() else PLAYER_WALK_ATLAS
		frame.region = _player_motion.frame_region()


func _sync_motion_visual(actor: TextureRect) -> void:
	if actor.has_meta("motion_visual"):
		var visual := actor.get_meta("motion_visual") as TextureRect
		var motion := actor.get_meta("motion") as SkeletonLocalActorMotion
		(visual.texture as AtlasTexture).region = motion.frame_region()


func _clear_run_input() -> void:
	_run_keyboard_held = false
	_run_trigger_devices.clear()


func _run_requested() -> bool:
	return _can_act and not _overview and not _overlay_open and _window_focused and not _edge_input_held() \
		and not _keeper_inspecting() and (_run_keyboard_held or not _run_trigger_devices.is_empty())


func _stop_local_motion() -> void:
	_player_motion.stop()
	_sync_player_visual()
	for actor_v in _actors_by_name.values():
		var actor := actor_v as TextureRect
		(actor.get_meta("motion") as SkeletonLocalActorMotion).stop()
		_sync_motion_visual(actor)
	_sync_outdoor_scene_model()


func _update_camera() -> void:
	var view_size := size
	if view_size.x <= 0.0 or view_size.y <= 0.0:
		view_size = Vector2(640.0, 360.0)
	var scale_factor := 1.0
	var presentation_bounds := Rect2(Vector2.ZERO, _world_size)
	if _local_area_id != "exterior":
		var interior := _interiors()[_local_area_id] as Dictionary
		presentation_bounds = _rect(interior.get("presentation_bounds",
			[0, 0, _world_size.x, _world_size.y]) as Array)
	if _overview:
		scale_factor = minf((view_size.x - 24.0) / presentation_bounds.size.x,
			(view_size.y - 112.0) / presentation_bounds.size.y)
		_world_root.scale = Vector2.ONE * scale_factor
		_world_root.position = (Vector2((view_size.x - presentation_bounds.size.x * scale_factor) * 0.5,
			48.0 + (view_size.y - 108.0 - presentation_bounds.size.y * scale_factor) * 0.5) \
			- presentation_bounds.position * scale_factor).round()
		_camera_scroll = Vector2.ZERO
	else:
		scale_factor = OUTDOOR_SCENE_NORMAL_SCALE if _outdoor_scene_active else 1.0
		_world_root.scale = Vector2.ONE * scale_factor
	var center := _player_position + PLAYER_SIZE * 0.5
	var safe_size := Vector2(view_size.x, maxf(1.0, view_size.y - 96.0)) / (scale_factor if not _overview else 1.0)
	var max_offset := (_world_size - safe_size).max(Vector2.ZERO)
	var camera_anchor := _eastern_fields_camera_anchor() if _outdoor_scene_active and _eastern_fields_context_allowed() else CAMERA_ANCHOR
	var offset := (center - safe_size * camera_anchor).clamp(Vector2.ZERO, max_offset).round()
	if _local_area_id != "exterior":
		# Show the room's northern composition whenever the full player can
		# remain visible. Tall wall pixels may overhang the physical floor;
		# walking, collision and saved local coordinates still use _world_size.
		offset.y = clampf(maxf(presentation_bounds.position.y,
			_player_position.y + PLAYER_SIZE.y - safe_size.y + EDGE_MARGIN.y),
			presentation_bounds.position.y, max_offset.y)
		offset = offset.round()
	if not _overview:
		_camera_scroll = offset
		_world_root.position = Vector2(0, 42) - offset * scale_factor
	for label in _location_labels:
		label.visible = _overview or not _outdoor_scene_active
		label.scale = Vector2.ONE / scale_factor
		label.position = (label.get_meta("anchor") as Vector2) - Vector2(70, 22) / scale_factor
	if is_instance_valid(_overview_pin):
		_overview_pin.visible = _overview
		_overview_pin.position = center - Vector2(7, 10) / scale_factor
		_overview_pin.scale = Vector2.ONE / scale_factor
	_layout_outdoor_scene_hit_regions()


func _eastern_fields_camera_anchor() -> Vector2:
	# A front approach exposes the tall keeper roof. Away from that source pose,
	# retain balanced framing in every walking direction; no clock/input writer.
	var feet := _player_position + SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	var door := KeeperModelView.SOURCE_DOOR
	var distance_weight := clampf((360.0 - feet.distance_to(door)) / 200.0, 0.0, 1.0)
	var approach_weight := clampf((280.0 - absf(feet.x - door.x)) / 120.0, 0.0, 1.0)
	var front_weight := clampf((feet.y - 1040.0) / 80.0, 0.0, 1.0)
	return CAMERA_ANCHOR.lerp(EASTERN_FIELDS_KEEPER_CAMERA_ANCHOR, distance_weight * approach_weight * front_weight)


func _on_outdoor_scene_resized() -> void:
	if not is_node_ready() or not _outdoor_scene_active: return
	_update_camera()
	_sync_outdoor_scene_model()
	_refresh_action_reach()


func _update_location_heading() -> void:
	if _overview:
		_subtitle.text = "局部总览 · 已暂停"
		_subtitle.tooltip_text = "局部地图总览"
		return
	var location_name := "野外"
	if _local_area_id != "exterior":
		location_name = String((_interiors()[_local_area_id] as Dictionary)["display_name"])
	else:
		for location_v in _template.get("local_locations", []) as Array:
			var location := location_v as Dictionary
			if _rect(location["bounds"] as Array).has_point(_player_position + PLAYER_SIZE * 0.5):
				location_name = String(location["display_name"])
				break
	_subtitle.text = location_name
	_subtitle.tooltip_text = location_name
	if not _civil_clock.is_empty():
		_subtitle.text = _civil_clock + " · " + _subtitle.text


func _refresh_footer_secondary() -> void:
	# Lifecycle notifications can arrive before @onready bindings. These labels
	# share one local slot; a real receipt is never replaced by generic help.
	if not is_instance_valid(_controls_hint) or not is_instance_valid(_receipt):
		return
	var unobstructed := is_visible_in_tree() and not is_queued_for_deletion() \
		and _window_focused and not _civil_time_held and not _edge_input_held() \
		and not _build_workspace_open and not _overlay_open and not _overview and not _keeper_inspecting()
	_receipt.visible = unobstructed and not _receipt_text.is_empty()
	_controls_hint.visible = unobstructed and _can_act and _receipt_text.is_empty()
	_footer_secondary_rule.visible = _receipt.visible or _controls_hint.visible


func _refresh_action_reach() -> void:
	_refresh_hostile_awareness()
	for button in _interaction_buttons():
		var close := _distance_to_button(button) <= INTERACTION_RADIUS
		var spent := String(button.get_meta("kind", "")) == "scavenge" and not _scavenge_ready
		button.disabled = not _can_act or _edge_input_held() or _overview or _keeper_inspecting() or not close or spent
		button.modulate = Color.WHITE if close else Color(0.68, 0.68, 0.68, 0.72)
	var nearest := _nearest_interaction()
	_rt_readiness.disabled = _rt_readiness_action_id.is_empty() \
		or _overview or not interaction_available(_rt_readiness_action_id)
	_rt_readiness.visible = not _rt_readiness_action_id.is_empty() and _local_area_id == "exterior"
	_refresh_action_marker_visibility()
	if _edge_input_held():
		_detail.text = "正在穿过路口…" if not _edge_pending_id.is_empty() else ""
	elif _overview:
		_detail.text = "● 当前位置 · Tab / View / A / B 收起地图"
	elif not _hostile_warning.is_empty():
		_detail.text = _hostile_warning
	elif nearest != null and _distance_to_button(nearest) <= INTERACTION_RADIUS:
		if nearest.disabled:
			_show_action(nearest)
		else:
			_detail.text = "E / A · %s" % String(nearest.get_meta("label", ""))
			if _keeper_inspect_context_allowed():
				_detail.text += " · Q / R3 检视"
	elif not _edge_cue_text().is_empty():
		_detail.text = _edge_cue_text()
	else:
		_detail.text = "沿道路探索"
	_refresh_footer_secondary()


func _refresh_action_marker_visibility() -> void:
	var header := _subtitle.get_parent() as Control
	var footer := _detail.get_parent() as Control
	var top := header.position.y + header.size.y
	var safe_rect := Rect2(
		Vector2(_world_viewport.position.x, top),
		Vector2(_world_viewport.size.x, maxf(0.0, footer.position.y - top)))
	var player_center := _player_position + PLAYER_SIZE * 0.5
	var buttons := _interaction_buttons()
	var candidates: Array[Dictionary] = []
	for button in buttons:
		if _overview:
			continue
		var marker_rect := Rect2(button.position + _world_root.position + _world_viewport.position,
			button.size)
		if _outdoor_scene_active:
			var to_field := get_global_transform_with_canvas().affine_inverse() * button.get_global_transform_with_canvas()
			marker_rect = Rect2(to_field * Vector2.ZERO, (to_field * button.size) - (to_field * Vector2.ZERO))
		if not safe_rect.encloses(marker_rect):
			continue
		candidates.append({
			"button": button,
			"distance": player_center.distance_to(button.get_meta("world_position", Vector2.ZERO) as Vector2),
		})
	candidates.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return float(a["distance"]) < float(b["distance"]))
	var selected: Dictionary = {}
	for index in mini(MAX_VISIBLE_ACTION_MARKERS, candidates.size()):
		var candidate := candidates[index] as Dictionary
		selected[(candidate["button"] as Button).get_instance_id()] = true
	# Hiding a pressed Control cancels its GUI mouse capture. NPC motion refreshes
	# this selection every frame, so apply only the final changed visibility.
	for button in buttons:
		var should_show := selected.has(button.get_instance_id())
		if button.visible != should_show:
			button.visible = should_show


func _nearest_action() -> Button:
	var nearest: Button = null
	var nearest_distance := INF
	for button in _action_buttons:
		var distance := _distance_to_button(button)
		if distance < nearest_distance:
			nearest = button
			nearest_distance = distance
	return nearest


func _distance_to_button(button: Button) -> float:
	return (_player_position + PLAYER_SIZE * 0.5).distance_to(
		button.get_meta("world_position", Vector2.ZERO) as Vector2)


func _sync_bound_actions() -> void:
	for actor_v in _actors_by_name.values():
		var actor := actor_v as TextureRect
		_set_depth(actor, actor.position.y + actor.size.y * 0.85)
	for button in _action_buttons:
		var actor_name := String(button.get_meta("actor_name", ""))
		if actor_name.is_empty():
			continue
		var actor := _actors_by_name.get(actor_name, null) as TextureRect
		if actor == null:
			continue
		var position := actor.position + actor.size * Vector2(0.5, 0.72)
		button.set_meta("world_position", position)
		button.position = position - button.size * 0.5
	_layout_outdoor_scene_hit_regions()


func _refresh_hostile_awareness() -> void:
	_hostile_warning = ""
	var player_center := _player_position + PLAYER_SIZE * 0.5
	var nearest_distance := INF
	for actor_v in _actors_by_name.values():
		var actor := actor_v as TextureRect
		if String(actor.get_meta("role", "")) != "hostile":
			continue
		var distance := player_center.distance_to(actor.position + actor.size * 0.5)
		var aware := distance <= float(actor.get_meta("awareness", 0.0))
		actor.modulate = Color(1.0, 0.54, 0.42) if aware else Color(1.0, 0.82, 0.72)
		if aware and distance < nearest_distance:
			nearest_distance = distance
			_hostile_warning = "⚠ %s 察觉动静 · 靠近交战标记可先发制人" % String(actor.get_meta("actor_name", "敌人"))


func _action_button(action_id: String) -> Button:
	for button in _action_buttons:
		if String(button.get_meta("action_id", "")) == action_id:
			return button
	return null


func _position_is_walkable(position: Vector2) -> bool:
	if position.x < EDGE_MARGIN.x or position.y < EDGE_MARGIN.y \
			or position.x + PLAYER_SIZE.x > _world_size.x - EDGE_MARGIN.x \
			or position.y + PLAYER_SIZE.y > _world_size.y - EDGE_MARGIN.y:
		return false
	var foot := position + SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	var bounds := Rect2(EDGE_MARGIN, _world_size - EDGE_MARGIN * 2.0)
	if not bounds.has_point(foot):
		return false
	for blocker in _blockers:
		if blocker.has_point(foot):
			return false
	return true


static func _vector(value: Array) -> Vector2:
	return Vector2(float(value[0]), float(value[1]))


static func _action_glyph(kind: String) -> String:
	match kind:
		"battle": return "战"
		"boss": return "强"
		"scavenge": return "◆"
		_: return "◇"


## Concrete source-only geometry gates. A biome name cannot admit a model.
func _eastern_fields_context_allowed() -> bool:
	return _local_area_id == "exterior" and _template.get("local_definition_id", "") == EasternFieldsView.SOURCE_TILE \
		and EasternFieldsLayout.matches_template(_template)


func _bamboo_road_context_allowed() -> bool:
	return _local_area_id == "exterior" and _template.get("local_definition_id", "") == BambooRoadView.SOURCE_TILE \
		and BambooRoadLayout.matches_template(_template)


func _outdoor_scene_source_tile() -> String:
	if _eastern_fields_context_allowed(): return EasternFieldsView.SOURCE_TILE
	if _bamboo_road_context_allowed(): return BambooRoadView.SOURCE_TILE
	return ""


## Compatibility API remains an Eastern-only promise.
func eastern_fields_model_projection() -> Dictionary:
	if not _eastern_fields_context_allowed(): return {"schema_version": 1, "enabled": false}
	return outdoor_scene_model_projection()


func outdoor_scene_model_projection() -> Dictionary:
	var disabled := {"schema_version": 1, "enabled": false}
	var source_tile := _outdoor_scene_source_tile()
	if source_tile.is_empty() or not is_instance_valid(_outdoor_scene_view) \
			or _outdoor_scene_view.source_tile_id() != source_tile: return disabled
	if not is_inside_tree() or not is_visible_in_tree() or is_queued_for_deletion(): return disabled
	var actors: Array[Dictionary] = []
	actors.append(_outdoor_scene_actor_frame("player", _player, _player_motion, _player_visual,
		SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET, true))
	var names: Array = _actors_by_name.keys(); names.sort()
	for actor_name: String in names:
		var actor := _actors_by_name[actor_name] as TextureRect
		var visual := actor.get_meta("motion_visual") as TextureRect if actor.has_meta("motion_visual") else null
		actors.append(_outdoor_scene_actor_frame(actor_name, actor,
			actor.get_meta("motion") as SkeletonLocalActorMotion, visual,
			SkeletonEncounterTileCatalog.LOCAL_ACTOR_FOOT_OFFSET, false))
	var target_size := size.max(Vector2(128, 128))
	var display_scale := get_viewport().get_stretch_transform().get_scale().abs()
	var render_scale := maxf(1.0, maxf(display_scale.x, display_scale.y))
	var layout_key := "eastern_fields_layout" if source_tile == EasternFieldsView.SOURCE_TILE else "bamboo_road_layout"
	return {"schema_version": 1, "enabled": true, "source_tile_id": source_tile,
		"local_area_id": _local_area_id, "layout": _template[layout_key].duplicate(true),
		"keeper_binding": _keeper_prop_projection(source_tile),
		"source_to_view": _outdoor_scene_view.get_global_transform_with_canvas().affine_inverse() * _world_root.get_global_transform_with_canvas(),
		"view_rect": Rect2(Vector2.ZERO, target_size),
		"render_target_size": Vector2i(((target_size + Vector2(256, 256)) * render_scale).ceil()).clamp(Vector2i(128, 128), Vector2i(4096, 4096)),
		"overview": _overview, "suspended": _keeper_inspecting() or _civil_time_held or _build_workspace_open or _overlay_open or not _window_focused,
		"actors": actors}


func _outdoor_scene_actor_frame(id: String, body: TextureRect, motion: SkeletonLocalActorMotion,
		visual: TextureRect, foot_offset: Vector2, player: bool) -> Dictionary:
	var texture := body.texture
	var region := Rect2(Vector2.ZERO, texture.get_size()) if texture != null else Rect2()
	var native := body.size
	var pivot := foot_offset
	var art_mode := "static"
	if is_instance_valid(visual) and visual.texture is AtlasTexture:
		var atlas := visual.texture as AtlasTexture
		texture = atlas.atlas; region = atlas.region
		native = visual.size; pivot = foot_offset - visual.position
		art_mode = "run" if motion.uses_run_art() else "walk"
	else:
		# Match the legacy KEEP_ASPECT_CENTERED static canvas, not a guessed48px actor.
		var fit := minf(native.x / maxf(1, region.size.x), native.y / maxf(1, region.size.y))
		var fitted := region.size * fit
		pivot -= (native - fitted) * 0.5; native = fitted
	var pose := motion.snapshot()
	return {"id": id, "source_body_origin": body.position, "source_feet": body.position + foot_offset,
		"texture": texture, "region": region, "native_size": native, "feet_pivot": pivot,
		"tint": body.modulate, "facing_row": pose["facing_row"], "frame": pose["frame"],
		"frame_kind": pose["frame_kind"], "locomotion": pose["locomotion"], "art_mode": art_mode,
		"player": player, "visible": true}


func _sync_outdoor_scene_model() -> void:
	if _outdoor_scene_syncing or not is_node_ready(): return
	_outdoor_scene_syncing = true
	# Imported profile and source are immutable. Even a direct context swap must
	# retire the old viewport before a different source can create its own owner.
	if is_instance_valid(_outdoor_scene_view) and (_local_area_id != "exterior" \
			or _outdoor_scene_view.source_tile_id() != _template.get("local_definition_id", "")):
		_retire_outdoor_scene_model()
	var source_tile := _outdoor_scene_source_tile()
	if not source_tile.is_empty() and is_inside_tree() and is_visible_in_tree() and not is_queued_for_deletion():
		if not is_instance_valid(_outdoor_scene_view):
			if source_tile == EasternFieldsView.SOURCE_TILE:
				_outdoor_scene_view = EasternFieldsView.new()
				_outdoor_scene_view.name = "EasternFieldsSharedModel"
			else:
				_outdoor_scene_view = BambooRoadView.new()
				_outdoor_scene_view.name = "BambooRoadSharedModel"
			_outdoor_scene_view.z_as_relative = false; _outdoor_scene_view.z_index = -3800
			_world_viewport.add_child(_outdoor_scene_view)
		_outdoor_scene_view.size = size
		_outdoor_scene_view.present(outdoor_scene_model_projection())
		var facts := _outdoor_scene_view.presentation_snapshot()
		var admitted := bool(facts["enabled"]) and bool(facts["model_loaded"])
		var changed := admitted != _outdoor_scene_active
		_set_outdoor_scene_active(admitted)
		if changed:
			_update_camera()
			_outdoor_scene_view.present(outdoor_scene_model_projection())
			_refresh_action_reach()
		if admitted:
			_sync_keeper_model()
		elif _keeper_inspecting():
			_dismiss_keeper_inspector(true)
	else:
		if is_instance_valid(_outdoor_scene_view): _outdoor_scene_view.clear_projection()
		_set_outdoor_scene_active(false)
	_outdoor_scene_syncing = false


func _set_outdoor_scene_active(active: bool) -> void:
	if active == _outdoor_scene_active: return
	_outdoor_scene_active = active
	var layers: Array[CanvasItem] = [_terrain_layer, _backdrop, _prop_layer, _shade, _actor_layer, _player]
	if active:
		_outdoor_scene_legacy_visibility.clear()
		for layer: CanvasItem in layers:
			_outdoor_scene_legacy_visibility[layer.get_instance_id()] = layer.visible
			layer.hide()
	else:
		for layer: CanvasItem in layers:
			if _outdoor_scene_legacy_visibility.has(layer.get_instance_id()):
				layer.visible = _outdoor_scene_legacy_visibility[layer.get_instance_id()]
		_outdoor_scene_legacy_visibility.clear()
		for button: Button in _interaction_buttons():
			button.size = Vector2(24, 24)
			button.position = (button.get_meta("world_position", Vector2.ZERO) as Vector2) - Vector2(12, 12)
		if is_inside_tree() and is_node_ready():
			_update_camera()
			_sync_keeper_model()
			_refresh_action_reach()


func _layout_outdoor_scene_hit_regions() -> void:
	if not _outdoor_scene_active or not is_inside_tree(): return
	var field_to_canvas := get_global_transform_with_canvas()
	for button: Button in _interaction_buttons():
		var source := button.get_meta("world_position", Vector2.ZERO) as Vector2
		var canvas_center := _world_root.get_global_transform_with_canvas() * source
		var field_center := field_to_canvas.affine_inverse() * canvas_center
		var parent := button.get_parent() as CanvasItem
		var to_parent := parent.get_global_transform_with_canvas().affine_inverse() * field_to_canvas
		button.position = to_parent * (field_center - Vector2(12, 12))
		button.size = (to_parent * (field_center + Vector2(12, 12))) - button.position


func _disabled_outdoor_scene_snapshot() -> Dictionary:
	return {"schema_version": 1, "enabled": false, "model_loaded": false, "model_visible": false,
		"diagnostic": "", "viewport_live": false, "viewport_instance_id": 0,
		"viewport_inside_tree": false, "viewport_update_mode": SubViewport.UPDATE_DISABLED,
		"actors": [], "projected_anchors": {}}


func outdoor_scene_model_snapshot() -> Dictionary:
	var facts := _outdoor_scene_view.presentation_snapshot() if is_instance_valid(_outdoor_scene_view) else _disabled_outdoor_scene_snapshot()
	facts["source_eligible"] = not _outdoor_scene_source_tile().is_empty()
	facts["fallback_visible"] = not _outdoor_scene_active
	facts["last_retired_projection"] = _last_outdoor_scene_retirement.duplicate(true)
	return facts.duplicate(true)


func eastern_fields_model_snapshot() -> Dictionary:
	var eastern_owner := is_instance_valid(_outdoor_scene_view) and _outdoor_scene_view.source_tile_id() == EasternFieldsView.SOURCE_TILE
	var facts := _outdoor_scene_view.presentation_snapshot() if eastern_owner else _disabled_outdoor_scene_snapshot()
	facts["source_eligible"] = _eastern_fields_context_allowed()
	facts["fallback_visible"] = not (_outdoor_scene_active and eastern_owner)
	facts["last_retired_projection"] = _last_outdoor_scene_retirement.duplicate(true) \
		if _last_outdoor_scene_retirement.get("source_tile_id") == EasternFieldsView.SOURCE_TILE else {}
	return facts.duplicate(true)


func _retire_outdoor_scene_model(restore_fallback: bool = true) -> void:
	if restore_fallback:
		_set_outdoor_scene_active(false)
	else:
		_outdoor_scene_active = false
		_outdoor_scene_legacy_visibility.clear()
	if is_instance_valid(_outdoor_scene_view):
		_outdoor_scene_view.clear_projection()
		_last_outdoor_scene_retirement = _outdoor_scene_view.presentation_snapshot()
		_last_outdoor_scene_retirement["retired"] = true
		_outdoor_scene_view.queue_free()
	_outdoor_scene_view = null
