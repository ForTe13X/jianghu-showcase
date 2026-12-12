extends GutTest


func _catalog() -> Dictionary:
	var loaded := QingheBattleVisualManifest.load_default()
	assert_true(bool(loaded["admitted"]))
	return (loaded["catalog"] as Dictionary).duplicate(true)


func _arena() -> TacticalMapSpec:
	var arena := BattleAssembler.load_arena("topology.arena.qinghe_east_teahouse_floor_1")
	assert_not_null(arena)
	return arena


func _beat(kind: String, actor: String = "", target: String = "") -> Dictionary:
	return {"seq": 0, "turn": 1, "kind": kind, "actor_id": actor,
		"target_id": target, "skill_id": "", "amount": 0, "text": "",
		"source_event_refs": [0], "unit_updates": [], "position_updates": [],
		"animation_cue": "", "planned_positions": [], "obstacle_key": "",
		"use_kind": ""}


func _replay(beats: Array) -> Dictionary:
	return {
		"schema_version": 1,
		"source": {"report_schema_version": 3, "encounter_id": "fixture",
			"topology_id": "topology.arena.qinghe_east_teahouse_floor_1",
			"seed": 1, "final_state_hash": "receipt-only"},
		"units": [
			{"unit_id": "player", "character_id": "npc.qinghe.chen_yu",
				"side": "player", "zone": "", "cell": [], "wave": 0,
				"hp_start": 100, "hp_max": 100},
			{"unit_id": "a_he", "character_id": "npc.qinghe.a_he",
				"side": "enemy", "zone": "", "cell": [], "wave": 0,
				"hp_start": 90, "hp_max": 90},
		],
		"beats": beats,
	}


func _deploy(actor: String, zone: String, cell: Array) -> Dictionary:
	var beat := _beat("deploy", actor)
	beat["position_updates"] = [{"unit_id": actor, "zone": zone, "cell": cell.duplicate()}]
	return beat


func _move(actor: String, zone: String, cell: Array) -> Dictionary:
	var beat := _beat("move_cue", actor)
	beat["position_updates"] = [{"unit_id": actor, "zone": zone, "cell": cell.duplicate()}]
	return beat


func test_identity_selection_uses_only_exact_projected_character_id() -> void:
	var catalog := _catalog()
	var chen := QingheBattleVisualConsumer.actor_for_unit({
		"character_id": "npc.qinghe.chen_yu", "unit_id": "shen_shuoshu",
		"display_name": "A-He", "side": "enemy", "filename": "a_he.png"}, catalog)
	assert_eq(String(chen["file_id"]), "actor.chen_yu")
	var a_he := QingheBattleVisualConsumer.actor_for_unit({
		"character_id": "npc.qinghe.a_he", "unit_id": "player",
		"display_name": "Shen", "side": "player", "filename": "shen_shuoshu.png"}, catalog)
	assert_eq(String(a_he["file_id"]), "actor.a_he")
	var shen := QingheBattleVisualConsumer.actor_for_unit({
		"character_id": "npc.qinghe.shen_shuoshu", "unit_id": "a_he"}, catalog)
	assert_eq(String(shen["file_id"]), "actor.shen_shuoshu")
	assert_true(QingheBattleVisualConsumer.actor_for_unit({
		"unit_id": "npc.qinghe.chen_yu", "display_name": "Chen Yu"}, catalog).is_empty())
	assert_true(QingheBattleVisualConsumer.actor_for_unit({
		"character_id": "npc.qinghe.unknown", "filename": "chen_yu.png"}, catalog).is_empty())


func test_cardinal_facing_and_invalid_delta_table_is_exact() -> void:
	var facing := QingheBattleVisualConsumer.cardinal_facing_from_global_cells
	assert_eq(facing.call([4, 4], [4, 5]), "south")
	assert_eq(facing.call([4, 4], [3, 4]), "west")
	assert_eq(facing.call([4, 4], [5, 4]), "east")
	assert_eq(facing.call([4, 4], [4, 3]), "north")
	for invalid in [[4, 4], [5, 5], [6, 4], [4, 2], [], [4]]:
		assert_eq(facing.call([4, 4], invalid), "")
	var arena := _arena()
	assert_eq(QingheBattleVisualConsumer.facing_between_positions(arena,
		{"zone": "teahouse_west", "cell": [4, 2]},
		{"zone": "teahouse_east", "cell": [0, 2]}), "east",
		"facing uses exact cross-zone global cells")


