extends Node
## Evidence-only AC-34 runner. The RT kernel advances once per Godot physics frame.

const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Reducer = preload("res://core/reducer.gd")
const RtSkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")

const SESSION_PATH := NodePath("/root/RTC01GroupDecisions")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const CAPTURE_LIMIT := 90

var session: Node
var capture_dir := ""
var frame_count := 0
var release_readback: Dictionary = {}
var midflight_readback: Dictionary = {}
var impact_readback: Dictionary = {}
var setup_failed := ""
var blade_action_id_before := ""
var companion_hp_before := -1


func _ready() -> void:
	Engine.time_scale = 1.0
	call_deferred("_configure_after_scene_ready")


func _configure_after_scene_ready() -> void:
	for _frame in range(24):
		await get_tree().process_frame
	session = get_node_or_null(SESSION_PATH)
	if session == null or session.state.is_empty():
		_finish_with_error("C01 session did not initialize")
		return
	# The evidence runner owns one RtBattleStep per 60 Hz physics frame; disable
	# only the scene session's parallel tick callback.
	session.pause_reasons.clear()
	session.paused = false
	session.set_physics_process(false)
	var state: Dictionary = session.state.duplicate(true)
	if not _commit_opening_drafts(state):
		return
	state = session.state.duplicate(true)
	if not _arrange_capture_formation(state):
		return
	if not _start_capture_actions(state):
		return
	blade_action_id_before = String(session.state["actors"]["blade"]["action_id"])
	companion_hp_before = int(session.state["actors"]["companion"]["stats"]["hp"])
	var output_path := "res://../reports/next_stage/c01_ac34_capture_2026-10-06"
	capture_dir = ProjectSettings.globalize_path(output_path.path_join("frames"))
	var directory_error := DirAccess.make_dir_recursive_absolute(capture_dir)
	if directory_error != OK and directory_error != ERR_ALREADY_EXISTS:
		_finish_with_error("could not create frame directory: %s" % error_string(directory_error))
		return
	session._refresh()


func _commit_opening_drafts(state: Dictionary) -> bool:
	if String(state.get("phase", "")) != "draft":
		return true
	var commands: Array[Dictionary] = []
	var pending: Array = state.get("draft_pending_actors", []).duplicate()
	pending.sort()
	for actor_id_value in pending:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var selected: Array = candidates.slice(0, mini(3, candidates.size()))
		commands.append({
			"schema_version": 1,
			"battle_id": String(state["battle_id"]),
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "ac34_capture_draft_%s" % actor_id,
			"actor_id": actor_id,
			"source": "manual",
			"kind": "draft_commit",
			"payload": {"card_instance_ids": selected},
		})
	var result: Dictionary = BattleStep.step(state, commands)
	if not result.get("ok", false):
		_finish_with_error("opening draft commit failed: %s" % str(result.get("diagnostics", [])))
		return false
	session.state = result["state"]
	if String(session.state.get("phase", "")) != "action":
		_finish_with_error("opening drafts did not enter action phase")
		return false
	return true


func _arrange_capture_formation(state: Dictionary) -> bool:
	var cells := {
		"hero": Vector2i(1, 2),
		"netter": Vector2i(4, 2),
		"blade": Vector2i(5, 3),
		"companion": Vector2i(5, 4),
		"archer": Vector2i(6, 1),
	}
	state["occupancy"] = []
	for actor_id_value in cells:
		var actor_id := String(actor_id_value)
		if not state["actors"].has(actor_id):
			_finish_with_error("capture formation missing actor %s" % actor_id)
			return false
		var cell: Vector2i = cells[actor_id]
		var actor: Dictionary = state["actors"][actor_id]
		actor["cell_x"] = cell.x
		actor["cell_y"] = cell.y
		actor["control_mode"] = "manual"
		state["occupancy"].append("%d,%d=%s" % [cell.x, cell.y, actor_id])
	state["occupancy"].sort()
	return true


