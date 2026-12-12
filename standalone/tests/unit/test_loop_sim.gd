extends GutTest
## `--loopsim` 闭环长期模拟（D-16）的**纯逻辑**单测：参数解析 / 路线规划 / 策略决策 / 吸收态判定 /
## 排名 / 定点格式化 / 行囊读数，外加两道**结构门**（本 harness 是不是真的在驱动真实入口）。
##
## **SceneTree 编排不单测**（`_initialize` / 双跑比对 / 写盘），同 `sim_runner`、`shot_runner` 的
## orchestrator 不测惯例 —— 由「实际跑一次」+ check_gd/check_rng/check_lab_boundary 三门覆盖。
##
## 静态方法经 preload 的脚本直接调（脚本 `extends SceneTree`，但 preload 只加载类、不实例化主循环）。
##
## ---------------------------------------------------------------------------------------------
## **断言强度自查**（本会清理过一整类「断言被失败值满足」，这里逐条应用那条判据）：
##   - 每条断言都问一遍「被测函数**整个坏掉**时，它取到的失败值（0/空/默认/首元素）会不会也让这条成立」；
##   - 故：`decide` 的断言一律断言**具体目标 tile**（且 fixture 让「正确目标」与「另一条路线的目标」是
##     两个不同的 id —— 断言 `action == move` 什么也没测，四条策略都会 move）；
##   - `detect_free_production` 的三条分支（结构性免费 / 顺风期 / 不成立）用**三份不同的输入**分别钉，
##     其中「顺风期」那条正是本 harness 自查时补上的判据（首版把满血无遭遇顺风期误判成了吸收态）；
##   - `best_medicine` 两条用例的**期望值不同**（一条选大的一条选小的），否则「永远返回第一个」也能全绿。
##
## ---------------------------------------------------------------------------------------------
## **X2（2026-07-29）追加的三组**（§10 观察面 / §11 前瞻 / §12 死局清扫与三分类）。
##
## §10 是本文件里断言强度最吃紧的一组，因为它守的性质**在行为上完全不可观测**：
## 一条偷看了「这一步会不会掷出遭遇」的观察面策略照样跑得完，出的数只会更好看。
## 故那一组钉的不是「它做了什么决定」，而是**它能拿到什么** ——
## 签名门（`decide_observable` 只收 `ctx`、`observable_ctx` 收不到 `rng`）· 键白名单（等集）·
## 披露档门（没探过的格子一个数字键都不产，**不是产 0**）。
##
## §11 的两条主门同样是「性质」而不是「数值」：预演之后**每一条命名流的游标必须逐位回到原位**
## （泄漏了也照样出数、照样双跑一致），以及**前瞻真的改变了按哪颗按钮**（行为断言，
## 不是「常量等于 1」那种手改常量就骗得过去的门）。
##
## §12 的五条分类断言**期望值两两不同** —— 任意两行判据调换都会红。

const RUNNER := preload("res://labs/skeleton_lab/sim/loop_sim_runner.gd")
const RUNNER_SRC := "res://labs/skeleton_lab/sim/loop_sim_runner.gd"


## Product-faithful context for tests that instantiate the real WorldScreen.
## R10-08 made combat's read-only preview DTO a required composition-root
## injection; omitting it deliberately fails loud and hides every build action.
func _product_world_context(state: Dictionary, item_defs: Dictionary) -> Dictionary:
	return SkeletonMain.world_context(
		state, {}, item_defs, {}, [], false, {}, {}, BattleAssembler.load_libs())


# ---------- 1) parse_args ----------

func test_parses_a_full_command_line() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--seed", "7", "--days", "30", "--policy", "hoard", "--out", "C:/x/a.json"])
	assert_eq(String(a["error"]), "", "不该有错")
	assert_eq(int(a["seed"]), 7)
	assert_eq(int(a["days"]), 30)
	assert_eq(String(a["policy"]), "hoard")
	assert_eq(String(a["out"]), "C:/x/a.json")
	assert_eq(Array(a["policies"]), ["hoard"], "指名一条 policy 就只跑那一条")


func test_policy_all_expands_to_every_policy() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--policy", "all"])
	assert_eq(String(a["error"]), "")
	assert_eq(Array(a["policies"]), Array(RUNNER.ALL_POLICIES),
		"--policy all 必须展开成全部 policy（且顺序 = ALL_POLICIES）")
	assert_gt(Array(a["policies"]).size(), 1, "前提：ALL_POLICIES 不止一条，否则上一条断言不区分任何东西")


func test_policy_defaults_to_all() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json"])
	assert_eq(String(a["error"]), "")
	assert_eq(Array(a["policies"]), Array(RUNNER.ALL_POLICIES), "不给 --policy 时默认全跑")


func test_days_defaults_when_absent() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json"])
	assert_eq(int(a["days"]), RUNNER.DEFAULT_DAYS)


## **AF2：`--tagged-gear` 是一位零参旗标，默认关。**
## 默认那一位是「本开关落地之前的全部 `--loopsim` 留档仍可逐格对哈希」的唯一依据，
## 故它值得一条自己的门，而不是靠 `parse_args` 那本默认字典没人动。
func test_the_tagged_gear_flag_defaults_off_and_takes_no_value() -> void:
	var off := RUNNER.parse_args(["--loopsim", "--out", "a.json"])
	assert_eq(String(off["error"]), "")
	assert_false(bool(off["tagged_gear"]), "不给这一位 = 关（既有留档的可比性押在这一条上）")
	var on := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--tagged-gear", "--days", "7"])
	assert_eq(String(on["error"]), "", "零参旗标后面接别的参数必须照常解析")
	assert_true(bool(on["tagged_gear"]),
		"给了 `--tagged-gear` 就必须真的置位 —— 认得这个旗标却不置位 = 命令行说开、跑的是关，"
		+ "而产物抬头会照实印「关」，于是这种丢法只有对着命令行逐字读才看得出来")
	assert_eq(int(on["days"]), 7, "旗标不许把后一个参数吃掉")


## **AJ2：`--swap-gear` 同形，且两位互不干扰。**
## 第三条断言是那颗反空转钉：只测「开了之后 `swap_gear` 为 true」的话，一份把两个键写成同一个
## 变量的实现也会全绿（改一位另一位跟着动，而报告抬头会照实印两个「开」）。
func test_the_swap_gear_flag_defaults_off_and_is_independent_of_tagged_gear() -> void:
	var off := RUNNER.parse_args(["--loopsim", "--out", "a.json"])
	assert_eq(String(off["error"]), "")
	assert_false(bool(off["swap_gear"]), "不给这一位 = 关（既有留档的可比性押在这一条上）")
	var on := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--swap-gear", "--days", "7"])
	assert_eq(String(on["error"]), "", "零参旗标后面接别的参数必须照常解析")
	assert_true(bool(on["swap_gear"]),
		"给了 `--swap-gear` 就必须真的置位 —— 命令行说开、跑的是关，而产物抬头会照实印「关」")
	assert_eq(int(on["days"]), 7, "旗标不许把后一个参数吃掉")
	assert_false(bool(on["tagged_gear"]),
		"**两位互不干扰**：只给 `--swap-gear` 不许把 `--tagged-gear` 也打开。"
		+ "这一条是反空转 —— 两个键写成同一个变量的实现在上面三条上全绿")
	var only_tag := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--tagged-gear"])
	assert_false(bool(only_tag["swap_gear"]), "反方向同理：只给 `--tagged-gear` 不许打开换装")
	var both := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--tagged-gear", "--swap-gear"])
	assert_true(bool(both["tagged_gear"]) and bool(both["swap_gear"]), "两位都给 = 两位都开")


func test_rejects_unknown_policy() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--policy", "speedrun"])
	assert_string_contains(String(a["error"]), "--policy")


func test_rejects_missing_mode_flag() -> void:
	# 缺 --loopsim（同 combat --sim / world --worldsim 的显式声明惯例）。
	var a := RUNNER.parse_args(["--out", "a.json"])
	assert_string_contains(String(a["error"]), "--loopsim")


func test_rejects_missing_out() -> void:
	var a := RUNNER.parse_args(["--loopsim"])
	assert_string_contains(String(a["error"]), "--out")


func test_rejects_non_positive_days() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--days", "0"])
	assert_string_contains(String(a["error"]), "--days")


func test_rejects_unknown_flag() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--tagged_gear"])
	assert_string_contains(String(a["error"]), "--tagged_gear",
		"下划线写法不是本仓的旗标形状（`--tagged-gear`）—— 打错必须 fail-loud，不能静默按默认跑")
	a = RUNNER.parse_args(["--loopsim", "--out", "a.json", "--swap_gear"])
	assert_string_contains(String(a["error"]), "--swap_gear",
		"同理：`--swap-gear` 才是本仓的旗标形状，下划线写法必须 fail-loud")
	a = RUNNER.parse_args(["--loopsim", "--out", "a.json", "--turbo"])
	assert_string_contains(String(a["error"]), "--turbo")


func test_help_flag_short_circuits_validation() -> void:
	var a := RUNNER.parse_args(["--help"])
	assert_true(bool(a["help"]))
	assert_eq(String(a["error"]), "", "--help 不该因为缺 --out 报错")


## **run seed 不得为负**（D-17c）：`new_game` 对负数是「push_error + 回落 BASE_SEED」，
## 静默放行 = 报告里写着 `--seed -3` 而跑的其实是常量那一局。
func test_rejects_a_negative_run_seed() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--seed", "-3"])
	assert_string_contains(String(a["error"]), "--seed")


# ---------- 1b) `--seeds a..b[:step]` 分布扫描的参数（D-17c）----------

func test_seed_span_includes_both_endpoints() -> void:
	var span := RUNNER.parse_seed_span("1..15:7")
	assert_eq(String(span["error"]), "")
	assert_eq(Array(span["seeds"]), [1, 8, 15], "端点都含，步长 7")


func test_seed_span_defaults_to_step_one() -> void:
	var span := RUNNER.parse_seed_span("3..6")
	assert_eq(String(span["error"]), "")
	assert_eq(Array(span["seeds"]), [3, 4, 5, 6])


## 端点落不到梯子上时**不外推**（`1..20:7` 的最后一格是 15，不是 22）。
func test_seed_span_stops_inside_the_upper_bound() -> void:
	assert_eq(Array(RUNNER.parse_seed_span("1..20:7")["seeds"]), [1, 8, 15],
		"步长跨过上界就停 —— 不许多扫一条你没要的世界线")


func test_seed_span_rejects_malformed_and_reversed_and_negative() -> void:
	# 三种坏输入各一条，且**期望值不同**（都只断言 error 非空的话，「一律拒绝」也能全绿）。
	assert_string_contains(String(RUNNER.parse_seed_span("1-5")["error"]), "--seeds", "缺 `..`")
	assert_string_contains(String(RUNNER.parse_seed_span("9..2")["error"]), "--seeds", "上界小于下界")
	assert_string_contains(String(RUNNER.parse_seed_span("-1..5")["error"]), "--seeds", "run seed 不得为负")
	assert_string_contains(String(RUNNER.parse_seed_span("1..5:0")["error"]), "--seeds", "step 须 ≥ 1")


func test_seed_span_refuses_to_scan_more_than_the_cap() -> void:
	var span := RUNNER.parse_seed_span("0..%d" % [RUNNER.SCAN_MAX_SEEDS])   # = cap + 1 条
	assert_string_contains(String(span["error"]), str(RUNNER.SCAN_MAX_SEEDS), "超上限要把上限说出来")
	assert_true(Array(span["seeds"]).is_empty(), "拒绝时不许留下一份被悄悄夹短的名单")


func test_seeds_flag_feeds_the_scan_list() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--seeds", "1..15:7"])
	assert_eq(String(a["error"]), "")
	assert_eq(Array(a["seeds"]), [1, 8, 15])
	assert_eq(String(a["seeds_spec"]), "1..15:7", "原样留着命令行写法，好让报告可复算")


func test_single_seed_runs_leave_the_scan_list_empty() -> void:
	# 扫描模式的判据就是「`seeds` 非空」，故这一条钉的是模式分派本身。
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--seed", "6"])
	assert_true(Array(a["seeds"]).is_empty(), "只给 --seed 时不该进扫描模式")


func test_seed_and_seeds_are_mutually_exclusive() -> void:
	var a := RUNNER.parse_args(["--loopsim", "--out", "a.json", "--seed", "6", "--seeds", "1..15:7"])
	assert_string_contains(String(a["error"]), "互斥",
		"同时给两个说不清要跑哪个 —— 静默挑一个 = 报告与命令行对不上")


# ---------- 2) plan_routes：路线由**真实网格摘要**算出，不硬编码 ----------

## 合成摘要：出生格有两个邻居，一个**便宜但太平**、一个**贵但危险** —— 于是「最近两格」与
## 「遭遇率最高两格」必然指向**不同**的 tile。这一点是本组断言的全部力气所在：若 `plan_routes`
## 退化成「随便返回第一个邻居」，farm 与 bleed 就会撞在一起、下面两条断言至少红一条。
func _route_summary() -> Array:
	return [
		{"id": SkeletonGameState.WORLD_START_TILE, "travel_cost": 1, "bandit_activity": 0,
			"has_loot": true, "neighbors": ["tile.test.calm", "tile.test.wild"]},
		{"id": "tile.test.calm", "travel_cost": 1, "bandit_activity": 100,
			"has_loot": true, "neighbors": [SkeletonGameState.WORLD_START_TILE]},
		{"id": "tile.test.wild", "travel_cost": 9, "bandit_activity": 9000,
			"has_loot": true, "neighbors": [SkeletonGameState.WORLD_START_TILE, SkeletonGameState.BOSS_TILE]},
		{"id": SkeletonGameState.BOSS_TILE, "travel_cost": 2, "bandit_activity": 500,
			"has_loot": true, "neighbors": ["tile.test.wild"]},
	]


func test_farm_route_is_the_cheapest_neighbour_of_the_start_tile() -> void:
	var routes := RUNNER.plan_routes(_route_summary())
	assert_eq(Array(routes["farm"]), [SkeletonGameState.WORLD_START_TILE, "tile.test.calm"],
		"最近两格 = 出生格 + 它最便宜的邻居（cost 1 的 calm，不是 cost 9 的 wild）")


func test_bleed_route_heads_for_the_most_dangerous_tile() -> void:
	var routes := RUNNER.plan_routes(_route_summary())
	assert_eq(String(Array(routes["bleed"])[0]), "tile.test.wild",
		"bleed 环的头 = bandit_activity 最高那格")
	assert_ne(Array(routes["bleed"]), Array(routes["farm"]),
		"bleed 与 farm 必须真的不同 —— 相同就说明规划退化成了「随便挑一个邻居」")


func test_boss_route_hangs_off_the_boss_tile() -> void:
	var routes := RUNNER.plan_routes(_route_summary())
	assert_eq(String(Array(routes["boss"])[0]), SkeletonGameState.BOSS_TILE)
	assert_eq(String(Array(routes["boss"])[1]), "tile.test.wild", "boss 格唯一的邻居")


func test_empty_summary_degrades_to_a_single_tile_loop() -> void:
	# 网格装配失败（内容坏了）→ 三条路线退化成出生格自环，调用方照常跑得完（报告里零位移一眼看得出）。
	var routes := RUNNER.plan_routes([])
	assert_eq(Array(routes["farm"]), [SkeletonGameState.WORLD_START_TILE])
	assert_eq(Array(routes["bleed"]), [SkeletonGameState.WORLD_START_TILE])


func test_routes_from_the_real_world_grid_are_two_distinct_tiles() -> void:
	# 真内容那一半：`new_game()` 的世界确实装得出「最近两格」，且两格不同（否则 farm 环退化成原地踏步）。
	var summary := RUNNER.world_tile_summary(SkeletonGameState.new_game())
	assert_gt(summary.size(), 1, "前提：真实网格不止一格")
	var routes := RUNNER.plan_routes(summary)
	assert_eq(Array(routes["farm"]).size(), 2, "真实网格里出生格必须有邻居可往返")
	assert_ne(String(Array(routes["farm"])[0]), String(Array(routes["farm"])[1]))


# ---------- 3) decide：四条策略的决策规则（纯函数、零 RNG） ----------

const FARM_A := "tile.test.farm_a"
const FARM_B := "tile.test.farm_b"
const BLEED_A := "tile.test.bleed_a"
const BLEED_B := "tile.test.bleed_b"
const BOSS_A := "tile.test.boss_a"
const BOSS_B := "tile.test.boss_b"

## 六个 tile 两两不同 —— 「目标是 FARM_B」与「目标是 BLEED_B」因此分得出来。
func _ctx(overrides: Dictionary = {}) -> Dictionary:
	var base := {
		"tile": FARM_A, "day": 3, "hp": 100, "hp_max": 120, "can_act": true,
		"can_scavenge_here": false, "medicines": [], "equippables": [], "learnables": [],
		"current_build": SkeletonGameState.PLAYER_LOADOUT, "boss_build_unlocked": false,
		"can_fight_boss": false, "boss_defeated": 0, "phase": RUNNER.PHASE_BLEED,
		"routes": {"farm": PackedStringArray([FARM_A, FARM_B]),
			"bleed": PackedStringArray([BLEED_A, BLEED_B]),
			"boss": PackedStringArray([BOSS_A, BOSS_B])},
	}
	for k in overrides:
		base[k] = overrides[k]
	return base


func test_every_policy_fills_an_empty_gear_slot_first() -> void:
	# 装备不推进日、不掷 RNG，是纯免费的变强手段 —— 四条策略共用的第一条规则。
	var ctx := _ctx({"equippables": [{"id": "item.weapon.x", "slot": "main_hand", "score": 7}],
		"can_scavenge_here": true, "medicines": [{"id": "item.consumable.p", "heal": 10, "count": 1}],
		"hp": 10})
	for policy in RUNNER.ALL_POLICIES:
		var d := RUNNER.decide(String(policy), ctx)
		assert_eq(String(d["action"]), RUNNER.ACT_EQUIP, "policy '%s' 该先配上空槽" % [policy])
		assert_eq(String(d["target"]), "item.weapon.x")


func test_greedy_near_drinks_when_below_full_hp() -> void:
	var d := RUNNER.decide("greedy_near", _ctx({"hp": 119,
		"medicines": [{"id": "item.consumable.p", "heal": 10, "count": 1}]}))
	assert_eq(String(d["action"]), RUNNER.ACT_CONSUME, "有药且不满血就吃")
	assert_eq(String(d["target"]), "item.consumable.p")


func test_greedy_near_does_not_drink_at_full_hp() -> void:
	# 满血服药会被 `consume_deltas` fail-loud（白烧一瓶药），策略侧就不该发出这个动作。
	var d := RUNNER.decide("greedy_near", _ctx({"hp": 120, "can_scavenge_here": true,
		"medicines": [{"id": "item.consumable.p", "heal": 10, "count": 1}]}))
	assert_eq(String(d["action"]), RUNNER.ACT_SCAVENGE)


func test_hoard_never_drinks_even_at_one_hp() -> void:
	# 这是 hoard 与 greedy_near 的**唯一**差别，也是「期望治疗库存 vs 存活天数」那张对比表的支点。
	var d := RUNNER.decide("hoard", _ctx({"hp": 1, "can_scavenge_here": true,
		"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 5}]}))
	assert_ne(String(d["action"]), RUNNER.ACT_CONSUME, "hoard 从不吃药")
	assert_eq(String(d["action"]), RUNNER.ACT_SCAVENGE)


func test_greedy_and_hoard_walk_the_farm_loop_not_the_bleed_loop() -> void:
	for policy in ["greedy_near", "hoard"]:
		var d := RUNNER.decide(policy, _ctx({"tile": FARM_A}))
		assert_eq(String(d["action"]), RUNNER.ACT_MOVE)
		assert_eq(String(d["target"]), FARM_B, "'%s' 该走最近两格环，而不是 bleed 环（%s）" % [policy, BLEED_B])


func test_exploit_zero_seeks_the_dangerous_loop_while_it_still_has_blood() -> void:
	var d := RUNNER.decide("exploit_zero", _ctx({"tile": BLEED_A, "hp": 120, "phase": RUNNER.PHASE_BLEED}))
	assert_eq(String(d["target"]), BLEED_B, "还有血 → 去遭遇率最高那两格对刷，把血打空")


func test_exploit_zero_switches_to_the_farm_loop_once_the_blood_is_gone() -> void:
	# **本 harness 的靶心**：血打空之后改刷最近两格 —— 评审说的那个最优解。
	# 断言的是**具体 tile**（FARM_B ≠ BLEED_B），故「阶段切换没生效」分得出来。
	var d := RUNNER.decide("exploit_zero", _ctx({"tile": BLEED_A, "hp": 0, "phase": RUNNER.PHASE_FARM}))
	assert_eq(String(d["target"]), FARM_A,
		"血空之后该切到 farm 环（不在环上 → 环首），而不是继续走 bleed 环的 %s" % [BLEED_B])


func test_exploit_zero_never_drinks() -> void:
	var d := RUNNER.decide("exploit_zero", _ctx({"hp": 1, "can_scavenge_here": true,
		"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 9}]}))
	assert_ne(String(d["action"]), RUNNER.ACT_CONSUME, "刻意保持力竭 = 不吃药")


func test_boss_rush_learns_a_manual_before_anything_else() -> void:
	var d := RUNNER.decide("boss_rush", _ctx({"can_scavenge_here": true,
		"learnables": ["item.manual.leiyin_quan_pu"]}))
	assert_eq(String(d["action"]), RUNNER.ACT_LEARN)
	assert_eq(String(d["target"]), "item.manual.leiyin_quan_pu")


func test_boss_rush_switches_build_once_the_counter_build_is_unlocked() -> void:
	var d := RUNNER.decide("boss_rush", _ctx({"boss_build_unlocked": true,
		"current_build": SkeletonGameState.PLAYER_LOADOUT, "can_scavenge_here": true}))
	assert_eq(String(d["action"]), RUNNER.ACT_BUILD)
	assert_eq(String(d["target"]), RUNNER.BOSS_BUILD)


func test_boss_rush_challenges_only_when_every_condition_holds() -> void:
	var ready := _ctx({"boss_build_unlocked": true, "current_build": RUNNER.BOSS_BUILD,
		"can_fight_boss": true, "hp": 100, "can_scavenge_here": true})
	assert_eq(String(RUNNER.decide("boss_rush", ready)["action"]), RUNNER.ACT_BOSS,
		"站在 boss 格 + 已改练克制 build + 半血以上 → 打")
	# 三个条件各拿掉一个都不该打（否则「条件齐备」这句话没有内容）。
	var not_here := ready.duplicate(true)
	not_here["can_fight_boss"] = false
	assert_ne(String(RUNNER.decide("boss_rush", not_here)["action"]), RUNNER.ACT_BOSS, "不在 boss 格 → 不打")
	var wrong_build := ready.duplicate(true)
	wrong_build["current_build"] = SkeletonGameState.PLAYER_LOADOUT
	assert_ne(String(RUNNER.decide("boss_rush", wrong_build)["action"]), RUNNER.ACT_BOSS, "没改练克制 build → 不打")
	var bleeding := ready.duplicate(true)
	bleeding["hp"] = 30
	assert_ne(String(RUNNER.decide("boss_rush", bleeding)["action"]), RUNNER.ACT_BOSS, "半血以下 → 先回血不打")


func test_boss_rush_walks_the_boss_loop() -> void:
	var d := RUNNER.decide("boss_rush", _ctx({"tile": BOSS_A}))
	assert_eq(String(d["target"]), BOSS_B, "boss_rush 该走 boss 环而不是 farm 环（%s）" % [FARM_B])


func test_decide_is_pure_and_leaves_the_context_untouched() -> void:
	# 策略里零副作用（也零 RNG）—— 同一份 ctx 连调两次必得同一个决定。
	var ctx := _ctx({"can_scavenge_here": true})
	var before := ctx.duplicate(true)
	var first := RUNNER.decide("greedy_near", ctx)
	var second := RUNNER.decide("greedy_near", ctx)
	assert_eq(first, second, "同一份 ctx 两次决策必须相同")
	assert_eq(ctx, before, "decide 不得改动入参")


# ---------- 3b) read_ctx：真 GameState → 策略读数（阶段切换住在这里，不在 decide 里） ----------
#
# 上面那组 `decide` 测试是把 `phase` 直接喂进去的 —— 也就是说它们**一个字都没测**「什么时候该换阶段」。
# 那条转换住在 `read_ctx` 里（`hp < MIN_ACTION_HP` → 转 farm），没有下面两条就是一个没门的分支。

func _hp_set(state: Dictionary, hp: int) -> Dictionary:
	var d := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": hp,
		"source_system": "test", "reason": "fixture"})
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta")
	return next


func test_read_ctx_keeps_the_bleed_phase_while_blood_remains() -> void:
	var ctx := RUNNER.read_ctx(SkeletonGameState.new_game(), {}, {}, {"phase": RUNNER.PHASE_BLEED})
	assert_eq(String(ctx["phase"]), RUNNER.PHASE_BLEED, "满血时还在「把血打空」那一阶段")
	assert_true(bool(ctx["can_act"]), "满血当然行动得了")


func test_read_ctx_flips_to_the_farm_phase_the_moment_the_blood_is_gone() -> void:
	# exploit_zero 的靶心：血一空就转去刷最近两格。fixture 走**真实 Reducer** 把 hp 写成 0
	# （不手搓 state —— 手搓的 state 可能根本过不了 is_valid，那样测的就不是真实形状）。
	var spent := _hp_set(SkeletonGameState.new_game(), 0)
	assert_eq(SkeletonGameState.player_hp(spent), 0, "前提：hp 真的被写成 0 了")
	var ctx := RUNNER.read_ctx(spent, {}, {}, {"phase": RUNNER.PHASE_BLEED})
	assert_eq(String(ctx["phase"]), RUNNER.PHASE_FARM, "血空 = 打空阶段的目标已达成，转去刷")
	assert_false(bool(ctx["can_act"]), "且 D-13 的力竭闸此刻不成立 —— 这两件事要一起报出来")


func test_read_ctx_reports_a_fresh_tile_as_scavengeable_and_a_spent_one_as_not() -> void:
	# `can_scavenge_here` = 冷却未过 **且** 这格有掉表或正资源池 —— 两个正交条件合取（同世界屏的分工）。
	var fresh := SkeletonGameState.new_game()
	assert_true(bool(RUNNER.read_ctx(fresh, {}, {}, {})["can_scavenge_here"]),
		"新游戏站在出生格（挂着集市掉表、今日未搜）→ 可搜")
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments([SkeletonGameState.SCAVENGED_KEY,
			String(fresh["player_tile"])]),
		"op": "set", "value": int(fresh["current_day"]), "source_system": "test", "reason": "fixture"})
	var spent: Variant = Reducer.apply(fresh, [d])
	assert_not_null(spent, "前提：搜刮台账 fixture 落得进去")
	assert_false(bool(RUNNER.read_ctx(spent, {}, {}, {})["can_scavenge_here"]),
		"同日再搜同一格 → 冷却挡住（若这条也是 true，说明读数根本没接冷却判据）")
	_assert_m3_both_policy_surfaces_see_a_resource_only_tile_as_scavengeable()
	_assert_m3_runner_executes_resource_only_scavenge_without_drawing_rng()


func _assert_m3_both_policy_surfaces_see_a_resource_only_tile_as_scavengeable() -> void:
	var state := SkeletonGameState.new_game(11)
	state["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(SkeletonGameState.tile_loot_table_id(state, state["player_tile"]).is_empty(),
		"fixture must have no item loot table")
	assert_gt(SkeletonGameState.scavenge_resource_total(state, state["player_tile"]), 0,
		"fixture must have a positive resource pool")
	assert_true(bool(RUNNER.read_ctx(state, {}, {}, {})["can_scavenge_here"]),
		"scripted policy surface must use the shared source query")
	assert_true(bool(RUNNER.observable_ctx(state, {})["can_scavenge_here"]),
		"observable policy surface must use the same source query")
	var scavenge_rows: Array = []
	for candidate in RUNNER.action_candidates(state, {}):
		if String((candidate as Dictionary)["action"]) == RUNNER.ACT_SCAVENGE:
			scavenge_rows.append(candidate)
	assert_eq(scavenge_rows.size(), 1)
	assert_true(bool((scavenge_rows[0] as Dictionary)["available"]),
		"oracle/dead-end action surface must expose that same button")


func _assert_m3_runner_executes_resource_only_scavenge_without_drawing_rng() -> void:
	var state := SkeletonGameState.new_game(11)
	state["player_tile"] = "tile.qinghe.mass_grave"
	var before_hash := StateHash.of(state)
	var resources_before := SkeletonGameState.scavenge_resource_total(state, state["player_tile"])
	var commodities_before := SkeletonGameState.commodity_total(state)
	var rng := RUNNER.world_rng_for(state)
	var cursor_before := rng.snapshot_cursors()
	var acc: Dictionary = RUNNER._new_accumulators(state)
	var out: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_SCAVENGE, "target": state["player_tile"], "reason": "m3"},
		state, rng, {}, {}, acc)
	var next: Dictionary = out["state"]
	assert_ne(StateHash.of(next), before_hash, "resource transfer + cooldown ledger must really commit")
	assert_eq(SkeletonGameState.scavenge_resource_total(next, state["player_tile"]),
		resources_before - 2, "mass grave has two positive authored pools; one unit drains from each")
	assert_eq(SkeletonGameState.commodity_total(next), commodities_before + 2,
		"every drained unit must arrive in the commodity balance")
	assert_eq(int(acc["scavenges"]), 1)
	assert_eq(int(acc["items_looted"]), 0)
	assert_eq(int(acc["commodities_gathered"]), 2)
	assert_eq(rng.snapshot_cursors(), cursor_before,
		"a resource-only transfer is deterministic and must not instantiate/draw the loot stream")
	assert_true(String(out["note"]).contains("货资 2 份"))

	var repeated: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_SCAVENGE, "target": state["player_tile"], "reason": "m3-repeat"},
		next, rng, {}, {}, acc)
	assert_eq(StateHash.of(repeated["state"]), StateHash.of(next),
		"same-day repeat must be a full no-op")
	assert_eq(int(acc["scavenges"]), 1, "rejected repeats must not inflate action counts")
	assert_eq(int(acc["commodities_gathered"]), 2)
	assert_eq(rng.snapshot_cursors(), cursor_before)


# ---------- 4) best_medicine：挑最不浪费的那瓶 ----------

func _meds() -> Array:
	return [{"id": "item.small", "heal": 10, "count": 1}, {"id": "item.big", "heal": 30, "count": 1}]


func test_best_medicine_takes_the_largest_that_still_fits() -> void:
	assert_eq(String(RUNNER.best_medicine(_meds(), 40)), "item.big", "缺 40 血 → 吃 30 那瓶")


func test_best_medicine_takes_the_smallest_when_nothing_fits() -> void:
	# **期望值与上一条不同**，故「永远返回第一个/最大的」会红。
	assert_eq(String(RUNNER.best_medicine(_meds(), 5)), "item.small", "只缺 5 血 → 吃 10 那瓶，溢出最小")


# ---------- 5) detect_free_production：吸收态判定的三条分支 ----------

## 造一串日终采样。`hp` 恒定、`items` 每天 +1、`battles` 按 battles_total 平均分布。
func _samples(days: int, hp: int, battles_total: int, healed_total: int) -> Array:
	var out: Array = []
	for d in range(days + 1):
		out.append({
			"day": d, "hp": hp, "items": d,
			"healed": healed_total if d == days else 0,
			"battles": (battles_total * d) / maxi(days, 1),
		})
	return out


func test_a_zero_cost_cycle_with_real_fights_is_a_free_production_absorbing_state() -> void:
	# 评审描述的那个形状：气血收支恒为 0、物品线性增长、**打过仗**却一点血都没掉。
	var got := RUNNER.detect_free_production(_samples(30, 0, 4, 0))
	assert_eq(String(got["kind"]), "free_production")
	assert_eq(int(got["hp_level"]), 0, "报出恒定在哪个血线上")
	assert_eq(int(got["span_days"]), 30)
	assert_eq(int(got["items_gained"]), 30)
	assert_eq(int(got["battles_in_window"]), 4, "窗口内的场次要如实报出来")


