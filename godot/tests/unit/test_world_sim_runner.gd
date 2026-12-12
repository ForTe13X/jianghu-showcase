extends GutTest
## `--worldsim` 确定性 harness（`world_tile_lab/sim/world_sim_runner.gd`）的**纯逻辑**单测。
##
## **为什么这个文件在 2026-07-26 之前不存在，而它本该最早存在**：这个 374 行的 harness 在
## `godot/tests/unit/` 下**一次都没出现过**（`reports/d23_weak_assertion_audit.md` #14 的附带事实）。
## 而它里面有一个函数是全仓最不该无人看守的那一类 —— `_results_equal`：
##
## > **它就是「同 seed 双跑逐位一致」这条确定性自证的判据本身。写坏了，harness 会把「不确定」判成绿。**
##
## 判据自己没有判据，与本会反复找到的形状同源（门看起来在守，但它自己没人守）。故本文件第一段就是它。
##
## ---------------------------------------------------------------------------------------------
## **静态调用与 `_` 前缀（本棒开头先定的事）**：本文件**不改产品代码**，直接 `RUNNER._results_equal(...)`
## 调下划线开头的 `static func`。GDScript 的 `_` 是纯约定、无访问控制，仓内已有先例
## （`test_loop_sim.gd:542` 的 `RUNNER._owned(state)`）。**不提成公共名的理由**：这些函数的唯一调用方是
## 本文件与 `_initialize()` 自己 —— 提成公共名等于**为了测试而凭空造出一层公共契约面**，还得写进
## `world_tile_lab/CONTRACT.md` 长期维护；而两个 CONTRACT 都已明确记载本 harness「非内容契约、非 sim core」。
## `shot_runner.parse_args` 那条先例的分工是「纯逻辑公开、SceneTree 胶水不公开」，那里的公开面**有工具
## 使用者**（截图配方）；本 harness 的这些函数没有第二个消费者。
## 脚本 `extends SceneTree`，但 `preload` 只加载类、不实例化主循环，静态调用安全（同 `test_shot_runner`）。
##
## **不测的部分**（边界写在这里）：`_initialize` 的编排、`_run_once` / `_day_tick_step`（**非** static，
## 要调就得 `.new()` 一个 SceneTree 子类）、`_write_text` / `_fail` / `_print_*`（写盘与 stdout 胶水）。
## 同 `sim_runner` / `shot_runner` / `loop_sim_runner` 的 orchestrator 不测惯例 —— 由「实际跑一次」
## + check_gd/check_rng/check_lab_boundary 三门覆盖。
##
## ---------------------------------------------------------------------------------------------
## **断言强度自查**（本会刚做完全仓「断言被失败值满足」审计，给从没测过的代码补测试是最容易批量制造
## 这种断言的场合 —— 因为人会倾向于把**当前行为**抄成期望）。本文件逐条应用两条判据：
##   - **把被测代码整段删掉，这条期望还能不能写出来？** 写不出来就是自证。故 `_results_equal` 的期望来自
##     `world_tile_lab/CONTRACT.md`「比对 `final_hash`/`step_hashes`/`route_logs` 逐位一致」这句**独立
##     写下的**规格，`_parse_routes`/`_parse_args` 的期望来自 CLAUDE.md 命令速查里的文法，
##     `_build_initial_state` 的期望来自**下游消费者**（`WorldTick.day_tick` / `StateHash.of`）的契约。
##   - **恒真陷阱**：只测「相同输入 → 相等」时，一个 `return true` 的实现照样全绿。故 `_results_equal`
##     那一组的重心是**「它该说不等的时候真的说了不等」**，且每条只动**一个**被比对的键 ——
##     这样三项比对里删掉任何一项都恰好有一条红。

const RUNNER := preload("res://labs/world_tile_lab/sim/world_sim_runner.gd")


# =================================================================================================
# 1) `_results_equal` —— 确定性自证的判据本身
# =================================================================================================
#
# 形状 = `_run_once` 的返回值。`world_tile_lab/CONTRACT.md` §`--worldsim` 规定被比对的是
# **final_hash / step_hashes / route_logs** 三项；下面三条「只差一个键」的用例逐项把它们钉死。


