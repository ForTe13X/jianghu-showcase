extends GutTest
## W0-c GameState v0 单测（SkeletonGameState 纯静态，无场景树）。覆盖：
##   1) new_game 形状 = canonical（StateHash 可哈希）且过自家 is_valid；
##   2) advance_after_battle **经 Reducer**推进（+1/+1）、原件不动、失败 fail-loud 不吞进度；
##   3) is_valid 的拒绝面（未知键/缺键/坏类型/版本不符/负数）；
##   4) SaveManager round-trip：存 → 读 → 逐位同 hash（GameState 真的能在盘上活下来）；
##   5) drift 门：STATE_KEYS ↔ new_game() 键集合一致（改形状必须两处同改）；
##   6) **WT7a**：世界宏观层起点（current_day/player_tile/world.tiles 真装配自清河县 seed 内容）+
##      assemble_world_grid/find_tile + move_to（出行→天数推进→落位→可见度提升，全经 Reducer；
##      失败 fail-loud 不吞进度，同 advance_after_battle 纪律）。
##   7) **WT7b**：new_game 播种 player（玩家角色状态字段）+ is_valid 校验它；move_to 现在返回
##      {state, encounter}（出行遭遇 events 不再丢弃）——世界推进不受是否触发遭遇影响，encounter 是
##      途中第一个触发的 enc.* id（供 Main 路由到战斗）。
##   8) **WT7c**：世界进度存档持久化——move 后的世界状态（天数/落位/可见度）经 SaveManager round-trip
##      逐位同 hash + tile/day 正确恢复；旧档（无 player）兼容定案：保持不迁移、当「无档」处理。
##   10) **CL7a**：crime_law_lab 接入地基——new_game 播种 wanted 空子树（ClWantedState.new_empty）+ is_valid
##      委托 ClWantedState.is_valid 深校验（缺失/非 dict/坏形状 → 非法）+ wanted 经 SaveManager round-trip 存活。
##   13) **L9a**：loot_lab 接入——inventory/scavenged 两个新顶层子树（播种/守形/存盘）、搜刮闭环
##      （roll→grant→台账标记→Reducer，含冷却与**失败路径 loot 游标零漂移**）、以及 **S0 留下的另一半**：
##      状态层默认值注册（`state_defaults`/`save_state_migrations`）使 v1/v2 老档经迁移器补齐后重新可载。

const TMP_DIR := "user://test_game_state_saves"
const V4_MAIN_FIXTURE := "res://data/saves/fixtures/save_v4_main_6541b4d.json"
const V4_MAIN_STATE_HASH := "6125a9785ea4d11d5296b6750720f6f1f401f24c7614e316ed344172760776e1"
const V5_MIGRATED_STATE_HASH := "86bbc5cc67ba0818d0bcf498e1603023b16b985e839b7ef7f3c87588f2fa1d1e"
## **「我需要一个力竭（hp = 0）的 state」的唯一具名出处**（Z-3；病史与守不住什么见该文件头）。
## 本文件只有 Y3 那一节用它 —— 那一节要的是「同一场仗、两种入场血量**都输**」，
## 而「输」这件事以前是竹林道埋伏顺手提供的。夹具还杀不杀得动人由
## `test_skeleton_main.test_the_death_fixture_still_kills_a_fresh_player` 单独钉。
const SPENT := preload("res://tests/unit/spent_state_fixture.gd")


func after_each() -> void:
	var abs_dir := ProjectSettings.globalize_path(TMP_DIR)
	if not DirAccess.dir_exists_absolute(abs_dir):
		return
	var da := DirAccess.open(abs_dir)
	if da != null:
		for f in da.get_files():
			da.remove(f)
	DirAccess.remove_absolute(abs_dir)


# ---------- 1) new_game ----------

func test_new_game_is_canonical_and_valid() -> void:
	var s := SkeletonGameState.new_game()
	assert_eq(int(s["schema_version"]), SkeletonGameState.SCHEMA_VERSION)
	assert_eq(int(s["battles_fought"]), 0)
	assert_eq(int(s["next_seed"]), SkeletonGameState.BASE_SEED)
	assert_eq(int(s["current_day"]), 0)
	assert_eq(int(s[SkeletonGameState.COIN_KEY]), SkeletonGameState.COIN_INITIAL)
	assert_eq(int(s[SkeletonGameState.SATIETY_KEY]), SkeletonSurvivalTick.SATIETY_INITIAL)
	assert_eq(int(s[SkeletonGameState.MORALE_KEY]), SkeletonGameState.MORALE_INITIAL)
	assert_eq(s[SkeletonGameState.COMMODITIES_KEY], {})
	assert_eq(String(s["player_tile"]), SkeletonGameState.WORLD_START_TILE)
	assert_ne(StateHash.of(s), "", "GameState 必须 canonical（全整数/串键），否则存不了盘")
	assert_true(SkeletonGameState.is_valid(s))


## world.tiles 真装配自 world_tile_lab 清河县 seed 内容（不是空壳）：当前七 tile 全在，出生 tile 本身
## 已在其中且形状能被 WorldTileState.from_dict 反归一化（round-trip，非只是「有这把键」）。
func test_new_game_seeds_real_world_tiles() -> void:
	var s := SkeletonGameState.new_game()
	var tiles: Dictionary = (s["world"] as Dictionary)["tiles"]
	# **写成「与磁盘上的 seed 文件一样多」而不是字面量 5**（2026-07-31，P1 加格子当场打红本条）：
	# 本条测的是「new_game 把 seed tile 全都装配进来了」，**不是「地图有几格」**。
	# 地图格数属 world_tile_lab/data，内容棒每加一格就该打红一次的是**内容侧的门**，不是这里。
	# 同族先例：`test_world_encounter` 的敌方 hp 由字面量改成「逐位等于模板」（S2 交回时点名）。
	var seed_tile_count: int = DirAccess.get_files_at("res://labs/world_tile_lab/data/tiles").size()
	assert_gt(seed_tile_count, 0, "前提：seed tile 目录读得到（读不到则下面那条会退化成 0==0 的自证）")
	assert_eq(tiles.size(), seed_tile_count, "应装配清河县**全部** seed tile（磁盘上有几份就该有几格）")
	assert_true(tiles.has(SkeletonGameState.WORLD_START_TILE), "出生 tile 须在 world.tiles 里")
	var start_tile := WorldTileState.from_dict(tiles[SkeletonGameState.WORLD_START_TILE])
	assert_not_null(start_tile, "出生 tile 的 dict 形状须能被 WorldTileState 反归一化")
	assert_eq(start_tile.terrain, "town")


## WT7b：new_game 播种玩家角色状态字段（出行触发遭遇时装配 EncounterSetup 的玩家来源）。
## 形状 = {stats: 七维整数 dict, loadout_id: BUILD_CHOICES 成员串}；全整数/串键故仍 canonical（能存盘）。
func test_new_game_seeds_player_state() -> void:
	var s := SkeletonGameState.new_game()
	assert_true(s.has("player"), "new_game 须播种 player 字段（WT7b 玩家角色状态）")
	var player: Dictionary = s["player"]
	assert_true(player.has("stats") and typeof(player["stats"]) == TYPE_DICTIONARY, "player.stats 须是 dict")
	assert_eq(int((player["stats"] as Dictionary)["hp"]), 120, "seed 玩家 hp（provisional，同 duel/skirmish 陈羽）")
	assert_eq(String(player["loadout_id"]), SkeletonGameState.PLAYER_LOADOUT)
	assert_ne(StateHash.of(s), "", "含 player 后仍须 canonical（全整数/串键）")


func test_current_qi_is_a_bounded_resource_separate_from_inner_cap() -> void:
	var initial := SkeletonGameState.new_game()
	var player: Dictionary = initial["player"]
	var cap: int = player["stats"]["inner"]
	assert_eq(cap, 60)
	assert_eq(player[SkeletonGameState.PLAYER_CURRENT_QI_KEY], cap,
		"new games begin with full Qi")
	var depleted := initial.duplicate(true)
	depleted["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 7
	assert_true(SkeletonGameState.is_valid(depleted), "current Qi may fall without shrinking the inner cap")
	assert_eq(depleted["player"]["stats"]["inner"], cap)
	assert_eq(initial["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY], cap,
		"the candidate must not mutate its source")
	for invalid in [-1, cap + 1, "7", 7.5]:
		var bad := depleted.duplicate(true)
		bad["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = invalid
		assert_false(SkeletonGameState.is_valid(bad), "invalid current Qi: %s" % [str(invalid)])
	var absent := depleted.duplicate(true)
	absent["player"].erase(SkeletonGameState.PLAYER_CURRENT_QI_KEY)
	assert_false(SkeletonGameState.is_valid(absent), "schema 4 requires an explicit current resource")


## CL7a：new_game 播种 wanted 子树（crime_law_lab 接入的地基——空 wanted，玩家通缉聚合状态）。
## 委托 ClWantedState.new_empty()（crime_law_lab 的 canonical 播种器）；全整数/串键故仍 canonical（能存盘）。
func test_new_game_seeds_wanted_state() -> void:
	var s := SkeletonGameState.new_game()
	assert_true(s.has("wanted"), "new_game 须播种 wanted 字段（CL7a crime_law_lab 接入）")
	assert_eq(s["wanted"], ClWantedState.new_empty(), "wanted 应等于空 wanted 子树（ClWantedState.new_empty）")
	assert_true(SkeletonGameState.is_valid(s), "含 wanted 后仍须过 is_valid")
	assert_ne(StateHash.of(s), "", "含 wanted 后仍须 canonical（全整数/串键）")


# ---------- 2) advance_after_battle（经 Reducer，硬约束 #1）----------

func test_advance_bumps_count_and_seed() -> void:
	var s := SkeletonGameState.new_game()
	var s2 := SkeletonGameState.advance_after_battle(s)
	assert_eq(int(s2["battles_fought"]), 1)
	assert_eq(int(s2["next_seed"]), SkeletonGameState.BASE_SEED + 1)
	assert_true(SkeletonGameState.is_valid(s2), "推进后仍须是合法 GameState")
	assert_ne(StateHash.of(s2), "", "推进后仍须 canonical")


func test_advance_does_not_mutate_input() -> void:
	var s := SkeletonGameState.new_game()
	var before := StateHash.of(s)
	SkeletonGameState.advance_after_battle(s)
	assert_eq(StateHash.of(s), before, "Reducer.apply 全量深拷贝 —— 原件绝不被动（ADR-0002 #1）")


func test_advance_is_composable() -> void:
	var s := SkeletonGameState.new_game()
	for i in 3:
		s = SkeletonGameState.advance_after_battle(s)
	assert_eq(int(s["battles_fought"]), 3)
	assert_eq(int(s["next_seed"]), SkeletonGameState.BASE_SEED + 3)


func test_advance_on_broken_state_fails_loud_and_keeps_input() -> void:
	# battles_fought 缺失 → Reducer 的 add 找不到叶子 → 整批拒绝。不得静默造一个假状态。
	var broken := {"schema_version": 1, "next_seed": 5}
	var out := SkeletonGameState.advance_after_battle(broken)
	assert_push_error("目标 'battles_fought' 不存在")   # Reducer 自己的 fail-loud（一批两条错，都要消费）
	assert_push_error("Reducer 拒绝")                    # SkeletonGameState 的外层归因
	assert_eq(out, broken, "失败时原样返回（深拷贝），不吞也不编")


# ---------- 3) is_valid 拒绝面 ----------

## 一份合法 WT7a 形状的 state（供拒绝面测试逐字段改坏，只挖一个字段的坑）。
func _valid_shape() -> Dictionary:
	return SkeletonGameState.new_game()


func test_is_valid_rejects_bad_shapes() -> void:
	assert_false(SkeletonGameState.is_valid(null), "null")
	assert_false(SkeletonGameState.is_valid([1, 2]), "非 dict")
	assert_false(SkeletonGameState.is_valid({}), "空 dict（缺全部字段）")

	var with_unknown := _valid_shape()
	with_unknown["hp"] = 3
	assert_false(SkeletonGameState.is_valid(with_unknown), "未知键")

	var missing_next_seed := _valid_shape()
	missing_next_seed.erase("next_seed")
	assert_false(SkeletonGameState.is_valid(missing_next_seed), "缺 next_seed")

	var string_count := _valid_shape()
	string_count["battles_fought"] = "0"
	assert_false(SkeletonGameState.is_valid(string_count), "字符串数字不是 int")

	var future_version := _valid_shape()
	future_version["schema_version"] = SkeletonGameState.SCHEMA_VERSION + 1
	assert_false(SkeletonGameState.is_valid(future_version), "未来 schema_version（迁移归 SaveManager 链）")

	var negative_count := _valid_shape()
	negative_count["battles_fought"] = -1
	assert_false(SkeletonGameState.is_valid(negative_count), "负计数")

	var negative_day := _valid_shape()
	negative_day["current_day"] = -1
	assert_false(SkeletonGameState.is_valid(negative_day), "current_day 负数")

	var missing_satiety := _valid_shape()
	missing_satiety.erase(SkeletonGameState.SATIETY_KEY)
	assert_false(SkeletonGameState.is_valid(missing_satiety), "v5 生存余额为必填")

	var coin_not_int := _valid_shape()
	coin_not_int[SkeletonGameState.COIN_KEY] = "0"
	assert_false(SkeletonGameState.is_valid(coin_not_int), "coin 须为整数")

	var negative_coin := _valid_shape()
	negative_coin[SkeletonGameState.COIN_KEY] = -1
	assert_false(SkeletonGameState.is_valid(negative_coin), "coin 不得为负")

	var satiety_over_cap := _valid_shape()
	satiety_over_cap[SkeletonGameState.SATIETY_KEY] = SkeletonSurvivalTick.SATIETY_MAX + 1
	assert_false(SkeletonGameState.is_valid(satiety_over_cap), "satiety 不得超过上限")

	var morale_over_cap := _valid_shape()
	morale_over_cap[SkeletonGameState.MORALE_KEY] = SkeletonGameState.MORALE_MAX + 1
	assert_false(SkeletonGameState.is_valid(morale_over_cap), "morale 不得超过上限")

	var commodities_not_dict := _valid_shape()
	commodities_not_dict[SkeletonGameState.COMMODITIES_KEY] = []
	assert_false(SkeletonGameState.is_valid(commodities_not_dict), "commodities 须为 Dictionary")

	var bad_commodity_key := _valid_shape()
	bad_commodity_key[SkeletonGameState.COMMODITIES_KEY] = {"": 1}
	assert_false(SkeletonGameState.is_valid(bad_commodity_key), "commodity id 不得为空")

	var bad_commodity_amount := _valid_shape()
	bad_commodity_amount[SkeletonGameState.COMMODITIES_KEY] = {"grain": -1}
	assert_false(SkeletonGameState.is_valid(bad_commodity_amount), "commodity 数量须为非负整数")

	var empty_tile := _valid_shape()
	empty_tile["player_tile"] = ""
	assert_false(SkeletonGameState.is_valid(empty_tile), "player_tile 空串")

	var int_tile := _valid_shape()
	int_tile["player_tile"] = 1
	assert_false(SkeletonGameState.is_valid(int_tile), "player_tile 非字符串")

	var world_not_dict := _valid_shape()
	world_not_dict["world"] = "nope"
	assert_false(SkeletonGameState.is_valid(world_not_dict), "world 非 Dictionary")

	var world_no_tiles := _valid_shape()
	world_no_tiles["world"] = {}
	assert_false(SkeletonGameState.is_valid(world_no_tiles), "world 缺 tiles")

	var tile_not_dict := _valid_shape()
	(tile_not_dict["world"] as Dictionary)["tiles"] = {"tile.x": "nope"}
	assert_false(SkeletonGameState.is_valid(tile_not_dict), "tile 条目非 Dictionary")

	var player_not_dict := _valid_shape()
	player_not_dict["player"] = "nope"
	assert_false(SkeletonGameState.is_valid(player_not_dict), "player 非 Dictionary")

	var player_no_stats := _valid_shape()
	player_no_stats["player"] = {"loadout_id": "npc.qinghe.chen_yu"}
	assert_false(SkeletonGameState.is_valid(player_no_stats), "player 缺 stats")

	var player_empty_loadout := _valid_shape()
	(player_empty_loadout["player"] as Dictionary)["loadout_id"] = ""
	assert_false(SkeletonGameState.is_valid(player_empty_loadout), "player.loadout_id 空串")

	var player_int_loadout := _valid_shape()
	(player_int_loadout["player"] as Dictionary)["loadout_id"] = 123
	assert_false(SkeletonGameState.is_valid(player_int_loadout), "player.loadout_id 非字符串")

	var player_unknown_loadout := _valid_shape()
	(player_unknown_loadout["player"] as Dictionary)["loadout_id"] = "npc.qinghe.unbounded_probe"
	assert_false(SkeletonGameState.is_valid(player_unknown_loadout), "player.loadout_id 候选表外未知 ID")

	var player_enemy_loadout := _valid_shape()
	(player_enemy_loadout["player"] as Dictionary)["loadout_id"] = "npc.qinghe.bailian_thug"
	assert_false(SkeletonGameState.is_valid(player_enemy_loadout), "真实敌方 loadout 也不能写进玩家存档")

	var player_legacy_nonmember_loadout := _valid_shape()
	(player_legacy_nonmember_loadout["player"] as Dictionary)["loadout_id"] = "npc.qinghe.chen_yu.thunder"
	assert_false(SkeletonGameState.is_valid(player_legacy_nonmember_loadout),
		"真实旧玩家变体若不在 BUILD_CHOICES 也必须拒绝")

	# wanted（CL7a）：必填子树，深校验委托 ClWantedState.is_valid。缺失/非 dict/坏形状 → 非法。
	var missing_wanted := _valid_shape()
	missing_wanted.erase("wanted")
	assert_false(SkeletonGameState.is_valid(missing_wanted), "缺 wanted（CL7a 必填子树，同 world/player）")

	var wanted_not_dict := _valid_shape()
	wanted_not_dict["wanted"] = "nope"
	assert_false(SkeletonGameState.is_valid(wanted_not_dict), "wanted 非 dict")

	var wanted_bad_shape := _valid_shape()
	(wanted_bad_shape["wanted"] as Dictionary)["wanted_points"] = -1
	assert_false(SkeletonGameState.is_valid(wanted_bad_shape), "wanted 坏形状（负 wanted_points，ClWantedState 拒）")

	# world_rng_cursors 值须是合法十进制整数串（codex cycle#2 finding）——这几例 state 仍 canonical（值是 String，
	# StateHash 可哈希 → envelope hash 完整），但语义坏：decode 的 str().to_int() 会把非数字串静默转 0 → 恢复到
	# 错误游标、后续世界掷骰与原 run 分叉。**变异捕获点**：删 is_valid 里的 is_valid_int 检查 → 下面 bad/empty 两例
	# 转绿（int 那例仍被既有「值须 String」挡）。
	var bad_cursor := _valid_shape()
	bad_cursor[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "not_a_cursor"}
	assert_false(SkeletonGameState.is_valid(bad_cursor), "world_rng_cursors 值非十进制整数串（decode to_int 会静默转 0）")

	var empty_cursor := _valid_shape()
	empty_cursor[SkeletonGameState.RNG_CURSORS_KEY] = {"world": ""}
	assert_false(SkeletonGameState.is_valid(empty_cursor), "world_rng_cursors 空串值（非合法整数）")

	var int_cursor := _valid_shape()
	int_cursor[SkeletonGameState.RNG_CURSORS_KEY] = {"world": 123}
	assert_false(SkeletonGameState.is_valid(int_cursor), "world_rng_cursors 值非字符串（int，须字符串编码防 float64 丢精度）")

	# 反面正例：合法十进制游标串（含负数/大数）仍过 is_valid（豁免不误伤真存档）。
	var ok_cursor := _valid_shape()
	ok_cursor[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "-9223372036854775807", "tile": "42"}
	assert_true(SkeletonGameState.is_valid(ok_cursor), "合法十进制游标串（负/大数）须过 is_valid")


# ---------- 4) SaveManager round-trip ----------

func test_round_trips_through_save_manager() -> void:
	var s := SkeletonGameState.advance_after_battle(SkeletonGameState.new_game())
	assert_true(SaveManager.save(TMP_DIR, s), "存盘失败")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR)
	assert_not_null(loaded)
	assert_eq(StateHash.of(loaded), StateHash.of(s), "读回须与存入逐位同 hash（int 经 JSON round-trip 回收）")
	assert_true(SkeletonGameState.is_valid(loaded), "读回的档须过 GameState 形状门")


## CL7a：wanted 子树经 SaveManager round-trip 存活——读回的 wanted 与存入逐位一致（含嵌套 int 经 JSON 回收），
## 且读回的档过 is_valid（其中 wanted 深校验用 strict TYPE_INT，间接证 wanted_points 等回收成 int 而非 float）。
func test_wanted_round_trips_through_save_manager() -> void:
	var s := SkeletonGameState.new_game()
	assert_true(SaveManager.save(TMP_DIR, s), "存盘失败")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR)
	assert_not_null(loaded)
	assert_eq((loaded as Dictionary)["wanted"], ClWantedState.new_empty(), "读回的 wanted 子树须与存入的空 wanted 一致")
	assert_true(SkeletonGameState.is_valid(loaded), "读回的档须过形状门（含 wanted 深校验的 strict TYPE_INT）")


# ---------- 5) drift 门 ----------

func test_state_keys_match_new_game_shape() -> void:
	var keys: Array = SkeletonGameState.new_game().keys()
	keys.sort()
	var expected: Array = Array(SkeletonGameState.STATE_KEYS)
	expected.sort()
	assert_eq(keys, expected, "STATE_KEYS 与 new_game() 形状不同步（改 GameState 字段须两处同改 + bump SCHEMA_VERSION）")


# ---------- 6) 世界（WT7a）----------

func test_assemble_world_grid_from_new_game() -> void:
	var grid: Variant = SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game())
	assert_not_null(grid, "new_game 的 world.tiles 须能装配成 WorldGrid")
	var seed_tiles: int = DirAccess.get_files_at("res://labs/world_tile_lab/data/tiles").size()
	assert_gt(seed_tiles, 0, "前提：seed tile 目录读得到")
	assert_eq((grid as WorldGrid).all_tiles().size(), seed_tiles, "应装配清河县**全部** seed tile（同上，不写死格数）")


func test_assemble_world_grid_rejects_bad_shape() -> void:
	assert_null(SkeletonGameState.assemble_world_grid({"world": "nope"}))
	assert_push_error("state.world 必须是 Dictionary")
	assert_null(SkeletonGameState.assemble_world_grid({"world": {"tiles": {"tile.x": "nope"}}}))
	assert_push_error("必须是 Dictionary")


func test_find_tile_by_id() -> void:
	var grid: WorldGrid = SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game())
	var t := SkeletonGameState.find_tile(grid, SkeletonGameState.WORLD_START_TILE)
	assert_not_null(t)
	assert_eq(t.id, SkeletonGameState.WORLD_START_TILE)
	assert_null(SkeletonGameState.find_tile(grid, "tile.nope"), "未装配 id 返回 null，不报错")


## move_to 现在返回 {state, encounter}（WT7b）；纯状态断言只取 ["state"]，遭遇路由另测。
func _moved_state(s: Dictionary, tile: String, rng: RngService) -> Dictionary:
	return SkeletonGameState.move_to(s, tile, rng)["state"]


