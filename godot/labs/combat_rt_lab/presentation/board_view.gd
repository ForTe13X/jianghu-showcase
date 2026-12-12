class_name RtBoardView
extends PanelContainer
## Schematic board; optional picking changes local intent, never combat authority.

signal order_cell_clicked(cell: Vector2i)
signal order_actor_clicked(actor_id: String)
signal combat_target_actor_clicked(actor_id: String)
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const ProjectileRecord = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")

@onready var board_title: Label = %BoardTitle
@onready var board_subtitle: Label = %BoardSubtitle
@onready var canvas: RtBoardCanvas = %BoardCanvas

@export var qinghe_c01_environment_art := false
@export var d01_mass_grave_wide_art_preview := false
@export var d01_mass_grave_surround_art_preview := false
@export var group_enemy_windup_lanes := false
@export var group_tactical_readout := false
@export var compact_group_art := false


func _ready() -> void:
	canvas.order_cell_clicked.connect(func(cell: Vector2i) -> void:
		order_cell_clicked.emit(cell))
	canvas.order_actor_clicked.connect(func(actor_id: String) -> void:
		order_actor_clicked.emit(actor_id))
	canvas.combat_target_actor_clicked.connect(func(actor_id: String) -> void:
		combat_target_actor_clicked.emit(actor_id))


func set_order_cell_selection(enabled: bool, cell: Vector2i) -> void:
	var filter := Control.MOUSE_FILTER_STOP if enabled or canvas.order_actor_selection_enabled \
		or canvas.combat_target_selection_enabled \
		else Control.MOUSE_FILTER_IGNORE
	if canvas.order_cell_selection_enabled == enabled and canvas.order_cell_preview == cell \
			and canvas.mouse_filter == filter:
		return
	canvas.order_cell_selection_enabled = enabled
	canvas.order_cell_preview = cell
	canvas.mouse_filter = filter
	canvas.queue_redraw()


func set_order_actor_selection(enabled: bool, actor_id: String) -> void:
	var filter := Control.MOUSE_FILTER_STOP if enabled or canvas.order_cell_selection_enabled \
		or canvas.combat_target_selection_enabled \
		else Control.MOUSE_FILTER_IGNORE
	if canvas.order_actor_selection_enabled == enabled \
			and canvas.order_actor_preview_id == actor_id and canvas.mouse_filter == filter:
		return
	canvas.order_actor_selection_enabled = enabled
	canvas.order_actor_preview_id = actor_id
	canvas.mouse_filter = filter
	canvas.queue_redraw()


func set_combat_target_selection(enabled: bool) -> void:
	var filter := Control.MOUSE_FILTER_STOP if enabled or canvas.order_cell_selection_enabled \
		or canvas.order_actor_selection_enabled else Control.MOUSE_FILTER_IGNORE
	if canvas.combat_target_selection_enabled == enabled and canvas.mouse_filter == filter:
		return
	canvas.combat_target_selection_enabled = enabled
	canvas.mouse_filter = filter
	canvas.queue_redraw()


func set_group_readout_suspended(suspended: bool) -> void:
	if canvas.group_readout_suspended == suspended: return
	canvas.group_readout_suspended = suspended
	canvas.queue_redraw()


func present_scenario(scenario_facts: Dictionary) -> void:
	set_order_cell_selection(false, Vector2i(-1, -1))
	set_order_actor_selection(false, "")
	set_combat_target_selection(false)
	board_title.text = "战盘 / LIVE BOARD"
	canvas.qinghe_c01_environment_art = qinghe_c01_environment_art \
		and String(scenario_facts.get("id", "")) in [
			"rt.scenario.rt10_2v3", "rt.scenario.c02_initial_auto"]
	canvas.d01_mass_grave_wide_art_preview = d01_mass_grave_wide_art_preview \
		and String(scenario_facts.get("id", "")) \
			== "rt.scenario.d01_mass_grave_wide_12x8_trial_v1"
	canvas.d01_mass_grave_surround_art_preview = d01_mass_grave_surround_art_preview \
		and String(scenario_facts.get("id", "")) \
			== "rt.scenario.d01_mass_grave_surround_3x6_trial_v1"
	canvas.group_enemy_windup_lanes = group_enemy_windup_lanes \
		and String(scenario_facts.get("id", "")) == "rt.scenario.c02_initial_auto"
	canvas.group_readout_active = false
	canvas.compact_group_art = compact_group_art \
		and String(scenario_facts.get("id", "")) == "rt.scenario.c02_initial_auto"
	canvas.present_board(scenario_facts)
	_set_board_subtitle(String(scenario_facts.get("id", "—")),
		int(scenario_facts.get("width", 0)), int(scenario_facts.get("height", 0)),
		String(scenario_facts.get("objective", "—")))


