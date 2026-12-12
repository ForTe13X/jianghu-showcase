extends GutTest
## `--crimesim` 确定性 harness（`crime_law_lab/sim/crime_sim_runner.gd`）的**纯逻辑**单测。
##
## 与 `test_world_sim_runner.gd` 同一棒、同一套判据（那份文件头写了完整理由，此处只记差异）。这个 580 行
## 的 harness 同样在 `godot/tests/unit/` 下**一次都没出现过**。两块重心：
##
##   1. **`_results_equal`** —— 「同 seed 双跑逐位一致」这条确定性自证的**判据本身**。写坏了，harness 会把
##      「不确定」判成绿。crime 这一份比 world 那一份多两项被比对的键（`pursuit_log` / `rng_cursors`），
##      而这两项**恰恰是 state hash 抓不到的那两项**：`ClLawSim.roll_pursuit` 不改 state（只读 + 消费
##      crime 流），故追捕掷骰的非确定性**只**能从它们身上看出来（harness 头注释「确定性命脉」一段）。
##   2. **`_parse_crimes`** —— 全文件最容易静默吃掉非法输入的一段：它同时做**文法**（`crime_id@tile_id:day`）、
##      **引用存在性**（crime_id ∈ data/crimes）、**range 锚定**（day ∈ [1,days]）三件事，任一处松掉都表现为
##      「命令行写了 N 桩罪案，报告里只结算了 M 桩」，而报告本身**看不出异常**。
##
## ---------------------------------------------------------------------------------------------
## **`_` 前缀**：不改产品代码，直接静态调下划线名（理由见 `test_world_sim_runner.gd` 头注释；
## 仓内先例 `test_loop_sim.gd:542` 的 `RUNNER._owned`）。脚本 `extends SceneTree`，但 `preload`
## 只加载类、不实例化主循环，静态调用安全。
##
## **不测的部分**：`_initialize` 编排、`_run_once` / `_build_steps` / 三个 step 回调 / `_record_pursuit` /
## `_crimes_report`（**都不是 static** —— 它们读/写实例成员 `_crime_defs`、`_pursuit_log`，要调就得
## `.new()` 一个 SceneTree 子类）、`_write_text` / `_fail` / `_print_*`。同全仓 orchestrator 不测惯例，
## 由「实际跑一次」+ check_gd/check_rng/check_lab_boundary 三门覆盖。

const RUNNER := preload("res://labs/crime_law_lab/sim/crime_sim_runner.gd")


# =================================================================================================
# 1) `_results_equal` —— 确定性自证的判据本身（四项被比对的键各钉一条）
# =================================================================================================


func test_two_separately_built_identical_results_compare_equal() -> void:
	# **恒假实现（`return false`）的钉**，也是下面四条「该说不等」的对照 —— 两组同时在，
	# `_results_equal` 才既不恒真也不恒假。两个入参是分别构造的两份 dict，比的是值不是引用。
	assert_true(RUNNER._results_equal(_result(), _result()),
		"同内容的两次独立跑须判为相等（否则每一次正常的双跑都会被报成「确定性破坏」+ quit(1)）")


func test_a_lone_final_hash_difference_is_reported_as_unequal() -> void:
	# **变异钉**：删掉 `final_hash` 那一项（或整函数 `return true`）→ 本条红。
	assert_false(RUNNER._results_equal(_result(), _result({"final_hash": "bbbb2223"})),
		"终态指纹不同 = 确定性破坏，须判不等")


func test_a_lone_step_hashes_difference_is_reported_as_unequal() -> void:
	# **变异钉**：删掉 `step_hashes` 那一项 → 本条红。
	# 只改中间一步、**长度不变**，故「只比长度」的实现也红；中途分叉而终态撞回同一 hash 正是
	# 只比 final_hash 抓不到的那一类。
	var b := _result()
	(b["step_hashes"] as Array)[1] = "h1_divergent"
	assert_eq((b["step_hashes"] as Array).size(), (_result()["step_hashes"] as Array).size(),
		"前提：只改值不改长度，否则本条退化成长度比较")
	assert_false(RUNNER._results_equal(_result(), b), "逐步指纹中途分叉 = 确定性破坏，须判不等")


