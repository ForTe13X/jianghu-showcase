class_name WorldGrid
extends RefCounted
## World tile 网格容器（world_tile_lab WT2）。装配已加载的 WorldTileState 列表为可查询的 20×20 网格
## + 可见度四档提升语义，不依赖 Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。设计权威 SPEC「WorldGrid」+
## CONTRACT「WorldGrid」。
##
## 本类是**运行时容器**（由 skeleton/TravelResolver/测试从 tile JSON 装配），非内容契约——故无 JSON
## schema/drift 门（同 combat BattleView 的分工），只做 fail-loud 结构校验以早抓装配 bug。
##
## 归属边界：WorldTileState.coords 只保证结构合法（长度 2、非负整数，WT1 loader），**网格内唯一 /
## 20×20 越界校验是本类职责**（构造期 fail-loud）。查询方法（tile_at/neighbors）则反向宽松——未装配
## 坐标 / 越界坐标一律返回「缺」值，不报错（同 TagRegistry.domains_of / BattleView 的查表惯例：构造严格、
## 查询宽松）。
##
## 可见度**不是** grid 的字段——它是 WorldTileState.visibility，随 tile 装配进 grid 的只是 seed 默认值。
## 运行时当前可见度活在 GameState（CONTRACT「GameState 落点」），故提升语义只是纯函数（current/proposed
## 由调用方从 GameState 读入），本类不持有、不追踪「当前」可见度状态。提升只产 WorldDelta，不 mutate
## （ADR-0002 #1，同 WorldTick 纪律），施加交给调用方经 Reducer.apply。

const GRID_WIDTH: int = 20
const GRID_HEIGHT: int = 20
const TOPOLOGY_SQUARE_4_V1: String = "square_4_v1"
const TOPOLOGY_HEX_AXIAL_6_V1: String = "hex_axial_6_v1"
const TOPOLOGY_IDS: PackedStringArray = [TOPOLOGY_SQUARE_4_V1, TOPOLOGY_HEX_AXIAL_6_V1]

## 可见度提升语义的 rank 顺序（唯一权威）。须与 WorldTileState.VISIBILITIES 逐项对应——rank 越大越明。
const VISIBILITY_RANK := {
	"unknown": 0, "rough": 1, "known": 2, "insight": 3,
}

## 4 邻固定遍历顺序（东南西北，非语义朝向——只为确定性）：(dx, dy)。
const NEIGHBOR_OFFSETS: Array = [[1, 0], [0, 1], [-1, 0], [0, -1]]
## Axial coordinates use q,r stored as the two nonnegative source coordinates.
## This order is part of hex travel's deterministic shortest-path interpretation.
const HEX_NEIGHBOR_OFFSETS: Array = [[1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]]

var _tiles: Dictionary = {}   # "%02d,%02d"(x,y) -> WorldTileState
var _topology_id: String = TOPOLOGY_SQUARE_4_V1


## 从已加载的 WorldTileState 列表装配网格。元素须为 WorldTileState、坐标须落在 [0,GRID_WIDTH)×[0,GRID_HEIGHT)
## 且互不重复——三者任一违反 push_error 返回 null（fail-loud，数据源自文件/装配期 bug 早抓）。
static func from_tiles(tiles: Array, topology_id: String = TOPOLOGY_SQUARE_4_V1) -> WorldGrid:
	if not TOPOLOGY_IDS.has(topology_id):
		push_error("WorldGrid.from_tiles: unknown topology '%s'" % topology_id)
		return null
	var g := WorldGrid.new()
	g._topology_id = topology_id
	var seen_by: Dictionary = {}   # coord key -> tile id（重复时报出两者）
	for t in tiles:
		if not (t is WorldTileState):
			push_error("WorldGrid.from_tiles: 元素必须是 WorldTileState，得到 %s" % [t])
			return null
		var tile := t as WorldTileState
		var x: int = tile.coords[0]
		var y: int = tile.coords[1]
		if x >= GRID_WIDTH or y >= GRID_HEIGHT:
			push_error("WorldGrid.from_tiles: tile '%s' 坐标 (%d,%d) 越界（网格 %d×%d）" % [tile.id, x, y, GRID_WIDTH, GRID_HEIGHT])
			return null
		var key := _coord_key(x, y)
		if seen_by.has(key):
			push_error("WorldGrid.from_tiles: 坐标 (%d,%d) 重复（tile '%s' 与 '%s'）" % [x, y, seen_by[key], tile.id])
			return null
		seen_by[key] = tile.id
		g._tiles[key] = tile
	return g


