extends GutTest

const BATTLE_SCENE := preload("res://labs/skeleton_lab/screens/battle_screen.tscn")
const A_HE_PATH := "res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"
const SHEN_PATH := "res://labs/combat_lab/data/encounters/shen_shuoshu_teahouse_assault.json"
const SEED := 7


func _fixture(path: String) -> Dictionary:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(path))
	assert_not_null(setup)
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	var report := BattleSim.resolve(setup, SEED)
	assert_false(report.has("error"))
	var replay_v: Variant = SkeletonBattleReplay.project(report, arena)
	assert_typeof(replay_v, TYPE_DICTIONARY)
	return {"setup": setup, "arena": arena, "report": report, "replay": replay_v}


func _catalog() -> Dictionary:
	var loaded := QingheBattleVisualManifest.load_default()
	assert_true(bool(loaded["admitted"]))
	return loaded["catalog"]


func _first_kind(replay: Dictionary, kind: String, actor: String = "") -> int:
	for index in range((replay["beats"] as Array).size()):
		var beat: Dictionary = replay["beats"][index]
		if String(beat["kind"]) == kind \
				and (actor.is_empty() or String(beat["actor_id"]) == actor):
			return index
	return -1


func _deploy_position(replay: Dictionary, actor: String) -> Dictionary:
	var index := _first_kind(replay, "deploy", actor)
	if index < 0:
		return {}
	var updates: Array = replay["beats"][index]["position_updates"]
	if updates.size() != 1:
		return {}
	return {"zone": String(updates[0]["zone"]),
		"cell": (updates[0]["cell"] as Array).duplicate()}


func _mount(fixture: Dictionary, beat: int, enabled: bool = true) -> SkeletonBattleScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := BATTLE_SCENE.instantiate() as SkeletonBattleScreen
	var args := {
		"setup": (fixture["setup"] as EncounterSetup).to_dict(),
		"report": fixture["report"],
		"return_screen": SkeletonScreen.TOWN,
		"presentation_role": SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE,
		"battle_visuals_enabled": enabled,
	}
	if beat >= 0:
		args["beat"] = beat
	screen.enter(args)
	viewport.add_child(screen)
	await wait_process_frames(3)
	return screen


func _atlas_path(sprite: TextureRect) -> String:
	var atlas := sprite.texture as AtlasTexture
	return atlas.atlas.resource_path if atlas != null and atlas.atlas != null else ""


func _save_envelope_bytes(state: Dictionary) -> PackedByteArray:
	return JSON.stringify({"save_version": SaveManager.CURRENT_SAVE_VERSION,
		"state_hash": StateHash.of(state), "state": state}, "\t").to_utf8_buffer()


func _bytes_sha256(bytes: PackedByteArray) -> String:
	var context := HashingContext.new()
	assert_eq(context.start(HashingContext.HASH_SHA256), OK)
	assert_eq(context.update(bytes), OK)
	return context.finish().hex_encode()


