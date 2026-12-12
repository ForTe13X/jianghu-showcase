extends "res://labs/combat_rt_lab/presentation/escort_height_session.gd"
## M3 input and read-only projections; the deck/reducer authorize every traversal.

const TraversalHud = preload("res://labs/combat_rt_lab/presentation/escort_traversal_hud.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const TraversalPose = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const TraversalDeck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
var _traversal_built := false
var _traversal_context: Dictionary = {}


func _ready() -> void:
	super._ready()
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = TraversalHud.new()
	room_hud.name = "TraversalHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_traversal_built = true
	_refresh()


func _refresh() -> void:
	super._refresh()
	if not _traversal_built or state.is_empty():
		return
	_traversal_context = project_traversal_context(state)
	board_view.canvas.call("present_traversal_state", state, _traversal_context)
	room_hud.call("present_traversal_context", _traversal_context)


func project_traversal_context(display_state: Dictionary) -> Dictionary:
	var hero: Dictionary = display_state.get("actors", {}).get(_hero_id, {})
	if hero.is_empty():
		return {}
	var board: Dictionary = display_state.get("board", {})
	var links: Array = board.get("lightness", {}).get("links", [])
	if links.is_empty():
		return {}
	var link: Dictionary = links[0]
	var phase := String(hero.get("lightness_phase", "idle"))
	var busy := Traversal.is_busy(hero)
	if busy:
		link = Traversal.link_by_id(board, String(hero.get("lightness_link_id", "")))
	var head := _traversal_head(display_state)
	var skill: Dictionary = display_state.get("skills", {}).get(head.get("skill_id", ""), {})
	if busy:
		var accepted_instance := String(hero.get("action_card_instance_id", ""))
		var accepted_skill := String(hero.get("deck_state", {}).get("skill_by_instance", {}).get(accepted_instance, ""))
		skill = display_state.get("skills", {}).get(accepted_skill, {})
	var is_lightness := String(skill.get("shape", "")) == "lightness_link"
	var preview: Dictionary = {}
	if is_lightness and not busy:
		preview = TraversalDeck.preview_lightness(display_state, _hero_id,
			String(head["instance_id"]), String(link.get("id", "")))
	var tick := int(display_state.get("spatial_tick", display_state.get("combat_tick", 0)))
	var boundary := int(hero.get("lightness_takeoff_tick", tick)) if phase == "startup" else \
		int(hero.get("lightness_landing_tick", tick)) if phase == "air" else \
		maxi(int(hero.get("lightness_recovery_end_tick", tick)), int(hero.get("hard_cc_until_tick", 0)))
	return {"visible": String(display_state.get("phase", "")) == "action"
		and String(display_state.get("terminal_result", "")).is_empty(),
		"active": is_lightness or busy, "busy": busy, "phase": phase, "paused": paused,
		"pose": TraversalPose.pose_at(board, hero, tick), "spatial_tick": tick,
		"remaining": maxi(0, boundary - tick) if busy else 0,
		"head_instance_id": String(head.get("instance_id", "")),
		"link_id": String(link.get("id", "")), "from_cell": link.get("from", []),
		"to_cell": link.get("to", []), "arc_z": int(link.get("arc_z", 0)),
		"legal": bool(preview.get("ok", false)), "raw_reason": String(preview.get("diagnostic", "")),
		"reason": traversal_reason(String(preview.get("diagnostic", ""))),
		"qi_cost": int(skill.get("qi_cost", 8)), "startup_ticks": int(skill.get("startup_ticks", 12)),
		"air_ticks": int(skill.get("active_ticks", 18)), "recovery_ticks": int(skill.get("recovery_ticks", 12))}


func _traversal_head(display_state: Dictionary) -> Dictionary:
	var deck: Dictionary = display_state.get("actors", {}).get(_hero_id, {}).get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	if prepared.is_empty():
		return {}
	var instance_id := String(prepared[0])
	return {"instance_id": instance_id,
		"skill_id": String(deck.get("skill_by_instance", {}).get(instance_id, ""))}


func _head_is_traversal(instance_id: String = "") -> bool:
	var head := _traversal_head(state)
	return (instance_id.is_empty() or instance_id == String(head.get("instance_id", ""))) \
		and String(state.get("skills", {}).get(head.get("skill_id", ""), {}).get("shape", "")) == "lightness_link"


func _traversal_command(instance_id: String) -> Dictionary:
	var links: Array = state.get("board", {}).get("lightness", {}).get("links", [])
	var link_id := String(links[0].get("id", "")) if not links.is_empty() else ""
	var command := _command("play_prepared", {"card_instance_id": instance_id, "link_id": link_id})
	command["schema_version"] = 2
	return command


func _read_player_commands() -> Array[Dictionary]:
	if _hero_id.is_empty() or not state.get("actors", {}).has(_hero_id) or _gameplay_ui_has_focus():
		return []
	# Menu/target controls remain available; gameplay commands wait for recovery.
	if _action_just_pressed("rt09_mode") or _action_just_pressed("rt08_target_prev") \
			or _action_just_pressed("rt08_target_next"):
		return super._read_player_commands()
	if Traversal.is_busy(state["actors"][_hero_id]):
		return []
	if _head_is_traversal() and _action_just_pressed("rt08_play"):
		# One explicit link command takes precedence over simultaneous held motion.
		return [_traversal_command(String(_traversal_head(state)["instance_id"]))]
	return super._read_player_commands()


func _action_just_pressed(action_name: String) -> bool:
	if ROOM_MOVE_OFFSETS.has(action_name) and Traversal.is_busy(state.get("actors", {}).get(_hero_id, {})):
		return false
	return super._action_just_pressed(action_name)


func _submit_card_command(kind: String, instance_id: String) -> void:
	if kind != "play_prepared" or not _head_is_traversal(instance_id):
		super._submit_card_command(kind, instance_id)
		return
	if paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return
	var result: Dictionary = _run_recorded_step([_traversal_command(instance_id)])
	if bool(result.get("ok", false)):
		state = result["state"]
		_last_diagnostic = String(result.get("diagnostics", []).front()) \
			if not result.get("diagnostics", []).is_empty() else ""
	_shown_prepared = null
	_refresh()


func _project_walk_context(display_state: Dictionary) -> Dictionary:
	var context := super._project_walk_context(display_state)
	context["fixture_label"] = "越渠试招"
	if Traversal.is_busy(display_state.get("actors", {}).get(_hero_id, {})):
		context["visible"] = false
	return context


static func traversal_reason(raw: String) -> String:
	match raw:
		"actor is not standing at the lightness source": return "到渠边起跳格"
		"lightness landing cell is occupied or reserved": return "落点有人 / 已预留"
		"insufficient Qi": return "内力不足"
		"actor cannot start lightness while unavailable": return "当前动作 / 受制未结束"
		"lightness body touches its authored ceiling": return "净空不足"
		"lightness swept body intersects solid terrain": return "沿途实体阻挡"
		"only the prepared queue head can start": return "轻功需置于招序首位"
		"actor or card lacks the lightness capability": return "身法能力不符"
	return raw
