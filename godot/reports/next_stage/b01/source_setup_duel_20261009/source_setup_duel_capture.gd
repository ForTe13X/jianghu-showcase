extends Control
## Records one detached automatic B01 duel using the dynamic source setup candidate.

const OUTPUT_DIR := "res://reports/next_stage/b01/source_setup_duel_20261009"
const FRAME_DIR := "user://b01_source_setup_duel_20261009"
const REPORT_PATH := OUTPUT_DIR + "/capture_report.json"
const SCENARIO_ID := "rt.scenario.b01_world_duel_control_timing"
const BATTLE_ID := "rt.battle.b01_source_setup_duel_71009"
const WORLD_SEED := 71009
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const BEIMING_ITEM := "item.accessory.beiming_pei"
const LEGACY_TURN_TICKS := 30
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const MAX_TICKS := 10000
const PreflightService = preload("res://game/battle/world_sparring_preflight_service.gd")
const CandidateFactory = preload("res://game/battle/world_sparring_candidate_factory.gd")

var _frame_index := 0
var _errors: Array[String] = []
var _keyframes: Array[Dictionary] = []
var _event_counts := {"action_started": 0, "hit": 0, "miss": 0,
	"qi_regenerated": 0, "control_toughness_decayed": 0,
	"control_toughness_attempt": 0, "skill_effect_resolved": 0}
