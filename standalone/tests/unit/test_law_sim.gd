extends GutTest
## ClLawSim.day_tick 单测（crime_law_lab CL4，确定性衰减部分）。覆盖：
##   1) 衰减正确（宽限期内不衰 / 达期后每天固定衰 / floor 0 / 现值已 0 跳过 / 宽限期边界 == grace 起衰）；
##   2) tier/bounty 降档重算（accumulated 保留、base 随档降）+ tier 不降但 points 变仍产 tier/bounty delta；
##   3) 只产 delta 不 mutate（deep-copy 校验）；
##   4) 确定性（同 state+day → 同 delta 序列）+ 零 RNG（不同 seed rng → 同 delta，证 rng 未消费）；
##   5) fail-loud（current_day 缺失/非整数 / wanted 非 dict）+ wanted 缺失按无通缉退化（空 delta）；
##   6) 端到端（CrimeLedger.commit 一串罪案 → 真 Reducer.apply → 跑 N 天 day_tick → wanted 衰减终值；
##      LawSim 只碰 wanted.wanted_points/wanted_tier/bounty，不碰 law_heat/last_crime_day/crimes/heat_by_faction）；
##   7) 结构约束（RefCounted）。

const GRACE := ClLawSim.WANTED_DECAY_GRACE_DAYS      # 10（一旬）
const PER_DAY := ClLawSim.WANTED_DECAY_PER_DAY       # 5


# 测试固定 CrimeDef（inline，与 seed 调参解耦——CL6 retune seed 不破本文件机械断言）。
func _crime_defs() -> Dictionary:
	return {
		"crime.murder": ClCrimeDef.from_dict({
			"id": "crime.murder", "wanted_delta": 100, "law_heat_delta": 3000, "bounty_delta": 500, "tags": ["murder"],
		}),
	}


# 直接构造 wanted 子树（绕过 CrimeLedger，便于精准喂 tier/bounty/last_crime_day 初值）。
func _wanted(points: int, tier: String, bounty: int, last_crime_day: int) -> Dictionary:
	return {
		"wanted_points": points,
		"wanted_tier": tier,
		"bounty": bounty,
		"heat_by_faction": {"faction.six_doors": points},
		"crimes": ["crime#000001"],
		"last_crime_day": last_crime_day,
	}


func _state(wanted: Variant, current_day: int) -> Dictionary:
	var s: Dictionary = {"current_day": current_day, "world": {"tiles": {"tile.qinghe.town": {"law_heat": 500}}}}
	if wanted != null:
		s["wanted"] = wanted
	return s


func _rng() -> RngService:
	return RngService.new(1)


func _find(deltas: Array, target_path: String) -> Variant:
	for d in deltas:
		if (d as WorldDelta).target_path == target_path:
			return d
	return null


# ---------- 衰减：宽限期门 ----------

func test_within_grace_no_decay() -> void:
	# last_crime_day 5，current_day 14 → gap 9 < 10（GRACE），不衰。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 5), 5 + GRACE - 1), _rng())
	assert_eq(deltas.size(), 0, "未达宽限期不产 delta（避空转）")


func test_grace_boundary_exact_decays() -> void:
	# gap == GRACE 即起衰（>= 判定）。last_crime_day 5，current_day 15 → gap 10 == 10。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 5), 5 + GRACE), _rng())
	var d: WorldDelta = _find(deltas, "wanted.wanted_points")
	assert_not_null(d, "gap == GRACE 恰起衰")
	assert_eq(d.value, 100 - PER_DAY)


func test_after_grace_decays_fixed_amount() -> void:
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE + 3), _rng())
	var d: WorldDelta = _find(deltas, "wanted.wanted_points")
	assert_not_null(d)
	assert_eq(d.op, "set")
	assert_eq(d.value, 100 - PER_DAY, "达宽限期后每天固定衰减 PER_DAY")


# ---------- 衰减：floor 0 / 已 0 跳过 ----------

func test_decay_floors_at_zero() -> void:
	# points = PER_DAY - 1（< 每日衰减量）→ floor 0，非负。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(PER_DAY - 1, "clean", 0, 0), GRACE), _rng())
	var d: WorldDelta = _find(deltas, "wanted.wanted_points")
	assert_not_null(d)
	assert_eq(d.value, 0, "衰减量 > 现值应 floor 于 0，非负")


