extends GutTest
## ClCrimeLedger.commit 单测（crime_law_lab CL3）。覆盖：
##   1) 6 步 delta 正确（target_path 含点 ID 包裹 / op / 预算终值）；
##   2) law_heat 抬升 op:set 预 clamp ≤10000（不用 add）；
##   3) tier/bounty 重算（新 points 派生 + accumulated 加性落账，含跨档 base 跳变）；
##   4) 只产 delta 不 mutate（deep-copy 校验 commit 不改入参 state）；
##   5) 确定性（同 state+event+defs → 同 delta 序列，零 RNG）；
##   6) fail-loud 拒绝面（wanted 缺失/非 dict / crime_id 未知或非 ClCrimeDef / world·tiles 非 dict / tile 不存在）；
##   7) 端到端（commit → 真 Reducer.apply → wanted_points/tier/bounty/law_heat/heat/crimes/last_crime_day 终值 + 原 state 不变 + is_valid）；
##   8) 真 seed murder 内容端到端（不硬编码调参数值）。

# 测试固定 CrimeDef（inline，与 seed 调参解耦——CL6 retune seed 不破本文件的机械断言）。
# murder：wanted_delta 100 / law_heat_delta 3000 / bounty_delta 500（严重罪）。
# theft ：wanted_delta 10  / law_heat_delta 300  / bounty_delta 20 （轻罪）。
func _crime_defs() -> Dictionary:
	return {
		"crime.murder": ClCrimeDef.from_dict({
			"id": "crime.murder", "wanted_delta": 100, "law_heat_delta": 3000, "bounty_delta": 500, "tags": ["murder"],
		}),
		"crime.theft": ClCrimeDef.from_dict({
			"id": "crime.theft", "wanted_delta": 10, "law_heat_delta": 300, "bounty_delta": 20, "tags": ["theft"],
		}),
	}


func _state(law_heat: int = 500) -> Dictionary:
	# 空 wanted 子树（new_game 播种形状）+ 单 tile world。current_day=100 ≥ 所有测试用 event.day（3/42/1/2），
	# 使 Finding 4「拒未来罪案」门放行正常路径（future 门 = event.day > current_day）。
	return {
		"current_day": 100,
		"wanted": ClWantedState.new_empty(),
		"world": {"tiles": {"tile.qinghe.town": {"law_heat": law_heat}}},
	}


func _event(overrides: Dictionary = {}) -> ClCrimeEvent:
	var raw: Dictionary = {
		"instance_id": "crime#000001", "crime_id": "crime.murder", "tile_id": "tile.qinghe.town", "day": 3,
	}
	for k in overrides:
		raw[k] = overrides[k]
	return ClCrimeEvent.from_dict(raw)


func _find(deltas: Array, target_path: String) -> Variant:
	for d in deltas:
		if (d as WorldDelta).target_path == target_path:
			return d
	return null


# ---------- 6 步 delta 正确 ----------

func test_produces_seven_deltas() -> void:
	var deltas: Variant = ClCrimeLedger.commit(_state(), _event(), _crime_defs())
	assert_not_null(deltas)
	assert_eq((deltas as Array).size(), 7, "6 步产 7 条 delta（tier/bounty 各一条）")


func test_wanted_points_delta() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event(), _crime_defs())
	var d: WorldDelta = _find(deltas, "wanted.wanted_points")
	assert_not_null(d)
	assert_eq(d.op, "set")
	assert_eq(d.value, 100, "0 + murder.wanted_delta(100)")


func test_law_heat_delta_wrapped_path_and_value() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(500), _event(), _crime_defs())
	var d: WorldDelta = _find(deltas, "world.tiles./tile.qinghe.town/.law_heat")
	assert_not_null(d, "含点 tile ID 须 join_segments 包裹为 /tile.qinghe.town/")
	assert_eq(d.op, "set", "law_heat 抬升用 set 不用 add（预算 clamp）")
	assert_eq(d.value, 3500, "500 + murder.law_heat_delta(3000)")


