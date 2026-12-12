extends GutTest
## LtLootLedger 五 endpoint 单测（loot_lab L4 + D-4a consume）。覆盖：
##   8) consume（D-4a）：add −1 / 用光留 0 计数**不删键**且 inventory 仍合法且仍可用 /
##      不持有·墓碑键 fail-loud（不产负计数）/ 非 consumable null / 无效果 [] 不烧东西 /
##      **绝不碰 player.\* 子树**（层次纪律，硬约束 ⑤）/ 确定性；
## 原有覆盖：
##   1) grant 聚合正确性（distinct 聚合 + add/set 选择）——**真 Reducer.apply 验最终 state**：
##      同款 3 件首次 → owned==3（非 1，建叶子 set）；已有 2 再掉 2 → owned==4（add +N）；混合各正确；
##   2) grant 空 report → []（合法退化）+ 坏形状（非 dict / items 非数组 / 元素非串）→ null；
##   3) equip：正常 set 固定槽 + owned/equip_slot/品类校验 fail-loud + 幂等 []；
##   4) unequip：set 空串腾空 + 已空 [] + slot 非法 null；
##   5) learn：append 台账 + 去重 [] + 非 manual/无 learn_skill_id/未持有 null；
##   6) fail-loud 三值（null 坏形状/引用不满足 · [] 退化 · 非空正常）+ 只产 delta 不 mutate + 确定性；
##   7) target_path 含点 item ID 经 join_segments 包裹（/item.weapon.iron_sword/）。

const WEAPON_ID := "item.weapon.iron_sword"
const ARMOR_ID := "item.armor.cloth_robe"
const MANUAL_ID := "item.manual.taiji_manual"
const SKILL_ID := "skill.taiji"
# D-4a：三件消耗品——小额恢复 / 大额恢复 / **无效果**（合法的纯库存 token）。
# 三个 hp 值刻意互不相同且都不是 0/1，故「读到默认值」与「读对了」在断言上不是同一个数。
const POTION_ID := "item.consumable.jinchuang_yao"
const HEAVY_POTION_ID := "item.consumable.huipo_dan"
const INERT_ID := "item.consumable.duyao_fen"


# ---------- fixtures ----------

func _state(owned: Dictionary = {}, equipped: Dictionary = {}, learned: Array = []) -> Dictionary:
	var inv: Dictionary = LtInventory.new_empty()
	for k in owned:
		(inv["owned"] as Dictionary)[k] = owned[k]
	for slot in equipped:
		(inv["equipped"] as Dictionary)[slot] = equipped[slot]
	inv["learned_skills"] = learned.duplicate()
	return {"inventory": inv}


func _weapon() -> LtItemDef:
	return LtItemDef.from_dict({"id": WEAPON_ID, "item_type": "weapon", "equip_slot": "main_hand"})


func _manual(learn_id: String = SKILL_ID) -> LtItemDef:
	var raw: Dictionary = {"id": MANUAL_ID, "item_type": "manual"}
	if not learn_id.is_empty():
		raw["learn_skill_id"] = learn_id
	return LtItemDef.from_dict(raw)


## D-4a 的三件消耗品从**真实内容文件**加载（不是合成 dict）：这样「金创药回 10 血」钉的是真内容，
## 合成 fixture 只能证明测试自洽、证明不了内容没漂。id 常量与文件里的 `id` 必须对上，否则 `_state`
## 播的键与 def 的 id 不匹配 → consume 立刻 fail-loud（这本身就是一道隐式的内容 drift 钉）。
const ITEMS_DIR := "res://labs/loot_lab/data/items/"


func _real_item(fname: String) -> LtItemDef:
	var it := LtItemDef.from_json_string(FileAccess.get_file_as_string(ITEMS_DIR + fname))
	assert_not_null(it, "前提：真实内容 %s 应加载成功" % fname)
	return it


func _potion() -> LtItemDef:
	return _real_item("jinchuang_yao.json")


func _heavy_potion() -> LtItemDef:
	return _real_item("huipo_dan.json")


func _inert() -> LtItemDef:
	return _real_item("duyao_fen.json")


func _report(items: Array) -> Dictionary:
	return {"items": items, "from_table": "loot.qinghe.market_common"}