func test_two_separately_built_identical_results_compare_equal() -> void:
	# **恒假实现（`return false`）的钉**。它是下面「该说不等」那一组的对照 —— 两组同时在，
	# `_results_equal` 才既不恒真也不恒假。
	# 两个入参是**分别构造**的两份 dict（不是同一个对象），故这里比的是值不是引用。
	assert_true(RUNNER._results_equal(_result(), _result()),
		"同内容的两次独立跑须判为相等（否则每一次正常的双跑都会被报成「确定性破坏」+ quit(1)）")


func test_a_lone_final_hash_difference_is_reported_as_unequal() -> void:
	# **变异钉**：删掉 `a["final_hash"] == b["final_hash"]` 那一项（或整函数 `return true`）→ 本条红。
	# 这是最粗的一档「两次跑跑出了不同的世界」——终态指纹都不一样了。
	assert_false(RUNNER._results_equal(_result(), _result({"final_hash": "bbbb2223"})),
		"终态指纹不同 = 确定性破坏，须判不等")


func test_a_lone_step_hashes_difference_is_reported_as_unequal() -> void:
	# **变异钉**：删掉 `step_hashes` 那一项 → 本条红。
	# **刻意只改中间一步、长度不变**：这样「只比数组长度」的实现（`a.size() == b.size()`）也会红 ——
	# 中途分叉但终态撞回同一个 hash 的世界，正是只比 final_hash 抓不到的那一类。
	var b := _result()
	(b["step_hashes"] as Array)[1] = "h1_divergent"
	assert_eq((b["step_hashes"] as Array).size(), (_result()["step_hashes"] as Array).size(),
		"前提：只改值不改长度，否则本条退化成长度比较")
	assert_false(RUNNER._results_equal(_result(), b),
		"逐步指纹在中途分叉 = 确定性破坏，须判不等（终态可能撞回同一个 hash）")


func test_a_lone_route_logs_difference_is_reported_as_unequal() -> void:
	# **变异钉**：删掉 `route_logs` 那一项 → 本条红。
	# route_logs 是**出行段**（消费 world 流）的产物；它分叉而 state hash 不分叉是完全可能的 ——
	# `--routes` 跑在 `ReplayHarness` 之前，出行本身不写 state（只推游标 + 记 events）。
	var b := _result()
	((b["route_logs"] as Array)[0] as Dictionary)["days_elapsed"] = 3
	assert_false(RUNNER._results_equal(_result(), b),
		"出行段读数不同 = 确定性破坏，须判不等（出行不写 state，final_hash 抓不到它）")


func test_a_difference_buried_inside_a_route_event_is_reported_as_unequal() -> void:
	# **变异钉**：把 route_logs 的比对换成任何**浅**比较（比条数 / 比 from-to 对 / `JSON.stringify` 只取
	# 顶层键）→ 本条红。差异埋在 `route_logs[0].events[0].encounter_table` 里，段数、起讫、天数全同。
	# 这正是「同一条路走了两遍，掷出了不同的遭遇」——出行掷骰非确定性的真实形状。
	var b := _result()
	var ev: Dictionary = (((b["route_logs"] as Array)[0] as Dictionary)["events"] as Array)[0]
	ev["encounter_table"] = "enc.qinghe.six_doors_pursuit"
	assert_eq((b["route_logs"] as Array).size(), (_result()["route_logs"] as Array).size(),
		"前提：段数不变，否则本条退化成条数比较")
	assert_false(RUNNER._results_equal(_result(), b),
		"出行掷出的遭遇不同 = 确定性破坏，须判不等（差异在第三层，浅比较看不见）")


func test_a_missing_step_is_reported_as_unequal() -> void:
	# **变异钉**：把 step_hashes 的比对换成「逐位比前 N 个」/「比首尾」→ 本条红（少跑一天，前缀全同）。
	var b := _result()
	(b["step_hashes"] as Array).pop_back()
	assert_false(RUNNER._results_equal(_result(), b),
		"两次跑步数不同 = 确定性破坏，须判不等")


# =================================================================================================
# 2) `_parse_routes` —— `from:to,from:to` 文法（含拒绝面）
# =================================================================================================


func test_no_routes_means_no_travel_not_an_error() -> void:
	# 期望来自 CLAUDE.md 命令速查：`--routes` 是**可选**参数。空串必须是「零段出行」而不是解析失败 ——
	# **变异钉**：把 `if raw.is_empty(): return out` 改成 `return null` → 不带 `--routes` 的每一次
	# `--worldsim` 都会 quit(1)（而 WT6 的 golden 就是这么跑的）。
	var legs: Variant = RUNNER._parse_routes("")
	assert_not_null(legs, "空 --routes 是合法输入（不出行），不是解析失败")
	assert_eq(legs, [], "空 --routes = 零段")


