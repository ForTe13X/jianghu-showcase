extends GutTest
## 状态特效运行时单测（combat_lab T1.5/ST2+ST3）。覆盖设计 §7 机制验收：
##   1) stat_mods 读取（_eff_stat）：定值加性、linear ×stacks、none 不放大、夹取非负、非 mod 键不变；
##   2) 状态实例化/叠层合并（_apply_status_instance）：新附着落三件套 + 事件；refresh_duration/add_stacks/both
##      三 stack_rule 合并；max_stacks 封顶（初始 & 加层）；缺 StatusDef fail-loud 降级；
##   3) 回合 tick（_tick_statuses）：duration−−、永久不减、归 0 到期移除 + 墓碑清零 + status_expired；
##   4) 集成（resolve_with）：起手 status 经装配 → 回合起始 tick → 到期生命周期；stat_mods 真的改行动序。
##   5) **ST3 眩晕门**（_is_stunned / _take_turn / resolve）：action_gate==skip → 跳决策/行动 + emit stunned；
##   6) **ST3 dot 结算**（_tick_statuses）：定值扣血、linear ×stacks、不减防御、到期回合仍 dot、非 dot 状态不扣血、
##      dot 回合起始致死经 _check_terminal 判胜负。
## 数值全整数、determinism 由 test_battle_sim 主覆盖。

var _catalog: Dictionary   # {status_id: StatusDef}，production 加载路径


func before_all() -> void:
	_catalog = BattleAssembler.load_libs()["statuses"]


# ---------- 夹具 ----------

func _unit(overrides: Dictionary = {}) -> Dictionary:
	var u := {
		"side": "player", "zone": "z", "cell": [0, 0], "hp": 100, "hp_max": 100,
		"qi": 0, "qi_max": 0, "shield": 0, "escape_progress": 0, "escape_threshold": 3,
		"qi_regen": 0, "onfield": true, "wave": 0,
		"attack": 20, "defense": 10, "speed": 10, "evasion": 5,
		"roles": [], "statuses": [], "status_durations": {}, "status_stacks": {},
		"cooldowns": {}, "charges_spent": {}, "threat_from": {},
	}
	for k in overrides:
		u[k] = overrides[k]
	return u


func _state(uid: String, unit: Dictionary) -> Dictionary:
	return {"turn": 0, "result": "", "units": {uid: unit}}


func _ctx(defs: Variant = null) -> Dictionary:
	return {
		"status_defs": defs if defs != null else _catalog,
		"loadout_of": {}, "loadouts": {}, "events": [], "turn": 1,
	}


# ---------- 1) _eff_stat：stat_mods 读取 ----------

func test_eff_stat_linear_scaling_by_stacks() -> void:
	# chill: speed -2 · linear。base 10 - 2×stacks。
	var st := _state("u", _unit({"speed": 10, "statuses": ["status.chill"], "status_stacks": {"status.chill": 3}}))
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "speed"), 4, "3 层寒气：10 - 2×3 = 4")
	st["units"]["u"]["status_stacks"]["status.chill"] = 1
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "speed"), 8, "1 层寒气：10 - 2×1 = 8")


func test_eff_stat_clamps_nonnegative() -> void:
	# §8 拍板：结果夹取非负（不产负速度/负闪避）。
	var st := _state("u", _unit({"speed": 1, "statuses": ["status.chill"], "status_stacks": {"status.chill": 3}}))
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "speed"), 0, "1 - 6 = -5 → 夹取 0")


func test_eff_stat_scaling_none_is_fixed() -> void:
	# cripple: attack -3 / speed -2 · stack_scaling none → 不随 stacks 放大（此处 stacks 记 1，max 1）。
	var st := _state("u", _unit({"attack": 20, "speed": 10, "defense": 10,
		"statuses": ["status.cripple"], "status_stacks": {"status.cripple": 1}}))
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "attack"), 17, "致残 attack 20-3=17")
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "speed"), 8, "致残 speed 10-2=8")
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "defense"), 10, "致残不含 defense mod → 原值")


func test_eff_stat_no_status_is_raw() -> void:
	var st := _state("u", _unit({"attack": 20}))
	assert_eq(BattleSim._eff_stat(st, _ctx(), "u", "attack"), 20, "无状态 → raw")


# ---------- 1b) L-背水：血少攻高连续 hp-派生 attack（DP2 §9-3）----------
# 纯函数 low_hp_attack_ramp_bonus（曲线数学）+ _eff_stat 接线（只作用 attack、随缺血放大、满血 0）。

