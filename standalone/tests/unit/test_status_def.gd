extends GutTest
## ST1 StatusDef 归一化 loader 单测。覆盖：
##   1) 归一化：缺可选字段填默认、whole-number float→int 回收、full load；
##   2) stat_mods 定值加性（signed int 可负、白名单键、canonical 顺序）+ dot（amount>=0 / damage_type 枚举）
##      —— §8 拍板口径的核心内容校验；
##   3) 校验守卫（fail-loud，assert_push_error 消费）：未知键 / 缺必填 / 坏枚举 / stat_mods 未知属性键 /
##      坏 dot / 坏 immobilize / max_stacks<1 / 坏 consume_tag；
##   4) 真实 seed 状态经 loader round-trip；
##   5) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/枚举/白名单/常量单一权威）。

const SCHEMA_PATH := "res://labs/combat_lab/data/schemas/status_def.schema.json"
const SEED_DIR := "res://labs/combat_lab/data/statuses/"


func _minimal() -> Dictionary:
	return {"id": "status.x"}


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var sd := StatusDef.from_dict(_minimal())
	assert_not_null(sd)
	assert_eq(sd.id, "status.x")
	assert_eq(sd.display_name, "")
	assert_eq(sd.tags, [])
	assert_eq(sd.action_gate, "none")
	assert_eq(sd.stat_mods, {})
	assert_eq(sd.crit_chance_mod_bp, 0, "S1：暴击几率 delta identity 0")
	assert_eq(sd.crit_mult_mod_bp, 0, "S1：暴击倍率 delta identity 0")
	assert_eq(sd.armor_pen_flat, 0, "S2：穿甲 delta identity 0")
	assert_eq(sd.lifesteal_bp, 0, "S3：吸血 delta identity 0")
	assert_eq(sd.qi_steal_bp, 0, "S3：吸气 delta identity 0")
	assert_eq(sd.resists, {}, "S2：抗性 identity 空")
	assert_eq(sd.dot, {"amount": 0, "damage_type": "physical"})
	assert_eq(sd.immobilize, false)
	assert_eq(sd.max_stacks, 1)
	assert_eq(sd.stack_rule, "refresh_duration")
	assert_eq(sd.stack_scaling, "none")
	assert_eq(sd.consume_tag, null)


func test_full_load() -> void:
	var sd := StatusDef.from_dict({
		"schema_version": 1, "id": "status.chill", "display_name": "寒气",
		"tags": ["cold", "control"], "action_gate": "none",
		"stat_mods": {"speed": -2}, "crit_chance_mod_bp": 1500, "crit_mult_mod_bp": -2000,
		"armor_pen_flat": 400, "lifesteal_bp": 3500, "qi_steal_bp": 4500, "resists": {"cold": 2000, "thunder": -1000},
		"dot": {"amount": 0, "damage_type": "physical"},
		"immobilize": false, "max_stacks": 3, "stack_rule": "refresh_duration",
		"stack_scaling": "linear",
	})
	assert_not_null(sd)
	assert_eq(sd.tags, ["cold", "control"])
	assert_eq(sd.stat_mods, {"speed": -2}, "stat_mods 定值加性（可负）")
	assert_eq(sd.crit_chance_mod_bp, 1500, "S1：暴击几率 delta")
	assert_eq(sd.crit_mult_mod_bp, -2000, "S1：暴击倍率 delta（可负）")
	assert_eq(sd.armor_pen_flat, 400, "S2：穿甲 delta")
	assert_eq(sd.lifesteal_bp, 3500, "S3：吸血 delta")
	assert_eq(sd.qi_steal_bp, 4500, "S3：吸气 delta")
	assert_eq(sd.resists, {"cold": 2000, "thunder": -1000}, "S2：抗性/弱点（可负）")
	assert_eq(sd.max_stacks, 3)
	assert_eq(sd.stack_scaling, "linear")


func test_stun_action_gate_skip() -> void:
	var sd := StatusDef.from_dict({"id": "status.stun", "action_gate": "skip"})
	assert_not_null(sd)
	assert_eq(sd.action_gate, "skip", "眩晕跳回合门")


