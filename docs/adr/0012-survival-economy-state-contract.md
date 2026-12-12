# ADR-0012：survival / economy 契约先行 spike（coin·satiety·morale 顶层状态 + SurvivalTick + commodity 桥 + survival RNG 流 + survival→combat 投影 + 无常终局）

状态：**accepted** · 2026-08-10 · economy/survival 本轮 unfreeze（owner 权威覆盖 `ROADMAP.md:66` 的 economy 冻结口径；**仅** economy/survival 解冻，faction 及其余冻结项不变）

实施记账（2026-08-11）：首个 `M2 SatietyTick + M5-satiety` runtime spike 已施工；当前边界与未完成项以 skeleton/loot CONTRACT、STATUS 为准。本 ADR 的“只锁契约、不施工”描述保留为写作当日的范围，不代表当前仓库仍未施工。
背景设计来自 reviewed source snapshot `2251feac1934651af219ea5d7846538dfc71e03d` 中的
`docs/design/{SURVIVAL_EXISTENTIAL_DESIGN,REUSABLE_COMPONENTS_CHERRY_PICK,SLICE_DECISION_ECONOMICS}.md`；
这些 source-only 研究卡没有作为本 ADR 的运行时依赖移植到 clean main。本文件与各 lab `CONTRACT.md` 才是本树权威。
勘查证据：8 seam 只读核验（A 状态子树 · B survival RNG 流 · C consume_effects · D commodity 桥 · E run-terminal/StateHash · F ID 登记 · G survival→combat stat_mod · H 情绪/状态修正层），~50 处 `file:line` 逐一开文件核对；多处工作假设被**证伪**并已修正（见 §7）。

---

## 0. 本 ADR 的定位

**契约先行 spike，不施工任何模块。** 它只锁 M1–M12 都要踩的公共接口——新状态形状 / 跨层契约 / 命名流 / determinism 档位 / core 边界协调——锁完之后各模块按 §8（设计 doc）依赖图**并行、各挂一条薄边即集成**（复用 `game_state.gd:1638-1655` 两 sibling 同批 `Reducer.apply` + 原子回滚范式）。呼应 owner 拆解原则「松耦合 · 可复用 · 小粒度 · 必要抽象」：一模块 = 一 commit/PR。

「不替 owner 拍板」的四条已被 owner 决策关闭（§1）；本 ADR 把这四条 + 两条细化翻译成代码契约，不重开设计辩论。

---

## 1. owner 决策（本 ADR 的前提，2026-08-10 拍板）

| # | 决策 | 契约后果 |
|---|---|---|
| **死亡/无常层级** | **仅 run 层终局**（客死/收山） | M8 = run 级终局转移，不造墓碑、不改 N、不动 battle golden；world-population 真死亡后置独立 ADR |
| **钱是否致命** | **断粮致命**（broke→买不起食→satiety 触底→run 终止） | 无 meals_free 兜底；coin 稀缺经 satiety 间接致命，不设社会安全网 |
| **economy 粒度** | **宏观价差**（macro price-arbitrage） | 只做 M1 Wallet + M4 Market（`base_value × market_access` 滑点，生产=宏观池）；微观店铺/雇佣/生产链后置 |
| **存在主义强度** | **背景摩擦**（background friction） | 操劳/温饱抬高一切代价，但 loot/build/battle 仍是脊柱；survival 调制既有决定，非主轴 |

**两条 owner 细化（2026-08-10，同批）**：
- **「survival friction 影响 stats → 影响 battle」**：survival 摩擦经**战前 stat_mod** 落进战斗（§2 决策 6）。这给「背景摩擦」补上战斗齿轮——survival 不喧宾夺主，但调制脊柱而非平行于它。
- **「情绪（angry/happy）、饥饿、疾病施 buff/debuff」**：泛化成 **M12 情绪/状态修正层**（§2 决策 7）——CDDA「修正量列表」原理（借形状、原生整数实现）。

---

