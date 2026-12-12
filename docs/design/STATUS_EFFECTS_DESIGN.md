# 状态特效机制设计（StatusDef + 运行时语义）

> 2026-07-11 · combat_lab 子系统设计。上游权威：docs/design/COMBAT_DESIGN.md（§1 群殴压迫 / §2 出手规则·状态承接）。
> 触发：C8.2 胜率梯度探针裁决 —— 用户 vision「群殴/多打少取胜靠 skill/心法的**控制特效词条**（眩晕/致残/减速/中毒），
> 不是硬拼 DPS，也不只是逃脱」。本文把「状态特效当前是 inert 标签」这一机制缺口拆成可执行设计。
> **§8 决策已于 2026-07-11 全七项拍板**（本文已按拍板回改）；ST1–ST4 已排期 docs/BACKLOG.md。
> **ST1 已实现**（2026-07-11）：`StatusDef` 类型 + schema + loader + 6 seed catalog（纯数据，无运行时），CONTRACT 已落 StatusDef 段。
> **ST2 已实现**（2026-07-11）：运行时 A —— 状态实例化 + tick/duration/expiry + `_eff_stat` 读 stat_mods（含 StateHash 复冻）。**编码修正**：§3 的「statuses:[str]→[{id,stacks,duration}]」是**逻辑速记**；物理编码经 core Reducer 只能落**标量叶**（`WorldDelta.value` 只收 int/string/bool、Reducer 无 dict 键删除 op），故实为「成员 id 数组 `statuses` + 平行标量子 dict `status_durations`/`status_stacks`」（同 cooldowns/threat_from；即本文多处「含点 id 段经 WorldDelta 包裹」）。详见 combat_lab/CONTRACT.md「ST2 状态实例的运行时编码」。
> **ST3 已实现**（2026-07-11）：运行时 B —— 眩晕门（`_take_turn` 决策前查 `action_gate==skip` → 跳行动 + emit `stunned`）+ dot 结算（`_tick_statuses` 内定值扣血、`linear` ×stacks、**不减防御=绕高防**、成员在移除前结算故到期回合仍 dot、`_turn_start` 后加 `_check_terminal` 判 dot 致死）+ immobilize 一步收编（删 `immobilize_status_registry.json`，`BattleAssembler._derive_immobilize` 从 `StatusDef.immobilize` 派生注入，`decide` API 不变）。**§4/§8.4「dot 定值免 RNG」的 internal 语义定案**：dot 不减防御（`INTERNAL_DEFENSE_DIV` 不入 dot 路径——定值即天生绕高防），`damage_type` 仅记事件供未来差异化。**眩晕时长纪律**：tick 于回合起始先行，stun 须 duration≥2 才拦得住本回合（duration 1 回合起始即到期），连控定标归 ST4b。
> **ST4a 已实现**（2026-07-11）：拆分玩家/敌 loadout（§8.6 无条件）+ ST2/ST3 后首次矩阵复测。**§8.6 的「复测 chen_yu 是否仍 ≥3」结论 = 仍 ≥3**——chill 现真减速，但 seed 无 stun/dot 内容故 #4 基线（每回合 3.00×）未被侵蚀，**无需新建控制轻 loadout**。敌方全部改挂新教众 loadout `npc.qinghe.bailian_thug`（`skill.blade.pudao_kan` power 90 单体 + 普攻兜底，无被动/AoE/特效），玩家保留 chen_yu。重验矩阵（`reports/st4a_split_matrix.md`）：#1 通过·#4 通过（3.18×，敌逐击弱化→margin 更宽）·#6 通过（1.30×）·naive 1v3/1v6 仍 0%（控制特效待 ST4b 驱动）。
> **ST4b 已实现**（2026-07-11）：控制内容 + vision 验证 = **T1.5 的真正解锁**。① 新招 `skill.fist.leiyin_quan`（雷音拳，AoE `adjacent_all` 群体眩晕：`apply_status status.stun duration 2 chance 9500`、CD 2、accuracy_mod +2000）+ 控制 build loadout `npc.qinghe.chen_yu.control`（`grade: control`，`.control` variant 段避 R1 撞键）+ 控制遭遇 `encounter.qinghe.skirmish_control_1v3`（standoff 1v3，与 skirmish_1v3 同拓扑同敌仅换玩家 build）。② **矩阵 control grade 轴**：`LoadoutDef` 加 `grade` 字段（normal/master/control），`SimAnalysis.classify_cell` 从玩家 loadout 的 grade 派生格坐标，`on_matrix` 收紧为 grade∈{normal,master} → control build 落 off-matrix，**不污染 #4/#6 normal 基线**（设计 §5 分格定案落地）。③ **vision 验证（`reports/st4b_control_matrix.md`）**：控制 build 1v3 胜率 **76.33%**（vs 朴素 chen_yu 同盘 **0%**），每回合受击 **0.46 vs 2.10**——赢靠眩晕锁敌少挨打、非硬拼 DPS（用户 vision 确证）；#1/#4/#6 逐位不变（控制 cell off-matrix）。④ `skill.effects[].status → status` 挂 R2 linter（status 内容成型故可解析）。GUT 669。**T1.5（ST1–ST4）机制 + 内容 + 验证收口。**
> **断言 #5 已落地**（2026-07-12，非 ST 棒——内容/度量 session）：ST1 seed 的 `status.net`（immobilize）+ ST3 收编 + C6 撤离门，现由 breakout 内容真正驱动 = §0「解锁断言 #5」兑现。新招 `skill.net.pao_wang`（捕网手施 net 禁玩家轻功）+ 玩家 breakout 两变体（`priority_controller` 集火 vs `lowest_hp` 默认）+ encircle 突围两遭遇 + `SimAnalysis._cross_assert_5` → 集火 39% vs 默认 7.33% = **+31.67pp ≥ 20pp** 通过。**net 只落 breakout（撤离门被封）非 defeat（惰性）**——与 §5 的 cripple 对偶。留档 `reports/bestiary_v1_net_assert5.md`。
> **T-1 补记**（2026-07-30，非 ST 棒——内容/口径 session，`data/**` 一个数没改）：新增 **§8.5**（`stat_mods.speed`
> 是一个**开关**不是旋钮 —— speed 在 `battle_sim.gd` 只有 `_act_order` 一个消费者，故一条速度修正的全部语义
> 就是「有没有跨过对侧最快者那条线」；实测三种毫不相干的改法产出同一个 400 场终局 hp 指纹）
> 与 **§10**（**跨侧出手权翻转登记表** —— 全仓 5 条，`test_encounter_setup.INITIATIVE_FLIP_LEDGER` 逐位钉，
> **登记既成事实、不追认设计**）。起因 = 第七轮外部评审 §③ 判「精确先手对齐未被证明是设计」。
> 留档 `reports/t1_the_switch_that_three_commits_built.md`。
> **⚠️ 同时订正 V-1 的「可达并列 6 处」为 5 处**（第 6 处按构造不可达，§10.2）。
> **门派 debuff 套装扩容**（2026-07-14，P0-A · 非 ST 棒——L2 内容 session）：ST1 的 6 seed 之外补 2 debuff status = `status.frostbite` 冻伤（**减速+dot 复合**：`stat_mods speed−2` + `dot 5 internal`，验证 StatusDef 的 stat_mods 与 dot 可共存）+ `status.burn` 灼烧（**新 dot** 8 physical，AoE 烈火拳施加）+ 4 debuff 招（血刀/腐骨掌/寒霜掌/烈火拳）——ST2/ST3 的 dot·stat_mods·tick 运行时**零改动**（纯内容喂断言 #7）。另 `status.poyao`（玻璃大炮自 buff attack+/defense−，`mindlaw.poyao_jue` on_battle_start 施加）验证 §1 表「玻璃大炮=纯内容零机制」（走 battle_sim 已有开局被动 fire）。留档 `reports/p0_config_matrix.md`。

