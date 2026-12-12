class_name LtLootLedger
extends RefCounted
## 掉落/装备/参悟/服用结算（loot_lab L4 + D-4a）。五 endpoint（`grant`/`equip`/`unequip`/`learn`/`consume`）
## 读 canonical GameState 树 + 一条 LootReport / 一份 LtItemDef，产出「这次掉落/装备/参悟如何改状态」的
## `Array[WorldDelta]`，**不 mutate、不依赖 Node/场景树、零 RNG**（ADR-0002 #1 #2 #4 / CLAUDE.md #1 #3）。施加
## 交给调用方经 core `Reducer.apply`——同 ClCrimeLedger.commit / WorldTick.day_tick 的「求值层不落账、结算层
## 落账」纪律。设计权威 = loot_lab/CONTRACT.md 「LtLootLedger（掉落/装备结算）」条目 + 「GameState 落点」段。
##
## 定位：支柱三「Loot/Buildcraft」↔ GameState 的接点——首个写入 `inventory` 子树者（grant 抬 owned 计数 /
## equip·unequip 改 equipped 固定槽 / learn 追加 learned_skills 台账）。对标 crime ClCrimeLedger / world
## WorldTick。**L4 首版零 RNG**（全确定性算术；唯一 RNG 消费点在 L5 LtLootSystem.roll 掷骰，本棒不碰）。
##
## **fail-loud 三值（同 crime CONTRACT / WorldGrid·WorldTick 装配期纪律）**：
##   · **null** = 坏形状 / 非法参数 / 引用前置不满足（state.inventory 缺失·非 Dictionary·is_valid 不过 /
##     report 非 dict·items 非数组·元素非串 / item_def 为 null / slot 非法 / **持有数 < 1**（equip·learn·
##     consume）/ item_type 不匹配（equip 非可装备类 · learn 非 manual · consume 非 consumable）/
##     item.equip_slot ≠ 目标 slot / manual 无 learn_skill_id）—— + push_error。
##   · **[]** = 合法退化（空掉落 report / 该槽已装同物 / 该槽已空 / 已习得同功法 / **服用无效果的消耗品**
##     ——不产 delta = 不白烧掉玩家的东西，见 `consume`）。
##   · **非空 Array[WorldDelta]** = 正常。
##
## **纪律要点（对抗验证修订，见 CONTRACT/STATUS）**：
##   · grant 用 `op:"add"` 累加不用 set：LootReport.items 可含重复 item（roll_count>1 命中同 entry /
##     guaranteed 与 roll 重叠）——按 distinct item_id **聚合出现次数**，每 distinct 恰一条 delta（+N）。逐 item
##     各发 `set=旧值+1` 会因「deltas 都基于同一 state 快照算」净 +1 而非 +N（undercount，对抗验证 1a）。
##     **首件（owned 无该键、叶子不存在）**：`op:add` 要求叶子先存在（reducer.gd:74）会失败 → 改发 `op:set`
##     value=cur+N=N 建叶子。
##   · equipped 固定槽预播空串：equip=`op:set` 槽→id、unequip=`op:set` 槽→""（腾空 = set 空串，规避 Reducer
##     无删键 op，对抗验证 1b）。**不建/删键**。
##   · learn=`op:append` learned_skills（去重守卫；前提 new_empty 已播 learned_skills:[]——append 要叶子已存在
##     为数组，reducer.gd:88）。**v1 惰性台账**（不进战斗，递延 L11）。
##   · **consume=`op:add` −1（D-4a）**，对称于 grant 的 `op:add` +N。两条纪律：
##     ① **下界守卫**：`owned[id] < 1` → fail-loud（不持有就服用 = 坏调用，绝不能产出负计数；负计数会让
##        `LtInventory.is_valid` 不过 → 之后每一次 ledger 调用全部 fail-loud，一次坏调用毒死整个背包。
##        **实测**：删掉该守卫后 owned 变 −1、is_valid 变 false，见本棒变异钉 ①）。
##     ② **用掉最后一个 → 计数留 0，不是删键**（Reducer 无删键 op，同 unequip 用空串腾空槽的 1b 纪律）。
##        `LtInventory.is_valid` 的 owned 值下界已为此从 1 放宽到 0（见该类「owned 归零策略」）。
##        推论：**「持有」的判据是 `count >= 1` 而不是 `has(key)`**——0 计数键是墓碑，本类 equip/learn/consume
##        三处的 owned 校验都按此收紧（否则用光的药还能拿去装备/参悟）。
##   · **层次纪律（D-4a，硬约束 ⑤）**：`consume` **只产「消耗掉一个」那条 delta，不产回血 delta**。
##     回血的落点是 `player.stats.hp`，那是 **skeleton 的字段**——loot_lab 认识它就等于跨 lab 依赖对方的
##     状态形状。且「回多少要夹到 `player.hp_max`」只有 skeleton 知道（本 lab 连 hp 上限存在都不该知道）。
##     故分工是：**本类产消耗 delta + `LtItemDef.consume_effects` 承载效果数据，消费方读它自己补回血 delta**
##     （skeleton 手上本来就有 item def 目录 `_item_defs`，同它读 `equip_slot` 决定装哪个槽的既有分工）。
##     这样 `consume` 的返回类型与三值语义一个字都不用变，且 loot_lab→skeleton 仍是零 import。
##   · `target_path` 含点 ID（item.* / slot）一律 `WorldDelta.join_segments` 包裹，勿手拼。
## **确定性**：同 state + 同 report/item_def → 同 delta 序列（grant 按 distinct item_id 字母序输出、无 RNG）。

