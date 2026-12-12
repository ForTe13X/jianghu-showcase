extends GutTest
## C1 SkillDef 归一化 loader 单测。覆盖：
##   1) 归一化：缺可选字段填默认、whole-number float→int 回收、万分比整数落地；
##   2) 校验守卫（fail-loud，用 assert_push_error 消费，否则 GUT 判 Unexpected Error）：
##      未知键 / 缺必填 / 坏枚举 / 负值 / target_rule_default 不自洽 / 坏 effect / 坏 aoe / 坏 nullable；
##   3) 真实 seed 内容经 loader round-trip；
##   4) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/枚举/常量单一权威）。

const SCHEMA_PATH := "res://labs/combat_lab/data/schemas/skill_def.schema.json"
const SEED_DIR := "res://labs/combat_lab/data/skills/"


func _minimal() -> Dictionary:
	return {"id": "skill.palm.x", "school": "external", "action_type": "attack"}


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var sk := SkillDef.from_dict(_minimal())
	assert_not_null(sk)
	assert_eq(sk.id, "skill.palm.x")
	assert_eq(sk.display_name, "")
	assert_eq(sk.school, "external")
	assert_eq(sk.action_type, "attack")
	assert_eq(sk.cooldown, 0)
	assert_eq(sk.qi_cost, 0)
	assert_eq(sk.attack_range, 1, "range 默认 1")
	assert_eq(sk.power, 0)
	assert_eq(sk.damage_type, "physical")
	assert_eq(sk.element, "neutral", "S2：攻击属性 identity neutral")
	assert_eq(sk.accuracy_mod, 0)
	assert_eq(sk.crit_chance_mod_bp, 0, "S1：暴击几率 delta identity 0")
	assert_eq(sk.crit_mult_mod_bp, 0, "S1：暴击倍率 delta identity 0")
	assert_eq(sk.armor_pen_flat, 0, "S2：穿甲 delta identity 0")
	assert_eq(sk.lifesteal_bp, 0, "S3：吸血 delta identity 0")
	assert_eq(sk.qi_steal_bp, 0, "S3：吸气 delta identity 0")
	assert_eq(sk.aoe, {"shape": "single", "size": 1})
	assert_eq(sk.tags, [])
	assert_eq(sk.effects, [])
	assert_eq(sk.charges_per_battle, null, "主动招式 charges 默认 null")
	assert_eq(sk.consume_status, null)
	assert_eq(sk.variant_of, null)


func test_full_load() -> void:
	var sk := SkillDef.from_dict({
		"schema_version": 1, "id": "skill.palm.hantan", "display_name": "寒潭掌",
		"school": "internal", "tags": ["palm", "cold"], "action_type": "attack",
		"cooldown": 2, "qi_cost": 10, "range": 1, "power": 120, "damage_type": "internal", "element": "cold",
		"accuracy_mod": -500, "crit_chance_mod_bp": 2000, "crit_mult_mod_bp": 5000, "armor_pen_flat": 300,
		"lifesteal_bp": 4000, "qi_steal_bp": 5000, "aoe": {"shape": "cross", "size": 2},
		"target_rules_allowed": ["nearest_enemy", "lowest_hp_enemy"], "target_rule_default": "nearest_enemy",
		"effects": [{"type": "apply_status", "status": "status.chill", "stacks": 1, "duration": 2, "chance": 3500}],
	})
	assert_not_null(sk)
	assert_eq(sk.tags, ["palm", "cold"])
	assert_eq(sk.attack_range, 1)
	assert_eq(sk.accuracy_mod, -500, "accuracy_mod 有符号万分比")
	assert_eq(sk.element, "cold", "S2：攻击属性")
	assert_eq(sk.crit_chance_mod_bp, 2000, "S1：暴击几率 delta")
	assert_eq(sk.crit_mult_mod_bp, 5000, "S1：暴击倍率 delta")
	assert_eq(sk.armor_pen_flat, 300, "S2：穿甲 delta")
	assert_eq(sk.lifesteal_bp, 4000, "S3：吸血 delta")
	assert_eq(sk.qi_steal_bp, 5000, "S3：吸气 delta")
	assert_eq(sk.aoe, {"shape": "cross", "size": 2})
	assert_eq(sk.effects.size(), 1)
	assert_eq(sk.effects[0], {"type": "apply_status", "status": "status.chill", "stacks": 1, "duration": 2, "chance": 3500})