func _find(deltas: Array, target_path: String) -> Variant:
	for d in deltas:
		if (d as WorldDelta).target_path == target_path:
			return d
	return null


# ---------- grant：聚合正确性（真 Reducer.apply 验最终 state） ----------

## ① 同 report 含 3 件同款 item（首次，owned 无键）→ 施加后 owned==3（非 1）+ 恰 1 条 set 建叶子。
func test_grant_three_same_first_time_creates_leaf_plus_n() -> void:
	var state := _state()  # 空 inventory
	var deltas: Variant = LtLootLedger.grant(state, _report([WEAPON_ID, WEAPON_ID, WEAPON_ID]))
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 1, "3 件同款 → distinct 聚合恰 1 条 delta（非逐 item 3 条）")
	var d: WorldDelta = _find(deltas, "inventory.owned./item.weapon.iron_sword/")
	assert_not_null(d, "含点 item ID 须 join_segments 包裹为 /item.weapon.iron_sword/")
	assert_eq(d.op, "set", "首次掉落（owned 无键、叶子不存在）用 set 建叶子（add 会因缺叶子失败）")
	assert_eq(d.value, 3, "cur(0) + N(3) = 3")
	# 真施加 Reducer.apply 验最终 state（不只验 delta 结构）。
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state, "set 建叶子 delta 应被真 Reducer 干净施加")
	assert_eq(new_state["inventory"]["owned"][WEAPON_ID], 3, "施加后 owned==3（非 1，undercount bug 根治）")
	assert_false((state["inventory"]["owned"] as Dictionary).has(WEAPON_ID), "grant 不 mutate 入参 state")


## ② 已有 owned[X]=2，report 再掉 2 件同款 → 施加后 owned==4 + 恰 1 条 add +2。
func test_grant_existing_plus_two_accumulates() -> void:
	var state := _state({WEAPON_ID: 2})
	var deltas: Variant = LtLootLedger.grant(state, _report([WEAPON_ID, WEAPON_ID]))
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 1)
	var d: WorldDelta = _find(deltas, "inventory.owned./item.weapon.iron_sword/")
	assert_eq(d.op, "add", "已有键（叶子为 int）→ add 相对累加")
	assert_eq(d.value, 2, "N=2（add 相对量，非绝对值）")
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	assert_eq(new_state["inventory"]["owned"][WEAPON_ID], 4, "2 + 2 = 4（add +N）")
	assert_eq(state["inventory"]["owned"][WEAPON_ID], 2, "原 state 不变")


## ③ 混合（新 item + 已有 item，各含重复）→ 各正确：add 已有 / set 新键。
func test_grant_mixed_new_and_existing() -> void:
	var state := _state({WEAPON_ID: 2})
	# WEAPON 再 +2，ARMOR 新 +2（乱序）。
	var deltas: Variant = LtLootLedger.grant(state, _report([WEAPON_ID, ARMOR_ID, ARMOR_ID, WEAPON_ID]))
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 2, "两 distinct item → 2 条 delta")
	var dw: WorldDelta = _find(deltas, "inventory.owned./item.weapon.iron_sword/")
	var da: WorldDelta = _find(deltas, "inventory.owned./item.armor.cloth_robe/")
	assert_eq(dw.op, "add"); assert_eq(dw.value, 2, "已有 weapon → add 2")
	assert_eq(da.op, "set"); assert_eq(da.value, 2, "新 armor → set 0+2")
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	assert_eq(new_state["inventory"]["owned"][WEAPON_ID], 4, "2 + 2")
	assert_eq(new_state["inventory"]["owned"][ARMOR_ID], 2, "0 + 2")


## distinct 聚合的确定性 delta 序列（字母序）：ARMOR 在 WEAPON 前。
func test_grant_deltas_sorted_by_item_id() -> void:
	var deltas: Array = LtLootLedger.grant(_state(), _report([WEAPON_ID, ARMOR_ID]))
	assert_eq((deltas[0] as WorldDelta).target_path, "inventory.owned./item.armor.cloth_robe/", "distinct 按字母序输出")
	assert_eq((deltas[1] as WorldDelta).target_path, "inventory.owned./item.weapon.iron_sword/")


