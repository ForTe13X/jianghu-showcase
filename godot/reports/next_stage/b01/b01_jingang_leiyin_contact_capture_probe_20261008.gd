extends Control
## Runs the detached source Leiyin card through the live Godot game viewport.

const SCREENSHOT_PATH := "res://reports/next_stage/b01/b01_jingang_leiyin_contact_20261008.png"
const REPORT_PATH := "res://reports/next_stage/b01/b01_jingang_leiyin_contact_capture_20261008.json"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const SCENARIO_ID := "rt.scenario.b01_jingang_leiyin_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_leiyin_contact_71904"
const LEIYIN_SKILL_ID := "rt.skill.world_candidate_leiyin_quan"
const STATUS_ID := "status.qinghe.jingang_bufang"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/b01_jingang_leiyin_contact_capture_probe_20261008.gd",
	"res://reports/next_stage/b01/b01_jingang_leiyin_contact_capture_probe_20261008.tscn",
	"res://reports/next_stage/b01/b01_jingang_leiyin_candidate_20261008.md",
	"res://tests/unit/test_rt_b01_jingang_leiyin_contact.gd",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/scenarios.json",
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json",
	"res://game/battle/world_sparring_mapper.gd",
	"res://labs/combat_lab/data/skills/leiyin_quan.json",
	"res://labs/combat_lab/data/loadouts/chen_yu_control.json",
	"res://labs/combat_lab/data/loadouts/boss_jingang.json",
	"res://labs/combat_lab/data/statuses/jingang_bufang.json",
	"res://labs/combat_lab/data/encounters/pareto_boss_elemental.json",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd",
]


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached Jin'gang Leiyin session is missing"]})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if String(session.state.get("battle_id", "")) != BATTLE_ID \
			or String(session.state.get("scenario_id", "")) != SCENARIO_ID \
			or String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["the fixed-seed detached Leiyin draft did not initialize"]})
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
		_finish({"success": false, "errors": ["seed 71904 did not offer Leiyin and two additional candidate cards"]})
		return
	session._on_draft_confirmation(selected)
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["player and boss drafts did not reach the action phase"]})
		return
	player = session.state["actors"][PLAYER_ID]
	var start_tick := int(session.state["combat_tick"])
	var player_qi_before := int(player["stats"]["qi"])
	var started := session._run_recorded_step([_command(session.state, PLAYER_ID,
		"play_prepared", {"card_instance_id": leiyin_card_id, "target_id": BOSS_ID},
		"leiyin_jingang_viewport_contact")])
	if not bool(started.get("ok", false)):
		_finish({"success": false, "errors": started.get("diagnostics", [])})
		return
	session.state = started["state"]
	session._refresh()
	player = session.state["actors"][PLAYER_ID]
	var action_profile: Array[int] = [int(player["action_windup_ticks"]),
		int(player["action_active_ticks"]), int(player["action_recovery_ticks"])]
	var boss_before: Dictionary = session.state["actors"][BOSS_ID]
	var boss_hp_before := int(boss_before["stats"]["hp"])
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
		_finish({"success": false, "errors": ["Leiyin contact, stun result, or toughness result was missing"],
			"hit_event": hit_event, "effect_event": effect_event, "toughness_event": toughness_event})
		return
	var contact_state: Dictionary = session.state
	while int(session.state["combat_tick"]) < 30:
		var stepped := session._run_recorded_step([])
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
	var rng_before: Dictionary = _actor_rng_cursors(session.state)
	var boundary := session._run_recorded_step([])
	if not bool(boundary.get("ok", false)):
		_finish({"success": false, "errors": boundary.get("diagnostics", [])})
		return
	session.state = boundary["state"]
	var player_regen := _find_actor_event(boundary.get("events", []), "qi_regenerated", PLAYER_ID)
	var boss_regen := _find_actor_event(boundary.get("events", []), "qi_regenerated", BOSS_ID)
	var toughness_decay := _find_actor_event(boundary.get("events", []),
		"control_toughness_decayed", BOSS_ID)
	if int(hit_event.get("tick", -1)) != start_tick + 14 \
			or int(hit_event.get("roll", -1)) != 2259 \
			or not bool(effect_event.get("chance_passed", false)) \
			or bool(effect_event.get("applied", true)) \
			or int(toughness_event.get("meter_after", -1)) != 40 \
			or int(player_regen.get("amount", -1)) != 6 \
			or int(boss_regen.get("amount", -1)) != 4 \
			or int(toughness_decay.get("interval_ticks", -1)) != 30 \
			or int(toughness_decay.get("meter_after", -1)) != 25 \
			or _actor_rng_cursors(session.state) != rng_before:
		_finish({"success": false, "errors": ["the Godot viewport run diverged from the reducer regression"],
			"hit_event": hit_event, "effect_event": effect_event,
			"toughness_event": toughness_event, "boundary_events": boundary.get("events", [])})
		return
	var player_after: Dictionary = session.state["actors"][PLAYER_ID]
	var boss_after: Dictionary = session.state["actors"][BOSS_ID]
	session._refresh()
	_add_evidence_caption(hit_event, effect_event, toughness_event, player_after, boss_after)
	await RenderingServer.frame_post_draw
	var image := session.get_viewport().get_texture().get_image()
	var save_error := image.save_png(ProjectSettings.globalize_path(SCREENSHOT_PATH))
	if save_error != OK:
		_finish({"success": false, "errors": ["could not save the live game ViewportTexture"]})
		return
	_finish({
		"schema": "jianghu.b01.jingang_leiyin_contact_capture.v1",
		"success": true,
		"captured_date": "2026-10-08",
		"execution_mode": "Godot 4.6.2 live game ViewportTexture",
		"candidate_only": true,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": 71904,
		"content_hash": String(session.state.get("content_hash", "")),
		"board": session.state["board"]["terrain"],
		"topology_gate": "blocked_pending_authoritative_portal_endpoints_and_inner_wall_geometry",
		"source_policy": {
			"legacy_turn_ticks": int(session.state["ruleset"].get("legacy_turn_ticks", 0)),
			"player_qi_regeneration": int(player_after.get("qi_regen_per_legacy_turn", -1)),
			"jingang_qi_regeneration": int(boss_after.get("qi_regen_per_legacy_turn", -1)),
			"jingang_control_toughness": boss_after.get("control_toughness_profile", {}),
		},
		"source_action": {
			"source_skill_id": "skill.fist.leiyin_quan",
			"candidate_skill_id": LEIYIN_SKILL_ID,
			"card_instance_id": leiyin_card_id,
			"action_profile_ticks": action_profile,
			"start_tick": start_tick,
			"qi_before": player_qi_before,
			"qi_after_cost": int(contact_state["actors"][PLAYER_ID]["stats"]["qi"]),
			"hit_event": hit_event,
			"stun_effect_event": effect_event,
			"control_toughness_attempt": toughness_event,
		},
		"target": {
			"actor_id": BOSS_ID,
			"source_status_ids": boss_after.get("source_status_ids", []),
			"hp_before": boss_hp_before,
			"hp_at_capture": int(boss_after["stats"]["hp"]),
			"control_toughness_at_contact": int(toughness_event.get("meter_after", -1)),
			"control_toughness_after_tick_30": int(boss_after.get("control_toughness_meter", -1)),
			"hard_cc_until_tick": int(boss_after.get("hard_cc_until_tick", -1)),
		},
		"source_turn_boundary": {
			"tick": int(toughness_decay.get("tick", -1)),
			"player_qi_regenerated": int(player_regen.get("amount", -1)),
			"jingang_qi_regenerated": int(boss_regen.get("amount", -1)),
			"jingang_toughness_decay": int(toughness_decay.get("decay", -1)),
			"events": boundary.get("events", []),
			"rng_unchanged_during_boundary": true,
		},
		"screenshot": {
			"path": SCREENSHOT_PATH.trim_prefix("res://"),
			"resolution": [image.get_width(), image.get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": _source_hashes(),
		"limits": [
			"This is one scripted reducer-backed candidate card contact against an exact source boss statline on an open detached 3x3 board.",
			"The 95% Leiyin effect roll passes, but one 40-point attempt is below Jin'gang's 100-point source toughness threshold and applies no stun.",
			"Qi regeneration and toughness decay follow the selected 30 RT tick starting cadence; this is not legacy timing equivalence or balance evidence.",
			"Poise 40/35 is experiment tuning only. No source arena topology, world entry, save, settlement, or reward path ran.",
			"B01 world entry and B02 remain closed pending authoritative portal endpoints and inner-wall geometry."
		]
	})


func _add_evidence_caption(hit: Dictionary, effect: Dictionary, toughness: Dictionary,
		player: Dictionary, boss: Dictionary) -> void:
	var caption := Label.new()
	caption.name = "LeiyinEvidence"
	caption.position = Vector2(465.0, 116.0)
	caption.size = Vector2(170.0, 190.0)
	caption.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	caption.add_theme_font_size_override("font_size", 10)
	caption.add_theme_color_override("font_color", Color(0.85, 0.94, 0.88))
	caption.text = "RT candidate · 雷音拳\nTick %d | hit roll %d/%d\nDamage %d | Qi 60 → 50\nStun chance %d bp passed\nToughness %d + %d / %d\nStun resisted\nTick 30 Qi %d (+6)\nToughness 40 → %d\nOpen detached 3×3" % [
		int(hit.get("tick", -1)), int(hit.get("roll", -1)), int(hit.get("hit_chance_bp", -1)),
		int(hit.get("damage", -1)), int(effect.get("chance_bp", -1)),
		int(toughness.get("meter_before", -1)), int(toughness.get("gain", -1)),
		int(toughness.get("threshold", -1)), int(player["stats"]["qi"]),
		int(boss.get("control_toughness_meter", -1))]
	add_child(caption)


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
	var actors: Dictionary = state.get("actors", {})
	for actor_id_value in actors.keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = actors[actor_id]
		var actor_cursors: Dictionary = {}
		for field: String in ["deck_rng_cursor", "hit_rng_cursor", "effect_rng_cursor"]:
			if actor.has(field):
				actor_cursors[field] = String(actor[field])
		cursors[actor_id] = actor_cursors
	return cursors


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
	print("B01_JINGANG_LEIYIN_CONTACT_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