func test_whole_number_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值 float 应回收为 int（跨平台整数纪律）。
	var sk := SkillDef.from_dict({
		"id": "skill.palm.x", "school": "external", "action_type": "attack",
		"cooldown": 2.0, "qi_cost": 10.0, "range": 3.0, "power": 90.0,
		"aoe": {"shape": "row", "size": 2.0},
		"effects": [{"type": "apply_status", "status": "status.x", "chance": 3500.0}],
	})
	assert_eq(sk.cooldown, 2)
	assert_eq(sk.power, 90)
	assert_eq(sk.aoe["size"], 2)
	assert_eq(sk.effects[0]["chance"], 3500)
	assert_eq(typeof(sk.effects[0]["chance"]), TYPE_INT, "chance 应为 int 而非 float")


func test_charges_per_battle_int() -> void:
	var sk := SkillDef.from_dict({"id": "skill.x.y", "school": "arts", "action_type": "buff", "charges_per_battle": 3})
	assert_eq(sk.charges_per_battle, 3)


func test_nullable_string_fields() -> void:
	var sk := SkillDef.from_dict({
		"id": "skill.x.var", "school": "external", "action_type": "attack",
		"consume_status": "status.chill", "variant_of": "skill.x.base",
	})
	assert_eq(sk.consume_status, "status.chill")
	assert_eq(sk.variant_of, "skill.x.base")


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "typo": 1}))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	assert_null(SkillDef.from_dict({"school": "external", "action_type": "attack"}))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "", "school": "external", "action_type": "attack"}))
	assert_push_error("'id' 必填")


func test_missing_school_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "action_type": "attack"}))
	assert_push_error("'school' 必填")


func test_bad_school_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "wushu", "action_type": "attack"}))
	assert_push_error("'school' 必须 ∈")


func test_missing_action_type_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external"}))
	assert_push_error("'action_type' 必填")


func test_negative_int_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "cooldown": -1}))
	assert_push_error("'cooldown' 必须 >=")


func test_fractional_int_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "power": 1.5}))
	assert_push_error("'power' 必须是整数")


func test_bad_schema_version_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "schema_version": 3}))
	assert_push_error("'schema_version' 必须是 1 或 2")


func test_v2_animation_cue_required_valid_unique_source_shape() -> void:
	var raw := {"schema_version": 2, "id": "skill.test.spatial", "school": "external",
		"action_type": "attack", "animation_cue": "blade_test_arc"}
	var skill := SkillDef.from_dict(raw)
	assert_not_null(skill)
	assert_eq(skill.animation_cue, "blade_test_arc")
	assert_eq(skill.to_dict()["animation_cue"], "blade_test_arc")
	assert_false(SkillDef.from_dict(_minimal()).to_dict().has("animation_cue"),
		"legacy v1 shape must remain cue-free")
	for bad_cue in [null, "", "BasicAttack", "basic-attack", "basic_attack"]:
		var bad := raw.duplicate(true)
		if bad_cue == null:
			bad.erase("animation_cue")
		else:
			bad["animation_cue"] = bad_cue
		assert_null(SkillDef.from_dict(bad))
		assert_push_error("animation_cue")


func test_target_rule_default_not_in_allowed_rejected() -> void:
	assert_null(SkillDef.from_dict({
		"id": "skill.x.y", "school": "external", "action_type": "attack",
		"target_rules_allowed": ["nearest_enemy"], "target_rule_default": "self",
	}))
	assert_push_error("target_rules_allowed")


func test_bad_aoe_shape_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "aoe": {"shape": "star"}}))
	assert_push_error("'aoe.shape' 必须 ∈")


func test_aoe_unknown_key_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "aoe": {"shape": "row", "radius": 2}}))
	assert_push_error("'aoe' 未知键")


