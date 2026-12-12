class_name SkeletonScreen
extends Control
## walking skeleton 的一"屏"基类（W0-a）。
##
## **单向依赖**：Main 认识屏（持有、实例化、换）；屏**不认识 Main** —— 只向上发信号请求跳转，
## 自己不换场景、不 get_parent().goto()、不碰 SceneTree。理由：屏一旦反向依赖 Main，① 单测就得
## 造一个 Main 才能测一屏；② main.gd preload 屏场景、屏脚本又引用 SkeletonMain → GDScript 循环依赖。
## 故跳转 id 的**唯一权威放在本基类**（Main 与各屏都只读这里），不放 Main。
##
## 屏幕 id 是 **skeleton 局部的 UI 词汇**，不是内容 ID —— 不进 docs/ids_and_tags.md，也不走
## `category.namespace.name` 文法。先例：combat_lab 的 BattleReport 事件 type 同样是"战斗内瞬态词汇，
## 不进 ids_and_tags"。它是代码里的闭集枚举，由 SCREEN_IDS 单一权威 + test_skeleton_main 的 drift 门锁死。

## 屏 →(signal)→ Main 的完整词汇（screen→Main 单向）。Main 连全部四个、每个屏只发它用得上的
## （如 battle 只发 navigate、menu 发其余三个）——base 声明全集 = 文档化「一个屏能向 Main 提哪些请求」。
## 跳转请求：screen_id 须 ∈ SCREEN_IDS，否则 Main 那侧 fail-loud。
signal navigate_requested(screen_id: String)
## 退屏请求：只表达"想退出"，真正 quit 归 Main（屏不碰 SceneTree）。
signal quit_requested()
## 开新游戏 / 读档继续（W0-c）：屏只发意图，**建/载 GameState 与存盘全归 Main**（屏不认识 SaveManager，
## 也不持有 state）——同「屏不换场景、只请求跳转」的单向纪律。
signal new_game_requested()
signal continue_requested()
## Resume only an already committed and host-approved realtime sparring save.
## Main rechecks the latest slot; this signal carries no save or battle data.
signal resume_rt_requested()
## 进入世界屏（WT7a）：菜单发，Main 收到后备好/续上 GameState 再 goto 世界屏（同 new_game/continue
## 「屏不建不载 state」的纪律）。
signal world_requested()
## 世界屏请求移动到某 tile（WT7a）：**屏只发意图，不自己算**——出行结算/天数推进/落位/可见度提升
## 全归 Main 经 `SkeletonGameState.move_to`（同「进入即定」精神：Main 算完新 state 后重新 goto 世界屏
## 把结果摆出来，世界屏自己不碰 TravelResolver/WorldTick/Reducer）。
signal move_requested(tile_id: String)
## JourneyScreen requests one disclosed caravan activity. The screen carries only the closed
## activity id, destination, and projection binding; Main rebuilds the live TravelOffer and
## activity projection before the existing movement transaction may commit.
signal caravan_activity_requested(activity_id: String, tile_id: String, projection_binding: String)
## 世界屏请求作恶（玩家犯案入口）：屏只发要犯哪种罪的意图，**犯案结算全归 Main**（经 `ClCrimeLedger.commit
## → Reducer.apply` 抬 wanted/law_heat，硬约束 #1）——同 move_requested「屏发意图、Main 算完新 state 后重新
## goto 世界屏」的单向纪律。crime_id 须 ∈ Main 持有的 crime_defs（否则 commit 那侧 fail-loud）。
signal crime_requested(crime_id: String)
## 世界屏请求就地搜刮（L9a：loot 接到玩家面前的入口）：屏只发意图，**掷骰/结算/存盘全归 Main**——
## `LtLootSystem.roll`（loot 命名流，硬约束 #2）→ `LtLootLedger.grant` → `Reducer.apply`（硬约束 #1）
## → `_persist`。无参：搜刮的对象恒为「玩家当前所在 tile」，由 Main 从 GameState 读，不由屏指定
## （区别于 move_requested 要带目标 tile）——屏连「搜哪」都不决定，纯粹一个意图信号。
signal scavenge_requested()
## 世界屏请求装备/卸下（L9b：让搜到的东西真能改变战斗的那两个意图）。屏只发意图，**结算全归 Main**——
## `LtLootLedger.equip/unequip` 产 WorldDelta → `Reducer.apply`（硬约束 #1）→ `_persist`。
## `equip_requested(item_id)` **不带槽位**：一件物品装哪个槽由它自己的 `LtItemDef.equip_slot` 决定
## （闭集，`LtLootLedger.equip` 还会再校验一次「item.equip_slot == 目标 slot」），屏不该复述这条内容规则；
## `unequip_requested(slot)` 反过来只带槽位（腾空一个槽不需要知道里面是什么）。
signal equip_requested(item_id: String)
signal unequip_requested(slot: String)
## 世界屏请求改练另一套 build（S3：charter「换一套 build」的意图信号）。屏只发意图，**结算全归 Main**——
## `SkeletonGameState.set_loadout` 经 `Reducer.apply`（硬约束 #1）写 `player.loadout_id` → `_persist`。
## loadout_id 须 ∈ `SkeletonGameState.BUILD_CHOICES`（候选表就是屏的按钮来源；越界那侧 fail-loud）。
signal build_requested(loadout_id: String)
## Local workspace opener only. Main owns session, domain plans and persistence.
signal build_workspace_requested()
## 世界屏请求参悟一本秘籍（G1：把「刷地点」接到「换 build」上的那个意图信号）。屏只发意图，**结算全归
## Main**——`LtLootLedger.learn` 产 `inventory.learned_skills` 的 append delta → `Reducer.apply`（硬约束 #1）
## → `_persist`。带的是 **item id 而非 skill id**（同 `equip_requested`「屏不复述内容规则」的分工：
## 一本秘籍教哪门功法由它自己的 `LtItemDef.learn_skill_id` 决定，屏不该知道）。
signal learn_requested(item_id: String)
## 世界屏请求服用一件消耗品（D-4b：把 D-4a 造好的恢复通道接到玩家面前——在此之前 `LtLootLedger.consume`
## **全仓零调用点**，而 hp 自 D-2 起跨场持久且没有任何恢复通道 = hp 归 0 的存档实际走进死局）。
## 屏只发意图，**结算全归 Main**——`LtLootLedger.consume` 产「owned −1」那条 delta + Main 自己补的
## 「回血」那条 delta，**同一批** `Reducer.apply`（硬约束 #1）→ `_persist`。
## 带的是 **item id 而非治疗量**（同 `learn_requested` 带 item id 而非 skill id、`equip_requested`
## 不带槽位的既定分工：一件消耗品回多少血是它自己的 `LtItemDef.consume_effects`，屏不复述内容规则；
## **回血夹到 `player.hp_max`** 更是屏够不着的持久层规则）。
signal consume_requested(item_id: String)
## 世界屏请求单件买卖（SE2-M4）。屏只发 side+item id；数量恒为一、价格与当前市况由 Main
## 在执行时从最新 state 重算，故旧屏/伪造 UI 不能提交一份过期价格。
signal market_requested(side: String, item_id: String)
## 世界屏请求挑战常驻强敌（S3：charter「打一个 boss」的意图信号）。**无参**：打哪个 boss 由玩家所在
## tile 决定（`SkeletonGameState.BOSS_TILE`/`BOSS_ENC`），Main 从 GameState 读——同 `scavenge_requested`
## 「连打哪都不由屏决定」的纯意图形态（区别于 move_requested 要带目标 tile）。
signal boss_requested()
## 世界屏请求**勉强起身**（X6：气血归零的最小可逆占位语义——付掉一段**永久**气血上限，换回
## `MIN_ACTION_HP` 点当前气血）。**无参**：折损多少、还能起几次都由 `SkeletonGameState` 的常量与
## 当前 state 决定，屏一个数都不指定——同 `scavenge_requested`/`boss_requested` 的纯意图形态。
## 屏只发意图，**结算全归 Main**：`SkeletonGameState.rally` 产的两条 delta（上限 −COST 与 hp = 最低可行动）
## **同一批** `Reducer.apply`（硬约束 #1）→ `_persist`。
## **它是那颗待替换的占位按钮**：拍板 A/B/C（死亡重开 / 被擒送医 / 强制休养）时换掉的就是这条信号的
## 结算端与按钮文案，世界屏其余部分不动。
signal rally_requested()
## Town screen actions remain skeleton-local intents; Main owns all state changes.
signal rival_requested()
## Atomic encounter-site intents. Main rebuilds the live template and remains the
## sole owner of scavenging, battle assembly, persistence, and routing.
signal encounter_enter_requested()
signal encounter_action_requested(action_id: String)
signal encounter_exit_requested()

const MENU := "menu"
const BATTLE := "battle"
const WORLD := "world"
const JOURNEY := "journey"
const ENCOUNTER := "encounter_tile"
const ESCORT_LEDGER := "escort_ledger"
const MASS_GRAVE_COMPANION := "mass_grave_companion"


## 生命周期钩子（Main→屏 的数据下推，W0-c）：Main 在 instantiate 之后、add_child 之前调用，把该屏需要的
## 上下文（battle 要 seed、menu 要 has_save）交给它。**只存不用**：此刻 @onready 变量尚未就绪（那要等
## _ready/add_child），故各屏 override 时只把 context 记进成员，真正配置 UI 放到 _ready。base 默认 no-op。
func enter(_context: Dictionary) -> void:
	pass

## 屏幕 id 闭集（唯一权威，顺序固定 = 决定 Main.SCREENS 的覆盖门）。新增屏 = 在此登记 + Main 补映射，
## 两处不同步 → test_skeleton_main 的 drift 门红。
const TOWN := "qinghe_town"
const SCREEN_IDS: PackedStringArray = [MENU, BATTLE, WORLD, JOURNEY, TOWN, ENCOUNTER, ESCORT_LEDGER, MASS_GRAVE_COMPANION]
