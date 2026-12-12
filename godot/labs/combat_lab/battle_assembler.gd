class_name BattleAssembler
extends RefCounted
## EncounterSetup → 战斗运行时装配器（combat_lab C7b）。BattleSim.resolve 的输入准备层：把 C7a 的声明式
## EncounterSetup（+ arena 拓扑 + 内容库）折算为**可推演的初始 canonical 战斗状态**，并做 setup loader 留下的
## 跨文件引用校验（unit.zone ∈ arena.zones、增援 zone ∈ arena.reinforce_zones——此时 arena 已加载，可交叉验）。
## 纯静态；内容/arena 从 res:// data 目录读盘（FileAccess/DirAccess，非场景树，同 core SaveManager 惯例），
## assemble 本体是**纯函数**（对 setup+arena 确定），故推演同构性不破（不读 world 可变状态）。
##
## 归属边界（STATUS「下次建议」①）：本类只做「声明 → 初始运行时状态」的一次性映射 + 内容加载；
##   每回合驱动（regen/掷骰/胜负/增援波次）归 BattleSim.resolve（C7b 结算循环），本类不碰。
##
## 映射（STATUS 明列）：character.stats.hp → hp/hp_max、character.stats.inner → qi/qi_max、
##   qi_regen/roles/escape_threshold/cell/character.statuses（→ status_id 串）落位；attack/defense/speed/evasion
##   从 stats 复制入运行时（战斗掷骰消费，T1 静态）；wave==0 → onfield=true（wave>=1 增援待 resolve 放行）。
##
## 运行时 unit 状态形（canonical dict，键序权威 UNIT_STATE_KEYS）：全 String 键、int/bool/string/数组值——
##   经 Reducer 施加、StateHash 冻结（落地不变量①③）。cooldowns/charges_spent/threat_from 是子 dict
##   （skill_id/mindlaw_id 键含点，Reducer 路径经 WorldDelta.join_segments 包裹）。

const SKILLS_DIR := "res://labs/combat_lab/data/skills/"
const LOADOUTS_DIR := "res://labs/combat_lab/data/loadouts/"
const MINDLAWS_DIR := "res://labs/combat_lab/data/mindlaws/"
const STATUSES_DIR := "res://labs/combat_lab/data/statuses/"
const ARENAS_DIR := "res://labs/combat_lab/data/arenas/"

## 运行时 unit 状态键（唯一权威，顺序固定；决定 to_dict/hash 的字段集，未知即装配 bug）。
## ST2：statuses 保留为**成员 id 数组**（membership 权威——Reducer 的 remove 按值删，到期可真删）；
## 状态实例的两个标量属性拆为**按 status_id 键的平行子 dict**（同 cooldowns/threat_from 惯例）：
##   status_durations{status_id:int}（剩余时长，-1 永久 / >0 活跃 / 0 墓碑=非成员）、
##   status_stacks{status_id:int}（当前层数，>=1 活跃 / 0 墓碑）。
## **为何拆平行标量 dict 而非 [{id,stacks,duration}] 数组**：WorldDelta.value 只收标量（int/string/bool），
##   Reducer 无 dict 键删除 op——数组套 dict 既建不出也改不动。设计文档 §3 的「S4 形」是**逻辑速记**，
##   物理编码经 reducer 只能是标量叶（STATUS「含点 id 段经 WorldDelta 包裹」指的正是此）。不变量：
##   `id ∈ statuses ⇔ status_durations[id] != 0`（成员=数组权威；子 dict 是派生属性）。
const UNIT_STATE_KEYS: PackedStringArray = [
	"side", "zone", "cell", "hp", "hp_max", "qi", "qi_max", "shield",
	"escape_progress", "escape_threshold", "qi_regen", "onfield", "wave",
	"attack", "defense", "speed", "evasion",
	"roles", "statuses", "status_durations", "status_stacks", "cooldowns", "charges_spent", "threat_from",
]


