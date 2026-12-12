extends GutTest
## DamagePipeline 单测（S0 · DP2 地基）。覆盖：
##   1) checked `mul_bp_floor`：中性恒等（整除精确）/ floor 语义 / 越界 fail-loud 夹取（§2.3）；
##   2) **fold 顺序不可交换的实证** —— 这是「group 序必须 = 代码枚举、不能绑内容 ID」的**理由本身**（评审 Blocker4）；
##   3) 概率端点约定（§10.3）：0 不掷 / 1..9999 掷一次 / 10000 不掷——**守卫掷骰**是铁则 2 的落地；
##   4) 4 个 fold_group 的因子公式 + per-group clamp（§2.3 表）；
##   5) `resolve` 纯函数：中性 snapshot 逐位等于旧公式 / stage 覆盖 S5–S7 / hp_loss·overkill 口径（§12）；
##   6) 与 BattleSim 的常量 drift 门。

const BP := 10000


## 中性 snapshot（S0 的现实形状：全部内容侧字段恒 identity）。
func _snap(overrides: Dictionary = {}) -> Dictionary:
	var s := {
		"attacker": "p1", "defender": "e1", "skill_id": "skill.test",
		"power": 40, "dmg_type": "physical",
		"eff_attack": 15, "eff_defense": 8,
		"shield": 0, "hp_before": 100, "pincer_bp": 0,
		"hit_bp": 8500, "hit_roll": 42,
		"armor_pen_flat": 0, "resist_bp": 0, "crit_chance_bp": 0,
		"crit_mult_delta_bp": 0, "damage_dealt_delta_bp": 0, "damage_taken_delta_bp": 0,
		"lifesteal_bp": 0, "qi_steal_bp": 0, "qi_before": 0,
		"flat_reduction": 0, "immune": false, "reflect_bp": 0,
	}
	for k in overrides:
		s[k] = overrides[k]
	return s


func _consts() -> Dictionary:
	return {"min_damage": 1, "scale_bp": 2000, "internal_defense_div": 2}


# ---------- 1) checked mul_bp_floor ----------

func test_identity_factor_is_exact_bit_identity() -> void:
	# §2.1「中性恒等的免费红利」：`x × 10000 / 10000 == x` **整除精确成立** → bp 因子默认 10000 = 逐位恒等，
	# 新 stage 插入不扰动任何既有断言读数。这是「可证明 bit-identity」而非「默认值很小」的分界。
	for x in [0, 1, 2, 3, 7, 47, 109, 999, 1000, 123456]:
		assert_eq(DamagePipeline.mul_bp_floor(x, BP), x, "×10000/10000 必须精确恒等：x=%d" % x)


func test_floor_semantics() -> void:
	assert_eq(DamagePipeline.mul_bp_floor(109, 11000), 119, "109×1.1 = 119.9 → floor 119")
	assert_eq(DamagePipeline.mul_bp_floor(6, 11000), 6, "6×1.1 = 6.6 → floor 6（§2.1 取整吃光乘性 buff 的病灶）")
	assert_eq(DamagePipeline.mul_bp_floor(5, 0), 0, "×0 → 0（immune 不能靠 ×0，会被 MIN_DAMAGE 顶回 1）")


func test_x_out_of_range_fails_loud_and_clamps() -> void:
	assert_eq(DamagePipeline.mul_bp_floor(DamagePipeline.X_MAX + 1, BP), DamagePipeline.X_MAX, "x 超上界 → 夹取")
	assert_push_error("越界")
	assert_eq(DamagePipeline.mul_bp_floor(-5, BP), 0, "x 为负 → 夹到 0（负 x 会让「截断 == floor」的前提失效）")
	assert_push_error("越界")


func test_factor_out_of_range_fails_loud_and_clamps() -> void:
	assert_eq(DamagePipeline.mul_bp_floor(10, DamagePipeline.F_MAX + 1), 10 * DamagePipeline.F_MAX / BP, "f_bp 超上界 → 夹取")
	assert_push_error("越界")
	assert_eq(DamagePipeline.mul_bp_floor(10, -1), 0, "f_bp 为负 → 夹到 0")
	assert_push_error("越界")


func test_guard_bounds_cannot_overflow_int64() -> void:
	# 守卫的全部意义：|x·f_bp| ≤ 1e9 × 1e6 = 1e15 < int64(9.2e18) → 单步乘法不可能静默回绕。
	# 逐项除法只避免「总乘积溢出」，**不避免单步 x*f 溢出**（评审 Blocker4 后半段）。
	assert_lt(DamagePipeline.X_MAX * DamagePipeline.F_MAX, 9_223_372_036_854_775_807, "上界乘积须仍在 int64 内")


