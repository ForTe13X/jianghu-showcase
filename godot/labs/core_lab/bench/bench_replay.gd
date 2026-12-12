extends SceneTree
## S8 benchmark：典型 1v6 战斗规模的纯 GDScript resolve 耗时（验证 ADR-0001 性能前提）。
## 非测试、非 core 沉淀——一次性可复现的度量脚本，故置于 core_lab 下（受 check_gd/check_rng 双门覆盖），
## 不进 godot/core/。跑法（headless，-s SceneTree 脚本）：
##   godot --headless --path godot -s res://labs/core_lab/bench/bench_replay.gd
## 结果记入 godot/labs/core_lab/STATUS.md。用 ReplayHarness 串起真实核心链（RngService→Reducer→StateHash），
## 故量到的是「确定性核心解算一场战斗」的真实开销，而非孤立微基准。
##
## 战斗规模模型（1 主角 vs 6 敌 = 7 单位；回合制）：
##   每回合 = 一个 replay step：7 个行动者各出手一次（掷 battle 流选目标+伤害 → 扣目标血、扣自身耐力）。
##   → 每回合 ACTORS*2 条 WorldDelta；harness 每回合后算一次 StateHash（= 每回合可 checkpoint 的开销）。
##   ROUNDS 回合 → 每场 ROUNDS 次 Reducer.apply（各深拷贝整个 7 单位 state）+ ROUNDS 次 StateHash。
## 这刻意把 immutable reducer 的深拷贝、命名流抽取、canonical 哈希都算进「一场战斗」的成本里。

const ROUNDS := 30
const ACTORS := 7
const WARMUP_BATTLES := 30
const TIMED_BATTLES := 500


func _initialize() -> void:
	var init := _make_battle_state()
	var steps := _make_round_steps()

	# 预热（触发首次分配路径，稳住测量）。
	for i in WARMUP_BATTLES:
		if ReplayHarness.run(1000 + i, init, steps) == null:
			push_error("bench: 预热战斗失败")
			quit(1)
			return

	var t0 := Time.get_ticks_usec()
	for i in TIMED_BATTLES:
		var r: Variant = ReplayHarness.run(2000 + i, init, steps)
		if r == null:
			push_error("bench: 计时战斗失败")
			quit(1)
			return
	var total_us := Time.get_ticks_usec() - t0

	var deltas_per_battle := ROUNDS * ACTORS * 2
	var per_battle_ms := float(total_us) / float(TIMED_BATTLES) / 1000.0
	var thousand_battles_s := per_battle_ms  # ms×1000场 /1000ms = s

	print("=== ReplayHarness 1v6 战斗 benchmark ===")
	print("engine            : ", Engine.get_version_info()["string"])
	print("规模/场            : %d 回合 × %d 行动者 = %d WorldDelta + %d StateHash + %d Reducer.apply"
		% [ROUNDS, ACTORS, deltas_per_battle, ROUNDS, ROUNDS])
	print("计时样本          : %d 场（另 %d 场预热）" % [TIMED_BATTLES, WARMUP_BATTLES])
	print("总耗时            : %.1f ms（%d 场）" % [float(total_us) / 1000.0, TIMED_BATTLES])
	print("每场 resolve      : %.3f ms" % per_battle_ms)
	print("投影 1000 场       : %.2f s（ADR-0001「离线千场模拟」前提）" % thousand_battles_s)
	quit()


## 初态：7 个单位（u0..u6），各 hp/stamina/attack + 空 tags。纯整数、String 键 → canonical。
func _make_battle_state() -> Dictionary:
	var units := {}
	for i in ACTORS:
		units["u%d" % i] = {"hp": 100, "stamina": 50, "attack": 10, "tags": []}
	return {"round": 0, "units": units}


## 每回合一个 step：7 行动者各掷 battle 流选目标+伤害，产出扣血/扣耐力的 WorldDelta。
## producer 只读 state；目标在 [0, ACTORS) 内随机（含自身，benchmark 不做存活/阵营逻辑，纯规模压测）。
func _make_round_steps() -> Array:
	var steps: Array = []
	for _r in ROUNDS:
		steps.append(func(rng: RngService, _state: Dictionary) -> Array:
			var s := rng.stream("battle")
			var deltas: Array = []
			for a in ACTORS:
				var target := s.next_int(0, ACTORS - 1)
				var dmg := s.next_int(5, 20)
				deltas.append(_wd("units.u%d.hp" % target, "add", -dmg))
				deltas.append(_wd("units.u%d.stamina" % a, "add", -1))
			return deltas)
	return steps


static func _wd(path: String, op: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value})
