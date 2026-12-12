# 术语表

> 本项目自造术语密度高，跨文档使用前先查此表；新术语随引入文档同步登记。防"同物异名 → 接口命名分裂"。

## 世界与地图

- **行者**：玩家身份——无门派归属的个体江湖人。
- **world tile**：宏观大地图格（20x20 起步），承载地形/势力/治安/热度/传闻等长期状态，每日 tick。
- **local cell map（历史术语）**：早期设想的 tile 内可玩实例。ADR-0007 已退役首版三张图与通用接口承诺；当前清河切片没有实现或已授权 lab。
- **micro scene（条件术语）**：未来可能由具体内容需求授权的室内/井底/藏经阁等手工场景；不自动继承 local-map 框架预算。
- **EntryContext（退役占位名）**：早期文档为 local-map 生成设想的输入；当前无类、schema 或公共接口。
- **persistent delta（冻结概念）**：早期设想的局部地图持久改动记录；当前产品无该状态形状，ADR-0007 禁止借占位字段偷渡。
- **law heat（热度）**：执法关注度，存于 tile 并随世界 tick 扩散/衰减。
- **信息门槛**：用情报/技能/关系/道具而非等级锁控制可达性（unknown/rough/known/insight 四档可见度）。

## 战斗（详见 docs/design/COMBAT_DESIGN.md）

- **斗蛐蛐**：确定性自动战斗——玩家表达全在战前，战斗自动结算。
- **锁区拓扑棋盘**：单位锁在所属 zone 内走位；拓扑（zone/接触边/exit zone）由 TacticalMapSpec 数据描述。
- **接触边**：玩家 zone 与敌方 zone 的相邻边；包围 = 所在格邻接 ≥2 个敌方接触边。
- **exit zone / 脱离值**：逃跑目标区；抵达/坚守充值，充满 = 逃脱成功（正式胜利）。
- **出手规则**：冷却+优先级扫描（槽位顺序=优先级）+ 目标规则 + 条件槽（gambit-lite）。
- **决策顺位**：stance 隐藏行 > 槽 1→4 > stance 兜底 > 普攻/移动——执行器唯一序列，不许绕过。
- **stance（战斗方针）**：kill / cautious / snatch / breakout——对扫描的优先级修饰，零操作下表达"逃跑"。T1 仅实现 kill/breakout 两档（早期文档口语 fight/flee 即此两档，已废弃）。
- **势（momentum）**：招式积攒/消耗的战内资源，战斗结束清零。
- **状态承接链**：apply_status / consume_status 字段涌现的连招（叠寒气→冻结→重击）。
- **反应预算（charges）**：被动心法与合击的每场触发上限（借鉴圣兽之王 PP）。
- **UnitPolicy**：双方共用的出手规则引擎；玩家配置 = 同一系统的暴露子集。
- **庙算**：战前推演——N-seed 分布展示（胜率/伤亡区间），精度受 intel_level 门控。
- **演武场**：己方 vs 己方的零风险切磋（参数扫描的 UI 化）。
- **扫荡**：不挂渲染的 resolve 直接结算 farm 战；解锁 = 手动通关过 + 模拟胜率达标；产出无折损。
- **T1/T2/T3**：出手规则系统三层（基础扫描 / 单条件槽 / 势·合击·参悟）。
- **L0/L1/L2**：规则 UI 三档（预设模板 / 微调 / 完整编辑，L2 永不必需）。⚠️ **`L2` 在本项目只指这一个意思**——伤害管线深化批次曾叫「L2 机制批次」，2026-07-15 已更名 Damage Pipeline v2 以消歧（codex review Low2）。
- **Damage Pipeline v2（DP2）**：伤害管线深化批次（暴击/穿甲/元素抗性/吸血/反弹/乘法叠加 → canonical bp fold）。设计权威 docs/design/DAMAGE_PIPELINE_V2_DESIGN.md。**与 `L2`（规则 UI 档位）无关**，原名撞名故更名。

## 犯罪与执法（详见 godot/labs/crime_law_lab/，砍价版支柱二内核）

- **砍价版两维**：犯罪从 phase0 §8.1 六维（crime_severity/proof_strength/public_awareness/law_heat/faction_grudge/contraband_value）砍到 **罪行 + 热度** 两维（FEASIBILITY §五）；另四维冻结至二期。
- **罪行维度 / 通缉值（wanted_points）**：玩家累加的作恶点数（crime_severity 的落地），活在 GameState 顶层 `wanted` 子树，随天数衰减（LawSim）。
- **热度维度 / law heat（执法热度）**：per-tile 区域量（world_tile_lab 已有字段，WT4 每日衰减）——犯罪 lab 是它的**首个输入源**（作恶抬升）。见「世界与地图」。
- **通缉档位（wanted_tier）**：`wanted_points` 阈值分桶的派生档位（clean/suspect/wanted/notorious/kill_on_sight），闭集 registry。
- **悬赏（bounty）**：通缉档位派生的赏金额，吸引六扇门响应/追捕（砍价版仅六扇门）。
- **CrimeDef / CrimeEvent / CrimeLedger**：罪案目录（内容类型 `crime.*`）/ 运行时罪案记录（实例 `crime#NNN`）/ 作恶结算纯函数（`commit` 只产 WorldDelta，同 WorldTick 纪律）。
- **LawSim（执法日 tick）**：world_tile_lab §10 tick 顺序里递延的犯罪/执法 sim 层——衰减 `wanted.*` + 产追捕压力；law_heat 基线衰减仍留 WorldTick，二者不重复。
- **六扇门**：砍价版唯一执法势力（`faction.six_doors`，查案/盘查/通缉/追踪/悬赏/地方围捕）；**锦衣卫冻结**（二期，phase0 §8.2 越界高压层）。
- **追捕遭遇**：高 heat/通缉出行触发的六扇门围捕（`enc.*`→`encounter.*`，复用 WT7 seam + combat 捕网手/弩手/围捕拓扑/breakout）——目标是逃离（breakout=正式胜利），不是杀光。犯罪即群殴的「为什么打」。

## 工程

- **lab**：可独立运行、可失败重做的子课题目录（godot/labs/<x>/，含 SPEC/CONTRACT/STATUS）。
- **prototype / package**：lab 内可丢弃草稿层 vs 验证后沉淀进 godot/core/ 的正式层。
- **walking skeleton**：极简但始终可运行的主游戏骨架，各 lab 成熟后逐个接入。
- **canonical GameState**：唯一事实源状态；Report/Event 是事件记录不是事实源。
- **reducer**：唯一被允许修改 GameState 的确定性函数。
- **RngService 命名流**：按系统隔离的随机流（world/tile/encounter/battle/loot/agent_variation）。
- **golden replay**：固定 fixture 的精确回归比对，只保护冻结层；调参层用统计断言。
- **九条断言**：combat lab 的可判定验收（见 labs/combat_lab/SPEC.md）。
- **STATUS 三件套**：session 结束时的 测试绿 + commit + 覆盖式 STATUS.md。
- **content linter**：tools/ 下 Python 校验器（ID 引用/权重/注册表），中期成为 ID 唯一权威。
- **庙算同构性**：庙算/扫荡/演武场必须调用 resolve 本体，禁止简化估算器。
