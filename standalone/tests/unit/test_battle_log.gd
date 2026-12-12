extends GutTest
## W0-b 文本战报渲染器单测。`SkeletonBattleLog` 是纯函数（零 Node/零 RNG/不读盘）→ 全部用**合成 report**
## 精确断言，不必跑真战斗。覆盖：
##   1) 头部/结果行；
##   2) 命中行合成（hit+damage 并一行）与 **主数字取 amount 而非 to_hp**（盾全挡时 to_hp=0 → 会渲成「命中 0」）；
##   3) **on_hit_taken 反应的归属**（结算顺位 S2 先于 S8 → 事件流里反应排在它所反应的命中之前，
##      必须扣住再补到该命中之下，否则挂错到上一条行动）——本条是 W0-b 最容易回归的地方；
##   4) rule_fire「这招为什么没放」只渲染玩家侧 + 出招记录取前 3；
##   5) **drift 门**：中文对照表 vs combat_lab 的枚举权威（对方新增枚举 → 战报会显示英文原文 → 本门先红）；
##   6) 坏输入不崩（空 report / error report）+ bbcode 转义；
##   7) 一发真战斗的端到端冒烟（duel_rival = 战斗屏的固定遭遇）。

const ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/duel_rival.json"
const TEMPLE_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/temple_thunder_guard.json"


func _setup() -> EncounterSetup:
	return EncounterSetup.from_dict({
		"id": "encounter.qinghe.x",
		"display_name": "试炼",
		"topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.a", "display_name": "陈羽"}, "loadout_id": "npc.a"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.b", "display_name": "教众"}, "loadout_id": "npc.b"},
		],
	})


func _libs() -> Dictionary:
	return {
		"skills": {"skill.blade.x": SkillDef.from_dict(
			{"id": "skill.blade.x", "school": "external", "action_type": "attack", "display_name": "血刀"})},
		"statuses": {"status.bleed": StatusDef.from_dict({"id": "status.bleed", "display_name": "流血"})},
		"mindlaws": {"mindlaw.t": MindlawDef.from_dict(
			{"id": "mindlaw.t", "trigger": "on_hit_taken", "display_name": "铁布衫"})},
	}


func _report(events: Array, extra: Dictionary = {}) -> Dictionary:
	var r := {
		"schema_version": 1, "encounter_id": "encounter.qinghe.x",
		"topology_id": "topology.arena.standoff", "seed": 7,
		"result": "win", "turns": 2, "objective_result": "success",
		"summary": {"survivors": {"player": 1, "enemy": 0}, "casualties": {"player": 0, "enemy": 1}},
		"events": events,
	}
	for k in extra:
		r[k] = extra[k]
	return r


func _render(events: Array, extra: Dictionary = {}) -> Array[Dictionary]:
	return SkeletonBattleLog.render_lines(_report(events, extra), _setup(), _libs(), null)


## 全部行的文本（断言用）。
func _texts(lines: Array[Dictionary]) -> Array[String]:
	var out: Array[String] = []
	for l in lines:
		out.append(String(l["text"]))
	return out


func _find(lines: Array[Dictionary], needle: String) -> int:
	for i in lines.size():
		if String(lines[i]["text"]).contains(needle):
			return i
	return -1


## 按 kind 数行。**"有没有未放行"要用它而不是搜「未放」子串** —— 归因小结的「全场无未放之招」
## 也含「未放」，用子串断言会假红（首版就是这么写的，被自己的测试抓了）。
func _count_kind(lines: Array[Dictionary], kind: String) -> int:
	var n := 0
	for l in lines:
		if String(l["kind"]) == kind:
			n += 1
	return n


# ---------- 1) 头部 ----------

func test_header_shows_encounter_result_and_tally() -> void:
	var lines := _render([])
	assert_eq(String(lines[0]["text"]), "试炼", "首行须是遭遇名")
	assert_eq(String(lines[0]["kind"]), SkeletonBattleLog.KIND_HEADER)
	assert_true(String(lines[1]["text"]).contains("目标：击败"), "objective 须译成中文")
	assert_true(String(lines[1]["text"]).contains("种子 7"))
	assert_true(String(lines[2]["text"]).contains("胜"), "result 须译成中文")
	assert_true(String(lines[2]["text"]).contains("我方 1/1 存活"))
	assert_true(String(lines[2]["text"]).contains("敌方 0/1 存活"))


# ---------- 2) 命中行 ----------

func test_hit_and_damage_merge_into_one_line() -> void:
	var lines := _render([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 26, "absorbed": 0, "to_hp": 26, "hp_loss": 26, "overkill": 0},
	])
	# 一击 = 一行（不是 hit 一行 + damage 一行）。
	assert_eq(_texts(lines).count("陈羽 · 血刀 → 教众 · 命中 26"), 1)


## 盾全挡下时 to_hp == 0：若主数字取 to_hp 会渲成「命中 0」，读起来像没打中 —— 必须取 amount。
func test_fully_absorbed_hit_shows_amount_not_zero() -> void:
	var lines := _render([
		{"turn": 1, "type": "hit", "actor": "e", "target": "p", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "e", "target": "p", "amount": 20, "absorbed": 20, "to_hp": 0, "hp_loss": 0, "overkill": 0},
	])
	var t := String(lines[_find(lines, "命中")]["text"])
	assert_true(t.contains("命中 20"), "主数字须是这一击打出的 20，得到：%s" % [t])
	assert_true(t.contains("盾挡 20"), "得到：%s" % [t])
	assert_true(t.contains("未伤"), "盾全挡下须写「未伤」而不是「入肉 0」，得到：%s" % [t])
	assert_false(t.contains("命中 0"), "「命中 0」= 读起来像没打中，正是本行要防的，得到：%s" % [t])


