extends GutTest
## SkeletonWorldEncounter 单测（WT7b：出行遭遇 → 装配 EncounterSetup）。覆盖：
##   1) resolve_trigger：wired enc → encounter.* id；unwired/缺失 → ""（合法「无战斗」）；
##   2) assemble（纯装配）：玩家侧 stats+loadout 被 GameState 覆盖、敌侧/站位/名字保留模板值；坏输入 fail-loud；
##   3) build_setup：真链路（bamboo_ambush + new_game 玩家 → 可打的 setup）；unwired enc → null。
##   4) **CL7a**：多目录 fallback——resolve_trigger 解析 crime_law_lab 追捕触发器（six_doors_pursuit{,_dragnet}）
##      + 既有 world_tile_lab 触发器（bamboo_ambush）解析不破 + 追捕遭遇 build_setup 端到端。
##   5) **L9b 装备投影**（EXEC_PLAN S2）：`assemble`/`build_setup` 的可选 `inventory`/`items` 参数 →
##      `LtBuildAssembler.augment` 落在玩家单位的 character 上。覆盖：stat_mods 抬 attack 且过 `Stats.from_dict`
##      深校验 · 负项夹到 0 不被 reject · 模板自带 status + 装备再授予同 id 只留一条（不触
##      `BattleAssembler._status_maps` 的重复 id abort）· **永不回写 `GameState.player.stats`** ·
##      未装备时逐位 no-op · equipped 引用缺失 item 时 fail-loud。

const BAMBOO_TEMPLATE := "res://labs/combat_lab/data/encounters/bamboo_ambush.json"

## L9b fixture ID。**测试自造 LtItemDef，不读 loot_lab 的 `data/items/*.json`**：那批内容归另一 session 的
## L7 内容棒（数值/候选会变），机制断言若挂在具体 seed 件上就会被内容改动打红。ID 沿用
## `test_build_assembler.gd` 已在用的同一组 fixture token（**不新造 ID**，硬约束 #4 无新增登记面）。
const EQUIP_WEAPON := "item.weapon.iron_sword"
const EQUIP_RING := "item.accessory.iron_ring"
## 装备授予的 status —— 取**真实 combat 内容 ID**（`data/statuses/tiegu_shen.json`），这样合成用例能一路喂进
## `BattleSim.resolve` 验「不 abort」，而不是停在纯 dict 断言。
const EQUIP_STATUS := "status.qinghe.tiegu_shen"


func _template() -> EncounterSetup:
	return EncounterSetup.from_json_string(FileAccess.get_file_as_string(BAMBOO_TEMPLATE))


## 一份「玩家当前状态」，刻意与模板占位不同（hp 99 / 换 loadout），以证明装配确实注入了 GameState 值。
func _player() -> Dictionary:
	return {
		"stats": {"hp": 99, "stamina": 0, "inner": 50, "attack": 33, "defense": 10, "speed": 11, "evasion": 5},
		"loadout_id": "npc.qinghe.bailian_thug",
	}


func _unit_of_side(setup: EncounterSetup, side: String) -> Dictionary:
	for u in setup.units:
		if String((u as Dictionary)["side"]) == side:
			return u
	return {}


# ---------- L9b 装备投影 fixtures ----------

func _player_stat(setup: EncounterSetup, key: String) -> int:
	return int(((_unit_of_side(setup, "player")["character"] as Dictionary)["stats"] as Dictionary)[key])


func _player_statuses(setup: EncounterSetup) -> Array:
	return (_unit_of_side(setup, "player")["character"] as Dictionary)["statuses"] as Array


## 一件带 stat_mods 的武器（默认 attack+8 / speed−1，与 P0 base_modifiers 同口径；可覆盖以测夹取）。
func _weapon(mods: Dictionary = {"attack": 8, "speed": -1}) -> LtItemDef:
	return LtItemDef.from_dict({
		"id": EQUIP_WEAPON, "item_type": "weapon", "equip_slot": "main_hand", "stat_mods": mods})


## 一件纯词条饰品（无 stat_mods，只授予 EQUIP_STATUS）——grant_status 通道的载体。
func _ring() -> LtItemDef:
	return LtItemDef.from_dict({
		"id": EQUIP_RING, "item_type": "accessory", "equip_slot": "accessory",
		"grant_status_ids": [EQUIP_STATUS]})


func _catalog(defs: Array) -> Dictionary:
	var out: Dictionary = {}
	for d in defs:
		out[(d as LtItemDef).id] = d
	return out


## 一份 LtInventory（canonical 空背包 + 指定槽装上指定 item）。
func _inv(equipped_pairs: Dictionary = {}) -> Dictionary:
	var inv: Dictionary = LtInventory.new_empty()
	for slot in equipped_pairs:
		(inv["equipped"] as Dictionary)[slot] = equipped_pairs[slot]
	return inv


## 把模板的玩家单位改成「起手已带某 status」——用于合成「模板自带 + 装备再授予同 id」的碰撞用例。
func _template_with_player_status(status_id: String, stacks: int = 1) -> EncounterSetup:
	var td: Dictionary = _template().to_dict()
	for u in (td["units"] as Array):
		if String((u as Dictionary)["side"]) == "player":
			((u as Dictionary)["character"] as Dictionary)["statuses"] = [
				{"status_id": status_id, "stacks": stacks, "duration": -1, "source": ""}]
	return EncounterSetup.from_dict(td)


# ---------- 1) resolve_trigger ----------

func test_resolve_trigger_wired() -> void:
	assert_eq(SkeletonWorldEncounter.resolve_trigger("enc.qinghe.bamboo_ambush"),
		"encounter.qinghe.bamboo_ambush", "已装配的触发器 → 指向 combat 遭遇模板 ID")