func test_real_a_he_and_shen_deploy_opposite_exact_endpoints_with_distinct_identity_art() -> void:
	for case_v in [
		[A_HE_PATH, "a_he", "npc.qinghe.a_he", "actors/a_he.png"],
		[SHEN_PATH, "shen_shuoshu", "npc.qinghe.shen_shuoshu", "actors/shen_shuoshu.png"],
	]:
		var case: Array = case_v
		var fixture := _fixture(String(case[0]))
		var replay: Dictionary = fixture["replay"]
		assert_eq(_deploy_position(replay, "player"),
			{"zone": "teahouse_west", "cell": [0, 2]})
		assert_eq(_deploy_position(replay, String(case[1])),
			{"zone": "teahouse_east", "cell": [4, 2]})
		var beat := maxi(_first_kind(replay, "deploy", "player"),
			_first_kind(replay, "deploy", String(case[1])))
		var screen := await _mount(fixture, beat)
		assert_true(bool(screen.get("_battle_visual_active")))
		var sprites: Dictionary = screen.get("_field_sprites")
		var player_sprite := sprites["player"] as TextureRect
		var resident_sprite := sprites[String(case[1])] as TextureRect
		assert_eq(String(player_sprite.get_meta("character_id")), "npc.qinghe.chen_yu")
		assert_eq(String(resident_sprite.get_meta("character_id")), String(case[2]))
		assert_true(_atlas_path(player_sprite).ends_with("actors/chen_yu.png"))
		assert_true(_atlas_path(resident_sprite).ends_with(String(case[3])))
		assert_ne(_atlas_path(player_sprite), _atlas_path(resident_sprite))
		assert_eq(player_sprite.size, Vector2(48, 48))
		assert_eq(player_sprite.scale, Vector2.ONE)
		assert_eq(player_sprite.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
		var markers: Dictionary = screen.get("_field_markers")
		assert_true((markers["player"] as Control).visible)
		assert_true((markers[String(case[1])] as Control).visible)
		assert_lt((markers["player"] as Control).position.x,
			(markers[String(case[1])] as Control).position.x)
		assert_eq((screen.get("_battle_obstacle_art") as Dictionary).size(), 4,
			"only the four exact loaded teahouse obstacles instantiate art")


func test_real_resident_reports_preserve_order_routes_move_endpoints_and_basic_bodies() -> void:
	for case_v in [[A_HE_PATH, "a_he", "npc.qinghe.a_he"],
			[SHEN_PATH, "shen_shuoshu", "npc.qinghe.shen_shuoshu"]]:
		var case: Array = case_v
		var fixture := _fixture(String(case[0]))
		var replay: Dictionary = fixture["replay"]
		var commands := QingheBattleVisualConsumer.build_snapshot_commands(
			replay, fixture["arena"], _catalog(), true)
		assert_eq((commands["commands"] as Array).map(
			func(command: Dictionary) -> String: return String(command["kind"])),
			(replay["beats"] as Array).map(
				func(beat: Dictionary) -> String: return String(beat["kind"])))
		var deploy := _first_kind(replay, "deploy", String(case[1]))
		var path := _first_kind(replay, "path")
		var move := _first_kind(replay, "move_cue")
		var contact := _first_kind(replay, "contact")
		var technique := _first_kind(replay, "technique")
		assert_true(deploy >= 0 and path > deploy and move > path \
			and contact > move and technique > contact)
		assert_eq(commands["commands"][path]["planned_positions"],
			replay["beats"][path]["planned_positions"])
		assert_false((commands["commands"][path] as Dictionary).has("position"))
		assert_eq(commands["commands"][move]["position"],
			{"zone": replay["beats"][move]["position_updates"][0]["zone"],
				"cell": replay["beats"][move]["position_updates"][0]["cell"]})
		var resident_basic := -1
		for index in range((replay["beats"] as Array).size()):
			var beat: Dictionary = replay["beats"][index]
			if String(beat["kind"]) == "technique" \
					and String(beat["actor_id"]) == String(case[1]):
				resident_basic = index
				assert_eq(String(beat["skill_id"]), "")
				assert_eq(String(beat["animation_cue"]), "basic_attack")
				break
		assert_gte(resident_basic, 0)
		var visual: Dictionary = commands["commands"][resident_basic]["technique"]
		assert_true(bool(visual["admitted"]))
		assert_eq(String(visual["kind"]), "basic_attack")
		assert_eq(String(visual["body"]["character_id"]), String(case[2]))
		assert_eq(String(visual["body"]["clip_id"]), "basic_attack")
		assert_true((visual["fx"] as Dictionary).is_empty())


func test_screen_path_does_not_move_and_move_snapshot_lands_at_only_reported_endpoint() -> void:
	var fixture := _fixture(A_HE_PATH)
	var replay: Dictionary = fixture["replay"]
	var path_index := _first_kind(replay, "path")
	var move_index := _first_kind(replay, "move_cue")
	assert_true(path_index >= 0 and move_index > path_index)
	var before_path := await _mount(fixture, path_index - 1)
	var on_path := await _mount(fixture, path_index)
	var actor := String(replay["beats"][path_index]["actor_id"])
	assert_eq((before_path.get("_field_markers") as Dictionary)[actor].position,
		(on_path.get("_field_markers") as Dictionary)[actor].position)
	var on_move := await _mount(fixture, move_index)
	var update: Dictionary = replay["beats"][move_index]["position_updates"][0]
	var expected := on_move.call("_topology_position", {"zone": update["zone"],
		"cell": update["cell"]}) as Vector2
	assert_eq((on_move.get("_field_markers") as Dictionary)[actor].position, expected)
	var sprite := (on_move.get("_field_sprites") as Dictionary)[actor] as TextureRect
	assert_eq(String(sprite.get_meta("clip_id")), "walk")
	assert_true(QingheBattleVisualConsumer.FACINGS.has(String(sprite.get_meta("facing"))))


func test_live_move_interpolates_one_exact_reported_edge_during_120ms_then_settles() -> void:
	var fixture := _fixture(A_HE_PATH)
	var replay: Dictionary = fixture["replay"]
	var move_index := _first_kind(replay, "move_cue")
	assert_gt(move_index, 0)
	var screen := await _mount(fixture, move_index - 1)
	screen.set("_snapshot_requested", false)
	var move: Dictionary = replay["beats"][move_index]
	var actor := String(move["actor_id"])
	var marker := (screen.get("_field_markers") as Dictionary)[actor] as ColorRect
	var start := marker.position
	var update: Dictionary = move["position_updates"][0]
	var destination := screen.call("_topology_position", {"zone": update["zone"],
		"cell": update["cell"]}) as Vector2
	screen.call("_apply_spatial_position_updates", move, false, true)
	assert_eq(marker.position, start, "live movement begins at the exact prior endpoint")
	assert_true((screen.get("_battle_motion_tweens") as Dictionary).has(actor))
	await wait_seconds(0.05)
	assert_ne(marker.position, start)
	assert_ne(marker.position, destination)
	assert_eq(String(((screen.get("_field_sprites") as Dictionary)[actor] as TextureRect).get_meta(
		"clip_id")), "walk")
	await wait_seconds(0.12)
	assert_eq(marker.position, destination)
	assert_false((screen.get("_battle_motion_tweens") as Dictionary).has(actor))
	assert_eq(String(((screen.get("_field_sprites") as Dictionary)[actor] as TextureRect).get_meta(
		"clip_id")), "idle")


func test_exact_screen_technique_uses_admitted_body_and_fx_while_disabled_keeps_fallback() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(
		"res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"))
	var raw := setup.to_dict()
	for unit_v in raw["units"]:
		if String(unit_v["side"]) == "player":
			unit_v["loadout_id"] = "npc.qinghe.chen_yu.control"
	setup = EncounterSetup.from_dict(raw)
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var report := BattleSim.resolve(setup, SEED)
	var replay: Dictionary = SkeletonBattleReplay.project(report, arena)
	var technique_index := -1
	for index in range((replay["beats"] as Array).size()):
		var beat: Dictionary = replay["beats"][index]
		if String(beat["kind"]) == "technique" and String(beat["actor_id"]) == "player" \
				and String(beat["skill_id"]) == "skill.fist.leiyin_quan":
			technique_index = index
			break
	assert_gte(technique_index, 0)
	var fixture := {"setup": setup, "arena": arena, "report": report, "replay": replay}
	var enabled := await _mount(fixture, technique_index, true)
	var body := (enabled.get("_field_sprites") as Dictionary)["player"] as TextureRect
	assert_eq(String(body.get_meta("clip_id")), "skill_fist_thunder_pulse")
	var fx_nodes := enabled.get_node("%FloatLayer").find_children(
		"BattleFx_*", "TextureRect", true, false)
	assert_eq(fx_nodes.size(), 1)
	assert_eq(String((fx_nodes[0] as TextureRect).get_meta("clip_id")),
		"fx_fist_thunder_pulse")
	var disabled := await _mount(fixture, technique_index, false)
	assert_false(bool(disabled.get("_battle_visual_active")))
	assert_eq(disabled.get_node("%FloatLayer").find_children(
		"BattleFx_*", "TextureRect", true, false).size(), 0)
	assert_eq(disabled.get_node("%FloatLayer").find_children(
		"AnimationCue_*", "Line2D", true, false).size(), 1)


