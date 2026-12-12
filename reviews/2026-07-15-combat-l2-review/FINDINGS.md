# COMBAT_L2 详细 Findings

本次没有发现当前已实现基线正在发生的新增崩溃；现有质量门全绿。以下问题针对“尚未实现的 COMBAT_L2 是否已经足够精确，可以安全开工”。

## Blocker 1 · 7b + 自身优劣格差不能排除全局支配型 build

设计把 #7b 与“任一 build 劣势格比优势格低至少 20pp”作为硬门：

- [COMBAT_L2 §0.5](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L16-L30)
- [COMBAT_DESIGN #7/#7b/build diversity](../../docs/design/COMBAT_DESIGN.md#L213-L217)

但两个判据并不等价于“没有单一 build 通吃”：

- 7b 只约束 L0 模板，不覆盖 custom/master/legend；
- 自身差值只看一个 build 的优势格与劣势格。例如 A 在两格为 `100% / 80%`，B 为 `70% / 30%`：A 自身有 20pp 差值，却仍在每格支配 B。

当前工具也还无法执行这条硬门：#7/#8 固定返回不适用，[矩阵只有 matchup/grade/topology/stance 四轴](../../godot/labs/combat_lab/sim/sim_analysis.gd#L433-L465)，而 control 被排在矩阵外；`grade` 又同时混入强度层级和 build archetype。详见 [sim_analysis.gd 的 #7/#8](../../godot/labs/combat_lab/sim/sim_analysis.gd#L259-L265) 与 [LoadoutDef.grade](../../godot/labs/combat_lab/loadout_def.gd#L17-L26)。

当前跨格分析还会在多个同坐标 scenario 中取第一个匹配项；runner 又按文件名排序扫描内容：[sim_runner.gd](../../godot/labs/combat_lab/sim/sim_runner.gd#L150-L160)、[_find_cell](../../godot/labs/combat_lab/sim/sim_analysis.gd#L841-L847)。P0/S5 增加大量 A/B 变体后，仅改文件名就可能悄然换掉 #4/#5 等对照基线。

影响：S5 即使报告“7b 通过、每 build 自身差 20pp”，仍可能发布一个 master/legend build 全格最优。

建议：

- 把 `power_tier`（normal/master/legend）与 `archetype`（naive/control/glass_cannon/lifesteal/elemental）分轴；最好将实验身份放在独立 validation manifest，不污染玩法 schema。
- 对完整代表 build 集做支配检查：若某 build 在所有配对场景均不差于其他 build，且至少一格更好，则失败。
- 每个 build 还须有至少一个反制格：另一 build 高至少 Xpp，或本 build 低于该 objective 的成功阈值。
- 现有近永控 legend/control 也必须进入对抗集，不能只约束新增伤害 build。

## Blocker 2 · S0 的顺位合同不完整，验收也证明不了“行为零变”

当前实现命中后先触发 `on_hit_taken`，再读取防御并计算 raw：[battle_sim.gd 337–368](../../godot/labs/combat_lab/battle_sim.gd#L337-L368)。L2 的 canonical 行却写成“命中 → 暴击 → raw”，漏掉该反应：[COMBAT_L2 §2.2](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L75-L84)。

这不是注释小漏项。`on_hit_taken` 可以施加 status；未来 status 会承载抗性、承伤、免疫和反弹。它发生在本击 modifier snapshot 前还是后，会直接改变本击结果；其 effect chance 还可能先消费 RNG。

同时，设计用“六断言逐位不变”作为 S0 收口，但：

- 六条是统计聚合，两个不同事件序列可能得到相同胜率；
- 现有 determinism 抽检只是同一版本二跑，并比较 final state hash；重构后稳定地得到另一个结果仍可能通过；
- final state 也无法证明没有多消费一次 RNG。

建议把完整合同写成类似：

```text
hit roll
→ on_hit_taken
→ freeze this-hit modifier snapshot
→ guarded crit roll
→ raw/mitigation/folds/variance/scale/pincer/min
→ main DamageResolution
→ shield/immune/hp_loss
→ lifesteal/qi transfer and non-recursive secondary damage
→ unified death/on_kill/on_hp_below
→ non-damage skill effects
```

S0 重构期间保留旧路径，旧/新对同一 scenario/seed 双跑，比较稳定事件投影、终态/hash、battle RNG cursor；等价后再删除旧路径。

## Blocker 3 · modifier 字段代数尚不足以唯一实现

现有设计没有给出一张完整的字段代数表，多个位置互相冲突：

- `damage_dealt_bp` 默认 10000，但叠层公式写 `10000 + m × stacks`；若存储值为 11000，`m` 究竟是 11000 还是 1000 未说明：[COMBAT_L2 §2.1/§3](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L67-L98)。
- 文档说 SkillDef/StatusDef 都能授予暴击，但正式 schema 落点只把 crit/pen/lifesteal 列在 SkillDef；普攻 `skill == null`，因此无法自然继承 build 暴击：[battle_sim.gd 315–365](../../godot/labs/combat_lab/battle_sim.gd#L315-L365)。
- 正抗性、负抗性、抗性超过 10000 的因子公式与边界未定义。
- 穿甲是 flat 还是 bp 未定；对内伤应先减穿甲再除 2，还是先除 2 再减，文档只列出差异、没有裁决：[COMBAT_L2 §2.2 例③](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L86-L89)。
- `crit_chance_bp` 的同源/跨源聚合、`crit_mult_bp` 的 neutral、反伤基数与反伤是否过盾/免疫都未闭合。

建议在任何 schema bump 前，为每个字段写明：存储 delta 还是 factor、identity、合法范围、同 status 层叠、跨 status 聚合、普攻继承、负数语义、clamp 还是 reject、所在 stage 与 trace 形状。推荐用 `*_mod_bp` 表示以 0 为中性的增量，运行时再构造 factor，避免 10000 与 per-stack delta 混用。

## Blocker 4 · status ID 排序只保证确定性，却把取整结果绑定到内容命名

[COMBAT_L2 §2.1](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L67-L73) 要求逐步 floor，并让同 stage 的 status 按 ID 排序。逐步整数除法不是交换律：

```text
raw = 109
先 ×1.1 再 ×1.3：109 → 119 → 154 → SCALE 20% = 30
先 ×1.3 再 ×1.1：109 → 141 → 155 → SCALE 20% = 31
```

所以只重命名 status，或加入一个排序更靠前的等价 ID，就可能改变最终伤害。`status_id` 同时承担内容身份、叠层域和取整优先级，耦合过重。

此外，[溢出安全论证](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L69-L70) 假设 `x ≤ 1e6、f ≤ 1e5`，但 Stats、SkillDef power、StatusDef stat modifier/max_stacks 都没有相应上界。逐项除法避免“所有因子一次总乘积”溢出，却不能避免单步 `x * f` 溢出。

建议二选一：

- 让顺序成为显式玩法合同，增加与显示名/ID 无关的 `fold_group/fold_order`；或
- 使用有界、经过证明的顺序无关聚合。

无论哪种，都应提供 checked `mul_bp_floor` 或强制 schema/linter 上界，并在接近 int64 边界时 fail-loud。

## Blocker 5 · P0 不可能靠“纯内容”完成 SPEC #8 三案例

[COMBAT_L2 排期](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L131-L145) 与 [BACKLOG P0](../../docs/BACKLOG.md#L65-L66) 声称门派 debuff + 玻璃大炮可把 #7/#8 一次补齐，从 6/9 到 8/9。

但 #8 已被钉死为三个案例：buff 时序、阈值消费位置、资源曲线：[COMBAT_DESIGN](../../docs/design/COMBAT_DESIGN.md#L136-L138)、[SPEC](../../godot/labs/combat_lab/SPEC.md#L27-L31)。其中：

- `consume_status` 链属于明确冻结的 T3：[SPEC 范围](../../godot/labs/combat_lab/SPEC.md#L14-L15)、[TargetRules 注释](../../godot/labs/combat_lab/target_rules.gd#L15-L16)；阈值消费案例无法纯内容实现。
- P0 的玻璃大炮是 `on_battle_start` 被动，不是可重排槽，不能直接承担 buff 槽位时序案例。
- 当前所有非 flee/move/idle 决策都进入攻击命中/伤害路径：[battle_sim.gd 302–332](../../godot/labs/combat_lab/battle_sim.gd#L302-L332)；主动 self buff 的无伤语义也尚未形成独立 action path。

建议把 #8 拆为：

- #8a 资源曲线/槽位顺序差异：P0 可做；
- #8b 主动 buff 时序：有无伤 buff action 语义后做；
- #8c `consume_status` 阈值链：T3 后做。

P0 只承诺正式接线 #7 与 #8a 证据；完整 #8 保持 blocked，而不是放宽原断言。

## High 1 · #1 缺 grade gate，会被未来 master/legend/control 内容污染

SPEC 的 #1 明定 `normal + kill + 1v6`：[SPEC #1](../../godot/labs/combat_lab/SPEC.md#L21-L21)。分析器虽然读取 grade，却在 #1 条件里没有 `grade == "normal"`：[sim_analysis.gd 181–200](../../godot/labs/combat_lab/sim/sim_analysis.gd#L181-L200)。矩阵 rollup 又收集所有场景的非 NA 结果，不限制 grade 或 on-matrix：[sim_analysis.gd 543–571](../../godot/labs/combat_lab/sim/sim_analysis.gd#L543-L571)。

结果：未来一个高胜率的 `master/legend/control · 1v6 · kill` 会把“normal 硬刚应低于 10%”误判失败，直接与 L2 所称“grade gate 让 one-shot 与 normal 断言结构免疫”冲突。

建议在 P0/S0 前补 `grade == normal`，并增加 master/control/off-matrix 1v6 kill 均为 NA 的测试。所有旧断言都应显式声明是否接收 off-matrix cell。

## High 2 · 当前 `to_hp` 不是实际 HP 损失，S3 会产生溢杀吸血

L2 选择“吸血基数 = `to_hp` 实伤”：[COMBAT_L2 §9-4](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L157-L160)。当前代码却只计算 `to_hp = dmg - absorbed`，随后允许 HP 扣成负数：[battle_sim.gd 370–382](../../godot/labs/combat_lab/battle_sim.gd#L370-L382)。

例：目标剩 5 HP、无盾、受 100 伤，当前 `to_hp=100`，实际只损失 5。30% 吸血若直接复用该字段会回 30，而不是 1。

建议拆分：

```text
post_shield_damage = dmg - absorbed
hp_loss = min(post_shield_damage, max(hp_before, 0))
overkill = post_shield_damage - hp_loss
```

吸血、实际伤害统计和默认意义的 damage reflect 使用 `hp_loss`；事件同时保留三者。若为了兼容保留旧 `to_hp` 名，应明确 deprecate，不能把它继续称为“实际扣血”。qi steal 同理使用实际 qi 损失并 clamp。

## High 3 · “跨来源乘法”与现有 combat 状态形状不一致

core 的 `StatusEffect` 明确带 `source`：[status_effect.gd 8–28](../../godot/core/status_effect.gd#L8-L28)。但 combat assembler 将它投影为 `statuses[] + duration/status + stacks/status`，丢弃 source：[battle_assembler.gd 154–167](../../godot/labs/combat_lab/battle_assembler.gd#L154-L167)；运行时又按 `status_id` 合并：[battle_sim.gd 471–508](../../godot/labs/combat_lab/battle_sim.gd#L471-L508)。

因此“同源加性、跨来源乘性”中的 source 目前没有唯一含义。若两件装备施加同一个 status，它们会合并；若用两个不同 status ID，又会被当成两个乘法来源。

必须二选一：

- 明定 source domain 就是 `StatusDef.id`，同 ID 永远合并；需要独立乘法的组件必须用不同 ID，并由 loader/linter 拒绝重复起手 ID；或
- 真正按实例 source 区分，保留 source/instance key，并接受 runtime state 与 StateHash 形状变化。

建议再增加 `stack_group`，不要让内容作者仅靠复制/改名 status ID 就获得额外乘区。

## High 4 · 伤害机制扩展先于可见解释，延续了上一轮已接受的首要风险

[BACKLOG](../../docs/BACKLOG.md#L60-L77) 把 P0/S0/L-背水/S1–S5 全排在 W0/W1 前；上游却把“色块+飘字能否看出打法差异”列为最优先证伪点：[COMBAT_DESIGN 风险 1](../../docs/design/COMBAT_DESIGN.md#L237-L240)。SPEC 的体验验收也只能在 skeleton 后进行：[SPEC](../../godot/labs/combat_lab/SPEC.md#L36-L39)。

当前 damage event 只记录最终 `amount/absorbed/to_hp/dmg_type/pincer`：[battle_sim.gd 381–382](../../godot/labs/combat_lab/battle_sim.gd#L381-L382)。加入 crit/resist/dealt/taken/reflect 后，玩家和调参者都无法回答“为什么这一下是 1 或 300”。

建议 S0 同时建立内部 `DamageResolution` 和稳定的 `damage_breakdown`：每 stage 记录来源 ID、前值、因子、后值、crit 判定、shield、hp_loss/overkill。完整 trace 给报告/演武场，W1 只展示贡献最大的 2–3 项。然后先做 W0/W1，再继续 S1–S5。

## Medium 1 · 元素弱点与情报/庙算的可见性合同缺失

L2 假设玩家临阵按 boss 选 set，并用 per-unit resist 表达弱点：[COMBAT_L2 §0.5/§3](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L26-L28)、[per-unit resist](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L93-L98)。上游又要求 `intel_level` 控制庙算精度：[COMBAT_DESIGN](../../docs/design/COMBAT_DESIGN.md#L181-L184)。但目前没有说明不同情报等级能看到元素标签、模糊档位还是精确 bp，也没有说明庙算是否自动枚举整个 build 库。

如果自动枚举全部 set，属性克制容易退化为“一键选最大胜率”；如果只给失败结果而不揭示原因，错属性归零又会成为盲猜陷阱。

建议：庙算只运行玩家主动选中的已拥有 build；`intel_level` 依次揭示未知/可能弱点/抗性档位/精确 bp；结果同时说明胜率差主要来自哪些 stage，而不只是报一个百分比。

## Medium 2 · boss、控制韧性和 one-shot 的验收尚未闭环

- §4 说 boss 三件套包含 flat reduction，但 §3 schema 与 S5 排期没有该字段：[COMBAT_L2 §3–§4](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L93-L107)、[S5](../../docs/design/COMBAT_L2_MECHANICS_DESIGN.md#L141-L142)。
- “one-shot boss” 没定义为首个成功命中、boss 行动前击杀，还是某个 seed 比例；未说明是否依赖暴击。
- S4 的韧性形态要等 boss 数据再定，S5 boss 又依赖 S4，形成验证循环。
- 现有 `leishen_yin` 已是 100% AoE、duration 3、CD 2 的近永控；若只给 boss 韧性，普通场景仍可能被全局支配。

建议拆出 S4a boss probe：同一 fixture 比较递减、免疫窗、韧性条三种方案；S4b 再定正式韧性。S5 前明确 flat reduction 是否存在及其顺位，并把 one-shot 写成统计指标，例如“正确情报+指定 build 在首个成功命中击杀 boss 的概率 ≥X%，错属性和群殴反制格低至少 20pp”。

## Low · 两条设计表述宜收紧

1. “每个强 buff 必须在同一 Def 内带负面”过于机械。更稳健的原则是“强度必须在 loadout 层被定价，并有可观察反制”，代价可来自槽位、qi、CD、前置、稀有度或 matchup，不必每个 Def 都写负数。
2. `L2` 已在 glossary 中表示规则 UI 的完整编辑档：[glossary](../../docs/glossary.md#L32-L33)。建议把本批改名为 `Damage Pipeline v2`、`Combat M2` 或“伤害深化批次”，避免同域撞名。
