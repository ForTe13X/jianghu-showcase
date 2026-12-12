extends GutTest
## WorldEncounterTrigger loader 单测（WT7b；world_tile_lab `enc.*` 世界遭遇触发器，纯数据 RefCounted）。
## 覆盖：happy path（wired/unwired）+ to_dict round-trip + fail-loud 守卫 + is_wired + schema drift 门 +
## 5 个 seed 触发器真加载（**D-12 起全部已 wired**）+ **D-12 装配钉**（挂了 encounter_tables 的 tile
## 必须真能打起来，见 `TILE_ENCOUNTER_WIRING`）。

const SCHEMA_PATH := "res://labs/world_tile_lab/data/schemas/world_encounter_trigger.schema.json"
const TRIGGERS_DIR := "res://labs/world_tile_lab/data/encounter_triggers/"
const TILES_DIR := "res://labs/world_tile_lab/data/tiles/"
const ENCOUNTERS_DIR := "res://labs/combat_lab/data/encounters/"

## **D-12 装配表**（**Y-1 起值是「逐条 [enc, encounter] 的有序表」**，因为一格可以挂多条遭遇）：
## tile → 它 `encounter_tables` 的**每一条** `enc.*` → 该触发器指向的 combat `encounter.*`。
## 这张表是「五格里到底有几格真会打、各会打起什么」的**唯一可执行陈述**——三条 D-2/D-4a/D-10 都围绕
## 「出行会遭遇 → 遭遇扣血 → hp 是有限预算」论证，而 D-12 之前这条链的第三环只有竹林道一格接着
## （另三个触发器 `encounter_id` 全是 `null` → `build_setup` 返 null → 不打、直接回世界屏）。
## **把任一条改回 `null`、改指别的模板、或往 tile 上挂一条没登记的 `enc.*`，
## `test_every_mounted_tile_really_fights` 立刻红**（顺序也钉——`encounter_tables` 是等权抽取池，
## 改顺序会改 `pick_weighted` 的落点）。
## 选型实测（玩家 = `SkeletonGameState.PLAYER_SEED_STATS` + 起手 build `npc.qinghe.chen_yu`，
## 恰好等于这些模板自带的玩家占位单位，故 `sim_runner --sim` 测的就是运行时那一场；seed 1..500）：
##   · `duel_standoff`（1v1 hp110）  胜 100.0% / 期望失血  3.66 —— 破庙必须能从第 1 天起反复刷（boss + 四本秘籍都在这）
##   · `duel_rival`（1v1 hp135 窄巷） 胜  72.2% / 期望失血 88.74 —— 废镖局是只为装备去的死路支线，代价该真疼
##   · `skirmish_1v3`（1v3）          胜   0.2% / 期望失血119.94 —— 黑风岭是**build 门**：换控制流 build 后同一场 76.2%
##   · `bamboo_ambush`（1v2 窄巷 · 波次 · 捕网手，**Z-3 重制**）胜 **84.60% / 84.80%**
##     （`--sim --seed 1` / `--seed 1001`，各 500 场）/ 期望失血 **60.52 / 57.50**
##     （400 个 run seed 两个互不重叠窗口，起手 build、满血、零装备，口径 `120 − max(final_hp,0)`）
##     —— **出清河镇的唯一一步，此前是 53.6% / 92.18，比每一格玩家有权不去的支线都狠**（标定倒挂）。
##     重制**没动血/攻/防/速/闪五项**（仍 75/18/7/12/6），动的是拓扑 + 波次 + role + 内力曲线，
##     详见 `reports/z3_first_step_landed.md`。
##   · **Y-1 新增的两格中等难度**（`reports/y1_mid_band_encounters.md`，同 harness 同 seed 窗口）：
##     `escort_loot_split`（1v2 盗宝贼 hp55）胜 89.4% / 期望失血 44.84 ·
##     `escort_chain_grab`（1v2 锁链手+盗宝贼）胜 76.4% / 期望失血 67.93
##     —— 两者都落在 [20,80]，即「打得赢、但要付代价」这一档**第一次在世界上可达**
##     （此前废镖局那一格只有 88.74 那一种结果）。
const TILE_ENCOUNTER_WIRING := {
	"tile.qinghe.bamboo_road": [
		["enc.qinghe.bamboo_ambush", "encounter.qinghe.bamboo_ambush"],
	],
	"tile.qinghe.abandoned_escort": [
		["enc.qinghe.escort_looter", "encounter.qinghe.duel_rival"],
		["enc.qinghe.escort_loot_split", "encounter.qinghe.escort_loot_split"],
		["enc.qinghe.escort_chain_grab", "encounter.qinghe.escort_chain_grab"],
		["enc.qinghe.escort_ironclad", "encounter.qinghe.escort_ironclad"],
	],
	"tile.qinghe.blackwind_foothill": [
		["enc.qinghe.blackwind_patrol", "encounter.qinghe.skirmish_1v3"],
	],
	"tile.qinghe.ruined_temple": [
		["enc.qinghe.temple_scavenger", "encounter.qinghe.duel_standoff"],
		["enc.qinghe.temple_thunder_guard", "encounter.qinghe.temple_thunder_guard"],
	],
	## **P-1 新增的两格**（清河县 5 → 7 格）。两格各恰挂 1 条 —— 既有 5 格的池子一个字没动，
	## 故 `pick_weighted` 的消费次数与落点对既有路线逐位不变（Y-1「单项池零消费」那条耦合不受影响）。
	"tile.qinghe.mass_grave": [
		["enc.qinghe.grave_robbers", "encounter.qinghe.grave_robbers"],
	],
	"tile.qinghe.stone_buddha_cliff": [
		["enc.qinghe.stone_arhat", "encounter.qinghe.stone_arhat"],
	],
}


