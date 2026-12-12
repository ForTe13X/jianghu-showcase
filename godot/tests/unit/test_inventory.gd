extends GutTest
## LtInventory 单测（loot_lab L3）。照 test_wanted_state.gd 密度。覆盖：
##   1) new_empty GOLDEN 形状（含 equipped 5 槽预播空串 + 槽序）；
##   2) 归一化 + 默认填充 + owned whole-float 计数回收 + owned canonical 字母序 + equipped 重排到槽序 +
##      learned_skills dedup+sort + 防御性拷贝；
##   3) from_dict fail-loud 守卫（未知键 / owned 值 负·float·键非串·空键·非 dict / equipped 缺槽·多槽·
##      值非串 / learned_skills 非串数组·坏元素 / from_json 顶层非对象）；
##   4) is_valid 形状门（正例 new_empty/full；反例：非 dict/未知键/缺字段/owned strict TYPE_INT·**负**·空键/
##      equipped 缺槽·多槽·值非串/learned 重复·非串；空槽合法）；
##      **D-4a：owned 值下界从 1 放宽到 0** —— 0 = consume 用光最后一个后的墓碑键（Reducer 无删键 op），
##      须过 is_valid 与 from_dict，否则一瓶药毒死整个背包 / 存档 round-trip 断链；负数仍非法。
##   5) **is_valid 设计边界：不校验引用存在性/派生**（owned 键指向不存在 item、equipped 值不在 owned、
##      learned_skills 指向不存在 skill——形状合法故通过，同 ClWantedState 不校验 tier==tier_of(points)）；
##   6) round-trip 稳定 + canonical 排序稳定性 + 结构约束（RefCounted 非 Node）。


func _full() -> Dictionary:
	return {
		"owned": {"item.weapon.old_iron_sword": 1, "item.consumable.jinchuang_yao": 3},
		"equipped": {
			"main_hand": "item.weapon.old_iron_sword",
			"off_hand": "",
			"armor": "item.armor.tiegu_jia",
			"accessory": "",
			"trinket": "",
		},
		"learned_skills": ["skill.qinghe.hantan_zhang"],
	}


# ---------- new_empty GOLDEN ----------

func test_new_empty_golden_shape() -> void:
	# 钉死 new_empty 字段名/默认 + equipped 5 槽预播空串（字段重命名或默认漂移在此变红）。
	assert_eq(LtInventory.new_empty(), {
		"owned": {},
		"equipped": {
			"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "",
		},
		"learned_skills": [],
	}, "LtInventory.new_empty 形状/默认/equipped 预播漂移")


func test_new_empty_equipped_slot_order() -> void:
	# equipped 键序 = EQUIP_SLOTS 序（canonical，golden 友好）；每槽预播空串。
	var eq: Dictionary = LtInventory.new_empty()["equipped"]
	assert_eq(eq.keys(), ["main_hand", "off_hand", "armor", "accessory", "trinket"],
		"equipped 键必须按 EQUIP_SLOTS 序")
	for slot in LtInventory.EQUIP_SLOTS:
		assert_eq(eq[slot], "", "槽 '%s' 应预播空串" % slot)


func test_new_empty_is_valid() -> void:
	assert_true(LtInventory.is_valid(LtInventory.new_empty()), "空 inventory（new_game 播种）必须合法")


# ---------- 归一化 + 默认 ----------

func test_empty_from_dict_fills_defaults() -> void:
	var inv := LtInventory.from_dict({})
	assert_not_null(inv)
	assert_eq(inv.owned, {})
	assert_eq(inv.equipped, {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "",
	}, "equipped 缺省预播 5 槽空串")
	assert_eq(inv.learned_skills, [])


func test_full_load() -> void:
	var inv := LtInventory.from_dict(_full())
	assert_not_null(inv)
	assert_eq(inv.owned, {"item.consumable.jinchuang_yao": 3, "item.weapon.old_iron_sword": 1})
	assert_eq(inv.equipped["main_hand"], "item.weapon.old_iron_sword")
	assert_eq(inv.equipped["armor"], "item.armor.tiegu_jia")
	assert_eq(inv.equipped["off_hand"], "")
	assert_eq(inv.learned_skills, ["skill.qinghe.hantan_zhang"])


func test_owned_whole_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int。
	var inv := LtInventory.from_dict({"owned": {"item.weapon.old_iron_sword": 2.0}})
	assert_not_null(inv)
	assert_eq(typeof(inv.owned["item.weapon.old_iron_sword"]), TYPE_INT)
	assert_eq(inv.owned["item.weapon.old_iron_sword"], 2)