func test_parses_a_single_leg() -> void:
	assert_eq(RUNNER._parse_routes("tile.qinghe.town:tile.qinghe.bamboo_road"),
		[{"from": "tile.qinghe.town", "to": "tile.qinghe.bamboo_road"}],
		"一段出行须解析成 {from,to}（键名是 `_run_once` 读的那两个）")


func test_keeps_the_legs_in_input_order() -> void:
	# **变异钉**：在 `_parse_routes` 末尾加一句 `out.sort()`（或反转）→ 本条红。
	# **为什么顺序是语义而不是排版**：多段出行**串在同一个 RngService 上**依次跑（`_run_once` 的 for），
	# 换序 = 换掉 world 流的消费顺序 = 另一份 route_logs 与另一个游标续接点。
	# 两段刻意**首尾不同**（town→bamboo / temple→foothill），否则排序与否分不出来。
	assert_eq(RUNNER._parse_routes(
			"tile.qinghe.town:tile.qinghe.bamboo_road,tile.qinghe.ruined_temple:tile.qinghe.blackwind_foothill"),
		[
			{"from": "tile.qinghe.town", "to": "tile.qinghe.bamboo_road"},
			{"from": "tile.qinghe.ruined_temple", "to": "tile.qinghe.blackwind_foothill"},
		],
		"多段须保持输入顺序（它们串在同一条 world 流上依次消费）")


func test_rejects_a_leg_without_a_colon() -> void:
	assert_null(RUNNER._parse_routes("tile.qinghe.town"), "缺 `:` 的段须拒")
	assert_push_error("tile.qinghe.town")   # 报错要点名是哪一段（批量脚本时那是唯一能定位的信息）


func test_rejects_a_leg_with_three_parts() -> void:
	assert_null(RUNNER._parse_routes("a:b:c"), "三段式须拒（多打一个冒号不该被默默取前两段）")
	assert_push_error("a:b:c")


func test_rejects_an_empty_endpoint() -> void:
	# 空起点/空终点都会让 `TravelResolver.travel` 拿到空 id ——它自己会 fail-loud，但那时报错指向的是
	# 出行解析器而不是命令行，且已经消耗过 RngService。挡在解析边界。
	assert_null(RUNNER._parse_routes(":tile.qinghe.town"), "空起点须拒")
	assert_push_error(":tile.qinghe.town")
	assert_null(RUNNER._parse_routes("tile.qinghe.town:"), "空终点须拒")
	assert_push_error("tile.qinghe.town:")


func test_rejects_a_trailing_comma() -> void:
	# **这一条是「静默吃掉输入」那一族**：末尾多一个逗号若被当成「空段跳过」，命令行看起来跑了三段、
	# 实际跑了两段，而报告里的段数栏**看着完全正常**。
	assert_null(RUNNER._parse_routes("tile.qinghe.town:tile.qinghe.bamboo_road,"), "末尾空段须拒")
	assert_push_error("非法出行段")


# =================================================================================================
# 3) `_parse_args`
# =================================================================================================


func test_parses_a_full_command_line() -> void:
	var a: Dictionary = RUNNER._parse_args(
		["--worldsim", "--seed", "7", "--days", "12", "--out", "C:/x/a.json", "--routes", "t1:t2"])
	assert_eq(String(a["error"]), "", "不该有错")
	assert_true(bool(a["worldsim"]))
	assert_eq(int(a["seed"]), 7)
	assert_eq(int(a["days"]), 12)
	assert_eq(String(a["out"]), "C:/x/a.json")
	assert_eq(String(a["routes"]), "t1:t2", "--routes 原样透传给 _parse_routes")


func test_seed_and_days_fall_back_to_the_declared_defaults() -> void:
	# 期望值取自 RUNNER 自己的常量（`DEFAULT_SEED`/`DEFAULT_DAYS`）—— 这一条**只**钉「缺省时走那两个
	# 常量」这条接线，不钉常量的值（值是可调的，钉死它只会让调参的人一提交就红）。
	var a: Dictionary = RUNNER._parse_args(["--worldsim", "--out", "a.json"])
	assert_eq(String(a["error"]), "")
	assert_eq(int(a["seed"]), RUNNER.DEFAULT_SEED)
	assert_eq(int(a["days"]), RUNNER.DEFAULT_DAYS)


