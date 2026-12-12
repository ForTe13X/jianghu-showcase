class_name LtInventory
extends RefCounted
## 玩家持有聚合状态（loot_lab 产出类型，L3 状态形状棒）。纯数据 RefCounted + 归一化 loader + 严格守形
## + 空态构造，不依赖 Node/场景树、零 RNG（ADR-0002 #2/#4 / CLAUDE.md #3）。字段级设计权威 = loot_lab/
## CONTRACT.md 的 LtInventory 条目 + 「GameState 落点」段（决策 #3 顶层 `inventory` 子树）。
##
## 定位：砍价版支柱三「Loot/Buildcraft」的**玩家侧持有聚合**——活在 canonical GameState 树的**顶层
## `inventory` 子树**（与 current_day/player_tile/world/wanted/player 同级，随行者走遍江湖，非 tile 属性）。
## L1 LtItemDef 定义「一件物品是什么」，本类定义「玩家持有了什么/装备了什么/参悟了什么」。首个写入者 =
## L4 LtLootLedger（grant 抬 owned 计数 / equip·unequip 改 equipped 槽 / learn 追加 learned_skills），
## skeleton L9 在 new_game 播种 + 挂 GameState.STATE_KEYS/is_valid + reducer 接线——**本 L3 只定子树形状 +
## 空播种 + 守形门，不产 WorldDelta、不挂树**（挂树是 L9，ledger 结算是 L4）。
##
## **分工（同 skeleton SkeletonGameState.is_valid / crime ClWantedState.is_valid 的「消费层管形状、core 只管
## 完整性 hash」）**：core SaveManager 只保证「Dictionary + canonical（可 StateHash）」，不认识 inventory 的
## 字段；inventory 的**结构**由本类 is_valid 把关（strict shape gate），归一化由 from_dict 做（宽松回收
## whole-float）。二者分工同 ClWantedState（is_valid 严格 TYPE_INT / from_dict 经 CoreNum.coerce_int 回收）。
##
## **canonical 纪律（ADR-0002 #4，才能 StateHash + 存盘）**：全整数计数、String 键、无浮点。owned 键字母序、
## equipped 按 EQUIP_SLOTS 序、learned_skills 插入序去重（**不字母序**，append-only 台账见 _learned_array）。**固定槽集预播空串**是规避 Reducer 无删键 op 的关键
## （L4 unequip = op:set 槽→""，非删键；is_valid 允许槽值 ""；L6 augment 跳过空槽）。
##
## **owned 归零策略（D-4a 定案，从「≥1」放宽到「≥0」）**：`LtLootLedger.consume` 用掉最后一个时，
## Reducer **没有删键 op**（core 改动，不做）→ 只能把计数留成 **0**。故 `is_valid`/`_owned_map` 的值下界
## 从 1 放宽到 **0**（同 equipped 用空串腾空槽、而不是删键的那条既定纪律：**没有删键 op 的世界里，
## 「空」要有一个合法的表示**）。**不放宽会是静默死锁**：0 计数使 `LtInventory.is_valid` 不过 →
## `LtLootLedger._inventory_or_null` 对**之后每一次** grant/equip/learn/consume 都 fail-loud，
## 用掉最后一瓶药就把整个背包永久毒死。**语义纪律**：计数 0 = 「曾经有过、现在没有」（键是墓碑，
## 不是持有）——所以**读侧一律判 `count >= 1` 而不是 `has(key)`**（本 lab 的 ledger equip/learn/consume
## 已按此收紧；消费方[skeleton 的行囊/可装备/可参悟列表]同理，见 loot_lab STATUS）。
##
## **is_valid 不校验派生/引用存在性**（owned 键指向真 item、learned_skills 指向真 skill、equipped 值是否在
## owned 里、值的 equip_slot 是否匹配槽——全是写入者 L4/L9 + content linter 纪律，同 ClWantedState.is_valid
## 不校验 tier==tier_of(points)）。那会把 shape 门耦合进内容存在性 → 脆；引用正确性靠写入者 + linter 兜。
##
## **EQUIP_SLOTS 单一闭集，双 loader 常量同锁**：与 LtItemDef.EQUIP_SLOTS（定义可装备品类占哪个槽）逐位
## 一致，二者又与 loot_registry.json 的 equip_slot section 由 test_loot_registry.gd 的 drift 门锁死（防
## equipped 固定槽集与 item.equip_slot 闭集漂移）。**不 import 任何 combat/其他 lab class_name**（CLAUDE 硬纪律）。

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫 + is_valid 完整性）。
## **无 schema_version**：inventory 是 GameState 的**子树**（同 world/wanted 子树），版本轴归 GameState.schema_version
## 单一持有，子树不各自开版本（避免多版本轴混淆）。
const INVENTORY_KEYS: PackedStringArray = ["owned", "equipped", "learned_skills"]