func test_low_hp_ramp_pure_boundaries() -> void:
	# 满血 → 0（前置条件定价，§0.5）；濒死(hp=0) → 满额 cap；中间线性；整除 floor（硬约束 #3）。
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(100, 100, 60), 0, "满血 → 0 加成")
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(0, 100, 60), 60, "hp=0 → 满额 cap")
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(50, 100, 60), 30, "缺血 50% → cap/2（线性定值加性 §8.1）")
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(75, 100, 60), 15, "缺血 25% → cap/4")
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(67, 100, 60), 19, "整除 floor：60×33/100=19.8→19（无超越函数）")


func test_low_hp_ramp_pure_clamps_and_inactive() -> void:
	# hp<0（reducer 可写负，见结算契约④）→ clamp 到 cap 不超上限；cap<=0 或 hp_max<=0 → 0（未激活/防除零）。
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(-20, 100, 60), 60, "hp<0 → clamp 到 cap，不超上限")
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(10, 100, 0), 0, "cap<=0 = 未激活 → 0")
	assert_eq(BattleSim.low_hp_attack_ramp_bonus(10, 0, 60), 0, "hp_max<=0 防除零 → 0")


func _beishui_ctx() -> Dictionary:
	# 合成 status.beishui（不依赖 seed 文件的具体 cap，测试自持 cap=60）。
	return _ctx({"status.beishui": StatusDef.from_dict({"id": "status.beishui", "low_hp_attack_ramp": 60})})


func test_eff_stat_low_hp_ramp_only_attack_and_scales() -> void:
	# 缺血 75%（hp 25/100）→ 60×75/100 = 45；eff_attack = 24 + 45 = 69。
	var st := _state("u", _unit({"hp": 25, "hp_max": 100, "attack": 24,
		"statuses": ["status.beishui"], "status_stacks": {"status.beishui": 1}}))
	assert_eq(BattleSim._eff_stat(st, _beishui_ctx(), "u", "attack"), 69, "背水在 _eff_stat(attack) 叠加 hp-派生项（24+45）")
	assert_eq(BattleSim._eff_stat(st, _beishui_ctx(), "u", "defense"), 10, "背水**只作用 attack**：defense 不受 ramp 影响")
	assert_eq(BattleSim._eff_stat(st, _beishui_ctx(), "u", "speed"), 10, "背水不影响 speed")


func test_eff_stat_low_hp_ramp_full_hp_is_identity() -> void:
	# 满血 → 0 加成（§0.5 定价通道：满血不触发，加成只在危险区可用）。
	var st := _state("u", _unit({"hp": 100, "hp_max": 100, "attack": 24,
		"statuses": ["status.beishui"], "status_stacks": {"status.beishui": 1}}))
	assert_eq(BattleSim._eff_stat(st, _beishui_ctx(), "u", "attack"), 24, "满血 → 背水 0 加成（前置条件定价）")


func test_eff_stat_low_hp_ramp_stacks_with_stat_mods() -> void:
	# 背水 hp-派生项与 stat_mods 是**同 status 内的两条独立加性项**——此处用两个状态共存证明叠加不互斥：
	# cripple attack-3 + 背水（缺血 50% → 30）→ 20 - 3 + 30 = 47。
	var defs := {
		"status.cripple": _catalog["status.cripple"],
		"status.beishui": StatusDef.from_dict({"id": "status.beishui", "low_hp_attack_ramp": 60}),
	}
	var st := _state("u", _unit({"hp": 50, "hp_max": 100, "attack": 20,
		"statuses": ["status.cripple", "status.beishui"],
		"status_stacks": {"status.cripple": 1, "status.beishui": 1}}))
	assert_eq(BattleSim._eff_stat(st, _ctx(defs), "u", "attack"), 47, "20 − 3(致残) + 30(背水缺血50%) = 47（定值加性叠加）")


# ---------- 2) _apply_status_instance：实例化 + 叠层合并 ----------

func test_apply_fresh_sets_triple_and_event() -> void:
	var st := _state("u", _unit())
	st = BattleSim._apply_status_instance(st, _ctx(), "u", "status.chill", 1, 2, "test")
	var u: Dictionary = st["units"]["u"]
	assert_eq(u["statuses"], ["status.chill"], "新附着 → 成员 id 入数组")
	assert_eq(u["status_durations"], {"status.chill": 2}, "duration 落位")
	assert_eq(u["status_stacks"], {"status.chill": 1}, "stacks 落位")