func test_rejects_a_missing_mode_flag() -> void:
	# 同 combat `--sim` / crime `--crimesim` 的显式声明惯例：不写模式 = 参数错，不是「默认跑 worldsim」。
	assert_string_contains(String(RUNNER._parse_args(["--out", "a.json"])["error"]), "--worldsim")


func test_rejects_a_missing_out_path() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--worldsim"])["error"]), "--out")


func test_rejects_a_non_positive_day_count() -> void:
	# **`--days 0` 必须是错而不是「回落默认 30」**：函数末尾那句 `if days < 1: days = DEFAULT_DAYS` 若先于
	# 校验生效，`--days 0` 会静静地跑满 30 天并产出一份**与请求无关**的报告（同 D3 那一族的形状）。
	assert_string_contains(String(RUNNER._parse_args(["--worldsim", "--out", "a.json", "--days", "0"])["error"]), "--days")
	assert_string_contains(String(RUNNER._parse_args(["--worldsim", "--out", "a.json", "--days", "-3"])["error"]), "--days")
	assert_string_contains(String(RUNNER._parse_args(["--worldsim", "--out", "a.json", "--days", "abc"])["error"]), "--days")


func test_rejects_a_non_integer_seed() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--worldsim", "--out", "a.json", "--seed", "x1"])["error"]), "--seed")


func test_rejects_an_unknown_argument() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--worldsim", "--out", "a.json", "--turbo"])["error"]), "未知参数")


func test_rejects_a_flag_with_no_value() -> void:
	# `--days` 结尾无值：不挡就会读越界（或把下一个 flag 当值吃掉）。
	assert_string_contains(String(RUNNER._parse_args(["--worldsim", "--out", "a.json", "--days"])["error"]), "缺参数值")


func test_help_short_circuits_the_required_arguments() -> void:
	# `--help` 不该因为「没给 --out」而先报参数错（`_initialize` 里 error 非空 → quit(2) 先于 help 分支）。
	var a: Dictionary = RUNNER._parse_args(["--help"])
	assert_eq(String(a["error"]), "", "--help 不该被必填项挡住")
	assert_true(bool(a["help"]))


# =================================================================================================
# 4) `_build_initial_state` —— 播种 canonical 初始 state
# =================================================================================================
#
# 期望值全部来自**下游消费者**的契约（`WorldTick.day_tick` 的入参要求、`StateHash.of` 的 canonical 要求、
# `WorldTileState.from_dict` 的往返），而不是抄 `_build_initial_state` 自己那三行。


func test_the_initial_state_is_the_input_world_tick_actually_accepts() -> void:
	# **变异钉**：把 `{"current_day": 0, ...}` 里的 `current_day` 去掉（或写成 `0.0` / 字符串）→
	# `day_tick` 直接 return null → 本条红。**它比「assert state.has("current_day")」强**：那种写法
	# 在 `current_day` 是 float 时照样绿，而 float 正是 JSON 加载那条路上的经典污染源。
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "前提：seed tile 内容加载得出来")
	var state: Dictionary = RUNNER._build_initial_state(tiles as Array)
	var deltas: Variant = WorldTick.day_tick(state, RngService.new(1))
	assert_not_null(deltas, "day_tick 必须接受这份 state（current_day 非 int / world.tiles 非 dict 时它返 null）")
	assert_false((deltas as Array).is_empty(), "至少要产出「推进一天」那条 delta")


func test_the_initial_state_hashes_canonically() -> void:
	# **变异钉**：把 `tile.to_dict()` 换成把 tile 的**原始 JSON 文本**解析出来的 dict（JSON 把 `1` 读成
	# `1.0`，见 gdscript gotcha #6）→ `StateHash.of` fail-loud 返回 ""（哨兵）→ 本条红。
	# **为什么这一条重要**：`initial_hash`/`final_hash`/`step_hashes` 是这个 harness 的**全部产出**，
	# 而 `StateHash.of` 的失败是一个**空串**，不是崩溃 —— 报告里会出现一行 `final_hash: ` 然后没了。
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "前提：seed tile 内容加载得出来")
	var hash_str := StateHash.of(RUNNER._build_initial_state(tiles as Array))
	assert_ne(hash_str, "", "初始 state 必须是 canonical 的（StateHash 用空串表示失败）")
	assert_eq(hash_str.length(), 64, "SHA-256 十六进制 = 64 字符")


