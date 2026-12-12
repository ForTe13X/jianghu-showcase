class_name SkeletonBambooMovementPreview
extends Node2D
## Isolated preview by default; Main can mount the same scene with an explicit live context.

const PLAYER_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/player_actor.tscn")
const CAMERA_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/camera_rig.tscn")
const INTERACTION_CONTROLLER_SCRIPT := preload("res://labs/skeleton_lab/screens/encounter/components/interaction_controller.gd")
const CLIFF_MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/cliff_approach.tscn")
const TEMPLE_MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/ruined_temple_region_v1.tscn")
const ESCORT_MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/escort_yard.tscn")
const BANDIT_MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bandit_camp.tscn")
const MASS_GRAVE_MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/mass_grave.tscn")

var _map: Node2D
@onready var _status: Label = %Status
@onready var _journal: ColorRect = %Journal
@onready var _journal_text: Label = %JournalText
@onready var _title: Label = %Title
@onready var _receipt: Label = %Receipt
@onready var _receipt_panel: Panel = %ReceiptPanel
@onready var _exit: Button = %Exit

var _player: Node
var _camera: Node2D
var _journal_open := false
var _receipt_pending := false
var _interaction_controller: SkeletonInteractionController
var _context: Dictionary = {}
var _template: Dictionary = {}
var _native_runtime := false
var _can_act := true
var _scavenge_ready := true

signal encounter_action_requested(action_id: String)
signal encounter_exit_requested

func enter(context: Dictionary) -> void:
	_context = context.duplicate(true)
	_native_runtime = bool(_context.get("native_encounter_view", false))
	var template_v: Variant = _context.get("template", {})
	_template = (template_v as Dictionary).duplicate(true) if template_v is Dictionary else {}
	_can_act = bool(_context.get("can_act", false)) if _native_runtime else true
	_scavenge_ready = bool(_context.get("scavenge_ready", false)) if _native_runtime else true