func test_a_long_quiet_stretch_without_a_single_fight_is_only_a_lucky_streak() -> void:
	# **本 harness 自查时补上的判据**（首版没有它，实测把满血无遭遇顺风期误判成了吸收态）。
	# 不掉血是「没被点名」，不是「掉不动」—— 那不是吸收态。
	var got := RUNNER.detect_free_production(_samples(30, 120, 0, 0))
	assert_eq(String(got["kind"]), "lucky_streak",
		"0 场战斗的恒定窗口只能算顺风期；判成 free_production 就是把运气当成结构")
	assert_eq(int(got["battles_in_window"]), 0)


func test_a_window_kept_flat_by_drinking_is_not_free() -> void:
	# 靠吃药把血维持住不算「免费」—— 药是有代价的（要先搜到）。
	var got := RUNNER.detect_free_production(_samples(30, 50, 4, 7))
	assert_eq(String(got["kind"]), "none")
	assert_gt(int(got["healed_in_window"]), 0, "把「窗口内回血了多少」如实报出来，好让人看出是哪一条不成立")


func test_a_window_shorter_than_the_threshold_is_not_an_absorbing_state() -> void:
	var got := RUNNER.detect_free_production(_samples(RUNNER.FREE_CYCLE_MIN_DAYS - 1, 0, 3, 0))
	assert_eq(String(got["kind"]), "none", "太短的恒定段是噪声，不是吸收态")


func test_a_dropping_hp_line_never_registers_as_free() -> void:
	var falling: Array = []
	for d in range(31):
		falling.append({"day": d, "hp": 120 - d * 2, "items": d, "healed": 0, "battles": d / 5})
	var got := RUNNER.detect_free_production(falling)
	assert_eq(String(got["kind"]), "none", "血在掉 = 代价在付，不是免费循环")


func test_multiple_steps_in_one_day_collapse_to_the_day_end_reading() -> void:
	# 同一天里「先掉血再回血」不该被当成两个恒定日 —— 日终采样取最后一条、回血在日内求和。
	var stepwise: Array = []
	for d in range(20):
		stepwise.append({"day": d, "hp": 40, "items": d * 2, "healed": 0, "battles": d / 5})
		stepwise.append({"day": d, "hp": 40, "items": d * 2 + 1, "healed": 0, "battles": d / 5})
	var got := RUNNER.detect_free_production(stepwise)
	assert_eq(String(got["kind"]), "free_production")
	assert_eq(int(got["hp_level"]), 40)
	# SE1 detector 子例挂在既有采样测试下，避免让 README 的定义数因拆粒度漂移。
	_assert_satiety_detector_treats_consumption_as_an_internal_transfer()
	_assert_satiety_detector_rejects_equal_or_growing_reserve_in_a_productive_loop()
	_assert_satiety_detector_passes_only_a_qualified_productive_loop_that_loses_reserve()
	_assert_satiety_detector_keeps_no_closed_loop_separate_from_terminal_proof()
	_assert_daily_satiety_compaction_takes_the_last_balance_without_losing_counters()
	_assert_satiety_overflow_is_unsupported_in_stock_reserve_and_detector()


func _satiety_samples(end_satiety: int, end_stock: int, produced: int = 1,
		end_tile: String = FARM_A) -> Array:
	return [
		{"day": 0, "tile": FARM_A, "hp": 120, "hp_max": 120, "satiety": 20,
			"satiety_stock": 40, "items": 1, "healed": 0, "consumes": 0,
			"production_events": 0, "battles": 0},
		{"day": RUNNER.FREE_CYCLE_MIN_DAYS, "tile": end_tile, "hp": 120, "hp_max": 120,
			"satiety": end_satiety, "satiety_stock": end_stock, "items": 2, "healed": 0,
			"consumes": 1, "production_events": produced, "battles": 1},
	]


func _assert_satiety_detector_treats_consumption_as_an_internal_transfer() -> void:
	var got := RUNNER.detect_satiety_net_positive_loop(_satiety_samples(60, 0, 0))
	assert_eq(String(got["verdict"]), "n_a",
		"20+40 → 60+0 is the same reserve; without production it is not a grinding-loop candidate")


func _assert_satiety_detector_rejects_equal_or_growing_reserve_in_a_productive_loop() -> void:
	var equal := RUNNER.detect_satiety_net_positive_loop(_satiety_samples(60, 0))
	var growing := RUNNER.detect_satiety_net_positive_loop(_satiety_samples(61, 0))
	assert_eq(String(equal["verdict"]), "fail", "self-sustaining reserve is already a free loop")
	assert_eq(int(equal["reserve_delta"]), 0)
	assert_eq(String(growing["verdict"]), "fail", "net-positive reserve must fail")
	assert_eq(int(growing["reserve_delta"]), 1)


func _assert_satiety_detector_passes_only_a_qualified_productive_loop_that_loses_reserve() -> void:
	var got := RUNNER.detect_satiety_net_positive_loop(_satiety_samples(19, 40))
	assert_eq(String(got["verdict"]), "pass")
	assert_eq(int(got["reserve_delta"]), -1)
	assert_eq(int(got["production_delta"]), 1)
	assert_eq(int(got["qualified_windows"]), 1)


func _assert_satiety_detector_keeps_no_closed_loop_separate_from_terminal_proof() -> void:
	var open_path := RUNNER.detect_satiety_net_positive_loop(
		_satiety_samples(100, 0, 1, BLEED_B))
	var terminal := RUNNER.detect_satiety_net_positive_loop(
		_satiety_samples(0, 0, 0, BLEED_B), true)
	assert_eq(String(open_path["verdict"]), "n_a")
	assert_eq(String(terminal["verdict"]), "pass_terminal")


func _assert_daily_satiety_compaction_takes_the_last_balance_without_losing_counters() -> void:
	var compact := RUNNER._daily_samples([
		{"day": 2, "tile": FARM_A, "hp": 100, "items": 1, "healed": 3, "battles": 0,
			"satiety": 20, "satiety_stock": 40, "consumes": 0, "production_events": 1},
		{"day": 2, "tile": FARM_A, "hp": 110, "items": 2, "healed": 4, "battles": 1,
			"satiety": 60, "satiety_stock": 0, "consumes": 1, "production_events": 2},
	])
	assert_eq(compact.size(), 1)
	assert_eq(int((compact[0] as Dictionary)["satiety"]), 60)
	assert_eq(int((compact[0] as Dictionary)["satiety_stock"]), 0)
	assert_eq(int((compact[0] as Dictionary)["production_events"]), 2)
	assert_eq(int((compact[0] as Dictionary)["healed"]), 7)


func _market_promotion_run() -> Dictionary:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var sword: LtItemDef = defs["item.weapon.old_iron_sword"]
	var food: LtItemDef = defs["item.consumable.huipo_dan"]
	var state: Dictionary = SkeletonGameState.new_game(43)
	var satiety_delta := WorldDelta.from_dict({"target_path": SkeletonGameState.SATIETY_KEY,
		"op": "set", "value": 60, "source_system": "test", "reason": "m4_fixture"})
	state = Reducer.apply(state, [satiety_delta])
	var six_swords: Array = []
	for _i in 6:
		six_swords.append(sword.id)
	state = Reducer.apply(state, LtLootLedger.grant(state,
		{"items": six_swords, "from_table": "test.m4"}) as Array)
	var counters := {"buys": 0, "sells": 0, "consumes": 0, "moves": 0}
	var samples: Array = [RUNNER.market_survival_sample(state, defs, counters)]
	var receipts: Array = []
	var transfer_reserves: Array = [RUNNER.market_satiety_reserve(state, defs)]
	var transfer_coins: Array = [int(state[SkeletonGameState.COIN_KEY])]

	for _i in 6:
		var plan: Dictionary = SkeletonMarket.plan(state, sword.id, SkeletonMarket.SIDE_SELL)
		state = Reducer.apply(state, plan["deltas"] as Array)
		receipts.append(plan["settlement"])
		counters["sells"] = int(counters["sells"]) + 1
	transfer_reserves.append(RUNNER.market_satiety_reserve(state, defs))
	transfer_coins.append(int(state[SkeletonGameState.COIN_KEY]))
	for _i in 3:
		var plan: Dictionary = SkeletonMarket.plan(state, food.id, SkeletonMarket.SIDE_BUY)
		state = Reducer.apply(state, plan["deltas"] as Array)
		receipts.append(plan["settlement"])
		counters["buys"] = int(counters["buys"]) + 1
	transfer_reserves.append(RUNNER.market_satiety_reserve(state, defs))
	transfer_coins.append(int(state[SkeletonGameState.COIN_KEY]))

	var rng := RngService.new(43)
	for _round in 3:
		state = Reducer.apply(state, SkeletonMain.consume_deltas(state, food) as Array)
		counters["consumes"] = int(counters["consumes"]) + 1
		for target in ["tile.qinghe.bamboo_road", "tile.qinghe.town"]:
			state = SkeletonGameState.move_to(state, target, rng)["state"]
			counters["moves"] = int(counters["moves"]) + 1
	samples.append(RUNNER.market_survival_sample(state, defs, counters))
	return {"state": state, "samples": samples, "counters": counters,
		"receipts": receipts, "transfer_reserves": transfer_reserves,
		"transfer_coins": transfer_coins, "final_hash": StateHash.of(state)}


func test_m4_real_sell_buy_consume_travel_loop_is_finite_and_deterministic() -> void:
	var a: Dictionary = _market_promotion_run()
	var b: Dictionary = _market_promotion_run()
	var state: Dictionary = a["state"]
	assert_eq(int(state["current_day"]), RUNNER.FREE_CYCLE_MIN_DAYS)
	assert_eq(String(state["player_tile"]), SkeletonGameState.WORLD_START_TILE)
	assert_true(SkeletonGameState.is_run_terminal(state), "9 日真实旅程必须支付到温饱终局")
	assert_eq(a["counters"], {"buys": 3, "sells": 6, "consumes": 3, "moves": 6})
	assert_eq(a["transfer_reserves"], [191, 191, 191],
		"item->coin->food representations must preserve the conservative survival reserve")
	assert_eq(a["transfer_coins"], [0, 108, 9])
	assert_eq(int((a["receipts"] as Array)[0]["unit_price"]), 18)
	assert_eq(int((a["receipts"] as Array)[5]["coin_after"]), 108)
	assert_eq(int((a["receipts"] as Array)[6]["unit_price"]), 33)
	assert_eq(int((a["receipts"] as Array)[-1]["coin_after"]), 9)
	assert_eq(String(a["final_hash"]), String(b["final_hash"]))
	assert_eq(a["receipts"], b["receipts"], "同 seed 的 quote/receipt 序列逐位相同")
	var verdict: Dictionary = RUNNER.detect_market_satiety_loop(a["samples"])
	assert_eq(String(verdict["verdict"]), "pass")
	assert_lt(int(verdict["reserve_delta"]), 0,
		"含真实 sell→buy food→consume→travel 的闭环仍须严格消耗扩大后的生存储备")

	var bad: Array = (a["samples"] as Array).duplicate(true)
	(bad[-1] as Dictionary)["market_reserve"] = int((bad[0] as Dictionary)["market_reserve"])
	assert_eq(String(RUNNER.detect_market_satiety_loop(bad)["verdict"]), "fail",
		"故意抬高卖价/压低食物价导致自给时，负样本必须有牙")
	var toothless: Array = bad.duplicate(true)
	(toothless[-1] as Dictionary)["market_sells"] = 0
	assert_eq(String(RUNNER.detect_market_satiety_loop(toothless)["verdict"]), "n_a",
		"没有真实交易不能冒充 pass")
	var unsupported: Array = bad.duplicate(true)
	(unsupported[0] as Dictionary)["market_reserve"] = -1
	(unsupported[-1] as Dictionary)["market_reserve"] = -1
	assert_eq(String(RUNNER.detect_market_satiety_loop(unsupported)["verdict"]), "n_a",
		"unsupported verifier profile 不得伪装成零差值 failure")
	var unsupported_one_end: Array = bad.duplicate(true)
	(unsupported_one_end[0] as Dictionary)["market_reserve"] = -1
	assert_eq(String(RUNNER.detect_market_satiety_loop(unsupported_one_end)["verdict"]), "n_a",
		"single-endpoint profile drift must also be N/A")


func _m6a_market_promotion_run() -> Dictionary:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var crimes: Dictionary = SkeletonGameState.load_crime_defs()
	var powder: LtItemDef = defs["item.consumable.duyao_fen"]
	var food: LtItemDef = defs["item.consumable.huipo_dan"]
	var state: Dictionary = SkeletonGameState.new_game(43)
	state = _fixture_set(state, "player_tile", "tile.qinghe.blackwind_foothill")
	state = _fixture_set(state, SkeletonGameState.COIN_KEY, 176)
	state = Reducer.apply(state, LtLootLedger.grant(state,
		{"items": [powder.id], "from_table": "test.m6a"}) as Array)
	var counters := {"buys": 0, "sells": 0, "liquidations": 0,
		"consumes": 0, "moves": 0, "production_events": 0}
	var samples: Array = [RUNNER.market_survival_sample(state, defs, counters)]
	var transfer_reserves: Array = [RUNNER.market_satiety_reserve(state, defs)]
	var receipts: Array = []

	var liquidation: Dictionary = SkeletonMarket.plan_liquidation(
		state, powder.id, "crime#000001", crimes)
	var committed: Dictionary = SkeletonMain._commit_liquidation_plan(state, liquidation, crimes)
	state = committed["state"]
	receipts.append(committed["settlement"])
	counters["liquidations"] = 1
	transfer_reserves.append(RUNNER.market_satiety_reserve(state, defs))
	var crime_after: Dictionary = (state["wanted"] as Dictionary).duplicate(true)

	for _i in 3:
		var buy: Dictionary = SkeletonMarket.plan(state, food.id, SkeletonMarket.SIDE_BUY)
		state = Reducer.apply(state, buy["deltas"] as Array)
		receipts.append(buy["settlement"])
		counters["buys"] = int(counters["buys"]) + 1
	transfer_reserves.append(RUNNER.market_satiety_reserve(state, defs))

	var rng := RngService.new(43)
	var route: Array[String] = [
		"tile.qinghe.ruined_temple", "tile.qinghe.stone_buddha_cliff",
		"tile.qinghe.ruined_temple", "tile.qinghe.blackwind_foothill",
		"tile.qinghe.ruined_temple", "tile.qinghe.blackwind_foothill",
	]
	for i in route.size():
		var moved: Dictionary = SkeletonGameState.move_to(state, route[i], rng)
		state = moved["state"]
		counters["moves"] = int(counters["moves"]) + 1
		if i < 3:
			var consume: Variant = SkeletonMain.consume_deltas(state, food)
			assert_true(consume is Array and not (consume as Array).is_empty())
			state = Reducer.apply(state, consume as Array)
			counters["consumes"] = int(counters["consumes"]) + 1
	samples.append(RUNNER.market_survival_sample(state, defs, counters))
	return {
		"state": state, "samples": samples, "counters": counters,
		"receipts": receipts, "transfer_reserves": transfer_reserves,
		"crime_after": crime_after, "rng_cursors": rng.snapshot_cursors(),
		"final_hash": StateHash.of(state),
	}


func test_m6a_real_liquidate_buy_consume_travel_loop_is_finite_and_deterministic() -> void:
	var a: Dictionary = _m6a_market_promotion_run()
	var b: Dictionary = _m6a_market_promotion_run()
	var state: Dictionary = a["state"]
	assert_eq(int(state["current_day"]), 11)
	assert_eq(String(state["player_tile"]), "tile.qinghe.blackwind_foothill")
	assert_true(SkeletonGameState.is_run_terminal(state))
	assert_eq(a["counters"], {"buys": 3, "sells": 0, "liquidations": 1,
		"consumes": 3, "moves": 6, "production_events": 0})
	assert_eq(a["transfer_reserves"], [315, 315, 220],
		"illegal item -> coin -> food must preserve the conservative verifier reserve")
	assert_eq(int((a["receipts"] as Array)[0]["unit_price"]), 1)
	assert_eq(int((a["receipts"] as Array)[0]["coin_after"]), 177)
	assert_eq(int((a["receipts"] as Array)[1]["unit_price"]), 59)
	assert_eq(int((a["receipts"] as Array)[-1]["coin_after"]), 0)
	assert_eq(int((a["crime_after"] as Dictionary)["wanted_points"]), 20)
	assert_eq((a["crime_after"] as Dictionary)["crimes"], ["crime#000001"])
	assert_eq(String(a["final_hash"]), String(b["final_hash"]))
	assert_eq(a["receipts"], b["receipts"])
	assert_eq(a["crime_after"], b["crime_after"])
	assert_eq(a["rng_cursors"], b["rng_cursors"])
	var verdict: Dictionary = RUNNER.detect_market_satiety_loop(a["samples"])
	assert_eq(String(verdict["verdict"]), "pass")
	assert_eq(int(verdict["liquidations_delta"]), 1)
	assert_lt(int(verdict["reserve_delta"]), 0)

	var bad: Array = (a["samples"] as Array).duplicate(true)
	(bad[-1] as Dictionary)["market_reserve"] = int((bad[0] as Dictionary)["market_reserve"])
	assert_eq(String(RUNNER.detect_market_satiety_loop(bad)["verdict"]), "fail",
		"equal reserve after a real liquidation/buy/consume/travel window must fail")
	var toothless: Array = bad.duplicate(true)
	(toothless[-1] as Dictionary)["market_liquidations"] = 0
	assert_eq(String(RUNNER.detect_market_satiety_loop(toothless)["verdict"]), "n_a",
		"a synthetic window without legal sell or illicit liquidation is not evidence")


func test_satiety_stock_overflow_propagates_as_unsupported() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var one_term: Dictionary = _with_owned(SkeletonGameState.new_game(),
		"item.consumable.huipo_dan", SkeletonMarket.MAX_INT)
	assert_eq(RUNNER._satiety_stock(one_term, defs), -1,
		"owned*authored_satiety overflow must not wrap into a fake reserve")
	assert_eq(RUNNER.market_satiety_reserve(one_term, defs), -1)
	var terminal_overflow: Dictionary = one_term.duplicate(true)
	terminal_overflow = Reducer.apply(terminal_overflow, [WorldDelta.from_dict({
		"target_path": SkeletonGameState.SATIETY_KEY, "op": "set", "value": 0,
		"source_system": "test", "reason": "terminal_overflow_fixture",
	})])
	assert_true(SkeletonGameState.is_run_terminal(terminal_overflow))
	assert_eq(RUNNER.market_satiety_reserve(terminal_overflow, defs), -1,
		"terminal shortcut must not hide an unsupported stock as reserve zero")
	var terminal_samples: Array = [
		{"day": 0, "tile": FARM_A, "market_reserve": 10,
			"market_buys": 0, "market_sells": 0, "consumes": 0, "moves": 0},
		{"day": 9, "tile": FARM_A,
			"market_reserve": RUNNER.market_satiety_reserve(terminal_overflow, defs),
			"market_buys": 1, "market_sells": 1, "consumes": 1, "moves": 1},
	]
	assert_eq(String(RUNNER.detect_market_satiety_loop(terminal_samples)["verdict"]),
		"n_a", "terminal overflow endpoint must force N/A before loop comparison")

	var extra_id := "item.consumable.test_overflow_ration"
	var extra := LtItemDef.from_dict({
		"id": extra_id, "display_name": "Test Overflow Ration", "item_type": "consumable",
		"rarity": "common", "consume_effects": {"satiety": 40}, "base_value": 1,
		"tags": [],
	})
	assert_not_null(extra)
	var two_defs: Dictionary = defs.duplicate()
	two_defs[extra_id] = extra
	var safe_each: int = SkeletonMarket.MAX_INT / 40
	var cumulative: Dictionary = _with_owned(SkeletonGameState.new_game(),
		"item.consumable.huipo_dan", safe_each)
	cumulative = _with_owned(cumulative, extra_id, safe_each)
	assert_eq(RUNNER._satiety_stock(cumulative, two_defs), -1,
		"individually safe stock terms whose sum overflows must be unsupported")


func test_market_capacity_and_final_reserve_overflow_propagate_as_unsupported() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var sword_id := "item.weapon.old_iron_sword"
	var huge_stack: Dictionary = _with_owned(
		SkeletonGameState.new_game(), sword_id, SkeletonMarket.MAX_INT)
	assert_eq(RUNNER.market_satiety_capacity(huge_stack, defs), -1,
		"sellable*bid overflow must not wrap into liquid coin")
	var illegal_huge: Dictionary = _with_owned(SkeletonGameState.new_game(),
		"item.hidden_weapon.dumang_zhen", SkeletonMarket.MAX_INT)
	assert_eq(RUNNER.market_satiety_capacity(illegal_huge, defs), -1,
		"illegal sellable*black-market bid overflow must also propagate as unsupported")
	var terminal_illegal: Dictionary = illegal_huge.duplicate(true)
	terminal_illegal[SkeletonGameState.SATIETY_KEY] = 0
	assert_true(SkeletonGameState.is_valid(terminal_illegal))
	assert_eq(RUNNER.market_satiety_reserve(terminal_illegal, defs), -1,
		"terminal zero must not launder illegal liquidation overflow")
	assert_eq(RUNNER.market_satiety_reserve(terminal_illegal, {}), -1,
		"terminal zero must not launder an empty/unsupported catalog profile")

	var overflowing_wallet: Dictionary = SkeletonGameState.new_game()
	overflowing_wallet[SkeletonGameState.COIN_KEY] = SkeletonMarket.MAX_INT
	assert_true(SkeletonGameState.is_valid(overflowing_wallet))
	assert_eq(RUNNER.market_satiety_capacity(overflowing_wallet, defs), -1,
		"coin-to-satiety multiplication overflow must be unsupported")
	var terminal_wallet: Dictionary = overflowing_wallet.duplicate(true)
	terminal_wallet[SkeletonGameState.SATIETY_KEY] = 0
	assert_eq(RUNNER.market_satiety_reserve(terminal_wallet, defs), -1,
		"terminal zero must not launder coin-to-capacity overflow")

	var sum_overflow: Dictionary = _with_owned(SkeletonGameState.new_game(), sword_id, 1)
	sum_overflow[SkeletonGameState.COIN_KEY] = SkeletonMarket.MAX_INT
	assert_true(SkeletonGameState.is_valid(sum_overflow))
	assert_eq(RUNNER.market_satiety_capacity(sum_overflow, defs), -1,
		"liquid coin accumulation overflow must be unsupported")

	var reserve_overflow: Dictionary = _with_owned(
		SkeletonGameState.new_game(), "item.consumable.huipo_dan", SkeletonMarket.MAX_INT / 80)
	reserve_overflow[SkeletonGameState.COIN_KEY] = SkeletonMarket.MAX_INT / 2
	assert_true(SkeletonGameState.is_valid(reserve_overflow))
	assert_gt(RUNNER._satiety_stock(reserve_overflow, defs), 0)
	assert_gt(RUNNER.market_satiety_capacity(reserve_overflow, defs), 0)
	assert_eq(RUNNER.market_satiety_reserve(reserve_overflow, defs), -1,
		"safe stock and capacity terms whose final sum overflows must be unsupported")


func test_a26_market_capacity_evaluates_both_production_satiety_skus_and_keeps_the_best_bound() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	assert_true(defs.has("item.consumable.huipo_dan"))
	assert_true(defs.has("item.consumable.qinghe_shaobing"))
	var state := SkeletonGameState.new_game()
	state[SkeletonGameState.COIN_KEY] = 330
	(state["inventory"] as Dictionary)["owned"] = {}
	(state["inventory"] as Dictionary)["equipped"] = {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "",
	}
	assert_true(SkeletonGameState.is_valid(state))
	# Qinghe access is 9000: huipo 40/33 => 400, shaobing 20/17 => 389.
	assert_eq(RUNNER.market_satiety_capacity(state, defs), 400,
		"the verifier must evaluate every sorted production SKU and retain the maximum")


func test_a26_equal_ratio_foods_are_insertion_order_independent() -> void:
	var a := _satiety_market_item("item.consumable.a26_equal_a", 20, 10)
	var b := _satiety_market_item("item.consumable.a26_equal_b", 40, 20)
	var defs_ab: Dictionary = {a.id: a, b.id: b}
	var defs_ba: Dictionary = {b.id: b, a.id: a}
	var state := SkeletonGameState.new_game()
	state[SkeletonGameState.COIN_KEY] = 110
	(state["inventory"] as Dictionary)["owned"] = {}
	(state["inventory"] as Dictionary)["equipped"] = {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "",
	}
	assert_eq(RUNNER.market_satiety_capacity(state, defs_ab), 200)
	assert_eq(RUNNER.market_satiety_capacity(state, defs_ba), 200,
		"dictionary insertion order must never choose the verifier portfolio")


func test_a26_one_invalid_food_quote_makes_the_whole_multi_sku_proof_unsupported() -> void:
	var safe := _satiety_market_item("item.consumable.a26_safe", 20, 10)
	var overflow_quote := _satiety_market_item(
		"item.consumable.a26_quote_overflow", 1, SkeletonMarket.MAX_INT)
	var defs: Dictionary = {safe.id: safe, overflow_quote.id: overflow_quote}
	var state := SkeletonGameState.new_game()
	state[SkeletonGameState.COIN_KEY] = 100
	(state["inventory"] as Dictionary)["owned"] = {}
	(state["inventory"] as Dictionary)["equipped"] = {
		"main_hand": "", "off_hand": "", "armor": "", "accessory": "", "trinket": "",
	}
	assert_eq(RUNNER.market_satiety_capacity(state, defs), -1,
		"an invalid required quote may not be skipped in favour of a convenient SKU")


func _satiety_market_item(item_id: String, gain: int, base_value: int) -> LtItemDef:
	var item := LtItemDef.from_dict({
		"id": item_id, "display_name": item_id, "item_type": "consumable",
		"rarity": "common", "consume_effects": {"satiety": gain},
		"base_value": base_value, "tags": ["food"],
	})
	assert_not_null(item)
	return item


func _satiety_test_item(item_id: String, gain: int) -> LtItemDef:
	var item := LtItemDef.from_dict({
		"id": item_id, "display_name": "Overflow Food", "item_type": "consumable",
		"rarity": "common", "consume_effects": {"satiety": gain}, "base_value": 1,
		"tags": [],
	})
	assert_not_null(item)
	return item


func _assert_satiety_overflow_is_unsupported_in_stock_reserve_and_detector() -> void:
	var product_id := "item.consumable.test_satiety_product_overflow"
	var sum_a_id := "item.consumable.test_satiety_sum_overflow_a"
	var sum_b_id := "item.consumable.test_satiety_sum_overflow_b"
	var defs: Dictionary = {}
	defs[product_id] = _satiety_test_item(product_id, 2)
	defs[sum_a_id] = _satiety_test_item(sum_a_id, 1)
	defs[sum_b_id] = _satiety_test_item(sum_b_id, 1)
	var product_state := _with_owned(SkeletonGameState.new_game(), product_id, RUNNER.INT64_MAX)
	assert_eq(RUNNER._satiety_stock(product_state, defs), -1,
		"count × authored satiety 溢出须退出可证明域")
	var sum_state := _with_owned(SkeletonGameState.new_game(), sum_a_id, RUNNER.INT64_MAX)
	sum_state = _with_owned(sum_state, sum_b_id, 1)
	assert_eq(RUNNER._satiety_stock(sum_state, defs), -1,
		"各项合法但累计溢出也须退出可证明域")
	assert_eq(RUNNER._satiety_reserve(100, RUNNER.INT64_MAX), -1,
		"satiety + stock 溢出不得绕成负储备")

	var start_bad: Array = _satiety_samples(19, 40)
	(start_bad[0] as Dictionary)["satiety_stock"] = -1
	var end_bad: Array = _satiety_samples(19, 40)
	(end_bad[-1] as Dictionary)["satiety_stock"] = -1
	var reserve_bad: Array = _satiety_samples(19, 40)
	(reserve_bad[0] as Dictionary)["satiety"] = 100
	(reserve_bad[0] as Dictionary)["satiety_stock"] = RUNNER.INT64_MAX
	for samples in [start_bad, end_bad, reserve_bad]:
		var got: Dictionary = RUNNER.detect_satiety_net_positive_loop(samples, true)
		assert_eq(String(got["verdict"]), "n_a",
			"任一端点不可证明时不得假冒 pass/pass_terminal/fail")
		assert_string_contains(String(got["reason"]), "int64")


# ---------- 6) rank_policies：排名与三张名单 ----------

func _result(policy: String, items_kday: int, hp_kday: int, absorbing: String,
		sustaining: bool = false) -> Dictionary:
	return {
		"items_per_kday": items_kday, "hp_net_per_kday": hp_kday, "days_reached": 60,
		"absorbing": {"kind": absorbing},
		"net_nonnegative_tail": {"hp_net": 0, "items_net": 0, "nonnegative": sustaining},
	}


func test_ranking_is_by_long_run_item_rate() -> void:
	var v := RUNNER.rank_policies({
		"slow": _result("slow", 500, 0, "none"),
		"fast": _result("fast", 1333, -2000, "free_production"),
		"middling": _result("middling", 900, -1000, "none"),
	})
	assert_eq(String(v["best"]), "fast", "排的是长期产出速率，不是「活得久」")
	var order: Array = []
	for row in (v["ranking"] as Array):
		order.append(String((row as Dictionary)["policy"]))
	assert_eq(order, ["fast", "middling", "slow"])


func test_ties_break_on_blood_then_name_so_the_order_is_deterministic() -> void:
	var v := RUNNER.rank_policies({
		"b_policy": _result("b_policy", 700, -100, "none"),
		"a_policy": _result("a_policy", 700, -100, "none"),
		"rich": _result("rich", 700, 0, "none"),
	})
	var order: Array = []
	for row in (v["ranking"] as Array):
		order.append(String((row as Dictionary)["policy"]))
	assert_eq(order, ["rich", "a_policy", "b_policy"],
		"同产出先比气血，再比名字 —— 报告顺序不能随 Dictionary 迭代序漂")


func test_the_three_watch_lists_are_kept_apart() -> void:
	var v := RUNNER.rank_policies({
		"exploiter": _result("exploiter", 1300, -2000, "free_production", true),
		"stuck": _result("stuck", 200, -5000, "deadlock"),
		"lucky": _result("lucky", 700, 0, "lucky_streak"),
		"honest": _result("honest", 900, -1000, "none"),
	})
	assert_eq(Array(v["free_production"]), ["exploiter"], "免费循环名单只收结构性的那一类")
	assert_eq(Array(v["deadlocked"]), ["stuck"])
	assert_eq(Array(v["lucky_streak"]), ["lucky"], "顺风期单独一列 —— 它不是缺陷")
	assert_eq(Array(v["self_sustaining"]), ["exploiter"], "后半程不亏的那一列独立于吸收态判定")


# ---------- 7) 定点格式化（硬约束 #3：整数/定点，不用浮点） ----------

func test_fixed_point_rendering() -> void:
	assert_eq(RUNNER.fixed3(1333), "1.333")
	assert_eq(RUNNER.fixed3(0), "0.000")
	assert_eq(RUNNER.fixed3(-17142), "-17.142", "负数保号（净气血经常是负的）")
	assert_eq(RUNNER.fixed3(7), "0.007", "小数点后要补零，不能变成 0.7")


# ---------- 8) 行囊读数：墓碑键与真实物品目录 ----------

## 用**真实 Reducer**把一件物品的持有数写进 `new_game()` 的行囊（同 `LtLootLedger.grant` 走的那条路），
## 不手搓 state dict —— 手搓出来的 state 可能根本过不了 `is_valid`，那样测的就不是真实形状。
func _with_owned(state: Dictionary, item_id: String, count: int) -> Dictionary:
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["inventory", "owned", item_id]),
		"op": "set", "value": count, "source_system": "test", "reason": "fixture"})
	assert_not_null(d, "前提：fixture 的 WorldDelta 造得出来")
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 fixture delta")
	return next


func _fixture_set(state: Dictionary, target_path: String, value: Variant) -> Dictionary:
	var d := WorldDelta.from_dict({
		"target_path": target_path, "op": "set", "value": value,
		"source_system": "test", "reason": "fixture_set"})
	assert_not_null(d)
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next)
	return next as Dictionary