## 2. 决策（本 ADR 锁定的契约）

> 全部受五条硬约束：状态经 Reducer delta / RNG 走命名流（整数·万分比）/ core-sim Node-free / 新 ID 登记 / 跨 lab 走 CONTRACT。

**1. `coin` / `satiety` / `morale` = 三个顶层 int 标量（D0），clamp ≥ 0。**
GameState 是**扁平 canonical Dictionary，无 to_dict/from_dict**（dict 本身即存档，被 `StateHash.of` 整体哈希）——故三者是顶层 int 标量（同 `current_day`/`battles_fought` 类），**非嵌套子树**。落点全在 `game_state.gd`：`STATE_KEYS`(223-230) + `INT_KEYS`(232) 各加三键 → unknown-key/presence/TYPE_INT 校验自动覆盖；`is_valid` 非负 guard(1425) 手写加 `or int(d["coin"])<0 or ...`；`new_game` 字面(466-500) 加 `"coin":0, "satiety":<init>, "morale":<init>`（`state_defaults()=new_game()` 故迁移默认同源）。**档位 = D0**（进 digest，同 seed 双跑逐字节一致）。
🔴 **必为顶层子树、绝不入 `player.stats`**（V2）：一旦落 player.stats，`BattleAssembler._unit_state` 会把它带进战斗单位态、扰动 battle golden（Surface B）；顶层放置是 battle-hash 隔离的**前提**。

**2. `SurvivalTick.day_tick` = 第三 sibling，插 `game_state.gd:1655`（`working = law_next`）之后。**
签名与两既有 sibling 逐字一致：`static func day_tick(state: Dictionary, rng: RngService) -> Variant`，返 `Array<WorldDelta>` 或 `null`，**零 RNG**（不实例化任何流、不扰 world/tile 游标），读 `working`（post-WorldTick+post-LawSim）。两 null 路径都走既有 `_move_bail(state, rng, cursor_snapshot, ...)` 原子回滚。
🔴 **Reducer 无 clamp**（`reducer.gd:84` 裸 `cur_i + int(value)`）——satiety 递减若把值打到负会 fail `is_valid:1425` → `Reducer.apply` 返 null → `_move_bail` **回滚整个 move**。故 SurvivalTick **必发 floored delta**（`value = -min(cur, decay)`，或 `op:set` 到预夹取结果），同 `COLLAPSE_HP_MAX_FLOOR` 纪律。`op:add` 还要求键**已存在为 TYPE_INT**（故决策 1 的 new_game 播种是前置）。

**3. 新 `survival` RngService 命名流 = append 到 `STREAM_NAMES` 末尾（`rng_service.gd:17-19`）。**
每流种子 = `FNV-1a64(world_seed, stream_name)`（`_derive_seed` 80-88），**按名 hash、非按序**——故**尾部追加读不变**（既有流种子/游标/digest 全不动）：既有 `crime` 尾追先例 + golden `test_rng_service.gd:320-331`（钉死前 6 流种子、追加 crime 后仍绿）**已实证**。同步 `core_lab/CONTRACT.md:7` + `CLAUDE.md #2` + `test_rng_service.gd` golden（survival seed 值须跑 Godot 算，勿手写）。`check_rng.py` 的 WHITELIST 是**文件路径豁免**、非流白名单——**无需改**。**唯 disease-onset 等真随机走此流**；decay / 情绪事件转移是确定性 reducer delta，不消费流。

