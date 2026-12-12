class_name TagRegistry
extends RefCounted
## 全项目共享 tag 词库（closed vocabulary）的运行时注册表。纯数据 + 归一化 loader，不依赖 Node/场景树（ADR-0002 #2）。
## 权威 = res://data/tags/tag_registry.json（机器可读单一权威；docs/ids_and_tags.md §2 为其散文伴生）。
##
## 定位：这是**有界枚举查表**（tag 是否登记 / 属哪个域），不是开放文法解析——与「core 不绑 ID 的
## category.namespace.name 文法」不冲突（那条针对开放格式，见 core_lab/STATUS）。tag 的 snake_case 文法校验、
## 以及内容文件的 tag 引用是否登记，归 content linter（BACKLOG C1，Python）——本类只做 closed-set 查表，
## 故 loader 不强制 snake_case（那是数据内容校验，由 test_tag_registry 对本数据文件断言）。
##
## 跨域复用：同一 token 可出现在多个域（如 contraband 于 economy/law，域内含义不同），但必须登记于
## cross_domain_allowed 白名单——否则视为意外碰撞，push_error 返回 null（防止拼错 token 悄悄落入两个域）。

const DEFAULT_PATH := "res://data/tags/tag_registry.json"

## 已知域集合（唯一权威，顺序固定；与 registry JSON 的 domains 键集合由 test_tag_registry 的 drift 门锁死）。
const KNOWN_DOMAINS: PackedStringArray = [
	"combat", "world", "economy", "relationship", "law",
]

var _domain_tags: Dictionary = {}    # domain(String) -> PackedStringArray（保留登记顺序）
var _tag_domains: Dictionary = {}    # tag(String) -> Array[String]（可跨域，故为列表）
var _cross_domain_allowed: PackedStringArray = []


## 从默认权威路径加载。文件缺失 / 顶层非对象 push_error 返回 null。
static func load_default() -> TagRegistry:
	return load_from_path(DEFAULT_PATH)


static func load_from_path(path: String) -> TagRegistry:
	if not FileAccess.file_exists(path):
		push_error("TagRegistry.load_from_path: 找不到注册表文件 '%s'" % path)
		return null
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("TagRegistry.load_from_path: 顶层必须是 JSON 对象 '%s'" % path)
		return null
	return from_dict(parsed)


## 从数据 dict 归一化构造。结构守卫（fail-loud，数据源自文件、release 也失败——与 Stats/CharacterState 同风格）：
## 未知域 / 域值非数组 / tag 非字符串 / 域内 tag 重复 / 未登记的跨域重复 → push_error 返回 null。
static func from_dict(raw: Dictionary) -> TagRegistry:
	var domains_raw: Variant = raw.get("domains", null)
	if typeof(domains_raw) != TYPE_DICTIONARY:
		push_error("TagRegistry.from_dict: 'domains' 必须是对象")
		return null

	var r := TagRegistry.new()

	var allowed_raw: Variant = raw.get("cross_domain_allowed", [])
	if typeof(allowed_raw) != TYPE_ARRAY:
		push_error("TagRegistry.from_dict: 'cross_domain_allowed' 必须是数组")
		return null
	for a in allowed_raw:
		if typeof(a) != TYPE_STRING:
			push_error("TagRegistry.from_dict: 'cross_domain_allowed' 元素必须是字符串，得到 %s" % a)
			return null
		r._cross_domain_allowed.append(a)

	for domain in domains_raw:
		if not KNOWN_DOMAINS.has(domain):
			push_error("TagRegistry.from_dict: 未知域 '%s'（允许：%s）" % [domain, ", ".join(KNOWN_DOMAINS)])
			return null
		var tags_raw: Variant = domains_raw[domain]
		if typeof(tags_raw) != TYPE_ARRAY:
			push_error("TagRegistry.from_dict: 域 '%s' 的值必须是数组" % domain)
			return null
		var tag_list: PackedStringArray = []
		var seen := {}
		for t in tags_raw:
			if typeof(t) != TYPE_STRING:
				push_error("TagRegistry.from_dict: 域 '%s' 的 tag 必须是字符串，得到 %s" % [domain, t])
				return null
			if seen.has(t):
				push_error("TagRegistry.from_dict: 域 '%s' 内 tag '%s' 重复" % [domain, t])
				return null
			seen[t] = true
			tag_list.append(t)
			if not r._tag_domains.has(t):
				r._tag_domains[t] = []
			(r._tag_domains[t] as Array).append(domain)
		r._domain_tags[domain] = tag_list

	# 跨域重复的 tag 必须在白名单中，否则视为意外碰撞。
	for t in r._tag_domains:
		var doms: Array = r._tag_domains[t]
		if doms.size() > 1 and not r._cross_domain_allowed.has(t):
			push_error("TagRegistry.from_dict: tag '%s' 跨域出现于 %s，但未登记于 cross_domain_allowed" % [t, doms])
			return null

	return r


## tag 是否已登记（任一域）。
func is_registered(tag: String) -> bool:
	return _tag_domains.has(tag)


## tag 所属的域（可能多个）；未登记返回空。返回副本，外部改动不回灌。
func domains_of(tag: String) -> PackedStringArray:
	var out: PackedStringArray = []
	if not _tag_domains.has(tag):
		return out
	for d in (_tag_domains[tag] as Array):
		out.append(d)
	return out


## 某域下的全部 tag（登记顺序）；未知域返回空。返回副本。
func tags_in(domain: String) -> PackedStringArray:
	if not _domain_tags.has(domain):
		return PackedStringArray()
	return (_domain_tags[domain] as PackedStringArray).duplicate()


## 已登记的域（按 KNOWN_DOMAINS 固定顺序）。
func all_domains() -> PackedStringArray:
	var out: PackedStringArray = []
	for d in KNOWN_DOMAINS:
		if _domain_tags.has(d):
			out.append(d)
	return out


## 全部已登记 tag 的去重并集（按字典序，稳定）。
func all_tags() -> PackedStringArray:
	var keys: Array = _tag_domains.keys()
	keys.sort()
	var out: PackedStringArray = []
	for k in keys:
		out.append(k)
	return out
