class_name EscapeModel
extends RefCounted
## 脱离值（escape value）模型（combat_lab C5）。COMBAT_DESIGN §1/§3：breakout（突围撤离）方针下，单位抵达/坚守
## exit zone 累积「脱离值」，达阈值 = **正式逃脱胜利**（result=escape，断言 2/3）；被锁链手拉回 = 清零进度。
## 纯静态、整数、确定性，不依赖 Node/场景树、不消费 RNG（同 QiModel 惯例 / ADR-0002 #2/#4 / CLAUDE.md #3）。
##
## 归属边界（与 QiModel 同构：本类只提供无副作用整数原语，驱动归结算层）：
##   - **累积/清零/判胜**的每回合驱动由 C7 BattleSim 结算循环做——每回合 tick：在 exit → accrue、被拉回 → reset、
##     is_escaped → 判 result=escape；ActionExecutor（本 session）只**产出**「向 exit 撤离」的 breakout 决策，不累积。
##   - per-encounter 的**阈值来源**（拓扑/objective → threshold）映射归 C7 装配器（与 qi_max/qi_regen 同批），本类不做。
##
## 数值纪律：全整数、进度夹取到 [0, threshold]；gain 非负、threshold >= 1（非法 = 装配 bug，fail-loud 返回安全值）。

const DEFAULT_ESCAPE_THRESHOLD: int = 3   # 坚守/抵达累积回合阈值（首轮定标；C8 参数扫描调 escape 率的旋钮之一）


## 在 exit 上累积脱离值：clamp(current + gain, 0, threshold)。
## gain 非负（每回合固定增量，来源 C7）；threshold >= 1（0 及负值是装配 bug，夹到 1 不崩）。
static func accrue(current: int, gain: int, threshold: int) -> int:
	threshold = _safe_threshold(threshold, "accrue")
	if gain < 0:
		push_error("EscapeModel.accrue: gain(%d) 必须非负" % gain)
		gain = 0
	return clampi(current + gain, 0, threshold)


## 被锁链手拉回 / 脱离被打断 → 进度清零（COMBAT_DESIGN §1「锁链手拉回=清进度」）。
static func reset() -> int:
	return 0


## 是否已脱离（进度 >= 阈值）。threshold 非法夹到 1（与 accrue 一致，避免「阈值 0 → 开局即判逃脱」）。
static func is_escaped(current: int, threshold: int) -> bool:
	return current >= _safe_threshold(threshold, "is_escaped")


static func _safe_threshold(threshold: int, who: String) -> int:
	if threshold < 1:
		push_error("EscapeModel.%s: threshold(%d) 必须 >= 1" % [who, threshold])
		return 1
	return threshold
