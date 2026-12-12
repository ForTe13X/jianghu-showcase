extends SceneTree

const INT64_MAX := 9223372036854775807
## `--loopsim` **闭环长期模拟** CLI（skeleton_lab D-16，对标 combat `sim_runner.gd` /
## world_tile `world_sim_runner.gd` / crime_law `crime_sim_runner.gd`）。非 sim core、非测试 ——
## 一次性 headless 编排器，同既有三个 runner 惯例置于 lab 下的 `sim/`，受 check_gd/check_rng/
## check_lab_boundary 三门覆盖，不进 `godot/core/`。
##
## 跑法（headless，`-s` SceneTree 脚本；`--` 后为用户参数，走 OS.get_cmdline_user_args）：
##   godot --headless --path godot -s res://labs/skeleton_lab/sim/loop_sim_runner.gd -- \
##     --loopsim --seed <n> --days <k> --policy <名|all> --out <abs.json>
##   godot --headless --path godot -s res://labs/skeleton_lab/sim/loop_sim_runner.gd -- \
##     --loopsim --seeds <a>..<b>[:step] --days <k> --policy <名|all> --out <abs.json>   # 分布扫描（D-17c）
##   （可选）`--tagged-gear`：**AF2 实验开关，默认关**。开了之后配装候选额外放行「四维一个数都不改、
##   只带词条」的装备（今天真实目录里恰好一件：镇雷符）。**关着时逐位是本开关落地之前的行为** ——
##   判据与代价写在 `equippable_options` 的函数头。
##   （可选）`--swap-gear`：**AJ2 实验开关，默认关**。开了之后槽已占也提名，判据是**净属性和严格更高**
##   （`outscores_worn`）。它补的是 AF2 自己点出的第二个缺口：这台 harness 只填空槽、从不换装，
##   于是关着的臂低估只带词条的装备、开着 `tagged_gear` 的臂高估它的代价。**两位互不影响、可四种组合。**
##
## ---------------------------------------------------------------------------------------------
## ## `--seed` 的口径（**D-17c 合并，与运行时同一个意思**）
##
## `--seed N` = **本局的 run seed**：它同时是**世界流的根**与**首战的种子**，因为 D-17a 起
## `SkeletonGameState.new_game(run_seed)` 把它播进 `next_seed`（战斗线）**并**落成一等字段
## `run_seed`（`SkeletonMain._get_world_rng()` 据它开世界 `RngService`）。本 harness 于是
## `new_game(run_seed)` + `world_rng_for(state)`，两条线共用同一个根 —— **与运行时按「新游戏」时
## `_fresh_run_seed()` 注入一个时钟值所发生的事逐行相同**，只是这里由 `--seed` 显式给。
##
## **D-16 时不是这样**：那时 `run_policy` 走无参 `new_game()`（`next_seed` 恒 `BASE_SEED`）、
## `RngService.new(--seed)`，故 `--seed` **只换世界线、换不了第一场战斗** —— D-16 报告里那句
## 「`--seed` 改不了第一场战斗的种子」说的正是这条 harness 路径。**那条口径已删除，别再写回来**：
## 它产出的是一份「世界 N + 首战 1」的嵌合体，**运行时产不出来**（运行时两者恒同源），
## 而「工具摆出一份真实游戏里不存在的状态」正是 D3 病灶的形状。
##
## ---------------------------------------------------------------------------------------------
## ## 它为什么存在（外部对抗评审 2026-07-26 给出的新纪律）
##
## 评审打穿了 D 组六棒共同依赖的经济论证，并指出这不是「某处写错了」，而是方法论的系统性盲区：
##
## > **变异钉只证明「作者选中的这一个局部关系被改坏时，这一条测试会发现」。**
## > 它系统性看不见：吸收态 · 长期策略与均衡 · 正确接线是否具有玩家价值 · 边界状态。
## > 仓库实例：D-12 的精确串断言非常扎实，任一 `encounter_id→null` 都会红 ——
## > **但它即使全绿，也完全不知道气血归零时这些遭遇的边际成本为零。**
##
## 以及：**「断言不能被失败值满足」修的是观测可信度，不是观测命题是否值得证明；
## 精确真值同样可以精确地回答错问题。** 由此得到的纪律，就是本文件要落地的东西：
##
## > **每个经济/生存论证必须有一个跨多日、允许玩家选择策略、包含边界状态的闭环模拟；
## > 验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」。**
##
## ---------------------------------------------------------------------------------------------
## ## ⚠️ 铁则：**本文件不重新实现游戏循环**
##
## 一个重新实现了循环的模拟是**第二个真相源**，它一定会漂，而且漂了之后它给出的结论看起来完全正常
## （本仓库已因「工具自己拼一份给产品代码看的输入」翻过两次车：D3 的截图工具分叉 · D-5 的手搓 hp）。
## 故本 runner 只**驱动**真实入口，一条规则也不自己算：
##
## | 这一步 | 调的真实入口 |
## |---|---|
## | 能不能行动（力竭闸，D-13） | `SkeletonGameState.can_act` |
## | 出行 + 推进天数 + 世界 tick + 追捕掷骰 | `SkeletonGameState.move_to`（内部 TravelResolver/WorldTick/ClLawSim/Reducer） |
## | 能不能搜刮（每 tile 每天一次冷却） | `SkeletonGameState.can_scavenge` · `tile_loot_table_id` |
## | 搜刮掷骰 + 落账 | `SkeletonGameState.scavenge`（内部 LtLootSystem.roll + LtLootLedger.grant + Reducer） |
## | 装配一场世界战斗 | `SkeletonMain.world_battle_setup`（追捕 flee kit + 装备投影 + 世界叙事名） |
## | 跑一场战斗 | `SkeletonMain.battle_context`（**全 lab 唯一的 `BattleSim.resolve` 调用点**，本文件不另调） |
## | 追捕战后回写 | `SkeletonMain.is_pursuit_enc` + `ClLawSim.resolve_pursuit` + `Reducer.apply` |
## | 战果落盘（hp/战绩/+1/+1） | `SkeletonGameState.advance_after_battle` |
## | 服药（消耗 + 回血同一批） | `SkeletonMain.consume_deltas` + `Reducer.apply` |
## | 参悟秘籍 | `LtLootLedger.learn` + `Reducer.apply` |
## | 改练 build（含解锁门限） | `SkeletonGameState.set_loadout` · `is_build_unlocked` · `unlocked_builds` |
## | 能不能打 boss | `SkeletonGameState.can_fight_boss` |
## | 世界地形/邻接/掉表/遭遇率 | `SkeletonGameState.assemble_world_grid` → `WorldGrid`/`WorldTileState`（真 `data/tiles/`） |
##
## 这些入口**全是 static、纯数据、不碰场景树**，故本 runner **不实例化 `SkeletonMain`，也不该实例化**。
## **零磁盘副作用**：不调 `SaveManager`（唯一写盘的是 `--out` 的 json + 兄弟 md）。
##
## **诚实记账 —— 唯一被复制的东西**：`SkeletonMain._enter_world_battle` / `_on_move_requested` 是
## `Node` 上的 `func`（要 `goto` 屏 + `_persist`），静态调不到，故本文件的 `_fight` 复述了它的**顺序**
## （力竭闸 → world_battle_setup → battle_context → 追捕回写 → advance_after_battle），每一步仍是真实入口。
## `shot_runner.after_battle` 已经复述过同一段 —— **现在是第三份**。正确的收口是把这段提成
## `SkeletonMain` 上的一个 static（`fight_world_encounter(state, enc_id, item_defs)`），本棒不动 `main.gd`
## （D-15 正在改它），已记 STATUS「下次建议」。
##
## ---------------------------------------------------------------------------------------------
## ## 策略（policy）—— 「长期净收益」只有在给定策略下才有定义
##
## | policy | 行为 |
## |---|---|
## | `greedy_near` | 最近两格往返搜刮；**有药且不满血就吃**（挑最不浪费的那瓶） |
## | `hoard` | 同上但**从不吃药**（囤积） |
## | `exploit_zero` | **刻意把血打空**（先去遭遇率最高那两格对刷）**再回最近两格永远刷下去**，全程不吃药 |
## | `boss_rush` | 在 boss 格那条环上刷秘籍 → 参悟 → 改练克制 build → 站上 boss 格挑战 |
## | `boss_opportunist` | **CC1 的拆分棒**：与 `boss_rush` **逐行相同，只把挑战条件里的两个前置删掉** —— 该打就打、路上顺手参悟、参悟到了就换，**不等改练完成才按挑战键** |
## | `boss_naive` | **BB2 的对照**：与 `boss_rush` **逐行相同，只删掉参悟与改练那两行** —— 走同一条 boss 环、同一条半血回血规则、同一条顺手搜刮，**穿起手那套通用武学直接站上 boss 格挑战** |
##
## **三条 boss 策略是一张 2×2 表里的三格**（第四格「不换却要等换完」自相矛盾）：`boss_rush` = 换 build ✔ + 不换就不打 ✔ · `boss_opportunist` = ✔ + ✘ · `boss_naive` = ✘ + ✘。于是 `opportunist − naive` = 换 build 这个动作本身的贡献、`rush − opportunist` = 「不换就不打」那条自律的代价，两者相加恒等于 BB2 报的 `rush − naive`。
## | `observable_greedy` | **X2**：0 步前瞻的规则贪心，**只吃世界屏真的渲染出来的字段**（见 X2 ① 那一段） |
## | `oracle_rollout` | **X2**：1 层枚举 + 用 `observable_greedy` 做 12 天定策略 rollout（见 X2 ② 那一段） |
##
## **`exploit_zero` 是本 harness 的验收核心**：它就是评审算出来的那个最优解（保持 HP=0、不服药、
## 来回刷两格，每 3 天净得 4 件物品而气血收支恒为 0）。D-13 已经把它堵上（力竭时消耗世界资源的动作
## 全部挡住），故它现在应当**跑不动** —— 本 harness 必须**如实报出它卡死在哪一天、为什么**，
## 而不是静默地把它当成 0 收益。
##
## **策略里零随机**（硬约束 #2）：`decide` 是纯函数，只按确定性规则选动作；随机全部发生在被驱动的
## 真实入口内部（`move_to` 的 world/crime 流、`scavenge` 的 loot 流、`BattleSim.resolve` 的 battle 流）。
## 路线也不硬编码：`plan_routes` 从**真实网格**算出「最近两格 / 遭遇率最高两格 / boss 环」。
##
## ---------------------------------------------------------------------------------------------
## ## 吸收态（absorbing state）的定义 —— 本 harness 自己下的，写清楚才能被反驳
##
## 两种，互斥，各自有可机械判定的判据：
##
## - **`deadlock`（死锁吸收态）**：连续 `STALL_LIMIT` 次动作**一位状态都没改变**（`StateHash` 相同）。
##   典型 = D-13 之后的力竭无药档：出行/搜刮/作恶/迎战全被挡，服药无药可服 → 状态永久冻结。
##   报告里给出卡死的**天数、气血、被挡的那个动作**。
## - **`free_production`（免费生产吸收态）**：存在一段**连续 ≥ `FREE_CYCLE_MIN_DAYS` 天**的窗口，
##   窗口内**每个日终采样的 hp 完全相同**（气血收支恒为 0）、**物品总数严格增长**、**期间没有服过药**，
##   **且窗口内至少打过一场仗**。这正是评审描述的那个形状 —— 「损失不再随天数增长，而库存线性增长」。
##   **它不要求 hp==0**：一个健康血线上的免费环同样该被报出来（那也是设计缺陷）。
##   - **⚠ 「至少打过一场仗」这一条是本 harness 自查时补上的**（首版没有它，实测 seed 6/10 把
##     `boss_rush` **满血 120 的一段无遭遇顺风期**判成了免费生产 —— 那不是吸收态，是运气）。
##     判据的实质正是评审那句话：「遭遇率调成 40%、80% 甚至 100% 也治不了，因为 HP 已经没有可扣空间」
##     —— **结构性的免费循环，是打了仗还不掉血；没打仗当然不掉血，那只是没被点名。**
##     窗口够长、物品在长、但一场没打 → 判 `lucky_streak`，照实报出来但**不算**吸收态。
##
## 另有一个**较弱但更常成立**的信号 `net_nonnegative_tail`：后半程 hp 净变化 ≥ 0 且物品净增 > 0
## （允许 hp 振荡，故抓得到「靠吃药维持的可持续环」）。它不是吸收态，但它是**另一条同样要命的形状**：
## 若恢复品的掉落速率长期高于失血速率，「hp 是整局的有限预算」就在**一个层级之上**再次失效。
##
## ---------------------------------------------------------------------------------------------
## ## 确定性
##
## 每条 policy 用同 seed **独立跑两遍**，比对 `final_hash` / 全部统计 / 逐步日志逐位一致，不一致 push_error
## + exit 1（同 `world_sim_runner` 的双跑比对）。**扫描模式下每一格（policy × seed）同样双跑**。
##
## 产 `<out>.json`（全量统计 + 逐步日志）+ 兄弟 `<out>.md`（对比表 + 判读 + 本 harness 看不见什么）。
## 原始 json 放 `reports/raw/`（忽略区），留档 md 拷 `reports/` 提交。
##
## ---------------------------------------------------------------------------------------------
## ## `--seeds a..b[:step]` 分布扫描（D-17c）—— **以及它的有效样本量为什么小于格数**
##
## 扫一段 run seed，每条各跑一局，聚出：存活天数的**取值集合与中位数** · 死锁日直方图 ·
## **首战胜负率** · 吸收态命中数。
##
## ⚠️ **相邻种子不是独立样本，稀疏梯不是洁癖**：战斗种子是 `run_seed + battles_fought` 的**等差数列**
## （`advance_after_battle` 每场 +1），故 run k 打的第 2 场与 run k+1 打的第 1 场**用同一个战斗种子**
## —— 两条相邻的世界线逐项错位重叠。用 `1..200:7` 这种稀疏梯（step ≥ 战斗数量级）才谈得上「N 个样本」，
## `1..29:1` 的 29 条实际重叠严重。这是 D-17 设计评议记的代价 #4（真正的写法是从
## `RngService.stream("battle")` 抽，不在本棒范围），本 harness 只负责**把它写在报告顶部**而不是假装没有。
##
## ⚠️ **扫出来的分布不等于这个分布说明了什么**：`distinct_days` 那道判据是**接线门**（run seed 有没有
## 真的同时喂到两条线），**不是疗效门**（死锁修没修好）。两者在报告里必须分开写。
##
## ---------------------------------------------------------------------------------------------
## ## X2（2026-07-29）：**把 72.41% 拆开** —— 死锁率是个把两件事混在一起的边际率
##
## 第四轮外部评审（`reports/codex_review_d_group.md` §④）的裁定：
##
## > **72.41% 既不是纯 seed 难度，也不是纯策略失败；它把两者混在一个边际率里。**
## > 下一件真正该量的不是更多小数位，而是**同一个 seed 上**这三者的生存差：
## > 玩家看得见的信息下能否避免 · 事后诸葛亮能否避免 · 当前脚本。
##
## 落地 = 两条新 policy（`observable_greedy` / `oracle_rollout`）+ 死局清扫（`dead_end_sweep`）
## + 三分类（`classify_death` / `triage`）。**`--policy all` 三条齐跑才产分类**，见 `triage`。
##
## ⚠️ **两条新 policy 的名字刻意不含 `best`**：它们是一条 0 步前瞻的规则贪心和一条
## 「1 层枚举 + 定策略 rollout」，**都不是最优策略**。把它们当上界用会低估「脚本不好」那一类。

# ---------- 常量 ----------

const DEFAULT_SEED: int = 1
const DEFAULT_DAYS: int = 60
const POLICY_ALL: String = "all"

## **X2 的两条新 policy —— 名字刻意不叫 `best`**（外部评审要的是「同一 seed 上三者的生存差」，
## 而我实现的不是最优策略搜索；把 N 步前瞻叫成 best 会让下一个人拿它当上界用）：
##
## | 名字 | 它到底是什么 | 它**不是**什么 |
## |---|---|---|
## | `observable_greedy` | **0 步前瞻**的规则贪心，信息面 = 世界屏**真的渲染出来**的那些字段 | 不是「玩家可见信息下的最优」 |
## | `oracle_rollout` | **1 层枚举 + 定策略 rollout**：把此刻每个能按的动作用**真实入口**各按一遍，再从各自的结果起用 `observable_greedy` 往下真跑 `ORACLE_ROLLOUT_DAYS` 天，比谁活得好 | 不是全树搜索，不是最优；rollout 那一段仍是那条固定策略在走 |
const POLICY_OBSERVABLE: String = "observable_greedy"
const POLICY_ORACLE: String = "oracle_rollout"

## **Y3 追加的第七条 —— 与 `oracle_rollout` 只差打分里的一位：给「永久气血上限」定价。**
##
## **它存在的唯一理由是回答一个问题，不是为了多一条策略**：Y2 交回「`oracle_rollout` 20/29 条世界线
## 落进 hp=1 的免费生产吸收态」，并附了一句推论 ——「`oracle_score` 七位里没有任何一位是气血上限，
## 那条策略连自己付了什么都不知道，**所以这是更强的证据**」。**那句推论是错的**：一条不给某项成本
## 定价的策略**必然**过度花费那项成本，故 20/29 只证明「那条循环机械可达且好走」，
## **一个字都不证明「它占优」** —— 而现行判据里的「支配正常恢复与补给」正是「占优」这个词。
##
## **为什么是新增一条而不是改掉 `oracle_rollout`**（STATUS 0-Y2 第 1 条建议的是后者，本棒刻意换了形状）：
##   · 改掉它 = X2/D-17c/Y2 三份留档里所有 `oracle_rollout` 的读数**当场失去可复现的对照物**，
##     而那正是 0-X4 记下的纪律（「任何策略改动都会让『追平之后变没变』这个问题变得不可回答」）；
##   · 新增一条 = **同一次扫描、同一段 run seed、同一份 JSON 里两行并排**，
##     两条之间**只差一位打分**（`price_cap`，见 `oracle_score`）→ 这是受控对照，不是两次跑的比较。
##
## **它仍然不是最优策略**（同 `oracle_rollout` 的免责声明逐字适用）：1 层枚举 + 定策略 rollout，
## rollout 那一段走的仍是 `observable_greedy`。**名字里也刻意不含 `best`。**
const POLICY_ORACLE_THRIFTY: String = "oracle_thrifty"

## **BB2（2026-08-01）追加的第八条 —— 与 `boss_rush` 只差两行：它不参悟、不改练。**
##
## **它存在的唯一理由是回答 charter 那句话是不是真的**（「为了打一个 boss，愿意去刷一个地点、
## **换一套 build**」）。S3 当年正是栽在这条对照的缺席上：四套 build 第 0 天全免费 →
## 元素一击对 boss 98.5% → 「不刷也一样赢」，G1 才把三套 build 各吊在一本秘籍后面。
## **但 G1 之后从来没有人量过「不换 build 直接打」今天赢不赢得了** —— `BUILD_UNLOCK_SKILL`
## 挡住的是「选不选得了那套 build」，它一个字都没挡住「穿起手那套去按挑战按钮」。
##
## **为什么是新增一条而不是给 `boss_rush` 加一个开关**（同 Y3 加 `oracle_thrifty` 时的理由，逐条适用）：
##   · 改 `boss_rush` = D-16/D-17c/X2/Y2/Y3/V-1b 六份留档里所有 `boss_rush` 的读数当场失去对照物；
##   · 新增一条 = **同一次扫描、同一段 run seed、同一份 JSON 里两行并排**，两条之间只差
##     `decide` 里的两行 → 这是**配对**对照（同 seed 同世界线），不是两次跑的比较。
##
## **它不是「更笨的 boss_rush」**：两条策略在「刷不刷得到秘籍」这一环上走的是同一条环、同一批搜刮，
## 差的只是拿到秘籍之后按不按那两颗按钮。故两者的差 = **换 build 这一个动作的价值**，
## 而不是「一条会规划的策略 vs 一条不会的」。
const POLICY_BOSS_NAIVE: String = "boss_naive"

## **CC1（2026-08-01）追加的第九条 —— BB2 自己写下的那条判据的载体。**
##
## **它存在的唯一理由是拆开 BB2 那 −22.4% 里混着的两件事。** BB2 量出「会绕路的 `boss_rush`
## 端到端 50.0%、不绕路的 `boss_naive` 72.4%」，并在自己的「我最该被质疑的几处」第 1 条写下：
##
## > `boss_rush` 不是「会刷的玩家」，是「**刷够了才肯打的玩家**」。那 −22.4% 里混着
## > **换 build 这个动作**，和「**不换就不打**」那条自律。我没有第三条策略拆开它们。
##
## **本条就是那第三条策略**：`boss_naive` + 「解锁了就改练」，**但照旧不等改练完成才按挑战键**。
## 换句话说，三条 boss 策略是一张 2×2 表里的三格（第四格「不换却要等换完」自相矛盾，不存在）：
##
## | | 会参悟/改练 | 不换就不打 |
## |---|---|---|
## | `boss_rush` | ✔ | ✔ |
## | **`boss_opportunist`** | ✔ | **✘** |
## | `boss_naive` | ✘ | ✘ |
##
## 于是两条配对差各自只动一位：
##   · **opportunist − naive** = 「换 build 这个动作」本身的贡献（**BB2 判据要的就是这一条**）；
##   · **rush − opportunist** = 「不换就不打」那条自律的代价。
##   · 两者相加恒等于 BB2 报的 `rush − naive` —— 三条同窗口同种子跑，所以这条加法是可核的。
##
## **为什么是新增一条而不是给 `boss_rush`/`boss_naive` 加开关**（同 BB2 加 `boss_naive`、Y3 加
## `oracle_thrifty` 时的理由，逐条适用）：改任何一条 = BB2 那份留档里的读数当场失去对照物。
## **代价照实记**：boss 那一段于是有了**第三份**结构相同的分支文本。收口形状（未做，记 STATUS）是
## 把三条压成一个带两位布尔的函数（同 `decide_oracle` 的 `price_cap`），
## 判据是「压完之后三条 policy 在两个窗口 58 格上的 `final_hash` 与本棒留档逐位一致」。
## 本棒不做它：那会在同一棒里同时动「被测对象」与「测量」。
##
## **它与 `boss_rush` 的差集只有一处、与 `boss_naive` 的差集只有一处**，两者都写成了会红的门
## （`test_loop_sim` §14），不是靠上面这段话保证。
const POLICY_BOSS_OPPORTUNIST: String = "boss_opportunist"

## **EE1（2026-08-01）追加的第十条 —— 一个会把 build 换回来的玩家。**
##
## **它存在的唯一理由是补上那张表缺的第四位。** CC1 量出 `opportunist − naive = +0.0%`
## （换 build 这个动作本身贡献为零），并在真换了的 30 格上量到**终局死锁 +33.3pp**；
## DD1 §结论⑦ 去读源码，判那 +33.3pp **不是机制造成的**：
##
## > `set_loadout` **不推进天数、不掷 RNG、无冷却、无次数上限**，而世界屏的 build 选择器
## > 自 X1 起就在折叠线**之上**、和 boss 按钮同一屏。**站在破庙 → 换 `oneshot` → 打 → 换回起手，
## > 代价 0 天 0 掷骰。** CC1 量到的「换 build 让死锁 +33.3pp」**是它那条策略从不换回来造成的**。
##
## **本条就是那个「换回来」的载体**：临阵（站上 boss 格、血过半、真要按挑战键的那一刻）换成克制 build，
## 打完**立刻**换回起手那套再上路。其余行为与 `boss_naive` 对齐（该打就打，不因为没换完而不打）。
##
## 于是四条 boss 策略是一张三位布尔表（「不换就不打」与「打完换回来」在 `boss_naive` 上都不适用）：
##
## | | 会参悟/改练 | 不换就不打 | **打完换回来** |
## |---|---|---|---|
## | `boss_rush` | ✔ | ✔ | ✘ |
## | `boss_opportunist` | ✔ | ✘ | ✘ |
## | **`boss_swapper`** | ✔ | ✘ | **✔** |
## | `boss_naive` | ✘ | — | — |
##
## 于是两个新的配对差各自只动一位：
##   · **swapper − naive** = 「一个称职的玩家（临阵换 + 打完换回来）」相对「从不换」的全部贡献
##     —— **charter 那句话今天成不成立，判据就是这一条**；
##   · **swapper − opportunist** = 「**换回来**」这一个动作本身的价值（两条策略的差集只在 `ACT_BUILD` 上）。
##
## **为什么是新增一条而不是给 `boss_opportunist` 加一个开关**（同 BB2 加 `boss_naive`、CC1 加
## `boss_opportunist`、Y3 加 `oracle_thrifty` 时的理由，逐条适用）：改它 = CC1 那份留档里的
## `opportunist` 三栏当场失去可复现的对照物。**代价照实记**：boss 那一段于是有了**第四份**
## 结构相同的分支文本，收口形状仍是 CC1 记下的那一个（把四条压成一个带三位布尔的函数，
## 判据是「压完之后四条 policy 在两个窗口 58 格上的 `final_hash` 与本棒留档逐位一致」），本棒仍不做它。
##
## **它与 `boss_naive`/`boss_opportunist` 的差集各只有一处，两者都写成了会红的门**（`test_loop_sim` §15），
## 不是靠上面这段话保证。**另有一条门钉住本策略的定义性质**：它绝不带着克制 build 走出破庙。
const POLICY_BOSS_SWAPPER: String = "boss_swapper"

## 全部 policy（顺序即报告里的呈现顺序；`--policy all` 按此序跑）。
## **`oracle_thrifty` 紧跟 `oracle_rollout`**：报告里两行相邻才看得出「只差一位打分」那件事。
## **四条 boss 策略连排**：同一条理由，而且它们的顺序就是「自律」那一位从 ✔ 到 ✘、
## 再到「打完换回来」那一位从 ✘ 到 ✔ 的顺序（`boss_rush` → `boss_opportunist` → `boss_swapper`
## → `boss_naive`），报告里四行并排就能读出上面那张三位布尔表。
const ALL_POLICIES: PackedStringArray = [
	"greedy_near", "hoard", "exploit_zero",
	"boss_rush", POLICY_BOSS_OPPORTUNIST, POLICY_BOSS_SWAPPER, POLICY_BOSS_NAIVE,
	POLICY_OBSERVABLE, POLICY_ORACLE, POLICY_ORACLE_THRIFTY,
]

## 动作词汇（本 harness 局部，非 GameState 字段、不进 ids_and_tags——同 combat 事件 type 的先例）。
const ACT_MOVE: String = "move"
const ACT_SCAVENGE: String = "scavenge"
const ACT_CONSUME: String = "consume"
const ACT_EQUIP: String = "equip"
const ACT_LEARN: String = "learn"
const ACT_BUILD: String = "build"
const ACT_BOSS: String = "boss"
## **Y2 追加**：X6 的「勉强起身」（付永久气血上限换 1 点当前气血）。**它没有 target**
## （世界屏那颗 `%Rally` 按钮不带参数，`rally_requested()` 是零参信号）—— 故 target 恒为空串。
const ACT_RALLY: String = "rally"

## 连续多少次「动作没改变一位状态」判死锁吸收态。3 = 够躲开偶发的合法退化（如同日重复搜刮），
## 又不至于让力竭档刷屏 push_error。
const STALL_LIMIT: int = 3
## 免费生产吸收态的最短窗口（天）。9 = 镇↔竹林一圈 3 天 × 3 圈 —— 少于一圈的「hp 没变」是噪声。
const FREE_CYCLE_MIN_DAYS: int = 9
## 步数预算 = days × 本值。防某条策略陷入「不推进天数的动作」死循环把 harness 挂住（例如内容坏掉时）。
const STEPS_PER_DAY_BUDGET: int = 8

## boss 克制 build（`npc.qinghe.chen_yu.oneshot`，S3 实测对 boss 98.5%）。**content ID 串**，
## 非跨 lab 类 import，同 `SkeletonGameState.PLAYER_LOADOUT`/`SkeletonMain.PURSUIT_PLAYER_LOADOUT` 惯例。
## 权威在 `SkeletonGameState.BUILD_CHOICES`（本常量必须是它的成员，`_validate_content` 开跑前查一次）。
const BOSS_BUILD: String = "npc.qinghe.chen_yu.oneshot"

## `exploit_zero` 的两个阶段（纯 harness 词汇）。
const PHASE_BLEED: String = "bleed"
const PHASE_FARM: String = "farm"

## `--seeds` 一次最多扫多少条（防手滑敲个 `1..100000` 把机器跑一晚上）。超出 → 参数错。
const SCAN_MAX_SEEDS: int = 256

## **接线门**的判据（D-17 设计评议钉的那一条）：`--seeds 1..200:7 --days 60 --policy greedy_near`
## 这 29 条 run seed 的「存活天数」**取值集合 size ≥ 本值**。
##
## **它为什么不能被失败值满足**（评议实测的两个下界）：run seed 完全没接 → 每一格逐位相同 →
## size = **1**；只接了战斗线（D-17a 之前的半成品）→ 44 条塌成 4 个取值 `{2, 8, 41, 60}`，size = **4**。
## **只有世界流也真的换了根，取值才可能散开。**
##
## ⚠️ **它是接线门，不是疗效门**：它只回答「run seed 有没有真的同时喂到两条线」，
## **一个字都不回答「死锁修没修好」**（那是死锁率那一栏的事，而那一栏今天仍然难看）。
## 阈值 10 是按 29 条格子定的；换 `--seeds` 范围时 size 仍照报，但 pass/fail 只在同量级样本上有那层含义。
const WIRING_GATE_MIN_DISTINCT_DAYS: int = 10


# ---------- X2 常量：观察面白名单 · 前瞻深度 · 三分类词汇 ----------

## `oracle_rollout` 的**枚举层数**。1 = 「此刻每个能按的动作各真按一遍」。
## **改成 0 就等于把它退化成 greedy**（不预演、只看当前局面 → 所有候选同分 → 按字典序挑第一个）
## —— `test_loop_sim` 有一条**行为**断言钉着它，不是只钉常量本身。
const ORACLE_LOOKAHEAD_STEPS: int = 1

## `oracle_rollout` 的 **rollout 地平线**（游戏内天数）。12 天 ≈ 「镇↔竹林道」那条 3 天环走四圈，
## 够撞上 2~4 场遭遇 —— 也就是够看出「这一步省下的那瓶药，三场之后救不救得回来」。
##
## **它为什么非有不可（实测，不是设计时想到的）**：首版是纯 1 步前瞻（只看这一步做完之后的局面），
## 结果 29 条 seed 上它的死锁率是 **72.41% —— 与 `greedy_near` 一模一样**，而信息面严格更少的
## `observable_greedy` 只有 17.24%。**一个比瞎子还差的「事后诸葛亮」不是上界，是噪声。**
## 病灶在 seed 8 逐步日志里看得一清二楚：1 步前瞻发现「血 56 出门这一场会输、血 120 出门这一场会赢」，
## 于是**连灌 7 瓶药**把血顶满去换那一场胜利 —— 局部完全正确，全局是拿 70 点储备血换了 101 点当场失血。
## **「活过这一步」是个近视的目标**；rollout 把目标换成「活过接下来 12 天」，那 7 瓶药就留住了。
const ORACLE_ROLLOUT_DAYS: int = 12

## 观察面 ctx 的**键白名单**（唯一权威）。`observable_ctx` 返回的顶层键必须**恰好**是这一组。
##
## **这道白名单是本棒最要紧的一道门**：`observable_greedy` 的全部价值挂在「它没偷看」上，而偷看在
## 行为上**完全不可观测**（一条偷看了的策略照样跑得完、数看起来更漂亮）。任何一次「让它多知道一点」
## 的改动（典型：把「这一步会不会掷出遭遇」塞进 ctx）都必然表现为**这里多一个键** —— 于是门红。
##
## **Y2 追加两格（`can_rally` / `rallies_left`）**：X6 给世界屏加了一颗 `%Rally`「勉强起身」按钮，
## 而它的**可用性与价钱都印在按钮上** —— `can_rally` 决定按钮出不出现/按不按得动（`rally_action`
## vs `rally_floored` 两档文案），`rallies_left` 就是文案里那个「含这次还剩 N 次」。
## **两格都不是偷看**：玩家读得到；判据一律去问 `SkeletonGameState`（不在本文件复述折损规则）。
## **`COLLAPSE_HP_MAX_COST` 刻意不进 ctx**：它是常量不是状态，屏与策略读的是同一个常量，
## 塞进 ctx 只会造出第二份真相源（而 ctx 的每一格都要能被「改一下屏上的字会跟着变」那条门验证）。
const OBSERVABLE_CTX_KEYS: PackedStringArray = [
	"tile", "day", "hp", "hp_max", "satiety", "can_act", "wounded", "item_total",
	"can_scavenge_here", "can_rally", "rallies_left",
	"medicines", "equippables", "neighbors",
]

## 观察面与世界屏之间**唯一声明过的改名**：屏用 `display_name` 指一件东西，观察面用 `id` 指同一件。
## `[0]` = 观察面这边的写法，`[1]` = 屏那边的写法。
##
## **两处消费，缺一不可**：
##   · `observable_medicines` 据 `[1]` 把中文名丢掉（策略要的是标识符不是中文名；把 data 侧中文名
##     搬进 sim 还会顺带把缺字门的输入面扯进来）；
##   · `test_loop_sim` §10b 的**必要性**那一条据 `[0]` 跳过它 —— 改 `id` 只换按钮绑的那个参数，
##     屏上一个字都不变，所以它是那条检查唯一过不去的键。
##
## **除这一对以外，屏那一行上的每一格观察面都必须有，且观察面上的每一格屏都必须真的印出来。**
## 把豁免写成常量而不是写在门里的一句 `if k == "id"`：豁免只有一处、看得见、且加第二个要动这里。
const MEDICINE_IDENTITY_PAIR: PackedStringArray = ["id", "display_name"]

## 邻居行**允许出现**的键（是超集不是等集：`risk_band`/`risk_percent` 按披露档**互斥且可缺席**）。
## **缺席比 0 强**：给一个看不见的 tile 填 `risk_percent: 0` 等于悄悄告诉策略「那里很太平」。
const OBSERVABLE_NEIGHBOR_KEYS: PackedStringArray = [
	"id", "visibility", "disclosure", "risk_band", "risk_percent",
]

## 披露档为 `hidden` 时，策略把这一格当多危险（百分比）。**100 = 按最坏算**：没探过的地方，
## 一个谨慎的玩家不会假设它太平。（这是**策略的**保守假设，不是世界的真值——世界真值它拿不到。）
const UNKNOWN_RISK_PERCENT: int = 100

