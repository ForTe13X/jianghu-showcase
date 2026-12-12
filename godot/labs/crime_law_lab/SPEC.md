# crime_law_lab SPEC

> 设计权威：docs/phase0/…§08（犯罪维度/六扇门/邪道收益曲线）+ §8「与执法系统联动」+ §9「通缉与执法 UI」；FEASIBILITY §五「砍价版支柱二」（犯罪两维 罪行+热度、只做六扇门）；PROJECT_CHARTER 铁律 #3（世界经犯罪/执法演化）/#5（邪道可走：短期高、中长期压力大）/#6（逃课是正式玩法）。
> 定位：砍价版**支柱二**的一半——「群殴战斗 + 简化犯罪追捕」里的**犯罪/执法**内核。让 world_tile_lab 已存在但目前只会衰减的 `law_heat`（+ `bandit_activity`/`faction.*`）真正**有输入源**——避免 FEASIBILITY 警告的「每个模块很酷但拼不起来」。

## 目标（一句话）

用 core 的确定性地基（WorldDelta/Reducer/StateHash/RngService 现成）实现**通缉/悬赏/执法响应/追捕遭遇**的确定性内核：玩家作恶 → 抬升所在 tile `law_heat` + 玩家 `wanted`（罪行累加）→ 悬赏与执法响应升级 → 出行时按 heat/通缉掷出**六扇门追捕遭遇**（复用 WT7 的 `enc.*`→`encounter.*` seam + combat 已有捕网手/弩手/围捕拓扑/breakout）——**headless 可复现**，同 world_tile_lab/combat_lab 一样先证明确定性内核，再接 skeleton/combat。

## 为什么这个支柱

- **让已有世界状态活起来**：`law_heat`（WT1 落地、WT4 每日衰减 100/万分比、WT6b 调参）目前**只有出口没有入口**——世界只会让它衰减，没有任何系统抬升它。犯罪 lab 是它的第一个**真实输入源**（犯罪即抬 heat）。`bandit_activity`（TravelResolver 掷遭遇的权重）与 `faction.six_doors`/`faction.black_wind`（tile seed 已引用、尚无内容集）同理获得语义。
- **群殴的「为什么打」**：combat_lab 已就位捕网手（`skill.net.pao_wang`/`status.net` immobilize）、弩手 role、三面围捕拓扑（`topology.arena.encircle`）、breakout stance（逃离=正式胜利）——全部是为「六扇门围捕」设计的零件，但**目前没有系统去触发它们**。犯罪 lab 供给「被通缉 → 追捕遭遇」这个触发语境，二者互相成就（FEASIBILITY §五.2）。
- **邪道收益曲线的骨架**（铁律 #5 / phase0 §8.3）：短期作恶收益高、中长期通缉/悬赏/围捕压力上升——本 lab 是「中长期压力」那一半的确定性载体。

## 范围

**首版做**（CL 系列，纯犯罪/执法内核，全 headless）：
- **CrimeDef**（`crime.*` 罪案目录，纯数据 + fail-loud loader + schema + drift 门，同 CharacterState/WorldTileState/StatusDef 风格）——每种罪行的 `wanted_delta`/`law_heat_delta`/`bounty_delta`/`tags`（**law 域**）。
- **WantedState**（GameState 顶层 `wanted` 子树的形状 + 归一化/校验）——玩家的**罪行累加维度**：`wanted_points`（衰减）/派生 `wanted_tier`/`bounty`/`heat_by_faction`（砍价版仅 `faction.six_doors`）/`crimes` 台账。
- **CrimeEvent**（运行时罪案记录，纯数据，实例 ID `crime#NNNNNN`）——「玩家在 tile T 于第 D 天犯了 crime.X，是否被目击」。
- **CrimeLedger（作恶结算）**：`commit(state, crime_event) -> Array[WorldDelta]`——**只产 delta 不 mutate**（同 WorldTick 纪律），抬 `wanted_points` + 所在 tile `law_heat`（**op:set 预 clamp ≤10000**，同 WT4 对 Reducer add 不做边界保护的规避）+ `heat_by_faction` + 追加罪案 + 重算 tier/bounty；经 core `Reducer.apply` 施加（硬约束 #1）。
- **LawSim（执法日 tick）**：`day_tick(state, rng) -> Array[WorldDelta]`——**只产 delta**，`wanted_points` 随天数衰减（旬尺度，同 law_heat 调性）+ 重算 tier/bounty。这是 world_tile_lab SPEC 明确递延的「多 sim 层」之一（§10 tick 顺序里的 **LawSim**，WorldTick 只做了 law_heat 基线衰减，本 lab 补罪行侧）。
- **六扇门 seed 内容 + 追捕触发器**：`enc.qinghe.six_doors_pursuit*`（`WorldEncounterTrigger`，复用 WT7-design 的 `enc.*`→`encounter.*` seam）指向六扇门围捕 `encounter.*`（捕网手+弩手+捕快、breakout 拓扑）；wanted_tier 阈值/悬赏表 seed。
- **确定性 harness**（`--crimesim`：提交一串罪案 + 跑 N 天 law tick，golden StateHash + 同 seed 双跑比对，对标 combat `--sim` / world `--worldsim` / core S8）。

