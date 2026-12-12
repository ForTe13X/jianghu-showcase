class_name BattleView
extends RefCounted
## 只读战斗快照 + 锁区拓扑几何（combat_lab C3）。出手执行器（ActionExecutor）与目标规则（TargetRules）
## 的唯一输入面：给定「场上单位状态 + TacticalMapSpec 拓扑」，提供单位查询与 zone 几何（邻接 / zone-hop
## 距离 / surrounded / 最短路径）。纯数据 + 纯查询，不依赖 Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。
##
## 归属边界：几何求值本体（surrounded 计数 / 可达 / 路径）落在**执行器层**，不进 TacticalMapSpec——后者
## 保持纯数据 + loader（combat_lab/STATUS「不给 TacticalMapSpec 加查询/求值方法」）。test_tactical_map_spec
## 的 `_enemy_contact_count` 助手锚定了 surrounded 的拓扑定义（zone 邻接 >=2 敌方接触边），此处为其产品实现。
##
## 本类是**运行时视图**（由 BattleSim/测试按快照装配），非内容契约——故无 JSON schema / drift 门（那是
## SkillDef/LoadoutDef/TacticalMapSpec 内容层的事）；只做 fail-loud 结构校验以早抓装配 bug。
##
## surrounded 是**拓扑属性**（取决于 actor 当前所在 zone 的 owner 邻接，与在场单位数无关），与锚点定义一致：
## 单位在 zone 间移动（breakout）会改变其 surrounded；T1 无 zone 间移动，actor 当前 zone 即决定。
##
## 距离模型（C3 provisional，可由 C6 群殴修正复议）：单位间距离 = zone-hop（接触边 BFS，同 zone=0 跳，
## 不可达=-1）为主键；同 zone 内以 cell Chebyshev 细分（tie-break/密集格）。skill.range 落为**可达 zone-hop
## 半径**（range 0 = 仅自身；range>=1 = hop 0..range 可达）——schema range doc 已同步修订（见 CONTRACT）。

const SIDES: PackedStringArray = ["player", "enemy"]

var _map: TacticalMapSpec = null
var _actor_id: String = ""
var _order: Array = []              # 单位 id，快照顺序（确定性遍历用）
var _units: Dictionary = {}         # id -> 归一化 unit dict
var _zone_owner: Dictionary = {}    # zone_id -> owner
var _adj: Dictionary = {}           # zone_id -> Array[zone_id]（无向邻接）
var _hops: Dictionary = {}          # zone_id -> {zone_id -> int}（全对 BFS，缺 = 不可达）


## 装配一个战斗视图。snapshot = {"actor_id": String, "units": [unit, ...]}；map = 该场 arena 拓扑。
## unit（必填 id/side/zone；其余可选带默认）：
##   id(非空唯一 String) · side(∈player/enemy) · zone(∈map.zones) · cell([int,int] 默认[0,0]) ·
##   hp(int 默认1) · hp_max(int 默认max(hp,1)) · qi(int 默认0) · statuses([String]) · roles([String]) ·
##   cooldowns({skill_id:int 剩余回合}) · charges_spent({skill_id:int}) · threat_from({unit_id:int 累计对我输出})
## 结构/类型不符 → push_error 返回 null（fail-loud，同 core loader 风格）。
static func create(snapshot: Dictionary, map: TacticalMapSpec) -> BattleView:
	if map == null:
		push_error("BattleView.create: map 不能为 null")
		return null

	var v := BattleView.new()
	v._map = map

	# ---- 拓扑几何预计算（zone owner / 邻接 / 全对 hop）----
	for z in map.zones:
		v._zone_owner[z["id"]] = z["owner"]
		v._adj[z["id"]] = []
	for e in map.contact_edges:
		(v._adj[e["a"]] as Array).append(e["b"])
		(v._adj[e["b"]] as Array).append(e["a"])
	for zid in v._zone_owner:
		v._hops[zid] = v._bfs_hops(zid)

	# ---- 单位归一化 ----
	if typeof(snapshot.get("units", null)) != TYPE_ARRAY:
		push_error("BattleView.create: 'units' 必须是数组")
		return null
	for raw_u in (snapshot["units"] as Array):
		var u: Variant = v._normalize_unit(raw_u)
		if u == null:
			return null
		var uid: String = u["id"]
		if v._units.has(uid):
			push_error("BattleView.create: 单位 id '%s' 重复" % uid)
			return null
		v._units[uid] = u
		v._order.append(uid)

	# ---- actor ----
	var aid: Variant = snapshot.get("actor_id", null)
	if typeof(aid) != TYPE_STRING or (aid as String).is_empty():
		push_error("BattleView.create: 'actor_id' 必填且为非空字符串，得到 %s" % aid)
		return null
	if not v._units.has(aid):
		push_error("BattleView.create: 'actor_id'（%s）不在 units 中" % aid)
		return null
	v._actor_id = aid

	return v


