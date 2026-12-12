class_name ActionExecutor
extends RefCounted
## 出手执行器（combat_lab C3）：冷却 + 优先级扫描。给定 BattleView + actor 的 LoadoutDef + skill 库，
## 按**决策顺位契约**产出一个 Decision（选中的行动 + 每决策 rule_fire trace）。纯静态、确定性，不依赖
## Node/场景树，不消费 RNG（目标 tie-break 全确定，见 TargetRules）——故天然满足「扫荡等价性」不变量。
##
## 决策顺位契约（一行硬契约，combat_lab/CLAUDE.md；任何特殊情况不许绕过该序列）：
##   stance 隐藏行（置顶） > 槽 1→4 扫描 > stance 兜底行 > 普攻/移动
## 每个 Action 必须标注来源（source）+ 规则行 id（row_id）+ 槽位（slot_index）——结构不变量 ②。
##
## 一行（slot / stance 隐藏 / stance 兜底）的放行判据（全满足才 fire，短路取第一个）：
##   招存在 ∧ 充能未耗尽（charges_per_battle）∧ CD 就绪 ∧ 内力够 ∧ 目标规则选出 >=1 合法目标 ∧ [T2 条件门为真]。
##   任一不满足 → skip 并记 rule_fire（reason）。全不放行 → 普攻（近敌 melee）/ 移动（推进）/ 空过。
##   **[T2 条件门]（C9a）**：条件是「本槽是否释放」的布尔门（出手条件库 ConditionRules，每槽 ≤1 条件）。
##   target_has_status 引用**已选目标**，故求值置于目标选择之后（放行判据是合取，求值顺序不改布尔结果）；不满足
##   → skip R_CONDITION_FALSE（rule_fire 留「为什么没放」）。条件门只判槽内是否释放，**不绕过决策顺位契约**。
##
## stance（T1 两档，COMBAT_DESIGN §3）：
##   - **kill（基线）**：无隐藏/兜底行修饰——_stance_hidden_rows / _stance_fallback_rows 返回 []（cautious/snatch
##     归 stance 完整版，schema 已保留枚举）。
##   - **breakout（C5 实装，C6 补捕网禁轻功门）**：隐藏行（置顶）= ①「被网 → 挣脱招置顶」（actor 身上有某槽招可
##     remove_status 的状态 → 促该招置顶，捕网是其典型触发）②「向 exit 撤离（轻功优先）」（**未被 immobilize 状态封锁**
##     ∧ exit 可达 ∧ 未被 PIN_THRESHOLD 人邻接 → move）；兜底行 = 「破阻」（近战范围有挡路者 → 普攻挡路者，开逃脱路，
##     COMBAT_DESIGN §3「攻击目标强制挡路者」）。脱离值累积 + 抵达 exit 判逃脱胜利 = EscapeModel + C7 结算层驱动，
##     执行器只**产出**撤离决策不累积。**捕网禁轻功（C6）**：actor 带 immobilize 域状态（decide 的 immobilize_statuses，
##     如 status.net）→ 撤离行被门拦（R_IMMOBILIZED），须先经①挣脱——收口 C5『被网但无挣脱招仍可 flee』。
##
## 条件门（T2/C9a，COMBAT_DESIGN §2）：slot 可带 ≤1 个条件（出手条件库 ConditionRules），在**目标选定后**求值
## （见 _eval_skill_row）——满足才放行，不满足记 R_CONDITION_FALSE 并扫下一行。T1 内容 conditions 恒空 → 条件
## 循环零迭代 → 既有行为逐位不变。rule_fire 只记录**扫描到的行**（自顶至放行行含），放行行之后的行短路未扫。

## Decision.source / rule_fire 行来源。
const SRC_STANCE_HIDDEN := "stance_hidden"
const SRC_SLOT := "slot"
const SRC_STANCE_FALLBACK := "stance_fallback"
const SRC_BASIC_ATTACK := "basic_attack"
const SRC_MOVE := "move"
const SRC_IDLE := "idle"

