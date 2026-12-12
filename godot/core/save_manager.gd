class_name SaveManager
extends RefCounted
## 存档读写 + 版本迁移 + 原子写盘（core 共享协议，S7 落地）。纯静态函数，只用 FileAccess/DirAccess
## （非 Node，ADR-0002 #2：不依赖场景树）。canonical GameState 的持久化层。
##
## ── 存档信封（envelope）──
##   { "save_version": <int≥1>, "state_hash": <sha256 hex>, "state": <canonical state dict> }
##   · save_version：该存档的 state schema 版本（本类 CURRENT_SAVE_VERSION 为当前；旧版经迁移链升到当前）。
##   · state_hash：StateHash.of(state)，读盘时重算比对做**完整性校验**（防截断/篡改/位翻转）。
##     只哈希 state（信封元字段不入哈希）；StateHash 跨 JSON round-trip 稳定（whole-float→int），故写时的
##     内存 int 与读回的 JSON float 得同一 hash（gotcha #6/#8）。
##   · state = 各组件 to_dict 后的嵌套 Dictionary 树（非 live 对象）。
##
## ── 迁移链（线性 v(n)→v(n+1)）──
##   migrate(state, from, to, migrations)：逐版单步升级，migrations = {n: Callable(state)->Dictionary}。
##   缺步/降级/迁移器返回非对象 → fail-loud 返回 null。
##
##   **两层分工（S0 定案，见下方 _migrations 与 load_latest 的长注释）**：
##     · **信封层**（core 拥有）：键集合/哈希口径/槽位布局的变更。内建表 _migrations() 登记，load_latest 默认使用。
##     · **状态层**（消费层拥有）：GameState 长出新子树/字段时「旧档补什么默认值」。core **不认识任何 lab 的
##       字段**（同 _validate_state 的 W0-c 定案：core 在所有 lab 之下，认识某层形状=层次倒置），故这类迁移器
##       由消费层经 `load_latest(dir, state_migrations)` 注入；core 只提供机制（链 + fill_missing_keys_migrator
##       这个「补缺失键」工厂）。
##
##   落地破坏性变更时：bump CURRENT_SAVE_VERSION、补一份旧版 fixture，然后按层登记 ——
##   信封层进 _migrations()；状态层由该 lab 自己组装 defaults 并在其 load_latest 调用点注入。
##
## ── 原子写盘 + 3 份轮转 ──
##   槽位：save.json(最新) / save.1.json / save.2.json（SLOT_COUNT=3 代）。写序：
##     ① 全量写临时文件 save.tmp.json（未提交，旧档不动）；
##     ② 轮转：删最旧槽 → 各槽上移一位（腾空 save.json）；
##     ③ 提交：rename tmp → save.json（目标已腾空，不覆写）。
##   崩溃语义：①失败 = 旧档完好（只多个 tmp，load 忽略之）；②③间崩溃 = save.json 暂缺，但 save.1.json =
##   上一代好档，load_latest 逐槽回退恢复。**注**：Windows 的 rename 非 POSIX 级原子（覆写时先删后改），
##   故本类靠「先腾空目标再 rename」避免覆写窗口 + 逐槽回退兜底，而非依赖单次 rename 原子性（见 STATUS）。

## 当前存档版本。**v2（S0）**：v1 = W0-c genesis 时代的档 —— 那时 canonical GameState 只有
## `{schema_version, battles_fought, next_seed}` 三个键；其后 WT7a（current_day/player_tile/world）、
## WT7b（player）、codex finding #1（world_rng_cursors）、CL7a（wanted）陆续叠加子树，**每次都没走版本流程**
## （靠消费层「缺失即默认」/「判非法当无档」糊过去，见 test_game_state.gd::test_old_save_without_player_is_invalid
## 与 test_skeleton_main.gd 同名集成用例里写下的「保持不迁移」定案）。v2 就是给这段历史划线：
## **凡 save_version ≤ 1 的档，其 state 可能缺上述任一子树**；v2 起的档由写盘时的消费层保证形状完整。
## 补齐动作本身归消费层（core 不知道 tile/npc/wanted 的默认值），见 _migrations() 与 load_latest。
##
## **v3（L9a）**：canonical GameState 又长出两个子树——`inventory`（loot_lab 玩家持有聚合）与 `scavenged`
## （skeleton 搜刮台账）。这次**走了流程**：bump + 内建恒等步 + 消费层默认值注入
## （`SkeletonGameState.save_state_migrations()`）。信封仍未变，v3 标的同样是状态层分界。
##
## **v4（D-2，skeleton 消费 `report["outcome"]`）**：canonical GameState 又长出战果台账顶层子树 `record`
## **与嵌套字段 `player.hp_max`**（玩家 hp 战后落盘，上限须与当前血分开存，否则比值判断静默全错）。
## 同样走流程：bump + 内建恒等步 + 消费层默认值注入。**这一步的消费层迁移器是组合的**（顶层补缺 +
## `player` 子树补缺）——本工厂 `fill_missing_keys_migrator` 只补顶层键，补不到既有子树里面的新字段；
## 「player 里缺的补什么」是 skeleton 的语义，core 依旧一个都不认识（S0 分工不变，见 load_latest）。
##
## **v5（ADR-0012 survival/economy state contract）**：canonical GameState 一次性加性长出顶层
## `coin` / `satiety` / `morale` 三个整数余额与 `commodities` 开放词表子树。信封结构仍未变；core 只补
## v4→v5 恒等步，字段默认与形状仍由 skeleton 的状态层迁移器拥有。
## **v6（WT resource semantics）**：world tile shape gains persisted capacity and retires local_seed.
## Core still owns only the envelope identity step; the skeleton consumer owns the tile conversion.
## **v7（ADR-0015 Following A1）**：skeleton GameState schema 1→2 adds the strict qinghe_town
## subtree. Core owns only this envelope identity step; skeleton owns the dedicated v6→v7 state
## migration and final shape validation.
## **v8（B02 persistence foundation）**: skeleton GameState schema 2→3 adds empty-by-default
## attempt, active-battle and settlement-receipt ledgers. Core owns only the envelope identity step;
## skeleton owns the v7→v8 state migration and battle-record shape.
## v9: skeleton separates persistent current Qi from `player.stats.inner`.
## The envelope remains unchanged; skeleton owns the v8→v9 state migration.
## v10: skeleton distinguishes historical unverified pending RT records from
## Main-owned factory/reducer-verified records. Root GameState schema remains 4;
## skeleton owns the identity-preserving v9→v10 state migration.
## v11: a separate ordinary RT active4/receipt2 union. Skeleton's v10→v11
## migration rejects early new variants and preserves historical images exactly.
## v12: explicit source topology/region identities are available to consumers.
## The envelope step is identity; skeleton preserves historical world bytes and
## keeps an actual region expansion separate from load-side migration.
## v13: consumers may explicitly adopt a versioned civil-life child record.
## Loading historical state remains identity; pending world pins are not rebased.
## v14: consumers may explicitly adopt rich inventory/martial children outside pending.
## The same envelope admits consumer-owned source3 active4 and receipt3/payload2;
## Skeleton's v13 identity gate rejects these future reward claims. Core does
## not load source catalogs, allocate instances or upgrade historical pending.
## v15: detached civilian active5/receipt4 provenance boundary; envelope identity.
## v16: local active6/receipt5 and explicit eight-resident child3; envelope identity.
## v17: authored civilian profession source active7/receipt6; envelope identity.
## v18: physical civil response active8/receipt7 and explicit Town4/Life3 jobs.
## v19: explicit Town5/Job2 and source V4 active9/receipt8; envelope identity.
## v20: optional concrete escort ledger visit; consumer identity gate owns future claims.
## v21: explicit Lu Qing companion resources/assignment and real group encounter.
## The envelope remains identity; the owning consumer rejects future claims.
## v22: explicit seven-resident injury resources and Life5 recovery.
## Core adds only an envelope identity; consumer gates own future claims.
## v23: explicit Bamboo field visit and source-linked realtime lineage.
const CURRENT_SAVE_VERSION: int = 23
const SLOT_COUNT: int = 3