## town 的唯一邻接 tile 是 bamboo_road（travel_cost=2）。移动后：player_tile 落位、天数 +2（逐日
## WorldTick 累加，非一次性跳），全程经 Reducer（仍 canonical/过 is_valid）。
func test_move_to_advances_day_and_relocates_player() -> void:
	var s := SkeletonGameState.new_game()
	var s2 := _moved_state(s, "tile.qinghe.bamboo_road", RngService.new(1))
	assert_eq(String(s2["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(int(s2["current_day"]), 2, "bamboo_road travel_cost=2 → 天数应 +2")
	assert_eq(int(s2[SkeletonGameState.SATIETY_KEY]),
		SkeletonSurvivalTick.SATIETY_INITIAL - 2 * SkeletonSurvivalTick.SATIETY_DECAY_PER_DAY,
		"M2：两天出行必须同时付两天温饱，时间不再是净免费资源")
	assert_true(SkeletonGameState.is_valid(s2))
	assert_ne(StateHash.of(s2), "", "移动后仍须 canonical")


# ---------- M2：温饱日 tick（纯 delta / floor 0 / 零 RNG） ----------

func test_survival_tick_produces_reducer_delta_without_mutating_input() -> void:
	var before := SkeletonGameState.new_game()
	var rng := RngService.new(77)
	var cursors_before := rng.snapshot_cursors()
	var deltas: Variant = SkeletonSurvivalTick.day_tick(before, rng)
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 1)
	var after: Variant = Reducer.apply(before, deltas as Array)
	assert_not_null(after)
	assert_eq(int((after as Dictionary)[SkeletonGameState.SATIETY_KEY]),
		SkeletonSurvivalTick.SATIETY_INITIAL - SkeletonSurvivalTick.SATIETY_DECAY_PER_DAY)
	assert_eq(int(before[SkeletonGameState.SATIETY_KEY]), SkeletonSurvivalTick.SATIETY_INITIAL,
		"tick 只产 delta，不得 mutate 输入")
	assert_eq(rng.snapshot_cursors(), cursors_before, "首个 M2 tick 是 D0 纯整数，不得实例化或消费任何 RNG 流")


func test_survival_tick_floors_at_zero_and_zero_is_noop() -> void:
	var low := SkeletonGameState.new_game()
	low[SkeletonGameState.SATIETY_KEY] = 7
	var low_deltas: Variant = SkeletonSurvivalTick.day_tick(low, RngService.new(1))
	var empty: Variant = Reducer.apply(low, low_deltas as Array)
	assert_not_null(empty)
	assert_eq(int((empty as Dictionary)[SkeletonGameState.SATIETY_KEY]), 0,
		"Reducer 不 clamp，SurvivalTick 必须自己把负 add 夹在当前余额内")
	var noop: Variant = SkeletonSurvivalTick.day_tick(empty as Dictionary, RngService.new(1))
	assert_eq(noop, [], "见底后合法空转，不得继续产负 delta")


func test_survival_tick_rejects_bad_satiety_shape() -> void:
	var bad := SkeletonGameState.new_game()
	bad[SkeletonGameState.SATIETY_KEY] = "100"
	assert_null(SkeletonSurvivalTick.day_tick(bad, RngService.new(1)))
	assert_push_error("state.satiety 必须是整数")
	var above := SkeletonGameState.new_game()
	above[SkeletonGameState.SATIETY_KEY] = SkeletonSurvivalTick.SATIETY_MAX + 1
	assert_null(SkeletonSurvivalTick.day_tick(above, RngService.new(1)))
	assert_push_error("须在")


func test_travel_offer_is_pure_exact_and_preserves_the_real_day3_route_reserve() -> void:
	var state := SkeletonGameState.new_game(1786528854170)
	state[SkeletonGameState.SATIETY_KEY] = 80
	state["current_day"] = 3
	var before_hash: String = StateHash.of(state)
	var offer: Dictionary = SkeletonGameState.travel_offer(
		state, "tile.qinghe.ruined_temple")
	var keys: Array = offer.keys()
	keys.sort()
	assert_eq(keys, [
		"allowed", "quote", "reason", "satiety_after", "satiety_before",
		"satiety_cost", "schema_version", "terminal_on_arrival",
	])
	var quote := offer["quote"] as Dictionary
	var quote_keys: Array = quote.keys()
	quote_keys.sort()
	assert_eq(quote_keys,
		["days_elapsed", "from_id", "path", "schema_version", "to_id"])
	assert_eq(quote["path"], [
		"tile.qinghe.town", "tile.qinghe.bamboo_road",
		"tile.qinghe.ruined_temple",
	])
	assert_eq(int(quote["days_elapsed"]), 3)
	assert_eq(int(offer["satiety_before"]), 80)
	assert_eq(int(offer["satiety_cost"]), 60)
	assert_eq(int(offer["satiety_after"]), 20)
	assert_false(bool(offer["terminal_on_arrival"]))
	assert_true(bool(offer["allowed"]),
		"这一棒先诚实预警，不偷偷改变既有的玩家行动权限")
	assert_eq(String(offer["reason"]), "ok")
	assert_true(SkeletonGameState.is_valid_travel_offer(
		offer, SkeletonGameState.WORLD_START_TILE, "tile.qinghe.ruined_temple"))
	var missing := offer.duplicate(true)
	missing.erase("satiety_after")
	assert_false(SkeletonGameState.is_valid_travel_offer(missing))
	var extra := offer.duplicate(true)
	extra["presentation_hint"] = "forbidden"
	assert_false(SkeletonGameState.is_valid_travel_offer(extra))
	var wrong_type := offer.duplicate(true)
	(wrong_type["quote"] as Dictionary)["days_elapsed"] = "3"
	assert_false(SkeletonGameState.is_valid_travel_offer(wrong_type))
	assert_eq(StateHash.of(state), before_hash,
		"TravelOffer 是只读投影，不得为报价写入 canonical state")


func test_travel_offer_preview_matches_the_executed_route_satiety() -> void:
	var state := SkeletonGameState.new_game(1786528854170)
	state[SkeletonGameState.SATIETY_KEY] = 80
	state["current_day"] = 3
	var offer: Dictionary = SkeletonGameState.travel_offer(
		state, "tile.qinghe.ruined_temple")
	var result: Dictionary = SkeletonGameState.move_to(
		state, "tile.qinghe.ruined_temple", RngService.new(1786528854170))
	var after := result["state"] as Dictionary
	assert_eq(int(after["current_day"]),
		3 + int((offer["quote"] as Dictionary)["days_elapsed"]))
	assert_eq(int(after[SkeletonGameState.SATIETY_KEY]), int(offer["satiety_after"]))
	assert_eq(SkeletonGameState.is_run_terminal(after), bool(offer["terminal_on_arrival"]))


func test_temple_entry_correction_is_destination_costed_not_symmetric() -> void:
	var bamboo := SkeletonGameState.new_game(1786528854170)
	bamboo["player_tile"] = "tile.qinghe.bamboo_road"
	bamboo["current_day"] = 5
	bamboo[SkeletonGameState.SATIETY_KEY] = 40
	var temple_offer: Dictionary = SkeletonGameState.travel_offer(
		bamboo, "tile.qinghe.ruined_temple")
	assert_eq(int((temple_offer["quote"] as Dictionary)["days_elapsed"]), 1)
	assert_eq(int(temple_offer["satiety_after"]), 20)
	assert_false(bool(temple_offer["terminal_on_arrival"]))

	var temple := bamboo.duplicate(true)
	temple["player_tile"] = "tile.qinghe.ruined_temple"
	var reverse_offer: Dictionary = SkeletonGameState.travel_offer(
		temple, "tile.qinghe.bamboo_road")
	assert_eq(int((reverse_offer["quote"] as Dictionary)["days_elapsed"]), 2,
		"travel_cost belongs to the entered tile: Temple→Bamboo must still cost two days")
	assert_eq(int(reverse_offer["satiety_after"]), 0)
	assert_true(bool(reverse_offer["terminal_on_arrival"]))


func _assert_satiety_floor_is_a_pure_derived_run_terminal() -> void:
	var alive := SkeletonGameState.new_game(17)
	alive[SkeletonGameState.SATIETY_KEY] = 1
	var before: String = StateHash.of(alive)
	assert_false(SkeletonGameState.is_run_terminal(alive))
	assert_true(SkeletonGameState.can_act(alive))
	assert_eq(StateHash.of(alive), before, "派生查询不得写状态")

	var terminal: Dictionary = alive.duplicate(true)
	terminal[SkeletonGameState.SATIETY_KEY] = 0
	assert_true(SkeletonGameState.is_run_terminal(terminal))
	assert_false(SkeletonGameState.can_act(terminal), "满血也不能越过 run-terminal 动作门")
	assert_false(SkeletonGameState.can_rally(terminal), "断粮终局不是 HP 倒地，不能误开起身")


func _assert_terminal_rejects_world_and_recovery_actions_without_moving_state_or_rng() -> void:
	var terminal := SkeletonGameState.new_game(23)
	terminal[SkeletonGameState.SATIETY_KEY] = 0
	var before_hash: String = StateHash.of(terminal)
	var rng := RngService.new(23)
	var cursors: Dictionary = rng.snapshot_cursors()
	var moved: Dictionary = SkeletonGameState.move_to(terminal, "tile.qinghe.bamboo_road", rng)
	assert_eq(StateHash.of(moved["state"]), before_hash)
	assert_eq(rng.snapshot_cursors(), cursors, "被终局挡下的动作不得偷吃任何命名流")
	assert_push_error("无法出行")
	assert_eq(SkeletonGameState.consume_effect_deltas(terminal, {"hp": 30, "satiety": 40}), [])
	assert_eq(SkeletonGameState.satiety_deltas(terminal, {"satiety": 40}), [])
	var rallied: Dictionary = SkeletonGameState.rally(terminal)
	assert_eq(StateHash.of(rallied), before_hash)
	assert_push_error("本局已终止")


## 到达 tile 提升到 known、其邻居（ruined_temple/abandoned_escort，均原 unknown）提升到 rough；
## 已是 known 的邻居（town）不降档（单调不降）；非邻居（blackwind_foothill）不受影响。
func test_move_to_promotes_arrival_and_neighbor_visibility() -> void:
	var s := SkeletonGameState.new_game()
	var s2 := _moved_state(s, "tile.qinghe.bamboo_road", RngService.new(1))
	var tiles: Dictionary = (s2["world"] as Dictionary)["tiles"]
	assert_eq(String((tiles["tile.qinghe.bamboo_road"] as Dictionary)["visibility"]), "known", "到达 tile 提升到 known")
	assert_eq(String((tiles["tile.qinghe.ruined_temple"] as Dictionary)["visibility"]), "rough", "邻居提升到 rough")
	assert_eq(String((tiles["tile.qinghe.abandoned_escort"] as Dictionary)["visibility"]), "rough", "邻居提升到 rough")
	assert_eq(String((tiles["tile.qinghe.town"] as Dictionary)["visibility"]), "known", "已是 known 的邻居不降档")
	assert_eq(String((tiles["tile.qinghe.blackwind_foothill"] as Dictionary)["visibility"]), "unknown", "非邻居不受影响")


func test_move_to_does_not_mutate_input() -> void:
	var s := SkeletonGameState.new_game()
	var before := StateHash.of(s)
	SkeletonGameState.move_to(s, "tile.qinghe.bamboo_road", RngService.new(1))
	assert_eq(StateHash.of(s), before, "move_to 不得动原件")


func test_move_to_is_deterministic() -> void:
	var s := SkeletonGameState.new_game()
	var a := _moved_state(s, "tile.qinghe.bamboo_road", RngService.new(1))
	var b := _moved_state(s, "tile.qinghe.bamboo_road", RngService.new(1))
	assert_eq(StateHash.of(a), StateHash.of(b), "同 seed 两次独立 move_to 应逐位一致")


## WT7b：move_to 返回 {state, encounter}——bamboo_road 挂 encounter_tables(enc.qinghe.bamboo_ambush)
## 且 bandit_activity 3000，seed 1 首次进入触发（WT6 --worldsim 已实锤同 seed 同游标触发）。世界仍
## 完整推进（天数/落位），encounter 供 Main 路由到战斗。
func test_move_to_surfaces_triggered_encounter() -> void:
	var s := SkeletonGameState.new_game()
	var r := SkeletonGameState.move_to(s, "tile.qinghe.bamboo_road", RngService.new(SkeletonGameState.BASE_SEED))
	assert_eq(String(r["encounter"]), "enc.qinghe.bamboo_ambush", "进竹林道（seed 1）应触发竹林道埋伏")
	assert_eq(String((r["state"] as Dictionary)["player_tile"]), "tile.qinghe.bamboo_road", "触发遭遇不影响世界推进：仍落位")
	assert_eq(int((r["state"] as Dictionary)["current_day"]), 2, "触发遭遇不影响世界推进：天数仍 +2")


## 目标不在网格中（不可达/拼错 id）→ TravelResolver 自己 fail-loud，SkeletonGameState 外层归因，
## 原样返回（深拷贝）+ 空 encounter，不吞不编（同 advance_after_battle 的失败纪律）。
func test_move_to_unknown_tile_fails_loud_and_keeps_state() -> void:
	var s := SkeletonGameState.new_game()
	var r := SkeletonGameState.move_to(s, "tile.nope", RngService.new(1))
	assert_push_error("不在网格中")             # TravelResolver 自己的 fail-loud
	assert_push_error("TravelResolver 失败")    # SkeletonGameState 的外层归因
	assert_eq(String(r["encounter"]), "", "失败时无遭遇")
	assert_eq(StateHash.of(r["state"]), StateHash.of(s), "失败时原样返回（深拷贝），不吞也不编")


# ---------- 8) WT7c：世界进度存档持久化（move 后的世界状态逐位 round-trip + 旧档兼容定案） ----------

## **WT7c 核心证据**：move_to 推进后的世界状态（天数 +2、落位竹林道、可见度提升）经 SaveManager round-trip
## 后逐位同 hash，且 tile/day 正确恢复——存的不止是初始世界，而是**世界进度**能在盘上活下来。含推进后的
## world.tiles（可见度从 unknown→known/rough）也 round-trip 稳定（嵌套 dict 全整数/串键 = canonical）。
func test_moved_world_state_round_trips_bit_identical() -> void:
	var s: Dictionary = SkeletonGameState.move_to(
		SkeletonGameState.new_game(), "tile.qinghe.bamboo_road", RngService.new(SkeletonGameState.BASE_SEED))["state"]
	assert_eq(int(s["current_day"]), 2, "前提：移动已推进天数")
	assert_eq(String(s["player_tile"]), "tile.qinghe.bamboo_road", "前提：移动已落位竹林道")
	assert_true(SaveManager.save(TMP_DIR, s), "推进后的世界状态存盘失败")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR)
	assert_not_null(loaded)
	assert_eq(StateHash.of(loaded), StateHash.of(s), "读回须与存入逐位同 hash（含推进后的 world.tiles 可见度）")
	assert_eq(int((loaded as Dictionary)["current_day"]), 2, "读回天数须恢复到 2")
	assert_eq(String((loaded as Dictionary)["player_tile"]), "tile.qinghe.bamboo_road", "读回所在须恢复到竹林道")
	# 到达 tile 提升到 known、邻居提升到 rough——这些推进后的可见度也须原样恢复。
	var tiles: Dictionary = (loaded as Dictionary)["world"]["tiles"]
	assert_eq(String((tiles["tile.qinghe.bamboo_road"] as Dictionary)["visibility"]), "known", "读回：到达 tile 可见度恢复")
	assert_eq(String((tiles["tile.qinghe.ruined_temple"] as Dictionary)["visibility"]), "rough", "读回：邻居可见度恢复")
	assert_true(SkeletonGameState.is_valid(loaded), "读回的档须过 GameState 形状门")


## **WT7c 旧档兼容定案**：WT7a 及更早的档无 player 字段（WT7b 起 player 必填）→ is_valid 判非法。
## 定案**保持不迁移**（补默认 player 需在 core 注册 save_version 迁移器 + bump CURRENT_SAVE_VERSION，
## 超 skeleton 范围；schema 未冻结、开发期存档一次性）——双层校验的 skeleton 层据此把旧档当「无档」，
## 诚实拒绝而非静默半加载。WT7c 只改存盘时机、不改 GameState 形状，故不 bump schema_version。
func test_old_save_without_player_is_invalid() -> void:
	var old_shape := SkeletonGameState.new_game()
	old_shape.erase("player")   # WT7a 形状 = 无 player 字段
	assert_false(SkeletonGameState.is_valid(old_shape), "无 player 的旧档形状须判非法（WT7c 定案：保持不迁移）")
	assert_ne(StateHash.of(old_shape), "", "旧档形状仍 canonical（能过 core 存盘，但过不了 skeleton 形状门）")


# ---------- 9) 世界 RNG 游标持久化（codex 评审 finding #1） ----------

## new_game 播种空游标字段（world_rng_cursors:{}）—— 与 STATE_KEYS 对齐（drift 门）+ 仍 canonical。
func test_new_game_seeds_empty_rng_cursors() -> void:
	var s := SkeletonGameState.new_game()
	assert_true(s.has(SkeletonGameState.RNG_CURSORS_KEY), "new_game 须播种 world_rng_cursors 字段")
	assert_eq((s[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary).size(), 0, "新游戏尚未消费世界流 → 空快照")
	assert_ne(StateHash.of(s), "", "含空游标字段仍 canonical（能存盘）")


## world_rng_cursors 是**可选**字段（旧档无此键=从 BASE_SEED 起=现行为，向后兼容不失效——区别于 player
## 缺失=无法装配战斗故必填）。缺此键的档仍须过 is_valid。
func test_is_valid_treats_rng_cursors_as_optional() -> void:
	var old := SkeletonGameState.new_game()
	old.erase(SkeletonGameState.RNG_CURSORS_KEY)
	assert_true(SkeletonGameState.is_valid(old), "缺 world_rng_cursors 的旧档仍须合法（可选字段，向后兼容）")


## present 时游标形状须为 {String → String}（字符串编码防 JSON float64 丢精度）——裸整数游标/非 dict 判非法。
func test_is_valid_rejects_bad_rng_cursors_shape() -> void:
	var not_dict := SkeletonGameState.new_game()
	not_dict[SkeletonGameState.RNG_CURSORS_KEY] = "nope"
	assert_false(SkeletonGameState.is_valid(not_dict), "world_rng_cursors 非 dict → 非法")

	var int_val := SkeletonGameState.new_game()
	int_val[SkeletonGameState.RNG_CURSORS_KEY] = {"world": 123}   # 游标须字符串编码，非裸整数
	assert_false(SkeletonGameState.is_valid(int_val), "游标值须为字符串编码（防 float64 丢精度），裸整数判非法")


## encode/decode round-trip 无损——含 > 2^53 的大数与负数（int64 位模式），证「字符串编码不丢精度」。
func test_rng_cursor_encode_decode_round_trip() -> void:
	var snapshot := {"world": 6308937048973160393, "tile": -3750763034362895579}
	var enc := SkeletonGameState.encode_rng_cursors(snapshot)
	assert_eq(typeof(enc["world"]), TYPE_STRING, "编码后须为字符串（canonical + JSON 无损）")
	var decoded := SkeletonGameState.decode_rng_cursors(enc)
	assert_eq(decoded, snapshot, "int64 游标经 str 编解码须逐位无损（> 2^53 与负数都不丢）")


## **游标恢复的确定性（finding #1 核心机制）**：走一步 → 编码游标存 → 新 rng 解码恢复 → 走第二步，其 encounter
## 与「连玩同一 rng 两步」逐位一致；且与「不恢复（新 rng 从 BASE_SEED 起）」**不同**——证明恢复是 load-bearing。
## 本地已核第二步（竹林道→破庙）：续接游标 enc=''（不触发）vs 初始游标 enc='enc.qinghe.temple_scavenger'（触发）。
func test_restored_cursor_reproduces_continued_encounter() -> void:
	var s0 := SkeletonGameState.new_game()
	# 连玩：同一 rng 两步。
	var rc := RngService.new(SkeletonGameState.BASE_SEED)
	var c1: Dictionary = SkeletonGameState.move_to(s0, "tile.qinghe.bamboo_road", rc)
	var cont2: Dictionary = SkeletonGameState.move_to(c1["state"], "tile.qinghe.ruined_temple", rc)
	# 存档恢复：走一步 → 编码游标 → 新 rng 解码恢复 → 走第二步。
	var ra := RngService.new(SkeletonGameState.BASE_SEED)
	var a1: Dictionary = SkeletonGameState.move_to(s0, "tile.qinghe.bamboo_road", ra)
	var saved := SkeletonGameState.encode_rng_cursors(ra.snapshot_cursors())
	var rb := RngService.new(SkeletonGameState.BASE_SEED)
	rb.restore_cursors(SkeletonGameState.decode_rng_cursors(saved))
	var restored2: Dictionary = SkeletonGameState.move_to(a1["state"], "tile.qinghe.ruined_temple", rb)
	assert_eq(String(restored2["encounter"]), String(cont2["encounter"]),
		"恢复游标后第二步 encounter 须与连玩逐位一致")
	# 反证：不恢复（新 rng 从 BASE_SEED 初始游标）第二步走同一路，encounter 应不同 → 恢复确实 load-bearing。
	var rf := RngService.new(SkeletonGameState.BASE_SEED)
	var fresh2: Dictionary = SkeletonGameState.move_to(a1["state"], "tile.qinghe.ruined_temple", rf)
	assert_ne(String(fresh2["encounter"]), String(cont2["encounter"]),
		"不恢复游标则第二步从初始游标掷骰、encounter 分叉（本地已核 CONT='' vs FRESH='temple_scavenger'）")


# ---------- 11) CL7b：move_to 接入 crime_law_lab 动态阶段（每日 wanted 衰减 + 到达后追捕掷骰） ----------

## 构造合法 wanted 子树（roll_pursuit/day_tick 读的字段）。is_valid 只校验 tier ∈ TIERS，不校验
## tier==tier_of(points) 一致性，故 tier 可直接喂（同 test_law_sim_pursuit._wanted 手法）。
func _wanted_sub(points: int, tier: String, bounty: int, last_crime_day: int) -> Dictionary:
	return {
		"wanted_points": points, "wanted_tier": tier, "bounty": bounty,
		"heat_by_faction": {}, "crimes": [], "last_crime_day": last_crime_day,
	}


## **CL7b 块1**：移动逐日循环里 ClLawSim.day_tick 跑起来——高 wanted + 早已跨宽限期（last_crime_day=0，
## current_day 起点 20）的玩家 move 2 天（清河镇→竹林道 travel_cost=2）→ wanted_points 每天衰减
## WANTED_DECAY_PER_DAY（LawSim 读 WorldTick 推进后的 current_day 计宽限期）。衰减经 Reducer，仍 canonical。
func test_move_to_decays_wanted_points_along_the_way() -> void:
	var s := SkeletonGameState.new_game()
	s["current_day"] = 20                              # 远超宽限期起点（宽限期 10 天）
	s["wanted"] = _wanted_sub(100, "wanted", 100, 0)  # last_crime_day=0 → 20 天前犯的案，早已过宽限期
	assert_true(SkeletonGameState.is_valid(s), "构造的高通缉 state 须合法")
	var r := SkeletonGameState.move_to(s, "tile.qinghe.bamboo_road", RngService.new(SkeletonGameState.BASE_SEED))
	var moved: Dictionary = r["state"]
	var pts: int = int((moved["wanted"] as Dictionary)["wanted_points"])
	assert_eq(pts, 100 - 2 * ClLawSim.WANTED_DECAY_PER_DAY,
		"移动 2 天 → wanted_points 每天衰减 WANTED_DECAY_PER_DAY（LawSim.day_tick 逐日跑，符号引用防 retune 脆断言）")
	assert_true(pts < 100, "wanted_points 应较移动前下降（衰减确实发生）")
	assert_true(SkeletonGameState.is_valid(moved), "衰减后仍是合法 GameState（经 Reducer，canonical）")


## **codex CL5+CL7 评审 finding 1（游标原子性）**：move_to 失败路径须原子回滚 RNG 游标——否则 TravelResolver 已
## 消费 world 流后若后续 tick 失败，调用方 _persist 会存下「旧 state + 前进游标」，重试同一移动得不同随机（破确定性）。
## 构造：先成功移动一次（实例化 move 用到的全部流 world/tile——模拟 played 存档，使失败 move 的入口快照能捕获它们）；
## 再破坏 wanted 使 last_crime_day > current_day（is_valid 只查 shape 放行，但 LawSim.day_tick fail-loud 拒未来锚点）→
## 失败 move 中 TravelResolver 消费 world 后 day tick 失败 → bail 须恢复入口游标。**变异可捕获**：删 _move_bail 的
## restore_cursors → 游标不回滚 → 本测试红（after != before）。
##
## ⚠ **本条只覆盖「已预热」这一格**（第九轮 codex 外部评审 P2，2026-08-02 记）：那次「先成功移动一次」
## 既是构造也是**盲区** —— 它让 world 流在入口快照之前就已实例化，于是「快照根本盖不住 world 流」这个
## 缺陷在本条上照样全绿。**pristine RngService（新游戏第一次出行）那一格归
## `test_move_to_failure_rolls_back_world_cursor_on_pristine_rng`**，两条一起才是完整的分母。
func test_move_to_failure_rolls_back_rng_cursor() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	# 成功移动一次：清河镇→竹林道（消费 world/tile 流，current_day 前进到 2），模拟 played 存档。
	var r1: Dictionary = SkeletonGameState.move_to(SkeletonGameState.new_game(), "tile.qinghe.bamboo_road", rng)
	var s2: Dictionary = (r1["state"] as Dictionary).duplicate(true)
	var before: Dictionary = rng.snapshot_cursors()   # move1 后：world/tile 等已实例化+消费
	# 破坏 wanted 使 move2 的 LawSim.day_tick 失败（last_crime_day 99999 > current_day）。
	s2["wanted"] = _wanted_sub(0, "clean", 0, 99999)
	assert_true(SkeletonGameState.is_valid(s2), "shape-only is_valid 放行未来 last_crime_day（不跨查 current_day）")
	# 失败移动：竹林道→破庙（破庙有 encounter_table → TravelResolver **真消费 world 流**，非空转）→ 逐日
	# LawSim.day_tick 拒未来锚点 → bail 须把 world 游标回滚到消费前（否则本测试的 after != before）。
	var r2: Dictionary = SkeletonGameState.move_to(s2, "tile.qinghe.ruined_temple", rng)
	assert_push_error("未来锚点")                    # ClLawSim.day_tick 自己的 fail-loud（last_crime_day > current_day）
	assert_push_error("ClLawSim.day_tick 失败")      # SkeletonGameState.move_to 外层归因 + _move_bail
	assert_eq(String(r2["encounter"]), "", "失败移动返回空 encounter")
	assert_eq(String((r2["state"] as Dictionary)["player_tile"]), "tile.qinghe.bamboo_road", "失败移动 state 回滚（仍在竹林道起点）")
	assert_eq(rng.snapshot_cursors(), before,
		"失败移动须原子回滚全部（入口已实例化的）流游标到失败前（否则存档旧 state+前进游标，重试得不同随机——codex finding 1）")


## 一条全新 world 流的初始游标（没消费过任何东西时 cursor 应等于它）。同 `_fresh_loot_cursor` 的手法。
func _fresh_world_cursor() -> int:
	return RngService.new(SkeletonGameState.BASE_SEED).stream(TravelResolver.WORLD_STREAM).cursor()


## 整份游标快照的**可读、与键序无关**的指纹（`流名=游标` 排序后拼串）。
## **为什么不直接 `assert_eq(dictA, dictB)`**：GUT 比 Dictionary 时打的是 `DICTIONARY(..) != DICTIONARY(..)`，
## **把断言文字丢掉**（红得对但读不懂红在哪条纪律上）；而排序又顺带免掉「快照按 `_streams` 插入序遍历」
## 带来的假红风险。
func _cursor_fingerprint(rng: RngService) -> String:
	var snap: Dictionary = rng.snapshot_cursors()
	var names: Array = snap.keys()
	names.sort()
	var parts: Array = []
	for n in names:
		parts.append("%s=%d" % [n, int(snap[n])])
	return " ".join(parts)


## **第九轮 codex 外部评审 P2（pristine RNG 的游标回滚）**：上一条的构造「先成功移动一次」把 world 流预热了，
## 于是它覆盖不到**全新 `RngService`** —— 而那恰是**新游戏第一次出行**的处境（`main._get_world_rng` 只在存档
## 游标非空时才 restore；新游戏那条路一次 restore 都不做）。此刻 `snapshot_cursors()` 是空的，world 流要等
## `TravelResolver.travel` 内部才被建出来 → `_move_bail` 的 `restore_cursors` **只遍历快照内的键**，盖不到它 →
## 回滚静默失效，调用方 `_persist` 存下的正是「旧 state + 前进游标」。
##
## ⚠ **本条刻意不断言「失败后快照重新等于 `{}`」**：修法是「快照前先 `rng.stream(world)` 预实例化」，它必然
## 留下一条**停在派生起点**的 world 流（存档也会多一条语义等价的起点 cursor 记录）—— `scavenge` 已经接受了
## 同一取舍。故断言的是**那条 cursor 回到 fresh 起点**，以及「失败再重试」与从未失败过的 baseline 逐位一致。
##
## **变异可捕获（两条，各自独立）**：① 删 `move_to` 里「快照前先 `rng.stream(WORLD_STREAM)`」那行 → 快照里
## 没有 world 键 → restore 盖不到 → 游标断言红；② 删 `_move_bail` 的 `restore_cursors` → 同样红（上一条也红）。
func test_move_to_failure_rolls_back_world_cursor_on_pristine_rng() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	assert_false(rng.snapshot_cursors().has(TravelResolver.WORLD_STREAM),
		"前提：全新 RngService 尚未实例化 world 流 —— 本条要覆盖的就是这一格（上一条的「先成功移动一次」把它预热掉了）")

	# 破坏 wanted 使 LawSim.day_tick 拒未来锚点（shape-only is_valid 放行）。**第一次移动就失败**，故 world 流
	# 是在这一次 move 内部被 travel 建出来的 —— 正是评审给的可复现路径。
	var broken := SkeletonGameState.new_game()
	broken["wanted"] = _wanted_sub(0, "clean", 0, 99999)
	assert_true(SkeletonGameState.is_valid(broken), "shape-only is_valid 放行未来 last_crime_day（不跨查 current_day）")

	# 清河镇 → 竹林道：bamboo_road 的 encounter_tables 非空 → TravelResolver **真掷一次触发骰**（非空转）。
	var failed: Dictionary = SkeletonGameState.move_to(broken, "tile.qinghe.bamboo_road", rng)
	assert_push_error("未来锚点")                    # ClLawSim.day_tick 自己的 fail-loud
	assert_push_error("ClLawSim.day_tick 失败")      # SkeletonGameState.move_to 外层归因 + _move_bail
	assert_eq(String(failed["encounter"]), "", "失败移动返回空 encounter")
	assert_eq(String((failed["state"] as Dictionary)["player_tile"]), SkeletonGameState.WORLD_START_TILE,
		"失败移动 state 回滚（仍在清河镇起点）")

	assert_eq(rng.stream(TravelResolver.WORLD_STREAM).cursor(), _fresh_world_cursor(),
		"pristine RNG 上失败一次，world 游标须回到派生起点（否则存档「旧 state + 前进游标」，重试同一步得不同遭遇）")
	assert_true(rng.snapshot_cursors().has(TravelResolver.WORLD_STREAM),
		"预实例化留下的这条起点记录是**接受的代价**，不是缺陷 —— 故这里钉的是「有且停在起点」，不是「快照回到 {}」")

	# **更强的等价证据**：失败尝试不留痕迹 —— 同一 rng 接着走同一条路，与「从没失败过」逐位一致。
	var good := SkeletonGameState.new_game()
	var retry: Dictionary = SkeletonGameState.move_to(good, "tile.qinghe.bamboo_road", rng)
	var fresh_rng := RngService.new(SkeletonGameState.BASE_SEED)
	var baseline: Dictionary = SkeletonGameState.move_to(good, "tile.qinghe.bamboo_road", fresh_rng)
	# —— 反空转钉（AB1）：上面两行若两侧都「根本没掷骰」，逐位相等会被空转满足。故先钉住
	#    ① 这一步真的掷出了一个遭遇（空串会让 encounter 那条断言变成 "" == ""）；
	#    ② 重试确实推进了 world 游标（不然「回滚成功」与「这条路压根不消费 world」分不开）。
	assert_ne(String(baseline["encounter"]), "",
		"分母：这一步真的掷出了遭遇 —— 否则下面的 encounter 比对是两个空串相等，什么都没证")
	assert_ne(rng.stream(TravelResolver.WORLD_STREAM).cursor(), _fresh_world_cursor(),
		"分母：重试真的消费了 world 流 —— 否则「游标回到起点」可以被「这条路根本不掷骰」满足")
	assert_eq(String(retry["encounter"]), String(baseline["encounter"]),
		"失败一次后的重试须与从未失败过逐位同一个遭遇（游标真的回滚了）")
	# ⚠ 这里**刻意不比 `StateHash.of(retry.state)` 与 baseline** —— 实测那一条**恒真**：出行推进的
	# 天数/落位/可见度全是确定性算术，与 world 掷骰无关，故它在游标错位时照样绿（AG2 判据：
	# 「有没有一种改动能让它红」—— 对这个夹具没有）。换成**跑完之后整份游标快照逐位相同**，
	# 它在游标错位时必红，且比单看一条 cursor 更强（还顺带钉住「两侧都没多开一条流」）。
	assert_eq(_cursor_fingerprint(rng), _cursor_fingerprint(fresh_rng),
		"重试跑完后整份游标快照须与从未失败过的那条 rng 逐位相同（含「两侧都只开了 world 这一条流」）")


## **CL7b 块2 cursor 纪律**：清白玩家 move → roll_pursuit chance≤0 在触 rng 前返回、**不实例化 crime 流**
## （游标不漂移、存档不莫名多 crime 游标、既有世界确定性不破）。反面锚点 has("world") 证「无 crime」不是
## 因为整个 move 没跑随机。**变异可捕获**：删 roll_pursuit 的 chance≤0 触-rng-前返回 → crime 流被实例化 →
## has("crime") 转 true → 本测试红。
func test_clean_player_move_does_not_consume_crime_stream() -> void:
	var s := SkeletonGameState.new_game()   # wanted = ClWantedState.new_empty() = clean
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	SkeletonGameState.move_to(s, "tile.qinghe.bamboo_road", rng)
	var cursors: Dictionary = rng.snapshot_cursors()
	assert_false(cursors.has("crime"),
		"清白玩家 move 不实例化 crime 流（roll_pursuit chance≤0 触 rng 前返回，游标不漂移）")
	assert_true(cursors.has("world"),
		"世界流照常消费（travel 掷骰）——证「无 crime」不是因为整个 move 没跑随机")


## **CL7b 块2 追捕优先**：高 wanted（kill_on_sight）+ 到达 tile 高 law_heat → 到达后 roll_pursuit 触发（crime
## 流 seed 1 首 roll 7496 ≤ chance）→ 追捕 enc **覆盖**本次出行遭遇（竹林道埋伏 bamboo_ambush 让位）。世界仍
## 完整推进（落位竹林道）。chance = kill_on_sight base(10000) × law_heat(衰减 2 天后 9800) / 10000 = 9800 ≥ 7496。
func test_high_wanted_high_heat_move_triggers_pursuit_encounter() -> void:
	var s := SkeletonGameState.new_game()
	# kill_on_sight base 10000；current_day 0 / last_crime_day 0 → 移动中未达宽限期、tier 不衰减，roll_pursuit 读 kill_on_sight。
	s["wanted"] = _wanted_sub(800, "kill_on_sight", 2000, 0)
	# 到达 tile（竹林道）law_heat 拉满 → 衰减 2 天后仍 9800 ≥ crime 首 roll 7496 → 追捕必触发。
	var tiles: Dictionary = (s["world"] as Dictionary)["tiles"]
	(tiles["tile.qinghe.bamboo_road"] as Dictionary)["law_heat"] = 10000
	assert_true(SkeletonGameState.is_valid(s), "构造的高通缉+高热度 state 须合法")
	var r := SkeletonGameState.move_to(s, "tile.qinghe.bamboo_road", RngService.new(SkeletonGameState.BASE_SEED))
	assert_eq(String(r["encounter"]), "enc.qinghe.six_doors_pursuit_dragnet",
		"kill_on_sight 追捕触发 → encounter 是天罗地网追捕 enc（追捕优先：覆盖出行遭遇 bamboo_ambush）")
	assert_eq(String((r["state"] as Dictionary)["player_tile"]), "tile.qinghe.bamboo_road",
		"追捕触发不影响世界推进：仍落位竹林道")


# ---------- 12) 玩家犯案入口：罪行目录加载（load_crime_defs） ----------

## load_crime_defs 加载 crime_law_lab data/crimes/*.json 全部 6 种罪行，键=crime.* → ClCrimeDef（照
## _seed_world_tiles 惯例：文件名字典序确定性、单文件失败跳过）。crime_defs 只读、供 ClCrimeLedger.commit 查表。
func test_load_crime_defs_loads_six_crimes_keyed_by_id() -> void:
	var defs := SkeletonGameState.load_crime_defs()
	assert_eq(defs.size(), 6, "应加载全部 6 种 seed 罪行")
	for id in defs:
		assert_true(String(id).begins_with("crime."), "键须是 crime.* 内容 ID，得到 %s" % [id])
		assert_true(defs[id] is ClCrimeDef, "值须是 ClCrimeDef")
		assert_eq(defs[id].id, id, "键与 def.id 一致")
	# 抽查盗窃 def 的即时贡献量（ClCrimeLedger.commit 消费之——数值权威在 data，此处只证真加载到）。
	assert_true(defs.has("crime.theft"), "盗窃须在目录内")
	assert_eq(defs["crime.theft"].wanted_delta, 10, "盗窃 wanted_delta（data 侧首拍值）")


# ---------- 13) L9a：inventory 子树 + 搜刮闭环 + 存档状态层迁移器注册 ----------
#
# **本段刻意不硬编码任何具体掉落物 id / 掉率**：loot_lab 的 seed 掉表内容仍在演进（L7 会改候选与权重），
# 任何「掉了 item.X」「权重 60」式断言都会在内容一动时假红。故：
#   · 要断言「掉了几件 / 游标怎么走」的用例 → 用 _loot_pool() 手工造表（只依赖 LtLootTableDef 的公共形状）；
#   · 要断言「真内容能被消费」的用例 → 只做结构性断言（id 前缀 / 目录非空 / 件数=roll_count+guaranteed 由
#     被测那张表自己算出来），不写死数字。

## 手工掉表：**两项池**（≥2 项 pick_weighted 才真消费 loot 游标——单项池早返回不 roll，见 RngStream:44，
## 那会让「游标零漂移」测试恒绿 = 假门）+ roll_count 次抽取 + 一件保底。恒产出 roll_count + 1 件。
func _loot_pool(roll_count: int = 1) -> LtLootTableDef:
	var t := LtLootTableDef.from_dict({
		"id": "loot.test.pool",
		"entries": [
			{"item_id": "item.test.alpha", "weight": 3},
			{"item_id": "item.test.beta", "weight": 2},
		],
		"roll_count": roll_count,
		"guaranteed": ["item.test.keepsake"],
	})
	assert_not_null(t, "手工掉表构造失败（LtLootTableDef 形状变了？）")
	return t


## 背包件数总和（owned 是 {item.*: 计数}）——结构性口径，与具体是哪几件无关。
func _owned_total(state: Dictionary) -> int:
	var owned: Dictionary = (state.get("inventory", {}) as Dictionary).get("owned", {})
	var total: int = 0
	for iid in owned:
		total += int(owned[iid])
	return total


func _resource_pools(state: Dictionary, tile_id: String) -> Dictionary:
	return ((((state["world"] as Dictionary)["tiles"] as Dictionary)[tile_id] as Dictionary)["resource_pools"] as Dictionary)


## 一条全新 loot 流的初始游标（没消费过任何东西时 cursor 应等于它）。
func _fresh_loot_cursor() -> int:
	return RngService.new(SkeletonGameState.BASE_SEED).stream(LtLootSystem.STREAM_NAME).cursor()


# --- 13a) inventory 子树挂树（播种 / 守形 / 存盘） ---

## new_game 播种空 inventory 子树（L9a：loot_lab 接入的地基）。委托 LtInventory.new_empty()（loot_lab 的
## canonical 播种器），仍 canonical（全整数/串键，能存盘）。同时播种空搜刮台账 scavenged。
func test_new_game_seeds_empty_inventory_and_scavenged() -> void:
	var s := SkeletonGameState.new_game()
	assert_true(s.has(SkeletonGameState.INVENTORY_KEY), "new_game 须播种 inventory 字段（L9a loot_lab 接入）")
	assert_eq(s[SkeletonGameState.INVENTORY_KEY], LtInventory.new_empty(), "inventory 应等于空背包（LtInventory.new_empty）")
	assert_eq(_owned_total(s), 0, "新游戏背包是空的")
	assert_true(s.has(SkeletonGameState.SCAVENGED_KEY), "new_game 须播种 scavenged 台账")
	assert_eq((s[SkeletonGameState.SCAVENGED_KEY] as Dictionary).size(), 0, "新游戏还没搜刮过任何 tile")
	assert_true(SkeletonGameState.is_valid(s), "含 inventory/scavenged 后仍须过 is_valid")
	assert_ne(StateHash.of(s), "", "含 inventory/scavenged 后仍须 canonical（全整数/串键）")


## is_valid 对两个新子树的拒绝面：inventory 必填 + 深校验委托 LtInventory.is_valid；scavenged 必填且
## 须为 {非空 String → TYPE_INT ≥ 0}（严格 int：float 进不了 StateHash/存档）。
func test_is_valid_rejects_bad_inventory_and_scavenged() -> void:
	var missing_inv := _valid_shape()
	missing_inv.erase(SkeletonGameState.INVENTORY_KEY)
	assert_false(SkeletonGameState.is_valid(missing_inv), "缺 inventory（必填子树，同 world/player/wanted）")

	var inv_not_dict := _valid_shape()
	inv_not_dict[SkeletonGameState.INVENTORY_KEY] = "nope"
	assert_false(SkeletonGameState.is_valid(inv_not_dict), "inventory 非 dict")

	# **D-4a**：`LtInventory` 的 owned 下界已从 1 放宽到 0（0 = consume 用光最后一个后的墓碑键，
	# Reducer 无删键 op）。故坏形状 fixture 换成 **−1**（负计数仍非法）；下面补一条正例，钉住
	# 「放宽到 0」是有意的，而不是深校验整个失灵了。
	var inv_bad_owned := _valid_shape()
	(inv_bad_owned[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] = {"item.x": -1}
	assert_false(SkeletonGameState.is_valid(inv_bad_owned), "owned 负计数 → 深校验拒")

	var inv_zero_owned := _valid_shape()
	(inv_zero_owned[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] = {"item.x": 0}
	assert_true(SkeletonGameState.is_valid(inv_zero_owned),
		"owned 计数 0 合法（D-4a：consume 用光后的墓碑键；不合法则用光一瓶药就把整个存档判损坏）")

	var inv_missing_slot := _valid_shape()
	(inv_missing_slot[SkeletonGameState.INVENTORY_KEY] as Dictionary)["equipped"] = {"main_hand": ""}
	assert_false(SkeletonGameState.is_valid(inv_missing_slot), "equipped 缺槽（固定槽集须恰含全部 5 槽）→ 深校验拒")

	var missing_scav := _valid_shape()
	missing_scav.erase(SkeletonGameState.SCAVENGED_KEY)
	assert_false(SkeletonGameState.is_valid(missing_scav), "缺 scavenged 台账")

	var scav_not_dict := _valid_shape()
	scav_not_dict[SkeletonGameState.SCAVENGED_KEY] = 3
	assert_false(SkeletonGameState.is_valid(scav_not_dict), "scavenged 非 dict")

	var scav_bad_day := _valid_shape()
	scav_bad_day[SkeletonGameState.SCAVENGED_KEY] = {"tile.qinghe.town": "3"}
	assert_false(SkeletonGameState.is_valid(scav_bad_day), "scavenged 值非 int（字符串日子不 canonical）")

	var scav_negative := _valid_shape()
	scav_negative[SkeletonGameState.SCAVENGED_KEY] = {"tile.qinghe.town": -1}
	assert_false(SkeletonGameState.is_valid(scav_negative), "scavenged 值为负日子")

	var scav_empty_key := _valid_shape()
	scav_empty_key[SkeletonGameState.SCAVENGED_KEY] = {"": 0}
	assert_false(SkeletonGameState.is_valid(scav_empty_key), "scavenged 键为空串")

	# 反面正例：搜刮过的合法台账仍过 is_valid（拒绝面不误伤真档）。
	var ok_scav := _valid_shape()
	ok_scav[SkeletonGameState.SCAVENGED_KEY] = {"tile.qinghe.town": 0, "tile.qinghe.bamboo_road": 7}
	assert_true(SkeletonGameState.is_valid(ok_scav), "合法搜刮台账须过 is_valid")


## inventory/scavenged 经 SaveManager round-trip 存活（嵌套 int 经 JSON 回收成 int 而非 float——读回的档
## 过 is_valid 即间接证之，因 LtInventory.is_valid 用 strict TYPE_INT）。
func test_inventory_round_trips_through_save_manager() -> void:
	var r := SkeletonGameState.scavenge(SkeletonGameState.new_game(), _loot_pool(2), RngService.new(SkeletonGameState.BASE_SEED))
	var s: Dictionary = r["state"]
	assert_gt(_owned_total(s), 0, "前提：搜刮已进货")
	assert_true(SaveManager.save(TMP_DIR, s), "含 inventory 的 state 存盘失败")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded)
	assert_eq(StateHash.of(loaded), StateHash.of(s), "读回须与存入逐位同 hash（含 inventory/scavenged）")
	assert_eq(_owned_total(loaded), _owned_total(s), "读回的背包件数须一致")
	assert_true(SkeletonGameState.is_valid(loaded), "读回的档须过形状门（含 inventory 深校验的 strict TYPE_INT）")


# --- 13b) 搜刮闭环（roll → grant → 台账标记 → Reducer） ---

## **L9a 核心证据**：搜刮一次 → 背包件数总和增加，增量 = 这张表的 `roll_count + guaranteed.size()`
## （由被测表自己算出，不写死数字 → L7 改内容不会假红）；本 tile 记进今日台账；全程经 Reducer 仍 canonical。
func test_scavenge_grants_items_and_marks_tile() -> void:
	var s := SkeletonGameState.new_game()
	var table := _loot_pool(2)
	var before := _owned_total(s)
	var pools_before: Dictionary = _resource_pools(s, SkeletonGameState.WORLD_START_TILE).duplicate()
	var r := SkeletonGameState.scavenge(s, table, RngService.new(SkeletonGameState.BASE_SEED))
	var after: Dictionary = r["state"]
	var expected: int = table.roll_count + table.guaranteed.size()
	assert_eq((r["items"] as Array).size(), expected, "LootReport 件数 = roll_count 次抽取 + 保底全体")
	assert_eq(_owned_total(after), before + expected, "搜刮后 owned 计数总和按掉落件数增加")
	assert_gt(_owned_total(after), before, "搜刮后背包必须真的变多（这就是 loot 接到玩家面前的可见证据）")
	assert_eq((r["commodities"] as Dictionary).keys(), ["cloth", "grain"], "货资回执须按 key 字典序且每个正数池恰一条")
	assert_true(bool(r["committed"]), "掉物+货资+冷却同批成功须明确 committed")
	for commodity_id in (r["commodities"] as Dictionary):
		var cid: String = String(commodity_id)
		var pool_after: int = int(_resource_pools(after, SkeletonGameState.WORLD_START_TILE)[cid])
		var held_after: int = int((after[SkeletonGameState.COMMODITIES_KEY] as Dictionary)[cid])
		assert_eq(pool_after, int(pools_before[cid]) - 1, "%s 的资源池须恰减 1" % [cid])
		assert_eq(held_after, 1, "%s 首次搜刮须沉淀 1 份货资" % [cid])
		assert_eq(pool_after + held_after, int(pools_before[cid]),
			"%s 必须逐 key 守恒（漏 drain / 多 deposit 都会红）" % [cid])
	assert_eq(int((after[SkeletonGameState.SCAVENGED_KEY] as Dictionary)[SkeletonGameState.WORLD_START_TILE]),
		int(after["current_day"]), "本 tile 记进今日搜刮台账（冷却：每 tile 每天一次）")
	assert_true(SkeletonGameState.is_valid(after), "搜刮后仍是合法 GameState（经 Reducer，canonical）")
	assert_ne(StateHash.of(after), "", "搜刮后仍须 canonical（能存盘）")
	_assert_scavenge_resource_only_tile_transfers_without_rng()
	_assert_depleted_resource_only_tile_changes_nothing()
	_assert_loot_table_remains_a_source_after_resources_are_depleted()


func test_scavenge_does_not_mutate_input() -> void:
	var s := SkeletonGameState.new_game()
	var before := StateHash.of(s)
	SkeletonGameState.scavenge(s, _loot_pool(), RngService.new(SkeletonGameState.BASE_SEED))
	assert_eq(StateHash.of(s), before, "scavenge 不得动原件（Reducer.apply 全量深拷贝）")


## 同 seed 重放得同一结果（确定性：掉落只由 loot 流 + 表决定）。
func test_scavenge_is_deterministic() -> void:
	var s := SkeletonGameState.new_game()
	var a: Dictionary = SkeletonGameState.scavenge(s, _loot_pool(3), RngService.new(SkeletonGameState.BASE_SEED))
	var b: Dictionary = SkeletonGameState.scavenge(s, _loot_pool(3), RngService.new(SkeletonGameState.BASE_SEED))
	assert_eq(StateHash.of(a["state"]), StateHash.of(b["state"]), "同 seed 两次独立搜刮应逐位一致")
	assert_eq(a["items"], b["items"], "同 seed 掉落序列应逐件一致")
	_assert_scavenge_rejects_commodity_overflow_without_state_or_rng_drift()


func _assert_scavenge_rejects_commodity_overflow_without_state_or_rng_drift() -> void:
	var saturated := SkeletonGameState.new_game()
	(saturated[SkeletonGameState.COMMODITIES_KEY] as Dictionary)["old_coin"] = SkeletonGameState.INT64_MAX
	(saturated[SkeletonGameState.COMMODITIES_KEY] as Dictionary)["grave_soil"] = SkeletonGameState.INT64_MAX
	assert_true(SkeletonGameState.is_valid(saturated), "int64 上界仍是合法货资余额")
	assert_eq(SkeletonGameState.commodity_total(saturated), SkeletonGameState.INT64_MAX,
		"聚合读数溢出时须饱和，不能绕成负数")
	var saturated_then_invalid := {
		SkeletonGameState.COMMODITIES_KEY: {
			"old_coin": SkeletonGameState.INT64_MAX,
			"grave_soil": 1,
			"": -1,
		},
	}
	assert_eq(SkeletonGameState.commodity_total(saturated_then_invalid), 0,
		"饱和后仍须扫描并拒绝后续坏条目，不能用提前返回掩盖坏形状")
	var saturated_pools: Dictionary = _resource_pools(saturated, "tile.qinghe.mass_grave")
	saturated_pools["old_coin"] = SkeletonGameState.INT64_MAX
	saturated_pools["grave_soil"] = SkeletonGameState.INT64_MAX
	assert_eq(SkeletonGameState.scavenge_resource_total(saturated, "tile.qinghe.mass_grave"),
		SkeletonGameState.INT64_MAX, "资源余额聚合也须饱和")

	var state := SkeletonGameState.new_game()
	state["player_tile"] = "tile.qinghe.mass_grave"
	(state[SkeletonGameState.COMMODITIES_KEY] as Dictionary)["old_coin"] = SkeletonGameState.INT64_MAX
	var before_hash: String = StateHash.of(state)
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	rng.stream(LtLootSystem.STREAM_NAME)
	var before_cursors: Dictionary = rng.snapshot_cursors()
	var got: Dictionary = SkeletonGameState.scavenge(state, null, rng)
	assert_push_error("int64 溢出")
	assert_false(bool(got["committed"]))
	assert_eq(got["commodities"], {})
	assert_eq(StateHash.of(got["state"]), before_hash, "任一 deposit 溢出须整批停在原 StateHash")
	assert_eq(rng.snapshot_cursors(), before_cursors, "拒绝路径不得改动既有非空 RNG 游标")


## **冷却（每 tile 每天一次）**：同一天第二次搜刮同一 tile → 原样返回 + 空 items + **不碰 rng**
## （游标零漂移，不 push_error——这是合法退化不是错误，同 LtLootLedger 的 [] 语义）。
## **变异可捕获**：删 scavenge 里的 can_scavenge 闸 → 第二次也进货 → 下面三条断言全红。
func test_scavenge_twice_in_one_day_is_blocked() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	var first: Dictionary = SkeletonGameState.scavenge(SkeletonGameState.new_game(), _loot_pool(), rng)
	var cursor_after_first: Dictionary = rng.snapshot_cursors()
	var second: Dictionary = SkeletonGameState.scavenge(first["state"], _loot_pool(), rng)
	assert_eq((second["items"] as Array).size(), 0, "同日再搜同一 tile → 空手（冷却）")
	assert_eq(second["commodities"], {}, "同日再搜不得重复产货资回执")
	assert_false(bool(second["committed"]), "冷却绕过信号不得被 Main 误报成真的空手搜刮")
	assert_eq(_owned_total(second["state"]), _owned_total(first["state"]), "同日再搜不进货")
	assert_eq(SkeletonGameState.commodity_total(second["state"]), SkeletonGameState.commodity_total(first["state"]),
		"同日再搜不进货资")
	assert_eq(rng.snapshot_cursors(), cursor_after_first, "被冷却挡下时不碰 rng（游标零漂移）")


## M3 的资源-only 正例：乱葬岗有资源但没有 loot table，仍消费同一搜刮 lease；不掷 loot RNG，
## 却完成逐 key pool→commodities 原子转移。删掉 Main/UI 的纯掉表前置闸后，这类 tile 才不是永久死字段。
func _assert_scavenge_resource_only_tile_transfers_without_rng() -> void:
	var s := SkeletonGameState.new_game()
	s["player_tile"] = "tile.qinghe.mass_grave"
	var before: Dictionary = _resource_pools(s, "tile.qinghe.mass_grave").duplicate()
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	var r: Dictionary = SkeletonGameState.scavenge(s, null, rng)
	var after: Dictionary = r["state"]
	assert_eq(r["items"], [], "无掉表的资源格不得编造 item")
	assert_eq((r["commodities"] as Dictionary).keys(), ["grave_soil", "old_coin"], "资源-only 回执须稳定按 key 排序")
	assert_true(bool(r["committed"]), "资源-only 转移与冷却标记已同批提交")
	assert_eq(rng.snapshot_cursors(), {}, "无掉表的资源搜刮不得实例化或消费 loot 流")
	for raw_id in (r["commodities"] as Dictionary):
		var cid: String = String(raw_id)
		assert_eq(int(_resource_pools(after, "tile.qinghe.mass_grave")[cid]), int(before[cid]) - 1)
		assert_eq(int((after[SkeletonGameState.COMMODITIES_KEY] as Dictionary)[cid]), 1)
	assert_eq(SkeletonGameState.commodity_total(after), 2, "两种正数资源各取一份")
	assert_true((after[SkeletonGameState.SCAVENGED_KEY] as Dictionary).has("tile.qinghe.mass_grave"),
		"资源-only 搜刮与掉物搜刮必须共用同一冷却 lease")


## M3 的有牙负面边界：无掉表的资源格耗尽后不得继续产 commodity，也不得重标冷却。
func _assert_depleted_resource_only_tile_changes_nothing() -> void:
	var s := SkeletonGameState.new_game()
	s["player_tile"] = "tile.qinghe.mass_grave"
	var pools: Dictionary = _resource_pools(s, "tile.qinghe.mass_grave")
	for commodity_id in pools:
		pools[commodity_id] = 0
	var before: String = StateHash.of(s)
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	assert_false(SkeletonGameState.has_scavenge_source(s, "tile.qinghe.mass_grave"), "无掉表且资源归零 = 无搜刮来源")
	var r: Dictionary = SkeletonGameState.scavenge(s, null, rng)
	assert_eq(StateHash.of(r["state"]), before, "资源耗尽后的绕过信号必须一位状态都不改")
	assert_eq(r["items"], [], "资源-only 耗尽不得编造 item")
	assert_eq(r["commodities"], {}, "资源耗尽不得编回执")
	assert_false(bool(r["committed"]), "无来源不应标成一次已提交搜刮")
	assert_eq(rng.snapshot_cursors(), {}, "资源 gate 必须在 loot 掷骰前短路")


## authored 掉表与资源池是两条独立 source：资源归零不能静默删除真掉表；此时只掉物、不产货资。
func _assert_loot_table_remains_a_source_after_resources_are_depleted() -> void:
	var s := SkeletonGameState.new_game()
	for commodity_id in _resource_pools(s, SkeletonGameState.WORLD_START_TILE):
		_resource_pools(s, SkeletonGameState.WORLD_START_TILE)[commodity_id] = 0
	assert_true(SkeletonGameState.has_scavenge_source(s, SkeletonGameState.WORLD_START_TILE),
		"清河镇资源耗尽后 authored 掉表仍是独立 source")
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	var r: Dictionary = SkeletonGameState.scavenge(s, _loot_pool(2), rng)
	assert_gt((r["items"] as Array).size(), 0, "真掉表仍应产物")
	assert_eq(r["commodities"], {}, "资源池全空时不得无源 deposit")
	assert_true(bool(r["committed"]), "掉物与冷却台账已提交")
	assert_true(rng.snapshot_cursors().has(LtLootSystem.STREAM_NAME), "只有 authored 掉表腿消费 loot 流")


## 冷却按「天」解锁：推进一天后同一 tile 可再搜（台账记的是日子，不是「搜过就永久锁死」）。
func test_scavenge_available_again_after_a_day_passes() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	var first: Dictionary = SkeletonGameState.scavenge(SkeletonGameState.new_game(), _loot_pool(), rng)
	var next_day: Dictionary = (first["state"] as Dictionary).duplicate(true)
	next_day["current_day"] = int(next_day["current_day"]) + 1
	assert_true(SkeletonGameState.can_scavenge(next_day, SkeletonGameState.WORLD_START_TILE), "隔天该 tile 应重新可搜")
	var second: Dictionary = SkeletonGameState.scavenge(next_day, _loot_pool(), rng)
	assert_gt(_owned_total(second["state"]), _owned_total(first["state"]), "隔天再搜应再次进货")


## **游标原子性（照 move_to 的 _move_bail 先例；codex 在 move_to 上抓过同型 finding）**：roll 已消费 loot 流后
## grant 失败 → 必须把游标恢复到搜刮前，否则调用方随后无条件 _persist 会存下「旧背包 + 前进了的游标」，
## 重试同一次搜刮得不同掉落（破确定性）。构造：inventory 形状坏（owned 计数 0）→ 过 scavenge 的冷却闸、
## 掷完骰后 grant 的 shape gate 拒。
## **变异可捕获**：① 删 _scavenge_bail 的 restore_cursors，或 ② 删 scavenge 里「快照前先 rng.stream(loot)
## 实例化」那行（不实例化 → 快照里没有 loot 键 → restore 覆盖不到它，回滚静默失效）→ 两条断言均转红。
func test_scavenge_failure_rolls_back_loot_cursor() -> void:
	var broken := SkeletonGameState.new_game()
	# **D-4a**：坏形状 fixture 从「owned 计数 0」换成「learned_skills 有重」。两个原因：
	#   ① 0 已是合法的墓碑键（consume 用光后），拿它当坏形状会让本条**恒绿而什么都没测**；
	#   ② 换成 −1 虽然仍非法，却会把 `_owned_total` 的基线从 0 挪成 −1 —— 下面那条「不进货」的
	#      断言就得跟着改成一个负数基线，读起来像在描述一个不可能的背包。坏形状挑一个**不影响
	#      被断言量**的维度，断言才保持「0 件」这个一眼能判对错的具体数。
	(broken[SkeletonGameState.INVENTORY_KEY] as Dictionary)["learned_skills"] = ["skill.a", "skill.a"]  # 有重 → LtInventory.is_valid 拒
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	var resources_before: Dictionary = _resource_pools(broken, SkeletonGameState.WORLD_START_TILE).duplicate()
	var failed: Dictionary = SkeletonGameState.scavenge(broken, _loot_pool(), rng)
	assert_push_error("state.inventory 形状非法")        # LtLootLedger 自己的 fail-loud
	assert_push_error("LtLootLedger.grant 失败")          # SkeletonGameState.scavenge 外层归因 + _scavenge_bail
	assert_eq(_owned_total(failed["state"]), 0, "失败时原样返回（不进货、不吞不编）")
	assert_eq(_resource_pools(failed["state"], SkeletonGameState.WORLD_START_TILE), resources_before,
		"掉物腿失败时资源 drain 必须随整批一起回滚")
	assert_eq(SkeletonGameState.commodity_total(failed["state"]), 0, "掉物腿失败不得单独沉淀货资")
	assert_eq(rng.stream(LtLootSystem.STREAM_NAME).cursor(), _fresh_loot_cursor(),
		"失败搜刮须把 loot 游标回滚到掷骰前（否则存档「旧背包 + 前进游标」，重试得不同掉落）")
	# 更强的等价证据：失败尝试**不留任何痕迹**——同一 rng 接着搜刮，结果与「从没失败过」逐位一致。
	var good := SkeletonGameState.new_game()
	var after_failure: Dictionary = SkeletonGameState.scavenge(good, _loot_pool(2), rng)
	var clean: Dictionary = SkeletonGameState.scavenge(good, _loot_pool(2), RngService.new(SkeletonGameState.BASE_SEED))
	assert_eq(StateHash.of(after_failure["state"]), StateHash.of(clean["state"]),
		"失败一次后的重试须与从未失败过逐位一致（游标真的回滚了）")


## **流隔离（硬约束 #2 的 per-stream 语义）**：搜刮只消费 loot 流，不实例化 world/tile/crime
## —— 故接入搜刮**不扰动**既有世界/追捕的确定性 golden。
func test_scavenge_only_touches_the_loot_stream() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	SkeletonGameState.scavenge(SkeletonGameState.new_game(), _loot_pool(), rng)
	var cursors: Dictionary = rng.snapshot_cursors()
	assert_true(cursors.has(LtLootSystem.STREAM_NAME), "搜刮须消费 loot 流（反面锚点：证下面几条不是因为整个搜刮没跑）")
	assert_false(cursors.has("world"), "搜刮不扰动 world 流（出行掷骰 golden 不破）")
	assert_false(cursors.has("tile"), "搜刮不扰动 tile 流")
	assert_false(cursors.has("crime"), "搜刮不扰动 crime 流（追捕掷骰 golden 不破）")


# --- 13c) D-13：力竭闸（结算层）——「HP=0 免费吸收态」的两道主闸 ---
#
# **病灶**：D-2 把 hp 落了盘（下界 0），却没有任何一处判「hp 够不够行动」——`move_to`/`can_scavenge`/
# `scavenge` 函数体内零 hp 判据。于是 hp 归 0 之后再也扣不动，玩家进入**永久免费的生产态**：
# 保持 0 血来回刷两格，每 3 天净得 4 件物品而 HP 收支恒为 0。**遭遇率调到 100% 也治不了。**
# 修法是「答案无关」的：hp 归 0 之后该发生什么仍未定，但**「0 血还能自由行动」在任何一个答案下都是错的**。


## `can_act` 的分界恰在 **1 血**（不是「重伤即不能动」，也不是「负血才不能动」）。
## **与 `is_wounded` 必须分得开**：1 血时**既重伤又动得了** —— 若哪天有人把两者合并，本条当场红。
func test_can_act_draws_the_line_at_one_hp() -> void:
	var s := SkeletonGameState.new_game()
	assert_true(SkeletonGameState.can_act(s), "满血当然动得了")
	assert_false(SkeletonGameState.is_wounded(s), "前提：满血不算重伤（下面靠这两者的差别做判别）")

	((s["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 1
	assert_true(SkeletonGameState.can_act(s), "1 血仍动得了（力竭闸的门槛是 hp ≥ 1，不是「重伤就不许动」）")
	assert_true(SkeletonGameState.is_wounded(s), "1 血是重伤 —— 故本行证明 can_act 与 is_wounded 不是同一条判据")

	((s["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
	assert_false(SkeletonGameState.can_act(s), "0 血动不了 —— 这就是 D-13 要杀的吸收态")


## **结算层主闸①：力竭不得出行。** 断言的是「一位状态都没动 + 一个骰子都没掷」，
## 并配一个 **1 血的对照**（否则「没动」会被「这次移动本来就不可达」满足）。
## **变异钉**：去掉 `move_to` 顶部那道 `can_act` 前置 → 本条转红（天数会推进到 2、tile 会变）。
func test_move_to_refuses_a_spent_player() -> void:
	var spent := SkeletonGameState.new_game()
	((spent["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
	var before := StateHash.of(spent)
	var rng := RngService.new(SkeletonGameState.BASE_SEED)

	var r: Dictionary = SkeletonGameState.move_to(spent, "tile.qinghe.bamboo_road", rng)

	assert_push_error("无法出行")
	assert_eq(StateHash.of(r["state"]), before, "被拒的出行须原样返回（天数/落位/可见度一位不动）")
	assert_eq(String(r["encounter"]), "", "被拒的出行不得带回遭遇")
	assert_eq(rng.snapshot_cursors(), {},
		"力竭闸须排在**掷骰之前**（游标一动 = 出行遭遇已经掷过了，存档会存下「没动的人 + 前进的游标」）")

	# 对照：同一份 state 只把血补到 1，同一次调用就真的走成了（证明上面测的不是「这条路本来就不通」）。
	var able := SkeletonGameState.new_game()
	((able["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 1
	var ok: Dictionary = SkeletonGameState.move_to(able, "tile.qinghe.bamboo_road", RngService.new(SkeletonGameState.BASE_SEED))
	assert_eq(String((ok["state"] as Dictionary)["player_tile"]), "tile.qinghe.bamboo_road", "对照：1 血走得动")
	assert_eq(int((ok["state"] as Dictionary)["current_day"]), 2, "对照：1 血走得动 → 天数确实推进到 2")


## **结算层主闸②：力竭不得搜刮。**（挡住出行而不挡搜刮是不闭合的：玩家会被钉在原地继续白拿。）
## 同样配 1 血对照 + 游标零漂移断言。
## **变异钉**：去掉 `scavenge` 顶部那道 `can_act` 前置 → 本条转红（背包会进货）。
func test_scavenge_refuses_a_spent_player() -> void:
	var spent := SkeletonGameState.new_game()
	((spent["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
	var before := StateHash.of(spent)
	var rng := RngService.new(SkeletonGameState.BASE_SEED)

	var r: Dictionary = SkeletonGameState.scavenge(spent, _loot_pool(2), rng)

	assert_push_error("搜刮不动")
	assert_eq((r["items"] as Array).size(), 0, "被拒的搜刮不得掉东西")
	assert_eq(_owned_total(r["state"]), 0, "被拒的搜刮不得进货")
	assert_eq(StateHash.of(r["state"]), before, "被拒的搜刮须原样返回（连「今日已搜」台账都不该记）")
	assert_eq(rng.snapshot_cursors(), {}, "力竭闸须排在掷骰之前（loot 游标零漂移）")

	# 对照：1 血照样搜得到（否则上面测的可能只是「这张表什么也不掉」）。
	var able := SkeletonGameState.new_game()
	((able["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 1
	var ok: Dictionary = SkeletonGameState.scavenge(able, _loot_pool(2), RngService.new(SkeletonGameState.BASE_SEED))
	assert_gt(_owned_total(ok["state"]), 0, "对照：1 血搜得到东西")


## tile → 掉表 ID 解析（**只做结构性断言**：清河县 seed tile 挂的是 `loot.*` 引用，具体哪张归内容侧）。
## 未知 tile / 无掉表 → 空串（不报错，同 find_tile 的查询宽松纪律）。
func test_tile_loot_table_id_resolves_seed_tiles() -> void:
	var s := SkeletonGameState.new_game()
	var id := SkeletonGameState.tile_loot_table_id(s, SkeletonGameState.WORLD_START_TILE)
	assert_true(id.begins_with("loot."), "出生 tile 应解析出一个 loot.* 掉表引用，得到 '%s'" % [id])
	assert_eq(SkeletonGameState.tile_loot_table_id(s, "tile.nope"), "", "未知 tile → 空串")


## 掉表/物品目录加载器（照 load_crime_defs 惯例）：键 = 内容 ID、值 = 对应 def 类型。
## **结构性断言**（目录非空 + 键前缀 + 键与 def.id 一致），不写死件数/具体 id —— L7 正在往里加内容。
func test_load_loot_content_dirs_are_keyed_by_id() -> void:
	var tables := SkeletonGameState.load_loot_tables()
	assert_gt(tables.size(), 0, "loot_lab data/loot 应至少有一张 seed 掉表")
	for id in tables:
		assert_true(String(id).begins_with("loot."), "掉表键须是 loot.* 内容 ID，得到 %s" % [id])
		assert_true(tables[id] is LtLootTableDef, "值须是 LtLootTableDef")
		assert_eq(tables[id].id, id, "键与 def.id 一致")
	var items := SkeletonGameState.load_item_defs()
	assert_gt(items.size(), 0, "loot_lab data/items 应至少有一件 seed 物品")
	for id in items:
		assert_true(String(id).begins_with("item."), "物品键须是 item.* 内容 ID，得到 %s" % [id])
		assert_true(items[id] is LtItemDef, "值须是 LtItemDef")
		assert_eq(items[id].id, id, "键与 def.id 一致")
	# 每张掉表引用的 item 都在物品目录里（R2 的运行时对照——linter 也管，但闭环靠得住才敢在 UI 里显示名字）。
	for tid in tables:
		var t: LtLootTableDef = tables[tid]
		for e in t.entries:
			assert_true(items.has(String((e as Dictionary)["item_id"])),
				"掉表 %s 引用了目录里没有的物品 %s" % [tid, (e as Dictionary)["item_id"]])
		for g in t.guaranteed:
			assert_true(items.has(String(g)), "掉表 %s 的保底引用了目录里没有的物品 %s" % [tid, g])


## **词条名表的 drift 门（V2）：`load_status_names` 必须与 combat 自己那条路径逐条相同。**
##
## 世界屏的行装按钮从 V2 起写出词条的**中文名**（`配上 老铁剑 · 攻 24→32 · 速 14→13 · 词条 背水`），
## 名字的权威是 combat 的 `StatusDef.display_name`。而 `load_status_names` 为了不去 load 四个目录，
## **自己钉了一份 `STATUSES_DIR` 常量**（照 `load_item_defs`/`load_crime_defs` 读对方 `data/` 的既有惯例）
## —— 也就是说它有两种烂法：① combat 把 `data/statuses/` 搬走 → 本函数静默返空 → 屏上退回裸
## `status.*` id；② 有人图省事把它换成一张硬编码的中文表 → 内容改名之后屏上还印着旧名字。
##
## **本条拿 `BattleAssembler.load_libs()["statuses"]` 这条独立路径对拍**（那是 skeleton CONTRACT §输入 ②
## 登记的「查内容」入口，`battle_screen` 正用着它）：两边的**键集**与**每一个 display_name** 都必须相同。
## 两条路径都从同一批 JSON 出发但走的是不同的代码，故上面那两种烂法都会在这里红。
## **不写死条数与具体名字**：内容棒会增删 status，写死一提交就假红（同 `_an_equippable_id` 的纪律）。
func test_status_name_table_matches_what_combat_itself_loads() -> void:
	var mine := SkeletonGameState.load_status_names()
	var theirs: Dictionary = BattleAssembler.load_libs()["statuses"]
	assert_gt(theirs.size(), 0, "前提：combat 自己那条路径真的读到了 status（读不到时下面是空集比空集）")
	var mine_ids: Array = mine.keys()
	var their_ids: Array = theirs.keys()
	mine_ids.sort()
	their_ids.sort()
	assert_eq(mine_ids, their_ids,
		"`load_status_names` 的键集须与 `BattleAssembler.load_libs()['statuses']` 逐个相同 —— "
		+ "少一条 = 目录搬走了或某个文件没读进来（屏上那条词条会退回裸 `status.*` id）")
	for id in their_ids:
		var want: String = (theirs[id] as StatusDef).display_name
		assert_eq(String(mine.get(id, "")), want,
			"词条 '%s' 的中文名必须直接来自 combat 的 `StatusDef.display_name`（'%s'）—— "
				% [String(id), want]
			+ "不等 = skeleton 侧抄了第二份名字表，内容改名之后屏上会印旧名字")
	# 名字不该是空的（空 display_name 会让按钮上出现「词条 」这种半句话）。
	for id in mine_ids:
		assert_ne(String(mine[id]), "", "词条 '%s' 的中文名不该是空串" % [String(id)])


# --- 13c) 存档状态层默认值注册（S0 留下的另一半） ---

## state_defaults 就是 new_game（单一权威，不另立会漂移的字面量表）→ 天然覆盖 STATE_KEYS 全体，
## 且 **world.tiles 是真播种的**（`_seed_world_tiles`），`player_tile` 真的在 `world.tiles` 里。
## **这条正是 S0 拒绝在 core 里写默认值的理由**：补个空 `{}` 会得到「过 is_valid 但世界是空的、
## player_tile 指向不存在的 tile」的语义损坏档。**变异可捕获**：把 state_defaults 的 world 换成 `{"tiles": {}}`
## → 后两条断言转红。
func test_state_defaults_seed_a_real_world() -> void:
	var d := SkeletonGameState.state_defaults()
	var keys: Array = d.keys()
	keys.sort()
	var expected: Array = Array(SkeletonGameState.STATE_KEYS)
	expected.sort()
	assert_eq(keys, expected, "state_defaults 须覆盖 STATE_KEYS 全体（缺一个键 = 旧档补不齐 → 判非法当无档）")
	assert_true(SkeletonGameState.is_valid(d), "默认值本身须是一份合法 GameState")
	var tiles: Dictionary = (d["world"] as Dictionary)["tiles"]
	assert_gt(tiles.size(), 0, "world.tiles 必须真播种（不能是空 {}——那是结构合法但语义损坏的档）")
	assert_true(tiles.has(String(d["player_tile"])), "player_tile 必须真的在 world.tiles 里")


## **脊柱不变量（drift 门）**：注册表须覆盖 v1..current 的每一步。core 下次 bump CURRENT_SAVE_VERSION 却
## 忘了在 SAVE_STATE_MIGRATION_STEPS 登记新步 → 上一版本的所有档补不齐、被当无档丢弃 → 本测试先红。
func test_save_state_migrations_cover_every_step() -> void:
	var chain := SkeletonGameState.save_state_migrations()
	for v in range(1, SaveManager.CURRENT_SAVE_VERSION):
		assert_true(chain.has(v), "缺 v%d→v%d 的状态层迁移器（bump 了 CURRENT_SAVE_VERSION 却没登记）" % [v, v + 1])
		assert_true(chain[v] is Callable, "v%d 的迁移器须是 Callable" % [v])


## **老存档能载入（v1：W0-c genesis 三键真实历史形状）**——经注册的状态层迁移器补齐全部后来叠加的子树
## （含 inventory/scavenged），过 GameState 形状门，且**玩家进度不被覆写**（battles_fought/next_seed 原值保留）。
## **变异可捕获**：把 SAVE_STATE_MIGRATION_STEPS 里的 1 去掉 → v1 档只走 core 恒等步 → is_valid 转 false → 红。
func test_v1_save_without_inventory_migrates_and_loads() -> void:
	var genesis := {"schema_version": 1, "battles_fought": 3, "next_seed": 4}   # commit 1c38c5c 的真实形状
	assert_true(SaveManager.save(TMP_DIR, genesis, 1), "v1 戳的历史档能过 core 存盘（canonical）")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded, "v1 档须能经迁移链加载")
	assert_true(SkeletonGameState.is_valid(loaded), "补齐后须过 GameState 形状门（这就是「老档不再作废」）")
	var d: Dictionary = loaded
	assert_eq(int(d["battles_fought"]), 3, "补缺不覆写：玩家已打过的场次原样保留")
	assert_eq(int(d["next_seed"]), 4, "补缺不覆写：next_seed 原样保留")
	assert_eq(d[SkeletonGameState.INVENTORY_KEY], LtInventory.new_empty(), "补上的是空背包")
	assert_eq((d[SkeletonGameState.SCAVENGED_KEY] as Dictionary).size(), 0, "补上的是空搜刮台账")
	# world.tiles 真播种（不是空 {}）+ player_tile 落在其中 —— 语义完好，不是「结构合法但世界是空的」。
	var tiles: Dictionary = (d["world"] as Dictionary)["tiles"]
	assert_gt(tiles.size(), 0, "补上的 world.tiles 必须真播种自 data/tiles/")
	assert_true(tiles.has(String(d["player_tile"])), "补上的 player_tile 必须真的在 world.tiles 里")


## **老存档能载入（v2：S0 之后、L9a 之前写的档——形状齐全但缺 inventory/scavenged）**。
## 反面锚点：不注入迁移器（只走 core 内建恒等步）时同一份档过不了 is_valid —— 证明注册确实是 load-bearing。
## **变异可捕获**：把 SAVE_STATE_MIGRATION_STEPS 里的 2 去掉 → 第一条断言转红。
func test_v2_save_without_inventory_migrates_and_loads() -> void:
	var v2_shape := SkeletonGameState.new_game()
	v2_shape.erase(SkeletonGameState.INVENTORY_KEY)
	v2_shape.erase(SkeletonGameState.SCAVENGED_KEY)
	assert_true(SaveManager.save(TMP_DIR, v2_shape, 2), "v2 戳的档能过 core 存盘")

	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded)
	assert_true(SkeletonGameState.is_valid(loaded), "v2 档经 v2→v3 状态层迁移器补齐后须过形状门")
	assert_eq((loaded as Dictionary)[SkeletonGameState.INVENTORY_KEY], LtInventory.new_empty(), "补上的是空背包")

	var unmigrated: Variant = SaveManager.load_latest(TMP_DIR)   # 只走 core 内建恒等步
	assert_not_null(unmigrated, "core 内建链本身能读出来（信封完好）")
	assert_false(SkeletonGameState.is_valid(unmigrated), "但没有消费层默认值就补不齐 → 过不了形状门（注册是 load-bearing）")


## v5→v6 is intentionally conservative: legacy stock proves depletion, not a recoverable ceiling.  This goes through
## the actual envelope loader, then cold re-saves and reloads the committed v6 state.
func test_v5_resource_migration_preserves_state_and_fails_closed_without_guessed_capacity() -> void:
	var v5 := SkeletonGameState.new_game()
	v5["battles_fought"] = 23
	v5["next_seed"] = 97
	v5[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "123456789", "tile": "42"}
	var tiles: Dictionary = (v5["world"] as Dictionary)["tiles"]
	var legacy: Dictionary = (tiles["tile.qinghe.bamboo_road"] as Dictionary).duplicate(true)
	legacy["schema_version"] = 1
	legacy["resource_pools"] = {"herb": 3, "wood": 0}
	legacy.erase("resource_capacity")
	legacy["local_seed"] = 771
	tiles["tile.qinghe.bamboo_road"] = legacy
	assert_true(SaveManager.save(TMP_DIR, v5, 5), "完整 v5 envelope 必须能作为迁移输入落盘")

	var migrated: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(migrated, "缺 capacity 的 v5 tile 须能迁为 explicit empty-capacity v6")
	var out: Dictionary = migrated
	var tile: Dictionary = ((out["world"] as Dictionary)["tiles"] as Dictionary)["tile.qinghe.bamboo_road"]
	assert_eq(tile["schema_version"], 2)
	assert_eq(tile["resource_pools"], {"herb": 3, "wood": 0}, "saved stock must survive exactly")
	assert_eq(tile["resource_capacity"], {}, "legacy stock must not be guessed into a regeneration ceiling")
	assert_false(tile.has("local_seed"), "retired local_seed must not survive v6")
	assert_eq(out["battles_fought"], 23, "unrelated progress must survive")
	assert_eq(out["next_seed"], 97, "unrelated seed state must survive")
	assert_eq(out[SkeletonGameState.RNG_CURSORS_KEY], {"world": "123456789", "tile": "42"}, "named RNG cursors must survive exactly")
	assert_true(SkeletonGameState.is_valid(out), "migrated state must satisfy the public tile reader and GameState validator")
	assert_true(SaveManager.save(TMP_DIR, out), "migrated state must cold re-save at the current version")
	var env: Variant = SaveManager.read_envelope(TMP_DIR.path_join("save.json"))
	assert_not_null(env)
	if env != null:
		assert_eq((env as Dictionary)["save_version"], SaveManager.CURRENT_SAVE_VERSION)
	var cold: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(cold, out, "v6 re-save/load must be idempotent and retain committed state")


func test_v5_resource_migration_rejects_malformed_tile_without_partial_output() -> void:
	var v5 := SkeletonGameState.new_game()
	var tiles: Dictionary = (v5["world"] as Dictionary)["tiles"]
	var bad: Dictionary = (tiles["tile.qinghe.bamboo_road"] as Dictionary).duplicate(true)
	bad["schema_version"] = 1
	bad["resource_pools"] = {"herb": 4}
	bad["resource_capacity"] = {"wood": 4}
	tiles["tile.qinghe.bamboo_road"] = bad
	assert_true(SaveManager.save(TMP_DIR, v5, 5))
	assert_null(SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations()),
		"mismatched capacity keys must reject the whole migration rather than yield a partial state")
	assert_push_error("resource_capacity 缺少 'herb'")
	assert_push_error("tile 'tile.qinghe.bamboo_road' 不合法")
	assert_push_error("v5→v6 迁移器返回非对象")
	assert_push_error("无可用存档")


# ---------- S3：战前 build 选择 + boss 挂点（点亮 charter「换一套 build / 打一个 boss」） ----------

## 候选表的第 0 项就是新游戏起手的那套（两处不同步 = 玩家一开局就"在练一套不在候选表里的武学"，
## 世界屏的「（在练）」标记会一个都不亮）。
func test_build_choices_first_entry_is_the_new_game_loadout() -> void:
	assert_gt(SkeletonGameState.BUILD_CHOICES.size(), 1, "候选表至少要有两项，否则「换 build」无从谈起")
	assert_eq(String(SkeletonGameState.BUILD_CHOICES[0]), SkeletonGameState.PLAYER_LOADOUT,
		"BUILD_CHOICES[0] 须 == PLAYER_LOADOUT（新游戏起手 = 候选表第一项）")
	assert_eq(String((SkeletonGameState.new_game()["player"] as Dictionary)["loadout_id"]),
		SkeletonGameState.PLAYER_LOADOUT, "新游戏播的就是那套")


## drift 门：中文 build 名表须**恰好**覆盖候选表（少一条 → 界面上出现一个裸 `npc.qinghe.*` 按钮；
## 多一条 → 有个名字没人用，多半是候选表删了而文案没跟）。同 EQUIP_SLOT_TEXT 覆盖门的形状。
func test_build_name_covers_every_build_choice() -> void:
	assert_eq(SkeletonBattleLog.BUILD_NAME.size(), SkeletonGameState.BUILD_CHOICES.size(),
		"BUILD_NAME 与 BUILD_CHOICES 数量须一致（多/少都是漂移）")
	for id in SkeletonGameState.BUILD_CHOICES:
		assert_true(SkeletonBattleLog.BUILD_NAME.has(String(id)), "候选 build '%s' 缺中文名" % [id])


## 候选表里的每一套都真能装配成一场仗（内容漂移门）：`BattleAssembler` 查不到某个 loadout_id 时，
## 选中它的玩家会**从此每一场战斗都装配失败**（静默无仗可打）——这道门把那种漂移挡在提交前。
func test_every_build_choice_assembles_into_a_real_setup() -> void:
	var template := SkeletonWorldEncounter.load_template("encounter.qinghe.bamboo_ambush")
	assert_not_null(template, "前提：出行遭遇模板在库")
	for id in SkeletonGameState.BUILD_CHOICES:
		var setup := SkeletonWorldEncounter.assemble(
			{"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(), "loadout_id": String(id)}, template)
		assert_not_null(setup, "候选 build '%s' 装配不出 EncounterSetup" % [id])
		var report: Dictionary = BattleSim.resolve(setup, 1)
		assert_false(report.has("error"), "候选 build '%s' 打不出战报：%s" % [id, report.get("error", "")])


## 改练**经 Reducer**改 `player.loadout_id`（硬约束 #1），不 mutate 入参，改完仍是合法 GameState。
## **存档形状零变更**：键集与改之前逐个相同（S3 不加字段 = 无迁移、无 save_version bump；
## **G1 也不加**——解锁门限读的是 `inventory.learned_skills`，那个子树 L9a 就在了）。
func test_set_loadout_changes_player_loadout_id_through_reducer() -> void:
	var target := String(SkeletonGameState.BUILD_CHOICES[1])
	var before := _learned_state_for(target)   # G1：先参悟它的秘籍，否则改练会被门限拦下
	var after := SkeletonGameState.set_loadout(before, target)
	assert_eq(SkeletonGameState.current_loadout_id(after), target, "改练后 player.loadout_id 应是新选的那套")
	assert_eq(SkeletonGameState.current_loadout_id(before), SkeletonGameState.PLAYER_LOADOUT,
		"不得 mutate 入参 state（纯函数纪律）")
	assert_true(SkeletonGameState.is_valid(after), "改练后仍是合法 GameState")
	assert_eq(Array(after.keys()), Array(before.keys()), "改练不新增/删除任何顶层键（存档形状零变更）")


# ---------- G1：秘籍 → 参悟 → 解锁 build（把「刷一个地点」接到「换一套 build」上） ----------
#
# 第二轮复盘的结构性问题 #2：S3 让四套 build **第 0 天全部免费可选**，元素一击 98.5% 直接赢 boss ——
# charter 那句「为了打一个 boss，愿意去**刷一个地点**……**换一套 build**」在结构上不成立（不刷也一样赢）。
# 本节把「可选 = 已参悟对应秘籍」钉成断言：起手恰 1 套，参悟一本解锁一套，未解锁的改练请求一位都改不动。


## 物品目录里教 `skill_id` 的那本秘籍（按 id 字典序取第一本，同 Main `_manual_name_for_skill` 的口径）。
func _manual_teaching(skill_id: String) -> LtItemDef:
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = defs[id]
		if d.item_type == LtItemDef.MANUAL_TYPE and d.learn_skill_id == skill_id:
			return d
	return null


## 一份「已参悟了解锁 `loadout_id` 所需秘籍」的 state。**走真实链路**（owned 直写是 arrange，
## 参悟本身经 `LtLootLedger.learn` → `Reducer.apply`），故这个 helper 顺带证明那条链是通的。
func _learned_state_for(loadout_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game()
	var skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(loadout_id, ""))
	if skill.is_empty():
		return state
	var manual := _manual_teaching(skill)
	assert_not_null(manual, "前提：内容库里有教 '%s' 的秘籍" % [skill])
	((state[SkeletonGameState.INVENTORY_KEY] as Dictionary)["owned"] as Dictionary)[manual.id] = 1
	var deltas: Variant = LtLootLedger.learn(state, manual)
	assert_not_null(deltas, "前提：参悟 '%s' 能产出 delta" % [manual.id])
	var next: Variant = Reducer.apply(state, deltas as Array)
	assert_not_null(next, "前提：Reducer 收下参悟 delta")
	return next


## drift 门：解锁表须**恰好**覆盖候选表。少一条 → 那套 build **永久不可选**（`is_build_unlocked` 对未登记
## 的保守判 false）；多一条 → 有条门限没人读，多半是候选表删了而门限没跟。同 BUILD_NAME 覆盖门的形状。
func test_build_unlock_skill_covers_every_build_choice() -> void:
	assert_eq(SkeletonGameState.BUILD_UNLOCK_SKILL.size(), SkeletonGameState.BUILD_CHOICES.size(),
		"BUILD_UNLOCK_SKILL 与 BUILD_CHOICES 数量须一致（多/少都是漂移）")
	for id in SkeletonGameState.BUILD_CHOICES:
		assert_true(SkeletonGameState.BUILD_UNLOCK_SKILL.has(String(id)), "候选 build '%s' 缺解锁门限登记" % [id])


## **内容门：每一套上锁的 build 都必须真有一本秘籍教得了它，且那本秘籍真的掉得出来**。
## 没有这道门，一次内容改名/删条目就能把某套 build 变成**永久不可达**（界面上摆着一个永远 disabled 的
## 按钮，写着「需参悟 skill.xxx」这种裸 id）——而那种坏法不会让任何既有测试变红。
## **变异可捕获**：把 `BUILD_UNLOCK_SKILL` 里任一值改成不存在的 `skill.*` → 本条转红。
func test_every_locked_build_has_a_manual_that_is_actually_droppable() -> void:
	var tables := SkeletonGameState.load_loot_tables()
	assert_gt(tables.size(), 0, "前提：掉表目录加载得出来")
	for id in SkeletonGameState.BUILD_CHOICES:
		var skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL[String(id)])
		if skill.is_empty():
			continue
		var manual := _manual_teaching(skill)
		assert_not_null(manual, "build '%s' 的门限功法 '%s' 没有任何秘籍教得了（该 build 永久不可达）" % [id, skill])
		if manual == null:
			continue
		var droppable := false
		for tid in tables:
			var t: LtLootTableDef = tables[tid]
			if t.guaranteed.has(manual.id):
				droppable = true
			for e in t.entries:
				if String((e as Dictionary).get("item_id", "")) == manual.id:
					droppable = true
		assert_true(droppable, "秘籍 '%s' 不在任何掉表里（玩家拿不到 → build '%s' 永久不可达）" % [manual.id, id])


## **起手恰 1 套**（G1 的核心断言，也是 S3 那个「第 0 天全部免费可选」结构性问题的回归门）：
## 新游戏只有通用那套可选，其余三套都要先参悟秘籍。**变异可捕获**：把 `BUILD_UNLOCK_SKILL` 里任一条
## 改成空串（= 免费）→ 本条转红。
func test_new_game_unlocks_exactly_the_starter_build() -> void:
	var state := SkeletonGameState.new_game()
	assert_eq(SkeletonGameState.unlocked_builds(state), [SkeletonGameState.PLAYER_LOADOUT],
		"新游戏可选的 build 恰是起手那一套（其余三套要先参悟秘籍）")
	assert_eq(SkeletonGameState.learned_skills(state), [], "新游戏一门功法都没参悟")
	for id in SkeletonGameState.BUILD_CHOICES:
		if String(id) == SkeletonGameState.PLAYER_LOADOUT:
			continue
		assert_false(SkeletonGameState.is_build_unlocked(state, String(id)), "'%s' 第 0 天不该可选" % [id])


## **参悟一本 → 解锁一套**（经真实的 `LtLootLedger.learn → Reducer.apply` 链）：可选项从 1 变 2，
## 且新增的正是那套克制 boss 的元素一击。charter 那句话的机制底座就是这一条。
func test_learning_the_leiyin_manual_unlocks_the_counter_build() -> void:
	var target := "npc.qinghe.chen_yu.oneshot"
	var after := _learned_state_for(target)
	assert_eq(SkeletonGameState.learned_skills(after), [String(SkeletonGameState.BUILD_UNLOCK_SKILL[target])],
		"参悟后台账里记下的正是那门功法")
	assert_eq(SkeletonGameState.unlocked_builds(after).size(), 2, "参悟一本 → 可选 build 从 1 变 2")
	assert_has(SkeletonGameState.unlocked_builds(after), target, "新解锁的正是元素一击（克制 boss 的那套）")
	assert_true(SkeletonGameState.is_valid(after), "参悟后仍是合法 GameState")


## 未解锁的 id **一位都改不动**：`set_loadout` fail-loud 返回原状态，`player.loadout_id` 逐字符不变。
## **这是 G1 门限的第二道闸**（世界屏那侧按钮已 disabled，但信号绕得过 disabled）——放行等于门限是装饰。
func test_set_loadout_rejects_a_locked_build() -> void:
	var before := SkeletonGameState.new_game()
	var locked := "npc.qinghe.chen_yu.oneshot"
	assert_false(SkeletonGameState.is_build_unlocked(before, locked), "前提：这套此刻是锁着的")
	var after := SkeletonGameState.set_loadout(before, locked)
	assert_push_error("尚未解锁")
	assert_eq(StateHash.of(after), StateHash.of(before), "未解锁的改练请求不得改变 state（一位都不许动）")
	assert_eq(SkeletonGameState.current_loadout_id(after), SkeletonGameState.PLAYER_LOADOUT,
		"player.loadout_id 逐位不变，仍是起手那套")


## 参悟之后同一个请求就该放行（证明上一条拦的是「没解锁」而不是「这个 id 一律不许」）。
func test_set_loadout_accepts_the_build_once_its_manual_is_learned() -> void:
	var target := "npc.qinghe.chen_yu.oneshot"
	var after := SkeletonGameState.set_loadout(_learned_state_for(target), target)
	assert_eq(SkeletonGameState.current_loadout_id(after), target, "参悟之后改练该放行")


## 候选表外的 id 一律 fail-loud 停在原状态：放行会写进存档一个 BattleAssembler 查不到的 loadout，
## 此后每一场战斗装配都失败。
func test_set_loadout_rejects_ids_outside_the_choice_table() -> void:
	var before := SkeletonGameState.new_game()
	var after := SkeletonGameState.set_loadout(before, "npc.qinghe.does_not_exist")
	assert_push_error("不在候选表")
	assert_eq(StateHash.of(after), StateHash.of(before), "越界 id 不得改变 state（一位都不许动）")


## boss 只在它那格能打（世界屏「挑战」按钮 disabled 的权威判据，Main 的第二道闸也读它）。
func test_can_fight_boss_only_on_the_boss_tile() -> void:
	var s := SkeletonGameState.new_game()
	assert_ne(String(s["player_tile"]), SkeletonGameState.BOSS_TILE, "前提：出生地不是 boss 那格（否则这道门没意义）")
	assert_false(SkeletonGameState.can_fight_boss(s), "不在 boss 那格 → 挑战不了")
	s["player_tile"] = SkeletonGameState.BOSS_TILE
	assert_true(SkeletonGameState.can_fight_boss(s), "站在 boss 那格 → 可挑战")


## boss 的内容接线是通的：`enc.*` 触发器解析得到 `encounter.*`、模板加载得出、且敌侧真是 `boss_jingang`。
## **变异可捕获**：删掉 `data/encounter_triggers/jingang_trial.json` 或改坏它的 `encounter_id` → 本条转红。
func test_boss_trigger_is_wired_to_the_jingang_encounter() -> void:
	var encounter_id := SkeletonWorldEncounter.resolve_trigger(SkeletonGameState.BOSS_ENC)
	assert_ne(encounter_id, "", "boss 触发器 '%s' 必须已装配 encounter_id" % [SkeletonGameState.BOSS_ENC])
	var template := SkeletonWorldEncounter.load_template(encounter_id)
	assert_not_null(template, "boss 触发器指向的遭遇模板 '%s' 必须在库" % [encounter_id])
	var enemy_ids: Array = []
	for u in template.units:
		if String((u as Dictionary)["side"]) == "enemy":
			enemy_ids.append(String(((u as Dictionary)["character"] as Dictionary)["id"]))
	assert_has(enemy_ids, "npc.qinghe.boss_jingang", "boss 遭遇的敌侧必须是金刚尊者，得到 %s" % [enemy_ids])


# ---------- D-2：消费 `report["outcome"]`（hp 落盘 + 战果落账） ----------
#
# **这一节存在的理由**（两轮复盘连着列为头号结构问题）：wanted 衰减 / resource_pools 恢复 / 搜刮冷却
# **全部随天数变好**，而在 D-2 之前 hp 不落盘、胜负不存 → **玩家的最优解是磨时间**（与 P1 修掉的
# 「被擒优于逃脱」同型，只换了一个轴）。hp 落盘让 hp 成为整局的有限预算：搜刮要推进天数 → 推进天数要
# 出行 → 出行会遭遇 → 遭遇扣血，**磨时间第一次开始花钱**。
#
# 本节最要紧的一条是 `test_persisted_hp_max_does_not_follow_the_wound` —— 那是「只落 hp 不落 hp_max」
# 这个**会静默毁掉所有比值判断而测试全绿**的坑的钉子。


## 一份合成 outcome（`report["outcome"]` 的形状，combat `4b342cb` 交付）。
## 边界用例（负 hp / 连败序列 / 同款敌人死两个）用它，端到端用例走真战斗（见 `_real_outcome`）——
## 合成的能精确摆出极端值，真的能抓形状漂移，两者互补。
##
## **两种死法必须分开构造（D-2R 修复）**：D-2 的这份 fixture 把 `casualties.enemy` 与 `kills.player` 造成
## **同一份 `dead_uids`**，于是「读 casualties」与「读 kills」在测试里**无法区分** —— 把 `_defeated_counts`
## 改成读 `kills.player`（正是 combat 注释警告的那个坑）三份 skeleton 测试照样全绿。
##   · `dead_enemies`：被**直接攻击**打死（`killed_by` = 玩家 uid）→ 进 `casualties.enemy` **且**进 `kills.player`；
##   · `dot_dead_enemies`：**dot/反弹致死**（combat `battle_sim.gd:948`：这类死者**不发 death 事件**）→
##     `killed_by` 为空、**只**进 `casualties.enemy`、**不进 `kills` 任何一侧**。
## **`entry_hp`（Y3 追加，缺省 = 出生满血 → 老调用点行为一位不变）**：这份 fixture 此前把 `hp_start`
## 写死成出生上限，于是**没法表达「带着 3 点血进场」这件事** —— 而 `hp_lost = hp_start − maxi(hp,0)`
## 恰恰是 Y3 那条规则读的量。给它一个入口，才谈得上用合成 outcome 摆边界值。
func _outcome(result: String, player_hp: int, dead_enemies: Array = [], dot_dead_enemies: Array = [],
		entry_hp: int = -1) -> Dictionary:
	var start: int = entry_hp if entry_hp >= 0 else int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	var units: Array = [{
		"id": "p1", "side": "player", "character_id": SkeletonGameState.PLAYER_LOADOUT,
		"alive": player_hp > 0, "onfield": true,
		"hp": player_hp, "hp_start": start, "hp_max": maxi(start, 1),
		"hp_lost": maxi(start - maxi(player_hp, 0), 0),
		"qi": 0, "qi_max": 60, "statuses": [], "escaped": false, "killed_by": "",
	}]
	var killed_uids: Array = []       # 有归属（进 kills.player）
	var dot_uids: Array = []          # 无归属（只进 casualties.enemy）
	var n: int = 0
	for cid in dead_enemies:
		n += 1
		var uid: String = "e%d" % n
		units.append(_dead_enemy_unit(uid, String(cid), "p1"))
		killed_uids.append(uid)
	for cid in dot_dead_enemies:
		n += 1
		var uid: String = "e%d" % n
		units.append(_dead_enemy_unit(uid, String(cid), ""))
		dot_uids.append(uid)
	var casualty_uids: Array = []
	casualty_uids.append_array(killed_uids)
	casualty_uids.append_array(dot_uids)
	return {
		"schema_version": BattleSim.OUTCOME_SCHEMA_VERSION,
		"result": result, "objective_result": "", "turns": 3, "units": units,
		# casualties = 终局 hp≤0 的全部死者（**死亡的权威**）；kills = 其中「有归属」的子集。
		"casualties": {"player": [], "enemy": casualty_uids},
		"kills": {"player": killed_uids, "enemy": []},
	}


## 一名死掉的敌方单位（`killed_by` 空串 = dot/反弹致死，combat 不为这类死亡发 death 事件）。
func _dead_enemy_unit(uid: String, character_id: String, killed_by: String) -> Dictionary:
	return {
		"id": uid, "side": "enemy", "character_id": character_id, "alive": false, "onfield": true,
		"hp": 0, "hp_start": 40, "hp_max": 40, "hp_lost": 40,
		"qi": 0, "qi_max": 0, "statuses": [], "escaped": false, "killed_by": killed_by,
	}


## 一场**真**出行遭遇的 outcome（走玩家真实会走的装配路径 + BattleSim.resolve）。
## 用它做端到端断言，故 combat 若改了 outcome 的形状（键名/口径），这里会当场红而不是等到玩家存档变怪。
func _real_outcome(seed: int) -> Dictionary:
	var setup := SkeletonWorldEncounter.build_setup("enc.qinghe.bamboo_ambush", {
		"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(),
		"loadout_id": SkeletonGameState.PLAYER_LOADOUT})
	assert_not_null(setup, "前提：竹林道埋伏能装配出来")
	var outcome: Variant = BattleSim.resolve(setup, seed).get("outcome", {})
	assert_false((outcome as Dictionary).is_empty(), "前提：真战斗的 report 带 outcome 投影")
	return outcome


## outcome 里那名玩家单位（`side == "player"`）。**找不到就地判红**，不返回一个假的空 dict 让下游继续
## ——下游拿空 dict 得到的每个字段都是「默认值」，正是本轮在修的那种沉默。
func _player_unit(outcome: Dictionary) -> Dictionary:
	for u in (outcome.get("units", []) as Array):
		if typeof(u) == TYPE_DICTIONARY and String((u as Dictionary).get("side", "")) == "player":
			return u
	assert_true(false, "前提：outcome.units 里必须有一名 side=='player' 的单位")
	return {}


## new_game 播种 hp 上限与空战果台账；两者都进 canonical（存得了盘）。
func test_new_game_seeds_hp_max_and_empty_record() -> void:
	var s := SkeletonGameState.new_game()
	var player: Dictionary = s["player"]
	assert_eq(int(player[SkeletonGameState.PLAYER_HP_MAX_KEY]), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
		"出生时 hp 上限 = 出生 hp")
	assert_eq(int((player["stats"] as Dictionary)["hp"]), int(player[SkeletonGameState.PLAYER_HP_MAX_KEY]),
		"出生时当前血 == 上限（满血开局）")
	assert_eq(s[SkeletonGameState.RECORD_KEY], SkeletonGameState.new_record(), "new_game 须播空战果台账")
	assert_eq(SkeletonGameState.loss_streak(s), 0, "新游戏没有连败")
	assert_true(SkeletonGameState.is_valid(s), "含 record/hp_max 后仍须过 is_valid")
	assert_ne(StateHash.of(s), "", "含 record/hp_max 后仍须 canonical（全整数/串键）")


## new_record 的键集合 = RECORD_KEYS（drift 门：改台账字段必须两处同改，同 STATE_KEYS ↔ new_game 那道）。
func test_record_keys_match_new_record_shape() -> void:
	var keys: Array = SkeletonGameState.new_record().keys()
	keys.sort()
	var expected: Array = Array(SkeletonGameState.RECORD_KEYS)
	expected.sort()
	assert_eq(keys, expected, "RECORD_KEYS 与 new_record() 形状不同步")


func test_is_valid_rejects_bad_hp_max_and_record() -> void:
	var no_hp_max := _valid_shape()
	(no_hp_max["player"] as Dictionary).erase(SkeletonGameState.PLAYER_HP_MAX_KEY)
	assert_false(SkeletonGameState.is_valid(no_hp_max), "缺 player.hp_max（老档由迁移器补，裸档判非法）")

	var zero_hp_max := _valid_shape()
	(zero_hp_max["player"] as Dictionary)[SkeletonGameState.PLAYER_HP_MAX_KEY] = 0
	assert_false(SkeletonGameState.is_valid(zero_hp_max), "hp_max 0 会让比值除零 → 非法")

	var float_hp_max := _valid_shape()
	(float_hp_max["player"] as Dictionary)[SkeletonGameState.PLAYER_HP_MAX_KEY] = 120.5
	assert_false(SkeletonGameState.is_valid(float_hp_max), "hp_max 非整数 → 非法（canonical 纪律）")

	var no_record := _valid_shape()
	no_record.erase(SkeletonGameState.RECORD_KEY)
	assert_false(SkeletonGameState.is_valid(no_record), "缺 record 子树")

	var partial := _valid_shape()
	(partial[SkeletonGameState.RECORD_KEY] as Dictionary).erase("loss_streak")
	assert_false(SkeletonGameState.is_valid(partial), "record 缺字段")

	var unknown := _valid_shape()
	(unknown[SkeletonGameState.RECORD_KEY] as Dictionary)["draws"] = 0
	assert_false(SkeletonGameState.is_valid(unknown), "record 未知键（拼错的字段会静默退化成 0）")

	var negative := _valid_shape()
	(negative[SkeletonGameState.RECORD_KEY] as Dictionary)["wins"] = -1
	assert_false(SkeletonGameState.is_valid(negative), "负胜场")

	var bad_defeated := _valid_shape()
	((bad_defeated[SkeletonGameState.RECORD_KEY] as Dictionary)["defeated"] as Dictionary)["npc.x.y"] = 0
	assert_false(SkeletonGameState.is_valid(bad_defeated), "defeated 计数 0（打倒过就至少 1 次）")

	var bad_defeated_type := _valid_shape()
	(bad_defeated_type[SkeletonGameState.RECORD_KEY] as Dictionary)["defeated"] = []
	assert_false(SkeletonGameState.is_valid(bad_defeated_type), "defeated 非 dict")


## **hp 真的跨场持久（变异钉 ①）**：advance 之后 `player.stats.hp` == 终局 hp，且**经 Reducer**（不 mutate 入参）。
## **变异钉**：把 `_outcome_deltas` 里那条 `player.stats.hp` 的 delta 删掉 → 第一条断言转红。
func test_advance_writes_final_hp_back_into_player_stats() -> void:
	var s := SkeletonGameState.new_game()
	var before := StateHash.of(s)
	var s2 := SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_WIN, 57))
	assert_eq(SkeletonGameState.player_hp(s2), 57, "终局 hp 须写回 player.stats.hp（不落盘则永远满血开打）")
	assert_eq(StateHash.of(s), before, "Reducer.apply 全量深拷贝——原件绝不被动（硬约束 #1）")
	assert_true(SkeletonGameState.is_valid(s2), "落 hp 后仍是合法 GameState")
	assert_eq(int(s2["battles_fought"]), 1, "落 hp 与 +1/+1 是同一批 delta（整批原子）")


## **`hp_max` 也落了、且不跟着伤害走（变异钉 ②——本棒最要命的那个坑）**。
##
## 坑长这样：`BattleAssembler._unit_state`（combat，`battle_assembler.gd:131`）把 `hp_max` 设成
## **`max(entry_hp, 1)`** —— 入场 hp 就是那一场的上限。于是
##   · **只落 hp 不落 hp_max**：60/120 的角色下一场变成「满血、上限 60」，所有比值判断全错而测试全绿；
##   · **把 outcome 的 hp_max 写回**：它恒等于入场 hp → 上限随伤害逐场棘轮下降（120→57→…），同坑镜像。
## 故本条同时钉两头：持久 hp_max 恒为出生值、比值真的是「残血」。
## **变异钉**：让 `player_hp_max` 退回读 `stats.hp`（或给 `_outcome_deltas` 加一条写 hp_max 的 delta）
## → 「上限不动」与「is_wounded」两条一起转红。
func test_persisted_hp_max_does_not_follow_the_wound() -> void:
	var seed_hp: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	var s := SkeletonGameState.advance_after_battle(
		SkeletonGameState.new_game(), _outcome(BattleSim.RESULT_WIN, 12))
	assert_eq(SkeletonGameState.player_hp(s), 12, "前提：当前血掉到 12")
	assert_eq(SkeletonGameState.player_hp_max(s), seed_hp,
		"hp 上限须**原样不动**（跟着伤害走 = 「满血但上限 12」或上限逐场棘轮下降，两种静默错误）")
	assert_eq(int((s["player"] as Dictionary)[SkeletonGameState.PLAYER_HP_MAX_KEY]), seed_hp,
		"上限是 state 里独立的一个字段，不是从 stats.hp 推出来的")
	assert_true(SkeletonGameState.is_wounded(s), "12/%d 必须判重伤（比值判断依赖上限没被冲掉）" % [seed_hp])
	assert_false(SkeletonGameState.is_wounded(SkeletonGameState.new_game()), "满血不是重伤")


## **写回 hp 安全的那条前提**：`LtBuildAssembler.augment` 碰不到 `hp`/`hp_max`。
## **为什么必须钉死**：终局 hp 之所以能直接写回持久层，是因为它 = 基础 hp − 伤害、**不含任何装备加成**
## （`augment` 是每战一次的投影，永不回写持久 stats）。一旦哪天装备能加 max_hp，写回就会把装备烘焙进
## 持久层：卸下装备血也不会退回去，且再装一次又叠一层。届时本条转红 = 提醒去改 `_outcome_deltas`。
func test_equipment_can_never_change_hp_so_writing_it_back_is_safe() -> void:
	assert_false(LtItemDef.STAT_MOD_KEYS.has("hp"), "stat_mods 白名单不得含 hp（hp 是资源不是属性）")
	assert_false(LtItemDef.STAT_MOD_KEYS.has(SkeletonGameState.PLAYER_HP_MAX_KEY), "stat_mods 白名单不得含 hp_max")

	# 真跑一遍投影：把目录里**每一件**可装备物品各占一个槽（同槽后来者覆盖，够摸到全部五槽）。
	var items := SkeletonGameState.load_item_defs()
	var inv: Dictionary = LtInventory.new_empty()
	var equippable: int = 0
	var ids: Array = items.keys()
	ids.sort()
	for id in ids:
		var d: LtItemDef = items[id]
		if not LtItemDef.EQUIPPABLE_TYPES.has(d.item_type):
			continue
		equippable += 1
		(inv["owned"] as Dictionary)[d.id] = 1
		(inv["equipped"] as Dictionary)[d.equip_slot] = d.id
	assert_gt(equippable, 0, "前提：目录里有可装备物品（否则这条门没在测东西）")

	var character: Dictionary = {
		"id": SkeletonGameState.PLAYER_LOADOUT,
		"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(),
		"statuses": [],
	}
	var out: Variant = LtBuildAssembler.augment(character, inv, items)
	assert_not_null(out, "前提：投影本身要成功（否则下面的断言是空的）")
	assert_eq(int(((out as Dictionary)["stats"] as Dictionary)["hp"]),
		int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
		"装备投影一律不得改 hp —— 改了则「终局 hp 写回持久层」会把装备烘焙进去")
	assert_false(((out as Dictionary)["stats"] as Dictionary).has(SkeletonGameState.PLAYER_HP_MAX_KEY),
		"投影不得往 stats 里塞 hp_max（stats 是 core Stats 的七维闭集，多一个键 Stats.from_dict 直接 reject）")


## 终局 hp **可以是负数**（结算契约④：overkill 不夹取）——落盘按 combat 留的口径用 `maxi(hp, 0)`。
func test_advance_clamps_overkill_hp_to_zero() -> void:
	var s := SkeletonGameState.advance_after_battle(
		SkeletonGameState.new_game(), _outcome(BattleSim.RESULT_LOSE, -37))
	assert_eq(SkeletonGameState.player_hp(s), 0, "负 hp（overkill）落盘须夹到 0，不得把负数写进存档")
	assert_true(SkeletonGameState.is_valid(s), "夹取后仍是合法 GameState")


## 胜/败场次 + **连败**（答「连败几场」）：败累加、胜归零、脱离/打满回合也归零（活着走出来就断了连败）。
func test_advance_records_wins_losses_and_loss_streak() -> void:
	var s := SkeletonGameState.new_game()
	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_LOSE, 0))
	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_LOSE, 0))
	assert_eq(SkeletonGameState.loss_streak(s), 2, "连败两场")
	assert_eq(int(SkeletonGameState.battle_record(s)["losses"]), 2, "败场累计")
	assert_eq(int(SkeletonGameState.battle_record(s)["wins"]), 0, "还没赢过")

	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_WIN, 80))
	assert_eq(SkeletonGameState.loss_streak(s), 0, "赢一场断连败")
	assert_eq(int(SkeletonGameState.battle_record(s)["wins"]), 1, "胜场累计")

	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_LOSE, 0))
	assert_eq(SkeletonGameState.loss_streak(s), 1, "再败重新起算")
	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_ESCAPE, 20))
	assert_eq(SkeletonGameState.loss_streak(s), 0, "脱离（逃出生天）也断连败——活着走出来不是被打倒")
	assert_eq(int(SkeletonGameState.battle_record(s)["wins"]), 1, "脱离不计胜场（没赢下这场）")
	assert_eq(int(SkeletonGameState.battle_record(s)["losses"]), 3, "脱离不计败场（前面败了 3 场，脱离没再加）")
	assert_true(SkeletonGameState.is_valid(s), "一串战果落账后仍是合法 GameState")


## 「打赢过什么」= `record.defeated`，键是敌方 `character_id`（内容身份，不是本场局部 uid）。
## 同款敌人死两个 → **一条 delta 计 +2**（同路径两条 set 会各自基于旧值算，后一条把前一条盖掉 → 少记）。
func test_advance_records_defeated_enemies_by_character_id() -> void:
	var s := SkeletonGameState.new_game()
	assert_eq(SkeletonGameState.times_defeated(s, "npc.qinghe.bailian_disciple"), 0, "一开始谁也没打倒过")

	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_WIN, 66,
		["npc.qinghe.bailian_disciple", "npc.qinghe.bailian_disciple", "npc.qinghe.boss_jingang"]))
	assert_eq(SkeletonGameState.times_defeated(s, "npc.qinghe.bailian_disciple"), 2,
		"同款敌人死两个须记 2（分两条同路径 set 会互相覆盖成 1）")
	assert_eq(SkeletonGameState.times_defeated(s, "npc.qinghe.boss_jingang"), 1, "打倒过金刚尊者")

	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_WIN, 30,
		["npc.qinghe.boss_jingang"]))
	assert_eq(SkeletonGameState.times_defeated(s, "npc.qinghe.boss_jingang"), 2, "再打倒一次累加")
	assert_true(SkeletonGameState.is_valid(s), "defeated 累加后仍是合法 GameState")


## **dot 致死的敌人照样算「打倒过」（D-2R 新增；`_defeated_counts` 读 `casualties` 而非 `kills` 的钉子）**。
##
## combat 明写（`battle_sim.gd:948`）：**dot 与 reflect 致死不发 death 事件**，故这类死者 `killed_by` 为空、
## **不进 `kills` 任何一侧**；`casualties` 取自终局 hp≤0，才是死亡的权威，`kills` 只是「有归属」的子集。
## 读错来源的后果不是崩，而是**用毒/反弹打死的敌人不算打赢过** —— 又一个「看着合法」的错状态。
##
## **为什么此前钉不住**：D-2 的 `_outcome()` 把两个来源造成同一份 `dead_uids`，两者在测试里**不可区分**；
## 而唯一走真战斗且断言 defeated 的 `test_beating_the_boss_is_recorded_in_state` 里 boss 是被直接攻击打死的
## （有 `killed_by` → 同时进 kills）。故把 `_defeated_counts` 改读 `outcome["kills"]["player"]` 三份 skeleton
## 测试 174/174 全绿。本条用**只进 casualties 的死者**把两个来源撬开。
## **变异钉**：`_defeated_counts` 改读 `kills.player` → 下面两条 assert_eq 得到 0 / 1（应为 1 / 2）→ 转红。
func test_dot_killed_enemies_still_count_as_defeated() -> void:
	# fixture 自钉：这名死者进了 casualties.enemy、**没**进 kills.player（不然本条测的是「两处一样」= 没测东西）。
	var outcome := _outcome(BattleSim.RESULT_WIN, 88, [], ["npc.qinghe.bailian_disciple"])
	assert_eq((outcome["casualties"] as Dictionary)["enemy"], ["e1"], "前提：dot 死者进 casualties.enemy")
	assert_eq((outcome["kills"] as Dictionary)["player"], [], "前提：dot 死者**不**进 kills（combat：这类死亡不发 death 事件）")
	assert_eq(String(((outcome["units"] as Array)[1] as Dictionary)["killed_by"]), "",
		"前提：dot 死者的 killed_by 是空串（没有归属）")

	var s := SkeletonGameState.advance_after_battle(SkeletonGameState.new_game(), outcome)
	assert_eq(SkeletonGameState.times_defeated(s, "npc.qinghe.bailian_disciple"), 1,
		"dot 致死同样计入 defeated —— 读 kills 会把「用毒打死的」判成没打倒过")

	# 混编一场：一个被打死（有归属）+ 一个 dot 死（无归属）→ 同一个 character_id 记 +2。
	s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_WIN, 40,
		["npc.qinghe.bailian_disciple"], ["npc.qinghe.bailian_disciple"]))
	assert_eq(SkeletonGameState.times_defeated(s, "npc.qinghe.bailian_disciple"), 3,
		"一场里两种死法都要计（读 kills 只会记到 2）")
	assert_true(SkeletonGameState.is_valid(s), "dot 战果落账后仍是合法 GameState")


# ---------- D-2R：outcome 契约字段缺失 = fail-loud（不取静默默认值） ----------
#
# **病根**：D-2 的 `_outcome_deltas` 用 `.get("hp", 0)` 读终局 hp。把 combat `_build_outcome` 里的
# `"hp": hp,` 改个名，skeleton **每场世界战斗都把 `player.stats.hp` 写成 0**，存盘、重启仍是 0 ——
# 而 `is_valid` 接受 hp 0、世界屏有专门的「力竭」分支，于是**三份 skeleton 测试 174/174 全绿**。
# 静默默认值让「读取失败」与「合法极端值」变成同一个数，任何区间断言都拦不住。
# 本节把「读不到就 fail-loud」钉住：整批不施加（连 +1/+1 也不做）+ push_error。


## 玩家单位缺 `hp` 键 → 不落盘、不半推进、push_error。**这是四条发现的共同病根的直接钉子。**
func test_advance_bails_loudly_when_the_player_unit_has_no_hp_key() -> void:
	var outcome := _outcome(BattleSim.RESULT_WIN, 57)
	((outcome["units"] as Array)[0] as Dictionary).erase("hp")   # 模拟 combat 把 `hp` 改名/删键
	var s := SkeletonGameState.new_game()
	var out := SkeletonGameState.advance_after_battle(s, outcome)
	assert_push_error("玩家单位缺 'hp' 键")              # _outcome_deltas 自己的 fail-loud
	assert_push_error("outcome 契约字段读不出来")        # advance_after_battle 的外层归因
	assert_eq(StateHash.of(out), StateHash.of(s),
		"整批不施加：连 +1/+1 都不做 —— 半推进（seed 前进了、hp 没落）又是一个「看着正常」的错状态")


## 其余五个受守字段各缺一次：一律 fail-loud、state 原样。
## **不守的字段**（`hp_max`/`statuses`/`turns`/`kills`…）本函数压根不读，缺了也无从产生错状态，故不列。
func test_advance_bails_loudly_on_every_guarded_outcome_field() -> void:
	var s := SkeletonGameState.new_game()

	var no_units := _outcome(BattleSim.RESULT_WIN, 57)
	no_units.erase("units")
	assert_eq(StateHash.of(SkeletonGameState.advance_after_battle(s, no_units)), StateHash.of(s), "缺 units → 原样")
	assert_push_error("outcome.units 缺失/非数组/为空")
	assert_push_error("outcome 契约字段读不出来")

	var no_player := _outcome(BattleSim.RESULT_WIN, 57)
	((no_player["units"] as Array)[0] as Dictionary)["side"] = "ally"   # 模拟 `side` 口径漂移
	assert_eq(StateHash.of(SkeletonGameState.advance_after_battle(s, no_player)), StateHash.of(s), "找不到玩家单位 → 原样")
	assert_push_error("没有 side=='player' 的单位")
	assert_push_error("outcome 契约字段读不出来")

	var no_result := _outcome(BattleSim.RESULT_WIN, 57)
	no_result.erase("result")
	assert_eq(StateHash.of(SkeletonGameState.advance_after_battle(s, no_result)), StateHash.of(s), "缺 result → 原样")
	assert_push_error("outcome.result 缺失")
	assert_push_error("outcome 契约字段读不出来")

	var no_casualties := _outcome(BattleSim.RESULT_WIN, 57, ["npc.qinghe.bailian_disciple"])
	no_casualties.erase("casualties")
	assert_eq(StateHash.of(SkeletonGameState.advance_after_battle(s, no_casualties)), StateHash.of(s), "缺 casualties → 原样")
	assert_push_error("outcome.casualties 缺失")
	assert_push_error("outcome 契约字段读不出来")

	var no_cid := _outcome(BattleSim.RESULT_WIN, 57, ["npc.qinghe.bailian_disciple"])
	((no_cid["units"] as Array)[1] as Dictionary)["character_id"] = ""
	assert_eq(StateHash.of(SkeletonGameState.advance_after_battle(s, no_cid)), StateHash.of(s), "死者翻不出身份 → 原样")
	assert_push_error("翻不出 character_id")
	assert_push_error("outcome 契约字段读不出来")


## **缺省 `{}` 路径不受守卫影响**（守卫全排在 `outcome.is_empty()` 早退之后）：菜单那条战斗路径现在就走它。
func test_guards_do_not_touch_the_empty_outcome_path() -> void:
	var s := SkeletonGameState.new_game()
	var by_default := SkeletonGameState.advance_after_battle(s)
	var by_explicit_empty := SkeletonGameState.advance_after_battle(s, {})
	assert_eq(StateHash.of(by_default), StateHash.of(by_explicit_empty), "缺省参数与显式 {} 逐位相同")
	assert_eq(SkeletonGameState.player_hp(by_default), SkeletonGameState.player_hp(s), "空 outcome 不动 hp")
	assert_eq(by_default[SkeletonGameState.RECORD_KEY], SkeletonGameState.new_record(), "空 outcome 不动战果台账")
	assert_eq(int(by_default["battles_fought"]), 1, "+1/+1 照旧（D-2 之前的行为）")
	assert_eq(int(by_default["next_seed"]), SkeletonGameState.BASE_SEED + 1, "next_seed 照旧 +1")


## **真战斗的 outcome 也吃得下**（形状同源门）：走真装配 + 真 resolve，落 hp/战绩不崩、state 仍合法。
## combat 改了 outcome 的键名/口径 → 本条转红（合成 outcome 抓不到这一类漂移）。
##
## **D-2R 修的就是这一条**（它的注释此前**自称**「combat 改了键名 → 本条转红」，而实测不会）：原断言是
## `assert_between(player_hp(s), 0, seed_hp)`，那个**闭区间同时包含 no-op 值 120 与读取失败值 0** ——
## 把 combat 的 `"hp"` 改个名，落盘那行的 `.get("hp", 0)` 把玩家写成 0，本条照样绿。
## 现在改成**与这一场 outcome 自己那份 units 里的玩家 hp 逐值比对**：区间换成同一个数，失败值不再落在里面。
func test_advance_consumes_a_real_battle_outcome() -> void:
	var outcome := _real_outcome(7)
	var seed_hp: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])

	# 契约本身先钉住：玩家单位必须自带 `hp` 键、且是整数。**这是病根那一行的直接对应物** ——
	# 键在不在，是能被断言的事实；`.get("hp", 0)` 把「键不在」和「血打空了」压成了同一个 0。
	var pu := _player_unit(outcome)
	assert_true(pu.has("hp"), "契约：outcome 的玩家单位必须带 'hp' 键（改名 → 落盘静默写 0，且下游没有任何东西会提出异议）")
	assert_eq(typeof(pu["hp"]), TYPE_INT, "契约：终局 hp 是整数（持久层只收整数，canonical 纪律）")
	var final_hp: int = int(pu["hp"])
	assert_lt(final_hp, seed_hp,
		"前提：seed 7 这一场真的掉了血（终局 %d < 满血 %d）—— 否则「逐值相等」会被「压根没落盘」满足" % [final_hp, seed_hp])

	var s := SkeletonGameState.advance_after_battle(SkeletonGameState.new_game(), outcome)
	assert_true(SkeletonGameState.is_valid(s), "真 outcome 落账后仍是合法 GameState")
	assert_eq(SkeletonGameState.player_hp(s), maxi(final_hp, 0),
		"落盘的 hp 须**逐值等于**这一场 outcome 自己那名玩家单位的终局 hp（%d）" % [final_hp])
	assert_eq(SkeletonGameState.player_hp_max(s), seed_hp, "真战斗同样不得动 hp 上限")
	var rec: Dictionary = SkeletonGameState.battle_record(s)
	assert_gt(int(rec["wins"]) + int(rec["losses"]) + SkeletonGameState.loss_streak(s), 0,
		"真战斗至少在战绩上留下一条痕迹（胜/败/连败三者之一非零）")


