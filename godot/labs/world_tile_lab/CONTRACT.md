# world_tile_lab CONTRACT

## Physical local edge source (2026-10-19)

[ADR-0050](../../../docs/adr/0050-physical-adjacent-field-edges.md) adds optional
`edge_ports` to `WorldQingheHexRegion.local_map_definition` for the first Bamboo
east / Eastern Fields west pair. Each closed source row contains `id`, `edge`,
`destination_tile_id`, `destination_port_id`, `edge_position`, `entry_position`,
`entry_facing`, `approach_points`. All position/approach points are player
top-left origins; road composition explicitly adds the foot offset `[12,33]`.
The reciprocal ports describe geometry only, without time, cost, encounters,
RNG, persistent pose or additional world identities. Other definitions retain
their existing shape without ports. TravelResolver's existing quote, travel,
costs and RNG behavior remain unchanged; skeleton owns the separately named
zero-extra-time physical-edge command and its canonical CAS publication.

## Qinghe hex-region source and topology v1 (2026-10-14)

The owner-directed expansion makes each macro hex a container for one substantial local map with several explorable locations. Bamboo paths, Buddha cliffs, temples, foothills, escort yards and graves are internal locations; they do not define six mandatory hex types. This current source supersedes the old macro-first/local-map-count ceilings below for the authored Qinghe expansion.

`WorldGrid.from_tiles(tiles, topology_id="square_4_v1")` retains its historical default and four-neighbor order. Explicit `hex_axial_6_v1` uses ordered offsets `[[1,0],[1,-1],[0,-1],[-1,0],[-1,1],[0,1]]`; unknown topology IDs fail closed. `topology_id()` discloses the configured identity. Tile coordinates remain two nonnegative integers bounded by 20×20; for this hex profile they are shifted axial coordinates, not square coordinates. TravelResolver's existing quote/BFS/travel and arrival discovery use the configured grid, preserving historical square traces while interpreting new hex traces deterministically. No new RNG stream or travel arithmetic is introduced.

`WorldQingheHexRegion` (`qinghe_hex_region.gd`) is the public authored source for `region.qinghe.hex19_v1`. `tile_ids()` returns 19 lexical IDs. `source_coords(tile_id)` returns the cell's shifted axial coordinates, with origin `[8,8]`; the exact radius-two region has 19 cells and 42 reciprocal undirected edges. The seven existing IDs remain, accompanied by twelve geographic container IDs. `tile_definition(tile_id)` returns a defensive canonical WorldTileState initialization definition; `local_map_definition(tile_id)` returns `{schema_version:1,tile_id,region_id,local_profile,display_name,world_size:[3072,2048],locations:[{id,display_name,anchor:[int,int]}]}` plus optional `edge_ports` as specified above. Every cell supplies three distinct scoped `location.qinghe.*` IDs. These local IDs and anchors describe authored scene composition; they do not create another world identity, resource pool, persistent discovery flag, encounter source or save key. `matches_world(world)` validates the explicit topology/region, complete tile-ID set and coordinates while leaving evolving gameplay fields to their owning schemas/reducers. Unknown tile metadata returns `{}`/`[]`.

The explicit canonical expanded world has exact keys `{tiles,topology_id,region_id}`; legacy worlds omit topology and remain square-four with their saved cells. Skeleton owns the opt-in `new_hex_game(seed)` factory and pure `plan_qinghe_hex_expansion(state)` transaction candidate. Expansion refuses pending battles, malformed/partial/changed source geography and already-expanded worlds. It preserves every existing seven-tile gameplay field except coordinates, player and all ledgers/RNG, adds twelve initialized cells and reveals newly adjacent cells by the existing discovery rule. The planner returns `{schema_version:1,pre_state_hash,region_id,candidate_state}` without writing or RNG; Main must compare-save before promotion. v11→v12 load migration deep-copies historical state without adding either world field or any cell, preserving active4 revision/checkpoint hashes exactly.

Fresh hex-world Blackwind uses bandit activity6500 because its cell now has four routes. Legacy saved10000 remains10000 during an explicit upgrade; no persistent hazard is silently replaced by initialization content. All twelve new cells explicitly have empty encounter tables and bandit activity0 until real realtime source mappings are authored; they provide exploration, narrative and source-backed resource actions. Seed reuse cannot clone legacy automatic-only battles into new geography or claim a second location-pinned D01 source. Existing encounters/resources continue to use the parent tile's saved fields. Skeleton's public dependency on `WorldQingheHexRegion` is registered in `check_lab_boundary.py` for source initialization, source validation and local-map metadata only.

## `tile.qinghe.town` local-submap / caravan boundary（ADR-0015）

ADR-0015 只对 `tile.qinghe.town` 取代 ADR-0007 的 macro-only 选择：该既有 world tile identity 同时标识**恰好一张**
手工清河镇 sub-map。它不创建第二个 tile/local ID，不恢复 `local_seed`，不授权 `LocalMapSpec`、generator、persistent-delta
通用框架或第二张本地图；其他 tile 继续 macro-first。当前 node/projection screen 不是本 lab 的 local map implementation。

### world authority and transaction

- `player_tile` 仍是唯一 world-location authority；玩家在镇内时值为 `tile.qinghe.town`。Town 的街巷/建筑/楼层 DTO
  不得覆写 `WorldTileState`，也不得从视觉素材反推 world facts。
- declared town exit 只是 presentation intent。authoritative consumer 必须重新验证 current tile、声明 exit、相邻目的地、
  行动权限、world-owned `TravelQuote` 与 skeleton 派生的唯一 `TravelOffer`，再复用现有
  `WorldGrid`/`TravelResolver`/`TravelResult`、逐日 WorldTick/LawSim/
  survival tick、resource/encounter/crime、`WorldDelta → Reducer` 与 save transaction。Town 不复制 days/resource/event 算术。
