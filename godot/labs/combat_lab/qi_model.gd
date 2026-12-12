class_name QiModel
extends RefCounted
## 内力（qi）模型（combat_lab C4）。COMBAT_DESIGN §2『内力第一版只做三件事：qi_max、每回合固定回复、qi_cost 检查』。
## 纯静态、整数、确定性，不依赖 Node/场景树、不消费 RNG（ADR-0002 #2/#4 / CLAUDE.md #3）。
##
## 三件事的归属：
##   - **qi_cost 检查**已在出手执行器（ActionExecutor，C3：view.qi_of(actor) < skill.qi_cost → R_INSUFFICIENT_QI）；
##   - **qi_max 夹取 + 每回合固定回复**在此（regen）；
##   - **扣费**（spend）在此，供结算层（C7 BattleSim）在招式命中后调用。
## 本类只提供无副作用的整数原语——qi 是 unit 运行时状态，其存放/推进由 C7 结算层驱动（每回合 tick 调 regen、
## 出招调 spend）。per-unit 的 qi_max / 每回合回复量**来源映射**（CharacterState.inner → 运行时 qi_max / regen）
## 归 C7 的『live state → BattleView snapshot』装配器，本类不做（避免越界写 core / 无消费者的装配代码）。
##
## 数值纪律：全整数、夹取到 [0, qi_max]。回复量/上限须非负（负值是装配 bug，fail-loud 返回夹取后的安全值）。

## 每回合回复后的内力：clamp(current + regen_per_turn, 0, qi_max)。
## qi_max/regen_per_turn 非负（负 = 装配 bug）；current 可临时越界（如异常扣减），一律夹回 [0, qi_max]。
static func regen(current_qi: int, qi_max: int, regen_per_turn: int) -> int:
	if qi_max < 0 or regen_per_turn < 0:
		push_error("QiModel.regen: qi_max(%d)/regen_per_turn(%d) 必须非负" % [qi_max, regen_per_turn])
		qi_max = max(qi_max, 0)
		regen_per_turn = max(regen_per_turn, 0)
	return clampi(current_qi + regen_per_turn, 0, qi_max)


## 内力是否够付 cost（cost 非负）。== 出手执行器的放行判据同义（此处供结算层复用同一判断）。
static func can_pay(current_qi: int, cost: int) -> bool:
	if cost < 0:
		push_error("QiModel.can_pay: cost(%d) 必须非负" % cost)
		return true
	return current_qi >= cost


## 扣费后的内力：max(current - cost, 0)。付不起（current < cost）是调用方逻辑错误——fail-loud 但夹到 0 不崩。
static func spend(current_qi: int, cost: int) -> int:
	if cost < 0:
		push_error("QiModel.spend: cost(%d) 必须非负" % cost)
		return current_qi
	if current_qi < cost:
		push_error("QiModel.spend: 内力不足以扣费（%d < %d）——调用方应先 can_pay" % [current_qi, cost])
	return max(current_qi - cost, 0)
