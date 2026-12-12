extends Control
## Captures a multi-frame B01 Leiyin candidate sequence from Godot's live game viewport.

const CAPTURE_DIR := "res://reports/next_stage/b01/leiyin_walkthrough_20261008"
const REPORT_PATH := CAPTURE_DIR + "/capture_report.json"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const SCENARIO_ID := "rt.scenario.b01_jingang_leiyin_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_leiyin_contact_71904"
const LEIYIN_SKILL_ID := "rt.skill.world_candidate_leiyin_quan"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_leiyin_walkthrough_capture_20261008.gd",
	"res://reports/next_stage/b01/b01_jingang_leiyin_walkthrough_capture_20261008.tscn",
	"res://tests/unit/test_rt_b01_jingang_leiyin_contact.gd",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/scenarios.json",
	"res://labs/combat_lab/data/skills/leiyin_quan.json",
	"res://labs/combat_lab/data/loadouts/chen_yu_control.json",
	"res://labs/combat_lab/data/loadouts/boss_jingang.json",
	"res://labs/combat_lab/data/statuses/jingang_bufang.json",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd",
]

var _frames: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(CAPTURE_DIR))
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached Leiyin walkthrough session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if String(session.state.get("battle_id", "")) != BATTLE_ID \
			or String(session.state.get("scenario_id", "")) != SCENARIO_ID \
			or String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["fixed-seed detached Leiyin draft did not initialize"]})
		return
	var initial_player: Dictionary = session.state["actors"][PLAYER_ID]
	if not await _capture_frame(session, "01_draft", "Detached draft • seed 71904", {
		"offers": "5 / choose 3", "Chen Yu Qi": int(initial_player["stats"]["qi"]),
		"build": "4 slots • 2 copies per skill",
	}):
		return
	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var deck_state: Dictionary = player["deck_state"]
	var skills_by_instance: Dictionary = deck_state["skill_by_instance"]
	var leiyin_card_id := ""
	var selected: Array[String] = []
	for candidate_value in deck_state["candidates"]:
		var candidate_id := String(candidate_value)
		var skill_id := String(skills_by_instance.get(candidate_id, ""))
		if skill_id == LEIYIN_SKILL_ID and leiyin_card_id.is_empty():
			leiyin_card_id = candidate_id
			selected.append(candidate_id)
		elif selected.size() < 3:
			selected.append(candidate_id)
	if leiyin_card_id.is_empty() or selected.size() != 3:
		_finish({"success": false, "errors": ["seed 71904 did not offer Leiyin and two more candidate cards"]})
		return
	session._on_draft_confirmation(selected)
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["player and boss drafts did not reach action phase"]})
		return
	session._refresh()
	if not await _capture_frame(session, "02_action_ready", "Action ready • Leiyin selected", {
		"cards": "%d / 3" % selected.size(), "target": "Jin'gang", "copies": "2 per source skill",
	}):
		return
	var start_tick := int(session.state["combat_tick"])
	var player_qi_before := int(session.state["actors"][PLAYER_ID]["stats"]["qi"])
	var started := session._run_recorded_step([_command(session.state, PLAYER_ID,
		"play_prepared", {"card_instance_id": leiyin_card_id, "target_id": BOSS_ID},
		"leiyin_jingang_walkthrough")])
	if not bool(started.get("ok", false)):
		_finish({"success": false, "errors": started.get("diagnostics", [])})
		return
	session.state = started["state"]
	session._refresh()
	player = session.state["actors"][PLAYER_ID]
	var profile: Array[int] = [int(player["action_windup_ticks"]),
		int(player["action_active_ticks"]), int(player["action_recovery_ticks"])]
	if not await _capture_frame(session, "03_startup", "Leiyin startup", {
		"profile ticks": "%d / %d / %d" % [profile[0], profile[1], profile[2]],
		"Qi cost": "%d → %d" % [player_qi_before, int(player["stats"]["qi"])],
	}):
		return
	var hit_event: Dictionary = {}
	var effect_event: Dictionary = {}
	var toughness_event: Dictionary = {}
	for _tick_index in 20:
		var stepped := session._run_recorded_step([])
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if kind == "control_toughness_attempt" \
					and String(event.get("actor_id", "")) == BOSS_ID \
					and String(event.get("attacker_id", "")) == PLAYER_ID:
				toughness_event = event
				continue
			if String(event.get("attacker_id", "")) != PLAYER_ID \
					or String(event.get("target_id", "")) != BOSS_ID:
				continue
			match kind:
				"hit":
					if String(event.get("source", "")) == "melee":
						hit_event = event
				"skill_effect_resolved":
					if String(event.get("effect_kind", "")) == "stun":
						effect_event = event
		if not hit_event.is_empty():
			break
	if hit_event.is_empty() or effect_event.is_empty() or toughness_event.is_empty():
		_finish({"success": false, "errors": ["Leiyin contact or control-gate events were missing"]})
		return
	if not await _capture_frame(session, "04_contact", "Tick 14 • Leiyin contact", {
		"tick": int(hit_event.get("tick", -1)),
		"hit roll": "%d / %d" % [int(hit_event.get("roll", -1)), int(hit_event.get("hit_chance_bp", -1))],
		"damage": "%d HP" % int(hit_event.get("damage", -1)),
		"stun chance": "passed" if bool(effect_event.get("chance_passed", false)) else "failed",
		"outcome": "resisted" if not bool(effect_event.get("applied", true)) else "applied",
		"meter": "%d / %d" % [int(toughness_event.get("meter_after", -1)), int(toughness_event.get("threshold", -1))],
	}):
		return
	while int(session.state["combat_tick"]) < 30:
		var stepped := session._run_recorded_step([])
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
	var rng_before := _actor_rng_cursors(session.state)
	var boundary := session._run_recorded_step([])
	if not bool(boundary.get("ok", false)):
		_finish({"success": false, "errors": boundary.get("diagnostics", [])})
		return
	session.state = boundary["state"]
	var player_regen := _find_actor_event(boundary.get("events", []), "qi_regenerated", PLAYER_ID)
	var boss_regen := _find_actor_event(boundary.get("events", []), "qi_regenerated", BOSS_ID)
	var toughness_decay := _find_actor_event(boundary.get("events", []), "control_toughness_decayed", BOSS_ID)
	if int(hit_event.get("tick", -1)) != start_tick + 14 \
			or int(hit_event.get("roll", -1)) != 2259 \
			or not bool(effect_event.get("chance_passed", false)) \
			or bool(effect_event.get("applied", true)) \
			or int(toughness_event.get("meter_after", -1)) != 40 \
			or int(player_regen.get("amount", -1)) != 6 \
			or int(boss_regen.get("amount", -1)) != 4 \
			or int(toughness_decay.get("meter_after", -1)) != 25 \
			or _actor_rng_cursors(session.state) != rng_before:
		_finish({"success": false, "errors": ["viewport trace diverged from the focused reducer result"]})
		return
	session._refresh()
	var player_after: Dictionary = session.state["actors"][PLAYER_ID]
	var boss_after: Dictionary = session.state["actors"][BOSS_ID]
	if not await _capture_frame(session, "05_tick_30", "Tick 30 • source cadence", {
		"Qi change": "+%d player / +%d boss" % [int(player_regen.get("amount", -1)), int(boss_regen.get("amount", -1))],
		"player Qi": int(player_after["stats"]["qi"]),
		"toughness": "%d → %d" % [int(toughness_event.get("meter_after", -1)), int(boss_after.get("control_toughness_meter", -1))],
		"decay": int(toughness_decay.get("decay", -1)),
	}):
		return
	_finish({
		"schema": "jianghu.b01.leiyin_walkthrough_capture.v1",
		"success": true,
		"captured_date": "2026-10-08",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture",
		"candidate_only": true,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": 71904,
		"topology_gate": "blocked_pending_authoritative_portal_endpoints_and_inner_wall_geometry",
		"source_policy": {"legacy_turn_ticks": int(session.state["ruleset"].get("legacy_turn_ticks", 0))},
		"source_action": {"source_skill_id": "skill.fist.leiyin_quan",
			"action_profile_ticks": profile, "start_tick": start_tick,
			"qi_before": player_qi_before, "qi_after_cost": int(session.state["actors"][PLAYER_ID]["stats"]["qi"]),
			"hit_event": hit_event, "stun_effect_event": effect_event,
			"control_toughness_attempt": toughness_event},
		"source_turn_boundary": {"tick": int(toughness_decay.get("tick", -1)),
			"player_qi_regenerated": int(player_regen.get("amount", -1)),
			"jingang_qi_regenerated": int(boss_regen.get("amount", -1)),
			"jingang_toughness_decay": int(toughness_decay.get("decay", -1)),
			"meter_after": int(toughness_decay.get("meter_after", -1)),
			"rng_unchanged": true},
		"frames": _frames,
		"source_sha256": _source_hashes(),
		"limits": [
			"This is one scripted fixed-seed card contact on an open detached 3x3 candidate board.",
			"The successful 95% stun roll is resisted by the source boss control-toughness gate.",
			"The selected 30-tick Qi and toughness cadence is an unvalidated starting tuning.",
			"The footage does not establish legacy timing equivalence, balance, full-fight behavior, or source arena geometry.",
			"B01 world entry and B02 stay closed pending authoritative portal endpoints and inner-wall geometry."
		]
	})


