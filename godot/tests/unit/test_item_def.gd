extends GutTest
## LtItemDef 单测（loot_lab L1）。覆盖：
##   1) 归一化 + 默认填充 + whole-number-float 回收；
##   2) fail-loud 守卫（未知键 / 缺必填 id·item_type / 坏枚举 item_type·equip_slot·rarity / 负 base_value /
##      stat_mods 超界·未知维度·非整 / 跨字段：可装备缺槽·非可装备带槽·learn_skill_id 非 manual / 非串数组元素）；
##   3) round-trip 稳定 + GOLDEN 形状冻结 + seed 内容全加载；
##   4) schema/代码 drift 门（键集合 / 三枚举闭集 / stat_mods 上界与维度 / consume_effects 维度与区间 /
##      lint 声明单一权威，含 R9 forbidden_referrers）；
##   5) **consume_effects（D-4a）**：仅 consumable 可非空 · 无效果 consumable 合法 · 未知维度/非整/非 dict
##      reject · 区间 [CONSUME_HP_MIN, CONSUME_HP_MAX] 端点合法而越界（含 0/负/INT64_MIN）reject ·
##      **上界真的低于一条命**（一嗑回不满 = 恢复通道有代价的底线）。

const SCHEMA_PATH := "res://labs/loot_lab/data/schemas/item_def.schema.json"
const ITEMS_DIR := "res://labs/loot_lab/data/items/"


func _minimal() -> Dictionary:
	# id + item_type 是仅有的两个必填字段（item_type=manual → 无须 equip_slot）。
	return {"id": "item.manual.blank", "item_type": "manual"}


func _full() -> Dictionary:
	return {
		"id": "item.weapon.beiming_blade", "display_name": "北冥剑",
		"item_type": "weapon", "equip_slot": "main_hand", "rarity": "rare",
		"stat_mods": {"attack": 12, "defense": -6},
		"grant_status_ids": ["status.beiming"], "grant_skill_ids": ["skill.hidden_weapon.liuye_feidao"],
		"base_value": 120, "tags": ["weapon", "scarce"],
	}


# ---------- 归一化 + 默认 ----------

func test_minimal_fills_defaults() -> void:
	var it := LtItemDef.from_dict(_minimal())
	assert_not_null(it)
	assert_eq(it.id, "item.manual.blank")
	assert_eq(it.item_type, "manual")
	assert_eq(it.display_name, "")
	assert_eq(it.equip_slot, "", "manual 无槽")
	assert_eq(it.rarity, "common", "rarity 默认 common")
	assert_eq(it.stat_mods, {})
	assert_eq(it.grant_status_ids, [])
	assert_eq(it.grant_skill_ids, [])
	assert_eq(it.learn_skill_id, "")
	assert_eq(it.base_value, 0)
	assert_eq(it.tags, [])
	assert_eq(it.schema_version, 1)


func test_full_load() -> void:
	var it := LtItemDef.from_dict(_full())
	assert_not_null(it)
	assert_eq(it.display_name, "北冥剑", "中文只进 display_name")
	assert_eq(it.item_type, "weapon")
	assert_eq(it.equip_slot, "main_hand")
	assert_eq(it.rarity, "rare")
	assert_eq(it.stat_mods, {"attack": 12, "defense": -6}, "有符号加性定值")
	assert_eq(it.grant_status_ids, ["status.beiming"])
	assert_eq(it.grant_skill_ids, ["skill.hidden_weapon.liuye_feidao"])
	assert_eq(it.base_value, 120)
	assert_eq(it.tags, ["weapon", "scarce"])


func test_manual_carries_learn_skill_id() -> void:
	var it := LtItemDef.from_dict({
		"id": "item.manual.hantan_zhang_pu", "item_type": "manual",
		"learn_skill_id": "skill.palm.hantan_zhang",
	})
	assert_not_null(it)
	assert_eq(it.learn_skill_id, "skill.palm.hantan_zhang", "manual 类可携 learn_skill_id")
	assert_eq(it.equip_slot, "", "manual 无槽")


