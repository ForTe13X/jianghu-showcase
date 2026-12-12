extends GutTest
## LtLootSystem.roll 单测（loot_lab L5，掉落掷骰——支柱三首个 RNG 消费点，走 `loot` 命名流）。覆盖：
##   1) 确定性：同 table + 同 seed rng → 逐字段相同 LootReport；
##   2) **中性守卫 cursor 零漂移（本棒最重要断言）**：空 entries / roll_count==0 → 触 rng 前短路，
##      snapshot_cursors 无 "loot" 键 + roll 前后快照逐位不变；
##   3) pick_weighted 适配：抽到的确是 entries 的 item_id（value=item_id）；
##  3b) **权重分布 golden**：9:1 池 + 固定 seed，计数钉死（适配的 weight 那一半——见 §3b 变异钉）；
##   4) guaranteed 拼接：guaranteed 项必现于 items；
##   5) 拼接序：roll 结果在前、guaranteed 在后；
##   6) 单项池不消费 rng：单 entry 表 roll_count=N → loot 游标漂移量=0（钉死单项池行为 + golden 前提）；
##   7) 三值：table/rng 为 null → null + push_error；空退化 → {items:[], from_table}；
##   8) 坏 entry 形状 → null 且触 rng 前失败（不消费 loot 流）；
##   9) from_table == table.id；流隔离（消费 loot 不扰动 world）；不 mutate table。
##
## 无探针钉（不同于 crime）：本棒断言主体走「集合成员 / 确定性同值 / 游标漂移量」，不耦合具体 roll 值——
## 更耐 retune。**单项池行为一旦改动（或掉表基数变更）即需重录 L8 golden（同 combat 铁则③）。**
## **唯一例外 = §3b 的权重分布 golden**（D-23 #8）：「不耦合具体 roll 值」这条纪律的代价是**权重本身零覆盖**——
## 集合成员断言对「9:1 退化成 1:1」完全无感（抽到的仍是合法 item_id）。权重是掉落稀有度的全部内容，
## 故此处**故意**钉一组具体计数；它与上面那句纪律的张力是明知的取舍，重录成本一行。

const ID_A := "item.weapon.iron_sword"
const ID_B := "item.armor.cloth_robe"
const GUAR := "item.consumable.pill"
const TABLE_ID := "loot.qinghe.test_common"


# ---------- helpers ----------

func _entry(item_id: String, weight: int) -> Dictionary:
	return {"item_id": item_id, "weight": weight}


func _table(entries: Array, roll_count: int, guaranteed: Array = []) -> LtLootTableDef:
	var t: LtLootTableDef = LtLootTableDef.from_dict({
		"id": TABLE_ID,
		"entries": entries,
		"roll_count": roll_count,
		"guaranteed": guaranteed,
	})
	assert_not_null(t, "fixture 掉表须成功加载")
	return t


func _rng(seed_val: int) -> RngService:
	return RngService.new(seed_val)


# ---------- 1) 确定性：同 table + 同 seed → 同 LootReport ----------

func test_deterministic_same_seed_same_report() -> void:
	var t := _table([_entry(ID_A, 1), _entry(ID_B, 1)], 10)
	var a: Variant = LtLootSystem.roll(t, _rng(42))
	var b: Variant = LtLootSystem.roll(t, _rng(42))
	assert_eq(a, b, "同 table + 同 seed → 逐字段相同 LootReport")
	assert_eq((a as Dictionary)["items"].size(), 10, "roll_count 次抽取")


# ---------- 2) 中性守卫 cursor 零漂移（本棒最重要断言） ----------
# 变异钉：把 `if roll_count<=0 or entries.is_empty(): return ...` 短路去掉（改成先掷再判）→ loot 流被实例化 →
#         snapshot_cursors().has("loot") 转 true → 下列零消费断言全红。

func test_neutral_guard_empty_entries_zero_cursor_drift() -> void:
	var rng := _rng(1)
	var before: Dictionary = rng.snapshot_cursors()
	var out: Variant = LtLootSystem.roll(_table([], 5), rng)
	var after: Dictionary = rng.snapshot_cursors()
	assert_eq(out, {"items": [], "from_table": TABLE_ID}, "空 entries + 无保底 → {items:[], from_table} 合法退化")
	assert_false(after.has("loot"), "空 entries 触 rng 前短路 → loot 流根本不实例化（游标零漂移）")
	assert_eq(before, after, "roll 前后游标快照逐位不变")


