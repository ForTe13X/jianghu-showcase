extends GutTest
## LtBuildAssembler.augment 单测（loot_lab L6，装备→build 桥）。覆盖：
##   1) stat_mods 叠加 + 夹取（cap / floor / 多件先累加后一次夹取的正确性）；
##   2) 不 mutate 入参（character/inventory/items 逐字段深比较 + 改返回值不影响入参，对抗验证 1c）；
##   3) grant_status merge（模板已带 + 装备再授予同 id → 只一条按 stacks 合并，不是两条；喂真
##      BattleAssembler._status_maps 验不 abort，对抗验证 P3）；
##   4) raw dict round-trip against 真 StatusEffect（钉死 dict 形状，产品不 import，仅测试比对，P5）；
##   5) 每战投影（同 character 连续 augment 结果一致，无累积回写）；
##   6) 空装备（全空槽 → 返回深拷贝原样，等值非同引用）；
##   7) 通道纪律 P4（纯 grant_status 物品不动 stats）；
##   8) fail-loud（缺 item / character 无 stats·statuses / inventory 坏形状 → null）。
## **测试 import combat StatusEffect（core）/ BattleAssembler（combat）做集成断言——产品代码零 import**
## （tests/ 目录豁免 check_lab_boundary，见其头注）。

const WEAPON_ID := "item.weapon.iron_sword"          # attack+8 / speed-1（P0 base_modifiers 同口径）
const ARMOR_ID := "item.armor.cloth_robe"            # defense+5 / speed+5
const RING_ID := "item.accessory.iron_ring"          # grant status.iron_skin（纯词条，无 stat_mods）
const CAP_ID := "item.weapon.god_blade"              # attack+10000（越 STAT_CAP）
const STATUS_X := "status.iron_skin"


# ---------- fixtures ----------

func _character(stat_overrides: Dictionary = {}, statuses: Array = []) -> Dictionary:
	var base_stats: Dictionary = {
		"hp": 100, "stamina": 10, "inner": 20,
		"attack": 10, "defense": 5, "speed": 8, "evasion": 3,
	}
	for k in stat_overrides:
		base_stats[k] = stat_overrides[k]
	return {
		"id": "npc.test.hero",
		"display_name": "",
		"stats": base_stats,
		"skills": [],
		"equipped_items": [],
		"traits": [],
		"statuses": statuses.duplicate(true),
		"tags": [],
	}


## canonical StatusEffect dict 字面（全 4 键，与 core StatusEffect.STATUS_KEYS 对齐）。
func _status(status_id: String, stacks: int = 1, duration: int = -1, source: String = "") -> Dictionary:
	return {"status_id": status_id, "stacks": stacks, "duration": duration, "source": source}


func _weapon() -> LtItemDef:
	return LtItemDef.from_dict({
		"id": WEAPON_ID, "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": 8, "speed": -1},
	})


func _armor() -> LtItemDef:
	return LtItemDef.from_dict({
		"id": ARMOR_ID, "item_type": "armor", "equip_slot": "armor",
		"stat_mods": {"defense": 5, "speed": 5},
	})


func _ring() -> LtItemDef:
	return LtItemDef.from_dict({
		"id": RING_ID, "item_type": "accessory", "equip_slot": "accessory",
		"grant_status_ids": [STATUS_X],
	})


func _cap_weapon() -> LtItemDef:
	return LtItemDef.from_dict({
		"id": CAP_ID, "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": 10000},
	})


func _catalog(defs: Array) -> Dictionary:
	var out: Dictionary = {}
	for d in defs:
		out[(d as LtItemDef).id] = d
	return out


func _inv(equipped_pairs: Dictionary = {}) -> Dictionary:
	var inv: Dictionary = LtInventory.new_empty()
	for slot in equipped_pairs:
		(inv["equipped"] as Dictionary)[slot] = equipped_pairs[slot]
	return inv


# ---------- ① stat_mods 叠加 + 夹取 ----------

func test_stat_mods_add() -> void:
	var out: Variant = LtBuildAssembler.augment(
		_character(), _inv({"main_hand": WEAPON_ID}), _catalog([_weapon()]))
	assert_not_null(out)
	assert_eq((out as Dictionary)["stats"]["attack"], 18, "base 10 + weapon attack+8 = 18")
	assert_eq((out as Dictionary)["stats"]["speed"], 7, "base 8 + weapon speed-1 = 7")
	assert_eq((out as Dictionary)["stats"]["defense"], 5, "未被装备触及的维度不变")


