extends GutTest
## C4 MindlawDef 归一化 loader 单测。覆盖：
##   1) 归一化：缺可选字段填默认（charges 默认 3）、whole-number float→int 回收、effects 复用 skill 结构；
##   2) trigger_param 与 trigger 匹配语义（带参必填/类型、无参不许带参）——C4 的核心内容校验；
##   3) 校验守卫（fail-loud，assert_push_error 消费）：未知键 / 缺必填 / 坏枚举 / 坏 charges / 坏 effect；
##   4) 真实 seed 心法经 loader round-trip；
##   5) schema/代码 drift 门（键集合 / trigger 枚举 / 带参分类 / 常量单一权威）。

const SCHEMA_PATH := "res://labs/combat_lab/data/schemas/mindlaw_def.schema.json"
const SEED_DIR := "res://labs/combat_lab/data/mindlaws/"


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var ml := MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_battle_start"})
	assert_not_null(ml)
	assert_eq(ml.id, "mindlaw.x")
	assert_eq(ml.display_name, "")
	assert_eq(ml.tags, [])
	assert_eq(ml.trigger, "on_battle_start")
	assert_eq(ml.trigger_param, null, "无参触发器 trigger_param 默认 null")
	assert_eq(ml.effects, [])
	assert_eq(ml.charges_per_battle, 3, "反应预算默认 3")


func test_on_hit_taken_with_shield_effect() -> void:
	var ml := MindlawDef.from_dict({
		"id": "mindlaw.tie", "display_name": "铁布衫", "tags": ["shield"],
		"trigger": "on_hit_taken", "effects": [{"type": "shield", "amount": 40}],
		"charges_per_battle": 3,
	})
	assert_not_null(ml)
	assert_eq(ml.tags, ["shield"])
	assert_eq(ml.effects, [{"type": "shield", "amount": 40}], "effects 复用 skill effect 结构")
	assert_eq(ml.charges_per_battle, 3)


func test_on_hp_below_param() -> void:
	var ml := MindlawDef.from_dict({
		"id": "mindlaw.huti", "trigger": "on_hp_below", "trigger_param": 4000,
		"effects": [{"type": "shield", "amount": 120}], "charges_per_battle": 2,
	})
	assert_not_null(ml)
	assert_eq(ml.trigger_param, 4000, "on_hp_below 阈值万分比")
	assert_eq(typeof(ml.trigger_param), TYPE_INT)


func test_on_status_gained_param() -> void:
	var ml := MindlawDef.from_dict({
		"id": "mindlaw.react", "trigger": "on_status_gained", "trigger_param": "status.chill",
		"effects": [{"type": "damage"}],
	})
	assert_not_null(ml)
	assert_eq(ml.trigger_param, "status.chill")


func test_whole_number_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值 float 应回收为 int。
	var ml := MindlawDef.from_dict({
		"id": "mindlaw.x", "trigger": "on_hp_below", "trigger_param": 4000.0,
		"charges_per_battle": 3.0,
	})
	assert_eq(ml.trigger_param, 4000)
	assert_eq(typeof(ml.trigger_param), TYPE_INT, "trigger_param 应为 int 而非 float")
	assert_eq(ml.charges_per_battle, 3)


# ---------- trigger_param 与 trigger 匹配语义（fail-loud） ----------

func test_on_hp_below_missing_param_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_hp_below"}))
	assert_push_error("需要 int 万分比 trigger_param")


func test_on_hp_below_param_out_of_range_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_hp_below", "trigger_param": 0}))
	assert_push_error("必须是整数万分比 1..10000")
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_hp_below", "trigger_param": 10001}))
	assert_push_error("必须是整数万分比 1..10000")


func test_on_status_gained_missing_param_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_status_gained"}))
	assert_push_error("需要非空 status.* 字符串 trigger_param")


func test_on_status_gained_nonstring_param_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_status_gained", "trigger_param": 7}))
	assert_push_error("必须是非空字符串")


func test_noparam_trigger_rejects_param() -> void:
	# 无参触发器携带非 null trigger_param 是内容 bug——必须 fail-loud（首版此路径静默通过，回归门）。
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_kill", "trigger_param": 50}))
	assert_push_error("不接受 trigger_param")


func test_noparam_trigger_null_param_ok() -> void:
	# 显式 null trigger_param 对无参触发器合法（等同缺省）。
	var ml := MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_kill", "trigger_param": null})
	assert_not_null(ml)
	assert_eq(ml.trigger_param, null)


# ---------- 校验守卫 ----------

func test_unknown_key_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_kill", "bogus": 1}))
	assert_push_error("未知键 'bogus'")


func test_missing_id_fails() -> void:
	assert_null(MindlawDef.from_dict({"trigger": "on_kill"}))
	assert_push_error("'id' 必填")


func test_bad_trigger_enum_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_sneeze"}))
	assert_push_error("'trigger' 必填且 ∈")


func test_missing_trigger_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x"}))
	assert_push_error("'trigger' 必填且 ∈")


func test_charges_below_one_fails() -> void:
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_kill", "charges_per_battle": 0}))
	assert_push_error("'charges_per_battle' 必须是整数 >= 1")


func test_bad_effect_fails() -> void:
	# effects 复用 SkillDef 归一化，坏 effect type 应被拒（错误消息带 SkillDef 前缀，属预期）。
	assert_null(MindlawDef.from_dict({"id": "mindlaw.x", "trigger": "on_kill", "effects": [{"type": "nonsense"}]}))
	assert_push_error("effect 'type' 必填且 ∈")


# ---------- round-trip / seed ----------

