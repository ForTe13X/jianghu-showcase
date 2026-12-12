extends Node
## Captures the actual game viewport without relying on the MCP screenshot IPC.

const OUTPUT_PATH := "res://reports/next_stage/b01/b01_jingang_source_statline_opening_20261008.png"


func _ready() -> void:
	_capture_after_scene_ready.call_deferred()


func _capture_after_scene_ready() -> void:
	await get_tree().create_timer(2.0, true).timeout
	await RenderingServer.frame_post_draw
	var session := get_node_or_null("../Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		push_error("B01 statline capture could not read the detached battle session")
		return
	var image := get_viewport().get_texture().get_image()
	if image == null:
		push_error("B01 statline capture could not read the game viewport")
		return
	var absolute_path := ProjectSettings.globalize_path(OUTPUT_PATH)
	var save_error := image.save_png(absolute_path)
	if save_error != OK:
		push_error("B01 statline capture save failed: %s" % error_string(save_error))
		return
	var player: Dictionary = session.state["actors"]["world_player"]
	var boss: Dictionary = session.state["actors"]["world_boss_jingang"]
	print("B01 in-game opening captured: %s; %dx%d; phase=%s; tick=%d; Chen Yu HP=%d; Jin'gang HP=%d" % [
		OUTPUT_PATH, image.get_width(), image.get_height(), String(session.state["phase"]),
		int(session.state["combat_tick"]), int(player["stats"]["hp"]), int(boss["stats"]["hp"])])
