class_name MobModifiers
extends RefCounted
## 群殴修正（mob-combat corrections）原语（combat_lab C6）。COMBAT_DESIGN §1「群殴压迫感」的数值化：
## 包围（surround）→ 受击方闪避下降；夹击（pincer）→ 攻击方增伤；压制（suppression）→ 被围者命中/行动经济下降；
## 增援波次（reinforce）→ 在场上限闸门。全部落为**整数万分比**（basis points，10000 = 100%；CLAUDE.md #3）。
## 纯静态、确定性、不依赖 Node/场景树、不消费 RNG（同 QiModel/EscapeModel 惯例 / ADR-0002 #2/#4）。
##
## 归属边界（与 QiModel/EscapeModel 同构——本类只**算出**修正值，**不施加**）：
##   - 修正**施加**（命中掷骰减闪避 / 伤害掷骰乘增伤）归 C7 BattleSim 结算层（「数值修正落结算层」）；
##     本类只把 BattleView 的拓扑/邻接几何折算为一个 bp 数，供结算层消费——执行器/本类都不掷骰。
##   - 几何来源**复用 BattleView**（is_surrounded / enemy_contact_count / adjacent_enemy_count，C3/C5 落地）——
##     本类**不新增几何**，只做「几何 → 修正 bp」的整数折算（STATUS「复用 BattleView 几何」）。
##   - **增援波次**：本类只给在场上限闸门原语（reinforce_slots_open）；波次表（谁/何时进场，reinforce_zones 落点）
##     在 EncounterSetup + C7 结算循环驱动，本类不做（同 EscapeModel 每回合驱动归 C7）。
##
## 数值纪律：全整数、非负、上界夹取；非法输入 fail-loud 返回安全值（0）。所有 *_BP 默认值 = **首轮定标**
## （C8 参数扫描调群殴断言 4/6 的旋钮），不设精确 golden 门（战斗层用结构不变量 + 统计断言，SPEC §机制验收）。

## 万分比满值（10000 = 100%），与 SkillDef effect.chance / accuracy_mod 同制。
const BASIS_POINTS_MAX: int = 10000

## 被围（is_surrounded：所在 zone 邻接 >=2 敌方接触边）时，受击方闪避的下降量（bp）。断言 6「surrounded 回合受击
## 显著更高」的载体：C7 命中掷骰从受击方闪避里减去本值 → 命中率上升。首轮定标 20%。
const SURROUND_EVASION_PENALTY_BP: int = 2000

## 夹击（pincer）判定：受击方被 >= 此数攻击方单位近战邻接（对向两边同时受击，COMBAT_DESIGN §1）。
## 与 is_surrounded 的「>=2 敌方接触边」同阈值（2），但 pincer 数**在场单位**（随歼灭而降）、surround 数**拓扑边**。
const PINCER_MIN_ATTACKERS: int = 2

## 夹击成立时，攻击方对该受击方的增伤（bp）。逸剑「背击 +50% 伤害」锚点（T1 无朝向 → 以「被 >=2 人夹」近似
## 背/侧击的几何，COMBAT_DESIGN §1 夹击重定义）。C7 伤害掷骰乘 (1 + bonus/10000)。首轮定标 +50%。
const PINCER_DAMAGE_BONUS_BP: int = 5000

## 压制/行动经济：每**多**一个近战邻接敌（超过第 1 个）对被围者命中的下降量（bp）。0~1 敌 = 不压制；
## 2 敌 = 1 档……行动经济惩罚随围攻人数线性上升（UO「双方 AP 耗尽比伤害」的被围侧对应物）。首轮定标每档 10%。
const SUPPRESSION_PER_EXTRA_PINNER_BP: int = 1000

## 压制命中下降的上界（bp），防被 N 人围时命中归零。首轮定标封顶 30%。
const SUPPRESSION_MAX_BP: int = 3000


