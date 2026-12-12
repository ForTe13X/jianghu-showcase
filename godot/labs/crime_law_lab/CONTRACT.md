# crime_law_lab CONTRACT

## SourceV3 local response consumer

The [new local source](../../game/battle/LOCAL_CIVILIAN_SOURCE_V3_CONTRACT.md) reuses `crime.assault` and its unchanged +30wanted/+800local heat/+80bounty arithmetic. The game-layer transaction independently replays each distinct resident's first accepted offensive start, or first real authorized collateral hit, and commits one source-bound assault per affected person/attempt. Target alert remains separate from a third party's physical sight/report. `civil_report_committed` and officer arrival never charge the offense again. Speech, refused commands and mere proximity do not authorize crime.

Only a saved, drained kernel custody proof (engaged living officer and downed player) opts this new consumer into the existing `LawSim.resolve_pursuit(...,"lose",tile)` consequence: wanted relief100, local heat relief1000, current-day grace anchor, floor0, existing bounty recomputation. Persistent HP is1 after this proven capture while the receipt retains raw terminal0 and the existing bruise cap. No fine, confiscation, jail transfer or served days is implied. Other V3 outcomes keep wanted/heat unchanged; the old separate travel-pursuit consumer retains its own escape/win relief. Main composes law, life/pose, receipt and clear-active in one exactly-once CAS image; crime module remains deterministic, pure and RNG-free for these operations.

## A19 two-resident consumer binding — finite runtime implementation activated

[`QINGHE_RESIDENT_VIOLENCE_A19`](../../../docs/design/QINGHE_RESIDENT_VIOLENCE_A19.md) 仅增加
Skeleton 的沈说书/茶棚一层 explicit consumer，复用阿禾既有 crime.assault 与 east_teahouse_floor_1_public。
该规则是作者化公共场所 witnessed=true，不从同场 sprite 推断某个见证人。无 CrimeDef/Event/Ledger/State/RNG schema 变更。
两目标仍各自一份真实 BattleReport → 一条 ClCrimeEvent → 一次 ClCrimeLedger.commit → 一次 crime Reducer.apply，
沿用 max+1 crime#NNNNNN、wanted points/tier、tile law_heat、faction.six_doors 及追捕/被擒后果。
Main 公共 binding 的 pre_state_hash 先阻止旧 signal 构造新 plan；内部 transaction prehash/report/crime identity 检查仍保留。
成功非击倒战斗后同日恢复/冷读档不能重放旧 binding；新的两段确认可以产生下一条有效独立犯罪，不可用旧 receipt 锁住所有居民。
存盘失败必须保持原 save bytes/live state/seed/count/sequence/heat/RNG 并释放 pending；新两段确认同 prestate 重试须同 report/crime ID。
没有平行 wanted、犯罪倍率或 court/prison/ransom/confiscation 场景。精确代码树
`f08ec129e75335215374081c7dac1e00e5d7be59` 已通过未武装/取消/隐藏/切目标、两位居民真实二段激活、exactly-once、
保存失败重试、同日恢复/冷读档旧binding拒绝等实现与独立反例；Git/CI/原生/视觉/Human门仍独立。

## QINGHE-TARGETED-VIOLENCE-1 admission boundary（ADR-0015）

清河镇 targeted violence 必须复用现有 interaction、automatic combat 与本 lab 的 `CrimeEvent`/`CrimeLedger`/`LawSim`；
禁止建立 Town 私有罪值、星级、追捕表或平行 wanted 子树。玩家可见的 GTA-like graduated pressure 在江湖语义中只投影
既有 `wanted_points`/`wanted_tier`、所在 tile `law_heat` 与 `heat_by_faction["faction.six_doors"]`。

### authoritative sequence

`disturb intent → target angry outcome → one immutable BattleReport → one witnessed CrimeEvent →
CrimeLedger.commit once → wanted/law/faction escalation → LawSim pursuit → existing pursuit/capture resolution`

- interaction intent 和 angry presentation 都不是罪案事实；只有已提交的自动战斗结果满足已声明 witness 判据后，consumer
  才能构造现有 `ClCrimeEvent`。combat 仍只 resolve 一次，renderer 只播放同一 `BattleReport`，本 lab 不解析画面或重算战斗。
- 每个 violent transaction 必须映射到一个稳定、唯一的 `crime#NNNNNN`。`wanted.crimes` 是 exactly-once ledger；重复
  signal、BattleReport replay、Town return、save reload 或 retry 再交同一 instance 时，`CrimeLedger.commit` 必须按现有
  duplicate-instance gate fail loud，不能第二次抬 `wanted_points`、`law_heat`、bounty 或 faction heat。
- `witnessed == false` 时 consumer 必须停在未入账的 interaction/battle receipt，不得调用 `CrimeLedger.commit`，canonical
  状态保持逐位不变；若 Following implementation 要把这道门下沉到 ledger，须同棒更新其 public contract 与测试。
  缺失/非法 victim/tile/day、未来或倒序 event、未知 crime definition、invalid wanted/world shape 继续按既有三值纪律
  fail loud；不得提交半套六步 delta，也不得为了补字段消费 RNG。
- graduated escalation 继续由现有 thresholds/registry 派生：`clean → suspect → wanted → notorious → kill_on_sight`；
  pursuit chance/encounter mapping 继续由 `ClLawSim.roll_pursuit` 与 `faction.six_doors` 内容权威决定。Town UI 只能投影，
  不能直接调 tier、heat 或 capture 结果。
- 现有 pursuit/capture 是本阶段后果上限。公堂、完整审判、监狱、赎金、没收与牢狱场景仍属后续独立合同；
  不得用 capture 文案假装这些系统已实现。

### dependency and negative gates

