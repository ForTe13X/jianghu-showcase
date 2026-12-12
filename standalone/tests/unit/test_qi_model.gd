extends GutTest
## C4 QiModel 单测。内力三件事之二（qi_max 夹取 + 每回合回复）+ 扣费原语。整数、确定性、夹取到 [0, qi_max]。
## qi_cost 检查在 ActionExecutor（C3，另测）；本类只测无副作用整数原语。

# ---------- regen（每回合回复，夹到 qi_max） ----------

func test_regen_adds_and_clamps_to_max() -> void:
	assert_eq(QiModel.regen(10, 100, 15), 25, "回复叠加")
	assert_eq(QiModel.regen(95, 100, 15), 100, "回复不超过 qi_max")
	assert_eq(QiModel.regen(100, 100, 15), 100, "已满则维持")


func test_regen_clamps_negative_current_to_zero() -> void:
	# current 临时越界（异常扣减）应夹回 [0, max]。
	assert_eq(QiModel.regen(-5, 100, 0), 0)


func test_regen_zero_max() -> void:
	assert_eq(QiModel.regen(0, 0, 5), 0, "qi_max 0 → 恒 0")


func test_regen_negative_params_fail_loud() -> void:
	# 负 qi_max/regen 是装配 bug——push_error 但夹到安全值不崩。
	assert_eq(QiModel.regen(10, -100, 5), 0, "负 qi_max 夹为 0")
	assert_push_error("必须非负")
	assert_eq(QiModel.regen(10, 100, -5), 10, "负 regen 夹为 0（不回复）")
	assert_push_error("必须非负")


# ---------- can_pay / spend ----------

func test_can_pay() -> void:
	assert_true(QiModel.can_pay(10, 10), "恰够")
	assert_true(QiModel.can_pay(10, 5))
	assert_false(QiModel.can_pay(4, 5), "不够")


func test_can_pay_negative_cost_fail_loud() -> void:
	assert_true(QiModel.can_pay(0, -1))
	assert_push_error("必须非负")


func test_spend_deducts() -> void:
	assert_eq(QiModel.spend(30, 10), 20)
	assert_eq(QiModel.spend(10, 10), 0, "扣至 0")


func test_spend_insufficient_clamps_and_warns() -> void:
	# 付不起是调用方逻辑错（应先 can_pay）——fail-loud 但夹到 0。
	assert_eq(QiModel.spend(4, 5), 0)
	assert_push_error("内力不足以扣费")


func test_spend_negative_cost_fail_loud() -> void:
	assert_eq(QiModel.spend(10, -3), 10, "负 cost 不改动")
	assert_push_error("必须非负")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(QiModel.new() is RefCounted)
