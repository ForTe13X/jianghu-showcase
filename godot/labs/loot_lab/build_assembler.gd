class_name LtBuildAssembler
extends RefCounted
## 装备 → build 桥（loot_lab L6）。纯静态 `augment(character, inventory, items) -> 增强 CharacterState dict | null`：
## 把已装备物品的 `stat_mods`/`grant_status_ids` 在**进 EncounterSetup 之前**展开进一份 CharacterState dict
## 副本，使装备价值经两条**既有** combat 通道下沉进战斗——`stat_mods → character.stats`（BattleAssembler
## `_unit_state`:140-143 读）、`grant_status → character.statuses`（`_status_maps`:167 读）——故 **combat 零改动、
## loot_lab→combat 零 import**。设计权威 = loot_lab/CONTRACT.md「LtBuildAssembler（装备→build 桥）」条目 +
## 决策 #5 投影纪律 + 通道纪律 P4。**零 RNG、不依赖 Node/场景树**（ADR-0002 #2 #4 / CLAUDE.md #3）。
##
## **每战投影，永不回写持久 stats（决策 #5 / 对抗验证 1c）**：augment 只在**深拷贝副本**上算（`character.duplicate(true)`
## 一次性隔离 stats/statuses/嵌套 status dict，照 `world_encounter.gd:96-113` 的「to_dict 副本 + duplicate」范式），
## **永不 mutate 入参 character/inventory/items**。持久层永远存基础（未装备）stats，装备每次进战重新展开——防绕过
## reducer 改状态、防再战/再装重复叠。故同一 character 连续 augment 结果恒等（无累积副作用）。
##
## **通道纪律 P4（写进夹取处注释）**：只有 `stat_mods` 走本 lab 自定的 provisional `STAT_CAP` 夹取（烘焙进 stats、
## 受 cap）；`grant_status` 承载的 status **内含的** stat_mods（若有）在 combat 运行时叠加、**不经本 cap**——两条
## 属性加成通道溢出行为不同（stat_mods 受 cap / status.stat_mods 运行时绕 cap），纪律防平衡缝。夹取 floor = 0
## （Stats 非负不变量：下游 `Stats.from_dict` reject 负值，装备负项[如武器 speed-1]夹到 0 才能被 EncounterSetup
## 归一化吃下）；夹取 cap = STAT_CAP，与 combat 既有界协调（见常量注释）。
##
## **grant_status 按 status_id merge，不重复 append（对抗验证 P3）**：BattleAssembler `_status_maps`（:170）对
## `character.statuses` 里**重复 status_id fail-loud**（source 域 ≡ StatusDef.id，同 id 只能一份实例）——模板/心法
## 已带某 status + 装备再授予同 id、或多件装备授予同 id 时，简单 append 会让 `_status_maps` abort 战斗。故 augment
## 把同 status_id 合并成**一条** StatusEffect dict。**augment 不能 import `StatusDef` 读 per-status `stack_rule`**
## （那是 combat class，破零 import；且 core `StatusEffect` 本身无 stack_rule 字段），故用**固定自洽合并规则**（见
## `_merge_status`）：stacks 相加（add_stacks 语义，运行时 battle_sim 再夹 max_stacks）、duration longer-wins（永久
## 胜有限，永不缩短既有 buff）。
##
## **只造 raw Dictionary，不引任何 combat/StatusEffect class_name（P5 硬纪律）**：augment 构造的 status 用 canonical
## **字面** `{status_id, stacks, duration, source}`（与 core `StatusEffect.STATUS_KEYS` 逐字段对齐），**不调
## `StatusEffect.from_dict`/`.new`、不 import `StatusDef`**——保 loot_lab→combat 零耦合。dict 形状由单测「round-trip
## against 真 `StatusEffect`」钉死（测试 import StatusEffect 比对，产品不引）。
##
## **v1 不注入 loadout（grant_skill_ids 惰性台账，递延 L11）**：augment 刻意不碰 loadout/skills——功法参战无零改动
## 路径（EncounterSetup/CharacterState/unit 无「运行时授予招式」字段），见 STATUS「功法参战递延 L11」。
##
## **三值 / fail-loud**：character 形状不对（无 stats 或 statuses）/ inventory 坏形状（`LtInventory.is_valid` 不过）/
## equipped 引用的 item_id 不在 items 目录 → push_error 返回 null；无装备（全空槽）→ 返回 character 的**深拷贝原样**
## （非原引用，同投影纪律）。
##
## **只 import 同 lab `LtItemDef`/`LtInventory`**（读 stat_mods/grant_status_ids/STAT_MOD_KEYS / equipped/EQUIP_SLOTS）；
## 属性键/status canonical 键各自声明或读 dict 字段，**绝不 import 任何 combat class_name**（check_lab_boundary 会抓；
## StatusEffect 虽是 core[放行]，但 P5 纪律仍禁在产品引用）。

