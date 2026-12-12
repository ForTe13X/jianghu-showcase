class_name ClLawSim
extends RefCounted
## 执法日 tick——确定性衰减部分（crime_law_lab CL4）。`day_tick(state, rng) -> Array[WorldDelta]`：读
## canonical GameState 树，产出「过一天，玩家通缉热度自然消退」的 delta 序列，**不 mutate、不依赖 Node/
## 场景树**（ADR-0002 #1 #2 / CLAUDE.md #1 #3）。施加交给调用方经 core `Reducer.apply`——同 WorldTick.day_tick
## 的「求值层不落账、结算层落账」纪律。签名对齐 `WorldTick.day_tick(state, rng)`（§10.2 SimContext 通用签名）。
## 设计权威 = CONTRACT「LawSim（执法日 tick）」条目（首版 1+2）。
##
## 定位：world_tile_lab §10 tick 顺序里**递延的 LawSim 层**（WorldTick 已做 law_heat **基线衰减**，本 sim
## 补**罪行侧** `wanted.*` 衰减，二者不重复）——分工落地：
##   · `law_heat` 衰减 = **WorldTick** 的活（区域热度，本 sim 不碰、不复制其逻辑）。
##   · `wanted.*`（wanted_points/wanted_tier/bounty）衰减 = **本 LawSim** 的活（玩家罪行维度）。
## 是 CL3 CrimeLedger（抬 points 的写入者）的**衰减推进者**：CrimeLedger 每次犯案抬 points 并写 last_crime_day，
## 本 sim 据 last_crime_day 计时、宽限期后每天固定回落 points（floor 0）并同批重算 tier/bounty。
##
## **首版内容（1+2，确定性，零 RNG）**：
##   1) `wanted_points` 衰减：`current_day - wanted.last_crime_day >= WANTED_DECAY_GRACE_DAYS`（达宽限期）后，
##      每天固定衰减 `WANTED_DECAY_PER_DAY`，`op:"set"` 预算 **floor 0**。未达宽限期 / 现值已 0 → **不产 delta**
##      （避空转，同 WorldTick law_heat 现值 0 跳过的纪律）。
##   2) **重算 `wanted_tier`/`bounty`**（读衰减后 points）：只在 points 真变（有衰减）时同批产 tier/bounty delta
##      （同 CrimeLedger「每次改 points 后在同一批 delta 内 op:set 重写 tier/bounty」的写入者纪律，不留悬空派生）。
##      衰减**降档**时 bounty 也正确降：`accumulated = accumulated_from(旧 tier, 旧 bounty)` 保留具体罪案累加，
##      `bounty' = bounty_for(new_tier, accumulated)` 让常备赏 base 随档降、accumulated 保留（同 CL3 加性混合
##      落账，仅本处不加 bounty_delta——衰减只降 points，不新增罪案累加）。
##   3) **追捕压力（CL4b，本文件 `roll_pursuit`——独立 endpoint，不在 day_tick 内）**：判定「今天六扇门是否
##      上门追捕玩家」，读所在 tile `law_heat` + `wanted_tier` 算 chance、超 0 则掷 `crime` 流骰产六扇门追捕
##      `enc.*` 触发意向（seam 信号，非 delta）。**day_tick 与 roll_pursuit 是两个并列 endpoint**——见 roll_pursuit。
##
## **rng 参数**：`day_tick` 签名带 `rng`（对齐 WorldTick + 历史留位），但**本 day_tick 不消费它**（衰减是确定性
## 整数算术，零 RNG）。**首个 RNG 消费点 = `roll_pursuit`（CL4b）**，走 `crime` 命名流（决策 #1，2026-07-25
## 定案）。day_tick 不 import、不调用任何随机（CLAUDE.md #2）。
##
## **fail-loud（装配期，同 WorldTick；codex cycle#3 边界输入校验加固）**：
##   · `state.current_day` 缺失/非整数 → null。
##   · `state.wanted` 存在但非 Dictionary / **坏形状**（ClWantedState.is_valid 不过——Finding 2）→ null；
##     `wanted` **缺失** = 「无通缉」合法退化（返回空 delta 数组，同 WorldTick world 缺失按空世界处理）——
##     区分「无」（合法退化）与「坏」（边界 fail-loud）。
##   · **`last_crime_day > current_day` → null**（Finding 4：未来锚点会让 `current_day − last_crime_day` 恒负
##     → 宽限期永不达 → 衰减被无限冻结；这是 corrupt/因果异常，须 fail-loud 而非静默冻结。减法前先做顺序
##     判断，保证差非负、无极端整数减法）。
## **确定性**：同 state + 同 day → 同 delta 序列（固定字段读、无 dict 遍历、零 RNG）。**只产 delta 不 mutate**。

