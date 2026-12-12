extends GutTest
## S7 SaveManager 单测。覆盖 SPEC 机制验收「每个历史 save_version fixture 迁移到当前并过 validator」+
## 「原子写盘：模拟写中断后旧档完好」，以及 save_version / 迁移链 / 3 份轮转 / 完整性校验。
##   1) round-trip：save→load_latest 等值，load 返回 int-typed（JSON float 回收），save_version 记录；
##   2) 完整性：state_hash 重算比对，篡改 state/hash → fail-loud；
##   3) 轮转：连写 4 次 → save.json/save.1/save.2 三代 + 最旧丢弃；
##   4) 原子性/崩溃语义：失败 save 不毁旧档、stray tmp 被忽略、rotate 后 commit 前崩溃可回退 save.1；
##   5) 迁移链：恒等（from==to 深拷贝）、多步有序、缺步/降级/迁移器返回非对象 → fail-loud；
##      **S0 起**：内建表逐步完备（v1..current 每步都有迁移器）、消费层经 load_latest 注入状态层迁移器
##      （覆盖内建步 / 键非 int fail-loud）、fill_missing_keys_migrator 的不覆写·幂等·深拷贝三条保证；
##   6) fixture：res://data/saves/fixtures/save_v1.json 经真实 load 路径迁移到当前并过 validator（golden hash 冻结）；
##      **S0 起**再加 save_v1_w0c.json（真实 W0-c 三键历史形状）：默认链恒等读出原样（v1 档不被 bump 读坏）、
##      注入消费层默认值后补齐成完整形状（golden hash 冻结）；
##   7) read_envelope 结构守卫：未知键/缺字段/坏版本/坏 hash/坏 state/非 canonical → fail-loud；
##   8) GOLDEN + schema/代码 drift 门（ENVELOPE_KEYS / current_save_version / slot_count）；
##      **G3 起**再加一条**散文契约** drift 门：core_lab/CONTRACT.md 正则抽 `CURRENT_SAVE_VERSION = <n>`
##      须等于代码常量（schema 那侧早有门，散文这侧此前无门，实测漂了两个版本没人发现）。

const SCHEMA_PATH := "res://data/schemas/save_envelope.schema.json"
const TEST_DIR := "user://test_savemanager"

# 散文契约的 drift 门（G3）：CONTRACT.md 里 `CURRENT_SAVE_VERSION = <n>` 必须与代码常量一致。
# 见 test_contract_documents_current_save_version 的注释（为什么 schema drift 门之外还要这一条）。
const CONTRACT_PATH := "res://labs/core_lab/CONTRACT.md"
const CONTRACT_VERSION_PATTERN := "CURRENT_SAVE_VERSION\\s*=\\s*(\\d+)"

# v1 genesis fixture（与文件内 state_hash 一致；纯 ASCII canonical 串的外部 sha256 == StateHash.of，gotcha #8）。
const FIXTURE_V1_PATH := "res://data/saves/fixtures/save_v1.json"
const FIXTURE_V1_STATE := {"day": 1, "party_gold": 100, "flags": {"met_lin_wan": true}}
const FIXTURE_V1_HASH := "ad40f90ad6110ebf5ff570c2782cb1ee266a578f7aa81525e823e0f8c8674def"

# **真实历史 v1 形状**（非杜撰）：commit 1c38c5c「[skeleton] W0-c：GameState v0 + 存档/继续」时的
# new_game() 只返回 {schema_version, battles_fought, next_seed} 三个键 —— current_day/player_tile/world
# （WT7a 69e84d9）、player（WT7b bed4972）、world_rng_cursors（9a696d1）、wanted（CL7a 30b69d1）都是后加的，
# 且四次都没 bump save_version。取 battles_fought=3/next_seed=4 = 一份打过三场的真实存档（非 new_game 原样）。
const FIXTURE_V1_W0C_PATH := "res://data/saves/fixtures/save_v1_w0c.json"
const FIXTURE_V1_W0C_STATE := {"schema_version": 1, "battles_fought": 3, "next_seed": 4}
const FIXTURE_V1_W0C_HASH := "3a377012cb28dd6b0ebfa8969c236b7e9c6d13d36a39e8d894f7ea6d63501207"
const FIXTURE_V6_QINGHE_PRESTATE_PATH := "res://data/saves/fixtures/save_v6_qinghe_prestate.json"