func test_dot_internal() -> void:
	var sd := StatusDef.from_dict({"id": "status.poison", "dot": {"amount": 4, "damage_type": "internal"}})
	assert_not_null(sd)
	assert_eq(sd.dot, {"amount": 4, "damage_type": "internal"}, "中毒 dot 内伤")


func test_immobilize_true() -> void:
	var sd := StatusDef.from_dict({"id": "status.net", "immobilize": true})
	assert_not_null(sd)
	assert_eq(sd.immobilize, true)


func test_stat_mods_multi_keys() -> void:
	var sd := StatusDef.from_dict({"id": "status.cripple", "stat_mods": {"attack": -3, "speed": -2}})
	assert_not_null(sd)
	assert_eq(sd.stat_mods, {"attack": -3, "speed": -2})


func test_whole_number_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值 float 应回收为 int（跨平台整数纪律）。
	var sd := StatusDef.from_dict({
		"id": "status.x", "stat_mods": {"speed": -2.0}, "dot": {"amount": 5.0},
		"max_stacks": 3.0,
	})
	assert_eq(sd.stat_mods["speed"], -2)
	assert_eq(typeof(sd.stat_mods["speed"]), TYPE_INT, "stat_mods 值应为 int 而非 float")
	assert_eq(sd.dot["amount"], 5)
	assert_eq(typeof(sd.dot["amount"]), TYPE_INT, "dot.amount 应为 int")
	assert_eq(sd.max_stacks, 3)


func test_consume_tag_nullable() -> void:
	var sd := StatusDef.from_dict({"id": "status.x", "consume_tag": "status.chill"})
	assert_not_null(sd)
	assert_eq(sd.consume_tag, "status.chill")
	var sd2 := StatusDef.from_dict({"id": "status.x", "consume_tag": null})
	assert_not_null(sd2)
	assert_eq(sd2.consume_tag, null)


# ---------- stat_mods / dot 语义（fail-loud） ----------

func test_stat_mods_unknown_key_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"hp": -10}}))
	assert_push_error("'stat_mods' 未知属性键")


func test_stat_mods_nonint_value_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"speed": "fast"}}))
	assert_push_error("必须是整数（定值加性，可负）")


func test_stat_mods_fractional_rejected() -> void:
	# 小数属性修正违反整数纪律。
	assert_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"speed": -2.5}}))
	assert_push_error("必须是整数（定值加性，可负）")


func test_stat_mods_not_object_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "stat_mods": [1, 2]}))
	assert_push_error("'stat_mods' 必须是对象")


func test_dot_unknown_key_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "dot": {"amount": 5, "tick": 2}}))
	assert_push_error("'dot' 未知键")


func test_dot_negative_amount_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "dot": {"amount": -1}}))
	assert_push_error("'dot.amount' 必须是整数 >= 0")


func test_dot_bad_damage_type_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "dot": {"damage_type": "fire"}}))
	assert_push_error("'dot.damage_type' 必须 ∈")


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "bogus": 1}))
	assert_push_error("未知键 'bogus'")


func test_missing_id_rejected() -> void:
	assert_null(StatusDef.from_dict({"display_name": "无名"}))
	assert_push_error("'id' 必填")


func test_bad_action_gate_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "action_gate": "freeze"}))
	assert_push_error("'action_gate' 必须 ∈")


func test_bad_stack_rule_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "stack_rule": "stack_forever"}))
	assert_push_error("'stack_rule' 必须 ∈")


func test_bad_stack_scaling_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "stack_scaling": "quadratic"}))
	assert_push_error("'stack_scaling' 必须 ∈")


func test_immobilize_nonbool_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "immobilize": 1}))
	assert_push_error("'immobilize' 必须是布尔")


func test_max_stacks_below_one_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "max_stacks": 0}))
	assert_push_error("'max_stacks' 必须 >= 1")


# ---------- §2.3 schema 上界（S0 加；防单步 x*f_bp 静默回绕的第一道门）----------

