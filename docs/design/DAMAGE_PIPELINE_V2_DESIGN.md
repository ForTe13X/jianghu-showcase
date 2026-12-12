# 伤害管线 v2 设计（Damage Pipeline v2 · DP2）

> 2026-07-12 立 · combat_lab 子系统设计。上游权威：COMBAT_DESIGN.md（§2 出手规则/build 分化）+ STATUS_EFFECTS_DESIGN.md（T1.5 状态机制，§8.1 定值加性拍板）。
> 触发：用户补充遗漏机制批次——暴击 / 穿甲 / 属性攻击+抗性 / 招式克制 / 吸血吸气（北冥）/ 转移伤害（乾坤大挪移）/ 门派特色 debuff（流血中毒冻伤灼烧）/ 玻璃大炮心法 / 血少攻高心法 / **buff 乘法叠加（Elden Ring 式，极值钻研可 one-shot boss，皆有代价）**。
> 分析方式：对抗性设计 agent（读全部战斗源码 + 设计文档）+ 主 agent 核实伤害管线行号（battle_sim.gd L337-395 逐行确认）。
> **§9 决策已于 2026-07-12 拍板**（1/3/4/7 用户显式选择；2 按强推荐采纳；5/6 递延至 boss session）。
> **§0.9 评审开口已于 2026-07-15 由 S0-pre 全数闭合**（codex review · 三项用户裁决见 §0.95）；本文自此可作为 S0–S5 的实现合同。
> **实现状态**：**S0 已于 2026-07-16 落地**（§2.2 13 stage / §2.3 fold 骨架 + checked `mul_bp_floor` / §11 重复 status 守卫 / §12 `hp_loss` 拆分 / §13 `DamageResolution` / §10.3 下端点补齐为 linter **R6** / §14 双跑等价 **832 场 PASS**）——权威落 `combat_lab/CONTRACT.md` + `BattleSim.RESOLVE_STAGES`。**DP2 批次已于 2026-07-18 全部收口**（manifest v0 → S1 暴击 → S2 穿甲/抗性 → S3 吸血吸气 → S4a 控制韧性 probe → S4b StatusDef 防御侧语义包 → **S5 boss/one-shot capstone + Pareto 收口硬门，全部落地**），见 §7/§16⑫ 与 combat_lab STATUS/CONTRACT。
> **更名（评审 Low2，2026-07-15）**：本批原名「战斗 L2 机制批次」与 glossary 的 `L0/L1/L2 = 规则 UI 三档` 撞名 → 更名 **Damage Pipeline v2（DP2）**。session 编号（S0-pre / S0 / S1–S5 / P0-A / P0-B / L-背水）沿用不变。旧路径 `docs/design/COMBAT_L2_MECHANICS_DESIGN.md` 留 stub 指针（2026-07-15 归档评审的 17 处相对链接指向它，不回改冻结的评审记录）。

---

## 0. 一句话

给伤害结算加**第二层深度**：在既有 `raw → variance → scale → pincer → floor` 管线里插入 **canonical bp 乘法 fold**（抗性/克制/暴击/增伤/承伤多源叠乘）+ 攻击侧字段（暴击/穿甲/元素）+ 防御侧 StatusDef 语义包（抗性/承伤乘数/反弹/免疫/控制韧性）+ 回流 stage（吸血/吸气）。用"**属性定值加性（不变）+ 伤害 bp 乘性（新增）**"双层，让"配置得当+极值钻研可 one-shot"成立——同时六条已通过断言逐位不变（默认中性可证明 bit-identity）。

---

## 0.5 Build 哲学（顶层约束 · 全 DP2 机制的宪法 · 用户 2026-07-12 定案）

> **威力来自精细搭配，不来自单点。没有免费的强，只有组合出来的强。** 玻璃大炮单挂 = 暴毙；吸血流不配命中/爆发 = 刮痧；传说武学质量出众但单用 ≠ 砍瓜切菜，需讲究搭配、并**根据特定战斗切换预设 set**。这是"研究 build 有乐趣"（项目核心乐趣命题）的可判定形式，凌驾于任何单个机制之上——**每个 P0/S1–S5 机制 session 都受此约束**。

**三条设计律（机制实现时强制遵守）**：

1. **强度必须在 loadout 层被定价，且有可观察反制**（措辞经 codex review Low1 收紧 2026-07-15；原文"每个 Def 内必须成对正负词条"过于机械——战神诀的代价是"开局最弱"、雷神印的代价是 CD/charges，都不是负数词条）。**定价渠道**（任选，须显式）：成对负面词条（玻璃大炮 attack+28 / **defense−10**）｜槽位占用｜qi_cost｜cooldown｜charges_per_battle（PP 预算）｜前置条件（背水→满血不触发 / 攒层需回合 / 元素匹配→错属性归零）｜稀有度/获取难度（world 层）｜matchup（盾系天克吸血）。**可观察反制 = 必须存在至少一个矩阵格，该 build 在其中明显更差**（这才是硬判据；可判定形式见 §15.4 反制格门）。**红线不变：不许出现"无定价的纯增益"**——若一个机制在所有渠道都找不到代价，它就是设计错误。

2. **威力来自跨源乘法交叉，不是单点堆叠**：玻璃大炮(高伤) × 吸血(高伤才回得多) × 暴击(放大) × 元素克制(错属性归零)——四个各有短板的机制**搭对了**才 one-shot。正是 §2 canonical fold 跨源乘性的设计目的（多个 ×1.3 连乘出 ×2–3，每因子都有失效弱格）。**禁止单一 status 内部指数堆叠**（§2.3 同 group 加性 vs 跨 group 乘性）。

3. **LoadoutDef 是可切换的战前决策，不是角色固有属性**：玩家养一套 **build 库**、临阵按 boss 选型（"根据特定战斗切换预设 set"）。落点已就位——`EncounterSetup.sweep_allowed`（build 对路碾压才可扫荡）+ 庙算（战前 N-seed 模拟告诉玩家哪个 set 对这个 boss 达标）把"研究搭配"与"扫荡 farm"缝成闭环：不是配一套通吃，是养 build 库、临阵选型。

**收口硬门（非 nice-to-have）**：断言 **7b（无全局最优模板）** + **build 多样性断言（任一 build 在劣势格 win+escape 比优势格低 ≥20pp）** + **跨 build Pareto 支配检查（§15.4）** 是 DP2 批次的**验收硬门**。一旦出现"某 build 在全部矩阵格都最优" = 设计律被违反，必须回改该机制加弱点，**不许放宽断言**。
> ⚠️ 评审 Blocker1 已证明：7b + "自身劣势格差 ≥20pp" **两条加起来仍不等价于"没有 build 通吃"**（反例：A 两格 100%/80%，自身差 20pp ✓，却每格支配 B 的 70%/30%）。故硬门必须含 Pareto 支配检查，见 §15.4。

**每个机制 session 的验收清单加一条（强制问答）**：*本机制的强度**定价在哪个渠道**？它在**哪个矩阵格**明显更差（可观察反制）？* 答不出 = 违反律 1，退回。

**§0.5 收口台账（各机制 session 回填）**：

| 机制 | 定价通道 | 失效格（可观察反制） | 实测 |
|---|---|---|---|
| **玻璃大炮**（P0-A） | 成对负词条 `defense−10` | 1v6 群殴复利暴毙 | #7 +38.33pp |
| **门派 debuff 套装**（P0-A） | dot 慢 + 不助生存 | 1v1 速杀（dot 来不及） | 靠爆发×AoE dot 乘法才破 tanky 1v2 |
| **L-背水**（血少攻高连续 hp-派生） | **前置条件（满血不触发）**——加成只在低血危险区可用（`_eff_stat("attack")` 叠 `low_hp_attack_ramp` 随缺血线性增长，满血=0/濒死=cap）+ 槽位占用（passive 单槽）+ 只增伤不增存活（纯 attack 项，低血=脆） | **1v多群殴**（低血高攻但低血=脆，被速杀前伤害未兑现 = 玻璃大炮 1v6 的对偶）：实测 1v3 群殴中位 2 回合暴毙、背水 win 0% << 自身 25% 阈值、与朴素同为 0%（+34pp 优势在群殴彻底蒸发） | #7 +33.66pp（1v1 苦战）；跨格 62%(duel)→0%(swarm)=62pp 摆动 ≠ 全局模板。留档 `reports/l_beishui_matrix.md` |
| **控制链**（C9b：先上 debuff → `target_has_status` 引爆） | **时序成本 tempo（条件门自定价）**——引爆技强度来自「先花一手上 debuff」：慢一拍、这一手低输出（洞门指 power 30 << 破风刀 90）、被打断则链断；引爆技**无 debuff 时废/低效**（罩门未开 = ×1.0 打空，条件门把「何时值得引爆」编码成布尔门）+ 双槽占用 + 单体易伤只增伤不增存活 | **群殴分散/速攻局**（慢一拍来不及引爆 = 玻璃大炮/背水群殴弱的爆发向对偶）：实测群殴 1v3 中位 2 回合暴毙、单体易伤（`max_stacks 1`）覆不住分散多敌、认真 win 0% == 朴素 0%（+28pp 优势在群殴归零） | 认真(条件门) 62.0% vs 朴素(无条件门) 33.67% = +28.33pp（耐久 1v1，seed 5000 +29.0pp）；跨格 62%(duel)→0%(swarm)=62pp 摆动 ≠ 全局模板。留档 `reports/c9b_control_chain_matrix.md`。**C9c 正式纳入 §15.4 收口硬门**（archetype=`control_chain`，跨 `pair.dp2.chain_{duel,swarm}`）：build 多样性 +62.00pp（通过）+ 反制格门 swarm 0%<预登记阈值 30%（通过）+ Pareto 支配检查与三角对抗集无共同 pair_id → 不构成/被构成支配（**未撞全局最优红线**）；解「Pareto 参与 vs #8 时序参与」耦合（manifest 加 `rearrange_role` 显式角色门），#8 未被抢槽、identity 逐位不变。留档 `reports/c9c_control_chain_pareto_matrix.md` |

