extends Control
## Captures every tick of the fixed-seed four-skill baseline duel.

const CAPTURE_DIR := "res://reports/next_stage/b01/baseline_full_duel_current_art_20261009"
const FRAME_DIR := "user://b01_jingang_baseline_full_duel_current_art_20261009"
const REPORT_PATH := CAPTURE_DIR + "/capture_report.json"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1"
const SCENARIO_ID := "rt.scenario.b01_jingang_baseline_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_baseline_detached_71904"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const BASELINE_SKILLS := [
	"rt.skill.world_candidate_hengsao_qianjun",
	"rt.skill.world_candidate_hantan_zhang",
	"rt.skill.world_candidate_liuye_feidao",
	"rt.skill.world_candidate_pofeng_dao",
]
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_baseline_current_art_capture_20261009.gd",
	"res://reports/next_stage/b01/b01_jingang_baseline_current_art_capture_20261009.tscn",
	"res://tests/unit/test_rt_b01_jingang_baseline_detached_duel.gd",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_baseline_candidate_v1/scenarios.json",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/presentation/board_canvas.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/skeleton_lab/assets/sprites/chen_yu.png",
	"res://labs/skeleton_lab/assets/sprites/chen_yu_attack.png",
	"res://labs/skeleton_lab/assets/sprites/chen_yu_hit.png",
	"res://labs/skeleton_lab/assets/sprites/chen_yu_down.png",
	"res://labs/skeleton_lab/assets/sprites/jingang_zunzhe.png",
	"res://labs/skeleton_lab/assets/sprites/jingang_zunzhe_attack.png",
	"res://labs/skeleton_lab/assets/sprites/jingang_zunzhe_hit.png",
	"res://labs/skeleton_lab/assets/sprites/jingang_zunzhe_down.png",
]

var _frame_index := 0
var _capture_failure := ""
var _keyframes: Array[Dictionary] = []
var _event_counts := {"action_started": 0, "hit": 0, "miss": 0,
	"qi_regenerated": 0, "control_toughness_decayed": 0}
