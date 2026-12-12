class_name DamagePipeline
extends RefCounted
## 伤害管线 canonical 核心（combat_lab S0 · Damage Pipeline v2 地基）。设计权威
## `docs/design/DAMAGE_PIPELINE_V2_DESIGN.md` §2.2（13 stage 顺位契约）/ §2.3（fold_group）/ §12（hp_loss
## 拆分）/ §13（DamageResolution）。
##
## **本类 = §2.2 的 S3–S11 数值段的纯函数**（S3 起延伸覆盖 S10/S11 的原始量）：输入 = 冻结 snapshot + 预抽 rolls +
## 常量旋钮，输出 = 一份 `DamageResolution`（纯计算产物，**零 state 写入**）。state 落账（deltas）与 RNG
## 抽取都在 BattleSim——「可单测 / 可对拍 / 可解释」由此成为同一件事（§13）。不依赖 Node/场景树，全整数
## （硬约束 #3）。**S10（回流）/S11（反弹）的原始量在此计算**（`lifesteal`/`qi_transfer`/`reflected`，纯算术、
## 零 RNG、零 state 读写，与 S9 的 hp_loss/overkill 同属"pipeline 算数、BattleSim 落账+夹取"分工——clamp
## 到 hp_max/qi_max、reflect 是否真正命中 attacker（走 attacker 侧 immune/护盾）需要 attacker 当前资源值，
## 那是 state，故留给 BattleSim）。**S9 immune 门**（S4b）在本类内部生效：`snap["immune"]` 为真时 pre_shield
## 直接归零，absorbed/post_shield/hp_loss/overkill/lifesteal/qi_transfer/reflected 全部级联归零（§6-3
## 「主伤害与副伤害均归零」，无需逐项特判）。
##
## **为什么 rolls 由调用方预抽**：抽取顺序即 RNG 流顺序（硬约束 #2 的可观察量）。本类若持 RngStream 就
## 无法纯函数化，而 stage 序（S4 crit 先于 S7 variance）必须由调用方按契约抽取——顺序错了 cursor 就变，
## 双跑等价（§14）立刻炸。守卫规则由本类的 `needs_crit_roll` 单一权威导出，调用方不自行判端点。
##
## **S0 的中性常量**（`snap` 里恒为 identity 的字段，S4b 起全部已接内容来源，仅现存内容取中性值时才恒为
## identity）：`armor_pen_flat`/`resist_bp`/`crit_chance_bp`/`crit_mult_delta_bp`/`damage_dealt_delta_bp`/
## `damage_taken_delta_bp`/`flat_reduction`/`immune`/`reflect_bp` 无内容来源时恒 0/false → 四个 fold
## 因子恒 10000 → `mul_bp_floor(x, 10000) == x` **整除精确成立** = 逐位恒等（§2.1「中性恒等的免费红利」）。
## S1（crit）/S2（pen+element+resists）/S4b（承伤/反弹/免疫/flat 减免）把它们换成内容来源，本类的 fold
## 骨架不动。S3（吸血/吸气）另把 `lifesteal_bp`/`qi_steal_bp`（+ `qi_before`）从恒 0/恒空占位换成内容
## 来源，但两者**不是 fold_group 成员**——不折进 raw 尺度乘区，是 S10 对 `hp_loss` 的直接 bp 分成（见
## `resolve` 尾段）；`reflect_bp` 同属此类（S11，基数同为 hp_loss）。

const BP_MAX: int = 10000               # 万分比满值（与 BattleSim.BP_MAX 同值，由 test_damage_pipeline drift 门锁死）

# ---- checked mul_bp_floor 的上界（§2.3）----
# |x·f_bp| ≤ 1e9 × 1e6 = 1e15 < int64(9.2e18) → 单步乘法不可能静默回绕。
# **为什么需要**：逐项除法只避免「总乘积溢出」，不避免单步 `x*f` 溢出，而 Stats/power/stat_mods/max_stacks
# 现均无上界（评审 Blocker4 后半段）。schema 上界（各 def loader）与本守卫是两道独立的门。
const X_MAX: int = 1_000_000_000        # 被乘数上界（伤害尺度，远超任何合法值）
const F_MAX: int = 1_000_000            # bp 因子上界（×100）

