# core_lab 局部约束（自动加载）

- 本 lab 例外条款：代码直接写 `godot/core/`（接口先行、必然沉淀，见 SPEC"显式例外"）；**每个 session 必须带测试，无测试不得进 core**。
- 测试写在 godot/tests/unit/（毫秒级）；确定性测试必须覆盖"同 seed 同结果"与"流间隔离"两个方向。
- 全部数值整数/定点（万分比）；禁止 float 超越函数；禁止依赖 Node/SceneTree。
- 改任何已被 combat_lab 引用的类型 = 破坏性变更，须同步更新本 CONTRACT.md 并在 commit body 列出受影响 lab。
