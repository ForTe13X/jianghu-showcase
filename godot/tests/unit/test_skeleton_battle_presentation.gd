extends GutTest
## DEMO-V1 product-scene nails: a real combat report reaches the real battle screen,
## selects only admitted art, keeps the outcome hidden until the sourced result beat,
## and preserves the 640x360 exit surface.  This test never asks the screen to simulate.

const BATTLE_SCENE := preload("res://labs/skeleton_lab/screens/battle_screen.tscn")
const BAMBOO_PATH := "res://labs/combat_lab/data/encounters/bamboo_ambush.json"
const ENCIRCLE_PATH := "res://labs/combat_lab/data/encounters/encircle_1v6.json"
const TEMPLE_PATH := "res://labs/combat_lab/data/encounters/pareto_boss_control.json"
const TEMPLE_MOVE_PATH := "res://labs/combat_lab/data/encounters/temple_thunder_guard.json"
const DUEL_RIVAL_PATH := "res://labs/combat_lab/data/encounters/duel_rival.json"
const SPATIAL_PATH := "res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const NPC_ASSAULT_PATH := "res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"
const FINAL_SPOILS_SENTINEL := "A62_FINAL_SPOILS_SENTINEL"
const A11_PLAYER_CUES := {
	"npc.qinghe.chen_yu.control": {
		"skill_id": "skill.fist.leiyin_quan", "cue": "fist_thunder_pulse",
	},
	"npc.qinghe.chen_yu.oneshot": {
		"skill_id": "skill.blade.benlei_dao", "cue": "blade_thunder_strike",
	},
}
## Sprites re-pinned 2026-09-16: PixelLab pixel-art pass (32x48, see qinghe_town_v3/import_battle_sprites.py).
const EXPECTED_ASSET_SHA256 := {
	"res://labs/skeleton_lab/assets/backdrops/bamboo_path.png":
		"193d9f6d8fc484871343f908efd139c2395a09d25e3da92b52da5c1fd10769f7",
	"res://labs/skeleton_lab/assets/backdrops/ruined_temple.png":
		"7f2ec88f64a043a82e618d48fe721fe54ade2f98f0b5ffa629c6031abdf091de",
	"res://labs/skeleton_lab/assets/banners/victory.png":
		"efa06b3b81589f23adefed1695d3526892f81d131c5fad98fa87bf3bc1735dc4",
	"res://labs/skeleton_lab/assets/sprites/chen_yu.png":
		"acb9accee85b075dd0694c0755547d4af9c78fc36389903f3fc2681488224b45",
	"res://labs/skeleton_lab/assets/sprites/bailian_thug.png":
		"67b06aa9591a8888ebaf9db5563f11a513046d1d4a27e16c5a6ed50746da2a5a",
	"res://labs/skeleton_lab/assets/sprites/jingang_zunzhe.png":
		"20f6adf9aa513613e824f799514dc893eb08515957427b118db97ebf74cdba4c",
}


func _setup(path: String) -> EncounterSetup:
	return EncounterSetup.from_json_string(FileAccess.get_file_as_string(path))


func _mount(path: String, beat: int, seed: int = 6,
		presentation_role: String = SkeletonMain.BATTLE_ROLE_FIXTURE) -> Control:
	var setup := _setup(path)
	assert_not_null(setup)
	var report := BattleSim.resolve(setup, seed)
	assert_false(report.has("error"), "fixture must resolve through the canonical combat facade")
	return await _mount_report(setup.to_dict(), report, beat, presentation_role)


func _mount_report(setup_dict: Dictionary, report: Dictionary, beat: int,
		presentation_role: String = SkeletonMain.BATTLE_ROLE_FIXTURE) -> Control:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := BATTLE_SCENE.instantiate() as Control
	screen.call("enter", {
		"setup": setup_dict,
		"report": report,
		"return_screen": SkeletonScreen.WORLD,
		"presentation_role": presentation_role,
		"beat": beat,
	})
	viewport.add_child(screen)
	await wait_process_frames(3)
	return screen


func _spatial_fixture(seed: int = 7) -> Dictionary:
	var setup := _setup(SPATIAL_PATH)
	assert_not_null(setup)
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	var report := BattleSim.resolve(setup, seed)
	assert_false(report.has("error"))
	var replay_v: Variant = SkeletonBattleReplay.project(report, arena)
	assert_not_null(replay_v)
	return {"setup": setup, "arena": arena, "report": report, "replay": replay_v}


func _spatial_fixture_with_loadout(loadout_id: String, seed: int = 7) -> Dictionary:
	var setup := _setup(SPATIAL_PATH)
	assert_not_null(setup)
	var raw := setup.to_dict()
	for unit_v in raw["units"]:
		var unit: Dictionary = unit_v
		if String(unit["side"]) == "player":
			unit["loadout_id"] = loadout_id
			break
	setup = EncounterSetup.from_dict(raw)
	assert_not_null(setup)
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	var report := BattleSim.resolve(setup, seed)
	assert_false(report.has("error"))
	var replay_v: Variant = SkeletonBattleReplay.project(report, arena)
	assert_not_null(replay_v)
	return {"setup": setup, "arena": arena, "report": report, "replay": replay_v}


func _spatial_beat_index(replay: Dictionary, kind: String, start: int = 0) -> int:
	for index in range(start, (replay["beats"] as Array).size()):
		if String(((replay["beats"] as Array)[index] as Dictionary).get("kind", "")) == kind:
			return index
	return -1


func _mount_spatial(beat: int, seed: int = 7) -> Control:
	var fixture := _spatial_fixture(seed)
	return await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, beat)


## 视觉：单位卡原本把整张 32x48 立绘塞进 24x30 的框（KEEP_ASPECT 后头只剩约四个像素，
## 六个捕快在侧栏里长得一模一样）。现在卡上是**按框尺寸精确裁出的半身窗口**，1:1 不缩放；
## 棋盘上仍是整个人——两者不得共用同一张纹理。
func test_roster_cards_show_a_native_scale_bust_while_the_board_keeps_the_whole_figure() -> void:
	var screen := await _mount(BAMBOO_PATH, 0)
	var portraits := screen.get("_portraits") as Dictionary
	var field_sprites := screen.get("_field_sprites") as Dictionary
	var checked := 0
	for unit_id_v in portraits:
		var unit_id := String(unit_id_v)
		var picture := portraits[unit_id] as TextureRect
		var bust := picture.texture as AtlasTexture
		if bust == null:
			continue
		checked += 1
		var anchor_rect := picture.get_parent() as Control
		assert_eq(bust.region.size, anchor_rect.custom_minimum_size,
			"%s 的半身窗口必须正好等于卡上头像框，才能 1:1 画出来" % unit_id)
		assert_eq(picture.stretch_mode, TextureRect.STRETCH_KEEP_CENTERED,
			"%s 的头像不得被拉伸" % unit_id)
		assert_lt(bust.region.size.y, SkeletonBattleScreen.SPRITE_CELL.y,
			"%s 的头像应是半身，不是整张立绘" % unit_id)
		if field_sprites.has(unit_id):
			var on_board := (field_sprites[unit_id] as TextureRect).texture
			var board_atlas := on_board as AtlasTexture
			if board_atlas != null:
				assert_eq(board_atlas.region.size, SkeletonBattleScreen.SPRITE_CELL,
					"%s 在棋盘上仍要是整个人" % unit_id)
			assert_ne(on_board, bust, "棋盘与卡片不得共用同一张裁切纹理")
	assert_gt(checked, 0, "这一场应有带精灵的单位，否则本条什么都没验")


## A218-S2：战斗背景选的是**地点**，不是模板。战斗模板跨地点复用——废镖队的劫掠者用
## `duel_rival`（背景是镇上校场）、破庙的拾荒者用 `duel_standoff`（背景是竹林）——所以只按模板查
## 必然把仗画到别处去。本条读真实 tile 数据，钉住"每一格能撞上的每一场仗都有属于它那一格的背景"。
func test_every_world_tile_encounter_has_a_backdrop_of_its_own_place() -> void:
	var dir := DirAccess.open("res://labs/world_tile_lab/data/tiles")
	assert_not_null(dir, "找不到 tile 数据目录")
	if dir == null:
		return
	var checked := 0
	for file_name in dir.get_files():
		if not file_name.ends_with(".json"):
			continue
		var parsed: Variant = JSON.parse_string(
			FileAccess.get_file_as_string("res://labs/world_tile_lab/data/tiles/" + file_name))
		if parsed is not Dictionary:
			continue
		var tile := parsed as Dictionary
		for enc_v in tile.get("encounter_tables", []):
			var enc_id := String(enc_v)
			checked += 1
			assert_true(SkeletonBattleScreen.WORLD_ENCOUNTER_BACKDROP.has(enc_id),
				"%s（%s）没在 WORLD_ENCOUNTER_BACKDROP 登记，它的仗会回落到别处的景" % [enc_id, tile.get("id", file_name)])
			if not SkeletonBattleScreen.WORLD_ENCOUNTER_BACKDROP.has(enc_id):
				continue
			var art := String(SkeletonBattleScreen.WORLD_ENCOUNTER_BACKDROP[enc_id])
			assert_true(ResourceLoader.exists(
				SkeletonBattleScreen.BACKDROP_DIR + art + ".png", "Texture2D"),
				"%s 指向的背景 %s 不存在" % [enc_id, art])
	assert_gt(checked, 5, "真实 tile 数据应给出多场遭遇，否则本条什么都没验")