func test_apply_refresh_duration_rule() -> void:
	# chill = refresh_duration：重复施加只刷 duration，层不变。
	var ctx := _ctx()
	var st := _state("u", _unit())
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.chill", 1, 2, "test")
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.chill", 1, 5, "test")
	var u: Dictionary = st["units"]["u"]
	assert_eq(int(u["status_durations"]["status.chill"]), 5, "refresh_duration → 刷到新 duration 5")
	assert_eq(int(u["status_stacks"]["status.chill"]), 1, "refresh_duration → 层不变（仍 1）")
	# 末次事件标 merged。
	var last: Dictionary = ctx["events"][-1]
	assert_eq(last["type"], "status_applied")
	assert_true(last["merged"], "重复施加 → merged=true")


func test_apply_add_stacks_and_max_cap() -> void:
	# bleed = add_stacks · max_stacks 3：重复施加加层封顶，duration 不刷。
	var ctx := _ctx()
	var st := _state("u", _unit())
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.bleed", 1, 4, "test")
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.bleed", 1, 9, "test")
	assert_eq(int(st["units"]["u"]["status_stacks"]["status.bleed"]), 2, "add_stacks → 1+1=2 层")
	assert_eq(int(st["units"]["u"]["status_durations"]["status.bleed"]), 4, "add_stacks 不刷 duration（仍 4）")
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.bleed", 1, 9, "test")
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.bleed", 1, 9, "test")
	assert_eq(int(st["units"]["u"]["status_stacks"]["status.bleed"]), 3, "封顶 max_stacks=3（不越界）")


func test_apply_fresh_caps_initial_stacks() -> void:
	# 新附着的初始 stacks 也夹 max_stacks（bleed max 3，eff_stacks 5 → 3）。
	var st := _state("u", _unit())
	st = BattleSim._apply_status_instance(st, _ctx(), "u", "status.bleed", 5, 4, "test")
	assert_eq(int(st["units"]["u"]["status_stacks"]["status.bleed"]), 3, "初始 stacks 夹 max 3")


func test_apply_both_rule() -> void:
	# 无 seed 用 both；合成 StatusDef 覆盖该分支：加层 + 刷时长。
	var both := StatusDef.from_dict({"id": "status.test_both", "max_stacks": 5, "stack_rule": "both", "stack_scaling": "none"})
	var ctx := _ctx({"status.test_both": both})
	var st := _state("u", _unit())
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.test_both", 2, 3, "test")
	st = BattleSim._apply_status_instance(st, ctx, "u", "status.test_both", 2, 7, "test")
	assert_eq(int(st["units"]["u"]["status_stacks"]["status.test_both"]), 4, "both → 加层 2+2=4")
	assert_eq(int(st["units"]["u"]["status_durations"]["status.test_both"]), 7, "both → 刷时长 7")


func test_apply_missing_def_degrades_failloud() -> void:
	# 缺 StatusDef（内容错）→ push_error 后仍降级 refresh 单实例（成员 id 不丢）。
	var st := _state("u", _unit())
	st = BattleSim._apply_status_instance(st, _ctx(), "u", "status.ghost", 1, 3, "test")
	assert_true((st["units"]["u"]["statuses"] as Array).has("status.ghost"), "降级仍落成员 id")
	assert_push_error("无 StatusDef")


# ---------- 3) _tick_statuses：回合 tick ----------

