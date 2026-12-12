class_name WorldTick
extends RefCounted
## 每日世界演化（world_tile_lab WT4）。`day_tick(state, rng) -> Array[WorldDelta]`：读 canonical GameState
## 树，产出「过一天」的 delta 序列，不 mutate、不依赖 Node/场景树（ADR-0002 #1 #2 / CLAUDE.md #1 #3）。
## 施加交给调用方经 core `Reducer.apply`——同 WorldGrid.visibility_promotion_delta 纪律。设计权威
## SPEC「WorldTick」+ CONTRACT「WorldTick」。
##
## **首版单 sim**（§10 的多 sim tick 顺序是长期骨架，本类只证明 delta→reducer 管线在世界尺度成立）：
##   1) `current_day` 全局计日 +1（本 session 引入的顶层 state 字段，天数概念的唯一权威——已同步回填
##      CONTRACT「GameState 落点」）。
##   2) `law_heat` 衰减：每天固定衰减 `LAW_HEAT_DECAY_PER_DAY`（万分比），floor 于 0（不产生负值；
##      现值已是 0 则不产该 tile 的 delta，避免空转）。**衰减速率定案（WT6b）**：`--worldsim` 实测坐实
##      WT4 首拍的 500/天（100% 需 20 天）对 WT5 seed 初始值区间（500–4000）过快，town 最高值仅 8 天即
##      清零、与「执法热度」应有的跨旬持续性不符；改为 100/天，使「1% 热度 = 1 旬(10天)清零」——最高值
##      town 40% 需 40 天（约 4 旬）、最低值 5% 需 5 天，严重程度与持续时长挂钩，报告见
##      reports/wt6b_law_heat_tuning.md。
##   3) `resource_pools` 恢复：有非空 `resource_capacity` 时仅在 `current_day < respawn_day` 的严格
##      截止日前，以整数 +1 恢复到硬上限。生成 `op:set`（而非 add）以使终值先被界定；空 capacity 是
##      legacy-no-regen。此公式不用 RNG。
##
## 结构校验为「装配期 fail-loud」（同 WorldGrid/TravelResolver 纪律；state 自身的 Dictionary 类型由
## GDScript 静态签名保证，同 Reducer.apply(state: Dictionary, ...) 惯例不重复校验）：current_day
## 缺失或非整数 / world·world.tiles 存在但非 Dictionary / 某 tile 条目非 Dictionary → push_error 返回 null。
## world/world.tiles 缺失按空处理（合法退化，如全新/空世界）。tile 遍历按 tile_id 字母序（确定性）。

const LAW_HEAT_DECAY_PER_DAY: int = 100      # 万分比：每天衰减 1 个百分点，floor 0（WT6b 定案：1% 热度 = 1 旬(10天)清零）
const RESOURCE_REGEN_PER_DAY: int = 1        # 每天每 commodity 恢复 1 单位，直到 respawn_day
const SOURCE_SYSTEM: String = "world_tick"


static func day_tick(state: Dictionary, rng: RngService) -> Variant:
	var raw_day: Variant = state.get("current_day", null)
	if typeof(raw_day) != TYPE_INT:
		push_error("WorldTick.day_tick: state.current_day 必须是整数，得到 %s" % [raw_day])
		return null
	var current_day: int = raw_day

	var world_dict: Variant = state.get("world", {})
	if typeof(world_dict) != TYPE_DICTIONARY:
		push_error("WorldTick.day_tick: state.world 必须是 Dictionary，得到 %s" % [world_dict])
		return null
	var tiles_dict: Variant = (world_dict as Dictionary).get("tiles", {})
	if typeof(tiles_dict) != TYPE_DICTIONARY:
		push_error("WorldTick.day_tick: state.world.tiles 必须是 Dictionary，得到 %s" % [tiles_dict])
		return null

	var tile_ids: Array = (tiles_dict as Dictionary).keys()
	tile_ids.sort()
	# 先扫完整批输入。任一晚出现的坏 tile 也不能让调用者拿到前半批 delta。
	for tile_id in tile_ids:
		if typeof(tile_id) != TYPE_STRING:
			push_error("WorldTick.day_tick: world.tiles 键必须是字符串")
			return null
		var tile_dict: Variant = (tiles_dict as Dictionary)[tile_id]
		if typeof(tile_dict) != TYPE_DICTIONARY:
			push_error("WorldTick.day_tick: world.tiles.'%s' 必须是 Dictionary，得到 %s" % [tile_id, tile_dict])
			return null
		if not _resource_tile_is_valid(tile_dict as Dictionary):
			return null

	var deltas: Array = [_day_advance_delta(current_day)]
	for tile_id in tile_ids:
		var tile_dict: Dictionary = (tiles_dict as Dictionary)[tile_id]
		deltas.append_array(_law_heat_decay_deltas(tile_id, tile_dict as Dictionary))
		deltas.append_array(_resource_regen_deltas(tile_id, tile_dict, current_day))

	return deltas


