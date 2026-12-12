# ADR-0016：空间自动战盘、街头暴力、生活动作与清河视觉标准

- 状态：Accepted（产品与合同权威；runtime 尚待分批实现）
- 日期：2026-09-01
- 范围：自动战盘空间事实、普通居民暴力接桥、生活动作、建筑 cutaway、UI/素材准入
- 前置：ADR-0005、ADR-0015；本 ADR 在下述范围内取代 ADR-0015 的最小 rival 暴力范围与现有文字密集视觉方向

## 背景与取代关系

现有产品已具备一份确定性 `BattleReport`、zone-graph `move` v2、角色图块回放、清河镇自由移动、市场、
短歇、饮食与自愿校场切磋。PR39 的定向 rival 暴力交易仍是未集成提案，不能视为当前 main 能力。
这些能力仍不足以构成用户要求的产品体验：战盘没有
可见且可利用的环境障碍，普通街头居民不能进入同一自动战斗管线，常驻界面被大量文字占满，建筑内外
缺乏清晰 cutaway，生活动作与移动动画也未形成统一视觉语言。

本 ADR 记录 2026-09-01 用户的六项硬要求，并作以下取代：

- 取代 ADR-0015/现有 skeleton 合同把犯罪暴力限定为匿名 rival 的范围上限；普通、当前可见且有作者化
  战斗映射的清河居民必须可走同一条暴力交易，但仍不授权通用 hostility/mood 框架。
- 取代“以当前文字密集 projection 作为可接受产品 UI”的任何推断；既有 projection 仍可作为规则与
  自动化测试入口，但不是视觉验收基线。
- 扩展 ADR-0005 的锁区拓扑战盘为版本化空间战盘；玩家仍只在战前准备/选择预设，移动与出招完全自动，
  renderer 仍只能回放一份已解析报告。
- 保留 ADR-0015 的一张清河镇、单一 `tile.qinghe.town` identity、reducer-only mutation、命名 RNG、
  caravan/world authority、save/cold reload 与 Human Acceptance 独立门。

## 决策

### 1. 战斗是可见空间中的确定性自动过程

清河新战斗内容必须使用版本化空间战盘：玩家方与敌方按场景作者化部署在相对两端或等价的远端部署带，
开战后由 combat authority 自动寻路、接近、接触、出招和结算。玩家不能在战中点击格子或操纵移动。

空间事实只能由 combat 产生并写入 immutable `BattleReport`：

1. 初始部署位置与部署带；
2. 每次路径选择的完整、有序位置序列；
3. 避开的阻挡/高代价格与实际利用的掩体、隘口等作者化障碍；
4. 首次接触和后续脱离/再接触；
5. 技能与基础攻击对应的语义 animation cue；
6. 障碍提供的任何 gameplay modifier 及其整数输入/输出。

路径求解不新增 RNG：combat CONTRACT 锁定同 zone 四邻接、global Manhattan 距离恰为 1 的显式 portal、目的格整数
成本、禁止对角/corner-cutting，再按整数总代价、步数与 canonical position 序列形成严格全序；成本
为 1 的 portal 不得造成画面跳跃。每次正常 ActionExecutor 未选出可执行 technique 而需要接近时，combat 使用独立于
SkillDef/conditions/TargetRules 的 `basic_contact` 规则：按当前 arena graph 到各存活敌人的最短基础接触距离、再按 canonical
unit id 选目标，并按路径总代价、步数、位置序列选距离 1 的 goal。报告保留完整 planned path；首批每次 decision 只执行
一条 edge、下一次重新规划，renderer 只能播放该次 executed prefix。双方部署带必须
位于作者化 arena global span 的严格对边，且最短分离达到 span 派生下界；中央/近邻“伪两端”必须拒绝。相同
setup、arena、seed、commands 必须得到逐事件相同的空间报告。障碍、部署带、入口和 modifier 都必须来自
作者化 `TacticalMapSpec`，不得从背景图、tile 色值或 sprite 碰撞轮廓反推。

遭遇 consumer 必须按 live locality 的作者化 `environment_key` 选择精确 encounter/topology：例如街巷、客栈内室、
竹林道路可拥有不同障碍布局，但同一 locality 不得随机换背景或仅换 backdrop 假装环境已进入战盘。environment_key
是 consumer-local 映射键，不是第二个 world location 或新全局 ID。

