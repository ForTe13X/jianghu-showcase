# world_tile_lab STATUS

## 当前邻格入口

2026-10-19：竹道东口与东郊西口提供首对可互相验证的来源port及道路延伸。
元数据仅描述人体原点、足点转换、通道、落点和朝向；不拥有旅行成本或RNG。
其他十七格不产生隐含出口，原TravelResolver报价与旅行保持原语义。
来源与完整碰撞通道测试经Q9严格资格及完整回归通过；真实Main原生往返、独立冷继续和完整中文成片均已关闭通过。
范围仍是首对来源入口，既有野外HUD与整体美术不由这些结果认证；
见[当前集成状态](../../game/STATUS.md)及[契约](CONTRACT.md)。

## 已知问题

- 2026-10-14：`WorldQingheHexRegion` 定义十九格、42 条无向接边的显式 axial-six 来源；一格容纳多处地点。旧 square-four 默认和既有旅行/RNG 语义保留。来源/拓扑、升级候选、真实旧 v11 fixture 和 Main CAS 测试通过；2042源码两分辨率原生连续旅行均完成四段邻接旅行/七天/三个新格，同源全量207 suites/3,788 tests/153,461 assertions通过。最终一行Main入口修复另在3bea快照通过四相关套件252 tests，未重跑全量/录像；见 [当前状态](../../game/STATUS.md)。
- A167（2026-09-11）：PR16 审计已适配 capacity v2；authored 第0/30/60/120天总量均216，合成 control=10、drain=9/7/6/6。专项10/10通过；旧无上限报告已限定为历史，见 `evidence/resource_semantics_audit.md`。


- v5 迁移的 explicit empty capacity 有意禁用资源恢复；不会从玩家库存或当前内容猜测上限。
- `WorldTick` rejects a malformed tile batch before emitting any delta, including when an earlier lexical tile is valid.

## 下次建议

- 若需给旧存档恢复资源，须另立迁移政策与玩家影响证据。
- Keep negative evidence for at-cap, empty-capacity, malformed-batch, lexical output, and zero-RNG regeneration behavior when changing this seam.

## 不要做

- 不要把 over-cap clamp，也不要把 regeneration 改回无上限 add。
- 不要 return a prefix of deltas after a bad tile or add hidden RNG to deterministic regeneration.
