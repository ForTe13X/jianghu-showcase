extends Node
## Reproducible in-game capture of the real B01 refusal preflight.

const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const VIEW_SCENE := preload("res://game/battle/world_sparring_preflight_view.tscn")
const SCREENSHOT_PATH := "res://reports/next_stage/b01/b01_ac09_real_build_refusal_20261007.png"
const REPORT_PATH := "res://reports/next_stage/b01/b01_ac09_real_build_refusal_20261007.json"
const SOURCE_PATHS := [
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_view.tscn",
	"res://game/battle/world_sparring_mapper.gd",
	"res://tests/unit/test_world_sparring_preflight_view.gd",
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json",
	"res://reports/next_stage/b01/b01_ac09_preflight_capture_probe.gd",
	"res://reports/next_stage/b01/b01_ac09_preflight_capture_probe.tscn",
]

var _start_intent_count := 0


func _ready() -> void:
	call_deferred("_capture_real_build_refusal")


func _capture_real_build_refusal() -> void:
	var state: Dictionary = SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var source_state_hash := StateHash.of(state)
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, item_defs)
	var legacy_libs: Dictionary = BattleAssembler.load_libs()
	var rt_content: Dictionary = RtContentLoader.load_directory(RT_CONTENT_DIR)
	if source_setup == null or rt_content.is_empty():
		push_error("B01 AC-09 capture could not build the real world duel setup or RT content pin")
		return

	var inspection: Dictionary = WorldSparringMapper.inspect_duel(state, source_setup,
		legacy_libs, item_defs, String(rt_content.get("content_hash", "")))
	var view: Control = VIEW_SCENE.instantiate() as Control
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(view)
	view.start_requested.connect(_on_start_requested)
	view.call("present_inspection", inspection, true)
	await get_tree().process_frame
	await RenderingServer.frame_post_draw

	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var blocker_list := view.get_node("Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var blocker_text: Array[String] = []
	var blocker_rows: Array[Dictionary] = []
	for reason_value: Variant in inspection.get("reasons", []):
		if typeof(reason_value) == TYPE_DICTIONARY:
			var reason: Dictionary = reason_value
			blocker_rows.append({"code": String(reason.get("code", "")),
				"source_id": String(reason.get("source_id", ""))})
	for child: Node in blocker_list.get_children():
		if child is Label:
			blocker_text.append((child as Label).text)
	var rendered_blockers := "\n".join(blocker_text)
	var no_demo_cards := not rendered_blockers.contains("rt.skill.causeway") \
		and not rendered_blockers.contains("loader_smoke") \
		and String((view.get_node("Center/Panel/Content/NoticeLabel") as Label).text).contains("不会替换成演示牌组")
	var all_blockers_rendered := blocker_text.size() == blocker_rows.size()
	var initial_hash := StateHash.of(state)
	start_button.pressed.emit()
	await get_tree().process_frame

	var screenshot_error := get_viewport().get_texture().get_image().save_png(SCREENSHOT_PATH)
	var source_hashes: Dictionary = {}
	for source_path: String in SOURCE_PATHS:
		source_hashes[source_path.trim_prefix("res://")] = _sha256(source_path)
	var final_hash := StateHash.of(state)
	var state_unchanged := source_state_hash == final_hash
	var mapping_rejected := not bool(inspection.get("ok", false))
	var capture_passed := mapping_rejected and start_button.disabled and _start_intent_count == 0 \
		and no_demo_cards and all_blockers_rendered and state_unchanged and screenshot_error == OK
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_ac09_real_build_refusal_preflight",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"project_root": ProjectSettings.globalize_path("res://"),
		"scene": "res://game/battle/world_sparring_preflight_view.tscn",
		"setup_hash": String(inspection.get("setup_hash", "")),
		"mapping_version": int(inspection.get("mapping_version", -1)),
		"mapping_ok": bool(inspection.get("ok", false)),
		"pass": capture_passed,
		"checks": {
			"real_setup_present": source_setup != null,
			"mapping_rejected": mapping_rejected,
			"all_blockers_rendered": all_blockers_rendered,
			"start_button_disabled": start_button.disabled,
			"start_intents_after_disabled_press": _start_intent_count,
			"no_demo_or_smoke_cards_suggested": no_demo_cards,
			"source_state_unchanged": state_unchanged,
			"viewport_png_saved": screenshot_error == OK,
		},
		"source_reason_count": blocker_rows.size(),
		"source_reasons": blocker_rows,
		"view": {
			"player": String((view.get_node("Center/Panel/Content/BuildLabel") as Label).text),
			"resources": String((view.get_node("Center/Panel/Content/ResourceLabel") as Label).text),
			"opponent": String((view.get_node("Center/Panel/Content/OpponentLabel") as Label).text),
			"decision": String((view.get_node("Center/Panel/Content/StateLabel") as Label).text),
			"start_button_disabled": start_button.disabled,
			"start_intents_after_disabled_press": _start_intent_count,
			"no_demo_or_smoke_cards_suggested": no_demo_cards,
			"rendered_blockers": blocker_text,
		},
		"read_only": {
			"source_state_hash_before": source_state_hash,
			"source_state_hash_before_disabled_press": initial_hash,
			"source_state_hash_after": final_hash,
			"unchanged": source_state_hash == final_hash,
		},
		"capture": {
			"path": "godot/reports/next_stage/b01/b01_ac09_real_build_refusal_20261007.png",
			"method": "Godot in-game ViewportTexture saved by the scene-owned capture probe",
			"error": screenshot_error,
			"resolution": [get_viewport().get_texture().get_width(), get_viewport().get_texture().get_height()],
		},
		"source_sha256": source_hashes,
		"limits": [
			"Automated in-game capture and disabled-button signal check; no independent human input was performed.",
			"B01 world battle entry, save, settlement, rewards, and world mutation were not invoked.",
		],
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 AC-09 capture report could not be written")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_AC09_CAPTURE " + JSON.stringify(report))


func _on_start_requested() -> void:
	_start_intent_count += 1


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