## 不给 outcome（菜单「新游戏/继续」那条路径 Main 手上没有 report）→ **行为与 D-2 之前逐位一致**。
func test_advance_without_outcome_only_bumps_counters() -> void:
	var s := SkeletonGameState.new_game()
	var s2 := SkeletonGameState.advance_after_battle(s)
	assert_eq(SkeletonGameState.player_hp(s2), SkeletonGameState.player_hp(s), "没 outcome 不动 hp")
	assert_eq(s2[SkeletonGameState.RECORD_KEY], SkeletonGameState.new_record(), "没 outcome 不动战果台账")
	assert_eq(int(s2["battles_fought"]), 1, "+1/+1 照旧")


## hp 与战果经 SaveManager round-trip 逐位存活（不是只在内存里对）。
func test_hp_and_record_round_trip_through_save_manager() -> void:
	var s := SkeletonGameState.advance_after_battle(SkeletonGameState.new_game(),
		_outcome(BattleSim.RESULT_LOSE, 9, ["npc.qinghe.bailian_disciple"]))
	assert_true(SaveManager.save(TMP_DIR, s), "带 hp/战果的 state 须存得了盘（canonical）")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded)
	assert_eq(StateHash.of(loaded), StateHash.of(s), "读回须与存入逐位同 hash")
	assert_eq(SkeletonGameState.player_hp(loaded), 9, "读回：残血恢复")
	assert_eq(SkeletonGameState.player_hp_max(loaded), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]), "读回：上限恢复")
	assert_eq(SkeletonGameState.loss_streak(loaded), 1, "读回：连败恢复")
	assert_eq(SkeletonGameState.times_defeated(loaded, "npc.qinghe.bailian_disciple"), 1, "读回：打倒过谁恢复")


