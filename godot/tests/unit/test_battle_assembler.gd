extends GutTest
## C7b BattleAssembler 单测。覆盖：
##   1) 内容加载：load_libs（skills/loadouts/mindlaws/immobilize 键与非空；immobilize ST3 起从 StatusDef.immobilize 派生）、load_arena（按 topology_id 命中 / 未命中 null）；
##   2) assemble 映射：hp→hp/hp_max、inner→qi/qi_max、stats（attack/defense/speed/evasion）复制、
##      roles/qi_regen/escape_threshold/cell/wave/onfield 落位、statuses→id 串、子 dict 初始空；order = setup 序；
##   3) 跨文件引用校验（setup loader 未做，装配器补）：unit.zone ∉ arena / 增援 zone ∉ reinforce_zones → fail-loud null。

const SPATIAL_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const DUEL_RIVAL_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/duel_rival.json"


func _standoff() -> TacticalMapSpec:
	return BattleAssembler.load_arena("topology.arena.standoff")


func _setup(units: Array, topo := "topology.arena.standoff") -> EncounterSetup:
	return EncounterSetup.from_dict({"id": "encounter.test.x", "topology_id": topo, "units": units})


# ---------- 内容加载 ----------

func test_load_libs_seed() -> void:
	var libs := BattleAssembler.load_libs()
	assert_eq((libs["skills"] as Dictionary).size(), 20, "seed 19 技能（P0 门派 debuff 套装补 4：血刀 xuedao/腐骨掌 fugu_zhang/寒霜掌 hanshuang_zhang/烈火拳 liehuo_quan AoE burn + S2 元素向内容：奔雷刀 benlei_dao element=thunder + S3 回流向内容：吸魂掌 xihun_zhang lifesteal_bp=4000 + S4b 防御侧语义包：点中罩门 dianxue_ruodian 施加 status.qinghe.ruodian + P0-B #8b：蓄力诀 skill.qigong.xuli_jue action_type=buff + C9b 控制链：洞门指 dianxue_pozhao 施加 status.qinghe.pozhao 罩门洞开 = 引爆前置 debuff + X-2 承接链首份内容：撬甲锥 qiaojia_zhui armor_pen_flat=14（全仓首个非零穿甲载体）+ consume_status=status.cripple 配 target_rule enemy_with_status + Y-2 穿甲的第二载体：卸甲手 xiejia_shou = 全仓首份带 effect.remove_status 的技能（摘 status.qinghe.jingang_bufang，由 target_has_status 条件门锁在真穿甲的目标上））")
	assert_true((libs["skills"] as Dictionary).has("skill.blade.pofeng_dao"), "skills 按 id 归键")
	assert_true((libs["skills"] as Dictionary).has("skill.fist.leiyin_quan"), "ST4b 控制招：雷音拳 AoE 眩晕")
	assert_true((libs["skills"] as Dictionary).has("skill.grapple.qinna"), "Bestiary v1 锁链手招：擒拿手 apply status.cripple")
	assert_true((libs["skills"] as Dictionary).has("skill.net.pao_wang"), "断言 #5 捕网手招：抛网 apply status.net（禁轻功）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.chen_yu"), "loadouts 按 character_id 归键（玩家 build）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.bailian_thug"), "ST4a 拆分：敌方教众 loadout 独立于玩家 chen_yu")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.chen_yu.control"), "ST4b 控制 build loadout（grade=control）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.rival"), "Bestiary v0：竞争 rival 专属 kit（铁布衫 + 破风刀/朴刀）")
	# Bestiary v1：encircle 三角色 per-archetype kit（不再全共用教众 kit）。
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.bailian_controller"), "Bestiary v1：锁链手 kit（擒拿手 cripple + 朴刀）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.bailian_crossbow"), "Bestiary v1：弩手 kit（柳叶飞刀 range 3 后排）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.bailian_leader"), "Bestiary v1：头目 kit（护体神功 + 破风刀/朴刀轮换）")
	# 断言 #5：捕网手 kit + 两玩家 breakout 变体（集火 vs 默认目标规则）。
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.bailian_netter"), "断言 #5：捕网手 kit（抛网 net + 朴刀兜底）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.chen_yu.breakout"), "断言 #5：玩家 breakout 变体·默认目标规则（lowest_hp）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.chen_yu.breakout_focus"), "断言 #5：玩家 breakout 变体·优先集火 controller")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.boss_jingang"), "S5：boss loadout（普攻兜底，靶子非威胁主体）")
	assert_true((libs["loadouts"] as Dictionary).has("npc.qinghe.chen_yu.oneshot"), "S5：元素一击流 build loadout（慧眼诀 guaranteed crit + 奔雷刀雷属性）")
	assert_eq((libs["mindlaws"] as Dictionary).size(), 7, "seed 7 心法（P0 补 mindlaw.poyao_jue 破釜诀=on_battle_start 玻璃大炮自 buff + S5 补 mindlaw.huiyan_jue 慧眼诀=on_battle_start 授予 guaranteed crit + L-背水补 mindlaw.beishui_jue 背水诀=on_battle_start 施 status.beishui 血少攻高连续 hp-派生 + Y-2 补 mindlaw.xunfeng_jue 寻缝诀=全仓首门订阅 on_turn_start 的心法，每回合给自己叠一层 status.qinghe.jiaxi）")
	assert_eq(libs["immobilize"], ["status.net"], "immobilize 域 seed = status.net（从 StatusDef.immobilize 派生）")


