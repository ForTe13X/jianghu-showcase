extends GutTest
## loot_registry 三闭集 ↔ 代码常量 drift 门（loot_lab L2）。同 wanted_tier↔ClWantedState.TIERS 先例：
## 锁 loot_registry.json 的 item_type/equip_slot/rarity 三 section ↔ LtItemDef.ITEM_TYPES/EQUIP_SLOTS/RARITIES
## 逐位一致（含顺序 + 计数 7/5/4）。**这是防 registry 与 loader 常量漂移的关键**——registry 是 content linter
## R5 校验 item 内容枚举字段的机器权威，loader 常量是运行时单对象枚举校验的权威，二者必须同一闭集。
##
## 放独立文件（非并进 test_item_def.gd）的理由：loot_registry 是**跨 loader 共享**的 L2 交付物——本棒被
## check_content R5 消费校验 item 内容，L3 起还将被 LtInventory.EQUIP_SLOTS 锁定（equip_slot section）。给它
## 独立 drift 门 = 与「多消费者的共享词库」定位相符，且给 L3 的 LtInventory.EQUIP_SLOTS↔equip_slot 断言留了
## 自然落点，不把 test_item_def.gd 的 schema↔loader 门撑肿。test_item_def.gd 只保留 registry_fields 声明面。

const REGISTRY_PATH := "res://labs/loot_lab/data/registries/loot_registry.json"


func _section_ids(reg: Dictionary, section: String) -> Array:
	# 读顶层 <section> 数组的 [].id（同 check_content.load_registries 的 tuple-section 消费法）。
	var out: Array = []
	for r in reg[section]:
		out.append(String(r["id"]))
	return out


func _packed_to_array(p: PackedStringArray) -> Array:
	var out: Array = []
	for e in p:
		out.append(e)
	return out


func test_registry_matches_code() -> void:
	assert_true(FileAccess.file_exists(REGISTRY_PATH), "loot_registry 应存在：%s" % REGISTRY_PATH)
	var reg: Variant = JSON.parse_string(FileAccess.get_file_as_string(REGISTRY_PATH))
	assert_eq(typeof(reg), TYPE_DICTIONARY, "registry 应为 JSON 对象")

	# 三 section[].id ↔ LtItemDef 常量（逐项一致，含顺序）。
	assert_eq(_section_ids(reg, "item_type"), _packed_to_array(LtItemDef.ITEM_TYPES),
		"loot_registry.item_type[].id 必须与 LtItemDef.ITEM_TYPES 逐项一致（含顺序）")
	assert_eq(_section_ids(reg, "equip_slot"), _packed_to_array(LtItemDef.EQUIP_SLOTS),
		"loot_registry.equip_slot[].id 必须与 LtItemDef.EQUIP_SLOTS 逐项一致（含顺序）")
	# L3 第二消费者同锁：equip_slot section 还被 LtInventory.EQUIP_SLOTS（equipped 固定槽集）消费——
	# 同一 section、双 loader 常量逐位一致（防 equipped 固定槽集与 item.equip_slot 闭集漂移）。
	assert_eq(_section_ids(reg, "equip_slot"), _packed_to_array(LtInventory.EQUIP_SLOTS),
		"loot_registry.equip_slot[].id 必须与 LtInventory.EQUIP_SLOTS 逐项一致（含顺序）——L3 第二消费者")
	assert_eq(_section_ids(reg, "rarity"), _packed_to_array(LtItemDef.RARITIES),
		"loot_registry.rarity[].id 必须与 LtItemDef.RARITIES 逐项一致（含顺序）")


func test_equip_slots_agree_across_loaders() -> void:
	# L3 加锁（直连）：equip_slot 闭集有两个 loader 常量消费者——LtItemDef.EQUIP_SLOTS（定义可装备品类占
	# 哪个槽）与 LtInventory.EQUIP_SLOTS（定义 equipped 固定槽集）——须逐位一致（含顺序），否则 equipped
	# 槽集与 item.equip_slot 漂移（装备进不了对应槽）。registry↔各自的锁在 test_registry_matches_code，
	# 本条直连两常量兜住「registry 缺失时两 loader 仍不许分叉」。
	assert_eq(_packed_to_array(LtInventory.EQUIP_SLOTS), _packed_to_array(LtItemDef.EQUIP_SLOTS),
		"LtInventory.EQUIP_SLOTS 必须与 LtItemDef.EQUIP_SLOTS 逐位一致（含顺序）")


func test_closed_set_counts() -> void:
	# 计数钉死：7 品类 / 5 槽 / 4 品质档（防「六品类」误数复发——L1 已订正过全库误数）。
	var reg: Variant = JSON.parse_string(FileAccess.get_file_as_string(REGISTRY_PATH))
	assert_eq((reg["item_type"] as Array).size(), 7, "item_type 应为 7 品类闭集")
	assert_eq((reg["equip_slot"] as Array).size(), 5, "equip_slot 应为 5 槽闭集")
	assert_eq((reg["rarity"] as Array).size(), 4, "rarity 应为 4 档闭集")


func test_section_ids_unique_and_nonempty() -> void:
	# 每 section 内 id 非空且不重复（闭集卫生）。
	var reg: Variant = JSON.parse_string(FileAccess.get_file_as_string(REGISTRY_PATH))
	for section in ["item_type", "equip_slot", "rarity"]:
		var seen: Dictionary = {}
		for r in reg[section]:
			var rid: Variant = r.get("id", null)
			assert_true(typeof(rid) == TYPE_STRING and not (rid as String).is_empty(),
				"%s 项 id 应为非空字符串，得到 %s" % [section, rid])
			assert_false(seen.has(rid), "%s 内 id '%s' 重复" % [section, rid])
			seen[rid] = true
