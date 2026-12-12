extends GutTest
## C5 EscapeModel 单测。脱离值原语：accrue（在 exit 累积，夹到 threshold）/ reset（拉回清零）/ is_escaped（判胜）。
## 整数、确定性、无副作用（同 QiModel 惯例）；每回合驱动 + 阈值来源映射归 C7 结算层，本类只测原语。

# ---------- accrue（累积 + 夹取） ----------

func test_accrue_adds_and_clamps_to_threshold() -> void:
	assert_eq(EscapeModel.accrue(0, 1, 3), 1, "每回合 +1")
	assert_eq(EscapeModel.accrue(2, 1, 3), 3, "达阈值")
	assert_eq(EscapeModel.accrue(3, 1, 3), 3, "不超过 threshold")
	assert_eq(EscapeModel.accrue(0, 5, 3), 3, "单步大增量也夹到 threshold")


func test_accrue_clamps_negative_current_to_zero() -> void:
	assert_eq(EscapeModel.accrue(-2, 0, 3), 0, "current 越界夹回 [0,threshold]")


func test_accrue_zero_gain_holds() -> void:
	assert_eq(EscapeModel.accrue(2, 0, 3), 2, "gain 0 = 原地不变（未在 exit）")


func test_accrue_negative_gain_fail_loud() -> void:
	assert_eq(EscapeModel.accrue(2, -1, 3), 2, "负 gain 视为 0（装配 bug）")
	assert_push_error("必须非负")


func test_accrue_bad_threshold_fail_loud() -> void:
	# threshold < 1 是装配 bug，夹到 1（避免退化）。
	assert_eq(EscapeModel.accrue(0, 1, 0), 1)
	assert_push_error("必须 >= 1")


# ---------- reset（拉回清零） ----------

func test_reset_zeroes_progress() -> void:
	assert_eq(EscapeModel.reset(), 0, "锁链手拉回 = 清进度")


# ---------- is_escaped（判胜） ----------

func test_is_escaped_at_or_above_threshold() -> void:
	assert_false(EscapeModel.is_escaped(2, 3), "不足阈值未脱离")
	assert_true(EscapeModel.is_escaped(3, 3), "达阈值脱离")
	assert_true(EscapeModel.is_escaped(4, 3), "超阈值脱离")


func test_is_escaped_bad_threshold_fail_loud() -> void:
	# threshold 0 若不守卫 → is_escaped(0,0) 开局即判逃脱；夹到 1 后 0 < 1 = 未脱离。
	assert_false(EscapeModel.is_escaped(0, 0))
	assert_push_error("必须 >= 1")


# ---------- 累积→判胜 一条链（模拟 C7 每回合 tick） ----------

func test_accrue_until_escaped() -> void:
	var p := 0
	var thr := EscapeModel.DEFAULT_ESCAPE_THRESHOLD    # 3
	assert_false(EscapeModel.is_escaped(p, thr))
	for _i in thr:
		p = EscapeModel.accrue(p, 1, thr)
	assert_true(EscapeModel.is_escaped(p, thr), "坚守 %d 回合后脱离" % thr)


func test_reset_interrupts_progress() -> void:
	var thr := 3
	var p := EscapeModel.accrue(EscapeModel.accrue(0, 1, thr), 1, thr)   # 2
	assert_eq(p, 2)
	p = EscapeModel.reset()                                              # 被拉回
	assert_eq(p, 0)
	assert_false(EscapeModel.is_escaped(p, thr), "清零后须重新累积")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(EscapeModel.new() is RefCounted)