## **消费层**风格的 v1→v2 默认值表，用来演示/验证注入机制。**这不是 golden、也不是权威**：真实默认值的
## 语义权威在各 lab（player_tile 的出生 tile ∈ world_tile_lab 内容、player 的 stats/loadout ∈ skeleton、
## wanted 形状 ∈ crime_law_lab、world.tiles 要从 data/tiles/ 播种），core 及其测试都不该复制那份权威 ——
## 这里只需要「一组 core 不认识、由调用方给出的键值」就足以证明机制可用，故取形状对、内容从简的一份。
const DEMO_V1_TO_V2_DEFAULTS := {
	"current_day": 0,
	"player_tile": "tile.qinghe.town",
	"world": {"tiles": {}},
	"player": {"stats": {"hp": 120}, "loadout_id": "npc.qinghe.chen_yu"},
	"wanted": {"tier": "clean"},
	"world_rng_cursors": {},
}


func before_each() -> void:
	_rmtree(TEST_DIR)
	DirAccess.make_dir_recursive_absolute(TEST_DIR)


func after_all() -> void:
	_rmtree(TEST_DIR)


# ---------- round-trip 基础 ----------

func test_save_load_round_trip() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"hp": 30, "nested": {"gold": 5}}))
	var st: Variant = SaveManager.load_latest(TEST_DIR)
	assert_eq(st, {"hp": 30, "nested": {"gold": 5}}, "save→load_latest 应等值")


func test_load_returns_int_typed() -> void:
	# JSON 把整数解析为 float；load 须把 whole-float 回收为 int，使 reducer(add/mul 要 TYPE_INT) 可直接消费。
	assert_true(SaveManager.save(TEST_DIR, {"hp": 30, "nested": {"gold": 5}}))
	var st: Variant = SaveManager.load_latest(TEST_DIR)
	assert_eq(typeof(st["hp"]), TYPE_INT, "顶层数值应为 int")
	assert_eq(typeof(st["nested"]["gold"]), TYPE_INT, "嵌套数值应为 int")


func test_save_version_recorded() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"a": 1}))  # 默认 CURRENT_SAVE_VERSION
	var env: Variant = SaveManager.read_envelope(TEST_DIR.path_join("save.json"))
	assert_not_null(env)
	assert_eq(env["save_version"], SaveManager.CURRENT_SAVE_VERSION)
	assert_eq(typeof(env["save_version"]), TYPE_INT, "save_version 应回收为 int")


func test_save_rejects_bad_version() -> void:
	assert_false(SaveManager.save(TEST_DIR, {"a": 1}, 0), "save_version 0 应拒绝")
	assert_push_error("正整数")


func test_save_rejects_non_canonical_state() -> void:
	# 小数 float 破坏整数纪律（ADR-0002 #4）→ StateHash.of 返回 "" → 拒绝写盘，且不落任何文件。
	assert_false(SaveManager.save(TEST_DIR, {"x": 1.5}), "含小数的 state 应拒绝")
	assert_push_error("非整数")      # StateHash canonical_string 抛
	assert_push_error("非 canonical")  # save 抛
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.json")), "拒绝时不应落盘")


# ---------- 完整性校验 ----------

func test_integrity_detects_tampered_state() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"gold": 100}))
	# 篡改 state 值但保留原 state_hash → 重算不符。
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(TEST_DIR.path_join("save.json")))
	raw["state"] = {"gold": 999}
	_write_raw(TEST_DIR.path_join("save.json"), JSON.stringify(raw))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("save.json")), "篡改 state 应完整性失败")
	assert_push_error("完整性校验失败")


func test_integrity_detects_tampered_hash() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"gold": 100}))
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(TEST_DIR.path_join("save.json")))
	raw["state_hash"] = "0000000000000000000000000000000000000000000000000000000000000000"
	_write_raw(TEST_DIR.path_join("save.json"), JSON.stringify(raw))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("save.json")), "篡改 hash 应完整性失败")
	assert_push_error("完整性校验失败")


# ---------- 3 份轮转 ----------

func test_rotation_keeps_three_generations() -> void:
	for n in [1, 2, 3, 4]:
		assert_true(SaveManager.save(TEST_DIR, {"n": n}))
	# 最新在 save.json，其后依次 save.1/save.2；最旧（n=1）被丢弃。
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.json"))["state"], {"n": 4})
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.1.json"))["state"], {"n": 3})
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.2.json"))["state"], {"n": 2})
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.3.json")), "只保留 3 代，不应有第 4 份")