**4. commodity↔item 桥 = Option B：独立 `commodities` 顶层开放词表子树 `{commodity: int}`。**（owner 已采纳，§8）
现状：`resource_pools`（world 侧，开放未 lint 词表，12 个裸 snake_case 名，`world_tile_state.gd:63`）**只写不读**（唯 WorldTick regen 加，零 drain 零消费者）；`inventory.owned`（loot 侧）只认 `item.*` 三段 ID。二者从不相遇。Option B 加一个与 `inventory` 平级的开放词表子树（macro 经济下 drain 出的是**原料**，回镇卖成 coin，非直接可用 item），**零 content-linter 足迹**；否决 Option A（映射进 `item.*`）——它把每个 commodity 拖进闭集，每个要 item def + loot 表覆盖（schema `required_referrers:[{category:loot}]` = R8）。
drain endpoint **必在 `skeleton_lab`**（唯一可跨 lab 接线），照 `scavenge()`(`game_state.gd:1943`) 范式：读现值→原子批 `[drain delta + deposit delta]`→snapshot/bail。🔴 drain **自夹取 floor**（`max(0,cur-N)+op:set`，或 `cur>=amount` guard——Reducer 无 floor），且**必带 gate**（日动作/冷却/hp/天数代价）——无 gate = 无上限白产回路，正是 `game_state.gd` D-13/V-1b 反复警告的 bug 类。Option B 需 STATE_KEYS/new_game/is_valid/迁移（同 v2→v3 加 inventory/scavenged）。

**5. consume_effects M5 扩 satiety/morale 维（`item_def.gd`）。**
四处联动（`item_def.gd:68` 注释自列的 checklist）：`CONSUME_EFFECT_KEYS`(:69) + schema(`item_def.schema.json:20`) + drift 门(`test_item_def.gd:526-529`) + **消费方**（skeleton 侧新 `satiety_deltas`/`morale_deltas` 生产者，照 `heal_deltas` `game_state.gd:1069-1079`；`main.gd:1861` `consume_deltas` 追加 fuse）。
🔴 现值域是**单一标量 `[1,40]` 共享所有键**（`_normalize_consume_effects:348`）——satiety/morale 若要各自值域 = **结构性改动**（per-key range 表 + schema reshape + 门 reshape），非一行数组追加。**reject-not-clamp** 纪律不改（超界报错返 null，非夹取——防「一嗑回满」把磨时间=最优解造回来）。消费方对**未知键静默 no-op**（`game_state.gd:1066-1068`）→ M5 必**同批加消费方**否则新维静默死。`_is_at_full_hp` 全血 guard(`main.gd:1851`) 是 hp-specific——satiety-only/morale-only 物品在满血时会被误拒，须泛化成「无任一维度可推进才拒绝」。零-import consume 通道（loot 产 owned−1、skeleton 自补 effect delta，同批原子 apply）**直接可复用**。

**6. survival→combat stat_mod 投影契约（背景摩擦的战斗齿轮）。**
survival augment 在 `SkeletonWorldEncounter.assemble`（`world_encounter.gd:256-281`，stats override 后、`EncounterSetup.from_dict` 前，**chain 在 `LtBuildAssembler.augment` 之后**）把 raw `{status_id, stacks, duration, source}` dict **append 进 `character.statuses`**，**零 import**（字面构造，**绝不 import** StatusDef/StatusEffect，P5 纪律，loot L9b 先例 `build_assembler.gd:29-32,120-138`）。落 `UNIT_STATE_KEYS` 的 statuses/status_durations/status_stacks → **D0**（整数、无 setup RNG、进 `final_state_hash`）。三条硬约束：
- 🔴 `StatusDef.stat_mods` **闭集 `{attack,defense,speed,evasion}`**（`status_def.gd:42`，扩充红线）——饥饿→hp 走 `dot`，濒饿停手走 `action_gate=="skip"`，**不走 stat_mods**。
- 🔴 **重复 `status_id` = fail-loud 中止战斗**（`battle_assembler.gd:197-199`）——loot 与 survival 同授一个 id 须先 **merge**（照 loot `_merge_status`：stacks 加、duration 长者胜）。
- 🔴 **`GameState.player` 无 statuses 数组**（只 `{stats, loadout_id}`）——statuses 来自 encounter 模板的 player unit character；augment 作用于 assemble 的 **character** 而非裸 player，否则 shape gate fail-loud 返 null。
- StatusDef 内容（`status.survival.hungry/.sick/...`）**归 combat_lab 拥有**（combat 拥有 StatusDef，authored `combat_lab/data/statuses/*.json`）——**CONTENT（combat_lab）vs WIRING（survival augment + skeleton 挂点）须分序**；这是本层唯一触 combat_lab 的内容依赖，排在首个 M2/M5 atom 之后独立交付（§8）。