本 seam 依赖 ADR-0015 的 bounded living-state 持久化与一份可唯一关联 BattleReport/CrimeEvent 的 consumer receipt 先绿。
在此前 Current 仅同步合同，Ready movement/building 不产生新犯罪路径；Following 才接 violent escalation。
重复事件 double-commit、未见证斗殴加罪、离开清河后把罪记到 `tile.qinghe.town`、renderer resimulate、无 canonical
transaction receipt 的 UI 回放均为必须转红的负面用例。

> 当前 schema_version：1。公共面已被 skeleton 消费，按**冻结契约**处理；破坏性变更须同棒更新双方 CONTRACT 与回归测试，**只有影响持久化形状时**才 bump save version 并登记迁移。
> **本 lab 消费 core，不改 core**（同 combat_lab/world_tile_lab/CLAUDE）：犯罪/执法状态变化经 core `WorldDelta → Reducer`，随机走已登记的 `crime` 命名流（决策 #1 已落地），指纹用 `StateHash`，数值全整数（万分比/档位）。
> **本 lab 消费 world 状态但尽量不 import world_tile_lab 类**：`law_heat` 等是 GameState dict 里的裸 int，同 WorldTick 直接操作 state 树的惯例——只在必要时（如复用 `WorldEncounterTrigger`）走 contract 类型交互，届时 `check_lab_boundary` WHITELIST 补 `crime_law_lab → world_tile_lab`。

## 输出类型（字段级要点，CL 系列逐棒填实）

- **CrimeDef**（`godot/labs/crime_law_lab/crime_def.gd`，`class_name ClCrimeDef`，**CL1 已交付**）：一种罪行的目录条目。纯数据 RefCounted + 归一化 loader（`from_dict`/`to_dict`/`from_json_string`，fail-loud，全整数——ADR-0002 #4），同 WorldTileState/StatusDef 风格。**class_name 定案 = `ClCrimeDef`（Cl 前缀）**：CLAUDE.md 局部约束「沉淀类同样 Cl 前缀」的落地——裸名 `CrimeDef` 需论证其为「明确的跨 lab 公共契约类型且无撞名风险」，CL1 首棒无跨 lab 消费者（唯一消费者 = 同 lab CL3 CrimeLedger；skeleton/combat 集成属 CL7+），保守取 Cl 前缀避全局 class_name 撞名。字段（键序权威 `ClCrimeDef.CRIME_KEYS`）：
  - `schema_version`(int,1) · `id`(必填非空 `crime.<name>`；`crime` 在 **namespace 可省白名单**内→两段 ID 合法，如 `crime.theft`；格式校验归 linter) · `display_name`(可选，唯一允许中文) · `wanted_delta`(int **≥0**——**罪行维度**贡献，犯此罪给玩家 `wanted.wanted_points` 加的点数；phase0 §8.1 `crime_severity` 的落地) · `law_heat_delta`(int **万分比 [0,10000]**——**热度维度**贡献，犯此罪对**所在 tile** `law_heat` 的即时抬升量，与 WT `law_heat` 同量纲) · `bounty_delta`(int **≥0**——基础悬赏贡献额，**绝对量非万分比**，同 `resource_pools` 值口径) · `tags`(string[]，**law 域**，R3——如 `theft`/`assault`/`murder`/`robbery`/`contraband`/`jailbreak`，全部**已在 core tag_registry law 域登记**，不新建)
  - **量纲纪律**（同 WorldTileState WT1）：`law_heat_delta` = 万分比 [0,10000]（超界 **reject** 非 clamp）；`wanted_delta`/`bounty_delta` = 非负整数（档位/绝对量，无上界）。**首版数值全为手工首拍**（同 WT law_heat 500→100 的 WT6b 调参先例，正式平衡归 `--crimesim` 实测后的调参 session，不在立项内定死）。
  - schema 权威 `data/schemas/crime_def.schema.json` + drift 门 `test_crime_def.gd`（`CRIME_KEYS` ↔ schema `keys` 锁死，同 combat/world 类型）。content linter：`data/crimes` 内容集接入 `tools/check_content.py`（R3 tags→law 域 / R1 ID 重复 / R4 若有权重）。
  - **seed catalog**（`data/crimes/*.json`，CL1 或 CL5）：`crime.theft`（盗窃）/`crime.assault`（斗殴伤人）/`crime.murder`（杀人）/`crime.robbery`（劫掠/劫镖）/`crime.contraband`（走私违禁）/`crime.jailbreak`（劫狱/拒捕）——6 条，`tags` 全取自 law 域已登记 token，`wanted_delta`/`law_heat_delta`/`bounty_delta` 按严重度递增手工首拍。