## 同一条性质的另一面：**地点压过模板**。这两个 enc 复用的模板各自有自己的背景登记，
## 只按模板查会画成镇上校场 / 竹林；按地点查才是废镖道 / 破庙。
func test_place_beats_template_when_a_combat_template_is_reused_elsewhere() -> void:
	assert_eq(String(SkeletonBattleScreen.ENCOUNTER_BACKDROP["encounter.qinghe.duel_rival"]),
		"qinghe_yard", "模板自己的背景仍是镇上校场（镇内切磋就该画那里）")
	assert_eq(String(SkeletonBattleScreen.WORLD_ENCOUNTER_BACKDROP["enc.qinghe.escort_looter"]),
		"escort_road", "但废镖道上那一仗画的是翻倒的镖车")
	assert_eq(String(SkeletonBattleScreen.WORLD_ENCOUNTER_BACKDROP["enc.qinghe.temple_scavenger"]),
		"ruined_temple", "破庙的拾荒者画破庙，不画 duel_standoff 回落的竹林")
	# 没有世界地点（镇内战斗 / 菜单战斗）时，照旧按模板查——回落不能被这道改动弄丢。
	assert_false(SkeletonBattleScreen.WORLD_ENCOUNTER_BACKDROP.has(""))


func test_real_bamboo_report_uses_atmospheric_art_and_honest_fallback() -> void:
	var screen := await _mount(BAMBOO_PATH, 0)
	var replay := screen.get("_replay") as Dictionary
	assert_eq(int(replay["schema_version"]), SkeletonBattleReplay.SCHEMA_VERSION)
	assert_eq(String((replay["source"] as Dictionary)["encounter_id"]),
		"encounter.qinghe.bamboo_ambush")
	var backdrop := screen.get_node("%Backdrop") as TextureRect
	assert_true(backdrop.visible)
	assert_true(backdrop.texture.resource_path.ends_with("bamboo_path.png"))
	var cards := screen.get("_cards") as Dictionary
	var portraits := screen.get("_portraits") as Dictionary
	assert_eq(cards.size(), 3)
	assert_true(portraits.has("player"), "the admitted wanderer sprite must render")
	assert_true(portraits.has("bandit_b"), "the admitted thug sprite must render")
	assert_true(portraits.has("bandit_a"), "the admitted netter sprite must render")
	assert_false((screen.get_node("Margin/Box/Arena/Field/ResultBanner") as TextureRect).visible,
		"the report outcome must not be spoiled before its sourced result beat")
	assert_true(not (screen.get_node("%TurnText") as Label).text.is_empty(),
		"the board exposes an explicit playback focus surface")
	assert_true((screen.get_node("%Pause") as Button).focus_mode != Control.FOCUS_NONE)
	var card := (cards["player"] as PanelContainer)
	assert_true(card.get_child(0).get_child_count() >= 2,
		"actor cards expose a portrait rail and compact info rail")
	assert_gte(card.find_children("*", "Label", true, false).size(), 3,
		"compact info rail exposes identity, HP and status layers")
	var card_blocks: Dictionary = screen.get("_blocks")
	var card_portraits: Dictionary = screen.get("_portraits")
	for unit_id_v in card_blocks:
		var unit_id := String(unit_id_v)
		if not card_portraits.has(unit_id):
			assert_gt((card_blocks[unit_id] as ColorRect).get_child_count(), 0,
				"an anonymous unit gets a neutral silhouette instead of another identity")
	var back := screen.get_node("%Back") as Button
	assert_true(back.visible)
	assert_lte(back.get_global_rect().end.y, 356.5)


func test_real_temple_result_reveals_banner_only_at_the_final_beat() -> void:
	var opening := await _mount(TEMPLE_PATH, 0)
	assert_false((opening.get_node("Margin/Box/Arena/Field/ResultBanner") as TextureRect).visible)
	var finished := await _mount(TEMPLE_PATH, 9999)
	var replay := finished.get("_replay") as Dictionary
	assert_eq(String(((replay["beats"] as Array).back() as Dictionary)["kind"]), "result")
	var banner := finished.get_node("Margin/Box/Arena/Field/ResultBanner") as TextureRect
	assert_true(banner.visible)
	assert_true(banner.texture.resource_path.ends_with("victory.png")
		or banner.texture.resource_path.ends_with("defeat.png"))
	assert_true((finished.get_node("%Backdrop") as TextureRect).texture.resource_path.ends_with(
		"ruined_temple.png"), "the real boss encounter chooses its admitted location atmosphere")


func test_temple_carrier_uses_admitted_enemy_sprites_not_neutral_blocks() -> void:
	var screen := await _mount(TEMPLE_MOVE_PATH, 0, 1)
	var field_sprites: Dictionary = screen.get("_field_sprites")
	assert_true(field_sprites.has("thunder_guard"), "temple guardian uses an admitted guardian sprite")
	assert_true(field_sprites.has("temple_bearer"), "temple bearer uses an admitted martial sprite")
	var guardian := field_sprites["thunder_guard"] as TextureRect
	var bearer := field_sprites["temple_bearer"] as TextureRect
	assert_true((guardian.texture as Texture2D).resource_path.ends_with("jingang_zunzhe.png"))
	assert_true((bearer.texture as Texture2D).resource_path.ends_with("bailian_veteran.png"))
	var field := screen.get_node("%Field") as Control
	for marker_v in (screen.get("_field_markers") as Dictionary).values():
		assert_true(field.get_global_rect().encloses((marker_v as ColorRect).get_global_rect()))
	var panels := field.find_children("Cell_*", "Panel", true, false)
	assert_gt(panels.size(), 0, "the board uses authored stone cell panels, not zone color strips")


