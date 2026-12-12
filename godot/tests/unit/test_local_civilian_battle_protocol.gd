extends GutTest
## Shape/compatibility evidence. Actual replay/law/terminal tests live in the
## separate transaction suite; edited receipt fixtures never authorize gameplay.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol.gd")
const OldProtocol = preload("res://game/battle/civilian_battle_protocol.gd")
const Tx = preload("res://game/battle/local_civilian_battle_transaction.gd")
const Catalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const LifeCatalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")


func test_new_protocol_is_a_separate_identity_without_reinterpreting_old_active5_receipt4() -> void:
	assert_eq(Protocol.ACTIVE_SCHEMA_VERSION, 6)
	assert_eq(Protocol.RECEIPT_SCHEMA_VERSION, 5)
	assert_eq(OldProtocol.ACTIVE_SCHEMA_VERSION, 5)
	assert_eq(OldProtocol.RECEIPT_SCHEMA_VERSION, 4)
	assert_ne(Protocol.CONTEXT_KIND, OldProtocol.CONTEXT_KIND)
	assert_ne(Protocol.SOURCE_ADMISSION_ID, OldProtocol.SOURCE_ADMISSION_ID)
	assert_ne(Protocol.POLICY_ID, OldProtocol.POLICY_ID)
	assert_eq(Protocol.SUPPORTED_RESIDENT_IDS, Catalog.NPC_IDS)
	var pending := _pending()
	if pending.is_empty(): return
	var a: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	assert_eq(Protocol.active_diagnostic(a, pending[World.NEXT_ATTEMPT_SEQ_KEY], World.rt_battle_world_revision_hash(pending)), "")
	assert_false(OldProtocol.active_diagnostic(a, pending[World.NEXT_ATTEMPT_SEQ_KEY], World.rt_battle_world_revision_hash(pending)).is_empty())
	var projected := World.local_civilian_origin_world(pending)
	assert_true(projected.get("ok", false), str(projected.get("diagnostic")))
	if projected.get("ok", false):
		assert_true(projected["origin_world"][World.ACTIVE_BATTLE_KEY].is_empty())
		assert_eq(World.rt_battle_world_revision_hash(projected["origin_world"]), a["source_origin_world_revision_hash"])


func test_dynamic_map_requires_both_roles_and_one_supported_actual_resident() -> void:
	for id: String in Catalog.NPC_IDS:
		assert_eq(Protocol.participant_map_diagnostic({"player": "player", "resident": id}), "")
	for value: Variant in [{"player": "player", "resident": "npc.qinghe.unknown"},
		{"player": "player", "a_he": "npc.qinghe.a_he"}, {"player": "resident", "resident": "npc.qinghe.a_he"},
		{"player": "player", "resident": "npc.qinghe.a_he", "third": "extra"}, null]:
		assert_false(Protocol.participant_map_diagnostic(value).is_empty())


func test_rehashed_active_cannot_retarget_its_frozen_character_pose_plane_or_scenario() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var original: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	for field: String in ["map", "npc", "binding", "start", "scenario", "terrain"]:
		var active := original.duplicate(true)
		var setup: Dictionary = active["setup_snapshot"]
		match field:
			"map": setup["participant_map"]["resident"] = "npc.qinghe.lin_wan"
			"npc": setup["npc_source"]["id"] = "npc.qinghe.lin_wan"
			"binding": setup["scene_binding"]["floor_id"] = "floor_2"
			"start": setup["geometry_projection"]["starts"]["player"]["source_cell"][0] += 1
			"scenario": setup["scenario"]["units"][1]["unit_id"] = "a_he"
			"terrain": setup["scenario"]["terrain"][0] = "#".repeat(setup["geometry_projection"]["width"])
		active["setup_hash"] = StateHash.of(setup)
		assert_false(Protocol.active_diagnostic(active, pending[World.NEXT_ATTEMPT_SEQ_KEY],
			World.rt_battle_world_revision_hash(pending)).is_empty(), field)


func test_new_active_still_rejects_float_sequence_extra_keys_and_missing_exact_checkpoint_commit() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var original: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	for patch: Dictionary in [{"schema_version": 5}, {"seed": 1.5}, {"attempt_seq": 1.0},
		{"extra": true}, {"checkpoint_seq": 1}, {"content_hash": "A".repeat(64)},
		{"battle_id": "rt.battle.civilian_a_he_tea_000001"}]:
		var changed := original.duplicate(true)
		changed.merge(patch, true)
		assert_false(Protocol.active_diagnostic(changed, pending[World.NEXT_ATTEMPT_SEQ_KEY],
			World.rt_battle_world_revision_hash(pending)).is_empty(), str(patch))


