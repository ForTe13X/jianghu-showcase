# COMBAT_L2 修订路线与验收门

## 总策略

建议把本批从“连续实现 S0–S5”改成：

> **先把测量、顺位、代数和解释层立稳；用 P0/S0 给 W0/W1 提供可见材料；玩家能理解后再逐棒增加机制。**

## 建议执行顺序

### G0 · 设计与验证合同修订 · 1 session

- 给本批换一个不与规则 UI L2 冲突的名称。
- 修 #1 的 `grade == normal` gate，并补 master/control/off-matrix 测试。
- 新建显式 validation manifest，不再靠文件名、grade 或槽内容猜实验角色。
- 在 manifest 中拆出 `build_id / archetype / power_tier / stance / budget_id`；短期不必改运行时 schema，但不能继续用 `character_id` 或 `grade=control` 代替 build 身份。
- 拍板 #7、#7b、build diversity、#8a/#8b/#8c 的精确定义与阈值。
- 在 schema 开工前完成 modifier algebra 表。

建议 manifest 最小形状：

```json
{
  "case_id": "glass_cannon_vs_naive_duel",
  "base_scenario": "duel_rival",
  "build_id": "glass_cannon",
  "variant_role": "candidate",
  "pair_id": "duel_rival_build_ab",
  "metric": "objective_success_bp",
  "threshold_bp": 2500,
  "seed_start": 1,
  "runs": 300
}
```

同一 `pair_id` 应由静态校验保证：除允许差异（loadout ID、槽顺序或指定 counter tag）外，arena、敌人、角色基础 stats、objective、escape threshold 与 seed window 完全一致。

### P0a · 内容 + #7 接线 · 1–2 sessions

- 门派 debuff 与玻璃大炮可继续做，但不宣称完整 #8 已通过。
- #7 必须是同一 base encounter、同 seed 的 naive/serious A/B，`objective_success` 差至少 25pp。
- 玻璃大炮至少交付一个优势格和一个明确反制格；不能只在 grade 外隔离。
- #8 只做当前可表达的资源曲线/槽位顺序子案例，并把结论标为 partial。
- 现有 control/naive 1v3（76.33% vs 0%）可作为 evaluator 的第一份回归样例，但不能代替玻璃大炮自身的弱点证明。

### S0 · DamageResolution + 等价重构 · 1–2 sessions

目标不是先加新伤害，而是建立一个可证明等价、可解释的纯计算边界。

建议形状：

```text
DamageInput
  attacker/defender/skill/snapshotted modifiers/rolls
      ↓ pure resolve
DamageResolution
  hit/crit/raw/stages[]/pre_shield/post_shield/hp_loss/overkill
  reflected/lifesteal/qi_transfer/death_candidates
      ↓ single commit
state deltas + ordered events
```

S0 硬门：

1. `on_hit_taken`、snapshot、crit、回流、副伤害和死亡顺位完整写入 CONTRACT。
2. legacy path 与 new path 对全部现有 scenario × 固定 seed corpus 双跑。
3. 比较稳定事件投影、final state/hash 与 battle RNG cursor；排除 generated_at/elapsed 等非语义字段。
4. 中性字段下，旧六断言和逐 seed digest 全部相同。
5. damage event 至少能输出 stage breakdown，且不会进入 canonical GameState。

### W0/W1 · Visible Combat Proof · 4–6 sessions

在 S1 前完成：

- W0：选择 build/stance → 跑唯一 resolve → 文本战报 → 换 build/同 seed 重试。
- W1：显示 hit/crit/status/dot/shield/weakness/resist 的最小反馈；逐事件回放；伤害详情能解释本击主要来源。
- 情报分层：`intel_level` 从未知 → 元素线索 → 抗性档位 → 精确 bp；庙算只比较玩家主动选择的已拥有 build，不自动求全库最优解。
- 用 naive/control、盾克吸血的 mock、玻璃大炮、dot 和 controller-first breakout 做盲测；同一 build 的 kill/escape 方针变体共享 `build_id`。

通过标准：至少 3 名未读设计文档的试玩者中，2 名能说出主要败因、区分两种 build，并据战报选择一个相关调整。

### S1–S3 · 一次只引入一个可观察机制

- S1 暴击：先定 modifier aggregation 与概率端点，再加 crit。
- S2 穿甲/属性：先定穿甲单位/内伤顺序与 resist 公式，再加 registry/content。
- S3 吸血/吸气：只基于真实 `hp_loss/qi_loss`，处理 overkill、shield、AoE、max clamp。

每一棒只新增一个代表 build、一个优势格、一个反制格，并要求 W1 能解释差异。

### S4a/S4b/S5 · boss probe 后再做 capstone