func test_duel_rival_uses_its_admitted_town_sheet_and_localized_focus_chrome() -> void:
	var screen := await _mount(DUEL_RIVAL_PATH, 4, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	var replay: Dictionary = screen.get("_replay")
	var move_beat_index := -1
	var move_beat: Dictionary = {}
	for i in range((replay["beats"] as Array).size()):
		var beat: Dictionary = (replay["beats"] as Array)[i]
		if String(beat.get("kind", "")) == "move_cue":
			move_beat_index = i
			move_beat = beat
			break
	assert_gt(move_beat_index, 0, "production duel_rival replay must contain its natural move beat")
	if move_beat_index > 0:
		assert_eq((move_beat["position_updates"] as Array)[0],
			{"unit_id": "player", "zone": "player_stand", "cell": [0, 1]},
			"replay movement must carry the canonical report destination")
		var before_move := await _mount(DUEL_RIVAL_PATH, move_beat_index - 1, 1,
			SkeletonMain.BATTLE_ROLE_RIVAL)
		var on_move := await _mount(DUEL_RIVAL_PATH, move_beat_index, 1,
			SkeletonMain.BATTLE_ROLE_RIVAL)
		var before_rect := ((before_move.get("_field_markers") as Dictionary)["player"] as ColorRect).get_global_rect()
		var moved_rect := ((on_move.get("_field_markers") as Dictionary)["player"] as ColorRect).get_global_rect()
		assert_false(before_rect.position.is_equal_approx(moved_rect.position),
			"the production rival marker must visibly follow the report position update")
		assert_not_null(on_move.get("_move_target"), "the report destination must receive a move highlight")
		assert_eq(on_move.get("_move_path"), null, "the renderer must not infer a second movement connector")
	var portraits: Dictionary = screen.get("_portraits")
	var found_rival := false
	for unit_v in replay["units"]:
		var unit: Dictionary = unit_v
		if String(unit["character_id"]) != "npc.qinghe.rival":
			continue
		found_rival = true
		var picture := portraits[String(unit["unit_id"])] as TextureRect
		assert_true(picture.texture is AtlasTexture)
		assert_true((picture.texture as AtlasTexture).atlas.resource_path.ends_with("rival_sheet.png"))
	assert_true(found_rival, "duel rival report must carry the admitted rival identity")
	var turn_text := (screen.get_node("%TurnText") as Label).text
	var action_text := (screen.get_node("%ActionText") as Label).text
	assert_false(turn_text.contains("PLAYBACK"))
	assert_false(turn_text.contains("TURN"))
	assert_false(action_text.contains("READY"))
	assert_false(action_text.contains("HP"))
	assert_lte((screen.get_node("%ActionText") as Label).get_global_rect().end.y, 356.5)
	for header_path in ["%EncounterHeader", "%TurnText", "%ActionText"]:
		assert_eq((screen.get_node(header_path) as Label).get_theme_font_size("font_size"), 12,
			"%s uses the 12px pixel grid" % header_path)
	assert_eq((screen.get_node("%TurnText") as Control).get_global_rect().position.y,
		(screen.get_node("%ActionText") as Control).get_global_rect().position.y, "round and action share one line")
	assert_lte((screen.get_node("%Back") as Button).get_global_rect().end.y, 356.5)
	var field := screen.get_node("%Field") as Control
	var markers: Dictionary = screen.get("_field_markers")
	assert_eq(markers.size(), (screen.get("_replay") as Dictionary)["units"].size())
	for marker_v in markers.values():
		var marker := marker_v as ColorRect
		assert_true(field.get_global_rect().encloses(marker.get_global_rect()),
			"formation projection remains inside the central field")
	var zone_nodes := field.find_children("Zone_*", "ColorRect", true, false)
	assert_gt(zone_nodes.size(), 0, "authored topology zones must be visible on the board")
	for zone_v in zone_nodes:
		var zone := zone_v as ColorRect
		assert_true(field.get_global_rect().encloses(zone.get_global_rect()))
		var zone_label := zone.get_child(0) as Label
		assert_false(zone_label.text.is_empty(), "topology zone labels must be localized and readable")
		assert_false(zone_label.text.contains("topology."), "raw topology ids must not leak into UI")
		assert_eq(zone_label.get_theme_font_size("font_size"), 12, "zone captions use the 12px pixel grid")
		assert_true(field.get_global_rect().encloses(zone_label.get_global_rect()), "zone captions stay on the board")


func test_unadmitted_identity_keeps_neutral_fallback_without_borrowing_art() -> void:
	var raw := _setup(BAMBOO_PATH).to_dict()
	for unit_v in raw["units"]:
		if String((unit_v as Dictionary)["id"]) == "bandit_a":
			((unit_v as Dictionary)["character"] as Dictionary)["id"] = "npc.qinghe.unadmitted_probe"
	var setup := EncounterSetup.from_json_string(JSON.stringify(raw))
	assert_not_null(setup)
	var report := BattleSim.resolve(setup, 6)
	assert_false(report.has("error"))
	var screen := await _mount_report(setup.to_dict(), report, 0)
	var blocks: Dictionary = screen.get("_blocks")
	var portraits: Dictionary = screen.get("_portraits")
	assert_false(portraits.has("bandit_a"), "an unadmitted identity never borrows another's art")
	var marker := blocks["bandit_a"] as ColorRect
	assert_gt(marker.get_child_count(), 0)
	assert_false(marker.get_child(0) is TextureRect)
	for part_v in marker.get_child(0).get_children():
		assert_ne((part_v as ColorRect).color, Color.WHITE, "fallback is an ink figure, not a white block")


func test_multi_actor_formation_projection_stays_inside_native_field() -> void:
	var screen := await _mount(BAMBOO_PATH, 4)
	var field := screen.get_node("%Field") as Control
	var markers: Dictionary = screen.get("_field_markers")
	var cards: Dictionary = screen.get("_cards")
	assert_gte(markers.size(), 3)
	for marker_v in markers.values():
		assert_true(field.get_global_rect().encloses((marker_v as ColorRect).get_global_rect()))
	var enemy_rects: Array[Rect2] = []
	for unit_id_v in cards:
		var unit_id := String(unit_id_v)
		var card := cards[unit_id] as PanelContainer
		assert_true(card.visible)
		assert_gt(card.get_global_rect().size.x, 80.0, "compact roster row remains scan-readable")
		assert_gt(card.get_global_rect().size.y, 20.0)
		if unit_id != "player":
			enemy_rects.append(card.get_global_rect())
	for i in range(enemy_rects.size()):
		for j in range(i + 1, enemy_rects.size()):
			assert_false(enemy_rects[i].intersects(enemy_rects[j]), "enemy roster rows must not overlap")
	assert_lte((screen.get_node("%Back") as Button).get_global_rect().end.y, 356.5)
	for unit_id_v in (screen.get("_blocks") as Dictionary):
		var unit_id := String(unit_id_v)
		if (screen.get("_portraits") as Dictionary).has(unit_id):
			continue
		var marker := (screen.get("_field_markers") as Dictionary).get(unit_id) as ColorRect
		assert_gte(marker.get_child_count(), 1, "neutral fallback has a silhouette root")
		var silhouette := marker.get_child(0) as Control
		assert_gte(silhouette.get_child_count(), 4, "neutral fallback has head/body/sash/blade geometry")
		for part_v in silhouette.get_children():
			assert_gt((part_v as ColorRect).get_global_rect().size.x, 0.0)
			assert_gt((part_v as ColorRect).get_global_rect().size.y, 0.0)
	var move_units := (screen.get("_replay") as Dictionary)["units"] as Array
	for unit_v in move_units:
		var unit := unit_v as Dictionary
		assert_true(unit.has("zone") and unit.has("cell"), "replay units retain topology placement")


func test_encircle_layout_derives_readable_cells_and_contact_topology() -> void:
	var arena := BattleAssembler.load_arena("topology.arena.encircle")
	var layout: Dictionary = SkeletonBattleScreen.build_topology_layout(arena, Vector2(380, 190))
	assert_eq(layout["total_columns"], 9, "encircle uses the authored-temple display grid width")
	assert_eq(layout["max_rows"], 7, "encircle uses a bounded 9x7 display grid")
	assert_gte((layout["cell_size"] as Vector2).x, 18.0)
	assert_gte((layout["cell_size"] as Vector2).y, 18.0)
	assert_gte((layout["zones"] as Dictionary)["player_pocket"]["rect"].size.x, 54.0)
	var occupied: Array[Rect2] = []
	for zone_v in (layout["zones"] as Dictionary).values():
		var zone: Dictionary = zone_v
		assert_eq((zone["cells"] as Dictionary).size(), int(zone["width"]) * int(zone["height"]))
		for rect_v in (zone["cells"] as Dictionary).values():
			var rect: Rect2 = rect_v
			assert_true(Rect2(Vector2.ZERO, Vector2(380, 190)).encloses(rect), "every authored cell stays in native field")
			for prior in occupied:
				assert_false(prior.intersects(rect), "authored cells must not overlap")
			occupied.append(rect)
	assert_eq((layout["grid_columns"]), 9)
	assert_eq((layout["grid_rows"]), 7)


func test_every_legacy_arena_places_zones_on_distinct_non_overlapping_cells() -> void:
	for topology_id in ["topology.arena.encircle", "topology.arena.narrow_alley", "topology.arena.standoff"]:
		var arena := BattleAssembler.load_arena(topology_id)
		var layout: Dictionary = SkeletonBattleScreen.build_topology_layout(arena, Vector2(380, 190))
		var occupied: Array[Rect2] = []
		var player_x := INF
		var enemy_x := -INF
		for zone_v in (layout["zones"] as Dictionary).values():
			var zone: Dictionary = zone_v
			var rect: Rect2 = zone["rect"]
			assert_true(Rect2(Vector2.ZERO, Vector2(380, 190)).encloses(rect), "%s zone stays in field" % topology_id)
			for prior in occupied:
				assert_false(prior.intersects(rect), "%s zones must not stack" % topology_id)
			occupied.append(rect)
			if String(zone["owner"]) == "player":
				player_x = minf(player_x, rect.position.x)
			elif String(zone["owner"]) == "enemy":
				enemy_x = maxf(enemy_x, rect.position.x)
		assert_lt(player_x, enemy_x, "%s keeps enemies to the player's right" % topology_id)


func test_topology_board_hides_formation_caption_and_centerline() -> void:
	for path in [BAMBOO_PATH, ENCIRCLE_PATH, TEMPLE_PATH]:
		var screen := await _mount(path, 0)
		var field := screen.get_node("%Field") as Control
		assert_false((screen.get_node("%FieldHeader") as CanvasItem).visible, "%s caption must not cover cells" % path)
		assert_false((field.get_node("Centerline") as CanvasItem).visible, "%s divider must not cross the grid" % path)


func test_legacy_board_draws_native_scale_fighters_in_depth_order() -> void:
	var screen := await _mount(ENCIRCLE_PATH, 0)
	var layout: Dictionary = screen.get("_topology_layout")
	var cell := layout["cell_size"] as Vector2
	assert_eq(cell.x, cell.y, "legacy board cells are square")
	var field := screen.get_node("%Field") as Control
	var field_sprites: Dictionary = screen.get("_field_sprites")
	var markers: Array = (screen.get("_field_markers") as Dictionary).values()
	assert_gte(markers.size(), 7)
	for sprite_v in field_sprites.values():
		assert_eq((sprite_v as Control).scale, Vector2.ONE, "pixel cast is drawn 1:1, never enlarged")
	for a_v in markers:
		for b_v in markers:
			var a := a_v as Control
			var b := b_v as Control
			if a == b or not is_equal_approx(a.position.x, b.position.x) or a.position.y >= b.position.y:
				continue
			assert_lte(a.position.y + a.size.y - b.position.y, a.size.y - cell.y,
				"a fighter's head rises at most into the cell above")
			assert_lt(a.get_index(), b.get_index(), "the lower (nearer) fighter draws in front")
	var board := Rect2(field.global_position + (layout["board_origin"] as Vector2), layout["board_size"] as Vector2)
	var cards: Dictionary = screen.get("_cards")
	for unit_id_v in cards:
		var card := cards[unit_id_v] as PanelContainer
		assert_false(card.get_global_rect().intersects(board.grow(-1.0)), "roster card must sit beside the board")
		for label_v in card.find_children("*", "Label", true, false):
			var label := label_v as Label
			assert_eq(label.get_theme_font_size("font_size") % 12, 0, "roster text uses the 12px pixel grid")
	var log := screen.get_node("%Log") as Control
	for marker_v in markers:
		assert_false(log.get_global_rect().intersects((marker_v as Control).get_global_rect()),
			"the log dock must not cover any fighter")


func test_real_move_cue_is_spatially_obvious_and_path_is_report_driven() -> void:
	var before := await _mount(TEMPLE_MOVE_PATH, 0, 1)
	var before_marker := ((before.get("_field_markers") as Dictionary)["player"] as ColorRect).get_global_rect()
	var moving := await _mount(TEMPLE_MOVE_PATH, 1, 1)
	var after_marker := ((moving.get("_field_markers") as Dictionary)["player"] as ColorRect).get_global_rect()
	var path := moving.get("_move_path") as Line2D
	var target := moving.get("_move_target") as ColorRect
	assert_eq(path, null, "move beat must not draw a board-spanning connector")
	assert_not_null(target, "move beat must highlight the destination cell")
	var footprints := (moving.get_node("%Field") as Control).find_children("MoveFootprint_*", "ColorRect", true, false)
	assert_gte(footprints.size(), 2)
	assert_lte(footprints.size(), 4)
	assert_false(is_equal_approx(before_marker.position.x, after_marker.position.x),
		"move beat must visibly change the actor cell")
	assert_gte(target.size.x, 18.0)


func test_recovery6_grid_is_full_and_snapshot_cues_are_exclusive() -> void:
	var initial := await _mount(TEMPLE_MOVE_PATH, 0, 1)
	var initial_field := initial.get_node("%Field") as Control
	var active_cell_count := 0
	var blocked_cell_count := 0
	for node_v in initial_field.find_children("*", "", true, false):
		var node := node_v as Node
		if node.name.begins_with("Cell_"):
			active_cell_count += 1
		if node.name.begins_with("BlockedCell_"):
			blocked_cell_count += 1
	assert_eq(active_cell_count, 28,
		"active cell panels must reflect authored encircle cells")
	assert_eq(blocked_cell_count, 35,
		"decorative rubble cells must fill the 9x7 display without becoming topology cells")
	assert_eq((initial.get("_field_markers") as Dictionary).size(), 3)
	assert_eq(initial_field.find_children("Move*", "Node", true, false).size(), 0,
		"initial snapshot must not retain movement cues")
	assert_eq(initial.find_child("SkillArc_", true, false), null,
		"initial snapshot must not retain skill cues")

	var moving := await _mount(TEMPLE_MOVE_PATH, 1, 1)
	assert_eq(moving.get("_move_path"), null, "move snapshot must use local pips instead of a connector")
	assert_eq((moving.get_node("%Field") as Control).find_children("SkillArc_*", "Line2D", true, false).size(), 0,
		"move snapshot must not expose a skill arc")

	var skill := await _mount(TEMPLE_MOVE_PATH, 4, 1)
	assert_eq(skill.get("_move_path"), null, "skill snapshot must clear stale movement path")
	assert_gt((skill.get_node("%FloatLayer") as Control).find_children("SkillArc_*", "Line2D", true, false).size(), 0,
		"skill snapshot must expose a local actor-to-target cue")
	assert_eq((skill.get_node("%Field") as Control).find_children("MoveFootprint_*", "ColorRect", true, false).size(), 0,
		"skill snapshot must not retain movement footprints")


func test_spatial_v3_selects_exact_arena_source_and_preserves_report() -> void:
	var fixture := _spatial_fixture()
	var report: Dictionary = fixture["report"]
	var before := report.duplicate(true)
	var screen := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(), report, 0)
	assert_eq(String(screen.get("_projection_error")), "")
	var replay: Dictionary = screen.get("_replay")
	assert_eq(int((replay["source"] as Dictionary)["report_schema_version"]), 3)
	assert_eq(String((replay["source"] as Dictionary)["topology_id"]),
		(fixture["arena"] as TacticalMapSpec).id)
	assert_eq(report, before, "screen projection and playback must not mutate the supplied report")
	assert_true(bool(screen.get("_spatial_mode")))