## provisional stat 夹取上界（决策 #6，loot_lab 自定 clamp，**不改 core**——core Stats 无上界）。
## **取 10000 与 combat 既有界协调**（勿引入双权威隐性平衡旋钮）：combat `power ≤ 10000`、单件 `stat_mods |v| ≤
## 10000`（`LtItemDef.STAT_MOD_ABS_MAX` = `StatusDef.STAT_MOD_ABS_MAX`）、`DamagePipeline` fold clamp 均以 10000 为
## 量纲天花板；augment 后单维属性不越过同一 10000 上界 = 不新增超出既有天花板的平衡旋钮。正式定标归 L8 --lootsim。
const STAT_CAP: int = 10000
## 夹取下界 = Stats 非负不变量（core `Stats.STAT_MIN` = 0）。装备负项（如武器 speed-1）夹到 0——否则 augment 产的
## 负属性会被下游 `Stats.from_dict`（reject 负值）打回、整场装配 fail，故这是**正确性 floor**非纯平衡选择。
const STAT_FLOOR: int = 0

## augment 造 status 时的 canonical 默认值（与 core `StatusEffect` 的 `STACKS_DEFAULT`/`DURATION_PERMANENT` 同值，
## **各自声明不 import**——同 LtItemDef.STAT_MOD_ABS_MAX 复用 combat 口径但各自声明的先例）。装备附着 = 永久
## self-status（duration = -1 永久），每份授予 1 层。
const STATUS_STACKS_DEFAULT: int = 1
const STATUS_DURATION_PERMANENT: int = -1


