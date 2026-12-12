class_name TargetRules
extends RefCounted
## 出手规则系统的『目标规则库』（12 个，闭集）——combat_lab C3。给定 BattleView + actor + 一招 SkillDef，
## 选出该招的合法目标 id 列表（空 = 无合法目标 → 执行器该槽 skip）。纯静态查询，不依赖 Node/场景树。
##
## 词库单一权威 = data/registries/target_rule_registry.json；RULE_IDS / TARGET_KINDS 与之由
## test_target_rules.gd 的 drift 门锁死。目标规则库 / 条件库 / tag 词库三者永久分离（CONTRACT 红线）。
##
## 可达半径（reach）：skill.range 落为 zone-hop 半径——range 0 = 仅自身；range>=1 = hop 0..range 可达
## （距离模型见 BattleView）。target_kind ∈ enemy/ally/self 决定候选侧；死单位（hp<=0）一律排除。
##
## tie-break 全确定性（无 RNG）：主键（血量/威胁/…）→ zone-hop → 同 zone 内 cell Chebyshev → id 字典序。
## 故 select 是纯函数，天然满足「扫荡等价性」结构不变量；目标选择的随机性（若日后需要）另议，不在 T1。
##
## enemy_with_status 是 T3 承接链钩子：欲匹配的状态取自 skill.consume_status（T3 占位字段，T1 内容恒 null）——
## 规则已接线但对 T1 内容惰性（consume_status 为 null → 无目标）；语义实装归 T3，勿在此实现消耗。

## 12 目标规则 id（唯一权威顺序，对齐 registry rules[].id；drift 门锁死）。
const RULE_IDS: PackedStringArray = [
	"nearest_enemy", "lowest_hp_enemy", "highest_threat_enemy",
	"priority_crossbow", "priority_controller", "enemy_leader",
	"densest_cell_enemy", "blocker_enemy", "self",
	"lowest_hp_ally", "all_adjacent_enemies", "enemy_with_status",
]

## rule_id -> 目标侧（enemy/ally/self）。与 registry rules[].target_kind drift 门锁死。
const TARGET_KINDS := {
	"nearest_enemy": "enemy", "lowest_hp_enemy": "enemy", "highest_threat_enemy": "enemy",
	"priority_crossbow": "enemy", "priority_controller": "enemy", "enemy_leader": "enemy",
	"densest_cell_enemy": "enemy", "blocker_enemy": "enemy", "self": "self",
	"lowest_hp_ally": "ally", "all_adjacent_enemies": "enemy", "enemy_with_status": "enemy",
}

## 单位角色 token（priority_*/enemy_leader 消费）。unit.roles 由 sim 从 CharacterState 映射（C7）——
## 非 skill tag，故不进 tag_registry combat 域；角色词库若需 lint 归 npc lab（unit 内容在别的 lab）。
const ROLE_CROSSBOW := "crossbow"
const ROLE_CONTROLLER := "controller"
const ROLE_LEADER := "leader"

const ADJACENT_HOPS := 1     # all_adjacent_enemies：邻接 = zone-hop <= 1


static func is_rule(rule_id: String) -> bool:
	return RULE_IDS.has(rule_id)


static func target_kind(rule_id: String) -> String:
	return TARGET_KINDS.get(rule_id, "")


## 选目标。返回目标 id 数组（有序、确定性）；空 = 无合法目标。未知 rule_id → push_error 返回 []。
static func select(view: BattleView, actor_id: String, rule_id: String, skill: SkillDef) -> Array:
	if not RULE_IDS.has(rule_id):
		push_error("TargetRules.select: 未知目标规则 '%s'（12 规则库外）" % rule_id)
		return []
	if view == null or skill == null or not view.has_unit(actor_id):
		push_error("TargetRules.select: view/skill/actor 非法")
		return []

	var kind: String = TARGET_KINDS[rule_id]
	var reach: int = skill.attack_range
	var cands: Array = _reachable(view, actor_id, kind, reach)

	match rule_id:
		"self":
			return cands                                      # kind=self：_reachable 已给 [actor]
		"nearest_enemy", "lowest_hp_ally":
			# nearest：主键恒 0（纯距离）；lowest_hp_ally：主键 = 血量。
			var primary: Callable = (func(_u): return 0) if rule_id == "nearest_enemy" \
					else (func(u): return view.hp_of(u))
			return _first(_ranked(view, actor_id, cands, primary))
		"lowest_hp_enemy":
			return _first(_ranked(view, actor_id, cands, func(u): return view.hp_of(u)))
		"highest_threat_enemy":
			return _first(_ranked(view, actor_id, cands, func(u): return -view.threat_from(actor_id, u)))
		"priority_crossbow":
			return _first(_ranked(view, actor_id, _by_role(view, cands, ROLE_CROSSBOW), func(_u): return 0))
		"priority_controller":
			return _first(_ranked(view, actor_id, _by_role(view, cands, ROLE_CONTROLLER), func(_u): return 0))
		"enemy_leader":
			return _first(_ranked(view, actor_id, _by_role(view, cands, ROLE_LEADER), func(_u): return 0))
		"all_adjacent_enemies":
			var az: String = view.zone_of(actor_id)
			var adj: Array = []
			for u in cands:
				if view.zone_hops(az, view.zone_of(u)) <= ADJACENT_HOPS:
					adj.append(u)
			return _ranked(view, actor_id, adj, func(_u): return 0)   # 多目标：返回全部
		"blocker_enemy":
			return _first(_ranked(view, actor_id, _blockers(view, actor_id, cands), func(_u): return 0))
		"enemy_with_status":
			var status_id: Variant = skill.consume_status
			if status_id == null or (status_id as String).is_empty():
				return []                                     # T1：无承接状态 → 惰性无目标
			var with_status: Array = []
			for u in cands:
				if view.has_status(u, status_id):
					with_status.append(u)
			return _first(_ranked(view, actor_id, with_status, func(_u): return 0))
		"densest_cell_enemy":
			return _densest_cell(view, actor_id, cands)
	return []


