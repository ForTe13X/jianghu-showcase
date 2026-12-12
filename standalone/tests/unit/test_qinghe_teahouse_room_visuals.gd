extends GutTest

const ROOM := preload("res://labs/skeleton_lab/qinghe_teahouse_room_manifest.gd")
const SCENE := preload("res://labs/skeleton_lab/screens/battle_screen.tscn")
const ENCOUNTER := "res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"
const KEYS := ["tea_counter", "teahouse_partition_upper", "teahouse_partition_lower", "east_tea_table"]
const CELLS := [Vector2(170, 154), Vector2(270, 104), Vector2(270, 204), Vector2(420, 104)]
var _fixture: Dictionary


func before_all() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER))
	_fixture = SkeletonMain.battle_context(setup, 7,
		SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN)
	print("A64 actual user:// = ", OS.get_user_data_dir())


func _mount(beat: int = -1, enabled: bool = true, normal: bool = false,
		override: Dictionary = {}) -> SkeletonBattleScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonBattleScreen
	var context := _fixture.duplicate(true)
	context.merge(override, true)
	context["battle_visuals_enabled"] = enabled
	if not normal:
		context["beat"] = beat
	screen.enter(context)
	viewport.add_child(screen)
	assert_false(screen.get("_room_layout_ready"), "never install using unsettled _ready coordinates")
	assert_false(screen.get("_room_active"))
	await wait_process_frames(3)
	return screen


func _effective_z(node: CanvasItem) -> int:
	var result := node.z_index
	var parent := node.get_parent()
	if node.z_as_relative and parent is CanvasItem:
		result += _effective_z(parent)
	return result


func _path(texture: Texture2D) -> String:
	return (texture as AtlasTexture).atlas.resource_path if texture is AtlasTexture else texture.resource_path


func test_exact_real_bundle_and_imported_full_rgba_are_admitted() -> void:
	var bundle := ROOM.read_bundle()
	assert_eq(bundle.size(), 23)
	var before := bundle.duplicate(true)
	var result := ROOM.validate_bundle(bundle)
	assert_true(result["admitted"])
	assert_eq(result["files"].size(), 10)
	assert_eq(bundle, before)
	var loaded := ROOM.load_default()
	assert_true(loaded["admitted"])
	assert_eq(loaded["textures"].size(), 10)
	var total := 0
	for entry in loaded["files"]:
		var texture: Texture2D = loaded["textures"][entry["id"]]
		assert_eq(texture.resource_path, entry["path"])
		assert_eq(texture.get_size(), Vector2(entry["dimensions"][0], entry["dimensions"][1]))
		var image := texture.get_image()
		image.convert(Image.FORMAT_RGBA8)
		assert_eq(ROOM.sha256(image.get_data()), entry["rgba_sha256"])
		assert_eq(FileAccess.get_sha256(entry["path"]), entry["sha256"])
		var config := ConfigFile.new()
		assert_eq(config.load(entry["path"] + ".import"), OK)
		assert_eq(config.get_value("params", "compress/mode"), 0)
		assert_eq(config.get_value("params", "process/size_limit"), 0)
		for setting in ["mipmaps/generate", "process/fix_alpha_border", "process/premult_alpha"]:
			assert_false(config.get_value("params", setting))
		for channel in range(4):
			assert_eq(config.get_value("params", "process/channel_remap/" + ["red", "green", "blue", "alpha"][channel]), channel)
		total += entry["byte_count"]
	assert_eq(total, 9365)


func test_every_member_missing_corrupt_wrong_typed_and_extra_alias_rejects_atomically() -> void:
	var original := ROOM.read_bundle()
	for path in original:
		var missing := original.duplicate(true)
		missing.erase(path)
		assert_false(ROOM.validate_bundle(missing)["admitted"], "missing " + path)
		var corrupted := original.duplicate(true)
		var bytes: PackedByteArray = corrupted[path]
		bytes[bytes.size() - 1] ^= 1
		corrupted[path] = bytes
		var rejected := ROOM.validate_bundle(corrupted)
		assert_false(rejected["admitted"], "corrupt " + path)
		assert_eq(rejected["files"], [])
		var typed := original.duplicate(true)
		typed[path] = "not bytes"
		assert_false(ROOM.validate_bundle(typed)["admitted"])
	for alias in [ROOM.ROOT + "extra.png", "D:/untrusted/floor_material.png", ROOM.ROOT + "../floor_material.png"]:
		var extra := original.duplicate(true)
		extra[alias] = original[ROOM.ROOT + "floor_material.png"]
		assert_false(ROOM.validate_bundle(extra)["admitted"])
	assert_true(ROOM.validate_bundle(original)["admitted"], "negative inputs never mutate source bundle")