func test_already_zero_produces_no_delta() -> void:
	# 现值已 0（无值可衰）→ 空 delta，即便 gap 远超宽限期。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(0, "clean", 0, 0), 100), _rng())
	assert_eq(deltas.size(), 0, "现值已 0 不应产空转 delta")


# ---------- tier/bounty 重算 ----------

func test_decay_downtiers_bounty_base_drops_accumulated_kept() -> void:
	# 100(wanted, bounty 600 = base100+acc500) → 衰 5 → 95(suspect)。
	# accumulated_from(wanted,600)=500 保留；bounty_for(suspect,500)=base0+500=500（base 随档降 100→0，acc 保留）。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), _rng())
	assert_eq(deltas.size(), 3, "points 真变 → 同批产 points+tier+bounty 三条")
	var tier_d: WorldDelta = _find(deltas, "wanted.wanted_tier")
	var bounty_d: WorldDelta = _find(deltas, "wanted.bounty")
	assert_eq(tier_d.value, "suspect", "tier_of(95)=suspect（降档）")
	assert_eq(bounty_d.value, 500, "base 随档降 100→0，accumulated 500 保留 → 600 降为 500")


func test_decay_same_tier_still_recalcs_tier_bounty() -> void:
	# 200(wanted, bounty 100 = base100+acc0) → 衰 5 → 195(仍 wanted)。tier 不降但 points 变，仍产 tier/bounty delta。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(200, "wanted", 100, 0), GRACE), _rng())
	assert_eq(deltas.size(), 3, "points 变即同批重写 tier/bounty（写入者纪律，即便值未变）")
	assert_eq((_find(deltas, "wanted.wanted_tier") as WorldDelta).value, "wanted", "195 仍 wanted")
	assert_eq((_find(deltas, "wanted.bounty") as WorldDelta).value, 100, "acc0 保留，base wanted 不变 → bounty 100")


func test_all_deltas_source_system_tagged() -> void:
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), _rng())
	for d in deltas:
		assert_eq((d as WorldDelta).source_system, ClLawSim.SOURCE_SYSTEM)


func test_deltas_are_plain_segment_paths() -> void:
	# wanted.* 是普通段（无点），target_path 无 '/' 包裹。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), _rng())
	assert_not_null(_find(deltas, "wanted.wanted_points"))
	assert_not_null(_find(deltas, "wanted.wanted_tier"))
	assert_not_null(_find(deltas, "wanted.bounty"))


func test_does_not_touch_law_heat() -> void:
	# law_heat 衰减是 WorldTick 的活，本 sim 不碰（不产任何 law_heat delta）。
	var deltas: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), _rng())
	for d in deltas:
		assert_false((d as WorldDelta).target_path.contains("law_heat"), "LawSim 不产 law_heat delta（留 WorldTick）")


# ---------- 只产 delta 不 mutate ----------

func test_day_tick_does_not_mutate_state() -> void:
	var state := _state(_wanted(100, "wanted", 600, 0), GRACE)
	var before: Dictionary = state.duplicate(true)
	var deltas: Variant = ClLawSim.day_tick(state, _rng())
	assert_not_null(deltas)
	assert_eq(state, before, "day_tick 只产 delta，不得 mutate 入参 state（deep-copy 校验）")


# ---------- 确定性 + 零 RNG ----------

func test_deterministic_same_inputs_same_deltas() -> void:
	var d1: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), _rng())
	var d2: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), _rng())
	assert_eq(d1.size(), d2.size())
	for i in range(d1.size()):
		assert_eq((d1[i] as WorldDelta).to_dict(), (d2[i] as WorldDelta).to_dict(),
			"同 state+day → 同 delta 序列（逐条逐字段）")


func test_zero_rng_output_independent_of_seed() -> void:
	# 不同 seed 的 rng → 完全相同 delta（证 day_tick 不消费 rng 流，衰减确定性零 RNG）。
	var d1: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), RngService.new(1))
	var d2: Array = ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 0), GRACE), RngService.new(999999))
	assert_eq(d1.size(), d2.size())
	for i in range(d1.size()):
		assert_eq((d1[i] as WorldDelta).to_dict(), (d2[i] as WorldDelta).to_dict(),
			"输出与 rng seed 无关 → rng 未被消费（零 RNG）")