func test_every_loaded_tile_lands_in_the_state_whole() -> void:
	# **变异钉**：把 `tiles_dict[tile.id] = tile.to_dict()` 换成任何**残缺**写法（只存 id / 只存
	# law_heat / 存 `{}`）→ 本条红。**为什么不写 `assert state.world.tiles.size() == tiles.size()`**：
	# 存一堆空壳同样满足它，而空壳会让 `day_tick` 的资源重生与 md 的初值列全部变成 0 —— 报告照出、
	# 数字全错。这里的判据是「存进去的东西能原样长回一个 WorldTileState」。
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "前提：seed tile 内容加载得出来")
	var arr: Array = tiles
	assert_gt(arr.size(), 1, "前提：seed 内容不止一格，否则下面的循环不区分任何东西")
	var stored: Dictionary = (RUNNER._build_initial_state(arr)["world"] as Dictionary)["tiles"]
	assert_eq(stored.size(), arr.size(), "每一格都要在 state 里（tile.id 作字面量 dict 键）")
	for t in arr:
		var tile: WorldTileState = t
		assert_true(stored.has(tile.id), "state.world.tiles 缺了 '%s'" % [tile.id])
		var round_tripped := WorldTileState.from_dict(stored[tile.id])
		assert_not_null(round_tripped, "'%s' 存进去的 dict 须能原样长回 WorldTileState" % [tile.id])
		if round_tripped == null:
			continue
		assert_eq(round_tripped.to_dict(), tile.to_dict(),
			"'%s' 须整格存入（残缺存法在这里就分得出来）" % [tile.id])


func test_the_day_counter_starts_at_zero() -> void:
	# WT4 CONTRACT 的「GameState 落点」已知义务：调用方须自播 `current_day: 0`。md 报告里那句
	# 「current_day：0 → N」是**写死的 0** 开头 —— 起点不是 0 时那一行就是一句假话。
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "前提：seed tile 内容加载得出来")
	assert_eq(RUNNER._build_initial_state(tiles as Array)["current_day"], 0,
		"初始天必须是整数 0（md 报告的「0 → N」那一行按它写死）")


# =================================================================================================
# 5) `_load_tiles` —— 真实 seed 内容
# =================================================================================================


func test_loads_every_tile_json_in_the_data_dir() -> void:
	# **变异钉**：把 `if f.ends_with(".json")` 收窄、或在循环里 `break`、或漏掉某次 append → 本条红。
	# 计数是**独立数出来的**（测试自己开 DirAccess 数文件），不是抄 `_load_tiles` 的返回值。
	# 「少加载一格」在运行时完全静默：网格照样装得出来，只是那一格从世界上消失了。
	var dir := DirAccess.open(RUNNER.TILES_DIR)
	assert_not_null(dir, "前提：tile 目录打得开")
	var want := 0
	for f in dir.get_files():
		if String(f).ends_with(".json"):
			want += 1
	assert_gt(want, 0, "前提：目录里真有 tile（否则下面那条恒真）")
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "seed 内容须加载成功")
	assert_eq((tiles as Array).size(), want, "data/tiles/ 下每一个 .json 都要被加载")


func test_the_real_seed_content_still_assembles_into_a_grid() -> void:
	# **内容 drift 门**：坐标重复/越界会让 `WorldGrid.from_tiles` fail-loud 返 null —— 而那时
	# `--worldsim` 已经跑到一半，报错出现在一次手动运行里、没人在提交前看得见。
	# 这一条把它挪到提交前。（`check_content` 不查坐标唯一性，那是 WorldGrid 装配期的事。）
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "前提：seed 内容加载得出来")
	assert_not_null(WorldGrid.from_tiles(tiles as Array),
		"data/tiles/ 全量须能装出 WorldGrid（坐标重复/越界会在这里 fail-loud）")