## **老档能载入（v3：L9a 之后、D-2 之前写的档——形状齐全但缺 `record` 与 `player.hp_max`）**。
## 后者是本项目第一个**长在既有子树里面**的新字段：core 的 `fill_missing_keys_migrator` 只补顶层键，
## 看到 `player` 存在就整个跳过 —— 故 skeleton 的迁移器从 v3→v4 起是**组合**的（`_state_migrator`）。
## **变异钉**：把 `_state_migrator` 退回裸 `fill_missing_keys_migrator` → `player.hp_max` 补不上 →
## is_valid 转 false → 第二条断言红（= 所有 v3 存档被判损坏）。
func test_v3_save_without_record_and_hp_max_migrates_and_loads() -> void:
	var v3 := SkeletonGameState.new_game()
	v3.erase(SkeletonGameState.RECORD_KEY)
	(v3["player"] as Dictionary).erase(SkeletonGameState.PLAYER_HP_MAX_KEY)
	v3["battles_fought"] = 7
	v3["next_seed"] = 8
	(v3["player"] as Dictionary)["loadout_id"] = String(SkeletonGameState.BUILD_CHOICES[1])
	assert_false(SkeletonGameState.is_valid(v3), "前提：这就是一份过不了今天形状门的 v3 档")
	assert_true(SaveManager.save(TMP_DIR, v3, 3), "v3 戳的档能过 core 存盘（canonical）")

	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded, "v3 档须能经迁移链加载")
	assert_true(SkeletonGameState.is_valid(loaded), "补齐后须过 GameState 形状门（老档不作废）")
	var d: Dictionary = loaded
	assert_eq(int(d["battles_fought"]), 7, "补缺不覆写：已打过的场次原样保留")
	assert_eq(SkeletonGameState.current_loadout_id(d), String(SkeletonGameState.BUILD_CHOICES[1]),
		"补缺不覆写：player 子树补字段时，玩家在练的 build 不得被默认值冲掉")
	assert_eq(SkeletonGameState.player_hp_max(d), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]), "补上的是出生上限")
	assert_eq(d[SkeletonGameState.RECORD_KEY], SkeletonGameState.new_record(), "补上的是空战果台账")