func test_a_lone_pursuit_log_difference_is_reported_as_unequal() -> void:
	# **本文件里最重要的一条**。**变异钉**：删掉 `pursuit_log` 那一项 → 本条红，而**其它三条全绿**。
	# **为什么它单独成立**：`roll_pursuit` 不产 delta、不改 state（seam 意向），故「两次跑触发了不同的
	# 追捕」这件事在 `final_hash` / `step_hashes` 上**逐位相同** —— fixture 刻意让那两项一模一样，
	# 只有第 3 天的 `triggered` 由 true 变 false。这是 harness 头注释「确定性命脉」那一段说的事。
	var b := _result()
	var entry: Dictionary = (b["pursuit_log"] as Array)[2]
	entry["triggered"] = false
	entry["intent"] = {}
	assert_eq(String(b["final_hash"]), String(_result()["final_hash"]),
		"前提：终态指纹相同（否则本条会被 final_hash 那一项顺手判掉，证明不了 pursuit_log 的必要性）")
	assert_eq(b["step_hashes"], _result()["step_hashes"], "前提：逐步指纹也相同")
	assert_false(RUNNER._results_equal(_result(), b),
		"追捕结果不同 = 确定性破坏，须判不等（它不写 state，两个 hash 都抓不到它）")


func test_a_lone_rng_cursor_difference_is_reported_as_unequal() -> void:
	# **变异钉**：删掉 `rng_cursors` 那一项 → 本条红，其它三条全绿。
	# **它抓的是第四种分叉**：两次跑**掷骰次数不同**但结果恰好一样 —— state 不动、pursuit_log 也一样，
	# 只有游标漂了。那意味着后续所有 crime 流消费全部错位（同 RngService cursor 是盘上格式那条 T0 发现）。
	var b := _result()
	(b["rng_cursors"] as Dictionary)["crime"] = 99
	assert_eq(b["pursuit_log"], _result()["pursuit_log"], "前提：追捕日志相同，故只有游标这一项在动")
	assert_false(RUNNER._results_equal(_result(), b),
		"crime 流游标不同 = 确定性破坏，须判不等（掷骰次数漂了，后续消费全部错位）")


func test_a_difference_buried_inside_a_pursuit_intent_is_reported_as_unequal() -> void:
	# **变异钉**：把 pursuit_log 的比对换成任何**浅**比较（比条数 / 只比 `triggered` 标志）→ 本条红。
	# 差异埋在 `pursuit_log[2].intent.roll` 里：天数、条数、triggered 全同，只有掷出来的点数不同。
	var b := _result()
	var intent: Dictionary = ((b["pursuit_log"] as Array)[2] as Dictionary)["intent"]
	intent["roll"] = 4321
	assert_eq((b["pursuit_log"] as Array).size(), (_result()["pursuit_log"] as Array).size(),
		"前提：条数不变，否则本条退化成条数比较")
	assert_false(RUNNER._results_equal(_result(), b),
		"掷出的点数不同 = 确定性破坏，须判不等（差异在第三层，浅比较看不见）")


# =================================================================================================
# 2) `_parse_crimes` —— 文法 + 引用存在性 + day 锚定（最容易静默吃掉输入的一段）
# =================================================================================================


func test_no_crimes_means_an_empty_schedule_not_an_error() -> void:
	# `--crimes` 可省（CONTRACT：「空/省略合法=无罪案」，纯看衰减）。
	# **变异钉**：把 `if raw.is_empty(): return {...}` 改成 return null → 不带 `--crimes` 的每一次
	# `--crimesim` 都 quit(2)。
	var parsed: Variant = RUNNER._parse_crimes("", _defs(), 30)
	assert_not_null(parsed, "空 --crimes 是合法输入（无罪案），不是解析失败")
	assert_eq((parsed as Dictionary)["events"], [], "无罪案 = 空事件表")
	assert_eq(String((parsed as Dictionary)["first_input_tile"]), "", "无罪案 = 没有「第一桩罪案的 tile」")


func test_parses_one_crime_into_a_typed_event() -> void:
	var parsed: Variant = RUNNER._parse_crimes("crime.theft@tile.qinghe.town:3", _defs(), 30)
	assert_not_null(parsed, "合法罪案项须解析得出来")
	var events: Array = (parsed as Dictionary)["events"]
	assert_eq(events.size(), 1)
	var e: ClCrimeEvent = events[0]
	assert_eq(e.crime_id, "crime.theft")
	assert_eq(e.tile_id, "tile.qinghe.town")
	assert_eq(e.day, 3)
	assert_eq(e.instance_id, "crime#000001", "首桩的 instance_id 是零填充 6 位的 crime#000001")