func test_the_loaded_tiles_carry_distinct_ids() -> void:
	# 重复 id 会让 `_build_initial_state` 的 dict 键**互相覆盖** —— tile 数悄悄少一格，
	# 且 `WorldGrid` 只查坐标唯一、不查 id 唯一，两道门都漏它。
	var tiles: Variant = RUNNER._load_tiles()
	assert_not_null(tiles, "前提：seed 内容加载得出来")
	var seen: Dictionary = {}
	for t in (tiles as Array):
		var id: String = (t as WorldTileState).id
		assert_false(seen.has(id), "tile id '%s' 重复（后一格会覆盖前一格）" % [id])
		seen[id] = true


# =================================================================================================
# 6) `_md_path` —— 兄弟 md 的落点
# =================================================================================================


func test_md_path_replaces_the_json_extension() -> void:
	# 期望来自 CLAUDE.md 命令速查：「产 <out>.json + **兄弟** <out>.md」。
	# **变异钉**：`substr(0, len - 5)` 写成 `- 4` → "C:/x/a..md"；去掉整个分支 → "C:/x/a.json.md"。
	assert_eq(RUNNER._md_path("C:/x/a.json"), "C:/x/a.md")


func test_md_path_is_case_insensitive_about_the_extension() -> void:
	assert_eq(RUNNER._md_path("C:/x/a.JSON"), "C:/x/a.md", "扩展名大小写不该产出两种落点")


func test_md_path_appends_when_there_is_no_json_extension() -> void:
	# 不以 .json 结尾时**追加**而不是截断 —— 截断会把 "C:/x/report" 变成 "C:/x/re.md"。
	assert_eq(RUNNER._md_path("C:/x/report"), "C:/x/report.md")


# =================================================================================================
# 7) `_render_markdown` —— 留档报告（人读的那一份）
# =================================================================================================
#
# 这份 md 是提交进 `reports/` 的证据。它说谎的代价与截图工具产出「构图正常却与请求无关的图」同级。


func test_the_determinism_verdict_follows_the_flag() -> void:
	# **本文件里第二重要的一条**（第一是 `_results_equal` 那一组）：确定性结论那一行是整份报告的**结论**。
	# **变异钉**：把三元运算的两支对调、或写死 "是" → 本条红。
	# 两侧都断言，故「恒是」与「恒否」都活不下来。
	var yes := RUNNER._render_markdown(_out_doc(), _initial_state())
	var no := RUNNER._render_markdown(_out_doc({"determinism": {"rerun_identical": false}}), _initial_state())
	assert_string_contains(yes, "逐位一致：是", "一致时报告须说「是」")
	assert_false(yes.contains("逐位一致：否"), "一致时报告不该同时出现「否」")
	assert_string_contains(no, "逐位一致：否", "**不一致时报告必须说「否」** —— 这一行写死成「是」就是 harness 在说谎")
	assert_false(no.contains("逐位一致：是"), "不一致时报告不该出现「是」")


func test_the_law_heat_row_shows_the_real_before_and_after() -> void:
	# **变异钉**：`lh1` 改成读 `it`（初值）而不是 `ft`（终值）→ 那一行变成 "4000 → 4000"，
	# 报告从此永远宣称「没有任何演化」；资源池同理（grain 刻意变、cloth 刻意不变，故「打印两遍初值」
	# 与「打印两遍终值」都会红）。整行字面量比对，顺带钉住列序与 commodity 的字母序。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "| tile.qinghe.town | 4000 → 3700 | cloth:30→30, grain:50→60 |",
		"law_heat 与资源池须是「初值 → 终值」，且两侧取自不同的 state")


func test_the_day_span_comes_from_the_final_state() -> void:
	# `current_day：0 → N` 的 N 取自 `final_state`，不是 `out_doc.days`（两者在正常跑里相等，
	# 故**刻意让 fixture 里它们不等**：days=12 而 final_state.current_day=30 —— 否则这条不区分任何东西）。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_ne(int(_out_doc()["days"]), 30, "前提：fixture 里 days 与终局天数不等")
	assert_string_contains(md, "current_day：0 → 30", "天数跨度须读 final_state 的实测终值")


func test_a_route_row_carries_the_whole_leg() -> void:
	# **变异钉**：from/to 两列对调、`path` 的连接符换掉、事件格式的 `%s@%s` 两参对调 → 本条红。
	# 起讫刻意是两个不同的 tile，故「两列都打 from」也活不下来。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md,
		"| tile.qinghe.town | tile.qinghe.bamboo_road | 2 | tile.qinghe.town → tile.qinghe.bamboo_road"
		+ " | enc.qinghe.bamboo_ambush@tile.qinghe.bamboo_road |",
		"出行段那一行须完整带上起讫/天数/路径/掷出的遭遇")


