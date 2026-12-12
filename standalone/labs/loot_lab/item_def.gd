class_name LtItemDef
extends RefCounted
## 一件物品/装备的目录条目（loot_lab 产出类型，L1 首棒）。纯数据 RefCounted + 归一化 loader，不依赖
## Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段级设计权威 = loot_lab/CONTRACT.md 的 LtItemDef 条目。
##
## 定位：砍价版支柱三「Loot/Buildcraft」的第一个数据原子——统一物品条目，七品类经 item_type 字段区分
## （非独立七类型）。装备的「影响力」v1 经两条既有 combat 通道下沉（L6 LtBuildAssembler 展开）：
##   · stat_mods（flat int）→ CharacterState.stats（受 provisional cap）
##   · grant_status_ids（status.*）→ CharacterState.statuses（词条本体）
## 招式（grant_skill_ids/learn_skill_id）v1 是**惰性台账**（能掉/能记/能存盘，不进战斗，参战递延 L11）——
## 本 loader 只做字段承载 + 类型/结构校验，不做参战、不做掉表/持有/装备结算（那是 L2-L6）。
##
## 数值纪律（ADR-0002 #4，跨平台位级确定）：全整数/定点，禁浮点/超越函数。JSON 数字均解析为 float，故
## 整数字段经 CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud。量纲定案（L1，同
## WorldTileState WT1 / CrimeDef CL1）：stat_mods = 有符号整数定值（|v| 超界 reject，上界与 combat StatusDef
## 协调 = 10000）；base_value = 非负整数（内在量纲参考，**非市场价**，价格公式归 Economy lab）。**首版数值
## 全为手工首拍**（provisional，正式平衡归 L8 --lootsim 实测后的调参 session）。
##
## 消耗品的「服用效果」走第三条通道 `consume_effects`（D-4a/M5）：`{hp:int, satiety:int}` 的稀疏
## modifier list。L4 `LtLootLedger.consume` 只结算「消耗掉一个」，各消费方读取自己拥有的状态维度并补
## delta；loot_lab 不认识 `player.stats.hp` 或顶层 `satiety`。每个维度独立设正整数上下界，超界 reject。
##
## fail-loud 纪律（同 ClCrimeDef/WorldTileState/StatusDef，**reject 非 clamp**）：未知键 / 缺必填 / 坏枚举 /
## 负 base_value / stat_mods 超界 / stat_mods 未知维度 / 可装备品类缺 equip_slot / 非可装备品类带槽 /
## learn_skill_id 非 manual 类 / consume_effects 非 consumable 类 / consume_effects 未知维度 / 取值超
## 对应维度的范围 → push_error 返回 null（数据源自文件，release 也须失败）。
##
## **不 import 任何 combat class_name**（CLAUDE 硬纪律，保 loot_lab→combat 零 import）：STAT_MOD_KEYS /
## STAT_MOD_ABS_MAX 复用 combat StatusDef 的口径值，但**各自声明**（同 element_registry 复用 combat 元素 tag
## 词但词库分离维护的先例，不 import 对方 class）。ID 的 item.<ns>.<name>[.variant] 三段文法、grant_status_ids
## →status / grant_skill_ids·learn_skill_id→skill（R2）、tags→economy 域（R3）、item_type/equip_slot/rarity
## →loot_registry（R5，registry 归 L2 落地）——全归 content linter（tools/check_content.py）；本 loader 只做
## 单对象结构 + 数值归一化 + 跨字段（品类↔槽↔功法）语义校验，不做跨文件引用与词库成员校验。
##
## 与 data/schemas/item_def.schema.json 由 test_item_def.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1
const STAT_MOD_ABS_MAX: int = 10000   # stat_mods 单值 |v| 上界（与 combat StatusDef.STAT_MOD_ABS_MAX 同值，各自声明）

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const ITEM_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name",
	"item_type", "equip_slot", "rarity",
	"stat_mods", "consume_effects",
	"grant_status_ids", "grant_skill_ids", "learn_skill_id",
	"base_value", "tags",
]

