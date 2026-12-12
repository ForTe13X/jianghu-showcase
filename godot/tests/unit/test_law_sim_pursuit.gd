extends GutTest
## ClLawSim.roll_pursuit 单测（crime_law_lab CL4b，追捕压力掷骰——首个 RNG 消费点，走 `crime` 命名流）。覆盖：
##   1) gate：clean/suspect tier → {} 且零 crime 流消费（stream 未实例化）；
##   2) gate：high tier 但 law_heat=0 / 缺键 → chance 0 → {} 且零消费；
##   3) 触发：high tier + high law_heat 且 roll ≤ chance → 追捕意向 dict（逐字段断言）；
##   4) 掷骰未中：chance < roll → {} 但 crime 流**已消费**（游标前进）；
##   5) chance 公式：chance == base * law_heat / 10000（整数除 floor）；
##   6) 确定性：同 state + 同 seed → 同返回；
##   7) 零消费的确定性独立于 seed：gate 未过，不同 seed → 都 {} 且都无 crime 消费；
##   8) 流隔离：消费 crime 不扰动 world 流（per-system 隔离）；
##   9) fail-loud（wanted 坏形状 / player_tile 非串 / player_tile 不在 world.tiles / law_heat 越界 / law_heat 非 int / world.tiles 非 dict）→ null；
##  10) 合法退化：wanted 缺失 → {}；player_tile 缺失 → {}（均无 error、无消费）；
##  11) 不 mutate state（deep-copy 校验）；
##  12) law_heat 缺键默认 0（区别于 present-但-越界的 fail-loud）。
##
## **探针钉（同 combat golden 手法）**：crime 流首个 next_int(1,10000)——seed=1 → 7496；seed=100 → 416。
## 这些值随引擎冻结（ADR-0001 钉死 4.6.2），供构造「roll ≤ chance（触发）」/「roll > chance（未中）」场景。
## chance 断言一律经 ClLawSim.TIER_PURSUIT_BASE 符号引用重算（retune 不破公式断言，同 STATUS「派生断言」纪律）；
## 但**触发/未中的 outcome** 与探针 roll 绝对耦合——若 CL6 大幅下调 TIER_PURSUIT_BASE 使某 fixture 的
## chance 越过探针 roll，需重新构造该 fixture 的 law_heat（有意的 golden 耦合，非 bug）。

const TILE := "tile.qinghe.town"

# 探针钉：crime 流首个 [1,10000] 掷骰值（引擎冻结确定）。
const PROBE_SEED := 1
const PROBE_ROLL := 7496       # seed=1 crime 首 roll
const LOW_SEED := 100
const LOW_ROLL := 416          # seed=100 crime 首 roll（低值，供小 chance 也能触发）

const KOS_BASE := 10000        # TIER_PURSUIT_BASE["kill_on_sight"]（provisional，与本文件断言用符号引用对齐）


# ---------- helpers ----------

# 直接构造合法 wanted 子树。roll_pursuit 只读 wanted_tier，故 points/bounty 与 tier 的一致性无关紧要
# （ClWantedState.is_valid 也不校验 tier==tier_of(points)）——tier 直接由入参喂，points 留 0。
func _wanted(tier: String) -> Dictionary:
	return {
		"wanted_points": 0,
		"wanted_tier": tier,
		"bounty": 0,
		"heat_by_faction": {},
		"crimes": [],
		"last_crime_day": 0,
	}


# 正常 state：player_tile + world.tiles.<TILE>.law_heat + wanted。law_heat == null → tile 存在但无 law_heat 键。
func _state(tier: String, law_heat: Variant) -> Dictionary:
	var tile: Dictionary = {}
	if law_heat != null:
		tile["law_heat"] = law_heat
	return {
		"player_tile": TILE,
		"world": {"tiles": {TILE: tile}},
		"wanted": _wanted(tier),
	}


