class_name TravelResolver
extends RefCounted
## 邻接步进出行结算（world_tile_lab WT3）。`travel(grid, from_id, to_id, rng) -> Dictionary`：把网格上
## 两个 tile 间的一次出行推演成 TravelResult{days_elapsed, path, events}，不依赖 Node/场景树（ADR-0002 #2 /
## CLAUDE.md #3）。设计权威 SPEC「TravelResolver」+ CONTRACT「TravelResolver」。
##
## **首版不做 A\***（复用 WorldGrid.neighbors 做 BFS 邻接步进找最短跳数路径；SPEC 定死）。多条等长路径下，
## BFS 按 WorldGrid 的版本化 topology 固定邻居顺序逐层展开，取先抵达者；默认 square-four
## 保留东南西北，显式 axial-six 使用 HEX_NEIGHBOR_OFFSETS——同 grid 内容 + topology + 同起终点
## 恒得同一条路径，纯结构确定性，不涉及随机。
##
## **travel_cost 只按「进入」的 tile 累加**（起点已在，不计其成本）；**随机只走 world 命名流**（硬约束 #2，
## CONTRACT 钉死——非 tile 流，另有用途）：途中每进入一个 tile，若其 `encounter_tables` 非空则掷一次
## `[1,10000]` 与 `bandit_activity`（万分比）比较判定是否触发；触发则从 `encounter_tables` 等权抽一项。
## `encounter_tables` 为空的 tile 完全跳过掷骰（不消费流状态）——数据决定是否有牌可抽，非「危险但抽不到」的
## 空转，避免无意义的流消耗。event = {tile_id, encounter_table}（瞬态记录 dict，非 core GameEvent，同
## combat BattleReport events 分工，不进 ids_and_tags）。
##
## **TravelResult 是输出记录 dict，非 RefCounted loader**（同 combat BattleReport 风格：无 JSON schema/drift
## 门，无 schema_version——尚无持久化/回放消费者，那归 WT6 --worldsim harness）。
##
## fail-loud（同 WorldGrid 装配期纪律）：grid 为 null / from_id·to_id 不在网格中 / 两点不连通 → push_error
## 返回 null。from_id == to_id 是合法退化输入（同 RngStream.next_int(lo,lo)），返回零成本零事件的单点路径。

const BASIS_POINTS_MAX: int = WorldTileState.BASIS_POINTS_MAX
const WORLD_STREAM: String = "world"
const TRAVEL_QUOTE_SCHEMA_VERSION: int = 1


## 零副作用路线报价。与 travel() 共用同一条 BFS 计划；不接收 RngService，因此不可能实例化或推进任何
## 命名流。返回值是 player-facing projection 可安全转交的 plain Dictionary：
## {schema_version, from_id, to_id, path, days_elapsed}。
static func quote(grid: WorldGrid, from_id: String, to_id: String) -> Variant:
	if grid == null:
		push_error("TravelResolver.quote: grid 不可为 null")
		return null
	var index := _id_index(grid)
	if not index.has(from_id):
		push_error("TravelResolver.quote: 起点 tile '%s' 不在网格中" % from_id)
		return null
	if not index.has(to_id):
		push_error("TravelResolver.quote: 终点 tile '%s' 不在网格中" % to_id)
		return null

	var path_tiles: Array = [index[from_id]]
	if from_id != to_id:
		var planned: Variant = _bfs_path(grid, index[from_id], index[to_id])
		if planned == null:
			push_error("TravelResolver.quote: 从 '%s' 到 '%s' 无可达路径" % [from_id, to_id])
			return null
		path_tiles = planned as Array

	var path: Array = []
	var days_elapsed: int = 0
	for i in path_tiles.size():
		var tile := path_tiles[i] as WorldTileState
		path.append(tile.id)
		if i > 0:
			days_elapsed += tile.travel_cost
	return {
		"schema_version": TRAVEL_QUOTE_SCHEMA_VERSION,
		"from_id": from_id,
		"to_id": to_id,
		"path": path,
		"days_elapsed": days_elapsed,
	}


