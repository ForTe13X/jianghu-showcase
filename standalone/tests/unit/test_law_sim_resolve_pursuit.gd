extends GutTest
## ClLawSim.resolve_pursuit 单测（追捕战斗结算回写——六扇门追捕打完后按胜负回写玩家 wanted + 所在 tile
## law_heat，让追捕有后果）。**与 roll_pursuit（掷骰、消费 crime 流）不同：resolve_pursuit 零 RNG、只吃已算好
## 的 BattleReport.result 字符串、只产 WorldDelta 不 mutate**。覆盖：
##   1) escape/win（甩掉）：law_heat/wanted_points 各减对应常量、floor 0、tier/bounty 降档重算；win == escape；
##   1b) **偏序锁（P1 反向激励修复）**：被擒的净结果不得在所有轴上弱优于逃脱 + 被擒的第三轴代价（衰减计时
##      锚点重置）的产/不产边界（逃脱不重置 / max 不回拨 / current_day 缺失退化 / 非整数 fail-loud）；
##   2) lose（被擒）：wanted 大减 + law_heat 减 + tier 降档 + bounty accumulated 保留重算；
##   3) timeout / 未知 result → []（早返，不读 state，不 fail-loud）；
##   4) 已 floor 0 减到 0 无变化 → 该字段不产 delta / 全无变化 → []；
##   5) 只 law_heat 变 → 只一条 delta；只 wanted 变 → 只三条；
##   6) fail-loud（wanted 坏形状/非 dict / tile 不在 world.tiles / law_heat 越界或非 int / world.tiles 非 dict）→ null；
##   7) 合法退化：wanted 缺失 → []（无 error）；
##   8) 只产 delta 不 mutate（deep-copy 校验）；确定性（同 state+result → 同 delta，零 RNG）；
##   9) 端到端：Reducer.apply 施加回写 → wanted/law_heat 真降；CrimeLedger.commit 抬 wanted → resolve_pursuit(lose) → 降。
##
## **常量断言经符号引用重算**（同 test_law_sim_pursuit「派生断言」纪律，retune provisional 常量不破公式断言）。

const TILE := "tile.qinghe.town"
const HEAT_PATH := "world.tiles./tile.qinghe.town/.law_heat"   # 含点 tile id 经 join_segments 包裹后的 canonical 路径


# ---------- helpers ----------

func _wanted(points: int, tier: String, bounty: int) -> Dictionary:
	return {
		"wanted_points": points, "wanted_tier": tier, "bounty": bounty,
		"heat_by_faction": {}, "crimes": [], "last_crime_day": 0,
	}


# law_heat == null → tile 存在但无 law_heat 键（测缺键默认 0）。
func _state(points: int, tier: String, bounty: int, law_heat: Variant) -> Dictionary:
	var tile: Dictionary = {}
	if law_heat != null:
		tile["law_heat"] = law_heat
	return {
		"player_tile": TILE,
		"world": {"tiles": {TILE: tile}},
		"wanted": _wanted(points, tier, bounty),
	}


# 带 current_day 的 state（P1 第三轴代价 = 被擒把 wanted.last_crime_day 推到 current_day，只 lose 分支读它）。
func _state_at_day(points: int, tier: String, bounty: int, law_heat: Variant, day: int) -> Dictionary:
	var st := _state(points, tier, bounty, law_heat)
	st["current_day"] = day
	return st


func _find(deltas: Variant, target_path: String) -> Variant:
	for d in (deltas as Array):
		if (d as WorldDelta).target_path == target_path:
			return d
	return null


func _to_dicts(deltas: Variant) -> Array:
	var out: Array = []
	for d in (deltas as Array):
		out.append((d as WorldDelta).to_dict())
	return out


# ---------- 1) escape：甩掉了，law_heat + wanted_points 各减 + 降档重算 ----------
# 变异钉：改减法方向 / 去 floor / 漏 tier/bounty 重算 / 用错常量 → 下列断言转红。