## 加载内容库：{skills:{id:SkillDef}, loadouts:{character_id:LoadoutDef}, mindlaws:{id:MindlawDef},
## statuses:{status_id:StatusDef}（ST2 起——运行时读 stat_mods/stack_rule/dot），immobilize:[status_id]}。
## immobilize 域（ST3 起）**从 StatusDef.immobilize 派生**（唯一权威，已删原 immobilize_status_registry.json）。
## 缺目录/坏文件 fail-loud（push_error）但不崩，返回可用的部分（同 core loader 风格）。
static func load_libs() -> Dictionary:
	var statuses: Dictionary = _load_dir(STATUSES_DIR, "status")
	return {
		"skills": _load_dir(SKILLS_DIR, "skill"),
		"loadouts": _load_dir(LOADOUTS_DIR, "loadout"),
		"mindlaws": _load_dir(MINDLAWS_DIR, "mindlaw"),
		"statuses": statuses,
		"immobilize": _derive_immobilize(statuses),
	}


## 按 topology_id 从 arena 目录找出对应 TacticalMapSpec。未找到 → push_error 返回 null。
static func load_arena(topology_id: String) -> TacticalMapSpec:
	var da := DirAccess.open(ARENAS_DIR)
	if da == null:
		push_error("BattleAssembler.load_arena: 无法打开 arena 目录 %s" % ARENAS_DIR)
		return null
	da.list_dir_begin()
	var fn := da.get_next()
	while fn != "":
		if not da.current_is_dir() and fn.ends_with(".json"):
			var text := FileAccess.get_file_as_string(ARENAS_DIR + fn)
			var spec := TacticalMapSpec.from_json_string(text)
			if spec != null and spec.id == topology_id:
				da.list_dir_end()
				return spec
		fn = da.get_next()
	da.list_dir_end()
	push_error("BattleAssembler.load_arena: 未找到 topology '%s'（%s 下无匹配 arena）" % [topology_id, ARENAS_DIR])
	return null


## 装配初始 canonical 战斗状态。cross-validate（unit.zone ∈ arena、增援 zone ∈ reinforce_zones）→ 失败 null。
## 返回 {"state": Dictionary（canonical 初始态）, "order": Array[String]（单位遍历序 = setup 序，确定性）}。
static func assemble(setup: EncounterSetup, arena: TacticalMapSpec) -> Variant:
	if setup == null or arena == null:
		push_error("BattleAssembler.assemble: setup/arena 不能为 null")
		return null
	if setup.topology_id != arena.id:
		push_error("BattleAssembler.assemble: setup topology_id 与 arena.id 不一致")
		return null
	if arena.schema_version == TacticalMapSpec.SCHEMA_VERSION and not _validate_spatial_starts(setup, arena):
		return null

	var zone_ids: Dictionary = {}
	for z in arena.zones:
		zone_ids[(z as Dictionary)["id"]] = true
	var reinforce_ok: Dictionary = {}
	for rz in arena.reinforce_zones:
		reinforce_ok[rz] = true

	var units: Dictionary = {}
	var order: Array = []
	for u in setup.units:
		var uid: String = (u as Dictionary)["id"]
		var zone: String = (u as Dictionary)["zone"]
		# 跨文件引用校验（setup loader 未做，装配器此时持 arena 可交叉验）。
		if not zone_ids.has(zone):
			push_error("BattleAssembler.assemble: 单位 '%s' 的 zone '%s' 不在 arena '%s' 的 zones 中" % [uid, zone, arena.id])
			return null
		var wave: int = (u as Dictionary)["wave"]
		if wave >= 1 and not reinforce_ok.has(zone):
			push_error("BattleAssembler.assemble: 增援单位 '%s'（wave %d）的入场 zone '%s' 不在 arena.reinforce_zones %s 中" % [uid, wave, zone, arena.reinforce_zones])
			return null

		var unit_state := _unit_state(u as Dictionary)
		if arena.schema_version == TacticalMapSpec.SCHEMA_VERSION:
			unit_state["spatial_obstacle_active"] = false
			unit_state["spatial_obstacle_key"] = ""
			unit_state["spatial_obstacle_kind"] = ""
			unit_state["spatial_obstacle_zone"] = ""
			unit_state["spatial_obstacle_x"] = 0
			unit_state["spatial_obstacle_y"] = 0
			unit_state["spatial_obstacle_use_seq"] = -1
		units[uid] = unit_state
		order.append(uid)

	var state: Dictionary = {
		"turn": 0,
		"result": "",
		"units": units,
	}
	return {"state": state, "order": order}