func test_grant_empty_report_is_degenerate_empty() -> void:
	var out: Variant = LtLootLedger.grant(_state(), _report([]))
	assert_eq(out, [], "空掉落 report（items 空）→ [] 合法退化")


func test_grant_all_deltas_source_system_tagged() -> void:
	var deltas: Array = LtLootLedger.grant(_state({WEAPON_ID: 1}), _report([WEAPON_ID, ARMOR_ID]))
	for d in deltas:
		assert_eq((d as WorldDelta).source_system, LtLootLedger.SOURCE_SYSTEM)


func test_grant_does_not_mutate_state() -> void:
	var state := _state({WEAPON_ID: 2})
	var before: Dictionary = state.duplicate(true)
	assert_not_null(LtLootLedger.grant(state, _report([WEAPON_ID, ARMOR_ID, ARMOR_ID])))
	assert_eq(state, before, "grant 只产 delta，不得 mutate 入参 state（deep-copy 校验）")


## #5 变异钉：owned[X]=INT64_MAX 再 grant 1 件 → `op:add 1` 会在 Reducer 溢出成 INT64_MIN → is_valid(result)
## false（合法前态→非法后态）。grant 加溢出守卫在算 cur+n 前 fail-loud 返回 null，不产会溢出的 delta。
## 移除守卫 → 本 assert_null 转红（且施加后 owned 变负、is_valid 崩）。
func test_grant_overflow_guard_rejects() -> void:
	var int64_max: int = 9223372036854775807
	var state := _state({WEAPON_ID: int64_max})
	assert_true(LtInventory.is_valid(state["inventory"]), "前态合法（owned=INT64_MAX 是 TYPE_INT≥1）")
	assert_null(LtLootLedger.grant(state, _report([WEAPON_ID])), "cur+N 溢出 int64 → grant fail-loud 返回 null")
	assert_push_error("将溢出 int64")


## #2 变异钉：learn 用 op:append 尾插 learned_skills；若 inventory 归一化排序，则 append 产的合法态与
## from_dict/to_dict 归一化态 StateHash 分歧（破 replay/save）。插入序 canonical → 无分歧。
## 初态 learned=["skill.z"]，learn "skill.a"（字母序会排到 z 前）→ append 得 ["skill.z","skill.a"]。
## 恢复 _learned_array/_unique_learned 的 .sort() → StateHash 一致性断言转红。
func test_learn_preserves_canonical_hash_no_sort_divergence() -> void:
	var state := _state({MANUAL_ID: 1}, {}, ["skill.z"])
	var item := LtItemDef.from_dict({"id": MANUAL_ID, "item_type": "manual", "learn_skill_id": "skill.a"})
	var deltas: Variant = LtLootLedger.learn(state, item)
	assert_not_null(deltas)
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	var applied_inv: Dictionary = new_state["inventory"]
	assert_eq(applied_inv["learned_skills"], ["skill.z", "skill.a"], "append 尾插保留插入序（非字母序）")
	assert_true(LtInventory.is_valid(applied_inv), "施加后态合法")
	# 关键：施加后态经 from_dict/to_dict 归一化后 StateHash 不得变（无排序分歧）。
	var normalized: Dictionary = LtInventory.from_dict(applied_inv).to_dict()
	assert_eq(StateHash.of(applied_inv), StateHash.of(normalized),
		"learn 产的合法态归一化后 StateHash 不得变（插入序 canonical，破 replay 的分歧根治）")
	assert_ne(StateHash.of(applied_inv), "", "canonical state 的 StateHash 非空（无 fail-loud）")


func test_grant_deterministic() -> void:
	var d1: Array = LtLootLedger.grant(_state({WEAPON_ID: 1}), _report([WEAPON_ID, ARMOR_ID, ARMOR_ID]))
	var d2: Array = LtLootLedger.grant(_state({WEAPON_ID: 1}), _report([WEAPON_ID, ARMOR_ID, ARMOR_ID]))
	assert_eq(d1.size(), d2.size())
	for i in range(d1.size()):
		assert_eq((d1[i] as WorldDelta).to_dict(), (d2[i] as WorldDelta).to_dict(), "同输入 → 同 delta 序列（零 RNG）")


