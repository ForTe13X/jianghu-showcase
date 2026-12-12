extends Node
## Save the current C01 interactive scene's opening from Godot's own viewport.

const OUTPUT_DIR := "res://reports/next_stage/c01/live_opening_20261008"
const IMAGE_PATH := OUTPUT_DIR + "/c01_live_opening_20261008.png"
const REPORT_PATH := OUTPUT_DIR + "/capture_report.json"
const SOURCES := [
	"res://project.godot",
	"res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/presentation/party_orders.gd",
	"res://reports/next_stage/c01/live_opening_20261008/c01_live_opening_capture.gd",
	"res://reports/next_stage/c01/live_opening_20261008/c01_live_opening_capture.tscn",
]


func _ready() -> void:
	call_deferred("_capture_opening")


func _capture_opening() -> void:
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var output_directory := ProjectSettings.globalize_path(OUTPUT_DIR)
	if DirAccess.make_dir_recursive_absolute(output_directory) != OK:
		push_error("C01 live opening capture could not create its evidence directory")
		return
	var battle := get_node_or_null("../BattleLab")
	if battle == null or not battle.get("state") is Dictionary:
		push_error("C01 live opening capture could not read the interactive battle state")
		return
	var state: Dictionary = battle.get("state")
	var image := get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		push_error("C01 live opening capture received an empty Godot viewport image")
		return
	var absolute_image_path := ProjectSettings.globalize_path(IMAGE_PATH)
	var image_error := image.save_png(absolute_image_path)
	if image_error != OK:
		push_error("C01 live opening capture could not save its viewport image")
		return
	var actor_summaries: Dictionary = {}
	for actor_id_value in state.get("actors", {}).keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		actor_summaries[actor_id] = {
			"side": String(actor.get("side", "")),
			"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
			"control_mode": String(actor.get("control_mode", "")),
		}
	var report := {
		"schema_version": 1,
		"evidence_type": "c01_interactive_opening_godot_viewport_capture",
		"captured_utc": Time.get_datetime_string_from_system(true),
		"git_head": _git_head(),
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"scene": "res://reports/next_stage/c01/live_opening_20261008/c01_live_opening_capture.tscn",
		"scenario_id": String(state.get("scenario_id", "")),
		"battle_id": String(state.get("battle_id", "")),
		"combat_tick": int(state.get("combat_tick", -1)),
		"phase": String(state.get("phase", "")),
		"terminal_result": String(state.get("terminal_result", "")),
		"capture_method": "Godot running-scene ViewportTexture saved by this capture node; no desktop capture",
		"input_class": "No input was sent before this opening frame; the scene remains interactive after capture",
		"viewport_resolution": [image.get_width(), image.get_height()],
		"image": {
			"path": IMAGE_PATH.replace("res://", "godot/"),
			"sha256": _sha256_path(absolute_image_path),
		},
		"actors": actor_summaries,
		"source_sha256": _source_hashes(),
		"limits": [
			"This is an opening-state rendering check, not a gameplay result or human usability review.",
			"The capture does not exercise world battle entry, save, settlement, or rewards.",
			"B01 source portal and inner-wall geometry remains held; B01 world entry and B02 stay closed.",
		],
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("C01 live opening capture could not write its report")
		return
	report_file.store_string(JSON.stringify(report, "\t") + "\n")
	report_file.close()
	print("C01_LIVE_OPENING_CAPTURE " + JSON.stringify(report))


func _source_hashes() -> Array[Dictionary]:
	var hashes: Array[Dictionary] = []
	for source_path in SOURCES:
		var absolute_path := ProjectSettings.globalize_path(source_path)
		hashes.append({
			"path": source_path.replace("res://", "godot/"),
			"sha256": _sha256_path(absolute_path),
		})
	return hashes


func _sha256_path(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		return ""
	context.update(file.get_buffer(file.get_length()))
	return context.finish().hex_encode()


func _git_head() -> String:
	var output: Array = []
	if OS.execute("git", ["rev-parse", "HEAD"], output, true) != 0 or output.is_empty():
		return "unavailable"
	return String(output[0]).strip_edges()