func test_derive_immobilize_from_statusdef() -> void:
	# ST3 收编：immobilize 域从 StatusDef.immobilize 派生（替代已删的 immobilize_status_registry.json），按 id 排序确定。
	var zeta := StatusDef.from_dict({"id": "status.zeta", "immobilize": true})
	var alpha := StatusDef.from_dict({"id": "status.alpha", "immobilize": true})
	var mid := StatusDef.from_dict({"id": "status.mid", "immobilize": false})
	var got: Array = BattleAssembler._derive_immobilize({"status.zeta": zeta, "status.mid": mid, "status.alpha": alpha})
	assert_eq(got, ["status.alpha", "status.zeta"], "只收 immobilize:true 且按 id 排序（确定性归因）")
	assert_eq(BattleAssembler._derive_immobilize({}), [], "空目录 → 空域（门惰性）")


func test_load_arena_hit_and_miss() -> void:
	var arena := BattleAssembler.load_arena("topology.arena.encircle")
	assert_not_null(arena)
	assert_eq(arena.id, "topology.arena.encircle")
	assert_null(BattleAssembler.load_arena("topology.arena.nonexistent"), "未知 topology 返回 null")
	assert_push_error("未找到 topology")


func test_spatial_production_carrier_assembles_versioned_positions_and_ledger() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_ENCOUNTER_PATH))
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	assert_eq(arena.schema_version, TacticalMapSpec.SCHEMA_VERSION)
	var assembled_v: Variant = BattleAssembler.assemble(setup, arena)
	assert_not_null(assembled_v)
	var assembled: Dictionary = assembled_v
	assert_eq(assembled["order"], ["player", "rival"])
	var player: Dictionary = assembled["state"]["units"]["player"]
	var rival: Dictionary = assembled["state"]["units"]["rival"]
	assert_eq({"zone": player["zone"], "cell": [player["cell"]["x"], player["cell"]["y"]]},
		{"zone": "qinghe_west", "cell": [0, 2]})
	assert_eq({"zone": rival["zone"], "cell": [rival["cell"]["x"], rival["cell"]["y"]]},
		{"zone": "qinghe_east", "cell": [4, 2]})
	assert_false(player["spatial_obstacle_active"])
	assert_eq(player["spatial_obstacle_use_seq"], -1)
	assert_true(player.has("spatial_obstacle_key"), "v2 alone owns the reducer-backed use ledger")


func test_narrow_alley_rt_v2_assembles_source_starts_without_changing_legacy_carrier() -> void:
	var source := EncounterSetup.from_json_string(FileAccess.get_file_as_string(
		DUEL_RIVAL_ENCOUNTER_PATH))
	var legacy := BattleAssembler.load_arena(source.topology_id)
	var arena := BattleAssembler.load_arena("topology.arena.narrow_alley_rt_v2")
	assert_not_null(source)
	assert_not_null(legacy)
	assert_not_null(arena)
	assert_eq(legacy.schema_version, TacticalMapSpec.LEGACY_SCHEMA_VERSION)
	assert_eq(arena.schema_version, TacticalMapSpec.SCHEMA_VERSION)
	var candidate_data := source.to_dict()
	candidate_data["topology_id"] = arena.id
	var candidate := EncounterSetup.from_dict(candidate_data)
	assert_not_null(candidate)
	var assembled: Variant = BattleAssembler.assemble(candidate, arena)
	assert_not_null(assembled, "source unit cells must be valid in the separate RT geometry")
	if assembled == null:
		return
	assert_eq(assembled["order"], ["player", "rival"])
	var player: Dictionary = assembled["state"]["units"]["player"]
	var rival: Dictionary = assembled["state"]["units"]["rival"]
	assert_eq({"zone": player["zone"], "cell": [player["cell"]["x"], player["cell"]["y"]]},
		{"zone": "exit_far", "cell": [0, 0]})
	assert_eq({"zone": rival["zone"], "cell": [rival["cell"]["x"], rival["cell"]["y"]]},
		{"zone": "alley_entrance", "cell": [0, 1]})
	assert_eq(source.topology_id, legacy.id, "source setup remains attached to the old legacy arena")