func test_tick_decrements_duration() -> void:
	var ctx := _ctx()
	var st := _state("u", _unit({"statuses": ["status.chill"],
		"status_durations": {"status.chill": 3}, "status_stacks": {"status.chill": 1}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	var next: Dictionary = Reducer.apply(st, deltas)
	assert_eq(int(next["units"]["u"]["status_durations"]["status.chill"]), 2, "duration 3→2")
	assert_true((next["units"]["u"]["statuses"] as Array).has("status.chill"), "未到期 → 仍是成员")
	assert_eq(ctx["events"][-1]["type"], "status_tick", "发 status_tick")
	assert_eq(int(ctx["events"][-1]["duration"]), 2, "tick 事件带新 duration")


func test_tick_expires_at_zero() -> void:
	var ctx := _ctx()
	var st := _state("u", _unit({"statuses": ["status.chill"],
		"status_durations": {"status.chill": 1}, "status_stacks": {"status.chill": 2}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	var next: Dictionary = Reducer.apply(st, deltas)
	assert_false((next["units"]["u"]["statuses"] as Array).has("status.chill"), "归 0 → 成员移除")
	assert_eq(int(next["units"]["u"]["status_durations"]["status.chill"]), 0, "duration 墓碑清 0")
	assert_eq(int(next["units"]["u"]["status_stacks"]["status.chill"]), 0, "stacks 墓碑清 0")
	assert_eq(ctx["events"][-1]["type"], "status_expired", "发 status_expired")


func test_tick_permanent_never_decrements() -> void:
	# duration -1 永久：不递减、不到期，仍发 tick。
	var ctx := _ctx()
	var st := _state("u", _unit({"statuses": ["status.net"],
		"status_durations": {"status.net": -1}, "status_stacks": {"status.net": 1}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	assert_eq(deltas.size(), 0, "永久状态无 duration 变更 delta")
	assert_eq(ctx["events"][-1]["type"], "status_tick", "永久状态仍发 status_tick")
	assert_eq(int(ctx["events"][-1]["duration"]), -1, "tick 事件报永久 -1")


# ---------- 4) 集成（resolve_with）----------

## 只普攻的合成 loadout（无技能槽）→ 不额外施加 status，隔离被测状态的生命周期。
func _plain_libs() -> Dictionary:
	var libs := BattleAssembler.load_libs()
	libs = libs.duplicate(true)
	libs["loadouts"]["npc.test.plain"] = LoadoutDef.from_dict({
		"character_id": "npc.test.plain", "stance": "kill", "slots": []})
	return libs


func _durable_duel(player_statuses: Array) -> EncounterSetup:
	# 双方高血高防低攻 → 战斗久拖（够观测 tick/到期）；player 起手带 player_statuses。
	return EncounterSetup.from_dict({
		"id": "encounter.test.st2", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "defense": 999, "attack": 1, "speed": 10},
					"statuses": player_statuses}, "loadout_id": "npc.test.plain"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 999, "defense": 999, "attack": 1, "speed": 9}},
				"loadout_id": "npc.test.plain"},
		],
	})


func _first_decision_actor(rep: Dictionary) -> String:
	for ev in rep["events"]:
		if ev["type"] == "decision":
			return ev["actor"]
	return ""


func test_initial_status_ticks_and_expires_via_resolve() -> void:
	# 起手 chill duration 2：装配落位 → turn1 起始 tick→1 → turn2 起始到期。
	var libs := _plain_libs()
	var arena := BattleAssembler.load_arena("topology.arena.standoff")
	var setup := _durable_duel([{"status_id": "status.chill", "stacks": 1, "duration": 2}])
	var rep := BattleSim.resolve_with(setup, 1, [], libs, arena)
	var ticks: Array = []
	var expired := false
	for ev in rep["events"]:
		if ev.get("actor", "") == "p" and ev.get("status", "") == "status.chill":
			if ev["type"] == "status_tick":
				ticks.append(int(ev["duration"]))
			elif ev["type"] == "status_expired":
				expired = true
	assert_eq(ticks[0], 1, "turn1 起始 tick：duration 2→1")
	assert_true(expired, "duration 归 0 → status_expired")
	assert_false((rep["final_state"]["units"]["p"]["statuses"] as Array).has("status.chill"), "到期后成员移除")
	assert_eq(int(rep["final_state"]["units"]["p"]["status_durations"]["status.chill"]), 0, "到期墓碑 duration=0")


func test_stat_mods_reorder_act_order_via_resolve() -> void:
	# player speed 10 > enemy 9 → 无状态时 player 先手；带 chill（-2·长时长）→ 有效速 8 < 9 → enemy 先手。
	var libs := _plain_libs()
	var arena := BattleAssembler.load_arena("topology.arena.standoff")
	var no_chill := BattleSim.resolve_with(_durable_duel([]), 1, [], libs, arena)
	assert_eq(_first_decision_actor(no_chill), "p", "无减速：player（速 10）先手")
	var chilled := BattleSim.resolve_with(_durable_duel([{"status_id": "status.chill", "stacks": 1, "duration": 9}]), 1, [], libs, arena)
	assert_eq(_first_decision_actor(chilled), "e", "带寒气：player 有效速 8 < 敌 9 → enemy 先手")


# ---------- 5) ST3 眩晕门（_is_stunned / _take_turn / resolve）----------

func _find_event(ctx: Dictionary, type: String) -> Variant:
	for e in ctx["events"]:
		if e["type"] == type:
			return e
	return null


func test_is_stunned_detects_skip_gate() -> void:
	var st := _state("u", _unit({"statuses": ["status.stun"],
		"status_durations": {"status.stun": 2}, "status_stacks": {"status.stun": 1}}))
	assert_true(BattleSim._is_stunned(st, _ctx(), "u"), "带 action_gate==skip 状态 → 眩晕")


func test_is_stunned_false_for_non_gate_status() -> void:
	var st := _state("u", _unit({"statuses": ["status.chill"],
		"status_durations": {"status.chill": 2}, "status_stacks": {"status.chill": 1}}))
	assert_false(BattleSim._is_stunned(st, _ctx(), "u"), "chill（action_gate none）不眩晕")


func test_is_stunned_false_when_clean() -> void:
	assert_false(BattleSim._is_stunned(_state("u", _unit()), _ctx(), "u"), "无状态 → 不眩晕")


func test_take_turn_stunned_skips_and_emits() -> void:
	# 眩晕门在决策前短路：_take_turn 直接返回（不触 arena/loadout），emit stunned、无 decision。
	var ctx := _ctx()
	var st := _state("u", _unit({"statuses": ["status.stun"],
		"status_durations": {"status.stun": 2}, "status_stacks": {"status.stun": 1}}))
	BattleSim._take_turn(st, ctx, "u")
	var types: Array = []
	for e in ctx["events"]:
		types.append(e["type"])
	assert_has(types, "stunned", "眩晕单位发 stunned")
	assert_does_not_have(types, "decision", "眩晕单位不产决策")
	assert_eq((_find_event(ctx, "stunned"))["actor"], "u")


func test_stun_gate_skips_action_via_resolve() -> void:
	# 起手 stun duration 3：回合起始 tick 后 回合1/2 仍是成员 → 跳 2 次；回合3 到期 → player 首次决策。
	var libs := _plain_libs()
	var arena := BattleAssembler.load_arena("topology.arena.standoff")
	var setup := _durable_duel([{"status_id": "status.stun", "stacks": 1, "duration": 3}])
	var rep := BattleSim.resolve_with(setup, 1, [], libs, arena)
	var p_stun_turns: Array = []
	var p_first_decision: int = -1
	var e_acted_turn1 := false
	for ev in rep["events"]:
		if ev["type"] == "stunned" and ev.get("actor", "") == "p":
			p_stun_turns.append(int(ev["turn"]))
		elif ev["type"] == "decision" and ev.get("actor", "") == "p" and p_first_decision < 0:
			p_first_decision = int(ev["turn"])
		elif ev["type"] == "decision" and ev.get("actor", "") == "e" and int(ev["turn"]) == 1:
			e_acted_turn1 = true
	assert_eq(p_stun_turns, [1, 2], "duration 3 stun → 跳回合 1/2")
	assert_eq(p_first_decision, 3, "回合 3 stun 到期 → player 首次决策")
	assert_true(e_acted_turn1, "只有被眩晕者跳过：敌回合 1 照常行动")


# ---------- 6) ST3 dot 结算（_tick_statuses）----------

func test_dot_flat_deducts_hp_ignoring_defense() -> void:
	# bleed amount 5·1 层：定值 -5，defense 999 不减免（绕高防）。
	var ctx := _ctx()
	var st := _state("u", _unit({"hp": 100, "defense": 999, "statuses": ["status.bleed"],
		"status_durations": {"status.bleed": 3}, "status_stacks": {"status.bleed": 1}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	var next: Dictionary = Reducer.apply(st, deltas)
	assert_eq(int(next["units"]["u"]["hp"]), 95, "dot -5（定值，不减防御）")
	var dot_ev: Variant = _find_event(ctx, "status_dot")
	assert_not_null(dot_ev, "发 status_dot")
	assert_eq(int(dot_ev["amount"]), 5, "dot amount 5")
	assert_eq(dot_ev["damage_type"], "physical", "bleed = physical")


func test_dot_linear_scales_by_stacks() -> void:
	# poison amount 4 internal·linear·2 层 → -8。
	var ctx := _ctx()
	var st := _state("u", _unit({"hp": 100, "statuses": ["status.poison"],
		"status_durations": {"status.poison": 3}, "status_stacks": {"status.poison": 2}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	var next: Dictionary = Reducer.apply(st, deltas)
	assert_eq(int(next["units"]["u"]["hp"]), 92, "poison 4×2 层 = -8")
	assert_eq((_find_event(ctx, "status_dot"))["damage_type"], "internal", "poison = internal")


func test_dot_fires_on_expiry_turn() -> void:
	# bleed duration 1：成员在移除前结算 → 到期回合仍 dot 一次（duration N 恰 dot N 次）。
	var ctx := _ctx()
	var st := _state("u", _unit({"hp": 100, "statuses": ["status.bleed"],
		"status_durations": {"status.bleed": 1}, "status_stacks": {"status.bleed": 1}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	var next: Dictionary = Reducer.apply(st, deltas)
	assert_eq(int(next["units"]["u"]["hp"]), 95, "到期回合仍 dot 一次 -5")
	assert_false((next["units"]["u"]["statuses"] as Array).has("status.bleed"), "同回合到期移除")
	assert_not_null(_find_event(ctx, "status_dot"), "有 dot 事件")
	assert_not_null(_find_event(ctx, "status_expired"), "有 expired 事件")


func test_non_dot_status_no_dot_event() -> void:
	# chill 无 dot → 只 tick 不扣血。
	var ctx := _ctx()
	var st := _state("u", _unit({"hp": 100, "statuses": ["status.chill"],
		"status_durations": {"status.chill": 3}, "status_stacks": {"status.chill": 1}}))
	var deltas: Array = []
	BattleSim._tick_statuses(st, ctx, "u", deltas)
	var next: Dictionary = Reducer.apply(st, deltas)
	assert_eq(int(next["units"]["u"]["hp"]), 100, "chill 不扣血")
	assert_null(_find_event(ctx, "status_dot"), "无 dot 事件")


func test_dot_kill_resolves_at_turn_start() -> void:
	# 敌 hp 3 带流血 5 → 回合起始 dot 致死 → _check_terminal 立即判 win（不待玩家行动）。
	var libs := _plain_libs()
	var arena := BattleAssembler.load_arena("topology.arena.standoff")
	var setup := EncounterSetup.from_dict({
		"id": "encounter.test.dotkill", "topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line",
				"character": {"id": "npc.p", "stats": {"hp": 999, "defense": 5, "attack": 1, "speed": 10}},
				"loadout_id": "npc.test.plain"},
			{"id": "e", "side": "enemy", "zone": "enemy_line",
				"character": {"id": "npc.e", "stats": {"hp": 3, "defense": 5, "attack": 1, "speed": 9},
					"statuses": [{"status_id": "status.bleed", "stacks": 1, "duration": 5}]},
				"loadout_id": "npc.test.plain"},
		],
	})
	var rep := BattleSim.resolve_with(setup, 1, [], libs, arena)
	assert_eq(rep["result"], "win", "敌回合起始被 dot 击杀 → win")
	assert_eq(int(rep["turns"]), 1, "回合 1 起始即结算")
	assert_true(int(rep["final_state"]["units"]["e"]["hp"]) <= 0, "敌 hp≤0")


# ---------- 7) ST4b：控制 build 打赢 1v3（vision 端到端）----------
# 用户 vision「多打少取胜靠控制特效」的可执行守卫：seed 内容（雷音拳 AoE 眩晕 + chen_yu.control build）
# 打赢真实 skirmish_control_1v3 遭遇（1v3 standoff），而**同拓扑同敌**的朴素 build（skirmish_1v3）0 胜。
# 直接对照证明「控制流 build 破群殴」成立（机制 = 眩晕跳回合让敌少打，玩家续命逐个击破）。

func _sweep_wins(scenario: String, seeds: int) -> Dictionary:
	# 真实盘面（production 内容库）扫 seed 1..seeds，返回 {wins, stun_on_enemy}。
	var libs := BattleAssembler.load_libs()
	var setup := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/%s.json" % scenario))
	assert_not_null(setup, "遭遇应加载：%s" % scenario)
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var wins := 0
	var stun_on_enemy := false
	for i in range(seeds):
		var rep := BattleSim.resolve_with(setup, i + 1, [], libs, arena)
		if String(rep["result"]) == "win":
			wins += 1
		for ev in (rep["events"] as Array):
			var e: Dictionary = ev
			if String(e.get("type", "")) == "status_applied" and String(e.get("status", "")) == "status.stun" \
				and String(e.get("actor", "")).begins_with("thug"):
				stun_on_enemy = true
	return {"wins": wins, "stun_on_enemy": stun_on_enemy}


func test_control_build_wins_1v3_nonzero() -> void:
	var r := _sweep_wins("skirmish_control_1v3", 40)
	# vision 判据 = 非 0 胜率（实测 ~76%；下界取 10/40 = 25% 远低于实测，防随机抖动误红）。
	assert_gt(int(r["wins"]), 10, "控制 build 应在 1v3 有可观胜率（非 0，vision 解锁）")
	assert_true(bool(r["stun_on_enemy"]), "雷音拳应对敌施加 status.stun（控制机制真的发动）")


func test_naive_build_still_loses_1v3() -> void:
	# A/B 对照：同拓扑同敌的朴素 build（chen_yu，无 AoE 眩晕）仍 0 胜 → 差异全归控制机制。
	var r := _sweep_wins("skirmish_1v3", 40)
	assert_eq(int(r["wins"]), 0, "朴素 build 1v3 仍 0 胜（控制特效外无翻盘手段=正确群殴设计）")


# ---------- 断言 #5：捕网手 net 门 + 集火 vs 默认目标规则 escape A/B ----------
# 突围 escape 遭遇（encircle）：捕网手施 status.net 禁玩家轻功（撤离门封）；砍倒捕网手 = 断网源 → 撤离门开。
# 「优先集火 controller」变体逃脱率显著高于「默认目标规则」变体（留着捕网手恒被网）→ 断言 #5 的可执行守卫
# （真实内容盘面，非合成）。断言 #5 数值判定在 SimAnalysis._cross_assert_5（test_sim_analysis），此处守机制因果。

func _sweep_escapes(scenario: String, seeds: int) -> Dictionary:
	var libs := BattleAssembler.load_libs()
	var setup := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/%s.json" % scenario))
	assert_not_null(setup, "遭遇应加载：%s" % scenario)
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var escapes := 0
	var net_on_player := false
	var flee_immobilized := false
	for i in range(seeds):
		var rep := BattleSim.resolve_with(setup, i + 1, [], libs, arena)
		if String(rep["result"]) == "escape":
			escapes += 1
		for ev in (rep["events"] as Array):
			var e: Dictionary = ev
			if String(e.get("type", "")) == "status_applied" and String(e.get("status", "")) == "status.net" \
				and String(e.get("actor", "")) == "player":
				net_on_player = true
			if String(e.get("type", "")) == "decision" and String(e.get("actor", "")) == "player":
				for rf in (e.get("rule_fire", []) as Array):
					if String((rf as Dictionary).get("reason", "")) == "immobilized":
						flee_immobilized = true
	return {"escapes": escapes, "net_on_player": net_on_player, "flee_immobilized": flee_immobilized}


func test_net_gates_player_flee() -> void:
	# 捕网手对玩家施 status.net → 撤离行被 immobilized 门拦（捕网禁轻功，C6 门 × ST3 net 收编真的联动）。
	var r := _sweep_escapes("encircle_breakout_default", 20)
	assert_true(bool(r["net_on_player"]), "捕网手应对玩家施 status.net（禁轻功机制发动）")
	assert_true(bool(r["flee_immobilized"]), "被网时撤离行应 skip immobilized（捕网禁轻功门联动）")


func test_focus_controller_escapes_more_than_default() -> void:
	# A/B：优先集火捕网手 vs 默认目标规则，同拓扑同敌仅换玩家目标规则。集火砍倒网源 → 逃脱率显著更高。
	# 实测 seed 1..40：集火 16 脱离 / 默认 2 脱离（差 14 ≈ 35pp）；下界取 default+8 防随机抖动误红。
	var focus := _sweep_escapes("encircle_breakout_focus", 40)
	var default := _sweep_escapes("encircle_breakout_default", 40)
	assert_gt(int(focus["escapes"]), int(default["escapes"]) + 8, "集火捕网手逃脱数应显著高于默认目标规则（断言 #5 ≥20pp 的机制守卫）")


# ---------- 断言 #3（1v6）：传奇备战 build 硬实力突围（雷神印封印 + 战神诀越战越勇）----------
# 一对六围捕 breakout：雷神印（AoE 100% 眩晕封印）保命 → 战神诀 on_kill 叠 status.zhanyi（越战越勇，
# attack 越战越强）加速 thin 4 → 开撤离窗 → 逃脱。用户 vision「1v6 靠硬实力（build/机制协同 stats 提升），
# 不借地形」的可执行守卫（真实内容盘面，非合成）；数值判定在 SimAnalysis（test_sim_analysis），此处守机制因果。

func test_legend_1v6_breakout_escapes_via_hardpower() -> void:
	var libs := BattleAssembler.load_libs()
	var setup := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/encircle_breakout_1v6_master.json"))
	assert_not_null(setup, "1v6 master 遭遇应加载")
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var escapes := 0
	var zhanyi_on_player := false
	var stun_on_enemy := false
	for i in range(40):
		var rep := BattleSim.resolve_with(setup, i + 1, [], libs, arena)
		if String(rep["result"]) == "escape":
			escapes += 1
		for ev in (rep["events"] as Array):
			var e: Dictionary = ev
			var t := String(e.get("type", ""))
			if t == "status_applied" and String(e.get("status", "")) == "status.zhanyi" and String(e.get("actor", "")) == "player":
				zhanyi_on_player = true
			elif t == "status_applied" and String(e.get("status", "")) == "status.stun":
				stun_on_enemy = true
	# 实测 seed 1..40 ~78% 逃脱；下界取 20/40 = 50% 远低于实测防随机抖动误红。
	assert_gt(escapes, 20, "传奇备战 build 应在 1v6 围捕突围有可观逃脱率（硬实力 = 封印保命 + 越战越勇雪球）")
	assert_true(zhanyi_on_player, "战神诀 on_kill 应对玩家叠 status.zhanyi（越战越勇机制发动）")
	assert_true(stun_on_enemy, "雷神印应对敌施 status.stun（AoE 封印保命机制发动）")


# ---------- 6) P0 玻璃大炮 + 门派 debuff config 区分度（断言 #7 载体）----------

const CFG_DIR := "res://labs/combat_lab/data/encounters/"

func _resolve_config(scenario: String, seed: int) -> Dictionary:
	var libs := BattleAssembler.load_libs()
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(CFG_DIR + scenario + ".json"))
	var arena := BattleAssembler.load_arena(setup.topology_id)
	return BattleSim.resolve_with(setup, seed, [], libs, arena)


func test_glass_cannon_self_buffs_at_battle_start() -> void:
	# 玻璃大炮 = 纯内容零机制：mindlaw.poyao_jue on_battle_start → apply_status(self, status.poyao{attack+/defense−})。
	# 认真 build 玩家开局即挂 poyao（成对 stat_mods），_eff_stat 读取 → 攻升防降。朴素 build 无 passive → 不挂。
	var serious := _resolve_config("skirmish_config_serious", 1)
	var applied_poyao := false
	var fired_passive := false
	for ev in serious["events"]:
		var t: String = ev["type"]
		if t == "status_applied" and String(ev.get("actor", "")) == "player" and String(ev.get("status", "")) == "status.poyao":
			applied_poyao = true
		elif t == "passive" and String(ev.get("passive", "")) == "mindlaw.poyao_jue":
			fired_passive = true
	assert_true(applied_poyao, "玻璃大炮开局自 buff status.poyao（施于自身，无掷骰无伤害）")
	assert_true(fired_passive, "破釜诀 on_battle_start 被动发动")

	var naive := _resolve_config("skirmish_config_naive", 1)
	var naive_has_poyao := false
	for ev in naive["events"]:
		if ev["type"] == "status_applied" and String(ev.get("status", "")) == "status.poyao":
			naive_has_poyao = true
	assert_false(naive_has_poyao, "朴素 L0 无 passive → 不挂玻璃大炮（config 对照干净）")


func test_serious_config_wins_more_than_naive() -> void:
	# 断言 #7 载体端到端守卫：同 1v2 tanky 遭遇，认真配置（门派 debuff AoE 侵蚀双敌 + 玻璃大炮爆发）胜率显著高于
	# 朴素 L0（默认通用攻击）。矩阵精确 ≥25pp；此处只作方向性回归哨兵（认真 > 朴素，确定性 seed 1..24）。
	var serious_wins := 0
	var naive_wins := 0
	for i in 24:
		if String(_resolve_config("skirmish_config_serious", 1 + i)["result"]) == "win":
			serious_wins += 1
		if String(_resolve_config("skirmish_config_naive", 1 + i)["result"]) == "win":
			naive_wins += 1
	assert_gt(serious_wins, naive_wins,
		"认真配置胜率 > 朴素（%d vs %d / 24 seed）——门派 debuff + 玻璃大炮 > L0 模板" % [serious_wins, naive_wins])