**排期定案（2026-07-12 立，2026-07-15 经 codex review High4 修订）**：**W0/W1 插队到 S1–S5 之前**——COMBAT_DESIGN 风险 1 自定"色块+飘字能否看出打法差异"为**最优先证伪点**，而 W1 正好消费 S0 产出的 `damage_breakdown`（§13）。顺序：`S0-pre → S0 → W0/W1 → manifest v0 → S1–S5`。理由：在一套尚未证明玩家看得懂的系统上继续加 5 棒深度，若观感证伪则返工面更大；且 W0/W1 用现有 naive/control/盾/dot/玻璃大炮案例即可验证，无需等机制齐。

---

## 0.9 外部评审的开口（codex review 2026-07-15 · **已由 S0-pre 全数闭合 2026-07-15**）

> 全文 `reviews/2026-07-15-combat-l2-review/`（评审基线 2685040，结论「有条件接受」：保留 canonical pipeline / 精确中性默认 / 守卫式 RNG / per-unit 抗性 / 吸血基于实伤，但**当时文本不足以作为 S1–S5 的实现合同**）。
> **本节现为闭合台账**：每条注明「闭合定案 / 由哪个 session 实现」。⑪⑫ 属 Medium，**不在 S0-pre 范围**（分别归 S2 与 S4a boss probe，见 §16）。

| # | 开口 | 闭合定案 | 实现落点 |
|---|---|---|---|
| ① | ~~#1 缺 grade gate~~（High1；F2 那轮只补 #2/#5，#1 漏网） | **已修 2026-07-15**：补 `grade=="normal"` + 4 测试（master/legend/control→NA、normal 仍判） | 已落地 |
| ② | **7b + 自身劣势格差 ≠ 无 build 通吃**（Blocker1，§0.5 的真漏洞） | **闭合于 §15**：build 身份落**独立 validation manifest**（用户裁决）· `power_tier`/`archetype` 分轴 · `matrix_role` 显式声明 · `pair_id` 显式配对 · 阈值跑前预登记 · **Pareto 支配检查 + 反制格门**（§15.4） | manifest v0（S1 前）+ Pareto 接线（S5） |
| ③ | **#8 三案例不可能纯内容补齐**（Blocker5） | 已拆 8a(可做)/8b(需无伤 buff action)/8c(需 T3)；#8 rollup 保持 blocked | 已落地 |
| ④ | **S0「行为零变」证据不足**（Blocker2） | **闭合于 §14**：旧/新双跑同 seed corpus，比**稳定事件投影 + 终态 hash + battle 流 cursor** 三件；等价后同 session 删 legacy | S0 |
| ⑤ | **顺位合同漏 `on_hit_taken`**（Blocker2，真：battle_sim L337-368 命中后先触发反应再算 raw） | **闭合于 §2.2**：13 stage 完整合同；**snapshot 裁在 `on_hit_taken` 之后**（现行为如此，放前面即破行为零变） | S0 |
| ⑥ | **字段代数未闭合**（Blocker3） | **闭合于 §10**：11 字段全维定义（存储/identity/范围/叠层/聚合/普攻继承/负数/clamp/stage/trace）；`*_mod_bp` delta 存储；**攻击侧字段双载体（SkillDef+StatusDef）解决普攻继承**；**穿甲 = flat + 先减后除**（用户裁决） | S1（crit）/S2（pen+element）/S3（回流）/S4b（防御侧） |
| ⑦ | **fold 顺序绑在内容 ID 上**（Blocker4，逐步 floor 不满足交换律） | **闭合于 §2.3**：4 个**代码级 fold_group**（resist/crit/conditional_damage/vulnerability），**每 group 恰一因子、group 序 = 代码枚举** → 顺序无关 by construction，与内容 ID 完全解耦；配 checked `mul_bp_floor` + schema 上界 | S0（fold 骨架+上界）/各机制棒填 group |
| ⑧ | **「跨来源」与运行时形状不一致**（High3） | **闭合于 §11**：裁 **source domain ≡ `StatusDef.id`**（同 ID 永远合并）；**不引入 `stack_group`**——其职能由 §2.3 fold_group + per-group 因子 clamp 吸收 | S0（起手重复 ID 守卫）/各机制棒 |
| ⑨ | **`to_hp` ≠ 实际扣血**（High2，真：battle_sim L373 `to_hp=dmg-absorbed`，HP 可扣成负） | **闭合于 §12**：拆 `pre_shield/absorbed/post_shield/hp_loss/overkill`；回流与反弹用 `hp_loss`；**`threat` 沿用 `post_shield` 不动**（护 S0 行为零变）；`to_hp` 保名但标 deprecated | S0（拆分+事件）/S3（吸血消费） |
| ⑩ | **可解释层缺失**（High4） | **闭合于 §13**：纯计算 `DamageResolution` + 稳定 `damage_breakdown`（每 stage：来源 ID/前值/因子/后值/crit/shield/hp_loss/overkill）；**不进 canonical GameState**；W1 只显示贡献最大 2–3 项 | S0（产出）/W1（消费） |
| ⑪ | 元素弱点与情报/庙算可见性合同缺失（Medium1） | **不在 S0-pre 范围** → 归 **S2**（元素内容落地时同批拍）；要点见 §16 | S2 |
| ⑫ | boss/韧性/one-shot 验收未闭环（Medium2） | **不在 S0-pre 范围** → 归 **S4a boss probe**（拆 S4a/S4b 已采纳，见 §7）；要点见 §16 | S4a/S4b/S5 |
| ⑬ | 两条表述收紧（Low） | **① 已闭合**：§0.5 律 1 改「loadout 层定价 + 可观察反制」。**② 已闭合**：本批更名 **Damage Pipeline v2**，文件重命名 + 旧路径留 stub（用户裁决） | 已落地 |

## 0.95 S0-pre 三项用户裁决（2026-07-15）

| 开口 | 选项 | 裁决 | 理由 |
|---|---|---|---|
| ② build 身份 | manifest ／ LoadoutDef 拆轴 ／ 两者都要 | **独立 validation manifest** | 玩法 schema 不动；且**只有 manifest 能同时堵两个洞**——身份混装（`grade` 兼任强度与流派）**与**配对脆弱（`_find_cell` 同坐标取第一个 + 文件名序 → 改文件名即换掉 #4/#5 基线）。拆 LoadoutDef 只解前者。 |
| ⑥ 穿甲 | flat+先减后除 ／ flat+先除后减 ／ bp 比例 | **flat + 先减后除**：`mitig = max(eff_def − pen, 0)`，内伤再 `÷2` | 穿甲对内功招的边际收益**天然减半**（内功本就绕半甲）→ 穿甲**自带失效格 = 内功 build**，直接兑现 §0.5 律 1「可观察反制」。先除后减会让内功+穿甲双重绕甲把 mitig 打到 0 = 无弱点组合（相悖于律 1）；bp 比例多一个取整点且 fold 在 def 尺度，与 §2.1「bp 因子须 fold 在 raw 尺度」的纪律要另行对齐。**pen=0 → 与现管线逐位恒等**。 |
| ⑬② 更名 | 只改称谓 ／ 改名+stub ／ 彻底改名 | **改称谓 + 文件重命名 + stub 指针** | 文件名不再带撞名的 `L2`；旧路径 stub 让 2026-07-15 **归档评审**里的 17 处相对链接不成死链——冻结的评审记录不该被回改。 |

---

## 1. 现状盘点（逐机制 · 今天能否表达 · 核实过 battle_sim.gd）