func test_aoe_size_below_one_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "aoe": {"size": 0}}))
	assert_push_error("'aoe.size' 必须是整数 >= 1")


func test_bad_effect_type_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "effects": [{"type": "teleport"}]}))
	assert_push_error("effect 'type' 必填且 ∈")


func test_effect_unknown_key_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "effects": [{"type": "damage", "radius": 1}]}))
	assert_push_error("effect 未知键")


func test_effect_chance_out_of_range_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "effects": [{"type": "apply_status", "status": "status.x", "chance": 10001}]}))
	assert_push_error("effect 'chance' 必须是整数万分比")


func test_effect_stacks_below_one_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "effects": [{"type": "apply_status", "status": "status.x", "stacks": 0}]}))
	assert_push_error("effect 'stacks' 必须是整数 >= 1")


func test_charges_zero_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "charges_per_battle": 0}))
	assert_push_error("'charges_per_battle' 必须是 null 或整数 >= 1")


func test_variant_of_empty_string_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x.y", "school": "external", "action_type": "attack", "variant_of": ""}))
	assert_push_error("'variant_of' 必须是 null 或非空字符串")


# ---------- round-trip / seed 内容 ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var sk := SkillDef.from_dict(_minimal())
	assert_eq(sk.to_dict(), {
		"schema_version": 1, "id": "skill.palm.x", "display_name": "", "school": "external",
		"tags": [], "action_type": "attack", "cooldown": 0, "qi_cost": 0, "range": 1,
		"aoe": {"shape": "single", "size": 1}, "power": 0, "damage_type": "physical", "element": "neutral", "accuracy_mod": 0,
		"crit_chance_mod_bp": 0, "crit_mult_mod_bp": 0, "armor_pen_flat": 0, "lifesteal_bp": 0, "qi_steal_bp": 0,
		"target_rules_allowed": [], "target_rule_default": "", "effects": [], "charges_per_battle": null,
		"momentum_generate": 0, "momentum_cost": 0, "consume_status": null, "variant_of": null,
	}, "SkillDef.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var sk := SkillDef.from_dict({
		"id": "skill.palm.hantan", "school": "internal", "tags": ["palm", "cold"], "action_type": "attack",
		"cooldown": 2, "power": 120, "effects": [{"type": "apply_status", "status": "status.chill", "chance": 3500}],
	})
	var sk2 := SkillDef.from_dict(sk.to_dict())
	assert_eq(sk2.to_dict(), sk.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_seed_content_loads() -> void:
	# 真实 seed 技能经 loader 全部加载成功且 round-trip 稳定（内容与 schema 漂移在此变红）。
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var sk := SkillDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_not_null(sk, "seed 技能应加载成功：%s" % fname)
		if sk != null:
			assert_eq(SkillDef.from_dict(sk.to_dict()).to_dict(), sk.to_dict(), "%s round-trip 稳定" % fname)
			count += 1
	assert_gt(count, 0, "应至少加载到一个 seed 技能")


func test_seed_v2_cue_corpus_is_exact_unique_and_a11_changes_no_gameplay_fields() -> void:
	var expected_cue_owners := {
		"fist_sweeping_arc": "skill.fist.hengsao_qianjun",
		"palm_cold_wave": "skill.palm.hantan_zhang",
		"hidden_knife_flight": "skill.hidden_weapon.liuye_feidao",
		"blade_wind_cleave": "skill.blade.pofeng_dao",
		"blade_pudao_chop": "skill.blade.pudao_kan",
		"fist_thunder_pulse": "skill.fist.leiyin_quan",
		"blade_thunder_strike": "skill.blade.benlei_dao",
	}
	var expected_a11_gameplay := {
		"skill.fist.leiyin_quan": {
			"id": "skill.fist.leiyin_quan", "display_name": "雷音拳",
			"school": "external", "tags": ["fist", "thunder", "control"],
			"action_type": "control", "cooldown": 2, "qi_cost": 10, "range": 1,
			"aoe": {"shape": "adjacent_all", "size": 1}, "power": 20,
			"damage_type": "physical", "accuracy_mod": 2000,
			"target_rules_allowed": ["all_adjacent_enemies"],
			"target_rule_default": "all_adjacent_enemies",
			"effects": [
				{"type": "damage"},
				{"type": "apply_status", "status": "status.stun", "stacks": 1,
					"duration": 2, "chance": 9500},
			],
		},
		"skill.blade.benlei_dao": {
			"id": "skill.blade.benlei_dao", "display_name": "奔雷刀",
			"school": "external", "tags": ["blade", "thunder"],
			"action_type": "attack", "cooldown": 1, "qi_cost": 6, "range": 1,
			"power": 75, "damage_type": "physical", "element": "thunder",
			"target_rules_allowed": ["nearest_enemy", "lowest_hp_enemy"],
			"target_rule_default": "nearest_enemy",
			"effects": [{"type": "damage"}],
		},
	}
	var actual_cue_owners := {}
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir)
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var raw_v: Variant = JSON.parse_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_typeof(raw_v, TYPE_DICTIONARY)
		if typeof(raw_v) != TYPE_DICTIONARY:
			continue
		var raw: Dictionary = raw_v
		var skill := SkillDef.from_dict(raw)
		assert_not_null(skill)
		if skill == null or skill.schema_version != SkillDef.SCHEMA_VERSION:
			continue
		assert_false(actual_cue_owners.has(skill.animation_cue),
			"v2 cue must have one global SkillDef owner: %s" % skill.animation_cue)
		assert_ne(skill.animation_cue, SkillDef.BASIC_ATTACK_CUE)
		actual_cue_owners[skill.animation_cue] = skill.id
		if expected_a11_gameplay.has(skill.id):
			assert_eq(int(raw["schema_version"]), SkillDef.SCHEMA_VERSION)
			assert_eq(String(raw["animation_cue"]), skill.animation_cue)
			var gameplay := skill.to_dict()
			gameplay.erase("schema_version")
			gameplay.erase("animation_cue")
			var baseline := SkillDef.from_dict(expected_a11_gameplay[skill.id]).to_dict()
			baseline.erase("schema_version")
			assert_eq(gameplay, baseline,
				"A11 may add only existing schema v2 + the exact cue to %s" % skill.id)
	assert_eq(actual_cue_owners.size(), 7, "current v2 cue corpus is exactly seven")
	assert_eq(actual_cue_owners, expected_cue_owners,
		"the complete v2 cue vocabulary and ownership are closed")