## 信封字段集合（唯一权威，顺序固定；决定未知键守卫 + 与 schema 由 test 的 drift 门锁死）。
const ENVELOPE_KEYS: PackedStringArray = ["save_version", "state_hash", "state"]

const BASENAME: String = "save"
const EXT: String = ".json"
const TMP_NAME: String = "save.tmp.json"
const WRITE_LOCK_SUFFIX: String = ".write-lock"
const WRITE_LOCK_OWNER_NAME: String = "owner.json"
const WRITE_LOCK_CLAIM_PREFIX: String = "reclaim."
const PS_COMPLETION_SENTINEL: String = "__JH_PS_DONE__"
static var _write_lock_private_seq: int = 0


## 原子写 state 到 dir_path（自动建目录 + 轮转）。成功 true；失败 push_error 返回 false（旧档不被破坏）。
## state 须为 canonical（整数-only、String 键），否则拒绝写盘（StateHash.of 返回 "" 即非法）。
static func save(dir_path: String, state: Dictionary, save_version: int = CURRENT_SAVE_VERSION) -> bool:
	var lock_path := _acquire_write_lock(dir_path)
	if lock_path.is_empty():
		return false
	var saved := _save_unlocked(dir_path, state, save_version)
	_release_write_lock(lock_path)
	return saved


## Create the first committed save only when no slot is occupied. Even a
## corrupt or future-version slot is an existing save and must not be rotated
## away by a cold New Game. The presence check shares the writer lock with
## every SaveManager writer.
static func save_if_absent(dir_path: String, state: Dictionary,
		save_version: int = CURRENT_SAVE_VERSION) -> bool:
	var lock_path := _acquire_write_lock(dir_path)
	if lock_path.is_empty():
		return false
	if save_exists(dir_path):
		push_error("SaveManager.save_if_absent: save slot already exists; candidate rejected")
		_release_write_lock(lock_path)
		return false
	var saved := _save_unlocked(dir_path, state, save_version)
	_release_write_lock(lock_path)
	return saved


## Compare-and-save for detached host transactions. The lock covers both the
## latest-state comparison and slot rotation so a delayed candidate cannot
## replace a newer commit from another cooperating process.
static func save_if_latest_matches(dir_path: String, expected_state_hash: String,
		state: Dictionary, state_migrations: Dictionary = {},
		save_version: int = CURRENT_SAVE_VERSION) -> bool:
	if expected_state_hash.length() != 64:
		push_error("SaveManager.save_if_latest_matches: expected state hash is invalid")
		return false
	var lock_path := _acquire_write_lock(dir_path)
	if lock_path.is_empty():
		return false
	if latest_readable_version(dir_path) > CURRENT_SAVE_VERSION:
		push_error("SaveManager.save_if_latest_matches: latest readable slot has a newer save version; candidate rejected")
		_release_write_lock(lock_path)
		return false
	var current: Variant = load_latest(dir_path, state_migrations)
	if typeof(current) != TYPE_DICTIONARY or StateHash.of(current) != expected_state_hash:
		push_error("SaveManager.save_if_latest_matches: latest committed state changed; candidate rejected")
		_release_write_lock(lock_path)
		return false
	var saved := _save_unlocked(dir_path, state, save_version)
	_release_write_lock(lock_path)
	return saved