func test_whole_number_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int（base_value + stat_mods 值）。
	var it := LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"base_value": 20.0, "stat_mods": {"attack": 8.0, "speed": -1.0},
	})
	assert_not_null(it)
	assert_eq(it.base_value, 20)
	assert_eq(typeof(it.base_value), TYPE_INT)
	assert_eq(it.stat_mods["attack"], 8)
	assert_eq(typeof(it.stat_mods["attack"]), TYPE_INT)
	assert_eq(it.stat_mods["speed"], -1)


func test_tags_defensive_copy() -> void:
	var raw_tags: Array = ["weapon"]
	var it := LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "tags": raw_tags})
	assert_not_null(it)
	raw_tags.append("iron")
	assert_eq(it.tags, ["weapon"], "tags 应为防御性拷贝，不受源数组后续改动影响")


func test_grant_status_ids_defensive_copy() -> void:
	var raw_ids: Array = ["status.beiming"]
	var it := LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "grant_status_ids": raw_ids})
	assert_not_null(it)
	raw_ids.append("status.chill")
	assert_eq(it.grant_status_ids, ["status.beiming"], "grant_status_ids 应为防御性拷贝")


func test_stat_mods_canonical_order() -> void:
	# 输入乱序，输出按 STAT_MOD_KEYS 固定顺序（canonical，golden 友好）。
	var it := LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"speed": -1, "attack": 8},
	})
	assert_not_null(it)
	assert_eq(it.to_dict()["stat_mods"].keys(), ["attack", "speed"], "stat_mods 按 STAT_MOD_KEYS 序输出")


# ---------- fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "typo": 1}))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	assert_null(LtItemDef.from_dict({"item_type": "weapon"}))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "", "item_type": "weapon"}))
	assert_push_error("'id' 必填")


func test_non_string_id_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": 42, "item_type": "weapon"}))
	assert_push_error("'id' 必填")


func test_missing_item_type_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x"}))
	assert_push_error("'item_type' 必填")


func test_bad_item_type_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "gizmo"}))
	assert_push_error("'item_type' 必填")


func test_bad_equip_slot_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "backpack"}))
	assert_push_error("'equip_slot' 必须")


func test_bad_rarity_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "rarity": "legendary"}))
	assert_push_error("'rarity' 必须")


func test_bad_schema_version_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "schema_version": 2}))
	assert_push_error("'schema_version' 必须是 1")


func test_negative_base_value_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "base_value": -1}))
	assert_push_error("'base_value' 必须 >=")


func test_fractional_base_value_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "base_value": 1.5}))
	assert_push_error("'base_value' 必须是整数")


# ---------- 跨字段守卫（品类 ↔ 槽 ↔ 功法）----------

func test_equippable_missing_slot_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon"}))
	assert_push_error("'equip_slot' 对可装备品类")


func test_non_equippable_with_slot_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.consumable.x", "item_type": "consumable", "equip_slot": "main_hand"}))
	assert_push_error("'equip_slot' 对非可装备品类")


func test_manual_with_slot_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.manual.x", "item_type": "manual", "equip_slot": "trinket"}))
	assert_push_error("'equip_slot' 对非可装备品类")


func test_equip_slot_empty_string_ok_for_manual() -> void:
	# 显式空串 = 无槽，manual 合法。
	assert_not_null(LtItemDef.from_dict({"id": "item.manual.x", "item_type": "manual", "equip_slot": ""}))


func test_equip_slot_null_ok_for_manual() -> void:
	# 显式 null = 无槽，manual 合法。
	assert_not_null(LtItemDef.from_dict({"id": "item.manual.x", "item_type": "manual", "equip_slot": null}))


func test_learn_skill_id_on_non_manual_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"learn_skill_id": "skill.palm.hantan_zhang",
	}))
	assert_push_error("'learn_skill_id' 仅 'manual'")


# ---------- stat_mods 守卫 ----------

func test_stat_mods_unknown_dimension_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"luck": 5},
	}))
	assert_push_error("'stat_mods' 未知属性键")


