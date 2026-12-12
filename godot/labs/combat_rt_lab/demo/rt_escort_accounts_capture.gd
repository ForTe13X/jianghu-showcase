extends Control
## Opt-in native capture: three fresh, same-seed attempts, scripted commands only.
## The scene uses the production reducer and never writes actor stats/positions.

const PLAY_SCENE := "res://labs/combat_rt_lab/demo/rt_escort_accounts_hall_detached.tscn"
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Verifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const MAX_TICKS := 3000
var session: RtBattleSession
var output_dir := ""
var movie := false
var report := {"schema": "jianghu.escort_accounts.capture.v1", "attempts": [],
	"input": "scripted reducer commands; not human/controller feel", "world_entry": false,
	"capture": "Godot native ViewportTexture PNG and optional Movie Maker",
	"nominal_tick_hz": 60, "movie_fps": 30, "rendered_frames_per_step": 1}
var keys: Array[Dictionary] = []
var wall_clock_start := 0
var frame_count := 0
var caption: Label
var current_attempt := ""
var attempt_diagnostics: Array = []


func _ready() -> void:
	output_dir = OS.get_environment("JIANGHU_CAPTURE_DIR")
	if output_dir.is_empty():
		push_error("Set JIANGHU_CAPTURE_DIR to an absolute evidence directory")
		get_tree().quit(1)
		return
	movie = OS.get_environment("JIANGHU_CAPTURE_MOVIE") == "1"
	DirAccess.make_dir_recursive_absolute(output_dir)
	wall_clock_start = Time.get_ticks_msec()
	call_deferred("_run")


func _run() -> void:
	var variants: Array = ["direct", "side_loop", "auto"] if movie else ["side_loop"]
	for variant in variants:
		current_attempt = variant
		if not await _attempt(variant):
			_finish(false)
			return
	_finish(true)


