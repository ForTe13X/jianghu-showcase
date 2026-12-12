# 区域呈现与本地图程序（ADR-0017 的执行计划）

> 本文是计划，不是收据。每一阶段的验收以它自己那一棒的测试与 CONTRACT 为准。
> 权威决定见 `docs/adr/0017-region-presentation-and-local-map-registry.md`。

## 0. 今天的实际起点（改之前先量）

| 面 | 现状 | 权威位置 |
| --- | --- | --- |
| 区域 | 7 个 tile（town / bamboo_forest / ruin ×2 / camp / hill / mountain），世界屏是一列文字加一排按钮，节点带 12px 地形字形，未探明一律问号 | `world_tile_lab/data/tiles/*.json`、`world_map_panel.gd` |
| 出行 | `town_exit_offer` DTO → `TravelOffer` → `TravelResolver` → `WorldDelta → Reducer`；往返 + 冷重载已有绿测 | `skeleton_lab/CONTRACT.md` Following B1、`test_skeleton_main.gd` |
| 镜头 | 每帧硬贴玩家、`roundf` 取整、按 `MAP_SIZE` 夹紧、zoom 恒 1、无平滑无前瞻 | `qinghe_town.gd::_camera_target_for` |
| 室内 | 8 个平面，`partitions` 是矩形墙，`INTERIOR_FURNISHINGS` 每件占 1 格实心，`expected_reachable` 逐平面钉死（116/123/121/154/153/158/144/168） | `qinghe_town_layout.gd` |
| 道具 | **零交互**。室内外道具都写明"renderer vocabulary only, never content IDs, save fields or interaction anchors" | 同上 |
| 交互词库 | `_near_kind` 闭集：`door_in` / `door_out` / `stairs_up` / `stairs_down` / `talk` / `market` / `rival` / `housing_rest` / `town_exit` | `qinghe_town.gd` |

**三条不会变的红线**：canonical 状态只由 reducer 改；随机只走 `RngService` 命名流；presentation 不得反推 world fact。
下面每一阶段都在这三条之内。

## 1. 阶段与顺序

顺序不是偏好，是依赖：区域图要先有 biome 语汇，biome 要先有战斗背景，商队活动要先有区域图可站，
第二张可步行图要先有商队活动把人送到那里。

### S1 · 镜头契约（最小、可独立交付）

把 `_camera_target_for` 从"一个函数"升为"一份契约"：纯函数、整数落位、边界夹紧，在这三条之上加
朝向前瞻与室内收紧两个声明过的偏移。

- 做：把偏移表做成闭集常量；平滑（如果加）必须发生在夹紧**之前**，最终仍取整。
- 不做：zoom 变化不在本阶段（它会同时改 HUD 的 640×360 钉值）。
- 验收：同一 `player` 两次调用同一结果；结果恒为整数；恒在边界内；室内/室外偏移各有一条钉值。
- 风险：镜头一动，所有依赖屏幕坐标的截图门都要重拍。先跑一遍截图清单。

### S2 · biome 词库 + 战斗背景配对

- 做：为现有 6 种非城镇地形各确认一张战斗背景（今天竹林/破庙各有一张，其余在回落）；
  新 biome 一律"地形贴图 + 区域节点语汇 + 战斗背景"三件齐了才登记。
- 验收：任一 tile 的任一遭遇，背景与该 tile 的 `terrain` 一致；缺背景的 biome 进不了区域图。

### S3 · 区域图（本程序的主菜）

把世界屏的"按钮列"换成一张手工区域图：按 `coords` 摆位，画地形、道路、河与关隘。

- 做：一张手工区域底图 + 每个 tile 的节点语汇；路线是画出来的连线，不是求解出来的。
- 边界：可见性只读 `visibility`/`known_pois`；未探明格子的信息量必须与今天的问号**完全相同**。
- ~~边界：`%Box` 的子节点清单与折叠线坐标被 D-21 的两道门钉死……**先决定这件事，再动手**。~~
  **实测推翻（2026-09-18）**：路线图面板挂在 `NeighborsBox` 下，**不是 `%Box` 的直接子节点**，
  BOX_CHILDREN drift 门碰不到它；真正的预算约束只有折叠线（当时实测面板 620x108；2026-09-19 HUD
  地图页先重构为 548x236 区域六角图；WORLD-MAP-PLANET-V1 又把它扩成 620x250 全幅世界视口，
  允许地图页独占首屏主体，不再要求详情与全部操作同时挤在折叠线上方）。
  这条计划写的时候是从文档推的，没去读挂载位置——**下次先读挂载位置**。
- 同一处的第二个推翻：地图**早就按真实 `coords` 摆位**了（`col = coords.x - min_x`），
  「按 coords 摆位」不是待办。缺的是地表表达。
- 验收：扩写现有地形字形门；新增一条"区域图不泄露未探明地形"。

### S4 · 出行与商队活动

在 S3 的区域图上，把出行从瞬时跳转变成有过程的活动。

- 做：结伴 / 护货 / 投宿 / 遇袭 / 改道。每一项都必须能回答"它改了哪个 `WorldDelta`"；
  答不出来的不做。随机走既有命名流。
- 边界：不新开天数或资源算术；活动只是已提交 transaction 的披露与分支。
- 验收：每项活动一条正例 + 一条过期/伪造报价的 fail-closed 反例。

**先行呈现（ADR-0018，2026-09-18）**：路线首次确认时已加入一个临时中途地貌切片。它以当前和已知目的地的
区域呈现地貌拼接，未知目的地保持灰雾；商队贴图只标记路线中点。该项没有 transaction 后果，因而不是本节的
结伴/护货/投宿/遇袭/改道活动，也不替代每项活动需要对应 `WorldDelta` 的要求。