## rule_fire.reason（放行 = SELECTED；其余为 skip 原因，服务「这招为什么没放」战报归因）。
const R_SELECTED := "selected"
const R_UNKNOWN_SKILL := "unknown_skill"
const R_NO_CHARGES := "no_charges"
const R_COOLDOWN := "cooldown"
const R_INSUFFICIENT_QI := "insufficient_qi"
const R_CONDITION_FALSE := "condition_false"      # C9a：T2 条件门不满足（如 target_has_status 目标无该状态）→ 该槽本回合不放
const R_NO_LEGAL_TARGET := "no_legal_target"
const R_STANCE_SUPPRESSED := "stance_suppressed"  # T2/stance 完整版预留（cautious 高耗招压后等）
const R_NO_ESCAPE_ROUTE := "no_escape_route"      # breakout 撤离行 skip：无 exit / 不可达 / 被 PIN 人邻接
const R_IMMOBILIZED := "immobilized"              # C6 捕网禁轻功：actor 带 immobilize 状态 → 撤离行被封（须先挣脱）

## 行 kind：普通招行走 skill 求值；stance 行可为非招行（flee=向 exit 撤离 / basic_strike=定向普攻）。
const KIND_SKILL := "skill"
const KIND_FLEE := "flee"
const KIND_BASIC_STRIKE := "basic_strike"

## stance 值（对齐 LoadoutDef stance 枚举；执行器只区分 breakout 修饰与其余基线）。
const STANCE_BREAKOUT := "breakout"

## breakout 隐藏/兜底行 row_id（战报归因 + 决策顺位结构断言消费）。
const ROW_BREAKOUT_CLEANSE := "breakout_cleanse"
const ROW_BREAKOUT_FLEE := "breakout_flee"
const ROW_BREAKOUT_BLOCKER := "breakout_blocker"

const BASIC_ATTACK_REACH := 1     # 普攻 = melee 近敌（zone-hop <= 1）
const PIN_THRESHOLD := 3          # breakout：被 >= 此数敌方单位邻接 = 被困、无法脱身（COMBAT_DESIGN §3「未被 3 人邻接」）


## 主入口：为 view.actor_id() 决策。loadout = 该 actor 的出手配置；skill_defs = {skill_id: SkillDef}。
## immobilize_statuses（C6，可选）= immobilize 域状态 id 集合（禁轻功；来源 data/registries/immobilize_status_registry.json，
## 由 C7 装配器注入）——actor 带其中任一状态 → breakout 撤离行被封（捕网禁轻功，见 _eval_flee）。默认空 = 门惰性
## （T1 seed 无 status 内容故恒空，合成内容单测覆盖），故不破坏既有 breakout 行为。
## 返回 Decision（见文件头）；view/loadout 非法 → push_error 返回 idle 决策（fail-loud 但不崩，便于 sim 兜）。
static func decide(view: BattleView, loadout: LoadoutDef, skill_defs: Dictionary, immobilize_statuses: Array = []) -> Dictionary:
	if view == null or loadout == null:
		push_error("ActionExecutor.decide: view/loadout 不能为 null")
		return _idle_decision("", [], "view/loadout 非法")
	var actor: String = view.actor_id()
	var trace: Array = []

	# ---- 阶段 A：stance 隐藏行（置顶）。kill 基线空；breakout = 挣脱/撤离行。----
	for row in _stance_hidden_rows(loadout.stance, view, loadout, skill_defs):
		var res: Dictionary = _eval_row(view, actor, row, skill_defs, immobilize_statuses)
		trace.append(_trace_of(row, res))
		if res["fired"]:
			return _decision(actor, SRC_STANCE_HIDDEN, row, res, trace)

	# ---- 阶段 B：槽 1→4 扫描（槽序 = 优先级）----
	for i in loadout.slots.size():
		var slot: Dictionary = loadout.slots[i]
		var row := {
			"row_id": "slot_%d" % i,
			"slot_index": i,
			"skill_id": slot.get("skill_id", ""),
			"target_rule": slot.get("target_rule", ""),
			"conditions": slot.get("conditions", []),
		}
		var res: Dictionary = _eval_row(view, actor, row, skill_defs, immobilize_statuses)
		trace.append(_trace_of(row, res))
		if res["fired"]:
			return _decision(actor, SRC_SLOT, row, res, trace)

	# ---- 阶段 C：stance 兜底行。kill 基线空；breakout = 破阻行。----
	for row in _stance_fallback_rows(loadout.stance, view, loadout, skill_defs):
		var res: Dictionary = _eval_row(view, actor, row, skill_defs, immobilize_statuses)
		trace.append(_trace_of(row, res))
		if res["fired"]:
			return _decision(actor, SRC_STANCE_FALLBACK, row, res, trace)

	# ---- 阶段 D：普攻 / 移动 / 空过 ----
	return _fallback_action(view, actor, trace)


