# COMBAT_L2 风格化 Reference Builds

> 本文是评审提案，不是已拍板数值表。目标是把“养 build 库、临阵选型”变成可实现、可解释、可自动验收的对抗集，而不是一次性交付六套内容。

## 结论

建议首批维护 **6 个不同胜利逻辑**，而不是 6 个伤害倍率换皮：

| Reference build | 核心胜利逻辑 | 主要优势 | 主要反制 | 解锁阶段 |
|---|---|---|---|---|
| **照隙惊雷** `build.m2.thunder_burst` | 情报正确后以首个有效命中结束单体战 | 已知元素弱点、高甲单体 | 错属性、起手盾、高闪避、群敌 | P0/S0/S1/S2 probe；S5 正式验收 |
| **寒潭封阵** `build.m2.control_lock` | 减少敌方有效行动，而非堆 DPS | 多敌、低韧性 | 单 boss、韧性/免控窗、CD 空窗 | 现有状态运行时 + S4 |
| **北冥截流** `build.m2.beiming_drain` | 用真实 HP/QI 损失建立资源正循环 | 长单挑、无盾且依赖 QI 的敌人 | 护盾、免疫、短战、多敌压制 | S0 + S3 |
| **铁衣挪移** `build.m2.iron_reflect` | 把敌方直接出手次数转成被动价值 | 高频直接攻击 | DOT/间接伤害、低攻击高回复、超大单击 | S0 + S4 |
| **五毒蚀骨** `build.m2.poison_attrition` | 叠有限 DOT，靠时间绕过高防 | 高防、长战、无净化 | 首轮爆发、净化、短时限 | G0 + P0 + W1 |
| **烟渡脱围** `build.m2.smoke_breakout` | 处理捕网手并制造撤离窗口，不求全灭 | 有出口、单一关键 controller | 分散控制源、远程压制、纯歼灭目标 | 现有 breakout + W0/W1 |

这六套分别围绕 **首击、行动经济、资源经济、反应式承伤、延迟伤害、非击杀目标** 展开。它们可以共享少量基础招式，但不应共享同一个主要成功指标。

## 先补“build 身份”，再扩内容

当前 [`LoadoutDef`](../../godot/labs/combat_lab/data/schemas/loadout_def.schema.json) 以 `character_id` 作为身份，同时只有一个 `passive_id` 和最多四个招式槽。现有 `npc.qinghe.chen_yu.control/.legend/.breakout_focus` 实际上是在用不同 character ID 近似 preset；而抗性、乘伤和抗控又计划从 encounter 的 `character.statuses` 注入。继续直接复制 loadout 会产生三个问题：

1. `character_id`、强度档位和流派身份继续纠缠，矩阵容易把“master 更强”误判成“这个 archetype 更好”；
2. 一套 build 的 loadout、起手 status、装备快照和情报选择不能被同一个稳定 ID 指代；
3. “玻璃心法 × 背水心法 × on-crit 心法”无法在只有一个 passive 槽的模型里同时成立，至少一部分必须来自技能、装备或起手 status。

建议 G0 先在 validation manifest 增加分析层 `build_id`，不必立刻修改运行时 schema：

```json
{
  "build_id": "build.m2.thunder_burst",
  "archetype": "burst",
  "power_tier": "m2_equal_budget",
  "character_id": "npc.qinghe.chen_yu",
  "loadout_variant_ids": {
    "defeat": "preset.thunder_burst.kill",
    "escape": "preset.thunder_burst.breakout"
  },
  "start_status_set_id": "prep.thunder_burst",
  "budget_id": "m2_four_slots_one_passive"
}
```

W0/W1 再决定是否把它升格为运行时 `preset_id`。在此之前，`build_id`、`power_tier`、`archetype`、`stance` 必须分列；`grade=control` 不再承担流派身份。

## 六套 build 的设计合同

### 1. 照隙惊雷 · 条件单体爆发

- **核心循环**：先通过情报确认弱点，再以高命中、穿甲、匹配元素和会心完成一次决定性攻击。
- **最小拼图**：玻璃大炮的定值 `attack+ / defense-`、一个元素单体技、一个 crit group、一个 element group、一个限次或高耗代价。
- **Pros**：能兑现“不 cap 最终伤害”和正确准备后的 one-shot；对高甲 boss 的差异非常可见。
- **Cons**：未命中、未暴击、错属性或被起手盾吸收时，多项投资同时落空；抢不到先手容易暴毙。
- **优势格**：已知雷弱、高甲、低闪避、无小怪的单体 boss。
- **反制格**：同 boss 改为抗雷；另用 1v6 stress 证明它没有行动经济。
- **专属指标**：首次成功命中击杀率、敌首次行动前击杀率、错属性伤害衰减、失败时主要死因。
- **乘区纪律**：`crit / element / conditional_damage` 每组最多一个有效因子；玻璃大炮用定值攻防表达，不能靠复制改名 status 扩乘区。