const SOURCE_SYSTEM: String = "law_sim"

## 衰减宽限期（天）：最近犯案后须无新罪满此天数，通缉热度才开始消退。**首拍常量 provisional**（旬尺度，同
## WorldTick.LAW_HEAT_DECAY_PER_DAY 首拍 + WT6b 调参先例）。取 10（一旬）：一桩罪的官府注意力至少持续一旬
## 才转淡。last_crime_day 每次犯案由 CrimeLedger 重置（CL3 step 6）——惯犯不断重置计时钟，永不冷却。正式
## 平衡归 CL6 --crimesim 实测调参。
const WANTED_DECAY_GRACE_DAYS: int = 10

## 达宽限期后每天固定衰减的 wanted_points。**首拍常量 provisional**（同上）。取 5（整除 CL2 各档阈值
## 30/100/300/800 → 6/20/60/160 天，严重度↔持续时长线性挂钩，同 WT6b「严重程度与持续时长挂钩」调性）：
## 单次盗窃(10 clean)宽限后 2 天清、斗殴(30 suspect)6 天、杀人(100 wanted)20 天(约 2 旬)、恶名(300)60 天
## (约 6 旬)——即便最重单案，蛰伏两月内清零。正式平衡归 CL6 --crimesim 实测调参。
const WANTED_DECAY_PER_DAY: int = 5

## 万分比上界（同 law_heat/WorldTileState.BASIS_POINTS_MAX 量纲）。本 lab 局部常量，避免为一个字面量 import world_tile_lab。
const BASIS_POINTS_MAX: int = 10000

## 各档追捕 seam 目标 enc.*（tier → 触发的世界遭遇触发器 ID）。**追捕烈度随 wanted 档升级**（用户 2026-07-25
## 定案「按 wanted 分档」）：wanted → 三人小队 `six_doors_pursuit`；notorious/kill_on_sight → 带增援的天罗地网
## `six_doors_pursuit_dragnet`。触发器 data 见 crime_law_lab/data/encounter_triggers/（CL5），指向的
## encounter.* 战斗模板归 combat_lab（CL5a 已交付）。**clean/suspect 不入表**（base 0 永不追捕，chance≤0 gate
## 前返回、根本不查此表）。键集合须覆盖所有 TIER_PURSUIT_BASE>0 的档（drift 锁 test_law_sim_pursuit 守，
## 且 roll_pursuit 内 .get 兜底 fail-loud）。多区域泛化（按 tile region 派生 enc 命名空间）递延。
const TIER_PURSUIT_ENC: Dictionary = {
	"wanted": "enc.qinghe.six_doors_pursuit",
	"notorious": "enc.qinghe.six_doors_pursuit_dragnet",
	"kill_on_sight": "enc.qinghe.six_doors_pursuit_dragnet",
}

## 各档「基础追捕烈度」（万分比；乘 law_heat/10000 得当日实际追捕概率）。首拍 provisional（同 WANTED_DECAY_* + WT6b 调参先例）。
## clean/suspect = 0（不被追捕，天然 gate）；wanted+ 递增。满 law_heat(10000) 时 wanted=30%/notorious=60%/kill_on_sight=100%/天。
const TIER_PURSUIT_BASE: Dictionary = {
	"clean": 0, "suspect": 0, "wanted": 3000, "notorious": 6000, "kill_on_sight": 10000,
}