# ---------- Y2 常量：**动作面**的声明台账（`test_loop_sim` §10c 的唯一权威） ----------
#
# ## 为什么要有这张表（X6 那次漂移的形状，与 X3→X4 那次**不是同一个面**）
#
# X4 补的门守的是「**屏印了什么字**」（观察面的每一格是不是真印在按钮上）。X6 加的却是
# **一颗按得动的按钮** —— 而它的文案输入（`hp_max` / `can_act`）**观察面早就有了**。
# 也就是说：任何形式的「信息面差分门」（扰动 state，看屏与观察面是否同时变）**在结构上都看不见 X6**，
# 因为漂掉的不是信息，是**动作**。故动作面需要它自己的一张表。
#
# ## 它凭什么不是「又一张会腐烂的白名单」
#
# **它对世界屏的真实信号表做穷尽性检查**（`test_loop_sim` §10c 第一条）：屏上多一颗按钮，
# 要么它发的是一个**新信号**（→ 本表没有那一行 → 红），要么它发的是既有信号而多出一个
# **(动作, 目标) 对**（→ 集合比对红）。**「漏了」与「刻意不追平」在机器眼里同形，所以机器能保证的
# 只有「没有任何一条是未声明的」** —— 那正是本表存在的全部理由，也是 Y2 报告里那句结论的落地：
# **可全覆盖的不是等价性，是声明的穷尽性。**
#
# ## 三种关系，逐条都要写理由
#
#   · `REL_EXACT`     —— 追平：**屏上按得动的那一组 ≡ `action_candidates` 里 available 的那一组**（双向）。
#   · `REL_NARROWED`  —— 刻意收窄：只保证 **候选 ⊆ 屏**（harness 不许按一颗玩家按不到的按钮），
#                        反向差额是本 harness 的策展决定，理由写在行里。
#   · `REL_UNCONSUMED`—— 本 harness 根本不消费这个动作（`_execute` 里没有它的分支），理由写在行里。
#                        **它是记账不是豁免**：要把某一行从 EXACT 降成 UNCONSUMED，得动这里、且写清为什么。
const REL_EXACT: String = "exact"
const REL_NARROWED: String = "narrowed"
const REL_UNCONSUMED: String = "unconsumed"

## 目标取法（信号参数 → `action_candidates` 里那个 `target`）。**只是标识符管道，不是规则**。
const TGT_ARG0: String = "arg0"          # 信号第一个参数就是 target
const TGT_ARG0_ARG1: String = "arg0_arg1" # 两参信号；仅供未消费动作记录真实 signal arity
const TGT_ARG0_ARG1_ARG2: String = "arg0_arg1_arg2" # 三参信号；仅供未消费动作记录真实 signal arity
const TGT_TILE: String = "tile"          # 零参信号，target = 玩家此刻所在 tile
const TGT_BOSS: String = "boss_enc"      # 零参信号，target = `SkeletonGameState.BOSS_ENC`
const TGT_NONE: String = "none"          # 零参信号，target = 空串

## `[harness 动作, 目标取法, 关系, 理由]`。**键 = 世界屏（`SkeletonScreen`）声明的信号名，必须穷尽。**
const SCREEN_ACTION_SIGNALS: Dictionary = {
	"move_requested": [ACT_MOVE, TGT_ARG0, REL_EXACT,
		"邻接按钮：屏列全部邻居、`can_act` 决定 disabled；候选走同一条 `observable_neighbors` + 同一个判据"],
	"caravan_activity_requested": ["", TGT_ARG0_ARG1_ARG2, REL_UNCONSUMED,
		"行旅活动（A218-S4b）：JourneyScreen 在已知险路上发绑定的活动/目的地/投影；自主循环没有 JourneyScreen，也不消费活动意图"],
	"encounter_enter_requested": ["", TGT_NONE, REL_UNCONSUMED,
		"进入地点图（A218-S3f）：只切换 skeleton 表现屏；自主循环没有屏导航"],
	"encounter_action_requested": ["", TGT_ARG0, REL_UNCONSUMED,
		"地点热点（A218-S3f）：叙事是瞬态表现，采集/战斗分别由既有 scavenge/battle 动作覆盖；自主循环不消费 presentation action id"],
	"encounter_exit_requested": ["", TGT_NONE, REL_UNCONSUMED,
		"退出地点图（A218-S3f）：只返回世界屏，不产生世界动作"],
	"scavenge_requested": [ACT_SCAVENGE, TGT_TILE, REL_EXACT,
		"就地搜刮：屏与候选共用 `can_scavenge` + 掉表存在 + `can_act` 三条"],
	"boss_requested": [ACT_BOSS, TGT_BOSS, REL_EXACT,
		"挑战强敌：屏按钮恒在但仅「站对格且动得了」可按；候选仅在 `can_fight_boss` 时列出、`can_act` 决定可用"],
	"rival_requested": ["", TGT_NONE, REL_UNCONSUMED,
		"清河镇自愿切磋：这是玩家可见的独立展示/运行时动作；自主循环不选择或优化它"],
	"rival_preflight_requested": ["", TGT_NONE, REL_UNCONSUMED,
		"只读查看 B01 世界构筑映射；不推进世界状态，自主循环不消费它"],
	"rally_requested": [ACT_RALLY, TGT_NONE, REL_EXACT,
		"勉强起身（X6）：屏 `visible = not can_act`、`disabled = not can_rally`；候选逐条同判据"],
	"consume_requested": [ACT_CONSUME, TGT_ARG0, REL_NARROWED,
		"服用：屏列全部有 `consume_effects` 的消耗品，候选只列 `heal > 0` 的 —— 只补内力的丹药屏上会有、候选里没有"],
	"equip_requested": [ACT_EQUIP, TGT_ARG0, REL_NARROWED,
		"配上：屏把「同槽换一件」也列出来且一颗都不 disabled；候选默认只填空槽且要求 `stat_mods` 净和 > 0，两位实验开关各放宽一格（`--tagged-gear` 放行只带词条的、`--swap-gear` 放行净和严格更高的同槽换一件）——**两位都开时仍是屏那份的真子集**（屏不筛属性、也允许换成更差的），见 `equippable_options`"],
	"learn_requested": [ACT_LEARN, TGT_ARG0, REL_NARROWED,
		"参悟：屏列全部未参悟的秘籍，候选只列「参悟了会解锁一套还没解锁的 build」的那几本"],
	"build_requested": [ACT_BUILD, TGT_ARG0, REL_NARROWED,
		"改练：屏把「在练那一套」也列出来（再点一次是幂等退化），候选跳过它"],
	"build_workspace_requested": ["", TGT_NONE, REL_UNCONSUMED,
		"查看实例装备与武学草稿：打开界面本身不提交构筑；既有 V1 自主循环不消费这个界面意图"],
	"unequip_requested": ["", TGT_ARG0, REL_UNCONSUMED,
		"卸下：`_execute` 没有这条分支，故 harness 从不卸装。⚠️ **它在力竭时仍按得动且真会改状态** —— 也就是说 `dead_end_sweep` 的 `no_out` 对「身上穿着东西的死档」偏严（记 STATUS「下次建议」）"],
	"crime_requested": ["", TGT_ARG0, REL_UNCONSUMED,
		"作恶：`_execute` 没有这条分支（要 `crime_defs` 与 `ClCrimeLedger` 一整条通道），且没有任何策略消费它。力竭时屏那侧已 disabled，故它不影响死局清扫"],
	"market_requested": ["", TGT_ARG0_ARG1, REL_UNCONSUMED,
		"交易（SE2-M4）：通用 policy 不消费；独立 promotion fixture 走真实 sell→buy→consume→move 链并用市场温饱储备守有限性"],
	"navigate_requested": ["", TGT_ARG0, REL_UNCONSUMED,
		"换屏（`%Back` → 菜单）：不是世界动作，本 harness 没有屏的概念"],
	"quit_requested": ["", TGT_NONE, REL_UNCONSUMED, "退出游戏：不是世界动作"],
	"new_game_requested": ["", TGT_NONE, REL_UNCONSUMED, "菜单屏的按钮，世界屏不发"],
	"continue_requested": ["", TGT_NONE, REL_UNCONSUMED, "菜单屏的按钮，世界屏不发"],
	"resume_rt_requested": ["", TGT_NONE, REL_UNCONSUMED,
		"菜单屏只为已批准的待结算实时切磋发恢复意图；世界屏不发，自主循环不消费"],
	"world_requested": ["", TGT_NONE, REL_UNCONSUMED, "菜单屏的按钮，世界屏不发"],
}


# ---------- Y2 常量：死局清扫的四档（X6 之后「力竭」不再只有两种处境） ----------
#
# 世界屏的气血行在 X6 之后有**四档**文案（`hp_spent_rally` / `hp_spent_rally_only` / `hp_spent` /
# `hp_dead_end`），判据是 `has_cure` × `can_rally` 的两个布尔。本组常量是同一张真值表的 sim 侧读数
# **（不是第二份规则：两个布尔各自去问 `SkeletonGameState.can_rally` 与屏用的那份 `consumables` 投影）**。
#
# **为什么非分档不可**：X6 之前 `dead_end_sweep` 只有 `no_out` 一个布尔，而 Y2 实测（`new_game(43)`
# 把 hp 写成 0）它当场把一份 **`rallies_left = 4`** 的存档报成 `no_out: true` ——
# 也就是把「还能倒下四次」说成「一个动作都改不动」。X2 那份「2/29 真的缺终局语义」就是这么来的。
const SWEEP_STANDING: String = "standing"      # 还没倒下（清扫在非力竭局面上跑时）
const SWEEP_HAS_CURE: String = "has_cure"      # 倒下了，但行囊里有能回血的东西（D-13 原样那条出路）
const SWEEP_CAN_RALLY: String = "can_rally"    # 倒下了、无药，但气血上限还折得动（X6 那层缓冲）
const SWEEP_DEAD_END: String = "dead_end"      # **真死局**：无药且起不来了 —— 这才是 A/B/C 要接管的终局态

## 三分类（外部评审第四轮 §④ 那张表的机械落地；判据见 `classify_death`）。
const DEATH_CLASS_NONE: String = "no_death"
const DEATH_CLASS_SCRIPT: String = "script_too_dumb"
const DEATH_CLASS_INFO: String = "information_gap"
const DEATH_CLASS_CONTENT: String = "content_too_hard"
const DEATH_CLASS_ENDGAME: String = "endgame_semantics_missing"

## 三分类要的三条 policy（缺任何一条就不产分类，只产各自的分布——**不许拿两条凑一个三分类**）。
const TRIAGE_POLICIES: PackedStringArray = ["greedy_near", POLICY_OBSERVABLE, POLICY_ORACLE]


func _initialize() -> void:
	var args: Dictionary = _parse_args(OS.get_cmdline_user_args())
	if not String(args.get("error", "")).is_empty():
		_print_usage(String(args["error"]))
		quit(2)
		return
	if bool(args.get("help", false)):
		_print_usage("")
		quit(0)
		return

	# **真实内容加载**（同运行时 `SkeletonMain._ready` 的三份目录，一个字面量都不自己造）。
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var loot_tables: Dictionary = SkeletonGameState.load_loot_tables()
	var content_err: String = _validate_content(item_defs, loot_tables)
	if not content_err.is_empty():
		_fail(content_err)
		return

	var policies: PackedStringArray = args["policies"]
	var days: int = args["days"]
	var out_path: String = args["out"]
	var seeds: PackedInt32Array = args["seeds"]
	# **AF2 的实验条件**（默认 false = 今天的行为逐位不变）。它进产物（下面两处 out_doc）——
	# 一份不写明自己开着这一位的报告，会在被引用时变成又一个「口径丢在摘要里」的读数（AB2 那条）。
	var tagged_gear: bool = bool(args["tagged_gear"])
	# **AJ2 的第二位实验条件**（默认 false，同上：两位都不给 = 今天的行为逐位不变）。
	var swap_gear: bool = bool(args["swap_gear"])

	var t0: int = Time.get_ticks_usec()
	var all_deterministic: bool = true
	var out_doc: Dictionary = {}
	var scan_mode: bool = not seeds.is_empty()

	if scan_mode:
		# ---------- 扫描模式（`--seeds`）：一段 run seed × 每条 policy ----------
		var scans: Dictionary = {}
		for p in policies:
			var policy: String = String(p)
			var runs: Array = []
			for s in seeds:
				var one: Dictionary = _run_twice(policy, int(s), days, item_defs, loot_tables,
					tagged_gear, swap_gear)
				if not bool(one["rerun_identical"]):
					all_deterministic = false
				runs.append(one)
			scans[policy] = scan_summary(policy, runs)
		out_doc = {
			"schema_version": 1,
			"mode": "scan",
			"seeds_spec": String(args["seeds_spec"]),
			"seeds": seeds,
			"days_requested": days,
			"policies_run": policies,
			"tagged_gear": tagged_gear,
			"swap_gear": swap_gear,
			"scans": scans,
			# X2 的头号交付：**同一 seed 上三者的生存差**（三条 policy 齐跑才产，见 `triage`）。
			"triage": triage(scans),
			"determinism": {"all_rerun_identical": all_deterministic},
			"engine": Engine.get_version_info()["string"],
			"generated_at": Time.get_datetime_string_from_system(),
			"elapsed_ms": int((Time.get_ticks_usec() - t0) / 1000),
		}
	else:
		# ---------- 单局模式（`--seed`）：一条 run seed × 每条 policy ----------
		var run_seed: int = args["seed"]
		var results: Dictionary = {}
		for p in policies:
			var policy: String = String(p)
			var run1: Dictionary = run_policy(policy, run_seed, days, item_defs, loot_tables,
				tagged_gear, swap_gear)
			var run2: Dictionary = run_policy(policy, run_seed, days, item_defs, loot_tables,
				tagged_gear, swap_gear)
			var identical: bool = _runs_equal(run1, run2)
			if not identical:
				all_deterministic = false
				push_error("LoopSimRunner: 确定性破坏 —— policy '%s' 同 run seed=%d 两次独立跑结果不一致" % [policy, run_seed])
			run1["determinism"] = {"rerun_identical": identical, "rerun_hash": String(run2["final_hash"])}
			results[policy] = run1
		out_doc = {
			"schema_version": 1,
			"mode": "single",
			"run_seed": run_seed,
			"days_requested": days,
			"policies_run": policies,
			"tagged_gear": tagged_gear,
			"swap_gear": swap_gear,
			"results": results,
			"verdict": rank_policies(results),
			"determinism": {"all_rerun_identical": all_deterministic},
			"engine": Engine.get_version_info()["string"],
			"generated_at": Time.get_datetime_string_from_system(),
			"elapsed_ms": int((Time.get_ticks_usec() - t0) / 1000),
		}

	var md_path: String = _md_path(out_path)
	var ok_json: bool = _write_text(out_path, JSON.stringify(out_doc, "\t"))
	var ok_md: bool = _write_text(md_path,
		_render_scan_markdown(out_doc) if scan_mode else _render_markdown(out_doc))
	if scan_mode:
		_print_scan_summary(out_doc, out_path, md_path)
	else:
		_print_summary(out_doc, out_path, md_path)

	if not all_deterministic:
		quit(1)
		return
	if not (ok_json and ok_md):
		push_error("LoopSimRunner: 写盘失败（json=%s md=%s）" % [ok_json, ok_md])
		quit(1)
		return
	quit(0)


## 一格（policy × run seed）跑两遍比对，压成扫描侧要的一行读数。**逐步日志与日终采样不进扫描产物**
## （29 格 × 60 天会把 json 撑到没人看得动）——要那一层就单独 `--seed <那一条>` 再跑一次。
func _run_twice(policy: String, run_seed: int, days: int, item_defs: Dictionary,
		loot_tables: Dictionary, tagged_gear: bool = false, swap_gear: bool = false) -> Dictionary:
	var run1: Dictionary = run_policy(policy, run_seed, days, item_defs, loot_tables,
		tagged_gear, swap_gear)
	var run2: Dictionary = run_policy(policy, run_seed, days, item_defs, loot_tables,
		tagged_gear, swap_gear)
	var identical: bool = _runs_equal(run1, run2)
	if not identical:
		push_error("LoopSimRunner: 确定性破坏 —— policy '%s' 同 run seed=%d 两次独立跑结果不一致" % [policy, run_seed])
	return scan_row(run1, identical)


# =================================================================================================
# 一次完整跑（一条 policy × N 天），供确定性双跑复用。**除 `_initialize` 与写盘外全部 static**
# （不碰场景树、不读实例字段 —— 同 `SkeletonMain.world_context` 那批共用构造的纪律）。
# =================================================================================================

## 跑一条 policy：从 **`new_game(run_seed)`** 起、一条 `world_rng_for(state)` 全程持有
## （同 `SkeletonMain._world_rng`「跨多次出行累积游标、非每次重置」），直到 `current_day >= days`
## 或撞上吸收态/步数预算。
##
## **两条线同根（D-17c 口径合并）**：`new_game(run_seed)` 播 `next_seed = run_seed`（**首战种子**）
## 与顶层 `run_seed`；世界 `RngService` 的根取 `SkeletonGameState.run_seed(state)`（**世界线**）。
## 于是 `--seed` 换的是**整整一局**，与运行时按「新游戏」发生的事逐行相同。
## 战斗种子仍逐场取 `SkeletonGameState.next_seed(state)`（同运行时，等差 +1）—— 变的只是它的**起点**。
##
## **不要把 `new_game()` 的参数去掉**：那样 `next_seed` 与 `run_seed` 双双退回 `BASE_SEED`，
## `--seeds` 扫出来的每一格逐位相同（存活天数取值集合 size 塌回 1）。变异钉见 STATUS。
static func run_policy(policy: String, run_seed: int, days: int,
		item_defs: Dictionary, loot_tables: Dictionary, tagged_gear: bool = false,
		swap_gear: bool = false, initial_state: Dictionary = {}) -> Dictionary:
	# `initial_state` 只供有界回归 fixture 注入既有合法状态；CLI/扫描始终走空缺省并从 new_game 开局。
	# 深拷贝保证 harness 不把调用方的 fixture 当成自己的可变 memo。
	var state: Dictionary = SkeletonGameState.new_game(run_seed) if initial_state.is_empty() \
		else initial_state.duplicate(true)
	var rng: RngService = world_rng_for(state)

	var routes: Dictionary = plan_routes(world_tile_summary(state))
	# `seen` = 本局出现过的 `StateHash`（`oracle_rollout` 的环路闸读它，见 `decide_oracle`）。
	var memo: Dictionary = {"phase": PHASE_BLEED, "seen": {StateHash.of(state): true}}

	var log: Array = []
	var samples: Array = []                       # 每步一条 {day, hp, items, healed}
	var acc: Dictionary = _new_accumulators(state)
	samples.append(_survival_sample(state, item_defs, acc, 0))
	# **开局那一戳**（出生格 + 起手那套 build 的第 0 天），否则 `tiles_visited` 会漏掉清河镇、
	# `build_days` 会漏掉「他从第 0 天就在练通用那套」这件事。
	_stamp_chain(acc, state, item_defs)
	var stall: int = 0
	var stop_reason: String = "days_reached"
	var absorbing: Dictionary = {"kind": "none"}
	var budget: int = maxi(days * STEPS_PER_DAY_BUDGET, STEPS_PER_DAY_BUDGET)

	var step: int = 0
	while int(state.get("current_day", 0)) < days:
		if SkeletonGameState.is_run_terminal(state):
			stop_reason = "run_terminal"
			absorbing = {
				"kind": "run_terminal",
				"day": int(state.get("current_day", 0)),
				"satiety": SkeletonGameState.satiety(state),
				"final_hash": StateHash.of(state),
			}
			break
		if step >= budget:
			stop_reason = "step_budget_exhausted"
			break
		step += 1
		var choice: Dictionary = _decide_for(policy, state, rng, item_defs, loot_tables, routes,
			memo, tagged_gear, swap_gear)
		var before_hash: String = StateHash.of(state)
		var before_hp: int = SkeletonGameState.player_hp(state)

		var outcome: Dictionary = _execute(choice, state, rng, item_defs, loot_tables, acc)
		state = outcome["state"]
		_stamp_chain(acc, state, item_defs)                # 只读日戳，不改一位状态、不消费任何流

		var after_hash: String = StateHash.of(state)
		(memo["seen"] as Dictionary)[after_hash] = true
		var after_hp: int = SkeletonGameState.player_hp(state)
		var changed: bool = after_hash != before_hash
		var healed: int = maxi(after_hp - before_hp, 0) if String(choice["action"]) == ACT_CONSUME else 0
		log.append({
			"step": step,
			"day": int(state.get("current_day", 0)),
			"action": choice["action"],
			"target": choice["target"],
			"reason": choice["reason"],
			"hp": after_hp,
			"items": _item_total(state),
			"changed": changed,
			"note": String(outcome["note"]),
		})
		samples.append(_survival_sample(state, item_defs, acc, healed))
		if changed:
			stall = 0
		else:
			stall += 1
			if stall >= STALL_LIMIT:
				stop_reason = "deadlock"
				absorbing = {
					"kind": "deadlock",
					"day": int(state.get("current_day", 0)),
					"hp": after_hp,
					"hp_max": SkeletonGameState.player_hp_max(state),
					"blocked_action": choice["action"],
					"blocked_target": choice["target"],
					"detail": String(outcome["note"]),
					# **卡死那一刻把游戏给得出的每个动作都过一遍**：这是「真的缺终局语义」与
					# 「这条策略没去按那颗按钮」的分水岭（判据见 `dead_end_sweep`）。
					"dead_end_sweep": dead_end_sweep(state, rng, item_defs, loot_tables,
						tagged_gear, swap_gear),
				}
				break

	if String(absorbing["kind"]) == "none":
		absorbing = detect_free_production(samples)

	return _summarize(policy, run_seed, days, state, acc, samples, log, step, stop_reason, absorbing,
		routes, item_defs)


## 本局的世界 `RngService` —— **根种子 = 本局的 run seed**，逐行同 `SkeletonMain._get_world_rng()`。
##
## **提成 static 是为了让它可被单测直接查根种子**：钩子读的是 `RngService` 自己的 `world_seed()` 真值，
## 而不是 harness 手上的一份副本 —— 「钩子与被测对象分叉」正是 D3 的病灶形状（读副本的钩子在
## 「种子根本没喂进 RngService」时照样绿）。同 `SkeletonMain.world_rng_seed()` 立的那条纪律。
static func world_rng_for(state: Dictionary) -> RngService:
	return RngService.new(SkeletonGameState.run_seed(state))


## 执行一个动作 —— **每一个分支都是对真实入口的一行委托**，本函数不算任何规则。
## 返回 `{state, note}`（note = 人可读的「这一步实际发生了什么/为什么没发生」，进逐步日志）。
static func _execute(choice: Dictionary, state: Dictionary, rng: RngService,
		item_defs: Dictionary, loot_tables: Dictionary, acc: Dictionary) -> Dictionary:
	var action: String = String(choice["action"])
	var target: String = String(choice["target"])
	match action:
		ACT_MOVE:
			var moved: Dictionary = SkeletonGameState.move_to(state, target, rng)
			var next: Dictionary = moved["state"]
			var enc_id: String = String(moved["encounter"])
			if enc_id.is_empty():
				return {"state": next, "note": "移动完成"}
			acc["encounters"] = int(acc["encounters"]) + 1
			var fought: Dictionary = _fight(next, enc_id, item_defs, acc, rng, loot_tables)
			return {"state": fought["state"], "note": "遭遇 %s → %s" % [enc_id, String(fought["note"])]}
		ACT_SCAVENGE:
			var table_id: String = SkeletonGameState.tile_loot_table_id(state, target)
			var table: LtLootTableDef = null
			if not table_id.is_empty():
				if not loot_tables.has(table_id):
					return {"state": state, "note": "掉表目录缺 '%s'" % [table_id]}
				table = loot_tables[table_id]
			var got: Dictionary = SkeletonGameState.scavenge(state, table, rng)
			if not bool(got.get("committed", false)):
				return {"state": got["state"], "note": "此地今日无可搜来源"}
			var items: Array = got["items"]
			var commodities: Dictionary = got.get("commodities", {})
			var commodity_units: int = 0
			for amount in commodities.values():
				commodity_units += int(amount)
			acc["scavenges"] = int(acc["scavenges"]) + 1
			acc["items_looted"] = int(acc["items_looted"]) + items.size()
			acc["commodities_gathered"] = int(acc["commodities_gathered"]) + commodity_units
			return {"state": got["state"], "note": "搜得 %d 件 · 货资 %d 份" % [
				items.size(), commodity_units]}
		ACT_CONSUME:
			if not item_defs.has(target):
				return {"state": state, "note": "目录里没有 '%s'" % [target]}
			var deltas: Variant = SkeletonMain.consume_deltas(state, item_defs[target])
			var applied: Dictionary = _commit(state, deltas, "服用 '%s'" % [target])
			if String(applied["note"]).begins_with("ok"):
				acc["consumes"] = int(acc["consumes"]) + 1
			return applied
		ACT_EQUIP:
			if not item_defs.has(target):
				return {"state": state, "note": "目录里没有 '%s'" % [target]}
			var gear: LtItemDef = item_defs[target]
			var equip_deltas: Variant = LtLootLedger.equip(state, gear, gear.equip_slot)
			var equipped: Dictionary = _commit(state, equip_deltas, "配上 '%s'→%s" % [target, gear.equip_slot])
			if String(equipped["note"]).begins_with("ok"):
				acc["equips"] = int(acc["equips"]) + 1
			return equipped
		ACT_LEARN:
			if not item_defs.has(target):
				return {"state": state, "note": "目录里没有 '%s'" % [target]}
			var learn_deltas: Variant = LtLootLedger.learn(state, item_defs[target])
			var learned: Dictionary = _commit(state, learn_deltas, "参悟 '%s'" % [target])
			if String(learned["note"]).begins_with("ok"):
				acc["learns"] = int(acc["learns"]) + 1
			return learned
		ACT_BUILD:
			# **EE1：把「换进去」与「换回来」分开记，且只数真的改了的那些。**
			# **为什么非记不可**（CC1 交付、棒书直接引用的那一条）：报「无效应」有一个廉价的伪造法 ——
			# **一条从不真的执行那个动作的策略会给出一模一样的 CI 和 p，读起来完全正常**。
			# `build_switches` 那一栏答不了这个问题（它把两个方向混在一起，而本棒的自变量恰是方向）。
			# 判据去问 `current_loadout_id` 的**前后差**，不信 `set_loadout` 的返回值 ——
			# 它对「未解锁 / 不在候选表」是 fail-loud 返原状态深拷贝，那种一次不该记进分子。
			var build_before: String = SkeletonGameState.current_loadout_id(state)
			var switched: Dictionary = SkeletonGameState.set_loadout(state, target)
			acc["build_switches"] = int(acc["build_switches"]) + 1
			if SkeletonGameState.current_loadout_id(switched) != build_before:
				if target == BOSS_BUILD:
					acc["swaps_to_counter"] = int(acc.get("swaps_to_counter", 0)) + 1
				elif target == SkeletonGameState.PLAYER_LOADOUT:
					acc["swaps_back"] = int(acc.get("swaps_back", 0)) + 1
			return {"state": switched, "note": "改练 '%s'" % [target]}
		ACT_RALLY:
			# **X6 的「勉强起身」——一行委托，成本口径一个字都不在这里**（`COLLAPSE_HP_MAX_COST` /
			# `COLLAPSE_HP_MAX_FLOOR` 的唯一权威是 `SkeletonGameState`，同展示侧只准去问它的纪律）。
			# `rally` 自己是第二道闸（还站得起来 / 折到底 → push_error 返原状态深拷贝），故**调用方
			# 必须先问 `can_rally`** —— 本 harness 的三处调用点（`decide` / `decide_observable` /
			# `action_candidates` 的 `available`）都问了，否则每步往 stderr 灌一条 fail-loud。
			var risen: Dictionary = SkeletonGameState.rally(state)
			acc["rallies"] = int(acc.get("rallies", 0)) + 1
			return {"state": risen, "note": "勉强起身（气血上限 %d → %d，还剩 %d 次）" % [
				SkeletonGameState.player_hp_max(state), SkeletonGameState.player_hp_max(risen),
				SkeletonGameState.rallies_left(risen)]}
		ACT_BOSS:
			# **BB2：按「按下挑战键那一刻在练哪一套」分栏记账。** 这是本 harness 回答 charter 那句话的
			# 那一栏 —— 端到端的「打赢了没有」是两件事的乘积（走没走到 × 那一套打不打得过），
			# 而**只有逐 build 的分子分母**能把后一件单独拿出来看。**读的是 `current_loadout_id`
			# 而不是策略自己以为在练哪套**（`set_loadout` 对未解锁的 id 会拒绝，两者能分叉）。
			var build_now: String = SkeletonGameState.current_loadout_id(state)
			var boss_day: int = int(state.get("current_day", 0))
			acc["boss_attempts"] = int(acc["boss_attempts"]) + 1
			var tally: Dictionary = acc["boss_by_build"]
			var row: Array = tally.get(build_now, [0, 0])
			row[0] = int(row[0]) + 1
			tally[build_now] = row
			# **GG1：逐次挑战的三元组（第几天 / 入场气血 / 赢没赢），逐次 append，三条等长。**
			# 见 `_new_accumulators` 里那一段说明：`boss_attempts`/`boss_wins` 两个标量答不出
			# 「第一次按下去就赢的占几成」，而那个数就是「一次都不许重试」那个世界的端到端胜率。
			(acc["boss_attempt_days"] as Array).append(boss_day)
			(acc["boss_attempt_hp"] as Array).append(SkeletonGameState.player_hp(state))
			(acc["boss_attempt_wins"] as Array).append(0)
			var boss: Dictionary = _fight(state, SkeletonGameState.BOSS_ENC, item_defs, acc, rng, loot_tables)
			if String(boss["note"]).begins_with("win"):
				(acc["boss_attempt_wins"] as Array)[-1] = 1
				acc["boss_wins"] = int(acc["boss_wins"]) + 1
				row[1] = int(row[1]) + 1
				if int(acc["boss_first_win_day"]) < 0:
					acc["boss_first_win_day"] = boss_day
					acc["boss_first_win_build"] = build_now
			return {"state": boss["state"], "note": "挑战强敌 → %s" % [String(boss["note"])]}
	return {"state": state, "note": "未知动作 '%s'" % [action]}


## 打一场世界战斗 —— **复述 `SkeletonMain._enter_world_battle` 的非路由部分**（它是 Node 上的 `func`，
## 静态调不到；同 `shot_runner.after_battle` 的处境，见文件头「唯一被复制的东西」）。五步逐行同构：
##   ① 力竭前置 `SkeletonGameState.can_act`（D-13 的结算闸）
##   ② `SkeletonMain.world_battle_setup`（追捕 flee 换 kit + 装备投影 + 世界叙事名）
##   ③ `SkeletonMain.battle_context`（**全 lab 唯一的 `BattleSim.resolve` 调用点**，本函数不另调）
##   ④ 追捕 → `ClLawSim.resolve_pursuit` 回写 wanted/law_heat
##   ⑤ `SkeletonGameState.advance_after_battle(state, report.outcome)`（hp 落盘 + 战绩 + +1/+1）
##   ⑥ **Q-1 战后搜身**：`SkeletonGameState.battle_spoils`（打赢才掷；掷骰走 loot 流 + grant + Reducer）
## 不做的只有两件**属于场景树/磁盘**的事：`goto(BATTLE)` 与 `_persist()`（本 harness 零磁盘副作用）。
##
## **⚠ `rng`/`loot_tables` 是 Q-1 加的两个必填参数，别再加缺省值**：缺省 = 「这条 harness 上战利品静默
## 不发生」，而本 harness 存在的全部理由就是量长期净收益 —— 一条**少了一整条收益通道**的模拟会给出
## 完全正常、完全错误的读数（同文件头那条「重新实现循环的模拟一定会漂」的病灶，只是换了个方向：
## 这次不是自己算了一步，而是漏掉了一步）。
static func _fight(state: Dictionary, enc_id: String, item_defs: Dictionary, acc: Dictionary,
		rng: RngService, loot_tables: Dictionary) -> Dictionary:
	if not SkeletonGameState.can_act(state):
		acc["battles_blocked"] = int(acc["battles_blocked"]) + 1
		return {"state": state, "note": "力竭无法迎战（气血 %d/%d）" % [
			SkeletonGameState.player_hp(state), SkeletonGameState.player_hp_max(state)]}
	var setup: EncounterSetup = SkeletonMain.world_battle_setup(enc_id, state, item_defs)
	if setup == null:
		acc["battles_unassembled"] = int(acc["battles_unassembled"]) + 1
		return {"state": state, "note": "装配失败（未接线/模板缺失）"}
	var ctx: Dictionary = SkeletonMain.battle_context(setup, SkeletonGameState.next_seed(state),
		SkeletonMain.battle_role_for_world(enc_id))
	var report_v: Variant = ctx.get("report", null)
	if typeof(report_v) != TYPE_DICTIONARY or (report_v as Dictionary).is_empty():
		acc["battles_unassembled"] = int(acc["battles_unassembled"]) + 1
		return {"state": state, "note": "没跑出战报"}
	var report: Dictionary = report_v
	var result: String = String(report.get("result", ""))
	var hp_before: int = SkeletonGameState.player_hp(state)

	var working: Dictionary = state
	if SkeletonMain.is_pursuit_enc(enc_id):
		acc["pursuits"] = int(acc["pursuits"]) + 1
		var tile_id: String = String(working.get("player_tile", SkeletonGameState.WORLD_START_TILE))
		var pursuit_deltas: Variant = ClLawSim.resolve_pursuit(working, result, tile_id)
		if pursuit_deltas == null:
			push_error("LoopSimRunner._fight: resolve_pursuit fail-loud —— 不回写")
		else:
			var reduced: Variant = Reducer.apply(working, pursuit_deltas as Array)
			if reduced == null:
				push_error("LoopSimRunner._fight: Reducer 拒绝追捕回写 delta —— 不回写")
			else:
				working = reduced

	var outcome: Variant = report.get("outcome", {})
	var after: Dictionary = SkeletonGameState.advance_after_battle(
		working, outcome if outcome is Dictionary else {})
	# **⑥ Q-1 战后搜身** —— 逐行同 `SkeletonMain._take_spoils`（解析表 ID → 查目录 → `battle_spoils`）。
	# 没登记 / 目录里没有 / 没打赢 → `battle_spoils` 自己走合法退化返回空 items，本处不另加判据。
	var spoils_table: String = SkeletonGameState.battle_spoils_table_id(enc_id)
	if not spoils_table.is_empty() and loot_tables.has(spoils_table):
		var got: Dictionary = SkeletonGameState.battle_spoils(
			after, enc_id, result, loot_tables[spoils_table], rng)
		after = got["state"]
		var spoils: Array = got["items"]
		if not spoils.is_empty():
			acc["spoils_battles"] = int(acc.get("spoils_battles", 0)) + 1
			acc["items_spoiled"] = int(acc.get("items_spoiled", 0)) + spoils.size()
	var hp_after: int = SkeletonGameState.player_hp(after)
	acc["battles"] = int(acc["battles"]) + 1
	acc["hp_lost"] = int(acc["hp_lost"]) + maxi(hp_before - hp_after, 0)
	# **首战的结果**（D-17c 的分布扫描要它）：这一局第一场真打起来的仗打成了什么。
	# 记「第一场」而不是「胜率」，是因为 run seed 直接决定的就是它 —— 而 D-16 的整条病灶链
	# （出城第一步撞埋伏 → 战斗种子 1 → 必败 → 0 血 → 力竭闸 → 空行囊 → 死局）挂在这一场上。
	if String(acc.get("first_battle_result", "")).is_empty():
		acc["first_battle_result"] = result if not result.is_empty() else "unknown"
	var key: String = "result_" + (result if not result.is_empty() else "unknown")
	acc[key] = int(acc.get(key, 0)) + 1
	return {"state": after, "note": "%s（气血 %d → %d）" % [result, hp_before, hp_after]}