**7. M12 情绪/状态修正层 = 新 survival 侧修正子树（非扩 combat StatusDef）。**
combat StatusDef 只支持**定值加性 + 定长倒计时**，无「幅值随时间趋 cap」；全系统唯一 cap/decay/threshold accumulator 是 `control_toughness`（`status_def.gd:116-127`），但它是**每回合**（battle-scale）硬控抵抗门、无跨日持久、无 coin 钩。故情绪/状态层是 **survival 侧新子树**：每 condition = accumulator `{value, cap, decay_per_day, [onset gate]}`（全整数 D0），**借** CDDA/`control_toughness` 的 accumulator 形状（**不 import**）。angry/happy = morale-邻签名 accumulator，hunger = satiety 子树，disease = onset-gated condition。它**拥有**持久 condition 状态、只**投影**一组有界 `status.survival.*` StatusDef 进战斗（经决策 6 通道）。一句话：**「combat status 是 debuff 的渲染器，survival 子树是持久 condition 的所有者。」**
- **有限性护栏**：happy 买来的 buff **非免费**——purchased + decaying + load-capped（照 consume HP=40 reject-not-clamp 上界；morale 只降不自升；环境调制 dampen-only ≤1.0；R9 recovery 物不进 guaranteed 掉表）。守住阶段-D 红线「恢复只能有代价」。
- **分档编码**：pre-battle stacks 强夹 ≥1 → 分档用**不同 `status.*` id** 或 duration，别用 stacks。

**8. M8 run 层无常终局 = 派生谓词，零存储字段。**
satiety floor 持续 → 客死 / morale collapse → 收山，做成**纯派生谓词**（照 `_journey_dead_end` `main.gd:375-381`：只读既有状态、不写任何字段）→ **零额外存储字段 → 零额外 StateHash 变化**（超出 balance 子树本身）。触发在 **day-advance / world-query 层，不接 `advance_after_battle`**（HP=0 由 X6 刻意保持非终局）。出口层把 rally → 「结束本局」（X6 comment 已命名此点 `game_state.gd:148-153`）。**不造墓碑、不改 N**（world-population 真死亡后置独立 ADR）。
🔴 **前提（V2 载重假设）**：所有 satiety/morale **回升动作必须被该死亡谓词 gate 住**，使触底成为真正的**吸收不动点**（照 D-13 力竭死局 `loop_sim_runner.gd:700-719` 靠 StateHash 相等检测终局、无存储 flag）；否则一条漏网回升 delta 会「复活」已死的 run。

**9. determinism 档位分配（§9 C-0.5）。**
D0（进 digest，零漂移）：`coin/satiety/morale` 余额 · 投影 stat_mod · SurvivalTick decay delta · 情绪**事件**转移（angry-on-X/happy-on-Y 是确定性 typed reducer delta，无 RNG）。D1（记账式）：resource 耗竭 · M8 终局 · M11 声誉。D2：进度线/report。D3（纯 hash `f(seed,day)`，不消费流）：天气/氛围 mood flavor（dampen-only）。D4：NPC 台词。**判据：进 digest 的必 D0/D1；disease-onset 是唯一需 `survival` 流的随机。**

---

## 3. 两个 hash surface + 重基线的真实形状（V1 完整性 sweep 校正）

`StateHash` 分**两个不相交的面**，这个隔离是「run-terminal 现做安全」的全部依据（seam E CONFIRMED）：