static func _day_advance_delta(current_day: int) -> WorldDelta:
	return WorldDelta.from_dict({
		"target_path": "current_day",
		"op": "set",
		"value": current_day + 1,
		"source_system": SOURCE_SYSTEM,
		"reason": "day_advance",
	})


## law_heat 现值已是 0 → 不产 delta（无衰减可做，避免空转）。否则衰减 LAW_HEAT_DECAY_PER_DAY，floor 0。
static func _law_heat_decay_deltas(tile_id: String, tile_dict: Dictionary) -> Array:
	var law_heat: int = tile_dict.get("law_heat", 0)
	if law_heat <= 0:
		return []
	var new_val: int = max(0, law_heat - LAW_HEAT_DECAY_PER_DAY)
	return [WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["world", "tiles", tile_id, "law_heat"]),
		"op": "set",
		"value": new_val,
		"source_system": SOURCE_SYSTEM,
		"reason": "law_heat_decay",
	})]


## current_day 已达/超过 respawn_day（或 respawn_day 默认 0）→ 不产 delta（无预定重生时间则不恢复）。
## resource_pools 为空 → 不产 delta（无值可长）。否则对每个已存在的 commodity +RESOURCE_REGEN_PER_DAY。
static func _resource_regen_deltas(tile_id: String, tile_dict: Dictionary, current_day: int) -> Array:
	var capacity: Dictionary = tile_dict["resource_capacity"]
	if capacity.is_empty():
		return []
	var respawn_day: int = tile_dict["respawn_day"]
	if respawn_day == 0 or current_day >= respawn_day:
		return []
	var pools: Dictionary = tile_dict["resource_pools"]
	if pools.is_empty():
		return []

	var out: Array = []
	var commodities: Array = pools.keys()
	commodities.sort()
	for commodity in commodities:
		var stock: int = pools[commodity]
		var cap: int = capacity[commodity]
		if stock >= cap:
			continue
		out.append(WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments(["world", "tiles", tile_id, "resource_pools", commodity]),
			"op": "set",
			"value": min(cap, stock + RESOURCE_REGEN_PER_DAY),
			"source_system": SOURCE_SYSTEM,
			"reason": "resource_regen",
		}))
	return out


static func _resource_tile_is_valid(tile: Dictionary) -> bool:
	if typeof(tile.get("law_heat", 0)) != TYPE_INT:
		push_error("WorldTick.day_tick: tile.law_heat 必须是整数")
		return false
	if typeof(tile.get("respawn_day", null)) != TYPE_INT or int(tile["respawn_day"]) < 0:
		push_error("WorldTick.day_tick: tile.respawn_day 必须是非负整数")
		return false
	var pools: Variant = tile.get("resource_pools", null)
	var capacity: Variant = tile.get("resource_capacity", null)
	if typeof(pools) != TYPE_DICTIONARY or typeof(capacity) != TYPE_DICTIONARY:
		push_error("WorldTick.day_tick: tile.resource_pools/resource_capacity 必须是 Dictionary")
		return false
	for commodity in (pools as Dictionary):
		if typeof(commodity) != TYPE_STRING or (commodity as String).is_empty() \
				or typeof((pools as Dictionary)[commodity]) != TYPE_INT or int((pools as Dictionary)[commodity]) < 0:
			push_error("WorldTick.day_tick: resource_pools 含非法键或数量")
			return false
	if not (capacity as Dictionary).is_empty() and (capacity as Dictionary).size() != (pools as Dictionary).size():
		push_error("WorldTick.day_tick: 非空 resource_capacity 必须与 resource_pools 键一致")
		return false
	for commodity in (capacity as Dictionary):
		if typeof(commodity) != TYPE_STRING or not (pools as Dictionary).has(commodity) \
				or typeof((capacity as Dictionary)[commodity]) != TYPE_INT or int((capacity as Dictionary)[commodity]) < 0 \
				or int((pools as Dictionary)[commodity]) > int((capacity as Dictionary)[commodity]):
			push_error("WorldTick.day_tick: resource_capacity 含非法键、数量或被库存超过")
			return false
	return true
