extends GutTest
## S8 ReplayHarness 单测 + RNG 游标断点续跑 + SaveManager 中途存档等价校验。覆盖：
##   1) 确定性：同 (seed, initial, steps) 重跑 → 逐步 hash 序列 + final_state 逐位相同（golden replay 核心方向）；
##   2) golden 冻结：pin 固定脚本的 step_hashes 序列 + final_hash（frozen 层，挡 RNG 派生/reducer/hash 编码漂移）；
##   3) RNG 真流入：换 seed → final_hash 变（证 RNG 参与，非空转）；
##   4) 断点续跑：跑前 k 步取 (S_k, cursors)，再从 S_k + cursors 跑 steps[k:] → 尾部 hash 与整段跑 [k:] 逐位相同；
##   5) SaveManager 等价：replay 末态存盘再载 → hash 不变、等值；中途 checkpoint state 经真实存盘 round-trip 后续跑仍等价；
##   6) fail-loud：step 非 Callable / 生产非 Array / delta 被 Reducer 拒 / initial 非 canonical → null + push_error。

const SAVE_DIR := "user://test_replay_harness"

# ── golden 固定脚本（勿改，改则须重生 golden 常量）──
# 初态：两名单位 + 一个含点 ID 的市场（练包裹段导航）+ 日期/日志。
const GOLDEN_INITIAL := {
	"day": 0,
	"units": {
		"u0": {"hp": 30, "tags": []},
		"u1": {"hp": 20, "tags": []},
	},
	"markets": {"market.qinghe_town": {"stock": {"food": 100}}},
	"log": [],
}

# 生成于 2026-07-04（首跑冻结）。step_hashes[i] = 执行第 i 步后 StateHash.of(state)。
const GOLDEN_STEP_HASHES := [
	"b5c2bc43c023d67ffba97c7ee4e4e5aa6b835b43e47e7952adb8ef06cdc07f87",
	"ccff62281cea18098db9a934a9084bb9183f3fbef957ea8027422154ddfdf4c8",
	"44d9d67c152f597d16b10afe52285e50933255666f02ee7ed2894ed0a34d04d5",
	"f14a7eaa23362db82aea6d3d9ce490cb24f4256e732c74f5e14c1be8e6c976fd",
	"5f57b5a3c0105444fbc669da433935bd0ffae98ac949a42faa74e721628a1458",
]
const GOLDEN_FINAL_HASH := "5f57b5a3c0105444fbc669da433935bd0ffae98ac949a42faa74e721628a1458"
const GOLDEN_SEED := 20260704


func before_each() -> void:
	_rmtree(SAVE_DIR)
	DirAccess.make_dir_recursive_absolute(SAVE_DIR)


func after_all() -> void:
	_rmtree(SAVE_DIR)


# 便捷构造一条 WorldDelta（静态，供 lambda 步骤无 self 依赖地调用）。
static func _wd(path: String, op: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value})