const SOURCE_SYSTEM: String = "loot_ledger"


## 掉落进背包：把一份 LootReport 的 items 聚合成 owned 计数抬升 delta 序列（Array[WorldDelta]）或 null
## （fail-loud）/ [] （空 report 合法退化）。**不 mutate 入参 state**。
## report 形状 = LootReport `{items:[item.*...], from_table:loot.*}`（L5 产；items 可含重复 item）。
static func grant(state: Dictionary, report: Variant) -> Variant:
	var inventory: Variant = _inventory_or_null(state)
	if inventory == null:
		return null  # _inventory_or_null 已 push_error

	if typeof(report) != TYPE_DICTIONARY:
		push_error("LtLootLedger.grant: report 必须是 Dictionary（LootReport），得到 %s" % [report])
		return null
	var report_d: Dictionary = report

	var items_v: Variant = report_d.get("items", null)
	if typeof(items_v) != TYPE_ARRAY:
		push_error("LtLootLedger.grant: report.items 必须是数组，得到 %s" % [items_v])
		return null
	var items: Array = items_v

	# 按 distinct item_id 聚合出现次数（不是逐 item 发 delta——重复同款须 +N 而非 last-wins 净 +1）。
	var counts: Dictionary = {}
	for e in items:
		if typeof(e) != TYPE_STRING or (e as String).is_empty():
			push_error("LtLootLedger.grant: report.items 元素必须是非空字符串（item.*），得到 %s" % [e])
			return null
		counts[e] = int(counts.get(e, 0)) + 1

	if counts.is_empty():
		return []  # 空掉落 report（items 空）= 合法退化

	var owned: Dictionary = (inventory as Dictionary)["owned"]
	# distinct item_id 字母序 → 确定性 delta 序列（同 owned canonical 字母序）。
	var ids: Array = counts.keys()
	ids.sort()

	var deltas: Array = []
	for x in ids:
		var n: int = counts[x]                       # n >= 1（counts 至少一次出现）
		var cur: int = int(owned.get(x, 0))          # 已持有计数（缺键 = 0）
		# int64 溢出守卫（fail-loud）：owned[x]=INT64_MAX 再 grant → cur+N 溢出为 INT64_MIN，Reducer add 后
		# is_valid(result) 会 false（合法前态→非法后态）。算 cur+n 前检测、不产会溢出的 delta。正常游戏不可达，
		# 但守约束边界。**这也订正「item 计数无上界担忧 add 安全」在 int64 边界不成立的旧注释。**
		if cur > 9223372036854775807 - n:
			push_error("LtLootLedger.grant: owned['%s'] 计数 %d + %d 将溢出 int64（fail-loud，不产会溢出的 delta）" % [x, cur, n])
			return null
		var path: String = WorldDelta.join_segments(["inventory", "owned", x])
		if owned.has(x):
			# 叶子已存在为 int（is_valid 保证 owned 值 TYPE_INT≥0）→ op:add 相对累加 +N。
			# **0 计数的墓碑键（consume 用光后）走的正是这一支**：add 会把它抬回 N，语义正确。
			deltas.append(_delta(path, "add", n, "loot_grant"))
		else:
			# 首次掉落：owned 无该键、叶子不存在 → op:add 会失败（reducer 要叶子先存在），改 set 建叶子 = cur(0)+N。
			deltas.append(_delta(path, "set", cur + n, "loot_grant_new"))

	return _finalize(deltas)