- 缺失、非法、过期或 destination 不一致的 offer/receipt 必须 fail closed：不移动、不推进日数、不消费资源、
  不提交部分 delta、不保存、不额外消费 RNG。只有 committed world transaction 才能形成/恢复 caravan。
- return 只有在同一 transaction 已提交 `player_tile == tile.qinghe.town` 后成立。Town consumer 从提交后的 canonical snapshot
  派生 context；旧 screen/local DTO 无权恢复 durable state。

### persistence and scope ceiling

GameState/Reducer/SaveManager 继续拥有 durable town/NPC/building/event/crime facts；`WorldTileState` 只拥有其已声明宏观字段。
本 packet 不向 `WorldTileState` 静默加字段。若 Following batch 需要新的 durable town shape，须显式选择 owner，并同棒同步
schema、save migration、双方 CONTRACT 与 cold-return tests。movement/building 与清河离开 → 另一 tile → 返回及 durable state 恢复
须按各自精确范围验收；某次 scoped caravan/equipment 往返工程通过，不等于全部 durable town facts 或完整 open-world sandbox 已闭环。当前派发见 EXEC_PLAN 顶部，不从本合同中的历史 Ready/Following 推导新租约。

负面门：`player_tile` 不在清河时不得投影 Town；invalid local context 不得兜底成清河；非法 exit receipt 不得 mutate；
renderer 不得重算 travel；其他 tile 不得因清河特例自动获得 local sub-map。

> **ADR-0017 修订（2026-09-17）。** 本段"恰好一张手工清河镇 sub-map / 不授权第二张本地图"的上限，按 ADR-0015
> 自己写明的解除条件（caravan 往返闭环 + 冷重载恢复，已长期为绿）解除，改为：**一个 world tile 至多一张手工
> local map**，由 skeleton 侧的闭表注册表持有。仍不授权 generator、`local_seed`、`LocalMapSpec` 或
> persistent-delta 通用框架；local map 不进 `WorldTileState`，不拿自己的 save key，也不是第二个 world identity。
> 上面这条负面门的最后一句因此读作：**其他 tile 不会自动获得 local sub-map**——每一张都要各自立项、各自验收。
>
> 同一 ADR 规定商队活动（结伴/护货/投宿/遇袭/改道）**只能**是一次已提交 world transaction 的披露与分支选择：
> 每项活动都必须指得出它改的那个 `WorldDelta`，随机走既有 `RngService` 命名流，**不得新开第二套天数/资源/遭遇算术**。
> 区域呈现层是纯呈现：可见性只读 `visibility`/`known_pois`，未探明格子的信息量不得因为画面变好而增加；
> biome 是呈现词库，权威仍是 tile 自己的 `terrain`/`tags`。
> 首个闭集活动 `caravan.activity.ambush_watch` 已按此边界接入：只为已披露且 `tile_ambush_bp > 0` 的目的地
> 展示戒备分支，所指变更恰为现有移动事务的 `player_tile = target_id` delta；天数、温饱、world tick、遭逢与
> 追捕仍全由原 `TravelOffer → TravelResolver → WorldDelta → Reducer` 链结算。未知目的地不投影该活动；Main
> 以 live state 重建完整报价与绑定，过期或伪造输入不消费 RNG、不写盘。
> 第二个闭集活动 `caravan.activity.reroute` 只从同一 source 的既有相邻 TravelOffer 中选择已披露、允许且
> 非终局的替代目标；按有效匪患、报价天数、tile id 稳定排序，不求新路径。接受后仍只由替代报价提交既有
> `player_tile = alternative_id` delta；未知替代地不进入投影，伪造或过期请求不消费 RNG、不写盘。

## Resource capacity v2

`WorldTileState.schema_version = 2`. `resource_capacity` is the persisted hard ceiling: when nonempty it has exact key parity with `resource_pools` and `0 <= stock <= capacity`; over-cap input is rejected, never clamped. Explicit `{}` is migrated legacy-no-regen. `local_seed` is retired and rejected. Fresh authored tiles carry nonempty capacities equal to their committed stock.

`WorldTick` validates the complete tile batch before any return. Before the exclusive `respawn_day` deadline it emits deterministic lexical-order `op:set` values of `min(capacity, stock + 1)`; at/after the deadline, with empty capacity, or at capacity it emits no resource delta and consumes no RNG.

> 当前 schema_version：2。公共面已被 skeleton 消费，按**冻结契约**处理；破坏性变更须同棒更新双方 CONTRACT 与回归测试，**只有影响持久化形状时**才 bump save version 并登记迁移。字段权威以本清单为准。
> **本 lab 消费 core，不改 core**（同 combat_lab/CLAUDE）：world 状态变化经 core `WorldDelta → Reducer`，随机走 `RngService` 的 **world/tile** 流，指纹用 `StateHash`。

## 输出类型（字段级要点，WT 系列逐棒填实）

- **TileDisplayFacts / `WorldTileDisplayFacts`**（`tile_display_facts.gd`，DEMO-V1）：
  world-owned 的玩家安全只读投影，exact keys =
  `{schema_version, tile_id, display_name, terrain, visibility, known_landmark_ids}`。输入仅一个已加载的
  `WorldTileState`；零 RNG、零 state mutation、无 Node/SceneTree。`unknown` 只保留内部 `tile_id` 与
  `visibility`，名字 / terrain / landmark 全空；`rough` 可披露地点名与宏观 terrain、landmark 仍空；
  `known|insight` 才防御性复制 `known_pois` 到 `known_landmark_ids`。`hidden_pois`、encounter、loot、
  resource、faction、law、market 等 canonical 字段永不进入 DTO。它只授权 presentation 选择衍生视觉
  profile，不授权 local map、NPC 人口/日程、POI 玩法或从图片反推机制；skeleton 通过 public class
  消费，`check_lab_boundary.py` 已同棒登记。