# ---- 4 个代码级 fold_group（§2.3）----
# **顺序无关 by construction**：每 group 恰产一个因子（组内所有来源 delta 求和 → 单一因子），group 序 =
# 本数组的代码枚举序，**与内容 ID / 显示名 / 文件名完全解耦**。故「改名/复制/新增内容文件」不改乘区数量与
# 顺序，评审 Blocker4 的 109×1.1×1.3 取整不交换反例不可复现。
const GROUP_RESIST: String = "resist"
const GROUP_CRIT: String = "crit"
const GROUP_CONDITIONAL_DAMAGE: String = "conditional_damage"
const GROUP_VULNERABILITY: String = "vulnerability"
const FOLD_GROUPS: Array = [GROUP_RESIST, GROUP_CRIT, GROUP_CONDITIONAL_DAMAGE, GROUP_VULNERABILITY]

# ---- per-group 因子 clamp（§2.3/§10.3）----
# **聚合后的 group 因子超界 → clamp**（内容组合是玩家自由，不该因搭配而崩）；**单条内容值超 schema 上界 →
# reject**（loader fail-loud）。两者分工见 §10.1「clamp-or-reject 之分」。
# 封的是**单组**内容堆叠，不违反 §4「不 cap 玩家伤害」——跨 group 乘积仍无上限（4 组各 ×3 → ×81）。
const RESIST_FACTOR_MIN_BP: int = 0         # resist_bp = 10000（100% 抗性）→ 因子 0；**仍被 MIN_DAMAGE 顶回 1**
const RESIST_FACTOR_MAX_BP: int = 30000     # resist_bp = −20000（弱点）→ ×3 封顶
const CRIT_BASE_MULT_BP: int = 15000        # 暴击基础倍率（S1 接内容后才可达；未暴击时本组恒 10000）
const CRIT_FACTOR_MIN_BP: int = 10000       # 下界 10000 = 暴击永不减伤
const CRIT_FACTOR_MAX_BP: int = 100000
const DEALT_FACTOR_MIN_BP: int = 0
const DEALT_FACTOR_MAX_BP: int = 30000
const TAKEN_FACTOR_MIN_BP: int = 0
const TAKEN_FACTOR_MAX_BP: int = 30000

# ---- damage_breakdown 的 stage 锚点（§13）----
# 覆盖 S5–S7 全部步骤（含 variance/scale/pincer 这些非内容因子）→ 「为什么这一下是 1 / 是 300」可读到底。
const STAGE_RAW: String = "raw"
const STAGE_VARIANCE: String = "variance"
const STAGE_SCALE: String = "scale"
const STAGE_PINCER: String = "pincer"
const STAGE_FLOOR: String = "floor"

# `source_id` = 内容 ID 或**常量锚点**（§13）。S0 无任何内容参与 fold → 四个 group 均记组锚点
# `group.<name>`；S1+ 有内容贡献时仍是组锚点（组内多来源 delta 已求和成单一因子，无单一内容 ID 可归因）。
const SRC_RAW: String = "const.raw"
const SRC_VARIANCE: String = "const.variance"
const SRC_SCALE: String = "const.scale"
const SRC_PINCER: String = "mob.pincer"
const SRC_FLOOR: String = "const.floor"
const SRC_GROUP_PREFIX: String = "group."


## checked 乘法（§2.3）：`x * f_bp / 10000`，floor。越界 → `push_error` + 夹取（fail-loud，不静默回绕）。
## **x 必须非负**：管线内 x 恒是伤害尺度（raw ≥ MIN_DAMAGE > 0，各因子 clamp 非负）→ GDScript 的截断除法
## 与 floor 在非负域恒等，本函数名才成立。负 x 是装配 bug，夹到 0 并大声失败（勿改成 floor 语义来「兼容」
## 负数——那会让「截断 == floor」的前提悄悄失效）。
static func mul_bp_floor(x: int, f_bp: int) -> int:
	var xc: int = x
	var fc: int = f_bp
	if xc < 0 or xc > X_MAX:
		push_error("DamagePipeline.mul_bp_floor: x=%d 越界 [0, %d]（夹取）" % [x, X_MAX])
		xc = clampi(xc, 0, X_MAX)
	if fc < 0 or fc > F_MAX:
		push_error("DamagePipeline.mul_bp_floor: f_bp=%d 越界 [0, %d]（夹取）" % [f_bp, F_MAX])
		fc = clampi(fc, 0, F_MAX)
	return xc * fc / BP_MAX


