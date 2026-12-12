# ADR-0019：可折返的中途旅途本地图

- 状态：Accepted
- 日期：2026-09-19
- 范围：相邻 world tile 之间，从确认路线到既有 travel transaction 提交之前的玩家可见过程

## 决定与取代关系

用户要求区域图采用类似 RimWorld 星球表面的分块阅读方式，并把「选择路线 → 进入中途 tile 子图 →
遭遇 → 抵达」做成完整过程。本 ADR 在这一精确范围内取代 ADR-0018 的「中途切片不可步行、第二次输入
直接提交出行」限制；ADR-0018 的可见度遮蔽、周边 biome 匹配、纯呈现商队素材与不复制出行算术继续有效。

## 决策

### 1. 区域图是曲面上的地貌分块

现有七个 tile 仍按 authored `coords` 投影，边仍只来自投影给出的可见邻接。每个已披露节点增加六边形
地貌面、明暗切面与曲面等高线，让区域图读成星球表面的一小块；未知 tile 继续统一使用灰雾，不泄露其
地貌。六边形、曲率与等高线都是 presentation，不能发现边、授予移动或产生 world fact。

### 2. 第二次路线确认先进入 JourneyScreen

世界屏第一次激活仍只选中路线，第二次明确激活进入 `JourneyScreen`。清河镇声明出口通过同一入口进入。
此时 canonical `player_tile`、日数、温饱、RNG 游标与存档逐位不变；玩家可以在 38×13 的中途地貌切片中
移动商队标记、观察道路和营火，也可以折返。

切片左侧取当前 tile 的 `terrain`，右侧仅在目标已披露时取目标 `terrain`；目标未知时名称与地貌都保持
灰雾。地表纹理只由局部坐标哈希决定，不消费 `RngService`。

### 3. 继续赶路提交既有原子事务

`JourneyScreen` 的「继续赶路」只发既有 `move_requested(target_id)` 意图。Main 随后调用原有
`SkeletonGameState.move_to`，由 `TravelOffer → TravelResolver → WorldDelta → Reducer` 一次性结算日数、
温饱、落位、可见度与 world tick，并沿既有 named RNG 流决定 ambient encounter / pursuit。命中遭遇时进入
既有 battle 装配、确定性 resolve、战果落账与返回屏；未命中则到达目标对应的 world/town 屏。

旅途图不保存「走到一半」的 canonical 状态。程序在提交前退出或折返，冷启动仍从出发 tile 开始；提交后
沿用现有移动即存盘纪律。这样没有半份 `WorldDelta`、半天资源或第二套遭遇算术。

## 可证伪验收

1. 进入 JourneyScreen 前后 StateHash、存档字节与 RNG 游标不变。
2. 未知目标在区域六边形与旅途右半区都不出现名称、terrain 或 encounter 信息。
3. 折返回到来源屏且不提交移动；继续后所得 state/encounter 与直接调用既有 `move_to` 完全相同。
4. 清河镇出口与世界区域图都经过 JourneyScreen；命中遭遇后仍使用既有 battle seam，返回后位置已落在目标 tile。
5. 力竭、终局、非邻接或过期路线不能进入 JourneyScreen，也不能消费 RNG 或写存档。

## 非目标

本 ADR 不引入旅途存档字段、world tile id、程序生成 world/local map、独立 travel seed、第二套资源结算、
可搜刮营火或由地貌画面决定的遭遇。中途移动是瞬态观察；将来若要让营火、护货、投宿或改道产生后果，
仍须按 ADR-0017 指出它提交的具体 `WorldDelta`。
