extends GutTest
## `--shot` 工具的**纯逻辑**单测（parse_args / context_for / resolve_encounter）。SceneTree 渲染/存盘胶水
## 不单测（需真窗口，同 sim_runner 的 orchestrator 不测），由「实际跑一次出图」人工验证 + check_gd/rng 覆盖。
##
## 静态方法经 preload 的脚本直接调（脚本 extends SceneTree，但 preload 只加载类、不实例化主循环，静态调用安全）。

const RUNNER := preload("res://labs/skeleton_lab/shot_runner.gd")
## **Q-2：本文件开始跑一份真 Main**（此前全是纯逻辑静态调用）。理由只有一条，写在
## `test_after_battle_lands_exactly_what_the_runtime_battle_path_lands` 的病历里：
## 一条自称「与运行时那条路逐位相同」的断言，如果 `want` 那一侧是测试体里手抄的一份复制，
## 它比的就不是运行时 —— 而运行时长出新一步的那天，两份复制会**一起停在旧版本上、一起全绿**。
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
## 测试专用存档目录（同 `test_skeleton_main.TEST_SAVE_DIR` 的理由：绝不能碰玩家真存档，
## 且真档存在与否会改变菜单行为 → 测试结果取决于这台机器玩没玩过 = 非确定性）。
const TEST_SAVE_DIR := "user://test_shot_runner_saves"
## **「我需要一个力竭（hp = 0）的 state」的唯一具名出处**（Z-3；病史与守不住什么见该文件头）。
## 力竭/死局那几张截图配方从此写成 `SPENT.KILLS_A_FRESH_PLAYER`，而不是「碰巧打了必经之路那一场」。
## 夹具还杀不杀得动人由 `test_skeleton_main.test_the_death_fixture_still_kills_a_fresh_player` 单独钉。
const SPENT := preload("res://tests/unit/spent_state_fixture.gd")


# ---------- parse_args：合法 ----------

func test_parses_battle_args() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--seed", "7", "--encounter", "duel_rival", "--out", "C:/x/a.png"])
	assert_eq(String(s["error"]), "", "不该有错")
	assert_eq(String(s["screen"]), "battle")
	assert_eq(int(s["seed"]), 7)
	assert_eq(String(s["encounter"]), "duel_rival")
	assert_eq(String(s["out"]), "C:/x/a.png")
	assert_eq(int(s["frames"]), RUNNER.DEFAULT_FRAMES, "未给 --frames 用默认")


func test_native_flag_is_opt_in_and_keeps_default_scaled_capture() -> void:
	var normal := RUNNER.parse_args(["--screen", "battle", "--out", "C:/tmp/a.png"])
	var native := RUNNER.parse_args(["--screen", "battle", "--out", "C:/tmp/a.png", "--native"])
	assert_false(bool(normal["native"]), "默认 capture 仍保持既有 2x 窗口")
	assert_true(bool(native["native"]), "--native 显式请求 640x360 窗口")
	assert_eq(String(native["error"]), "")


func test_encounter_walk_is_closed_to_local_site_capture_and_parses_a_vector() -> void:
	var site := RUNNER.parse_args(["--screen", SkeletonScreen.ENCOUNTER, "--out", "C:/tmp/site.png",
		"--encounter-walk", "320,-24"])
	assert_eq(String(site["error"]), "")
	assert_eq(site["encounter_walk"], Vector2(320, -24))
	var wrong_screen := RUNNER.parse_args(["--screen", SkeletonScreen.WORLD, "--out", "C:/tmp/world.png",
		"--encounter-walk", "10,20"])
	assert_string_contains(String(wrong_screen["error"]), "--encounter-walk")
	for malformed in ["10", "a,2", "0,0", "inf,2"]:
		var bad := RUNNER.parse_args(["--screen", SkeletonScreen.ENCOUNTER, "--out", "C:/tmp/site.png",
			"--encounter-walk", malformed])
		assert_string_contains(String(bad["error"]), "--encounter-walk", malformed)


func test_encounter_patrol_is_closed_to_local_site_capture_and_parses_seconds() -> void:
	var site := RUNNER.parse_args(["--screen", SkeletonScreen.ENCOUNTER, "--out", "C:/tmp/site.png",
		"--encounter-patrol", "4.5"])
	assert_eq(String(site["error"]), "")
	assert_eq(float(site["encounter_patrol"]), 4.5)
	var wrong_screen := RUNNER.parse_args(["--screen", SkeletonScreen.WORLD, "--out", "C:/tmp/world.png",
		"--encounter-patrol", "2"])
	assert_string_contains(String(wrong_screen["error"]), "--encounter-patrol")
	for malformed in ["0", "-1", "61", "nan", "inf"]:
		var bad := RUNNER.parse_args(["--screen", SkeletonScreen.ENCOUNTER, "--out", "C:/tmp/site.png",
			"--encounter-patrol", malformed])
		assert_string_contains(String(bad["error"]), "--encounter-patrol", malformed)


func test_audio_out_is_opt_in_and_accepts_absolute_wav() -> void:
	var absent := RUNNER.parse_args(["--screen", "battle", "--out", "C:/tmp/a.png"])
	assert_eq(String(absent["audio_out"]), "", "默认截图路径不启用录音")
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "C:/tmp/a.png", "--audio-out", "C:/tmp/a.wav"])
	assert_eq(String(s["error"]), "")
	assert_eq(String(s["audio_out"]), "C:/tmp/a.wav")


func test_audio_out_rejects_relative_or_non_wav_paths() -> void:
	var relative := RUNNER.parse_args(["--screen", "battle", "--out", "C:/tmp/a.png", "--audio-out", "tmp/a.wav"])
	assert_string_contains(String(relative["error"]), "绝对路径")
	var wrong_ext := RUNNER.parse_args(["--screen", "battle", "--out", "C:/tmp/a.png", "--audio-out", "C:/tmp/a.mp3"])
	assert_string_contains(String(wrong_ext["error"]), ".wav")


func test_parses_menu_with_has_save_flag() -> void:
	var s := RUNNER.parse_args(["--screen", "menu", "--out", "m.png", "--has-save"])
	assert_eq(String(s["error"]), "")
	assert_true(bool(s["has_save"]))


func test_seed_defaults_to_battle_seed() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png"])
	assert_eq(int(s["seed"]), SkeletonBattleScreen.BATTLE_SEED, "默认种子须对齐战斗屏的兜底")


func test_help_flag() -> void:
	var s := RUNNER.parse_args(["--help"])
	assert_true(bool(s["help"]))


# ---------- parse_args：拒绝面 ----------

func test_rejects_unknown_screen() -> void:
	var s := RUNNER.parse_args(["--screen", "credits", "--out", "a.png"])
	assert_string_contains(String(s["error"]), "--screen")


func test_rejects_missing_screen() -> void:
	# screen 空 → 不在 SCREEN_IDS → 报错（把「忘了指屏」挡在渲染前）。
	var s := RUNNER.parse_args(["--out", "a.png"])
	assert_ne(String(s["error"]), "")


func test_rejects_missing_out() -> void:
	var s := RUNNER.parse_args(["--screen", "menu"])
	assert_string_contains(String(s["error"]), "--out")


func test_rejects_out_not_png() -> void:
	var s := RUNNER.parse_args(["--screen", "menu", "--out", "a.jpg"])
	assert_string_contains(String(s["error"]), ".png")


func test_rejects_non_int_seed() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--seed", "abc"])
	assert_string_contains(String(s["error"]), "--seed")


## **负数也要挡（D-17c）**：`--seed` 现在会喂进 `new_game(run_seed)`，那里对负数是「push_error +
## 回落 BASE_SEED」→ 产出的是**常量那一局**的图。又一张「构图正常却与请求无关」的图，故 fail-loud。
func test_rejects_negative_seed() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--seed", "-3"])
	assert_string_contains(String(s["error"]), "--seed")


func test_rejects_zero_frames() -> void:
	var s := RUNNER.parse_args(["--screen", "menu", "--out", "a.png", "--frames", "0"])
	assert_string_contains(String(s["error"]), "--frames")


func test_beat_defaults_to_unset() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png"])
	assert_eq(int(s["beat"]), -1, "未给 --beat 时须是「未设」哨兵，而不是 0（0 是合法的第一个 beat）")


func test_parses_beat_flag() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--beat", "3"])
	assert_eq(String(s["error"]), "")
	assert_eq(int(s["beat"]), 3)


func test_rejects_negative_beat() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--beat", "-1"])
	assert_string_contains(String(s["error"]), "--beat")


func test_rejects_non_int_beat() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--beat", "abc"])
	assert_string_contains(String(s["error"]), "--beat")


func test_rejects_missing_value_for_flag() -> void:
	var s := RUNNER.parse_args(["--screen"])  # --screen 后无值
	assert_string_contains(String(s["error"]), "缺参数值")


func test_rejects_unknown_arg() -> void:
	var s := RUNNER.parse_args(["--screen", "menu", "--out", "a.png", "--bogus"])
	assert_string_contains(String(s["error"]), "未知参数")


## D3：`--owned`/`--equip` 收逗号分隔的 item id 列表，且同一 flag 给两次 = 追加
## （`--owned a --owned b` ≡ `--owned a,b`，免得批量脚本还得自己先拼串）。
func test_parses_owned_and_equip_lists() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png",
		"--owned", "item.weapon.a, item.armor.b", "--owned", "item.curio.c", "--equip", "item.weapon.a"])
	assert_eq(String(s["error"]), "", "不该有错")
	assert_eq(s["owned"], ["item.weapon.a", "item.armor.b", "item.curio.c"], "逗号分隔 + 多次给 = 追加，顺带 strip 空白")
	assert_eq(s["equip"], ["item.weapon.a"])


func test_owned_and_equip_default_to_empty() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	assert_eq(s["owned"], [], "不给 --owned = 空背包（= new_game 的起点状态）")
	assert_eq(s["equip"], [])


## 空元素（`a,,b` / 纯逗号 / 空串）是拼错，不是「空列表」——fail-loud，别让人对着一张没变化的图纳闷。
func test_rejects_owned_with_empty_entry() -> void:
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--owned", "item.weapon.a,,item.armor.b"])["error"]), "--owned")
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--equip", ""])["error"]), "--equip")


## 权威 screen 集来自 SkeletonScreen.SCREEN_IDS（不另立第二份）——drift 门：新增屏后 --screen 自动认它。
func test_screen_whitelist_tracks_screen_ids() -> void:
	for id in SkeletonScreen.SCREEN_IDS:
		var s := RUNNER.parse_args(["--screen", id, "--out", "a.png"])
		assert_eq(String(s["error"]), "", "SCREEN_IDS 里的 '%s' 应被 --shot 接受" % [id])


# ---------- context_for：按屏裁剪 ----------

## **D-10：`--encounter` 现在在本工具这一侧被装配 + resolve**（战斗屏不再自己跑仗），故 context 里是
## 一份 setup + 一份 report，而不再是「一个文件路径 + 一个种子」让屏去跑。
## **断言钉的是「`--seed` 真被那一次 resolve 消费了」**：拿 `--seed 3` 的 ctx 与本地按 seed 3 复算的
## report 逐位比对。**为什么不写「report 非空」**：那种断言在 seed 被忽略（永远按默认 1 跑）时同样成立。
func test_context_for_battle_assembles_and_resolves_the_named_encounter() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--seed", "3", "--encounter", "duel_rival", "--out", "a.png"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_false(ctx.has("encounter"), "D-10 起不下推文件路径（屏不加载、不 resolve）")
	assert_false(ctx.has("seed"), "D-10 起不下推种子（屏不 resolve 就不需要它）")
	var setup := EncounterSetup.from_dict(ctx["setup"])
	assert_not_null(setup, "前提：下推的 setup 能归一化回来")
	assert_eq(setup.id, "encounter.qinghe.duel_rival", "--encounter 应装配成那份固定模板")
	assert_eq(JSON.stringify(ctx["report"]), JSON.stringify(BattleSim.resolve(setup, 3)),
		"下推的 report 须是**按 --seed 跑的那一场**（只断言「report 非空」时，seed 被忽略也照样绿）")


## 不给 `--encounter` = 截运行时的「菜单战斗」，故走的是运行时同一个 `SkeletonMain.menu_battle_setup`
## （D3 同源纪律；D-10 之前这里下推 `{seed}` 让屏自己加载固定文件）。
func test_context_for_battle_without_encounter_reproduces_the_menu_battle() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_false(ctx.has("encounter"), "未给 --encounter 时 context 不该带 encounter 键")
	var want := SkeletonMain.menu_battle_setup(
		SkeletonGameState.new_game(), SkeletonGameState.load_item_defs())
	assert_not_null(want, "前提：菜单战斗能装配出来")
	assert_eq(JSON.stringify(ctx["setup"]), JSON.stringify(want.to_dict()),
		"默认战斗屏截的须与运行时按「新游戏」打的那一场逐字段相同")
	assert_eq(String(ctx["return_screen"]), SkeletonScreen.MENU, "菜单战斗打完按「返回」回菜单")


## **下推同源门（battle 版）**：本工具的 battle context 键集必须与 `SkeletonMain.battle_context`
## （运行时 `_enter_battle`/`_enter_world_battle` 用的同一个函数）**逐键相同** —— 同 world 分支那道门的
## 用意：防有人把它再 fork 回去（少一个 `report` 键 = 屏演不出来，多一个 `seed` 键 = 给「屏自己再算一次」
## 留着入口）。
func test_battle_context_keys_match_what_main_pushes() -> void:
	var got: Array = (RUNNER.context_for(
		RUNNER.parse_args(["--screen", "battle", "--out", "a.png"])) as Dictionary).keys()
	var setup := SkeletonMain.menu_battle_setup(SkeletonGameState.new_game(), {})
	assert_not_null(setup, "前提：菜单战斗能装配出来")
	var want: Array = SkeletonMain.battle_context(
		setup, 1, SkeletonMain.BATTLE_ROLE_MENU, SkeletonScreen.MENU).keys()
	got.sort()
	want.sort()
	assert_eq(got, want, "截图工具的 battle context 键集须与 Main 下推的完全一致")


## WT7b：`--world-encounter <enc.* id>` 走真实装配路径，context 带装配好的 setup + return_screen=world。
func test_parses_world_encounter_flag() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--world-encounter", "enc.qinghe.bamboo_ambush"])
	assert_eq(String(s["error"]), "")
	assert_eq(String(s["world_encounter"]), "enc.qinghe.bamboo_ambush")


func test_context_for_battle_world_encounter_assembles_setup() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--world-encounter", "enc.qinghe.bamboo_ambush"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_true(ctx.has("setup"), "--world-encounter 应把装配好的 setup 塞进 context")
	assert_eq(String((ctx["setup"] as Dictionary)["id"]), "encounter.qinghe.bamboo_ambush")
	assert_eq(String(ctx["return_screen"]), SkeletonScreen.WORLD, "出行触发的战斗打完回世界屏")
	assert_false(ctx.has("encounter"), "--world-encounter 与 --encounter 互斥")


