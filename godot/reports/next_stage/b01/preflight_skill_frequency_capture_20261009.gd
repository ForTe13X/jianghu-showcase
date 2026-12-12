extends Control
## Captures the real B01 read-only preflight through the Godot game viewport.

const VIEW_SCENE := preload("res://game/battle/world_sparring_preflight_view.tscn")
const PREFLIGHT_SERVICE := preload("res://game/battle/world_sparring_preflight_service.gd")
const SCREENSHOT_PATH := \
	"res://reports/next_stage/b01/preflight_skill_frequency_20261009.png"
const REPORT_PATH := \
	"res://reports/next_stage/b01/preflight_skill_frequency_20261009.json"
const SOURCE_PATHS := [
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_view.tscn",
	"res://game/battle/world_sparring_preflight_service.gd",
	"res://game/battle/world_sparring_mapper.gd",
	"res://game/battle/data/rt_world_sparring_deck_candidates_v1.json",
	"res://reports/next_stage/b01/preflight_skill_frequency_capture_20261009.gd",
	"res://reports/next_stage/b01/preflight_skill_frequency_capture_20261009.tscn",
]


func _ready() -> void:
	call_deferred("_capture")


func _capture() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var legacy_libs: Dictionary = BattleAssembler.load_libs()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, item_defs)
	if source_setup == null:
		push_error("Preflight capture could not assemble the real Qinghe duel")
		get_tree().quit(1)
		return
	var inspection: Dictionary = PREFLIGHT_SERVICE.inspect_duel(
		state, source_setup, legacy_libs, item_defs)
	var view: Control = VIEW_SCENE.instantiate() as Control
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(view)
	view.call("present_inspection", inspection, false)
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var screenshot_image := get_viewport().get_texture().get_image()
	var screenshot_error := screenshot_image.save_png(SCREENSHOT_PATH)
	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var notice := String((view.get_node("Center/Panel/Content/NoticeLabel") as Label).text)
	var breakdown := String((view.get_node("Center/Panel/Content/DeckLabel") as Label).text)
	var blockers := view.get_node(
		"Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var blocker_text := ""
	for child: Node in blockers.get_children():
		if child is Label:
			blocker_text += (child as Label).text + "\n"
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_preflight_source_skill_frequency_viewport_capture",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"mapping_version": int(inspection.get("mapping_version", -1)),
		"mapping_ok": bool(inspection.get("ok", false)),
		"route_ready": false,
		"visible_notice": notice,
		"visible_deck_breakdown": breakdown,
		"visible_blockers": blocker_text,
		"checks": {
			"production_mapping_still_blocked": not bool(inspection.get("ok", false)),
			"source_skill_frequencies_visible": breakdown.contains("横扫千军 ×2") \
				and breakdown.contains("寒潭掌 ×2") and breakdown.contains("柳叶飞刀 ×2") \
				and breakdown.contains("破风刀 ×2") and breakdown.contains("朴刀劈砍 ×2"),
			"candidate_only_notice_visible": notice.contains("未纳入正式内容"),
			"source_geometry_blocker_visible": blocker_text.contains("尚未完成来源地图映射"),
			"start_button_disabled": start_button.disabled,
			"viewport_png_saved": screenshot_error == OK,
		},
		"capture": {
			"path": "godot/reports/next_stage/b01/preflight_skill_frequency_20261009.png",
			"method": "Godot in-game ViewportTexture saved by scene-owned capture script",
			"error": screenshot_error,
			"resolution": [screenshot_image.get_width(), screenshot_image.get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": {},
		"limits": [
			"Automated read-only preflight capture; no battle starts.",
			"This is not human usability or balance evidence.",
		],
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("Preflight capture report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_PREFLIGHT_SKILL_FREQUENCY_CAPTURE " + JSON.stringify(report))
	get_tree().quit()


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
