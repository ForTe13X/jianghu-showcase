extends GutTest
## C6 MobModifiers 单测。群殴修正原语：包围闪避惩罚 / 夹击增伤 / 压制命中惩罚 / 增援在场闸门。
## 全整数万分比、确定性、无副作用（同 QiModel/EscapeModel 惯例）；施加归 C7 结算层，本类只测「几何 → bp」折算。
## 战斗层不设精确 golden（SPEC §机制验收），故主体测**结构性质**（被围→>0/未围→0、单调、封顶、边界）而非冻结值。
## **例外：四条「满额修正」的期望写字面量，不写 MobModifiers.*_BP**（D-23 审计 #7，S1 自证式期望）。
## 期望值取自被测常量本身时，常量归零 → 断言退化成 `0 == 0` 全绿：实测把 SURROUND_EVASION_PENALTY_BP 与
## PINCER_DAMAGE_BONUS_BP 双双归零，本文件 18 测 / 28 断言**一条不红**（全仓也只有 7 条端到端 hp golden 红，
## 且它们报的是「hp 对不上」而非「群殴修正没了」）。首轮定标值是被买下的设计决定，故钉字面量；
## **C8 retune 时同步改这里的字面量**——这道摩擦是故意的：改数必须是一次明确动作，不能静默漂移成 0。

## 群殴几何测试床：p(player) 邻接 e1z/e2z/e3z 三个敌方 zone → is_surrounded(p)（3 敌方接触边）；
## efar = e1z 的远端敌方 zone（hop2，测「攻击方须近战邻接」）；lone(player) 只邻接 e1z（1 敌方边 → 未被围）。
func _map() -> TacticalMapSpec:
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.gangup",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e1z", "owner": "enemy", "width": 3, "height": 3},
			{"id": "e2z", "owner": "enemy", "width": 3, "height": 3},
			{"id": "e3z", "owner": "enemy", "width": 3, "height": 3},
			{"id": "efar", "owner": "enemy", "width": 3, "height": 3},
			{"id": "lone", "owner": "player", "width": 3, "height": 3},
		],
		"contact_edges": [
			{"a": "p", "b": "e1z"}, {"a": "p", "b": "e2z"}, {"a": "p", "b": "e3z"},
			{"a": "e1z", "b": "efar"}, {"a": "lone", "b": "e1z"},
		],
		"enemy_max_onfield": 6,
	})


func _view(units: Array, actor := "hero") -> BattleView:
	return BattleView.create({"actor_id": actor, "units": units}, _map())


# ---------- 包围闪避惩罚（断言 6 载体） ----------

func test_surround_penalty_when_surrounded() -> void:
	# hero 在 p（邻接 3 敌方接触边 → is_surrounded）→ 满额闪避惩罚。
	# 变异钉：SURROUND_EVASION_PENALTY_BP 2000→0（群殴的包围压迫感整个消失）→ 本条红。
	#         写成 `== MobModifiers.SURROUND_EVASION_PENALTY_BP` 时该变异下退化成 0 == 0，全绿。
	var v := _view([{"id": "hero", "side": "player", "zone": "p"}])
	assert_eq(MobModifiers.surround_evasion_penalty(v, "hero"), 2000, "被围 → 满额 20% 闪避惩罚（首轮定标，retune 须同步改此字面量）")


func test_surround_penalty_zero_when_not_surrounded() -> void:
	# hero 在 lone（只 1 敌方接触边 → 未被围）→ 无惩罚。
	var v := _view([{"id": "hero", "side": "player", "zone": "lone"}], "hero")
	assert_eq(MobModifiers.surround_evasion_penalty(v, "hero"), 0)


