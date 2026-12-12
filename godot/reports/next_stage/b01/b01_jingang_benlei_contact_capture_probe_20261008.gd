extends Control
## Drives Chen Yu's source Benlei card against Jin'gang and captures the live Godot viewport.

const SCREENSHOT_PATH := "res://reports/next_stage/b01/b01_jingang_benlei_contact_20261008.png"
const REPORT_PATH := "res://reports/next_stage/b01/b01_jingang_benlei_contact_capture_20261008.json"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const BENLEI_SKILL_ID := "rt.skill.world_candidate_benlei_dao"
const BATTLE_ID := "rt.battle.b01_benlei_jingang_matchup_71902"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_benlei_contact_capture_probe_20261008.gd",
	"res://reports/next_stage/b01/b01_jingang_benlei_contact_capture_probe_20261008.tscn",
	"res://tests/unit/test_rt_b01_jingang_matchup_contact.gd",
	"res://labs/combat_rt_lab/demo/rt_b01_jingang_source_statline.tscn",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/scenarios.json",
	"res://labs/combat_lab/data/skills/benlei_dao.json",
	"res://labs/combat_lab/data/skills/pudao_kan.json",
	"res://labs/combat_lab/data/loadouts/chen_yu.json",
	"res://labs/combat_lab/data/loadouts/boss_jingang.json",
	"res://labs/combat_lab/data/statuses/jingang_bufang.json",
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
		_finish({"success": false, "errors": ["the playtest battle ID does not match the deterministic reducer test"]})
		return
	if String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["the detached scenario did not open its draft"]})
		return
	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var player_deck: Dictionary = player["deck_state"]
	var player_skills: Dictionary = player_deck["skill_by_instance"]
	var benlei_card_id := ""
	for candidate_value in player_deck["candidates"]:
		var candidate_id := String(candidate_value)
		if candidate_id == "world_benlei_dao_01" \
				and String(player_skills.get(candidate_id, "")) == BENLEI_SKILL_ID:
			benlei_card_id = candidate_id
			break
	if benlei_card_id.is_empty():
		_finish({"success": false, "errors": ["the exact conditional source Benlei slot is not offered"]})
		return
	session._on_draft_confirmation([benlei_card_id])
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
		"request_id": "benlei_jingang_viewport_contact",
		"actor_id": PLAYER_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": benlei_card_id, "target_id": BOSS_ID},
	}])
	if not bool(start_result.get("ok", false)):
		_finish({"success": false, "errors": start_result.get("diagnostics", [])})
		return
	session.state = start_result["state"]
	session._refresh()
	player = session.state["actors"][PLAYER_ID]
	var action_profile: Array[int] = [int(player["action_windup_ticks"]),
		int(player["action_active_ticks"]), int(player["action_recovery_ticks"])]
	var boss: Dictionary = session.state["actors"][BOSS_ID]
	var boss_hp_before := int(boss["stats"]["hp"])
	var boss_poise_before := int(boss["stats"]["poise"])
	var contact_event: Dictionary = {}
	for _tick_index in 16:
		var stepped := session._run_recorded_step([])
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		for event_value in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("attacker_id", "")) == PLAYER_ID \
					and String(event.get("target_id", "")) == BOSS_ID \
					and String(session.state["actors"][PLAYER_ID].get("action_card_instance_id", "")) == benlei_card_id:
				contact_event = event
				break
		if not contact_event.is_empty():
			break
	if contact_event.is_empty():
		_finish({"success": false, "errors": ["the source Benlei card did not resolve a hit"]})
		return
	var boss_after: Dictionary = session.state["actors"][BOSS_ID]
	var boss_hp_after := int(boss_after["stats"]["hp"])
	var boss_poise_after := int(boss_after["stats"]["poise"])
	if int(contact_event.get("damage", 0)) != 30 \
			or int(contact_event.get("tick", -1)) != 12 \
			or int(contact_event.get("roll", -1)) != 1724:
		_finish({"success": false, "errors": ["viewport contact diverged from the deterministic reducer test"],
			"contact_event": contact_event})
		return
	session._refresh()
	_add_evidence_caption(contact_event, boss_hp_before, boss_hp_after,
		boss_poise_before, boss_poise_after)
	await RenderingServer.frame_post_draw
	var absolute_image_path := ProjectSettings.globalize_path(SCREENSHOT_PATH)
	var image := session.get_viewport().get_texture().get_image()
	var save_error := image.save_png(absolute_image_path)
	if save_error != OK:
		_finish({"success": false, "errors": ["could not save the live ViewportTexture screenshot"]})
		return
	var report := {
		"schema": "jianghu.b01.jingang_benlei_contact_capture.v1",
		"success": true,
		"captured_date": "2026-10-08",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture",
		"candidate_only": true,
		"content_hash": String(session.state.get("content_hash", "")),
		"scenario_id": String(session.state["scenario_id"]),
		"battle_id": String(session.state["battle_id"]),
		"seed": 71902,
		"board": session.state["board"]["terrain"],
		"topology_gate": "blocked_pending_authoritative_portal_endpoints_and_inner_wall_geometry",
		"action": {
			"actor_id": PLAYER_ID,
			"source_actor": "Chen Yu",
			"skill_id": BENLEI_SKILL_ID,
			"card_instance_id": benlei_card_id,
			"source_speed": int(player["stats"]["speed"]),
			"profile_ticks": action_profile,
			"start_tick": start_tick,
			"contact_event": contact_event,
		},
		"target": {
			"actor_id": BOSS_ID,
			"source_actor": "Jin'gang Venerable",
			"hp_before": boss_hp_before,
			"hp_after": boss_hp_after,
			"poise_before": boss_poise_before,
			"poise_after": boss_poise_after,
		},
		"damage_fold": {
			"base_damage": 15,
			"attack": 4,
			"defense": 3,
			"flat_damage_reduction": 10,
			"element": "thunder",
			"element_resist_bp": -10000,
			"element_factor_bp": 20000,
			"critical_multiplier_bp": 25000,
			"damage": int(contact_event.get("damage", 0)),
		},
		"screenshot": {
			"path": SCREENSHOT_PATH.trim_prefix("res://"),
			"resolution": [image.get_width(), image.get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": _source_hashes(),
		"limits": [
			"This is one scripted deterministic candidate card action on an open detached 3x3 board.",
			"The NPC policy did not autonomously choose a source card; the screenshot capture sends a source command through the reducer.",
			"It does not validate legacy contact timing, arena topology, balance, world entry, saves, settlement or rewards.",
		],
	}
	_finish(report)


func _add_evidence_caption(event: Dictionary, hp_before: int, hp_after: int,
		poise_before: int, poise_after: int) -> void:
	var caption := Label.new()
	caption.name = "ContactEvidence"
	caption.position = Vector2(465.0, 145.0)
	caption.size = Vector2(175.0, 150.0)
	caption.autowrap_mode = TextServer.AUTOWRAP_OFF
	caption.add_theme_font_size_override("font_size", 10)
	caption.add_theme_color_override("font_color", Color(0.82, 0.93, 0.86))
	caption.text = "RT candidate: Benlei Dao\nTick %d | roll %d/8100\nHit Jin'gang | damage %d\nThunder weakness: -10000 bp\nFlat reduction: 10\nHuiyan critical: 2.5x\nJin'gang HP %d>%d\nPoise %d>%d | open 3x3" % [
		int(event.get("tick", -1)), int(event.get("roll", -1)), int(event.get("damage", 0)),
		hp_before, hp_after, poise_before, poise_after]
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
	print("B01_JINGANG_BENLEI_CONTACT_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