## **charter 那条链的逐环日戳**（BB2）—— charter「核心乐趣验证」那句话
## 「为了打一个 boss，愿意去**刷一个地点**、**换一套 build**」在本 harness 里被拆成四环，
## 每一环都要有自己的分子，因为**卡在哪一环比「走不通」有用得多**。
##
## **本函数一条规则都不算**：四环各自去问一个既有的真实查询入口
## （`player_tile` · `learnable_manuals` · `is_build_unlocked` · `current_loadout_id`），
## 只读、不写 state、不碰 rng、不消费任何随机流 —— 故它插在主循环里**一位读数都不改**
## （加完之后六条旧 policy 的 `final_hash` 与逐步日志必须逐位不变，见 `test_loop_sim` 与本棒留档）。
##
## **为什么是日戳而不是布尔**：`-1` = 从未发生，`>= 0` = 第几天第一次发生。一个数同时回答
## 「过没过这一环」与「第几天过的」，而「两条策略卡在同一环的不同天」正是要报出来的东西。
static func _stamp_chain(acc: Dictionary, state: Dictionary, item_defs: Dictionary) -> void:
	var day: int = int(state.get("current_day", 0))
	var tiles: Dictionary = acc["tiles_visited"]
	var tile: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	if not tiles.has(tile):
		tiles[tile] = day
	# ① **秘籍到手**（还没参悟）：`learnable_manuals` 已经是「行囊里能解锁某套**还没解锁**的 build 的秘籍」，
	# 故它非空 = 这一环过了。**参悟之后它会变空**，所以只记第一次（`< 0` 那道闸）。
	if int(acc["manual_in_bag_day"]) < 0 and not learnable_manuals(state, item_defs).is_empty():
		acc["manual_in_bag_day"] = day
	# ② **参悟到了**（那套 build 从此可选）：判据去问 `is_build_unlocked`，不复述 `BUILD_UNLOCK_SKILL`。
	var unlock_days: Dictionary = acc["unlock_days"]
	for b in SkeletonGameState.BUILD_CHOICES:
		var build: String = String(b)
		if not unlock_days.has(build) and SkeletonGameState.is_build_unlocked(state, build):
			unlock_days[build] = day
	# ③ **真的改练了**：读的是 `current_loadout_id`（`set_loadout` 会拒绝未解锁的 id，
	# 「策略以为自己换了」与「真的换了」能分叉，只有后者算数）。
	var build_days: Dictionary = acc["build_days"]
	var cur: String = SkeletonGameState.current_loadout_id(state)
	if not build_days.has(cur):
		build_days[cur] = day


## 一批 delta 落进 state（ledger 三值语义逐条落地，照 `SkeletonMain._commit_inventory`）：
## `null` = fail-loud（原样返回，note 记原因）· `[]` = 合法退化（原样返回）· 非空 → `Reducer.apply`。
static func _commit(state: Dictionary, deltas: Variant, what: String) -> Dictionary:
	if deltas == null:
		return {"state": state, "note": "%s 被拒（fail-loud）" % [what]}
	if (deltas as Array).is_empty():
		return {"state": state, "note": "%s 无效果（合法退化）" % [what]}
	var next: Variant = Reducer.apply(state, deltas as Array)
	if next == null:
		return {"state": state, "note": "Reducer 拒绝「%s」" % [what]}
	return {"state": next, "note": "ok · %s" % [what]}


# =================================================================================================
# 纯逻辑（可单测）：世界读数 → ctx → 决策；路线规划；吸收态判定；排名；统计聚合。
# =================================================================================================

## 从**真实 GameState** 读出策略需要的一切，全部经真实查询入口。返回的是**纯 dict**，
## `decide` 只吃它 —— 于是策略决策可以脱离世界/RNG 单测（同 `parse_args` 可单测的分工）。
static func read_ctx(state: Dictionary, item_defs: Dictionary, routes: Dictionary,
		memo: Dictionary, tagged_gear: bool = false, swap_gear: bool = false) -> Dictionary:
	var tile: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var hp: int = SkeletonGameState.player_hp(state)
	var hp_max: int = SkeletonGameState.player_hp_max(state)
	var phase: String = String(memo.get("phase", PHASE_BLEED))
	if hp < SkeletonGameState.MIN_ACTION_HP:
		phase = PHASE_FARM                          # 血打空了 = 「刻意打空」那一阶段的目标已达成
	return {
		"tile": tile,
		"day": int(state.get("current_day", 0)),
		"hp": hp,
		"hp_max": hp_max,
		"satiety": SkeletonGameState.satiety(state),
		"can_act": SkeletonGameState.can_act(state),
		# Y2：**四条老 policy 也要知道有「勉强起身」这颗按钮**（判据去问 GameState，不复述折损规则）。
		"can_rally": SkeletonGameState.can_rally(state),
		"can_scavenge_here": SkeletonGameState.can_scavenge(state, tile)
			and SkeletonGameState.has_scavenge_source(state, tile),
		"medicines": medicine_options(state, item_defs),
		"equippables": equippable_options(state, item_defs, tagged_gear, swap_gear),
		"learnables": learnable_manuals(state, item_defs),
		"current_build": SkeletonGameState.current_loadout_id(state),
		"boss_build_unlocked": SkeletonGameState.is_build_unlocked(state, BOSS_BUILD),
		"can_fight_boss": SkeletonGameState.can_fight_boss(state),
		"boss_defeated": SkeletonGameState.times_defeated(state, "npc.qinghe.boss_jingang"),
		"routes": routes,
		"phase": phase,
	}


## **策略决策：纯函数，零 RNG，零副作用**（硬约束 #2 —— 策略里需要选择时用确定性规则，不引第二个随机源）。
## 返回 `{action, target, reason}`。**它刻意不预判「这个动作会不会被挡住」** —— 挡不挡是真实入口的事，
## 由执行侧观察结果（`changed` 位）后记账。这样 harness 才是在**验证**力竭闸，而不是替它假设。
static func decide(policy: String, ctx: Dictionary) -> Dictionary:
	var routes: Dictionary = ctx["routes"]
	var tile: String = String(ctx["tile"])
	var hp: int = int(ctx["hp"])
	var hp_max: int = int(ctx["hp_max"])
	var meds: Array = _healing_medicines(ctx["medicines"])
	var gear: Array = ctx["equippables"]

	# **四条策略共用的第一条**：空槽有东西可填就先配上。装备**不推进日、不掷 RNG**，是纯粹免费的
	# 变强手段 —— 任何理性玩家都会做，不做的话 harness 就比真人还笨，之后「打不过」的结论也就不可信。
	if not gear.is_empty():
		var pick: Dictionary = gear[0]
		# **换装那一支只在 `swap_gear` 开着时才可能出现**（`replaces` 非空）——理由串照实印换下了谁，
		# 否则逐步日志里「配上」与「换一件」长得一模一样，而判据②要数的正是后者（CC1 那条）。
		if String(pick.get("replaces", "")).is_empty():
			return _act(ACT_EQUIP, String(pick["id"]), "空槽配上（净属性 +%d）" % [int(pick["score"])])
		return _act(ACT_EQUIP, String(pick["id"]), "同槽换一件（净属性 +%d，换下 %s）" % [
			int(pick["score"]), String(pick["replaces"])])

	# **四条策略共用的第二条（Y2 追加）：倒下了、行囊里一瓶药都没有、但气血上限还折得动 → 勉强起身。**
	#
	# **为什么条件里有「行囊无药」**：起身要付 `COLLAPSE_HP_MAX_COST` 点**永久**上限换 1 点当前气血，
	# 而任何一瓶药回的血都 ≥ 10 且**零永久代价** —— 有药还去起身在任何口径下都是纯亏。
	# 故这一条是**最后手段**，不是「另一种回血」。
	#
	# **⚠️ 对 `hoard` / `exploit_zero` 的实际效果要照实读**：那两条的定义性特征是**从不吃药**，
	# 于是它们的行囊里常年躺着药 → `meds.is_empty()` 为假 → **它们照旧不起身、照旧在 hp=0 处死锁**。
	# 这不是漏改：那两条是刻意退化的探针（一条测「囤积到死」、一条测「主动归零能不能白刷」），
	# 给它们发明一条「不喝药但会起身」的新纪律，等于让探针不再探它要探的那件事。
	# **真正吃到这一条的是 `greedy_near` 与 `boss_rush`**（两条都会喝药，故只在真的空瓶时起身）。
	if not bool(ctx.get("can_act", true)) and bool(ctx.get("can_rally", false)) and meds.is_empty():
		return _act(ACT_RALLY, "", "倒下且行囊无药：屏上那颗「勉强起身」是唯一按得动的世界动作")

	match policy:
		"greedy_near":
			if hp < hp_max and not meds.is_empty():
				return _act(ACT_CONSUME, String(best_medicine(meds, hp_max - hp)), "不满血就吃")
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "此地今日未搜")
			return _act(ACT_MOVE, _other_in_loop(routes["farm"], tile), "最近两格往返")
		"hoard":
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "此地今日未搜（从不吃药）")
			return _act(ACT_MOVE, _other_in_loop(routes["farm"], tile), "最近两格往返（从不吃药）")
		"exploit_zero":
			var loop: PackedStringArray = routes["farm"] if String(ctx["phase"]) == PHASE_FARM else routes["bleed"]
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "顺手搜（阶段 %s）" % [String(ctx["phase"])])
			return _act(ACT_MOVE, _other_in_loop(loop, tile), "阶段 %s：往返对刷" % [String(ctx["phase"])])
		"boss_rush":
			var learnables: Array = ctx["learnables"]
			if not learnables.is_empty():
				return _act(ACT_LEARN, String(learnables[0]), "参悟解锁 build 的秘籍")
			if bool(ctx["boss_build_unlocked"]) and String(ctx["current_build"]) != BOSS_BUILD:
				return _act(ACT_BUILD, BOSS_BUILD, "改练克制 boss 的一击流")
			if hp * 2 <= hp_max and not meds.is_empty():
				return _act(ACT_CONSUME, String(best_medicine(meds, hp_max - hp)), "半血以下先回血")
			if bool(ctx["can_fight_boss"]) and bool(ctx["boss_build_unlocked"]) \
					and String(ctx["current_build"]) == BOSS_BUILD and hp * 2 > hp_max:
				return _act(ACT_BOSS, SkeletonGameState.BOSS_ENC, "条件齐备：站在 boss 格上")
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "刷 boss 格那条环")
			return _act(ACT_MOVE, _other_in_loop(routes["boss"], tile), "在 boss 环上往返")
		POLICY_BOSS_OPPORTUNIST:
			# **CC1：与上面 `boss_rush` 那一段逐行相同，只把挑战条件里的两个前置删掉** ——
			# 即 `bool(ctx["boss_build_unlocked"]) and String(ctx["current_build"]) == BOSS_BUILD`
			# 这两个合取项。**其余五行（参悟 / 改练 / 半血回血 / 顺手搜刮 / boss 环往返）逐字未动。**
			#
			# 于是它是「**一个不把自己锁死的玩家**」：该打就打、路上顺手参悟、参悟到了就换。
			# **参悟与改练都不推进天数、不掷任何随机流**（`LtLootLedger.learn` / `set_loadout` 都只走
			# Reducer），故把它们排在挑战之前**不会让它晚打一天** —— 它只是在按挑战键之前顺手把
			# 已经到手的东西用上。**这一条是本策略成立的前提，不是风格选择**：若参悟要花天数，
			# 「顺手参悟」就会偷偷变回「绕路」，本策略与 `boss_rush` 的差就不再只有那一处。
			#
			# ⚠️ **它与 `boss_naive` 的差集因此恰好是「换 build 这个动作」**（参悟 + 改练），
			# 而这正是 BB2 判据要拆的那一件事。两条差集都有门（`test_loop_sim` §14）。
			var opp_learnables: Array = ctx["learnables"]
			if not opp_learnables.is_empty():
				return _act(ACT_LEARN, String(opp_learnables[0]), "顺手参悟（但不等它）")
			if bool(ctx["boss_build_unlocked"]) and String(ctx["current_build"]) != BOSS_BUILD:
				return _act(ACT_BUILD, BOSS_BUILD, "解锁了就改练（但不等它）")
			if hp * 2 <= hp_max and not meds.is_empty():
				return _act(ACT_CONSUME, String(best_medicine(meds, hp_max - hp)), "半血以下先回血")
			if bool(ctx["can_fight_boss"]) and hp * 2 > hp_max:
				return _act(ACT_BOSS, SkeletonGameState.BOSS_ENC, "站在 boss 格上（有什么练什么，不等改练完成）")
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "刷 boss 格那条环（不等改练完成）")
			return _act(ACT_MOVE, _other_in_loop(routes["boss"], tile), "在 boss 环上往返（不等改练完成）")
		POLICY_BOSS_SWAPPER:
			# **EE1：与 `boss_opportunist`（紧邻的上一段）逐行相同，只把「改练」那一行拆成了两行** ——
			# 一行**临阵换进去**（挪进挑战那一条里、带同一个前提），一行**打完换回来**（新增）。
			# 其余四行（参悟 / 半血回血 / 顺手搜刮 / boss 环往返）**逐字未动**。
			#
			# 逐行对照（本段共 6 个 `if`，与另两条的差集逐条写死在这里，别只读常量那张表）：
			#
			# | 行 | 本策略 | `boss_naive` | `boss_opportunist` |
			# |---|---|---|---|
			# | ① 顺手参悟 | 有就参悟 | **没有这一行** | 逐字相同 |
			# | ② **打完换回来** | **本策略独有** | 没有 | 没有 |
			# | ③ 半血以下先回血 | 逐字相同 | 逐字相同 | 逐字相同 |
			# | ④ 临阵换进去 | **本策略独有**（在 ⑤ 前面、且共用 `will_challenge`） | 没有 | 它的改练**无条件**：解锁了就换、站哪都换、换完不回来 |
			# | ⑤ 按挑战键 | 同 `boss_naive`（不等改练完成） | 逐字相同 | 逐字相同 |
			# | ⑥ 顺手搜刮 / ⑦ boss 环往返 | 逐字相同 | 逐字相同 | 逐字相同 |
			#
			# ⚠️ **② 放在哪一步是作者决定，必须明写**（CC1 交付的棒书条目：`decide` 里的动作次序
			# 就是实验条件）。我把它放在**参悟之后、回血之前** = 「打完的下一步就换回来」。
			# **为什么这个位置与另外几个候选位置在读数上等价 —— 这一条可验证，不是断言**：
			#   · `ACT_BUILD` **不推进天数、不消费任何命名流**（`test_learning_and_switching_cost_
			#     no_day_and_no_random_draw` 就是那条门），故挪动它**不改变任何一天、任何一次掷骰**；
			#   · 本 harness 里**唯一消费 build 的事件是一场战斗**，而战斗只发生在 `ACT_BOSS` 与
			#     `ACT_MOVE`（出行掷骰撞出遭遇）两处；
			#   · ② 的触发条件是 `current_build == BOSS_BUILD and not will_challenge`，而
			#     `will_challenge` 恒含 `can_fight_boss`（= 站在破庙上）→ **只要人不在破庙、或在破庙
			#     但这一步不打，② 必然先于 `ACT_MOVE`/`ACT_SCAVENGE` 触发**。
			#   ⇒ 把 ② 挪到 ③ 之后、或挪到 ④ 与 ⑤ 之间，**换回来仍然发生在同一场战斗之前**，
			#     只多烧 0~2 步的步数预算（`STEPS_PER_DAY_BUDGET`）。**能量就量 —— 我跑了，见留档。**
			#   ⚠️ **唯一真的会改结论的位置是「挪到 ⑦ 之后」**：⑦ 是 `return`，② 在它之后就永不触发，
			#     本策略当场退化成 `boss_opportunist`。**故自由度是 6 选 5，不是任意的。**
			#     门守的是「它绝不带着克制 build 走出破庙」这个**性质**，不是这一行的行号。
			var swp_learnables: Array = ctx["learnables"]
			if not swp_learnables.is_empty():
				return _act(ACT_LEARN, String(swp_learnables[0]), "顺手参悟（但不等它）")
			# `will_challenge` = 「这一步就要按挑战键」的那两个条件，**与 ⑤ 逐字同一份表达式**。
			# 提成局部变量是为了让 ② 与 ④ 共用它 —— 三处各写一份，改一处就静默分叉。
			var will_challenge: bool = bool(ctx["can_fight_boss"]) and hp * 2 > hp_max
			if String(ctx["current_build"]) == BOSS_BUILD and not will_challenge:
				# **② 打完立刻换回起手那套。** 起手那套无条件可选（`BUILD_UNLOCK_SKILL` 里是空串），
				# 故这一步永远不会被 `set_loadout` 拒绝、永远真的改一位状态（不会白吞一次 stall）。
				return _act(ACT_BUILD, SkeletonGameState.PLAYER_LOADOUT,
					"打完立刻换回起手那套（不带着只开一把锁的钥匙上路）")
			if hp * 2 <= hp_max and not meds.is_empty():
				return _act(ACT_CONSUME, String(best_medicine(meds, hp_max - hp)), "半血以下先回血")
			if will_challenge:
				# **④ 临阵换进去**：只在这一刻换；换不了（没解锁）也照打 —— 后半句正是与
				# `boss_naive`/`boss_opportunist` 对齐的那条「不因为没换完而不打」。
				if bool(ctx["boss_build_unlocked"]) and String(ctx["current_build"]) != BOSS_BUILD:
					return _act(ACT_BUILD, BOSS_BUILD, "站上 boss 格：临阵换成克制 build")
				return _act(ACT_BOSS, SkeletonGameState.BOSS_ENC, "站在 boss 格上（换得了就换，换不了照打）")
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "刷 boss 格那条环（打完已经换回来了）")
			return _act(ACT_MOVE, _other_in_loop(routes["boss"], tile), "在 boss 环上往返（穿起手那套赶路）")
		POLICY_BOSS_NAIVE:
			# **与 `boss_rush` 那一段逐行相同，只删掉了 `ACT_LEARN` 与 `ACT_BUILD` 两条**
			# （连同 `boss_build_unlocked` 与 `current_build` 那两个前置）。
			# ⚠️ **CC1 起紧邻的上一段不再是 `boss_rush`**（`boss_opportunist` 插在两者之间），
			# 故这里点名写 `boss_rush`，别读成「上面那一段」。
			# **刻意不删「打赢一次就收手」以外的任何东西** ——
			# 它照样在 boss 环上刷、照样半血回血、照样顺手搜刮，故两条策略的差**只有换 build 这一件事**。
			#
			# ⚠️ **它照样会捡到秘籍，只是不参悟** —— 这是有意的：`learnable_manuals` 那一栏于是量到
			# 「秘籍到手了没有」这一环，而它与「换没换 build」那一环在本策略上**天然分开**
			# （`boss_rush` 上两者恒同时发生，单看它分不出这两环各卡在哪）。
			if hp * 2 <= hp_max and not meds.is_empty():
				return _act(ACT_CONSUME, String(best_medicine(meds, hp_max - hp)), "半血以下先回血")
			if bool(ctx["can_fight_boss"]) and hp * 2 > hp_max:
				return _act(ACT_BOSS, SkeletonGameState.BOSS_ENC, "站在 boss 格上（不换 build，起手那套直接上）")
			if bool(ctx["can_scavenge_here"]):
				return _act(ACT_SCAVENGE, tile, "刷 boss 格那条环（不参悟）")
			return _act(ACT_MOVE, _other_in_loop(routes["boss"], tile), "在 boss 环上往返（不参悟）")
	return _act(ACT_MOVE, _other_in_loop(routes["farm"], tile), "未知 policy，退化成最近两格往返")


## **哪些 policy 给「永久气血上限」定价**（Y3；`price_cap` 的唯一权威）。
##
## **为什么值得单独写一个函数而不是在分派处敲一个 `true`**：这一位是本棒实验的**自变量** ——
## 「哪条策略看得见上限」这件事必须有一个**可被穷尽检查**的声明点，否则日后有人给 `oracle_rollout`
## 也悄悄打开它，X2/D-17c/Y2 三份留档就在无人表态的情况下失去对照物（同 §10c「声明的穷尽性」那条配方）。
## `test_loop_sim` 有一条门逐条过 `ALL_POLICIES`，要求恰好一条为真。
static func prices_the_cap(policy: String) -> bool:
	return policy == POLICY_ORACLE_THRIFTY


## **决策分派**（`run_policy` 唯一的「选下一步」入口）。四条路各自吃自己那份信息：
##   - 四条老 policy：`read_ctx`（全知的读数 + `routes` 预规划）→ `decide`
##   - `observable_greedy`：**只**吃 `observable_ctx`（世界屏真的渲染的那些字段），**拿不到 `state`/`rng`/`routes`**
##   - `oracle_rollout`：吃 `state` + `rng`（它要预演），走 `decide_oracle`
##   - `oracle_thrifty`（Y3）：**同一个 `decide_oracle`，`price_cap = true`** —— 与上一条只差打分里的一位
##
## **`routes` 为什么不进观察面**：`plan_routes` 是从**全网格摘要**算出来的（含玩家从没去过的 tile 的
## `bandit_activity` 与 `travel_cost`）—— 那是一份玩家在世界屏上看不到的地图。观察面策略只看**当前格的
## 邻接按钮**，与世界屏一模一样。
## ⚠ **W-1（2026-07-31）起这句话有一半过期了**：世界屏的邻接按钮现在**印出了目的地的 `travel_cost`**
## （`路上 N 天`）。故「全网格的 travel_cost 玩家看不到」仍然成立（他只看得见**当前格邻居**那几个），
## 但「travel_cost 整个是暗的」不再成立。**观察面因此又落后了一格**（`observable_neighbors` 的行里
## 没有这个字段）—— 与 Z4 那次「屏开始显示属性、而观察面还写着『屏不显示属性』」是同一种漂移。
## **W-1 刻意没有追平**：给观察面加一个字段会改变 `observable_greedy` 的行为
## （它此刻按感知风险选路，多一个价钱维度就是一个真会改读数的旋钮），
## 那是一次实验设计决定，不是顺手的补丁。已记 STATUS「下次建议」。
static func _decide_for(policy: String, state: Dictionary, rng: RngService,
		item_defs: Dictionary, loot_tables: Dictionary, routes: Dictionary,
		memo: Dictionary, tagged_gear: bool = false, swap_gear: bool = false) -> Dictionary:
	# SE1：所有策略共享同一条“最后机会”温饱纪律。它只读世界屏已经披露的余额与恢复品效果，
	# 且必须发生在各策略自己的动作之前；触底后本函数不会再被 run loop 调用，执行入口也有 total gate。
	var survival_food: String = survival_consumable(state, item_defs)
	if not survival_food.is_empty():
		return _act(ACT_CONSUME, survival_food, "温饱接近触底：在派生终局前使用现有补给")
	if policy == POLICY_OBSERVABLE:
		# ⚠️ **`tagged_gear` / `swap_gear` 都到不了这里，而这不是漏接**：观察面走的是
		# `observable_equippables`，那一份**从来就没有这道过滤器、也从来只填空槽**（见它的函数头
		# 「代价」段）—— 也就是说 `observable_greedy` 在 `tagged_gear` 关着时就已经穿得上镇雷符了，
		# 而它在 `swap_gear` 开着时**仍然不换装**。**两位开关只作用在筛过的那六条策略上。**
		return decide_observable(observable_ctx(state, item_defs))
	if policy == POLICY_ORACLE:
		return decide_oracle(state, rng, item_defs, loot_tables, memo.get("seen", {}),
			false, tagged_gear, swap_gear)
	if policy == POLICY_ORACLE_THRIFTY:
		# **同一个 `decide_oracle`，只把 `price_cap` 打开**（Y3）。两条策略之间没有第二份枚举代码。
		return decide_oracle(state, rng, item_defs, loot_tables, memo.get("seen", {}),
			prices_the_cap(policy), tagged_gear, swap_gear)
	var ctx: Dictionary = read_ctx(state, item_defs, routes, memo, tagged_gear, swap_gear)
	var choice: Dictionary = decide(policy, ctx)
	memo["phase"] = String(ctx["phase"])           # phase 由 decide 的同一份 ctx 推出，回写供下一步读
	return choice


static func _act(action: String, target: String, reason: String) -> Dictionary:
	return {"action": action, "target": target, "reason": reason}


## 纯查询：从真实 authored 效果里挑温饱收益最大的一份；并列沿 `medicine_options` 的 id 顺序。
## 当前余额高于这一口收益时返回空串，避免过早消耗有限库存；余额为 0 时同样返回空串，因为已是终局。
static func survival_consumable(state: Dictionary, item_defs: Dictionary) -> String:
	var balance: int = SkeletonGameState.satiety(state)
	if balance <= 0:
		return ""
	var best_id: String = ""
	var best_gain: int = 0
	for row_v in medicine_options(state, item_defs):
		var row: Dictionary = row_v
		var gain: int = int(row.get("satiety", 0))
		if gain > best_gain:
			best_gain = gain
			best_id = String(row["id"])
	# 一次移动会原子推进目的地的 travel_cost 天；不能只在余额 <= 单份收益时才吃，否则
	# 60 点余额可被一条 3 天路一步打到 0，策略根本拿不到下一次决策机会。
	var summary: Array = world_tile_summary(state)
	var by_id: Dictionary = {}
	for tile_v in summary:
		var tile: Dictionary = tile_v
		by_id[String(tile["id"])] = tile
	var max_days: int = 1
	var here: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	if by_id.has(here):
		for neighbor_v in (by_id[here] as Dictionary).get("neighbors", []):
			var neighbor: String = String(neighbor_v)
			if by_id.has(neighbor):
				max_days = maxi(max_days, int((by_id[neighbor] as Dictionary)["travel_cost"]))
	var last_chance: int = maxi(best_gain, max_days * SkeletonSurvivalTick.SATIETY_DECAY_PER_DAY)
	return best_id if best_gain > 0 and balance <= last_chance else ""


# =================================================================================================
# X2 ①：**观察面**（`observable_greedy`）—— 玩家看得见的信息下能不能避免
# =================================================================================================
#
# ## 「玩家可见」在本文件里的确切定义
#
# **= 世界屏（`world_screen.gd`）此刻真的渲染出来的那些字段**，逐条对得上：
#
# | ctx 键 | 世界屏上的哪一处 |
# |---|---|
# | `tile` | `UI["here"]`「所在：%s（%s）」 |
# | `day` / `hp` / `hp_max` | `UI["day_vitals"]`「第 N 天 · 气血 hp/hp_max」 |
# | `can_act` / `wounded` | 同一行的两档提示（力竭 / 重伤），判据经 `can_act` / `is_wounded`，与屏共用 |
# | `item_total` | `UI["inventory"]` 的物品件数（M3 的货资/余材只影响同源 source 判据，未扩观察面数值键） |
# | `can_scavenge_here` | 「就地搜刮」按钮 enabled 与否（冷却 + authored 掉表或正资源池） |
# | `can_rally` / `rallies_left` | `%Rally`「勉强起身」按钮（X6）：`visible = not can_act` · `disabled = not can_rally` · 文案 `rally_action`「勉强起身（折损 %d 点气血上限 · 含这次还剩 %d 次）」/ `rally_floored`。**Y2 追加** |
# | `medicines` `[{id, heal, count, usable, waste}]` | 服用按钮那**三档**文案的全部输入（`UI["consume_action"]`「服用 %s ×%d（回气血 %d）」/ `consume_waste` 多一格「· 浪费 %d」/ 满血时 `consume_full` 且按钮 disabled）。**X4 起这一行不再手抄，而是 `SkeletonMain._consume_choices` 的投影**（见该函数） |
# | `equippables` `[{id, slot}]` | `UI["equip_action"]`「配上 %s」+ 组标题「<槽>：」（V2 起按槽分组）。**⚠ 陈旧事实已订正**：这一格原写「故没有 `score`（屏不显示属性）」，而 **Z4（2026-07-30）起屏是显示属性的**（`配上 老铁剑 · 攻 24→32 · 速 14→13`），**V2 起还显示词条名**（`· 词条 背水`）。也就是说观察面现在比真玩家看得见的**少**两截：四维净差 + 词条。**这让它更笨而不是更强**（同 `observable_equippables` 那条「筛不掉负收益」的记账），故由它得出的「脚本不好」仍是保守结论；但「屏不显示属性」这句话从 Z4 起就是假的，不该再当理由用。要把这两截接进观察面是另一棒（记 STATUS） |
# | `neighbors` | 邻接按钮 `UI["neighbor"]`「%s（%s · %s · %s）」= 地名 · **脚程「路上 N 天」（W-1）** · 可见度 · **按可见度分档的匪患披露**（D-18）+ **回顾式战绩（P2）**。**⚠ 观察面的行里今天只有后两截**：`travel_cost`（W-1）与战绩（P2）都**没有**接进来，也就是说观察面比真玩家看得见的**少两格**。这让策略更笨而不是更强（同 `equippables` 那一行的记账），故由它得出的「脚本不好」仍是保守结论 —— 但别再把这一行当成「与世界屏一模一样」来引用 |
#
# ## 它靠什么**保证**没偷看（三条，都是机械的）
#
# 1. **`decide_observable` 只吃一个 dict，拿不到 `state`/`rng`/`routes`** —— 「这一步会不会掷出遭遇」
#    需要 `rng`，而它手上没有 `rng`，**物理上算不出来**（同 D-17c 那条「世界流的根必须从 state 取，
#    因为后者能分叉、前者不能」的形状：把不该有的能力从签名里拿掉，比写纪律强）。
# 2. **顶层键白名单 `OBSERVABLE_CTX_KEYS`**（等集，不是子集）—— 任何「多告诉它一点」都表现为多一个键。
# 3. **风险披露走的是世界屏那三个真函数**：`SkeletonGameState.tile_ambush_bp` → `bandit_disclosure`
#    → `bandit_band` / `bandit_percent`，与 `world_screen._bandit_text` **同一条**。`hidden` 档
#    **一个数字键都不产**（不是产 0）。
# 4. **（X4 追加，只覆盖 `medicines` 那一行）渲染比对门**：`test_loop_sim` §10b 把
#    `SkeletonMain.world_context` 产的真 context 挂进**真的世界屏**，读回「服用」按钮的文案，再拿
#    「只剩观察面那几格」的同一份 context 渲染一遍，**两串文案必须逐字相同**（够不够）；反过来
#    **观察面每一格都必须存在某个局面，改它一下屏上的字会跟着变**（多不多）。两条都不点任何字段名 ——
#    「屏读了什么」是从屏那边**跑出来**的，不是抄来的。**它守不到别的行，见下。**
#
# ## 它做不到的隔离（诚实记账，报告里照抄）
#
# `observable_ctx` 自己**是**吃 `state` 的（它得从 state 里把可见的那部分挑出来）—— 也就是说
# 「哪些字段算可见」这件事的权威**在本函数里**，靠上面几条门守着，**不是靠类型系统**。
# 仓库里**没有一个「玩家可见状态」的类型或投影层**：`SkeletonMain.world_context` 下推的是
# 展示结构（含 `state` 整份），屏再自己从 `state` 里取 hp/day/tiles。故「玩家可见信息」在代码里
# **没有一条明确的边界** —— 这本身是 X2 的一个发现，已记 STATUS。
#
# ## Y2（2026-07-30）：**两个面，别再混着说**
#
# X4 那道门守的是「**屏印了什么字**」。X6 漂掉的却是「**屏上多了一颗按得动的按钮**」——
# 而那颗按钮的文案输入（`hp_max` / `can_act`）观察面**早就有了**。也就是说：**任何形式的
# 信息面差分门在结构上都看不见 X6。** 故动作面另有一张自己的声明台账（`SCREEN_ACTION_SIGNALS`）
# 与自己的门（`test_loop_sim` §10c），判据是「屏上按得动的每一颗按钮，都在
# `action_candidates` 里有一行，或者在表里被显式声明为不追平（附理由）」。
#
# **X4 只把 `medicines` 这一行接上了那条边界**（投影 + 渲染比对门）。**其余每一行仍是手抄的**：
#   · `equippables`：观察面**刻意只列空槽**，而屏把「已经穿在身上的同类」也列出来（「同槽换一件」）——
#     这是**行集合**上的差异，不是字段上的，故第 4 条那道门套上去会因为「按钮凭空少了一颗」而红，
#     红的却不是它要守的东西。要把它纳进来，得先决定「换装这条路观察面看不看得见」——那是另一棒。
#   · `tile`/`day`/`hp`/`hp_max`/`can_act`/`wounded`/`item_total`/`can_scavenge_here`：这八格读的是
#     `state` 与 `SkeletonGameState` 的判据（与屏**同源**），但「屏是不是真把它印出来了」仍只有上面
#     那张表在记账，**没有机器在核**。X3→X4 这次漂移就是这类账目烂掉的样子。

