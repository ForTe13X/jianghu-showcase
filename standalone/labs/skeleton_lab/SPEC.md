# skeleton_lab SPEC

> 当前产品权威是 PROJECT_CHARTER 与 ADR-0015/0016：可步行的清河子地图、自动空间战盘、生活闭环、精美素材及场景主导 UI。
> “很丑很空”、色块终点与 ADR-0007 macro-only 限制均是下述 W0/W1 历史范围，不再是当前验收标准。
> A19 仅扩展已采用的普通居民战斗桥接，见 docs/design/QINGHE_RESIDENT_VIOLENCE_A19.md；新契约未等同于实现/视觉通过。

## 历史 W0/W1 基线（除仍适用的不变量外，不覆盖当前 ADR-0015/0016）

walking skeleton = 始终可运行的主游戏骨架，各 lab 成熟后逐个接进来（glossary）。

## 目标（一句话）

把各 lab 的纯函数内核缝成一个**人能真的打开、点、看、退**的游戏，并以此证伪"这些机制玩家看不看得懂"——它是集成点，不是又一个 lab。

## 为什么它排在 S1–S5 之前（2026-07-15 拍板）

FEASIBILITY 风险 2 点名：「计划说 skeleton 必须一直活着，但路线图没给它任何时间点，默认会滑到最后——重演它自己警告的『每个模块都很酷但拼不起来』」。COMBAT_DESIGN 风险 1 又把"色块+飘字能否看出打法差异"定为**最优先证伪点**。故 W0/W1 插队到 S1–S5 之前：**不在未证明「玩家看得懂」的地基上再加 5 棒机制深度**。

## 范围

**做**（W0）：主场景 + 场景路由（菜单 ⇄ 战斗屏）+ 固定 EncounterSetup 跑一场 + 文本战报（含 rule_fire）+ 存档退出。
**做**（W1）：战斗回放最简可视化（色块 + 飘字），消费 S0 的 `damage_breakdown`。

**做**（WT7a 起，2026-07-19 用户拍板把「世界地图/出行循环」移入 skeleton 范围；**WT7a 2026-07-19 已交付**）：世界屏（列 tile / 移动到邻接 tile / 天数推进 / 可见度雾提升）+ GameState 扩展 `current_day`/`world.tiles.*`——消费 world_tile_lab 的 `WorldGrid`/`TravelResolver`/`WorldTick`（经 `check_lab_boundary` 新增白名单，判据同 ADR-0005 #9 风格）。WT7b 起：出行触发 `enc.*` → 装配 EncounterSetup（玩家真实状态）→ 复用 `battle_screen` 打一场 → 回世界屏。

**不做**：战斗机制本身（归 combat_lab；本 lab 只调 `BattleSim.resolve`）· 战斗美术/动画 · 演武场/庙算 UI（机制免费，UI 等 skeleton 稳定）· **第二张 authoritative local gameplay map / 通用 LocalMapSpec**（WORLD-TILE-DIVE-V1 已按用户决定允许每个 atomic world cell 的 deterministic presentation-only 76×26 dummy sub-map；它不创建实体、碰撞、交互、存档或旅行授权。除手工清河镇外，正式 local gameplay authority 仍须另立 ADR）· 掉落/关系/通缉后果（各自 lab）· 玩家在战中干预（ADR-0005：表达在战前，渲染只是回放）· 存档 schema 的玩法字段（W0-c 只定骨架 v0）。

## 分棒（W0 = a/b/c，2026-07-16 用户拍板）

| 棒 | 交付 | 状态 |
|---|---|---|
| **W0-font** | CJK 像素字体 + 全局 Theme + 缺字门（ADR-0006） | ✅ 2026-07-16 |
| **W0-a** | lab 三件套 + `main.tscn` 场景路由（无 autoload）+ 菜单 + 战斗屏占位 + 退出 + headless 冒烟 + `check_project` 加 `run/main_scene` | ✅ 2026-07-16 |
| **W0-b** | 固定 EncounterSetup（`duel_rival`）→ `BattleSim.resolve` → 文本战报（含 rule_fire 归因 + 归因小结） | ✅ 2026-07-16 |
| **W0-c** | GameState v0（经 Reducer 推进）+ `SaveManager` 接入 + 菜单「继续」（有档才显示）+ 变种子 | ✅ 2026-07-16 |
| **`--shot`** | 截图工具（`shot_runner.gd`）：单屏渲染成 PNG + 状态注入（seed/encounter/has_save）——W1 肉眼验收的可复算留档手段 | ✅ 2026-07-16 |
| **W1** | 色块（按队伍上色，死亡变灰）+ 飘字（命中/未中/护盾/中毒/眩晕/脱离，含 `damage_breakdown` 归因后缀）回放，`--shot` 加 `--beat N` 确定性快照 | ✅ 2026-07-17 |