func test_instance_ids_follow_input_order_while_events_are_sorted_by_day() -> void:
	# **本节的主钉，一条用例同时钉四件事**（CONTRACT §CLI：「instance_id 按**输入序**生成 crime#000001..，
	# 事件按 day 稳定排序·同 day 保输入序」）：
	#   ① 事件按 day 升序重排（输入是 5,2,5）；
	#   ② instance_id 在**重排之前**按输入序发放 —— 故排好序之后 id 序列是 2,1,3 而**不是** 1,2,3；
	#   ③ 同一天内保输入序（murder 在 assault 前，因为它先被写下）；
	#   ④ `first_input_tile` 取**第一个输入 token** 的 tile，而不是排序后第一桩的 tile。
	# **变异钉**：把 `sort_custom` 挪到 instance_id 生成之前 → ① 绿而 ② 红；把排序次键换掉
	# （只按 instance_id 排）→ ① 红；把 `first_tile` 改成排序后取 `events[0].tile_id`、或去掉
	# `is_empty()` 守卫（于是取到**最后**一个输入 token）→ ④ 红。
	# **三个 tile 刻意两两不同**：输入首桩 town / 排序后首桩 bamboo_road / 输入末桩 ruined_temple ——
	# 少一个区分度，④ 就漏掉一种改法（实测：三桩里前后两桩同为 town 时，「取末桩」那个变异全绿）。
	var parsed: Variant = RUNNER._parse_crimes(
		"crime.murder@tile.qinghe.town:5,crime.theft@tile.qinghe.bamboo_road:2"
		+ ",crime.assault@tile.qinghe.ruined_temple:5",
		_defs(), 10)
	assert_not_null(parsed, "前提：三桩都合法")
	var events: Array = (parsed as Dictionary)["events"]
	assert_eq(_field(events, "day"), [2, 5, 5], "① 事件按 day 升序")
	assert_eq(_field(events, "instance_id"), ["crime#000002", "crime#000001", "crime#000003"],
		"② instance_id 按**输入**序发放（排序后不是 1,2,3 —— 是 2,1,3）")
	assert_eq(_field(events, "crime_id"), ["crime.theft", "crime.murder", "crime.assault"],
		"③ 同 day 内保输入序（murder 先写下，故排在 assault 前）")
	assert_eq(String((parsed as Dictionary)["first_input_tile"]), "tile.qinghe.town",
		"④ first_input_tile = 第一个**输入** token 的 tile（排序后首桩是 bamboo_road，故两者分得开）")


func test_rejects_a_token_without_an_at_sign() -> void:
	assert_null(RUNNER._parse_crimes("crime.theft", _defs(), 30), "缺 `@` 须拒")
	assert_push_error("crime.theft")   # 报错须点名是哪一项（批量跑时唯一能定位的信息）


func test_rejects_a_token_whose_tile_day_half_is_malformed() -> void:
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town", _defs(), 30), "缺 `:day` 须拒")
	assert_push_error("段畸形")
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:1:2", _defs(), 30), "多一个冒号须拒")
	assert_push_error("段畸形")


func test_rejects_an_empty_segment() -> void:
	assert_null(RUNNER._parse_crimes("@tile.qinghe.town:1", _defs(), 30), "空 crime_id 须拒")
	assert_push_error("非法罪案项")
	assert_null(RUNNER._parse_crimes("crime.theft@:1", _defs(), 30), "空 tile_id 须拒")
	assert_push_error("段畸形")   # 空 tile 段落在 `tile_id:day` 那一半的校验里，不是 `@` 那一半
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:", _defs(), 30), "空 day 须拒")
	assert_push_error("段畸形")


func test_rejects_a_non_integer_day() -> void:
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:soon", _defs(), 30), "day 非整数须拒")
	assert_push_error("非整数")


func test_rejects_a_trailing_comma() -> void:
	# **静默吃掉输入那一族**：末尾多一个逗号若被当成「空项跳过」，命令行写了两桩、实际结算一桩，
	# 而报告的罪案表**看着完全正常**（它印的是解析出来的那些）。
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:1,", _defs(), 30), "末尾空项须拒")
	assert_push_error("非法罪案项")