func test_from_json_string_bad_top_level() -> void:
	assert_null(SkillDef.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(SkillDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_power_above_bound_rejected() -> void:
	# §2.3 schema 上界（S0 加）。**clamp-or-reject 之分**（§10.1）：单条内容值超界 → reject（fail-loud）。
	# 与 DamagePipeline.mul_bp_floor 的 checked 守卫是两道独立的门：本门挡内容，那门挡运算中途。
	var cap: int = int(SkillDef.INT_FIELD_MAX["power"])
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "power": cap}), "上界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "power": cap + 1}))
	assert_push_error("'power' 必须 <=")


# ---------- S1：暴击字段（DP2 §10.2）----------

func test_crit_chance_mod_bp_negative_rejected() -> void:
	# 非负字段（概率，§10.1「负数语义」：lifesteal/qi_steal/reflect/crit_chance 负值 = schema reject）。
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_chance_mod_bp": -1}))
	assert_push_error("'crit_chance_mod_bp' 必须 >=")


func test_crit_chance_mod_bp_above_bound_rejected() -> void:
	var cap: int = int(SkillDef.INT_FIELD_MAX["crit_chance_mod_bp"])
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_chance_mod_bp": cap}), "上界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_chance_mod_bp": cap + 1}))
	assert_push_error("'crit_chance_mod_bp' 必须 <=")


func test_crit_mult_mod_bp_below_min_rejected() -> void:
	# crit_mult 可负（削弱向量），下界 -10000。
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_mult_mod_bp": -10000}), "下界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_mult_mod_bp": -10001}))
	assert_push_error("'crit_mult_mod_bp' 必须 >=")


