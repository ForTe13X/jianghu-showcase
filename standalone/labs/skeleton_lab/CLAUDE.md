# skeleton_lab 局部约束（触碰本目录文件时自动加载）

- 只修改本目录与 godot/tests/ 下 skeleton 相关测试；不改其他 lab、不改 godot/core/。
- **R10-08 build 说明窗边界**：只准由 `SkeletonMain.world_context` 调
  `CbtBuildPreview.project(loadout_id, combat_libs)`，然后把结果作为 `builds[].preview` 纯 DTO
  下推；`WorldScreen` 不准引用 `CbtBuildPreview`、`BattleAssembler`、`LoadoutDef`，也不准直接持有
  combat libs。**查看不等于改练**：四套流派（含未解锁项）都可打开说明，只有“有效 + 已解锁 + 非当前”
  才能点既有“改练”动作。DTO 结构错须 fail-loud 并整窗拒绝；结构合法但枚举未知时显示原始 token，
  不得猜测。说明只陈列 projector 给出的事实，不现场模拟战斗、不显示内容 ID、不推算真气可放几次。
- **本 lab 是全工程唯一允许 Node/场景树/UI 的地方** —— 这是硬约束 #3（core 与 sim 不得依赖场景树）的对偶面：不是"这里可以放场景"，而是"场景**只能**放这里"。别的 lab 出现 `extends Node`/`.tscn` 即违约。
- **跨 lab 只准过 contract 入口**（硬约束 #5）。判据不是"这个类在不在对方 CONTRACT 里"（combat_lab 的 CONTRACT 几乎列了全部类，那条判据不区分任何东西），而是 **ADR-0005 #9：渲染 = 播放 BattleReport，不是现场模拟**。故 skeleton 只准调两类入口：
  - **① 跑一场**：`BattleSim.resolve(setup, seed)` → BattleReport。
  - **L8 evidence-only exception**：`sim/loot_sim_runner.gd` alone may call `BattleSim.resolve_probe` to record its lossless decimal RNG cursor for the frozen five-build/two-cell matrix. It is headless and ephemeral: no `BattleSim.resolve`, screens, runtime/save mutation, combat-private type, or output except fixed `matrix.json`/`matrix.md` inside the Python-wrapper-reserved fresh bundle. Only a final exclusive `PUBLISHED.json` marker makes those receipts consumable; never overwrite, repair, delete, or reuse a bundle.
  - **② 查内容**（把 report 里的 ID 翻成人话）：`BattleAssembler.load_libs()` / `load_arena()`，与 `EncounterSetup` / `SkillDef` / `StatusDef` / `MindlawDef` / `TacticalMapSpec` 的 `from_json_string`；内容布局 `data/{encounters,skills,...}/*.json` 由对方 CONTRACT §内容存放 记载为公共面。
  - **凡参与战斗结算的一律禁止**：`ActionExecutor` · `DamagePipeline` · `TargetRules` · `BattleView` · `MobModifiers` · `PassiveResolver` · `QiModel` · `EscapeModel` · `SimAnalysis`。碰其中任何一个 = 在场景树里重算战斗 = 破 ADR-0005 与不变量③（推演同构：resolve 是唯一结算路径）。
  - **world_tile_lab（WT7a 起）**：类比判据，但 world_tile_lab 首版没有 combat 那种「resolve 单入口 + 一串禁入结算内核」的两层结构——`WorldTileState`/`WorldGrid`/`TravelResolver`/`WorldTick` 本身就是它对外的全部「算一步」原语，故四个全放行（`check_lab_boundary.py` WHITELIST 已同步；ADR-0007 已退役幽灵 local-map 接口，`sim/world_sim_runner.gd` 非契约类型，均不在放行之列）。**WT7b 起 `TravelResolver.travel` 的 `events` 已由 `SkeletonGameState.move_to` 消费**：取途中首个 `enc.*` 交给 Main 路由到战斗屏。
  - **crime_law_lab（CL7a/CL7b/玩家犯案入口起）**：`ClWantedState` / `ClLawSim` / `ClCrimeDef` / `ClCrimeEvent` / `ClCrimeLedger` 放行（判据同 world_tile_lab：纯数据 def loader / shape gate / 只产 WorldDelta 的求值原语，无结算内核）。
  - **loot_lab（L9a 起，2026-07-25；L9b 补全）**：`LtInventory` / `LtItemDef` / `LtLootTableDef` / `LtLootSystem` / `LtLootLedger` / **`LtBuildAssembler`（L9b 追加）** 放行（判据同上；`check_lab_boundary.py` WHITELIST 已同步，理由抄在其注释里）。读 loot_lab 的 `data/{items,loot}/*.json` 是公共面消费（同读 world_tile_lab 的 `data/tiles/`），**只读不写**。
    - **`LtBuildAssembler.augment` 的落点是 `SkeletonWorldEncounter.assemble` 内、玩家 stats 覆盖之后**（对 `unit["character"]` 调，用返回值整体替换）。**不要照 loot_lab CONTRACT 早期版本写的 `main.gd` 传 `_state.player`**——那里的 player 只有 `{stats, loadout_id}`、没有 `statuses`，`augment` 必然 fail-loud 返 null（装备静默不生效 + push_error 打红 GUT）。该行已在 L9b 订正。
    - **augment 是每战一次的投影，永不回写 `GameState.player.stats`**（持久层永远存基础未装备 stats）；`assemble` 必须**整体接住** augment 的返回值（只接 `stats` 会漏掉 `grant_status` 通道，且 `BattleAssembler._status_maps` 对重复 status_id 是 fail-loud、会 abort 整场战斗——合并已由 augment 做，别在 skeleton 侧另写一份）。
  - **⚠️ `LoadoutDef` 不在白名单，不准敲**（S3 定案）：战前 build 选择要「列出玩家能练哪几套武学」，看着很像该去查 combat 的 `LoadoutDef`——**不行**，那是 L11 的契约扩张，会直接撞 `check_lab_boundary`。做法：候选表用 **skeleton 侧常量** `SkeletonGameState.BUILD_CHOICES`（元素是 `character_id` **内容 ID 串**，同 `PLAYER_LOADOUT`/`PURSUIT_PLAYER_LOADOUT` 惯例），中文名进 `SkeletonBattleLog.BUILD_NAME`（缺字门），招式名若真要显示则经**已白名单**的 `BattleAssembler.load_libs()["skills"]` 查。这也不只是绕门：**「哪几个 loadout 是玩家能练的武学」是 skeleton 的玩法策展决定**，combat 那 37 个里绝大多数是敌方 kit 与平衡测试变体。
  - ~~⚠️ **本条目前只有人工纪律，没有自动门**~~ —— **已落地**：`tools/check_lab_boundary.py` 是硬约束 #5 的自动门，PostToolUse hook 已并入（改 `.gd` 自动跑）。