func _survival_fixture(run_seed: int) -> Dictionary:
	# SE1 后长跑 fixture 必须显式支付温饱。用 test-only satiety-only ration 隔离换装命题：
	# 真回魄丹同时回血，会被 boss policy 的旧回血纪律烧光，测试就变成在测 boss 重试而不是换装。
	var item_id := "item.consumable.test_survival_ration"
	var food := LtItemDef.from_dict({
		"id": item_id, "display_name": "Test Survival Ration", "item_type": "consumable",
		"rarity": "common", "consume_effects": {"satiety": 40}, "base_value": 1,
		"tags": [],
	})
	assert_not_null(food, "前提：test-only satiety-only fixture 合法")
	var items := SkeletonGameState.load_item_defs().duplicate()
	items[item_id] = food
	return {"items": items, "state": _with_owned(SkeletonGameState.new_game(run_seed), item_id, 40)}


func test_medicine_options_reads_the_real_item_catalogue() -> void:
	var items := SkeletonGameState.load_item_defs()
	assert_true(items.has("item.consumable.jinchuang_yao"), "前提：真实物品目录里有金创药")
	var state := _with_owned(SkeletonGameState.new_game(), "item.consumable.jinchuang_yao", 3)
	var meds := RUNNER.medicine_options(state, items)
	assert_eq(meds.size(), 1, "行囊里只有这一种药")
	assert_eq(String((meds[0] as Dictionary)["id"]), "item.consumable.jinchuang_yao")
	assert_eq(int((meds[0] as Dictionary)["count"]), 3)
	assert_gt(int((meds[0] as Dictionary)["heal"]), 0, "回血量从真实 def 的 consume_effects 读，不是编的")
	assert_eq(int((meds[0] as Dictionary)["satiety"]), 0,
		"hp-only medicine must not acquire an invented satiety effect")


func test_a_tombstone_key_is_never_offered_as_a_medicine() -> void:
	# D-4a 的墓碑键判据（`consume` 用光最后一个只能把计数留成 0，Reducer 无删键 op）。
	# 拿 `has()` 判会让用光的药继续被策略选中 → 每步 fail-loud 一次，harness 变成噪声发生器。
	var items := SkeletonGameState.load_item_defs()
	var state := _with_owned(SkeletonGameState.new_game(), "item.consumable.jinchuang_yao", 0)
	assert_true(RUNNER._owned(state).has("item.consumable.jinchuang_yao"), "前提：墓碑键确实还在 owned 里")
	assert_eq(RUNNER.medicine_options(state, items), [], "计数为 0 = 没有，不该被列为可服用")


func test_a_consumable_with_no_effect_is_not_offered() -> void:
	# 毒药粉没有 consume_effects → `consume` 对它返回 `[]`，选它就是一步空转。
	var items := SkeletonGameState.load_item_defs()
	assert_true(items.has("item.consumable.duyao_fen"), "前提：真实目录里有这件无效果消耗品")
	var state := _with_owned(SkeletonGameState.new_game(), "item.consumable.duyao_fen", 2)
	assert_eq(RUNNER.medicine_options(state, items), [], "无回血效果的消耗品不进候选")


func test_equippable_options_only_fill_empty_slots_and_never_swap() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _with_owned(SkeletonGameState.new_game(), "item.weapon.old_iron_sword", 1)
	var gear := RUNNER.equippable_options(state, items)
	assert_eq(gear.size(), 1, "空槽 + 手上有一把刀 → 一个候选")
	assert_eq(String((gear[0] as Dictionary)["slot"]), "main_hand")
	# 装上之后同一件东西不该再被提名（否则策略会陷入「反复装同一件」的空转）。
	var equipped: Variant = Reducer.apply(state,
		LtLootLedger.equip(state, items["item.weapon.old_iron_sword"], "main_hand") as Array)
	assert_not_null(equipped, "前提：真实 ledger + Reducer 装得上")
	assert_eq(RUNNER.equippable_options(equipped, items), [],
		"槽已占 → 不换装（本 harness 不发明「哪件更好」的评分函数）")


# ---------- 7b) AF2：`--tagged-gear` 实验开关（「只给词条、不给属性」的装备进不进动作面） ----------
#
# **绑的那次事故**：NN1 把第 0 天的保底换成镇雷符（无 `stat_mods`、只授 `status.thunder_ward`），
# AE1 用 `--loopsim` 量它的端到端净值量到 −19.0pp —— 而 AE1 自己抓出那个数不能照字面读：
# `equippable_options` 的 `score <= 0` 让镇雷符**从来没被穿上过**（10 条 seed × 28 次 equip 零命中），
# 于是那 −19.0pp 只兑现了「那把剑没了」这一半。
#
# 下面四条的期望值刻意互不相同，且**成对**（AB1 那条：凡「A 必须等于 B」的门必须配一颗
# 让 A 与 B 按构造相同的反空转钉）——「默认关」那一条若用一份**没有词条装备**的 fixture 去测，
# 两侧按构造恒等、断言永真；故同一条测试里先证明这份 fixture **分得出这一位**。

func _tagged_ids(rows: Array) -> Array:
	var out: Array = []
	for r in rows:
		out.append(String((r as Dictionary)["id"]))
	return out


## **默认关 + 反空转**：同一份 fixture 上，不给这一位 == 显式给 `false`，而 `true` 时结果**不同**。
## 第二条断言就是那颗反空转钉：没有它，一份挑不出词条装备的 fixture 会让第一条永真。
func test_the_tagged_gear_switch_is_off_by_default_and_this_fixture_can_tell() -> void:
	var items := SkeletonGameState.load_item_defs()
	assert_true(items.has("item.curio.zhenlei_fu"), "前提：真实目录里有那件只带词条的护符")
	var state := _with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.curio.zhenlei_fu", 1), "item.weapon.old_iron_sword", 1)

	var implicit := RUNNER.equippable_options(state, items)
	var explicit_off := RUNNER.equippable_options(state, items, false)
	var on := RUNNER.equippable_options(state, items, true)

	assert_eq(implicit, explicit_off,
		"不给这一位必须逐位等于显式给 false —— 这是「既有全部 --loopsim 留档仍可逐格对哈希」的前提")
	assert_ne(implicit, on,
		"反空转：这份 fixture 必须真的分得出这一位。两侧按构造相同的话，上一条断言恒真而毫无内容")
	assert_eq(_tagged_ids(implicit), ["item.weapon.old_iron_sword"],
		"关着时：只有那把净和 +7 的刀，镇雷符被 `score <= 0` 掉出去")
	assert_eq(_tagged_ids(on), ["item.weapon.old_iron_sword", "item.curio.zhenlei_fu"],
		"开着时：镇雷符进候选，且**排在最后**（score 0 < 7，排序不变 = 开关不重新给装备定价）")


## **开关只放行「四维一个数都不改、且带词条」这一类** —— 三件真实装备，三个互不相同的期望值。
## 任何一个期望值被写成常量都过不了：老铁剑两侧都在、镇雷符只在开着那侧、慧眼刺剑两侧都不在。
func test_the_switch_admits_word_only_gear_and_nothing_else() -> void:
	var items := SkeletonGameState.load_item_defs()
	for id in ["item.weapon.old_iron_sword", "item.curio.zhenlei_fu", "item.weapon.huiyan_cijian"]:
		assert_true(items.has(String(id)), "前提：真实目录里有 %s" % [id])

	assert_false(RUNNER.word_only_gear(items["item.weapon.old_iron_sword"]),
		"老铁剑：净和 +7、带词条 —— 它本来就进得来，不归这个开关管")
	assert_true(RUNNER.word_only_gear(items["item.curio.zhenlei_fu"]),
		"镇雷符：`stat_mods` 空 + 词条非空 —— 这就是开关要放行的那一类")
	assert_false(RUNNER.word_only_gear(items["item.weapon.huiyan_cijian"]),
		"慧眼刺剑：净和 −3、也带词条 —— **开关不放行它**。"
		+ "「净和为负也值这个词条」是一次价值判断，而本 harness 不许发明装备评分函数")

	var with_huiyan := _with_owned(SkeletonGameState.new_game(), "item.weapon.huiyan_cijian", 1)
	assert_eq(RUNNER.equippable_options(with_huiyan, items, true), [],
		"开关打开也选不中净和为负的那件 —— 这一条钉的是开关的**边**，不是它的存在")


## **开关必须两条动作面都接上**：`decide` 走 `read_ctx`，`decide_oracle`/`dead_end_sweep` 走
## `action_candidates`。少接一条 = 一半策略悄悄用着另一套动作面，而读数看起来完全正常。
func test_the_switch_reaches_both_action_surfaces() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _with_owned(SkeletonGameState.new_game(), "item.curio.zhenlei_fu", 1)
	var charm := "item.curio.zhenlei_fu"

	assert_eq(_tagged_ids(RUNNER.read_ctx(state, items, {}, {})["equippables"]), [],
		"read_ctx 默认关")
	assert_eq(_tagged_ids(RUNNER.read_ctx(state, items, {}, {}, true)["equippables"]), [charm],
		"read_ctx 开关接上了（四条 boss policy 与另三条老策略走这一条）")

	var off_eq: Array = []
	for c in RUNNER.action_candidates(state, items):
		if String((c as Dictionary)["action"]) == RUNNER.ACT_EQUIP:
			off_eq.append(String((c as Dictionary)["target"]))
	var on_eq: Array = []
	for c in RUNNER.action_candidates(state, items, true):
		if String((c as Dictionary)["action"]) == RUNNER.ACT_EQUIP:
			on_eq.append(String((c as Dictionary)["target"]))
	assert_eq(off_eq, [], "action_candidates 默认关")
	assert_eq(on_eq, [charm], "action_candidates 开关接上了（前瞻枚举与死局清扫走这一条）")

	# **观察面那一侧本来就没有这道过滤器** —— 这不是漏接，是 `observable_equippables` 的既有性质
	# （它的函数头把「筛不掉负收益」记成了「这让它更笨」）。钉住它，免得日后有人「顺手对齐」
	# 把 `observable_greedy` 的全部既有读数改掉而没人表态。
	assert_eq(_tagged_ids(RUNNER.observable_equippables(state, items)), [charm],
		"观察面从来不筛：开关关着它也列得出镇雷符 —— 本开关作用不到 observable_greedy")


## **端到端那一位真的接到底了**（`run_policy` → `_decide_for` → `read_ctx` → `equippable_options`）。
## 上一条钉的是两个动作面函数**自己**，钉不住「中间某一层把这个参数丢了」——
## 而丢了之后 `--loopsim` 会照常跑完、报告抬头照常印着「tagged-gear: 开」、每一格照常确定性一致，
## **只有读数是错的**。这条走真 `run_policy`（`--days 6`，够跑到第 0 天那次配上）。
##
## ⚠️ **两条断言成对，缺一不可**：第一条钉「默认那一位」，第二条是它的反空转钉 ——
## 若这一位在任何一层被丢掉，两次跑按构造相同，第一条恒真。
func test_the_switch_reaches_all_the_way_through_run_policy() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var implicit := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 1776, 6, items, tables)
	var off := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 1776, 6, items, tables, false)
	var on := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 1776, 6, items, tables, true)
	assert_eq(String(implicit["final_hash"]), String(off["final_hash"]),
		"`run_policy` 不给这一位 = 关：既有 `--loopsim` 留档的逐格可比性押在这一条上")
	assert_ne(String(on["final_hash"]), String(off["final_hash"]),
		"反空转：开着必须真的走出另一条世界线。两条 hash 相同 = 这一位在中途某一层被丢了，"
		+ "而那种丢法在报告上完全看不出来（抬头照印「开」、确定性照样一致）")
	var worn: Array = []
	for l in on["log"]:
		if String((l as Dictionary)["action"]) == RUNNER.ACT_EQUIP and bool((l as Dictionary)["changed"]):
			worn.append(String((l as Dictionary)["target"]))
	assert_true(worn.has("item.curio.zhenlei_fu"),
		"开着时那件只带词条的护符必须真的被穿上（这是本开关存在的全部理由）")


## **第二条动作面也要走到底**（`run_policy` → `_decide_for` → `decide_oracle` → `action_candidates`）。
##
## ⚠️ **这一条是补覆盖面补出来的，不是设计时想到的**：上面那两条钉在
## 「`decide_oracle` 里那一句 `action_candidates(state, item_defs, tagged_gear)` 被改回不带参数」
## 这颗变异上**全绿** —— 因为它们测的是 `action_candidates` **自己**，而漏的是**调它的那一行**。
## （X1 那条：三颗钉全红只证明我钉住了本来就想到的东西；**全绿要查覆盖面**。）
##
## `--days 3` 是实测的下界：`--days 2` 时两条 hash 相同（前瞻策略要到第 2 天才把那件护符配上），
## **用 2 天写这条门就是一条恒真的假绿**。
func test_the_switch_reaches_the_lookahead_action_surface_too() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var off := RUNNER.run_policy(RUNNER.POLICY_ORACLE, 1776, 3, items, tables, false)
	var on := RUNNER.run_policy(RUNNER.POLICY_ORACLE, 1776, 3, items, tables, true)
	assert_ne(String(on["final_hash"]), String(off["final_hash"]),
		"前瞻那条枚举路径也必须吃到这一位 —— 相同 = `decide_oracle` 调 `action_candidates` 时把它丢了")
	var worn: Array = []
	for l in on["log"]:
		if String((l as Dictionary)["action"]) == RUNNER.ACT_EQUIP and bool((l as Dictionary)["changed"]):
			worn.append(String((l as Dictionary)["target"]))
	assert_true(worn.has("item.curio.zhenlei_fu"),
		"而且差别必须是**那件护符真的被穿上**，不是别处漂了一位")


## **开关不是纯增益：它花掉一个槽。** 本 harness 只填空槽、从不换装，故镇雷符占住 trinket 之后
## 同槽的琥珀珠**再也上不了身**；而真玩家在世界屏上按得动「同槽换一件」
## （`SkeletonMain._equip_choices` 不筛、`world_screen._refresh_equip` 一颗都不 disabled）。
## 这条门把那笔机会成本钉成可读的红字，免得下一棒把开关打开后的读数当成纯增量来读。
func test_the_switch_spends_the_slot_it_fills() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _with_owned(SkeletonGameState.new_game(), "item.curio.zhenlei_fu", 1)
	var wearing: Variant = Reducer.apply(state,
		LtLootLedger.equip(state, items["item.curio.zhenlei_fu"], "trinket") as Array)
	assert_not_null(wearing, "前提：真实 ledger + Reducer 把镇雷符戴上了")
	var later := _with_owned(wearing, "item.curio.hupo_zhu", 1)
	assert_eq(RUNNER.equippable_options(later, items, true), [],
		"trinket 槽被镇雷符占着 → 后来搜出来的琥珀珠（净和 +6）进不了候选。"
		+ "**开关买来的是「词条上身」，卖掉的是「这个槽后来能装的东西」**")
	# **AJ2：这笔机会成本正是 `swap_gear` 要还的那一笔**（两条断言写在一起，好让下一个人
	# 一眼看见「关着时这个槽卖掉了、开着时它买得回来」是同一份 fixture 上的两个读数）。
	assert_eq(_tagged_ids(RUNNER.equippable_options(later, items, true, true)),
		["item.curio.hupo_zhu"],
		"`swap_gear` 开着：琥珀珠（+6）严格高于镇雷符（0）→ 换得掉它。"
		+ "**这就是 AF2 §十一.1 说的那半个缺口**（真值在两条臂中间）")


# ---------- 7c) AJ2：`--swap-gear` 实验开关（「同槽换一件」进不进动作面） ----------
#
# **绑的那次事故**：AF2 把 `--tagged-gear` 打开之后，`boss_naive` **58/58 局**在第 0 天把镇雷符
# 焊死在 trinket 槽上（它是清河镇掉表的保底），而关着的那条臂那个槽在 **36/58 局**最终装的是
# 琥珀珠(+6)/八卦盘(+7)。于是**两条臂都不是真玩家**：关着的低估这件护符（永不上身），
# 开着的高估它的代价（上了摘不下来）。AF2 自己把这一位写进了它的 §十一.1：
# 「**真值在两条臂中间，而 harness 今天到不了那里。**」
#
# 下面这一组的形状照抄 §7b（AB1 那条：凡「A 必须等于 B」的门必须配一颗反空转钉），
# 另加两条 §7b 没有的：**判据的边**（严格 `>`，同分不换）与**不会跑不完**（零代价动作的对倒）。


## 把某件装备真穿到身上（经**真** `LtLootLedger.equip` + `Reducer`，同 `_with_owned` 的纪律：
## fixture 不手搓 state —— 手搓的那份会与真实 ledger 分叉，而分叉之后这一组门测的就不是同一个东西）。
## 一条逐步日志里**真的同槽换过的那些** `[item_id]`。
##
## ⚠️ **判据刻意是「这一步落在一个已经被别的东西占着的槽上」，不是「理由串以『同槽换一件』开头」**
## —— 后者是本棒第一版写的，而它**在前瞻策略上恒为空**：`decide_oracle` 写自己的理由串
## （「按一遍 + N 天 rollout：读数最好」），根本不经过 `decide` 那两支。
## 于是那条门里的 `assert_eq(swapped, [])` **是一条因为错误的原因而为真的断言** ——
## 实测 seed 640 那一局前瞻在第 8 天真的换了主手，而第一版的探针一个都没数到。
func _slot_swaps(log: Array, items: Dictionary) -> Array:
	var worn: Dictionary = {}
	var out: Array = []
	for l in log:
		var row: Dictionary = l
		if String(row["action"]) != RUNNER.ACT_EQUIP or not bool(row["changed"]):
			continue
		var id: String = String(row["target"])
		if not items.has(id):
			continue
		var slot: String = (items[id] as LtItemDef).equip_slot
		if not String(worn.get(slot, "")).is_empty() and String(worn[slot]) != id:
			out.append(id)
		worn[slot] = id
	return out


func _wearing(state: Dictionary, items: Dictionary, item_id: String) -> Dictionary:
	var def: LtItemDef = items[item_id]
	var deltas: Variant = LtLootLedger.equip(state, def, def.equip_slot)
	assert_true(deltas is Array and not (deltas as Array).is_empty(),
		"前提：真实 ledger 接受把 %s 装到 %s" % [item_id, def.equip_slot])
	var next: Variant = Reducer.apply(state, deltas as Array)
	assert_not_null(next, "前提：Reducer 接受这条装备 delta")
	return next


## **默认关 + 反空转**：同一份 fixture 上，不给这一位 == 显式给 `false`，而 `true` 时结果**不同**。
## 第二条断言就是那颗反空转钉：没有它，一份「槽本来就空」的 fixture 会让第一条永真。
func test_the_swap_switch_is_off_by_default_and_this_fixture_can_tell() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _wearing(_with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.weapon.old_iron_sword", 1), "item.weapon.liufeng_dao", 1),
		items, "item.weapon.old_iron_sword")

	var implicit := RUNNER.equippable_options(state, items)
	var explicit_off := RUNNER.equippable_options(state, items, false, false)
	var on := RUNNER.equippable_options(state, items, false, true)

	assert_eq(implicit, explicit_off,
		"不给这一位必须逐位等于显式给 false —— 这是「既有全部 --loopsim 留档仍可逐格对哈希」的前提")
	assert_ne(implicit, on,
		"反空转：这份 fixture 必须真的分得出这一位。两侧按构造相同的话，上一条断言恒真而毫无内容")
	assert_eq(implicit, [], "关着时：主手被老铁剑占着，流风刀（+15）进不了候选 —— 这就是「从不换装」")
	assert_eq(_tagged_ids(on), ["item.weapon.liufeng_dao"],
		"开着时：流风刀（+15）严格高于老铁剑（+7）→ 提名它")
	# ⚠️ **先断长度再索引**：这一位是本棒的变异钉 M1 当场教的 —— 第一版直接写 `on[0]`，
	# 而 M1（开关变空操作）让 `on` 是空数组 → 「Out of bounds」把这条门的红字整个淹进
	# `Unexpected Errors`（X2 那条：**红得对 ≠ 红得干净**）。
	assert_eq(on.size(), 1, "前提：开着时恰好提名一件（否则下面那条索引读的是别的东西）")
	if on.size() == 1:
		assert_eq(String((on[0] as Dictionary)["replaces"]), "item.weapon.old_iron_sword",
			"换装那一行必须照实记下换下了谁 —— 逐步日志与判据②的处置计数都读这一格")
	# **空槽那一支的 `replaces` 必须是空串**，两支的形状才对得齐（消费方一个 `is_empty()` 就分得开）。
	# ⚠️ 这一条用**另一份真 fixture**：第一版我写成「往空表尾巴上拼一个 `{"replaces": ""}` 再读」，
	# **那是一条恒真的断言**（读的是我自己刚拼进去的那个值），本棒自查时删掉了。
	var empty_slot := _with_owned(SkeletonGameState.new_game(), "item.curio.hupo_zhu", 1)
	var fill := RUNNER.equippable_options(empty_slot, items, false, true)
	assert_eq(_tagged_ids(fill), ["item.curio.hupo_zhu"], "前提：空槽那一支给得出一行")
	if fill.size() == 1:
		assert_eq(String((fill[0] as Dictionary)["replaces"]), "",
			"空槽那一支的 `replaces` 是空串 —— 开关开着也不许把「填空槽」记成「换装」")


## **判据的边：严格更高才换。** 三种情形、三个互不相同的期望值 ——
## 任何一个期望值被写成常量都过不了。
##
## ⚠️ **中间那条（同分不换）是把 `>` 放松成 `>=` 这颗变异的唯一靶子**，而它用的不是假想内容：
## 今天真实目录里 `tiegu_jia` / `bugui_ruanjia` / `fanzhen_zhanpao` **三件甲的净和都是 6**。
func test_the_swap_only_admits_a_strictly_higher_score_in_the_same_slot() -> void:
	var items := SkeletonGameState.load_item_defs()
	for id in ["item.weapon.liufeng_dao", "item.weapon.qingfeng_ruan_jian", "item.armor.tiegu_jia",
			"item.armor.fanzhen_zhanpao", "item.curio.hupo_zhu", "item.curio.bagua_pan"]:
		assert_true(items.has(String(id)), "前提：真实目录里有 %s" % [id])
	assert_eq(RUNNER.gear_score(items["item.armor.tiegu_jia"]),
		RUNNER.gear_score(items["item.armor.fanzhen_zhanpao"]),
		"前提：这两件甲今天的净和真的相等 —— 相等这件事没了的话下面那条「同分不换」是空的")

	var worse := _wearing(_with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.weapon.liufeng_dao", 1), "item.weapon.qingfeng_ruan_jian", 1),
		items, "item.weapon.liufeng_dao")
	assert_eq(RUNNER.equippable_options(worse, items, false, true), [],
		"更差不换：青锋软剑（+13）< 流风刀（+15）—— 开关不是「换成任何一件」")

	var tie := _wearing(_with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.armor.tiegu_jia", 1), "item.armor.fanzhen_zhanpao", 1),
		items, "item.armor.tiegu_jia")
	assert_eq(RUNNER.equippable_options(tie, items, false, true), [],
		"**同分不换**（严格 `>`）：两件净和都是 6 —— 放松成 `>=` 就是一对无限互换的零代价动作，"
		+ "而 `StateHash` 每步都在变 ⇒ 死锁闸抓不住 ⇒ 一路跑到 step_budget_exhausted")

	var better := _wearing(_with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.curio.hupo_zhu", 1), "item.curio.bagua_pan", 1), items, "item.curio.hupo_zhu")
	assert_eq(_tagged_ids(RUNNER.equippable_options(better, items, false, true)),
		["item.curio.bagua_pan"], "更高才换：八卦盘（+7）> 琥珀珠（+6）")


## **换装不会退化成「每步都换」** —— 这一位棒书要求在写代码之前想清，这条门是它的落地。
##
## 机制：换装是**零代价**动作（`LtLootLedger.equip` 只写一条 delta，不推进天数、不掷 RNG、无冷却），
## 而 `decide` 的第一条就是「有得配就先配上」。若判据允许来回换，`StateHash` **每步都在变**
## ⇒ `stall` 永不累加 ⇒ **死锁闸抓不住它**，报告上看到的只会是一堆 `step_budget_exhausted`。
## 严格 `>` 让每个槽的 `gear_score` **严格单调递增** ⇒ 每槽换装次数 ≤ 该槽持有的不同物品数 ⇒ 有界。
##
## 两条断言成对：①静态（穿上最好的那件之后同槽再无候选，哪怕手上还攥着另外两件）
## ②端到端（真跑到天数上限或合法温饱终局，不撞步数预算，且真的换过装）。
func test_the_swap_cannot_run_forever_because_each_slot_score_strictly_climbs() -> void:
	var fixture := _survival_fixture(13)
	var items: Dictionary = fixture["items"]
	var tables := SkeletonGameState.load_loot_tables()
	var hoard := SkeletonGameState.new_game()
	for id in ["item.armor.xuanwu_zhongjia", "item.armor.tiegu_jia", "item.armor.bugui_ruanjia",
			"item.armor.fanzhen_zhanpao", "item.armor.qingzhu_jia"]:
		hoard = _with_owned(hoard, String(id), 1)
	var topped := _wearing(hoard, items, "item.armor.xuanwu_zhongjia")   # 净和 +10，全仓最高的甲
	assert_eq(RUNNER.equippable_options(topped, items, false, true), [],
		"穿上净和最高的那件之后，同槽另外四件一件都提名不了 —— 每个槽的分只升不降，故走不回去")

	# 显式持有同槽优劣两件并穿着劣件，不再把「何时掉出可换装备」押在某个 seed 上。
	var initial: Dictionary = fixture["state"]
	initial = _with_owned(_with_owned(initial, "item.weapon.old_iron_sword", 1),
		"item.weapon.liufeng_dao", 1)
	initial = _wearing(initial, items, "item.weapon.old_iron_sword")
	initial = _fixture_set(initial, "current_day", 59)
	var run := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 13, 60, items, tables, false, true,
		initial)
	assert_eq(String(run["stop_reason"]), "days_reached",
		"从第 59 天跑到第 60 天必须正常收口；step_budget_exhausted 表示换装对倒")
	var swapped: Array = []
	for row_v in run["log"]:
		var row: Dictionary = row_v
		if String(row["action"]) == RUNNER.ACT_EQUIP and bool(row["changed"]) \
				and String(row["target"]) == "item.weapon.liufeng_dao":
			swapped.append(row)
	assert_eq(swapped.size(), 1,
		"反空转：显式穿着老铁剑开局后，必须恰好一次换成流风刀")
	assert_lt((run["log"] as Array).size(), 60 * RUNNER.STEPS_PER_DAY_BUDGET / 4,
		"步数必须远低于预算（60×%d）—— 对倒的形状是步数贴着预算跑满而天数推不动" % [
			RUNNER.STEPS_PER_DAY_BUDGET])


## **开关必须两条动作面都接上**：`decide` 走 `read_ctx`，`decide_oracle`/`dead_end_sweep` 走
## `action_candidates`。少接一条 = 一半策略悄悄用着另一套动作面，而读数看起来完全正常。
func test_the_swap_reaches_both_action_surfaces() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _wearing(_with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.weapon.old_iron_sword", 1), "item.weapon.liufeng_dao", 1),
		items, "item.weapon.old_iron_sword")
	var better := "item.weapon.liufeng_dao"

	assert_eq(_tagged_ids(RUNNER.read_ctx(state, items, {}, {})["equippables"]), [],
		"read_ctx 默认关")
	assert_eq(_tagged_ids(RUNNER.read_ctx(state, items, {}, {}, false, true)["equippables"]),
		[better], "read_ctx 开关接上了（四条 boss policy 与另三条老策略走这一条）")

	var off_eq: Array = []
	for c in RUNNER.action_candidates(state, items):
		if String((c as Dictionary)["action"]) == RUNNER.ACT_EQUIP:
			off_eq.append(String((c as Dictionary)["target"]))
	var on_eq: Array = []
	for c in RUNNER.action_candidates(state, items, false, true):
		if String((c as Dictionary)["action"]) == RUNNER.ACT_EQUIP:
			on_eq.append(String((c as Dictionary)["target"]))
	assert_eq(off_eq, [], "action_candidates 默认关")
	assert_eq(on_eq, [better], "action_candidates 开关接上了（前瞻枚举与死局清扫走这一条）")

	# **观察面那一侧只填空槽，且本开关刻意不接它** —— 这与 §7b 那条不对称**方向相反**：
	# 观察面在「筛不筛负收益」上比策略面**宽**，在「换不换装」上比它**窄**。
	# 钉住它，免得日后有人「顺手对齐」把 `observable_greedy` 的全部既有读数改掉而没人表态。
	assert_eq(RUNNER.observable_equippables(state, items), [],
		"观察面从来只填空槽：`swap_gear` 开着它也换不了装 —— 本开关作用不到 observable_greedy")


## **端到端那一位真的接到底了**（`run_policy` → `_decide_for` → `read_ctx` → `equippable_options`）。
## 上一条钉的是两个动作面函数**自己**，钉不住「中间某一层把这个参数丢了」——
## 而丢了之后 `--loopsim` 会照常跑完、报告抬头照常印着「swap-gear: 开」、每一格照常确定性一致，
## **只有读数是错的**。
##
## ⚠️ **两条断言成对，缺一不可**：第一条钉「默认那一位」，第二条是它的反空转钉。
func test_the_swap_reaches_all_the_way_through_run_policy() -> void:
	var fixture := _survival_fixture(13)
	var items: Dictionary = fixture["items"]
	var tables := SkeletonGameState.load_loot_tables()
	var initial: Dictionary = fixture["state"]
	initial = _with_owned(_with_owned(initial, "item.weapon.old_iron_sword", 1),
		"item.weapon.liufeng_dao", 1)
	initial = _wearing(initial, items, "item.weapon.old_iron_sword")
	initial = _fixture_set(initial, "current_day", 59)
	var implicit := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 13, 60, items, tables,
		false, false, initial)
	var off := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 13, 60, items, tables,
		false, false, initial)
	var on := RUNNER.run_policy(RUNNER.POLICY_BOSS_NAIVE, 13, 60, items, tables,
		false, true, initial)
	assert_eq(String(implicit["final_hash"]), String(off["final_hash"]),
		"`run_policy` 不给这一位 = 关：既有 `--loopsim` 留档的逐格可比性押在这一条上")
	assert_ne(String(on["final_hash"]), String(off["final_hash"]),
		"反空转：开着必须真的走出另一条世界线。两条 hash 相同 = 这一位在中途某一层被丢了，"
		+ "而那种丢法在报告上完全看不出来（抬头照印「开」、确定性照样一致）")
	var swapped: Array = []
	for row_v in on["log"]:
		var row: Dictionary = row_v
		if String(row["action"]) == RUNNER.ACT_EQUIP and bool(row["changed"]) \
				and String(row["target"]) == "item.weapon.liufeng_dao":
			swapped.append(row)
	assert_eq(swapped.size(), 1,
		"而且差别必须是显式同槽换上流风刀，不是别处漂了一位")


