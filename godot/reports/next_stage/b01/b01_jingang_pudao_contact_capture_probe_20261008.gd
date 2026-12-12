extends Control
## Drives one detached Jin'gang source-card command through the RT reducer and captures the live game viewport.

const OUTPUT_DIRECTORY := "res://reports/next_stage/b01/"
const SCREENSHOT_PATH := OUTPUT_DIRECTORY + "b01_jingang_pudao_contact_20261008.png"
const REPORT_PATH := OUTPUT_DIRECTORY + "b01_jingang_pudao_contact_capture_20261008.json"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const SKILL_ID := "rt.skill.world_candidate_pudao_kan"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_pudao_contact_capture_probe_20261008.gd",
	"res://reports/next_stage/b01/b01_jingang_pudao_contact_capture_probe_20261008.tscn",
	"res://labs/combat_rt_lab/demo/rt_b01_jingang_source_statline.tscn",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/scenarios.json",
	"res://labs/combat_lab/data/skills/pudao_kan.json",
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
	"res://tests/unit/test_rt_b01_jingang_detached_duel.gd",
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
	if String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["the detached scenario did not open its draft"]})
		return
	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var player_deck: Dictionary = player["deck_state"]
	var draft_limit := mini(int(session.state["ruleset"].get("draft_select_count", 3)),
		player_deck["candidates"].size())
	var selection: Array[String] = []
	for candidate_value in player_deck["candidates"]:
		if selection.size() >= draft_limit:
			break
		selection.append(String(candidate_value))
	session._on_draft_confirmation(selection)
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["player and NPC drafts did not reach the action phase"]})
		return
	var boss: Dictionary = session.state["actors"][BOSS_ID]
	var boss_deck: Dictionary = boss["deck_state"]
	var card_id := ""
	for prepared_value in boss_deck["prepared"]:
		var candidate_id := String(prepared_value)
		if String(boss_deck["skill_by_instance"].get(candidate_id, "")) == SKILL_ID:
			card_id = candidate_id
			break
	if card_id.is_empty():
		_finish({"success": false, "errors": ["the exact source deck did not prepare Pudaokan"]})
		return
	var start_tick := int(session.state["combat_tick"])
	var start_result := session._run_recorded_step([{
		"schema_version": 1,
		"battle_id": String(session.state["battle_id"]),
		"delivery_tick": start_tick,
		"seq": int(boss["last_command_seq"]) + 1,
		"request_id": "jingang_pudao_viewport_contact",
		"actor_id": BOSS_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": card_id, "target_id": PLAYER_ID},
	}])
	if not bool(start_result.get("ok", false)):
		_finish({"success": false, "errors": start_result.get("diagnostics", [])})
		return
	session.state = start_result["state"]
	session._refresh()
	boss = session.state["actors"][BOSS_ID]
	var action_profile: Array[int] = [int(boss["action_windup_ticks"]),
		int(boss["action_active_ticks"]), int(boss["action_recovery_ticks"])]
	var counter_window: Array[int] = [int(boss["action_counter_window_start"]),
		int(boss["action_counter_window_end"])]
	var contact_event: Dictionary = {}
	var hp_before := int(session.state["actors"][PLAYER_ID]["stats"]["hp"])
	var poise_before := int(session.state["actors"][PLAYER_ID]["stats"]["poise"])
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
			if ["hit", "miss"].has(String(event.get("kind", ""))) \
					and String(event.get("attacker_id", "")) == BOSS_ID \
					and String(event.get("target_id", "")) == PLAYER_ID \
					and String(session.state["actors"][BOSS_ID].get("action_card_instance_id", "")) == card_id:
				contact_event = event
				break
		if not contact_event.is_empty():
			break
	if contact_event.is_empty():
		_finish({"success": false, "errors": ["the prepared Pudaokan did not resolve contact"]})
		return
	var player_after: Dictionary = session.state["actors"][PLAYER_ID]
	var hp_after := int(player_after["stats"]["hp"])
	var poise_after := int(player_after["stats"]["poise"])
	if String(contact_event.get("kind", "")) != "hit":
		_finish({"success": false, "errors": ["the fixed-seed source-card contact was not a hit"],
			"contact_event": contact_event})
		return
	session._refresh()
	_add_evidence_caption(contact_event, hp_before, hp_after, poise_before, poise_after)
	await RenderingServer.frame_post_draw
	var absolute_image_path := ProjectSettings.globalize_path(SCREENSHOT_PATH)
	var image := session.get_viewport().get_texture().get_image()
	var save_error := image.save_png(absolute_image_path)
	if save_error != OK:
		_finish({"success": false, "errors": ["could not save the live ViewportTexture screenshot"]})
		return
	var report := {
		"schema": "jianghu.b01.jingang_pudao_contact_capture.v1",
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
			"actor_id": BOSS_ID,
			"source_actor": "Jin'gang Venerable",
			"skill_id": SKILL_ID,
			"card_instance_id": card_id,
			"source_speed": int(boss["stats"]["speed"]),
			"profile_ticks": action_profile,
			"counter_window_ticks": counter_window,
			"start_tick": start_tick,
			"contact_event": contact_event,
		},
		"target": {
			"actor_id": PLAYER_ID,
			"hp_before": hp_before,
			"hp_after": hp_after,
			"poise_before": poise_before,
			"poise_after": poise_after,
		},
		"screenshot": {
			"path": SCREENSHOT_PATH.trim_prefix("res://"),
			"resolution": [image.get_width(), image.get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": _source_hashes(),
		"limits": [
			"This is one scripted deterministic candidate card action on an open detached 3x3 board.",
			"The NPC policy does not autonomously choose this source card; the capture sends a source command through the reducer.",
			"It does not validate legacy contact timing, arena topology, balance, world entry, saves, settlement or rewards.",
		],
	}
	_finish(report)


func _add_evidence_caption(event: Dictionary, hp_before: int, hp_after: int,
		poise_before: int, poise_after: int) -> void:
	var caption := Label.new()
	caption.name = "ContactEvidence"
	caption.position = Vector2(18.0, 155.0)
	caption.size = Vector2(355.0, 90.0)
	caption.autowrap_mode = TextServer.AUTOWRAP_OFF
	caption.add_theme_font_size_override("font_size", 12)
	caption.add_theme_color_override("font_color", Color(0.82, 0.93, 0.86))
	caption.text = "Jin'gang Pudaokan | RT candidate\nJin'gang -> Chen Yu @ tick %d\nHP %d>%d | P %d>%d\nDetached 3x3; source geometry held" % [
		int(event.get("tick", -1)), hp_before, hp_after, poise_before, poise_after]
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
	print("B01_JINGANG_PUDAO_CONTACT_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