func test_load_latest_returns_newest() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	assert_true(SaveManager.save(TEST_DIR, {"n": 2}))
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 2}, "load_latest 应返回最新代")


# ---------- 原子性 / 崩溃语义 ----------

## **失败的 save 必须在触碰任何槽之前返回**（原子性的写入侧一半）。
##
## 审计 T0 #3：只断言「`load_latest` 还读得出」是**被失败值满足的**。把 `save()` 里的 `_rotate` 提到
## `StateHash` 校验**之前**（「先轮转后校验」），一次失败 save 就已经把 `save.json` 挪成了 `save.1.json`
## —— 而 `load_latest` 的逐槽回退照样读出 `{"n": 1}`、`save_exists` 照样 true，两条断言全绿。
## 唯一症状要等到「玩家连续三次自动存盘失败后重启、看到无存档」，**第一个症状出现时数据已经没了**。
## 故本用例断言的是**盘上槽位文件本身**：save.json 仍在原位 / save.1.json 未出现 / 字节一字未改。
func test_failed_save_preserves_old() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var slot0 := TEST_DIR.path_join("save.json")
	var slot1 := TEST_DIR.path_join("save.1.json")
	var bytes_before := FileAccess.get_file_as_string(slot0)

	assert_false(SaveManager.save(TEST_DIR, {"bad": 1.5}))
	assert_push_error("非整数")
	assert_push_error("非 canonical")

	# 杀死的变异：save() 里 `_rotate(dir_path)` 提前到 `StateHash.of(state)` 校验之前。
	assert_true(FileAccess.file_exists(slot0),
		"盘上那份档没了：失败 save 之后 save.json 不在原位（轮转跑到了校验前面）")
	assert_false(FileAccess.file_exists(slot1),
		"失败 save 竟产生了第二代 save.1.json —— 轮转根本不该被执行")
	assert_eq(FileAccess.get_file_as_string(slot0), bytes_before,
		"失败 save 改动了 save.json 的字节（写盘侧不该碰任何已提交的槽）")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 1}, "失败 save 不应破坏旧档")


## 审计 T0 #3 的**灾难场景本体**：自动存盘连续失败。若轮转跑在校验前面，每次失败都把唯一那份好档
## 往下推一代 —— `SLOT_COUNT` 次之后它被挤出窗口、从盘上彻底消失，玩家重启即「无存档」。
## 期间 `load_latest`/`save_exists` 一直是绿的（前两次只是换了个槽位），所以这条**只看盘**：
## 每一轮都断言 save.json 仍在且字节未变 —— 第一次失败就红，不必等到数据真没。
func test_repeated_failed_saves_never_rotate_the_good_save_off_the_end() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var slot0 := TEST_DIR.path_join("save.json")
	var bytes_before := FileAccess.get_file_as_string(slot0)

	# 跑满 SLOT_COUNT + 1 次：足够把好档挤出 3 代窗口（先校验后轮转时则一次也不该动）。
	for i in SaveManager.SLOT_COUNT + 1:
		assert_false(SaveManager.save(TEST_DIR, {"bad": 1.5}), "第 %d 次非 canonical save 应被拒" % [i + 1])
		assert_push_error("非整数")
		assert_push_error("非 canonical")
		# 杀死的变异：同上（_rotate 提前到校验之前）。
		assert_true(FileAccess.file_exists(slot0),
			"第 %d 次失败 save 之后，盘上那份档没了（save.json 已被轮转挪走）" % [i + 1])
		assert_eq(FileAccess.get_file_as_string(slot0), bytes_before,
			"第 %d 次失败 save 之后 save.json 字节被改动" % [i + 1])
	# 收尾：3 代窗口里除主槽外不该多出任何一代。
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")), "失败 save 不得产生 save.1.json")
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.2.json")), "失败 save 不得产生 save.2.json")


func test_stray_tmp_ignored() -> void:
	# ①写 tmp 后崩溃：tmp 残留但未提交。load_latest 只读槽位，忽略 tmp，返回已提交存档。
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	_write_raw(TEST_DIR.path_join(SaveManager.TMP_NAME), "garbage not json {")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 1}, "残留 tmp 不应影响加载")


