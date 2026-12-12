# ADR-0015：清河镇作为首个可步行 world-tile 子地图与沙盒脊柱

- 状态：Accepted
- 日期：2026-08-28
- 范围：`tile.qinghe.town` 的唯一手工 town sub-map、world 往返、生活互动、暴力后果与素材准入

## 权威与取代关系

本 ADR 记录 2026-08-28 用户产品决定，并在以下范围内取代旧决定：

- 该用户决定同时取代 `PROJECT_CHARTER.md` 原支柱一“真人实验失败后才可另立一张 local map”的前置条件，
  仅授权 `tile.qinghe.town` 这一张 sub-map；Charter 已同步此例外，其他长期非目标保持更高权威。
- 取代 ADR-0007 对首个清河切片“只保留宏观 tile”的选择；但继续禁止三张地图、程序生成、
  `LocalMapSpec`、local seed/delta 通用框架和第二张本地地图。
- 取代 ADR-0013 把清河 Town 限定为瞬态 projection/playtest 的范围上限；但保留其“一张手工清河镇”、
  reducer-only canonical mutation、确定性自动战斗、同一 `BattleReport` 真实回放和 Human Acceptance 独立判定。
- 现有 node/projection、密集建筑剪影、门/楼层切换与 transient coordinate 是实现候选和迁移输入，
  **不是**已经完成的 local town sub-map，不得因改名升级验收状态。

除上面已同步的单项例外外，`PROJECT_CHARTER.md` 仍是更高权威；本 ADR 不改其长期非目标，也不把一个清河镇扩张成无缝世界。

## 决策

### 1. 一个身份、一个子地图

`tile.qinghe.town` 同时是既有 world tile 的 canonical identity，也是**恰好一张**手工、可自由步行的
清河镇 town sub-map 的 identity。它不是第二个 tile、不是一组可生成实例，也不获得另一套 local-map ID。

玩家在镇内时，canonical world location 仍是 `player_tile == "tile.qinghe.town"`。镇内画面可以派生街巷、
建筑和楼层上下文，但 presentation 不得反向成为 canonical authority。其他 world tile 保持 macro-first；
只有“清河镇内 → 组建/恢复 caravan → 另一 world tile → 返回清河镇”的闭环通过后，才可另立 ADR 讨论第二张本地图。

### 2. 第一张图的范围与可证伪验收

第一张图最终必须在同一连续产品路径中支持：

1. 玩家以普通移动输入在有边界、有碰撞的清河街巷自由移动；缺失或非法 town context 必须 fail closed。
2. 现有六个手工建筑均有可达入口；云裳布庄与四海客栈至少保留两个可验证楼层，楼层切换必须同时改变
   碰撞、可见内容和可交互对象，离层 NPC 不得获得焦点。
3. 至少现有三名 public-safe NPC 与匿名 rival 有位置事实；日程只允许从 canonical day 和已声明状态确定性派生，
   不得由动画时间、帧数或随机 UI 自行推进。
4. 衣、食、住、行、娱乐各至少有一个**真实消费既有或另行同步授权规则**的玩家可见互动；“其他生活”只能在
   有明确 consumer、状态后果和负面用例时逐项加入。装饰、对白占位和假按钮不计互动密度。
5. 建筑、NPC、事件与犯罪中宣称“durable”的事实，离镇、存档、冷启动和返镇后必须恢复；没有 canonical
   形状和迁移契约的事实只能标为 transient，不得包装成持久生活模拟。

这是一张内容特化地图，不授权通用 town editor、site registry、寻路框架、批量 NPC 模拟器或第二地图模板。

### 3. canonical state、事务与持久化所有权

- GameState 是所有 durable gameplay facts 的唯一 canonical owner；所有变更只由已有或同步授权的
  Report/Event 经 validator/ledger 产 `WorldDelta`，再由 `Reducer.apply` 原子提交。