func test_escape_relieves_wanted_and_heat_with_downtier() -> void:
	# points 105/wanted/bounty 100（base 100 + accumulated 0），law_heat 5000。
	var deltas: Variant = ClLawSim.resolve_pursuit(_state(105, "wanted", 100, 5000), "escape", TILE)
	assert_true(deltas is Array, "escape → delta 数组（非 null/非 {}）")
	assert_eq((deltas as Array).size(), 4, "wanted 三条（points/tier/bounty）+ law_heat 一条")
	# wanted_points -= PURSUIT_ESCAPE_WANTED_RELIEF(10) → 95
	var wp: WorldDelta = _find(deltas, "wanted.wanted_points")
	assert_not_null(wp)
	assert_eq(wp.op, "set")
	assert_eq(wp.value, 95, "105 - PURSUIT_ESCAPE_WANTED_RELIEF")
	assert_eq(wp.value, 105 - ClLawSim.PURSUIT_ESCAPE_WANTED_RELIEF, "符号引用重算")
	# 降档 wanted → suspect（95 < wanted 阈值 100）。
	assert_eq((_find(deltas, "wanted.wanted_tier") as WorldDelta).value, "suspect", "95 → suspect（降档）")
	# bounty 重算：accumulated_from(wanted,100)=0 → bounty_for(suspect,0)=0。
	assert_eq((_find(deltas, "wanted.bounty") as WorldDelta).value, 0, "降档 suspect base 0 + accumulated 0")
	# law_heat -= PURSUIT_ESCAPE_HEAT_RELIEF(2000) → 3000（含点 tile id 经 join_segments 包裹）。
	var lh: WorldDelta = _find(deltas, HEAT_PATH)
	assert_not_null(lh, "含点 tile id 经 join_segments 包裹为 /tile.qinghe.town/")
	assert_eq(lh.op, "set", "law_heat 只减不加、floor 0，仍走 op:set")
	assert_eq(lh.value, 5000 - ClLawSim.PURSUIT_ESCAPE_HEAT_RELIEF, "5000 - PURSUIT_ESCAPE_HEAT_RELIEF(2000) == 3000")


func test_win_same_as_escape() -> void:
	var escape_d: Variant = ClLawSim.resolve_pursuit(_state(105, "wanted", 100, 5000), "escape", TILE)
	var win_d: Variant = ClLawSim.resolve_pursuit(_state(105, "wanted", 100, 5000), "win", TILE)
	assert_eq(_to_dicts(win_d), _to_dicts(escape_d), "win（打退追兵）与 escape（逃脱）回写映射相同 = 都甩掉了")


# ---------- 1b) 偏序锁（P1 反向激励修复：被擒不得全轴优于逃脱） ----------

## 玩家视角「越低越好」的三条持久轴（顺序与 `_axes_after` 返回一致）。
const AXES := ["wanted_points", "law_heat", "last_crime_day"]


## 施加某分支回写后的三轴净值（端到端经 Reducer.apply，不看 delta 形状 → 不对实现方式过拟合）。
func _axes_after(st: Dictionary, result: String) -> Array:
	var deltas: Variant = ClLawSim.resolve_pursuit(st, result, TILE)
	assert_true(deltas is Array, "前提：'%s' 分支产 delta 数组（非 fail-loud）" % result)
	var next: Variant = Reducer.apply(st, deltas as Array)
	assert_not_null(next, "前提：Reducer 接受 '%s' 分支回写" % result)
	var d: Dictionary = next
	var w: Dictionary = d["wanted"]
	var tile: Dictionary = ((d["world"] as Dictionary)["tiles"] as Dictionary)[TILE]
	return [int(w["wanted_points"]), int(tile.get("law_heat", 0)), int(w["last_crime_day"])]