# golden 固定脚本：5 步，练齐 add/set/mul/append/remove + 含点包裹路径 + battle/encounter/loot 三条流。
# 每步 = Callable(rng: RngService, state: Dictionary) -> Array[WorldDelta]。producer 只读 state。
func _golden_steps() -> Array:
	return [
		# 0: battle 流掷伤害，扣 u0 血。
		func(rng: RngService, _state: Dictionary) -> Array:
			var dmg: int = rng.stream("battle").next_int(1, 6)
			return [_wd("units.u0.hp", "add", -dmg)],
		# 1: battle 流再掷，扣 u1 血 + 推进日期。
		func(rng: RngService, _state: Dictionary) -> Array:
			var dmg: int = rng.stream("battle").next_int(1, 6)
			return [_wd("units.u1.hp", "add", -dmg), _wd("day", "set", 1)],
		# 2: encounter 流加权抽一个状态 tag，挂到 u0。
		func(rng: RngService, _state: Dictionary) -> Array:
			var pick: Variant = rng.stream("encounter").pick_weighted([
				{"value": "poison", "weight": 3},
				{"value": "bleed", "weight": 1},
				{"value": "stun", "weight": 2},
			])
			return [_wd("units.u0.tags", "append", pick)],
		# 3: loot 流掷市场波动（含点包裹路径导航），并记一条日志。
		func(rng: RngService, _state: Dictionary) -> Array:
			var delta: int = rng.stream("loot").next_int(-10, 10)
			return [
				_wd("markets./market.qinghe_town/.stock.food", "add", delta),
				_wd("log", "append", "round_end"),
			],
		# 4: 无 RNG 的确定性收尾——u1 血翻倍，并按 step 2 实际挂上的 tag 值 remove（读当前 state 得该 tag）。
		func(_rng: RngService, state: Dictionary) -> Array:
			var u0_tags: Array = state["units"]["u0"]["tags"]
			var out: Array = [_wd("units.u1.hp", "mul", 2)]
			if not u0_tags.is_empty():
				out.append(_wd("units.u0.tags", "remove", u0_tags[0]))
			return out,
	]


# 游标严格试金石脚本：**每步都从 battle 流抽**，故任何非首段续跑都必须恢复游标才能对齐
# （tail 的 RNG 依赖 head 的消耗）——用于断点续跑等价与「不恢复即 desync」的反证。
func _spanning_steps() -> Array:
	var steps: Array = []
	for _k in 6:
		steps.append(func(rng: RngService, _state: Dictionary) -> Array:
			return [_wd("acc", "add", rng.stream("battle").next_int(1, 1000))])
	return steps


# ---------- 确定性（同 seed 同结果）----------

func test_deterministic_same_seed() -> void:
	var a: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	var b: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	assert_not_null(a)
	assert_not_null(b)
	assert_eq(a["step_hashes"], b["step_hashes"], "同 seed 同脚本应得逐位相同的 hash 序列")
	assert_eq(a["final_hash"], b["final_hash"])
	assert_eq(a["final_state"], b["final_state"], "同 seed 同脚本应得等值末态")


func test_original_initial_untouched() -> void:
	var before := GOLDEN_INITIAL.duplicate(true)
	var r: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	assert_not_null(r)
	assert_eq(GOLDEN_INITIAL, before, "run 不应改动传入的 initial_state（deep-copy）")
	# 末态是独立副本：改末态不回写 initial。
	r["final_state"]["day"] = 999
	assert_eq(GOLDEN_INITIAL["day"], 0)


# ---------- golden 冻结 ----------

func test_golden_frozen() -> void:
	var r: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	assert_not_null(r)
	assert_eq((r["step_hashes"] as Array).size(), 5, "应有 5 步指纹")
	assert_eq(r["step_hashes"], GOLDEN_STEP_HASHES, "step_hashes golden 漂移（frozen 层：RNG 派生/reducer/hash 编码变更）")
	assert_eq(r["final_hash"], GOLDEN_FINAL_HASH, "final_hash golden 漂移")


# ---------- RNG 真流入 ----------

func test_different_seed_differs() -> void:
	var a: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	var b: Variant = ReplayHarness.run(GOLDEN_SEED + 1, GOLDEN_INITIAL, _golden_steps())
	assert_ne(a["final_hash"], b["final_hash"], "换 seed 应改变末态 hash（证 RNG 真参与）")


# ---------- 断点续跑（RNG 游标接续）----------

