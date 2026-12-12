class_name ClCrimeLedger
extends RefCounted
## 作恶结算（crime_law_lab CL3）。`commit(state, event, crime_defs) -> Array[WorldDelta]`：读 canonical
## GameState 树 + 一条 ClCrimeEvent + crime_defs 目录，产出「这次作恶如何改状态」的 delta 序列，
## **不 mutate、不依赖 Node/场景树**（ADR-0002 #1 #2 / CLAUDE.md #1 #3）。施加交给调用方经 core
## `Reducer.apply`——同 WorldTick.day_tick 的「求值层不落账、结算层落账」纪律。设计权威 = CONTRACT
## 「CrimeLedger（作恶结算）」条目（6 步 delta 清单）。
##
## 定位：**犯罪支柱↔世界层的接点**——犯罪第一次经 WorldDelta→Reducer 抬玩家 `wanted.*` + 所在 tile
## `law_heat`，让 world_tile_lab 的 law_heat「有入口」（WT 每日只做衰减出口，本 lab 补入口，二者分工不
## 重复）。首个写入 `wanted` 子树者。**CL3 首版零 RNG**（全确定性算术；决策 #1 首个 RNG 消费点在 CL4b
## LawSim 追捕掷骰，gate 在 `crime` 流定案后，本棒不碰）。
##
## **6 步 delta（CONTRACT 序，target_path 含点 ID 一律 WorldDelta.join_segments 包裹，勿手拼）**：
##   1) `wanted.wanted_points` op:set = 旧值 + CrimeDef.wanted_delta（无上界）。
##   2) 所在 tile `world.tiles./tile.X/.law_heat` op:set = **min(10000, 旧值 + CrimeDef.law_heat_delta)**
##      （**预算 clamp，用 set 不用 add**——避 Reducer add 不做万分比上界保护，同 WT4 law_heat 衰减用 set）。
##   3) `wanted.heat_by_faction./faction.six_doors/`（或 event.victim_faction）op:set = 旧值 + CrimeDef.wanted_delta。
##      **记仇增量取 wanted_delta**：CrimeDef 无专门 faction_heat_delta（砍价版两维），势力记仇与 wanted_points
##      同量纲（罪行维度、非万分比累加），故复用 wanted_delta 作该势力记仇增量——砍价版仅 faction.six_doors，
##      二期多势力时改由「针对该 faction 的罪」各自累加（本设计为其留形状，不预占字段）。
##   4) `wanted.crimes` op:append = event.instance_id（罪案实例台账）。
##   5) `wanted.wanted_tier` / `wanted.bounty` op:set **重算**（读新 points）：
##        tier' = ClWantedState.tier_of(points')；
##        bounty' = ClWantedState.bounty_for(tier', accumulated')，其中
##        accumulated' = ClWantedState.accumulated_from(旧 tier, 旧 bounty) + CrimeDef.bounty_delta
##      （**accumulated 落账机制** = CL2 加性混合模型的 forward+inverse：accumulated 不独立存字段，每 commit
##       从旧 (tier,bounty) 还原、加本次 bounty_delta、再 forward 重算写回 bounty；细节见 ClWantedState.accumulated_from）。
##   6) `wanted.last_crime_day` op:set = **max(旧 last_crime_day, event.day)**（衰减计时锚，CL4 LawSim 消费；
##      Finding 4：max 防倒序重放回拨锚点——拒倒序后 event.day ≥ 旧值故 max == event.day，此为防御性冗余）。
##
## **注（event.wanted_delta 不被 commit 消费）**：points 抬升权威取 `crime_defs[event.crime_id].wanted_delta`
## （CONTRACT step 1），event.wanted_delta 是产出方写的「本次实际加点快照」（供台账/回放核对），二者若需
## 一致由产出方保证——commit 不校验二者相等（不在 CONTRACT 规定的 fail-loud 面内，避设计假设性需求）。
##
## **fail-loud（装配期，同 WorldTick/WorldGrid；codex cycle#3 边界输入校验加固）**：
##   · state.wanted 缺失或非 Dictionary / **坏形状**（ClWantedState.is_valid 不过——Finding 2）→ null。
##   · event.crime_id 不在 crime_defs（或其值非 ClCrimeDef）/ state.world·world.tiles 结构非 Dictionary /
##     event.tile_id 不在 state.world.tiles → null。
##   · **所在 tile 的 law_heat present 时须 TYPE_INT ∈[0,10000]**（Finding 2：不静默当 0 兜底；缺键才默认 0）。
##   · **state.current_day 须非负 int；event.day > current_day 拒（未来罪案）；event.day < 旧 last_crime_day 拒
##     （倒序重放回拨衰减锚点）**（Finding 4：时间因果）。
##   · **无上界字段累加（wanted_points / heat_by_faction 值 / bounty accumulated）溢出 INT64 → 拒**
##     （Finding 1：near-max 值疑为 corrupt state，宁 fail-loud 不静默溢出为负破坏「非负」不变量）；law_heat
##     用 clamp-before 不溢出。
## **确定性**：同 state + 同 event + 同 crime_defs → 同 delta 序列（固定 7 步序、无 dict 遍历、无 RNG）。