- SaveManager 只持久化提交后的完整 GameState 与既有命名 RNG 游标。若后续批次需要新的 town/NPC/building/event
  持久形状，必须在同一批次同步 schema、save version/migration、双方 CONTRACT 与 cold-reload tests；本 ADR 本身
  不暗加字段，也不把当前 transient coordinate 误报为持久状态。
- local-space position、focus、cutaway 和动画相位默认是 presentation state；除非后续显式迁移合同授权，冷启动可回到
  声明入口。NPC/building/event/crime 的 durable facts 不得借此一起重置。

### 4. town exit、caravan 与 return transaction

镇门/驿站等 declared exit 只发一个目的地明确的 exit intent。Main/authoritative coordinator 必须重新验证：

- 当前 canonical `player_tile` 是 `tile.qinghe.town`；
- exit 与目的 tile 是已声明、相邻且当前可达的；
- world-owned `TravelQuote` 与 skeleton 派生的唯一 `TravelOffer` 一致、合法且可提交；
- 当前状态允许行动。

验证成功才形成或恢复 caravan，并复用现有 `WorldGrid`、`TravelOffer`/`TravelResult`、`TravelResolver`、逐日
world/law/survival tick、资源消耗、world encounter、crime pursuit、reducer 与 save 权威。town 不复制路线、天数、
温饱、遭遇或追捕算法。失败、缺失或 stale receipt 必须保持 GameState、RNG cursors 与 save bytes 不变。

返程只有在同一 world transaction 已把 `player_tile` 提交为 `tile.qinghe.town` 后才可进入 town。Town context 必须
从提交后的 canonical snapshot 派生；不得用旧屏幕坐标、缓存 DTO 或素材内容重建 gameplay facts。

### 5. 目标暴力、通缉升级与六扇门

目标暴力沿用既有 interaction、combat 与 crime/law 合同，不新建平行 wanted 系统：

`disturb intent → target angry outcome → one automatic BattleReport → one witnessed CrimeEvent →
CrimeLedger.commit once → wanted_points/tier + tile law_heat + faction.six_doors heat → LawSim pursuit/capture`

- 玩家只选择已支持的战前准备/策略/接触政策；移动与战斗仍自动。renderer 只播放那一份已解析
  `BattleReport`，不得重算、补招或回写 core。
- 只有已提交的战斗结果和已声明 witness 判据才可产可入账 `CrimeEvent`；未见证结果停在 immutable receipt，
  不得调用 `CrimeLedger.commit`。同一暴力 transaction 必须得到稳定、唯一的
  `crime#NNNNNN`；重放、重复 signal、返镇或冷重载再次提交同一 instance 必须被 `CrimeLedger` 拒绝，不能二次加点。
- “GTA-like”只描述压力逐级上升的玩家体验；Jianghu 的唯一状态仍是现有 `wanted_points`/`wanted_tier`
  (`clean → suspect → wanted → notorious → kill_on_sight`)、所在 tile `law_heat` 与
  `wanted.heat_by_faction["faction.six_doors"]`。阈值和追捕仍由现有 registry/LawSim 权威决定。
- 已有六扇门追捕与 `resolve_pursuit` capture 后果可消费该状态。公堂、完整审判、监狱、赎金、没收和牢狱场景
  仍是后续独立合同；本 ADR 不用文案假装它们存在。

### 6. Report/Event 边界与 fail-closed 纪律

首个 runtime consumer 只能通过以下**职责边界**交互，不得共享可变 screen state：

- town/player input 产生 intent；intent 不是事实、不可存档。
- world travel 只消费既有 `TravelOffer` 并产生既有 `TravelResult`/committed receipt；town 只显示 receipt。
- battle authority 只产生一个 immutable `BattleReport`；town/battle renderer 只读回放。
- witnessed violence 只产生一个现有 `CrimeEvent`；`CrimeLedger` 是 exactly-once canonical commit authority。
- durable action 的 presentation receipt 必须绑定提交后的 state/hash 或既有等价引用；未提交 receipt 不得显示成结果。

