extends GutTest
## S0b sanity 测试:唯一目的是证明 GUT 在 headless 下能被发现并跑绿。
## 不测任何业务逻辑——真正的 core 测试从 S2(RngService)起。

func test_gut_arithmetic() -> void:
	assert_eq(1 + 1, 2, "GUT 断言应通过")

func test_gut_bool() -> void:
	assert_true(true, "GUT 应加载并执行本方法")