- **Surface A = `StateHash.of` 全 GameState**（`state_hash.gd:79-94` 排序键递归全值）——驱动 world_sim（`ReplayHarness.run` 逐步 hash）+ loop_sim `final_hash` golden。coin/satiety/morale + 任何 run_status = **仅 Surface A**。
- **Surface B = battle-terminal hash over `UNIT_STATE_KEYS`=24**（`battle_assembler.gd:38-43`）——驱动 combat s0-equivalence golden。**N=24 = 仅 Surface B**。
- 二者**从不相交**（GameState 从不嵌套 UNIT_STATE_KEYS；battle 单位态是 resolve() 内瞬态、从不落 GameState）→ run-terminal 死亡与 battle golden **物理隔离**，投影 stat_mod 落 battle `final_state_hash`（已 D0），不额外动 Surface A。

**重基线的真实形状（V1 校正——原稿「重钉 5 个 hash golden + golden 报告」框架有误）**：

- **无任何 hash golden 需重钉**：全测试套件每一处 64-hex golden 都是对**合成 dict**（`test_state_hash` GOLDEN over {a_str,b_num,c_arr,d_flag}、`test_save_manager` FIXTURE、`test_replay_harness` 合成 replay）或**战斗单位**（combat s0 / `sim_runner.gd:21-31` DETERMINISM_SAMPLE over UNIT_STATE_KEYS）算的——**没有一处 hash `new_game()`**。world_sim 自建 `{current_day, world.tiles}` 独立态（`world_sim_runner.gd:188-193`）→ 加 skeleton 字段**动不了任何 world_sim hash**（`wt6_worldsim.md` 不 churn）；loop_sim 的 final_hash 断言全是**相对 arm-vs-arm**（`test_loop_sim.gd:736-1075` assert_ne/eq 两 fresh run）→ 两臂同移、恒绿。故 **replay/golden determinism 不 churn**（比原稿判断更好）。
- **真正会红的**：① **结构键集 drift 门** `test_game_state.gd:256`（`new_game().keys()==STATE_KEYS`）+ `state_defaults↔STATE_KEYS`(~1008)——编辑 STATE_KEYS/INT_KEYS/new_game/SCHEMA_VERSION 四处 lockstep 即自动满足。② coin/satiety/morale 作**必填 INT_KEYS** → **save_version v4→v5 bump 级联**（照 v3→v4 加 record/hp_max 先例）——版本 drift 门链，见 §4（含原稿漏掉的两处 core）。**均非 hash 重钉。**
- **必须保持绿**（正确地不动）：combat s0-equivalence / DETERMINISM_SAMPLE（UNIT_STATE_KEYS）· `test_replay_harness` 合成 golden——都看不见 skeleton dict。loop_sim 归档 `.md`（d16/d17_loopsim_*）内嵌 new_game 派生 hash 但**已陈旧、无测试断言** → 可选清理、非 living pin。
- M8 若做**派生**（决策 8）→ **零额外字段、零额外 hash**（V2 CONFIRMED）；若改存 `run_status` 才有第二次成本——故派生是零额外路径。

---

## 4. 核心边界协调（本 ADR 显式授权的 core 编辑）

`skeleton_lab/CLAUDE.md` 禁改 `godot/core/`。本层需**两处 core 编辑**，本 ADR 授权、须与 core_lab owner 协调落地：

1. **save_version v4→v5 级联**（coin/satiety/morale 作必填 INT_KEYS 时触发；V1 校正——比原稿多**两处 core**）：core `save_manager.gd:54` `CURRENT_SAVE_VERSION` 4→5 + `godot/data/schemas/save_envelope.schema.json`（current_save_version）+ `core_lab/CONTRACT.md`（CURRENT_SAVE_VERSION=n）；skeleton 侧 `SAVE_STATE_MIGRATION_STEPS` `[1,2,3]→[1,2,3,4]` + v4→v5 migrator（顶层 int 由既有 `fill_missing_keys_migrator` 回填，无需扩 player-子树 fill）+ `test_save_manager` 版本 drift 门（`test_schema_matches_code`/`test_contract_documents_current_save_version`）重算。否则老存档缺键 fail `is_valid` presence 被静默丢弃。
2. `rng_service.gd:17-19` append `"survival"`（尾追读不变已证）+ `core_lab/CONTRACT.md:7` + `CLAUDE.md #2` 同步 + `test_rng_service.gd` golden。

