extends Control
## In-game Godot viewport capture for the source-matched B01 deck summary.

const VIEW_SCENE := preload("res://game/battle/world_sparring_preflight_view.tscn")
const PREFLIGHT_SERVICE := preload("res://game/battle/world_sparring_preflight_service.gd")
const SCREENSHOT_PATH := \
	"res://reports/next_stage/b01/b01_preflight_deck_candidate_summary_20261007.png"
const REPORT_PATH := \
	"res://reports/next_stage/b01/b01_preflight_deck_candidate_view_capture_20261007.json"
const SOURCE_PATHS := [
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_view.tscn",
	"res://game/battle/world_sparring_preflight_service.gd",
	"res://game/battle/world_sparring_mapper.gd",
	"res://game/battle/data/rt_world_sparring_deck_candidates_v1.json",
	"res://reports/next_stage/b01/b01_preflight_deck_candidate_capture_probe.gd",
	"res://reports/next_stage/b01/b01_preflight_deck_candidate_capture_probe.tscn",
]


func _ready() -> void:
	call_deferred("_capture_preflight")


func _capture_preflight() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var legacy_libs: Dictionary = BattleAssembler.load_libs()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, item_defs)
	if source_setup == null:
		push_error("B01 deck candidate capture could not assemble the real Qinghe duel")
		return
	var inspection: Dictionary = PREFLIGHT_SERVICE.inspect_duel(
		state, source_setup, legacy_libs, item_defs)
	var view: Control = VIEW_SCENE.instantiate() as Control
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(view)
	view.call("present_inspection", inspection, false)
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var notice := String((view.get_node("Center/Panel/Content/NoticeLabel") as Label).text)
	var blocker_list := view.get_node(
		"Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var blocker_text := ""
	for child: Node in blocker_list.get_children():
		if child is Label:
			blocker_text += (child as Label).text + "\n"
	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var screenshot_error := get_viewport().get_texture().get_image().save_png(SCREENSHOT_PATH)
	var preview: Dictionary = inspection.get("setup_preview", {})
	var player_deck: Dictionary = preview.get("rt_deck_candidate_preview", {})
	var opponent: Dictionary = preview.get("opponent_preview", {})
	var rival_deck: Dictionary = opponent.get("rt_deck_candidate_preview", {})
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_preflight_experiment_deck_summary_capture",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"mapping_version": int(inspection.get("mapping_version", -1)),
		"mapping_ok": bool(inspection.get("ok", false)),
		"route_ready": false,
		"visible_deck_summary": notice,
		"player_deck": {
			"id": String(player_deck.get("candidate_deck_id", "")),
			"cards": _card_count(player_deck),
			"status": String(player_deck.get("status", "")),
		},
		"rival_deck": {
			"id": String(rival_deck.get("candidate_deck_id", "")),
			"cards": _card_count(rival_deck),
			"status": String(rival_deck.get("status", "")),
		},
		"topology_decision": "keep_blocked_until_source_cell_geometry_is_authoritative",
		"visible_blockers": blocker_text,
		"checks": {
			"production_mapping_still_blocked": not bool(inspection.get("ok", false)),
			"narrow_alley_blocker_visible": blocker_text.contains("topology.arena.narrow_alley"),
			"source_geometry_mapping_incomplete_visible": blocker_text.contains("尚未完成来源地图映射"),
			"start_button_disabled": start_button.disabled,
			"offline_candidate_counts_visible": notice.contains("你 8 张/对手 4 张"),
			"candidate_status_visible": notice.contains("未纳入正式内容"),
			"screenshot_saved": screenshot_error == OK,
		},
		"capture": {
			"path": "godot/reports/next_stage/b01/b01_preflight_deck_candidate_summary_20261007.png",
			"method": "Godot game ViewportTexture saved by this in-game probe",
			"error": screenshot_error,
			"resolution": [get_viewport().get_texture().get_width(),
				get_viewport().get_texture().get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": {},
		"limits": [
			"The preflight and candidate decks are read-only experiment evidence; no battle starts.",
			"The capture is automated and does not establish human usability or balance.",
		],
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 deck candidate capture report could not be written")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_PREFLIGHT_DECK_CANDIDATE_CAPTURE " + JSON.stringify(report))
	get_tree().quit()


func _card_count(deck_preview: Dictionary) -> int:
	var deck_value: Variant = deck_preview.get("candidate_deck", {})
	if typeof(deck_value) != TYPE_DICTIONARY:
		return -1
	var cards_value: Variant = (deck_value as Dictionary).get("cards", null)
	return (cards_value as Array).size() if typeof(cards_value) == TYPE_ARRAY else -1


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
