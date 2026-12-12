class_name ClWantedState
extends RefCounted
## 玩家通缉聚合状态（crime_law_lab 产出类型，CL2 第二棒）。纯数据 RefCounted + 归一化 loader + 形状校验
## + 派生纯函数，不依赖 Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段级设计权威 = crime_law_lab/CONTRACT.md
## 的 WantedState 条目 + 「GameState 落点」段（决策 #2 顶层 `wanted` 子树）。
##
## 定位：砍价版支柱二「简化犯罪追捕」的**玩家侧聚合**——活在 canonical GameState 树的**顶层 `wanted`
## 子树**（与 current_day/player_tile/world 同级，玩家属性随行者走遍江湖，非 tile 属性）。CL1 CrimeDef 定义
## 「一种罪行给多少点」，本类定义「玩家累积成什么」。首个写入者 = CL3 CrimeLedger.commit（抬 points），
## 衰减推进者 = CL4 LawSim.day_tick——本 CL2 只定**子树形状 + 派生函数 + 档位阈值**，不产 WorldDelta。
##
## **分工（同 skeleton SkeletonGameState.is_valid 的「消费层管形状、core 只管完整性 hash」）**：core
## SaveManager 只保证「Dictionary + canonical（可 StateHash）」，不认识 wanted 的字段；wanted 的**结构**由
## 本类 is_valid 把关（strict shape gate），归一化由 from_dict 做（宽松回收 whole-float）。二者分工同
## SkeletonGameState（is_valid 严格 TYPE_INT）+ ClCrimeDef（from_dict 经 CoreNum.coerce_int 回收）。
##
## **派生纪律（不留悬空派生字段，同 combat「派生字段不进 canonical state 除非重算」）**：wanted_tier / bounty
## 是 wanted_points（+ 累加 bounty_delta）的**纯函数**（tier_of / bounty_for，静态零副作用零 RNG）——但仍
## **持久化进子树**（进 StateHash、UI 直读免重算）。保持一致是**写入者**（CL3/CL4）的职责：每次改 points
## 后在**同一批 delta 内** op:set 重写 tier/bounty。本类 is_valid **只校验 shape + 枚举成员**，不校验
## 「tier == tier_of(points)」一致性（那会把 shape 门耦合进阈值表具体数值 → 脆；一致性靠写入者纪律 +
## CL6 --crimesim golden 兜）。
##
## **数值纪律（ADR-0002 #4，跨平台位级确定）**：全整数/定点（档位/绝对量），禁浮点/超越函数/RNG（CL1–CL3
## 零 RNG，追捕掷骰递延 CL4b，见 CONTRACT 决策 #1）。JSON 数字均解析为 float，故 from_dict 经
## CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud；is_valid 则要求已 canonical
## 的 strict TYPE_INT（同 SkeletonGameState.is_valid）。
##
## **档位阈值单一权威分工（同 world terrain registry + 代码常量 drift 锁）**：tier_of 的阈值表是**代码常量**
## TIER_THRESHOLDS（纯函数须编译期可用，不能运行时读 JSON 违「无副作用」）；registry JSON
## data/registries/wanted_tier_registry.json 是**机器可读单一权威**（枚举 + min_points），二者由
## test_wanted_state.gd 的 drift 门锁死（TIERS/min_points ↔ registry rules[]）。**注**：wanted_tier 是运行时
## **状态**字段（非 data/ 下的内容 def），无 content 集经 check_content R5 消费之——枚举合法性由 loader
## 内 TIERS 校验 + drift 门保证，非 R5（R5 只作用于被扫描的内容文件）。若日后 tier 需携带丰富数据（每档
## 悬赏/执法响应参数）→ 从 registry 升级为 WantedTierDef 内容类型（需给 `wanted` 加 ids_and_tags §1
## namespace 可省白名单，CONTRACT 决策 fork，暂不做）。

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫 + is_valid 完整性）。
## **无 schema_version**：wanted 是 GameState 的**子树**（同 world 子树），版本轴归 GameState.schema_version
## 单一持有，子树不各自开版本（避免多版本轴混淆）。
const WANTED_KEYS: PackedStringArray = [
	"wanted_points", "wanted_tier", "bounty",
	"heat_by_faction", "crimes", "last_crime_day",
]