## equipped 固定槽集（**与 LtItemDef.EQUIP_SLOTS 逐位一致**——drift 门锁 test_loot_registry.gd；这是 equipped
## 的键全集，new_empty 预播空串、is_valid 要求恰含全槽不多不少）。顺序 = to_dict canonical 槽序。
const EQUIP_SLOTS: PackedStringArray = ["main_hand", "off_hand", "armor", "accessory", "trinket"]

var owned: Dictionary = {}              # {item.*(非空 String) : int >= 0} 计数背包（canonical 字母序键；键不受 R5）
var equipped: Dictionary = {}           # 固定槽集：键 = EQUIP_SLOTS 全体，值 = item.*(String) 或空串 ""
var learned_skills: Array = []          # skill.* 已参悟功法台账（去重 + 插入序 canonical，不排序；v1 惰性台账不进战斗）


## 全新游戏的空 inventory 子树（L9 skeleton new_game 播种落点，同 skeleton 播 `wanted: ClWantedState.new_empty()`
## 的纪律——委托本 canonical 播种器，形状权威留在 loot_lab，skeleton 只把它挂进 GameState 顶层）。owned/
## learned_skills 空，equipped **预播 5 槽全空串**（固定槽集规避 Reducer 无删键 op）。返回 canonical dict
## （进 GameState 顶层 `inventory`）——同 ClWantedState.new_empty() 返回 dict，供 new_game 直接作字段值。
static func new_empty() -> Dictionary:
	return {
		"owned": {},
		"equipped": _empty_equipped(),
		"learned_skills": [],
	}


