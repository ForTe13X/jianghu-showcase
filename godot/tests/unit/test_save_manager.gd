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
const TEST_PROCESS_UNKNOWN := -1
const TEST_PROCESS_DEAD := 0
const TEST_PROCESS_LIVE := 1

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
	_rmtree(_write_lock_path())
	DirAccess.make_dir_recursive_absolute(TEST_DIR)


func after_all() -> void:
	_rmtree(TEST_DIR)
	_rmtree(_write_lock_path())


# ---------- round-trip 基础 ----------

func test_save_load_round_trip() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"hp": 30, "nested": {"gold": 5}}))
	var st: Variant = SaveManager.load_latest(TEST_DIR)
	assert_eq(st, {"hp": 30, "nested": {"gold": 5}}, "save→load_latest 应等值")
	assert_eq(SaveManager.latest_readable_version(TEST_DIR), SaveManager.CURRENT_SAVE_VERSION)


func test_save_if_absent_creates_once_and_preserves_an_occupied_slot() -> void:
	assert_true(SaveManager.save_if_absent(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	assert_false(SaveManager.save_if_absent(TEST_DIR, {"n": 2}))
	assert_push_error("save slot already exists")
	assert_eq(FileAccess.get_file_as_bytes(primary), before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")),
		"a refused first-save candidate must not rotate the committed slot")


func test_save_if_absent_refuses_fallback_or_corrupt_slot_without_rotation() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	_write_raw(primary, "corrupt existing save")
	var corrupt_bytes := FileAccess.get_file_as_bytes(primary)
	assert_false(SaveManager.save_if_absent(TEST_DIR, {"n": 2}))
	assert_push_error("save slot already exists")
	assert_eq(FileAccess.get_file_as_bytes(primary), corrupt_bytes,
		"an unreadable primary remains occupied")
	assert_eq(DirAccess.open(TEST_DIR).remove("save.json"), OK)
	assert_true(SaveManager.save(TEST_DIR, {"n": 3}))
	assert_true(SaveManager.save(TEST_DIR, {"n": 4}))
	var fallback := TEST_DIR.path_join("save.1.json")
	var fallback_bytes := FileAccess.get_file_as_bytes(fallback)
	assert_eq(DirAccess.open(TEST_DIR).remove("save.json"), OK)
	assert_false(SaveManager.save_if_absent(TEST_DIR, {"n": 5}))
	assert_push_error("save slot already exists")
	assert_false(FileAccess.file_exists(primary), "fallback occupancy must not create a new primary")
	assert_eq(FileAccess.get_file_as_bytes(fallback), fallback_bytes)


func test_save_if_absent_waits_for_the_shared_writer_lock() -> void:
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK)
	_write_raw(lock_path.path_join(SaveManager.WRITE_LOCK_OWNER_NAME),
		JSON.stringify({"pid": OS.get_process_id()}))
	assert_false(SaveManager.save_if_absent(TEST_DIR, {"n": 1}))
	assert_push_error("save slot is held")
	assert_false(SaveManager.save_exists(TEST_DIR), "a failed lock acquisition must not create a slot")
	_rmtree(lock_path)
	assert_true(SaveManager.save_if_absent(TEST_DIR, {"n": 1}),
		"the first-save candidate may retry after the writer releases the lock")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 1})


func test_latest_readable_version_tracks_first_valid_slot_without_mutating_saves() -> void:
	var state := {"schema_version": 1, "battles_fought": 0, "next_seed": 1}
	assert_true(SaveManager.save(TEST_DIR, state, SaveManager.CURRENT_SAVE_VERSION + 2))
	var primary := TEST_DIR.path_join("save.json")
	var bytes_before := FileAccess.get_file_as_bytes(primary)
	assert_eq(SaveManager.latest_readable_version(TEST_DIR), SaveManager.CURRENT_SAVE_VERSION + 2)
	assert_eq(FileAccess.get_file_as_bytes(primary), bytes_before, "version probe must not rewrite the envelope")
	assert_null(SaveManager.load_latest(TEST_DIR))
	assert_push_error("高于当前")
	assert_push_error("无可用存档")
	assert_eq(SaveManager.latest_readable_version(TEST_DIR), SaveManager.CURRENT_SAVE_VERSION + 2)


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