func _rng(seed_val: int) -> RngService:
	return RngService.new(seed_val)


# ---------- 1) gate：clean/suspect → {} 且零流消费 ----------
# 变异钉：去掉 `if chance <= 0: return {}` 的触-rng-前返回（改成先掷骰再判）→ crime 流被实例化 →
#         has("crime") 转 true → 下列零消费断言全红。

func test_gate_clean_tier_no_pursuit_zero_consume() -> void:
	var rng := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit(_state("clean", 8000), rng)
	assert_eq(out, {}, "clean tier base 0 → chance 0 → 无追捕")
	assert_false(rng.snapshot_cursors().has("crime"), "clean tier 根本不实例化 crime 流（游标不漂移）")


func test_gate_suspect_tier_no_pursuit_zero_consume() -> void:
	var rng := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit(_state("suspect", 10000), rng)
	assert_eq(out, {}, "suspect tier base 0 → chance 0 → 无追捕")
	assert_false(rng.snapshot_cursors().has("crime"), "suspect tier 零 crime 消费")


# ---------- 2) gate：high tier 但 law_heat 0 / 缺键 → chance 0 → {} 且零消费 ----------

func test_gate_law_heat_zero_no_pursuit_zero_consume() -> void:
	var rng := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 0), rng)
	assert_eq(out, {}, "law_heat 0 → chance 0（即便 kill_on_sight）→ 无追捕")
	assert_false(rng.snapshot_cursors().has("crime"), "law_heat 0 零 crime 消费（gate 在触 rng 前）")


# ---------- 3) 触发：high tier + high law_heat，roll ≤ chance → 追捕意向 dict ----------
# 变异钉：改 `roll <= chance` 判定方向 / 去 enc_id 字段 / 改 tile_id 来源 → 下列逐字段断言转红。
# outcome 耦合探针：kill_on_sight base 10000 × law_heat 8000 / 10000 = 8000 ≥ PROBE_ROLL(7496) → 触发。

func test_trigger_returns_intent_dict() -> void:
	var expected_chance: int = ClLawSim.TIER_PURSUIT_BASE["kill_on_sight"] * 8000 / 10000  # 8000
	var out: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 8000), _rng(PROBE_SEED))
	assert_true(out is Dictionary and not (out as Dictionary).is_empty(), "roll ≤ chance → 非空意向 dict")
	var d: Dictionary = out
	assert_eq(d["enc_id"], ClLawSim.TIER_PURSUIT_ENC["kill_on_sight"], "enc_id == TIER_PURSUIT_ENC[kill_on_sight]（= dragnet 天罗地网）")
	assert_eq(d["enc_id"], "enc.qinghe.six_doors_pursuit_dragnet", "kill_on_sight → 带增援的 dragnet 遭遇")
	assert_eq(d["tile_id"], TILE, "tile_id == player_tile")
	assert_eq(d["wanted_tier"], "kill_on_sight")
	assert_eq(d["law_heat"], 8000)
	assert_eq(d["chance"], expected_chance, "chance == base*law_heat/10000")
	assert_eq(d["roll"], PROBE_ROLL, "roll == 探针钉值（seed=1 crime 首 roll）")
	assert_true(int(d["roll"]) <= int(d["chance"]), "触发前提：roll ≤ chance")


# ---------- 3b) enc_id 按 wanted 档映射（CL5：追捕烈度分档，wanted→小队 / notorious+kill_on_sight→天罗地网）----------
# 变异钉：把 roll_pursuit 的 enc_id 从 TIER_PURSUIT_ENC[tier] 改回单一常量 → wanted/notorious 的 enc_id 断言转红。
# 用 LOW_SEED（roll 416）使 wanted(base3000)/notorious(base6000) × law_heat 5000 也能触发以读 enc_id。

