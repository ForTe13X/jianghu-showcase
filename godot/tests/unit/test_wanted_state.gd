extends GutTest
## ClWantedState 单测（crime_law_lab CL2）。覆盖：
##   1) 归一化 + 默认填充 + whole-number-float 回收 + heat_by_faction canonical 排序 + 防御性拷贝；
##   2) is_valid 形状门（空 wanted 合法 + 拒绝面：未知键/缺字段/非整数/负值/tier 非法枚举/heat 键空·值非 int·负/crimes 非串）；
##   3) round-trip 稳定 + new_empty GOLDEN 形状冻结；
##   4) 派生纯函数 tier_of（单调阈值 + 边界）+ bounty_for（加性混合 + 各档 + 负 floor + 未知 tier）
##      + accumulated_from（bounty_for 的逆，CL3 落账机制：还原 + floor + 未知 tier + forward∘inverse 不变式）；
##   5) registry ↔ 代码 drift 门（TIERS ↔ rules[].id、TIER_THRESHOLDS ↔ rules[].min_points）。

const REGISTRY_PATH := "res://labs/crime_law_lab/data/registries/wanted_tier_registry.json"


func _full() -> Dictionary:
	return {
		"wanted_points": 150,
		"wanted_tier": "wanted",
		"bounty": 250,
		"heat_by_faction": {"faction.six_doors": 40},
		"crimes": ["crime#000001", "crime#000002"],
		"last_crime_day": 12,
	}


# ---------- 归一化 + 默认 ----------

func test_empty_from_dict_fills_defaults() -> void:
	var w := ClWantedState.from_dict({})
	assert_not_null(w)
	assert_eq(w.wanted_points, 0)
	assert_eq(w.wanted_tier, "clean")
	assert_eq(w.bounty, 0)
	assert_eq(w.heat_by_faction, {})
	assert_eq(w.crimes, [])
	assert_eq(w.last_crime_day, 0)


func test_full_load() -> void:
	var w := ClWantedState.from_dict(_full())
	assert_not_null(w)
	assert_eq(w.wanted_points, 150)
	assert_eq(w.wanted_tier, "wanted")
	assert_eq(w.bounty, 250)
	assert_eq(w.heat_by_faction, {"faction.six_doors": 40})
	assert_eq(w.crimes, ["crime#000001", "crime#000002"])
	assert_eq(w.last_crime_day, 12)


func test_whole_number_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int（含 heat_by_faction 值）。
	var w := ClWantedState.from_dict({
		"wanted_points": 150.0, "bounty": 250.0, "last_crime_day": 12.0,
		"heat_by_faction": {"faction.six_doors": 40.0},
	})
	assert_not_null(w)
	assert_eq(typeof(w.wanted_points), TYPE_INT)
	assert_eq(w.wanted_points, 150)
	assert_eq(typeof(w.bounty), TYPE_INT)
	assert_eq(typeof(w.last_crime_day), TYPE_INT)
	assert_eq(typeof(w.heat_by_faction["faction.six_doors"]), TYPE_INT)
	assert_eq(w.heat_by_faction["faction.six_doors"], 40)


func test_heat_by_faction_canonical_key_order() -> void:
	# 无序输入 → 按键字母序输出（canonical / golden 友好，同 resource_pools）。
	var w := ClWantedState.from_dict({
		"heat_by_faction": {"faction.six_doors": 3, "faction.black_wind": 1, "faction.jinyiwei": 2},
	})
	assert_not_null(w)
	assert_eq(w.to_dict()["heat_by_faction"].keys(),
		["faction.black_wind", "faction.jinyiwei", "faction.six_doors"])


func test_crimes_defensive_copy() -> void:
	var raw_crimes: Array = ["crime#000001"]
	var w := ClWantedState.from_dict({"crimes": raw_crimes})
	assert_not_null(w)
	raw_crimes.append("crime#000002")
	assert_eq(w.crimes, ["crime#000001"], "crimes 应为防御性拷贝")