func present_battle(state: Dictionary, selected_target_id: String = "",
		actor_marks: Dictionary = {}, wall_impacts: Array[Dictionary] = [],
		actor_display_names: Dictionary = {}, player_actor_id: String = "") -> void:
	var board: Dictionary = state["board"]
	canvas.compact_group_art = compact_group_art \
		and String(state.get("scenario_id", "")) == "rt.scenario.c02_initial_auto"
	var lightness_enabled := String(board.get("lightness", {}).get("policy", "")) == "authored_link_v1"
	var terminal := not String(state.get("terminal_result", "")).is_empty()
	_project_group_readout(state, selected_target_id, actor_display_names,
		player_actor_id, terminal)
	var actor_facts: Array[Dictionary] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id in actor_ids:
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor.get("is_escaped", false)):
			continue
		var facing_x: int = int(actor.get("facing_x", 0))
		var facing_y: int = int(actor.get("facing_y", 0))
		var move_x: int = int(actor.get("move_to_x", 0)) - int(actor.get("move_from_x", 0))
		var move_y: int = int(actor.get("move_to_y", 0)) - int(actor.get("move_from_y", 0))
		if (move_x != 0 or move_y != 0) and (bool(actor.get("is_moving", false)) \
				or int(actor.get("move_start_tick", -1)) > int(actor.get("action_start_tick", -1))):
			facing_x = signi(move_x)
			facing_y = signi(move_y)
		var card_instance_id := String(actor.get("action_card_instance_id", ""))
		var deck_state: Dictionary = actor.get("deck_state", {})
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var action_skill_id := String(skill_by_instance.get(card_instance_id, ""))
		var skill_definitions: Dictionary = state.get("skills", {})
		var action_skill: Dictionary = skill_definitions.get(action_skill_id, {})
		var action_skill_name := String(action_skill.get("display_name", "")).strip_edges()
		actor_facts.append({"unit_id": String(actor_id), "side": String(actor["side"]),
			"label": String(actor_marks.get(String(actor_id), "")),
			"action_phase": "" if terminal else String(actor.get("action_phase", "idle")),
			"action_skill_id": action_skill_id,
			"action_skill_name": action_skill_name,
			# Read the locked action fields, not a later skill lookup or target position.
			"action_shape": String(actor.get("action_shape", "")),
			"action_range_cells": int(actor.get("action_range", 0)),
			"action_facing_x": int(actor.get("action_facing_x", 0)),
			"action_facing_y": int(actor.get("action_facing_y", 0)),
			"action_start_tick": int(actor.get("action_start_tick", -1)),
			"action_windup_ticks": int(actor.get("action_windup_ticks", 0)),
			"action_active_ticks": int(actor.get("action_active_ticks", 0)),
			"action_recovery_ticks": int(actor.get("action_recovery_ticks", 0)),
			"is_downed": bool(actor.get("is_downed", false)),
			"root_until_tick": int(actor.get("root_until_tick", 0)),
			"action_delay_until_tick": int(actor.get("action_delay_until_tick", 0)),
			"hp": int(actor.get("stats", {}).get("hp", 0)),
			"hp_max": int(actor.get("stats", {}).get("hp_max", 1)),
			"is_moving": bool(actor.get("is_moving", false)),
			"move_start_tick": int(actor.get("move_start_tick", -1)),
			"move_finish_tick": int(actor.get("move_finish_tick", -1)),
			"move_from": [int(actor.get("move_from_x", -1)),
				int(actor.get("move_from_y", -1))],
			"move_to": [int(actor.get("move_to_x", -1)),
				int(actor.get("move_to_y", -1))],
			"facing_x": facing_x, "facing_y": facing_y,
			"cell": [int(actor["cell_x"]), int(actor["cell_y"])]})
		if String(board.get("movement_commit_policy", "")) == "midpoint_v1":
			var commit_fact: Dictionary = actor_facts.back()
			# Optional opt-in metadata never appears on old room projections.
			if actor.has("move_commit_tick"):
				commit_fact["move_commit_tick"] = int(actor["move_commit_tick"])
			if actor.has("move_committed"):
				commit_fact["move_committed"] = bool(actor["move_committed"])
		if actor.has("action_support_kind"):
			var support_fact: Dictionary = actor_facts.back()
			for field: String in ["action_support_kind", "action_support_amount", "action_emitted", "shield"]:
				support_fact[field] = actor[field]
		if Spatial.is_enabled(board):
			var fact: Dictionary = actor_facts.back()
			fact["action_step_contact"] = bool(actor.get("action_step_contact", false))
			fact["action_aim_z"] = int(actor.get("action_aim_z", 0))
			fact["action_aim_distance"] = int(actor.get("action_aim_distance", 0))
			fact["height_z"] = Spatial.height_z(board, fact["cell"])
	var projectile_facts: Array[Dictionary] = []
	for encoded in state.get("projectiles", []):
		if Spatial.is_enabled(board):
			var shot := ProjectileRecord.decode(String(encoded), true, lightness_enabled)
			if shot.is_empty():
				continue
			projectile_facts.append({"cell": [shot["x"], shot["y"]], "owner_id": shot["owner_id"],
				"side": shot["owner_side"], "facing_x": shot["dx"], "facing_y": shot["dy"],
				"next_tick": shot["next_tick"], "ticks_per_cell": shot["ticks_per_cell"],
				"z0": shot["z0"], "dz": shot["dz"], "aim_distance": shot["aim_distance"],
				"travelled": shot["travelled"]})
			if lightness_enabled:
				var fact: Dictionary = projectile_facts.back()
				fact["lightness_line"] = true
				fact["aim_distance_fp"] = int(shot["aim_distance_fp"])
				fact["projectile_id"] = String(shot["projectile_id"])
				fact["remaining"] = int(shot["remaining"])
			continue
		var fields: PackedStringArray = String(encoded).split("|", false)
		# Versioned control, channel, accuracy, and element fields append after spatial data.
		if fields.size() < 13 or fields.size() > 19:
			continue
		projectile_facts.append({"cell": [int(fields[3]), int(fields[4])],
			"owner_id": String(fields[1]), "side": String(fields[2]),
			"facing_x": int(fields[5]), "facing_y": int(fields[6]),
			"next_tick": int(fields[7]), "ticks_per_cell": int(fields[10])})
	canvas.present_battle(int(board["width"]), int(board["height"]), board["terrain"],
		actor_facts, selected_target_id, projectile_facts, wall_impacts,
		int(state.get("combat_tick", 0)), String(state.get("objective", "")),
		board.get("tile_metadata", {}))
	_set_board_subtitle(String(state.get("scenario_id", "—")), int(board["width"]),
		int(board["height"]), String(state.get("objective", "—")))