---

## 0. 一句话

状态特效从**「只追加 id 串的惰性标签」**升格为**「数据驱动的运行时语义」**——眩晕跳回合 / 致残减属性 / 中毒 dot /
持续 tick 到期 / 叠层，让「**控制流 build 打赢群殴**」成立（用户 vision 的落点），同时解锁 T2/T3 的状态承接与断言 #2/#3/#5/#8。

## 1. 为什么（vision + C8.2 定位）

- **用户 vision**：面对多敌取胜靠 skill/心法的**特效词条**（眩晕 stun / 致残 cripple / 减速 slow / 中毒 dot），
  不是硬拼 DPS，也不是只能逃。
- **C8.2 已证**：纯 offense 旋钮（压制↓）不动 1v3 胜率、纯生存旋钮又破 #4/#1——**攻坚点是机制不是数值**。
  探针里玩家 ~4 回合被打死、满火力（横扫 AoE + 破风刀）也清不完 3×75hp=225hp；根因是**控制特效 inert**。
- **控制如何破群殴**：被眩晕的敌**跳回合**→少一次攻击→入场压力降→玩家续命并逐个击破；减速改行动序、致残削输出、
  中毒 dot 绕高防。**crowd control beats numbers** —— 这正是「研究组合/build 分化」（COMBAT_DESIGN §2「毒掌拖回合」控制流）。