func test_max_stacks_above_bound_rejected() -> void:
	# **clamp-or-reject 之分**（§10.1）：单条内容值超 schema 上界 → **reject**（内容错，fail-loud）；
	# 聚合后的 group 因子超界 → clamp（内容组合是玩家自由，不该因搭配而崩）。
	assert_not_null(StatusDef.from_dict({"id": "status.x", "max_stacks": StatusDef.MAX_STACKS_MAX}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "max_stacks": StatusDef.MAX_STACKS_MAX + 1}))
	assert_push_error("'max_stacks' 必须 <=")


func test_stat_mods_abs_bound_rejected() -> void:
	# stat_mods ×stacks（linear）是溢出面；原本 signed int 无上界（评审 Blocker4 后半段）。
	assert_not_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"attack": StatusDef.STAT_MOD_ABS_MAX}}), "上界本身合法")
	assert_not_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"attack": -StatusDef.STAT_MOD_ABS_MAX}}), "负向上界合法（定值加性可负）")
	assert_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"attack": StatusDef.STAT_MOD_ABS_MAX + 1}}))
	assert_push_error("绝对值必须 <=")
	assert_null(StatusDef.from_dict({"id": "status.x", "stat_mods": {"defense": -StatusDef.STAT_MOD_ABS_MAX - 1}}))
	assert_push_error("绝对值必须 <=")


# ---------- L-背水：low_hp_attack_ramp（DP2 §9-3）----------

func test_low_hp_attack_ramp_default_identity() -> void:
	assert_eq(StatusDef.from_dict({"id": "status.x"}).low_hp_attack_ramp, 0, "缺省 identity 0 = 未激活")


func test_low_hp_attack_ramp_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "low_hp_attack_ramp": -1}))
	assert_push_error("'low_hp_attack_ramp' 必须 >=")


func test_low_hp_attack_ramp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "low_hp_attack_ramp": StatusDef.LOW_HP_ATTACK_RAMP_MAX}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "low_hp_attack_ramp": StatusDef.LOW_HP_ATTACK_RAMP_MAX + 1}))
	assert_push_error("'low_hp_attack_ramp' 必须 <=")


func test_low_hp_attack_ramp_round_trip() -> void:
	var sd := StatusDef.from_dict({"id": "status.beishui", "low_hp_attack_ramp": 60})
	assert_eq(sd.low_hp_attack_ramp, 60)
	assert_eq(StatusDef.from_dict(sd.to_dict()).to_dict(), sd.to_dict(), "low_hp_attack_ramp round-trip 稳定")


# ---------- S1：暴击字段（DP2 §10.2）----------

func test_crit_chance_mod_bp_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "crit_chance_mod_bp": -1}))
	assert_push_error("'crit_chance_mod_bp' 必须 >=")


func test_crit_chance_mod_bp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "crit_chance_mod_bp": StatusDef.CRIT_CHANCE_MOD_MAX_BP}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "crit_chance_mod_bp": StatusDef.CRIT_CHANCE_MOD_MAX_BP + 1}))
	assert_push_error("'crit_chance_mod_bp' 必须 <=")


func test_crit_mult_mod_bp_below_min_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "crit_mult_mod_bp": StatusDef.CRIT_MULT_MOD_MIN_BP}), "下界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "crit_mult_mod_bp": StatusDef.CRIT_MULT_MOD_MIN_BP - 1}))
	assert_push_error("'crit_mult_mod_bp' 必须 >=")


func test_crit_mult_mod_bp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "crit_mult_mod_bp": StatusDef.CRIT_MULT_MOD_MAX_BP}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "crit_mult_mod_bp": StatusDef.CRIT_MULT_MOD_MAX_BP + 1}))
	assert_push_error("'crit_mult_mod_bp' 必须 <=")


# ---------- S2：穿甲/抗性字段（DP2 §10.2/§10.3）----------

func test_armor_pen_flat_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "armor_pen_flat": -1}))
	assert_push_error("'armor_pen_flat' 必须 >=")


func test_armor_pen_flat_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "armor_pen_flat": StatusDef.ARMOR_PEN_FLAT_MAX_BP}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "armor_pen_flat": StatusDef.ARMOR_PEN_FLAT_MAX_BP + 1}))
	assert_push_error("'armor_pen_flat' 必须 <=")


# ---------- S3：吸血/吸气字段（DP2 §10.2/§10.3）----------