## A no-write compare for idempotent host acknowledgements. It uses the same
## slot lock as save_if_latest_matches, so true has one committed-state
## linearization point without rotating an otherwise unchanged save.
static func latest_matches(dir_path: String, expected_state_hash: String,
		state_migrations: Dictionary = {}) -> bool:
	if expected_state_hash.length() != 64:
		push_error("SaveManager.latest_matches: expected state hash is invalid")
		return false
	var lock_path := _acquire_write_lock(dir_path)
	if lock_path.is_empty():
		return false
	if latest_readable_version(dir_path) > CURRENT_SAVE_VERSION:
		push_error("SaveManager.latest_matches: latest readable slot has a newer save version; comparison rejected")
		_release_write_lock(lock_path)
		return false
	var current: Variant = load_latest(dir_path, state_migrations)
	var matches := typeof(current) == TYPE_DICTIONARY \
		and StateHash.of(current) == expected_state_hash
	_release_write_lock(lock_path)
	return matches


## Publish a fully marked directory as the slot lock. A crash before the rename
## leaves only a private staging directory; a crash after it leaves a readable
## owner marker. A dead owner may be claimed by renaming that marker first, so
## two reclaimers cannot both retire different generations of the public lock.
## Unknown and historical ownerless public locks fail closed.
static func _acquire_write_lock(dir_path: String) -> String:
	if not _ensure_dir(dir_path):
		return ""
	var absolute_dir := ProjectSettings.globalize_path(dir_path).trim_suffix("/").trim_suffix("\\")
	var lock_path := absolute_dir + WRITE_LOCK_SUFFIX
	var stage_path := _private_write_lock_path(lock_path, "stage")
	if stage_path.is_empty() or DirAccess.make_dir_absolute(stage_path) != OK:
		push_error("SaveManager: could not prepare save-slot writer lock '%s'" % lock_path)
		return ""
	var owner_file := FileAccess.open(stage_path.path_join(WRITE_LOCK_OWNER_NAME), FileAccess.WRITE)
	if owner_file == null:
		_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
		push_error("SaveManager: could not write save-slot lock owner '%s'" % stage_path)
		return ""
	owner_file.store_string(JSON.stringify({"pid": OS.get_process_id()}))
	owner_file.flush()
	owner_file.close()
	if _write_lock_owner_pid(stage_path.path_join(WRITE_LOCK_OWNER_NAME)) \
			!= OS.get_process_id():
		_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
		push_error("SaveManager: staged save-slot lock owner could not be verified")
		return ""
	if OS.get_name() != "Windows":
		return _publish_unix_write_lock(lock_path, stage_path)
	for ignored_attempt in range(3):
		var err := DirAccess.rename_absolute(stage_path, lock_path)
		if err == OK:
			return lock_path
		if not DirAccess.dir_exists_absolute(lock_path):
			continue
		if not _reclaim_stale_write_lock(lock_path, stage_path):
			_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
			return ""
	_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
	push_error("SaveManager: could not acquire save-slot writer lock '%s'" % lock_path)
	return ""


## POSIX directory rename can replace an existing empty directory. Publish
## with exclusive mkdir instead, then move the prewritten marker into it.
## A crash in that short gap leaves an ownerless public lock that fails closed.
static func _publish_unix_write_lock(lock_path: String, stage_path: String) -> String:
	if OS.get_name() not in ["Linux", "macOS", "FreeBSD", "NetBSD", "OpenBSD"]:
		_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
		push_error("SaveManager: writer lock publication is unsupported on this platform")
		return ""
	for ignored_attempt in range(3):
		var err := DirAccess.make_dir_absolute(lock_path)
		if err == OK:
			var public_owner := lock_path.path_join(WRITE_LOCK_OWNER_NAME)
			if DirAccess.rename_absolute(
					stage_path.path_join(WRITE_LOCK_OWNER_NAME), public_owner) != OK:
				_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
				push_error("SaveManager: could not publish Unix writer lock owner '%s'" % lock_path)
				return ""
			_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
			if _write_lock_owner_pid(public_owner) != OS.get_process_id():
				push_error("SaveManager: published Unix writer lock owner could not be verified")
				return ""
			return lock_path
		if not DirAccess.dir_exists_absolute(lock_path):
			continue
		if not _reclaim_stale_write_lock(lock_path, stage_path):
			_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
			return ""
	_cleanup_private_write_lock(stage_path, WRITE_LOCK_OWNER_NAME)
	push_error("SaveManager: could not acquire Unix save-slot writer lock '%s'" % lock_path)
	return ""


static func _release_write_lock(lock_path: String) -> void:
	var retired_path := _private_write_lock_path(lock_path, "retired")
	if retired_path.is_empty() or DirAccess.rename_absolute(lock_path, retired_path) != OK:
		push_error("SaveManager: could not release save-slot writer lock '%s'" % lock_path)
		return
	_cleanup_private_write_lock(retired_path, WRITE_LOCK_OWNER_NAME)