## **可判定偏序（本棒的核心断言）**：对同一 state，被擒（`lose`）的净结果**不得在所有轴上弱优于**逃脱
## （`escape`）——即必须存在至少一条轴上被擒严格更差。轴 = 玩家视角越低越好的三个持久量：① `wanted_points`
## ② 所在 tile `law_heat`（直接进 `roll_pursuit` 的 chance 公式 = 未来还被不被追）③ `wanted.last_crime_day`
## （`day_tick` 衰减宽限期的计时锚点，越晚 = 越久不开始消退）。
##
## **修复前必红**：旧值 lose −100/−3000/锚点不动 vs escape −10/−2000/锚点不动 → 被擒三轴全不差、两轴严格更优
## → 「故意被抓清空通缉」是严格占优策略（支柱二玩反）。
## **变异钉**：去掉 law_sim.gd 里被擒的锚点重置 delta（`pursuit_capture_grace_reset`）→ 「热度已归零」那格
## 热度轴打平、通缉分轴被擒更优、锚点轴打平 → 全轴弱优 → 本测转红。把 `PURSUIT_CAPTURE_HEAT_RELIEF` 调回
## ≥ `PURSUIT_ESCAPE_HEAT_RELIEF` 则热度轴的严格更差消失（高热度格靠锚点轴兜住，仍守住偏序）。
func test_lose_is_not_weakly_better_than_escape() -> void:
	# 三格代表性 state。**「热度已归零」格是关键**：热度轴天然打平 → 偏序只能靠第三轴（锚点）承担。
	var cases: Array = [
		["高热度/恶名", _state_at_day(350, "notorious", 700, 6000, 40)],
		["热度已归零", _state_at_day(350, "notorious", 700, 0, 40)],
		["低热度/通缉", _state_at_day(105, "wanted", 100, 1500, 12)],
	]
	for case in cases:
		var name: String = case[0]
		var st: Dictionary = case[1]
		var lose_axes: Array = _axes_after(st, "lose")
		var esc_axes: Array = _axes_after(st, "escape")
		var worse_axes: Array = []      # 被擒严格更差（值更高）的轴
		var better_axes: Array = []     # 被擒严格更优（值更低）的轴
		for i in lose_axes.size():
			if lose_axes[i] > esc_axes[i]:
				worse_axes.append(AXES[i])
			elif lose_axes[i] < esc_axes[i]:
				better_axes.append(AXES[i])
		# 核心：被擒不得「全轴弱优」（每条轴都 <=）——等价于必存在严格更差的轴。
		assert_false(worse_axes.is_empty(),
			"[%s] 被擒不得在所有轴上弱优于逃脱：lose=%s escape=%s（轴 %s，越低越好）" % [name, lose_axes, esc_axes, AXES])
		# 取舍成立（非纯惩罚）：被擒仍在通缉分轴更优——否则「服刑清偿」这个设计意图已被删掉，须先议。
		assert_true(better_axes.has("wanted_points"),
			"[%s] 被擒应仍在 wanted_points 轴更优（服刑清偿 = 被擒的唯一好处）：lose=%s escape=%s" % [name, lose_axes, esc_axes])


## 被擒重置衰减计时锚点（第三轴代价的正向证据）：`last_crime_day := max(旧, current_day)`。
func test_lose_resets_decay_grace_anchor() -> void:
	var deltas: Variant = ClLawSim.resolve_pursuit(_state_at_day(350, "notorious", 700, 6000, 40), "lose", TILE)
	assert_eq((deltas as Array).size(), 5, "wanted 三条 + 锚点一条 + law_heat 一条")
	var lcd: WorldDelta = _find(deltas, "wanted.last_crime_day")
	assert_not_null(lcd, "被擒 → 产衰减计时锚点重置 delta")
	assert_eq(lcd.op, "set")
	assert_eq(lcd.value, 40, "锚点推到 current_day（宽限期从今天重新计时，day_tick 的衰减 gate 消费之）")
	assert_eq(lcd.reason, "pursuit_capture_grace_reset")


func test_escape_does_not_reset_decay_grace_anchor() -> void:
	var st := _state_at_day(350, "notorious", 700, 6000, 40)
	assert_null(_find(ClLawSim.resolve_pursuit(st, "escape", TILE), "wanted.last_crime_day"),
		"逃脱不重置锚点（官府跟丢了）")
	assert_null(_find(ClLawSim.resolve_pursuit(st, "win", TILE), "wanted.last_crime_day"),
		"打退追兵同理（win == escape 映射不变）")


## 锚点只前推不回拨（同 CrimeLedger step 6 Finding 4 的 max 纪律）+ 无变化不产（避空转）。
func test_capture_anchor_never_rolls_back_and_skips_no_op() -> void:
	var future := _state_at_day(350, "notorious", 700, 6000, 40)
	(future["wanted"] as Dictionary)["last_crime_day"] = 50   # 旧锚点在未来（corrupt/补记）
	assert_null(_find(ClLawSim.resolve_pursuit(future, "lose", TILE), "wanted.last_crime_day"),
		"max(旧 50, 今 40) == 旧 → 不产（不回拨锚点、不新增因果异常）")
	var today := _state_at_day(350, "notorious", 700, 6000, 40)
	(today["wanted"] as Dictionary)["last_crime_day"] = 40    # 当天犯案当天被擒
	assert_null(_find(ClLawSim.resolve_pursuit(today, "lose", TILE), "wanted.last_crime_day"),
		"锚点已是今天 → 无变化不产（避空转）")