func test_frame_selection_is_exact_nearest_cell_metadata_and_deterministic() -> void:
	var catalog := _catalog()
	var first := QingheBattleVisualConsumer.frame_descriptor(
		"npc.qinghe.chen_yu", "walk", "west", 6, catalog)
	var second := QingheBattleVisualConsumer.frame_descriptor(
		"npc.qinghe.chen_yu", "walk", "west", 6, catalog)
	assert_eq(first, second)
	assert_eq(first["region"], [288, 48, 48, 48])
	assert_eq(int(first["atlas_column"]), 6)
	assert_eq(first["pivot"], [24.0, 44.0])
	assert_eq(int(first["fps"]), 8)
	assert_true(bool(first["loop"]))
	assert_eq(QingheBattleVisualConsumer.snapshot_frame_ordinal(9, 4), 1)
	assert_eq(QingheBattleVisualConsumer.live_frame_ordinal(0.26, 8, 4), 2)
	assert_eq(QingheBattleVisualConsumer.live_frame_ordinal(-1.0, 8, 4), -1)
	assert_true(QingheBattleVisualConsumer.frame_descriptor(
		"npc.qinghe.a_he", "skill_fist_sweeping_arc", "south", 0, catalog).is_empty())


func test_seven_exact_technique_pairs_are_content_distinct_and_mismatch_falls_back() -> void:
	var catalog := _catalog()
	var body_ids := {}
	var body_hashes := {}
	var fx_ids := {}
	var fx_hashes := {}
	for pair_v in QingheBattleVisualManifest.TECHNIQUE_PAIRS:
		var pair: Array = pair_v
		var resolved := QingheBattleVisualConsumer.technique_descriptor(
			"npc.qinghe.chen_yu", String(pair[0]), String(pair[1]), "east", 2, catalog)
		assert_true(bool(resolved["admitted"]))
		assert_eq(String(resolved["body"]["clip_id"]), String(pair[2]))
		assert_eq(String(resolved["fx"]["clip_id"]), String(pair[3]))
		body_ids[resolved["body"]["clip_id"]] = true
		body_hashes[resolved["body"]["ordered_frame_rgba_sha256"]] = true
		fx_ids[resolved["fx"]["clip_id"]] = true
		fx_hashes[resolved["fx"]["ordered_frame_rgba_sha256"]] = true
	assert_eq(body_ids.size(), 7)
	assert_eq(body_hashes.size(), 7)
	assert_eq(fx_ids.size(), 7)
	assert_eq(fx_hashes.size(), 7)
	var mismatch := QingheBattleVisualConsumer.technique_descriptor(
		"npc.qinghe.chen_yu", String(QingheBattleVisualManifest.TECHNIQUE_PAIRS[0][0]),
		String(QingheBattleVisualManifest.TECHNIQUE_PAIRS[1][1]), "south", 0, catalog)
	assert_false(bool(mismatch["admitted"]))
	assert_true((mismatch["body"] as Dictionary).is_empty())
	assert_true((mismatch["fx"] as Dictionary).is_empty())
	var wrong_owner := QingheBattleVisualConsumer.technique_descriptor(
		"npc.qinghe.a_he", String(QingheBattleVisualManifest.TECHNIQUE_PAIRS[0][0]),
		String(QingheBattleVisualManifest.TECHNIQUE_PAIRS[0][1]), "south", 0, catalog)
	assert_false(bool(wrong_owner["admitted"]), "resident cannot borrow Chen Yu body or FX")


func test_basic_attack_uses_each_exact_actor_body_and_no_skill_fx() -> void:
	var catalog := _catalog()
	var paths := {}
	for character_id in QingheBattleVisualManifest.ACTOR_IDS:
		var resolved := QingheBattleVisualConsumer.technique_descriptor(
			character_id, "", "basic_attack", "north", 3, catalog)
		assert_true(bool(resolved["admitted"]))
		assert_eq(String(resolved["kind"]), "basic_attack")
		assert_eq(String(resolved["body"]["character_id"]), character_id)
		assert_true((resolved["fx"] as Dictionary).is_empty())
		paths[resolved["body"]["atlas_path"]] = true
	assert_eq(paths.size(), 3)
	assert_false(bool(QingheBattleVisualConsumer.technique_descriptor(
		"npc.qinghe.a_he", "skill.fake", "basic_attack", "south", 0, catalog)["admitted"]))


func test_obstacles_bind_only_exact_topology_and_key() -> void:
	var catalog := _catalog()
	var expected := {}
	for pair_v in QingheBattleVisualManifest.OBSTACLE_PAIRS:
		var pair: Array = pair_v
		var descriptor := QingheBattleVisualConsumer.obstacle_descriptor(
			String(pair[0]), String(pair[1]), catalog)
		assert_false(descriptor.is_empty())
		expected[String(pair[0]) + "/" + String(pair[1])] = descriptor["region"]
	assert_eq(expected.size(), 7)
	assert_true(QingheBattleVisualConsumer.obstacle_descriptor(
		"topology.arena.qinghe_spatial_lane", "tea_counter", catalog).is_empty())
	assert_true(QingheBattleVisualConsumer.obstacle_descriptor(
		"topology.arena.unknown", "market_mud", catalog).is_empty())


