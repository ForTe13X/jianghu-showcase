class_name LtLootSystem
extends RefCounted
## 掉落掷骰（loot_lab L5，支柱三**首个 RNG 消费点**）。纯静态 `roll(table, rng) -> LootReport|null`：从一张
## LtLootTableDef 掉表按 `roll_count` 次加权抽取 + 拼 `guaranteed` 保底，产 LootReport
## `{items:[item.*...], from_table:loot.*}`，**不 mutate、不依赖 Node/场景树**（ADR-0002 #2 / CLAUDE.md #3）。
## 设计权威 = loot_lab/CONTRACT.md「LtLootSystem（掷骰）」条目。
##
## 定位：掉落三途取「随机」途——loot_lab **唯一 RNG 消费点**（L4 LtLootLedger 结算 / L6 LtBuildAssembler 桥 /
## loader 全零 RNG）。产物 LootReport 交 L4 `LtLootLedger.grant → Array[WorldDelta] → Reducer.apply` 抬
## inventory.owned 计数（唯一改状态处，ADR-0002 #1）。
##
## **随机纪律（硬约束 #2）**：只走 core `loot` 命名流（`RngService.STREAM_NAMES[4]`，首日预留、per-stream
## 隔离）——`rng.stream("loot")`，禁全局 randi/randf/shuffle。掉落掷骰不扰动
## world/tile/encounter/battle/loot/agent_variation/crime 既有流游标。**只 import 同 lab LtLootTableDef +
## core RngService，不引任何 combat/其他 lab class**（CLAUDE 硬纪律）。
##
## **pick_weighted 适配（关键，对抗验证 2a）**：`RngStream.pick_weighted` 要 `[{value, weight}]`，而
## `LtLootTableDef.entries` 是 `[{item_id, weight}]`——roll 内构 `{"value": e.item_id, "weight": e.weight}` 适配
## 数组传入（键名 item_id ≠ value，**不能原样传**）；抽到的 value 即 item_id。
##
## **中性守卫（cursor 纪律，同 crime `ClLawSim.roll_pursuit` + memory「degenerate 抽取不消费 state」）**：
## `roll_count <= 0`（只发保底）**或** `entries 空`（无候选池）→ 在**触碰 rng 之前**短路返回（不调
## `rng.stream("loot")`，`loot` 流根本不实例化 → snapshot_cursors 里无 "loot" 键 → 游标零漂移）。此时
## items = `guaranteed` 副本（可空）。**杜绝对空池/退化池调 pick_weighted**（空 items 会 push_error+null）。
## **不把守卫改成「先掷骰再判」**。
##
## **单项池不消费 rng（golden 前提，务必记载）**：`RngStream.pick_weighted` 对**单项 entries** 早返回、不消费
## rng（`rng_stream.gd:44`——单项结果恒定，直接返回不 roll）。故 roll_count>0 且**单项**掉表：`loot` 流被实例化
## 但游标零漂移。**推论（同 combat 铁则③ / memory「degenerate 抽取不消费 state」）**：掉表 entries 基数从 1→2
## （或任何基数变更）会静默移位整条 `loot` 流游标 → L8 harness golden 全崩。**掉表基数变更即需重录 golden。**
##
## **三值返回**（同 crime CONTRACT）：`null` = fail-loud（table/rng 为 null / entry 坏形状）+ push_error；
## `{items:[], from_table}` 或 `{items:guaranteed, from_table}` = 合法退化；非空 items = 正常掉落。
## **拼接序（确定且文档化）**：items = 先 `roll_count` 次抽取结果，**后**拼 `guaranteed` 全体（roll 在前、
## guaranteed 在后）。下游 grant 聚合看计数不看序，但 golden 看序，故此序钉死。
##
## **确定性**：同 table + 同 seed rng → 同 LootReport（固定字段读、抽取走确定性 PCG32、无 dict 遍历）。

## core `loot` 命名流名（RngService.STREAM_NAMES[4]）。掷骰唯一消费流。
const STREAM_NAME: String = "loot"


## 掷一张掉表 → LootReport `{items, from_table}` 或 null（fail-loud）。**不 mutate 入参 table。**
static func roll(table: LtLootTableDef, rng: RngService) -> Variant:
	# --- fail-loud：table / rng 为 null（typed 参数仅 null 可为非法值）——在触 rng 前判 ---
	if table == null:
		push_error("LtLootSystem.roll: table 不得为 null（须传 LtLootTableDef）")
		return null
	if rng == null:
		push_error("LtLootSystem.roll: rng 不得为 null（须传 RngService）")
		return null

	# --- 中性守卫（cursor 纪律）：roll_count<=0（只发保底）或 entries 空（无候选池）→ 触碰 rng 之前短路。
	#     不实例化 loot 流、游标零漂移；items = guaranteed 副本（可空）。杜绝对空/退化池 pick_weighted。---
	if table.roll_count <= 0 or table.entries.is_empty():
		return {"items": table.guaranteed.duplicate(), "from_table": table.id}

	# --- pick_weighted 适配：entries {item_id, weight} → pick_weighted 要的 {value, weight}（键名不符须转）。
	#     逐 entry 防御校验（坏形状 fail-loud，且在触碰 rng 之前——杜绝坏池意外消费或崩）。正常经 loader 加载的
	#     table 此校验必过；hand-built 坏 table 在此大声失败而非崩。---
	var pool: Array = []
	for e in table.entries:
		if typeof(e) != TYPE_DICTIONARY or not (e as Dictionary).has("item_id") or not (e as Dictionary).has("weight"):
			push_error("LtLootSystem.roll: entry 坏形状（须 {item_id, weight}），得到 %s" % [e])
			return null
		var iid: Variant = (e as Dictionary)["item_id"]
		var w: Variant = (e as Dictionary)["weight"]
		if typeof(iid) != TYPE_STRING or (iid as String).is_empty():
			push_error("LtLootSystem.roll: entry 'item_id' 须非空字符串，得到 %s" % [iid])
			return null
		if typeof(w) != TYPE_INT or (w as int) <= 0:
			push_error("LtLootSystem.roll: entry 'weight' 须正整数（>0），得到 %s" % [w])
			return null
		pool.append({"value": iid, "weight": w})

	# --- 唯一 RNG 消费点：走 loot 命名流，重复 roll_count 次 pick_weighted 抽 item_id。
	#     （单项 pool：pick_weighted 早返回不推进游标；≥2 项：每次消耗一次 next_int。）---
	var stream: RngStream = rng.stream(STREAM_NAME)
	if stream == null:
		push_error("LtLootSystem.roll: 无法取 '%s' 命名流（不应发生，白名单内）" % STREAM_NAME)
		return null

	var items: Array = []
	for _i in table.roll_count:
		var picked: Variant = stream.pick_weighted(pool)
		if picked == null:
			# pool 已预校验非空且 weight>0 → pick_weighted 不返回 null；防御性 fail-loud（勿静默吞坏抽取）。
			push_error("LtLootSystem.roll: pick_weighted 返回 null（不应发生，pool 已校验）")
			return null
		items.append(picked)

	# --- 拼 guaranteed（roll 在前、guaranteed 在后；确定且文档化的拼接序）---
	for g in table.guaranteed:
		items.append(g)

	return {"items": items, "from_table": table.id}