- **WantedState**（`godot/labs/crime_law_lab/wanted_state.gd`，`class_name ClWantedState` 或形状校验器，**CL2**）：玩家**罪行维度**的聚合状态，活在 GameState **顶层** `wanted` 子树（见「GameState 落点」）。纯数据 + 归一化/`is_valid` 形状校验（同 skeleton `SkeletonGameState.is_valid` 的「消费层管形状」分工——core 只管完整性 hash）。字段（键序权威 `WANTED_KEYS`）：
  - `wanted_points`(int ≥0——罪行累加，`CrimeLedger` 抬升 / `LawSim` 衰减) · `wanted_tier`(string——**派生**档位，取自 `wanted_tier_registry`：`clean`/`suspect`/`wanted`/`notorious`/`kill_on_sight`；loader 内枚举校验，非 registry 运行时依赖) · `bounty`(int ≥0——当前悬赏额，**派生**自 tier + 累加的 `bounty_delta`) · `heat_by_faction`({`faction.*`:int}——各势力记仇度，**砍价版仅** `faction.six_doors`；键非空字符串·canonical 字母序·键不受 R5，同 `resource_pools` 惯例) · `crimes`(string[] 罪案实例 ID `crime#NNNNNN`——已知罪行台账；或存 CrimeEvent dict，CL2/CL3 定) · `last_crime_day`(int ≥0——衰减计时锚)
  - **派生函数**（纯静态，无副作用）：`WantedTier.tier_of(points) -> String`（阈值表驱动，同 points → 同 tier）+ `bounty_for(tier, accumulated) -> int`。**阈值表 = CL2 常量首拍**（同 `WorldTick.LAW_HEAT_DECAY_PER_DAY` 常量 + WT6b 调参先例；若日后 tier 需携带丰富数据→升级为 `WantedTierDef` 内容类型，见决策 fork）。
  - `wanted_tier` **是 `wanted_points` 的纯函数**；`bounty` **是 tier base + 状态中已累计的 crime `bounty_delta`**。`CrimeLedger`/`LawSim` 每次改 points 后仍须**在同一批 delta 内**用 op:set 重写 tier/bounty（不留悬空派生字段，同 combat「派生字段不进 canonical state 除非重算」纪律）。禁止把 bounty 简化成只看 points，或把当前玩家的 bounty 当作其应收 coin。
- **CrimeEvent**（`godot/labs/crime_law_lab/crime_event.gd`，`class_name ClCrimeEvent`，**CL3**）：一条运行时罪案记录。纯数据 RefCounted + 归一化 loader（同 GameEvent 风格——「发生了什么」的记录，**非事实源**；`CrimeLedger` 读之产 WorldDelta）。字段（键序权威 `EVENT_KEYS`）：
  - `instance_id`(必填 `crime#NNNNNN`——运行时实例格式，ids_and_tags §1 已定，**与内容 ID 空间分离**) · `crime_id`(必填 `crime.*`→CrimeDef，R2) · `tile_id`(必填 `tile.*`→WorldTileState，R2) · `day`(int ≥0) · `witnessed`(bool，默认 false——proof/witness **最小占位**，完整 `proof_strength`/`public_awareness` 归二期) · `victim_faction`(可选 `faction.*` 或 null——`faction_grudge` 最小占位) · `wanted_delta`(int ≥0——本次实际加点快照，供台账/回放核对)
  - **注**：CrimeEvent 也可建模为 core `GameEvent`（`type:"crime_committed"`+payload）。定为独立类型的理由（待 CL3 落地时复核，同 WT7-design `enc.*` vs `encounter.*` 的结构不匹配论证）：犯罪记录字段固定且要进台账/悬赏计算，独立 loader 比 opaque payload 的 int 归一化更省事——但**若 CL3 发现无独立字段刚需，退回复用 GameEvent**（不设计假设性未来需求）。
  - **ID 格式门（codex cycle#3 Finding 3）**：运行时记录无 content linter，故 `from_dict` 经本 lab 内 `ClIdFormat` **强制格式**——`instance_id ~ ^crime#[0-9]{6}$` / `crime_id ∈ crime.*` 类别 / `tile_id ∈ tile.*` 类别 / `victim_faction`（非 null 时）`∈ faction.*` 类别，不合格 → push_error 返回 null。存在性（∈ crime_defs / ∈ world.tiles）仍归 CrimeLedger（格式在边界 loader、存在性在结算层）。
- **CrimeLedger（作恶结算）**（`godot/labs/crime_law_lab/crime_ledger.gd`，`class_name ClCrimeLedger`，**CL3**）：`commit(state: Dictionary, event: ClCrimeEvent, crime_defs: Dictionary) -> Array`（静态函数）——**只产 WorldDelta 不 mutate**（同 WorldTick 纪律），由调用方经 `Reducer.apply` 施加（ADR-0002 #1）。产出（`target_path` 含点 ID 一律 `WorldDelta.join_segments` 包裹，勿手拼）：
  1. `wanted.wanted_points` `op:"set"`（预算 `旧值 + CrimeDef.wanted_delta`，无上界）
  2. **所在 tile** `world.tiles./tile.X/.law_heat` `op:"set"`（**预算 clamp** `min(10000, 旧值 + CrimeDef.law_heat_delta)`——**用 set 不用 add**，避 Reducer add 不做上界保护，同 WT4 law_heat 衰减用 set 的纪律）
  3. `wanted.heat_by_faction./faction.six_doors/`（或 `event.victim_faction`）`op:"set"` 预算累加
  4. `wanted.crimes` `op:"append"` 追加 `event.instance_id`
  5. `wanted.wanted_tier` / `wanted.bounty` `op:"set"` 重算（读新 points）
  6. `wanted.last_crime_day` `op:"set"` = `max(旧 last_crime_day, event.day)`（**codex cycle#3 Finding 4**：max 防倒序重放回拨衰减锚点）
  - **fail-loud**（同 WorldGrid/WorldTick 装配期纪律；**codex cycle#3 边界输入校验加固**）：
    · `state.wanted` 缺失或非 Dictionary / **坏形状**（`ClWantedState.is_valid` 不过——Finding 2：缺字段/非整数/负值/非法 tier/非法 heat map/非法 crimes）→ null。
    · `event.crime_id` 不在 `crime_defs`（或值非 `ClCrimeDef`）/ `state.world·world.tiles` 非 Dictionary / `event.tile_id` 不在 `state.world.tiles` → null。
    · **`event.instance_id` 已在 `wanted.crimes` 台账 → null**（codex#3 finding 1：instance_id 是罪案一等身份，唯一性在结算层强制——`ClWantedState.is_valid` 只验 `crime#NNNNNN` 格式不验唯一/连续，坏档 + 朴素 size+1 生成器可能撞既有 ID；调用方生成器应用 **max+1** 而非 size+1）。
    · **所在 tile 的 `law_heat` present 时须 `TYPE_INT ∈[0,10000]`**（Finding 2：不静默当 0 兜底；缺键才默认 0）。
    · **`state.current_day` 须非负 int；`event.day > current_day` 拒（未来罪案）；`event.day < 旧 last_crime_day` 拒（倒序重放回拨锚点——补记历史罪案未在 CONTRACT 授权，保守取拒）**（Finding 4：时间因果）。
    · **无上界字段累加（`wanted_points` / `heat_by_faction` 值 / bounty accumulated）溢出 INT64 → 拒**（Finding 1：near-max 值疑为 corrupt state，宁 fail-loud 不静默溢出为负破坏「非负」不变量）；`law_heat` 改 **clamp-before**（`旧值 ≥ 10000−delta ? 10000 : 旧值+delta`——对 valid 输入与 `min(10000,旧+delta)` 逐位一致、对 corrupt near-max 旧值也不溢出为负）。
    **CL3 首版不消费任何 RngService 流**（全确定性算术，决策 #1 的第一个 RNG 消费点在 LawSim 追捕掷骰，递延）。