**当前伤害管线（de-facto，L343-395 逐行核实）**：
```
命中掷骰 hit_bp = BASE_HIT + acc_mod − evasion×100 + 被围惩罚 − 压制惩罚 → clamp[500,9900] → next_int(1,10000)
  命中 → on_hit_taken 被动先发（L355：铁布衫本击必有盾）
  raw = max(power + 攻 − 防(内伤 ÷2), 1)          ← 无穿甲、无元素、无暴击
  dmg = raw × variance/1e4 × SCALE(2000)/1e4       ← sequential fold 已是现有模式
  dmg = dmg × (1e4+pincer)/1e4 → max(dmg,1)         ← 群殴夹击
  护盾吸收 → 扣血 + threat → 死亡/on_kill/on_hp_below → 招式 apply_status/shield
```

| # | 机制 | 今天能否表达 | 落点 |
|---:|---|---|---|
| — | **玻璃大炮心法** | ✅ **已落地 P0-A** | MindlawDef{on_battle_start → apply_status(self, 永久 status{attack:+28, defense:−10})}；`_fire_unit_passive` 效果施于自身（L417-434） |
| — | **血少攻高（近似分档版）** | ✅ **纯内容零机制** | MindlawDef 多档 `on_hp_below(70/40/20)` → 各叠一层背水 status（charges 限触发次数）。**连续 hp-派生版需新语义（§9-3）** |
| — | **门派 debuff：流血/中毒/冻伤/灼烧** | ✅ **已落地 P0-A** | 新 StatusDef{dot}；冻伤 = chill(减速)+dot 复合 |
| 1 | **暴击** | ⚠️ **需管线** | SkillDef/StatusDef 加 `crit_chance_mod_bp`/`crit_mult_mod_bp`（§10）；命中后**守卫**掷骰；`on_crit_dealt` **终于 emit**（现在从不 emit，L385-389 无暴击分支） |
| 2 | **穿甲** | ⚠️ **需管线** | SkillDef/StatusDef `armor_pen_flat`；改 L360 `mitig` 计算（**先减后除**，§0.95） |
| 3 | **属性攻击 + 抗性** | ⚠️ **需管线 + 新 registry** | SkillDef 单值 `element`（默认 neutral，新闭集 registry）；StatusDef `resists{element:bp}`（per-unit，status 挂载）；fold `resist` group |
| 4 | **招式克制** | 〜 **降级为 per-unit 抗性**（§3 论证） | 不做元素矩阵/门派矩阵/招式对；"boss 弱雷"= resist 负 bp 的内容事实 |
| 5 | **吸血吸气（北冥）** | ⚠️ **需管线** | 回流 stage（基数 = **`hp_loss`**，§12 修正 §9-4 的 `to_hp` 口径）；吸气 = 确定性 qi 转移零掷骰 |
| 6 | **转移伤害（乾坤大挪移）** | ⚠️ **需 StatusDef 防御侧包** | `reflect_bp`（v1 只反弹 attacker，不转嫁第三方）；定值直伤终止链 |
| — | **暂时无敌/反弹**（assert3 已递延） | ⚠️ 同上 | StatusDef `immune`（floor 之后独立布尔门，**不能用 ×0 乘数**——会被 MIN_DAMAGE 顶回 1） |
| 7 | **乘法叠加 buff** | ⚠️ **需 canonical fold 契约（S0）** | StatusDef `damage_dealt_mod_bp`/`damage_taken_mod_bp`；跨 group 乘法 fold（§2.3） |

**结论**：门派 debuff 套装 / 玻璃大炮 **已由 P0-A 落地**（喂 #7 通过）；背水近似版仍可纯内容；其余需先立 S0 管线地基。

---

## 2. Canonical 乘法 fold + 结算顺位契约（S0，全批地基）

### 2.1 整数化：sequential fold，禁止先全乘后除

- **禁止先全乘后除**：≥4 个 bp 因子（variance 1.1e4 × scale 2e3 × pincer 2e4 × crit 1.5e4 × buff 1.3e4）分子连乘 ≈ 4e22 > int64(9.2e18) → GDScript **静默回绕无异常**。
- **sequential fold**：每步 `x = x * f / 10000`（floor）；每步经 §2.3 的 checked `mul_bp_floor` 守卫上界。
- **取整吃掉的复发风险（最关键）**：SCALE=2000 缩减后伤害是个位数（~5-30）。乘性因子若 fold 在 scale **之后**：`6 × 1.1 = 6.6 → 6`，buff 被整除吃光——这正是 §8.1 拒绝 bp stat_mods 的同一病灶在管线层复发。**所有内容侧 bp 因子必须 fold 在 raw 尺度（~100-500）、variance/scale 之前**。
- **中性恒等的免费红利**：`x × 10000 / 10000 == x` 整除**精确**成立 → bp 乘性字段默认 10000 = 逐位恒等，新 stage 插入不扰动任何既有断言读数（**可证明 bit-identity**，强于"默认值很小"）。
- **同源加性 vs 跨源乘性**（PoE increased/more 之辨）：同一 status 的 stacks 内部**加性**合成（封顶靠 max_stacks，同 zhanyi +12×6 先例）；**跨 fold_group 才乘法**。⚠️ 措辞较原稿收紧：**不是"跨 status 就乘"**——同 group 的不同 status 也是加性（§2.3），否则内容作者复制改名 status 即白嫖乘区（评审 High3 的 `stack_group` 担忧）。

### 2.2 结算顺位契约（一行钉死，对标决策顺位契约）· **闭合开口 ⑤**

```
S1  命中掷骰           hit_bp = BASE_HIT + acc_mod − evasion×100 + 被围 − 压制 → clamp[500,9900] → next_int(1,10000)
S2  [命中] on_hit_taken    受击方被动反应（可起盾/施 status；其 effect chance 在此消费 battle 流）
S3  **冻结本击 modifier snapshot**   ← 此后本击内只读 snapshot，不再重读 state
S4  守卫 crit roll         crit_chance_bp>0 且 <10000 才 next_int（0→false 不掷 / 10000→true 不掷）
S5  raw                    mitig = max(eff_def − armor_pen, 0)；内伤 mitig /= 2；raw = max(power + eff_atk − mitig, 1)
S6  fold（raw 尺度）       resist → crit → conditional_damage → vulnerability（各 group 恰一因子，mul_bp_floor）
S7  variance → 全局 SCALE → 群殴 pincer → MIN_DAMAGE(floor)
S8  **DamageResolution**   ← 纯计算终点：此前**零 state 写入**
S9  immune 门 → 护盾吸收 → hp_loss/overkill 落账 + threat
S10 回流                   lifesteal(基数 hp_loss) / qi_steal(基数 qi_loss)
S11 非递归副伤害           reflect(基数 hp_loss) → 走 attacker 侧 immune/护盾，不再 reflect、不发 on_kill
S12 统一死亡判定           death / on_kill / on_hp_below（含副伤害致死）
S13 招式非伤害效果         apply/remove_status/shield（施加前查 `_ualive`）
```
落 combat_lab/CLAUDE.md + CONTRACT，每 stage 命名锚点 + 结构断言。**S0 = 把现有 L343-395 顺序原样固化成命名 stage + 契约行 + 结构断言，行为零变**——收口判据 = §14 双跑等价（**不是**六断言逐位不变，见 §14 为什么不够）。

**三条顺位裁决（本次新定，闭合评审 Blocker2）**：

1. **snapshot 裁在 `on_hit_taken` 之后（S3 在 S2 之后）**。现行代码 L360 就是在 on_hit_taken 触发**之后**才读 defense——铁布衫本击起的盾/属性对本击生效。snapshot 若放到 S2 前，`on_hit_taken` 施加的抗性/承伤/属性将不影响本击 → **行为改变，破 S0 硬门**。评审只指出"前后会改结果"，本设计裁**之后**（= 保持现行语义）。
2. **snapshot 冻结什么**：attacker 的 `eff_attack`/crit/pen/element/lifesteal/qi_steal/dealt；defender 的 `eff_defense`/resists/taken/immune/reflect。冻结后 S4–S13 全部只读 snapshot。
3. **为什么必须冻结（不只是为了整洁）**：S9 扣血后，S10/S11 若重读 state 会读到**已扣血的 hp** → **L-背水**（hp 派生攻击，§9-3）会在本击内自我放大（吸血基数、反弹基数被同一击的掉血抬高）。冻结掐死这条自反馈；且这是 `DamageResolution` 成为纯函数（§13）的前提。

**S12 位置的行为零变论证**：现行 L385 在扣血后立刻判死+on_kill，L392 才施加 status。新契约 S12(死亡) → S13(效果) 顺序相同；S10/S11 在无吸血/反弹内容时**恒空** → S0 落地时 S12 等价于现 L385。✓

