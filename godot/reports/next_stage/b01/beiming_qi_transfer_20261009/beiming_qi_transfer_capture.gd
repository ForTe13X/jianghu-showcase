extends Control
## Captures the first positive source-backed Beiming transfer in a detached B01 duel.

const OUTPUT_DIR := "res://reports/next_stage/b01/beiming_qi_transfer_20261009"
const FRAME_DIR := "user://b01_beiming_qi_transfer_20261009"
const REPORT_PATH := OUTPUT_DIR + "/capture_report.json"
const SCENARIO_ID := "rt.scenario.b01_world_duel_control_timing"
const BATTLE_ID := "rt.battle.b01_beiming_qi_transfer_71009"
const WORLD_SEED := 71009
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const BEIMING_ITEM := "item.accessory.beiming_pei"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const MAX_TICKS := 10000
const PreflightService = preload("res://game/battle/world_sparring_preflight_service.gd")
const CandidateFactory = preload("res://game/battle/world_sparring_candidate_factory.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SourceCaptureHelpers = preload(
	"res://reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.gd")

var _frame_index := 0
var _frame_resolution: Array[int] = [0, 0]
var _errors: Array[String] = []
var _keyframes: Array[Dictionary] = []
var _event_counts := {"hit": 0, "miss": 0, "qi_transfer": 0, "qi_gained": 0,
	"qi_regenerated": 0}
var _first_transfer: Dictionary = {}
var _first_transfer_before := {"player_qi": -1, "rival_qi": -1}
var _first_transfer_after := {"player_qi": -1, "rival_qi": -1}
var _frame_error := ""
var _source_helper: Control


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	call_deferred("_run_capture")