- **LawSim（执法日 tick）**（`godot/labs/crime_law_lab/law_sim.gd`，`class_name ClLawSim`，**CL4 + CL4b + 追捕回写**）：**三个并列静态 endpoint**——`day_tick`（确定性衰减，零 RNG，CL4）、`roll_pursuit`（追捕掷骰，走 `crime` 流，CL4b）与 `resolve_pursuit`（追捕战斗结算回写，零 RNG）。**这是 world_tile_lab §10 tick 顺序里递延的 LawSim 层**（WorldTick 已做 law_heat **基线衰减**，本 sim 补**罪行侧**，二者不重复：law_heat 衰减留 WorldTick，本 sim 只碰 `wanted.*` + 产追捕 seam 信号 + 追捕后果回写）。
  - **`day_tick(state: Dictionary, rng: RngService) -> Array`**（签名对齐 `WorldTick.day_tick`）——世界执法演化**只产 WorldDelta 不 mutate**，调用方经 `Reducer.apply` 施加。**本 endpoint 零 RNG**（衰减是确定性整数算术，rng 参数不消费）。内容：
    1. **`wanted_points` 衰减**：`current_day - wanted.last_crime_day` 达衰减周期后每天固定衰减 `WANTED_DECAY_PER_DAY`（**首拍常量**，旬尺度，同 `LAW_HEAT_DECAY_PER_DAY` 调性），`op:"set"` 预算 floor 0；已 0 跳过（避空转）。
    2. **重算 `wanted_tier`/`bounty`**（读衰减后 points）。
    - **结构 fail-loud**（同 WorldTick；**codex cycle#3 边界输入校验加固**）：`state.current_day` 缺失/非整数 / `state.wanted` 存在但非 Dictionary 或 **坏形状**（`ClWantedState.is_valid` 不过——Finding 2）→ push_error 返回 null；`wanted` 缺失按「无通缉」处理（合法退化，空 delta——**区分「无」与「坏」**）。**`last_crime_day > current_day` → 拒**（Finding 4：未来锚点会让 `current_day−last_crime_day` 恒负 → 宽限期永不达 → 衰减被无限冻结；减法前先做顺序判断保证差非负）。
  - **`roll_pursuit(state: Dictionary, rng: RngService) -> Variant`**（**CL4b 已落地**，step 3「追捕压力」）——判定「今天六扇门是否上门追捕玩家」，**消费 `crime` 命名流**的首个 RNG 消费点（决策 #1，2026-07-25 定案）。**不是** `day_tick` 的一部分、**不产 WorldDelta**：追捕意向是「触发 `enc.*` 遭遇」的 seam 信号（瞬态 dict），对齐 `TravelResolver.travel` 的 `events`（非 delta，后续 skeleton 经 `SkeletonWorldEncounter.build_setup` 路由到战斗）。**只读 state 不 mutate**。
    - **三值返回**：`null` = fail-loud（corrupt state）+ push_error；`{}`（空 Dictionary）= 「无追捕」合法结果（gate 未过 / 掷骰未中 / 合法退化）；**非空 Dictionary** = 追捕意向 `{tile_id, wanted_tier, law_heat, chance, roll, enc_id}`。**`enc_id` 按 wanted 档映射**（CL5，用户「按 wanted 分档」定案）：`TIER_PURSUIT_ENC[tier]`——wanted → `enc.qinghe.six_doors_pursuit`（三人小队）/ notorious + kill_on_sight → `enc.qinghe.six_doors_pursuit_dragnet`（带增援天罗地网）。tier 有 base>0 却无 enc 映射 = drift → 运行时 `.get` 兜底 fail-loud（null）+ drift 锁测时守；clean/suspect 不入表（base 0，chance≤0 gate 前返回不查表）。
    - **读的字段**：`state.player_tile`（顶层 String）· `state.world.tiles.<player_tile>.law_heat`（int 万分比，键即完整 tile id）· `state.wanted.wanted_tier`（`ClWantedState` 已校验 ∈ TIERS）。
    - **chance 公式（全整数）**：`chance = TIER_PURSUIT_BASE[tier] * law_heat / 10000`（整数除 floor；结果 ∈ [0, base] ⊆ [0,10000]）。`TIER_PURSUIT_BASE`：clean/suspect=0（天然 gate）、wanted 3000 / notorious 6000 / kill_on_sight 10000（**provisional 首拍，待 CL6 `--crimesim` 调参**）。
    - **cursor 纪律（关键）**：`chance <= 0` 时在**触碰 rng 之前**返回 `{}`——保证 clean/suspect 玩家或 `law_heat=0` 的 tile **根本不实例化 `crime` 流**（游标不漂移；清白玩家跑任意多天 `snapshot_cursors()` 里无 "crime" 键）。否则掷 `crime` 流 `next_int(1,10000)`：`roll <= chance` → 触发意向 dict；`roll > chance` → `{}`（但 crime 流**已消费**）。
    - **合法退化（`{}`，无 error、无流消费）**：`state.wanted` 缺失（无通缉）/ `state.player_tile` 缺失（无位置）。**fail-loud（`null` + push_error）**：`wanted` present 但非 Dictionary 或 `is_valid` 不过 / `player_tile` present 但非非空 String / `player_tile` 合法但 `world·world.tiles` 结构非法或 `player_tile` 不在 `world.tiles` 或 tile 条目非 Dictionary / 该 tile `law_heat` **present** 时越界或非 int（**缺键才默认 0**，对齐 CrimeLedger Finding 2）。
  - **`resolve_pursuit(state: Dictionary, result: String, tile_id: String) -> Variant`**（追捕战斗结算回写——六扇门追捕打完后按胜负回写玩家 `wanted` + 所在 `tile` `law_heat`，让追捕**有后果**）——**只产 WorldDelta 不 mutate、零 RNG（不收 rng）、不 resolve 战斗**（只吃已算好的 `BattleReport.result` 字符串；resolve 是 combat 的活）。调用方（skeleton Main「上前 resolve」拿 result）经 `Reducer.apply` 施加。
    - **result 取值 = `BattleReport.result`**（combat `battle_sim.gd`：`win`/`lose`/`escape`/`timeout`）。**回写映射**（**P1 反向激励修复后，2026-07-25**）：
      - `escape`/`win`（逃脱 / 打退追兵 = 甩掉了）：`law_heat -= PURSUIT_ESCAPE_HEAT_RELIEF`（floor 0）+ `wanted_points -= PURSUIT_ESCAPE_WANTED_RELIEF`（floor 0）。**不动衰减计时锚点**（官府跟丢了）。
      - `lose`（被擒）：`wanted_points -= PURSUIT_CAPTURE_WANTED_CLEAR`（floor 0，服刑/处理清偿）+ `law_heat -= PURSUIT_CAPTURE_HEAT_RELIEF`（floor 0，**严格小于**逃脱的缓解量）+ **第三轴代价：`wanted.last_crime_day := max(旧, current_day)`**（衰减宽限期重新计时）。
      - `timeout` 或其它（无明确结局）：返回 `[]`（不回写；早返，不读 state）。
    - **P1 反向激励修复（为什么这么改）**：修复前 `lose` 给 wanted −100 / law_heat −3000，`escape` 只给 −10 / −2000——**被擒在两条轴上都严格更优**，且被擒无任何附加代价（无服刑天数、无物品/金钱损失、hp 不持久化）→ 玩家最优策略是**故意被抓清空通缉**，支柱二（犯罪-追捕）玩起来是反的。修复取「保留服刑清偿（wanted 大减仍是被擒的**唯一**好处）+ 让被擒在另两条轴上严格更差」，使二者成**真取舍**而非支配关系：
      1. `PURSUIT_CAPTURE_HEAT_RELIEF` **3000 → 1000**（严格 < `PURSUIT_ESCAPE_HEAT_RELIEF` 2000）：你正是在**此地**落网的，官府在这儿成功执法 → 此地转为重点巡查区，热度只作结案性小幅回落；逃脱是追兵扑空、线索断、布控收队 → 回落更多。`law_heat` 直接进 `roll_pursuit` 的 chance 公式，故这一轴 = 「未来还被不被追」的真实压力。
      2. **被擒重置衰减计时锚点**（新增 delta）：`wanted.last_crime_day := max(旧 last_crime_day, state.current_day)`——官府刚跟你打过照面 → `day_tick` 的 `WANTED_DECAY_GRACE_DAYS`（10 天）从今天重新计时，剩余通缉分至少一旬不消退。这是**附加代价**（真实消费者 = `day_tick` 的衰减 gate），非「少给点好处」。逃脱/打退**不**产此条。
      - 修复后偏序：被擒只在 `wanted_points` **一轴**更优，在 `law_heat` + 衰减锚点**两轴**更差 → **无支配关系**。测里的偏序锁 `test_law_sim_resolve_pursuit.gd :: test_lose_is_not_weakly_better_than_escape` 守之（三格 state 含「law_heat 已 0」的热度轴打平场景，故锚点代价被单独锁死，去掉即转红）。
      - **锚点的边界纪律**：只 `lose` 触发；取 `max` = **只前推不回拨**（同 CrimeLedger step 6 Finding 4，corrupt 的「未来锚点」旧值不被本函数拉回、也不新增因果异常）；锚点**真变**才产 delta（无变化不产，避空转）；`state.current_day` **缺失** = 合法退化（不产该条、其余照产——区分「无」与「坏」，使不带 `current_day` 的最小 state 调用方不 regress），**present 但非整数** = fail-loud（`null`，照 `day_tick` 对 `current_day` 的纪律）。
    - **常量**（**全部仍是 `provisional`**，紧邻 `TIER_PURSUIT_*`）：`PURSUIT_ESCAPE_HEAT_RELIEF=2000` 万分比 / `PURSUIT_ESCAPE_WANTED_RELIEF=10` / `PURSUIT_CAPTURE_WANTED_CLEAR=100` / `PURSUIT_CAPTURE_HEAT_RELIEF=1000` 万分比。**P1 只修「方向/偏序」，未跑实测**——绝对量（含「被擒该清偿多少」「宽限期重置是否够痛」）待 CL6 `--crimesim` + combat `--sim` 联调实测调参，**勿当定案**。
    - **产 delta**（照 `day_tick` 惯例）：`wanted_points` 真变时同批 `op:"set"` 重写 `wanted_points` + 重算 `wanted_tier`（`ClWantedState.tier_of(new_points)`）+ `bounty`（`accumulated_from(旧 tier,旧 bounty)` 保留累加、base 随档降）；被擒且锚点真变时产 `wanted.last_crime_day`（`op:"set"`，`reason=pursuit_capture_grace_reset`）；`law_heat` 真变才产一条 `op:"set"`（含点 tile id 经 `WorldDelta.join_segments` 包裹；只减不加、floor 0，仍走 set）。算出的新值与旧值全等（如已 floor 0）→ 该字段不产 delta；全无变化 → `[]`。
    - **三值返回**（对齐 `day_tick`）：`null` = fail-loud（corrupt state）+ push_error；`[]` = 无回写合法（result 无结局 / `wanted` 缺失无通缉 / 无变化）；非空 `Array[WorldDelta]` = 回写序列。**fail-loud（`null`）**：`state.wanted` present 但非 Dictionary 或 `is_valid` 不过 / `tile_id` 不在 `state.world.tiles` 或 `world·world.tiles` 结构非法 / 该 tile `law_heat` present 但非 `TYPE_INT∈[0,10000]`（缺键默认 0，对齐 CrimeLedger/roll_pursuit）/ **`state.current_day` present 但非整数**（仅 `lose` 分支读它）/ delta 构造失败。`state.wanted` **缺失** = 「无通缉」合法退化（`[]`，同 `day_tick`）。**只读 state 不 mutate。**