var _source_turn_events: Array[Dictionary] = []
var _damage_by_actor := {PLAYER_ID: 0, RIVAL_ID: 0}
var _first_action_saved := false
var _first_hit_saved := false
var _first_qi_saved := false
var _frame_error := ""
var _frame_resolution: Array[int] = [0, 0]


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
	if session.state.is_empty():
		_finish({"success": false, "errors": ["detached B01 playtest session did not initialize"]})
		return
	get_tree().paused = false
	if get_window() != null:
		get_window().size = Vector2i(1280, 720)
	await get_tree().process_frame

	var world_state := _make_source_world_state()
	if world_state.is_empty():
		_finish({"success": false, "errors": ["could not assemble the source-matched player build and accessory"]})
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
	var opening_state: Dictionary = candidate["state"]
	if not bool(candidate.get("candidate_only", false)) \
			or bool(candidate.get("world_entry_allowed", true)) \
			or int(candidate.get("setup_snapshot", {}).get("legacy_turn_ticks", 0)) != LEGACY_TURN_TICKS:
		_finish({"success": false, "errors": ["candidate lost its detached or 30-tick source-turn pin"]})
		return
	var player: Dictionary = opening_state["actors"][PLAYER_ID]
	var rival: Dictionary = opening_state["actors"][RIVAL_ID]
	if int(player["stats"]["hp"]) != 83 or int(player["stats"]["hp_max"]) != 120 \
			or int(player["stats"]["speed"]) != 11 \
			or int(player.get("qi_regen_per_legacy_turn", -1)) != 6 \
			or int(rival.get("qi_regen_per_legacy_turn", -1)) != 5:
		_finish({"success": false, "errors": ["dynamic source HP, Beiming speed or source-turn values drifted"]})
		return
	session.state = opening_state
	session._refresh()
	await get_tree().process_frame
	var start_state_hash := StateHash.of(session.state)
	if not await _capture_frame(session, "Opening draft • current source HP and Beiming Pei",
			"opening_draft", false):
		_finish({"success": false, "errors": [_frame_error]})
		return

	var opening_draft := session._run_recorded_step(_draft_commands(session.state, "opening"))
	if not bool(opening_draft.get("ok", false)):
		_finish({"success": false, "errors": opening_draft.get("diagnostics", [])})
		return
	session.state = opening_draft["state"]
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["opening candidate draft did not reach action phase"]})
		return
	var auto_result := session._run_recorded_step([_command(session.state, PLAYER_ID,
		"set_mode", {"mode": "auto"}, "source_setup_duel_auto")])
	if not bool(auto_result.get("ok", false)):
		_finish({"success": false, "errors": auto_result.get("diagnostics", [])})
		return
	session.state = auto_result["state"]
	if not await _capture_frame(session, "Detached auto policy • source-matched control deck", "action_start"):
		_finish({"success": false, "errors": [_frame_error]})
		return
	start_state_hash = StateHash.of(session.state)

	for _tick_index in MAX_TICKS:
		if not String(session.state.get("terminal_result", "")).is_empty():
			break
		var commands: Array[Dictionary] = []
		if String(session.state.get("phase", "")) == "draft":
			var draft_tick := int(session.state.get("combat_tick", 0))
			if not await _capture_frame(session, "Periodic draft • RT tick %d" % draft_tick,
					"periodic_draft_tick_%d" % draft_tick, false):
				_finish({"success": false, "errors": [_frame_error]})
				return
			commands = _draft_commands(session.state, "periodic")
			if commands.is_empty():
				_finish({"success": false, "errors": ["periodic draft has no pending actor"]})
				return
		var stepped := session._run_recorded_step(commands)
		if not bool(stepped.get("ok", false)):
			_finish({"success": false, "errors": stepped.get("diagnostics", [])})
			return
		session.state = stepped["state"]
		var keyframe := ""
		var overlay := "DETACHED SOURCE SETUP • RT TICK %d" % int(session.state.get("combat_tick", 0))
		for event_value: Variant in stepped.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			var kind := String(event.get("kind", ""))
			if _event_counts.has(kind):
				_event_counts[kind] = int(_event_counts[kind]) + 1
			if kind == "hit":
				var attacker := String(event.get("attacker_id", ""))
				if _damage_by_actor.has(attacker):
					_damage_by_actor[attacker] = int(_damage_by_actor[attacker]) + int(event.get("damage", 0))
				if not _first_hit_saved:
					_first_hit_saved = true
					keyframe = "first_hit"
					overlay = "FIRST CANDIDATE HIT • TICK %d" % int(event.get("tick", -1))
			if kind == "qi_regenerated":
				_source_turn_events.append(event.duplicate(true))
				if not _first_qi_saved:
					_first_qi_saved = true
					keyframe = "first_qi_regen"
					overlay = "SOURCE-TURN QI • TICK %d" % int(event.get("tick", -1))
			if kind == "control_toughness_decayed":
				_source_turn_events.append(event.duplicate(true))
			if kind == "control_toughness_attempt":
				_source_turn_events.append(event.duplicate(true))
			if kind == "action_started" and not _first_action_saved:
				_first_action_saved = true
				if keyframe.is_empty():
					keyframe = "first_action"
		if not String(session.state.get("terminal_result", "")).is_empty():
			keyframe = "terminal"
			overlay = "%s • RT TICK %d" % [String(session.state["terminal_result"]).to_upper(),
				int(session.state.get("combat_tick", 0))]
		if not await _capture_frame(session, overlay, keyframe):
			_finish({"success": false, "errors": [_frame_error]})
			return

	var result_state: Dictionary = session.state
	var terminal := String(result_state.get("terminal_result", ""))
	var final_hash := StateHash.of(result_state)
	if terminal.is_empty() or final_hash.is_empty():
		_finish({"success": false, "errors": ["automatic candidate route did not reach a hashed terminal state"]})
		return
	var unchanged_world := StateHash.of(world_state) == world_hash
	var unchanged_setup := StateHash.of(source_setup.to_dict()) == source_setup_hash
	if not unchanged_world or not unchanged_setup:
		_errors.append("candidate route mutated its source world state or encounter setup")
	var topology_blockers: Array[Dictionary] = []
	for blocker_value: Variant in inspection.get("reasons", []):
		if typeof(blocker_value) == TYPE_DICTIONARY \
				and String((blocker_value as Dictionary).get("code", "")) == "unmapped_world_topology":
			topology_blockers.append((blocker_value as Dictionary).duplicate(true))
	var final_player: Dictionary = result_state["actors"][PLAYER_ID]
	var final_rival: Dictionary = result_state["actors"][RIVAL_ID]
	var report := {
		"schema": "jianghu.b01.source_setup_duel_capture.v1",
		"success": _errors.is_empty() and unchanged_world and unchanged_setup,
		"execution_mode": "Godot 4.6.2 live game ViewportTexture after each reducer tick",
		"capture_method": "Godot in-game viewport texture; no desktop capture path",
		"candidate_only": true,
		"world_entry_allowed": false,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": WORLD_SEED,
		"player_control": "automatic candidate policy after captured opening draft",
		"source_build": CONTROL_BUILD,
		"equipment": BEIMING_ITEM,
		"source_input": {
			"kind": "ephemeral_game_generated_world_state",
			"construction": "new_game with the control loadout unlocked, explicit player starting HP 83, and Beiming Pei equipped once",
			"user_save_loaded": false,
		},
		"initial_participants": {
			"player": {"source_actor_id": "world_player", "hp": int(player["stats"]["hp"]),
				"hp_max": int(player["stats"]["hp_max"]), "qi": int(player["stats"]["qi"]),
				"qi_max": int(player["stats"]["qi_max"]), "attack": int(player["stats"]["attack"]),
				"speed": int(player["stats"]["speed"]),
				"qi_regen_per_legacy_turn": int(player["qi_regen_per_legacy_turn"]),
				"deck_copies_by_skill": _deck_copies_by_skill(player)},
			"rival": {"source_actor_id": "world_rival", "hp": int(rival["stats"]["hp"]),
				"hp_max": int(rival["stats"]["hp_max"]), "qi": int(rival["stats"]["qi"]),
				"qi_max": int(rival["stats"]["qi_max"]), "speed": int(rival["stats"]["speed"]),
				"qi_regen_per_legacy_turn": int(rival["qi_regen_per_legacy_turn"]),
				"deck_copies_by_skill": _deck_copies_by_skill(rival)},
		},
		"source_turn_policy": {
			"ticks_per_legacy_turn": LEGACY_TURN_TICKS,
			"player_qi_regen_per_turn": int(player.get("qi_regen_per_legacy_turn", -1)),
			"rival_qi_regen_per_turn": int(rival.get("qi_regen_per_legacy_turn", -1)),
			"jigang_toughness_decay_candidate_ticks": LEGACY_TURN_TICKS,
			"jigang_decay_exercised_in_this_rival_duel": false,
		},
		"candidate_hashes": {"content": String(candidate["content_hash"]),
			"setup": String(candidate["setup_hash"]), "source_world": String(inspection.get("source_hash", "")),
			"source_setup": source_setup_hash},
		"source_state_unchanged": unchanged_world,
		"source_setup_unchanged": unchanged_setup,
		"topology_blockers": topology_blockers,
		"result": {"terminal": terminal, "tick": int(result_state.get("combat_tick", -1)),
			"player_hp": int(final_player["stats"]["hp"]), "player_hp_max": int(final_player["stats"]["hp_max"]),
			"rival_hp": int(final_rival["stats"]["hp"]), "rival_hp_max": int(final_rival["stats"]["hp_max"]),
			"event_counts": _event_counts, "damage_by_actor": _damage_by_actor,
			"source_turn_events": _source_turn_events,
			"start_state_hash": start_state_hash, "final_state_hash": final_hash},
		"viewport_recording": {"raw_frame_directory": ProjectSettings.globalize_path(FRAME_DIR),
			"frame_pattern": "frame_%05d.jpg", "frame_rate": 30, "frame_count": _frame_index,
			"duration_at_30fps_seconds": snappedf(float(_frame_index) / 30.0, 0.001),
			"resolution": _frame_resolution.duplicate()},
		"keyframes": _keyframes,
		"errors": _errors,
		"limits": [
			"One fixed-seed automatic candidate duel is a scripted gameplay trace, not a human-input acceptance or balance result.",
			"This world-player versus Qinghe rival scenario exercises source-turn Qi regeneration; Jin'gang toughness decay is pinned separately and is not exercised by this rival duel.",
			"Candidate card timing, poise and the open 3x3 board remain unvalidated tuning and arena assumptions.",
			"Authoritative source portal endpoints and inner-wall geometry remain unavailable; no world route, save, settlement or reward path ran."
		],
		"source_hashes": _source_hashes(),
	}
	_finish(report)