func _ready() -> void:
	if _native_runtime and String(_template.get("biome_profile", "")) == "cliff_approach":
		var bamboo_map := get_node_or_null("BambooPass")
		if bamboo_map != null:
			remove_child(bamboo_map)
			bamboo_map.queue_free()
		_map = _native_map_scene(CLIFF_MAP_SCENE).instantiate() as Node2D
		_map.name = "CliffApproach"
		add_child(_map)
	elif _native_runtime and String(_template.get("biome_profile", "")) == "temple_wood":
		var bamboo_map := get_node_or_null("BambooPass")
		if bamboo_map != null:
			remove_child(bamboo_map)
			bamboo_map.queue_free()
		_map = _native_map_scene(TEMPLE_MAP_SCENE).instantiate() as Node2D
		_map.name = "RuinedTemple"
		add_child(_map)
	elif _native_runtime and String(_template.get("biome_profile", "")) == "escort_farmland":
		var bamboo_map := get_node_or_null("BambooPass")
		if bamboo_map != null:
			remove_child(bamboo_map)
			bamboo_map.queue_free()
		_map = _native_map_scene(ESCORT_MAP_SCENE).instantiate() as Node2D
		_map.name = "EscortYard"
		add_child(_map)
	elif _native_runtime and String(_template.get("biome_profile", "")) == "bandit_foothill":
		var bamboo_map := get_node_or_null("BambooPass")
		if bamboo_map != null:
			remove_child(bamboo_map)
			bamboo_map.queue_free()
		_map = _native_map_scene(BANDIT_MAP_SCENE).instantiate() as Node2D
		_map.name = "BanditCamp"
		add_child(_map)
	elif _native_runtime and String(_template.get("biome_profile", "")) == "burial_wetland":
		var bamboo_map := get_node_or_null("BambooPass")
		if bamboo_map != null:
			remove_child(bamboo_map)
			bamboo_map.queue_free()
		_map = _native_map_scene(MASS_GRAVE_MAP_SCENE).instantiate() as Node2D
		_map.name = "MassGrave"
		add_child(_map)
	elif _native_runtime and String(_template.get("biome_profile", "")) == "bamboo_pass" \
			and _context.get("native_map_scene_override", null) is PackedScene:
		var bamboo_map := get_node_or_null("BambooPass")
		remove_child(bamboo_map)
		bamboo_map.queue_free()
		_map = (_context["native_map_scene_override"] as PackedScene).instantiate() as Node2D
		_map.name = "BambooPass"
		add_child(_map)
	else:
		_map = $BambooPass
	_player = _map.get_node_or_null("Props/PlayerActor") as SkeletonPlayerActor
	if _player == null:
		_player = PLAYER_SCENE.instantiate() as SkeletonPlayerActor
		_player.name = "PlayerActor"
		_map.get_node("Props").add_child(_player)
	var spawn := _map.get_node("Spawn") as Marker2D
	_player.call("set_spawn_or_restore_position", spawn.global_position)
	if _native_runtime:
		var requested_v: Variant = _context.get("player_position", null)
		if requested_v is Array and (requested_v as Array).size() == 2:
			var legacy: Array = requested_v as Array
			var legacy_position := Vector2(float(legacy[0]), float(legacy[1]))
			_player.call("set_spawn_or_restore_position", legacy_position + Vector2(12, 33))
		_player.set("input_enabled", _can_act)
	_player.connect("interaction_requested", _on_interaction_requested)
	_interaction_controller = INTERACTION_CONTROLLER_SCRIPT.new()
	_interaction_controller.name = "InteractionController"
	add_child(_interaction_controller)
	var anchors: Array[SkeletonInteractionAnchor] = []
	for child in _map.get_node("ActionAnchors").get_children():
		anchors.append(child as SkeletonInteractionAnchor)
	var actors: Array[SkeletonPatrolActor] = []
	for child in _map.get_node("Props").get_children():
		if child is SkeletonPatrolActor:
			actors.append(child)
	_interaction_controller.configure(_player.get_node("InteractionOrigin"), anchors, actors)
	if _native_runtime:
		for anchor in anchors:
			anchor.interaction_enabled = _can_act and (anchor.action_kind != "scavenge" or _scavenge_ready)
	_interaction_controller.target_changed.connect(_on_target_changed)
	_interaction_controller.interaction_requested.connect(_on_anchor_requested)
	_camera = CAMERA_SCENE.instantiate()
	_camera.set("target_path", NodePath(""))
	add_child(_camera)
	_camera.call("set_target", _player)
	_journal.visible = false
	_update_status()
	if _native_runtime:
		_title.text = "%s · 现场行迹" % String(_template.get("display_name", " encounter ")).strip_edges()
		var receipt := String(_context.get("receipt", ""))
		if not receipt.is_empty():
			_receipt.text = receipt
			_receipt.visible = true
			_receipt_panel.visible = true
		_exit.pressed.connect(func() -> void: encounter_exit_requested.emit())
	else:
		_title.text = "竹林古道 · 原生角色验证"
		_exit.visible = false
	if not _native_runtime and OS.has_feature("movie"):
		call_deferred("_run_movie_tour")


func _native_map_scene(default_scene: PackedScene) -> PackedScene:
	var candidate: Variant = _context.get("native_map_scene_override", null)
	return candidate as PackedScene if candidate is PackedScene else default_scene

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo \
			and event.keycode == KEY_TAB:
		_journal_open = not _journal_open
		_journal.visible = _journal_open
		_player.call("set_modal_open", _journal_open)
		get_viewport().set_input_as_handled()
		_update_status()
	elif _journal_open:
		get_viewport().set_input_as_handled()
	elif _native_runtime and event is InputEventMouseButton and event.pressed \
			and event.button_index == MOUSE_BUTTON_LEFT:
		if _interaction_controller.request_pointer_position(get_global_mouse_position()):
			get_viewport().set_input_as_handled()

func _on_interaction_requested() -> void:
	if _receipt_pending or _journal_open:
		return
	if _interaction_controller.request_interaction():
		return
	if not _native_runtime:
		_status.text = "附近没有可互动的标记 · 靠近路标再按 E"

func _on_anchor_requested(anchor: SkeletonInteractionAnchor) -> void:
	if _receipt_pending or _journal_open:
		return
	if _native_runtime:
		if interaction_available(anchor.action_id):
			encounter_action_requested.emit(anchor.action_id)
		return
	_receipt_pending = true
	_player.call("set_request_pending", true)
	_status.text = "预览互动：%s · 世界状态未更改" % anchor.action_label
	await get_tree().create_timer(0.45).timeout
	_receipt_pending = false
	_player.call("set_request_pending", false)
	_update_status()

func _on_target_changed(_anchor: SkeletonInteractionAnchor) -> void:
	_update_status()