func test_surround_penalty_is_topological_not_headcount() -> void:
	# 被围是**拓扑属性**：p 邻接 >=2 敌方 zone 即被围，即使在场一个敌都没有（惩罚独立于在场敌数）。
	# 变异钉：同上——期望写字面量，否则 SURROUND_EVASION_PENALTY_BP 归零后本条与「未被围 → 0」那条**同值**，
	#         对照组塌成同一个 0，拓扑性质这条命题当场失去内容。
	var v := _view([{"id": "hero", "side": "player", "zone": "p"}])
	assert_eq(MobModifiers.surround_evasion_penalty(v, "hero"), 2000, "空场也照罚 2000（拓扑属性，与在场敌数无关）")


func test_surround_penalty_bad_input_fail_loud() -> void:
	var v := _view([{"id": "hero", "side": "player", "zone": "p"}])
	assert_eq(MobModifiers.surround_evasion_penalty(v, "ghost"), 0)
	assert_push_error("view/defender 非法")
	assert_eq(MobModifiers.surround_evasion_penalty(null, "hero"), 0)
	assert_push_error("view/defender 非法")


# ---------- 夹击增伤 ----------

func test_pincer_bonus_when_defender_pinned_by_two_plus() -> void:
	# hero 在 p，被 e1/e2/e3 三面夹（各 hop1）；e1 攻 hero → 夹击成立 → 增伤。
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
		{"id": "e2", "side": "enemy", "zone": "e2z"},
		{"id": "e3", "side": "enemy", "zone": "e3z"},
	])
	# 变异钉：PINCER_DAMAGE_BONUS_BP 5000→0（夹击不再增伤，逸剑「背击 +50%」锚点归零）→ 本条红。
	#         写成 `== MobModifiers.PINCER_DAMAGE_BONUS_BP` 时该变异下退化成 0 == 0，且与本节其余四条
	#         「不成立 → 0」的用例**完全同值**，整节夹击测试变成「恒等于 0」的同义反复。
	assert_eq(MobModifiers.pincer_damage_bonus(v, "e1", "hero"), 5000, "夹击成立 → +50% 增伤（首轮定标，retune 须同步改此字面量）")


func test_pincer_zero_when_only_one_attacker() -> void:
	# hero 在 lone，只被 e1 邻接（1 人）→ 未达 >=2 夹 → 无增伤。
	var v := _view([
		{"id": "hero", "side": "player", "zone": "lone"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
	], "hero")
	assert_eq(MobModifiers.pincer_damage_bonus(v, "e1", "hero"), 0)


func test_pincer_zero_when_attacker_not_adjacent() -> void:
	# hero 被 e1/e2/e3 三面夹，但 ef 在 efar（hop2，非近战邻接）→ ef 不白嫖夹击增伤。
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
		{"id": "e2", "side": "enemy", "zone": "e2z"},
		{"id": "e3", "side": "enemy", "zone": "e3z"},
		{"id": "ef", "side": "enemy", "zone": "efar"},
	])
	assert_eq(MobModifiers.pincer_damage_bonus(v, "ef", "hero"), 0)


func test_pincer_zero_when_same_side() -> void:
	# 同侧无夹击（e1 攻 e2 无意义 → 0）。
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
		{"id": "e2", "side": "enemy", "zone": "e2z"},
	])
	assert_eq(MobModifiers.pincer_damage_bonus(v, "e1", "e2"), 0)


func test_pincer_bad_input_fail_loud() -> void:
	var v := _view([{"id": "hero", "side": "player", "zone": "p"}])
	assert_eq(MobModifiers.pincer_damage_bonus(v, "ghost", "hero"), 0)
	assert_push_error("view/attacker/defender 非法")


# ---------- 压制命中惩罚（单调 + 封顶） ----------