func _base() -> Dictionary:
	return {"schema_version": 1, "id": "enc.qinghe.test", "display_name": "测试触发器", "encounter_id": null}


# ---------- happy path + round-trip ----------

func test_wired_trigger_loads() -> void:
	var raw := _base()
	raw["encounter_id"] = "encounter.qinghe.test"
	var t := WorldEncounterTrigger.from_dict(raw)
	assert_not_null(t)
	assert_eq(t.id, "enc.qinghe.test")
	assert_eq(String(t.encounter_id), "encounter.qinghe.test")
	assert_true(t.is_wired(), "非空 encounter_id → is_wired")


func test_unwired_trigger_loads() -> void:
	var t := WorldEncounterTrigger.from_dict(_base())
	assert_not_null(t)
	assert_eq(t.encounter_id, null, "null encounter_id = 未装配（合法占位）")
	assert_false(t.is_wired(), "null encounter_id → 未装配")


func test_missing_encounter_id_defaults_null() -> void:
	var raw := _base()
	raw.erase("encounter_id")
	var t := WorldEncounterTrigger.from_dict(raw)
	assert_not_null(t)
	assert_eq(t.encounter_id, null, "缺 encounter_id = 未装配")


func test_round_trips() -> void:
	var raw := _base()
	raw["encounter_id"] = "encounter.qinghe.test"
	var t := WorldEncounterTrigger.from_dict(raw)
	assert_eq(t.to_dict(), raw, "to_dict 应逐字段还原（canonical 顺序）")


func test_from_json_string() -> void:
	var t := WorldEncounterTrigger.from_json_string('{"id": "enc.qinghe.x"}')
	assert_not_null(t)
	assert_eq(t.id, "enc.qinghe.x")


# ---------- fail-loud 守卫 ----------

func test_rejects_unknown_key() -> void:
	var raw := _base()
	raw["bogus"] = 1
	assert_null(WorldEncounterTrigger.from_dict(raw))
	assert_push_error("未知键")


func test_rejects_missing_id() -> void:
	var raw := _base()
	raw.erase("id")
	assert_null(WorldEncounterTrigger.from_dict(raw))
	assert_push_error("'id' 必填")


func test_rejects_empty_id() -> void:
	var raw := _base()
	raw["id"] = ""
	assert_null(WorldEncounterTrigger.from_dict(raw))
	assert_push_error("'id' 必填")


func test_rejects_bad_schema_version() -> void:
	var raw := _base()
	raw["schema_version"] = 2
	assert_null(WorldEncounterTrigger.from_dict(raw))
	assert_push_error("schema_version")


func test_rejects_empty_string_encounter_id() -> void:
	# null 是合法「未装配」，但给了非 null 就必须是非空字符串（空串 = 误配）。
	var raw := _base()
	raw["encounter_id"] = ""
	assert_null(WorldEncounterTrigger.from_dict(raw))
	assert_push_error("encounter_id")


func test_rejects_non_string_encounter_id() -> void:
	var raw := _base()
	raw["encounter_id"] = 42
	assert_null(WorldEncounterTrigger.from_dict(raw))
	assert_push_error("encounter_id")