## item_type 七品类闭集（必填；loot_registry R5 校验归 L2，本 loader 内枚举常量校验）。
const ITEM_TYPES: PackedStringArray = ["weapon", "armor", "accessory", "hidden_weapon", "curio", "consumable", "manual"]
## equip_slot 五槽闭集（可装备品类必填、consumable/manual 无槽 = 空串/null）。
const EQUIP_SLOTS: PackedStringArray = ["main_hand", "off_hand", "armor", "accessory", "trinket"]
## rarity 四档掉落品质闭集。
const RARITIES: PackedStringArray = ["common", "uncommon", "rare", "epic"]
## stat_mods 可修正的属性键白名单（复用 combat StatusDef.STAT_MOD_KEYS 口径，各自声明——闭集：hp/qi 是资源不是属性）。
const STAT_MOD_KEYS: PackedStringArray = ["attack", "defense", "speed", "evasion"]

## 可装备品类（须带 equip_slot ∈ EQUIP_SLOTS）；其余（consumable/manual）无槽（equip_slot 须空）。
const EQUIPPABLE_TYPES: PackedStringArray = ["weapon", "armor", "accessory", "hidden_weapon", "curio"]
## 可参悟习得功法的品类（learn_skill_id 仅此类允许非空）。
const MANUAL_TYPE: String = "manual"
## 可服用的品类（consume_effects 仅此类允许非空，同 learn_skill_id 仅 manual 可非空的跨字段先例）。
const CONSUMABLE_TYPE: String = "consumable"

## consume_effects 可承载的效果维度白名单。M5 append `satiety`；顺序同时是 canonical 输出顺序。
## qi/status/buff 仍在范围外；加维度 = 同改本常量 + ranges + schema + drift 门 + 消费方。
const CONSUME_EFFECT_KEYS: PackedStringArray = ["hp", "satiety"]

## consume_effects.hp 的取值区间（正整数定值加性，**超界 reject 非 clamp**，同 stat_mods 口径）。
##
## **下界 = 1 不是 0**（同 check_content R6「概率端点不得为 0」的口径）：0 = 「服了没效果」，那是内容
## 缺口伪装成合法数据；要表达「这件消耗品没有恢复效果」请**删掉 consume_effects 字段**（duyao_fen 毒药粉
## 就是这么写的），不要写 0。
##
## **上界 = 40 是一条设计约束，不是结构约束**（这是 D-4a 全棒最重要的一行）：恢复通道是 D-2「hp 落盘 →
## hp 是整局有限预算 → 磨时间开始花钱」这条纪律**唯一的缺口**。一件能一嗑回满的消耗品会**以「修复死局」
## 的名义**把「磨时间 = 最优解」原样造回来。故「一嗑回不满」被做成 loader 硬约束：40 = 玩家出生上限
## 120 的 1/3（三瓶顶配药才等于一条命），**任何内容都写不出满血药**。
## 数值口径同 LtBuildAssembler.STAT_CAP 的先例——**本 lab 自定的 provisional cap，不碰 core、不 import
## skeleton**（120 是设计知识不是代码依赖，硬约束 ⑤ 管的是 import/契约类型）。首版手工首拍，正式平衡归
## L8 --lootsim 实测后的调参 session。**配套纪律见 CONTRACT「恢复通道」段：恢复品不得进掉表 guaranteed**
## （check_content R9 强制），否则「每天保底一瓶」会把恢复速率从随机变成确定性下界。
const CONSUME_HP_MIN: int = 1
const CONSUME_HP_MAX: int = 40
## 温饱与气血是两个独立预算，故单列范围，哪怕首拍恰好同为 1..40；后续调参不会误动另一维。
const CONSUME_SATIETY_MIN: int = 1
const CONSUME_SATIETY_MAX: int = 40
const CONSUME_EFFECT_RANGES: Dictionary = {
	"hp": {"min": CONSUME_HP_MIN, "max": CONSUME_HP_MAX},
	"satiety": {"min": CONSUME_SATIETY_MIN, "max": CONSUME_SATIETY_MAX},
}

