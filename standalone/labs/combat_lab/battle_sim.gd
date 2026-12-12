class_name BattleSim
extends RefCounted
## 战斗结算引擎（combat_lab C7b）。`resolve(setup, seed, commands) -> BattleReport`：把一场 EncounterSetup
## 推演成一份完整 BattleReport。**reducer-backed**——所有战斗状态变化只经 `Reducer.apply(state, deltas)`
## （硬约束 #1），逐动作 `StateHash` 可冻结 → 天然落地结构不变量 ①扫荡等价（同 seed 二跑逐位一致）与
## ③推演同构（庙算/演武场/扫荡调本函数、禁简化估算器）。**随机只走 battle 流**（硬约束 #2）。纯整数/定点
## （硬约束 #3）；不依赖 Node/场景树（sim core 约束）。
##
## 缝 C1–C6 的一条结算链（每动作）：
##   ActionExecutor.decide（C3 决策顺位 + rule_fire）
##     → 命中掷骰（BASE_HIT + skill.accuracy_mod − 受击方闪避 + MobModifiers.surround_evasion_penalty（被围易中）
##                 − MobModifiers.suppression_accuracy_penalty（压制降命中），C6）
##     → 伤害掷骰（power+atk−mitig，×variance，×DAMAGE_SCALE_BP/万分（C8 伤害系数），×(1+MobModifiers.pincer_damage_bonus/万分)，C6）
##     → 护盾吸收 → 扣血/威胁累积
##     → PassiveResolver.react（受击 emit on_hit_taken、击杀 on_kill、血低 on_hp_below…，C4 反应预算落账在此）
##     → 招式效果 chance 掷骰（apply/remove_status、shield，C1 effect 结构）
##   回合级：QiModel.regen + 冷却递减（C4/C3）；增援 MobModifiers.reinforce_slots_open + wave 序放行（C6/C7a）；
##   breakout 撤离 → EscapeModel.accrue（C5），达阈值判 result=escape；胜负判定 win/lose/escape/timeout。
##
## T1 脱离语义（provisional）：breakout 每成功撤离一回合累积 ESCAPE_GAIN，达阈值即 escape——张力来自「能否在被
## 击杀前累够」（pin>=3 敌邻接封撤离行 → 须破阻；immobilize 状态封轻功 → 须先挣脱）。**不做受击清零**——「锁链手
## 拉回=清进度」是特定 status 机制（COMBAT_DESIGN §1），归后续 status 内容 session，非泛化的「挨打即清」。
##
## 战斗数值常量 = **首轮定标**（C8 参数扫描调九断言的旋钮）——不设精确 golden 门（SPEC：战斗层用结构不变量 +
## 统计断言，精确 golden 只护 Lab1 冻结层）。命中/伤害/脱离等公式是 T1 provisional（走位/status tick/命中曲线细化归后续）。
##
## BattleReport = 输出**事件记录 dict**（非事实源，非 RefCounted loader——SPEC 战斗层无 golden；C7c/回放消费）：
##   两级 = 完整事件日志（events[]）+ 摘要（summary{result/objective_result/doctrine_used/survivors/耗损/key_events≤3}）。
##   事件为 combat-local dict（{turn,type,...}），非 core GameEvent（战斗内瞬态词汇，不进 ids_and_tags）。
##   **三级 = 战果投影（outcome{}，阶段 D）**：跨 lab 消费方（存 hp / 显示败因 / 战后掉落）唯一稳定读取面——
##   见 `_build_outcome`。**投影是报告字段，不进 canonical state**（同 damage_breakdown 的铁则）。

const REPORT_SCHEMA_VERSION: int = 2
const MOVEMENT_PAYLOAD_SCHEMA_VERSION: int = 2
const SPATIAL_REPORT_SCHEMA_VERSION: int = 3
const SPATIAL_MOVEMENT_PAYLOAD_SCHEMA_VERSION: int = 3
const BASIC_ATTACK_ANIMATION_CUE: String = "basic_attack"
const AUTO_MOVE_EDGE_BUDGET: int = 1
const COVER_REPOSITION_HP_THRESHOLD_BP: int = 5000
const COVER_DETOUR_COST_MAX: int = 2
## 战果投影（`report["outcome"]`）自身的版本号——与 REPORT_SCHEMA_VERSION 分列：投影是**跨 lab 公共面**
## （消费方按此版本落盘/迁移），其演进节奏与 report 整体形状解耦。
const OUTCOME_SCHEMA_VERSION: int = 1
const BP_MAX: int = 10000               # 万分比满值
const SOURCE_SYSTEM: String = "combat"
const BATTLE_STREAM: String = "battle"  # 硬约束 #2：随机只走 battle 命名流

## **结算顺位契约（一行钉死，对标决策顺位契约）**——DP2 §2.2，`_resolve_hit` 的命名锚点。
## 顺序即流派宪法：乘性 buff 放在 scale 前/后差 +0%（取整吃光整个乘法流派）；回流基数取 dmg vs 实伤差 6 倍
## （敌挂铁布衫时）；穿甲与内伤÷2 先后差 2 倍减免。**任何乘性/回流机制不许绕过本序列**。
## S10（S3：lifesteal/qi_steal）/S11（S4b：reflect）/S9 免疫门（S4b：immune）均已接线；S4 的 crit roll
## 必须守卫（中性默认时禁止消费 battle 流，铁则 2）。
const RESOLVE_STAGES: Array = [
	"S1_hit_roll",        # 命中掷骰 → clamp[500,9900] → next_int(1,10000)
	"S2_on_hit_taken",    # [命中] 受击方被动反应（可起盾/施 status；effect chance 在此消费 battle 流）
	"S3_snapshot",        # 冻结本击 modifier snapshot ← 此后本击内只读 snapshot（**裁在 S2 之后**）
	"S4_crit_roll",       # 守卫 crit roll（0 不掷 false / 1..9999 掷一次 / 10000 不掷 true）
	"S5_raw",             # mitig = max(eff_def − pen, 0)；内伤 mitig /= 2；raw = max(power + eff_atk − mitig, 1)
	"S6_fold",            # raw 尺度 fold：resist → crit → conditional_damage → vulnerability（各组恰一因子）
	"S7_variance_scale_pincer_floor",   # variance → 全局 SCALE → 群殴 pincer → MIN_DAMAGE(floor)
	"S8_resolution",      # DamageResolution ← 纯计算终点：S3 起零 state 写入
	"S9_commit",          # immune 门（S4b） → 护盾吸收 → hp_loss/overkill 落账 + threat（S1：命中为暴击则随即 emit on_crit_dealt）
	"S10_reflow",         # 回流：lifesteal(基数 hp_loss) / qi_steal(基数 qi_loss)——S3 接线
	"S11_side_damage",    # 非递归副伤害：reflect(基数 hp_loss)——S4b 接线，走 attacker 侧 immune/护盾、不发 on_kill
	"S12_death",          # 统一死亡判定：death / on_kill / on_hp_below（含副伤害致死）
	"S13_effects",        # 招式非伤害效果：apply/remove_status/shield（施加前查 _ualive）
]

# ---- 战斗公式常量（首轮定标，C8 旋钮；provisional）----
const BASE_HIT_BP: int = 8500           # 基础命中（85%）
const HIT_FLOOR_BP: int = 500           # 命中下限（5%，防归零）
const HIT_CEIL_BP: int = 9900           # 命中上限（99%，防必中）
const EVASION_TO_BP: int = 100          # 闪避属性 → 命中扣减 bp（evasion 1 = 1%）
const BASIC_ATTACK_POWER: int = 40      # 普攻基础威力（无 skill 时）
const DAMAGE_SCALE_BP: int = 2000       # 全局伤害系数（万分比）。C8 第一轮所调的唯一旋钮：C7c 实测 provisional
                                        # 常量下 duel 中位 2 回合速殛（每击 ≈ 目标 hp 的 2/3），压到 20% 后中位应
                                        # 落到十几回合，回合数断言才有意义。10000 = 不缩放（C7c 行为）。
const MIN_DAMAGE: int = 1               # 每次命中最低伤害（避免 0 伤白打）
const DAMAGE_VAR_MIN_BP: int = 9000     # 伤害浮动下限（90%）
const DAMAGE_VAR_MAX_BP: int = 11000    # 伤害浮动上限（110%）
const INTERNAL_DEFENSE_DIV: int = 2     # 内力伤害的防御减免除数（内伤半无视防御，COMBAT_DESIGN §2「内伤无视高防」近似）
const ESCAPE_GAIN: int = 1              # 每次成功撤离累积的脱离值
const MAX_ROUNDS: int = 50              # 回合上限 → timeout（断言 9 的 N 首轮定标，C8 调）

# ---- 结局枚举（result；C7b 加 timeout 第 4 结局，CONTRACT 已同步）----
const RESULT_WIN: String = "win"        # 敌方全灭
const RESULT_LOSE: String = "lose"      # 玩家方全灭
const RESULT_ESCAPE: String = "escape"  # 玩家单位脱离值达阈值（breakout 正式胜利）
const RESULT_TIMEOUT: String = "timeout"  # 达回合上限未分胜负

# ---- 事件类型（combat-local 报告词汇，瞬态非内容 ID）----
const EV_TURN_START := "turn_start"
const EV_DECISION := "decision"
const EV_HIT := "hit"
const EV_MISS := "miss"
const EV_DAMAGE := "damage"
const EV_DEATH := "death"
const EV_SHIELD := "shield"
const EV_STATUS_APPLIED := "status_applied"
const EV_STATUS_RESISTED := "status_resisted"  # S4b：control_toughness 未破韧，硬控施加整段被拦下（真实字段，非探针）
const EV_STATUS_REMOVED := "status_removed"
const EV_DAMAGE_IMMUNE := "damage_immune"      # S4b：immune 门生效，主伤害与副伤害均归零
const EV_REFLECT := "reflect_damage"           # S4b：reflect_bp 命中 attacker（非递归、不发 on_kill）
const EV_STATUS_TICK := "status_tick"          # ST2：回合起始状态 tick（duration−−，仍活跃）
const EV_STATUS_EXPIRED := "status_expired"    # ST2：duration 归 0 → 移除
const EV_STATUS_DOT := "status_dot"            # ST3：回合起始 dot 结算（定值扣血，amount×stacks 若 linear）
const EV_STUNNED := "stunned"                  # ST3：action_gate==skip → 本回合跳过决策/行动（仍计 tick）
const EV_PASSIVE := "passive"
const EV_REACTION_CHARGE := "reaction_charge_spent"
const EV_ESCAPE_PROGRESS := "escape_progress"
const EV_ESCAPE := "escape"
const EV_REINFORCE := "reinforce"
const EV_MOVE := "move"
const EV_DEPLOY := "deploy"
const EV_PATH := "path"
const EV_CONTACT := "contact"
const EV_TECHNIQUE := "technique"
const EV_OBSTACLE_USE := "obstacle_use"
const EV_OBSTACLE_EFFECT := "obstacle_effect"
const EV_IDLE := "idle"
const EV_BUFF_USED := "buff_used"              # P0-B #8b：无伤 buff 出招（action_type=="buff"），无命中掷骰
const EV_RESULT := "result"

## key_events 摘要挑选的显著事件类型。
const KEY_EVENT_TYPES: Array = [EV_DEATH, EV_REINFORCE, EV_ESCAPE, EV_RESULT]


## 公共入口（CONTRACT 权威签名）：从磁盘加载内容库 + arena，再推演。commands（方针切换 timeline）T1 占位
## 未消费（stance 由 loadout 定；干预是 resolve 参数不在 setup，见 COMBAT_DESIGN §4，T2 接线）。
static func resolve(setup: EncounterSetup, seed: int, commands: Array = []) -> Dictionary:
	if setup == null:
		return _error_report("setup 为 null")
	var libs: Dictionary = BattleAssembler.load_libs()
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	if arena == null:
		return _error_report("topology '%s' 未找到 arena" % setup.topology_id)
	return resolve_with(setup, seed, commands, libs, arena)


## 注入内容版（演武场/C7c 批量：一次加载多次 resolve；测试注入合成内容）。同一 (setup, seed, libs, arena)
## 必得逐位一致的 BattleReport（不变量①）。
static func resolve_with(setup: EncounterSetup, seed: int, commands: Array, libs: Dictionary, arena: TacticalMapSpec) -> Dictionary:
	return _resolve_core(setup, seed, commands, libs, arena)["report"]


## **RNG 流回归探针**：同 `resolve_with`，但额外返回 resolve 结束时的 battle 流 `cursor`。
## **为什么留着**（S0 的双跑等价 harness 已随 legacy 删除，本函数没有生产消费方）：cursor 是**唯一能证明
## 掷骰次数与顺序完全一致**的量——事件日志与终态 hash 都证明不了「有没有多消耗一格 RNG」。而**铁则 2**
## 要求每个新掷骰点必须条件守卫（中性默认时禁止消费 battle 流，否则整条流偏移 → 六断言读数全崩）。
## S1（crit）/S2/S3 落地时，「给内容加一个 0 值新字段 → cursor 必须逐位不变」就是那条铁则的**可执行**形式。
## 无此探针，该纪律只能靠人肉审代码。
##
## **刻意不入 BattleReport 形状**：cursor 是 int64 位模式（PCG 状态占满 64 位，可 > 2^53），进 JSON 会经
## float64 静默丢精度（memory gotcha #6）→ 报告层一旦落盘就得到**假相等**。故只在进程内传递。
static func resolve_probe(setup: EncounterSetup, seed: int, commands: Array, libs: Dictionary, arena: TacticalMapSpec) -> Dictionary:
	return _resolve_core(setup, seed, commands, libs, arena)


static func _resolve_core(setup: EncounterSetup, seed: int, _commands: Array, libs: Dictionary, arena: TacticalMapSpec) -> Dictionary:
	if setup == null or arena == null:
		return {"report": _error_report("setup/arena 为 null"), "rng_cursor": 0}
	var spatial := arena.schema_version == TacticalMapSpec.SCHEMA_VERSION
	if spatial:
		var admission_error := _spatial_admission_error(setup, arena, libs)
		if not admission_error.is_empty():
			return {"report": _error_report(admission_error, SPATIAL_REPORT_SCHEMA_VERSION), "rng_cursor": 0}
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	if assembled == null:
		return {"report": _error_report("装配失败（见 assemble push_error）", SPATIAL_REPORT_SCHEMA_VERSION if spatial else REPORT_SCHEMA_VERSION), "rng_cursor": 0}
	var state: Dictionary = (assembled as Dictionary)["state"]
	var order: Array = (assembled as Dictionary)["order"]

	var rng := RngService.new(seed)
	var ctx: Dictionary = {
		"setup": setup,
		"arena": arena,
		"order": order,
		"skills": libs.get("skills", {}),
		"loadouts": libs.get("loadouts", {}),
		"mindlaws": libs.get("mindlaws", {}),
		"status_defs": libs.get("statuses", {}),   # ST2：{status_id:StatusDef}——运行时读 stat_mods/stack_rule/duration
		"immobilize": libs.get("immobilize", []),

		"loadout_of": _loadout_map(setup),
		"rs": rng.stream(BATTLE_STREAM),
		"events": [],
		"turn": 0,
		"spatial": spatial,
		"next_seq": 0,
		"latest_contact": {},
		"last_move_target": {},
		"active_technique_seq": -1,
	}
	if spatial:
		state = _emit_spatial_deployments(state, ctx)

	# 开局被动（on_battle_start）。
	state = _fire_event_passives(state, ctx, "on_battle_start")
	state = _run_loop(state, ctx)
	return {"report": _build_report(setup, seed, state, ctx), "rng_cursor": (ctx["rs"] as RngStream).cursor()}


## Spatial admission happens before canonical state construction and before a
## RngService exists. It closes the exact reachable loadout/SkillDef set and
## rejects all position-mutating skills atomically.
static func _spatial_admission_error(setup: EncounterSetup, arena: TacticalMapSpec, libs: Dictionary) -> String:
	if setup == null or arena == null or setup.topology_id != arena.id:
		return "v2 arena/setup topology mismatch"
	var loadouts: Variant = libs.get("loadouts", null)
	var skills: Variant = libs.get("skills", null)
	if typeof(loadouts) != TYPE_DICTIONARY or typeof(skills) != TYPE_DICTIONARY:
		return "v2 arena requires normalized loadout/skill libraries"
	var cues: Dictionary = {}
	for raw_unit in setup.units:
		var unit: Dictionary = raw_unit
		var loadout_id := String(unit.get("loadout_id", ""))
		var loadout: LoadoutDef = (loadouts as Dictionary).get(loadout_id, null)
		if loadout == null:
			return "v2 arena loadout '%s' is unavailable" % loadout_id
		if loadout.stance == "breakout":
			return "v2 arena rejects legacy breakout/flee stance: %s" % loadout_id
		for raw_slot in loadout.slots:
			var skill_id := String(raw_slot.get("skill_id", ""))
			var skill: SkillDef = (skills as Dictionary).get(skill_id, null)
			if skill == null:
				return "v2 arena skill '%s' is unavailable" % skill_id
			if skill.schema_version != SkillDef.SCHEMA_VERSION or skill.animation_cue.is_empty():
				return "v2 arena requires SkillDef v2 cue closure: %s" % skill_id
			if skill.action_type == "move":
				return "v2 arena rejects position-mutating action_type move: %s" % skill_id
			for effect_v in skill.effects:
				if ["move_self", "move_target"].has(String(effect_v.get("type", ""))):
					return "v2 arena rejects position-mutating effect: %s" % skill_id
			if cues.has(skill.animation_cue) and String(cues[skill.animation_cue]) != skill_id:
				return "v2 arena animation_cue is duplicated: %s" % skill.animation_cue
			cues[skill.animation_cue] = skill_id
	return ""


static func _emit_spatial_deployments(state: Dictionary, ctx: Dictionary) -> Dictionary:
	var arena: TacticalMapSpec = ctx["arena"]
	var band_index: Dictionary = {}
	for index in range(arena.deployment_bands.size()):
		band_index[String(arena.deployment_bands[index]["side"])] = index
	for uid_v in ctx["order"]:
		var uid := String(uid_v)
		var unit: Dictionary = state["units"][uid]
		if not bool(unit["onfield"]):
			continue
		var position := _unit_position(unit)
		var deploy_seq := _ev(ctx, EV_DEPLOY, {"unit_id": uid, "side": String(unit["side"]), "position": position,
			"deployment_band_index": int(band_index.get(String(unit["side"]), -1))})
		var obstacle := arena.obstacle_use_at(position)
		if not obstacle.is_empty():
			state = _emit_obstacle_use(state, ctx, uid, obstacle, position, "deployment", deploy_seq)
	return state


# ---------- 主循环 ----------

