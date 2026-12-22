# world_tile_lab 局部约束（自动加载）

- 只修改本目录与 godot/tests/ 下 world tile 相关测试；**不改 core、不改其他 lab**。
- **本 lab 消费 core，不重写**：world 状态变化经 core `WorldDelta → Reducer.apply`（ADR-0002 #1，唯一改状态处）；随机只走 `RngService` 的 **world/tile** 流；指纹用 `StateHash`；数值全整数（万分比/档位）。
- **WorldTick 只产 WorldDelta 不 mutate**：`day_tick` 返回 delta 数组，由调用方施加——同 combat 的「求值层不落账，结算层落账」纪律。
- **target_path 含点 tile ID 必须包裹**：`world.tiles./tile.qinghe.bamboo_road/.law_heat`（S5 双射；用 `WorldDelta.join_segments` 构造，勿手拼）。
- **不做 local map / micro scene / persistent delta / 多 sim 层 / 战斗遭遇结算**——本 lab 只做宏观层（grid/fog/travel/单 sim tick）。ADR-0007 已退役通用 local-map 预留；PROJECT_CHARTER 与 ADR-0015 已授权 skeleton 消费层以 `tile.qinghe.town` 作为唯一手工、可步行 town sub-map，沿用本 lab 的 world-tile 出行/时间/资源权威。本 lab 不实现镇内 renderer 或通用框架；其他 tile 仍 macro-first，第二张 local map 或通用 `LocalMapSpec` 须另立 ADR，不存在默认“后续 lab”。
- 内容（tile JSON）走 content linter；terrain 域用 `data/registries/terrain_registry.json`，world tag 用 core tag_registry 的 world 域（不新建）。
- prototype/ 类名带 `Wt` 前缀。
