extends RefCounted
## **「我需要一个力竭（hp = 0）的 state」这件事在本仓的唯一具名出处。**
##
## **不是测试脚本**（文件名不以 `test_` 开头 → GUT 不收集它，见 `gut.gd:_file_prefix`）；
## 由 `test_skeleton_main.gd` / `test_shot_runner.gd` / `test_game_state.gd` 三份 `preload` 共用。
##
## ---------- 为什么会有这个文件（Z-1 的诊断，`reports/z1_first_step_out_of_town.md` §六）----------
##
## 在它之前，**9 条测试**把「默认 `next_seed = 1` 打 `enc.qinghe.bamboo_ambush` = 阵亡」当作**制造一个
## 力竭 state 的夹具**，用它去测 D-13 力竭闸 / X6 起身 / hp 跨场持久 / 存档与屏读同一份战报。
## **没有一条在测竹林道 —— 它们只是需要一个死人。**
##
## 后果是一条**没人声明过、却有 9 条测试在站岗的隐性约束**：「出清河镇的第一步必须能杀死玩家」。
## 它不在任何 SPEC / CONTRACT / STATUS 里，而任何让第一步变得可活的内容改动都会打红那 9 条，
## 红字说的是「hp 不是 0」——**不是**「你动了死亡制造器」。Z-1 因此把一份已量到有效的内容改动整份还原。
##
## ---------- 这个文件把那件事换成了什么 ----------
##
##   ① `KILLS_A_FRESH_PLAYER` —— 名字说的是**用途**（一场新游戏玩家赢不了的仗），不是叙事身份。
##      调用点读起来是一句自解释的话，而不是「碰巧打了必经之路那一场」。
##   ② `deaths_over_run_seeds()` —— 它**是不是真的还在杀人**，可以被一条断言当场量出来。
##   ③ 守它的那条断言 = `test_skeleton_main.test_the_death_fixture_still_kills_a_fresh_player`。
##      它红的时候，红字点名的是**这个夹具本身**，并附上 `lethality_report()` 给出的现成替补名单。
##
## **它没有变成一道门**（第六轮评审的指令是「下一轮只做内容，不加门/台账/方法论」）：
## 一个具名常量 + 一条普通 GUT 断言，没有新的 `tools/check_*.py`、没有新的登记表、没有新的测试文件
## （新增 `test_*.gd` 会让 `check_docs` 的「61 个测试文件」红在 README 里，而那不在本棒 owns 内）。
##
## ---------- 这个夹具守不住什么（照实写，过度声称比漏检更坏）----------
##
##   · **它仍然指着一份具体内容**（黑风寨巡逻队 → `encounter.qinghe.skirmish_1v3`）。
##     把那一场调软，② 会红，但**它红的是这一条**，不是散落四处的九条 —— 这是本次改动的**全部**收益：
##     从「九条互不相干的测试同时炸，红字各说各的」变成「一条点名夹具的断言炸，红字给替补名单」。
##     **它不等于「这条隐性约束消失了」。** 真正消掉它需要的是「带伤入场」口径下的
##     `EncounterSetup.hp_max`（combat_lab STATUS「下次建议」那条），让夹具可以写成
##     「1 点血入场任意一场真战斗」——那时它依赖的才是伤害公式而不是某一份内容。实测：
##     1 点血入场黑风寨 400/400 死，1 点血入场竹林道只有 356/400（89.00%）—— 后者今天还撑不起夹具。
##   · **它不保证「黑风寨巡逻队永远是死路支线」**。今天它是（唯一邻居是破庙，玩家有权不去），
##     那条性质由 `test_world_encounter_trigger.test_only_the_dead_end_gate_is_a_certainty` 单独守着。

const TRIGGERS_DIR := "res://labs/world_tile_lab/data/encounter_triggers/"

