class_name ConditionRules
extends RefCounted
## 出手规则系统的『出手条件库』（T2 gambit-lite 条件门，combat_lab C9a）。给定 BattleView + 一槽的已选目标集，
## 求值该槽是否放行（条件为真 = 放行；为假 = 该槽本回合不放，决策顺位继续扫下一行）。纯静态查询，不依赖
## Node/场景树，不消费 RNG——故天然满足「扫荡等价性」结构不变量。
##
## **词库分离红线**（combat_lab/CLAUDE.md + CONTRACT）：目标规则库（TargetRules）/ 出手条件库（本类）/
## combat tag 词库（TagRegistry）/ element 词库四者**永久分离、禁止合并**；扩充红线：**不加万能条件**（任一
## 单项若能替代 ≥2 现有条件的组合用途则不进白名单）。target_has_status 是**有界条件**（单 status.* 参数），
## 不是万能条件 DSL；第二条件槽（AND/OR）归 T3，本类恒每槽 ≤1 条件（LoadoutDef.CONDITIONS_MAX）。
##
## 双职（同 TargetRules「元数据 + 运行时」并存范式）：
##   - **结构权威（loader 侧）**：`normalize_condition(raw)` 归一化条件对象 `{kind + 该 kind 的有界参数}`，
##     fail-loud。LoadoutDef._normalize_slot 委托本函数（同 MindlawDef 委托 SkillDef.normalize_effects 的范式）。
##   - **运行时门（执行器侧）**：`evaluate(view, condition, targets) -> bool`。ActionExecutor 在槽内目标选定后
##     调用；条件是「本槽是否释放」的布尔门，不满足 → 该槽 skip（R_CONDITION_FALSE），决策顺位继续扫下一行。
##     **决策顺位契约不被绕过**：条件门插在槽扫描的单行求值里（_eval_skill_row），不新造穿越 stance/槽序的特殊路径。
##
## **C9a 只落地首个条件 kind：`target_has_status`**（承接链入口/引爆门，COMBAT_DESIGN §2 T2）。语义 = 该槽
## 目标规则选出的目标中**至少一个**带指定状态 → 放行。**对已选目标集的布尔门，不重选不过滤目标**——选择/
## 过滤是目标规则库的事（三库分离）。与目标规则 `enemy_with_status` 的区别：后者是 **who**（选带状态的敌，
## T3 承接链承接端），本条件是 **whether**（对已选的目标是否放行）。单目标规则 = 该目标带；多目标规则（如
## all_adjacent_enemies）= 选出的目标任一带即放行。**AoE 溅射对本门不可见**：溅射集在 decide 之后才 sim 侧
## 展开，条件门只见目标规则选出的目标（锚点）、不见溅射——『整片有无单位带状态』须用多目标规则表达，非本门职责。
## 余 11 条白名单条件（self_hp_below/above · self_surrounded · self_has_status · target_hp_below ·
## ally_hp_below · enemy_count_above · turn_above/below · qi_above/below · no_enemy_adjacent/enemy_in_range ·
## momentum_at_least）留后续 stride 逐个有界原语落地（各带 rule_fire）。
##
## 词库单一权威 = data/registries/condition_registry.json；CONDITION_KINDS 与之由 test_condition_rules.gd
## 的 drift 门锁死。条件对象键集 CONDITION_KEYS 与 loadout_def.schema.json 的 `condition.keys` 亦 drift 锁死。

## 出手条件库 kind（闭集，对齐 registry rules[].id；drift 门锁死）。C9a 仅 target_has_status。
const CONDITION_KINDS: PackedStringArray = ["target_has_status"]

## 条件对象键集（唯一权威，顺序固定；决定 normalize canonical 顺序 + 未知键守卫）。= 全部 kind 参数键的并集
## （同 SkillDef.EFFECT_KEYS 的并集范式）。C9a：kind + status（target_has_status 的参数）。
const CONDITION_KEYS: PackedStringArray = ["kind", "status"]

## 需要非空 status.* 参数的 kind（target_has_status）。参数与 kind 不匹配 = 内容 bug，fail-loud（同 MindlawDef
## 的 trigger_param 校验：无参 kind 携带该参亦 fail-loud，避免拼错键被静默吞掉）。
const KIND_STATUS_PARAM: PackedStringArray = ["target_has_status"]


static func is_kind(kind: String) -> bool:
	return CONDITION_KINDS.has(kind)


## 归一化一个条件对象（结构权威，fail-loud）。返回 canonical Dictionary `{kind, <param>}`（按 CONDITION_KEYS 序）
## 或 null。未知键 / 缺 kind / 坏 kind / 参数与 kind 不匹配 → push_error 返回 null（同 SkillDef/MindlawDef 风格）。
static func normalize_condition(raw: Variant) -> Variant:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("ConditionRules.normalize_condition: 条件必须是对象，得到 %s" % raw)
		return null
	for k in (raw as Dictionary):
		if not CONDITION_KEYS.has(k):
			push_error("ConditionRules.normalize_condition: 未知键 '%s'（允许：%s）" % [k, ", ".join(CONDITION_KEYS)])
			return null
	var kind: Variant = (raw as Dictionary).get("kind", null)
	if typeof(kind) != TYPE_STRING or not CONDITION_KINDS.has(kind):
		push_error("ConditionRules.normalize_condition: 'kind' 必填且 ∈ %s，得到 %s" % [CONDITION_KINDS, kind])
		return null

	# 按 CONDITION_KEYS 顺序构造 canonical 输出（golden 友好）。
	var out := {"kind": kind}
	var has_status: bool = (raw as Dictionary).has("status")
	if KIND_STATUS_PARAM.has(kind):
		var st: Variant = (raw as Dictionary).get("status", null)
		if typeof(st) != TYPE_STRING or (st as String).is_empty():
			push_error("ConditionRules.normalize_condition: 条件 '%s' 需要非空 status.* 'status' 参数，得到 %s" % [kind, st])
			return null
		out["status"] = st
	elif has_status:
		push_error("ConditionRules.normalize_condition: 条件 '%s' 不接受 'status' 参数（得到 %s）" % [kind, raw["status"]])
		return null
	return out


## 运行时条件门：对已选目标集 targets 求值该条件是否放行本槽（true = 放行）。纯查询、确定性（无 RNG）、不依赖
## Node。condition 须为 normalize_condition 产出的 canonical 对象。未知 kind → push_error 返回 false（fail-loud，
## 拦下放行，宁可不放不误放）。
static func evaluate(view: BattleView, condition: Dictionary, targets: Array) -> bool:
	var kind: String = condition.get("kind", "")
	match kind:
		"target_has_status":
			# 至少一个已选目标带指定状态 → 放行（对已选目标集的布尔门，不重选/不过滤目标）。
			var sid: String = condition.get("status", "")
			if sid.is_empty():
				return false
			for t in targets:
				if view.has_status(t, sid):
					return true
			return false
	push_error("ConditionRules.evaluate: 未知条件 kind '%s'（%d 条件库外）" % [kind, CONDITION_KINDS.size()])
	return false


## 条件的人读描述（战报 rule_fire「为什么没放」用）。例：`target_has_status(status.poison)`。
static func describe(condition: Dictionary) -> String:
	var kind: String = condition.get("kind", "")
	match kind:
		"target_has_status":
			return "%s(%s)" % [kind, condition.get("status", "")]
	return kind