### 2. 寒潭封阵 · 行动经济控制

- **核心循环**：寒气减速、群体眩晕，优先减少敌方有效行动，再用低伤填充招处理目标。
- **现有锚点**：[`chen_yu_control.json`](../../godot/labs/combat_lab/data/loadouts/chen_yu_control.json) 已展示控制 loadout；但它仍带多个高 power 填充招，且当前没有 boss 韧性，只能作为压力锚点。S4 应另建同预算、低直伤的正式 reference loadout。
- **Pros**：面对 1v3/1v6 时收益随敌人数增长，体验与纯伤害流明显不同。
- **Cons**：直伤低、耗气高、CD 空窗明显；单目标控制的边际价值低。
- **优势格**：多敌、低韧性、可通过控制换行动数的战斗。
- **反制格**：同一 roster 获得韧性/免控窗；单 boss 无小怪且不能长期封锁。
- **专属指标**：敌方被阻止行动数、最长连续封锁、控制覆盖浪费率、QI 消耗、timeout。
- **硬约束**：不能只用“控制概率稍低”当代价；S4 前的近永久控制只作压力样本。

### 3. 北冥截流 · 资源压制续航

- **核心循环**：用高命中、低基础伤害招持续吸取真实 HP/QI 损失，拖垮依赖昂贵技能的敌人。
- **最小拼图**：真实 `hp_loss/qi_loss`、低威力吸取技、稳定命中、有限防御；不需要 crit。
- **Pros**：在长单挑里形成生命与内力的双重经济差；盾系克制关系直观。
- **Cons**：启动慢；目标无 QI 依赖时一半机制失效；高 `qi_cost` 或低基础伤害是内生代价。
- **优势格**：长单挑、敌方无盾且持续消耗 QI。
- **反制格**：等效 EHP 主要放在 shield；多敌基础攻击压过单体回流。
- **专属指标**：有效治疗、溢出治疗、真实 HP/QI 损失、双方 QI 净变化、最低 HP、p90 回合数。
- **前置合同**：当前 `to_hp` 未按剩余 HP clamp，且攻击尚无明确目标 `qi_loss` stage；两者未落地前不能宣称北冥 build 成立。

### 4. 铁衣挪移 · 反应式反伤

- **核心循环**：承受多次直接攻击，用有限护盾和单一减伤 group 存活，并把敌人的出手转成反弹伤害。
- **现有锚点**：[`tiebushan.json`](../../godot/labs/combat_lab/data/mindlaws/tiebushan.json) 可提供受击起盾外观；`reflect_bp` 与承伤语义仍属 S4。
- **Pros**：对高频直接攻击形成天然克制；价值来源与主动出招完全不同。
- **Cons**：主动伤害、追击能力低；DOT 不应触发反弹；反弹不能递归，也不能白嫖 `on_kill` 雪球。
- **优势格**：多名中低伤、只做直接攻击的敌人。
- **反制格**：把同等伤害预算改为 DOT/间接伤害；或少量超大单击越过生存线。
- **专属指标**：反伤占比、伤害预防量、同归于尽顺位、成功场耗时、反伤递归次数必须为 0。
- **待拍板**：若 reflect 基数选 `hp_loss`，护盾会压低自身反伤；若选 pre-shield damage，需防止“无损全额反伤”。这套 build 应作为 S4 probe 的裁决载体。

### 5. 五毒蚀骨 · 延迟可靠伤害