# ---------- from_dict fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(ClWantedState.from_dict({"typo": 1}))
	assert_push_error("未知键")


func test_negative_wanted_points_rejected() -> void:
	assert_null(ClWantedState.from_dict({"wanted_points": -1}))
	assert_push_error("'wanted_points' 必须 >=")


func test_fractional_int_rejected() -> void:
	assert_null(ClWantedState.from_dict({"wanted_points": 1.5}))
	assert_push_error("'wanted_points' 必须是整数")


func test_bad_tier_enum_rejected() -> void:
	assert_null(ClWantedState.from_dict({"wanted_tier": "fugitive"}))
	assert_push_error("'wanted_tier' 必须")


func test_heat_value_negative_rejected() -> void:
	assert_null(ClWantedState.from_dict({"heat_by_faction": {"faction.six_doors": -1}}))
	assert_push_error("必须 >= 0")


func test_heat_value_non_int_rejected() -> void:
	assert_null(ClWantedState.from_dict({"heat_by_faction": {"faction.six_doors": "hot"}}))
	assert_push_error("必须是整数")


func test_heat_empty_key_rejected() -> void:
	assert_null(ClWantedState.from_dict({"heat_by_faction": {"": 1}}))
	assert_push_error("键必须是非空字符串")


func test_heat_not_dict_rejected() -> void:
	assert_null(ClWantedState.from_dict({"heat_by_faction": ["faction.six_doors"]}))
	assert_push_error("'heat_by_faction' 必须是 Dictionary")


func test_crimes_bad_element_rejected() -> void:
	assert_null(ClWantedState.from_dict({"crimes": ["crime#000001", 3]}))
	assert_push_error("'crimes' 元素必须是字符串")


func test_crimes_not_array_rejected() -> void:
	assert_null(ClWantedState.from_dict({"crimes": "crime#000001"}))
	assert_push_error("'crimes' 必须是数组")


# ---------- codex cycle#3 Finding 3：crimes 元素 crime#NNNNNN 格式门（存档加载第二道门） ----------
# 变异钉：去掉 _crime_id_array / is_valid 里的 ClIdFormat 格式门 → 下列全部转失败（坏格式台账 ID 被静默接受）。

func test_from_dict_crimes_bad_format_rejected() -> void:
	assert_null(ClWantedState.from_dict({"crimes": ["crime#000001", "not_a_crime_id"]}))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_from_dict_crimes_five_digit_rejected() -> void:
	assert_null(ClWantedState.from_dict({"crimes": ["crime#12345"]}))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_is_valid_rejects_bad_crime_format() -> void:
	var d := _full()
	d["crimes"] = ["crime#000001", "crime#abc"]   # 第二个格式非法
	assert_false(ClWantedState.is_valid(d), "is_valid 也校验 crime#NNNNNN 格式（不只查是字符串）")


func test_valid_crime_ids_still_accepted() -> void:
	# 正常路径不动：合法 crime#NNNNNN 台账仍全部接受（from_dict + is_valid）。
	var w := ClWantedState.from_dict(_full())
	assert_not_null(w)
	assert_eq(w.crimes, ["crime#000001", "crime#000002"])
	assert_true(ClWantedState.is_valid(_full()))


