# world_tile_lab SPEC

> 设计权威：docs/adr/0003（三层地图范式）+ docs/phase0/…§04（WorldTileState schema、可见度、tile 类型）+ §10（tick 架构）。
> 定位：ADR-0003 三层地图的**第一层（宏观 World Grid）**。开放世界支柱一（出行-搜刮-撤离循环，FEASIBILITY §五）的地基。

## 目标（一句话）

用 core 的确定性地基（WorldDelta/Reducer/StateHash/RngService 现成）实现宏观江湖大地图：20×20 world tile 网格、可见度雾、出行路线、每日世界 tick——**headless 可复现**，同 combat_lab 一样先证明确定性内核，再接 skeleton/combat。

## 范围

**首版做**（WT 系列，纯宏观层，全 headless）：
- WorldTileState（纯数据 + fail-loud loader + schema + drift 门，同 CharacterState/SkillDef 风格）
- WorldGrid（20×20 容器，坐标/邻接/取 tile）
- 可见度雾（`unknown / rough / known / insight` 四档，tile 字段 + 提升 delta）
- TravelResolver（travel_cost、邻接出行、时间推进；确定性；**不做寻路 A\*，首版邻接步进**）
- WorldTick（DayTick：世界演化经 **WorldDelta → core Reducer** 施加——复用，不重写；首版一个最小 sim = law_heat 衰减 / 资源恢复，证明 delta→reducer 在世界尺度成立）
- 清河县 seed 子网格（手工 tile JSON：清河镇/竹林道/破庙/废镖局/黑风寨山脚… 数个，数据驱动 + content linter 接入）
- 确定性 harness（`--worldsim`：同 world_seed → 同世界演化，golden replay + StateHash，对标 combat `--sim`/core S8）

**首版不做**（各归后续/冻结）：
- **local cell map / micro scene**（本 lab 仍只负责宏观层；PROJECT_CHARTER 与 ADR-0015 已取代 ADR-0007 的清河 macro-only/真人实验前置条件，仅授权 skeleton 消费层实现 `tile.qinghe.town` 这一张手工、可步行 town sub-map，复用既有 world-tile 出行/时间/资源权威。其他 tile 仍 macro-first；不在本 lab 实现镇内 renderer，不授权第二张 local map 或通用 `LocalMapSpec`）
- **persistent delta 完整策略**（首版 tile 长期状态经 Reducer 落 GameState 即可；delta 腐烂/重生成留二期）
- **多 sim 层**（EconomySim/FactionSim/LawSim/RumorSim/NpcLifeSim——§10 的 tick 顺序是长期骨架，首版只做 1 个最小 sim 证明管线，其余各自独立 session）
- **tile → 遭遇 → 战斗的竖切**（出行进 tile 触发 encounter_tables → EncounterSetup → BattleSim = skeleton 集成任务，contract seam 已存在但不在首版）

## 机制验收（headless 可判定）

- WorldTileState round-trip：`from_dict → to_dict` 稳定，含点 ID 经 target_path 包裹正确（S5 双射的第一个真实消费者）。
- WorldGrid：坐标↔tile 双向、邻接正确、越界 fail-loud。
- 出行确定性：同 world_seed + 同路线 → 同 travel 事件序列 + 同时间推进。
- WorldTick 确定性：同 world_seed 跑 N 天 → 同世界终态（StateHash golden 冻结）；tick 只经 WorldDelta→Reducer 改状态（不直接 mutate）。
- content linter：清河县 tile 的引用（nearby_factions/encounter_tables/loot_tables/known_pois…）可查（缺类别 SKIP 不误报，同 combat 惯例）。

## 体验验收（接 skeleton 后）

- 大地图上能选 tile 出行、看到雾随情报揭开、感到世界随天数演化（W 系列扩展）。

## 依赖与被依赖

依赖 core：WorldDelta / Reducer / StateHash / RngService（**world/tile 流**）/ CoreNum。
产出：WorldTileState / WorldGrid / TravelResolver / WorldTick。消费方：skeleton（出行 UI）、combat（encounter seam）、future world sim labs。`LocalMapSpec` 从未实现，ADR-0007 已退役该幽灵产出。