func test_stat_mods_non_int_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": 1.5},
	}))
	assert_push_error("'stat_mods.attack' 必须是整数")


func test_stat_mods_at_bound_ok() -> void:
	assert_not_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": LtItemDef.STAT_MOD_ABS_MAX},
	}), "上界本身合法")


func test_stat_mods_above_bound_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": LtItemDef.STAT_MOD_ABS_MAX + 1},
	}))
	assert_push_error("绝对值必须 <=")


func test_stat_mods_negative_at_bound_ok() -> void:
	assert_not_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"defense": -LtItemDef.STAT_MOD_ABS_MAX},
	}), "负下界本身合法（有符号）")


## #7 变异钉：INT64_MIN 绕过 |v|≤10000。absi(INT64_MIN) 因补码溢出仍是负 INT64_MIN，> 10000 为 false → 旧
## absi 判会接受 INT64_MIN 击穿契约。显式区间判 [-MAX, MAX] 无此盲点。恢复 absi 判 → 本测试转红。
## （字面量 -9223372036854775808 溢出，用 -9223372036854775807 - 1 构造 INT64_MIN 的 TYPE_INT 值。）
func test_stat_mods_int64_min_rejected() -> void:
	var int64_min: int = -9223372036854775807 - 1
	assert_eq(typeof(int64_min), TYPE_INT, "构造的 INT64_MIN 须是 TYPE_INT（真传进 coerce_int）")
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": int64_min},
	}), "INT64_MIN 绝对值绕过（absi 补码溢出）须被显式区间判拦下")
	assert_push_error("绝对值必须 <=")


func test_stat_mods_not_dict_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": [1, 2],
	}))
	assert_push_error("'stat_mods' 必须是对象")


# ---------- consume_effects 守卫（D-4a：有代价的恢复通道） ----------

func _consumable(effects: Variant) -> Dictionary:
	var raw: Dictionary = {"id": "item.consumable.x", "item_type": "consumable"}
	if effects != null:
		raw["consume_effects"] = effects
	return raw


func test_consumable_carries_consume_effects() -> void:
	var it := LtItemDef.from_dict(_consumable({"satiety": 18, "hp": 12}))
	assert_not_null(it)
	assert_eq(it.consume_effects, {"hp": 12, "satiety": 18}, "modifier list 按白名单顺序归一化")
	assert_eq(typeof(it.consume_effects["hp"]), TYPE_INT)
	assert_eq(typeof(it.consume_effects["satiety"]), TYPE_INT)


func test_consume_effects_whole_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int（同 stat_mods/base_value）。
	var it := LtItemDef.from_dict(_consumable({"hp": 12.0}))
	assert_not_null(it)
	assert_eq(it.consume_effects["hp"], 12)
	assert_eq(typeof(it.consume_effects["hp"]), TYPE_INT)


## **变异钉 ④**：非 consumable 带 consume_effects → reject（同 learn_skill_id 仅 manual 的跨字段先例）。
## 去掉跨字段校验 → 本条 + 下一条转红（装备/秘籍会长出「喝一口回血」这种无处结算的效果）。
func test_consume_effects_on_non_consumable_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand",
		"consume_effects": {"hp": 10},
	}))
	assert_push_error("'consume_effects' 仅 'consumable'")


func test_consume_effects_on_manual_rejected() -> void:
	assert_null(LtItemDef.from_dict({
		"id": "item.manual.x", "item_type": "manual", "consume_effects": {"hp": 10},
	}))
	assert_push_error("'consume_effects' 仅 'consumable'")


## 对照：**空** consume_effects 在非 consumable 上合法（跨字段收紧不得误伤「没写效果」的常态）。
## 没有这条，上面两条可以靠「所有非 consumable 一律 reject」通过——那会把整个内容库打死。
func test_empty_consume_effects_on_non_consumable_still_ok() -> void:
	assert_not_null(LtItemDef.from_dict({
		"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "consume_effects": {},
	}), "空 consume_effects = 没有效果，任何品类都合法")


