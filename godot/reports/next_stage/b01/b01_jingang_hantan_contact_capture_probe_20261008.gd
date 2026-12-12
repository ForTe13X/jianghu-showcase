extends Control
## Drives Chen Yu's source Hantan card against Jin'gang and captures the live Godot viewport.

const SCREENSHOT_PATH := "res://reports/next_stage/b01/b01_jingang_hantan_contact_20261008.png"
const REPORT_PATH := "res://reports/next_stage/b01/b01_jingang_hantan_contact_capture_20261008.json"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const HANTAN_SKILL_ID := "rt.skill.world_candidate_hantan_zhang"
const BATTLE_ID := "rt.battle.b01_hantan_jingang_matchup_71903"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_hantan_contact_capture_probe_20261008.gd",
	"res://reports/next_stage/b01/b01_jingang_hantan_contact_capture_probe_20261008.tscn",
	"res://tests/unit/test_rt_b01_jingang_hantan_contact.gd",
	"res://labs/combat_rt_lab/demo/rt_b01_jingang_source_statline.tscn",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/scenarios.json",
	"res://labs/combat_lab/data/skills/hantan_zhang.json",
	"res://labs/combat_lab/data/skills/pudao_kan.json",
	"res://labs/combat_lab/data/loadouts/chen_yu.json",
	"res://labs/combat_lab/data/loadouts/boss_jingang.json",
	"res://labs/combat_lab/data/statuses/jingang_bufang.json",
	"res://labs/combat_lab/data/mindlaws/huiyan_jue.json",
	"res://labs/combat_lab/data/encounters/pareto_boss_elemental.json",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/deck_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd",
]


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached Jin'gang battle session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if String(session.state.get("battle_id", "")) != BATTLE_ID:
		_finish({"success": false, "errors": ["the preview battle ID does not match the fixed-seed reducer test"]})
		return
	if String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["the detached source-statline scenario did not open its draft"]})
		return
	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var player_deck: Dictionary = player["deck_state"]
	var player_skills: Dictionary = player_deck["skill_by_instance"]
	var hantan_card_id := ""
	for candidate_value in player_deck["candidates"]:
		var candidate_id := String(candidate_value)
		if String(player_skills.get(candidate_id, "")) == HANTAN_SKILL_ID:
			hantan_card_id = candidate_id
			break
	if hantan_card_id.is_empty():
		_finish({"success": false, "errors": ["the source Hantan slot is not offered for seed 71903"]})
		return
	session._on_draft_confirmation([hantan_card_id])
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["player and NPC drafts did not reach the action phase"]})
		return
	player = session.state["actors"][PLAYER_ID]
	var start_tick := int(session.state["combat_tick"])
	var start_result := session._run_recorded_step([{
		"schema_version": 1,
		"battle_id": BATTLE_ID,
		"delivery_tick": start_tick,
		"seq": int(player["last_command_seq"]) + 1,
		"request_id": "hantan_jingang_viewport_contact",
		"actor_id": PLAYER_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": hantan_card_id, "target_id": BOSS_ID},
	}])
	if not bool(start_result.get("ok", false)):
		_finish({"success": false, "errors": start_result.get("diagnostics", [])})
		return
	session.state = start_result["state"]
	session._refresh()
	player = session.state["actors"][PLAYER_ID]
	var player_profile: Array[int] = [int(player["action_windup_ticks"]),
		int(player["action_active_ticks"]), int(player["action_recovery_ticks"])]
	var boss_before: Dictionary = session.state["actors"][BOSS_ID]
	var boss_hp_before := int(boss_before["stats"]["hp"])
	var boss_poise_before := int(boss_before["stats"]["poise"])
	var hit_event: Dictionary = {}
	var effect_event: Dictionary = {}
	var delay_event: Dictionary = {}
	for _tick_index in 24:
		var stepped := session._run_recorded_step([])
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var event_kind := String(event.get("kind", ""))
			if event_kind == "action_window_delayed":
				if String(event.get("actor_id", "")) == BOSS_ID:
					delay_event = event
				continue
			if String(event.get("attacker_id", "")) != PLAYER_ID \
					or String(event.get("target_id", "")) != BOSS_ID:
				continue
			match event_kind:
				"hit":
					if String(event.get("source", "")) == "melee":
						hit_event = event
				"skill_effect_resolved":
					if String(event.get("effect_kind", "")) == "action_delay":
						effect_event = event
		if not hit_event.is_empty():
			break
	if hit_event.is_empty() or effect_event.is_empty() or delay_event.is_empty():
		_finish({"success": false, "errors": ["the Hantan contact, chill result, or action-delay event was missing"],
			"hit_event": hit_event, "effect_event": effect_event, "delay_event": delay_event})
		return
	var boss_after: Dictionary = session.state["actors"][BOSS_ID]
	var boss_hp_after := int(boss_after["stats"]["hp"])
	var boss_poise_after := int(boss_after["stats"]["poise"])
	var current_action_ready_tick := int(boss_after["action_start_tick"]) \
		+ int(boss_after["action_windup_ticks"]) + int(boss_after["action_active_ticks"]) \
		+ int(boss_after["action_recovery_ticks"])
	if int(hit_event.get("tick", -1)) != 16 or int(hit_event.get("roll", -1)) != 2161 \
			or not bool(effect_event.get("applied", false)) \
			or int(delay_event.get("until_tick", -1)) != current_action_ready_tick + 60:
		_finish({"success": false, "errors": ["viewport result diverged from the deterministic reducer test"],
			"hit_event": hit_event, "effect_event": effect_event, "delay_event": delay_event})
		return
	session._refresh()
	_add_evidence_caption(hit_event, effect_event, current_action_ready_tick, delay_event)
	await RenderingServer.frame_post_draw
	var image := session.get_viewport().get_texture().get_image()
	var save_error := image.save_png(ProjectSettings.globalize_path(SCREENSHOT_PATH))
	if save_error != OK:
		_finish({"success": false, "errors": ["could not save the live ViewportTexture screenshot"]})
		return
	var report := {
		"schema": "jianghu.b01.jingang_hantan_contact_capture.v1",
		"success": true,
		"captured_date": "2026-10-08",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture",
		"candidate_only": true,
		"scenario_id": String(session.state["scenario_id"]),
		"battle_id": String(session.state["battle_id"]),
		"seed": 71903,
		"content_hash": String(session.state.get("content_hash", "")),
		"board": session.state["board"]["terrain"],
		"topology_gate": "blocked_pending_authoritative_portal_endpoints_and_inner_wall_geometry",
		"source_action": {
			"actor_id": PLAYER_ID,
			"skill_id": HANTAN_SKILL_ID,
			"card_instance_id": hantan_card_id,
			"source_speed": int(player["stats"]["speed"]),
			"profile_ticks": player_profile,
			"start_tick": start_tick,
			"hit_event": hit_event,
			"effect_event": effect_event,
		},
		"target": {
			"actor_id": BOSS_ID,
			"source_actor": "Jin'gang Venerable",
			"hp_before": boss_hp_before,
			"hp_after": boss_hp_after,
			"poise_before": boss_poise_before,
			"poise_after": boss_poise_after,
			"control_toughness_meter": int(boss_after.get("control_toughness_meter", -1)),
			"current_action": {
				"skill_id": String(boss_after["deck_state"]["skill_by_instance"].get(
					String(boss_after.get("action_card_instance_id", "")), "")),
				"phase_at_contact": String(boss_after.get("action_phase", "")),
				"start_tick": int(boss_after.get("action_start_tick", -1)),
				"ready_tick": current_action_ready_tick,
			},
			"future_action_delay": delay_event,
			"action_delay_until_tick": int(boss_after.get("action_delay_until_tick", -1)),
		},
		"candidate_effect": {
			"kind": "action_delay",
			"duration_ticks": 60,
			"chance_bp": int(effect_event.get("chance_bp", -1)),
			"effect_applied": bool(effect_event.get("applied", false)),
			"delay_begin_tick": current_action_ready_tick,
			"delay_until_tick": int(delay_event.get("until_tick", -1)),
		},
		"screenshot": {
			"path": SCREENSHOT_PATH.trim_prefix("res://"),
			"resolution": [image.get_width(), image.get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": _source_hashes(),
		"limits": [
			"This is one scripted deterministic candidate card action on an open detached 3x3 board.",
			"The source card is invoked through the reducer; the NPC policy did not autonomously choose Hantan Zhang.",
			"The delay applies after Jin'gang's already-running Pudaokan action; it does not cancel that action.",
			"No legacy timing equivalence, balance, source arena topology, world entry, save, settlement or reward is established.",
		],
	}
	_finish(report)


func _add_evidence_caption(hit: Dictionary, effect: Dictionary, ready_tick: int,
		delay: Dictionary) -> void:
	var caption := Label.new()
	caption.name = "ContactEvidence"
	caption.position = Vector2(465.0, 145.0)
	caption.size = Vector2(175.0, 150.0)
	caption.autowrap_mode = TextServer.AUTOWRAP_OFF
	caption.add_theme_font_size_override("font_size", 10)
	caption.add_theme_color_override("font_color", Color(0.82, 0.93, 0.86))
	caption.text = "RT candidate: Hantan Zhang\nTick %d | roll %d/8100\nChill %d bp | applied\nNext window %d -> %d\nDelay %d RT ticks\nCurrent Pudaokan continues\nOpen detached 3x3" % [
		int(hit.get("tick", -1)), int(hit.get("roll", -1)), int(effect.get("chance_bp", -1)),
		ready_tick, int(delay.get("until_tick", -1)), int(delay.get("duration_ticks", -1))]
	add_child(caption)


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
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file != null:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_JINGANG_HANTAN_CONTACT_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