func test_checkpoint_resume_equivalence() -> void:
	# 用 spanning 脚本（每步 battle）——tail 的 RNG 真依赖 head 消耗，故本测严格证明游标恢复有效。
	var steps := _spanning_steps()
	var init := {"acc": 0}
	var full: Variant = ReplayHarness.run(GOLDEN_SEED, init, steps)
	assert_not_null(full)

	# 跑前 3 步 → 取 checkpoint 态 + 游标。
	var part1: Variant = ReplayHarness.run(GOLDEN_SEED, init, steps.slice(0, 3))
	assert_not_null(part1)
	# 从 checkpoint 态 + 游标续跑 steps[3:]。
	var part2: Variant = ReplayHarness.run(GOLDEN_SEED, part1["final_state"], steps.slice(3), part1["rng_cursors"])
	assert_not_null(part2)

	assert_eq(part2["step_hashes"], (full["step_hashes"] as Array).slice(3), "续跑尾部 hash 应与整段跑 [3:] 逐位相同")
	assert_eq(part2["final_hash"], full["final_hash"], "续跑末态 hash 应与整段跑相同")
	assert_eq(part2["final_state"], full["final_state"], "续跑末态应与整段跑等值")


func test_resume_without_cursors_desyncs() -> void:
	# 反证：不恢复游标（resume_cursors 空）续跑，因 battle 流从头起，尾部应与整段跑不同——证游标接续是必要的。
	var steps := _spanning_steps()
	var init := {"acc": 0}
	var full: Variant = ReplayHarness.run(GOLDEN_SEED, init, steps)
	var part1: Variant = ReplayHarness.run(GOLDEN_SEED, init, steps.slice(0, 3))
	var bad: Variant = ReplayHarness.run(GOLDEN_SEED, part1["final_state"], steps.slice(3))  # 无 cursors
	assert_ne(bad["final_hash"], full["final_hash"], "不恢复游标续跑应 desync（RNG 从头 → 尾部不同）")


# ---------- SaveManager 等价（存盘 round-trip 无损）----------

func test_savemanager_roundtrip_preserves_hash() -> void:
	var r: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	assert_true(SaveManager.save(SAVE_DIR, r["final_state"]), "replay 末态应可存盘（canonical）")
	var loaded: Variant = SaveManager.load_latest(SAVE_DIR)
	assert_not_null(loaded)
	assert_eq(StateHash.of(loaded), r["final_hash"], "存盘再载后 hash 应不变（StateHash 跨 JSON round-trip 稳定）")
	assert_eq(loaded, r["final_state"], "存盘再载后应等值（int-typed 回收）")


func test_checkpoint_through_disk_save() -> void:
	# 中途 checkpoint 态经真实 SaveManager 存盘 round-trip 后续跑仍等价（游标进程内携带，见文件头 rng_cursors 边界）。
	# 用 spanning 脚本使 tail RNG 真依赖 head，故本测严格证「磁盘 round-trip 的态 + 进程内游标」足以精确续跑。
	var steps := _spanning_steps()
	var init := {"acc": 0}
	var full: Variant = ReplayHarness.run(GOLDEN_SEED, init, steps)
	var part1: Variant = ReplayHarness.run(GOLDEN_SEED, init, steps.slice(0, 3))

	assert_true(SaveManager.save(SAVE_DIR, part1["final_state"]), "checkpoint 态应可存盘")
	var reloaded: Variant = SaveManager.load_latest(SAVE_DIR)
	assert_not_null(reloaded)

	var part2: Variant = ReplayHarness.run(GOLDEN_SEED, reloaded, steps.slice(3), part1["rng_cursors"])
	assert_eq(part2["final_hash"], full["final_hash"], "经磁盘 round-trip 的 checkpoint 续跑应与整段跑等价")
	assert_eq(part2["final_state"], full["final_state"])


# ---------- fail-loud ----------

func test_step_not_callable_fails() -> void:
	assert_null(ReplayHarness.run(GOLDEN_SEED, {"a": 1}, [123]), "非 Callable 步应失败")
	assert_push_error("不是有效 Callable")


func test_step_returns_non_array_fails() -> void:
	var bad := func(_rng: RngService, _state: Dictionary) -> Variant: return 42
	assert_null(ReplayHarness.run(GOLDEN_SEED, {"a": 1}, [bad]), "生产非 Array 应失败")
	assert_push_error("须返回 Array")