func test_heat_by_faction_default_six_doors() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event(), _crime_defs())
	var d: WorldDelta = _find(deltas, "wanted.heat_by_faction./faction.six_doors/")
	assert_not_null(d, "默认受害势力 faction.six_doors（含点 ID 包裹）")
	assert_eq(d.op, "set")
	assert_eq(d.value, 100, "0 + murder.wanted_delta(100) 作记仇增量")


func test_heat_by_faction_victim_override() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event({"victim_faction": "faction.black_wind"}), _crime_defs())
	assert_not_null(_find(deltas, "wanted.heat_by_faction./faction.black_wind/"), "victim_faction 覆盖默认")
	assert_null(_find(deltas, "wanted.heat_by_faction./faction.six_doors/"))


func test_crimes_append_delta() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event({"instance_id": "crime#000099"}), _crime_defs())
	var d: WorldDelta = _find(deltas, "wanted.crimes")
	assert_not_null(d)
	assert_eq(d.op, "append")
	assert_eq(d.value, "crime#000099")


## codex#3 finding 1：instance_id 唯一性（结算层强制）——event.instance_id 已在 wanted.crimes 台账 → fail-loud。
## 变异钉：去掉 commit 里的台账 has(instance_id) 检查 → 本测试 assert_null 转红（重复实例悄悄落台账）。
func test_rejects_duplicate_instance_id() -> void:
	var s := _state()
	(s["wanted"] as Dictionary)["crimes"] = ["crime#000001"]   # 台账已含默认 event 的 instance_id
	assert_null(ClCrimeLedger.commit(s, _event(), _crime_defs()), "instance_id crime#000001 已在台账 → 拒")
	assert_push_error("已在 wanted.crimes 台账")
	# 对照：不同 instance_id 正常 commit（唯一性门不误杀新罪案）。
	assert_not_null(ClCrimeLedger.commit(s, _event({"instance_id": "crime#000002"}), _crime_defs()),
		"未在台账的 instance_id → 正常 commit")


func test_tier_and_bounty_recalc_deltas() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event(), _crime_defs())
	var tier_d: WorldDelta = _find(deltas, "wanted.wanted_tier")
	var bounty_d: WorldDelta = _find(deltas, "wanted.bounty")
	assert_not_null(tier_d)
	assert_not_null(bounty_d)
	assert_eq(tier_d.op, "set")
	assert_eq(tier_d.value, "wanted", "tier_of(100) = wanted")
	assert_eq(bounty_d.op, "set")
	# accumulated' = accumulated_from(clean, 0)(=0) + murder.bounty_delta(500) = 500；bounty_for(wanted,500)=100+500=600。
	assert_eq(bounty_d.value, 600, "wanted 常备赏 100 + 累加 500")


func test_last_crime_day_delta() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event({"day": 42}), _crime_defs())
	var d: WorldDelta = _find(deltas, "wanted.last_crime_day")
	assert_not_null(d)
	assert_eq(d.op, "set")
	assert_eq(d.value, 42)


func test_all_deltas_source_system_tagged() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(), _event(), _crime_defs())
	for d in deltas:
		assert_eq((d as WorldDelta).source_system, ClCrimeLedger.SOURCE_SYSTEM)


# ---------- law_heat 预 clamp ----------

func test_law_heat_clamped_at_max() -> void:
	# 8000 + murder(3000) = 11000 → clamp 10000（预算 clamp，非溢出）。
	var deltas: Array = ClCrimeLedger.commit(_state(8000), _event(), _crime_defs())
	var d: WorldDelta = _find(deltas, "world.tiles./tile.qinghe.town/.law_heat")
	assert_eq(d.value, 10000, "旧值+delta 超万分比上界 → 预算 clamp 10000")


func test_law_heat_at_exact_bound() -> void:
	var deltas: Array = ClCrimeLedger.commit(_state(7000), _event(), _crime_defs())
	var d: WorldDelta = _find(deltas, "world.tiles./tile.qinghe.town/.law_heat")
	assert_eq(d.value, 10000, "7000 + 3000 = 10000 恰达上界")