func test_context_for_battle_carries_beat_when_given() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png", "--beat", "5"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_eq(int(ctx["beat"]), 5)


func test_context_for_battle_omits_beat_when_not_given() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_false(ctx.has("beat"), "未给 --beat 时 context 不该带 beat 键（走真时序播放，而非快照到第 0 步）")


func test_context_for_menu_carries_has_save() -> void:
	var s := RUNNER.parse_args(["--screen", "menu", "--out", "a.png", "--has-save"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_true(bool(ctx["has_save"]))
	assert_false(ctx.has("seed"), "menu context 不该带 battle 的键")


func test_context_for_town_supplies_the_same_valid_location_projection_as_main() -> void:
	var ctx: Dictionary = RUNNER.context_for(
		RUNNER.parse_args(["--screen", "qinghe_town", "--seed", "1707", "--out", "a.png"]))
	var state := ctx.get("state", {}) as Dictionary
	assert_eq(String(state.get("player_tile", "")), QingheTownLayout.TILE_ID)
	assert_eq(ctx.get("location_projection", {}), SkeletonMain.town_location_projection(state),
		"town capture must not silently render the clear color with an empty context")
	assert_eq(ctx.get("consumables", null), [])


func test_context_for_journey_uses_the_runtime_midpoint_projection() -> void:
	var spec := RUNNER.parse_args(["--screen", "journey", "--seed", "1707", "--out", "a.png"])
	var ctx: Dictionary = RUNNER.context_for(spec)
	var expected := SkeletonMain.journey_context(
		SkeletonGameState.new_game(1707), "tile.qinghe.bamboo_road", SkeletonScreen.WORLD)
	assert_eq(ctx, expected)
	assert_true(SkeletonJourneyScreen.is_valid_context(ctx))


func test_context_for_journey_can_pose_a_real_reroute_after_one_runtime_move() -> void:
	var spec := RUNNER.parse_args(["--screen", "journey", "--seed", "1707", "--out", "a.png",
		"--after-move", "tile.qinghe.bamboo_road",
		"--journey-target", "tile.qinghe.abandoned_escort"])
	assert_eq(String(spec["error"]), "")
	var ctx: Dictionary = RUNNER.context_for(spec)
	assert_true(SkeletonJourneyScreen.is_valid_context(ctx))
	assert_eq(String(ctx["source_id"]), "tile.qinghe.bamboo_road")
	assert_eq(String(ctx["target_id"]), "tile.qinghe.abandoned_escort")
	assert_eq(String((ctx["reroute"] as Dictionary)["delta_value"]), SkeletonGameState.WORLD_START_TILE)


## 不传 --after-move → 世界屏 context 停在出生 tile 的起点状态（WT7a：状态注入不必先导航到那个状态）。
func test_context_for_world_defaults_to_start_state() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	var ctx: Dictionary = RUNNER.context_for(s)
	var state: Dictionary = ctx["state"]
	assert_eq(String(state["player_tile"]), SkeletonGameState.WORLD_START_TILE)
	assert_eq(int(state["current_day"]), 0)


## --after-move 注入「移动后」的世界 state——同一工具截图两次（有/无 --after-move）即可对比
## 移动前/后：天数推进 + 到达 tile 可见度提升（无出行触发战斗，见 SkeletonGameState.move_to 注释）。
func test_context_for_world_after_move_advances_state() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png", "--after-move", "tile.qinghe.bamboo_road"])
	var ctx: Dictionary = RUNNER.context_for(s)
	var state: Dictionary = ctx["state"]
	assert_eq(String(state["player_tile"]), "tile.qinghe.bamboo_road")
	assert_eq(int(state["current_day"]), 2, "竹林道 travel_cost=2")
	var tiles: Dictionary = (state["world"] as Dictionary)["tiles"]
	assert_eq(String((tiles["tile.qinghe.bamboo_road"] as Dictionary)["visibility"]), "known")


# ---------- resolve_encounter ----------

func test_resolve_encounter_name_to_path() -> void:
	assert_eq(RUNNER.resolve_encounter("duel_rival"),
		"res://labs/combat_lab/data/encounters/duel_rival.json")


func test_resolve_encounter_passes_through_full_path() -> void:
	var p := "res://labs/combat_lab/data/encounters/x.json"
	assert_eq(RUNNER.resolve_encounter(p), p, "已是 res:// 路径应原样透传")


## 菜单战斗那份固定模板必须真的加载得出来（否则 `--shot battle` 无参、以及运行时按「新游戏」都会
## 装配失败）——把「ID 写错 / 文件删了」挡在提交前。**D-10 起权威在 `SkeletonMain.MENU_ENCOUNTER`**
## （`encounter.*` 内容 ID，文件定位交给 `SkeletonWorldEncounter` 的「文件名 = ID 末段」约定）。
func test_menu_encounter_template_loads() -> void:
	assert_not_null(SkeletonWorldEncounter.load_template(SkeletonMain.MENU_ENCOUNTER),
		"菜单战斗模板加载失败：%s" % [SkeletonMain.MENU_ENCOUNTER])


# ---------- D3：与运行时共用下推路径 ----------
#
# 本段全部是 D3 的回归钉。病灶：本工具此前自己拼 context（world 分支只给 `{state}`）、自己装配战斗
# （`--world-encounter` 用 new_game 默认 kill loadout），于是 S1/S2/S3 每加一区截图就少一类数据、
# 追捕截图复现的是 `5d2a84d` 修复之前的行为。**这些断言在 D3 之前全部是红的。**


## **下推同源门**：world 分支的 context 键集必须与 `SkeletonMain.world_context`（运行时 `_goto_world`
## 用的同一个函数）**逐键相同**。现在两者物理上是同一个调用，故这条门真正防的是「有人把它再 fork 回去」。
func test_world_context_keys_match_what_main_pushes() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	var got: Array = (RUNNER.context_for(s) as Dictionary).keys()
	var want: Array = SkeletonMain.world_context(SkeletonGameState.new_game(), {}, {}).keys()
	got.sort()
	want.sort()
	assert_eq(got, want, "截图工具的 world context 键集须与 Main 下推的完全一致（少一个 = 那一区截出来是空的）")


## R10-08 value-level D3 gate: the screenshot path must carry the same projected
## build facts as runtime, not merely the same top-level `builds` key.
func test_world_context_build_previews_match_the_combat_projector_values() -> void:
	var spec := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	var context: Dictionary = RUNNER.context_for(spec)
	var libs := BattleAssembler.load_libs()
	var builds: Array = context["builds"]
	assert_eq(builds.size(), SkeletonGameState.BUILD_CHOICES.size())
	for row in builds:
		var build: Dictionary = row
		assert_eq(build["preview"], CbtBuildPreview.project(String(build["id"]), libs),
			"shot_runner must pass the same combat libs into Main's shared context builder")


## **四个区都有内容**（D3 的肉眼验收判据的可跑版本）：作恶 / 行装 / 武学 / 强敌。
## 2026-07-25 实测截图里这四处全空——「武学」「作恶」标题下方无按钮、「强敌」整行不显示、「行装：」后面空白。
## **变异钉**：把 world 分支改回只下推 `{state}` → 四条断言全红。
func test_world_context_fills_every_panel_the_screen_draws() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_false((ctx["crimes"] as Array).is_empty(), "「作恶」区须有按钮（crime_defs 已下推）")
	assert_eq((ctx["builds"] as Array).size(), SkeletonGameState.BUILD_CHOICES.size(),
		"「武学」区须列出全部候选 build")
	assert_false((ctx["boss"] as Dictionary).is_empty(), "「强敌」整行须可见（boss 挂点已下推）")
	assert_eq((ctx["equipped_rows"] as Array).size(), LtInventory.EQUIP_SLOTS.size(),
		"「行装：」须列出五个固定槽（哪怕都是空的）")
	# **Y1：第五份注入目录（掉表）漏传的形状与 R2 那次逐字相同 —— 编译不红、键还在、值是空的。**
	# 后果：截图里「武学」那一行末尾的秘籍出处**整截消失**而运行时有（D3 病灶复发，
	# 粒度是「一整句玩家最需要的话」）。故这里断言它真的有内容，而不只是键在。
	assert_false((ctx["manual_trail"] as Dictionary).is_empty(),
		"「武学」那一行末尾的秘籍出处须有内容（掉表目录已下推）—— 空 = 截图里那一截会整个消失")


## `--owned` 把物品预置进行囊 → 世界屏「配上」按钮有得点（否则截图永远只有空背包：搜刮是掷骰的，
## 留档不该靠碰运气）。**预置走真实 `LtLootLedger.grant`**，故 state 仍过 `SkeletonGameState.is_valid`。
func test_owned_flag_seeds_the_pack_through_the_real_ledger() -> void:
	var item_id := _an_equippable_id()
	assert_ne(item_id, "", "前提：物品目录里至少有一件可装备的东西")
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png", "--owned", item_id])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_true(SkeletonGameState.is_valid(ctx["state"]), "预置后的 state 仍须是合法 GameState")
	assert_true(_ids_of(ctx["equippables"]).has(item_id), "「配上」表里应出现 --owned 预置的那件")
	assert_eq(int(((ctx["state"] as Dictionary)["inventory"] as Dictionary)["owned"][item_id]), 1,
		"预置一件就是一件（不该因 grant 聚合而变成两件）")


## `--equip` 蕴含持有并把物品穿上 → 世界屏「行装：」那行不再全是「空」，且出「卸下」按钮。
func test_equip_flag_implies_owning_and_fills_the_slot() -> void:
	var item_id := _an_equippable_id()
	assert_ne(item_id, "", "前提：物品目录里至少有一件可装备的东西")
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png", "--equip", item_id])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_true(SkeletonGameState.is_valid(ctx["state"]), "预置后的 state 仍须是合法 GameState")
	assert_true(_ids_of(ctx["equipped_rows"]).has(item_id),
		"--equip 的物品应出现在某个槽里（不必再单独写一遍 --owned）")


## **bug B 的变异钉（D3 顺带修的那一半）**：`--world-encounter` 截的追捕战，玩家必须挂运行时同一套
## breakout 脱离 kit（`SkeletonMain.PURSUIT_PLAYER_LOADOUT`）——用默认 kill loadout 截出来的是
## 「用错 build 必被擒」，与玩家实际会遇到的行为不符，是误导性素材（那支 pursuit gif 已因此删除）。
## **变异钉**：把 `context_for` 的装配改回 `SkeletonWorldEncounter.build_setup(wenc, new_game().player)` → 转红。
func test_world_encounter_pursuit_reproduces_the_runtime_flee_loadout() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--world-encounter", "enc.qinghe.six_doors_pursuit"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_true(ctx.has("setup"), "前提：追捕遭遇能装配出来")
	assert_ne(SkeletonMain.PURSUIT_PLAYER_LOADOUT, SkeletonGameState.PLAYER_LOADOUT,
		"前提：脱离 kit 区别于常态 kill kit（否则这道门没意义）")
	assert_eq(_player_loadout_of(ctx["setup"]), SkeletonMain.PURSUIT_PLAYER_LOADOUT,
		"截图工具须复现运行时的追捕 flee 装配")


## 反面（防「一律换成 breakout」的过修）：非追捕的出行遭遇仍用玩家常态 build。
func test_world_encounter_non_pursuit_keeps_the_normal_build() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--world-encounter", "enc.qinghe.bamboo_ambush"])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_eq(_player_loadout_of(ctx["setup"]), SkeletonGameState.PLAYER_LOADOUT,
		"非追捕遭遇不换 loadout（换 kit 只是追捕的临场投影）")


## boss 的战报抬头须是世界叙事名，而不是 S5 平衡测试模板那个开发期标识（运行时经 `_world_named` 换，
## 此前截图工具没走那一步 → 截出来的 boss 战抬头写着给矩阵报告读的名字）。
func test_world_encounter_boss_carries_the_world_narrative_name() -> void:
	var s := RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--world-encounter", SkeletonGameState.BOSS_ENC])
	var ctx: Dictionary = RUNNER.context_for(s)
	assert_true(ctx.has("setup"), "前提：boss 遭遇能装配出来")
	assert_eq(String((ctx["setup"] as Dictionary)["display_name"]),
		String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[SkeletonGameState.BOSS_ENC]),
		"boss 战报抬头须用世界叙事名")


## 预置的装备真的进那场仗（经 `LtBuildAssembler.augment` 投影）——否则「截一张穿着装备打的仗」这件事
## 只是看着有装备、数值上没有。
func test_world_encounter_battle_eats_the_injected_equipment() -> void:
	var weapon := _a_positive_attack_item_id()
	assert_ne(weapon, "", "前提：物品目录里至少有一件加 attack 的装备")
	var base := RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--world-encounter", "enc.qinghe.bamboo_ambush"])
	var armed := RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--world-encounter", "enc.qinghe.bamboo_ambush", "--equip", weapon])
	assert_gt(_player_attack_of(RUNNER.context_for(armed)["setup"]),
		_player_attack_of(RUNNER.context_for(base)["setup"]),
		"装上加攻装备后，下推给战斗屏的玩家单位 attack 须提升")


# ---------- G5：装配/注入失败一律 fail-loud（非 0 退出、不产图） ----------
#
# 本段全部是 G5 的回归钉。病灶：`--world-encounter` 装配失败时静默保留 `{"seed": N}` → 战斗屏回落到默认
# 遭遇（duel_rival）→ **照常出图、照常 quit(0)**。于是请求「六扇门追捕」拿到一张构图正常、内容完整、
# 其实是竞争者对决的图 —— 而截图正是 README/reports 的证据来源。同类静默面（遭遇文件不存在 / tile 走不到 /
# item id 不在目录 / ledger 拒绝装备 / 参数给错屏）一并钉住。
#
# **判据统一是两条**：① `context_for` 回 `CONTEXT_ERROR` 且那句话里点名了出错的那个 id；
# ② **不留任何可渲染的回落 context**（`setup`/`encounter`/`seed` 一个都不许剩下——剩下就会出图）。


## **G5 主钉**：`--world-encounter` 装不出来 → 报错而不是回落到默认遭遇。
## **变异钉**：把 `context_for` 里的 `if setup == null: return _failed(...)` 改回 `if setup != null: ctx = ...`
## （静默回落）→ 本用例转红（ctx 变成可渲染的 `{"seed": 1}`，无 error 键）。
func test_world_encounter_assembly_failure_is_loud() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "battle", "--out", "a.png", "--world-encounter", "enc.does.not.exist"]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "enc.does.not.exist",
		"报错须点名是哪个 enc id 装不出来（批量截图时那是唯一能定位到人的信息）")
	assert_false(ctx.has("setup"), "装配失败不该留下 setup")
	assert_false(ctx.has("report"), "装配失败不该留下 report（有它屏就照常演，产一张与请求无关的正常图）")
	assert_false(ctx.has("seed"),
		"**这一条就是病灶本身**：留下 {seed} 就等于让战斗屏回落到默认遭遇，产出一张与请求无关的正常图")
	assert_push_error("均无匹配触发器")   # 下层 SkeletonWorldEncounter.resolve_trigger 的 fail-loud，消费掉