func test_stat_mods_clamped_to_cap() -> void:
	var out: Variant = LtBuildAssembler.augment(
		_character(), _inv({"main_hand": CAP_ID}), _catalog([_cap_weapon()]))
	assert_not_null(out)
	assert_eq((out as Dictionary)["stats"]["attack"], LtBuildAssembler.STAT_CAP,
		"base 10 + 10000 = 10010 → 夹到 STAT_CAP(10000)")


func test_stat_mods_clamped_to_floor() -> void:
	# base speed 0 + weapon speed-1 = -1 → 夹到 STAT_FLOOR(0)（Stats 非负不变量，下游 Stats.from_dict reject 负值）。
	var out: Variant = LtBuildAssembler.augment(
		_character({"speed": 0}), _inv({"main_hand": WEAPON_ID}), _catalog([_weapon()]))
	assert_not_null(out)
	assert_eq((out as Dictionary)["stats"]["speed"], LtBuildAssembler.STAT_FLOOR, "-1 夹到 floor 0")


## 多件先全累加、末尾一次夹取（非逐件夹）：base speed 3 + weapon(-1) + armor(+5) = 7；且验「先累加后夹」
## 不产生中途 floor 伪影（若逐件夹，负项在中途可能被 floor 吃掉——此例总和为正故都对，但下一个用例专钉）。
func test_multiple_items_stat_mods_summed() -> void:
	var out: Variant = LtBuildAssembler.augment(
		_character({"speed": 3}), _inv({"main_hand": WEAPON_ID, "armor": ARMOR_ID}),
		_catalog([_weapon(), _armor()]))
	assert_not_null(out)
	assert_eq((out as Dictionary)["stats"]["speed"], 7, "3 + (-1) + 5 = 7")
	assert_eq((out as Dictionary)["stats"]["attack"], 18, "10 + 8")
	assert_eq((out as Dictionary)["stats"]["defense"], 10, "5 + 5")


## 「先累加后夹」正确性钉：base attack 2、A 给 attack-5（若逐件夹会先 floor 到 0）、B 给 attack+5。
## 累加：2 + (-5) + 5 = 2（夹后仍 2）；逐件夹会得 2→0→5（错）。用两把武器不合法（同槽），故用武器+护甲承载 attack。
func test_sum_then_clamp_no_midway_floor_artifact() -> void:
	var minus_item := LtItemDef.from_dict({
		"id": "item.weapon.cursed", "item_type": "weapon", "equip_slot": "main_hand",
		"stat_mods": {"attack": -5}})
	var plus_item := LtItemDef.from_dict({
		"id": "item.armor.blessed", "item_type": "armor", "equip_slot": "armor",
		"stat_mods": {"attack": 5}})
	var out: Variant = LtBuildAssembler.augment(
		_character({"attack": 2}),
		_inv({"main_hand": "item.weapon.cursed", "armor": "item.armor.blessed"}),
		_catalog([minus_item, plus_item]))
	assert_not_null(out)
	assert_eq((out as Dictionary)["stats"]["attack"], 2,
		"2-5+5=2（先累加后夹；逐件夹会错成 5）")


# ---------- ② 不 mutate 入参（对抗验证 1c 关键） ----------

func test_augment_does_not_mutate_inputs() -> void:
	var character := _character({"speed": 3}, [_status(STATUS_X)])
	var inventory := _inv({"main_hand": WEAPON_ID, "accessory": RING_ID})
	var ring := _ring()
	var items := _catalog([_weapon(), ring])
	var char_before: Dictionary = character.duplicate(true)
	var inv_before: Dictionary = inventory.duplicate(true)
	var ring_before: Dictionary = ring.to_dict()

	var out: Variant = LtBuildAssembler.augment(character, inventory, items)
	assert_not_null(out)
	assert_eq(character, char_before, "augment 不得 mutate 入参 character（深比较）")
	assert_eq(inventory, inv_before, "augment 不得 mutate 入参 inventory（深比较）")
	assert_eq(ring.to_dict(), ring_before, "augment 不得 mutate 入参 items 里的 LtItemDef")


func test_mutating_return_does_not_affect_input() -> void:
	var character := _character()
	var out: Dictionary = LtBuildAssembler.augment(character, _inv({"main_hand": WEAPON_ID}), _catalog([_weapon()]))
	(out["stats"] as Dictionary)["attack"] = 99999
	(out["statuses"] as Array).append(_status("status.injected"))
	assert_eq(character["stats"]["attack"], 10, "改返回值 stats 不影响入参 character")
	assert_eq((character["statuses"] as Array).size(), 0, "改返回值 statuses 不影响入参 character")