func test_snapshot_commands_copy_routes_but_only_position_updates_move_actors() -> void:
	var deploy_player := _deploy("player", "teahouse_west", [0, 2])
	var deploy_a_he := _deploy("a_he", "teahouse_east", [4, 2])
	var path := _beat("path", "player", "a_he")
	path["planned_positions"] = [
		{"zone": "teahouse_west", "cell": [0, 2]},
		{"zone": "teahouse_west", "cell": [1, 2]},
		{"zone": "teahouse_west", "cell": [2, 2]},
	]
	var move := _move("player", "teahouse_west", [1, 2])
	var replay := _replay([deploy_player, deploy_a_he, path, move])
	var before := JSON.stringify(replay)
	var arena := _arena()
	var arena_before := JSON.stringify(arena.to_dict())
	var receipt := QingheBattleVisualConsumer.build_snapshot_commands(
		replay, arena, _catalog(), true)
	assert_true(bool(receipt["pack_active"]))
	assert_eq(receipt["commands"][2]["planned_positions"], path["planned_positions"])
	assert_false((receipt["commands"][2] as Dictionary).has("position"),
		"path is an overlay only")
	assert_eq(receipt["commands"][3]["from"], {"zone": "teahouse_west", "cell": [0, 2]})
	assert_eq(receipt["commands"][3]["position"], {"zone": "teahouse_west", "cell": [1, 2]})
	assert_true(bool(receipt["commands"][3]["cardinal"]))
	assert_eq(String(receipt["commands"][3]["facing"]), "east")
	assert_eq(String(receipt["commands"][3]["visual"]["clip_id"]), "walk")
	assert_eq(JSON.stringify(replay), before)
	assert_eq(JSON.stringify(arena.to_dict()), arena_before)
	var again := QingheBattleVisualConsumer.build_snapshot_commands(replay, arena, _catalog(), true)
	assert_eq(receipt, again, "snapshot command map is byte-deterministic for equal inputs")
	var disabled := QingheBattleVisualConsumer.build_snapshot_commands(replay, arena, _catalog(), false)
	assert_false(bool(disabled["pack_active"]))
	assert_ne(JSON.stringify(receipt), JSON.stringify(disabled))


func test_invalid_movement_snaps_without_cardinal_walk_or_invented_cells() -> void:
	for cell in [[0, 2], [1, 3], [2, 2]]:
		var replay := _replay([
			_deploy("player", "teahouse_west", [0, 2]),
			_move("player", "teahouse_west", cell),
		])
		var receipt := QingheBattleVisualConsumer.build_snapshot_commands(
			replay, _arena(), _catalog(), true)
		var command: Dictionary = receipt["commands"][1]
		assert_false(bool(command["cardinal"]))
		assert_eq(String(command["facing"]), "south")
		assert_eq(String(command["visual"]["clip_id"]), "idle")
		assert_eq(command["position"], {"zone": "teahouse_west", "cell": cell})
	var missing := _replay([_deploy("player", "teahouse_west", [0, 2]),
		_beat("move_cue", "player")])
	var missing_receipt := QingheBattleVisualConsumer.build_snapshot_commands(
		missing, _arena(), _catalog(), true)
	assert_false((missing_receipt["commands"][1] as Dictionary).has("position"))


func test_contact_changes_only_exact_cardinal_facing_and_technique_reads_animation_cue() -> void:
	var contact := _beat("contact", "player", "a_he")
	var technique := _beat("technique", "player", "a_he")
	technique["skill_id"] = "skill.fist.hengsao_qianjun"
	technique["animation_cue"] = "fist_sweeping_arc"
	technique["skill_cue"] = "blade_thunder_strike"
	var replay := _replay([
		_deploy("player", "teahouse_west", [4, 2]),
		_deploy("a_he", "teahouse_east", [0, 2]), contact, technique,
	])
	var receipt := QingheBattleVisualConsumer.build_snapshot_commands(
		replay, _arena(), _catalog(), true)
	assert_eq(String(receipt["commands"][2]["facing"]), "east")
	assert_false(bool(receipt["commands"][2]["moved"]))
	assert_eq(receipt["commands"][2].get("position", null), null)
	assert_eq(String(receipt["commands"][3]["technique"]["animation_cue"]),
		"fist_sweeping_arc")
	assert_eq(String(receipt["commands"][3]["technique"]["body"]["clip_id"]),
		"skill_fist_sweeping_arc")


func test_reported_updates_alone_select_reaction_and_down_states() -> void:
	var hit := _beat("hit", "player", "a_he")
	hit["unit_updates"] = [{"unit_id": "a_he", "hp_after": 10, "gesture": "hit"}]
	var death := _beat("death", "player", "a_he")
	death["unit_updates"] = [{"unit_id": "a_he", "hp_after": 0, "gesture": "down"}]
	assert_eq(QingheBattleVisualConsumer.transition_for_beat("IDLE", hit),
		{"state": "REACTION", "settles_to": "IDLE"})
	assert_eq(QingheBattleVisualConsumer.transition_for_beat("IDLE", death),
		{"state": "DOWN", "settles_to": "DOWN"})
	assert_eq(QingheBattleVisualConsumer.transition_for_beat("DOWN", _beat("technique")),
		{"state": "DOWN", "settles_to": "DOWN"})
	assert_eq(QingheBattleVisualConsumer.transition_for_beat("IDLE", _beat("result")),
		{"state": "TERMINAL", "settles_to": "TERMINAL"})