## `--encounter` 指向不存在的文件：此前照样下推 → battle_screen 渲染一页错误文本后照常出图 quit(0)。
## 那张图肉眼看得出不对，但「文件名打错」不该变成一张要人去看才发现的图。
func test_missing_encounter_file_is_loud() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "battle", "--out", "a.png", "--encounter", "no_such_encounter"]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "no_such_encounter")
	assert_false(ctx.has("encounter"), "装配失败不该留下可渲染的 encounter 路径")


## `--after-move` 到一个不存在/不可达的 tile：`move_to` 的失败语义是「push_error + 返回原 state 深拷贝」，
## 于是此前截出来的是**起点**那张图——看着完全正常，只是没走那一步（天数没推进、雾没揭）。
func test_after_move_to_unreachable_tile_is_loud() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-move", "tile.nowhere.void"]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "tile.nowhere.void")
	assert_false(ctx.has("state"), "装配失败不该留下可渲染的 state（那会是一张起点图）")
	assert_push_error("不在网格中")          # TravelResolver 的 fail-loud
	assert_push_error("TravelResolver 失败")  # SkeletonGameState._move_bail 的转述


## `--owned`/`--equip` 的 id 拼错：`LtLootLedger.grant` **不查目录**（只认 id 串），于是拼错的 id 会
## **成功**进 owned，再被世界屏「查不到 def 就跳过」过滤掉 —— 一张空背包的正常图。故本工具在 grant 前查目录。
func test_unknown_item_id_is_loud() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--owned", "item.weapon.definitely_not_real"]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "item.weapon.definitely_not_real")
	assert_false(ctx.has("state"))


## 目录里有、但装不上的品类（consumable/manual 无 equip_slot）：ledger fail-loud 返 null，此前被
## `_apply` 吞成「停在原状态」→ 一张没穿那件东西的正常图。**D3 定的「走真实结算路径」要连它的失败一起接住**。
func test_ledger_rejection_of_unequippable_item_is_loud() -> void:
	var item_id := _a_non_equippable_id()
	assert_ne(item_id, "", "前提：物品目录里至少有一件装不上的东西（秘籍/丹药）")
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--equip", item_id]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), item_id,
		"ledger 拒绝装备须浮到顶层（不是 push_error 一句就接着摆个没穿的状态）")
	assert_false(ctx.has("state"))
	assert_push_error("LtLootLedger.equip")   # ledger 自己的 fail-loud，消费掉


## 成功路径**绝不带**失败哨兵键（哨兵与三屏的真 context 键集不相撞的门；相撞 = 好图被当成失败丢掉）。
func test_successful_context_never_carries_the_error_key() -> void:
	for argv in [
		["--screen", "menu", "--out", "a.png"],
		["--screen", "battle", "--out", "a.png"],
		["--screen", "battle", "--out", "a.png", "--encounter", "duel_rival"],
		["--screen", "battle", "--out", "a.png", "--world-encounter", "enc.qinghe.bamboo_ambush"],
		["--screen", "world", "--out", "a.png"],
	]:
		var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(argv))
		assert_false(ctx.has(RUNNER.CONTEXT_ERROR), "成功的 %s 不该带失败哨兵" % [" ".join(PackedStringArray(argv))])


# ---------- G5：参数给错屏也是同一类错（图正常，但请求没被消费） ----------


## `--screen menu --after-move X` 此前照样产一张正常的菜单图 —— 那个参数根本没人读。
func test_rejects_flags_the_chosen_screen_never_consumes() -> void:
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "menu", "--out", "a.png", "--after-move", "tile.qinghe.bamboo_road"])["error"]), "--after-move")
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--beat", "3"])["error"]), "--beat")
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "battle", "--out", "a.png", "--has-save"])["error"]), "--has-save")


## 普通 `--encounter` 是内嵌玩家快照的固定模板：`--owned`/`--equip`/`--after-move` 进不去那份 setup，
## 给了只会产一张**没有它们**的正常图。要注入就得走 `--world-encounter` 那条真实装配路径。
func test_rejects_state_injection_on_a_plain_encounter_battle() -> void:
	var err := String(RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--encounter", "duel_rival", "--equip", "item.weapon.liufeng_dao"])["error"])
	assert_string_contains(err, "--equip")
	assert_string_contains(err, "--world-encounter", "报错要指出正确的做法")


## 同一批注入参数配上 `--world-encounter` 就是合法的（防「一律禁掉」的过修）。
func test_allows_state_injection_on_a_world_encounter_battle() -> void:
	assert_eq(String(RUNNER.parse_args(["--screen", "battle", "--out", "a.png",
		"--world-encounter", "enc.qinghe.bamboo_ambush", "--after-move", "tile.qinghe.bamboo_road",
		"--owned", "item.a", "--equip", "item.b"])["error"]), "")


## drift 门：SCREEN_FLAGS 必须覆盖 SCREEN_IDS 的每一屏——漏一屏 = 那屏的所有注入参数全被判无效（假红），
## 且没人会想到去改这张表（新增屏的人只改 Main.SCREENS）。
func test_screen_flag_table_covers_every_screen() -> void:
	for id in SkeletonScreen.SCREEN_IDS:
		assert_true(RUNNER.SCREEN_FLAGS.has(id), "SCREEN_FLAGS 漏了屏 '%s'" % [id])


func test_ledger_screen_registers_no_unconsumed_injection_flags() -> void:
	assert_true(RUNNER.SCREEN_FLAGS.has(SkeletonScreen.ESCORT_LEDGER))
	assert_eq(RUNNER.SCREEN_FLAGS[SkeletonScreen.ESCORT_LEDGER], [])
	for injection: Array in [["--seed", "91"], ["--after-move", "tile.qinghe.abandoned_escort"],
			["--steps", "rally"], ["--owned", "item.manual.zhuifeng_zong"],
			["--equip", "item.weapon.old_iron_sword"], ["--learn", "item.manual.zhuifeng_zong"],
			["--scroll-to", "返回"], ["--preview-build", "npc.qinghe.chen_yu.control"],
			["--encounter", "duel_rival"], ["--has-save"],
			["--encounter-walk", "0,24"], ["--encounter-patrol", "1"]]:
		var argv: Array = ["--screen", SkeletonScreen.ESCORT_LEDGER, "--out", "a.png"]
		argv.append_array(injection)
		var spec := RUNNER.parse_args(argv)
		assert_string_contains(String(spec["error"]), String(injection[0]),
			"账房不静默接受没有被真实现场消费的注入参数")


func test_ledger_context_refuses_before_render_without_an_actual_saved_visit() -> void:
	var spec := RUNNER.parse_args(["--screen", SkeletonScreen.ESCORT_LEDGER, "--out", "a.png"])
	assert_eq(String(spec["error"]), "", "screen ID 本身仍来自公共路由闭集")
	var ctx := RUNNER.context_for(spec)
	assert_eq(ctx.keys(), [RUNNER.CONTEXT_ERROR], "必须走现有装配拒绝哨兵，不能返回空场景或伪造 World")
	var error := String(ctx.get(RUNNER.CONTEXT_ERROR, ""))
	assert_string_contains(error, "escort_ledger")
	assert_string_contains(error, "已保存")
	assert_string_contains(error, "Main Continue")
	assert_false(ctx.has("state"))


func test_companion_screen_registers_no_unconsumed_injection_flags() -> void:
	assert_true(RUNNER.SCREEN_FLAGS.has(SkeletonScreen.MASS_GRAVE_COMPANION))
	assert_eq(RUNNER.SCREEN_FLAGS[SkeletonScreen.MASS_GRAVE_COMPANION], [])
	for injection: Array in [["--seed", "91"], ["--after-move", "tile.qinghe.mass_grave"],
			["--steps", "rally"], ["--owned", "item.manual.zhuifeng_zong"],
			["--equip", "item.weapon.old_iron_sword"], ["--learn", "item.manual.zhuifeng_zong"],
			["--scroll-to", "返回"], ["--preview-build", "npc.qinghe.chen_yu.control"],
			["--encounter", "duel_rival"], ["--has-save"],
			["--encounter-walk", "0,24"], ["--encounter-patrol", "1"]]:
		var argv: Array = ["--screen", SkeletonScreen.MASS_GRAVE_COMPANION, "--out", "a.png"]
		argv.append_array(injection)
		var spec := RUNNER.parse_args(argv)
		assert_string_contains(String(spec["error"]), String(injection[0]),
			"同行现场不静默接受无法建立真实 assignment/visit 的注入参数")


func test_companion_context_refuses_without_an_actual_saved_assignment_and_visit() -> void:
	var spec := RUNNER.parse_args(["--screen", SkeletonScreen.MASS_GRAVE_COMPANION, "--out", "a.png"])
	assert_eq(String(spec["error"]), "", "新屏仍登记在公共路由闭集")
	var ctx := RUNNER.context_for(spec)
	assert_eq(ctx.keys(), [RUNNER.CONTEXT_ERROR], "独立截图必须明确拒绝，不能伪造同行 World")
	var error := String(ctx.get(RUNNER.CONTEXT_ERROR, ""))
	assert_string_contains(error, "mass_grave_companion")
	assert_string_contains(error, "已保存")
	assert_string_contains(error, "assignment")
	assert_string_contains(error, "visit")
	assert_string_contains(error, "Main Continue")
	assert_false(ctx.has("state"))
	assert_false(ctx.has("companions"))


# ---------- D-5：`--after-battle` / `--learn` 两个状态注入参数 ----------
#
# 病灶（与 D3 同族）：D-2 让 hp 跨场持久、D-13 让力竭禁掉出行/搜刮/作恶/迎战四组按钮并给出两档死局文案、
# G1 让三套 build 吊在秘籍后面 —— **三件玩法都发生在 `new_game()` 之后**，而 `shot_runner` 此前手上
# 只有满血空背包的 `new_game()`，于是「带伤/力竭/死局」与「参悟之后」这四个世界屏状态**一张都截不出来**。
# 加注入参数而不是手搓 state，判据在 shot_runner 类注释与 `after_battle` 的文档串里。


func test_parses_after_battle_and_learn_flags() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png",
		"--after-battle", "enc.qinghe.bamboo_ambush", "--learn", "item.manual.a, item.manual.b"])
	assert_eq(String(s["error"]), "", "不该有错")
	assert_eq(String(s["after_battle"]), "enc.qinghe.bamboo_ambush")
	assert_eq(s["learn"], ["item.manual.a", "item.manual.b"], "--learn 同 --owned/--equip：逗号分隔 + strip")


func test_after_battle_and_learn_default_to_unset() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	assert_eq(String(s["after_battle"]), "", "不给 = 不打（= new_game 的满血起点）")
	assert_eq(s["learn"], [], "不给 = 一本没参悟（= new_game 的空台账）")


## 适用性表 drift：新 flag 必须**登记进 `SCREEN_FLAGS`**，否则它对每一屏都判无效（假红），
## 且没人会想到去改那张表。反面同样要钉：菜单屏不消费它们 → 参数错（同 `--after-move` 的处理）。
func test_after_battle_and_learn_are_registered_for_the_screens_that_consume_them() -> void:
	for flag in ["--after-battle", "--learn"]:
		assert_true((RUNNER.SCREEN_FLAGS[SkeletonScreen.WORLD] as Array).has(flag),
			"世界屏须消费 %s（力竭/参悟后都是世界屏上的状态）" % [flag])
		assert_true((RUNNER.SCREEN_FLAGS[SkeletonScreen.BATTLE] as Array).has(flag),
			"战斗屏也须消费 %s（带伤/换 build 之后再打的那一场）" % [flag])
		assert_true(RUNNER.BATTLE_INJECTION_FLAGS.has(flag),
			"%s 是状态注入，进不去 `--encounter` 的固定模板 —— 须登记进 BATTLE_INJECTION_FLAGS" % [flag])
		assert_string_contains(String(RUNNER.parse_args(
			["--screen", "menu", "--out", "a.png", flag, "x"])["error"]), flag,
			"菜单屏不消费 %s，给了要 fail-loud（否则产一张正常但没消费请求的图）" % [flag])