## `current_day` 缺失 = 合法退化（不产锚点 delta，其余照产）——区分「无」与「坏」，不带 current_day 的最小
## state 调用方不 regress。
func test_missing_current_day_degrades_without_anchor_delta() -> void:
	var deltas: Variant = ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "lose", TILE)
	assert_eq((deltas as Array).size(), 4, "无 current_day → 无锚点 delta，其余四条照产")
	assert_null(_find(deltas, "wanted.last_crime_day"))


func test_fail_loud_current_day_non_int() -> void:
	var st := _state_at_day(350, "notorious", 700, 6000, 40)
	st["current_day"] = "40"
	assert_null(ClLawSim.resolve_pursuit(st, "lose", TILE))
	assert_push_error("state.current_day 必须是整数")


## 逃脱分支根本不读 current_day（第三轴代价只挂 lose）→ 坏 current_day 不影响逃脱回写。
func test_escape_ignores_current_day() -> void:
	var st := _state_at_day(350, "notorious", 700, 6000, 40)
	st["current_day"] = "40"
	var deltas: Variant = ClLawSim.resolve_pursuit(st, "escape", TILE)
	assert_eq((deltas as Array).size(), 4, "逃脱不读 current_day → 不 fail-loud，照产四条")


# ---------- 2) lose：被擒，wanted 大减 + law_heat 小减 + 降档 + accumulated 保留 ----------

func test_lose_clears_wanted_big_and_relieves_heat() -> void:
	# points 350/notorious/bounty 700（base 500 + accumulated 200），law_heat 6000。（此 state 无 current_day → 无锚点 delta）
	var deltas: Variant = ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "lose", TILE)
	assert_true(deltas is Array and not (deltas as Array).is_empty(), "lose → delta 数组")
	assert_eq((deltas as Array).size(), 4)
	# wanted_points -= PURSUIT_CAPTURE_WANTED_CLEAR(100) → 250。
	assert_eq((_find(deltas, "wanted.wanted_points") as WorldDelta).value,
		350 - ClLawSim.PURSUIT_CAPTURE_WANTED_CLEAR, "350 - PURSUIT_CAPTURE_WANTED_CLEAR(100) == 250")
	# 降档 notorious → wanted（250 ∈ [100,300)）。
	assert_eq((_find(deltas, "wanted.wanted_tier") as WorldDelta).value, "wanted", "250 → wanted（降档）")
	# bounty 重算：accumulated_from(notorious,700)=200 保留 → bounty_for(wanted,200)=100+200=300。
	assert_eq((_find(deltas, "wanted.bounty") as WorldDelta).value, 300, "base(wanted 100) + accumulated(200 保留)")
	# law_heat -= PURSUIT_CAPTURE_HEAT_RELIEF（P1 后 1000，**严格小于**逃脱的 2000）→ 5000。
	assert_eq((_find(deltas, HEAT_PATH) as WorldDelta).value,
		6000 - ClLawSim.PURSUIT_CAPTURE_HEAT_RELIEF, "6000 - PURSUIT_CAPTURE_HEAT_RELIEF")
	assert_true(ClLawSim.PURSUIT_CAPTURE_HEAT_RELIEF < ClLawSim.PURSUIT_ESCAPE_HEAT_RELIEF,
		"P1：被擒于此地 → 热度缓解严格小于逃脱（此地成重点巡查区）")


# ---------- 3) timeout / 未知 result → [] ----------

func test_timeout_no_writeback() -> void:
	assert_eq(ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "timeout", TILE), [],
		"timeout 无明确结局 → 不回写")


func test_unknown_result_no_writeback() -> void:
	assert_eq(ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "banana", TILE), [], "未知 result → 不回写")
	assert_eq(ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "", TILE), [], "空 result → 不回写")