func test_spatial_v2_grid_uses_authored_origins_cells_and_portal_endpoints() -> void:
	var fixture := _spatial_fixture()
	var layout: Dictionary = SkeletonBattleScreen.build_topology_layout(
		fixture["arena"] as TacticalMapSpec, Vector2(504, 250))
	assert_eq(int(layout["grid_columns"]), 9)
	assert_eq(int(layout["grid_rows"]), 5)
	var west: Dictionary = (layout["zones"] as Dictionary)["qinghe_west"]
	var east: Dictionary = (layout["zones"] as Dictionary)["qinghe_east"]
	assert_eq(west["origin"], [0, 0])
	assert_eq(east["origin"], [4, 0])
	assert_false((west["rect"] as Rect2).intersects(east["rect"] as Rect2))
	assert_true(is_equal_approx((west["rect"] as Rect2).end.x,
		(east["rect"] as Rect2).position.x), "authored zone rectangles meet but never overlap")
	var cell_count := 0
	var seen: Array[Rect2] = []
	for zone_v in (layout["zones"] as Dictionary).values():
		for cell_rect_v in ((zone_v as Dictionary)["cells"] as Dictionary).values():
			var cell_rect: Rect2 = cell_rect_v
			cell_count += 1
			for prior in seen:
				assert_false(prior.intersects(cell_rect))
			seen.append(cell_rect)
	assert_eq(cell_count, 45)
	var portals: Array = layout["portals"]
	assert_eq(portals.size(), 1)
	var portal: Dictionary = portals[0]
	if String(portal["a"]) == "qinghe_west":
		assert_eq(portal["a_cell"], [3, 2])
		assert_eq(portal["b_cell"], [0, 2])
	else:
		assert_eq(String(portal["a"]), "qinghe_east")
		assert_eq(portal["a_cell"], [0, 2])
		assert_eq(portal["b_cell"], [3, 2])
	assert_true(is_equal_approx((portal["a_rect"] as Rect2).get_center().distance_to(
		(portal["b_rect"] as Rect2).get_center()), (layout["cell_size"] as Vector2).x))


func test_spatial_deploy_starts_hidden_reveals_from_report_and_ignores_setup_cells() -> void:
	var fixture := _spatial_fixture()
	var replay: Dictionary = fixture["replay"]
	var initial := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, -1)
	for marker_v in (initial.get("_field_markers") as Dictionary).values():
		assert_false((marker_v as ColorRect).visible, "spatial actors are absent before deploy")
	var deploy_index := _spatial_beat_index(replay, "deploy")
	assert_gte(deploy_index, 0)
	var deploy: Dictionary = (replay["beats"] as Array)[deploy_index]
	var update: Dictionary = (deploy["position_updates"] as Array)[0]
	var deployed := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, deploy_index)
	var actor := String(update["unit_id"])
	var marker := (deployed.get("_field_markers") as Dictionary)[actor] as ColorRect
	assert_true(marker.visible)
	assert_eq((deployed.get("_display_positions") as Dictionary)[actor],
		{"zone": update["zone"], "cell": update["cell"]})
	var tampered_setup := (fixture["setup"] as EncounterSetup).to_dict().duplicate(true)
	(tampered_setup["units"][0] as Dictionary)["cell"] = [3, 4]
	var tampered := await _mount_report(tampered_setup, fixture["report"] as Dictionary, deploy_index)
	var tampered_marker := (tampered.get("_field_markers") as Dictionary)[actor] as ColorRect
	assert_eq(tampered_marker.position, marker.position,
		"EncounterSetup cells cannot replace report-authored deployment")


func test_spatial_path_is_the_only_active_plan_and_move_consumes_one_report_update() -> void:
	var fixture := _spatial_fixture()
	var replay: Dictionary = fixture["replay"]
	var path_index := _spatial_beat_index(replay, "path")
	var move_index := _spatial_beat_index(replay, "move_cue", path_index + 1)
	assert_gte(path_index, 0)
	assert_gte(move_index, 0)
	var path_beat: Dictionary = (replay["beats"] as Array)[path_index]
	var path_screen := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, path_index)
	assert_eq(path_screen.get("_active_planned_route"), path_beat["planned_positions"])
	assert_eq((path_screen.get("_active_executed_route") as Array).size(), 1)
	assert_eq((path_screen.get_node("%Field") as Control).find_children(
		"ActiveReportRoute", "Node2D", true, false).size(), 1)
	var actor := String(path_beat["actor_id"])
	assert_eq((path_screen.get("_display_positions") as Dictionary)[actor],
		(path_beat["planned_positions"] as Array)[0], "path beat never moves its actor")
	var move_beat: Dictionary = (replay["beats"] as Array)[move_index]
	assert_eq((move_beat["position_updates"] as Array).size(), 1)
	var move_screen := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, move_index)
	var destination: Dictionary = (move_beat["position_updates"] as Array)[0]
	assert_eq((move_screen.get("_display_positions") as Dictionary)[actor],
		{"zone": destination["zone"], "cell": destination["cell"]})
	assert_eq((move_screen.get("_active_executed_route") as Array).size(), 2)
	assert_eq((move_screen.get_node("%Field") as Control).find_children(
		"ActiveReportRoute", "Node2D", true, false).size(), 1,
		"there is exactly one report-authored active route")


