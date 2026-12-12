extends GutTest
## W1 色块/飘字回放的 beat 生成器单测（`SkeletonBattleView`）。**文件名故意不叫 `test_battle_view.gd`**——
## 那个文件名已被 combat_lab 的 `BattleView`（运行时视图，C3）占用，撞名会覆盖无关测试。
##
## `SkeletonBattleView` 是纯函数（零 Node/零 RNG/不读盘）→ 全部用**合成 report** 精确断言，不必跑真战斗。
## 覆盖：
##   1) 各事件类型 → beat 的 kind/unit/text 映射；
##   2) hit+damage 合并成一个 hit beat，主数字口径同 `SkeletonBattleLog`（盾全挡显「盾N」而非「-0」）；
##   3) damage_breakdown 归因后缀：|after-before| 降序取前 2，含并列 tiebreak 的确定性；
##   4) 坏输入不崩；
##   5) 一发真战斗的端到端冒烟 + 同 seed 逐位一致。

const ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/duel_rival.json"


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


func _report(events: Array) -> Dictionary:
	return {
		"schema_version": 1, "encounter_id": "encounter.qinghe.x",
		"topology_id": "topology.arena.standoff", "seed": 7,
		"result": "win", "turns": 2, "objective_result": "success",
		"summary": {"survivors": {"player": 1, "enemy": 0}, "casualties": {"player": 0, "enemy": 1}},
		"events": events,
	}


func _beats(events: Array) -> Array[Dictionary]:
	return SkeletonBattleView.build_beats(_report(events), _setup())


func _find(beats: Array[Dictionary], kind: String) -> int:
	for i in beats.size():
		if String(beats[i]["kind"]) == kind:
			return i
	return -1


# ---------- 1) 事件类型 → beat ----------

func test_turn_start_becomes_turn_beat() -> void:
	var beats := _beats([{"turn": 3, "type": "turn_start"}])
	assert_eq(beats.size(), 1)
	assert_eq(String(beats[0]["kind"]), "turn")
	assert_eq(String(beats[0]["unit"]), "")
	assert_eq(String(beats[0]["text"]), "第 3 回合")


func test_miss_becomes_miss_beat_on_target() -> void:
	var beats := _beats([{"turn": 1, "type": "miss", "actor": "p", "target": "e", "skill": "skill.blade.x"}])
	assert_eq(beats.size(), 1)
	assert_eq(String(beats[0]["kind"]), "miss")
	assert_eq(String(beats[0]["unit"]), "e")
	assert_eq(String(beats[0]["side"]), "enemy")
	assert_eq(String(beats[0]["text"]), SkeletonBattleLog.UI["miss"])


func test_shield_becomes_shield_beat_on_actor() -> void:
	var beats := _beats([{"turn": 1, "type": "shield", "actor": "p", "amount": 40, "source": "mindlaw.t"}])
	assert_eq(String(beats[0]["kind"]), "shield")
	assert_eq(String(beats[0]["unit"]), "p")
	assert_eq(String(beats[0]["text"]), String(SkeletonBattleLog.UI["fx_shield"]) % [40])


func test_status_dot_becomes_dot_beat() -> void:
	var beats := _beats([{"turn": 1, "type": "status_dot", "actor": "e", "status": "status.bleed", "amount": 5, "damage_type": "physical"}])
	assert_eq(String(beats[0]["kind"]), "dot")
	assert_eq(String(beats[0]["unit"]), "e")
	assert_eq(String(beats[0]["text"]), "-5")


func test_stunned_becomes_stun_beat() -> void:
	var beats := _beats([{"turn": 1, "type": "stunned", "actor": "e"}])
	assert_eq(String(beats[0]["kind"]), "stun")
	assert_eq(String(beats[0]["text"]), SkeletonBattleLog.UI["fx_stun"])


func test_death_becomes_death_beat() -> void:
	var beats := _beats([{"turn": 1, "type": "death", "actor": "e"}])
	assert_eq(String(beats[0]["kind"]), "death")
	assert_eq(String(beats[0]["text"]), SkeletonBattleLog.UI["fx_dead"])


func test_escape_becomes_escape_beat() -> void:
	var beats := _beats([{"turn": 1, "type": "escape", "actor": "p"}])
	assert_eq(String(beats[0]["kind"]), "escape")
	assert_eq(String(beats[0]["text"]), SkeletonBattleLog.UI["fx_escape"])


## 无飘字对应的事件类型（decision/status_applied/...）刻意不产 beat——不该刷屏。
func test_decision_event_produces_no_beat() -> void:
	var beats := _beats([{"turn": 1, "type": "decision", "actor": "p", "source": "slot", "row_id": "slot_0",
		"slot_index": 0, "skill_id": "skill.blade.x", "target_rule": "nearest_enemy", "target_ids": ["e"], "rule_fire": []}])
	assert_eq(beats.size(), 0)


# ---------- 2) hit+damage 合并 ----------

func test_hit_and_damage_merge_into_one_beat_on_target() -> void:
	var beats := _beats([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 26, "absorbed": 0, "to_hp": 26, "hp_loss": 26, "overkill": 0, "damage_breakdown": []},
	])
	assert_eq(beats.size(), 1)
	assert_eq(String(beats[0]["kind"]), "hit")
	assert_eq(String(beats[0]["unit"]), "e", "飘字应挂在受击方（target）而非出手方")
	assert_eq(String(beats[0]["text"]), "-26")