- **核心循环**：用低直伤招叠一个有上限的主 DOT status，靠防守或减速换取 tick，不依赖 crit。
- **现有锚点**：[`poison.json`](../../godot/labs/combat_lab/data/statuses/poison.json)、[`bleed.json`](../../godot/labs/combat_lab/data/statuses/bleed.json) 与 [`chill.json`](../../godot/labs/combat_lab/data/statuses/chill.json) 已有运行时语义。
- **Pros**：定值 DOT 绕高防；输出稳定，能反制只针对直接伤害的铁衣挪移。
- **Cons**：启动慢、叠层封顶、直接伤害低；当前 DOT 无凶手归因，不能依赖 `on_kill` 联动。
- **优势格**：高防、长战、无净化的单体或少量敌人。
- **反制格**：相同目标只增加一个预注册的净化技能；若净化 fixture 尚未交付，该 A/C pair 保持 N/A，不能看完结果再换成别的 counter。
- **专属指标**：DOT 伤害占比、首次 tick 前死亡率、有效层数、重复覆盖浪费、净化移除价值、timeout。
- **叠层纪律**：P0 首版只允许一个主 DOT status ID 自身加性封顶。G0 可先在分析 manifest 记录 `aggregation_group=dot_primary`；运行时 `stack_group` 若确有多来源需求，必须进入 modifier algebra/schema 排期，不能假装 P0 已支持。禁止用“毒、改名毒、装备毒”绕出多个乘区。

### 6. 烟渡脱围 · 目标专精逃生

- **核心循环**：不求杀尽敌人；优先处理捕网手，制造控制空窗后走 exit。
- **现有锚点**：[`chen_yu_breakout_focus.json`](../../godot/labs/combat_lab/data/loadouts/chen_yu_breakout_focus.json) 已体现 `priority_controller`；它应成为非击杀 build 的第一份回归样本。
- **Pros**：胜利逻辑是目标选择与时机，不是 DPS 或拖死敌人；能直接验证 W0/W1 是否解释“为何该打谁”。
- **Cons**：牺牲主动伤害槽；无 exit、纯 kill 或多点分散控制时，大量组件失效。
- **优势格**：有出口、单一关键 netter、可制造一次撤离窗口。
- **反制格**：同预算下把单一控制源拆成两个分散控制源；仍保持 breakout objective。远程压制另作 stress，不混进这组因果对照。
- **专属指标**：escape 率、到出口回合、捕网手处理结果、被网回合数、错失撤离窗口次数；禁止用 win 代替 escape。

## 暂不列为首批正式 build

### 背水血战

它很有武侠辨识度，但目前缺少玩家可控制的“进入低血线”路径。若只能等敌人把自己打残，build 的启动权实际交给了对手；若直接配吸血，又会主动退出增伤区。先在 L-背水拍板连续曲线、上限、满血恒等、起始/自损语义，再决定是否替换或扩充首批六套。

### 战神封印

[`chen_yu_legend.json`](../../godot/labs/combat_lab/data/loadouts/chen_yu_legend.json) 的雷神印 + 战神诀已经是很好的 1v6 压力样本，但它把近永久群控和 on-kill 雪球混在一起，且属于 master 强度档。它应验证“无小怪/有韧性时是否崩掉”，不应直接作为平衡完成的 reference build。

## A/C 镜像对抗集

所有已解锁 build 都应跑全部场景。A/C 仅表示某 build 预先声明的优势/反制格，不代表其他 build 不得取胜。每个 pair 内固定玩家基础属性、槽位/心法预算、拓扑、objective 和 seed，只允许 manifest 中列出的差异。

下表“允许差异”使用 G0 validation manifest 的**解析后投影字段**，不是原始 encounter JSON Pointer。G0 必须先把 encounter → loadout → StatusDef/SkillDef 等引用解析成 canonical battle-input snapshot，并为每个投影字段保留 `content_id#json_pointer` 的 `source_ref`；静态校验先深比较完整 snapshot，再只放行 source allowlist 映射出的投影差异。无法解析、缺 source 或出现未许可差异一律失败。

| Pair | A：优势变体 | C：反制变体 | 指定 build | 预注册 counter build | 允许差异 | 除 `objective_success` 外必须记录 |
|---|---|---|---|---|---|---|
| `weakness_window` | 已知雷弱的高甲单体 | 同 HP/防御/技能，仅改为抗雷 | 照隙惊雷 | `build.m2.poison_attrition` | `resolved_enemy.resists.thunder` | 首击击杀、敌行动前击杀、stage breakdown、QI 效率 |
| `control_access` | 可控的同 roster 多敌 | 同 roster 加韧性/免控窗 | 寒潭封阵 | `build.m2.iron_reflect` | `resolved_enemy.control_toughness` | 阻止行动、连续封锁、覆盖浪费、timeout |
| `hp_access` | 高 HP、无盾 | 等效 EHP 主要放在 shield | 北冥截流 | `build.m2.poison_attrition` | `resolved_enemy.hp/shield_budget` | `hp_loss`、有效/溢出治疗、QI 净变化、最低 HP |
| `damage_channel` | 多次直接命中 | 同伤害预算改为 DOT/间接伤害 | 铁衣挪移 | `build.m2.poison_attrition` | `resolved_enemy.skill_ids` 白名单 | 反伤占比、承伤、同归顺位、递归次数、耗时 |
| `status_clock` | 高防、无净化、长时钟 | 同目标只增加净化技能 | 五毒蚀骨 | `build.m2.thunder_burst` | `resolved_enemy.loadout.passive_id` | DOT 占比、有效层数、净化价值、启动前死亡 |
| `breakout_pressure` | 单一关键 netter | 同预算分散为双控制源 | 烟渡脱围 | `build.m2.control_lock` 的 escape 变体 | `resolved_enemy_roster[*].loadout_id` 白名单 | escape、出口回合、被网回合、controller 处理结果 |