func test_save_rejects_a_file_in_place_of_the_slot_directory() -> void:
	var blocker := TEST_DIR.path_join("not_a_directory")
	var contents := "preserve this file"
	_write_raw(blocker, contents)
	assert_false(SaveManager.save(blocker, {"n": 1}))
	assert_push_error("存档路径已是文件")
	assert_eq(FileAccess.get_file_as_string(blocker), contents,
		"directory validation must leave the blocking file untouched")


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


func test_load_latest_rejects_future_version_and_preserves_envelope_bytes() -> void:
	# AC-05：从合法当前档只改版本戳，保留有效 state/hash，使测试命中「未来版本」而非坏信封分支。
	var future_version := SaveManager.CURRENT_SAVE_VERSION + 1
	assert_true(future_version > SaveManager.CURRENT_SAVE_VERSION)
	assert_true(SaveManager.save(TEST_DIR, {"n": 9}))
	var slot0 := TEST_DIR.path_join("save.json")
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(slot0))
	raw["save_version"] = future_version
	_write_raw(slot0, JSON.stringify(raw))
	var bytes_before := FileAccess.get_file_as_bytes(slot0)
	var envelope: Variant = SaveManager.read_envelope(slot0)
	assert_not_null(envelope, "未来版本信封本身应通过形状与完整性校验")
	assert_eq(envelope["save_version"], future_version)

	assert_null(SaveManager.load_latest(TEST_DIR), "当前 reader 不得降级读取未来存档")
	assert_push_error("高于当前")
	assert_push_error("无可用存档")
	assert_eq(FileAccess.get_file_as_bytes(slot0), bytes_before, "拒绝后原始未来存档字节必须保持不变")
	assert_eq(DirAccess.open(TEST_DIR).get_files(), PackedStringArray(["save.json"]),
		"拒绝后不得轮转、删除或新增存档槽位")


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


func test_writer_lock_rejects_a_second_process_without_rotating_the_committed_slot() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var bytes_before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK, "fault fixture acquires the shared slot lock")
	_write_raw(lock_path.path_join(SaveManager.WRITE_LOCK_OWNER_NAME),
		JSON.stringify({"pid": OS.get_process_id()}))

	assert_false(SaveManager.save(TEST_DIR, {"n": 2}), "an active writer must reject a competing save")
	assert_push_error("save slot is held")
	assert_eq(FileAccess.get_file_as_bytes(primary), bytes_before,
		"a rejected writer must not touch the latest committed envelope")
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")),
		"a rejected writer must not rotate the old envelope")
	_rmtree(lock_path)


func test_writer_lock_rejects_a_live_second_godot_process_and_releases_for_retry() -> void:
	var committed := {"n": 1}
	assert_true(SaveManager.save(TEST_DIR, committed))
	var primary := TEST_DIR.path_join("save.json")
	var bytes_before := FileAccess.get_file_as_bytes(primary)
	var slot_dir := ProjectSettings.globalize_path(TEST_DIR)
	var ready_path := TEST_DIR.path_join("lock_holder_ready")
	var release_path := TEST_DIR.path_join("lock_holder_release")
	var project_path := ProjectSettings.globalize_path("res://")
	var helper_path := ProjectSettings.globalize_path(
		"res://tests/unit/support/save_slot_lock_holder.gd")
	var child_pid := OS.create_process(OS.get_executable_path(), ["--headless", "--path",
		project_path, "--script", helper_path, "--", slot_dir, ready_path, release_path], false)
	assert_gt(child_pid, 0, "Godot must start the separate lock-holder process")
	if child_pid <= 0:
		return
	var wait_deadline := Time.get_ticks_msec() + 10000
	while not FileAccess.file_exists(ready_path) and Time.get_ticks_msec() < wait_deadline:
		await get_tree().process_frame
	assert_true(FileAccess.file_exists(ready_path), "child must report after acquiring the shared lock")
	if not FileAccess.file_exists(ready_path):
		_write_raw(release_path, "release")
		wait_deadline = Time.get_ticks_msec() + 10000
		while _test_process_state(child_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < wait_deadline:
			await get_tree().process_frame
		assert_eq(_test_process_state(child_pid), TEST_PROCESS_DEAD, "failed child setup must still release its process")
		return
	var child_owner_pid := int(FileAccess.get_file_as_string(ready_path))
	assert_eq(child_owner_pid, child_pid, "lock owner must be the live child process")
	assert_eq(_test_process_state(child_pid), TEST_PROCESS_LIVE, "the lock owner must still be alive during contention")

	assert_false(SaveManager.save(TEST_DIR, {"n": 2}),
		"a separate live Godot writer must be rejected while it owns the slot lock")
	assert_push_error("save slot is held")
	assert_eq(FileAccess.get_file_as_bytes(primary), bytes_before,
		"cross-process rejection must preserve the committed envelope byte-for-byte")
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")),
		"cross-process rejection must not rotate the committed envelope")

	_write_raw(release_path, "release")
	wait_deadline = Time.get_ticks_msec() + 10000
	while _test_process_state(child_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < wait_deadline:
		await get_tree().process_frame
	assert_eq(_test_process_state(child_pid), TEST_PROCESS_DEAD, "child must release its lock and exit")
	assert_true(SaveManager.save(TEST_DIR, {"n": 3}), "a new writer may retry after lock release")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 3})