# ---------- 2) fold 顺序不可交换（= group 序绑代码枚举的理由）----------

func test_sequential_floor_fold_is_not_commutative() -> void:
	# **本测试是 §2.3 的存在理由**：逐步 floor 不满足交换律 → 若 fold 顺序绑在内容 ID 上（原稿「按 status_id
	# 升序」），改个 status ID / 加个排序更靠前的等价 ID，伤害就变。故定案：**每 group 恰一因子 + group 序 =
	# 代码枚举**，与内容 ID 完全解耦 → 改名/复制/新增内容文件不改乘区数量与顺序。
	var ab := DamagePipeline.mul_bp_floor(DamagePipeline.mul_bp_floor(109, 11000), 13000)
	var ba := DamagePipeline.mul_bp_floor(DamagePipeline.mul_bp_floor(109, 13000), 11000)
	assert_eq(ab, 154, "109 ×1.1 ×1.3 = 154")
	assert_eq(ba, 155, "109 ×1.3 ×1.1 = 155")
	assert_ne(ab, ba, "逐步 floor **不可交换** → fold 顺序必须由代码钉死，不许绑内容 ID")


func test_fold_group_order_is_code_enum() -> void:
	assert_eq(DamagePipeline.FOLD_GROUPS, ["resist", "crit", "conditional_damage", "vulnerability"],
		"group 序 = 代码枚举（§2.3 表）——改这个 = 改流派宪法，须先动设计文档")


# ---------- 3) 概率端点约定（§10.3）----------

func test_crit_roll_guard_endpoints() -> void:
	# **铁则 2**：即使 crit_bp=0 从不暴击，只要无条件掷骰就消费了 battle 流一格 → 之后所有掷骰全体偏移 →
	# 六断言读数全崩（任何默认值都救不了）。故 0 与 10000 两个端点都**不掷**。
	assert_false(DamagePipeline.needs_crit_roll(0), "0 → 不掷骰（S0 全域走这条 → RNG 流零扰动）")
	assert_true(DamagePipeline.needs_crit_roll(1), "1 → 掷一次")
	assert_true(DamagePipeline.needs_crit_roll(5000), "5000 → 掷一次")
	assert_true(DamagePipeline.needs_crit_roll(9999), "9999 → 掷一次")
	assert_false(DamagePipeline.needs_crit_roll(BP), "10000 → 不掷骰（既成事实：_apply_one_effect 的 if chance < BP_MAX）")


func test_crit_from_endpoints_and_threshold() -> void:
	assert_false(DamagePipeline.crit_from(0, 0), "chance 0 → 必不暴击（不读 roll）")
	assert_true(DamagePipeline.crit_from(BP, 0), "chance 10000 → 必暴击（不读 roll）")
	assert_true(DamagePipeline.crit_from(5000, 5000), "roll == chance → 命中（闭区间下沿）")
	assert_false(DamagePipeline.crit_from(5000, 5001), "roll > chance → 未暴击")


# ---------- 4) fold_group 因子公式 + clamp ----------

func test_all_groups_identity_when_neutral() -> void:
	for g in DamagePipeline.FOLD_GROUPS:
		assert_eq(DamagePipeline.fold_factor_bp(String(g), _snap(), false), BP,
			"中性 snapshot 下 group '%s' 因子必须恰为 10000（精确恒等）" % g)


func test_resist_factor_formula_and_clamp() -> void:
	assert_eq(DamagePipeline.fold_factor_bp("resist", _snap({"resist_bp": 3000}), false), 7000, "正抗性减伤：10000−3000")
	assert_eq(DamagePipeline.fold_factor_bp("resist", _snap({"resist_bp": -5000}), false), 15000, "负抗性 = 弱点增伤")
	assert_eq(DamagePipeline.fold_factor_bp("resist", _snap({"resist_bp": BP}), false), 0,
		"100% 抗性 → 因子 0（**但伤害仍被 MIN_DAMAGE 顶回 1 → 100% 抗性 ≠ 免疫**，免疫须走 immune 门）")
	assert_eq(DamagePipeline.fold_factor_bp("resist", _snap({"resist_bp": -99000}), false), 30000, "负抗性封顶 ×3")