func test_from_json_string_rejects_non_object() -> void:
	assert_null(WorldEncounterTrigger.from_json_string("[1, 2]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- schema drift 门 ----------

func test_keys_match_schema() -> void:
	var schema: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	var schema_keys: Array = schema["keys"]
	assert_eq(Array(WorldEncounterTrigger.TRIGGER_KEYS), schema_keys,
		"TRIGGER_KEYS 与 schema.keys 不同步（改字段须同改 loader + schema）")


# ---------- seed 内容真加载 ----------

## 目录里的触发器全能加载；**D-12 起全部已装配 `encounter_id`**（此前只有 bamboo_ambush（WT7b）
## 与 jingang_trial（S3 boss）两个）。**Y-1 追加两个**（废镖局那一格的两档中等难度遭遇）。
## `enc.qinghe.jingang_trial` **不进任何 tile 的 `encounter_tables`**——boss 是「站到破庙按按钮」的确定性入口，
## 不是赶路时随机撞见，故与那 4 个「tile 挂表随机触发」的 seed 触发器同 schema 而不同用途
## （见 `SkeletonGameState.BOSS_ENC`）。
## 废镖局账房也是实际室内入口，不追加到 tile 的随机遭遇池。
func test_seed_triggers_load() -> void:
	var da := DirAccess.open(TRIGGERS_DIR)
	assert_not_null(da, "触发器目录应存在")
	var count := 0
	var wired := 0
	var escort_ledger_found := false
	var companion_found := false
	for f in da.get_files():
		if not f.ends_with(".json"):
			continue
		count += 1
		var t := WorldEncounterTrigger.from_json_string(FileAccess.get_file_as_string(TRIGGERS_DIR + f))
		assert_not_null(t, "seed 触发器 %s 应能加载" % f)
		if t.is_wired():
			wired += 1
		if t.id == "enc.qinghe.escort_ledger":
			escort_ledger_found = true
			assert_eq(t.encounter_id, "encounter.qinghe.escort_ledger", "账房入口必须指向实际账房遭遇")
		if t.id == "enc.qinghe.mass_grave_companion":
			companion_found = true
			assert_eq(t.encounter_id, "encounter.qinghe.mass_grave_companion", "actual companion trigger binds its authored carrier")
			assert_true(FileAccess.file_exists(ENCOUNTERS_DIR + "mass_grave_companion.json"), "bound initialization carrier must exist")
	assert_eq(count, 13, "13 triggers: 12 existing plus actual mass-grave companion entry")
	assert_eq(wired, 13, "all 13 authored triggers have actual encounter bindings")
	assert_true(escort_ledger_found, "目录必须包含账房入口 enc.qinghe.escort_ledger")

	assert_true(companion_found, "actual companion entry enc.qinghe.mass_grave_companion must be present")


# ---------- D-12：五格里到底有几格真会打（本文件最强的那条钉） ----------

## **每一个挂在 tile `encounter_tables` 上的 `enc.*` 都必须真能打起来**：触发器存在 · `is_wired()` ·
## `encounter_id` 恰好等于 `TILE_ENCOUNTER_WIRING` 登记的那个 combat 模板 · 而且那个模板文件真的在。
## **Y-1 起逐条走一格的整张池子**（一格可挂多条，废镖局现挂 3 条），且 `encounter_tables` 与登记表
## **逐位（含顺序）相等**——顺序是 `pick_weighted` 的落点依据，不是装饰。
## **变异钉**：把任一条的 `encounter_id` 改回 `null`（或改指别的模板/打错字/往 tile 上偷加一条没登记的
## `enc.*`/调换池内顺序），本用例至少一条断言红。
## 断言用的是**具体串相等**，不是「落在某个集合里」——`null` 归一化后是 `""`，与任何期望值都不相等，
## 故失败值不可能满足断言（`docs/journal/2026-07-26-assertions-satisfied-by-failure.md`）。
func test_every_mounted_tile_really_fights() -> void:
	var da := DirAccess.open(TILES_DIR)
	assert_not_null(da, "tile 目录应存在")
	var seen: Dictionary = {}
	var checked_entries := 0
	for f in da.get_files():
		if not f.ends_with(".json"):
			continue
		var tile := WorldTileState.from_json_string(FileAccess.get_file_as_string(TILES_DIR + f))
		assert_not_null(tile, "seed tile %s 应能加载" % f)
		if tile.encounter_tables.is_empty():
			continue      # 清河镇：无挂表 = TravelResolver 完全跳过掷骰（合法「不会打」）
		assert_true(TILE_ENCOUNTER_WIRING.has(tile.id),
			"tile '%s' 挂了 encounter_tables 却不在 D-12 装配表里——新挂表的格必须同时登记期望模板" % tile.id)
		var rows: Array = TILE_ENCOUNTER_WIRING[tile.id]
		var expected_encs: Array = []
		for r in rows:
			expected_encs.append(String((r as Array)[0]))
		assert_eq(Array(tile.encounter_tables), expected_encs,
			"tile '%s' 的 encounter_tables 应逐位（含顺序）等于 %s" % [tile.id, expected_encs])
		for r in rows:
			var row: Array = r
			var trig := WorldEncounterTrigger.from_json_string(
				FileAccess.get_file_as_string(TRIGGERS_DIR + _basename_of(String(row[0])) + ".json"))
			assert_not_null(trig, "触发器 %s 应存在且能加载" % row[0])
			assert_true(trig.is_wired(),
				"触发器 %s 的 encounter_id 是 null = 走到这格「不打、直接回世界屏」——D-12 就是来消灭这个占位的" % row[0])
			assert_eq(_wired_id(trig), String(row[1]),
				"触发器 %s 应指向 combat 模板 %s" % [row[0], row[1]])
			assert_true(FileAccess.file_exists(ENCOUNTERS_DIR + _basename_of(String(row[1])) + ".json"),
				"combat 模板文件 %s.json 应存在（内容 linter R2 的运行时复核）" % _basename_of(String(row[1])))
			checked_entries += 1
		seen[tile.id] = true
	assert_eq(seen.size(), TILE_ENCOUNTER_WIRING.size(),
		"清河县 **7** 格里应恰有 **6** 格挂了会打起来的遭遇（只有清河镇无挂表）——少一格 = 又有人把 encounter_id 改回了 null")
	assert_eq(checked_entries, 10,
		"六格合计应挂 10 条会打起来的遭遇（竹林道 1 + 破庙 2 + 黑风寨山脚 1 + 废镖局 4 + **乱葬岗 1 + 石佛崖 1**）——数不对说明有人加/删了池内条目却没动登记表")


## 三格的具体指向（D-12 选型的可读记账；与上面那条互补——上面证「都接上了」，这条证「接的是选中的那个」）。
func test_d12_wiring_targets() -> void:
	assert_eq(_encounter_of("temple_scavenger"), "encounter.qinghe.duel_standoff",
		"破庙拾荒客 = 1v1 弱敌（实测起手 build 胜率 100%、期望失血 3.66）——破庙是 boss + 四本秘籍所在，必须能从第 1 天起反复刷")
	assert_eq(_encounter_of("escort_looter"), "encounter.qinghe.duel_rival",
		"废镖局盗宝贼 = 1v1 强敌·窄巷（实测 72.2% / 88.74）——只为装备去的死路支线，代价该真疼")
	assert_eq(_encounter_of("blackwind_patrol"), "encounter.qinghe.skirmish_1v3",
		"黑风寨巡逻队 = 1v3（起手 build 实测 0.2% / 换控制流 build 76.2%）——全世界唯一一处 build 选择本身是通行证的地方")


# ---------- Y-1：世界上第一次出现「打得赢、但要付代价」这一档 ----------

## D-12 交回的四格，**在起手 build 下**期望失血是 3.66 / 88.74 / 92.18 / 119.94 —— 没有一格落在
## [20, 80]。那不是战斗系统的性质（`reports/d12_encounter_wiring.md` §2 的订正框 +
## `reports/x4_waste_band_reachability.md`：分布本身是连续的，31.10% 的单场战果落在 hp∈[1,90]），
## 而是**内容采样**的性质：没有人造过中间档模板。Y-1 造了两个，并把它们挂到废镖局那一格。
##
## 本条钉的是**指向**（「接的是选中的那两个」，同 `test_d12_wiring_targets` 的分工）；
## 「都接上了、且池子逐位如登记」由 `test_every_mounted_tile_really_fights` 钉。
## 实测（`sim_runner --sim --seed 1 --runs 500`，玩家 = 起手 build、满血、无装备，口径同 D-12 §1）：
##   · `escort_loot_split`（1v2 盗宝贼 hp55/atk15/def6）胜 89.4% / 期望失血 44.84 / 中位 34 / 胜时 35.93
##   · `escort_chain_grab`（锁链手 hp65 + 盗宝贼 hp55）胜 76.4% / 期望失血 67.93 / 中位 71 / 胜时 51.85
## 详见 `reports/y1_mid_band_encounters.md`（含世界路径 400 run seed 的分布复核与换 build/带装备两轴）。
func test_y1_mid_band_wiring_targets() -> void:
	assert_eq(_encounter_of("escort_loot_split"), "encounter.qinghe.escort_loot_split",
		"废镖局·分赃 = 1v2 双盗宝贼（起手 build 实测胜 89.4% / 期望失血 44.84）——中等难度轻档")
	assert_eq(_encounter_of("escort_chain_grab"), "encounter.qinghe.escort_chain_grab",
		"废镖局·锁链手擒拿 = 锁链手 + 盗宝贼（起手 build 实测胜 76.4% / 期望失血 67.93）——中等难度重档，擒拿手的 cripple 是难度来源")


# ---------- R-1：世界上第一次出现「同一件甲，这一格该穿、那一格该脱」 ----------

## Y-1 让世界第一次有了「打得赢但要付代价」这一档；**R-1 要的是另一件事：让代价对不同的准备给出
## 方向相反的答案**（第八轮外部评审判据 ②）。做法不是再改一格的数字，而是**新造两格并挂上世界**，
## 且这两格分别落在竹林道的两个邻居上 —— 于是玩家在**出发前**就要决定「今天去哪一格、穿哪件甲」。
##
## ## 两格各自把哪一维钉死、把哪一维打开（这才是「方向相反」的机制来源，不是调数调出来的）
##   · **废镖局·夺甲贼**（`abandoned_escort`）：敌速 7/6。玩家基速 14，即使穿上全仓最重的
##     `item.armor.xuanwu_zhongjia`（`speed −4` → 10）、再被 `skill.grapple.qinna` 的 `status.cripple`
##     压 2 点（→ 8），**仍严格快过 7** —— 故**这一格按构造与速度无关**（S-2 那个旋钮在这里是关的）。
##     剩下的唯一变量是「每次挨打扣多少」：两个敌人、慢、厚、只打物理 → 场次长、挨打次数多
##     → `defense` 与 `flat_reduction` 线性生效。**重甲赢。**
##   · **破庙·雷部护法**（`ruined_temple`）：护法的 kit 是 `skill.blade.benlei_dao`（`element: thunder`）——
##     **全仓第一个对玩家打非 neutral 属性的敌人**。改前 42 份 fixture 的敌方 kit 全部 `element: neutral`，
##     于是 `StatusDef.resists` / `DamagePipeline.GROUP_RESIST` 这条通道在**玩家防御侧零活样本**：
##     装备目录里 `item.armor.bugui_ruanjia` 的「避雷罡气」（`resists.thunder = +3000`）与
##     `item.armor.xuanwu_zhongjia` 的「金刚不坏（罩门畏雷）」（`resists.thunder = −10000` → 因子被
##     `RESIST_FACTOR_MAX_BP` 夹到 ×2）**写在物品名里、却谁也没兑现过**。这一格把它兑现了：
##     同一件重甲在这里**比不穿还糟**。**软甲赢。**
##
## ## 实测（第八轮判据 ② 要求的形状：现有 runner、每场景 n=400 × 两个互不重叠窗口、配对 95% CI）
## 走运行时全路径（`new_game(s)` → `LtLootLedger.grant/equip` → `Reducer` → `SkeletonMain.world_battle_setup`
## → `battle_context` 那唯一一次 `BattleSim.resolve` → `advance_after_battle`），口径 `120 − max(final_hp,0)`：
##
## | 场景 | 窗口 | 配对 Δ（步龟软甲 − 玄武重甲） | 95% CI | 判 |
## |---|---|---:|---|---|
## | 废镖局·夺甲贼 | `1..400`     | **+31.69** | [+29.16, +34.22] | 玄武重甲更好 |
## | 废镖局·夺甲贼 | `1001..1400` | **+31.23** | [+28.83, +33.64] | 玄武重甲更好 |
## | 破庙·雷部护法 | `1..400`     | **−64.66** | [−69.47, −59.86] | 步龟软甲更好 |
## | 破庙·雷部护法 | `1001..1400` | **−59.37** | [−64.14, −54.61] | 步龟软甲更好 |
##
## 四个 CI 全部不跨 0 且符号相反。详见 `reports/r1_the_second_knob.md`。
## 两件甲同槽（`armor`）、同一张掉表（`loot.qinghe.escort_scrap`）→ 这是一个**真的二选一**。
##
## 本条钉的是**指向**（同 `test_d12_wiring_targets` / `test_y1_mid_band_wiring_targets` 的分工）；
## 「都接上了、且池子逐位如登记」由 `test_every_mounted_tile_really_fights` 钉。
func test_r1_opposite_direction_wiring_targets() -> void:
	assert_eq(_encounter_of("escort_ironclad"), "encounter.qinghe.escort_ironclad",
		"废镖局·夺甲贼 = 1v2 慢·厚·纯物理消耗战（敌速 7/6 → 这一格按构造与速度无关）；起手 build 零装备实测期望失血 68.37 / 65.32、力竭 23.50% / 21.25%，穿玄武重甲降到 25.28 / 23.32")
	assert_eq(_encounter_of("temple_thunder_guard"), "encounter.qinghe.temple_thunder_guard",
		"破庙·雷部护法 = 全仓第一个对玩家打 thunder 属性的敌人；穿步龟软甲（避雷罡气 +3000）期望失血 14.63 / 19.13，穿玄武重甲（罩门畏雷 −10000 → ×2）反而 79.30 / 78.50 —— 同一件甲在这两格上方向相反")


## **雷部护法必须真的打雷**：上面那条只证「触发器指向那份模板」，它不证那份模板里那个人用的是元素招。
## 一旦有人把 `benlei_dao` 换成 `pudao_kan`（两者都是 blade·近战·单体，读数还挺像），
## 「同一件甲方向相反」这件事的**唯一机制来源**就没了，而上面那条测试**照样全绿**。
## 故这里直接查 kit 里那一招的 `element`：**它是 R-1 两格能相反的全部理由。**
func test_the_thunder_guard_actually_deals_thunder() -> void:
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_true(loadouts.has("npc.qinghe.temple_thunder_guard"), "雷部护法的 kit 应存在")
	var kit: LoadoutDef = loadouts["npc.qinghe.temple_thunder_guard"]
	var elements: Array = []
	for slot in kit.slots:
		var sk: SkillDef = (libs["skills"] as Dictionary)[String((slot as Dictionary)["skill_id"])]
		elements.append(sk.element)
	assert_eq(elements, ["thunder"],
		"**雷部护法的 kit 必须整槽都是 thunder。** 这一格与废镖局那一格「对同一件甲给出相反答案」的"
		+ "全部机制来源，就是 `DamagePipeline.GROUP_RESIST` 这个乘区：`item.armor.bugui_ruanjia` 的"
		+ "`status.thunder_ward`（resists.thunder +3000 → ×0.7）与 `item.armor.xuanwu_zhongjia` 的"
		+ "`status.qinghe.jingang_bufang`（resists.thunder −10000 → 被 RESIST_FACTOR_MAX_BP 夹到 ×2）。"
		+ "把这一招换成任何 `neutral` 招（`pudao_kan` 读数还挺像），两件甲的排序立刻同向，"
		+ "而 `test_r1_opposite_direction_wiring_targets` 照样全绿。\n实测 element = %s" % [elements])


# ---------- P-1：地图从 5 格变 7 格，而新的两格对同一件甲方向相反 ----------

## R-1 把「同一件甲这格该穿、那格该脱」做在了**既有**的两格上（往它们的池子各加一条）。
## **P-1 要的是另一件事：让「去哪」这个决定长在地图上** —— 新增两格，各挂一条只属于它自己的遭遇，
## 而这两格对同槽、同掉表（`loot.qinghe.escort_scrap`）、**同权重 4** 的两件 rare 甲给出相反的答案。
##
## ## 两格的机制来源（连续量，不是标签匹配 —— 没有任何一件装备写着「抗内伤」或「抗人多」）
##   · **乱葬岗·盗尸贼**（`tile.qinghe.mass_grave [6,7]`，废弃镖局正南）：1v2，敌 hp120/atk6/def5、
##     kit 复用 `npc.qinghe.bailian_crossbow`（`liuye_feidao` qi 0 · cd 0 → **每回合都出手、永不回落普攻**）。
##     **下数多、每下轻** → `flat_reduction` 按**下数**线性计价 → 玄武重甲（flat 10）赢。
##     （`--sim` 500 场 ×2 窗口：中位 **12** 回合、场均玩家受击 **13.92 / 14.21** 次
##     vs 石佛崖 中位 **11** 回合、场均 **8.02 / 7.90** 次 —— 两格打得一样久，挨的**下数**差 1.75 倍。）
##   · **石佛崖·断臂罗汉**（`tile.qinghe.stone_buddha_cliff [7,4]`，破庙正北）：1v1，敌 hp130/atk50/**def52**，
##     kit = `npc.qinghe.stone_arhat`（寒潭掌 + 吸魂掌，**两槽都是 `damage_type: internal`**）。
##     内伤把 `eff_defense` 折半（`BattleSim.INTERNAL_DEFENSE_DIV = 2`）→ 两件甲的 `defense` 差
##     （14 vs 9）只剩 2.5 raw，唯一还站着的减伤是玄武的 flat 10 —— 而**下数少**，flat 没什么可计的；
##     反弹（`reflect_bp 5000`，基数 `hp_loss`）按**总额**计价，于是反震战袍赢。
##
## ## 速度这一维在两格里**按构造无关**（同 R-1 废镖局那格的做法，为的是让读数只由减伤/反弹解释）
## 玩家基速 14，全仓最重的甲 `speed −4` → 10，再被石佛崖的 `status.chill`（寒潭掌 35%，`speed −2`）
## 压到 **8**；而两格的敌方最快 raw speed 分别是 **8 与 6**（乱葬岗的 kit 一条 speed 修正都没有，
## 故那一格玩家最慢也是 10 > 8）。
## → 五件甲里没有任何一件能在这两格跨过速度边界。`INITIATIVE_FLIP_LEDGER` 因此**一条没变**
## （见 `test_encounter_setup.test_initiative_flip_ledger_matches_content`）。
##
## ## 实测（同 R-1 的口径：走运行时全路径、每格 n=400 × 两个互不重叠窗口 `1..400`/`1001..1400`、配对）
##
## | 场景 | 窗口 | 配对 Δ（反震战袍 − 玄武重甲） | 95% CI | 判 |
## |---|---|---:|---|---|
## | 乱葬岗·盗尸贼 | `1..400`     | **+33.51** | [+31.53, +35.50] | 玄武重甲更好 |
## | 乱葬岗·盗尸贼 | `1001..1400` | **+36.36** | [+34.42, +38.30] | 玄武重甲更好 |
## | 石佛崖·断臂罗汉 | `1..400`     | **−11.93** | [−14.07, −9.78] | 反震战袍更好 |
## | 石佛崖·断臂罗汉 | `1001..1400` | **−10.20** | [−12.28, −8.12] | 反震战袍更好 |
##
## 四个 CI 全部不跨 0 且符号相反。详见 `reports/p1_the_second_fork.md`。
func test_p1_opposite_direction_wiring_targets() -> void:
	assert_eq(_encounter_of("grave_robbers"), "encounter.qinghe.grave_robbers",
		"乱葬岗·盗尸贼 = 1v2 弱敌·高频（敌速 8/7 → 这一格按构造与速度无关；1v2 ∉ MATRIX_MATCHUPS → off-matrix，同 bamboo_ambush/escort_* 先例，不占矩阵格也不当 #4/#6 的对照）；起手 build 零装备实测期望失血 75.10 / 80.76、力竭 18.75% / 22.50%，穿玄武重甲降到 4.46 / 6.07，穿反震战袍 37.97 / 42.42")
	assert_eq(_encounter_of("stone_arhat"), "encounter.qinghe.stone_arhat",
		"石佛崖·断臂罗汉 = 1v1 内伤重击；起手 build 零装备实测期望失血 86.29 / 85.00、力竭 37.50% / 36.00%，穿反震战袍降到 53.40 / 52.79（力竭 0.50% / 1.50%），穿玄武重甲反而 65.32 / 62.99（力竭 17.75% / 11.50%）—— 同一件甲在这两格上方向相反")


## **断臂罗汉必须真的打内伤**：上面那条只证「触发器指向那份模板」，它不证那份模板里那个人打的是内伤。
## 一旦有人把 `hantan_zhang`/`xihun_zhang` 换成 `pudao_kan`（同为近战单体、power 也在同一档），
## 「两格方向相反」这件事的**唯一机制来源**就没了：内伤是靠 `INTERNAL_DEFENSE_DIV = 2` 把玄武重甲的
## `defense +14` 折成 +7、把反震战袍的 `+9` 折成 +4.5，从而让两件甲的减伤差**塌缩到只剩 flat 10**，
## 而 flat 是按**下数**计价的 —— 这一格下数少，于是它输给按**总额**计价的反弹。
## 换成 physical 之后两件甲的差会重新拉开，排序立刻同向，而上面那条测试**照样全绿**。
## 同 `test_the_thunder_guard_actually_deals_thunder` 的分工。
func test_the_stone_arhat_actually_deals_internal_damage() -> void:
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_true(loadouts.has("npc.qinghe.stone_arhat"), "断臂罗汉的 kit 应存在")
	var kit: LoadoutDef = loadouts["npc.qinghe.stone_arhat"]
	var types: Array = []
	for slot in kit.slots:
		var sk: SkillDef = (libs["skills"] as Dictionary)[String((slot as Dictionary)["skill_id"])]
		types.append(sk.damage_type)
	assert_eq(types, ["internal", "internal"],
		"**断臂罗汉的 kit 必须整槽都是 internal。** P-1 之前全仓 44 份 fixture 的敌方 kit 里没有任何一招是 "
		+ "`internal`（combat_lab STATUS 第二条 🔴），于是 `BattleSim.INTERNAL_DEFENSE_DIV = 2` 这条"
		+ "「内伤半无视防御」的机制在**玩家护甲方向**一次都没被行使过。这一格是它的第一个活样本，"
		+ "而它同时是这一格与乱葬岗方向相反的全部机制来源。\n实测 damage_type = %s" % [types])


## **地图形状**：P-1 新增的两格各自只有一个邻居，且那个邻居是声明的那一格；
## 同时**清河镇仍只有一个邻居、竹林道仍恰有三个** —— 后半句是本条真正在守的东西：
## 两个新格都是**叶子**，故 `TravelResolver` 在既有 5 格之间的 BFS 路径与 `days_elapsed` 逐条不变
## （新增一个同时贴着两格的连接点会让「废镖局→破庙」改道，那是行为变化，不是加内容）。
## **变异钉**：把 `mass_grave` 的 `coords` 从 `[6,7]` 挪到 `[6,4]`（竹林道正北）→ 竹林道变四邻，本条红；
## 挪到 `[7,6]` → 它同时贴上破庙，`neighbors` 变 2，本条也红。
func test_p1_new_tiles_are_leaves_and_the_old_forks_are_untouched() -> void:
	var grid := _seed_grid()
	assert_not_null(grid, "全部 seed tile 应能装成网格")
	if grid == null:
		return
	var expect := {
		"tile.qinghe.mass_grave": ["tile.qinghe.abandoned_escort"],
		"tile.qinghe.stone_buddha_cliff": ["tile.qinghe.ruined_temple"],
	}
	for tid in expect:
		var t: WorldTileState = _tile_by_id(grid, String(tid))
		assert_not_null(t, "新格 %s 应在网格里" % tid)
		if t == null:
			continue
		var got: Array = []
		for nb in grid.neighbors(t.coords[0], t.coords[1]):
			got.append((nb as WorldTileState).id)
		got.sort()
		assert_eq(got, expect[tid],
			"新格 %s 必须是**叶子**且只贴着声明的那一格：它一旦同时贴上第二格，"
			% [tid] + "「废镖局↔破庙」这类既有两点之间的 BFS 最短路就会改道（跳数并列时按 "
			+ "`WorldGrid.NEIGHBOR_OFFSETS` 先到先得），那是行为变化不是加内容。实测邻居 = %s" % [got])
	assert_eq(_neighbor_ids(grid, "tile.qinghe.town"), ["tile.qinghe.bamboo_road"],
		"清河镇必须仍只有竹林道一个邻居 —— 出城第一步是全世界唯一一场必经的仗，给它加第二个出口 = 改掉那条前提")
	assert_eq(_neighbor_ids(grid, "tile.qinghe.bamboo_road").size(), 3,
		"竹林道必须仍恰有三个邻居（清河镇 / 破庙 / 废弃镖局）—— 它是第一个岔路口，路口宽度是既有读数的基底")
	assert_eq(_neighbor_ids(grid, "tile.qinghe.blackwind_foothill"), [GATE_APPROACH],
		"黑风寨山脚必须仍是死路支线（唯一邻居破庙）—— D-14 那道 build 门的前提是「玩家可以选择不去」")
	assert_eq(_neighbor_ids(grid, "tile.qinghe.ruined_temple"),
		["tile.qinghe.bamboo_road", "tile.qinghe.blackwind_foothill", "tile.qinghe.stone_buddha_cliff"],
		"破庙由 2 邻居变 3 邻居（竹林道 常有 3000 / 黑风寨山脚 猖獗 10000 / 石佛崖 稀少 2000）—— "
		+ "**这是全图第一个「粗略情报三档同时可见」的路口**（`SkeletonGameState.bandit_band` 的三档在同一屏上各出现一次），"
		+ "也是 P-1 让「去哪」在地图上有分量的那一半")


func _tile_by_id(grid: WorldGrid, tid: String) -> WorldTileState:
	for t in grid.all_tiles():
		if (t as WorldTileState).id == tid:
			return t
	return null


func _neighbor_ids(grid: WorldGrid, tid: String) -> Array:
	var t: WorldTileState = _tile_by_id(grid, tid)
	if t == null:
		return []
	var out: Array = []
	for nb in grid.neighbors(t.coords[0], t.coords[1]):
		out.append((nb as WorldTileState).id)
	out.sort()
	return out


# ---------- D-14：那道 build 门不能被运气绕过 ----------

## 黑风寨山脚 = 全世界唯一一处「build 选择本身是通行证」的地方（D-12）。**但 D-12 之后它不是门，
## 是俄罗斯轮盘**（外部对抗评审 2026-07-26，`reports/codex_review_d_group.md` §③④）：
## `bandit_activity` 只有 8000，于是**每 5 次进入就有 1 次根本不打**，玩家可以用起手 build 直接
## 走进去搜刮 `loot.qinghe.blackwind_stash`（全世界最好的那张掉表）。**设计意图「换 build」被一个
## 20% 的旁路绕过了。** D-14 把它抬到满万分比 = 一次都绕不过去。
##
## 本组用的是 **`TravelResolver` 的真实行为**，不是「读一个字段等于某个数」——后者会被
## 「作者把期望值也一起改掉」满足，而这一条要守的性质是**行为**：**带错 build 的玩家，
## 不存在任何一条世界种子让他不打这一仗就摸到那张掉表。**
const GATE_TILE := "tile.qinghe.blackwind_foothill"
const GATE_APPROACH := "tile.qinghe.ruined_temple"      # 黑风寨山脚在网格上唯一的邻居
const CONTROL_TILE := "tile.qinghe.bamboo_road"         # 对照格：3000bp，必须**有时不打**
const CONTROL_APPROACH := "tile.qinghe.town"
## 独立 world 种子条数。3000bp 的对照格上「200 条全不触发」的概率是 0.7^200 ≈ 1e-31，
## 故 `0 < control < 200` 这条对照不是碰运气来的。
const GATE_TRIALS := 200


## **一步进入 `to_id` 时，200 条独立 world 种子里有几条真的在 `to_id` 触发了遭遇。**
## 走单步（相邻两格）故路上只有 `to_id` 一格掷骰，读数不掺别格的事件。
func _entry_fire_count(grid: WorldGrid, from_id: String, to_id: String) -> int:
	var fired := 0
	for i in GATE_TRIALS:
		var res: Variant = TravelResolver.travel(grid, from_id, to_id, RngService.new(i + 1))
		assert_not_null(res, "出行 %s → %s 应可解算" % [from_id, to_id])
		if res == null:
			continue
		for ev in (res as Dictionary)["events"]:
			if String((ev as Dictionary)["tile_id"]) == to_id:
				fired += 1
	return fired


## 用 `data/tiles/` 全量真实 seed 内容装一张网格（不经 skeleton——本文件是 world_tile_lab 的测试）。
func _seed_grid() -> WorldGrid:
	var tiles: Array[WorldTileState] = []
	var da := DirAccess.open(TILES_DIR)
	assert_not_null(da, "tile 目录应存在")
	if da == null:
		return null
	for f in da.get_files():
		if not f.ends_with(".json"):
			continue
		var t := WorldTileState.from_json_string(FileAccess.get_file_as_string(TILES_DIR + f))
		assert_not_null(t, "seed tile %s 应能加载" % f)
		if t != null:
			tiles.append(t)
	return WorldGrid.from_tiles(tiles)


## **本文件最强的那条行为钉**（D-14）：走进黑风寨山脚 **200/200 都打起来**，
## 而同一套读数在对照格上 **既不是 0 也不是 200**。
##
## 两条断言缺一不可：
##   · 只钉「门 200/200」→ 会被「`travel` 根本不产事件」以外的另一个失败值满足吗？不会，但
##     会被「本 harness 把每一格都数成触发」满足 —— 对照格那条正是来堵这个的（同
##     `test_a_tile_with_no_encounter_table_never_ambushes_anyone` 的成对写法）。
##   · 只钉「对照格 0<x<200」→ 与这道门无关。
##
## **变异钉**：把 `blackwind_foothill.json` 的 `bandit_activity` 改回 8000 → 本条第一句立刻红，
## 红字是具体计数（`160 != 200`），它说的不是「数字变了」，而是
## **「200 次里有 40 次可以不打这一仗就走进全世界最好的掉表」= 这道门可以被运气绕过**。
func test_the_blackwind_build_gate_cannot_be_walked_past_by_luck() -> void:
	var grid := _seed_grid()
	assert_not_null(grid, "全部 seed tile 应能装成网格")
	if grid == null:
		return
	var gate_fires := _entry_fire_count(grid, GATE_APPROACH, GATE_TILE)
	var control_fires := _entry_fire_count(grid, CONTROL_APPROACH, CONTROL_TILE)
	assert_eq(gate_fires, GATE_TRIALS,
		("黑风寨山脚必须 %d/%d 次进入都打起来：它是全世界唯一的 build 门（起手 build 实测胜率 0.2%% / 控制流 build 76.2%%），" +
		"少一次就是「不换 build 也能靠运气摸到 loot.qinghe.blackwind_stash」——那是掷骰不是门") % [GATE_TRIALS, GATE_TRIALS])
	assert_gt(control_fires, 0,
		"对照格竹林道（3000bp）必须至少触发过一次，否则「黑风寨 200/200」会被「travel 压根不产事件」满足")
	assert_lt(control_fires, GATE_TRIALS,
		"对照格竹林道必须**有时不打**（3000bp ≈ 30%），否则「黑风寨 200/200」会被「本 harness 把每次进入都数成触发」满足")


## **满万分比只准有这一格。** 反向守卫：把「怎么修这条测试」的最省事的错误答案堵死 ——
## 有人若把竹林道也抬到 10000 让上一条更"稳"，出清河镇的**唯一一条路**就变成必打的墙，
## 而那一步是每一局的第 1 步（清河镇只有竹林道一个邻居）。门要立在死路支线上，不是立在必经之路上。
func test_only_the_dead_end_gate_is_a_certainty() -> void:
	var da := DirAccess.open(TILES_DIR)
	assert_not_null(da, "tile 目录应存在")
	var certain: Array = []
	for f in da.get_files():
		if not f.ends_with(".json"):
			continue
		var tile := WorldTileState.from_json_string(FileAccess.get_file_as_string(TILES_DIR + f))
		assert_not_null(tile, "seed tile %s 应能加载" % f)
		if tile == null:
			continue
		if tile.encounter_tables.is_empty():
			continue      # 无挂表 = 恒不掷骰，`bandit_activity` 是死字段（清河镇 200bp 却零遭遇）
		if tile.bandit_activity >= WorldTileState.BASIS_POINTS_MAX:
			certain.append(tile.id)
	certain.sort()
	assert_eq(certain, [GATE_TILE],
		"清河县只准黑风寨山脚一格是「必打」：它是死路支线（唯一邻居破庙），玩家可以选择不去；" +
		"把必经之路（竹林道）抬到满万分比 = 出城第一步就是墙，那不是门是天花板")


static func _basename_of(content_id: String) -> String:
	var n: int = content_id.get_slice_count(".")
	return content_id.get_slice(".", n - 1) if n > 0 else content_id


## 未装配（`encounter_id == null`）归一化成 `""`，而不是让 `String(null)` 抛引擎错误——变异钉要的是
## 「断言红」这个干净信号，不是一条噪音级 engine error。`""` 与四个期望模板 ID 都不相等，故失败值仍不可能
## 满足任何断言。
static func _wired_id(t: WorldEncounterTrigger) -> String:
	if t == null or t.encounter_id == null:
		return ""
	return String(t.encounter_id)


func _encounter_of(basename: String) -> String:
	return _wired_id(WorldEncounterTrigger.from_json_string(
		FileAccess.get_file_as_string(TRIGGERS_DIR + basename + ".json")))


## S3：破庙常驻强敌的触发器指向既有的金刚尊者遭遇模板（零新战斗内容，只加一层世界侧间接）。
func test_jingang_trial_wired_to_boss_encounter() -> void:
	var t := WorldEncounterTrigger.from_json_string(
		FileAccess.get_file_as_string(TRIGGERS_DIR + "jingang_trial.json"))
	assert_not_null(t)
	assert_eq(t.id, "enc.qinghe.jingang_trial")
	assert_eq(String(t.encounter_id), "encounter.qinghe.pareto_boss_control",
		"破庙强敌应指向既有的 boss_jingang 遭遇模板")


func test_bamboo_ambush_wired_to_combat_encounter() -> void:
	var t := WorldEncounterTrigger.from_json_string(
		FileAccess.get_file_as_string(TRIGGERS_DIR + "bamboo_ambush.json"))
	assert_not_null(t)
	assert_eq(String(t.encounter_id), "encounter.qinghe.bamboo_ambush", "竹林道埋伏应指向 combat 遭遇模板")