## **`--after-battle` 走的是运行时逐行同一条路**（D3 同源纪律在 D-5 的兑现）：注入出来的 state 必须与
## 运行时打完那一场之后的 state **逐字段相同**。
## **为什么不写「hp 变低了」**：手搓一句 `hp = 0` 同样让那条断言成立，而那份 state 在真实游戏里不存在
## （血是 0，战绩却是 0 胜 0 负 0 场）—— 正是 D3 病灶的形状。整份 state 比对才分得出两者。
##
## 🔴 **病历（2026-07-31，Q-2）：这条断言在此之前是假的，而它自称的正是它没做的那件事。**
## 它的名字说「与**运行时**那条路落下的东西逐位相同」，而 Q-2 之前它**一次都没有调用过运行时那条路** ——
## `want` 那一侧是在测试体里**手抄**了一遍 `SkeletonMain._enter_world_battle` 的非路由部分
## （`world_battle_setup` → `battle_context` → `advance_after_battle`）。也就是说它比的是
## **「工具的那份抄件 == 测试的那份抄件」**，而不是「工具 == 运行时」。**那是同一段顺序的第四份复制**
## （前三份见 `sim/loop_sim_runner.gd` 文件头：Main 真身 · `shot_runner.after_battle` · `_fight`）。
##
## **代价是具体的**：Q-1（`6e09f3d`）给运行时那段顺序加了**第六步「战后搜身」**（打赢一场出行遭遇 →
## 掷既有掉表 → 进行囊），而工具与测试体里的两份抄件**都没有跟着长**。等式的两侧同时停在旧版本上 →
## **等式照样成立 → 这条全绿**。`--after-battle` 从那天起截出来的行囊比真实游戏少一份战利品，
## 而九道门里没有一道看得见它。**一条比对断言的强度，等于它两侧中较弱的那一侧离真身有多远。**
##
## **今天的形状**：`want` = 直接调 `main._enter_world_battle(enc)` 之后 Main 自己的 `_state`。
## 运行时再长第七步，本条当场红 —— 因为等式的一侧**就是**运行时，不再是它的一张快照。
##
## **为什么打两场而不是一场**：`loot` 是一条**跨场累积游标**的命名流。只打一场时，「共用一个
## RngService」与「每场现开一个」产出完全相同（两者都从游标 0 起掷），于是「工具用错了 rng 实例」
## 这类错逃得掉；第二场才分得出来。
##
## **分母**：比对之前先用四条前提证明这个夹具**真的走过战利品那一步**（赢了 · 登记了 · 行囊涨了 ·
## 涨了两次）—— 否则这条比对覆盖不到它，而**那正是它上一次全绿的第二个原因**。
func test_after_battle_lands_exactly_what_the_runtime_battle_path_lands() -> void:
	var main := _boot_runtime(SURVIVED_AMBUSH_SEED)
	var base: Dictionary = (main.game_state() as Dictionary).duplicate(true)

	# —— 运行时那条路：**调那个函数本身**，不再手抄它 ——
	main._enter_world_battle(AMBUSH_ENC)
	main._enter_world_battle(AMBUSH_ENC)
	var want: Dictionary = (main.game_state() as Dictionary).duplicate(true)

	# —— 分母：这个夹具真的走过战利品那一步吗 ——
	assert_eq(int(SkeletonGameState.battle_record(want)["wins"]), 2,
		"前提：两场都赢了（输了本来就不掉东西，那样这条比对覆盖不到战利品那一步）")
	assert_ne(SkeletonGameState.battle_spoils_table_id(AMBUSH_ENC), "",
		"前提：这一场**登记了**战利品表（没登记同样覆盖不到）")
	assert_gt(_owned_total(want), _owned_total(base), "前提：运行时这两场真的掉了东西")
	assert_gt(int(want.get(SkeletonGameState.RNG_CURSORS_KEY, {}).size()), 0,
		"前提：运行时真的掷了 loot 流（游标被存了下来）")

	# —— 工具那条路：**同一个 RngService 跨两场**（= 运行时 Main 持有的 `_world_rng`）——
	var errors: Array = []
	var rng := RngService.new(SkeletonGameState.run_seed(base))
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var tables: Dictionary = SkeletonGameState.load_loot_tables()
	var got: Dictionary = RUNNER.after_battle(base.duplicate(true), AMBUSH_ENC, defs, tables, rng, errors)
	got = RUNNER.after_battle(got, AMBUSH_ENC, defs, tables, rng, errors)
	assert_eq(errors, [], "前提：工具这一侧两场都打得成")

	# 运行时 `_persist` 保存游标；V1 工具只保留同一 RNG，V2 候选还携带跨场来源所需的游标键。单独比。
	# **而且必须比**：它是「工具到底掷没掷那一掷」最直接的一条证据，比行囊里多了几件更难糊弄
	# （用错 rng 实例时行囊照样会涨，只是涨的不是同一批东西——碰巧撞上同一批就漏了）。
	assert_eq(JSON.stringify(got.get("inventory", {})), JSON.stringify(want.get("inventory", {})),
		"行囊要逐位相同 —— 差一份战利品，`--after-battle` 的每一张留档就都在展示一个"
		+ "**这游戏里不存在的行囊**（这一条排在整份比对之前，是为了让红字第一行就读得懂）")
	var want_cursors: Dictionary = want.get(SkeletonGameState.RNG_CURSORS_KEY, {})
	want.erase(SkeletonGameState.RNG_CURSORS_KEY)
	got.erase(SkeletonGameState.RNG_CURSORS_KEY)
	assert_eq(JSON.stringify(got), JSON.stringify(want),
		"--after-battle 注入的 state 须与运行时打完那两场之后的 state 逐字段相同 —— 差一份战利品，"
		+ "就等于每一张 `--after-battle` 留档都在展示一个这游戏里不存在的行囊")
	assert_eq(SkeletonGameState.encode_rng_cursors(rng.snapshot_cursors()), want_cursors,
		"工具的 loot 游标须与运行时逐位相同（差一格 = 少掷了一次，或多开了一个 RngService 实例）")
	await get_tree().process_frame
	_wipe_test_saves()


## A supported compatibility image may omit the optional cursor field. Mount
## that exact saved owner through Continue; a no-loot battle must preserve it.
func test_after_battle_preserves_optional_rng_absence_in_a_real_rich_continue() -> void:
	_wipe_test_saves()
	var base := _expected_current_rich_town(SkeletonGameState.new_hex_game(SURVIVED_AMBUSH_SEED))
	base.erase(SkeletonGameState.RNG_CURSORS_KEY)
	assert_true(SkeletonGameState.is_valid(base), "the missing optional cursor is a supported saved shape")
	assert_true(LtInventoryV2.is_valid(base[SkeletonGameState.INVENTORY_KEY]))
	assert_eq(SkeletonGameState.battle_spoils_table_id(SkeletonGameState.BOSS_ENC), "")
	assert_true(SaveManager.save(TEST_SAVE_DIR, base))
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SURVIVED_AMBUSH_SEED)
	main.set_physics_process(false)
	add_child_autofree(main)
	var continue_button := main.current_screen().get_node("%Continue") as Button
	assert_false(continue_button.disabled)
	continue_button.pressed.emit()
	assert_eq(main.game_state(), base, "actual Continue retains the complete saved compatibility image")
	assert_null(main.get("_world_rng"))
	main._enter_world_battle(SkeletonGameState.BOSS_ENC)
	var want: Dictionary = main.game_state().duplicate(true)
	assert_eq(want["battles_fought"], base["battles_fought"] + 1)
	assert_false(want.has(SkeletonGameState.RNG_CURSORS_KEY))
	assert_null(main.get("_world_rng"))
	var rng := RngService.new(SkeletonGameState.run_seed(base))
	var before := rng.snapshot_cursors()
	var errors: Array = []
	var got := RUNNER.after_battle(base, SkeletonGameState.BOSS_ENC,
		SkeletonGameState.load_item_defs(), SkeletonGameState.load_loot_tables(), rng, errors)
	assert_eq(errors, [])
	assert_eq(got, want, "compare the full Main consequence, including optional-key presence")
	assert_false(got.has(SkeletonGameState.RNG_CURSORS_KEY))
	assert_eq(rng.snapshot_cursors(), before, "the no-table battle creates or advances no named stream")
	assert_false(base.has(SkeletonGameState.RNG_CURSORS_KEY), "the tool cannot mutate its source image")
	await get_tree().process_frame
	_wipe_test_saves()


## **目录必须真的接在 `context_for` 上** —— 上一条钉不住这件事：它直调 `RUNNER.after_battle` 并
## **自己**喂了一份 `load_loot_tables()`，故「`context_for` 忘了 load / 传了个空 dict 下去」在那里
## 照样全绿，而命令行上跑出来的每一张图都会少一份战利品。本条走的是命令行那条完整路径。
##
## **正反两面一条测**（同 `test_the_two_dead_end_tiers_are_both_posable` 的形状）：赢的那一场行囊要涨；
## 输的那一场（同样**登记了**表，只换结局）一件都不许掉 —— 没有后半条，前半条会被「每场仗都发东西」满足。
func test_the_after_battle_flag_fills_the_bag_on_the_command_line_path() -> void:
	assert_ne(SkeletonGameState.battle_spoils_table_id(AMBUSH_ENC), "", "前提：赢的那一场登记了表")
	var won: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--seed", str(SURVIVED_AMBUSH_SEED),
		"--after-battle", AMBUSH_ENC]))
	assert_eq(ctx_error(won), "", "前提：这一场打得成")
	assert_eq(int(SkeletonGameState.battle_record(won["state"])["wins"]), 1, "前提：这一场赢了")
	assert_gt(_owned_total(won["state"]), 0,
		"`--after-battle` 截出来的行囊须含这一场的战利品 —— 少一份就是在展示一个游戏里不存在的行囊")

	assert_ne(SkeletonGameState.battle_spoils_table_id(SPENT.KILLS_A_FRESH_PLAYER), "",
		"前提：输的那一场**也**登记了表（否则本条测的成了「没登记所以不掉」，与赢没赢无关）")
	var lost: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-battle", SPENT.KILLS_A_FRESH_PLAYER]))
	assert_eq(ctx_error(lost), "", "前提：这一场也打得成")
	assert_eq(int(SkeletonGameState.battle_record(lost["state"])["losses"]), 1, "前提：这一场输了")
	assert_eq(_owned_total(lost["state"]), 0, "打输了一件都不该掉（截出来的行囊也不许多一份）")


## `loot_tables` 那个**必填**参数的存在证明：喂一份查不到那张表的目录进去，它必须响、必须不产图。
## **为什么不是「静默不掉」**（运行时那侧就是静默的，只 push_error 后照常把仗打完）：运行时那样处理
## 是对的（不该因为 loot 目录缺一张表就让玩家白打一场），但留档工具产出的会是一张
## **行囊比真实游戏少一份的正常图** —— 正是本棒修掉的那个形状，故宁可一张图都不产（G5）。
func test_a_registered_spoils_table_missing_from_the_catalog_is_loud() -> void:
	var errors: Array = []
	RUNNER.after_battle(SkeletonGameState.new_game(SURVIVED_AMBUSH_SEED), AMBUSH_ENC,
		SkeletonGameState.load_item_defs(), {}, RngService.new(SURVIVED_AMBUSH_SEED), errors)
	assert_false(errors.is_empty(), "空 loot 目录 → 须记 error（调用方 exit 3、不产图）")
	assert_string_contains(String(errors[0]), "少一份",
		"红字要说得出后果，而不只是「查不到」——「少一份」才是那张图会撒的那个谎")


## **这一条钉的是「那张图确实是那个状态」**（本棒的全部意义）：打一场赢不了的仗 →
## hp 落 0 → `can_act` false → 世界屏四组按钮 disabled + 死局文案。
## **配方一旦被内容改动打破（夹具那一场被调软、玩家活下来了），这条必须红**——否则下一次重产截图的人
## 会拿到一张构图正常、其实是「带伤但还能动」的图，而它看起来与死局图毫无区别。
##
## **Z-3：那一场从必经之路的埋伏换成了具名夹具**。此前配方赌的是「出清河镇第一步必死」，而竹林道
## 重制之后那句话不再成立（默认 run seed 的终局是 hp 65）—— 那正是「死亡制造器该有个名字」的现场。
func test_after_battle_reaches_the_spent_state_the_dead_end_shot_needs() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-battle", SPENT.KILLS_A_FRESH_PLAYER]))
	var state: Dictionary = ctx["state"]
	assert_true(SkeletonGameState.is_valid(state), "打完之后的 state 仍须是合法 GameState")
	assert_eq(SkeletonGameState.player_hp(state), 0,
		"截图配方依赖「%s 这一场把满血新游戏玩家打死」——不再成立时**本条不该是第一个红的**："
			% [SPENT.KILLS_A_FRESH_PLAYER]
		+ "`test_skeleton_main.test_the_death_fixture_still_kills_a_fresh_player` 会带着替补名单先红")
	assert_false(SkeletonGameState.can_act(state), "力竭 = 世界屏四组按钮 disabled 的那个状态")
	assert_eq(int((SkeletonGameState.battle_record(state))["losses"]), 1,
		"战绩也要真落账（只改 hp 的手搓 state 在这里就分得出来了）")
	assert_eq(int(state["battles_fought"]), 1, "场次 +1")


## 死局文案的分界（D-13 的两档）由「行囊里有没有真能回血的东西」决定，而世界屏读的是 `consumables`。
## **一条断言同时钉正反两面**：无药 → 那张表是空的（= 死局文案）；带一瓶药 → 表里有它且 `usable`
## （= 「服药方可再行」+ 一个真能按的按钮）。**对照组与实验组只差 `--owned` 一项**，不共用 fixture。
func test_the_two_dead_end_tiers_are_both_posable() -> void:
	var broke: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-battle", SPENT.KILLS_A_FRESH_PLAYER]))
	assert_eq(SkeletonGameState.player_hp(broke["state"]), 0,
		"前提：这一屏是**力竭**那一屏（Z-3：夹具那一场必须真把人打倒，否则下面两档「死局文案」都不成立）")
	assert_true((broke["consumables"] as Array).is_empty(),
		"行囊无药 = 真死局（世界屏据此说「只能重开一局」）")
	var carried: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--owned", MEDICINE_ITEM,
		"--after-battle", SPENT.KILLS_A_FRESH_PLAYER]))
	var rows: Array = carried["consumables"]
	assert_eq(rows.size(), 1, "带一瓶药就该正好列出一件可服用的东西")
	assert_eq(String((rows[0] as Dictionary)["id"]), MEDICINE_ITEM)
	assert_true(bool((rows[0] as Dictionary)["usable"]),
		"力竭时那瓶药必须是**能按的**（disabled 的服药按钮 = 把玩家锁进真死锁）")
	assert_gt(int((rows[0] as Dictionary)["heal"]), 0, "「回气血 N」那个数要是正的，否则它不是出路")


## **G1 的核心机制一对图**：秘籍 → 参悟 → 解锁。`--learn` 之前只截得到前半截（`learned_skills` 在
## `new_game()` 里恒为空 → 三套非起手 build 永远 disabled）。
## **两侧只差 `--learn` 一项**（同一本秘籍都在行囊里），故差异只可能来自参悟本身。
func test_learn_flag_flips_a_build_from_locked_to_unlocked() -> void:
	var manual := _a_build_unlocking_manual_id()
	assert_ne(manual, "", "前提：物品目录里有一本能解锁某套 build 的秘籍")
	var before: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--owned", manual]))
	var after: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--learn", manual]))
	assert_eq(ctx_error(before), "", "前提：参悟前那一侧注入成功")
	assert_eq(ctx_error(after), "", "前提：参悟后那一侧注入成功")

	# 「参悟」区：参悟前列着这本、参悟后从表里消失（再学一次是 ledger 的幂等退化 = 假按钮）。
	assert_true(_ids_of(before["learnables"]).has(manual), "参悟前：这本秘籍列在「参悟」区")
	assert_false(_ids_of(after["learnables"]).has(manual), "参悟后：它从「参悟」区消失")
	# 「武学」区：那套 build 由 disabled（「需参悟 XX」）变成可点。
	var skill_id := String(SkeletonGameState.BUILD_UNLOCK_SKILL[_build_for_manual(manual)])
	assert_eq(SkeletonGameState.learned_skills(after["state"]), [skill_id],
		"参悟后台账里须真有那条功法（走的是 LtLootLedger.learn，不是手搓一条 learned_skills）")
	assert_false(_unlocked(before["builds"]).has(_build_for_manual(manual)),
		"参悟前那套 build 须是锁着的（否则这对图证明不了任何事）")
	assert_true(_unlocked(after["builds"]).has(_build_for_manual(manual)),
		"参悟后那套 build 须解锁（世界屏「武学」区的按钮从此可点）")
	# 秘籍**不被消耗**（v1 惰性台账）：参悟后行囊里还留着它。
	var owned_after: Dictionary = ((after["state"] as Dictionary)["inventory"] as Dictionary)["owned"]
	assert_eq(int(owned_after.get(manual, 0)), 1,
		"参悟不消耗秘籍——消耗了就说明走的不是 LtLootLedger.learn")