## S4 守卫掷骰的**端点约定单一权威**（§10.3，全域）：`0` → 不掷骰、false；`1..9999` → 恰掷一次；
## `10000` → 不掷骰、true。**铁则 2**：中性默认（0）时禁止消费 battle 流——无条件掷骰会整体偏移之后所有
## 掷骰 → 六断言读数全崩（任何默认值都救不了）。调用方据本函数决定抽不抽，不自行判端点。
static func needs_crit_roll(crit_chance_bp: int) -> bool:
	return crit_chance_bp > 0 and crit_chance_bp < BP_MAX


## 由 (chance, roll) 判暴击。roll 仅在 `needs_crit_roll` 为真时有意义（否则调用方传 0，本函数不读）。
static func crit_from(crit_chance_bp: int, crit_roll: int) -> bool:
	if crit_chance_bp <= 0:
		return false
	if crit_chance_bp >= BP_MAX:
		return true
	return crit_roll <= crit_chance_bp


## 一个 fold_group 的因子（§2.3 表）。**组内加性**：各来源的 delta 已在 snapshot 里求和成单一值，本函数
## 只做「identity + Σdelta → clamp」。跨 group 才乘（见 `resolve` 的 fold 循环）。
static func fold_factor_bp(group: String, snap: Dictionary, crit: bool) -> int:
	match group:
		GROUP_RESIST:
			# 因子 = 10000 − Σresist_bp[skill.element]；正抗性减伤、负抗性 = 弱点增伤（最高 ×3）。
			return clampi(BP_MAX - int(snap["resist_bp"]), RESIST_FACTOR_MIN_BP, RESIST_FACTOR_MAX_BP)
		GROUP_CRIT:
			# 未暴击 → 10000（**完全惰性**，逐位恒等）；暴击 → CRIT_BASE_MULT_BP + Σcrit_mult_mod_bp。
			if not crit:
				return BP_MAX
			return clampi(CRIT_BASE_MULT_BP + int(snap["crit_mult_delta_bp"]), CRIT_FACTOR_MIN_BP, CRIT_FACTOR_MAX_BP)
		GROUP_CONDITIONAL_DAMAGE:
			return clampi(BP_MAX + int(snap["damage_dealt_delta_bp"]), DEALT_FACTOR_MIN_BP, DEALT_FACTOR_MAX_BP)
		GROUP_VULNERABILITY:
			return clampi(BP_MAX + int(snap["damage_taken_delta_bp"]), TAKEN_FACTOR_MIN_BP, TAKEN_FACTOR_MAX_BP)
	push_error("DamagePipeline.fold_factor_bp: 未知 fold_group '%s'（FOLD_GROUPS 闭集）" % group)
	return BP_MAX