func test_partially_absorbed_hit_shows_through_damage() -> void:
	var lines := _render([
		{"turn": 1, "type": "hit", "actor": "e", "target": "p", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "e", "target": "p", "amount": 26, "absorbed": 4, "to_hp": 22, "hp_loss": 22, "overkill": 0},
	])
	assert_eq(String(lines[_find(lines, "命中")]["text"]), "教众 · 血刀 → 陈羽 · 命中 26 · 盾挡 4 · 入肉 22")


func test_miss_line_has_no_damage_numbers() -> void:
	var lines := _render([{"turn": 1, "type": "miss", "actor": "p", "target": "e", "skill": "skill.blade.x"}])
	assert_eq(String(lines[3]["text"]), "陈羽 · 血刀 → 教众 · 未命中")


func test_basic_attack_renders_as_chinese_not_raw_id() -> void:
	var lines := _render([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "basic_attack"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 9, "absorbed": 0, "to_hp": 9, "hp_loss": 9, "overkill": 0},
	])
	assert_true(String(lines[_find(lines, "命中")]["text"]).contains("普攻"))


# ---------- 3) on_hit_taken 反应的归属（W0-b 最易回归处）----------

## 事件流真实顺序（battle_sim：S2 on_hit_taken → S8 hit → S9 damage）：受击方的被动/护盾**先于**
## 它所反应的那次命中出现。直渲会把它们挂到上一条行动下面 → 读者读错归属。
func test_on_hit_taken_reaction_is_regrouped_under_its_own_hit() -> void:
	var lines := _render([
		{"turn": 1, "type": "miss", "actor": "p", "target": "e", "skill": "skill.blade.x"},   # 上一条行动
		{"turn": 1, "type": "passive", "actor": "p", "passive": "mindlaw.t", "event": "on_hit_taken", "fired": true},
		{"turn": 1, "type": "shield", "actor": "p", "amount": 40, "source": "mindlaw.t"},
		{"turn": 1, "type": "hit", "actor": "e", "target": "p", "skill": "skill.blade.x"},    # 反应真正所属的一击
		{"turn": 1, "type": "damage", "actor": "e", "target": "p", "amount": 20, "absorbed": 20, "to_hp": 0, "hp_loss": 0, "overkill": 0},
	])
	var i_miss := _find(lines, "未命中")
	var i_hit := _find(lines, "命中 20")
	var i_passive := _find(lines, "铁布衫")
	var i_shield := _find(lines, "得护盾 40")
	assert_gt(i_passive, i_hit, "被动行须排在它所反应的命中行之后，而不是挂到上一条（未命中）下面")
	assert_gt(i_shield, i_hit, "护盾行同上")
	assert_lt(i_miss, i_hit, "上一条行动仍在前")
	# 且未命中行与被动行之间只隔着那条命中行 —— 即反应没有粘在未命中下面。
	assert_eq(i_hit, i_miss + 1, "未命中之后应紧跟命中行（反应已被扣住）")


## 非受击触发器（开战/击杀/血危…）本来就排在其因果之后 —— 不该被扣住。
func test_non_hit_taken_passive_emits_inline() -> void:
	var lines := _render([
		{"turn": 1, "type": "passive", "actor": "p", "passive": "mindlaw.t", "event": "on_battle_start", "fired": true},
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 9, "absorbed": 0, "to_hp": 9, "hp_loss": 9, "overkill": 0},
	])
	assert_lt(_find(lines, "铁布衫"), _find(lines, "命中 9"), "开战被动应直接出，不该被扣到命中行之后")


func test_passive_line_names_the_reacting_unit() -> void:
	var lines := _render([
		{"turn": 1, "type": "passive", "actor": "p", "passive": "mindlaw.t", "event": "on_battle_start", "fired": true},
	])
	# 不写清是谁的被动 → 多人战里无法归属。
	assert_true(String(lines[_find(lines, "铁布衫")]["text"]).contains("陈羽"))
	assert_true(String(lines[_find(lines, "铁布衫")]["text"]).contains("开战"), "触发器须译成中文")


# ---------- 4) rule_fire ----------

func _decision(actor: String, trace: Array) -> Dictionary:
	return {"turn": 1, "type": "decision", "actor": actor, "source": "slot", "row_id": "slot_0",
		"slot_index": 0, "skill_id": "skill.blade.x", "target_rule": "nearest_enemy",
		"target_ids": ["e"], "rule_fire": trace}


func _trace(skill: String, outcome: String, reason: String) -> Dictionary:
	return {"row_id": "slot_0", "slot_index": 0, "skill_id": skill,
		"target_rule": "nearest_enemy", "outcome": outcome, "reason": reason, "detail": ""}


func test_player_skipped_rows_render_with_chinese_reason() -> void:
	var lines := _render([_decision("p", [_trace("skill.blade.x", "skipped", "insufficient_qi")])])
	var i := _find(lines, "未放")
	assert_gt(i, -1, "玩家的未放行须渲染")
	assert_true(String(lines[i]["text"]).contains("血刀"))
	assert_true(String(lines[i]["text"]).contains("内力不足"), "reason 须译成中文而非 insufficient_qi")
	assert_eq(String(lines[i]["kind"]), SkeletonBattleLog.KIND_SKIP)


func test_fired_rows_are_not_rendered_as_skips() -> void:
	var lines := _render([_decision("p", [_trace("skill.blade.x", "fired", "selected")])])
	assert_eq(_count_kind(lines, SkeletonBattleLog.KIND_SKIP), 0, "放出来的行不该渲染成未放行")


## 战报是给玩家看的：敌方的槽扫描细节会让行数翻倍且玩家无从调整。
func test_enemy_skipped_rows_are_omitted() -> void:
	var lines := _render([_decision("e", [_trace("skill.blade.x", "skipped", "cooldown")])])
	assert_eq(_count_kind(lines, SkeletonBattleLog.KIND_SKIP), 0, "敌方的未放行不渲染")
	assert_gt(_find(lines, "全场无未放之招"), -1, "敌方未放行也不该混进玩家的归因小结")