另保留三个全 build stress：中性 1v1、1v6 encircle、netter breakout。它们不负责证明单个 build 的优势，但负责发现意外通吃和结构性 N/A。

预算字段必须可静态计算，而不是写一句“等效”即算通过：`hp_access` 先冻结 `initial_hp + initial_shield + guaranteed_shield_budget` 公式与容差；`damage_channel` 锁定前三回合 pre-mitigation 总伤害、行动数和时间分布；`breakout_pressure` 锁定敌方总 stats、技能成本与控制预算，只放行显式投影字段。`status_clock` 在自净化 fixture 落地前标记 `blocked_until: cleanse_fixture`。

## 验收门

### 1. 同预算才允许比较

- `power_tier`、基础 stats、四槽/一 passive 预算、起手 status 预算必须一致；强度档与 archetype 分开。
- 同一 build 可有 `defeat` / `escape` 方针变体，但共享 `build_id` 和总预算。
- A/C 差异必须由静态校验限制在 `allowed_differences`；不能靠文件名或 grade 猜实验角色。
- `budget_id` 必须指向版本化、可由 linter 求和的 `component_cost` 账本；四槽/一 passive 只约束形状，不等于同强度。账本未建立前，跨组件 build 比较只作 reporting-only。
- 只比较槽位顺序或目标规则的 #7 子案例，应复用同一组件 multiset；机制型 build 则允许组件不同，但总成本必须同档。

### 2. #7：优势格相对 L0 至少 +25pp

同 encounter、同 seed、同 objective 比较正式 build 与同预算 L0：

```text
S(build, A) - S(L0, A) >= 25pp
```

开发 seed 只调参；两个不重叠的 300-run acceptance windows 点估计都须达到 25pp，合并 paired 95% CI 下界须大于 0，并保留逐 seed 结果。若要把“CI 下界也达到 25pp”作为更严格门，必须先做样本量/power 计算。

相对领先不能代替绝对可用性：每个优势格还必须在 manifest 预注册 `min_objective_success_bp` 或目标区间，并在两个 acceptance windows 分别满足；缺少绝对门时 #7 不得判通过。

### 3. Build diversity：raw gap 与 L0 归一化同时过线

保留上游已经拍板的自身优势/反制格 20pp 硬门，并额外用 L0 排除“只是 A 比 C 更容易”：

```text
R = S(build,A) - S(build,C)
D = [S(build,A) - S(L0,A)] - [S(build,C) - S(L0,C)]
R >= 20pp
D >= 20pp
```

两个 acceptance windows 的 `R` 与 `D` 点估计都须过线；合并 paired 95% CI 的 `LCB(R)` 与 `LCB(D)` 均须大于 0。DID 是附加的 specialization 证据，不能替换原始 20pp。

### 4. 反制必须由另一个 build 实际完成

每个 build 的 `counter_build_id`、metric、stance 和场景必须在 acceptance run 前冻结。在 counter 格，具名 counter 的点估计须领先至少 10pp（两个窗口分别满足），合并 paired 95% CI 下界大于 0。counter 还须满足预注册的 `min_objective_success_bp`，且相对 L0 有预注册的最小 uplift，避免“15% 击败 5%”被包装成可用反制。仅证明“我在弱格比强格低”仍不能排除全局支配。

### 5. 统一统计口径

- 每个 seed 的 `y=1` 仅当结果属于该 scenario manifest 明列的 objective success；否则为 0，不能把 win 自动算成 escape。
- DID 对完整四元组按 seed 重采样：`d_i=(y_build,A-y_L0,A)-(y_build,C-y_L0,C)`。
- `accept_a/accept_b` 保存显式 seed list 与 hash；paired bootstrap 的重采样索引由 manifest hash 派生，禁止消费 battle RNG。
- 六个预注册 counter contrast 使用 Holm 修正；`effect_threshold_bp`、`per_window_rule`、`confidence_rule` 分字段保存，避免混用“点估计达阈值”和“CI 下界达阈值”。