func test_writer_lock_reclaims_lock_left_by_a_terminated_godot_process() -> void:
	var committed := {"n": 1}
	assert_true(SaveManager.save(TEST_DIR, committed))
	var primary := TEST_DIR.path_join("save.json")
	var bytes_before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	var ready_path := TEST_DIR.path_join("lock_crash_holder_ready")
	var release_path := TEST_DIR.path_join("lock_crash_holder_release")
	var project_path := ProjectSettings.globalize_path("res://")
	var helper_path := ProjectSettings.globalize_path(
		"res://tests/unit/support/save_slot_lock_holder.gd")
	var child_pid := OS.create_process(OS.get_executable_path(), ["--headless", "--path",
		project_path, "--script", helper_path, "--", ProjectSettings.globalize_path(TEST_DIR),
		ready_path, release_path], false)
	assert_gt(child_pid, 0, "Godot must start the process whose writer lock will be abandoned")
	if child_pid <= 0:
		return
	var wait_deadline := Time.get_ticks_msec() + 10000
	while not FileAccess.file_exists(ready_path) and Time.get_ticks_msec() < wait_deadline:
		await get_tree().process_frame
	assert_true(FileAccess.file_exists(ready_path), "child must report after acquiring the shared lock")
	if not FileAccess.file_exists(ready_path):
		_write_raw(release_path, "release")
		wait_deadline = Time.get_ticks_msec() + 10000
		while _test_process_state(child_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < wait_deadline:
			await get_tree().process_frame
		assert_eq(_test_process_state(child_pid), TEST_PROCESS_DEAD, "failed child setup must still release its process")
		return
	assert_eq(int(FileAccess.get_file_as_string(ready_path)), child_pid,
		"the abandoned lock must identify the child process as its owner")
	assert_true(DirAccess.dir_exists_absolute(lock_path), "the live child must hold the slot lock")
	assert_eq(_test_process_state(child_pid), TEST_PROCESS_LIVE, "the lock owner must be alive before termination")

	OS.kill(child_pid)
	wait_deadline = Time.get_ticks_msec() + 10000
	while _test_process_state(child_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < wait_deadline:
		await get_tree().process_frame
	assert_eq(_test_process_state(child_pid), TEST_PROCESS_DEAD, "the lock holder must be terminated before reclaim")
	if _test_process_state(child_pid) != TEST_PROCESS_DEAD:
		_write_raw(release_path, "release")
		wait_deadline = Time.get_ticks_msec() + 10000
		while _test_process_state(child_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < wait_deadline:
			await get_tree().process_frame
		return

	assert_true(DirAccess.dir_exists_absolute(lock_path),
		"process termination must leave the on-disk lock for stale-owner recovery")
	var owner_path := lock_path.path_join(SaveManager.WRITE_LOCK_OWNER_NAME)
	assert_true(FileAccess.file_exists(owner_path), "the abandoned owner marker must remain on disk")
	if FileAccess.file_exists(owner_path):
		var owner: Variant = JSON.parse_string(FileAccess.get_file_as_string(owner_path))
		assert_eq(int((owner as Dictionary).get("pid", -1)), child_pid,
			"stale recovery must inspect the process that actually held the lock")

	assert_true(SaveManager.save(TEST_DIR, {"n": 2}),
		"the next writer must reclaim a lock whose owning process has terminated")
	assert_false(DirAccess.dir_exists_absolute(lock_path), "successful save must release its replacement lock")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 2}, "the retry must publish the new state")
	assert_eq(FileAccess.get_file_as_bytes(TEST_DIR.path_join("save.1.json")), bytes_before,
		"stale-lock recovery must preserve the prior committed slot during rotation")


func test_ownerless_public_writer_lock_fails_closed_without_rotating() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK)
	assert_false(SaveManager.save(TEST_DIR, {"n": 2}),
		"a legacy ownerless public lock cannot be assumed stale")
	assert_push_error("unrecognized writer lock")
	assert_eq(FileAccess.get_file_as_bytes(primary), before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")))
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 1},
		"read-only cold recovery remains available under an unknown lock")
	_rmtree(lock_path)