func test_lifesteal_bp_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "lifesteal_bp": -1}))
	assert_push_error("'lifesteal_bp' 必须 >=")


func test_lifesteal_bp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "lifesteal_bp": StatusDef.LIFESTEAL_BP_MAX}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "lifesteal_bp": StatusDef.LIFESTEAL_BP_MAX + 1}))
	assert_push_error("'lifesteal_bp' 必须 <=")


func test_qi_steal_bp_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "qi_steal_bp": -1}))
	assert_push_error("'qi_steal_bp' 必须 >=")


func test_qi_steal_bp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "qi_steal_bp": StatusDef.QI_STEAL_BP_MAX}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "qi_steal_bp": StatusDef.QI_STEAL_BP_MAX + 1}))
	assert_push_error("'qi_steal_bp' 必须 <=")


func test_resists_not_object_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "resists": [1, 2]}))
	assert_push_error("'resists' 必须是对象")


func test_resists_nonstring_key_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "resists": {1: 500}}))
	assert_push_error("'resists' 键必须是非空字符串")


func test_resists_empty_key_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "resists": {"": 500}}))
	assert_push_error("'resists' 键必须是非空字符串")


func test_resists_nonint_value_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "resists": {"cold": "high"}}))
	assert_push_error("必须是整数（signed delta）")


func test_resists_abs_bound_rejected() -> void:
	# resist_bp = 10000（因子 0，仍被 MIN_DAMAGE 顶回 1）是合法上界；越界才 reject。
	assert_not_null(StatusDef.from_dict({"id": "status.x", "resists": {"cold": StatusDef.RESIST_BP_ABS_MAX}}), "上界本身合法")
	assert_not_null(StatusDef.from_dict({"id": "status.x", "resists": {"cold": -StatusDef.RESIST_BP_ABS_MAX}}), "负向上界合法（弱点）")
	assert_null(StatusDef.from_dict({"id": "status.x", "resists": {"cold": StatusDef.RESIST_BP_ABS_MAX + 1}}))
	assert_push_error("绝对值必须 <=")
	assert_null(StatusDef.from_dict({"id": "status.x", "resists": {"thunder": -StatusDef.RESIST_BP_ABS_MAX - 1}}))
	assert_push_error("绝对值必须 <=")


func test_resists_registry_membership_not_checked_by_loader() -> void:
	# loader 只做结构校验（非空字符串），不查 element registry 成员——那是 content linter R5 的已知限制
	# （resolve_path 尚不支持遍历 dict 键），见 combat_lab STATUS「已知问题」。任意非空字符串键在此都合法。
	var sd := StatusDef.from_dict({"id": "status.x", "resists": {"not_a_real_element": 100}})
	assert_not_null(sd, "loader 不拒绝拼错的 element 名字（结构合法即通过）")


func test_resists_canonical_key_order() -> void:
	# 按键字母序输出（键是开放词库，无固定白名单序可依）——canonical / golden 友好。
	var sd := StatusDef.from_dict({"id": "status.x", "resists": {"thunder": 100, "blood": 200, "cold": 300}})
	var keys: Array = sd.to_dict()["resists"].keys()
	assert_eq(keys, ["blood", "cold", "thunder"], "resists 键序应为字母序")


# ---------- S4b：防御侧语义包（damage_taken_mod_bp/reflect_bp/immune/flat_reduction/control_toughness）----------

func test_damage_taken_mod_bp_below_min_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "damage_taken_mod_bp": StatusDef.DAMAGE_TAKEN_MOD_MIN_BP - 1}))
	assert_push_error("'damage_taken_mod_bp' 必须 >=")


func test_damage_taken_mod_bp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "damage_taken_mod_bp": StatusDef.DAMAGE_TAKEN_MOD_MAX_BP}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "damage_taken_mod_bp": StatusDef.DAMAGE_TAKEN_MOD_MAX_BP + 1}))
	assert_push_error("'damage_taken_mod_bp' 必须 <=")


func test_damage_taken_mod_bp_can_be_negative() -> void:
	# 可负——负值=减伤（非评审所指的「反向易伤」误解，见 §10.1 通用律「negative 语义」）。
	var sd := StatusDef.from_dict({"id": "status.x", "damage_taken_mod_bp": -3000})
	assert_eq(sd.damage_taken_mod_bp, -3000)