func test_normal_timer_technique_survives_transient_cleanup_before_tween_completion() -> void:
	var fixture := _fixture(A_HE_PATH)
	var report_hash := StateHash.of(fixture["report"])
	var screen := await _mount(fixture, -1)
	assert_false(bool(screen.get("_snapshot_requested")))
	var timer := screen.get("_beat_timer") as Timer
	assert_eq(timer.wait_time, 0.12)
	var observed := {"fx": null, "actor": "", "cleared": false}
	timer.timeout.connect(func() -> void:
		if observed["cleared"]:
			return
		var index := int(screen.get("_next_beat")) - 1
		var beat: Dictionary = fixture["replay"]["beats"][index]
		if String(beat["kind"]) != "technique":
			return
		var fx := screen.get_node("%FloatLayer").find_children(
			"BattleFx_*", "TextureRect", true, false)
		if not fx.is_empty():
			observed["fx"] = weakref(fx[0])
			observed["actor"] = String(beat["actor_id"])
			# Exercise the next-beat teardown while the real Timer-created Tween
			# is certainly active, independent of Timer/Tween frame ordering.
			screen.call("_clear_transient_cues")
			observed["cleared"] = (observed["fx"] as WeakRef).get_ref() == null
			timer.stop())
	await wait_until(func() -> bool: return bool(observed["cleared"]), 12.0, 0.01)
	timer.stop()
	assert_true(bool(observed["cleared"]), "transient cleanup destroys an active real-Timer FX")
	await wait_seconds(0.2)
	var actor := String(observed["actor"])
	assert_false(actor.is_empty())
	if actor.is_empty():
		return
	var sprite := (screen.get("_field_sprites") as Dictionary)[actor] as TextureRect
	assert_eq(String(sprite.get_meta("clip_id")), "idle",
		"a completed technique must restore its body even after its FX was freed")
	assert_eq(StateHash.of(fixture["report"]), report_hash)
	assert_eq(report_hash, "b524267dc4fc6ea22f195cfa87ee7a931bcdbf08b130a45c9cf9733d90c151be")