func test_crit_group_is_fully_inert_when_not_crit() -> void:
	assert_eq(DamagePipeline.fold_factor_bp("crit", _snap({"crit_mult_delta_bp": 50000}), false), BP,
		"未暴击 → crit 组**完全惰性**（即便 build 挂了暴伤词条）")
	assert_eq(DamagePipeline.fold_factor_bp("crit", _snap(), true), 15000, "暴击 → CRIT_BASE_MULT_BP")
	assert_eq(DamagePipeline.fold_factor_bp("crit", _snap({"crit_mult_delta_bp": 5000}), true), 20000, "暴击 → base + Σdelta")
	assert_eq(DamagePipeline.fold_factor_bp("crit", _snap({"crit_mult_delta_bp": -99000}), true), BP,
		"crit 因子下界 10000 = 暴击永不减伤")


func test_dealt_and_taken_factor_clamps() -> void:
	assert_eq(DamagePipeline.fold_factor_bp("conditional_damage", _snap({"damage_dealt_delta_bp": 3000}), false), 13000)
	assert_eq(DamagePipeline.fold_factor_bp("conditional_damage", _snap({"damage_dealt_delta_bp": -99000}), false), 0)
	assert_eq(DamagePipeline.fold_factor_bp("vulnerability", _snap({"damage_taken_delta_bp": 99000}), false), 30000)


func test_unknown_group_fails_loud() -> void:
	assert_eq(DamagePipeline.fold_factor_bp("bogus", _snap(), false), BP, "未知 group → 退回 identity")
	assert_push_error("未知 fold_group")


# ---------- 5) resolve 纯函数 ----------

func test_neutral_resolve_matches_legacy_formula() -> void:
	# 中性 snapshot 下必须逐位等于旧公式 `raw × var/1e4 × SCALE/1e4 × (1e4+pincer)/1e4 → max(,1)`。
	var res := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": 10500}, _consts())
	assert_eq(int(res["raw"]), 47, "raw = max(40 + 15 − 8, 1)")
	assert_eq(int(res["pre_shield"]), 9, "47 ×1.05 = 49 → ×0.2 = 9（逐步 floor）")
	assert_false(bool(res["crit"]), "S0 恒不暴击")
	assert_eq(int(res["crit_mult_bp"]), BP, "未暴击 → crit 因子恒 10000")


func test_internal_damage_halves_mitigation() -> void:
	var res := DamagePipeline.resolve(_snap({"dmg_type": "internal", "eff_defense": 8}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["raw"]), 51, "内伤 mitig = 8/2 = 4 → raw = 40 + 15 − 4")


func test_armor_pen_is_flat_and_subtracts_before_dividing() -> void:
	# §0.95 用户裁决：**先减后除**。def 8 穿甲 4 → 内伤 mitig = (8−4)/2 = 2（先除后减会是 8/2−4 = 0 = 无弱点组合）。
	# 穿甲对内功招的边际收益天然减半 → **自带失效格 = 内功 build**（兑现 §0.5 律 1）。
	var res := DamagePipeline.resolve(_snap({"dmg_type": "internal", "eff_defense": 8, "armor_pen_flat": 4}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["raw"]), 53, "先减后除：mitig = (8−4)/2 = 2 → raw = 40 + 15 − 2")