## timeout 早返 []（不读 state）→ 即便 state 坏形状也不 fail-loud（压根不看）。
func test_timeout_skips_state_read() -> void:
	var st := _state(105, "wanted", 100, 5000)
	(st["wanted"] as Dictionary)["wanted_points"] = -1   # 坏形状（若读 state 会 fail-loud）
	assert_eq(ClLawSim.resolve_pursuit(st, "timeout", TILE), [], "timeout 早返 []（不读 state，不 fail-loud）")


# ---------- 4) floor 0 无变化 → 不产 delta ----------

func test_all_floored_no_change_returns_empty() -> void:
	# points 0 + law_heat 0：escape/lose 都减不动（floor 0）→ 全无变化 → []（避空 delta）。
	assert_eq(ClLawSim.resolve_pursuit(_state(0, "clean", 0, 0), "escape", TILE), [], "已 0 减到 floor 0 无变化 → []")
	assert_eq(ClLawSim.resolve_pursuit(_state(0, "clean", 0, 0), "lose", TILE), [], "lose 同理 → []")


# ---------- 5) 只对应字段真变才产该 delta ----------

func test_only_law_heat_changes_produces_single_delta() -> void:
	# points 0（escape 减不动，floor 0）+ law_heat 5000（减到 3000）→ 只产 law_heat delta。
	var deltas: Variant = ClLawSim.resolve_pursuit(_state(0, "clean", 0, 5000), "escape", TILE)
	assert_eq((deltas as Array).size(), 1, "只 law_heat 变 → 只一条 law_heat delta（不产 wanted 三条）")
	assert_eq((_find(deltas, HEAT_PATH) as WorldDelta).value, 3000)
	assert_null(_find(deltas, "wanted.wanted_points"), "wanted_points 未变 → 无 wanted delta")


func test_only_wanted_changes_produces_three_deltas() -> void:
	# points 50（escape → 40，变）+ law_heat 0（减不动，floor 0）→ 只产 wanted 三条。
	var deltas: Variant = ClLawSim.resolve_pursuit(_state(50, "suspect", 0, 0), "escape", TILE)
	assert_eq((deltas as Array).size(), 3, "只 wanted 变 → wanted 三条（不产 law_heat delta）")
	assert_eq((_find(deltas, "wanted.wanted_points") as WorldDelta).value, 40, "50 - 10")
	assert_null(_find(deltas, HEAT_PATH), "law_heat 未变（floor 0）→ 无 law_heat delta")


# ---------- 6) fail-loud → null + push_error ----------

func test_fail_loud_wanted_bad_shape() -> void:
	var st := _state(105, "wanted", 100, 5000)
	(st["wanted"] as Dictionary)["wanted_points"] = -1   # 负值 → is_valid 不过
	assert_null(ClLawSim.resolve_pursuit(st, "escape", TILE))
	assert_push_error("state.wanted 形状非法")


func test_fail_loud_wanted_non_dict() -> void:
	var st := _state(105, "wanted", 100, 5000)
	st["wanted"] = []
	assert_null(ClLawSim.resolve_pursuit(st, "lose", TILE))
	assert_push_error("state.wanted 必须是 Dictionary")


func test_fail_loud_tile_not_in_world_tiles() -> void:
	var st := _state(105, "wanted", 100, 5000)
	assert_null(ClLawSim.resolve_pursuit(st, "escape", "tile.qinghe.nonexistent"))
	assert_push_error("不在 state.world.tiles")


func test_fail_loud_law_heat_out_of_range() -> void:
	assert_null(ClLawSim.resolve_pursuit(_state(105, "wanted", 100, 20000), "escape", TILE))
	assert_push_error("law_heat 必须是")


func test_fail_loud_law_heat_non_int() -> void:
	assert_null(ClLawSim.resolve_pursuit(_state(105, "wanted", 100, "500"), "escape", TILE))
	assert_push_error("law_heat 必须是")


func test_fail_loud_world_tiles_non_dict() -> void:
	var st := _state(105, "wanted", 100, 5000)
	(st["world"] as Dictionary)["tiles"] = []
	assert_null(ClLawSim.resolve_pursuit(st, "lose", TILE))
	assert_push_error("state.world.tiles 必须是 Dictionary")


# ---------- 7) 合法退化：wanted 缺失 → []（无 error） ----------