static func _run_loop(state: Dictionary, ctx: Dictionary) -> Dictionary:
	while int(state["turn"]) < MAX_ROUNDS and String(state["result"]).is_empty():
		# 回合号在开头自增（1-based）→ turns = 战斗终结于第几回合（中途终结不再少计一回合）。
		state = _apply(state, [_d("add", ["turn"], 1, "回合开始")])
		ctx["turn"] = int(state["turn"])
		_ev(ctx, EV_TURN_START, {"turn": ctx["turn"]})
		state = _turn_start(state, ctx)                       # regen + 冷却递减 + 状态 tick + dot 结算（ST2/ST3）
		state = _check_terminal(state, ctx)                   # ST3：dot 可能在回合起始结算致死 → 及时判胜负
		if not String(state["result"]).is_empty():
			break
		state = _fire_event_passives(state, ctx, "on_turn_start")

		for uid in _act_order(state, ctx):
			if not String(state["result"]).is_empty():
				break
			if not _is_active(state, uid):
				continue                                          # 本回合内先手已击杀 / 尚未在场
			state = _take_turn(state, ctx, uid)
			if not String(ctx.get("spatial_error", "")).is_empty():
				return state
			state = _check_terminal(state, ctx)

		if not String(state["result"]).is_empty():
			break

		state = _reinforce(state, ctx)

	if String(state["result"]).is_empty():
		state = _set_result(state, ctx, RESULT_TIMEOUT)
	return state


## 回合开始：内力回复 + 冷却递减 + 状态 tick + dot 结算（onfield 存活单位）。批量一次 apply。
## **精确顺序**（每单位按 ctx["order"] 序）：① 内力回复 → ② 冷却递减 → ③ 状态 tick（dot 扣血 + duration−−、到期移除）。
## 互不冲突路径，同一 Reducer 批次原子施加。ST3：③ 内含 dot 结算（`_tick_statuses` 内，成员仍在身时结算，故到期回合仍 dot 一次）。
static func _turn_start(state: Dictionary, ctx: Dictionary) -> Dictionary:
	var deltas: Array = []
	for uid in ctx["order"]:
		if not _is_active(state, uid):
			continue
		var u: Dictionary = state["units"][uid]
		var new_qi: int = QiModel.regen(int(u["qi"]), int(u["qi_max"]), int(u["qi_regen"]))
		if new_qi != int(u["qi"]):
			deltas.append(_d("set", ["units", uid, "qi"], new_qi, "回合回复内力"))
		for sk in (u["cooldowns"] as Dictionary):
			if int(u["cooldowns"][sk]) > 0:
				deltas.append(_d("add", ["units", uid, "cooldowns", sk], -1, "冷却递减"))
		_tick_statuses(state, ctx, uid, deltas)
	return _apply(state, deltas)


## 单位 uid 的状态 tick：逐成员状态 ① dot 结算（ST3）② 控制韧性衰减（S4b）③ duration−−。追加 deltas（本批一并
## 施加），不就地改 state（成员数组在同批 remove 前不变，逐 sid 唯一故 remove 按值无歧义）。
## **① dot（ST3）**：`dot.amount`>0 则定值扣血（`stack_scaling==linear` 则 ×当前 stacks），经 Reducer `add` hp、emit
##   status_dot。**定值免 RNG、不减防御**（§8 拍板「dot=定值整数」）——不减防御即天生「绕高防」（vision 毒掌拖 tanky
##   群）；damage_type 仅记入事件供未来差异化，ST3 两型同为定值。**结算在移除前**（成员仍在身）→ duration N 恰 dot N 次
##   （含到期回合）。dot 可致 hp≤0，死亡由 `_check_terminal`/`_is_active` 认（无明确凶手 → 不发 death/on_kill，T1）。
## **② 控制韧性衰减（S4b）**：激活状态（`control_toughness.threshold>0`）的破韧值（复用自身 `status_stacks[sid]`）
##   每回合起始衰减 `decay_per_turn`（floor 0）。与 dot/duration 相互独立（toughness 状态通常 `duration=-1`
##   永久，不参与到期）；只衰减、不判定触发——触发判定在 `_apply_status_instance` 的施加尝试时刻（gain 时）。
## **③ duration**：永久（-1）不递减、只发 status_tick；到期（新值≤0）→ 移除成员 + 墓碑清零子 dict（Reducer 无 dict 键
##   删除，故 set 0 = 非成员），emit status_expired；否则 duration−− + status_tick。
static func _tick_statuses(state: Dictionary, ctx: Dictionary, uid: String, deltas: Array) -> void:
	var u: Dictionary = state["units"][uid]
	var durations: Dictionary = u["status_durations"]
	var stacks_map: Dictionary = u["status_stacks"]
	var defs: Dictionary = ctx["status_defs"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		# ① dot 结算（成员仍在身时结算 → 到期回合仍 dot 一次）。
		if sdef != null and int(sdef.dot.get("amount", 0)) > 0:
			var amount: int = int(sdef.dot["amount"])
			if sdef.stack_scaling == "linear":
				amount *= int(stacks_map.get(sid, StatusEffect.STACKS_DEFAULT))
			deltas.append(_d("add", ["units", uid, "hp"], -amount, "dot 扣血"))
			_ev(ctx, EV_STATUS_DOT, {"actor": uid, "status": sid, "amount": amount, "damage_type": sdef.dot.get("damage_type", "physical")})
		# ② 控制韧性衰减（S4b）：现无内容来源时 threshold 恒 0 → 本块恒不执行（行为零变）。
		if sdef != null and int(sdef.control_toughness.get("threshold", 0)) > 0:
			var decay: int = int(sdef.control_toughness.get("decay_per_turn", 0))
			if decay > 0:
				var cur_meter: int = int(stacks_map.get(sid, 0))
				var decayed: int = maxi(cur_meter - decay, 0)
				if decayed != cur_meter:
					deltas.append(_d("set", ["units", uid, "status_stacks", sid], decayed, "控制韧性衰减"))
		# ③ duration 递减/到期。
		var dur: int = int(durations.get(sid, StatusEffect.DURATION_PERMANENT))
		if dur == StatusEffect.DURATION_PERMANENT:
			_ev(ctx, EV_STATUS_TICK, {"actor": uid, "status": sid, "duration": dur})
			continue
		var next_dur: int = dur - 1
		if next_dur <= 0:
			deltas.append(_d("remove", ["units", uid, "statuses"], sid, "状态到期"))
			deltas.append(_d("set", ["units", uid, "status_durations", sid], 0, "状态到期墓碑"))
			deltas.append(_d("set", ["units", uid, "status_stacks", sid], 0, "状态到期墓碑"))
			_ev(ctx, EV_STATUS_EXPIRED, {"actor": uid, "status": sid})
		else:
			deltas.append(_d("set", ["units", uid, "status_durations", sid], next_dur, "状态 tick"))
			_ev(ctx, EV_STATUS_TICK, {"actor": uid, "status": sid, "duration": next_dur})


## **增援放行次序 = 一条被声明的设计规则，不是「`units[]` 数组恰好是那个顺序」**（U1）。常量名就是它的语义：
## **波次是主键（小波先到），同波内按作者在 setup `units[]` 里的声明序放行**——写在前面的先上场。
##
## **为什么必须声明它（U1 改的正是这一处）**：旧写法把同波次序直接落到「`ctx["order"]` 的下标 `i`」，
## 于是这一级键**只以一个局部变量的形式存在**：CONTRACT §EncounterSetup 设计定案① 只写了
## 「wave≥1 = 增援波次序，被歼灭腾位后**按序**放行」——「按序」指的是波次序，**同波内谁先进场一个字没写**。
## 而它是**可观测的**：`enemy_max_onfield` 只腾出 1 个空位时，同波两人里进场的那一个由这一级键单独决定。
## 一个没被声明的键会以两种方式静默漂移：① 有人「顺手」把它改成 uid 升序（那就把入场序绑回**内容 ID 的拼写**，
## 同 `ACT_ORDER_TIE_RULE` 修掉的那个形状、同 combat_lab/CLAUDE.md 红线②）；
## ② 有人重排一份 fixture 的 `units[]`（那是**内容编排决策**，应当有门表态，而不是悄悄换掉出场表）。
##
## **判据是「作者声明序」而不是 uid 拼写**：`units[]` 的排列是作者写下的、静态可见的量
## （对齐 COMBAT_DESIGN §2「排序键用静态可见量」的同一条理由），unit id 的相对拼写不是。
##
## **行为口径（U1）**：本次改动**逐位零行为变化**——`reinforce_release_rank` 返回的正是旧写法那个 `i`
## （`ctx["order"]` 内 uid 唯一 → `find` 与枚举下标同值），比较器的两级键一位没动。
## 它把一个「只存在于局部变量里的次序」升格成一条具名规则 + 一个公开求值函数 + 一道门。
const REINFORCE_ORDER_RULE: StringName = &"wave_first_then_author_declared_order"
## 同波内那一级键的名字：**setup `units[]` 的声明序位**（= `ctx["order"]` 下标），不是 uid 字典序。
const REINFORCE_WITHIN_WAVE_KEY: StringName = &"setup_units_declaration_index"
## 不在 `ctx["order"]` 里的 uid 排最后（fail-soft；按构造不可达——pending 本身由遍历 order 得出）。
const REINFORCE_RANK_UNKNOWN: int = 1 << 30


## `REINFORCE_ORDER_RULE` 同波那一级键的唯一权威实现：uid 在 setup `units[]` 里的声明序位（小者先入场）。
## **公开**是为了让门能钉住这条规则的**语义**（「同波按作者声明序，不按 id 拼写」）而不是钉住某个放行结果
## ——见 `test_battle_sim` 的同波增援次序门。
## **确定性**：`ctx["order"]` 内 uid 唯一 → 本函数在 pending 上取值互不相同 → 比较器是**严格全序**，
## 排序结果与 `sort_custom` 是否稳定无关、不消费 RNG（同 `_act_order` 的口径）。
static func reinforce_release_rank(ctx: Dictionary, uid: String) -> int:
	var idx: int = (ctx["order"] as Array).find(uid)
	return idx if idx >= 0 else REINFORCE_RANK_UNKNOWN


## 增援：歼灭腾位 → reinforce_slots_open 算空位 → 按 `REINFORCE_ORDER_RULE`
## （波次升序 → 同波 `REINFORCE_WITHIN_WAVE_KEY` 升序）放行 pending 敌方单位入场。
static func _reinforce(state: Dictionary, ctx: Dictionary) -> Dictionary:
	var cap: int = ctx["arena"].enemy_max_onfield
	var onfield: int = 0
	for uid in ctx["order"]:
		var u: Dictionary = state["units"][uid]
		if u["side"] == "enemy" and bool(u["onfield"]) and int(u["hp"]) > 0:
			onfield += 1
	var slots: int = MobModifiers.reinforce_slots_open(onfield, cap)
	if slots <= 0:
		return state

	var pending: Array = []
	for uid in ctx["order"]:
		var u: Dictionary = state["units"][uid]
		if u["side"] == "enemy" and not bool(u["onfield"]) and int(u["hp"]) > 0:
			pending.append([int(u["wave"]), reinforce_release_rank(ctx, uid), uid])
	pending.sort_custom(func(a, b):
		if a[0] != b[0]:
			return a[0] < b[0]          # 主键：波次升序（小波先到）
		return a[1] < b[1])             # 同波：REINFORCE_WITHIN_WAVE_KEY = 作者声明序（唯一 → 严格全序）

	var deltas: Array = []
	var releases: Array = []
	var released: int = 0
	var spatial := bool(ctx.get("spatial", false))
	var reserved_positions: Dictionary = _occupied_positions(state["units"]) if spatial else {}
	for p in pending:
		if released >= slots:
			break
		var uid: String = p[2]
		var position := _unit_position(state["units"][uid])
		if spatial:
			var position_key := (ctx["arena"] as TacticalMapSpec).position_key(position)
			if reserved_positions.has(position_key):
				# A live unit may have moved onto an authored reinforcement cell.
				# The declared wave/declaration order is authoritative.  Park the
				# release frontier here rather than allowing a later wave to jump it.
				break
			reserved_positions[position_key] = uid
		deltas.append(_d("set", ["units", uid, "onfield"], true, "增援入场 wave %d" % p[0]))
		releases.append({"uid": uid, "wave": p[0], "position": position})
		released += 1
	state = _apply(state, deltas)
	for release_v in releases:
		var release: Dictionary = release_v
		var uid := String(release["uid"])
		var fields := {"actor": uid, "wave": int(release["wave"]), "zone": state["units"][uid]["zone"]}
		if spatial:
			fields["position"] = release["position"]
		var reinforce_seq := _ev(ctx, EV_REINFORCE, fields)
		if spatial:
			var obstacle := (ctx["arena"] as TacticalMapSpec).obstacle_use_at(release["position"])
			if not obstacle.is_empty():
				state = _emit_obstacle_use(state, ctx, uid, obstacle, release["position"], "deployment", reinforce_seq)
	return state


## **同速出手权 = 一条被声明的设计规则，不是排序算法的副产品**（V1）。常量名就是它的语义：
## **速度买的是「严格更快」——同速不算快**，故同速时**敌方先出手**，玩家必须严格快过场上最快的敌人
## 才买得到先手。这条规则**不由任何 unit id 的拼写决定**（见 `ACT_ORDER_SIDE_RANK`）。
##
## **为什么必须声明它（V1 改的正是这一行）**：旧写法把并列直接落到 `a < b`，于是「谁先出手」绑在
## **内容 ID 的拼写**上——`bandit_*` < `player` < `thug_*`，同一条并列在 `bamboo_ambush`（敌先）
## 与一份 `thug_*` 遭遇（**玩家先**）里给出相反的先手。W-2 §3.1 那句「玩家打平即最后出手」因此
## 只在 `bandit_*` 那一格成立，不是一条规则。这与 combat_lab/CLAUDE.md 红线② 点名的
## 「顺序绑内容 ID 则改名即改伤害」同型，也违反 COMBAT_DESIGN §2「行动顺序排序键用玩家可直接控制且
## **静态可见**的量」——unit id 玩家一辈子看不到，side 看得到。
##
## **行为口径**：~~V1 实测：可达的跨侧同速并列共 6 处（…`six_doors_pursuit` 的 chill 18→14）~~
## 🔴 **T1（`567bec3`）订正为 5 处**：`six_doors_pursuit` 那一条**按构造不可达**（chill 从未在该格落到
## 该单位身上），V1 是静态扫描出来的、没有跑到那一步。**权威已经不是这段注释** ——
## 现在是 `test_encounter_setup.INITIATIVE_FLIP_LEDGER`，它每次从真实数据**重算**这张清单并逐位比对，
## 增减都会红（T1 的变异 M7 是闭环证据：给寒潭掌写 `stacks: 2` 那一刻清单从 5 涨到 8，
## **新冒出来的那条恰好就是 V1 相信存在的第 6 条**）。
## 五处全部出自**同一个来源**：`bailian_controller` 的 `qinna` → `cripple −2`
## （`escort_chain_grab`/`_control` 14→12 · `curve_1v6_burst`/`_sustain` 与 `encircle_1v6` 15→13）。
## 并列敌方 id 恰**全部**排在 `"player"` 之前
## → 旧规则一律落在「敌先」这一侧。故本次改动**逐位零行为变化**：它把一个拼写巧合升格成一条规则，
## 不动任何一格读数（`--matrix --seed 1 --runs 120` 前后九断言/三不变量逐条同 verdict，见 STATUS）。
## **不许把它反向**（改成玩家同速先手）：那会一次性给 cripple/chill/frostbite（全是 −2/层）各退掉
## 恰好一点减速效力，并改判上面那 6 格的读数——是内容平衡决策，不是排序细节。
const ACT_ORDER_TIE_RULE: StringName = &"strictly_faster_wins_initiative"
## side → 同速时的出手序位（小者先出手）。**判据是 side（玩家可见量），不是 unit id 的字典序。**
## 未知 side 排最后（fail-soft：不认识的阵营不抢先手；确定性不受影响——最后一级仍有 id 兜底）。
const ACT_ORDER_SIDE_RANK: Dictionary = {"enemy": 0, "player": 1}
const ACT_ORDER_SIDE_RANK_UNKNOWN: int = 2


## `ACT_ORDER_TIE_RULE` 的唯一权威实现：同速时 uid 的出手序位。**公开**是为了让门能钉住这条规则的
## **语义**（「同速时敌方先」）而不是钉住某个排序结果——见 `test_battle_sim` 的同速先手门。
static func act_order_side_rank(state: Dictionary, uid: String) -> int:
	var side: String = String((state["units"][uid] as Dictionary)["side"])
	return int(ACT_ORDER_SIDE_RANK.get(side, ACT_ORDER_SIDE_RANK_UNKNOWN))


## 行动顺序：onfield 存活单位按 (速度降序, **同速出手权规则** `ACT_ORDER_TIE_RULE`, id 升序)
## ——玩家可控/静态可见量（COMBAT_DESIGN §2）。
## ST2：用**有效速度**（叠 status.stat_mods，减速真的改行动序），非 raw speed。
## **确定性**：三级键里 id 唯一（uid 是 `state["units"]` 的键）→ 比较器是**严格全序**，排序结果与
## `sort_custom` 是否稳定无关、不消费 RNG。（`sort_custom` 不保证稳定，故最后一级 id 兜底是必需的，
## 同 skeleton_lab/CONTRACT.md §命中飘字 那条已立的纪律。）
static func _act_order(state: Dictionary, ctx: Dictionary) -> Array:
	var actors: Array = []
	for uid in ctx["order"]:
		if _is_active(state, uid):
			actors.append(uid)
	actors.sort_custom(func(a, b):
		var sa: int = _eff_stat(state, ctx, a, "speed")
		var sb: int = _eff_stat(state, ctx, b, "speed")
		if sa != sb:
			return sa > sb
		var ra: int = act_order_side_rank(state, a)
		var rb: int = act_order_side_rank(state, b)
		if ra != rb:
			return ra < rb
		return a < b)
	return actors


# ---------- 单位出手 ----------

static func _take_turn(state: Dictionary, ctx: Dictionary, uid: String) -> Dictionary:
	# ST3 眩晕门：决策前查活跃 action_gate==skip 状态 → 跳决策/行动、emit stunned。tick 已在 _turn_start 计过
	# （仍计 tick），本门只跳「本单位这次行动」。注意 duration−− 于回合起始先行：故 duration 须 ≥2 才在 tick 后仍是
	# 成员而拦得住本回合（duration 1 于回合起始即到期移除，赶不上本行动）；连控时长定标归 ST4 内容/调参。
	if _is_stunned(state, ctx, uid):
		_ev(ctx, EV_STUNNED, {"actor": uid})
		return state
	var view := _build_view(state, uid, ctx)
	if view == null:
		return state
	var loadout_id: String = ctx["loadout_of"].get(uid, "")
	var loadout: LoadoutDef = ctx["loadouts"].get(loadout_id, null)
	if loadout == null:
		_ev(ctx, EV_IDLE, {"actor": uid, "detail": "无 loadout '%s'" % loadout_id})
		return state
	var decision: Dictionary = ActionExecutor.decide(view, loadout, ctx["skills"], ctx["immobilize"])
	if bool(ctx.get("spatial", false)):
		decision = _spatial_gate_decision(state, ctx, uid, decision)
		decision["target_ids"] = _canonical_spatial_targets(ctx, decision.get("target_ids", []))
	# 结构不变量②：每 Action 标注来源（source/row_id/slot_index）+ 保留 rule_fire trace。
	var decision_seq := _ev(ctx, EV_DECISION, {
		"actor": uid,
		"source": decision["source"],
		"row_id": decision["row_id"],
		"slot_index": decision["slot_index"],
		"skill_id": decision["skill_id"],
		"target_rule": decision["target_rule"],
		"target_ids": (decision["target_ids"] as Array).duplicate(),
		"rule_fire": decision["rule_fire"],
	})
	ctx["decision_seq"] = decision_seq
	return _resolve_decision(state, ctx, uid, decision)


static func _resolve_decision(state: Dictionary, ctx: Dictionary, uid: String, decision: Dictionary) -> Dictionary:
	var row: String = decision["row_id"]
	if row == ActionExecutor.ROW_BREAKOUT_FLEE:
		return _resolve_flee(state, ctx, uid)
	if row == "move":
		return _resolve_spatial_move(state, ctx, uid) if bool(ctx.get("spatial", false)) else _resolve_move(state, ctx, uid)
	if row == "idle":
		_ev(ctx, EV_IDLE, {"actor": uid})
		return state
	var skill_id: String = String(decision.get("skill_id", ""))
	var skill: SkillDef = ctx["skills"].get(skill_id, null) if not skill_id.is_empty() else null
	# P0-B #8b：action_type=="buff" 的招式走无伤 buff 路径（不进 S1-S13 命中/伤害管线）——终于把此前只
	# 加载校验、从未被执行器/结算读过的 SkillDef.action_type 接上真实语义（schema doc 早写好"供执行器
	# 优先级/stance 修饰用"，本 session 首次真正消费）。
	# Legacy v1 heal historically entered the attack pipeline.  Preserve that
	# report/RNG behavior exactly; only spatial admission (which requires a v2
	# SkillDef) gives heal the new non-damage technique semantics.
	if skill != null and (skill.action_type == "buff" \
			or (bool(ctx.get("spatial", false)) and skill.action_type == "heal")):
		return _resolve_buff_action(state, ctx, uid, decision, skill)
	return _resolve_attack_action(state, ctx, uid, decision)


## Resolve the declared move intent against the authored zone graph.
##
## A move is publishable only after the canonical reducer commits zone and both
## scalar cell leaves in one batch. Public setup arrays are normalized by the
## assembler at this combat-private boundary; the report event is appended only
## after the reducer result is reconciled, so no event-only position fiction is
## emitted.
static func _resolve_move(state: Dictionary, ctx: Dictionary, uid: String) -> Dictionary:
	var units: Dictionary = state.get("units", {})
	var arena: TacticalMapSpec = ctx.get("arena", null)
	if not units.has(uid) or arena == null:
		return state
	var actor: Dictionary = units[uid]
	var from_zone := String(actor.get("zone", ""))
	var from_cell: Array = _cell_array(actor.get("cell", {"x": 0, "y": 0}))
	var target := _nearest_live_enemy(units, uid, arena, from_zone)
	if target.is_empty():
		return state
	var target_u: Dictionary = units[target]
	var target_zone := String(target_u.get("zone", ""))
	var to_zone := _next_zone(arena, from_zone, target_zone)
	if to_zone.is_empty():
		return state
	var to_cell: Array = _valid_cell(arena, to_zone, target_u.get("cell", {"x": 0, "y": 0}))
	if to_cell.is_empty():
		return state
	# Probe all three scalar leaves before publishing any event so zone/cell cannot diverge.
	var cell_x_delta: WorldDelta = _d("set", ["units", uid, "cell", "x"], to_cell[0], "拓扑推进")
	var cell_y_delta: WorldDelta = _d("set", ["units", uid, "cell", "y"], to_cell[1], "拓扑推进")
	if cell_x_delta == null or cell_y_delta == null:
		return state
	var next := _apply(state, [cell_x_delta, cell_y_delta, _d("set", ["units", uid, "zone"], to_zone, "拓扑推进")])
	if next == state:
		return state
	_ev(ctx, EV_MOVE, {"movement_schema_version": MOVEMENT_PAYLOAD_SCHEMA_VERSION, "actor": uid, "from_zone": from_zone, "from_cell": from_cell,
		"to_zone": to_zone, "to_cell": to_cell})
	return next


## ActionExecutor remains the policy/slot authority. For a v2 board its legacy
## zone-range success is additionally gated by the authored cell graph. An
## out-of-footprint hostile choice becomes the existing move fallback; no skill
## condition or RNG is consulted by this gate.
static func _spatial_gate_decision(state: Dictionary, ctx: Dictionary, uid: String, decision: Dictionary) -> Dictionary:
	if ["move", "idle", ActionExecutor.ROW_BREAKOUT_FLEE].has(String(decision.get("row_id", ""))):
		return decision
	var skill_id := String(decision.get("skill_id", ""))
	var skill: SkillDef = ctx["skills"].get(skill_id, null) if not skill_id.is_empty() else null
	if skill != null and ["buff", "heal"].has(skill.action_type):
		return decision
	var attack_range := skill.attack_range if skill != null else 1
	var targets: Array = decision.get("target_ids", [])
	if not targets.is_empty() and _spatial_targets_in_range(state, ctx, uid, targets, attack_range):
		return decision
	var fallback := decision.duplicate(true)
	var trace: Array = (fallback.get("rule_fire", []) as Array).duplicate(true)
	if not trace.is_empty():
		var rejected: Dictionary = (trace.back() as Dictionary).duplicate(true)
		rejected["outcome"] = "skipped"
		rejected["reason"] = ActionExecutor.R_NO_LEGAL_TARGET
		rejected["detail"] = "空间战盘足迹不可及，降级为自动接近"
		trace[trace.size() - 1] = rejected
	trace.append({"row_id": "move", "slot_index": -1, "skill_id": "",
		"target_rule": "", "outcome": "fired", "reason": ActionExecutor.R_SELECTED,
		"detail": "空间战盘自动接近"})
	fallback["source"] = ActionExecutor.SRC_MOVE
	fallback["row_id"] = "move"
	fallback["slot_index"] = -1
	fallback["skill_id"] = ""
	fallback["target_rule"] = ""
	fallback["target_ids"] = []
	fallback["rule_fire"] = trace
	return fallback


static func _spatial_targets_in_range(state: Dictionary, ctx: Dictionary, actor_id: String, targets: Array, attack_range: int) -> bool:
	var arena: TacticalMapSpec = ctx["arena"]
	var units: Dictionary = state["units"]
	if not units.has(actor_id):
		return false
	var start := _unit_position(units[actor_id])
	for target_v in targets:
		var target := String(target_v)
		if not units.has(target) or not _is_active(state, target):
			return false
		var target_pos := _unit_position(units[target])
		var footprint_distance := _spatial_action_footprint_distance(start, target_pos, arena)
		if footprint_distance <= 0 or footprint_distance > attack_range:
			return false
	return true


## First-carrier action footprint: exact Manhattan distance inside one authored
## zone; a cross-zone action can cross exactly one explicitly authored portal
## edge.  Obstacles govern locomotion, not an undeclared line-of-sight system.
## This is intentionally not the movement planner and consumes no RNG.
static func _spatial_action_footprint_distance(start: Dictionary, target: Dictionary,
		arena: TacticalMapSpec) -> int:
	if String(start.get("zone", "")) == String(target.get("zone", "")):
		var start_cell: Array = start.get("cell", [])
		var target_cell: Array = target.get("cell", [])
		if start_cell.size() != 2 or target_cell.size() != 2:
			return -1
		return absi(int(start_cell[0]) - int(target_cell[0])) \
			+ absi(int(start_cell[1]) - int(target_cell[1]))
	return 1 if arena.positions_adjacent(start, target) else -1


static func _resolve_spatial_move(state: Dictionary, ctx: Dictionary, uid: String) -> Dictionary:
	var units: Dictionary = state.get("units", {})
	var arena: TacticalMapSpec = ctx.get("arena", null)
	if not units.has(uid) or arena == null:
		return state
	var start := _unit_position(units[uid])
	var occupied := _occupied_positions(units, uid)
	var selected_target := ""
	var selected_goals: Array = []
	var selected_path: Dictionary = {}
	var candidates := _canonical_spatial_contact_candidates(state, ctx, uid, occupied)
	if candidates.is_empty():
		_ev(ctx, EV_IDLE, {"actor": uid})
		return state
	selected_target = String(candidates[0]["target"])
	selected_goals = candidates[0]["goals"]
	selected_path = candidates[0]["path"]
	var contact_path: Dictionary = selected_path
	if int(selected_path["steps"]) <= 0:
		push_error("BattleSim: spatial basic_contact move requested while already in range")
		return state

	var decision_kind := "auto_move"
	var planned_use: Variant = null
	var active_ledger := _active_obstacle_use(state, uid)
	var actor: Dictionary = units[uid]
	var low_hp := _spatial_low_hp(int(actor["hp"]), int(actor["hp_max"]))
	var matching_active_cover: bool = not active_ledger.is_empty() \
			and String(active_ledger.get("use_kind", "")) == "cover" \
			and active_ledger.get("position", {}) == start
	if low_hp and not matching_active_cover:
		var standing_cover := arena.obstacle_use_at(start, "cover")
		if not standing_cover.is_empty():
			return _emit_obstacle_use(state, ctx, uid, standing_cover, start, "cover_acquire", int(ctx.get("decision_seq", -1)))
		var cover := _canonical_spatial_cover_candidate(arena, start, selected_goals,
				occupied, selected_path)
		if not cover.is_empty():
			selected_path = cover["path"]
			decision_kind = "cover_reposition"
			planned_use = {"key": String(cover["obstacle"]["key"]), "use_kind": "cover", "use_cell": cover["position"]}

	var planned: Array = selected_path["positions"]
	var executed: Array = [planned[0].duplicate(true), planned[1].duplicate(true)]
	# A cover detour has a fixed authored goal.  Re-running its counterfactual against
	# every ordinary contact goal would let an unrelated shorter contact square invent
	# an "avoided" obstacle that had no bearing on the declared cover path.
	var avoided_goals: Array = [planned.back()] if decision_kind == "cover_reposition" else selected_goals
	var avoided := _counterfactual_avoided(arena, start, avoided_goals, occupied, selected_path)
	if not _spatial_selection_certificate_valid(state, ctx, uid, selected_target,
			selected_goals, contact_path, decision_kind, planned_use, selected_path):
		push_error("BattleSim: refusing to publish a non-canonical spatial target/cover choice")
		ctx["spatial_error"] = "non-canonical spatial target/cover choice"
		return state
	if not _spatial_path_certificate_valid(arena, start, _unit_position(units[selected_target]),
			selected_goals, occupied, decision_kind, planned_use, selected_path, avoided):
		push_error("BattleSim: refusing to publish an invalid spatial path certificate")
		ctx["spatial_error"] = "invalid spatial path certificate"
		return state
	var path_seq := _ev(ctx, EV_PATH, {
		"decision_event_seq": int(ctx.get("decision_seq", -1)), "decision_kind": decision_kind,
		"actor": uid, "target_id": selected_target, "intended_action_kind": "basic_contact", "from": start,
		"goal_position": planned.back().duplicate(true), "planned_positions": _deep_positions(planned),
		"executed_positions": _deep_positions(executed), "total_cost": int(selected_path["total_cost"]),
		"executed_cost": arena.path_cost(executed), "steps": int(selected_path["steps"]), "executed_steps": 1,
		"obstacle_refs_avoided": avoided, "planned_obstacle_use": planned_use,
	})
	var destination: Dictionary = executed.back()
	var cell: Array = destination["cell"]
	var deltas: Array = [
		_d("set", ["units", uid, "cell", "x"], int(cell[0]), "空间自动接近"),
		_d("set", ["units", uid, "cell", "y"], int(cell[1]), "空间自动接近"),
		_d("set", ["units", uid, "zone"], String(destination["zone"]), "空间自动接近"),
	]
	if not active_ledger.is_empty():
		deltas.append_array(_clear_obstacle_use_deltas(uid, "空间移动使障碍利用失效"))
	var next := _apply(state, deltas)
	if next == state:
		return state
	_invalidate_spatial_contacts(ctx, uid)
	ctx["last_move_target"][uid] = selected_target
	var move_seq := _ev(ctx, EV_MOVE, {"movement_schema_version": SPATIAL_MOVEMENT_PAYLOAD_SCHEMA_VERSION,
		"decision_event_seq": int(ctx.get("decision_seq", -1)), "actor": uid, "from_zone": String(start["zone"]),
		"from_cell": (start["cell"] as Array).duplicate(), "to_zone": String(destination["zone"]),
		"to_cell": (destination["cell"] as Array).duplicate(), "path_event_seq": path_seq})
	if decision_kind == "cover_reposition" and destination == planned_use["use_cell"]:
		var obstacle := arena.obstacle_use_at(destination, "cover")
		next = _emit_obstacle_use(next, ctx, uid, obstacle, destination, "cover_reposition", move_seq)
	return next


static func _canonical_spatial_contact_candidates(state: Dictionary, ctx: Dictionary,
		uid: String, occupied: Dictionary) -> Array:
	var units: Dictionary = state.get("units", {})
	var arena: TacticalMapSpec = ctx.get("arena", null)
	if arena == null or not units.has(uid):
		return []
	var start := _unit_position(units[uid])
	var actor_side := String(units[uid]["side"])
	var candidates: Array = []
	for target_v in ctx.get("order", []):
		var target := String(target_v)
		if target == uid or not units.has(target) or not _is_active(state, target) \
				or String(units[target]["side"]) == actor_side:
			continue
		var target_pos := _unit_position(units[target])
		var without_target := occupied.duplicate()
		without_target.erase(arena.position_key(target_pos))
		var goals: Array = []
		for goal_v in arena.neighbors(target_pos, without_target):
			var goal: Dictionary = goal_v
			if not occupied.has(arena.position_key(goal)):
				goals.append(goal)
		var full_path := arena.best_path(start, goals, occupied)
		if not full_path.is_empty():
			candidates.append({"target": target, "goals": goals, "path": full_path})
	candidates.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if int(a["path"]["total_cost"]) != int(b["path"]["total_cost"]):
			return int(a["path"]["total_cost"]) < int(b["path"]["total_cost"])
		return String(a["target"]) < String(b["target"]))
	return candidates