**顺序是流派宪法（三个数值例，前两个存废级）**：
- ① 乘性 buff 在 scale 前 vs 后：raw=30 + 三个 ×1.1 → 前=7、后=6（+0%）——放错侧整个乘法流派被取整静默无效化。
- ② 回流基数 = dmg vs 实伤：敌挂铁布衫（on_hit_taken 起盾**先于**伤害），dmg 60 盾吸 50 → 按 dmg 回 18、按实伤回 3（**6 倍差**）。§12 进一步把"实伤"精确到 `hp_loss`（非 `to_hp`）。
- ③ 穿甲与内伤÷2 先后：def 30 穿甲 10 → 先除后减 mitig=5、**先减后除 mitig=10**（2 倍减免差）→ **裁定先减后除**（§0.95）。

### 2.3 fold_group：顺序无关 by construction · **闭合开口 ⑦**

**问题**：评审 Blocker4 证明逐步 floor 不满足交换律——`raw=109`，`×1.1 后 ×1.3 → 30`，`×1.3 后 ×1.1 → 31`。原稿"同 stage 内按 status_id 升序 fold"把**取整结果绑死在内容命名上**：改个 status ID、或加一个排序更靠前的等价 ID，伤害就变了。

**定案：4 个代码级 fold_group，每 group 恰产一个因子，group 序 = 代码枚举**（**不是**内容 ID、显示名或文件名）：

| 序 | fold_group | 因子公式 | 因子 clamp | 来源字段 |
|---:|---|---|---|---|
| 1 | `resist` | `10000 − Σ resist_bp[skill.element]` | `[0, 30000]` | StatusDef.resists |
| 2 | `crit` | 未暴击 → `10000`；暴击 → `CRIT_BASE_MULT_BP(15000) + Σ crit_mult_mod_bp` | `[10000, 100000]` | SkillDef/StatusDef |
| 3 | `conditional_damage` | `10000 + Σ damage_dealt_mod_bp` | `[0, 30000]` | SkillDef/StatusDef |
| 4 | `vulnerability` | `10000 + Σ damage_taken_mod_bp` | `[0, 30000]` | StatusDef |

- **组内加性、跨组乘性**：同 group 的所有来源（跨 status、跨 skill）**delta 求和**成单一因子；只有跨 group 才 `mul_bp_floor`。
- **顺序无关性证明**：每 group 恰一因子 + group 序为代码常量 → fold 序列完全由代码决定，与内容集无关。评审反例不可复现：`+1000` 与 `+3000` 若同 group → 加成 `×1.4`（唯一结果）；若跨 group → 序由枚举钉死。**改名/复制/新增内容文件不改乘区数量与顺序**。
- **per-group clamp 吸收 `stack_group`**：评审建议加 `stack_group` 防"复制改名换乘区"。本设计**不加该字段**——组内加性已使复制改名无法新增乘区，per-group 因子上下界进一步给每组封顶。**这不违反 §4「不 cap 玩家伤害」**：跨 group 乘积仍无上限（4 组各 ×3 → ×81），封的是**单组**内容堆叠，正是律 2「跨源乘法交叉」想要的形状。
- **checked `mul_bp_floor(x, f_bp)`**：守卫 `|x| ≤ X_MAX(1e9)` 且 `0 ≤ f_bp ≤ F_MAX(1e6)` → `|x·f_bp| ≤ 1e15 < int64(9.2e18)`；越界 → `push_error` + 夹取（fail-loud）。评审 Blocker4 后半段正确：逐项除法只避免"总乘积溢出"，**不避免单步 `x*f` 溢出**，而 Stats/power/stat_mods/max_stacks 现均无上界。
- **配套 schema 上界**（S0 实现清单）：`Stats` 各维 ≤ 10000 · `SkillDef.power` ≤ 10000 · `StatusDef.stat_mods` 单值 `|v| ≤ 10000` · `max_stacks` ≤ 100 · 各 `*_mod_bp` 单值 ≤ 100000。**现有内容全在界内 → 加界 = 行为零变**（drift 门同步）。

---

## 3. 各机制的 schema 落点（关键约束：combat session 不改 core）

- **防御侧 → StatusDef 新字段**（门派护体功/披风/庙算 buff = 永久 status，经 `character.statuses` 备战通道落位，同 status.tiaoxi 先例）。**零 unit state 形状改动 → 不触发 StateHash 复冻**；且免疫/克制/承伤/反弹收敛进同一 StatusDef 机制族，一次 schema bump 打包摊薄 drift 门成本。
  - `resists: {element: bp}` 默认空 · `damage_taken_mod_bp` 默认 0 · `reflect_bp` 默认 0 · `immune: bool` 默认 false · `control_toughness`（韧性/免疫窗，形态见 §9-5）
- **攻击侧 → SkillDef 新字段**：`element`（默认 neutral，值域 = 新建**第 4 个闭集 registry** `data/registries/element_registry.json`，token 复用 combat 域已登记 6 元素词，接 R5 lint；三分离词库不合并，CONTRACT 加一行）· `crit_chance_mod_bp`/`crit_mult_mod_bp`（默认 0）· `armor_pen_flat`（默认 0）· `lifesteal_bp`/`qi_steal_bp`（默认 0）· `damage_dealt_mod_bp`（默认 0）
- **⚠️ 攻击侧字段是双载体**（**本次修正，闭合评审 Blocker3 的普攻继承洞**）：`crit_* / armor_pen_flat / lifesteal_bp / qi_steal_bp / damage_dealt_mod_bp` **同时落 SkillDef 与 StatusDef**。普攻 `skill == null`（battle_sim L358）→ skill 侧取中性，**status 侧照常生效** → 普攻自然继承 build 授予的暴击/吸血。这正是 §9-1「暴击来源 = build 授予（心法/status 给）」的必要条件；只放 SkillDef 会让"会心是修出来的"在普攻上失效。
- **克制不做矩阵/门派/招式对**：per-unit resists 把克制从"全局法则"降为"这个 boss 弱雷"的内容事实（Elden Ring per-enemy negations 形状）；弱点 = 负 bp = one-shot 钻研的钥匙。

---

## 4. one-shot / boss / 控制韧性（张力裁决）

- **不 cap 玩家伤害**（学 Elden Ring，cap 消灭钻研乐趣）；boss 侧三件套 = `resists`（可为负=弱点）+ 大 HP + flat 减免（**flat 减免的 schema 落点与顺位归 S4b 拍**，评审 Medium2 指出 §3 无此字段——见 §16）。
- **one-shot 与断言不冲突**（grade gate 四次实证）：one-shot build 归 master/legend `power_tier` → normal 格结构免疫；#7（同遭遇对比）反而更易通过。真正威胁 = **7b 无全局最优模板 / build 多样性弱格 ≥20pp / Pareto 支配**——解法不是 cap，而是把 one-shot 组件**条件化**（元素匹配弱点/背水前置/攒层需回合）→ 使其有结构性弱格（秒 6 敌中 1 个不解 pin，群殴格照样崩）。
- **代价的 schema 表达**（今天能表达一半）：玻璃大炮=纯内容成对 stat_mods；战斗内代价旋钮已有 4 个（qi_cost/cooldown/charges_per_battle(PP 预算天生是被动乘法流的隐性 nerf)/自 debuff status）；获取难度归 world 层，combat 只认最终 def。
- **⚠️ 更迫切的平凡化威胁是控制不是伤害**：现有 `leishen_yin`（100% AoE stun、dur3≥CD2 近永封）对任何无免疫单位是完封 → **boss 无 action_gate 免疫/韧性则不需任何暴击就被平凡化**。STATUS_EFFECTS §8.3 递延的"硬抗性等数据说话"——**boss 内容就是那个时刻，控制韧性是 boss session 的硬前置，必须排在 boss 之前**。评审 Medium2 补充：`leishen_yin` 已是全局支配候选，**只给 boss 韧性不够**（普通格仍被支配）→ 它必须进 Pareto 对抗集（§15.4）。

---

## 5. 断言不变性铁则（新机制落地纪律）

1. **默认精确恒等**（非近似很小）：bp 乘性 group 因子默认 10000（可证 bit-identity）、`*_mod_bp` delta 默认 0、定值 0、开关 false、element neutral、resists 空。
2. **⚠️ 新掷骰点必须条件守卫（最隐蔽的断言杀手）**：即使 crit_bp=0 从不暴击，只要无条件 `rs.next_int()` 就消费了 battle 流一格 → 之后**所有**掷骰全体偏移 → 六断言读数全崩（这是 RNG 流扰动，任何默认值都救不了）。实现必须 `if crit_bp > 0:` 才掷骰；契约写明"参数中性默认时禁止消费 battle 流"（呼应 memory 里 degenerate randi_range 教训）。**概率端点全域约定**见 §10.3。
3. **新内容 = 新载体格**（power_tier/objective/拓扑与既有载体不重叠；`matrix_role` 显式声明，§15.2）。
4. **每机制 session 收口跑 --matrix + 对六断言逐位 diff**——固化为验收产物（diff 入 reports/）。
5. 给既有 skill/mindlaw 文件加新字段**必须取中性值**，差异化只进新内容文件（断言 #5 给三旧招加 target_rules_allowed 零行为变的先例）。
6. **§0.5 build 哲学收口问答**：每机制 session 交付须回答"内生弱点是什么 / 在哪个矩阵格失效"——答不出 = 违反设计律 1，退回加弱点。7b + build 多样性 + Pareto 支配是硬门，不许为让 build 通吃而放宽。
7. **（新）新增可解释字段不进 canonical state、不进等价投影**：`damage_breakdown`/`hp_loss`/`overkill` 只在 `BattleReport.events`，不进 `GameState`（否则 StateHash 被 trace 污染 + 存档膨胀），且不入 §14 双跑投影（它们是新增解释层，不是行为变化）。