## **世界屏读数 → 观察面 ctx**（纯函数；**不收 `rng`，故推不出「这一步会不会遭遇」**）。
## 顶层键必须恰好是 `OBSERVABLE_CTX_KEYS`（门在 `test_loop_sim`）。
static func observable_ctx(state: Dictionary, item_defs: Dictionary) -> Dictionary:
	var tile: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	return {
		"tile": tile,
		"day": int(state.get("current_day", 0)),
		"hp": SkeletonGameState.player_hp(state),
		"hp_max": SkeletonGameState.player_hp_max(state),
		"satiety": SkeletonGameState.satiety(state),
		"can_act": SkeletonGameState.can_act(state),
		"wounded": SkeletonGameState.is_wounded(state),
		"item_total": _item_total(state),
		"can_scavenge_here": SkeletonGameState.can_scavenge(state, tile)
			and SkeletonGameState.has_scavenge_source(state, tile),
		# **Y2：那颗 `%Rally` 按钮的两格**（判据一律去问 `SkeletonGameState`，本文件不复述折损规则 ——
		# 成本口径的唯一权威是它，同展示侧的纪律）。
		"can_rally": SkeletonGameState.can_rally(state),
		"rallies_left": SkeletonGameState.rallies_left(state),
		"medicines": observable_medicines(state, item_defs),
		"equippables": observable_equippables(state, item_defs),
		"neighbors": observable_neighbors(state),
	}


## 服用按钮那一行 —— **不是照着按钮抄一份，而是把屏收到的那一行原样拿过来**（X4，2026-07-29）。
##
## **为什么改**：X2 写这个函数时手抄了两格（`[{id, heal}]`），并在上面那张对照表里写下
## 「**故没有 `count`**（屏不显示瓶数）」给自己背书。X3（`d85a7dc`）把瓶数与「浪费 M」摆上了屏，
## **那句背书当场作废，而 2100 条测试无一表态** —— 于是「只用玩家看得见的信息」这条策略看到的
## 比真人**少**，它那个 17.24% 守着的是一个比真实玩家更瞎的对手。
## 「抄一份给别人看的数据」在本仓已经翻过四次车（D3 截图自拼下推 · D-5 手搓 hp · D-16 harness 自实现
## 循环 · 本次），**故这次不修数值，改成投影**。
##
## **权威 = `SkeletonMain._consume_choices`**：世界屏「服用」按钮那一行的**唯一构造点**
## （`world_context()["consumables"]` 就是它，见 `main.gd` 那一行）。于是 `count` 的权威仍是行囊台账、
## `waste` 的权威仍是 `SkeletonGameState.heal_deltas`（`_heal_waste` 去问它本人，不另写一遍夹取）——
## 本函数一条规则都不复述。**私有 static 是有意够进去的**：同 lab、纯数据、不碰场景树
## （同本文件既有的 `SkeletonMain.consume_deltas`/`world_battle_setup`/`battle_context` 四处）。
##
## 本函数只做两件事：
##   ① `erase(MEDICINE_IDENTITY_PAIR[1])` —— 屏用 `display_name` 指一件东西，观察面用 `id` 指同一件；
##      **这是唯一一处「不追平」，而且是声明式的**（见 `MEDICINE_IDENTITY_PAIR`）。
##   ② `heal > 0` 过滤 —— 「药」在这个游戏里指能回血的东西，判据与屏上 `_has_cure()`/`_cure_count()`
##      同一条。**若将来出现只补内力的丹药，屏上会长出一颗本函数看不见的按钮 → §10b 的门会红**
##      （门按 id 配对，配不上的行整颗消失 → 按钮文案对不上）。那时该重新决定的是策略，不是那道门。
##
## **为什么不走公共的 `world_context`**：那是同一份数据，但它每次还要算 crimes/equip/build/boss/learn
## 五张这里用不到的表，而本函数在 `oracle_rollout` 的**每一步 rollout** 里都会被调到。
## 门那边用的**是** `world_context`（真·屏收到的那一份），故「`_consume_choices` 就是 `consumables`」
## 这件事不靠本段注释保证，是被门跑出来的。
static func observable_medicines(state: Dictionary, item_defs: Dictionary) -> Array:
	var out: Array = []
	for row in SkeletonMain._consume_choices(state, item_defs):
		var r: Dictionary = (row as Dictionary).duplicate()
		if int(r.get("heal", 0)) <= 0 and int(r.get("satiety", 0)) <= 0:
			continue
		r.erase(MEDICINE_IDENTITY_PAIR[1])
		# Main's closed consume DTO carries exact before/after/cap fields for every row,
		# while the legacy medicine copy intentionally keeps its authored gain/waste
		# templates.  The observable verifier must not turn those non-rendered values
		# into policy knowledge. Food copy does render all six, so food keeps them.
		if not bool(r.get("is_food", false)):
			for key in [
				"hp_before", "hp_after", "hp_cap",
				"satiety_before", "satiety_after", "satiety_cap",
			]:
				r.erase(key)
		out.append(r)
	return out


## 配装按钮上看得见的那两格：`[{id, slot}]`（**空槽**才列，按 id 字典序）。**刻意丢掉 `score`**。
##
## **⚠ 原来那句理由是陈旧事实，已订正**：这里原写「世界屏的配装按钮是『配上 %s（%s）』= 名字 + 槽位，
## **属性一个字都不显示**」—— 那在 Z4（2026-07-30）之前是对的。Z4 起按钮写着四维净差
## （`配上 老铁剑 · 攻 24→32 · 速 14→13`），V2 起还写着词条名（`· 词条 背水`）。
## 也就是说 `score` 现在**不是**「屏上没有所以观察面不该有」，而是「观察面还没接上屏上已经有的东西」。
## 保留现状（不接）是本棒的范围决定，不是原理决定：接它要先决定「换装这条路观察面看不看得见」
## （见类注释「它做不到的隔离」那一段的 `equippables` 条目），那是另一棒。**方向仍是保守的**
## （观察面比真玩家知道得少 → 由它得出的「脚本不好」只会低估玩家上限）。
##
## **代价（诚实记账）**：`equippable_options` 会把 `stat_mods` 净和 ≤ 0 的行头筛掉，这里筛不掉 ——
## 观察面策略**可能配上一件不如空着的装备**。这让它**更笨**而不是更强，故由它得出的
## 「脚本不好」那一类是**保守**的（真实的可观察最优只会更好）。
##
## ⚠️ **另一半不对称，方向相反（AJ2 补记）**：本函数**只列空槽**（下面那行 `槽已占 → 跳过`），
## 而 `equippable_options` 在 `--swap-gear` 开着时**换得动**。也就是说观察面在「筛不筛负收益」这一轴上
## 比策略面**宽**、在「换不换装」这一轴上比它**窄** —— **两轴方向相反，故「观察面更笨」这个保守论证
## 只在前一轴上成立**。要给 `observable_greedy` 也接上换装是另一次实验设计决定（会改掉它的全部既有读数），
## 本棒刻意不做，只把这条不对称钉成断言（`test_loop_sim` §7c）。
static func observable_equippables(state: Dictionary, item_defs: Dictionary) -> Array:
	var owned: Dictionary = _owned(state)
	var equipped: Dictionary = _equipped(state)
	var ids: Array = owned.keys()
	ids.sort()
	var out: Array = []
	for k in ids:
		var item_id: String = String(k)
		if int(owned[item_id]) < 1 or not item_defs.has(item_id):
			continue
		var def: LtItemDef = item_defs[item_id]
		if not LtItemDef.EQUIPPABLE_TYPES.has(def.item_type) or def.equip_slot.is_empty():
			continue
		if not String(equipped.get(def.equip_slot, "")).is_empty():
			continue
		out.append({"id": item_id, "slot": def.equip_slot})
	return out


## **当前格的邻接按钮**（`[{id, visibility, disclosure, risk_band?/risk_percent?}]`，按 id 字典序）。
## 逐格对应 `world_screen._refresh_world` 生成的那几颗按钮：地名 · 可见度 · 匪患披露。
##
## **披露档决定产哪个数字键，不产的就是真没有**：
##   `hidden`（unknown）→ 两个都不产 · `band`（rough）→ 只产 `risk_band` · `exact`（known/insight）→ 只产 `risk_percent`。
## 网格装配失败 → 空数组（调用方退化成「原地不动」，报告里零位移一眼看得出，同 `plan_routes` 的处理）。
static func observable_neighbors(state: Dictionary) -> Array:
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid_v == null:
		return []
	var grid: WorldGrid = grid_v
	var here: WorldTileState = SkeletonGameState.find_tile(
		grid, String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE)))
	if here == null:
		return []
	var rows: Array = []
	for nb in grid.neighbors(here.coords[0], here.coords[1]):
		var tile: WorldTileState = nb
		var disclosure: String = SkeletonGameState.bandit_disclosure(tile.visibility)
		var row: Dictionary = {
			"id": tile.id, "visibility": tile.visibility, "disclosure": disclosure,
		}
		var bp: int = SkeletonGameState.tile_ambush_bp(tile)
		match disclosure:
			SkeletonGameState.BANDIT_BAND:
				row["risk_band"] = SkeletonGameState.bandit_band(bp)
			SkeletonGameState.BANDIT_EXACT:
				row["risk_percent"] = SkeletonGameState.bandit_percent(bp)
		rows.append(row)
	rows.sort_custom(func(a, b): return String(a["id"]) < String(b["id"]))
	return rows


## 一行邻居**在玩家眼里**有多危险（0..100）。准数直接用；粗略档按**该档上界**算（保守：档内假设最坏）；
## 一无所知按 `UNKNOWN_RISK_PERCENT` 算。**返回的是感知值，不是世界真值** —— 后者观察面拿不到。
static func perceived_risk_percent(row: Dictionary) -> int:
	if row.has("risk_percent"):
		return int(row["risk_percent"])
	if row.has("risk_band"):
		match String(row["risk_band"]):
			SkeletonGameState.BANDIT_BAND_NONE:
				return 0
			SkeletonGameState.BANDIT_BAND_SPARSE:
				return SkeletonGameState.bandit_percent(SkeletonGameState.BANDIT_SPARSE_MAX_BP)
			SkeletonGameState.BANDIT_BAND_COMMON:
				return SkeletonGameState.bandit_percent(SkeletonGameState.BANDIT_COMMON_MAX_BP)
			_:
				return 100
	return UNKNOWN_RISK_PERCENT


## 邻居里**感知风险最低**的那一格（并列取 id 字典序小者，故确定性）。空表 → 出生格（走不动，会被记账）。
static func safest_neighbor(neighbors: Array) -> String:
	if neighbors.is_empty():
		return SkeletonGameState.WORLD_START_TILE
	var best: Dictionary = neighbors[0]
	for n in neighbors:
		var row: Dictionary = n
		if perceived_risk_percent(row) < perceived_risk_percent(best):
			best = row
	return String(best["id"])


## **观察面策略（`observable_greedy`）：0 步前瞻的规则贪心，纯函数、零 RNG、只吃 `ctx`。**
##
## 与 `greedy_near` 的差别**只有一条**（路线两者都是「走最太平的那个邻居」，实测同一条环），
## 就是**用药纪律**，而这条纪律的两个触发器**都是世界屏上真的印着的字**：
##
##   - 力竭（屏上那句「气血耗尽…」/「死局」）→ **立刻服用回血最多的一瓶**：这是**唯一**能把冻结解开的动作。
##   - 重伤（屏上那句「重伤」，判据 `is_wounded` = hp ≤ 30% 上限，与屏共用）**且有一瓶不浪费的药**
##     （`heal ≤ 缺口`）→ 服用。
##   - 其余一律**存着**。理由也印在屏上：D-13 的死局文案明写「行囊里还有能回血的东西 = 有出路 /
##     一件都没有 = 死局」—— 读过那一屏的玩家有充分理由囤药。
##
## **`greedy_near` 的「不满血就吃」为什么是把药烧掉**：`best_medicine` 在缺口塞不下任何一瓶时
## 会挑**回血最少**的那瓶硬灌（溢出最小 ≠ 不溢出），于是 119/120 这种一点擦伤也要开一瓶。
static func decide_observable(ctx: Dictionary) -> Dictionary:
	var meds: Array = ctx["medicines"]
	var healing: Array = _healing_medicines(meds)
	var gear: Array = ctx["equippables"]
	var hp: int = int(ctx["hp"])
	var hp_max: int = int(ctx["hp_max"])
	var satiety: int = int(ctx["satiety"])
	var food: String = _largest_satiety(meds)
	var food_gain: int = _medicine_effect(meds, food, "satiety")

	# 温饱余额与每一件恢复品的收益都已印在世界屏上。必须在派生终局之前消费；触底后
	# total gate 会把同一个动作拒绝。以「余额不高于这一口能补回的量」作为可观察、整数的最后机会线。
	if satiety > 0 and food_gain > 0 and satiety <= food_gain:
		return _act(ACT_CONSUME, food, "温饱接近触底：在本局终止前服用屏上可见的补给")

	if not gear.is_empty():
		return _act(ACT_EQUIP, String((gear[0] as Dictionary)["id"]), "空槽配上（屏上看得见的只有名字与槽位）")

	if not bool(ctx["can_act"]):
		if healing.is_empty():
			# **Y2：屏上那四档，这里对得上四档。** X6 之后「倒下 + 无药」不再等于死局 ——
			# 世界屏在这一档印的是 `hp_spent_rally_only`（「唯有勉强起身」）并摆出一颗按得动的按钮。
			# 起身付的是**永久**上限，故它排在服药之后：有药时喝药严格更省（见下一行的分支）。
			if bool(ctx.get("can_rally", false)):
				return _act(ACT_RALLY, "",
					"力竭且行囊无药：屏上唯一按得动的是「勉强起身」（含这次还剩 %d 次）" % [
						int(ctx.get("rallies_left", 0))])
			# 屏上那句真「死局」（无药**且**起不来了）。没有任何能解冻的动作 ——
			# 照实发出被挡的那一步，由执行侧记账成死锁。
			return _act(ACT_MOVE, safest_neighbor(ctx["neighbors"]),
				"力竭、行囊无药、上限也折到底了：屏上写的是死局")
		return _act(ACT_CONSUME, _largest_heal(healing), "力竭：服药是最省的解冻动作（起身要付永久上限）")

	if bool(ctx["wounded"]):
		var fit: String = _fitting_medicine(healing, hp_max - hp)
		if not fit.is_empty():
			return _act(ACT_CONSUME, fit, "屏上显示重伤，且有一瓶不浪费的药")

	if bool(ctx["can_scavenge_here"]):
		return _act(ACT_SCAVENGE, String(ctx["tile"]), "此地今日未搜")
	return _act(ACT_MOVE, safest_neighbor(ctx["neighbors"]),
		"走匪患披露最低的那个邻居（感知风险 %d%%）" % [
			perceived_risk_percent(_row_by_id(ctx["neighbors"], safest_neighbor(ctx["neighbors"])))])


## `[{id, heal}]` 里回血最多的一瓶（并列取 id 字典序小者 —— 入参已排序，故取先出现的）。空表 → 空串。
static func _largest_heal(meds: Array) -> String:
	var best_id: String = ""
	var best_heal: int = 0
	for m in meds:
		var med: Dictionary = m
		if int(med["heal"]) > best_heal:
			best_heal = int(med["heal"])
			best_id = String(med["id"])
	return best_id


## `[{id, satiety}]` 里温饱收益最大的一份（并列取 id 字典序小者）。只回血的药不会被误选。
static func _largest_satiety(meds: Array) -> String:
	var best_id: String = ""
	var best_gain: int = 0
	for m in meds:
		var med: Dictionary = m
		if int(med.get("satiety", 0)) > best_gain:
			best_gain = int(med["satiety"])
			best_id = String(med["id"])
	return best_id


static func _medicine_effect(meds: Array, id: String, key: String) -> int:
	for m in meds:
		var med: Dictionary = m
		if String(med.get("id", "")) == id:
			return int(med.get(key, 0))
	return 0


static func _healing_medicines(meds: Array) -> Array:
	var out: Array = []
	for row_v in meds:
		var row: Dictionary = row_v
		if int(row.get("heal", 0)) > 0:
			out.append(row)
	return out


## 缺口塞得下（`heal <= deficit`）的里面回血最多的那瓶；**一瓶都塞不下 → 空串**（= 别喝，存着）。
## 这正是它与 `best_medicine` 的分水岭：后者塞不下时会挑最小的硬灌。
static func _fitting_medicine(meds: Array, deficit: int) -> String:
	var best_id: String = ""
	var best_heal: int = -1
	for m in meds:
		var med: Dictionary = m
		var heal: int = int(med["heal"])
		if heal <= 0:
			continue
		if heal <= deficit and heal > best_heal:
			best_heal = heal
			best_id = String(med["id"])
	return best_id


static func _row_by_id(rows: Array, id: String) -> Dictionary:
	for r in rows:
		if String((r as Dictionary)["id"]) == id:
			return r
	return {}


# =================================================================================================
# X2 ②：**1 层枚举 + 定策略 rollout**（`oracle_rollout`）—— 事后诸葛亮能不能避免
# =================================================================================================
#
# ## 它凭什么算「事后诸葛亮」
#
# 世界是确定性的：给定 state + `RngService` 的游标，下一步的结果**可以先跑一遍看**。
# `RngService.snapshot_cursors()` / `restore_cursors()` 让这件事可以做得干净 ——
# **预演走的是与真跑完全同一条 `_execute`**（同一批真实入口），看完把游标拨回去，再真跑一次。
# 于是「预演的结果」与「真跑的结果」逐位相同，**不是两份实现**。
#
# ## 它到底做了什么（一句话）
#
# **枚举 1 层，评估靠 rollout**：此刻每个**能按**的动作各真按一遍（`ORACLE_LOOKAHEAD_STEPS` = 1 层），
# 再从各自的结果起用 `observable_greedy` 往下**真跑 `ORACLE_ROLLOUT_DAYS` 天**，比哪条路活得好。
#
# ## ⚠️ 它**不是**最优策略，四条限制必须写清楚
#
# 1. **只枚举 1 层**：第二步之后由 rollout 那条固定策略接管，故它看不见「先改练再打」这种两步配合。
# 2. **rollout 那条策略是 `observable_greedy`**，它自己也不是最优的 —— 前瞻的评估精度被它封顶。
# 3. **看不见「准备动作」的长线价值**：参悟/改练的收益要跨过 rollout 地平线才显现，
#    在打分里它们多半只表现为「少一件物品」。
# 4. **打分函数是我定的**（见 `oracle_score`），不是从游戏目标推出来的。换一个打分就是另一条策略。
#
# **故它不是上界。** 实测 29 条 run seed 里有 **2 条**（seed 57 / 162）它死了而
# **信息严格更少**的 `observable_greedy` 活满 60 天 —— 所以三分类的判据是
# **「跑过的策略里有没有一条活下来」取上确界**，而不是「问前瞻一个人」（见 `classify_death` 的 ⚠️）。

## 让**全部**命名流先实例化一次，好让 `snapshot_cursors()` 盖得住它们。
##
## **为什么非做不可**：`snapshot_cursors` 只快照**已实例化**的流。若某条流是在预演途中第一次被取用
## （例如这一步才第一次搜刮 → `loot` 流），它就不在快照里，`restore_cursors` 也就拨不回去 ——
## 预演会把它**永久推进**，而这条泄漏在行为上完全看不出来（照样出数、照样双跑一致，因为两次跑法相同）。
## 实例化本身**不消费任何随机**（`RngService.stream` 只按 `世界种子 + 流名` 派生），故这一步对既有
## policy 的序列是恒等的。同 `SkeletonGameState.scavenge` 里那行「先实例化，快照才盖得住 loot 流」。
static func ensure_streams(rng: RngService) -> void:
	if rng == null:
		return
	for name in RngService.STREAM_NAMES:
		rng.stream(String(name))


## **预演一步**：真跑 `_execute`，读完结果把 RNG 游标拨回去、把 state 丢掉。
## 返回 `{state, note, changed}`。**副作用只剩零** —— acc 用一份一次性的，state 是 Reducer 产的新 dict。
static func preview(choice: Dictionary, state: Dictionary, rng: RngService,
		item_defs: Dictionary, loot_tables: Dictionary) -> Dictionary:
	ensure_streams(rng)
	var snapshot: Dictionary = rng.snapshot_cursors()
	var throwaway: Dictionary = _new_accumulators(state)
	var out: Dictionary = _execute(choice, state, rng, item_defs, loot_tables, throwaway)
	rng.restore_cursors(snapshot)
	var next: Dictionary = out["state"]
	return {
		"state": next, "note": String(out["note"]),
		"changed": StateHash.of(next) != StateHash.of(state),
	}


## **此刻游戏真的给得出的那些动作**（`[{action, target, reason, available, blocked_by}]`，确定性排序）。
##
## `available` 用的是**世界屏给按钮算 `disabled` 的那同一批公开判据**（`can_act` / `can_scavenge` /
## `has_scavenge_source` /
## `can_fight_boss` / 持有数 ≥1 / 已解锁）—— 一颗 disabled 的按钮不是「可用动作」。
## **不把被挡的动作真调一遍**：那些入口在前置不成立时是 fail-loud（`push_error`），调它只会往日志里
## 灌噪声，而「它到底挡不挡」由 `test_game_state`/`test_skeleton_main` 那批门负责，不由本 harness 重测。
static func action_candidates(state: Dictionary, item_defs: Dictionary,
		tagged_gear: bool = false, swap_gear: bool = false) -> Array:
	var out: Array = []
	var tile: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var able: bool = SkeletonGameState.can_act(state)
	var terminal: bool = SkeletonGameState.is_run_terminal(state)

	for g in equippable_options(state, item_defs, tagged_gear, swap_gear):
		var row: Dictionary = g
		out.append(_cand(ACT_EQUIP, String(row["id"]),
			"空槽可配" if String(row.get("replaces", "")).is_empty() else "同槽可换",
			not terminal, "本局已终止"))
	for m in medicine_options(state, item_defs):
		var med: Dictionary = m
		var item: LtItemDef = item_defs[String(med["id"])]
		var usable: bool = not SkeletonGameState.consume_effect_deltas(state, item.consume_effects).is_empty()
		out.append(_cand(ACT_CONSUME, String(med["id"]), "行囊里的恢复品",
			usable, "本局已终止 / 全部恢复维度已满"))
	for manual in learnable_manuals(state, item_defs):
		out.append(_cand(ACT_LEARN, String(manual), "能解锁 build 的秘籍", not terminal, "本局已终止"))
	for b in SkeletonGameState.BUILD_CHOICES:
		var build_id: String = String(b)
		if build_id == SkeletonGameState.current_loadout_id(state):
			continue
		out.append(_cand(ACT_BUILD, build_id, "改练",
			not terminal and SkeletonGameState.is_build_unlocked(state, build_id),
			"本局已终止" if terminal else "该 build 未解锁"))
	var can_scav: bool = SkeletonGameState.can_scavenge(state, tile) \
		and SkeletonGameState.has_scavenge_source(state, tile)
	out.append(_cand(ACT_SCAVENGE, tile, "就地搜刮", able and can_scav,
		"力竭" if not able else "今日已搜过 / 此地无可搜来源"))
	if SkeletonGameState.can_fight_boss(state):
		out.append(_cand(ACT_BOSS, SkeletonGameState.BOSS_ENC, "挑战强敌", able, "力竭"))
	for n in observable_neighbors(state):
		var target_id := String((n as Dictionary)["id"])
		# The product refuses a route whose authoritative TravelOffer reaches the
		# satiety terminal. The autonomous surface consumes that same offer instead
		# of treating every can_act neighbor as executable and diverging from the UI.
		var offer: Dictionary = SkeletonGameState.travel_offer(state, target_id)
		var offer_valid: bool = SkeletonGameState.is_valid_travel_offer(
			offer, tile, target_id)
		var terminal_on_arrival: bool = offer_valid and bool(offer["terminal_on_arrival"])
		out.append(_cand(ACT_MOVE, target_id, "出行",
			able and offer_valid and not terminal_on_arrival,
			"力竭" if not able else (
				"抵达即断粮终局" if terminal_on_arrival else "出行报价不可用")))
	# **Y2：「勉强起身」（X6）—— 逐条对着世界屏那颗 `%Rally` 按钮的两个属性。**
	#   · **只在倒下时列出**：屏上它 `visible = not can_act`（站得起来的人根本看不到这颗按钮）——
	#     这与本函数其它几组「永远列出、按不动就 available=false」的处理不同，因为屏那侧就是不同的。
	#   · **可用性 = `can_rally`**：屏那侧 `disabled = not can_rally`，同一个判据，不各写一遍。
	# **它必须在这里而不是只在某条策略里**：`dead_end_sweep` / `has_available_action` / `rollout` /
	# `oracle_rollout` 全部读本函数 —— X6 之后那份「一个动作都改不动」的读数错就错在这一行不存在。
	if not able:
		out.append(_cand(ACT_RALLY, "", "勉强起身", SkeletonGameState.can_rally(state),
			"气血上限已折到底（还剩 %d 次）" % [SkeletonGameState.rallies_left(state)]))
	return out


static func _cand(action: String, target: String, reason: String, available: bool,
		blocked_by: String) -> Dictionary:
	return {"action": action, "target": target, "reason": reason,
		"available": available, "blocked_by": "" if available else blocked_by}


## **1 层枚举 + 定策略 rollout**：把此刻**可用**的动作各真按一遍、各跑一条 rollout，按 `oracle_score` 挑最好的。
## 并列时按 `(action, target)` 字典序 —— 全确定性。
## 一个可用动作都没有（真死局）→ 发出「走最太平的邻居」那一步，由执行侧记账成死锁（同观察面的处理）。
##
## **`ORACLE_LOOKAHEAD_STEPS` 真的接在这里**：把它调成 0，下面就**不预演**、改为对**当前**局面打分 ——
## 于是每个候选拿到同一个分、全部并列，退化成「按字典序挑第一个能按的按钮」。
## 这条退化路径是**变异钉②**的靶子：`test_loop_sim` 里有一条**行为**断言（真 `new_game` 上前瞻必选搜刮、
## 零前瞻必选出行）钉着它，不是只钉那个常量本身 —— 常量断言拦得住手改常量，拦不住「把预演悄悄删掉」。
##
## **`seen` = 本局已经出现过的 `StateHash` 集合（环路闸）**。判据：**不许把局面绕回本局出现过的样子。**
##
## **它为什么非有不可（实测，不是设计时想到的）**：首版没有它，29 条 seed 里 **5 条**撞上
## `step_budget_exhausted` —— seed 134 实测 480 步只推进到**第 8 天**，其中 471 步是
## `build A → build B → build A → …` 的**无限对倒**。病根在打分的最后一位：改练**不推进天数**，
## 而 rollout 从 A 和从 B 出发读数完全相同（rollout 那条策略根本不改练），于是
## ①~⑥ 全平、⑦「这一步花了几天」把 0 天的改练顶到第一 —— **一个零代价的空转永远赢过一个要付天数的实事**。
## 环路闸把「绕回去」这条路堵死，对倒于是最多走一轮（N 套 build 走一圈就回到起点，回不去了）。
##
## **全部候选都被闸掉时放行**（`fallback`）：宁可走回头路也不要凭空造一个「无路可走」——
## 那会让 harness 自己制造死锁，而死锁计数正是本 harness 的头号读数。
##
## **`price_cap`（Y3）**：`true` 时打分多一位「永久气血上限」（见 `oracle_score`）。**除这一位以外
## 本函数与两条策略共用的每一行代码都相同** —— 枚举、环路闸、rollout、并列定序、fallback 一字不改。
## 这是「两条策略只差一位打分」这个受控对照的实现形式：**没有第二份枚举逻辑可以偷偷漂掉。**
static func decide_oracle(state: Dictionary, rng: RngService, item_defs: Dictionary,
		loot_tables: Dictionary, seen: Dictionary = {}, price_cap: bool = false,
		tagged_gear: bool = false, swap_gear: bool = false) -> Dictionary:
	var day_before: int = int(state.get("current_day", 0))
	var here: String = StateHash.of(state)
	var best: Dictionary = {}
	var best_score: Array = []
	var fallback: Dictionary = {}
	var fallback_score: Array = []
	for c in action_candidates(state, item_defs, tagged_gear, swap_gear):
		var cand: Dictionary = c
		if not bool(cand["available"]):
			continue
		var score: Array = oracle_score(state, true, item_defs, day_before, {}, price_cap)
		var revisits: bool = false
		if ORACLE_LOOKAHEAD_STEPS > 0:
			ensure_streams(rng)
			var snapshot: Dictionary = rng.snapshot_cursors()
			var throwaway: Dictionary = _new_accumulators(state)
			var stepped: Dictionary = _execute(cand, state, rng, item_defs, loot_tables, throwaway)
			var next: Dictionary = stepped["state"]
			var after: String = StateHash.of(next)
			var changed: bool = after != here
			revisits = seen.has(after)
			var future: Dictionary = rollout(next, rng, item_defs, loot_tables,
					ORACLE_ROLLOUT_DAYS, tagged_gear, swap_gear)
			rng.restore_cursors(snapshot)
			score = oracle_score(next, changed, item_defs, day_before, future, price_cap)
		if fallback.is_empty() or _score_beats(score, fallback_score, cand, fallback):
			fallback = cand
			fallback_score = score
		if revisits:
			continue
		if best.is_empty() or _score_beats(score, best_score, cand, best):
			best = cand
			best_score = score
	if best.is_empty():
		if fallback.is_empty():
			return _act(ACT_MOVE, safest_neighbor(observable_neighbors(state)),
				"无任何可用动作（%d 层枚举也没得选）" % [ORACLE_LOOKAHEAD_STEPS])
		return _act(String(fallback["action"]), String(fallback["target"]),
			"每条路都绕回旧局面，放行最好的那条（%s）" % [_score_str(fallback_score)])
	return _act(String(best["action"]), String(best["target"]),
		"按一遍 + %d 天 rollout：读数最好（%s）" % [ORACLE_ROLLOUT_DAYS, _score_str(best_score)])


## **定策略 rollout**：从 `state` 起，用 `decide_observable` **真跑**最多 `horizon_days` 个游戏日，
## 报回「活下来没有 / 推进了几天 / 终局的血+药 / 终局件数」。
##
## **rollout 里跑的是真实入口**（同 `_execute`，一条规则也不自己算）—— 它是**同一个游戏**往下走，
## 不是一份估值函数。调用方负责 RNG 游标的快照/恢复（`decide_oracle` 在外层一次性做）。
##
## **撞上「一个能按的动作都没有」立刻判死**（不去真按那些被 disabled 的按钮）：既是 D-13 死局的判据，
## 也免得 rollout 往 stderr 灌满 fail-loud（一次决策要跑好几条 rollout）。
static func rollout(state: Dictionary, rng: RngService, item_defs: Dictionary,
		loot_tables: Dictionary, horizon_days: int, tagged_gear: bool = false,
		swap_gear: bool = false) -> Dictionary:
	var work: Dictionary = state
	var start_day: int = int(state.get("current_day", 0))
	var budget: int = maxi(horizon_days * STEPS_PER_DAY_BUDGET, STEPS_PER_DAY_BUDGET)
	var survived: bool = true
	var stall: int = 0
	var steps: int = 0
	while int(work.get("current_day", 0)) - start_day < horizon_days:
		if steps >= budget:
			break
		steps += 1
		if not has_available_action(work, item_defs, tagged_gear, swap_gear):
			survived = false
			break
		var before: String = StateHash.of(work)
		var acc: Dictionary = _new_accumulators(work)
		var out: Dictionary = _execute(decide_observable(observable_ctx(work, item_defs)),
			work, rng, item_defs, loot_tables, acc)
		work = out["state"]
		if StateHash.of(work) == before:
			stall += 1
			if stall >= STALL_LIMIT:
				survived = false
				break
		else:
			stall = 0
	var stock: Dictionary = _medicine_stock(work, item_defs)
	return {
		"survived": survived,
		"days_advanced": int(work.get("current_day", 0)) - start_day,
		"hp_stock": SkeletonGameState.player_hp(work) + int(stock["heal_total"]),
		# **Y3：rollout 终局的永久气血上限。** 它是 `oracle_thrifty` 那一位的量（见 `oracle_score`）。
		# **为什么必须是「rollout 终局」而不是「这一步之后」**：农场循环里花掉上限的不是被评估的那一步
		# （在 hp=1 上出行不折上限），而是**紧接着的那次起身** —— 而那次起身发生在 rollout 里。
		# 只给这一步的上限定价 = 那条策略仍然看不见农场的租金，实验会假绿成「定了价也照走」。
		"hp_max": SkeletonGameState.player_hp_max(work),
		"items": _item_total(work),
		"steps": steps,
	}


## 此刻**有没有任何一个按得动的动作**（= `action_candidates` 里 `available` 的那些）。
## 这就是 D-13 死局的判据：一个都没有 = 世界屏上每一颗按钮都是灰的。
static func has_available_action(state: Dictionary, item_defs: Dictionary,
		tagged_gear: bool = false, swap_gear: bool = false) -> bool:
	for c in action_candidates(state, item_defs, tagged_gear, swap_gear):
		if bool((c as Dictionary)["available"]):
			return true
	return false