func _attempt(variant: String) -> bool:
	attempt_diagnostics = []
	if session != null:
		session.queue_free()
		await get_tree().process_frame
	session = load(PLAY_SCENE).instantiate() as RtBattleSession
	add_child(session)
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if session.state.is_empty():
		report["error"] = "indoor scene failed to load"
		return false
	caption = Label.new()
	caption.text = {"direct": "同种子 A · 大厅接近 → 自动交锋", "side_loop": "同种子 B · 双门侧间绕行 → 自动交锋",
		"auto": "同种子 C · 全程自动"}[variant]
	caption.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
	caption.offset_left = 160
	caption.offset_right = -18
	caption.offset_top = -47
	caption.offset_bottom = -29
	caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	caption.add_theme_font_size_override("font_size", 12)
	caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
	session.add_child(caption)
	var tick_start := int(session.state["combat_tick"])
	var begin_frame := frame_count
	var initial_pins: Dictionary = session.replay_transcript.get("pins", {}).duplicate(true)
	initial_pins["capture_seed"] = session.preview_seed
	var initial_hash := String(session.replay_transcript.get("initial_state_hash", ""))
	if not report["attempts"].is_empty() and (report["attempts"][0]["initial_pins"] != initial_pins \
			or report["attempts"][0]["initial_state_hash"] != initial_hash):
		report["error"] = "fresh comparison attempts differ in content/seed/initial-state pins"
		return false
	if not await _capture(variant + "_draft", 75 if movie else 1):
		return false
	if not _step(_draft_commands()):
		return false
	if not await _capture(variant + "_action", 45 if movie else 1):
		return false
	var waypoints: Array = [[7, 7], [7, 2]] if variant == "direct" \
		else [[8, 7], [10, 7], [10, 2], [8, 2]]
	var reached: Array = []
	var visits: Array = []
	var event_counts := {}
	var switched := false
	var switch_reason := ""
	var tick_samples: Array = []
	for unused in MAX_TICKS:
		var commands: Array[Dictionary] = []
		var tick := int(session.state["combat_tick"])
		if not String(session.state.get("terminal_result", "")).is_empty() \
				and session.state.get("projectiles", []).is_empty():
			break
		if session.state["phase"] == "draft":
			if not await _capture("%s_draft_%d" % [variant, tick], 30 if movie else 1):
				return false
			commands = _draft_commands()
		elif not switched:
			if variant == "auto" or tick >= 420 or waypoints.is_empty():
				switch_reason = "automatic_variant" if variant == "auto" else \
					"route_complete" if waypoints.is_empty() else "route_tick_limit"
				commands.append(_command("player", "set_mode", {"mode": "auto"}))
				switched = true
			elif not bool(session.state["actors"]["player"].get("is_moving", false)):
				var hero: Dictionary = session.state["actors"]["player"]
				var cell := [int(hero["cell_x"]), int(hero["cell_y"])]
				if cell == waypoints[0]:
					reached.append({"cell": cell, "tick": tick})
					waypoints.pop_front()
				else:
					var occupied: Array = []
					var reserved: Array = []
					for id_value: Variant in session.state["actors"]:
						var other: Dictionary = session.state["actors"][id_value]
						if id_value != "player" and not bool(other.get("is_downed", false)):
							occupied.append(Grid.occupancy_entry([int(other["cell_x"]),
								int(other["cell_y"])], String(id_value)))
							if bool(other.get("is_moving", false)):
								reserved.append(Grid.occupancy_entry([int(other["move_to_x"]),
									int(other["move_to_y"])], String(id_value)))
					var path: Dictionary = Grid.best_path(session.state["board"], cell,
						[waypoints[0]], occupied, reserved)
					if path.get("positions", []).size() > 1:
						commands.append(_command("player", "move", {"cell": path["positions"][1]}))
		if not _step(commands, event_counts):
			return false
		var hero_now: Dictionary = session.state["actors"]["player"]
		var hero_cell := [int(hero_now["cell_x"]), int(hero_now["cell_y"])]
		if visits.is_empty() or visits.back()["cell"] != hero_cell:
			visits.append({"cell": hero_cell, "tick": int(session.state["combat_tick"])})
		if tick % 120 == 0:
			tick_samples.append(_facts())
		var key := ""
		if hero_cell[0] >= 10 and not keys.any(func(k: Dictionary) -> bool:
			return String(k.get("name", "")) == variant + "_side_room"):
			key = variant + "_side_room"
		elif tick == 180 or tick == 420 or tick == 900:
			key = "%s_tick_%d" % [variant, tick]
		if not await _capture(key, 1):
			return false
	var end_label := "_terminal" if not String(session.state.get("terminal_result", "")).is_empty() \
		and session.state.get("projectiles", []).is_empty() else "_tick_limit"
	if not await _capture(variant + end_label, 75 if movie else 1):
		return false
	var transcript := session.replay_transcript
	var base: Dictionary = Codec.capture_checkpoint(transcript["initial_state"])
	var verified: Dictionary = Verifier.verify(Codec.encode_checkpoint(base["checkpoint"]),
		session._content_bundle, transcript)
	var transcript_path := output_dir.path_join(variant + "_transcript.json")
	if not _write_json(transcript_path, transcript):
		report["error"] = "could not persist replay transcript"
		return false
	var route_complete: bool = variant == "auto" or waypoints.is_empty()
	report["attempts"].append({"variant": variant, "start_tick": tick_start,
		"initial_pins": initial_pins, "initial_state_hash": initial_hash,
		"begin_frame": begin_frame, "end_frame": frame_count,
		"final": _facts(), "reached_waypoints": reached, "visited_cells": visits,
		"route_complete": route_complete, "switch_to_auto_reason": switch_reason,
		"events": event_counts, "samples": tick_samples,
		"diagnostics": attempt_diagnostics,
		"terminal_drained": not String(session.state.get("terminal_result", "")).is_empty() \
			and session.state.get("projectiles", []).is_empty(),
		"replay_ok": bool(verified.get("ok", false)),
		"replay_diagnostic": verified.get("diagnostic", ""),
		"transcript": transcript_path, "transcript_sha256": FileAccess.get_sha256(transcript_path)})
	var terminal_drained: bool = not String(session.state.get("terminal_result", "")).is_empty() \
		and session.state.get("projectiles", []).is_empty()
	if not terminal_drained:
		report["error"] = "attempt reached the tick cap before terminal drain"
	if variant == "side_loop" and not route_complete:
		report["error"] = "side-room loop did not reach every required waypoint"
	return bool(verified.get("ok", false)) and terminal_drained \
		and (variant != "side_loop" or route_complete)


