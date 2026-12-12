class_name SkeletonBattleView
extends RefCounted
## BattleReport → 色块/飘字回放用的「beat」序列（W1）。**纯函数**（零 Node/零 RNG/零状态写入/不读盘）
## ——同 `SkeletonBattleLog` 的既定分工：本类只产语义（这一步该给哪个单位飘什么字），颜色/动画/方块
## 摆放全在 `battle_screen.gd`（表现层）。可单测、可对同一 report 反复渲染。
##
## **不做 pending 缓冲**：`SkeletonBattleLog._body` 因为「文字必须挂在正确的行下面」才扣住 on_hit_taken
## 反应行。飘字是独立浮空的短文本，不存在挂错行的可读性问题，按事件流原始顺序逐个出 beat 即可。
##
## **中文文案零内联**：本类引用的全部中文短标签（未命中/护盾/眩/倒/脱 + stage 中文名）都来自
## `SkeletonBattleLog.UI` / `SkeletonBattleLog.STAGE_TEXT`——缺字门（`test_font_coverage.gd`）只扫
## `SkeletonBattleLog.all_display_text()` 这一个 const 文案入口，本类不得自己定义任何中文字面量。
##
## 输出 = `[{kind, unit, side, text}]`。`kind` ∈ turn/hit/miss/shield/dot/stun/death/escape。
## `unit`/`side` 为空串表示不针对具体单位（目前只有 turn）。

## 命中飘字附带的 damage_breakdown 归因标签条数（SPEC：本击最主要 1–2 个原因可读）。
const TOP_BREAKDOWN: int = 2


static func build_beats(report: Dictionary, setup: EncounterSetup) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	if report.is_empty() or report.has("error"):
		return out
	var sides := _sides(setup)
	var events: Array = report.get("events", [])
	var i := 0
	while i < events.size():
		var e: Dictionary = events[i]
		match String(e["type"]):
			"turn_start":
				out.append(_beat("turn", "", "", String(SkeletonBattleLog.UI["turn"]) % [int(e["turn"])]))
			"hit":
				# hit 之后必跟 damage（battle_sim L433→437）；缺失时（仅坏输入/合成测试才会发生）静默跳过，
				# 不猜一个假伤害数出来。
				var dmg: Dictionary = events[i + 1] if i + 1 < events.size() and String((events[i + 1] as Dictionary)["type"]) == "damage" else {}
				if not dmg.is_empty():
					out.append(_hit_beat(e, dmg, sides))
					i += 1
			"miss":
				var target: String = String(e["target"])
				out.append(_beat("miss", target, String(sides.get(target, "")), String(SkeletonBattleLog.UI["miss"])))
			"shield":
				var actor: String = String(e["actor"])
				out.append(_beat("shield", actor, String(sides.get(actor, "")),
					String(SkeletonBattleLog.UI["fx_shield"]) % [int(e["amount"])]))
			"status_dot":
				var actor2: String = String(e["actor"])
				out.append(_beat("dot", actor2, String(sides.get(actor2, "")), "-%d" % [int(e["amount"])]))
			"stunned":
				var actor3: String = String(e["actor"])
				out.append(_beat("stun", actor3, String(sides.get(actor3, "")), String(SkeletonBattleLog.UI["fx_stun"])))
			"death":
				var actor4: String = String(e["actor"])
				out.append(_beat("death", actor4, String(sides.get(actor4, "")), String(SkeletonBattleLog.UI["fx_dead"])))
			"escape":
				var actor5: String = String(e["actor"])
				out.append(_beat("escape", actor5, String(sides.get(actor5, "")), String(SkeletonBattleLog.UI["fx_escape"])))
			# 其余事件类型（decision/status_applied/status_removed/status_expired/status_tick/passive/
			# reaction_charge_spent/escape_progress/move/idle/reinforce/result）刻意不产飘字——它们要么无
			# 单位可挂（result）、要么信息已由色块状态或其它 beat 蕴含，硬塞只会让画面刷屏。
		i += 1
	return out


## 命中飘字：主数字（盾全挡时显「盾N」而非「-0」）+ damage_breakdown 归因后缀。
static func _hit_beat(hit: Dictionary, dmg: Dictionary, sides: Dictionary) -> Dictionary:
	var target: String = String(hit["target"])
	var absorbed: int = int(dmg.get("absorbed", 0))
	var hp_loss: int = int(dmg.get("hp_loss", 0))
	var main_text: String
	if absorbed > 0 and hp_loss <= 0:
		main_text = String(SkeletonBattleLog.UI["fx_absorbed"]) % [absorbed]
	else:
		main_text = "-%d" % [hp_loss]
	return _beat("hit", target, String(sides.get(target, "")), main_text + _breakdown_suffix(dmg.get("damage_breakdown", [])))


## `|after − before|` 降序取前 `TOP_BREAKDOWN` 条（diff=0 的 stage 对这一下毫无贡献，剔除）。
## 平局按 stage 在管线里的原始位置（`idx`）保序——`sort_custom` 不保证稳定，必须显式 tiebreak，
## 否则同 report 可能因排序不确定而渲出不同文本（破坏 combat 不变量①在 W1 层的延伸）。
static func _breakdown_suffix(stages: Array) -> String:
	var diffs: Array = []
	for idx in stages.size():
		var d: Dictionary = stages[idx]
		var diff: int = absi(int(d.get("after", 0)) - int(d.get("before", 0)))
		if diff > 0:
			diffs.append({"stage": String(d.get("stage", "")), "diff": diff, "idx": idx})
	diffs.sort_custom(func(a, b):
		if int(a["diff"]) != int(b["diff"]):
			return int(a["diff"]) > int(b["diff"])
		return int(a["idx"]) < int(b["idx"]))
	var tags: Array[String] = []
	for i in range(mini(TOP_BREAKDOWN, diffs.size())):
		var st: String = String(diffs[i]["stage"])
		tags.append("%s%d" % [String(SkeletonBattleLog.STAGE_TEXT.get(st, st)), int(diffs[i]["diff"])])
	return ("(" + "·".join(tags) + ")") if not tags.is_empty() else ""


static func _sides(setup: EncounterSetup) -> Dictionary:
	var out: Dictionary = {}
	if setup == null:
		return out
	for u in setup.units:
		out[String((u as Dictionary)["id"])] = String((u as Dictionary)["side"])
	return out


static func _beat(kind: String, unit: String, side: String, text: String) -> Dictionary:
	return {"kind": kind, "unit": unit, "side": side, "text": text}