func test_rejects_a_crime_id_that_is_not_in_the_catalog() -> void:
	# **引用存在性**（格式在 loader、存在性在此）。放过它的代价：`ClCrimeLedger.commit` 在第 N 天
	# fail-loud → `_run_once` 返 null → 整条 harness quit(1)，而报错指向结算层不是命令行。
	assert_null(RUNNER._parse_crimes("crime.tax_evasion@tile.qinghe.town:1", _defs(), 30),
		"目录里没有的 crime_id 须拒")
	assert_push_error("crime.tax_evasion")


func test_rejects_ids_that_break_the_category_grammar() -> void:
	# `ClCrimeEvent.from_dict` 的格式门（`crime.*` / `tile.*`）经本函数**冒泡到命令行**。
	# 两次 push_error：loader 自己那条 + 本函数「构造失败」那条，都要消费掉。
	assert_null(RUNNER._parse_crimes("theft@tile.qinghe.town:1", _defs(), 30), "crime_id 不带 crime. 前缀须拒")
	assert_push_error("'crime_id' 必须是 crime.* 类别")
	assert_push_error("构造失败")
	assert_null(RUNNER._parse_crimes("crime.theft@qinghe_town:1", _defs(), 30), "tile_id 不带 tile. 前缀须拒")
	assert_push_error("'tile_id' 必须是 tile.* 类别")
	assert_push_error("构造失败")


func test_rejects_a_day_outside_the_simulated_span() -> void:
	# **day 锚定 [1,days] 是「静默丢案」的唯一闸**（函数注释）：day 0 没有 advance 步承载
	# （current_day 从 0 起、advance 从 1 起），day > days 永远等不到它那一步的 commit ——
	# **两者都不会报错、不会崩，只是那桩罪案从没发生过**，而报告的罪案表照样列着它。
	# **变异钉**：去掉 `if day < 1 or day > days` → 两条都红。
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:0", _defs(), 30), "day 0 须拒")
	assert_push_error("越界")
	assert_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:31", _defs(), 30), "day > --days 须拒")
	assert_push_error("越界")


func test_accepts_both_ends_of_the_simulated_span() -> void:
	# 反面（防「一律收紧」的过修）：边界的两天是**合法**的 —— 第 1 天与第 days 天都有 advance 步承载。
	assert_not_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:1", _defs(), 30), "第 1 天合法")
	assert_not_null(RUNNER._parse_crimes("crime.theft@tile.qinghe.town:30", _defs(), 30), "第 days 天合法")


# =================================================================================================
# 3) `_build_initial_state` —— 合成的极简 canonical 初始 state
# =================================================================================================
#
# 期望值来自**下游消费者**（`ClCrimeLedger.commit` / `StateHash.of`）的契约，不是抄它自己那几行。


func test_the_initial_state_carries_every_tile_a_crime_lands_on() -> void:
	# **变异钉**：删掉 `for ev in events` 那一段（只播 player_tile）→ `commit` 的 `_locate_tile`
	# fail-loud → 本条红。**罪案 tile 刻意 ≠ player_tile**，否则这条不区分任何东西。
	# 放过它的代价：harness 在第一桩罪案上就 quit(1)。
	var events: Array = _events("crime.theft@tile.qinghe.bamboo_road:3")
	var state := RUNNER._build_initial_state(events, "tile.qinghe.town")
	var tiles: Dictionary = (state["world"] as Dictionary)["tiles"]
	assert_true(tiles.has("tile.qinghe.town"), "player_tile 须在（roll_pursuit 读它的 law_heat）")
	assert_true(tiles.has("tile.qinghe.bamboo_road"), "罪案发生地须在（commit 要写它的 law_heat）")

	# 直调下游：把 current_day 推到罪案那天（`_advance_step` 在真跑里做的事），commit 须结算得出来。
	state["current_day"] = 3
	assert_not_null(ClCrimeLedger.commit(state, events[0], _defs()),
		"这份合成 state 必须是 CrimeLedger 真能结算的输入（缺 tile / 缺 wanted 都会让它返 null）")


func test_every_synthesized_tile_starts_at_zero_law_heat() -> void:
	# md 报告的表头写死「各 tile 初值 0 → 终值」—— 起点不是 0 时那一行就是假话。
	# 且 law_heat 必须是**纯 int**（合成 state 不走 JSON，正是为了避开 int-as-float，见 harness 头注释）。
	var state := RUNNER._build_initial_state(_events("crime.theft@tile.qinghe.bamboo_road:3"), "tile.qinghe.town")
	for tid in ((state["world"] as Dictionary)["tiles"] as Dictionary):
		var tile: Dictionary = ((state["world"] as Dictionary)["tiles"] as Dictionary)[tid]
		assert_eq(tile["law_heat"], 0, "'%s' 的 law_heat 起点须是整数 0" % [tid])