## 追捕战斗结算回写常量（CL 追捕后果，`resolve_pursuit` 消费）。**首拍 provisional**（同 TIER_PURSUIT_BASE /
## WANTED_DECAY_* 首拍 + WT6b 调参先例，正式平衡归后续 --crimesim/实测调参 session）。逃脱=甩掉这次追兵、
## 通缉压力小幅缓解但仍是通缉犯；被擒=服刑/处理，通缉大幅清偿，**但要付真代价**。全 floor 0，只减不加。
##
## **P1 反向激励修复（2026-07-25，EXEC_PLAN P1）**：修复前 lose 给 wanted −100 / law_heat −3000，escape 只给
## −10 / −2000——被擒在**两条轴上都严格更优**、且被擒无任何附加代价（无服刑天数、无物品/金钱损失、hp 不持久化）
## → 玩家最优策略是**故意被抓来清空通缉**，支柱二（犯罪-追捕）玩起来是反的。修复取「保留服刑清偿（wanted 大减
## 仍是被擒的好处）+ 让被擒在另两条轴上严格更差」，使二者成真取舍而非支配关系：
##   ① `PURSUIT_CAPTURE_HEAT_RELIEF` 3000 → **1000（严格 < ESCAPE 的 2000）**：你正是在**此地**落网的，官府在
##      这儿成功执法 → 此地转为重点巡查区，热度只作结案性小幅回落；逃脱是追兵扑空、线索断、布控收队 → 回落更多。
##      （law_heat 直接进 roll_pursuit 的 chance 公式，故这一轴是「未来还被不被追」的真实压力。）
##   ② **被擒重置衰减计时锚点**：`wanted.last_crime_day := max(旧, current_day)`（见 resolve_pursuit「第三轴代价」）
##      ——官府刚跟你打过照面 → `day_tick` 的 `WANTED_DECAY_GRACE_DAYS` 从今天重新计时，剩余通缉分至少一旬不消退。
##      逃脱**不**重置（官府跟丢了）。这是**附加代价**（有真实消费者 = day_tick 的衰减 gate），非「少给点好处」。
## 修复后偏序：被擒只在 `wanted_points` **一轴**更优，在 `law_heat` + 衰减锚点**两轴**更差 → 无支配关系
## （测里的偏序锁 `test_lose_is_not_weakly_better_than_escape` 守之，含 law_heat 已 0 的打平场景）。
## **四个常量与「减多少」全部仍是 provisional**——本次只修**方向/偏序**，绝对量待 CL6 `--crimesim` 实测调参
## （未跑实测，勿当定案）。
const PURSUIT_ESCAPE_HEAT_RELIEF: int = 2000    # 万分比：逃脱甩掉追兵、线索断、当地布控收队 → 热度部分消退
const PURSUIT_ESCAPE_WANTED_RELIEF: int = 10    # 逃脱后通缉压力小幅缓解（仍是通缉犯，只是躲过这次）
const PURSUIT_CAPTURE_WANTED_CLEAR: int = 100   # 被擒服刑/处理，通缉大幅清偿（被擒**唯一**优于逃脱的轴）
const PURSUIT_CAPTURE_HEAT_RELIEF: int = 1000   # 万分比：被擒于此地 → 只小幅结案性回落（严格 < ESCAPE 的 2000）