## 取坐标 (x,y) 处的 tile。缺（未装配该坐标，含 x/y 越界）= null，不报错（查询宽松，见类头）。
func tile_at(x: int, y: int) -> WorldTileState:
	return _tiles.get(_coord_key(x, y), null)


## Source-topology neighbors. The omitted/default topology retains the historical
## four-neighbor order; explicit axial hex uses HEX_NEIGHBOR_OFFSETS. Missing or
## out-of-bounds coordinates are excluded in either topology.
func neighbors(x: int, y: int) -> Array:
	var out: Array = []
	var offsets: Array = HEX_NEIGHBOR_OFFSETS if _topology_id == TOPOLOGY_HEX_AXIAL_6_V1 else NEIGHBOR_OFFSETS
	for d in offsets:
		var t := tile_at(x + d[0], y + d[1])
		if t != null:
			out.append(t)
	return out


func topology_id() -> String:
	return _topology_id


## 全部已装配 tile，按坐标 (x,y) 字典序（确定性，golden/遍历友好）。
func all_tiles() -> Array:
	var keys: Array = _tiles.keys()
	keys.sort()
	var out: Array = []
	for k in keys:
		out.append(_tiles[k])
	return out


## 网格坐标 → 定宽字符串键（0 补齐 2 位，GRID_WIDTH/HEIGHT ≤ 100 内保证字典序 == 数值序）。
static func _coord_key(x: int, y: int) -> String:
	return "%02d,%02d" % [x, y]


# ---------- 可见度四档提升语义（phase0 §04「Tile 可见度」：unknown < rough < known < insight） ----------

## 可见度枚举 → rank（越大越明）。未登记枚举 push_error 返回 -1（哨兵；合法 rank 恒 >= 0）。
static func visibility_rank(vis: String) -> int:
	if not VISIBILITY_RANK.has(vis):
		push_error("WorldGrid.visibility_rank: 未知可见度 '%s'（允许：%s）" % [vis, ", ".join(WorldTileState.VISIBILITIES)])
		return -1
	return VISIBILITY_RANK[vis]


## 提升结果 = current 与 proposed 中较高档（单调不降——情报只累积，不因新事件倒退）。
## current/proposed 任一非法枚举 → 该次调用已由 visibility_rank push_error，本函数返回 ""（非法哨兵）。
static func promote_visibility(current: String, proposed: String) -> String:
	var cr := visibility_rank(current)
	var pr := visibility_rank(proposed)
	if cr == -1 or pr == -1:
		return ""
	return proposed if pr > cr else current


## 构造「揭开可见度」的 WorldDelta（本函数不 mutate，只产 delta——同 WorldTick 纪律，施加交给调用方经
## Reducer.apply）。proposed 未真正提升 current（<=，含非法枚举）→ 返回 null（无操作，非错误：调用方
## 常在不确定是否已达该档时调用，如「爬高侦察」命中已是 known 的 tile）。
static func visibility_promotion_delta(tile_id: String, current: String, proposed: String,
		source_system: String = "", reason: String = "") -> WorldDelta:
	var new_vis := promote_visibility(current, proposed)
	if new_vis == "" or new_vis == current:
		return null
	return WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["world", "tiles", tile_id, "visibility"]),
		"op": "set",
		"value": new_vis,
		"source_system": source_system,
		"reason": reason,
	})
