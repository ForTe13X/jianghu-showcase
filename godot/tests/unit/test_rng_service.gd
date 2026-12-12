extends GutTest
## S2 RngService/RngStream 单测。核心母题（core_lab 纪律）双向覆盖：
##   1) 同 seed 同序列（可复现）
##   2) 命名流间隔离（消费 A 流不改 B 流序列）
## 另覆盖 API 契约：next_int 闭区间、pick_weighted 加权确定性/分布、
## shuffle_sorted_keys 的确定性 + 插入顺序无关（ADR-0002 §3 规范化）、种子派生互异、结构约束（RefCounted）。

const SEQ_LEN := 20


func _draw(s: RngStream, n: int) -> Array:
	var out: Array = []
	for i in n:
		out.append(s.next_int(1, 1_000_000))
	return out


# ---------- 母题 1：同 seed 同序列 ----------

func test_same_seed_same_sequence() -> void:
	var a := RngService.new(42)
	var b := RngService.new(42)
	assert_eq(_draw(a.stream("battle"), SEQ_LEN), _draw(b.stream("battle"), SEQ_LEN),
		"同 world_seed 同流应产生同序列")


func test_different_seed_differs() -> void:
	var a := _draw(RngService.new(1).stream("battle"), SEQ_LEN)
	var b := _draw(RngService.new(2).stream("battle"), SEQ_LEN)
	assert_ne(a, b, "不同 world_seed 应产生不同序列")


func test_negative_and_zero_seed_ok() -> void:
	# world_seed 允许负数/零（派生走两补环绕），且仍可复现。
	assert_eq(_draw(RngService.new(0).stream("loot"), 10), _draw(RngService.new(0).stream("loot"), 10))
	assert_eq(_draw(RngService.new(-999).stream("loot"), 10), _draw(RngService.new(-999).stream("loot"), 10))


# ---------- 母题 2：命名流间隔离 ----------

func test_stream_isolation_consume_does_not_perturb_others() -> void:
	# 在 svc_a 上先大量消费 battle 流，再读 tile 流；
	# 与在干净的 svc_b 上直接读 tile 流对比 —— 必须完全一致。
	var svc_a := RngService.new(99)
	for i in 50:
		svc_a.stream("battle").next_int(1, 100)
		svc_a.stream("encounter").next_int(1, 100)
	var tile_after := _draw(svc_a.stream("tile"), SEQ_LEN)

	var svc_b := RngService.new(99)
	var tile_clean := _draw(svc_b.stream("tile"), SEQ_LEN)

	assert_eq(tile_after, tile_clean, "消费其它流不应改变 tile 流的序列（per-system 隔离）")


func test_streams_are_distinct_for_same_seed() -> void:
	var svc := RngService.new(7)
	assert_ne(_draw(svc.stream("battle"), SEQ_LEN), _draw(svc.stream("tile"), SEQ_LEN),
		"同 seed 下不同命名流应有不同序列（种子互异）")


func test_all_streams_pairwise_distinct() -> void:
	# 遍历 STREAM_NAMES（含尾部 append 的 crime / survival，现 8 条），两两序列互异。
	var svc := RngService.new(2026)
	var seqs: Array = []
	for n in RngService.STREAM_NAMES:
		seqs.append(_draw(svc.stream(n), SEQ_LEN))
	for i in seqs.size():
		for j in range(i + 1, seqs.size()):
			assert_ne(seqs[i], seqs[j],
				"流 %s 与 %s 序列不应相同" % [RngService.STREAM_NAMES[i], RngService.STREAM_NAMES[j]])


# ---------- 白名单 / 缓存 ----------

func test_all_whitelisted_streams_nonnull() -> void:
	var svc := RngService.new(1)
	for n in RngService.STREAM_NAMES:
		assert_not_null(svc.stream(n), "白名单流 %s 应返回非空" % n)


func test_unknown_stream_returns_null() -> void:
	var svc := RngService.new(1)
	assert_null(svc.stream("not_a_stream"), "白名单外的流名应返回 null")
	assert_push_error("未登记的命名流", "白名单外流名应 push_error 报警（守卫是契约的一部分）")


func test_stream_cached_same_instance_and_state_accumulates() -> void:
	var svc := RngService.new(5)
	var s1 := svc.stream("battle")
	var first := s1.next_int(1, 1_000_000)
	var s2 := svc.stream("battle")
	assert_true(s1 == s2, "同名流应返回同一 RngStream 实例（缓存）")
	var second := s2.next_int(1, 1_000_000)
	assert_ne(first, second, "再次取同名流不应重置状态，消耗应累积")