## 归因小结那一节的**明细行文本**（`section_reasons` 标题之后的连续 KIND_DETAIL 行）。
## **不用 `_count_kind(lines, KIND_DETAIL)` 数全场**：护盾/状态/被动/DoT 也都是 detail，
## 拿全场计数去断言「上限 3 条」等于把别处的行数混进来 —— 本 fixture 里恰好没有，但那是定时炸弹。
func _summary_details(lines: Array[Dictionary]) -> Array[String]:
	var out: Array[String] = []
	var at := _find(lines, String(SkeletonBattleLog.UI["section_reasons"]))
	if at < 0:
		return out
	for j in range(at + 1, lines.size()):
		if String(lines[j]["kind"]) != SkeletonBattleLog.KIND_DETAIL:
			break
		out.append(String(lines[j]["text"]))
	return out


## **D-23（W2-G）：fixture 从两个键加到四个，上限那条分支这才第一次有输入到达。**
## 原 fixture 只有 2 个互不相同的 (招, 原因) 键 —— `min(TOP_REASONS, keys.size())` 的**截断侧**
## 全仓无输入可达，即「取前 3」这半句名字**从来没被证明过**。四个键（次数 5/4/2/1）之后，
## 第四条必须被截掉，且明细恰为 `TOP_REASONS` 条。
## **次数刻意两两不同**：让「取哪三条」完全由计数决定，与并列时的**平手序**（下面那条测的性质）解耦。
func test_reason_summary_counts_and_takes_top_3() -> void:
	var events: Array = []
	for i in 5:
		events.append(_decision("p", [_trace("skill.blade.x", "skipped", "cooldown")]))
	for i in 4:
		events.append(_decision("p", [_trace("skill.blade.x", "skipped", "insufficient_qi")]))
	for i in 2:
		events.append(_decision("p", [_trace("basic_attack", "skipped", "no_legal_target")]))
	events.append(_decision("p", [_trace("basic_attack", "skipped", "cooldown")]))   # 第四个键，次数最少 → 该被截掉
	var lines := _render(events)
	var i := _find(lines, "血刀 ×5 次未放：冷却中")
	assert_gt(i, -1, "归因小结须按 (招,原因) 计数")
	assert_gt(_find(lines, "普攻 ×2 次未放：无合法目标"), -1)
	# 多的按次数降序取前 3（SPEC：自动指出 1-3 个可调整原因）。
	assert_lt(i, _find(lines, "普攻 ×2"), "须按次数降序")
	assert_lt(_find(lines, "血刀 ×4 次未放：内力不足"), _find(lines, "普攻 ×2"), "5 > 4 > 2，中间那条也得在位")

	# **变异钉**：`_reasons` 的 `range(min(TOP_REASONS, keys.size()))` 改成 `range(keys.size())`
	# （或 TOP_REASONS 调大）→ 明细变 4 条 → 本条红。这是「上限」这条性质**唯一**的执行证据。
	var details := _summary_details(lines)
	assert_eq(details.size(), SkeletonBattleLog.TOP_REASONS,
		"四个互不相同的 (招,原因) 键 → 明细须恰为 TOP_REASONS=%d 条（截断分支必须真的走到），得到 %s"
			% [SkeletonBattleLog.TOP_REASONS, details])
	# 同一枚钉子的可读形式：被截掉的那条**指名道姓**不该出现（上一条只说数目，这条说是谁被截了）。
	assert_eq(_find(lines, "普攻 ×1 次未放：冷却中"), -1,
		"次数最少的第四条须被截掉，得到明细 %s" % [details])
	# **上限本身是 SPEC 的数，不是随便一个常量**（SPEC 体验验收：「自动指出 1-3 个可调整原因」）。
	# 单钉「明细数 == TOP_REASONS」会被「把 TOP_REASONS 调成 4」满足 —— 那正是期望值自证的形状。
	assert_eq(SkeletonBattleLog.TOP_REASONS, 3,
		"SPEC 写的是「1-3 个可调整原因」→ 上限的 golden 是 3；要改它得先改 SPEC（本条会红一次 = 一次显式决定）")


func test_reason_summary_says_so_when_nothing_was_skipped() -> void:
	var lines := _render([_decision("p", [_trace("skill.blade.x", "fired", "selected")])])
	assert_gt(_find(lines, "全场无未放之招"), -1, "没有未放行时须明说，而不是留一个空小节")


func test_skip_summary_is_action_history_not_a_defeat_cause() -> void:
	var lines := _render([_decision("p", [_trace("skill.blade.x", "fired", "selected")])])
	assert_gt(_find(lines, "出招记录 · 这些招为什么没放"), -1)
	assert_eq(_find(lines, "归因小结"), -1,
		"skip 频次可出现在任何胜负，不能继续冒充败局归因")