func test_freed_technique_fx_cannot_restore_over_newer_hit_or_down() -> void:
	for gesture in ["hit", "down"]:
		var fixture := _fixture(A_HE_PATH)
		var index := _first_kind(fixture["replay"], "technique")
		var screen := await _mount(fixture, index - 1)
		screen.set("_snapshot_requested", false)
		var beat: Dictionary = fixture["replay"]["beats"][index]
		var actor := String(beat["actor_id"])
		assert_true(bool(screen.call("_show_animation_cue", beat)))
		var fx := screen.get_node("%FloatLayer").find_children(
			"BattleFx_*", "TextureRect", true, false)
		assert_eq(fx.size(), 1)
		var old_fx: WeakRef = weakref(fx[0])
		screen.call("_clear_transient_cues")
		assert_null(old_fx.get_ref())
		if gesture == "down":
			screen.call("_mark_down", actor)
		else:
			screen.call("_apply_gesture", actor, gesture)
		var newer_token := int((screen.get("_battle_animation_tokens") as Dictionary)[actor])
		await wait_seconds(0.2)
		var sprite := (screen.get("_field_sprites") as Dictionary)[actor] as TextureRect
		assert_eq(String(sprite.get_meta("clip_id")), gesture)
		assert_eq(int((screen.get("_battle_animation_tokens") as Dictionary)[actor]), newer_token)