**否决备选（§8 fork 1 已关闭）**：coin/satiety 若做 **optional 字段**（照 `run_seed`，`is_valid` `continue` 跳过 + 消费方默认）可全留 in-lab、**免整条 v4→v5 级联（6+ 文件、含两处 core）**——但会**弱化「硬 clamp≥0 + 必 present」契约**，与 finitude 设计（satiety 必须恒在）冲突。owner 采纳迁移路径：级联一次性、有先例、边界清晰；弱契约的长期漂移风险更贵。

---

## 5. ID 登记计划（deferred；四个 registry 别混）

seam F 证实这是**四个独立 registry**，误归类是主要可预见错误：

1. **状态字段 `coin`/`satiety`/`morale`** = reducer 状态形状（CLAUDE #1）——**非 §3 内容 ID、非 tag**（现有 `hp`/`qi`/`escape_progress` 皆不在 §3 表）。只欠 §1.5 英文 snake_case，check_content 不 gate。
2. **`survival` RNG 流** = `STREAM_NAMES` + CLAUDE #2 + core_lab CONTRACT，gate = `check_rng.py`。**非** `category.namespace.name`。
3. **commodity IDs**（`commodity.grain` 等）——`commodity` 在**省 namespace 白名单** → 两段合法。现 `resource_pools` 键 unlinted（结构校验）。要 first-class：闭集走 R5 registry / 引用走 R2。⚠ **`commodity` overloaded**：`lore.commodity.*`（lore entry kind，author 侧）vs `commodity.*`（runtime category）= 两个 ID 空间，勿撞。
4. **economy tag**：`food` **已登记**（`tag_registry.json:17`）；`grain` **不是** tag（是裸 commodity 键，`grep` 证伪）；`status.survival.*` debuff defs 归 combat 内容登记。

**registry/Lore 边界（硬约束）**：本 port 不新增 ID/tag/commodity registry，也不修改 `docs/ids_and_tags.md`、
`docs/glossary.md` 或任何 Lore 文件；只在 `RngService` 已冻结列表末尾追加 `survival` 命名流，并复用已登记 tag。
本文件沿 reviewed source 的 ADR-0012 编号进入本树；编号间隙不暗示本树存在 ADR-0008/0009/0010/0011，也不重写既有历史编号。

---

## 6. 模块图更新（M1–M12，契约已核）

沿用 `SURVIVAL_EXISTENTIAL_DESIGN.md §8` 依赖图，本 ADR **新增 M12** 并把各模块契约钉到 file:line：

| # | 模块 | 锁定的契约 / 挂点 | 依赖 | 单独上线 |
|---|---|---|---|---|
| **M1** | Wallet | `coin` 顶层 int（决策 1）+ clamp≥0 + 播种 + 迁移 | standalone（共享汇） | N（零单独价值） |
| **M2** | SatietyTick | `satiety` 顶层 int + SurvivalTick 第三 sibling（决策 1/2，floored delta） | standalone | **Y** |
| **M3** | Resource depletion | `resource_pools` drain endpoint（决策 4，skeleton 侧、自 floor、须 gate） | →M3b | Y |
| **M3b** | commodity↔item 桥 | Option B `commodities` 子树（决策 4） | standalone（infra） | N |
| **M4** | Market spread | `price=f(base_value,market_access)` 整数 + 买卖 endpoint（单 transfer 带 reason） | →M1（卖 commodity→M3b） | Y（配 M1） |
| **M5** | Consumable 多维 | consume_effects satiety/morale（决策 5，per-key range + 消费方同批） | →{M2/M7} | 部分 |
| **M6** | Crime 经济半边 | 销赃/领赏 endpoint，`wanted.bounty`→coin | →M1 | Y（配 M1） |
| **M7** | Entertainment/morale | `morale` 顶层 int + 娱乐 endpoint（决策 1，护栏见决策 7） | →M1 | Y |
| **M8** | Run 层无常终局 | 派生谓词客死/收山（决策 8，零存储字段） | →{M2/M7} | **Y** |
| **M9** | dampen-only 调制 | 天气/季节乘子 ≤1.0，纯 hash 不消费流（D3） | →{M4/M7} | N |
| **M10** | poi + advertised-relief | poi 内容 + advertise→intent→reducer（**LLM intent 须先建三层防线**） | →{M4,M7} | 部分 |
| **M11** | provenance 记忆/声誉 | transfer reason + event_log 锚（仿真侧永不读） | →{M4,M6} | N |
| **M12** | **情绪/状态修正层** | **新 survival 修正子树（决策 7）→ 经决策 6 通道投影 `status.survival.*`** | →{M2/M5/M7} + combat StatusDef 内容 | 部分 |

