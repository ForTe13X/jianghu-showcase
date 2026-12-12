# ADR-0013：清河镇单张生活地图试玩切片

状态：accepted · 2026-08-21 · supersedes ADR-0007 only for this isolated slice

## 决策

授权一个且仅一个手工清河镇本地空间投影，作为 `skeleton_lab` 的玩家可见试玩入口。它复用
`tile.qinghe.town`、既有 NPC/地点标签、`loot.qinghe.market_common` 与
`encounter.qinghe.duel_rival`，不新增 Lore canon、ID/tag、LocalMapSpec、程序生成、local seed/delta
子系统或第二张地图。

Town screen 只持有临时坐标和交互焦点；HP、背包、战绩、掉落、RNG 游标与战斗后果仍由现有
GameState、Reducer、RngService 和 SaveManager 负责。坐标可在冷启动时重置，必须在 UI/报告中明确。
战斗棋盘与 town 几何解耦，永远播放 Main 已解析的单份 BattleReport。

## 边界

- 一张有边界和碰撞的清河镇街区：主街、市场、客栈、茶棚、六扇门剪影。
- 2–4 个既有角色/地点投影，至少一个交互有可见反应；不得把未获准的秘密、提案或作者真相带入玩家面。
- 进入 Town 不改变 canonical state；搜刮、战斗、恢复和存档只走已有 public paths。
- 未来若要第二张图、通用 local-map API、局部位置持久化或新内容事实，必须另立 ADR。

## 验收

原生 640×360 连续流程必须能完成：New Game → Town 移动/交互 → 市场搜刮 → 自愿切磋 →
BattleReport 回放 → HP/loot/record 后果 → 菜单 → Continue 冷重载。Human Acceptance 与 polished
旁白视频仍由独立 presentation batch 判定。