func test_fallback_when_primary_missing() -> void:
	# ②轮转后③提交前崩溃：save.json 暂缺，save.1.json = 上一代好档 → load_latest 回退恢复。
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))  # → save.json
	assert_true(SaveManager.save(TEST_DIR, {"n": 2}))  # → save.json=n2, save.1.json=n1
	var da := DirAccess.open(TEST_DIR)
	assert_eq(da.remove("save.json"), OK)  # 模拟提交前崩溃：主槽缺失
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 1}, "主槽缺失应回退 save.1.json")


func test_fallback_when_primary_corrupt() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))  # save.json
	assert_true(SaveManager.save(TEST_DIR, {"n": 2}))  # save.json=n2, save.1.json=n1
	# 损坏主槽（垃圾内容）→ 逐槽回退到 save.1.json。
	_write_raw(TEST_DIR.path_join("save.json"), "not valid json {")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 1}, "主槽损坏应回退 save.1.json")
	assert_push_error("JSON 解析失败")


func test_load_latest_empty_dir() -> void:
	assert_null(SaveManager.load_latest(TEST_DIR), "空目录无存档应返回 null")
	assert_push_error("无可用存档")


# ---------- save_exists（多槽存在性预检，避免对空目录 push_error 污染） ----------

func test_save_exists_false_on_empty_dir() -> void:
	assert_false(SaveManager.save_exists(TEST_DIR), "空目录无任何槽 → false（不 push_error）")


func test_save_exists_true_when_primary_present() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	assert_true(SaveManager.save_exists(TEST_DIR), "写过 save.json → true")


func test_save_exists_true_when_only_fallback_slot_present() -> void:
	# 主槽提交前崩溃场景：save.json 缺失但 save.1.json 在 → save_exists 须回退检出（**不能只查 slot 0**）。
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))   # save.json
	assert_true(SaveManager.save(TEST_DIR, {"n": 2}))   # save.json=n2, save.1.json=n1
	var da := DirAccess.open(TEST_DIR)
	assert_eq(da.remove("save.json"), OK, "删主槽 save.json")
	assert_true(SaveManager.save_exists(TEST_DIR), "仅剩 save.1.json 也须 true（多槽回退，非只查 slot 0）")


# ---------- 迁移链 ----------

func test_migrate_identity_deep_copies() -> void:
	var orig := {"a": {"b": 1}}
	var out: Variant = SaveManager.migrate(orig, 1, 1, {})
	assert_eq(out, orig, "from==to 应恒等")
	out["a"]["b"] = 99
	assert_eq(orig["a"]["b"], 1, "migrate 应深拷贝，改结果不动原件")


func test_migrate_multi_step_ordered() -> void:
	var m1 := func(s: Dictionary) -> Dictionary:
		s["v2_added"] = 1
		return s
	var m2 := func(s: Dictionary) -> Dictionary:
		# v2→v3 依赖 v1→v2 已跑（顺序性）。
		s["v3_added"] = s["v2_added"] + 1
		return s
	var out: Variant = SaveManager.migrate({"base": 0}, 1, 3, {1: m1, 2: m2})
	assert_eq(out, {"base": 0, "v2_added": 1, "v3_added": 2}, "多步迁移应有序施加")


func test_migrate_missing_step_fails() -> void:
	var m1 := func(s: Dictionary) -> Dictionary: return s
	assert_null(SaveManager.migrate({"a": 1}, 1, 3, {1: m1}), "缺 v2→v3 迁移器应失败")
	assert_push_error("缺 v2→v3")


func test_migrate_downgrade_rejected() -> void:
	assert_null(SaveManager.migrate({"a": 1}, 3, 1, {}), "降级应拒绝")
	assert_push_error("拒绝降级")


func test_migrate_bad_migrator_return_fails() -> void:
	var bad := func(_s: Dictionary) -> Variant: return 42  # 返回非对象
	assert_null(SaveManager.migrate({"a": 1}, 1, 2, {1: bad}))
	assert_push_error("返回非对象")


func test_migrate_non_callable_fails() -> void:
	assert_null(SaveManager.migrate({"a": 1}, 1, 2, {1: "not_a_callable"}))
	assert_push_error("不是有效 Callable")


# ---------- fixture：历史版本迁移到当前 + 过 validator ----------