## **D-12 起本仓已无「未装配」的真实内容**（5 个世界触发器 + 2 个追捕触发器全部 wired），故这条原来用
## `temple_scavenger` 当 unwired fixture 的用例改为**正向钉**：那一格现在真会打，且指向 D-12 选定的模板。
## `resolve_trigger` 的 `is_wired() == false → ""` 分支仍由 `test_world_encounter_trigger.gd` 在 loader 层覆盖
## （`test_unwired_trigger_loads`）；**整链层面它现在没有真实内容 fixture 了**——记在 world_tile_lab STATUS。
func test_resolve_trigger_temple_scavenger_now_wired() -> void:
	assert_eq(SkeletonWorldEncounter.resolve_trigger("enc.qinghe.temple_scavenger"),
		"encounter.qinghe.duel_standoff",
		"D-12：破庙拾荒客已装配（此前是 null → 空串 → 走到破庙不打）")


func test_resolve_trigger_missing_returns_empty() -> void:
	assert_eq(SkeletonWorldEncounter.resolve_trigger("enc.qinghe.does_not_exist"), "")
	assert_push_error("均无匹配触发器")   # codex finding 3：多目录循环内校验后，全目录无匹配的错误消息


## CL7a 回归：多目录 fallback 能解析 crime_law_lab 的追捕触发器（第二个 TRIGGER_DIRS 目录命中）。
func test_resolve_trigger_finds_crime_pursuit() -> void:
	assert_eq(SkeletonWorldEncounter.resolve_trigger("enc.qinghe.six_doors_pursuit"),
		"encounter.qinghe.six_doors_pursuit", "追捕触发器（crime_law_lab 目录）→ 指向 combat 追捕遭遇模板 ID")
	assert_eq(SkeletonWorldEncounter.resolve_trigger("enc.qinghe.six_doors_pursuit_dragnet"),
		"encounter.qinghe.six_doors_pursuit_dragnet", "天罗地网追捕触发器同样解析")


## CL7a 回归：加了 crime_law_lab 目录后，既有 world_tile_lab 触发器（bamboo_ambush，第一个目录命中）解析不变。
func test_resolve_trigger_still_finds_world_tile_trigger() -> void:
	assert_eq(SkeletonWorldEncounter.resolve_trigger("enc.qinghe.bamboo_ambush"),
		"encounter.qinghe.bamboo_ambush", "多目录 fallback 不破既有 world_tile_lab 触发器解析")


# ---------- 2) assemble（纯装配，无文件系统依赖）----------

func test_assemble_injects_player_stats_and_loadout() -> void:
	var setup := SkeletonWorldEncounter.assemble(_player(), _template())
	assert_not_null(setup, "装配应成功")
	var p := _unit_of_side(setup, "player")
	assert_eq(int(((p["character"] as Dictionary)["stats"] as Dictionary)["hp"]), 99, "玩家 hp 应取 GameState（99），非模板占位（120）")
	assert_eq(int(((p["character"] as Dictionary)["stats"] as Dictionary)["attack"]), 33, "玩家 attack 应取 GameState")
	assert_eq(String(p["loadout_id"]), "npc.qinghe.bailian_thug", "玩家 loadout 应取 GameState")


func test_assemble_keeps_player_identity_and_position() -> void:
	# 名字/站位是战斗元数据，保留模板值（display_name 走 combat 数据文件 = 缺字门覆盖，故不进 GameState）。
	#
	# **Z-3：期望值从模板读，不再抄成字面量。** 原写法把 `"player_line"`（`topology.arena.standoff` 的
	# zone 名）硬编码在这里，于是**换 `bamboo_ambush` 的拓扑就会打红一条与拓扑无关的测试**
	# （`reports/z1_first_step_out_of_town.md` §六「真耦合」那一条）。本条要证的性质是「装配**不动**
	# 模板站位」，那是一个**相等关系**，不是某个具体串 —— 写成相等关系之后它对内容改动免疫。
	# **仍然分得出失败值**：`assemble` 若把 zone 抹成 ""/改成玩家侧任何别的值，与模板值就不相等了。
	var template := _template()
	var want_zone: String = String(_unit_of_side(template, "player")["zone"])
	assert_false(want_zone.is_empty(), "前提：模板的玩家单位真有 zone（空串会让下面那条恒绿）")
	var setup := SkeletonWorldEncounter.assemble(_player(), template)
	var p := _unit_of_side(setup, "player")
	assert_eq(String((p["character"] as Dictionary)["display_name"]), "陈羽", "玩家名字保留模板值")
	assert_eq(String(p["zone"]), want_zone, "玩家站位保留模板值（%s）" % [want_zone])


func test_assemble_keeps_enemy_units_from_template() -> void:
	# **敌方 hp 写成「与模板相等」而不是字面量**（S2 交回时点名的反模式，同文件上一条测试已是这个写法）：
	# 本条测的是「装配不覆盖敌方 stats」，**不是「敌方有多少血」**。写死 75 之后，S2 把内容改成
	# 65/85（同一格的两个敌人不再同血）当场打红这一条 —— 而它守的性质一点没变。
	# 内容侧的平衡数字属于 combat_lab/data，本条一个都不该复述。
	var tmpl := _template()
	var tmpl_enemy_hp: Array = []
	for u in tmpl.units:
		if String((u as Dictionary)["side"]) == "enemy":
			tmpl_enemy_hp.append(int((((u as Dictionary)["character"] as Dictionary)["stats"] as Dictionary)["hp"]))
	var setup := SkeletonWorldEncounter.assemble(_player(), tmpl)
	var enemies := 0
	var seen_enemy_hp: Array = []
	for u in setup.units:
		if String((u as Dictionary)["side"]) == "enemy":
			enemies += 1
			seen_enemy_hp.append(int((((u as Dictionary)["character"] as Dictionary)["stats"] as Dictionary)["hp"]))
	assert_eq(seen_enemy_hp, tmpl_enemy_hp,
		"敌方 stats 保留模板值（未被玩家覆盖）—— 逐位等于模板，内容改数值时本条不该动")
	assert_eq(enemies, 2, "竹林道埋伏 = 2 个山贼（模板敌方保留）")


func test_assemble_rejects_bad_player_shape() -> void:
	assert_null(SkeletonWorldEncounter.assemble({"loadout_id": "x"}, _template()), "缺 stats")
	assert_push_error("player 形状不对")
	assert_null(SkeletonWorldEncounter.assemble({"stats": {"hp": 1}, "loadout_id": ""}, _template()), "空 loadout_id")
	assert_push_error("player 形状不对")