func test_reflect_bp_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "reflect_bp": -1}))
	assert_push_error("'reflect_bp' 必须 >=")


func test_reflect_bp_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "reflect_bp": StatusDef.REFLECT_BP_MAX}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "reflect_bp": StatusDef.REFLECT_BP_MAX + 1}))
	assert_push_error("'reflect_bp' 必须 <=")


func test_immune_nonbool_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "immune": "yes"}))
	assert_push_error("'immune' 必须是布尔")


func test_immune_true() -> void:
	var sd := StatusDef.from_dict({"id": "status.x", "immune": true})
	assert_true(sd.immune)


func test_flat_reduction_negative_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "flat_reduction": -1}))
	assert_push_error("'flat_reduction' 必须 >=")


func test_flat_reduction_above_bound_rejected() -> void:
	assert_not_null(StatusDef.from_dict({"id": "status.x", "flat_reduction": StatusDef.FLAT_REDUCTION_MAX}), "上界本身合法")
	assert_null(StatusDef.from_dict({"id": "status.x", "flat_reduction": StatusDef.FLAT_REDUCTION_MAX + 1}))
	assert_push_error("'flat_reduction' 必须 <=")


func test_control_toughness_not_object_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "control_toughness": [1, 2]}))
	assert_push_error("'control_toughness' 必须是对象")


func test_control_toughness_unknown_key_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "control_toughness": {"bogus": 1}}))
	assert_push_error("'control_toughness' 未知键")


func test_control_toughness_negative_value_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "control_toughness": {"threshold": -1}}))
	assert_push_error("必须是整数 >= 0")


func test_control_toughness_above_bound_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "control_toughness": {"gain_per_attempt": StatusDef.CONTROL_TOUGHNESS_VALUE_MAX + 1}}))
	assert_push_error("必须 <=")


func test_control_toughness_defaults_to_inactive() -> void:
	var sd := StatusDef.from_dict({"id": "status.x"})
	assert_eq(sd.control_toughness, {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0}, "缺省 threshold<=0 = 未激活（identity）")


func test_control_toughness_partial_fills_zero() -> void:
	var sd := StatusDef.from_dict({"id": "status.x", "control_toughness": {"threshold": 100}})
	assert_eq(sd.control_toughness, {"threshold": 100, "gain_per_attempt": 0, "decay_per_turn": 0}, "缺的子键补 0（同 dot 惯例）")


func test_control_toughness_full_round_trip() -> void:
	var sd := StatusDef.from_dict({"id": "status.x", "control_toughness": {"threshold": 100, "gain_per_attempt": 40, "decay_per_turn": 15}})
	assert_eq(StatusDef.from_dict(sd.to_dict()).to_dict(), sd.to_dict(), "control_toughness round-trip 稳定")


func test_seed_content_within_bounds() -> void:
	# **「加界 = 行为零变」的实证**：现有内容全在界内 → 加上界不 reject 任何既有内容（S0 硬门的前提）。
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录可读")
	for f in dir.get_files():
		if not f.ends_with(".json"):
			continue
		assert_not_null(StatusDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + f)),
			"seed 状态 '%s' 须仍在新上界内（加界不得 reject 既有内容）" % f)


func test_consume_tag_empty_string_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "consume_tag": ""}))
	assert_push_error("'consume_tag' 必须是 null 或非空字符串")


func test_bad_schema_version_rejected() -> void:
	assert_null(StatusDef.from_dict({"id": "status.x", "schema_version": 2}))
	assert_push_error("'schema_version' 必须是 1")


# ---------- round-trip / seed 内容 ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var sd := StatusDef.from_dict(_minimal())
	assert_eq(sd.to_dict(), {
		"schema_version": 1, "id": "status.x", "display_name": "", "tags": [],
		"action_gate": "none", "stat_mods": {}, "low_hp_attack_ramp": 0, "crit_chance_mod_bp": 0, "crit_mult_mod_bp": 0,
		"armor_pen_flat": 0, "lifesteal_bp": 0, "qi_steal_bp": 0, "resists": {},
		"damage_taken_mod_bp": 0, "reflect_bp": 0, "immune": false, "flat_reduction": 0,
		"control_toughness": {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0},
		"dot": {"amount": 0, "damage_type": "physical"},
		"immobilize": false, "max_stacks": 1, "stack_rule": "refresh_duration",
		"stack_scaling": "none", "consume_tag": null,
	}, "StatusDef.to_dict 形状/默认漂移")