- **六扇门追捕触发器**（`data/encounter_triggers/*.json` **复用 world_tile_lab 的 `WorldEncounterTrigger` schema**，**CL5b 已交付**）：2 触发器 `enc.qinghe.six_doors_pursuit`（wanted 档三人小队）+ `enc.qinghe.six_doors_pursuit_dragnet`（notorious/kill_on_sight 带增援），`encounter_id` 指向六扇门围捕 `encounter.*`（**CL5a 已交付 combat_lab**：捕网手 `skill.net.pao_wang` + 弩手 + 捕快/捕头，`topology.arena.encircle`，**objective=`escape`**=逃离正式胜利——注意数据里叫 escape 不叫 breakout，breakout 是 stance/doctrine）。`roll_pursuit` 的 `TIER_PURSUIT_ENC` 按档产对应 `enc.*`。**content linter 接管**：`check_content.py` CONTENT_SETS 加 `crime_law_lab/data/encounter_triggers → world_encounter_trigger.schema.json`（R2 `encounter_id → encounter` 跨 lab 解析到 combat_lab）。玩家真实状态注入沿用 WT7b 的 `SkeletonWorldEncounter.assemble`（GameState 玩家覆盖模板占位）。**接线缺口留 CL7**：`SkeletonWorldEncounter.TRIGGERS_DIR` 硬编码 world_tile_lab 目录，找不到本 lab 的触发器——CL7 skeleton 集成时解决（多目录查找/注册）。
- **`--crimesim` 确定性 harness**（`sim/crime_sim_runner.gd`，**CL6 已交付**，对标 combat `sim_runner.gd` / world `world_sim_runner.gd` / core `ReplayHarness`）：`godot --headless --path godot -s res://labs/crime_law_lab/sim/crime_sim_runner.gd -- --crimesim --seed <n> --days <k> --crimes <crime.id@tile.id:day[,...]> [--player-tile <tile.id>] --out <abs.json>`。串 `CrimeLedger.commit`（按 day）+ `LawSim.day_tick`（衰减）+ `roll_pursuit`（追捕掷骰，经 harness rng 消费 `crime` 流）逐日演化（经 `ReplayHarness.run`）→ golden `StateHash` + 同 seed 双跑逐位比对。产 `<out>.json` + 兄弟 `<out>.md`（罪案表 + wanted 终值 + 各 tile law_heat 演化 + 追捕日志）。**非内容契约、非 sim core**——一次性 headless 编排器，同 combat/world 惯例不进 `godot/core/`，无 GUT drift 门。**lab-contained**：不 import 任何其他 lab 类（不碰 world_tile_lab 的 `WorldTileState`/`WorldGrid`/`WorldTick`），`check_lab_boundary` 恒 0 违规。
  - **step 序列模型**：`ReplayHarness` 的 step 读「本 step 之前」的 state（deltas 本步末统一施加），故按天拆步。day d 从 1 到 N：① `advance_to_d`（`[WorldDelta(current_day=d, op:set)]` 独立成步，使后续 commit/decay 读到 d）② `commit_<event>`（该 day 每桩罪案一步，按序，此时 current_day 已是 d，验 `event.day(==d) ≤ d` ✓，抬 wanted_points + law_heat + tier/bounty + last_crime_day）③ `pursuit_decay_d`（每天恰一步：`roll_pursuit` 读 POST-commit wanted_tier+law_heat 消费 crime 流、旁路记录意向 + `day_tick` 衰减 deltas；不在此步推进 current_day）。
  - **合成极简 tile `{law_heat:0}`，不加载真 WT seed**（避免 import `WorldTileState` 跨 lab + JSON int-as-float 非 canonical——真 WT tile 集成归 CL7 skeleton）：初始 state = `{current_day:0, player_tile, wanted: new_empty(), world.tiles.<id>={law_heat:0}}`，tile 集 = `--crimes` 所有 tile_id ∪ {player_tile}。**不跑 WorldTick**（law_heat 衰减留 WT——本 sim 只随犯案累加抬 law_heat[commit]、不衰减，只演化 `wanted.*`[day_tick]）。
  - **双跑比对含 pursuit_log + rng_cursors**（关键）：`roll_pursuit` **不改 state**（只读 + 消费 crime 流）→ step_hashes/final_hash 与是否触发追捕无关，RNG 依赖只体现在 crime 流游标（rng_cursors）+ 记录的追捕意向（pursuit_log）上，故双跑比对 = `final_hash` && `step_hashes` && **`pursuit_log`** && `rng_cursors`（state hash 不足以抓 roll_pursuit 的非确定性）。
  - **CLI**：`--crimesim`（必填模式声明）· `--seed`（int，默认 1）· `--days`（正整数，默认 30）· `--crimes`（逗号分隔 `crime_id@tile_id:day`，空/省略合法=无罪案；`instance_id` 按**输入序**生成 `crime#000001..`，事件按 day 稳定排序·同 day 保输入序；`day∈[1,days]`——day 0 无 advance 承载、day>days 永不 commit，故越界在解析边界 fail-loud→quit(2)）· `--player-tile`（可选，roll_pursuit 读的玩家 tile，默认=第一桩罪案 tile，无罪案则 `tile.qinghe.town`）· `--out`（abs.json，同名 .md 写旁边）。退出码：0 成功 / 1 结构失败或确定性破坏或写盘失败 / 2 参数或 --crimes 解析失败。**本 harness 只计算不调参**（同 combat --matrix 纪律；`TIER_PURSUIT_BASE`/chance 公式/衰减常量/CrimeDef 三 delta 均 provisional，实测调参留后续 session）。