func test_law_heat_missing_key_treated_as_zero() -> void:
	# tile 无 law_heat 键 → 视作 0；set delta 会新建叶子。
	var state: Dictionary = {
		"current_day": 100,
		"wanted": ClWantedState.new_empty(),
		"world": {"tiles": {"tile.qinghe.town": {}}},
	}
	var deltas: Array = ClCrimeLedger.commit(state, _event(), _crime_defs())
	var d: WorldDelta = _find(deltas, "world.tiles./tile.qinghe.town/.law_heat")
	assert_eq(d.value, 3000, "0 + murder.law_heat_delta(3000)")


# ---------- 只产 delta 不 mutate ----------

func test_commit_does_not_mutate_state() -> void:
	var state := _state(500)
	var before: Dictionary = state.duplicate(true)
	var deltas: Variant = ClCrimeLedger.commit(state, _event(), _crime_defs())
	assert_not_null(deltas)
	assert_eq(state, before, "commit 只产 delta，不得 mutate 入参 state（deep-copy 校验）")


# ---------- 确定性 ----------

func test_deterministic_same_inputs_same_deltas() -> void:
	var s1 := _state(500)
	var s2 := _state(500)
	var d1: Array = ClCrimeLedger.commit(s1, _event(), _crime_defs())
	var d2: Array = ClCrimeLedger.commit(s2, _event(), _crime_defs())
	assert_eq(d1.size(), d2.size())
	for i in range(d1.size()):
		assert_eq((d1[i] as WorldDelta).to_dict(), (d2[i] as WorldDelta).to_dict(),
			"同 state+event+defs → 同 delta 序列（逐条逐字段，零 RNG）")


# ---------- fail-loud ----------

func test_null_event_rejected() -> void:
	assert_null(ClCrimeLedger.commit(_state(), null, _crime_defs()))
	assert_push_error("event 不得为 null")


func test_missing_wanted_rejected() -> void:
	var state: Dictionary = {"world": {"tiles": {"tile.qinghe.town": {"law_heat": 0}}}}
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("state.wanted 缺失")


func test_non_dict_wanted_rejected() -> void:
	var state: Dictionary = {"wanted": [], "world": {"tiles": {"tile.qinghe.town": {"law_heat": 0}}}}
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("state.wanted 必须是 Dictionary")


func test_unknown_crime_id_rejected() -> void:
	assert_null(ClCrimeLedger.commit(_state(), _event({"crime_id": "crime.arson"}), _crime_defs()))
	assert_push_error("不在 crime_defs")


func test_crime_def_wrong_type_rejected() -> void:
	var defs: Dictionary = {"crime.murder": {"wanted_delta": 100}}   # 裸 dict 非 ClCrimeDef
	assert_null(ClCrimeLedger.commit(_state(), _event(), defs))
	assert_push_error("必须是 ClCrimeDef")


func test_non_dict_world_rejected() -> void:
	var state: Dictionary = {"wanted": ClWantedState.new_empty(), "world": []}
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("state.world 必须是 Dictionary")


func test_non_dict_tiles_rejected() -> void:
	var state: Dictionary = {"wanted": ClWantedState.new_empty(), "world": {"tiles": []}}
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("state.world.tiles 必须是 Dictionary")


func test_tile_not_found_rejected() -> void:
	assert_null(ClCrimeLedger.commit(_state(), _event({"tile_id": "tile.qinghe.nowhere"}), _crime_defs()))
	assert_push_error("不在 state.world.tiles")


# ---------- 端到端（commit → 真 Reducer.apply → 终值） ----------