- S4a：最小 boss probe 比较三种控制韧性，不作为正式玩家内容。
- S4b：定案韧性、免疫、反伤、flat reduction 与统一死亡顺序。
- S5：正式 boss + 已解锁 reference builds 的 A/C 镜像对抗集 + one-shot 指标 + 支配检查；机制齐全时收齐六套，不要求某个前置 session 一次造完。

六套建议原型、各自 Pros/Cons、专属指标与镜像场景见 [BUILDS.md](BUILDS.md)。它们覆盖条件爆发、行动控制、资源续航、反应反伤、延迟 DOT 和目标专精逃生，避免把“多样性”退化为六套不同倍率。

## Modifier algebra 必填表

在 S1 schema bump 前，至少补齐下表中的“待拍板”列。

| 字段 | 推荐存储 | identity | 必须拍板 |
|---|---|---:|---|
| `crit_chance_mod_bp` | delta | 0 | 同源相加还是取高、总 chance clamp、0/10000 是否耗 RNG、普攻继承。 |
| `crit_mult_mod_bp` | delta | 0 | 基础 crit 倍率、跨源加/乘、未暴击时完全惰性。 |
| `armor_pen_flat` | flat int | 0 | 与 internal `/2` 顺序、是否封底 0、超防是否转额外伤害。 |
| `resist_bp[element]` | signed delta | 0 | `damage_factor = ?`、正负范围、100% 抗性与 immune 的边界。 |
| `damage_dealt_mod_bp` | delta | 0 | stack group、同组聚合、跨组 fold、factor 上下界。 |
| `damage_taken_mod_bp` | delta | 0 | 同上；与 immunity/reflect/shield 顺序。 |
| `lifesteal_bp` | nonnegative bp | 0 | 聚合/cap、基数 `hp_loss`、AoE 是逐目标还是汇总、最大 HP clamp。 |
| `qi_steal_bp` | nonnegative bp | 0 | 实际 qi loss、双方 clamp、目标 0 qi 行为。 |
| `reflect_bp` | nonnegative bp | 0 | 基数、攻击者盾/免疫、递归、on_kill、同归于尽。 |
| `immune` | bool | false | 对 hit/status/主伤害/副伤害的范围，以及事件显示。 |

推荐概率端点：`0` 不掷且 false，`1..9999` 恰掷一次，`10000` 不掷且 true；这与现有必定 effect 不消耗 RNG 的纪律一致。

建议保留“不 cap 最终伤害”，但限制乘法来源为少量有语义的 fold group，例如 `crit / element / conditional_damage / vulnerability`。同 group 内加性或取最高，只有跨 group 才乘；每个 group 都有因子范围与来源预算。这样仍允许正确组合 one-shot，同时避免内容每增加一个 status 就无上限抬高乘区。

## 自动验收矩阵

| Gate | 最小自动验收 |
|---|---|
| G0 | #1 normal gate；显式 case manifest；#7/#7b/diversity/#8 子项定义与测试。 |
| P0a | 配对 #7 差 ≥25pp；候选 build 有优势/反制格；#8a 只报 partial。 |
| S0 | 695 现有测试绿；逐 seed semantic digest + RNG cursor 与 legacy 相同；stage/rounding/order property tests。 |
| L-背水 | 满血零增益；缺血单调；边界连续；最大加成有界；优势/反制格。 |
| S1 | miss 不掷 crit；0/1/9999/10000 端点；倍率取整；`on_crit_dealt` 恰发一次；neutral corpus 不变。 |
| S2 | neutral/resists empty/pen 0 精确恒等；穿甲顺位；正负抗性边界；registry/linter；匹配/错属性两格。 |
| S3 | 5 HP 被 100 伤只按 5 吸血；盾全吸、overkill、AoE 分目标、HP/QI clamp、零损失。 |
| S4 | immune 不被 MIN_DAMAGE 顶回；reflect 不递归；同归/死亡顺序；boss probe 决定韧性。 |
| S5 | 所有已解锁 reference builds 跑 A/C + stress 场景；无 build 支配全部其他 build；每 build 有具名 counter 与专属行为指标；one-shot 与失败格均达标。 |

## 统计门建议

- #7/#8/diversity 保留逐 seed 配对结果，不只保留聚合率。
- 阈值在跑数据前写入 manifest，避免看完结果再移动目标线。
- 20pp/25pp 这类门至少用两个不重叠 seed window 复验；更稳妥时要求差值置信下界超过阈值。
- “出现过一次结果不同”不能算 #8 通过；应要求预先定义的效果量或固定 seed 集稳定翻转。
- 7b 的 `X%` 必须在 S1 前拍板，不能留到 S5 看结果再定。
- diversity 保留 build 自身 A/C raw gap ≥20pp，同时增加相对同预算 L0 的 difference-in-differences；两者都过线，避免改写上游硬门或把场景难度差误当 specialization。公式与统计口径见 [BUILDS.md](BUILDS.md)。
