extends GutTest
## LtLootTableDef 单测（loot_lab L2）。覆盖：
##   1) 归一化 + 默认填充 + whole-number-float 回收（weight/roll_count）；
##   2) fail-loud 守卫（未知顶层键 / 缺·空·非串 id / entries 非数组 / entry 非 dict / entry 未知键 /
##      entry 缺 item_id·weight / item_id 非串·空 / weight 非整·≤0[R4 拒绝面] / 负 roll_count /
##      guaranteed 非数组·非串·空串元素）；
##   3) round-trip 稳定 + GOLDEN 形状冻结 + entries canonical 键序 + seed 掉表全加载；
##   4) schema/代码 drift 门（LOOT_KEYS ↔ schema keys / ENTRY_KEYS ↔ schema entry_keys / lint 声明单一权威）。

const SCHEMA_PATH := "res://labs/loot_lab/data/schemas/loot_table_def.schema.json"
const LOOT_DIR := "res://labs/loot_lab/data/loot/"


func _minimal() -> Dictionary:
	# id 是唯一必填字段（entries 空、roll_count 0、guaranteed 空皆合法）。
	return {"id": "loot.qinghe.blank"}


func _full() -> Dictionary:
	return {
		"schema_version": 1, "id": "loot.qinghe.test_basic", "display_name": "测试掉表",
		"entries": [
			{"item_id": "item.weapon.old_iron_sword", "weight": 30},
			{"item_id": "item.armor.tiegu_jia", "weight": 10},
		],
		"roll_count": 2,
		"guaranteed": ["item.consumable.jinchuang_yao"],
	}


# ---------- 归一化 + 默认 ----------

func test_minimal_fills_defaults() -> void:
	var lt := LtLootTableDef.from_dict(_minimal())
	assert_not_null(lt)
	assert_eq(lt.id, "loot.qinghe.blank")
	assert_eq(lt.display_name, "")
	assert_eq(lt.entries, [], "entries 默认空")
	assert_eq(lt.roll_count, 0, "roll_count 默认 0")
	assert_eq(lt.guaranteed, [], "guaranteed 默认空")
	assert_eq(lt.schema_version, 1)


func test_full_load() -> void:
	var lt := LtLootTableDef.from_dict(_full())
	assert_not_null(lt)
	assert_eq(lt.display_name, "测试掉表", "中文只进 display_name")
	assert_eq(lt.entries.size(), 2)
	assert_eq(lt.entries[0], {"item_id": "item.weapon.old_iron_sword", "weight": 30})
	assert_eq(lt.entries[1], {"item_id": "item.armor.tiegu_jia", "weight": 10})
	assert_eq(lt.roll_count, 2)
	assert_eq(lt.guaranteed, ["item.consumable.jinchuang_yao"])


func test_empty_entries_ok() -> void:
	# 空表（只发保底或纯退化）合法。
	var lt := LtLootTableDef.from_dict({"id": "loot.qinghe.only_guaranteed", "entries": [], "guaranteed": ["item.consumable.jinchuang_yao"]})
	assert_not_null(lt)
	assert_eq(lt.entries, [])
	assert_eq(lt.guaranteed, ["item.consumable.jinchuang_yao"])


func test_whole_number_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int（weight + roll_count）。
	var lt := LtLootTableDef.from_dict({
		"id": "loot.qinghe.x",
		"entries": [{"item_id": "item.weapon.old_iron_sword", "weight": 5.0}],
		"roll_count": 3.0,
	})
	assert_not_null(lt)
	assert_eq(lt.entries[0]["weight"], 5)
	assert_eq(typeof(lt.entries[0]["weight"]), TYPE_INT)
	assert_eq(lt.roll_count, 3)
	assert_eq(typeof(lt.roll_count), TYPE_INT)


func test_guaranteed_defensive_copy() -> void:
	var raw_g: Array = ["item.consumable.jinchuang_yao"]
	var lt := LtLootTableDef.from_dict({"id": "loot.qinghe.x", "guaranteed": raw_g})
	assert_not_null(lt)
	raw_g.append("item.weapon.old_iron_sword")
	assert_eq(lt.guaranteed, ["item.consumable.jinchuang_yao"], "guaranteed 应为防御性拷贝，不受源数组后续改动影响")


# ---------- fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "typo": 1}))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"entries": []}))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": ""}))
	assert_push_error("'id' 必填")


func test_non_string_id_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": 42}))
	assert_push_error("'id' 必填")


func test_bad_schema_version_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "schema_version": 2}))
	assert_push_error("'schema_version' 必须是 1")


func test_entries_not_array_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": {"item_id": "item.a", "weight": 1}}))
	assert_push_error("'entries' 必须是数组")