func test_end_to_end_murder_via_reducer() -> void:
	var state := _state(500)
	var deltas: Array = ClCrimeLedger.commit(state, _event({"instance_id": "crime#000001", "day": 3}), _crime_defs())
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state, "6 步 delta 应被真 Reducer 干净施加")

	var w: Dictionary = new_state["wanted"]
	assert_eq(w["wanted_points"], 100, "0 + 100")
	assert_eq(w["wanted_tier"], "wanted", "tier_of(100)")
	assert_eq(w["bounty"], 600, "base(wanted)=100 + 累加 500")
	assert_eq(w["heat_by_faction"]["faction.six_doors"], 100)
	assert_eq(w["crimes"], ["crime#000001"])
	assert_eq(w["last_crime_day"], 3)
	assert_eq(new_state["world"]["tiles"]["tile.qinghe.town"]["law_heat"], 3500, "500 + 3000")

	# 施加后 wanted 子树仍是合法形状（写入者同批重算派生保持 canonical）。
	assert_true(ClWantedState.is_valid(w), "施加后 wanted 子树 shape 合法")

	# 原 state 不变（commit 不 mutate + Reducer 深拷贝——ADR-0002 #1）。
	assert_eq(state["wanted"]["wanted_points"], 0)
	assert_eq(state["wanted"]["bounty"], 0)
	assert_eq(state["world"]["tiles"]["tile.qinghe.town"]["law_heat"], 500)


func test_end_to_end_two_commits_accumulate() -> void:
	# 两次 murder：验 accumulated 跨 commit 正确还原（不重复计 base）+ 跨档 base 跳变。
	var state := _state(0)
	var defs := _crime_defs()

	var d1: Array = ClCrimeLedger.commit(state, _event({"instance_id": "crime#000001", "day": 1}), defs)
	var s1: Variant = Reducer.apply(state, d1)
	# 一次 murder：points 100 → wanted；bounty 100+500=600。
	assert_eq(s1["wanted"]["wanted_points"], 100)
	assert_eq(s1["wanted"]["wanted_tier"], "wanted")
	assert_eq(s1["wanted"]["bounty"], 600)

	var d2: Array = ClCrimeLedger.commit(s1, _event({"instance_id": "crime#000002", "day": 2}), defs)
	var s2: Variant = Reducer.apply(s1, d2)
	# 两次 murder：points 200（仍 wanted，<300）。
	# accumulated_from(wanted, 600) = 600 - 100 = 500（正确还原上次累加，不含 base）；+500 = 1000。
	# bounty_for(wanted, 1000) = 100 + 1000 = 1100。
	assert_eq(s2["wanted"]["wanted_points"], 200)
	assert_eq(s2["wanted"]["wanted_tier"], "wanted")
	assert_eq(s2["wanted"]["bounty"], 1100, "accumulated 跨 commit 正确还原（不重复计 base）")
	assert_eq(s2["wanted"]["heat_by_faction"]["faction.six_doors"], 200)
	assert_eq(s2["wanted"]["crimes"], ["crime#000001", "crime#000002"])


func test_end_to_end_tier_base_jump() -> void:
	# 三次 murder → points 300 跨入 notorious（base 100→500），accumulated 保留。
	var state := _state(0)
	var defs := _crime_defs()
	var cur: Variant = state
	for i in range(3):
		var deltas: Array = ClCrimeLedger.commit(cur, _event({"instance_id": "crime#00000%d" % (i + 1), "day": i + 1}), defs)
		cur = Reducer.apply(cur, deltas)
	assert_eq(cur["wanted"]["wanted_points"], 300)
	assert_eq(cur["wanted"]["wanted_tier"], "notorious", "tier_of(300)")
	# accumulated 累到 1500；bounty_for(notorious, 1500) = base(500) + 1500 = 2000。
	assert_eq(cur["wanted"]["bounty"], 2000, "跨档 base 跳变 100→500，accumulated(1500) 保留")


# ---------- 真 seed murder 内容端到端（不硬编码调参数值） ----------

func test_real_seed_murder_commits_and_applies() -> void:
	var murder := ClCrimeDef.from_json_string(
		FileAccess.get_file_as_string("res://labs/crime_law_lab/data/crimes/murder.json"))
	assert_not_null(murder, "seed murder.json 应加载")
	var defs: Dictionary = {"crime.murder": murder}
	var state := _state(0)
	var deltas: Array = ClCrimeLedger.commit(state, _event(), defs)
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	# 用 loaded def 的字段推断期望值（随 CL6 retune 自适应，不硬编码）。
	assert_eq(new_state["wanted"]["wanted_points"], murder.wanted_delta)
	assert_eq(new_state["world"]["tiles"]["tile.qinghe.town"]["law_heat"], min(10000, murder.law_heat_delta))
	assert_eq(new_state["wanted"]["wanted_tier"], ClWantedState.tier_of(murder.wanted_delta))


