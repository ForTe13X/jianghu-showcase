extends Control
## Capture source-matched Pofeng and Pudao contacts in the detached 1v1 board.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const SCENARIO_ID := "rt.scenario.b01_world_duel_baseline_hold_timing"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const OUTPUT_DIRECTORY := "res://reports/next_stage/b01/"
const REPORT_PATH := OUTPUT_DIRECTORY + "b01_source_blade_contact_capture_20261008.json"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")

const CONTACT_CASES: Array[Dictionary] = [
	{
		"actor_id": PLAYER_ID,
		"target_id": RIVAL_ID,
		"skill_id": "rt.skill.world_candidate_pofeng_dao",
		"label": "pofeng",
		"expected_profile": [12, 1, 13],
		"expected_hit_chance_bp": 7800,
	},
	{
		"actor_id": RIVAL_ID,
		"target_id": PLAYER_ID,
		"skill_id": "rt.skill.world_candidate_pudao_kan",
		"label": "pudao",
		"expected_profile": [13, 1, 14],
		"expected_hit_chance_bp": 7700,
	},
]

const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_source_blade_contact_capture_probe_20261008.gd",
	"res://reports/next_stage/b01/b01_source_blade_contact_capture_probe_20261008.tscn",
	"res://game/battle/b01_world_sparring_duel_baseline_hold_playtest.tscn",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/presentation/board_view.gd",
	"res://labs/combat_rt_lab/presentation/board_canvas.gd",
	"res://tests/unit/test_world_sparring_duel_playtest.gd",
]

