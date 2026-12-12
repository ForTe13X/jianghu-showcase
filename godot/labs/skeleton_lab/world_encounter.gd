class_name SkeletonWorldEncounter
extends RefCounted
## 出行遭遇 → 战斗装配（WT7b）。把出行途中触发的 `enc.*`（world_tile_lab 世界遭遇触发器）解析成一份可以
## 交给 battle_screen / BattleSim.resolve 打的 `EncounterSetup`——**玩家侧用当前 GameState 的玩家状态，
## 敌侧/拓扑/目标用遭遇模板**。纯静态、纯数据装配，不碰场景树（同 SkeletonGameState 分工）。
##
## **两层间接（WT7-design 定案）**：`enc.qinghe.bamboo_ambush`（世界叙事身份，WT5 埋在 tile.encounter_tables）
## →（WorldEncounterTrigger.encounter_id 钩子）→ `encounter.qinghe.bamboo_ambush`（combat_lab 战斗模板）。
## 为何不直接在 tile 存 `encounter.*`：模板 units[] 结构上强制内嵌固定 player+enemy 快照（balance-testing
## 载体），而世界触发要用**玩家当下真实状态**开打——本类就是补上「用 GameState 玩家覆盖模板玩家占位」这一步。
##
## **装备投影（L9b / EXEC_PLAN S2）**：`assemble` 在覆盖完玩家 stats/loadout 之后，还会把玩家已装备的物品
## 经 `LtBuildAssembler.augment` **展开进那一份 setup 副本的 `character`**（stat_mods 叠加进 `stats`、
## grant_status 按 status_id merge 进 `statuses`），使装备价值经两条既有 combat 通道下沉进战斗（combat 零改动）。
## **为什么落在这里而不是 `main.gd` 调 `build_setup` 之前**（loot_lab CONTRACT 原写的插入点是错的，本棒已订正）：
## `GameState.player` 的形状是 `{stats, loadout_id}`，**没有 `statuses` 数组** → `augment` 的 character 形状门
## 必然 fail-loud 返 null（装备静默完全不生效 + push_error 打红测试）。而这里的 `unit["character"]` 是**遭遇模板
## 经 `to_dict()` 出来的完整 CharacterState dict**（含 `statuses`），形状正确 —— 这是全链路上第一处「玩家侧
## character 已经是完整 CharacterState」的位置。
## **每战一次的投影，永不回写持久 stats**（loot_lab 决策 #5 / 对抗验证 1c）：只在 `template.to_dict()` 的副本上算，
## `GameState.player.stats` 永远存基础（未装备）值，装备每次进战重新展开。
##
## **跨 lab 边界（硬约束 #5）**：本类只碰三个已白名单的对方 contract **类型**——
##   - `WorldEncounterTrigger`（world_tile_lab 内容 def loader，WT7b 加入白名单）：解析 enc.* → encounter.* ID。
##   - `EncounterSetup`（combat_lab 产出类型，`from_json_string`/`from_dict`/`to_dict`）：装配战斗输入面。
##   - `LtBuildAssembler`（loot_lab 装备→build 桥，L9b 加入白名单）：纯静态 `augment`，只造 raw Dictionary、
##     无结算内核，与既有放行项同类。
## 不碰任何战斗结算内核（ActionExecutor/DamagePipeline…）——那是 ADR-0005 #9 的红线（渲染=播放非模拟）。
## **CL7a 起**触发器数据文件多 lab 来源（world_tile_lab + crime_law_lab 的 data/encounter_triggers/，见
## TRIGGER_DIRS），但**仍只反序列化为同一个 `WorldEncounterTrigger` 类**（追捕触发器复用同 schema，crime_law_lab
## CLAUDE.md 定案）——本类不引用任何 crime_law_lab class_name，故 check_lab_boundary 无新增消费（skeleton→
## crime_law_lab 的 `ClWantedState` 白名单条目在 game_state.gd 处，非本类）。读对方 data/*.json 是公共面消费，
## 同本类读 combat_lab 的 data/encounters/*.json、SkeletonGameState 读 world_tile_lab 的 data/tiles/*.json 惯例。
##
## **文件定位约定**：`enc.*`/`encounter.*` 的内容文件名 = ID 末段（combat 既有惯例，shot_runner.resolve_encounter
## 也依赖；如 `encounter.qinghe.bamboo_ambush` → `bamboo_ambush.json`）。加载后**校验文件内 id == 期望 ID**，
## 命名与内容不符即 fail-loud（挡住「文件名对了但内容 id 写错」的静默错配）。