static func _canonical_spatial_cover_candidate(arena: TacticalMapSpec, start: Dictionary,
		contact_goals: Array, occupied: Dictionary, normal_path: Dictionary) -> Dictionary:
	var candidates: Array = []
	for obstacle_v in arena.obstacles:
		var obstacle: Dictionary = obstacle_v
		if String(obstacle["use_kind"]) != "cover":
			continue
		for cell_v in obstacle["use_cells"]:
			var use_pos := {"zone": String(obstacle["zone"]), "cell": (cell_v as Array).duplicate()}
			if not contact_goals.has(use_pos) or occupied.has(arena.position_key(use_pos)):
				continue
			var cover_path := arena.best_path(start, [use_pos], occupied)
			if cover_path.is_empty() \
					or int(cover_path["total_cost"]) - int(normal_path["total_cost"]) > COVER_DETOUR_COST_MAX:
				continue
			candidates.append({"obstacle": obstacle, "path": cover_path, "position": use_pos})
	candidates.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var am: Dictionary = a["obstacle"]["modifiers"]
		var bm: Dictionary = b["obstacle"]["modifiers"]
		if int(am.get("evasion_bp", 0)) != int(bm.get("evasion_bp", 0)):
			return int(am.get("evasion_bp", 0)) > int(bm.get("evasion_bp", 0))
		if int(am.get("defense_flat", 0)) != int(bm.get("defense_flat", 0)):
			return int(am.get("defense_flat", 0)) > int(bm.get("defense_flat", 0))
		if int(a["path"]["total_cost"]) != int(b["path"]["total_cost"]):
			return int(a["path"]["total_cost"]) < int(b["path"]["total_cost"])
		if int(a["path"]["steps"]) != int(b["path"]["steps"]):
			return int(a["path"]["steps"]) < int(b["path"]["steps"])
		if String(a["obstacle"]["key"]) != String(b["obstacle"]["key"]):
			return String(a["obstacle"]["key"]) < String(b["obstacle"]["key"])
		return arena.position_key(a["position"]) < arena.position_key(b["position"]))
	return {} if candidates.is_empty() else candidates[0]


## Independent pre-publication selection certificate.  Recompute the target and
## cover choice from live canonical state so a legal-but-noncanonical local plan
## cannot be serialized merely because its edges and arithmetic are self-consistent.
static func _spatial_selection_certificate_valid(state: Dictionary, ctx: Dictionary,
		uid: String, selected_target: String, selected_goals: Array,
		contact_path: Dictionary, decision_kind: String, planned_use: Variant,
		selected_path: Dictionary) -> bool:
	var units: Dictionary = state.get("units", {})
	var arena: TacticalMapSpec = ctx.get("arena", null)
	if arena == null or not units.has(uid) or not units.has(selected_target):
		return false
	var occupied := _occupied_positions(units, uid)
	var candidates := _canonical_spatial_contact_candidates(state, ctx, uid, occupied)
	if candidates.is_empty():
		return false
	var expected: Dictionary = candidates[0]
	if String(expected["target"]) != selected_target or expected["goals"] != selected_goals \
			or expected["path"] != contact_path:
		return false
	var expected_kind := "auto_move"
	var expected_use: Variant = null
	var expected_path: Dictionary = contact_path
	var actor: Dictionary = units[uid]
	var start := _unit_position(actor)
	var active_ledger := _active_obstacle_use(state, uid)
	var low_hp := _spatial_low_hp(int(actor["hp"]), int(actor["hp_max"]))
	var matching_active_cover: bool = not active_ledger.is_empty() \
			and String(active_ledger.get("use_kind", "")) == "cover" \
			and active_ledger.get("position", {}) == start
	if low_hp and not matching_active_cover:
		# The zero-move cover_acquire branch is the canonical resolution and may
		# not be silently replaced with an otherwise legal movement certificate.
		if not arena.obstacle_use_at(start, "cover").is_empty():
			return false
		var cover := _canonical_spatial_cover_candidate(arena, start, selected_goals,
				occupied, contact_path)
		if not cover.is_empty():
			expected_kind = "cover_reposition"
			expected_path = cover["path"]
			expected_use = {"key": String(cover["obstacle"]["key"]), "use_kind": "cover",
				"use_cell": cover["position"]}
	return decision_kind == expected_kind and selected_path == expected_path \
			and planned_use == expected_use