func test_enc_id_maps_by_tier() -> void:
	# wanted 档 → 三人小队 squad。base 3000 × 5000 / 10000 = 1500 ≥ LOW_ROLL(416) → 触发。
	var w: Variant = ClLawSim.roll_pursuit(_state("wanted", 5000), _rng(LOW_SEED))
	assert_true(w is Dictionary and not (w as Dictionary).is_empty(), "wanted 档触发（chance 1500 ≥ 416）")
	assert_eq((w as Dictionary)["enc_id"], "enc.qinghe.six_doors_pursuit", "wanted → squad（三人小队）")
	assert_eq((w as Dictionary)["enc_id"], ClLawSim.TIER_PURSUIT_ENC["wanted"], "= TIER_PURSUIT_ENC[wanted]（符号引用）")
	# notorious 档 → 天罗地网 dragnet。base 6000 × 5000 / 10000 = 3000 ≥ 416 → 触发。
	var n: Variant = ClLawSim.roll_pursuit(_state("notorious", 5000), _rng(LOW_SEED))
	assert_true(n is Dictionary and not (n as Dictionary).is_empty(), "notorious 档触发（chance 3000 ≥ 416）")
	assert_eq((n as Dictionary)["enc_id"], "enc.qinghe.six_doors_pursuit_dragnet", "notorious → dragnet（带增援）")
	assert_eq((n as Dictionary)["enc_id"], ClLawSim.TIER_PURSUIT_ENC["notorious"], "= TIER_PURSUIT_ENC[notorious]")
	# kill_on_sight → dragnet 已由 test_trigger_returns_intent_dict 覆盖（enc_id == dragnet）。


# ---------- 4) 掷骰未中：chance < roll → {} 但 crime 流已消费 ----------
# 变异钉：去掉掷骰（直接返回意向）→ 此测试的 {} 断言转红；把 miss 也当零消费 → has("crime") 断言转红。
# kill_on_sight × law_heat 5000 / 10000 = 5000 < PROBE_ROLL(7496) → 未中，但真掷了一次骰。

func test_miss_returns_empty_but_consumes_stream() -> void:
	var rng := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 5000), rng)
	assert_eq(out, {}, "roll(7496) > chance(5000) → 掷骰未中 → 无追捕")
	assert_true(rng.snapshot_cursors().has("crime"), "掷骰未中 crime 流**已消费**（真掷一次骰，游标前进）")


# ---------- 5) chance 公式：chance == base * law_heat / 10000（整数除 floor） ----------

func test_chance_formula_exact() -> void:
	# 精确整除例（spec）：kill_on_sight 10000 × 5000 / 10000 = 5000。用 LOW_SEED(roll 416) 使其触发以读 chance。
	var expected: int = ClLawSim.TIER_PURSUIT_BASE["kill_on_sight"] * 5000 / 10000  # 5000
	var out: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 5000), _rng(LOW_SEED))
	assert_true(out is Dictionary and not (out as Dictionary).is_empty(), "LOW_ROLL(416) ≤ 5000 → 触发")
	assert_eq((out as Dictionary)["chance"], expected, "chance == 10000*5000/10000 == 5000")
	assert_eq(expected, 5000, "手算校验")


func test_chance_formula_integer_floor() -> void:
	# 非整除例：notorious 6000 × 3333 / 10000 = 19998000/10000 = 1999.8 → 1999（整数除 floor）。
	var law_heat := 3333
	var expected: int = ClLawSim.TIER_PURSUIT_BASE["notorious"] * law_heat / 10000  # 1999
	var out: Variant = ClLawSim.roll_pursuit(_state("notorious", law_heat), _rng(LOW_SEED))
	assert_true(out is Dictionary and not (out as Dictionary).is_empty(), "LOW_ROLL(416) ≤ 1999 → 触发")
	assert_eq((out as Dictionary)["chance"], expected, "整数除 floor：6000*3333/10000 == 1999（非 2000）")
	assert_eq(expected, 1999, "手算校验 floor")