- **WorldTileState**（`godot/labs/world_tile_lab/world_tile_state.gd`，WT1 ✅ 已交付）：一个 world tile 的宏观状态。纯数据 RefCounted + 归一化 loader（`from_dict`/`to_dict`/`from_json_string`，fail-loud，全整数——ADR-0002 #4）。字段（键序权威 `WorldTileState.TILE_KEYS`）：
  - `schema_version`(int,2) · `id`(必填非空 `tile.<namespace>.<name>`，格式校验归 linter) · `display_name`(可选，唯一允许中文) · `coords`([x,y] int≥0，**长度恒 2**，唯一/越界校验归 WorldGrid WT2) · `terrain`(**必填非空**，闭集 `terrain_registry`，R5 校验；loader 只查非空字符串) · `tags`(string[]，world 域，R3) · `owner_faction`(可选 `faction.*` 或 null) · `nearby_factions`(`faction.*`[]) · `danger_tier`(int≥0，离散档位无上界) · `law_heat`(int **万分比 [0,10000]**) · `bandit_activity`(int **万分比 [0,10000]**) · `market_access`(int **万分比 [0,10000]**) · `resource_pools`({commodity:int≥0}，键非空字符串·canonical 字母序·键不受 R5 校验) · `resource_capacity`({commodity:int≥0}，持久硬上限；非空时与库存同键且 stock≤capacity；缺失规范化为显式 {}，空值为 legacy-no-regen) · `visibility`(枚举 `unknown|rough|known|insight`，默认 `unknown`，loader 内固定枚举非 registry) · `known_pois`/`hidden_pois`(`poi.*`[]) · `encounter_tables`(`enc.*`[]) · `loot_tables`(`loot.*`[]) · `travel_cost`(int≥1) · `respawn_day`(int≥0)
  - **量纲定案（WT1，R10-15 订正）**：`law_heat`/`bandit_activity`/`market_access` = **万分比 [0,10000]**（0-100% 压力/连通度 gauge，WT4 tick 衰减/恢复；超界 **reject** 非 clamp，同 combat 单条内容值超界的纪律）；`danger_tier`/`travel_cost`/`respawn_day` = 离散整数（档位/成本/天数，非万分比、无上界）；`local_seed` 已移出字段集合，当前 loader 以未知键拒绝；`resource_capacity` 与库存同为非负整数绝对量，非空上限不匹配或库存超限均拒绝，不能 clamp；`resource_pools` 值 = 非负整数资源量（绝对量 vs 万分比 fullness 的最终量纲归 WT4/EconomySim）。phase0 §04 示例的小值（law_heat 15/bandit 62）是 万分比 discipline 锁定前的旧占位，不作数。
  - **已实施的迁移边界（v5→v6）**：`SkeletonGameState.save_state_migrations()` 的消费层迁移逐 tile 设置 schema v2、仅在缺失时添加显式空 `resource_capacity` 并删除 `local_seed`；旧库存保持，不能推导可再生上限。core SaveManager 只负责信封恒等步与迁移机制；当前存档版本为7（v6→v7另属清河状态形状），本次文档同步不 bump save。ADR-0007 的惰性字段/延迟删除段仅为历史，不再是当前 reader 或 authoring 合同。
  - **不含** `persistent_deltas`（首版；delta 策略归二期）。schema 权威 `data/schemas/world_tile_state.schema.json` + drift 门 `test_world_tile_state.gd`（同 combat 类型）。content linter：`data/tiles` 内容集 + `terrain` registry 已接入 `tools/check_content.py`（R3 tags→world / R5 terrain→terrain registry / **R2 ref_fields**：`owner_faction`/`nearby_factions[]`→`faction`、`known_pois[]`/`hidden_pois[]`→`poi` 两类别当前无内容集、仍 SKIP；`encounter_tables[]`→`enc` 自 WT7-design 起有内容集，真校验，见下方 WorldEncounterTrigger 条目；**`loot_tables[]`→`loot` 自 loot_lab L2 起也已转真校验**——`labs/loot_lab/data/loot` 进了 `CONTENT_SETS`，5 张掉表 `loot.qinghe.{bamboo_common,blackwind_stash,escort_scrap,market_common,temple_relic}` 恰好解析 WT5 埋在 5 张 tile 上的 5 条 `loot_tables` 引用，闭合 tile→loot 回环。**本 lab 不拥有 loot 内容**，只是引用方；掉表的语义权威在 loot_lab）。