func test_abandoned_private_lock_directories_are_ignored_by_next_writer() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var lock_path := _write_lock_path()
	var stage := lock_path + ".stage.abandoned"
	var retired := lock_path + ".retired.abandoned"
	for orphan in [stage, retired]:
		assert_eq(DirAccess.make_dir_absolute(orphan), OK)
		_write_raw(orphan.path_join(SaveManager.WRITE_LOCK_OWNER_NAME),
			JSON.stringify({"pid": 2147483647}))
	var expected := StateHash.of({"n": 1})
	assert_true(SaveManager.save_if_latest_matches(TEST_DIR, expected, {"n": 2}),
		"crash artifacts outside the public lock path cannot prevent a later save")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 2})
	assert_false(DirAccess.dir_exists_absolute(lock_path),
		"a completed writer must unpublish its public lock")
	assert_true(DirAccess.dir_exists_absolute(stage))
	assert_true(DirAccess.dir_exists_absolute(retired))
	_rmtree(stage)
	_rmtree(retired)


func test_dead_reclaim_claim_marker_can_be_taken_over_after_crash() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK)
	var dead_pid := 2147483647
	assert_eq(_test_process_state(dead_pid), TEST_PROCESS_DEAD,
		"the simulated killed claimant PID must not be live")
	_write_raw(lock_path.path_join("reclaim.%d.1.json" % dead_pid),
		JSON.stringify({"pid": dead_pid}))
	assert_true(SaveManager.save_if_latest_matches(TEST_DIR,
		StateHash.of({"n": 1}), {"n": 2}),
		"a killed stale-lock reclaimer leaves a recoverable claim marker")
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": 2})
	assert_eq(FileAccess.get_file_as_bytes(TEST_DIR.path_join("save.1.json")), before)
	assert_false(DirAccess.dir_exists_absolute(lock_path))