func test_armor_pen_over_defense_does_not_convert_to_bonus_damage() -> void:
	# 超防不转额外伤害（封底 0）——「穿透溢出转伤害」是无定价的纯增益，违反 §0.5 律 1。
	var a := DamagePipeline.resolve(_snap({"eff_defense": 8, "armor_pen_flat": 8}), {"crit_roll": 0, "var_bp": BP}, _consts())
	var b := DamagePipeline.resolve(_snap({"eff_defense": 8, "armor_pen_flat": 999}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(a["raw"]), int(b["raw"]), "穿甲 ≥ 防御后再加穿甲不再涨伤害")


func test_stages_cover_s5_to_s7_in_contract_order() -> void:
	var res := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": 10500}, _consts())
	var names: Array = []
	for st in (res["stages"] as Array):
		names.append(String((st as Dictionary)["stage"]))
	assert_eq(names, ["raw", "resist", "crit", "conditional_damage", "vulnerability", "variance", "scale", "pincer", "floor"],
		"damage_breakdown 须覆盖 S5–S7 全部步骤（含 variance/scale/pincer 等非内容因子）→「为什么是 1」可读到底")


func test_stage_records_chain_before_to_after() -> void:
	var res := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": 10500}, _consts())
	var stages: Array = res["stages"]
	for i in range(1, stages.size()):
		assert_eq(int((stages[i] as Dictionary)["before"]), int((stages[i - 1] as Dictionary)["after"]),
			"第 %d 个 stage 的 before 必须接上一个的 after（链条不断 = 可解释）" % i)
	assert_eq(int((stages[-1] as Dictionary)["after"]), int(res["pre_shield"]), "末 stage 的 after = pre_shield")


func test_stage_record_shape() -> void:
	var res := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": 10500}, _consts())
	var st: Dictionary = (res["stages"] as Array)[0]
	assert_eq(st.keys(), ["stage", "source_id", "before", "factor_bp", "after"], "§13 钉死的 stage 形状")
	assert_eq(String(st["source_id"]), "const.raw", "source_id = 内容 ID 或常量锚点")


func test_shield_absorbs_then_hp_loss_split() -> void:
	# §12 拆分：pre_shield → absorbed → post_shield → hp_loss / overkill。
	var res := DamagePipeline.resolve(_snap({"shield": 4}), {"crit_roll": 0, "var_bp": 10500}, _consts())
	assert_eq(int(res["pre_shield"]), 9)
	assert_eq(int(res["absorbed"]), 4, "护盾吸 min(shield, pre_shield)")
	assert_eq(int(res["post_shield"]), 5, "过盾伤害 = 现 to_hp 的值")
	assert_eq(int(res["hp_loss"]), 5, "未溢杀时 hp_loss == post_shield")
	assert_eq(int(res["overkill"]), 0)


func test_overkill_split_is_the_lifesteal_fix() -> void:
	# 评审 High2 的病灶：剩 5 血挨 9 伤时 `to_hp = 9`（**HP 可扣成负**），30% 吸血按它回 2 而非 1 = 溢杀吸血。
	# hp_loss 把基数钉死在「真实扣血」。**注意：state 的 hp 仍扣 post_shield（可为负）** —— 改成 clamp 写入
	# 会动终态 hash = 破 S0 行为零变硬门；hp_loss 只是派生解释量。
	var res := DamagePipeline.resolve(_snap({"hp_before": 5}), {"crit_roll": 0, "var_bp": 10500}, _consts())
	assert_eq(int(res["post_shield"]), 9, "过盾伤害仍是 9（未被血量截断）")
	assert_eq(int(res["hp_loss"]), 5, "**真实扣血 = 5**（吸血/反弹的基数）")
	assert_eq(int(res["overkill"]), 4, "溢杀 4")
	assert_eq(res["death_candidates"], ["e1"], "hp_before − post_shield ≤ 0 → 死亡候选")


func test_shield_fully_absorbs_gives_zero_reflow_base() -> void:
	# 盾系/铁布衫敌把 hp_loss 打到 0 → 吸血近归零 = 「肉盾克吸血流」的 build 克制关系（特性非 bug）。
	var res := DamagePipeline.resolve(_snap({"shield": 999}), {"crit_roll": 0, "var_bp": 10500}, _consts())
	assert_eq(int(res["hp_loss"]), 0, "盾全吸 → hp_loss = 0 → 零回流")
	assert_eq(res["death_candidates"], [], "全吸 → 不死")


func test_min_damage_floor_beats_zero_factor() -> void:
	# §6-3：MIN_DAMAGE=1 与 ×0 互斥 → 100% 抗性/无敌不能用乘数表达（会被 floor 顶回 1）。
	var res := DamagePipeline.resolve(_snap({"resist_bp": BP}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["pre_shield"]), 1, "resist 因子 0 → 伤害仍被 MIN_DAMAGE 顶回 1（**100% 抗性 ≠ 免疫**）")


func test_pincer_factor_applied() -> void:
	# 群殴夹击 +50%。注意 pincer 按契约 fold 在 **scale 之后**（它是 C6 的既有位置，非内容侧 bp 因子）→
	# 9 ×1.5 = 13.5 → floor 13，正是 §2.1 说的「scale 后 fold 会被取整吃掉半点」——故内容侧因子不许放这。
	var res := DamagePipeline.resolve(_snap({"pincer_bp": 5000}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["pre_shield"]), 13, "47 → ×0.2 = 9 → ×1.5 = 13.5 → floor 13")


func test_reflow_fields_are_empty_with_identity_snap() -> void:
	# §2.2「S12 位置的行为零变论证」的前提：identity snapshot（lifesteal_bp/qi_steal_bp/reflect_bp 恒 0）下
	# S10/S11 恒空——S3/S4b 起两者均已能读内容来源（见下方专项测试），但零内容仍必须逐位恒等。
	var res := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["lifesteal"]), 0)
	assert_eq(int(res["qi_transfer"]), 0)
	assert_eq(int(res["reflected"]), 0)
	assert_false(bool(res["immune"]), "identity snap 下 immune 恒 false")