## 通缉档位闭集词库（**代码侧枚举权威**，顺序 = 严重度递增；与 registry rules[].id 由 drift 门锁死）。
## 5 档：clean（清白）/ suspect（疑犯）/ wanted（通缉）/ notorious（恶名）/ kill_on_sight（格杀勿论）。
const TIERS: PackedStringArray = ["clean", "suspect", "wanted", "notorious", "kill_on_sight"]

## 档位阈值表（min_points 升序；tier_of 的纯函数数据源）。**首拍常量 provisional**（同
## WorldTick.LAW_HEAT_DECAY_PER_DAY 首拍 + WT6b 调参先例，正式平衡归 CL6 --crimesim 实测调参）。
## 与 registry 的 rules[].min_points drift 锁死。选值参照 CL1 seed 的 wanted_delta（theft 10 / assault 30 /
## murder 100 / jailbreak 150）：单次盗窃(10)仍 clean、一次斗殴(30)入 suspect、一次杀人(100)formally wanted、
## 约三次重罪(300)notorious、成串命案(800)格杀勿论。
const TIER_THRESHOLDS: Array = [
	["clean", 0],
	["suspect", 30],
	["wanted", 100],
	["notorious", 300],
	["kill_on_sight", 800],
]

## 各档「标准悬赏底价」（bounty_for 的 tier 侧贡献；官府对该恶名等级张贴的**常备**赏格，独立于具体罪案）。
## **首拍常量 provisional**（同上）。clean/suspect 无常备赏格（=0，只计具体罪案累加）；wanted+ 起官府张贴
## 递增常备赏。bounty 模型 = **加性混合**：bounty = TIER_BASE_BOUNTY[tier] + 累加的 bounty_delta（见
## bounty_for）——CONTRACT「派生自 tier + 累加的 bounty_delta」的落地（决策 fork 见类注释与 STATUS）。
const TIER_BASE_BOUNTY: Dictionary = {
	"clean": 0,
	"suspect": 0,
	"wanted": 100,
	"notorious": 500,
	"kill_on_sight": 2000,
}

## INT64 上界（== 2^63−1）。bounty_for_checked 防溢出用（codex cycle#3 Finding 1）。十进制字面量安全
## （hex > INT64_MAX 会被 GDScript 拒，见 MEMORY gdscript-toolchain-gotchas）。
const INT64_MAX: int = 9223372036854775807

## 「可选、整数、>= min、有默认」的标量字段（成员名 == 键名）：key -> [min, default]。
## wanted_tier（派生枚举）/ heat_by_faction（map）/ crimes（array）另有专门校验，不在此表。
const INT_FIELDS := {
	"wanted_points": [0, 0],
	"bounty": [0, 0],
	"last_crime_day": [0, 0],
}

var wanted_points: int = 0                    # 罪行累加点（CL3 CrimeLedger 抬升 / CL4 LawSim 衰减；>= 0，无上界）
var wanted_tier: String = "clean"             # 派生档位（tier_of(wanted_points)；持久化，写入者保持一致）
var bounty: int = 0                           # 当前悬赏额（派生：tier 常备赏 + 累加 bounty_delta；绝对量 >= 0）
var heat_by_faction: Dictionary = {}          # {faction.* : int >= 0} 各势力记仇度（砍价版仅 faction.six_doors；键 canonical 字母序，键不受 R5）
var crimes: Array = []                        # string[] 罪案实例 ID（crime#NNNNNN 台账；防御性拷贝）
var last_crime_day: int = 0                   # 最近犯案日（LawSim 衰减计时锚；>= 0）


## 全新游戏的空 wanted 子树（CL7 skeleton new_game 播种落点，同 WT4 播 current_day:0 的纪律）。
## 派生字段在 points=0 时天然一致（clean / bounty 0）。返回 canonical dict（进 GameState 顶层 `wanted`）。
static func new_empty() -> Dictionary:
	return {
		"wanted_points": 0,
		"wanted_tier": "clean",
		"bounty": 0,
		"heat_by_faction": {},
		"crimes": [],
		"last_crime_day": 0,
	}