func test_world_seed_accessor() -> void:
	assert_eq(RngService.new(314159).world_seed(), 314159)


# ---------- next_int ----------

func test_next_int_degenerate_range() -> void:
	var s := RngService.new(1).stream("world")
	for i in 10:
		assert_eq(s.next_int(5, 5), 5, "lo == hi 应恒返回该值")


func test_next_int_bounds_inclusive_and_cover() -> void:
	var s := RngService.new(1).stream("world")
	var seen := {}
	for i in 1000:
		var v := s.next_int(10, 20)
		assert_between(v, 10, 20, "next_int 应落在闭区间 [10,20]")
		seen[v] = true
	assert_true(seen.has(10) and seen.has(20), "1000 抽应覆盖到两个端点（闭区间）")


# ---------- pick_weighted ----------

func _items() -> Array:
	return [{"value": "a", "weight": 1}, {"value": "b", "weight": 9}]


func test_pick_weighted_deterministic() -> void:
	var out_a: Array = []
	var out_b: Array = []
	var sa := RngService.new(77).stream("loot")
	var sb := RngService.new(77).stream("loot")
	for i in 30:
		out_a.append(sa.pick_weighted(_items()))
		out_b.append(sb.pick_weighted(_items()))
	assert_eq(out_a, out_b, "同 seed 加权抽取序列应一致")


func test_pick_weighted_single_item_always() -> void:
	var s := RngService.new(3).stream("loot")
	for i in 20:
		assert_eq(s.pick_weighted([{"value": "only", "weight": 5}]), "only")


func test_pick_weighted_empty_returns_null() -> void:
	# 空表在 release 也须大声失败（守卫用 if 非 assert）。
	assert_null(RngService.new(1).stream("loot").pick_weighted([]), "空 items 应返回 null")
	assert_push_error("items 不可为空", "空 items 应 push_error")


func test_pick_weighted_nonpositive_weight_returns_null() -> void:
	assert_null(RngService.new(1).stream("loot").pick_weighted([{"value": "x", "weight": 0}]),
		"权重非正应返回 null")
	assert_push_error("weight 必须 > 0", "权重非正应 push_error")


func test_pick_weighted_single_item_consumes_no_entropy() -> void:
	# 单项抽取零消耗，且与该项权重无关 —— 消耗量必须数据无关，否则改权重会静默移位整条流。
	var clean := RngService.new(50).stream("loot").next_int(1, 1_000_000)
	var s1 := RngService.new(50).stream("loot")
	s1.pick_weighted([{"value": "x", "weight": 1}])
	assert_eq(s1.next_int(1, 1_000_000), clean, "单项(权重1)抽取后下一 draw 应等于干净流（零消耗）")
	var s2 := RngService.new(50).stream("loot")
	s2.pick_weighted([{"value": "x", "weight": 999}])
	assert_eq(s2.next_int(1, 1_000_000), clean, "单项抽取消耗量应与权重无关")


func test_pick_weighted_only_returns_declared_values() -> void:
	var s := RngService.new(9).stream("loot")
	for i in 200:
		assert_true(s.pick_weighted(_items()) in ["a", "b"])


func test_pick_weighted_distribution_respects_weights() -> void:
	# a:b = 1:9 → b 约占 90%。10000 抽，容差宽松（±5%）避免脆弱。
	var s := RngService.new(123).stream("loot")
	var b_count := 0
	var n := 10000
	for i in n:
		if s.pick_weighted(_items()) == "b":
			b_count += 1
	var ratio := float(b_count) / float(n)
	assert_between(ratio, 0.85, 0.95, "权重 1:9 下 'b' 占比应约 0.9，实测 %f" % ratio)


# ---------- shuffle_sorted_keys ----------

func _dict_from(keys: Array) -> Dictionary:
	var d := {}
	for k in keys:
		d[k] = true
	return d


func test_shuffle_deterministic() -> void:
	var d := _dict_from(["e", "a", "d", "b", "c", "f", "h", "g"])
	var r1 := RngService.new(55).stream("world").shuffle_sorted_keys(d)
	var r2 := RngService.new(55).stream("world").shuffle_sorted_keys(d)
	assert_eq(r1, r2, "同 seed 洗牌应一致")


func test_shuffle_is_permutation() -> void:
	var keys := ["e", "a", "d", "b", "c", "f", "h", "g"]
	var r := RngService.new(55).stream("world").shuffle_sorted_keys(_dict_from(keys))
	assert_eq(r.size(), keys.size(), "洗牌不改变元素数")
	var got := r.duplicate()
	got.sort()
	var want := keys.duplicate()
	want.sort()
	assert_eq(got, want, "洗牌结果应为原键集合的排列")