# ---------- S3：回流（吸血/吸气，DP2 §10.3）----------

func test_lifesteal_is_bp_share_of_hp_loss() -> void:
	# 基数 = hp_loss（§12 实伤口径）。中性 snap（var_bp=BP）：raw=47→×0.2(scale)=9（同其余测试基线），
	# shield=0/hp_before=100 → hp_loss=9。lifesteal_bp=3000 → floor(9×0.3)=2。
	var res := DamagePipeline.resolve(_snap({"lifesteal_bp": 3000}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["hp_loss"]), 9, "基线 hp_loss 未变（lifesteal_bp 不影响主伤害）")
	assert_eq(int(res["lifesteal"]), 2, "9 × 30% = 2.7 → floor 2")


func test_lifesteal_zero_when_hp_loss_zero() -> void:
	# 盾/铁布衫把 hp_loss 打到 0 → 回流天然归零（「肉盾克吸血流」，§10.3）。
	var res := DamagePipeline.resolve(_snap({"shield": 999, "lifesteal_bp": 5000}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["hp_loss"]), 0, "盾全吸 → hp_loss = 0")
	assert_eq(int(res["lifesteal"]), 0, "hp_loss=0 → 零回流（非特判，乘 0 恒等）")


func test_qi_steal_capped_by_target_qi() -> void:
	# qi_loss = min(qi_before, drain=hp_loss)。qi_before(5) < hp_loss(9) → 被目标现有内力封顶，非被伤害封顶。
	var res := DamagePipeline.resolve(_snap({"qi_steal_bp": 4000, "qi_before": 5}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["qi_transfer"]), 2, "qi_loss=min(5,9)=5 → floor(5×40%)=2")


func test_qi_steal_capped_by_drain_when_target_qi_plentiful() -> void:
	# qi_before(50) > hp_loss(9) → 被 drain(=hp_loss) 封顶，非被目标内力封顶。
	var res := DamagePipeline.resolve(_snap({"qi_steal_bp": 4000, "qi_before": 50}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["qi_transfer"]), 3, "qi_loss=min(50,9)=9 → floor(9×40%)=3")


func test_qi_steal_zero_when_target_has_zero_qi() -> void:
	# 目标 0 qi → 零转移、零掷骰（§9-4 北冥吸气端点）。
	var res := DamagePipeline.resolve(_snap({"qi_steal_bp": 8000, "qi_before": 0}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["qi_transfer"]), 0, "qi_loss=min(0,9)=0 → 零转移")


func test_qi_steal_zero_when_hp_loss_zero() -> void:
	# hp_loss=0（盾全吸）→ drain=0 → qi_loss=min(qi_before,0)=0 → 零转移，即使目标满内力、bp 拉满。
	var res := DamagePipeline.resolve(_snap({"shield": 999, "qi_steal_bp": 10000, "qi_before": 999}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["qi_transfer"]), 0, "hp_loss=0 → drain=0 → 零转移（非特判，乘 0/取 min 恒等）")


