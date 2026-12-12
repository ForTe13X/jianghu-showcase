# combat_lab SPEC

> 设计权威：docs/design/COMBAT_DESIGN.md（v1.1）+ docs/adr/0005。本 SPEC 只提取可执行部分；两者冲突以 COMBAT_DESIGN 为准并回改此处。

## 目标（一句话）

证明"确定性自动战斗 + 锁区拓扑棋盘 + 出手规则"能同时成立：群殴压迫感、build/顺序研究乐趣、逃脱作为正式胜利。

## 范围

**T1 做**：冷却+优先级扫描执行器；12 目标规则；内力（qi_max/回复/cost 三件事）；被动心法（7 触发器 + charges_per_battle）；stance kill/breakout 两档；锁区拓扑（3 个手工 arena：对峙 3x3+3x3 / 围捕三面 / 窄巷单边）；群殴修正（行动经济/包围/夹击/压制/捕网/增援波次）；--sim 批量模拟 + 聚合报告。（T1 的 conditions 数组恒为空——条件求值是 T2 的事。）
**T1.5 做**（状态特效机制，**已全部落地 2026-07-11**——**C8.2 定案的 1v3 取胜由此真正解锁**）：让 T1 时期只追加 id 串、无运行时语义的状态特效真正生效——StatusDef 内容类型（眩晕 skip_turn / 致残·减速 stat_mods / 中毒 dot / duration tick·到期 / 叠层）+ battle_sim 运行时读取（回合 tick、眩晕门、`_ustat` 叠 stat_mods、状态实例化 statuses:[str]→[{id,stacks,duration}]）+ immobilize 收编。设计权威 **docs/design/STATUS_EFFECTS_DESIGN.md**（§8 全七项已拍板 2026-07-11：定值加性 stat_mods / linear 叠层封顶靠 max_stacks / 最小版连控 / dot 定值 / immobilize 一步收编 / #4 先复测 / ST1–ST4 切分，已排期 BACKLOG）。**ST1–ST4 全部已落地**（2026-07-11 同日推进；本行曾长期停在「ST2/ST3 未做、状态特效仍 inert」的陈旧口径，
2026-07-25 外部对抗审阅抓出——它已被 README 当证据引用过，故一并订正）：
**ST1** StatusDef 类型 + schema + loader（seed catalog 现已 22 份）；
**ST2**（`8768abc`）运行时 A——实例化 + tick/duration/expiry + stat_mods 读取（含 StateHash 复冻）；
**ST3**（`a8d10c7`）运行时 B——眩晕门（`battle_sim._is_stunned` + `EV_STUNNED`）+ dot 结算（`_tick_statuses` + `EV_STATUS_DOT`）+ immobilize 一步收编；
**ST4**（`9bc7852` 拆分玩家/敌 loadout 后首次矩阵复测、`0837d13` 控制内容 + 矩阵 control grade 轴）。
运行时单测见 `godot/tests/unit/test_battle_status_runtime.gd`，复测留档见 `reports/st4a_split_matrix.md`、`reports/st4b_control_matrix.md`。
**当前真正未做的是 T3**（势/合击/参悟/consume_status 链）与第二条件槽——见下面「不做」段。
解锁：控制流 build 打赢群殴（vision）+ 断言 #2/#3/#5/#8 + T3 状态承接前置。
**T2 做**（T1 断言过后）：单条件槽（12 条件白名单）。
**Damage Pipeline v2 做**（DP2；**原名「L2 机制批次」，2026-07-15 更名**避与「规则 UI 三档 L0/L1/L2」撞名。设计 docs/design/DAMAGE_PIPELINE_V2_DESIGN.md，§9 已拍板 2026-07-12、§0.9 评审开口已由 S0-pre 全数闭合 2026-07-15，已排期 BACKLOG「Damage Pipeline v2 批次」P0/S0/manifest v0/L-背水/S1-S5）：暴击(build 授予)/穿甲(**flat + 先减后除**)/属性攻击+per-unit 抗性/吸血吸气(**基数 `hp_loss`**——S0-pre 修正原 `to_hp` 口径，它不是实际扣血)/转移反弹/门派 debuff 套装/玻璃大炮/血少攻高(连续 hp 派生)/**乘法叠加 buff(canonical bp fold，跨 group 乘性)→ 极值钻研 one-shot boss**。核心 = **13-stage 结算顺位契约**(§2.2 一行钉死，含 `on_hit_taken` → **modifier snapshot** → 守卫 crit roll) + 属性定值加性(不变)与伤害 bp 乘性(新增)双层 + **4 个代码级 fold_group**(§2.3，每 group 恰一因子 → 顺序无关，与内容 ID 解耦)。断言不变性铁则：默认精确恒等、**新掷骰点条件守卫**、新内容新载体格、收口 --matrix 逐位 diff、**新增可解释字段不进 canonical state**。S0 收口判据 = **双跑等价**(§14：事件投影+终态 hash+RNG cursor)，非六断言逐位不变。
**不做**：T3（势/合击/参悟/consume_status 链——冻结待议）；第二条件槽；一回合多次攻击（决策顺位契约级，递延）；规则编辑器正式 UI；战斗美术（回放可视化归 walking skeleton W1）；掉落（loot lab）；关系/通缉后果（只输出事件，消费方在别的 lab）。

## 机制验收：九条断言 + 三条结构不变量

扫描矩阵 `{1v1,1v3,1v6*} × {normal,master} × {3 拓扑} × {kill,breakout}`，每格 300-500 seed（*1v6 = 初始 3 + 增援 3）：

1. normal + kill 方针 1v6 硬刚胜率 < 10%
2. normal + breakout + 有 exit zone 拓扑：escape 率 30–60%
3. master + 备战 loadout + breakout：win+escape ≥ 70%
4. 1v3 对 1v1 **每回合**受击比 ≥ 3（口径定案 C8.1：每回合 = 群殴压迫直读，场均口径被战斗时长摊薄故弃用；超线性「更狠」归 #6）
5. [优先集火捕网手] vs 默认目标规则：escape 率差 ≥ 20pp
6. surrounded（邻接 ≥2 敌方接触边）回合受击显著更高
7. 认真配置 vs 朴素配置（钉死 = L0 模板+默认顺序+默认目标规则）：结果差 ≥ 25pp；7b：任一 L0 模板达标格占比 ≤ 上限（无全局最优模板）
8. 技能顺序重排能改变结果（三案例可复现）。**拆分（codex review Blocker5，2026-07-15）**：**8a** 槽序/资源曲线（纯内容可做，P0-B）｜**8b** 主动 buff 时序（blocked：需无伤 buff action 语义——现所有非 flee/move/idle 决策都进伤害路径）｜**8c** 阈值消耗位置（blocked：依赖 T3 `consume_status` 链，本 SPEC §范围明定冻结）。**#8 整体 rollup 保持 blocked 直至三者齐——不因子案例受阻而放宽断言**。
9. farm 遭遇中位战斗 ≤ N 回合（N 首轮定标）

**DP2 收口硬门（build 哲学，DP2 §0.5）**：#7b + build 多样性断言（任一 build 劣势格 win+escape 比优势格低 ≥20pp）+ **跨 build Pareto 支配检查**（DP2 §15.4，S0-pre 新增）是 Damage Pipeline v2 批次的**验收硬门**——出现"某 build 全格最优"= 设计律被违反，回改机制加弱点，**不许放宽断言**。⚠️ 前两条**加起来仍不等价于「无 build 通吃」**（评审 Blocker1 反例：A 两格 100%/80% 自身差 20pp ✓，却每格支配 B 的 70%/30%）→ 故必须含 Pareto 支配检查 + 每 build 的**反制格门**。每 DP2 机制 session 交付须答"内生弱点 / 失效格"。

三条结构不变量：① 扫荡等价性（同 seed 二次 resolve 一致；回放终态 hash == headless 终态 hash）；② 每个 Action 标注来源槽位/规则行 id；③ 推演同构性（庙算/演武场/扫荡必须调用 resolve 本体，禁止简化估算器）。
测试分层（ADR-0002）：战斗层**不用**精确 golden（调参期必炸），用结构不变量 + 统计断言；精确 golden 只保护 Lab1 冻结层。

## 体验验收（接 skeleton 后）

- 每场败仗战报能自动指出 1-3 个可调整原因（rule_fire trace 驱动）。
- 色块回放能看出打法差异（W1，观感风险证伪点）。

## 依赖与被依赖

依赖：Lab1 的 CharacterState / RngService(battle 流) / StatusEffect / state_hash。
产出：EncounterSetup / TacticalMapSpec / BattleReport / SkillDef / LoadoutDef / UnitPolicy（消费方：law、relationship、skeleton、扫荡/庙算 UI）。