# ---------- stance 阶段钩子（kill 基线空；breakout C5 实装）----------

## stance 隐藏行（置顶优先）。返回 row 规格数组（{kind, row_id, slot_index, skill_id, target_rule, conditions}）。
## kill 及其余基线 stance 返回 []。breakout 顺序（短路取第一个放行）：
##   ① 被网 → 挣脱招置顶（有 remove_status 命中 actor 当前状态的槽招）；② 向 exit 撤离（轻功优先）。
## ①在②之上：被网时轻功被封（捕网禁轻功属 C6），须先挣脱再跑——故 cleanse 先于 flee。
static func _stance_hidden_rows(stance: String, view: BattleView, loadout: LoadoutDef, skill_defs: Dictionary) -> Array:
	if stance != STANCE_BREAKOUT or view == null or loadout == null:
		return []
	var actor: String = view.actor_id()
	var rows: Array = _breakout_cleanse_rows(view, actor, loadout, skill_defs)
	rows.append({
		"kind": KIND_FLEE, "row_id": ROW_BREAKOUT_FLEE, "slot_index": -1,
		"skill_id": "", "target_rule": "", "conditions": [],
	})
	return rows


## stance 兜底行（槽扫描之后、普攻之前）。kill 基线返回 []。breakout：破阻——近战范围有挡路者则定向普攻之，
## 开逃脱路（COMBAT_DESIGN §3「攻击目标强制挡路者」）；置于此层 = 槽全废后、通用普攻（近敌）之前的降级。
static func _stance_fallback_rows(stance: String, view: BattleView, _loadout: LoadoutDef, _skill_defs: Dictionary) -> Array:
	if stance != STANCE_BREAKOUT or view == null:
		return []
	return [{
		"kind": KIND_BASIC_STRIKE, "row_id": ROW_BREAKOUT_BLOCKER, "slot_index": -1,
		"skill_id": "", "target_rule": "blocker_enemy", "conditions": [],
	}]


## breakout 挣脱行：扫槽找第一个「有 remove_status 效果、且其 status 正命中 actor 当前身上状态」的招 → 促其置顶。
## 捕网(net)是典型触发；T1 无 status 内容故 seed 不触发（同 C4 on_status_gained 惯例，由合成内容单测覆盖）。
## 语义细化（哪些 status 算「须先挣脱」）+ 捕网禁轻功的位移封锁归 C6/status 内容——本层只做内容驱动的置顶。
static func _breakout_cleanse_rows(view: BattleView, actor: String, loadout: LoadoutDef, skill_defs: Dictionary) -> Array:
	for i in loadout.slots.size():
		var slot: Dictionary = loadout.slots[i]
		var sid: String = slot.get("skill_id", "")
		if not skill_defs.has(sid):
			continue
		if _skill_cleanses_actor(view, actor, skill_defs[sid]):
			return [{
				"kind": KIND_SKILL, "row_id": ROW_BREAKOUT_CLEANSE, "slot_index": i,   # 标注真实来源槽（结构不变量②）
				"skill_id": sid, "target_rule": slot.get("target_rule", ""), "conditions": [],
			}]
	return []


## 该招是否能解除 actor 当前身上的某个状态（remove_status 效果的 status 命中 actor.statuses）。
static func _skill_cleanses_actor(view: BattleView, actor: String, skill: SkillDef) -> bool:
	for eff in skill.effects:
		if (eff as Dictionary).get("type", "") != "remove_status":
			continue
		var st: Variant = (eff as Dictionary).get("status", null)
		if st != null and view.has_status(actor, st):
			return true
	return false


# ---------- 单行求值 ----------