func test_round_trip_stable() -> void:
	var ml := MindlawDef.from_dict({
		"id": "mindlaw.huti", "display_name": "护体", "tags": ["shield"],
		"trigger": "on_hp_below", "trigger_param": 4000,
		"effects": [{"type": "shield", "amount": 120}], "charges_per_battle": 2,
	})
	var ml2 := MindlawDef.from_dict(ml.to_dict())
	assert_eq(ml2.to_dict(), ml.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_seed_content_loads() -> void:
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var ml := MindlawDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_not_null(ml, "seed 心法应加载成功：%s" % fname)
		if ml != null:
			assert_eq(MindlawDef.from_dict(ml.to_dict()).to_dict(), ml.to_dict(), "%s round-trip 稳定" % fname)
			count += 1
	assert_gt(count, 0, "应至少加载到一个 seed 心法")


func test_from_json_string_bad_top_level() -> void:
	assert_null(MindlawDef.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(MindlawDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	assert_eq(schema["keys"], _to_array(MindlawDef.MINDLAW_KEYS), "schema keys 必须与 MINDLAW_KEYS 逐项一致（含顺序）")
	assert_eq(schema["enums"]["trigger"], _to_array(MindlawDef.TRIGGERS), "trigger 枚举漂移")
	assert_eq(schema["trigger_int_param"], _to_array(MindlawDef.TRIGGER_INT_PARAM), "带 int 参触发器漂移")
	assert_eq(schema["trigger_status_param"], _to_array(MindlawDef.TRIGGER_STATUS_PARAM), "带 status 参触发器漂移")
	assert_eq(int(schema["basis_points_max"]), MindlawDef.BASIS_POINTS_MAX, "basis_points_max 漂移")
	assert_eq(int(schema["charges_default"]), MindlawDef.CHARGES_DEFAULT, "charges_default 漂移")
	assert_eq(int(schema["fields"]["charges_per_battle"]["default"]), MindlawDef.CHARGES_DEFAULT, "charges 默认漂移")
	assert_eq(int(schema["schema_version"]), MindlawDef.SCHEMA_VERSION, "schema_version 漂移")

	# ---- lint 段逐键 drift 钉（D-23 W1-B #6/#5）----
	# check_content 的每条规则都只看 schema 的 `lint` 段声明；声明被删 = 那条规则**静默失效**，
	# 删完当天全绿。故每个 lint 键各钉一条字面量（**逐键**，不整 dict 比一次——整比加新键即红 = 噪音）。
	# 取值走 `lint.get(k)` 而非 `lint[k]`：键被整删时 `lint[k]` 抛引擎级「Invalid access」并中断本函数
	# （虽也红，但 message 打不出来、其余钉不再执行）；`.get()` → null，红得干净且其余钉照跑。
	var lint: Dictionary = schema["lint"]
	assert_eq(lint.get("id_field"), "id", "lint.id_field 声明漂移（R1 全局 ID 去重取自它）")
	# 变异钉：删掉 effects[].status 这条（= D-23 之前的原状，ref_fields 恒为 []）→ 本条转红。
	# 它守的洞：心法 effects[].status 打错一个字母，全仓唯一信号是 headless stderr 里一行 push_error，
	# 没有任何门读它 —— 背水诀/慧眼诀在 sim 矩阵里会变成「装了等于没装」的格子，报告照出数。
	assert_eq(lint.get("ref_fields"), [
		{"path": "effects[].status", "category": "status"},
	], "R2 ref_fields 声明漂移（心法施加的状态 ID 必须可解析）")
	assert_eq(lint.get("tag_fields"), [{"path": "tags", "domain": "combat"}], "R3 tag_fields 声明漂移")
	assert_eq(lint.get("weight_fields"), [], "R4 weight_fields 声明漂移（心法无权重字段）")
	assert_eq(lint.get("bp_endpoint_fields"), [{"path": "effects[].chance"}], "R6 概率端点字段声明漂移")
	assert_eq(lint.get("registry_fields"), [], "R5 registry_fields 声明漂移（trigger 是 loader 枚举，不进 registry）")
	# trigger_param 故意**不**进 ref_fields：on_status_gained 时它是 status.* ID，但 on_hp_below 时它是
	# int 万分比阈值（今日 huti_shengong = 4000），而 R2 对非字符串值直接判违规 —— 声明它 = 门立刻误报。
	# 这条注释是那个决定的留痕；真要校验须先让 linter 支持「条件引用」（按 trigger 分派）。
	assert_true(MindlawDef.TRIGGER_STATUS_PARAM.has("on_status_gained"),
		"on_status_gained 仍是带 status 参的触发器（上面那条『不进 ref_fields』的前提）")


func test_p0_glass_cannon_mindlaw() -> void:
	# 玻璃大炮心法 = 纯内容零机制：on_battle_start（battle_sim 已 fire）→ apply_status(self, status.poyao) 永久自 buff。
	var ml := MindlawDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + "poyao_jue.json"))
	assert_not_null(ml, "破釜诀 seed 加载")
	assert_eq(ml.trigger, "on_battle_start", "开局触发（白名单成员，无需新机制）")
	assert_eq(ml.charges_per_battle, 1, "开局一次性发动")
	assert_eq(ml.effects.size(), 1, "单效果 = 施加破釜自 buff")
	var eff: Dictionary = ml.effects[0]
	assert_eq(String(eff.get("type", "")), "apply_status", "效果类型 = apply_status")
	assert_eq(String(eff.get("status", "")), "status.poyao", "施加 status.poyao（玻璃大炮成对 stat_mods）")
	assert_eq(int(eff.get("duration", 0)), -1, "duration -1 = 永久（整场生效）")


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