## 把 inventory 已装备物品展开进 character 副本 → 增强 CharacterState dict（或 null fail-loud）。
## items = `{item.* : LtItemDef}` 目录（调用方 L9 提供；augment 据 equipped 的 item id 查它）。**不 mutate 任何入参。**
static func augment(character: Dictionary, inventory: Dictionary, items: Dictionary) -> Variant:
	# --- fail-loud：character 形状（须 CharacterState dict 的 stats/statuses 两字段）---
	if typeof(character.get("stats")) != TYPE_DICTIONARY:
		push_error("LtBuildAssembler.augment: character.stats 缺失或非 Dictionary（须 CharacterState dict）")
		return null
	if typeof(character.get("statuses")) != TYPE_ARRAY:
		push_error("LtBuildAssembler.augment: character.statuses 缺失或非数组（须 CharacterState dict）")
		return null

	# --- fail-loud：inventory 形状（strict shape gate，同 ledger 的 is_valid 门）---
	if not LtInventory.is_valid(inventory):
		push_error("LtBuildAssembler.augment: inventory 形状非法（LtInventory.is_valid 不过）")
		return null

	# --- 每战投影：先深拷贝，只在副本上算，永不改入参（对抗验证 1c，照 world_encounter.gd:96-113 范式）---
	var out: Dictionary = character.duplicate(true)
	var stats: Dictionary = out["stats"]         # 深拷贝后的副本 stats（下面就地夹取只动副本）
	var statuses: Array = out["statuses"]         # 深拷贝后的副本 statuses（含各嵌套 status dict 的独立拷贝）

	var equipped: Dictionary = inventory["equipped"]
	# ① 先**跨全部非空槽累加** stat_mods 增量，**末尾一次性夹取**——避免中途 floor/cap 与总和不一致
	#   （例：base 3、A 给 -5、B 给 +5：逐件夹会 3→0→5，累加后夹得正确的 3）。加法可交换 → 与遍历序无关。
	var stat_deltas: Dictionary = {}
	for slot in LtInventory.EQUIP_SLOTS:
		var item_id: String = String(equipped.get(slot, ""))
		if item_id.is_empty():
			continue                              # 空槽跳过（固定槽集预播空串）
		if not items.has(item_id) or not (items[item_id] is LtItemDef):
			push_error("LtBuildAssembler.augment: equipped 槽 '%s' 的 item '%s' 不在 items 目录（或非 LtItemDef）" % [slot, item_id])
			return null
		var item: LtItemDef = items[item_id]
		for k in LtItemDef.STAT_MOD_KEYS:
			if (item.stat_mods as Dictionary).has(k):
				stat_deltas[k] = int(stat_deltas.get(k, 0)) + int(item.stat_mods[k])
		# ② grant_status：按 status_id 合并进副本 statuses（不重复 append，见 _merge_status）。
		for sid in item.grant_status_ids:
			_merge_status(statuses, String(sid))
		# ③ grant_skill_ids：v1 **不注入 loadout**（惰性台账，参战递延 L11）——刻意不碰 loadout/skills。

	# **通道纪律 P4**：只有 stat_mods 走本 STAT_CAP 夹取（烘焙进 stats、受 cap）；grant_status 承载的 status
	# 内含的 stat_mods 在 combat 运行时叠加、**绕过本 cap**（两通道溢出行为不同，纪律防平衡缝，见类注释）。
	# 末尾一次性夹取到 [STAT_FLOOR(0), STAT_CAP]（floor 0 = Stats 非负不变量，见 STAT_FLOOR 注释）。
	for k in stat_deltas:
		stats[k] = clampi(int(stats.get(k, 0)) + int(stat_deltas[k]), STAT_FLOOR, STAT_CAP)

	return out


## Apply an already authorized effective stat projection without recalculating
## equipment. The caller owns source/ownership admission. This only copies the
## seven core integer stats and uses this owner's existing status merge.
static func augment_projection(character: Dictionary, effective_stats: Dictionary,
		grant_status_ids: Array) -> Variant:
	var error := _projection_error(character, effective_stats, grant_status_ids)
	if not error.is_empty():
		push_error("LtBuildAssembler.augment_projection: " + error)
		return null
	var out: Dictionary = character.duplicate(true)
	out["stats"] = effective_stats.duplicate(true)
	for status_id: String in grant_status_ids:
		_merge_status(out["statuses"], status_id)
	return out