## 装备到固定槽：校验 item 可装备且槽匹配 → `inventory.equipped./slot/` op:set = item_def.id（固定槽覆写非
## 建键）。返回 Array[WorldDelta] / null（fail-loud）/ [] （该槽已装同物幂等退化）。
## **签名选择**：传 `LtItemDef` 非 item_id（CONTRACT 已同步此签名），因校验「equip_slot 匹配 slot」+「item_type
## 可装备」**必须有 item 定义**（读 id/equip_slot/item_type）——立项授权的选择。
static func equip(state: Dictionary, item_def: LtItemDef, slot: String) -> Variant:
	var inventory: Variant = _inventory_or_null(state)
	if inventory == null:
		return null
	if item_def == null:
		push_error("LtLootLedger.equip: item_def 不得为 null")
		return null

	# slot ∈ EQUIP_SLOTS（固定槽集）。
	if not LtInventory.EQUIP_SLOTS.has(slot):
		push_error("LtLootLedger.equip: slot '%s' 非法（允许：%s）" % [slot, ", ".join(LtInventory.EQUIP_SLOTS)])
		return null

	var owned: Dictionary = (inventory as Dictionary)["owned"]
	# item 须已持有（引用前置）。**判 count>=1 而非 has(key)**：D-4a 起 owned 可留 0 计数的墓碑键
	# （consume 用光最后一个，Reducer 无删键 op），墓碑不是持有——否则用光的东西还能拿去装备。
	if int(owned.get(item_def.id, 0)) < 1:
		push_error("LtLootLedger.equip: item '%s' 不在 owned（持有数 %d < 1，未持有不得装备）" % [item_def.id, int(owned.get(item_def.id, 0))])
		return null

	# item 须可装备品类（consumable/manual 不可装）。
	if not LtItemDef.EQUIPPABLE_TYPES.has(item_def.item_type):
		push_error("LtLootLedger.equip: item '%s' 品类 '%s' 不可装备（须 ∈ %s）" % [item_def.id, item_def.item_type, ", ".join(LtItemDef.EQUIPPABLE_TYPES)])
		return null

	# item 的 equip_slot 须与目标 slot 匹配。
	if item_def.equip_slot != slot:
		push_error("LtLootLedger.equip: item '%s' 的 equip_slot '%s' ≠ 目标 slot '%s'（槽不匹配）" % [item_def.id, item_def.equip_slot, slot])
		return null

	# 合法退化：该槽已装同一 item → [] 幂等（is_valid 保证 equipped 含全槽且值为 String）。
	var equipped: Dictionary = (inventory as Dictionary)["equipped"]
	if String(equipped.get(slot, "")) == item_def.id:
		return []

	var path: String = WorldDelta.join_segments(["inventory", "equipped", slot])
	return _finalize([_delta(path, "set", item_def.id, "equip")])


## 腾空固定槽：`inventory.equipped./slot/` op:set = ""（腾空 = set 空串，规避 Reducer 无删键 op）。
## 返回 Array[WorldDelta] / null（slot 非法）/ [] （该槽已空幂等退化）。
static func unequip(state: Dictionary, slot: String) -> Variant:
	var inventory: Variant = _inventory_or_null(state)
	if inventory == null:
		return null
	if not LtInventory.EQUIP_SLOTS.has(slot):
		push_error("LtLootLedger.unequip: slot '%s' 非法（允许：%s）" % [slot, ", ".join(LtInventory.EQUIP_SLOTS)])
		return null

	# 合法退化：该槽已空（值 ""）→ [] 幂等。
	var equipped: Dictionary = (inventory as Dictionary)["equipped"]
	if String(equipped.get(slot, "")) == "":
		return []

	var path: String = WorldDelta.join_segments(["inventory", "equipped", slot])
	return _finalize([_delta(path, "set", "", "unequip")])