- **当前实现的缺口**（`battle_sim.gd`）：`apply_status` 只把 status id **字符串 append 进 `unit.statuses` 数组**
  （`_d("append", ["units", target, "statuses"], sid)`）+ 触发 `on_status_gained` 被动；**没有任何代码读回 statuses 改行为**。
  `status.chill`（寒潭掌 35% 施加）落地后**什么都不做**。唯一例外 = `status.net` 的 immobilize 域门（禁 flee，窄特例）。

## 2. StatusDef（新内容类型）

对标 SkillDef/MindlawDef：**纯数据 RefCounted + fail-loud loader + schema 单一权威 + drift 门**（同 core/C1 风格）。
`data/statuses/*.json` 一文件一份，按目录归型。字段（语义全整数/万分比，硬约束 #3）：

```jsonc
StatusDef: {
  "schema_version": 1,
  "id": "status.chill", "display_name": "寒气",
  "tags": ["cold", "control"],              // 词库；immobilize 域可由 tag 表达（见 §3 收编）
  // ---- 语义字段（数据驱动，运行时读取）----
  "action_gate": "none",                    // none | skip（眩晕：跳过该单位本回合行动）
  "stat_mods": {"speed": -2},               // 属性修正（致残/减速）：定值加性（§8 拍板）——signed int 直接加减，结果夹取非负；bp 乘性弃（小整数属性被取整吃掉）
  "dot": {"amount": 0, "damage_type": "physical"},  // 每回合结算伤害（中毒/流血/内伤）；amount>0 才 tick
  "immobilize": false,                      // 禁轻功/位移（收编现 immobilize registry）
  // ---- 叠层/持续 ----
  "max_stacks": 3,                          // 叠层上限（S4 StatusEffect.stacks 的语义方）
  "stack_rule": "refresh_duration",         // refresh_duration | add_stacks | both（重复施加时行为）
  "stack_scaling": "linear",               // stat_mods/dot 随 stacks 如何放大：none | linear（×stacks）（封顶见 §8）
  // ---- T3 钩子（本 session 占位默认，consume/链留后续）----
  "consume_tag": null
}
```

**与 S4 `StatusEffect` 的关系**：S4 的 `StatusEffect{status_id, stacks, duration, source}` 是**实例**（挂在单位上的一次附着）；
`StatusDef` 是**定义**（`status_id` 到底做什么）。当前运行时只存 id 串 → 本机制要把 `unit.statuses` 升为**实例列表**（§3）。

## 3. 运行时集成（battle_sim 的缺口，逐个填）

| 集成点 | 现状 | 改动 |
|---|---|---|
| **状态实例化** | `unit.statuses = [str]`（`apply_status` append id 串） | 升为 `[{status_id, stacks, duration}]`（S4 形）。装配器 & `apply_status` 建/并实例：按 `stack_rule` 合并叠层、set/refresh duration。**state-shape 变更 → 影响 canonical/StateHash**（键序 + 整数纪律，含点 id 段经 WorldDelta 包裹）——不变量①须复冻。 |
| **回合起始 tick** | `_turn_start`（内力回复 + 冷却递减） | 追加：`duration−−`、`dot` 结算扣血、到期（duration==0 且非永久）移除、emit `status_tick`/`status_expired` 事件。顺序：tick 位于回合起始、与 regen/cooldown 同批；精确顺序由 ST2 定案并写入 CONTRACT。 |
| **眩晕门** | `_do_unit_turn` 无条件决策 | 行动前查活跃 `action_gate==skip` status → 跳过决策/行动，emit `stunned` 事件（仍计入 tick）。 |
| **属性读取** | `_ustat` 直读 `unit[key]` | 读 attack/defense/speed/evasion 时叠加活跃 status 的 `stat_mods`（×stacks 按 scaling，夹取非负）。**自动影响命中/伤害掷骰 + `_act_order` 行动序**（减速真的变慢）。 |
| **RNG 纪律** | — | `dot`/tick/stat_mods = 确定性整数，**不掷骰**（§8 拍板：dot 定值免 RNG）；若未来某 status 确需 chance/variance，须走 **battle 流**（硬约束 #2）。 |
| **immobilize 收编** | combat-local `immobilize_status_registry.json`（status.net） | **一步到位**（§8 拍板）：删除 registry，`StatusDef.immobilize` 为唯一权威；装配器从 StatusDef 派生注入集合，`decide` 注入 API 不变。 |