## **D-23（W2-G）：原 `test_reason_summary_is_deterministic` 结构上不可能红，改成钉平手序的 golden。**
##
## 原写法是 `assert_eq(_texts(_render(events)), _texts(_render(events)))` —— 同一进程里 Dictionary 的
## 迭代序本来就恒定，同一份 events 渲两次**必然**逐字相等。它注释里宣称守的那条性质
## （「Dictionary 遍历序不可靠 → 排序键须含 key 本身」）**它证明不了**：把 `_reasons` 里的
## `keys.sort()` 整行删掉，两次渲染照样相同 —— 一条永远不会红的测试，留着只会让人以为那条性质有人守。
##
## **改测别的，而不是把断言写紧**：给两个**次数相同**的 (招, 原因)，把期望顺序钉成 golden 字面量。
## 平手时谁在前只能由「先按 key 升序排一遍」决定，故这个 golden 是**独立推导**出来的
## （`"basic_attack|cooldown" < "skill.blade.x|cooldown"` → 普攻在前），不是抄实现的输出：
## 把 `_reasons` 整段删掉，这个期望仍然写得出来。
## **fixture 的插入序刻意与 key 升序相反**（先插血刀、后插普攻）——否则去掉 `keys.sort()` 之后落回的
## Dictionary 插入序恰好等于 golden，这条又成了不可能红的测试。
##
## **变异钉**（U-2 起口径）：把末级键 `String(a) < String(b)` 从 `battle_log.gd::_reasons` 的比较器里
## 拿掉（只留按次数降序那一半）→ 平手的两条落回插入序（血刀在前）→ 本条红。
## **它单独抓不到 U-2 修的那个病**：n = 2 落在 `sort_custom` 稳定的那一侧，
## 旧的两趟写法（`keys.sort()` + 只按次数的 `sort_custom`）在这一格恒绿 —— 见下面那道门的两格分母。
func test_reason_summary_breaks_ties_by_key_not_by_insertion_order() -> void:
	var events: Array = [
		_decision("p", [_trace("skill.blade.x", "skipped", "cooldown")]),   # 先插入，key 升序却在后
		_decision("p", [_trace("basic_attack", "skipped", "cooldown")]),    # 后插入，key 升序在前
	]
	var details := _summary_details(_render(events))
	assert_eq(Array(details), ["普攻 ×1 次未放：冷却中", "血刀 ×1 次未放：冷却中"],
		"两条并列（各 1 次）时的次序须由 key 升序定死，而不是随 Dictionary 插入序漂 —— 得到 %s" % [details])


## rule_fire 的 9 个 skip reason（`selected` 是放行不是 skip，故不在内）。**本清单只是本门的 fixture 骨架**
## —— reason 词汇的权威与 drift 由 `test_reason_text_covers_every_action_executor_reason` 那道门管，
## 这里另有一条前提断言：每一个都得在 `REASON_TEXT` 里，否则 fixture 会渲出英文枚举、下面的 golden 失真。
const SKIP_REASONS: Array = ["unknown_skill", "no_charges", "cooldown", "insufficient_qi",
	"condition_false", "no_legal_target", "stance_suppressed", "no_escape_route", "immobilized"]


## `[[招, 原因, 次数], …]` → decision 事件流。**按传入次序插入**（插入序即 Dictionary 键序，
## 是本门分母的一部分：必须与 key 升序相反，否则「末级键被拿掉」那种变异会因为插入序恰好等于
## golden 而漏抓 —— 同上面那道门的纪律）。
func _skip_events(rows: Array) -> Array:
	var events: Array = []
	for r in rows:
		for _i in int(r[2]):
			events.append(_decision("p", [_trace(String(r[0]), "skipped", String(r[1]))]))
	return events


## `[[招, 原因, 次数], …]` 的正解 = 次数降序、同数按 `"招|原因"` 升序，取前 `TOP_REASONS` 条。
## **不调实现**：这里是把口径又写了一遍（Array 上的插入排序），故 golden 是独立推导的，不是抄输出。
func _expected_top(rows: Array) -> Array:
	var sorted_rows: Array = []
	for r in rows:
		var at := sorted_rows.size()
		for i in sorted_rows.size():
			var s: Array = sorted_rows[i]
			var mine := "%s|%s" % [String(r[0]), String(r[1])]
			var theirs := "%s|%s" % [String(s[0]), String(s[1])]
			if int(r[2]) > int(s[2]) or (int(r[2]) == int(s[2]) and mine < theirs):
				at = i
				break
		sorted_rows.insert(at, r)
	var out: Array = []
	for i in range(min(SkeletonBattleLog.TOP_REASONS, sorted_rows.size())):
		var r: Array = sorted_rows[i]
		out.append(String(SkeletonBattleLog.UI["reason_count"]) % [
			"血刀" if String(r[0]) == "skill.blade.x" else "普攻", int(r[2]),
			String(SkeletonBattleLog.REASON_TEXT[String(r[1])]),
		])
	return out