## 机制验收（本 lab 内可判定）

- `godot --headless --path godot --quit-after 10` 干净退出、无 SCRIPT ERROR/原生崩溃（多帧冒烟；**注意 use-after-free 是 signal 11，不是 SCRIPT ERROR**，故不能只 grep SCRIPT ERROR——FEASIBILITY §headless 验证闭环）。
- `test_skeleton_main.gd`：启动即菜单 · goto 换屏 · 未知 id fail-loud 且不动当前屏 · 按钮→信号→路由真实链路 · 换屏不泄漏（旧屏真被释放、信号先断开）· `SCREENS` vs `SCREEN_IDS` drift 门 · `run/main_scene` 指向本 lab。
- `test_font_coverage.gd`：全仓库 display_name 无缺字（ADR-0006）。
- `test_battle_log.gd`（27 断言）：命中行合成与主数字口径 · **on_hit_taken 反应归属**（结算顺位 S2 先于 S8）· rule_fire 只渲玩家侧 + 归因小结取前 3 · **中文对照表 vs combat_lab 枚举权威的 drift 门** · 坏输入不崩 · 同 seed 渲染逐位一致 · 真 `duel_rival` 端到端（战报里不得泄漏裸 `skill.`/`npc.` ID）。
- `test_game_state.gd` + `test_skeleton_main.gd` §6（W0-c）：GameState canonical/经 Reducer 推进/原件不动 · SaveManager round-trip 逐位同 hash · 新游戏→写档→「继续」从无到有 · 继续用**存档里的** seed（战报 meta 行可证）· **跨 Main 实例持久**（= 冷启动的诚实近似，Main 无全局状态的红利）· 损坏档/形状不符档 = 无档（双层校验，不给假按钮）。
- `test_shot_runner.gd`（19 断言，`--shot` 纯逻辑）：参数解析合法/拒绝面 · screen 白名单跟随 `SCREEN_IDS`（drift 门）· context 按屏裁剪（battle 带 seed/encounter、menu 带 has_save）· 遭遇名→路径解析 · 默认遭遇文件存在。渲染/存盘胶水靠实际跑一次出图验证（需真窗口）。

## 体验验收（需人来看）

- **W0**：能打开、点新游戏、看完一场战报、存档退出——全程不需要读代码就懂发生了什么。
- **W1（证伪点，已证实）**：`--shot --beat N` 对 `duel_rival`/`skirmish_config_naive`/`encircle_breakout_default` 逐一截图（`reports/shots/w1_*.png`）——不看文本战报，单看色块+飘字即可分辨：duel_rival 我方存活敌方倒地（胜）、naive 我方倒地敌方两个存活（负，4 回合速败）、breakout 我方倒地但击杀 1/3 敌方（负但有战果，区别于 naive 的零战果）。飘字同时把 `damage_breakdown` 的归因贴上去（如 `-27(缩放75·起手27)`），肉眼可读"这一下为什么是这个数"。**结论：色块+飘字能看出打法差异，证伪不成立**——继续走本路线，LLM 战报评书备选暂不需要。
- **WT7a（2026-07-19，已核实）**：`--shot --screen world` 与 `--shot --screen world --after-move tile.qinghe.bamboo_road` 各截一图（`reports/shots/wt7a_world_{start,after_move}.png`）——对照可见：天数「第 0 天」→「第 2 天」（竹林道 travel_cost=2）、所在「清河镇（明知）」→「竹林道（明知）」（玩家真落位）、竹林道自身从邻接列表里的「未知」变成到达后的「明知」，其邻居破庙/废弃镖局从未列出（此前不可见）变成「粗知」——`promote_visibility` 单调不降语义肉眼可辨。移动全程未触发战斗（SPEC「先不判定遭遇」，验收成立）。

## 依赖与被依赖

**依赖**：combat_lab 的 `BattleSim.resolve` / `BattleReport` / `EncounterSetup`（只经契约入口）；core 的 `SaveManager` / `StateHash`（W0-c）。
**产出**：`SkeletonMain` 路由 + `SkeletonScreen` 基类（消费方 = 后续各 lab 的接入屏）。**本 lab 不产内容契约**——它是消费端。

## 参考文档

ADR-0002 §6（UI 更新策略：场景切分，禁单场景全量重绘）· ADR-0005（战斗形态：回放非模拟）· ADR-0006（字体/字号）· COMBAT_DESIGN 风险 1 · FEASIBILITY 风险 2 + §headless 验证闭环 · docs/BACKLOG.md「Walking Skeleton」。