## **一个候选动作值多少**（越大越好，逐位比较；全整数，硬约束 #3）。
## `future` = 从这一步的结果起跑的那条 rollout 的读数（`{}` = 没跑 rollout，退化成只看这一步）。
##
## | 位 | 量 | 为什么是它 |
## |---|---|---|
## | ① | rollout 里**活下来了没有**（1/0） | **这一位就是「事后诸葛亮能不能避免」那句话本身** |
## | ② | rollout 推进了几天 | 没活下来时，活得越久越好（把「早死」与「晚死」分开） |
## | ③ | 走完这一步之后的存活档：2 = 还能行动 · 1 = 力竭但有药 · 0 = 死局 | 立刻死的那一步先淘汰掉 |
## | ④ | 这一步有没有改变状态（1/0） | 不改变状态的一步会被 `STALL_LIMIT` 判死锁 —— 原地不动不是出路 |
## | ⑤ | rollout 终局的**气血 + 回血库存**（无 rollout 时取这一步之后的） | 把「一瓶药」记成「存起来的血」 |
## | ⑥ | rollout 终局的行囊件数 | 产出 |
## | ⑦ | **这一步推进了几天（取负 = 越少越好）** | 同样的结果花更少的时间 |
##
## **⑦ 为什么不是「天数越多越好」（首版就是那样，实测是个坑）**：`--days` 是**地平线**不是**目标**，
## 于是「天数越多越好」会让它去挑 `travel_cost` 更大的那一格 —— seed 57 实测它因此从
## 「镇 ↔ 竹林道」那条只有一格会掷骰的安全环，漂到破庙/黑风寨那半张图上，每走一步都掷一次骰。
## **一个把地平线当成得分的策略，会为了跑得快而多挨打。**
##
## ## Y3：`price_cap` —— **紧跟①**插一位「永久气血上限」（只有 `oracle_thrifty` 打开它）
##
## **`price_cap == false` 时本函数逐位与 Y2 完全相同**（七位、同序、同值）——
## 这是 `oracle_rollout` 的全部读数在 X2/D-17c/Y2 三份留档上仍可复现的前提，不是可选的礼貌。
## （Y3 实测核过：加完这一位之后重跑，**六条旧 policy 的每一格逐位等于 Y2**，含 `final_hash`。）
##
## **打开时插一位 `future.hp_max`（rollout 终局的永久上限，越大越好），位置 = ①之后、②之前。**
##   · **仍在①之后**：一条为了省上限而去死的策略不叫「惜命」，叫自杀 —— 要检验的命题是
##     「那条循环还占不占优」，不是「有没有一条更怯的策略」。故「活过 rollout」压倒一切。
##   · **必须在②之前，而这一格是本棒最贵的一课**：气血上限是全项目**唯一没有任何恢复/成长通道**
##     的资源（`PLAYER_HP_MAX_KEY` 那段警告钉着两条减路都只减不增），而 hp、药、物品**都会再生**。
##     而②「rollout 推进了几天」**是地平线的产物、上界恒为 `ORACLE_ROLLOUT_DAYS` = 12**，
##     它与①几乎携带同一件事（活到头 ⟺ 推满 12 天）。
##
## ## ⚠️ **这一位排在②之前还是之后，会把本棒的结论整个翻过来 —— 实测，别照直觉改**
##
## 首版把它插在②之后（也就是让「rollout 多推一天」压过「永久上限少折 24 点」），
## 同一段 29 条 run seed 实测：`free_production` **23/29** · 上限折损合计 **2520** · 起身合计 **105**
## —— **与完全不给上限定价的 `oracle_rollout`（20/29 · 2664 · 111）几乎一模一样**，
## 于是差点写下「那条循环对任何目标函数都好走」这个结论。
## 只把这一位往上挪一格（= 本版），同样 29 条：`free_production` **3/29** · 折损合计 **192** ·
## 起身合计 **8**，而**行囊件数合计从 1128 涨到 1223、死锁从 1 条变 0 条**。
## **读法**：那条循环不是占优，它是「被一个 12 天地平线的副产品压住了一份永久资源」时才被选中的。
## 留档与逐格读数见 `reports/y3_cheapest_tier_is_not_dominant.md`。
##
## **缺省值的选法（这一格容易写成假绿）**：没跑 rollout 时退回**当前 state 的**上限。
## 于是 `ORACLE_LOOKAHEAD_STEPS = 0` 那条退化路径上，八位仍然全部并列 ——
## 与 Y2 的七位版行为一致（退化成字典序挑第一个），不会因为多一位而偷偷变成另一条策略。
static func oracle_score(state: Dictionary, changed: bool, item_defs: Dictionary,
		day_before: int, future: Dictionary, price_cap: bool = false) -> Array:
	var stock: Dictionary = _medicine_stock(state, item_defs)
	var alive: int = 0
	if SkeletonGameState.can_act(state):
		alive = 2
	elif int(stock["count"]) > 0:
		alive = 1
	var here_stock: int = SkeletonGameState.player_hp(state) + int(stock["heal_total"])
	var out: Array = [
		1 if bool(future.get("survived", true)) else 0,
	]
	if price_cap:
		out.append(int(future.get("hp_max", SkeletonGameState.player_hp_max(state))))
	out.append_array([
		int(future.get("days_advanced", 0)),
		alive,
		1 if changed else 0,
		int(future.get("hp_stock", here_stock)),
		int(future.get("items", _item_total(state))),
		-(int(state.get("current_day", 0)) - day_before),
	])
	return out


## `a` 是否严格优于 `b`（逐位比较；全平时按 `(action, target)` 字典序定序，故并列也确定）。
static func _score_beats(a: Array, b: Array, cand_a: Dictionary, cand_b: Dictionary) -> bool:
	for i in mini(a.size(), b.size()):
		if int(a[i]) != int(b[i]):
			return int(a[i]) > int(b[i])
	if String(cand_a["action"]) != String(cand_b["action"]):
		return String(cand_a["action"]) < String(cand_b["action"])
	return String(cand_a["target"]) < String(cand_b["target"])


## **位数即口径**（Y3）：七位 = `oracle_rollout`；八位 = `oracle_thrifty`（②之后插了「上限」那一位）。
## 末位恒是「这一步花了几天」的**负分**，故显示时取负还原成正数。
## **标签表按位数选，不写死索引** —— 首版写死的 `score[6]` 在多出一位时会把「件数」印成「耗日」，
## 而逐步日志是本 harness 唯一的人读接口，印错一个字段名就是 X5 那一整组「陈旧事实」的形状。
static func _score_str(score: Array) -> String:
	var names: PackedStringArray = PackedStringArray(
		["活过rollout", "上限", "撑天", "存活档", "变", "血+药", "件"] if score.size() >= 8
		else ["活过rollout", "撑天", "存活档", "变", "血+药", "件"])
	var parts: PackedStringArray = PackedStringArray()
	for i in mini(names.size(), maxi(score.size() - 1, 0)):
		parts.append("%s%d" % [names[i], int(score[i])])
	if not score.is_empty():
		parts.append("耗日%d" % [-int(score[score.size() - 1])])
	return "·".join(parts)


# =================================================================================================
# X2 ③：**死局清扫**（`dead_end_sweep`）与**三分类**
# =================================================================================================

## 卡死的那一刻，**把游戏此刻给得出的每一个动作都过一遍**，问一句：有没有任何一个能改变一位状态？
##
## **这是「真的缺终局语义」那一类的判据**，也是它与「内容太难」的分水岭：
##   - 有任何一个动作能改变状态 → 出路**存在**，是这条策略没去按 → 归「内容太难 / 策略问题」；
##   - **一个都没有** → 规则本身此刻不提供任何出路 → **这才是 A/B/C（气血归零之后该发生什么）的证据**。
##
## 被前置挡住的动作（disabled 的按钮）如实列进 `blocked`，**不真调**（见 `action_candidates`）。
##
## ## Y2：**四档 `tier`**（X6 之后「倒下」不再只有两种处境，见 `SWEEP_*` 那组常量）
##
## `no_out` 一个布尔已经不够用了 —— Y2 实测（`new_game(43)` 把 hp 写成 0）X6 之前的这个函数把一份
## **`rallies_left = 4`** 的存档报成 `offered=5 · executable=0 · no_out=true`，也就是把「还能倒下四次」
## 说成「规则此刻不提供任何出路」。修法**不是**在这里加一条 `if can_rally`，而是让
## `action_candidates` 认得那颗按钮（`no_out` 于是自己就对了）；`tier` 是**给报告读的分档**，
## 它与 `no_out` **互为校验**：`tier != SWEEP_DEAD_END` 而 `no_out` 为真 = 有一条出路清扫没走到
## （`test_loop_sim` §12 有一条断言钉着这个蕴含）。
##
## **两个布尔的权威都在别处**：`can_rally` 去问 `SkeletonGameState`；「有没有药」用
## `observable_medicines`（世界屏 `_has_cure()` 读的是同一份 `_consume_choices` 投影，判据同为 `heal > 0`）。
static func dead_end_sweep(state: Dictionary, rng: RngService, item_defs: Dictionary,
		loot_tables: Dictionary, tagged_gear: bool = false, swap_gear: bool = false) -> Dictionary:
	var cands: Array = action_candidates(state, item_defs, tagged_gear, swap_gear)
	var changed_actions: Array = []
	var blocked: Array = []
	var executed: int = 0
	for c in cands:
		var cand: Dictionary = c
		var label: String = "%s:%s" % [String(cand["action"]), String(cand["target"])]
		if not bool(cand["available"]):
			blocked.append("%s（%s）" % [label, String(cand["blocked_by"])])
			continue
		executed += 1
		if bool(preview(cand, state, rng, item_defs, loot_tables)["changed"]):
			changed_actions.append(label)
	var standing: bool = SkeletonGameState.can_act(state)
	var has_cure: bool = not _healing_medicines(observable_medicines(state, item_defs)).is_empty()
	var can_rally: bool = SkeletonGameState.can_rally(state)
	var tier: String = SWEEP_DEAD_END
	if standing:
		tier = SWEEP_STANDING
	elif has_cure:
		tier = SWEEP_HAS_CURE
	elif can_rally:
		tier = SWEEP_CAN_RALLY
	return {
		"offered": cands.size(), "executable": executed,
		"blocked": blocked, "changed_actions": changed_actions,
		"any_changed": not changed_actions.is_empty(),
		# **`no_out` 就是「全部死光之后仍无出路」那一行的机械落地。**
		"no_out": changed_actions.is_empty(),
		# Y2：四档 + 两个原始布尔（分档是派生的，**两个布尔照实报**，好让报告不必反推）。
		"tier": tier, "has_cure": has_cure, "can_rally": can_rally,
		"rallies_left": SkeletonGameState.rallies_left(state),
	}


## **三分类**（外部评审第四轮 §④ 那张表）。四个入参都是**这一条 run seed 上**的读数：
##
## | 判据（**从上往下第一条命中的算数**）| 分类 | 意味着 |
## |---|---|---|
## | `greedy_near` 没死 | `no_death` | 不在这次分解的范围里 |
## | **观察面活下来了** | `script_too_dumb` | **不是真发现** —— 只看世界屏就躲得过，是那条写死的脚本笨 |
## | 观察面死、前瞻活 | `information_gap` | 玩家有能力但看不见 → 补 UI/情报 |
## | 两条**都死**，但死局清扫**找得到**能改变状态的动作 | `content_too_hard` | 规则给了出路，是难度/内容问题 |
## | 两条**都死**，且清扫**一个动作都改不动** | `endgame_semantics_missing` | **这才是 A/B/C 的证据** |
##
## ⚠️ **顺序是「观察面优先」而不是「前瞻优先」，这一条是实测改的**：首版先问前瞻，于是 seed 176
## （观察面活满 60 天 · 前瞻第 18 天卡死）被判成了 `endgame_semantics_missing` ——
## **一个只看屏就活下来的局面，被记成了「无论如何都没有出路」**。病根是把 `oracle_rollout` 当上界用，
## 而它**不是**上界（1 层枚举 + 定策略 rollout，会比一条更笨但更稳的策略死得早 —— 实测 29 条里有 2 条如此）。
## 正确的判据是**在跑过的这些策略上取上确界**：只要观察面活了，这次死亡就是可避免的，
## 而且是**只用玩家看得见的信息**就可避免 —— 那是最强的结论，不该被前瞻的失手盖掉。
##
## ⚠️ **也别把中间两行调换**：把「两条都死」归成「信息不够」等于把内容/终局的账记到 UI 头上，
## 会让下一棒去做一件不解决问题的事。`test_loop_sim` 里那组用例的期望值**两两不同**，钉的就是这张表本身。
static func classify_death(greedy_dead: bool, observable_dead: bool, oracle_dead: bool,
		oracle_no_out: bool) -> String:
	if not greedy_dead:
		return DEATH_CLASS_NONE
	if not observable_dead:
		return DEATH_CLASS_SCRIPT
	if not oracle_dead:
		return DEATH_CLASS_INFO
	return DEATH_CLASS_ENDGAME if oracle_no_out else DEATH_CLASS_CONTENT


## 三条 policy 的扫描结果 → **逐 run seed 的三分类**（纯函数，可单测）。
## 三条里缺任何一条 → `{"available": false}`（不拿两条凑一个三分类）。
static func triage(scans: Dictionary) -> Dictionary:
	for p in TRIAGE_POLICIES:
		if not scans.has(String(p)):
			return {"available": false, "reason": "缺 policy '%s'（三分类要 %s 三条齐跑）" % [
				String(p), ", ".join(TRIAGE_POLICIES)]}
	var by_seed: Dictionary = {}
	for p in TRIAGE_POLICIES:
		for r in ((scans[String(p)] as Dictionary)["runs"] as Array):
			var row: Dictionary = r
			var s: int = int(row["run_seed"])
			if not by_seed.has(s):
				by_seed[s] = {}
			(by_seed[s] as Dictionary)[String(p)] = row
	var seeds: Array = by_seed.keys()
	seeds.sort()
	var rows: Array = []
	var counts: Dictionary = {}
	for s in seeds:
		var trio: Dictionary = by_seed[s]
		if trio.size() < TRIAGE_POLICIES.size():
			continue
		var g: Dictionary = trio["greedy_near"]
		var o: Dictionary = trio[POLICY_OBSERVABLE]
		var k: Dictionary = trio[POLICY_ORACLE]
		var label: String = classify_death(
			String(g["absorbing"]) == "deadlock",
			String(o["absorbing"]) == "deadlock",
			String(k["absorbing"]) == "deadlock",
			bool(k.get("no_out", false)))
		counts[label] = int(counts.get(label, 0)) + 1
		rows.append({
			"run_seed": int(s), "class": label,
			"greedy_days": int(g["days_reached"]), "greedy_absorbing": String(g["absorbing"]),
			"observable_days": int(o["days_reached"]), "observable_absorbing": String(o["absorbing"]),
			"oracle_days": int(k["days_reached"]), "oracle_absorbing": String(k["absorbing"]),
			"oracle_no_out": bool(k.get("no_out", false)),
		})
	var deaths: int = rows.size() - int(counts.get(DEATH_CLASS_NONE, 0))
	return {
		"available": true, "rows": rows, "counts": _tally(counts),
		"seeds_count": rows.size(), "greedy_deaths": deaths,
		"classes": {
			DEATH_CLASS_SCRIPT: int(counts.get(DEATH_CLASS_SCRIPT, 0)),
			DEATH_CLASS_INFO: int(counts.get(DEATH_CLASS_INFO, 0)),
			DEATH_CLASS_CONTENT: int(counts.get(DEATH_CLASS_CONTENT, 0)),
			DEATH_CLASS_ENDGAME: int(counts.get(DEATH_CLASS_ENDGAME, 0)),
		},
	}


## 两元环里的**另一个**；不在环上（或环退化成一元）→ 环首。确定性、无随机。
static func _other_in_loop(loop: PackedStringArray, tile: String) -> String:
	if loop.size() < 2:
		return String(loop[0]) if loop.size() == 1 else SkeletonGameState.WORLD_START_TILE
	return String(loop[1]) if String(loop[0]) == tile else String(loop[0])


## 真实网格 → 策略需要的 tile 摘要（`[{id, travel_cost, bandit_activity, neighbors:[id]}]`，按 id 字典序）。
## **不硬编码清河县的地形**：路线由 `plan_routes` 从这份摘要算出来，内容改了路线跟着改。
## 网格装配失败 → 空数组（`plan_routes` 会退化成「出生格自环」，调用方仍能跑完并在报告里看出不对劲）。
static func world_tile_summary(state: Dictionary) -> Array:
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid_v == null:
		return []
	var grid: WorldGrid = grid_v
	var rows: Array = []
	for t in grid.all_tiles():
		var tile: WorldTileState = t
		var neighbor_ids: Array = []
		for nb in grid.neighbors(tile.coords[0], tile.coords[1]):
			neighbor_ids.append((nb as WorldTileState).id)
		neighbor_ids.sort()
		rows.append({
			"id": tile.id,
			"travel_cost": tile.travel_cost,
			"bandit_activity": tile.bandit_activity,
			"has_loot": not tile.loot_tables.is_empty(),
			"neighbors": neighbor_ids,
		})
	rows.sort_custom(func(a, b): return String(a["id"]) < String(b["id"]))
	return rows


## 三条路线（纯函数，可单测）：
##   - `farm`  = 出生格 + 它**最便宜**的邻居（并列取字典序小者）—— 「最近两格」
##   - `bleed` = `bandit_activity` **最高**的格 + 它 bandit 最高的邻居（并列同上）—— 「最快把血打空」
##   - `boss`  = boss 格 + 它**最便宜**的邻居 —— 「刷秘籍顺便站上 boss 格」
## 摘要为空（网格坏了）→ 三条都退化成出生格自环（调用方照常跑，报告里会看出零位移）。
static func plan_routes(summary: Array) -> Dictionary:
	var start: String = SkeletonGameState.WORLD_START_TILE
	var boss_tile: String = SkeletonGameState.BOSS_TILE
	if summary.is_empty():
		var solo: PackedStringArray = [start]
		return {"farm": solo, "bleed": solo, "boss": solo}
	var by_id: Dictionary = {}
	for row in summary:
		by_id[String((row as Dictionary)["id"])] = row

	var bleed_head: String = String((summary[0] as Dictionary)["id"])
	for row in summary:
		var r: Dictionary = row
		if int(r["bandit_activity"]) > int((by_id[bleed_head] as Dictionary)["bandit_activity"]):
			bleed_head = String(r["id"])

	return {
		"farm": _pair(by_id, start, _cheapest_neighbor(by_id, start)),
		"bleed": _pair(by_id, bleed_head, _hottest_neighbor(by_id, bleed_head)),
		"boss": _pair(by_id, boss_tile, _cheapest_neighbor(by_id, boss_tile)),
	}


static func _pair(by_id: Dictionary, head: String, tail: String) -> PackedStringArray:
	if not by_id.has(head):
		return [SkeletonGameState.WORLD_START_TILE]
	if tail.is_empty() or tail == head:
		return [head]
	return [head, tail]


## `tile` 的邻居里 travel_cost 最小者（并列取 id 字典序小者，故确定性）。无邻居/无此 tile → 空串。
static func _cheapest_neighbor(by_id: Dictionary, tile: String) -> String:
	if not by_id.has(tile):
		return ""
	var best: String = ""
	for nid in (by_id[tile] as Dictionary)["neighbors"]:
		var n: String = String(nid)
		if not by_id.has(n):
			continue
		if best.is_empty() or int((by_id[n] as Dictionary)["travel_cost"]) < int((by_id[best] as Dictionary)["travel_cost"]):
			best = n
	return best


## `tile` 的邻居里 bandit_activity 最大者（并列取 id 字典序小者）。无邻居/无此 tile → 空串。
static func _hottest_neighbor(by_id: Dictionary, tile: String) -> String:
	if not by_id.has(tile):
		return ""
	var best: String = ""
	for nid in (by_id[tile] as Dictionary)["neighbors"]:
		var n: String = String(nid)
		if not by_id.has(n):
			continue
		if best.is_empty() or int((by_id[n] as Dictionary)["bandit_activity"]) > int((by_id[best] as Dictionary)["bandit_activity"]):
			best = n
	return best


## 行囊里**能服用且有效果**的恢复品 `[{id, heal}]`（按 id 字典序，确定性）。
## **判持有一律 `count >= 1`**（D-4a 的墓碑键判据，同 `SkeletonMain._holds`；`owned.has()` 会把用光的
## 东西继续列出来 → 策略去服用一件不存在的药 → 每步 fail-loud 一次，把 harness 变成噪声发生器）。
static func medicine_options(state: Dictionary, item_defs: Dictionary) -> Array:
	var owned: Dictionary = _owned(state)
	var ids: Array = owned.keys()
	ids.sort()
	var out: Array = []
	for k in ids:
		var item_id: String = String(k)
		if int(owned[item_id]) < 1 or not item_defs.has(item_id):
			continue
		var def: LtItemDef = item_defs[item_id]
		if def.item_type != LtItemDef.CONSUMABLE_TYPE:
			continue
		var heal: int = int(def.consume_effects.get("hp", 0))
		var satiety_gain: int = int(def.consume_effects.get("satiety", 0))
		if heal <= 0 and satiety_gain <= 0:
			continue
		out.append({"id": item_id, "heal": heal, "satiety": satiety_gain,
			"count": int(owned[item_id])})
	return out


## 挑一瓶**最不浪费**的药：能塞进缺口（`heal <= deficit`）的里面选回血最多的；一瓶都塞不进 → 选回血最少的
## （溢出最小）。并列由 `medicine_options` 的字典序决定，故确定性。空表 → 空串（调用方不会走到）。
static func best_medicine(meds: Array, deficit: int) -> String:
	var fit_id: String = ""
	var fit_heal: int = -1
	var small_id: String = ""
	var small_heal: int = -1
	for m in meds:
		var med: Dictionary = m
		var heal: int = int(med["heal"])
		if heal <= 0:
			continue
		if heal <= deficit and heal > fit_heal:
			fit_heal = heal
			fit_id = String(med["id"])
		if small_heal < 0 or heal < small_heal:
			small_heal = heal
			small_id = String(med["id"])
	return fit_id if not fit_id.is_empty() else small_id


## 行囊里**该配上的行头** `[{id, slot, score}]`（按 score 降序、id 字典序，确定性）。
##
## **判据刻意只做一件无歧义的事：把空槽填上**（`score` = `stat_mods` 各维之和 > 0），**从不换装**。
## 为什么不做「哪件更好」：仓库里**没有装备评分函数** —— 发明一个就是 harness 自己在编游戏规则，
## 而这正是本文件铁则要禁的事（那会让「换装收益」这个结论完全由我编的权重决定）。
## **代价（诚实记账）**：`grant_status_ids`（装备附带的永久 status）完全没参与打分，故一件「属性平平但
## 挂了强 status」的装备会被低估；换装收益整块看不见。见报告「这个 harness 看不见什么」。
##
## ## `tagged_gear`（AF2，2026-08-02）—— **一位实验开关，默认关**
##
## **它绑的那次事故**：NN1 把第 0 天的保底换成 `item.curio.zhenlei_fu`（**无 `stat_mods`、只授
## `status.thunder_ward`**），AE1 拿这条 harness 量它的端到端净值，量到 **−19.0pp**；
## 而 AE1 自己抓出那个数不能照字面读 —— 下面那条 `score <= 0` 让这件东西
## **在 `--loopsim` 里被掉出来过、从来没被穿上过**（实测 10 条 seed × 28 次 equip 零命中，
## 而同槽的琥珀珠/八卦盘穿得上）。**于是 −19.0pp 量的只是「那把剑没了」，没量到「新东西穿上了」。**
##
## **`false`（默认）= 今天这一行为逐位不变**，既有全部 `--loopsim` 留档因此仍可逐格对哈希
## （同 Y3 给 `oracle_score` 加 `price_cap` 时那条纪律：默认值不改一位，新旧两条都还在、都可比）。
## **`true` = 额外放行「四维一个数都不改、但带词条」的那一类**（判据见 `word_only_gear`）。
##
## **为什么开关只放行「全零」而不是「净和 ≤ 0」**：`+5 攻 / −5 防` 净和也是 0，
## 放行它等于 harness 替玩家判了「那个词条值这次属性挪动」—— 那正是本函数头三行要禁的事。
## 「四维一个数都不改」不需要任何判断：**它在空槽上不可能让任何一个数字变差**。
## **开关不放行净和为负的两件**（慧眼刺剑 −3 / 破云锥 −2，两件都带词条）——同一条理由。
##
## ⚠️ **它没有解决的那一半（AF2 记的，AJ2 用 `swap_gear` 补上了一半，见下）**：本函数在
## `swap_gear == false` 时仍然**只填空槽、从不换装**。开关打开后镇雷符会在第 0 天占住 trinket 槽，
## 于是后来搜出来的琥珀珠/八卦盘**再也上不了身** —— 而真玩家在世界屏上按得动「同槽换一件」。
## **这是一次机会成本，不是一次纯增益**，读数要连它一起读（AF2 报告 §五）。
##
## ## `swap_gear`（AJ2，2026-08-02）—— **第二位实验开关，默认关**
##
## **它绑的那次事故**：AF2 打开 `tagged_gear` 之后，`boss_naive` **58/58 局**在第 0 天把镇雷符
## 焊死在 trinket 槽上，而关着的那条臂里那个槽在 **36/58 局**最终装的是琥珀珠(+6)/八卦盘(+7)。
## 于是**两条臂都不是真玩家**：关着的低估这件护符（永不上身），开着的高估它的代价（上了摘不下来）。
## AF2 自己把这一位写进了它的 §十一.1：「**真值在两条臂中间，而 harness 今天到不了那里。**」
##
## **`false`（默认）= 今天这一行为逐位不变**（同 `tagged_gear` 那条纪律：默认值不改一位，
## 新旧两条都还在、都可比；判据①的实测见 AJ2 报告 §三）。
## **`true` = 槽已占时也可以提名，判据是 `outscores_worn`（严格高于身上那件的 `gear_score`）**。
##
## **为什么是「严格高于」而不是别的**，三件事同一个决定（这一位在写代码之前就必须想清，见报告 §二）：
##   ① **它不发明评分函数**：`gear_score` 是本文件早就有的量（本函数的排序键、`decide` 理由串里
##      印的那个「净属性 +N」），不是为换装新造的权重；
##   ② **它按构造不可能对倒**：换装是**零代价**动作（`LtLootLedger.equip` 只写一条 delta，
##      **不推进天数、不掷 RNG、无冷却** —— 与 `set_loadout` 同级，DD1 量过）。一个零代价动作只要能
##      来回走，`decide` 的第一条就会无限选中它，而 `StateHash` **每步都在变** ⇒ `stall` 永不累加 ⇒
##      死锁闸抓不住 ⇒ 一路跑到 `step_budget_exhausted`（`decide_oracle` 那段注释记过这个形状：
##      seed 134 曾有 471/480 步是 `build A → build B → build A` 的对倒）。**严格 `>` 让每个槽的
##      `gear_score` 严格单调递增**，而 score 是物品的静态属性、行囊有限 ⇒ 每槽换装次数 ≤ 该槽持有的
##      不同物品数 ⇒ **有界**。`>=` 会让两件同分装备无限互换 —— 今天真实目录里 `tiegu_jia` /
##      `bugui_ruanjia` / `fanzhen_zhanpao` **三件甲的净和都是 6**，这不是假想的边。
##   ③ **它对「词条」保持沉默**：`word_only_gear` 那一类净和为 0，故它**换不掉任何东西**
##      （0 > 0 为假），只进得了空槽；反过来任何净和为正的同槽装备都换得掉它。
##      也就是说这一位**不替玩家判断「那个词条值不值一个槽」**，只判断「四个数字有没有更大」。
##
## ⚠️ **它没有解决的那一半（照实记，这一位仍不是真玩家）**：真玩家会为了「下一格是雷部护法」
## 把镇雷符**换上去再换回来**，而那需要一个「这一格该带什么」的评分函数 —— 本文件铁则禁止发明它。
## 开着 `swap_gear` 的臂是「**永远戴四维净和最高的那件**」，它只在「更好的东西来了」这一个方向上动。
static func equippable_options(state: Dictionary, item_defs: Dictionary,
		tagged_gear: bool = false, swap_gear: bool = false) -> Array:
	var owned: Dictionary = _owned(state)
	var equipped: Dictionary = _equipped(state)
	var ids: Array = owned.keys()
	ids.sort()
	var out: Array = []
	for k in ids:
		var item_id: String = String(k)
		if int(owned[item_id]) < 1 or not item_defs.has(item_id):
			continue
		var def: LtItemDef = item_defs[item_id]
		if not LtItemDef.EQUIPPABLE_TYPES.has(def.item_type) or def.equip_slot.is_empty():
			continue
		var score: int = gear_score(def)
		if score <= 0 and not (tagged_gear and word_only_gear(def)):
			continue                                # 净和不为正 = 「不如空着」这件事都说不准 → 不碰
		# **槽已占**：`swap_gear` 关着 = 今天的行为（不换装）；开着 = 只放行严格更高分的那一件。
		# ⚠️ 这两条判据（净和闸 / 槽已占闸）**互相独立且都是纯谓词**，故本次把它们的先后顺序换了
		# 一下（先算分再看槽）**不改变结果集合**，只是让换装那一支拿得到 `score`。
		var worn_id: String = String(equipped.get(def.equip_slot, ""))
		if not worn_id.is_empty():
			if not swap_gear:
				continue                            # 槽已占 —— 不换装（见函数头）
			if not outscores_worn(def, item_defs.get(worn_id, null)):
				continue                            # 换了不会更高 → 不换（严格 `>`，见函数头②）
		out.append({"id": item_id, "slot": def.equip_slot, "score": score, "replaces": worn_id})
	out.sort_custom(func(a, b):
		if int(a["score"]) != int(b["score"]):
			return int(a["score"]) > int(b["score"])
		return String(a["id"]) < String(b["id"]))
	return out


## 一件装备的**净属性和**（`stat_mods` 各维之和）。**本文件里这个量的唯一权威** ——
## `equippable_options` 的准入闸与排序键、`outscores_worn` 的比较量、`decide` 理由串里印的那个数
## 全部读它，免得「换装用的分」和「筛选用的分」哪天各漂各的（那种分叉在报告上完全看不出来）。
static func gear_score(def: LtItemDef) -> int:
	var score: int = 0
	for mod_key in def.stat_mods:
		score += int(def.stat_mods[mod_key])
	return score


## **同槽换一件的唯一判据**（AJ2；`swap_gear` 开着时才被问到）：`def` 的净属性和**严格高于**
## 身上那件。`worn` 为 null / 不是 `LtItemDef`（目录里查不到身上那件 —— 内容缺失/加载失败）→
## **返 false（fail-closed，不换）**：查不到就比不了，宁可少一颗按钮也不要拿一个编出来的分去换装。
##
## **同一件东西不提名自己**：那一步走 `LtLootLedger.equip` 会返 `[]`（幂等退化）⇒ 状态不变 ⇒
## 只会给 `STALL_LIMIT` 送一步空转。严格 `>` 本来就排除了它（自己不高于自己），
## 这一行是**第二道闸**，写出来是为了让「把 `>` 放松成 `>=`」这个变异**只**在同分那一条上红
## （而不是连带炸出一堆自己换自己的空转，把红字淹掉 —— X2 那条「红得对 ≠ 红得干净」）。
static func outscores_worn(def: LtItemDef, worn: Variant) -> bool:
	if worn == null or not (worn is LtItemDef):
		return false
	var worn_def: LtItemDef = worn
	if worn_def.id == def.id:
		return false
	return gear_score(def) > gear_score(worn_def)


## **「只给词条、不给属性」的那一类**（AF2；`tagged_gear` 开关放行的判据，唯一权威）。
##
## 判据是**逐维**的而不是净和：`stat_mods` 里**没有任何一项非零**（缺省 `{}` 也算），**且**
## `grant_status_ids` 非空。两条缺一不可 ——
##   · 少了前一条，`+5 攻 / −5 防` 那种「净和 0」的东西也会进来，而放行它是一次价值判断；
##   · 少了后一条，一件既不给属性也不给词条的空壳会被列成候选 = 一步纯空转。
##
## 今天真实目录里恰好命中一件（`item.curio.zhenlei_fu`）；净和为负的两件（`huiyan_cijian` −3 /
## `poyun_zhui` −2，两件都带词条）**不命中**，`test_loop_sim` 那条门的三个期望值互不相同、钉的就是这个。
static func word_only_gear(def: LtItemDef) -> bool:
	if def.grant_status_ids.is_empty():
		return false
	for mod_key in def.stat_mods:
		if int(def.stat_mods[mod_key]) != 0:
			return false
	return true


## 行囊里**参悟了会解锁一套还没解锁的 build** 的秘籍（按 item id 字典序）。已参悟过的、不解锁任何 build 的
## （如吸魂掌谱）都不列 —— 前者是 ledger 的幂等退化、后者对策略零价值，列出来都会变成不改变状态的空转步。
static func learnable_manuals(state: Dictionary, item_defs: Dictionary) -> Array:
	var owned: Dictionary = _owned(state)
	var ids: Array = owned.keys()
	ids.sort()
	var learned: Array = SkeletonGameState.learned_skills(state)
	var wanted_skills: Array = []
	for build in SkeletonGameState.BUILD_CHOICES:
		var req: String = String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(String(build), ""))
		if not req.is_empty() and not learned.has(req):
			wanted_skills.append(req)
	var out: Array = []
	for k in ids:
		var item_id: String = String(k)
		if int(owned[item_id]) < 1 or not item_defs.has(item_id):
			continue
		var def: LtItemDef = item_defs[item_id]
		if def.item_type != LtItemDef.MANUAL_TYPE or def.learn_skill_id.is_empty():
			continue
		if not wanted_skills.has(def.learn_skill_id):
			continue
		out.append(item_id)
	return out


## 生存资源采样。`satiety_stock` 把背包里 authored satiety 效果折成整数潜力；
## 吃下一颗药只是 `stock → balance` 内部搬运，二者之和不会被误记为免费收益。
static func _survival_sample(state: Dictionary, item_defs: Dictionary, acc: Dictionary,
		healed: int) -> Dictionary:
	return {
		"day": int(state.get("current_day", 0)),
		"tile": String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE)),
		"hp": SkeletonGameState.player_hp(state),
		"hp_max": SkeletonGameState.player_hp_max(state),
		"satiety": SkeletonGameState.satiety(state),
		"satiety_stock": _satiety_stock(state, item_defs),
		"items": _item_total(state),
		"healed": healed,
		"consumes": int(acc.get("consumes", 0)),
		"production_events": int(acc.get("items_looted", 0)) + int(acc.get("items_spoiled", 0)),
		"battles": int(acc.get("battles", 0)),
	}


static func _satiety_stock(state: Dictionary, item_defs: Dictionary) -> int:
	var total: int = 0
	var owned: Dictionary = _owned(state)
	for item_id in owned:
		var count: int = maxi(int(owned[item_id]), 0)
		if count == 0 or not item_defs.has(String(item_id)):
			continue
		var item: LtItemDef = item_defs[String(item_id)]
		var gain: int = maxi(int(item.consume_effects.get("satiety", 0)), 0)
		if gain == 0:
			continue
		if count > SkeletonMarket.MAX_INT / gain:
			return -1
		var term: int = count * gain
		if total > SkeletonMarket.MAX_INT - term:
			return -1
		total += term
	return total