func _update_status() -> void:
	if _journal_open:
		_journal_text.text = "行旅札记\n\n此面板暂停世界输入。\n再次按 Tab 返回。"
		_status.text = "记事簿打开 · 世界输入已暂停"
		return
	var anchor := _interaction_controller.nearest_target() if is_instance_valid(_interaction_controller) else null
	if anchor != null:
		_status.text = "E · %s" % anchor.action_label
	else:
		_status.text = "WASD / 方向键移动 · E 互动 · Tab 记事簿" if _can_act else "当前无法行动 · Tab 记事簿"

func encounter_template() -> Dictionary:
	return _template.duplicate(true)

func player_position() -> Vector2:
	return _player.call("get_legacy_top_left_position") if is_instance_valid(_player) else Vector2.INF

func camera_offset() -> Vector2:
	return -_camera.global_position if is_instance_valid(_camera) else Vector2.ZERO

func interaction_available(action_id: String) -> bool:
	if not _native_runtime or not _can_act or _journal_open or _receipt_pending:
		return false
	var anchor := _map.get_node_or_null("ActionAnchors/" + action_id) as SkeletonInteractionAnchor
	return is_instance_valid(anchor) and anchor.interaction_enabled \
		and _interaction_controller.nearest_target() == anchor

func actor_position(actor_name: String) -> Vector2:
	for child in _map.get_node("Props").get_children():
		if child is SkeletonPatrolActor and child.actor_name == actor_name:
			return child.position - Vector2(16, 35)
	return Vector2.INF

func hostile_warning() -> String:
	if not is_instance_valid(_player):
		return ""
	var origin: Vector2 = _player.call("get_interaction_origin")
	var nearest: SkeletonPatrolActor
	var best := INF
	for child in _map.get_node("Props").get_children():
		if child is not SkeletonPatrolActor or child.role != "hostile":
			continue
		var distance := origin.distance_to(child.global_position)
		child.set_alerted(distance <= child.awareness_radius)
		if distance <= child.awareness_radius and distance < best:
			nearest = child
			best = distance
	return "⚠ %s 察觉动静 · 靠近交战标记可先发制人" % nearest.actor_name if nearest != null else ""

func biome_profile() -> String:
	return String(_template.get("biome_profile", ""))

func layered_region_report() -> Dictionary:
	var objects := 0
	for child in _map.get_node("Props").get_children():
		if child is SkeletonWorldProp and child.texture != null \
				and child.texture.resource_path.contains("/bamboo_pass_v1/"):
			objects += 1
	return {"objects": objects} if objects > 0 else {}

func advance_actors(seconds: float) -> bool:
	if not is_finite(seconds) or seconds <= 0.0 or seconds > 60.0:
		return false
	var moved := false
	for child in _map.get_node("Props").get_children():
		if child is SkeletonPatrolActor and child.patrol_speed > 0.0:
			child._process(seconds)
			moved = true
	return moved

func try_move(displacement: Vector2) -> bool:
	if not is_instance_valid(_player) or not _can_act or not displacement.is_finite() \
			or displacement.is_zero_approx():
		return false
	var body := _player as CharacterBody2D
	var steps := maxi(1, int(ceil(displacement.length() / 4.0)))
	var step := displacement / float(steps)
	var moved := false
	for _index in steps:
		if body.move_and_collide(step, true) != null:
			break
		body.global_position += step
		moved = true
	if moved:
		_camera.call("sync_now")
		_update_status()
	return moved

func _run_movie_tour() -> void:
	await _movie_wait(0.7)
	await _movie_move("move_up", 0.45)
	await _movie_move("move_left", 0.45)
	await _movie_wait(0.3)
	var interact := InputEventAction.new()
	interact.action = "interact"
	interact.pressed = true
	_player.call("_unhandled_input", interact)
	await _movie_wait(0.12)
	interact.pressed = false
	_player.call("_unhandled_input", interact)
	await _movie_wait(0.65)
	await _movie_move("move_down", 0.8)
	await _movie_move("move_right", 1.4)
	await _movie_move("move_down", 1.0)
	get_tree().quit()

func _movie_move(action: String, seconds: float) -> void:
	Input.action_press(action)
	await _movie_wait(seconds)
	Input.action_release(action)

func _movie_wait(seconds: float) -> void:
	await get_tree().create_timer(seconds).timeout