**首版不做**（各归后续/冻结）：
- **锦衣卫**（phase0 §8.2 越界事件高压层：封城/弩阵/百户高手）——PROJECT_CHARTER「冻结」清单，二期。首版**只做六扇门**。
- **犯罪六维砍到两维之外的四维**：`proof_strength`（证据强度）/`public_awareness`（知名度传播）/`faction_grudge`（完整势力记仇，砍价版退化为单 `heat_by_faction[six_doors]`）/`contraband_value`（赃物价值）——phase0 §8.1 全维度，砍价版**只留 crime_severity + law_heat 两维**（FEASIBILITY §五）。`witnessed` bool 是 proof/witness 的**最小占位**，非完整证据系统。
- **具体审判/公堂/监狱玩法 UI**、**降险动作**（销赃/易容/投案/找人情/躲藏，phase0 §9）——那是 skeleton/UI + 经济/关系 lab 的活，本 lab 只产状态与事件。
- **战斗遭遇结算**：追捕→战斗竖切=skeleton 集成（同 WT7b 接法），本 lab 只产 `enc.*` 触发器（contract seam），**不 resolve、不碰渲染**。
- **经济联动**（商店拒售/黑市压价/医馆不治通缉犯，phase0 §8/§9）——依赖尚不存在的 economy_lab（`contraband` tag 已在 economy/law 双域登记，接口留待）。
- **跨地区 heat 扩散**（画影图形跨 tile 传播）——首版 heat 是 per-tile 局部量（WT 已有），跨区扩散归后续 LawSim/世界扩散层。

## 机制验收（headless 可判定）

- **CrimeDef round-trip**：`from_dict → to_dict` 稳定，全整数（万分比/档位），fail-loud 守卫（未知键/负值/超界 reject 非 clamp，同 WorldTileState 纪律）；`tags` 属 **law 域**（R3）。
- **CrimeLedger 确定性**：同 state + 同 crime_event → 同 WorldDelta 序列；`law_heat` 抬升 op:set 预 clamp（不越 10000 上界）；只产 delta 不 mutate（deep-copy 校验）。
- **WantedState 派生一致**：`wanted_tier`/`bounty` 是 `wanted_points` 的纯函数（阈值表驱动），同 points → 同 tier/bounty。
- **LawSim 确定性**：同 seed 跑 N 天 → 同 wanted 终态（StateHash golden 冻结）；tick 只经 WorldDelta→Reducer 改状态（不直接 mutate）；衰减 op:set 预算 floor 0（同 WT4）。
- **content linter**：crime seed 的引用（`crime_id`→crime、`tile_id`→tile、`victim_faction`→faction、`enc`→六扇门追捕）可查；`faction`/尚无内容集的类别 R2 SKIP 不误报（同 WT5 惯例）。

## 体验验收（接 skeleton 后）

- 通缉/悬赏面板能看出「为什么危险」（phase0 §9：本地 heat / 已知罪行 / 悬赏），非只显示「通缉值 50」。
- 高 heat/高通缉下出行会撞六扇门围捕，玩家本能想逃而非杀光（breakout 正式胜利，CHARTER 核心乐趣验证）。

## 依赖与被依赖

依赖 core：WorldDelta / Reducer / StateHash / RngService（已登记 `crime` 流，见 CONTRACT 决策 #1）/ CoreNum。
依赖 world_tile_lab（**经 GameState dict 读字段，尽量不 import 类**）：per-tile `law_heat`（读+推）/ `bandit_activity` / `faction.*` / `current_day`；`enc.*`→`encounter.*` seam 复用 WT7 的 `WorldEncounterTrigger`。
产出：CrimeDef / CrimeEvent / WantedState / CrimeLedger / LawSim / 六扇门 `enc.*` 追捕触发器。消费方：skeleton（通缉面板 + 出行触发追捕，同 WT7 接法）、combat（追捕 encounter seam）、future economy/relationship（消费犯罪事件）。

## 参考文档

docs/phase0/…§08 犯罪、邪道、执法 + §8 与执法系统联动 + §9 通缉与执法 UI；docs/analysis/FEASIBILITY_ANALYSIS.md §五（砍价版）；docs/design/COMBAT_DESIGN.md（捕网/围捕/breakout 零件）；godot/labs/world_tile_lab/（law_heat/enc seam 先例）；docs/adr/0002（五条硬约束落地）、0005（战前表达/回放）。