## 4. 状态目录（seed catalog，随机制落地）

| id | 语义 | 备注 |
|---|---|---|
| `status.chill` 寒气 | `stat_mods{speed:-}` 减速 + 可叠 | 寒潭掌已施加；T3 冰魄链的被消耗端（consume_tag 钩子留后续） |
| `status.stun` 眩晕 | `action_gate: skip`，duration 1，不可叠（refresh） | 跳回合 = 破群殴的核心控制 |
| `status.cripple` 致残 | `stat_mods{attack:-, speed:-}` | 削输出 + 减速 |
| `status.bleed` 流血 / `status.poison` 中毒 | `dot{amount}` 每回合 | 中毒可 internal（绕高防，COMBAT_DESIGN §2 毒掌流） |
| `status.net` 罗网 | `immobilize: true` | 收编现 registry |

（以上 id 待机制建时登记 ids_and_tags `status.*`；本设计只提名。）

## 5. #4 与控制的关系（口径定案的维护）

- **控制赢 1v3 也侵蚀 #4**（每回合受击是**全场均值**）：玩家逐步控住场面→后段敌少→每回合少挨打→均值跌破 3×。
  与 C8.2 发现同源（赢=清/控场=后段压力降）。
- **解法 = 分格**：#4 是 **normal·控制轻基线** 断言（naive build 硬拼 1v3 → per-round 3× 保持）；**赢 1v3 = 控制 build 的成就**
  （master / build-diversity 格）。不同格不冲突，**#4 定案（每回合 ≥3）不必动**。
- **内容后果（机制 session 须处理）**：① 现 `chen_yu` 是**唯一** seed loadout，且**玩家与敌共用**（skirmish_1v3 里 3 教众也挂 chen_yu），
  带 hantan_zhang（chill）。chill 若只减速，可能不足以翻 1v3 胜率 → #4 或仍 ≥3（须**复测**）；若翻了，需**新建控制轻 normal loadout** 做 #4/#6 载体，
  控制 build 另建。② 敌方若也获控制（master 内容），#4/#6 的对照须锚 control-light 双方。
- **build 多样性断言（T2 后）**：控制 build 群架格强、单挑格弱（眩晕单个敌的边际收益低）——正是「无单一 build 通吃」的载体。

## 6. 边界（本机制做 / 不做）

- **做**：StatusDef 类型 + schema + loader + seed catalog；运行时（状态实例化 / tick·duration·expiry / 眩晕门 / stat_mods 读取 / dot / stacks）；
  immobilize 收编；装配器状态实例化；机制单测 + 矩阵复测。
- **不做**（各归后续）：T2 条件槽（`target_has_status` 门是 T2，本机制只让 status **有效果**、不做条件求值）；
  T3 `consume_status` 链 / 双人合击 / 势 momentum；`on_crit` 暴击；受击清脱离；敌方控制 loadout（master 内容 session）；
  连控免疫/递减的正式抗性系统（本 session 只给 max_stacks + refresh 防无限叠，硬抗性留后续，见 §8）。

## 7. 验收（战斗层纪律：无精确 golden，结构断言 + 统计）

- **机制单测（GUT）**：眩晕跳回合、stat_mods 改命中/伤害/行动序、dot 每回合扣血、duration 到期移除、stacks 叠加/refresh/封顶、
  determinism（同 seed 逐位一致 + StateHash 复冻）、fail-loud（坏 StatusDef/负 duration）。
- **StatusDef schema drift 门**（同 SkillDef 等）。
- **矩阵读数验 vision**：控制 build 在 1v3 出现**非 0 胜率**（证明「控制破群殴」成立）；**#4 normal 基线仍 ≥3**（复测/校准基线 loadout）；#1（1v6<10%）不破。

