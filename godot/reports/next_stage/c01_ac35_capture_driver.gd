extends Node
## Evidence-only runtime driver for the AC-35 viewport capture.
## The scene owns ticking; this node applies one kernel hard-control result via Reducer.

const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Reducer = preload("res://core/reducer.gd")

var session_path := NodePath("/root/RTC01GroupDecisions")
var initial_hero_hp := 0
var interrupted := false
var interruption_readback: Dictionary = {}
var impact_readback: Dictionary = {}
var frame_capture_enabled := false
var frame_capture_dir := ""
var frame_capture_limit := 0
var frame_capture_count := 0


func _physics_process(_delta: float) -> void:
	var session := get_node_or_null(session_path)
	if session == null or session.state.is_empty():
		return
	var state: Dictionary = session.state
	if not interrupted and not state.get("projectiles", []).is_empty():
		var archer: Dictionary = state["actors"].get("archer", {})
		var action_id := String(archer.get("action_id", ""))
		var result := ActionRules.resolve_hard_control_requests(state, {
			"archer": {
				"duration": 8,
				"sources": ["ac35_viewport_capture"],
				"action_ids": [action_id],
			},
		}, int(state["combat_tick"]))
		if result.get("accepted", {}).has("archer"):
			var next_state: Variant = Reducer.apply(state, result.get("deltas", []))
			if typeof(next_state) == TYPE_DICTIONARY:
				session.state = next_state
				session._refresh()
				interrupted = true
				interruption_readback = {
					"tick": int(next_state["combat_tick"]),
					"archer_action_id": action_id,
					"archer_action_phase": String(next_state["actors"]["archer"]["action_phase"]),
					"projectiles_remaining": next_state["projectiles"].duplicate(),
					"accepted_duration_ticks": int(result["accepted"]["archer"]),
				}
	state = session.state
	var hero_hp := int(state.get("actors", {}).get("hero", {}).get("stats", {}).get("hp", -1))
	if interrupted and impact_readback.is_empty() and hero_hp >= 0 \
			and initial_hero_hp > 0 and hero_hp < initial_hero_hp:
		impact_readback = {
			"tick": int(state["combat_tick"]),
			"hero_hp_before": initial_hero_hp,
			"hero_hp_after": hero_hp,
			"archer_action_phase": String(state["actors"]["archer"]["action_phase"]),
			"projectiles_remaining": state.get("projectiles", []).duplicate(),
		}
	if frame_capture_enabled and frame_capture_count < frame_capture_limit:
		var frame_path := frame_capture_dir.path_join("frame_%04d.jpg" % frame_capture_count)
		var frame_image := get_viewport().get_texture().get_image()
		if frame_image.save_jpg(frame_path, 0.92) == OK:
			frame_capture_count += 1
		if frame_capture_count >= frame_capture_limit:
			frame_capture_enabled = false