func test_entry_not_dict_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": ["item.weapon.old_iron_sword"]}))
	assert_push_error("'entries' 元素必须是对象")


func test_entry_unknown_key_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": 1, "chance": 5}]}))
	assert_push_error("entry 未知键")


func test_entry_missing_item_id_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"weight": 1}]}))
	assert_push_error("entry 缺 'item_id'")


func test_entry_missing_weight_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": "item.a"}]}))
	assert_push_error("entry 缺 'weight'")


func test_entry_empty_item_id_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": "", "weight": 1}]}))
	assert_push_error("entry 'item_id' 必填")


func test_entry_non_string_item_id_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": 7, "weight": 1}]}))
	assert_push_error("entry 'item_id' 必填")


# ---------- R4 weight>0 拒绝面 ----------

func test_entry_zero_weight_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": 0}]}))
	assert_push_error("必须是正整数")


func test_entry_negative_weight_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": -3}]}))
	assert_push_error("必须是正整数")


func test_entry_fractional_weight_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": 1.5}]}))
	assert_push_error("entry 'weight' 必须是整数")


# ---------- #8 weight 上界（防 pick_weighted 的 total 累加 int64 溢出） ----------
# 变异钉：移除 WEIGHT_MAX 上界 → 下面超界/溢出 assert_null 转红（两项 ~2^62 权重求和溢出 INT64_MIN）。

func test_entry_weight_at_max_ok() -> void:
	assert_not_null(LtLootTableDef.from_dict({
		"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": LtLootTableDef.WEIGHT_MAX}],
	}), "上界 WEIGHT_MAX 本身合法")


func test_entry_weight_above_max_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({
		"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": LtLootTableDef.WEIGHT_MAX + 1}],
	}))
	assert_push_error("防 pick_weighted total 溢出")


func test_entry_weight_overflow_value_rejected() -> void:
	# 2^62：两项相加即溢出 int64（total 变 INT64_MIN），加权抽取崩。loader 上界须先拦下。
	assert_null(LtLootTableDef.from_dict({
		"id": "loot.qinghe.x", "entries": [{"item_id": "item.a", "weight": 4611686018427387904}],
	}))
	assert_push_error("防 pick_weighted total 溢出")


# ---------- roll_count / guaranteed 守卫 ----------

func test_negative_roll_count_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "roll_count": -1}))
	assert_push_error("'roll_count' 必须 >=")


func test_fractional_roll_count_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "roll_count": 2.5}))
	assert_push_error("'roll_count' 必须是整数")


func test_guaranteed_not_array_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "guaranteed": "item.a"}))
	assert_push_error("'guaranteed' 必须是数组")


func test_guaranteed_non_string_element_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "guaranteed": [5]}))
	assert_push_error("'guaranteed' 元素必须是字符串")


func test_guaranteed_empty_string_element_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "guaranteed": [""]}))
	assert_push_error("'guaranteed' 元素不得为空字符串")


func test_display_name_non_string_rejected() -> void:
	assert_null(LtLootTableDef.from_dict({"id": "loot.qinghe.x", "display_name": 7}))
	assert_push_error("'display_name' 必须是字符串")


# ---------- round-trip / golden / canonical / seed ----------

func test_entries_canonical_order() -> void:
	# 输入 entry 键乱序，输出按 ENTRY_KEYS 固定顺序（item_id 后 weight，canonical）。
	var lt := LtLootTableDef.from_dict({
		"id": "loot.qinghe.x", "entries": [{"weight": 4, "item_id": "item.a"}],
	})
	assert_not_null(lt)
	assert_eq(lt.to_dict()["entries"][0].keys(), ["item_id", "weight"], "entry 按 ENTRY_KEYS 序输出")