## 求值一行（slot / stance 行）。按 kind 分派：skill=常规招求值；flee=向 exit 撤离；basic_strike=定向普攻。
## immobilize_statuses 仅 flee 行消费（捕网禁轻功门）。返回 {fired:bool, reason, detail, skill_id, target_rule, target_ids}。
static func _eval_row(view: BattleView, actor: String, row: Dictionary, skill_defs: Dictionary, immobilize_statuses: Array) -> Dictionary:
	match row.get("kind", KIND_SKILL):
		KIND_FLEE:
			return _eval_flee(view, actor, immobilize_statuses)
		KIND_BASIC_STRIKE:
			return _eval_basic_strike(view, actor)
		_:
			return _eval_skill_row(view, actor, row, skill_defs)


## breakout 撤离行放行判据（依次）：actor 未被 immobilize 状态封锁（捕网禁轻功，C6）∧ 有 exit ∧ exit 可达 ∧
## 未被 PIN_THRESHOLD 敌方单位邻接。放行 = 声明「向 exit 撤离」（move 决策，实际位移 + 脱离值累积由 C7 结算；
## 轻功优先亦由结算层据 lightness_id 落地）。skill_id/target 均空。
##
## **捕网禁轻功门（C6）先于其余检查**：actor 带 immobilize 域状态（如 status.net）→ 轻功被封，撤离行 skip
## (R_IMMOBILIZED)。这收口 C5『被网但无挣脱招仍可 flee』的边：cleanse 行（挣脱，在本行之上）能解则先解、
## 本行不触；cleanse 缺/CD 时降级到本行才由此门拦下 → 落回槽/破阻/普攻（须先挣脱才能走，COMBAT_DESIGN §1/§3）。
static func _eval_flee(view: BattleView, actor: String, immobilize_statuses: Array) -> Dictionary:
	var netting: String = _actor_immobilizing_status(view, actor, immobilize_statuses)
	if not netting.is_empty():
		return _row_result(false, R_IMMOBILIZED, "被 '%s' 禁轻功（须先挣脱）" % netting, "", "", [])
	var exit_z: String = view.exit_zone()
	if exit_z.is_empty():
		return _row_result(false, R_NO_ESCAPE_ROUTE, "拓扑无 exit zone（无逃脱路线）", "", "", [])
	var az: String = view.zone_of(actor)
	if view.zone_hops(az, exit_z) < 0:
		return _row_result(false, R_NO_ESCAPE_ROUTE, "exit（%s）不可达" % exit_z, "", "", [])
	var pin: int = view.adjacent_enemy_count(actor)
	if pin >= PIN_THRESHOLD:
		return _row_result(false, R_NO_ESCAPE_ROUTE, "被 %d 人邻接（>=%d 无法脱身）" % [pin, PIN_THRESHOLD], "", "", [])
	return _row_result(true, R_SELECTED, "向 exit（%s）撤离（轻功优先）" % exit_z, "", "", [])


## actor 身上第一个命中 immobilize 域的状态 id（空串 = 未被封）。immobilize_statuses 非数组/空 → 不封（门惰性）。
## 顺序按 immobilize_statuses 给定顺序（确定性归因；同 breakout_cleanse 的内容驱动风格，不硬编码 status id 进逻辑）。
static func _actor_immobilizing_status(view: BattleView, actor: String, immobilize_statuses: Array) -> String:
	if immobilize_statuses.is_empty():
		return ""
	for s in immobilize_statuses:
		if typeof(s) == TYPE_STRING and view.has_status(actor, s):
			return s
	return ""


## breakout 破阻行放行判据：近战范围（zone-hop <= BASIC_ATTACK_REACH）内有挡路者（位于 actor→exit 最短路上的敌）
## → 普攻之。无 exit / 路径无近战挡路者 → skip（降级到通用普攻近敌）。skill_id 空（= 普攻），target_rule=blocker_enemy。
static func _eval_basic_strike(view: BattleView, actor: String) -> Dictionary:
	var tgt: String = _basic_blocker_enemy(view, actor)
	if tgt.is_empty():
		return _row_result(false, R_NO_LEGAL_TARGET, "近战范围无挡路者（无 exit / 无可及路径敌）", "", "blocker_enemy", [])
	return _row_result(true, R_SELECTED, "破阻普攻 → %s" % tgt, "", "blocker_enemy", [tgt])