- **WorldEncounterTrigger**（`world_encounter_trigger.gd` + `data/schemas/world_encounter_trigger.schema.json`，WT7-design ✅ 定案 2026-07-19、**WT7b ✅ 补 GDScript loader** 2026-07-24）：`tile.encounter_tables[]` 引用的 `enc.*` 内容集。字段仅三个：`id`(`enc.*`，namespace 白名单外三段起) · `display_name`(可选，唯一允许中文) · `encounter_id`(nullable string，占位钩子，默认 `null`；非空 = 指向一个 combat `encounter.*` 战斗模板 ID，存在性归 content linter R2)。
  - **WT7-design 时无运行时消费者**（纯 JSON、Python linter 单一权威，TravelResolver 只把 `encounter_tables` 的 ID 当不透明字符串抽取放进 `TravelResult.events`，从不读取本类型内部结构——同 `terrain_registry`/`element_registry` 分工）。**WT7b 起有了运行时消费者**：出行→战斗竖切需要把 `enc.*` 解析成它 `encounter_id` 指向的 `encounter.*` 模板（skeleton_lab 的 `SkeletonWorldEncounter`，经 `check_lab_boundary` WHITELIST 放行 `WorldEncounterTrigger`）。故补 `WorldEncounterTrigger` loader（纯数据 RefCounted：`from_dict`/`from_json_string`/`to_dict`/`is_wired`，fail-loud，同 WorldTileState 风格）+ drift 门 `test_world_encounter_trigger.gd`（`TRIGGER_KEYS` ↔ schema `keys` 锁死）。**本 lab 契约的公共面新增此 loader**——skeleton 消费它属正当跨 lab（判据见 `check_lab_boundary.py` WHITELIST 注释）。
  - `encounter_id` 何时/如何指向一个 `encounter.*`、玩家真实状态如何注入 EncounterSetup，**WT7b 已定案**（见 skeleton_lab CONTRACT §SkeletonWorldEncounter）：`SkeletonWorldEncounter.assemble` 用 GameState 玩家 stats+loadout **覆盖**模板玩家占位单位，敌侧/拓扑/目标保留模板值。
  - **`data/encounter_triggers/` 当前 5 个文件、`encounter_id` 全部已装配（D-12 起 2 → 5）**（drift 门 `test_world_encounter_trigger.gd` 钉住这两个数 + 逐格指向 + 「挂了 `encounter_tables` 的 tile 必须真能打起来」的计数）：
    | id | encounter_id | 挂在哪 | 来源 | 起手 build 实测（seed 1..500） |
    |---|---|---|---|---|
    | `enc.qinghe.bamboo_ambush` | `encounter.qinghe.bamboo_ambush` | `tile.qinghe.bamboo_road` 的 `encounter_tables` | WT7b | 胜 53.6% / 期望失血 92.18 |
    | `enc.qinghe.blackwind_patrol` | **`encounter.qinghe.skirmish_1v3`** | `tile.qinghe.blackwind_foothill` | WT5 挂点 · **D-12 装配** | 胜 0.2% / 119.94（**换控制流 build 76.2% / 52.35**） |
    | `enc.qinghe.escort_looter` | **`encounter.qinghe.duel_rival`** | `tile.qinghe.abandoned_escort` | WT5 挂点 · **D-12 装配** | 胜 72.2% / 88.74 |
    | `enc.qinghe.temple_scavenger` | **`encounter.qinghe.duel_standoff`** | `tile.qinghe.ruined_temple` | WT5 挂点 · **D-12 装配** | 胜 100.0% / 3.66 |
    | **`enc.qinghe.jingang_trial`** | `encounter.qinghe.pareto_boss_control` | **不挂任何 tile 的 `encounter_tables`** | **skeleton_lab S3（`d72dded`）** | （boss，S3 已实测） |
  - **D-12（2026-07-26）「让世界上不止一格会打起来」**：WT5 埋的三个占位 `null` 全部装配到**既有** combat 模板（**零新战斗内容**，同 `jingang_trial` 复用 `pareto_boss_control` 的先例；`data/tiles/` 与 combat 模板均一字未动）。留档 `reports/d12_encounter_wiring.md`。三条要点：
    - **选型判据是实测，不是叙事**：候选池收缩到「模板自带玩家占位单位 == 运行时真实玩家」（`character.stats == SkeletonGameState.PLAYER_SEED_STATS` 且 `loadout_id == BUILD_CHOICES[0]`）的那批模板 —— 全库 39 个里恰好 5 个 —— 于是 `sim_runner --sim` 测的**就是**运行时那一场，**零偏差**（`assemble` 覆盖后与模板原值逐位相同）。仍存的三条偏差：满血入场 / 零装备 / `hp_lost` 不含 overkill，均为「失血上界」方向。
    - ~~**v1 战斗没有中等难度**：期望失血只有 ≈3.7（打得赢）与 ≈90–120（势均力敌或打不赢）两个聚集点，中间是空的（输 = −120，赢也掉 68–77）。~~ 🔴 **2026-07-29 订正（`5713b17` 之后），原文保留存证。** 这是一条**全称**陈述，而它的样本是**一个 build**（起手 build）× 全库 39 个模板里被「模板自带玩家 == 运行时玩家」筛剩的 5 个。**推翻它的是它自己那张表的第 6 行**：`skirmish_control_1v3`（换控制流 build、同一批敌人）期望失血 **52.35**、中位 45、胜时 31.22 —— 正落在被宣称为空的 [3.7, 90] 区间里；§5.1 的「黑风寨换控制流 build 41.88」同理。**真正成立的只有：不换 build 时，这 5 个模板的期望失血落在两端。** 而换 build 恰恰是本项目的核心机制（见下一条「黑风寨山脚是 build 门」——本 CONTRACT 自己就在用换 build 当设计手段）。附带两处：「原因是结构性的：赢了也要掉 68–77」只拟合 5 行里的 2 行（`duel_standoff` 胜时 3.66、`skirmish_1v3` 胜时 91.00 都在带外）；「真正连续可调的旋钮只剩遭遇概率」被本条下方的 build 门直接推翻。
      ⚠️ **口径提醒**：`reports/x4_waste_band_reachability.md` 那份 2000 场实测（战后 hp 31.10% 落在 [1,90]）量的是**单场战果分布**，本行量的是**模板期望值**，**不是同一个统计对象**，不要拿它当本行的反证——本行的反证在本行自己的表里。
      故三格的梯度**在起手 build 这一根轴上**建立在 {打得赢} / {势均力敌} / {换 build 才打得过} 三档上，各占一档。
    - **黑风寨山脚是 build 门**（全世界唯一「build 选择即通行证」处）：起手 build 0.2%，换控制流 build（腐骨掌谱 → `chen_yu.control`）76.2%，而腐骨掌谱只在**破庙**的 `loot.qinghe.temple_relic` 掉 → charter「为了打一个 boss 去刷一个地点」第一次有了 boss 之外的第二个载体。**未选 `encircle_1v3`** 正是因为没有任何零偏差测量能证明有哪个玩家可选 build 打得过它 —— 不可证伪的墙不算设计。
    - **遭遇概率不在本类型里**：`WorldEncounterTrigger` 只有三个字段，触发概率是 **tile 自己的 `bandit_activity`（万分比）**（`TravelResolver._maybe_roll_event`）。D-12 三格全部**维持原值**（破庙 2000 / 废镖局 2500 / 黑风 8000），理由见报告 §4。**因此 `--worldsim` golden 逐位不变**（对照实验已做：三格 null vs 已装配，`initial_hash`/`final_hash`/`step_hashes`/`route_logs`/`rng_cursors.world` 全等）—— `TravelResolver` 从不读触发器内部的 `encounter_id`，这正是「概率留 tile、指向留触发器」两层间接的收益。**D-14 已把黑风 8000 改成 10000，见下条。**
  - **D-14（2026-07-26）「黑风寨到底是一道门，还是一次掷骰」**：`tile.qinghe.blackwind_foothill.bandit_activity` **8000 → 10000（满万分比）**，全仓唯一改动（一行 JSON）。留档 `reports/d14_blackwind_gate.md`。
    - **病灶**（外部对抗评审 `reports/codex_review_d_group.md` §③④）：黑风寨挂着全世界最好的那张掉表（`loot.qinghe.blackwind_stash`），而 D-12 把它设计成 build 门（起手 build 0.2% / 控制流 build 76.2%，本棒用 `sim_runner --sim --runs 500` 复测逐位吻合：`win=1 lose=499` / `win=381 lose=119`）。**但 8000 意味着每 5 次进入就有 1 次根本不掷出遭遇** —— 玩家用起手 build 直接走进去搜刮。实测 200 条独立 world 种子里 **163 条触发、37 条不触发**（`test_the_blackwind_build_gate_cannot_be_walked_past_by_luck` 的变异钉读数）。**「换 build」这条设计意图被一个 18.5% 的旁路绕过 → 它是掷骰不是门。**
    - **10000 之后**：门的判别力（每次进入拿到那张掉表的概率之比，控制流 : 起手）由 **4.0×** 变成 **381×**；「进去之前死掉之前预计能拿几次」由 4.25 : 0.25（**17×**）变成 3.20 : 0.002（**1600×**）。代价诚实记账：**准备好的玩家也变差**（每次进入拿到掉表 81.0% → 76.2%，力竭 19.0% → 23.8%）—— 换来的是这道门不再是抽奖。
    - **为什么不是「必死的墙」**：黑风寨是**死路支线**（唯一邻居破庙，无任何必经路线穿过），且 D-18 的匪患披露在**相邻格上**就把它报成最高档（`rampant`，站在破庙时黑风寨已被提到 `rough`）。**「过不去」的正确代价在 v1 只能由「选择不去」实现**，见下一条。
    - 🔴 **判据三「过不去的代价是这次没拿到、而不是这一局结束了」本棒没做到，而且证明了它在本 lab 范围内做不到**：`sim_runner` 500 场 `skirmish_1v3` 的结局分布是 `win=1 lose=499 escape=0 timeout=0`，每一场 `lose` 的 `survivors.player = 0` → 战果落盘 `clampi(hp,0,hp_max)` = 0；而 D-13 之后搜刮/出行/作恶/迎战的唯一前置是 `can_act`（hp ≥ 1）。**于是「打不过」与「这一局结束了」在结构上是同一个事件**。唯一能解耦的是「活着但没赢」——v1 只有 `escape`（7 个模板），但 `move_to` 在开打**之前**就把移动落盘（`game_state.gd:1092` 取 `_first_encounter` 时玩家已在目的地），逃脱**不妨碍搜刮**，故换 escape 模板是把门整个拆掉而不是把墙变软。**这一条阻塞在待拍板的「气血归零之后该发生什么」上，不在 world_tile_lab 的旋钮里。**
    - **`--worldsim` golden 会动，且原因可查**：`bandit_activity` 是 tile 的一等字段，进 `to_dict()` → 进 `StateHash`，故 `initial_hash`/`final_hash`/`step_hashes` **必然变**（seed 1 / days 30 / WT6 那两条 routes：`fcc6bde6105ca355…` → `8f9c6a4e3db912be…`）。但 **`rng_cursors.world` 逐位不变**（`-5768230409512393779`）——`_maybe_roll_event` 无论门限多少都恰好消费一次 `next_int(1,10000)`，而 `pick_weighted` 单项不 roll（`RngStream` L44）。**即本次调参不移动世界流一格游标**，只改判定结果。
  - **`enc.qinghe.jingang_trial` 是本 lab 目录下、由别的 lab 写入并拥有语义的内容**（skeleton_lab S3 的「破庙常驻强敌」，`display_name` 破庙·金刚尊者，`encounter_id` 指向**既有**的 `encounter.qinghe.pareto_boss_control` = `npc.qinghe.boss_jingang` 280hp，**零新战斗内容**）。它落在这里只是因为**复用了本 lab 的 `WorldEncounterTrigger` schema**（同 crime_law_lab 的两条追捕触发器先例：`data/encounter_triggers/` 复用同一 schema 而内容归各自 lab）。
    - **它刻意不进任何 tile 的 `encounter_tables`**：boss 要「可达且可重试」，随机遭遇既不保证撞得到、也不该让玩家赶路时被 280hp 尊者伏击 → 改成「站在破庙按按钮」的确定性入口。**代价**：「boss 在哪个 tile」这条挂点关系落在 **skeleton 常量** `SkeletonGameState.BOSS_TILE`/`BOSS_ENC` 里，而不在 tile 内容里——tile schema 没有「常驻强敌」字段，加字段属**本 lab 的契约扩张**，S3 没做。
    - **于是本 lab 有一条隐形耦合**：`WorldTileState` 的字段集合看不出「破庙有个 boss」。若将来要把常驻强敌变成 tile 的一等公民（加 `resident_encounters` 之类的字段），须走本 lab 的 schema 变更 + drift 门 + `check_content` 接线，并把 skeleton 那两个常量迁过来。**在那之前，改 `tile.qinghe.ruined_temple` 的内容时要意识到 skeleton 有个常量指着它**。
  - **定案理由（`enc.*` 独立于 `encounter.*`，非改 WT5 数据直接存 `encounter.*` ID）**：combat_lab `encounter.*`（EncounterSetup）`units[]` **结构上强制**内嵌固定 player+enemy 快照（`character`/`loadout_id` 均必填，见 combat_lab CONTRACT）——是为 balance-testing 设计的预配好战斗（如 `chen_yu` 系 build 对照矩阵格/断言载体），不是『出行随机撞见、用玩家当下真实状态开打』的世界触发场景。直接把 `encounter_tables` 改存真实 `encounter.*` ID，要么强行复用语义不符的既有平衡测试内容（如借用 `skirmish_1v3` 冒充『竹林道埋伏』），要么现在就产出 4 个语义相符的新战斗内容（超出「纯 schema/文档」的本次范围，且新战斗内容需经本项目一贯的实测/断言纪律，非顺手之作）。`enc.*` 作为薄间接层解决的是**结构不匹配**而非假设性需求：世界叙事身份与具体战斗模板解耦，`encounter_id` 何时/如何指向一个 `encounter.*`、玩家真实状态如何注入，留给 WT7b 或后续战斗内容 session。
  - **「未装配」这条降级路径 D-12 后已无真实内容 fixture**：5 个世界触发器 + crime_law_lab 2 个追捕触发器**全部 wired**，故 `SkeletonWorldEncounter.resolve_trigger` 的 `is_wired() == false → ""` 分支在整链层面没有内容可驱动（loader 层仍由 `test_world_encounter_trigger.gd::test_unwired_trigger_loads` 覆盖）。**`encounter_id: null` 仍是 schema 合法值**（占位语义未废除），只是当前零实例。
  - **WT5 埋的 4 条 tile 引用首次落地为真内容**（`enc.qinghe.bamboo_ambush`/`blackwind_patrol`/`escort_looter`/`temple_scavenger`，各对应 `bamboo_road`/`blackwind_foothill`/`abandoned_escort`/`ruined_temple` 四 tile）：`encounter_id` 全部留 `null`（占位，非误配，同 `status_def.consume_tag` 先例——R2 对 `null`/空字符串视为「未装配」不报错）。`check_content.py`：137 文件/0 违规，skip 数 49→45（正是这 4 条 `encounter_tables[]→enc` 引用从 SKIP 转真校验）。`ids_and_tags.md` §3 已登记。
  - **7 seed tile**（`data/tiles/*.json`；WT5 初建 5 格，P-1 扩为 7 格）：清河县子网格按 Manhattan 四邻接形成六条无向边：`town[5,5] — bamboo_road[6,5] — ruined_temple[7,5] — blackwind_foothill[8,5]`，`abandoned_escort[6,6]` 与 `bamboo_road` 相邻，`mass_grave[6,7]` 是 `abandoned_escort` 的叶子，`stone_buddha_cliff[7,4]` 是 `ruined_temple` 的叶子（`WorldGrid` 20×20 网格内、`TravelResolver` BFS 全联通）。`town`（terrain town，市集县城，market_access 9000/law_heat 4000/bandit_activity 200，visibility 预设 `known` 起始已知）· `bamboo_road`（terrain bamboo_forest，伏击/蛇胆 farm）· `ruined_temple`（terrain ruin，`hidden_pois` 挂 `poi.qinghe.ruined_temple.well_path` 井底暗道通黑风寨后山，对应 ids_and_tags §1 示例 ID；**R10-NATURAL-SLICE-1 起 `travel_cost=1`**）· `abandoned_escort`（terrain ruin，废弃镖局）· `blackwind_foothill`（terrain camp，`owner_faction: faction.black_wind`，**bandit_activity 10000 = 全世界唯一一格「必打」**，D-14 由 8000 抬满；判据「只准死路支线是必打」由 `test_only_the_dead_end_gate_is_a_certainty` 钉住）· `mass_grave`（terrain hill，bandit_activity 6000）· `stone_buddha_cliff`（terrain mountain，bandit_activity 2000）。破庙的单格修正只改变**进入破庙**的成本：清河镇→竹林道→破庙为 3 天，竹林道→破庙为 1 天；反向破庙→竹林道仍按竹林 authored cost 计 2 天。它保留失败后首次挑战所需的 20 点温饱余量，不改全局衰减、掉率、市场、战斗或 RNG；GameState 会内嵌整份 `world.tiles`，故旧 v5 失败存档仍保持 cost=2，仅作 before evidence，不得用磁盘内容暗覆 canonical save。后两格 `loot_tables` 均为空，遭遇分别为 `enc.qinghe.grave_robbers` / `enc.qinghe.stone_arhat`；它们只增加叶子，不改变原五格之间的路径。`nearby_factions`/`known_pois`/`hidden_pois` 引用的 faction/poi 两类别至今无内容集，R2 仍 SKIP 不误报；`encounter_tables`（WT7-design 起）与 `loot_tables`（loot_lab L2 起）**均已转真校验**。