func _start_capture_actions(state: Dictionary) -> bool:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if typeof(content) != TYPE_DICTIONARY:
		_finish_with_error("C01 content did not load")
		return false
	var ruleset: Variant = content["rulesets"].values()[0]
	var needle: Variant = RtSkillDef.from_dict({
		"schema_version": 2,
		"id": "rt.skill.test_ac34_fly_needle",
		"display_name": "飞针",
		"action_kind": "attack",
		"qi_cost": 0,
		"startup_ticks": 1,
		"active_ticks": 1,
		"recovery_ticks": 4,
		"counter_window": [],
		"can_counter": false,
		"damage": 0,
		"poise_damage": 0,
		"shape": "line_projectile",
		"range_cells": 3,
		"rarity": "standard",
		"effects": [{"kind": "stun", "duration_ticks": 6, "chance_bp": 10000}],
	}, ruleset)
	var blade_skill: Variant = RtSkillDef.from_dict({
		"schema_version": 2,
		"id": "rt.skill.test_ac34_blade_action",
		"display_name": "刀手斩击",
		"action_kind": "attack",
		"qi_cost": 0,
		"startup_ticks": 1,
		"active_ticks": 4,
		"recovery_ticks": 2,
		"counter_window": [],
		"can_counter": false,
		"damage": 2,
		"poise_damage": 0,
		"shape": "single_adjacent",
		"range_cells": 1,
		"rarity": "standard",
		"effects": [],
	}, ruleset)
	if needle == null or blade_skill == null:
		_finish_with_error("test-local capture skill definitions did not validate")
		return false
	var needle_start: Dictionary = ActionRules.start_skill_deltas(state, "hero", "netter",
		"ac34_capture_fly_needle", needle)
	if needle_start.get("deltas", []).is_empty():
		_finish_with_error("fly needle action start failed: %s" % needle_start.get("diagnostic", ""))
		return false
	state = Reducer.apply(state, needle_start["deltas"])
	var blade_start: Dictionary = ActionRules.start_skill_deltas(state, "blade", "companion",
		"ac34_capture_blade", blade_skill)
	if blade_start.get("deltas", []).is_empty():
		_finish_with_error("blade action start failed: %s" % blade_start.get("diagnostic", ""))
		return false
	state = Reducer.apply(state, blade_start["deltas"])
	if typeof(state) != TYPE_DICTIONARY:
		_finish_with_error("Reducer rejected capture action setup")
		return false
	session.state = state
	return true


func _physics_process(_delta: float) -> void:
	if setup_failed != "" or impact_readback.size() > 0 or session == null:
		return
	var previous: Dictionary = session.state
	var result: Dictionary = BattleStep.step(previous, [])
	if not result.get("ok", false):
		_finish_with_error("RtBattleStep failed: %s" % str(result.get("diagnostics", [])))
		return
	var state: Dictionary = result["state"]
	session.state = state
	session.pause_reasons.clear()
	session.paused = false
	session._refresh()
	var projectile_records: Array = state.get("projectiles", []).duplicate(true)
	var frame_index := frame_count
	if release_readback.is_empty() and not projectile_records.is_empty():
		release_readback = {
			"resolve_tick": int(previous["combat_tick"]),
			"state_tick": int(state["combat_tick"]),
			"frame_index": frame_index,
			"projectiles": projectile_records,
			"blade_phase": String(state["actors"]["blade"]["action_phase"]),
			"companion_hp": int(state["actors"]["companion"]["stats"]["hp"]),
		}
	elif not release_readback.is_empty() and midflight_readback.is_empty() \
			and not projectile_records.is_empty() \
			and projectile_records != release_readback.get("projectiles", []):
		midflight_readback = {
			"resolve_tick": int(previous["combat_tick"]),
			"state_tick": int(state["combat_tick"]),
			"frame_index": frame_index,
			"projectiles": projectile_records,
		}
	var netter: Dictionary = state["actors"]["netter"]
	if String(netter.get("action_phase", "")) == "hard_cc":
		impact_readback = {
			"resolve_tick": int(previous["combat_tick"]),
			"state_tick": int(state["combat_tick"]),
			"frame_index": frame_index,
			"netter_phase": String(netter["action_phase"]),
			"netter_hard_cc_until_tick": int(netter["hard_cc_until_tick"]),
			"blade_phase": String(state["actors"]["blade"]["action_phase"]),
			"blade_action_id": String(state["actors"]["blade"]["action_id"]),
			"companion_hp": int(state["actors"]["companion"]["stats"]["hp"]),
			"projectiles": projectile_records,
		}
	if release_readback.is_empty() and int(state["combat_tick"]) > 12:
		_finish_with_error("fly needle did not release within 12 kernel ticks")
	elif not impact_readback.is_empty() and String(state["actors"]["blade"]["action_phase"]) != "active":
		_finish_with_error("blade action did not remain active through projectile impact")


func _process(_delta: float) -> void:
	if setup_failed != "" or capture_dir.is_empty() or frame_count >= CAPTURE_LIMIT:
		return
	if session != null:
		session.pause_reasons.clear()
		session.paused = false
		session._refresh()
	var frame_path := capture_dir.path_join("frame_%04d.jpg" % frame_count)
	var image: Image = get_viewport().get_texture().get_image()
	if image.save_jpg(frame_path, 0.92) != OK:
		_finish_with_error("viewport frame %d could not be saved" % frame_count)
		return
	frame_count += 1
	if frame_count >= CAPTURE_LIMIT:
		_write_readback_and_quit()