## 求值一个招行（slot / breakout 挣脱行）。返回 {fired:bool, reason, detail, skill_id, target_rule, target_ids}。
static func _eval_skill_row(view: BattleView, actor: String, row: Dictionary, skill_defs: Dictionary) -> Dictionary:
	var skill_id: String = row.get("skill_id", "")
	if not skill_defs.has(skill_id):
		return _row_result(false, R_UNKNOWN_SKILL, "招 '%s' 不在 skill 库" % skill_id, skill_id, "", [])
	var skill: SkillDef = skill_defs[skill_id]

	# 充能预算（charges_per_battle）：null = 不限（T1 主动招）；非 null 且已耗尽 → skip。
	if skill.charges_per_battle != null and view.charges_spent(actor, skill_id) >= int(skill.charges_per_battle):
		return _row_result(false, R_NO_CHARGES, "充能耗尽（%d/%d）" % [view.charges_spent(actor, skill_id), int(skill.charges_per_battle)], skill_id, "", [])

	# CD 就绪。
	var cd: int = view.cooldown_remaining(actor, skill_id)
	if cd > 0:
		return _row_result(false, R_COOLDOWN, "冷却中（剩 %d 回合）" % cd, skill_id, "", [])

	# 内力够。
	if view.qi_of(actor) < skill.qi_cost:
		return _row_result(false, R_INSUFFICIENT_QI, "内力不足（%d < %d）" % [view.qi_of(actor), skill.qi_cost], skill_id, "", [])

	# 目标规则：槽内规则优先，缺则用招的默认；仍空 → 无合法目标（内容应显式声明 target_rule_default）。
	var rule: String = row.get("target_rule", "")
	if rule.is_empty():
		rule = skill.target_rule_default
	if rule.is_empty():
		return _row_result(false, R_NO_LEGAL_TARGET, "无目标规则（缺 target_rule / target_rule_default）", skill_id, "", [])

	var targets: Array = TargetRules.select(view, actor, rule, skill)
	if targets.is_empty():
		return _row_result(false, R_NO_LEGAL_TARGET, "目标规则 '%s' 无合法目标" % rule, skill_id, rule, [])

	# [T2 条件门]（C9a）——每槽 ≤1 条件（LoadoutDef.CONDITIONS_MAX）。条件是「本槽是否释放」的布尔门（出手
	# 条件库 ConditionRules），对**已选目标集**求值（target_has_status 引用目标，故置于目标选择之后——放行判据
	# 是合取，求值顺序不改布尔结果）。不满足 → 该槽 skip（R_CONDITION_FALSE，rule_fire 留「为什么没放」），
	# 决策顺位继续扫下一行——**不新造穿越 stance/槽序的特殊路径**（条件门只判「槽内是否释放」）。T1 内容 conditions
	# 恒空 → 本循环零迭代 → 既有行为逐位不变（--matrix identity）。
	var conds: Array = row.get("conditions", [])
	for cond in conds:
		if not ConditionRules.evaluate(view, cond, targets):
			return _row_result(false, R_CONDITION_FALSE, "条件不满足：%s" % ConditionRules.describe(cond), skill_id, rule, targets)

	return _row_result(true, R_SELECTED, "放行：%s → %s" % [rule, ", ".join(PackedStringArray(targets))], skill_id, rule, targets)


# ---------- 普攻 / 移动 / 空过 ----------

static func _fallback_action(view: BattleView, actor: String, trace: Array) -> Dictionary:
	# 普攻 = 近敌 melee（zone-hop <= BASIC_ATTACK_REACH）。
	var nearest: String = _basic_nearest_enemy(view, actor)
	if not nearest.is_empty():
		var res := _row_result(true, R_SELECTED, "普攻 → %s" % nearest, "", "nearest_enemy", [nearest])
		var row := {"row_id": "basic_attack", "slot_index": -1, "skill_id": "", "target_rule": "nearest_enemy"}
		trace.append(_trace_of(row, res))
		return _decision(actor, SRC_BASIC_ATTACK, row, res, trace)

	# 有活敌但不在 melee → 推进（移动）。目标位移由 sim 结算，本决策只声明「推进」。
	if _has_live_enemy(view, actor):
		var row := {"row_id": "move", "slot_index": -1, "skill_id": "", "target_rule": ""}
		var res := _row_result(true, R_SELECTED, "无近敌可攻，向最近敌推进", "", "", [])
		trace.append(_trace_of(row, res))
		return _decision(actor, SRC_MOVE, row, res, trace)

	# 无活敌 → 空过。
	var idle_row := {"row_id": "idle", "slot_index": -1, "skill_id": "", "target_rule": ""}
	var idle_res := _row_result(true, R_SELECTED, "无可行动（无活敌）", "", "", [])
	trace.append(_trace_of(idle_row, idle_res))
	return _decision(actor, SRC_IDLE, idle_row, idle_res, trace)