- **不加 autoload / 全局单例**（SESSION_PROTOCOL §6：须 ADR）。路由靠 `SkeletonMain` 持有并替换子节点，不靠全局可达。
- **单向依赖**：Main 认识屏；**屏不认识 Main** —— 屏只 `navigate_requested`/`quit_requested` 发信号，自己不换场景、不碰 SceneTree、不 `get_parent().goto()`。屏幕 id 的唯一权威在 `SkeletonScreen.SCREEN_IDS`。
- **截图工具与运行时共用同一条下推/装配路径**（D3，2026-07-26）：`shot_runner.gd` **不准自己拼给屏看的 context、也不准自己装配世界遭遇**，一律经 `SkeletonMain.world_context` / `world_battle_setup` / `battle_context`（`static`、纯数据、不碰场景树——`shot_runner` 是 SceneTree 脚本、**不实例化 Main**，这是硬条件）。**为什么写成纪律**：它已经分叉过两次并产出误导性素材——world 分支只下推 `{state}`，于是 S1/S2/S3 加的四个区在所有截图里全是空的；`--world-encounter` 用默认 kill loadout 打追捕，复现的是 `5d2a84d` 修复之前的「必被擒」。三张世界屏截图 + 一支 pursuit gif 因此删除不入库。**往世界屏加区 = 往 `world_context` 加键，不需要也不准动 `shot_runner`**；要让截图摆出非空状态就加 `--owned`/`--equip` 那种**注入参数**，并且注入要走真实结算入口（`LtLootLedger` → `Reducer`），不手搓 state。
  - 推而广之：**任何「留档/对比」类工具，只要它自己拼一份给产品代码看的输入，就会分叉。**（同源的另一半教训见 D2：留档产物的载体本身也要先钉稳——那次是截图分辨率被外部最大化覆盖。）
- **换屏必须 `remove_child` + `queue_free`，绝不 `free()`** —— goto 常从当前屏自己的按钮回调里被调起，立即 free = use-after-free，表现为原生 signal 11 而非 SCRIPT ERROR（grep 不到）。
- **一屏一 .tscn**（ADR-0002 #6）：换屏 = 换子节点；禁"单 Main.tscn + 全量重绘 UI"那套小游戏管线模式。
- **改 UI 的收尾动作是量一次真实布局**（2b92b00 的教训：GUT 测逻辑不测布局）。**640×360 减上下 margin = 352px 可用高**，世界屏已经放不下（S3 实测内容最小高 398px），故它的内容包在 `ScrollContainer` 里——**再往世界屏加区块时先量、别猜**：headless 也量得到（instantiate → `enter(context)` → `add_child` → 等 2 帧 → 读 `Box.get_combined_minimum_size().y`），不必开窗截图。
- **字号只准 12 的整数倍**，且不得挂别的字体（ADR-0006：像素字非整数倍缩放即糊；全局 Theme 已钉 12）。
- **中文 UI 文案只准放两处**：① `.tscn` 节点的 `text` 属性；② `SkeletonBattleLog` 顶部的 const 文案表（经 `all_display_text()` 暴露）。**禁止在函数体里内联中文字面量** —— 缺字门（`test_font_coverage.gd`）只扫得到这两处，内联的字面量会绕过它 → 生僻字在界面上变豆腐块且没人发现。加文案就加进 const 表。
- 屏幕 id 是本 lab 局部 UI 词汇，**不进 docs/ids_and_tags.md**（同 combat_lab 的事件 type 先例）。
- prototype/ 下类名带 `Skl` 前缀；废弃代码移入 prototype/_junk/ 并放 .gdignore。