## **变异钉（G5 那条纪律覆盖到新 flag）**：`--after-battle` 给一个装配不出来的 enc → 报错点名它、
## **不留任何可渲染的 state**。回落成「没打过」的满血 state = 又一张构图正常却与请求无关的图。
func test_after_battle_assembly_failure_is_loud() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-battle", "enc.does.not.exist"]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "enc.does.not.exist",
		"报错须点名是哪个 enc 打不成")
	assert_false(ctx.has("state"),
		"**这一条就是病灶本身**：留下 state 就等于产出一张「没打过」的满血世界屏，看着完全正常")
	assert_push_error("均无匹配触发器")   # SkeletonWorldEncounter.resolve_trigger 的 fail-loud，消费掉


## `--learn` 给一件不是秘籍的东西 → ledger fail-loud → exit 3 不产图（同 `--equip` 给装不上的品类）。
func test_learn_of_a_non_manual_is_loud() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--learn", MEDICINE_ITEM]))
	assert_string_contains(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), MEDICINE_ITEM,
		"参悟一瓶药须报错并点名它")
	assert_false(ctx.has("state"))
	assert_push_error("LtLootLedger.learn")   # ledger 自己的 fail-loud，消费掉


## `--world-encounter` 那条战斗分支也守力竭（`_enter_world_battle` 的第一行）。**这个洞是 `--after-battle`
## 自己开的**：在它之前注入的 state 恒是满血 `new_game()`，这道闸守不到任何东西；有了它，
## 「先打一场打空血、再截下一场」就能摆出一场运行时根本不许开始的仗（0 血入场 = 开局即死）。
func test_a_spent_player_cannot_be_posed_starting_another_world_battle() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "battle", "--out", "a.png", "--world-encounter", AMBUSH_ENC,
		"--after-battle", SPENT.KILLS_A_FRESH_PLAYER]))
	assert_string_contains(ctx_error(ctx), "力竭", "力竭还要开下一场 → 须报错")
	assert_false(ctx.has("setup"), "不该留下可渲染的 setup")
	assert_false(ctx.has("report"), "更不该留下 report（有它屏就照常演一场运行时不许开始的仗）")


## 力竭的玩家**打不成下一场**（D-13 的结算闸在注入侧同样成立）——静静地打一场必输的仗再截图，
## 产出的就是一份运行时到不了的 state。直调 `after_battle`（`--after-battle` 只收一个 enc，
## 「已经力竭再打一场」在命令行上摆不出来）。
func test_after_battle_refuses_to_fight_while_spent() -> void:
	var errors: Array = []
	var spent: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-battle", SPENT.KILLS_A_FRESH_PLAYER]))["state"]
	assert_false(SkeletonGameState.can_act(spent), "前提：这份 state 已力竭")
	var got: Dictionary = RUNNER.after_battle(
		spent, AMBUSH_ENC, SkeletonGameState.load_item_defs(), SkeletonGameState.load_loot_tables(),
		RngService.new(SkeletonGameState.run_seed(spent)), errors)
	assert_false(errors.is_empty(), "力竭还要打 → 须记 error（调用方据此 exit 3、不产图）")
	assert_string_contains(String(errors[0]), "力竭")
	assert_eq(int(got["battles_fought"]), int(spent["battles_fought"]),
		"被挡下时须原样退回，不许偷偷打了一场")


# ---------- D-17c：`--seed` 与运行时口径合并 ----------
#
# 病灶（与 D3/G5 同族，只是这次说谎的是**种子**）：D-17a 把 run seed 提升为 GameState 的一等输入、
# 同时喂战斗线与世界流，而本工具还停在旧口径 —— `new_game()`（`next_seed` 恒 `BASE_SEED`）+
# `RngService.new(--seed)`。于是 `--seed 6` 摆出来的是一份**「世界 6 + 首战 1」的嵌合体**：
# 一份自称 run_seed 1、实际由 `--seed 6` 驱动世界的 state，**运行时产不出来**。
# 而 `run_seed` 是**今天才刚有的**字段 —— 在此之前这份 state 甚至没地方说这个谎。


## **注入的是一整局，不是嵌合体**：世界线的根与首战的种子必须是**同一个数**，且就是 `--seed`。
## **两条断言的失败值互不相同**：旧口径下 `run_seed` 会是 6（世界流那一半本来就接了）、
## 而 `next_seed` 是 1 —— 故第二条才是真正会红的那条，第一条是它的对照。
func test_the_injected_run_is_one_whole_run_not_a_chimera() -> void:
	assert_ne(6, SkeletonGameState.BASE_SEED, "前提：6 不是缺省值，否则下面两条不区分任何东西")
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png", "--seed", "6"])
	var state: Dictionary = RUNNER.context_for(s)["state"]
	assert_eq(SkeletonGameState.run_seed(state), 6, "本局的种子（世界流的根）须是 --seed")
	assert_eq(SkeletonGameState.next_seed(state), 6,
		"首战的种子也须是它 —— D-17c 之前这里恒是 BASE_SEED 1，那就是那份嵌合体")


## **默认口径逐位不变**：不给 `--seed` 时仍是 `BASE_SEED` 那一局（既有全部截图配方与
## `test_after_battle_*` 的战果依赖它）。
func test_omitting_the_seed_still_opens_the_constant_baseline_run() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png"])
	var state: Dictionary = RUNNER.context_for(s)["state"]
	assert_eq(SkeletonGameState.run_seed(state), SkeletonGameState.BASE_SEED)
	assert_eq(SkeletonGameState.next_seed(state), SkeletonGameState.BASE_SEED)


## **换 run seed 换的是整整一局**，不只是「什么时候撞上遭遇」：同一条 `--after-battle`，两个 run seed
## 打出来的是**两场不同的仗**（战斗种子 = 各自的 `next_seed`）。
## **断言的是终局气血这个中间值**而不是胜负：胜负只有两档，换一场也有一半概率撞成同一个值。
func test_two_run_seeds_fight_two_different_first_battles() -> void:
	var baseline: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--after-battle", AMBUSH_ENC]))
	var other: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--seed", str(SURVIVED_AMBUSH_SEED),
		"--after-battle", AMBUSH_ENC]))
	assert_eq(ctx_error(baseline), "", "前提：基线那一局打得成")
	assert_eq(ctx_error(other), "", "前提：另一局也打得成")
	assert_ne(SkeletonGameState.player_hp(other["state"]), SkeletonGameState.player_hp(baseline["state"]),
		"换 run seed 后首战应是另一场（旧口径下 --seed 换不掉首战，两边终局气血会一模一样）")
	assert_gt(SkeletonGameState.player_hp(other["state"]), 0,
		"这一条挑的正是「玩家活着走出那场埋伏」的那个 run seed —— 它同时是本工具能摆出「带伤但还动得了」的配方")


## **世界流的根必须经 state 取**（源码门）。行为上分辨不出来：直接 `RngService.new(spec["seed"])` 跑得完、
## 图也正常，只是那份 state 的 run seed 与真正驱动世界的那个数**可以分叉** —— 正是上面那份嵌合体的机制。
func test_the_world_stream_is_rooted_in_the_state_not_the_raw_flag() -> void:
	var lines := _code_lines("res://labs/skeleton_lab/shot_runner.gd")
	assert_gt(lines.size(), 100, "前提：真读到了 shot_runner 源码（读不到时下面几条恒绿）")
	var src := "\n".join(lines)
	assert_true(src.contains("RngService.new(SkeletonGameState.run_seed(state))"),
		"世界 RngService 的根须从 state 里取（物理上不可能与本局的 run seed 分叉）")
	assert_false(src.contains("SkeletonGameState.new_game()"),
		"不许出现无参 new_game() —— 那是一个会安静退回常量那一局的开局入口")


# ---------- W1-gif：`--steps` 有序动作脚本（「走一步」） ----------
#
# 病灶（与 D3/D-5 同族，只是换了一个轴）：上面那批 flag 全是**无序的一次性预置**，摆得出「某一个状态」，
# 摆不出「一串状态」。而世界屏是静态文本、没有 beat 可数 —— 要给它做一支演示 gif，唯一能让它动起来的
# 是玩家自己。缺了 `--steps`，做那支 gif 的唯一办法是让脚本自己拼 N 份 state，也就是 D3 病灶原文
# （「任何『留档/对比』类工具，只要它自己拼一份给产品代码看的输入，就会分叉」）的第三次复发。


func test_parses_steps_flag() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png",
		"--steps", "equip:item.weapon.a, rally", "--steps", "battle:enc.x"])
	assert_eq(String(s["error"]), "", "不该有错")
	assert_eq(s["steps"], ["equip:item.weapon.a", "rally", "battle:enc.x"],
		"逗号分隔 + 多次给 = 追加 + strip；**顺序原样保留**（顺序就是这条脚本的语义）")


func test_steps_defaults_to_empty() -> void:
	assert_eq(RUNNER.parse_args(["--screen", "world", "--out", "a.png"])["steps"], [],
		"不给 --steps = 一步没走（= 上面那些预置摆出来的那个状态本身）")


## 动词拼错要在**参数层**报，且报得出「可用的是哪几个」——不挡的话它会一路走到 `_apply_step` 的兜底分支，
## 而那条分支的红字说的是「本文件内部漂了」，对着一个只是敲错字母的人。
func test_rejects_unknown_step_verb() -> void:
	var err := String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "equipp:item.weapon.a"])["error"])
	assert_string_contains(err, "equipp:item.weapon.a", "要回显他敲的那一项")
	assert_string_contains(err, "equip", "要列出可用动词")


## 缺宾语 / 多给宾语都是拼错，不是「用默认值」：`equip`（配上什么？）与 `rally:24`（那个 24 是
## `COLLAPSE_HP_MAX_COST`，不接受调用方指定）各是一半。
func test_rejects_step_arity_mistakes() -> void:
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "equip"])["error"]), "equip")
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "rally:24"])["error"]), "rally:24")


## 适用性表 drift（同 `--after-battle`/`--learn` 那条）：漏登记 = 它对每一屏都判无效（假红）。
func test_steps_is_registered_for_the_screens_that_consume_it() -> void:
	assert_true((RUNNER.SCREEN_FLAGS[SkeletonScreen.WORLD] as Array).has("--steps"),
		"世界屏须消费 --steps（那支演示 gif 的每一帧都是世界屏）")
	assert_true((RUNNER.SCREEN_FLAGS[SkeletonScreen.BATTLE] as Array).has("--steps"),
		"战斗屏也须消费它（「走了几步之后再打的那一场」）")
	assert_true(RUNNER.BATTLE_INJECTION_FLAGS.has("--steps"),
		"它是状态注入，进不去 `--encounter` 的固定模板 —— 须登记进 BATTLE_INJECTION_FLAGS")
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "menu", "--out", "a.png", "--steps", "rally"])["error"]), "--steps",
		"菜单屏不消费它，给了要 fail-loud")


## **覆盖门**：`STEP_ENTRIES` 里登记了的每个动词，`_apply_step` 都必须真的实现了它。
## 漏一个 = 那一步走到兜底分支、红字说「两处漂了」，而**那时已经在产 gif 的半路上**。
## 断言只看「有没有落到兜底分支」，不看这一步成不成（`build:` 未解锁、`unequip:` 空槽都是合法失败）。
func test_every_registered_step_verb_is_actually_implemented() -> void:
	for verb in RUNNER.STEP_ENTRIES:
		var step: String = String(verb) if RUNNER.ARGLESS_STEP_VERBS.has(verb) else "%s:x" % [verb]
		var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
			["--screen", "world", "--out", "a.png", "--steps", step]))
		assert_false(ctx_error(ctx).contains("没实现"),
			"STEP_ENTRIES 登记了 '%s' 但 _apply_step 没实现它" % [verb])
	# 上面那一圈故意用了拼不出来的 id/tile，让每条真实入口各自 fail-loud 一次——全部消费掉。
	gut.p("（以下 push_error 是上面那一圈故意的失败入口）")
	_drain_push_errors()


## **这一条是「走一步真的走的是运行时那条路」的整份比对**（同
## `test_after_battle_lands_exactly_what_the_runtime_battle_path_lands` 的形状与理由）：
## 手按运行时入口跑一遍（`LtLootLedger.equip → Reducer` 然后 `move_to`），须与 `--steps` 逐字段相同。
## **为什么不写「主手不空了 / 天数变了」**：手搓一句 `equipped.main_hand = X` 同样让那种断言成立，
## 而那份 state 在真实游戏里不存在 —— 整份 JSON 比对才分得出两者。
func test_a_step_script_lands_exactly_what_pressing_those_buttons_lands() -> void:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var sword := _a_positive_attack_item_id()
	assert_ne(sword, "", "前提：目录里有一件加攻的可装备物品")

	# —— 手按运行时那两颗按钮 ——
	var want: Dictionary = SkeletonGameState.new_game(STEP_SEED)
	var granted: Variant = LtLootLedger.grant(want, {"items": [sword], "from_table": ""})
	assert_not_null(granted, "前提：预置行囊那一批 delta 出得来")
	want = Reducer.apply(want, granted as Array) as Dictionary
	var item: LtItemDef = defs[sword]
	var equipped: Variant = LtLootLedger.equip(want, item, item.equip_slot)
	assert_not_null(equipped, "前提：那件东西装得上")
	want = Reducer.apply(want, equipped as Array) as Dictionary
	# 世界流：**一个实例跨两步**（同 Main 持有的 `_world_rng`；每步现开一个新的 = 每步都从游标 0 起掷）
	var rng := RngService.new(SkeletonGameState.run_seed(want))
	want = SkeletonGameState.move_to(want, STEP_TILE, rng)["state"]

	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--seed", str(STEP_SEED), "--owned", sword,
		"--steps", "equip:%s,travel:%s" % [sword, STEP_TILE]]))
	assert_eq(ctx_error(ctx), "", "前提：这两步都走成了")
	assert_eq(JSON.stringify(ctx["state"]), JSON.stringify(want),
		"--steps 走出来的 state 须与「手按那两颗按钮」逐字段相同")


## **gif 的那条性质本身**：第 k+1 帧的前缀必然复现第 k 帧。它不是排版细节 ——
## 演示 gif 的每一帧是**独立一次进程**跑 `--steps <前 k 步>` 截出来的，若前缀不稳定，
## 那 21 帧就不是同一条时间线上的 7 个状态，而是 7 条各自的世界线。
func test_the_next_frames_prefix_reproduces_the_previous_frame() -> void:
	var sword := _a_positive_attack_item_id()
	var one: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--seed", str(STEP_SEED), "--owned", sword,
		"--steps", "equip:%s" % [sword]]))
	var two: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--seed", str(STEP_SEED), "--owned", sword,
		"--steps", "equip:%s,travel:%s" % [sword, STEP_TILE]]))
	assert_eq(ctx_error(one), "", "前提：第 k 帧走得出来")
	assert_eq(ctx_error(two), "", "前提：第 k+1 帧走得出来")
	# 把第 k+1 帧那一份**沿同一条路再走回来**：它的前缀（第一步）必须与第 k 帧那一份一模一样。
	var prefix: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--seed", str(STEP_SEED), "--owned", sword,
		"--steps", "equip:%s" % [sword]]))
	assert_eq(JSON.stringify(prefix["state"]), JSON.stringify(one["state"]),
		"同一串前缀跑两次须逐字段相同（这就是那支 gif 的 --verify 在进程层面量到的同一件事）")
	assert_ne(JSON.stringify(two["state"]), JSON.stringify(one["state"]),
		"多走一步须真的改变 state —— 否则上面那条前缀断言不区分任何东西")