## **U-2 的门（2026-07-30）：截断线上的并列由谁决定 —— 两格必须一起跑。**
##
## 病灶（改前）：`_reasons` 先 `keys.sort()` 预排一趟名、再 `sort_custom` 只按次数排一趟，
## 而那一行上面的注释写着「排序键含计数与 **key 本身** → 全确定性」——**比较器里只有次数**。
## 「同数按名升序」整句押在「`sort_custom` 稳定」上，而 Godot 只在 n ≤ 16（`INTROSORT_THRESHOLD`）
## 碰巧稳定（实测 v4.6.2.stable：n = 17 起两趟法给出名的恰好逆序、n ≥ 33 起任意交错）。
##
## **为什么这是玩家看得见的东西、不是内部细节**：`TOP_REASONS` 截断发生在排序**之后** →
## 跨过 16 键之后，截出来的三条可能是并列组里**错的那一头**，
## 而这三条正是 SPEC 体验验收句「每场败仗战报能自动指出 1-3 个可调整原因」的载体。
##
## **分母（两格逐位同构、只差键的个数，分别落在 `sort_custom` 稳定 / 不稳定的两侧）**：
##
## | 格 | n | 旧的两趟写法在这一格 | 它单独钉住什么 |
## |---|--:|---|---|
## | **真实规模** | **6** = U-2 实测的键数上界（4680 场：42 份 fixture × 60 seed + 9 个 enc × 4 build × 60 seed）；**形状照抄实测到的那一份**（一条 9 次 + **四条 5 次并列跨在截断线上** + 一条 2 次） | **同解、恒绿** | **本次改动在真实规模上零行为变化** |
## | **跨阈值** | **17** = `INTROSORT_THRESHOLD` 的第一个越界值 | 第 3 条**截成了另一个原因** | **唯一能抓到病的一格** |
##
## **场景基底照实声明**（第七轮 §② 的教训：变异钉守的是「会不会红」= 存在性，守不住「看的是哪几种局面」
## = 全称，后者只能写下来）：**17 键那一格今天不是可达局面** —— U-2 实测 4680 场真实战报键数上界 6；
## `data/loadouts/` **全 34 份逐份点数**的结构上界 = **15 ≤ 16**（最厚的 `chen_yu.control`：
## 4 槽 × 3 个可达 reason + 3 个空 `skill_id` 行；42/42 份 fixture 恰好 1 个玩家单位）。
## 它钉的是**规则的全称**。而**余量只剩 1 格，三条路各只要一次内容改动就跨过去**：
## ① 给某个 4 槽 build 的**两个**槽各加一个可达 reason（招加 `charges_per_battle` / 槽加 `conditions`）→ 17；
## ② 给某套 build 加**第 5 个槽** → 18；③ **往任何一份 fixture 里加第二个玩家单位** → 最多 27。
## 且「并列跨在截断线上」这个前提**今天已经很常见**
## （U-2 实测 429/2160 = 19.9% 的真实战报第 3 名与第 4 名同数）。
func test_reason_summary_truncation_holds_on_both_sides_of_the_sort_stability_threshold() -> void:
	for r in SKIP_REASONS:
		assert_true(SkeletonBattleLog.REASON_TEXT.has(String(r)),
			"前提：fixture 用的 reason '%s' 必须有中文译名，否则下面的 golden 失真" % [r])

	# ---- 格 ①：真实规模 n=6（形状照抄实测到的那一份，四路并列正跨在第 3/4 名之间）----
	# 插入序刻意与 key 升序相反（先血刀后普攻、reason 逆序）。
	var real_rows: Array = [
		["skill.blade.x", "no_legal_target", 9],
		["skill.blade.x", "cooldown", 5],
		["skill.blade.x", "insufficient_qi", 2],
		["basic_attack", "no_legal_target", 5],
		["basic_attack", "insufficient_qi", 5],
		["basic_attack", "cooldown", 5],
	]
	var real_details := _summary_details(_render(_skip_events(real_rows)))
	assert_eq(real_details.size(), SkeletonBattleLog.TOP_REASONS,
		"前提：6 个键时明细须恰为 TOP_REASONS 条（截断分支必须真的走到）")
	assert_eq(Array(real_details), _expected_top(real_rows), _why(6, real_details, _expected_top(real_rows)))

	# ---- 格 ②：跨阈值 n=17（两招 × 9 原因 = 18 个键去掉一个；15 条并列跨在第 3/4 名之间）----
	var big_rows: Array = []
	var skills: Array = ["skill.blade.x", "basic_attack"]           # 逆 key 升序：s… 在前
	for s in skills:
		var rs: Array = SKIP_REASONS.duplicate()
		rs.sort()
		rs.reverse()                                               # 逆 key 升序：reason 降序
		for r in rs:
			if s == "basic_attack" and String(r) == "unknown_skill":
				continue                                           # 去掉一个 → 恰好 17 键
			var n := 2                                             # 15 条并列的那一档
			if s == "skill.blade.x" and String(r) == "insufficient_qi":
				n = 9                                              # 第 1 名
			elif s == "skill.blade.x" and String(r) == "cooldown":
				n = 5                                              # 第 2 名
			big_rows.append([s, r, n])
	assert_eq(big_rows.size(), 17, "前提：本格必须恰好 17 个键（= INTROSORT_THRESHOLD 的第一个越界值）")
	var big_details := _summary_details(_render(_skip_events(big_rows)))
	assert_eq(Array(big_details), _expected_top(big_rows), _why(17, big_details, _expected_top(big_rows)))


## 上面那道门的红字（两格共用）。**说的是「截错了哪条原因」，不是「顺序变了」。**
func _why(n: int, got: Array, want: Array) -> String:
	return ("**归因小结把最该看的那条原因截掉了。**（n=%d 键）\n"
		+ "正解（次数降序，同数按 `招|原因` 升序，取前 TOP_REASONS=%d 条）：\n  %s\n实测：\n  %s\n"
		+ "`TOP_REASONS` 截断发生在排序**之后** → 排序里哪一条并列排前面，直接决定玩家在战报里"
		+ "看见的是哪三条「可调整原因」（SPEC 体验验收：「每场败仗战报能自动指出 1-3 个可调整原因」）。"
		+ "截错 = 那 1-3 条就是错的三条。\n两种病因各自的读法：\n"
		+ "① **只有 n=17 那一格红**（n=6 绿）→ 顺序由「输入落进 `sort_custom` 的哪个内部分支」决定、"
		+ "不由规则决定：两趟写法（`keys.sort()` 再只按次数 `sort_custom`）把「同数按 key 升序」押在稳定性上，"
		+ "而 Godot 的 `sort_custom` 只在 n ≤ 16（`INTROSORT_THRESHOLD`）碰巧稳定 —— 这就是「把稳定性当成了事实」，"
		+ "**它的代价不是行序好看，是并列组里被展示的那一条换了人**；\n"
		+ "② **两格都红** → 末级键被改向或整个拿掉了（`String(a) < String(b)`）。那是一次显式的战报口径变更"
		+ "（所有战报的归因小结会一起换人），不该由这一行悄悄发生。") % [n, SkeletonBattleLog.TOP_REASONS, want, got]


# ---------- 5) drift 门：对照表 vs combat_lab 枚举权威 ----------

## 对方加一个新 reason 而这里没跟 → 战报静默显示英文枚举（如 `condition_false`）。本门让它当场红。
func test_reason_text_covers_every_action_executor_reason() -> void:
	var script: GDScript = load("res://labs/combat_lab/action_executor.gd")
	var consts: Dictionary = script.get_script_constant_map()
	var found := 0
	for k in consts:
		if not String(k).begins_with("R_"):
			continue
		found += 1
		assert_true(SkeletonBattleLog.REASON_TEXT.has(consts[k]),
			"ActionExecutor.%s = '%s' 没有中文译名（战报会显示英文枚举）" % [k, consts[k]])
	assert_gt(found, 5, "一个 R_* 都没扫到 → 门失效（对方改了常量命名？）")