func test_the_initial_state_starts_clean_on_day_zero() -> void:
	# **变异钉**：把 `wanted` 那一项删掉 → `commit` 的「state.wanted 缺失」fail-loud；
	# 换成手搓 `{}` → `ClWantedState.is_valid` 拒。期望值取 `ClWantedState.new_empty()`
	# （**独立于本函数**的空档案权威），不是抄字面量。
	var state := RUNNER._build_initial_state([], "tile.qinghe.town")
	assert_eq(state["current_day"], 0, "初始天必须是整数 0")
	assert_eq(String(state["player_tile"]), "tile.qinghe.town")
	assert_eq(state["wanted"], ClWantedState.new_empty(), "开局须是一份干净的空通缉档案")
	assert_true(ClWantedState.is_valid(state["wanted"]), "且须过 ClWantedState 的 strict shape gate")


func test_the_initial_state_hashes_canonically() -> void:
	# `initial_hash`/`final_hash`/`step_hashes` 是这个 harness 的全部产出，而 `StateHash.of` 的失败
	# 是一个**空串**、不是崩溃 —— 报告里会出现一行 `final_hash: ` 然后没了。
	var hash_str := StateHash.of(RUNNER._build_initial_state(
		_events("crime.theft@tile.qinghe.town:1"), "tile.qinghe.town"))
	assert_ne(hash_str, "", "初始 state 必须是 canonical 的（StateHash 用空串表示失败）")
	assert_eq(hash_str.length(), 64, "SHA-256 十六进制 = 64 字符")


# =================================================================================================
# 4) `_load_crime_defs`
# =================================================================================================


func test_loads_every_crime_json_in_the_data_dir() -> void:
	# **变异钉**：循环里 `break` / 收窄 `.json` 判定 / 漏一次赋值 → 本条红。计数是测试**自己数出来的**。
	# 「少加载一种罪行」在运行时表现为「那种罪案的 crime_id 不在目录」——报错指向命令行拼错，
	# 而实际是内容没被读进来。
	var dir := DirAccess.open(RUNNER.CRIMES_DIR)
	assert_not_null(dir, "前提：crime 目录打得开")
	var want := 0
	for f in dir.get_files():
		if String(f).ends_with(".json"):
			want += 1
	assert_gt(want, 0, "前提：目录里真有罪行 def（否则下面那条恒真）")
	var defs: Variant = RUNNER._load_crime_defs()
	assert_not_null(defs, "seed 内容须加载成功")
	assert_eq((defs as Dictionary).size(), want, "data/crimes/ 下每一个 .json 都要被加载")


func test_the_catalog_is_keyed_by_the_def_id() -> void:
	# **变异钉**：把 `defs[def.id] = def` 换成按文件名做键 → 本条红。
	# 后果是 `_parse_crimes` 的存在性检查（`crime_defs.has(crime_id)`）恒假 —— 每一桩合法罪案都被拒。
	var defs: Dictionary = RUNNER._load_crime_defs()
	for key in defs:
		var def: ClCrimeDef = defs[key]
		assert_eq(String(key), def.id, "键必须是 def 自己的 id（_parse_crimes 与 commit 都按 crime_id 查表）")
		assert_true(ClIdFormat.is_in_category(def.id, "crime"), "'%s' 须是 crime.* 内容 ID" % [def.id])


# =================================================================================================
# 5) `_parse_args`
# =================================================================================================


