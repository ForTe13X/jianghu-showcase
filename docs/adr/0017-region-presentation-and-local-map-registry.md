# ADR-0017：区域呈现、出行/商队活动与本地图注册表

- 状态：Accepted
- 日期：2026-09-17
- 范围：清河区域的整体呈现、biome 词库、出行与商队活动、镜头契约、可进入建筑的分隔与陈设、道具交互锚点

## 权威与取代关系

本 ADR 记录 2026-09-17 的用户产品决定，并在下列**精确范围**内取代旧决定；未点名的部分，
`PROJECT_CHARTER.md` 与既有 ADR 保持更高权威。

- **取代 ADR-0015 的"恰好一张 sub-map"上限**。ADR-0015 自己写明解除条件：
  「只有"清河镇内 → 组建/恢复 caravan → 另一 world tile → 返回清河镇"的闭环通过后，才可另立 ADR 讨论第二张本地图」。
  该闭环已由 `test_skeleton_main.gd::test_town_exit_caravan_encounter_return_and_cold_reload_preserve_living_state`
  覆盖并长期为绿（含冷重载后 living state 恢复），故解除条件成立，本 ADR 行使它。
- **不取代** ADR-0015 的其余任何一条：reducer-only canonical mutation、确定性自动战斗、同一 `BattleReport` 真实回放、
  `player_tile` 是唯一 world-location authority、presentation 不得反推 canonical fact、Human Acceptance 独立判定，全部继续有效。
- **不取代** ADR-0003/0007 对"程序生成 local map"的禁令。本 ADR 授权的是**手工授权图的注册表**，
  不是 generator、不是 `local_seed`、不是通用 `LocalMapSpec`、不是无缝世界。
- **不取代** ADR-0016 的空间战斗与生活视觉标准；新 biome 的战斗背景按那份标准验收。

## 决策

### 1. 本地图注册表取代"唯一一张清河镇"

`QingheTownLayout` 从"这个工程唯一的一张手工地图"改为**注册表里的第一条**。注册表的形状是：

- 一个 skeleton-local 的 `LocalMapId → 手工 layout` 闭表。每条 layout 仍是**全静态、全手写**的常量集
  （格网尺寸、道路矩形、建筑占地、门/楼梯锚点、碰撞、命名投影锚点），与今天 `QingheTownLayout` 逐项同构。
- 每条 layout 必须声明它所属的 world tile id。**一个 world tile 至多一张 local map**；
  local map 不是第二个 world identity，不进 `WorldTileState`，不获得自己的 save key。
- 注册表**不得**暴露 generator、seed、`LocalMapSpec`、路径求解器或运行期实例化入口。
  新增一张图 = 新增一个手写常量文件 + 它自己的可达性/锚点钉值测试，与今天新增一栋楼的成本同阶。

`player_tile` 仍是唯一 world-location authority。进入哪张 local map 由 canonical `player_tile` 决定，
**不由画面或玩家输入决定**；非法或缺失的 local context 一律 fail closed 回到宏观世界屏，不得兜底成清河。

### 2. 区域呈现先于第二张可步行图

第二张**可自由步行**的 local map 不是下一步。下一步是**区域呈现**：现在的世界屏是一列文字加一排按钮，
它既是旅途的全部画面，也是 biome 唯一的表达面。本 ADR 要求先把区域本身画出来：

- 区域视图是一张**手工**的清河区域图，按既有 7 个 tile 的 `coords` 摆位，画出地形、道路、河与关隘，
  节点用它们自己的 biome 语汇而不是同一颗按钮。
- 它是**纯呈现**：可见性仍只读 `visibility`/`known_pois`，未探明的格子不得因为画得好看而泄露地形；
  出行仍只经既有 `TravelOffer`/`TravelResolver`/`WorldDelta → Reducer`，区域视图不重算任何一天、任何一份资源。
- 区域视图不引入新的 world 字段。biome 是**呈现词库**，权威仍是 tile 自己的 `terrain`/`tags`。