## **第二条动作面也要走到底**（`decide_oracle` → `action_candidates` 那**一行调用**）。
##
## ⚠️ **这一条钉的是调用点而不是被调用者** —— AF2 的 M5 正是栽在这上面：上面那两条测的是
## `action_candidates` 自己，漏的是 `decide_oracle` 里**调它的那一行**（把参数丢掉时它们全绿）。
##
## **做法刻意不是「跑一局比 hash」**：本棒实测（报告 §六）前瞻策略在 `--days 10` 的十三条 seed 上
## **一次同槽换装都没执行过**，故那种写法要么恒真、要么只能靠 hash 漂移间接说话。
## 这里改成一份**按构造只剩一个可用动作**的局面：倒地（`can_act=false` ⇒ 出行/搜刮/挑战全不可用）
## + 上限已折到底（`can_rally=false`）+ 行囊无药无秘籍 + 另三套 build 未解锁
## ⇒ **关着时一个可用动作都没有，开着时恰好一个：同槽换那一件。**
## 于是 `decide_oracle` 的返回值本身就是那一行有没有吃到这一位的读数，且它只跑一次 rollout。
func test_the_swap_reaches_the_lookahead_action_surface_too() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var dead := _hp_max_set(_hp_set(_wearing(_with_owned(_with_owned(
		SkeletonGameState.new_game(43), "item.weapon.old_iron_sword", 1),
		"item.weapon.liufeng_dao", 1), items, "item.weapon.old_iron_sword"), 0),
		SkeletonGameState.COLLAPSE_HP_MAX_FLOOR)

	assert_false(RUNNER.has_available_action(dead, items, false, false),
		"前提：关着时这份局面一个动作都按不动（这一条一旦破了，下面那条 assert_ne 就没有靶子）")
	assert_true(RUNNER.has_available_action(dead, items, false, true),
		"前提：开着时恰好多出那一颗「同槽换一件」")

	var off := RUNNER.decide_oracle(dead, RUNNER.world_rng_for(dead), items, tables,
		{}, false, false, false)
	var on := RUNNER.decide_oracle(dead, RUNNER.world_rng_for(dead), items, tables,
		{}, false, false, true)
	assert_ne(String(off["action"]), RUNNER.ACT_EQUIP,
		"关着时前瞻枚举不到换装，只能退回「无任何可用动作」那条兜底")
	assert_eq(String(on["action"]), RUNNER.ACT_EQUIP,
		"开着时前瞻必须选中它 —— 选不中 = `decide_oracle` 调 `action_candidates` 时把这一位丢了")
	assert_eq(String(on["target"]), "item.weapon.liufeng_dao",
		"而且换上的必须是同槽那件更高的，不是别处漂了一位")


## **SE1 重锚**：旧 seed=640/day=10 的 oracle 世界线会先被温饱终局截断，不能再拿它当换装反空转钉。
## 上一条守 `decide_oracle → action_candidates`；本条再从唯一 dispatcher `_decide_for` 调进去，
## 用按构造的唯一动作证明 `swap_gear` 没在分派层丢失。两条都读动作与 target，不借理由串判定。
func test_the_swap_flag_reaches_the_oracle_dispatcher_and_selects_a_real_swap() -> void:
	var fixture := _survival_fixture(10)
	var items: Dictionary = fixture["items"]
	var tables := SkeletonGameState.load_loot_tables()
	var initial: Dictionary = fixture["state"]
	initial = _with_owned(_with_owned(initial, "item.weapon.old_iron_sword", 1),
		"item.weapon.liufeng_dao", 1)
	initial = _wearing(initial, items, "item.weapon.old_iron_sword")
	initial = _hp_max_set(_hp_set(initial, 0), SkeletonGameState.COLLAPSE_HP_MAX_FLOOR)
	var before := StateHash.of(initial)
	var off := RUNNER._decide_for(RUNNER.POLICY_ORACLE, initial, RUNNER.world_rng_for(initial),
		items, tables, {}, {"seen": {}}, false, false)
	var on := RUNNER._decide_for(RUNNER.POLICY_ORACLE, initial, RUNNER.world_rng_for(initial),
		items, tables, {}, {"seen": {}}, false, true)
	assert_ne(String(off["action"]), RUNNER.ACT_EQUIP, "关着时 dispatcher 不得凭空枚举同槽换装")
	assert_eq(String(on["action"]), RUNNER.ACT_EQUIP,
		"开着时 dispatcher 必须把 swap_gear 传到 oracle 动作面")
	assert_eq(String(on["target"]), "item.weapon.liufeng_dao",
		"唯一入选的必须是同槽更优的流风刀")
	assert_eq(StateHash.of(initial), before, "dispatcher/preview 必须保持输入 state 纯净")


## **两位开关正交，且每一位都只让动作面变大** —— 这条是 AF2 §十二.2 那句判据的静态一半
## （动态那一半在 §13 主门里，它对着真世界屏比）。
##
## fixture 按构造让四种组合给出**四个互不相同的集合**：主手穿着老铁剑(+7)、行囊里躺着
## 流风刀(+15，同槽更高)、镇雷符(trinket 空槽、只带词条)、琥珀珠(trinket 空槽、+6)。
func test_the_two_switches_are_orthogonal_and_only_grow_the_action_surface() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	for id in ["item.weapon.old_iron_sword", "item.weapon.liufeng_dao",
			"item.curio.zhenlei_fu", "item.curio.hupo_zhu"]:
		state = _with_owned(state, String(id), 1)
	state = _wearing(state, items, "item.weapon.old_iron_sword")

	var base := _tagged_ids(RUNNER.equippable_options(state, items, false, false))
	var tag := _tagged_ids(RUNNER.equippable_options(state, items, true, false))
	var swp := _tagged_ids(RUNNER.equippable_options(state, items, false, true))
	var both := _tagged_ids(RUNNER.equippable_options(state, items, true, true))
	base.sort(); tag.sort(); swp.sort(); both.sort()

	assert_eq(base, ["item.curio.hupo_zhu"], "两位全关：只有那一颗填空槽的琥珀珠")
	assert_eq(tag, ["item.curio.hupo_zhu", "item.curio.zhenlei_fu"], "只开 tagged：多一件只带词条的")
	assert_eq(swp, ["item.curio.hupo_zhu", "item.weapon.liufeng_dao"], "只开 swap：多一件同槽更高的")
	assert_eq(both, ["item.curio.hupo_zhu", "item.curio.zhenlei_fu", "item.weapon.liufeng_dao"],
		"两位都开 = 两位各自那一件都在 —— **正交**：一位的效果不依赖另一位")
	for x in base:
		assert_true(tag.has(x) and swp.has(x) and both.has(x),
			"单调：打开任何一位都不许**拿走**一颗按钮（%s 掉了）" % [x])
	assert_gt(both.size(), base.size(), "严格更大：两位都开之后动作面必须真的多出东西")

	# **AF2 §十二.2 那句判据的另一半，在同一份 fixture 上量出来**：
	# 「改完之后 harness 的动作面必须是真玩家动作面的**子集**且**严格更大**」。
	# 屏那一侧走真 `world_context`（D3 那条纪律：留档/对比类工具不许自己拼一份给产品代码看的输入）。
	var screen: Array = []
	for row in _product_world_context(state, items)["equippables"]:
		screen.append(String((row as Dictionary)["id"]))
	screen.sort()
	assert_eq(screen, ["item.curio.hupo_zhu", "item.curio.zhenlei_fu",
		"item.weapon.liufeng_dao", "item.weapon.old_iron_sword"],
		"屏那一侧列出**全部四件**（含已穿在身上的老铁剑）—— 它不筛属性、也不筛「槽已占」")
	for x in both:
		assert_true(screen.has(x),
			"**子集**：两位全开之后 harness 仍不许要按玩家按不到的按钮（%s 不在屏上）" % [x])
	assert_lt(both.size(), screen.size(),
		"**仍是真子集**：屏 4 颗 · harness 两位全开 3 颗（差的那一颗是「换成更差的」）"
		+ "—— 这一位是本开关**没有**补上的那半个缺口，写成断言免得下一棒把它当成已经追平")


func test_learnable_manuals_only_lists_manuals_that_unlock_a_locked_build() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	# 雷音拳谱解锁一击流（`BUILD_UNLOCK_SKILL` 登记过）；吸魂掌谱**刻意不解锁任何 build**。
	var with_both := _with_owned(_with_owned(state, "item.manual.leiyin_quan_pu", 1),
		"item.manual.xihun_zhang_pu", 1)
	assert_eq(RUNNER.learnable_manuals(with_both, items), ["item.manual.leiyin_quan_pu"],
		"只列真能解锁 build 的那本；纯战利品秘籍参悟了也换不了 build，列出来是假选项")


func test_a_manual_already_learnt_drops_off_the_list() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _with_owned(SkeletonGameState.new_game(), "item.manual.leiyin_quan_pu", 1)
	assert_eq(RUNNER.learnable_manuals(state, items).size(), 1, "前提：没学之前它在候选里")
	var learnt: Variant = Reducer.apply(state,
		LtLootLedger.learn(state, items["item.manual.leiyin_quan_pu"]) as Array)
	assert_not_null(learnt, "前提：真实 ledger 学得会")
	assert_eq(RUNNER.learnable_manuals(learnt, items), [],
		"学过的不再提名（再学一次是 ledger 的幂等退化 = 一步空转）")


# ---------- 8b) 分布扫描的聚合（D-17c）：纯函数，用合成行钉 ----------
#
# **fixture 刻意让每一栏的答案互不相同**：存活天数 {2, 2, 41, 60} → 取值集合 3 个、中位数不等于任一端点；
# 死锁两条落在**不同**的天（否则直方图退化成一根柱子，「按天分桶」这件事就没被测到）；
# 首战三种结果都出现过（只有 win/lose 两档时「永远返回第一个 key」也能蒙对胜率）。

func _scan_run(run_seed: int, days: int, absorbing: String, deadlock_day: int,
		first_battle: String) -> Dictionary:
	return {
		"run_seed": run_seed, "days_reached": days, "stop_reason":
			"deadlock" if absorbing == "deadlock" else "days_reached",
		"absorbing": absorbing, "deadlock_day": deadlock_day, "first_battle": first_battle,
		"hp_end": 0, "items_end": 3, "battles_fought": 1,
		"satiety_invariant": "n_a", "satiety_qualified_windows": 0,
		"final_hash": "hash%d" % [run_seed], "rerun_identical": true,
	}


func _scan_fixture() -> Array:
	return [
		_scan_run(1, 2, "deadlock", 2, "lose"),
		_scan_run(8, 2, "deadlock", 2, "lose"),
		_scan_run(15, 41, "deadlock", 41, "win"),
		_scan_run(22, 60, "free_production", -1, "none"),
	]


func test_scan_reports_the_distinct_survival_days_and_the_median() -> void:
	var sc := RUNNER.scan_summary("greedy_near", _scan_fixture())
	assert_eq(Array(sc["days_distinct"]), [2, 41, 60], "取值集合去重且升序")
	assert_eq(int(sc["days_distinct_count"]), 3)
	# 4 个样本 {2, 2, 41, 60} → 中间两个是 2 与 41 → 整数平均 21。
	# **刻意不等于任何一个样本值**：中位数若被实现成「取第一个/最大/最小」，这条就红。
	assert_eq(int(sc["days_median"]), 21, "偶数样本取两个中间数的整数平均")
	assert_eq(int(sc["days_min"]), 2)
	assert_eq(int(sc["days_max"]), 60)


func test_scan_counts_deadlocks_and_buckets_them_by_the_day_they_hit() -> void:
	var sc := RUNNER.scan_summary("greedy_near", _scan_fixture())
	assert_eq(int(sc["deadlock_count"]), 3, "四条里三条走进死锁")
	assert_eq(int(sc["deadlock_rate_bp"]), 7500, "3/4 = 75.00%（万分比定点，硬约束 #3）")
	assert_eq(RUNNER.percent_bp(int(sc["deadlock_rate_bp"])), "75.00%")
	assert_eq(sc["deadlock_histogram"], [{"value": 2, "count": 2}, {"value": 41, "count": 1}],
		"直方图按天分桶、按天升序；两条撞同一天要合并成计数 2")


func test_scan_measures_the_first_fight_only_over_the_runs_where_one_happened() -> void:
	var sc := RUNNER.scan_summary("greedy_near", _scan_fixture())
	assert_eq(int(sc["first_battle_fought"]), 3, "第四条一场都没打起来（none），不进分母")
	assert_eq(int(sc["first_battle_win_rate_bp"]), 3333, "1 胜 / 3 场 = 33.33%")
	assert_eq(int(sc["first_battle_loss_rate_bp"]), 6666, "2 负 / 3 场 = 66.66%")
	assert_eq(sc["first_battle"],
		[{"name": "lose", "count": 2}, {"name": "none", "count": 1}, {"name": "win", "count": 1}],
		"逐档计数按名字典序（报告要逐位可复算）")


func test_scan_tallies_which_absorbing_states_were_hit() -> void:
	var sc := RUNNER.scan_summary("greedy_near", _scan_fixture())
	assert_eq(sc["absorbing"],
		[{"name": "deadlock", "count": 3}, {"name": "free_production", "count": 1}],
		"吸收态命中数逐档报出来 —— 死锁与免费生产是两件不同的坏事，不许并成一个数")


func _assert_scan_tallies_satiety_pass_fail_and_na_without_calling_na_a_pass() -> void:
	var rows := _scan_fixture()
	(rows[0] as Dictionary)["satiety_invariant"] = "pass"
	(rows[0] as Dictionary)["satiety_qualified_windows"] = 3
	(rows[1] as Dictionary)["satiety_invariant"] = "fail"
	(rows[1] as Dictionary)["satiety_qualified_windows"] = 2
	(rows[2] as Dictionary)["satiety_invariant"] = "pass_terminal"
	var inv: Dictionary = RUNNER.scan_summary("greedy_near", rows)["satiety_invariant"]
	assert_eq(inv["counts"], [
		{"name": "fail", "count": 1}, {"name": "n_a", "count": 1},
		{"name": "pass", "count": 1}, {"name": "pass_terminal", "count": 1},
	])
	assert_eq(int(inv["qualified_windows"]), 5)
	assert_eq(Array(inv["fail_seeds"]), [8])
	assert_false(bool(inv["pass"]), "one fail must fail the aggregate even when other rows are terminal or N/A")


## **接线门**：判据是「存活天数取值集合 size ≥ `WIRING_GATE_MIN_DISTINCT_DAYS`」。
## 两条用例的期望值**相反**，且失败那条用的正是 run seed 完全没接时的形状（每一格逐位相同 → size 1）。
func test_the_wiring_gate_fails_when_every_world_line_collapses_onto_the_same_one() -> void:
	var flat: Array = []
	for i in 29:
		flat.append(_scan_run(1 + i * 7, 2, "deadlock", 2, "lose"))   # 29 格、同一个结局
	var g: Dictionary = RUNNER.scan_summary("greedy_near", flat)["wiring_gate"]
	assert_eq(int(g["distinct_days"]), 1, "run seed 没接上时 29 条世界线是同一条")
	assert_false(bool(g["pass"]), "size = 1 必须不通过 —— 这正是这道门存在的理由")


func test_the_wiring_gate_passes_once_the_survival_days_really_spread_out() -> void:
	var spread: Array = []
	for i in 29:
		spread.append(_scan_run(1 + i * 7, i * 2, "deadlock", i * 2, "lose"))   # 29 个不同取值
	var g: Dictionary = RUNNER.scan_summary("greedy_near", spread)["wiring_gate"]
	assert_eq(int(g["distinct_days"]), 29)
	assert_true(bool(g["pass"]))
	assert_gt(29, RUNNER.WIRING_GATE_MIN_DISTINCT_DAYS,
		"前提：阈值小于 29，否则上面那条不区分任何东西")
	_assert_scan_tallies_satiety_pass_fail_and_na_without_calling_na_a_pass()
	_assert_the_wiring_gate_is_na_when_every_run_hits_satiety_terminal_first()


func _assert_the_wiring_gate_is_na_when_every_run_hits_satiety_terminal_first() -> void:
	var terminal_rows: Array = []
	for i in 29:
		terminal_rows.append(_scan_run(1 + i * 7, 5 + i % 3, "run_terminal", -1, "none"))
	var g: Dictionary = RUNNER.scan_summary("observable_greedy", terminal_rows)["wiring_gate"]
	assert_false(bool(g["applicable"]), "终局压缩存活天数时不该把旧接线门判成失败")
	assert_false(bool(g["pass"]), "N/A 与 PASS 必须分开，不能把不可判读算作证据")
	assert_string_contains(String(g["reason"]), "温饱终局")


func test_scan_row_keeps_a_day_zero_deadlock_apart_from_no_deadlock_at_all() -> void:
	# `deadlock_day` 的「没有」用 **-1** 表示，不是 0 —— 0 是「第 0 天就死锁」这个真实取值。
	# 用 0 当哨兵会让直方图凭空多出一根第 0 天的柱子，而那是最容易被当成结论引用的一根。
	var dead := RUNNER.scan_row(_fake_run(0, "deadlock", 0, "lose"), true)
	var alive := RUNNER.scan_row(_fake_run(60, "none", 0, "win"), true)
	assert_eq(int(dead["deadlock_day"]), 0, "第 0 天死锁 → 0")
	assert_eq(int(alive["deadlock_day"]), -1, "根本没死锁 → -1")


func test_scan_row_names_a_run_with_no_fight_at_all() -> void:
	var quiet := RUNNER.scan_row(_fake_run(60, "none", 0, ""), true)
	assert_eq(String(quiet["first_battle"]), "none",
		"一场都没打起来要有自己的名字（空串会在计数里变成一个没人认得的档）")


## `_summarize` 产出的那份 dict 的最小骨架（只留 `scan_row` 真读的键）。
func _fake_run(days: int, absorbing_kind: String, day: int, first_result: String) -> Dictionary:
	return {
		"run_seed": 7, "days_reached": days, "stop_reason": "x",
		"absorbing": {"kind": absorbing_kind, "day": day},
		"battles": {"fought": 1, "first_result": first_result},
		# Y2：`actions` 是 `scan_row` 新读的一格（起身次数 / 永久折损）。**照 `battles` 的写法必填**，
		# 不给 `scan_row` 加 `.get(..., {})` 兜底 —— 那会让「真跑漏了这一格」静默报成「0 次起身」。
		"actions": {"rallies": 0, "hp_max_scar": 0},
		"hp_end": 0, "items_end": 0, "final_hash": "h",
	}


# ---------- 8c) run seed 的两条线（D-17c 口径合并）----------

## **世界流的根 = 这一局的 run seed**（不是 `--seed` 那个原始参数）。
## 钩子读的是 `RngService` 自己的 `world_seed()` **真值**，不是 harness 手上的一份副本 ——
## 读副本的钩子在「种子根本没喂进 RngService」时照样绿（D3 病灶形状）。
func test_the_world_stream_is_rooted_in_this_runs_seed() -> void:
	assert_ne(77, SkeletonGameState.BASE_SEED, "前提：77 不是缺省值，否则下面那条不区分任何东西")
	assert_eq(RUNNER.world_rng_for(SkeletonGameState.new_game(77)).world_seed(), 77,
		"世界 RngService 的根须是本局的 run seed（D-17c 之前它是 --seed 直接开的流）")


## 老档（v4 及更早，没有 `run_seed` 键）→ 降级回 `BASE_SEED`，与今天那条世界线逐位相同。
func test_a_save_without_a_run_seed_degrades_to_the_constant_world_line() -> void:
	var old_save: Dictionary = SkeletonGameState.new_game(77)
	old_save.erase(SkeletonGameState.RUN_SEED_KEY)
	assert_eq(RUNNER.world_rng_for(old_save).world_seed(), SkeletonGameState.BASE_SEED,
		"缺 run_seed 的老档不该被静默换到另一局去，也不该判损坏 —— 退回 BASE_SEED")


# ---------- 9) 结构门：这个 harness 真的在驱动真实入口吗 ----------
#
# **这两条是本文件里最该有的东西**。上面所有断言都只证明「我写的决策逻辑按我想的那样跑」——
# 而本 harness 的全部价值挂在另一件事上：**它跑的是真游戏，不是它自己重写的一份**。
# 那件事在行为上**不可观测**（一份重新实现的循环也会照常出数，而且数看起来完全正常，
# 这正是 D3/D-5 两次翻车的形状），故只有源码扫描门守得住 —— 同
# `test_skeleton_main.test_no_screen_holds_a_battle_resolution_entry_point` 的处境与做法。

## 剥掉行注释后的源码行（`#` 之前那一段）。头注释里大量提到 `BattleSim`，不剥就自我误报。
func _code_lines(path: String) -> Array:
	var out: Array = []
	for raw in FileAccess.get_file_as_string(path).split("\n"):
		out.append(String(raw).split("#")[0])
	return out


func test_the_sim_never_resolves_a_battle_itself() -> void:
	var lines := _code_lines(RUNNER_SRC)
	assert_gt(lines.size(), 100, "前提：真读到了 runner 源码（读不到时下面那条恒绿）")
	var offenders: Array = []
	for i in lines.size():
		if String(lines[i]).contains("BattleSim"):
			offenders.append(i + 1)
	assert_eq(offenders, [],
		"harness 的代码里不该出现 BattleSim —— 一场战斗只准经 SkeletonMain.battle_context 那一个 resolve 调用点（D-10）。违规行：%s" % [offenders])


func test_the_sim_drives_the_real_entry_points() -> void:
	# 「不重新实现游戏循环」的正面一半：这些调用点少了任何一个，就说明有一步被 harness 自己算了。
	# **它挡不住鸭子替身/别名**（同 `check_lab_boundary` 自认的边界），但挡得住「悄悄改成自己算」。
	var src := "\n".join(_code_lines(RUNNER_SRC))
	var required: PackedStringArray = [
		"SkeletonGameState.move_to",             # 出行 + 推进天数 + 世界 tick + 追捕掷骰
		"SkeletonGameState.scavenge",            # 搜刮掷骰 + 落账
		"SkeletonGameState.can_scavenge",        # 每 tile 每天一次的冷却
		"SkeletonGameState.can_act",             # D-13 力竭闸
		"SkeletonGameState.advance_after_battle",# hp 落盘 + 战绩
		"SkeletonGameState.set_loadout",         # 改练（含解锁门限）
		"SkeletonGameState.can_fight_boss",      # boss 前置
		"SkeletonMain.world_battle_setup",       # 装配（追捕 kit + 装备投影 + 叙事名）
		"SkeletonMain.battle_context",           # 唯一 resolve 调用点
		"SkeletonMain.consume_deltas",           # 服药（消耗 + 回血同一批）
		"LtLootLedger.learn",                    # 参悟
		"LtLootLedger.equip",                    # 配装
		"Reducer.apply",                         # 状态只由 reducer 改（硬约束 #1）
	]
	var missing: Array = []
	for entry in required:
		if not src.contains(String(entry)):
			missing.append(String(entry))
	assert_eq(missing, [],
		"harness 必须驱动真实入口而不是重新实现循环；缺的调用点：%s" % [missing])


## **口径合并的结构门（D-17c）**：一局只准有**一个**种子，且世界流的根必须**经 state 取**。
##
## **为什么这件事需要源码门**：两种退化都产出「跑得完、数看着正常」的东西 ——
## ① `new_game()` 不传种子 → `next_seed`/`run_seed` 双双退回 `BASE_SEED`，`--seeds` 每一格逐位相同；
## ② `RngService.new(run_seed)` 直接拿参数开流 → state 的 run seed 与世界流的根**可以分叉**，
##    于是 harness 又能摆出「世界 N + 首战 1」那种运行时产不出来的嵌合体（D-16 的旧口径）。
## 两者在行为断言上都不会红（跑完照样有一份完整报告），只有源码扫描门守得住 —— 同上面那两条的处境。
func test_one_run_has_exactly_one_seed_and_the_world_stream_reads_it_off_the_state() -> void:
	var lines := _code_lines(RUNNER_SRC)
	assert_gt(lines.size(), 100, "前提：真读到了 runner 源码（读不到时下面几条恒绿）")
	var src := "\n".join(lines)

	assert_true(src.contains("SkeletonGameState.new_game(run_seed)"),
		"`run_policy` 必须用本局的 run seed 开局（改回无参 new_game() → --seeds 每一格逐位相同）")
	assert_false(src.contains("SkeletonGameState.new_game()"),
		"harness 里不许出现无参 new_game() —— 那是一个会安静退回常量世界线的开局入口")

	var rng_lines: Array = []
	for i in lines.size():
		if String(lines[i]).contains("RngService.new("):
			rng_lines.append(i + 1)
	assert_eq(rng_lines.size(), 1,
		"全文件只准有一处开世界流（多一处 = 又一个可能与 state 分叉的根）。出现在：%s" % [rng_lines])
	assert_true(src.contains("RngService.new(SkeletonGameState.run_seed(state))"),
		"世界流的根必须**从 state 里取**，不是直接拿 `--seed` 参数开流 —— 后者能分叉，前者物理上不能")


func test_the_sim_writes_no_save_file() -> void:
	# 零磁盘副作用：不碰 SaveManager（否则跑一次 harness 就把玩家的档覆盖了）。
	var src := "\n".join(_code_lines(RUNNER_SRC))
	assert_false(src.contains("SaveManager"),
		"harness 不得调 SaveManager —— 它唯一该写的是 --out 指定的 json/md")


# =================================================================================================
# 10) X2 —— 观察面（`observable_greedy`）：**它有没有偷看**
# =================================================================================================
#
# **这一组是本文件里断言强度最吃紧的一组。** `observable_greedy` 的全部价值挂在「它只看得见玩家
# 看得见的东西」上，而**偷看在行为上完全不可观测**：一条偷看了的策略照样跑得完、出的数只会更好看。
# 故这里钉的不是「它做了什么决定」，而是**它能拿到什么**：
#   ① 签名门（它连 `rng`/`state` 都收不到，于是「这一步会不会掷出遭遇」**物理上算不出来**）；
#   ② 顶层键白名单（等集）——「多告诉它一点」必然表现为多一个键；
#   ③ 披露档门 —— 没探过的格子**一个数字键都不产**（不是产 0）。

## 观察面 ctx 的合成 fixture（只放白名单里的键；`decide_observable` 只吃这一个 dict）。
## **键集合必须与 `OBSERVABLE_CTX_KEYS` 完全一致**，由
## `test_the_synthetic_context_fixture_carries_the_whole_declared_surface` 钉着 ——
## 少一格的话，用它写的每一条策略断言都在测一个**比真观察面更瞎**的对手（Y2 加这条门时
## `can_rally`/`rallies_left` 正是这么漏掉的：`ctx.get(..., false)` 让「屏上有按钮」的那一档静默不成立）。
func _octx(overrides: Dictionary = {}) -> Dictionary:
	var base := {
		"tile": FARM_A, "day": 3, "hp": 100, "hp_max": 120, "satiety": 100,
		"can_act": true, "wounded": false,
		"item_total": 5, "can_scavenge_here": false, "medicines": [], "equippables": [],
		# Y2：`%Rally` 那颗按钮的两格。缺省 = 站着的人看不到它（`can_rally` 与 `can_act` 互斥）。
		"can_rally": false, "rallies_left": 4,
		"neighbors": [
			{"id": FARM_B, "visibility": "known", "disclosure": SkeletonGameState.BANDIT_EXACT,
				"risk_percent": 5},
			{"id": BLEED_B, "visibility": "rough", "disclosure": SkeletonGameState.BANDIT_BAND,
				"risk_band": SkeletonGameState.BANDIT_BAND_RAMPANT},
		],
	}
	for k in overrides:
		base[k] = overrides[k]
	return base


## **签名门（变异钉①的主门）**：`decide_observable` 只收一个 `ctx`；`observable_ctx` 只收
## `state` + `item_defs`（**没有 `rng`**）。「这一步会不会掷出遭遇」要 `rng` 才算得出来 ——
## 参数表里没有它，就不是「我保证不看」而是「看不到」（同 D-17c 那条「世界流的根从 state 取，
## 因为后者能分叉、前者物理上不能」的形状）。
func test_the_observable_surface_cannot_even_receive_the_dice() -> void:
	var script: Script = RUNNER
	var sigs := {}
	for m in script.get_script_method_list():
		var names: Array = []
		for a in (m["args"] as Array):
			names.append(String((a as Dictionary)["name"]))
		sigs[String(m["name"])] = names
	assert_eq(sigs.get("decide_observable", null), ["ctx"],
		"观察面决策只准收一个 ctx —— 多收 state/rng 就等于把整条隔离拆了")
	assert_eq(sigs.get("observable_ctx", null), ["state", "item_defs"],
		"观察面读数不准收 rng —— 收了它就能预演，那就是第二个 oracle 而不是观察面")
	assert_eq(sigs.get("observable_neighbors", null), ["state"],
		"邻接按钮的读数只准吃 state —— 它是最容易被塞进「这一格这次会不会打起来」的那一处")
	# **Y3 追加了第六个参数 `price_cap`**（`oracle_thrifty` 与 `oracle_rollout` 的唯一差别）。
	# 它**不是信息**、是**目标函数的一位**：打开它不会让策略多知道任何一格世界状态，
	# 只会让它对已经看得见的 `player.hp_max` 有偏好。故它落在这条签名门里是对的（多一个参数要有人表态），
	# 而它**不属于**上面三条隔离断言要防的那一类（那些防的是「悄悄递进来一个 rng/state」）。
	# **AF2 追加了第七个参数 `tagged_gear`**（配装候选放不放行「只带词条」的装备）。
	# 它与 `price_cap` 同族：**不是信息，是动作面的一位** —— 打开它不会让策略多知道任何一格世界状态，
	# 只会让它多一颗按得动的按钮（而那颗按钮在真世界屏上一直是按得动的，见 `equippable_options` 函数头）。
	# **AJ2 追加了第八个参数 `swap_gear`**（同槽换一件进不进动作面）。同族同理由：
	# 它也是**动作面的一位**，而「同槽换一件」那颗按钮在真世界屏上同样一直按得动
	# （`main.gd:706-707` 明写「同槽换一件正是要靠这份列表点得到」）。
	assert_eq(sigs.get("decide_oracle", null),
		["state", "rng", "item_defs", "loot_tables", "seen", "price_cap", "tagged_gear", "swap_gear"],
		"前瞻**应该**拿得到 rng（这是它与观察面的分水岭）—— 这一条同时钉住上面两条的对照组")


## **顶层键白名单（等集，变异钉①的主门之二）**：真 `new_game()` 上取一份 ctx，键集合必须**恰好**
## 是 `OBSERVABLE_CTX_KEYS`。多一个键 = 多告诉了策略一件事；少一个键 = 白名单写着却没产。
func test_observable_ctx_carries_exactly_the_declared_keys() -> void:
	var ctx := RUNNER.observable_ctx(SkeletonGameState.new_game(), SkeletonGameState.load_item_defs())
	var got: Array = ctx.keys()
	got.sort()
	var want: Array = Array(RUNNER.OBSERVABLE_CTX_KEYS)
	want.sort()
	assert_eq(got, want,
		"观察面 ctx 的键必须恰好是白名单 —— 多一个键就是多给了策略一份世界屏上没有的情报")


## **Y2：合成 fixture 也得跟上白名单。** 本文件里几乎每一条策略断言都用 `_octx()`，而它是手写的 ——
## 白名单长了一格而它没跟，那些断言就全在测一个**比真观察面更瞎**的对手，而且**一条都不会红**
## （`decide_observable` 用 `ctx.get(key, 缺省)` 读新键，缺省值恰好让新分支不成立）。
## Y2 加 `can_rally`/`rallies_left` 时实测就是这个形状。**这是「断言被失败值满足」那一类的 fixture 版。**
func test_the_synthetic_context_fixture_carries_the_whole_declared_surface() -> void:
	var got: Array = _octx().keys()
	got.sort()
	var want: Array = Array(RUNNER.OBSERVABLE_CTX_KEYS)
	want.sort()
	assert_eq(got, want,
		"`_octx()` 的键必须恰好是白名单 —— 少一格，用它写的策略断言就在测一个更瞎的对手")


## ⚠️ **这一条单独用不住**（变异钉①实测记账）：把偷看做成 `observable_ctx` 的**可选**参数
## （`rng: RngService = null`）时，本测试按两参调用 → 默认 null → 偷看那一支根本没跑 → **本条不红**。
## 真正抓住那次变异的是上面那条**签名门**。故键白名单是第二道，不是第一道 —— 别把它当主门用。
func test_observable_neighbour_rows_stay_inside_the_declared_keys() -> void:
	var ctx := RUNNER.observable_ctx(SkeletonGameState.new_game(), SkeletonGameState.load_item_defs())
	var rows: Array = ctx["neighbors"]
	assert_gt(rows.size(), 0, "前提：出生格真的有邻居可看（否则下面那条恒绿）")
	for r in rows:
		for k in (r as Dictionary):
			assert_true(RUNNER.OBSERVABLE_NEIGHBOR_KEYS.has(String(k)),
				"邻居行出现了白名单外的键 '%s' —— 世界屏的邻接按钮上没有这一格" % [k])