## 8. 决策清单（**已拍板 2026-07-11**，全七项；1/3/5/7 为用户显式选择，2/4/6 为推荐默认无异议采纳）

1. **stat_mods 制式 = 定值加性**（`{"speed": -2}`，signed int 直接加减，结果夹取非负）。理由：属性是小整数（speed≈10），bp 乘性 -4% = 0.4 被取整吃成 0；定值对玩家可读（"减速 2 点"）。bp 纪律保留给比率量（命中/伤害系数）。若后续属性数值膨胀需要乘性，schema_version bump 走迁移。
2. **叠层缩放 = linear ×stacks，封顶靠各 status 的 max_stacks**（不另设全局封顶）。"3 层寒气 = 3 倍减速"可读；防锁死由 max_stacks 自控。
3. **连控 = 最小版**：stun 不可叠 + refresh duration + duration 1；上座率靠眩晕技能自身 cooldown 天然限制（CD≥2 即 ≤50% 控场）。硬抗性（递减/免疫窗）留后续，等矩阵数据说话。
4. **dot = 定值整数，免 RNG**（不掷 variance）。少一个掷骰点 = golden/扫荡等价更稳；毒作为"可靠时钟"利于 build 规划。
5. **immobilize = 一步到位收编**：删 `immobilize_status_registry.json`，`StatusDef.immobilize` 为唯一权威；装配器从 StatusDef 派生集合，`decide` 注入 API 不变（拒绝过渡并存 = 同物两权威）。
6. **#4 normal 基线 = 先复测再定**：ST4 复测 chen_yu（带 chill）1v3 是否仍 ≥3；破线则新建控制轻 loadout。**无论复测结果，拆分玩家/敌 loadout**（共用 chen_yu 是模板混杂根源）。
7. **会话切分 = ST1–ST4 四棒**（§9），已落 BACKLOG；ST2 含 StateHash 复冻（state 形状变更）故单独隔离。

## 8.5 `stat_mods.speed` 是一个**开关**，不是旋钮（T-1，2026-07-30 补记）

§8.1 决策一定的是「stat_mods = 定值加性」，理由全在**可读性**（属性是小整数、bp 乘性 −4% 会被 floor 吃成 0、
「减速 2 点」对玩家可读）。**那条理由对 `attack`/`defense`/`evasion` 成立，对 `speed` 只成立一半** ——
T-1 核过 `battle_sim.gd`：**`speed` 在整个 combat 只有一个消费者 `_act_order`**（`"speed"` 作属性键读只出现在
该函数内、恰 2 处；由 `test_encounter_setup.test_speed_is_a_pure_ordinal_single_consumer` 钉住）。
命中、伤害、闪避、脱离**都不读 speed**。

于是 `speed: -2` 的**全部**语义是：它有没有把某单位从「严格快过对侧最快者」压到「不快于」
（`BattleSim.ACT_ORDER_TIE_RULE = strictly_faster_wins_initiative`，同速不算快 → 敌先）。

- 压过去了 → **出手权整段交出去**（一次完整行动的差）。
- 没压过去 → **它一个字都不做**（不是「效果小」，是**零**）。

**实测（`--sim` 真入口，n=400 × 2 个独立 seed 窗口）**：在 `escort_chain_grab` 上，三种互不相同的改法
——玩家 speed 14→15 / 两个敌人 12→11 / `cripple` 的 speed −2→−1——**产出逐位恒等的 400 场终局 hp 向量**
（同一个指纹），因为它们导致同一个次序；而把 `cripple` 改成 −3（压得更狠、但次序不变）**同样逐位恒等于基线**。
**「−2 / −1 / −3」在这一格里只有两种可区分的取值：跨线 与 不跨线。**

**后果（写下来，别让下一棒再推一遍）**：`speed` 的内容定标不能按「幅度」讨论，只能按「在哪些遭遇里跨线」讨论。
每一条跨线都是一个具名事实，登记在 §10。

## 9. 会话切分建议（拍板后落 BACKLOG）

- **ST1**：`StatusDef` 类型 + schema + loader + seed catalog（纯数据，同 C1；无运行时）。
- **ST2**：运行时 A —— 状态**实例化**（statuses: [str]→[{id,stacks,duration}]，装配器 + apply_status 合并叠层）+ tick/duration/expiry + `_ustat` 读 stat_mods。含 StateHash 复冻。
- **ST3**：运行时 B —— **眩晕门**（skip_turn）+ dot + stacks 缩放 + immobilize 收编。
- **ST4**：矩阵复测 + #4 normal 基线校准（复测/新建控制轻 loadout）+ 控制 build 1v3 非 0 胜率验证 + 留档报告。