const SOURCE_SYSTEM: String = "crime_ledger"
const LAW_HEAT_MAX: int = 10000              # 万分比上限（law_heat，与 WorldTileState/WT 同量纲）
## INT64 上界（== 2^63−1）。无上界字段累加前防溢出用（Finding 1）。十进制字面量安全（hex > INT64_MAX
## 会被 GDScript 拒，见 MEMORY gdscript-toolchain-gotchas）。
const INT64_MAX: int = 9223372036854775807


## 结算一条罪案，返回 delta 序列（Array[WorldDelta]）或 null（fail-loud）。**不 mutate 入参 state**。
static func commit(state: Dictionary, event: ClCrimeEvent, crime_defs: Dictionary) -> Variant:
	if event == null:
		push_error("ClCrimeLedger.commit: event 不得为 null")
		return null

	# --- wanted 子树（fail-loud：缺失 / 非 Dictionary / 坏形状）---
	if not state.has("wanted"):
		push_error("ClCrimeLedger.commit: state.wanted 缺失（调用方须在 new_game 播下空 wanted 子树）")
		return null
	var wanted_v: Variant = state["wanted"]
	if typeof(wanted_v) != TYPE_DICTIONARY:
		push_error("ClCrimeLedger.commit: state.wanted 必须是 Dictionary，得到 %s" % [wanted_v])
		return null
	# Finding 2：读 wanted 前先过 ClWantedState.is_valid（strict shape gate）——缺字段/错类型/负值/非法
	# tier/非法 heat map/非法 crimes 在系统边界 fail-loud，而非静默补 new_empty 默认（作恶落点须形状完整）。
	if not ClWantedState.is_valid(wanted_v):
		push_error("ClCrimeLedger.commit: state.wanted 形状非法（见 ClWantedState.is_valid：缺字段/非整数/负值/非法 tier/非法 heat map/非法 crimes）")
		return null
	var wanted: Dictionary = wanted_v

	# --- codex#3 finding 1：instance_id 唯一性（结算层强制）。instance_id 是罪案**一等身份**（非展示序号），
	#     重复会让按实例关联证据/回放/清算无法区分两次罪案。ClWantedState.is_valid 只验 crime#NNNNNN **格式**、
	#     不验唯一/连续，故坏档（台账有空洞/重复）+ 朴素 size+1 生成器可能撞既有 ID——在此拒已在台账的 instance_id。---
	if (wanted.get("crimes", []) as Array).has(event.instance_id):
		push_error("ClCrimeLedger.commit: event.instance_id '%s' 已在 wanted.crimes 台账（重复罪案实例 ID，拒——须唯一）" % [event.instance_id])
		return null

	# --- CrimeDef 查表（fail-loud：crime_id 不在 crime_defs 或值非 ClCrimeDef）---
	if not crime_defs.has(event.crime_id):
		push_error("ClCrimeLedger.commit: event.crime_id '%s' 不在 crime_defs" % [event.crime_id])
		return null
	var def_v: Variant = crime_defs[event.crime_id]
	if not (def_v is ClCrimeDef):
		push_error("ClCrimeLedger.commit: crime_defs['%s'] 必须是 ClCrimeDef，得到 %s" % [event.crime_id, def_v])
		return null
	var crime_def: ClCrimeDef = def_v

	# --- 所在 tile 定位（fail-loud：world/tiles 结构非法 / tile 不存在）---
	var tile_dict_v: Variant = _locate_tile(state, event.tile_id)
	if tile_dict_v == null:
		return null  # _locate_tile 已 push_error 具体原因
	var tile_dict: Dictionary = tile_dict_v
	# Finding 2：tile law_heat present 时严格 TYPE_INT ∈[0,10000]（不当 0 兜底）；缺键才默认 0。
	var old_law_heat_v: Variant = _read_tile_law_heat(tile_dict, event.tile_id)
	if old_law_heat_v == null:
		return null
	var old_law_heat: int = old_law_heat_v

	# --- Finding 4：时间因果（current_day 非负 int / 拒未来罪案 / 拒倒序重放回拨锚点）---
	var day_v: Variant = state.get("current_day", null)
	if typeof(day_v) != TYPE_INT or int(day_v) < 0:
		push_error("ClCrimeLedger.commit: state.current_day 必须是非负整数，得到 %s" % [day_v])
		return null
	var current_day: int = day_v
	if event.day > current_day:
		push_error("ClCrimeLedger.commit: event.day(%d) > current_day(%d) —— 拒未来罪案（因果违背）" % [event.day, current_day])
		return null
	var old_last_crime_day: int = int(wanted.get("last_crime_day", 0))
	if event.day < old_last_crime_day:
		push_error("ClCrimeLedger.commit: event.day(%d) < 旧 last_crime_day(%d) —— 拒倒序重放（回拨衰减锚点；补记历史罪案未在 CONTRACT 授权，保守取拒）" % [event.day, old_last_crime_day])
		return null

	# --- 读旧值（is_valid 已保证字段齐全且类型正确；缺省默认为防御性冗余）---
	var old_points: int = int(wanted.get("wanted_points", 0))
	var old_tier: String = String(wanted.get("wanted_tier", "clean"))
	var old_bounty: int = int(wanted.get("bounty", 0))
	var heat_map_v: Variant = wanted.get("heat_by_faction", {})
	var heat_map: Dictionary = heat_map_v if typeof(heat_map_v) == TYPE_DICTIONARY else {}
	var faction_key: String = event.effective_victim_faction()
	var old_faction_heat: int = int(heat_map.get(faction_key, 0))

	# --- 预算终值（全整数确定性算术；Finding 1：无上界字段累加前防 INT64 溢出）---
	var new_points_v: Variant = _checked_add(old_points, crime_def.wanted_delta, "wanted_points")
	if new_points_v == null:
		return null
	var new_points: int = new_points_v

	var new_faction_heat_v: Variant = _checked_add(old_faction_heat, crime_def.wanted_delta, "heat_by_faction.%s" % faction_key)
	if new_faction_heat_v == null:
		return null
	var new_faction_heat: int = new_faction_heat_v

	# law_heat：**clamp-before**（Finding 1）——old ∈[0,10000]、delta ∈[0,10000] 本安全，clamp-before 对
	# corrupt near-max old 也不溢出为负（与上面 law_heat 范围门双保险）。对 valid 输入与 min(10000, old+delta)
	# 逐位一致：old+delta≥10000 ⟺ old≥10000−delta（两侧都给 10000）。
	var new_law_heat: int
	if old_law_heat >= LAW_HEAT_MAX - crime_def.law_heat_delta:
		new_law_heat = LAW_HEAT_MAX
	else:
		new_law_heat = old_law_heat + crime_def.law_heat_delta

	# bounty accumulated（Finding 1：accumulated_base + bounty_delta 防溢出 + bounty_for_checked 防 base+acc 溢出）
	var accumulated_base: int = ClWantedState.accumulated_from(old_tier, old_bounty)
	var accumulated_v: Variant = _checked_add(accumulated_base, crime_def.bounty_delta, "bounty accumulated")
	if accumulated_v == null:
		return null
	var accumulated: int = accumulated_v
	var new_tier: String = ClWantedState.tier_of(new_points)
	var new_bounty_v: Variant = ClWantedState.bounty_for_checked(new_tier, accumulated)
	if new_bounty_v == null:
		push_error("ClCrimeLedger.commit: bounty 重算溢出（tier=%s accumulated=%d near INT64_MAX）—— 拒" % [new_tier, accumulated])
		return null
	var new_bounty: int = new_bounty_v

	# last_crime_day = max(旧, event.day)（Finding 4；拒倒序后 event.day ≥ 旧值故 == event.day，防御性 max）。
	var new_last_crime_day: int = max(old_last_crime_day, event.day)

	# --- 7 条 delta（CONTRACT 序；含点 ID 经 join_segments 包裹）---
	var deltas: Array = []
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "wanted_points"]), "set", new_points, "wanted_points_raise"))
	deltas.append(_delta(WorldDelta.join_segments(["world", "tiles", event.tile_id, "law_heat"]), "set", new_law_heat, "law_heat_raise"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "heat_by_faction", faction_key]), "set", new_faction_heat, "faction_heat_raise"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "crimes"]), "append", event.instance_id, "crime_logged"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "wanted_tier"]), "set", new_tier, "tier_recalc"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "bounty"]), "set", new_bounty, "bounty_recalc"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "last_crime_day"]), "set", new_last_crime_day, "last_crime_day"))

	# join_segments 失败会返回 ""（非法 key）；WorldDelta.from_dict 会因空 target_path 返回 null。整批校验。
	for d in deltas:
		if d == null:
			push_error("ClCrimeLedger.commit: delta 构造失败（target_path 非法？）——放弃整批")
			return null
	return deltas