## 元素须为字符串的数组字段（防御性拷贝）。
const STRING_ARRAY_FIELDS: PackedStringArray = ["grant_status_ids", "grant_skill_ids", "tags"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""                 # 可选，唯一允许中文的字段
var item_type: String = ""                    # 必填枚举 ∈ ITEM_TYPES
var equip_slot: String = ""                   # 空串 = 无槽（consumable/manual）；否则 ∈ EQUIP_SLOTS
var rarity: String = "common"                 # 枚举 ∈ RARITIES，默认 common
var stat_mods: Dictionary = {}                # {stat_key ∈ STAT_MOD_KEYS: signed int}（加性定值，|v| ≤ STAT_MOD_ABS_MAX）
var consume_effects: Dictionary = {}          # 稀疏 {effect_key: 正整数定值}（仅 consumable 可非空；空 = 无效果）
var grant_status_ids: Array = []              # status.*（装备附着的永久 self-status 词条本体，R2）
var grant_skill_ids: Array = []               # skill.*（v1 惰性台账，能掉/能记/能存盘不进战斗，R2）
var learn_skill_id: String = ""               # skill.*（可选，仅 manual 类；空串 = 无。v1 惰性台账，R2）
var base_value: int = 0                        # 内在量纲参考（非市场价，>= 0，无上界）
var tags: Array = []                          # economy 域 tag（weapon/iron/medicine/…；R3，防御性拷贝）


static func from_dict(raw: Dictionary) -> LtItemDef:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not ITEM_KEYS.has(key):
			push_error("LtItemDef.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(ITEM_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("LtItemDef.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	# id：必填、非空字符串（item.<ns>.<name>[.variant] 三段格式校验归 linter）。
	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("LtItemDef.from_dict: 'id' 必填且为非空字符串，得到 %s" % [raw_id])
		return null

	var it := LtItemDef.new()
	it.id = raw_id

	# display_name：可选字符串，默认空串（唯一允许中文的字段）。
	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("LtItemDef.from_dict: 'display_name' 必须是字符串")
			return null
		it.display_name = raw["display_name"]

	# item_type：必填枚举 ∈ ITEM_TYPES。
	var raw_type: Variant = raw.get("item_type", null)
	if typeof(raw_type) != TYPE_STRING or not ITEM_TYPES.has(raw_type):
		push_error("LtItemDef.from_dict: 'item_type' 必填且 ∈ %s，得到 %s" % [ITEM_TYPES, raw_type])
		return null
	it.item_type = raw_type

	# rarity：可选枚举 ∈ RARITIES，默认 common。
	var rar: Variant = _opt_enum(raw, "rarity", RARITIES, "common")
	if rar == null:
		return null
	it.rarity = rar

	# equip_slot：可选。缺省/null/空串 = 无槽；否则须 ∈ EQUIP_SLOTS。
	if raw.has("equip_slot"):
		var rs: Variant = raw["equip_slot"]
		if rs == null:
			it.equip_slot = ""
		elif typeof(rs) == TYPE_STRING:
			if (rs as String).is_empty():
				it.equip_slot = ""
			elif EQUIP_SLOTS.has(rs):
				it.equip_slot = rs
			else:
				push_error("LtItemDef.from_dict: 'equip_slot' 必须 ∈ %s 或 null/空串，得到 %s" % [EQUIP_SLOTS, rs])
				return null
		else:
			push_error("LtItemDef.from_dict: 'equip_slot' 必须是字符串或 null，得到 %s" % [rs])
			return null

	# 跨字段：可装备品类须带 equip_slot；consumable/manual 不得带槽。
	if EQUIPPABLE_TYPES.has(it.item_type):
		if it.equip_slot.is_empty():
			push_error("LtItemDef.from_dict: 'equip_slot' 对可装备品类 '%s' 必填（∈ %s）" % [it.item_type, EQUIP_SLOTS])
			return null
	elif not it.equip_slot.is_empty():
		push_error("LtItemDef.from_dict: 'equip_slot' 对非可装备品类 '%s'（consumable/manual）须为空/null，得到 '%s'" % [it.item_type, it.equip_slot])
		return null

	# stat_mods：可选 dict，键 ∈ STAT_MOD_KEYS，值 signed int（|v| ≤ STAT_MOD_ABS_MAX）。
	if raw.has("stat_mods"):
		var sm: Variant = _normalize_stat_mods(raw["stat_mods"])
		if sm == null:
			return null
		it.stat_mods = sm

	# consume_effects：可选稀疏 dict，键 ∈ CONSUME_EFFECT_KEYS，值落在各维自己的整数范围。
	if raw.has("consume_effects"):
		var ce: Variant = _normalize_consume_effects(raw["consume_effects"])
		if ce == null:
			return null
		it.consume_effects = ce

	# 跨字段：只有 consumable 可带非空 consume_effects（同 learn_skill_id 仅 manual 可非空的先例）。
	# **反向不设限**：无效果的 consumable **合法**——毒药粉那类「不是拿来喝的」消耗品在 v1 没有使用通道
	# （对敌投毒 = per-item 控制词条，本 lab CLAUDE「v1 不做」），它是**合法的纯库存 token**，不是内容缺口。
	# 逐件判定权归内容纪律（见 CONTRACT「恢复通道」段），不做「consumable 必须有效果」的一刀切。
	if not it.consume_effects.is_empty() and it.item_type != CONSUMABLE_TYPE:
		push_error("LtItemDef.from_dict: 'consume_effects' 仅 '%s' 品类可非空，得到品类 '%s'" % [CONSUMABLE_TYPE, it.item_type])
		return null

	# 字符串数组字段（grant_status_ids/grant_skill_ids/tags）：可选、默认空、元素须字符串、防御性拷贝。
	for field in STRING_ARRAY_FIELDS:
		if not raw.has(field):
			continue
		var arr: Variant = _string_array(raw[field], field)
		if arr == null:
			return null
		it.set(field, arr)

	# learn_skill_id：可选字符串（空串/null = 无）；跨字段仅 manual 类可非空。
	if raw.has("learn_skill_id"):
		var ls: Variant = raw["learn_skill_id"]
		if ls == null:
			it.learn_skill_id = ""
		elif typeof(ls) == TYPE_STRING:
			it.learn_skill_id = ls
		else:
			push_error("LtItemDef.from_dict: 'learn_skill_id' 必须是字符串或 null，得到 %s" % [ls])
			return null
	if not it.learn_skill_id.is_empty() and it.item_type != MANUAL_TYPE:
		push_error("LtItemDef.from_dict: 'learn_skill_id' 仅 'manual' 品类可设，得到品类 '%s'" % [it.item_type])
		return null

	# base_value：可选非负整数（内在量纲参考，无上界）。
	var bv: Variant = _opt_int(raw, "base_value", 0, 0)
	if bv == null:
		return null
	it.base_value = bv

	return it


## canonical 序列化：按 ITEM_KEYS 固定顺序输出全字段（含默认），供 round-trip / state_hash / 回归门消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"item_type": item_type,
		"equip_slot": equip_slot,
		"rarity": rarity,
		"stat_mods": _stat_mods_copy(),
		"consume_effects": _consume_effects_copy(),
		"grant_status_ids": grant_status_ids.duplicate(),
		"grant_skill_ids": grant_skill_ids.duplicate(),
		"learn_skill_id": learn_skill_id,
		"base_value": base_value,
		"tags": tags.duplicate(),
	}


static func from_json_string(text: String) -> LtItemDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("LtItemDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("LtItemDef.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("LtItemDef.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


static func _opt_enum(raw: Dictionary, key: String, allowed: PackedStringArray, default_val: String) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = raw[key]
	if typeof(v) != TYPE_STRING or not allowed.has(v):
		push_error("LtItemDef.from_dict: '%s' 必须 ∈ %s，得到 %s" % [key, allowed, v])
		return null
	return v


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("LtItemDef.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("LtItemDef.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		# 空串元素非法：这三字段（grant_status_ids/grant_skill_ids/tags）都是 status.*/skill.*/economy-tag
		# 引用，空串是坏内容（check_content R2 又因 val=="" 跳过 → 双绕过），loader 侧 reject 兜住。
		# 注：learn_skill_id 空串是「无功法」合法语义，不走本助手。
		if (e as String).is_empty():
			push_error("LtItemDef.from_dict: '%s' 元素不得为空字符串（%s.*/economy-tag 引用），得到空串" % [field, field])
			return null
		out.append(e)
	return out


## stat_mods 归一化：dict，键 ∈ STAT_MOD_KEYS 白名单，值 = signed int（定值加性，可负，|v| ≤ STAT_MOD_ABS_MAX）。
## 按 STAT_MOD_KEYS 固定顺序插入存在的键 → 输出确定性（canonical / golden 友好，同 StatusDef 惯例）。
static func _normalize_stat_mods(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("LtItemDef.from_dict: 'stat_mods' 必须是对象")
		return null
	for k in (value as Dictionary):
		if not STAT_MOD_KEYS.has(k):
			push_error("LtItemDef.from_dict: 'stat_mods' 未知属性键 '%s'（允许：%s）" % [k, ", ".join(STAT_MOD_KEYS)])
			return null
	var out: Dictionary = {}
	for key in STAT_MOD_KEYS:
		if not (value as Dictionary).has(key):
			continue
		var v: Variant = CoreNum.coerce_int(value[key])
		if v == null:
			push_error("LtItemDef.from_dict: 'stat_mods.%s' 必须是整数（定值加性，可负），得到 %s" % [key, value[key]])
			return null
		# 显式区间判（不用 absi）：absi(INT64_MIN) 因补码溢出仍为负 INT64_MIN，> 10000 为 false 会漏拦
		# INT64_MIN 击穿契约。用两侧比较 [-MAX, MAX] 无此盲点。
		if (v as int) < -STAT_MOD_ABS_MAX or (v as int) > STAT_MOD_ABS_MAX:
			push_error("LtItemDef.from_dict: 'stat_mods.%s' 绝对值必须 <= %d（schema 上界，超界 reject 非 clamp），得到 %d" % [key, STAT_MOD_ABS_MAX, v])
			return null
		out[key] = v
	return out


## consume_effects 归一化：dict，键 ∈ CONSUME_EFFECT_KEYS 白名单，值落在 CONSUME_EFFECT_RANGES 对应范围。
## 按 CONSUME_EFFECT_KEYS 固定顺序插入存在的键 → 输出确定性（canonical / golden 友好，同 _normalize_stat_mods）。
## **reject 非 clamp**（同全 loader 纪律）：上界不是「回满血就按 40 算」，超界的内容必须被改，不能被悄悄夹住——
## 悄悄夹住等于让「一嗑回满」的意图留在数据里，下一次调上界时它就复活了。
static func _normalize_consume_effects(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("LtItemDef.from_dict: 'consume_effects' 必须是对象")
		return null
	for k in (value as Dictionary):
		if not CONSUME_EFFECT_KEYS.has(k):
			push_error("LtItemDef.from_dict: 'consume_effects' 未知效果键 '%s'（允许：%s）" % [k, ", ".join(CONSUME_EFFECT_KEYS)])
			return null
	var out: Dictionary = {}
	for key in CONSUME_EFFECT_KEYS:
		if not (value as Dictionary).has(key):
			continue
		var v: Variant = CoreNum.coerce_int(value[key])
		if v == null:
			push_error("LtItemDef.from_dict: 'consume_effects.%s' 必须是整数（定值恢复量），得到 %s" % [key, value[key]])
			return null
		var bounds: Dictionary = CONSUME_EFFECT_RANGES[key]
		var min_value: int = int(bounds["min"])
		var max_value: int = int(bounds["max"])
		# 显式两侧比较，避免 INT64_MIN 经 absi 溢出漏拦；各维范围彼此独立。
		if (v as int) < min_value or (v as int) > max_value:
			push_error("LtItemDef.from_dict: 'consume_effects.%s' 必须 ∈ [%d, %d]（超界 reject 非 clamp；0/负数请删字段而非写 0），得到 %d" % [key, min_value, max_value, v])
			return null
		out[key] = v
	return out


func _stat_mods_copy() -> Dictionary:
	# 按 STAT_MOD_KEYS 固定顺序输出存在的键（canonical）。
	var out: Dictionary = {}
	for key in STAT_MOD_KEYS:
		if stat_mods.has(key):
			out[key] = stat_mods[key]
	return out


func _consume_effects_copy() -> Dictionary:
	# 按 CONSUME_EFFECT_KEYS 固定顺序输出存在的键（canonical，同 _stat_mods_copy）。
	var out: Dictionary = {}
	for key in CONSUME_EFFECT_KEYS:
		if consume_effects.has(key):
			out[key] = consume_effects[key]
	return out