## **没探过的格子一个数字键都不产**（不是产 0）：`unknown` 可见度 → 披露档 `hidden` →
## `risk_band` / `risk_percent` **两个键都不存在**。
## 给一个看不见的 tile 填 `risk_percent: 0` 等于悄悄告诉策略「那里很太平」—— 那是最难发现的一种偷看。
func test_an_unexplored_neighbour_carries_no_number_at_all() -> void:
	var fresh := SkeletonGameState.new_game()
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["world", "tiles", "tile.qinghe.bamboo_road", "visibility"]),
		"op": "set", "value": "unknown", "source_system": "test", "reason": "fixture"})
	assert_not_null(d, "前提：fixture delta 造得出来")
	var dark: Variant = Reducer.apply(fresh, [d])
	assert_not_null(dark, "前提：Reducer 接受把可见度写回 unknown 的 fixture")
	var rows: Array = RUNNER.observable_neighbors(dark)
	assert_eq(rows.size(), 1, "前提：出生格只有竹林道一个邻居")
	var row: Dictionary = rows[0]
	assert_eq(String(row["disclosure"]), SkeletonGameState.BANDIT_HIDDEN, "unknown → 匪患不明")
	assert_false(row.has("risk_percent"), "看不见的格子不该带准数")
	assert_false(row.has("risk_band"), "看不见的格子连粗略档都不该带 —— **缺席比 0 强**")


## 三档披露各产各的：`known` → 准数 · `rough` → 只有粗略档 · 且**两者互斥**。
## 三行的期望值两两不同（都断言「有个键」的话，「所有行都产两个键」也能全绿）。
func test_the_disclosure_tier_decides_which_number_the_button_shows() -> void:
	# 走到竹林道：它自己升 known，两个新邻居（破庙 / 废弃镖局）升 rough，清河镇本来就是 known。
	var moved: Dictionary = SkeletonGameState.move_to(
		SkeletonGameState.new_game(43), "tile.qinghe.bamboo_road", RngService.new(43))
	var rows := RUNNER.observable_neighbors(moved["state"])
	var by_id := {}
	for r in rows:
		by_id[String((r as Dictionary)["id"])] = r
	assert_true(by_id.has("tile.qinghe.town") and by_id.has("tile.qinghe.ruined_temple")
		and by_id.has("tile.qinghe.abandoned_escort"), "前提：竹林道的三个邻居都在（%s）" % [by_id.keys()])

	var town: Dictionary = by_id["tile.qinghe.town"]
	assert_eq(String(town["disclosure"]), SkeletonGameState.BANDIT_EXACT, "清河镇是 known → 准数")
	assert_eq(int(town["risk_percent"]), 0,
		"清河镇没挂 encounter_tables → 实际遭遇率恒 0（不是它 data 里那个 bandit_activity 200）")
	assert_false(town.has("risk_band"), "准数档不该再带粗略档")

	var temple: Dictionary = by_id["tile.qinghe.ruined_temple"]
	assert_eq(String(temple["disclosure"]), SkeletonGameState.BANDIT_BAND, "刚探到的邻居是 rough → 只给档")
	assert_eq(String(temple["risk_band"]), SkeletonGameState.BANDIT_BAND_SPARSE, "破庙 2000bp → 稀少")
	assert_false(temple.has("risk_percent"), "粗略档不准泄露准数")

	assert_eq(String((by_id["tile.qinghe.abandoned_escort"] as Dictionary)["risk_band"]),
		SkeletonGameState.BANDIT_BAND_COMMON,
		"废弃镖局 2500bp → 常有（与破庙**不同档**，否则「分档」这件事没被测到）")


## 一无所知按最坏算，且粗略档取**该档上界**（保守）。四个取值两两不同。
func test_a_hidden_tile_is_read_as_the_worst_case() -> void:
	var hidden := {"id": "x", "disclosure": SkeletonGameState.BANDIT_HIDDEN}
	var sparse := {"id": "y", "disclosure": SkeletonGameState.BANDIT_BAND,
		"risk_band": SkeletonGameState.BANDIT_BAND_SPARSE}
	var exact := {"id": "z", "disclosure": SkeletonGameState.BANDIT_EXACT, "risk_percent": 7}
	assert_eq(RUNNER.perceived_risk_percent(hidden), RUNNER.UNKNOWN_RISK_PERCENT)
	assert_eq(RUNNER.perceived_risk_percent(sparse), 20, "稀少档 ≤2000bp → 按上界 20% 算")
	assert_eq(RUNNER.perceived_risk_percent(exact), 7)
	assert_gt(RUNNER.perceived_risk_percent(hidden), RUNNER.perceived_risk_percent(sparse),
		"没探过的地方必须比「已知稀少」更让人却步，否则谨慎这件事没有内容")


func test_the_observable_walk_picks_the_lowest_disclosed_risk() -> void:
	# 两条用例的**答案不同**：第一条该走准数 5% 那格，第二条该走粗略「稀少」那格（准数那格变 80%）。
	var d1 := RUNNER.decide_observable(_octx())
	assert_eq(String(d1["action"]), RUNNER.ACT_MOVE)
	assert_eq(String(d1["target"]), FARM_B, "准数 5%% 低于猖獗档 → 走 %s" % [FARM_B])

	var d2 := RUNNER.decide_observable(_octx({"neighbors": [
		{"id": FARM_B, "visibility": "known", "disclosure": SkeletonGameState.BANDIT_EXACT,
			"risk_percent": 80},
		{"id": BLEED_B, "visibility": "rough", "disclosure": SkeletonGameState.BANDIT_BAND,
			"risk_band": SkeletonGameState.BANDIT_BAND_SPARSE},
	]}))
	assert_eq(String(d2["target"]), BLEED_B, "准数 80%% 高于稀少档上界 20%% → 改走 %s" % [BLEED_B])


## **观察面与 `greedy_near` 的分水岭**：同一个局面（119/120，手上只有一瓶回 30 的药），
## `greedy_near`「不满血就吃」会开瓶，观察面**存着**。两条断言的期望值相反 —— 这是差值形式，
## 「两条策略都返回同一个动作」不可能同时满足它俩。
func test_the_observable_policy_hoards_the_potion_that_greedy_would_burn() -> void:
	var meds := [{"id": "item.consumable.p", "heal": 30}]
	var observed := RUNNER.decide_observable(_octx({"hp": 119, "medicines": meds,
		"can_scavenge_here": true}))
	assert_eq(String(observed["action"]), RUNNER.ACT_SCAVENGE,
		"擦破点皮不该开一瓶回 30 的药 —— 世界屏那句「行囊里还有能回血的东西 = 有出路」就是囤药的理由")

	var greedy := RUNNER.decide("greedy_near", _ctx({"hp": 119, "can_scavenge_here": true,
		"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 1}]}))
	assert_eq(String(greedy["action"]), RUNNER.ACT_CONSUME,
		"对照组：`greedy_near` 在同一个局面上**会**开瓶（这一条不成立的话上面那条就没有分水岭可言）")


func test_the_observable_policy_drinks_the_moment_the_screen_says_exhausted() -> void:
	# 力竭时服药是**唯一**能解冻的动作（出行/搜刮/作恶/迎战全被 D-13 挡住）。挑回血最多的那瓶。
	var d := RUNNER.decide_observable(_octx({"hp": 0, "can_act": false, "wounded": true,
		"can_scavenge_here": true,
		"medicines": [{"id": "item.small", "heal": 10}, {"id": "item.big", "heal": 90}]}))
	assert_eq(String(d["action"]), RUNNER.ACT_CONSUME)
	assert_eq(String(d["target"]), "item.big", "0 血时要离 0 越远越好 —— 挑回血最多的")


func test_the_observable_policy_drinks_when_wounded_but_only_a_potion_that_fits() -> void:
	# 重伤（30/120 ≤ 30% 上限）且缺口 90 —— 回 90 那瓶正好塞得下，回 200 那瓶会溢出。
	var d := RUNNER.decide_observable(_octx({"hp": 30, "wounded": true, "can_scavenge_here": true,
		"medicines": [{"id": "item.huge", "heal": 200}, {"id": "item.fits", "heal": 90}]}))
	assert_eq(String(d["target"]), "item.fits", "挑塞得下的里面最大的，不挑会溢出的那瓶")

	# 同样重伤，但**一瓶都塞不下** → 存着，去干别的（与上一条期望值相反）。
	var stingy := RUNNER.decide_observable(_octx({"hp": 119, "wounded": true,
		"can_scavenge_here": true, "medicines": [{"id": "item.huge", "heal": 200}]}))
	assert_eq(String(stingy["action"]), RUNNER.ACT_SCAVENGE,
		"塞不下就别灌 —— `best_medicine` 在这种局面会挑最小的硬灌，观察面刻意不这么做")


func test_the_observable_policy_still_reports_the_dead_end_instead_of_pretending() -> void:
	# 力竭 + 空行囊 + **上限已折到底** = 世界屏写的那个真「死局」（X6 之后这一档才是死局，
	# 见下面那条对照）。照实发出被挡的那一步，由执行侧记账成死锁 —— **不许在策略侧提前 return 一个
	# 「什么也不做」**，那会让 harness 替力竭闸做假设（同 `decide` 的纪律）。
	var d := RUNNER.decide_observable(_octx({"hp": 0, "can_act": false, "wounded": true,
		"medicines": [], "can_scavenge_here": true, "can_rally": false, "rallies_left": 0}))
	assert_eq(String(d["action"]), RUNNER.ACT_MOVE)
	assert_eq(String(d["target"]), FARM_B, "仍然朝最太平那格走（它会被挡，而被挡正是要记的账）")


## **Y2 变异钉①的主门（行为侧）**：同一个「倒下 + 空行囊」的局面，只把 `can_rally` 从 false 翻成 true，
## 观察面就必须去按那颗按钮而不是撞墙。**与上一条期望值相反** —— 「永远撞墙」与「永远起身」各红一条。
##
## 它守的正是 X6 那次漂移：那一屏上**唯一按得动的世界动作**是「勉强起身」，而 harness 当时不知道它存在。
func test_the_observable_policy_stands_up_when_the_screen_offers_that_button() -> void:
	var down := _octx({"hp": 0, "can_act": false, "wounded": true, "medicines": [],
		"can_scavenge_here": true, "can_rally": true, "rallies_left": 3})
	var d := RUNNER.decide_observable(down)
	assert_eq(String(d["action"]), RUNNER.ACT_RALLY,
		"屏上写着「唯有勉强起身」且按钮按得动 —— 撞一颗灰按钮不是玩家会做的事")
	assert_eq(String(d["target"]), "", "起身没有目标（`rally_requested()` 是零参信号）")
	assert_string_contains(String(d["reason"]), "3", "理由里要带上「含这次还剩几次」——那是按钮上印着的数")

	# **同一条判据再走一遍真 `observable_ctx`**（不是手写 fixture）。
	# 为什么两条都要：合成 `_octx()` 钉的是**策略的规则**，这一条钉的是**观察面真的把那两格产出来了** ——
	# 变异钉①实测，只有合成那一条时，把 `can_rally`/`rallies_left` 从 `observable_ctx` 里删掉
	# 只红一条**fixture 一致性**门，而「策略会不会去按那颗按钮」这条**行为**门照旧绿
	# （`_octx()` 自己塞了 `can_rally: true`，它根本没问过真观察面）。
	var real := RUNNER.decide_observable(RUNNER.observable_ctx(
		_hp_set(SkeletonGameState.new_game(43), 0), SkeletonGameState.load_item_defs()))
	assert_eq(String(real["action"]), RUNNER.ACT_RALLY,
		"真 `observable_ctx`（0 血 · 空行囊 · 上限 120）也必须让策略去按那颗按钮")


## **有药就别付永久上限**：起身要折 `COLLAPSE_HP_MAX_COST` 点上限换 1 点气血，而最小的一瓶药回 10
## 且零永久代价。故它是**最后手段**，不是「另一种回血」。
## 与上一条合起来是差值形式：两条只差「行囊里有没有药」，期望动作却不同。
func test_a_potion_beats_paying_permanent_hp_max_when_both_buttons_are_live() -> void:
	var d := RUNNER.decide_observable(_octx({"hp": 0, "can_act": false, "wounded": true,
		"can_rally": true, "rallies_left": 4, "can_scavenge_here": true,
		"medicines": [{"id": "item.small", "heal": 10}]}))
	assert_eq(String(d["action"]), RUNNER.ACT_CONSUME,
		"两条路都摆着时喝药严格更省 —— 起身付的是**永久**上限")
	assert_eq(String(d["target"]), "item.small")


## 四条老 policy 也得知道有这颗按钮（它们走的是 `read_ctx` → `decide` 那条路）。
## `greedy_near` 会喝药，故它只在真的空瓶时起身 —— 两条期望值相反。
func test_greedy_near_also_knows_about_the_rally_button() -> void:
	var empty := RUNNER.decide("greedy_near", _ctx({"hp": 0, "can_act": false, "can_rally": true,
		"medicines": [], "can_scavenge_here": true}))
	assert_eq(String(empty["action"]), RUNNER.ACT_RALLY, "倒下且空瓶 → 去按那颗按钮")

	var stocked := RUNNER.decide("greedy_near", _ctx({"hp": 0, "can_act": false, "can_rally": true,
		"medicines": [{"id": "item.p", "heal": 10, "count": 1}], "can_scavenge_here": true}))
	assert_eq(String(stocked["action"]), RUNNER.ACT_CONSUME,
		"有药先喝（对照组：若这一条也返回 rally，上面那条就不区分任何东西）")


## 一份「还能起身」的存档**必须**有可用动作 —— `rollout` 与 `oracle_rollout` 都拿
## `has_available_action` 当「此刻死没死」的判据，它说错就等于让前瞻在一个还活着的局面上判死。
func test_a_save_that_can_still_stand_up_is_not_out_of_moves() -> void:
	var items := SkeletonGameState.load_item_defs()
	var down := _hp_set(SkeletonGameState.new_game(43), 0)
	assert_true(SkeletonGameState.can_rally(down), "前提：这份存档还能起身")
	assert_true(RUNNER.has_available_action(down, items),
		"还能起身 = 世界屏上还有一颗按得动的按钮 = 还有可用动作")
	var floored := _hp_max_set(down, SkeletonGameState.COLLAPSE_HP_MAX_FLOOR)
	assert_false(RUNNER.has_available_action(floored, items),
		"对照组：上限折到底 + 空行囊 → 真的一个都没有（否则上面那条不区分任何东西）")


func test_the_observable_decision_is_pure_and_needs_nothing_but_its_context() -> void:
	var ctx := _octx({"can_scavenge_here": true})
	var before := ctx.duplicate(true)
	assert_eq(RUNNER.decide_observable(ctx), RUNNER.decide_observable(ctx), "同一份 ctx 两次决策必须相同")
	assert_eq(ctx, before, "decide_observable 不得改动入参")


# =================================================================================================
# 10b) X4 —— **渲染比对门**：观察面看到的，是不是屏上真印着的那些
# =================================================================================================
#
# ## 这道门守的不是一次修复
#
# X2 把 `observable_medicines` 手抄成 `[{id, heal}]`，并在 `loop_sim_runner` 的对照表里写下
# 「**故没有 `count`**（屏不显示瓶数）」当作正当性依据。**一棒之后**（X3 `d85a7dc`）屏上就长出了
# 瓶数与「· 浪费 M」，那句依据当场作废 —— 而当时的 2100 条测试**一条都没表态**。
# 「再修一次而不上门，下一次照样发生」正是本组存在的全部理由。
#
# ## 它凭什么不是「又一张手抄的白名单」
#
# **两条检查都不点任何字段名**；「屏读了什么」这一侧不是抄来的，是**把真 context 挂进真的世界屏
# 跑出来的**（`SkeletonMain.world_context` → `world_screen` → 读回按钮文案）：
#
#   ① **够不够**：真 context 渲染一遍 vs **只剩观察面那几格**的同一份 context 渲染一遍，
#      两串按钮文案必须**逐字相同**。屏上多印一格而观察面没有 → 第二串少一截 → 红。
#      **这就是 X3→X4 那次漂移的形状**，变异钉实测（把 `observable_medicines` 退回 `[{id, heal}]` → 红）。
#   ② **多不多**：观察面每一格都必须**存在某个局面**，改它一下屏上的字会跟着变。
#      改了屏一个字都不动 = 那一格玩家看不见 = 偷看 → 红。
#
# 唯一豁免是 `RUNNER.MEDICINE_IDENTITY_PAIR`（`id` ↔ `display_name`，同一件东西的两种写法）。
# 它**写在被测代码里、只有一处**，要加第二个豁免就得去动那个常量 —— 而不是在本文件里悄悄多一行 `if`。
#
# ## 它守不到什么（诚实记账 —— 别把它当成整条边界的门）
#
#   · **只守 `medicines` 那一行。** `equippables` 的行**集合**被观察面刻意收窄（只列空槽，屏则把
#     「同槽换一件」也列出来），同一条构造套上去会因为「按钮凭空少一颗」而红 —— 红的不是它要守的东西。
#     其余八个顶层键读的是 `state`/`SkeletonGameState` 的判据，**「屏是不是真把它印出来了」仍只有
#     `loop_sim_runner` 那张对照表在记账，没有机器在核**。
#   · **①是行为门，覆盖面 = fixture 的覆盖面**：三份 fixture 覆盖服用按钮现有的三档文案
#     （不浪费 / 浪费 / 满血）。屏若新增第四档而没人加 fixture，这门看不见那一档。
#   · **②只回答「屏读不读这一格」，不回答「读得对不对」**（那是 `test_world_screen` 与
#     `test_skeleton_main` 的活）。

const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")


## 把一份世界屏 context 挂进**真的世界屏**，读回行装区（`%EquipBox`）每颗按钮的文案。
##
## **不 `await`**：`add_child` 会**同步**触发 `_ready` → `_refresh_equip` 当场把按钮建好并写好 text，
## 而按钮文案不依赖排版（那是 `test_world_screen` 那道几何门才要的东西）。GUT 里 await 会踩上
## 「push_error 归属不隔离」的坑（单跑绿、全量红），本文件因此一个 await 都没有。
func _equip_box_texts(ctx: Dictionary) -> PackedStringArray:
	var screen: SkeletonWorldScreen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(ctx)
	add_child_autofree(screen)
	var out: PackedStringArray = []
	for c in (screen.get_node("%EquipBox") as VBoxContainer).get_children():
		if c is Button and not (c as Button).has_meta("market_side"):
			out.append((c as Button).text)
	return out


## 用**真实 Reducer** 把玩家血量写成 `hp`（同 `_with_owned` 的纪律：不手搓 state dict）。
## 落点与 `SkeletonGameState.heal_deltas` 那条回血 delta 是同一条路径。
func _with_hp(state: Dictionary, hp: int) -> Dictionary:
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["player", "stats", "hp"]),
		"op": "set", "value": hp, "source_system": "test", "reason": "fixture"})
	assert_not_null(d, "前提：fixture 的 hp delta 造得出来")
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 hp fixture")
	return next


## 三份 fixture，恰好摆出当前字典序首药（mixed 回魄丹）的三档差异：
##   · hp=60  → hp 浪费 0，但默认满温饱会浪费 satiety 40 → `consume_mixed_waste`
##   · hp=115 → hp 浪费 25，satiety 仍浪费 40 → `consume_mixed_waste` 的另一组差值
##   · hp=120 → hp/satiety 全满，按钮 disabled → `consume_mixed_full`
## 行囊里放两种药而不是一种：数量不同（3 / 2）、回血不同（10 / 30），于是「两行渲染成同一串」
## 这种假绿在文案上就不成立。
func _medicine_fixtures() -> Array:
	var base := _with_owned(_with_owned(SkeletonGameState.new_game(),
		"item.consumable.jinchuang_yao", 3), "item.consumable.huipo_dan", 2)
	return [_with_hp(base, 60), _with_hp(base, 115), base]


## **①够不够**：把 `consumables` 的每一行**换成只剩观察面那几格**（外加声明豁免的 `display_name`），
## 再让同一块屏渲染一遍。观察面没看见的那一行**整颗丢掉** —— 于是「屏上有一颗按钮而观察面
## 根本不知道它存在」也表现为文案对不上（不只是字段少一格）。
func _starved_ctx(state: Dictionary, item_defs: Dictionary) -> Dictionary:
	var name_key: String = String(RUNNER.MEDICINE_IDENTITY_PAIR[1])
	var ctx: Dictionary = _product_world_context(state, item_defs)
	var by_id: Dictionary = {}
	for row in RUNNER.observable_medicines(state, item_defs):
		by_id[String((row as Dictionary)["id"])] = row
	var starved: Array = []
	for row in (ctx["consumables"] as Array):
		var full: Dictionary = row
		var id: String = String(full["id"])
		if not by_id.has(id):
			continue
		var lean: Dictionary = (by_id[id] as Dictionary).duplicate()
		lean[name_key] = full.get(name_key, "")
		starved.append(lean)
	ctx["consumables"] = starved
	return ctx


func test_the_medicine_readout_carries_everything_the_button_prints() -> void:
	var items := SkeletonGameState.load_item_defs()
	var seen: Dictionary = {}
	for state in _medicine_fixtures():
		var st: Dictionary = state
		var full := _equip_box_texts(_product_world_context(st, items))
		assert_eq(full.size(), 2,
			"前提：这份 fixture 真的渲染出两颗服用按钮（渲染不出来的话下面那条比对是两个空表 = 恒绿）")
		seen[", ".join(full)] = true
		var starved := _equip_box_texts(_starved_ctx(st, items))
		assert_eq(starved, full,
			"只喂观察面那几格，屏印出来的字必须一模一样 —— 对不上就是「屏在说、观察面听不见」；得到 %s vs %s" % [
				", ".join(starved), ", ".join(full)])
	assert_eq(seen.size(), 3,
		"前提：三份 fixture 真的摆出了三档**互不相同**的按钮文案（塌成一档 = 这门只测到了一档）")


func test_the_three_medicine_button_tiers_are_really_the_three_the_screen_has() -> void:
	# ①的覆盖面自证：三份 fixture 分别对得上当前 mixed 模板的两组差值与 full 档。这一条不成立时，
	# 上面那句「覆盖面 = 三档」就是假话 —— 而假的覆盖面声明正是这类行为门最容易烂掉的地方。
	var items := SkeletonGameState.load_item_defs()
	var fixtures := _medicine_fixtures()
	var got: Array = []
	for state in fixtures:
		got.append(_equip_box_texts(_product_world_context(state as Dictionary, items))[0])
	# 首颗按钮是回魄丹（`_consume_choices` 按 item id 字典序，`huipo_dan` < `jinchuang_yao`）：
	# 回气血 30 + 补温饱 40、存 2 瓶；新游戏默认温饱已满，故三屏都必须披露 satiety 那半。
	assert_string_contains(String(got[0]),
		"×2（回气血 30 · 浪费 0 · 补温饱 40 · 浪费 40）",
		"hp=60：气血缺口塞得下，温饱已满 → 两维浪费读数都要照实写")
	assert_string_contains(String(got[1]),
		"×2（回气血 30 · 浪费 25 · 补温饱 40 · 浪费 40）",
		"hp=115：气血浪费 25、温饱浪费 40 → 两维差值都要跟状态走")
	assert_string_contains(String(got[2]), "气血已满 · 温饱已满",
		"hp=120：所有 authored 效果维都满才是 disabled 的 mixed full 档")


## 把一个值改成**同类型的另一个值**。`null` = 本门还不会扰动这个类型（调用方 fail-loud，
## 而不是当成「改了没反应」把一格真情报判成偷看）。
func _perturbed(v: Variant) -> Variant:
	match typeof(v):
		TYPE_BOOL:
			return not bool(v)
		TYPE_INT:
			return int(v) + 7
		TYPE_FLOAT:
			return float(v) + 7.0
		TYPE_STRING:
			return String(v) + "_perturbed"
	return null


func test_every_field_the_medicine_readout_carries_is_really_printed_on_a_button() -> void:
	var items := SkeletonGameState.load_item_defs()
	var fixtures := _medicine_fixtures()
	var identity: String = String(RUNNER.MEDICINE_IDENTITY_PAIR[0])
	var keys: Array = (RUNNER.observable_medicines(fixtures[0] as Dictionary, items)[0] as Dictionary).keys()
	keys.sort()
	assert_gt(keys.size(), 1, "前提：观察面那一行不止 `%s` 一格（否则下面整个循环空转）" % [identity])
	assert_true(keys.has(identity), "前提：声明豁免的那一格 `%s` 真的在行里" % [identity])

	for k in keys:
		var key: String = String(k)
		if key == identity:
			continue                      # 声明豁免：改 `id` 只换按钮绑的参数，屏上一个字都不变
		var moved: bool = false
		var why: String = "屏收到的那一行里根本没有这一格"
		# `why` 的三档随实际走到哪一步改写 —— 一句笼统的失败说明会让下一个人去查错地方。
		for state in fixtures:
			var ctx: Dictionary = _product_world_context(state as Dictionary, items)
			var rows: Array = []
			var touched: bool = false
			var unknown_type: bool = false
			for r in (ctx["consumables"] as Array):
				var row: Dictionary = (r as Dictionary).duplicate()
				if row.has(key):
					var alt: Variant = _perturbed(row[key])
					if alt == null:
						unknown_type = true
					else:
						row[key] = alt
						touched = true
				rows.append(row)
			if unknown_type:
				why = "本门还不会扰动这一格的类型，去扩 `_perturbed`（别把它当成偷看）"
				break
			if not touched:
				continue
			why = "改了它，屏上的字一个都没变"
			var before := _equip_box_texts(ctx)
			ctx["consumables"] = rows
			if _equip_box_texts(ctx) != before:
				moved = true
				break
		assert_true(moved,
			"观察面带着 `%s`，但没有任何一份 fixture 能让它改动屏上的字（%s）—— 那一格玩家看不见，" % [key, why]
			+ "要么它是偷看、要么屏新增了一档而 fixture 没跟上，两种都得有人来看一眼")


# =================================================================================================
# 11) X2 —— 前瞻（`oracle_rollout`）：预演不许留下痕迹 · 前瞻真的改变了选择
# =================================================================================================

## **预演必须把 RNG 游标原样拨回去**（否则「预演」就变成了「消耗」，被预演过的那条流会永久移位，
## 而这条泄漏在行为上完全看不出来 —— 照样出数、照样双跑一致）。
## 第二条断言是**前提**：预演真的动了世界（不然「游标没动」是白拿的）。
func test_a_preview_puts_every_rng_cursor_back_exactly_where_it_found_it() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var state := SkeletonGameState.new_game(43)
	var rng := RUNNER.world_rng_for(state)
	RUNNER.ensure_streams(rng)
	var before: Dictionary = rng.snapshot_cursors()
	assert_eq(before.size(), Array(RngService.STREAM_NAMES).size(),
		"前提：全部命名流都已实例化 —— 没被快照到的流拨不回去（`ensure_streams` 就是为这个）")

	var seen := RUNNER.preview(
		{"action": RUNNER.ACT_MOVE, "target": "tile.qinghe.bamboo_road", "reason": "t"},
		state, rng, items, tables)
	assert_true(bool(seen["changed"]), "前提：这一步预演真的改变了世界（否则下面那条是白绿的）")
	assert_eq(rng.snapshot_cursors(), before, "预演之后每一条流的游标都必须与预演之前逐位相同")
	assert_eq(SkeletonGameState.player_hp(state), SkeletonGameState.player_hp(seen["state"]) \
		if not bool(seen["changed"]) else SkeletonGameState.player_hp(state),
		"入参 state 不得被改（Reducer 是深拷贝出新 dict，这一条钉住它没被绕过）")
	assert_eq(int(state.get("current_day", 0)), 0, "入参 state 的天数仍是 0 —— 预演没写回原局")


## **变异钉②的靶子：前瞻真的改变了选择。**
## 真 `new_game(1)` 的第 0 天，能按的动作只有两个：就地搜刮 · 出行去竹林道。
##   - 有前瞻（`ORACLE_LOOKAHEAD_STEPS >= 1`）：搜刮白得两件、不推进天数、不掷骰 → 明显更好 → **选搜刮**。
##   - 前瞻归零：所有候选拿同一个分 → 全部并列 → 按 `(action, target)` 字典序 → `move` < `scavenge`
##     → **选出行**。
## 故这一条是**行为**断言，不是「常量等于 1」那种手改常量就能骗过去的门。
func test_the_lookahead_actually_changes_which_button_gets_pressed() -> void:
	assert_gt(RUNNER.ORACLE_LOOKAHEAD_STEPS, 0, "前提：枚举层数 ≥ 1")
	assert_gt(RUNNER.ORACLE_ROLLOUT_DAYS, 0, "前提：rollout 地平线 > 0")
	var state := SkeletonGameState.new_game(1)
	var d := RUNNER.decide_oracle(state, RUNNER.world_rng_for(state),
		SkeletonGameState.load_item_defs(), SkeletonGameState.load_loot_tables())
	assert_eq(String(d["action"]), RUNNER.ACT_SCAVENGE,
		"前瞻看得见「搜刮白得两件、出行要掷骰」；把前瞻拿掉就会退化成按字典序选 `move`")
	assert_eq(String(d["target"]), SkeletonGameState.WORLD_START_TILE)


## **环路闸**：结果局面已经出现过 → 这一步不许走。
## 上一条测试钉了「不带闸时它选搜刮」；这一条把搜刮的**结果**登记成「来过了」，它必须改选别的。
## 首版没有这条闸，实测 seed 134 在 `build A ↔ build B` 之间对倒了 471 步（480 步预算只推进到第 8 天）。
func test_the_lookahead_refuses_to_walk_back_into_a_state_it_has_already_been_in() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var state := SkeletonGameState.new_game(1)
	var scavenged := RUNNER.preview({"action": RUNNER.ACT_SCAVENGE,
		"target": SkeletonGameState.WORLD_START_TILE, "reason": "t"},
		state, RUNNER.world_rng_for(state), items, tables)
	assert_true(bool(scavenged["changed"]), "前提：搜刮真的改变了状态")

	var blocked := RUNNER.decide_oracle(state, RUNNER.world_rng_for(state), items, tables,
		{StateHash.of(scavenged["state"]): true})
	assert_eq(String(blocked["action"]), RUNNER.ACT_MOVE,
		"搜刮的结果局面已经来过了 → 改走剩下那条路，不许原地对倒")


## 打分的第一位就是「这条路走下去活没活下来」—— 两份 `future` 只差这一位，期望值相反。
func test_the_score_puts_surviving_the_rollout_above_everything_else() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var died := RUNNER.oracle_score(state, true, items, 0,
		{"survived": false, "days_advanced": 12, "hp_stock": 999, "items": 99})
	var lived := RUNNER.oracle_score(state, true, items, 0,
		{"survived": true, "days_advanced": 12, "hp_stock": 1, "items": 0})
	assert_eq(int(lived[0]), 1)
	assert_eq(int(died[0]), 0,
		"rollout 里死掉的那条必须排在后面 —— 哪怕它终局的血、药、行囊全都更好看")


func test_the_score_prefers_dying_later_over_dying_sooner() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var early := RUNNER.oracle_score(state, true, items, 0, {"survived": false, "days_advanced": 2})
	var late := RUNNER.oracle_score(state, true, items, 0, {"survived": false, "days_advanced": 9})
	assert_eq(int(early[0]), int(late[0]), "前提：两条都没活下来，故第一位不区分它们")
	assert_gt(int(late[1]), int(early[1]), "都要死的话，撑得久的那条更好")


## 一步花的天数是**负分**（同样的结果花更少的时间）。这一位是实测补上的：首版把天数记成正分，
## 于是前瞻为了「跑得快」专挑 travel_cost 大的格子，把自己从安全环甩到了地图另一半（seed 57）。
func test_a_step_that_burns_more_days_scores_worse_when_all_else_ties() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var same := {"survived": true, "days_advanced": 12, "hp_stock": 100, "items": 5}
	var cheap := RUNNER.oracle_score(state, true, items, int(state["current_day"]), same)
	var dear := RUNNER.oracle_score(state, true, items, int(state["current_day"]) - 3, same)
	assert_gt(int(cheap[6]), int(dear[6]), "0 天的那一步该比 3 天的那一步得分高")