# ---------- grant：fail-loud ----------

func test_grant_missing_inventory_rejected() -> void:
	assert_null(LtLootLedger.grant({}, _report([WEAPON_ID])))
	assert_push_error("state.inventory 缺失")


func test_grant_non_dict_inventory_rejected() -> void:
	assert_null(LtLootLedger.grant({"inventory": []}, _report([WEAPON_ID])))
	assert_push_error("state.inventory 必须是 Dictionary")


func test_grant_bad_inventory_shape_rejected() -> void:
	var state := _state()
	# **负**计数，is_valid 拒（D-4a 起 0 是合法的墓碑键，故坏形状 fixture 换成 −1；
	# 用 0 会让这条断言被「功能正常」满足 = 假红/假绿都可能）。
	(state["inventory"] as Dictionary)["owned"] = {"item.weapon.x": -1}
	assert_null(LtLootLedger.grant(state, _report([WEAPON_ID])))
	assert_push_error("state.inventory 形状非法")


func test_grant_non_dict_report_rejected() -> void:
	assert_null(LtLootLedger.grant(_state(), ["not", "a", "dict"]))
	assert_push_error("report 必须是 Dictionary")


func test_grant_items_not_array_rejected() -> void:
	assert_null(LtLootLedger.grant(_state(), {"items": "nope", "from_table": "loot.x.y"}))
	assert_push_error("report.items 必须是数组")


func test_grant_item_element_not_string_rejected() -> void:
	assert_null(LtLootLedger.grant(_state(), _report([WEAPON_ID, 123])))
	assert_push_error("report.items 元素必须是非空字符串")


func test_grant_item_element_empty_string_rejected() -> void:
	assert_null(LtLootLedger.grant(_state(), _report([""])))
	assert_push_error("report.items 元素必须是非空字符串")


# ---------- equip ----------

func test_equip_normal_sets_slot() -> void:
	var state := _state({WEAPON_ID: 1})
	var deltas: Variant = LtLootLedger.equip(state, _weapon(), "main_hand")
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 1)
	var d: WorldDelta = (deltas as Array)[0]
	assert_eq(d.target_path, "inventory.equipped.main_hand")
	assert_eq(d.op, "set", "固定槽覆写用 set")
	assert_eq(d.value, WEAPON_ID)
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	assert_eq(new_state["inventory"]["equipped"]["main_hand"], WEAPON_ID, "施加后槽装上 item")
	assert_eq(state["inventory"]["equipped"]["main_hand"], "", "原 state 不变")


func test_equip_idempotent_same_item_degenerate() -> void:
	var state := _state({WEAPON_ID: 1}, {"main_hand": WEAPON_ID})
	assert_eq(LtLootLedger.equip(state, _weapon(), "main_hand"), [], "该槽已装同一 item → [] 幂等退化")


func test_equip_item_def_null_rejected() -> void:
	assert_null(LtLootLedger.equip(_state({WEAPON_ID: 1}), null, "main_hand"))
	assert_push_error("item_def 不得为 null")


func test_equip_invalid_slot_rejected() -> void:
	assert_null(LtLootLedger.equip(_state({WEAPON_ID: 1}), _weapon(), "helmet"))
	assert_push_error("slot 'helmet' 非法")


func test_equip_item_not_owned_rejected() -> void:
	assert_null(LtLootLedger.equip(_state(), _weapon(), "main_hand"))
	assert_push_error("不在 owned")


func test_equip_non_equippable_type_rejected() -> void:
	# consumable 不可装备。
	var consumable := LtItemDef.from_dict({"id": "item.consumable.pill", "item_type": "consumable"})
	var state := _state({"item.consumable.pill": 1})
	assert_null(LtLootLedger.equip(state, consumable, "main_hand"))
	assert_push_error("不可装备")


func test_equip_slot_mismatch_rejected() -> void:
	# weapon 的 equip_slot=main_hand，装到 off_hand → 槽不匹配。
	assert_null(LtLootLedger.equip(_state({WEAPON_ID: 1}), _weapon(), "off_hand"))
	assert_push_error("槽不匹配")


