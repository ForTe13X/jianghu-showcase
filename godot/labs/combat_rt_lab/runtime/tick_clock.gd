class_name RtTickClock
extends RefCounted
## Frame pacing debt converted into bounded exact 60 Hz logical Step calls.

const TICK_SECONDS := 1.0 / 60.0
const MAX_STEPS_PER_FRAME := 8
const EPSILON := 0.000000001

var _debt := 0.0


func consume_frame(delta: float, max_steps: int = MAX_STEPS_PER_FRAME) -> int:
	if delta <= 0.0 or max_steps <= 0:
		return 0
	_debt += delta
	var steps := 0
	while _debt + EPSILON >= TICK_SECONDS and steps < max_steps:
		_debt -= TICK_SECONDS
		steps += 1
	return steps


func clear_debt() -> void:
	_debt = 0.0


func debt_seconds() -> float:
	return _debt