func test_fixture_v1_read_envelope() -> void:
	var env: Variant = SaveManager.read_envelope(FIXTURE_V1_PATH)
	assert_not_null(env, "v1 fixture 应可读且完整性通过")
	assert_eq(env["save_version"], 1)
	assert_eq(env["state_hash"], FIXTURE_V1_HASH, "fixture golden hash 漂移（frozen 层）")
	assert_eq(env["state"], FIXTURE_V1_STATE)
	assert_eq(typeof(env["state"]["day"]), TYPE_INT, "state 数值应回收为 int")


func test_fixture_v1_loads_via_real_path() -> void:
	# 经真实 load_latest 路径：暂存为 save.json → 加载 → 走内建链迁移到当前（v1→v2 为信封层恒等）→ 过 validator。
	_stage(FIXTURE_V1_PATH, TEST_DIR.path_join("save.json"))
	var st: Variant = SaveManager.load_latest(TEST_DIR)
	assert_not_null(st, "v1 fixture 应能加载并迁移到当前版本")
	assert_eq(st, FIXTURE_V1_STATE)
	assert_true(SaveManager._validate_state(st), "迁移后应过 validator")


func test_fixture_v1_through_fake_chain() -> void:
	# 证「fixture → 多步迁移 → 过 validator」端到端（迁移器为测试替身，不伪造生产历史）。
	var env: Variant = SaveManager.read_envelope(FIXTURE_V1_PATH)
	var m1 := func(s: Dictionary) -> Dictionary:
		s["combat_seed"] = 7
		return s
	var m2 := func(s: Dictionary) -> Dictionary:
		s["party_gold"] = s["party_gold"] + 50
		return s
	var out: Variant = SaveManager.migrate(env["state"], 1, 3, {1: m1, 2: m2})
	assert_not_null(out)
	assert_true(SaveManager._validate_state(out), "迁移结果应过 validator")
	assert_eq(out["day"], 1, "原字段应保留")
	assert_eq(out["combat_seed"], 7)
	assert_eq(out["party_gold"], 150)


# ---------- S0：v1（W0-c 历史形状）→ v2 —— 内建信封层步 + 消费层注入的状态层步 ----------

func test_fixture_v1_w0c_read_envelope() -> void:
	var env: Variant = SaveManager.read_envelope(FIXTURE_V1_W0C_PATH)
	assert_not_null(env, "W0-c v1 fixture 应可读且完整性通过")
	assert_eq(env["save_version"], 1, "read_envelope 不做迁移，故仍读出历史版本号 1")
	assert_eq(env["state_hash"], FIXTURE_V1_W0C_HASH, "fixture golden hash 漂移（frozen 层）")
	assert_eq(env["state"], FIXTURE_V1_W0C_STATE)


## **bump 的回归钉**：CURRENT_SAVE_VERSION 从 1 提到 2 后，所有既存的、盖 v1 戳的完好开发档仍须能读出来。
## 内建表若漏登记 v1→v2 步，migrate 会判「迁移链断裂」→ 这些档一律被读成损坏档（假「无存档」）。
## 同时钉住 core 内建步的边界：它是**信封层恒等**，绝不擅自往 state 里塞任何 lab 字段。
func test_v1_loads_unchanged_under_builtin_chain() -> void:
	_stage(FIXTURE_V1_W0C_PATH, TEST_DIR.path_join("save.json"))
	var st: Variant = SaveManager.load_latest(TEST_DIR)
	assert_not_null(st, "盖 v1 戳的档在 bump 到 v2 后仍须能加载")
	assert_eq(st, FIXTURE_V1_W0C_STATE, "core 内建步只做信封层恒等，不臆造 lab 字段")
	assert_true(SaveManager._validate_state(st), "迁移后应过 core validator")