func test_owned_canonical_key_order() -> void:
	# 无序输入 → 键字母序输出（canonical / golden 友好）。
	var inv := LtInventory.from_dict({"owned": {
		"item.weapon.zzz": 1, "item.armor.aaa": 1, "item.curio.mmm": 1,
	}})
	assert_not_null(inv)
	assert_eq(inv.to_dict()["owned"].keys(),
		["item.armor.aaa", "item.curio.mmm", "item.weapon.zzz"])


func test_equipped_reordered_to_slot_order() -> void:
	# equipped 乱序输入 → 按 EQUIP_SLOTS 序输出（不依赖输入键序）。
	var inv := LtInventory.from_dict({"equipped": {
		"trinket": "", "main_hand": "item.weapon.x", "armor": "", "accessory": "", "off_hand": "",
	}})
	assert_not_null(inv)
	assert_eq(inv.to_dict()["equipped"].keys(),
		["main_hand", "off_hand", "armor", "accessory", "trinket"])


func test_learned_skills_dedup_preserves_insert_order() -> void:
	# #2：归一化 = 去重 + **保留插入序**（不字母序）。learned_skills 是 append-only 台账，插入序 canonical
	# 与 ledger.learn 的 op:append 尾插自洽；若排序则 append 产的合法态与归一化态 StateHash 分歧（破 replay）。
	# 变异钉：恢复 _learned_array 的 .sort() → 本断言（期望插入序 [b,a]）转红。
	var inv := LtInventory.from_dict({"learned_skills": ["skill.b", "skill.a", "skill.b"]})
	assert_not_null(inv)
	assert_eq(inv.learned_skills, ["skill.b", "skill.a"], "learned_skills 去重 + 保留插入序（非字母序）")


func test_owned_defensive_copy() -> void:
	var raw_owned: Dictionary = {"item.weapon.x": 1}
	var inv := LtInventory.from_dict({"owned": raw_owned})
	assert_not_null(inv)
	raw_owned["item.weapon.y"] = 2
	assert_false(inv.owned.has("item.weapon.y"), "owned 应为防御性拷贝")


# ---------- from_dict fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(LtInventory.from_dict({"typo": 1}))
	assert_push_error("未知键")


## **D-4a 定案**：0 计数**合法**（consume 用光最后一个只能留 0——Reducer 无删键 op，见类注释
## 「owned 归零策略」）。下界留 1 会让「用光最后一瓶药再存盘」的档在读回时判损坏。
func test_owned_zero_count_accepted_as_tombstone() -> void:
	var inv := LtInventory.from_dict({"owned": {"item.weapon.x": 0}})
	assert_not_null(inv, "0 计数 = 用光了的墓碑键，from_dict 须收得下（否则存档 round-trip 断链）")
	assert_eq(inv.owned, {"item.weapon.x": 0}, "0 原样保留，不被抹成缺键、也不被抬成 1")


func test_owned_negative_count_rejected() -> void:
	# 负计数仍非法：它是 consume 漏了下界守卫的唯一症状，放宽到 0 **不等于**放宽到负。
	assert_null(LtInventory.from_dict({"owned": {"item.weapon.x": -1}}))
	assert_push_error("必须 >= 0")


func test_owned_fractional_count_rejected() -> void:
	assert_null(LtInventory.from_dict({"owned": {"item.weapon.x": 1.5}}))
	assert_push_error("必须是整数")


func test_owned_empty_key_rejected() -> void:
	assert_null(LtInventory.from_dict({"owned": {"": 1}}))
	assert_push_error("键必须是非空字符串")


func test_owned_not_dict_rejected() -> void:
	assert_null(LtInventory.from_dict({"owned": ["item.weapon.x"]}))
	assert_push_error("'owned' 必须是 Dictionary")


func test_equipped_missing_slot_rejected() -> void:
	# equipped present 但缺槽 → reject（present-but-incomplete 不宽容；只有整字段缺省才预播）。
	assert_null(LtInventory.from_dict({"equipped": {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "",
	}}))
	assert_push_error("缺槽")


func test_equipped_extra_slot_rejected() -> void:
	assert_null(LtInventory.from_dict({"equipped": {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "", "bogus": "",
	}}))
	assert_push_error("未知槽")


func test_equipped_non_string_value_rejected() -> void:
	assert_null(LtInventory.from_dict({"equipped": {
		"main_hand": 5, "off_hand": "", "armor": "", "accessory": "", "trinket": "",
	}}))
	assert_push_error("必须是字符串")


func test_equipped_not_dict_rejected() -> void:
	assert_null(LtInventory.from_dict({"equipped": ["main_hand"]}))
	assert_push_error("'equipped' 必须是 Dictionary")