---

## 6. 四个既有管线雷区（新机制会踩）

1. **on_hit_taken 先于伤害**（L355）：铁布衫每次伤害落地前起盾 → 凡"按实伤计"的新机制（吸血/转移/暴击统计）被盾系心法系统性压制（特性非 bug，设计数值时须知）。**已升格为契约 S2/S3**（§2.2）。
2. **招式效果不查目标存活**（L392-394）：对尸体 apply_status 现无害，但吸血/转移若做成 effect 型会有"从尸体溢杀回血""转移源已死还转吗"语义题 → 契约 S13 明写效果施加前查 `_ualive`。
3. **MIN_DAMAGE=1 与 ×0 互斥**（L368）：无敌/100% 转移不能用乘数（被 floor 顶回 1），必须 floor 之后独立门（契约 S9）。**推论**：`resist_bp = 10000`（100% 抗性）→ resist 因子 0 → 伤害仍被 floor 顶回 1 → **100% 抗性 ≠ 免疫**（回答评审"100% 抗性与 immune 的边界"）。
4. **dot 无凶手归因不发 on_kill**（L186）：转移/反弹致死沿用（防反弹流白嫖 on_kill 雪球心法）；未来做"毒杀算击杀"的血刀门/毒门 build 要先补归因（跨机制待拍板项）。

---

## 7. Session 切分（依赖图 + 顺序）