func test_closed_manifest_fields_paths_lineage_and_import_bytes_cannot_be_rehashed_by_caller() -> void:
	var bundle := ROOM.read_bundle()
	var manifest: Dictionary = JSON.parse_string((bundle[ROOM.ROOT + "manifest.json"] as PackedByteArray).get_string_from_utf8())
	var mutants: Array = []
	for field in manifest:
		var missing := manifest.duplicate(true)
		missing.erase(field)
		mutants.append(missing)
		var typed := manifest.duplicate(true)
		typed[field] = true
		mutants.append(typed)
	for edit in [{"path": ROOM.ROOT + "../floor_material.png"}, {"source_manifest_sha256": "f".repeat(64)},
		{"dimensions": [32, 32]}, {"extra": 1}, {"id": "perimeter"}, {"byte_count": "3600"}]:
		var altered := manifest.duplicate(true)
		altered["files"][0].merge(edit, true)
		mutants.append(altered)
	var duplicate := manifest.duplicate(true)
	duplicate["files"].append(duplicate["files"][0].duplicate(true))
	mutants.append(duplicate)
	for mutant in mutants:
		var bytes := bundle.duplicate(true)
		bytes[ROOM.ROOT + "manifest.json"] = JSON.stringify(mutant).to_utf8_buffer()
		assert_false(ROOM.validate_bundle(bytes)["admitted"])
	var resampled := bundle.duplicate(true)
	var image := Image.new()
	assert_eq(image.load_png_from_buffer(resampled[ROOM.ROOT + "furniture_tea_counter.png"]), OK)
	image.resize(32, 32, Image.INTERPOLATE_NEAREST)
	resampled[ROOM.ROOT + "furniture_tea_counter.png"] = image.save_png_to_buffer()
	assert_false(ROOM.validate_bundle(resampled)["admitted"])


func test_actual_arena_full_typed_semantics_reject_same_id_mutations() -> void:
	var arena := BattleAssembler.load_arena(ROOM.TOPOLOGY_ID)
	var replay: Dictionary = SkeletonBattleReplay.project(_fixture["report"], arena)
	assert_true(ROOM.supports_arena(arena, replay))
	var mutations: Array[Callable] = [
		func(a): a.zones[0]["origin"][0] = 1,
		func(a): a.zones[0]["owner"] = "enemy",
		func(a): a.zones[0]["width"] = 6,
		func(a): a.zones[0]["tags"].append("other"),
		func(a): a.contact_edges[0]["portals"][0]["a_cell"] = [4, 1],
		func(a): a.contact_edges[0]["portals"][0]["b_cell"] = [4, 3],
		func(a): a.obstacles[0]["move_cost"] = 6,
		func(a): a.obstacles[1]["use_cells"] = [[3, 2]],
		func(a): a.obstacles[3]["modifiers"]["defense_flat"] = true,
		func(a): a.obstacles[3]["modifiers"]["evasion_bp"] = "200",
		func(a): a.deployment_bands[0]["positions"][0]["cell"] = [1, 0],
		func(a): a.exit_zone = "teahouse_east",
		func(a): a.reinforce_zones.clear(),
		func(a): a.enemy_max_onfield = 2,
	]
	for mutate in mutations:
		var changed := BattleAssembler.load_arena(ROOM.TOPOLOGY_ID)
		mutate.call(changed)
		assert_eq(changed.id, ROOM.TOPOLOGY_ID)
		assert_false(ROOM.supports_arena(changed, replay))
	var wrong_source := replay.duplicate(true)
	wrong_source["source"]["topology_id"] = "topology.arena.qinghe_spatial_lane"
	assert_false(ROOM.supports_arena(arena, wrong_source))
	assert_false(ROOM.typed_equal(true, 1))
	assert_false(ROOM.typed_equal(1.01, 1))
	assert_true(ROOM.typed_equal(1.0, 1))