func test_shuffle_independent_of_insertion_order() -> void:
	# ADR-0002 §3 规范化：先排序键再洗牌 → 结果与 Dictionary 插入顺序无关。
	var d1 := _dict_from(["a", "b", "c", "d", "e", "f", "g", "h"])
	var d2 := _dict_from(["h", "g", "f", "e", "d", "c", "b", "a"])  # 逆序插入，键集合相同
	assert_ne(d1.keys(), d2.keys(), "前提：两 dict 的 keys() 插入顺序确实不同")
	var r1 := RngService.new(88).stream("world").shuffle_sorted_keys(d1)
	var r2 := RngService.new(88).stream("world").shuffle_sorted_keys(d2)
	assert_eq(r1, r2, "同 seed、同键集合、不同插入顺序 → 洗牌结果必须相同")


func test_shuffle_actually_reorders() -> void:
	var keys := ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]
	var sorted_keys := keys.duplicate()
	sorted_keys.sort()
	var r := RngService.new(88).stream("world").shuffle_sorted_keys(_dict_from(keys))
	assert_ne(r, sorted_keys, "10 键洗牌几乎不可能等于有序原样（恒等排列概率 1/10!）")


# ---------- 种子派生 / 结构约束 ----------

func test_derive_seed_all_streams_distinct() -> void:
	var seeds := {}
	for n in RngService.STREAM_NAMES:
		seeds[RngService._derive_seed(12345, n)] = n
	assert_eq(seeds.size(), RngService.STREAM_NAMES.size(), "各命名流派生的种子应两两互异")


func test_service_and_stream_are_refcounted_not_node() -> void:
	# ADR-0002 铁律：core 不依赖场景树。
	# RngService/RngStream 静态类型即 RefCounted，编译器已排除 Node 分支（`is Node` 会编译报错）。
	var svc := RngService.new(1)
	assert_true(svc is RefCounted)
	assert_true(svc.stream("world") is RefCounted)


# ---------- 游标快照/恢复（断点续跑，S8）----------
# 母题 1 的另一维度：cursor 完整刻画「流消耗到哪」，保存+恢复 → 续跑序列逐位相同（golden replay 断点续传）。

func test_cursor_save_restore_resumes_same_sequence() -> void:
	# 在 svc_a 上消费若干，快照游标；把游标恢复到干净 svc_b，续跑序列须与 svc_a 续跑逐位相同。
	var svc_a := RngService.new(31)
	for i in 10:
		svc_a.stream("battle").next_int(1, 1_000_000)
	var cursors := svc_a.snapshot_cursors()
	var tail_a := _draw(svc_a.stream("battle"), SEQ_LEN)

	var svc_b := RngService.new(31)
	svc_b.restore_cursors(cursors)
	var tail_b := _draw(svc_b.stream("battle"), SEQ_LEN)

	assert_eq(tail_b, tail_a, "恢复游标后续跑序列应与原流逐位相同")


func test_cursor_restore_preserves_stream_isolation() -> void:
	# 多流各消耗不同步数，全部快照+恢复到新服务，每条流续跑都须对齐（流间隔离在游标层也成立）。
	var svc_a := RngService.new(2027)
	for i in 7:
		svc_a.stream("battle").next_int(1, 100)
	for i in 3:
		svc_a.stream("loot").next_int(1, 100)
	var cursors := svc_a.snapshot_cursors()
	var battle_tail_a := _draw(svc_a.stream("battle"), 5)
	var loot_tail_a := _draw(svc_a.stream("loot"), 5)

	var svc_b := RngService.new(2027)
	svc_b.restore_cursors(cursors)
	assert_eq(_draw(svc_b.stream("battle"), 5), battle_tail_a, "battle 流续跑应对齐")
	assert_eq(_draw(svc_b.stream("loot"), 5), loot_tail_a, "loot 流续跑应对齐")


func test_snapshot_only_includes_instantiated_streams() -> void:
	var svc := RngService.new(1)
	assert_eq(svc.snapshot_cursors(), {}, "未取用任何流时快照为空")
	svc.stream("battle").next_int(1, 10)
	var snap := svc.snapshot_cursors()
	assert_eq(snap.keys(), ["battle"], "快照只含已实例化的流")
	assert_eq(typeof(snap["battle"]), TYPE_INT, "游标为整数")


func test_restore_cursors_rejects_unknown_stream() -> void:
	var svc := RngService.new(1)
	svc.restore_cursors({"not_a_stream": 123})
	assert_push_error("未登记的流名", "非白名单流名应 push_error 跳过")