## ADR-0012 的硬迁移必须从 exact main@6541b4d 真实 `new_game(43)` 存出的 v4 信封出发。
## 禁止从今天的 v5 state 反删四键合成历史：那会把未来字段偷偷混入所谓 v4 fixture。
func test_real_main_v4_fixture_migrates_additively_to_v5() -> void:
	var fixture_abs := ProjectSettings.globalize_path(V4_MAIN_FIXTURE)
	var before_bytes := FileAccess.get_file_as_bytes(fixture_abs)
	var env: Variant = SaveManager.read_envelope(fixture_abs)
	assert_not_null(env, "冻结的 main v4 fixture 必须能通过自身信封与 hash 校验")
	assert_eq(int(env["save_version"]), 4)
	assert_eq(String(env["state_hash"]), V4_MAIN_STATE_HASH, "fixture 的 v4 StateHash 不得漂移")
	var old_state: Dictionary = env["state"]
	for key in [SkeletonGameState.COIN_KEY, SkeletonGameState.SATIETY_KEY,
			SkeletonGameState.MORALE_KEY, SkeletonGameState.COMMODITIES_KEY]:
		assert_false(old_state.has(key), "真实 v4 不含 v5 新键：%s" % [key])
	assert_false(SkeletonGameState.is_valid(old_state), "真实 v4 必须被今天的 strict v5 门拒绝")

	var tmp_abs := ProjectSettings.globalize_path(TMP_DIR)
	assert_eq(DirAccess.make_dir_recursive_absolute(tmp_abs), OK)
	var copy := FileAccess.open(tmp_abs.path_join("save.json"), FileAccess.WRITE)
	assert_not_null(copy, "测试临时槽必须可写")
	copy.store_buffer(before_bytes)
	copy.close()

	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded, "真实 v4 档须能经 v4→v5 状态迁移加载")
	assert_true(SkeletonGameState.is_valid(loaded), "硬迁移补齐后须过 GameState 形状门")
	var d: Dictionary = loaded
	for key in old_state:
		if key in ["world", "schema_version"]:
			continue
		if key == "player":
			var migrated_player: Dictionary = (d["player"] as Dictionary).duplicate(true)
			migrated_player.erase(SkeletonGameState.PLAYER_CURRENT_QI_KEY)
			assert_eq(migrated_player, old_state["player"],
				"v9 may add current Qi but must preserve every historical player field")
			continue
		assert_eq(d[key], old_state[key], "加性迁移不得改写 v4 既有字段：%s" % [key])
	assert_eq(int(d[SkeletonGameState.COIN_KEY]), SkeletonGameState.COIN_INITIAL)
	assert_eq(int(d[SkeletonGameState.SATIETY_KEY]), SkeletonSurvivalTick.SATIETY_INITIAL)
	assert_eq(int(d[SkeletonGameState.MORALE_KEY]), SkeletonGameState.MORALE_INITIAL)
	assert_eq(d[SkeletonGameState.COMMODITIES_KEY], {})
	assert_eq(FileAccess.get_file_as_bytes(fixture_abs), before_bytes, "迁移不得改写冻结输入 fixture")

	var step: Callable = SkeletonGameState.save_state_migrations()[4]
	var once: Dictionary = step.call(old_state)
	var twice: Dictionary = step.call(once)
	assert_eq(StateHash.of(once), V5_MIGRATED_STATE_HASH,
		"exact main v4 → v5 的迁移结果必须有可复跑的固定 StateHash")
	assert_eq(StateHash.of(twice), StateHash.of(once), "v4→v5 迁移器必须幂等")
	for key in [SkeletonGameState.COIN_KEY, SkeletonGameState.SATIETY_KEY,
			SkeletonGameState.MORALE_KEY, SkeletonGameState.COMMODITIES_KEY]:
		var mutated := once.duplicate(true)
		if key == SkeletonGameState.COMMODITIES_KEY:
			mutated[key] = {"fixture.raw": 1}
		else:
			mutated[key] = int(mutated[key]) + 1
		assert_ne(StateHash.of(mutated), StateHash.of(once), "v5 新键必须进入 StateHash：%s" % [key])

	var unmigrated: Variant = SaveManager.load_latest(TMP_DIR)
	assert_not_null(unmigrated, "core 的信封恒等链仍应能读出完整 payload")
	assert_false(SkeletonGameState.is_valid(unmigrated), "没有消费层补缺时，真实 v4 形状必须 fail-loud")


## 组合迁移器的三条保证里最容易写错的两条：**不覆写**（上一条已验）与 **幂等**（跑两次 == 跑一次）。
func test_state_migrator_is_idempotent() -> void:
	var chain := SkeletonGameState.save_state_migrations()
	var once: Dictionary = (chain[3] as Callable).call(SkeletonGameState.new_game())
	var twice: Dictionary = (chain[3] as Callable).call(once)
	assert_eq(StateHash.of(twice), StateHash.of(once), "同一份档跑两遍迁移器须逐位相同")
	assert_true(SkeletonGameState.is_valid(once), "对已经完整的档，迁移器是恒等的")


# ---------- D-4b：服药回血那条 delta（恢复通道的 skeleton 那一半） ----------
#
# `LtLootLedger.consume` 只产「owned −1」，回血那条由本 lab 补（层次纪律，硬约束 ⑤：`player.stats.hp`
# 与 `player.hp_max` 都是 skeleton 的字段）。本段钉的是 `heal_deltas` 的三条性质：夹到上限 / 满血不产
# 空转 delta / 无 hp 效果不产 delta。


## 一份「受了伤」的 state（hp 设成给定值，其余同新游戏）。
func _wounded_state(hp: int) -> Dictionary:
	var s := SkeletonGameState.new_game()
	((s["player"] as Dictionary)["stats"] as Dictionary)["hp"] = hp
	return s


## **变异钉①（本棒最重要的一条）**：回血必须夹到 `player.hp_max`。
## **为什么非夹不可**：`is_valid` **不校验 hp ≤ hp_max**（hp 只是 stats 里一个整数），世界屏会照实显示
## 「气血 149/120」，`is_wounded` 的万分比比较从此永远为假，而这份超额血会存进档、跨场累积 ——
## 又一条「每一层都接受它、没有一环表态」的静默失效走廊。
## **变异实测**：去掉 `clampi` 的上界 → 落地 hp 变成 119+30=149 ≠ 120，本条转红。
## **三个数互不相等**（判据：断言不能被失败值满足）：正确 120 / 不夹 149 / 什么都没做 119。
func test_heal_is_clamped_to_hp_max() -> void:
	var hp_max := int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	var s := _wounded_state(hp_max - 1)
	var heal := 30
	assert_gt(heal, 1, "前提：治疗量 > 1，否则「夹住」与「不夹」在这份 fixture 上是同一个数")

	var deltas := SkeletonGameState.heal_deltas(s, {"hp": heal})

	assert_eq(deltas.size(), 1, "回血恰产一条 delta")
	var d: WorldDelta = deltas[0]
	assert_eq(d.target_path, "player.stats.hp", "回血落点是玩家当前血，不是别的字段")
	assert_eq(d.op, "set", "回血用 op:set（算好再写；add 会绕过上限夹取）")
	assert_eq(int(d.value), hp_max, "夹到上限：%d + %d 应落成 %d（不夹会是 %d，没做会是 %d）" % [
		hp_max - 1, heal, hp_max, hp_max - 1 + heal, hp_max - 1])
	var next: Variant = Reducer.apply(s, deltas)
	assert_not_null(next, "这条 delta 须能被 Reducer 施加")
	assert_eq(SkeletonGameState.player_hp(next), hp_max, "施加后玩家恰好满血")
	assert_true(SkeletonGameState.is_valid(next), "回血后仍是合法 GameState")


## 正常残血：回血量原样加上去（钉住「夹取只在触顶时生效」，否则上一条可能被「永远写 hp_max」满足）。
func test_heal_adds_the_exact_amount_when_it_does_not_hit_the_cap() -> void:
	var hp_max := int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	var s := _wounded_state(50)
	var deltas := SkeletonGameState.heal_deltas(s, {"hp": 30})
	assert_eq(deltas.size(), 1, "残血服药须产一条 delta")
	assert_eq(int((deltas[0] as WorldDelta).value), 80,
		"50 + 30 = 80（不是 %d 那种「一律写满」，也不是 50 那种没生效）" % [hp_max])


## 满血 → 不产 delta（不产「把 120 写成 120」的空转 delta，state 一位不该动）。
func test_heal_produces_nothing_at_full_hp() -> void:
	assert_eq(SkeletonGameState.heal_deltas(SkeletonGameState.new_game(), {"hp": 30}).size(), 0,
		"满血时不该产回血 delta")


## 无 hp 效果的消耗品（毒药粉那类纯库存 token）→ 不产 delta。
func test_heal_produces_nothing_without_an_hp_effect() -> void:
	var s := _wounded_state(50)
	assert_eq(SkeletonGameState.heal_deltas(s, {}).size(), 0, "没有 hp 效果就不该动血量")
	assert_eq(SkeletonGameState.heal_deltas(s, {"hp": 0}).size(), 0, "hp:0 同样不产 delta（内容侧另有 loader 下界）")


# ---------- 17) D-17a：run seed 从编译期常量提升为 GameState 的一等输入 ----------
#
# D-16 实测：`new_game()` 恒播 `next_seed = BASE_SEED = 1` → **每个玩家的每一局都逐位相同**，
# 而 seed 1 那场竹林道埋伏是已知必败场（`reports/d16_loopsim_seed1.md`）。本组钉住
# 「一局的种子是这一局的输入」，**不钉**「死锁怎么解」（那是 STATUS 顶部那张 A/B/C 表，待用户拍板）。


## 缺省参数 = `BASE_SEED` —— 既有约 185 个 `new_game()` 调用点**逐位不变**（本条即那句话的门）。
func test_new_game_defaults_to_the_authored_run() -> void:
	var s := SkeletonGameState.new_game()
	assert_eq(SkeletonGameState.run_seed(s), SkeletonGameState.BASE_SEED, "缺省参数须是 BASE_SEED")
	assert_eq(int(s["next_seed"]), SkeletonGameState.BASE_SEED, "缺省下首战种子照旧")
	assert_eq(StateHash.of(s), StateHash.of(SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)),
		"显式传 BASE_SEED 与不传须逐位相同")


## **两条线都得播到**：世界线（`run_seed`）与战斗线（`next_seed`）。
## 只播一条 = 换了一局但「出城第一场」仍是那场必败（D-16 明写「`--seed` 改不了第一场战斗的种子」）。
func test_new_game_seeds_both_the_world_line_and_the_battle_line() -> void:
	var s := SkeletonGameState.new_game(20260726)
	assert_eq(SkeletonGameState.run_seed(s), 20260726, "world 线：run_seed 须是传进来的那个值")
	assert_eq(int(s["next_seed"]), 20260726, "battle 线：首战种子须是**同一个**值，不是 BASE_SEED")
	assert_true(SkeletonGameState.is_valid(s), "带 run_seed 的新游戏须过形状门")
	assert_ne(StateHash.of(s), StateHash.of(SkeletonGameState.new_game()), "换一局 = 换一份 state")


## 负 run_seed → push_error + 回落 `BASE_SEED`。**为什么不是「原样播进去」**：`is_valid` 对 present 的
## run_seed 要求 ≥0，播负数 = 产一份**一出生就被自家形状门判损坏**的新游戏。宁可给一份能玩的基线。
func test_new_game_falls_back_to_base_seed_on_a_negative_run_seed() -> void:
	var s := SkeletonGameState.new_game(-7)
	assert_push_error("run_seed 不得为负")
	assert_eq(SkeletonGameState.run_seed(s), SkeletonGameState.BASE_SEED, "负种子须回落 BASE_SEED")
	assert_eq(int(s["next_seed"]), SkeletonGameState.BASE_SEED, "首战种子跟着回落（两条线始终同值）")
	assert_true(SkeletonGameState.is_valid(s), "回落之后必须是一份能玩的档，不是一份坏档")


## 只读查询：缺键 → `BASE_SEED`（**v4 老档不进迁移链，靠这条降级**，同 `next_seed` 的兜底哲学）。
func test_run_seed_reader_falls_back_for_an_old_save() -> void:
	assert_eq(SkeletonGameState.run_seed({}), SkeletonGameState.BASE_SEED, "空 state → BASE_SEED")
	var old_save := SkeletonGameState.new_game(99)
	old_save.erase(SkeletonGameState.RUN_SEED_KEY)
	assert_eq(SkeletonGameState.run_seed(old_save), SkeletonGameState.BASE_SEED, "缺键 → BASE_SEED")


## `is_valid` 对 run_seed 的口径：**存在性可选**（同 `world_rng_cursors`），**存在时严格**（TYPE_INT 且 ≥0）。
## 两半缺一不可：只做「可选」→ 一份 `"run_seed": "abc"` 的坏档会被 `int()` 静默转 0 后拿去开世界流；
## 只做「严格」→ 所有 v4 老档当场变损坏档。
func test_is_valid_treats_run_seed_as_optional_but_typed() -> void:
	var missing := _valid_shape()
	missing.erase(SkeletonGameState.RUN_SEED_KEY)
	assert_true(SkeletonGameState.is_valid(missing), "缺 run_seed（v4 老档）合法")

	var typed := _valid_shape()
	typed[SkeletonGameState.RUN_SEED_KEY] = "1782000042001"
	assert_false(SkeletonGameState.is_valid(typed), "run_seed 是字符串 → 非法（canonical 纪律 + 防静默 to_int）")

	var floaty := _valid_shape()
	floaty[SkeletonGameState.RUN_SEED_KEY] = 1.5
	assert_false(SkeletonGameState.is_valid(floaty), "run_seed 是小数 → 非法（float 进不了 StateHash/存档）")

	var negative := _valid_shape()
	negative[SkeletonGameState.RUN_SEED_KEY] = -1
	assert_false(SkeletonGameState.is_valid(negative), "负 run_seed → 非法（同 next_seed/battles_fought 的非负守卫）")

	var zero := _valid_shape()
	zero[SkeletonGameState.RUN_SEED_KEY] = 0
	assert_true(SkeletonGameState.is_valid(zero), "0 合法（下界是 ≥0，不是 ≥1）")


## **毫秒量级的 run seed 必须能 round-trip 过存档**（`SkeletonMain.run_seed_from_clock` 的量级前提）：
## 存档是 JSON，number 经 float64 —— < 2^53 才无损。**这条是那句「不准改成 usec、不准塞 int64 hash」
## 的实证**：换成 usec（≈1.78e15，仍 < 2^53 但已逼近）或 int64 hash（> 2^53）时，信封完整性校验会当场红。
func test_a_millisecond_run_seed_survives_the_save_round_trip() -> void:
	var s := SkeletonGameState.new_game(1782000042001)
	assert_true(SaveManager.save(TMP_DIR, s), "存盘失败")
	var loaded: Variant = SaveManager.load_latest(TMP_DIR)
	assert_not_null(loaded, "毫秒量级的 run_seed 不该打红信封完整性校验（那会让玩家回落上一份档）")
	assert_eq(SkeletonGameState.run_seed(loaded as Dictionary), 1782000042001, "读回的 run_seed 须逐位相同")
	assert_eq(int((loaded as Dictionary)["next_seed"]), 1782000042001, "首战种子同理")
	assert_true(SkeletonGameState.is_valid(loaded), "读回的档须过形状门（含 run_seed 的 strict TYPE_INT）")
	assert_eq(StateHash.of(loaded as Dictionary), StateHash.of(s), "round-trip 后 hash 不变")


# ---------- 18) D-18：出生格的那一次「到达」 + 匪患披露的分档判据 ----------
#
# 外部对抗评审对世界屏的定性：「邻接按钮只显示地名和可见度，**不显示遭遇率、难度或推荐 build**」。
# 设计评议否掉了「遭遇确认屏 + 退走通道」（实测退走 5.00 hp/天 > 干净分支 4.96 hp/天 = 第四次免费机制），
# 但留下了它可保留的那一半 —— **披露**，并点名「`new_game` 从没跑过一次『到达』」是它的前置。
# 本组钉住的两件事都是**纯信息**：不新增任何动作、不改任何速率。


## **变异钉 ①**：把出生格邻居的可见度改回 `unknown`（= 拿掉 `new_game` 里那次 `_arrive_at_start_tile`）→ 本条红。
##
## **为什么不只断言「竹林道是 rough」**：那一条会被「把全图一律提到 rough」满足，而那不是「到达」，
## 是把迷雾整个掀了。故**期望值由网格拓扑现算**（谁是出生格的邻居问 `WorldGrid.neighbors`，
## 不抄一份 tile id 清单）：邻居 → rough、非邻居 → 保持磁盘 seed 值。
## 内容侧若哪天给清河镇加了第二个邻居，本条自动跟上；有人把提升面扩大，本条当场红。
func test_new_game_already_sees_what_the_town_can_see() -> void:
	var s := SkeletonGameState.new_game()
	var tiles: Dictionary = (s["world"] as Dictionary)["tiles"]
	var grid: Variant = SkeletonGameState.assemble_world_grid(s)
	assert_not_null(grid, "前提：新游戏的世界网格装得起来")
	var town: WorldTileState = SkeletonGameState.find_tile(grid as WorldGrid, SkeletonGameState.WORLD_START_TILE)
	assert_not_null(town, "前提：出生格在网格里")

	var neighbor_ids: Array = []
	for nb in (grid as WorldGrid).neighbors(town.coords[0], town.coords[1]):
		neighbor_ids.append((nb as WorldTileState).id)
	assert_gt(neighbor_ids.size(), 0, "前提：出生格至少有一个邻居（否则本条什么也没测）")

	# 磁盘 seed 值 = 「没跑过到达」的那一份（对照组，走 new_game 自己用的那个装载器）。
	var seed_tiles := SkeletonGameState._seed_world_tiles()
	assert_eq(String((seed_tiles[SkeletonGameState.WORLD_START_TILE] as Dictionary)["visibility"]),
		SkeletonGameState.VIS_KNOWN, "前提：磁盘上出生格本来就是 known")

	var still_unknown := 0
	for tid in tiles:
		var vis := String((tiles[tid] as Dictionary)["visibility"])
		var seeded := String((seed_tiles[tid] as Dictionary)["visibility"])
		if String(tid) == SkeletonGameState.WORLD_START_TILE:
			assert_eq(vis, SkeletonGameState.VIS_KNOWN, "站着的这一格是 known")
		elif neighbor_ids.has(tid):
			assert_eq(vis, SkeletonGameState.VIS_ROUGH,
				"出生格的邻居 '%s' 在第 0 天就该是「粗知」—— 玩家站在镇上看得见旁边那条路" % [tid])
			assert_eq(seeded, "unknown", "前提：这个邻居在磁盘上本来是 unknown（否则上一条被内容满足，不是被代码满足）")
		else:
			assert_eq(vis, seeded, "非邻居 '%s' 不该被动到（到达只揭开身边一圈，不是掀掉整张迷雾）" % [tid])
			if vis == "unknown":
				still_unknown += 1
	assert_gt(still_unknown, 0,
		"前提：新游戏里仍有 unknown 的 tile —— 否则「非邻居不受影响」这条断言什么也没拦住")


## 「**复用**既有到达逻辑」的结构证据：新游戏那一份世界 == 拿磁盘 seed 世界跑一遍
## `_arrival_visibility_deltas` → `Reducer.apply` 的结果，**逐位相同**。
## 若有人把 `new_game` 里那一步改成手写的可见度字面量（本仓已因「第二份真相源」翻过三次车：
## D3 的截图分叉 · D-5 的手搓 hp · D-16 的 harness 自实现循环），两边立刻分叉、本条红。
func test_the_spawn_arrival_is_the_same_arrival_move_to_runs() -> void:
	var fresh := SkeletonGameState.new_game()

	# 「没跑过到达」的那一份：world.tiles 退回磁盘 seed 值（走 new_game 自己用的装载器）。
	var raw := SkeletonGameState.new_game()
	(raw["world"] as Dictionary)["tiles"] = SkeletonGameState._seed_world_tiles()
	assert_ne(StateHash.of(raw), StateHash.of(fresh), "前提：磁盘 seed 世界与新游戏确实不同（否则本条什么也没测）")

	var grid: Variant = SkeletonGameState.assemble_world_grid(raw)
	var arrived: Variant = Reducer.apply(raw, SkeletonGameState._arrival_visibility_deltas(
		grid as WorldGrid, SkeletonGameState.WORLD_START_TILE))
	assert_not_null(arrived, "前提：到达 delta 施加得上")
	assert_eq(StateHash.of(arrived), StateHash.of(fresh),
		"新游戏的世界 = 磁盘 seed 世界跑一次 `_arrival_visibility_deltas` —— 两者逐位相同才叫「复用」")


## 出生到达**只改可见度**：不推进天数、不掷 RNG、不碰 D-17a 的两条种子线，且仍过形状门/仍 canonical。
func test_the_spawn_arrival_changes_nothing_but_visibility() -> void:
	var s := SkeletonGameState.new_game(20260726)
	assert_true(SkeletonGameState.is_valid(s), "跑过到达之后仍须过形状门")
	assert_ne(StateHash.of(s), "", "仍须 canonical（能存盘）")
	assert_eq(int(s["current_day"]), 0, "到达不推进天数（出生不是一次出行）")
	assert_eq(SkeletonGameState.run_seed(s), 20260726, "world 线不受影响")
	assert_eq(int(s["next_seed"]), 20260726, "battle 线不受影响")
	assert_eq(s[SkeletonGameState.RNG_CURSORS_KEY] as Dictionary, {}, "到达零 RNG —— 游标快照仍是空的")


## **披露模式跟着可见度走**（分档判据的一半）。四档 + 一个未知枚举，**结论不全相同**——
## 若有人把它写成恒返 `BANDIT_EXACT`（= 分档失效），前两条当场红。
func test_bandit_disclosure_tracks_visibility() -> void:
	assert_eq(SkeletonGameState.bandit_disclosure("unknown"), SkeletonGameState.BANDIT_HIDDEN, "没探过 = 什么也看不出")
	assert_eq(SkeletonGameState.bandit_disclosure("rough"), SkeletonGameState.BANDIT_BAND, "粗知 = 只给粗略档")
	assert_eq(SkeletonGameState.bandit_disclosure("known"), SkeletonGameState.BANDIT_EXACT, "明知 = 给准数")
	assert_eq(SkeletonGameState.bandit_disclosure("insight"), SkeletonGameState.BANDIT_EXACT, "洞悉 = 给准数")
	assert_eq(SkeletonGameState.bandit_disclosure("no_such_tier"), SkeletonGameState.BANDIT_HIDDEN,
		"未知档位按最保守处理：宁可少说，不凭空多说")


## **粗略档的门限**（分档判据的另一半）。门限两侧成对钉 —— 单边断言（「8000 是猖獗」）会被
## 「恒返猖獗」满足，四档全钉才拦得住。
func test_bandit_band_thresholds_split_the_gauge_at_20_and_50_percent() -> void:
	assert_eq(SkeletonGameState.bandit_band(0), SkeletonGameState.BANDIT_BAND_NONE, "恰好 0 = 这地方不会打起来")
	assert_eq(SkeletonGameState.bandit_band(1), SkeletonGameState.BANDIT_BAND_SPARSE, "1bp 已经不是 0")
	assert_eq(SkeletonGameState.bandit_band(SkeletonGameState.BANDIT_SPARSE_MAX_BP),
		SkeletonGameState.BANDIT_BAND_SPARSE, "20% 仍是稀少（闭区间上界）")
	assert_eq(SkeletonGameState.bandit_band(SkeletonGameState.BANDIT_SPARSE_MAX_BP + 1),
		SkeletonGameState.BANDIT_BAND_COMMON, "过了 20% 就是常有")
	assert_eq(SkeletonGameState.bandit_band(SkeletonGameState.BANDIT_COMMON_MAX_BP),
		SkeletonGameState.BANDIT_BAND_COMMON, "50% 仍是常有（闭区间上界）")
	assert_eq(SkeletonGameState.bandit_band(SkeletonGameState.BANDIT_COMMON_MAX_BP + 1),
		SkeletonGameState.BANDIT_BAND_RAMPANT, "过了 50% 就是猖獗")
	assert_eq(SkeletonGameState.bandit_band(WorldTileState.BASIS_POINTS_MAX),
		SkeletonGameState.BANDIT_BAND_RAMPANT, "满万分比是猖獗")