## 10. 跨侧出手权翻转登记表（T-1，2026-07-30）

> **来源**：第七轮外部对抗评审（`reports/codex_review_round7.md` §③）的判决——
> 「`cripple`/`chill`/`frostbite` 的精确对齐：**幅度是设计，精确先手对齐未被证明是设计**」，
> 加上 V-1（`reports/v1_the_tie_break_nobody_designed.md` §六-4）量到的那条内容通路。
> T-1 核完两者，判决与留档见 `reports/t1_the_switch_that_three_commits_built.md`。

### 10.1 它是什么，不是什么

**是**：全仓 `data/encounters/` 42 份 fixture 里，**speed 修正真的改变了跨侧出手权**的完整清单。
**不是**：一条「这几份内容必须恰好跨先手」的设计要求。

三条 git 纪年（T-1 逐条核过）说明它为什么只能记为**既成事实**：

| 时间 | 提交 | 写下了什么 | 没写什么 |
|---|---|---|---|
| 2026-07-05 | `25a5477` | `encircle_1v6`/`curve_1v6_*` 的「玩家 15、最快敌 13」= 余量 2 | 当时仓里**一条 status 内容都没有** |
| 2026-07-11 | `a82a9b3` + `8704d98` | `status.cripple` 的 `speed: -2` + §8.1 的理由 | 理由全文**没有一个字提到先手/行动序** |
| 2026-07-12 | `13a83bd` | `skill.grapple.qinna` + 挂进 `npc.qinghe.bailian_controller`（它早就站在那几份 fixture 里） | 该提交在 `data/` 下**没有改动任何一个 speed 数**（实测 `git show 13a83bd -- godot/labs/combat_lab/data/ \| grep '^[-+].*speed'` 为空）；提交信息只说「用 cripple 非 net → 玩家 priority_controller 集火有意义」 |

**两个数是三个提交在三天里各写各的，第三个把它们接上，而三个都没有声明这个接点。**
故：**不追认它是设计**（评审对，T-1 同意）；**也不解除它**（理由见 §10.3）；**登记 + 上门**。

### 10.2 清单（5 条，`test_encounter_setup.INITIATIVE_FLIP_LEDGER` 逐位钉死）

| fixture | 被压者 | status（施加招 · chance · dur） | raw → 有效 | 对侧最快 | 关系 |
|---|---|---|---:|---:|:--:|
| `curve_1v6_burst` | player | `status.cripple`（`skill.grapple.qinna` · 8000 · 3） | 15 → 13 | 13 | `==` |
| `curve_1v6_sustain` | player | 同上 | 15 → 13 | 13 | `==` |
| `encircle_1v6` | player | 同上 | 15 → 13 | 13 | `==` |
| `escort_chain_grab` | player | 同上 | 14 → 12 | 12 | `==` |
| `escort_chain_grab_control` | player | 同上 | 14 → 12 | 12 | `==` |

**`relation` 是记录，不是要求**：实测 `cripple` 改 `−3`（关系变 `<`）后 `escort_chain_grab` 两窗口各 400 场
终局 hp 逐位恒等 —— `==` 不承担语义，真正的判据是 `≤`。

**作用域基底**（评审 §② 的病名「场景基底未声明」，这里明写）：
① 只由 `data/statuses/` 里**仅有的三条含 `speed` 的 StatusDef** 驱动（`chill`/`cripple`/`frostbite`，全 `−2`；
集合与各自**可达层数**由 `SPEED_STATUS_CATALOG` 钉住）；
② 取双方 **raw** speed 作基线（不叠对侧自身状态）；
③ **不含装备** —— 世界屏经 `build_assembler` 的**跨槽 `stat_mods` 累加**能另行改动玩家有效 speed
（评审 §③(a) 点名的通路），那在 `loot_lab`，本表覆盖不到；
④ 只判**可达性上界**，不判 AI 会不会那样打、chance 会不会命中（实测施加率 27.25%–98.00%/场，n=400×2 窗口）。

**⚠️ 只有 `cripple` 在名单上。`chill` 与 `frostbite` 一条都没有**（评审那句「三者的精确对齐」在依赖性上作用域过宽）：
`chill` 只由玩家施于敌方且敌方都比玩家慢；`frostbite` 同理。三者「都是 −2」是真的，但那是因为
**它们是内容库里仅有的三条碰 speed 的 status** —— 不是三个独立的数恰好撞在一起。

