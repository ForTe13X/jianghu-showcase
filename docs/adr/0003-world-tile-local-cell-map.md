# ADR-0003：三层地图范式（world tile + local cell + micro scene）

状态：partially superseded · 2026-07-02 · **Local cell / seed + delta 的首版范围由 ADR-0007（2026-08-05）取代；World tile 与战斗棋盘解耦仍有效**

## 决策

- **World tile（20x20 起步）**：宏观状态容器（地形/势力/治安/热度/传闻/POI/掉落池/巡逻），每日轻量 tick；负责路线、风险、追捕、经济、时间。
- ~~**Local cell map（历史首版范围）**：`WorldTileState + EntryContext + seed → LocalMapSpec`，砍价版三张手工图。~~ **ADR-0007 已取代这项承诺**：当前没有 `EntryContext`/`LocalMapSpec` 实现，也不预留通用框架；只有宏观 tile 的真人实验失败后，新 ADR 才可授权一张可整目录删除的空间版 vs 两按钮对照。
- **Micro scene**：室内/井底/藏经阁等具体内容需求未来可单独立 ADR；本标题不自动授予框架预算。
- ~~**持久化 = seed + delta（历史 local-cell 范围）**。~~ ADR-0007 已取代该首版范围；当前不新增 local-map seed、persistent delta 或相关存档形状。
- 战斗棋盘**不是**局部地图的裁剪：局部地图地形 tag → arena 拓扑模板的显式映射表（见 ADR-0005 与 combat lab CONTRACT），两层地形表示解耦。

## 理由

RimWorld（tile=战略状态）+ Stoneshard（传闻/远方地牢/非等级锁）+ ZERO Sievert（出行-搜刮-撤离循环）的组合是最适合单人开发与通勤 farm 的开放世界范式；比无缝大地图轻一个量级，且天然匹配"信息门槛而非等级墙"的自由度设计。