- **WorldGrid**（`world_grid.gd`，WT2 ✅ 已交付）：20×20 tile 容器，运行时装配类型（非内容契约，无 JSON schema/drift 门，同 combat BattleView 分工）。`from_tiles(tiles: Array[WorldTileState]) -> WorldGrid`（**构造严格**：元素须为 WorldTileState / 坐标须落在 `[0,GRID_WIDTH)×[0,GRID_HEIGHT)` / 坐标网格内唯一，三者任一违反 push_error 返回 null；`GRID_WIDTH`/`GRID_HEIGHT` 均 20）。`tile_at(x,y) -> WorldTileState`/`neighbors(x,y) -> Array`（**查询宽松**，同 TagRegistry/BattleView 查表惯例：未装配坐标、越界坐标一律返回「缺」值——`tile_at` 缺=null，`neighbors` 缺=剔除不计入返回；4 邻固定遍历顺序东南西北，纯确定性非语义朝向）。`all_tiles() -> Array`（按坐标 (x,y) **数值序**，键用 `"%02d,%02d"` 定宽字符串保字典序=数值序）。可见度是 WorldTileState 的字段（非 grid 单独结构），WorldGrid 只装配 seed 默认值，**不持有/追踪运行时当前可见度**（那活在 GameState，见下）。**可见度四档提升语义**（同落本文件，phase0 §04）：`visibility_rank(vis) -> int`（`unknown=0 < rough=1 < known=2 < insight=3`，未登记枚举 push_error 返回 -1）；`promote_visibility(current, proposed) -> String`（返回二者较高档，**单调不降**——情报只累积不因新事件倒退；任一非法枚举返回 `""`）；`visibility_promotion_delta(tile_id, current, proposed, source_system="", reason="") -> WorldDelta`（**只产 delta 不 mutate**，同 WorldTick 纪律，施加交给调用方经 Reducer.apply；`target_path` 用 `WorldDelta.join_segments` 构造含点包裹 `world.tiles./tile.id/.visibility`；`proposed` 未真正提升 current（含非法枚举）→ 返回 null 无操作，非错误）。
- **TravelResolver**（`travel_resolver.gd`，WT3 ✅ 已交付；R10-NATURAL-SLICE-1 扩零副作用报价）：`quote(grid, from_id, to_id) -> TravelQuote`、`quotes_from(grid,from_id)->{to_id:TravelQuote}` 与 `travel(grid, from_id, to_id, rng) -> TravelResult` 均为静态函数。`TravelQuote` 是 exact-key plain Dictionary `{schema_version:1, from_id:String, to_id:String, path:Array[String], days_elapsed:int}`；两个 quote 入口都不接收 `RngService`，只读装配网格，故不得实例化/推进任何命名流。`quotes_from` 只返回从合法起点可达的目的地，断开的岛屿不报错且不进入结果；坏 grid/起点仍 fail-loud。`travel()` 必须先取得同一份 quote，再逐项执行其 `path/days_elapsed` 并追加途中事件，不得重新寻路或另算天数。`rng` 为调用方持有的 `RngService` 实例，跨多次 `travel()` 调用累积游标（非每次出行重置——同 `RngService` 「不是全局单例」设计）。**邻接步进 BFS**（首版不做 A\*，复用 `WorldGrid.neighbors` 找最短跳数路径；等长路径按 `NEIGHBOR_OFFSETS` 固定遍历顺序东南西北取先抵达者，纯结构确定性）。`from_id == to_id` 是合法退化输入，quote/结果均为零成本单点路径。**fail-loud**（同 WorldGrid 装配期纪律）：`grid` 为 null / `from_id`·`to_id` 不在网格中 / 两点不连通 → push_error 返回 null。`travel_cost` 只按**进入**的 tile 累加（起点不计）。**travel 事件掷骰只走 world 流**：每进入一个 `encounter_tables` 非空的 tile，掷 `[1,10000]` 与该 tile `bandit_activity`（万分比）比较判定是否触发，触发则从 `encounter_tables` 等权抽一项；`encounter_tables` 为空的 tile 完全跳过（不消费流状态，避免数据无关的空转）。`TravelResult` 保持既有输出记录 `{days_elapsed:int, path:Array[String], events:Array[Dictionary]}`（无内层 schema_version），`events` 元素 `{tile_id, encounter_table}`。确定性：同 grid + 同 rng 游标起点 + 同 quote → 同结果。
- **WorldTick**（`world_tick.gd`，WT4 ✅ 已交付）：`day_tick(state: Dictionary, rng: RngService) -> Array`（静态函数；state 自身类型由 GDScript 签名保证，同 `Reducer.apply` 惯例）——世界演化**只产 WorldDelta**（不 mutate），由调用方经 `Reducer.apply` 施加（ADR-0002 #1）。**首版单 sim**（§10 的多 sim tick 顺序是长期骨架，本次只证明 delta→reducer 管线在世界尺度成立）：
  1. **`current_day` 全局计日 +1**（本 session 新引入的顶层 state 字段，见下「GameState 落点」——天数概念此前无权威来源，WorldTick 是首个真实消费者兼推进者；`target_path` = 普通段 `"current_day"`，`op: "set"`，`value = 当前值+1`）。
  2. **`law_heat` 衰减**：每天固定衰减 `LAW_HEAT_DECAY_PER_DAY`（**100，万分比，即 1 个百分点/天——WT6b 定案**：首拍 500/天经 `--worldsim` 实测坐实对 WT5 seed 初始值区间（500–4000）过快，30 天内全部归零、最高值 town 仅 8 天即空，与「执法热度」应有的跨旬持续性不符；改为 100/天使「1% 热度 = 1 旬(10天)清零」，town 40% 需 40 天/约 4 旬，报告 `reports/wt6b_law_heat_tuning.md`），`op: "set"`（非 `add`——本函数预先算好 clamp 后的终值，避免 Reducer `add` 不做负值保护）floor 于 0；现值已是 0 的 tile 不产该字段 delta（避免空转）。
  3. **`resource_pools` 恢复**：`current_day < respawn_day`（尚未到「资源重生目标天」）时，对 tile 已存在的每个 commodity `op: "add"` 固定 `RESOURCE_REGEN_PER_DAY`（1）；`respawn_day` 默认 0 的 tile 恒不满足此条件（默认不恢复）；`resource_pools` 为空的 tile 跳过。**本 session 定的简化版**（非 SPEC/CONTRACT 逐字规定的精确公式，同 CLAUDE.md「不设计假设性未来需求」）：无「上限」字段封顶恢复量——`resource_pools` 的最终量纲/cap 仍待后续 EconomySim 定案（WT1 CONTRACT 已注明）；本 sim 不掷骰，`rng` 参数是 §10.2 `SimContext` 通用签名的占位（未来天气/势力等 sim 接入时才用），本次实现完全不消费任何命名流。
  **target_path 含点 tile ID 用 `WorldDelta.join_segments` 包裹**：`world.tiles./tile.qinghe.bamboo_road/.law_heat`（S5 双射的第一个真实消费者）。**结构校验**（同 WorldGrid/TravelResolver「装配期 fail-loud」纪律）：`state.current_day` 缺失或非整数 / `state.world`·`state.world.tiles` 存在但非 Dictionary / 某 tile 条目非 Dictionary → push_error 返回 null；`world`/`world.tiles` 缺失按空世界处理（合法退化，只产 `current_day` 推进 delta）。**tile 遍历按 tile_id 字母序**（确定性，同 `WorldGrid.all_tiles` 纪律）。