# ---------- fail-loud ----------

func test_missing_current_day_rejected() -> void:
	assert_null(ClLawSim.day_tick({"wanted": _wanted(100, "wanted", 600, 0)}, _rng()))
	assert_push_error("current_day 必须是整数")


func test_non_int_current_day_rejected() -> void:
	assert_null(ClLawSim.day_tick({"current_day": "12", "wanted": _wanted(100, "wanted", 600, 0)}, _rng()))
	assert_push_error("current_day 必须是整数")


func test_non_dict_wanted_rejected() -> void:
	assert_null(ClLawSim.day_tick({"current_day": 20, "wanted": []}, _rng()))
	assert_push_error("state.wanted 必须是 Dictionary")


func test_missing_wanted_treated_as_no_wanted() -> void:
	# wanted 缺失 = 无通缉合法退化（空 delta，无 error）——同 WorldTick world 缺失按空世界处理。
	var deltas: Variant = ClLawSim.day_tick({"current_day": 20}, _rng())
	assert_not_null(deltas, "wanted 缺失是合法退化，非 fail-loud")
	assert_eq((deltas as Array).size(), 0, "无通缉 → 空 delta")


# ---------- codex cycle#3 Finding 2：wanted 存在但坏形状 → fail-loud（区分「无」与「坏」） ----------
# 变异钉：去掉 day_tick 里的 ClWantedState.is_valid 门 → 下列全部转失败（坏 wanted 被静默补默认后继续衰减）。

func _bad_wanted(mutate_key: String, bad_value: Variant) -> Dictionary:
	var w := _wanted(100, "wanted", 600, 0)
	w[mutate_key] = bad_value
	return w


func test_wanted_float_field_rejected() -> void:
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("wanted_points", 100.0), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_string_field_rejected() -> void:
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("wanted_points", "100"), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bool_field_rejected() -> void:
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("bounty", true), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_negative_field_rejected() -> void:
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("wanted_points", -1), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_illegal_tier_rejected() -> void:
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("wanted_tier", "fugitive"), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_illegal_heat_map_rejected() -> void:
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("heat_by_faction", {"faction.six_doors": -5}), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_crime_id_format_rejected() -> void:
	# crimes 元素非 crime#NNNNNN（Finding 3 的格式门经 is_valid 生效）→ fail-loud。
	assert_null(ClLawSim.day_tick(_state(_bad_wanted("crimes", ["not_a_crime_id"]), GRACE), _rng()))
	assert_push_error("state.wanted 形状非法")


# ---------- Finding 4：last_crime_day > current_day → fail-loud（未来锚点，避免衰减被无限冻结） ----------
# 变异钉：去掉 day_tick 里的 last_crime_day > current_day 门 → 转失败（差恒负、宽限期永不达、衰减静默冻结）。

func test_last_crime_day_after_current_day_rejected() -> void:
	# last_crime_day 50 > current_day 10 → 拒（否则 current_day-last_crime_day = -40 < GRACE 会静默冻结衰减）。
	assert_null(ClLawSim.day_tick(_state(_wanted(100, "wanted", 600, 50), 10), _rng()))
	assert_push_error("未来锚点")


# ---------- 端到端（CrimeLedger.commit → 真 Reducer.apply → N 天 day_tick） ----------

func _run_days(cur: Dictionary, from_day: int, to_day: int) -> Dictionary:
	# 模拟 WorldTick 推进 current_day（本测试手动），逐日跑 LawSim + Reducer。
	for d in range(from_day, to_day + 1):
		cur["current_day"] = d
		var deltas: Variant = ClLawSim.day_tick(cur, _rng())
		assert_not_null(deltas, "day_tick 于 day %d 不应 fail" % d)
		cur = Reducer.apply(cur, deltas)
		assert_not_null(cur, "Reducer 应干净施加 LawSim delta（day %d）" % d)
	return cur