# ---------- 3) build_setup（真链路：resolve → 加载模板 → 装配）----------

func test_build_setup_end_to_end() -> void:
	var player: Dictionary = SkeletonGameState.new_game()["player"]
	var setup := SkeletonWorldEncounter.build_setup("enc.qinghe.bamboo_ambush", player)
	assert_not_null(setup, "bamboo_ambush + 玩家状态 → 可打的 setup")
	assert_eq(setup.id, "encounter.qinghe.bamboo_ambush")
	assert_eq(setup.units.size(), 3, "玩家 + 2 山贼")
	var p := _unit_of_side(setup, "player")
	assert_eq(int(((p["character"] as Dictionary)["stats"] as Dictionary)["hp"]), 120, "玩家 hp 来自 new_game GameState（120）")
	assert_eq(String(p["loadout_id"]), SkeletonGameState.PLAYER_LOADOUT, "玩家 loadout 来自 GameState")


func test_build_setup_resolves_into_a_real_battle() -> void:
	# 装配出来的 setup 能真被 BattleSim 结算（不变量③：resolve 是唯一结算路径；这里只验能跑出结果、不验胜负）。
	var player: Dictionary = SkeletonGameState.new_game()["player"]
	var setup := SkeletonWorldEncounter.build_setup("enc.qinghe.bamboo_ambush", player)
	var report := BattleSim.resolve(setup, SkeletonGameState.BASE_SEED)
	assert_false(report.has("error"), "装配的遭遇应能被 resolve 打出一份 BattleReport")
	assert_has(["win", "lose", "escape", "timeout"],
		String((report["summary"] as Dictionary)["result"]), "结局须是四结局之一")


## 同上（D-12）：原「未装配 → null」用例的 fixture 已被装配掉。**「不打」这条降级路径本身仍活着**
## （`build_setup` 对 `resolve_trigger` 返空串仍返 null），只是本仓再没有能触发它的真实内容。
## 这里改成端到端正向钉：破庙那一格现在装配得出一份**真能打**的 setup，且玩家侧是 GameState 的玩家。
func test_build_setup_temple_scavenger_end_to_end() -> void:
	var player: Dictionary = SkeletonGameState.new_game()["player"]
	var setup := SkeletonWorldEncounter.build_setup("enc.qinghe.temple_scavenger", player)
	assert_not_null(setup, "D-12：破庙拾荒客已装配 → 应产出可打的 setup")
	assert_eq(setup.id, "encounter.qinghe.duel_standoff")
	assert_eq(setup.units.size(), 2, "玩家 + 1 个拾荒客（1v1）")
	var p := _unit_of_side(setup, "player")
	assert_eq(String(p["loadout_id"]), SkeletonGameState.PLAYER_LOADOUT, "玩家 loadout 来自 GameState")


## CL7a 端到端：六扇门追捕 enc（crime_law_lab 触发器）+ new_game 玩家 → 可装配的 setup（证多目录 fallback
## 后的追捕遭遇也能走完 resolve→加载 combat 模板→注入玩家状态 的整链，玩家 stats/loadout 取 GameState）。
func test_build_setup_crime_pursuit_end_to_end() -> void:
	var player: Dictionary = SkeletonGameState.new_game()["player"]
	# 用哨兵 hp 证明 assemble 用 GameState 玩家覆盖模板占位（而非沿用模板值）——不依赖模板占位具体数值，
	# 故 CL5b 起追捕遭遇占位改陈羽 seed（hp120，与 GameState 同值）后本断言仍能独立证明覆盖链。
	(player["stats"] as Dictionary)["hp"] = 137
	var setup := SkeletonWorldEncounter.build_setup("enc.qinghe.six_doors_pursuit", player)
	assert_not_null(setup, "six_doors_pursuit + 玩家状态 → 可打的 setup")
	assert_eq(setup.id, "encounter.qinghe.six_doors_pursuit")
	var p := _unit_of_side(setup, "player")
	assert_eq(int(((p["character"] as Dictionary)["stats"] as Dictionary)["hp"]), 137, "玩家 hp 取 GameState 哨兵值（137），证明覆盖模板占位而非沿用模板")
	assert_eq(String(p["loadout_id"]), SkeletonGameState.PLAYER_LOADOUT, "玩家 loadout 取 GameState")


# ---------- 5) L9b：装备投影（assemble 内调 LtBuildAssembler.augment）----------
#
# **为什么落点在 assemble 而不是 main.gd 传 `_state.player`**（loot_lab CONTRACT 原写的插入点是错的，本棒已订正）：
# `GameState.player` 只有 `{stats, loadout_id}`、**没有 statuses** → `augment` 的 character 形状门必然 fail-loud
# 返 null（装备静默完全不生效 + push_error 打红 GUT）。这里的 `unit["character"]` 是模板 `to_dict()` 出来的完整
# CharacterState dict，形状正确。
# **断言纪律**：全部结构性（「比未装备时高」而非「== 28」），且装备 def 由测试自造 —— 不依赖 loot_lab 的
# seed 内容，L7 改数值也不会假红。

## 装上带 stat_mods 的武器 → 装配出来的玩家单位 attack **高于**未装备时，且整份 setup 过了
## `EncounterSetup.from_dict` → `CharacterState.from_dict` → `Stats.from_dict` 的深校验（非 null 即是证据，
## 另加一条直接的 `Stats.from_dict` 断言把这件事说白）。
## **也是「augment 必须在 stats 覆盖之后」的变异钉**：若把 `_augment` 挪到 stats 覆盖之前，装备增量会被
## GameState 的 stats 整个冲掉 → geared == bare → 本断言红。
func test_assemble_equipment_raises_player_attack() -> void:
	var bare := SkeletonWorldEncounter.assemble(_player(), _template())
	var geared := SkeletonWorldEncounter.assemble(_player(), _template(),
		_inv({"main_hand": EQUIP_WEAPON}), _catalog([_weapon()]))
	assert_not_null(geared, "带装备的装配应成功（说明增强后的 stats 被 Stats.from_dict 接受）")
	assert_gt(_player_stat(geared, "attack"), _player_stat(bare, "attack"),
		"装上带 stat_mods 的武器后玩家 attack 应高于未装备时")
	assert_not_null(Stats.from_dict((_unit_of_side(geared, "player")["character"] as Dictionary)["stats"]),
		"增强后的 stats 仍是合法 Stats（七维非负整数）")
	assert_eq(_player_stat(geared, "defense"), _player_stat(bare, "defense"), "装备没碰的维度不变")