func test_restore_cursors_rejects_non_int_cursor() -> void:
	var svc := RngService.new(1)
	svc.restore_cursors({"battle": "not_an_int"})
	assert_push_error("游标须为整数", "非整数游标应 push_error 跳过")


func test_restore_unlisted_stream_starts_fresh() -> void:
	# 恢复只含 battle 的快照后，未在快照里的 loot 流首取应从派生种子起（与整段未中断跑一致）。
	var svc_a := RngService.new(64)
	svc_a.stream("battle").next_int(1, 100)  # 只用了 battle
	var cursors := svc_a.snapshot_cursors()

	var svc_b := RngService.new(64)
	svc_b.restore_cursors(cursors)  # 只恢复 battle
	var clean := RngService.new(64)  # loot 从未被扰动
	assert_eq(_draw(svc_b.stream("loot"), SEQ_LEN), _draw(clean.stream("loot"), SEQ_LEN),
		"快照外的流应从派生种子起，与干净流一致")


# ---------- GOLDEN（冻结值回归门）----------
# ADR-0002 §5：RNG 流是冻结层，必须由「精确 golden replay」保护。上面的确定性测试全是自比较
# （runA == runB），改了 _derive_seed 或消耗路径两侧会一起漂移、静默变绿。以下钉死字面量，
# 任何改动派生/消耗的重构都会大声变红。字面量取自 4.6.2 已知良好构建（勿手改；确需变更先动 ADR）。

func test_golden_derive_seed_seed42() -> void:
	var want := {
		"world": -5432692893434053203,
		"tile": -4564626558603993829,
		"encounter": -6653374350184219532,
		"battle": 2114034335586731005,
		"loot": -1596760746087644455,
		"agent_variation": 1610480626962576274,
		"crime": -8732691735353333693,  # crime 流（CL4b 前 append，2026-07-25 用户授权）——per-system 隔离，既有 6 流派生值不变
		"survival": 4783554756707746353, # survival 流（ADR-0012 append）——按名派生，既有 7 流逐位不变
	}
	for n in want:
		assert_eq(RngService._derive_seed(42, n), want[n], "派生种子漂移：%s" % n)


func test_golden_derive_seed_negative() -> void:
	# 覆盖 world_seed 为负时的算术右移取字节路径。
	assert_eq(RngService._derive_seed(-999, "world"), -1262084102593171882, "负种子派生漂移")


func test_golden_battle_sequence_seed42() -> void:
	var s := RngService.new(42).stream("battle")
	var seq: Array = []
	for i in 8:
		seq.append(s.next_int(1, 1_000_000))
	assert_eq(seq, [633283, 482167, 638237, 16298, 467806, 555725, 719793, 484213], "battle 序列漂移")


func test_golden_crime_sequence_seed42() -> void:
	# crime 流（2026-07-25 append）——钉死消耗路径 golden，同 battle 先例。
	var s := RngService.new(42).stream("crime")
	var seq: Array = []
	for i in 8:
		seq.append(s.next_int(1, 1_000_000))
	assert_eq(seq, [262502, 699657, 406343, 740451, 291314, 228632, 226825, 282712], "crime 序列漂移")


func test_golden_pick_weighted_seed77() -> void:
	var items := [{"value": "a", "weight": 1}, {"value": "b", "weight": 3}, {"value": "c", "weight": 6}]
	var s := RngService.new(77).stream("loot")
	var picks: Array = []
	for i in 8:
		picks.append(s.pick_weighted(items))
	assert_eq(picks, ["c", "a", "c", "c", "b", "c", "c", "c"], "加权抽取序列漂移")


func test_golden_shuffle_seed88() -> void:
	var d := _dict_from(["a", "b", "c", "d", "e", "f", "g", "h"])
	assert_eq(RngService.new(88).stream("world").shuffle_sorted_keys(d),
		["a", "f", "h", "g", "d", "c", "e", "b"], "洗牌结果漂移")