func _run_capture() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(OUTPUT_DIR))
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(FRAME_DIR))
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached B01 playtest session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	get_tree().paused = false
	if get_window() != null:
		get_window().size = Vector2i(1280, 720)
	await get_tree().process_frame

	_source_helper = SourceCaptureHelpers.new() as Control
	var world_state: Dictionary = _source_helper.call("_make_source_world_state")
	if world_state.is_empty():
		_finish({"success": false, "errors": ["could not assemble real control build and Beiming Pei"]})
		return
	var world_hash := StateHash.of(world_state)
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(world_state, item_defs)
	if source_setup == null:
		_finish({"success": false, "errors": ["legacy assembler could not build the source duel setup"]})
		return
	var source_setup_hash := StateHash.of(source_setup.to_dict())
	var inspection := PreflightService.inspect_duel(world_state, source_setup,
		BattleAssembler.load_libs(), item_defs)
	var candidate := CandidateFactory.begin(inspection, SCENARIO_ID, BATTLE_ID, WORLD_SEED)
	if not bool(candidate.get("ok", false)):
		_finish({"success": false, "errors": [String(candidate.get("reason", "candidate rejected"))]})
		return
	var candidate_state: Dictionary = candidate["state"]
	var player: Dictionary = candidate_state["actors"][PLAYER_ID]
	var rival: Dictionary = candidate_state["actors"][RIVAL_ID]
	var rival_passive_profile: Dictionary = rival.get("passive_reaction", {})
	var rival_initial_passive_charges := int(rival.get("passive_charges_remaining", -1))
	if String(rival_passive_profile.get("source_id", "")) != "mindlaw.tiebushan" \
			or rival_initial_passive_charges != int(rival_passive_profile.get("charges_per_battle", -2)):
		_finish({"success": false, "errors": ["candidate rival Tiebushan charges did not initialize from source"]})
		return
	var content_value: Variant = ContentLoader.load_directory(
		"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1")
	if typeof(content_value) != TYPE_DICTIONARY or String(candidate_state["content_hash"]) \
			!= String((content_value as Dictionary).get("content_hash", "")):
		_finish({"success": false, "errors": ["candidate content pin is unavailable or mismatched"]})
		return
	if not bool(candidate.get("candidate_only", false)) \
			or bool(candidate.get("world_entry_allowed", true)) \
			or player.get("hit_effects", {}) != {"source_status_id": "status.beiming", "qi_steal_bp": 5000} \
			or not candidate_state["ruleset"]["enabled_effect_kinds"].has("qi_steal"):
		_finish({"success": false, "errors": ["detached source-backed Beiming profile did not validate"]})
		return
	if int(player["stats"]["hp"]) != 83 or int(player["stats"]["hp_max"]) != 120 \
			or int(player["stats"]["speed"]) != 11:
		_finish({"success": false, "errors": ["source current HP or equipment-adjusted speed drifted"]})
		return
	session.state = candidate_state
	session._refresh()
	if not await _capture_frame(session, "Real control build • Beiming Pei • detached start",
			"opening_setup"):
		_finish({"success": false, "errors": [_frame_error]})
		return

	var commands: Array[Dictionary] = _source_helper.call("_draft_commands", session.state, "beiming_capture_opening")
	var draft_result := session._run_recorded_step(commands)
	if not bool(draft_result.get("ok", false)):
		_finish({"success": false, "errors": draft_result.get("diagnostics", [])})
		return
	session.state = draft_result["state"]
	var auto_result := session._run_recorded_step([_source_helper.call("_command", session.state,
		PLAYER_ID, "set_mode", {"mode": "auto"}, "beiming_capture_auto")])
	if not bool(auto_result.get("ok", false)):
		_finish({"success": false, "errors": auto_result.get("diagnostics", [])})
		return
	session.state = auto_result["state"]
	if not await _capture_frame(session, "Automatic candidate policy • source decks",
			"action_start"):
		_finish({"success": false, "errors": [_frame_error]})
		return

	var transfer_found := false
	for _tick_index in MAX_TICKS:
		if not String(session.state.get("terminal_result", "")).is_empty():
			break
		var commands_this_tick: Array[Dictionary] = []
		if String(session.state.get("phase", "")) == "draft":
			commands_this_tick = _source_helper.call("_draft_commands", session.state,
				"beiming_capture_periodic")
			if commands_this_tick.is_empty():
				_finish({"success": false, "errors": ["periodic candidate draft has no pending actor"]})
				return
		var before_state: Dictionary = session.state
		var stepped := session._run_recorded_step(commands_this_tick)
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		var keyframe := ""
		var caption := "DETACHED BEIMING DUEL • RT TICK %d" % int(session.state.get("combat_tick", 0))
		for event_value: Variant in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if kind == "hit":
				_event_counts["hit"] = int(_event_counts["hit"]) + 1
				if String(event.get("attacker_id", "")) == PLAYER_ID \
						and int(event.get("qi_transfer", 0)) > 0:
					_event_counts["qi_transfer"] = int(_event_counts["qi_transfer"]) + 1
					_event_counts["qi_gained"] = int(_event_counts["qi_gained"]) \
						+ int(event.get("qi_gained", 0))
					if not transfer_found:
						transfer_found = true
						_first_transfer = event.duplicate(true)
						_first_transfer_before = {
							"player_qi": int(before_state["actors"][PLAYER_ID]["stats"]["qi"]),
							"rival_qi": int(before_state["actors"][RIVAL_ID]["stats"]["qi"]),
							"rival_passive_charges": int(before_state["actors"][RIVAL_ID].get(
								"passive_charges_remaining", -1)),
							"rival_shield": int(before_state["actors"][RIVAL_ID].get("shield", -1))}
						_first_transfer_after = {
							"player_qi": int(session.state["actors"][PLAYER_ID]["stats"]["qi"]),
							"rival_qi": int(session.state["actors"][RIVAL_ID]["stats"]["qi"]),
							"rival_passive_charges": int(session.state["actors"][RIVAL_ID].get(
								"passive_charges_remaining", -1)),
							"rival_shield": int(session.state["actors"][RIVAL_ID].get("shield", -1))}
						caption = "BEIMING %d QI STOLEN • TICK %d • RIVAL %d→%d • CHEN YU %d→%d" % [
							int(event["qi_transfer"]), int(event.get("tick", -1)),
							int(_first_transfer_before["rival_qi"]),
							int(_first_transfer_after["rival_qi"]),
							int(_first_transfer_before["player_qi"]),
							int(_first_transfer_after["player_qi"])]
						keyframe = "first_positive_qi_transfer"
			elif kind == "miss":
				_event_counts["miss"] = int(_event_counts["miss"]) + 1
			elif kind == "qi_regenerated":
				_event_counts["qi_regenerated"] = int(_event_counts["qi_regenerated"]) + 1
		if not String(session.state.get("terminal_result", "")).is_empty():
			caption = "%s • RT TICK %d" % [String(session.state["terminal_result"]).to_upper(),
				int(session.state.get("combat_tick", 0))]
			keyframe = "terminal"
		if not await _capture_frame(session, caption, keyframe):
			_finish({"success": false, "errors": [_frame_error]})
			return
		if not transfer_found:
			continue
		if not String(session.state.get("terminal_result", "")).is_empty():
			break

	var unchanged_world := StateHash.of(world_state) == world_hash
	var unchanged_setup := StateHash.of(source_setup.to_dict()) == source_setup_hash
	var result_state: Dictionary = session.state
	var terminal := String(result_state.get("terminal_result", ""))
	var success := transfer_found and unchanged_world and unchanged_setup \
		and not terminal.is_empty()
	var report := {
		"schema": "jianghu.b01.beiming_qi_transfer_capture.v1",
		"success": success,
		"execution_mode": "Godot 4.6.2 rendered game viewport; reducer step after each captured frame",
		"capture_method": "Godot in-game viewport texture; no desktop capture path",
		"candidate_only": true,
		"world_entry_allowed": false,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": WORLD_SEED,
		"source_build": CONTROL_BUILD,
		"equipment": BEIMING_ITEM,
		"source_input": {"kind": "ephemeral_game_generated_world_state",
			"construction": "new_game with the control loadout unlocked, player HP 83, and Beiming Pei equipped once",
			"user_save_loaded": false},
		"candidate_hashes": {"source_world": String(inspection.get("source_hash", "")),
			"source_setup": source_setup_hash, "setup": String(candidate.get("setup_hash", "")),
			"content": String(candidate.get("content_hash", ""))},
		"hit_effect_profile": player.get("hit_effects", {}),
		"rival_passive": {"profile": rival_passive_profile.duplicate(true),
			"initial_charges_remaining": rival_initial_passive_charges},
		"first_positive_transfer": {"event": _first_transfer,
			"candidate_state_before": _first_transfer_before.duplicate(true),
			"candidate_state_after": _first_transfer_after.duplicate(true)},
		"source_world_unchanged": unchanged_world,
		"source_setup_unchanged": unchanged_setup,
		"result": {"terminal": terminal, "tick": int(result_state.get("combat_tick", -1)),
			"player_hp": int(result_state["actors"][PLAYER_ID]["stats"]["hp"]),
			"rival_hp": int(result_state["actors"][RIVAL_ID]["stats"]["hp"]),
			"event_counts": _event_counts},
		"viewport_recording": {"raw_frame_directory": ProjectSettings.globalize_path(FRAME_DIR),
			"frame_pattern": "frame_%05d.jpg", "frame_rate": 30, "frame_count": _frame_index,
			"duration_at_30fps_seconds": snappedf(float(_frame_index) / 30.0, 0.001),
			"resolution": _frame_resolution.duplicate()},
		"keyframes": _keyframes,
		"source_hashes": _source_hashes(),
		"limits": ["Fixed-seed automatic candidate trace, not human-input acceptance or balance evidence.",
			"The transfer is calculated after shield absorption; the rival's mapped Tiebushan passive is exercised naturally in this duel.",
			"No production world entry, user save, settlement or reward path ran.",
			"Authoritative source portal endpoints and interior-wall geometry remain unavailable."],
		"errors": _errors,
	}
	_finish(report)