func test_dead_claim_marker_cannot_retire_a_live_replacement_owner() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK)
	var dead_claimant_pid := 2147483647
	assert_eq(_test_process_state(dead_claimant_pid), TEST_PROCESS_DEAD)
	# A reclaimer was killed just after claiming a replacement writer's marker.
	# The marker's content still identifies the live underlying owner.
	_write_raw(lock_path.path_join("reclaim.%d.1.json" % dead_claimant_pid),
		JSON.stringify({"pid": OS.get_process_id()}))
	assert_false(SaveManager.save(TEST_DIR, {"n": 2}))
	assert_push_error("save slot is held")
	assert_eq(FileAccess.get_file_as_bytes(primary), before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")))
	_rmtree(lock_path)


func test_live_same_process_claim_marker_cannot_be_reclaimed() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK)
	var dead_owner_pid := 2147483647
	assert_eq(_test_process_state(dead_owner_pid), TEST_PROCESS_DEAD)
	var claim_path := lock_path.path_join(
		"reclaim.%d.1.json" % OS.get_process_id())
	_write_raw(claim_path, JSON.stringify({"pid": dead_owner_pid}))
	assert_false(SaveManager.save(TEST_DIR, {"n": 2}),
		"another writer in this process must not retire a live claimant's lock")
	assert_push_error("save slot is held")
	assert_true(FileAccess.file_exists(claim_path))
	assert_eq(FileAccess.get_file_as_bytes(primary), before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")))
	_rmtree(lock_path)


func test_sibling_process_cannot_reclaim_live_writer_lock() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	var project_path := ProjectSettings.globalize_path("res://")
	var executable := OS.get_executable_path()
	var slot_dir := ProjectSettings.globalize_path(TEST_DIR)
	var holder_script := ProjectSettings.globalize_path(
		"res://tests/unit/support/save_slot_lock_holder.gd")
	var contender_script := ProjectSettings.globalize_path(
		"res://tests/unit/support/save_slot_cas_contender.gd")
	var holder_ready := TEST_DIR.path_join("live_holder_ready")
	var holder_release := TEST_DIR.path_join("live_holder_release")
	var holder_pid := OS.create_process(executable, ["--headless", "--path",
		project_path, "--script", holder_script, "--", slot_dir,
		holder_ready, holder_release], false)
	assert_gt(holder_pid, 0)
	if holder_pid <= 0:
		return
	var deadline := Time.get_ticks_msec() + 15000
	while not FileAccess.file_exists(holder_ready) and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_true(FileAccess.file_exists(holder_ready))
	if not FileAccess.file_exists(holder_ready):
		_write_raw(holder_release, "release")
		return
	assert_eq(_test_process_state(holder_pid), TEST_PROCESS_LIVE,
		"the separate contender must inspect a holder that is still alive")
	var contender_ready := TEST_DIR.path_join("live_contender_ready")
	var contender_start := TEST_DIR.path_join("live_contender_start")
	var contender_result := TEST_DIR.path_join("live_contender_result.json")
	var contender_pid := OS.create_process(executable, ["--headless", "--path",
		project_path, "--script", contender_script, "--", slot_dir,
		contender_ready, contender_start, contender_result,
		StateHash.of({"n": 1}), "2"], false)
	assert_gt(contender_pid, 0)
	if contender_pid <= 0:
		_write_raw(holder_release, "release")
		return
	deadline = Time.get_ticks_msec() + 15000
	while not FileAccess.file_exists(contender_ready) and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_true(FileAccess.file_exists(contender_ready))
	_write_raw(contender_start, "go")
	deadline = Time.get_ticks_msec() + 15000
	while _test_process_state(contender_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_eq(_test_process_state(contender_pid), TEST_PROCESS_DEAD)
	assert_true(FileAccess.file_exists(contender_result))
	if FileAccess.file_exists(contender_result):
		var result: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(contender_result))
		assert_eq(int(result["pid"]), contender_pid)
		assert_false(bool(result["accepted"]),
			"a sibling process must not treat the live holder as stale")
	assert_eq(_test_process_state(holder_pid), TEST_PROCESS_LIVE)
	var owner_path := _write_lock_path().path_join(SaveManager.WRITE_LOCK_OWNER_NAME)
	assert_true(FileAccess.file_exists(owner_path))
	if FileAccess.file_exists(owner_path):
		var owner: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(owner_path))
		assert_eq(int(owner.get("pid", -1)), holder_pid)
	assert_eq(FileAccess.get_file_as_bytes(primary), before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")))
	_write_raw(holder_release, "release")
	deadline = Time.get_ticks_msec() + 10000
	while _test_process_state(holder_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_eq(_test_process_state(holder_pid), TEST_PROCESS_DEAD)
	assert_false(DirAccess.dir_exists_absolute(_write_lock_path()))


func test_windows_liveness_probe_failure_keeps_lock_and_save_unchanged() -> void:
	if OS.get_name() != "Windows":
		pass_test("Windows-only tasklist failure injection; Unix liveness is covered by the live and stale lock tests")
		return
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary := TEST_DIR.path_join("save.json")
	var before := FileAccess.get_file_as_bytes(primary)
	var lock_path := _write_lock_path()
	assert_eq(DirAccess.make_dir_absolute(lock_path), OK)
	var owner_path := lock_path.path_join(SaveManager.WRITE_LOCK_OWNER_NAME)
	_write_raw(owner_path, JSON.stringify({"pid": 2147483647}))
	var original_windir := OS.get_environment("WINDIR")
	OS.set_environment("WINDIR", TEST_DIR.path_join("absent_windows_dir"))
	var accepted := SaveManager.save(TEST_DIR, {"n": 2})
	OS.set_environment("WINDIR", original_windir)
	assert_false(accepted,
		"an unavailable process-list probe must not authorize stale-lock reclaim")
	assert_push_error("save slot is held")
	assert_true(FileAccess.file_exists(owner_path))
	assert_eq(FileAccess.get_file_as_bytes(primary), before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.1.json")))
	_rmtree(lock_path)


func test_two_processes_contend_for_one_dead_lock_and_only_one_cas_wins() -> void:
	assert_true(SaveManager.save(TEST_DIR, {"n": 1}))
	var primary_before := FileAccess.get_file_as_bytes(TEST_DIR.path_join("save.json"))
	var project_path := ProjectSettings.globalize_path("res://")
	var executable := OS.get_executable_path()
	var slot_dir := ProjectSettings.globalize_path(TEST_DIR)
	var holder_script := ProjectSettings.globalize_path(
		"res://tests/unit/support/save_slot_lock_holder.gd")
	var contender_script := ProjectSettings.globalize_path(
		"res://tests/unit/support/save_slot_cas_contender.gd")
	var holder_ready := TEST_DIR.path_join("stale_holder_ready")
	var holder_release := TEST_DIR.path_join("stale_holder_release")
	var holder_pid := OS.create_process(executable, ["--headless", "--path",
		project_path, "--script", holder_script, "--", slot_dir,
		holder_ready, holder_release], false)
	assert_gt(holder_pid, 0)
	if holder_pid <= 0:
		return
	var deadline := Time.get_ticks_msec() + 15000
	while not FileAccess.file_exists(holder_ready) and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_true(FileAccess.file_exists(holder_ready), "the stale holder must acquire the lock")
	if not FileAccess.file_exists(holder_ready):
		_write_raw(holder_release, "release")
		return
	assert_eq(int(FileAccess.get_file_as_string(holder_ready)), holder_pid)
	OS.kill(holder_pid)
	deadline = Time.get_ticks_msec() + 10000
	while _test_process_state(holder_pid) != TEST_PROCESS_DEAD and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_eq(_test_process_state(holder_pid), TEST_PROCESS_DEAD)
	if _test_process_state(holder_pid) != TEST_PROCESS_DEAD:
		return
	assert_true(DirAccess.dir_exists_absolute(_write_lock_path()))
	var dead_claimant_pid := 2147483647
	assert_eq(_test_process_state(dead_claimant_pid), TEST_PROCESS_DEAD)
	assert_eq(DirAccess.rename_absolute(
		_write_lock_path().path_join(SaveManager.WRITE_LOCK_OWNER_NAME),
		_write_lock_path().path_join("reclaim.%d.1.json" % dead_claimant_pid)), OK,
		"the dead owner leaves a claim marker for both contenders to race over")
	var start_path := TEST_DIR.path_join("contenders_start")
	var ready_a := TEST_DIR.path_join("contender_a_ready")
	var ready_b := TEST_DIR.path_join("contender_b_ready")
	var result_a := TEST_DIR.path_join("contender_a_result.json")
	var result_b := TEST_DIR.path_join("contender_b_result.json")
	var expected_hash := StateHash.of({"n": 1})
	var contender_a := OS.create_process(executable, ["--headless", "--path",
		project_path, "--script", contender_script, "--", slot_dir,
		ready_a, start_path, result_a, expected_hash, "2"], false)
	var contender_b := OS.create_process(executable, ["--headless", "--path",
		project_path, "--script", contender_script, "--", slot_dir,
		ready_b, start_path, result_b, expected_hash, "3"], false)
	assert_gt(contender_a, 0)
	assert_gt(contender_b, 0)
	if contender_a <= 0 or contender_b <= 0:
		_write_raw(start_path, "go")
		return
	deadline = Time.get_ticks_msec() + 15000
	while (not FileAccess.file_exists(ready_a) or not FileAccess.file_exists(ready_b)) \
			and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_true(FileAccess.file_exists(ready_a) and FileAccess.file_exists(ready_b),
		"both contenders must be ready before the same start marker")
	_write_raw(start_path, "go")
	deadline = Time.get_ticks_msec() + 15000
	while (_test_process_state(contender_a) != TEST_PROCESS_DEAD or _test_process_state(contender_b) != TEST_PROCESS_DEAD) \
			and Time.get_ticks_msec() < deadline:
		await get_tree().process_frame
	assert_eq(_test_process_state(contender_a), TEST_PROCESS_DEAD)
	assert_eq(_test_process_state(contender_b), TEST_PROCESS_DEAD)
	assert_true(FileAccess.file_exists(result_a))
	assert_true(FileAccess.file_exists(result_b))
	if not FileAccess.file_exists(result_a) or not FileAccess.file_exists(result_b):
		return
	var a: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(result_a))
	var b: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(result_b))
	assert_eq(int(a["pid"]), contender_a)
	assert_eq(int(b["pid"]), contender_b)
	assert_eq(int(bool(a["accepted"])) + int(bool(b["accepted"])), 1,
		"the stale-lock race can publish only one compare-and-save candidate")
	var winner: Dictionary = a if bool(a["accepted"]) else b
	assert_eq(SaveManager.load_latest(TEST_DIR), {"n": int(winner["value"])})
	assert_eq(FileAccess.get_file_as_bytes(TEST_DIR.path_join("save.1.json")),
		primary_before, "the sole winner must preserve the prior committed slot")
	assert_false(DirAccess.dir_exists_absolute(_write_lock_path()))


func test_save_if_latest_matches_rejects_a_late_stale_candidate() -> void:
	var committed := {"n": 1}
	assert_true(SaveManager.save(TEST_DIR, committed))
	var expected_hash := StateHash.of(committed)
	var newer := {"n": 2}
	assert_true(SaveManager.save(TEST_DIR, newer))

	assert_false(SaveManager.save_if_latest_matches(TEST_DIR, expected_hash, {"n": 3}),
		"a late candidate built from an older slot revision must be rejected")
	assert_push_error("latest committed state changed")
	assert_eq(SaveManager.load_latest(TEST_DIR), newer,
		"rejection must preserve the newer writer's complete state")


func test_save_if_latest_matches_publishes_a_matching_detached_candidate() -> void:
	var committed := {"n": 1}
	assert_true(SaveManager.save(TEST_DIR, committed))
	var candidate := {"n": 2}
	assert_true(SaveManager.save_if_latest_matches(TEST_DIR, StateHash.of(committed), candidate))
	assert_eq(SaveManager.load_latest(TEST_DIR), candidate)


func test_locked_comparisons_refuse_future_primary_instead_of_matching_older_fallback() -> void:
	var old := {"n": 1}
	assert_true(SaveManager.save(TEST_DIR, old))
	assert_true(SaveManager.save(TEST_DIR, {"n": 2}, SaveManager.CURRENT_SAVE_VERSION + 1))
	var primary := TEST_DIR.path_join("save.json")
	var fallback := TEST_DIR.path_join("save.1.json")
	var primary_before := FileAccess.get_file_as_bytes(primary)
	var fallback_before := FileAccess.get_file_as_bytes(fallback)
	assert_eq(SaveManager.latest_readable_version(TEST_DIR), SaveManager.CURRENT_SAVE_VERSION + 1)
	assert_false(SaveManager.save_if_latest_matches(TEST_DIR, StateHash.of(old), {"n": 3}),
		"CAS must not skip a future-version top slot and match an older fallback")
	assert_push_error("newer save version")
	assert_false(SaveManager.latest_matches(TEST_DIR, StateHash.of(old)),
		"a no-write acknowledgement must also refuse a future-version top slot")
	assert_push_error("newer save version")
	assert_eq(FileAccess.get_file_as_bytes(primary), primary_before)
	assert_eq(FileAccess.get_file_as_bytes(fallback), fallback_before)
	assert_false(FileAccess.file_exists(TEST_DIR.path_join("save.2.json")),
		"failed comparisons must not rotate the slot chain")


func test_latest_matches_confirms_a_no_write_retry_against_the_current_slot() -> void:
	var committed := {"n": 1}
	assert_true(SaveManager.save(TEST_DIR, committed))
	var slot_path := TEST_DIR.path_join("save.json")
	var bytes_before := FileAccess.get_file_as_bytes(slot_path)
	assert_true(SaveManager.latest_matches(TEST_DIR, StateHash.of(committed)))
	assert_eq(FileAccess.get_file_as_bytes(slot_path), bytes_before,
		"an idempotent acknowledgement must not rotate or rewrite the slot")
	var newer := {"n": 2}
	assert_true(SaveManager.save(TEST_DIR, newer))
	assert_false(SaveManager.latest_matches(TEST_DIR, StateHash.of(committed)),
		"a stale host cannot acknowledge an older committed image")
	assert_true(SaveManager.latest_matches(TEST_DIR, StateHash.of(newer)))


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


func test_v10_to_v11_builtin_step_is_a_detached_envelope_identity() -> void:
	var old_state: Dictionary = {"opaque_consumer": {"value": 43}, "old_cursor": "9223372036854775807"}
	var migrated_v: Variant = SaveManager.migrate(old_state, 10, 11, SaveManager._migrations())
	assert_eq(migrated_v, old_state, "core step10 cannot invent world/source/reward facts")
	assert_eq(StateHash.of(migrated_v), StateHash.of(old_state))
	var migrated: Dictionary = migrated_v
	migrated["opaque_consumer"]["value"] = 44
	assert_eq(old_state["opaque_consumer"]["value"], 43, "envelope migration result is a deep copy")
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)