## M4 verifier-only upper bound: turn every currently liquid non-food item into coin at the
## best authored market, then turn that coin into whichever authored satiety SKU yields the
## largest conservative capacity. Ignoring travel cost makes this deliberately generous; if
## even this reserve falls, the real loop cannot be self-funding. Every eligible SKU is sorted,
## quoted and checked: an invalid quote or unrepresentable product makes the whole proof N/A
## rather than silently selecting a convenient survivor. This is proof arithmetic only; the
## market still has no stock, portfolio or auto-purchase gameplay.
static func market_satiety_capacity(state: Dictionary, item_defs: Dictionary) -> int:
	if not SkeletonGameState.is_valid(state) or item_defs.is_empty():
		return -1
	var best_access: int = 0
	var liquidation_accesses: Array[int] = []
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid_v == null:
		return -1
	for tile_v in (grid_v as WorldGrid).all_tiles():
		var tile: WorldTileState = tile_v
		best_access = maxi(best_access, tile.market_access)
		var illicit_access: int = SkeletonMarket.liquidation_venue_access_for_tile(tile)
		if illicit_access > 0:
			liquidation_accesses.append(illicit_access)
	if best_access <= 0:
		return 0
	# The M6a verifier profile is deliberately narrow: exactly one authored anonymous venue.
	# A second venue changes the liquidation portfolio and must refresh this proof, not silently
	# select a best price under a new economy.
	if liquidation_accesses.size() != 1:
		return -1
	var liquidation_access: int = liquidation_accesses[0]

	var food_ids: Array = []
	for item_id_v in item_defs.keys():
		var item_v: Variant = item_defs[item_id_v]
		if not item_v is LtItemDef:
			return -1
		var item: LtItemDef = item_v
		if SkeletonMarket.is_buy_catalog_item(item) \
				and int(item.consume_effects.get("satiety", 0)) > 0:
			food_ids.append(String(item_id_v))
	food_ids.sort()
	if food_ids.is_empty():
		return -1

	var liquid_coin: int = int(state[SkeletonGameState.COIN_KEY])
	var inventory: Dictionary = state["inventory"]
	var owned: Dictionary = inventory["owned"]
	var equipped: Dictionary = inventory["equipped"]
	for item_id_v in owned.keys():
		var item_id: String = String(item_id_v)
		if not item_defs.has(item_id):
			continue
		var item: LtItemDef = item_defs[item_id]
		if int(item.consume_effects.get("satiety", 0)) > 0:
			continue
		var sale_access: int = 0
		if SkeletonMarket.is_sell_catalog_item(item):
			sale_access = best_access
		elif SkeletonMarket.is_liquidation_catalog_item(item):
			sale_access = liquidation_access
		else:
			continue
		var reserved: int = 0
		for slot in LtInventory.EQUIP_SLOTS:
			if String(equipped.get(slot, "")) == item_id:
				reserved += 1
		var sellable: int = maxi(int(owned[item_id]) - reserved, 0)
		if sellable == 0:
			continue
		var q: Dictionary = SkeletonMarket.quote(item.base_value, sale_access)
		if q.is_empty() or int(q["bid"]) <= 0:
			continue
		var bid: int = int(q["bid"])
		if sellable > SkeletonMarket.MAX_INT / bid:
			return -1
		var value: int = sellable * bid
		if liquid_coin > SkeletonMarket.MAX_INT - value:
			return -1
		liquid_coin += value
	var capacity: int = 0
	for food_id_v in food_ids:
		var food: LtItemDef = item_defs[String(food_id_v)]
		var food_quote: Dictionary = SkeletonMarket.quote(food.base_value, best_access)
		if food_quote.is_empty() or int(food_quote.get("ask", 0)) <= 0:
			return -1
		var candidate_capacity: int = _ceil_mul_div_checked(liquid_coin,
			int(food.consume_effects["satiety"]), int(food_quote["ask"]))
		if candidate_capacity < 0:
			return -1
		capacity = maxi(capacity, candidate_capacity)
	# Terminal remains an absorbing zero reserve, but only after every authored stock/value term
	# and the final coin-to-food conversion have proved representable.  This prevents a terminal
	# shortcut from laundering overflow.
	return 0 if SkeletonGameState.is_run_terminal(state) else capacity


static func market_satiety_reserve(state: Dictionary, item_defs: Dictionary) -> int:
	# Terminal is an absorbing gameplay state, but the verifier must still reject an
	# unrepresentable authored stock, liquidation portfolio, or liquid-coin capacity instead
	# of laundering unsupported input into a plain zero.
	var stock: int = _satiety_stock(state, item_defs)
	if stock < 0:
		return -1
	var capacity: int = market_satiety_capacity(state, item_defs)
	if capacity < 0:
		return -1
	if SkeletonGameState.is_run_terminal(state):
		return 0
	var balance: int = SkeletonGameState.satiety(state)
	if balance > SkeletonMarket.MAX_INT - stock \
			or balance + stock > SkeletonMarket.MAX_INT - capacity:
		return -1
	return balance + stock + capacity


static func market_survival_sample(state: Dictionary, item_defs: Dictionary,
		counters: Dictionary) -> Dictionary:
	return {
		"day": int(state.get("current_day", 0)),
		"tile": String(state.get("player_tile", "")),
		"market_reserve": market_satiety_reserve(state, item_defs),
		"market_buys": int(counters.get("buys", 0)),
		"market_sells": int(counters.get("sells", 0)),
		"market_liquidations": int(counters.get("liquidations", 0)),
		"consumes": int(counters.get("consumes", 0)),
		"moves": int(counters.get("moves", 0)),
		"production_events": int(counters.get("production_events", 0)),
	}


## A market loop is qualified only after a real sell, buy, consume and travel chain returns
## to the same tile over the SE1 minimum window.  No trade is N/A, never a pass.
static func detect_market_satiety_loop(samples: Array) -> Dictionary:
	var daily: Array = _market_daily_samples(samples)
	for sample_v in daily:
		if int((sample_v as Dictionary)["market_reserve"]) < 0:
			return {"verdict": "n_a", "qualified_windows": 0,
				"reason": "市场温饱储备 profile 已漂移或溢出，需刷新 verifier"}
	var checked: int = 0
	var best: Dictionary = {}
	for from_i in range(daily.size()):
		var a: Dictionary = daily[from_i]
		for to_i in range(from_i + 1, daily.size()):
			var b: Dictionary = daily[to_i]
			var span: int = int(b["day"]) - int(a["day"])
			var buys: int = int(b["market_buys"]) - int(a["market_buys"])
			var sells: int = int(b["market_sells"]) - int(a["market_sells"])
			var liquidations: int = int(b["market_liquidations"]) \
				- int(a["market_liquidations"])
			var consumes: int = int(b["consumes"]) - int(a["consumes"])
			var moves: int = int(b["moves"]) - int(a["moves"])
			if span < FREE_CYCLE_MIN_DAYS or buys <= 0 or sells + liquidations <= 0 \
					or consumes <= 0 \
					or moves <= 0 or String(a["tile"]) != String(b["tile"]):
				continue
			checked += 1
			var delta: int = int(b["market_reserve"]) - int(a["market_reserve"])
			var row: Dictionary = {
				"from_day": int(a["day"]), "to_day": int(b["day"]), "span_days": span,
				"tile": String(a["tile"]), "reserve_start": int(a["market_reserve"]),
				"reserve_end": int(b["market_reserve"]), "reserve_delta": delta,
				"buys_delta": buys, "sells_delta": sells,
				"liquidations_delta": liquidations,
				"consumes_delta": consumes, "moves_delta": moves,
			}
			if best.is_empty() or delta > int(best["reserve_delta"]):
				best = row
			if delta >= 0:
				row["verdict"] = "fail"
				row["qualified_windows"] = checked
				return row
	if not best.is_empty():
		best["verdict"] = "pass"
		best["qualified_windows"] = checked
		return best
	return {"verdict": "n_a", "qualified_windows": 0,
		"reason": "没有同 tile 且真实完成 (sell|liquidate)→buy→consume→travel 的最短窗口"}


static func _market_daily_samples(samples: Array) -> Array:
	var out: Array = []
	for sample_v in samples:
		var sample: Dictionary = sample_v
		var row: Dictionary = {
			"day": int(sample.get("day", 0)), "tile": String(sample.get("tile", "")),
			"market_reserve": int(sample.get("market_reserve", -1)),
			"market_buys": int(sample.get("market_buys", 0)),
			"market_sells": int(sample.get("market_sells", 0)),
			"market_liquidations": int(sample.get("market_liquidations", 0)),
			"consumes": int(sample.get("consumes", 0)), "moves": int(sample.get("moves", 0)),
		}
		if not out.is_empty() and int((out[-1] as Dictionary)["day"]) == int(row["day"]):
			out[-1] = row
		else:
			out.append(row)
	return out


@warning_ignore("integer_division")
static func _ceil_mul_div_checked(value: int, factor: int, divisor: int) -> int:
	if value < 0 or factor <= 0 or divisor <= 0:
		return -1
	var whole: int = value / divisor
	var remainder: int = value % divisor
	if whole > SkeletonMarket.MAX_INT / factor or remainder > SkeletonMarket.MAX_INT / factor:
		return -1
	var result: int = whole * factor
	var tail_product: int = remainder * factor
	var tail: int = tail_product / divisor + (1 if tail_product % divisor != 0 else 0)
	return -1 if result > SkeletonMarket.MAX_INT - tail else result + tail


static func _satiety_reserve(satiety_value: int, stock: int) -> int:
	if satiety_value < 0 or stock < 0 or stock > SkeletonMarket.MAX_INT - satiety_value:
		return -1
	return satiety_value + stock


## **无免费 net-positive 生存回路**：扫描所有日终窗口；只有「回到同一 tile、推进至少
## FREE_CYCLE_MIN_DAYS、且期间真实产生过物品」才是有牙的闭环候选。资源向量用
## `satiety + satiety_stock`：若候选窗口末端储备不降，说明这条生产环能自给甚至增值，判 fail。
## 没有候选窗口是 n_a，不冒充 pass；到达派生终局则由 total gate 给出 pass_terminal。
static func detect_satiety_net_positive_loop(samples: Array, terminal_reached: bool = false) -> Dictionary:
	var daily: Array = _daily_samples(samples)
	for sample_v in daily:
		var sample: Dictionary = sample_v
		if _satiety_reserve(int(sample.get("satiety", 0)), int(sample.get("satiety_stock", 0))) < 0:
			return {"verdict": "n_a", "qualified_windows": 0,
				"reason": "温饱储备超出 int64 可证明域"}
	var checked: int = 0
	var best: Dictionary = {}
	for from_i in range(daily.size()):
		var a: Dictionary = daily[from_i]
		for to_i in range(from_i + 1, daily.size()):
			var b: Dictionary = daily[to_i]
			var span: int = int(b["day"]) - int(a["day"])
			var produced: int = int(b.get("production_events", 0)) - int(a.get("production_events", 0))
			if span < FREE_CYCLE_MIN_DAYS or produced <= 0 \
					or String(a.get("tile", "")) != String(b.get("tile", "")):
				continue
			checked += 1
			var reserve_a: int = _satiety_reserve(int(a.get("satiety", 0)), int(a.get("satiety_stock", 0)))
			var reserve_b: int = _satiety_reserve(int(b.get("satiety", 0)), int(b.get("satiety_stock", 0)))
			var row: Dictionary = {
				"from_day": int(a["day"]), "to_day": int(b["day"]), "span_days": span,
				"tile": String(a.get("tile", "")), "reserve_start": reserve_a,
				"reserve_end": reserve_b, "reserve_delta": reserve_b - reserve_a,
				"production_delta": produced,
				"battles_delta": int(b.get("battles", 0)) - int(a.get("battles", 0)),
			}
			if best.is_empty() or int(row["reserve_delta"]) > int(best["reserve_delta"]):
				best = row
			if int(row["reserve_delta"]) >= 0:
				row["verdict"] = "fail"
				row["qualified_windows"] = checked
				return row
	if not best.is_empty():
		best["verdict"] = "pass"
		best["qualified_windows"] = checked
		return best
	return {
		"verdict": "pass_terminal" if terminal_reached else "n_a",
		"qualified_windows": 0,
		"reason": "温饱触底后 total gate 保证 StateHash 不再变化" if terminal_reached \
			else "没有满足同 tile、生产事件与最短天数的闭环窗口",
	}


## **免费生产吸收态判定**（定义见文件头）：找最长的一段「日终 hp 完全相同」的连续窗口，若它
## ≥ `FREE_CYCLE_MIN_DAYS` 天、期间物品总数**严格增长**、且**一次药都没服过** → 判 `free_production`。
## 否则退回 `{"kind": "none"}`（附带那段最长窗口的读数，供报告说明「差在哪一条」）。
##
## 采样按**日终**取（同一天内多步只保留最后一条），故「一天里先掉血再回血」不会被误判成恒定。
static func detect_free_production(samples: Array) -> Dictionary:
	var daily: Array = _daily_samples(samples)
	if daily.size() < 2:
		return {"kind": "none", "reason": "样本不足"}
	var best: Dictionary = {"len": 0}
	var run_start: int = 0
	for i in range(1, daily.size()):
		var same_hp: bool = int((daily[i] as Dictionary)["hp"]) == int((daily[run_start] as Dictionary)["hp"])
		if not same_hp:
			run_start = i
			continue
		var span: int = int((daily[i] as Dictionary)["day"]) - int((daily[run_start] as Dictionary)["day"])
		if span > int(best.get("len", 0)):
			best = {"len": span, "from": run_start, "to": i}
	if int(best.get("len", 0)) <= 0:
		return {"kind": "none", "reason": "气血从未在任何窗口内保持恒定"}

	var a: Dictionary = daily[int(best["from"])]
	var b: Dictionary = daily[int(best["to"])]
	var span_days: int = int(best["len"])
	var items_gained: int = int(b["items"]) - int(a["items"])
	var battles_in_window: int = int(b["battles"]) - int(a["battles"])
	var healed: int = 0
	for i in range(int(best["from"]), int(best["to"]) + 1):
		healed += int((daily[i] as Dictionary)["healed"])
	var window: Dictionary = {
		"from_day": int(a["day"]), "to_day": int(b["day"]),
		"span_days": span_days, "hp_level": int(a["hp"]),
		"items_gained": items_gained, "healed_in_window": healed,
		"battles_in_window": battles_in_window,
		"items_per_kday": _per_kday(items_gained, span_days),
	}
	if span_days >= FREE_CYCLE_MIN_DAYS and items_gained > 0 and healed == 0:
		# **打过仗还不掉血 = 结构性免费循环**；一场没打只是运气好，不是吸收态（见函数头 ⚠）。
		window["kind"] = "free_production" if battles_in_window >= 1 else "lucky_streak"
		window["reason"] = "" if battles_in_window >= 1 else \
			"窗口内一场仗都没打 —— 不掉血是没被点名，不是掉不动（非吸收态）"
		return window
	window["kind"] = "none"
	window["reason"] = "最长恒定窗口 %d 天（需 ≥%d）· 物品净增 %d（需 >0）· 窗口内回血 %d（需 =0）· 打过 %d 场（需 ≥1）" % [
		span_days, FREE_CYCLE_MIN_DAYS, items_gained, healed, battles_in_window]
	return window


## 每步采样 → **日终**采样（同一天多步取最后一条；`healed` 在该天内求和，不能被覆盖丢掉）。
static func _daily_samples(samples: Array) -> Array:
	var out: Array = []
	for s in samples:
		var row: Dictionary = s
		if not out.is_empty() and int((out[-1] as Dictionary)["day"]) == int(row["day"]):
			var last: Dictionary = out[-1]
			last["hp"] = int(row["hp"])
			last["items"] = int(row["items"])
			last["battles"] = int(row["battles"])
			last["tile"] = String(row.get("tile", last.get("tile", "")))
			last["hp_max"] = int(row.get("hp_max", last.get("hp_max", 0)))
			last["satiety"] = int(row.get("satiety", last.get("satiety", 0)))
			last["satiety_stock"] = int(row.get("satiety_stock", last.get("satiety_stock", 0)))
			last["consumes"] = int(row.get("consumes", last.get("consumes", 0)))
			last["production_events"] = int(row.get("production_events", last.get("production_events", 0)))
			last["healed"] = int(last["healed"]) + int(row["healed"])
			out[-1] = last
		else:
			out.append({"day": int(row["day"]), "tile": String(row.get("tile", "")),
				"hp": int(row["hp"]), "hp_max": int(row.get("hp_max", 0)),
				"satiety": int(row.get("satiety", 0)),
				"satiety_stock": int(row.get("satiety_stock", 0)),
				"items": int(row["items"]), "healed": int(row["healed"]),
				"consumes": int(row.get("consumes", 0)),
				"production_events": int(row.get("production_events", 0)),
				"battles": int(row["battles"])})
	return out


## **定点每千天速率**（硬约束 #3：整数/定点，不用浮点）。`value * 1000 / days`，days ≤ 0 → 0。
static func _per_kday(value: int, days: int) -> int:
	if days <= 0:
		return 0
	return value * 1000 / days


## 千分定点整数 → 人读串（`1333` → `1.333`；负数保号）。
static func fixed3(milli: int) -> String:
	var sign_str: String = "-" if milli < 0 else ""
	var mag: int = absi(milli)
	return "%s%d.%03d" % [sign_str, mag / 1000, mag % 1000]


## 各 policy 结果 → 机械排名 + 判读（报告「哪条最优、为什么」那一段的数据来源）。
## **排序键 = 每千天净物品**（长期产出速率，正是评审要的「长期净收益」而非单次期望），
## 并列时按每千天净气血降序、再按 policy 名字典序 —— 全确定性。
## 另外单独列出**免费循环**（`free_production`）与**死锁**（`deadlock`）：前者是设计缺陷（该被修掉的最优解），
## 后者是玩家真的没路可走。**排名本身不判断好坏，判读那一段才判断**（数字与结论分开写）。
static func rank_policies(results: Dictionary) -> Dictionary:
	var rows: Array = []
	for name in results:
		var r: Dictionary = results[name]
		rows.append({
			"policy": String(name),
			"items_per_kday": int(r["items_per_kday"]),
			"hp_net_per_kday": int(r["hp_net_per_kday"]),
			"absorbing": String((r["absorbing"] as Dictionary)["kind"]),
			"days_reached": int(r["days_reached"]),
			"self_sustaining": bool((r["net_nonnegative_tail"] as Dictionary)["nonnegative"]),
		})
	rows.sort_custom(func(a, b):
		if int(a["items_per_kday"]) != int(b["items_per_kday"]):
			return int(a["items_per_kday"]) > int(b["items_per_kday"])
		if int(a["hp_net_per_kday"]) != int(b["hp_net_per_kday"]):
			return int(a["hp_net_per_kday"]) > int(b["hp_net_per_kday"])
		return String(a["policy"]) < String(b["policy"]))
	var free_riders: Array = []
	var deadlocked: Array = []
	var lucky: Array = []
	var self_sustaining: Array = []
	for row in rows:
		var r: Dictionary = row
		match String(r["absorbing"]):
			"free_production": free_riders.append(String(r["policy"]))
			"deadlock": deadlocked.append(String(r["policy"]))
			"lucky_streak": lucky.append(String(r["policy"]))
		if bool(r["self_sustaining"]):
			self_sustaining.append(String(r["policy"]))
	return {
		"ranking": rows,
		"best": String((rows[0] as Dictionary)["policy"]) if not rows.is_empty() else "",
		"free_production": free_riders,
		"deadlocked": deadlocked,
		"lucky_streak": lucky,
		"self_sustaining": self_sustaining,
	}


# =================================================================================================
# 分布扫描（D-17c）：一段 run seed → 一行读数 → 一份聚合。**纯函数，可单测**（同 `rank_policies`）。
# =================================================================================================

## 一局的完整结果 → 扫描表里的**一行**。只留跨 seed 可比的那几个量；逐步日志/日终采样刻意丢掉
## （见 `_run_twice` 的说明）。
static func scan_row(run: Dictionary, rerun_identical: bool) -> Dictionary:
	var absorbing: Dictionary = run["absorbing"]
	var kind: String = String(absorbing.get("kind", "none"))
	var battles: Dictionary = run["battles"]
	var first: String = String(battles.get("first_result", ""))
	return {
		"run_seed": int(run["run_seed"]),
		"days_reached": int(run["days_reached"]),
		"stop_reason": String(run["stop_reason"]),
		"absorbing": kind,
		# 死锁日；非死锁 → -1（**不是 0**：0 是「第 0 天就死锁」这个真实取值，两者必须分得开）。
		"deadlock_day": int(absorbing.get("day", -1)) if kind == "deadlock" else -1,
		# 死局清扫的结论（X2）：卡死那一刻**一个动作都改不动状态** = 规则不提供出路。
		# 非死锁 → false（没卡死当然有出路，这一栏对它没有含义）。
		"no_out": bool((absorbing.get("dead_end_sweep", {}) as Dictionary).get("no_out", false)) \
			if kind == "deadlock" else false,
		# Y2：卡死那一刻**处境的四档**（见 `SWEEP_*`）。非死锁 → 空串（这一栏对它没有含义，
		# **不是** `standing` —— 那会把「跑满 60 天」与「卡死但还站着」混成同一格）。
		"sweep_tier": String((absorbing.get("dead_end_sweep", {}) as Dictionary).get("tier", "")) \
			if kind == "deadlock" else "",
		# Y2：这一局按了几次起身 + 永久折损掉的气血上限总量（X6 之前这两栏在每份留档里都不存在）。
		"rallies": int((run["actions"] as Dictionary).get("rallies", 0)),
		"hp_max_scar": int((run["actions"] as Dictionary).get("hp_max_scar", 0)),
		"first_battle": first if not first.is_empty() else "none",
		"hp_end": int(run["hp_end"]),
		"satiety_end": int(run.get("satiety_end", 0)),
		"satiety_floor_day": int(run.get("satiety_floor_day", -1)),
		"satiety_invariant": String((run.get("satiety_invariant", {}) as Dictionary).get("verdict", "n_a")),
		"satiety_qualified_windows": int((run.get("satiety_invariant", {}) as Dictionary).get("qualified_windows", 0)),
		"items_end": int(run["items_end"]),
		# **Q-1：两条收益通道各自贡献了几件**（`items_end` 是两者之和加起手，答不出相对地位那一问）。
		"items_looted": int((run["actions"] as Dictionary).get("items_looted", 0)),
		"commodities_gathered": int((run["actions"] as Dictionary).get("commodities_gathered", 0)),
		"items_spoiled": int((run["actions"] as Dictionary).get("items_spoiled", 0)),
		"scavenges": int((run["actions"] as Dictionary).get("scavenges", 0)),
		"spoils_battles": int((run["actions"] as Dictionary).get("spoils_battles", 0)),
		"battles_fought": int(battles.get("fought", 0)),
		# **BB2：charter 链整块带进扫描行**（`.get` 兜底 —— 合成 fixture 的 run 没有这一块，
		# 而扫描行的其余每一栏都不该因为多了一块而变得测不了）。
		"chain": run.get("chain", {}),
		"final_hash": String(run["final_hash"]),
		"rerun_identical": rerun_identical,
	}


## 一条 policy 在一段 run seed 上的聚合。**四样东西是本模式存在的理由**：
## 存活天数的**取值集合与中位数** · **死锁日直方图** · **首战胜负率** · **吸收态命中数**。
##
## ⚠️ **`wiring_gate` 是接线门不是疗效门**（判据与两个下界见 `WIRING_GATE_MIN_DISTINCT_DAYS`）：
## 它绿了只说明 run seed 真的同时喂到了世界线与战斗线，**不说明死锁率好看**。
## 死锁率在 `deadlock_rate_bp` 那一栏，它今天是另一个数、另一件事。
static func scan_summary(policy: String, runs: Array) -> Dictionary:
	var days_values: Array = []
	var distinct: Array = []
	var deadlock_days: Array = []
	var first_counts: Dictionary = {}
	var absorbing_counts: Dictionary = {}
	var satiety_invariant_counts: Dictionary = {}
	var satiety_fail_seeds: Array = []
	var satiety_qualified_windows: int = 0
	var all_identical: bool = true
	for r in runs:
		var row: Dictionary = r
		var d: int = int(row["days_reached"])
		days_values.append(d)
		if not distinct.has(d):
			distinct.append(d)
		if String(row["absorbing"]) == "deadlock":
			deadlock_days.append(int(row["deadlock_day"]))
		var fb: String = String(row["first_battle"])
		first_counts[fb] = int(first_counts.get(fb, 0)) + 1
		var kind: String = String(row["absorbing"])
		absorbing_counts[kind] = int(absorbing_counts.get(kind, 0)) + 1
		var satiety_verdict: String = String(row.get("satiety_invariant", "n_a"))
		satiety_invariant_counts[satiety_verdict] = int(satiety_invariant_counts.get(satiety_verdict, 0)) + 1
		satiety_qualified_windows += int(row.get("satiety_qualified_windows", 0))
		if satiety_verdict == "fail":
			satiety_fail_seeds.append(int(row["run_seed"]))
		if not bool(row["rerun_identical"]):
			all_identical = false
	distinct.sort()

	var fought: int = runs.size() - int(first_counts.get("none", 0))
	var all_run_terminal: bool = not runs.is_empty() \
		and int(absorbing_counts.get("run_terminal", 0)) == runs.size()
	return {
		"policy": policy,
		"seeds_count": runs.size(),
		"runs": runs,
		"days_values": days_values,
		"days_distinct": distinct,
		"days_distinct_count": distinct.size(),
		"days_median": _median(days_values),
		"days_min": distinct[0] if not distinct.is_empty() else 0,
		"days_max": distinct[-1] if not distinct.is_empty() else 0,
		"deadlock_count": deadlock_days.size(),
		"deadlock_rate_bp": _rate_bp(deadlock_days.size(), runs.size()),
		"deadlock_histogram": _histogram(deadlock_days),
		"first_battle": _tally(first_counts),
		"first_battle_fought": fought,
		# **首战胜率的分母是「真打起来的局数」**，不是格数：一场都没打起来的局（力竭挡下/没撞上遭遇）
		# 既不是胜也不是负，摊进分母会把胜率稀释成一个说不出意思的数。
		"first_battle_win_rate_bp": _rate_bp(int(first_counts.get("win", 0)), fought),
		"first_battle_loss_rate_bp": _rate_bp(int(first_counts.get("lose", 0)), fought),
		"absorbing": _tally(absorbing_counts),
		"satiety_invariant": {
			"counts": _tally(satiety_invariant_counts),
			"qualified_windows": satiety_qualified_windows,
			"fail_seeds": satiety_fail_seeds,
			"pass": satiety_fail_seeds.is_empty(),
		},
		"wiring_gate": {
			"distinct_days": distinct.size(),
			"threshold": WIRING_GATE_MIN_DISTINCT_DAYS,
			"applicable": not all_run_terminal,
			"pass": not all_run_terminal and distinct.size() >= WIRING_GATE_MIN_DISTINCT_DAYS,
			"reason": "所有样本均先进入温饱终局；存活天数离散度不再能判定世界/战斗双线接线" \
				if all_run_terminal else "",
		},
		"rerun_all_identical": all_identical,
		# **BB2：charter 那条链的逐环通过率**（见 `chain_summary`）。
		"chain": chain_summary(runs),
	}


## **charter 那句话在一段 run seed 上的逐环通过率**（BB2）——
## 「为了打一个 boss，愿意去**刷一个地点**、**换一套 build**」。
##
## **为什么逐环而不是只报端到端**：端到端那一个数只说得出「走不通」，说不出**卡在哪一环**，
## 而后者才是能被下一棒行动的东西。四环各自的分母都是**格数**（不是上一环的通过数）——
## 也就是说每一栏都是**无条件**通过率，环与环之间的差就是那一环吃掉的量。
##
## **`won_with_counter_build` 与 `won` 分开报**：前者是 charter 那句话真正的分子
## （「换了 build 之后打赢」），后者包含「穿着起手那套赢了」——**两者相等即 charter 那句话在机制上为假**。
static func chain_summary(runs: Array) -> Dictionary:
	var n: int = runs.size()
	var reached: int = 0
	var manual: int = 0
	var unlocked: int = 0
	var in_use: int = 0
	var attempted: int = 0
	var won: int = 0
	var won_counter: int = 0
	var by_build: Dictionary = {}
	var reached_days: Array = []
	var manual_days: Array = []
	var in_use_days: Array = []
	var win_days: Array = []
	# **EE1：处置发生率的四个聚合。** 前两个是「一共按了几次」（总量），
	# 后两个是「有几局真的按过」（分子，配对统计要的正是它）。
	var swaps_in_total: int = 0
	var swaps_back_total: int = 0
	var runs_swapped_in: int = 0
	var runs_swapped_back: int = 0
	for r in runs:
		var chv: Variant = (r as Dictionary).get("chain", {})
		var ch: Dictionary = chv if chv is Dictionary else {}
		var d_reach: int = int(ch.get("reached_boss_tile_day", -1))
		var d_manual: int = int(ch.get("manual_in_bag_day", -1))
		var d_unlock: int = int(ch.get("boss_build_unlocked_day", -1))
		var d_use: int = int(ch.get("boss_build_in_use_day", -1))
		var d_win: int = int(ch.get("boss_first_win_day", -1))
		if d_reach >= 0:
			reached += 1
			reached_days.append(d_reach)
		if d_manual >= 0:
			manual += 1
			manual_days.append(d_manual)
		if d_unlock >= 0:
			unlocked += 1
		if d_use >= 0:
			in_use += 1
			in_use_days.append(d_use)
		if int(ch.get("boss_attempts", 0)) > 0:
			attempted += 1
		if int(ch.get("boss_wins", 0)) > 0:
			won += 1
			win_days.append(d_win)
			if String(ch.get("boss_first_win_build", "")) == BOSS_BUILD:
				won_counter += 1
		var s_in: int = int(ch.get("swaps_to_counter", 0))
		var s_back: int = int(ch.get("swaps_back", 0))
		swaps_in_total += s_in
		swaps_back_total += s_back
		if s_in > 0:
			runs_swapped_in += 1
		if s_back > 0:
			runs_swapped_back += 1
		var tallyv: Variant = ch.get("boss_by_build", {})
		var tally: Dictionary = tallyv if tallyv is Dictionary else {}
		for k in tally:
			var build: String = String(k)
			var pair: Array = tally[k]
			var cur: Array = by_build.get(build, [0, 0])
			cur[0] = int(cur[0]) + int(pair[0])
			cur[1] = int(cur[1]) + int(pair[1])
			by_build[build] = cur
	var per_build: Array = []
	var build_ids: Array = by_build.keys()
	build_ids.sort()
	for k in build_ids:
		var build2: String = String(k)
		var pair2: Array = by_build[build2]
		per_build.append({
			"build": build2,
			"attempts": int(pair2[0]),
			"wins": int(pair2[1]),
			"win_rate_bp": _rate_bp(int(pair2[1]), int(pair2[0])),
			"is_counter_build": build2 == BOSS_BUILD,
		})
	return {
		"seeds_count": n,
		"reached_boss_tile": reached, "reached_boss_tile_bp": _rate_bp(reached, n),
		"reached_boss_tile_day_median": _median(reached_days),
		"manual_in_bag": manual, "manual_in_bag_bp": _rate_bp(manual, n),
		"manual_in_bag_day_median": _median(manual_days),
		"boss_build_unlocked": unlocked, "boss_build_unlocked_bp": _rate_bp(unlocked, n),
		"boss_build_in_use": in_use, "boss_build_in_use_bp": _rate_bp(in_use, n),
		"boss_build_in_use_day_median": _median(in_use_days),
		"boss_attempted": attempted, "boss_attempted_bp": _rate_bp(attempted, n),
		"boss_won": won, "boss_won_bp": _rate_bp(won, n),
		"boss_first_win_day_median": _median(win_days),
		"won_with_counter_build": won_counter, "won_with_counter_build_bp": _rate_bp(won_counter, n),
		# **EE1：处置发生率**（棒书对 🔴 那一支的硬要求 —— 报「无效应」时必须同时报 treatment 真的发生了）。
		# `runs_swapped_back` 与 `runs_swapped_in` 分开报：一条**只换进去不换回来**的策略
		# （= `boss_opportunist`）在前者上恒为 0，于是「这一条到底是不是它自称的那条策略」是可机械核的。
		"swaps_to_counter_total": swaps_in_total, "swaps_back_total": swaps_back_total,
		"runs_swapped_in": runs_swapped_in, "runs_swapped_in_bp": _rate_bp(runs_swapped_in, n),
		"runs_swapped_back": runs_swapped_back, "runs_swapped_back_bp": _rate_bp(runs_swapped_back, n),
		"per_build": per_build,
	}


## 整数中位数（不用浮点，硬约束 #3）：奇数取中间那个，**偶数取两个中间数的整数平均**（向零截断）。
## 空表 → 0。
static func _median(values: Array) -> int:
	if values.is_empty():
		return 0
	var sorted: Array = values.duplicate()
	sorted.sort()
	var n: int = sorted.size()
	if n % 2 == 1:
		return int(sorted[n / 2])
	return (int(sorted[n / 2 - 1]) + int(sorted[n / 2])) / 2


## 万分比（硬约束 #3 的定点口径，同 combat 的 bp 惯例）。分母 ≤ 0 → 0。
static func _rate_bp(part: int, whole: int) -> int:
	if whole <= 0:
		return 0
	return part * 10000 / whole


## `[值]` → `[{value, count}]`（按 value 升序）。死锁日直方图用。
static func _histogram(values: Array) -> Array:
	var counts: Dictionary = {}
	for v in values:
		counts[int(v)] = int(counts.get(int(v), 0)) + 1
	var keys: Array = counts.keys()
	keys.sort()
	var out: Array = []
	for k in keys:
		out.append({"value": int(k), "count": int(counts[k])})
	return out


## `{名: 计数}` → `[{name, count}]`（按 name 字典序，故报告逐位可复算）。
static func _tally(counts: Dictionary) -> Array:
	var keys: Array = counts.keys()
	keys.sort()
	var out: Array = []
	for k in keys:
		out.append({"name": String(k), "count": int(counts[k])})
	return out


## 万分比 → 人读百分串（`9310` → `93.10%`）。
static func percent_bp(bp: int) -> String:
	var sign_str: String = "-" if bp < 0 else ""
	var mag: int = absi(bp)
	return "%s%d.%02d%%" % [sign_str, mag / 100, mag % 100]


# ---------- 统计聚合 ----------