renderer 只消费报告中的路径、接触、技能 cue 与位置更新；它不得重新运行 A*、推断一次移动、补技能、
改命中时机或回写状态。动画可插值、加粒子和相机反馈，但报告事件的顺序、actor、target、position、
skill、命中与伤害事实不可改变。

v3 首批不支持技能位移：`SkillDef.action_type==move`、`move_self`、`move_target` 或任何会改变单位 position 的技能/
effect，必须在发布报告前 fail closed，且 state 与全部 RNG cursor 不变。非位移 attack/control/buff/heal 仍正常产生
technique。v3 的 canonical position mutation 只能来自 deploy/reinforce，或 combat 报告的 auto_move/
cover_reposition path；表现动画不能补出第三条来源。

### 2. 障碍既可规避，也只能通过已声明效果被利用

空间战盘的障碍分为：不可通行、可通行但有整数代价、带作者化使用位的掩体/隘口。combat planner 必须
避开不可通行格，在更优路径存在时规避高代价格；只有单位实际占据障碍声明的 `use_cell`，才可获得该障碍
声明的整数 modifier。低血量单位可按 combat CONTRACT 的当前事实阈值、绕行上限与严格候选全序，选择一次
`cover_reposition` 而暂不攻击；若本 decision 开始时已站在 cover use_cell 却缺 active ledger，则先用零移动
`cover_acquire` 显式取得。这些决定都不预知未来攻击。计划中的 cover 不生效，只有取得时的 `obstacle_use`
才能建立可在后续结算引用、并在离位/倒下/离场时失效的 active-use ledger。每次生效必须产一条可审计事件，禁止
renderer 因角色“看起来躲在墙后”而自行减伤。

没有明确 modifier 的障碍只有寻路意义；没有 `use_cell` 的障碍不可宣称被利用。第一批不做破坏地形、推箱、
攀爬、动态 navmesh、自由高度层或物理驱动战斗。

### 3. 不同招式必须有不同的可验证动画语义

主动技能的 cue 唯一来自 `SkillDef` schema v2 的必填 `animation_cue`；基础攻击来自 combat 保留常量。不得另建
skill→cue manifest 或让 skeleton 按名字猜。cue 是 combat-local、非持久化 token，至少区分 locomotion、
基础攻击以及首批每个玩家可用技能的 windup/active/recovery 或同等阶段；命中、受击、倒地仍由报告事实
触发。cue token 不进入全局 ID/tag registry，不影响 sim 数值，也不成为新的 RNG 输入。

素材可替换，但一个 skill 不得在无声明的情况下退回同一“通用挥砍”并仍声称满足验收。缺 cue/缺 sprite
sheet/帧范围越界必须 fail closed 或以明确的工程占位状态阻止视觉验收，不能静默伪装完成。

### 4. 普通街头居民的暴力仍走一条 interaction→battle→crime 权威链

对当前同层、同 site、可见、可接近、明确登记 `violent_target + environment_key` 映射的普通清河居民，玩家可选择带后果确认的
violent intent。成功路径固定为：

`violent intent → target angry → one authored EncounterSetup → one automatic BattleReport →
one authored witnessed CrimeEvent → CrimeLedger.commit once → Reducer.apply once → save before promote`

Main 必须从 live locality 与 canonical state 重验 target、遭遇映射、行动能力、见证规则和 stable transaction
identity；Town 只发 target identity，不传 seed、witness、crime、wanted delta 或报告。wanted points/tier、tile
law heat 与 `faction.six_doors` heat 继续只由现有 crime/law authority 决定。重复 signal、失败保存、回放、返镇、
冷重载都不得二次结算。

没有作者化遭遇映射、当前不在场、隔层、不可达、已倒下、剧情保护、无合法 witness rule 或 malformed projection
的居民必须禁用/拒绝 violent intent。禁止从 sprite 名、显示名、附近装饰人群或帧时钟推断目标/证人。公堂、
监狱、赎金、没收和牢狱场景仍不在本 ADR 范围内。

### 5. 衣食住行、交易、恢复与增益必须形成最小真实生活环

首个生活环复用现有 canonical owner 和 reducer/save 权威，并至少提供：

