extends GutTest
## S5 CoreNum.coerce_int 单测（收敛自 Stats/StatusEffect 的 _coerce_int 范式）：
## int 直通、whole-number float 回收为 int、小数/inf/nan/bool/字符串/null 一律返回 null（纯函数，不 push_error）。


func test_int_passthrough() -> void:
	assert_eq(CoreNum.coerce_int(42), 42)
	assert_eq(CoreNum.coerce_int(0), 0)
	assert_eq(CoreNum.coerce_int(-7), -7)


func test_whole_number_float_coerced() -> void:
	assert_eq(CoreNum.coerce_int(50.0), 50, "整数值 float 应回收为 int")
	assert_eq(CoreNum.coerce_int(-3.0), -3)
	assert_eq(typeof(CoreNum.coerce_int(50.0)), TYPE_INT, "回收结果类型应为 int")


func test_fractional_float_rejected() -> void:
	assert_null(CoreNum.coerce_int(1.5), "小数应返回 null")
	assert_null(CoreNum.coerce_int(-0.5), "负小数应返回 null")


func test_inf_nan_rejected() -> void:
	assert_null(CoreNum.coerce_int(INF), "inf 应返回 null")
	assert_null(CoreNum.coerce_int(-INF), "-inf 应返回 null")
	assert_null(CoreNum.coerce_int(NAN), "nan 应返回 null")


func test_bool_rejected() -> void:
	# GDScript bool 是独立 TYPE_BOOL，不应被当作 int（防 true → 1 静默）。
	assert_null(CoreNum.coerce_int(true), "true 不应被当作 int")
	assert_null(CoreNum.coerce_int(false), "false 不应被当作 int")


func test_string_rejected() -> void:
	assert_null(CoreNum.coerce_int("5"), "数字字符串应返回 null")
	assert_null(CoreNum.coerce_int("abc"), "字符串应返回 null")


func test_null_rejected() -> void:
	assert_null(CoreNum.coerce_int(null), "null 应返回 null")