## 遭遇触发器内容目录（多 lab fallback，CL7a）。两处都是各自 lab CONTRACT §输出类型 登记的公共面
## （data/encounter_triggers/*.json）：world_tile_lab 的世界遭遇触发器（bamboo_ambush 等）+ crime_law_lab 的
## 追捕触发器（six_doors_pursuit{,_dragnet}）。resolve_trigger 依列表顺序试 file_exists，第一个命中的用之。
## **basename 撞名防御**：当前两目录 basename 不撞；即便撞，命中后仍校验 `trig.id == enc_id`（文件名对但内容
## id 不符 → 返 ""），故不必新增去重机制。新增触发器来源 lab = 往本列表追加目录 + check_lab_boundary 白名单。
const TRIGGER_DIRS: PackedStringArray = [
	"res://labs/world_tile_lab/data/encounter_triggers/",
	"res://labs/crime_law_lab/data/encounter_triggers/",
]
## combat 遭遇模板目录（combat_lab CONTRACT §内容存放 登记的公共面：data/encounters/*.json）。
const ENCOUNTERS_DIR: String = "res://labs/combat_lab/data/encounters/"


## `enc.*` → 它装配的 `encounter.*` 模板 ID；未装配（encounter_id 为 null/占位）或触发器缺失/错配 → 返回
## 空串（合法「无战斗」，非错误——4 个 seed 触发器里当前只有 bamboo_ambush 装配了，其余留 null）。
static func resolve_trigger(enc_id: String) -> String:
	# 多目录 fallback（CL7a；**codex CL5+CL7 评审 finding 3 加固**）：逐目录 `<basename>.json` **在循环内 load +
	# 校验 id**——id 不符则 `continue` 试下一目录（basename 撞名时不遮蔽后续目录里的正确触发器）；仅 id 匹配才处理
	# （原实现「第一个 file_exists 就 break、循环外校验 id」会在前置目录有同 basename 但内容 id 不符的文件时，直接返
	# "" 而不 fallback 到后置目录的正确触发器——虽当前两 lab 目录 basename 不撞、不触发，但代码注释宣称的「撞名兜底」
	# 名不副实）。全目录无匹配 → push_error 返回 ""。
	var basename: String = _basename_of(enc_id)
	for dir_path in TRIGGER_DIRS:
		var candidate: String = dir_path + basename + ".json"
		if not FileAccess.file_exists(candidate):
			continue
		var trig := WorldEncounterTrigger.from_json_string(FileAccess.get_file_as_string(candidate))
		if trig == null:
			continue   # 该文件坏（loader 已 push_error）——继续试其它目录，也许别处有可用的同名触发器
		if trig.id != enc_id:
			continue   # basename 撞名：文件名对但内容 id 不符 → 不是本 enc，继续 fallback（既不返错误触发器、也不遮蔽正确的）
		# id 匹配 = 找到正确触发器。未装配（encounter_id 占位 null）是合法「无战斗」，非错误。
		if not trig.is_wired():
			return ""
		return String(trig.encounter_id)
	push_error("SkeletonWorldEncounter.resolve_trigger: 在 %s 均无匹配触发器（enc '%s'，basename '%s.json'）" % [", ".join(TRIGGER_DIRS), enc_id, basename])
	return ""


## 加载一份 combat 遭遇模板（EncounterSetup）。找不到文件 / 加载失败 / 文件内 id 与期望不符 → push_error null。
static func load_template(encounter_id: String) -> EncounterSetup:
	var path: String = ENCOUNTERS_DIR + _basename_of(encounter_id) + ".json"
	if not FileAccess.file_exists(path):
		push_error("SkeletonWorldEncounter.load_template: 找不到遭遇模板文件 %s（encounter '%s'）" % [path, encounter_id])
		return null
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(path))
	if setup == null:
		return null   # loader 已 push_error
	if setup.id != encounter_id:
		push_error("SkeletonWorldEncounter.load_template: 文件 %s 的 id '%s' ≠ 期望 '%s'（文件名须 = ID 末段）" % [path, setup.id, encounter_id])
		return null
	return setup