## 执法日 tick 的确定性衰减部分，返回 delta 序列（Array[WorldDelta]）或 null（fail-loud）。**不 mutate 入参
## state**。空数组合法（无通缉 / 未达宽限期 / 现值已 0——均无衰减可做，避空转）。
static func day_tick(state: Dictionary, rng: RngService) -> Variant:
	# --- current_day（fail-loud：缺失或非整数）---
	var raw_day: Variant = state.get("current_day", null)
	if typeof(raw_day) != TYPE_INT:
		push_error("ClLawSim.day_tick: state.current_day 必须是整数，得到 %s" % [raw_day])
		return null
	var current_day: int = raw_day

	# --- wanted 子树：缺失 = 无通缉合法退化（空 delta）；存在但非 Dictionary = fail-loud ---
	if not state.has("wanted"):
		return []
	var wanted_v: Variant = state["wanted"]
	if typeof(wanted_v) != TYPE_DICTIONARY:
		push_error("ClLawSim.day_tick: state.wanted 必须是 Dictionary，得到 %s" % [wanted_v])
		return null
	# Finding 2：读 wanted 前先过 ClWantedState.is_valid（strict shape gate）——wanted 存在但坏形状（缺字段/
	# 错类型/负值/非法 tier/非法 heat map/非法 crimes）在系统边界 fail-loud，而非静默补默认。
	if not ClWantedState.is_valid(wanted_v):
		push_error("ClLawSim.day_tick: state.wanted 形状非法（见 ClWantedState.is_valid：缺字段/非整数/负值/非法 tier/非法 heat map/非法 crimes）")
		return null
	var wanted: Dictionary = wanted_v

	# --- 读旧值（is_valid 已保证字段齐全且类型正确；缺省默认为防御性冗余）---
	var old_points: int = int(wanted.get("wanted_points", 0))
	var last_crime_day: int = int(wanted.get("last_crime_day", 0))

	# --- Finding 4：last_crime_day > current_day → fail-loud（未来锚点，避免衰减被无限冻结）。此顺序判断
	#     须在下面减法之前，保证 current_day − last_crime_day 非负、无极端整数减法。---
	if last_crime_day > current_day:
		push_error("ClLawSim.day_tick: last_crime_day(%d) > current_day(%d) —— 未来锚点，拒（避免衰减被无限冻结）" % [last_crime_day, current_day])
		return null

	# --- 空转规避：现值已 0（无值可衰）或未达宽限期 → 不产 delta（同 WorldTick law_heat 现值 0 跳过）---
	if old_points <= 0:
		return []
	if current_day - last_crime_day < WANTED_DECAY_GRACE_DAYS:
		return []

	# --- 衰减终值（op:set 预算 floor 0；全整数确定性算术）---
	var new_points: int = max(0, old_points - WANTED_DECAY_PER_DAY)
	if new_points == old_points:
		return []  # 防御：衰减量非正时无变化（当前常量 > 0，不应触发），避空转

	# --- 重算 tier/bounty（读衰减后 points；降档时 accumulated 保留、base 随档降，同 CL3 落账，不加 bounty_delta）---
	var old_tier: String = String(wanted.get("wanted_tier", "clean"))
	var old_bounty: int = int(wanted.get("bounty", 0))
	var new_tier: String = ClWantedState.tier_of(new_points)
	var accumulated: int = ClWantedState.accumulated_from(old_tier, old_bounty)
	var new_bounty: int = ClWantedState.bounty_for(new_tier, accumulated)

	# --- delta（points 真变时同批重写 tier/bounty；含点 ID 经 join_segments，此处均普通段无点）---
	var deltas: Array = []
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "wanted_points"]), "set", new_points, "wanted_points_decay"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "wanted_tier"]), "set", new_tier, "tier_recalc"))
	deltas.append(_delta(WorldDelta.join_segments(["wanted", "bounty"]), "set", new_bounty, "bounty_recalc"))

	# join_segments 失败会返回 ""（非法 key）；WorldDelta.from_dict 会因空 target_path 返回 null。整批校验。
	for d in deltas:
		if d == null:
			push_error("ClLawSim.day_tick: delta 构造失败（target_path 非法？）——放弃整批")
			return null
	return deltas