func _capture_frame(session: RtBattleSession, caption: String, keyframe_name: String) -> bool:
	var backing := get_node_or_null("CaptureCaptionBacking") as ColorRect
	var label := get_node_or_null("CaptureCaption") as Label
	if backing == null or label == null:
		backing = ColorRect.new()
		backing.name = "CaptureCaptionBacking"
		backing.color = Color(0.035, 0.045, 0.04, 0.93)
		backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
		backing.position = Vector2(14.0, 154.0)
		backing.size = Vector2(235.0, 78.0)
		backing.z_index = 90
		add_child(backing)
		label = Label.new()
		label.name = "CaptureCaption"
		label.position = Vector2(22.0, 160.0)
		label.size = Vector2(220.0, 66.0)
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.add_theme_color_override("font_color", Color(0.92, 0.95, 0.86))
		label.add_theme_font_size_override("font_size", 9)
		label.z_index = 91
		add_child(label)
	label.text = "B01 DETACHED SOURCE CANDIDATE\n%s\n50%% Beiming Qi steal • topology held" % caption
	session._refresh()
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if image == null:
		_frame_error = "Godot in-game viewport did not provide an image at frame %d" % _frame_index
		return false
	_frame_resolution = [image.get_width(), image.get_height()]
	var frame_path := ProjectSettings.globalize_path(FRAME_DIR + "/frame_%05d.jpg" % _frame_index)
	if image.save_jpg(frame_path, 0.86) != OK:
		_frame_error = "Godot could not save gameplay frame %d" % _frame_index
		return false
	if not keyframe_name.is_empty():
		var output_path := OUTPUT_DIR + "/%s.png" % keyframe_name
		if image.save_png(ProjectSettings.globalize_path(output_path)) != OK:
			_frame_error = "Godot could not save keyframe %s" % keyframe_name
			return false
		_keyframes.append({"name": keyframe_name,
			"tick": int(session.state.get("combat_tick", 0)),
			"path": output_path.trim_prefix("res://"),
			"sha256": _sha256(output_path),
			"resolution": [image.get_width(), image.get_height()], "caption": caption})
	_frame_index += 1
	return true


func _source_hashes() -> Dictionary:
	var paths := [
		"res://reports/next_stage/b01/beiming_qi_transfer_20261009/beiming_qi_transfer_capture.gd",
		"res://reports/next_stage/b01/beiming_qi_transfer_20261009/beiming_qi_transfer_capture.tscn",
		"res://reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.gd",
		"res://game/battle/world_sparring_candidate_factory.gd",
		"res://game/battle/world_sparring_mapper.gd",
		"res://game/battle/world_sparring_preflight_service.gd",
		"res://labs/combat_rt_lab/runtime/hit_rules.gd",
		"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
		"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
		"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
		"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
		"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
	]
	var hashes: Dictionary = {}
	for path: String in paths:
		hashes[path.trim_prefix("res://")] = _sha256(path)
	return hashes


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		file.close()
		return ""
	while not file.eof_reached():
		var chunk := file.get_buffer(65536)
		if chunk.is_empty():
			break
		if context.update(chunk) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode().to_lower()


func _finish(report: Dictionary) -> void:
	if is_instance_valid(_source_helper):
		_source_helper.free()
		_source_helper = null
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("could not write Beiming capture report")
	else:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
		report_file.close()
	print("B01_BEIMING_QI_TRANSFER_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