## 盾全挡下 hp_loss=0：主数字须显「盾N」而非「-0」（同 SkeletonBattleLog 的「命中 0 读起来像没打中」教训）。
func test_fully_absorbed_hit_shows_shield_amount_not_zero() -> void:
	var beats := _beats([
		{"turn": 1, "type": "hit", "actor": "e", "target": "p", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "e", "target": "p", "amount": 20, "absorbed": 20, "to_hp": 0, "hp_loss": 0, "overkill": 0, "damage_breakdown": []},
	])
	assert_eq(String(beats[0]["text"]), String(SkeletonBattleLog.UI["fx_absorbed"]) % [20])


func test_hit_without_following_damage_is_skipped_not_crashed() -> void:
	var beats := _beats([{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"}])
	assert_eq(beats.size(), 0)


# ---------- 3) damage_breakdown 归因后缀 ----------

func test_breakdown_suffix_takes_top_2_by_abs_diff_descending() -> void:
	var beats := _beats([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 12, "absorbed": 0, "to_hp": 12, "hp_loss": 12, "overkill": 0,
			"damage_breakdown": [
				{"stage": "raw", "source_id": "const.raw", "before": 30, "factor_bp": 10000, "after": 18},   # diff 12
				{"stage": "pincer", "source_id": "mob.pincer", "before": 15, "factor_bp": 12000, "after": 18}, # diff 3
				{"stage": "scale", "source_id": "const.scale", "before": 60, "factor_bp": 2000, "after": 12},  # diff 48（最大）
			]},
	])
	assert_eq(String(beats[0]["text"]), "-12(缩放48·起手12)", "取前 2 大 diff，降序排列")


## 平局须按 stage 在管线里的原始位置 tiebreak，否则 sort_custom 的不稳定性可能让同 report 渲出不同文本。
func test_breakdown_suffix_tiebreaks_equal_diffs_by_pipeline_order() -> void:
	var beats := _beats([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 10, "absorbed": 0, "to_hp": 10, "hp_loss": 10, "overkill": 0,
			"damage_breakdown": [
				{"stage": "raw", "source_id": "const.raw", "before": 20, "factor_bp": 10000, "after": 10},      # diff 10, idx 0
				{"stage": "variance", "source_id": "const.variance", "before": 10, "factor_bp": 9000, "after": 9},  # diff 1
				{"stage": "floor", "source_id": "const.floor", "before": 0, "factor_bp": 10000, "after": 10},    # diff 10, idx 2
			]},
	])
	assert_eq(String(beats[0]["text"]), "-10(起手10·下限10)", "并列时按管线原始顺序，raw(idx0) 先于 floor(idx2)")


func test_breakdown_suffix_omits_zero_diff_stages() -> void:
	var beats := _beats([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 10, "absorbed": 0, "to_hp": 10, "hp_loss": 10, "overkill": 0,
			"damage_breakdown": [
				{"stage": "resist", "source_id": "group.resist", "before": 10, "factor_bp": 10000, "after": 10},  # diff 0（S0 中性）
			]},
	])
	assert_eq(String(beats[0]["text"]), "-10", "diff=0 的 stage 对这一下毫无贡献，不该出现在后缀里")


func test_breakdown_suffix_empty_when_no_breakdown_field() -> void:
	var beats := _beats([
		{"turn": 1, "type": "hit", "actor": "p", "target": "e", "skill": "skill.blade.x"},
		{"turn": 1, "type": "damage", "actor": "p", "target": "e", "amount": 10, "absorbed": 0, "to_hp": 10, "hp_loss": 10, "overkill": 0},
	])
	assert_eq(String(beats[0]["text"]), "-10")


# ---------- 4) 坏输入不崩 ----------

func test_empty_report_yields_no_beats() -> void:
	assert_eq(SkeletonBattleView.build_beats({}, _setup()), [] as Array[Dictionary])


func test_error_report_yields_no_beats() -> void:
	assert_eq(SkeletonBattleView.build_beats({"error": "x"}, _setup()), [] as Array[Dictionary])


func test_null_setup_does_not_crash() -> void:
	var beats := SkeletonBattleView.build_beats(_report([{"turn": 1, "type": "turn_start"}]), null)
	assert_eq(beats.size(), 1, "无单位归属信息不影响不涉及单位的 beat（turn）")


# ---------- 5) 真战斗端到端 ----------

func test_real_duel_rival_produces_beats_end_to_end() -> void:
	var setup: EncounterSetup = EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER_PATH))
	assert_not_null(setup, "固定遭遇加载失败：%s" % [ENCOUNTER_PATH])
	var report: Dictionary = BattleSim.resolve(setup, SkeletonBattleScreen.BATTLE_SEED)
	assert_false(report.has("error"), "固定遭遇跑不出战报")
	var beats := SkeletonBattleView.build_beats(report, setup)
	assert_gt(beats.size(), 0, "真战斗应产出至少一个 beat")
	assert_gt(_find(beats, "hit"), -1, "duel_rival 应至少有一次命中")
	var real_ids: Array = []
	for u in setup.units:
		real_ids.append(String((u as Dictionary)["id"]))
	for b in beats:
		if String(b["unit"]) != "":
			assert_true(String(b["unit"]) in real_ids, "beat 的 unit 须是 setup 里真实存在的单位 id")


func test_same_seed_produces_identical_beats() -> void:
	var setup: EncounterSetup = EncounterSetup.from_json_string(FileAccess.get_file_as_string(ENCOUNTER_PATH))
	var a := SkeletonBattleView.build_beats(BattleSim.resolve(setup, 1), setup)
	var b := SkeletonBattleView.build_beats(BattleSim.resolve(setup, 1), setup)
	assert_eq(a, b)