func test_spatial_assembler_rejects_central_and_blocked_starts() -> void:
	var original := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_ENCOUNTER_PATH))
	var arena := BattleAssembler.load_arena(original.topology_id)
	var central_dict := original.to_dict()
	(central_dict["units"][0] as Dictionary)["cell"] = [1, 2]
	var central := EncounterSetup.from_dict(central_dict)
	assert_null(BattleAssembler.assemble(central, arena))
	assert_push_error("deployment band")
	var blocked_dict := original.to_dict()
	(blocked_dict["units"][0] as Dictionary)["cell"] = [0, 1]
	var blocked := EncounterSetup.from_dict(blocked_dict)
	assert_null(BattleAssembler.assemble(blocked, arena))
	assert_push_error("blocked")
	var reinforcement_overlap_dict := original.to_dict()
	var reinforcement: Dictionary = (reinforcement_overlap_dict["units"][1] as Dictionary).duplicate(true)
	reinforcement["id"] = "rival_reinforcement"
	reinforcement["wave"] = 1
	(reinforcement_overlap_dict["units"] as Array).append(reinforcement)
	var reinforcement_overlap := EncounterSetup.from_dict(reinforcement_overlap_dict)
	assert_not_null(reinforcement_overlap)
	assert_null(BattleAssembler.assemble(reinforcement_overlap, arena))
	assert_push_error("起点全局重复")


# ---------- assemble 映射 ----------

func test_assemble_maps_runtime_state() -> void:
	var setup := _setup([
		{"id": "p", "side": "player", "zone": "player_line", "cell": [1, 2],
			"character": {"id": "npc.p", "stats": {"hp": 100, "inner": 40, "attack": 20, "defense": 8, "speed": 12, "evasion": 5}},
			"loadout_id": "npc.p", "roles": ["leader"], "qi_regen": 5, "escape_threshold": 4},
		{"id": "e", "side": "enemy", "zone": "enemy_line",
			"character": {"id": "npc.e"}, "loadout_id": "npc.e"},
	])
	var assembled: Variant = BattleAssembler.assemble(setup, _standoff())
	assert_not_null(assembled)
	assert_eq(assembled["order"], ["p", "e"], "order = setup 单位序")
	assert_eq(assembled["state"]["turn"], 0)
	assert_eq(assembled["state"]["result"], "")
	assert_eq(assembled["state"]["units"]["p"], {
		"side": "player", "zone": "player_line", "cell": {"x": 1, "y": 2},
		"hp": 100, "hp_max": 100, "qi": 40, "qi_max": 40, "shield": 0,
		"escape_progress": 0, "escape_threshold": 4, "qi_regen": 5, "onfield": true, "wave": 0,
		"attack": 20, "defense": 8, "speed": 12, "evasion": 5,
		"roles": ["leader"], "statuses": [], "status_durations": {}, "status_stacks": {},
		"cooldowns": {}, "charges_spent": {}, "threat_from": {},
	}, "hp→hp/hp_max、inner→qi/qi_max、stats/roles/qi_regen/escape_threshold/cell 落位（ST2：状态子 dict 初始空）")


func test_assemble_hp_max_floor_and_defaults() -> void:
	# npc.e 全默认（stats 0）→ hp 0，hp_max 夹到 1；escape_threshold 默认 3。
	var setup := _setup([
		{"id": "p", "side": "player", "zone": "player_line", "character": {"id": "npc.p"}, "loadout_id": "npc.p"},
		{"id": "e", "side": "enemy", "zone": "enemy_line", "character": {"id": "npc.e"}, "loadout_id": "npc.e"},
	])
	var st: Dictionary = BattleAssembler.assemble(setup, _standoff())["state"]
	assert_eq(st["units"]["e"]["hp"], 0)
	assert_eq(st["units"]["e"]["hp_max"], 1, "hp 0 → hp_max 夹到 1")
	assert_eq(st["units"]["e"]["escape_threshold"], 3, "escape_threshold 默认 3")