static func _reclaim_stale_write_lock(lock_path: String, stage_path: String) -> bool:
	var lock_dir := DirAccess.open(lock_path)
	if lock_dir == null or not lock_dir.get_directories().is_empty():
		push_error("SaveManager: save slot has an unrecognized writer lock '%s'" % lock_path)
		return false
	var files := lock_dir.get_files()
	if files.size() != 1:
		push_error("SaveManager: save slot has an unrecognized writer lock '%s'" % lock_path)
		return false
	var marker_name := String(files[0])
	var marker_path := lock_path.path_join(marker_name)
	var marker_pid := -1
	var original_owner_pid := -1
	var already_claimed := false
	if marker_name == WRITE_LOCK_OWNER_NAME:
		marker_pid = _write_lock_owner_pid(marker_path)
		original_owner_pid = marker_pid
	else:
		var claim_body := marker_name.trim_prefix(WRITE_LOCK_CLAIM_PREFIX).trim_suffix(".json")
		var pieces := claim_body.split(".")
		if marker_name.begins_with(WRITE_LOCK_CLAIM_PREFIX) \
				and marker_name.ends_with(".json") and pieces.size() == 2 \
				and pieces[0].is_valid_int() and pieces[1].is_valid_int() \
				and _write_lock_owner_pid(marker_path) > 0:
			marker_pid = int(pieces[0])
			original_owner_pid = _write_lock_owner_pid(marker_path)
			already_claimed = true
	if marker_pid <= 0 or original_owner_pid <= 0:
		push_error("SaveManager: save slot has an unrecognized writer lock '%s'" % lock_path)
		return false
	# A rival reclaimer may have replaced the dead lock between our directory
	# listing and claim. The claim file still contains its original owner PID;
	# never retire a lock whose underlying writer is now alive.
	if already_claimed and not _process_is_definitely_dead(original_owner_pid):
		push_error("SaveManager: save slot is held by process %d" % original_owner_pid)
		return false
	if not _process_is_definitely_dead(marker_pid):
		push_error("SaveManager: save slot is held by process %d" % marker_pid)
		return false
	# A fresh claim is required even when the inherited marker was itself a
	# claim left by a dead process. Otherwise two reclaimers can both retire it,
	# and the slower one may retire the winner's newly published live lock.
	# The private stage directory was reserved by atomic mkdir before reclaim.
	# Its sequence gives concurrent threads in this process disjoint claim names.
	# On Windows, renaming a file onto an existing file deletes the destination,
	# so never use the inherited name or an occupied claim destination.
	var stage_nonce_text := stage_path.get_extension()
	if not stage_nonce_text.is_valid_int() or int(stage_nonce_text) <= 0:
		push_error("SaveManager: stale writer lock has no private claim identity")
		return false
	var stage_nonce := int(stage_nonce_text)
	var claim_name := ""
	var claim_marker_path := ""
	for candidate_index in range(32):
		var claim_nonce := stage_nonce * 32 + candidate_index
		var candidate_name := "%s%d.%d.json" % [WRITE_LOCK_CLAIM_PREFIX,
			OS.get_process_id(), claim_nonce]
		var candidate_path := lock_path.path_join(candidate_name)
		if candidate_name == marker_name or FileAccess.file_exists(candidate_path) \
				or DirAccess.dir_exists_absolute(candidate_path):
			continue
		claim_name = candidate_name
		claim_marker_path = candidate_path
		break
	if claim_name.is_empty():
		push_error("SaveManager: no free stale writer lock claim name '%s'" % lock_path)
		return false
	if DirAccess.rename_absolute(marker_path, claim_marker_path) != OK:
		push_error("SaveManager: stale writer lock claim changed '%s'" % lock_path)
		return false
	var claimed_owner_pid := _write_lock_owner_pid(claim_marker_path)
	if claimed_owner_pid != original_owner_pid \
			or not _process_is_definitely_dead(claimed_owner_pid):
		# A replacement writer may now own the public path. Leave its claimed
		# marker in place: it retains the live PID and is safe for its owner to
		# unpublish. Renaming it back could delete a newer owner marker on Windows.
		push_error("SaveManager: stale writer lock changed during claim '%s'" % lock_path)
		return false
	marker_name = claim_name
	var retired_path := _private_write_lock_path(lock_path, "retired")
	if retired_path.is_empty() or DirAccess.rename_absolute(lock_path, retired_path) != OK:
		push_error("SaveManager: stale writer lock could not be retired '%s'" % lock_path)
		return false
	_cleanup_private_write_lock(retired_path, marker_name)
	return true


## Godot's process-liveness query tracks only this process's children. Writer
## PIDs can belong to sibling or unrelated Godot processes, so reclaim needs
## a complete external process snapshot. A failed or malformed probe refuses
## reclaim. Unix uses a shell completion sentinel because Godot can report a
## signaled child as exit 0 there.
static func _process_is_definitely_dead(pid: int) -> bool:
	if pid <= 0 or pid == OS.get_process_id():
		return false
	var output: Array = []
	var windows := OS.get_name() == "Windows"
	var exit_code := -1
	if windows:
		var windir := OS.get_environment("WINDIR")
		if windir.is_empty():
			return false
		var tasklist_path := windir.path_join("System32/tasklist.exe")
		if not FileAccess.file_exists(tasklist_path):
			return false
		exit_code = OS.execute(tasklist_path,
			PackedStringArray(["/FO", "CSV", "/NH"]), output, true)
	elif OS.get_name() in ["Linux", "macOS", "FreeBSD", "NetBSD", "OpenBSD"]:
		if not FileAccess.file_exists("/bin/sh") or not FileAccess.file_exists("/bin/ps"):
			return false
		var command := "/bin/ps -A -o pid= && printf '\\n__JH_PS_DONE__\\n'"
		exit_code = OS.execute("/bin/sh", PackedStringArray(["-c", command]),
			output, false)
	else:
		return false
	if exit_code != 0 or output.size() != 1:
		return false
	var rows := String(output[0]).split("\n")
	var last_data_row := rows.size()
	if not windows:
		var last_nonblank := -1
		for index in range(rows.size() - 1, -1, -1):
			if not String(rows[index]).strip_edges().is_empty():
				last_nonblank = index
				break
		if last_nonblank < 0 or String(rows[last_nonblank]).strip_edges() \
				!= PS_COMPLETION_SENTINEL:
			return false
		last_data_row = last_nonblank
	var saw_self := false
	var saw_target := false
	var saw_row := false
	for index in range(last_data_row):
		var row := String(rows[index]).strip_edges()
		if row.is_empty():
			continue
		var listed_pid := -1
		if windows:
			# tasklist CSV: "image name","PID",...; parse the second field exactly.
			if not row.begins_with("\"") or not row.ends_with("\""):
				return false
			var name_end := row.find("\",\"")
			if name_end <= 1:
				return false
			var pid_start := name_end + 3
			var pid_end := row.find("\",", pid_start)
			if pid_end <= pid_start:
				return false
			listed_pid = _parse_decimal_pid(row.substr(pid_start, pid_end - pid_start))
		else:
			listed_pid = _parse_decimal_pid(row)
		if listed_pid < 0:
			return false
		saw_row = true
		if listed_pid == OS.get_process_id():
			saw_self = true
		if listed_pid == pid:
			saw_target = true
	return saw_row and saw_self and not saw_target