var _damage_by_attacker := {PLAYER_ID: 0, BOSS_ID: 0}
var _first_action_captured := false
var _first_hit_captured := false
var _first_qi_captured := false
var _midpoint_captured := false


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(CAPTURE_DIR))
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(FRAME_DIR))
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached baseline full-duel session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if String(session.state.get("battle_id", "")) != BATTLE_ID \
			or String(session.state.get("scenario_id", "")) != SCENARIO_ID \
			or String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["fixed-seed baseline candidate draft did not initialize"]})
		return
	if not session.qinghe_spar_art:
		_finish({"success": false, "errors": ["current-art duel capture requires qinghe_spar_art presentation"]})
		return
	var opening_state: Dictionary = session.state
	var source_turn_ticks := int(opening_state.get("ruleset", {}).get("legacy_turn_ticks", 0))
	var player_qi_regen := int(opening_state["actors"][PLAYER_ID].get("qi_regen_per_legacy_turn", -1))
	var boss_qi_regen := int(opening_state["actors"][BOSS_ID].get("qi_regen_per_legacy_turn", -1))
	var boss_toughness: Dictionary = opening_state["actors"][BOSS_ID].get(
		"control_toughness_profile", {})
	if source_turn_ticks != 30 or player_qi_regen != 6 or boss_qi_regen != 4 \
			or int(boss_toughness.get("decay_per_legacy_turn", -1)) != 15:
		_finish({"success": false, "errors": ["selected 30 RT tick source-turn candidate policy did not initialize"]})
		return
	var player_copies := _copies_by_skill(opening_state["actors"][PLAYER_ID])
	var boss_copies := _copies_by_skill(opening_state["actors"][BOSS_ID])
	if player_copies.size() != BASELINE_SKILLS.size() \
			or boss_copies.size() != 1 or int(boss_copies.values()[0]) != 2:
		_finish({"success": false, "errors": ["the detached source decks do not match the selected two-copy policy"]})
		return
	for skill_id: String in BASELINE_SKILLS:
		if int(player_copies.get(skill_id, 0)) != 2:
			_finish({"success": false, "errors": ["baseline source skill does not have two candidate card copies: " + skill_id]})
			return
	if not await _capture_frame(session, "Detached draft • seed 71904", "draft", true):
		return
	var drafted := session._run_recorded_step(_draft_commands(session.state, "opening"))
	if not bool(drafted.get("ok", false)):
		_finish({"success": false, "errors": drafted.get("diagnostics", [])})
		return
	session.state = drafted["state"]
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["opening draft did not reach action phase"]})
		return
	var automatic := session._run_recorded_step([_command(session.state, PLAYER_ID,
		"set_mode", {"mode": "auto"}, "b01_baseline_full_duel_auto")])
	if not bool(automatic.get("ok", false)):
		_finish({"success": false, "errors": automatic.get("diagnostics", [])})
		return
	session.state = automatic["state"]
	if not await _capture_frame(session, "Auto policy • full detached duel", "action_start", false):
		return
	var tick_limit := int(session.state.get("combat_tick_limit", 0))
	var start_state_hash := StateHash.of(session.state)
	for _tick_index in tick_limit:
		if not String(session.state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(session.state.get("phase", "")) == "draft":
			var draft_tick := int(session.state.get("combat_tick", 0))
			var draft_keyframe := "periodic_draft_tick_%d" % draft_tick
			if not await _capture_frame(session,
				"Periodic draft • RT tick %d" % draft_tick, draft_keyframe, true):
				return
			commands = _draft_commands(session.state, "periodic")
			if commands.is_empty():
				_finish({"success": false, "errors": ["periodic draft had no pending actor"]})
				return
		var stepped := session._run_recorded_step(commands)
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		var keyframe := ""
		var overlay := "AUTO DUEL • RT TICK %d" % int(session.state["combat_tick"])
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if _event_counts.has(kind):
				_event_counts[kind] = int(_event_counts[kind]) + 1
			if kind == "hit":
				var attacker_id := String(event.get("attacker_id", ""))
				if _damage_by_attacker.has(attacker_id):
					_damage_by_attacker[attacker_id] = int(_damage_by_attacker[attacker_id]) \
						+ int(event.get("damage", 0))
			if kind == "hit" and not _first_hit_captured:
				_first_hit_captured = true
				keyframe = "first_hit"
				overlay = "FIRST SOURCE HIT • TICK %d" % int(event.get("tick", -1))
			if kind == "qi_regenerated" and not _first_qi_captured:
				_first_qi_captured = true
				keyframe = "first_source_turn_qi"
				overlay = "SOURCE TURN QI • TICK %d" % int(event.get("tick", -1))
		if not _first_action_captured and int(_event_counts["action_started"]) > 0:
			_first_action_captured = true
			if keyframe.is_empty():
				keyframe = "first_action"
		if not _midpoint_captured and int(session.state.get("combat_tick", 0)) >= 1200:
			_midpoint_captured = true
			keyframe = "midpoint"
		if not String(session.state.get("terminal_result", "")).is_empty():
			keyframe = "terminal"
			overlay = "%s • TICK %d" % [String(session.state["terminal_result"]).to_upper(),
				int(session.state["combat_tick"])]
		if not await _capture_frame(session, overlay, keyframe, false):
			return
	var terminal := String(session.state.get("terminal_result", ""))
	var final_hash := StateHash.of(session.state)
	var player_final: Dictionary = session.state["actors"][PLAYER_ID]
	var boss_final: Dictionary = session.state["actors"][BOSS_ID]
	if terminal.is_empty() or final_hash.is_empty():
		_finish({"success": false, "errors": ["the auto duel did not produce a terminal state hash"]})
		return
	if int(session.state["combat_tick"]) != 2437 or terminal != "defeat" \
			or int(player_final["stats"]["hp"]) != 0 or int(boss_final["stats"]["hp"]) != 193 \
			or int(_event_counts["action_started"]) != 115 \
			or int(_event_counts["hit"]) != 113 or int(_event_counts["miss"]) != 27 \
			or int(_event_counts["qi_regenerated"]) != 17 \
			or int(_damage_by_attacker[PLAYER_ID]) != 87 \
			or int(_damage_by_attacker[BOSS_ID]) != 133 \
			or final_hash != "9fb47824cfddbddaee6988eb3985cc8c6f659783b4f2c235cbb255f842b0110c":
		_finish({"success": false, "errors": ["viewport auto trace diverged from the reducer playtest result"]})
		return
	var frames_path := ProjectSettings.globalize_path(FRAME_DIR)
	_finish({
		"schema": "jianghu.b01.baseline_full_duel_capture.v2",
		"success": true,
		"captured_date": "2026-10-09",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture per RT tick",
		"candidate_only": true,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": 71904,
		"source_topology_gate": "blocked_pending_authoritative_portal_endpoints_and_inner_wall_geometry",
		"presentation_profile": "qinghe_spar_art",
		"actor_visual_mapping": {
			PLAYER_ID: "Chen Yu: existing Qinghe idle, attack, hit and down sprite set",
			BOSS_ID: "Jin'gang Zunzhe: dedicated idle, attack, hit and down sprite set"
		},
		"player_control": "auto",
		"deck_copies_per_unique_source_skill": 2,
		"deck_mapping": {"unique_source_skills": BASELINE_SKILLS,
			"copies_per_source_skill": 2},
		"source_turn_policy": {"ticks_per_legacy_turn": source_turn_ticks,
			"player_qi_regen": player_qi_regen,
			"boss_qi_regen": boss_qi_regen,
			"boss_toughness_profile": boss_toughness},
		"result": {"terminal": terminal, "tick": int(session.state["combat_tick"]),
			"player_hp": int(player_final["stats"]["hp"]),
			"boss_hp": int(boss_final["stats"]["hp"]),
			"boss_max_hp": int(boss_final["stats"]["hp_max"]),
			"event_counts": _event_counts,
			"damage_by_attacker": _damage_by_attacker,
			"start_state_hash": start_state_hash,
			"final_state_hash": final_hash},
		"viewport_recording": {"raw_frame_directory": frames_path,
			"frame_pattern": "frame_%05d.jpg", "frame_rate": 30,
			"frames_per_simulation_tick": 1, "frame_count": _frame_index,
			"duration_at_30fps_seconds": snappedf(float(_frame_index) / 30.0, 0.001)},
		"keyframes": _keyframes,
		"source_sha256": _source_hashes(),
		"limits": [
			"This is the selected automatic policy on one fixed-seed detached 3x3 candidate duel, not a human-input playtest.",
			"Chen Yu is defeated at tick 2437 with Jin'gang at 193/280 HP; the result does not establish player-controlled balance.",
			"This build has no Leiyin card; it does not exercise a Jin'gang control-toughness attempt.",
			"The candidate deck, timing, Qi and toughness cadence, poise and open board are not source arena or balance claims.",
			"Current art uses the existing static per-state 32x48 sprite images; it does not capture animated production motion.",
			"B01 world entry and B02 remain closed pending authoritative portal endpoints and inner-wall geometry."
		]
	})


func _capture_frame(session: RtBattleSession, overlay: String, keyframe_name: String,
		is_draft: bool) -> bool:
	var caption := get_node_or_null("CaptureCaption") as Label
	var backing := get_node_or_null("CaptureCaptionBacking") as ColorRect
	if caption == null or backing == null:
		backing = ColorRect.new()
		backing.name = "CaptureCaptionBacking"
		backing.color = Color(0.035, 0.04, 0.035, 0.94)
		backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(backing)
		caption = Label.new()
		caption.name = "CaptureCaption"
		caption.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		caption.add_theme_color_override("font_color", Color(0.9, 0.96, 0.9))
		add_child(caption)
	if is_draft:
		backing.position = Vector2(14.0, 258.0)
		backing.size = Vector2(310.0, 52.0)
		caption.position = backing.position + Vector2(6.0, 4.0)
		caption.size = backing.size - Vector2(12.0, 8.0)
		caption.add_theme_font_size_override("font_size", 9)
	else:
		backing.position = Vector2(462.0, 116.0)
		backing.size = Vector2(170.0, 84.0)
		caption.position = backing.position + Vector2(6.0, 4.0)
		caption.size = backing.size - Vector2(12.0, 8.0)
		caption.add_theme_font_size_override("font_size", 8)
	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var boss: Dictionary = session.state["actors"][BOSS_ID]
	caption.text = "%s\nChen Yu %d / %d\nJin'gang %d / %d" % [overlay,
		int(player["stats"]["hp"]), int(player["stats"]["hp_max"]),
		int(boss["stats"]["hp"]), int(boss["stats"]["hp_max"])]
	session._refresh()
	await RenderingServer.frame_post_draw
	var image := session.get_viewport().get_texture().get_image()
	var frame_path := "%s/frame_%05d.jpg" % [FRAME_DIR, _frame_index]
	var absolute_frame_path := ProjectSettings.globalize_path(frame_path)
	if image.save_jpg(absolute_frame_path, 0.82) != OK:
		_capture_failure = "could not save viewport frame %d" % _frame_index
		_finish({"success": false, "errors": [_capture_failure]})
		return false
	if not keyframe_name.is_empty():
		var png_path := "%s/%s.png" % [CAPTURE_DIR, keyframe_name]
		if image.save_png(ProjectSettings.globalize_path(png_path)) != OK:
			_capture_failure = "could not save keyframe %s" % keyframe_name
			_finish({"success": false, "errors": [_capture_failure]})
			return false
		_keyframes.append({"name": keyframe_name, "tick": int(session.state["combat_tick"]),
			"path": png_path.trim_prefix("res://"), "sha256": _sha256(png_path),
			"resolution": [image.get_width(), image.get_height()], "overlay": overlay})
	_frame_index += 1
	return true


func _draft_commands(state: Dictionary, request_prefix: String) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id_value in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var deck_state: Dictionary = actor["deck_state"]
		var candidates: Array = deck_state.get("candidates", [])
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		var selected_skills: Dictionary = {}
		for card_id_value in candidates:
			var card_id := String(card_id_value)
			var skill_id := String(skill_by_instance.get(card_id, ""))
			if not selected_skills.has(skill_id) and selected.size() < maximum:
				selected.append(card_id)
				selected_skills[skill_id] = true
		for card_id_value in candidates:
			var card_id := String(card_id_value)
			if selected.size() >= maximum:
				break
			if not selected.has(card_id):
				selected.append(card_id)
		if not selected.is_empty():
			commands.append(_command(state, actor_id, "draft_commit",
				{"card_instance_ids": selected}, "%s_%s_%d" % [request_prefix,
				actor_id, int(state.get("combat_tick", 0))]))
	return commands


func _copies_by_skill(actor: Dictionary) -> Dictionary:
	var counts: Dictionary = {}
	var skill_by_instance: Dictionary = actor.get("deck_state", {}).get("skill_by_instance", {})
	for instance_id_value in skill_by_instance.keys():
		var skill_id := String(skill_by_instance[instance_id_value])
		counts[skill_id] = int(counts.get(skill_id, 0)) + 1
	return counts


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}


func _source_hashes() -> Dictionary:
	var hashes: Dictionary = {}
	for path: String in SOURCE_PATHS:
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
		var block := file.get_buffer(65536)
		if block.is_empty():
			break
		if context.update(block) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode().to_lower()


func _finish(report: Dictionary) -> void:
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file != null:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_JINGANG_BASELINE_FULL_DUEL_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)

