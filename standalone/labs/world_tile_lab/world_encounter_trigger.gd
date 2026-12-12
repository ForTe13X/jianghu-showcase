class_name WorldEncounterTrigger
extends RefCounted
## `enc.*` 世界遭遇触发器 loader（world_tile_lab 产出类型）。纯数据 RefCounted + 归一化 loader，不依赖
## Node/场景树（ADR-0002 #2）。字段草案/schema 权威 data/schemas/world_encounter_trigger.schema.json。
##
## **薄间接层**（WT7-design 定案，见 CONTRACT §WorldEncounterTrigger）：把世界叙事身份（`enc.qinghe.*`，
## WT5 埋在 tile.encounter_tables[]）映射到一个 combat_lab 的 `encounter.*`（EncounterSetup）战斗模板。
## `encounter_id` 是显式占位钩子（同 status_def.consume_tag 先例）：null = 未装配（该触发器暂不驱动战斗）；
## 非空 = 指向一个 `encounter.*` 内容 ID（存在性由 content linter R2 校验）。
##
## **WT7-design 时无运行时消费者**（TravelResolver 只把 `encounter_tables` 里的 ID 当不透明字符串抽取，
## 不解析本类型内部结构）——故当时只有 Python linter 单一权威、无 GDScript loader。**WT7b 起有了运行时
## 消费者**：出行→战斗竖切需要把 `enc.*` 解析成 `encounter.*` 模板（skeleton_lab 的 SkeletonWorldEncounter，
## 经 check_lab_boundary WHITELIST 放行），故本 loader 补齐——与其余内容类型同风格（fail-loud + drift 门）。
##
## 归一化风格同 WorldTileState / EncounterSetup（未知键 / 缺必填 / 坏类型 → push_error 返回 null）。
## 与 data/schemas/world_encounter_trigger.schema.json 由 test_world_encounter_trigger.gd 的 drift 门锁死。

const SCHEMA_VERSION: int = 1

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const TRIGGER_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "encounter_id",
]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var encounter_id: Variant = null   # nullable String：null = 未装配（占位）；非空 = 指向 encounter.* 模板 ID


static func from_dict(raw: Dictionary) -> WorldEncounterTrigger:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not TRIGGER_KEYS.has(key):
			push_error("WorldEncounterTrigger.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(TRIGGER_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("WorldEncounterTrigger.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("WorldEncounterTrigger.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null

	var t := WorldEncounterTrigger.new()
	t.id = raw_id

	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("WorldEncounterTrigger.from_dict: 'display_name' 必须是字符串")
			return null
		t.display_name = raw["display_name"]

	# encounter_id：可选、nullable string。缺省 / null = 未装配（合法占位，非误配）；给了非 null 必须是
	# 非空字符串（存在性/类别校验归 content linter R2，同 loadout_id 的分工——loader 不查跨文件引用）。
	if raw.has("encounter_id") and raw["encounter_id"] != null:
		if typeof(raw["encounter_id"]) != TYPE_STRING or (raw["encounter_id"] as String).is_empty():
			push_error("WorldEncounterTrigger.from_dict: 'encounter_id' 给了非 null 时必须是非空字符串，得到 %s" % raw["encounter_id"])
			return null
		t.encounter_id = raw["encounter_id"]

	return t


## canonical 序列化：按 TRIGGER_KEYS 固定顺序输出全字段（含默认），供 round-trip 消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"encounter_id": encounter_id,
	}


static func from_json_string(text: String) -> WorldEncounterTrigger:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("WorldEncounterTrigger.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


## encounter_id 是否已装配（非 null 非空字符串）。未装配 = 该触发器暂不驱动真实战斗（占位）。
func is_wired() -> bool:
	return typeof(encounter_id) == TYPE_STRING and not (encounter_id as String).is_empty()
