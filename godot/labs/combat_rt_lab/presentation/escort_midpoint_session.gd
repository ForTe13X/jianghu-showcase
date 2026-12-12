extends "res://labs/combat_rt_lab/presentation/escort_roles_session.gd"
## Midpoint follow-up: read-only current-cell and remaining-commitment projection.

const MidpointHud = preload("res://labs/combat_rt_lab/presentation/escort_midpoint_hud.gd")
var _cycle_press_consumed := false


func _input(event: InputEvent) -> void:
	if event.is_action_released("rt08_discard"):
		_cycle_press_consumed = false
	super._input(event)


func _physics_process(delta: float) -> void:
	if not Input.is_action_pressed("rt08_discard"):
		_cycle_press_consumed = false
	super._physics_process(delta)


func _action_just_pressed(action_name: String) -> bool:
	if action_name != "rt08_discard":
		return super._action_just_pressed(action_name)
	if not Input.is_action_pressed(action_name):
		_cycle_press_consumed = false
		return false
	if _cycle_press_consumed or not super._action_just_pressed(action_name):
		return false
	# A render/physics callback may advance several deterministic simulation ticks.
	# Selection has no recovery gate, so explicitly consume one physical press.
	_cycle_press_consumed = true
	return true


func _command(kind: String, payload: Dictionary) -> Dictionary:
	# The scoped controller skin changes Y from disposal to prepared selection.
	# Existing scenes keep their original discard binding and command versions.
	var selected_kind := "cycle_prepared" if kind == "discard_prepared" else kind
	var command := super._command(selected_kind, payload)
	if selected_kind == "cycle_prepared":
		command["schema_version"] = 3
	return command


func _read_player_commands() -> Array[Dictionary]:
	var commands := super._read_player_commands()
	var prepared: Array = state.get("actors", {}).get(_hero_id, {}).get("deck_state", {}).get("prepared", [])
	if prepared.size() < 2:
		commands = commands.filter(func(command: Dictionary) -> bool:
			return command["kind"] != "cycle_prepared")
	elif _action_just_pressed("rt08_discard"):
		# Inherited attack/play input yields to held guard. Selection is independent
		# of that defensive channel and must still work while LT is held.
		var has_guard := false
		for command: Dictionary in commands:
			has_guard = has_guard or command["kind"] == "guard"
		if has_guard:
			var cycle := _command("cycle_prepared", {"card_instance_id": String(prepared[0])})
			cycle["seq"] = int(commands.back()["seq"]) + 1
			commands.append(cycle)
	return commands


func _ready() -> void:
	super._ready()
	draft_panel.call("set_technique_icons_enabled", true)
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = MidpointHud.new()
	room_hud.name = "MidpointHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_refresh()


func _project_walk_context(display_state: Dictionary) -> Dictionary:
	var context := super._project_walk_context(display_state)
	var policy := String(display_state.get("board", {}).get("movement_commit_policy", ""))
	if policy not in ["midpoint_v1", "end_step"]:
		return context
	context["fixture_label"] = "换步避弩"
	var hero: Dictionary = display_state.get("actors", {}).get(_hero_id, {})
	var tick := int(display_state.get("spatial_tick", 0))
	if bool(hero.get("is_moving", false)):
		context["remaining"] = maxi(0, int(hero.get("move_finish_tick", tick)) - tick)
		var commit_tick := int(hero.get("move_commit_tick", tick)) if policy == "midpoint_v1" \
			else int(hero.get("move_finish_tick", tick))
		context["commit_remaining"] = maxi(0, commit_tick - tick)
		context["move_committed"] = bool(hero.get("move_committed", false))
		context["current_cell"] = [int(hero.get("cell_x", -1)), int(hero.get("cell_y", -1))]
	return context