### 3. biome 是闭表词库，不是新的 world 真相

新增 biome 一律走 `docs/ids_and_tags.md` 登记，并且必须同时给出：地形贴图、区域图上的节点语汇、
该 biome 的战斗背景（按 ADR-0016 验收）。**没有战斗背景的 biome 不得进入区域图**——否则玩家走进去会看到一张别处的背景。

### 4. 出行与商队活动

`town_exit_offer` 已经把"站在西门 → 报价 → 出发"闭合。本 ADR 把出行从一次瞬时跳转扩展为**有过程的活动**，
并且把这些过程钉死在既有 world transaction 上：

- 商队活动（结伴、护货、投宿、遇袭、改道）**只能**是一次已提交 world transaction 的**披露**与**分支选择**，
  不得成为第二套天数/资源/遭遇算术。任何一次活动都必须能回答："它改了哪一个 `WorldDelta`？"
  答不出来的活动不做。
- 活动的随机只走 `RngService` 的既有命名流；不新开流，不用全局随机。
- 缺失、过期、目的地不一致的报价或收据继续 fail closed：不移动、不推进日数、不消费资源、不提交半份 delta。

### 5. 镜头契约

今天的镜头是"每帧硬贴玩家、取整、按地图边界夹紧、zoom 恒为 1"。这是可验收的，也因此是**可以改的**——
但只能按契约改。本 ADR 声明镜头的公开形状为：

- 镜头目标是 `player` 的**纯函数**加一组声明过的偏移（朝向前瞻、室内收紧、出口提示），
  不得读 canonical state、不得掷随机、不得反过来影响碰撞或交互判定。
- 边界夹紧与整数像素落位是**硬约束**：像素画面上的半像素镜头会让整张图抖。任何平滑都必须在夹紧之前完成，
  最终位置仍取整。
- zoom 是闭集（当前 `1.0`；若开室内/区域档，必须是整数或 1/整数，并同棒更新钉值测试）。

### 6. 室内分隔、陈设与道具交互

- 室内平面（`partitions`/`INTERIOR_FURNISHINGS`/`expected_reachable`）继续是手工闭集。分隔要表达**房间用途**
  （前堂/后厨/账房/客房/库房），而不是把一个大房间随便切两刀；每次改分隔都要同步该平面的 `expected_reachable` 钉值。
- **道具今天没有交互，这是有意的**：`EXTERIOR_SCENERY` 与 `INTERIOR_FURNISHINGS` 的注释写明它们是
  "renderer vocabulary only, never content IDs, save fields or interaction anchors"。本 ADR 开一道**窄门**：
  道具可以获得交互，但必须显式登记为**命名交互锚点**（进 `docs/ids_and_tags.md`，走 `_near_kind` 的闭集词库），
  而**未登记的道具保持纯装饰**。不存在"所有箱子都能开"这种由美术层决定的交互。
- 道具交互的后果仍只经 reducer。一个能拿东西的箱子必须绑一张既有掉表，不得就地生成物品。

## 可证伪验收

1. 注册表存在且恰有一条时，清河镇的全部既有验收（可达性、门/楼层、八个命名投影、冷重载）逐项不变。
2. 区域图上，未探明 tile 的呈现与 ADR 之前的"问号"信息量**完全相同**（可用现有地形字形门扩写）。
3. 任一商队活动都能指出它提交的 `WorldDelta`；伪造/过期报价的反例仍 fail closed。
4. 镜头：同一 `player` 值两次调用得到同一位置；位置恒为整数；恒在地图边界内。
5. 任一登记过的道具交互，其后果在 canonical state 上可见；未登记的道具按下交互键无事发生。

## 非目标

不做无缝世界、不做程序生成地图、不做通用 `LocalMapSpec`/`local_seed`/persistent-delta 框架、
不做第二套天数/资源算术、不做由美术层决定的交互、不把区域图变成第二个 world authority。
本 ADR 不授权任何一张具体的第二张可步行地图——那需要在区域呈现与商队活动落地之后，按本注册表各自立项。