## **负项夹到 0，不被 reject**（`Stats` 有非负不变量：`Stats.from_dict` 对负值 push_error 返 null）。
## 一件把 speed 打到远低于 0 的武器 → augment 的 `STAT_FLOOR` 夹到 0 → 装配仍成功、speed == 0。
## **变异钉**：把 `LtBuildAssembler.STAT_FLOOR` 的夹取去掉 → `Stats.from_dict` 拒负值 → assemble 返 null → 本测试红。
func test_assemble_clamps_negative_stat_to_zero_instead_of_rejecting() -> void:
	var geared := SkeletonWorldEncounter.assemble(_player(), _template(),
		_inv({"main_hand": EQUIP_WEAPON}), _catalog([_weapon({"speed": -9999})]))
	assert_not_null(geared, "装备负项不得让整场装配失败（须夹到 0，而不是让 Stats.from_dict reject）")
	assert_eq(_player_stat(geared, "speed"), 0, "负到底的 speed 夹到 Stats 非负下界 0")


## **合成碰撞用例（本棒的高危点）**：模板玩家起手已带某 status + 装备再授予**同一个 status_id** →
## 玩家 statuses 里该 id **只有一条**。`BattleAssembler._status_maps` 对重复 status_id 是 fail-loud
## （push_error + 跳过 → 破「id ∈ statuses ⇔ durations[id]」的一一对应），在 GUT 里还会直接把测试打红，
## 故下面那句 `BattleSim.resolve` 跑通即是「没触发重复 id abort」的硬证据。
## **变异钉**：把 `LtBuildAssembler._merge_status` 的「找到同 id 就合并」改成无条件 append → 两条 → 本测试红。
func test_assemble_merges_status_granted_by_equipment_with_template_status() -> void:
	var template := _template_with_player_status(EQUIP_STATUS)
	var setup := SkeletonWorldEncounter.assemble(_player(), template,
		_inv({"accessory": EQUIP_RING}), _catalog([_ring()]))
	assert_not_null(setup, "模板自带 status + 装备授予同 id 的装配应成功")
	var ids: Array = []
	var stacks: int = 0
	for s in _player_statuses(setup):
		ids.append(String((s as Dictionary)["status_id"]))
		if String((s as Dictionary)["status_id"]) == EQUIP_STATUS:
			stacks = int((s as Dictionary)["stacks"])
	assert_eq(ids.count(EQUIP_STATUS), 1,
		"模板自带 + 装备再授予同 id → statuses 里只准一条（重复 id 会让 BattleAssembler._status_maps abort 整场战斗）")
	assert_eq(stacks, 2,
		"合并是「层数相加」不是「丢掉一份」：模板 1 层 + 装备授予 1 层 = 2 层（也钉住 assemble 真的接住了 augment 的 statuses，而不是只接 stats）")
	var report := BattleSim.resolve(setup, SkeletonGameState.BASE_SEED)
	assert_false(report.has("error"), "合并后的 setup 能被真正打完一场（无重复 status id 的 fail-loud）")


## 模板玩家没有该 status 时，装备授予的那条被 append 进去（合并规则不能把「新授予」也吞掉）。
func test_assemble_appends_status_when_template_has_none() -> void:
	var setup := SkeletonWorldEncounter.assemble(_player(), _template(),
		_inv({"accessory": EQUIP_RING}), _catalog([_ring()]))
	assert_not_null(setup)
	var ids: Array = []
	for s in _player_statuses(setup):
		ids.append(String((s as Dictionary)["status_id"]))
	assert_has(ids, EQUIP_STATUS, "模板没带时，装备授予的 status 应进玩家 statuses（grant_status 通道通了）")


## **augment 是每战一次的投影，永不回写持久 stats**（loot_lab 决策 #5 / 对抗验证 1c）：
## 装配前后 `GameState.player.stats` **逐字段**不变。回写 = 绕过 reducer 改状态 + 再战/再装重复叠。
## **变异钉**：让 `SkeletonWorldEncounter._augment` 把结果写回入参 player（或让 `augment` 就地 mutate）→ 本测试红。
func test_assemble_never_writes_back_to_gamestate_player_stats() -> void:
	var state: Dictionary = SkeletonGameState.new_game()
	var player: Dictionary = state["player"]
	var before: Dictionary = (player["stats"] as Dictionary).duplicate(true)
	var geared := SkeletonWorldEncounter.assemble(player, _template(),
		_inv({"main_hand": EQUIP_WEAPON}), _catalog([_weapon()]))
	assert_not_null(geared)
	assert_gt(_player_stat(geared, "attack"), int(before["attack"]), "前提：这次装配确实叠上了装备加成")
	var after: Dictionary = (state["player"] as Dictionary)["stats"]
	for k in before:
		assert_eq(after[k], before[k],
			"每战投影：装配前后 GameState.player.stats['%s'] 必须逐字段不变（持久层永远存基础未装备 stats）" % [k])


## **no-op 安全**：不注入 inventory（旧调用点）与注入一份空背包（五槽全空），产出与未装备时**逐位相同**。
## 这条钉住「加了 augment 这一层不会悄悄改变既有装配结果」——既有 golden/截图/追捕装配全靠它不漂移。
func test_assemble_without_equipment_is_bit_identical() -> void:
	var bare := SkeletonWorldEncounter.assemble(_player(), _template())
	var empty_inv := SkeletonWorldEncounter.assemble(_player(), _template(), LtInventory.new_empty(), {})
	assert_not_null(empty_inv)
	assert_eq(JSON.stringify(empty_inv.to_dict()), JSON.stringify(bare.to_dict()),
		"空背包（五槽全空）的装配结果须与不注入 inventory 时逐位相同（augment 对无装备返回原样深拷贝）")