**横切 gate（非模块）——三层生存防线**：M1–M6 确定性 endpoint 不需要它；M10/living-NPC/LLM intent 进场即**强制**（设计 §5）。
**最小可上线原子（§8 B-3）**：`M2 SatietyTick + M5-satiety + 现有 loot 掉食`（**coin-free**）——唯一能单独把净方向决定性压正 + 顺带封 HP=0 吸收态；可验证判据 = 给 `loop_sim` 加「无免费 net-positive 回路」不变量。

---

## 7. 勘查修正（工作假设被证伪，记录在案）

- **consume_effects 是 reject-not-clamp 非 clamp**（`item_def.gd:348-350`）——刻意；勿「修」成 clamp。
- **`grain` 不是 tag**（`tag_registry.json` grep 无）——是裸 commodity 键，unlinted。
- **`check_rng.py` WHITELIST 不管流白名单**（是文件路径豁免）——加 survival 流无需改它。
- **值域 `[1,40]` 单标量共享所有 consume 键**——加异值域维是结构改，非一行追加。
- **GameState.player 无 statuses 数组**——投影须作用于 encounter character。
- **`commodity` overloaded**（lore vs runtime 两 ID 空间）。

---

## 8. owner 收口（2026-08-10）

1. **fork 1 — 采纳迁移硬字段**：coin/satiety/morale/commodities 随 v4→v5 一次性加性迁移；不走 optional in-lab。
2. **fork 2 — 采纳 Option B**：commodity 用独立开放词表子树，不映射成 `item.*`。
3. **combat StatusDef 内容分序**：首个 `M2+M5-satiety` atom 不触 combat-owned `status.survival.*`；CONTENT 与 survival WIRING 各自独立提交，待 combat 内容窗口再接。
4. **数值先 provisional、后 sweep**：初值/每日衰减/回升值先只满足结构不变量；promotion 前跑 C8-类 sweep，且**调平衡前先做空扰动对照**（§D2）。
5. **world-population 真死亡后置**：墓碑 S1 + N 记账 S2 单列 ADR；本 ADR 只做 run-terminal。

---

## 9. 不变量兼容账

- **保持绿**：双跑逐字节（SurvivalTick 零 RNG、drain 自 floor、投影零 setup RNG）· 跨 lab 零 import（投影字面 dict、drain 在 skeleton、consume 零 import 复用）· `check_rng`（无全局骰，survival 走命名流）· `check_lab_boundary`（**不新增 lab 或 WHITELIST**；Node-free `SkeletonSurvivalTick` 与窄市场组件均由 skeleton composition root 拥有，跨 lab 仍只消费既有 contract 类型）· battle s0-equivalence（Surface B 不受 balance 子树影响）。
- **有意变红一次**：结构键集 drift 门（`test_game_state:256`）+ save_version v4→v5 版本 drift 门（§3/§4，balance 子树引起），与子树 commit **同批**原子落——**非 hash golden 重钉**（V1 校正：无 hash golden 会 churn）。