## Producer-owned fail-closed certificate gate. The replay consumer deliberately
## never invokes a planner, so canonical planning and counterfactual obstacle
## truth are closed here before any path/move event or reducer mutation is made.
static func _spatial_path_certificate_valid(arena: TacticalMapSpec, start: Dictionary,
		target_position: Dictionary, contact_goals: Array, occupied: Dictionary,
		decision_kind: String, planned_use: Variant, path: Dictionary,
		avoided: Array) -> bool:
	if arena == null or not ["auto_move", "cover_reposition"].has(decision_kind) \
			or typeof(path.get("positions")) != TYPE_ARRAY \
			or typeof(path.get("total_cost")) != TYPE_INT or typeof(path.get("steps")) != TYPE_INT:
		return false
	var planned: Array = path["positions"]
	if arena.path_cost(planned) < 0:
		return false
	if planned.size() < 2 or planned[0] != start or not contact_goals.has(planned.back()) \
			or not arena.positions_adjacent(planned.back(), target_position) \
			or int(path["steps"]) != planned.size() - 1 \
			or int(path["total_cost"]) != arena.path_cost(planned):
		return false
	for index in range(planned.size()):
		var position: Dictionary = planned[index]
		if not arena.is_position(position) or arena.movement_cost(position) <= 0:
			return false
		if index > 0 and not arena.positions_adjacent(planned[index - 1], position):
			return false
		if index > 0 and occupied.has(arena.position_key(position)):
			return false
	if decision_kind == "auto_move":
		if planned_use != null:
			return false
	else:
		if typeof(planned_use) != TYPE_DICTIONARY:
			return false
		var use: Dictionary = planned_use
		if String(use.get("use_kind", "")) != "cover" or use.get("use_cell") != planned.back():
			return false
		var cover := arena.obstacle_use_at(planned.back(), "cover")
		if cover.is_empty() or String(cover["key"]) != String(use.get("key", "")):
			return false
	var canonical_goals: Array = [planned.back()] if decision_kind == "cover_reposition" else contact_goals
	var canonical_path := arena.best_path(start, canonical_goals, occupied)
	if canonical_path.is_empty() or path != canonical_path:
		return false
	var avoided_goals: Array = [planned.back()] if decision_kind == "cover_reposition" else contact_goals
	return avoided == _counterfactual_avoided(arena, start, avoided_goals, occupied, path)


static func _counterfactual_avoided(arena: TacticalMapSpec, start: Dictionary, goals: Array,
		occupied: Dictionary, actual_path: Dictionary) -> Array:
	var out: Array = []
	var actual_positions: Array = actual_path["positions"]
	for obstacle_v in arena.obstacles:
		var obstacle: Dictionary = obstacle_v
		var obstacle_pos := {"zone": String(obstacle["zone"]), "cell": (obstacle["cell"] as Array).duplicate()}
		if actual_positions.has(obstacle_pos):
			continue
		var counter := arena.best_path(start, goals, occupied, String(obstacle["key"]))
		if not counter.is_empty() and (int(counter["total_cost"]) < int(actual_path["total_cost"]) \
				or (int(counter["total_cost"]) == int(actual_path["total_cost"]) and int(counter["steps"]) < int(actual_path["steps"]))):
			out.append(String(obstacle["key"]))
	out.sort()
	return out


static func _nearest_live_enemy(units: Dictionary, actor_id: String, arena: TacticalMapSpec, from_zone: String) -> String:
	var side := String((units[actor_id] as Dictionary).get("side", ""))
	var distances := _zone_distances(arena, from_zone)
	var best := ""
	var best_distance := 1 << 30
	for candidate in units:
		if candidate == actor_id:
			continue
		var u: Dictionary = units[candidate]
		if String(u.get("side", "")) == side or int(u.get("hp", 0)) <= 0 or not bool(u.get("onfield", true)):
			continue
		var d := int(distances.get(String(u.get("zone", "")), -1))
		if d >= 0 and (d < best_distance or (d == best_distance and String(candidate) < best)):
			best = String(candidate)
			best_distance = d
	return best


static func _next_zone(arena: TacticalMapSpec, from_zone: String, target_zone: String) -> String:
	if from_zone == target_zone:
		return from_zone
	var start_dist := _zone_distances(arena, from_zone)
	var target_dist := _zone_distances(arena, target_zone)
	var total := int(start_dist.get(target_zone, -1))
	if total <= 0:
		return ""
	var options: Array = []
	for edge in arena.contact_edges:
		var next := String(edge["b"]) if String(edge["a"]) == from_zone else String(edge["a"]) if String(edge["b"]) == from_zone else ""
		if not next.is_empty() and int(target_dist.get(next, -1)) == total - 1:
			options.append(next)
	if options.is_empty():
		return ""
	options.sort()
	return String(options[0])


static func _zone_distances(arena: TacticalMapSpec, start: String) -> Dictionary:
	var distances: Dictionary = {start: 0}
	var queue: Array = [start]
	var index := 0
	while index < queue.size():
		var current := String(queue[index])
		index += 1
		for edge in arena.contact_edges:
			var next := String(edge["b"]) if String(edge["a"]) == current else String(edge["a"]) if String(edge["b"]) == current else ""
			if not next.is_empty() and not distances.has(next):
				distances[next] = int(distances[current]) + 1
				queue.append(next)
	return distances


static func _valid_cell(arena: TacticalMapSpec, zone_id: String, raw_cell: Variant) -> Array:
	var cell := _cell_array(raw_cell)
	if cell.is_empty():
		return []
	var width := 0
	var height := 0
	for zone in arena.zones:
		if String(zone["id"]) == zone_id:
			width = int(zone["width"])
			height = int(zone["height"])
			break
	if width <= 0 or height <= 0:
		return []
	return [clampi(int(cell[0]), 0, width - 1), clampi(int(cell[1]), 0, height - 1)]


static func _cell_array(raw_cell: Variant) -> Array:
	if typeof(raw_cell) == TYPE_DICTIONARY and raw_cell.has("x") and raw_cell.has("y") \
			and typeof(raw_cell["x"]) == TYPE_INT and typeof(raw_cell["y"]) == TYPE_INT:
		return [int(raw_cell["x"]), int(raw_cell["y"])]
	if typeof(raw_cell) == TYPE_ARRAY and raw_cell.size() == 2 \
			and typeof(raw_cell[0]) == TYPE_INT and typeof(raw_cell[1]) == TYPE_INT:
		return [int(raw_cell[0]), int(raw_cell[1])]
	return []


## 出招耗内力 + 进冷却（仅实招，攻击/buff 两路共用）。
static func _spend_qi_and_cooldown(state: Dictionary, uid: String, skill_id: String, skill: SkillDef) -> Dictionary:
	var setup_deltas: Array = []
	if skill != null:
		if skill.qi_cost > 0:
			var new_qi: int = QiModel.spend(_ustat(state, uid, "qi"), skill.qi_cost)
			setup_deltas.append(_d("set", ["units", uid, "qi"], new_qi, "出招耗内力"))
		if skill.cooldown > 0:
			setup_deltas.append(_d("set", ["units", uid, "cooldowns", skill_id], skill.cooldown, "招式进入冷却"))
	return _apply(state, setup_deltas)


## 出招/普攻：扣内力 + 进冷却，逐目标结算命中/伤害/效果（S1-S13 全流程，RESOLVE_STAGES）。
static func _resolve_attack_action(state: Dictionary, ctx: Dictionary, uid: String, decision: Dictionary) -> Dictionary:
	var skill_id: String = decision["skill_id"]
	var skill: SkillDef = ctx["skills"].get(skill_id, null) if not skill_id.is_empty() else null
	if bool(ctx.get("spatial", false)):
		ctx["active_technique_seq"] = _emit_spatial_technique(state, ctx, uid, decision, skill)
	state = _spend_qi_and_cooldown(state, uid, skill_id, skill)

	for tid in (decision["target_ids"] as Array):
		if not _ualive(state, tid):
			continue
		state = _resolve_hit(state, ctx, uid, tid, skill)
	ctx["active_technique_seq"] = -1
	return state


## **无伤 buff 出招**（P0-B #8b，解锁断言 #8 的『主动 buff 时序』案例）：扣内力+进冷却（同攻击路径）后
## 逐目标施加技能效果——**无命中掷骰、不进 RESOLVE_STAGES**（S1-S13 是伤害/命中结算的命名契约，buff
## 不是"乘性/回流"伤害机制，天然不该被该序列约束，同 flee/move/idle 早已不进该序列一样）。效果施加
## 复用 `_apply_one_effect`（被动系统已验证过的 chance 掷骰 + shield/apply_status/remove_status 分派），
## 保证主动 buff 与被动 buff 走同一套语义、零双重实现；`chance<10000` 时仍会消费一次 battle 流
## （与被动/攻击效果同一套端点约定，S0 铁则 2：新掷骰点必须条件守卫，本路径未新增无守卫的掷骰点）。
static func _resolve_buff_action(state: Dictionary, ctx: Dictionary, uid: String, decision: Dictionary, skill: SkillDef) -> Dictionary:
	var skill_id: String = decision["skill_id"]
	if bool(ctx.get("spatial", false)):
		ctx["active_technique_seq"] = _emit_spatial_technique(state, ctx, uid, decision, skill)
	state = _spend_qi_and_cooldown(state, uid, skill_id, skill)
	_ev(ctx, EV_BUFF_USED, {"actor": uid, "skill": skill_id})

	for tid in (decision["target_ids"] as Array):
		if not _ualive(state, tid):
			continue
		for eff in skill.effects:
			state = _apply_one_effect(state, ctx, tid, eff, "skill:" + skill_id)
	ctx["active_technique_seq"] = -1
	return state


static func _emit_spatial_technique(state: Dictionary, ctx: Dictionary, uid: String,
		decision: Dictionary, skill: SkillDef) -> int:
	var target_ids: Array = (decision.get("target_ids", []) as Array).duplicate()
	var contact_refs: Array = []
	var units: Dictionary = state["units"]
	for target_index in range(target_ids.size()):
		var target_v: Variant = target_ids[target_index]
		var target := String(target_v)
		if not units.has(target) or String(units[target]["side"]) == String(units[uid]["side"]):
			contact_refs.append(null)
			continue
		var actor_pos := _unit_position(units[uid])
		var target_pos := _unit_position(units[target])
		var key := uid + "\u001f" + target
		var latest: Dictionary = ctx["latest_contact"].get(key, {})
		var prior: Variant = null
		var reason := "initial_in_range"
		var latest_valid: bool = not latest.is_empty() and bool(latest.get("valid", false)) \
			and latest["actor_position"] == actor_pos and latest["target_position"] == target_pos \
			and _is_active(state, uid) and _is_active(state, target)
		if latest_valid:
			prior = int(latest["seq"])
			reason = "maintained_in_range"
		elif not latest.is_empty():
			prior = int(latest["seq"])
			reason = "reentered_range"
		elif String(ctx["last_move_target"].get(uid, "")) == target:
			reason = "entered_range"
		elif target_index > 0:
			reason = "aoe_covered"
		var range_value := _spatial_action_footprint_distance(actor_pos, target_pos,
			ctx["arena"] as TacticalMapSpec)
		if range_value <= 0:
			return -1
		var contact_seq := _ev(ctx, EV_CONTACT, {"decision_event_seq": int(ctx.get("decision_seq", -1)),
			"actor": uid, "target": target, "actor_position": actor_pos, "target_position": target_pos,
			"range": range_value, "reason": reason, "prior_contact_event_seq": prior})
		ctx["latest_contact"][key] = {"seq": contact_seq, "actor": uid, "target": target,
			"actor_position": actor_pos, "target_position": target_pos, "valid": true}
		contact_refs.append(contact_seq)
	ctx["last_move_target"].erase(uid)
	var action_kind := "basic_attack" if skill == null else "skill_attack" if skill.action_type == "attack" else skill.action_type
	var cue := BASIC_ATTACK_ANIMATION_CUE if skill == null else skill.animation_cue
	return _ev(ctx, EV_TECHNIQUE, {"decision_event_seq": int(ctx.get("decision_seq", -1)), "actor": uid,
		"action_kind": action_kind, "skill_id": null if skill == null else skill.id, "target_ids": target_ids,
		"contact_event_seqs": contact_refs, "animation_cue": cue})