# ---------- codex cycle#3 Finding 2：wanted 坏形状绕过 is_valid → fail-loud ----------
# 变异钉：去掉 commit 里的 ClWantedState.is_valid 门 → 下列全部转绿失败（坏 wanted 被静默补默认）。

func _state_with_wanted(wanted: Variant) -> Dictionary:
	return {
		"current_day": 100,
		"wanted": wanted,
		"world": {"tiles": {"tile.qinghe.town": {"law_heat": 500}}},
	}


func test_wanted_bad_shape_float_field_rejected() -> void:
	var w := ClWantedState.new_empty()
	w["wanted_points"] = 10.0   # 非 strict TYPE_INT（is_valid 拒 whole-float）
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_shape_string_field_rejected() -> void:
	var w := ClWantedState.new_empty()
	w["wanted_points"] = "10"
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_shape_bool_field_rejected() -> void:
	var w := ClWantedState.new_empty()
	w["bounty"] = true
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_shape_negative_field_rejected() -> void:
	var w := ClWantedState.new_empty()
	w["wanted_points"] = -1
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_shape_illegal_tier_rejected() -> void:
	var w := ClWantedState.new_empty()
	w["wanted_tier"] = "fugitive"
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_shape_illegal_heat_map_rejected() -> void:
	var w := ClWantedState.new_empty()
	w["heat_by_faction"] = {"faction.six_doors": -5}   # 负记仇度，is_valid 拒
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


func test_wanted_bad_shape_missing_field_rejected() -> void:
	var w := ClWantedState.new_empty()
	w.erase("crimes")
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("state.wanted 形状非法")


# ---------- Finding 2：tile law_heat 严格 TYPE_INT ∈[0,10000]（不静默当 0 兜底） ----------

func test_tile_law_heat_non_int_rejected() -> void:
	var state := _state()
	state["world"]["tiles"]["tile.qinghe.town"]["law_heat"] = "500"
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("law_heat 必须是 [0,10000] 的整数")


func test_tile_law_heat_out_of_range_rejected() -> void:
	# 10001 > 万分比上界 → fail-loud（corrupt 世界状态，不当 0 兜底）。
	var state := _state()
	state["world"]["tiles"]["tile.qinghe.town"]["law_heat"] = 10001
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("law_heat 必须是 [0,10000] 的整数")


func test_tile_law_heat_negative_rejected() -> void:
	var state := _state()
	state["world"]["tiles"]["tile.qinghe.town"]["law_heat"] = -1
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("law_heat 必须是 [0,10000] 的整数")


# ---------- Finding 1：无上界字段累加防 INT64 溢出 + law_heat clamp-before ----------
# 变异钉：去掉 _checked_add / bounty_for_checked 守卫 → near-max 输入静默溢出为负，下列转失败。

const INT64_MAX := 9223372036854775807


func test_wanted_points_near_max_overflow_rejected() -> void:
	# wanted_points near INT64_MAX（is_valid 拦不住——无上界），+ murder.wanted_delta(100) 会溢出 → 拒。
	var w := ClWantedState.new_empty()
	w["wanted_points"] = INT64_MAX - 1
	w["wanted_tier"] = "kill_on_sight"   # is_valid 不校验 tier 一致性，任意合法枚举即可
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("累加溢出")


func test_faction_heat_near_max_overflow_rejected() -> void:
	# heat_by_faction 值 near INT64_MAX + murder.wanted_delta(100) 溢出 → 拒。
	var w := ClWantedState.new_empty()
	w["heat_by_faction"] = {"faction.six_doors": INT64_MAX - 1}
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), _crime_defs()))
	assert_push_error("累加溢出")


