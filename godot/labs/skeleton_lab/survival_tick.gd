class_name SkeletonSurvivalTick
extends RefCounted
## 生存层的每日确定性结算（M2）。只读 canonical GameState、只产 WorldDelta；调用方统一经
## Reducer.apply 落账。当前首个原子只实现温饱衰减，不依赖 Node，也不消费 RNG。

const SATIETY_INITIAL: int = 100
const SATIETY_MAX: int = 100
const SATIETY_DECAY_PER_DAY: int = 20
const SOURCE_SYSTEM: String = "survival"
const PREVIEW_SCHEMA_VERSION: int = 1


## 零副作用预演若干天的温饱后果。与 day_tick 共用 `_satiety_after_days`，不接收 RNG、不产 delta、
## 不改输入；供 route offer 等只读 projection 消费。
static func preview_days(state: Dictionary, days: int) -> Variant:
	if days < 0:
		push_error("SkeletonSurvivalTick.preview_days: days 不得为负，得到 %d" % days)
		return null
	var raw_satiety: Variant = state.get("satiety", null)
	var current_v: Variant = _validated_satiety(raw_satiety, "preview_days")
	if current_v == null:
		return null
	var current: int = int(current_v)
	var after: int = _satiety_after_days(current, days)
	return {
		"schema_version": PREVIEW_SCHEMA_VERSION,
		"satiety_before": current,
		"satiety_cost": current - after,
		"satiety_after": after,
		"terminal_on_arrival": after <= 0,
	}


## 一天的温饱成本。返回 [] 表示已经见底；坏形状 fail-loud 返回 null。
## 使用负 add 且把减量夹在当前余额内，Reducer 本身不 clamp，故本层必须保证不会跌破 0。
static func day_tick(state: Dictionary, _rng: RngService) -> Variant:
	var raw_satiety: Variant = state.get("satiety", null)
	var current_v: Variant = _validated_satiety(raw_satiety, "day_tick")
	if current_v == null:
		return null
	var current: int = int(current_v)
	if current == 0:
		return []
	var after: int = _satiety_after_days(current, 1)

	return [WorldDelta.from_dict({
		"target_path": "satiety",
		"op": "add",
		"value": after - current,
		"source_system": SOURCE_SYSTEM,
		"reason": "daily_satiety_decay",
	})]


static func _validated_satiety(raw_satiety: Variant, caller: String) -> Variant:
	if typeof(raw_satiety) != TYPE_INT:
		push_error("SkeletonSurvivalTick.%s: state.satiety 必须是整数，得到 %s" % [caller, raw_satiety])
		return null
	var current: int = int(raw_satiety)
	if current < 0 or current > SATIETY_MAX:
		push_error("SkeletonSurvivalTick.%s: state.satiety 须在 [0, %d]，得到 %d" % [caller, SATIETY_MAX, current])
		return null
	return current


static func _satiety_after_days(current: int, days: int) -> int:
	var after: int = current
	for _day in days:
		after -= mini(after, SATIETY_DECAY_PER_DAY)
	return after