func test_from_json_string_bad_top_level() -> void:
	assert_null(ClWantedState.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- is_valid 形状门 ----------

func test_new_empty_is_valid() -> void:
	assert_true(ClWantedState.is_valid(ClWantedState.new_empty()), "空 wanted（new_game 播种）必须合法")


func test_full_dict_is_valid() -> void:
	assert_true(ClWantedState.is_valid(_full()))


func test_is_valid_rejects_non_dict() -> void:
	assert_false(ClWantedState.is_valid(42))
	assert_false(ClWantedState.is_valid(["wanted_points"]))


func test_is_valid_rejects_unknown_key() -> void:
	var d := _full()
	d["typo"] = 1
	assert_false(ClWantedState.is_valid(d))


func test_is_valid_rejects_missing_key() -> void:
	var d := _full()
	d.erase("bounty")
	assert_false(ClWantedState.is_valid(d))


func test_is_valid_rejects_non_int() -> void:
	# is_valid 是 strict shape gate：要求已 canonical 的 TYPE_INT（whole-float 回收是 from_dict 的活）。
	var d := _full()
	d["wanted_points"] = 150.0
	assert_false(ClWantedState.is_valid(d), "is_valid 要求 strict TYPE_INT，不接受 whole-float")


func test_is_valid_rejects_negative_int() -> void:
	var d := _full()
	d["wanted_points"] = -1
	assert_false(ClWantedState.is_valid(d))


func test_is_valid_rejects_bad_tier() -> void:
	var d := _full()
	d["wanted_tier"] = "fugitive"
	assert_false(ClWantedState.is_valid(d))


func test_is_valid_rejects_bad_heat_value() -> void:
	var d := _full()
	d["heat_by_faction"] = {"faction.six_doors": -1}
	assert_false(ClWantedState.is_valid(d))
	var d2 := _full()
	d2["heat_by_faction"] = {"faction.six_doors": 40.0}
	assert_false(ClWantedState.is_valid(d2), "is_valid 要求 heat 值 strict TYPE_INT")


func test_is_valid_rejects_empty_heat_key() -> void:
	var d := _full()
	d["heat_by_faction"] = {"": 1}
	assert_false(ClWantedState.is_valid(d))


func test_is_valid_rejects_bad_crime_element() -> void:
	var d := _full()
	d["crimes"] = ["crime#000001", 3]
	assert_false(ClWantedState.is_valid(d))


func test_is_valid_does_not_enforce_derived_consistency() -> void:
	# **设计边界**：is_valid 只管 shape + 枚举成员，不校验 tier == tier_of(points)（一致性靠写入者纪律，
	# 见类注释「派生纪律」）。points=150 但 tier="clean" 形状合法（虽语义不一致）——刻意不在 shape 门耦合阈值表。
	var d := _full()
	d["wanted_tier"] = "clean"
	assert_true(ClWantedState.is_valid(d), "is_valid 不校验派生一致性（shape-only）")


# ---------- round-trip / golden ----------

func test_new_empty_golden_shape() -> void:
	# 钉死 new_empty 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	assert_eq(ClWantedState.new_empty(), {
		"wanted_points": 0, "wanted_tier": "clean", "bounty": 0,
		"heat_by_faction": {}, "crimes": [], "last_crime_day": 0,
	}, "ClWantedState.new_empty 形状/默认漂移")