func test_generic_bookmarks_admit_real_town_transition_shapes_without_floating_positions_or_camera_state() -> void:
	var base := {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town", "site_id": "street",
		"floor_id": "exterior", "player_position_milli": [808000, 184000], "transition": "none", "facing_row": 2}
	assert_eq(Protocol.return_context_diagnostic(base), "")
	var indoor := base.duplicate(true)
	indoor.merge({"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "transition": "stairs_up"}, true)
	assert_eq(Protocol.return_context_diagnostic(indoor), "")
	for patch: Dictionary in [{"player_position_milli": [808000.5, 184000]}, {"camera": [0, 0]},
		{"screen": "world"}, {"site_id": "street", "floor_id": "floor_1"}, {"transition": "door_in"},
		{"facing_row": 4}, {"player_position_milli": [2560000, 1000]}]:
		var changed := base.duplicate(true)
		changed.merge(patch, true)
		assert_false(Protocol.return_context_diagnostic(changed).is_empty(), str(patch))


func test_receipt5_withdrawal_preserves_the_exact_opening_bookmark_and_source_map() -> void:
	var receipt := _receipt()
	if receipt.is_empty(): return
	assert_eq(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], 2), "")
	assert_false(OldProtocol.receipt_diagnostic(receipt, receipt["battle_id"], 2).is_empty())
	for field: String in ["bookmark", "target", "terminal", "exit", "extra"]:
		var changed := receipt.duplicate(true)
		var p: Dictionary = changed["receipt_payload"]
		match field:
			"bookmark": p["return_context"]["player_position_milli"][0] += 1
			"target": p["participant_map"]["resident"] = "npc.qinghe.lin_wan"
			"terminal": p["return_evidence"]["terminal_source_cell"] = [1.5, 2]
			"exit": p["return_evidence"]["authorized_exit"] = {"id": "invented"}
			"extra": p["return_evidence"]["camera"] = [0, 0]
		# Invalid float positions fail the plain-data gate before hashing.
		if field != "terminal": changed["outcome_hash"] = StateHash.of(p)
		assert_false(Protocol.receipt_diagnostic(changed, changed["battle_id"], 2).is_empty(), field)


func test_receipt5_keeps_healing_caps_no_reward_record_and_no_unaccepted_battle_count() -> void:
	var receipt := _receipt()
	if receipt.is_empty(): return
	for field: String in ["record", "count", "hp", "qi", "npc", "seed", "policy"]:
		var changed := receipt.duplicate(true)
		var p: Dictionary = changed["receipt_payload"]
		match field:
			"record": p["record_after"]["wins"] += 1
			"count": p["battles_fought_after"] += 1
			"hp": p["player"]["hp_after"] = p["player"]["hp_max_after"] + 1
			"qi": p["player"]["qi_after"] = p["player"]["qi_max"] + 1
			"npc": p["resident"]["character_id"] = "npc.qinghe.lin_wan"
			"seed": p["source_pins"]["seed"] = -1
			"policy": changed["settlement_policy_version"] = OldProtocol.POLICY_ID
		changed["outcome_hash"] = StateHash.of(p)
		assert_false(Protocol.receipt_diagnostic(changed, changed["battle_id"], 2).is_empty(), field)


func test_receipt_shape_requires_physical_exit_evidence_even_when_hash_is_refreshed() -> void:
	var pending := _pending()
	if pending.is_empty(): return
	var settled := Tx.settle(pending, QingheTownLayout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	if not settled.get("ok", false): return
	var receipt: Dictionary = settled["receipt"].duplicate(true)
	var p: Dictionary = receipt["receipt_payload"]
	p["result"] = "escape"
	p["combat_tick"] = 100
	receipt["outcome_hash"] = StateHash.of(p)
	assert_false(Protocol.receipt_diagnostic(receipt, receipt["battle_id"], 2).is_empty(),
		"an invented escape result cannot reuse a withdrawal bookmark with no admitted exit")


func _receipt() -> Dictionary:
	var pending := _pending()
	if pending.is_empty(): return {}
	var settled := Tx.settle(pending, QingheTownLayout.life_geometry(), true)
	assert_true(settled.get("ok", false), str(settled.get("diagnostic")))
	return settled.get("receipt", {})


func _pending() -> Dictionary:
	var world := World.new_hex_game(91)
	var pose := {}
	for resident: Dictionary in Life.projection(world[World.QINGHE_TOWN_KEY]["life"]):
		if resident["id"] == "npc.qinghe.a_he": pose = resident
	assert_false(pose.is_empty())
	if pose.is_empty(): return {}
	var compiled := LifeCatalog.compile_geometry(QingheTownLayout.life_geometry())
	for direction: Array in [[-1, 0], [1, 0], [0, -1], [0, 1]]:
		var cell := [int(pose["cell"][0]) + int(direction[0]), int(pose["cell"][1]) + int(direction[1])]
		if not compiled.address_valid({"site_id": pose["site_id"], "floor_id": pose["floor_id"], "cell": cell}): continue
		var binding := {"schema_version": 2, "target_id": "npc.qinghe.a_he", "site_id": pose["site_id"],
			"floor_id": pose["floor_id"], "player_source_cell": cell}
		var bookmark := {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town", "site_id": pose["site_id"],
			"floor_id": pose["floor_id"], "player_position_milli": [int(cell[0]) * 16000 + 8000, int(cell[1]) * 16000 + 8000],
			"transition": "none", "facing_row": 0}
		var planned := Tx.begin(world, QingheTownLayout.life_geometry(), binding, bookmark)
		assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
		return planned.get("candidate_state", {})
	return {}