func _set_board_subtitle(scenario_id: String, width: int, height: int,
		objective: String) -> void:
	var description := "%s     %d × %d CELLS     OBJECTIVE: %s" % [
		scenario_id, width, height, objective.to_upper()]
	if not canvas.path_cost_facts.is_empty():
		var costs: Array[int] = []
		for fact: Dictionary in canvas.path_cost_facts:
			var cost := int(fact["cost"])
			if not costs.has(cost):
				costs.append(cost)
		costs.sort()
		var labels: Array[String] = []
		for cost in costs:
			labels.append("C%d" % cost)
		description = "%d × %d CELLS     %s     AMBER %s = PATH COST" % [
			width, height, objective.to_upper(), "/".join(labels)]
	board_subtitle.tooltip_text = scenario_id
	if board_subtitle.text != description:
		board_subtitle.text = description


func _project_group_readout(state: Dictionary, selected_target_id: String,
		actor_display_names: Dictionary, player_actor_id: String, terminal: bool) -> void:
	canvas.group_readout_active = group_tactical_readout \
		and String(state.get("phase", "")) == "action" and not terminal
	canvas.group_target_text = ""
	canvas.group_companion_text = ""
	canvas.group_next_card_text = ""
	canvas.group_compact_order_text = ""
	if not canvas.group_readout_active:
		return
	var actors: Dictionary = state.get("actors", {})
	if actors.has(selected_target_id):
		var target: Dictionary = actors[selected_target_id]
		canvas.group_target_text = "%s  %d HP" % [
			_actor_name(selected_target_id, actor_display_names),
			int(target.get("stats", {}).get("hp", 0))]
	else:
		canvas.group_target_text = "无目标"
	var ally_ids: Array = actors.keys()
	ally_ids.sort()
	for ally_id_value in ally_ids:
		var ally_id := String(ally_id_value)
		if ally_id == player_actor_id:
			continue
		var ally: Dictionary = actors[ally_id]
		if String(ally.get("side", "")) != "player":
			continue
		canvas.group_companion_text = _companion_order_text(ally,
			actor_display_names)
		canvas.group_compact_order_text = canvas.group_companion_text
		if String(ally.get("party_order_kind", "")) == "hold_cell":
			canvas.group_compact_order_text = "守位"
		elif String(ally.get("party_order_kind", "")) == "withdraw":
			canvas.group_compact_order_text = "撤离"
		break
	var hero: Dictionary = actors.get(player_actor_id, {})
	var deck: Dictionary = hero.get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	if prepared.is_empty():
		canvas.group_next_card_text = "无 · 普攻可用"
	else:
		var instance_id := String(prepared[0])
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance_id, ""))
		var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
		canvas.group_next_card_text = String(skill.get("display_name", skill_id))


func _companion_order_text(ally: Dictionary, actor_display_names: Dictionary) -> String:
	if bool(ally.get("is_downed", false)):
		return "同伴倒地"
	var order := String(ally.get("party_order_kind", ""))
	var target_id := String(ally.get("party_order_target_id", ""))
	var target_name := _actor_name(target_id, actor_display_names)
	match order:
		"follow":
			return "跟随 %s" % target_name
		"focus_target":
			return "集火 %s" % target_name
		"protect_unit":
			return "保护 %s" % target_name
		"hold_cell":
			return "守格 %d,%d" % [int(ally.get("party_order_cell_x", -1)),
				int(ally.get("party_order_cell_y", -1))]
		"withdraw":
			return "撤退 %d,%d" % [int(ally.get("party_order_cell_x", -1)),
				int(ally.get("party_order_cell_y", -1))]
	return "自主行动"


func _actor_name(actor_id: String, actor_display_names: Dictionary) -> String:
	var display_name := String(actor_display_names.get(actor_id, "")).strip_edges()
	return display_name if not display_name.is_empty() else actor_id