- **`--worldsim` 确定性 harness**（`sim/world_sim_runner.gd`，WT6 ✅ 已交付，对标 combat `sim_runner.gd` + core `ReplayHarness`）：`godot --headless --path godot -s res://labs/world_tile_lab/sim/world_sim_runner.gd -- --worldsim --seed <n> --days <k> --out <abs.json> [--routes from_id:to_id[,from_id:to_id...]]`。加载 `data/tiles/*.json` 全量真实 seed 内容装 `WorldGrid.from_tiles`、播种 canonical 初始 state（顶层 `current_day: 0` + `world.tiles.<tile_id>` = 各 tile `to_dict()`，`tile_id` 是字面量 dict 键非 target_path，无需 `join_segments` 包裹）；`--routes` 段先经同一 `RngService` 跑 `TravelResolver.travel`（消费 world 流），游标经 `snapshot_cursors`/`resume_cursors` 续接给 `ReplayHarness.run` 跑 N 天 `WorldTick.day_tick`（`ReplayHarness` 的 step producer 签名 `(rng,state)` 与 `WorldTick.day_tick(state,rng)` 参数序相反，harness 内部一层 `_day_tick_step` 包装适配，非契约变更）。**收口确定性**：整条流水线（routes+day_tick）以同 world_seed 独立跑两遍，比对 `final_hash`/`step_hashes`/`route_logs` 逐位一致，不一致 push_error（非抽样——单跑成本 O(tiles+days) 极小）。输出 `<out>.json`（`{schema_version,world_seed,days,tiles_loaded,routes,initial_hash,final_hash,step_hashes,final_state,rng_cursors,determinism,engine,generated_at,elapsed_ms}`，`final_state` 全量留档——tile 数量小）+ 兄弟 `<out>.md`（出行段表 + 每 tile law_heat/resource_pools 初值→终值对照）。**非内容契约、非 sim core**——一次性 headless 编排器，同 combat 惯例不进 `godot/core/`，无 GUT drift 门（同 combat `sim_runner.gd` 分工，验证靠实跑）。

