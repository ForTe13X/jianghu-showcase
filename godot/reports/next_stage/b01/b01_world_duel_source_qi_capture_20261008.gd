extends Node
## Godot in-game evidence for the exact B01 duel's owner-selected source Qi cadence.

const OUTPUT_DIR := "res://reports/next_stage/b01/world_duel_source_qi_20261008"
const OUTPUT_REPORT := OUTPUT_DIR + "/capture_report.json"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const SCENARIO_ID := "rt.scenario.b01_world_duel_baseline_hold_timing"
const BATTLE_ID := "rt.battle.b01_source_qi_game_capture"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const WORLD_SEED := 71000
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")

var _session: RtBattleSession
var _captures: Array[Dictionary] = []
var _errors: Array[String] = []
var _turn_record: Dictionary = {}
var _candidate_content_hash := ""


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var started_msec := Time.get_ticks_msec()
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(OUTPUT_DIR))
	_session = get_parent().get_node_or_null("Playtest") as RtBattleSession
	if _session == null:
		_finish(started_msec, "detached B01 duel presentation was not found")
		return
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content) != TYPE_DICTIONARY:
		_finish(started_msec, "current B01 duel candidate content did not load")
		return
	_candidate_content_hash = String(content.get("content_hash", ""))
	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, WORLD_SEED)
	if typeof(state_value) != TYPE_DICTIONARY:
		_finish(started_msec, "the exact B01 hold-timing scenario did not initialize")
		return
	var state: Dictionary = state_value
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	state["next_draft_tick"] = 600
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		state["actors"][actor_id]["control_mode"] = "manual"
		state["actors"][actor_id]["stats"]["qi"] = 10
	_set_state(state)
	_set_evidence(
		"Chen Yu and the Qinghe rival use the source Qi values in the detached 1v1.",
		"B01 CANDIDATE  •  30 RT TICKS / SOURCE TURN  •  SEED 71000")
	var cursor_before := _rng_cursors(state)
	state["combat_tick"] = 29
	var pre_boundary := BattleStep.step(state, [])
	if not bool(pre_boundary.get("ok", false)):
		_finish(started_msec, "pre-boundary action tick failed: %s" % str(pre_boundary.get("diagnostics", [])))
		return
	state = pre_boundary["state"]
	if int(state.get("combat_tick", -1)) != 30:
		_finish(started_msec, "pre-boundary step did not reach tick 30")
		return
	_set_state(state)
	_set_evidence(
		"At tick 29 the source boundary has not run; both candidate Qi values remain 10.",
		"B01 T30  •  QI 10 / 10  •  UPDATE PENDING")
	await _capture("qi_tick_30_before.png", "candidate state immediately before the tick-30 boundary", state)
	var boundary := BattleStep.step(state, [])
	if not bool(boundary.get("ok", false)):
		_finish(started_msec, "tick-30 source-turn step failed: %s" % str(boundary.get("diagnostics", [])))
		return
	state = boundary["state"]
	var player: Dictionary = state["actors"][PLAYER_ID]
	var rival: Dictionary = state["actors"][RIVAL_ID]
	var player_event := _find_event(boundary.get("events", []), "qi_regenerated", PLAYER_ID)
	var rival_event := _find_event(boundary.get("events", []), "qi_regenerated", RIVAL_ID)
	if int(player["stats"]["qi"]) != 16 or int(rival["stats"]["qi"]) != 15 \
			or int(player_event.get("amount", -1)) != 6 \
			or int(rival_event.get("amount", -1)) != 5 \
			or _rng_cursors(state) != cursor_before:
		_finish(started_msec, "tick-30 source Qi amounts or RNG cursor invariants did not match")
		return
	_turn_record = {
		"boundary_tick": 30,
		"state_tick_after_step": int(state["combat_tick"]),
		"actors": {
			PLAYER_ID: {"source_qi_per_turn": 6, "qi_before": 10,
				"regenerated": int(player_event["amount"]), "qi_after": int(player["stats"]["qi"])},
			RIVAL_ID: {"source_qi_per_turn": 5, "qi_before": 10,
				"regenerated": int(rival_event["amount"]), "qi_after": int(rival["stats"]["qi"])},
		},
		"rng_cursors_unchanged": true,
		"events": [player_event, rival_event],
	}
	_set_state(state)
	_set_evidence(
		"Chen Yu: 10 to 16 Qi (+6). Qinghe rival: 10 to 15 Qi (+5).",
		"B01 T30  •  CHEN YU +6 QI  •  RIVAL +5 QI  •  RNG UNCHANGED")
	await _capture("qi_tick_30_after.png", "tick-30 source Qi regeneration rendered in the Godot duel viewport", state)
	_finish(started_msec, "")