static func _new_accumulators(state: Dictionary) -> Dictionary:
	return {
		"hp_start": SkeletonGameState.player_hp(state),
		"hp_lost": 0,
		"battles": 0, "battles_blocked": 0, "battles_unassembled": 0,
		"encounters": 0, "pursuits": 0,
		"scavenges": 0, "items_looted": 0, "commodities_gathered": 0,
		"consumes": 0, "equips": 0, "learns": 0, "build_switches": 0,
		# **Q-1：第二条收益通道的两栏** —— 有几场仗掉了东西 / 一共掉了几件。**必须与 `scavenges`/
		# `items_looted` 分开记**：本 harness 交回的头号读数正是「搜刮与战利品的相对地位」，
		# 合并成一个总数就再也答不出那个问题（而 `items_end` 是两者之和，答的是印钞机那一问）。
		"spoils_battles": 0, "items_spoiled": 0,
		"boss_attempts": 0, "boss_wins": 0,
		# **BB2 的 charter 链记账**（全部是日戳/计数，`-1` = 从未发生 —— 与「第 0 天发生」分得开）：
		#   · `tiles_visited`  {tile_id: 第一次站上去的那一天}
		#   · `manual_in_bag_day` 行囊里第一次出现「能解锁某套还没解锁的 build」的秘籍是第几天
		#   · `unlock_days`    {build_id: 它第一次变成可选的那一天}
		#   · `build_days`     {build_id: 玩家第一次真的在练它的那一天}
		#   · `boss_by_build`  {按下挑战键时在练的那一套: [attempts, wins]}
		# **`unlock_days` 与 `build_days` 必须分开**：前者是「参悟到了」，后者是「按了改练」——
		# 在 `boss_rush` 上两者相邻得看不出差别，在 `boss_naive` 上前者可以有、后者永远没有。
		"tiles_visited": {}, "manual_in_bag_day": -1,
		"unlock_days": {}, "build_days": {}, "boss_by_build": {},
		# **EE1：处置发生率的两个分子**（只数真的改了 `player.loadout_id` 的那些）。
		#   · `swaps_to_counter` 换进克制 build 几次 · `swaps_back` 换回起手那套几次。
		# **`build_days` 答不了这一问**：它只记「第一次在练某套是第几天」，
		# 一条换了 12 次和一条换了 1 次在那张表里长得一模一样。
		"swaps_to_counter": 0, "swaps_back": 0,
		# **GG1：逐次挑战的三条等长数组**（`boss_attempt_days[i]` / `_hp[i]` / `_wins[i]` 说的是同一次）。
		#
		# **为什么两个标量不够**：`boss_attempts` / `boss_wins` 答不出「**第一次按下去就赢的占几成**」，
		# 而那个数**就是「一次都不许重试」那个世界的端到端胜率** —— 即任何「给重试加代价」的改动
		# 所能达到的下界。GG1 用它在写第一行产品代码之前就把那一族改动的效应上界算了出来：
		# 58 格 = **40 格第一次按就赢 + 14 格第一次按输了 + 4 格一次没按**，端到端 42/58 ——
		# **重试总共买到 2 格**，故上界是 ±2/58 = ±3.4pp，而 58 对样本的配对 CI 半宽本身就是 ±5.4pp。
		# 那一棒据此撤回了自己加的冷却机制（读数见 `reports/gg1_*.md`），**只留下这三条仪表**。
		#
		# `boss_attempt_days` 另外答了「败了之后隔几天才再按」（实测中位 20 天、最小 8 天 ——
		# 「无代价重试」这个说法本身是假的，气血经济一直在收这笔钱）；
		# `boss_attempt_hp` 是 EE1 §4.4 那张手抄「入场气血」表的机械化版本（两者逐位相同，见 GG1 留档）。
		#
		# **它们是纯仪表**：只进 `chain`（扫描行），**不进 state、不改一位 `final_hash`** ——
		# 这是 GG1 撤掉冷却之后仍然留下它们的判据（那次撤回撤掉的正是一个会改 `final_hash` 的存档键）。
		"boss_attempt_days": [], "boss_attempt_hp": [], "boss_attempt_wins": [],
		"boss_first_win_day": -1, "boss_first_win_build": "",
		# Y2：这一局按了几次「勉强起身」（每次 = 永久 −`COLLAPSE_HP_MAX_COST` 点气血上限）。
		# **它是本棒最要紧的一栏**：X6 之前这个数在每一份留档里恒等于「不存在」。
		"rallies": 0,
		# 空串 = 这一局一场都没真打起来（力竭挡下/装配失败都不算），扫描侧记作 `none`。
		"first_battle_result": "",
	}


static func _summarize(policy: String, run_seed: int, days: int, state: Dictionary,
		acc: Dictionary, samples: Array, log: Array, steps: int, stop_reason: String,
		absorbing: Dictionary, routes: Dictionary, item_defs: Dictionary) -> Dictionary:
	var days_reached: int = int(state.get("current_day", 0))
	var hp_end: int = SkeletonGameState.player_hp(state)
	var hp_start: int = int(acc["hp_start"])
	var items_end: int = _item_total(state)
	var record: Dictionary = SkeletonGameState.battle_record(state)
	var daily: Array = _daily_samples(samples)
	var satiety_start: int = int((daily[0] as Dictionary).get("satiety", SkeletonSurvivalTick.SATIETY_INITIAL)) \
		if not daily.is_empty() else SkeletonSurvivalTick.SATIETY_INITIAL
	var satiety_stock_start: int = int((daily[0] as Dictionary).get("satiety_stock", 0)) \
		if not daily.is_empty() else 0
	var satiety_end: int = SkeletonGameState.satiety(state)
	var satiety_stock_end: int = _satiety_stock(state, item_defs)
	var terminal_reached: bool = SkeletonGameState.is_run_terminal(state)
	return {
		"policy": policy,
		# D-17c：本键此前叫 `world_seed`（那时它只是世界流的根）。口径合并后它是**本局的 run seed**
		# —— 世界线与首战种子共用的那一个数，故改名。
		"run_seed": run_seed,
		"days_requested": days,
		"days_reached": days_reached,
		"steps": steps,
		"stop_reason": stop_reason,
		"absorbing": absorbing,
		"routes": {"farm": routes["farm"], "bleed": routes["bleed"], "boss": routes["boss"]},
		"hp_start": hp_start,
		"hp_end": hp_end,
		"hp_max": SkeletonGameState.player_hp_max(state),
		"hp_lost_total": int(acc["hp_lost"]),
		"hp_net_per_kday": _per_kday(hp_end - hp_start, days_reached),
		"satiety_start": satiety_start,
		"satiety_end": satiety_end,
		"satiety_stock_start": satiety_stock_start,
		"satiety_stock_end": satiety_stock_end,
		"satiety_reserve_start": _satiety_reserve(satiety_start, satiety_stock_start),
		"satiety_reserve_end": _satiety_reserve(satiety_end, satiety_stock_end),
		"satiety_floor_day": _satiety_floor_day(daily),
		"satiety_invariant": detect_satiety_net_positive_loop(samples, terminal_reached),
		"items_end": items_end,
		"items_per_kday": _per_kday(items_end, days_reached),
		"medicine_stock": _medicine_stock(state, item_defs),
		"battles": {
			"fought": int(acc["battles"]),
			"wins": int(record.get("wins", 0)),
			"losses": int(record.get("losses", 0)),
			"escapes": int(acc.get("result_escape", 0)),
			"timeouts": int(acc.get("result_timeout", 0)),
			"blocked_by_exhaustion": int(acc["battles_blocked"]),
			"unassembled": int(acc["battles_unassembled"]),
			"encounters_triggered": int(acc["encounters"]),
			"pursuits": int(acc["pursuits"]),
			"loss_streak": int(record.get("loss_streak", 0)),
			# 这一局**第一场**真打起来的仗打成了什么（`""` = 一场都没打起来）。见 `_fight` 里的说明。
			"first_result": String(acc.get("first_battle_result", "")),
		},
		"boss": {
			"attempts": int(acc["boss_attempts"]),
			"wins": int(acc["boss_wins"]),
			"defeated_count": SkeletonGameState.times_defeated(state, "npc.qinghe.boss_jingang"),
		},
		"actions": {
			"scavenges": int(acc["scavenges"]), "items_looted": int(acc["items_looted"]),
			"commodities_gathered": int(acc["commodities_gathered"]),
			"consumes": int(acc["consumes"]), "equips": int(acc["equips"]), "learns": int(acc["learns"]),
			"build_switches": int(acc["build_switches"]),
			# **Q-1：两条收益通道的相对地位就靠这两栏与上面 `items_looted` 对读。**
			"spoils_battles": int(acc.get("spoils_battles", 0)),
			"items_spoiled": int(acc.get("items_spoiled", 0)),
			# Y2：按了几次起身 + 这一局一共永久折损掉多少气血上限（后者是**测量而非推算** ——
			# 去问 `hp_max_scar` 本人，不写 `rallies × COLLAPSE_HP_MAX_COST`：那会是第二份成本口径）。
			"rallies": int(acc.get("rallies", 0)),
			"hp_max_scar": SkeletonGameState.hp_max_scar(state),
		},
		# **BB2：charter 那条链的逐环读数**（判读见 `_stamp_chain` 与 `chain_summary`）。
		"chain": {
			"tiles_visited": acc["tiles_visited"],
			"reached_boss_tile_day": int((acc["tiles_visited"] as Dictionary).get(
				SkeletonGameState.BOSS_TILE, -1)),
			"manual_in_bag_day": int(acc["manual_in_bag_day"]),
			"boss_build_unlocked_day": int((acc["unlock_days"] as Dictionary).get(BOSS_BUILD, -1)),
			"boss_build_in_use_day": int((acc["build_days"] as Dictionary).get(BOSS_BUILD, -1)),
			"unlock_days": acc["unlock_days"],
			"build_days": acc["build_days"],
			"boss_by_build": acc["boss_by_build"],
			"boss_attempts": int(acc["boss_attempts"]),
			"boss_wins": int(acc["boss_wins"]),
			"boss_first_win_day": int(acc["boss_first_win_day"]),
			"boss_first_win_build": String(acc["boss_first_win_build"]),
			# **EE1：处置发生率**（见 `_new_accumulators`）。放进 `chain` 而不是 `actions`，
			# 是因为 `scan_row` 把 `chain` 整块带进扫描行 —— 扫描模式下才看得见它，
			# 而扫描模式正是配对统计的输入。⚠️ **这两个键是本棒新增的**：
			# 与 BB2/CC1 的 `reports/raw/*.json` 逐格比对时，扫描行不再「整行」可比，
			# 逐格判据改为「CC1 那些键逐位一致 + `final_hash` 逐位一致」（留档里写清了）。
			"swaps_to_counter": int(acc.get("swaps_to_counter", 0)),
			"swaps_back": int(acc.get("swaps_back", 0)),
			# **GG1：逐次挑战的三条等长数组**（见 `_new_accumulators`）。同 EE1 那两个键一样进 `chain`，
			# 因为扫描行只带 `chain` 整块，而扫描模式正是配对统计的输入。
			# ⚠️ **这三个键是 GG1 新增的**：与 BB2/CC1/EE1 的 `reports/raw/*.json` 逐格比对时，
			# 判据仍是「既有那些键逐位一致 + `final_hash` 逐位一致」（EE1 §七.3 建议的显式键集尚未落地 ——
			# 这已经是第二次有人加键作废「整行」那条口径，第三次就该由不做它的人给理由）。
			"boss_attempt_days": acc["boss_attempt_days"],
			"boss_attempt_hp": acc["boss_attempt_hp"],
			"boss_attempt_wins": acc["boss_attempt_wins"],
		},
		"final_build": SkeletonGameState.current_loadout_id(state),
		"unlocked_builds": SkeletonGameState.unlocked_builds(state),
		"net_nonnegative_tail": _tail_net(daily),
		"final_hash": StateHash.of(state),
		"daily": daily,
		"log": log,
	}


static func _satiety_floor_day(daily: Array) -> int:
	for row in daily:
		if int((row as Dictionary).get("satiety", 1)) <= 0:
			return int((row as Dictionary).get("day", -1))
	return -1


## 后半程净收益（较弱的信号，允许 hp 振荡）：`{hp_net, items_net, nonnegative}`。
static func _tail_net(daily: Array) -> Dictionary:
	if daily.size() < 2:
		return {"hp_net": 0, "items_net": 0, "nonnegative": false}
	var mid: int = daily.size() / 2
	var a: Dictionary = daily[mid]
	var b: Dictionary = daily[-1]
	var hp_net: int = int(b["hp"]) - int(a["hp"])
	var items_net: int = int(b["items"]) - int(a["items"])
	return {"hp_net": hp_net, "items_net": items_net, "nonnegative": hp_net >= 0 and items_net > 0}


## 期望治疗库存 = Σ(持有数 × 该药回血量)，以及件数。**墓碑键（count 0）不计**。
static func _medicine_stock(state: Dictionary, item_defs: Dictionary) -> Dictionary:
	var total_heal: int = 0
	var count: int = 0
	for m in medicine_options(state, item_defs):
		var med: Dictionary = m
		count += int(med["count"])
		total_heal += int(med["count"]) * int(med["heal"])
	return {"count": count, "heal_total": total_heal}


## 行囊 `owned` 子树（形状不对 → 空）。
static func _owned(state: Dictionary) -> Dictionary:
	var inv: Variant = state.get(SkeletonGameState.INVENTORY_KEY, {})
	if typeof(inv) != TYPE_DICTIONARY:
		return {}
	var owned: Variant = (inv as Dictionary).get("owned", {})
	return owned if owned is Dictionary else {}


## 行装 `equipped` 子树（五个固定槽，形状不对 → 空）。
static func _equipped(state: Dictionary) -> Dictionary:
	var inv: Variant = state.get(SkeletonGameState.INVENTORY_KEY, {})
	if typeof(inv) != TYPE_DICTIONARY:
		return {}
	var equipped: Variant = (inv as Dictionary).get("equipped", {})
	return equipped if equipped is Dictionary else {}


## 行囊里的物品**总件数**（计数求和，墓碑键贡献 0 —— 同世界屏「行囊 N 件」的口径）。
static func _item_total(state: Dictionary) -> int:
	var total: int = 0
	var owned: Dictionary = _owned(state)
	for k in owned:
		total += maxi(int(owned[k]), 0)
	return total


## 两次独立跑是否逐位一致（final_hash + 全部统计 + 逐步日志；`daily`/`log` 也比，因为
## 「终态相同但过程不同」同样是确定性破坏）。
static func _runs_equal(a: Dictionary, b: Dictionary) -> bool:
	return String(a["final_hash"]) == String(b["final_hash"]) \
		and a["log"] == b["log"] \
		and a["daily"] == b["daily"] \
		and a["battles"] == b["battles"] \
		and a["absorbing"] == b["absorbing"] \
		and a["satiety_invariant"] == b["satiety_invariant"]


## 开跑前的内容前置：常量与真实内容对不上就别跑（否则报告里全是「策略从没解锁过 build」这种
## 看着像结论、其实是内容缺失的数字）。返回空串 = 通过。
static func _validate_content(item_defs: Dictionary, loot_tables: Dictionary) -> String:
	if item_defs.is_empty():
		return "物品目录为空（loot_lab data/items 加载失败？）"
	if loot_tables.is_empty():
		return "掉表目录为空（loot_lab data/loot 加载失败？）"
	if not SkeletonGameState.BUILD_CHOICES.has(BOSS_BUILD):
		return "BOSS_BUILD '%s' 不在 SkeletonGameState.BUILD_CHOICES —— boss_rush 永远改练不了" % [BOSS_BUILD]
	return ""


# =================================================================================================
# 参数解析（纯逻辑，可单测）
# =================================================================================================

## 解析 `--loopsim/--seed/--days/--policy/--out`。返回带 `error` 键（非空即失败）+ `policies`（已展开 all）。
static func _parse_args(argv: Array) -> Dictionary:
	return parse_args(argv)


## `_parse_args` 的可单测公共面（同 `shot_runner.parse_args` 的分工：纯逻辑公开、SceneTree 胶水不公开）。
##
## **`--seed` 与 `--seeds` 互斥且都不许为负**（同 `new_game` 对负 run seed 的前提：它会 push_error 回落
## `BASE_SEED` —— 那就成了「你要的那一局没跑，跑的是常量那一局」，又一份看着正常却与请求无关的产物）。
static func parse_args(argv: Array) -> Dictionary:
	var out: Dictionary = {
		"loopsim": false, "seed": DEFAULT_SEED, "days": -1, "policy": POLICY_ALL,
		"out": "", "help": false, "error": "", "policies": PackedStringArray(),
		# **AF2 实验开关**（见 `equippable_options`）。默认 false ⇒ 不给这个参数时逐位是今天的行为。
		"tagged_gear": false,
		# **AJ2 实验开关**（同上，见 `equippable_options` 的 `swap_gear` 段）：同槽换一件。
		"swap_gear": false,
		# 扫描模式：非空 = `--seeds` 给了一段 run seed（`seeds_spec` 原样留着进报告，供人复算命令行）。
		"seeds": PackedInt32Array(), "seeds_spec": "",
	}
	var seed_given: bool = false
	var i: int = 0
	while i < argv.size():
		var a: String = String(argv[i])
		match a:
			"--loopsim":
				out["loopsim"] = true
				i += 1
			"--tagged-gear":
				out["tagged_gear"] = true
				i += 1
			"--swap-gear":
				out["swap_gear"] = true
				i += 1
			"--seed", "--seeds", "--days", "--policy", "--out":
				if i + 1 >= argv.size():
					out["error"] = "%s 缺参数值" % [a]
					return out
				var val: String = String(argv[i + 1])
				i += 2
				match a:
					"--out": out["out"] = val
					"--policy":
						if val != POLICY_ALL and not ALL_POLICIES.has(val):
							out["error"] = "--policy 须是 %s 或 '%s'，得到 '%s'" % [
								", ".join(ALL_POLICIES), POLICY_ALL, val]
							return out
						out["policy"] = val
					"--seed":
						if not val.is_valid_int():
							out["error"] = "--seed 须为整数，得到 '%s'" % [val]
							return out
						if val.to_int() < 0:
							out["error"] = "--seed 须为非负整数（run seed 不得为负），得到 '%s'" % [val]
							return out
						seed_given = true
						out["seed"] = val.to_int()
					"--seeds":
						var span: Dictionary = parse_seed_span(val)
						if not String(span["error"]).is_empty():
							out["error"] = String(span["error"])
							return out
						out["seeds"] = span["seeds"]
						out["seeds_spec"] = val
					"--days":
						if not val.is_valid_int() or val.to_int() < 1:
							out["error"] = "--days 须为正整数，得到 '%s'" % [val]
							return out
						out["days"] = val.to_int()
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "未知参数 '%s'" % [a]
				return out
	if seed_given and not (out["seeds"] as PackedInt32Array).is_empty():
		out["error"] = "--seed 与 --seeds 互斥（前者跑一局、后者扫一段；同时给说不清你要哪个）"
		return out
	if not bool(out["help"]):
		if not bool(out["loopsim"]):
			out["error"] = "缺 --loopsim（本 harness 目前只有一种模式，须显式声明，同 combat --sim 惯例）"
		elif String(out["out"]).is_empty():
			out["error"] = "缺 --out <abs.json>"
	if int(out["days"]) < 1:
		out["days"] = DEFAULT_DAYS
	out["policies"] = ALL_POLICIES.duplicate() if String(out["policy"]) == POLICY_ALL \
		else PackedStringArray([String(out["policy"])])
	return out


## `"a..b"` / `"a..b:step"` → `{seeds: PackedInt32Array, error: String}`（纯函数，可单测）。
## 端点**都含**（`1..15:7` = `[1, 8, 15]`）。非负、`b >= a`、`step >= 1`、格数 ≤ `SCAN_MAX_SEEDS`。
##
## **为什么每一条都 fail-loud 而不是夹取**：一个被静默夹到合法值的范围会产出一份「格数对不上命令行」的
## 报告，而报告是拿来引用的 —— 同 `shot_runner` 反复在封的那条「产物看起来正常，只是不是你要的那个」。
static func parse_seed_span(raw: String) -> Dictionary:
	var bad: Dictionary = {"seeds": PackedInt32Array(), "error":
		"--seeds 须形如 <a>..<b> 或 <a>..<b>:<step>（非负整数、b ≥ a、step ≥ 1），得到 '%s'" % [raw]}
	var step_parts: PackedStringArray = raw.split(":")
	if step_parts.size() > 2:
		return bad
	var step: int = 1
	if step_parts.size() == 2:
		if not String(step_parts[1]).is_valid_int() or String(step_parts[1]).to_int() < 1:
			return bad
		step = String(step_parts[1]).to_int()
	var range_parts: PackedStringArray = String(step_parts[0]).split("..")
	if range_parts.size() != 2:
		return bad
	var lo_s: String = String(range_parts[0])
	var hi_s: String = String(range_parts[1])
	if not lo_s.is_valid_int() or not hi_s.is_valid_int():
		return bad
	var lo: int = lo_s.to_int()
	var hi: int = hi_s.to_int()
	if lo < 0 or hi < lo:
		return bad
	var count: int = (hi - lo) / step + 1
	if count > SCAN_MAX_SEEDS:
		return {"seeds": PackedInt32Array(), "error":
			"--seeds '%s' 会扫 %d 条，超过上限 %d（把 step 调大或把范围收窄）" % [raw, count, SCAN_MAX_SEEDS]}
	var seeds: PackedInt32Array = PackedInt32Array()
	var s: int = lo
	while s <= hi:
		seeds.append(s)
		s += step
	return {"seeds": seeds, "error": ""}


# =================================================================================================
# 报告渲染
# =================================================================================================

static func _render_markdown(doc: Dictionary) -> String:
	var lines: Array = []
	var results: Dictionary = doc["results"]
	var verdict: Dictionary = doc["verdict"]

	lines.append("# skeleton_lab --loopsim 闭环长期模拟报告")
	lines.append("")
	lines.append("> **它验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」**")
	lines.append("> （外部对抗评审 2026-07-26 给出的纪律，见 `reports/codex_review_d_group.md` §④）。")
	lines.append("> 模拟**驱动真实入口**（`move_to`/`can_scavenge`/`scavenge`/`can_act`/`world_battle_setup`/")
	lines.append("> `battle_context`/`consume_deltas`/`LtLootLedger`/`Reducer.apply`），不重新实现游戏循环。")
	lines.append("")
	lines.append("- run_seed: %d（**本局的种子**：世界流的根 **与** 首战种子共用它，同运行时；" % int(doc["run_seed"]))
	lines.append("  逐场战斗种子仍取 `next_seed` = `run_seed + battles_fought`）")
	lines.append("- days: %d" % int(doc["days_requested"]))
	lines.append("- policies: %s" % ", ".join(doc["policies_run"]))
	lines.append("- **`--tagged-gear`（AF2 实验开关）: %s**" % [
		"开（配装候选额外放行只带词条的装备，见 `equippable_options`）" if bool(doc.get("tagged_gear", false))
		else "关（默认 —— 与本开关落地之前的全部留档逐格可比）"])
	lines.append("- **`--swap-gear`（AJ2 实验开关）: %s**" % [
		"开（同槽换一件：净属性和严格更高才换，见 `equippable_options`）" if bool(doc.get("swap_gear", false))
		else "关（默认 —— 只填空槽、从不换装，与本开关落地之前的全部留档逐格可比）"])
	lines.append("- engine: %s" % String(doc["engine"]))
	lines.append("- 生成时间: %s" % String(doc["generated_at"]))
	lines.append("- 耗时: %d ms（含每条 policy 的二次确定性复跑）" % int(doc["elapsed_ms"]))
	lines.append("")

	lines.append("## 确定性")
	var det: Dictionary = doc["determinism"]
	lines.append("- 每条 policy 同 seed 独立跑两遍，`final_hash` / 逐步日志 / 日终采样 / 战斗统计 / 吸收态判定逐位一致：**%s**"
		% ["是" if bool(det["all_rerun_identical"]) else "否（见 push_error —— 硬 bug）"])
	for name in results:
		var r: Dictionary = results[name]
		lines.append("  - `%s`：`%s`" % [String(name), String(r["final_hash"])])
	lines.append("")

	lines.append("## 对比表（长期净收益）")
	lines.append("")
	lines.append("| policy | 存活天数 | 吸收态 | 每天净物品 | 每天净气血 | 期望治疗库存 | 战斗（打/胜/负/脱离） | boss |")
	lines.append("|---|---|---|---|---|---|---|---|")
	for row in (verdict["ranking"] as Array):
		var policy: String = String((row as Dictionary)["policy"])
		var r: Dictionary = results[policy]
		var b: Dictionary = r["battles"]
		var boss: Dictionary = r["boss"]
		var stock: Dictionary = r["medicine_stock"]
		lines.append("| `%s` | %d / %d%s | %s | %s | %s | %d 件 / 回血 %d | %d / %d / %d / %d | %d 战 %d 胜 |" % [
			policy, int(r["days_reached"]), int(r["days_requested"]),
			"" if String(r["stop_reason"]) == "days_reached" else "（%s）" % [String(r["stop_reason"])],
			_absorbing_label(r["absorbing"]),
			fixed3(int(r["items_per_kday"])), fixed3(int(r["hp_net_per_kday"])),
			int(stock["count"]), int(stock["heal_total"]),
			int(b["fought"]), int(b["wins"]), int(b["losses"]), int(b["escapes"]),
			int(boss["attempts"]), int(boss["wins"])])
	lines.append("")
	lines.append("> 「每天净物品/净气血」是**定点千分**折算（`值 × 1000 / 实际天数`，整数运算，硬约束 #3）。")
	lines.append("> 「存活天数」= 实际推进到的 `current_day`；括号里是提前停下的原因。")
	lines.append("")

	lines.append("## 温饱：无免费 net-positive 回路")
	lines.append("")
	for name in results:
		var sr: Dictionary = results[name]
		var inv: Dictionary = sr["satiety_invariant"]
		lines.append("- `%s`：**%s** · 温饱 %d→%d · 食物潜力 %d→%d · qualified windows %d%s" % [
			String(name), String(inv["verdict"]), int(sr["satiety_start"]), int(sr["satiety_end"]),
			int(sr["satiety_stock_start"]), int(sr["satiety_stock_end"]),
			int(inv.get("qualified_windows", 0)),
			" · %s" % [String(inv.get("reason", ""))] if inv.has("reason") else ""])
	lines.append("")
	lines.append("> `pass_terminal` 表示本局触底后由 total gate 截止；`pass` 表示所有有牙闭环窗口的")
	lines.append("> `satiety + authored 食物潜力` 都严格下降；`n_a` 不冒充通过；`fail` 会列出可复验窗口。")
	lines.append("")

	lines.append("## 判读")
	lines.append("")
	var best: String = String(verdict["best"])
	if not best.is_empty():
		var rb: Dictionary = results[best]
		lines.append("- **产出速率最高的是 `%s`**（每天 %s 件），它的气血账是每天 %s。" % [
			best, fixed3(int(rb["items_per_kday"])), fixed3(int(rb["hp_net_per_kday"]))])
	var free_riders: Array = verdict["free_production"]
	if free_riders.is_empty():
		lines.append("- **没有任何策略进入「免费生产吸收态」**（气血收支恒为 0 而物品线性增长）——")
		lines.append("  也就是说：在本次参数下，**每一条持续产出的策略都在持续付出气血**。这正是阶段 D 想要的形状。")
	else:
		lines.append("- ⚠️ **进入免费生产吸收态的策略：%s** —— 这是设计缺陷，不是玩法：" % [", ".join(free_riders)])
		for p in free_riders:
			var fr: Dictionary = (results[String(p)] as Dictionary)["absorbing"]
			lines.append("  - `%s`：第 %d → %d 天（%d 天）气血恒为 **%d**，物品净增 **%d** 件（每天 %s 件），窗口内零回血、**打过 %d 场仗** —— 即这几场仗的边际气血成本合计为 **0**。" % [
				String(p), int(fr["from_day"]), int(fr["to_day"]), int(fr["span_days"]),
				int(fr["hp_level"]), int(fr["items_gained"]), fixed3(int(fr["items_per_kday"])),
				int(fr["battles_in_window"])])
		lines.append("  **「等下去只会更好」的机制又回来了：损失不再随天数增长，而库存线性增长。**")
	var deadlocked: Array = verdict["deadlocked"]
	if not deadlocked.is_empty():
		lines.append("- **撞上死锁吸收态的策略：%s**（连续 %d 次动作一位状态都没改变）：" % [
			", ".join(deadlocked), STALL_LIMIT])
		for p in deadlocked:
			var dl: Dictionary = (results[String(p)] as Dictionary)["absorbing"]
			lines.append("  - `%s`：卡死在**第 %d 天**，气血 %d/%d，被挡的动作是 `%s`（%s）。" % [
				String(p), int(dl["day"]), int(dl["hp"]), int(dl["hp_max"]),
				String(dl["blocked_action"]), String(dl["detail"])])
	var lucky: Array = verdict["lucky_streak"]
	if not lucky.is_empty():
		lines.append("- **顺风期（不是吸收态）：%s** —— 有一段长窗口气血没动、物品在长，但**窗口内一场仗都没打**：" % [
			", ".join(lucky)])
		for p in lucky:
			var lk: Dictionary = (results[String(p)] as Dictionary)["absorbing"]
			lines.append("  - `%s`：第 %d → %d 天（%d 天）气血恒为 %d，物品 +%d，战斗 0 场 —— 不掉血是**没被点名**，不是掉不动。" % [
				String(p), int(lk["from_day"]), int(lk["to_day"]), int(lk["span_days"]),
				int(lk["hp_level"]), int(lk["items_gained"])])
	var sustaining: Array = verdict["self_sustaining"]
	if sustaining.is_empty():
		lines.append("- **没有任何策略在后半程「不亏」**（气血净变化 ≥0 且物品净增 >0）—— 代价仍在单调累积。")
	else:
		lines.append("- ⚠️ **后半程「不亏」的策略：%s**（气血净变化 ≥0 且物品净增 >0）。" % [", ".join(sustaining)])
		lines.append("  这不是吸收态（气血允许振荡），但它是**同一个病在上一层**：")
		lines.append("  若恢复品的掉落速率长期高于失血速率，「hp 是整局的有限预算」就再次失效 ——")
		lines.append("  只不过这一次它是被**药**而不是被**下界 0** 抵消掉的。逐条读数见下方各 policy 的「后半程净收益」。")
	lines.append("")

	lines.append("## 逐条 policy")
	for name in results:
		var r: Dictionary = results[name]
		var b: Dictionary = r["battles"]
		var acts: Dictionary = r["actions"]
		var tail: Dictionary = r["net_nonnegative_tail"]
		lines.append("")
		lines.append("### `%s`" % [String(name)])
		lines.append("")
		lines.append("- 路线：farm=%s · bleed=%s · boss=%s（**由真实网格算出，非硬编码**）" % [
			" ↔ ".join(r["routes"]["farm"]), " ↔ ".join(r["routes"]["bleed"]), " ↔ ".join(r["routes"]["boss"])])
		lines.append("- 停止：%s（第 %d 天，共 %d 步）" % [String(r["stop_reason"]), int(r["days_reached"]), int(r["steps"])])
		lines.append("- 气血：%d → %d（上限 %d，累计失血 %d）" % [
			int(r["hp_start"]), int(r["hp_end"]), int(r["hp_max"]), int(r["hp_lost_total"])])
		lines.append("- 温饱：%d → %d；食物潜力 %d → %d；不变量 `%s`" % [
			int(r["satiety_start"]), int(r["satiety_end"]), int(r["satiety_stock_start"]),
			int(r["satiety_stock_end"]), String((r["satiety_invariant"] as Dictionary)["verdict"])])
		lines.append("- 行囊：%d 件（搜刮 %d 次得 %d 件 / 货资 %d 份 · 服药 %d 次 · 配装 %d 次 · 参悟 %d 次 · 改练 %d 次）" % [
			int(r["items_end"]), int(acts["scavenges"]), int(acts["items_looted"]),
			int(acts.get("commodities_gathered", 0)),
			int(acts["consumes"]), int(acts["equips"]), int(acts["learns"]), int(acts["build_switches"])])
		lines.append("- 战斗：触发 %d 次遭遇（其中追捕 %d）→ 实打 %d 场（力竭挡下 %d · 装配失败 %d），连败 %d" % [
			int(b["encounters_triggered"]), int(b["pursuits"]), int(b["fought"]),
			int(b["blocked_by_exhaustion"]), int(b["unassembled"]), int(b["loss_streak"])])
		lines.append("- 已解锁 build：%s（在练 `%s`）" % [
			", ".join(PackedStringArray(r["unlocked_builds"])), String(r["final_build"])])
		lines.append("- 后半程净收益：气血 %+d · 物品 %+d → %s" % [
			int(tail["hp_net"]), int(tail["items_net"]),
			"不亏" if bool(tail["nonnegative"]) else "在亏"])
		lines.append("- 吸收态判定：%s" % [_absorbing_detail(r["absorbing"])])

	lines.append("")
	lines.append("## 这个 harness 看不见什么（诚实边界）")
	lines.append("")
	lines.append("- **只有几条写死的策略**：它证明「这几条里哪条最优」，不证明「不存在更优的下一条」。")
	lines.append("  真正的最优解搜索需要策略空间上的求解，本 harness 没有做 —— **`oracle_rollout` 也不是**")
	lines.append("  （它是 1 层枚举 + %d 天定策略 rollout，rollout 那一段仍是 `observable_greedy` 在走）。" % ORACLE_ROLLOUT_DAYS)
	lines.append("- **单条 run seed 的单次轨迹**：换一条 `--seed` 结论可能变（遭遇与战斗都是掷骰的）。")
	lines.append("  它给的是「这条政策在**这一局**上的长期账」，不是期望值 —— 期望值要 `--seeds a..b[:step]` 扫一段")
	lines.append("  （D-17c 起有了；⚠ 相邻种子不是独立样本，见那份报告顶部的告示）。")
	lines.append("- **信息可得性只被量了一次，而且是粗粒度的**：X2 起 `observable_greedy` 与 `oracle_rollout`")
	lines.append("  的生存差把「玩家看不见」这件事量成了一个数（见扫描模式的三分类），但它**不测 UI 好不好用**，")
	lines.append("  也不测玩家会不会**想到**该这么玩 —— 观察面策略是我按屏上印着的字写死的，不是人玩出来的。")
	lines.append("- **不看叙事/乐趣**：产出速率最高 ≠ 好玩。")
	lines.append("- **零磁盘副作用 = 不测存档往返**：读档续玩的游标续接由 `world_sim_runner` 与单测覆盖，不在此。")
	lines.append("- **「继续」那条路径不在循环里**：`_on_continue_requested` 仍是「读档 → 打一场演武 → 扣血」，")
	lines.append("  是 D-15 之后唯一的菜单战斗入口。本 harness 模拟的是**「新游戏 → 世界」**那条 ——")
	lines.append("  **D-15 起它正是真实主入口**（新游戏直接落世界屏、满血 `hp_max`、`next_seed` = **本局的 run seed**，")
	lines.append("  D-17a 之前那里恒是 `BASE_SEED`），故下面的读数是玩家真会遇到的，不是 harness 自己挑的一个方便起点。")
	lines.append("  **唯一的差别是 run seed 从哪儿来**：运行时读一次时钟，这里由 `--seed` 显式给 —— 换句话说")
	lines.append("  这份留档量的是「一局玩家真能玩到的游戏」，而不是 D-17c 之前那种「世界 N + 首战 1」的嵌合体。")
	lines.append("- **战斗内部一个字都没看**：本 harness 只读 `report.result` 与 `outcome`，不问「为什么输」。")
	lines.append("  一场仗是被秒杀还是缠斗到最后一回合，在这里是同一个 `lose`。要那一层去 combat 的 `--sim`。")
	return "\n".join(lines) + "\n"