## 从一个合法起点取得全部可达目的地的 TravelQuote。断开的 authored/malformed 岛屿不是本查询的错误，
## 只从结果中省略；grid/起点本身非法仍 fail-loud。供组合根建立全图只读线索，避免调用方复制可达性算法。
static func quotes_from(grid: WorldGrid, from_id: String) -> Variant:
	if grid == null:
		push_error("TravelResolver.quotes_from: grid 不可为 null")
		return null
	var index := _id_index(grid)
	if not index.has(from_id):
		push_error("TravelResolver.quotes_from: 起点 tile '%s' 不在网格中" % from_id)
		return null
	var reachable: Dictionary = {from_id: true}
	var queue: Array = [index[from_id]]
	while not queue.is_empty():
		var current := queue.pop_front() as WorldTileState
		for neighbor_v in grid.neighbors(current.coords[0], current.coords[1]):
			var neighbor := neighbor_v as WorldTileState
			if reachable.has(neighbor.id):
				continue
			reachable[neighbor.id] = true
			queue.append(neighbor)
	var ids: Array = reachable.keys()
	ids.sort()
	var out: Dictionary = {}
	for id_v in ids:
		var id: String = String(id_v)
		var quote_v: Variant = quote(grid, from_id, id)
		if quote_v == null:
			return null
		out[id] = quote_v
	return out


## 从 from_id 出行到 to_id。rng 由调用方持有并跨多次出行传入（world 流游标累积，非每次出行重置——同
## RngService 「不是全局单例，累积消耗」设计）。
static func travel(grid: WorldGrid, from_id: String, to_id: String, rng: RngService) -> Variant:
	var planned: Variant = quote(grid, from_id, to_id)
	if planned == null:
		return null
	var plan := planned as Dictionary
	var index := _id_index(grid)

	var path: Array = plan["path"].duplicate()
	var events: Array = []
	var world_stream: RngStream = null
	for i in path.size():
		if i == 0:
			continue
		var t := index[String(path[i])] as WorldTileState
		if t.encounter_tables.is_empty():
			continue
		if world_stream == null:
			world_stream = rng.stream(WORLD_STREAM)
		var ev: Variant = _maybe_roll_event(t, world_stream)
		if ev != null:
			events.append(ev)

	return {"days_elapsed": int(plan["days_elapsed"]), "path": path, "events": events}


## tile id -> WorldTileState 索引，供 BFS 起终点查找（WorldGrid 本身只按坐标查询，无 id 直查）。
static func _id_index(grid: WorldGrid) -> Dictionary:
	var out: Dictionary = {}
	for t in grid.all_tiles():
		out[(t as WorldTileState).id] = t
	return out


## BFS 最短跳数路径（邻接步进，非 A*）。neighbors() 固定遍历顺序保证多条等长路径下结果确定。
## 不可达返回 null。
static func _bfs_path(grid: WorldGrid, from_tile: WorldTileState, to_tile: WorldTileState) -> Variant:
	var visited: Dictionary = {from_tile.id: true}
	var queue: Array = [[from_tile]]
	while not queue.is_empty():
		var path: Array = queue.pop_front()
		var cur: WorldTileState = path[-1]
		for nb in grid.neighbors(cur.coords[0], cur.coords[1]):
			var neighbor := nb as WorldTileState
			if visited.has(neighbor.id):
				continue
			visited[neighbor.id] = true
			var new_path: Array = path.duplicate()
			new_path.append(neighbor)
			if neighbor.id == to_tile.id:
				return new_path
			queue.append(new_path)
	return null


## 进入 tile 时的 travel 事件掷骰。encounter_tables 为空则不掷（无牌可抽，不消费流状态）。
## 触发判定：world 流 [1,10000] <= bandit_activity（万分比）；触发则从 encounter_tables 等权抽一项。
static func _maybe_roll_event(tile: WorldTileState, world_stream: RngStream) -> Variant:
	if tile.encounter_tables.is_empty():
		return null
	var roll := world_stream.next_int(1, BASIS_POINTS_MAX)
	if roll > tile.bandit_activity:
		return null
	var items: Array = []
	for enc_id in tile.encounter_tables:
		items.append({"value": enc_id, "weight": 1})
	var picked: Variant = world_stream.pick_weighted(items)
	return {"tile_id": tile.id, "encounter_table": picked}