## 追捕压力掷骰（crime_law_lab CL4b）——CONTRACT「LawSim step 3 追捕压力」的落地：一个消费 `crime` 命名流的
## 掷骰 endpoint，判定「今天六扇门是否上门追捕玩家」。**与 day_tick（确定性衰减，零 RNG）并列的独立 endpoint**
## （不塞进 day_tick）：day_tick 返回状态 delta（Array[WorldDelta]）；追捕意向**不是**状态 delta，而是一个
## 「触发 enc.* 遭遇」的 seam 信号（后续 skeleton 经 SkeletonWorldEncounter.build_setup(enc_id, player) 路由到
## 战斗），对齐既有先例 TravelResolver.travel 的 `events`（出行遭遇掷骰产瞬态 dict、非 delta）。
##
## **三值返回**（对齐 day_tick 的 []/null/[deltas] 三值风格）：
##   · null = fail-loud（corrupt state），并 push_error。
##   · {}（空 Dictionary）= 「无追捕」合法结果（gate 未过 / 掷骰未中 / 合法退化）。
##   · 非空 Dictionary = 追捕意向（触发了）——{tile_id, wanted_tier, law_heat, chance, roll, enc_id}。
##
## **读的字段**：`state.player_tile`（顶层 String）· `state.world.tiles.<player_tile>.law_heat`（int 万分比，键
## 即完整 tile id）· `state.wanted.wanted_tier`（ClWantedState 已校验 ∈ TIERS）。
##
## **合法退化（返回 {}，无 error、无流消费）**：`state.wanted` 缺失（无通缉）/ `state.player_tile` 缺失（无位置）。
## **fail-loud（null + push_error）**：wanted present 但非 Dictionary 或 is_valid 不过 / player_tile present 但非
## 非空 String / player_tile 合法但 world·world.tiles 结构非法或 player_tile 不在 world.tiles 或 tile 条目非
## Dictionary / 该 tile law_heat present 时越界或非 int（缺键才默认 0，对齐 CrimeLedger Finding 2）。
##
## **cursor 纪律（关键——硬约束 #2 + combat crit-roll「中性默认不消费流」先例）**：`chance <= 0` 时在**触碰
## rng 之前**返回 {}——保证 clean/suspect 玩家、或 law_heat=0 的 tile **根本不实例化 `crime` 流**
## （`rng.stream("crime")` 都不调用）→ 游标不漂移。这是确定性的命脉：清白玩家跑任意多天，crime 流游标恒为初始
## （snapshot_cursors() 里根本没有 "crime" 键）。**只读 state，不 mutate。**
static func roll_pursuit(state: Dictionary, rng: RngService) -> Variant:
	# --- wanted 子树：缺失 = 无通缉合法退化（{}，无 error、无流消费）；present 但非 Dictionary/坏形状 = fail-loud ---
	if not state.has("wanted"):
		return {}
	var wanted_v: Variant = state["wanted"]
	if typeof(wanted_v) != TYPE_DICTIONARY:
		push_error("ClLawSim.roll_pursuit: state.wanted 必须是 Dictionary，得到 %s" % [wanted_v])
		return null
	# 读 wanted 前先过 ClWantedState.is_valid（strict shape gate，同 day_tick/commit）——坏形状在系统边界 fail-loud。
	if not ClWantedState.is_valid(wanted_v):
		push_error("ClLawSim.roll_pursuit: state.wanted 形状非法（见 ClWantedState.is_valid：缺字段/非整数/负值/非法 tier/非法 heat map/非法 crimes）")
		return null
	var wanted: Dictionary = wanted_v

	# --- player_tile：缺失 = 无位置合法退化（{}）；present 但非「非空 String」= fail-loud ---
	if not state.has("player_tile"):
		return {}
	var tile_v: Variant = state["player_tile"]
	if typeof(tile_v) != TYPE_STRING or (tile_v as String).is_empty():
		push_error("ClLawSim.roll_pursuit: state.player_tile 必须是非空字符串，得到 %s" % [tile_v])
		return null
	var player_tile: String = tile_v

	# --- 所在 tile law_heat（fail-loud：world/tiles 结构非法 / player_tile 不存在 / tile 非 dict / law_heat 越界或非 int）---
	var law_heat_v: Variant = _read_tile_law_heat(state, player_tile, "ClLawSim.roll_pursuit")
	if law_heat_v == null:
		return null  # _read_tile_law_heat 已 push_error 具体原因
	var law_heat: int = law_heat_v

	# --- chance 公式（全整数；两输入都参与；结果 ∈ [0, base] ⊆ [0,10000]）---
	var tier: String = String(wanted.get("wanted_tier", "clean"))
	var base: int = int(TIER_PURSUIT_BASE.get(tier, 0))   # is_valid 已保证 tier ∈ TIERS，.get(tier, 0) 防御
	var chance: int = base * law_heat / BASIS_POINTS_MAX   # 整数除

	# --- 掷骰 gate（cursor 纪律）：chance <= 0 → 在触碰 rng 之前返回 {}（不实例化 crime 流，游标不漂移）---
	if chance <= 0:
		return {}

	# --- enc_id 按 tier 映射（追捕烈度随档升级：wanted→小队 / notorious+kill_on_sight→天罗地网）。tier 有
	#     base>0（chance>0 前提）却无 TIER_PURSUIT_ENC 映射 = drift → fail-loud。**在消费 crime 流之前解析校验**
	#     （codex CL5+CL7 评审 finding 2）：放到 next_int 之前，使 drift 无论骰中与否都立即暴露（原实现只在骰中后
	#     才查，骰未中时配置漂移被当「无追捕」静默吞、且已白白消费一次 crime 骰）——drift 锁在测时守其对偶。---
	var enc_id: String = String(TIER_PURSUIT_ENC.get(tier, ""))
	if enc_id.is_empty():
		push_error("ClLawSim.roll_pursuit: tier '%s' base>0 却无 TIER_PURSUIT_ENC 映射（drift！）" % tier)
		return null

	# 掷骰：crime 流 [1,10000] 闭区间（对齐 TravelResolver world_stream.next_int(1, BASIS_POINTS_MAX) 惯例）。
	# **正常配置下 enc_id 校验已过**（valid 路径逐位不变：仍在此点消费一次 crime 流），仅 drift 时提前 fail-loud 不掷。
	var roll: int = rng.stream("crime").next_int(1, BASIS_POINTS_MAX)
	if roll > chance:
		return {}   # 掷骰未中——无追捕（但 crime 流**已消费**：真掷了一次骰，游标前进）

	# --- 触发：返回追捕意向 dict（字段丰富便于测试断言 + 未来 --crimesim md 报告，同 TravelResolver event 透明度惯例）---
	return {
		"tile_id": player_tile,
		"wanted_tier": tier,
		"law_heat": law_heat,
		"chance": chance,
		"roll": roll,
		"enc_id": enc_id,
	}