## 扫描模式的 md。**顺序是刻意的**：先放死锁率（读者最该先看见的那个数）、再放接线门
## （附带「它是接线门不是疗效门」那句话）、最后才是分布明细。有效样本量的限制放在最前面的告示里，
## 因为**引用这份报告的人多半只读前 20 行**。
static func _render_scan_markdown(doc: Dictionary) -> String:
	var lines: Array = []
	var scans: Dictionary = doc["scans"]
	var seeds: PackedInt32Array = doc["seeds"]

	lines.append("# skeleton_lab --loopsim 跨 run seed 分布扫描")
	lines.append("")
	lines.append("> **口径（D-17c 合并）**：`--seed`/`--seeds` 给的是**本局的 run seed** —— 它同时是")
	lines.append("> **世界流的根**与**首战的种子**（`new_game(run_seed)` 播 `next_seed`，`run_seed(state)` 开世界流），")
	lines.append("> 与运行时按「新游戏」时注入一个时钟值所发生的事逐行相同。")
	lines.append("> 模拟**驱动真实入口**，不重新实现游戏循环。")
	lines.append("")
	lines.append("> ⚠️ **有效样本量小于格数 —— 相邻种子不是独立样本。**")
	lines.append("> 战斗种子是 `run_seed + battles_fought` 的**等差数列**，故 run k 的战斗序列与 run k+1")
	lines.append("> **逐项错位重叠**（run k 的第 2 场 = run k+1 的第 1 场）。`1..200:7` 这种**稀疏梯**才谈得上")
	lines.append("> 「N 个样本」；`1..29:1` 的 29 条实际重叠严重。真正的独立抽样要从 `RngService.stream(\"battle\")`")
	lines.append("> 抽（D-17 设计评议记的代价 #4，不在本棒范围）。下面每个百分比都要按这一条打折读。")
	lines.append("")
	lines.append("- seeds: `%s` → %d 条（%s）" % [
		String(doc["seeds_spec"]), seeds.size(), _seed_list_str(seeds)])
	lines.append("- days: %d" % int(doc["days_requested"]))
	lines.append("- policies: %s" % ", ".join(doc["policies_run"]))
	lines.append("- **`--tagged-gear`（AF2 实验开关）: %s**%s" % [
		"开" if bool(doc.get("tagged_gear", false)) else "关（默认 —— 与本开关落地之前的全部留档逐格可比）",
		"　← 配装候选额外放行「四维一个数都不改、只带词条」的装备（见 `equippable_options`）"
			if bool(doc.get("tagged_gear", false)) else ""])
	lines.append("- **`--swap-gear`（AJ2 实验开关）: %s**%s" % [
		"开" if bool(doc.get("swap_gear", false)) else "关（默认 —— 只填空槽、从不换装，既有留档逐格可比）",
		"　← 同槽换一件：只放行净属性和**严格更高**的那一件（见 `equippable_options`）"
			if bool(doc.get("swap_gear", false)) else ""])
	lines.append("- engine: %s" % String(doc["engine"]))
	lines.append("- 生成时间: %s" % String(doc["generated_at"]))
	lines.append("- 耗时: %d ms（含每一格的二次确定性复跑）" % int(doc["elapsed_ms"]))
	lines.append("- 确定性：每一格同 run seed 独立跑两遍逐位一致：**%s**" % [
		"是" if bool((doc["determinism"] as Dictionary)["all_rerun_identical"]) else "否（见 push_error —— 硬 bug）"])
	lines.append("")

	lines.append_array(_render_triage_lines(doc.get("triage", {"available": false})))

	lines.append("## 头号读数：终局死锁率")
	lines.append("")
	lines.append("| policy | 格数 | 走进终局死锁 | 死锁率 | 存活天数中位数 | 存活天数取值集合 size |")
	lines.append("|---|---|---|---|---|---|")
	for name in scans:
		var sc: Dictionary = scans[name]
		lines.append("| `%s` | %d | %d | **%s** | %d | %d |" % [
			String(name), int(sc["seeds_count"]), int(sc["deadlock_count"]),
			percent_bp(int(sc["deadlock_rate_bp"])), int(sc["days_median"]),
			int(sc["days_distinct_count"])])
	lines.append("")

	lines.append("## 温饱不变量")
	lines.append("")
	lines.append("| policy | pass | qualified windows | verdict counts | fail seeds |")
	lines.append("|---|---|---|---|---|")
	for name in scans:
		var sinv: Dictionary = (scans[name] as Dictionary)["satiety_invariant"]
		lines.append("| `%s` | %s | %d | %s | %s |" % [
			String(name), "是" if bool(sinv["pass"]) else "**否**",
			int(sinv["qualified_windows"]), _tally_str(sinv["counts"]),
			_int_list_str(sinv["fail_seeds"])])
	lines.append("")
	lines.append("> `n_a` 与 `pass_terminal` 分开计数；本表只声称已扫描 seed/policy/window 中零违反，")
	lines.append("> 不声称穷尽所有可能策略。")
	lines.append("")

	lines.append_array(_render_chain_lines(scans))

	lines.append("## 接线门（**不是疗效门**）")
	lines.append("")
	lines.append("> 判据：存活天数的**取值集合 size ≥ %d**（D-17 设计评议按 `--seeds 1..200:7 --days 60`" % WIRING_GATE_MIN_DISTINCT_DAYS)
	lines.append("> `--policy greedy_near` 那 29 条钉的）。**它不能被失败值满足**：run seed 完全没接 → size = **1**；")
	lines.append("> 只接了战斗线（D-17a 之前的半成品）→ 实测 44 条塌成 4 个取值 `{2, 8, 41, 60}`，size = **4**。")
	lines.append("> **只有世界流也真的换了根，取值才可能散开。**")
	lines.append(">")
	lines.append("> ⚠️ **它绿了只说明「run seed 真的同时喂到了两条线」，一个字都不说明「死锁修好了」。**")
	lines.append("> 死锁那件事在上一张表里，而 D-17 按设计**刻意不修它**（见 STATUS 顶部那张 A/B/C 三候选表）。")
	lines.append("")
	for name in scans:
		var g: Dictionary = (scans[name] as Dictionary)["wiring_gate"]
		if not bool(g.get("applicable", true)):
			lines.append("- `%s`：取值集合 size = **%d** → **N/A**（%s）" % [
				String(name), int(g["distinct_days"]), String(g.get("reason", "不适用"))])
		else:
			lines.append("- `%s`：取值集合 size = **%d**（需 ≥ %d）→ **%s**" % [
				String(name), int(g["distinct_days"]), int(g["threshold"]),
				"通过" if bool(g["pass"]) else "不通过（run seed 没有真的换掉整整一局）"])
	lines.append("")

	for name in scans:
		var sc2: Dictionary = scans[name]
		lines.append("## `%s`" % [String(name)])
		lines.append("")
		lines.append("- 存活天数取值集合（%d 个）：%s" % [
			int(sc2["days_distinct_count"]), _int_list_str(sc2["days_distinct"])])
		lines.append("- 存活天数：最小 %d · 中位数 **%d** · 最大 %d" % [
			int(sc2["days_min"]), int(sc2["days_median"]), int(sc2["days_max"])])
		lines.append("- 首战（分母 = 真打起来的 %d 局）：胜率 **%s** · 负率 %s —— %s" % [
			int(sc2["first_battle_fought"]), percent_bp(int(sc2["first_battle_win_rate_bp"])),
			percent_bp(int(sc2["first_battle_loss_rate_bp"])), _tally_str(sc2["first_battle"])])
		lines.append("- 吸收态命中：%s" % [_tally_str(sc2["absorbing"])])
		lines.append("")
		lines.append("死锁日直方图（第几天卡死 → 几条世界线）：")
		lines.append("")
		var hist: Array = sc2["deadlock_histogram"]
		if hist.is_empty():
			lines.append("- （无死锁）")
		else:
			for h in hist:
				var row: Dictionary = h
				lines.append("- 第 %3d 天：%s（%d 条）" % [
					int(row["value"]), "#".repeat(int(row["count"])), int(row["count"])])
		lines.append("")
		lines.append("逐条 run seed：")
		lines.append("")
		lines.append("| run seed | 存活天数 | 停止原因 | 吸收态 | 温饱终值/门 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |")
		lines.append("|---|---|---|---|---|---|---|---|---|---|")
		for r in (sc2["runs"] as Array):
			var row2: Dictionary = r
			lines.append("| %d | %d | %s | %s | %s | %s | %d | %d | %d | `%s` |" % [
				int(row2["run_seed"]), int(row2["days_reached"]), String(row2["stop_reason"]),
				String(row2["absorbing"]),
				"%d/%s" % [int(row2["satiety_end"]), String(row2["satiety_invariant"])],
				String(row2["first_battle"]), int(row2["hp_end"]), int(row2["items_end"]),
				int(row2["battles_fought"]), String(row2["final_hash"]).substr(0, 12)])
		lines.append("")

	lines.append("## 这个扫描看不见什么（诚实边界）")
	lines.append("")
	lines.append("- **跑出一个分布 ≠ 这个分布说明了什么。** 它量的是「在这几条写死的策略下、这一段 run seed 上，")
	lines.append("  玩家会在第几天走进死局」——**不回答**「这比 D-17 之前好在哪」（那要看死锁率与取值集合两栏一起读），")
	lines.append("  更不回答「好得够不够」（那是用户拍板 A/B/C 的事）。")
	lines.append("- **相邻种子重叠**（见顶部告示）：每一个百分比的置信度都低于它的位数看上去那样。")
	lines.append("- **只有写死的几条策略**：它证明「这几条里哪条走得远」，不证明「不存在更优的第 N+1 条」。")
	lines.append("  X2 之后这一条要读得更小心：`oracle_rollout` **不是最优策略**（1 层枚举 + %d 天定策略 rollout），" % ORACLE_ROLLOUT_DAYS)
	lines.append("  故「内容太难 / 缺终局语义」两类是**上界**，「脚本不好」那一类是**下界**。")
	lines.append("- **观察面的边界是本文件里的一份白名单，不是一个类型**：仓库里没有「玩家可见状态」这一层，")
	lines.append("  `observable_ctx` 自己是吃整份 `state` 的 —— 靠签名门（收不到 `rng`）+ 键白名单 + 复用世界屏的")
	lines.append("  披露函数三条门守着，**不是靠类型系统**。见该函数头「它做不到的隔离」。")
	lines.append("- **不看叙事与乐趣 / 战斗内部一个字都没看**（同单局模式的边界）。")
	lines.append("- **零磁盘副作用 = 不测存档往返**：run seed 的存档往返由 `test_game_state` 的毫秒往返门覆盖，不在此。")
	lines.append("- **逐步日志不进本产物**：要看某一条世界线上「第几步发生了什么」，单独 `--seed <那一条>` 再跑一次。")
	return "\n".join(lines) + "\n"


## **charter 那条链那一段的 md**（BB2 的头号交付）。**逐环列，端到端那一格只是最后一列** ——
## 报告要能一眼看出「卡在哪一环」，而不是只看得到一个「走不通」。
static func _render_chain_lines(scans: Dictionary) -> Array:
	var lines: Array = []
	lines.append("## charter 那条链：每一环各自的通过率")
	lines.append("")
	lines.append("> charter「核心乐趣验证」：**「我为了打一个 boss，愿意去刷一个地点、找一条线索、")
	lines.append("> 换一套 build、尝试一个逃课方案。」** 下表把它拆成四环，**每一栏的分母都是格数**")
	lines.append("> （不是上一环的通过数），故环与环之间的差就是那一环吃掉的量。")
	lines.append(">")
	lines.append("> **最后两列是这张表的全部意义**：`打赢过` 包含「穿起手那套赢的」，")
	lines.append("> `换了 build 之后赢` 才是 charter 那句话的分子。**两者相等 = 那句话在机制上为假。**")
	lines.append("")
	lines.append("| policy | 走到过破庙 | 秘籍到手 | 参悟解锁 | 真的改练 | 挑战过 | 打赢过 | 换了 build 之后赢 |")
	lines.append("|---|---|---|---|---|---|---|---|")
	for name in scans:
		var cv: Variant = (scans[name] as Dictionary).get("chain", {})
		var c: Dictionary = cv if cv is Dictionary else {}
		if c.is_empty():
			continue
		var total: int = int(c["seeds_count"])
		lines.append("| `%s` | %d/%d %s | %d/%d %s | %d/%d %s | %d/%d %s | %d/%d %s | %d/%d %s | **%d/%d %s** |" % [
			String(name),
			int(c["reached_boss_tile"]), total, percent_bp(int(c["reached_boss_tile_bp"])),
			int(c["manual_in_bag"]), total, percent_bp(int(c["manual_in_bag_bp"])),
			int(c["boss_build_unlocked"]), total, percent_bp(int(c["boss_build_unlocked_bp"])),
			int(c["boss_build_in_use"]), total, percent_bp(int(c["boss_build_in_use_bp"])),
			int(c["boss_attempted"]), total, percent_bp(int(c["boss_attempted_bp"])),
			int(c["boss_won"]), total, percent_bp(int(c["boss_won_bp"])),
			int(c["won_with_counter_build"]), total, percent_bp(int(c["won_with_counter_build_bp"]))])
	lines.append("")
	lines.append("各环第一次发生在第几天（中位数，只统计真的发生过的那些局）：")
	lines.append("")
	lines.append("| policy | 走到破庙 | 秘籍到手 | 改练 | 首胜 |")
	lines.append("|---|---|---|---|---|")
	for name in scans:
		var cv2: Variant = (scans[name] as Dictionary).get("chain", {})
		var c2: Dictionary = cv2 if cv2 is Dictionary else {}
		if c2.is_empty():
			continue
		# **一次都没发生过就印 `—`，不印中位数 0** —— `_median([])` 返 0，而「第 0 天改练的」
		# 与「一次都没改练过」在报告里长得一模一样。这正是本仓反复翻车的那个形状
		# （一个看起来正常、其实与事实无关的数字），故这里由计数那一栏把它挡掉。
		lines.append("| `%s` | %s | %s | %s | %s |" % [
			String(name),
			_day_or_dash(int(c2["reached_boss_tile"]), int(c2["reached_boss_tile_day_median"])),
			_day_or_dash(int(c2["manual_in_bag"]), int(c2["manual_in_bag_day_median"])),
			_day_or_dash(int(c2["boss_build_in_use"]), int(c2["boss_build_in_use_day_median"])),
			_day_or_dash(int(c2["boss_won"]), int(c2["boss_first_win_day_median"]))])
	lines.append("")
	lines.append("**逐 build 的 boss 胜率**（分母 = 按下挑战键的次数，按下那一刻在练哪一套就记哪一栏）：")
	lines.append("")
	lines.append("| policy | build | 挑战次数 | 胜 | 胜率 |")
	lines.append("|---|---|---|---|---|")
	var any_row: bool = false
	for name in scans:
		var cv3: Variant = (scans[name] as Dictionary).get("chain", {})
		var c3: Dictionary = cv3 if cv3 is Dictionary else {}
		if c3.is_empty():
			continue
		for row in (c3["per_build"] as Array):
			var b: Dictionary = row
			any_row = true
			lines.append("| `%s` | `%s`%s | %d | %d | **%s** |" % [
				String(name), String(b["build"]),
				" ← 克制" if bool(b["is_counter_build"]) else "",
				int(b["attempts"]), int(b["wins"]), percent_bp(int(b["win_rate_bp"]))])
	if not any_row:
		lines.append("| — | — | 0 | 0 | — |")
	lines.append("")
	# **EE1：处置发生率**（棒书对「报无效应」那一支的硬要求）。
	# **它与上面那张链表回答的不是同一个问题**：链表的「真的改练」一栏是**一个布尔的第一次**
	# （`build_days` 的日戳），而这里是**次数**与**方向**。一条「换进去从不换回来」的策略
	# 在链表上与一条「每战换进去、打完换回来」的策略**长得一模一样**。
	lines.append("**换 build 这个动作真的发生了几次（EE1）**——`换回来` 那一列是 `boss_swapper` 的定义性动作：")
	lines.append("")
	lines.append("| policy | 换进克制 build（局数 / 总次数） | **换回起手（局数 / 总次数）** |")
	lines.append("|---|---|---|")
	for name in scans:
		var cv4: Variant = (scans[name] as Dictionary).get("chain", {})
		var c4: Dictionary = cv4 if cv4 is Dictionary else {}
		if c4.is_empty():
			continue
		var total4: int = int(c4["seeds_count"])
		lines.append("| `%s` | %d/%d %s · %d 次 | **%d/%d %s · %d 次** |" % [
			String(name),
			int(c4.get("runs_swapped_in", 0)), total4,
			percent_bp(int(c4.get("runs_swapped_in_bp", 0))), int(c4.get("swaps_to_counter_total", 0)),
			int(c4.get("runs_swapped_back", 0)), total4,
			percent_bp(int(c4.get("runs_swapped_back_bp", 0))), int(c4.get("swaps_back_total", 0))])
	lines.append("")
	return lines


## 「这一环发生过 `count` 次，中位数第 `day` 天」→ 报告里的一格。**`count == 0` 印 `—` 不印 `0`。**
static func _day_or_dash(count: int, day: int) -> String:
	return "—" if count <= 0 else str(day)


## **三分类那一段的 md**（X2 的头号交付；三条 policy 没齐跑就照实说「没产」，不摆一个半成品分类）。
static func _render_triage_lines(triage_doc: Dictionary) -> Array:
	var lines: Array = []
	# **标题里那个数必须是本次实测的分母，不许写死。** Y2 抓到它写着字面量 `21`（X2 那次的读数），
	# 于是 Y2 自己那份报告的标题印成了「21 次死亡的三分类」而实测只有 **2** 次 ——
	# **一份报告的标题在说一个不属于它的数**，正是 X5 那一整组「陈旧事实」要杀的形状。
	lines.append("## 头号交付：%s 次死亡的三分类（同一 seed 上三者的生存差）" % [
		str(int(triage_doc.get("greedy_deaths", 0))) if bool(triage_doc.get("available", false))
			else "（本次没产）"])
	lines.append("")
	if not bool(triage_doc.get("available", false)):
		lines.append("- **本次没产分类**：%s。" % [String(triage_doc.get("reason", "未知原因"))])
		lines.append("  三分类要 `%s` 三条**在同一段 run seed 上**齐跑（`--policy all` 或显式点名）。" % [
			", ".join(TRIAGE_POLICIES)])
		lines.append("")
		return lines
	var classes: Dictionary = triage_doc["classes"]
	lines.append("> **名字没撒谎**：`%s` 是**%d 步前瞻**的规则贪心（只吃世界屏真的渲染出来的字段），" % [
		POLICY_OBSERVABLE, 0])
	lines.append("> `%s` 是 **1 层枚举 + %d 天定策略 rollout**（每个能按的动作各真按一遍，再用" % [
		POLICY_ORACLE, ORACLE_ROLLOUT_DAYS])
	lines.append("> `%s` 从各自的结果往下真跑，比谁活得好）。**两条都不是最优策略**，" % [POLICY_OBSERVABLE])
	lines.append("> 故「内容太难 / 缺终局语义」两类是**上界**（更强的策略只会把它们变小），")
	lines.append("> 「脚本不好」那一类是**下界**（更强的策略只会把它变大）。")
	lines.append("")
	lines.append("| 分类 | 判据（**从上往下第一条命中的算数**）| 条数 | 意味着 |")
	lines.append("|---|---|---|---|")
	lines.append("| `%s` | **观察面活下来了** | **%d** | **不是真发现** —— 只看世界屏就躲得过 |" % [
		DEATH_CLASS_SCRIPT, int(classes[DEATH_CLASS_SCRIPT])])
	lines.append("| `%s` | 观察面死、前瞻活 | **%d** | 玩家有能力但看不见 → 补 UI/情报 |" % [
		DEATH_CLASS_INFO, int(classes[DEATH_CLASS_INFO])])
	lines.append("| `%s` | 两条都死，但死局清扫**找得到**能改状态的动作 | **%d** | 调内容（遭遇难度/掉表/tile 布局）|" % [
		DEATH_CLASS_CONTENT, int(classes[DEATH_CLASS_CONTENT])])
	lines.append("| `%s` | 两条都死，且清扫**一个动作都改不动** | **%d** | **这才是「气血归零之后该发生什么」（A/B/C）的证据** |" % [
		DEATH_CLASS_ENDGAME, int(classes[DEATH_CLASS_ENDGAME])])
	lines.append("")
	lines.append("- 格数 %d；其中 `greedy_near` 走进死锁 **%d** 条（上表四类之和）。" % [
		int(triage_doc["seeds_count"]), int(triage_doc["greedy_deaths"])])
	lines.append("- 逐档计数（含 `%s` = `greedy_near` 本来就没死的那些）：%s" % [
		DEATH_CLASS_NONE, _tally_str(triage_doc["counts"])])
	lines.append("")
	lines.append("逐条 run seed（`—` = 没走进死锁）：")
	lines.append("")
	lines.append("| run seed | 分类 | `greedy_near` | `%s` | `%s` | 前瞻卡死时还有没有出路 |" % [
		POLICY_OBSERVABLE, POLICY_ORACLE])
	lines.append("|---|---|---|---|---|---|")
	for r in (triage_doc["rows"] as Array):
		var row: Dictionary = r
		lines.append("| %d | `%s` | %s | %s | %s | %s |" % [
			int(row["run_seed"]), String(row["class"]),
			_triage_cell(int(row["greedy_days"]), String(row["greedy_absorbing"])),
			_triage_cell(int(row["observable_days"]), String(row["observable_absorbing"])),
			_triage_cell(int(row["oracle_days"]), String(row["oracle_absorbing"])),
			("**无出路**" if bool(row["oracle_no_out"]) else "有动作可按")
				if String(row["oracle_absorbing"]) == "deadlock" else "—"])
	lines.append("")
	return lines


## 一格三分类读数：死锁 → 「第 N 天卡死」；活着 → 「N 天」。
static func _triage_cell(days: int, absorbing: String) -> String:
	return "第 %d 天卡死" % [days] if absorbing == "deadlock" else "%d 天 —" % [days]


## `[1, 8, 15]` → `"1, 8, 15"`（超过 12 条只显示首尾，免得报告头被一行数字撑爆）。
static func _seed_list_str(seeds: PackedInt32Array) -> String:
	if seeds.size() <= 12:
		return _int_list_str(Array(seeds))
	return "%d, %d, … , %d" % [int(seeds[0]), int(seeds[1]), int(seeds[-1])]


static func _int_list_str(values: Array) -> String:
	var parts: PackedStringArray = PackedStringArray()
	for v in values:
		parts.append(str(int(v)))
	return ", ".join(parts)


## `[{name, count}]` → `"win 3 · lose 25 · none 1"`。
static func _tally_str(tally: Array) -> String:
	var parts: PackedStringArray = PackedStringArray()
	for t in tally:
		parts.append("%s %d" % [String((t as Dictionary)["name"]), int((t as Dictionary)["count"])])
	return " · ".join(parts) if not parts.is_empty() else "（无）"


static func _absorbing_label(absorbing: Dictionary) -> String:
	match String(absorbing.get("kind", "none")):
		"free_production":
			return "⚠️ 免费生产（气血恒 %d）" % [int(absorbing.get("hp_level", 0))]
		"deadlock":
			return "死锁（第 %d 天）" % [int(absorbing.get("day", 0))]
		"lucky_streak":
			return "顺风期（恒 %d，0 战）" % [int(absorbing.get("hp_level", 0))]
	return "无"


static func _absorbing_detail(absorbing: Dictionary) -> String:
	match String(absorbing.get("kind", "none")):
		"free_production":
			return "**免费生产吸收态** —— 第 %d→%d 天（%d 天）气血恒为 %d、物品 +%d、零回血" % [
				int(absorbing["from_day"]), int(absorbing["to_day"]), int(absorbing["span_days"]),
				int(absorbing["hp_level"]), int(absorbing["items_gained"])]
		"deadlock":
			var sweep: Dictionary = absorbing.get("dead_end_sweep", {})
			var out_str: String = ""
			if not sweep.is_empty():
				out_str = "；死局清扫（处境 `%s`%s）：游戏此刻给得出 %d 个动作、其中 %d 个按得动，%s" % [
					String(sweep.get("tier", "")),
					"，还能起身 %d 次" % [int(sweep.get("rallies_left", 0))]
						if bool(sweep.get("can_rally", false)) else "",
					int(sweep["offered"]), int(sweep["executable"]),
					"**没有任何一个能改变一位状态 —— 规则此刻不提供出路**" if bool(sweep["no_out"])
						else "能改变状态的有：%s" % [", ".join(PackedStringArray(sweep["changed_actions"]))]]
			return "**死锁吸收态** —— 第 %d 天气血 %d/%d，`%s` 被挡（%s）%s" % [
				int(absorbing["day"]), int(absorbing["hp"]), int(absorbing["hp_max"]),
				String(absorbing["blocked_action"]), String(absorbing["detail"]), out_str]
		"lucky_streak":
			return "顺风期（**非**吸收态）—— 第 %d→%d 天（%d 天）气血恒为 %d、物品 +%d，但窗口内 0 场战斗" % [
				int(absorbing["from_day"]), int(absorbing["to_day"]), int(absorbing["span_days"]),
				int(absorbing["hp_level"]), int(absorbing["items_gained"])]
	return "无（%s）" % [String(absorbing.get("reason", "未触发任一判据"))]


# =================================================================================================
# SceneTree 胶水（不单测，同 sim_runner/shot_runner 的 orchestrator 不测惯例）
# =================================================================================================

static func _md_path(out_path: String) -> String:
	if out_path.to_lower().ends_with(".json"):
		return out_path.substr(0, out_path.length() - 5) + ".md"
	return out_path + ".md"


static func _write_text(path: String, text: String) -> bool:
	var f: FileAccess = FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		push_error("LoopSimRunner: 无法写入 %s（FileAccess 错误 %d）" % [path, FileAccess.get_open_error()])
		return false
	f.store_string(text)
	f.close()
	return true


func _fail(msg: String) -> void:
	push_error("LoopSimRunner: " + msg)
	print("[loopsim] 失败：", msg)
	quit(1)


func _print_summary(doc: Dictionary, out_path: String, md_path: String) -> void:
	var results: Dictionary = doc["results"]
	var verdict: Dictionary = doc["verdict"]
	print("=== skeleton_lab --loopsim ===")
	print("engine       : ", String(doc["engine"]))
	print("run_seed     : %d（days=%d；世界流根 = 首战种子，同运行时）" % [
		int(doc["run_seed"]), int(doc["days_requested"])])
	print("耗时         : %d ms（含每条 policy 的二次确定性复跑）" % int(doc["elapsed_ms"]))
	print("确定性       : %s" % ["逐位一致" if bool((doc["determinism"] as Dictionary)["all_rerun_identical"]) else "不一致（硬 bug）"])
	print("")
	print("policy           天数   吸收态            物品/天  气血/天  药(件/回血)  战(打/胜/负)  boss  final_hash")
	for row in (verdict["ranking"] as Array):
		var policy: String = String((row as Dictionary)["policy"])
		var r: Dictionary = results[policy]
		var b: Dictionary = r["battles"]
		var stock: Dictionary = r["medicine_stock"]
		print("%-16s %4d   %-16s %7s  %7s  %3d/%-6d  %2d/%2d/%2d     %d/%d  %s" % [
			policy, int(r["days_reached"]), _absorbing_label(r["absorbing"]),
			fixed3(int(r["items_per_kday"])), fixed3(int(r["hp_net_per_kday"])),
			int(stock["count"]), int(stock["heal_total"]),
			int(b["fought"]), int(b["wins"]), int(b["losses"]),
			int((r["boss"] as Dictionary)["attempts"]), int((r["boss"] as Dictionary)["wins"]),
			String(r["final_hash"])])
	print("")
	for p in verdict["deadlocked"]:
		var dl: Dictionary = (results[String(p)] as Dictionary)["absorbing"]
		print("死锁: %s —— 第 %d 天，气血 %d/%d，`%s` 被挡（%s）" % [
			String(p), int(dl["day"]), int(dl["hp"]), int(dl["hp_max"]),
			String(dl["blocked_action"]), String(dl["detail"])])
	for p in verdict["free_production"]:
		var fr: Dictionary = (results[String(p)] as Dictionary)["absorbing"]
		print("⚠ 免费生产: %s —— 第 %d→%d 天气血恒为 %d，物品 +%d（每天 %s 件）" % [
			String(p), int(fr["from_day"]), int(fr["to_day"]), int(fr["hp_level"]),
			int(fr["items_gained"]), fixed3(int(fr["items_per_kday"]))])
	print("")
	print("JSON         : ", out_path)
	print("报告 md      : ", md_path)


func _print_scan_summary(doc: Dictionary, out_path: String, md_path: String) -> void:
	var scans: Dictionary = doc["scans"]
	print("=== skeleton_lab --loopsim（跨 run seed 分布扫描）===")
	print("engine       : ", String(doc["engine"]))
	print("seeds        : %s → %d 条（days=%d）" % [
		String(doc["seeds_spec"]), (doc["seeds"] as PackedInt32Array).size(), int(doc["days_requested"])])
	print("tagged-gear  : %s" % ["开（AF2 实验开关）" if bool(doc.get("tagged_gear", false)) else "关（默认）"])
	print("swap-gear    : %s" % ["开（AJ2 实验开关）" if bool(doc.get("swap_gear", false)) else "关（默认）"])
	print("耗时         : %d ms（含每一格的二次确定性复跑）" % int(doc["elapsed_ms"]))
	print("确定性       : %s" % ["逐位一致" if bool((doc["determinism"] as Dictionary)["all_rerun_identical"]) else "不一致（硬 bug）"])
	print("⚠ 有效样本量 : 战斗种子是 run_seed+battles_fought 的等差数列 —— 相邻种子逐项错位重叠，不是独立样本")
	print("")
	print("policy           格数  死锁数  死锁率   天数中位  取值集合size  接线门(需≥%d)  首战胜率" % WIRING_GATE_MIN_DISTINCT_DAYS)
	for name in scans:
		var sc: Dictionary = scans[name]
		var g: Dictionary = sc["wiring_gate"]
		var gate_label: String = "N/A" if not bool(g.get("applicable", true)) \
			else ("通过" if bool(g["pass"]) else "**不通过**")
		print("%-16s %4d  %5d  %7s  %7d  %11d  %-12s  %s" % [
			String(name), int(sc["seeds_count"]), int(sc["deadlock_count"]),
			percent_bp(int(sc["deadlock_rate_bp"])), int(sc["days_median"]),
			int(sc["days_distinct_count"]),
			gate_label,
			percent_bp(int(sc["first_battle_win_rate_bp"]))])
	print("")
	print("（接线门只说明 run seed 真的同时喂到了世界线与战斗线，**不说明死锁修好了** —— 后者看死锁率那一栏）")
	print("（若全样本先进入温饱终局，存活天数离散度被终局压缩，接线门显示 N/A，不能据此判定接线失败。）")
	print("")
	var tri: Dictionary = doc.get("triage", {"available": false})
	if not bool(tri.get("available", false)):
		print("三分类       : 未产（%s）" % [String(tri.get("reason", ""))])
	else:
		var cl: Dictionary = tri["classes"]
		print("=== 三分类（同一 seed 上三者的生存差；greedy_near 死了 %d 条）===" % [int(tri["greedy_deaths"])])
		print("  脚本不好 script_too_dumb            : %d  （不是真发现）" % [int(cl[DEATH_CLASS_SCRIPT])])
		print("  信息不够 information_gap            : %d  （补 UI/情报）" % [int(cl[DEATH_CLASS_INFO])])
		print("  内容太难 content_too_hard           : %d  （调内容；清扫仍找得到能按的动作）" % [int(cl[DEATH_CLASS_CONTENT])])
		print("  缺终局语义 endgame_semantics_missing: %d  （**A/B/C 的证据**：一个动作都改不动）" % [int(cl[DEATH_CLASS_ENDGAME])])
		print("  ⚠ observable/oracle 都不是最优策略 —— 前两类是下界，后两类是上界")
	print("")
	print("JSON         : ", out_path)
	print("报告 md      : ", md_path)


func _print_usage(err: String) -> void:
	if not err.is_empty():
		print("[loopsim] 参数错误：", err)
	print("用法：godot --headless --path godot -s res://labs/skeleton_lab/sim/loop_sim_runner.gd -- \\")
	print("        --loopsim (--seed <n> | --seeds <a>..<b>[:step]) --days <k> --policy <名|all> --out <abs.json>")
	print("  --loopsim   声明模式（必填，本 harness 目前只有一种模式）")
	print("  --seed      **本局的 run seed**（非负，默认 %d）—— 世界流的根**与**首战种子共用它，同运行时；" % DEFAULT_SEED)
	print("              逐场战斗种子仍是 next_seed = run_seed + battles_fought")
	print("  --seeds     扫一段 run seed（端点都含，最多 %d 条）；与 --seed 互斥" % SCAN_MAX_SEEDS)
	print("              ⚠ 相邻种子不是独立样本（战斗种子是等差数列，逐项错位重叠）—— 建议稀疏梯，如 1..200:7")
	print("  --days      模拟的游戏内天数（正整数，默认 %d）" % DEFAULT_DAYS)
	print("  --tagged-gear  配装候选额外放行「四维一个数都不改、只带词条」的装备（AF2 实验开关，")
	print("                 默认**关** —— 关着时逐位是本开关落地之前的行为，见 equippable_options）")
	print("  --swap-gear    同槽换一件：槽已占时也提名，判据是净属性和**严格更高**（AJ2 实验开关，")
	print("                 默认**关** —— 关着时只填空槽、从不换装，见 equippable_options）")
	print("  --policy    %s 之一，或 '%s' 一次跑完对比（默认 %s）" % [
		", ".join(ALL_POLICIES), POLICY_ALL, POLICY_ALL])
	print("  --out       输出 JSON 绝对路径（同名 .md 聚合报告写在旁边）")
	print("  退出码：0 全绿 / 1 确定性破坏或写盘失败 / 2 参数错")