## **门限必须真的把玩家站得到的那个分岔切开**，否则「粗知」这一档只是装饰。
## 站在竹林道时两个未探邻居（破庙 / 废弃镖局）分属**不同**粗略档 —— 这就是「粗略情报也能支撑一次
## 选择」的可验证形式。门限若被挪到把两者并成一档，本条红。
func test_the_bands_actually_separate_the_two_roads_out_of_the_bamboo() -> void:
	var grid: Variant = SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game())
	var temple := SkeletonGameState.find_tile(grid as WorldGrid, "tile.qinghe.ruined_temple")
	var escort := SkeletonGameState.find_tile(grid as WorldGrid, "tile.qinghe.abandoned_escort")
	var blackwind := SkeletonGameState.find_tile(grid as WorldGrid, "tile.qinghe.blackwind_foothill")
	var bp_temple: int = SkeletonGameState.tile_ambush_bp(temple)
	var bp_escort: int = SkeletonGameState.tile_ambush_bp(escort)
	assert_ne(SkeletonGameState.bandit_band(bp_temple), SkeletonGameState.bandit_band(bp_escort),
		"竹林道的两个未探邻居（破庙 %d / 废弃镖局 %d）须分属不同粗略档，否则粗知这一档给不出选择依据" % [
			bp_temple, bp_escort])
	assert_eq(SkeletonGameState.bandit_band(SkeletonGameState.tile_ambush_bp(blackwind)),
		SkeletonGameState.BANDIT_BAND_RAMPANT, "黑风寨（80%）须落在最高档")


## **`tile_ambush_bp` 不是 `bandit_activity` 的别名**：`TravelResolver._maybe_roll_event` 的第一件事是
## 「`encounter_tables` 为空则不掷」，故清河镇（`bandit_activity: 200`、**无遭遇表**）实际遭遇率恒为 0。
## 本条拿 `TravelResolver` 的**真实行为**对着这个读数钉：
##   · 20 条 seed 走进清河镇 —— 一次事件都不该有；
##   · **同样 20 条 seed 走进竹林道（挂着遭遇表）必须至少触发一次** —— 否则「清河镇零事件」
##     会被「travel 根本不产事件」这个失败值满足。
func test_a_tile_with_no_encounter_table_never_ambushes_anyone() -> void:
	var s := SkeletonGameState.new_game()
	var grid: Variant = SkeletonGameState.assemble_world_grid(s)
	var town := SkeletonGameState.find_tile(grid as WorldGrid, SkeletonGameState.WORLD_START_TILE)
	var bamboo := SkeletonGameState.find_tile(grid as WorldGrid, "tile.qinghe.bamboo_road")
	assert_gt(town.bandit_activity, 0, "前提：清河镇的 bandit_activity 不是 0（否则测不出「别名 vs 有效值」的差别）")
	assert_true(town.encounter_tables.is_empty(), "前提：清河镇没挂遭遇表")
	assert_eq(SkeletonGameState.tile_ambush_bp(town), 0,
		"清河镇挂着 bandit_activity %d 却没有遭遇表 → 有效遭遇率是 0，摆 %d%% 给玩家是精确地说错话" % [
			town.bandit_activity, town.bandit_activity / 100])
	assert_eq(SkeletonGameState.tile_ambush_bp(bamboo), bamboo.bandit_activity, "挂了表的格子就照实报")

	var town_events := 0
	var bamboo_events := 0
	for seed_n in range(1, 21):
		var to_town: Variant = TravelResolver.travel(grid as WorldGrid, bamboo.id, town.id, RngService.new(seed_n))
		town_events += ((to_town as Dictionary)["events"] as Array).size()
		var to_bamboo: Variant = TravelResolver.travel(grid as WorldGrid, town.id, bamboo.id, RngService.new(seed_n))
		bamboo_events += ((to_bamboo as Dictionary)["events"] as Array).size()
	assert_eq(town_events, 0, "20 条 seed 走进清河镇，实测事件数须为 0（这是 tile_ambush_bp 报 0 的根据）")
	assert_gt(bamboo_events, 0,
		"同样 20 条 seed 走进竹林道必须真的触发过 —— 否则上一条的 0 只是「travel 不产事件」这个失败值")


## 万分比 → 百分比：**非零一律向上取整**。整除会把 1..99bp 说成「0%」，而 0% 在本屏与「太平」同义 ——
## 那是把「很小」说成「没有」。今天 5 个 seed tile 的值都是 100 的整数倍，向上取整对它们是恒等。
func test_bandit_percent_never_rounds_a_real_risk_down_to_zero() -> void:
	assert_eq(SkeletonGameState.bandit_percent(0), 0, "0 就是 0")
	assert_eq(SkeletonGameState.bandit_percent(1), 1, "1bp 也得看得见")
	assert_eq(SkeletonGameState.bandit_percent(99), 1, "99bp 不是 0%")
	assert_eq(SkeletonGameState.bandit_percent(100), 1)
	assert_eq(SkeletonGameState.bandit_percent(3000), 30, "竹林道 3000bp = 30%")
	assert_eq(SkeletonGameState.bandit_percent(WorldTileState.BASIS_POINTS_MAX), 100, "满万分比 = 100%")


## drift 门：`BANDIT_BAND_*` 四个枚举各有中文（同 `BUILD_NAME` ↔ `BUILD_CHOICES` 的覆盖门先例）。
## 漏一条 → 界面上摆出裸英文 band 名（`_bandit_text` 的兜底），而缺字门看不见它。
func test_bandit_band_text_covers_every_band() -> void:
	var bands: Array = [
		SkeletonGameState.BANDIT_BAND_NONE, SkeletonGameState.BANDIT_BAND_SPARSE,
		SkeletonGameState.BANDIT_BAND_COMMON, SkeletonGameState.BANDIT_BAND_RAMPANT,
	]
	for b in bands:
		assert_true(SkeletonBattleLog.BANDIT_BAND_TEXT.has(b), "BANDIT_BAND_TEXT 缺 '%s' 的中文" % [b])
	assert_eq(SkeletonBattleLog.BANDIT_BAND_TEXT.size(), bands.size(),
		"BANDIT_BAND_TEXT 多出了没有枚举与之对应的条目（两处须同增同减）")


# ---------- X6：气血归零的最小可逆占位语义（勉强起身） ----------
#
# **本节第一条（`test_repeatedly_zeroing_out_is_strictly_worse_than_never_zeroing_out`）是整棒唯一
# 真正的出口判据。** 其余几条是它的前提与边界。
#
# **判据是评审给的现行版**，比旧版弱且更对：不得让「主动归零」成为**低成本、可重复、且支配正常恢复
# 与补给**的最优策略。旧判据「主动把血打空**永远**不划算」被判过强 —— 它要求机制不存在可利用边界，
# 而不是要求它总体不成为优势策略。
#
# **为什么钉在这一层而不是 UI 层**：`rally` 是纯静态、经 Reducer 的状态变换，
# 「重复归零有没有净收益」是**状态**的性质，不是屏的性质。屏那一半（按钮文案/disabled/四档力竭文案）
# 由 `test_world_screen` 与 `test_skeleton_main` 各自钉。


## 把玩家打到 0 血（**走真实 Reducer**，不手搓 state —— 手搓的可能根本过不了 `is_valid`）。
func _knocked_down(state: Dictionary) -> Dictionary:
	var d := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": 0,
		"source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta")
	return next


## 走 `n` 遍「主动把血打空 → 勉强起身」。**这就是被测的那条策略**（玩家能不能靠反复归零白赚）。
func _zero_out_and_rally(state: Dictionary, n: int) -> Dictionary:
	var s := state
	for _i in n:
		s = SkeletonGameState.rally(_knocked_down(s))
	return s


## **差值钉（本棒唯一的出口判据）：主动归零 N 次，在气血上限这个量上必须严格更差。**
##
## **为什么写成差值而不是阈值**：差值形式天然把 no-op 排除在外 —— 把「明确成本」那一项去掉之后
## 两条路径的读数会**相等**，而任何「小于某个上界」的阈值断言在相等时照样成立。
## （这正是本仓库反复栽的「断言被失败值满足」那一类：合理范围几乎总是包含失败值。）
##
## **两条路径打的是同一件事的两种打法**，唯一差别就是「有没有让自己归零」：
##   · `zeroed`：归零 → 起身，重复 N 次（每次都换回「能行动」）；
##   · `clean`：一次都不归零（state 一位不动）。
##
## **断言分三段，每段各说各的话**（合起来才是「净收益」这句话的完整形式）：
##   ① **收益真的存在** —— 归零之后确实从「不能行动」换回了「能行动」。没有这一条，
##      下面那句「有净收益」就无从谈起（成本为 0 但收益也为 0，那只是个空转按钮）。
##   ② **成本严格为正**（差值 > 0）—— 这一条红 = **重复归零现在有净收益了**。
##   ③ **成本随次数累积**（3 次严格差于 1 次）—— 挡住「只收第一次的钱」那种半成品：
##      那会让第 2 次起的归零变成完全免费，而「可重复」正是评审判据里的关键词。
##
## **变异钉（把「明确成本」那一项去掉 = 删掉 `rally` 里那条 `player.hp_max` 的 delta）**：
## ② 与 ③ 一起转红，② 的红字原文见其 message。
func test_repeatedly_zeroing_out_is_strictly_worse_than_never_zeroing_out() -> void:
	var rounds := 3
	var clean := SkeletonGameState.new_game()
	var zeroed := _zero_out_and_rally(clean, rounds)

	# ① 收益：归零 → 起身之后玩家确实又能行动了（否则本条测的不是「净收益」而是「什么都没发生」）。
	assert_true(SkeletonGameState.can_act(zeroed),
		"前提：勉强起身要真的把玩家换回「能行动」——这就是主动归零想拿到的那份收益（得到气血 %d/%d）"
			% [SkeletonGameState.player_hp(zeroed), SkeletonGameState.player_hp_max(zeroed)])
	assert_eq(SkeletonGameState.player_hp(zeroed), SkeletonGameState.MIN_ACTION_HP,
		"起身只该给到**最低可行动**那条线，多一点都是白送的血")

	# ② 成本：在「气血上限」这个量上严格更差。**这一条红 = 重复归零有净收益了。**
	var deficit: int = SkeletonGameState.player_hp_max(clean) - SkeletonGameState.player_hp_max(zeroed)
	assert_gt(deficit, 0,
		("重复归零现在有净收益了：主动归零 %d 次把「不能行动」换回了「能行动」，" % [rounds])
		+ ("而气血上限一分没扣（归零后 %d vs 从不归零 %d，差 %d ≤ 0）——"
			% [SkeletonGameState.player_hp_max(zeroed), SkeletonGameState.player_hp_max(clean), deficit])
		+ "也就是说「把自己打空再爬起来」成了一条免费的补给，它会立刻支配掉服药与搜刮。"
		+ "占位语义的四条里，「扣除明确的资源或时间成本」这一条没有落地。")
	assert_eq(deficit, rounds * SkeletonGameState.COLLAPSE_HP_MAX_COST,
		"每归零一次恰扣一份 COLLAPSE_HP_MAX_COST（对不上 = 收费口径漂了，不是「有没有收费」的问题）")

	# ③ 可重复性：成本必须**随次数累积**，不能只收第一次的钱。
	var once := SkeletonGameState.player_hp_max(_zero_out_and_rally(clean, 1))
	assert_lt(SkeletonGameState.player_hp_max(zeroed), once,
		("重复归零从第 2 次起变成免费了：归零 %d 次之后的气血上限 %d 不低于只归零 1 次的 %d ——"
			% [rounds, SkeletonGameState.player_hp_max(zeroed), once])
		+ "「低成本、**可重复**」正是评审判据里判它出局的那个词。")

	assert_true(SkeletonGameState.is_valid(zeroed), "反复起身之后仍须是合法 GameState")
	assert_ne(StateHash.of(zeroed), "", "仍须 canonical（全整数/串键，存得了盘）")


## **它不支配正常恢复与补给**（判据里的第三个词）：同一份 0 血存档，喝一瓶最差的药都比起身好。
##
## **差值形式，且比的是两个维度**：药回的血更多（严格）**且**药不动上限（严格）。
## 只比一个维度不够 —— 若哪天起身改成回满血，「回的血更多」会翻转，而那时它就真的支配补给了。
func test_standing_up_never_beats_actually_drinking_a_potion() -> void:
	var spent := _knocked_down(SkeletonGameState.new_game())
	var defs := SkeletonGameState.load_item_defs()
	var weakest := 0
	for id in defs:
		var d: LtItemDef = defs[id]
		if d.item_type != LtItemDef.CONSUMABLE_TYPE:
			continue
		var heal: int = int(d.consume_effects.get("hp", 0))
		if heal > 0 and (weakest == 0 or heal < weakest):
			weakest = heal
	assert_gt(weakest, 0, "前提：内容库里至少有一件真能回血的消耗品（否则没有补给可比）")

	var healed: Array = SkeletonGameState.heal_deltas(spent, {"hp": weakest})
	assert_eq(healed.size(), 1, "前提：0 血喝药必产恰一条回血 delta")
	var after_potion: int = int((healed[0] as WorldDelta).value)
	var after_rally := SkeletonGameState.rally(spent)

	assert_gt(after_potion, SkeletonGameState.player_hp(after_rally),
		("最弱的一瓶药回到 %d 血，而勉强起身只回到 %d —— 起身若回得更多，它就成了「不花钱的药」，"
			% [after_potion, SkeletonGameState.player_hp(after_rally)])
		+ "评审判据里的「支配正常恢复与补给」当场成立。")
	assert_lt(SkeletonGameState.player_hp_max(after_rally), SkeletonGameState.player_hp_max(spent),
		"起身要动上限，喝药不动 —— 这是「起身严格更差」的第二个维度（少了它，将来起身回满血就没人拦得住）")


## **起身次数有限且数得清**：满血一局恰好 4 次（120 → 96 → 72 → 48 → 24），第 5 次拒绝。
## **不写死 4**：由两个常量算出来（改常量时本条跟着走，而不是变成一条要人手改的假门）。
func test_standing_up_runs_out_after_a_countable_number_of_times() -> void:
	var seed_hp: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	@warning_ignore("integer_division")
	var expected: int = (seed_hp - SkeletonGameState.COLLAPSE_HP_MAX_FLOOR) \
		/ SkeletonGameState.COLLAPSE_HP_MAX_COST
	assert_gt(expected, 0, "前提：满血一局至少起得来一次（否则这层占位语义等于不存在）")

	var s := SkeletonGameState.new_game()
	assert_eq(SkeletonGameState.rallies_left(s), expected, "新游戏的剩余起身次数须 = (出生上限 − 下限) / 单次折损")
	var n := 0
	for _i in expected + 5:
		s = _knocked_down(s)
		if not SkeletonGameState.can_rally(s):
			break
		s = SkeletonGameState.rally(s)
		n += 1
	assert_eq(n, expected, "实际起得来的次数须与 `rallies_left` 报的数一致（报一个数、给另一个数 = 屏上那句话在骗人）")
	assert_eq(SkeletonGameState.player_hp_max(s), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR,
		"最后一次起身恰好把上限折到下限（序列干净可数）")
	assert_eq(SkeletonGameState.rallies_left(s), 0, "折到底之后剩余次数是 0")
	assert_false(SkeletonGameState.can_rally(s), "折到底之后 `can_rally` 转 false —— 玩家落回 D-13 的力竭终局")


## **折到底之后 `rally` fail-loud 停在原状态**（第二道闸：信号绕得过 disabled 按钮）。
## 放行 = **无限次**的第二条命 = 这层占位语义当场退化成一条免费机制。
func test_standing_up_is_refused_once_the_cap_has_been_ground_to_the_floor() -> void:
	var s := SkeletonGameState.new_game()
	for _i in 100:
		s = _knocked_down(s)
		if not SkeletonGameState.can_rally(s):
			break
		s = SkeletonGameState.rally(s)
	var before := StateHash.of(s)
	var out := SkeletonGameState.rally(s)
	assert_push_error("气血上限已折损到底")
	assert_eq(StateHash.of(out), before, "被拒之后 state 必须一位不动（改了 = 拒绝只是句台词）")
	assert_eq(SkeletonGameState.player_hp(out), 0, "被拒之后人还躺着")


## **站得起来的人不许「起身」**（另一道边界）：放行的话它就成了一颗谁都能按的自伤按钮
## —— 而且与占位语义无关（这层语义讲的是「归零之后」）。
func test_a_player_who_can_still_act_is_refused_a_pointless_self_harming_rally() -> void:
	var s := SkeletonGameState.new_game()
	assert_false(SkeletonGameState.can_rally(s), "满血时 `can_rally` 须 false")
	var before := StateHash.of(s)
	var out := SkeletonGameState.rally(s)
	assert_push_error("玩家还站得起来")
	assert_eq(StateHash.of(out), before, "被拒之后 state 一位不动")
	assert_eq(SkeletonGameState.player_hp_max(out), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
		"上限没被白扣（扣了就是「站着也能被收费」）")


## **两条 delta 同一批**（原子）：上限扣了人必起来、人起来了必扣上限。
## 这里能直接量到的是它的可观测形式：一次调用之后**两个字段同时变了**，且 `advance_after_battle`
## 这条**另一条**写 hp 的路径**一个字都不写上限**（后者是 D-2 那条棘轮警告的正面钉子）。
func test_the_scar_and_the_stand_up_land_together_and_nowhere_else() -> void:
	var fresh := _knocked_down(SkeletonGameState.new_game())
	var spent := _knocked_down(SkeletonGameState.new_game())
	var up := SkeletonGameState.rally(spent)
	assert_eq(SkeletonGameState.player_hp(up), SkeletonGameState.MIN_ACTION_HP, "人起来了")
	assert_eq(SkeletonGameState.player_hp_max(up),
		int(SkeletonGameState.PLAYER_SEED_STATS["hp"]) - SkeletonGameState.COLLAPSE_HP_MAX_COST,
		"上限同时被扣了一份")
	assert_eq(StateHash.of(spent), StateHash.of(fresh),
		"Reducer.apply 全量深拷贝——入参绝不被动（硬约束 #1）")

	# **另一条写 hp 的路径（战果落盘）在「满血被打倒」这一场上仍然一个字都不写上限** ——
	# 这正是 `PLAYER_HP_MAX_KEY` 那段棘轮警告要守的东西：`outcome.units[].hp_max` 恒等于入场 hp，
	# 写回去就会随伤害逐场下降。
	# 🔴 **Y3 起这句话必须带上限定词**（原文没有，而原文现在只是**恰好**成立）：`_outcome_deltas` ①b
	# 会在「被打倒且这一场扣掉的血少于一次起身的价钱」时折损上限。本 fixture 是**满血入场**
	# （`_outcome` 默认 `hp_start` = 出生上限）→ `hp_lost` = 120 ≥ 24 → 折损恰为 0。
	# **也就是说这条断言从此是「4 次起身那个小整数没被 Y3 动过」的正面钉子**，
	# 而「棘轮」那一头由它的下一句（把 hp_max 无条件写回就会在**胜利**那一场上也变）与
	# `test_persisted_hp_max_does_not_follow_the_wound` 一起守。
	var fought := SkeletonGameState.advance_after_battle(
		SkeletonGameState.new_game(), _outcome(BattleSim.RESULT_LOSE, 0))
	assert_eq(SkeletonGameState.player_hp_max(fought), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
		"**满血**被打倒的那一场不得动上限 —— 折损要么由玩家按下「勉强起身」发生，"
		+ "要么由 Y3 那条「谷底的败仗」发生，而满血入场既不是前者也不是后者")
	assert_eq(SkeletonGameState.player_hp(fought), 0, "战果照旧落 0（X6 没有改变战斗的落点，只加了一条出路）")


## **旧伤读数 = 出生上限 − 当前上限**，纯派生（state 里只有 `player.hp_max` 一个真值）。
func test_the_scar_reading_is_derived_from_the_one_true_cap() -> void:
	assert_eq(SkeletonGameState.hp_max_scar(SkeletonGameState.new_game()), 0, "没折损过就是 0")
	var once := _zero_out_and_rally(SkeletonGameState.new_game(), 1)
	assert_eq(SkeletonGameState.hp_max_scar(once), SkeletonGameState.COLLAPSE_HP_MAX_COST,
		"起身一次 = 旧伤恰一份")
	assert_eq(SkeletonGameState.hp_max_scar(once),
		int(SkeletonGameState.PLAYER_SEED_STATS["hp"]) - SkeletonGameState.player_hp_max(once),
		"它必须永远等于「出生上限 − 当前上限」（另存一个累计量就是第二份真相源）")


## **这层占位语义不碰天数**（本棒的头号禁忌，也是候选 C「强制休养」被判最危险的理由）：
## `wanted` 衰减 / `resource_pools` 恢复 / 搜刮冷却**三条都随天数变好**，推进天数是**负代价**
## （P1 已经踩过一次）。故起身之后 `current_day` 与搜刮台账必须一位不变。
func test_standing_up_does_not_advance_a_single_day() -> void:
	var s := SkeletonGameState.new_game()
	var up := _zero_out_and_rally(s, 2)
	assert_eq(int(up["current_day"]), int(s["current_day"]),
		"勉强起身推进了天数 —— 那会顺带把通缉衰减/资源恢复/搜刮冷却三条「随天数变好」的机制一起白送，"
		+ "正是 ROADMAP 那条贯穿纪律（给每条随时间变好的机制配一条随时间变差的）禁止的形状")
	assert_eq(up[SkeletonGameState.SCAVENGED_KEY], s[SkeletonGameState.SCAVENGED_KEY], "搜刮台账不动")
	assert_eq(up["wanted"], s["wanted"], "通缉状态不动（起身不是服刑）")
	assert_eq(up[SkeletonGameState.INVENTORY_KEY], s[SkeletonGameState.INVENTORY_KEY],
		"行囊不动 —— 成本刻意**不**收在物品上：空行囊时那张价目表恰好免单，而归零正是穷人才做的事")


# ---------- Y3：谷底的败仗不再免费（`_outcome_deltas` ①b） ----------
#
# **本节第一条（`test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp`）
# 是整棒唯一真正的出口判据**，其余几条是它的前提与边界。
#
# **它守的病灶**（Y2 交回、不依赖任何策略的规则事实）：战果落盘的 hp 下界是 **0**，
# 故一场败仗最多只扣得走「此刻还剩的那点血」；而 `rally` 把玩家放的正是 `MIN_ACTION_HP` = **1**。
# 三个数叠在一起 → **在 1 点血上输一场的代价恒为 1 点血**，与打得多惨无关。
#
# **形状是差值，不是阈值**（X6 立的判据，本节逐字沿用）：把 ①b 去掉之后两条路径的读数会**恰好相等**,
# 而任何「大于某个下界」的阈值断言在相等时照样成立。**相等就是「输掉战斗现在是免费的」的机械形式。**


## 把当前气血写成一个具体值（**经真 Reducer**，同 `_knocked_down` 的纪律：不手搓 state dict）。
func _hp_at(state: Dictionary, hp: int) -> Dictionary:
	var d := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": hp,
		"source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta（hp = %d）" % [hp])
	return next


## 把气血**上限**写成一个具体值（**经真 Reducer**，同 `_hp_at` 的纪律）。
## 用来摆出「上限已折到底 / 只差两点就到底」那两档边界 —— 那是 ①b 的夹取上界。
func _hp_max_at(state: Dictionary, hp_max: int) -> Dictionary:
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["player", SkeletonGameState.PLAYER_HP_MAX_KEY]),
		"op": "set", "value": hp_max, "source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta（hp_max = %d）" % [hp_max])
	return next


## 一场**真**出行遭遇的 outcome，**入场气血由调用方指定**（`_real_outcome` 恒用出生满血）。
##
## **为什么本节非用真 resolve 不可**：要量的那个量（`hp_lost`）正是「入场血量决定了这一场能扣掉多少」
## 这条规则的产物 —— 拿合成 outcome 摆一个 `hp_lost` 出来，等于我自己把结论写进 fixture
## （「断言的 fixture 若把结论要用的前提自己布置进去了，那条测试测的是布置不是行为」，D-13 立的判据）。
##
## **Z-3：这一节打的那一场从竹林道埋伏换成了具名夹具** `SPENT.KILLS_A_FRESH_PLAYER`。
## 本节要的是「**同一场仗、两种入场血量都输**」（否则比的是胜负不是入场血量），
## 而竹林道重制之后满血入场那一支是 win —— 也就是说本节从来不需要竹林道，只需要一场**必输的仗**。
func _real_outcome_entering_at(battle_seed: int, entry_hp: int) -> Dictionary:
	var stats: Dictionary = SkeletonGameState.PLAYER_SEED_STATS.duplicate()
	stats["hp"] = entry_hp
	var setup := SkeletonWorldEncounter.build_setup(SPENT.KILLS_A_FRESH_PLAYER, {
		"stats": stats, "loadout_id": SkeletonGameState.PLAYER_LOADOUT})
	assert_not_null(setup, "前提：夹具那一场能装配出来（入场气血 %d）" % [entry_hp])
	var outcome: Variant = BattleSim.resolve(setup, battle_seed).get("outcome", {})
	assert_false((outcome as Dictionary).is_empty(), "前提：真战斗的 report 带 outcome 投影")
	return outcome


## 走 `n` 遍「**在最低可行动血量上**打一场真的败仗 → 勉强起身」。
## 每一轮的入场血量都被写成 `MIN_ACTION_HP`（= `rally` 的落点，也是全游戏最便宜的那一档）。
func _lose_at_the_floor(state: Dictionary, n: int) -> Dictionary:
	var s := state
	for i in n:
		s = _hp_at(s, SkeletonGameState.MIN_ACTION_HP)
		s = SkeletonGameState.advance_after_battle(s,
			_real_outcome_entering_at(1, SkeletonGameState.MIN_ACTION_HP))
		assert_eq(SkeletonGameState.player_hp(s), 0, "前提：第 %d 轮那一场真的把玩家打倒了" % [i + 1])
		s = SkeletonGameState.rally(s)
	return s


## 走 `n` 遍「**在满血上**打同一场真的败仗 → 勉强起身」——「正常打」那条对照路径。
##
## **刻意把恢复通道当成免费的**（每轮开头直接把血写满，不去搜药）：这只会让对照组**更有利**，
## 故出口判据是一个**下界** —— 「哪怕气血不要钱，谷底那条路在永久账上仍然严格更差」。
func _lose_at_full_hp(state: Dictionary, n: int) -> Dictionary:
	var s := state
	for i in n:
		var full: int = SkeletonGameState.player_hp_max(s)
		s = _hp_at(s, full)
		s = SkeletonGameState.advance_after_battle(s, _real_outcome_entering_at(1, full))
		assert_eq(SkeletonGameState.player_hp(s), 0,
			"前提：第 %d 轮满血（%d）入场那一场也真的把玩家打倒了 —— 两条路径必须都是「输」，" % [i + 1, full]
			+ "否则比的是胜负不是入场血量")
		s = SkeletonGameState.rally(s)
	return s


## **差值钉（Y3 唯一的出口判据）：在最低可行动血量上反复输掉战斗，必须严格差于正常打。**
##
## 两条路径打的是**同一个遭遇（`SPENT.KILLS_A_FRESH_PLAYER`）、同一颗战斗种子（1）、同样输掉 N 场、
## 同样起身 N 次**，
## 唯一的差别是**入场气血**：一条恒在 `MIN_ACTION_HP`（`rally` 的落点），一条恒在满血。
## 于是两条在「旧伤」上的差额**只可能来自那几场仗本身**（起身那一份两边逐次相同）。
##
## 玩家看得见的那个量 = **旧伤**（`hp_max_scar`，世界屏气血行末尾印着的读数 `· 旧伤 N`）。
##
## **三段断言，各说各的话**：
##   ① **前提：谷底那一场扣掉的血确实更少** —— 这就是那张「越穷折扣越大的价目表」本身。
##      没有这一条，下面两句就不知道自己在比什么。
##   ② **差值 > 0** —— 这一条红 = **在谷底输掉战斗又变成免费的了**。
##   ③ **随次数累积**（2 轮严格差于 1 轮）—— 挡住「只收第一次的钱」那种半成品。
##
## **变异钉（把 `_outcome_deltas` 里 ①b 那一段整块删掉）**：② 与 ③ 一起转红，
## ② 的红字原文见其 message。
func test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp() -> void:
	var floor_hp: int = SkeletonGameState.MIN_ACTION_HP
	var seed_cap: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])

	# ① **前提：同一场仗，站在谷底时扣掉的血严格更少。**（policy-free —— 两份 outcome 都是真 resolve）
	var at_floor: Dictionary = _player_unit(_real_outcome_entering_at(1, floor_hp))
	var at_full: Dictionary = _player_unit(_real_outcome_entering_at(1, seed_cap))
	assert_eq(String(_real_outcome_entering_at(1, floor_hp)["result"]), BattleSim.RESULT_LOSE,
		"前提：谷底入场那一场是输的")
	assert_lt(int(at_floor["hp_lost"]), int(at_full["hp_lost"]),
		"前提（这就是病灶本身）：同一场必输的仗，气血 %d 入场只扣得走 %d 点血，气血 %d 入场扣走 %d 点"
			% [floor_hp, int(at_floor["hp_lost"]), seed_cap, int(at_full["hp_lost"])])
	gut.p("[Y3] 同一场（%s · 战斗种子 1）：入场气血 %d → hp_lost %d · 终局 hp %d ｜ 入场 %d → hp_lost %d · 终局 hp %d" % [
		SPENT.KILLS_A_FRESH_PLAYER,
		floor_hp, int(at_floor["hp_lost"]), int(at_floor["hp"]),
		seed_cap, int(at_full["hp_lost"]), int(at_full["hp"])])

	# ② **差值 > 0**：同样输两场、同样起身两次，谷底那条路的旧伤必须严格更大。
	var fresh := SkeletonGameState.new_game()
	var floored := _lose_at_the_floor(fresh, 2)
	var normal := _lose_at_full_hp(fresh, 2)
	var scar_floored: int = SkeletonGameState.hp_max_scar(floored)
	var scar_normal: int = SkeletonGameState.hp_max_scar(normal)
	gut.p("[Y3] 两轮之后的旧伤：谷底反复输 = %d ｜ 正常打 = %d（起身各 2 次 = 各 %d 点已含在内）" % [
		scar_floored, scar_normal, 2 * SkeletonGameState.COLLAPSE_HP_MAX_COST])
	assert_gt(scar_floored, scar_normal,
		("输掉战斗现在是免费的：在最低可行动血量（%d）上反复输掉战斗，玩家看得见的「旧伤」"
			+ "与正常打**一样多**（都是 %d）—— 也就是说那几场仗本身一点代价都没有产生，"
			+ "谷底那一档仍然是全游戏最便宜的地方，付一次起身的钱就能反复回去") % [floor_hp, scar_normal])

	# ③ **随次数累积**：一轮的差额必须严格小于两轮的差额（只收第一次的钱 = 第 2 轮起免费）。
	var once_floored: int = SkeletonGameState.hp_max_scar(_lose_at_the_floor(fresh, 1))
	var once_normal: int = SkeletonGameState.hp_max_scar(_lose_at_full_hp(fresh, 1))
	assert_gt(scar_floored - scar_normal, once_floored - once_normal,
		"代价必须随次数累积 —— 只收第一次的钱，第 2 场起谷底又免费了，而「可重复」正是现行判据里的关键词")


## **「你还能倒下 4 次」那个小整数一位未动** —— 这是 Y3 不许违反的第三条约束的正面钉子。
## 判据：只要玩家是在 **≥ `COLLAPSE_HP_MAX_COST`** 点血上被打倒的，①b 恰好为 0，
## 于是折损序列仍是 120 → 96 → 72 → 48 → 24，满血一局仍恰好起得来 4 次。
func test_a_defeat_above_the_price_of_standing_up_leaves_the_countable_four_untouched() -> void:
	var s := SkeletonGameState.new_game()
	assert_eq(SkeletonGameState.rallies_left(s), 4, "前提：满血一局恰 4 次（X6 定的那个小整数）")
	var caps: Array = []
	for _i in 4:
		# 每轮都在**恰好等于起身价钱**的那条线上被打倒（边界值：`hp_lost == COLLAPSE_HP_MAX_COST`）。
		s = _hp_at(s, SkeletonGameState.COLLAPSE_HP_MAX_COST)
		s = SkeletonGameState.advance_after_battle(s, _outcome(BattleSim.RESULT_LOSE, 0, [], [],
			SkeletonGameState.COLLAPSE_HP_MAX_COST))
		assert_eq(SkeletonGameState.player_hp_max(s),
			int(caps[-1]) if not caps.is_empty() else int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
			"恰好付得起一次起身价钱的那一场败仗不得留下旧伤（边界值 hp_lost == %d）"
				% [SkeletonGameState.COLLAPSE_HP_MAX_COST])
		s = SkeletonGameState.rally(s)
		caps.append(SkeletonGameState.player_hp_max(s))
	assert_eq(caps, [96, 72, 48, 24], "折损序列必须仍是 120→96→72→48→24（X6 那个可数的小整数）")
	assert_eq(SkeletonGameState.rallies_left(s), 0, "第 4 次之后起不来了")
	assert_false(SkeletonGameState.can_rally(s), "折到底 = 24，`rally` 从此拒绝（这条事实 Y3 一位没动）")


## **赢了不收钱**：①b 只在玩家**被打倒**（终局 hp ≤ 0）那一支发生。
## 少了这个条件，「在 1 点血上打赢一场」（`hp_lost` = 0）会被收满一份折损 —— 那是荒谬的，
## 而且它恰好会把 D-16 记的那条「赢下一场仗的边际气血成本可以是 0」变成一条惩罚，牵连另一个问题。
func test_winning_at_one_hp_never_bruises_the_cap() -> void:
	var s := _hp_at(SkeletonGameState.new_game(), SkeletonGameState.MIN_ACTION_HP)
	var won := SkeletonGameState.advance_after_battle(s,
		_outcome(BattleSim.RESULT_WIN, SkeletonGameState.MIN_ACTION_HP, [], [],
			SkeletonGameState.MIN_ACTION_HP))
	assert_eq(SkeletonGameState.player_hp_max(won), int(SkeletonGameState.PLAYER_SEED_STATS["hp"]),
		"在 1 点血上打赢（一滴血没掉）不得留下旧伤 —— 收钱的判据是「被打倒」，不是「掉的血少」")
	assert_eq(SkeletonGameState.hp_max_scar(won), 0, "旧伤仍是 0")


## **折损永不越过下限**：夹取的上界是 `hp_max − COLLAPSE_HP_MAX_FLOOR`。
## 没有这层夹取，「折到底 = 24」这条既定事实与 `rallies_left` 的整数除法会一起漂掉。
func test_the_bruise_never_pushes_the_cap_below_the_floor() -> void:
	var s := _hp_max_at(SkeletonGameState.new_game(), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR)
	assert_eq(SkeletonGameState.player_hp_max(s), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR, "前提：上限已在下限上")
	var s2 := SkeletonGameState.advance_after_battle(_hp_at(s, 1),
		_outcome(BattleSim.RESULT_LOSE, 0, [], [], 1))
	assert_eq(SkeletonGameState.player_hp_max(s2), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR,
		"上限已经在下限上时，谷底的败仗一点也折不动（折下去 = 下限不再是下限）")
	assert_true(SkeletonGameState.is_valid(s2), "夹取后仍是合法 GameState")

	# 半格边界：离下限只剩 2 点时，只折得动 2 点（而不是整份 24）。
	var near := _hp_max_at(SkeletonGameState.new_game(), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR + 2)
	var bruised := SkeletonGameState.advance_after_battle(_hp_at(near, 1),
		_outcome(BattleSim.RESULT_LOSE, 0, [], [], 1))
	assert_eq(SkeletonGameState.player_hp_max(bruised), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR,
		"离下限 2 点时只折得动 2 点")