# ---------- 候选集与过滤 ----------

## 按 kind 取可达候选：self → [actor]；ally/enemy → 存活、正确侧、reach 内。
## reach（range）：0 = 仅自身（ally/enemy 得空）；>=1 = zone-hop 0..range。
static func _reachable(view: BattleView, actor_id: String, kind: String, reach: int) -> Array:
	if kind == "self":
		return [actor_id]
	var side: String = view.side_of(actor_id)
	var az: String = view.zone_of(actor_id)
	var out: Array = []
	if reach <= 0:
		return out                                            # range 0 = 仅自身，非 self kind 无候选
	for uid in view.alive_ids():
		if uid == actor_id:
			continue
		var u_side: String = view.side_of(uid)
		if kind == "ally" and u_side != side:
			continue
		if kind == "enemy" and u_side == side:
			continue
		var h: int = view.zone_hops(az, view.zone_of(uid))
		if h < 0 or h > reach:
			continue
		out.append(uid)
	return out


static func _by_role(view: BattleView, cands: Array, role: String) -> Array:
	var out: Array = []
	for u in cands:
		if view.has_role(u, role):
			out.append(u)
	return out


## 挡路者：位于 actor zone → exit_zone 最短路径 zone 上的敌（无 exit / 路径无敌 → []）。
static func _blockers(view: BattleView, actor_id: String, cands: Array) -> Array:
	var exit: String = view.exit_zone()
	if exit.is_empty():
		return []
	var path_zones: Array = view.zones_on_shortest_path(view.zone_of(actor_id), exit)
	if path_zones.is_empty():
		return []
	var out: Array = []
	for u in cands:
		if path_zones.has(view.zone_of(u)):
			out.append(u)
	return out


## 敌最密集格：取 (zone,cell) 敌数最多的格，返回其代表敌（该格内 nearest）。
## 多格并列 → 取代表敌 nearest 的那格。返回单元素数组；legacy simulator 不会再按 SkillDef.aoe 展开目标。
static func _densest_cell(view: BattleView, actor_id: String, cands: Array) -> Array:
	if cands.is_empty():
		return []
	var groups: Dictionary = {}
	for u in cands:
		var cell: Array = view.cell_of(u)
		var key: String = "%s|%d,%d" % [view.zone_of(u), cell[0], cell[1]]
		if not groups.has(key):
			groups[key] = []
		(groups[key] as Array).append(u)
	var max_count: int = 0
	for key in groups:
		max_count = max(max_count, (groups[key] as Array).size())
	var reps: Array = []
	for key in groups:
		if (groups[key] as Array).size() == max_count:
			reps.append(_ranked(view, actor_id, groups[key], func(_u): return 0)[0])
	return _first(_ranked(view, actor_id, reps, func(_u): return 0))


# ---------- 排序（确定性）：主键 → zone-hop → cell Chebyshev（同 zone）→ id ----------

## 按复合键升序排列候选；primary 为 Callable(uid)->int（主键）。返回排序后的新数组。
static func _ranked(view: BattleView, actor_id: String, cands: Array, primary: Callable) -> Array:
	var az: String = view.zone_of(actor_id)
	var keys: Dictionary = {}
	for u in cands:
		keys[u] = [int(primary.call(u)), view.zone_hops(az, view.zone_of(u)), _cheb(view, actor_id, u), u]
	var arr: Array = cands.duplicate()
	arr.sort_custom(func(a, b):
		var ka: Array = keys[a]
		var kb: Array = keys[b]
		for i in 3:
			if ka[i] != kb[i]:
				return ka[i] < kb[i]
		return ka[3] < kb[3]
	)
	return arr


static func _first(arr: Array) -> Array:
	return [arr[0]] if not arr.is_empty() else []


## 同 zone 内 cell Chebyshev 距离；跨 zone 无意义 → 0（排序退化为 zone-hop 主导）。
static func _cheb(view: BattleView, actor_id: String, uid: String) -> int:
	if view.zone_of(actor_id) != view.zone_of(uid):
		return 0
	var a: Array = view.cell_of(actor_id)
	var b: Array = view.cell_of(uid)
	return max(abs(a[0] - b[0]), abs(a[1] - b[1]))