func test_parses_a_full_command_line() -> void:
	var a: Dictionary = RUNNER._parse_args(["--crimesim", "--seed", "7", "--days", "12",
		"--crimes", "crime.theft@tile.qinghe.town:3", "--player-tile", "tile.qinghe.bamboo_road",
		"--out", "C:/x/a.json"])
	assert_eq(String(a["error"]), "", "不该有错")
	assert_true(bool(a["crimesim"]))
	assert_eq(int(a["seed"]), 7)
	assert_eq(int(a["days"]), 12)
	assert_eq(String(a["crimes"]), "crime.theft@tile.qinghe.town:3", "--crimes 原样透传给 _parse_crimes")
	assert_eq(String(a["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(String(a["out"]), "C:/x/a.json")


func test_seed_and_days_fall_back_to_the_declared_defaults() -> void:
	# 只钉「缺省时走那两个常量」这条接线，不钉常量的值（值可调，钉死它会让调参的人一提交就红）。
	var a: Dictionary = RUNNER._parse_args(["--crimesim", "--out", "a.json"])
	assert_eq(String(a["error"]), "")
	assert_eq(int(a["seed"]), RUNNER.DEFAULT_SEED)
	assert_eq(int(a["days"]), RUNNER.DEFAULT_DAYS)
	assert_eq(String(a["crimes"]), "", "不给 --crimes = 无罪案")
	assert_eq(String(a["player_tile"]), "", "不给 --player-tile = 留空，由 _initialize 回落到首桩罪案的 tile")


func test_rejects_a_missing_mode_flag() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--out", "a.json"])["error"]), "--crimesim")


func test_rejects_a_missing_out_path() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--crimesim"])["error"]), "--out")


func test_rejects_a_non_positive_day_count() -> void:
	# **`--days 0` 必须是错而不是「回落默认 30」**：末尾那句 `if days < 1: days = DEFAULT_DAYS` 若先于
	# 校验生效，`--days 0` 会静静地跑满 30 天并产出一份与请求无关的报告。
	# 且 `--days` 同时是 `_parse_crimes` 的 day 上界 —— 它错了，罪案的 range 门也跟着错。
	assert_string_contains(String(RUNNER._parse_args(["--crimesim", "--out", "a.json", "--days", "0"])["error"]), "--days")
	assert_string_contains(String(RUNNER._parse_args(["--crimesim", "--out", "a.json", "--days", "-3"])["error"]), "--days")
	assert_string_contains(String(RUNNER._parse_args(["--crimesim", "--out", "a.json", "--days", "abc"])["error"]), "--days")


func test_rejects_a_non_integer_seed() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--crimesim", "--out", "a.json", "--seed", "x1"])["error"]), "--seed")


func test_rejects_an_unknown_argument() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--crimesim", "--out", "a.json", "--turbo"])["error"]), "未知参数")


func test_rejects_a_flag_with_no_value() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--crimesim", "--out", "a.json", "--crimes"])["error"]), "缺参数值")


func test_help_short_circuits_the_required_arguments() -> void:
	var a: Dictionary = RUNNER._parse_args(["--help"])
	assert_eq(String(a["error"]), "", "--help 不该被必填项挡住")
	assert_true(bool(a["help"]))


# =================================================================================================
# 6) `_md_path` —— 兄弟 md 的落点（与 world 那一份是两份独立拷贝，会各自漂）
# =================================================================================================


func test_md_path_replaces_the_json_extension() -> void:
	assert_eq(RUNNER._md_path("C:/x/a.json"), "C:/x/a.md")


func test_md_path_is_case_insensitive_about_the_extension() -> void:
	assert_eq(RUNNER._md_path("C:/x/a.JSON"), "C:/x/a.md")


func test_md_path_appends_when_there_is_no_json_extension() -> void:
	assert_eq(RUNNER._md_path("C:/x/report"), "C:/x/report.md")


# =================================================================================================
# 7) `_render_markdown` —— 留档报告（TIER_PURSUIT_BASE 调参时人读的那一份）
# =================================================================================================


func test_the_determinism_verdict_follows_the_flag() -> void:
	# **变异钉**：三元的两支对调、或写死 "是" → 本条红。两侧都断言，故「恒是」「恒否」都活不下来。
	var yes := RUNNER._render_markdown(_out_doc(), _initial_state())
	var no := RUNNER._render_markdown(_out_doc({"determinism": {"rerun_identical": false}}), _initial_state())
	assert_string_contains(yes, "逐位一致：是", "一致时报告须说「是」")
	assert_false(yes.contains("逐位一致：否"), "一致时报告不该同时出现「否」")
	assert_string_contains(no, "逐位一致：否", "**不一致时报告必须说「否」** —— 写死成「是」就是 harness 在说谎")
	assert_false(no.contains("逐位一致：是"), "不一致时报告不该出现「是」")


func test_the_pursuit_tally_separates_checked_rolled_and_triggered() -> void:
	# **本节的主钉**（harness 里那条 codex 评审留下的纪律：报告**不得**把「每天检查」说成「每天掷骰」——
	# chance≤0 的天在触 rng 前就返回了、不消费 crime 流）。fixture 的三个数**两两不同**（4 检查 / 3 掷骰 /
	# 1 触发），故任意两处取值对调、或用 `pursuit_log.size()` 顶替 `rolled_count`，本条都红。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "共 4 天检查、其中 3 天 chance>0 实际掷骰（消费 crime 流）、1 天触发。",
		"三个计数各有各的含义，不可互相顶替（掷骰次数 ≤ 检查天数，且与 crime 流游标一致）")


func test_only_triggered_days_get_a_row() -> void:
	# **变异钉**：把 `if bool(ed["triggered"])` 换成 `ed["rolled"]`（或去掉过滤）→ 表里会多出没触发的天，
	# 而每一行的 `triggered` 列都写死印「是」→ 读报告的人看到 3 天追捕，实际只有 1 天。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_eq(md.count(" | 是 | "), 1, "追捕表只列真触发的那些天（fixture 里 4 天检查、3 天掷骰、只有 1 天触发）")


func test_a_triggered_row_carries_the_whole_intent() -> void:
	# 整行字面量比对，钉住列序：day / triggered / tier / law_heat / chance / roll / enc_id。
	# **四个数刻意两两不同**（3 / 5000 / 3000 / 1234），故任意两列对调都红 —— 而 chance 与 roll 对调
	# 恰恰是调参时最会被误读的一对（「掷了 3000 点、门限 1234」与事实相反）。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "| 3 | 是 | notorious | 5000 | 3000 | 1234 | enc.qinghe.six_doors_pursuit |",
		"追捕行须完整带上当天的档位/热度/门限/点数/遭遇")


func test_the_crime_stream_cursor_line_distinguishes_rolled_from_never_instantiated() -> void:
	# 两支都要钉。**变异钉**：把 `if cursors.has("crime")` 反过来、或在没掷骰时印 `0` →
	# 「本次一次都没掷」与「掷了、游标落在 0」被混为一谈，而这两件事在调 `TIER_PURSUIT_BASE` 时
	# 是完全相反的信号（前者说明 gate 没过，后者说明 gate 过了但没触发）。
	var rolled := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(rolled, "crime 流游标（掷了追捕骰）: -778899", "掷过骰 → 印出真实游标值")
	var never := RUNNER._render_markdown(_out_doc({"rng_cursors": {}}), _initial_state())
	assert_string_contains(never, "未实例化", "一次都没掷 → 须明说游标未实例化，而不是印一个 0")
	assert_false(never.contains("crime 流游标（掷了追捕骰）"), "没掷骰时不该宣称掷了")


func test_the_law_heat_row_shows_the_real_before_and_after() -> void:
	# **变异钉**：`lh1` 改成读 `it`（初值）→ 那一行变成 "0 → 0"，报告从此永远宣称「热度没动过」，
	# 而抬 law_heat 正是本 lab 的两根轴之一。两格刻意一动一不动，故「打印两遍终值」也活不下来。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "| tile.qinghe.town | 0 → 2900 |", "作案那格的热度须显示真实终值")
	assert_string_contains(md, "| tile.qinghe.bamboo_road | 0 → 0 |", "没作过案的那格须仍是 0")


func test_the_wanted_summary_reads_the_final_state() -> void:
	# 四个数两两不同（points 40 / bounty 260 / last_crime_day 7 / 台账 2 桩），故任意两处对调都红。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "wanted_points: 40")
	assert_string_contains(md, "wanted_tier: notorious")
	assert_string_contains(md, "bounty: 260")
	assert_string_contains(md, "last_crime_day: 7")
	assert_string_contains(md, "crimes 台账（2 桩）", "台账条数须是真数出来的")
	assert_string_contains(md, "faction.six_doors:40", "记仇势力那一行须列出势力与热度")


func test_the_crime_table_lists_what_was_scheduled() -> void:
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "| crime#000001 | crime.theft | tile.qinghe.town | 3 | 10 |",
		"罪案行须带 instance_id/crime_id/tile/day/查 def 得到的 wanted_delta")


