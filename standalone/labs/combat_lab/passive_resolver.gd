class_name PassiveResolver
extends RefCounted
## 被动心法触发器求值 + 反应预算（combat_lab C4）。给定 BattleView + actor 的 LoadoutDef（passive_id）+ 心法库
## + 一个**触发事件**，判定该被动是否发动，产出一个 Reaction（是否发动 + 待施效果 + passive_fire trace）。
## 纯静态、确定性，不依赖 Node/场景树，**不消费 RNG**（效果掷骰——如 effect.chance——归结算层 C7；此处只做
## 触发门控）。是 ActionExecutor（主动出手）的反应侧对应物：执行器扫「我该出什么招」，本类答「被动该不该发动」。
##
## 放行判据（全满足才发动，短路记单条 passive_fire）：
##   装了被动（passive_id 非空）∧ 心法存在于库 ∧ 心法 trigger == 事件 trigger ∧ [触发条件为真] ∧ 反应预算未耗尽。
## 触发条件（仅两个带参触发器有条件，其余 5 个 trigger 匹配即为真）：
##   on_hp_below      → actor hp/hp_max < trigger_param（万分比，整数比较 hp*10000 < param*hp_max）；
##   on_status_gained → 事件携带的 status == trigger_param。
## 门控顺序 = trigger 匹配 → 条件 → 预算：条件不满足的被动不算「本可发动但没预算」，故预算最后查。
##
## 效果**不在此施加**（伤害/护盾/状态与 effect.chance 掷骰归 C7 结算层）；本类只返回「该发动 + 效果清单」，
## 并**不自增** charges_spent（预算消耗由 C7 在真正施加时落账，与执行器只读 charges_spent 同构）。
##
## 事件由 C7 结算层在推演中产出（每次受击 emit on_hit_taken、每次击杀 emit on_kill……）；本类只消费格式良好的事件。

## Reaction.reason / passive_fire.reason（发动 = SELECTED；其余为未发动原因，服务战报「被动为何没发动」归因）。
const R_SELECTED := "selected"
const R_NO_PASSIVE := "no_passive"            # loadout 未装被动（passive_id 空）
const R_UNKNOWN_MINDLAW := "unknown_mindlaw"  # passive_id 不在心法库
const R_TRIGGER_MISMATCH := "trigger_mismatch"  # 心法 trigger 与事件 trigger 不符
const R_CONDITION_FALSE := "condition_false"   # 带参触发器条件不满足（hp 阈值 / status 不匹配）
const R_NO_CHARGES := "no_charges"             # 反应预算耗尽


## 主入口：为 view.actor_id() 就一个触发事件求值被动反应。
## event = {"trigger": String（∈ MindlawDef.TRIGGERS）, "status": String（on_status_gained 用，可选）}。
## 返回 Reaction（见文件头）；view/loadout/event 非法 → push_error 返回未发动 Reaction（fail-loud 但不崩）。
static func react(view: BattleView, loadout: LoadoutDef, mindlaw_defs: Dictionary, event: Dictionary) -> Dictionary:
	if view == null or loadout == null:
		push_error("PassiveResolver.react: view/loadout 不能为 null")
		return _reaction("", "", "", R_NO_PASSIVE, "view/loadout 非法", [])
	var actor: String = view.actor_id()
	var event_trigger: String = event.get("trigger", "")
	if typeof(event.get("trigger", null)) != TYPE_STRING or not MindlawDef.TRIGGERS.has(event_trigger):
		push_error("PassiveResolver.react: event.trigger 必须 ∈ %s，得到 %s" % [MindlawDef.TRIGGERS, event.get("trigger", null)])
		return _reaction(actor, "", event_trigger, R_TRIGGER_MISMATCH, "事件 trigger 非法", [])

	# 装了被动？
	var pid: String = loadout.passive_id
	if pid.is_empty():
		return _reaction(actor, "", event_trigger, R_NO_PASSIVE, "未装被动心法", [])

	# 心法在库？
	if not mindlaw_defs.has(pid):
		return _reaction(actor, pid, event_trigger, R_UNKNOWN_MINDLAW, "心法 '%s' 不在心法库" % pid, [])
	var ml: MindlawDef = mindlaw_defs[pid]

	# trigger 匹配？
	if ml.trigger != event_trigger:
		return _reaction(actor, pid, event_trigger, R_TRIGGER_MISMATCH, "心法触发器 '%s' != 事件 '%s'" % [ml.trigger, event_trigger], [], ml.trigger)

	# 触发条件（带参触发器）。
	var cond: Array = _condition_holds(view, actor, ml, event)
	if not cond[0]:
		return _reaction(actor, pid, event_trigger, R_CONDITION_FALSE, cond[1], [], ml.trigger)

	# 反应预算。
	var spent: int = view.charges_spent(actor, pid)
	if spent >= ml.charges_per_battle:
		return _reaction(actor, pid, event_trigger, R_NO_CHARGES, "反应预算耗尽（%d/%d）" % [spent, ml.charges_per_battle], [], ml.trigger)

	# 发动：返回效果清单（施加归 C7）。
	return _reaction(actor, pid, event_trigger, R_SELECTED, "发动：%s（预算 %d/%d）" % [ml.trigger, spent + 1, ml.charges_per_battle], _effects_copy(ml.effects), ml.trigger)


## 触发条件判定，返回 [holds: bool, detail: String]。无参触发器恒 true；两个带参触发器各自条件。
static func _condition_holds(view: BattleView, actor: String, ml: MindlawDef, event: Dictionary) -> Array:
	match ml.trigger:
		"on_hp_below":
			var hp: int = view.hp_of(actor)
			var hp_max: int = int((view.unit(actor) as Dictionary).get("hp_max", 1))
			if hp_max <= 0:
				hp_max = 1
			var threshold: int = int(ml.trigger_param)
			# hp/hp_max < threshold/10000 ⇔ hp*10000 < threshold*hp_max（整数，避免浮点）。
			if hp * MindlawDef.BASIS_POINTS_MAX < threshold * hp_max:
				return [true, ""]
			return [false, "hp 未低于阈值（%d/%d ≥ %d‱）" % [hp, hp_max, threshold]]
		"on_status_gained":
			var gained: String = event.get("status", "")
			if gained == String(ml.trigger_param):
				return [true, ""]
			return [false, "获得状态 '%s' != 触发状态 '%s'" % [gained, ml.trigger_param]]
		_:
			return [true, ""]     # 无参触发器：trigger 匹配即条件为真


# ---------- Reaction / trace 构造 ----------

static func _reaction(actor: String, mindlaw_id: String, event_trigger: String, reason: String, detail: String, effects: Array, mindlaw_trigger := "") -> Dictionary:
	var fired: bool = reason == R_SELECTED
	return {
		"actor_id": actor,
		"mindlaw_id": mindlaw_id,
		"trigger": mindlaw_trigger,        # 心法自身的 trigger（未知/无被动时空串）
		"event_trigger": event_trigger,    # 事件的 trigger
		"fired": fired,
		"reason": reason,
		"effects": effects,                # 待施效果（发动才非空）；施加归 C7
		"passive_fire": {
			"mindlaw_id": mindlaw_id,
			"trigger": mindlaw_trigger,
			"event_trigger": event_trigger,
			"outcome": "fired" if fired else "skipped",
			"reason": reason,
			"detail": detail,
		},
	}


static func _effects_copy(effects: Array) -> Array:
	var out: Array = []
	for e in effects:
		out.append((e as Dictionary).duplicate(true))
	return out