## 一次攻击者→受击者的命中结算 = **DP2 §2.2 的 13 命名 stage**（契约锚点 = `RESOLVE_STAGES`）+ fold 骨架
## （§2.3）+ DamageResolution（§13）+ hp_loss/overkill 拆分（§12）。
##
## **落地历史**：S0 由 C7b 的 de-facto 顺序**行为零变**重构而来，判据 = §14 双跑等价（13 scenario ×
## seed 1..64 = **832 场**，比事件投影 + 终态 hash + battle 流 cursor 三件逐位相同，留档
## `reports/s0_equivalence.md`），**不是**六断言逐位不变（统计聚合证明不了行为零变——两个不同事件序列可以
## 给出相同胜率）。legacy path 与对拍 harness 已随 S0 收口删除（不留双路径债）；需复算证明 → checkout
## S0-a commit（该树内双路径 + harness 俱在）。
##
## 三条反直觉但已核实的点（**改本函数前必读**，最容易踩反 —— 每条都是 legacy 的既有行为）：
##   ① **snapshot 裁在 S2 `on_hit_taken` 之后**，不是之前——铁布衫本击起的盾/属性对本击生效（原实现就是
##      反应触发后才读 defense）。放前面 = 行为改变。
##   ② **`view` 沿用命中掷骰前那份**（函数开头建一次，pincer/surround 都读它）——不重建。几何只依赖
##      zone/side/hp>0，on_hit_taken 动不了，故 S3 求 pincer 与原实现在 S7 求逐位同值。
##   ③ **hp 写入仍是 `-post_shield`（可扣成负）、threat 仍用 `post_shield`**——`hp_loss` 只是派生解释量。
##      改任一个都动终态 hash（§12 明裁 threat 口径复议归 §7 尾，别顺手「修正」）。
static func _resolve_hit(state: Dictionary, ctx: Dictionary, attacker: String, defender: String, skill: SkillDef) -> Dictionary:
	var rs: RngStream = ctx["rs"]
	var view := _build_view(state, attacker, ctx)
	if view == null:
		return state

	# ---- S1 命中掷骰 ----
	var acc_mod: int = skill.accuracy_mod if skill != null else 0
	var hit_base: int = BASE_HIT_BP + acc_mod - _eff_stat(state, ctx, defender, "evasion") * EVASION_TO_BP
	hit_base += MobModifiers.surround_evasion_penalty(view, defender)        # 被围 → 受击方少闪避 → 命中升
	hit_base -= MobModifiers.suppression_accuracy_penalty(view, attacker)    # 攻击方被压制 → 命中降
	var evasion_cover := _active_obstacle_field(state, ctx, defender, "cover", "evasion_bp")
	var hit_bp := _cover_hit_bp(hit_base, int(evasion_cover.get("modifier", 0)))
	if not evasion_cover.is_empty():
		_emit_obstacle_effect(ctx, attacker, defender, defender, evasion_cover, "evasion_bp", hit_base, hit_bp)
	var roll: int = rs.next_int(1, BP_MAX)
	if roll > hit_bp:
		_ev(ctx, EV_MISS, {"actor": attacker, "target": defender, "skill": _skill_label(skill), "hit_bp": hit_bp, "roll": roll})
		return state

	# ---- S2 [命中] on_hit_taken：受击方被动反应（可起盾/施 status；其 effect chance 在此消费 battle 流）----
	state = _fire_unit_passive(state, ctx, defender, {"trigger": "on_hit_taken"})

	# ---- S3 冻结本击 modifier snapshot（此后本击内只读 snapshot，不再重读 state）----
	var snap: Dictionary = _damage_snapshot(state, ctx, attacker, defender, skill, view, hit_bp, roll)
	var attack_choke := _active_obstacle_field(state, ctx, attacker, "chokepoint", "attack_flat")
	if not attack_choke.is_empty():
		var base_attack := int(snap["eff_attack"])
		if base_attack > TacticalMapSpec.INT64_MAX - int(attack_choke["modifier"]):
			ctx["spatial_error"] = "spatial obstacle modifier overflow"
			return state
		snap["eff_attack"] = base_attack + int(attack_choke["modifier"])
		_emit_obstacle_effect(ctx, attacker, defender, attacker, attack_choke, "attack_flat", base_attack, int(snap["eff_attack"]))
	var defense_cover := _active_obstacle_field(state, ctx, defender, "cover", "defense_flat")
	if not defense_cover.is_empty():
		var base_flat := int(snap["flat_reduction"])
		if base_flat > TacticalMapSpec.INT64_MAX - int(defense_cover["modifier"]):
			ctx["spatial_error"] = "spatial obstacle modifier overflow"
			return state
		snap["flat_reduction"] = base_flat + int(defense_cover["modifier"])
		_emit_obstacle_effect(ctx, attacker, defender, defender, defense_cover, "defense_flat", base_flat, int(snap["flat_reduction"]))

	# ---- S4 守卫 crit roll（端点约定由 DamagePipeline.needs_crit_roll 单一权威；S0 恒 0 → 不掷 → 流零扰动）----
	var rolls: Dictionary = {"crit_roll": 0, "var_bp": 0}
	if DamagePipeline.needs_crit_roll(int(snap["crit_chance_bp"])):
		rolls["crit_roll"] = rs.next_int(1, BP_MAX)
	# S7 的 variance 掷骰：**按 stage 序在 crit 之后抽**（S5/S6 不消费 battle 流，故此处预抽与在 S7 抽等价，
	# 而纯函数不能持 rs）。抽取顺序 = RNG 流顺序，错了 cursor 就变。
	rolls["var_bp"] = rs.next_int(DAMAGE_VAR_MIN_BP, DAMAGE_VAR_MAX_BP)

	# ---- S5 raw → S6 fold → S7 variance/scale/pincer/floor → S8 DamageResolution（纯计算，零 state 写入）----
	var res: Dictionary = DamagePipeline.resolve(snap, rolls, _pipeline_consts())

	# ---- S9 immune 门（S4b，已接线——DamagePipeline 内部把 pre_shield 归零，此处只管落账+发信号）
	# → 护盾吸收 → hp_loss/overkill 落账 + threat ----
	var absorbed: int = int(res["absorbed"])
	var post_shield: int = int(res["post_shield"])
	var deltas: Array = []
	if absorbed > 0:
		deltas.append(_d("add", ["units", defender, "shield"], -absorbed, "护盾吸收"))
	deltas.append(_d("add", ["units", defender, "hp"], -post_shield, "受击"))
	if post_shield > 0:
		deltas.append(_accum_delta(state, ["units", defender, "threat_from"], attacker, post_shield, "威胁累积"))
	state = _apply(state, deltas)
	_ev(ctx, EV_HIT, {"actor": attacker, "target": defender, "skill": _skill_label(skill), "hit_bp": hit_bp, "roll": roll})
	# `to_hp` **保名但语义 = 过盾伤害、不是实际扣血**（§12 标 deprecated）：保名的硬理由是 §14 的稳定事件投影
	# 用旧字段集作比较基线，改名/删名会让等价证明失去可比基线。新增 hp_loss/overkill/damage_breakdown/crit
	# **不入投影**（铁则 7：新增解释层不是行为变化），也不进 canonical GameState（防 StateHash 被 trace 污染）。
	_ev(ctx, EV_DAMAGE, {
		"actor": attacker, "target": defender, "amount": int(res["pre_shield"]), "absorbed": absorbed,
		"to_hp": post_shield, "dmg_type": String(snap["dmg_type"]), "pincer_bp": int(snap["pincer_bp"]),
		"hp_loss": int(res["hp_loss"]), "overkill": int(res["overkill"]), "damage_breakdown": res["stages"],
		"crit": bool(res["crit"]),
		# S3 接线：lifesteal/qi_transfer 是 DamagePipeline 算出的原始量（未夹 hp_max/qi_max）——夹取后的实际
		# 落账见下方 S10 块；S0 全域 lifesteal_bp/qi_steal_bp 恒 0 时两者恒 0（行为零变）。
		"lifesteal": int(res["lifesteal"]), "qi_transfer": int(res["qi_transfer"]),
	})
	# S4b 接线：immune 门生效 → 额外 emit damage_immune（§6-3）。上方 EV_DAMAGE 已如实记录 amount/hp_loss
	# 皆为 0（DamagePipeline 内部级联归零的结果），本事件只是给 W1/分析层一个显式可过滤的信号。
	if bool(res["immune"]):
		_ev(ctx, EV_DAMAGE_IMMUNE, {"actor": attacker, "target": defender, "skill": _skill_label(skill)})

	# ---- S1 接线：命中为暴击 → 随即 emit on_crit_dealt（攻击方反应）----
	# S0 全域 crit_chance_bp 恒 0（无内容来源）→ res["crit"] 恒 false → 本块恒不执行 → 行为零变（铁则 2 的
	# 推论：被守卫掷骰门死死拦住的 crit==false 分支，连带它触发的一切下游也天然零扰动，无需额外证明）。
	if bool(res["crit"]):
		state = _fire_unit_passive(state, ctx, attacker, {"trigger": "on_crit_dealt"})

	# ---- S10 回流（lifesteal/qi_steal，S3 接线）/ S11 非递归副伤害（reflect，S4b 接线点）----
	# DamagePipeline 已算出原始量（lifesteal/qi_transfer，纯算术、不知道 attacker 当前资源值）；clamp 到
	# hp_max/qi_max 需要读 state，故落账在此（同 S9 absorbed/post_shield 的既定分工）。**不重读 state 算
	# 基数**——lifesteal/qi_transfer 早由冻结的 S3 snapshot 算定，这里只用 attacker 当前 hp/qi 当 clamp 上限，
	# 不违反「snapshot 后不重读」防自反馈的初衷（那条防的是基数被同一击放大，不是 clamp 上限）。defender 的
	# qi 扣减**不受 attacker 侧 qi_max 夹取影响**（对称转移里 defender 损失 = 完整 qi_transfer，attacker 到手
	# 多少是 attacker 自己的溢出问题，同「满血时吸血浪费」惯例）——`qi_transfer ≤ qi_before` 由 DamagePipeline
	# 的 `min(qi_before, drain)` 保证，故此处 defender qi 恒非负，无需额外 clamp。
	var lifesteal: int = int(res["lifesteal"])
	var qi_transfer: int = int(res["qi_transfer"])
	if lifesteal > 0 or qi_transfer > 0:
		var reflow_deltas: Array = []
		if lifesteal > 0:
			var heal: int = mini(lifesteal, maxi(_ustat(state, attacker, "hp_max") - _uhp(state, attacker), 0))
			if heal > 0:
				reflow_deltas.append(_d("add", ["units", attacker, "hp"], heal, "吸血回流"))
		if qi_transfer > 0:
			var qi_gain: int = mini(qi_transfer, maxi(_ustat(state, attacker, "qi_max") - _ustat(state, attacker, "qi"), 0))
			if qi_gain > 0:
				reflow_deltas.append(_d("add", ["units", attacker, "qi"], qi_gain, "吸气回流"))
			reflow_deltas.append(_d("add", ["units", defender, "qi"], -qi_transfer, "吸气回流"))
		state = _apply(state, reflow_deltas)

	# ---- S11 非递归副伤害（reflect，S4b 接线）----
	# DamagePipeline 已算出 reflected 的原始量（基数=hp_loss 的 bp 分成，纯算术）。**是否真正命中 attacker
	# 走 attacker 侧的 immune 门与护盾**（§10.3——否则免疫对反弹形同虚设）：`_eff_unit_bool` 读 attacker
	# 当前活跃状态（非冻结的 S3 快照——S3 快照只冻结了 defender 侧的 immune，attacker 侧需单独查）。
	# 命中则走与 S9 同构的 shield-absorb 流程，直接扣 attacker 的 shield/hp。**不递归**（reflected 伤害本身
	# 不再触发新一轮 reflect）、**不发 on_kill**（沿用 dot 无凶手归因先例，§6-4，防反弹流白嫖 on_kill 雪球
	# 心法）——即使反弹致死 attacker，也不在此发死亡事件/触发 on_kill；死亡由下一次 `_check_terminal`
	# （main loop 每个 `_take_turn` 后都会调用）统一判定，含同归于尽场景。
	var reflected: int = int(res["reflected"])
	if reflected > 0:
		if _eff_unit_bool(state, ctx, attacker, "immune"):
			_ev(ctx, EV_DAMAGE_IMMUNE, {"actor": defender, "target": attacker, "detail": "reflect"})
		else:
			var atk_shield: int = _ustat(state, attacker, "shield")
			var r_absorbed: int = mini(atk_shield, reflected)
			var r_post: int = reflected - r_absorbed
			var reflect_deltas: Array = []
			if r_absorbed > 0:
				reflect_deltas.append(_d("add", ["units", attacker, "shield"], -r_absorbed, "反弹护盾吸收"))
			reflect_deltas.append(_d("add", ["units", attacker, "hp"], -r_post, "反弹伤害"))
			state = _apply(state, reflect_deltas)
			_ev(ctx, EV_REFLECT, {"actor": defender, "target": attacker, "amount": reflected, "absorbed": r_absorbed, "hp_loss": r_post})

	# ---- S12 统一死亡判定（death / on_kill / on_hp_below；本函数只判 defender）----
	# **重读 state 而非用 res["death_candidates"]**：S11 接线后副伤害会改 hp，判死必须看落账后的真值；
	# death_candidates 是纯函数对主伤害的预测，供 S11 消费，不是判据。**attacker 若被 S11 反弹致死**：
	# 不在此处理（reflect 不发 on_kill/death 事件，见上）——由主循环下一次 `_check_terminal` 统一判定。
	if _uhp(state, defender) <= 0:
		_ev(ctx, EV_DEATH, {"actor": defender, "by": attacker})
		if bool(ctx.get("spatial", false)):
			_invalidate_spatial_contacts(ctx, defender)
			state = _clear_obstacle_use(state, defender, "死亡使障碍利用失效")
		state = _fire_unit_passive(state, ctx, attacker, {"trigger": "on_kill"})
	else:
		state = _fire_unit_passive(state, ctx, defender, {"trigger": "on_hp_below"})

	# ---- S13 招式非伤害效果（apply/remove_status、shield 施于受击目标）----
	if skill != null:
		for eff in skill.effects:
			state = _apply_one_effect(state, ctx, defender, eff, "skill:" + skill.id)
	return state


## S3：冻结本击 modifier snapshot（§2.2-2）。attacker 侧 eff_attack（+ S1/S2/S3 的 crit/pen/element/吸血）、
## defender 侧 eff_defense（+ S2/S4b 的 resists/taken/immune/reflect）。
## **为什么必须冻结**（不只是为了整洁）：S9 扣血后，S10/S11 若重读 state 会读到已扣血的 hp → **L-背水**
## （hp 派生攻击）会在同一击内被自己的掉血放大（吸血基数、反弹基数被同一击抬高）。冻结掐死这条自反馈，
## 且这是 DamageResolution 成为纯函数的前提。
static func _damage_snapshot(state: Dictionary, ctx: Dictionary, attacker: String, defender: String, skill: SkillDef, view: BattleView, hit_bp: int, roll: int) -> Dictionary:
	return {
		"attacker": attacker,
		"defender": defender,
		"skill_id": _skill_label(skill),
		"power": skill.power if skill != null else BASIC_ATTACK_POWER,
		"dmg_type": skill.damage_type if skill != null else "physical",
		"eff_attack": _eff_stat(state, ctx, attacker, "attack"),
		"eff_defense": _eff_stat(state, ctx, defender, "defense"),
		"shield": _ustat(state, defender, "shield"),
		"hp_before": _uhp(state, defender),
		"pincer_bp": MobModifiers.pincer_damage_bonus(view, attacker, defender),
		"hit_bp": hit_bp,
		"hit_roll": roll,
		# ---- S1 接线：暴击双载体求和（DP2 §10.1/§10.2）----
		# 有效值 = skill.<field>（本招固有，skill==null 普攻则中性 0）+ Σ 攻击方身上活跃 status 的 <field>
		# （build 授予，普攻同样继承）。crit_chance Σ 后 clamp[0,10000]（§10.3）；crit_mult 的聚合和不在此
		# clamp——`DamagePipeline.fold_factor_bp` 在暴击时才把 `CRIT_BASE_MULT_BP+Σdelta` clamp 到 [10000,100000]。
		"crit_chance_bp": clampi(_eff_attacker_field(state, ctx, attacker, skill, "crit_chance_mod_bp"), 0, BP_MAX),
		"crit_mult_delta_bp": _eff_attacker_field(state, ctx, attacker, skill, "crit_mult_mod_bp"),
		# ---- S2 接线：穿甲/抗性（DP2 §10.2/§10.3）----
		# armor_pen_flat：同 crit 的攻击方双载体求和（skill 固有 + Σ攻击方 status，只读 attacker 侧）；求和项
		# 本身非负（INT_FIELDS/`_opt_int` min=0）故无需额外 clamp。resist_bp：Σ 防御方身上活跃 status 的
		# `resists[element]`（element 取本招固有属性，普攻 skill==null 则中性 neutral，同 dmg_type 的
		# "physical" 硬编码惯例——element 是单载体字段，无 StatusDef 对应项）；不预 clamp，交给
		# `DamagePipeline.fold_factor_bp` 的 `[0,30000]` clamp（同 crit_mult_delta_bp 的既定处理）。
		"armor_pen_flat": _eff_attacker_field(state, ctx, attacker, skill, "armor_pen_flat"),
		"resist_bp": _eff_resist_field(state, ctx, defender, skill.element if skill != null else "neutral"),
		# ---- S3 接线：吸血/吸气双载体求和（DP2 §10.2/§10.3）----
		# 同 crit/pen 惯例：skill.<field>（本招固有，普攻则中性 0）+ Σ攻击方身上活跃 status 的 <field>（build
		# 授予，普攻同样继承）。qi_before：defender 冻结时刻的内力现值——S3 起才被 DamagePipeline 读取（qi_steal
		# 的封顶依据），S2 及之前恒 0 占位无消费者，读取不改变任何既有断言。
		"lifesteal_bp": _eff_attacker_field(state, ctx, attacker, skill, "lifesteal_bp"),
		"qi_steal_bp": _eff_attacker_field(state, ctx, attacker, skill, "qi_steal_bp"),
		"qi_before": _ustat(state, defender, "qi"),
		# ---- S4b 接线：防御侧语义包（DP2 §10.2/§16⑫）----
		# 四者均**单载体**（只 StatusDef，无 SkillDef 对应项——都是承伤方自身的固有特质），Σ 防御方身上活跃
		# status 的对应字段（`_eff_unit_field`/`_eff_unit_bool`，同 `_eff_resist_field` 叠层范式）。
		# damage_taken_mod_bp：不预 clamp，交给 `DamagePipeline.fold_factor_bp` 的 `[0,30000]` group clamp
		# （同 resist_bp/crit_mult_delta_bp 的既定处理）。flat_reduction/reflect_bp：求和项本身非负（loader
		# min=0）故无需额外 clamp。immune：跨状态 **OR**（任一活跃 status 声明 immune=true 即整体免疫）。
		"damage_dealt_delta_bp": 0,   # S1/S5：Σ `damage_dealt_mod_bp`（攻击侧字段，S4b 未接线，仍是 S0 中性占位）
		"damage_taken_delta_bp": _eff_unit_field(state, ctx, defender, "damage_taken_mod_bp"),
		"flat_reduction": _eff_unit_field(state, ctx, defender, "flat_reduction"),
		"immune": _eff_unit_bool(state, ctx, defender, "immune"),
		"reflect_bp": _eff_unit_field(state, ctx, defender, "reflect_bp"),
	}