### 6. 7b：支配检查

- 以冻结的 `scenario_family_id` 一族一票；manifest 明列 `counts_for_pareto`，复制同类场景不能增加票数，stress 是否计入也须预注册。
- 结论必须是三态：`dominated / non_dominated / inconclusive`。若 A 对 B 在所有计票 family 的 paired 95% CI 下界都不低于 `-5pp`，且至少一族的下界领先 `10pp`，则 A 支配 B。
- B 只有在至少一个预注册 witness family 证明 `LCB(B-A) > epsilon` 时，才能对潜在支配者 A 记为 non-dominated；既未证明支配、也未证明 witness 的宽 CI 记 inconclusive。S5 对 dominated 与 inconclusive 都 fail-closed，不能让低 power 保护冗余 build。
- top-band 占比先作为诊断报告；要升为硬门，必须在 G0 冻结定义、family 权重和统计 power，不能用 1/300 的点估计噪声判“唯一第一”。
- 成功场耗时、timeout、p10 HP/QI 只在 objective success 等价带内作二级比较，不能用无关指标掩盖胜率支配。

### 7. 专属行为必须可见

one-shot 看首个有效命中，不只看最终 win；吸血只按真实 `hp_loss` 且排除 overkill；控制看阻止行动与近永久封锁；反伤验证不递归和同归顺位；DOT 看启动/净化；breakout 必须看 escape。W1 的 `damage_breakdown` / event trace 应让这些指标能被玩家解释。

“记录过”仍不等于 build 身份成立。每套 build 必须在 manifest 提供 `signature_metric / min_or_max_threshold / required_from_stage`：爆发的首击/敌行动前击杀、控制的行动阻止下限与连续封锁上限、北冥的有效回流、反伤的反弹占比与递归零次、DOT 的伤害占比、脱围的 controller 处理后 escape。阈值可先在 dev seeds 做 power 评估，但必须在 acceptance seed 解封前冻结；到期后缺阈值或未达标均失败。

## 分阶段落地

| 阶段 | Reference build 作用 |
|---|---|
| **G0** | 增加 `build_id/archetype/power_tier/budget_id` manifest 与组件成本账本；冻结 A/C pair、具名 counter 和阈值。 |
| **P0/W0/W1** | 五毒蚀骨、烟渡脱围先做；自净化 counter 未就绪时 `status_clock` 只报告 N/A；寒潭封阵只作未加韧性前的压力样本。 |
| **S1/S2** | 完成照隙惊雷机制 probe，并同时交付匹配/错属性两格与首击指标；正式 capstone 留 S5。 |
| **S3** | 完成北冥截流；盾格必须证明回流按真实损失近归零。 |
| **S4** | 用铁衣挪移裁决 reflect 基数/死亡顺位；给寒潭封阵补韧性反制。 |
| **S5** | 六套 build 跑完整 A/C + stress 矩阵；所有最终 gate fail-closed，不再允许 N/A。 |

每条 contrast/gate 都要有 `required_from_stage`。到期前可以 reporting-only 或明确 N/A；到期后缺 fixture、缺指标或缺 counter 一律失败，不能把尚未实现解释成通过。

## 对本地后续 P0-A 的只读观察

本评审 PR 的基线仍是 `origin/main @ 2685040`。原工作区本地 `main @ 52dad8c`（不属于本 PR、未被修改或搬运）已新增 `npc.qinghe.chen_yu.debuff`、`mindlaw.poyao_jue`（破釜诀）和四种 debuff 招，并记录认真配置 53.66% 对朴素配置 15.33%，#7 为 **+38.33pp**。

这证明“认真配置能显著优于 L0”，是很好的第一块 reference fixture；但它把玻璃大炮和四种 DOT 合成一套，只覆盖一个 1v2 A/B，尚不能证明：

- 爆发与 DOT 是两种独立、可辨识的 archetype；
- 它在明确反制格会掉出 top band；
- 7b 无全局最优与完整 build diversity 已成立。

因此建议保留该 fixture 作为 #7 回归样本，再从中拆出纯 DOT reference build；完整爆发 build 等 S1/S2 后另建，不用继续往同一 composite loadout 叠机制。
