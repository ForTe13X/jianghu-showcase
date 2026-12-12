# COMBAT_L2 设计评审 · 2026-07-15

> 评审基线：`origin/main` @ `268504002842d74a70608a645033e66d05823dc6`。本目录只包含分析与建议，不修改战斗实现、数值内容或根 README；评审在独立 worktree/branch 中完成。

## 一句话结论

**方向有价值，建议“有条件接受”：保留 canonical damage pipeline、精确中性默认、守卫式 RNG、per-unit 抗性和基于实际伤害的吸血；但当前文本还不能直接作为 S1–S5 的实现合同。**

可以先做两件事：

1. 修订 P0 的验收口径，让它只承诺当前确实能完成的 #7 与 #8 子案例；
2. 在补齐完整顺位、字段代数、跨版本等价证明和 `damage_breakdown` 后完成 S0。

随后应延续上一轮已接受的项目评审结论，把 W0/W1 提到 S1–S5 前。先证明玩家能看见、理解并据此调整 build，再继续增加暴击、属性、吸血、反弹和 one-shot boss。

为把“养 build 库、临阵选型”落成可验收内容，建议维护六种不同胜利逻辑的 reference builds：条件爆发、行动控制、资源续航、反应反伤、延迟 DOT 与目标专精逃生。具体拼图、Pros/Cons、A/C 镜像对抗集和支配检查见 [BUILDS.md](BUILDS.md)。

## 放行判断

| 批次 | 当前判断 | 放行条件 |
|---|---|---|
| P0 纯内容 | **限范围放行** | 接 #7 自动对照；#8 只记当前可实现子案例，不再承诺一次从 6/9 到 8/9；玻璃大炮须有明确优势格与反制格。 |
| S0 canonical pipeline | **修订后放行** | 把 `on_hit_taken` 写回顺位；补字段代数/边界；用旧实现与新实现逐 seed 比较事件、终态和 RNG cursor；产出伤害分解。 |
| W0/W1 | **优先推进** | 用现有 naive/control、盾、dot、玻璃大炮案例验证“看得出差异、说得清败因、知道下一步改什么”。 |
| L-背水 | **暂缓** | 先拍板曲线、上限、满血恒等和低血边界，并给出优势/劣势格。 |
| S1–S3 | **暂缓** | modifier 聚合层、来源语义、概率端点、穿甲顺位、真实 `hp_loss` 等均定案后逐棒落地。 |
| S4–S5 | **暂缓** | 先用 boss probe 选择韧性形态，再定义反伤/免疫/flat reduction/one-shot 指标和完整 build 对抗集。 |

## Pros

| 优点 | 评审判断 |
|---|---|
| 精确中性默认 | `10000 / 0 / false / empty` 比“影响很小”更可靠，适合保护旧内容。 |
| RNG 风险意识强 | 明确要求新随机点条件守卫，抓住了 deterministic sim 最隐蔽的回归源。 |
| 乘数放在 SCALE 前 | 避免个位数伤害下小幅 buff 被整数截断静默吃掉，方向正确。 |
| per-unit resist | 比全局五行矩阵更适合表达“这个敌人怕什么”，也更容易做策展型 boss。 |
| `hp_loss` 吸血目标 | 盾系自然克制吸血流，能形成可理解的 matchup；当前只需把变量语义真正实现出来。 |
| 不 cap 最终伤害 | 与“研究组合、正确准备可极值爆发”的产品愿景一致。 |
| 分 session 依赖思路清楚 | S0 先于乘性机制、控制韧性先于 boss 的技术顺序总体合理。 |

## Cons

| 缺点 | 影响 |
|---|---|
| 设计律先于验收工具 | 7b 与“自身优劣格差 20pp”不能排除一个 build 全格支配；当前也没有 build 维度或显式 A/B manifest。 |
| S0 的“bit-identical”证据不足 | 同版本二跑只能证明确定性，六条统计断言不变不能证明重构前后事件与 RNG 消耗完全一致。 |
| 字段代数未闭合 | crit、resist、pen、dealt/taken、reflect、lifesteal 的单位、范围、叠层、封底和普攻继承仍有冲突或空白。 |
| “跨来源”与运行时形状不一致 | core 有 `StatusEffect.source`，combat 装配后却丢弃 source 并按 status ID 合并。 |
| 取整顺序绑在内容 ID 上 | status ID 字典序虽确定，但改名可能改变最终伤害。 |
| 玩家解释层缺失 | 当前 damage event 只有最终值；机制越深，越容易出现“突然秒了/突然刮痧”却无法复盘。 |
| 排期再次晚于体验验证 | S1–S5 排在 W0/W1 前，会继续扩大一套尚未证明玩家看得懂的系统。 |

## 必须先修的六个门

1. **验收门**：补显式 build/case manifest；将 7b、Pareto/支配检查和每 build 反制格变成自动判定，而不是问答文本。
2. **S0 等价门**：旧/新实现双跑同一批 seed，比较稳定事件投影、final state/hash 和 battle RNG cursor。
3. **顺位门**：将 `on_hit_taken`、modifier snapshot、crit、主伤害提交、回流、副伤害、死亡处理全部写入一条完整合同。
4. **代数门**：逐字段定义 delta/factor、identity、范围、叠层、跨源聚合、clamp/reject 与普攻继承。
5. **可解释门**：S0 产出 `DamageResolution` / `damage_breakdown`，W1 能显示本击最主要的 2–3 个原因。
6. **产品门**：完成 W0/W1 的可见战斗证明后，才继续 S1–S5。

详细证据见 [FINDINGS.md](FINDINGS.md)，修订路线与验收表见 [RECOMMENDATIONS.md](RECOMMENDATIONS.md)，风格化 build 对抗集见 [BUILDS.md](BUILDS.md)，实跑结果与微型反例见 [VALIDATION.md](VALIDATION.md)。