func _normalize_unit(raw: Variant) -> Variant:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("BattleView.create: unit 必须是对象，得到 %s" % raw)
		return null
	var uid: Variant = raw.get("id", null)
	if typeof(uid) != TYPE_STRING or (uid as String).is_empty():
		push_error("BattleView.create: unit 'id' 必填且为非空字符串，得到 %s" % uid)
		return null
	var side: Variant = raw.get("side", null)
	if typeof(side) != TYPE_STRING or not SIDES.has(side):
		push_error("BattleView.create: unit '%s' 的 'side' 必须 ∈ %s，得到 %s" % [uid, SIDES, side])
		return null
	var zone: Variant = raw.get("zone", null)
	if typeof(zone) != TYPE_STRING or not _zone_owner.has(zone):
		push_error("BattleView.create: unit '%s' 的 'zone'（%s）必须是 map 中已声明的 zone" % [uid, zone])
		return null

	var cell: Array = [0, 0]
	if raw.has("cell"):
		var c: Variant = raw["cell"]
		if typeof(c) == TYPE_DICTIONARY and c.has("x") and c.has("y") \
				and typeof(c["x"]) == TYPE_INT and typeof(c["y"]) == TYPE_INT:
			cell = [c["x"], c["y"]]
		elif typeof(c) == TYPE_ARRAY and (c as Array).size() == 2 \
				and typeof(c[0]) == TYPE_INT and typeof(c[1]) == TYPE_INT:
			cell = [c[0], c[1]]
		else:
			push_error("BattleView.create: unit '%s' 的 'cell' 必须是 [int, int] 或 {x:int,y:int}，得到 %s" % [uid, c])
			return null

	var hp: int = _opt_int(raw, "hp", 1)
	var hp_max: int = _opt_int(raw, "hp_max", max(hp, 1))
	var qi: int = _opt_int(raw, "qi", 0)

	return {
		"id": uid,
		"side": side,
		"zone": zone,
		"cell": cell,
		"hp": hp,
		"hp_max": hp_max,
		"qi": qi,
		"statuses": _opt_string_array(raw, "statuses"),
		"roles": _opt_string_array(raw, "roles"),
		"cooldowns": _opt_int_map(raw, "cooldowns"),
		"charges_spent": _opt_int_map(raw, "charges_spent"),
		"threat_from": _opt_int_map(raw, "threat_from"),
	}


# ---------- 单位查询 ----------

func actor_id() -> String:
	return _actor_id


func map() -> TacticalMapSpec:
	return _map


func has_unit(uid: String) -> bool:
	return _units.has(uid)


func unit(uid: String) -> Dictionary:
	return (_units[uid] as Dictionary).duplicate(true) if _units.has(uid) else {}


## 全部单位 id，快照顺序（确定性）。
func unit_ids() -> Array:
	return _order.duplicate()


## 存活单位 id（hp > 0），快照顺序。
func alive_ids() -> Array:
	var out: Array = []
	for uid in _order:
		if (_units[uid] as Dictionary)["hp"] > 0:
			out.append(uid)
	return out


func side_of(uid: String) -> String:
	return (_units[uid] as Dictionary)["side"] if _units.has(uid) else ""


func zone_of(uid: String) -> String:
	return (_units[uid] as Dictionary)["zone"] if _units.has(uid) else ""


func cell_of(uid: String) -> Array:
	return ((_units[uid] as Dictionary)["cell"] as Array).duplicate() if _units.has(uid) else [0, 0]


func hp_of(uid: String) -> int:
	return (_units[uid] as Dictionary)["hp"] if _units.has(uid) else 0


func qi_of(uid: String) -> int:
	return (_units[uid] as Dictionary)["qi"] if _units.has(uid) else 0


func is_alive(uid: String) -> bool:
	return hp_of(uid) > 0


func statuses_of(uid: String) -> Array:
	return ((_units[uid] as Dictionary)["statuses"] as Array).duplicate() if _units.has(uid) else []


func roles_of(uid: String) -> Array:
	return ((_units[uid] as Dictionary)["roles"] as Array).duplicate() if _units.has(uid) else []


func has_status(uid: String, status_id: String) -> bool:
	return _units.has(uid) and ((_units[uid] as Dictionary)["statuses"] as Array).has(status_id)


func has_role(uid: String, role: String) -> bool:
	return _units.has(uid) and ((_units[uid] as Dictionary)["roles"] as Array).has(role)


## actor 视角：敌方 enemy_id 累计对 actor 的输出（highest_threat_enemy 用）。缺 = 0。
func threat_from(actor: String, enemy_id: String) -> int:
	if not _units.has(actor):
		return 0
	var tf: Dictionary = (_units[actor] as Dictionary)["threat_from"]
	return tf.get(enemy_id, 0)


## 某招对某单位的剩余冷却（回合数）。缺 / <=0 = 就绪。
func cooldown_remaining(uid: String, skill_id: String) -> int:
	if not _units.has(uid):
		return 0
	var cd: Dictionary = (_units[uid] as Dictionary)["cooldowns"]
	return int(cd.get(skill_id, 0))