var _contacts: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null:
		_finish({"success": false, "errors": ["detached B01 battle session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if content == null:
		_finish({"success": false, "errors": ["detached B01 candidate content did not load"]})
		return
	for case: Dictionary in CONTACT_CASES:
		var contact: Dictionary = await _run_contact(session, content, case)
		if contact.is_empty():
			_finish({"success": false, "errors": ["no seeded hit found for %s" % case["label"]]})
			return
		var screenshot_path := OUTPUT_DIRECTORY + "b01_%s_contact_20261008.png" % String(case["label"])
		var capture := await _capture(session, screenshot_path, case, contact)
		if not bool(capture.get("success", false)):
			_finish({"success": false, "errors": ["viewport capture failed for %s" % case["label"]]})
			return
		_contacts.append({
			"label": String(case["label"]),
			"actor_id": String(case["actor_id"]),
			"target_id": String(case["target_id"]),
			"skill_id": String(case["skill_id"]),
			"seed": int(contact["seed"]),
			"card_instance_id": String(contact["card_id"]),
			"action_profile_ticks": contact["action_profile"],
			"start_tick": int(contact["start_tick"]),
			"contact_event": contact["event"],
			"target_hp_before": int(contact["target_hp_before"]),
			"target_hp_after": int(contact["target_hp_after"]),
			"target_poise_before": int(contact["target_poise_before"]),
			"target_poise_after": int(contact["target_poise_after"]),
			"screenshot": capture,
		})
	_finish({
		"schema": "jianghu.b01.source_blade_contact_capture.v1",
		"success": true,
		"captured_date": "2026-10-08",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture",
		"candidate_only": true,
		"source_topology_gate": "blocked_pending_owner_supplied_portal_endpoints_and_inner_wall_geometry",
		"content_directory": CONTENT_DIRECTORY,
		"content_hash": String(content.get("content_hash", "")),
		"scenario_id": SCENARIO_ID,
		"board_note": "Both actors are adjacent on a detached hold fixture; this is not source alley topology.",
		"contact_cases": _contacts,
		"source_sha256": _source_hashes(),
		"limits": [
			"The captures show deterministic candidate contacts under the selected RT cell and hit policies.",
			"They do not establish legacy contact timing, world arena geometry, damage balance or world entry.",
			"Candidate cards and this board remain outside production runtime content.",
		],
	})


func _run_contact(session: RtBattleSession, content: Dictionary, case: Dictionary) -> Dictionary:
	var actor_id := String(case["actor_id"])
	var target_id := String(case["target_id"])
	var skill_id := String(case["skill_id"])
	var label := String(case["label"])
	for candidate_seed in range(71000, 71100):
		var battle_id := "rt.battle.b01_blade_contact_%s_%d" % [label, candidate_seed]
		var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, battle_id, candidate_seed)
		if typeof(begun) != TYPE_DICTIONARY:
			await get_tree().process_frame
			continue
		var state: Dictionary = begun
		var actor: Dictionary = state["actors"][actor_id]
		var deck: Dictionary = actor["deck_state"]
		var skill_by_instance: Dictionary = deck["skill_by_instance"]
		var card_id := ""
		for card_value: Variant in deck["candidates"]:
			var candidate_id := String(card_value)
			if String(skill_by_instance.get(candidate_id, "")) == skill_id:
				card_id = candidate_id
				break
		if card_id.is_empty():
			await get_tree().process_frame
			continue
		var player_deck: Dictionary = state["actors"][PLAYER_ID]["deck_state"]
		var rival_deck: Dictionary = state["actors"][RIVAL_ID]["deck_state"]
		var player_card_id := card_id if actor_id == PLAYER_ID else String(player_deck["candidates"][0])
		var rival_card_id := card_id if actor_id == RIVAL_ID else String(rival_deck["candidates"][0])
		var drafted: Dictionary = BattleStep.step(state, [
			_draft_command(battle_id, PLAYER_ID, player_card_id,
				"b01_%s_player_draft_%d" % [label, candidate_seed]),
			_draft_command(battle_id, RIVAL_ID, rival_card_id,
				"b01_%s_rival_draft_%d" % [label, candidate_seed]),
		])
		if not bool(drafted.get("ok", false)):
			await get_tree().process_frame
			continue
		state = drafted["state"]
		actor = state["actors"][actor_id]
		var started: Dictionary = BattleStep.step(state, [{
			"schema_version": 1,
			"battle_id": battle_id,
			"delivery_tick": int(state["combat_tick"]),
			"seq": int(actor["last_command_seq"]) + 1,
			"request_id": "b01_%s_blade_%d" % [label, candidate_seed],
			"actor_id": actor_id,
			"source": "manual",
			"kind": "play_prepared",
			"payload": {"card_instance_id": card_id, "target_id": target_id},
		}])
		if not bool(started.get("ok", false)):
			await get_tree().process_frame
			continue
		state = started["state"]
		actor = state["actors"][actor_id]
		var action_profile: Array[int] = [
			int(actor["action_windup_ticks"]),
			int(actor["action_active_ticks"]),
			int(actor["action_recovery_ticks"]),
		]
		var start_tick := int(actor["action_start_tick"])
		var contact_resolved := false
		for _tick_index in range(action_profile[0] + action_profile[1] + 1):
			var before: Dictionary = state
			var stepped: Dictionary = BattleStep.step(state, [])
			if not bool(stepped.get("ok", false)):
				break
			state = stepped["state"]
			for event_value: Variant in stepped.get("events", []):
				if typeof(event_value) != TYPE_DICTIONARY:
					continue
				var event: Dictionary = event_value
				if not ["hit", "miss"].has(String(event.get("kind", ""))) \
						or String(event.get("source", "")) != "melee" \
						or String(event.get("attacker_id", "")) != actor_id \
						or String(event.get("target_id", "")) != target_id:
					continue
				contact_resolved = true
				if String(event.get("kind", "")) == "hit":
					session.state = state
					session._refresh()
					var capture_label := get_node_or_null("ContactEvidence") as Label
					if capture_label == null:
						capture_label = Label.new()
						capture_label.name = "ContactEvidence"
						capture_label.position = Vector2(18.0, 155.0)
						capture_label.size = Vector2(355.0, 90.0)
						capture_label.autowrap_mode = TextServer.AUTOWRAP_OFF
						capture_label.add_theme_font_size_override("font_size", 12)
						capture_label.add_theme_color_override("font_color", Color(0.82, 0.93, 0.86))
						add_child(capture_label)
					var actor_label := "Chen Yu" if actor_id == PLAYER_ID else "Rival"
					var target_label := "Rival" if target_id == RIVAL_ID else "Chen Yu"
					capture_label.text = "%s | RT candidate contact\n%s -> %s @ tick %d\nHP %d>%d | P %d>%d\nDetached 1v1; geometry held" % [
						label.capitalize(), actor_label, target_label, int(event.get("tick", -1)),
						int(before["actors"][target_id]["stats"]["hp"]),
						int(state["actors"][target_id]["stats"]["hp"]),
						int(before["actors"][target_id]["stats"]["poise"]),
						int(state["actors"][target_id]["stats"]["poise"]),
					]
					await get_tree().process_frame
					return {
						"seed": candidate_seed,
						"battle_id": battle_id,
						"card_id": card_id,
						"start_tick": start_tick,
						"action_profile": action_profile,
						"event": event,
						"target_hp_before": int(before["actors"][target_id]["stats"]["hp"]),
						"target_hp_after": int(state["actors"][target_id]["stats"]["hp"]),
						"target_poise_before": int(before["actors"][target_id]["stats"]["poise"]),
						"target_poise_after": int(state["actors"][target_id]["stats"]["poise"]),
					}
				break
			if contact_resolved:
				break
		await get_tree().process_frame
	return {}


func _draft_command(battle_id: String, actor_id: String, card_id: String, request_id: String) -> Dictionary:
	return {
		"schema_version": 1,
		"battle_id": battle_id,
		"delivery_tick": 0,
		"seq": 0,
		"request_id": request_id,
		"actor_id": actor_id,
		"source": "manual",
		"kind": "draft_commit",
		"payload": {"card_instance_ids": [card_id]},
	}


func _capture(session: RtBattleSession, path: String, case: Dictionary, contact: Dictionary) -> Dictionary:
	await get_tree().process_frame
	await get_tree().process_frame
	var image := session.get_viewport().get_texture().get_image()
	var save_error := image.save_png(path)
	return {
		"success": save_error == OK and not _sha256(path).is_empty(),
		"path": path,
		"save_error": save_error,
		"size_px": [image.get_width(), image.get_height()],
		"sha256": _sha256(path),
		"label": String(case["label"]),
		"actor_id": String(case["actor_id"]),
		"skill_id": String(case["skill_id"]),
		"contact_tick": int(contact["event"].get("tick", -1)),
	}


func _source_hashes() -> Dictionary:
	var hashes: Dictionary = {}
	for source_path: String in SOURCE_PATHS:
		hashes[source_path.trim_prefix("res://")] = _sha256(source_path)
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
	if report_file == null:
		push_error("B01 source blade contact capture report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_SOURCE_BLADE_CAPTURE " + JSON.stringify(report))
	var marker := Node.new()
	marker.name = "CaptureDone"
	add_child(marker)