# ---------- ③ grant_status merge（对抗验证 P3 关键） ----------

func test_grant_status_new_appends_canonical() -> void:
	# 模板无该 status，装备授予 → append 一条 canonical {status.X, 1, -1, ""}。
	var out: Variant = LtBuildAssembler.augment(
		_character(), _inv({"accessory": RING_ID}), _catalog([_ring()]))
	assert_not_null(out)
	var statuses: Array = (out as Dictionary)["statuses"]
	assert_eq(statuses.size(), 1, "授予一条新 status")
	assert_eq(statuses[0], _status(STATUS_X, 1, -1, ""), "canonical 字面 {status_id,stacks:1,duration:-1,source:''}")


func test_grant_status_merges_with_template_not_duplicate() -> void:
	# 模板已带 status.X（stacks 1）+ 装备再授予同 id → **只一条**，stacks 合并为 2（不是两条 → 不 abort 战斗）。
	var character := _character({}, [_status(STATUS_X, 1, -1, "mindlaw.foo")])
	var out: Variant = LtBuildAssembler.augment(character, _inv({"accessory": RING_ID}), _catalog([_ring()]))
	assert_not_null(out)
	var statuses: Array = (out as Dictionary)["statuses"]
	assert_eq(_count_status(statuses, STATUS_X), 1, "同 status_id merge 成一条（非两条）")
	assert_eq(_first_status(statuses, STATUS_X)["stacks"], 2, "stacks 相加 1+1=2（add_stacks 语义）")
	assert_eq(_first_status(statuses, STATUS_X)["source"], "mindlaw.foo", "保留既有 source（source 域 ≡ status_id）")


func test_grant_status_two_items_same_id_merge() -> void:
	# 两件装备各授予 status.X → 一条，stacks 2。
	var ring2 := LtItemDef.from_dict({
		"id": "item.trinket.jade", "item_type": "curio", "equip_slot": "trinket",
		"grant_status_ids": [STATUS_X]})
	var out: Variant = LtBuildAssembler.augment(
		_character(), _inv({"accessory": RING_ID, "trinket": "item.trinket.jade"}),
		_catalog([_ring(), ring2]))
	assert_not_null(out)
	var statuses: Array = (out as Dictionary)["statuses"]
	assert_eq(_count_status(statuses, STATUS_X), 1, "两件授予同 id → 合并成一条")
	assert_eq(_first_status(statuses, STATUS_X)["stacks"], 2, "1+1=2")


func test_grant_status_merge_duration_permanent_wins() -> void:
	# 模板带有限时长（duration 3）+ 装备授予永久 → longer-wins → 永久（-1）。
	var character := _character({}, [_status(STATUS_X, 1, 3, "")])
	var out: Variant = LtBuildAssembler.augment(character, _inv({"accessory": RING_ID}), _catalog([_ring()]))
	assert_not_null(out)
	assert_eq(_first_status((out as Dictionary)["statuses"], STATUS_X)["duration"], -1,
		"永久(-1) 胜有限(3) → 永不缩短既有 buff")


## 集成：喂真 BattleAssembler._status_maps（combat 私有静态，测试可调）验合并后无重复 id → 不触 :170 fail-loud。
func test_augmented_statuses_feed_battle_assembler_no_dup_abort() -> void:
	var character := _character({}, [_status(STATUS_X, 1, -1, "")])
	var out: Dictionary = LtBuildAssembler.augment(character, _inv({"accessory": RING_ID}), _catalog([_ring()]))
	var maps: Dictionary = BattleAssembler._status_maps(out)
	assert_eq((maps["ids"] as Array).count(STATUS_X), 1, "_status_maps 只见一份 status.X（无重复 id 触发的 abort）")
	assert_eq(int(maps["stacks"][STATUS_X]), 2, "起手 stacks = 合并后的 2")
	assert_eq(int(maps["durations"][STATUS_X]), -1, "起手 duration = 永久")


# ---------- ④ raw dict round-trip against 真 StatusEffect（P5，产品不 import） ----------