func _set_state(state: Dictionary) -> void:
	_session.state = state
	_session._refresh()


func _set_evidence(detail: String, hud_text: String) -> void:
	_session.status_label.text = hud_text
	_session.objective_label.text = detail
	_session.compact_info.text = ""


func _rng_cursors(state: Dictionary) -> Dictionary:
	var cursors: Dictionary = {}
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		var actor: Dictionary = state["actors"][actor_id]
		cursors[actor_id] = {
			"deck": String(actor.get("deck_rng_cursor", "")),
			"hit": String(actor.get("hit_rng_cursor", "")),
			"effect": String(actor.get("effect_rng_cursor", "")),
		}
	return cursors


func _find_event(events: Array, kind: String, actor_id: String) -> Dictionary:
	for event_value: Variant in events:
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == kind \
				and String(event.get("actor_id", "")) == actor_id:
			return event
	return {}


func _capture(filename: String, stage: String, state: Dictionary) -> void:
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if image == null or image.get_width() != 1280 or image.get_height() != 720:
		_errors.append("Godot viewport capture was not 1280x720 at %s" % stage)
		return
	var path := OUTPUT_DIR + "/" + filename
	var absolute_path := ProjectSettings.globalize_path(path)
	var save_error := image.save_png(absolute_path)
	if save_error != OK:
		_errors.append("Godot viewport capture failed at %s: %s" % [stage, error_string(save_error)])
		return
	_captures.append({
		"file": path.trim_prefix("res://"),
		"stage": stage,
		"tick": int(state.get("combat_tick", -1)),
		"phase": String(state.get("phase", "")),
		"resolution": [image.get_width(), image.get_height()],
		"sha256": _sha256(absolute_path),
	})


func _finish(started_msec: int, error: String) -> void:
	if not error.is_empty():
		_errors.append(error)
	var report := {
		"schema": "jianghu.b01.world_duel_source_qi_capture.v1",
		"engine": Engine.get_version_info(),
		"candidate_only": true,
		"capture_method": "Godot game-side ViewportTexture",
		"simulation": "RtBattleFactory.begin + RtBattleStep.step",
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"content_hash": _candidate_content_hash,
		"world_seed": WORLD_SEED,
		"legacy_turn_ticks": 30,
		"source_turn": _turn_record,
		"captures": _captures,
		"limitations": [
			"Scripted detached candidate state; not ordinary human input or balance evidence.",
			"The 3x3 fixture is not source arena geometry; portal endpoints and inner walls remain blocked.",
			"No world entry, canonical save, settlement, or reward path ran.",
			"B01 world entry and B02 remain closed.",
		],
		"elapsed_seconds": (Time.get_ticks_msec() - started_msec) / 1000.0,
		"errors": _errors,
	}
	var output_path := ProjectSettings.globalize_path(OUTPUT_REPORT)
	var file := FileAccess.open(output_path, FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(report, "\t") + "\n")
	else:
		_errors.append("could not write the source Qi capture report")
	print(JSON.stringify(report, "\t"))
	get_tree().quit(1 if not _errors.is_empty() else 0)


func _sha256(path: String) -> String:
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		return ""
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	while not file.eof_reached():
		var block := file.get_buffer(1024 * 1024)
		if block.is_empty():
			break
		context.update(block)
	return context.finish().hex_encode()