## Local encounter map projection

Skeleton may register multiple authored or generated local encounter-map presentations keyed by an existing `tile.*` identity. The current bamboo road, ruined temple, Blackwind foothill, and abandoned escort yard templates are consumers of this contract. They may project terrain art, buildings, NPC placement, and action hotspots, but they do not add another tile record, coordinate, route, resource pool, encounter probability, or persistence authority.

Any scavenge action in such a map must use that tile's existing `loot_tables` and canonical cooldown transaction. Any battle action must name an `enc.*` value already present in that tile's `encounter_tables`; trigger resolution and combat assembly remain with the existing loaders. A local map may add transient narrative inspection without a WorldDelta. A malformed, stale, or cross-tile projection must be rejected before state, save, or RNG changes.

## GameState 落点

world tile 状态活在 canonical GameState 树的 `world.tiles.<wrapped-tile-id>` 下，经 core Reducer 的 WorldDelta 施加。WorldGrid 是加载态（从 tile JSON 装配）；tile 的**可变**字段（law_heat/resource_pools/visibility…）落 GameState，**不可变**字段（coords/terrain/travel_cost…）由 seed 内容重建——delta 策略首版从简（全落 GameState），二期再分 canonical/derived。

**`current_day`（WT4 新增）**：GameState 树**顶层**整数字段（与 `world` 同级，非 `world` 子树内——对齐 phase0 存档草案 `{save_version, current_day, world, ...}` 的先例），世界日历的唯一权威。**`WorldTick.day_tick` 是首个消费者兼唯一推进者**（每次 tick `+1`）；调用方须在首次 `Reducer.apply` 前于初始 state 播下 `current_day`（通常 0）——`day_tick` 读取时若缺失/非整数会 fail-loud（同本 lab 其余「装配期 fail-loud」纪律）。

## 不负责

- 本 lab 不实现 skeleton-owned 的具体 local map / micro scene，也不负责 persistent delta 完整策略、多 sim 层或战斗遭遇结算。ADR-0017 已解除 ADR-0015 的单张 sub-map 上限；world_tile_lab 仍只提供本文件开头声明的 identity、travel/return transaction、loot 与 encounter 引用边界。具体地图构图、NPC 摆位与交互呈现由 skeleton 的注册表负责，不能反向改写这些 world 权威字段。
- 不改 core；不 import 其他 lab 内部（combat 的 EncounterSetup 经 contract 类型交互）。

## 词库分离（新增）

- **terrain 域机器权威 = `data/registries/terrain_registry.json`**（WT1，对标 combat 的 element/target_rule registry；R5 校验 tile 的 `terrain` 字段）。token 复用/独立待 WT1 定。
- world tag 词库沿用 core `tag_registry.json` 的 **world 域**（town/road/forest/…，S4 已登记）——tile.tags 走它，不新建。