static func _parse_decimal_pid(value: String) -> int:
	if value.is_empty() or value.length() > 10:
		return -1
	for index in range(value.length()):
		var codepoint := value.unicode_at(index)
		if codepoint < 48 or codepoint > 57:
			return -1
	return int(value)


static func _write_lock_owner_pid(owner_path: String) -> int:
	if not FileAccess.file_exists(owner_path):
		return -1
	var parser := JSON.new()
	if parser.parse(FileAccess.get_file_as_string(owner_path)) != OK \
			or typeof(parser.data) != TYPE_DICTIONARY:
		return -1
	var owner: Dictionary = parser.data
	var value: Variant = owner.get("pid", null)
	if typeof(value) == TYPE_INT:
		return int(value)
	if typeof(value) == TYPE_FLOAT:
		var parsed_pid: Variant = CoreNum.coerce_int(value)
		if parsed_pid != null:
			return int(parsed_pid)
	return -1


static func _private_write_lock_path(lock_path: String, purpose: String) -> String:
	for ignored_attempt in range(32):
		_write_lock_private_seq += 1
		var candidate := "%s.%s.%d.%d" % [lock_path, purpose,
			OS.get_process_id(), _write_lock_private_seq]
		if not DirAccess.dir_exists_absolute(candidate) \
				and not FileAccess.file_exists(candidate):
			return candidate
	return ""


static func _cleanup_private_write_lock(path: String, marker_name: String) -> void:
	var marker_path := path.path_join(marker_name)
	if FileAccess.file_exists(marker_path) and DirAccess.remove_absolute(marker_path) != OK:
		push_error("SaveManager: could not clean private save-slot lock marker '%s'" % marker_path)
	if DirAccess.dir_exists_absolute(path) and DirAccess.remove_absolute(path) != OK:
		push_error("SaveManager: could not clean private save-slot lock '%s'" % path)


static func _save_unlocked(dir_path: String, state: Dictionary, save_version: int) -> bool:
	if save_version < 1:
		push_error("SaveManager.save: save_version 须为正整数，得到 %d" % [save_version])
		return false
	var state_hash := StateHash.of(state)
	if state_hash == "":
		push_error("SaveManager.save: state 非 canonical（含小数 float/非串键），拒绝写盘（见 ADR-0002 #4）")
		return false
	var envelope := {"save_version": save_version, "state_hash": state_hash, "state": state}
	var text := JSON.stringify(envelope, "\t")
	# Validate the exact serialized text before even creating a directory or tmp file.
	# JSON number parsing can round an otherwise valid int64 (for example 2^53+1).
	# Numeric Dictionary equality is too weak; compare the canonical hash and exact version.
	var parser := JSON.new()
	if parser.parse(text) != OK or typeof(parser.data) != TYPE_DICTIONARY:
		push_error("SaveManager.save: JSON round-trip 解析失败，拒绝写盘")
		return false
	var parsed: Dictionary = parser.data
	if not is_same(CoreNum.coerce_int(parsed.get("save_version")), save_version) \
			or StateHash.of(parsed["state"]) != state_hash:
		push_error("SaveManager.save: JSON round-trip 无法保留版本或 StateHash，拒绝写盘")
		return false
	if not _ensure_dir(dir_path):
		return false

	# ① 写并回读临时文件；字节不全时不轮转任何已提交槽。
	var tmp_path := dir_path.path_join(TMP_NAME)
	if not _write_file(tmp_path, text):
		return false
	var expected_bytes := text.to_utf8_buffer()
	var verify := FileAccess.open(tmp_path, FileAccess.READ)
	if verify == null:
		push_error("SaveManager.save: 无法回读临时文件 '%s'" % tmp_path)
		return false
	var bytes_match := verify.get_length() == expected_bytes.size()
	if bytes_match:
		bytes_match = verify.get_buffer(expected_bytes.size()) == expected_bytes \
			and verify.get_error() == OK
	verify.close()
	if not bytes_match:
		push_error("SaveManager.save: 临时文件字节与已验证信封不一致，拒绝轮转 '%s'" % tmp_path)
		return false
	# ② 轮转腾空 save.json。
	if not _rotate(dir_path):
		return false
	# ③ 提交：tmp → save.json（目标已腾空，rename 不覆写）。
	var da := DirAccess.open(dir_path)
	if da == null:
		push_error("SaveManager.save: 无法打开目录 '%s' 做提交" % [dir_path])
		return false
	if da.rename(TMP_NAME, _slot_name(0)) != OK:
		push_error("SaveManager.save: 提交失败（%s → %s）" % [TMP_NAME, _slot_name(0)])
		return false
	return true