## Cross-file v2 deployment closure. This executes before canonical state exists.
static func _validate_spatial_starts(setup: EncounterSetup, arena: TacticalMapSpec) -> bool:
	var band_by_side: Dictionary = {}
	for raw_band in arena.deployment_bands:
		band_by_side[String(raw_band["side"])] = raw_band
	var occupied: Dictionary = {}
	var live_by_side: Dictionary = {"player": [], "enemy": []}
	var declared_positions: Dictionary = {}
	var declared_by_side: Dictionary = {"player": [], "enemy": []}
	for raw_unit in setup.units:
		var unit: Dictionary = raw_unit
		var position := {"zone": String(unit["zone"]), "cell": (unit["cell"] as Array).duplicate()}
		if not arena.is_position(position) or arena.movement_cost(position) <= 0:
			push_error("BattleAssembler.assemble: v2 单位 '%s' 起点越界或 blocked" % unit["id"])
			return false
		var key := arena.position_key(position)
		# A spatial reinforcement may be released in the same batch as any other
		# pending wave when capacity permits.  Reserve every authored start here,
		# not only wave-0, so the runtime can never publish overlapping arrivals.
		if declared_positions.has(key):
			push_error("BattleAssembler.assemble: v2 单位/增援起点全局重复")
			return false
		declared_positions[key] = String(unit["id"])
		var side := String(unit["side"])
		(declared_by_side[side] as Array).append(position)
		if int(unit["wave"]) == 0:
			occupied[key] = true
			if not band_by_side.has(side) or not (band_by_side[side]["positions"] as Array).has(position):
				push_error("BattleAssembler.assemble: v2 wave-0 单位 '%s' 起点不属于本 side deployment band" % unit["id"])
				return false
			(live_by_side[side] as Array).append(position)
	for player_pos in live_by_side["player"]:
		var reachable := false
		for enemy_pos in live_by_side["enemy"]:
			var goal_positions: Array = []
			var enemy_key := arena.position_key(enemy_pos)
			var without_enemy := occupied.duplicate()
			without_enemy.erase(enemy_key)
			for candidate in arena.neighbors(enemy_pos, without_enemy):
				if not occupied.has(arena.position_key(candidate)) or candidate == player_pos:
					goal_positions.append(candidate)
			var path := arena.best_path(player_pos, goal_positions, occupied)
			if not path.is_empty():
				reachable = true
				break
		if not reachable:
			push_error("BattleAssembler.assemble: v2 deployment 至少一方无可接触路径")
			return false
	# Every authored wave position must have a static route to at least one
	# opposite-side contact footprint.  Unit occupancy is intentionally ignored
	# here: dynamic occupancy is rechecked at release/planning time.
	for side in ["player", "enemy"]:
		var opponent := "enemy" if side == "player" else "player"
		for start_v in declared_by_side[side]:
			var start: Dictionary = start_v
			var reachable := false
			for target_v in declared_by_side[opponent]:
				var target: Dictionary = target_v
				var goals := arena.neighbors(target)
				if not arena.best_path(start, goals).is_empty():
					reachable = true
					break
			if not reachable:
				push_error("BattleAssembler.assemble: v2 每一 wave 起点必须存在可接触路径")
				return false
	return true


## 单个单位的初始运行时状态（键序 = UNIT_STATE_KEYS）。stats 全整数（CharacterState → Stats 已归一化）。
static func _unit_state(u: Dictionary) -> Dictionary:
	var character: Dictionary = u["character"]
	var stats: Dictionary = character["stats"]
	var hp: int = int(stats["hp"])
	var inner: int = int(stats["inner"])
	var wave: int = int(u["wave"])
	var smaps: Dictionary = _status_maps(character)
	return {
		"side": u["side"],
		"zone": u["zone"],
		# Combat-private canonical position: scalar leaves so Reducer can commit
		# zone + cell.x + cell.y atomically. EncounterSetup keeps its public [x,y].
		"cell": {"x": int((u["cell"] as Array)[0]), "y": int((u["cell"] as Array)[1])},
		"hp": hp,
		"hp_max": max(hp, 1),
		"qi": inner,
		"qi_max": inner,
		"shield": 0,
		"escape_progress": 0,
		"escape_threshold": int(u["escape_threshold"]),
		"qi_regen": int(u["qi_regen"]),
		"onfield": wave == 0,               # wave 0 初始在场；wave>=1 增援待 resolve 放行
		"wave": wave,
		"attack": int(stats["attack"]),
		"defense": int(stats["defense"]),
		"speed": int(stats["speed"]),
		"evasion": int(stats["evasion"]),
		"roles": (u["roles"] as Array).duplicate(),
		"statuses": smaps["ids"],                  # 起手状态成员 id（战前 buff = character.statuses）
		"status_durations": smaps["durations"],    # ST2：起手状态剩余时长（缺省永久 -1）
		"status_stacks": smaps["stacks"],          # ST2：起手状态层数（缺省 1）
		"cooldowns": {},
		"charges_spent": {},
		"threat_from": {},
	}


