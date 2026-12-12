# core_lab STATUS

## 已知问题

- v7 的 core 步是 envelope identity；`qinghe_town` 状态语义与 v6→v7 专用迁移器仍由 skeleton 拥有。
- v5 legacy tiles without capacity intentionally migrate to explicit `{}` and therefore never regenerate; this is preservation, not an inferred recovery policy.

## A170 当前修复（2026-09-11）

- 已复现 `2^53+2` 可读前态减一后产生不可冷读 JSON 的问题。保存现在先验证同一 JSON 文本的版本与 StateHash，再触碰目录、tmp 和三槽。
- 定向 SaveManager 49/49；Main 的大整数拒绝、相邻安全值、终局与轮转后故障恢复用例通过。全量门、独立审查及实际 PR 状态由 [A170 交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-cleanup-20260911/)分别记录；本段不等于已合并或 Human Acceptance。
- 信封仍为 v7，状态迁移仍由消费层拥有；未改变三槽恢复协议或引入新格式。

## 本次交付

- `SaveManager.CURRENT_SAVE_VERSION` 与 schema authority 同步升至 7；信封键、哈希口径和三槽轮转不变。
- v6→v7 内建步只做 envelope identity；真实 v6 fixture 与 cold-resave 门证明消费层迁移后可写回 v7。

## 下次建议

- 后续持久化形状变更须继续 bump 版本并注册完整线性链。
- 若要改变 legacy regeneration，先授权独立迁移政策并证明 cold-load player consequences。

## 不要做

- 不要在 core 中写入或推断 world tile 字段。
- 不要将 v5 saved stock 当作 capacity 或在 core 层夹带 world 内容默认值。