# ---------- 6) 确定性：同 state + 同 seed → 同返回 ----------

func test_deterministic_same_state_same_seed() -> void:
	var a: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 8000), _rng(PROBE_SEED))
	var b: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 8000), _rng(PROBE_SEED))
	assert_eq(a, b, "同 state + 同 seed → 逐字段相同意向 dict")


func test_deterministic_miss_case() -> void:
	var a: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 5000), _rng(PROBE_SEED))
	var b: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 5000), _rng(PROBE_SEED))
	assert_eq(a, b, "未中场景同样确定（都 {}）")
	assert_eq(a, {})


# ---------- 7) 零消费的确定性独立于 seed（gate 未过 → 恒 {} 且恒无 crime 消费） ----------

func test_gate_zero_consume_independent_of_seed() -> void:
	for s in [1, 7, 42, 999, 999999]:
		var rng := _rng(s)
		var out: Variant = ClLawSim.roll_pursuit(_state("clean", 10000), rng)
		assert_eq(out, {}, "clean tier 任意 seed → {}")
		assert_false(rng.snapshot_cursors().has("crime"), "seed=%d：gate 未过 → 无 crime 消费" % s)


# ---------- 8) 流隔离：消费 crime 不扰动 world 流（per-system 隔离） ----------
# 变异钉：若 roll_pursuit 误用 world 流（而非 crime）→ world 首 roll 被偏移 → 此断言转红。

func test_crime_consume_does_not_perturb_world_stream() -> void:
	# 基准：全新 rng 的 world 流首 roll。
	var rng_a := _rng(PROBE_SEED)
	var world_baseline := rng_a.stream("world").next_int(1, 10000)
	# 另一同 seed rng 先跑 roll_pursuit（触发掷骰，消费 crime 流），再取其 world 流首 roll。
	var rng_b := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", 8000), rng_b)
	assert_true(out is Dictionary and not (out as Dictionary).is_empty(), "前置：该场景确实触发（消费了 crime）")
	var world_after := rng_b.stream("world").next_int(1, 10000)
	assert_eq(world_after, world_baseline, "crime 消费不偏移 world 流（各流独立游标，per-system 隔离）")


# ---------- 9) fail-loud → null + push_error ----------
# 变异钉：去 is_valid 门 / player_tile 串校验 / tile 存在门 / law_heat 范围门 / world.tiles dict 门 →
#         对应 assert_null + assert_push_error 转红。

func test_fail_loud_wanted_bad_shape() -> void:
	# 负 wanted_points → is_valid 不过。
	var st := _state("wanted", 8000)
	(st["wanted"] as Dictionary)["wanted_points"] = -1
	assert_null(ClLawSim.roll_pursuit(st, _rng(PROBE_SEED)))
	assert_push_error("state.wanted 形状非法")


func test_fail_loud_wanted_non_dict() -> void:
	var st := _state("wanted", 8000)
	st["wanted"] = []
	assert_null(ClLawSim.roll_pursuit(st, _rng(PROBE_SEED)))
	assert_push_error("state.wanted 必须是 Dictionary")


func test_fail_loud_player_tile_non_string() -> void:
	var st := _state("kill_on_sight", 8000)
	st["player_tile"] = 42
	assert_null(ClLawSim.roll_pursuit(st, _rng(PROBE_SEED)))
	assert_push_error("state.player_tile 必须是非空字符串")


func test_fail_loud_player_tile_empty_string() -> void:
	var st := _state("kill_on_sight", 8000)
	st["player_tile"] = ""
	assert_null(ClLawSim.roll_pursuit(st, _rng(PROBE_SEED)))
	assert_push_error("state.player_tile 必须是非空字符串")


func test_fail_loud_player_tile_not_in_world_tiles() -> void:
	var st := _state("kill_on_sight", 8000)
	st["player_tile"] = "tile.qinghe.nonexistent"
	assert_null(ClLawSim.roll_pursuit(st, _rng(PROBE_SEED)))
	assert_push_error("不在 state.world.tiles")