func test_result_text_covers_every_battle_sim_result() -> void:
	var script: GDScript = load("res://labs/combat_lab/battle_sim.gd")
	var consts: Dictionary = script.get_script_constant_map()
	var found := 0
	for k in consts:
		if not String(k).begins_with("RESULT_"):
			continue
		found += 1
		assert_true(SkeletonBattleLog.RESULT_TEXT.has(consts[k]), "BattleSim.%s 无中文译名" % [k])
	assert_eq(found, 4, "BattleSim 的 result 枚举应为 4 值（win/lose/escape/timeout）")


func test_objective_text_covers_every_encounter_objective() -> void:
	for o in EncounterSetup.OBJECTIVES:
		assert_true(SkeletonBattleLog.OBJECTIVE_TEXT.has(o), "objective '%s' 无中文译名" % [o])
	var keys: Array = SkeletonBattleLog.OBJECTIVE_TEXT.keys()
	keys.sort()
	assert_eq(keys, ["defeat", "escape"], "战报不得保留已删除 objective 的幽灵译名")


func test_trigger_text_covers_every_mindlaw_trigger() -> void:
	for t in MindlawDef.TRIGGERS:
		assert_true(SkeletonBattleLog.TRIGGER_TEXT.has(t), "触发器 '%s' 无中文译名" % [t])


func test_damage_type_text_covers_every_status_damage_type() -> void:
	for d in StatusDef.DAMAGE_TYPES:
		assert_true(SkeletonBattleLog.DMG_TYPE_TEXT.has(d), "伤害类型 '%s' 无中文译名" % [d])


## **Z4 的 drift 门**：`STAT_TEXT` vs loot_lab 的属性键权威 `LtItemDef.STAT_MOD_KEYS`。
##
## 世界屏的行装按钮靠这张表把 `attack`/`defense`/… 翻成「攻」「防」——**loot_lab 加一维而这里没跟，
## 按钮上就会冒出一个英文键**（如 `luck 0→3`），而那既不是崩溃也不是错数，没有任何一环会表态。
## **两向都钉**：
##   ① 权威里的每一个键都要有译名（漏了 → 英文泄漏到界面上）；
##   ② 这张表不许比权威**多**出键（多出来的那一维**在展示侧根本不会出现** —— 它是一份
##      「看起来支持了、其实没有」的假承诺，而缺字门只查它有没有字形，不查它有没有意义）。
## 照 `test_reason_text_covers_every_action_executor_reason` 的两向写法。
func test_stat_text_covers_exactly_the_stat_keys_equipment_can_move() -> void:
	for k in LtItemDef.STAT_MOD_KEYS:
		assert_true(SkeletonBattleLog.STAT_TEXT.has(String(k)),
			"装备能改的属性 '%s' 没有中文译名 —— 行装按钮上会冒出英文键" % [k])
	for k in SkeletonBattleLog.STAT_TEXT:
		assert_true(LtItemDef.STAT_MOD_KEYS.has(String(k)),
			"STAT_TEXT 多出一维 '%s'，而装备根本改不到它（假承诺；权威 = LtItemDef.STAT_MOD_KEYS）" % [k])
	assert_eq(SkeletonBattleLog.STAT_TEXT.size(), LtItemDef.STAT_MOD_KEYS.size(),
		"两侧维数必须相等（hp/qi 是资源不是属性，故权威只有四维）")


## **R2 的 drift 门**：`ELEMENT_TEXT` vs combat 的两份权威 —— 闭集词库与**真实内容里用到的键**。
##
## 世界屏「身上：…畏雷 −100%」那一行靠这张表把 `thunder` 翻成「雷」。**两向都钉，但两向的权威不同**
## （这一格与 `STAT_TEXT` 那道门刻意不同构，理由写在下面）：
##   ① **正向权威 = 真实 `StatusDef.resists` 用到的键**（不是词库）：内容里真的出现了一个没登记译名的
##      元素，那一行会印出英文（`畏frost -50%`）。用「真实用到的」而不是「词库全集」当正向权威，
##      是因为**只有前者会真的出现在界面上**；
##   ② **反向权威 = `element_registry.json` 闭集**：这张表不许出现词库里没有的 token ——
##      那是一份「看起来支持了、其实内容侧根本不存在」的假承诺（同 `STAT_TEXT` 反向那一条的理由）。
## **反向不用「真实用到的键」当权威**（那会逼着这张表恰好等于今天那一个 `thunder`）：
## 词库是内容侧**允许**取的值域，为一个已登记的元素预留译名不是假承诺，是把缺字门提前扫到。
func test_element_text_covers_every_element_that_can_reach_the_screen() -> void:
	var status_defs: Dictionary = BattleAssembler.load_libs().get("statuses", {})
	var used: Dictionary = {}
	for sid in status_defs:
		var raw: Variant = status_defs[sid]
		if not (raw is StatusDef):
			continue
		for e in ((raw as StatusDef).resists as Dictionary):
			used[String(e)] = true
	assert_gt(used.size(), 0,
		"前提：内容里至少有一条词条带 `resists`（一条都没有的那两个月，世界屏那一行永远不会出现）")
	for e in used:
		assert_true(SkeletonBattleLog.ELEMENT_TEXT.has(String(e)),
			"真实内容里有词条对属性 '%s' 给了抗性，而它没有中文译名 —— 世界屏那一行会印出英文" % [e])
	var registry: Variant = JSON.parse_string(FileAccess.get_file_as_string(
		"res://labs/combat_lab/data/registries/element_registry.json"))
	assert_true(registry is Dictionary, "前提：读得到 combat 的 element 闭集词库")
	var allowed: Dictionary = {}
	for rule in ((registry as Dictionary).get("rules", []) as Array):
		allowed[String((rule as Dictionary).get("id", ""))] = true
	for e in SkeletonBattleLog.ELEMENT_TEXT:
		assert_true(allowed.has(String(e)),
			"ELEMENT_TEXT 多出一个 token '%s'，而 combat 的 element 闭集词库里没有它（假承诺）" % [e])