## equipped 引用了物品目录里没有的 item（内容缺失/加载失败）→ **整场装配放弃**，不静默跳过装备。
## 静默跳过会让玩家「装了但没生效」而毫无提示；调用方收到 null 会回世界屏（与「遭遇未装配」同一条既有降级路径）。
func test_assemble_fails_loud_when_equipped_item_missing_from_catalog() -> void:
	assert_null(SkeletonWorldEncounter.assemble(_player(), _template(),
		_inv({"main_hand": EQUIP_WEAPON}), {}),
		"equipped 指向目录里没有的 item → assemble 返 null（fail-loud，不降级成「没装备」）")
	assert_push_error("不在 items 目录")     # LtBuildAssembler.augment
	assert_push_error("装备投影失败")        # SkeletonWorldEncounter 外层归因


## inventory 形状坏（不是 LtInventory）→ 同样 fail-loud，不当成「没装备」。
func test_assemble_fails_loud_on_bad_inventory_shape() -> void:
	assert_null(SkeletonWorldEncounter.assemble(_player(), _template(), {"owned": {}}, {}),
		"坏形状 inventory → assemble 返 null")
	assert_push_error("inventory 形状非法")
	assert_push_error("装备投影失败")


## 真链路端到端：`build_setup(enc, player, inventory, items)` 一路把装备加成带进可打的 setup。
func test_build_setup_applies_equipment_end_to_end() -> void:
	var player: Dictionary = SkeletonGameState.new_game()["player"]
	var bare := SkeletonWorldEncounter.build_setup("enc.qinghe.bamboo_ambush", player)
	var geared := SkeletonWorldEncounter.build_setup("enc.qinghe.bamboo_ambush", player,
		_inv({"main_hand": EQUIP_WEAPON}), _catalog([_weapon()]))
	assert_not_null(geared, "带装备的真链路装配应成功")
	assert_gt(_player_stat(geared, "attack"), _player_stat(bare, "attack"),
		"build_setup 也要把装备加成带进去（Main 走的正是这条）")
	var report := BattleSim.resolve(geared, SkeletonGameState.BASE_SEED)
	assert_false(report.has("error"), "带装备的 setup 能被 resolve 打完一场")


# ---------- P2：敌方名册（`enemy_roster`）—— 「这条路上会撞见谁」的那把钥匙 ----------
#
# 它唯一的消费者是世界屏那一格**回顾式战绩**：`SkeletonMain._tile_tally` 拿它返回的
# `character_id` 去 `GameState.record.defeated` 里查表求和。故这两条门守的正是那把钥匙对不对：
#   ① **名册 == 模板里真正站在敌方那一侧的人**（期望值走原始 JSON，不经 `EncounterSetup`）；
#   ② **它返回的确实是 `defeated` 那张表的键**（拿一场真打完的仗对账 —— 名册与
#      `outcome.units[].character_id` 必须是同一套词汇，否则查表永远查不到东西而屏上恒为 0）。