func test_v11_to_v12_builtin_step_preserves_opaque_world_bytes() -> void:
	var old_state := {"world": {"tiles": {"historical": {"coords": [6, 7], "stock": 3}}},
		"active_battle": {"world_revision_hash": "a".repeat(64), "checkpoint_payload": "opaque"}}
	var original_hash := StateHash.of(old_state)
	var migrated_v: Variant = SaveManager.migrate(old_state, 11, 12, SaveManager._migrations())
	assert_eq(StateHash.of(migrated_v), original_hash,
		"core step11 cannot add hex geography or alter a consumer's pending pins")
	var migrated: Dictionary = migrated_v
	migrated["world"]["tiles"]["historical"]["stock"] = 0
	assert_eq(old_state["world"]["tiles"]["historical"]["stock"], 3)


# ---------- v14→v15：信封恒等，不授予消费层新的来源权限 ----------
func test_v14_to_v15_builtin_step_preserves_opaque_consumer_and_cursor_without_admission() -> void:
	var old_state := {"consumer": {"active_schema": 4, "checkpoint": "old-exact-payload"},
		"world_rng_cursors": {"battle": "9223372036854775807"}}
	var before := StateHash.of(old_state)
	var migrated_v: Variant = SaveManager.migrate(old_state, 14, 15, SaveManager._migrations())
	assert_eq(migrated_v, old_state, "core step14 cannot admit civilian actors or modify a consumer record")
	assert_eq(StateHash.of(migrated_v), before)
	var migrated: Dictionary = migrated_v
	migrated["consumer"]["checkpoint"] = "changed-result-only"
	assert_eq(old_state["consumer"]["checkpoint"], "old-exact-payload", "identity must be detached")
	assert_eq(StateHash.of(old_state), before)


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