## R10-08: every enum token that the four curated DTOs currently emit must have
## a shared presentation translation. The source set comes from the projector,
## so content drift cannot be hidden by a hand-copied expected list.
func test_build_preview_translation_tables_cover_every_current_dto_token() -> void:
	var libs := BattleAssembler.load_libs()
	var stances: Dictionary = {}
	var targets: Dictionary = {}
	var effects: Dictionary = {}
	var conditions: Dictionary = {}
	for id in SkeletonGameState.BUILD_CHOICES:
		var preview: Dictionary = CbtBuildPreview.project(String(id), libs)
		for raw in preview["strengths"]:
			var fact: Dictionary = raw
			var values: Dictionary = fact["values"]
			match String(fact["code"]):
				CbtBuildPreview.CODE_STANCE:
					stances[String(values["stance"])] = true
				CbtBuildPreview.CODE_SLOT:
					targets[String(values["target_rule"])] = true
					for condition in values["conditions"]:
						conditions[String((condition as Dictionary)["kind"])] = true
			for effect in values.get("effects", []):
				effects[String((effect as Dictionary)["type"])] = true
	for token in stances:
		assert_true(SkeletonBattleLog.STANCE_TEXT.has(token), "stance token lacks UI translation: %s" % token)
	for token in targets:
		assert_true(SkeletonBattleLog.TARGET_RULE_TEXT.has(token), "target token lacks UI translation: %s" % token)
	for token in effects:
		assert_true(SkeletonBattleLog.EFFECT_TYPE_TEXT.has(token), "effect token lacks UI translation: %s" % token)
	for token in conditions:
		assert_true(SkeletonBattleLog.CONDITION_KIND_TEXT.has(token), "condition token lacks UI translation: %s" % token)


## **V2 的反向 drift 门：skeleton 侧不许有第二份词条名表。**
##
## `STAT_TEXT` 那道门守的是「属性译名**必须**登记在本类」；本条守的是**恰恰相反**的一件事 ——
## **词条译名一个字都不许登记在本类**。理由是两者的权威在不同的地方：四维属性的中文名是
## skeleton 的 UI 词汇（loot_lab 只给英文键），而**词条的中文名是 combat 的内容**
## （`StatusDef.display_name`，经 `SkeletonGameState.load_status_names` 现查）。
##
## 抄一份进 const 表是很自然的冲动（缺字门只扫这里，抄进来「顺便」就有了字形覆盖）——
## **而它的代价是内容改名之后屏上还印着旧名字，没有任何一环会表态**。
## 本条用**反射扫全部 const 表**：任何一张表里出现 `status.*` 键、或出现某条 status 的 `display_name`
## 作为值，都当场红。**这是本棒唯一一处「不许出现」形式的门**，因为「抄」这件事无法用「有没有跟上」来查。
##
## **缺字门那一半怎么办（诚实记账）**：词条名的字形覆盖由 combat 侧 `data/statuses/*.json` 的
## `display_name` 负责（`test_font_coverage` 扫 data/ 已覆盖，同 tile 名 / 物品名的既定分工）。
func test_no_second_copy_of_the_perk_names_lives_in_skeleton() -> void:
	var names := SkeletonGameState.load_status_names()
	assert_gt(names.size(), 0, "前提：真读到了词条名（读不到时下面是空集比空集）")
	var by_name: Dictionary = {}
	for id in names:
		by_name[String(names[id])] = String(id)
	var script: GDScript = SkeletonBattleLog
	var consts: Dictionary = script.get_script_constant_map()
	var tables := 0
	for cname in consts:
		if typeof(consts[cname]) != TYPE_DICTIONARY:
			continue
		tables += 1
		var table: Dictionary = consts[cname]
		for k in table:
			assert_false(String(k).begins_with("status."),
				"`SkeletonBattleLog.%s` 里出现了 status id 键 '%s' —— 词条名的权威在 combat 的 StatusDef，"
					% [String(cname), String(k)]
				+ "抄一份进来等于内容改名之后屏上还印旧名字（现查的入口是 SkeletonGameState.load_status_names）")
			if typeof(table[k]) != TYPE_STRING:
				continue
			assert_false(by_name.has(String(table[k])),
				"`SkeletonBattleLog.%s['%s']` 的值 '%s' 正是词条 '%s' 的 display_name —— 那是抄了一份"
					% [String(cname), String(k), String(table[k]), String(by_name.get(String(table[k]), ""))])
	assert_gt(tables, 5, "前提：反射真扫到了本类的多张 const 表，得到 %d 张" % [tables])


# ---------- 6) 坏输入不崩 ----------

func test_empty_report_renders_a_readable_line() -> void:
	var lines := SkeletonBattleLog.render_lines({}, _setup(), _libs(), null)
	assert_eq(lines.size(), 1)
	assert_true(String(lines[0]["text"]).contains("战报为空"))


func test_error_report_renders_the_error_not_crash() -> void:
	var lines := SkeletonBattleLog.render_lines({"error": "topology 未找到"}, null, {}, null)
	assert_true(String(lines[0]["text"]).contains("topology 未找到"), "错误须可见，而不是白屏")


## display_name 缺失 → 退回裸 ID（宁可难看也不能让打完的仗看不成；裸 ID 混在中文里一眼可见）。
func test_missing_display_name_falls_back_to_raw_id() -> void:
	var lines := SkeletonBattleLog.render_lines(_report([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.unknown.z"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 5, "absorbed": 0, "to_hp": 5, "hp_loss": 5, "overkill": 0},
	]), _setup(), _libs(), null)
	assert_true(String(lines[_find(lines, "命中")]["text"]).contains("skill.unknown.z"))


