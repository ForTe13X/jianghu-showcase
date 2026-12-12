extends GutTest
## WorldGrid 单测（world_tile_lab WT2）。覆盖：
##   1) 装配 fail-loud（非 WorldTileState 元素 / 坐标越界 / 坐标重复）；
##   2) 查询宽松（tile_at/neighbors 缺 = null/剔除，不报错——同 TagRegistry/BattleView 查表惯例）；
##   3) neighbors 边界剔除（角落/边缘 tile 少于 4 邻）+ 固定遍历顺序；
##   4) all_tiles 按坐标数值序（非字符串序）；
##   5) 可见度四档提升语义（rank / promote_visibility 单调不降 / visibility_promotion_delta）。

func _tile(id: String, x: int, y: int) -> WorldTileState:
	return WorldTileState.from_dict({"id": id, "terrain": "plain", "coords": [x, y]})


# ---------- 装配 fail-loud ----------

func test_from_tiles_basic() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.x", 1, 1), _tile("tile.a.y", 2, 2)])
	assert_not_null(g)
	assert_eq(g.tile_at(1, 1).id, "tile.a.x")
	assert_eq(g.tile_at(2, 2).id, "tile.a.y")


func test_from_tiles_empty() -> void:
	var g := WorldGrid.from_tiles([])
	assert_not_null(g)
	assert_eq(g.all_tiles(), [])


func test_non_worldtilestate_element_rejected() -> void:
	assert_null(WorldGrid.from_tiles([{"id": "not_a_tile"}]))
	assert_push_error("必须是 WorldTileState")


func test_duplicate_coords_rejected() -> void:
	assert_null(WorldGrid.from_tiles([_tile("tile.a.x", 3, 3), _tile("tile.a.y", 3, 3)]))
	assert_push_error("重复")


func test_out_of_bounds_x_rejected() -> void:
	assert_null(WorldGrid.from_tiles([_tile("tile.a.x", WorldGrid.GRID_WIDTH, 0)]))
	assert_push_error("越界")


func test_out_of_bounds_y_rejected() -> void:
	assert_null(WorldGrid.from_tiles([_tile("tile.a.x", 0, WorldGrid.GRID_HEIGHT)]))
	assert_push_error("越界")


func test_max_valid_coords_accepted() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.x", WorldGrid.GRID_WIDTH - 1, WorldGrid.GRID_HEIGHT - 1)])
	assert_not_null(g)


# ---------- 查询宽松 ----------

func test_tile_at_miss_returns_null() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.x", 1, 1)])
	assert_null(g.tile_at(5, 5), "未装配坐标应返回 null，不报错")


func test_tile_at_out_of_range_returns_null() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.x", 1, 1)])
	assert_null(g.tile_at(-1, 0), "负坐标应返回 null，不报错")
	assert_null(g.tile_at(0, 999), "越界坐标应返回 null，不报错")


# ---------- neighbors ----------

func test_neighbors_interior_full_and_ordered() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.c", 5, 5), _tile("tile.a.e", 6, 5), _tile("tile.a.s", 5, 6),
		_tile("tile.a.w", 4, 5), _tile("tile.a.n", 5, 4),
	])
	var ids: Array = []
	for t in g.neighbors(5, 5):
		ids.append(t.id)
	assert_eq(ids, ["tile.a.e", "tile.a.s", "tile.a.w", "tile.a.n"], "固定遍历顺序（东南西北，非语义朝向）")


func test_neighbors_corner_excludes_out_of_bounds() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.c", 0, 0), _tile("tile.a.e", 1, 0), _tile("tile.a.s", 0, 1),
	])
	assert_eq(g.neighbors(0, 0).size(), 2, "角落只剩东、南两个网格内方向")


func test_neighbors_excludes_unpopulated_in_range() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.c", 5, 5)])
	assert_eq(g.neighbors(5, 5), [], "范围内但未装配的邻居应被剔除，非返回空 tile")


# ---------- all_tiles ----------

func test_all_tiles_sorted_by_numeric_coords() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.b", 10, 2), _tile("tile.a.a", 2, 5), _tile("tile.a.c", 2, 1),
	])
	var ids: Array = []
	for t in g.all_tiles():
		ids.append(t.id)
	assert_eq(ids, ["tile.a.c", "tile.a.a", "tile.a.b"], "按 (x,y) 数值序，非字符串序（x=2 应排在 x=10 前）")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(WorldGrid.new() is RefCounted)


# ---------- 可见度四档提升语义 ----------

func test_visibility_rank_order() -> void:
	assert_eq(WorldGrid.visibility_rank("unknown"), 0)
	assert_eq(WorldGrid.visibility_rank("rough"), 1)
	assert_eq(WorldGrid.visibility_rank("known"), 2)
	assert_eq(WorldGrid.visibility_rank("insight"), 3)


func test_visibility_rank_unknown_enum_rejected() -> void:
	assert_eq(WorldGrid.visibility_rank("clear"), -1)
	assert_push_error("未知可见度")


func test_promote_visibility_upgrades() -> void:
	assert_eq(WorldGrid.promote_visibility("unknown", "known"), "known")
	assert_eq(WorldGrid.promote_visibility("rough", "insight"), "insight")


func test_promote_visibility_never_downgrades() -> void:
	assert_eq(WorldGrid.promote_visibility("known", "rough"), "known", "不因低档提议倒退")
	assert_eq(WorldGrid.promote_visibility("insight", "unknown"), "insight")


func test_promote_visibility_equal_is_noop() -> void:
	assert_eq(WorldGrid.promote_visibility("known", "known"), "known")


func test_promote_visibility_bad_enum_rejected() -> void:
	assert_eq(WorldGrid.promote_visibility("known", "clear"), "")
	assert_push_error("未知可见度")


func test_visibility_promotion_delta_upgrades() -> void:
	var d := WorldGrid.visibility_promotion_delta("tile.qinghe.bamboo_road", "unknown", "known", "scout", "high_ground_scouted")
	assert_not_null(d)
	assert_eq(d.target_path, "world.tiles./tile.qinghe.bamboo_road/.visibility")
	assert_eq(d.op, "set")
	assert_eq(d.value, "known")
	assert_eq(d.source_system, "scout")
	assert_eq(d.reason, "high_ground_scouted")


func test_visibility_promotion_delta_noop_when_not_higher() -> void:
	assert_null(WorldGrid.visibility_promotion_delta("tile.qinghe.bamboo_road", "known", "rough"))
	assert_null(WorldGrid.visibility_promotion_delta("tile.qinghe.bamboo_road", "known", "known"))


func test_visibility_promotion_delta_bad_enum_returns_null() -> void:
	assert_null(WorldGrid.visibility_promotion_delta("tile.qinghe.bamboo_road", "known", "clear"))
	assert_push_error("未知可见度")
