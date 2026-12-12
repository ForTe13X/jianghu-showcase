class_name ClIdFormat
extends RefCounted
## crime_law_lab 内部 ID/实例格式校验小工具（本 lab 局部，**不改 core**）。纯静态、零依赖、不碰场景树
## （ADR-0002 #2 / CLAUDE.md #3）。
##
## **为何在本 lab 自带格式门（codex cycle#3 Finding 3）**：运行时罪案记录（`ClCrimeEvent` / `wanted.crimes`
## 台账）**无 content linter**（linter 只扫 data/ 下内容 def，不扫运行时实例）——内容 ID 的格式门在 linter，
## 但运行时实例 ID 的格式门只能落在 **loader**。故本工具为 CrimeEvent/WantedState 的 loader 提供**格式**校验
## （结构文法），与 CrimeLedger 的**存在性**校验（引用查表 ∈ crime_defs / ∈ world.tiles）分工——格式在
## 边界 loader、存在性在结算层。
##
## **格式权威 = docs/ids_and_tags.md §1**：
##   · 内容 ID `category.namespace.name[.variant]`（每段非空 snake_case `[a-z0-9_]`；namespace 可省白名单
##     含 crime/faction → 两段合法，如 `crime.theft`/`faction.six_doors`）。
##   · 运行时实例 ID `<kind>#<自增序号>` —— `crime#NNNNNN` = 字面 `crime#` + 恰好 6 位十进制数字。

## crime#NNNNNN 运行时实例 ID：字面 "crime#" + 恰好 6 位十进制数字。手工数位校验（不引 RegEx，确定性、
## 无编译期对象）——"crime#12345"(5 位)/"crime#abc"/"x"/中文/非串 一律 false。
static func is_crime_instance_id(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING:
		return false
	var s: String = value
	if not s.begins_with("crime#"):
		return false
	var digits: String = s.substr(6)   # "crime#" 长 6
	if digits.length() != 6:
		return false
	for i in digits.length():
		var c: int = digits.unicode_at(i)
		if c < 48 or c > 57:   # '0'(48)..'9'(57)
			return false
	return true


## 内容 ID 属某 category：首段严格 == category，其后为 1+ 个非空 snake_case 段（`[a-z0-9_]`，'.' 分隔）。
## 例：is_in_category("crime.theft","crime")=true；is_in_category("tile.qinghe.town","tile")=true；
##     is_in_category("faction.six_doors","faction")=true；is_in_category("theft","crime")=false。
static func is_in_category(value: Variant, category: String) -> bool:
	if typeof(value) != TYPE_STRING:
		return false
	var s: String = value
	var prefix: String = category + "."
	if not s.begins_with(prefix):
		return false
	return _is_snake_segments(s.substr(prefix.length()))


## 非空、'.' 分隔的 snake_case 段序列（每段非空且仅含 a-z / 0-9 / _）。空串 / 空段 / 非法字符 → false。
static func _is_snake_segments(rest: String) -> bool:
	if rest.is_empty():
		return false
	for seg in rest.split("."):
		var s: String = seg
		if s.is_empty():
			return false
		for i in s.length():
			var c: int = s.unicode_at(i)
			var ok: bool = (c >= 97 and c <= 122) or (c >= 48 and c <= 57) or c == 95   # a-z / 0-9 / _
			if not ok:
				return false
	return true