# ---------- 内部助手 ----------

## 定位 state.world.tiles[tile_id] 并做结构 fail-loud（同 WorldTick 装配期纪律）。返回 tile Dictionary 或
## null（world/tiles 非 Dictionary，或 tile_id 不存在——均 push_error）。
static func _locate_tile(state: Dictionary, tile_id: String) -> Variant:
	var world_v: Variant = state.get("world", null)
	if typeof(world_v) != TYPE_DICTIONARY:
		push_error("ClCrimeLedger.commit: state.world 必须是 Dictionary，得到 %s" % [world_v])
		return null
	var tiles_v: Variant = (world_v as Dictionary).get("tiles", null)
	if typeof(tiles_v) != TYPE_DICTIONARY:
		push_error("ClCrimeLedger.commit: state.world.tiles 必须是 Dictionary，得到 %s" % [tiles_v])
		return null
	var tiles: Dictionary = tiles_v
	if not tiles.has(tile_id):
		push_error("ClCrimeLedger.commit: event.tile_id '%s' 不在 state.world.tiles" % [tile_id])
		return null
	var tile_v: Variant = tiles[tile_id]
	if typeof(tile_v) != TYPE_DICTIONARY:
		push_error("ClCrimeLedger.commit: world.tiles['%s'] 必须是 Dictionary，得到 %s" % [tile_id, tile_v])
		return null
	return tile_v