## 一份 `enc.*` 的**敌方名册** = 这场仗里敌方单位的 `character.id` 去重表（P2）。
## 未装配 / 触发器缺失 / 模板加载失败 → 空表（同 `build_setup` 的降级：调用方据此「这条路上没有可记账的人」）。
##
## ## 为什么它只返回 `character_id`，一个战斗字段都不带
##
## 它唯一的消费者是世界屏那一格**回顾式战绩**（「这一格路上会撞见的人，你放倒过几次」）——
## 而「放倒过几次」的权威是 `GameState.record.defeated`，那张表的键**就是** `character_id`
## （`SkeletonGameState._defeated_counts` 把 `outcome.casualties.enemy` 的 uid 经 `outcome.units`
## 翻成 `character_id` 落账）。**故本函数返回的是那张表的钥匙，不是敌人的任何属性** ——
## 它不看 `stats`、不看 `loadout_id`、不看 `statuses`，也就不可能变成「在场景树里估算这仗难不难打」。
## **这条自律是可机械检验的**：返回类型是 `PackedStringArray`，多一个字段都要改签名。
##
## **去重是必需的不是保险**：同一个 `character_id` 可以在同一份模板里上多个单位
## （`skirmish_1v3` 的三个打手是三个不同的 `character_id`，但 `escort_chain_grab` 与
## `escort_loot_split` 共用 `npc.qinghe.escort_looter_b`）—— 而调用方是拿这份名册去**求和** `defeated`，
## 名册里出现两次就把同一个人的战绩算两遍。**跨遭遇那一层的去重归调用方**（它才知道一格挂了几张表）。
##
## **顺序 = 模板 units 序 = 内容序**（确定性，可整串断言）。
static func enemy_roster(enc_id: String) -> PackedStringArray:
	var out: PackedStringArray = []
	var encounter_id: String = resolve_trigger(enc_id)
	if encounter_id.is_empty():
		return out
	var template := load_template(encounter_id)
	if template == null:
		return out
	for u in (template.to_dict()["units"] as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "enemy":
			continue
		var cid: String = String((unit.get("character", {}) as Dictionary).get("id", ""))
		if cid.is_empty() or out.has(cid):
			continue
		out.append(cid)
	return out


## 一份 `enc.*` 的**敌方单位身上挂着的 status id**（Q-4）。去重、保「模板 units 序 × 该单位 statuses 序」
## = 内容序 = 确定性、可整串断言。未装配 / 触发器缺失 / 模板加载失败 → 空表（同 `enemy_roster` 的降级）。
##
## ## 为什么这一跳走得通，而 R2 那一跳走不通（这两条链**不是同一件事**，别并称「够不着」）
##
## R2 卡住的是「敌人**打**什么属性」：`loadout_id → LoadoutDef → slots[].skill_id → SkillDef.element`，
## 而 `LoadoutDef` **不在** `check_lab_boundary` 的 skeleton→combat 白名单里（放开要改 `tools/`，裁决未回）。
## **本函数一次都不需要那一跳**：它读的是 `EncounterSetup.to_dict()["units"][i]["character"]["statuses"]`
## —— `EncounterSetup` 在白名单里、`data/encounters/` 是 combat CONTRACT §内容存放 登记的公共面，
## 而 `statuses` 说的正是「这个单位**抗/畏**什么」，是**防御侧**的静态内容标量。
## R2 §2.2 那张表早已把这条链逐条核过并标成「全在白名单里，走得通」，它当时缺的只是一个消费者。
##
## ## 为什么它只返 `status.*` id，一个战斗字段都不带（与 `enemy_roster` 同一条自律）
##
## 唯一的消费者是世界屏「强敌身上」那一行（`SkeletonMain._encounter_resist_rows` → `world_context`
## 的 `boss_exposure` 键）。id 拿到之后，「那条词条对哪个属性是几」去问 `SkeletonGameState.load_status_resists()`
## （**R2 已经建好的那条读法，本棒一个字都没抄**），「它叫什么」去问 `load_status_names()`。
## 本函数**不看** `stats`、**不看** `loadout_id`、**不解析** `duration`/`stacks` ——
## 后两者是「这条词条还剩几回合、叠了几层」，要配上运行时状态才有意义，属于禁入名单那一侧。
## **这条自律是可机械检验的**：返回类型是 `PackedStringArray`，多带一个字段都要改签名。
##
## **去重跨单位**（不是只在单位内）：同一条 status 原则上可以挂在两个敌人身上，屏上把同一句话说两遍是噪音；
## 而「谁挂着它」这一维本函数刻意不返回 —— 屏上那一行说的是「这一场的敌方身上有这些词条」，
## 不是「第几个人身上有」。
##
## ⚠️ **这道去重今天没有活样本，照实记**（Q-4 变异钉 M7：去掉它 → **全量 2250 条全绿**）。
## 逐份扫过全部 44 份遭遇模板：带敌方 statuses 的只有 5 份
## （`pareto_boss_{control,elemental,legend}` 各一条 `jingang_bufang` · `skirmish_boss_ragqi` 三条互不相同 ·
## `skirmish_thunder_ward` 一条），**没有任何一份把同一条挂在两个敌方单位上**。
## 故它是**防御性的**，不是被门守着的。**但门的形状是对的**：`test_world_encounter` 那条的期望值
## **刻意不去重**（`_dedup(_raw_enemy_status_ids(...))` 里 raw 那一侧原样保留重复），
## 内容侧哪天真出现这种写法，去掉这行去重会当场红 —— 缺的只是一个正样本，不是一道门。
static func enemy_status_ids(enc_id: String) -> PackedStringArray:
	var out: PackedStringArray = []
	var encounter_id: String = resolve_trigger(enc_id)
	if encounter_id.is_empty():
		return out
	var template := load_template(encounter_id)
	if template == null:
		return out
	for u in (template.to_dict()["units"] as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) != "enemy":
			continue
		for s in ((unit.get("character", {}) as Dictionary).get("statuses", []) as Array):
			var sid: String = String((s as Dictionary).get("status_id", ""))
			if sid.is_empty() or out.has(sid):
				continue
			out.append(sid)
	return out


## 一份 `enc.*` 里**每个单位每回合回多少内力**（`EncounterSetup.units[].qi_regen`），**按侧分开**。
## 返回 `{"player": PackedInt32Array, "enemy": PackedInt32Array}`（顺序 = 模板 units 序 = 内容序 =
## 确定性、可整串断言）。未装配 / 触发器缺失 / 模板加载失败 → 两侧都是空表（同 `enemy_roster` 的降级）。
##
## ## 为什么这一跳走得通（第三次走同一条链，判据与 `enemy_status_ids` 逐字相同）
##
## 读的是 `EncounterSetup.to_dict()["units"][i]["qi_regen"]` —— `EncounterSetup` 在 `check_lab_boundary`
## 白名单里、`data/encounters/` 是 combat CONTRACT §内容存放 登记的公共面，而 `qi_regen` 是那份 CONTRACT
## 白纸黑字的可选字段（「可选 int≥0 默认 0，`QiModel.regen` 的 `regen_per_turn` 来源」）。
## **它与 R2 卡住的那一跳不是一件事**：R2 要的是「敌人**打**什么属性」
## （`loadout_id → LoadoutDef → SkillDef.element`，`LoadoutDef` 不在白名单、裁决未回）；
## 本函数要的是「这一场**谁的内力回不回**」，是单位面板上的一个静态整数，**不经任何 loadout**。
##
## ## 它是「**去不去那一格**」这个决定的输入，不是「这一仗打不打得赢」的估算
##
## 唯一的消费者是世界屏邻接按钮上那一格（`SkeletonMain._tile_qi_supply` → `world_context` 的
## `qi_supply` 键）。**本函数只返整数，一个战斗字段都不带** —— 不看 `stats`、不看 `loadout_id`、
## 不看 `statuses`、不看拓扑，也就不可能变成「在场景树里估算这仗难不难打」。
## **这条自律是可机械检验的**：返回值的两个成员都是 `PackedInt32Array`，多带一个字段都要改签名。
## （同 `enemy_roster` 返 `PackedStringArray`、`enemy_status_ids` 返 `PackedStringArray` 的那条自律。）
##
## ## 为什么两侧都返，而不是只返「玩家会不会断供」
##
## 这一条是 U-3 那一棒实测出来的：**断供的两半是两个独立的自变量**，
## 玩家侧断供是**失效面**（吃内力的打法后段哑火），敌方侧断供是**定价**（会挨打的打法拿到补偿）——
## 它把这两半各做成一个变异（只改回玩家侧 / 只改回敌方侧），**红的断言组完全不同**。
## 只返一侧 = 把两个自变量绑成一个，而那正是本仓抓到过的第 2 类假门。
## ⚠️ **今天的内容里唯一那份「断供」是两侧同时断的**（`encounter.qinghe.escort_ironclad`，全仓 46 份
## 模板独此一份），故**光靠「断没断供」这个谓词，任何取错侧的变异都测不出来** ——
## 抓得住它的是**数值本身**（竹林道玩家 6 / 敌方 1、石佛崖 6 / 6、破庙 6 / 2..6），
## 门因此比的是逐侧的整数表，不是一个布尔。（`test_world_encounter` 那条对照门写着同一句话。）
static func unit_qi_regen(enc_id: String) -> Dictionary:
	var player: PackedInt32Array = []
	var enemy: PackedInt32Array = []
	var encounter_id: String = resolve_trigger(enc_id)
	if encounter_id.is_empty():
		return {"player": player, "enemy": enemy}
	var template := load_template(encounter_id)
	if template == null:
		return {"player": player, "enemy": enemy}
	for u in (template.to_dict()["units"] as Array):
		var unit: Dictionary = u
		# `qi_regen` 在 `EncounterSetup.from_dict` 里已归一化成 int（缺省 0），故这里不再兜默认值——
		# 兜了反而会把「模板 loader 哪天不再归一化」这件事悄悄咽掉。
		match String(unit.get("side", "")):
			"player": player.append(int(unit["qi_regen"]))
			"enemy": enemy.append(int(unit["qi_regen"]))
	return {"player": player, "enemy": enemy}


## 出行触发的 `enc.*` + 玩家 GameState 状态 → 一份可打的 `EncounterSetup`（玩家侧注入真实状态 + 装备投影）。
## enc 未装配（encounter_id 占位）/ 触发器缺失 / 模板加载失败 / 装配失败 → 返回 null（调用方据此「不打，回世界屏」）。
##
## `inventory`/`items` 是 **L9b 新增的可选参数**（默认 `{}` = 不注入装备，行为与 L9b 之前逐位一致）——
## 保住既有调用点不破（`shot_runner.gd` 的截图路径、单测里只关心玩家 stats 注入的用例）。
## 正常游戏由 `SkeletonMain._enter_world_battle` 传 `_state.inventory` + `_item_defs`。
static func build_setup(enc_id: String, player: Dictionary, inventory: Dictionary = {}, items: Dictionary = {}) -> EncounterSetup:
	var encounter_id: String = resolve_trigger(enc_id)
	if encounter_id.is_empty():
		return null
	var template := load_template(encounter_id)
	if template == null:
		return null
	return assemble(player, template, inventory, items)


## **纯装配**（可单测，无文件系统依赖）：用 GameState 玩家状态覆盖模板里**玩家侧**单位的 `character.stats`
## 与 `loadout_id`，再把已装备物品投影进那份 `character`，其余（名字/站位 zone/cell/roles/qi_regen/敌方单位/
## 拓扑/目标）保留模板值。
## player = GameState 的 `player` 字段：`{stats: 七维整数 dict, loadout_id: 非空串}`。
## `inventory` = GameState 的 `inventory` 子树（`LtInventory` 形状）、`items` = `{item.*: LtItemDef}` 目录，
## **两者可选**：`inventory` 为空 dict = 调用方没注入装备信息 → 跳过投影（`{}` 本身也过不了
## `LtInventory.is_valid`，故不歧义）。玩家形状不对 / 模板无玩家侧单位 / **装备投影 fail-loud** /
## 覆盖后 EncounterSetup.from_dict 再校验失败 → push_error 返回 null（fail-loud）。
static func assemble(player: Dictionary, template: EncounterSetup, inventory: Dictionary = {}, items: Dictionary = {}) -> EncounterSetup:
	if typeof(player.get("stats")) != TYPE_DICTIONARY or String(player.get("loadout_id", "")).is_empty():
		push_error("SkeletonWorldEncounter.assemble: player 形状不对（须 {stats: dict, loadout_id: 非空串}）")
		return null
	var td: Dictionary = template.to_dict()
	var found_player: bool = false
	for u in (td["units"] as Array):
		var unit: Dictionary = u
		if String(unit["side"]) == "player":
			found_player = true
			# GameState 玩家状态注入：覆盖模板玩家占位的 stats（当前 hp/属性）与装配的 loadout。
			(unit["character"] as Dictionary)["stats"] = (player["stats"] as Dictionary).duplicate()
			unit["loadout_id"] = String(player["loadout_id"])
			# 装备投影（L9b）：**必须在 stats 覆盖之后**——augment 是在「玩家当下 stats」上叠加装备增量，
			# 若先 augment 再覆盖 stats 会把装备加成整个冲掉。返回的是新 dict（augment 不 mutate 入参），
			# 故直接替换整个 character（stats 与 statuses 都要接住——只接 stats 会漏掉 grant_status 通道）。
			var augmented: Variant = _augment(unit["character"] as Dictionary, inventory, items)
			if augmented == null:
				return null   # _augment 已 push_error
			unit["character"] = augmented
	if not found_player:
		push_error("SkeletonWorldEncounter.assemble: 遭遇模板 '%s' 无玩家侧单位，无法注入玩家状态" % [template.id])
		return null
	# EncounterSetup.from_dict 重新归一化 + fail-loud 校验（覆盖后的 stats 经 CharacterState/Stats 深校验；
	# **装备负项已由 augment 夹到 0**，见 LtBuildAssembler.STAT_FLOOR——否则负属性会被 Stats.from_dict 打回）。
	return EncounterSetup.from_dict(td)


## 把已装备物品展开进一份玩家 CharacterState dict（L9b）。返回增强后的**新** dict / 原 dict（无装备信息）/
## null（fail-loud）。
##
## **空 `inventory` = 调用方没注入装备信息 → 原样返回**（不是「空背包」——空背包是
## `LtInventory.new_empty()`，含 owned/equipped/learned_skills 三键且五槽预播空串，`augment` 对它返回深拷贝
## 原样）。这条默认路径保住 L9b 之前的三个调用点（`shot_runner` 截图、旧单测）逐位不变。
##
## **`augment` 返 null 时整场装配放弃**（fail-loud 不降级）：那意味着 inventory 形状坏了、或 equipped 引用了
## 目录里没有的 item —— 静默跳过装备会让玩家「装了但没生效」而毫无提示，比不打这场更坏。调用方
## （`_enter_world_battle`）收到 null 会回世界屏，与「遭遇未装配」同一条已有降级路径。
static func _augment(character: Dictionary, inventory: Dictionary, items: Dictionary) -> Variant:
	if inventory.is_empty():
		return character
	var out: Variant = LtBuildAssembler.augment(character, inventory, items)
	if out == null:
		push_error("SkeletonWorldEncounter.assemble: 装备投影失败（LtBuildAssembler.augment 返 null，见上方 push_error）—— 放弃装配")
		return null
	return out


## 内容 ID 末段（`encounter.qinghe.bamboo_ambush` → `bamboo_ambush`）——文件名定位约定，见类注释。
static func _basename_of(content_id: String) -> String:
	var n: int = content_id.get_slice_count(".")
	return content_id.get_slice(".", n - 1) if n > 0 else content_id