## 加载最新可用存档 → 迁移到 CURRENT_SAVE_VERSION → 校验 → 返回 canonical state（int-typed）。
## 逐槽回退：save.json 缺失/损坏则试 save.1.json、save.2.json（崩溃恢复）。全不可用 push_error 返回 null。
##
## **`state_migrations`（S0 新增，可选，默认 {} = 只用内建表）**：消费层注册的**状态层**迁移器
## `{n(int): Callable(state)->Dictionary}`，含义同 migrate 的表（n 表 v(n)→v(n+1)）。为何要这个口子：
## GameState 长出新子树后，「v1 旧档该补什么默认值」的语义权威在拥有该子树的 lab（出生 tile 是
## world_tile_lab 的内容 ID、玩家 stats/loadout 是 skeleton 的、wanted 形状是 crime_law_lab 的、world.tiles
## 要从 data/tiles/ 播种），**core 一个都不认识也不该认识**（同 _validate_state 的 W0-c 定案）。若硬在 core 里
## 写死这些字面量，产出的将是「结构过 is_valid 但世界空、玩家假」的档 —— 比 fail-loud 更糟。故 core 出机制
## （本参数 + fill_missing_keys_migrator），消费层出默认值。典型调用：
##   `SaveManager.load_latest(dir, {1: SaveManager.fill_missing_keys_migrator(MyGameState.v1_defaults())})`
##
## **合并语义**：同一版本步上，注册项**覆盖**内建项（内建项是信封层缺省，见 _migrations()）。键非 int →
## fail-loud 返回 null（不静默忽略：一个 "1" 字符串键会既不覆盖内建、又永不被 migrate 命中，表现为「档加载
## 成功但没补齐」的静默错档）。
static func load_latest(dir_path: String, state_migrations: Dictionary = {}) -> Variant:
	var chain: Dictionary = _migrations()
	for v in state_migrations:
		if typeof(v) != TYPE_INT:
			push_error("SaveManager.load_latest: state_migrations 的键须为 int 版本号，得到 %s（%s）" % [v, type_string(typeof(v))])
			return null
		chain[v] = state_migrations[v]
	for i in range(SLOT_COUNT):
		var p := dir_path.path_join(_slot_name(i))
		if not FileAccess.file_exists(p):
			continue
		var env: Variant = read_envelope(p)
		if env == null:
			continue  # 损坏槽，read_envelope 已 push_error；回退下一槽
		var sv: int = env["save_version"]
		if sv > CURRENT_SAVE_VERSION:
			push_error("SaveManager.load_latest: 存档版本 %d 高于当前 %d（来自更新版本？）'%s'" % [sv, CURRENT_SAVE_VERSION, p])
			continue
		var migrated: Variant = migrate(env["state"], sv, CURRENT_SAVE_VERSION, chain)
		if migrated == null:
			continue  # migrate 已 push_error；回退
		if not _validate_state(migrated):
			push_error("SaveManager.load_latest: 迁移后 state 未过校验 '%s'" % [p])
			continue
		return migrated
	push_error("SaveManager.load_latest: '%s' 无可用存档（缺失/损坏/不可迁移）" % [dir_path])
	return null


## dir_path 下是否存在**任一**存档槽文件（save.json / save.1.json / save.2.json）。纯静态、只查存在性。
## 用途：调用方（如 skeleton 的存档预检查）判「是否值得走 load_latest」——空目录（首次启动无档）对
## load_latest 是异常会 push_error 污染日志/测试，故先用本函数廉价预检、避开无谓 push_error。**只查存在、
## 不校验完整性/形状**（那是 load_latest 的职责）：任一槽文件存在即 true。调用方**不得硬编码槽命名格式**
## （save.json/save.1.json…是本类私有约定，见 _slot_name），故「有无可用存档」这一存在性查询归本类公共面。
static func save_exists(dir_path: String) -> bool:
	for i in range(SLOT_COUNT):
		if FileAccess.file_exists(dir_path.path_join(_slot_name(i))):
			return true
	return false


## Version on the first readable slot, in the same priority order as load_latest.
## Callers can block writes when that slot belongs to a newer game version.
## Corrupt slots are skipped exactly as they are during normal recovery.
static func latest_readable_version(dir_path: String) -> int:
	for i in range(SLOT_COUNT):
		var path := dir_path.path_join(_slot_name(i))
		if not FileAccess.file_exists(path):
			continue
		# This is a silent probe so the owning load path can report one useful
		# diagnostic instead of reporting malformed data twice.
		var parser := JSON.new()
		if parser.parse(FileAccess.get_file_as_string(path)) != OK or typeof(parser.data) != TYPE_DICTIONARY:
			continue
		var parsed: Dictionary = parser.data
		var valid := parsed.size() == ENVELOPE_KEYS.size()
		for key in ENVELOPE_KEYS:
			valid = valid and parsed.has(key)
		if not valid or typeof(parsed["state_hash"]) != TYPE_STRING \
				or typeof(parsed["state"]) != TYPE_DICTIONARY:
			continue
		var version: Variant = CoreNum.coerce_int(parsed["save_version"])
		if version == null or int(version) < 1:
			continue
		var state_hash := StateHash.of(parsed["state"])
		if state_hash.is_empty() or state_hash != String(parsed["state_hash"]):
			continue
		return int(version)
	return 0