## 原始 JSON 里，这份 `encounter.*` 模板的敌方 `character.id`（**独立路径**：不经 `EncounterSetup`，
## 故「模板 loader 把 side 读错了」这种错在两边不会一起发生）。
func _raw_enemy_ids(encounter_id: String) -> Array:
	var n: int = encounter_id.get_slice_count(".")
	var path: String = "res://labs/combat_lab/data/encounters/%s.json" % [
		encounter_id.get_slice(".", n - 1) if n > 0 else encounter_id]
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var out: Array = []
	if typeof(parsed) != TYPE_DICTIONARY:
		return out
	for u in ((parsed as Dictionary).get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "enemy":
			continue
		var cid: String = String((unit.get("character", {}) as Dictionary).get("id", ""))
		if not cid.is_empty() and not out.has(cid):
			out.append(cid)
	return out


## **名册 = 模板敌方那一侧的 `character.id`，去重、按内容序**（对**全部**挂在 tile 上的 `enc.*` 各跑一遍，
## 不挑一个样本 —— 内容侧新加一场遭遇，这道门自动把它也纳进来）。
##
## **同时钉住「它不带任何战斗字段」**：返回类型是 `PackedStringArray`，
## 这一条让「顺手把 stats/loadout_id 也返回去，反正调用方要估个难度」在签名这一层就发生不了。
func test_the_enemy_roster_names_exactly_who_the_template_puts_on_the_other_side() -> void:
	var checked: int = 0
	for fname in _tile_json_files():
		var parsed: Variant = JSON.parse_string(
			FileAccess.get_file_as_string("res://labs/world_tile_lab/data/tiles/" + String(fname)))
		if typeof(parsed) != TYPE_DICTIONARY:
			continue
		for enc_id in ((parsed as Dictionary).get("encounter_tables", []) as Array):
			# **未装配的 `enc.*` 跳过而不是判红**：触发器的 `encounter_id` 留 `null` 是内容侧的合法中间态
			# （D-12 之前有三份就是这样挂着的），本条守的是「名册对不对」，不是「内容接完了没有」。
			var wired: String = SkeletonWorldEncounter.resolve_trigger(String(enc_id))
			if wired.is_empty():
				continue
			checked += 1
			assert_eq(Array(SkeletonWorldEncounter.enemy_roster(String(enc_id))), _raw_enemy_ids(wired),
				"'%s'（→ %s）的敌方名册与模板里真正站在敌方那一侧的人对不上" % [enc_id, wired])
	gut.p("[P2] 名册门覆盖 %d 份挂在 tile 上的遭遇" % [checked])
	assert_gt(checked, 2, "前提：至少三份遭遇挂在 tile 上（否则这道门几乎什么也没扫）")


func _tile_json_files() -> Array:
	var dir := DirAccess.open("res://labs/world_tile_lab/data/tiles/")
	assert_not_null(dir, "前提：tile 内容目录打得开")
	if dir == null:
		return []
	var out: Array = []
	for f in dir.get_files():
		if String(f).ends_with(".json"):
			out.append(String(f))
	out.sort()
	return out


## **名册返回的必须是 `record.defeated` 那张表的键，不是别的什么 id。**
##
## 这是本组最要紧的一条：`EncounterSetup` 里同时存在 **unit id**（`bandit_a`，本场战斗内的局部 id）
## 与 **character id**（`npc.qinghe.bailian_netter`，内容 ID）。拿错一个，`_tile_tally` 会永远查不到
## 任何战绩 —— 屏上恒为「未逢一胜」，**而所有断言都会绿**（那个恒定的失败值本身是一句合法的话）。
## 故这里拿**一场真打完的仗**对账：战报里那几个死者翻出来的 `character_id` 必须落在名册里。
func test_the_roster_speaks_the_same_id_vocabulary_the_battle_report_writes_down() -> void:
	var enc_id := "enc.qinghe.bamboo_ambush"
	var roster := Array(SkeletonWorldEncounter.enemy_roster(enc_id))
	assert_gt(roster.size(), 0, "前提：竹林道埋伏有敌方名册")
	var setup := SkeletonWorldEncounter.build_setup(enc_id, SkeletonGameState.new_game()["player"])
	assert_not_null(setup, "前提：这场遭遇装配得出来")
	if setup == null:
		return
	var seen: int = 0
	for battle_seed in range(1, 40):
		var outcome: Dictionary = BattleSim.resolve(setup, battle_seed).get("outcome", {})
		for u in (outcome.get("units", []) as Array):
			var unit: Dictionary = u
			if String(unit.get("side", "")) != "enemy":
				continue
			seen += 1
			assert_true(roster.has(String(unit.get("character_id", ""))),
				("战报里敌方单位的 `character_id` '%s' 不在名册里 —— 名册与战报说的不是同一套词汇，"
					+ "于是 `record.defeated` 永远查不到东西而屏上恒为「未逢一胜」（一个合法的失败值）")
					% [unit.get("character_id", "")])
	assert_gt(seen, 0, "前提：真的对账过若干个敌方单位")


# ---------- Q-4：敌方词条（`enemy_status_ids`）—— 「他怕什么」的那把钥匙 ----------
#
# 它唯一的消费者是世界屏「强敌身上」那一行（`SkeletonMain._encounter_resist_rows` → `world_context`
# 的 `boss_exposure` 键 → `SkeletonGameState.load_status_resists` 查系数）。
#
# **它与 `enemy_roster` 是一对姊妹，而它们各自的自律是同一条**：都只返 **id**、一个战斗字段都不带。
# `enemy_roster` 返 `character_id`（`record.defeated` 那张表的钥匙），本函数返 `status_id`
# （`load_status_resists` 那张表的钥匙）。**两者都不看 `stats`/`loadout_id`，也都不解析
# `duration`/`stacks`** —— 后两者要配上运行时状态才有意义，属于禁入名单那一侧。
#
# **⚠ 别把它读成「R2 那堵墙塌了」**：R2 卡住的是「敌人**打**什么属性」
# （`loadout_id → LoadoutDef → SkillDef.element`，`LoadoutDef` 不在白名单，裁决未回）。
# 本函数答的是「敌人**抗/畏**什么属性」—— **另一条链**，两个类都在白名单里，R2 §2.2 早已核过它是通的。
# **两件事不同量纲，别并称「够不着」，也别并称「够得着了」。**


## 原始 JSON 里，这份 `encounter.*` 模板的敌方 `status_id`（**独立路径**：不经 `EncounterSetup`，
## 故「模板 loader 把 side 或 statuses 读错了」这种错在两边不会一起发生）。
## **刻意不去重**：跨单位去重是被测行为之一，在这里先去掉就没法证明产品真去了重。
func _raw_enemy_status_ids(encounter_id: String) -> Array:
	var n: int = encounter_id.get_slice_count(".")
	var path: String = "res://labs/combat_lab/data/encounters/%s.json" % [
		encounter_id.get_slice(".", n - 1) if n > 0 else encounter_id]
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var out: Array = []
	if typeof(parsed) != TYPE_DICTIONARY:
		return out
	for u in ((parsed as Dictionary).get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "enemy":
			continue
		for s in ((unit.get("character", {}) as Dictionary).get("statuses", []) as Array):
			out.append(String((s as Dictionary).get("status_id", "")))
	return out


## 同上，但取的是**玩家**那一侧（下面那条「没取错侧」的对照组用）。
func _raw_player_status_ids(encounter_id: String) -> Array:
	var n: int = encounter_id.get_slice_count(".")
	var path: String = "res://labs/combat_lab/data/encounters/%s.json" % [
		encounter_id.get_slice(".", n - 1) if n > 0 else encounter_id]
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var out: Array = []
	if typeof(parsed) != TYPE_DICTIONARY:
		return out
	for u in ((parsed as Dictionary).get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "player":
			continue
		for s in ((unit.get("character", {}) as Dictionary).get("statuses", []) as Array):
			out.append(String((s as Dictionary).get("status_id", "")))
	return out


## 去重（保首次出现序）—— 期望值这一侧自己写一遍，不调产品那个。
func _dedup(ids: Array) -> Array:
	var out: Array = []
	for id in ids:
		if not String(id).is_empty() and not out.has(String(id)):
			out.append(String(id))
	return out


## **敌方词条 = 模板敌方那一侧每个单位的 `statuses[].status_id`，跨单位去重、按内容序**
## （对**全部**装配好的 `enc.*` 各跑一遍，不挑样本 —— 内容侧新加一场遭遇，这道门自动纳进来）。
##
## **变异钉**：把 `enemy_status_ids` 里的 `"enemy"` 改成 `"player"` → 本条红；
## 去掉 `out.has(sid)` 那道跨单位去重 → 那两个各挂一条同名词条的模板红。
func test_the_enemy_perks_are_exactly_the_ones_the_template_hangs_on_that_side() -> void:
	var checked: int = 0
	var with_perks: int = 0
	for enc_id in _every_wired_enc_id():
		var wired: String = SkeletonWorldEncounter.resolve_trigger(String(enc_id))
		checked += 1
		var want := _dedup(_raw_enemy_status_ids(wired))
		var got := Array(SkeletonWorldEncounter.enemy_status_ids(String(enc_id)))
		assert_eq(got, want,
			("'%s'（→ %s）敌方身上挂着的词条与模板里写的对不上 —— 期望 %s，得到 %s。"
				+ "这把钥匙一旦错了，世界屏「强敌身上」那一行就会印一句关于**别人**的真话")
				% [enc_id, wired, want, got])
		if not want.is_empty():
			with_perks += 1
	gut.p("[Q4] 敌方词条门覆盖 %d 份装配好的遭遇 · 其中 %d 份敌方真挂着词条" % [checked, with_perks])
	assert_gt(checked, 2, "前提：至少三份遭遇装配好了（否则这道门几乎什么也没扫）")
	assert_gt(with_perks, 0,
		"前提：至少有一份模板的敌方单位真挂着词条（否则这道门只测到了「恒空」—— 而那正是它要挡的失败值）")


## **它取的是敌方那一侧，而这件事有一个真实的对照组。**
##
## 上一条在「产品把 side 读成 player」时**不一定红**：绝大多数模板的玩家侧也不挂 statuses，
## 两侧都是空表就对得上。故这里单独找出**两侧不同**的那几份模板来钉 ——
## 找不到就前提红（内容变了它会告诉你，而不是静默空转）。
func test_reading_the_wrong_side_would_be_visible() -> void:
	var differing: Array = []
	for enc_id in _every_wired_enc_id():
		var wired: String = SkeletonWorldEncounter.resolve_trigger(String(enc_id))
		var mine := _dedup(_raw_enemy_status_ids(wired))
		var theirs := _dedup(_raw_player_status_ids(wired))
		if mine == theirs:
			continue
		differing.append(String(enc_id))
		assert_eq(Array(SkeletonWorldEncounter.enemy_status_ids(String(enc_id))), mine,
			("'%s' 两侧挂的词条不同（敌方 %s / 玩家 %s）—— 产品必须取敌方那一份。"
				+ "取错侧 = 屏上那句「强敌身上…」说的是玩家自己")
				% [enc_id, mine, theirs])
	gut.p("[Q4] 两侧词条不同的模板：%s" % [differing])
	assert_gt(differing.size(), 0,
		("前提：内容里得有一份模板的两侧词条不同（今天是 boss 那一场：敌方挂金刚不坏、玩家侧空）—— "
			+ "没有它，「取错侧」这个变异在全部模板上都对得上，上一条门就抓不到它"))


## 全部**装配好**（触发器的 `encounter_id` 非 null）的 `enc.*` id，按字典序。
## 未装配的跳过而不是判红：那是内容侧的合法中间态（同 `enemy_roster` 那条门的口径）。
func _every_wired_enc_id() -> Array:
	var out: Array = []
	for d in SkeletonWorldEncounter.TRIGGER_DIRS:
		var da := DirAccess.open(String(d))
		if da == null:
			continue
		for f in da.get_files():
			if not String(f).ends_with(".json"):
				continue
			var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(String(d) + String(f)))
			if typeof(parsed) != TYPE_DICTIONARY:
				continue
			var id: String = String((parsed as Dictionary).get("id", ""))
			if id.is_empty() or out.has(id):
				continue
			if SkeletonWorldEncounter.resolve_trigger(id).is_empty():
				continue
			out.append(id)
	out.sort()
	return out


# ---------- W3：内力供给（`unit_qi_regen`）—— 「这一场谁的内力回不回」的那把钥匙 ----------
#
# 它唯一的消费者是世界屏邻接按钮上那一格（`SkeletonMain._tile_qi_supply` → `world_context` 的
# `qi_supply` 键）。**它是 `enemy_roster` / `enemy_status_ids` 的第三个姊妹，自律逐字相同**：
# 只返一种标量、一个战斗字段都不带（`stats` / `loadout_id` / `statuses` / 拓扑一律不看）。
#
# **但它比那两个多守一件事：两侧都要返，而且必须是两份不同的表。**
# U-3 实测断供的两半是**方向不同的两个效应**（玩家侧断供 = 吃内力的 build 后段哑火；
# 敌方侧断供 = 不锁场的 build 拿到补偿），把它们合成一个数就是把两个自变量绑成一个。


## 原始 JSON 里，这份 `encounter.*` 模板某一侧的 `qi_regen`（**独立路径**：不经 `EncounterSetup`，
## 故「模板 loader 把 side 或 qi_regen 读错了」这种错在两边不会一起发生）。
## **缺省 0 在这里也要自己写一遍**（不去问产品那条归一化）：`qi_regen` 是 schema 上的可选字段。
func _raw_qi_regen(encounter_id: String, side: String) -> Array:
	var n: int = encounter_id.get_slice_count(".")
	var path: String = "res://labs/combat_lab/data/encounters/%s.json" % [
		encounter_id.get_slice(".", n - 1) if n > 0 else encounter_id]
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	var out: Array = []
	if typeof(parsed) != TYPE_DICTIONARY:
		return out
	for u in ((parsed as Dictionary).get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != side:
			continue
		out.append(int(unit.get("qi_regen", 0)))
	return out


## **两侧的回气表 = 模板里那一侧每个单位的 `qi_regen`，按内容序、不去重**
## （对**全部**装配好的 `enc.*` 各跑一遍，不挑样本）。
##
## **刻意不去重**：两个敌人各回 3 与「一个敌人回 3」不是同一件事 —— 屏上那一格取的是上下界，
## 去重不改上下界，但去重会让「这一场有几个人」这件事在钥匙这一层就丢掉，
## 而上下界的正确性依赖每一个单位都在表里（`temple_thunder_guard` 的 6 与 2 是两个不同的人）。
##
## **变异钉**：把 `unit_qi_regen` 里的两个 `match` 分支对调（两侧读反）→ 本条红；
## 把 `qi_regen` 换成任何别的字段 → 本条红。
func test_the_qi_regen_is_exactly_what_the_template_writes_on_each_side() -> void:
	var checked: int = 0
	for enc_id in _every_wired_enc_id():
		var wired: String = SkeletonWorldEncounter.resolve_trigger(String(enc_id))
		checked += 1
		var got: Dictionary = SkeletonWorldEncounter.unit_qi_regen(String(enc_id))
		assert_eq(Array(got["player"] as PackedInt32Array), _raw_qi_regen(wired, "player"),
			"'%s'（→ %s）玩家侧每回合回多少内力与模板里写的对不上" % [enc_id, wired])
		assert_eq(Array(got["enemy"] as PackedInt32Array), _raw_qi_regen(wired, "enemy"),
			"'%s'（→ %s）敌方侧每回合回多少内力与模板里写的对不上" % [enc_id, wired])
	gut.p("[W3] 回气门覆盖 %d 份装配好的遭遇" % [checked])
	assert_gt(checked, 10, "前提：至少 11 份遭遇装配好了（否则这道门几乎什么也没扫）")


## **两侧不是同一份表，而这件事有一个真实的对照组。**
##
## 上一条在「产品把两侧读成同一份」时**不一定红**：若内容里每一格两侧恰好相同，两份表就对得上。
## 故这里单独找出**两侧真的不同**的那几份来钉 —— 找不到就前提红。
##
## ⚠️ **别把这一条换成「断没断供」的布尔判据**：今天全仓唯一那份断供
## （`encounter.qinghe.escort_ironclad`）是**两侧同时断**的，任何布尔谓词在「读错侧」的变异下
## 读数完全相同。**抓得住它的只有数值本身。**
func test_w3_reading_the_wrong_side_would_be_visible() -> void:
	var differing: Array = []
	for enc_id in _every_wired_enc_id():
		var wired: String = SkeletonWorldEncounter.resolve_trigger(String(enc_id))
		var mine := _raw_qi_regen(wired, "enemy")
		var theirs := _raw_qi_regen(wired, "player")
		if mine == theirs:
			continue
		differing.append(String(enc_id))
		var got: Dictionary = SkeletonWorldEncounter.unit_qi_regen(String(enc_id))
		assert_eq(Array(got["enemy"] as PackedInt32Array), mine,
			"'%s' 两侧回气不同（敌方 %s / 玩家 %s）—— 产品必须取敌方那一份" % [enc_id, mine, theirs])
		assert_eq(Array(got["player"] as PackedInt32Array), theirs,
			"'%s' 两侧回气不同（敌方 %s / 玩家 %s）—— 产品必须取玩家那一份" % [enc_id, mine, theirs])
	gut.p("[W3] 两侧回气不同的遭遇：%s" % [differing])
	assert_gt(differing.size(), 3,
		("前提：内容里得有至少四份遭遇两侧回气不同 —— 没有它们，「读错侧」这个变异"
			+ "在全部模板上都对得上，上一条门就抓不到它"))


## **今天全仓「两侧全断」恰有一份，另有一份只在敌侧断供；两件事都必须写成会红的断言。**
##
## 逐份扫 `data/encounters/` **全部**模板（不抽查），数「该侧全员 `qi_regen == 0`」的份数。
## 它同时钉住两件事：
##   ① **判据 ③ 那两种处境今天真的存在**（有一份断供的、也有一堆不断供的对照）；
##   ② 清河茶棚普通居民战是**唯一单侧断供样本**：玩家 +6、阿禾 0。它不属于世界路线
##      `TRIGGER_DIRS`，所以不能拿它替换上面两条世界屏「比数值不比布尔」的门；这里只钉住
##      精确 id 与两侧形状，防止未来内容悄悄把这个例外扩散成无声明惯例。
func test_w3_qi_cutoff_template_inventory_is_exact_and_local_exception_stays_bounded() -> void:
	var dir := DirAccess.open("res://labs/combat_lab/data/encounters/")
	assert_not_null(dir, "前提：遭遇模板目录打得开")
	if dir == null:
		return
	var total: int = 0
	var both: Array = []
	var one_sided: Array = []
	for f in dir.get_files():
		if not String(f).ends_with(".json"):
			continue
		var parsed: Variant = JSON.parse_string(
			FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/" + String(f)))
		if typeof(parsed) != TYPE_DICTIONARY:
			continue
		total += 1
		var id: String = String((parsed as Dictionary).get("id", ""))
		var p_dry: bool = true
		var e_dry: bool = true
		var p_any: bool = false
		var e_any: bool = false
		for u in ((parsed as Dictionary).get("units", []) as Array):
			var unit: Dictionary = u
			var regen: int = int(unit.get("qi_regen", 0))
			match String(unit.get("side", "")):
				"player":
					p_any = true
					p_dry = p_dry and regen == 0
				"enemy":
					e_any = true
					e_dry = e_dry and regen == 0
		if p_any and e_any and p_dry and e_dry:
			both.append(id)
		elif (p_any and p_dry) or (e_any and e_dry):
			one_sided.append(id)
	gut.p("[W3] %d 份模板：两侧全断 %s · 单侧全断 %s" % [total, both, one_sided])
	assert_eq(both.size(), 1,
		("全仓「两侧都不回气」的模板今天恰有一份（U-3 改的 `encounter.qinghe.escort_ironclad`）—— "
			+ "得到 %s。**判据 ③ 的「这两种处境」就是它与其余那些**；这一份没了，"
			+ "世界屏那一格就退化成「每格都一样」，玩家读完仍然只能瞎选") % [both])
	one_sided.sort()
	assert_eq(one_sided, ["encounter.qinghe.a_he_teahouse_assault", "encounter.qinghe.shen_shuoshu_teahouse_assault"],
		("全仓**单侧**全断模板应恰为清河茶棚阿禾与沈说书暴力交互，得到 %s。该本地镇内遭遇不在世界路线 "
			+ "TRIGGER_DIRS，不能据此放宽或替换世界屏的逐侧数值门") % [one_sided])
	assert_eq(_raw_qi_regen("encounter.qinghe.a_he_teahouse_assault", "player"), [6],
		"阿禾暴力交互的玩家侧必须明确回气 +6，不能随敌侧一起被误判为断供")
	assert_eq(_raw_qi_regen("encounter.qinghe.a_he_teahouse_assault", "enemy"), [0],
		"阿禾暴力交互的敌侧必须是契约锁定的 qi_regen 0")
	assert_eq(_raw_qi_regen("encounter.qinghe.shen_shuoshu_teahouse_assault", "player"), [6])
	assert_eq(_raw_qi_regen("encounter.qinghe.shen_shuoshu_teahouse_assault", "enemy"), [0])
