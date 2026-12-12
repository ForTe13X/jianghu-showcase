extends Control
## In-game evidence for detached B01 current HP/equipment setup mapping.

const SCENARIO_ID := "rt.scenario.b01_world_duel_control_hold"
const BATTLE_ID := "rt.battle.b01_source_setup_capture"
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const BEIMING_ITEM := "item.accessory.beiming_pei"
const OUTPUT_DIR := "res://reports/next_stage/b01/source_setup_candidate_20261009"
const OUTPUT_IMAGE := OUTPUT_DIR + "/source_setup_candidate_opening.png"
const OUTPUT_REPORT := OUTPUT_DIR + "/capture_report.json"
const PreflightService = preload("res://game/battle/world_sparring_preflight_service.gd")
const CandidateFactory = preload("res://game/battle/world_sparring_candidate_factory.gd")

var _errors: Array[String] = []


func _ready() -> void:
	call_deferred("_capture_candidate")


func _capture_candidate() -> void:
	var session := get_node_or_null("../Playtest") as RtBattleSession
	if session == null:
		_finish_error("the B01 detached presentation session is missing")
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var world_state := _make_source_world_state()
	if world_state.is_empty():
		_finish_error("could not assemble the source-matched player build and accessory")
		return
	var world_hash := StateHash.of(world_state)
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var legacy_libs: Dictionary = BattleAssembler.load_libs()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(world_state, item_defs)
	if source_setup == null:
		_finish_error("the legacy assembler could not build the source duel setup")
		return
	var source_setup_hash := StateHash.of(source_setup.to_dict())
	var inspection := PreflightService.inspect_duel(world_state, source_setup,
		legacy_libs, item_defs)
	var candidate := CandidateFactory.begin(inspection, SCENARIO_ID, BATTLE_ID, 71000)
	if not bool(candidate.get("ok", false)):
		_finish_error(String(candidate.get("reason", "the detached candidate was rejected")))
		return
	session.state = candidate["state"]
	session._refresh()
	_add_candidate_overlay(session.state, candidate)
	await get_tree().process_frame
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(OUTPUT_DIR))
	var image := get_viewport().get_texture().get_image()
	if image == null:
		_finish_error("the in-game viewport did not return an image")
		return
	var save_error := image.save_png(ProjectSettings.globalize_path(OUTPUT_IMAGE))
	if save_error != OK:
		_finish_error("the in-game viewport image could not be saved: %s" % error_string(save_error))
		return
	var unchanged_world := StateHash.of(world_state) == world_hash
	var unchanged_setup := StateHash.of(source_setup.to_dict()) == source_setup_hash
	if not unchanged_world or not unchanged_setup:
		_errors.append("candidate capture mutated its source world state or encounter setup")
	var player: Dictionary = session.state["actors"]["world_player"]
	var rival: Dictionary = session.state["actors"]["rival"]
	var held_topology_blockers: Array[Dictionary] = []
	for blocker_value: Variant in inspection.get("reasons", []):
		if typeof(blocker_value) == TYPE_DICTIONARY \
				and String((blocker_value as Dictionary).get("code", "")) == "unmapped_world_topology":
			held_topology_blockers.append((blocker_value as Dictionary).duplicate(true))
	var report := {
		"schema_version": 1,
		"evidence_type": "detached_b01_current_source_setup_in_game_capture",
		"capture_method": "Godot game viewport texture after scene render; no desktop screenshot path",
		"engine_version": String(Engine.get_version_info().get("string", "")),
		"git_head": _git_head(),
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"candidate_only": bool(candidate["candidate_only"]),
		"world_entry_allowed": bool(candidate["world_entry_allowed"]),
		"candidate_content_hash": String(candidate["content_hash"]),
		"candidate_setup_hash": String(candidate["setup_hash"]),
		"source_world_hash": String(inspection.get("source_hash", "")),
		"source_setup_hash": source_setup_hash,
		"mapping_version": int(candidate["mapping_version"]),
		"legacy_turn_ticks": int(candidate["setup_snapshot"]["legacy_turn_ticks"]),
		"player": {
			"source_actor_id": "world_player",
			"loadout_id": CONTROL_BUILD,
			"hp": int(player["stats"]["hp"]),
			"hp_max": int(player["stats"]["hp_max"]),
			"qi": int(player["stats"]["qi"]),
			"attack": int(player["stats"]["attack"]),
			"speed": int(player["stats"]["speed"]),
			"qi_regen_per_legacy_turn": int(player["qi_regen_per_legacy_turn"]),
			"equipped_accessory": BEIMING_ITEM,
		},
		"rival": {
			"source_actor_id": "world_rival",
			"hp": int(rival["stats"]["hp"]),
			"hp_max": int(rival["stats"]["hp_max"]),
			"qi_regen_per_legacy_turn": int(rival["qi_regen_per_legacy_turn"]),
		},
		"source_world_unchanged": unchanged_world,
		"source_setup_unchanged": unchanged_setup,
		"inspection_blockers": inspection.get("reasons", []),
		"held_topology_blockers": held_topology_blockers,
		"source_hashes": {
			"mapper": FileAccess.get_sha256(ProjectSettings.globalize_path(
				"res://game/battle/world_sparring_mapper.gd")),
			"candidate_factory": FileAccess.get_sha256(ProjectSettings.globalize_path(
				"res://game/battle/world_sparring_candidate_factory.gd")),
			"rt_battle_factory": FileAccess.get_sha256(ProjectSettings.globalize_path(
				"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")),
			"test": FileAccess.get_sha256(ProjectSettings.globalize_path(
				"res://tests/unit/test_world_sparring_mapper.gd")),
			"probe": FileAccess.get_sha256(ProjectSettings.globalize_path(
				"res://reports/next_stage/b01/source_setup_candidate_20261009/source_setup_candidate_capture.gd")),
			"scene": FileAccess.get_sha256(ProjectSettings.globalize_path(
				"res://reports/next_stage/b01/source_setup_candidate_20261009/source_setup_candidate_capture.tscn")),
		},
		"image": {
			"path": "godot/reports/next_stage/b01/source_setup_candidate_20261009/source_setup_candidate_opening.png",
			"size_px": [image.get_width(), image.get_height()],
			"sha256": FileAccess.get_sha256(ProjectSettings.globalize_path(OUTPUT_IMAGE)),
		},
		"errors": _errors.duplicate(),
		"ok": _errors.is_empty() and unchanged_world and unchanged_setup
			and not bool(candidate["world_entry_allowed"]),
	}
	var report_file := FileAccess.open(OUTPUT_REPORT, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 candidate capture report could not be opened for writing")
		return
	report_file.store_string(JSON.stringify(report, "\t") + "\n")
	report_file.close()
	print("B01 detached source-setup capture: %s; %dx%d; player HP=%d/%d, Qi=%d, speed=%d, setup=%s" % [
		OUTPUT_IMAGE, image.get_width(), image.get_height(), int(player["stats"]["hp"]),
		int(player["stats"]["hp_max"]), int(player["stats"]["qi"]),
		int(player["stats"]["speed"]), String(candidate["setup_hash"])])
	if not report["ok"]:
		push_error("B01 candidate capture did not satisfy its evidence checks: %s" % str(_errors))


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


func _add_candidate_overlay(state: Dictionary, candidate: Dictionary) -> void:
	var player: Dictionary = state["actors"]["world_player"]
	var stats: Dictionary = player["stats"]
	var plate := PanelContainer.new()
	plate.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	plate.offset_left = 26.0
	plate.offset_right = -26.0
	plate.offset_top = -70.0
	plate.offset_bottom = -14.0
	plate.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plate.z_index = 80
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.035, 0.055, 0.065, 0.94)
	style.border_color = Color(0.60, 0.67, 0.53, 0.95)
	style.set_border_width_all(1)
	style.set_corner_radius_all(8)
	style.content_margin_left = 12.0
	style.content_margin_right = 12.0
	style.content_margin_top = 4.0
	style.content_margin_bottom = 4.0
	plate.add_theme_stylebox_override("panel", style)
	var label := Label.new()
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	label.add_theme_color_override("font_color", Color(0.90, 0.91, 0.81))
	label.add_theme_font_size_override("font_size", 11)
	label.text = "B01 CANDIDATE  •  Chen Yu %d/%d HP  •  Qi %d (+%d per 30 ticks)  •  ATK %d  •  SPD %d  •  Beiming Pei\n" % [
		int(stats["hp"]), int(stats["hp_max"]), int(stats["qi"]),
		int(player["qi_regen_per_legacy_turn"]), int(stats["attack"]), int(stats["speed"])] \
		+ "WORLD ENTRY HELD: source portal / wall geometry unresolved  •  SETUP " \
		+ String(candidate["setup_hash"]).substr(0, 12)
	plate.add_child(label)
	add_child(plate)


func _finish_error(message: String) -> void:
	_errors.append(message)
	push_error("B01 detached source-setup capture failed: %s" % message)


func _git_head() -> String:
	var output: Array = []
	var result := OS.execute("git", ["rev-parse", "HEAD"], output, true)
	return String(output[0]).strip_edges() if result == 0 and not output.is_empty() else ""