## GameState 落点

**决策 #2 定案（本 CONTRACT 拍板，见下「关键设计决策」）**：犯罪/执法状态**三路分放**，对齐 world 的 GameState 落点惯例——

- **玩家通缉聚合 = GameState 树顶层 `wanted` 子树**（与 `current_day`/`player_tile`/`world` 同级）：`{wanted_points, wanted_tier, bounty, heat_by_faction, crimes, last_crime_day}`。理由：通缉是**玩家**属性（随行者走遍江湖），非 tile 属性——同 `current_day`/`player_tile` 顶层先例。调用方须在初始 state 播下空 `wanted`（`new_game` 时，同 WT4 播 `current_day:0` 的纪律）。
- **热度维度 = 复用 per-tile `world.tiles.<wrapped-tile-id>.law_heat`**（区域尺度，WT1 已有）：犯罪即在**所在 tile** 抬 heat（`CrimeLedger` op:set clamp），WorldTick 每日衰减——**这个「有入口又有出口」的闭环正是选犯罪支柱的核心理由**。犯罪 lab **不新建 heat 字段**、不复制衰减逻辑。
- **势力记仇 = `wanted.heat_by_faction` map**（砍价版仅 `faction.six_doors`）：小 map 而非独立顶层子树——砍价版只六扇门，但 map 形状为二期锦衣卫/`faction.black_wind`（作恶反而涨黑道贵客声望）留口。