## 包围闪避惩罚：受击方 defender 所在 zone 被围（is_surrounded）→ 返回 SURROUND_EVASION_PENALTY_BP，否则 0。
## surrounded 是**拓扑属性**（取决于所在 zone owner 邻接，与在场单位数无关，锚定 test_tactical_map_spec 定义）——
## 故只要 defender 在被围 zone 即受罚，独立于当前有几个敌在场。view/defender 非法 → push_error 返回 0（fail-loud）。
static func surround_evasion_penalty(view: BattleView, defender_id: String) -> int:
	if view == null or not view.has_unit(defender_id):
		push_error("MobModifiers.surround_evasion_penalty: view/defender 非法")
		return 0
	return SURROUND_EVASION_PENALTY_BP if view.is_surrounded(view.zone_of(defender_id)) else 0


## 夹击增伤：attacker 对 defender 的增伤 bp。成立判据（全满足）：
##   ① attacker/defender 存在且**异侧**；② attacker 近战邻接 defender（zone-hop <= 1）；
##   ③ defender 被 >= PINCER_MIN_ATTACKERS 个攻击方单位近战邻接（view.adjacent_enemy_count(defender) 数 defender
##      的敌 = 攻击方一侧的在场单位）。成立 → PINCER_DAMAGE_BONUS_BP，否则 0。
## attacker 必须是夹击者之一（②）——单独一个远程敌不因队友在别处夹而白嫖增伤。view/单位非法 → push_error 返回 0。
static func pincer_damage_bonus(view: BattleView, attacker_id: String, defender_id: String) -> int:
	if view == null or not view.has_unit(attacker_id) or not view.has_unit(defender_id):
		push_error("MobModifiers.pincer_damage_bonus: view/attacker/defender 非法")
		return 0
	if view.side_of(attacker_id) == view.side_of(defender_id):
		return 0                                          # 同侧无夹击
	var hop: int = view.unit_hops(attacker_id, defender_id)
	if hop < 0 or hop > 1:
		return 0                                          # attacker 不在近战邻接 → 非夹击者
	if view.adjacent_enemy_count(defender_id) < PINCER_MIN_ATTACKERS:
		return 0                                          # defender 未被 >=2 人夹
	return PINCER_DAMAGE_BONUS_BP


## 压制命中惩罚：uid 被 N 个敌近战邻接（view.adjacent_enemy_count）→ 命中下降 (N-1)*PER，封顶 MAX。
## 0~1 敌 = 0（单挑不压制）；2 敌 = PER；……线性到 SUPPRESSION_MAX_BP 封顶。uid 非法 → push_error 返回 0。
static func suppression_accuracy_penalty(view: BattleView, uid: String) -> int:
	if view == null or not view.has_unit(uid):
		push_error("MobModifiers.suppression_accuracy_penalty: view/uid 非法")
		return 0
	var extra: int = max(view.adjacent_enemy_count(uid) - 1, 0)
	return min(extra * SUPPRESSION_PER_EXTRA_PINNER_BP, SUPPRESSION_MAX_BP)


## 增援在场闸门：当前在场敌数 onfield_count 对上限 cap，还能进场几个 = max(cap - onfield_count, 0)。
## 「杀一个来两个」的排队闸门（COMBAT_DESIGN §1；cap = TacticalMapSpec.enemy_max_onfield）。返回 >=0 的空位数。
## **只做上限算术**——「哪一波/哪个单位/从哪个 reinforce_zone 进场」由 EncounterSetup 波次表 + C7 结算循环驱动，
## 本原语不碰（同 EscapeModel 每回合驱动归 C7）。cap<0 = 装配 bug，fail-loud 视为 0；onfield<0 夹到 0。
static func reinforce_slots_open(onfield_count: int, cap: int) -> int:
	if cap < 0:
		push_error("MobModifiers.reinforce_slots_open: cap(%d) 必须非负" % cap)
		cap = 0
	return max(cap - max(onfield_count, 0), 0)
