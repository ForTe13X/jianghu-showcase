# ADR-0018：商队中途地貌切片

- 状态：Accepted
- 日期：2026-09-18
- 范围：区域图上已经选定、但尚未提交的相邻出行路线

## 决策

用户要求商队中途子图应匹配周边 biome 与环境。首个落地是区域图中的一个**临时中途地貌切片**：
选择一条可达路线后，区域图在该路线的几何中点绘制 5×3 的小型 terrain vignette，并显示一枚商队。
切片左侧来自当前 tile 的已知呈现地貌；右侧只在目标 tile 已知时取该 tile 的呈现地貌，未知目标仍使用和
节点相同的灰雾。道路贯穿切片中央。

它不是一张可步行 local map，也不是新 world tile。它没有 id、seed、坐标、保存字段、碰撞、掉落或事件；
也不产生/预告 `WorldDelta`。选择只是已有「再按一次前往」确认的视觉披露，第二次明确输入仍交给既有
`TravelOffer → TravelResolver → WorldDelta → Reducer` 事务结算。

## 约束

- 只接受已经由区域图授予的 reachable target；不能由地图几何自行发现路线。
- 它只读 map projection 的 current/reachable/redacted 节点和既有 skeleton-side 地貌洗色；不读原始 tile、
  不加载内容、不查询存档、不碰 RNG。
- 未知目标的切片不得出现目标 tint、glyph、名称、tag、POI 或遭遇信息。漏登记地貌时退回雾色。
- PixelLab 生成的商队 PNG 仅是该临时标记的贴图。它不构成内容 ID 或交互锚点。

## 后续

2026-09-19：ADR-0019 已在用户明确要求后取代本节的「不可步行」限制，将本切片升级为可折返、可观察的
瞬态 JourneyScreen，并把既有 travel transaction 延后到「继续赶路」。本 ADR 的 biome 匹配、未知目标灰雾、
纯呈现商队素材与不新增 world authority 的约束继续有效；仍不授权 generator、`local_seed` 或通用
`LocalMapSpec`。