func test_fail_loud_law_heat_out_of_range() -> void:
	assert_null(ClLawSim.roll_pursuit(_state("kill_on_sight", 20000), _rng(PROBE_SEED)))
	assert_push_error("law_heat 必须是")


func test_fail_loud_law_heat_non_int() -> void:
	assert_null(ClLawSim.roll_pursuit(_state("kill_on_sight", "500"), _rng(PROBE_SEED)))
	assert_push_error("law_heat 必须是")


func test_fail_loud_world_tiles_non_dict() -> void:
	var st := _state("kill_on_sight", 8000)
	(st["world"] as Dictionary)["tiles"] = []
	assert_null(ClLawSim.roll_pursuit(st, _rng(PROBE_SEED)))
	assert_push_error("state.world.tiles 必须是 Dictionary")


func test_fail_loud_no_stream_consumed() -> void:
	# fail-loud 发生在触 rng 之前 → 即便传入 rng 也不消费 crime 流。
	var rng := _rng(PROBE_SEED)
	assert_null(ClLawSim.roll_pursuit(_state("kill_on_sight", 20000), rng))
	assert_push_error("law_heat 必须是")
	assert_false(rng.snapshot_cursors().has("crime"), "fail-loud 不消费 crime 流")


# ---------- 10) 合法退化：wanted 缺失 / player_tile 缺失 → {}（无 error、无消费） ----------

func test_degenerate_missing_wanted() -> void:
	var rng := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit({"player_tile": TILE, "world": {"tiles": {TILE: {"law_heat": 8000}}}}, rng)
	assert_eq(out, {}, "wanted 缺失 = 无通缉合法退化 → {}")
	assert_false(rng.snapshot_cursors().has("crime"), "退化无消费")


func test_degenerate_missing_player_tile() -> void:
	var rng := _rng(PROBE_SEED)
	var st := {"world": {"tiles": {TILE: {"law_heat": 8000}}}, "wanted": _wanted("kill_on_sight")}
	var out: Variant = ClLawSim.roll_pursuit(st, rng)
	assert_eq(out, {}, "player_tile 缺失 = 无位置合法退化 → {}")
	assert_false(rng.snapshot_cursors().has("crime"), "退化无消费")


# ---------- 11) 不 mutate state（deep-copy 校验） ----------

func test_does_not_mutate_state_on_trigger() -> void:
	var st := _state("kill_on_sight", 8000)
	var before: Dictionary = st.duplicate(true)
	var out: Variant = ClLawSim.roll_pursuit(st, _rng(PROBE_SEED))
	assert_true(out is Dictionary and not (out as Dictionary).is_empty(), "前置：触发")
	assert_eq(st, before, "roll_pursuit 只读 state，不 mutate（deep-copy 校验）")


func test_does_not_mutate_state_on_gate() -> void:
	var st := _state("clean", 8000)
	var before: Dictionary = st.duplicate(true)
	ClLawSim.roll_pursuit(st, _rng(PROBE_SEED))
	assert_eq(st, before, "gate 路径同样不 mutate")


# ---------- 12) law_heat 缺键默认 0（区别于 present-但-越界的 fail-loud） ----------
# 变异钉：把缺键当 fail-loud（去掉 _read_player_tile_law_heat 的 `if not has("law_heat"): return 0`）→
#         此测试转 null → 红。

func test_law_heat_missing_key_defaults_zero() -> void:
	var rng := _rng(PROBE_SEED)
	var out: Variant = ClLawSim.roll_pursuit(_state("kill_on_sight", null), rng)  # tile 无 law_heat 键
	assert_eq(out, {}, "law_heat 缺键当 0 → chance 0 → {}（不 fail-loud，区别于越界）")
	assert_false(rng.snapshot_cursors().has("crime"), "缺键默认 0 → gate 前返回 → 零消费")