## 最近的可 melee 敌（存活、对侧、zone-hop <= BASIC_ATTACK_REACH），确定性 tie-break（hop→id）。空串 = 无。
static func _basic_nearest_enemy(view: BattleView, actor: String) -> String:
	var side: String = view.side_of(actor)
	var az: String = view.zone_of(actor)
	var best: String = ""
	var best_hop: int = 0
	for uid in view.alive_ids():
		if view.side_of(uid) == side:
			continue
		var h: int = view.zone_hops(az, view.zone_of(uid))
		if h < 0 or h > BASIC_ATTACK_REACH:
			continue
		if best.is_empty() or h < best_hop or (h == best_hop and uid < best):
			best = uid
			best_hop = h
	return best


## 近战可及的挡路者（存活、对侧、位于 actor→exit 最短路 zone 上、zone-hop <= BASIC_ATTACK_REACH），
## 确定性 tie-break（hop→id）。空串 = 无（无 exit / 路径无近战敌）。breakout 破阻兜底用。
static func _basic_blocker_enemy(view: BattleView, actor: String) -> String:
	var exit_z: String = view.exit_zone()
	if exit_z.is_empty():
		return ""
	var az: String = view.zone_of(actor)
	var path: Array = view.zones_on_shortest_path(az, exit_z)
	if path.is_empty():
		return ""
	var side: String = view.side_of(actor)
	var best: String = ""
	var best_hop: int = 0
	for uid in view.alive_ids():
		if view.side_of(uid) == side:
			continue
		if not path.has(view.zone_of(uid)):
			continue
		var h: int = view.zone_hops(az, view.zone_of(uid))
		if h < 0 or h > BASIC_ATTACK_REACH:
			continue
		if best.is_empty() or h < best_hop or (h == best_hop and uid < best):
			best = uid
			best_hop = h
	return best


static func _has_live_enemy(view: BattleView, actor: String) -> bool:
	var side: String = view.side_of(actor)
	for uid in view.alive_ids():
		if view.side_of(uid) != side:
			return true
	return false


# ---------- Decision / trace 构造 ----------

static func _row_result(fired: bool, reason: String, detail: String, skill_id: String, rule: String, targets: Array) -> Dictionary:
	return {"fired": fired, "reason": reason, "detail": detail, "skill_id": skill_id, "target_rule": rule, "target_ids": targets}


static func _trace_of(row: Dictionary, res: Dictionary) -> Dictionary:
	return {
		"row_id": row.get("row_id", ""),
		"slot_index": row.get("slot_index", -1),
		"skill_id": res["skill_id"],
		"target_rule": res["target_rule"],
		"outcome": "fired" if res["fired"] else "skipped",
		"reason": res["reason"],
		"detail": res["detail"],
	}


static func _decision(actor: String, source: String, row: Dictionary, res: Dictionary, trace: Array) -> Dictionary:
	return {
		"actor_id": actor,
		"source": source,
		"row_id": row.get("row_id", ""),
		"slot_index": row.get("slot_index", -1),
		"skill_id": res["skill_id"],
		"target_rule": res["target_rule"],
		"target_ids": (res["target_ids"] as Array).duplicate(),
		"rule_fire": trace,
	}


static func _idle_decision(actor: String, trace: Array, detail: String) -> Dictionary:
	return {
		"actor_id": actor,
		"source": SRC_IDLE,
		"row_id": "idle",
		"slot_index": -1,
		"skill_id": "",
		"target_rule": "",
		"target_ids": [],
		"rule_fire": trace if not trace.is_empty() else [{"row_id": "idle", "slot_index": -1, "skill_id": "", "target_rule": "", "outcome": "fired", "reason": R_SELECTED, "detail": detail}],
	}