func test_crit_mult_mod_bp_above_bound_rejected() -> void:
	var cap: int = int(SkillDef.INT_FIELD_MAX["crit_mult_mod_bp"])
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_mult_mod_bp": cap}), "上界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "crit_mult_mod_bp": cap + 1}))
	assert_push_error("'crit_mult_mod_bp' 必须 <=")


# ---------- S2：穿甲/元素字段（DP2 §10.2）----------

func test_element_empty_string_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "element": ""}))
	assert_push_error("'element' 必须是非空字符串")


func test_armor_pen_flat_negative_rejected() -> void:
	# 非负字段（同 crit_chance_mod_bp，§10.1「负数语义」）。
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "armor_pen_flat": -1}))
	assert_push_error("'armor_pen_flat' 必须 >=")


func test_armor_pen_flat_above_bound_rejected() -> void:
	var cap: int = int(SkillDef.INT_FIELD_MAX["armor_pen_flat"])
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "armor_pen_flat": cap}), "上界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "armor_pen_flat": cap + 1}))
	assert_push_error("'armor_pen_flat' 必须 <=")


# ---------- S3：吸血/吸气字段（DP2 §10.2/§10.3）----------

func test_lifesteal_bp_negative_rejected() -> void:
	# 非负字段（同 armor_pen_flat，§10.1「负数语义」：lifesteal/qi_steal/reflect/crit_chance 负值 = schema reject）。
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "lifesteal_bp": -1}))
	assert_push_error("'lifesteal_bp' 必须 >=")


func test_lifesteal_bp_above_bound_rejected() -> void:
	var cap: int = int(SkillDef.INT_FIELD_MAX["lifesteal_bp"])
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "lifesteal_bp": cap}), "上界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "lifesteal_bp": cap + 1}))
	assert_push_error("'lifesteal_bp' 必须 <=")


func test_qi_steal_bp_negative_rejected() -> void:
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "qi_steal_bp": -1}))
	assert_push_error("'qi_steal_bp' 必须 >=")


func test_qi_steal_bp_above_bound_rejected() -> void:
	var cap: int = int(SkillDef.INT_FIELD_MAX["qi_steal_bp"])
	assert_not_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "qi_steal_bp": cap}), "上界本身合法")
	assert_null(SkillDef.from_dict({"id": "skill.x", "school": "external", "action_type": "attack", "qi_steal_bp": cap + 1}))
	assert_push_error("'qi_steal_bp' 必须 <=")