func test_older_technique_finish_cleans_only_its_own_fx_and_preserves_newer_technique() -> void:
	var fixture := _fixture(A_HE_PATH)
	var index := _first_kind(fixture["replay"], "technique")
	var screen := await _mount(fixture, index - 1)
	screen.set("_snapshot_requested", false)
	var beat: Dictionary = fixture["replay"]["beats"][index]
	var actor := String(beat["actor_id"])
	assert_true(bool(screen.call("_show_animation_cue", beat)))
	var old_fx: WeakRef = weakref(screen.get_node("%FloatLayer").find_children(
		"BattleFx_*", "TextureRect", true, false)[0])
	await wait_seconds(0.08)
	assert_true(bool(screen.call("_show_animation_cue", beat)))
	# Replaying the same beat twice gives its second node an engine-generated name.
	var fx := screen.get_node("%FloatLayer").find_children(
		"*", "TextureRect", true, false)
	assert_eq(fx.size(), 2)
	var new_fx: WeakRef = weakref(fx[1])
	var sprite := (screen.get("_field_sprites") as Dictionary)[actor] as TextureRect
	var technique_clip := String(sprite.get_meta("clip_id"))
	assert_ne(technique_clip, "idle")
	await wait_seconds(0.07)
	assert_null(old_fx.get_ref())
	assert_not_null(new_fx.get_ref(), "the earlier finish must not free the newer technique FX")
	assert_eq(String(sprite.get_meta("clip_id")), technique_clip)
	await wait_seconds(0.12)
	assert_null(new_fx.get_ref())
	assert_eq(String(sprite.get_meta("clip_id")), "idle")


func test_scene_cleanup_during_live_technique_releases_fx_and_bound_tween() -> void:
	var fixture := _fixture(A_HE_PATH)
	var index := _first_kind(fixture["replay"], "technique")
	var screen := await _mount(fixture, index - 1)
	screen.set("_snapshot_requested", false)
	assert_true(bool(screen.call("_show_animation_cue", fixture["replay"]["beats"][index])))
	var fx: WeakRef = weakref(screen.get_node("%FloatLayer").find_children(
		"BattleFx_*", "TextureRect", true, false)[0])
	var screen_ref: WeakRef = weakref(screen)
	screen.get_parent().remove_child(screen)
	screen.queue_free()
	await wait_seconds(0.2)
	assert_null(screen_ref.get_ref())
	assert_null(fx.get_ref())