- 衣：查看、购买/取得、穿戴与卸下有真实装备效果的衣物；
- 食：购买/取得并主动食用，原子扣库存，恢复气血/温饱或施加已登记、有限时效的 buff；
- 住：在作者化建筑/床位执行休息，明示价格、恢复量与是否推进时间；第一批仍可只含现有短歇；
- 行：镇内四向/八向输入具有方向与 walk/idle sprite 动画，镇门继续复用 caravan/world travel；
- 交易：同一市场权威给出可审计 buy/sell 报价与 committed receipt，UI 不提交自带价格；
- 其他生活：只有具备明确 intent、权威 plan/report、reducer/save 后果或诚实 read-only 结果时才计入。

食物、休息和 buff 不得由动画完成回调提交；失败/满值/钱不足/库存不足/异地/终局均不得提升 live state、
RNG cursors 或 committed receipt。保存前拒绝与 I/O preflight 失败须保持全部原存档槽字节不变；
晚期 I/O 失败沿用 core SaveManager 的轮转恢复语义，不承诺每个物理槽原位字节不变，必须保留旧有效状态的
load_latest 恢复路径并以冷读验证，不能显示提交成功。衣食住行的美术入口不得成为第二套规则。

### 6. 建筑默认外观，进入后使用确定性 roof cutaway

未进入建筑时默认显示完整外墙与屋顶。玩家经已声明入口、碰撞和 locality 验证进入后，只对当前建筑和当前
楼层隐藏/淡出屋顶并展示对应内室；离开、换楼或 context 失效时恢复正确屋顶。cutaway、相机与动画相位是
presentation state，不进入 GameState/save；建筑、楼层、门与可交互对象的 gameplay authority 仍来自清河布局和
canonical context。

屋顶隐藏必须与碰撞、NPC visibility/focus、室内 tile 和 interaction set 同步。不得仅因角色 sprite 与屋顶图像
重叠而“穿透”，不得透视其他未进入建筑，不得用 opacity 反推玩家实际 site/floor。

### 7. UI 与素材采用稀疏 HUD、层级化信息和可追溯资产包

常驻 HUD 只保留立即决策需要的信息：位置/时段、核心生命资源、当前交互提示、战斗中的关键状态。长战报、
日志、江湖册、行囊、装备、交易明细、通缉解释和设置必须进入明确 tab/drawer/modal；关闭后不继续占据主要
游戏画面。键鼠/手柄焦点、返回层级和 modal 优先级必须闭合，不能用隐藏文字制造不可访问功能。

运行时视觉需有明确 hierarchy/grid/layout、安全边距、色板、字体层级、按钮状态、tile 材质、角色方向 sprite、
技能 FX、建筑 exterior/interior/roof 状态和 icon 语言。首批 base asset kit 至少覆盖：地面/道路/水体/墙/屋顶/
室内 tile；以及每个 admitted production encounter 全部 wave 的每个 actor 与其 loadout 可达的全部 skill 所需
idle/move/basic-attack/skill/hit/down sprite/FX，不得只做玩家和样例敌人；另含物品/生活/交易图标与 HUD/tab 控件状态。

任何外部、生成或 PixelLab 资产进入 runtime 前必须有 consumer admission receipt：source、exact-byte SHA-256、
byte_count、工具/作者、
provenance、license/使用边界、decision question、采用/拒绝项、目标 runtime path 与 stop line。生成草图、mockup、
style sheet 和 raw capture 只是 candidate/reference，不能作为 gameplay proof 或 Human Acceptance。

## 版本与迁移决策

- 现有 `TacticalMapSpec` v1、`BattleReport` v2 与 movement payload v2 保持历史可读；本 ADR 不要求重写既有留档。
- 空间战盘实现必须显式引入 `TacticalMapSpec` v2、`SkillDef` v2、`BattleReport` v3 与 movement payload v3。
  新空间遭遇只接受 v2 arena/v2 skill 并只发布 v3 report；不得把 v1 arena/v1 skill/v2 report 静默补成空间事实。
- 旧 v1 arena 与 v2 report 可由隔离的 legacy projector 服务既有 fixture/历史证据；它必须明确标为 legacy，
  不渲染障碍利用、完整 path 或技能 cue，也不得进入新的空间战盘验收。
- BattleReport 与 cutaway/动画不是 durable save state，因此不增加 save migration。任何新的生活/NPC/building
  durable 字段仍须另棒同步 GameState schema、save version、迁移、双方 CONTRACT 与 cold-reload fixtures。
- runtime 宣布 schema 已激活前，必须同棒更新 producer、consumer、schemas/content、tests 与 exact-head evidence；
  本 ADR/合同 packet 只是实现权威，不得被报告成 v3 已交付。

## 分阶段依赖与 consumer

