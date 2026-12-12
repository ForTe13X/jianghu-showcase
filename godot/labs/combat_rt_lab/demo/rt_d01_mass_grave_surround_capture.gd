extends Control
## Saves two native Godot frames from the detached 3×6 surround comparison.

const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const OUTPUT_ENV := "JIANGHU_CAPTURE_DIR"


func _ready() -> void:
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null or session.state.is_empty():
		push_error("D01 surround capture requires a loaded detached playtest")
		get_tree().quit(1)
		return
	session.set_process(false)
	session.set_physics_process(false)
	var output_dir := OS.get_environment(OUTPUT_ENV)
	if output_dir.is_empty():
		output_dir = ProjectSettings.globalize_path("user://d01_surround_capture")
	if DirAccess.make_dir_recursive_absolute(output_dir) != OK:
		push_error("D01 surround capture cannot create %s" % output_dir)
		get_tree().quit(1)
		return
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	if not _save_frame(output_dir, "draft"):
		get_tree().quit(1)
		return

	var commands: Array[Dictionary] = []
	for actor_id: String in ["player", "robber_a", "robber_b"]:
		var actor: Dictionary = session.state["actors"][actor_id]
		var offered: Array = actor["deck_state"].get("candidates", [])
		var picked: Array[String] = []
		for index in mini(3, offered.size()):
			picked.append(String(offered[index]))
		commands.append({
			"schema_version": 1,
			"battle_id": String(session.state["battle_id"]),
			"delivery_tick": int(session.state["combat_tick"]),
			"seq": int(actor.get("last_command_seq", -1)) + 1,
			"request_id": "d01_surround_capture_%s" % actor_id,
			"actor_id": actor_id,
			"source": "manual" if actor_id == "player" else "npc",
			"kind": "draft_commit",
			"payload": {"card_instance_ids": picked},
		})
	var result: Dictionary = BattleStep.step(session.state, commands)
	if not result.get("ok", false) or String(result.get("state", {}).get("phase", "")) != "action":
		push_error("D01 surround capture could not commit the opening draft: %s" %
			str(result.get("diagnostics", [])))
		get_tree().quit(1)
		return
	session.state = result["state"]
	session._refresh()
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	if not _save_frame(output_dir, "action"):
		get_tree().quit(1)
		return
	print("D01_SURROUND_CAPTURE ", JSON.stringify({
		"scenario_id": session.scenario_id,
		"content_hash": session.state.get("content_hash", ""),
		"board": session.state["board"]["terrain"],
		"actor_cells": {
			"player": _cell(session.state, "player"),
			"robber_a": _cell(session.state, "robber_a"),
			"robber_b": _cell(session.state, "robber_b"),
		},
		"capture_kind": "native Godot ViewportTexture; scripted draft only",
	}))
	get_tree().quit()


func _save_frame(output_dir: String, phase: String) -> bool:
	var image := get_viewport().get_texture().get_image()
	var filename := "d01_surround_%s_%dx%d.png" % [phase,
		image.get_width(), image.get_height()]
	var path := output_dir.path_join(filename)
	var result := image.save_png(path)
	if result != OK:
		push_error("D01 surround capture failed at %s: %s" % [path, error_string(result)])
		return false
	print("D01_SURROUND_FRAME ", path, " ", image.get_width(), "x", image.get_height())
	return true


func _cell(state: Dictionary, actor_id: String) -> Array[int]:
	var actor: Dictionary = state["actors"][actor_id]
	return [int(actor["cell_x"]), int(actor["cell_y"])]