## **没走成的一步必须是 error、不是「跳过接着走」**（G5 在这条新 flag 上的兑现）。
## 跳过会产出一张**少走了一步**的图，而 gif 里没人看得出少了哪一帧。
## 三条各覆盖一类失败入口：满血起身（`rally` 的第二道闸）· 未解锁改练（`set_loadout` 的第二道闸）·
## 走不到的 tile（`move_to` 的 bail）。
func test_a_step_that_did_not_happen_is_loud() -> void:
	var healthy: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "rally"]))
	assert_string_contains(ctx_error(healthy), "rally", "满血起身要报错并点名这一步")
	assert_false(healthy.has("state"), "**这一条就是病灶本身**：留下 state 就等于产一张「没起身」的正常图")
	assert_push_error("还站得起来")   # SkeletonGameState.rally 的第二道闸，消费掉

	var locked: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "build:%s" % [_a_locked_build_id()]]))
	assert_string_contains(ctx_error(locked), "build:", "未解锁的改练要报错")
	assert_false(locked.has("state"))
	assert_push_error("尚未解锁")     # set_loadout 的第二道闸

	var nowhere: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "travel:tile.does.not.exist"]))
	assert_string_contains(ctx_error(nowhere), "tile.does.not.exist", "走不到的 tile 要报错并点名它")
	assert_false(nowhere.has("state"))
	_drain_push_errors()              # move_to 的 bail（TravelResolver 一路的 push_error）


## `--steps` 排在所有预置之后（不是之前）：**「第 3 步捡到的东西在第 1 步就在包里」不是任何一局
## 真实发生过的事。** 反面用同一件装备两侧对照：进了 `--owned` 就装得上，没进就被 ledger 挡住。
func test_steps_run_after_the_presets_not_before() -> void:
	var sword := _an_equippable_id()
	var ok: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--owned", sword, "--steps", "equip:%s" % [sword]]))
	assert_eq(ctx_error(ok), "", "预置进了行囊 → 那一步装得上（说明预置先跑）")
	assert_eq(_ids_of(ok["equipped_rows"]), [sword], "而且真穿在身上")

	var empty_handed: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--steps", "equip:%s" % [sword]]))
	assert_string_contains(ctx_error(empty_handed), sword,
		"没预置就装不上（ledger 对「未持有就装备」是 fail-loud）—— 这一条同时说明那一步真经过了 ledger")
	assert_push_error("LtLootLedger.equip")


## `equip` 那一步走的是 `LtLootLedger.equip` 而**不是**「往 equipped 里写一个 id」，故装备的属性
## 会真进那一场战斗（同 `--equip` 那条既有断言的理由，只是换成 steps 这条路）。
func test_an_equip_step_reaches_the_battle_the_same_way_the_flag_does() -> void:
	var sword := _a_positive_attack_item_id()
	var bare: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "battle", "--out", "a.png", "--world-encounter", AMBUSH_ENC]))
	var armed: Dictionary = RUNNER.context_for(RUNNER.parse_args(
		["--screen", "battle", "--out", "a.png", "--world-encounter", AMBUSH_ENC,
		"--owned", sword, "--steps", "equip:%s" % [sword]]))
	assert_eq(ctx_error(bare), "", "前提：空手那一场装配得出来")
	assert_eq(ctx_error(armed), "", "前提：带装备那一场装配得出来")
	assert_gt(_player_attack_of(armed["setup"]), _player_attack_of(bare["setup"]),
		"经 steps 装上的兵器须真进那一场（走的是 LtBuildAssembler.augment 那条投影）")


# ---------- AN1：`--scroll-to`（把折叠线以下的东西滚进画面） ----------
#
# **病灶是量出来的，不是设想的**（AN1，2026-08-02）：世界屏内容恒高于滚动区（新游戏 488px /
# 满目录 1204px，而滚动区只画 328px），而本工具此前**一个渲染侧动作都没有** —— `STEP_ENTRIES`
# 那八个（equip / unequip / consume / learn / build / rally / travel / battle）全是结算动作。
# 后果逐张核过：`reports/shots/` 的 11 张世界屏 + `world_decisions.gif` 的 7 帧里，
# **7 件留档的描述写着图里其实没有的句子**，无一例外全在折叠线以下那一截。最彻底的一件是
# `z4_world_equip_downgrade.png`：它整条配方要证的那句「同一把老铁剑，这里写 `攻 38→32`」
# **就不在那张图里** —— 而在此之前，没有任何一道门看得见这件事（门看的是 context 键集与 state，
# 而这一类错的形状恰恰是「键一个不少、state 完全正确、只是画面被裁了」）。
#
# **本节这几条门守的不是「滚动函数写对没有」，是「配方里那个前缀今天还指着那颗按钮」** ——
# 因为前一种改坏了会红在别处，而后一种改坏了只会让三个月后有人对着一张图说一句图里没有的话。


func test_parses_scroll_to_flag() -> void:
	var s := RUNNER.parse_args(["--screen", "world", "--out", "a.png", "--scroll-to", "  配上 青锋软剑 "])
	assert_eq(String(s["error"]), "", "不该有错")
	assert_eq(String(s["scroll_to"]), "配上 青锋软剑", "两端空白顺手 strip（同 --owned 那几张单子）")


func test_scroll_to_defaults_to_unset() -> void:
	assert_eq(String(RUNNER.parse_args(["--screen", "world", "--out", "a.png"])["scroll_to"]), "",
		"不给 = 不滚 —— 这条默认路径就是既有十张世界屏留档走的那条，一位都不能变")


func test_parses_preview_build_and_rejects_silent_misapplication() -> void:
	var parsed := RUNNER.parse_args([
		"--screen", "world", "--out", "a.png", "--preview-build", " npc.qinghe.chen_yu.control ",
	])
	assert_eq(String(parsed["error"]), "")
	assert_eq(String(parsed["preview_build"]), "npc.qinghe.chen_yu.control")
	assert_eq(String(RUNNER.parse_args(["--screen", "world", "--out", "a.png"])["preview_build"]), "")
	assert_string_contains(String(RUNNER.parse_args([
		"--screen", "menu", "--out", "a.png", "--preview-build", "x",
	])["error"]), "--preview-build")
	assert_eq(String(RUNNER.parse_args([
		"--screen", "world", "--out", "a.png", "--preview-build", "x", "--scroll-to", "属性证据",
	])["error"]), "", "preview 可复用 scroll-to 滚自己的内层事实页")
	assert_string_contains(String(RUNNER.parse_args([
		"--screen", "world", "--out", "a.png", "--preview-build", "x", "--scroll-to", "属性证据",
		"--frames", str(RUNNER.PREVIEW_SCROLL_FRAME),
	])["error"]), "--frames")


func test_preview_build_opens_the_real_product_modal_by_exact_id() -> void:
	var screen := _mount_world_from_args(["--screen", "world", "--out", "a.png"], "preview-build")
	var id := "npc.qinghe.chen_yu.control"
	assert_eq(RUNNER.open_build_preview(screen, id), "")
	assert_true((screen.get_node("%BuildPreviewOverlay") as Control).visible)
	assert_true((screen.get_node("%BuildPreviewHeader") as Label).text.contains(
		String(SkeletonBattleLog.BUILD_NAME[id])))
	assert_false((screen.get_node("%BuildPreviewElements") as Label).text.contains(
		String(SkeletonBattleLog.ELEMENT_TEXT["thunder"])),
		"runner opens the same DTO-driven neutral control page as the product")
	var elements := screen.get_node("%BuildPreviewElements") as Control
	assert_eq(RUNNER.scroll_of(elements), screen.get_node("%BuildPreviewScroll"),
		"the modal attribute page belongs to the real inner scroll, not the world scroll")
	assert_eq(RUNNER.scroll_into_view(elements), "", "existing scroll helper targets the modal's real inner scroll")
	# Hidden -> visible nested containers need a real process-frame before wrapped-label geometry converges.
	# Do not forge that lifecycle with `_force_layout`: the runner's capture-time landing guard covers the
	# post-frame result, and `reports/raw/r10_08/visual/build_control_elements.png` is the process-level proof.
	var unknown := _mount_world_from_args(["--screen", "world", "--out", "a.png"], "preview-missing")
	var error := RUNNER.open_build_preview(unknown, "npc.does.not.exist")
	assert_string_contains(error, "命中 0")
	assert_false((unknown.get_node("%BuildPreviewOverlay") as Control).visible,
		"unknown id fails before producing a normal-looking unrelated modal")


## 空串是**每一颗**按钮的前缀：不挡的话它会一路走到「命中 N 个」那句报错，而那句话对一个
## 只是漏了引号的人毫无指向（同 `--owned ""` 那条的理由）。
func test_rejects_empty_scroll_to() -> void:
	assert_string_contains(String(RUNNER.parse_args(
		["--screen", "world", "--out", "a.png", "--scroll-to", "   "])["error"]), "--scroll-to")


## `--frames` 不大于滚动发起的那一帧 = 图在滚动之前就存了 → 一张**没滚到、构图完全正常**的图，
## 而请求里那个 `--scroll-to` 一个字都没被消费。同 G5 与 `SCREEN_FLAGS` 杀的那个形状，故挡在参数层。
func test_scroll_to_needs_frames_that_outlive_the_scroll() -> void:
	var err := String(RUNNER.parse_args(["--screen", "world", "--out", "a.png",
		"--scroll-to", "配上", "--frames", str(RUNNER.SCROLL_TO_FRAME)])["error"])
	assert_string_contains(err, "--scroll-to")
	assert_string_contains(err, "--frames", "报错要指出是哪个参数不够")
	assert_eq(String(RUNNER.parse_args(["--screen", "world", "--out", "a.png",
		"--scroll-to", "配上", "--frames", str(RUNNER.SCROLL_TO_FRAME + 1)])["error"]), "",
		"刚好多一帧就该放行（防「一律禁掉」的过修）")
	assert_gt(RUNNER.DEFAULT_FRAMES, RUNNER.SCROLL_TO_FRAME,
		"默认帧数必须够用，否则每一条配方都得手写 --frames")


## 适用性表 drift（同 `--after-battle` / `--steps` 那两条），**而这一条多守一件事**：
## 「只登记给 world」不是随手划的范围，是「**全 lab 只有世界屏有 ScrollContainer**」这个事实的推论 ——
## 这里拿三份 .tscn 实测那个事实，而不是抄一句注释。哪天战斗屏也包进滚动区，本条会红着说去登记它。
func test_scroll_to_is_registered_for_the_only_screen_that_can_scroll() -> void:
	for id in SkeletonScreen.SCREEN_IDS:
		var screen: Node = (SkeletonMain.SCREENS[id] as PackedScene).instantiate()
		var has_scroll: bool = _has_scroll_container(screen)
		screen.free()
		assert_eq((RUNNER.SCREEN_FLAGS[id] as Array).has("--scroll-to"), has_scroll,
			"屏 '%s' 实测 %s ScrollContainer，故它 %s 登记 --scroll-to" % [
				id, "有" if has_scroll else "没有", "该" if has_scroll else "不该"])
		if not has_scroll:
			assert_string_contains(String(RUNNER.parse_args(
				["--screen", id, "--out", "a.png", "--scroll-to", "返回"])["error"]), "--scroll-to",
				"'%s' 屏不消费它，给了要 fail-loud（否则产一张没消费请求的正常图）" % [id])


func test_scroll_target_takes_the_single_hit() -> void:
	var pick := RUNNER.scroll_target("配上 青锋",
		["行装", "配上 老铁剑 · 属性不变", "配上 青锋软剑 · 攻 32→34"])
	assert_eq(String(pick["error"]), "", "唯一命中不该有错")
	assert_eq(int(pick["index"]), 2, "要指到命中的那一个")


func test_scroll_target_refuses_a_prefix_that_matches_nothing() -> void:
	var pick := RUNNER.scroll_target("配上 不存在的剑", ["行装", "配上 老铁剑 · 属性不变"])
	assert_eq(int(pick["index"]), -1, "一个都没命中就一张图都不产")
	assert_string_contains(String(pick["error"]), "配上 老铁剑 · 属性不变",
		"报错要把屏上**实际**有的文案原样列出来 —— 差一个字（全角/半角）时那是唯一能定位到人的信息")


## **≥2 命中必须红，而不是「取第一个」**：取第一个会产出一张**滚到了另一颗按钮上、构图完全正常**的图。
## 它与「0 命中」是同一条判据的两半，缺一半就留一个静默降级口（G5 反复在杀的那个形状）。
func test_scroll_target_refuses_an_ambiguous_prefix() -> void:
	var pick := RUNNER.scroll_target("配上 ", ["配上 老铁剑 · 属性不变", "配上 青锋软剑 · 攻 32→34"])
	assert_eq(int(pick["index"]), -1, "说不清要哪一颗就一张图都不产")
	var err := String(pick["error"])
	assert_string_contains(err, "配上 老铁剑 · 属性不变")
	assert_string_contains(err, "配上 青锋软剑 · 攻 32→34", "两颗都要列出来，否则人不知道该把前缀写多长")