static func from_dict(raw: Dictionary) -> ClWantedState:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典 bug），必须报错。
	for key in raw:
		if not WANTED_KEYS.has(key):
			push_error("ClWantedState.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(WANTED_KEYS)])
			return null

	var w := ClWantedState.new()

	# 一批 optional int >= min 字段（wanted_points / bounty / last_crime_day）。
	for key in INT_FIELDS:
		var spec: Array = INT_FIELDS[key]
		var v: Variant = _opt_int(raw, key, spec[0], spec[1])
		if v == null:
			return null
		w.set(key, v)

	# wanted_tier：派生枚举，可选默认 "clean"，present 时须 ∈ TIERS（loader 内枚举校验，非 registry 运行时依赖）。
	# **不重算**（不 = tier_of(points)）：接受写入者存的值，一致性靠写入者纪律（见类注释）。
	if raw.has("wanted_tier"):
		var tier: Variant = raw["wanted_tier"]
		if typeof(tier) != TYPE_STRING or not TIERS.has(tier):
			push_error("ClWantedState.from_dict: 'wanted_tier' 必须 ∈ %s，得到 %s" % [", ".join(TIERS), tier])
			return null
		w.wanted_tier = tier

	# heat_by_faction：{非空 String 键 → int >= 0}，canonical 字母序，防御性拷贝。键不受 R5（opaque faction ID）。
	if raw.has("heat_by_faction"):
		var heat: Variant = _heat_map(raw["heat_by_faction"])
		if heat == null:
			return null
		w.heat_by_faction = heat

	# crimes：string[]（crime#NNNNNN 实例 ID 台账），可选默认空，防御性拷贝。**codex cycle#3 Finding 3：
	# 不只查「是字符串」，加 crime#NNNNNN 格式门**（存档加载第二道门——与 CL3 CrimeEvent 产出方格式门对偶，
	# 双侧兜住台账 ID 结构；坏格式的存档在加载边界 fail-loud）。
	if raw.has("crimes"):
		var arr: Variant = _crime_id_array(raw["crimes"])
		if arr == null:
			return null
		w.crimes = arr

	return w


## canonical 序列化：按 WANTED_KEYS 固定顺序输出全字段（含默认），供 round-trip / state_hash / new_game 消费。
## heat_by_faction 键按字母序（from_dict 已排；此处再排一次防手工构造对象后未经 from_dict 的场景）。
func to_dict() -> Dictionary:
	return {
		"wanted_points": wanted_points,
		"wanted_tier": wanted_tier,
		"bounty": bounty,
		"heat_by_faction": _sorted_dict(heat_by_faction),
		"crimes": crimes.duplicate(),
		"last_crime_day": last_crime_day,
	}


static func from_json_string(text: String) -> ClWantedState:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("ClWantedState.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


# ---------- 形状校验（strict shape gate，同 SkeletonGameState.is_valid） ----------

## wanted 子树 v0 结构校验（core 完整性校验之上的 schema 层，消费层管形状）。要求已 canonical 的严格
## TYPE_INT（whole-float 回收是 from_dict 的活，不是本门的）。**空 wanted 合法**（new_empty 播种）。
## 拒绝面：非 dict / 未知键 / 缺字段 / 非整数 / 负值 / wanted_tier 非法枚举 / heat_by_faction 键非非空串或值
## 非 int>=0 / crimes 元素非 crime#NNNNNN（Finding 3：格式门，不只查「是字符串」）。**不校验派生一致性**
## （tier == tier_of(points)）——见类注释「派生纪律」。
## CL7 skeleton 集成时由 SkeletonGameState.is_valid 传 state["wanted"] 调用本函数（同 world.tiles 深校验分工）。
static func is_valid(wanted: Variant) -> bool:
	if typeof(wanted) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = wanted
	for k in d:
		if not WANTED_KEYS.has(k):
			return false
	for k in WANTED_KEYS:
		if not d.has(k):
			return false
	# 三个 int 字段：strict TYPE_INT + 非负。
	for k in INT_FIELDS:
		if typeof(d[k]) != TYPE_INT or int(d[k]) < 0:
			return false
	# wanted_tier：非空 String + ∈ TIERS（枚举成员）。
	if typeof(d["wanted_tier"]) != TYPE_STRING or not TIERS.has(d["wanted_tier"]):
		return false
	# heat_by_faction：{非空 String 键 → strict TYPE_INT >= 0}。
	if typeof(d["heat_by_faction"]) != TYPE_DICTIONARY:
		return false
	var heat: Dictionary = d["heat_by_faction"]
	for fk in heat:
		if typeof(fk) != TYPE_STRING or (fk as String).is_empty():
			return false
		if typeof(heat[fk]) != TYPE_INT or int(heat[fk]) < 0:
			return false
	# crimes：数组，元素均匹配 crime#NNNNNN（Finding 3：strict shape gate 也校验实例 ID 格式，不只查
	# 「是字符串」——is_crime_instance_id 内含 TYPE_STRING 检查）。
	if typeof(d["crimes"]) != TYPE_ARRAY:
		return false
	for c in (d["crimes"] as Array):
		if not ClIdFormat.is_crime_instance_id(c):
			return false
	return true


# ---------- 派生纯函数（静态，无副作用，零 RNG；供 CL3 CrimeLedger / CL4 LawSim 每次改 points 后重算） ----------

## wanted_points → wanted_tier（阈值表驱动，同 points → 同 tier）。TIER_THRESHOLDS 升序，取「points 满足的
## 最高阈值档」。points < suspect 阈值（含 <0 的退化输入）→ clean（TIERS[0] 兜底）。纯确定性整数比较。
static func tier_of(points: int) -> String:
	var result: String = TIERS[0]
	for entry in TIER_THRESHOLDS:
		if points >= int(entry[1]):
			result = String(entry[0])
	return result


## (tier, 累加的 bounty_delta) → 当前悬赏额。**加性混合模型**（provisional）：
##   bounty = TIER_BASE_BOUNTY[tier]（该恶名等级的常备张贴赏） + accumulated（具体罪案 bounty_delta 累加）。
## 同时使用两个入参（honors 签名 + CONTRACT「派生自 tier + 累加」）；两个退化 fork 均被涵盖：TIER_BASE 全 0
## → 纯累加；忽略 accumulated → 纯档位派生。CL6 --crimesim 调参入口。未知 tier → push_error 返回
## max(0,accumulated)（降级不崩，仍非负）。accumulated < 0（不应发生）→ floor 0。
static func bounty_for(tier: String, accumulated: int) -> int:
	var acc: int = max(0, accumulated)
	if not TIER_BASE_BOUNTY.has(tier):
		push_error("ClWantedState.bounty_for: 未知档位 '%s'（允许：%s）" % [tier, ", ".join(TIERS)])
		return acc
	return int(TIER_BASE_BOUNTY[tier]) + acc


## bounty_for 的**防溢出版本**（codex cycle#3 Finding 1）：`TIER_BASE_BOUNTY[tier] + accumulated` 若溢出
## INT64（acc > INT64_MAX − base）→ push_error 返回 **null**（供 CrimeLedger 在系统边界 fail-loud，不静默
## 溢出为负破坏「bounty 非负」不变量）。**normal 路径逐位一致于 bounty_for**（accumulated 远小于 INT64_MAX
## 时 base + acc 不溢出）。未知 tier 同 bounty_for（push_error + 降级 max(0,accumulated)，非溢出情形返回 int）。
## 返回 Variant：正常/未知 tier 为 int，仅**溢出**为 null。
static func bounty_for_checked(tier: String, accumulated: int) -> Variant:
	var acc: int = max(0, accumulated)
	if not TIER_BASE_BOUNTY.has(tier):
		push_error("ClWantedState.bounty_for_checked: 未知档位 '%s'（允许：%s）" % [tier, ", ".join(TIERS)])
		return acc
	var base: int = int(TIER_BASE_BOUNTY[tier])
	if acc > INT64_MAX - base:
		push_error("ClWantedState.bounty_for_checked: bounty 溢出（base=%d + accumulated=%d > INT64_MAX）—— near-max 疑为 corrupt state，fail-loud" % [base, acc])
		return null
	return base + acc


## bounty_for 的**逆**：从持久化的 (tier, bounty) 还原「累加的 bounty_delta」（accumulated）。加性混合模型下
## bounty = TIER_BASE_BOUNTY[tier] + accumulated，故 accumulated = bounty − TIER_BASE_BOUNTY[tier]，floor 0
## （防旧档 base 高于持久 bounty 的退化输入）。**CL3 accumulated 落账机制定案**：accumulated **不独立存字段**
## （避第二事实源），每次 commit 时由本函数从旧 (tier, bounty) 还原 → 加本次 bounty_delta → 再经
## bounty_for(new_tier, …) 重算写回 bounty，使单一 bounty 字段自洽。round-trip 不变式（accumulated >= 0 时）：
## bounty_for(t, accumulated_from(t, b)) == b。forward(bounty_for)+inverse(本函数) 同置一处 → CL6 调参改
## 模型时两侧同步改，CrimeLedger 不触碰 TIER_BASE_BOUNTY 内部。未知 tier → push_error 返回 max(0, bounty)
## （降级：视作无常备赏基底，仍非负）。
static func accumulated_from(tier: String, bounty: int) -> int:
	if not TIER_BASE_BOUNTY.has(tier):
		push_error("ClWantedState.accumulated_from: 未知档位 '%s'（允许：%s）" % [tier, ", ".join(TIERS)])
		return max(0, bounty)
	return max(0, bounty - int(TIER_BASE_BOUNTY[tier]))


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("ClWantedState.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("ClWantedState.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


## heat_by_faction 归一化：{非空 String 键 → int >= 0}，键按字母序（canonical），值经 coerce_int 回收 whole-float。
## 键非非空串 / 值非整数 / 值负 → push_error 返回 null。
static func _heat_map(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("ClWantedState.from_dict: 'heat_by_faction' 必须是 Dictionary")
		return null
	var src: Dictionary = value
	var keys: Array = src.keys()
	keys.sort()
	var out: Dictionary = {}
	for k in keys:
		if typeof(k) != TYPE_STRING or (k as String).is_empty():
			push_error("ClWantedState.from_dict: 'heat_by_faction' 键必须是非空字符串，得到 %s" % [k])
			return null
		var v: Variant = CoreNum.coerce_int(src[k])
		if v == null:
			push_error("ClWantedState.from_dict: 'heat_by_faction.%s' 必须是整数，得到 %s" % [k, src[k]])
			return null
		if (v as int) < 0:
			push_error("ClWantedState.from_dict: 'heat_by_faction.%s' 必须 >= 0，得到 %d" % [k, v])
			return null
		out[k] = v
	return out


## crimes 台账归一化（Finding 3）：数组、元素均匹配 crime#NNNNNN（运行时实例 ID 格式，ClIdFormat），
## 防御性拷贝。非数组 / 元素非串 / 元素格式非法 → push_error 返回 null。
static func _crime_id_array(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("ClWantedState.from_dict: 'crimes' 必须是数组")
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("ClWantedState.from_dict: 'crimes' 元素必须是字符串，得到 %s" % [e])
			return null
		if not ClIdFormat.is_crime_instance_id(e):
			push_error("ClWantedState.from_dict: 'crimes' 元素必须匹配 crime#NNNNNN（crime# + 6 位数字），得到 %s" % [e])
			return null
		out.append(e)
	return out


## dict 键按字母序重排（canonical / golden 友好）——to_dict 的 heat_by_faction 保序。
static func _sorted_dict(src: Dictionary) -> Dictionary:
	var keys: Array = src.keys()
	keys.sort()
	var out: Dictionary = {}
	for k in keys:
		out[k] = src[k]
	return out