## 追捕战斗结算回写（crime_law_lab；六扇门追捕打完后按胜负回写玩家 wanted + 所在 tile law_heat，让追捕有
## 后果）。**与 day_tick / commit 同纪律：只产 WorldDelta 不 mutate、零 RNG、不碰场景树**——调用方（skeleton
## Main 追捕战斗上前 resolve 拿 result）经 `Reducer.apply` 施加。**不 resolve 战斗**（那是 combat 的活，本函数
## 只吃已算好的 BattleReport.result 字符串）。
##
## **result 取值 = BattleReport.result**（combat battle_sim.gd:74-77）：`win`/`lose`/`escape`/`timeout`。回写映射：
##   · `escape`/`win`（逃脱 / 打退追兵 = 甩掉了）：`law_heat -= PURSUIT_ESCAPE_HEAT_RELIEF`（floor 0）+
##     `wanted_points -= PURSUIT_ESCAPE_WANTED_RELIEF`（floor 0）。**不动衰减计时锚点**（官府跟丢了）。
##   · `lose`（被擒）：`wanted_points -= PURSUIT_CAPTURE_WANTED_CLEAR`（floor 0，服刑/处理清偿）+
##     `law_heat -= PURSUIT_CAPTURE_HEAT_RELIEF`（floor 0，**严格小于**逃脱的缓解量）+ **第三轴代价：
##     `wanted.last_crime_day := max(旧, current_day)`**（衰减宽限期重新计时，见常量段 P1 修复 ②）。
##   · `timeout` 或其它（无明确结局）：**返回 `[]`**（不回写；早返，不读 state）。
## wanted_points 真变时同批重算 tier/bounty（照 day_tick 降档重算：accumulated 保留、base 随档降）；law_heat 真
## 变才产 law_heat delta。算出的新值与旧值全等（无变化，如已 floor 0）→ 该字段不产 delta；全无变化 → `[]`。
##
## **第三轴代价（P1）的边界纪律**：只 `lose` 触发；锚点取 `max(旧 last_crime_day, current_day)`（同 CrimeLedger
## step 6 的 Finding 4 纪律：只前推不回拨，故 corrupt 的「未来锚点」旧值不被本函数拉回、也不新增因果异常）；
## 锚点**真变**才产 delta（`max` 等于旧值 → 不产，避空转）。`state.current_day` **缺失** = 合法退化（**不产**这条
## delta，其余照产——区分「无」与「坏」，使不带 current_day 的最小 state 调用方不 regress）；**present 但非整数**
## = fail-loud（null，照 day_tick 对 current_day 的纪律）。
##
## **三值返回**（对齐 day_tick 的 []/null/[deltas]）：`null` = fail-loud（corrupt state）+ push_error；`[]` = 无
## 回写合法（result 无结局 / wanted 缺失无通缉 / 无变化）；非空 `Array[WorldDelta]` = 回写 delta 序列。
## **fail-loud（照 day_tick）**：`state.wanted` present 但非 Dictionary / `ClWantedState.is_valid` 不过 → null；
## `tile_id` 不在 `state.world.tiles` 或 world/tiles 结构非法 → null；该 tile `law_heat` present 但非
## `TYPE_INT∈[0,10000]` → null（缺键默认 0，同 CrimeLedger/roll_pursuit）；**`state.current_day` present 但非
## 整数 → null**（仅 `lose` 分支会读到它）；delta 构造失败 → null。
## `state.wanted` **缺失** = 「无通缉」合法退化（`[]`，同 day_tick）。**只读 state 不 mutate；零 RNG（不收 rng）。**
static func resolve_pursuit(state: Dictionary, result: String, tile_id: String) -> Variant:
	# --- 按 result 决定回写量（timeout / 未知结局 → 不回写，早返 []，不读 state）---
	var wanted_relief: int
	var heat_relief: int
	var resets_decay_grace: bool = false   # P1：只被擒重置衰减计时锚点（第三轴代价）
	match result:
		"escape", "win":   # 逃脱 / 打退追兵 = 甩掉了这次追兵（官府跟丢了 → 不重置计时锚点）
			wanted_relief = PURSUIT_ESCAPE_WANTED_RELIEF
			heat_relief = PURSUIT_ESCAPE_HEAT_RELIEF
		"lose":            # 被擒服刑 / 处理（清偿通缉分，但热度只小幅回落 + 衰减宽限期重新计时）
			wanted_relief = PURSUIT_CAPTURE_WANTED_CLEAR
			heat_relief = PURSUIT_CAPTURE_HEAT_RELIEF
			resets_decay_grace = true
		_:
			return []      # timeout 或其它无明确结局 → 无回写

	# --- wanted 子树：缺失 = 无通缉合法退化（[]，同 day_tick）；present 但非 Dictionary / 坏形状 = fail-loud（null）---
	if not state.has("wanted"):
		return []
	var wanted_v: Variant = state["wanted"]
	if typeof(wanted_v) != TYPE_DICTIONARY:
		push_error("ClLawSim.resolve_pursuit: state.wanted 必须是 Dictionary，得到 %s" % [wanted_v])
		return null
	if not ClWantedState.is_valid(wanted_v):
		push_error("ClLawSim.resolve_pursuit: state.wanted 形状非法（见 ClWantedState.is_valid：缺字段/非整数/负值/非法 tier/非法 heat map/非法 crimes）")
		return null
	var wanted: Dictionary = wanted_v

	# --- 所在 tile law_heat（fail-loud：world/tiles 结构非法 / tile 不存在 / law_heat 越界或非 int；缺键默认 0）---
	var law_heat_v: Variant = _read_tile_law_heat(state, tile_id, "ClLawSim.resolve_pursuit")
	if law_heat_v == null:
		return null  # _read_tile_law_heat 已 push_error 具体原因
	var old_law_heat: int = law_heat_v

	# --- 读旧 wanted 值（is_valid 已保证字段齐全且类型正确；缺省默认为防御性冗余）---
	var old_points: int = int(wanted.get("wanted_points", 0))
	var old_tier: String = String(wanted.get("wanted_tier", "clean"))
	var old_bounty: int = int(wanted.get("bounty", 0))

	# --- 回写终值（floor 0，只减不加；全整数确定性算术）---
	var new_points: int = max(0, old_points - wanted_relief)
	var new_law_heat: int = max(0, old_law_heat - heat_relief)

	# --- 第三轴代价（P1，仅 lose）：衰减计时锚点 last_crime_day := max(旧, current_day)——官府刚跟你打过照面，
	#     day_tick 的 WANTED_DECAY_GRACE_DAYS 从今天重新计时。`current_day` 缺失 = 合法退化（不产这条，其余照产）；
	#     present 但非整数 = fail-loud（照 day_tick）。max 只前推不回拨（同 CrimeLedger step 6 Finding 4 纪律）。
	#     `-1` 哨兵 = 不产该 delta（真变才产，避空转；last_crime_day 恒 >= 0 由 ClWantedState.is_valid 保证）。---
	var old_last_crime_day: int = int(wanted.get("last_crime_day", 0))
	var new_last_crime_day: int = -1
	if resets_decay_grace and state.has("current_day"):
		var raw_day: Variant = state["current_day"]
		if typeof(raw_day) != TYPE_INT:
			push_error("ClLawSim.resolve_pursuit: state.current_day 必须是整数，得到 %s" % [raw_day])
			return null
		var anchor: int = max(old_last_crime_day, int(raw_day))
		if anchor != old_last_crime_day:
			new_last_crime_day = anchor

	# --- 只在对应字段真变时产 delta（wanted 变才产三条并重算 tier/bounty，law_heat 变才产一条）---
	var deltas: Array = []
	if new_points != old_points:
		# 降档重算（照 day_tick）：accumulated_from(旧 tier, 旧 bounty) 保留具体罪案累加，base 随档降。
		var new_tier: String = ClWantedState.tier_of(new_points)
		var accumulated: int = ClWantedState.accumulated_from(old_tier, old_bounty)
		var new_bounty: int = ClWantedState.bounty_for(new_tier, accumulated)
		deltas.append(_delta(WorldDelta.join_segments(["wanted", "wanted_points"]), "set", new_points, "pursuit_wanted_relief"))
		deltas.append(_delta(WorldDelta.join_segments(["wanted", "wanted_tier"]), "set", new_tier, "tier_recalc"))
		deltas.append(_delta(WorldDelta.join_segments(["wanted", "bounty"]), "set", new_bounty, "bounty_recalc"))
	if new_last_crime_day >= 0:
		# P1 第三轴代价：被擒重置衰减宽限期计时（day_tick 的衰减 gate 是真实消费者）。逃脱不产此条。
		deltas.append(_delta(WorldDelta.join_segments(["wanted", "last_crime_day"]), "set", new_last_crime_day,
			"pursuit_capture_grace_reset"))
	if new_law_heat != old_law_heat:
		# 含点 tile id 经 join_segments 包裹（同 CrimeLedger 的 law_heat delta）。只减不加、floor 0，仍走 op:set。
		deltas.append(_delta(WorldDelta.join_segments(["world", "tiles", tile_id, "law_heat"]), "set", new_law_heat, "pursuit_heat_relief"))

	# --- 全等无变化（如已 floor 0）→ [] 避空 delta（不进构造校验）---
	if deltas.is_empty():
		return []

	# join_segments 失败会返回 ""（非法 key）；WorldDelta.from_dict 会因空 target_path 返回 null。整批校验。
	for d in deltas:
		if d == null:
			push_error("ClLawSim.resolve_pursuit: delta 构造失败（target_path 非法？）——放弃整批")
			return null
	return deltas