func test_real_spatial_obstacle_use_contact_and_animation_cues_follow_beats() -> void:
	var fixture := _spatial_fixture()
	var replay: Dictionary = fixture["replay"]
	var use_index := _spatial_beat_index(replay, "obstacle_use")
	var contact_index := _spatial_beat_index(replay, "contact")
	assert_gte(use_index, 0)
	assert_gte(contact_index, 0)
	var before_use := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, use_index - 1)
	var use_beat: Dictionary = (replay["beats"] as Array)[use_index]
	assert_false((before_use.get("_active_obstacle_badges") as Dictionary).has(use_beat["actor_id"]))
	var on_use := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, use_index)
	var obstacles: Dictionary = on_use.get("_obstacle_nodes")
	assert_eq(obstacles.size(), 3)
	assert_eq((obstacles["market_mud"] as Control).get_meta("traversal"), "costly")
	assert_eq((obstacles["west_gate_post"] as Control).get_meta("use_kind"), "chokepoint")
	assert_eq((obstacles["east_market_cart"] as Control).get_meta("use_kind"), "cover")
	assert_not_null((obstacles["west_gate_post"] as Node).get_node_or_null("UseKind_chokepoint"))
	assert_not_null((obstacles["east_market_cart"] as Node).get_node_or_null("UseKind_cover"))
	assert_eq(((obstacles["west_gate_post"] as Node).get_node("UseKind_chokepoint") as Control).get_meta("use_kind"), "chokepoint")
	assert_eq(((obstacles["east_market_cart"] as Node).get_node("UseKind_cover") as Control).get_meta("use_kind"), "cover")
	var badge: Dictionary = (on_use.get("_active_obstacle_badges") as Dictionary)[use_beat["actor_id"]]
	assert_eq(badge["obstacle_key"], use_beat["obstacle_key"])
	assert_eq(badge["use_kind"], use_beat["use_kind"])

	var before_contact := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, contact_index - 1)
	var on_contact := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, contact_index)
	var contact: Dictionary = (replay["beats"] as Array)[contact_index]
	var contact_actor := String(contact["actor_id"])
	var contact_target := String(contact["target_id"])
	assert_eq(((before_contact.get("_field_markers") as Dictionary)[contact_actor] as ColorRect).position,
		((on_contact.get("_field_markers") as Dictionary)[contact_actor] as ColorRect).position)
	assert_eq(((before_contact.get("_field_markers") as Dictionary)[contact_target] as ColorRect).position,
		((on_contact.get("_field_markers") as Dictionary)[contact_target] as ColorRect).position)
	assert_not_null(on_contact.get("_active_contact_node"))
	assert_eq((on_contact.get("_contact_cue_ledger") as Array).size(), 1)
	var second_contact := _spatial_beat_index(replay, "contact", contact_index + 1)
	assert_gte(second_contact, 0)
	var later_contact := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, second_contact)
	assert_gte((later_contact.get("_contact_cue_ledger") as Array).size(), 2,
		"maintained/re-entered contact is another sourced cue")

	var technique_indices: Array[int] = []
	var cues: Dictionary = {}
	for index in range((replay["beats"] as Array).size()):
		var beat: Dictionary = (replay["beats"] as Array)[index]
		if String(beat["kind"]) == "technique" and not cues.has(String(beat["animation_cue"])):
			cues[String(beat["animation_cue"])] = true
			technique_indices.append(index)
			if technique_indices.size() == 2:
				break
	assert_eq(technique_indices.size(), 2)
	for technique_index in technique_indices:
		var technique_before := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
			fixture["report"] as Dictionary, technique_index - 1)
		var technique_screen := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
			fixture["report"] as Dictionary, technique_index)
		var technique: Dictionary = (replay["beats"] as Array)[technique_index]
		for unit_id_v in [technique["actor_id"], technique["target_id"]]:
			var unit_id := String(unit_id_v)
			assert_eq(((technique_before.get("_field_markers") as Dictionary)[unit_id] as ColorRect).position,
				((technique_screen.get("_field_markers") as Dictionary)[unit_id] as ColorRect).position,
				"technique and animation duration never move either actor")
		var nodes := (technique_screen.get_node("%FloatLayer") as Control).find_children(
			"AnimationCue_%d_*" % technique["seq"], "Line2D", true, false)
		assert_eq(nodes.size(), 1)
		assert_eq((nodes[0] as Line2D).get_meta("animation_cue"), technique["animation_cue"])


func test_a11_exact_cues_have_closed_colors_visible_placeholders_and_ledgers() -> void:
	var admitted := Array(SkeletonBattleReplay.ADMITTED_ANIMATION_CUES)
	var colored := Array(SkeletonBattleScreen.SPATIAL_CUE_COLORS.keys())
	admitted.sort()
	colored.sort()
	assert_eq(colored, admitted, "every admitted cue has one explicit screen color and no fallback")
	for loadout_id_v in A11_PLAYER_CUES:
		var loadout_id := String(loadout_id_v)
		var expected: Dictionary = A11_PLAYER_CUES[loadout_id]
		var fixture := _spatial_fixture_with_loadout(loadout_id)
		var replay: Dictionary = fixture["replay"]
		var technique_index := -1
		for index in range((replay["beats"] as Array).size()):
			var beat: Dictionary = replay["beats"][index]
			if String(beat["kind"]) == "technique" \
					and String(beat["actor_id"]) == "player" \
					and String(beat["skill_id"]) == String(expected["skill_id"]):
				assert_eq(String(beat["animation_cue"]), String(expected["cue"]))
				technique_index = index
				break
		assert_gte(technique_index, 0, "%s must execute its A11 cue carrier" % loadout_id)
		if technique_index < 0:
			continue
		var technique: Dictionary = replay["beats"][technique_index]
		var screen := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
			fixture["report"] as Dictionary, technique_index)
		var nodes := (screen.get_node("%FloatLayer") as Control).find_children(
			"AnimationCue_%d_*" % technique["seq"], "Line2D", true, false)
		assert_eq(nodes.size(), 1, "%s must create one visible engineering placeholder" % loadout_id)
		if nodes.size() == 1:
			var node := nodes[0] as Line2D
			assert_eq(String(node.get_meta("animation_cue")), String(expected["cue"]))
			assert_eq(node.default_color, SkeletonBattleScreen.SPATIAL_CUE_COLORS[expected["cue"]])
		var matching_receipts := (screen.get("_animation_cue_ledger") as Array).filter(
			func(receipt: Dictionary) -> bool:
				return int(receipt.get("seq", -1)) == int(technique["seq"]) \
					and String(receipt.get("animation_cue", "")) == String(expected["cue"]))
		assert_eq(matching_receipts.size(), 1, "%s must ledger its exact cue once" % loadout_id)


func test_real_seed_7_move_cue_releases_the_projected_west_gate_use() -> void:
	var fixture := _spatial_fixture(7)
	var replay: Dictionary = fixture["replay"]
	var use_index := _spatial_beat_index(replay, "obstacle_use")
	assert_gte(use_index, 0)
	var use_beat: Dictionary = (replay["beats"] as Array)[use_index]
	assert_eq(String(use_beat["obstacle_key"]), "west_gate_post",
		"seed 7 must exercise the real chokepoint-use carrier")
	var actor := String(use_beat["actor_id"])
	var move_index := -1
	for index in range(use_index + 1, (replay["beats"] as Array).size()):
		var beat: Dictionary = (replay["beats"] as Array)[index]
		if String(beat["kind"]) == "move_cue" and String(beat["actor_id"]) == actor:
			move_index = index
			break
	assert_gte(move_index, 0, "the real seed-7 user must subsequently move")
	if move_index < 0:
		return
	var move_beat: Dictionary = (replay["beats"] as Array)[move_index]
	var move_ref := int((move_beat["source_event_refs"] as Array)[0])
	assert_eq(String(((fixture["report"] as Dictionary)["events"] as Array)[move_ref]["type"]),
		BattleSim.EV_MOVE, "the clearing transition is a projector-authenticated report move")
	var before_move := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, move_index - 1)
	assert_true((before_move.get("_active_obstacle_badges") as Dictionary).has(actor),
		"the real use remains visible until its sourced release transition")
	assert_not_null(((before_move.get("_field_markers") as Dictionary)[actor] as Node).get_node_or_null(
		"ObstacleUseBadge"))
	var moved := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, move_index)
	assert_false((moved.get("_active_obstacle_badges") as Dictionary).has(actor),
		"move_cue must consume the same active use the projector already erased")
	assert_null(((moved.get("_field_markers") as Dictionary)[actor] as Node).get_node_or_null(
		"ObstacleUseBadge"))