## **一场新游戏满血玩家赢不了的仗。** 谁需要一个死人就用它。
##
## 选它的理由（**用途**，不是叙事）：`enc.qinghe.blackwind_patrol` → `encounter.qinghe.skirmish_1v3`
## 是全世界唯一一处「build 选择本身是通行证」的地方（D-12/D-14），起手 build 打它的实测胜率 0.2%；
## 而且**它是死路支线**（黑风寨山脚的唯一邻居是破庙，玩家有权不去），
## **不承担「每一局的第 1 步」那份设计责任** —— 后者正是竹林道当不了死亡制造器的原因。
##
## 实测（Z-3，2026-07-30，起手 build `npc.qinghe.chen_yu` + `PLAYER_SEED_STATS` 满血 + **零装备**，
## `build_setup` 装配、战斗种子 = run seed，run seed 1..400 各一场互不相同的骰子）：
## **399/400 阵亡（99.75%）**，唯一的幸存者是 run seed 389（终局 hp 29）；
## **前 40 个 run seed 40/40 全阵亡** —— 下面那个探针门限的来源。
const KILLS_A_FRESH_PLAYER := "enc.qinghe.blackwind_patrol"

## 守卫断言的探针规模。40 场（实测 40/40）——够小，全量 GUT 只多约 1 秒；够大，
## 「某一颗 seed 恰好还杀得动」不足以让它蒙混过关。
const PROBE_RUNS: int = 40

## 探针门限：**全中**。刻意不给容差 —— 本夹具要挡的失败模式正是**悄悄变软**，
## 「40 场里有 1 场活下来了」就是那件事的第一个信号，此时消费方那 9 条还没开始零星转红。
const PROBE_MIN_DEATHS: int = PROBE_RUNS


## `enc_id` 这一场，在 run seed `1..runs` 上把**新游戏满血零装备玩家**打到 hp ≤ 0 的场次数。
##
## 走的是消费方同一条装配路径（`SkeletonWorldEncounter.build_setup` + `BattleSim.resolve`，
## 同 `test_game_state._real_outcome`），故它量的就是那 9 条测试真正依赖的那件事，
## 不是另建一份「估算器」（那正是不变量③ 禁止的形状）。
static func deaths_over_run_seeds(enc_id: String, runs: int) -> int:
	var deaths: int = 0
	for i in runs:
		var battle_seed: int = i + 1
		var setup := SkeletonWorldEncounter.build_setup(enc_id, {
			"stats": SkeletonGameState.PLAYER_SEED_STATS.duplicate(),
			"loadout_id": SkeletonGameState.PLAYER_LOADOUT})
		if setup == null:
			return -1      # 装配不出来 —— 比「没杀人」更糟，用一个不可能的计数让断言必红
		var report: Dictionary = BattleSim.resolve(setup, battle_seed)
		if final_player_hp(report) <= 0:
			deaths += 1
	return deaths


## 一份 BattleReport 里玩家侧单位的终局 hp。**读不到就返回一个不可能的正数**而不是 0 ——
## 0 恰好是「读取失败」与「被打空了血」的共同值，拿它当默认等于把两种情况混成一个数
## （D-2R 那一整类缺陷的形状）。返回 999 会让「算作阵亡」不成立，即失败值不满足断言。
static func final_player_hp(report: Dictionary) -> int:
	for u in ((report.get("outcome", {}) as Dictionary).get("units", []) as Array):
		if String((u as Dictionary).get("side", "")) == "player":
			return int((u as Dictionary).get("hp", 999))
	return 999


## **只在守卫断言要红的时候才调。** 把 `data/encounter_triggers/` 里每一个已装配的世界遭遇，
## 用同一台探针量一遍，按杀伤数从高到低列出来 —— 于是红字不只说「夹具死了」，还直接给出替补名单。
## （绿路径不付这份钱：全部候选各 `runs` 场，比守卫本身贵一个数量级。）
static func lethality_report(runs: int) -> String:
	var rows: Array = []
	var da := DirAccess.open(TRIGGERS_DIR)
	if da == null:
		return "（读不到 %s，给不出替补名单）" % [TRIGGERS_DIR]
	var names: Array = []
	for f in da.get_files():
		if String(f).ends_with(".json"):
			names.append("enc.qinghe." + String(f).get_basename())
	names.sort()
	for enc_id in names:
		rows.append([deaths_over_run_seeds(String(enc_id), runs), String(enc_id)])
	rows.sort_custom(func(a, b): return int(a[0]) > int(b[0]) if int(a[0]) != int(b[0]) else String(a[1]) < String(b[1]))
	var out: Array = []
	for r in rows:
		out.append("%s %d/%d" % [String((r as Array)[1]), int((r as Array)[0]), runs])
	return " ｜ ".join(PackedStringArray(out))