func test_equip_missing_inventory_rejected() -> void:
	assert_null(LtLootLedger.equip({}, _weapon(), "main_hand"))
	assert_push_error("state.inventory 缺失")


# ---------- unequip ----------

func test_unequip_normal_clears_slot() -> void:
	var state := _state({WEAPON_ID: 1}, {"main_hand": WEAPON_ID})
	var deltas: Variant = LtLootLedger.unequip(state, "main_hand")
	assert_not_null(deltas)
	var d: WorldDelta = (deltas as Array)[0]
	assert_eq(d.target_path, "inventory.equipped.main_hand")
	assert_eq(d.op, "set", "腾空 = set 空串（规避无删键 op）")
	assert_eq(d.value, "")
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	assert_eq(new_state["inventory"]["equipped"]["main_hand"], "", "施加后槽腾空")


func test_unequip_already_empty_degenerate() -> void:
	assert_eq(LtLootLedger.unequip(_state(), "main_hand"), [], "该槽已空（\"\"）→ [] 幂等退化")


func test_unequip_invalid_slot_rejected() -> void:
	assert_null(LtLootLedger.unequip(_state(), "helmet"))
	assert_push_error("slot 'helmet' 非法")


# ---------- learn ----------

func test_learn_normal_appends_skill() -> void:
	var state := _state({MANUAL_ID: 1})
	var deltas: Variant = LtLootLedger.learn(state, _manual())
	assert_not_null(deltas)
	var d: WorldDelta = (deltas as Array)[0]
	assert_eq(d.target_path, "inventory.learned_skills")
	assert_eq(d.op, "append", "参悟 = append learned_skills 台账")
	assert_eq(d.value, SKILL_ID)
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	assert_true((new_state["inventory"]["learned_skills"] as Array).has(SKILL_ID), "施加后功法进台账")
	assert_false((state["inventory"]["learned_skills"] as Array).has(SKILL_ID), "原 state 不变")


func test_learn_already_learned_degenerate() -> void:
	var state := _state({MANUAL_ID: 1}, {}, [SKILL_ID])
	assert_eq(LtLootLedger.learn(state, _manual()), [], "已习得 → [] 幂等退化（去重守卫）")


func test_learn_non_manual_rejected() -> void:
	# 用 weapon（非 manual）参悟。
	assert_null(LtLootLedger.learn(_state({WEAPON_ID: 1}), _weapon()))
	assert_push_error("非 manual")


func test_learn_manual_without_learn_skill_id_rejected() -> void:
	# manual 无 learn_skill_id（坏内容）。
	var state := _state({MANUAL_ID: 1})
	assert_null(LtLootLedger.learn(state, _manual("")))
	assert_push_error("无 learn_skill_id")


## L4 判断：learn 校验 owned（CONTRACT fail-loud 三值段明列「item 不在 owned（equip/learn）」+ SPEC「秘籍 =
## manual item，参悟从已持有秘籍」）。变异钉：去掉 learn 的 owned 门 → 本测试 assert_null 转红。
func test_learn_manual_not_owned_rejected() -> void:
	assert_null(LtLootLedger.learn(_state(), _manual()), "未持有秘籍不得参悟")
	assert_push_error("不在 owned")


func test_learn_item_def_null_rejected() -> void:
	assert_null(LtLootLedger.learn(_state(), null))
	assert_push_error("item_def 不得为 null")


func test_learn_missing_inventory_rejected() -> void:
	assert_null(LtLootLedger.learn({}, _manual()))
	assert_push_error("state.inventory 缺失")


# ---------- consume（D-4a：有代价的恢复通道的结算侧） ----------