func test_neutral_guard_roll_count_zero_zero_cursor_drift() -> void:
	var rng := _rng(1)
	# entries 非空但 roll_count==0（只发保底）→ 不掷、不实例化 loot 流。
	var out: Variant = LtLootSystem.roll(_table([_entry(ID_A, 1)], 0, [GUAR]), rng)
	assert_eq(out, {"items": [GUAR], "from_table": TABLE_ID}, "roll_count==0 → 只发保底")
	assert_false(rng.snapshot_cursors().has("loot"), "roll_count==0 触 rng 前短路 → loot 流不实例化（游标零漂移）")


func test_neutral_guard_empty_entries_keeps_guaranteed() -> void:
	# 空 entries 但有 guaranteed → 短路仍返回保底副本（不能对空池 pick_weighted）。
	var rng := _rng(1)
	var out: Variant = LtLootSystem.roll(_table([], 3, [GUAR, ID_B]), rng)
	assert_eq(out, {"items": [GUAR, ID_B], "from_table": TABLE_ID}, "空 entries + 有保底 → items = guaranteed 副本")
	assert_false(rng.snapshot_cursors().has("loot"), "仍不实例化 loot 流")


# ---------- 3) pick_weighted 适配：抽到的确是 item_id ----------
# 变异钉：把适配 `{value: e.item_id}` 改成原样传 entries（键 item_id≠value）→ pick_weighted 读 e["value"] 崩/null。

func test_pick_weighted_adapts_item_id() -> void:
	var t := _table([_entry(ID_A, 1), _entry(ID_B, 1)], 20)
	var out: Variant = LtLootSystem.roll(t, _rng(7))
	var items: Array = (out as Dictionary)["items"]
	assert_eq(items.size(), 20)
	var valid := [ID_A, ID_B]
	for it in items:
		assert_true(it in valid, "抽到的须是 entries 的 item_id（适配 value=item_id），得到 %s" % it)


# ---------- 3b) 权重分布 golden：9:1 固定 seed 计数钉死（D-23 审计 #8） ----------
# 变异钉：把适配的**权重那一半**丢掉——`{"value": iid, "weight": w}` → `{"value": iid, "weight": 1}`
#         （或任何忽略 entry.weight 的写法）→ 池退化成等权 → 下面 golden 的 90:10 塌向 50:50 → 两条断言全红。
#         ⚠️ 上面第 3 条只钉了适配的 **value 那一半**（抽到的是不是 item_id）；**权重那一半此前全仓零覆盖**：
#         实测 weight→1 变异下全套 1980 测 **0 红**。原因是既有用例的池要么等权（1:1，退化后分布不变）、
#         要么单项（pick_weighted 早返回不掷骰）——单场看不出，只有几十上百次的聚合分布才现形。
#         这正是 L8 `--lootsim` 要调的那个旋钮：权重适配一丢，稀有度就没有意义了。
# golden 口径：seed=42、entries 9:1、roll_count=100。**权重/基数/seed/PCG 任一变更即需重录**（同本文件顶部铁则）。

func test_weight_ratio_shapes_distribution_golden() -> void:
	var t := _table([_entry(ID_A, 9), _entry(ID_B, 1)], 100)
	var out: Variant = LtLootSystem.roll(t, _rng(42))
	var items: Array = (out as Dictionary)["items"]
	var n_a: int = items.count(ID_A)
	var n_b: int = items.count(ID_B)
	assert_eq(n_a + n_b, 100, "前提：100 次抽取全部落在池内（否则下面的计数不可解读）")
	assert_eq([n_a, n_b], [94, 6], "seed=42 / 9:1 / 100 抽的 golden 计数（等权退化 → 约 50:50 → 红）")
	# 结构性下界：即使将来重录 golden，这条仍然把「等权」挡在外面（等权期望 50:50，n_a > 3*n_b 必不成立）。
	assert_gt(n_a, n_b * 3, "9:1 的池不可能抽出接近等权的分布——权重适配一丢即红")


# ---------- 4) guaranteed 拼接：guaranteed 项必现于 items ----------

func test_guaranteed_appended() -> void:
	var out: Variant = LtLootSystem.roll(_table([_entry(ID_A, 1)], 1, [GUAR, ID_B]), _rng(1))
	var items: Array = (out as Dictionary)["items"]
	assert_true(GUAR in items, "guaranteed 项 GUAR 须现于 items")
	assert_true(ID_B in items, "guaranteed 项 ID_B 须现于 items")


# ---------- 5) 拼接序：roll 结果在前、guaranteed 在后 ----------
# 变异钉：把拼接序倒过来（guaranteed 在前）→ 此逐位断言转红。