| 棒 | 内容 | 依赖 | 喂什么 |
|---|---|---|---|
| **S0-pre ✅**（2026-07-15 落地） | 闭合评审开口 ②④⑤⑥⑦⑧⑨⑩⑬（本文 §0.95/§2.2/§2.3/§10–§15）；三项用户裁决（manifest / flat+先减后除 / 更名+stub）。**设计 session，零实现** | 无 | S0 的实现合同 |
| **S0 ✅**（2026-07-16 落地） | 结算顺位契约（§2.2 13 stage）+ canonical fold 骨架（§2.3）+ `DamageResolution`/`damage_breakdown`（§13）+ `hp_loss/overkill` 拆分（§12）+ schema 上界 + **双跑等价证明**（§14）。**行为零变，832 场三件全同 PASS**（`reports/s0_equivalence.md`） | S0-pre | 一切乘性机制的地基 + W1 的可解释素材 |
| **P0-A ✅**（2026-07-14 落地） | **纯内容组**：门派 debuff 套装 + 玻璃大炮心法 → **断言 #7 通过（认真 53.66% vs 朴素 15.33% = +38.33pp）**。**§0.5 收口问答**：玻璃大炮弱点=defense−10 失效格 1v6（群殴复利）/ debuff 弱点=dot 慢+不助生存失效格 1v1 速杀 / 跨源=爆发×AoE dot 才破 tanky 1v2。**校准发现**：胜负杠杆=杀速→行动经济（power≈90 主导 raw 使高防近无差）。留档 `reports/p0_config_matrix.md` | 无（零机制） | **断言债 #7** → 6/9 到 7/9 |
| **W0/W1** | skeleton + 最简可视化（**插队在 S1–S5 前**，见 §0.5 排期定案）。W1 消费 S0 的 `damage_breakdown` | S0 | 风险 1 证伪点：玩家看不看得懂 |
| **manifest v0** | validation manifest（§15）：build 身份/`matrix_role`/`pair_id`/阈值预登记 + linter R7 配对同构 + 分析层改读 manifest。**迁移硬门 = 八格读数逐位不变** | 无（可与 W0/W1 并行） | 堵配对脆弱；**S1 起每棒都新增 A/B 变体，越晚接入回填越贵** |
| **P0-B** | 断言 #8a 槽序/资源曲线（#8b 需无伤 buff action / #8c 需 T3，保持 blocked） | 无（零机制） | **断言债 #8a** |
| **L-背水**（独立小机制） | 血少攻高连续版：`_eff_stat("attack")` 叠加 hp 派生项（曲线公式实现期定） | 无（不需 S0） | 背水 build，反哺 #7 |
| S1 | 暴击（crit 字段 + 守卫掷骰 + `on_crit_dealt` emit） | S0 | on_crit 心法内容 → 反哺 #7 |
| S2 | 穿甲 + 属性/抗性（element registry + resists + R5 lint）+ **情报/庙算可见性合同**（评审 ⑪） | S0（与 S1 可换序） | 元素 build/boss 弱点 |
| S3 | 吸血/吸气（回流 stage，基数 = `hp_loss`，§12） | S0 | 北冥/续航 build |
| **S4a**（**评审 Medium2 采纳新拆**） | **boss probe**：同一 fixture 比较控制韧性三形态（连续递减/免疫窗/韧性条），**不作为正式玩家内容** | S0 | 打破 S4↔S5 验证循环 |
| S4b | StatusDef 防御侧包：承伤乘数/反弹/免疫/**控制韧性定案** + flat reduction 落点与顺位 | S4a | boss 硬前置 |
| **S5 ✅**（2026-07-18 落地） | boss/one-shot capstone：boss(resists+韧性+大HP) + legend 乘法 one-shot + **Pareto 支配检查 + 反制格门接线**（§15.4）。**§9-6 拍板**：`power_tier=legend` 走 manifest（不改 `LoadoutDef.grade`）。Pareto 对抗集 B = `chen_yu.control`(control)/`chen_yu.legend`(momentum)/新 `chen_yu.oneshot`(elemental)，匹配格 C = boss 格(1v1 弱点+韧性)×swarm 格(1v3 无弱点)——**build 多样性/Pareto 支配/反制格门三项全部通过**（跨格差 81–98pp，留档 `reports/s5_pareto_matrix.md`）。零新增 schema 字段（全复用 S1–S4b）；新 `SimAnalysis._evaluate_pareto` 系列 | S1–S4b, manifest v0 | one-shot 弱格 ≥20pp 验证——**已达成** |
| 尾（可选） | 转嫁第三方 / 克制矩阵（per-unit 不够用再议）/ threat 口径复议（§12） | — | — |

**排序依据**：①观感证伪点最优先（W0/W1 插队）；②乘法地基先于一切乘性字段；③manifest 先于 S1 的 A/B 洪水；④控制韧性先于 boss，且 probe 先于定案（破循环）；⑤同类 schema 一次 bump 打包；⑥与 STATUS 递延清单严格对齐（无敌/反弹→S4b；多次攻击/势不在本批）。

---

## 8. 明确排除在本批之外（各归后续/冻结）

一回合多次攻击（决策顺位契约级改动，STATUS 已递延）· 势/momentum（T3 冻结）· 转嫁第三方（TargetRules 拖进结算层，队友被转嫁打死=差评生成器）· 招式 tag 克制对（用 T2 条件槽在决策层表达，不进伤害管线）· `stack_group` 字段（职能由 §2.3 fold_group + per-group clamp 吸收）。

---

## 9. 决策清单（**已拍板 2026-07-12**；S0-pre 补注 2026-07-15）

1. **暴击来源 = build 授予**（用户选）。心法/招式/status 给 `crit_chance_mod_bp`，"会心是修出来的"。默认全员 0 → 掷骰**必须条件守卫**（§5-2）→ RNG 流零扰动、六断言逐位不变。`on_crit_dealt`（3 个月未 emit）终于成为 build 钩子。属性派生弃（无条件掷骰破 RNG 流 + 期望伤害改变要全局重校）。**S0-pre 补**：字段须**双载体**（SkillDef+StatusDef）否则普攻继承不了 build 暴击（§3）。
2. **克制/抗性 = per-unit resists 向量**（强推荐采纳）。status 挂载，默认空 = bit-identity；弱点 = 负 bp = one-shot 钥匙。元素矩阵弃。攻击侧 SkillDef 加单值 `element`（新第 4 闭集 registry）。
3. **血少攻高 = 连续 hp-派生版**（用户选，**非分档近似**）。`eff_attack += f(missing_hp)`，平滑曲线。**代价：需新"hp-派生属性"语义**（曲线公式为实现期子决策：线性 vs 分段，定值加性以合 §8.1）。从 P0 移出、独立小机制 session（**L-背水**）。**S0-pre 补**：正因它存在，§2.2 的 modifier snapshot（S3）成为硬要求——否则同一击内扣血会自我放大攻击力。**✅ 已落地 L-背水**：新 `StatusDef.low_hp_attack_ramp`（int，identity 0，**单载体**）；`BattleSim._eff_stat("attack")` 处叠加纯函数 `low_hp_attack_ramp_bonus(hp,hp_max,cap)=cap*missing_hp/hp_max`（**线性、单次整除 floor、无超越函数** = 定值加性合 §8.1，满血=0/濒死=cap）；`mindlaw.beishui_jue` on_battle_start 施 `status.beishui`(cap=60，provisional) 开启（同玻璃大炮 self-buff 惯例，但连续非一次性）。snapshot 在 S3 读一次 → 同击不自我放大、跨回合累进。定价/失效格见 §0.5 台账。
4. **吸血/吸气基数 = 实伤**（用户选，推荐）。**S0-pre 修正口径**：原文写 `to_hp`，但 `to_hp = dmg − absorbed` **不是实际扣血**（评审 High2 属实）→ 基数改为 **`hp_loss`**（§12）。盾系/铁布衫敌吸血近归零 = "肉盾克吸血流"的 build 克制关系不变。
5. **控制韧性形态**（**递延至 S4a boss probe → S4b 定案**，boss 硬前置）：连续递减 / 免疫窗（UO PP 式）/ 韧性条 三选一，等 probe 数据说话再定。
6. **grade=legend 是否独立分格**（**递延至 S5 boss capstone**）。**S0-pre 补**：`power_tier` 轴已在 manifest 预留 `legend` 取值（§15.2），拆分时无需再改形状。
7. **下一步 = 先 P0 纯内容补 #7/#8**（用户选，推荐）→ **P0-A 已落地**（#7 通过）；#8 拆 8a/8b/8c（评审 Blocker5）。

---

## 10. Modifier 字段代数表（S0-pre 定案 · **闭合开口 ⑥**）

> 评审 Blocker3：现设计"没有一张完整字段代数表，多个位置互相冲突"（`10000` 与 per-stack delta 混用、普攻继承缺口、抗性边界未定义、穿甲顺序未裁决）。**本节是 S1–S4b 任何 schema bump 的前置合同**。

### 10.1 通用律（适用全部 `*_mod_bp` 字段，避免逐字段重复）

- **存储 = delta，identity = 0**（不是 factor 10000）。运行时才构造 factor：`f_bp = 10000 + Σdelta`。这消除评审指出的歧义——"存 11000 时 `m` 究竟是 11000 还是 1000"不再可问，**存的永远是增量**。
- **同一 status 内叠层**：`stack_scaling == linear` → `m × stacks`（封顶靠 `max_stacks`）；`none` → `m`。与 ST1 `stat_mods` 惯例一致，不新增叠层语义。
- **跨 status 聚合**：同 fold_group **加性求和**（§2.3）。
- **双源相加（普攻继承）**：有效值 = `skill.<field>`（本招固有；`skill == null` 普攻 → 中性）+ `Σ attacker/defender 身上 status 的 <field>`（build 授予；**普攻同样继承**）。
- **负数语义**：`*_mod_bp` 可负（削弱/易伤反向）；`resist_bp` 负 = 弱点（增伤）。非负字段（lifesteal/qi_steal/reflect/crit_chance）负值 = **schema reject**（fail-loud）。
- **clamp-or-reject 之分**：**单条内容值超 schema 上界 → reject**（loader fail-loud，防溢出 §2.3）；**聚合后的 group 因子超界 → clamp**（内容组合是玩家自由，不该因搭配而崩）。
- **trace**：每 fold_group 在 `damage_breakdown` 产恰一条 stage 记录（§13）。

### 10.2 字段表

| 字段 | 载体 | 存储 | identity | 单值范围（schema） | stage | fold_group |
|---|---|---|---:|---|---|---|
| `crit_chance_mod_bp` | SkillDef + StatusDef | delta | 0 | `[0, 10000]` | S4 守卫 crit roll | —（概率，非因子） |
| `crit_mult_mod_bp` | SkillDef + StatusDef | delta | 0 | `[−10000, 100000]` | S6 | `crit` |
| `armor_pen_flat` | SkillDef + StatusDef | flat int | 0 | `[0, 10000]` | S5（减防） | —（非 bp 因子） |
| `element` | SkillDef | 单值枚举 | `neutral` | registry 闭集 | S6（决定 resist 查表） | — |
| `resists{element}` | StatusDef | signed delta | 0 | `[−10000, 10000]` | S6 | `resist` |
| `damage_dealt_mod_bp` | SkillDef + StatusDef | delta | 0 | `[−10000, 100000]` | S6 | `conditional_damage` |
| `damage_taken_mod_bp` | StatusDef | delta | 0 | `[−10000, 100000]` | S6 | `vulnerability` |
| `lifesteal_bp` | SkillDef + StatusDef | 非负 bp | 0 | `[0, 10000]` | S10 | — |
| `qi_steal_bp` | SkillDef + StatusDef | 非负 bp | 0 | `[0, 10000]` | S10 | — |
| `reflect_bp` | StatusDef | 非负 bp | 0 | `[0, 10000]` | S11 | — |
| `immune` | StatusDef | bool | `false` | — | S9（floor 后独立门） | — |

### 10.3 逐字段特例（通用律之外）

- **`crit_chance_mod_bp`**：Σ 后 clamp `[0, 10000]`。**端点约定（全域）**：`0` → 不掷骰、false；`1..9999` → 恰掷一次；`10000` → 不掷骰、true。**这已是 de-facto 惯例**——`_apply_one_effect` 的 `if chance < BP_MAX:`（L444）对 `chance == 10000` 就不掷，seed 内容里 8 处 `chance: 10000` 全走该路径。**下端点补齐**：现 `chance == 0` 会掷一次且必失败（白耗一格 battle 流）→ **linter 新规则禁 `effect.chance == 0`**（现内容无一处为 0，**加规则 = 行为零变**），使端点约定全域一致而无需代码特判。
- **`crit_mult_mod_bp`**：未暴击 → `crit` group 因子 = `10000`（**完全惰性**，逐位恒等）。暴击 → `f = CRIT_BASE_MULT_BP(15000) + Σdelta`，clamp `[10000, 100000]`（下界 10000 = 暴击永不减伤）。
- **`armor_pen_flat`**：Σ 后 clamp `≥ 0`；**顺位 = 先减后除**（§0.95 用户裁决）：`mitig = max(eff_def − pen, 0)`，若内伤再 `mitig /= 2`。**超防不转额外伤害**（封底 0）——"穿透溢出转伤害"是无定价的纯增益，违反律 1，拒。`pen = 0` → 与现管线逐位恒等。
- **`resists{element}`**：因子 `= 10000 − Σresist_bp[skill.element]`，group clamp `[0, 30000]`（即 ×0 到 ×3；正抗性减伤、负抗性 = 弱点增伤，最高 ×3）。`neutral` 元素亦可被抗（内容自由）。**`resist_bp = 10000` → 因子 0 → 伤害仍被 MIN_DAMAGE 顶回 1**：100% 抗性 ≠ 免疫，免疫必须走 `immune` 门（§6-3）。
- **`damage_dealt/taken_mod_bp`**：group 因子 clamp `[0, 30000]`。
- **`lifesteal_bp`**：**基数 = `hp_loss`**（§12）；**AoE 逐目标分别结算，不汇总**（每个 defender 各自 `hp_loss × Σlifesteal_bp / 10000`）；回血 clamp 到 `hp_max`；Σ clamp `[0, 10000]`。`hp_loss == 0`（盾全吸/打尸体）→ 零回流、**零掷骰**。
- **`qi_steal_bp`**：基数 = **实际 qi 损失** `qi_loss = min(target_qi, drain)`；attacker 得 `qi_loss × bp / 10000` 并 clamp 到 `qi_max`；目标 0 qi → 零转移零掷骰。**确定性，无掷骰**（§9-4 北冥吸气）。
- **`reflect_bp`**：基数 = 本击对 defender 的 `hp_loss`；反弹伤害 = **定值直伤**（不再走 fold/variance/scale）→ 走 **attacker 侧的 `immune` 门与护盾**（否则免疫形同虚设），但**不再触发 reflect**（非递归终止）、**不发 `on_kill`**（沿用 dot 无凶手归因先例 §6-4，防反弹流白嫖雪球心法）。反弹致死照常进 S12 统一死亡判定（含同归于尽）。
- **`immune`**：floor **之后**独立布尔门 → 主伤害与副伤害均归零，emit `damage_immune` 事件。**范围裁决：`immune` 只挡伤害，不挡命中判定、不挡 status 施加**——挡控制是 `control_toughness` 的职责（S4b），两者不合并（否则一个布尔字段兼任"无敌"与"免控"= 万能字段，违反闭集纪律）。

---

## 11. Source domain 裁决（**闭合开口 ⑧**）

**问题**（评审 High3，属实）：core `StatusEffect` 带 `source` 字段，但 `battle_assembler._status_maps`（L154-167）投影为「成员 id 数组 + 平行标量子 dict」时**丢弃 source**，运行时 `_apply_status_instance` 按 `status_id` 合并 → §2.1 的"同源加性/跨源乘性"里 **source 没有唯一含义**。

**裁决：source domain ≡ `StatusDef.id`**（同 ID 永远合并；不引入实例级 source）。

- **理由**：① 与运行时现状一致（本就按 status_id 合并），零改动；② 不动 runtime state 形状 → **不触发 StateHash 复冻**（实例 source 方案要给子 dict 键加 source 段，复冻 + 全 golden 重录）；③ 与 ST2 定案的「平行标量子 dict」编码天然契合（core Reducer 只收标量叶）；④ combat session 不改 core（硬约束）。
- **"跨源乘性"的正确表述**：source **不是**乘区划分依据——**fold_group 才是**（§2.3）。两件装备给同一 status ID → 合并（加性）；给同 group 的两个不同 ID → 仍加性；只有**跨 group** 才乘。这比原稿的"跨 status 即乘"更严，且正好堵死评审担心的"复制改名换乘区"。
- **代价与补偿**：`character.statuses` 起手 buff 若含**重复 status_id**，现 `_status_maps` 会把 id **append 两次**（成员数组重复）而 duration/stacks 被后者覆盖 = 静默不一致。→ **S0 补守卫**：assembler 遇重复起手 ID → `push_error` fail-loud（现 seed 内容无重复 → **行为零变**）。
- **不加 `stack_group`**（评审建议）：其职能已由 fold_group 组内加性 + per-group 因子 clamp 吸收（§2.3）。少一个字段 = 少一道 drift 门。

---

## 12. `hp_loss` / `overkill` 拆分（**闭合开口 ⑨**）

**问题**（评审 High2，属实）：`to_hp = dmg − absorbed`（L373）后直接 `add hp −to_hp`，HP 可扣成负 → 剩 5 血挨 100 伤时 `to_hp = 100`，30% 吸血按它回 **30 而非 1**（溢杀吸血）。

**定案（S0 拆分，S3 消费）**：

```
pre_shield   = dmg                                   # S7 floor 后的伤害
absorbed     = min(shield, pre_shield)
post_shield  = pre_shield − absorbed                 # ← 现 `to_hp` 的值，语义 = 过盾伤害
hp_loss      = min(post_shield, max(hp_before, 0))   # ← 真实扣血
overkill     = post_shield − hp_loss
```

- **谁用 `hp_loss`**：吸血（§10.3）· 反弹基数 · 实伤统计 · W1 的"这一下实际掉多少血"。
- **谁**不**用**：`threat_from` **沿用 `post_shield` 不动**（= 现值）。**理由**：改口径会改 `threat_from` 的落账值 → 终态 hash 变 → **破 S0 行为零变硬门**；而 overkill 抬高的只是**已死单位**身上的 threat（对目标选择无意义）。threat 口径复议记入 §7 尾（可选）。
- **旧 `to_hp` 字段**：`to_hp == post_shield`，**保留字段名但标 deprecated**，文档明确"它不是实际扣血"。保名的硬理由：§14 的稳定事件投影用**旧字段集**比较，改名/删名会让等价证明失去可比基线。新增 `hp_loss`/`overkill` 字段**不入投影**（铁则 7）。
- **`qi_steal` 同理**：`qi_loss = min(target_qi, drain)`，双侧 clamp（§10.3）。

---

## 13. `DamageResolution` + `damage_breakdown`（**闭合开口 ⑩**）

**问题**（评审 High4）：现 damage event 只有 `amount/absorbed/to_hp/dmg_type/pincer_bp`（L382）。加入 crit/resist/dealt/taken/reflect 后，玩家与调参者都无法回答"**为什么这一下是 1 / 是 300**"。而这正是 W1 的验收命题（COMBAT_DESIGN 风险 1）与"每场败仗自动指出 1-3 个可调整原因"（第七条体验级验收）的依赖。

**`DamageResolution`（S8）= 纯计算产物，此前零 state 写入**：

```
DamageResolution {
  hit: bool, hit_bp: int, roll: int,
  crit: bool, crit_roll: int, crit_mult_bp: int,
  raw: int,
  stages: [ {stage, source_id, before, factor_bp, after} ... ],   # ← damage_breakdown
  pre_shield, absorbed, post_shield, hp_loss, overkill: int,
  lifesteal: int, qi_transfer: int, reflected: int,
  death_candidates: [uid],
}
```
→ **单次 commit**：`state deltas + ordered events`。纯函数边界（输入 = snapshot + rolls，输出 = Resolution）让"可单测 / 可对拍 / 可解释"变成同一件事。

**`damage_breakdown` = `stages[]`**：
- 每 stage 一条 `{stage, source_id, before, factor_bp, after}`。`source_id` = **内容 ID 或常量锚点**：`status.poyao` / `skill.fist.leishen_yin` / `mob.pincer` / `const.variance` / `const.scale`。
- 覆盖 S5–S7 全部步骤（含 variance/scale/pincer 这些非内容因子）→ "为什么是 1"可读到底。
- **贡献度排序（W1 消费）**：`|after − before|` 降序取 top 2–3。
- **不进 canonical GameState**（铁则 7）——否则 StateHash 被 trace 污染、存档膨胀。只在 `BattleReport.events`。
- **零体积回归**：`sim_runner` 默认精简逐场记录（不含 events），`--keep-events/--full` 才落盘 → breakdown 对现有 `reports/raw/` 体积**零影响**。

---

## 14. 双跑等价证明协议（**闭合开口 ④** · S0 收口硬门）

**为什么"六断言逐位不变"不够**（评审 Blocker2，属实）：
- 六断言是**统计聚合** —— 两个不同事件序列可以给出相同胜率；
- 现有 determinism 抽检（不变量①）只是**同一版本二跑**比 `final_state_hash` —— 重构后**稳定地得到另一个结果**照样通过；
- `final_state` 也**证明不了没多消耗一格 RNG**（多掷一次但终态巧合相同，完全可能）。

**协议**：

1. **corpus**：`data/encounters/` 全部 scenario × 固定 seed window `1..64`。（**S0 落地实测 13 个 scenario → 832 场**；原文「现 12 个 → 768 场」写于 P0-A 补 `skirmish_config_{naive,serious}` 之前，口径以「全部 scenario」为准。）
2. **双路径**：S0 期间 legacy path 与 canonical path **并存**（`BattleSim.resolve_with(..., path)`），同 process 双跑。
3. **比三件**（缺一不可）：
   - **稳定事件投影** `project(events)`：逐事件取 `type` + **旧字段集**（白名单），canonical 串化后逐位比较。⚠️ 新增字段（`hp_loss`/`overkill`/`damage_breakdown`）**不入投影**——它们是新增解释层，不是行为变化（铁则 7）。
   - **终态 hash**：`final_state_hash`（`StateHash.of`）。
   - **battle 流 cursor**：resolve 结束时 `rs.cursor`（S8 API）——**唯一能证明掷骰次数与顺序完全一致**的量，直接钉死铁则 2 的 RNG 流扰动。
4. **判据**：全部 `(scenario, seed)` 三件逐位相同 → 等价。**等价通过后同 session 删 legacy path**（不留双路径债）。
   > **S0 落地补充（2026-07-16）——harness 灵敏度必须自证**：本协议只在「harness 抓得到差异」时有意义，恒 PASS 的仪器等于没有仪器。故 S0 对 canonical 注入两类已知缺陷验证：① RNG 扰动（守卫失效多掷一格）② **纯数值改动**（fold 因子 10000→11000，不动掷骰次数），均判 FAIL。**②的多个 seed 呈「cursor 同 / 事件投影异」= 实证本节「比三件、缺一不可」不是保守修辞**——只比 cursor 会漏掉全部纯数值回归。后续任何等价类证明都应照做（先证仪器，再证结论）。
5. **纪律**：legacy 存活期间**禁改任何内容文件**——corpus 漂移会让等价证明失去意义。
6. **产物**：`reports/s0_equivalence.md`（corpus 规模 + 三件 diff 表 + cursor 对照），入 reports/ 留档（同铁则 4）。
7. **报告顶层无非语义字段**（已核实 `_build_report` L568-580：schema_version/encounter_id/topology_id/seed/result/turns/objective_result/final_state_hash/summary/events/final_state 全为语义字段）→ 投影无需排除时间戳类字段。若未来加 `generated_at`/`elapsed`，须同步加入排除名单。

---

## 15. Validation manifest + Pareto 支配检查（**闭合开口 ②** · 用户裁决：独立 manifest）

### 15.1 问题（评审 Blocker1）

- **7b + 自身劣势格差 ≠ 无 build 通吃**：A 两格 `100%/80%`（自身差 20pp ✓）仍每格支配 B 的 `70%/30%`。
- **`grade` 混装两件事**：强度档位（normal/master）与流派身份（control）挤在一个字段 → 矩阵会把"master 更强"误判成"这个 archetype 更好"。
- **配对靠猜**：`_find_cell` 同坐标**取第一个匹配**，`sim_runner` 按**文件名序**扫内容 → S5 增加大量 A/B 变体后，**仅改文件名就可能悄然换掉 #4/#5 的对照基线**。
- **阈值可事后移动**：阈值写在代码里、跑完数据再定 = 移动目标线。

### 15.2 定案：分析层独立 manifest（不污染玩法 schema）

**落点**：`godot/labs/combat_lab/data/validation/*.json`，schema 权威 `data/schemas/validation_case.schema.json`（drift 门锁死），纳入 `check_content`（R1 ID 去重 · R2 引用 `base_scenario → encounter` / `loadout_variant_ids → loadout` · R5 registry 成员 `archetype`/`power_tier`/`metric`）。ID 文法 `case.dp2.<name>`（新 category `case` 登记 ids_and_tags；不在 namespace 白名单 → 三段起）。

```json
{
  "schema_version": 1,
  "id": "case.dp2.skirmish_config_serious",
  "base_scenario": "encounter.qinghe.skirmish_config_serious",
  "build_id": "build.dp2.debuff_glass",
  "power_tier": "normal",
  "archetype": "glass_cannon",
  "matrix_role": "off_matrix",
  "variant_role": "candidate",
  "pair_id": "pair.dp2.config_ab",
  "metric": "objective_success_bp",
  "threshold_bp": 2500,
  "seed_start": 1,
  "runs": 300
}
```

**四个决定性改变**：

1. **`matrix_role` 显式声明**（`cell` / `off_matrix`）取代从 `grade ∈ {normal, master}` **推断**。⚠️ 这条是分轴的**必要伴生**：control build 今天之所以 off-matrix，是因为 `grade == "control"` 恰好不在 `MATRIX_GRADES` 白名单里——**一旦把 grade 拆成 `power_tier=normal` + `archetype=control`，这个巧合就没了**，control 会撞进 `1v3·normal·standoff·kill` 格并污染 #4/#6。显式声明才是可靠形式。
2. **`power_tier`（强度预算，`normal/master/legend`）与 `archetype`（流派，闭集 registry：`naive/control/glass_cannon/lifesteal/elemental/breakout/…`）分列**。矩阵 grade 轴改读 `power_tier`；`archetype` **不入格坐标**，只供 Pareto 分组与报告。
3. **`pair_id` 显式配对**取代"同坐标取第一个 + 文件名序" → 改文件名不再能悄悄换掉 #4/#5 基线。
4. **`threshold_bp` / `seed_start` / `runs` 跑数据前预登记** → 堵"看完结果再移目标线"。

**`LoadoutDef.grade` 的处置**：manifest 成为实验身份**唯一权威**后，`grade` 降为运行时展示 + **manifest 缺项时的 fallback**（`power_tier ← grade`；`archetype ← grade == "control" ? "control" : "naive"`；`matrix_role ← MATRIX_GRADES.has(grade) ? cell : off_matrix`）。**迁移硬门**：manifest 接入当轮，**八格读数与三不变量逐位不变**（manifest 声明的正是现推断结果）。

### 15.3 新 linter 规则 R7 · 配对同构

> ⚠️ **编号改判（S0 落地时）**：本节原编号 R6，但 S0 的 **R6 概率端点**（§10.3 禁 `effect.chance == 0`）先落地占号 → 按落地序本规则改判 **R7**。linter 现有 R1–R6。

同 `pair_id` 的两个 case，其 `base_scenario` 除**允许差异**（玩家 `loadout_id` / 槽序 / 指定 counter tag）外，以下必须逐字段相同：**arena（topology_id）· 敌方 roster（含各敌 loadout 与内嵌 stats）· 玩家角色基础 stats · objective · escape_threshold · seed window（`seed_start`/`runs`）**。静态可判 → 堵"A/B 其实不是同一盘"。（现 `skirmish_config_{naive,serious}` 是手工保证同构的，R7 把它变成机器保证。）

### 15.4 Pareto 跨 build 支配检查 + 反制格门（S5 接线）

**输入**：代表 build 集 `B`（**必须含现役近永控 legend/control** —— 评审明确要求，它们是当前最像"全局最优"的候选，不能只约束新增伤害 build）× 配对格集 `C`。
**度量**：`succ(b, c)` = build `b` 在格 `c` 的 objective 达成率（bp）。

- **等价带 `ε = 300bp`（3pp，噪声带）· 显著带 `δ = 2000bp`（20pp，与 build 多样性门同尺）**。
- **支配**：`b1` 支配 `b2` ⟺ `∀c: succ(b2,c) ≤ succ(b1,c) + ε` 且 `∃c: succ(b1,c) > succ(b2,c) + δ`。
- **FAIL（7b 型失败 = 全局最优模板）**：存在 `b` 支配 `B` 中**全部**其他 build。
- **反制格门（§0.5 律 1「可观察反制」的可判定形式）**：每个 `b` 须有 ≥1 格 `c`，满足 `∃b': succ(b',c) ≥ succ(b,c) + δ`（另一 build 高 ≥20pp）**或** `succ(b,c) <` 该 objective 的达标阈值（本 build 在该格直接不达标）。**答不出反制格 = 违反律 1，退回加弱点，不许放宽断言。**
- **统计门**（评审建议采纳）：逐 seed 配对结果保留（不只聚合率）；`20pp/25pp` 类门用**两个不重叠 seed window** 复验；"出现过一次结果不同"不算通过。

**排期理由**：manifest v0 排 **S1 之前**（S1 起每棒都新增 A/B 变体，越晚接入回填越贵，且现在就有文件名序的脆弱性）；Pareto + 反制格门排 **S5**（需代表 build 集齐）。

---

## 16. S0-pre 未闭合清单（明示范围外，不是遗漏）

| # | 开口 | 为何不在 S0-pre | 归属 | 要点（供该 session 起手） |
|---|---|---|---|---|
| ⑪ | 元素弱点与情报/庙算可见性合同（Medium1） | 依赖 element registry 与实际抗性内容才有可拍的东西 | **S2** | **已闭合于 S2**（2026-07-18，纯文档裁决——`EncounterSetup.intel_level` 目前零消费者、庙算 UI 本身是未来 W 系列工作，本次只钉揭示规则供其遵循，不新增消费代码）：`intel_level` 0（未知）→ 不展示任何 element/resists 信息；1（可能弱点）→ 只展示「是否存在弱点/抗性」的定性判断（有无非零 resist 条目），不点名具体 element、不给数值；2（抗性档位）→ 点名具体受影响 element，给粗粒度档位（低/中/高），不给精确 bp；3（精确 bp）→ 完整暴露该 build 的 `resists` 字典精确值。**庙算范围规则**：只跑玩家主动选中的已拥有 build，不自动枚举全库选最大胜率（自动枚举 = 退化为"一键选最大胜率"）；结果须说明胜率差来自哪些 stage（消费 §13 breakdown）。 |
| ⑫ | boss/韧性/one-shot 验收闭环（Medium2） | S4↔S5 验证循环需 probe 数据打破，纯设计拍不动 | **S4a → S4b → S5，全部已闭环（2026-07-18）** | S4a probe 比三形态（递减/免疫窗/韧性条，定案韧性条）；S4b 定韧性 + **flat reduction 的落点与顺位**（S5 raw，mitig 之后 floor 之前）；**S5 落地 one-shot 统计指标**：elemental build 在 boss 格 objective 达成率 ~100%（正确情报+指定 build），在 swarm 格 ~1.7–2.0%（错格/群殴反制格，比 boss 格低 ≥20pp——实测差 98pp，远超门槛） |
| — | **7b 的 `X%` 未钉**（评审统计门建议：须在 S1 前拍板） | 不在 BACKLOG 给 S0-pre 的 ②④⑤⑥⑦⑧⑨⑩⑬ 范围内（不顺手扩 scope） | **manifest v0 或 S1 前的独立小议** | "任一 L0 模板在四轴矩阵达标格占比 ≤ X%"；须同时定义"达标"与"占比分母"（现 36 格仅 8 格有内容，分母口径本身要拍） |
| — | `threat` 口径（用 `post_shield` 还是 `hp_loss`） | 改口径 = 改终态 hash = 破 S0 行为零变 | **§7 尾（可选）** | overkill 抬高的只是已死单位的 threat，对目标选择无意义 → 优先级低 |
| — | 评审 BUILDS.md 的六套 reference build 提案 | 内容工作，非 S0-pre 的开口闭合 | **S5 对抗集** | 六套按**不同胜利逻辑**（首击/行动经济/资源经济/反应承伤/延迟伤害/非击杀目标）而非六种倍率换皮；建议采纳为 Pareto 对抗集 `B` 的候选池 |