func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var lt := LtLootTableDef.from_dict(_minimal())
	assert_eq(lt.to_dict(), {
		"schema_version": 1, "id": "loot.qinghe.blank", "display_name": "",
		"entries": [], "roll_count": 0, "guaranteed": [],
	}, "LtLootTableDef.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var lt := LtLootTableDef.from_dict(_full())
	var lt2 := LtLootTableDef.from_dict(lt.to_dict())
	assert_eq(lt2.to_dict(), lt.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_from_json_string_bad_top_level() -> void:
	assert_null(LtLootTableDef.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


func test_seed_content_loads() -> void:
	# L2 seed 掉表：5 张 farm 掉表须全部加载成功且 round-trip 稳定。
	var dir := DirAccess.open(LOOT_DIR)
	assert_not_null(dir, "data/loot/ 应存在（L2 seed 掉表）")
	if dir == null:
		return
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		count += 1
		var lt := LtLootTableDef.from_json_string(FileAccess.get_file_as_string(LOOT_DIR + fname))
		assert_not_null(lt, "seed 掉表应加载成功：%s" % fname)
		if lt != null:
			assert_eq(LtLootTableDef.from_dict(lt.to_dict()).to_dict(), lt.to_dict(), "%s round-trip 稳定" % fname)
	assert_eq(count, 6, "five historical tables plus the source-bound hex farmland pantry")


## 回归门（backstop codex #6/#9 的 linter 假绿）：权威 loader 门实测覆盖**全部** data/loot seed。
## check_content（Python）不跑 GDScript loader，其 R2/R4 是粗粒度门；坏 seed（weight 超界/溢出、空串 item_id 等）
## 须由 from_json_string 校验实测拦住。此门加载每个文件、断言非 null。
func test_all_seed_loot_load_via_loader_gate() -> void:
	var dir := DirAccess.open(LOOT_DIR)
	assert_not_null(dir, "data/loot/ 应存在")
	if dir == null:
		return
	var loaded := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var lt := LtLootTableDef.from_json_string(FileAccess.get_file_as_string(LOOT_DIR + fname))
		assert_not_null(lt, "seed 掉表须经权威 loader 加载成功（backstop 坏内容 linter 假绿）：%s" % fname)
		loaded += 1
	assert_true(loaded > 0, "至少覆盖一个 seed 掉表文件")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(LtLootTableDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in LtLootTableDef.LOOT_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 LtLootTableDef.LOOT_KEYS 逐项一致（含顺序）")

	var entry_keys: Array = []
	for k in LtLootTableDef.ENTRY_KEYS:
		entry_keys.append(k)
	assert_eq(schema["entry_keys"], entry_keys, "schema entry_keys 必须与 LtLootTableDef.ENTRY_KEYS 逐项一致（含顺序）")
	assert_eq(schema["fields"]["entries"]["entry_keys"], entry_keys, "entries 字段的 entry_keys 声明漂移")

	assert_eq(int(schema["schema_version"]), LtLootTableDef.SCHEMA_VERSION, "schema_version 漂移")

	# roll_count 非负下界（单一权威 = loader min 0）。
	assert_eq(int(schema["fields"]["roll_count"]["min"]), 0, "roll_count 下界漂移")

	# lint 字段声明是 schema 驱动的单一权威（check_content 消费）。
	assert_eq(schema["lint"]["id_field"], "id", "id_field 声明漂移")
	assert_eq(schema["lint"]["ref_fields"], [
		{"path": "entries[].item_id", "category": "item"},
		{"path": "guaranteed[]", "category": "item"},
	], "R2 ref_fields 声明漂移")
	assert_eq(schema["lint"]["weight_fields"], [{"path": "entries[].weight"}], "R4 weight_fields 声明漂移")
	# 本类型无 tag/registry 引用。
	assert_eq(schema["lint"]["tag_fields"], [], "loot 掉表无 tag 字段")
	assert_eq(schema["lint"]["registry_fields"], [], "loot 掉表无 registry 字段")


# ---------- NN1：第 0 天那个保底槽的**战力载荷登记表**（2026-08-01）----------
#
# ## 它绑的是一次真实发生过、并且打断了主循环的事故（EXEC_PLAN 🔺 那条的前置）
#
# `2d989dc`（D-4a）把 `market_common` 的保底从金创药换成**老铁剑**（理由：恢复品保底 = 磨时间变最优解，
# 完全正确）；四天后 `0faba11`（W-2）给老铁剑加了一条 `grant_status_ids`（理由：给词条通道定价，
# 它量的是**竹林道**）。两次改动各自都对、各自都留了档，**而合起来把「起手 build 打赢 boss」
# 从 37.00/45.25% 抬到 80.25/83.00%**（CC-2 逐场闭合，两个不重叠窗口，配对 b/c = 173/0 · 151/0），
# 于是 charter 那句「不换 build 打不过」在真实玩家身上是假的（FF1 把那条断言改成量真实玩家后当场三条红）。
#
# **两次都没有理由去看 boss，也确实没看** —— 而当时在场的两个守卫都是绿的：
# `check_content` 的 R9 只问「保底里有没有**恢复品**」（装备在「数量叠加」那条轴上读数恒为 0，
# 它按自己的定义正确地放行了，还在 schema doc 里写着「`guaranteed` 里放装备是安全的」）；
# charter 那条 GUT 断言当时**不传 `inventory`**，量的是一个永远不穿装备的玩家。
#
# ## 为什么本条是一张**登记表**而不是一条规则（这是本条最该被读的一段）
#
# 最自然的规则写法是「第 0 天保底件不得带 `stat_mods`」。**那正是上一次犯过的错**：
# 它会拦住 D-4a 那一次（老铁剑 `attack +8`），**放过 W-2 那一次**（一行 `grant_status_ids`，值 +23.25pp）——
# 一条规则只瞄一条轴，而事故那两次走的是两条不同的轴。
# 故本条**不判对错，只判「变没变」**：把第 0 天必得那件东西**全部五条战力通道**原样抄成 golden，
# 任何一条动了都红。**它不阻止任何设计，它只强制那次改动的作者去报一个读数。**
# （同 X2 的 `test_initiative_flip_ledger_matches_content`：登记既成事实、不追认设计。）
#
# ## 它拦不住什么（AA1 那条：写清门的盲区）
#
#   · **拦不住「那件东西没变，而 boss 那一格变了」** —— 难度漂移归 `--matrix` 与 combat_lab 那一侧。
#   · **拦不住别的掉表**：黑风寨 / 废镖局的保底今天仍是老铁剑，**它们要走一天路 + 一次遭遇才够得到**，
#     与「第 0 天、出生地、必按的那颗按钮」不是一回事（journal 2026-08-01 §二末尾那条：
#     纪律里没有任何一位描述「玩家第几天够得到这个槽」）。本条只管第 0 天那一个槽。
#   · **拦不住「出生格改成了别的 tile」**：本条跟着 `SkeletonGameState.WORLD_START_TILE` 走，
#     出生格换人时它会自动去量新那一格 —— 那时这张 golden 会红，而红字说的是「表变了」，
#     不是「出生格变了」。**读到红先看是哪一种。**
#
# **变异钉**：把 `market_common.guaranteed` 改回 `item.weapon.old_iron_sword` → 本条红，
# 红字点名 `encounter.qinghe.pareto_boss_control` 并要求配对读数。
const NN1_DAY0_GUARANTEED_PAYLOAD := {
	"item.curio.zhenlei_fu": {
		"stat_mods": {},
		"consume_effects": {},
		"grant_status_ids": ["status.thunder_ward"],
		"grant_skill_ids": [],
		"learn_skill_id": "",
	},
}


## 一件 item 的「战力载荷」canonical 形状（五条通道，缺一条这张表就又只瞄一条轴了）。
func _nn1_payload_of(it: LtItemDef) -> Dictionary:
	return {
		"stat_mods": it.stat_mods.duplicate(),
		"consume_effects": it.consume_effects.duplicate(),
		"grant_status_ids": it.grant_status_ids.duplicate(),
		"grant_skill_ids": it.grant_skill_ids.duplicate(),
		"learn_skill_id": it.learn_skill_id,
	}


func test_nn1_day0_guaranteed_combat_payload_ledger() -> void:
	var state := SkeletonGameState.new_game()
	var start_tile: String = SkeletonGameState.WORLD_START_TILE
	var table_id: String = SkeletonGameState.tile_loot_table_id(state, start_tile)
	assert_false(table_id.is_empty(),
		"前提：出生格 '%s' 挂着一张掉表 —— 挂不上的话玩家第 0 天那颗按钮什么也不掉" % [start_tile])
	var tables := SkeletonGameState.load_loot_tables()
	assert_true(tables.has(table_id), "前提：出生格那张掉表 '%s' 加载得起来" % [table_id])
	if not tables.has(table_id):
		return
	var defs := SkeletonGameState.load_item_defs()
	var got: Dictionary = {}
	for raw_id in (tables[table_id] as LtLootTableDef).guaranteed:
		var item_id: String = String(raw_id)
		assert_true(defs.has(item_id), "保底件 '%s' 不在物品目录里（R8 该先红，本条只是接住）" % [item_id])
		if defs.has(item_id):
			got[item_id] = _nn1_payload_of(defs[item_id] as LtItemDef)
	gut.p("[NN1] 第 0 天保底槽（%s → %s）：%s" % [start_tile, table_id, got])
	assert_eq(got, NN1_DAY0_GUARANTEED_PAYLOAD,
		("第 0 天必得那件东西的**战力载荷**变了（出生格 %s → %s）。这不是禁令，是一次记账要求：\n"
			+ "  改它之前，请先在 `encounter.qinghe.pareto_boss_control`（boss 那一格）上跑\n"
			+ "  「穿它 vs 裸装」× n≥400 × 两个不重叠种子窗口的**配对**胜率差，并把读数写进 commit body；\n"
			+ "  然后来改这张 golden。上一次没有人这么做，代价是 charter 那句话被打断了四天没人知道。\n"
			+ "  期望 %s\n  实测 %s")
			% [start_tile, table_id, NN1_DAY0_GUARANTEED_PAYLOAD, got])