## **三张配方截图的全部前提，逐条会独立地红**（`SCROLL_SHOTS` 那张表就是 RECIPES.md 里那三条命令）：
##   ① 配方里那个前缀在这一屏上**唯一**命中一个可见节点（不是 0 个、不是 2 个）；
##   ② 那个节点上真的写着这张图要证的那句话（`says`）；
##   ③ 同配方执行滚动并排版落地后，目标整个落在管理页视口内。
##
## ③ 那一条配一个**绝对锚**（640px 画面扣除有框行装抽屉左右各 12px，滚动区宽须正好 616px），理由是 AK1 §六.3 那次教训：
## 只写「高 > 0 / 差 8px」这类相对前提，在**没排到位**的屏上会一起通过 —— 那时每个数都是退化值，
## 两个退化值之间的关系照样成立。
func test_every_new_recipe_aims_at_one_visible_button_on_the_inventory_tab() -> void:
	for entry in SCROLL_SHOTS:
		var shot: Dictionary = entry
		var name: String = String(shot["name"])
		var screen := _mount_world_from_args(shot["argv"] as Array, name)
		screen.call("_set_active_tab", 2)
		_force_layout(screen)
		var scroll := screen.get_node("%Scroll") as ScrollContainer
		assert_almost_eq(scroll.get_global_rect().size.x, 616.0, 0.5,
			"[%s] 有框行装抽屉的滚动视口宽须为 616px" % [name])
		assert_gt(scroll.get_global_rect().size.y, 0.0, "[%s] 前提：滚动区得真有高度" % [name])

		var pick: Dictionary = RUNNER.scroll_target(String(shot["prefix"]), _texts_of(screen))
		assert_eq(String(pick["error"]), "", "[%s] ① 配方里那个前缀须唯一命中一个可见节点" % [name])
		if not String(pick["error"]).is_empty():
			continue
		var target: Control = RUNNER.texted_controls(screen)[int(pick["index"])]
		assert_string_contains(String(target.get("text")), String(shot["says"]),
			"[%s] ② 这张图要证的那句话必须真的印在那个节点上" % [name])
		assert_eq(RUNNER.scroll_into_view(target), "",
			"[%s] 同配方 --scroll-to 请求须交给真实滚动区" % [name])
		_force_layout(screen)
		assert_eq(RUNNER.landing_error(target), "",
			"[%s] ③ 同配方滚动落地后，这个目标须整个在视口内" % [name])


## **机制本身**：`--scroll-to` 仍可安全定位独立行装页的目标；在精简后的页面里
## 它可能已经可见，但调用后必须仍完整落在视口内。
func test_scrolling_to_a_tab_target_keeps_it_inside_the_frame() -> void:
	var screen := _mount_world_from_args(SWAP_SHOT_ARGV, "swap")
	screen.call("_set_active_tab", 2)
	_force_layout(screen)
	var pick: Dictionary = RUNNER.scroll_target(SWAP_SHOT_PREFIX, _texts_of(screen))
	assert_eq(String(pick["error"]), "", "前提：那颗按钮在这一屏上且唯一")
	if not String(pick["error"]).is_empty():
		return
	var target: Control = RUNNER.texted_controls(screen)[int(pick["index"])]
	assert_eq(RUNNER.scroll_into_view(target), "", "它在滚动区里，滚动请求该发得出去")
	# `ensure_control_visible` 只写滚动值，子节点 rect 要到下一次排版才更新（同 shot_runner 把落点
	# 校验放到存盘前那一刻的理由）。
	_force_layout(screen)
	assert_eq(RUNNER.landing_error(target), "",
		"定位后它必须整个落在滚动区里")


## **隐藏节点不是合法目标**，而这个洞是实跑第一版时抓到的、不是想出来的：世界屏的 `%Rally`
## 「勉强起身」在没倒下的局面上 `visible = false`，而它的 `text` 一直在。收了它 =
## `--scroll-to 勉强起身` 会命中一个**画面上不存在的节点**，滚过去、落点校验也过，
## 最后产出一张「构图正常、而请求的那颗按钮不在里面」的图 —— 正是本棒在 RECIPES.md 里查出 7 处的那个病。
func test_a_hidden_button_is_never_a_scroll_target() -> void:
	var screen := _mount_world_from_args(SWAP_SHOT_ARGV, "swap")
	var rally := screen.get_node("%Rally") as Button
	assert_false(rally.visible, "前提：这一局玩家没倒下，故「勉强起身」这一颗是隐藏的")
	assert_ne(String(rally.text), "", "前提：它隐藏着，但 text 一直在 —— 那正是这个洞的形状")
	assert_false(_texts_of(screen).has(String(rally.text)),
		"隐藏节点不该出现在可滚目标里（它按定义就不在图里）")


# ---------- AN1 测试助手 ----------

## 一屏的设计尺寸（project.godot 的 `window/size/viewport_*`；`check_project.py` 另有一道门守它）。
const WORLD_VIEW_W: int = 640
const WORLD_VIEW_H: int = 360
const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")

## `reports/shots/RECIPES.md` 里 AN1 那三条命令，**逐字**（只去掉 `--out`，它不影响装配与布局）。
## **这张表就是配方与门之间那条线**：谁改了按钮文案、谁挪了区块顺序、谁把某件内容删了，
## 先红的是这里 —— 而不是三个月后有人对着一张图说一句图里没有的话。
const SCROLL_SHOTS := [
	{
		"name": "an1_world_swap_costs_a_perk_in_frame",
		"argv": ["--screen", "world", "--out", "a.png",
			"--equip", "item.weapon.old_iron_sword", "--owned", "item.weapon.qingfeng_ruan_jian"],
		"prefix": "配上 青锋软剑", "says": "失去词条",
	},
	{
		"name": "an1_world_looted_manual_can_be_learned",
		"argv": ["--screen", "world", "--out", "a.png", "--seed", "6",
			"--after-battle", "enc.qinghe.temple_scavenger", "--owned", "item.consumable.huipo_dan"],
		"prefix": "参悟 吸魂掌谱", "says": "参悟",
	},
	{
		"name": "an1_world_same_sword_reads_38_to_32",
		"argv": ["--screen", "world", "--out", "a.png", "--seed", "6",
			"--equip", "item.weapon.liufeng_dao", "--owned", "item.weapon.old_iron_sword"],
		"prefix": "配上 老铁剑", "says": "攻 38→32",
	},
]

## 第一条配方的 argv 与前缀（另外两条门单独引用它，省得再抄一遍）。
const SWAP_SHOT_ARGV := ["--screen", "world", "--out", "a.png",
	"--equip", "item.weapon.old_iron_sword", "--owned", "item.weapon.qingfeng_ruan_jian"]
const SWAP_SHOT_PREFIX := "配上 青锋软剑"


## 一条**配方的 argv** → 一屏排好版的真世界屏。**入口是 `RUNNER.context_for`**，不是另拼一份 context：
## 这样门量到的那颗按钮就是那条命令截出来的那一颗，两者物理上不可能分叉（D3）。
##
## **为什么这里也有一份挂载代码**（`test_world_screen` 有它自己的一份）：两份量的是两件事 ——
## 那份量「这一屏放不放得下」，这份量「本工具的 `--scroll-to` 够不够得着」。跨文件共享要造一层基类，
## 而本仓的测试从不这么做；复制十行挂载代码比造一层继承便宜。两处的**判据**逐字相同，理由也相同：
##   · SubViewport 钉死 640×360：屏根锚定满屏，挂在 GUT 树上量到的是「GUT 那棵树碰巧多大」（D2）；
##   · 排两遍版：`%BuildBox` 是 HFlowContainer，最小高依赖自己的宽 —— 第一遍它的高是 **0**，
##     而**一个高度为 0 的容器永远在折叠线以上**（X1 那道坐标门第一次跑就是绿的，量到的正是那个退化值）。
func _mount_world_from_args(argv: Array, what: String) -> SkeletonWorldScreen:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(argv))
	assert_eq(ctx_error(ctx), "", "[%s] 前提：这条配方装得出来" % [what])
	var vp := SubViewport.new()
	vp.size = Vector2i(WORLD_VIEW_W, WORLD_VIEW_H)
	vp.disable_3d = true
	add_child_autofree(vp)   # 屏是它的子节点，随它一起释放
	var screen: SkeletonWorldScreen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(ctx)
	vp.add_child(screen)     # add_child 同步触发 _ready → 各区按钮当场建好
	_force_layout(screen)
	return screen


## 屏上（当前可见的）每一串文案，顺序同 `RUNNER.texted_controls`。
func _texts_of(screen: Node) -> Array:
	var out: Array = []
	for n in RUNNER.texted_controls(screen):
		out.append(String((n as Control).get("text")))
	return out


## 子树里有没有 ScrollContainer（`--scroll-to` 该不该登记给这一屏的**实测**依据）。
func _has_scroll_container(node: Node) -> bool:
	if node is ScrollContainer:
		return true
	for c in node.get_children():
		if _has_scroll_container(c):
			return true
	return false


## 把容器树**同步**排两遍版（不 await —— GUT 的 push_error 归属在 await 挂起期间不隔离，
## 会让本文件单跑绿、全量红；同 `test_world_screen._force_layout` 的病历）。两遍的理由见 `_mount_world_from_args`。
func _force_layout(node: Node) -> void:
	_sort_pass(node)
	_sort_pass(node)


func _sort_pass(node: Node) -> void:
	if node is Container:
		node.notification(Container.NOTIFICATION_SORT_CHILDREN)
	for c in node.get_children():
		_sort_pass(c)


# ---------- W1-gif 测试助手 ----------

## 这一组比对用的 run seed 与目的地。**刻意不是缺省值**：缺省那一局已被上面一大批断言当基线用，
## 换一个数才能看出「`--steps` 真的吃了 `--seed`」。
const STEP_SEED := 6
const STEP_TILE := "tile.qinghe.bamboo_road"


## 候选表里字典序第一套**未解锁**的 build（同 `_an_equippable_id` 的不硬编码纪律：
## G1 的门限表会变，写死 id 一改内容就红）。
static func _a_locked_build_id() -> String:
	var fresh: Dictionary = SkeletonGameState.new_game()
	for id in SkeletonGameState.BUILD_CHOICES:
		if not SkeletonGameState.is_build_unlocked(fresh, String(id)):
			return String(id)
	return ""


## 把本次断言里**故意触发**的一批 push_error 全部消费掉（GUT 对未消费的 push_error 打红）。
## 走的是 GUT 自己文档里那条批量消费写法（`get_errors()` → `handled = true`）。
##
## **逐条 `assert_push_error` 在这几处不可行**：`move_to` 的 bail 与 `_apply_step` 的覆盖圈会连带
## 下层若干条（TravelResolver / ledger / Reducer 各自一条），条数随内容与实现变化 ——
## 钉死条数只会得到一条动辄假红的门，而**会随机变红的门会训练所有人忽略它**（同 `set_run_seed` 那条注释）。
func _drain_push_errors() -> void:
	for e in get_errors():
		e.handled = true


## 剥掉行注释后的源码行（`#` 之前那一段）。类注释里大量提到这些标识符，不剥就自我误报。
## 同 `test_loop_sim._code_lines`。
func _code_lines(path: String) -> Array:
	var out: Array = []
	for raw in FileAccess.get_file_as_string(path).split("\n"):
		out.append(String(raw).split("#")[0])
	return out


# ---------- D-5 测试助手 ----------

## 截图配方用的那场出行遭遇（出清河镇的必经之路；**Z-3 起它不再是死亡制造器** —— 重制之后默认
## `next_seed` 那一场玩家带伤活着走出来，力竭/死局两张图改由 `SPENT.KILLS_A_FRESH_PLAYER` 摆）。
const AMBUSH_ENC := "enc.qinghe.bamboo_ambush"

## **玩家带伤活着走出那场埋伏**的 run seed（同 `test_skeleton_main.SURVIVED_AMBUSH_SEED`，
## D-2R 挑的那个、Z-3 重挑的那个：旧值 6 在重制后的终局是**满血 120**，摆不出「带伤」）。
## D-17c 起 `--seed` 就是本局的 run seed，故它同时是首战的种子 —— 于是 `--seed 7 --after-battle <埋伏>`
## 摆得出「带伤但还动得了」那一屏（实测终局 hp 50；此前 `--seed` 换不掉首战，只有一种结局截得到）。
const SURVIVED_AMBUSH_SEED := 7

## 截图配方用的那瓶药（`consume_effects.hp > 0`，「服药方可再行」那一档的来源）。
const MEDICINE_ITEM := "item.consumable.jinchuang_yao"


## 目录里字典序第一本**能解锁某套 build** 的秘籍 id（同 D3 的助手：不硬编码具体 item id）。
static func _a_build_unlocking_manual_id() -> String:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var item: LtItemDef = defs[id]
		if item.item_type == LtItemDef.MANUAL_TYPE \
				and SkeletonGameState.BUILD_UNLOCK_SKILL.values().has(item.learn_skill_id):
			return String(id)
	return ""


## 该秘籍解锁的那套 build 的 loadout_id（`_a_build_unlocking_manual_id` 保证找得到）。
static func _build_for_manual(manual_id: String) -> String:
	var item: LtItemDef = SkeletonGameState.load_item_defs()[manual_id]
	for build_id in SkeletonGameState.BUILD_UNLOCK_SKILL:
		if String(SkeletonGameState.BUILD_UNLOCK_SKILL[build_id]) == item.learn_skill_id:
			return String(build_id)
	return ""


## `builds` 表里 `unlocked` 为真的那些 id。
static func _unlocked(builds: Array) -> Array:
	var out: Array = []
	for b in builds:
		if bool((b as Dictionary).get("unlocked", false)):
			out.append(String((b as Dictionary)["id"]))
	return out


## ctx 的失败哨兵（空串 = 成功）。
static func ctx_error(ctx: Dictionary) -> String:
	return String(ctx.get(RUNNER.CONTEXT_ERROR, ""))


## 行囊里一共有几件（`inventory.owned` 是 `{item_id: 计数}`，故要把计数加起来而不是数键）。
static func _owned_total(state: Dictionary) -> int:
	var owned: Dictionary = ((state.get("inventory", {}) as Dictionary).get("owned", {}) as Dictionary)
	if LtInventoryV2.is_valid(state.get(SkeletonGameState.INVENTORY_KEY)):
		owned = LtInventoryV2.counts_projection(state[SkeletonGameState.INVENTORY_KEY])
	var n: int = 0
	for k in owned:
		n += int(owned[k])
	return n


## 起一份**真 Main** 并开一局（注入 run seed 与测试存档目录，两者都须在 `add_child` 之前，
## 同 `test_skeleton_main._boot_with_run_seed`）。停在清河镇，`game_state()` 即那一局的起点。
func _boot_runtime(run_seed: int) -> SkeletonMain:
	_wipe_test_saves()
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(run_seed)
	add_child_autofree(main)
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var expected: Dictionary = _expected_current_rich_town(SkeletonGameState.new_hex_game(run_seed))
	assert_true(SkeletonGameState.is_valid(expected), "the production factory must create a complete valid run")
	assert_eq(main.game_state(), expected, "actual NewGame mounts the complete seeded production factory")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), expected,
		"the runtime battle fixture must begin from the complete durable NewGame image")
	return main


## 清掉测试存档（`_enter_world_battle` 结尾会 `_persist`；不清等于把垃圾留在 user:// 里）。
func _wipe_test_saves() -> void:
	var abs_dir := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(abs_dir):
		return
	var da := DirAccess.open(abs_dir)
	if da == null:
		return
	for f in da.get_files():
		da.remove(f)
	DirAccess.remove_absolute(abs_dir)