func test_suppression_zero_for_zero_or_one_pinner() -> void:
	# 0 敌邻接（无敌在场）→ 0。
	var v0 := _view([{"id": "hero", "side": "player", "zone": "p"}])
	assert_eq(MobModifiers.suppression_accuracy_penalty(v0, "hero"), 0)
	# 1 敌邻接（单挑）→ 0（extra = 0）。
	var v1 := _view([
		{"id": "hero", "side": "player", "zone": "lone"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
	], "hero")
	assert_eq(MobModifiers.suppression_accuracy_penalty(v1, "hero"), 0)


func test_suppression_scales_with_pinners() -> void:
	# 被 3 人邻接 → extra = 2 → 2 档惩罚（线性，未封顶）。
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
		{"id": "e2", "side": "enemy", "zone": "e2z"},
		{"id": "e3", "side": "enemy", "zone": "e3z"},
	])
	# 变异钉（同 #7 形状，本棒顺带补齐）：SUPPRESSION_PER_EXTRA_PINNER_BP 1000→0 → 压制彻底消失，
	#         而本条写成 `2 * MobModifiers.SUPPRESSION_PER_EXTRA_PINNER_BP` 时退化成 0 == 0，与上一条
	#         「0~1 敌 → 0」同值，全绿。字面量 2000 = 2 档 × 每档 10%。
	assert_eq(MobModifiers.suppression_accuracy_penalty(v, "hero"), 2000, "3 人邻接 = extra 2 → 2 档 × 10% = 2000bp")


func test_suppression_caps_at_max() -> void:
	# 被 5 人邻接（e1z 挤 3 + e2z + e3z）→ extra = 4 → 线性 4 档超上界 → 封顶 SUPPRESSION_MAX_BP。
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e1z"},
		{"id": "e2", "side": "enemy", "zone": "e1z"},
		{"id": "e3", "side": "enemy", "zone": "e1z"},
		{"id": "e4", "side": "enemy", "zone": "e2z"},
		{"id": "e5", "side": "enemy", "zone": "e3z"},
	])
	# 变异钉（同 #7 形状，本棒顺带补齐）：SUPPRESSION_MAX_BP 3000→0 → 封顶把压制夹成 0（被 5 人围反而不掉命中）。
	#         旧写法 `== MobModifiers.SUPPRESSION_MAX_BP` 在该变异下是 0 == 0，且下一行 `4000 > 0` **照样成立**，
	#         两条互为对照的断言同时全绿——这正是「两边同时被变异，差值恒为 0」那类兜底失效。
	assert_eq(MobModifiers.suppression_accuracy_penalty(v, "hero"), 3000, "封顶 30%（首轮定标，retune 须同步改此字面量）")
	assert_true(4 * MobModifiers.SUPPRESSION_PER_EXTRA_PINNER_BP > MobModifiers.SUPPRESSION_MAX_BP, "本例线性值须已超上界，方能验证封顶")


func test_suppression_bad_input_fail_loud() -> void:
	var v := _view([{"id": "hero", "side": "player", "zone": "p"}])
	assert_eq(MobModifiers.suppression_accuracy_penalty(v, "ghost"), 0)
	assert_push_error("view/uid 非法")


# ---------- 增援在场闸门 ----------

func test_reinforce_slots_open_basic() -> void:
	assert_eq(MobModifiers.reinforce_slots_open(3, 6), 3, "在场 3 / 上限 6 → 还可进 3")
	assert_eq(MobModifiers.reinforce_slots_open(0, 6), 6, "开场空场 → 满额可进")
	assert_eq(MobModifiers.reinforce_slots_open(6, 6), 0, "满场 → 排队等待")


func test_reinforce_slots_open_over_cap_is_zero() -> void:
	assert_eq(MobModifiers.reinforce_slots_open(7, 6), 0, "越上限（不应发生）→ 0 而非负")


func test_reinforce_slots_open_clamps_negative_onfield() -> void:
	assert_eq(MobModifiers.reinforce_slots_open(-2, 6), 6, "负在场数（装配 bug）夹到 0")


func test_reinforce_slots_open_bad_cap_fail_loud() -> void:
	assert_eq(MobModifiers.reinforce_slots_open(0, -1), 0)
	assert_push_error("cap(-1) 必须非负")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(MobModifiers.new() is RefCounted)