## **本棒的核心用例**：真实 W0-c 三键旧档 + 消费层注入的默认值 → 补齐成完整形状。
## 证三件事：① 历史进度原封不动；② 六个后加子树被补上；③ 补齐结果仍 canonical、hash 可重算一致、
## 能再存盘再读回（闭合）——即「旧档真的活过来了」，而不只是结构上不报错。
func test_v1_filled_by_injected_consumer_migrator() -> void:
	_stage(FIXTURE_V1_W0C_PATH, TEST_DIR.path_join("save.json"))
	var st: Variant = SaveManager.load_latest(
		TEST_DIR, {1: SaveManager.fill_missing_keys_migrator(DEMO_V1_TO_V2_DEFAULTS)})
	assert_not_null(st, "注入消费层迁移器后 v1 档应能升到 v2")
	var d: Dictionary = st
	assert_eq(int(d["battles_fought"]), 3, "旧档进度不被默认值冲掉")
	assert_eq(int(d["next_seed"]), 4, "旧档种子不被默认值冲掉")
	assert_eq(int(d["schema_version"]), 1, "旧档原有字段原样保留")
	for k in DEMO_V1_TO_V2_DEFAULTS:
		assert_true(d.has(k), "v1 档缺的子树 '%s' 应被补齐" % [k])
	assert_eq(String(d["player_tile"]), "tile.qinghe.town", "补进来的是消费层给的值，不是 core 编的")
	assert_eq(d["world"], {"tiles": {}})

	var expected: Dictionary = FIXTURE_V1_W0C_STATE.duplicate(true)
	expected.merge(DEMO_V1_TO_V2_DEFAULTS.duplicate(true))
	assert_ne(StateHash.of(d), "", "补齐后仍 canonical（能存盘、能校验完整性）")
	assert_eq(StateHash.of(d), StateHash.of(expected), "补齐结果的 hash 须与预期形状逐位一致")
	assert_true(SaveManager.save(TEST_DIR, d), "补齐后的档应能再存盘（这次盖 v2 戳）")
	assert_eq(SaveManager.load_latest(TEST_DIR), d, "再读回逐值一致（round-trip 闭合，v2→v2 恒等）")


func test_injected_migration_overrides_builtin_step() -> void:
	# 同版本步的合并语义：注册项覆盖内建项（内建 v1→v2 是恒等缺省，覆盖它不丢任何信封层工作）。
	_stage(FIXTURE_V1_W0C_PATH, TEST_DIR.path_join("save.json"))
	var marker := func(s: Dictionary) -> Dictionary:
		s["injected"] = 1
		return s
	var st: Variant = SaveManager.load_latest(TEST_DIR, {1: marker})
	assert_not_null(st)
	assert_eq(int((st as Dictionary)["injected"]), 1, "消费层注册须覆盖同版本的内建步")


func test_load_latest_rejects_non_int_migration_key() -> void:
	# "1" 这种字符串键既覆盖不了内建步、又永远不被 migrate 命中 → 会表现为「加载成功但根本没补齐」的
	# 静默错档（随后被消费层的形状门判成无档，且没人知道为什么）。故入口 fail-loud，不静默忽略。
	assert_true(SaveManager.save(TEST_DIR, {"a": 1}))
	assert_null(SaveManager.load_latest(TEST_DIR, {"1": SaveManager.fill_missing_keys_migrator({})}))
	assert_push_error("state_migrations 的键须为 int")


## **脊柱不变量**：内建表须覆盖 v1..current 的每一步。bump 了 CURRENT_SAVE_VERSION 却忘登记迁移器
## → 本用例转红（早于「用户存档读不出来」被发现）。
func test_builtin_migration_chain_covers_every_step() -> void:
	var chain: Dictionary = SaveManager._migrations()
	for v in range(1, SaveManager.CURRENT_SAVE_VERSION):
		assert_true(chain.has(v), "内建迁移表缺 v%d→v%d 步（迁移链断裂）" % [v, v + 1])
		var fn: Variant = chain[v]
		assert_true(fn is Callable and (fn as Callable).is_valid(), "v%d 步须是有效 Callable" % [v])


# ---------- S0：fill_missing_keys_migrator 的三条保证（不覆写 / 幂等 / 深拷贝） ----------

func test_fill_missing_keys_migrator_does_not_overwrite() -> void:
	var m: Callable = SaveManager.fill_missing_keys_migrator({"a": 1, "b": 2})
	assert_eq(m.call({"a": 99}), {"a": 99, "b": 2}, "已有键保留原值，只补缺失的")


func test_fill_missing_keys_migrator_is_idempotent() -> void:
	# 同一 save_version 下新旧档混杂（v1 既有 W0-c 三键档、也有今天写的完整形状档，都盖 v1 戳），
	# 同一个迁移器必须对两者都正确 —— 靠的就是幂等的「补缺」而非「覆盖」。
	var m: Callable = SaveManager.fill_missing_keys_migrator({"b": 2})
	var once: Variant = m.call({"a": 1})
	assert_eq(m.call(once), once, "跑两次等于跑一次")