func test_direct_obstacle_effect_dto_renders_without_claiming_seed_7_runtime_coverage() -> void:
	var fixture := _spatial_fixture(7)
	var replay: Dictionary = fixture["replay"]
	assert_eq(_spatial_beat_index(replay, "obstacle_effect"), -1,
		"the production seed has no obstacle_effect beat; this remains a direct DTO consumer unit")
	var use_index := _spatial_beat_index(replay, "obstacle_use")
	assert_gte(use_index, 0)
	var use_beat: Dictionary = (replay["beats"] as Array)[use_index]
	var screen := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, use_index)
	var effect := {
		"seq": 999, "turn": 1, "kind": "obstacle_effect",
		"actor_id": use_beat["actor_id"], "target_id": "", "skill_id": "",
		"amount": 0, "text": "", "source_event_refs": [], "unit_updates": [],
		"position_updates": [], "animation_cue": "", "planned_positions": [],
		"obstacle_key": use_beat["obstacle_key"], "use_kind": use_beat["use_kind"],
	}
	assert_eq(effect.keys(), Array(SkeletonBattleReplay.SPATIAL_BEAT_KEYS),
		"direct consumer shape stays locked to the projector DTO")
	assert_eq((screen.get_node("%Field") as Control).find_children(
		"ObstacleEffect_*", "Panel", true, false).size(), 0)
	screen.call("_render_snapshot_cue", effect)
	var effect_nodes := (screen.get_node("%Field") as Control).find_children(
		"ObstacleEffect_%d" % effect["seq"], "Panel", true, false)
	assert_eq(effect_nodes.size(), 1)
	assert_eq((effect_nodes[0] as Panel).get_meta("obstacle_key"), effect["obstacle_key"])


func test_spatial_result_is_sourced_and_clears_route_and_contact_transients() -> void:
	var fixture := _spatial_fixture()
	var replay: Dictionary = fixture["replay"]
	var result_index := _spatial_beat_index(replay, "result")
	assert_eq(result_index, (replay["beats"] as Array).size() - 1)
	var before := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, result_index - 1)
	assert_false((before.get_node("%ResultBanner") as TextureRect).visible)
	var finished := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(),
		fixture["report"] as Dictionary, result_index)
	assert_true((finished.get_node("%ResultBanner") as TextureRect).visible)
	assert_eq(finished.get("_active_route_root"), null)
	assert_eq(finished.get("_active_contact_node"), null)
	assert_eq(String(finished.get("_prepared_result")),
		String((fixture["report"] as Dictionary)["result"]))


func test_spatial_projection_failures_create_no_partial_board_or_timer() -> void:
	var fixture := _spatial_fixture()
	var non_v2_setup := (fixture["setup"] as EncounterSetup).to_dict().duplicate(true)
	non_v2_setup["topology_id"] = "topology.arena.standoff"
	var non_v2 := await _mount_report(non_v2_setup, fixture["report"] as Dictionary, 0)
	assert_false(String(non_v2.get("_projection_error")).is_empty())
	assert_eq((non_v2.get("_field_markers") as Dictionary).size(), 0)
	assert_eq(non_v2.get("_active_route_root"), null)
	assert_eq(non_v2.get("_beat_timer"), null)

	var mismatch_report := (fixture["report"] as Dictionary).duplicate(true)
	mismatch_report["topology_id"] = "topology.arena.not_this_arena"
	var mismatch := await _mount_report((fixture["setup"] as EncounterSetup).to_dict(), mismatch_report, 0)
	assert_push_error("topology_id does not match arena")
	assert_false(String(mismatch.get("_projection_error")).is_empty())
	assert_eq((mismatch.get("_field_markers") as Dictionary).size(), 0)
	assert_eq((mismatch.get("_beats") as Array).size(), 0)

	var missing_setup := (fixture["setup"] as EncounterSetup).to_dict().duplicate(true)
	missing_setup["topology_id"] = "topology.arena.missing_for_screen_test"
	var missing := await _mount_report(missing_setup, fixture["report"] as Dictionary, 0)
	assert_push_error("未找到 topology")
	assert_false(String(missing.get("_projection_error")).is_empty())
	assert_eq((missing.get("_field_markers") as Dictionary).size(), 0)
	assert_eq(missing.get("_beat_timer"), null)


func test_battle_screen_executable_has_no_simulation_or_planner_entry() -> void:
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/battle_screen.gd")
	var executable_lines: Array[String] = []
	for raw_line in source.split("\n"):
		var line := String(raw_line)
		if line.strip_edges().begins_with("#"):
			continue
		executable_lines.append(line.get_slice("#", 0))
	var executable := "\n".join(executable_lines)
	for forbidden in ["best_path(", "BattleSim", "TargetRules", "Reducer",
			"RngService", "resolve("]:
		assert_false(executable.contains(forbidden),
			"BattleScreen executable code must not contain %s" % forbidden)


func _assert_composed_native_bounds(screen: Control, label: String) -> void:
	var viewport_rect := Rect2(Vector2.ZERO, Vector2(640, 360))
	var field := screen.get_node("Margin/Box/Arena/Field") as Control
	var field_rect := field.get_global_rect()
	assert_gte(field_rect.size.x, 500.0, "%s: battle board must be the dominant canvas" % label)
	assert_gte(field_rect.size.y, 250.0, "%s: battle board must retain the approved-height composition" % label)
	var log := screen.get_node("Margin/Box/Arena/Field/Log") as RichTextLabel
	assert_true(field_rect.encloses(log.get_global_rect()), "%s: log must overlay the board" % label)
	assert_lte(log.get_global_rect().size.y, 48.0, "%s: log must remain a compact window" % label)
	assert_lte(log.get_global_rect().size.x, 320.0, "%s: log must remain a bottom-row dock" % label)
	assert_eq((log as RichTextLabel).get_theme_font_size("normal_font_size"), 12, "%s: log text uses the 12px pixel grid" % label)
	assert_gt(field_rect.size.x * field_rect.size.y, log.get_global_rect().size.x * log.get_global_rect().size.y * 4.0,
		"%s: board must dominate the log area" % label)
	assert_lte(log.text.split("\n", false).size(), 4, "%s: default log shows at most four recent lines" % label)
	var required := [
		"%EncounterHeader", "%FocusBar", "%Arena", "%Field",
		"%Log", "%Controls", "%Back", "%Pause",
	]
	for node_path_v in required:
		var node := screen.get_node(String(node_path_v)) as Control
		assert_true(node.visible, "%s: %s must remain visible" % [label, node_path_v])
		assert_true(viewport_rect.encloses(node.get_global_rect()),
			"%s: %s clips outside native viewport: %s" % [label, node_path_v, node.get_global_rect()])
		assert_gt(node.get_global_rect().size.x, 0.0, "%s: %s has no width" % [label, node_path_v])
		assert_gt(node.get_global_rect().size.y, 0.0, "%s: %s has no height" % [label, node_path_v])
	for roster_path in ["%PlayerCol", "%EnemyCol"]:
		var roster := screen.get_node(String(roster_path)) as Control
		assert_true(roster.visible, "%s: %s roster must remain visible" % [label, roster_path])
		assert_true(viewport_rect.encloses(roster.get_global_rect()), "%s: %s roster clips" % [label, roster_path])
		assert_gt(roster.get_global_rect().size.x, 20.0, "%s: %s roster is only a sliver" % [label, roster_path])
	assert_true(log.visible, "%s: compact log must remain visible" % label)
	assert_true(log.get_global_rect().size.x >= 150.0, "%s: compact log width must remain readable" % label)
	var result := screen.get_node("Margin/Box/Arena/Field/ResultBanner") as Control
	if result.visible:
		assert_true(viewport_rect.encloses(result.get_global_rect()), "%s: result banner clips" % label)
	var feedback := screen.get_node("Margin/Box/DefeatFeedbackPanel") as Control
	if feedback.visible:
		assert_true(viewport_rect.encloses(feedback.get_global_rect()),
			"%s: defeat feedback must remain inside the composed viewport" % label)
	for marker_v in (screen.get("_field_markers") as Dictionary).values():
		assert_true(viewport_rect.encloses((marker_v as Control).get_global_rect()),
			"%s: central actor marker clips" % label)