func test_visual_toggle_and_repeat_consumer_emit_complete_immutability_receipt() -> void:
	var fixture := _fixture(A_HE_PATH)
	var setup: EncounterSetup = fixture["setup"]
	var arena: TacticalMapSpec = fixture["arena"]
	var report: Dictionary = fixture["report"]
	var catalog := _catalog()
	var report_hash_before := StateHash.of(report)
	var arena_hash_before := StateHash.of(arena.to_dict())
	var state := SkeletonGameState.new_game(9090)
	var canonical_before := StateHash.of(state)
	var save_before := _bytes_sha256(_save_envelope_bytes(state))
	var probe_before := BattleSim.resolve_probe(setup, SEED, [],
		BattleAssembler.load_libs(), arena)
	var replay_disabled: Dictionary = SkeletonBattleReplay.project(report, arena)
	var disabled := QingheBattleVisualConsumer.build_snapshot_commands(
		replay_disabled, arena, catalog, false)
	var replay_enabled: Dictionary = SkeletonBattleReplay.project(report, arena)
	var enabled_one := QingheBattleVisualConsumer.build_snapshot_commands(
		replay_enabled, arena, catalog, true)
	var enabled_two := QingheBattleVisualConsumer.build_snapshot_commands(
		replay_enabled, arena, catalog, true)
	var probe_after := BattleSim.resolve_probe(setup, SEED, [],
		BattleAssembler.load_libs(), arena)
	var receipt := {
		"source_commit": QingheBattleVisualManifest.SOURCE_COMMIT,
		"source_tree": QingheBattleVisualManifest.SOURCE_TREE,
		"report_sha256": {
			"before": report_hash_before,
			"disabled": StateHash.of(report),
			"enabled": StateHash.of(report),
		},
		"final_state_hash": [String(report["final_state_hash"]),
			String(report["final_state_hash"]), String(report["final_state_hash"])],
		"outcome_sha256": [StateHash.of(report["outcome"]),
			StateHash.of(report["outcome"]), StateHash.of(report["outcome"])],
		"projected_beats_sha256": [StateHash.of(fixture["replay"]["beats"]),
			StateHash.of(replay_disabled["beats"]), StateHash.of(replay_enabled["beats"])],
		"arena_sha256": {"before": arena_hash_before,
			"after": StateHash.of(arena.to_dict())},
		"resolve_probe_rng_cursor": {"before": int(probe_before["rng_cursor"]),
			"after": int(probe_after["rng_cursor"])},
		"canonical_state_sha256": {"before": canonical_before,
			"after": StateHash.of(state)},
		"save_envelope_byte_sha256": {"before": save_before,
			"after": _bytes_sha256(_save_envelope_bytes(state))},
		"command_map_sha256": {
			"disabled": JSON.stringify(disabled).sha256_text(),
			"enabled_1": JSON.stringify(enabled_one).sha256_text(),
			"enabled_2": JSON.stringify(enabled_two).sha256_text(),
		},
	}
	assert_eq(receipt["report_sha256"]["before"], receipt["report_sha256"]["disabled"])
	assert_eq(receipt["report_sha256"]["disabled"], receipt["report_sha256"]["enabled"])
	assert_eq(receipt["final_state_hash"][0], receipt["final_state_hash"][1])
	assert_eq(receipt["final_state_hash"][1], receipt["final_state_hash"][2])
	assert_eq(receipt["outcome_sha256"][0], receipt["outcome_sha256"][1])
	assert_eq(receipt["outcome_sha256"][1], receipt["outcome_sha256"][2])
	assert_eq(receipt["projected_beats_sha256"][0], receipt["projected_beats_sha256"][1])
	assert_eq(receipt["projected_beats_sha256"][1], receipt["projected_beats_sha256"][2])
	assert_eq(receipt["arena_sha256"]["before"], receipt["arena_sha256"]["after"])
	assert_eq(receipt["resolve_probe_rng_cursor"]["before"],
		receipt["resolve_probe_rng_cursor"]["after"])
	assert_eq(receipt["canonical_state_sha256"]["before"],
		receipt["canonical_state_sha256"]["after"])
	assert_eq(receipt["save_envelope_byte_sha256"]["before"],
		receipt["save_envelope_byte_sha256"]["after"])
	assert_eq(receipt["command_map_sha256"]["enabled_1"],
		receipt["command_map_sha256"]["enabled_2"])
	assert_ne(receipt["command_map_sha256"]["disabled"],
		receipt["command_map_sha256"]["enabled_1"])
	print("A29_IMMUTABILITY_RECEIPT=" + JSON.stringify(receipt))


func test_consumer_source_has_no_canonical_or_random_authority_entrypoint() -> void:
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/qinghe_battle_visual_consumer.gd")
	var executable_lines: Array[String] = []
	for raw_line in source.split("\n"):
		var line := String(raw_line)
		if line.strip_edges().begins_with("#"):
			continue
		executable_lines.append(line.get_slice("#", 0))
	var executable := "\n".join(executable_lines)
	for forbidden in ["BattleSim", "best_path(", "RngService", "Reducer",
			"SaveManager", "final_state", "skill_cue"]:
		assert_false(executable.contains(forbidden),
			"visual consumer executable must not contain " + forbidden)
