extends Control
## Captures the B01 defeat board from its live Godot viewport for marker review.

const OUTPUT_PATH := "res://reports/next_stage/b01/b01_exit_marker_defeat_after_fix_20261007.png"
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const SCENARIO_ID := "rt.scenario.b01_world_duel_baseline_hold_timing"
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")


func _ready() -> void:
	var battle := get_node_or_null("Playtest") as RtBattleSession
	if battle == null:
		push_error("B01 exit-marker capture is missing its detached playtest child")
		get_tree().quit()
		return
	battle.set_process(false)
	battle.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if content == null:
		push_error("B01 exit-marker capture could not load its detached candidate content")
		get_tree().quit()
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_exit_marker_capture", 71000)
	if typeof(state) != TYPE_DICTIONARY or state.is_empty():
		push_error("B01 exit-marker capture could not initialize the detached candidate duel")
		get_tree().quit()
		return
	var commands: Array[Dictionary] = [
		_draft_command(state, "world_player", _first_candidates(state, "world_player", 3), "manual"),
		_draft_command(state, "rival", _first_candidates(state, "rival", 3), "npc"),
	]
	var result: Dictionary = BattleStep.step(state, commands)
	if not result.get("ok", false) or String(result.get("state", {}).get("phase", "")) != "action":
		push_error("B01 exit-marker capture could not commit its detached opening draft")
		get_tree().quit()
		return
	battle.state = result["state"]
	battle._refresh()
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	var save_error := image.save_png(OUTPUT_PATH)
	if save_error != OK:
		push_error("B01 exit-marker capture failed: %s" % error_string(save_error))
	else:
		print("B01 exit-marker capture saved: %s (%s×%s)" % [OUTPUT_PATH,
			image.get_width(), image.get_height()])
	get_tree().quit()


func _first_candidates(state: Dictionary, actor_id: String, count: int) -> Array[String]:
	var result: Array[String] = []
	var candidates: Array = state["actors"][actor_id]["deck_state"].get("candidates", [])
	for index in mini(count, candidates.size()):
		result.append(String(candidates[index]))
	return result


func _draft_command(state: Dictionary, actor_id: String, card_ids: Array[String],
		source: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {
		"schema_version": 1,
		"battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "b01_exit_marker_%s" % actor_id,
		"actor_id": actor_id,
		"source": source,
		"kind": "draft_commit",
		"payload": {"card_instance_ids": card_ids},
	}