func test_bounty_delta_near_max_overflow_rejected() -> void:
	# CrimeDef.bounty_delta near INT64_MAX + 已有 accumulated(500，来自 wanted 600) 溢出 → 拒。
	var defs: Dictionary = {
		"crime.murder": ClCrimeDef.from_dict({
			"id": "crime.murder", "wanted_delta": 100, "law_heat_delta": 3000,
			"bounty_delta": INT64_MAX - 10, "tags": ["murder"],
		}),
	}
	var w := ClWantedState.new_empty()
	w["wanted_points"] = 100
	w["wanted_tier"] = "wanted"
	w["bounty"] = 600   # accumulated_from(wanted,600)=500 → 500 + near-max 溢出
	assert_null(ClCrimeLedger.commit(_state_with_wanted(w), _event(), defs))
	assert_push_error("溢出")


func test_law_heat_near_max_old_yields_bounded_not_negative() -> void:
	# old law_heat 恰在合法上界 10000（Finding 2 放行），+ delta → clamp-before 得 10000，绝不溢出为负。
	var state := _state(10000)
	var deltas: Variant = ClCrimeLedger.commit(state, _event(), _crime_defs())
	assert_not_null(deltas)
	var d: WorldDelta = _find(deltas, "world.tiles./tile.qinghe.town/.law_heat")
	assert_eq(d.value, 10000, "10000 + 3000 → clamp-before 10000（不溢出、不为负）")
	assert_true(d.value >= 0, "law_heat 终值非负")


# ---------- Finding 4：时间因果（current_day / 拒未来 / 拒倒序 / last_crime_day = max） ----------
# 变异钉：去掉 current_day/future/backward 门 → 下列转失败。

func test_missing_current_day_rejected() -> void:
	var state: Dictionary = {
		"wanted": ClWantedState.new_empty(),
		"world": {"tiles": {"tile.qinghe.town": {"law_heat": 0}}},
	}
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("current_day 必须是非负整数")


func test_non_int_current_day_rejected() -> void:
	var state := _state()
	state["current_day"] = "100"
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("current_day 必须是非负整数")


func test_negative_current_day_rejected() -> void:
	var state := _state()
	state["current_day"] = -1
	assert_null(ClCrimeLedger.commit(state, _event(), _crime_defs()))
	assert_push_error("current_day 必须是非负整数")


func test_future_crime_rejected() -> void:
	# event.day(50) > current_day(10) → 拒未来罪案。
	var state := _state()
	state["current_day"] = 10
	assert_null(ClCrimeLedger.commit(state, _event({"day": 50}), _crime_defs()))
	assert_push_error("拒未来罪案")


func test_event_day_equals_current_day_allowed() -> void:
	# event.day == current_day 合法（当天作案）。
	var state := _state()
	state["current_day"] = 10
	var deltas: Variant = ClCrimeLedger.commit(state, _event({"day": 10}), _crime_defs())
	assert_not_null(deltas, "event.day == current_day 应放行")


func test_backward_dated_crime_rejected() -> void:
	# 旧 last_crime_day 20，event.day 5（< 20）→ 拒倒序重放（回拨衰减锚点）。
	var w := ClWantedState.new_empty()
	w["last_crime_day"] = 20
	var state := _state_with_wanted(w)   # current_day 100
	assert_null(ClCrimeLedger.commit(state, _event({"day": 5}), _crime_defs()))
	assert_push_error("拒倒序重放")


func test_last_crime_day_is_max_not_rewound() -> void:
	# 旧 last_crime_day 20，event.day 20（== 旧值，不倒序）→ last_crime_day 保持 20（max(20,20)），不回拨。
	var w := ClWantedState.new_empty()
	w["last_crime_day"] = 20
	var state := _state_with_wanted(w)
	var deltas: Array = ClCrimeLedger.commit(state, _event({"day": 20}), _crime_defs())
	assert_not_null(deltas)
	var d: WorldDelta = _find(deltas, "wanted.last_crime_day")
	assert_eq(d.value, 20, "last_crime_day = max(旧 20, event.day 20) = 20（锚点不回拨）")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(ClCrimeLedger.new() is RefCounted)