**新增顶层 `wanted` 字段**：GameState 树**顶层**子树（与 `world` 同级），玩家通缉的唯一权威。**`CrimeLedger` 是首个写入者、`LawSim` 是衰减推进者**；skeleton `SkeletonGameState` 后续须在 `STATE_KEYS`/`is_valid`/`new_game` 播种约定里接入（同 WT7a 接 `current_day`/`player_tile`/`world` 的先例，届时回填 skeleton CONTRACT）。

## 与已有世界状态的集成（接点清单）

| world 状态字段 | 犯罪 lab 怎么用 | target_path（含点 tile ID 用 `/` 包裹） |
|---|---|---|
| `law_heat`（WT，万分比 tick 衰减） | **推**：犯罪抬升（op:set clamp ≤10000）；**读**：LawSim 算追捕压力 | `world.tiles./tile.qinghe.town/.law_heat` |
| `bandit_activity`（WT，TravelResolver 掷遭遇权重） | **读**（后续）：追捕遭遇可与匪患遭遇共用出行掷骰位（决策 #1） | `world.tiles./tile.qinghe.blackwind_foothill/.bandit_activity` |
| `owner_faction`/`nearby_factions`（`faction.*`） | **读**：受害势力/追捕方判定（`faction.six_doors` 有巡逻则响应强） | tile seed 引用，非 delta |
| `current_day`（WT4 顶层） | **读**：CrimeEvent.day / LawSim 衰减计时 | `current_day`（普通段） |
| `encounter_tables`（WT，`enc.*`） | **写**（后续）：高通缉 tile 追加六扇门追捕 `enc.*`（或独立掷骰，决策 #1） | tile seed 引用 |

## schema 单一权威 + drift 门分工（同 combat/world_tile）

- **CrimeDef**：`data/schemas/crime_def.schema.json` 单一权威 + `test_crime_def.gd` drift 门（`CRIME_KEYS`↔schema `keys`）+ `data/crimes` content linter 接入。
- **CrimeEvent**：`data/schemas/crime_event.schema.json` + `test_crime_event.gd` drift 门（运行时记录，通常无 content 集，或 fixture）。
- **WantedState**：形状由 skeleton/consumer 层 `is_valid` 管（同 W0-c 定案：core 只管完整性，形状归消费层）；`wanted_tier` 枚举权威 = `data/registries/wanted_tier_registry.json`（R5）。**codex cycle#3 Finding 3**：`from_dict` 与 `is_valid` 均对 `crimes` 元素强制 `crime#NNNNNN` 格式（`ClIdFormat`，存档加载第二道门，不只查「是字符串」）；**Finding 1**：新增 `bounty_for_checked`（`bounty_for` 防溢出版，`base+accumulated` 溢出 INT64 → null，供 CrimeLedger 边界 fail-loud，normal 路径逐位一致）。
- **CrimeLedger/LawSim**：纯函数，无 JSON schema/drift 门（同 WorldTick/TravelResolver 分工，验证靠 GUT + `--crimesim` 实跑）。
- **六扇门追捕触发器**：复用 world_tile_lab 的 `world_encounter_trigger.schema.json`（不新建 schema，同一物）。