**可玩竖切（ADR-0019，2026-09-19）**：第二次路线确认不再直接提交，先进入 38×13 的 JourneyScreen；
玩家可移动观察、折返，或继续赶路。继续才调用原 `move_to`，因此 encounter / pursuit / battle / 到达 / 存盘
仍是一条既有权威链。区域图同时增加曲面六边形分块；两项都保持未知目标灰雾与零新 world 字段。

**地图与 HUD 呈现扩展（2026-09-19）**：世界屏用固定顶栏承载地点、日数、气血/温饱、资源和法度，
顶部紧凑页签把地图、武学、行装、事务拆成四个呈现页。地图页现为 620×250 的全幅星球视口：

**WORLD-MAP-CHINA-V2（2026-09-19）**：全幅视口的地表改为一张 688×384 连续中国地理概念图；旧版
独立 biome 六边贴图不再铺满世界。77×41 小六边格逐格采样同一张连续底图，以像素式地形原子组成
完整河网、山系和海岸；放大 3× 时提高边线可见度。
历史结构以宋代《禹迹图》的 north-up 河流/海岸逻辑为骨架，以清代黄河、运河手卷的平面水系、正面山体和
小型城郭作为表现语汇。它不声称某一朝代的行政边界；详细参照与禁区见 `WORLD_MAP_VISUAL_REFERENCE.md`。

**WORLD-TILE-DIVE-V1（2026-09-19）**：七个清河真实地点移入东部黄河下游走廊；每个 atomic world cell
先获得 deterministic 76×26 dummy sub-map。双击空白格下潜，详图支持拖曳跨格与局部缩放；道路、水系与
地貌以 global local-coordinate 生成，因此跨 atomic 边界连续。建筑、环境物和 NPC role 目前只作密度与构图
占位；进入/观察不发旅行 intent、不创建碰撞/战利品/遭遇/存档字段。后续逐格 authored populate 必须另立契约。
椭圆 limb、经纬参考和 PixelLab 原生 64px biome 组成 dummy 世界场，七个 authored 地点叠在其上；格内只留地名或 `?`，脚程、可见度、匪患、内力和战绩
仍从既有 DTO 投影到路线详情/可访问名称。未知目的地在可见文字、tooltip、accessibility 三处都只给 `?`。
dummy cells 无 id/按钮/焦点/邻接/state/save/RNG；空白区拖曳、滚轮缩放与 reset 只改瞬态 camera。
这些页签不加载数据、不改 intent，也不增加 world fact；倒地时仅把既有服药/Rally 控件提到地图之前，
让可逆恢复和永久代价同屏比较。

### S5 · 室内分隔与陈设

- 做：让分隔表达房间用途（前堂 / 后厨 / 账房 / 客房 / 库房），陈设按用途成组，而不是沿墙摆一圈。
- 边界：每改一次分隔或家具位置，同步该平面的 `expected_reachable` 钉值与 density 测试；
  门、楼梯、床、NPC 的可达性不得被家具挡住。
- 验收：8 个平面的 flood 计数逐个更新并全绿；每个平面的锚点仍可达。

### S6 · 道具交互（窄门）

- 做：把**少数**道具登记为命名交互锚点，进 `docs/ids_and_tags.md`，并入 `_near_kind` 闭集。
  第一批建议：水井（补水）、告示板（读通缉）、货箱（绑既有掉表）、灶台（做饭）。
- 边界：**未登记的道具保持纯装饰**。不存在"所有箱子都能开"。后果只经 reducer，箱子不得就地生成物品。
- 验收：登记过的道具，其后果在 canonical state 上可见；未登记的道具按交互键无事发生。

### S7 · 第二张可步行本地图

只有在 S3+S4 落地之后才立项，并按 ADR-0017 的注册表各自开棒。**本程序不预先授权任何一张具体的图。**

## 2. 每阶段的契约触点

| 阶段 | 要同棒改的 CONTRACT / 门 |
| --- | --- |
| S1 | `skeleton_lab/CONTRACT.md` 镜头段；截图门重拍 |
| S2 | `docs/ids_and_tags.md`；ADR-0016 的背景验收 |
| S3 | `skeleton_lab/CONTRACT.md` 的路线图段；只有折叠线坐标门（面板不是 `%Box` 直接子节点，BOX_CHILDREN 门无关） |
| S4 | `world_tile_lab/CONTRACT.md` 的 caravan 段；`skeleton_lab` Following B1 |
| S5 | `skeleton_lab/CONTRACT.md` 的 interior 钉值；`test_qinghe_town_density.gd` |
| S6 | `docs/ids_and_tags.md`；`skeleton_lab/CONTRACT.md` 的 `_near_kind` 闭集与 scenery 注释 |

## 3. 已知会痛的地方

- ~~**区域图 vs `%Box` 两道门**……先谈形状。~~ **不成立**（见 S3）。留着这一条是因为它记录了一个更普遍的教训：**本文第 0 节说「改之前先量」，而这一条自己是从文档推出来的**——量的是 CONTRACT 的文字，没量挂载位置。计划里的「会痛的地方」同样要先量再写。
- **镜头一动，截图全变**：S1 看起来最小，但它的下游最宽。
- **`expected_reachable` 是手算不出来的**：改分隔时用脚本 flood 一遍再回填，不要猜。
- **biome 没背景就别上图**：玩家走进一张别处的背景，比看到一颗朴素按钮更糟。
- **道具交互一旦开成通配就收不回来**：闭集登记是这道门唯一的锁。