## 正常服用：恰 1 条 `op:add −1`，施加后计数 3 → 2。**钉具体的数**（不是「变小了」）：
## 3 与 2 都不是 0/1 这种「功能坏掉时也可能出现」的值。
func test_consume_normal_decrements_by_one() -> void:
	var state := _state({POTION_ID: 3})
	var deltas: Variant = LtLootLedger.consume(state, _potion())
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 1, "服用恰 1 条 delta（消耗；回血归消费方，层次纪律）")
	var d: WorldDelta = _find(deltas, "inventory.owned./item.consumable.jinchuang_yao/")
	assert_not_null(d, "含点 item ID 须 join_segments 包裹")
	assert_eq(d.op, "add", "consume = op:add −1（对称于 grant 的 add +N）")
	assert_eq(d.value, -1, "相对量 −1，不是绝对值")
	assert_eq(d.reason, "consume")
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state, "consume delta 应被真 Reducer 干净施加")
	assert_eq(new_state["inventory"]["owned"][POTION_ID], 2, "3 − 1 = 2")
	assert_eq(state["inventory"]["owned"][POTION_ID], 3, "consume 不 mutate 入参 state")


## **变异钉 ②（坑 1 的另一半）**：用掉最后一个 → 计数变 **0 且键仍在**，**不是删键**
## （Reducer 无删键 op）。且归 0 后的 inventory **仍须过 `LtInventory.is_valid`**——不然
## 之后每一次 ledger 调用都会在 `_inventory_or_null` 处 fail-loud，一瓶药毒死整个背包。
## 把 consume 改成删键（或把 is_valid 的 owned 下界改回 1）→ 本条转红。
func test_consume_last_one_leaves_zero_count_not_a_deleted_key() -> void:
	var state := _state({POTION_ID: 1})
	var deltas: Variant = LtLootLedger.consume(state, _potion())
	assert_not_null(deltas)
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	var owned: Dictionary = new_state["inventory"]["owned"]
	assert_true(owned.has(POTION_ID), "用光最后一个**保留计数键**（Reducer 无删键 op，同 unequip 用空串腾空槽）")
	assert_eq(owned[POTION_ID], 0, "计数恰为 0（不是删键、不是 1、不是负数）")
	assert_true(LtInventory.is_valid(new_state["inventory"]), "0 计数的 inventory 仍须合法（否则背包被一瓶药毒死）")


## 归 0 之后**还能继续用**：grant 抬回来（走 add 支，因为叶子还在）、ledger 其他 endpoint 不 fail-loud。
## 这条是上一条的「后果验证」——只断言 is_valid 不够，真正要的是「之后的操作照常」。
func test_inventory_still_usable_after_count_hits_zero() -> void:
	var zeroed: Variant = Reducer.apply(_state({POTION_ID: 1}), LtLootLedger.consume(_state({POTION_ID: 1}), _potion()))
	assert_not_null(zeroed)
	var deltas: Variant = LtLootLedger.grant(zeroed, _report([POTION_ID, POTION_ID]))
	assert_not_null(deltas, "0 计数键之后 grant 仍须正常（不 fail-loud）")
	var d: WorldDelta = _find(deltas, "inventory.owned./item.consumable.jinchuang_yao/")
	assert_eq(d.op, "add", "墓碑键的叶子仍在 → 走 add 支（不是重新 set 建叶子）")
	var again: Variant = Reducer.apply(zeroed, deltas)
	assert_not_null(again)
	assert_eq(again["inventory"]["owned"][POTION_ID], 2, "0 + 2 = 2（墓碑键被抬回来，语义正确）")


## **变异钉 ①**：不持有就 consume → fail-loud。去掉下界守卫 → 本条转红，且 Reducer 会造出 **−1** 计数
## （负计数使 is_valid 不过 → 之后每一次 ledger 调用全 fail-loud）。这里同时钉住「守卫在，故 delta 根本
## 不存在」，而不只是「返回了 null」。
func test_consume_not_owned_is_fail_loud() -> void:
	assert_null(LtLootLedger.consume(_state(), _potion()), "缺键（从未持有）→ fail-loud")
	assert_push_error("不在 owned")


## 墓碑键（计数 0）**等价于没有**：`has(key)` 为真但持有数为 0，不得放行。
## 变异钉：把守卫写成 `owned.has(id)` → 本条转红（并造出 −1 计数）。
func test_consume_zero_count_tombstone_is_fail_loud() -> void:
	assert_null(LtLootLedger.consume(_state({POTION_ID: 0}), _potion()), "0 计数 = 墓碑不是持有")
	assert_push_error("不在 owned")