## 读单个存档文件 → 校验信封结构 + 完整性 → 返回 {save_version(int), state_hash, state(int-typed canonical)}。
## 任一环节非法 push_error 返回 null。不做迁移（迁移由 load_latest/migrate 组合），故可读任意历史版本 fixture。
static func read_envelope(path: String) -> Variant:
	if not FileAccess.file_exists(path):
		push_error("SaveManager.read_envelope: 文件不存在 '%s'" % [path])
		return null
	# 用实例 JSON.parse（返回错误码，静默）而非静态 parse_string（对畸形 JSON 抛引擎错误）——
	# 存档层须优雅处理损坏文件（逐槽回退是正常路径），不应喷引擎错误。
	var json := JSON.new()
	if json.parse(FileAccess.get_file_as_string(path)) != OK:
		push_error("SaveManager.read_envelope: JSON 解析失败（第 %d 行：%s）'%s'" % [json.get_error_line(), json.get_error_message(), path])
		return null
	var parsed: Variant = json.data
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("SaveManager.read_envelope: 顶层必须是 JSON 对象 '%s'" % [path])
		return null

	for k in parsed:
		if not ENVELOPE_KEYS.has(k):
			push_error("SaveManager.read_envelope: 未知信封键 '%s'（允许：%s）" % [k, ", ".join(ENVELOPE_KEYS)])
			return null
	for k in ENVELOPE_KEYS:
		if not parsed.has(k):
			push_error("SaveManager.read_envelope: 缺信封字段 '%s'" % [k])
			return null

	var sv: Variant = CoreNum.coerce_int(parsed["save_version"])  # JSON 整数解析为 float
	if sv == null or (sv as int) < 1:
		push_error("SaveManager.read_envelope: save_version 须为正整数，得到 %s" % [parsed["save_version"]])
		return null
	if typeof(parsed["state_hash"]) != TYPE_STRING or (parsed["state_hash"] as String).is_empty():
		push_error("SaveManager.read_envelope: state_hash 须为非空字符串，得到 %s" % [parsed["state_hash"]])
		return null
	if typeof(parsed["state"]) != TYPE_DICTIONARY:
		push_error("SaveManager.read_envelope: state 须为对象，得到 %s" % [type_string(typeof(parsed["state"]))])
		return null

	var recomputed := StateHash.of(parsed["state"])
	if recomputed == "":
		push_error("SaveManager.read_envelope: state 非 canonical（含小数/非串键），无法校验完整性 '%s'" % [path])
		return null
	if recomputed != parsed["state_hash"]:
		push_error("SaveManager.read_envelope: 完整性校验失败（期望 %s，重算得 %s）'%s'" % [parsed["state_hash"], recomputed, path])
		return null

	return {
		"save_version": int(sv),
		"state_hash": parsed["state_hash"],
		"state": _canonicalize_numbers(parsed["state"]),  # JSON float → int-typed，使 reducer 等消费方可直接用
	}


## 把 state 从 from_version 逐版单步迁移到 to_version（线性 v(n)→v(n+1)）。
## migrations = {n(int): Callable(state:Dictionary)->Dictionary}，n 表 v(n)→v(n+1) 迁移器。
## 入口 deep-copy（原件不被动）；from==to 为恒等（返回深拷贝）。缺步/降级/迁移器返回非对象 → push_error 返回 null。
static func migrate(state: Dictionary, from_version: int, to_version: int, migrations: Dictionary) -> Variant:
	if from_version > to_version:
		push_error("SaveManager.migrate: 拒绝降级（from %d > to %d）；本链只支持 v(n)→v(n+1) 升级" % [from_version, to_version])
		return null
	var working: Dictionary = state.duplicate(true)
	var v := from_version
	while v < to_version:
		if not migrations.has(v):
			push_error("SaveManager.migrate: 缺 v%d→v%d 的迁移器（迁移链断裂）" % [v, v + 1])
			return null
		var fn: Variant = migrations[v]
		if not (fn is Callable) or not (fn as Callable).is_valid():
			push_error("SaveManager.migrate: v%d 迁移器不是有效 Callable" % [v])
			return null
		var next: Variant = (fn as Callable).call(working)
		if typeof(next) != TYPE_DICTIONARY:
			push_error("SaveManager.migrate: v%d→v%d 迁移器返回非对象（失败）" % [v, v + 1])
			return null
		working = next
		v += 1
	return working


## 造一个「补齐缺失**顶层**键」的迁移器：defaults 里 state 缺的键补上，**已有键一律不动**。
## 这是状态层迁移最常见的形状（schema 长出新子树 → 旧档补默认值），故把机制沉到 core，避免各 lab 各写
## 一份微妙不同的 lambda。**默认值本身（哪些键、补什么）是调用方的语义**，core 只搬运。
##
## 三条保证（都是「旧档能安全过链」的前提）：
##   ① **不覆写**：已存在的键保留原值 —— 玩家进度绝不被默认值冲掉。
##   ② **幂等**：跑两次等于跑一次。关键在于「同一 save_version 下的档可能新旧混杂」：本项目 v1 既有
##      W0-c 三键 genesis 档，也有今天写的完整形状档（都盖 save_version=1 的戳），同一个 v1→v2 迁移器
##      必须对两者都正确 —— 补缺 = 前者被补齐、后者原样通过。
##   ③ **深拷贝**：每次调用现取一份 defaults 的深拷贝，故多次迁移产出的 state 之间不共享嵌套对象
##      （否则改一份档会改到另一份）；调用方持有的 defaults 也不会被迁移结果的后续改动污染。
static func fill_missing_keys_migrator(defaults: Dictionary) -> Callable:
	var frozen: Dictionary = defaults.duplicate(true)  # 与调用方后续改动解耦
	return func(state: Dictionary) -> Dictionary:
		var fresh: Dictionary = frozen.duplicate(true)  # 每次调用一份新的，产出间不共享引用
		var out: Dictionary = state.duplicate(true)
		for k in fresh:
			if not out.has(k):
				out[k] = fresh[k]
		return out