## 不负责

- 不做锦衣卫 / 审判·公堂·监狱 UI / 降险动作（销赃·易容·投案·躲藏）/ 跨区 heat 扩散（各归二期或 skeleton/UI）。
- 不做犯罪六维里砍掉的四维（proof_strength/public_awareness/完整 faction_grudge/contraband_value）——砍价版只两维。
- 不 resolve 战斗、不碰渲染/场景树（追捕→战斗竖切归 skeleton，同 WT7b 接法）。
- 不改 core（`crime` 流已由独立 core session 追加完成；本 lab 不再扩流）；不复制 world_tile 的 law_heat 衰减（留 WorldTick）；不 import 其他 lab 内部（`WorldEncounterTrigger` 只经已登记 contract 类型交互）。

## 关键设计决策（立项拍板 / 标注留待）

### 决策 #1：RngService 命名流——已定案并落地为 `crime`

- **背景**：犯罪 lab 的随机点 = 追捕掷骰（本次出行/本天是否撞六扇门）、搜身/抄赃掉落、赏金猎人生成。命名流白名单 `world|tile|encounter|battle|loot|agent_variation|crime` 是 **core `RngService.STREAM_NAMES` 冻结 append-only** 的；`crime` 已于 2026-07-25 追加在末尾。
- **权衡（关键在 per-system 隔离，ADR-0002 #5 / FEASIBILITY §四.5「每接入新系统改 RNG 消耗顺序 = 隐性税」）**：
  - **新增 `crime` 流**：种子派生是 **per-stream-name 隔离**（FNV-1a 只折叠该流自己的名字），故在白名单**末尾追加** `crime` **不扰动任何既有流**（world/encounter/loot 的既有 golden 全部存活）。crime 自己独立游标、独立序列。→ **架构最干净**。
  - **复用现有流**（如 encounter/world/loot）：crime 的掷骰会**插进**该流既有消费者（combat 的 encounter 掷骰 / TravelResolver 的 world 掷骰 / combat 的 loot 掷骰）之间 → **游标偏移 → 击穿它们的确定性与 golden**。这正是「隐性税」。
  - 结论：**per-system 隔离 argues for 新增 `crime` 流**（反直觉但正确——新增反而不破坏，复用才破坏）。
- **已定案（2026-07-25 用户授权）**：`crime` 流已 append 到 core `RngService.STREAM_NAMES` 末尾。实证 per-system 隔离成立——既有 6 流 golden 逐位不变（test_golden_derive_seed 已含 crime 的 golden 值 `-8732691735353333693`）。**CL4b 追捕掷骰解阻**，走 `crime` 流。
- **落地缓冲**：把 CL1–CL3（CrimeDef/CrimeEvent/WantedState/CrimeLedger 结算）设计成**零 RNG 消费**（全确定性算术）——第一个 RNG 消费点（LawSim 追捕掷骰）在 CL4b/CL5，**gate 在 `crime` 流定案之后**。搜身掉落若复用 `loot` 流语义上可辩（确是 loot），但同批次与 combat loot 交错仍偏移——同样建议走 `crime` 流。

### 决策 #2：状态落点——见上「GameState 落点」（**已拍板**：顶层 `wanted` 子树 + 复用 per-tile `law_heat` + `heat_by_faction` map）。

### 决策 #3：与 world_tile / skeleton 的边界（**已拍板**）

- 犯罪 lab 产 **core 数据类型 + 纯函数演化**（`CrimeLedger.commit` / `LawSim.day_tick`，只产 WorldDelta，同 WorldTick）。**不碰场景树/UI**（skeleton 的活）、**不 resolve 战斗**（combat_lab 的活——本 lab 只产 `enc.*` seam）。
- 犯罪 lab 是 world_tile_lab SPEC 明确递延的 **LawSim 层**（§10 多 sim tick 顺序）：WorldTick 保留 law_heat **基线衰减**，犯罪 lab 只**抬升** law_heat + 演化 `wanted.*`——清晰分工不重复。
- 读 world 状态**经 GameState dict**（law_heat 是裸 int，同 WorldTick 操作 state 树）→ **尽量不 import world_tile_lab 类**；唯一 contract 类型交互 = 复用 `WorldEncounterTrigger`（追捕触发器同 schema），届时 `check_lab_boundary` WHITELIST 加 `crime_law_lab → world_tile_lab`（判据同 WT7a 放行 skeleton→world 的先例）。
- skeleton 后续消费（同 WT7 接法）：通缉面板 + 出行触发追捕；`check_lab_boundary` WHITELIST 加 `skeleton_lab → crime_law_lab`（届时）。
## Current-scene realtime target alert (ADR-0045)

The rich A-He teahouse source adds an explicit `targeted_action_alert_v1` consumer. The targeted actual resident identifies the aggressor when the kernel accepts the first offensive player-to-resident action start, including a later miss. The named victim is the witness; no physical LOS, third-party observation or guard arrival is inferred. Main independently verifies the command replay, derives one `crime.assault` event and calls the unchanged public CrimeLedger. Its crime deltas and saved battle checkpoint form one CAS-published reducer candidate. Speech, draft, guard, support and refused attacks authorize no crime. Historical automatic BattleReport witness adapters retain their existing meanings.