## **S3–S9 数值段的纯函数**（§13）：snapshot + rolls + consts → DamageResolution。零 state 写入、零 RNG 消耗。
##
## `snap`（S3 冻结，**此后只读它、不再重读 state**）：
##   attacker/defender/skill_id（trace 用）· power/dmg_type/eff_attack/eff_defense（S5）· shield/hp_before（S9）
##   · pincer_bp（S7）· hit_bp/hit_roll（回声，供 W1 读「为什么这一下是 0 = 没打中」）
##   · armor_pen_flat/resist_bp/crit_chance_bp/crit_mult_delta_bp/damage_dealt_delta_bp/damage_taken_delta_bp
##     （S0 恒 0 = 中性；S1/S2/S4b 换内容来源）
##   · lifesteal_bp/qi_steal_bp/qi_before（S10；S0 恒 0 = 中性；S3 换内容来源。`qi_before` = defender 冻结时
##     的内力现值，S3 起才被读——之前恒 0 占位无消费者，S0/S1/S2 行为不受影响）
## `rolls`：`crit_roll`（0 = 未掷，见 needs_crit_roll）· `var_bp`（S7 伤害浮动，调用方必抽）
## `consts`：`min_damage` · `scale_bp` · `internal_defense_div`（= BattleSim 的 C8 旋钮，常量家在 BattleSim，
##   本纯函数不持有旋钮——旋钮值变了要能从入参看见，不能藏在两处）
static func resolve(snap: Dictionary, rolls: Dictionary, consts: Dictionary) -> Dictionary:
	var min_damage: int = int(consts["min_damage"])
	var stages: Array = []

	# ---- S4 crit 判定（roll 已由调用方按 needs_crit_roll 守卫抽取）----
	var crit: bool = crit_from(int(snap["crit_chance_bp"]), int(rolls.get("crit_roll", 0)))

	# ---- S5 raw ----
	# 穿甲 = **flat + 先减后除**（§0.95 用户裁决）：`mitig = max(eff_def − pen, 0)`，内伤再 ÷2。
	# 穿甲对内功招边际收益天然减半 → **自带失效格 = 内功 build**（兑现 §0.5 律 1「可观察反制」）。
	# 超防不转额外伤害（封底 0）——「穿透溢出转伤害」是无定价的纯增益，违反律 1。pen=0 → 与现管线逐位恒等。
	var mitig: int = maxi(int(snap["eff_defense"]) - int(snap["armor_pen_flat"]), 0)
	if String(snap["dmg_type"]) != "physical":
		mitig = mitig / int(consts["internal_defense_div"])
	var atk_side: int = int(snap["power"]) + int(snap["eff_attack"])
	# S4b：flat_reduction 落点 = mitig（含穿甲/内伤÷2）之后、floor 之前——不受穿甲吃穿、不被内伤减半的
	# 独立减伤层（boss「罡气护体」纯削韧，DP2 §4/§16⑫），与 armor_pen_flat 可穿透的 eff_defense 分工不同。
	var raw: int = maxi(atk_side - mitig - int(snap.get("flat_reduction", 0)), min_damage)
	# raw 是加性 stage（无乘性因子）→ factor_bp 记 identity，`|after − before|` 即防御吃掉的量（W1 可读）。
	stages.append(_stage(STAGE_RAW, SRC_RAW, atk_side, BP_MAX, raw))

	# ---- S6 fold（**raw 尺度**，variance/scale 之前）----
	# §2.1 取整吃掉的复发风险：SCALE=2000 缩减后伤害是个位数（~5-30），乘性因子若 fold 在 scale 之后
	# `6 × 1.1 = 6.6 → 6` 被整除吃光 = 整个乘法流派静默无效化。**所有内容侧 bp 因子必须 fold 在此**。
	var x: int = raw
	for g in FOLD_GROUPS:
		var f_bp: int = fold_factor_bp(String(g), snap, crit)
		var before: int = x
		x = mul_bp_floor(x, f_bp)
		stages.append(_stage(String(g), SRC_GROUP_PREFIX + String(g), before, f_bp, x))
	var crit_mult_bp: int = fold_factor_bp(GROUP_CRIT, snap, crit)

	# ---- S7 variance → 全局 SCALE → 群殴 pincer → MIN_DAMAGE(floor) ----
	# **禁止先全乘后除**（§2.1）：≥4 个 bp 因子分子连乘 ≈ 4e22 > int64 → GDScript 静默回绕无异常。
	# 每步 sequential fold、每步经 checked mul_bp_floor。
	var b: int = x
	x = mul_bp_floor(x, int(rolls["var_bp"]))
	stages.append(_stage(STAGE_VARIANCE, SRC_VARIANCE, b, int(rolls["var_bp"]), x))
	b = x
	x = mul_bp_floor(x, int(consts["scale_bp"]))
	stages.append(_stage(STAGE_SCALE, SRC_SCALE, b, int(consts["scale_bp"]), x))
	b = x
	var pincer_factor_bp: int = BP_MAX + int(snap["pincer_bp"])
	x = mul_bp_floor(x, pincer_factor_bp)
	stages.append(_stage(STAGE_PINCER, SRC_PINCER, b, pincer_factor_bp, x))
	b = x
	x = maxi(x, min_damage)
	stages.append(_stage(STAGE_FLOOR, SRC_FLOOR, b, BP_MAX, x))

	# ---- S9 的量（护盾/实伤口径，§12）----
	# **immune 门（floor 之后独立布尔门，S4b 接线）**——不能用 ×0 乘数（会被 MIN_DAMAGE 顶回 1，§6-3）。
	# 免疫时主伤害直接归零（pre_shield=0）：absorbed/post_shield/hp_loss/overkill 全部随之级联归零，
	# S10 回流（基数=hp_loss）与 S11 反弹（基数=hp_loss）天然一并归零，无需额外分支（§6-3「主伤害与
	# 副伤害均归零」）。**不进 stages**——stages 只覆盖 S5–S7（raw 尺度乘性因子 + variance/scale/pincer/
	# floor），immune 是 S9 的独立布尔门，不是 fold 因子；immune 状态由返回值 `immune` 键单独携带，
	# 供 BattleSim 决定是否 emit `damage_immune` 事件。
	var immune: bool = bool(snap.get("immune", false))
	var pre_shield: int = 0 if immune else x
	var absorbed: int = mini(int(snap["shield"]), pre_shield)
	var post_shield: int = pre_shield - absorbed
	# **hp_loss ≠ state 扣血量**：现管线 `hp` 可扣成负（评审 High2 属实），S0 **保持该行为不变**（改成 clamp
	# 写入会动终态 hash = 破行为零变硬门）。hp_loss 是**派生的解释量**，只喂 S3 吸血 / S4b 反弹基数 / 实伤
	# 统计 / W1「这一下实际掉多少血」——剩 5 血挨 100 伤时 hp_loss=5（非 100），30% 吸血才回 1 而非 30。
	var hp_loss: int = mini(post_shield, maxi(int(snap["hp_before"]), 0))
	var overkill: int = post_shield - hp_loss

	# ---- S10 回流的原始量（lifesteal/qi_transfer，S3 接线；§10.3）----
	# **lifesteal**：基数 = hp_loss（§12 实伤口径，非 pre_shield/post_shield）。盾/铁布衫把 hp_loss 打到 0 →
	# 回流天然归零（「肉盾克吸血流」的 build 克制关系，非特判）。
	# **qi_steal**：S3 子决策——设计文档定义 `qi_loss = min(target_qi, drain)` 但未独立定义 `drain` 的来源；
	# 本管线复用 `hp_loss` 同一基数（lifesteal 用它做「回血依据」，qi_steal 用它做「可抽取上限」，两者对称、
	# 零额外 snapshot 输入）。`qi_loss` 先按 defender 现有内力封顶，`qi_transfer = qi_loss` 的 bp 分成——
	# **且这就是 defender 实际损失的量**（对称转移，非「defender 全额流失、attacker 只拿一部分」的有损模型：
	# 后者会在 `qi_steal_bp==0` 时仍需要额外判断才能让 defender 免于损失，前者的 defender 损失天然随
	# `mul_bp_floor(_, 0)==0` 归零，与 lifesteal/armor_pen 等全部既有字段「identity by construction」的
	# 纪律一致，见类头「S0 的中性常量」）。defender 0 qi 或 hp_loss=0（盾全吸/打尸体）→ qi_loss=0 →
	# qi_transfer=0（零转移、零掷骰，§9-4 北冥吸气）。
	var lifesteal: int = mul_bp_floor(hp_loss, int(snap["lifesteal_bp"]))
	var qi_loss: int = mini(int(snap["qi_before"]), hp_loss)
	var qi_transfer: int = mul_bp_floor(qi_loss, int(snap["qi_steal_bp"]))

	# ---- S11 非递归副伤害的原始量（reflect，S4b 接线；§10.3）----
	# 基数 = hp_loss（同 lifesteal，§12 实伤口径；immune 时 hp_loss=0 → 天然零反弹，无需特判）。定值直伤
	# 的 bp 分成——**是否真正命中 attacker**（走 attacker 侧 immune 门与护盾、clamp）需要 attacker 当前
	# state，本纯函数不读，落账在 BattleSim（同 S10 lifesteal/qi_transfer 的「pipeline 算数、BattleSim
	# 落账」分工）。
	var reflected: int = mul_bp_floor(hp_loss, int(snap.get("reflect_bp", 0)))

	# ---- S8 DamageResolution（纯计算终点）----
	return {
		"hit": true, "hit_bp": int(snap["hit_bp"]), "roll": int(snap["hit_roll"]),
		"crit": crit, "crit_roll": int(rolls.get("crit_roll", 0)), "crit_mult_bp": crit_mult_bp,
		"raw": raw,
		"stages": stages,
		"immune": immune,
		"pre_shield": pre_shield, "absorbed": absorbed, "post_shield": post_shield,
		"hp_loss": hp_loss, "overkill": overkill,
		# S10 回流 / S11 副伤害：lifesteal/qi_transfer/reflected 现均读内容来源（S3/S4b）。
		"lifesteal": lifesteal, "qi_transfer": qi_transfer, "reflected": reflected,
		"death_candidates": ([snap["defender"]] if int(snap["hp_before"]) - post_shield <= 0 else []),
	}


static func _stage(stage: String, source_id: String, before: int, factor_bp: int, after: int) -> Dictionary:
	return {"stage": stage, "source_id": source_id, "before": before, "factor_bp": factor_bp, "after": after}