func test_fill_missing_keys_migrator_deep_copies() -> void:
	var defaults := {"sub": {"n": 1}}
	var m: Callable = SaveManager.fill_missing_keys_migrator(defaults)
	var a: Dictionary = m.call({})
	var b: Dictionary = m.call({})
	a["sub"]["n"] = 99
	assert_eq(int(b["sub"]["n"]), 1, "两次迁移的产出不得共享嵌套对象（改一份档不能改到另一份）")
	assert_eq(int(defaults["sub"]["n"]), 1, "调用方的 defaults 不得被迁移产出的改动污染")
	defaults["sub"]["n"] = 77
	assert_eq(int((m.call({}) as Dictionary)["sub"]["n"]), 1, "工厂入口已冻结快照：调用方事后改动不影响已造好的迁移器")


func test_fill_missing_keys_migrator_does_not_mutate_input_state() -> void:
	var m: Callable = SaveManager.fill_missing_keys_migrator({"b": 2})
	var src := {"a": 1}
	var _out: Variant = m.call(src)
	assert_eq(src, {"a": 1}, "迁移器须纯函数：不改入参 state（migrate 的深拷贝之外再加一层）")


# ---------- read_envelope 结构守卫 ----------

func test_read_envelope_unknown_key() -> void:
	_write_raw(TEST_DIR.path_join("s.json"), JSON.stringify({
		"save_version": 1, "state_hash": "x", "state": {}, "extra": 1,
	}))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("s.json")))
	assert_push_error("未知信封键")


func test_read_envelope_missing_field() -> void:
	_write_raw(TEST_DIR.path_join("s.json"), JSON.stringify({"save_version": 1, "state": {}}))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("s.json")))
	assert_push_error("缺信封字段")


func test_read_envelope_bad_version() -> void:
	_write_raw(TEST_DIR.path_join("s.json"), JSON.stringify({
		"save_version": 0, "state_hash": "x", "state": {},
	}))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("s.json")))
	assert_push_error("正整数")


func test_read_envelope_bad_hash_type() -> void:
	_write_raw(TEST_DIR.path_join("s.json"), JSON.stringify({
		"save_version": 1, "state_hash": 123, "state": {},
	}))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("s.json")))
	assert_push_error("state_hash 须为非空字符串")


func test_read_envelope_bad_state_type() -> void:
	_write_raw(TEST_DIR.path_join("s.json"), JSON.stringify({
		"save_version": 1, "state_hash": "x", "state": [1, 2],
	}))
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("s.json")))
	assert_push_error("state 须为对象")


func test_read_envelope_missing_file() -> void:
	assert_null(SaveManager.read_envelope(TEST_DIR.path_join("nope.json")))
	assert_push_error("文件不存在")


# ---------- GOLDEN + schema/代码 drift 门 ----------

func test_save_writes_golden_hash() -> void:
	# save 计算的 state_hash 应与外部 sha256 的 golden 一致（frozen 层，锁 StateHash 对 save 的影响）。
	assert_true(SaveManager.save(TEST_DIR, FIXTURE_V1_STATE))
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(TEST_DIR.path_join("save.json")))
	assert_eq(raw["state_hash"], FIXTURE_V1_HASH, "save 写入的 state_hash 漂移（frozen 层）")


func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % [SCHEMA_PATH])
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in SaveManager.ENVELOPE_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 SaveManager.ENVELOPE_KEYS 逐项一致（含顺序）")
	assert_eq(int(schema["current_save_version"]), SaveManager.CURRENT_SAVE_VERSION, "current_save_version 漂移")
	assert_eq(int(schema["slot_count"]), SaveManager.SLOT_COUNT, "slot_count 漂移")


func test_real_v6_qinghe_prestate_fixture_migrates_to_v7_and_cold_resaves() -> void:
	var envelope: Variant = SaveManager.read_envelope(FIXTURE_V6_QINGHE_PRESTATE_PATH)
	assert_not_null(envelope)
	assert_eq(int((envelope as Dictionary)["save_version"]), 6)
	assert_eq(int((envelope as Dictionary)["state"]["schema_version"]), 1)
	assert_false((envelope as Dictionary)["state"].has("qinghe_town"))
	_stage(FIXTURE_V6_QINGHE_PRESTATE_PATH, TEST_DIR.path_join("save.json"))
	var migrated: Variant = SaveManager.load_latest(TEST_DIR, SkeletonGameState.save_state_migrations())
	assert_not_null(migrated)
	assert_true(SkeletonGameState.is_valid(migrated))
	assert_eq((migrated as Dictionary)["qinghe_town"], {
		"schema_version": 1, "a_he_tea_last_day": -1,
	})
	assert_true(SaveManager.save(TEST_DIR, migrated))
	var cold: Variant = SaveManager.load_latest(TEST_DIR, SkeletonGameState.save_state_migrations())
	assert_eq(cold, migrated)