func test_an_empty_crime_list_says_so_instead_of_printing_an_empty_table() -> void:
	var md := RUNNER._render_markdown(_out_doc({"crimes": []}), _initial_state())
	assert_string_contains(md, "未指定 --crimes")
	assert_false(md.contains("| instance_id |"), "无罪案时不该印出空表头")


# =================================================================================================
# 测试助手
# =================================================================================================


## 真实罪行目录（不 mock —— `_parse_crimes` 的存在性检查要查的就是它）。
static func _defs() -> Dictionary:
	return RUNNER._load_crime_defs()


## 一行 `--crimes` 文法解析出来的事件表（解析失败会让调用方的断言自己红）。
static func _events(raw: String) -> Array:
	var parsed: Variant = RUNNER._parse_crimes(raw, _defs(), 30)
	if parsed == null:
		return []
	return (parsed as Dictionary)["events"]


## 事件表的某个字段列（`[ev.day]` 之类），供逐列比对。
static func _field(events: Array, key: String) -> Array:
	var out: Array = []
	for e in events:
		out.append((e as ClCrimeEvent).get(key))
	return out


## 一份「跑一次」的结果（形状 = `_run_once` 的返回）。**每次调用新建一份**。`overrides` 覆盖顶层键。
static func _result(overrides: Dictionary = {}) -> Dictionary:
	var base: Dictionary = {
		"initial_hash": "aaaa1111",
		"final_hash": "bbbb2222",
		"step_hashes": ["h0", "h1", "h2"],
		"final_state": {"current_day": 3},
		"rng_cursors": {"crime": -778899},
		"pursuit_log": [
			{"day": 1, "rolled": false, "triggered": false, "intent": {}},
			{"day": 2, "rolled": true, "triggered": false, "intent": {}},
			{"day": 3, "rolled": true, "triggered": true, "intent": {
				"wanted_tier": "notorious", "law_heat": 5000, "chance": 3000, "roll": 1234,
				"enc_id": "enc.qinghe.six_doors_pursuit",
			}},
		],
	}
	for k in overrides:
		base[k] = overrides[k]
	return base