func _capture_frame(session: RtBattleSession, caption: String, keyframe_name: String,
		show_candidate_note: bool = true) -> bool:
	var backing := get_node_or_null("CaptureCaptionBacking") as ColorRect
	var label := get_node_or_null("CaptureCaption") as Label
	if backing == null or label == null:
		backing = ColorRect.new()
		backing.name = "CaptureCaptionBacking"
		backing.color = Color(0.035, 0.045, 0.04, 0.93)
		backing.mouse_filter = Control.MOUSE_FILTER_IGNORE
		backing.set_anchors_preset(Control.PRESET_TOP_LEFT)
		backing.position = Vector2(14.0, 154.0)
		backing.size = Vector2(170.0, 78.0)
		backing.z_index = 90
		add_child(backing)
		label = Label.new()
		label.name = "CaptureCaption"
		label.set_anchors_preset(Control.PRESET_TOP_LEFT)
		label.position = Vector2(22.0, 160.0)
		label.size = Vector2(152.0, 66.0)
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.add_theme_color_override("font_color", Color(0.92, 0.95, 0.86))
		label.add_theme_font_size_override("font_size", 9)
		label.z_index = 91
		add_child(label)
	backing.visible = show_candidate_note
	label.visible = show_candidate_note
	if show_candidate_note:
		label.text = "B01 DETACHED SOURCE CANDIDATE\n%s\n30 RT ticks / legacy turn  •  topology held" % caption
	session._refresh()
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if image == null:
		_frame_error = "Godot in-game viewport did not provide an image at frame %d" % _frame_index
		return false
	_frame_resolution = [image.get_width(), image.get_height()]
	var path := ProjectSettings.globalize_path(FRAME_DIR + "/frame_%05d.jpg" % _frame_index)
	if image.save_jpg(path, 0.86) != OK:
		_frame_error = "Godot could not save gameplay frame %d" % _frame_index
		return false
	if not keyframe_name.is_empty():
		var keyframe_path := OUTPUT_DIR + "/%s.png" % keyframe_name
		if image.save_png(ProjectSettings.globalize_path(keyframe_path)) != OK:
			_frame_error = "Godot could not save keyframe %s" % keyframe_name
			return false
		_keyframes.append({"name": keyframe_name, "tick": int(session.state.get("combat_tick", 0)),
			"path": keyframe_path.trim_prefix("res://"), "sha256": _sha256(keyframe_path),
			"resolution": [image.get_width(), image.get_height()], "caption": caption})
	_frame_index += 1
	return true