## **CONTRACT ↔ 代码 drift 门（G3 新增，落地硬约束 #5「改 public contract 必须同步更新 CONTRACT.md」）**。
##
## 为什么单独立一条：`save_envelope.schema.json` 那道门（上一条）已经把**机器可读**的一侧钉死了，
## 但**散文契约**这一侧此前无门——实测 S0 把常量 bump 到 2、L9a 又 bump 到 3，而 `core_lab/CONTRACT.md`
## 一直停在 2（连带 STATUS 把「bump 到 v3」当待办列着），是一条实打实的硬约束 #5 违反，靠人读了 11 棒都没发现。
## 存档版本号是**跨 lab 共享内核的公共面**（消费层照 CONTRACT 决定要为哪几步注册状态层迁移器），
## 写错的代价是「某一版的档全被读成损坏档」，故值得一道机器门。
##
## 判据：从 CONTRACT.md 正则抽 `CURRENT_SAVE_VERSION = <数字>` 的**全部**出现，逐个与代码常量比对
## （不是只看第一处——两处写法不一致同样是漂移）。至少要有一处，否则说明契约根本没记这个数。
func test_contract_documents_current_save_version() -> void:
	assert_true(FileAccess.file_exists(CONTRACT_PATH), "契约文件应存在：%s" % [CONTRACT_PATH])
	var text := FileAccess.get_file_as_string(CONTRACT_PATH)
	var re := RegEx.new()
	assert_eq(re.compile(CONTRACT_VERSION_PATTERN), OK, "正则应能编译")

	var found: Array[int] = []
	for m in re.search_all(text):
		found.append(int(m.get_string(1)))
	assert_gt(found.size(), 0,
		"core_lab/CONTRACT.md 应写明 `CURRENT_SAVE_VERSION = <n>`（没写 = 契约没记存档版本这个公共面）")
	for v in found:
		assert_eq(v, SaveManager.CURRENT_SAVE_VERSION,
			"CONTRACT.md 写的 CURRENT_SAVE_VERSION = %d，代码是 %d —— 硬约束 #5 漂移，改常量必须同步契约"
				% [v, SaveManager.CURRENT_SAVE_VERSION])


func test_is_refcounted_not_node() -> void:
	assert_true(SaveManager.new() is RefCounted)


# ---------- helpers ----------

func _write_raw(path: String, text: String) -> void:
	var f := FileAccess.open(path, FileAccess.WRITE)
	assert_not_null(f, "应能打开写 %s" % [path])
	f.store_string(text)
	f.close()


func _stage(src_res: String, dst: String) -> void:
	_write_raw(dst, FileAccess.get_file_as_string(src_res))


func _rmtree(path: String) -> void:
	if not DirAccess.dir_exists_absolute(path):
		return
	var da := DirAccess.open(path)
	da.list_dir_begin()
	var name := da.get_next()
	while name != "":
		var full := path.path_join(name)
		if da.current_is_dir():
			_rmtree(full)
		else:
			da.remove(name)
		name = da.get_next()
	da.list_dir_end()
	DirAccess.remove_absolute(path)



func test_json_round_trip_precision_rejection_preserves_every_file() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"grain": 9007199254740994}))
	assert_eq(SaveManager.load_latest(TEST_DIR), {"grain": 9007199254740994})
	var path := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(path)
	assert_false(SaveManager.save(TEST_DIR, {"grain": 9007199254740993}))
	assert_push_error("JSON round-trip")
	assert_eq(FileAccess.get_file_as_bytes(path), before)
	assert_eq(DirAccess.open(TEST_DIR).get_files(), PackedStringArray(["save.json"]))
	assert_false(SaveManager.save(TEST_DIR, {"ok": 1}, 9007199254740993))
	assert_push_error("JSON round-trip")
	assert_eq(FileAccess.get_file_as_bytes(path), before)
	assert_true(SaveManager.save(TEST_DIR, {"grain": 9007199254740992}))
	assert_eq(SaveManager.load_latest(TEST_DIR), {"grain": 9007199254740992})