## 攻击方字段的双载体求和（DP2 §10.1「双源相加」；S1 起用于 crit_chance/crit_mult_mod_bp，S2 起也用于
## armor_pen_flat——三者同属「攻击侧」字段，见 DP2 §3）——`skill.<field>`（本招固有）+ Σ 攻击方身上活跃
## status 的 `<field>`（build 授予；同 status 内 `stack_scaling==linear` 则 ×stacks，与 `_eff_stat` 的叠层
## 范式一致）。**只读 attacker 侧**：这些字段是攻击方的概率/倍率/穿透，与 defender 无关。
static func _eff_attacker_field(state: Dictionary, ctx: Dictionary, attacker: String, skill: SkillDef, field: String) -> int:
	var total: int = int(skill.get(field)) if skill != null else 0
	var u: Dictionary = state["units"][attacker]
	var defs: Dictionary = ctx["status_defs"]
	var stacks_map: Dictionary = u["status_stacks"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef == null:
			continue
		var m: int = int(sdef.get(field))
		if sdef.stack_scaling == "linear":
			m *= int(stacks_map.get(sid, StatusEffect.STACKS_DEFAULT))
		total += m
	return total


## S2：防御方 `resists[element]` 的求和（DP2 §10.2/§10.3）——**单载体**（只 StatusDef，无 SkillDef 对应项，
## 与 `_eff_attacker_field` 的双载体字段不同）。Σ 防御方身上活跃 status 的 `resists.get(element, 0)`（同
## `stack_scaling==linear` 则 ×stacks，同 `_eff_stat`/`_eff_attacker_field` 叠层范式）。**无基础值起点**
## （resists 的 identity 是 0，不像 `_eff_stat` 的属性有 raw unit stat 打底）；**不做非负夹取**——resist 是
## 有符号 delta（负值=弱点/易伤），夹取交给 `DamagePipeline.fold_factor_bp` 的 `[0,30000]` group clamp。
static func _eff_resist_field(state: Dictionary, ctx: Dictionary, defender: String, element: String) -> int:
	var total: int = 0
	var u: Dictionary = state["units"][defender]
	var defs: Dictionary = ctx["status_defs"]
	var stacks_map: Dictionary = u["status_stacks"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef == null:
			continue
		var m: int = int(sdef.resists.get(element, 0))
		if sdef.stack_scaling == "linear":
			m *= int(stacks_map.get(sid, StatusEffect.STACKS_DEFAULT))
		total += m
	return total


## S4b：任意单位 uid 身上单载体 int 字段的求和（DP2 §10.2/§16⑫）——`damage_taken_mod_bp`/`flat_reduction`/
## `reflect_bp` 共用。**通用到任意 uid**（不像 `_eff_attacker_field`/`_eff_resist_field` 那样固定「攻击方」/
## 「防御方」角色）：S3 冻结快照时以 defender 身份调用，S11 反弹结算时以 attacker 身份调用（读取「命中反弹
## 时 attacker 自身是否免疫」须是当时的最新值，不读冻结的 S3 快照——防御方快照与攻击方快照本就是两个不同
## 单位在不同角色下的查询，无「重读同一份 snapshot」的自反馈顾虑）。Σ uid 身上活跃 status 的 `<field>`
## （`stack_scaling==linear` 则 ×stacks，同 `_eff_resist_field` 叠层范式）；无基础值起点（identity 0）。
static func _eff_unit_field(state: Dictionary, ctx: Dictionary, uid: String, field: String) -> int:
	var total: int = 0
	var u: Dictionary = state["units"][uid]
	var defs: Dictionary = ctx["status_defs"]
	var stacks_map: Dictionary = u["status_stacks"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef == null:
			continue
		var m: int = int(sdef.get(field))
		if sdef.stack_scaling == "linear":
			m *= int(stacks_map.get(sid, StatusEffect.STACKS_DEFAULT))
		total += m
	return total


## S4b：任意单位 uid 身上单载体 bool 字段的跨状态 **OR**（`immune` 专用——任一活跃 status 声明为真即整体为真，
## 布尔字段无「叠层放大」语义，故不随 `stack_scaling` 缩放，与 `_eff_unit_field` 的求和范式不同）。
static func _eff_unit_bool(state: Dictionary, ctx: Dictionary, uid: String, field: String) -> bool:
	var u: Dictionary = state["units"][uid]
	var defs: Dictionary = ctx["status_defs"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef != null and bool(sdef.get(field)):
			return true
	return false


## 管线常量旋钮（C8 参数扫描的旋钮，常量家在 BattleSim）→ 显式喂给纯函数，不让它另持一份。
static func _pipeline_consts() -> Dictionary:
	return {
		"min_damage": MIN_DAMAGE,
		"scale_bp": DAMAGE_SCALE_BP,
		"internal_defense_div": INTERNAL_DEFENSE_DIV,
	}


## breakout 撤离：累积脱离值（EscapeModel），达阈值由 _check_terminal 判 result=escape。
static func _resolve_flee(state: Dictionary, ctx: Dictionary, uid: String) -> Dictionary:
	var thr: int = _ustat(state, uid, "escape_threshold")
	var next_prog: int = EscapeModel.accrue(_ustat(state, uid, "escape_progress"), ESCAPE_GAIN, thr)
	state = _apply(state, [_d("set", ["units", uid, "escape_progress"], next_prog, "向 exit 累积脱离值")])
	_ev(ctx, EV_ESCAPE_PROGRESS, {"actor": uid, "progress": next_prog, "threshold": thr})
	return state


# ---------- 被动反应（PassiveResolver）----------

static func _fire_event_passives(state: Dictionary, ctx: Dictionary, trigger: String) -> Dictionary:
	for uid in ctx["order"]:
		if _is_active(state, uid):
			state = _fire_unit_passive(state, ctx, uid, {"trigger": trigger})
	return state


## 为 uid 就一个触发事件求值被动，发动则落账预算 + 施加效果。
static func _fire_unit_passive(state: Dictionary, ctx: Dictionary, uid: String, event: Dictionary) -> Dictionary:
	var loadout_id: String = ctx["loadout_of"].get(uid, "")
	var loadout: LoadoutDef = ctx["loadouts"].get(loadout_id, null)
	if loadout == null or loadout.passive_id.is_empty():
		return state
	var view := _build_view(state, uid, ctx)
	if view == null:
		return state
	var reaction: Dictionary = PassiveResolver.react(view, loadout, ctx["mindlaws"], event)
	if not bool(reaction["fired"]):
		return state
	# 预算落账（charges_spent[passive_id] +1）+ 效果施加（施加/掷骰在此，C4 只算不施加的收口）。
	state = _apply(state, [_accum_delta(state, ["units", uid, "charges_spent"], loadout.passive_id, 1, "被动反应预算消耗")])
	_ev(ctx, EV_PASSIVE, {"actor": uid, "passive": loadout.passive_id, "event": event.get("trigger", ""), "fired": true})
	_ev(ctx, EV_REACTION_CHARGE, {"actor": uid, "passive": loadout.passive_id})
	for eff in (reaction["effects"] as Array):
		state = _apply_one_effect(state, ctx, uid, eff, "passive:" + loadout.passive_id)
	return state


# ---------- 效果施加（招式 + 被动共用；chance 掷骰在此）----------

static func _apply_one_effect(state: Dictionary, ctx: Dictionary, target: String, eff: Dictionary, source: String) -> Dictionary:
	var etype: String = eff.get("type", "")
	if etype == "damage" or etype == "move_self" or etype == "move_target":
		return state                                              # 伤害由主结算处理；T1 无格移动
	var chance: int = int(eff.get("chance", BP_MAX))
	if chance < BP_MAX:
		if (ctx["rs"] as RngStream).next_int(1, BP_MAX) > chance:
			return state                                          # 效果未触发（chance 掷骰失败）
	match etype:
		"shield":
			var amt: int = int(eff.get("amount", 0))
			if amt > 0:
				state = _apply(state, [_d("add", ["units", target, "shield"], amt, source)])
				_ev(ctx, EV_SHIELD, {"actor": target, "amount": amt, "source": source})
		"apply_status":
			var sid: String = eff.get("status", "")
			if not sid.is_empty():
				var eff_stacks: int = int(eff.get("stacks", StatusEffect.STACKS_DEFAULT))
				var eff_dur: int = int(eff.get("duration", StatusEffect.DURATION_PERMANENT))
				state = _apply_status_instance(state, ctx, target, sid, eff_stacks, eff_dur, source)
		"remove_status":
			var sid2: String = eff.get("status", "")
			if not sid2.is_empty() and _has_status(state, target, sid2):
				state = _apply(state, [
					_d("remove", ["units", target, "statuses"], sid2, source),
					_d("set", ["units", target, "status_durations", sid2], 0, source),
					_d("set", ["units", target, "status_stacks", sid2], 0, source),
				])
				_ev(ctx, EV_STATUS_REMOVED, {"actor": target, "status": sid2, "source": source})
	return state


## 附着一份 status 实例（ST2）：按 StatusDef.stack_rule 合并叠层。新附着 = append 成员 id + set duration/stacks
## （初始 stacks 夹 max_stacks）+ 发 status_applied + 触发 on_status_gained 被动（仅新附着，避免重复施加双计）。
## 已在身 = 按 stack_rule 合并：refresh_duration 刷 duration（层不变）/ add_stacks 加层（夹 max_stacks，时长不变）/
## both 两者。缺 StatusDef（内容错）→ fail-loud 后降级 refresh 单实例（保成员 id 不丢）。
static func _apply_status_instance(state: Dictionary, ctx: Dictionary, target: String, sid: String, eff_stacks: int, eff_dur: int, source: String) -> Dictionary:
	var sdef: StatusDef = (ctx["status_defs"] as Dictionary).get(sid, null)
	var max_stacks: int = sdef.max_stacks if sdef != null else eff_stacks
	var stack_rule: String = sdef.stack_rule if sdef != null else StatusDef.STACK_RULES[0]  # refresh_duration
	if sdef == null:
		push_error("BattleSim: apply_status 无 StatusDef '%s'（内容缺失），降级为 refresh 单实例" % sid)

	# S4b：控制韧性门（DP2 §9-5，韧性条形态定案——S4a boss probe 数据支持，见 STATUS）。只对硬控生效
	# （`action_gate=="skip"` 或 `immobilize`）；target 身上无激活 `control_toughness` 状态（现所有真实
	# 内容与既有测试的常态）时 `_find_control_toughness_status` 恒返回空串 → 本段整段跳过 = 零行为改变。
	# 每次硬控施加**尝试**（无论最终是否放行）都先记一笔破韧值（`+gain_per_attempt`，复用该韧性状态自身的
	# `status_stacks[toughness_sid]`）；累计 `>= threshold` 才真正放行（满 `eff_dur`）并清零，否则本次施加
	# 被整段拦下（不进 statuses、不改 stacks/duration，改发 `status_resisted`）——**不削减 duration**（与
	# S4a 探针的「削减」策略不同，韧性条形态是纯粹的「过 or 不过」二元门，削减语义随 S4a 钩子一并作废）。
	if sdef != null and (sdef.action_gate == "skip" or sdef.immobilize):
		var toughness_sid: String = _find_control_toughness_status(state, ctx, target)
		if not toughness_sid.is_empty():
			var tdef: StatusDef = (ctx["status_defs"] as Dictionary)[toughness_sid]
			var cfg: Dictionary = tdef.control_toughness
			var cur_meter: int = int((state["units"][target]["status_stacks"] as Dictionary).get(toughness_sid, 0))
			var new_meter: int = cur_meter + int(cfg["gain_per_attempt"])
			if new_meter >= int(cfg["threshold"]):
				state = _apply(state, [_d("set", ["units", target, "status_stacks", toughness_sid], 0, "控制韧性触发清零")])
			else:
				state = _apply(state, [_d("set", ["units", target, "status_stacks", toughness_sid], new_meter, "控制韧性积攒")])
				_ev(ctx, EV_STATUS_RESISTED, {"actor": target, "status": sid, "source": source, "toughness": toughness_sid, "meter": new_meter, "threshold": int(cfg["threshold"])})
				return state

	if _has_status(state, target, sid):
		var u: Dictionary = state["units"][target]
		var cur_stacks: int = int((u["status_stacks"] as Dictionary).get(sid, StatusEffect.STACKS_DEFAULT))
		var cur_dur: int = int((u["status_durations"] as Dictionary).get(sid, eff_dur))
		var new_stacks: int = cur_stacks
		var new_dur: int = cur_dur
		if stack_rule == "add_stacks" or stack_rule == "both":
			new_stacks = min(cur_stacks + eff_stacks, max_stacks)
		if stack_rule == "refresh_duration" or stack_rule == "both":
			new_dur = eff_dur
		var deltas: Array = []
		if new_stacks != cur_stacks:
			deltas.append(_d("set", ["units", target, "status_stacks", sid], new_stacks, source))
		if new_dur != cur_dur:
			deltas.append(_d("set", ["units", target, "status_durations", sid], new_dur, source))
		state = _apply(state, deltas)
		_ev(ctx, EV_STATUS_APPLIED, {"actor": target, "status": sid, "source": source, "stacks": new_stacks, "duration": new_dur, "merged": true})
		return state

	var init_stacks: int = min(eff_stacks, max_stacks)
	state = _apply(state, [
		_d("append", ["units", target, "statuses"], sid, source),
		_d("set", ["units", target, "status_durations", sid], eff_dur, source),
		_d("set", ["units", target, "status_stacks", sid], init_stacks, source),
	])
	_ev(ctx, EV_STATUS_APPLIED, {"actor": target, "status": sid, "source": source, "stacks": init_stacks, "duration": eff_dur, "merged": false})
	return _fire_unit_passive(state, ctx, target, {"trigger": "on_status_gained", "status": sid})


## S4b：uid 身上第一个「已激活」（`control_toughness.threshold>0`）状态的 id，供控制韧性门查其破韧参数与
## 计数所属槽位（`status_stacks[该id]`）。**v1 限制：同一单位同时只应有一个激活的 control_toughness 状态**
## （多个同时激活时行为未定义——本函数取按 `statuses` 数组序扫到的第一个；内容作者自律，不做多状态归并，
## 见 `StatusDef.control_toughness` 字段头注释）。无激活状态 → 空字符串。
static func _find_control_toughness_status(state: Dictionary, ctx: Dictionary, uid: String) -> String:
	var u: Dictionary = state["units"][uid]
	var defs: Dictionary = ctx["status_defs"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef != null and int(sdef.control_toughness.get("threshold", 0)) > 0:
			return sid
	return ""


# ---------- 胜负判定 ----------

static func _check_terminal(state: Dictionary, ctx: Dictionary) -> Dictionary:
	if not String(state["result"]).is_empty():
		return state
	if bool(ctx.get("spatial", false)):
		for clear_uid_v in ctx["order"]:
			var clear_uid := String(clear_uid_v)
			var clear_unit: Dictionary = state["units"][clear_uid]
			if int(clear_unit["hp"]) <= 0 or not bool(clear_unit["onfield"]):
				_invalidate_spatial_contacts(ctx, clear_uid)
				if not _active_obstacle_use(state, clear_uid).is_empty():
					state = _clear_obstacle_use(state, clear_uid, "死亡或离场使障碍利用失效")
	var players_alive: int = 0
	var enemies_alive: int = 0
	var escaped: String = ""
	for uid in ctx["order"]:
		var u: Dictionary = state["units"][uid]
		var alive: bool = int(u["hp"]) > 0
		if u["side"] == "player":
			if alive:
				players_alive += 1
				if int(u["escape_progress"]) >= int(u["escape_threshold"]):
					escaped = uid
		elif alive:
			enemies_alive += 1
	if players_alive == 0:
		return _set_result(state, ctx, RESULT_LOSE)
	if not escaped.is_empty():
		if bool(ctx.get("spatial", false)):
			_invalidate_spatial_contacts(ctx, escaped)
			if not _active_obstacle_use(state, escaped).is_empty():
				state = _clear_obstacle_use(state, escaped, "离场使障碍利用失效")
			state = _apply(state, [_d("set", ["units", escaped, "onfield"], false, "脱离战盘")])
		_ev(ctx, EV_ESCAPE, {"actor": escaped})
		return _set_result(state, ctx, RESULT_ESCAPE)
	if enemies_alive == 0:
		return _set_result(state, ctx, RESULT_WIN)
	return state


static func _set_result(state: Dictionary, ctx: Dictionary, result: String) -> Dictionary:
	state = _apply(state, [_d("set", ["result"], result, "胜负判定")])
	_ev(ctx, EV_RESULT, {"result": result, "turn": ctx.get("turn", 0)})
	return state


# ---------- BattleReport 构造 ----------

static func _build_report(setup: EncounterSetup, seed: int, state: Dictionary, ctx: Dictionary) -> Dictionary:
	if not String(ctx.get("spatial_error", "")).is_empty():
		return _error_report(String(ctx["spatial_error"]), SPATIAL_REPORT_SCHEMA_VERSION)
	var survivors: Dictionary = {"player": 0, "enemy": 0}
	var casualties: Dictionary = {"player": 0, "enemy": 0}
	for uid in ctx["order"]:
		var u: Dictionary = state["units"][uid]
		var side: String = u["side"]
		if int(u["hp"]) > 0:
			survivors[side] = int(survivors[side]) + 1
		else:
			casualties[side] = int(casualties[side]) + 1
	var result: String = state["result"]
	var summary: Dictionary = {
		"result": result,
		"turns": int(state["turn"]),
		"objective": setup.objective,
		"objective_result": _objective_result(setup, result),
		"doctrine_used": setup.doctrine,
		"survivors": survivors,
		"casualties": casualties,
		"key_events": _key_events(ctx["events"]),
	}
	var report := {
		"schema_version": SPATIAL_REPORT_SCHEMA_VERSION if bool(ctx.get("spatial", false)) else REPORT_SCHEMA_VERSION,
		"encounter_id": setup.id,
		"topology_id": setup.topology_id,
		"seed": seed,
		"result": result,
		"turns": int(state["turn"]),
		"objective_result": summary["objective_result"],
		"final_state_hash": StateHash.of(state),
		"summary": summary,
		"outcome": _build_outcome(setup, state, ctx, result, String(summary["objective_result"])),
		"events": ctx["events"],
		"final_state": state,
	}
	if bool(ctx.get("spatial", false)) and not _spatial_report_authored_certificate_valid(
			setup, ctx.get("arena", null), ctx.get("loadouts", {}), ctx.get("skills", {}),
			ctx.get("mindlaws", {}), ctx.get("events", [])):
		return _error_report("spatial report failed its authored setup/skill certificate",
			SPATIAL_REPORT_SCHEMA_VERSION)
	return report


## Combat-owned certificate for facts the pure `(report, arena)` renderer cannot
## authoritatively recover: setup wave/start/declaration order and SkillDef
## action/range/cue semantics.  This runs before a v3 report leaves BattleSim.
static func _spatial_report_authored_certificate_valid(setup: EncounterSetup,
		arena: TacticalMapSpec, loadouts: Dictionary, skills: Dictionary, mindlaws: Dictionary,
		events: Array) -> bool:
	if setup == null or arena == null or arena.schema_version != TacticalMapSpec.SCHEMA_VERSION:
		return false
	var authored: Dictionary = {}
	var reserve_order: Array = []
	var wave_zero: Dictionary = {}
	for declaration_index in range(setup.units.size()):
		var raw: Dictionary = setup.units[declaration_index]
		var uid := String(raw.get("id", ""))
		var side := String(raw.get("side", ""))
		var wave := int(raw.get("wave", 0))
		var cell_v: Variant = raw.get("cell", [])
		var loadout_id := String(raw.get("loadout_id", ""))
		var loadout: LoadoutDef = loadouts.get(loadout_id, null)
		var character: Dictionary = raw.get("character", {})
		var stats: Dictionary = character.get("stats", {})
		var hp_start := int(stats.get("hp", 0))
		if uid.is_empty() or authored.has(uid) or not ["player", "enemy"].has(side) \
				or typeof(cell_v) != TYPE_ARRAY or (cell_v as Array).size() != 2 \
				or loadout == null or hp_start <= 0:
			return false
		var start := {"zone": String(raw.get("zone", "")),
			"cell": [int((cell_v as Array)[0]), int((cell_v as Array)[1])]}
		if not arena.is_position(start) or arena.movement_cost(start) <= 0:
			return false
		authored[uid] = {"side": side, "wave": wave, "start": start,
			"passive": loadout.passive_id,
			"rank": declaration_index, "hp_start": hp_start}
		if wave == 0:
			wave_zero[uid] = true
		else:
			if side != "enemy":
				return false
			reserve_order.append({"uid": uid, "wave": wave, "rank": declaration_index})
	reserve_order.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a["wave"]) < int(b["wave"]) if int(a["wave"]) != int(b["wave"]) \
			else int(a["rank"]) < int(b["rank"]))
	var band_by_side: Dictionary = {}
	for band_index in range(arena.deployment_bands.size()):
		band_by_side[String(arena.deployment_bands[band_index]["side"])] = band_index

	var initialized: Dictionary = {}
	var live_positions: Dictionary = {}
	var occupied: Dictionary = {}
	var live_hp: Dictionary = {}
	var decisions: Dictionary = {}
	var contacts: Dictionary = {}
	var latest_contacts: Dictionary = {}
	var contact_by_binding: Dictionary = {}
	var consumed_contacts: Dictionary = {}
	var techniques: Dictionary = {}
	var passive_events: Dictionary = {}
	var passive_uses: Dictionary = {}
	var active_passive: Dictionary = {}
	var effect_uses: Dictionary = {}
	var active_technique_seq := -1
	var saw_decision := false
	for index in range(events.size()):
		if typeof(events[index]) != TYPE_DICTIONARY:
			return false
		var event: Dictionary = events[index]
		if typeof(event.get("seq")) != TYPE_INT or int(event["seq"]) != index:
			return false
		var kind := String(event.get("type", ""))
		if [EV_DECISION, EV_TURN_START, EV_RESULT].has(kind):
			active_technique_seq = -1
		if event.has("technique_event_seq"):
			var technique_ref := int(event.get("technique_event_seq", -1))
			if technique_ref != active_technique_seq or not techniques.has(technique_ref) \
					or int(event.get("turn", -1)) \
						!= int(((techniques[technique_ref] as Dictionary)["event"] as Dictionary).get("turn", -2)):
				return false
		if not active_passive.is_empty() \
				and not _spatial_authored_event_matches_passive_run(event, active_passive):
			active_passive.clear()
		if [EV_SHIELD, EV_STATUS_APPLIED, EV_STATUS_RESISTED, EV_STATUS_REMOVED].has(kind) \
				and not _spatial_authored_effect_event_valid(event, techniques,
					active_passive, effect_uses):
			return false
		match kind:
			EV_DEPLOY:
				var uid := String(event.get("unit_id", ""))
				if saw_decision or not authored.has(uid) or initialized.has(uid):
					return false
				var expected: Dictionary = authored[uid]
				if int(expected["wave"]) != 0 or String(event.get("side", "")) != String(expected["side"]) \
						or event.get("position") != expected["start"] \
						or int(event.get("deployment_band_index", -1)) != int(band_by_side.get(expected["side"], -1)):
					return false
				var start: Dictionary = (expected["start"] as Dictionary).duplicate(true)
				var start_key := arena.position_key(start)
				if occupied.has(start_key):
					return false
				initialized[uid] = true
				live_positions[uid] = start
				occupied[start_key] = uid
				live_hp[uid] = int(expected["hp_start"])
			EV_DECISION:
				for wave_uid_v in wave_zero:
					if not initialized.has(String(wave_uid_v)):
						return false
				saw_decision = true
				decisions[index] = event
			EV_REINFORCE:
				var uid := String(event.get("actor", ""))
				if not authored.has(uid) or initialized.has(uid):
					return false
				var expected: Dictionary = authored[uid]
				if int(expected["wave"]) <= 0 or int(event.get("wave", 0)) != int(expected["wave"]) \
						or String(event.get("zone", "")) != String((expected["start"] as Dictionary)["zone"]) \
						or event.get("position") != expected["start"]:
					return false
				for reserve_v in reserve_order:
					var reserve: Dictionary = reserve_v
					if String(reserve["uid"]) == uid:
						break
					if not initialized.has(String(reserve["uid"])):
						return false
				var start: Dictionary = (expected["start"] as Dictionary).duplicate(true)
				var start_key := arena.position_key(start)
				if occupied.has(start_key):
					return false
				initialized[uid] = true
				live_positions[uid] = start
				occupied[start_key] = uid
				live_hp[uid] = int(expected["hp_start"])
			EV_MOVE:
				var actor := String(event.get("actor", ""))
				var from := {"zone": String(event.get("from_zone", "")),
					"cell": _cell_array(event.get("from_cell", []))}
				var to := {"zone": String(event.get("to_zone", "")),
					"cell": _cell_array(event.get("to_cell", []))}
				if not live_positions.has(actor) or from["cell"].is_empty() or to["cell"].is_empty() \
						or live_positions[actor] != from or not arena.positions_adjacent(from, to) \
						or String(occupied.get(arena.position_key(from), "")) != actor \
						or occupied.has(arena.position_key(to)):
					return false
				occupied.erase(arena.position_key(from))
				occupied[arena.position_key(to)] = actor
				live_positions[actor] = to
				_invalidate_spatial_certificate_contacts(latest_contacts, actor)
			EV_CONTACT:
				var actor := String(event.get("actor", ""))
				var target := String(event.get("target", ""))
				var decision_seq := int(event.get("decision_event_seq", -1))
				if not initialized.has(actor) or not initialized.has(target) or actor == target \
						or not decisions.has(decision_seq) \
						or String((decisions[decision_seq] as Dictionary).get("actor", "")) != actor \
						or String((authored[actor] as Dictionary)["side"]) \
							== String((authored[target] as Dictionary)["side"]) \
						or int(live_hp.get(actor, 0)) <= 0 or int(live_hp.get(target, 0)) <= 0 \
						or not live_positions.has(actor) or not live_positions.has(target) \
						or event.get("actor_position") != live_positions[actor] \
						or event.get("target_position") != live_positions[target] \
						or String(occupied.get(arena.position_key(live_positions[actor]), "")) != actor \
						or String(occupied.get(arena.position_key(live_positions[target]), "")) != target:
					return false
				var distance := _spatial_action_footprint_distance(
					event.get("actor_position", {}), event.get("target_position", {}), arena)
				if distance <= 0 or int(event.get("range", -1)) != distance:
					return false
				var binding_key := "%d\u001f%s\u001f%s" % [decision_seq, actor, target]
				if contact_by_binding.has(binding_key):
					return false
				var normalized := event.duplicate(true)
				normalized["decision"] = decision_seq
				normalized["valid"] = true
				contacts[index] = normalized
				latest_contacts[actor + "\u001f" + target] = normalized
				contact_by_binding[binding_key] = index
			EV_TECHNIQUE:
				var actor := String(event.get("actor", ""))
				var decision_seq := int(event.get("decision_event_seq", -1))
				if not authored.has(actor) or not decisions.has(decision_seq):
					return false
				var decision: Dictionary = decisions[decision_seq]
				if String(decision.get("actor", "")) != actor \
						or decision.get("target_ids") != event.get("target_ids"):
					return false
				var skill_id_v: Variant = event.get("skill_id")
				var expected_kind := "basic_attack"
				var expected_cue := BASIC_ATTACK_ANIMATION_CUE
				var authored_range := 1
				var authored_skill: SkillDef = null
				if skill_id_v != null:
					if typeof(skill_id_v) != TYPE_STRING or not skills.has(String(skill_id_v)):
						return false
					var skill: SkillDef = skills[String(skill_id_v)]
					if skill == null:
						return false
					authored_skill = skill
					expected_kind = "skill_attack" if skill.action_type == "attack" else skill.action_type
					expected_cue = skill.animation_cue
					authored_range = skill.attack_range
				if String(event.get("action_kind", "")) != expected_kind \
						or String(event.get("animation_cue", "")) != expected_cue:
					return false
				var targets_v: Variant = event.get("target_ids")
				var refs_v: Variant = event.get("contact_event_seqs")
				if typeof(targets_v) != TYPE_ARRAY or typeof(refs_v) != TYPE_ARRAY \
						or (targets_v as Array).size() != (refs_v as Array).size():
					return false
				var contact_refs_to_consume: Array = []
				for target_index in range((targets_v as Array).size()):
					var target := String((targets_v as Array)[target_index])
					if not authored.has(target):
						return false
					var hostile := String((authored[target] as Dictionary)["side"]) \
							!= String((authored[actor] as Dictionary)["side"])
					var contact_ref: Variant = (refs_v as Array)[target_index]
					if not hostile:
						if contact_ref != null:
							return false
						continue
					if typeof(contact_ref) != TYPE_INT or not contacts.has(int(contact_ref)) \
							or consumed_contacts.has(int(contact_ref)):
						return false
					var contact: Dictionary = contacts[int(contact_ref)]
					var latest: Dictionary = latest_contacts.get(actor + "\u001f" + target, {})
					var distance := _spatial_action_footprint_distance(
							contact.get("actor_position", {}), contact.get("target_position", {}), arena)
					if String(contact.get("actor", "")) != actor \
							or String(contact.get("target", "")) != target \
							or int(contact.get("decision", -1)) != decision_seq \
							or latest.is_empty() or int(latest.get("seq", -1)) != int(contact_ref) \
							or not bool(latest.get("valid", false)) \
							or int(live_hp.get(actor, 0)) <= 0 or int(live_hp.get(target, 0)) <= 0 \
							or not live_positions.has(actor) or not live_positions.has(target) \
							or contact.get("actor_position") != live_positions[actor] \
							or contact.get("target_position") != live_positions[target] \
							or String(occupied.get(arena.position_key(live_positions[actor]), "")) != actor \
							or String(occupied.get(arena.position_key(live_positions[target]), "")) != target \
							or distance <= 0 or distance > authored_range \
							or int(contact.get("range", -1)) != distance:
						return false
					contact_refs_to_consume.append(int(contact_ref))
				for contact_ref_v in contact_refs_to_consume:
					consumed_contacts[int(contact_ref_v)] = index
				techniques[index] = {"event": event, "skill": authored_skill}
				active_technique_seq = index
			EV_DAMAGE, EV_REFLECT, EV_STATUS_DOT:
				var damaged := String(event.get("actor", "")) if kind == EV_STATUS_DOT \
					else String(event.get("target", ""))
				var loss := int(event.get("amount", 0)) if kind == EV_STATUS_DOT \
					else int(event.get("hp_loss", 0))
				if not live_hp.has(damaged) or loss < 0:
					return false
				live_hp[damaged] = int(live_hp[damaged]) - loss
				if int(live_hp[damaged]) <= 0:
					_release_spatial_certificate_unit(damaged, live_positions, occupied,
						latest_contacts, arena)
			EV_DEATH, EV_ESCAPE:
				_release_spatial_certificate_unit(String(event.get("actor", "")),
					live_positions, occupied, latest_contacts, arena)
			EV_HIT, EV_MISS:
				var technique_seq := int(event.get("technique_event_seq", -1))
				if not techniques.has(technique_seq):
					return false
				var technique: Dictionary = (techniques[technique_seq] as Dictionary)["event"]
				var technique_skill_v: Variant = technique.get("skill_id")
				var expected_skill := "basic_attack" if technique_skill_v == null \
					else String(technique_skill_v)
				if String(event.get("skill", "")) != expected_skill:
					return false
			EV_PASSIVE:
				var passive_id := String(event.get("passive", ""))
				var passive_actor := String(event.get("actor", ""))
				var actor_meta: Dictionary = authored.get(passive_actor, {})
				var mindlaw: MindlawDef = mindlaws.get(passive_id, null)
				if passive_id.is_empty() or not authored.has(passive_actor) \
						or String(actor_meta.get("passive", "")) != passive_id \
						or mindlaw == null or String(event.get("event", "")) != mindlaw.trigger \
						or not bool(event.get("fired", false)) \
						or not _spatial_authored_passive_trigger_scope_valid(event, mindlaw,
							techniques, active_technique_seq):
					return false
				var use_key := "%s\u001f%s" % [passive_actor, passive_id]
				var use_count := int(passive_uses.get(use_key, 0)) + 1
				if use_count > mindlaw.charges_per_battle:
					return false
				passive_uses[use_key] = use_count
				passive_events[index] = event
			EV_REACTION_CHARGE:
				if index <= 0 or not passive_events.has(index - 1):
					return false
				var passive_event: Dictionary = passive_events[index - 1]
				var passive_id := String(event.get("passive", ""))
				var passive_actor := String(event.get("actor", ""))
				var has_technique := event.has("technique_event_seq")
				if passive_id != String(passive_event.get("passive", "")) \
						or passive_actor != String(passive_event.get("actor", "")) \
						or int(event.get("turn", -1)) != int(passive_event.get("turn", -2)) \
						or has_technique != passive_event.has("technique_event_seq") \
						or (has_technique and int(event["technique_event_seq"]) \
							!= int(passive_event["technique_event_seq"])):
					return false
				active_passive = {"actor": passive_actor, "passive": passive_id,
					"technique_event_seq": int(event.get("technique_event_seq", -1)),
					"next_seq": index + 1, "fire_seq": index - 1,
					"def": mindlaws[passive_id]}
	for wave_uid_v in wave_zero:
		if not initialized.has(String(wave_uid_v)):
			return false
	for contact_seq_v in contacts:
		if not consumed_contacts.has(int(contact_seq_v)):
			return false
	return true


static func _spatial_authored_passive_trigger_scope_valid(event: Dictionary,
		mindlaw: MindlawDef, techniques: Dictionary, active_technique_seq: int) -> bool:
	var has_technique := event.has("technique_event_seq")
	if ["on_battle_start", "on_turn_start"].has(mindlaw.trigger):
		return not has_technique
	if not has_technique:
		return false
	var technique_seq := int(event.get("technique_event_seq", -1))
	if technique_seq != active_technique_seq or not techniques.has(technique_seq):
		return false
	var technique: Dictionary = (techniques[technique_seq] as Dictionary)["event"]
	var actor := String(event.get("actor", ""))
	if ["on_crit_dealt", "on_kill"].has(mindlaw.trigger):
		return actor == String(technique.get("actor", ""))
	return (technique.get("target_ids", []) as Array).has(actor)


static func _spatial_authored_event_matches_passive_run(event: Dictionary,
		active_passive: Dictionary) -> bool:
	if not [EV_SHIELD, EV_STATUS_APPLIED, EV_STATUS_RESISTED, EV_STATUS_REMOVED].has(
			String(event.get("type", ""))):
		return false
	return String(event.get("source", "")) == "passive:" + String(active_passive["passive"]) \
		and String(event.get("actor", "")) == String(active_passive["actor"]) \
		and int(event.get("technique_event_seq", -1)) \
			== int(active_passive["technique_event_seq"]) \
		and int(event.get("seq", -1)) == int(active_passive["next_seq"])


static func _spatial_authored_effect_event_valid(event: Dictionary,
		techniques: Dictionary, active_passive: Dictionary,
		effect_uses: Dictionary) -> bool:
	var source := String(event.get("source", ""))
	var actor := String(event.get("actor", ""))
	var effects: Array = []
	var owner := ""
	if source.begins_with("skill:"):
		var technique_seq := int(event.get("technique_event_seq", -1))
		if not techniques.has(technique_seq):
			return false
		var technique_meta: Dictionary = techniques[technique_seq]
		var technique: Dictionary = technique_meta["event"]
		var skill: SkillDef = technique_meta["skill"]
		if skill == null or source != "skill:" + skill.id \
				or not (technique.get("target_ids", []) as Array).has(actor):
			return false
		effects = skill.effects
		owner = "skill:%d" % technique_seq
	elif source.begins_with("passive:"):
		if active_passive.is_empty() \
				or not _spatial_authored_event_matches_passive_run(event, active_passive):
			return false
		var mindlaw: MindlawDef = active_passive["def"]
		if mindlaw == null:
			return false
		effects = mindlaw.effects
		owner = "passive:%d" % int(active_passive["fire_seq"])
		active_passive["next_seq"] = int(event["seq"]) + 1
	else:
		return false
	for effect_index in range(effects.size()):
		var effect: Dictionary = effects[effect_index]
		var use_key := "%s\u001f%s\u001f%d" % [owner, actor, effect_index]
		if not effect_uses.has(use_key) \
				and _spatial_authored_effect_matches_event(effect, event):
			effect_uses[use_key] = true
			return true
	return false


static func _spatial_authored_effect_matches_event(effect: Dictionary,
		event: Dictionary) -> bool:
	var kind := String(event.get("type", ""))
	match String(effect.get("type", "")):
		"shield":
			return kind == EV_SHIELD and int(event.get("amount", -1)) \
				== int(effect.get("amount", -2))
		"apply_status":
			return [EV_STATUS_APPLIED, EV_STATUS_RESISTED].has(kind) \
				and String(event.get("status", "")) == String(effect.get("status", ""))
		"remove_status":
			return kind == EV_STATUS_REMOVED \
				and String(event.get("status", "")) == String(effect.get("status", ""))
	return false


## **战果投影（阶段 D，纯增字段）**：BattleReport 里给「战斗有后果」消费方（skeleton 存 hp / W1 显示败因 /
## loot 战后掉落）的**唯一稳定读取面**。此前消费方只能自己刨 `final_state["units"][uid]` 或解析 `events[]`——
## 前者是 canonical 运行时形状（改一次全体消费方碎），后者按 CONTRACT 是「战斗内瞬态报告词汇、非内容 ID」
## 即不可依赖的公共面。本投影把「打完之后世界该记什么」收成一份显式契约。
##
## **三条纪律**：
## ① **不进 canonical state**：本函数只**读** state、零 delta、零 `_apply`——投影是报告字段，故不入
##    `StateHash.of(state)`、不入存档、不参与不变量①的终态比对（同 `damage_breakdown` 的既有铁则，§13）。
## ② **确定性**：单位遍历走 `ctx["order"]`（= setup 序）、状态遍历走 `u["statuses"]` 成员数组序、
##    容器键为字面量——**无任何 dict 遍历序依赖** → 同 setup+同 seed 得逐位相同的 outcome。
## ③ **纯增**：不读不改任何既有字段的语义（`result`/`turns`/`objective_result` 只是复制一份进投影，
##    让消费方存 `report["outcome"]` 一个 dict 就自足，不必再回顶层拼）。
##
## **两个口径要点**：
## - `hp` 原样取自 final_state，**可为负**（结算契约④：hp 写入是 `-post_shield`，overkill 不夹取）。消费方
##   落盘请用 `maxi(hp, 0)`；「这场掉了多少血」直接读 `hp_lost`（已夹取、不含 overkill），别自己减。
## - `killed_by` 来自 `death` 事件的 `by`，**best-effort**：dot（回合起始结算）与 reflect（S11 副伤害）致死
##   **不发 death 事件**（既有行为，本 stride 不改），故这类死者 `killed_by` 为空、且不进 `kills` 任何一侧。
##   **`casualties` 才是死亡的权威**（取自 final_state 的 hp≤0）；`kills` 是其「有归属」的子集。
static func _build_outcome(setup: EncounterSetup, state: Dictionary, ctx: Dictionary, result: String, objective_result: String) -> Dictionary:
	var pre: Dictionary = _pre_battle_index(setup)
	var killed_by: Dictionary = _killed_by_index(ctx)

	var units_out: Array = []
	var casualties: Dictionary = {"player": [], "enemy": []}
	var kills: Dictionary = {"player": [], "enemy": []}
	var all_units: Dictionary = state["units"]
	for uid in ctx["order"]:
		var u: Dictionary = all_units[uid]
		var side: String = u["side"]
		var hp: int = int(u["hp"])
		var alive: bool = hp > 0
		var info: Dictionary = pre.get(uid, {})
		var hp_start: int = int(info.get("hp_start", 0))
		var by: String = String(killed_by.get(uid, ""))
		units_out.append({
			"id": uid,
			"side": side,
			"character_id": String(info.get("character_id", "")),
			"alive": alive,
			"onfield": bool(u["onfield"]),
			"hp": hp,
			"hp_start": hp_start,
			"hp_max": int(u["hp_max"]),
			"hp_lost": maxi(hp_start - maxi(hp, 0), 0),
			"qi": int(u["qi"]),
			"qi_max": int(u["qi_max"]),
			"statuses": _outcome_statuses(u),
			"escaped": alive and int(u["escape_progress"]) >= int(u["escape_threshold"]),
			"killed_by": by,
		})
		if alive:
			continue
		if casualties.has(side):
			(casualties[side] as Array).append(uid)
		if not by.is_empty() and all_units.has(by):
			var killer_side: String = (all_units[by] as Dictionary)["side"]
			if kills.has(killer_side):
				(kills[killer_side] as Array).append(uid)
	return {
		"schema_version": OUTCOME_SCHEMA_VERSION,
		"result": result,
		"objective_result": objective_result,
		"turns": int(state["turn"]),
		"units": units_out,
		"casualties": casualties,
		"kills": kills,
	}


## uid → {character_id, hp_start}：投影里 final_state 拿不到的两件战前事实。
## `character_id`（`npc.*` 内容身份，与本场局部运行时 uid 分离）= 掉落/战后归因的键；
## `hp_start` = 装配器给的初始 hp（`BattleAssembler._unit_state` 取 `character.stats.hp`，此处同源）。
static func _pre_battle_index(setup: EncounterSetup) -> Dictionary:
	var out: Dictionary = {}
	for u in setup.units:
		var ud: Dictionary = u
		var ch: Dictionary = ud["character"]
		var stats: Dictionary = ch.get("stats", {})
		out[String(ud["id"])] = {
			"character_id": String(ch.get("id", "")),
			"hp_start": int(stats.get("hp", 0)),
		}
	return out


## 死者 → 击杀者 uid（取**第一条** death 事件的 `by` = 那记致命一击；后续重复不覆盖）。
static func _killed_by_index(ctx: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	for e in ctx["events"]:
		var ed: Dictionary = e
		if String(ed["type"]) != EV_DEATH:
			continue
		var victim: String = String(ed.get("actor", ""))
		if victim.is_empty() or out.has(victim):
			continue
		out[victim] = String(ed.get("by", ""))
	return out


## 残留状态投影：`[{id, stacks, duration}]`，序 = 成员数组 `statuses` 序（membership 权威，确定性）。
## duration `-1` = 永久（`StatusEffect.DURATION_PERMANENT`）。缺子 dict 项按 StatusEffect 默认回退。
static func _outcome_statuses(u: Dictionary) -> Array:
	var out: Array = []
	var durations: Dictionary = u["status_durations"]
	var stacks: Dictionary = u["status_stacks"]
	for sid in (u["statuses"] as Array):
		out.append({
			"id": String(sid),
			"stacks": int(stacks.get(sid, StatusEffect.STACKS_DEFAULT)),
			"duration": int(durations.get(sid, StatusEffect.DURATION_PERMANENT)),
		})
	return out


## objective 达成判定（独立于 result）。loader 正常只会送入 defeat/escape；直接篡改对象也 fail-closed，
## 不把未知或已删除的目标复活成 defeat-success。
static func _objective_result(setup: EncounterSetup, result: String) -> String:
	match setup.objective:
		"defeat":
			return "success" if result == RESULT_WIN else "fail"
		"escape":
			return "success" if result == RESULT_ESCAPE else "fail"
		_:
			push_error("BattleSim._objective_result: unsupported objective '%s'; allowed: %s" % [
				setup.objective, ", ".join(EncounterSetup.OBJECTIVES)])
			return "fail"


static func _key_events(events: Array) -> Array:
	var notable: Array = []
	for e in events:
		if KEY_EVENT_TYPES.has((e as Dictionary)["type"]):
			notable.append(e)
	var out: Array = []
	var start: int = max(notable.size() - 3, 0)
	for i in range(start, notable.size()):
		out.append((notable[i] as Dictionary).duplicate(true))
	return out


static func _error_report(msg: String, schema_version: int = REPORT_SCHEMA_VERSION) -> Dictionary:
	push_error("BattleSim.resolve: " + msg)
	return {
		"schema_version": schema_version,
		"result": "",
		"error": msg,
		"turns": 0,
		"summary": {},
		"outcome": {},          # 与 summary 同惯例：错误路径给空投影，消费方 `.get("outcome", {})` 不必特判
		"events": [],
	}


# ---------- 视图装配 + 小助手 ----------

## 从 canonical state 装配一个 actor 视角的 BattleView（仅 onfield 单位；dead 由 alive_ids 过滤）。
static func _build_view(state: Dictionary, actor: String, ctx: Dictionary) -> BattleView:
	var units_list: Array = []
	for uid in ctx["order"]:
		var u: Dictionary = state["units"][uid]
		if not bool(u["onfield"]):
			continue
		units_list.append({
			"id": uid,
			"side": u["side"],
			"zone": u["zone"],
			"cell": _cell_array(u["cell"]),
			"hp": int(u["hp"]),
			"hp_max": int(u["hp_max"]),
			"qi": int(u["qi"]),
			"statuses": (u["statuses"] as Array).duplicate(),
			"roles": (u["roles"] as Array).duplicate(),
			"cooldowns": (u["cooldowns"] as Dictionary).duplicate(),
			"charges_spent": (u["charges_spent"] as Dictionary).duplicate(),
			"threat_from": (u["threat_from"] as Dictionary).duplicate(),
		})
	return BattleView.create({"actor_id": actor, "units": units_list}, ctx["arena"])


static func _loadout_map(setup: EncounterSetup) -> Dictionary:
	var out: Dictionary = {}
	for u in setup.units:
		out[(u as Dictionary)["id"]] = (u as Dictionary)["loadout_id"]
	return out


## 构造一条 canonical WorldDelta（keys 经 join_segments 处理含点 ID 段）。
static func _d(op: String, keys: Array, value: Variant, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(keys),
		"op": op,
		"value": value,
		"source_system": SOURCE_SYSTEM,
		"reason": reason,
	})


## 对子 dict（threat_from / charges_spent）的键累加：键存在 → add，否则 → set（初值），返回一条 delta。
static func _accum_delta(state: Dictionary, container_keys: Array, key: String, amount: int, reason: String) -> WorldDelta:
	var container: Dictionary = _dig(state, container_keys)
	var op: String = "add" if container.has(key) else "set"
	var full_keys: Array = container_keys.duplicate()
	full_keys.append(key)
	return _d(op, full_keys, amount, reason)


static func _dig(state: Dictionary, keys: Array) -> Dictionary:
	var cur: Variant = state
	for k in keys:
		cur = (cur as Dictionary)[k]
	return cur


static func _apply(state: Dictionary, deltas: Array) -> Dictionary:
	if deltas.is_empty():
		return state
	var next: Variant = Reducer.apply(state, deltas)
	if next == null:
		push_error("BattleSim: Reducer.apply 失败（装配 bug）——保留原状态，战报可能失真")
		return state
	return next


static func _ev(ctx: Dictionary, type: String, fields: Dictionary) -> int:
	var e: Dictionary = {"turn": int(ctx.get("turn", 0)), "type": type}
	var seq := -1
	if bool(ctx.get("spatial", false)):
		seq = int(ctx.get("next_seq", 0))
		ctx["next_seq"] = seq + 1
		e = {"seq": seq, "turn": int(ctx.get("turn", 0)), "type": type}
	for k in fields:
		e[k] = fields[k]
	if bool(ctx.get("spatial", false)) and int(ctx.get("active_technique_seq", -1)) >= 0 \
			and not [EV_CONTACT, EV_TECHNIQUE, EV_OBSTACLE_EFFECT].has(type) and not e.has("technique_event_seq"):
		e["technique_event_seq"] = int(ctx["active_technique_seq"])
	(ctx["events"] as Array).append(e)
	return seq


static func _canonical_spatial_targets(ctx: Dictionary, raw_targets: Variant) -> Array:
	var targets: Array = (raw_targets as Array).duplicate() if typeof(raw_targets) == TYPE_ARRAY else []
	var order: Array = ctx.get("order", [])
	targets.sort_custom(func(a: Variant, b: Variant) -> bool:
		var a_id := String(a)
		var b_id := String(b)
		var a_rank := order.find(a_id)
		var b_rank := order.find(b_id)
		if a_rank != b_rank:
			return a_rank < b_rank
		return a_id < b_id)
	return targets


static func _invalidate_spatial_certificate_contacts(latest_contacts: Dictionary,
		uid: String) -> void:
	for key_v in latest_contacts:
		var key := String(key_v)
		var contact: Dictionary = latest_contacts[key]
		if String(contact.get("actor", "")) == uid or String(contact.get("target", "")) == uid:
			contact["valid"] = false
			latest_contacts[key] = contact


static func _release_spatial_certificate_unit(uid: String, live_positions: Dictionary,
		occupied: Dictionary, latest_contacts: Dictionary, arena: TacticalMapSpec) -> void:
	if live_positions.has(uid):
		var position: Dictionary = live_positions[uid]
		var key := arena.position_key(position)
		if String(occupied.get(key, "")) == uid:
			occupied.erase(key)
		live_positions.erase(uid)
	_invalidate_spatial_certificate_contacts(latest_contacts, uid)


static func _invalidate_spatial_contacts(ctx: Dictionary, uid: String) -> void:
	if not bool(ctx.get("spatial", false)):
		return
	var latest: Dictionary = ctx.get("latest_contact", {})
	for key_v in latest:
		var key := String(key_v)
		var contact: Dictionary = latest[key]
		if String(contact.get("actor", "")) == uid or String(contact.get("target", "")) == uid:
			contact["valid"] = false
			latest[key] = contact


static func _unit_position(unit: Dictionary) -> Dictionary:
	return {"zone": String(unit.get("zone", "")), "cell": _cell_array(unit.get("cell", {}))}


static func _occupied_positions(units: Dictionary, exclude_uid: String = "") -> Dictionary:
	var out: Dictionary = {}
	for uid_v in units:
		var uid := String(uid_v)
		if uid == exclude_uid:
			continue
		var unit: Dictionary = units[uid]
		if int(unit.get("hp", 0)) <= 0 or not bool(unit.get("onfield", false)):
			continue
		var position := _unit_position(unit)
		out["%s\u001f%010d\u001f%010d" % [String(position["zone"]), int(position["cell"][0]), int(position["cell"][1])]] = uid
	return out


static func _deep_positions(positions: Array) -> Array:
	var out: Array = []
	for position_v in positions:
		out.append((position_v as Dictionary).duplicate(true))
	return out


static func _emit_obstacle_use(state: Dictionary, ctx: Dictionary, uid: String, obstacle: Dictionary,
		position: Dictionary, reason: String, source_event_seq: int) -> Dictionary:
	if obstacle.is_empty():
		return state
	if not _active_obstacle_use(state, uid).is_empty():
		push_error("BattleSim: duplicate active obstacle use for '%s'" % uid)
		return state
	# The ledger is canonical authority because later modifiers read it. Reserve the
	# deterministic next seq, commit that exact reference through Reducer, and only
	# then publish the obstacle_use fact. A rejected batch therefore cannot leave an
	# event-only benefit behind.
	var seq := int(ctx.get("next_seq", -1))
	var cell: Array = position["cell"]
	var next := _apply(state, [
		_d("set", ["units", uid, "spatial_obstacle_active"], true, "取得障碍利用"),
		_d("set", ["units", uid, "spatial_obstacle_key"], String(obstacle["key"]), "取得障碍利用"),
		_d("set", ["units", uid, "spatial_obstacle_kind"], String(obstacle["use_kind"]), "取得障碍利用"),
		_d("set", ["units", uid, "spatial_obstacle_zone"], String(position["zone"]), "取得障碍利用"),
		_d("set", ["units", uid, "spatial_obstacle_x"], int(cell[0]), "取得障碍利用"),
		_d("set", ["units", uid, "spatial_obstacle_y"], int(cell[1]), "取得障碍利用"),
		_d("set", ["units", uid, "spatial_obstacle_use_seq"], seq, "取得障碍利用"),
	])
	if next == state:
		return state
	var published_seq := _ev(ctx, EV_OBSTACLE_USE, {"actor": uid,
		"obstacle_key": String(obstacle["key"]), "use_kind": String(obstacle["use_kind"]),
		"use_cell": position.duplicate(true), "reason": reason,
		"source_event_seq": source_event_seq})
	if published_seq != seq:
		push_error("BattleSim: obstacle_use seq reservation drifted")
	return next


static func _active_obstacle_use(state: Dictionary, uid: String) -> Dictionary:
	if not state.has("units") or not (state["units"] as Dictionary).has(uid):
		return {}
	var unit: Dictionary = state["units"][uid]
	if not bool(unit.get("spatial_obstacle_active", false)):
		return {}
	return {"obstacle_key": String(unit.get("spatial_obstacle_key", "")),
		"use_kind": String(unit.get("spatial_obstacle_kind", "")),
		"position": {"zone": String(unit.get("spatial_obstacle_zone", "")),
			"cell": [int(unit.get("spatial_obstacle_x", 0)), int(unit.get("spatial_obstacle_y", 0))]},
		"use_event_seq": int(unit.get("spatial_obstacle_use_seq", -1))}


static func _clear_obstacle_use_deltas(uid: String, reason: String) -> Array:
	return [
		_d("set", ["units", uid, "spatial_obstacle_active"], false, reason),
		_d("set", ["units", uid, "spatial_obstacle_key"], "", reason),
		_d("set", ["units", uid, "spatial_obstacle_kind"], "", reason),
		_d("set", ["units", uid, "spatial_obstacle_zone"], "", reason),
		_d("set", ["units", uid, "spatial_obstacle_x"], 0, reason),
		_d("set", ["units", uid, "spatial_obstacle_y"], 0, reason),
		_d("set", ["units", uid, "spatial_obstacle_use_seq"], -1, reason),
	]


static func _clear_obstacle_use(state: Dictionary, uid: String, reason: String) -> Dictionary:
	return _apply(state, _clear_obstacle_use_deltas(uid, reason)) if not _active_obstacle_use(state, uid).is_empty() else state


static func _active_obstacle_field(state: Dictionary, ctx: Dictionary, uid: String,
		use_kind: String, field: String) -> Dictionary:
	if not bool(ctx.get("spatial", false)) or not _is_active(state, uid):
		return {}
	var ledger := _active_obstacle_use(state, uid)
	if ledger.is_empty():
		return {}
	if String(ledger["use_kind"]) != use_kind or ledger["position"] != _unit_position(state["units"][uid]):
		return {}
	var arena: TacticalMapSpec = ctx["arena"]
	var obstacle := arena.obstacle_use_at(ledger["position"], use_kind)
	if obstacle.is_empty() or String(obstacle["key"]) != String(ledger["obstacle_key"]):
		return {}
	var modifier := int((obstacle["modifiers"] as Dictionary).get(field, 0))
	if modifier <= 0:
		return {}
	return {"obstacle": obstacle, "ledger": ledger, "modifier": modifier}


static func _emit_obstacle_effect(ctx: Dictionary, attacker: String, target: String,
		beneficiary: String, fact: Dictionary, field: String, base: int, result: int) -> void:
	var obstacle: Dictionary = fact["obstacle"]
	var ledger: Dictionary = fact["ledger"]
	_ev(ctx, EV_OBSTACLE_EFFECT, {"decision_event_seq": int(ctx.get("decision_seq", -1)),
		"technique_event_seq": int(ctx.get("active_technique_seq", -1)), "actor": attacker, "target": target,
		"beneficiary": beneficiary, "obstacle_key": String(obstacle["key"]), "use_kind": String(obstacle["use_kind"]),
		"position": ledger["position"].duplicate(true), "obstacle_use_event_seq": int(ledger["use_event_seq"]),
		"field": field, "base": base, "modifier": int(fact["modifier"]), "result": result})


static func _is_active(state: Dictionary, uid: String) -> bool:
	var u: Dictionary = state["units"][uid]
	return bool(u["onfield"]) and int(u["hp"]) > 0


static func _ualive(state: Dictionary, uid: String) -> bool:
	return int(state["units"][uid]["hp"]) > 0


static func _uhp(state: Dictionary, uid: String) -> int:
	return int(state["units"][uid]["hp"])


static func _ustat(state: Dictionary, uid: String, key: String) -> int:
	return int(state["units"][uid][key])


## 有效战斗属性（ST2）：raw stat + 活跃 status 的 stat_mods 叠加（定值加性，linear 则 ×stacks），夹取非负（§8 拍板）。
## 仅用于 attack/defense/speed/evasion（STAT_MOD_KEYS 白名单）；qi/shield/escape 等资源仍走 _ustat（raw）。
## 缺 StatusDef 的成员 status 跳过（内容错，不改属性）。命中/伤害掷骰与 _act_order 行动序均读此 → 减速/致残真的生效。
static func _eff_stat(state: Dictionary, ctx: Dictionary, uid: String, key: String) -> int:
	var u: Dictionary = state["units"][uid]
	var val: int = int(u[key])
	var defs: Dictionary = ctx["status_defs"]
	var stacks_map: Dictionary = u["status_stacks"]
	for sid in (u["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef == null:
			continue
		var stacks: int = int(stacks_map.get(sid, StatusEffect.STACKS_DEFAULT))
		if sdef.stat_mods.has(key):
			var m: int = int(sdef.stat_mods[key])
			if sdef.stack_scaling == "linear":
				m *= stacks
			val += m
		# L-背水（DP2 §9-3）：血少攻高连续 hp-派生项，**只作用于 attack**（定值加性 §8.1）。缺血越多加成越高（垂死
		# 反扑）。在 `_eff_stat("attack")` 处叠加 → 命中 raw（S5）读的是本值 → 自动随缺血放大伤害；只在 S3 快照被读
		# 一次（DP2 §2.2），故同一击内攻击方自身扣血不自我放大（S0-pre 立 snapshot 的原因）。cap 随 stacks 缩放同上。
		if key == "attack" and sdef.low_hp_attack_ramp > 0:
			var cap: int = sdef.low_hp_attack_ramp
			if sdef.stack_scaling == "linear":
				cap *= stacks
			val += low_hp_attack_ramp_bonus(int(u["hp"]), int(u["hp_max"]), cap)
	return maxi(0, val)


## L-背水（DP2 §9-3「血少攻高连续 hp-派生版」）**纯函数**：给定当前 hp / hp_max / ramp 上限 cap，返回本项 attack
## 加成（定值加性 §8.1，全整数、无超越函数，硬约束 #3、跨平台位级确定）。曲线 = **线性 scale 到 cap**：
##   满血(hp>=hp_max) → 0；濒死(hp<=0) → cap；中间 `cap*missing/hp_max`（单次整除 floor）。
## cap<=0 或 hp_max<=0 → 0（未激活 / 退化内容的安全兜底，防除零）。hp<0（reducer 可写负，见 CLAUDE 结算契约④）
## 时 missing>=hp_max → clamp 到 cap（不超上限）。**定价通道 = 前置条件（满血=0 加成，§0.5 律 1）**。
static func low_hp_attack_ramp_bonus(hp: int, hp_max: int, cap: int) -> int:
	if cap <= 0 or hp_max <= 0:
		return 0
	var missing: int = hp_max - hp
	if missing <= 0:
		return 0
	if missing >= hp_max:
		return cap
	return cap * missing / hp_max


static func _has_status(state: Dictionary, uid: String, status_id: String) -> bool:
	return (state["units"][uid]["statuses"] as Array).has(status_id)


## uid 是否被眩晕（身上有活跃 action_gate==skip 的 status）——ST3 眩晕门。成员即活跃（不变量 id∈statuses⇔活跃）。
## 缺 StatusDef 的成员 status 跳过（内容错，不视作眩晕）。
static func _is_stunned(state: Dictionary, ctx: Dictionary, uid: String) -> bool:
	var defs: Dictionary = ctx["status_defs"]
	for sid in (state["units"][uid]["statuses"] as Array):
		var sdef: StatusDef = defs.get(sid, null)
		if sdef != null and sdef.action_gate == "skip":
			return true
	return false


static func _skill_label(skill: SkillDef) -> String:
	return skill.id if skill != null else "basic_attack"


static func _spatial_low_hp(hp: int, hp_max: int) -> bool:
	# The authored 5000/10000 threshold is exactly one half. Integer division
	# retains the odd-hp boundary without overflowing either BP product.
	assert(COVER_REPOSITION_HP_THRESHOLD_BP * 2 == BP_MAX)
	return hp >= 0 and hp_max > 0 and hp <= hp_max / 2


## Compare against the clamp bounds before subtracting an authored positive modifier.
static func _cover_hit_bp(base: int, modifier: int) -> int:
	if base <= HIT_FLOOR_BP + modifier: return HIT_FLOOR_BP
	if base >= HIT_CEIL_BP + modifier: return HIT_CEIL_BP
	return base - modifier