func _write_readback_and_quit() -> void:
	var state: Dictionary = session.state if session != null else {}
	var output := {
		"battle_id": String(state.get("battle_id", "")),
		"scenario_id": String(state.get("scenario_id", "rt.scenario.rt10_2v3")),
		"capture_method": "Godot ViewportTexture.get_image",
		"capture_limit": CAPTURE_LIMIT,
		"captured_frames": frame_count,
		"engine_time_scale": Engine.time_scale,
		"viewport_size": [get_viewport().get_texture().get_image().get_width(),
			get_viewport().get_texture().get_image().get_height()],
		"continuous_tick_driver": "RtBattleStep.step once per Godot physics frame",
		"session_auto_tick_disabled": true,
		"impact_hold_after_resolve": true,
		"release_tick": int(release_readback.get("resolve_tick", -1)),
		"release_state_tick": int(release_readback.get("state_tick", -1)),
		"release_frame": int(release_readback.get("frame_index", -1)),
		"projectiles_after_release": release_readback.get("projectiles", []),
		"blade_phase_after_release": String(release_readback.get("blade_phase", "")),
		"companion_hp_after_release": int(release_readback.get("companion_hp", -1)),
		"midflight_tick": int(midflight_readback.get("resolve_tick", -1)),
		"midflight_state_tick": int(midflight_readback.get("state_tick", -1)),
		"midflight_frame": int(midflight_readback.get("frame_index", -1)),
		"projectiles_at_midflight": midflight_readback.get("projectiles", []),
		"impact_tick": int(impact_readback.get("resolve_tick", -1)),
		"impact_state_tick": int(impact_readback.get("state_tick", -1)),
		"impact_frame": int(impact_readback.get("frame_index", -1)),
		"netter_phase_after_impact": String(impact_readback.get("netter_phase", "")),
		"netter_hard_cc_until_tick": int(impact_readback.get("netter_hard_cc_until_tick", -1)),
		"blade_phase_after_impact": String(impact_readback.get("blade_phase", "")),
		"blade_action_id": blade_action_id_before,
		"blade_action_id_after_impact": String(impact_readback.get("blade_action_id", "")),
		"companion_hp_before": companion_hp_before,
		"companion_hp_after_impact": int(impact_readback.get("companion_hp", -1)),
		"projectiles_after_impact": impact_readback.get("projectiles", []),
		"projectile_record_fields": 17 if not release_readback.get("projectiles", []).is_empty() else 0,
	}
	var output_path := "res://../reports/next_stage/c01_ac34_capture_2026-10-06/runtime_readback.json"
	var file := FileAccess.open(output_path, FileAccess.WRITE)
	if file == null:
		push_error("could not write AC-34 runtime readback")
	else:
		file.store_string(JSON.stringify(output, "\t") + "\n")
	if impact_readback.is_empty() or midflight_readback.is_empty():
		push_error("AC-34 runtime readback is incomplete: %s" % JSON.stringify(output))
	call_deferred("_capture_actor_status_still")


func _capture_actor_status_still() -> void:
	if session == null:
		get_tree().quit()
		return
	# The short clip stays board-focused. These extra stills expand the existing
	# actor facts panel so hard control and the continuing blade action are legible.
	session._compact = false
	session.pause_reasons.clear()
	session.paused = false
	session._refresh()
	session._compact = false
	session.board_view.visible = true
	session.actor_scroll.visible = true
	session.party_orders.visible = false
	session.draft_panel.visible = false
	session.prepared_queue.visible = false
	session.board_view.custom_minimum_size = Vector2(340, 0)
	session.actor_scroll.custom_minimum_size = Vector2(270, 0)
	session.main_row.add_theme_constant_override("separation", 8)
	session.board_view.canvas.compact = false
	for actor_id_value in session._actor_views.keys():
		var actor_id := String(actor_id_value)
		var view: Control = session._actor_views[actor_id]
		view.visible = false
	session.board_view.canvas.queue_redraw()
	for actor_id in ["netter", "blade"]:
		if not session._actor_views.has(actor_id):
			continue
		for candidate_id_value in session._actor_views.keys():
			var candidate_id := String(candidate_id_value)
			session._actor_views[candidate_id].visible = candidate_id == actor_id
		session.actor_scroll.scroll_vertical = 0
		await get_tree().process_frame
		var still_name := "netter_hard_cc_actor_card.png" if actor_id == "netter" \
			else "blade_active_actor_card.png"
		var still_path := ProjectSettings.globalize_path(
			"res://../reports/next_stage/c01_ac34_capture_2026-10-06".path_join(still_name))
		var still_image: Image = get_viewport().get_texture().get_image()
		if still_image.save_png(still_path) != OK:
			push_error("could not save AC-34 %s status still" % actor_id)
	get_tree().quit()


func _finish_with_error(message: String) -> void:
	setup_failed = message
	push_error(message)
	get_tree().quit()