func test_real_v6_qinghe_prestate_fixture_migrates_to_current_and_cold_resaves() -> void:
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

## Godot's Unix is_process_running() reports an engine error for a reaped child
## or a synthetic absent PID. Query the process table independently for these
## process-based tests. Unknown or incomplete output must fail assertions, not
## silently count as a dead child.
func _test_process_state(pid: int) -> int:
	if pid <= 0:
		return TEST_PROCESS_UNKNOWN
	if OS.get_name() == "Windows":
		return TEST_PROCESS_LIVE if OS.is_process_running(pid) else TEST_PROCESS_DEAD
	if OS.get_name() not in ["Linux", "macOS", "FreeBSD", "NetBSD", "OpenBSD"]:
		return TEST_PROCESS_UNKNOWN
	if not FileAccess.file_exists("/bin/sh") or not FileAccess.file_exists("/bin/ps"):
		return TEST_PROCESS_UNKNOWN
	var output: Array = []
	var command := "/bin/ps -A -o pid=,stat= && printf '\\n__JH_TEST_PS_DONE__\\n'"
	var exit_code := OS.execute("/bin/sh", PackedStringArray(["-c", command]),
		output, false)
	if exit_code != 0 or output.size() != 1:
		return TEST_PROCESS_UNKNOWN
	var saw_self := false
	var saw_target := false
	var target_is_zombie := false
	var saw_completion := false
	for raw_row in String(output[0]).split("\n"):
		var row := String(raw_row).strip_edges()
		if row.is_empty():
			continue
		if row == "__JH_TEST_PS_DONE__":
			if saw_completion:
				return TEST_PROCESS_UNKNOWN
			saw_completion = true
			continue
		if saw_completion:
			return TEST_PROCESS_UNKNOWN
		var fields := row.replace("\t", " ").split(" ", false)
		if fields.size() != 2:
			return TEST_PROCESS_UNKNOWN
		var pid_text := String(fields[0])
		var process_state := String(fields[1])
		for index in range(pid_text.length()):
			var code := pid_text.unicode_at(index)
			if code < 48 or code > 57:
				return TEST_PROCESS_UNKNOWN
		var row_pid := int(pid_text)
		if row_pid <= 0 or process_state.is_empty():
			return TEST_PROCESS_UNKNOWN
		var is_zombie := process_state.begins_with("Z") or process_state.begins_with("X")
		if row_pid == OS.get_process_id():
			if is_zombie:
				return TEST_PROCESS_UNKNOWN
			saw_self = true
		if row_pid == pid:
			if saw_target:
				return TEST_PROCESS_UNKNOWN
			saw_target = true
			target_is_zombie = is_zombie
	if not saw_self or not saw_completion:
		return TEST_PROCESS_UNKNOWN
	return TEST_PROCESS_LIVE if saw_target and not target_is_zombie else TEST_PROCESS_DEAD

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


func _write_lock_path() -> String:
	return ProjectSettings.globalize_path(TEST_DIR).trim_suffix("/").trim_suffix("\\") \
		+ SaveManager.WRITE_LOCK_SUFFIX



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