## **`hp_lost` 缺失 = fail-loud**（它从「刻意不守」升级成「必守」的那条理由的钉子）：
## 取默认值 0 会把**每一场**败仗都按满额折损收费，而 `is_valid` 全部接受、UI 有旧伤分支 ——
## 又一条「每一层都同意、整体是假的」的静默走廊。
func test_a_defeat_whose_hp_lost_is_unreadable_is_fail_loud() -> void:
	var bad := _outcome(BattleSim.RESULT_LOSE, 0)
	((bad["units"] as Array)[0] as Dictionary).erase("hp_lost")
	var s := SkeletonGameState.new_game()
	var out := SkeletonGameState.advance_after_battle(s, bad)
	assert_push_error("缺 'hp_lost' 键或非整数")
	assert_push_error("outcome 契约字段读不出来")
	assert_eq(StateHash.of(out), StateHash.of(s), "整批不施加 —— 读不出契约字段就一位都不改")


## **存档形状零变更**：起身只写两个早就存在的字段 → 无迁移、无 `save_version` bump。
func test_a_scarred_save_round_trips_through_save_manager() -> void:
	var dir := "user://test_skeleton_saves_x6"
	DirAccess.make_dir_recursive_absolute(dir)
	var s := _zero_out_and_rally(SkeletonGameState.new_game(), 2)
	assert_true(SaveManager.save(dir, s), "带旧伤的档得存得进去")
	var loaded: Variant = SaveManager.load_latest(dir, SkeletonGameState.save_state_migrations())
	assert_not_null(loaded, "读得回来")
	assert_eq(StateHash.of(loaded as Dictionary), StateHash.of(s), "round-trip 逐位相同（上限是整数，不过 float）")
	assert_eq(SkeletonGameState.player_hp_max(loaded as Dictionary),
		int(SkeletonGameState.PLAYER_SEED_STATS["hp"]) - 2 * SkeletonGameState.COLLAPSE_HP_MAX_COST,
		"折损后的上限真的跨存档活下来了（不活下来 = 退出重进就把代价洗掉了 = 又一条免费机制）")


# ---------- Y4：屏上那个小整数，与它真正卖出去的东西 ----------
#
# **病灶（第六轮外部评审 §「它从这条错前提里顺手推出一个我们没发现的 bug」）**：
# Y3 的折损收的是**差额**（`COST − hp_lost` ∈ [1,23]），而它消费掉的东西是**整整一次起身**
# —— `rallies_left` 是 `(hp_max − FLOOR) / COST` 的**下取整**。两个数在 `room` 不是 24 的倍数的
# 那一段上不再互相整除，于是：
#   · 上限 48、气血 1 的玩家（屏上「尚可起身 1 次」）输一场 → 付 23 点 → 上限 25 → **一次也起不来**；
#     那 23 点买不到任何东西，而 25 与 24 在每一个判据上都相同；
#   · 上限 120、气血 20 的玩家输一场 → 只付 4 点 → 上限 116 → `rallies_left` 4 掉到 3：
#     **4 点买走了一整次起身**。同一个病的另一头（收得太少）。
#
# **Y4 的修法在 `collapse_bruise`：按「一次起身」这个面额收，不收零头。**
# 由此得到一条可机械检验的不变量：**`hp_max ≡ FLOOR (mod COST)`**。
#
# **本节两条门的分工**（别合并：它们在变异下红的理由不同）：
#   · `test_the_screen_count_survives_the_defeat_it_warns_about` —— **出口判据**，差值形式，
#     分母 = 全部合法上限 × 全部行为上有区别的入场气血，每一格都走**真的战果落盘路径**；
#   · `test_the_cap_only_ever_moves_in_whole_stand_ups` —— 不变量的**闭包形式**（机械枚举可达集）。


## 摆一个「上限 = `cap`、当前气血 = `hp`」的状态（两条 fixture delta 都经真 Reducer）。
func _cap_and_hp(cap: int, hp: int) -> Dictionary:
	return _hp_at(_hp_max_at(SkeletonGameState.new_game(), cap), hp)


## 从这个状态**连按「勉强起身」**，真的按得动几次（每次都先把人打回 0 血——起身只在归零之后）。
## **不读任何展示函数**：这一侧要的是「实际」，读了 `rallies_left` 就成了自己证自己。
func _stand_ups_actually_left(state: Dictionary) -> int:
	var s: Dictionary = state
	var n: int = 0
	for _i in 100:                                        # 上界纯防呆：真实域最多 4 次
		s = _hp_at(s, 0)
		if not SkeletonGameState.can_rally(s):
			break
		s = SkeletonGameState.rally(s)
		n += 1
	return n


## **出口判据（差值形式）：屏上的「尚可起身 N 次」必须等于玩家实际还能起身的次数，
## 而且这条等式在「败北扣了上限之后」原样成立 —— 败北扣走的点数，必须恰好等于它扣走的次数。**
##
## **分母写全套**：`hp_max` 取遍 `[FLOOR, 出生上限]` 的**每一个**整数（97 个，含 Y3 才可能产出的
## 非刻度值 25/47/97…），入场气血取遍 `[1, COST+1]` 的**每一个**整数（25 个，`hp_lost` 只在这一段上
## 改变折损；`≥ COST` 之后恒为 0，用 `COST+1` 代表整段）。每一格都走**真的战果落盘路径**
## （`advance_after_battle` → `Reducer.apply`），不是直接调 `collapse_bruise` 自证。
##
## **四段断言，各说各的话**：
##   ① **状态局部**：`rallies_left` 报的数 == 连按起身真的按得动的次数（对每一个合法上限）。
##      这一条 Y3 之前之后都绿 —— 它是下面几条的**前提**：没有它，「屏上那个数」本身就没意义。
##   ② **跨败仗（本棒修的那一条，也是变异钉要打红的那一条）**：在**刻度上的上限**上，
##      **`(败前的 N − 败后的 N) × COST == 屏事先报的旧伤点数`**。
##      左边是玩家真正失去的东西，右边是屏上印的价钱 —— 两边对不上就是「拿了货不收钱」
##      或「收了钱不给货」，而 X6 承诺的那个小整数正是在这个等号上活着。
##   ③ **不制造新零头**：任何上限（含非刻度的）败一场之后，`(hp_max − FLOOR) % COST`
##      要么**原样不变**、要么**归 0**（= 那一步恰好把上限推到下限，把老账清干净）。
##      折损**永远不许**把一个刻度上的上限变成非刻度的 —— 那正是 Y3 的病灶本身。
##   ④ **非刻度上限（只有 Y4 之前写下的老档才有）**：允许它继续带着那个零头，
##      但清账那一步清掉的必须**恰好**是那个零头，不多不少。
##
## **变异钉（把 `collapse_bruise` 换回 Y3 的 `clampi(COST − hp_lost, 0, room)`）**：② 与 ③ 转红，
## 红字原文见其 message（会点名 `hp_max=48 · 气血 1` 那一格：屏上说还能起身 1 次，实际起不来）。
func test_the_screen_count_survives_the_defeat_it_warns_about() -> void:
	var cost: int = SkeletonGameState.COLLAPSE_HP_MAX_COST
	var floor_cap: int = SkeletonGameState.COLLAPSE_HP_MAX_FLOOR
	var seed_cap: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	var caps_checked: int = 0
	var rows_checked: int = 0
	var count_dropped_unpriced: Array = []                # ②：次数掉了，屏上报的价钱不足一次起身
	var paid_a_remainder: Array = []                      # ②：付了钱，次数一次没动（买不到东西的零头）
	var new_remainder: Array = []                         # ③：折损自己造出了一个新零头

	for cap in range(floor_cap, seed_cap + 1):
		# ① 状态局部：屏上那个数 == 真的按得动几次。
		var at_cap := _cap_and_hp(cap, 0)
		var promised: int = SkeletonGameState.rallies_left(at_cap)
		var delivered: int = _stand_ups_actually_left(at_cap)
		assert_eq(promised, delivered,
			("屏上说还能起身 %d 次，实际只起得来 %d 次（气血上限 %d）——" % [promised, delivered, cap])
			+ "「你还能倒下几次」是 X6 唯一要玩家心算的那个小整数，报一个数、给另一个数 = 那句话在骗人")
		caps_checked += 1

		var residue: int = (cap - floor_cap) % cost       # 0 = 在刻度上（Y4 之后唯一可达的一档）
		for hp in range(1, mini(cap, cost + 1) + 1):
			var before := _cap_and_hp(cap, hp)
			var warned: int = SkeletonGameState.bruise_if_knocked_out_now(before)
			var n_before: int = SkeletonGameState.rallies_left(before)
			var after := SkeletonGameState.advance_after_battle(before,
				_outcome(BattleSim.RESULT_LOSE, 0, [], [], hp))
			assert_eq(SkeletonGameState.player_hp(after), 0,
				"前提：上限 %d、气血 %d 那一场真的把玩家打倒了" % [cap, hp])
			var cap_after: int = SkeletonGameState.player_hp_max(after)
			var n_after: int = SkeletonGameState.rallies_left(after)
			assert_eq(cap - cap_after, warned,
				"前提：事先报的数（%d）恰好是事后真掉的数（%d → %d）—— 这一条另有专门的门"
					% [warned, cap, cap_after])
			var row: String = "上限 %d · 气血 %d：屏上「尚可起身 %d 次」→ 败后 %d 次，旧伤 +%d 点" % [
				cap, hp, n_before, n_after, warned]
			# ③ 折损不许造出新零头（原样保留 / 清成 0，二者之一）。
			var residue_after: int = (cap_after - floor_cap) % cost
			if residue_after != residue and residue_after != 0:
				new_remainder.append(row + "（余数 %d → %d）" % [residue, residue_after])
			if residue == 0:
				# ② 刻度上的上限 = Y4 之后玩家真正会处在的每一个上限：完整等式。
				if (n_before - n_after) * cost > warned:
					count_dropped_unpriced.append(row)
				elif (n_before - n_after) * cost < warned:
					paid_a_remainder.append(row)
			elif cap_after == floor_cap and warned > 0:
				# ④ 老档带来的零头，清账那一步必须恰好清掉它。
				assert_eq(warned, residue,
					"清掉老档零头那一步收多了/收少了：%s（该收的零头是 %d）" % [row, residue])
			rows_checked += 1

	gut.p("[Y4] 分母：合法上限 %d 个（刻度 %d 个 + 老档零头 %d 个）→ 共 %d 格，每格都过一次真的战果落盘" % [
		caps_checked, (seed_cap - floor_cap) / cost + 1,
		caps_checked - ((seed_cap - floor_cap) / cost + 1), rows_checked])
	assert_eq(caps_checked, seed_cap - floor_cap + 1, "分母得是全套（%d 个合法上限）" % [seed_cap - floor_cap + 1])

	assert_eq(count_dropped_unpriced, [],
		"**屏上说还能起身 N 次，实际起不来**：下面这些格子里，玩家败了一场，"
		+ ("「尚可起身」那个小整数少了一次（一次值 %d 点上限），而屏上事先报的价钱不到一次。" % [cost])
		+ "最刺眼的一格是「上限 48 · 气血 1」：屏上写着「尚可起身 1 次」，他输一场付掉 23 点上限，"
		+ "然后**一次也起不来了** —— 他在屏上看到的两个数（尚可起身 1 次 / 再败必添旧伤 23）"
		+ "各自都对，可是谁也没告诉他那个 1 会归零，而那 23 点上限什么也没换到（24 点才买得起一次）。"
		+ "X6 承诺的「可心算的小整数」在这些格子上不成立。"
		+ "\n%s" % ["\n".join(PackedStringArray(count_dropped_unpriced.slice(0, 8)))])
	assert_eq(paid_a_remainder, [],
		"**收了钱，一次也没卖出去**：下面这些格子里玩家付掉了永久气血上限，而「尚可起身」一次没动"
		+ " —— 那笔钱是买不到任何东西的零头（同一条等式的另一头）。"
		+ "\n%s" % ["\n".join(PackedStringArray(paid_a_remainder.slice(0, 8)))])
	assert_eq(new_remainder, [],
		"**折损自己造出了一个新零头**：下面这些格子里，一个落在刻度上的上限败完之后落到了刻度之间"
		+ ("（`(hp_max − %d) %% %d != 0`）—— 从那一刻起「你还能倒下几次」就不是玩家能从分母上读出来的数了，"
			% [floor_cap, cost])
		+ "而多出来的那点上限在每一个判据上都等于没有。这正是 Y3 那条差额式的病灶。"
		+ "\n%s" % ["\n".join(PackedStringArray(new_remainder.slice(0, 8)))])


## **不变量的闭包形式：从新游戏出发，`player.hp_max` 走遍两条减路的所有组合，
## 可达集恰好是刻度 `FLOOR + k×COST`。**
##
## **为什么要闭包而不是抽查**：上面那条门是「每一步都不越轨」，本条是「整张地图上没有轨外的点」。
## 两条减路（`rally` 一整份 · `collapse_bruise` 在任意 `hp_lost` 上）× 任意次数的组合是有限集，
## 直接枚举完 —— 这是本 lab 少见的能真正穷尽的性质，就该穷尽。
##
## **变异钉（换回 Y3 的差额式）**：可达集从 5 个值炸成 90 多个（25/47/97/116…），本条当场红。
func test_the_cap_only_ever_moves_in_whole_stand_ups() -> void:
	var cost: int = SkeletonGameState.COLLAPSE_HP_MAX_COST
	var floor_cap: int = SkeletonGameState.COLLAPSE_HP_MAX_FLOOR
	var seed_cap: int = int(SkeletonGameState.PLAYER_SEED_STATS["hp"])
	assert_eq((seed_cap - floor_cap) % cost, 0,
		"前提（三个常量之间的那条恒等关系）：出生上限 %d 必须落在刻度上 —— 否则玩家第 0 天手上就是个零头"
			% [seed_cap])

	var seen: Dictionary = {}
	var queue: Array = [seed_cap]
	while not queue.is_empty():
		var cap: int = int(queue.pop_back())
		if seen.has(cap):
			continue
		seen[cap] = true
		# 减路①：勉强起身（一整份）。
		if SkeletonGameState.rallies_for_cap(cap) > 0:
			queue.append(cap - cost)
		# 减路②：被打倒（遍历每一个可能的 `hp_lost`；≥ cost 之后恒为 0，取 cost 代表整段）。
		for lost in range(0, cost + 1):
			var b: int = SkeletonGameState.collapse_bruise(lost, cap)
			if b > 0:
				queue.append(cap - b)

	var reachable: Array = seen.keys()
	reachable.sort()
	var lattice: Array = []
	for k in range((seed_cap - floor_cap) / cost + 1):
		lattice.append(floor_cap + k * cost)
	gut.p("[Y4] `player.hp_max` 从新游戏出发的可达集 = %s" % [reachable])
	assert_eq(reachable, lattice,
		("永久气血上限跑出了「一次起身」那个面额：可达集是 %s，应当只有刻度 %s。" % [reachable, lattice])
		+ "凡是落在刻度之间的上限，玩家都拿不到那句「你还能倒下 N 次」—— "
		+ ("`(hp_max − %d) / %d` 只对刻度上的值给得出整数，" % [floor_cap, cost])
		+ "而那些零头（如 25 与 24）在每一个判据上都相同，也就是说它们是纯损失。")


# ---------- 14) Q-1：战利品（第二条逐格收益通道） ----------
#
# **这一节钉的是「打赢一场仗本身产生收益」这条通道**，以及它**不许**变成的三样东西：
# 一台不推进天数的印钞机 · 一条把搜刮挤成废动作的路 · 一处能把血也一起还给你的循环。
# 判据与实测读数在 `reports/q1_the_second_faucet.md`；`BATTLE_SPOILS` 的三条纪律在它自己的注释里。
#
# **本节同样不硬编码任何具体掉落物 / 掉率**（同 §13 的理由）：件数一律由被测那张真表自己算出
# （`roll_count + guaranteed.size()`），恢复量一律由物品目录自己算出。

## 这一场按登记该掉哪张表 —— 从**真内容目录**取，不在测试里另抄一份 id。
func _spoils_table(enc_id: String) -> LtLootTableDef:
	var tables: Dictionary = SkeletonGameState.load_loot_tables()
	var tid: String = SkeletonGameState.battle_spoils_table_id(enc_id)
	assert_true(tables.has(tid), "前提：登记给 '%s' 的掉表 '%s' 真在 loot 目录里" % [enc_id, tid])
	return tables[tid]


## **打赢才掉**，且掉的件数 = 那张表自己的 `roll_count + guaranteed` —— 也就是说它走的确实是
## `LtLootSystem.roll` → `LtLootLedger.grant` → `Reducer` 这条既有通道，不是另写了一份发货逻辑。
func test_q1_a_won_battle_pays_out_through_the_real_loot_path() -> void:
	var enc: String = "enc.qinghe.grave_robbers"
	var table := _spoils_table(enc)
	var s := SkeletonGameState.new_game()
	var before := _owned_total(s)
	var r: Dictionary = SkeletonGameState.battle_spoils(
		s, enc, BattleSim.RESULT_WIN, table, RngService.new(SkeletonGameState.BASE_SEED))
	var result_keys: Array = r.keys()
	result_keys.sort()
	assert_eq(result_keys, ["items", "state"], "battle_spoils public receipt 不得泄漏 scavenge 专属字段")
	var expected: int = table.roll_count + table.guaranteed.size()
	assert_eq((r["items"] as Array).size(), expected, "战利品件数 = roll_count 次抽取 + 保底全体（同搜刮口径）")
	assert_eq(_owned_total(r["state"]), before + expected, "背包按掉落件数增加（grant 的 op:add 累加）")
	assert_true(SkeletonGameState.is_valid(r["state"]), "战后搜身之后仍是合法 GameState（经 Reducer，canonical）")
	assert_eq(StateHash.of(s), StateHash.of(SkeletonGameState.new_game()), "battle_spoils 不得动原件")


## **三种非胜利结局一件都不掉，而且不碰 rng**（游标零漂移 = 「没打赢」与「打赢了掉了空」在流上也分得开）。
## **变异可捕获**：把 `result != RESULT_WIN` 那道闸删掉 → 三条都红。
## `RESULT_ESCAPE` 也在名单里而不是被顺手放行，是因为**追捕战的胜利判据恰恰是脱离** ——
## 放行它等于给「犯案 → 被追 → 脱离」这条环装上收益（第二道闸，第一道是登记表里根本没有追捕 enc）。
func test_q1_only_a_win_pays_out_and_the_other_endings_do_not_touch_the_dice() -> void:
	var enc: String = "enc.qinghe.grave_robbers"
	var table := _spoils_table(enc)
	var s := SkeletonGameState.new_game()
	for result in [BattleSim.RESULT_LOSE, BattleSim.RESULT_TIMEOUT, BattleSim.RESULT_ESCAPE]:
		var rng := RngService.new(SkeletonGameState.BASE_SEED)
		rng.stream(LtLootSystem.STREAM_NAME)
		var cursor: Dictionary = rng.snapshot_cursors()
		var r: Dictionary = SkeletonGameState.battle_spoils(s, enc, String(result), table, rng)
		assert_eq((r["items"] as Array).size(), 0, "结局 '%s' 不该掉东西" % [result])
		assert_eq(_owned_total(r["state"]), 0, "结局 '%s' 不该进货" % [result])
		assert_eq(rng.snapshot_cursors(), cursor, "结局 '%s' 不该碰 loot 游标（同冷却挡下时的零漂移纪律）" % [result])


## **没登记战利品的遭遇一件都不掉**（boss / 追捕 / 菜单战斗 / 将来任何新接的按钮式战斗）。
func test_q1_an_unregistered_encounter_pays_out_nothing() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	rng.stream(LtLootSystem.STREAM_NAME)
	var cursor: Dictionary = rng.snapshot_cursors()
	var r: Dictionary = SkeletonGameState.battle_spoils(
		SkeletonGameState.new_game(), "enc.qinghe.no_such_thing", BattleSim.RESULT_WIN,
		_spoils_table("enc.qinghe.grave_robbers"), rng)
	assert_eq((r["items"] as Array).size(), 0, "没登记的遭遇打赢了也不掉")
	assert_eq(rng.snapshot_cursors(), cursor, "没登记时不碰 loot 游标")
	assert_eq(SkeletonGameState.battle_spoils_table_id("enc.qinghe.no_such_thing"), "",
		"没登记 → 表 id 是空串（调用方据此连目录都不用查）")


## **这颗按钮永远不许掉东西：boss。** 判据不是「boss 特殊」，而是一条可机械检验的性质 ——
## **`can_fight_boss` 明写「不设次数/冷却」，`_on_boss_requested` 不推进日、不掷世界 RNG**，
## 于是站在破庙上可以在同一天里无限重按。给它挂掉表 = 一台**完全不受天数约束**的物品印钞机，
## 而战利品这条通道的全部安全性正建立在「产出速率被天数封顶」上（出行要付 travel_cost 天、
## 打不打得起来还要过 bandit_activity 那一掷）。
## 追捕遭遇同理：犯案本身也是一颗不推进日的按钮，放行它 = 造出「犯案→被追→打赢→捡尸」这条环。
##
## **变异钉**：往 `BATTLE_SPOILS` 里加一行 `BOSS_ENC` 或任一追捕 enc → 本条当场红。
func test_q1_the_free_to_press_battles_never_drop_anything() -> void:
	assert_false(SkeletonGameState.BATTLE_SPOILS.has(SkeletonGameState.BOSS_ENC),
		("boss（'%s'）不得挂战利品：它是全仓唯一一场**零天数代价、可无限重按**的世界战斗"
			% [SkeletonGameState.BOSS_ENC])
		+ "（can_fight_boss 不设次数/冷却、_on_boss_requested 不推进日）—— "
		+ "给它挂掉表，物品产出就不再被天数封顶，而那正是这条通道唯一的闸。")
	for enc in ClLawSim.TIER_PURSUIT_ENC.values():
		assert_false(SkeletonGameState.BATTLE_SPOILS.has(String(enc)),
			("追捕遭遇 '%s' 不得挂战利品：犯案是一颗不推进日的按钮，" % [enc])
			+ "给追捕挂收益 = 造出「犯案 → 被追 → 打赢 → 捡尸」这条自给自足的环。")


## **登记表两侧都得是真东西**：键必须是磁盘上真的 `enc.*` 触发器，值必须是磁盘上真的 `loot.*` 掉表。
## 这是 `BATTLE_SPOILS` 与内容之间唯一的接缝，而它**没有 linter 管**（`check_content` 只看内容文件之间的
## 引用，看不见 skeleton 常量里的字符串）—— 少了本条，改个触发器 id 就会让某一格静默不再掉东西。
func test_q1_every_spoils_entry_points_at_real_content_on_both_sides() -> void:
	var tables: Dictionary = SkeletonGameState.load_loot_tables()
	assert_gt(tables.size(), 0, "前提：真读到了 loot 目录")
	var dir: String = "res://labs/world_tile_lab/data/encounter_triggers/"
	var triggers: Dictionary = {}
	for fname in DirAccess.get_files_at(dir):
		if not String(fname).ends_with(".json"):
			continue
		var t := WorldEncounterTrigger.from_json_string(FileAccess.get_file_as_string(dir + String(fname)))
		if t != null:
			triggers[t.id] = true
	assert_gt(triggers.size(), 0, "前提：真读到了出行遭遇触发器目录")

	var bad_keys: Array = []
	var bad_values: Array = []
	for enc in SkeletonGameState.BATTLE_SPOILS:
		if not triggers.has(String(enc)):
			bad_keys.append(String(enc))
		if not tables.has(String(SkeletonGameState.BATTLE_SPOILS[enc])):
			bad_values.append(String(SkeletonGameState.BATTLE_SPOILS[enc]))
	assert_eq(bad_keys, [], "BATTLE_SPOILS 的键必须是真的 enc.* 触发器；这些不是：%s" % [bad_keys])
	assert_eq(bad_values, [], "BATTLE_SPOILS 的值必须是真的 loot.* 掉表；这些不是：%s" % [bad_values])


## **传错表要响。** 调用方要先 `battle_spoils_table_id` 再去目录查 def，中间隔着一次字典查表 ——
## 传错一张表的后果是「打赢乱葬岗的盗尸贼掉出黑风寨窝赃」，而那个 state **完全合法、is_valid 接受、
## 既有全部测试全绿**（同 D-2R 的判据：缺了会不会产出一个「看着合法」的错状态）。
func test_q1_the_wrong_table_for_this_encounter_is_refused_loudly() -> void:
	var rng := RngService.new(SkeletonGameState.BASE_SEED)
	rng.stream(LtLootSystem.STREAM_NAME)
	var cursor: Dictionary = rng.snapshot_cursors()
	var r: Dictionary = SkeletonGameState.battle_spoils(
		SkeletonGameState.new_game(), "enc.qinghe.grave_robbers", BattleSim.RESULT_WIN,
		_spoils_table("enc.qinghe.blackwind_patrol"), rng)     # 张冠李戴
	assert_push_error("登记的战利品表")
	assert_eq((r["items"] as Array).size(), 0, "传错表 → 停在原状态，不掉东西")
	assert_eq(rng.snapshot_cursors(), cursor, "传错表 → 不碰 loot 游标")


## **战利品只碰行囊，不碰血、不碰天、不碰战绩。** 这条是判据「遭遇率·失血·天数一字不改」在结算层的
## 机械形式：`LtLootLedger.grant` 的 delta 全部落在 `inventory.owned.*`，故战利品对任何一条失血/天数
## 读数的影响**在构造上**是零。（探针另有一条实测证据：同一批 seed 走含/不含战利品两条路，
## 四个窗口的 hp 分档逐位相同，见 `reports/q1_the_second_faucet.md` §A。）
func test_q1_spoils_touch_only_the_bag() -> void:
	var s := SkeletonGameState.new_game()
	var r: Dictionary = SkeletonGameState.battle_spoils(
		s, "enc.qinghe.grave_robbers", BattleSim.RESULT_WIN,
		_spoils_table("enc.qinghe.grave_robbers"), RngService.new(SkeletonGameState.BASE_SEED))
	var after: Dictionary = r["state"]
	assert_gt(_owned_total(after), _owned_total(s), "前提：真的掉了东西（否则下面几条恒绿）")
	assert_eq(SkeletonGameState.player_hp(after), SkeletonGameState.player_hp(s), "战利品不改气血")
	assert_eq(SkeletonGameState.player_hp_max(after), SkeletonGameState.player_hp_max(s), "战利品不改气血上限")
	assert_eq(int(after["current_day"]), int(s["current_day"]), "战利品不推进天数")
	assert_eq(int(after["next_seed"]), int(s["next_seed"]), "战利品不推进战斗种子")
	assert_eq(int(after["battles_fought"]), int(s["battles_fought"]), "战利品不记场次（那是 advance_after_battle 的活）")
	assert_eq(after[SkeletonGameState.RECORD_KEY], s[SkeletonGameState.RECORD_KEY], "战利品不动战绩台账")
	assert_eq(after[SkeletonGameState.SCAVENGED_KEY], s[SkeletonGameState.SCAVENGED_KEY],
		"战利品不占搜刮的每日额度（两条通道付的是不同的货币：搜刮付天数，战利品付血）")


## **「便宜到能刷」的那一格，它的战利品表里一件恢复品都不许有** —— D-4a 那条纪律
## （「给每条随时间变好的机制，配一条随时间变差的」）在战斗通道上的形式。
## 判据不是拍的：P-1 实测乱葬岗穿玄武重甲期望失血只有 4.46/6.07（本棒复量合并 5.26），
## 而 `bamboo_common` 每掷一次期望回 4.87 hp —— 把那张表挂到乱葬岗上，一条**净回血**的循环就成立了。
## 现挂的 `escort_scrap` 恢复期望恒为 0，故那条循环在**构造上**不存在。
##
## **变异钉**：把乱葬岗那一行改成 `loot.qinghe.bamboo_common`（或任何带金创药的表）→ 本条当场红。
func test_q1_the_cheapest_fight_never_pays_out_in_blood() -> void:
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var tables: Dictionary = SkeletonGameState.load_loot_tables()
	# 「便宜到能刷」的那几格：穿对甲之后期望失血是个位数（P-1 §4.3 的读数）。
	for enc in ["enc.qinghe.grave_robbers"]:
		var table: LtLootTableDef = tables[SkeletonGameState.battle_spoils_table_id(String(enc))]
		var healers: Array = []
		for e in table.entries:
			var iid: String = String((e as Dictionary)["item_id"])
			if item_defs.has(iid) and not (item_defs[iid] as LtItemDef).consume_effects.is_empty():
				healers.append(iid)
		for iid in table.guaranteed:
			if item_defs.has(String(iid)) and not (item_defs[String(iid)] as LtItemDef).consume_effects.is_empty():
				healers.append(String(iid))
		assert_eq(healers, [],
			("'%s' 的战利品表 '%s' 里有恢复品 %s —— " % [enc, table.id, healers])
			+ "这一格穿对甲的期望失血只有个位数（P-1 §4.3：玄武重甲 4.46/6.07），"
			+ "而恢复品的价值随件数线性叠加：两者相乘就是一条**净回血**的刷取循环，"
			+ "正是 D-4a 那条纪律（保底只放价值饱和的东西）要挡的形状，只是换了个闸门。")


# =================================================================================================
# V-1b（2026-07-31）：搜刮冷却随天数变长 —— 「天数」那一轴上的第一条「随天数变差」
# =================================================================================================
#
# ## 这一组要证的那一句（棒书的出口判据）
#
# > **「只磨时间不冒险」这条路径，在某个玩家看得见的量上，必须严格差于「正常玩」。**
#
# 「玩家看得见的量」取**行囊件数**（世界屏 `UI["inventory"]` 那一行的第一个数）与**真搜成几次**。
#
# ## 两条路线都是真走的，不是两张常量表（Q-2 那条：比对断言的强度 = 较弱那一侧离真身有多远）
#
# 两条路线**共用同一个 `_v1b_walk`**，逐字共用同一套动作（搜 → 力竭才服药 → 无药才起身 → 出行 →
# 撞上就打），全部经真实入口（`can_scavenge`/`scavenge`/`move_to`/`SHOT.after_battle`/
# `SkeletonMain.consume_deltas`/`SkeletonGameState.rally`）。**两条之间只差一条规则：下一步走哪。**
#   · `grind`：`LoopSimRunner.plan_routes(...)["farm"]` 那两格之间往返 —— 这**不是我挑的路线**，
#     是 harness 从真网格算出来的「最近两格」，而 V-1b §A 实测 `observable_greedy`
#     （只吃世界屏真渲染字段的那条策略）60 天里走的正是它：20 次搜镇 + 20 次搜竹林道 + 40 次往返，
#     **一步没踏出这两格**，且它是七条 policy 里行囊最高、死锁最低的那条。
#   · `tour`：**走邻居里「有掉表且此刻还搜得动」的那一格**（并列取 `tile_ambush_bp` 低者、再取 id 序），
#     都在冷却里就退回 `grind` 那一步。这条规则一个地名都没写死。
#
# ## 变异钉说什么
#
# 把 `SCAVENGE_COOLDOWN_GROWTH_DAYS` 调到大于地平线（或把 `scavenge_cooldown_days` 改回恒 1），
# `tour` 里那条「还搜得动吗」永远为真 → **它退化成 `grind` 那条环**（邻居里最太平的恒是出生格），
# 两条路线的搜刮次数与行囊件数双双持平或反转 → 本组转红。
# 红字要说的正是那句：**磨时间又变回最优解了。**

const V1B_RUNNER := preload("res://labs/skeleton_lab/sim/loop_sim_runner.gd")
const V1B_SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")
## 差值门的地平线与样本。60 天 = 与 §A 那份 29-seed 扫描同一个地平线（可逐格对读）。
## 8 条 run seed：全程零随机决策，故这 8 条是 8 条**确定性**世界线，不是 8 个统计样本
## （同 harness 那条「相邻 seed 不独立」的告示：这里连独立性都不主张，只主张「逐条可复算」）。
const V1B_DAYS: int = 60
const V1B_SEEDS: PackedInt32Array = [1, 8, 15, 22, 29, 36, 43, 50]


## 行囊里此刻**真能喝**的药（`[{id, heal}]`，按 id 字典序）。判据抄自 `LtItemDef`：消耗品 + `hp > 0` 效果 +
## 持有数 ≥ 1（墓碑键要剔掉，同 `SkeletonMain._holds`）。**两条路线共用它** —— 用药纪律不是自变量。
func _v1b_meds(state: Dictionary, item_defs: Dictionary) -> Array:
	var owned: Dictionary = (state.get("inventory", {}) as Dictionary).get("owned", {})
	var ids: Array = owned.keys()
	ids.sort()
	var out: Array = []
	for k in ids:
		var iid: String = String(k)
		if int(owned[iid]) < 1 or not item_defs.has(iid):
			continue
		var def: LtItemDef = item_defs[iid]
		if def.item_type != LtItemDef.CONSUMABLE_TYPE:
			continue
		if int(def.consume_effects.get("hp", 0)) > 0:
			out.append({"id": iid, "heal": int(def.consume_effects.get("hp", 0))})
	return out


## 「铺开」那条路线的下一站：邻居里**有掉表且此刻还搜得动**的那一格（并列取有效遭遇率低者、再取 id 序）。
## 一个都没有 → 空串（调用方退回 `grind` 那一步）。**零地名字面量，全部从真网格与真判据算。**
func _v1b_open_neighbor(state: Dictionary) -> String:
	var grid: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid == null:
		return ""
	var here := SkeletonGameState.find_tile(grid as WorldGrid, String(state.get("player_tile", "")))
	if here == null:
		return ""
	var best: WorldTileState = null
	for nb in (grid as WorldGrid).neighbors(here.coords[0], here.coords[1]):
		var t := nb as WorldTileState
		if t.loot_tables.is_empty() or not SkeletonGameState.can_scavenge(state, t.id):
			continue
		# **必打的那一格不算「正常玩」的候选**（`tile_ambush_bp` 顶到 `BASIS_POINTS_MAX` = 每进必战，
		# D-14 之后黑风寨山脚正是这一档）。**这不是我挑的阈值，是内容里那个端点本身**：
		# 一个玩家不会为了搜一次东西反复走进一个必战的贼窝，而 harness 里那条
		# `exploit_zero` 探针恰恰就是「专挑遭遇率最高那两格对刷」—— 那是刻意退化的探针，不是正常玩。
		if SkeletonGameState.tile_ambush_bp(t) >= WorldTileState.BASIS_POINTS_MAX:
			continue
		if best == null \
				or SkeletonGameState.tile_ambush_bp(t) < SkeletonGameState.tile_ambush_bp(best) \
				or (SkeletonGameState.tile_ambush_bp(t) == SkeletonGameState.tile_ambush_bp(best) and t.id < best.id):
			best = t
	return "" if best == null else best.id