func _step(commands: Array[Dictionary], event_counts: Dictionary = {}) -> bool:
	var before: Dictionary = session.state
	var result: Dictionary = session._run_recorded_step(commands)
	if not result.get("ok", false):
		report["error"] = "step rejected: " + str(result.get("diagnostics", []))
		return false
	session._record_projectile_impacts(before, result.get("events", []))
	session.state = result["state"]
	for diagnostic: Variant in result.get("diagnostics", []):
		attempt_diagnostics.append({"tick": int(before["combat_tick"]), "text": diagnostic})
	for value: Variant in result.get("events", []):
		var kind := String(value.get("kind", ""))
		event_counts[kind] = int(event_counts.get(kind, 0)) + 1
	return true


func _draft_commands() -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for id_value: Variant in session.state.get("draft_pending_actors", []):
		var id := String(id_value)
		var offered: Array = session.state["actors"][id]["deck_state"]["candidates"]
		commands.append(_command(id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
	return commands


func _command(actor_id: String, kind: String, payload: Dictionary) -> Dictionary:
	return {"schema_version": 1, "battle_id": String(session.state["battle_id"]),
		"delivery_tick": int(session.state["combat_tick"]),
		"seq": int(session.state["actors"][actor_id]["last_command_seq"]) + 1,
		"request_id": "%s_%s_%d_%s" % [current_attempt, actor_id,
			int(session.state["combat_tick"]), kind],
		"actor_id": actor_id, "source": "manual" if actor_id == "player" else "npc",
		"kind": kind, "payload": payload}


func _capture(name: String, holds: int) -> bool:
	session._refresh()
	await RenderingServer.frame_post_draw
	frame_count += 1
	if not name.is_empty():
		var image := get_viewport().get_texture().get_image()
		var path := output_dir.path_join("%s_%dx%d.png" % [name, image.get_width(), image.get_height()])
		if image.save_png(path) != OK:
			report["error"] = "PNG write failed"
			return false
		keys.append({"name": name, "path": path, "tick": int(session.state["combat_tick"]),
			"frame": frame_count, "sha256": FileAccess.get_sha256(path)})
	for unused in maxi(0, holds - 1):
		await RenderingServer.frame_post_draw
		frame_count += 1
	return true


func _facts() -> Dictionary:
	var facts := {"tick": int(session.state["combat_tick"]), "phase": session.state["phase"],
		"terminal": session.state.get("terminal_result", ""), "actors": {}}
	for id_value: Variant in session.state["actors"]:
		var actor: Dictionary = session.state["actors"][id_value]
		facts["actors"][id_value] = {"cell": [int(actor["cell_x"]), int(actor["cell_y"])],
			"hp": actor["stats"]["hp"], "qi": actor["stats"]["qi"],
			"phase": actor.get("action_phase", ""), "mode": actor.get("control_mode", "")}
	return facts


func _write_json(path: String, value: Variant) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(JSON.stringify(value, "  ") + "\n")
	file.flush()
	return file.get_error() == OK


func _finish(ok: bool) -> void:
	report["ok"] = ok
	report["keyframes"] = keys
	report["rendered_frames"] = frame_count
	report["elapsed_wall_ms"] = Time.get_ticks_msec() - wall_clock_start
	if not _write_json(output_dir.path_join("capture_report.json"), report):
		push_error("could not persist indoor capture report")
		get_tree().quit(1)
		return
	print("INDOOR_CAPTURE ", JSON.stringify({"ok": ok, "frames": frame_count,
		"attempts": report["attempts"].size(), "error": report.get("error", "")}))
	get_tree().quit(0 if ok else 1)