# ---------- TIER_PURSUIT_BASE drift 锁（同 test_wanted_state TIER_BASE_BOUNTY↔TIERS 先例，:416-421） ----------
# TIER_PURSUIT_BASE 是**第 4 张**必须与 ClWantedState.TIERS 同步的档位表（前 3：wanted_state 的
# TIER_THRESHOLDS / TIER_BASE_BOUNTY / registry）。缺此锁 → 日后给 wanted_tier 加档若漏改 TIER_PURSUIT_BASE，
# roll_pursuit 会对新档静默 base 0（`.get(tier, 0)` 兜底）→ 该档**永不被追捕**且无人察觉，正是 drift 锁纪律
# 要挡的静默退化。STATUS「不给 wanted_tier 加档位」的三处联改清单据此扩为四处。
# 变异钉：给 TIER_PURSUIT_BASE 删一档 / 加一个不在 TIERS 的档 → 此测试转红。

func test_tier_pursuit_base_covers_all_tiers() -> void:
	var base_keys: Array = ClLawSim.TIER_PURSUIT_BASE.keys()
	base_keys.sort()
	var tiers_sorted: Array = []
	for t in ClWantedState.TIERS:
		tiers_sorted.append(t)
	tiers_sorted.sort()
	assert_eq(base_keys, tiers_sorted, "TIER_PURSUIT_BASE 必须对每个 wanted_tier 档位有追捕烈度定义（drift 锁，同 TIER_BASE_BOUNTY↔TIERS）")
	# 各档 base ∈ [0, BASIS_POINTS_MAX]（万分比合法，保证 chance = base*law_heat/10000 不越界）。
	for t in ClWantedState.TIERS:
		var b: int = int(ClLawSim.TIER_PURSUIT_BASE[t])
		assert_true(b >= 0 and b <= ClLawSim.BASIS_POINTS_MAX, "TIER_PURSUIT_BASE['%s']=%d 须 ∈ [0,10000] 万分比" % [t, b])


# ---------- TIER_PURSUIT_ENC drift 锁（CL5：每个 base>0 档必须有 enc 映射；base==0 档不得有）----------
# roll_pursuit 只在 chance>0（⟹ base>0）时读 TIER_PURSUIT_ENC[tier]。若某 base>0 档缺 enc 映射，追捕会产空
# enc_id 让 seam 路由到不存在的触发器（roll_pursuit 内已加运行时 .get 兜底 fail-loud，本锁在测时守其对偶）。
# 变异钉：给 TIER_PURSUIT_ENC 删 wanted 键（但 TIER_PURSUIT_BASE[wanted]=3000>0）→ 此测试转红。

func test_tier_pursuit_enc_covers_all_pursuable_tiers() -> void:
	for t in ClWantedState.TIERS:
		var base: int = int(ClLawSim.TIER_PURSUIT_BASE[t])
		if base > 0:
			assert_true(ClLawSim.TIER_PURSUIT_ENC.has(t), "base>0 的档 '%s' 必须在 TIER_PURSUIT_ENC 有 enc 映射（否则追捕产空 enc_id）" % t)
			assert_false(String(ClLawSim.TIER_PURSUIT_ENC[t]).is_empty(), "TIER_PURSUIT_ENC['%s'] 须非空" % t)
		else:
			assert_false(ClLawSim.TIER_PURSUIT_ENC.has(t), "base==0 的档 '%s'（clean/suspect 永不追捕）不应在 TIER_PURSUIT_ENC" % t)
	# 所有映射值须是 enc.* ID（seam 目标格式）。
	for t in ClLawSim.TIER_PURSUIT_ENC:
		assert_true(String(ClLawSim.TIER_PURSUIT_ENC[t]).begins_with("enc."), "TIER_PURSUIT_ENC['%s'] 须是 enc.* ID" % t)


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(ClLawSim.new() is RefCounted)
