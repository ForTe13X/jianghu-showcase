extends GutTest
## S4 TagRegistry 单测（BACKLOG『tag 注册表校验测试』）。覆盖两个方向：
##   1) 注册表数据文件（res://data/tags/tag_registry.json）内容良构：域集合 = KNOWN_DOMAINS、每 tag snake_case、
##      域内无重复、跨域重复仅限白名单、GOLDEN 域计数冻结（防误增删 tag）；
##   2) TagRegistry 查表 API：is_registered / domains_of（含跨域）/ tags_in / all_domains / all_tags，
##      及 from_dict 结构守卫（未知域 / 未登记跨域重复 / 域内重复 → push_error 返回 null）。
## 注：tag 的 snake_case 文法与内容文件的 tag 引用登记校验归 content linter（BACKLOG C1，Python）；
## 本测试只断言 core 侧注册表本身良构 + 查表正确，不替代 C1。

const SNAKE := "^[a-z][a-z0-9_]*$"

# GOLDEN：各域 tag 计数（源自 docs/ids_and_tags.md §2）。误增删 tag 会在此变红。
const GOLDEN_DOMAIN_COUNTS := {
	"combat": 21, "world": 15, "economy": 17, "relationship": 10, "law": 11,
}
const GOLDEN_TOTAL_DISTINCT := 73   # 74 项 - contraband 跨 economy/law 计一次


func _reg() -> TagRegistry:
	var r := TagRegistry.load_default()
	assert_not_null(r, "默认注册表应能加载")
	return r


# ---------- 数据文件良构 ----------

func test_domains_match_known() -> void:
	var got: Array = _reg().all_domains()
	var expect: Array = []
	for d in TagRegistry.KNOWN_DOMAINS:
		expect.append(d)
	assert_eq(got, expect, "注册表域集合/顺序必须与 TagRegistry.KNOWN_DOMAINS 一致（drift 门）")


func test_golden_domain_counts() -> void:
	var r := _reg()
	for domain in GOLDEN_DOMAIN_COUNTS:
		assert_eq(r.tags_in(domain).size(), GOLDEN_DOMAIN_COUNTS[domain],
			"域 '%s' 的 tag 数应为冻结值 %d" % [domain, GOLDEN_DOMAIN_COUNTS[domain]])


func test_golden_total_distinct() -> void:
	assert_eq(_reg().all_tags().size(), GOLDEN_TOTAL_DISTINCT, "去重后总 tag 数应为冻结值")


func test_all_tags_snake_case() -> void:
	var re := RegEx.new()
	re.compile(SNAKE)
	for tag in _reg().all_tags():
		assert_not_null(re.search(tag), "tag '%s' 必须是 snake_case（%s）" % [tag, SNAKE])


func test_all_tags_sorted_and_deduped() -> void:
	var tags: Array = _reg().all_tags()
	var sorted_copy: Array = tags.duplicate()
	sorted_copy.sort()
	assert_eq(tags, sorted_copy, "all_tags 应按字典序")
	assert_eq(tags.size(), _dedup(tags).size(), "all_tags 应已去重")


func test_cross_domain_dups_only_whitelisted() -> void:
	# 每个 tag 只应属一个域，除白名单（contraband）外。捕捉意外跨域碰撞。
	var r := _reg()
	for tag in r.all_tags():
		var doms: PackedStringArray = r.domains_of(tag)
		if doms.size() > 1:
			assert_eq(tag, "contraband", "唯一允许跨域的 tag 应是 contraband，得到 '%s' 于 %s" % [tag, doms])


# ---------- 查表 API ----------

func test_is_registered() -> void:
	var r := _reg()
	assert_true(r.is_registered("palm"), "已登记 tag 应 is_registered")
	assert_true(r.is_registered("contraband"))
	assert_false(r.is_registered("not_a_real_tag"), "未登记 tag 应 false")
	assert_false(r.is_registered("Palm"), "大小写敏感：Palm 未登记")


func test_domains_of_single() -> void:
	assert_eq(Array(_reg().domains_of("palm")), ["combat"], "palm 属 combat")


func test_domains_of_cross_domain() -> void:
	# contraband 于 economy 与 law（域内含义不同），登记于 cross_domain_allowed。
	var doms: Array = Array(_reg().domains_of("contraband"))
	doms.sort()
	assert_eq(doms, ["economy", "law"], "contraband 应跨 economy/law")


func test_domains_of_unknown_empty() -> void:
	assert_eq(_reg().domains_of("nope").size(), 0, "未登记 tag 的 domains_of 应空")


func test_tags_in_content() -> void:
	var combat: PackedStringArray = _reg().tags_in("combat")
	assert_true(combat.has("sword") and combat.has("stealth"), "combat 应含 sword/stealth")
	assert_false(combat.has("theft"), "combat 不应含 law 的 theft")


func test_tags_in_unknown_domain_empty() -> void:
	assert_eq(_reg().tags_in("nonexistent").size(), 0, "未知域 tags_in 应空")


func test_domains_of_returns_copy() -> void:
	var r := _reg()
	var d := r.domains_of("contraband")
	d.append("mutated")
	assert_eq(r.domains_of("contraband").size(), 2, "domains_of 应返回副本，外部改动不回灌")


func test_tags_in_returns_copy() -> void:
	var r := _reg()
	var t := r.tags_in("relationship")
	var before := t.size()
	t.append("mutated")
	assert_eq(r.tags_in("relationship").size(), before, "tags_in 应返回副本")


# ---------- from_dict 结构守卫 ----------

func test_unknown_domain_rejected() -> void:
	assert_null(TagRegistry.from_dict({"domains": {"combat": ["sword"], "bogus": ["x"]}}), "未知域应返回 null")
	assert_push_error("未知域", "未知域应 push_error")


func test_intra_domain_dup_rejected() -> void:
	assert_null(TagRegistry.from_dict({"domains": {"combat": ["sword", "sword"]}}), "域内重复应返回 null")
	assert_push_error("重复", "域内重复 tag 应 push_error")


func test_unwhitelisted_cross_domain_dup_rejected() -> void:
	# 同一 token 跨域但不在 cross_domain_allowed → 视为意外碰撞，报错。
	assert_null(TagRegistry.from_dict({
		"cross_domain_allowed": [],
		"domains": {"combat": ["shared"], "world": ["shared"]},
	}), "未登记的跨域重复应返回 null")
	assert_push_error("cross_domain_allowed", "未登记的跨域重复应 push_error")


func test_whitelisted_cross_domain_dup_accepted() -> void:
	var r := TagRegistry.from_dict({
		"cross_domain_allowed": ["shared"],
		"domains": {"combat": ["shared"], "world": ["shared"]},
	})
	assert_not_null(r, "已登记白名单的跨域重复应接受")
	assert_eq(r.domains_of("shared").size(), 2)


func test_domain_value_not_array_rejected() -> void:
	assert_null(TagRegistry.from_dict({"domains": {"combat": "sword"}}), "域值非数组应返回 null")
	assert_push_error("必须是数组", "域值非数组应 push_error")


func test_missing_domains_rejected() -> void:
	assert_null(TagRegistry.from_dict({}), "缺 domains 应返回 null")
	assert_push_error("'domains' 必须是对象", "缺 domains 应 push_error")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(TagRegistry.new() is RefCounted)


func _dedup(arr: Array) -> Array:
	var seen := {}
	var out: Array = []
	for e in arr:
		if not seen.has(e):
			seen[e] = true
			out.append(e)
	return out