负面用例是合同的一部分：缺失/非法 local context；玩家已在外地却请求 Town 投影；非法、过期或缺失 exit receipt；
重复 battle/crime event；renderer 尝试 resolve 或 mutate；无 provenance 的 asset。以上均须原子拒绝且不消费未授权 RNG。

### 7. map-lab 与素材准入

living-town map-lab 的 `present-map` 结果只是候选输入。进入 runtime 前必须有一份面向本 ADR consumer 的 admission
receipt，至少登记：精确 source locator/hash、作者或生成工具、provenance、license/使用边界、要回答的 decision question、
stop line、采用/拒绝项和目标 runtime path。不得 whole-merge 外部分支、从图片反推碰撞/入口/日程/玩法，也不得用候选图
冒充运行中地图。

美术和 UI 的目标下限是参考仓库 <https://github.com/mewamew/my_ai_town> 的整体视觉完成度；这是方向与验收基准，
不是复制其代码、素材、角色或设定的许可。PixelLab MCP/code path 可以制备候选，但每项都必须经过上述准入记录。
生成图、mockup、raw capture 只可作为 candidate 或 engineering evidence，不能单独证明 gameplay，也不能升级
Human Acceptance。

## 分阶段依赖图

- **Current — QINGHE-TOWN-CONTRACT-1**：本 ADR 与 skeleton/world/crime 三方 CONTRACT 同步；零 runtime、schema、ID、
  tag、asset 或 save 变更。
- **Ready — 最小 local movement/building seam**：先产出并消费一份通过 §7 准入的 `present-map` 具体布局 receipt，
  将其落实为 skeleton-owned、清河专用的显式 world-space geometry artifact；地图边界至少一轴大于原生 640×360 viewport，
  相机跟随玩家，玩家必须能跨越至少两个连续 viewport 区域抵达不同街区。随后在该同一布局上证明自由移动、碰撞、
  六个入口、两栋多楼层、同层 NPC 可见/可交互、invalid/away context fail closed。现有固定 640×360、全镇同屏的
  `QINGHE-DENSE-PROJECTION-A` 是必须保持不过此门的 negative control；仅复用其能力或改名不得通过 Ready。
  Ready 可先保持 local coordinate transient，但不能声称 return persistence。
- **Following A — bounded living-town state**：用同步授权的 canonical shape 和 reducer/save migration 接入最小 NPC 日程及
  衣食住行娱乐互动，证明 save/cold reload；不扩成通用模拟框架。
- **Following B — caravan depart/other tile/return**：复用现有 world travel/tick/resource/encounter/law authority，证明
  清河离开、到另一 tile、返回，并恢复 durable town/NPC/building/event/crime state。
- **Following C — targeted violence escalation**：接入 disturb→angry→automatic battle→exactly-once witnessed crime→
  graduated wanted→Six Doors pursuit/capture；依赖 battle/crime exactly-once seam 与 Following A 的持久化先绿。
- **Presentation/Human gate**：implementation exact-head lock 后另批连续真实输入、原生分辨率多帧、clean logs、完整
  New Game→town→caravan→return→save/cold reload；Human Acceptance 保持 NOT_RUN，直到用户或授权真人审阅完成包。

## 明确不决策

- 不授权第二张 local sub-map、无缝世界、程序地图、通用 `LocalMapSpec`、local seed/delta 或百 NPC 自由模拟。
- 不授权新 ID/tag/RNG stream/schema/save field；这些若为具体 Following batch 所需，必须以精确 consumer、迁移和测试
  另行同步，而不能从本 ADR 推断。
- 不授权手动战斗、公堂/监狱/赎金/没收/牢狱场景、Lore/canon 晋升或素材许可证豁免。
- 不声称现有 projection、测试、截图、PixelLab 输出或 map-lab handoff 已经满足本 ADR 的 playable/Human gates。