## **内建**（信封层）迁移表：键 n = 把 v(n) 迁移到 v(n+1) 的 Callable(state)->Dictionary。
##
## **v1→v2 内建步 = 恒等**，这是刻意的，不是占位：v1 与 v2 的**信封**（ENVELOPE_KEYS / state_hash 口径 /
## 槽位布局）完全相同，core 层无事可做；v2 这个版本号标的是**状态层**的分界（见 CURRENT_SAVE_VERSION 注释）。
## 而状态层要补的 current_day / player_tile / world.tiles / player / wanted / world_rng_cursors 六个子树，
## 其默认值全是 lab 内容（tile 与 npc 的 ID、crime_law 的 wanted 形状、要从 world_tile_lab 的 data/tiles/
## 播种的整个世界），**core 不认识**——由消费层经 load_latest 的 state_migrations 注入（覆盖本恒等步）。
##
## 恒等步用 `fill_missing_keys_migrator({})`（补 0 个键）表达，而非另写一个 lambda：复用同一份被单测覆盖的
## 机制，且写明「本步的语义就是『补齐』，只不过 core 这一层没有可补的键」。**它不能省** —— 表里缺 1 号步
## 会让 migrate 判「迁移链断裂」，把今天所有盖 v1 戳的完好开发档一律读成损坏档。
##
## **v2→v3 同理（L9a）**：`inventory`/`scavenged` 是状态层的新子树，信封层无事可做 → 又一个恒等步；
## 同样**不能省**，否则所有盖 v2 戳的档被判「迁移链断裂」读成损坏档。真正的补齐由
## `SkeletonGameState.save_state_migrations()` 注入并覆盖本步（合并语义见 load_latest）。
##
## **v3→v4 同理（D-2）**：`record` 顶层子树 + `player.hp_max` 嵌套字段，信封层仍无事可做 → 第三个恒等步。
## **v4→v5 同理（ADR-0012）**：`coin`/`satiety`/`morale`/`commodities` 全是消费层状态，故第四步仍是
## 信封层恒等；真正的默认值由 `SkeletonGameState.save_state_migrations()` 注入。
## **v5→v6 同理（WT resource semantics）**：world tiles are consumer state, so core supplies only
## identity and skeleton injects the explicit migration.
static func _migrations() -> Dictionary:
	return {
		1: fill_missing_keys_migrator({}),
		2: fill_missing_keys_migrator({}),
		3: fill_missing_keys_migrator({}),
		4: fill_missing_keys_migrator({}),
		5: fill_missing_keys_migrator({}),
		6: fill_missing_keys_migrator({}),
		7: fill_missing_keys_migrator({}),
		8: fill_missing_keys_migrator({}),
		9: fill_missing_keys_migrator({}),
		10: fill_missing_keys_migrator({}),
		11: fill_missing_keys_migrator({}),
		12: fill_missing_keys_migrator({}),
		13: fill_missing_keys_migrator({}),
		14: fill_missing_keys_migrator({}),
		15: fill_missing_keys_migrator({}),
		16: fill_missing_keys_migrator({}),
		17: fill_missing_keys_migrator({}),
		18: fill_missing_keys_migrator({}),
		19: fill_missing_keys_migrator({}),
		20: fill_missing_keys_migrator({}),
		21: fill_missing_keys_migrator({}),
		22: fill_missing_keys_migrator({}),
	}


## state 校验器：须为 Dictionary 且 canonical（StateHash.of 不 fail）。
## 具体 GameState 形状校验归消费层不归 core（core 在所有 lab 之下，认识某层形状=层次倒置，
## W0-c 定案）——各 lab 自行叠加形状校验（如 SkeletonGameState.is_valid），本函数保持通用。
static func _validate_state(state: Variant) -> bool:
	if typeof(state) != TYPE_DICTIONARY:
		return false
	return StateHash.of(state) != ""


## 深拷贝 v，把 whole-number float 回收为 int（JSON 把整数也解析为 float，gotcha #6）。
## 仅在完整性校验通过后调用（此时 state 必 canonical、无小数 float），故为全函数无失败路径：
## 遇非整数 float（不会发生）原样透传。dict/array 递归，其余标量原样。
static func _canonicalize_numbers(v: Variant) -> Variant:
	match typeof(v):
		TYPE_FLOAT:
			var iv: Variant = CoreNum.coerce_int(v)
			return iv if iv != null else v
		TYPE_DICTIONARY:
			var out := {}
			for k in (v as Dictionary):
				out[k] = _canonicalize_numbers(v[k])
			return out
		TYPE_ARRAY:
			var out_arr := []
			for e in (v as Array):
				out_arr.append(_canonicalize_numbers(e))
			return out_arr
		_:
			return v


## 轮转：删最旧槽 → 各槽上移一位，腾空 save.json（供随后 tmp 提交）。先删目标再 rename，避免 Windows
## 覆写非原子问题。任一步失败 push_error 返回 false。
static func _rotate(dir_path: String) -> bool:
	var da := DirAccess.open(dir_path)
	if da == null:
		push_error("SaveManager: 无法打开目录 '%s' 做轮转" % [dir_path])
		return false
	var oldest := _slot_name(SLOT_COUNT - 1)
	if da.file_exists(oldest):
		if da.remove(oldest) != OK:
			push_error("SaveManager: 删除最旧槽 '%s' 失败" % [oldest])
			return false
	# 从高到低：save.1→save.2，再 save.json→save.1（每个目标已在上一轮腾空）。
	for i in range(SLOT_COUNT - 1, 0, -1):
		var src := _slot_name(i - 1)
		var dst := _slot_name(i)
		if da.file_exists(src):
			if da.rename(src, dst) != OK:
				push_error("SaveManager: 轮转 '%s' → '%s' 失败" % [src, dst])
				return false
	return true


## 槽位文件名：i==0 → save.json；否则 save.<i>.json。
static func _slot_name(i: int) -> String:
	if i == 0:
		return BASENAME + EXT
	return "%s.%d%s" % [BASENAME, i, EXT]


## 确保目录存在（幂等）。失败 push_error 返回 false。
static func _ensure_dir(dir_path: String) -> bool:
	if DirAccess.dir_exists_absolute(dir_path):
		return true
	if FileAccess.file_exists(dir_path):
		push_error("SaveManager: 存档路径已是文件，不能作为目录 '%s'" % [dir_path])
		return false
	var err := DirAccess.make_dir_recursive_absolute(dir_path)
	if err != OK:
		push_error("SaveManager: 无法创建目录 '%s'（err %d）" % [dir_path, err])
		return false
	return true


## 全量写文本到 path（覆写）。失败 push_error 返回 false。
static func _write_file(path: String, text: String) -> bool:
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		push_error("SaveManager: 无法打开写 '%s'（err %d）" % [path, FileAccess.get_open_error()])
		return false
	var stored := f.store_string(text)
	f.flush()
	f.close()
	if not stored:
		push_error("SaveManager: 写入未完成 '%s'" % path)
		return false
	return true