## 守卫真的挡住了负计数（不只是「返回 null」）：**用被测函数自己的输出**跑真 Reducer，
## 断言最终 state 的计数仍是 0 —— 若守卫被删，这条路径会产出 −1。
func test_consume_guard_prevents_negative_count_reaching_reducer() -> void:
	var state := _state({POTION_ID: 0})
	var deltas: Variant = LtLootLedger.consume(state, _potion())
	assert_push_error("不在 owned")
	assert_null(deltas, "守卫必须在产 delta **之前**拦下")
	assert_eq(state["inventory"]["owned"][POTION_ID], 0, "计数停在 0，永不为负")
	assert_true(LtInventory.is_valid(state["inventory"]), "负计数会让 is_valid 不过——这里必须仍合法")


## 非 consumable 不可服用（装备/秘籍）。
func test_consume_non_consumable_rejected() -> void:
	assert_null(LtLootLedger.consume(_state({WEAPON_ID: 1}), _weapon()))
	assert_push_error("不可服用")


## 无效果的消耗品（毒药粉那类 v1 无使用通道的纯库存 token）→ **[] 合法退化，不产 delta**。
## 关键：**不能白烧掉玩家的东西**。变异钉：让 consume 对无效果消耗品照样产 delta → 本条转红。
func test_consume_effectless_consumable_is_degenerate_empty() -> void:
	var state := _state({INERT_ID: 2})
	assert_eq(LtLootLedger.consume(state, _inert()), [], "无 consume_effects → [] 退化（不产 delta）")
	assert_eq(state["inventory"]["owned"][INERT_ID], 2, "退化路径一件都不该被烧掉")


func test_consume_item_def_null_rejected() -> void:
	assert_null(LtLootLedger.consume(_state({POTION_ID: 1}), null))
	assert_push_error("item_def 不得为 null")


func test_consume_missing_inventory_rejected() -> void:
	assert_null(LtLootLedger.consume({}, _potion()))
	assert_push_error("state.inventory 缺失")


## **层次纪律（硬约束 ⑤）的钉子**：consume **只**产 owned 那一条 delta，**绝不**碰 `player.*`。
## loot_lab 认识 `player.stats.hp` 就等于依赖 skeleton 的状态形状。变异钉：让 consume 顺手产一条
## `player.stats.hp` 的 delta → 本条转红。
func test_consume_never_touches_player_subtree() -> void:
	var state := _state({POTION_ID: 5})
	state["player"] = {"stats": {"hp": 40}, "hp_max": 120}
	var deltas: Variant = LtLootLedger.consume(state, _potion())
	assert_not_null(deltas)
	for d in (deltas as Array):
		assert_false((d as WorldDelta).target_path.begins_with("player"),
			"consume 不得产 player.* 的 delta（回血归消费方，loot_lab 不认识 player.stats.hp）")
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_eq(new_state["player"]["stats"]["hp"], 40, "施加后玩家 hp **一位未动**（本 lab 不回血）")


## 效果数据由 `LtItemDef.consume_effects` 承载、消费方自己读——这里钉住「本 lab 交给消费方的东西
## 是完整可用的」：两件恢复品的 hp 是**不同的具体数**（10 ≠ 30），避免「读到默认值 0 也能绿」。
func test_consume_effects_are_readable_by_the_caller() -> void:
	assert_eq(_potion().consume_effects, {"hp": 10}, "金创药 = 小额恢复（120 上限的 1/12，一嗑回不满）")
	assert_eq(_heavy_potion().consume_effects, {"hp": 30, "satiety": 40},
		"回魄丹 = 气血+温饱的有限补给，且只进掷骰池不进保底")
	assert_eq(_inert().consume_effects, {}, "毒药粉无恢复效果（合法的纯库存 token）")


## 确定性：同 state + 同 item → 逐位相同的 delta 序列（零 RNG）。
func test_consume_is_deterministic() -> void:
	var state := _state({POTION_ID: 4})
	var a: Array = LtLootLedger.consume(state, _potion())
	var b: Array = LtLootLedger.consume(state, _potion())
	assert_eq((a[0] as WorldDelta).to_dict(), (b[0] as WorldDelta).to_dict(), "同输入 → 同 delta（零 RNG）")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(LtLootLedger.new() is RefCounted)