func test_order_rolls_before_guaranteed() -> void:
	# 单项池 roll_count=2 → 抽出 [ID_A, ID_A]，后拼 [GUAR] → [ID_A, ID_A, GUAR]。
	var out: Variant = LtLootSystem.roll(_table([_entry(ID_A, 5)], 2, [GUAR]), _rng(1))
	assert_eq((out as Dictionary)["items"], [ID_A, ID_A, GUAR], "拼接序：roll 结果在前、guaranteed 在后")


# ---------- 6) 单项池不消费 rng：单 entry 表 roll_count=N → loot 游标漂移量=0 ----------
# 变异钉：若 pick_weighted 单项也 roll（或 roll 强行掷骰）→ loot 游标推进 → 此漂移量断言转红。
# 钉死单项池行为 + L8 golden 前提（基数 1→2 会静默移位整条流）。

func test_single_entry_pool_zero_cursor_drift() -> void:
	var rng := _rng(1)
	var loot: RngStream = rng.stream("loot")   # 预实例化以取基线游标（roll 复用同一缓存实例）
	var c0: int = loot.cursor()
	var out: Variant = LtLootSystem.roll(_table([_entry(ID_A, 3)], 5), rng)
	assert_eq((out as Dictionary)["items"], [ID_A, ID_A, ID_A, ID_A, ID_A], "单项池抽 5 次恒为该 item")
	assert_eq(loot.cursor(), c0, "单项池 roll_count=5 → loot 游标漂移量=0（pick_weighted 单项早返回不消费）")


# ---------- 7) 三值：null 参数 → null；空退化 → {items:[], from_table} ----------

func test_null_table_rejected() -> void:
	assert_null(LtLootSystem.roll(null, _rng(1)))
	assert_push_error("table 不得为 null")


func test_null_rng_rejected() -> void:
	assert_null(LtLootSystem.roll(_table([_entry(ID_A, 1)], 1), null))
	assert_push_error("rng 不得为 null")


func test_empty_degenerate_report_shape() -> void:
	# 空 entries + 无保底 + roll_count>0 → 合法退化 {items:[], from_table}（非 null）。
	var out: Variant = LtLootSystem.roll(_table([], 5), _rng(1))
	assert_true(out is Dictionary, "空退化返回 Dictionary（非 null，非 fail-loud）")
	assert_eq((out as Dictionary)["items"], [], "退化 items 为空")
	assert_eq((out as Dictionary)["from_table"], TABLE_ID)


# ---------- 8) 坏 entry 形状 → null，且触 rng 前失败（不消费 loot 流） ----------
# 变异钉：去掉 entry 防御校验 → 空 item_id 会静默混进 items（或崩），此 assert_null 转红。

func test_bad_entry_shape_rejected_before_rng() -> void:
	# hand-built 绕过 loader 的坏 table（空 item_id）——测 roll 自身防御门。
	var t := LtLootTableDef.new()
	t.id = TABLE_ID
	t.entries = [{"item_id": "", "weight": 1}]
	t.roll_count = 1
	var rng := _rng(1)
	assert_null(LtLootSystem.roll(t, rng))
	assert_push_error("item_id")
	assert_false(rng.snapshot_cursors().has("loot"), "坏形状在触 rng 前 fail-loud，不消费 loot 流")


# ---------- 9) from_table / 流隔离 / 不 mutate ----------

func test_from_table_is_table_id() -> void:
	var out: Variant = LtLootSystem.roll(_table([_entry(ID_A, 1)], 1), _rng(1))
	assert_eq((out as Dictionary)["from_table"], TABLE_ID, "from_table == table.id")


func test_loot_consume_does_not_perturb_world_stream() -> void:
	# 基准：全新 rng 的 world 流首 roll。
	var rng_a := _rng(1)
	var world_baseline := rng_a.stream("world").next_int(1, 10000)
	# 另一同 seed rng 先跑 roll（≥2 项池，真消费 loot 流），再取其 world 流首 roll。
	var rng_b := _rng(1)
	var out: Variant = LtLootSystem.roll(_table([_entry(ID_A, 1), _entry(ID_B, 1)], 5), rng_b)
	assert_eq((out as Dictionary)["items"].size(), 5, "前置：确实抽了（消费 loot）")
	var world_after := rng_b.stream("world").next_int(1, 10000)
	assert_eq(world_after, world_baseline, "消费 loot 流不偏移 world 流（per-stream 隔离）")


func test_does_not_mutate_table() -> void:
	var t := _table([_entry(ID_A, 1), _entry(ID_B, 1)], 5, [GUAR])
	var before: Dictionary = t.to_dict()
	LtLootSystem.roll(t, _rng(1))
	assert_eq(t.to_dict(), before, "roll 只读 table，不 mutate（to_dict 比对）")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(LtLootSystem.new() is RefCounted)