## 参悟秘籍功法：manual 类 → `inventory.learned_skills` op:append 其 learn_skill_id（v1 惰性台账）。
## 返回 Array[WorldDelta] / null（fail-loud）/ [] （已习得同功法退化）。
## **签名选择**：同 equip 传 `LtItemDef`（读 item_type/learn_skill_id/id）。**校验 owned**（学 = 从已持有秘籍
## 参悟，CONTRACT fail-loud 三值段明列「item 不在 owned（equip/learn）」+ SPEC「秘籍 = manual item」）——见报告。
static func learn(state: Dictionary, item_def: LtItemDef) -> Variant:
	var inventory: Variant = _inventory_or_null(state)
	if inventory == null:
		return null
	if item_def == null:
		push_error("LtLootLedger.learn: item_def 不得为 null")
		return null

	# 须 manual 品类。
	if item_def.item_type != LtItemDef.MANUAL_TYPE:
		push_error("LtLootLedger.learn: item '%s' 品类 '%s' 非 manual（不可参悟）" % [item_def.id, item_def.item_type])
		return null

	# manual 须携 learn_skill_id（manual 无 learn_skill_id 是坏内容）。
	if item_def.learn_skill_id.is_empty():
		push_error("LtLootLedger.learn: manual '%s' 无 learn_skill_id（坏内容，无可参悟功法）" % [item_def.id])
		return null

	# item 须已持有（引用前置：学 = 从已持有秘籍参悟；CONTRACT fail-loud 三值段明列 equip/learn 均校验 owned）。
	# **判 count>=1 而非 has(key)**（D-4a 起有 0 计数墓碑键，同 equip 的理由）。
	var owned: Dictionary = (inventory as Dictionary)["owned"]
	if int(owned.get(item_def.id, 0)) < 1:
		push_error("LtLootLedger.learn: 秘籍 '%s' 不在 owned（持有数 %d < 1，未持有不得参悟）" % [item_def.id, int(owned.get(item_def.id, 0))])
		return null

	# 合法退化：已习得该功法 → [] 幂等（去重守卫；is_valid 保证 learned_skills 去重 String 数组）。
	var learned: Array = (inventory as Dictionary)["learned_skills"]
	if learned.has(item_def.learn_skill_id):
		return []

	var path: String = WorldDelta.join_segments(["inventory", "learned_skills"])
	return _finalize([_delta(path, "append", item_def.learn_skill_id, "learn_skill")])