---

## 协调

- **一 code session 一模块**（owner 单 code lane）；本 ADR 只锁契约、不施工。
- **core 编辑**（save_manager 版本 bump + rng_service 流追加）与 **core_lab 协调**（§4）。
- **ids §2/§3 + glossary** 待 **lore session** 提交后叠加（§5）；code 侧 registry 先落。
- **先落最小原子** `M2 + M5-satiety`，验双跑 StateHash 抽检绿（runtime spike）后再铺 M1/M4/M3——照设计 §365「借模式非搬代码 / 未跑 sim 验证 → 先 isolated runtime spike」。

**诚实声明**：契约先行综合，8 seam 经只读对抗核验（CONFIRMED/REFUTED 逐条带 file:line），但 delta 管线在货币/温饱尺度的**运行时行为未跑 sim 验证**——促成任一模块前须先跑 SurvivalTick sibling + 投影 + 双跑 StateHash 抽检的 runtime spike。§3 重基线清单待完整性 sweep 收口（§10）。存在主义表达强度、economy 粒度、平衡数值均按 owner 决策/后续 sweep 定，本 ADR 不替其拍板。

---

## 10. 收口（V1/V2/V3 已回，2026-08-10）

- [x] **V1 完整性 sweep → §3 已校正**：原「重钉 5 hash golden」框架有误——**无 hash golden 需重钉**（全为合成/battle-unit；world_sim 独立、loop_sim 相对断言）；真正会红 = 结构键集 drift 门 + save_version v4→v5 级联（§4 已补两处 core）。
- [x] **V2 对抗 → CONFIRMED**：M8 派生谓词零额外存储字段、零额外 hash、battle golden 隔离——**受两条设计义务约束**（已并入决策 1「必顶层非 player.stats」+ 决策 8「回升动作须被死亡谓词 gate 成吸收不动点」）。
- [x] **V3 对抗 → CONFIRMED**：Option B `commodities` 子树零 linter 足迹（check_content 不扫 GameState、`resolve_path` 不遍历 dict 键）；Option A 强制 R8 loot 覆盖；无 gate 的 drain = 无上限白产回路（决策 4 已钉 gate 义务）。
- [x] owner 对 §8 五条残余的拍板已收口（见 §8 五条）；不再把它列作 gate。

---

## 11. M6 语义订正（2026-08-12）

§6 模块表把 M6 压缩成「销赃/领赏 endpoint，`wanted.bounty`→coin」。该句保留为历史 shorthand，但由本节 **supersede**，不得再按字面施工：

1. **M6a = illegal-item liquidation**：只处理 ItemDef 已有 `illegal` 类别，不声称单件物品被盗；venue 必须有既有 `black_market` world tag 且 `market_access>0`，后者只参与 M4 canonical bid 定价；走匿名 GameState 外宏观池，每次一件。
2. **犯罪代价同批**：成功 M6a 必须同时提交现有 `crime.contraband` 的 wanted/heat/tier/bounty/ledger/last-crime-day deltas，并在玩家执行前披露会增加通缉/热度；item/coin 与 crime legs 只允许一次 `Reducer.apply`，任一失败全拒绝，零 RNG。
3. **自赏兑币否决**：顶层 `wanted.bounty` 是当前玩家的派生通缉负担，不是应收资产；禁止加到该玩家 `coin`。
4. **第三方领赏冻结**：在 target/issuer/proof/amount/beneficiary 与 durable one-time claim identity 出现前，不从战胜记录、角色 ID、reason 或 transient receipt 推导奖励。

完整 owner profile 的 provenance 固定在决策提交 `40c017c8d43cec660dea4c84df0a8c27cdba675c` 与 source snapshot
`2251feac1934651af219ea5d7846538dfc71e03d`；它没有作为第二份本地权威复制。本树 M6a 的规范入口是
`godot/labs/skeleton_lab/CONTRACT.md`，验证入口是 `reports/se2/survival_mainline_port_validation.md`。