func test_bbcode_escapes_square_brackets_from_content() -> void:
	var lines: Array[Dictionary] = [{"kind": SkeletonBattleLog.KIND_ACTION, "text": "[b]不是标签[/b]"}]
	var out := SkeletonBattleLog.to_bbcode(lines)
	assert_false(out.contains("[b]"), "内容里的方括号须转义，否则被 RichTextLabel 当标签吃掉")
	assert_true(out.contains("[lb]b]"))


func test_to_bbcode_wraps_colored_kinds_only() -> void:
	var out := SkeletonBattleLog.to_bbcode([
		{"kind": SkeletonBattleLog.KIND_ACTION, "text": "甲"},
		{"kind": SkeletonBattleLog.KIND_SKIP, "text": "乙"},
	] as Array[Dictionary])
	assert_eq(out.split("\n")[0], "甲", "action 用默认色，不该包 color 标签")
	assert_true(out.split("\n")[1].begins_with("[color="), "skip 须带色")


# ---------- 7) 真战斗端到端 ----------

## 战斗屏的固定遭遇真的能跑完并渲染（W0-b 的验收：菜单→resolve→文本战报）。
func test_real_duel_rival_renders_end_to_end() -> void:
	var setup: EncounterSetup = EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER_PATH))
	assert_not_null(setup, "固定遭遇加载失败：%s" % [ENCOUNTER_PATH])
	var report: Dictionary = BattleSim.resolve(setup, SkeletonBattleScreen.BATTLE_SEED)
	assert_false(report.has("error"), "固定遭遇跑不出战报")
	var libs: Dictionary = BattleAssembler.load_libs()
	var lines := SkeletonBattleLog.render_lines(report, setup, libs, BattleAssembler.load_arena(setup.topology_id))
	assert_gt(lines.size(), 20, "真战斗应渲染出可观的行数")
	var joined := "\n".join(_texts(lines))
	assert_true(joined.contains("陈羽"), "玩家名须出现（说明 display_name 查表通了）")
	assert_true(joined.contains("清河演武·会武"), "遭遇名须出现")
	assert_true(joined.contains("出招记录"), "rule_fire 出招记录须出现（W0-b 的核心交付）")
	assert_false(joined.contains("归因小结"), "行动历史不得继续冒充败因归因")
	# 裸 ID 泄漏 = 查名表没接上（内容侧 display_name 缺失时才该退回裸 ID）。
	assert_false(joined.contains("skill."), "战报里不该出现裸 skill ID：\n%s" % [joined])
	assert_false(joined.contains("npc."), "战报里不该出现裸 npc ID")


func test_real_temple_move_log_renders_from_to_cells() -> void:
	var setup: EncounterSetup = EncounterSetup.from_json_string(FileAccess.get_file_as_string(TEMPLE_ENCOUNTER_PATH))
	var report: Dictionary = BattleSim.resolve(setup, 1)
	var libs: Dictionary = BattleAssembler.load_libs()
	var lines := SkeletonBattleLog.render_lines(report, setup, libs, BattleAssembler.load_arena(setup.topology_id))
	var joined := "\n".join(_texts(lines))
	assert_true(joined.contains("前方出口[0,0]→我方后列[0,0]"), "move 日志须显示 from/to zone 与 cell")


## 同 setup + 同 seed → 逐位一致的 report（combat 不变量①）→ 渲染也必须逐位一致。
## 这条也是"固定 seed 是特性不是缺陷"的可执行形式。
func test_same_seed_renders_identical_text() -> void:
	var setup: EncounterSetup = EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER_PATH))
	var libs: Dictionary = BattleAssembler.load_libs()
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	var a := SkeletonBattleLog.render_lines(BattleSim.resolve(setup, 1), setup, libs, arena)
	var b := SkeletonBattleLog.render_lines(BattleSim.resolve(setup, 1), setup, libs, arena)
	assert_eq(_texts(a), _texts(b))


# ---------- 8) Q-1：战报末尾的战利品行 ----------

## 有战利品 → 末行是「战利品：甲、乙」（用 const 表的模板与 `loot_sep` 连接，**不在函数体里内联中文**）。
## 渲染器**不认识 `item.*`**：它收的是 Main 已经翻好的中文名（同「屏一次算术都不做」的分工）。
func test_q1_spoils_line_is_appended_when_something_dropped() -> void:
	var lines := SkeletonBattleLog.render_lines(_report([]), _setup(), _libs(), null, ["老铁剑", "铁骨甲"])
	var last: Dictionary = lines[-1]
	assert_eq(String(last["kind"]), SkeletonBattleLog.KIND_RESULT, "战利品行属结果档（与胜负行同色）")
	assert_eq(String(last["text"]), String(SkeletonBattleLog.UI["spoils_found"]) % [
		String(SkeletonBattleLog.UI["loot_sep"]).join(PackedStringArray(["老铁剑", "铁骨甲"]))],
		"战利品行须逐字等于 const 模板套上用 loot_sep 连起来的物品名")


## 没战利品 → **一行也不加**（不印「一无所获」）。理由见 UI 表 `spoils_found` 那一段：绝大多数世界战斗
## 按设计根本不掉（boss/追捕/未登记），给它们每一场都印一句空回执，是把「这里没有设计」说成「你运气不好」。
##
## **两条一起才有判别力**：只有上一条时，「每场都印」也全绿。
func test_q1_no_spoils_means_no_line_at_all() -> void:
	var without := SkeletonBattleLog.render_lines(_report([]), _setup(), _libs(), null)
	var empty := SkeletonBattleLog.render_lines(_report([]), _setup(), _libs(), null, [])
	assert_eq(without.size(), empty.size(), "缺省参数与显式空数组必须给出同一份战报（既有调用点逐位不变）")
	for l in without:
		assert_false(String((l as Dictionary)["text"]).contains(
			String(SkeletonBattleLog.UI["spoils_found"]).split("%")[0]),
			"没掉东西时战报里不该出现「战利品：」")