func test_learned_skills_not_array_rejected() -> void:
	assert_null(LtInventory.from_dict({"learned_skills": "skill.a"}))
	assert_push_error("'learned_skills' 必须是数组")


func test_learned_skills_bad_element_rejected() -> void:
	assert_null(LtInventory.from_dict({"learned_skills": ["skill.a", 3]}))
	assert_push_error("元素必须是字符串")


func test_from_json_string_bad_top_level() -> void:
	assert_null(LtInventory.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- is_valid 形状门 ----------

func test_full_dict_is_valid() -> void:
	assert_true(LtInventory.is_valid(_full()))


func test_is_valid_rejects_non_dict() -> void:
	assert_false(LtInventory.is_valid(42))
	assert_false(LtInventory.is_valid(["owned"]))


func test_is_valid_rejects_unknown_key() -> void:
	var d := _full()
	d["typo"] = 1
	assert_false(LtInventory.is_valid(d))


func test_is_valid_rejects_missing_key() -> void:
	var d := _full()
	d.erase("learned_skills")
	assert_false(LtInventory.is_valid(d))


func test_is_valid_rejects_owned_non_int() -> void:
	# is_valid 是 strict shape gate：要求已 canonical 的 TYPE_INT（whole-float 回收是 from_dict 的活）。
	var d := _full()
	d["owned"] = {"item.weapon.x": 1.0}
	assert_false(LtInventory.is_valid(d), "is_valid 要求 strict TYPE_INT，不接受 whole-float 计数")


## **D-4a 的关键一条**：0 计数须过 is_valid。不过的话，`LtLootLedger._inventory_or_null` 会对
## **之后每一次** grant/equip/learn/consume 都 fail-loud —— 用光最后一瓶药就把整个背包永久毒死。
## 变异钉：把 is_valid 的 owned 下界改回 1 → 本条 + test_loot_ledger 的「用光留 0」两条一起转红。
func test_is_valid_accepts_owned_zero_tombstone() -> void:
	var d := _full()
	d["owned"] = {"item.weapon.x": 0}
	assert_true(LtInventory.is_valid(d), "0 计数（consume 用光后的墓碑键）须合法")


func test_is_valid_rejects_owned_negative() -> void:
	var d := _full()
	d["owned"] = {"item.weapon.x": -1}
	assert_false(LtInventory.is_valid(d), "负计数一律非法（放宽到 0 不等于放宽到负）")


func test_is_valid_rejects_owned_empty_key() -> void:
	var d := _full()
	d["owned"] = {"": 1}
	assert_false(LtInventory.is_valid(d))


func test_is_valid_rejects_owned_not_dict() -> void:
	var d := _full()
	d["owned"] = ["item.weapon.x"]
	assert_false(LtInventory.is_valid(d))


func test_is_valid_rejects_equipped_missing_slot() -> void:
	var d := _full()
	d["equipped"] = {"main_hand": "", "off_hand": "", "armor": "", "accessory": ""}
	assert_false(LtInventory.is_valid(d), "equipped 缺槽（不足 5）invalid")


func test_is_valid_rejects_equipped_extra_slot() -> void:
	var d := _full()
	d["equipped"] = {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "", "bogus": "",
	}
	assert_false(LtInventory.is_valid(d), "equipped 多余键（超 5）invalid")


func test_is_valid_rejects_equipped_wrong_slot_name_same_count() -> void:
	# 键数恰 5 但含非法槽（少 trinket 多 bogus）——size 校验过不了缺槽守卫（鸽笼）。
	var d := _full()
	d["equipped"] = {"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "bogus": ""}
	assert_false(LtInventory.is_valid(d), "键数=5 但槽名非法仍 invalid（缺 trinket）")


func test_is_valid_rejects_equipped_non_string_value() -> void:
	var d := _full()
	d["equipped"] = {"main_hand": 5, "off_hand": "", "armor": "", "accessory": "", "trinket": ""}
	assert_false(LtInventory.is_valid(d))


## #3 变异钉：equipped 用 StringName 键。&"main_hand" 与 String hash 相等 → has("main_hand") 与 size==5
## 都满足，旧 is_valid 返 true，但 StateHash._encode_dict 要求 String 键会崩（is_valid 过但 hash 崩）。
## 逐键 typeof(key)==TYPE_STRING 校验拦下。删该键类型检查 → 本测试转红。
func test_is_valid_rejects_equipped_stringname_key() -> void:
	var d := _full()
	d["equipped"] = {
		&"main_hand": "", &"off_hand": "", &"armor": "", &"accessory": "", &"trinket": "",
	}
	assert_false(LtInventory.is_valid(d), "equipped StringName 键须 invalid（StateHash 要求 String 键）")


func test_is_valid_stringname_equipped_would_crash_state_hash() -> void:
	# 佐证动机：StringName-键 equipped 若通过 is_valid 会让 StateHash fail-loud（返回 ""）——两门须一致。
	var d := _full()
	d["equipped"] = {
		&"main_hand": "", &"off_hand": "", &"armor": "", &"accessory": "", &"trinket": "",
	}
	assert_eq(StateHash.of(d), "", "StringName 键使 StateHash fail-loud，故 is_valid 也须拒（防 is_valid 过 hash 崩）")
	assert_push_error("dict 键必须是 String")  # 消费 StateHash 的预期 push_error（否则 GUT 记未预期错误）


func test_is_valid_allows_empty_equipped_slots() -> void:
	# 空串槽合法（腾空槽 / new_empty 预播 / unequip 结果）。
	var d := _full()
	d["equipped"]["main_hand"] = ""
	assert_true(LtInventory.is_valid(d), "空串槽值合法")


func test_is_valid_rejects_learned_duplicate() -> void:
	# canonical 要求已去重——重复元素 = 未归一化 = invalid（from_dict 会 dedup，is_valid 严格拒绝）。
	var d := _full()
	d["learned_skills"] = ["skill.a", "skill.a"]
	assert_false(LtInventory.is_valid(d), "is_valid 拒绝未去重的 learned_skills")


func test_is_valid_rejects_learned_non_string() -> void:
	var d := _full()
	d["learned_skills"] = ["skill.a", 3]
	assert_false(LtInventory.is_valid(d))


func test_is_valid_rejects_learned_not_array() -> void:
	var d := _full()
	d["learned_skills"] = "skill.a"
	assert_false(LtInventory.is_valid(d))


# ---------- is_valid 设计边界：不校验引用存在性/派生（同 ClWantedState 不校验 tier==tier_of(points)） ----------
# 变异钉：若给 is_valid 加「owned 键须指向真 item / equipped 值须在 owned / learned 须指向真 skill」校验，
# 下面转失败——那会把 shape 门耦合进内容存在性（脆），引用正确性归写入者 L4/L9 + content linter。

func test_is_valid_does_not_check_reference_existence() -> void:
	# 引用全指向不存在的 ID + 装备了 owned 里没有的物品——形状合法故 is_valid 通过。
	var d := {
		"owned": {"item.nonexistent.ghost": 5},
		"equipped": {
			"main_hand": "item.not_even_owned.phantom",
			"off_hand": "", "armor": "", "accessory": "", "trinket": "",
		},
		"learned_skills": ["skill.does_not_exist.void"],
	}
	assert_true(LtInventory.is_valid(d), "is_valid 不校验引用存在性（shape-only）")


# ---------- round-trip / canonical 稳定 ----------

func test_round_trip_stable() -> void:
	var inv := LtInventory.from_dict(_full())
	var inv2 := LtInventory.from_dict(inv.to_dict())
	assert_eq(inv2.to_dict(), inv.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_new_empty_round_trips() -> void:
	var inv := LtInventory.from_dict(LtInventory.new_empty())
	assert_not_null(inv)
	assert_eq(inv.to_dict(), LtInventory.new_empty(), "new_empty 经 loader round-trip 稳定")


func test_to_dict_owned_sorted_from_raw_object() -> void:
	# 手工构造乱序 owned（未经 from_dict）——to_dict 应重排为字母序（防御规整）。
	var inv := LtInventory.new()
	inv.owned = {"item.z": 1, "item.a": 2}
	assert_eq(inv.to_dict()["owned"].keys(), ["item.a", "item.z"])


func test_to_dict_equipped_fills_missing_slots() -> void:
	# 手工构造只填 1 槽的对象——to_dict 应补齐 5 槽（缺槽空串）+ 按 EQUIP_SLOTS 序。
	var inv := LtInventory.new()
	inv.equipped = {"trinket": "item.x"}
	assert_eq(inv.to_dict()["equipped"].keys(),
		["main_hand", "off_hand", "armor", "accessory", "trinket"])
	assert_eq(inv.to_dict()["equipped"]["main_hand"], "", "缺槽补空串")
	assert_eq(inv.to_dict()["equipped"]["trinket"], "item.x")


func test_to_dict_learned_dedup_preserves_insert_order_from_raw_object() -> void:
	# #2：手工构造重复 learned（未经 from_dict）——to_dict 去重但**保留插入序**（不排序，见 _unique_learned）。
	var inv := LtInventory.new()
	inv.learned_skills = ["skill.c", "skill.a", "skill.c", "skill.b"]
	assert_eq(inv.to_dict()["learned_skills"], ["skill.c", "skill.a", "skill.b"], "去重保留插入序（非字母序）")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(LtInventory.new() is RefCounted)