**⚠️ V-1 记的「可达并列 6 处」订正为 5 处**：第 6 处（`six_doors_pursuit` 的 chill 18→14）**按构造不可达**——
`status.chill` 的 `stack_rule` 是 `refresh_duration`（**只刷时长、永不加层**），唯一施加方 `hantan_zhang` 写
`stacks: 1` → chill 可达层数恒 1 → netter 有效速度恒 16，到不了 14。实测复核：800 场里 chill 共施加 413 次、
**全部 `stacks=1`**（构造结论，实测只作旁证）。V-1 说的「第 6 格在 120 场未命中」不是采样运气。
**但它不是永远不可达**：变异实测 M7 —— 只要有人把 `hantan_zhang` 的 chill effect 写成 `stacks: 2`，
重算清单立刻从 5 条涨到 8 条，而新冒出来的那条**恰好就是 V-1 相信的那条**（`six_doors_pursuit` 18−4→14 **==** 14）。
**门会在那一刻红。** 这也是 `SPEED_STATUS_CATALOG` 的 `reach` 那一列必须从**真实施加方**量、
而不能假定「每次 1 层」的理由 —— 假定 1 会让作用域门静默放过这次改动。

### 10.3 为什么不解除、也不升格成「必须」

- **不解除**（评审建议的另一半、派棒人的倾向）：实测证明解除后这 5 份 fixture **仍然测得到**它们本来要测的东西
  （§10.4）；但解除的同时，全仓「speed 修正改变出手权」的实例会**归零**，§3 那行「减速真的变慢
  （自动影响 `_act_order`）」与本文 §8.1 定 `−2` 的整段理由会一起变成**零活样本的声明**。
  而收益（消掉一个隐含前提）落在三份读数几乎不动的平衡 fixture 上，代价落在唯一一份**挂在世界地图上、
  玩家真会打到**的内容（`escort_chain_grab`：胜率 −6.50/−6.25pp、期望失血 +6.07/+11.92）。**两者不在同一个地方。**
- **不升格成「必须恰好跨先手」**：`==` 不承担语义（上面已实测），把一个不承担语义的巧合细节写成「必须」，
  正是 X5c 拒绝新增 `V_BY_CONSTRUCTION` 档位时点名的形状（「把一个不会红的东西正式合法化」）。
  且它会把 `PLAYER_SEED_STATS.speed`（在 `skeleton_lab`，不在 combat_lab owns）绑成一条 combat 契约。
- **所以：登记 + 上门。** 门不要求「保留」也不要求「删除」，只要求**增减是有人按下的**。

### 10.4 解除后这 5 份 fixture 还测不测得到（实测，n=400 × 2 个独立 seed 窗口）

口径：`--sim` 真入口 `BattleSim.resolve_with`，起手对应 build、fixture 原样 stats（无装备），
窗口一 seed 1..400 / 窗口二 seed 1001..1400。「解除」= 玩家 +1 / 敌方 −1 / `cripple` −1 三种改法之一
（三者在 `escort_*` 上**逐位恒等**，故合并成一列）。

| fixture | 它要测什么（判据） | 基线 | 解除后 | 还测得到？ |
|---|---|---|---|:--:|
| `escort_chain_grab` | 中等难度（Y-1：期望失血 ∈ [20,80]） | 66.89 / 70.67 | 60.82 / 58.75 | ✅ 仍在带内 |
| `escort_chain_grab_control` | 换 build A/B：控制流把同一场压回近乎无伤 | 3.73 / 3.69（差 63.16 / 66.98） | 0.44 / 1.33（差 60.38 / 57.42） | ✅ |
| `curve_1v6_burst` + `_sustain` | 断言 #8a 资源曲线 1v6：burst − sustain ≥ 5pp | +10.75 / +7.50pp | +11.25 / +7.75pp | ✅（反而更宽） |
| `encircle_1v6` | 断言 #1：1v6 硬刚胜率 < 10% | 0.00%（0/400 ×2） | 0.00%（0/400 ×2） | ✅ 0 命中，rule of three 95% 上界 3/800 = 0.375% |

**结论**：五份**都**还测得到。这正是「不解除」的理由必须另找的原因 —— 见 §10.3。