## character.statuses（StatusEffect canonical dict 列表）→ 运行时三件套：成员 id 数组 + 平行标量子 dict
## （status_durations/status_stacks，键 = status_id）。ST2：附着实例的 stacks/duration 落位（缺省 = StatusEffect
## 默认：duration 永久 -1、stacks 1），运行时 tick/stat_mods 读取消费。
##
## **重复起手 status_id 守卫**（DP2 §11，S0 加）：source domain 已裁 **≡ `StatusDef.id`**（同 ID 永远合并；
## 不引入实例级 source——那要改 runtime state 形状 + StateHash 复冻 + 全 golden 重录）。代价是起手 buff 若含
## 重复 status_id，成员数组会把 id **append 两次**、而平行子 dict 的 duration/stacks 被后者**静默覆盖** =
## 不一致（破不变量 `id ∈ statuses ⇔ status_durations[id] != 0` 的一一对应）→ 此处 fail-loud。
## **现 seed 内容无重复 → 加守卫 = 行为零变**。
static func _status_maps(character: Dictionary) -> Dictionary:
	var ids: Array = []
	var durations: Dictionary = {}
	var stacks: Dictionary = {}
	for s in (character.get("statuses", []) as Array):
		var sd: Dictionary = s
		var sid: String = sd["status_id"]
		if ids.has(sid):
			push_error("BattleAssembler: 起手 status 重复 id '%s'（character '%s'）——source domain ≡ StatusDef.id，同 ID 只能有一份实例；请合并 stacks/duration" % [sid, character.get("id", "?")])
			continue
		ids.append(sid)
		durations[sid] = int(sd.get("duration", StatusEffect.DURATION_PERMANENT))
		stacks[sid] = int(sd.get("stacks", StatusEffect.STACKS_DEFAULT))
	return {"ids": ids, "durations": durations, "stacks": stacks}


# ---------- 内容加载（fail-loud，读盘但不崩） ----------

## 读一个 def 目录 → {key: Def}。key：loadout 用 character_id（unit.loadout_id 引用它），其余用 id。
static func _load_dir(dir: String, kind: String) -> Dictionary:
	var out: Dictionary = {}
	var da := DirAccess.open(dir)
	if da == null:
		push_error("BattleAssembler._load_dir: 无法打开目录 %s" % dir)
		return out
	da.list_dir_begin()
	var fn := da.get_next()
	while fn != "":
		if not da.current_is_dir() and fn.ends_with(".json"):
			var text := FileAccess.get_file_as_string(dir + fn)
			var def: Variant = _load_one(kind, text)
			if def != null:
				var key: String = def.character_id if kind == "loadout" else def.id
				if out.has(key):
					push_error("BattleAssembler._load_dir: %s 键 '%s' 重复（%s）" % [kind, key, fn])
				out[key] = def
		fn = da.get_next()
	da.list_dir_end()
	return out


static func _load_one(kind: String, text: String) -> Variant:
	match kind:
		"skill":
			return SkillDef.from_json_string(text)
		"loadout":
			return LoadoutDef.from_json_string(text)
		"mindlaw":
			return MindlawDef.from_json_string(text)
		"status":
			return StatusDef.from_json_string(text)
	push_error("BattleAssembler._load_one: 未知内容类 '%s'" % kind)
	return null


## immobilize 域 status id 列表（ActionExecutor 撤离门注入；捕网禁轻功）。ST3 收编：**从 StatusDef.immobilize 派生**
## （唯一权威，替代原 combat-local immobilize_status_registry.json）。**排序**保证确定性——DirAccess 目录遍历序不跨
## 平台稳定，而 ActionExecutor._actor_immobilizing_status 取首个命中即报，域顺序须稳（否则多 immobilize 状态时归因漂）。
## 空 statuses / 无 immobilize 状态 → 空列表（门惰性，向后兼容 C5/C6）。
static func _derive_immobilize(statuses: Dictionary) -> Array:
	var out: Array = []
	for sid in statuses:
		if (statuses[sid] as StatusDef).immobilize:
			out.append(sid)
	out.sort()
	return out