## **无效果的 consumable 合法**（本棒的显式判定）：毒药粉那类 v1 无使用通道的赃物是**合法的纯库存
## token**，不是内容缺口 —— loader 不做「consumable 必须有效果」的一刀切，逐件判定归内容纪律。
func test_consumable_without_effects_is_legal() -> void:
	assert_not_null(LtItemDef.from_dict(_consumable(null)), "无 consume_effects 的 consumable 合法")


func test_consume_effects_unknown_dimension_rejected() -> void:
	# v1 只做 hp 一维；qi/status 是范围外，写了必须 reject 而不是静默忽略（静默忽略 = 内容以为生效了）。
	assert_null(LtItemDef.from_dict(_consumable({"qi": 10})))
	assert_push_error("'consume_effects' 未知效果键")


func test_consume_effects_non_int_rejected() -> void:
	assert_null(LtItemDef.from_dict(_consumable({"hp": 1.5})))
	assert_push_error("'consume_effects.hp' 必须是整数")


func test_consume_effects_not_dict_rejected() -> void:
	assert_null(LtItemDef.from_dict(_consumable([10])))
	assert_push_error("'consume_effects' 必须是对象")


func test_consume_effects_at_bounds_ok() -> void:
	assert_not_null(LtItemDef.from_dict(_consumable({"hp": LtItemDef.CONSUME_HP_MIN})), "下界本身合法")
	assert_not_null(LtItemDef.from_dict(_consumable({"hp": LtItemDef.CONSUME_HP_MAX})), "上界本身合法")
	assert_not_null(LtItemDef.from_dict(_consumable({"satiety": LtItemDef.CONSUME_SATIETY_MIN})), "温饱下界合法")
	assert_not_null(LtItemDef.from_dict(_consumable({"satiety": LtItemDef.CONSUME_SATIETY_MAX})), "温饱上界合法")


## **上界 = 「一嗑回不满」的设计硬约束**（D-4a 的核心）：超界 **reject 非 clamp**。
## 悄悄夹住等于把「回满血」的意图留在数据里，下次调上界它就复活了。
func test_consume_effects_above_bound_rejected() -> void:
	assert_null(LtItemDef.from_dict(_consumable({"hp": LtItemDef.CONSUME_HP_MAX + 1})))
	assert_push_error("必须 ∈ [")
	assert_null(LtItemDef.from_dict(_consumable({"satiety": LtItemDef.CONSUME_SATIETY_MAX + 1})))
	assert_push_error("必须 ∈ [")


func test_consume_effects_zero_rejected() -> void:
	# 0 = 「服了没效果」= 内容缺口伪装成合法数据；要表达无效果请**删字段**（同 R6 概率端点禁 0 的口径）。
	assert_null(LtItemDef.from_dict(_consumable({"hp": 0})))
	assert_push_error("必须 ∈ [")


func test_consume_effects_negative_rejected() -> void:
	assert_null(LtItemDef.from_dict(_consumable({"hp": -5})))
	assert_push_error("必须 ∈ [")


## INT64_MIN 不得绕过区间判（同 stat_mods 的 #7 变异钉：absi 补码溢出的盲点）。
func test_consume_effects_int64_min_rejected() -> void:
	var int64_min: int = -9223372036854775807 - 1
	assert_eq(typeof(int64_min), TYPE_INT)
	assert_null(LtItemDef.from_dict(_consumable({"hp": int64_min})))
	assert_push_error("必须 ∈ [")


func test_consume_effects_canonical_order_and_copy() -> void:
	var it := LtItemDef.from_dict(_consumable({"satiety": 9, "hp": 7}))
	assert_eq(it.to_dict()["consume_effects"], {"hp": 7, "satiety": 9}, "to_dict 按固定维度顺序输出")
	(it.to_dict()["consume_effects"] as Dictionary)["hp"] = 999
	assert_eq(it.consume_effects["hp"], 7, "to_dict 出来的是拷贝，改它不该回写对象")


