# world_tile_lab STATUS

## 已知问题

- A167（2026-09-11）：PR16 审计已适配 capacity v2；authored 第0/30/60/120天总量均216，合成 control=10、drain=9/7/6/6。专项10/10通过；旧无上限报告已限定为历史，见 `evidence/resource_semantics_audit.md`。


- v5 迁移的 explicit empty capacity 有意禁用资源恢复；不会从玩家库存或当前内容猜测上限。
- `WorldTick` rejects a malformed tile batch before emitting any delta, including when an earlier lexical tile is valid.

## 下次建议

- 若需给旧存档恢复资源，须另立迁移政策与玩家影响证据。
- Keep negative evidence for at-cap, empty-capacity, malformed-batch, lexical output, and zero-RNG regeneration behavior when changing this seam.

## 不要做

- 不要把 over-cap clamp，也不要把 regeneration 改回无上限 add。
- 不要 return a prefix of deltas after a bad tile or add hidden RNG to deterministic regeneration.