func _capture_frame(session: RtBattleSession, slug: String, headline: String, fields: Dictionary) -> bool:
	var old_caption := get_node_or_null("WalkthroughEvidenceCaption")
	if old_caption != null:
		old_caption.free()
	var old_backing := get_node_or_null("WalkthroughEvidenceBacking")
	if old_backing != null:
		old_backing.free()
	var is_draft := slug == "01_draft"
	var caption_position := Vector2(14.0, 258.0) if is_draft else Vector2(462.0, 116.0)
	var caption_size := Vector2(310.0, 54.0) if is_draft else Vector2(170.0, 150.0)
	var backing := ColorRect.new()
	backing.name = "WalkthroughEvidenceBacking"
	backing.position = caption_position
	backing.size = caption_size
	backing.color = Color(0.035, 0.04, 0.035, 0.94)
	backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(backing)
	var caption := Label.new()
	caption.name = "WalkthroughEvidenceCaption"
	caption.position = caption_position + Vector2(6.0, 4.0)
	caption.size = caption_size - Vector2(12.0, 8.0)
	caption.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	caption.add_theme_font_size_override("font_size", 8 if not is_draft else 9)
	caption.add_theme_color_override("font_color", Color(0.88, 0.95, 0.9))
	var lines: Array[String] = [headline]
	for key_value in fields.keys():
		lines.append("%s: %s" % [String(key_value).replace("_", " "), str(fields[key_value])])
	caption.text = "\n".join(lines)
	add_child(caption)
	session._refresh()
	await RenderingServer.frame_post_draw
	var image := session.get_viewport().get_texture().get_image()
	var relative_path := "%s/%s.png" % [CAPTURE_DIR, slug]
	var absolute_path := ProjectSettings.globalize_path(relative_path)
	var error := image.save_png(absolute_path)
	if error != OK:
		_finish({"success": false, "errors": ["could not save Godot ViewportTexture frame " + slug]})
		return false
	_frames.append({"path": relative_path.trim_prefix("res://"),
		"sha256": _sha256(relative_path), "resolution": [image.get_width(), image.get_height()],
		"headline": headline, "fields": fields})
	return true


func _find_actor_event(events: Array, kind: String, actor_id: String) -> Dictionary:
	for event_value in events:
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == kind and String(event.get("actor_id", "")) == actor_id:
			return event
	return {}


func _actor_rng_cursors(state: Dictionary) -> Dictionary:
	var cursors: Dictionary = {}
	for actor_id_value in state.get("actors", {}).keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var actor_cursors: Dictionary = {}
		for field: String in ["deck_rng_cursor", "hit_rng_cursor", "effect_rng_cursor"]:
			if actor.has(field):
				actor_cursors[field] = String(actor[field])
		cursors[actor_id] = actor_cursors
	return cursors


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary, request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual", "kind": kind, "payload": payload}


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
		var chunk := file.get_buffer(65536)
		if chunk.is_empty():
			break
		if context.update(chunk) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode().to_lower()


func _finish(report: Dictionary) -> void:
	var output_dir := ProjectSettings.globalize_path(CAPTURE_DIR)
	DirAccess.make_dir_recursive_absolute(output_dir)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file != null:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_LEIYIN_WALKTHROUGH_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