## **上界必须真的低于「一条命」**：这不是复述常量，而是钉住「一嗑回不满」这条设计约束本身。
## 若有人把 CONSUME_HP_MAX 调到 ≥ 玩家出生上限（120），本条转红 —— 那正是「以修复的名义
## 把磨时间造回最优解」的那一步。**用不等式而非等值断言**：调参 session 可以动数，但不能越线。
func test_consume_cap_cannot_full_heal_a_starting_player() -> void:
	# 120 = 玩家出生 hp 上限（skeleton PLAYER_SEED_STATS.hp）。**刻意写成字面量不 import skeleton**
	# ——loot_lab 不引 skeleton class_name（硬约束 ⑤），这里只是把设计前提写进断言。
	var player_hp_max_at_start: int = 120
	assert_lt(LtItemDef.CONSUME_HP_MAX * 2, player_hp_max_at_start,
		"两瓶顶配药也不该回满一条命（一嗑回不满 = 恢复通道有代价的底线）")
	assert_gt(LtItemDef.CONSUME_HP_MIN, 0, "下界须为正（0 = 内容缺口，应删字段）")


# ---------- 数组字段守卫 ----------

func test_non_string_tag_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "tags": ["weapon", 3]}))
	assert_push_error("'tags' 元素必须是字符串")


func test_tags_not_array_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "tags": "weapon"}))
	assert_push_error("'tags' 必须是数组")


func test_non_string_grant_status_id_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "grant_status_ids": [5]}))
	assert_push_error("'grant_status_ids' 元素必须是字符串")


# ---------- #6 空串元素守卫（grant_status_ids/grant_skill_ids/tags；status.*/skill.*/economy-tag 引用不得为空串） ----------
# 变异钉：移除 _string_array 的空串检查 → 下面三条 assert_null 转红（坏内容绕过 loader，check_content R2 又因 val=="" 跳过）。

func test_grant_status_ids_empty_string_element_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "grant_status_ids": [""]}))
	assert_push_error("'grant_status_ids' 元素不得为空字符串")


func test_grant_skill_ids_empty_string_element_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "grant_skill_ids": ["skill.a", ""]}))
	assert_push_error("'grant_skill_ids' 元素不得为空字符串")


func test_tags_empty_string_element_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "tags": ["weapon", ""]}))
	assert_push_error("'tags' 元素不得为空字符串")


func test_learn_skill_id_empty_string_still_ok() -> void:
	# 对照：learn_skill_id 空串 = 「无功法」合法语义（不走 _string_array），#6 收紧不得误伤它。
	assert_not_null(LtItemDef.from_dict({"id": "item.manual.x", "item_type": "manual", "learn_skill_id": ""}))


func test_display_name_non_string_rejected() -> void:
	assert_null(LtItemDef.from_dict({"id": "item.weapon.x", "item_type": "weapon", "equip_slot": "main_hand", "display_name": 7}))
	assert_push_error("'display_name' 必须是字符串")