# =================================================================================================
# 11b) Y3 —— `oracle_thrifty`：与 `oracle_rollout` 只差打分里的一位「永久气血上限」
#
# **这一组门守的是一个实验的可信度，不是一个功能。** Y2 的 20/29 是一条**不给上限定价**的策略量出来的，
# 而一条不给某项成本定价的策略必然过度花费那项成本 —— 故那 20 条只证明「循环可达」，不证明「它占优」。
# `oracle_thrifty` 是那个受控对照：**同一次扫描、同一段 run seed、只差一位打分。**
# 于是三件事必须有门：① 关掉时逐位与 Y2 相同（对照物不许漂）；② 打开时那一位真的排在该排的位置；
# ③ 被定价的那个量**真的会动**（否则整个实验是「给一个恒定值定价」的白绿）。
# =================================================================================================

## ① **`price_cap` 关掉时，多出来的那一位必须完全不存在。**
## 这一条守的不是本棒的新策略，是 **X2/D-17c/Y2 三份留档里 `oracle_rollout` 的每一个读数** ——
## 它们唯一的对照物就是「那条策略一位没动」。故：位数仍是 7，且两份只差 `hp_max` 的 future 同分。
func test_the_cap_blind_score_stays_bit_identical_to_the_version_the_old_reports_measured() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var rich := {"survived": true, "days_advanced": 12, "hp_stock": 100, "items": 5, "hp_max": 120}
	var poor := {"survived": true, "days_advanced": 12, "hp_stock": 100, "items": 5, "hp_max": 24}
	var a := RUNNER.oracle_score(state, true, items, 0, rich)
	var b := RUNNER.oracle_score(state, true, items, 0, poor)
	assert_eq(a.size(), 7, "关掉定价时打分恒是七位（Y2 那七位，一位不多）")
	assert_eq(a, b, "关掉定价时「rollout 把上限烧到 24」与「一点没烧」必须同分 —— "
		+ "不同分就说明 `oracle_rollout` 已经不是 X2/Y2 量的那条策略了，那三份留档的对照物当场失效")
	assert_eq(RUNNER.oracle_score(state, true, items, 0, rich, false), a,
		"显式传 false 与缺省同义（缺省值就是 false —— 老调用点一个都不用改）")


## ② **打开时那一位紧跟①，且只多这一位。**
##
## 🔴 **这条断言钉的是本棒最贵的一课，不是一个任意的实现细节。** 位置只差一格，结论整个翻面：
##   · 插在②「rollout 推进了几天」**之后** → `free_production` **23/29** · 上限折损合计 **2520**
##     —— 与完全不定价的 `oracle_rollout`（20/29 · 2664）几乎一模一样；
##   · 插在②**之前**（= 本版）→ **3/29** · **192**，而行囊件数合计**反而更高**（1128 → 1223）。
## 病灶：②的上界恒为 `ORACLE_ROLLOUT_DAYS`（12），它是**地平线的副产品**、与①几乎携带同一件事；
## 让它压过一份**永不再生**的资源，等于给上限定了价又立刻把价签盖住。
## **谁要把这一位往下挪，先去复现那两组读数**（`reports/y3_cheapest_tier_is_not_dominant.md`）。
func test_pricing_the_cap_inserts_exactly_one_position_right_after_surviving() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var future := {"survived": true, "days_advanced": 12, "hp_stock": 100, "items": 5, "hp_max": 96}
	var blind := RUNNER.oracle_score(state, true, items, 0, future)
	var thrifty := RUNNER.oracle_score(state, true, items, 0, future, true)
	assert_eq(thrifty.size(), blind.size() + 1, "只多一位")
	assert_eq(int(thrifty[1]), 96, "多出来的那一位就是 rollout 终局的永久上限，排在第 2 位（索引 1）")
	assert_eq(int(thrifty[0]), int(blind[0]), "①「活过 rollout」原样在最前 —— 惜命不许排在活着前面")
	assert_eq(int(thrifty[2]), int(blind[1]),
		"②「rollout 推进了几天」必须被挤到上限**后面** —— 它上界恒为 %d、是地平线的副产品，"
			% [RUNNER.ORACLE_ROLLOUT_DAYS]
		+ "让它压过一份永不再生的资源，实测会把本棒的结论整个翻过来（23/29 vs 3/29）")
	for i in range(1, blind.size()):
		assert_eq(int(thrifty[i + 1]), int(blind[i]),
			"第 %d 位之后的每一位都是原来那一位整体后移一格，不许顺手改口径" % [i])

	# **同一件事的行为形式**（位置断言拦得住手改索引，拦不住「把两位一起搬走」）：
	# 一条「只推进 1 天但一点上限没折」的路，必须胜过「推满 12 天但折掉 24 点」的路。
	var slow_but_whole := RUNNER.oracle_score(state, true, items, 0,
		{"survived": true, "days_advanced": 1, "hp_stock": 10, "items": 0, "hp_max": 120}, true)
	var fast_but_scarred := RUNNER.oracle_score(state, true, items, 0,
		{"survived": true, "days_advanced": RUNNER.ORACLE_ROLLOUT_DAYS, "hp_stock": 999,
			"items": 99, "hp_max": 96}, true)
	assert_true(RUNNER._score_beats(slow_but_whole, fast_but_scarred,
		{"action": "x", "target": ""}, {"action": "x", "target": ""}),
		"「慢一点但上限完好」必须胜过「推满地平线但折了一份上限」——反过来就是首版那个 23/29 的口径")


## ② 续：**同样活满 rollout 的两条路，烧掉上限的那条更差**（这就是「给上限定价」这句话的全部内容）。
func test_a_rollout_that_burns_the_permanent_cap_scores_worse_when_all_else_ties() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var kept := {"survived": true, "days_advanced": 12, "hp_stock": 100, "items": 5, "hp_max": 120}
	var burnt := {"survived": true, "days_advanced": 12, "hp_stock": 100, "items": 5, "hp_max": 24}
	var a := RUNNER.oracle_score(state, true, items, 0, kept, true)
	var b := RUNNER.oracle_score(state, true, items, 0, burnt, true)
	assert_gt(int(a[1]), int(b[1]), "留住上限的那条得分更高")
	assert_true(RUNNER._score_beats(a, b, {"action": "x", "target": ""}, {"action": "x", "target": ""}),
		"逐位比较下它必须真的胜出（只看那一格的大小不等于它在定序里说得上话）")


## ② 续：**惜命不得压过活着。** 一条「上限满格但 rollout 里死了」的路必须输给「上限折到底但活着」。
## 这一条把「thrifty 是不是一条怯到自杀的策略」这个疑问机械封掉。
func test_pricing_the_cap_never_outranks_surviving_the_rollout() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := SkeletonGameState.new_game()
	var died_rich := RUNNER.oracle_score(state, true, items, 0,
		{"survived": false, "days_advanced": 12, "hp_stock": 999, "items": 99, "hp_max": 120}, true)
	var lived_poor := RUNNER.oracle_score(state, true, items, 0,
		{"survived": true, "days_advanced": 12, "hp_stock": 1, "items": 0,
			"hp_max": SkeletonGameState.COLLAPSE_HP_MAX_FLOOR}, true)
	assert_true(RUNNER._score_beats(lived_poor, died_rich,
		{"action": "x", "target": ""}, {"action": "x", "target": ""}),
		"上限折到底但活着 > 上限满格但死了 —— 否则这条策略不是惜命，是自杀")


## ③ **被定价的那个量真的会动** —— 这是这一组里唯一不可省的一条。
## 若 `rollout` 报回的 `hp_max` 恒等于入场上限，上面每一条都还是绿的，而整个实验是
## 「给一个常量定价」的白绿。故这里**真跑一条 rollout**：倒下 + 行囊无药 + 上限满格 →
## `decide_observable` 在那一档只有一个动作可按（起身），于是 rollout 终局的上限**必然低于**入场上限。
func test_the_rollout_reports_a_cap_that_the_rollout_itself_really_spent() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var down := _hp_set(SkeletonGameState.new_game(43), 0)
	assert_false(SkeletonGameState.can_act(down), "前提：倒下了")
	assert_true(SkeletonGameState.can_rally(down), "前提：上限还折得动")
	assert_true(RUNNER.observable_medicines(down, items).is_empty(), "前提：行囊无药（否则它会喝药不起身）")
	var before := SkeletonGameState.player_hp_max(down)

	var future := RUNNER.rollout(down, RUNNER.world_rng_for(down), items, tables,
		RUNNER.ORACLE_ROLLOUT_DAYS)
	assert_true(future.has("hp_max"), "rollout 必须报回终局的永久上限，否则那一位没有数据源")
	assert_lt(int(future["hp_max"]), before,
		"这条 rollout 里真的付掉了永久上限（%d → %d）—— 报回的数若恒等于入场值，" % [
			before, int(future["hp_max"])]
		+ "「给上限定价」就是在给一个常量定价，上面那几条门全是白绿的")
	assert_eq((before - int(future["hp_max"])) % SkeletonGameState.COLLAPSE_HP_MAX_COST, 0,
		"折损量必须是 COLLAPSE_HP_MAX_COST 的整数倍 —— 这里读的是 `rally` 的结果，不是本文件另算的一份")


## **声明的穷尽性**（§10c 那条配方套在「哪条策略看得见上限」上）：
## `ALL_POLICIES` 里恰好一条给上限定价。日后有人给 `oracle_rollout` 也打开它 → 这条当场红，
## 而不是等三份留档在无人表态的情况下失去对照物。
func test_exactly_one_policy_prices_the_permanent_cap() -> void:
	var pricers: Array = []
	for p in RUNNER.ALL_POLICIES:
		if RUNNER.prices_the_cap(String(p)):
			pricers.append(String(p))
	assert_eq(pricers, [RUNNER.POLICY_ORACLE_THRIFTY],
		"恰好 `%s` 一条给永久上限定价；它与 `%s` 的全部差别就是这一位" % [
			RUNNER.POLICY_ORACLE_THRIFTY, RUNNER.POLICY_ORACLE])
	assert_true(Array(RUNNER.ALL_POLICIES).has(RUNNER.POLICY_ORACLE_THRIFTY),
		"新策略必须真的进了 `--policy all` 的清单，否则扫描里根本没有那一行")
	var parsed := RUNNER._parse_args(["--loopsim", "--policy", RUNNER.POLICY_ORACLE_THRIFTY,
		"--days", "3", "--out", "res://x.json"])
	assert_eq(String(parsed["error"]), "", "`--policy oracle_thrifty` 必须解析得过")
	assert_eq(Array(parsed["policies"]), [RUNNER.POLICY_ORACLE_THRIFTY])


# =================================================================================================
# 12) X2 —— 死局清扫与三分类
# =================================================================================================

## 把气血上限写成一个具体值（**经真 Reducer**，同 `_hp_set`/`_with_owned` 的纪律：不手搓 state dict）。
## 用来摆出「上限已折到底」那一档 —— 那是 `rally` 自己拒绝的边界，也是唯一还剩真死局的地方。
func _hp_max_set(state: Dictionary, hp_max: int) -> Dictionary:
	var d := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["player", SkeletonGameState.PLAYER_HP_MAX_KEY]),
		"op": "set", "value": hp_max, "source_system": "test", "reason": "fixture"})
	assert_not_null(d, "前提：fixture 的 hp_max delta 造得出来")
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 hp_max fixture")
	return next


## **Y2：四档处境各一份 fixture，`tier` 两两不同、`no_out` 两两可分。**
##
## X6 之前这个函数只有两档（有药 / 无药），而它把**第三档**（无药但还能起身）报成了真死局 ——
## Y2 在改动前用探针实测：`new_game(43)` 把 hp 写成 0 时它给出
## `offered=5 · executable=0 · no_out=true`，而同一份 state 的 `rallies_left` 是 **4**、
## `SkeletonGameState.rally` 在它上面**真的改变状态**（hp 0→1、上限 120→96）。
## 那正是 X2 报告里「2/29 真的缺终局语义」两条的形状。
##
## **四份期望值刻意两两不同**：任意两档的判据调换、或 `action_candidates` 里少了 rally 那一行，
## 都会红至少两条。
func test_the_dead_end_sweep_tells_the_four_kinds_of_being_down_apart() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var down := _hp_set(SkeletonGameState.new_game(43), 0)

	# ① 站着 —— 清扫跑在非力竭局面上时该说「还没倒下」，不该借 `no_out` 那个布尔说事。
	var standing := RUNNER.dead_end_sweep(SkeletonGameState.new_game(43),
		RUNNER.world_rng_for(down), items, tables)
	assert_eq(String(standing["tier"]), RUNNER.SWEEP_STANDING, "满血 = 还没倒下")
	assert_false(bool(standing["no_out"]), "站着的人当然有出路")

	# ② 倒下 + 有药：D-13 原样那条出路。**起身也按得动**（屏上两条路都摆着，不替玩家排序）。
	var with_cure := _with_owned(down, "item.consumable.jinchuang_yao", 1)
	var cured := RUNNER.dead_end_sweep(with_cure, RUNNER.world_rng_for(with_cure), items, tables)
	assert_eq(String(cured["tier"]), RUNNER.SWEEP_HAS_CURE, "行囊里有能回血的东西 → 有药那一档")
	assert_true(bool(cured["has_cure"]))
	assert_eq(Array(cured["changed_actions"]), ["consume:item.consumable.jinchuang_yao", "rally:"],
		"能改变状态的恰是这两颗：服药与勉强起身（顺序 = `action_candidates` 的列出顺序）")

	# ③ 倒下 + 无药 + 上限还折得动：**X6 加的那一层，也就是此前被误报成真死局的那一档。**
	var rallyable := RUNNER.dead_end_sweep(down, RUNNER.world_rng_for(down), items, tables)
	assert_eq(String(rallyable["tier"]), RUNNER.SWEEP_CAN_RALLY,
		"无药但还能起身 —— 这一档在 X6 之前根本不存在，而清扫把它算成了真死局")
	assert_eq(int(rallyable["rallies_left"]), 4, "满血一局恰 4 次（120→96→72→48→24）")
	assert_eq(Array(rallyable["changed_actions"]), ["rally:"],
		"唯一能改变一位状态的动作 = 勉强起身")
	assert_false(bool(rallyable["no_out"]),
		"**这条是本棒的主门**：一份还能起身 4 次的存档不许被报成「规则不提供任何出路」")

	# ④ 倒下 + 无药 + 上限折到底：**这才是真死局**（A/B/C 要接管的那个终局态）。
	var floored := _hp_max_set(down, SkeletonGameState.COLLAPSE_HP_MAX_FLOOR)
	var dead := RUNNER.dead_end_sweep(floored, RUNNER.world_rng_for(floored), items, tables)
	assert_eq(String(dead["tier"]), RUNNER.SWEEP_DEAD_END, "无药且起不来了 = 真死局")
	assert_false(bool(dead["can_rally"]), "前提：上限已折到底（否则这一档摆错了，下面全是白绿的）")
	assert_gt(int(dead["offered"]), 0, "前提：游戏确实**列得出**动作（只是都按不动）")
	assert_eq(int(dead["executable"]), 0, "真死局时每一颗按钮都是灰的 —— 包括那颗「起不来了」")
	assert_eq(Array(dead["changed_actions"]), [])
	assert_true(bool(dead["no_out"]), "这才是「全部死光之后仍无出路」那一行的判据")

	# 四档的 `tier` 必须两两不同（否则上面四组断言不区分任何东西）。
	var tiers := {}
	for s in [standing, cured, rallyable, dead]:
		tiers[String((s as Dictionary)["tier"])] = true
	assert_eq(tiers.size(), 4, "四份 fixture 必须落在四个**互不相同**的档上")


## **`tier` 与 `no_out` 互为校验**：只要分档说「还有一条路」，清扫就必须真的走到过它。
## 这一条抓的是「有人往 `tier` 加了一档、却忘了让 `action_candidates` 认得对应那颗按钮」——
## X6→Y2 之间那次漂移的**逆向**形状（当时是反过来：按钮有了、分档没有）。
func test_a_tier_that_promises_a_way_out_must_have_one_the_sweep_really_pressed() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var down := _hp_set(SkeletonGameState.new_game(43), 0)
	var cases: Array = [
		down,                                                            # 无药 · 能起身
		_with_owned(down, "item.consumable.jinchuang_yao", 1),            # 有药 · 能起身
		_with_owned(_hp_max_set(down, SkeletonGameState.COLLAPSE_HP_MAX_FLOOR),
			"item.consumable.jinchuang_yao", 1),                          # 有药 · 起不来
		_hp_max_set(down, SkeletonGameState.COLLAPSE_HP_MAX_FLOOR),       # 无药 · 起不来（真死局）
	]
	var seen: Dictionary = {}
	for c in cases:
		var st: Dictionary = c
		var sweep := RUNNER.dead_end_sweep(st, RUNNER.world_rng_for(st), items, tables)
		var tier: String = String(sweep["tier"])
		seen[tier] = true
		if tier == RUNNER.SWEEP_DEAD_END:
			assert_true(bool(sweep["no_out"]),
				"判成真死局就必须真的一个动作都改不动（否则「真」这个字是假的）")
		else:
			assert_false(bool(sweep["no_out"]),
				"分档 `%s` 声明还有出路，清扫却说一个动作都改不动 —— 两者必有一个在说谎" % [tier])
	assert_eq(seen.size(), 3,
		"前提：这四份 fixture 真的摆出了三个不同的档（有药 / 无药能起身 / 真死局）")


func test_the_sweep_leaves_the_rng_cursors_untouched() -> void:
	var items := SkeletonGameState.load_item_defs()
	var state := _with_owned(_hp_set(SkeletonGameState.new_game(43), 0),
		"item.consumable.jinchuang_yao", 1)
	var rng := RUNNER.world_rng_for(state)
	RUNNER.ensure_streams(rng)
	var before: Dictionary = rng.snapshot_cursors()
	var swept := RUNNER.dead_end_sweep(state, rng, items, SkeletonGameState.load_loot_tables())
	assert_gt(int(swept["executable"]), 0, "前提：真按了至少一颗按钮（否则游标当然没动）")
	assert_eq(rng.snapshot_cursors(), before, "清扫是预演 —— 不许把随机流往前推")


## **变异钉③的主门**：五种输入 → 五个**两两不同**的分类。任意两行判据调换都会红。
func test_each_death_pattern_gets_its_own_label() -> void:
	assert_eq(RUNNER.classify_death(false, true, true, true), RUNNER.DEATH_CLASS_NONE,
		"`greedy_near` 没死就不进这次分解（哪怕另外两条死了）")
	assert_eq(RUNNER.classify_death(true, false, false, false), RUNNER.DEATH_CLASS_SCRIPT,
		"两条都活、只有写死的脚本死 → **不是真发现**")
	assert_eq(RUNNER.classify_death(true, true, false, false), RUNNER.DEATH_CLASS_INFO,
		"前瞻活、观察面死 → 玩家有能力但看不见 → 补 UI")
	assert_eq(RUNNER.classify_death(true, true, true, false), RUNNER.DEATH_CLASS_CONTENT,
		"前瞻也死、但清扫仍找得到能按的动作 → 调内容")
	assert_eq(RUNNER.classify_death(true, true, true, true), RUNNER.DEATH_CLASS_ENDGAME,
		"前瞻也死、且一个动作都改不动 → **这才是 A/B/C 的证据**")


## **观察面优先（seed 176 那一格）**：观察面活、前瞻死且清扫说无出路 —— 仍然是 `script_too_dumb`。
## 只看世界屏就活下来了，就不可能同时是「无论如何都没有出路」。
## 首版先问前瞻，这一格被判成了 `endgame_semantics_missing`，也就是把**最强的一条好消息**
## （可避免，且只用可见信息就可避免）记成了**最强的一条坏消息**。
func test_a_seed_the_screen_alone_survives_is_never_filed_as_a_dead_end() -> void:
	assert_eq(RUNNER.classify_death(true, false, true, true), RUNNER.DEATH_CLASS_SCRIPT,
		"观察面活下来了 → 这次死亡可避免，且只靠玩家看得见的信息就可避免")
	assert_ne(RUNNER.classify_death(true, false, true, true), RUNNER.DEATH_CLASS_ENDGAME,
		"前瞻失手不构成「没有出路」的证据 —— `oracle_rollout` 不是上界")


func test_the_five_labels_are_five_different_strings() -> void:
	# 上一条的前提：五个标签必须真的两两不同（若有两个是同一个串，那五条断言就不区分任何东西）。
	var labels := [RUNNER.DEATH_CLASS_NONE, RUNNER.DEATH_CLASS_SCRIPT, RUNNER.DEATH_CLASS_INFO,
		RUNNER.DEATH_CLASS_CONTENT, RUNNER.DEATH_CLASS_ENDGAME]
	var seen := {}
	for l in labels:
		seen[String(l)] = true
	assert_eq(seen.size(), labels.size(), "五个分类标签必须两两不同")


## 观察面死而前瞻活，**必须**归「信息不够」而不是「内容太难」—— 这两行调换会把 UI 的账记到内容头上。
func test_an_information_gap_is_never_filed_as_a_content_problem() -> void:
	assert_ne(RUNNER.classify_death(true, true, false, false), RUNNER.DEATH_CLASS_CONTENT)
	assert_ne(RUNNER.classify_death(true, true, false, false), RUNNER.DEATH_CLASS_ENDGAME)
	assert_ne(RUNNER.classify_death(true, true, true, true), RUNNER.DEATH_CLASS_INFO,
		"反过来也不行：前瞻都死了还说「补个 UI 就行」是把下一棒指到没用的地方去")


func _triage_row(run_seed: int, absorbing: String, days: int, no_out: bool = false) -> Dictionary:
	return {"run_seed": run_seed, "days_reached": days, "absorbing": absorbing, "no_out": no_out}


func _triage_scans(greedy: Array, observable: Array, oracle: Array) -> Dictionary:
	return {
		"greedy_near": {"runs": greedy},
		RUNNER.POLICY_OBSERVABLE: {"runs": observable},
		RUNNER.POLICY_ORACLE: {"runs": oracle},
	}


## 三条 policy 按 run seed 对齐，逐条分类。fixture 刻意让**四条 seed 各落一类**（否则
## 「所有行都归同一类」也能全绿）。
func test_the_triage_joins_the_three_policies_by_run_seed() -> void:
	var scans := _triage_scans(
		[_triage_row(1, "deadlock", 2), _triage_row(2, "deadlock", 5),
			_triage_row(3, "deadlock", 9), _triage_row(4, "none", 60)],
		[_triage_row(1, "none", 60), _triage_row(2, "deadlock", 5),
			_triage_row(3, "deadlock", 9), _triage_row(4, "none", 60)],
		[_triage_row(1, "none", 60), _triage_row(2, "none", 60),
			_triage_row(3, "deadlock", 9, true), _triage_row(4, "none", 60)])
	var t := RUNNER.triage(scans)
	assert_true(bool(t["available"]))
	var got: Array = []
	for r in (t["rows"] as Array):
		got.append(String((r as Dictionary)["class"]))
	assert_eq(got, [RUNNER.DEATH_CLASS_SCRIPT, RUNNER.DEATH_CLASS_INFO,
		RUNNER.DEATH_CLASS_ENDGAME, RUNNER.DEATH_CLASS_NONE],
		"四条 seed 各落一类，且按 run seed 升序 —— 报告逐位可复算")
	assert_eq(int(t["greedy_deaths"]), 3, "分母 = `greedy_near` 真死了的那几条")
	assert_eq(int((t["classes"] as Dictionary)[RUNNER.DEATH_CLASS_CONTENT]), 0,
		"这份 fixture 里没有「内容太难」那一类 —— 计数不许凭空长出来")


func test_the_triage_refuses_to_run_on_two_policies() -> void:
	var t := RUNNER.triage({"greedy_near": {"runs": []}, RUNNER.POLICY_OBSERVABLE: {"runs": []}})
	assert_false(bool(t["available"]), "缺前瞻那一条就产不出三分类 —— 不许拿两条凑一个")
	assert_string_contains(String(t["reason"]), RUNNER.POLICY_ORACLE, "缺谁要说出是谁")


# ---------- 12b) 结构门：观察面读的是世界屏那三个真函数 ----------

## 匪患披露的三个判据函数**必须是 `SkeletonGameState` 上那几个**（`world_screen._bandit_text` 用的同一批）。
## 自己在 harness 里再写一份分档阈值 = 第二个真相源：世界屏改了档位、观察面还按老阈值走，
## 于是「玩家看得见什么」这句话在报告里悄悄说了假话。
func test_the_observable_risk_readout_goes_through_the_world_screens_own_functions() -> void:
	var src := "\n".join(_code_lines(RUNNER_SRC))
	var required: PackedStringArray = [
		"SkeletonGameState.tile_ambush_bp",       # 「这一格真会不会打起来」（空 encounter_tables → 0）
		"SkeletonGameState.bandit_disclosure",    # 这一档可见度允许披露到什么精度
		"SkeletonGameState.bandit_band",          # rough → 粗略档
		"SkeletonGameState.bandit_percent",       # known/insight → 准数
		"SkeletonGameState.is_wounded",           # 「重伤」那句提示，与屏共用判据
	]
	var missing: Array = []
	for entry in required:
		if not src.contains(String(entry)):
			missing.append(String(entry))
	assert_eq(missing, [],
		"观察面必须复用世界屏的披露判据，不许自己抄一份阈值；缺的：%s" % [missing])


## **Y2：起身的成本口径，harness 一个字都不许抄。**
##
## X3/X4 立的纪律（`_heal_waste` 那条）在这里逐字适用：`COLLAPSE_HP_MAX_COST` / `COLLAPSE_HP_MAX_FLOOR`
## 的唯一权威是 `SkeletonGameState`，展示侧与 sim 侧都只准**去问它**。
## 本 harness 于是只准出现三个调用（`can_rally` / `rallies_left` / `rally`），
## **不准在代码行里出现那两个常量**（注释里可以，判据只扫剥掉注释后的代码行）——
## 一旦有人写下 `hp_max - COLLAPSE_HP_MAX_COST >= COLLAPSE_HP_MAX_FLOOR`，那就是第二份规则，
## 而 X6 拍板 A/B/C 时要替换的正是那一组常量：sim 侧抄一份的话，替换完 harness 会继续按旧价钱算。
func test_the_harness_never_re_states_the_price_of_standing_up() -> void:
	var lines: Array = _code_lines(RUNNER_SRC)
	assert_gt(lines.size(), 100, "前提：真读到了 runner 源码（读不到时下面两条恒绿）")
	var src := "\n".join(lines)
	for entry in ["SkeletonGameState.can_rally", "SkeletonGameState.rallies_left",
			"SkeletonGameState.rally("]:
		assert_true(src.contains(String(entry)),
			"起身的判据/结算必须去问 GameState 本人，缺的是 `%s`" % [String(entry)])
	var offenders: Array = []
	for i in lines.size():
		var line: String = String(lines[i])
		if line.contains("COLLAPSE_HP_MAX_COST") or line.contains("COLLAPSE_HP_MAX_FLOOR"):
			offenders.append(i + 1)
	assert_eq(offenders, [],
		"这几行在代码里复述了起身的价钱（成本口径的唯一权威是 `SkeletonGameState`）：%s" % [offenders])


func test_the_lookahead_snapshots_and_restores_the_named_streams() -> void:
	var src := "\n".join(_code_lines(RUNNER_SRC))
	assert_true(src.contains("rng.snapshot_cursors()"), "预演前必须快照游标")
	assert_true(src.contains("rng.restore_cursors("), "预演后必须把游标拨回去")
	assert_true(src.contains("RngService.STREAM_NAMES"),
		"必须把**全部**命名流先实例化 —— 只快照已实例化的流，漏掉的那条拨不回去")
# =================================================================================================
# 10c) Y2 —— **动作面比对门**：屏上按得动的每一颗按钮，harness 认不认得
# =================================================================================================
#
# ## 它与 §10b 不是同一个面（这一句是本组存在的全部理由）
#
# §10b（X4）守的是「**屏印了什么字**」。X6 加的却是**一颗按得动的按钮**（`%Rally` 勉强起身），
# 而那颗按钮的文案输入（`hp_max` / `can_act`）观察面**早就有了** —— 也就是说
# **任何形式的信息面门（含「扰动 state，看屏与观察面是否同时变」这种全覆盖差分门）在结构上都看不见 X6**。
# 实测代价：X6 落地后 2126 条测试**一条都没表态**，而 `dead_end_sweep` 当场开始把一份
# `rallies_left = 4` 的存档报成「一个动作都改不动」。
#
# ## 为什么这一组能做到「全覆盖」，而 §10b 做不到
#
# **可全覆盖的从来不是等价性，是声明的穷尽性。** 屏与 harness 之间的差额有一半是**刻意的**
# （harness 只填空槽不换装、只学能解锁 build 的秘籍、跳过在练那一套……），而「刻意」在机器眼里
# 与「漏了」完全同形。故本组不去证明两边相等，而是证明**没有任何一条是未声明的**：
#
#   ① **信号侧穷尽**：`SCREEN_ACTION_SIGNALS` 的键 ≡ 世界屏脚本链上声明的全部信号。
#      屏上多一颗发新信号的按钮 → 表里没那一行 → 红。
#   ② **动作侧穷尽**：表里那些非空动作 ≡ runner 的全部 `ACT_*` 常量。
#      harness 多一个动作而屏上没有对应按钮（= 超能力）→ 红。
#   ③ **逐行的关系**：`REL_EXACT` 双向集合相等 · `REL_NARROWED` 只要求「候选 ⊆ 屏」
#      （harness 不许按一颗玩家按不到的按钮）· `REL_UNCONSUMED` 不比对，但必须写理由。
#   ④ **覆盖自证**：每一个被声明追平/收窄的动作，都必须在某一份 fixture 上**真的出现过至少一颗
#      按得动的按钮** —— 否则 ③ 那条集合相等是「两个空集」的白绿。**变异钉③正是靠这一条红的**：
#      把世界屏那颗 `%Rally` 藏掉，rally 在所有 fixture 上都不再出现 → ④红，同时 ③在倒下那一档也红。
#
# ## 它守不到什么（诚实记账）
#
#   · **既有信号 + 既有动作 + 新目标**这种漂移，在 `REL_NARROWED` 那几行看不见（⊆ 仍然成立）。
#     要收紧只能把那几行升成 EXACT，而那要先决定「harness 该不该换装 / 该不该学没用的秘籍」。
#   · 它只看**世界屏**。菜单屏与战斗屏的按钮不在本 harness 的范围内（那两屏不产世界动作）。
#   · 它不回答「按下去算得对不对」（那是 `test_skeleton_main` / `test_game_state` 的活）。

func _all_buttons(n: Node, out: Array) -> void:
	for c in n.get_children():
		if c is Button:
			out.append(c)
		_all_buttons(c, out)


## 世界屏**脚本链上声明的**信号名集合（`world_screen.gd` → `skeleton_screen.gd`）。
## 用脚本反射而不是「名字以 `_requested` 结尾」那种约定：约定挡不住一个叫别的名字的新信号。
func _screen_signal_names(screen: Node) -> Dictionary:
	var names: Dictionary = {}
	var scr: Script = screen.get_script()
	while scr != null:
		for s in scr.get_script_signal_list():
			names[String((s as Dictionary)["name"])] = true
		scr = scr.get_base_script()
	return names