# ---------- AQ1（2026-08-02）：演示 gif「讲的是哪一场」第一次被一道会红的门钉住 ----------
#
# 🔺 **绑定的真实缺陷**（EXEC_PLAN「新增一道门之前，先绑定一个真实发生过、且影响过玩家体验的缺陷类别」）：
#   **哪一次**：`246f68f`（Y2，2026-08-01 09:13，combat_lab）给 `six_doors_catcher.json` 挂上
#   `passive_id: mindlaw.xunfeng_jue` —— 捕快从此每回合起手给**自己**叠「甲隙」（穿甲爬坡）。
#   **现象**：`reports/demo/pursuit.gif` 从那一刻起**与它自己的配方对不上**。仓库里那支拍的是一场
#   捕快没有穿甲爬坡的仗；同一条 `python tools/make_demo_gif.py --demo pursuit` 今天跑出来是另一场。
#   **玩家/读者看到什么**：这支 gif 在 `README.md:29`（中）与 `:783`（英）各内嵌一次，是本仓对外
#   展示战斗长什么样的两张图之一 —— 它展示了一场**今天的游戏里不会发生的战斗**，而九道门一道都没红。
#   **归因是二分跑出来的，不是 `git log -S` 推的**（AQ1 §A-2）：一次性 worktree 在 `366464b`（Y2 的父）
#   跑同一条配方 → 与仓库原件 **4/4 逐字节相同**；在 `246f68f` 跑 → **0/4**，且那 4 帧与今天 HEAD
#   跑出来的**逐位相同** ⇒ 其间三十余次提交（含 7 次动 `battle_log.gd`）一个字节都没再动过它。
#
# **为什么钉的是 `render_lines` 的产物，而不是 setup 里那个 id** —— **这一条被变异钉纠正过一次，
# 纠正的是我自己写在这里的上一版**：我原以为「钉 id 的门只是分辨力差一点」。M5 实测不是：
#   `context_for` 交给战斗屏的那份 setup 里**根本没有 `xunfeng_jue` 这个串** —— 敌方单位上只有
#   `loadout_id: "npc.qinghe.six_doors_catcher"` 与 `skills: []`，心法/招式要到 `BattleSim` 里才展开；
#   而那个 `loadout_id` 在 Y2 前后**逐字未变**（Y2 改的是那份 loadout 文件的内容，不是它的名字）
#   ⇒ **skeleton 侧任何「钉 id」的门对 Y2 是全盲的，不是分辨力差一点。**
#   这一格能看见 Y2 的观测面**只有结算出来的那份 report**，而 gif 里看得见的正是它渲染出来的那几行字。
# **M2 管的是另一半**：只改渲染串 `UI["passive"]`（内容一个字节不动）→ 本门红（297/298）。
#   ⇒ 本门断言的是**屏印出来的那句话**，不是「我调用过渲染器」。
#
# **两条断言刻意拆开，因为它们的分辨力不同，而这一点本身是本棒的读数**：
#   结果那一行（`脱离 · 5 回合 · 我方 1/1 存活 · 敌方 2/3 存活`）在 Y2 前后**逐字未变**
#   ⇒ **只钉结果行的门会整个漏掉 Y2**（M1 实测：撤掉 Y2 的那一行 JSON，结果行那条绿、爬坡那条红）。
#   留着结果行不是为了抓 Y2，是因为 `reports/shots/RECIPES.md` 的 AQ-1 一节写了这句话，
#   而本仓的病史恰恰是「写下的句子从来没有门」。

## `--demo pursuit` 那条配方的 argv。**这是一份抄件**，源是 `tools/make_demo_gif.py` 的
## `DEMOS["pursuit"]`（mode=beats · screen=battle · extra=`--world-encounter enc.qinghe.six_doors_pursuit`
## · 配方未写 seed ⇒ 取 `DEFAULT_SEED` = 1）。`--out` 是 `parse_args` 的必填项，逐帧路径由脚本填，
## 与战报无关；`--beat` 也不进来 —— 它只挑渲染哪一拍，一个战报字段都不改。
## ⚠️ **抄件会与源漂开，而两边都不会红** —— 故下面第三条门去读 `tools/make_demo_gif.py` 本身
## 核那条配方今天还指不指着同一个 enc（**只读**；`tools/**` 本棒零字节）。
const PURSUIT_DEMO_ARGV := ["--screen", "battle", "--seed", "1", "--out", "C:/x/a.png",
	"--world-encounter", "enc.qinghe.six_doors_pursuit"]

## Y2 之后这一场里那两句新的字（**抄的是机器印出来的那一行**，不是我从截图上认出来的 ——
## 实测截图里 `六扇门追捕·三面围缉` 看着像有空格，而渲染出来的串里没有）。
const PURSUIT_RAMP_TRIGGER := "「寻缝诀」发动（回合起）"
const PURSUIT_RAMP_STACK := "中「甲隙」"


## 把 `PURSUIT_DEMO_ARGV` 那条配方装配 + 结算 + **按屏自己那条渲染路径**转成行文本。
## 走 `SkeletonBattleLog.render_lines`（`battle_screen.gd:136` 调的就是它），本文件不复算一份 ——
## 复算一份就是 D3 病灶：两份抄件会一起停在旧版本上、一起全绿。
func _pursuit_demo_lines() -> PackedStringArray:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(PURSUIT_DEMO_ARGV))
	assert_eq(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "",
		"前提：`--demo pursuit` 那条配方今天装配得出来")
	var setup: EncounterSetup = EncounterSetup.from_dict(ctx.get("setup", {}))
	assert_not_null(setup, "前提：那份 setup round-trip 得回来")
	var lines: Array[Dictionary] = SkeletonBattleLog.render_lines(
		ctx.get("report", {}), setup, BattleAssembler.load_libs(),
		BattleAssembler.load_arena(setup.topology_id))
	var out: PackedStringArray = []
	for l in lines:
		out.append(String((l as Dictionary)["text"]))
	# **反空转前提**：战报空/带 error 时 `render_lines` 只回**一行**，那时下面每一条「须包含 X」
	# 都会照常红 —— 但红字会说成「内容改了」。这一条让红字先说清是**战报根本没了**。
	assert_gt(out.size(), 40,
		"前提：这一场今天仍是一份非空战报（空/错战报时 render_lines 只回 1 行，实测 52 行）")
	return out


## **结果那一行** —— `reports/shots/RECIPES.md` 的 AQ-1 一节抄的就是这一句。
## ⚠️ **它抓不到 Y2**（分辨力照实写在段首）：Y2 改的是过程，不是结局。
func test_the_pursuit_demo_still_ends_the_way_recipes_says_it_does() -> void:
	assert_has(_pursuit_demo_lines(), "脱离 · 5 回合 · 我方 1/1 存活 · 敌方 2/3 存活",
		"RECIPES 的 AQ-1 一节写着这支 gif 每一帧抬头都印着这一句；它变了 = 那一节在说图里没有的话")


## **抓住 Y2 的是这一条**：捕快的穿甲爬坡在 Y2 之前一个字都不存在。
## 三条断言分别管三件事：这门心法今天还发动 · 「甲隙」今天还叠得上 · **它今天还在爬**
## （只断言「叠上了」的话，把 `max_stacks` 改成 1 这道门照样全绿）。
func test_the_pursuit_demo_shows_the_armour_ramp_that_replaced_the_archived_fight() -> void:
	var lines := _pursuit_demo_lines()
	var fired := 0
	var stacked := 0
	for t in lines:
		if t.contains(PURSUIT_RAMP_TRIGGER):
			fired += 1
		if t.contains(PURSUIT_RAMP_STACK):
			stacked += 1
	assert_gt(fired, 0, "这支 gif 今天的画面里有『%s』；它没了 = gif 讲的又不是这场仗了" % [PURSUIT_RAMP_TRIGGER])
	assert_gt(stacked, 0, "『%s』须真的挂上（`mindlaw.xunfeng_jue` 的全部可见后果）" % [PURSUIT_RAMP_STACK])
	var ramps := false
	for t in lines:
		if t.contains("%s3 层" % [PURSUIT_RAMP_STACK]):
			ramps = true
	assert_true(ramps, "爬坡要**真的在爬**：第 3 回合须叠到 3 层（只钉『叠上了』时，max_stacks=1 照样全绿）")


## **那份抄件今天还指着同一场仗吗** —— 只读 `tools/make_demo_gif.py`，不改它一个字节。
## 病灶形状同 D3：上面那串 argv 是抄的，源改了而抄件不动时，**两边都不会红**。
func test_the_demo_recipe_still_points_at_the_encounter_this_file_pins() -> void:
	var path: String = ProjectSettings.globalize_path("res://").path_join(
		"../tools/make_demo_gif.py").simplify_path()
	assert_true(FileAccess.file_exists(path), "前提：找得到配方源 %s" % [path])
	var src: String = FileAccess.get_file_as_string(path)
	var start: int = src.find("\"pursuit\"")
	assert_gt(start, -1, "前提：DEMOS 里仍有一条名为 pursuit 的配方")
	var stop: int = src.find("\"world_decisions\"", start)
	assert_gt(stop, start, "前提：pursuit 那一条之后仍是 world_decisions（用它当块尾）")
	assert_string_contains(src.substr(start, stop - start), "enc.qinghe.six_doors_pursuit",
		"`--demo pursuit` 若改指别的 enc，本文件上面那份 argv 就成了一份没人消费的抄件")


## **取帧窗口与这场仗的长度之间，此前没有任何一处记着关系** —— 而 AQ1 量出它们差一拍。
##
## 🔺 **绑定的真实缺陷**：`tools/make_demo_gif.py` 的 `DEMOS["pursuit"]["beats"] = 24`，注释写着
##   「24 = 这一场**实际只有 24 拍**（beat 0..23）」，依据是 D-5 实测的
##   「`--beat 24/25/30/35` 四张 sha256 完全相同、`--beat 23` 不同」。
##   **测量是对的，从它推出的那句话差一拍**：`battle_screen._apply_beats_up_to` 是
##   `last = mini(n, _beats.size() - 1)`，故「24/25/30/35 同、23 不同」恰恰说明**末拍下标是 24**。
##   **后果**：这支 gif 的最后一帧是 `kind=turn`（第 5 回合）——**「脱」那一拍从来没进过 gif**，
##   而整条配方的 `desc` 写的是「出行触发 → 围捕 → **脱离**」。AQ1 实测 Y2 之前也是 25 拍
##   （worktree `366464b`：`--beat 23` ≠ `--beat 24` = `--beat 25` = `--beat 30`）⇒ **一直如此**。
## **本门只钉事实、不钉那个错**（不写 `24 < 25` 那种断言 —— 那会让「把配方改对」变成红）：
## 这一场今天是 25 拍且末拍是脱离。它红了 = 取帧窗口要重看，而配方在 `tools/**`。
func test_the_pursuit_demo_fight_is_still_twenty_five_beats_ending_in_the_escape() -> void:
	var ctx: Dictionary = RUNNER.context_for(RUNNER.parse_args(PURSUIT_DEMO_ARGV))
	assert_eq(String(ctx.get(RUNNER.CONTEXT_ERROR, "")), "", "前提：配方装配得出来")
	var setup: EncounterSetup = EncounterSetup.from_dict(ctx.get("setup", {}))
	var beats: Array[Dictionary] = SkeletonBattleView.build_beats(ctx.get("report", {}), setup)
	assert_eq(beats.size(), 25,
		"这一场今天是 25 拍（下标 0..24）。变了 = `reports/demo/pursuit.gif` 的取帧窗口要重看（配方取 24 拍 = 0..23）")
	assert_eq(String((beats[beats.size() - 1] as Dictionary)["kind"]), "escape",
		"末拍须仍是脱离那一拍（gif 的 `desc` 说的就是它，而配方恰好停在它前面一拍）")


# ---------- D3 测试助手 ----------

## 目录里字典序第一件可装备物品的 id。**刻意不硬编码具体 item id**：loot L7/L8 还在增删物品与调表，
## 写死 id 会让别人的内容棒一提交就红（同 S1 立的「测试只写结构性断言」纪律）。
static func _an_equippable_id() -> String:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		if LtItemDef.EQUIPPABLE_TYPES.has((defs[id] as LtItemDef).item_type):
			return String(id)
	return ""


## 目录里字典序第一件**装不上**的物品 id（consumable/manual —— 无 equip_slot，ledger 会 fail-loud）。
## 同上不硬编码：内容棒会增删物品，写死 id 一提交就红。
static func _a_non_equippable_id() -> String:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		if not LtItemDef.EQUIPPABLE_TYPES.has((defs[id] as LtItemDef).item_type):
			return String(id)
	return ""


## 目录里字典序第一件 `stat_mods.attack > 0` 的可装备物品 id（同上，不硬编码）。
static func _a_positive_attack_item_id() -> String:
	var defs: Dictionary = SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	for id in ids:
		var item: LtItemDef = defs[id]
		if LtItemDef.EQUIPPABLE_TYPES.has(item.item_type) and int(item.stat_mods.get("attack", 0)) > 0:
			return String(id)
	return ""


## `[{id, ...}]` → `[id]`（equippables / equipped_rows 两张表共用；空 id 的空槽跳过）。
static func _ids_of(rows: Array) -> Array:
	var out: Array = []
	for r in rows:
		var id: String = String((r as Dictionary).get("id", ""))
		if not id.is_empty():
			out.append(id)
	return out


## 一份 setup dict 里玩家单位挂的 loadout_id（无玩家侧单位 → 空串）。
static func _player_loadout_of(setup: Dictionary) -> String:
	for u in (setup.get("units", []) as Array):
		if String((u as Dictionary)["side"]) == "player":
			return String((u as Dictionary).get("loadout_id", ""))
	return ""


## 一份 setup dict 里玩家单位的 attack（无玩家侧单位 → -1，必然让比较断言红）。
static func _player_attack_of(setup: Dictionary) -> int:
	for u in (setup.get("units", []) as Array):
		if String((u as Dictionary)["side"]) == "player":
			return int((((u as Dictionary)["character"] as Dictionary)["stats"] as Dictionary)["attack"])
	return -1


func _expected_current_rich_town(world: Dictionary) -> Dictionary:
	# Derive the ordinary supported-rich Town entry through public owner plans.
	# This is detached setup; it does not alter old pending/source fixtures.
	var cell := QingheTownLayout.EXTERIOR_SPAWN_CELL
	var pose: Dictionary = world.get("qinghe_town", {}).get("player_local_pose", {
		"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}).duplicate(true)
	var response: Dictionary = SkeletonGameState.plan_enable_civil_response(world, QingheTownLayout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return {}
	var located: Dictionary = SkeletonGameState.plan_set_player_local_pose(response["candidate_state"], QingheTownLayout.life_geometry(), pose)
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return {}
	var pursuit: Dictionary = SkeletonGameState.plan_enable_civil_pursuit(located["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	if not pursuit.get("ok", false): return {}
	var lu: Dictionary = SkeletonGameState.plan_enable_lu_qing_companion(pursuit["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = SkeletonGameState.plan_enable_resident_injury(lu["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})