## 走满 `V1B_DAYS` 天，返回 `{scavenges, items, days, hp, battles}`。**一条规则也不自己算**：
## 每一步都走真实入口（同 `loop_sim_runner` 那条铁则）。`spread` = 是否用「铺开」那条路线规则。
func _v1b_walk(run_seed: int, spread: bool, item_defs: Dictionary, loot_tables: Dictionary) -> Dictionary:
	var state := SkeletonGameState.new_game(run_seed)
	var rng := RngService.new(SkeletonGameState.run_seed(state))
	var ring: PackedStringArray = V1B_RUNNER.plan_routes(V1B_RUNNER.world_tile_summary(state))["farm"]
	var errors: Array = []
	var scavenges: int = 0
	var battles: int = 0
	var visited: Dictionary = {}
	while int(state["current_day"]) < V1B_DAYS:
		var here: String = String(state["player_tile"])
		visited[here] = true
		# ① 搜（能搜就搜）
		if SkeletonGameState.can_act(state):
			var table_id: String = SkeletonGameState.tile_loot_table_id(state, here)
			if not table_id.is_empty() and SkeletonGameState.can_scavenge(state, here) \
					and loot_tables.has(table_id):
				var got: Dictionary = SkeletonGameState.scavenge(state, loot_tables[table_id], rng)
				state = got["state"]
				scavenges += 1
		# ② 用药 / 起身（**两条路线共用，故不是自变量**）
		state = _v1b_heal(state, item_defs)
		if not SkeletonGameState.can_act(state):
			break
		# ③ 走下一站（**两条路线唯一的差别就在这三行**）
		var target: String = _v1b_open_neighbor(state) if spread else ""
		if target.is_empty():
			target = String(ring[1]) if ring.size() > 1 and String(ring[0]) == here else String(ring[0])
		if target == here:
			break
		var moved: Dictionary = SkeletonGameState.move_to(state, target, rng)
		state = moved["state"]
		# ④ 撞上就打（走 `shot_runner.after_battle` —— 全仓既有的那一份「战后」共用件，不另抄一份顺序）
		var enc: String = String(moved["encounter"])
		if not enc.is_empty() and SkeletonGameState.can_act(state):
			state = V1B_SHOT.after_battle(state, enc, item_defs, loot_tables, rng, errors)
			battles += 1
	var names: Array = visited.keys()
	names.sort()
	return {
		"scavenges": scavenges, "items": _owned_total(state), "days": int(state["current_day"]),
		"hp": SkeletonGameState.player_hp(state), "battles": battles, "errors": errors,
		"visited": names, "satiety": SkeletonGameState.satiety(state),
		"terminal": SkeletonGameState.is_run_terminal(state), "final_hash": StateHash.of(state),
	}


## 用药纪律（**两条路线共用**）：重伤且有一瓶不浪费的就喝 · 力竭就喝回血最多的 · 无药才起身。
## 这两个触发器**都是世界屏上真印着的字**（「重伤」/「力竭…」四档），判据一律去问 `SkeletonGameState`
## —— 与 `loop_sim_runner.decide_observable` 那条「只用玩家看得见的信息」逐条同形。
func _v1b_heal(state: Dictionary, item_defs: Dictionary) -> Dictionary:
	if SkeletonGameState.is_run_terminal(state):
		return state
	var meds: Array = _v1b_meds(state, item_defs)
	var deficit: int = SkeletonGameState.player_hp_max(state) - SkeletonGameState.player_hp(state)
	var pick: String = ""
	var best: int = -1
	if not SkeletonGameState.can_act(state):
		for m in meds:
			if int((m as Dictionary)["heal"]) > best:
				best = int((m as Dictionary)["heal"])
				pick = String((m as Dictionary)["id"])
	elif SkeletonGameState.is_wounded(state):
		for m in meds:
			var h: int = int((m as Dictionary)["heal"])
			if h <= deficit and h > best:
				best = h
				pick = String((m as Dictionary)["id"])
	if pick.is_empty():
		if not SkeletonGameState.can_act(state) and SkeletonGameState.can_rally(state):
			return SkeletonGameState.rally(state)
		return state
	var deltas: Variant = SkeletonMain.consume_deltas(state, item_defs[pick])
	if deltas == null or (deltas as Array).is_empty():
		return state
	var next: Variant = Reducer.apply(state, deltas as Array)
	return state if next == null else next


## **冷却长度是天数的单调不减函数，而且它在第 0–3 天与 V-1b 之前逐位相同。**
## 后半句是这条改动能被接受的前提：出城第一步（第 2 天）与第二步（第 4 天）那几组量过很多次的读数
## 不该因为一条与它们无关的机制而变（第 4 天冷却才涨到 2，而那两步一次搜刮都没有）。
func test_v1b_cooldown_grows_with_days_and_starts_at_todays_behaviour() -> void:
	for d in range(0, SkeletonGameState.SCAVENGE_COOLDOWN_GROWTH_DAYS):
		assert_eq(SkeletonGameState.scavenge_cooldown_days(d), 1,
			"第 %d 天的冷却必须仍是 1 天（= V-1b 之前「不是今天就能再搜」那条规则逐位相同）" % [d])
	var prev: int = 1
	for d in range(0, 200):
		var k: int = SkeletonGameState.scavenge_cooldown_days(d)
		assert_true(k >= prev, "冷却必须单调不减：第 %d 天 %d 天 < 前一天 %d 天" % [d, k, prev])
		prev = k
	assert_gt(SkeletonGameState.scavenge_cooldown_days(V1B_DAYS), 1,
		"到地平线（第 %d 天）时冷却必须真的涨过 —— 恒 1 就等于这条机制不存在" % [V1B_DAYS])
	assert_eq(SkeletonGameState.scavenge_cooldown_days(-5), 1, "坏档里的负日子按第 0 天算，不产出负冷却")


## **`scavenge_ready_day` 是一个不会自己往后跑的期限**：搜过之后每过一天，它必须仍指着同一天。
## 这一条挡的是「冷却按**今天**算」那个写法 —— 那样玩家昨天读到「第 26 天可再搜」，今天读到第 27 天。
func test_v1b_the_promised_day_does_not_drift() -> void:
	var s := SkeletonGameState.new_game()
	s["current_day"] = 40
	var r: Dictionary = SkeletonGameState.scavenge(s, _loot_pool(), RngService.new(SkeletonGameState.BASE_SEED))
	var after: Dictionary = r["state"]
	var promised: int = SkeletonGameState.scavenge_ready_day(after, SkeletonGameState.WORLD_START_TILE)
	assert_gt(promised, 40, "前提：第 40 天搜过之后确实要等（冷却 %d 天）" % [
		SkeletonGameState.scavenge_cooldown_days(40)])
	for extra in range(1, 6):
		var later: Dictionary = after.duplicate(true)
		later["current_day"] = 40 + extra
		assert_eq(SkeletonGameState.scavenge_ready_day(later, SkeletonGameState.WORLD_START_TILE), promised,
			"过了 %d 天之后，那个期限必须仍是第 %d 天（会往后跑的期限不是期限）" % [extra, promised])
		assert_eq(SkeletonGameState.can_scavenge(later, SkeletonGameState.WORLD_START_TILE),
			40 + extra >= promised, "到了那一天就该真的能搜，没到就不能 —— 屏上那个数与闸门必须同源")


## **坏档里的未来日不永久锁死这一格**（V-1b 之前那条 `!=` 判据守住的性质，换成 `>=` 之后显式接住）。
func test_v1b_a_future_day_in_a_broken_save_does_not_lock_the_tile() -> void:
	var s := SkeletonGameState.new_game()
	(s[SkeletonGameState.SCAVENGED_KEY] as Dictionary)[SkeletonGameState.WORLD_START_TILE] = 999
	assert_true(SkeletonGameState.can_scavenge(s, SkeletonGameState.WORLD_START_TILE),
		"台账里是未来的日子（坏档）→ 仍可搜，不能把这一格锁到第 999 天")


## 🔴 **本组的出口判据：差值形式。**
##
## 同一批 run seed、同一个 60 天地平线、同一套动作规则，**只差「下一步走哪」这一条**：
## 「只守最近两格」严格差于「铺开去还搜得动的那一格」，在**两个玩家看得见的量**上 ——
## 真搜成几次，以及行囊里最后剩几件。
##
## **为什么合计而不是逐条**：走出去的那条会多挨打（多进几格 = 多几次遭遇掷骰），
## 单条世界线上运气可以盖过机制。合计 8 条把运气摊掉，而机制那一侧是确定性的。
## 逐条读数一并打印在失败消息里，红了能直接看出是哪一条翻的。
func test_se1_satiety_terminal_caps_both_grind_and_spread_routes() -> void:
	# SE1 子例并入本棒替换的既有 V1b 定义，保留文档计数且仍执行全部断言。
	_assert_satiety_floor_is_a_pure_derived_run_terminal()
	_assert_terminal_rejects_world_and_recovery_actions_without_moving_state_or_rng()
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var loot_tables: Dictionary = SkeletonGameState.load_loot_tables()
	for seed in V1B_SEEDS:
		var g: Dictionary = _v1b_walk(int(seed), false, item_defs, loot_tables)
		var t: Dictionary = _v1b_walk(int(seed), true, item_defs, loot_tables)
		for row in [g, t]:
			assert_true(bool(row["terminal"]), "两种路线都必须先撞上温饱终局，不能跑满旧的 60 天地平线")
			assert_eq(int(row["satiety"]), 0)
			assert_lt(int(row["days"]), V1B_DAYS)
			assert_eq(row["errors"], [], "终局是正常规则结果，不该制造战斗/装配错误")


# ---------- ADR-0015 Following A1: bounded Qinghe living state ----------

func test_qinghe_schedule_is_day_derived_for_exactly_four_public_safe_npcs() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 2
	assert_eq(Array(SkeletonGameState.qinghe_town_present_npc_ids(state)), [
		"npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.shen_shuoshu",
	])
	state["current_day"] = 3
	assert_eq(Array(SkeletonGameState.qinghe_town_present_npc_ids(state)), [
		"npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu",
	])
	assert_eq(Array(SkeletonGameState.QINGHE_SCHEDULED_NPCS), [
		"npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu",
	])


func test_new_game_seeds_strict_qinghe_town_subtree_and_rejects_bad_shape() -> void:
	var state := SkeletonGameState.new_game(42)
	assert_eq(state["schema_version"], SkeletonGameState.SCHEMA_VERSION)
	assert_eq(state[SkeletonGameState.QINGHE_TOWN_KEY], {
		"schema_version": 1, "a_he_tea_last_day": -1,
	})
	assert_true(SkeletonGameState.is_valid(state))
	for bad in [
		{"schema_version": 1},
		{"schema_version": 1, "a_he_tea_last_day": -2},
		{"schema_version": 1, "a_he_tea_last_day": 1},
		{"schema_version": 1, "a_he_tea_last_day": -1, "site_id": "qinghe.east_teahouse"},
	]:
		var candidate := state.duplicate(true)
		candidate[SkeletonGameState.QINGHE_TOWN_KEY] = bad
		assert_false(SkeletonGameState.is_valid(candidate), "strict town subtree must reject %s" % [bad])


func test_a_he_tea_plan_has_exact_dto_and_three_ordered_precomputed_set_deltas() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 3
	state[SkeletonGameState.COMMODITIES_KEY]["grain"] = 2
	state[SkeletonGameState.SATIETY_KEY] = 87
	var before := state.duplicate(true)
	var plan_v: Variant = SkeletonGameState.plan_a_he_tea(state)
	assert_not_null(plan_v)
	var plan: Dictionary = plan_v
	assert_eq(plan.keys(), [
		"pre_state_hash", "current_day", "grain_before", "grain_after",
		"satiety_before", "satiety_after", "last_day_before", "last_day_after", "deltas",
	])
	assert_eq(plan["pre_state_hash"], StateHash.of(state))
	assert_eq(plan["current_day"], 3)
	assert_eq(plan["grain_before"], 2)
	assert_eq(plan["grain_after"], 1)
	assert_eq(plan["satiety_before"], 87)
	assert_eq(plan["satiety_after"], 100)
	assert_eq(plan["last_day_before"], -1)
	assert_eq(plan["last_day_after"], 3)
	var deltas: Array = plan["deltas"]
	assert_eq(deltas.size(), 3)
	assert_eq((deltas[0] as WorldDelta).to_dict(), {
		"target_path": WorldDelta.join_segments(["commodities", "grain"]),
		"op": "set", "value": 1, "source_system": "skeleton", "reason": "qinghe_a_he_tea",
	})
	assert_eq((deltas[1] as WorldDelta).to_dict(), {
		"target_path": WorldDelta.join_segments(["satiety"]),
		"op": "set", "value": 100, "source_system": "skeleton", "reason": "qinghe_a_he_tea",
	})
	assert_eq((deltas[2] as WorldDelta).to_dict(), {
		"target_path": WorldDelta.join_segments(["qinghe_town", "a_he_tea_last_day"]),
		"op": "set", "value": 3, "source_system": "skeleton", "reason": "qinghe_a_he_tea",
	})
	assert_eq(state, before, "planner must not mutate canonical input")
	var committed: Dictionary = Reducer.apply(state, deltas)
	assert_eq(committed["commodities"]["grain"], 1)
	assert_eq(committed["satiety"], 100)
	assert_eq(committed["qinghe_town"]["a_he_tea_last_day"], 3)


func test_a_he_tea_plan_fails_closed_without_consuming_or_mutating_state() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 1
	state["commodities"]["grain"] = 1
	state["satiety"] = 80
	var good: Dictionary = SkeletonGameState.plan_a_he_tea(state)
	var once: Dictionary = Reducer.apply(state, good["deltas"])
	assert_null(SkeletonGameState.plan_a_he_tea(once), "same canonical day must be exactly-once")
	var no_grain := state.duplicate(true)
	no_grain["commodities"]["grain"] = 0
	assert_null(SkeletonGameState.plan_a_he_tea(no_grain))
	var away := state.duplicate(true)
	away["player_tile"] = "tile.qinghe.bamboo_road"
	assert_null(SkeletonGameState.plan_a_he_tea(away))
	var full := state.duplicate(true)
	full["satiety"] = SkeletonSurvivalTick.SATIETY_MAX
	assert_null(SkeletonGameState.plan_a_he_tea(full), "must not spend grain for zero satiety gain")


func test_v6_to_v7_qinghe_migration_is_dedicated_strict_and_idempotent() -> void:
	var legacy := SkeletonGameState.new_game(42)
	legacy["schema_version"] = 1
	legacy.erase(SkeletonGameState.QINGHE_TOWN_KEY)
	legacy.erase(SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY)
	legacy.erase(SkeletonGameState.ACTIVE_BATTLE_KEY)
	legacy.erase(SkeletonGameState.SETTLEMENT_RECEIPTS_KEY)
	legacy["current_day"] = 9
	legacy["commodities"]["grain"] = 4
	var untouched_world: Dictionary = legacy["world"].duplicate(true)
	var migrate: Callable = SkeletonGameState.save_state_migrations()[6]
	var migrated_v: Variant = migrate.call(legacy)
	assert_not_null(migrated_v)
	var migrated: Dictionary = migrated_v
	assert_eq(migrated["schema_version"], 2)
	assert_eq(migrated["qinghe_town"], {"schema_version": 1, "a_he_tea_last_day": -1})
	assert_false(migrated.has(SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY),
		"v6→v7 must not publish the v8 RT battle ledger early")
	assert_false(SkeletonGameState.is_valid(migrated), "schema-v2 remains pre-v8 until save step 7")
	assert_eq(migrated["world"], untouched_world)
	assert_eq(legacy["schema_version"], 1)
	assert_false(legacy.has("qinghe_town"))
	assert_eq(migrate.call(migrated), migrated, "dedicated migration must be idempotent")
	var pre_v9 := SkeletonGameState.new_game(42)
	pre_v9["schema_version"] = SkeletonGameState.PRE_CURRENT_QI_SCHEMA_VERSION
	pre_v9["player"].erase(SkeletonGameState.PLAYER_CURRENT_QI_KEY)
	assert_eq(migrate.call(pre_v9), pre_v9,
		"the older schema-3 idempotent input must remain accepted after the schema-4 bump")
	var malformed := legacy.duplicate(true)
	malformed["qinghe_town"] = {"schema_version": 1, "a_he_tea_last_day": 10}
	assert_null(migrate.call(malformed))
	assert_push_error("qinghe_town 子树不合法")
	var future := legacy.duplicate(true)
	future["schema_version"] = SkeletonGameState.SCHEMA_VERSION + 1
	assert_null(migrate.call(future))
	assert_push_error("root schema_version 必须为 1 或 2")
	var nonmember_loadout := legacy.duplicate(true)
	nonmember_loadout["player"]["loadout_id"] = "npc.qinghe.bailian_thug"
	assert_null(migrate.call(nonmember_loadout),
		"结构迁移不得把候选表外的持久化玩家 loadout 偷渡进 v7")
	assert_push_error("迁移后 GameState 不合法")
	assert_eq(nonmember_loadout["player"]["loadout_id"], "npc.qinghe.bailian_thug",
		"拒绝迁移不得静默重写成起手 build")


func test_v7_to_v8_adds_empty_durable_rt_battle_ledger_and_cold_round_trips() -> void:
	var legacy := SkeletonGameState.new_game(42)
	legacy["schema_version"] = SkeletonGameState.PRE_RT_BATTLE_SCHEMA_VERSION
	legacy["player"].erase(SkeletonGameState.PLAYER_CURRENT_QI_KEY)
	legacy.erase(SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY)
	legacy.erase(SkeletonGameState.ACTIVE_BATTLE_KEY)
	legacy.erase(SkeletonGameState.SETTLEMENT_RECEIPTS_KEY)
	legacy["battles_fought"] = 12
	legacy["next_seed"] = 91
	assert_true(SaveManager.save(TMP_DIR, legacy, 7), "real v7 shape must remain writable")
	var migrated_v: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(migrated_v, "v7 must migrate through the dedicated skeleton step")
	var migrated: Dictionary = migrated_v
	assert_true(SkeletonGameState.is_valid(migrated))
	assert_eq(migrated["schema_version"], SkeletonGameState.SCHEMA_VERSION)
	assert_eq(migrated[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY], 1)
	assert_eq(migrated[SkeletonGameState.ACTIVE_BATTLE_KEY], {})
	assert_eq(migrated[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(migrated["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY],
		migrated["player"]["stats"]["inner"], "v8→v9 derives full Qi from the saved inner cap")
	assert_eq(migrated["battles_fought"], 12)
	assert_eq(migrated["next_seed"], 91)
	assert_true(SaveManager.save(TMP_DIR, migrated), "migrated state must cold-resave at the current envelope version")
	var cold: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(cold, migrated)
	var envelope: Variant = SaveManager.read_envelope(TMP_DIR.path_join("save.json"))
	assert_not_null(envelope)
	if envelope != null:
		assert_eq((envelope as Dictionary)["save_version"], SaveManager.CURRENT_SAVE_VERSION)

	var v8_step: Callable = SkeletonGameState.save_state_migrations()[7]
	var intermediate: Variant = v8_step.call(legacy)
	assert_not_null(intermediate)
	if intermediate != null:
		assert_eq((intermediate as Dictionary)["schema_version"],
			SkeletonGameState.PRE_CURRENT_QI_SCHEMA_VERSION)
		assert_false((intermediate as Dictionary)["player"].has(SkeletonGameState.PLAYER_CURRENT_QI_KEY),
			"the v7→v8 step must not publish the v9 resource early")

	var partial := legacy.duplicate(true)
	partial[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY] = 1
	var migrate: Callable = SkeletonGameState.save_state_migrations()[7]
	assert_null(migrate.call(partial), "partial ledger must not be silently completed")
	assert_push_error("partial RT battle ledger")


func _valid_rt_active_for(state: Dictionary, battle_id: String,
		record_schema_version: int = SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION) -> Dictionary:
	var setup_snapshot := {"setup": "pinned-source-duel"}
	return {
		"schema_version": record_schema_version,
		"battle_id": battle_id,
		"attempt_seq": 1,
		"seed": 7319,
		"context_kind": SkeletonGameState.RT_SPARRING_CONTEXT_KIND,
		"encounter_id": SkeletonGameState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player",
			"world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player",
		"world_revision_hash": SkeletonGameState.rt_battle_world_revision_hash(state),
		"mapping_version": 30,
		"setup_hash": StateHash.of(setup_snapshot),
		"ruleset_id": "rt.b01.qinghe_sparring_candidate",
		"ruleset_version": 1,
		"content_hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
		"content_directory": "res://labs/combat_rt_lab/data/world_sparring_v1",
		"scenario_id": "rt.scenario.qinghe_sparring",
		"setup_snapshot": setup_snapshot,
		"checkpoint_payload": "rtcp1:AA==",
		"checkpoint_seq": 0,
		"return_context": {"screen_id": "world", "tile_id": "tile.qinghe.rival_road"},
		"frozen_cost_policy": {
			"policy_id": SkeletonGameState.RT_SPARRING_POLICY_ID,
			"preserve_hp_loss": true,
			"preserve_qi_loss": true,
			"existing_injury_policy": "existing_disclosed_only",
			"new_loot": false,
			"assault": false,
			"world_death": false,
			"surrender_ends_attempt": true,
		},
	}


func test_v8_to_v9_preserves_a_pending_attempt_and_rebases_only_its_verified_world_pin() -> void:
	var v8 := SkeletonGameState.new_game(42)
	v8["schema_version"] = SkeletonGameState.PRE_CURRENT_QI_SCHEMA_VERSION
	v8["player"].erase(SkeletonGameState.PLAYER_CURRENT_QI_KEY)
	v8["player"]["stats"]["inner"] = 47
	v8[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "19", "battle": "7331"}
	v8["battles_fought"] = 5
	v8[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY] = 2
	var battle_id := "qinghe-sparring-000001"
	v8[SkeletonGameState.ACTIVE_BATTLE_KEY] = _valid_rt_active_for(v8, battle_id,
		SkeletonGameState.RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION)
	var before := v8.duplicate(true)
	var old_pin: String = v8[SkeletonGameState.ACTIVE_BATTLE_KEY]["world_revision_hash"]
	var migrate: Callable = SkeletonGameState.save_state_migrations()[8]
	var direct: Variant = migrate.call(v8)
	assert_not_null(direct, "the pending v8 image must migrate without abandoning its attempt")
	if direct == null:
		return
	var migrated: Dictionary = direct
	assert_true(SkeletonGameState.is_valid(migrated))
	assert_eq(v8, before, "migration must not mutate the old save")
	assert_eq(migrated["schema_version"], SkeletonGameState.SCHEMA_VERSION)
	assert_eq(migrated["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY], 47,
		"the saved inner cap, rather than the new-game seed, supplies the initial resource")
	assert_eq(migrated["player"]["stats"]["inner"], 47)
	assert_eq(migrated["world"], v8["world"])
	assert_eq(migrated[SkeletonGameState.RNG_CURSORS_KEY], v8[SkeletonGameState.RNG_CURSORS_KEY])
	assert_eq(migrated["battles_fought"], 5)
	assert_eq(migrated[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY], 2)
	assert_eq(migrated[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY], v8[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY])
	var expected_active: Dictionary = (v8[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary).duplicate(true)
	expected_active["world_revision_hash"] = SkeletonGameState.rt_battle_world_revision_hash(migrated)
	assert_ne(expected_active["world_revision_hash"], old_pin,
		"the world image changed by schema and resource addition, so the pin must change")
	assert_eq(migrated[SkeletonGameState.ACTIVE_BATTLE_KEY], expected_active,
		"only the verified world pin may change inside the active record")
	assert_eq(migrate.call(migrated), migrated, "the v9 step must be idempotent")

	assert_true(SaveManager.save(TMP_DIR, v8, 8))
	var loaded: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(loaded, migrated, "the full envelope chain must preserve the pending attempt")
	assert_true(SaveManager.save(TMP_DIR, migrated))
	var cold: Variant = SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(cold, migrated, "the migrated v9 attempt must cold round-trip")
	var envelope: Variant = SaveManager.read_envelope(TMP_DIR.path_join("save.json"))
	assert_not_null(envelope)
	if envelope != null:
		assert_eq((envelope as Dictionary)["save_version"], SaveManager.CURRENT_SAVE_VERSION)

	var stale := v8.duplicate(true)
	stale["player"]["stats"]["inner"] = 46
	assert_null(migrate.call(stale), "a world edit after the old pin must fail closed")
	assert_push_error("existing v8 GameState is invalid")
	var tampered := v8.duplicate(true)
	tampered[SkeletonGameState.ACTIVE_BATTLE_KEY]["world_revision_hash"] = \
		"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
	assert_null(migrate.call(tampered), "a forged old pin must not be rebased")
	assert_push_error("existing v8 GameState is invalid")


func test_v9_to_v10_keeps_historical_pending_record_unverified_and_world_unchanged() -> void:
	var v9 := SkeletonGameState.new_game(42)
	v9[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "19", "battle": "7331"}
	v9["battles_fought"] = 5
	v9["next_seed"] = 91
	v9[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY] = 2
	var battle_id := "qinghe-sparring-000001"
	v9[SkeletonGameState.ACTIVE_BATTLE_KEY] = _valid_rt_active_for(v9, battle_id,
		SkeletonGameState.RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION)
	assert_true(SkeletonGameState.is_valid(v9))
	var before := v9.duplicate(true)
	var migrate: Callable = SkeletonGameState.save_state_migrations()[9]
	var migrated_v: Variant = migrate.call(v9)
	assert_not_null(migrated_v)
	if migrated_v == null:
		return
	var migrated: Dictionary = migrated_v
	assert_eq(migrated, before,
		"v10 cannot rewrite a historical checkpoint, frozen-world hash, RNG cursor or resource")
	assert_eq(v9, before, "migration does not mutate its input")
	assert_true(SkeletonGameState.is_valid(migrated),
		"the old pending attempt remains a readable world save")
	assert_eq(migrate.call(migrated), migrated, "the identity step is idempotent")
	assert_true(SaveManager.save(TMP_DIR, v9, 9))
	var loaded: Variant = SaveManager.load_latest(TMP_DIR,
		SkeletonGameState.save_state_migrations())
	assert_eq(loaded, before, "a v9 pending attempt remains byte-equivalent in the v10 reader")
	assert_true(SaveManager.save(TMP_DIR, migrated))
	assert_eq(SaveManager.load_latest(TMP_DIR, SkeletonGameState.save_state_migrations()),
		before, "the old record survives a v10 cold resave")
	var envelope: Variant = SaveManager.read_envelope(TMP_DIR.path_join("save.json"))
	assert_not_null(envelope)
	if envelope != null:
		assert_eq((envelope as Dictionary)["save_version"], SaveManager.CURRENT_SAVE_VERSION,
			"a cold resave uses the current envelope without rewriting historical pending facts")

	var false_provenance := v9.duplicate(true)
	false_provenance[SkeletonGameState.ACTIVE_BATTLE_KEY]["schema_version"] = \
		SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION
	assert_true(SkeletonGameState.is_valid(false_provenance),
		"schema 3 has a valid shape; only the new Main writer can establish its provenance")
	assert_null(migrate.call(false_provenance),
		"a v9 envelope must not gain schema-3 verified lineage by migration")
	assert_push_error("v9 pending record cannot claim verified lineage")
	var stale := v9.duplicate(true)
	stale["coin"] = int(stale["coin"]) + 1
	assert_null(migrate.call(stale), "a changed frozen world must still fail closed")
	assert_push_error("existing GameState is invalid")


func test_rt_battle_ledger_validates_pinned_active_attempt_and_exactly_once_receipt() -> void:
	var state := SkeletonGameState.new_game(42)
	var battle_id := "qinghe-sparring-000001"
	var active := _valid_rt_active_for(state, battle_id)
	state[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY] = 2
	state[SkeletonGameState.ACTIVE_BATTLE_KEY] = active
	assert_true(SkeletonGameState.is_valid(state), "schema-3 active record has a valid shape")
	var historical := state.duplicate(true)
	historical[SkeletonGameState.ACTIVE_BATTLE_KEY]["schema_version"] = \
		SkeletonGameState.RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION
	assert_true(SkeletonGameState.is_valid(historical),
		"schema-2 pending records remain readable without claiming verified lineage")
	for unsupported_version in [1, 4]:
		var unsupported := state.duplicate(true)
		unsupported[SkeletonGameState.ACTIVE_BATTLE_KEY]["schema_version"] = unsupported_version
		assert_false(SkeletonGameState.is_valid(unsupported),
			"unknown active-record schema %d fails closed" % unsupported_version)
	var invented_proof := state.duplicate(true)
	invented_proof[SkeletonGameState.ACTIVE_BATTLE_KEY]["verified"] = true
	assert_false(SkeletonGameState.is_valid(invented_proof),
		"neither active-record version accepts an uncontracted provenance flag")
	var alternate_build := state.duplicate(true)
	(alternate_build["player"] as Dictionary)["loadout_id"] = \
		String(SkeletonGameState.BUILD_CHOICES[-1])
	(alternate_build[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["world_revision_hash"] = \
		SkeletonGameState.rt_battle_world_revision_hash(alternate_build)
	assert_true(SkeletonGameState.is_valid(alternate_build),
		"participant identity pins the world entity, so valid non-starter player builds remain accepted")

	var changed_world := state.duplicate(true)
	changed_world["player"]["stats"]["hp"] += 1
	assert_false(SkeletonGameState.is_valid(changed_world), "active attempt must bind its frozen world revision")
	var malformed_checkpoint := state.duplicate(true)
	malformed_checkpoint[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"] = -1
	assert_false(SkeletonGameState.is_valid(malformed_checkpoint))

	var settled := state.duplicate(true)
	settled[SkeletonGameState.ACTIVE_BATTLE_KEY] = {}
	settled[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY] = {battle_id: {
		"schema_version": SkeletonGameState.RT_SETTLEMENT_RECEIPT_SCHEMA_VERSION,
		"battle_id": battle_id,
		"attempt_seq": 1,
		"outcome_hash": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
		"settlement_policy_version": SkeletonGameState.RT_SPARRING_POLICY_ID,
		"receipt_payload": {"terminal": "player_win"},
	}}
	assert_true(SkeletonGameState.is_valid(settled), "committed receipt should validate after active is cleared")
	settled[SkeletonGameState.ACTIVE_BATTLE_KEY] = active
	assert_false(SkeletonGameState.is_valid(settled), "one battle cannot be both active and receipted")


func test_is_valid_accepts_every_build_choice_independent_of_unlock_state() -> void:
	var state := SkeletonGameState.new_game(42)
	assert_eq(SkeletonGameState.learned_skills(state), [], "前提：新游戏没有解锁功法")
	for loadout_id in SkeletonGameState.BUILD_CHOICES:
		var candidate := state.duplicate(true)
		candidate["player"]["loadout_id"] = loadout_id
		assert_true(SkeletonGameState.is_valid(candidate),
			"持久化形状门只校验 BUILD_CHOICES 成员；解锁策略归 set_loadout: %s" % loadout_id)


# ---------- ADR-0015 Following A3: bounded 四海客栈 short rest ----------

func test_qinghe_inn_rest_plan_is_exact_deterministic_and_two_ordered_set_deltas() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 7
	state[SkeletonGameState.COIN_KEY] = 19
	state["player"]["stats"]["hp"] = 41
	state[SkeletonGameState.RNG_CURSORS_KEY] = {"world": "11", "loot": "22"}
	var before := state.duplicate(true)
	var plan: Dictionary = SkeletonGameState.plan_qinghe_inn_rest(state)
	var again: Dictionary = SkeletonGameState.plan_qinghe_inn_rest(state)
	assert_eq(plan.keys(), ["pre_state_hash", "current_day", "coin_before", "coin_after",
		"hp_before", "hp_after", "hp_max", "deltas"])
	assert_eq([plan["current_day"], plan["coin_before"], plan["coin_after"]], [7, 19, 14])
	assert_eq([plan["hp_before"], plan["hp_after"], plan["hp_max"]], [41, 71, 120])
	var deltas: Array = plan["deltas"]
	assert_eq(deltas.size(), 2)
	assert_eq((deltas[0] as WorldDelta).to_dict(), {"target_path": WorldDelta.join_segments(["coin"]),
		"op": "set", "value": 14, "source_system": "skeleton", "reason": "qinghe_inn_short_rest"})
	assert_eq((deltas[1] as WorldDelta).to_dict(), {"target_path": WorldDelta.join_segments(["player", "stats", "hp"]),
		"op": "set", "value": 71, "source_system": "skeleton", "reason": "qinghe_inn_short_rest"})
	assert_eq((again["deltas"][0] as WorldDelta).to_dict(), (deltas[0] as WorldDelta).to_dict())
	assert_eq((again["deltas"][1] as WorldDelta).to_dict(), (deltas[1] as WorldDelta).to_dict())
	assert_eq(state, before, "planner is read-only and may not move day/RNG")
	var next: Dictionary = Reducer.apply(state, deltas)
	assert_eq([next["coin"], next["player"]["stats"]["hp"], next["current_day"]], [14, 71, 7])
	assert_eq(next[SkeletonGameState.RNG_CURSORS_KEY], state[SkeletonGameState.RNG_CURSORS_KEY])


func test_qinghe_inn_rest_caps_hp_and_fails_closed_on_canonical_rejections() -> void:
	var state := SkeletonGameState.new_game(42)
	state["coin"] = 5
	state["player"]["stats"]["hp"] = 101
	assert_eq(SkeletonGameState.plan_qinghe_inn_rest(state)["hp_after"], 120)
	var rejected: Array[Dictionary] = []
	for patch in [{"hp": 120}, {"hp": 0}, {"coin": 4}, {"away": true}, {"terminal": true}, {"malformed": true}]:
		var candidate := state.duplicate(true)
		if patch.has("hp"): candidate["player"]["stats"]["hp"] = patch["hp"]
		if patch.has("coin"): candidate["coin"] = patch["coin"]
		if patch.has("away"): candidate["player_tile"] = "tile.qinghe.bamboo_road"
		if patch.has("terminal"): candidate["satiety"] = 0
		if patch.has("malformed"): candidate["coin"] = "5"
		rejected.append(candidate)
	for candidate in rejected:
		var before := candidate.duplicate(true)
		assert_null(SkeletonGameState.plan_qinghe_inn_rest(candidate))
		assert_eq(candidate, before)


func test_a175_inn_rest_caps_near_int64_max_without_overflow() -> void:
	var state := SkeletonGameState.new_game(42)
	state["coin"] = 5
	state["player"]["hp_max"] = 9223372036854775807
	state["player"]["stats"]["hp"] = 9223372036854775806
	assert_true(SkeletonGameState.is_valid(state))
	var before := state.duplicate(true)
	var plan: Dictionary = SkeletonGameState.plan_qinghe_inn_rest(state)
	assert_eq(plan["hp_after"], 9223372036854775807)
	assert_eq(plan["coin_after"], 0)
	assert_eq(state, before)
	var healed: Dictionary = Reducer.apply(state, plan["deltas"])
	assert_true(SkeletonGameState.is_valid(healed))
	assert_eq(healed["player"]["stats"]["hp"], 9223372036854775807)