func test_status_dicts_roundtrip_against_real_status_effect() -> void:
	# 模板一条 + 装备授予一条不同 id + 装备与模板 merge 一条 → 覆盖 append/merge 两路产物。
	var character := _character({}, [_status(STATUS_X, 1, -1, "mindlaw.foo"), _status("status.template_only", 2, 5, "npc.a")])
	var out: Dictionary = LtBuildAssembler.augment(character, _inv({"accessory": RING_ID}), _catalog([_ring()]))
	for entry in (out["statuses"] as Array):
		var eff := StatusEffect.from_dict(entry)
		assert_not_null(eff, "augment 造的 status dict 须被真 StatusEffect.from_dict 无损吃下：%s" % [entry])
		assert_eq(eff.to_dict(), entry, "round-trip 稳定（dict 形状逐字段对齐 canonical）：%s" % [entry])


# ---------- ⑤ 每战投影（无累积回写副作用） ----------

func test_per_battle_projection_idempotent() -> void:
	var character := _character({}, [_status(STATUS_X, 1, -1, "")])
	var inventory := _inv({"main_hand": WEAPON_ID, "accessory": RING_ID})
	var items := _catalog([_weapon(), _ring()])
	var first: Dictionary = LtBuildAssembler.augment(character, inventory, items)
	var second: Dictionary = LtBuildAssembler.augment(character, inventory, items)
	assert_eq(first, second, "同 character 连续 augment 结果一致（每战投影，无累积回写）")
	# 且两次都不改入参 → stacks 不会 1→2→3。
	assert_eq(_first_status(first["statuses"], STATUS_X)["stacks"], 2, "第一次 merge = 2")
	assert_eq(_first_status(second["statuses"], STATUS_X)["stacks"], 2, "第二次仍 = 2（非 3，无回写累积）")


# ---------- ⑥ 空装备 → 深拷贝原样 ----------

func test_empty_equipment_returns_deep_copy() -> void:
	var character := _character({}, [_status(STATUS_X)])
	var out: Dictionary = LtBuildAssembler.augment(character, _inv(), _catalog([]))
	assert_eq(out, character, "全空槽 → 返回等值副本")
	assert_false(is_same(out, character), "是深拷贝非原引用")
	assert_false(is_same(out["stats"], character["stats"]), "stats 亦独立引用")
	assert_false(is_same(out["statuses"], character["statuses"]), "statuses 亦独立引用")
	(out["stats"] as Dictionary)["attack"] = 777
	assert_eq(character["stats"]["attack"], 10, "改副本不影响入参")


# ---------- ⑦ 通道纪律 P4：纯 grant_status 物品不动 stats ----------

func test_status_only_item_does_not_touch_stats() -> void:
	var out: Dictionary = LtBuildAssembler.augment(
		_character(), _inv({"accessory": RING_ID}), _catalog([_ring()]))
	assert_eq(out["stats"], _character()["stats"], "纯词条物品（无 stat_mods）→ stats 逐维不变（P4：两通道分离）")


# ---------- ⑧ fail-loud ----------

func test_fail_loud_equipped_item_not_in_catalog() -> void:
	assert_null(LtBuildAssembler.augment(_character(), _inv({"main_hand": "item.weapon.ghost"}), _catalog([])),
		"equipped 引用不存在的 item → null")
	assert_push_error("不在 items 目录")


func test_fail_loud_character_missing_stats() -> void:
	var bad := _character()
	bad.erase("stats")
	assert_null(LtBuildAssembler.augment(bad, _inv(), {}))
	assert_push_error("character.stats 缺失或非 Dictionary")


func test_fail_loud_character_missing_statuses() -> void:
	var bad := _character()
	bad.erase("statuses")
	assert_null(LtBuildAssembler.augment(bad, _inv(), {}))
	assert_push_error("character.statuses 缺失或非数组")


func test_fail_loud_invalid_inventory() -> void:
	# equipped 缺槽 → is_valid 不过。
	var bad_inv: Dictionary = {"owned": {}, "equipped": {"main_hand": ""}, "learned_skills": []}
	assert_null(LtBuildAssembler.augment(_character(), bad_inv, {}))
	assert_push_error("inventory 形状非法")


func test_is_refcounted_not_node() -> void:
	assert_true(LtBuildAssembler.new() is RefCounted)


# ---------- helpers ----------

func _count_status(statuses: Array, status_id: String) -> int:
	var n := 0
	for e in statuses:
		if String((e as Dictionary).get("status_id", "")) == status_id:
			n += 1
	return n


func _first_status(statuses: Array, status_id: String) -> Dictionary:
	for e in statuses:
		if String((e as Dictionary).get("status_id", "")) == status_id:
			return e
	return {}