func test_round_trip_stable() -> void:
	var w := ClWantedState.from_dict(_full())
	var w2 := ClWantedState.from_dict(w.to_dict())
	assert_eq(w2.to_dict(), w.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_new_empty_round_trips() -> void:
	var w := ClWantedState.from_dict(ClWantedState.new_empty())
	assert_not_null(w)
	assert_eq(w.to_dict(), ClWantedState.new_empty(), "new_empty 经 loader round-trip 稳定")


# ---------- 派生：tier_of（单调阈值） ----------

func test_tier_of_boundaries() -> void:
	assert_eq(ClWantedState.tier_of(0), "clean")
	assert_eq(ClWantedState.tier_of(29), "clean")
	assert_eq(ClWantedState.tier_of(30), "suspect", "边界含下界")
	assert_eq(ClWantedState.tier_of(99), "suspect")
	assert_eq(ClWantedState.tier_of(100), "wanted")
	assert_eq(ClWantedState.tier_of(299), "wanted")
	assert_eq(ClWantedState.tier_of(300), "notorious")
	assert_eq(ClWantedState.tier_of(799), "notorious")
	assert_eq(ClWantedState.tier_of(800), "kill_on_sight")
	assert_eq(ClWantedState.tier_of(1000000), "kill_on_sight", "无上界")


func test_tier_of_negative_degrades_to_clean() -> void:
	# points < 0 不应发生（>=0 契约），退化输入兜底 clean 不崩。
	assert_eq(ClWantedState.tier_of(-5), "clean")


func test_tier_of_monotonic() -> void:
	# 同 points → 同 tier（确定性）+ 档位序单调不降。
	var last_rank := -1
	for p in range(0, 1000):
		var tier: String = ClWantedState.tier_of(p)
		var rank: int = ClWantedState.TIERS.find(tier)
		assert_true(rank >= last_rank, "tier_of 应随 points 单调不降（p=%d → %s rank %d < %d）" % [p, tier, rank, last_rank])
		last_rank = rank


# ---------- 派生：bounty_for（加性混合） ----------

func test_bounty_for_additive_model() -> void:
	# bounty = TIER_BASE_BOUNTY[tier] + accumulated。
	assert_eq(ClWantedState.bounty_for("clean", 0), 0)
	assert_eq(ClWantedState.bounty_for("clean", 50), 50, "clean 无常备赏，纯累加")
	assert_eq(ClWantedState.bounty_for("suspect", 50), 50, "suspect 无常备赏")
	assert_eq(ClWantedState.bounty_for("wanted", 0), 100, "wanted 常备赏 100")
	assert_eq(ClWantedState.bounty_for("wanted", 50), 150, "100 常备 + 50 累加")
	assert_eq(ClWantedState.bounty_for("notorious", 300), 800, "500 常备 + 300 累加")
	assert_eq(ClWantedState.bounty_for("kill_on_sight", 0), 2000)


func test_bounty_for_negative_accumulated_floored() -> void:
	assert_eq(ClWantedState.bounty_for("clean", -5), 0, "负累加 floor 0")
	assert_eq(ClWantedState.bounty_for("wanted", -5), 100, "负累加 floor 0，仍加常备赏")


func test_bounty_for_unknown_tier() -> void:
	assert_eq(ClWantedState.bounty_for("bogus", 40), 40, "未知档位降级为纯累加（非负）")
	assert_push_error("未知档位")


func test_bounty_for_monotonic_in_tier() -> void:
	# 固定 accumulated，档位越高 bounty 不降。
	var last := -1
	for tier in ClWantedState.TIERS:
		var b: int = ClWantedState.bounty_for(tier, 100)
		assert_true(b >= last, "bounty_for 应随档位单调不降")
		last = b


# ---------- 派生：accumulated_from（bounty_for 的逆；CL3 落账机制） ----------

func test_accumulated_from_recovers_accumulated() -> void:
	# accumulated = bounty − base[tier]。
	assert_eq(ClWantedState.accumulated_from("clean", 0), 0)
	assert_eq(ClWantedState.accumulated_from("clean", 50), 50, "clean base 0 → 纯累加")
	assert_eq(ClWantedState.accumulated_from("wanted", 600), 500, "600 − base(100) = 500")
	assert_eq(ClWantedState.accumulated_from("notorious", 2000), 1500, "2000 − base(500) = 1500")


func test_accumulated_from_floors_at_zero() -> void:
	# bounty < base[tier]（退化输入）→ floor 0，不产生负 accumulated。
	assert_eq(ClWantedState.accumulated_from("kill_on_sight", 0), 0, "0 − base(2000) → floor 0")


func test_accumulated_from_unknown_tier() -> void:
	assert_eq(ClWantedState.accumulated_from("bogus", 300), 300, "未知档位降级为 max(0,bounty)")
	assert_push_error("未知档位")


func test_bounty_for_accumulated_from_round_trip() -> void:
	# 不变式：bounty_for(t, accumulated_from(t, b)) == b（当 b >= base[t]）。CL3 落账正确性的核心保证。
	for tier in ClWantedState.TIERS:
		var base: int = int(ClWantedState.TIER_BASE_BOUNTY[tier])
		for b in [base, base + 1, base + 250, base + 5000]:
			assert_eq(ClWantedState.bounty_for(tier, ClWantedState.accumulated_from(tier, b)), b,
				"forward∘inverse 应还原 bounty（tier=%s, b=%d）" % [tier, b])


# ---------- codex cycle#3 Finding 1：bounty_for_checked（防溢出版；CrimeLedger 边界 fail-loud 用） ----------
# 变异钉：去掉 bounty_for_checked 的溢出守卫 → test_bounty_for_checked_overflow 转失败（静默溢出为负）。

func test_bounty_for_checked_matches_bounty_for_on_normal_path() -> void:
	# normal 路径逐位一致于 bounty_for（accumulated 远小于 INT64_MAX）。
	for tier in ClWantedState.TIERS:
		for acc in [0, 50, 100, 5000]:
			assert_eq(ClWantedState.bounty_for_checked(tier, acc), ClWantedState.bounty_for(tier, acc),
				"bounty_for_checked 正常路径应逐位一致于 bounty_for（tier=%s, acc=%d）" % [tier, acc])


func test_bounty_for_checked_overflow_returns_null() -> void:
	# base + accumulated 溢出 INT64（wanted base 100 + near-max accumulated）→ null（fail-loud）。
	assert_null(ClWantedState.bounty_for_checked("wanted", ClWantedState.INT64_MAX - 10))
	assert_push_error("bounty 溢出")


func test_bounty_for_checked_at_max_no_overflow() -> void:
	# clean base 0 + INT64_MAX 恰不溢出 → INT64_MAX（不为负）。
	assert_eq(ClWantedState.bounty_for_checked("clean", ClWantedState.INT64_MAX), ClWantedState.INT64_MAX)


func test_bounty_for_checked_unknown_tier() -> void:
	# 未知 tier 非溢出情形 → 降级 max(0, accumulated)（int，非 null）。
	assert_eq(ClWantedState.bounty_for_checked("bogus", 40), 40)
	assert_push_error("未知档位")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(ClWantedState.new() is RefCounted)


# ---------- registry ↔ 代码 drift 门 ----------

func test_registry_matches_code() -> void:
	assert_true(FileAccess.file_exists(REGISTRY_PATH), "wanted_tier registry 应存在：%s" % REGISTRY_PATH)
	var reg: Variant = JSON.parse_string(FileAccess.get_file_as_string(REGISTRY_PATH))
	assert_eq(typeof(reg), TYPE_DICTIONARY, "registry 应为 JSON 对象")

	# rules[].id ↔ TIERS（顺序 = 严重度递增，逐项一致）。
	var reg_ids: Array = []
	var reg_min: Array = []
	for r in reg["rules"]:
		reg_ids.append(r["id"])
		reg_min.append(int(r["min_points"]))

	var code_tiers: Array = []
	var code_min: Array = []
	for entry in ClWantedState.TIER_THRESHOLDS:
		code_tiers.append(String(entry[0]))
		code_min.append(int(entry[1]))

	assert_eq(reg_ids, code_tiers, "registry rules[].id 必须与 ClWantedState.TIER_THRESHOLDS 档位逐项一致（含顺序）")
	assert_eq(reg_min, code_min, "registry rules[].min_points 必须与 ClWantedState.TIER_THRESHOLDS 阈值逐项一致")

	# TIERS 与 TIER_THRESHOLDS 自洽（同一档位集合，同序）。
	var tiers_array: Array = []
	for t in ClWantedState.TIERS:
		tiers_array.append(t)
	assert_eq(tiers_array, code_tiers, "TIERS 必须与 TIER_THRESHOLDS 档位序一致")

	# TIER_BASE_BOUNTY 键集合 == 档位集合（bounty_for 对每档均有定义）。
	var base_keys: Array = ClWantedState.TIER_BASE_BOUNTY.keys()
	base_keys.sort()
	var tiers_sorted: Array = tiers_array.duplicate()
	tiers_sorted.sort()
	assert_eq(base_keys, tiers_sorted, "TIER_BASE_BOUNTY 必须对每个档位有常备赏定义")