func test_degenerate_missing_wanted() -> void:
	var st := {"player_tile": TILE, "world": {"tiles": {TILE: {"law_heat": 5000}}}}
	assert_eq(ClLawSim.resolve_pursuit(st, "escape", TILE), [], "wanted 缺失 = 无通缉合法退化 → []")


# ---------- 8) 不 mutate + 确定性（零 RNG） ----------

func test_does_not_mutate_state() -> void:
	var st := _state(350, "notorious", 700, 6000)
	var before: Dictionary = st.duplicate(true)
	var out: Variant = ClLawSim.resolve_pursuit(st, "lose", TILE)
	assert_true(out is Array and not (out as Array).is_empty(), "前置：产 delta")
	assert_eq(st, before, "resolve_pursuit 只读 state，不 mutate（deep-copy 校验）")


func test_deterministic_no_rng() -> void:
	# 本函数不收 rng → 天然零 RNG；同 state + 同 result → 逐字段相同 delta 序列。
	var a: Variant = ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "lose", TILE)
	var b: Variant = ClLawSim.resolve_pursuit(_state(350, "notorious", 700, 6000), "lose", TILE)
	assert_eq(_to_dicts(a), _to_dicts(b), "同 state + 同 result → 同 delta 序列（确定性，零 RNG）")


# ---------- 9) 端到端：经 Reducer.apply 施加回写 ----------

func test_end_to_end_apply_via_reducer_lowers_wanted() -> void:
	var st := _state(350, "notorious", 700, 6000)
	var deltas: Variant = ClLawSim.resolve_pursuit(st, "lose", TILE)
	var next: Variant = Reducer.apply(st, deltas as Array)
	assert_not_null(next, "Reducer 接受追捕回写 delta")
	var w: Dictionary = (next as Dictionary)["wanted"]
	assert_eq(int(w["wanted_points"]), 250, "被擒后 wanted_points 降到 250")
	assert_eq(String(w["wanted_tier"]), "wanted", "降档 notorious→wanted")
	assert_eq(int(w["bounty"]), 300, "bounty 重算 300（accumulated 保留）")
	var lh := int((((next as Dictionary)["world"] as Dictionary)["tiles"] as Dictionary)[TILE]["law_heat"])
	assert_eq(lh, 6000 - ClLawSim.PURSUIT_CAPTURE_HEAT_RELIEF, "所在 tile law_heat 降到 5000（被擒只小幅回落）")
	assert_eq(int((st["wanted"] as Dictionary)["wanted_points"]), 350, "原 state 未被 Reducer 动（deep-copy）")


## 犯案抬 wanted（murder +100）→ 追捕被擒回写（-100）→ wanted_points 归 0：追捕有后果的完整闭环。
func test_end_to_end_commit_then_resolve_pursuit_lose() -> void:
	var defs := {
		"crime.murder": ClCrimeDef.from_dict({
			"id": "crime.murder", "wanted_delta": 100, "law_heat_delta": 3000, "bounty_delta": 500, "tags": ["murder"],
		}),
	}
	var st := {
		"current_day": 5,
		"player_tile": TILE,
		"wanted": ClWantedState.new_empty(),
		"world": {"tiles": {TILE: {"law_heat": 1000}}},
	}
	var event := ClCrimeEvent.from_dict({
		"instance_id": "crime#000001", "crime_id": "crime.murder", "tile_id": TILE, "day": 5,
	})
	var after_crime: Variant = Reducer.apply(st, ClCrimeLedger.commit(st, event, defs) as Array)
	assert_eq(int(((after_crime as Dictionary)["wanted"] as Dictionary)["wanted_points"]), 100, "murder 抬 wanted 到 100")

	var pursuit_deltas: Variant = ClLawSim.resolve_pursuit(after_crime as Dictionary, "lose", TILE)
	assert_true(pursuit_deltas is Array and not (pursuit_deltas as Array).is_empty(), "被擒产回写 delta")
	var after_pursuit: Variant = Reducer.apply(after_crime, pursuit_deltas as Array)
	var w2: Dictionary = (after_pursuit as Dictionary)["wanted"]
	assert_eq(int(w2["wanted_points"]), 0, "被擒清偿 100 → wanted_points 归 0（追捕有后果）")
	assert_eq(String(w2["wanted_tier"]), "clean", "降到 clean")