func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in SkillDef.SKILL_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 SkillDef.SKILL_KEYS 逐项一致（含顺序）")

	var enums: Dictionary = schema["enums"]
	assert_eq(enums["school"], _to_array(SkillDef.SCHOOLS), "school 枚举漂移")
	assert_eq(enums["action_type"], _to_array(SkillDef.ACTION_TYPES), "action_type 枚举漂移")
	assert_eq(enums["damage_type"], _to_array(SkillDef.DAMAGE_TYPES), "damage_type 枚举漂移")
	assert_eq(enums["aoe_shape"], _to_array(SkillDef.AOE_SHAPES), "aoe_shape 枚举漂移")
	assert_eq(enums["effect_type"], _to_array(SkillDef.EFFECT_TYPES), "effect_type 枚举漂移")

	assert_eq(schema["aoe"]["keys"], _to_array(SkillDef.AOE_KEYS), "aoe.keys 漂移")
	assert_eq(schema["effect"]["keys"], _to_array(SkillDef.EFFECT_KEYS), "effect.keys 漂移")
	assert_eq(int(schema["effect"]["chance_max"]), SkillDef.BASIS_POINTS_MAX, "chance_max 漂移")
	assert_eq(int(schema["effect"]["duration_permanent"]), SkillDef.DURATION_PERMANENT, "duration_permanent 漂移")
	assert_eq(int(schema["schema_version"]), SkillDef.SCHEMA_VERSION, "schema_version 漂移")
	# §2.3 schema 上界（S0 加）——power 是 raw 的主项，原本无上界 = 单步 x*f_bp 的溢出面。
	assert_eq(int(schema["fields"]["power"]["max"]), int(SkillDef.INT_FIELD_MAX["power"]), "power 上界漂移")
	# S1 暴击字段上界/下界（DP2 §10.2）。
	assert_eq(int(schema["fields"]["crit_chance_mod_bp"]["max"]), int(SkillDef.INT_FIELD_MAX["crit_chance_mod_bp"]), "crit_chance_mod_bp 上界漂移")
	assert_eq(int(schema["fields"]["crit_mult_mod_bp"]["max"]), int(SkillDef.INT_FIELD_MAX["crit_mult_mod_bp"]), "crit_mult_mod_bp 上界漂移")
	assert_eq(int(schema["fields"]["crit_mult_mod_bp"]["min"]), int(SkillDef.INT_FIELDS["crit_mult_mod_bp"][0]), "crit_mult_mod_bp 下界漂移")
	# S2 穿甲字段上界（DP2 §10.2）。
	assert_eq(int(schema["fields"]["armor_pen_flat"]["max"]), int(SkillDef.INT_FIELD_MAX["armor_pen_flat"]), "armor_pen_flat 上界漂移")
	# S3 吸血/吸气字段上界（DP2 §10.2）。
	assert_eq(int(schema["fields"]["lifesteal_bp"]["max"]), int(SkillDef.INT_FIELD_MAX["lifesteal_bp"]), "lifesteal_bp 上界漂移")
	assert_eq(int(schema["fields"]["qi_steal_bp"]["max"]), int(SkillDef.INT_FIELD_MAX["qi_steal_bp"]), "qi_steal_bp 上界漂移")

	# ---- lint 段逐键 drift 钉（D-23 W1-B #6）----
	# check_content 的每条规则都只看 schema 的 `lint` 段声明；声明被删 = 那条规则**静默失效**，
	# 全仓当天照样全绿，代价要等下一次 ID 打错才兑现，而那次打错同样静默。
	# 故每个 lint 键各钉一条字面量（**逐键**，不整 dict 比一次——整比会在加新键时红，那是噪音）。
	# 取值一律走 `lint.get(k)` 而非 `lint[k]`：键被整个删掉时 `lint[k]` 抛引擎级
	# 「Invalid access」并**中断本函数**（GUT 记 Unexpected Error 也红，但下面的钉全部不再执行、
	# 且这里写的 message 一个字都不会打出来）；`.get()` → null，红得干净且其余钉照跑。
	var lint: Dictionary = schema["lint"]
	# 变异钉：删掉 lint 里任一键（如整段 ref_fields）→ 对应那条断言转红。
	assert_eq(lint.get("id_field"), "id", "lint.id_field 声明漂移（R1 去重与 R2 引用方类别都取自它）")
	# 变异钉：删掉 ref_fields 里 effects[].status 那条 → R2 不再校验招式施加的状态 ID，本条转红。
	assert_eq(lint.get("ref_fields"), [
		{"path": "variant_of", "category": "skill"},
		{"path": "effects[].status", "category": "status"},
	], "R2 ref_fields 声明漂移")
	assert_eq(lint.get("tag_fields"), [{"path": "tags", "domain": "combat"}], "R3 tag_fields 声明漂移")
	assert_eq(lint.get("weight_fields"), [], "R4 weight_fields 声明漂移（skill 无权重字段）")
	# R6 概率端点（DP2 §10.3）：linter 规则的字段声明是 schema 驱动的单一权威。
	assert_eq(lint.get("bp_endpoint_fields"), [{"path": "effects[].chance"}], "R6 概率端点字段声明漂移")
	# S2 element registry lint（DP2 §3）：schema 驱动的单一权威。
	assert_eq(lint.get("registry_fields"), [
		{"path": "target_rules_allowed", "registry": "target_rule"},
		{"path": "target_rule_default", "registry": "target_rule"},
		{"path": "element", "registry": "element"},
	], "R5 registry_fields 声明漂移")


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