func test_full_composed_duel_and_multi_actor_native_bounds_active_and_terminal() -> void:
	var duel_active := await _mount(DUEL_RIVAL_PATH, 4, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	_assert_composed_native_bounds(duel_active, "duel active")
	var multi_active := await _mount(BAMBOO_PATH, 4)
	_assert_composed_native_bounds(multi_active, "multi active")
	var six_active := await _mount(ENCIRCLE_PATH, 4)
	_assert_composed_native_bounds(six_active, "1v6 active")
	var six_cards: Dictionary = six_active.get("_cards")
	var six_enemy_rects: Array[Rect2] = []
	for unit_id_v in six_cards:
		var unit_id := String(unit_id_v)
		if unit_id != "player":
			six_enemy_rects.append((six_cards[unit_id] as PanelContainer).get_global_rect())
	for i in range(six_enemy_rects.size()):
		for j in range(i + 1, six_enemy_rects.size()):
			assert_false(six_enemy_rects[i].intersects(six_enemy_rects[j]), "1v6 enemy rows must not overlap")
	var duel_terminal := await _mount(DUEL_RIVAL_PATH, 9999, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	_assert_composed_native_bounds(duel_terminal, "duel terminal")


func test_battle_role_is_explicit_provenance_not_an_encounter_name_guess() -> void:
	var main_goal := await _mount(TEMPLE_PATH, 0, 6, SkeletonMain.BATTLE_ROLE_MAIN)
	assert_string_contains((main_goal.get_node("%EncounterHeader") as Label).text, "主线决战")
	var fixture := await _mount(TEMPLE_PATH, 0, 6, SkeletonMain.BATTLE_ROLE_FIXTURE)
	assert_string_contains((fixture.get_node("%EncounterHeader") as Label).text, "验证战斗")
	var provenance := fixture.get_node("%Provenance") as Label
	assert_false(provenance.visible, "provenance is not a squashed HUD row")
	assert_false(provenance.text.is_empty())
	assert_eq((fixture.get_node("%EncounterHeader") as Label).tooltip_text, provenance.text,
		"provenance stays inspectable as the header tooltip")
	assert_eq(provenance.get_theme_font_size("font_size") % 12, 0)
	assert_false((fixture.get_node("%EncounterHeader") as Label).text.contains("主线"),
		"the same Pareto boss template is not a main goal when a fixture opened it")
	assert_eq(SkeletonMain.battle_role_for_world(SkeletonGameState.BOSS_ENC),
		SkeletonMain.BATTLE_ROLE_MAIN)
	assert_eq(SkeletonMain.battle_role_for_world("encounter.qinghe.bamboo_ambush"),
		SkeletonMain.BATTLE_ROLE_WORLD)


func test_header_focus_shows_provenance_mid_fight_without_moving_the_board() -> void:
	var screen := await _mount(BAMBOO_PATH, 2)
	var header := screen.get_node("%EncounterHeader") as Label
	var action := screen.get_node("%ActionText") as Label
	var back := screen.get_node("%Back") as Button
	var field := screen.get_node("%Field") as Control
	var provenance := (screen.get_node("%Provenance") as Label).text
	var live_action := action.text
	var field_before := field.get_global_rect()
	assert_true((screen.get_node("%Report") as Button).disabled, "mid-fight: report is still gated")
	assert_eq(back.get_node(back.focus_neighbor_top), header, "ui_up from the controls reaches the header")
	assert_eq(header.get_node(header.focus_neighbor_bottom), back)
	header.grab_focus()
	await wait_process_frames(2)
	assert_true(header.has_focus())
	assert_eq(action.text, provenance, "focused header shows provenance on the action line")
	assert_eq(field.get_global_rect(), field_before, "focus ring must not shift the board")
	screen.call("_update_focus", {"turn": 2, "actor_id": "player", "target_id": "bandit_a", "text": "x"})
	assert_eq(action.text, provenance, "replay beats do not overwrite provenance while focused")
	back.grab_focus()
	await wait_process_frames(2)
	assert_ne(action.text, provenance, "leaving the header restores the live action line")
	assert_ne(action.text, live_action, "the restored line includes beats applied while focused")


func test_invalid_battle_role_fails_before_resolve_and_screen_stops_replay() -> void:
	var setup := _setup(BAMBOO_PATH)
	assert_eq(SkeletonMain.battle_context(setup, 6, "guessed_from_art"), {})
	assert_push_error("unknown presentation_role")
	var screen := await _mount(BAMBOO_PATH, 0, 6, "guessed_from_art")
	assert_string_contains((screen.get_node("%EncounterHeader") as Label).text, "遭遇类型未标注")
	assert_eq((screen.get("_replay") as Dictionary), {},
		"malformed producer provenance must not leave a publishable-looking replay")


func test_admitted_visual_assets_keep_their_reviewed_digests_and_dimensions() -> void:
	for path_v in EXPECTED_ASSET_SHA256:
		var path := String(path_v)
		assert_eq(FileAccess.get_sha256(path), String(EXPECTED_ASSET_SHA256[path]), path)
		var texture := load(path) as Texture2D
		assert_not_null(texture, path)
		assert_gt(texture.get_width(), 0, path)
		assert_gt(texture.get_height(), 0, path)
	assert_eq((load("res://labs/skeleton_lab/assets/backdrops/bamboo_path.png") as Texture2D).get_size(),
		Vector2(1280, 720))
	assert_eq((load("res://labs/skeleton_lab/assets/banners/victory.png") as Texture2D).get_size(),
		Vector2(600, 200))


func test_replay_feel_cues_are_deterministic_and_snapshot_silent() -> void:
	var first := await _mount(DUEL_RIVAL_PATH, 4, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	var second := await _mount(DUEL_RIVAL_PATH, 4, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	assert_eq(first.get("_cue_ledger"), [])
	assert_eq(second.get("_cue_ledger"), [])
	assert_eq(first.find_children("*", "AudioStreamPlayer", true, false).size(), 0,
		"snapshot beat mounting must remain audio-silent")
	assert_eq(second.find_children("*", "AudioStreamPlayer", true, false).size(), 0,
		"snapshot beat mounting must remain audio-silent")
	var first_report: Dictionary = first.get("_report")
	var before := first_report.duplicate(true)
	var first_beats: Array = first.get("_beats")
	var second_beats: Array = second.get("_beats")
	for i in range(mini(4, first_beats.size())):
		first.call("_animate_beat", first_beats[i])
		second.call("_animate_beat", second_beats[i])
	assert_eq(first.get("_cue_ledger"), second.get("_cue_ledger"))
	assert_eq(first_report, before, "feel cues must not mutate the supplied BattleReport")


func test_pause_freezes_visual_and_audio_cue_scheduling() -> void:
	var screen := await _mount(DUEL_RIVAL_PATH, 4, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	var beats: Array = screen.get("_beats")
	var before: Array = (screen.get("_cue_ledger") as Array).duplicate()
	screen.call("_on_pause_pressed")
	screen.call("_animate_beat", beats[1])
	assert_eq(screen.get("_cue_ledger"), before)
	screen.call("_on_pause_pressed")
	screen.call("_animate_beat", beats[1])
	assert_eq((screen.get("_cue_ledger") as Array).size(), before.size() + 1)


func test_terminal_result_schedules_one_cue_and_one_player() -> void:
	var screen := await _mount(DUEL_RIVAL_PATH, 9999, 1, SkeletonMain.BATTLE_ROLE_RIVAL)
	var beats: Array = screen.get("_beats")
	var result: Dictionary = beats[beats.size() - 1]
	screen.call("_animate_beat", result)
	screen.call("_animate_beat", result)
	var ledger: Array = screen.get("_cue_ledger")
	var terminal_tokens := ledger.filter(func(token: String) -> bool: return token.ends_with(":victory") or token.ends_with(":defeat"))
	assert_eq(terminal_tokens.size(), 1, "terminal cue token must be single-fire")
	assert_eq(screen.find_children("*", "AudioStreamPlayer", true, false).size(), 1,
		"terminal result schedules one audio player")


# A62: full-report consequences and current replay events have distinct lifetimes.
func _prefix_mount(path: String, beat: int, normal: bool = false) -> Control:
	var setup := _setup(path)
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var report := BattleSim.resolve(setup, 7)
	var context := {"setup": setup.to_dict(), "report": report,
		"presentation_role": SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE
			if path == NPC_ASSAULT_PATH else SkeletonMain.BATTLE_ROLE_FIXTURE,
		"spoils": [FINAL_SPOILS_SENTINEL], "return_screen": SkeletonScreen.WORLD}
	if not normal:
		context["beat"] = beat
	var screen := BATTLE_SCENE.instantiate() as Control
	screen.call("enter", context)
	viewport.add_child(screen)
	if normal:
		while screen.get("_beat_timer") == null:
			await get_tree().process_frame
	else:
		await wait_process_frames(3)
	return screen


func _assert_detail_locked(screen: Control) -> void:
	assert_true((screen.get_node("%Report") as Button).disabled)
	assert_eq((screen.get_node("%ReportDetail") as RichTextLabel).text, "")
	screen.call("_on_report_pressed")
	assert_false((screen.get_node("%ReportDialog") as Control).visible)
	assert_false((screen.get_node("%Log") as RichTextLabel).text.contains(FINAL_SPOILS_SENTINEL))
	assert_false((screen.get_node("%StatusText") as Label).text.contains("种子"))


func test_a62_spatial_and_nonspatial_logs_contain_only_applied_events() -> void:
	for path in [NPC_ASSAULT_PATH, BAMBOO_PATH]:
		var ready := await _prefix_mount(path, -1)
		assert_eq((ready.get_node("%Log") as RichTextLabel).text,
			String(SkeletonBattleLog.UI["battle_log_ready"]))
		_assert_detail_locked(ready)
		var replay: Dictionary = ready.get("_replay")
		var beats: Array = replay["beats"]
		var hit := _spatial_beat_index(replay, "hit")
		assert_gt(hit, 0)
		var seen_cues: Array[String] = []
		for index in range(beats.size()):
			var cue := String(beats[index]["text"])
			if not cue.is_empty():
				seen_cues.append(cue)
			if index not in [0, hit - 1, hit, beats.size() - 2, beats.size() - 1]:
				continue
			var screen := await _prefix_mount(path, index)
			var log := (screen.get_node("%Log") as RichTextLabel).get_parsed_text()
			var lines := log.split("\n", false)
			assert_lte(lines.size(), 3)
			for line in lines:
				var supported := seen_cues.is_empty() and String(line) == String(SkeletonBattleLog.UI["battle_log_ready"])
				for applied_cue in seen_cues.slice(maxi(0, seen_cues.size() - 3)):
					if String(line).ends_with(applied_cue):
						supported = true
				assert_true(supported, "each displayed event must belong to the latest applied cues")
			if index < beats.size() - 1:
				_assert_detail_locked(screen)
			else:
				assert_false((screen.get_node("%Report") as Button).disabled)
				assert_true((screen.get_node("%ReportDetail") as RichTextLabel).text.contains(FINAL_SPOILS_SENTINEL))
			if index == hit:
				assert_true(log.contains(String(beats[hit]["text"])), "first damage becomes readable on its beat")
				var names: Dictionary = (screen.get("_names") as Dictionary)["units"]
				assert_true(log.contains(String(names[String(beats[hit]["target_id"])])))
			elif index < hit:
				assert_false(log.contains(String(beats[hit]["text"])), "the first damaging hit cannot be advertised early")
			_assert_composed_native_bounds(screen, "A62 prefix %s:%d" % [path, index])
		if path == NPC_ASSAULT_PATH:
			assert_true((ready.get_node("%EncounterHeader") as Label).text.contains("袭击"))
			assert_false((ready.get_node("%EncounterHeader") as Label).text.contains("自愿切磋"))


func test_a62_normal_timer_and_snapshots_share_all_68_prefixes_and_pause() -> void:
	var normal := await _prefix_mount(NPC_ASSAULT_PATH, -1, true)
	var timer := normal.get("_beat_timer") as Timer
	assert_not_null(timer)
	assert_eq(int(normal.get("_next_beat")), 0, "observer attaches before the first actual timeout")
	var report_hash := StateHash.of(normal.get("_report"))
	var source_hash := StateHash.of(normal.get("_replay"))
	var observations: Array = []
	timer.timeout.connect(func() -> void:
		if observations.size() < int(normal.get("_next_beat")):
			observations.append({"log": (normal.get_node("%Log") as RichTextLabel).text,
				"positions": (normal.get("_display_positions") as Dictionary).duplicate(true),
				"detail_disabled": (normal.get_node("%Report") as Button).disabled})
	)
	(normal.get_node("%Pause") as Button).pressed.emit()
	await wait_seconds(SkeletonBattleScreen.BEAT_INTERVAL_SEC * 2.5)
	assert_eq(observations.size(), 0)
	_assert_detail_locked(normal)
	assert_eq((normal.get_node("%Log") as RichTextLabel).text,
		String(SkeletonBattleLog.UI["battle_log_ready"]))
	(normal.get_node("%Pause") as Button).pressed.emit()
	var limit := 0
	while observations.size() < 68 and limit < 1200:
		await wait_process_frames(1)
		limit += 1
	assert_eq(observations.size(), 68)
	for index in range(observations.size()):
		var snapshot := await _prefix_mount(NPC_ASSAULT_PATH, index)
		assert_eq((snapshot.get_node("%Log") as RichTextLabel).text, observations[index]["log"])
		assert_eq(snapshot.get("_display_positions"), observations[index]["positions"])
		assert_eq((snapshot.get_node("%Report") as Button).disabled, observations[index]["detail_disabled"])
		assert_eq(StateHash.of(snapshot.get("_report")), report_hash)
		(snapshot.get_parent() as SubViewport).queue_free()
		await wait_process_frames(1)
	assert_eq(StateHash.of(normal.get("_report")), report_hash)
	assert_eq(StateHash.of(normal.get("_replay")), source_hash)


func test_a62_detail_keyboard_scroll_close_and_missing_banner_preserve_report() -> void:
	var screen := await _prefix_mount(NPC_ASSAULT_PATH, 66)
	_assert_detail_locked(screen)
	(screen.get_node("%ResultBanner") as TextureRect).texture = null
	screen.call("_apply_beats_up_to", 67)
	assert_false((screen.get_node("%Report") as Button).disabled,
		"result availability must not depend on optional banner texture")
	var report_hash := StateHash.of(screen.get("_report"))
	var positions := StateHash.of(screen.get("_display_positions"))
	watch_signals(screen)
	var button := screen.get_node("%Report") as Button
	button.grab_focus()
	var accept := InputEventAction.new()
	accept.action = "ui_accept"
	accept.pressed = true
	screen.get_viewport().push_input(accept, true)
	accept = InputEventAction.new()
	accept.action = "ui_accept"
	screen.get_viewport().push_input(accept, true)
	await wait_process_frames(2)
	var dialog := screen.get_node("%ReportDialog") as Control
	var detail := screen.get_node("%ReportDetail") as RichTextLabel
	var close := screen.get_node("%ReportClose") as Button
	assert_true(dialog.visible, "keyboard activation opens completed report")
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(dialog.get_global_rect()))
	assert_true(close.has_focus())
	assert_true(detail.text.contains(FINAL_SPOILS_SENTINEL))
	assert_true(detail.get_parsed_text().contains("种子 7"))
	assert_eq(detail.text, screen.call("_render"), "spatial detail retains the existing complete formatter")
	var provenance_text := (screen.get_node("%Provenance") as Label).text
	assert_false(provenance_text.is_empty())
	assert_true(detail.get_parsed_text().begins_with(provenance_text),
		"keyboard-opened report leads with the provenance the header tooltip shows to mouse users")
	assert_true(detail.scroll_active)
	assert_gt(detail.get_v_scroll_bar().max_value, detail.get_v_scroll_bar().page)
	detail.scroll_to_line(detail.get_line_count() - 1)
	await wait_process_frames(2)
	assert_gt(detail.get_v_scroll_bar().value, 0.0, "last report lines are reachable by scrolling")
	assert_eq(close.find_next_valid_focus(), detail)
	assert_eq(detail.find_next_valid_focus(), close)
	var escape := InputEventKey.new()
	escape.keycode = KEY_ESCAPE
	escape.pressed = true
	screen.get_viewport().push_input(escape, true)
	assert_false(dialog.visible)
	assert_true(button.has_focus())
	button.pressed.emit()
	close.pressed.emit()
	assert_false(dialog.visible)
	assert_signal_emit_count(screen, "navigate_requested", 0)
	assert_eq(StateHash.of(screen.get("_report")), report_hash)
	assert_eq(StateHash.of(screen.get("_display_positions")), positions)


func test_a62_detail_refuses_missing_report_role_and_rejected_projection() -> void:
	var missing := await _mount_report(_setup(BAMBOO_PATH).to_dict(), {}, 9999)
	_assert_detail_locked(missing)
	assert_true((missing.get_node("%Log") as RichTextLabel).text.contains(SkeletonBattleScreen.NO_REPORT_HINT))
	var setup := _setup(BAMBOO_PATH)
	var report := BattleSim.resolve(setup, 7)
	var no_role := await _mount_report(setup.to_dict(), report, 9999, "")
	_assert_detail_locked(no_role)
	assert_eq(no_role.get("_replay"), {})
	assert_true((no_role.get_node("%Log") as RichTextLabel).text.contains(
		String(SkeletonBattleLog.UI["battle_role_error"])))
	report["topology_id"] = "topology.invalid"
	var rejected := await _mount_report(setup.to_dict(), report, 9999)
	_assert_detail_locked(rejected)
	assert_eq(rejected.get("_field_markers"), {})
	assert_eq(rejected.get("_beat_timer"), null)
	assert_push_error("topology_id")


func test_a62_current_log_draws_above_board_panels_in_both_topologies() -> void:
	for path in [NPC_ASSAULT_PATH, BAMBOO_PATH]:
		var screen := await _prefix_mount(path, 4)
		var log := screen.get_node("%Log") as Control
		for child in (screen.get_node("%Field") as Control).find_children("*", "Control", true, false):
			var node := child as Control
			if node == log or log.is_ancestor_of(node):
				continue
			if node.is_visible_in_tree() and node.get_global_rect().intersects(log.get_global_rect()):
				var effective_z := node.z_index
				var parent := node.get_parent()
				while parent != screen.get_node("%Field") and parent is CanvasItem:
					effective_z += (parent as CanvasItem).z_index
					parent = parent.get_parent()
				assert_gt(log.z_index, effective_z, "Log must draw above overlapping board node " + node.name)
		assert_eq((screen.get_node("%Report") as Button).get_parent(), screen.get_node("%Controls"))
		_assert_composed_native_bounds(screen, "A62 readable log")