# ---------- GOLDEN：游标（**盘上格式**，审计 T0 #1）----------
# 上面 S8 那组 snapshot/restore 用例全是**同一套编码自证**：snapshot 编、restore 解，两边一起改就一起绿。
# 而 cursor 不是进程内私事 —— 它是**盘上格式**：skeleton 存档字段 `world_rng_cursors`
# （`SkeletonGameState.encode_rng_cursors`：{流名 → 游标的十进制字符串}）。把 cursor()/set_cursor() 的
# 对外编码换成另一套**对称**编码（XOR 掩码 / 十进制↔十六进制重解释 / 加偏移…），进程内 round-trip 逐位
# 依旧对齐、全套测试绿；但旧档里那串十进制数字从此指向不相干的 PCG 位置 —— 读档后世界流分叉，
# 而对玩家来说这与「随机就是这样」完全无法区分，写入侧零信号。
# 故按 ADR-0002 §5（RNG 流 = 冻结层，只能由精确 golden replay 保护）钉死**字面量游标值**，两个方向各一条。
#
# **重录方法（唯一权威的复算命令，勿手改字面量）**：把要重录的期望值临时改成 0，跑
#   godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_rng_service.gd -gexit
# 从红字 `[<got>] expected to equal [0]` 抄回 got。首次录制于 2026-07-26 / Godot 4.6.2.stable。
# 改动 _derive_seed / 消耗路径 / cursor 编码前须先动 ADR-0002。

## seed 42 的 battle 流跑满 10 次 next_int(1, 1_000_000) 之后，`RngStream.cursor()` 的确切值
## （= 将来 encode_rng_cursors 写进存档的那串十进制数字）。
const GOLDEN_CURSOR_SEED42_BATTLE_AFTER10: int = -3621003582287923107

## 把上面那个字面量当「从旧档读回来的游标」set 回去之后，续跑 5 次 next_int(1, 1_000_000) 的序列
## （= 未中断整段跑的第 11..15 抽）。读方向的 golden。
const GOLDEN_CURSOR_RESUME_TAIL := [43484, 248007, 715878, 207000, 315044]


func test_golden_cursor_value_seed42_battle_after_10_draws() -> void:
	# 写方向。杀死的变异：把 cursor()/set_cursor() 的对外编码换成另一套对称编码
	# （例：`cursor() → _rng.state ^ MASK` + `set_cursor(c) → _rng.state = c ^ MASK`）——
	# 上面 test_cursor_save_restore_resumes_same_sequence 等 round-trip 自证用例**照样全绿**，
	# 而存档里那串十进制数字换了含义，旧档 restore 到不相干的 PCG 位置。
	var s := RngService.new(42).stream("battle")
	for i in 10:
		s.next_int(1, 1_000_000)
	assert_eq(s.cursor(), GOLDEN_CURSOR_SEED42_BATTLE_AFTER10,
		"游标对外编码/消耗路径漂移 —— 这是盘上格式，旧档会 restore 到不相干的 PCG 位置（见本节注释）")


func test_golden_cursor_snapshot_dict_seed42() -> void:
	# 服务层快照就是存档 `world_rng_cursors` 的直接来源（encode 只是 int→十进制串），故连字典形状一起钉。
	# 杀死的变异：同上（对称改编码）；外加 snapshot_cursors 把「已实例化的流」换成「全部白名单流」
	# —— 那会让存档凭空多出 6 条停在派生起点的游标记录。
	var svc := RngService.new(42)
	for i in 10:
		svc.stream("battle").next_int(1, 1_000_000)
	assert_eq(svc.snapshot_cursors(), {"battle": GOLDEN_CURSOR_SEED42_BATTLE_AFTER10},
		"存档游标快照漂移（键集合或值）")


func test_golden_cursor_literal_restores_exact_pcg_position() -> void:
	# 读方向：**不经 cursor() 取值**，直接把字面量（模拟从旧档读回的那串十进制数字）restore 回去，
	# 续跑序列须命中固定 golden。这条与上一条合起来才封死对称编码变异 ——
	# 单钉写方向只证「我们写出去的是什么」，还须证「旧档写进来的这串数字落在哪」。
	var svc := RngService.new(42)
	svc.restore_cursors({"battle": GOLDEN_CURSOR_SEED42_BATTLE_AFTER10})
	assert_eq(_draw(svc.stream("battle"), 5), GOLDEN_CURSOR_RESUME_TAIL,
		"用盘上游标字面量恢复后的续跑序列漂移（旧档会读进一条分叉的世界线）")


func test_golden_cursor_literal_matches_uninterrupted_run() -> void:
	# 交叉校验：上面两个 golden 字面量必须互相自洽 —— 从字面量恢复得到的尾部，
	# 就是同 seed 未中断整段跑的第 11..15 抽。任一 golden 单独抄错会在这里暴露。
	var s := RngService.new(42).stream("battle")
	for i in 10:
		s.next_int(1, 1_000_000)
	assert_eq(_draw(s, 5), GOLDEN_CURSOR_RESUME_TAIL, "续跑 golden 与整段跑第 11..15 抽不一致")