## 服用消耗品（**D-4a**：「有代价的恢复通道」的结算侧）：校验 item 是 consumable 且**真持有**（count ≥ 1）
## → `inventory.owned./item.X/` `op:"add"` **−1**（对称于 grant 的 `op:add` +N）。
## 返回 Array[WorldDelta] / null（fail-loud）/ [] （该消耗品无 consume_effects 的合法退化）。
##
## **本函数只产「消耗掉一个」，不产回血 delta**（层次纪律，硬约束 ⑤ —— 见类注释）：回血落在
## `player.stats.hp`（skeleton 的字段）、且要夹到 `player.hp_max`（只有 skeleton 知道的上限）。
## 分工 = 本类产消耗 delta + `LtItemDef.consume_effects` 承载效果数据，**消费方读它自己补回血 delta**，
## 两条 delta 由消费方**同一批** `Reducer.apply`（原子：扣了药必回血、回了血必扣药）。
##
## **两个坑（本 lab STATUS 预先写下的）**：
##   ① **下界守卫**：`owned[id] < 1` → fail-loud。绝不能产出负计数——负计数使 `LtInventory.is_valid`
##      不过，之后每一次 ledger 调用（含 grant）都会在 `_inventory_or_null` 处 fail-loud，一次坏调用
##      毒死整个背包。**0 计数键在这里等价于「没有」**（墓碑不是持有）。
##   ② **用掉最后一个 → 计数变 0，不是删键**：Reducer 无删键 op（同 unequip 用空串腾空槽的 1b 纪律）。
##      `op:add −1` 天然做到这点（叶子已存在为 int，见 reducer.gd:74 的「add 要叶子先存在」前提，
##      而 count ≥ 1 的守卫恰好保证了叶子存在）。
##
## **签名选择**：同 equip/learn 传 `LtItemDef` 非 item_id——校验须读 `item_type`，且调用方要读
## `consume_effects` 补回血 delta，本来就得握着 def。
static func consume(state: Dictionary, item_def: LtItemDef) -> Variant:
	var inventory: Variant = _inventory_or_null(state)
	if inventory == null:
		return null
	if item_def == null:
		push_error("LtLootLedger.consume: item_def 不得为 null")
		return null

	# 须 consumable 品类（装备/秘籍不可服用）。
	if item_def.item_type != LtItemDef.CONSUMABLE_TYPE:
		push_error("LtLootLedger.consume: item '%s' 品类 '%s' 非 %s（不可服用）" % [item_def.id, item_def.item_type, LtItemDef.CONSUMABLE_TYPE])
		return null

	# **下界守卫（坑 ①）**：持有数须 ≥ 1。缺键 = 0、墓碑键 = 0，两者都是「没有」。
	var owned: Dictionary = (inventory as Dictionary)["owned"]
	var cur: int = int(owned.get(item_def.id, 0))
	if cur < 1:
		push_error("LtLootLedger.consume: item '%s' 不在 owned（持有数 %d < 1，未持有不得服用；不产会造出负计数的 delta）" % [item_def.id, cur])
		return null

	# 合法退化：无效果的消耗品（毒药粉那类 v1 无使用通道的纯库存 token）→ [] **不产 delta**。
	# 这条是刻意的：产 delta 会**白烧掉玩家的东西**（扣一个、什么也没发生）。消费方据此把「服用」
	# 按钮只开给有效果的消耗品（同它把已参悟的秘籍从 learnables 里剔干净的既有做法）。
	if item_def.consume_effects.is_empty():
		return []

	var path: String = WorldDelta.join_segments(["inventory", "owned", item_def.id])
	# op:add −1（对称于 grant 的 +N）。叶子必存在（cur ≥ 1 已保证），故不必像 grant 首件那样退回 op:set。
	# 用掉最后一个 → 计数落到 0 **保留键**（坑 ②：Reducer 无删键 op）。
	return _finalize([_delta(path, "add", -1, "consume")])


# ---------- 内部助手 ----------

## state.inventory 装配期 fail-loud 门（缺失 / 非 Dictionary / 坏形状）。返回 inventory Dictionary 或 null。
## 同 ClCrimeLedger 的 wanted 子树 is_valid 门（消费层管形状，读之前先过 strict shape gate）。
static func _inventory_or_null(state: Dictionary) -> Variant:
	if not state.has("inventory"):
		push_error("LtLootLedger: state.inventory 缺失（调用方须在 new_game 播下空 inventory 子树）")
		return null
	var inv_v: Variant = state["inventory"]
	if typeof(inv_v) != TYPE_DICTIONARY:
		push_error("LtLootLedger: state.inventory 必须是 Dictionary，得到 %s" % [inv_v])
		return null
	if not LtInventory.is_valid(inv_v):
		push_error("LtLootLedger: state.inventory 形状非法（见 LtInventory.is_valid：缺字段/owned 值非 int≥0/equipped 槽集非法/learned_skills 有重）")
		return null
	return inv_v


## 构造一条 WorldDelta（经 from_dict，含 source_system/reason 审计字段）。
static func _delta(target_path: String, op: String, value: Variant, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({
		"target_path": target_path,
		"op": op,
		"value": value,
		"source_system": SOURCE_SYSTEM,
		"reason": reason,
	})


## 整批 delta 构造后校验：join_segments 失败（非法 key）会返回 ""，from_dict 因空 target_path 返回 null——
## 任一 null 即整批放弃返回 null（同 ClCrimeLedger.commit 末尾整批校验）。
static func _finalize(deltas: Array) -> Variant:
	for d in deltas:
		if d == null:
			push_error("LtLootLedger: delta 构造失败（target_path 非法？）——放弃整批")
			return null
	return deltas