## 把一份世界屏 context 挂进**真的世界屏**，**按一遍每一颗按得动的按钮**（可见且未 disabled），
## 记下屏发出的信号与参数 → `{动作: {"动作:目标": true}}`（只含表里声明为 harness 消费的那些）。
##
## **不 `await`**（同 `_equip_box_texts`）：`add_child` 同步触发 `_ready` 把按钮全建好。
## **按下去不会有任何结算发生**：屏只发信号、Main 不在场 —— 这正是「屏很薄」那条分工换来的可测性。
func _pressable_actions(ctx: Dictionary, state: Dictionary) -> Dictionary:
	var screen: SkeletonWorldScreen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(ctx)
	add_child_autofree(screen)
	var fired: Array = []
	for k in RUNNER.SCREEN_ACTION_SIGNALS:
		var sig: String = String(k)
		var spec: Array = RUNNER.SCREEN_ACTION_SIGNALS[sig]
		# 参数取法由表本身驱动（零参 / 一参），故加一个新信号必须先在表里写清它带不带参数。
		if String(spec[1]) == RUNNER.TGT_ARG0:
			screen.connect(sig, func(a): fired.append({"signal": sig, "arg": String(a)}))
		elif String(spec[1]) == RUNNER.TGT_ARG0_ARG1:
			screen.connect(sig, func(a, b): fired.append({
				"signal": sig, "arg": "%s:%s" % [String(a), String(b)]}))
		elif String(spec[1]) == RUNNER.TGT_ARG0_ARG1_ARG2:
			screen.connect(sig, func(a, b, c): fired.append({
				"signal": sig, "arg": "%s:%s:%s" % [String(a), String(b), String(c)]}))
		else:
			screen.connect(sig, func(): fired.append({"signal": sig, "arg": ""}))
	var buttons: Array = []
	_all_buttons(screen, buttons)
	assert_gt(buttons.size(), 0, "前提：这一屏真的渲染出了按钮（渲染不出来的话整组门都是空集比空集）")
	var overlay := screen.get_node("%BuildPreviewOverlay") as Control
	var apply := screen.get_node("%BuildPreviewApply") as Button
	var close := screen.get_node("%BuildPreviewClose") as Button
	var pressable_buttons: Array = []
	var tab_names := [&"MapTab", &"BuildTab", &"InventoryTab", &"ActionTab"]
	for tab_name in tab_names:
		(screen.get_node("%" + String(tab_name)) as Button).pressed.emit()
		for candidate_v in buttons:
			var candidate := candidate_v as Button
			if candidate.name in tab_names or candidate.disabled:
				continue
			if _visible_inside_screen(candidate, screen):
				pressable_buttons.append(candidate)
	for b in pressable_buttons:
		var btn: Button = b
		# Sidebar page selectors emit no harness action and mutate which action page
		# is visible. Exercising them here would hide the map before its real
		# controls are enumerated, turning the comparison into empty sets.
		# Modal controls are driven immediately after each real View opener below.
		# Enumerating them later would depend on the last preview selected and would
		# press controls that are unreachable while the overlay is closed.
		if overlay.is_ancestor_of(btn):
			continue
		if btn.disabled:
			continue
		var fired_before: int = fired.size()
		btn.pressed.emit()
		# Product map nodes arm on the first activation and commit the same route on
		# the second. Exercise both visible activations; terminal-route guards still
		# emit no move signal after the repeated press.
		if btn.has_meta("tile_id") and not String(btn.get_meta("tile_id", "")).is_empty() \
				and fired.size() == fired_before:
			btn.pressed.emit()
		# Main-goal challenge mirrors the product's visible two-stage commitment:
		# the first activation arms the button, the second emits the existing
		# boss_requested signal.  The harness must exercise both player-visible
		# activations instead of treating the confirmation guard as a missing action.
		if btn == screen.get_node("%BossFight") and fired.size() == fired_before:
			btn.pressed.emit()
		if overlay.visible:
			if apply.is_visible_in_tree() and not apply.disabled:
				apply.pressed.emit()
			close.pressed.emit()

	var out: Dictionary = {}
	for f in fired:
		var row: Dictionary = f
		var spec2: Array = RUNNER.SCREEN_ACTION_SIGNALS[String(row["signal"])]
		var action: String = String(spec2[0])
		if action.is_empty():
			continue                              # 声明为「本 harness 不消费」的信号，不参与比对
		var how: String = String(spec2[1])
		var target: String = ""
		if how == RUNNER.TGT_ARG0:
			target = String(row["arg"])
		elif how == RUNNER.TGT_TILE:
			target = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
		elif how == RUNNER.TGT_BOSS:
			target = SkeletonGameState.BOSS_ENC
		if not out.has(action):
			out[action] = {}
		(out[action] as Dictionary)["%s:%s" % [action, target]] = true
	return out


func _visible_inside_screen(control: Control, screen: Control) -> bool:
	var cursor: Control = control
	while cursor != null:
		if not cursor.visible:
			return false
		if cursor == screen:
			return true
		cursor = cursor.get_parent() as Control
	return false


## `action_candidates` 里 **available** 的那些 → 同一种 `{动作: {"动作:目标": true}}` 形状。
func _candidate_actions(state: Dictionary, item_defs: Dictionary,
		tagged_gear: bool = false, swap_gear: bool = false) -> Dictionary:
	var out: Dictionary = {}
	for c in RUNNER.action_candidates(state, item_defs, tagged_gear, swap_gear):
		var cand: Dictionary = c
		if not bool(cand["available"]):
			continue
		var action: String = String(cand["action"])
		if not out.has(action):
			out[action] = {}
		(out[action] as Dictionary)["%s:%s" % [action, String(cand["target"])]] = true
	return out


func _sorted_keys(d: Variant) -> Array:
	var out: Array = (d as Dictionary).keys() if d is Dictionary else []
	out.sort()
	return out


## 把玩家挪到某个 tile（**经真 Reducer**，同 `_hp_set`/`_hp_max_set` 的纪律）——
## 摆「站在破庙上」那一档用，好让「挑战强敌」这一行的 EXACT 比对不是空集比空集。
func _tile_set(state: Dictionary, tile_id: String) -> Dictionary:
	var d := WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": tile_id,
		"source_system": "test", "reason": "fixture"})
	assert_not_null(d, "前提：fixture 的 player_tile delta 造得出来")
	var next: Variant = Reducer.apply(state, [d])
	assert_not_null(next, "前提：Reducer 接受这条 player_tile fixture")
	return next


## 七份 fixture，合起来让**每一个被声明追平/收窄的动作**都至少出现过一颗按得动的按钮
## （覆盖自证见 ④）。缺哪一档，那一条断言会点名说缺谁。
func _action_surface_fixtures() -> Array:
	var fresh := SkeletonGameState.new_game(43)
	var stocked := _hp_set(_with_owned(_with_owned(_with_owned(_with_owned(fresh,
		"item.weapon.liufeng_dao", 1),                 # 空槽可配（净属性 +15）
		"item.manual.leiyin_quan_pu", 1),              # 参悟了会解锁一套锁着的 build
		"item.manual.xihun_zhang_pu", 1),              # **屏上有、候选里没有**：它不解锁任何 build
		"item.consumable.jinchuang_yao", 2), 60)       # 不满血 → 服用按钮按得动
	var down := _hp_set(fresh, 0)
	# R10-08 split View from Apply. A manual merely sitting in the bag covers
	# `learn`, not `build`; use the real ledger once so an unlocked non-current
	# build produces an enabled modal Apply action.
	var items := SkeletonGameState.load_item_defs()
	var manual_in_bag := _with_owned(fresh, "item.manual.leiyin_quan_pu", 1)
	var unlocked_v: Variant = Reducer.apply(manual_in_bag,
		LtLootLedger.learn(manual_in_bag, items["item.manual.leiyin_quan_pu"]) as Array)
	assert_not_null(unlocked_v, "前提：真实 ledger 能参悟雷音拳谱并解锁一个非当前 build")
	var unlocked: Dictionary = unlocked_v as Dictionary if unlocked_v is Dictionary else fresh
	# **AJ2 追加的第六份**：身上真穿着一件、行囊里同槽躺着一件更好的、外加一件只带词条的。
	# 没有它，上面那道主门新加的「四种开关组合」是四份**逐位相同**的候选表在比同一件事
	# （其余既有 fixture 一个空槽都没占住、也没有只带词条的东西）—— 那正是本仓记过的「白绿」形状。
	var worn := _wearing(_with_owned(_with_owned(_with_owned(fresh,
		"item.weapon.old_iron_sword", 1), "item.weapon.liufeng_dao", 1),
		"item.curio.zhenlei_fu", 1),
		SkeletonGameState.load_item_defs(), "item.weapon.old_iron_sword")
	return [
		{"name": "清河镇 · 满血新游戏", "state": fresh},
		{"name": "清河镇 · 带装备/秘籍/伤药且不满血", "state": stocked},
		{"name": "清河镇 · 已参悟雷音拳谱且仍练起手式", "state": unlocked},
		{"name": "清河镇 · 主手已穿、同槽有更好的、另有只带词条的（AJ2：让两位开关真的咬得到）",
			"state": worn},
		{"name": "倒下 · 无药但还能起身", "state": down},
		{"name": "倒下 · 上限已折到底（真死局）",
			"state": _hp_max_set(down, SkeletonGameState.COLLAPSE_HP_MAX_FLOOR)},
		{"name": "站在破庙（强敌就在此地）", "state": _tile_set(fresh, SkeletonGameState.BOSS_TILE)},
	]


## ① 信号侧穷尽：**屏能发的每一个信号，表里都得有一行。**
func test_the_action_table_names_every_signal_the_world_screen_can_emit() -> void:
	var screen: SkeletonWorldScreen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(_product_world_context(
		SkeletonGameState.new_game(43), SkeletonGameState.load_item_defs()))
	add_child_autofree(screen)
	var real := _sorted_keys(_screen_signal_names(screen))
	assert_gt(real.size(), 5, "前提：反射真读到了信号表（读不到时下面那条是空集比空集）")
	assert_eq(real, _sorted_keys(RUNNER.SCREEN_ACTION_SIGNALS),
		"世界屏声明的信号与动作台账必须逐个对上 —— 多出来的那个就是「屏上新长了一颗按钮而 harness 不知道」，"
		+ "少掉的那个是台账里躺着一条早已删掉的路。屏侧：%s" % [real])


## ② 动作侧穷尽：**harness 的每一个 `ACT_*` 都得说清它对应屏上哪一颗按钮。**
## 反射读常量表而不是手抄一份动作清单 —— 手抄的那份会跟 `ACT_*` 一起漂。
func test_every_harness_action_is_tied_to_a_button_the_player_can_press() -> void:
	var acts: Array = []
	# **必须先落成一个 `GDScript` 值**：`RUNNER.get_script_constant_map()` 会被解析成「在类上静态调用」
	# 而那个方法不是 static（Godot 4.6 直接 Parse Error）。这一行是反射，不是第二份路径来源。
	var runner_script: GDScript = RUNNER
	var consts: Dictionary = runner_script.get_script_constant_map()
	for k in consts:
		if String(k).begins_with("ACT_"):
			acts.append(String(consts[k]))
	acts.sort()
	assert_gt(acts.size(), 5, "前提：反射真读到了 `ACT_*` 常量（读不到时下面那条恒绿）")
	var declared: Array = []
	for k in RUNNER.SCREEN_ACTION_SIGNALS:
		var action: String = String((RUNNER.SCREEN_ACTION_SIGNALS[k] as Array)[0])
		if not action.is_empty():
			declared.append(action)
	declared.sort()
	assert_eq(declared, acts,
		"每个 harness 动作恰对应一个屏侧信号；多出来的动作 = harness 有一项玩家做不到的超能力。"
		+ "动作：%s vs 台账：%s" % [acts, declared])


## ③ + ④ 逐行的关系 + 覆盖自证。**这一条是本组的主门。**
##
## ## AJ2：**四种开关组合都要过这道门**，而不只是默认那一种
##
## AF2 §十二.2 给的判据是「改完之后 harness 的动作面必须是真玩家动作面的**子集**且**严格更大**」。
## 本门此前只对**两位开关都关**的那一份候选表比过 —— 也就是说「打开开关之后 harness 会不会去按
## 一颗屏上按不动的按钮」在这个仓库里**从来没有被验过**。四种组合各比一遍，代价是这道门的
## 断言数 ×4；换来的是那句判据的前半句（子集）从一句话变成每次 CI 都会重算的读数。
## （后半句「严格更大」在 §7c 那条 `..._only_grow_the_action_surface` 上，两条合起来才是完整判据。）
func test_every_button_the_player_can_press_is_one_the_harness_knows_about() -> void:
	var items := SkeletonGameState.load_item_defs()
	var covered: Dictionary = {}
	# `[tagged_gear, swap_gear]`：默认那一档排在第一位，好让红字里先看见它。
	var configs: Array = [[false, false], [true, false], [false, true], [true, true]]
	for f in _action_surface_fixtures():
		var fx: Dictionary = f
		var state: Dictionary = fx["state"]
		# 屏那一侧与开关无关（`_equip_choices` 不认得这两位）—— 每份 fixture 只量一次。
		var on_screen := _pressable_actions(_product_world_context(state, items), state)
		for cfg in configs:
			var bits: Array = cfg
			var tag: bool = bool(bits[0])
			var swp: bool = bool(bits[1])
			var label: String = "%s（tagged=%s swap=%s）" % [String(fx["name"]), tag, swp]
			var in_harness := _candidate_actions(state, items, tag, swp)
			for k in RUNNER.SCREEN_ACTION_SIGNALS:
				var spec: Array = RUNNER.SCREEN_ACTION_SIGNALS[k]
				var action: String = String(spec[0])
				if action.is_empty():
					continue
				var screen_set: Array = _sorted_keys(on_screen.get(action, {}))
				var harness_set: Array = _sorted_keys(in_harness.get(action, {}))
				if not screen_set.is_empty():
					covered[action] = true
				if String(spec[2]) == RUNNER.REL_EXACT:
					assert_eq(harness_set, screen_set,
						"[%s · %s] 声明追平，两边必须逐项相同：屏 %s vs 候选 %s（理由：%s）" % [
							label, action, screen_set, harness_set, String(spec[3])])
				else:
					var extra: Array = []
					for lbl in harness_set:
						if not screen_set.has(lbl):
							extra.append(lbl)
					assert_eq(extra, [],
						"[%s · %s] 声明收窄（候选 ⊆ 屏），但 harness 要按玩家按不到的：%s（屏 %s）" % [
							label, action, extra, screen_set])
	# ④b **AJ2 的覆盖自证**：四种组合若在每一份 fixture 上都给出同一张候选表，
	# 上面那圈 ×4 就是同一件事比了四遍。要求至少存在一份 fixture 让「两位都开」严格多出东西。
	var grew: bool = false
	for f2 in _action_surface_fixtures():
		var st2: Dictionary = (f2 as Dictionary)["state"]
		var a := _sorted_keys(_candidate_actions(st2, items, false, false).get(RUNNER.ACT_EQUIP, {}))
		var b := _sorted_keys(_candidate_actions(st2, items, true, true).get(RUNNER.ACT_EQUIP, {}))
		if b.size() > a.size():
			grew = true
	assert_true(grew,
		"反空转：没有任何一份 fixture 让两位开关咬得到 —— 那么上面那圈四种组合是同一张表比了四遍")
	# ④ 覆盖自证：没在任何一份 fixture 上真出现过的动作，它那条集合相等是白绿的。
	var uncovered: Array = []
	for k in RUNNER.SCREEN_ACTION_SIGNALS:
		var spec2: Array = RUNNER.SCREEN_ACTION_SIGNALS[k]
		if String(spec2[0]).is_empty():
			continue
		if not covered.has(String(spec2[0])):
			uncovered.append(String(spec2[0]))
	uncovered.sort()
	assert_eq(uncovered, [],
		"这些动作在五份 fixture 上一颗按得动的按钮都没出现过 —— 它们那条比对是「空集 == 空集」的白绿："
		+ "%s。要么补一份 fixture，要么屏那侧真的把这颗按钮弄没了" % [uncovered])


## 台账自身的形状门：三种关系一个不缺、每一行都写了理由。
## **「关系」不许只剩一种取值** —— 若哪天全表都退成 `REL_UNCONSUMED`，上面那道主门就什么都不比了。
func test_the_action_ledger_uses_all_three_relations_and_every_row_says_why() -> void:
	var seen: Dictionary = {}
	for k in RUNNER.SCREEN_ACTION_SIGNALS:
		var spec: Array = RUNNER.SCREEN_ACTION_SIGNALS[k]
		assert_eq(spec.size(), 4, "`%s` 那一行的形状必须是 `[动作, 目标取法, 关系, 理由]`" % [String(k)])
		var rel: String = String(spec[2])
		assert_true(rel in [RUNNER.REL_EXACT, RUNNER.REL_NARROWED, RUNNER.REL_UNCONSUMED],
			"`%s` 的关系 `%s` 不在三种之内" % [String(k), rel])
		assert_false(String(spec[3]).strip_edges().is_empty(),
			"`%s` 那一行没写理由 —— 台账的价值全在理由上，没理由的一行等于一个没人敢动的豁免" % [String(k)])
		assert_eq(String(spec[0]).is_empty(), rel == RUNNER.REL_UNCONSUMED,
			"`%s`：只有声明「不消费」的行才允许动作为空，反之亦然" % [String(k)])
		seen[rel] = true
	assert_eq(_sorted_keys(seen), [RUNNER.REL_EXACT, RUNNER.REL_NARROWED, RUNNER.REL_UNCONSUMED],
		"三种关系必须都真的用到（少一种说明台账塌成了一句空话）")


# =================================================================================================
# 13) BB2 —— `boss_naive` 对照 与 charter 链的逐环日戳
# =================================================================================================
#
# **这一组守的是一个「对照物」的完整性，不是一个数值。**
#
# `boss_naive` 存在的唯一理由是回答 charter 那句话（「为了打一个 boss，愿意去刷一个地点、
# **换一套 build**」）今天成不成立，而它只有在**与 `boss_rush` 只差参悟与改练那两行**时才回答得了。
# 任何一次「顺手让它也学一下」或「顺手让它多绕一格」的改动都会让 BB2 那份留档在无人表态的情况下
# 失去它的对照物 —— 同 §11 那条 `prices_the_cap` 的配方，也同 Y3 的原话。
#
# 故这里钉的是**两条策略之间的差集**（穷尽枚举一批 ctx，逐个比 `decide` 的返回），
# 而不是「boss_naive 在某个 ctx 上返回了 X」那种单点断言 —— 后者挡不住「它在别的 ctx 上偷偷学了」。

## 覆盖 `decide` 里 boss 那两段每一条分支的一批 ctx（每一份都能让至少一条分支翻面）。
func _boss_branch_contexts() -> Array:
	return [
		_ctx({"tile": BOSS_A}),
		_ctx({"tile": BOSS_B}),
		_ctx({"tile": BOSS_A, "can_scavenge_here": true}),
		_ctx({"tile": BOSS_A, "learnables": ["item.manual.m1", "item.manual.m2"]}),
		_ctx({"tile": BOSS_A, "boss_build_unlocked": true}),
		_ctx({"tile": BOSS_A, "boss_build_unlocked": true, "current_build": RUNNER.BOSS_BUILD}),
		_ctx({"tile": BOSS_A, "can_fight_boss": true}),
		_ctx({"tile": BOSS_A, "can_fight_boss": true, "boss_build_unlocked": true,
			"current_build": RUNNER.BOSS_BUILD}),
		_ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 40,
			"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 2}]}),
		_ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 40, "boss_build_unlocked": true,
			"current_build": RUNNER.BOSS_BUILD,
			"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 2}]}),
		_ctx({"tile": BOSS_A, "hp": 20, "learnables": ["item.manual.m1"],
			"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 1}]}),
	]


## **对照的定义性质**：`boss_naive` 在**任何** ctx 上都不参悟、不改练。
## 它红了 = BB2 那份留档里「不换 build 直接打」那一列不再是那件事。
func test_the_naive_control_never_learns_and_never_switches_build() -> void:
	var offenders: Array = []
	for c in _boss_branch_contexts():
		var d := RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, c)
		if String(d["action"]) in [RUNNER.ACT_LEARN, RUNNER.ACT_BUILD]:
			offenders.append("%s→%s" % [String(d["action"]), String(d["target"])])
	assert_eq(offenders, [],
		"`boss_naive` 是「不换 build 直接打 boss」那条对照，它一旦参悟/改练就不再是对照：%s" % [offenders])
	# **前提**：同一批 ctx 上 `boss_rush` 真的会做这两件事，否则上面那条是「空集 == 空集」的白绿。
	var rush_did: Dictionary = {}
	for c2 in _boss_branch_contexts():
		rush_did[String(RUNNER.decide("boss_rush", c2)["action"])] = true
	assert_true(rush_did.has(RUNNER.ACT_LEARN),
		"前提：这批 ctx 里必须有让 `boss_rush` 参悟的一份，否则上一条断言不区分任何东西")
	assert_true(rush_did.has(RUNNER.ACT_BUILD),
		"前提：这批 ctx 里必须有让 `boss_rush` 改练的一份")


## **差集的正面一半：改练之后两条策略必须完全同一条线。**
##
## ⚠️ **第一版这条门写成「凡 boss_rush 没在参悟/改练的 ctx 两者必须相同」，它当场红了 ——
## 而红得对，是我的判据错了**：`boss_rush` 的挑战条件里**还带着**
## `boss_build_unlocked and current_build == BOSS_BUILD` 两个前置，所以在「站在 boss 格、
## 但还没换 build」那一格上，它选**走开**、`boss_naive` 选**挑战**。那不是第三处差异，
## 那**正是**删掉那两行的后果，也正是 BB2 要量的那件事（「不换就不打」vs「不换也打」）。
## 故本门只在**换完之后**的局面上要求逐字相同 —— 那一段才是「两条策略共用的那条线」。
func test_the_control_walks_the_same_line_once_the_swap_has_happened() -> void:
	var diffs: Array = []
	var compared: int = 0
	for base in _boss_branch_contexts():
		# 摆成「已解锁 + 已在练克制 build + 没有待参悟的秘籍」= `boss_rush` 那两行都不会触发。
		var c: Dictionary = base.duplicate(true)
		c["boss_build_unlocked"] = true
		c["current_build"] = RUNNER.BOSS_BUILD
		c["learnables"] = []
		var rush := RUNNER.decide("boss_rush", c)
		assert_false(String(rush["action"]) in [RUNNER.ACT_LEARN, RUNNER.ACT_BUILD],
			"前提：换完之后 `boss_rush` 不该再参悟/改练（否则下面比的是另一件事）")
		compared += 1
		var naive := RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, c)
		if String(rush["action"]) != String(naive["action"]) \
				or String(rush["target"]) != String(naive["target"]):
			diffs.append("%s/%s vs %s/%s" % [String(rush["action"]), String(rush["target"]),
				String(naive["action"]), String(naive["target"])])
	assert_gt(compared, 4, "前提：真的比到了好几份 ctx（比不到时下面那条恒绿）")
	assert_eq(diffs, [],
		"改练之后两条策略必须逐字同一条线（同一条路线、同一条回血线、同一条搜刮线）——"
		+ "差一格，BB2 的配对对照就不再是受控的：%s" % [diffs])


## **差集的另一半，写成一条会红的断言：那两行删掉之后唯一多出来的行为差异，就是「不换也打」。**
## 这一条把上面那次判据错误钉成了正面事实 —— 它红了说明**门限本身**没了（`boss_rush` 开始裸打），
## 或者对照开始等门限（`boss_naive` 不再是对照）。
func test_the_only_other_difference_is_that_the_control_challenges_without_the_counter_build() -> void:
	var ungated := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 100, "hp_max": 120,
		"boss_build_unlocked": false, "current_build": SkeletonGameState.PLAYER_LOADOUT})
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, ungated)["action"]), RUNNER.ACT_BOSS,
		"对照穿着起手那套也照按挑战键 —— 这正是「不刷也一样赢」那个命题的载体")
	assert_ne(String(RUNNER.decide("boss_rush", ungated)["action"]), RUNNER.ACT_BOSS,
		"`boss_rush` 在没换 build 时不许挑战 —— 它红了说明那条「刷够了才打」的自律没了，"
		+ "两条策略于是塌成同一条，BB2 的对照当场作废")


func test_the_control_is_in_the_all_policy_list_and_parses() -> void:
	assert_true(Array(RUNNER.ALL_POLICIES).has(RUNNER.POLICY_BOSS_NAIVE),
		"对照没进 `--policy all` 的清单 = 扫描里根本没有那一行")
	var parsed := RUNNER._parse_args(["--loopsim", "--policy", RUNNER.POLICY_BOSS_NAIVE,
		"--days", "3", "--out", "res://x.json"])
	assert_eq(String(parsed["error"]), "", "`--policy boss_naive` 必须解析得过")
	assert_eq(Array(parsed["policies"]), [RUNNER.POLICY_BOSS_NAIVE])


## **`boss_naive` 站在 boss 格上就真的会去按那颗按钮**（否则它「打不赢」是因为它没打）。
func test_the_control_actually_presses_the_challenge_button() -> void:
	var d := RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE,
		_ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 100, "hp_max": 120}))
	assert_eq(String(d["action"]), RUNNER.ACT_BOSS, "站在 boss 格、血过半 → 挑战")
	assert_eq(String(d["target"]), SkeletonGameState.BOSS_ENC)
	var half := RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE,
		_ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 40, "hp_max": 120,
			"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 1}]}))
	assert_eq(String(half["action"]), RUNNER.ACT_CONSUME, "半血以下先回血（与 boss_rush 同一条线）")


# ---------- charter 链的逐环聚合 ----------

func _chain_run(reach: int, manual: int, unlock: int, use: int,
		by_build: Dictionary, win_day: int, win_build: String) -> Dictionary:
	var attempts: int = 0
	var won: int = 0
	for k in by_build:
		attempts += int((by_build[k] as Array)[0])
		won += int((by_build[k] as Array)[1])
	return {"chain": {
		"reached_boss_tile_day": reach, "manual_in_bag_day": manual,
		"boss_build_unlocked_day": unlock, "boss_build_in_use_day": use,
		"boss_by_build": by_build, "boss_attempts": attempts, "boss_wins": won,
		"boss_first_win_day": win_day, "boss_first_win_build": win_build,
	}}


## **五环的分子两两不同** —— 任意两栏读串了都会红（若各环期望值相同，这条门什么也不区分）。
func test_the_chain_counts_each_link_separately() -> void:
	var runs: Array = [
		# 走到了、没拿到秘籍、当然也没解锁、没改练、没挑战
		_chain_run(4, -1, -1, -1, {}, -1, ""),
		# 走到了、拿到了、没解锁（拿到的不是那一本）
		_chain_run(4, 9, -1, -1, {}, -1, ""),
		# 解锁了但没改练
		_chain_run(4, 9, 20, -1, {}, -1, ""),
		# 改练了、挑战了、输了
		_chain_run(4, 9, 20, 20, {RUNNER.BOSS_BUILD: [2, 0]}, -1, ""),
		# 全程走通：换了 build 之后赢
		_chain_run(4, 9, 20, 20, {RUNNER.BOSS_BUILD: [2, 1]}, 21, RUNNER.BOSS_BUILD),
		# **对照那一行**：一次都没解锁、穿起手那套赢了 —— charter 那句话的反例
		_chain_run(4, 9, -1, -1, {SkeletonGameState.PLAYER_LOADOUT: [3, 1]}, 4,
			SkeletonGameState.PLAYER_LOADOUT),
	]
	var c := RUNNER.chain_summary(runs)
	assert_eq(int(c["seeds_count"]), 6)
	assert_eq(int(c["reached_boss_tile"]), 6, "六局都走到了破庙")
	assert_eq(int(c["manual_in_bag"]), 5, "第一局没拿到秘籍")
	assert_eq(int(c["boss_build_unlocked"]), 3, "只有三局解锁了克制 build")
	assert_eq(int(c["boss_build_in_use"]), 2, "解锁了不等于改练了（第三局解锁但没改）")
	assert_eq(int(c["boss_attempted"]), 3, "只有三局按过挑战键")
	assert_eq(int(c["boss_won"]), 2, "两局赢过")
	assert_eq(int(c["won_with_counter_build"]), 1,
		"**只有一局是「换了 build 之后赢」** —— 另一局是穿起手那套赢的，"
		+ "这一栏与 `boss_won` 相等时 charter 那句话就在机制上为假，故两者必须分得开")


## **逐 build 的胜率是按下挑战键那一刻在练哪一套记的**，两条 build 的分母不许混。
func test_the_per_build_win_rate_keeps_the_two_builds_apart() -> void:
	var runs: Array = [
		_chain_run(4, 9, 20, 20, {RUNNER.BOSS_BUILD: [4, 3]}, 21, RUNNER.BOSS_BUILD),
		_chain_run(4, 9, -1, -1, {SkeletonGameState.PLAYER_LOADOUT: [4, 1]}, 4,
			SkeletonGameState.PLAYER_LOADOUT),
	]
	var rows: Array = RUNNER.chain_summary(runs)["per_build"]
	assert_eq(rows.size(), 2, "两套 build 各一行")
	var by_id: Dictionary = {}
	for r in rows:
		by_id[String((r as Dictionary)["build"])] = r
	assert_eq(int((by_id[RUNNER.BOSS_BUILD] as Dictionary)["win_rate_bp"]), 7500,
		"克制 build：3/4 = 75.00%")
	assert_eq(int((by_id[SkeletonGameState.PLAYER_LOADOUT] as Dictionary)["win_rate_bp"]), 2500,
		"起手那套：1/4 = 25.00% —— 两个数必须不同，否则这条门不区分「读串了栏」")
	assert_true(bool((by_id[RUNNER.BOSS_BUILD] as Dictionary)["is_counter_build"]))
	assert_false(bool((by_id[SkeletonGameState.PLAYER_LOADOUT] as Dictionary)["is_counter_build"]))


## **日戳读的是真实入口，不是本文件另算的一份**：一份真 `new_game()` 的开局，
## 出生格与起手那套 build 必须各带一个第 0 天的戳，而破庙/克制 build 必须是「从未发生」。
func test_the_chain_stamps_read_the_real_state_at_day_zero() -> void:
	var state := SkeletonGameState.new_game(6)
	var acc := RUNNER._new_accumulators(state)
	RUNNER._stamp_chain(acc, state, SkeletonGameState.load_item_defs())
	var tiles: Dictionary = acc["tiles_visited"]
	assert_eq(int(tiles.get(SkeletonGameState.WORLD_START_TILE, -1)), 0,
		"出生格必须带第 0 天的戳")
	assert_false(tiles.has(SkeletonGameState.BOSS_TILE),
		"第 0 天还没走到破庙 —— 若它已在表里，说明日戳读的不是 `player_tile`")
	assert_eq(int((acc["build_days"] as Dictionary).get(SkeletonGameState.PLAYER_LOADOUT, -1)), 0,
		"起手那套 build 第 0 天就在练")
	assert_false((acc["build_days"] as Dictionary).has(RUNNER.BOSS_BUILD),
		"第 0 天没在练克制 build")
	assert_false((acc["unlock_days"] as Dictionary).has(RUNNER.BOSS_BUILD),
		"第 0 天克制 build 还锁着（G1：它吊在雷音拳谱后面）—— 这一条红了说明 G1 那道门限没了")
	assert_true((acc["unlock_days"] as Dictionary).has(SkeletonGameState.PLAYER_LOADOUT),
		"起手那套无条件可选，第 0 天就该有戳")
	assert_eq(int(acc["manual_in_bag_day"]), -1, "新游戏行囊是空的，一本秘籍都没有")


# =================================================================================================
# 14) CC1 —— `boss_opportunist`：把「换 build」与「不换就不打」拆开的那一条
# =================================================================================================
#
# **这一组守的东西与 §13 完全同型，只是靶子换了一个**：BB2 量出 `boss_rush` 端到端 50.0% 而
# `boss_naive` 72.4%（配对差 −22.4%），并在自己的「我最该被质疑的几处」第 1 条写下：
#
# > `boss_rush` 不是「会刷的玩家」，是「**刷够了才肯打的玩家**」。那 −22.4% 里混着
# > **换 build 这个动作**，和「**不换就不打**」那条自律。我没有第三条策略拆开它们。
#
# `boss_opportunist` 就是那第三条。**它只有在与两边各只差一处时才拆得开**，故这里钉的仍然是
# **差集**（穷尽枚举同一批 ctx，逐个比 `decide` 的返回），而不是「它在某个 ctx 上返回了 X」。
#
# 三条 boss 策略构成一张 2×2 表的三格（第四格「不换却要等换完」自相矛盾）：
#   | | 会参悟/改练 | 不换就不打 |
#   | `boss_rush`        | ✔ | ✔ |
#   | `boss_opportunist` | ✔ | ✘ |
#   | `boss_naive`       | ✘ | ✘ |
# 两条差集各只动一位，于是两个配对差可加，且和恒等于 BB2 报的 `rush − naive`。
# **那条加法在报告里是可核的（本棒实测 −22.41% + 0.00% = −22.41%），而它成立的前提就是下面两条门。**