func test_settled_actual_nodes_crop_global_rects_pixels_order_and_live_ui() -> void:
	var screen := await _mount(1)
	assert_true(screen.get("_room_active"))
	var field := screen.get_node("%Field") as Control
	assert_eq(field.get_global_rect(), Rect2(62, 51, 516, 260))
	var room: Node2D = screen.get("_room_root")
	assert_not_null(room)
	assert_eq(room.get_child_count(), 6)
	assert_eq(_effective_z(room), 0)
	assert_gt(screen.get_node("Margin").get_index(), screen.get_node("Bg").get_index())
	for plane in ["floor", "perimeter"]:
		var picture := room.get_node(plane) as TextureRect
		assert_eq(picture.get_global_rect(), field.get_global_rect())
		assert_eq(picture.scale, Vector2.ONE)
		assert_eq(picture.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
		assert_eq((picture.texture as AtlasTexture).region, Rect2(62, 51, 516, 260))
		assert_true(_path(picture.texture).begins_with(ROOM.ROOT))
	assert_eq((field.get_node("FieldBackdrop") as ColorRect).color.a, 0.0)
	for zone in [field.get_node("Zone_teahouse_west"), field.get_node("Zone_teahouse_east")]:
		assert_lt(room.get_index(), zone.get_index())
		assert_eq(zone.color.a, 0.0)
		assert_true(zone.is_visible_in_tree())
		assert_eq(zone.modulate.a, 1.0)
		var labels := 0
		for node in zone.get_children():
			if node is Panel:
				var style := node.get_theme_stylebox("panel") as StyleBoxFlat
				assert_eq(style.bg_color.a, 0.0)
				assert_gt(style.border_color.a, 0.0)
				assert_lt(style.border_color.a, 0.25)
			elif node is Label:
				labels += 1
				assert_true(node.is_visible_in_tree())
				assert_false(node.text.is_empty())
		assert_eq(labels, 2, "zone name and live exit/reinforce glyph retained")
	for index in range(KEYS.size()):
		var key: String = KEYS[index]
		var art: TextureRect = screen.get("_battle_obstacle_art")[key]
		var shadow := room.get_node("shadow_" + key) as TextureRect
		assert_eq(art.get_global_rect(), Rect2(CELLS[index], Vector2(50, 50)))
		assert_eq(shadow.get_global_rect(), art.get_global_rect())
		assert_eq(art.position, Vector2(-2, -2))
		assert_eq(art.size, Vector2(50, 50))
		assert_eq(art.scale, Vector2.ONE)
		assert_eq(_effective_z(art), 4)
		assert_eq(_effective_z(shadow), 0)
		assert_eq(art.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
		assert_eq(art.texture.resource_path, ROOM.ROOT + "furniture_" + key + ".png")
		var panel := art.get_parent() as Panel
		assert_eq(panel.get_meta("traversal"), "costly" if index == 0 else "blocked")
		assert_gt((panel.get_theme_stylebox("panel") as StyleBoxFlat).border_color.a, 0.0)
		assert_eq((panel.get_theme_stylebox("panel") as StyleBoxFlat).bg_color.a, 0.0)
		for badge in panel.get_children():
			if badge.name.begins_with("UseKind_"):
				assert_gt(badge.get_index(), art.get_index())
				assert_eq(_effective_z(badge), 4)
				assert_true(badge.is_visible_in_tree())
	for sprite in (screen.get("_field_sprites") as Dictionary).values():
		assert_eq(sprite.size, Vector2(48, 48))
		assert_eq(_effective_z(sprite), 1)
	var portal := field.get_node("Portal_teahouse_east_teahouse_west_0_2") as Line2D
	assert_eq(portal.points, PackedVector2Array([Vector2(283, 128), Vector2(233, 128)]))
	assert_eq(portal.width, 3.0)
	assert_eq(_effective_z(portal), 2)
	assert_eq((screen.get_node("%Log") as Control).get_global_rect(), Rect2(256, 251, 312, 48))
	assert_eq(_effective_z(screen.get_node("%Log")), 14)
	assert_eq(_effective_z(screen.get_node("%ReportDialog")), 100)
	assert_eq(_effective_z(screen.get_node("%PlayerCol")), 12)
	assert_eq(_effective_z(screen.get_node("%EnemyCol")), 12)
	assert_true(screen.get_node("%Report").disabled)
	assert_eq(screen.get_node("%ReportDetail").text, "")


func test_idempotent_install_build_cards_snapshot_reset_and_actual_queued_free() -> void:
	var screen := await _mount(1)
	var room: Node2D = screen.get("_room_root")
	var room_ref: WeakRef = weakref(room)
	var picture: TextureRect = screen.get("_battle_obstacle_art")["tea_counter"]
	for iteration in range(3):
		screen.call("_refresh_room_visuals")
		screen.call("_build_cards", screen.get("_replay")["units"])
		screen.call("_apply_beats_up_to", 1)
		assert_false(room.is_queued_for_deletion())
		await wait_process_frames(2)
		assert_same(screen.get("_room_root"), room)
		assert_eq(room.get_child_count(), 6)
		assert_same(screen.get("_battle_obstacle_art")["tea_counter"], picture)
		assert_false(picture.is_queued_for_deletion())
		assert_eq(screen.get_node("%Field").find_children("TeahouseRoom", "", false, false).size(), 1)
	var screen_ref: WeakRef = weakref(screen)
	screen.get_parent().remove_child(screen)
	screen.queue_free()
	await wait_process_frames(3)
	assert_null(screen_ref.get_ref())
	assert_null(room_ref.get_ref())


func test_supported_to_fractional_resized_rotated_layout_restores_exact_baseline() -> void:
	var legacy := await _mount(-1)
	legacy.call("_clear_room_visuals")
	var expected_color: Color = legacy.get_node("%Field").get_node("FieldBackdrop").color
	var expected_style := legacy.get_node("%Field").get_node("Zone_teahouse_west/Cell_teahouse_west_0_0").get_theme_stylebox("panel") as StyleBoxFlat
	var screen := await _mount(-1)
	var old_art: TextureRect = screen.get("_battle_obstacle_art")["tea_counter"]
	var room_ref: WeakRef = weakref(screen.get("_room_root"))
	screen.position += Vector2(0.5, 0)
	await wait_process_frames(2)
	assert_false(screen.get("_room_active"), "fractional transform change invalidates without manual refresh")
	assert_null(room_ref.get_ref())
	assert_eq(old_art.size, Vector2(32, 32))
	assert_eq(old_art.position, Vector2(7, 7))
	assert_almost_eq((old_art.get_parent().get_theme_stylebox("panel") as StyleBoxFlat).bg_color.a, 0.74, 0.00001)
	assert_false(_path(old_art.texture).begins_with(ROOM.ROOT))
	assert_eq(screen.get_node("%Field").get_node("FieldBackdrop").color, expected_color)
	var restored := screen.get_node("%Field").get_node("Zone_teahouse_west/Cell_teahouse_west_0_0").get_theme_stylebox("panel") as StyleBoxFlat
	assert_eq(restored.bg_color, expected_style.bg_color)
	assert_eq(restored.border_color, expected_style.border_color)
	assert_eq(screen.get("_room_restore"), [])
	screen.position = Vector2.ZERO
	await wait_process_frames(2)
	assert_true(screen.get("_room_active"))
	screen.scale = Vector2(1.01, 1.0)
	await wait_process_frames(2)
	assert_false(screen.get("_room_active"))
	var transformed_field := await _mount(-1)
	var field := transformed_field.get_node("%Field") as Control
	field.scale = Vector2(1.01, 1.0)
	await wait_process_frames(2)
	assert_false(transformed_field.get("_room_active"), "installed root observes inherited Field transform")
	assert_eq((transformed_field.get("_battle_obstacle_art")["tea_counter"] as TextureRect).size, Vector2(32, 32))
	screen.scale = Vector2.ONE
	await wait_process_frames(2)
	assert_true(screen.get("_room_active"))
	screen.rotation = 0.01
	await wait_process_frames(2)
	assert_false(screen.get("_room_active"))
	screen.rotation = 0.0
	await wait_process_frames(2)
	assert_true(screen.get("_room_active"))
	(screen.get_parent() as SubViewport).size = Vector2i(641, 360)
	await wait_process_frames(2)
	assert_false(screen.get("_room_active"))


func test_disabled_old_pack_role_and_actual_changed_arena_remain_fallback() -> void:
	for invalid in [{"report": {}}, {"presentation_role": "unknown"}]:
		var rejected := await _mount(-1, true, false, invalid)
		assert_false(rejected.get("_room_active"))
		assert_true(rejected.get("_replay").is_empty())
	var other_setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(
		"res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"))
	var other := await _mount(1, true, false, SkeletonMain.battle_context(other_setup, 7,
		SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN))
	assert_false(other.get("_room_active"))
	assert_false(other.get("_replay").is_empty())
	assert_ne((other.get("_arena") as TacticalMapSpec).id, ROOM.TOPOLOGY_ID)
	var disabled := await _mount(1, false)
	assert_false(disabled.get("_room_active"))
	assert_false(disabled.get("_battle_visual_active"))
	assert_eq(disabled.get("_battle_obstacle_art"), {})
	var screen := await _mount(1)
	screen.set("_battle_visual_active", false)
	screen.call("_refresh_room_visuals")
	assert_false(screen.get("_room_active"))
	screen.set("_battle_visual_active", true)
	screen.call("_refresh_room_visuals")
	assert_true(screen.get("_room_active"))
	(screen.get("_arena") as TacticalMapSpec).obstacles[0]["move_cost"] = 6
	screen.call("_refresh_room_visuals")
	assert_false(screen.get("_room_active"))
	assert_eq((screen.get("_battle_obstacle_art")["tea_counter"] as TextureRect).size, Vector2(32, 32))
	assert_false((screen.get("_replay") as Dictionary).is_empty())
	var role := await _mount(-1)
	role.set("_presentation_role", "unknown")
	role.call("_refresh_room_visuals")
	assert_false(role.get("_room_active"))
	await wait_process_frames(2)


func test_normal_timer_and_snapshot_prefix_preserve_report_positions_hp_log_and_result() -> void:
	var before := JSON.stringify(_fixture["report"])
	var normal := await _mount(-1, true, true)
	assert_true(normal.get("_room_active"))
	var timer: Timer = normal.get("_beat_timer")
	assert_not_null(timer)
	assert_eq(timer.wait_time, 0.12)
	assert_eq(normal.get_children().filter(func(node): return node is Timer).size(), 1)
	# Observe the real Timer applying a nonterminal prefix before comparing it.
	await wait_seconds(0.45)
	normal.call("_on_pause_pressed")
	var next: int = normal.get("_next_beat")
	assert_gt(next, 1)
	var snapshot := await _mount(next - 1)
	assert_eq(normal.get("_display_positions"), snapshot.get("_display_positions"))
	assert_eq(normal.get_node("%Log").text, snapshot.get_node("%Log").text)
	assert_eq(normal.get("_event_lines"), snapshot.get("_event_lines"))
	for unit in normal.get("_hp_labels"):
		assert_eq(normal.get("_hp_labels")[unit].text, snapshot.get("_hp_labels")[unit].text)
	assert_eq(normal.get_node("%ReportDetail").text, "")
	assert_true(normal.get_node("%Report").disabled)
	normal.call("_on_pause_pressed")
	var total: int = normal.get("_beats").size()
	await wait_until(func(): return bool(normal.get("_result_applied")), total * 0.12 + 2.0)
	assert_true(normal.get("_result_applied"))
	var final_snapshot := await _mount(total - 1)
	assert_eq(normal.get("_display_positions"), final_snapshot.get("_display_positions"))
	assert_eq(normal.get("_event_lines"), final_snapshot.get("_event_lines"))
	assert_eq(normal.get_node("%Log").text, final_snapshot.get_node("%Log").text)
	assert_eq(normal.get("_next_beat"), total)
	assert_eq(normal.get("_beats"), final_snapshot.get("_beats"))
	assert_false(normal.get_node("%Report").disabled)
	normal.call("_on_report_pressed")
	final_snapshot.call("_on_report_pressed")
	assert_eq(normal.get_node("%ReportDetail").text, final_snapshot.get_node("%ReportDetail").text)
	assert_false(normal.get_node("%ReportDetail").text.is_empty())
	assert_eq(JSON.stringify(_fixture["report"]), before)
	assert_true(normal.get("_room_active"))