func test_end_to_end_single_murder_decays_to_clean() -> void:
	# commit 一桩 murder（day 3）→ 跑至清零。宽限期从 last_crime_day=3 起，current_day>=13 起衰。
	var state := _state(ClWantedState.new_empty(), 3)
	var commit_deltas: Array = ClCrimeLedger.commit(
		state, ClCrimeEvent.from_dict({"instance_id": "crime#000001", "crime_id": "crime.murder", "tile_id": "tile.qinghe.town", "day": 3}), _crime_defs())
	var cur: Variant = Reducer.apply(state, commit_deltas)
	assert_eq(cur["wanted"]["wanted_points"], 100, "commit 后 murder 100 点")
	assert_eq(cur["wanted"]["wanted_tier"], "wanted")
	assert_eq(cur["wanted"]["bounty"], 600, "base(wanted)100 + acc500")

	# 宽限期内（day 4..12）不衰。
	cur = _run_days(cur, 4, 3 + GRACE - 1)   # 至 day 12
	assert_eq(cur["wanted"]["wanted_points"], 100, "宽限期内 points 不衰")
	assert_eq(cur["wanted"]["bounty"], 600, "宽限期内 bounty 不动")

	# 首个衰减日（day 13）：100→95 跨 wanted→suspect，bounty 600→500（base 降 100→0，acc 保留）。
	cur = _run_days(cur, 3 + GRACE, 3 + GRACE)   # day 13
	assert_eq(cur["wanted"]["wanted_points"], 95)
	assert_eq(cur["wanted"]["wanted_tier"], "suspect", "首衰即降档")
	assert_eq(cur["wanted"]["bounty"], 500, "降档 bounty 正确降（base 随档降、acc 保留）")

	# 续跑至清零（充裕天数）。
	cur = _run_days(cur, 3 + GRACE + 1, 60)
	assert_eq(cur["wanted"]["wanted_points"], 0, "充分蛰伏后 points 清零")
	assert_eq(cur["wanted"]["wanted_tier"], "clean", "tier_of(0)=clean")
	assert_eq(cur["wanted"]["bounty"], 500, "accumulated(500) 不随 points 衰（CL4 只降 tier-base，acc 归专门降险动作/二期）")

	# LawSim 只碰 wanted_points/wanted_tier/bounty——其余不动。
	assert_eq(cur["wanted"]["last_crime_day"], 3, "LawSim 不写 last_crime_day")
	assert_eq(cur["wanted"]["crimes"], ["crime#000001"], "LawSim 不动 crimes 台账")
	assert_eq(cur["wanted"]["heat_by_faction"]["faction.six_doors"], 100, "LawSim 不衰 heat_by_faction")
	assert_eq(cur["world"]["tiles"]["tile.qinghe.town"]["law_heat"], 3500, "LawSim 不碰 law_heat（500+3000，留 WorldTick 衰减）")
	assert_true(ClWantedState.is_valid(cur["wanted"]), "衰减终值仍是合法 wanted 形状")


func test_end_to_end_repeat_crime_resets_grace_clock() -> void:
	# 一串罪案：day 1 + day 5 两桩 murder → last_crime_day 重置为 5，宽限计时钟随最新罪案后移。
	var state := _state(ClWantedState.new_empty(), 1)
	var defs := _crime_defs()
	var d1: Array = ClCrimeLedger.commit(
		state, ClCrimeEvent.from_dict({"instance_id": "crime#000001", "crime_id": "crime.murder", "tile_id": "tile.qinghe.town", "day": 1}), defs)
	var cur: Variant = Reducer.apply(state, d1)
	cur["current_day"] = 5
	var d2: Array = ClCrimeLedger.commit(
		cur, ClCrimeEvent.from_dict({"instance_id": "crime#000002", "crime_id": "crime.murder", "tile_id": "tile.qinghe.town", "day": 5}), defs)
	cur = Reducer.apply(cur, d2)
	assert_eq(cur["wanted"]["wanted_points"], 200)
	assert_eq(cur["wanted"]["last_crime_day"], 5, "last_crime_day 重置为最新罪案日")

	# 宽限从 day 5 起：day 6..14（gap 1..9 < 10）不衰。
	cur = _run_days(cur, 6, 5 + GRACE - 1)   # 至 day 14
	assert_eq(cur["wanted"]["wanted_points"], 200, "宽限钟随最新罪案后移，day 14 仍不衰")

	# day 15（gap 10）起衰。
	cur = _run_days(cur, 5 + GRACE, 5 + GRACE)   # day 15
	assert_eq(cur["wanted"]["wanted_points"], 195, "最新罪案后满一旬起衰")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(ClLawSim.new() is RefCounted)