# ---------- 内部助手 ----------

## 读一个 tile 的 law_heat（fail-loud 边界校验，照抄 CrimeLedger._locate_tile + _read_tile_law_heat 风格）。
## `ctx` = 调用方标识（用于 push_error 归因，roll_pursuit / resolve_pursuit 共用本助手）。
## world/tiles 结构非 Dictionary / tile_id 不在 world.tiles / tile 条目非 Dictionary → push_error 返回 null
## （玩家在不存在的 tile = corrupt，对齐 CrimeLedger「event.tile_id 不在 world.tiles → null」）。law_heat **present**
## 时须 TYPE_INT ∈[0,10000]，否则 fail-loud（不静默当 0 兜底，对齐 CrimeLedger Finding 2）；**缺键才默认 0**。
## world.tiles 的键是含点的完整 tile id（普通 Dictionary），直接用 tile_id 字符串做 key 查。返回 int 或 null。
static func _read_tile_law_heat(state: Dictionary, tile_id: String, ctx: String) -> Variant:
	var world_v: Variant = state.get("world", null)
	if typeof(world_v) != TYPE_DICTIONARY:
		push_error("%s: state.world 必须是 Dictionary，得到 %s" % [ctx, world_v])
		return null
	var tiles_v: Variant = (world_v as Dictionary).get("tiles", null)
	if typeof(tiles_v) != TYPE_DICTIONARY:
		push_error("%s: state.world.tiles 必须是 Dictionary，得到 %s" % [ctx, tiles_v])
		return null
	var tiles: Dictionary = tiles_v
	if not tiles.has(tile_id):
		push_error("%s: tile '%s' 不在 state.world.tiles（玩家在不存在的 tile = corrupt）" % [ctx, tile_id])
		return null
	var tile_v: Variant = tiles[tile_id]
	if typeof(tile_v) != TYPE_DICTIONARY:
		push_error("%s: world.tiles['%s'] 必须是 Dictionary，得到 %s" % [ctx, tile_id, tile_v])
		return null
	var tile_dict: Dictionary = tile_v
	if not tile_dict.has("law_heat"):
		return 0
	var v: Variant = tile_dict["law_heat"]
	if typeof(v) != TYPE_INT or int(v) < 0 or int(v) > BASIS_POINTS_MAX:
		push_error("%s: world.tiles['%s'].law_heat 必须是 [0,%d] 的整数，得到 %s" % [ctx, tile_id, BASIS_POINTS_MAX, v])
		return null
	return v


# ---------- 内部助手（day_tick） ----------

static func _delta(target_path: String, op: String, value: Variant, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({
		"target_path": target_path,
		"op": op,
		"value": value,
		"source_system": SOURCE_SYSTEM,
		"reason": reason,
	})