# ---------- round-trip / golden / seed ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var it := LtItemDef.from_dict(_minimal())
	assert_eq(it.to_dict(), {
		"schema_version": 1, "id": "item.manual.blank", "display_name": "",
		"item_type": "manual", "equip_slot": "", "rarity": "common",
		"stat_mods": {}, "consume_effects": {},
		"grant_status_ids": [], "grant_skill_ids": [], "learn_skill_id": "",
		"base_value": 0, "tags": [],
	}, "LtItemDef.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var it := LtItemDef.from_dict(_full())
	var it2 := LtItemDef.from_dict(it.to_dict())
	assert_eq(it2.to_dict(), it.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_from_json_string_bad_top_level() -> void:
	assert_null(LtItemDef.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


func test_seed_content_loads() -> void:
	# Production catalog：全部 item 须加载成功且 round-trip 稳定。
	var dir := DirAccess.open(ITEMS_DIR)
	assert_not_null(dir, "data/items/ 应存在（L1 seed catalog）")
	if dir == null:
		return
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		count += 1
		var it := LtItemDef.from_json_string(FileAccess.get_file_as_string(ITEMS_DIR + fname))
		assert_not_null(it, "seed item 应加载成功：%s" % fname)
		if it != null:
			assert_eq(LtItemDef.from_dict(it.to_dict()).to_dict(), it.to_dict(), "%s round-trip 稳定" % fname)
	assert_eq(count, 32, "L7 的 30 件 seed item + NN1 镇雷符 + A26 清河烧饼 = 32")


func test_a26_qinghe_shaobing_loads_with_the_exact_closed_definition() -> void:
	var item := LtItemDef.from_json_string(FileAccess.get_file_as_string(
		ITEMS_DIR + "qinghe_shaobing.json"))
	assert_not_null(item)
	if item == null:
		return
	assert_eq(item.to_dict(), {
		"schema_version": 1,
		"id": "item.consumable.qinghe_shaobing",
		"display_name": "清河烧饼",
		"item_type": "consumable",
		"equip_slot": "",
		"rarity": "common",
		"stat_mods": {},
		"consume_effects": {"hp": 4, "satiety": 20},
		"grant_status_ids": [],
		"grant_skill_ids": [],
		"learn_skill_id": "",
		"base_value": 15,
		"tags": ["food", "local_product", "perishable"],
	}, "A26 food must not acquire equipment, skill, status or buff behavior")


## 回归门（backstop codex #6/#9 的 linter 假绿）：权威 loader 门实测覆盖**全部** data/items seed。
## check_content（Python）不跑 GDScript loader，其 R2/R5 对空串元素/可装备品类空槽是粗粒度门；坏 seed
## （空串引用、可装备缺槽等）须由 from_json_string 跨字段校验实测拦住。此门加载每个文件、断言非 null。
func test_all_seed_items_load_via_loader_gate() -> void:
	var dir := DirAccess.open(ITEMS_DIR)
	assert_not_null(dir, "data/items/ 应存在")
	if dir == null:
		return
	var loaded := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var it := LtItemDef.from_json_string(FileAccess.get_file_as_string(ITEMS_DIR + fname))
		assert_not_null(it, "seed item 须经权威 loader 加载成功（backstop 坏内容 linter 假绿）：%s" % fname)
		loaded += 1
	assert_true(loaded > 0, "至少覆盖一个 seed item 文件")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(LtItemDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in LtItemDef.ITEM_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 LtItemDef.ITEM_KEYS 逐项一致（含顺序）")

	assert_eq(int(schema["schema_version"]), LtItemDef.SCHEMA_VERSION, "schema_version 漂移")

	# 三枚举闭集（单一权威 = 代码常量）。
	assert_eq(schema["fields"]["item_type"]["enum"], _packed_to_array(LtItemDef.ITEM_TYPES), "item_type 闭集漂移")
	assert_eq(schema["fields"]["equip_slot"]["enum"], _packed_to_array(LtItemDef.EQUIP_SLOTS), "equip_slot 闭集漂移")
	assert_eq(schema["fields"]["rarity"]["enum"], _packed_to_array(LtItemDef.RARITIES), "rarity 闭集漂移")

	# stat_mods 维度白名单 + |v| 上界（单一权威 = 代码常量）。
	assert_eq(schema["fields"]["stat_mods"]["stat_keys"], _packed_to_array(LtItemDef.STAT_MOD_KEYS), "stat_mods 维度白名单漂移")
	assert_eq(int(schema["fields"]["stat_mods"]["value_abs_max"]), LtItemDef.STAT_MOD_ABS_MAX, "stat_mods |v| 上界漂移")

	# consume_effects 维度白名单 + 取值区间（单一权威 = 代码常量，D-4a）。**上界是设计约束**
	# （一嗑回不满），schema 与 loader 任一处单独改动都会在这里变红。
	assert_eq(schema["fields"]["consume_effects"]["effect_keys"], _packed_to_array(LtItemDef.CONSUME_EFFECT_KEYS),
		"consume_effects 维度白名单漂移")
	var schema_ranges: Dictionary = schema["fields"]["consume_effects"]["value_ranges"]
	var normalized_ranges: Dictionary = {}
	for effect_key in LtItemDef.CONSUME_EFFECT_KEYS:
		var schema_bounds: Dictionary = schema_ranges[effect_key]
		normalized_ranges[effect_key] = {
			"min": int(schema_bounds["min"]),
			"max": int(schema_bounds["max"]),
		}
	assert_eq(normalized_ranges, LtItemDef.CONSUME_EFFECT_RANGES,
		"consume_effects 各维取值区间漂移")

	# base_value 非负下界（单一权威 = loader min 0）。
	assert_eq(int(schema["fields"]["base_value"]["min"]), 0, "base_value 下界漂移")

	# lint 字段声明是 schema 驱动的单一权威（check_content 消费）。
	assert_eq(schema["lint"]["id_field"], "id", "id_field 声明漂移")
	assert_eq(schema["lint"]["tag_fields"], [{"path": "tags", "domain": "economy"}], "R3 tag_fields 声明漂移")
	assert_eq(schema["lint"]["ref_fields"], [
		{"path": "grant_status_ids[]", "category": "status"},
		{"path": "grant_skill_ids[]", "category": "skill"},
		{"path": "learn_skill_id", "category": "skill"},
	], "R2 ref_fields 声明漂移")
	# R5 registry_fields（L2 翻开）：item_type/equip_slot/rarity → loot_registry 三闭集 section。
	# 空值语义（equip_slot 对 consumable/manual 缺省/null → R5 跳过）与成员/闭集锁定归 test_loot_registry.gd。
	assert_eq(schema["lint"]["registry_fields"], [
		{"path": "item_type", "registry": "item_type"},
		{"path": "equip_slot", "registry": "equip_slot"},
		{"path": "rarity", "registry": "rarity"},
	], "R5 registry_fields 声明漂移（L2 翻开 item_type/equip_slot/rarity→loot_registry）")
	# R9 forbidden_referrers（D-4a）：恢复品不得进掉表 guaranteed —— 本棒最重要的那条设计纪律的**门**。
	# 只钉三个判据字段，不钉 doc（理由全文允许改写）；删掉这条声明 → check_content 的 R9 静默失效，
	# 本断言是它唯一的守卫。
	var forbidden: Array = schema["lint"]["forbidden_referrers"]
	assert_eq(forbidden.size(), 1, "R9 声明数漂移（v1 恰一条：恢复品不进保底）")
	assert_eq((forbidden[0] as Dictionary)["category"], "loot", "R9 引用方类别漂移")
	assert_eq((forbidden[0] as Dictionary)["path"], "guaranteed[]", "R9 禁止位置漂移（保底掉落）")
	assert_eq((forbidden[0] as Dictionary)["when_field"], "consume_effects", "R9 判据字段漂移")
	var finite: Array = forbidden[0].get("allowed_refs", [])
	assert_eq(finite.size(), 1, "one explicitly stock-bounded food source exception")
	if finite.size() == 1:
		assert_eq(finite[0]["referrer_id"], "loot.qinghe.farmland_provisions")
		assert_eq(finite[0]["target_id"], "item.consumable.qinghe_shaobing")
		assert_eq(finite[0]["source_ids"], ["tile.qinghe.eastern_fields", "tile.qinghe.south_fields"])
		assert_eq(finite[0]["stock_field"], "resource_pools.grain")
		assert_eq(finite[0]["capacity_field"], "resource_capacity.grain")
		assert_eq(finite[0]["renewal_field"], "respawn_day")
		# Raw JSON metadata numbers are floats in Godot. Compare the exact
		# value without an int cast that would also accept fractional values.
		assert_eq(finite[0]["max_refs"], 2.0)
	assert_true(String((forbidden[0] as Dictionary).get("doc", "")).length() > 0, "R9 声明须带 doc（违规行会引用它）")


func _packed_to_array(p: PackedStringArray) -> Array:
	var out: Array = []
	for e in p:
		out.append(e)
	return out
