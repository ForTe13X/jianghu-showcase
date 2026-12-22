# crime_law_lab 局部约束（自动加载）

- 只修改本目录与 godot/tests/ 下 crime/law 相关测试；**不改 core、不改其他 lab**。
- **本 lab 消费 core，不重写**：犯罪/执法状态变化经 core `WorldDelta → Reducer.apply`（ADR-0002 #1，唯一改状态处）；指纹用 `StateHash`；数值全整数（万分比/档位）。
- **随机流 = `crime`（已定案）**：2026-07-25 用户授权，`crime` 已 append 到 core `RngService.STREAM_NAMES` 末尾（per-system 隔离，既有 6 流 golden 逐位不变，见 test_golden_derive_seed）。犯罪掷骰（追捕/搜身/赏金猎人）走 `crime` 流——**CL4b 起可掷骰**。**仍不得在 crime_law_lab session 里改 core**（流已加好，无需再动）；掷骰只走 `crime` 命名流，禁全局 randi/randf（硬约束 #2）。
- **CrimeLedger/LawSim 只产 WorldDelta 不 mutate**：`commit`/`day_tick` 返回 delta 数组，由调用方施加——同 world/combat 的「求值层不落账，结算层落账」纪律。
- **law_heat 抬升用 `op:"set"` 预 clamp（≤10000）不用 `add`**：避 Reducer add 不做万分比上界保护，同 WorldTick law_heat 衰减用 set 的先例。**不复制 world_tile 的 law_heat 衰减**（留 WorldTick；本 lab 只抬升 heat + 演化 `wanted.*`）。
- **target_path 含点 ID 必须包裹**：`world.tiles./tile.qinghe.town/.law_heat`、`wanted.heat_by_faction./faction.six_doors/`（S5 双射；用 `WorldDelta.join_segments` 构造，勿手拼）。
- **状态落点**：玩家通缉聚合挂 GameState **顶层 `wanted` 子树**（同 `current_day`/`player_tile` 先例）；热度维度**复用 per-tile `world.tiles.<id>.law_heat`**（不新建 heat 字段）；势力记仇 = `wanted.heat_by_faction` map。
- **只做六扇门、砍价版两维**（罪行 `wanted_points` + 热度 `law_heat`）——不做锦衣卫 / 犯罪六维的另四维（proof_strength/public_awareness/完整 faction_grudge/contraband_value）/ 审判·监狱 UI / 降险动作 / 战斗结算 / 经济联动（各归二期或别的 lab，见 SPEC 范围）。
- **消费 world 状态尽量经 GameState dict 不 import world_tile_lab 类**（law_heat 是裸 int，同 WorldTick）；唯一 contract 类型交互 = 复用 `WorldEncounterTrigger`（追捕触发器同 schema），`check_lab_boundary` WHITELIST 届时加 `crime_law_lab → world_tile_lab`。
- **内容（crime/触发器 JSON）走 content linter**；犯罪 tag 用 core tag_registry 的 **law 域**（theft/assault/murder/robbery/contraband/jailbreak 已登记，不新建域）；`crime.*` 内容 ID 两段合法（namespace 可省白名单）；运行时罪案实例用 `crime#NNNNNN`。
- prototype/ 类名带 `Cl` 前缀（沉淀类同样 `Cl` 前缀，如 `ClWantedState`/`ClCrimeLedger`/`ClLawSim`；`CrimeDef`/`CrimeEvent` 若判定为跨 lab 公共契约类型可议裸名，立项暂定 `Cl` 前缀避全局 class_name 撞名）。