func test_an_empty_route_list_says_so_instead_of_printing_an_empty_table() -> void:
	# 空表头 + 零行会被人读成「跑了出行但一段都没记下来」；这里要的是「压根没指定」。
	var md := RUNNER._render_markdown(_out_doc({"routes": []}), _initial_state())
	assert_string_contains(md, "未指定 --routes")
	assert_false(md.contains("| from | to |"), "无出行段时不该印出空表头")


func test_the_report_states_the_seed_and_the_hashes_it_was_run_with() -> void:
	# 报告须自带**复算所需的全部输入**（seed / days / tiles），否则 `reports/` 里的 md 无法被复现。
	# 三个数刻意两两不同，故任意两处的取值对调都会红。
	var md := RUNNER._render_markdown(_out_doc(), _initial_state())
	assert_string_contains(md, "world_seed: 7")
	assert_string_contains(md, "days: 12")
	assert_string_contains(md, "initial_hash: `aaaa1111`")
	assert_string_contains(md, "final_hash: `bbbb2222`")
	assert_string_contains(md, "tile.qinghe.town", "tiles 清单须列出加载了哪几格")


# =================================================================================================
# 测试助手
# =================================================================================================


## 一份「跑一次」的结果（形状 = `_run_once` 的返回）。**每次调用新建一份**，故两次调用得到的是
## 两个不同的对象、内容相同 —— `_results_equal` 比的是值不是引用。`overrides` 覆盖顶层键。
static func _result(overrides: Dictionary = {}) -> Dictionary:
	var base: Dictionary = {
		"route_logs": [{
			"from": "tile.qinghe.town",
			"to": "tile.qinghe.bamboo_road",
			"days_elapsed": 2,
			"path": ["tile.qinghe.town", "tile.qinghe.bamboo_road"],
			"events": [{"tile_id": "tile.qinghe.bamboo_road", "encounter_table": "enc.qinghe.bamboo_ambush"}],
		}],
		"initial_hash": "aaaa1111",
		"final_hash": "bbbb2222",
		"step_hashes": ["h0", "h1", "h2"],
		"final_state": {"current_day": 3},
		"rng_cursors": {"world": 12345},
	}
	for k in overrides:
		base[k] = overrides[k]
	return base


## `_render_markdown` 的第一个入参（形状 = `_initialize` 里拼的 out_doc）。
## **数字刻意两两不同**（seed 7 / days 12 / 终局 30），故任意两处取值对调都分得出来。
static func _out_doc(overrides: Dictionary = {}) -> Dictionary:
	var base: Dictionary = {
		"schema_version": 1,
		"world_seed": 7,
		"days": 12,
		"tiles_loaded": ["tile.qinghe.bamboo_road", "tile.qinghe.town"],
		"routes": [{
			"from": "tile.qinghe.town",
			"to": "tile.qinghe.bamboo_road",
			"days_elapsed": 2,
			"path": ["tile.qinghe.town", "tile.qinghe.bamboo_road"],
			"events": [{"tile_id": "tile.qinghe.bamboo_road", "encounter_table": "enc.qinghe.bamboo_ambush"}],
		}],
		"initial_hash": "aaaa1111",
		"final_hash": "bbbb2222",
		"step_hashes": ["h0", "h1"],
		"final_state": {
			"current_day": 30,
			"world": {"tiles": {
				"tile.qinghe.town": {"law_heat": 3700, "resource_pools": {"cloth": 30, "grain": 60}},
			}},
		},
		"rng_cursors": {"world": 12345},
		"determinism": {"rerun_identical": true},
		"engine": "4.6.2.stable",
		"generated_at": "2026-07-26T00:00:00",
		"elapsed_ms": 42,
	}
	for k in overrides:
		base[k] = overrides[k]
	return base


## `_render_markdown` 的第二个入参：初值那一侧（law_heat 4000、grain 50，与 `_out_doc` 的终值不同）。
static func _initial_state() -> Dictionary:
	return {
		"current_day": 0,
		"world": {"tiles": {
			"tile.qinghe.town": {"law_heat": 4000, "resource_pools": {"cloth": 30, "grain": 50}},
		}},
	}