1. **Current — contract/prototype lock**：本 ADR、combat/skeleton CONTRACT 与面向 runtime 的视觉草图/素材准入
   参照；consumer 是下一批 combat producer、SkeletonBattleReplay/Town/UI implementer。
2. **Ready A — spatial report seam**：v2 arena + v3 report，部署、完整 path、障碍规避/利用、接触和 cue 事实；
   targeted deterministic tests 与纯 replay consumer 同棒。
3. **Ready B — ordinary resident violence**：一个普通、非 rival 清河居民的 live locality→battle→exactly-once crime
   端到端及全部拒绝/存盘失败/重放用例。
4. **Following A — roof/interior + directional movement**：同一清河图上 exterior 默认、进入 cutaway、多楼层与
   idle/walk 方向动画；无规则复制。
5. **Following B — bounded living loop**：衣食住行、buy/sell、恢复/buff 与 cold reload，复用现有 authorities。
6. **Following C — integrated art/UI**：准入资产包替换工程占位，稀疏 HUD + tabs/drawers，原生分辨率多帧与 clean logs。
7. **Human gate**：只有 exact-head 连续真实运行包由用户/授权真人审阅后，`HUMAN_ACCEPTANCE` 才可离开 `NOT_RUN`。

各批次可在路径租约与 consumer 分离时并行，但后继不得用草图、静态截图或旧 v2 报告假装依赖已绿。

## 强制负面用例与停止线

以下输入与提交前校验必须拒绝，保持 live state/RNG/receipt 不变；未进入保存 I/O 时全部存档槽字节不变，
晚期 I/O 失败另按上文恢复门验收：重叠、中央、近邻、同端/非对边非法部署；起点落障碍；无路径；越界、
对角、corner-cutting、非相邻/跳过门户的 path；
未报告的移动或障碍 modifier；把 planned path 当作 executed movement；global Manhattan 非 1 的 portal；无 active-use
ledger 的 cover；失效后继续引用 cover；位移 SkillDef/effect 进入 v3 或消耗 RNG 后才拒绝；renderer 自行寻路/结算；
未知 cue；普通居民无映射/离场/隔层/不可达/剧情保护；
重复 violent signal/crime instance；失败保存后显示已提交结果；食物/休息/交易 stale/tampered plan；未进入建筑却
隐藏屋顶；跨建筑透视；tab 关闭后焦点落在隐藏控件；无 provenance/license/consumer 的素材。

历史设计参照（2026-09-01，receipt baseline 为未集成 PR39 head `d18a28330675242289c506ede2b701f89d4b0765`，
不代表本次候选或 main 的运行证据）的草图 receipt 固定在
`D:\Documents\Dev\Jianghu-outputs\qinghe-visual-redesign-v1-20260901\PROTOTYPE_RECEIPT.json`；其 consumer、
decision question 与 reference-only stop line 的逐字值由 skeleton CONTRACT 锁定。实现验收必须用未经缩放/裁剪的
真实 640×360 runtime frames 与草图设计意图逐项比较，不能用放大视频代替原始帧。

停止线：不得扩为手动战斗、动态物理/navmesh、可破坏环境、通用 NPC hostility/schedule framework、第二张 local map、
平行 wanted/market/save authority、全局 cue ID/tag 系统、公堂/监狱内容或未经准入的第三方/生成资产。要越过任一停止线，
必须有新的明确产品决定与同步 ADR/合同。

## 验收证据

- combat：同 setup+seed 的 `basic_contact` 目标/goal、完整计划/单 edge 执行、portal、零移动/移动 cover
  acquisition/use/invalidation、
  `maintained_in_range` contact chain、cue 事件逐位一致；位移技能 fail-closed 且 state/RNG identity；输入/碰撞/无路径/
  反向用例；全量 combat gates。
- interaction/crime：一个普通居民的真实 violent 链，恰一份 BattleReport、恰一次 witnessed crime/wanted/Six Doors 提升；
  重放、失败保存、cold reload 负面用例。
- living/building：移动方向帧、碰撞、进入/离开 roof cutaway、多楼层焦点、buy/sell、食物/休息恢复/buff、save/cold reload。
- visual：原生分辨率、多时间点/多状态 gameplay frames、clean logs、素材 receipt 与运行时路径；草图只作比较参照。
- presentation：实现 exact-head lock 后再录连续真实输入；不得 debug injection、seed/retry UI、合成 gameplay 或伪造真人门。