## **差集之一：与 `boss_rush` 的唯一差别是「不等改练完成就按挑战键」。**
## 凡两者不同，必须是 `boss_opportunist` 选了挑战而 `boss_rush` 没选 —— 别的任何一种分歧都说明
## 我不止删了那两个前置。
func test_the_opportunist_differs_from_boss_rush_only_by_challenging_before_the_swap() -> void:
	var diffs: Array = []
	var challenged: int = 0
	for c in _boss_branch_contexts():
		var rush := RUNNER.decide("boss_rush", c)
		var opp := RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, c)
		if String(rush["action"]) == String(opp["action"]) \
				and String(rush["target"]) == String(opp["target"]):
			continue
		if String(opp["action"]) == RUNNER.ACT_BOSS and String(rush["action"]) != RUNNER.ACT_BOSS:
			challenged += 1
			continue
		diffs.append("%s/%s vs %s/%s" % [String(rush["action"]), String(rush["target"]),
			String(opp["action"]), String(opp["target"])])
	assert_eq(diffs, [],
		"`boss_opportunist` 与 `boss_rush` 的差集必须只有「不等改练完成就挑战」这一处 —— "
		+ "多出任何一处，CC1 的 `rush − opportunist` 就不再是「不换就不打」那条自律的价钱：%s" % [diffs])
	assert_gt(challenged, 0,
		"前提：这批 ctx 里必须真有让两者分歧的一份，否则上一条是「空集 == 空集」的白绿")


## **差集之二：与 `boss_naive` 的唯一差别是它会参悟/改练。**
## 凡两者不同，必须是 `boss_opportunist` 选了 `learn`/`build` —— 这一条把「换 build 这个动作」
## 定义成一个**可穷尽枚举**的差集，BB2 判据里那句「换 build 这个动作本身」才有确切所指。
func test_the_opportunist_differs_from_the_naive_control_only_by_learning_and_switching() -> void:
	var diffs: Array = []
	var swapped: int = 0
	for c in _boss_branch_contexts():
		var naive := RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, c)
		var opp := RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, c)
		if String(naive["action"]) == String(opp["action"]) \
				and String(naive["target"]) == String(opp["target"]):
			continue
		if String(opp["action"]) in [RUNNER.ACT_LEARN, RUNNER.ACT_BUILD]:
			swapped += 1
			continue
		diffs.append("%s/%s vs %s/%s" % [String(naive["action"]), String(naive["target"]),
			String(opp["action"]), String(opp["target"])])
	assert_eq(diffs, [],
		"`boss_opportunist` 与 `boss_naive` 的差集必须只有参悟/改练两个动作 —— "
		+ "多出任何一处，CC1 的 `opportunist − naive` 就不再是「换 build 这个动作」的贡献：%s" % [diffs])
	assert_gt(swapped, 0, "前提：这批 ctx 里必须真有让它参悟/改练的一份")


## **正面一半：站在 boss 格上、穿着起手那套、门限没开 —— 它照按挑战键（同 `boss_naive`），
## 而 `boss_rush` 不按。** 这一条红了说明它退化成了 `boss_rush`（自律又长回来了），
## 那样 `opportunist − naive` 会把「不换就不打」的代价重新混进来。
func test_the_opportunist_challenges_without_the_counter_build() -> void:
	var ungated := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 100, "hp_max": 120,
		"boss_build_unlocked": false, "current_build": SkeletonGameState.PLAYER_LOADOUT})
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, ungated)["action"]),
		RUNNER.ACT_BOSS, "没解锁也照打 —— 这正是它与 `boss_rush` 的那一处差别")
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, ungated)["action"]), RUNNER.ACT_BOSS,
		"前提：对照在同一份 ctx 上也打（两者在这一格上必须同选，否则差集那条门比的是别的东西）")
	assert_ne(String(RUNNER.decide("boss_rush", ungated)["action"]), RUNNER.ACT_BOSS,
		"前提：`boss_rush` 在同一份 ctx 上不打")


## **正面另一半：解锁了它真的会改练（这是它与 `boss_naive` 的那一处差别）。**
## 摆成「已解锁 · 还在练起手那套 · 没有待参悟的秘籍 · 站在 boss 格上血满」：
## 它必须先改练；对照在同一份 ctx 上直接挑战。**两条期望不同，故这一条区分得了东西。**
func test_the_opportunist_swaps_the_moment_it_is_unlocked() -> void:
	var c := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 120, "hp_max": 120,
		"boss_build_unlocked": true, "current_build": SkeletonGameState.PLAYER_LOADOUT,
		"learnables": []})
	var opp := RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, c)
	assert_eq(String(opp["action"]), RUNNER.ACT_BUILD, "解锁了就改练")
	assert_eq(String(opp["target"]), RUNNER.BOSS_BUILD)
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, c)["action"]), RUNNER.ACT_BOSS,
		"对照在同一份 ctx 上直接挑战 —— 两条期望不同，这条门才区分得了东西")


func test_the_opportunist_is_in_the_all_policy_list_and_parses() -> void:
	assert_true(Array(RUNNER.ALL_POLICIES).has(RUNNER.POLICY_BOSS_OPPORTUNIST),
		"没进 `--policy all` 的清单 = 扫描里根本没有那一行")
	var parsed := RUNNER._parse_args(["--loopsim", "--policy", RUNNER.POLICY_BOSS_OPPORTUNIST,
		"--days", "3", "--out", "res://x.json"])
	assert_eq(String(parsed["error"]), "", "`--policy boss_opportunist` 必须解析得过")
	assert_eq(Array(parsed["policies"]), [RUNNER.POLICY_BOSS_OPPORTUNIST])


## **本策略成立的**唯一**前提，写成一条会红的断言：参悟与改练都不推进天数、不消费任何命名流。**
##
## **为什么非有不可**：`boss_opportunist` 把 `ACT_LEARN`/`ACT_BUILD` 排在挑战之前。只要这两件事
## 是**免费**的，这个次序就不会让它晚打一天，于是它与 `boss_naive` 的差就**只有换 build 这一件事**。
## 一旦哪天有人给参悟加上「静修一天」或者让它掷一次骰，**这条次序会静默地把它变回一条绕路策略**，
## 而 CC1 那句「Δ = 0.00% ⇒ 换 build 这个动作本身无贡献」当场变成一句关于绕路成本的话 ——
## **读数照样出得来、照样双跑一致、照样没有任何门会红。** 这与 §11 那条「预演不许留下 RNG 痕迹」
## 是同一种门：守的是一个在行为上完全不可观测的前提。
func test_learning_and_switching_cost_no_day_and_no_random_draw() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var manual := "item.manual.leiyin_quan_pu"
	var state := _with_owned(SkeletonGameState.new_game(11), manual, 1)
	var day0: int = int(state.get("current_day", 0))
	var rng := RUNNER.world_rng_for(state)
	RUNNER.ensure_streams(rng)
	var before: Dictionary = rng.snapshot_cursors()
	assert_eq(before.size(), Array(RngService.STREAM_NAMES).size(),
		"前提：全部命名流都已实例化，否则「游标没动」是白拿的")
	var acc: Dictionary = RUNNER._new_accumulators(state)

	var learned: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_LEARN, "target": manual, "reason": "t"},
		state, rng, items, tables, acc)
	var s1: Dictionary = learned["state"]
	assert_true(SkeletonGameState.is_build_unlocked(s1, RUNNER.BOSS_BUILD),
		"前提：这一步真的参悟成功了（否则下面两条是白绿的）")
	assert_eq(int(s1.get("current_day", 0)), day0, "参悟不推进天数")
	assert_eq(rng.snapshot_cursors(), before, "参悟不消费任何命名流")

	var switched: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_BUILD, "target": RUNNER.BOSS_BUILD, "reason": "t"},
		s1, rng, items, tables, acc)
	var s2: Dictionary = switched["state"]
	assert_eq(SkeletonGameState.current_loadout_id(s2), RUNNER.BOSS_BUILD,
		"前提：这一步真的改练成功了")
	assert_eq(int(s2.get("current_day", 0)), day0, "改练不推进天数")
	assert_eq(rng.snapshot_cursors(), before, "改练不消费任何命名流")


# =================================================================================================
# 15) EE1 —— `boss_swapper`：一个**会把 build 换回来**的玩家
# =================================================================================================
#
# **靶子第三次换，守的东西与 §13/§14 完全同型。** CC1 量出 `opportunist − naive = +0.0%`，
# 并在真换了的 30 格上量到终局死锁 **+33.3pp**（b/c = 10/0，p = 0.0020）。
# DD1 §结论⑦ 去读源码，判那 +33.3pp **不是机制造成的**：
#
# > `set_loadout` 不推进天数、不掷 RNG、无冷却、无次数上限，而世界屏的 build 选择器与 boss 按钮同屏。
# > **站在破庙 → 换 `oneshot` → 打 → 换回起手，代价 0 天 0 掷骰。**
# > CC1 量到的「换 build 让死锁 +33.3pp」**是它那条策略从不换回来造成的**。
#
# `boss_swapper` 就是那个「会换回来的玩家」。它只有在与两边各只差一处时才拆得开，故这里钉的仍然是
# **差集**（穷尽枚举同一批 ctx，逐个比 `decide` 的返回），而不是「它在某个 ctx 上返回了 X」。
#
# **另外多一条 §13/§14 没有的门**：本策略的**定义性质**是一个可穷尽判定的性质 ——
# **它绝不带着克制 build 走出破庙**。那一条不是差集，是对 `decide` 值域的约束
# （见 `test_the_swapper_never_walks_out_of_the_temple_wearing_the_counter_build`）。
# **为什么非它不可**：差集那两条门只保证「多出来的动作是 `ACT_BUILD`」，
# 它们**看不见方向** —— 一条只换进去、从不换回来的策略在两条差集门下全绿，
# 而那正是 `boss_opportunist`（本棒要与之区分的那一条）。

## 覆盖 `boss_swapper` 那一段每一条分支的**穷尽 ctx 矩阵**（3 × 2^7 = 384 份）。
## **它比 `_boss_branch_contexts()` 宽**：那一批是为 §13/§14 的两段挑的，`current_build == BOSS_BUILD`
## 只出现在两份里 —— 而本策略「换回来」那一行**只在那个值上触发**，用旧矩阵等于几乎不测它。
func _swapper_ctx_matrix() -> Array:
	var out: Array = []
	for tile in [BOSS_A, BOSS_B, FARM_A]:
		for can_fight in [false, true]:
			for hp in [120, 40]:
				for meds in [[], [{"id": "item.consumable.p", "heal": 30, "count": 2}]]:
					for scav in [false, true]:
						for unlocked in [false, true]:
							for build in [SkeletonGameState.PLAYER_LOADOUT, RUNNER.BOSS_BUILD]:
								for learn in [[], ["item.manual.leiyin_quan_pu"]]:
									out.append(_ctx({"tile": tile, "can_fight_boss": can_fight,
										"hp": hp, "hp_max": 120, "medicines": meds,
										"can_scavenge_here": scav, "boss_build_unlocked": unlocked,
										"current_build": build, "learnables": learn}))
	return out


## **本策略的定义性质，写成一条会红的断言：它绝不带着克制 build 走出破庙。**
##
## 判据形状是「`decide` 的值域约束」而不是「某个 ctx 上返回了 X」：凡 `current_build == BOSS_BUILD`，
## 允许的动作只有五种 —— 换回去 / 就地挑战 / 三条**不推进天数也不掷骰**的免费动作
## （配装、勉强起身、参悟；前两条是四条策略共用的第①②条，参悟是本策略自己的第①行）。
## **`ACT_MOVE`/`ACT_SCAVENGE`/`ACT_CONSUME` 一个都不许出现。**
##
## ⚠️ **这条比「它绝不穿着克制 build 出行」更严，而严出来的那一截是有意的**：
## 出行确实是本 harness 里除挑战外**唯一会掷出战斗的动作**，所以只禁 `ACT_MOVE` 就够保证
## 「除 boss 那一场外每一场仗都穿起手那套打」。多禁掉搜刮与服药，钉的是**「打完立刻换回来」**
## 这个**次序**（② 排在 ③⑥⑦ 前面）—— 那是作者决定，写成门才能被下一个人看见并推翻。
func test_the_swapper_never_walks_out_of_the_temple_wearing_the_counter_build() -> void:
	var offenders: Array = []
	var wearing: int = 0
	for c in _swapper_ctx_matrix():
		if String(c["current_build"]) != RUNNER.BOSS_BUILD:
			continue
		wearing += 1
		var d := RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, c)
		var act := String(d["action"])
		if act in [RUNNER.ACT_EQUIP, RUNNER.ACT_RALLY, RUNNER.ACT_LEARN, RUNNER.ACT_BOSS]:
			continue
		if act == RUNNER.ACT_BUILD and String(d["target"]) == SkeletonGameState.PLAYER_LOADOUT:
			continue
		offenders.append("%s/%s @ tile=%s hp=%d canFight=%s" % [act, String(d["target"]),
			String(c["tile"]), int(c["hp"]), str(c["can_fight_boss"])])
	assert_gt(wearing, 100, "前提：矩阵里真有大量「身上穿着克制 build」的局面")
	assert_eq(offenders, [],
		"`boss_swapper` 穿着克制 build 时只准做四件事（换回去/就地挑战/配装/起身）——"
		+ "出现出行或搜刮 = 它带着「只开一把锁的钥匙」上路了，本策略当场退化成 `boss_opportunist`：%s"
		% [offenders])
	# **前提（否则上一条是「空集 == 空集」的白绿）**：同一批 ctx 上 `boss_opportunist` **真的会**
	# 穿着克制 build 出行/搜刮 —— 这正是 CC1 那 +33.3pp 死锁的载体。
	var opp_wandered: int = 0
	for c2 in _swapper_ctx_matrix():
		if String(c2["current_build"]) != RUNNER.BOSS_BUILD:
			continue
		if String(RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, c2)["action"]) \
				in [RUNNER.ACT_MOVE, RUNNER.ACT_SCAVENGE]:
			opp_wandered += 1
	assert_gt(opp_wandered, 0,
		"前提：`boss_opportunist` 在同一批 ctx 上真的会穿着克制 build 出行/搜刮，"
		+ "否则上一条断言不区分任何东西")


## **差集之一：与 `boss_naive` 的唯一差别是它会参悟/改练。**
## 与 §14 那条逐字同形（靶子换成 `boss_swapper`）—— 这一条让「swapper − naive」有确切所指：
## **除了参悟与那两个方向的改练，它与对照是同一条线**（同一条路线、回血线、搜刮线、挑战线）。
func test_the_swapper_differs_from_the_naive_control_only_by_learning_and_switching() -> void:
	var diffs: Array = []
	var swapped: int = 0
	for c in _swapper_ctx_matrix():
		var naive := RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, c)
		var swp := RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, c)
		if String(naive["action"]) == String(swp["action"]) \
				and String(naive["target"]) == String(swp["target"]):
			continue
		if String(swp["action"]) in [RUNNER.ACT_LEARN, RUNNER.ACT_BUILD]:
			swapped += 1
			continue
		diffs.append("%s/%s vs %s/%s" % [String(naive["action"]), String(naive["target"]),
			String(swp["action"]), String(swp["target"])])
	assert_eq(diffs, [],
		"`boss_swapper` 与 `boss_naive` 的差集必须只有参悟/改练两个动作 —— "
		+ "多出任何一处，EE1 的 `swapper − naive` 就不再是「一个会换回来的玩家」的贡献：%s" % [diffs])
	assert_gt(swapped, 0, "前提：这批 ctx 里必须真有让它参悟/改练的一份")


## **差集之二：与 `boss_opportunist` 的每一处分歧里，至少有一方选的是 `ACT_BUILD`。**
##
## 两条策略只在「什么时候换、换向哪边」上不同：`opportunist` 解锁了就换、站哪都换、**换完不回来**；
## `swapper` 只在临阵那一刻换进去、打完换回来。**其余六行逐字相同**，故任何一处
## 「两边都不是 `ACT_BUILD` 却不同」的分歧都说明我不止动了那两处。
func test_the_swapper_differs_from_the_opportunist_only_on_build_actions() -> void:
	var diffs: Array = []
	var swapper_built: int = 0
	var opp_built: int = 0
	for c in _swapper_ctx_matrix():
		var opp := RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, c)
		var swp := RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, c)
		if String(opp["action"]) == String(swp["action"]) \
				and String(opp["target"]) == String(swp["target"]):
			continue
		if String(swp["action"]) == RUNNER.ACT_BUILD:
			swapper_built += 1
			continue
		if String(opp["action"]) == RUNNER.ACT_BUILD:
			opp_built += 1
			continue
		diffs.append("%s/%s vs %s/%s" % [String(opp["action"]), String(opp["target"]),
			String(swp["action"]), String(swp["target"])])
	assert_eq(diffs, [],
		"`boss_swapper` 与 `boss_opportunist` 的差集必须只落在 `ACT_BUILD` 上 —— "
		+ "多出任何一处，`swapper − opportunist` 就不再只量「什么时候换、换向哪边」：%s" % [diffs])
	assert_gt(swapper_built, 0, "前提：真有 swapper 选改练而 opportunist 不选的局面")
	assert_gt(opp_built, 0, "前提：真有 opportunist 选改练而 swapper 不选的局面（= 它站哪都换）")


## **正面一半：临阵那一刻它真的换进去，而对照直接就打。**
## 摆成「已解锁 · 还在练起手那套 · 没有待参悟的秘籍 · 站在 boss 格上血满」。
func test_the_swapper_swaps_in_at_the_moment_of_challenge() -> void:
	var c := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 120, "hp_max": 120,
		"boss_build_unlocked": true, "current_build": SkeletonGameState.PLAYER_LOADOUT,
		"learnables": []})
	var swp := RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, c)
	assert_eq(String(swp["action"]), RUNNER.ACT_BUILD, "临阵换成克制 build")
	assert_eq(String(swp["target"]), RUNNER.BOSS_BUILD)
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_NAIVE, c)["action"]), RUNNER.ACT_BOSS,
		"对照在同一份 ctx 上直接挑战 —— 两条期望不同，这条门才区分得了东西")


## **正面另一半（本棒的头号动作）：打完立刻换回起手那套。**
## 摆成「身上穿着克制 build · 站在 boss 格上但血已掉到半血以下（= 刚打完那一场）· 行囊有药」：
## **它必须先换回来，而不是先喝药** —— 这一条同时钉住了「② 排在 ③ 前面」这个作者决定。
## ⚠️ 挪动 ② 的**位置**不会改变任何一天与任何一次掷骰（`ACT_BUILD` 免费），但会改变这一条的期望值；
## 真正不许挪到的地方只有一个：⑦ 之后（那样它永不触发，本策略退化成 `boss_opportunist`），
## 而挡住那一种的是上面那条「绝不带着克制 build 走出破庙」。
func test_the_swapper_swaps_back_the_step_after_the_fight() -> void:
	var c := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 40, "hp_max": 120,
		"boss_build_unlocked": true, "current_build": RUNNER.BOSS_BUILD, "learnables": [],
		"medicines": [{"id": "item.consumable.p", "heal": 30, "count": 2}]})
	var swp := RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, c)
	assert_eq(String(swp["action"]), RUNNER.ACT_BUILD, "打完立刻换回来")
	assert_eq(String(swp["target"]), SkeletonGameState.PLAYER_LOADOUT,
		"换回的是**起手那套**（`PLAYER_LOADOUT`），不是别的哪一套")
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, c)["action"]), RUNNER.ACT_CONSUME,
		"`boss_opportunist` 在同一份 ctx 上去喝药、身上继续穿着克制 build —— "
		+ "两条期望不同，这条门才区分得了 CC1 与 EE1 那两条策略")


## **它换回去的那一套必须是无条件可选的**，否则「换回来」会被 `set_loadout` 拒绝、
## 静默变成一次白吞的 stall（读数照样出得来：一条永远换不回来的策略与 `boss_opportunist` 同形）。
## 判据去问 `SkeletonGameState.is_build_unlocked` 本人，不复述 `BUILD_UNLOCK_SKILL` 那张表。
func test_the_starting_loadout_is_always_available_to_swap_back_into() -> void:
	var fresh := SkeletonGameState.new_game(6)
	assert_true(SkeletonGameState.is_build_unlocked(fresh, SkeletonGameState.PLAYER_LOADOUT),
		"起手那套必须无条件可选，否则「换回来」这个动作在某些局面上根本执行不了")
	assert_false(SkeletonGameState.is_build_unlocked(fresh, RUNNER.BOSS_BUILD),
		"前提：克制 build 在新游戏时是锁着的（G1 那道门限），否则上一条不区分任何东西")


## **没解锁也照打（与 `boss_naive`/`boss_opportunist` 对齐的那条「不因为没换完而不打」）。**
func test_the_swapper_challenges_without_the_counter_build() -> void:
	var ungated := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 100, "hp_max": 120,
		"boss_build_unlocked": false, "current_build": SkeletonGameState.PLAYER_LOADOUT})
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, ungated)["action"]), RUNNER.ACT_BOSS,
		"没解锁也照打 —— 它与 `boss_rush` 的差别正在这里")
	assert_ne(String(RUNNER.decide("boss_rush", ungated)["action"]), RUNNER.ACT_BOSS,
		"前提：`boss_rush` 在同一份 ctx 上不打")


## **它只在临阵那一刻换进去 —— 站在别处解锁了也不换**（这是它与 `boss_opportunist` 的另一处差别，
## 也是本棒「我最该被质疑的几处」里那条读数的直接来源：它因此很少有机会真的用上那把钥匙）。
func test_the_swapper_does_not_swap_in_while_off_the_boss_tile() -> void:
	var away := _ctx({"tile": FARM_A, "can_fight_boss": false, "hp": 120, "hp_max": 120,
		"boss_build_unlocked": true, "current_build": SkeletonGameState.PLAYER_LOADOUT,
		"learnables": []})
	assert_ne(String(RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, away)["action"]), RUNNER.ACT_BUILD,
		"不在 boss 格上就不换进去 —— 换了就得穿着它赶路")
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_OPPORTUNIST, away)["action"]), RUNNER.ACT_BUILD,
		"前提：`boss_opportunist` 在同一份 ctx 上会换（它站哪都换）")
	# 血没过半、站在 boss 格上也不换 —— 那一刻它不会挑战，换进去等于穿着它去喝药/搜刮。
	var bleeding := _ctx({"tile": BOSS_A, "can_fight_boss": true, "hp": 40, "hp_max": 120,
		"boss_build_unlocked": true, "current_build": SkeletonGameState.PLAYER_LOADOUT,
		"learnables": [], "medicines": [{"id": "item.consumable.p", "heal": 30, "count": 1}]})
	assert_eq(String(RUNNER.decide(RUNNER.POLICY_BOSS_SWAPPER, bleeding)["action"]), RUNNER.ACT_CONSUME,
		"血没过半 → 先回血，不提前换 build")


func test_the_swapper_is_in_the_all_policy_list_and_parses() -> void:
	assert_true(Array(RUNNER.ALL_POLICIES).has(RUNNER.POLICY_BOSS_SWAPPER),
		"没进 `--policy all` 的清单 = 扫描里根本没有那一行")
	var parsed := RUNNER._parse_args(["--loopsim", "--policy", RUNNER.POLICY_BOSS_SWAPPER,
		"--days", "3", "--out", "res://x.json"])
	assert_eq(String(parsed["error"]), "", "`--policy boss_swapper` 必须解析得过")
	assert_eq(Array(parsed["policies"]), [RUNNER.POLICY_BOSS_SWAPPER])


## **处置发生率那两栏只数「真的改了 `player.loadout_id`」的那些**（棒书对「报无效应」那一支的硬要求：
## 报 🔴 时必须同时交出 treatment 的发生率，而「无效应」有一个廉价的伪造法 ——
## **一条从不真的执行那个动作的策略会给出一模一样的 CI 和 p**）。
##
## 三条期望值两两不同，故任意两栏读串都会红：**换进去只记 `swaps_to_counter`、
## 换回来只记 `swaps_back`、被拒绝的那一次两栏都不记**（而 `build_switches` 三次都记）。
func test_the_swap_counters_only_count_real_loadout_changes() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var rng := RUNNER.world_rng_for(SkeletonGameState.new_game(11))
	var acc: Dictionary = RUNNER._new_accumulators(SkeletonGameState.new_game(11))

	# ① 没解锁就想换进去 —— `set_loadout` fail-loud 返原状态，两栏都不许动。
	var locked := SkeletonGameState.new_game(11)
	assert_false(SkeletonGameState.is_build_unlocked(locked, RUNNER.BOSS_BUILD),
		"前提：这一份 state 上克制 build 还锁着")
	var refused: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_BUILD, "target": RUNNER.BOSS_BUILD, "reason": "t"},
		locked, rng, items, tables, acc)
	assert_push_error("尚未解锁")   # fail-loud 是 `set_loadout` 的既定行为（同 `test_game_state` 那条）
	assert_eq(SkeletonGameState.current_loadout_id(refused["state"]),
		SkeletonGameState.PLAYER_LOADOUT, "前提：这一次真的被拒了")
	assert_eq(int(acc["swaps_to_counter"]), 0, "被拒的那一次不算「换进去」")
	assert_eq(int(acc["swaps_back"]), 0, "被拒的那一次也不算「换回来」")
	assert_eq(int(acc["build_switches"]), 1,
		"但 `build_switches` 照记 —— 两栏与它口径不同，这一条把差别钉死")

	# ② 参悟之后真的换进去。
	var owned := _with_owned(SkeletonGameState.new_game(11), "item.manual.leiyin_quan_pu", 1)
	var learned: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_LEARN, "target": "item.manual.leiyin_quan_pu", "reason": "t"},
		owned, rng, items, tables, acc)
	var s1: Dictionary = learned["state"]
	assert_true(SkeletonGameState.is_build_unlocked(s1, RUNNER.BOSS_BUILD), "前提：参悟成功")
	var swapped_in: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_BUILD, "target": RUNNER.BOSS_BUILD, "reason": "t"},
		s1, rng, items, tables, acc)
	var s2: Dictionary = swapped_in["state"]
	assert_eq(SkeletonGameState.current_loadout_id(s2), RUNNER.BOSS_BUILD, "前提：真的换进去了")
	assert_eq(int(acc["swaps_to_counter"]), 1, "换进去记一次")
	assert_eq(int(acc["swaps_back"]), 0, "换进去不算换回来")

	# ③ 再换回起手那套。
	var swapped_back: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_BUILD, "target": SkeletonGameState.PLAYER_LOADOUT, "reason": "t"},
		s2, rng, items, tables, acc)
	assert_eq(SkeletonGameState.current_loadout_id(swapped_back["state"]),
		SkeletonGameState.PLAYER_LOADOUT, "前提：真的换回来了")
	assert_eq(int(acc["swaps_to_counter"]), 1, "换回来不算换进去")
	assert_eq(int(acc["swaps_back"]), 1, "换回来记一次")
	assert_eq(int(acc["build_switches"]), 3, "三次改练动作，`build_switches` 全记")


## **聚合那一层也要把两个方向分开**（扫描侧的分子直接喂配对统计，读串了整份留档就错）。
## 三份合成 run 的期望值两两不同：一条只换进去、一条换进去也换回来、一条一次都没换。
func test_the_chain_summary_keeps_the_two_swap_directions_apart() -> void:
	var runs: Array = [
		{"chain": {"swaps_to_counter": 3, "swaps_back": 0}},      # 只换进去（= `boss_opportunist` 的形状）
		{"chain": {"swaps_to_counter": 2, "swaps_back": 2}},      # 换了也换回来（= `boss_swapper`）
		{"chain": {"swaps_to_counter": 0, "swaps_back": 0}},      # 一次都没换（= `boss_naive`）
	]
	var c := RUNNER.chain_summary(runs)
	assert_eq(int(c["swaps_to_counter_total"]), 5, "总换进次数 3 + 2")
	assert_eq(int(c["swaps_back_total"]), 2, "总换回次数 0 + 2 —— 与上一栏必须是两个不同的数")
	assert_eq(int(c["runs_swapped_in"]), 2, "有两局真的换进去过")
	assert_eq(int(c["runs_swapped_back"]), 1,
		"只有一局真的换回来过 —— 这一栏与 `runs_swapped_in` 相等时，"
		+ "「只换进去不换回来」的策略与「会换回来」的策略在报告里长得一模一样")
	assert_eq(int(c["runs_swapped_in_bp"]), 6666, "2/3 = 66.66%")
	assert_eq(int(c["runs_swapped_back_bp"]), 3333, "1/3 = 33.33%")


# ---------- §16（GG1）：逐次挑战的三元组 ----------
#
# ## 为什么非加这三条数组不可
#
# `boss_attempts` / `boss_wins` 两个**标量**答不出这一问：
# > **「第一次按下去就赢的占几成」** —— 而那个数**就是「一次都不许重试」那个世界的端到端胜率**，
# > 也就是任何「给重试加代价」的改动所能达到的**下界**。
# 没有它，「重试值多少」只能靠跨臂重跑去猜；有了它，基线那一份 json 自己就把上界写在脸上。
#
# 实测（`reports/gg1_*.md`）：`boss_naive` 端到端 42/58，其中 **40 格是第一次按就赢**，
# 于是整个「重试代价」家族的效应上界是 **±2/58 = ±3.4pp**（配对 CI 半宽本身就是 ±5.4pp）。
# **那一棒据此把自己加的冷却机制整条撤了，只留下这三条仪表。**
#
# ⚠️ **它们是纯仪表，不进 state** —— 撤回那次撤掉的正是一个会改 `final_hash` 的存档键，
# 而这三条一位 `final_hash` 都不动（撤完之后四条 policy × 两窗口 × 29 格逐格复现 HEAD，见留档）。


## 三条数组等长，且下标对得上同一次挑战（`boss_attempts` 就是它们的长度）。
## **变异钉**：把 `boss_attempt_wins` 的 append 挪到 `if win` 里面（= 只给赢的那次记一行）→ 本条红；
## 把 `boss_attempt_hp` 读成战后 hp（`boss["state"]`）→ 「入场气血」那句红。
func test_gg1_every_boss_press_leaves_exactly_one_row_in_each_of_the_three_arrays() -> void:
	var items := SkeletonGameState.load_item_defs()
	var tables := SkeletonGameState.load_loot_tables()
	var state := SkeletonGameState.new_game(3)
	state["player_tile"] = SkeletonGameState.BOSS_TILE
	state["current_day"] = 5
	var rng := RUNNER.world_rng_for(state)
	var acc: Dictionary = RUNNER._new_accumulators(state)
	var hp_before: int = SkeletonGameState.player_hp(state)

	var out: Dictionary = RUNNER._execute(
		{"action": RUNNER.ACT_BOSS, "target": SkeletonGameState.BOSS_ENC, "reason": "t"},
		state, rng, items, tables, acc)
	assert_eq(int(acc["boss_attempts"]), 1, "前提：这一按真的走到了 ACT_BOSS 那一支")
	for k in ["boss_attempt_days", "boss_attempt_hp", "boss_attempt_wins"]:
		assert_eq((acc[k] as Array).size(), int(acc["boss_attempts"]),
			"`%s` 必须与 `boss_attempts` 等长 —— 三条数组是同一次挑战的三列，长度对不上就再也对不齐下标" % [k])
	assert_eq(int((acc["boss_attempt_days"] as Array)[0]), 5, "记的是**按下那一天**")
	assert_eq(int((acc["boss_attempt_hp"] as Array)[0]), hp_before,
		"记的是**入场**气血（战后那个数在 `hp_lost` 那一栏，两者混了就读不出「他是被抬到 boss 面前的」）")
	assert_eq(int((acc["boss_attempt_wins"] as Array)[0]),
		1 if int(acc["boss_wins"]) > 0 else 0, "赢没赢那一位必须与 `boss_wins` 说同一件事")
	assert_ne(String(out["note"]), "", "前提：这一按有反应")