func test_stat_mods_canonical_order() -> void:
	# stat_mods 按 STAT_MOD_KEYS 固定顺序输出（不随输入序漂移）——canonical / golden 友好。
	var sd := StatusDef.from_dict({"id": "status.x", "stat_mods": {"speed": -2, "attack": -3}})
	var keys: Array = sd.to_dict()["stat_mods"].keys()
	assert_eq(keys, ["attack", "speed"], "stat_mods 键序应为 STAT_MOD_KEYS 顺序（attack 先于 speed）")


func test_round_trip_stable() -> void:
	var sd := StatusDef.from_dict({
		"id": "status.poison", "display_name": "中毒", "tags": ["poison", "control"],
		"dot": {"amount": 4, "damage_type": "internal"}, "max_stacks": 5,
		"stack_rule": "add_stacks", "stack_scaling": "linear",
	})
	var sd2 := StatusDef.from_dict(sd.to_dict())
	assert_eq(sd2.to_dict(), sd.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_seed_content_loads() -> void:
	# 真实 seed 状态经 loader 全部加载成功且 round-trip 稳定（内容与 schema 漂移在此变红）。
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var sd := StatusDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_not_null(sd, "seed 状态应加载成功：%s" % fname)
		if sd != null:
			assert_eq(StatusDef.from_dict(sd.to_dict()).to_dict(), sd.to_dict(), "%s round-trip 稳定" % fname)
			count += 1
	assert_eq(count, 25, "seed 目录应有 25 个状态（chill/stun/cripple/bleed/poison/net/tiaoxi/zhanyi + P0 门派 debuff：frostbite 冻伤(减速+dot 复合)/burn 灼烧(新 dot)/poyao 玻璃大炮自 buff + S2 元素向内容：thunder_ward 雷属性抗性 build 状态 + S3 回流向内容：beiming 北冥心法吸气 build 状态 + S4b 防御侧语义包：tiegu_shen 铁骨神功(flat_reduction+control_toughness)/yidao_huanshi 以彼之道还施彼身(reflect_bp)/jinzhong_zhao 金钟罩(immune)/ruodian 罩门被点(damage_taken_mod_bp) + S5 boss/一击流：jingang_bufang 金刚不坏(resists 弱点+control_toughness+flat_reduction)/huiyan 慧眼(guaranteed crit build 授予) + P0-B #8b：xuli 蓄力(stat_mods attack+280 自增益) + L-背水：beishui 背水(low_hp_attack_ramp 血少攻高连续 hp-派生) + C9b 控制链：pozhao 罩门洞开(damage_taken_mod_bp 易伤，引爆技的 target_has_status 门标的) + W-2 第二个挂 resists 的敌人：shishen 石身(罩门畏雷 resists.thunder −8000，挂在 encounter.qinghe.stone_arhat 的断臂罗汉身上) + V-2b 第一条**有定价的**硬控失效面：wangming_san 亡命散(control_toughness 预热期 + damage_taken_mod_bp +3000 定价焊在同一个词条里，挂在 encounter.qinghe.escort_loot_split 的两个盗宝贼身上) + Y-2 双载体里 status 那一半的第一份内容：jiaxi 甲隙(armor_pen_flat 8/层 · linear ×3 层，由 mindlaw.xunfeng_jue 每回合叠一层，挂在 npc.qinghe.six_doors_catcher 身上))")


func test_from_json_string_bad_top_level() -> void:
	assert_null(StatusDef.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(StatusDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	assert_eq(schema["keys"], _to_array(StatusDef.STATUS_KEYS), "schema keys 必须与 STATUS_KEYS 逐项一致（含顺序）")
	var enums: Dictionary = schema["enums"]
	assert_eq(enums["action_gate"], _to_array(StatusDef.ACTION_GATES), "action_gate 枚举漂移")
	assert_eq(enums["stack_rule"], _to_array(StatusDef.STACK_RULES), "stack_rule 枚举漂移")
	assert_eq(enums["stack_scaling"], _to_array(StatusDef.STACK_SCALINGS), "stack_scaling 枚举漂移")
	assert_eq(enums["dot_damage_type"], _to_array(StatusDef.DAMAGE_TYPES), "dot_damage_type 枚举漂移")
	assert_eq(schema["stat_mod_keys"], _to_array(StatusDef.STAT_MOD_KEYS), "stat_mod_keys 白名单漂移")
	assert_eq(schema["dot"]["keys"], _to_array(StatusDef.DOT_KEYS), "dot.keys 漂移")
	assert_eq(int(schema["schema_version"]), StatusDef.SCHEMA_VERSION, "schema_version 漂移")
	# §2.3 schema 上界（S0 加）——两处单一权威锁死。
	assert_eq(int(schema["fields"]["max_stacks"]["max"]), StatusDef.MAX_STACKS_MAX, "max_stacks 上界漂移")
	assert_eq(int(schema["fields"]["stat_mods"]["abs_max"]), StatusDef.STAT_MOD_ABS_MAX, "stat_mods 绝对值上界漂移")
	# L-背水（DP2 §9-3）：血少攻高 hp-派生 attack 上限的 schema 上界锁死。
	assert_eq(int(schema["fields"]["low_hp_attack_ramp"]["max"]), StatusDef.LOW_HP_ATTACK_RAMP_MAX, "low_hp_attack_ramp 上界漂移")
	# S1 暴击字段上下界（DP2 §10.2）。
	assert_eq(int(schema["fields"]["crit_chance_mod_bp"]["max"]), StatusDef.CRIT_CHANCE_MOD_MAX_BP, "crit_chance_mod_bp 上界漂移")
	assert_eq(int(schema["fields"]["crit_mult_mod_bp"]["min"]), StatusDef.CRIT_MULT_MOD_MIN_BP, "crit_mult_mod_bp 下界漂移")
	assert_eq(int(schema["fields"]["crit_mult_mod_bp"]["max"]), StatusDef.CRIT_MULT_MOD_MAX_BP, "crit_mult_mod_bp 上界漂移")
	# S2 穿甲/抗性字段上界（DP2 §10.2）。
	assert_eq(int(schema["fields"]["armor_pen_flat"]["max"]), StatusDef.ARMOR_PEN_FLAT_MAX_BP, "armor_pen_flat 上界漂移")
	assert_eq(int(schema["resists"]["abs_max"]), StatusDef.RESIST_BP_ABS_MAX, "resists 绝对值上界漂移")
	# S3 吸血/吸气字段上界（DP2 §10.2）。
	assert_eq(int(schema["fields"]["lifesteal_bp"]["max"]), StatusDef.LIFESTEAL_BP_MAX, "lifesteal_bp 上界漂移")
	assert_eq(int(schema["fields"]["qi_steal_bp"]["max"]), StatusDef.QI_STEAL_BP_MAX, "qi_steal_bp 上界漂移")
	# S4b 防御侧语义包字段上下界（DP2 §10.2/§16⑫）。
	assert_eq(int(schema["fields"]["damage_taken_mod_bp"]["min"]), StatusDef.DAMAGE_TAKEN_MOD_MIN_BP, "damage_taken_mod_bp 下界漂移")
	assert_eq(int(schema["fields"]["damage_taken_mod_bp"]["max"]), StatusDef.DAMAGE_TAKEN_MOD_MAX_BP, "damage_taken_mod_bp 上界漂移")
	assert_eq(int(schema["fields"]["reflect_bp"]["max"]), StatusDef.REFLECT_BP_MAX, "reflect_bp 上界漂移")
	assert_eq(int(schema["fields"]["flat_reduction"]["max"]), StatusDef.FLAT_REDUCTION_MAX, "flat_reduction 上界漂移")
	assert_eq(schema["control_toughness"]["keys"], _to_array(StatusDef.CONTROL_TOUGHNESS_KEYS), "control_toughness.keys 漂移")
	assert_eq(int(schema["control_toughness"]["value_max"]), StatusDef.CONTROL_TOUGHNESS_VALUE_MAX, "control_toughness 值上界漂移")

	# ---- lint 段逐键 drift 钉（D-23 W1-B #6）----
	# check_content 的每条规则都只看 schema 的 `lint` 段声明；声明被删 = 那条规则**静默失效**，
	# 删完当天全绿。故每个 lint 键各钉一条字面量（**逐键**，不整 dict 比一次——整比加新键即红 = 噪音）。
	# 取值走 `lint.get(k)` 而非 `lint[k]`：键被整删时 `lint[k]` 抛引擎级「Invalid access」并中断本函数
	# （虽也红，但 message 打不出来、其余钉不再执行）；`.get()` → null，红得干净且其余钉照跑。
	var lint: Dictionary = schema["lint"]
	# 变异钉：删掉 lint 里任一键 → 对应那条断言转红。
	assert_eq(lint.get("id_field"), "id", "lint.id_field 声明漂移（R1 全局 ID 去重取自它）")
	# status 是**被引用方**（skill/mindlaw/loadout/encounter 四处指向它），自身不引用别人 —— 空是真值，
	# 不是漏做。钉住它 = 将来 status 真长出引用字段（如 immunity→status）时必须显式改这条。
	# null（键被删）≠ []（声明为空），故这条钉同样杀得掉「整段删掉」那个变异。
	assert_eq(lint.get("ref_fields"), [], "R2 ref_fields 声明漂移（status 是被引用方，自身无外引用）")
	assert_eq(lint.get("tag_fields"), [{"path": "tags", "domain": "combat"}], "R3 tag_fields 声明漂移")
	assert_eq(lint.get("weight_fields"), [], "R4 weight_fields 声明漂移（status 无权重字段）")
	assert_eq(lint.get("registry_fields"), [], "R5 registry_fields 声明漂移（status 的枚举全是 loader 闭集，不走 registry）")


func test_p0_debuff_seed_shapes() -> void:
	# P0 门派 debuff 套装 + 玻璃大炮：冻伤=减速+dot 复合（stat_mods 与 dot 同存）、灼烧=纯新 dot、破釜=成对 stat_mods。
	var fb := StatusDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + "frostbite.json"))
	assert_not_null(fb, "冻伤 seed 加载")
	assert_eq(int(fb.stat_mods.get("speed", 0)), -2, "冻伤减速 speed -2")
	assert_eq(int(fb.dot.get("amount", 0)), 5, "冻伤 dot 5")
	assert_true(not fb.stat_mods.is_empty() and int(fb.dot.get("amount", 0)) > 0, "冻伤 = stat_mods + dot 复合（chill 减速 + dot 同存）")
	assert_eq(fb.stack_scaling, "linear", "冻伤 linear 叠层放大")

	var bn := StatusDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + "burn.json"))
	assert_not_null(bn, "灼烧 seed 加载")
	assert_eq(int(bn.dot.get("amount", 0)), 8, "灼烧 dot 8")
	assert_true(bn.stat_mods.is_empty(), "灼烧 = 纯 dot（无 stat_mods）")

	var py := StatusDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + "poyao.json"))
	assert_not_null(py, "破釜（玻璃大炮自 buff）seed 加载")
	assert_eq(int(py.stat_mods.get("attack", 0)), 28, "玻璃大炮 attack +28")
	# 变异钉（D-23 #13）：defense −10 → −1。单边 `< 0` 接受 −1 = **玻璃大炮不再脆**，代价整个消失，
	# 而 attack 那条精确钉照样绿 → 全仓无人会红。故弱点侧也钉精确值，与 attack 侧对称。
	assert_eq(int(py.stat_mods.get("defense", 0)), -10, "玻璃大炮 defense −10（弱点幅度是设计数，不是『某个负数』）")
	assert_true(int(py.stat_mods.get("attack", 0)) > 0 and int(py.stat_mods.get("defense", 0)) < 0,
		"玻璃大炮成对 stat_mods（正词条 attack+ ∧ 内生弱点 defense−，§0.5 build 哲学）")


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
