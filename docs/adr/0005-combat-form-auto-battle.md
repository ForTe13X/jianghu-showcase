# ADR-0005：战斗形态 = 确定性自动战斗 + 锁区拓扑棋盘（design change ADR）

状态：accepted · 2026-07-02 · 裁决 Phase 0 待决定清单第 2 项（grid turn-based / semi-real-time / tick auto battle 三选一）
完整设计与参考游戏证据：docs/design/COMBAT_DESIGN.md（v1.1，含圣兽之王修订）

## 决策

1. **回合制确定性自动战斗（斗蛐蛐）**：玩家表达全部在战前——编队、站位、招式装配与槽位顺序（=优先级）、出手条件、战斗方针（stance）、备战消耗品。战斗中唯一实时输入是"方针切换"。
2. **锁区拓扑棋盘**：单位锁在所属 zone 内自动走位（单一移动规则）；TacticalMapSpec 以数据描述拓扑（zone/接触边/exit zone/在场上限/增援入场边）。围捕 = 多面接触边；包围 = 所在格邻接 ≥2 个敌方接触边；逃跑 = exit zone 充脱离值。禁止两套移动模型。
3. **BattleSim.resolve(setup, seed) 纯函数**；战斗渲染 = BattleReport 事件流回放。扫荡 = 不挂渲染的 resolve（同 seed 必同结果，产出无折损）；庙算（战前推演）= N-seed 分布展示，实战 seed 在确认交战时才抽取；演武场 = 双方均为己方的 resolve。三者共用同一函数，禁止任何简化估算器（推演同构性不变量）。
4. **出手规则 = 冷却+优先级扫描**（决策顺位：stance 隐藏行 > 槽 1→4 > stance 兜底 > 普攻/移动）。条件槽分层：schema 自 T1 预留 conditions 数组（上限 1）但 **T1 恒为空**；**T2 启用单条件槽**；第二条件槽是 T3 进度商品。被动/合击受每场**反应预算**（charges）约束。
5. 消耗品前移到备战层，战中用药走规则并受包围惩罚；farm 战可扫荡零干预，boss/剧情战不可扫荡可切方针（`sweep_allowed` 字段）。

## 受影响清单（design change 回写记录）

- EncounterSetup：+topology_id / doctrine / policy / 备战 loadout / 增援波次表 / objective 枚举 / sweep_allowed / intel_level。
- TacticalMapSpec：改为 zone 图；FEASIBILITY 原"16x16 grid 为 LocalMapSpec 子集"方案作废。战斗 arena 与任何未来 micro scene 保持解耦；ADR-0007 之后当前切片也不再承诺地形 tag→local-map 映射表。
- BattleReport：升格为完整事件日志 + 摘要两级，+rule_fire trace / command_timeline / reaction_charge_spent 等。
- 验收断言：六条改写为九条 + 三条结构不变量（扫荡等价性 / 推演同构性 / Action 来源标注，见 combat lab SPEC）。
- GroupTacticsAI → 双方共用的 UnitPolicy 引擎（玩家配置=同一系统的暴露子集）。