## `_render_markdown` 的第一个入参（形状 = `_initialize` 里拼的 out_doc）。
## 各处数字刻意两两不同，故任意两处取值对调都分得出来。
static func _out_doc(overrides: Dictionary = {}) -> Dictionary:
	var base: Dictionary = {
		"schema_version": 1,
		"world_seed": 7,
		"days": 12,
		"player_tile": "tile.qinghe.town",
		"crimes": [
			{"instance_id": "crime#000001", "crime_id": "crime.theft",
			"tile_id": "tile.qinghe.town", "day": 3, "wanted_delta": 10},
			{"instance_id": "crime#000002", "crime_id": "crime.robbery",
			"tile_id": "tile.qinghe.town", "day": 7, "wanted_delta": 30},
		],
		"initial_hash": "aaaa1111",
		"final_hash": "bbbb2222",
		"step_hashes": ["h0", "h1"],
		"final_state": {
			"current_day": 30,
			"player_tile": "tile.qinghe.town",
			"wanted": {
				"wanted_points": 40,
				"wanted_tier": "notorious",
				"bounty": 260,
				"heat_by_faction": {"faction.six_doors": 40},
				"crimes": ["crime#000001", "crime#000002"],
				"last_crime_day": 7,
			},
			"world": {"tiles": {
				"tile.qinghe.town": {"law_heat": 2900},
				"tile.qinghe.bamboo_road": {"law_heat": 0},
			}},
		},
		"rng_cursors": {"crime": -778899},
		# 4 天检查 / 3 天掷骰 / 1 天触发 —— 三个数两两不同，故互换会被抓到。
		"pursuit_log": [
			{"day": 1, "rolled": false, "triggered": false, "intent": {}},
			{"day": 2, "rolled": true, "triggered": false, "intent": {}},
			{"day": 3, "rolled": true, "triggered": true, "intent": {
				"wanted_tier": "notorious", "law_heat": 5000, "chance": 3000, "roll": 1234,
				"enc_id": "enc.qinghe.six_doors_pursuit",
			}},
			{"day": 4, "rolled": true, "triggered": false, "intent": {}},
		],
		"determinism": {"rerun_identical": true},
		"engine": "4.6.2.stable",
		"generated_at": "2026-07-26T00:00:00",
		"elapsed_ms": 42,
	}
	for k in overrides:
		base[k] = overrides[k]
	return base


## `_render_markdown` 的第二个入参：初值那一侧（两格 law_heat 都是 0，同真跑里合成的初始 state）。
static func _initial_state() -> Dictionary:
	return {
		"current_day": 0,
		"player_tile": "tile.qinghe.town",
		"wanted": ClWantedState.new_empty(),
		"world": {"tiles": {
			"tile.qinghe.town": {"law_heat": 0},
			"tile.qinghe.bamboo_road": {"law_heat": 0},
		}},
	}