func _draft_commands(state: Dictionary, request_prefix: String) -> Array[Dictionary]:
	var commands: Array[Dictionary] = []
	for actor_id_value: Variant in state.get("draft_pending_actors", []):
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		var deck: Dictionary = actor["deck_state"]
		var candidates: Array = deck.get("candidates", [])
		var by_instance: Dictionary = deck.get("skill_by_instance", {})
		var maximum := mini(int(state["ruleset"]["draft_select_count"]), candidates.size())
		var selected: Array[String] = []
		var seen_skills: Dictionary = {}
		for card_value: Variant in candidates:
			var card_id := String(card_value)
			var skill_id := String(by_instance.get(card_id, ""))
			if not seen_skills.has(skill_id) and selected.size() < maximum:
				selected.append(card_id)
				seen_skills[skill_id] = true
		for card_value: Variant in candidates:
			var card_id := String(card_value)
			if selected.size() >= maximum:
				break
			if not selected.has(card_id):
				selected.append(card_id)
		if not selected.is_empty():
			commands.append(_command(state, actor_id, "draft_commit",
				{"card_instance_ids": selected}, "%s_%s_%d" % [request_prefix,
				actor_id, int(state.get("combat_tick", 0))]))
	return commands


func _command(state: Dictionary, actor_id: String, kind: String, payload: Dictionary,
		request_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": request_id, "actor_id": actor_id, "source": "manual",
		"kind": kind, "payload": payload}


func _deck_copies_by_skill(actor: Dictionary) -> Dictionary:
	var deck: Dictionary = actor.get("deck_state", {})
	var skill_by_instance: Dictionary = deck.get("skill_by_instance", {})
	var counts: Dictionary = {}
	for skill_id_value: Variant in skill_by_instance.values():
		var skill_id := String(skill_id_value)
		counts[skill_id] = int(counts.get(skill_id, 0)) + 1
	return counts


func _make_source_world_state() -> Dictionary:
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var required_skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(CONTROL_BUILD, ""))
	var manual: LtItemDef
	for item_value: Variant in item_defs.values():
		var item: LtItemDef = item_value
		if item.learn_skill_id == required_skill:
			manual = item
			break
	if manual == null:
		return {}
	state["inventory"]["owned"][manual.id] = 1
	var learn_deltas: Variant = LtLootLedger.learn(state, manual)
	if learn_deltas == null:
		return {}
	state = Reducer.apply(state, learn_deltas as Array) as Dictionary
	state = SkeletonGameState.set_loadout(state, CONTROL_BUILD)
	if state.is_empty():
		return {}
	state["player"]["stats"]["hp"] = 83
	var accessory: LtItemDef = item_defs.get(BEIMING_ITEM, null)
	if accessory == null:
		return {}
	state["inventory"]["owned"][BEIMING_ITEM] = 1
	var equip_deltas: Variant = LtLootLedger.equip(state, accessory, "accessory")
	if equip_deltas == null:
		return {}
	state = Reducer.apply(state, equip_deltas as Array) as Dictionary
	return state if SkeletonGameState.is_valid(state) else {}


func _source_hashes() -> Dictionary:
	var paths := [
		"res://reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.gd",
		"res://reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.tscn",
		"res://reports/next_stage/b01/source_setup_candidate_20261009/source_setup_candidate_capture.gd",
		"res://game/battle/world_sparring_candidate_factory.gd",
		"res://game/battle/world_sparring_mapper.gd",
		"res://labs/combat_rt_lab/presentation/battle_session.gd",
		"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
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
		report_file.close()
	print("B01_SOURCE_SETUP_DUEL_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