## 无上界字段累加前防 INT64 溢出（Finding 1）：old + delta 若溢出（old > INT64_MAX − delta）→ push_error
## 返回 null。**前提** old ≥ 0 且 delta ≥ 0（is_valid 保证字段非负 + CrimeDef 保证 delta 非负）→ INT64_MAX −
## delta 不下溢、结果非负。near-max old 是 corrupt-state 信号，宁 fail-loud 也不静默溢出为负破坏「非负」不变量。
static func _checked_add(old: int, delta: int, field: String) -> Variant:
	if old > INT64_MAX - delta:
		push_error("ClCrimeLedger.commit: '%s' 累加溢出（old=%d + delta=%d > INT64_MAX）—— near-max 值疑为 corrupt state，fail-loud" % [field, old, delta])
		return null
	return old + delta


## 读所在 tile 的 law_heat（Finding 2）：缺键 → 0（tile 尚未有 heat，兼容 CL3 既有语义 + 新建叶子）；
## present 时严格 TYPE_INT 且 ∈[0,10000]，否则 fail-loud（**不当 0 兜底**——坏 law_heat 是 corrupt 世界状态
## 信号，须在边界暴露而非静默吞）。返回 int 或 null。
static func _read_tile_law_heat(tile_dict: Dictionary, tile_id: String) -> Variant:
	if not tile_dict.has("law_heat"):
		return 0
	var v: Variant = tile_dict["law_heat"]
	if typeof(v) != TYPE_INT or int(v) < 0 or int(v) > LAW_HEAT_MAX:
		push_error("ClCrimeLedger.commit: world.tiles['%s'].law_heat 必须是 [0,%d] 的整数，得到 %s" % [tile_id, LAW_HEAT_MAX, v])
		return null
	return v


static func _delta(target_path: String, op: String, value: Variant, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({
		"target_path": target_path,
		"op": op,
		"value": value,
		"source_system": SOURCE_SYSTEM,
		"reason": reason,
	})