func test_step_delta_rejected_by_reducer_fails() -> void:
	# add 到不存在的路径 → Reducer 拒 → harness 整段返回 null。
	var bad := func(_rng: RngService, _state: Dictionary) -> Array:
		return [_wd("nope.missing", "add", 1)]
	assert_null(ReplayHarness.run(GOLDEN_SEED, {"a": 1}, [bad]), "delta 被 Reducer 拒应整段失败")
	assert_push_error("不存在")            # Reducer 内层：路径段不存在
	assert_push_error("Reducer.apply 失败")  # harness 外层


func test_non_canonical_initial_fails() -> void:
	assert_null(ReplayHarness.run(GOLDEN_SEED, {"x": 1.5}, []), "非 canonical 初态应失败")
	assert_push_error("非整数")       # StateHash 内层：小数拒 canonical
	assert_push_error("非 canonical")  # harness 外层


## 审计 T3 #14：`initial_hash` 此前**零覆盖** —— 把 run() 返回 dict 里的 `"initial_hash": initial_hash`
## 抄成末态 hash，全套测试照样绿。下面那条 `test_zero_steps_returns_initial` 挡不住它：零步时
## harness 自己就令 `final_hash := initial_hash`，那是它自己记账的恒等式，**近乎恒真**，
## 抄成末态在零步用例里两者本就相等。所以要证的是**别的**命题（不是把那条写紧）：
##   ① `initial_hash` 是**初态**的指纹，且由 `StateHash.of` 独立推导（不是 harness 自报家门）；
##   ② 在 **≥1 步、且确实改动了 state** 的用例上，它必须 **≠ `final_hash`**（也 ≠ 第一步之后的指纹）。
## 附带效果：`reports/` 里出现 initial == final 的回放留档时，红的是这里而不是「认真读报告的人」。
func test_initial_hash_is_hash_of_initial_state_and_differs_from_final() -> void:
	var r: Variant = ReplayHarness.run(GOLDEN_SEED, GOLDEN_INITIAL, _golden_steps())
	assert_not_null(r)
	# 杀死的变异：run() 的结果 dict 里 "initial_hash" 抄成 final/末态 hash（或抄成 step_hashes[-1]）。
	assert_eq(r["initial_hash"], StateHash.of(GOLDEN_INITIAL),
		"initial_hash 必须是**跑任何 step 之前**那个态的指纹（独立由 StateHash.of 推导）")
	assert_ne(r["initial_hash"], r["final_hash"],
		"5 步 golden 脚本确实改动了 state，初末指纹不得相同（initial_hash 被抄成末态了？）")
	# 杀死的变异：抄成 step_hashes[0]（第一步就扣了 u0 的血，故也必须不同）。
	assert_ne(r["initial_hash"], (r["step_hashes"] as Array)[0],
		"第一步已改动 state，initial_hash 不得等于 step_hashes[0]")


func test_zero_steps_returns_initial() -> void:
	var r: Variant = ReplayHarness.run(GOLDEN_SEED, {"a": 1}, [])
	assert_not_null(r)
	assert_eq((r["step_hashes"] as Array).size(), 0, "零步无 step 指纹")
	assert_eq(r["final_hash"], r["initial_hash"], "零步 final_hash == initial_hash")
	assert_eq(r["final_state"], {"a": 1})


func test_is_refcounted_not_node() -> void:
	assert_true(ReplayHarness.new() is RefCounted)


# ---------- helpers ----------

func _rmtree(path: String) -> void:
	if not DirAccess.dir_exists_absolute(path):
		return
	var da := DirAccess.open(path)
	da.list_dir_begin()
	var name := da.get_next()
	while name != "":
		var full := path.path_join(name)
		if da.current_is_dir():
			_rmtree(full)
		else:
			da.remove(name)
		name = da.get_next()
	da.list_dir_end()
	DirAccess.remove_absolute(path)