static func _projection_error(character: Dictionary, effective_stats: Dictionary,
		grant_status_ids: Array) -> String:
	if not character.get("stats") is Dictionary or not character.get("statuses") is Array:
		return "character requires stats and statuses"
	if effective_stats.size() != Stats.STAT_KEYS.size():
		return "effective stats require the complete core stat keys"
	for key: String in Stats.STAT_KEYS:
		# Core Stats has no gameplay ceiling. The source resolver has already
		# bounded the four equipment-modified fields; never clamp a second time.
		if typeof(effective_stats.get(key)) != TYPE_INT or effective_stats[key] < Stats.STAT_MIN:
			return "effective stats require nonnegative core integers"
	var grants: Dictionary = {}
	for status_id: Variant in grant_status_ids:
		# Core status identity grammar is a nonempty String; content namespaces
		# and actual definitions are the source owner's separate admission.
		if typeof(status_id) != TYPE_STRING or status_id.is_empty():
			return "granted status identity must be a nonempty String"
		grants[status_id] = int(grants.get(status_id, 0)) + 1
	var seen: Dictionary = {}
	for value: Variant in character["statuses"]:
		if not value is Dictionary or value.size() != 4 \
				or not value.has_all(["status_id", "stacks", "duration", "source"]):
			return "existing status requires its canonical core fields"
		var status: Dictionary = value
		if typeof(status["status_id"]) != TYPE_STRING or status["status_id"].is_empty() \
				or seen.has(status["status_id"]) or typeof(status["source"]) != TYPE_STRING \
				or typeof(status["stacks"]) != TYPE_INT or status["stacks"] < 1 \
				or typeof(status["duration"]) != TYPE_INT \
				or (status["duration"] != STATUS_DURATION_PERMANENT and status["duration"] < 1):
			return "existing status is not a canonical unique core status"
		if status["stacks"] > 9223372036854775807 - int(grants.get(status["status_id"], 0)):
			return "granted status stacks would overflow"
		seen[status["status_id"]] = true
	return ""


## 把一个装备授予的 status_id 合并进副本 statuses（list of StatusEffect canonical dict）。**就地改副本**（调用方
## 已深拷贝隔离入参）。**固定自洽合并规则**（augment 不能 import StatusDef 读 per-status stack_rule = 保零 combat
## import；core StatusEffect 亦无 stack_rule）：
##   · 同 status_id 已存在（模板/心法带 或 另一件装备授予）→ 合并进那一条，**不重复 append**（否则
##     BattleAssembler._status_maps:170 对重复 id fail-loud abort 战斗，对抗验证 P3）：
##       stacks   = 现有 + 1（add_stacks 语义：每份授予贡献 1 层；运行时 battle_sim 再夹 max_stacks，本层不夹）
##       duration = longer-wins（永久 -1 胜任何有限；否则取 max）——永不缩短既有 buff
##       source/status_id 保留（source 域 ≡ status_id[battle_assembler:160]，source 仅装饰不参与合并判定）
##   · 未存在 → append 一条 canonical StatusEffect dict **字面**（装备附着 = 永久 self-status，1 层，source ""）。
static func _merge_status(statuses: Array, status_id: String) -> void:
	for entry in statuses:
		if typeof(entry) != TYPE_DICTIONARY:
			continue                              # 非 dict 元素（坏内容）留给下游 StatusEffect.from_dict fail-loud
		var e: Dictionary = entry
		if String(e.get("status_id", "")) == status_id:
			e["stacks"] = int(e.get("stacks", STATUS_STACKS_DEFAULT)) + STATUS_STACKS_DEFAULT
			e["duration"] = _merge_duration(int(e.get("duration", STATUS_DURATION_PERMANENT)), STATUS_DURATION_PERMANENT)
			if not e.has("source"):
				e["source"] = ""                  # 补齐 canonical 键（保 round-trip against 真 StatusEffect 稳定）
			return
	# **只造 raw Dictionary，不 import/调 StatusEffect.from_dict/.new**（P5 硬纪律）。字段/键与 core
	# StatusEffect.STATUS_KEYS（status_id/stacks/duration/source）逐字段对齐 → 测试 round-trip 钉死形状。
	statuses.append({
		"status_id": status_id,
		"stacks": STATUS_STACKS_DEFAULT,
		"duration": STATUS_DURATION_PERMANENT,
		"source": "",
	})


## duration 合并：永久（-1）= 无限，胜任何有限时长；否则取较长的有限时长（longer-wins，永不缩短既有 buff）。
## 装备授予恒为永久（b = STATUS_DURATION_PERMANENT），故合并结果恒为永久——但保留通用式以自洽。
static func _merge_duration(a: int, b: int) -> int:
	if a == STATUS_DURATION_PERMANENT or b == STATUS_DURATION_PERMANENT:
		return STATUS_DURATION_PERMANENT
	return maxi(a, b)