func test_fold_happens_at_raw_scale_not_after_scale() -> void:
	# §2.1 最关键的取整纪律：SCALE=2000 缩减后伤害是个位数，乘性因子若 fold 在 scale **之后**会被整除吃光。
	# 实证：+30% 增伤在 raw 尺度 fold → 结果真的变大；若在 scale 后 fold（9×1.3=11.7→11）差异会被压缩/抹平。
	var base := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": BP}, _consts())
	var buffed := DamagePipeline.resolve(_snap({"damage_dealt_delta_bp": 3000}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(base["pre_shield"]), 9, "基线 47 → ×0.2 = 9")
	assert_eq(int(buffed["pre_shield"]), 12, "raw 尺度 fold：47×1.3 = 61 → ×0.2 = 12（scale 后 fold 只会得 11）")
	assert_gt(int(buffed["pre_shield"]), int(base["pre_shield"]), "乘性 buff 必须真的生效，不被取整吃光")


# ---------- S4b：防御侧语义包（flat_reduction/immune/reflect，DP2 §16⑫）----------

func test_flat_reduction_subtracts_after_mitig_before_floor() -> void:
	# 落点 = mitig 之后、floor 之前（§4/§16⑫）。基线 raw=47（40+15−8）；flat_reduction=5 → raw=42。
	var res := DamagePipeline.resolve(_snap({"flat_reduction": 5}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["raw"]), 42, "raw = max(40+15−8−5, 1)")


func test_flat_reduction_not_halved_by_internal_defense_div() -> void:
	# 与 armor_pen_flat 分工不同：flat_reduction 不受「内伤 mitig ÷2」影响，full-strength 扣（不像 eff_defense
	# 那样先被内伤减半）——boss「罡气护体」纯削韧层，不被内功招绕过。
	var res := DamagePipeline.resolve(_snap({"dmg_type": "internal", "eff_defense": 8, "flat_reduction": 5}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["raw"]), 46, "内伤 mitig=8/2=4 → raw = 40+15−4−5（flat_reduction 全额扣，非 ÷2）")


func test_flat_reduction_cannot_convert_to_bonus_damage() -> void:
	# 与 armor_pen_flat 的「超防不转伤害」同律：flat_reduction 超过可扣伤害时被 min_damage 兜底，不会倒扣出负数。
	var res := DamagePipeline.resolve(_snap({"flat_reduction": 999}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["raw"]), 1, "raw 被 min_damage=1 兜底，不因 flat_reduction 过大而崩")


func test_immune_zeroes_primary_and_side_damage() -> void:
	# §6-3：floor 之后独立布尔门，不能用 ×0（会被 MIN_DAMAGE 顶回 1）——immune 时主伤害与副伤害均归零。
	var res := DamagePipeline.resolve(
		_snap({"immune": true, "shield": 4, "lifesteal_bp": 5000, "qi_steal_bp": 5000, "qi_before": 50, "reflect_bp": 5000}),
		{"crit_roll": 0, "var_bp": 10500}, _consts())
	assert_true(bool(res["immune"]))
	assert_eq(int(res["pre_shield"]), 0, "免疫 → 主伤害直接归零（非被 MIN_DAMAGE 顶回 1）")
	assert_eq(int(res["absorbed"]), 0)
	assert_eq(int(res["post_shield"]), 0)
	assert_eq(int(res["hp_loss"]), 0)
	assert_eq(int(res["overkill"]), 0)
	assert_eq(int(res["lifesteal"]), 0, "回流基数=hp_loss=0 → 天然零回流（非特判）")
	assert_eq(int(res["qi_transfer"]), 0)
	assert_eq(int(res["reflected"]), 0, "反弹基数=hp_loss=0 → 天然零反弹（非特判）")
	assert_eq(res["death_candidates"], [], "免疫 → 不产生死亡候选")


func test_immune_false_is_zero_behavior_change() -> void:
	# 缺省/false 时逐位等于「无 immune 字段」的既有行为——identity by construction。
	var a := DamagePipeline.resolve(_snap(), {"crit_roll": 0, "var_bp": 10500}, _consts())
	var b := DamagePipeline.resolve(_snap({"immune": false}), {"crit_roll": 0, "var_bp": 10500}, _consts())
	assert_eq(a, b, "immune=false 与缺省逐位相同")


func test_reflected_is_bp_share_of_hp_loss() -> void:
	# 基数 = hp_loss（同 lifesteal 口径，§12）。中性 var_bp=BP：raw=47→×0.2(scale)=9 → hp_loss=9。
	# reflect_bp=4000 → floor(9×0.4)=3。
	var res := DamagePipeline.resolve(_snap({"reflect_bp": 4000}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["hp_loss"]), 9, "基线 hp_loss 未变（reflect_bp 不影响主伤害）")
	assert_eq(int(res["reflected"]), 3, "9 × 40% = 3.6 → floor 3")


func test_reflected_zero_when_hp_loss_zero() -> void:
	# 盾全吸 → hp_loss=0 → 反弹天然归零（非特判，同 lifesteal 惯例）。
	var res := DamagePipeline.resolve(_snap({"shield": 999, "reflect_bp": 8000}), {"crit_roll": 0, "var_bp": BP}, _consts())
	assert_eq(int(res["hp_loss"]), 0)
	assert_eq(int(res["reflected"]), 0)


# ---------- 6) 常量 drift 门 ----------

func test_bp_max_matches_battle_sim() -> void:
	assert_eq(DamagePipeline.BP_MAX, BattleSim.BP_MAX, "BP_MAX 两处定义须同值（drift 门）")