func test_assemble_status_and_wave_onfield() -> void:
	# 起手状态 → status_id 串；wave>=1 → onfield=false（待 resolve 放行）。用 encircle（reinforce_zones=[enemy_rear]）。
	var setup := _setup([
		{"id": "p", "side": "player", "zone": "player_pocket", "character": {"id": "npc.p"}, "loadout_id": "npc.p"},
		{"id": "e0", "side": "enemy", "zone": "enemy_left",
			"character": {"id": "npc.e0", "statuses": [{"status_id": "status.net"}]}, "loadout_id": "npc.e0"},
		{"id": "e1", "side": "enemy", "zone": "enemy_rear", "character": {"id": "npc.e1"}, "loadout_id": "npc.e1", "wave": 1},
	], "topology.arena.encircle")
	var st: Dictionary = BattleAssembler.assemble(setup, BattleAssembler.load_arena("topology.arena.encircle"))["state"]
	assert_eq(st["units"]["e0"]["statuses"], ["status.net"], "character.statuses → 运行时 status_id 串")
	# ST2：起手状态实例的 stacks/duration 落位平行子 dict（缺省 = StatusEffect 默认：永久 -1 / 1 层）。
	assert_eq(st["units"]["e0"]["status_durations"], {"status.net": -1}, "起手状态 duration 缺省永久 -1")
	assert_eq(st["units"]["e0"]["status_stacks"], {"status.net": 1}, "起手状态 stacks 缺省 1")
	assert_true(st["units"]["e0"]["onfield"], "wave 0 → 在场")
	assert_false(st["units"]["e1"]["onfield"], "wave 1 → 不在场（待增援放行）")


func test_assemble_rejects_duplicate_starting_status_id() -> void:
	# **DP2 §11（S0 加）**：source domain 已裁 ≡ StatusDef.id（同 ID 永远合并；不引入实例级 source——那要改
	# runtime state 形状 + StateHash 复冻 + 全 golden 重录）。代价：起手 buff 若含重复 status_id，成员数组会
	# append 两次而平行子 dict 被后者**静默覆盖** = 破不变量 `id ∈ statuses ⇔ status_durations[id] != 0`
	# 的一一对应 → fail-loud + 只留第一份。现 seed 内容无重复 → 加守卫 = 行为零变。
	var setup := _setup([
		{"id": "p", "side": "player", "zone": "player_line", "character": {"id": "npc.p"}, "loadout_id": "npc.p"},
		{"id": "e0", "side": "enemy", "zone": "enemy_line", "character": {"id": "npc.e0", "statuses": [
			{"status_id": "status.bleed", "stacks": 1, "duration": 3},
			{"status_id": "status.bleed", "stacks": 2, "duration": 9},
		]}, "loadout_id": "npc.e0"},
	])
	var st: Dictionary = BattleAssembler.assemble(setup, _standoff())["state"]
	assert_push_error("起手 status 重复 id 'status.bleed'")
	assert_eq(st["units"]["e0"]["statuses"], ["status.bleed"], "成员数组不得重复 append（否则 remove 后仍是成员）")
	assert_eq(st["units"]["e0"]["status_durations"], {"status.bleed": 3}, "首份获胜（后者不得静默覆盖）")
	assert_eq(st["units"]["e0"]["status_stacks"], {"status.bleed": 1}, "首份获胜")


# ---------- 跨文件引用校验（fail-loud）----------

func test_assemble_rejects_zone_not_in_arena() -> void:
	var setup := _setup([
		{"id": "p", "side": "player", "zone": "no_such_zone", "character": {"id": "npc.p"}, "loadout_id": "npc.p"},
		{"id": "e", "side": "enemy", "zone": "enemy_line", "character": {"id": "npc.e"}, "loadout_id": "npc.e"},
	])
	assert_null(BattleAssembler.assemble(setup, _standoff()))
	assert_push_error("不在 arena")


func test_assemble_rejects_reinforce_zone_not_reinforceable() -> void:
	# 增援单位入场 zone 是合法 arena zone（enemy_left）但不在 reinforce_zones（仅 enemy_rear）→ fail-loud。
	var setup := _setup([
		{"id": "p", "side": "player", "zone": "player_pocket", "character": {"id": "npc.p"}, "loadout_id": "npc.p"},
		{"id": "e", "side": "enemy", "zone": "enemy_left", "character": {"id": "npc.e"}, "loadout_id": "npc.e", "wave": 1},
	], "topology.arena.encircle")
	assert_null(BattleAssembler.assemble(setup, BattleAssembler.load_arena("topology.arena.encircle")))
	assert_push_error("reinforce_zones")