## 某招本场已消耗的反应/充能次数（对齐 charges_per_battle；C4 被动预算，主动招 T1 恒 0）。
func charges_spent(uid: String, skill_id: String) -> int:
	if not _units.has(uid):
		return 0
	var cs: Dictionary = (_units[uid] as Dictionary)["charges_spent"]
	return int(cs.get(skill_id, 0))


# ---------- zone 拓扑几何 ----------

## 两 zone 间的接触边 BFS 跳数：同 zone = 0，相邻 = 1，……；不可达 = -1。
func zone_hops(za: String, zb: String) -> int:
	if not _hops.has(za):
		return -1
	return int((_hops[za] as Dictionary).get(zb, -1))


## 两单位间的 zone-hop 距离（不可达 = -1）。
func unit_hops(a: String, b: String) -> int:
	return zone_hops(zone_of(a), zone_of(b))


## zone_id 邻接的敌方（owner=enemy）接触边数（surrounded 的拓扑基础，锚定 test_tactical_map_spec 定义）。
func enemy_contact_count(zone_id: String) -> int:
	if not _adj.has(zone_id):
		return 0
	var n: int = 0
	for other in (_adj[zone_id] as Array):
		if _zone_owner.get(other, "") == "enemy":
			n += 1
	return n


## 被围 = 所在 zone 邻接 >=2 敌方接触边（COMBAT_DESIGN §1 / 断言 6 的 surrounded 重定义）。
func is_surrounded(zone_id: String) -> bool:
	return enemy_contact_count(zone_id) >= 2


## uid 邻接的**敌方单位数**（近战可及 = zone-hop <= 1 的对侧存活单位）。breakout「未被 N 人邻接才可脱身」
## 的 pin 度量（COMBAT_DESIGN §3；ActionExecutor.PIN_THRESHOLD 消费）。与 enemy_contact_count 区分：后者数
## **zone 邻接边**（拓扑，与在场单位无关），本查询数**在场敌方单位**（随歼灭而降 → escape 随敌减而开）。
## T1 provisional：邻接 = zone-hop <= 1（与 all_adjacent_enemies/BASIC_ATTACK_REACH 一致；cell 级邻接待走位闭合，C6 复议）。
func adjacent_enemy_count(uid: String) -> int:
	if not _units.has(uid):
		return 0
	var side: String = (_units[uid] as Dictionary)["side"]
	var az: String = (_units[uid] as Dictionary)["zone"]
	var n: int = 0
	for other in alive_ids():
		if other == uid or side_of(other) == side:
			continue
		var h: int = zone_hops(az, zone_of(other))
		if h >= 0 and h <= 1:
			n += 1
	return n


func exit_zone() -> String:
	return _map.exit_zone


## from_zone → to_zone 任一最短路径上的 zone 集合（含 to_zone、不含 from_zone）。
## 判据：hops(from,z) + hops(z,to) == hops(from,to) 且 z != from。to 不可达 → []。blocker_enemy 用。
func zones_on_shortest_path(from_zone: String, to_zone: String) -> Array:
	var total: int = zone_hops(from_zone, to_zone)
	if total < 0:
		return []
	var out: Array = []
	for z in _zone_owner:
		if z == from_zone:
			continue
		var d1: int = zone_hops(from_zone, z)
		var d2: int = zone_hops(z, to_zone)
		if d1 >= 0 and d2 >= 0 and d1 + d2 == total:
			out.append(z)
	out.sort()
	return out


# ---------- 归一化助手（fail-loud 由 create 兜；此处只做类型收窄） ----------

func _bfs_hops(start: String) -> Dictionary:
	var dist: Dictionary = {start: 0}
	var queue: Array = [start]
	var head: int = 0
	while head < queue.size():
		var cur: String = queue[head]
		head += 1
		for nb in (_adj[cur] as Array):
			if not dist.has(nb):
				dist[nb] = int(dist[cur]) + 1
				queue.append(nb)
	return dist


func _opt_int(raw: Dictionary, key: String, default_val: int) -> int:
	if not raw.has(key):
		return default_val
	# 运行时视图：要求真 int（快照由引擎内装配，非 JSON 边界；类型不符是装配 bug）。
	if typeof(raw[key]) != TYPE_INT:
		push_error("BattleView.create: unit 字段 '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return default_val
	return raw[key]


func _opt_string_array(raw: Dictionary, key: String) -> Array:
	if not raw.has(key):
		return []
	var v: Variant = raw[key]
	if typeof(v) != TYPE_ARRAY:
		push_error("BattleView.create: unit 字段 '%s' 必须是数组" % key)
		return []
	var out: Array = []
	for e in v:
		if typeof(e) == TYPE_STRING:
			out.append(e)
	return out


func _opt_int_map(raw: Dictionary, key: String) -> Dictionary:
	if not raw.has(key):
		return {}
	var v: Variant = raw[key]
	if typeof(v) != TYPE_DICTIONARY:
		push_error("BattleView.create: unit 字段 '%s' 必须是对象" % key)
		return {}
	var out: Dictionary = {}
	for k in (v as Dictionary):
		if typeof(k) == TYPE_STRING and typeof(v[k]) == TYPE_INT:
			out[k] = v[k]
	return out