static func from_dict(raw: Dictionary) -> LtInventory:
	# 未知顶层键守卫：拼错的键若被静默忽略会退化为默认值（经典 bug），必须报错。
	for key in raw:
		if not INVENTORY_KEYS.has(key):
			push_error("LtInventory.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(INVENTORY_KEYS)])
			return null

	var inv := LtInventory.new()

	# owned：{非空 String 键 → int >= 1}，canonical 字母序，值经 coerce_int 回收 whole-float 计数。
	if raw.has("owned"):
		var o: Variant = _owned_map(raw["owned"])
		if o == null:
			return null
		inv.owned = o

	# equipped：固定槽集——present 时须恰含 EQUIP_SLOTS 全槽（缺槽/多余键 reject），值须 String（"" 或 item.*）。
	# absent 时预播 5 槽空串（optional-with-default 语义，默认 = 全空的固定槽集）。
	if raw.has("equipped"):
		var eq: Variant = _equipped_map(raw["equipped"])
		if eq == null:
			return null
		inv.equipped = eq
	else:
		inv.equipped = _empty_equipped()

	# learned_skills：String 数组，归一化 = 去重 + 保留插入序（**不排序**，重复非错、静默归一化，同 canonical 纪律）。
	if raw.has("learned_skills"):
		var ls: Variant = _learned_array(raw["learned_skills"])
		if ls == null:
			return null
		inv.learned_skills = ls

	return inv


## canonical 序列化：按 INVENTORY_KEYS 固定顺序输出全字段，供 round-trip / state_hash / new_game 消费。
## owned 键字母序、equipped 按 EQUIP_SLOTS 序补全槽、learned_skills 插入序去重（**不排序**，再规整一次，防
## 手工构造对象后未经 from_dict 的场景，同 ClWantedState.to_dict 的 _sorted_dict 防御）。
func to_dict() -> Dictionary:
	return {
		"owned": _sorted_owned(),
		"equipped": _canonical_equipped(),
		"learned_skills": _unique_learned(),
	}


static func from_json_string(text: String) -> LtInventory:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("LtInventory.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


# ---------- 形状校验（strict shape gate，同 SkeletonGameState.is_valid / ClWantedState.is_valid） ----------

## inventory 子树结构校验（core 完整性校验之上的 schema 层，消费层管形状）。要求已 canonical 的严格
## TYPE_INT（whole-float 回收是 from_dict 的活，不是本门的）。**空 inventory 合法**（new_empty 播种）。
## 拒绝面：非 dict / 未知键 / 缺字段 / owned 非 dict 或键非非空串或值非 TYPE_INT≥1 / equipped 非 dict 或
## 槽集非「恰含 EQUIP_SLOTS 全槽」或槽值非 String / learned_skills 非数组或元素非串或**有重**。
## **不校验引用存在性/派生一致性**（owned 键指真 item、learned_skills 指真 skill、equipped 值在 owned 里、
## 值 equip_slot 匹配槽——见类注释「is_valid 不校验」）。L9 skeleton 集成时由 SkeletonGameState.is_valid 传
## state["inventory"] 调用本函数（同 world.tiles/wanted 深校验分工）。
static func is_valid(inventory: Variant) -> bool:
	if typeof(inventory) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = inventory
	for k in d:
		if not INVENTORY_KEYS.has(k):
			return false
	for k in INVENTORY_KEYS:
		if not d.has(k):
			return false
	# owned：{非空 String 键 → strict TYPE_INT >= 0}（严格 TYPE_INT 不接受 float，同 canonical 校验）。
	# **下界 0 而非 1**（D-4a）：consume 用掉最后一个只能留 0 计数（Reducer 无删键 op），见类注释
	# 「owned 归零策略」。**负计数仍非法**——那是 consume 漏了下界守卫的唯一症状，本门是它的第二道闸。
	if typeof(d["owned"]) != TYPE_DICTIONARY:
		return false
	var owned_d: Dictionary = d["owned"]
	for ik in owned_d:
		if typeof(ik) != TYPE_STRING or (ik as String).is_empty():
			return false
		if typeof(owned_d[ik]) != TYPE_INT or int(owned_d[ik]) < 0:
			return false
	# equipped：恰含 EQUIP_SLOTS 全槽（不多不少）+ 值 ∈ {""} ∪ String（"" 是 String，故只需 TYPE_STRING）。
	# size == 全槽数 + 每槽 present → 由鸽笼保证无多余键（size>5 或缺槽均 fail）。
	if typeof(d["equipped"]) != TYPE_DICTIONARY:
		return false
	var eq: Dictionary = d["equipped"]
	if eq.size() != EQUIP_SLOTS.size():
		return false
	# 键须 String（非 StringName）：StringName 键 &"main_hand" 与 String hash 相等，故 has("main_hand")
	# 与 size==5 都满足，但 StateHash._encode_dict 要求 String 键会崩——须逐键校验类型（同 owned 循环）。
	for ekey in eq:
		if typeof(ekey) != TYPE_STRING:
			return false
	for slot in EQUIP_SLOTS:
		if not eq.has(slot):
			return false
		if typeof(eq[slot]) != TYPE_STRING:
			return false
	# learned_skills：String 数组 + 去重（有重即 invalid——canonical 要求已归一化，同 to_dict 输出）。
	if typeof(d["learned_skills"]) != TYPE_ARRAY:
		return false
	var seen: Dictionary = {}
	for e in (d["learned_skills"] as Array):
		if typeof(e) != TYPE_STRING:
			return false
		if seen.has(e):
			return false
		seen[e] = true
	return true


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

## owned 归一化：{非空 String 键 → int >= 0}，键按字母序（canonical），值经 coerce_int 回收 whole-float。
## 非 dict / 键非非空串 / 值非整数 / 值 < 0 → push_error 返回 null。
## **下界 0 而非 1**（D-4a）：0 计数是 consume 用掉最后一个后的合法形态（Reducer 无删键 op），
## 存档 round-trip 必须能把它读回来——下界留 1 会让「用光最后一瓶药再存盘」的档在读回时判损坏。
static func _owned_map(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("LtInventory.from_dict: 'owned' 必须是 Dictionary")
		return null
	var src: Dictionary = value
	var keys: Array = src.keys()
	keys.sort()
	var out: Dictionary = {}
	for k in keys:
		if typeof(k) != TYPE_STRING or (k as String).is_empty():
			push_error("LtInventory.from_dict: 'owned' 键必须是非空字符串，得到 %s" % [k])
			return null
		var v: Variant = CoreNum.coerce_int(src[k])
		if v == null:
			push_error("LtInventory.from_dict: 'owned.%s' 必须是整数（计数背包），得到 %s" % [k, src[k]])
			return null
		if (v as int) < 0:
			push_error("LtInventory.from_dict: 'owned.%s' 必须 >= 0（计数背包；0 = 用光了的墓碑键，负数一律非法），得到 %d" % [k, v])
			return null
		out[k] = v
	return out


## equipped 归一化：恰含 EQUIP_SLOTS 全槽（缺槽/多余键 reject），值须 String（"" 或 item.*），按 EQUIP_SLOTS
## 序输出（canonical）。非 dict / 未知槽 / 缺槽 / 值非串 → push_error 返回 null。
static func _equipped_map(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("LtInventory.from_dict: 'equipped' 必须是 Dictionary")
		return null
	var src: Dictionary = value
	# 多余键守卫：键必须 ∈ EQUIP_SLOTS（固定槽集，禁自造槽）。
	for k in src:
		if not EQUIP_SLOTS.has(k):
			push_error("LtInventory.from_dict: 'equipped' 未知槽 '%s'（固定槽集，允许：%s）" % [k, ", ".join(EQUIP_SLOTS)])
			return null
	# 缺槽守卫 + 值校验 + canonical（按 EQUIP_SLOTS 序插入）。
	var out: Dictionary = {}
	for slot in EQUIP_SLOTS:
		if not src.has(slot):
			push_error("LtInventory.from_dict: 'equipped' 缺槽 '%s'（固定槽集须含全部：%s）" % [slot, ", ".join(EQUIP_SLOTS)])
			return null
		var item: Variant = src[slot]
		if typeof(item) != TYPE_STRING:
			push_error("LtInventory.from_dict: 'equipped.%s' 必须是字符串（item.* 或空串），得到 %s" % [slot, item])
			return null
		out[slot] = item
	return out


## learned_skills 归一化：数组、元素均 String，去重（保留插入序，**不排序**）。非数组 / 元素非串 → push_error
## 返回 null（重复非错，静默归一化去重——同 canonical 纪律；是否指向真 skill 归写入者 + linter）。
## **插入序 canonical**（不字母序）：learned_skills 是 append-only 台账，ledger.learn 用 op:append 尾插；
## 若此处排序，则 append 产的合法态与 from_dict/to_dict 归一化态 StateHash 分歧（破 replay/save）。
## seen.keys() 本身即插入序去重（GDScript Dictionary 保插入序），与 reducer append（无排序尾插）自洽。
static func _learned_array(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("LtInventory.from_dict: 'learned_skills' 必须是数组")
		return null
	var seen: Dictionary = {}
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("LtInventory.from_dict: 'learned_skills' 元素必须是字符串，得到 %s" % [e])
			return null
		seen[e] = true
	return seen.keys()


## 全空的固定槽集（EQUIP_SLOTS 序，值全空串）——new_empty 预播 + from_dict equipped 缺省默认共用。
static func _empty_equipped() -> Dictionary:
	var out: Dictionary = {}
	for slot in EQUIP_SLOTS:
		out[slot] = ""
	return out


# ---------- to_dict canonical 助手（防手工构造对象后未经 from_dict 的场景） ----------

func _sorted_owned() -> Dictionary:
	var keys: Array = owned.keys()
	keys.sort()
	var out: Dictionary = {}
	for k in keys:
		out[k] = owned[k]
	return out


func _canonical_equipped() -> Dictionary:
	# 按 EQUIP_SLOTS 序输出；缺槽补空串（防手工构造对象未填全槽）。
	var out: Dictionary = {}
	for slot in EQUIP_SLOTS:
		out[slot] = equipped.get(slot, "")
	return out


## 去重保留插入序（**不排序**，见 _learned_array：learned_skills 是 append-only 台账，插入序 canonical，
## 排序会与 ledger.learn 的 op:append 尾插产生 StateHash 分歧）。
func _unique_learned() -> Array:
	var seen: Dictionary = {}
	for e in learned_skills:
		seen[e] = true
	return seen.keys()
