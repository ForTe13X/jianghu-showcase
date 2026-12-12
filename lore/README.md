# Lore authoring foundation

这是一个可为空的作者侧 Lore substrate。它定义入口、权限边界和机器可验证的最小 record 形状；不携带任何人物、地点、事件、器物、proposal、canon、player view 或 runtime corpus。

## 目录

- `schema/source_record.schema.json`：来源身份、locator、license 与 authority 元数据。
- `schema/claim_record.schema.json`：声明、source refs、状态与 authority 元数据。
- `data/`：后续 author/proposal workspace 的可选输入目录；当前为空且不由 foundation admission 创建。
- `tools/lore_graph.py validate-foundation`：只读、确定性的结构与权限校验。

## Authority boundary

`author → proposal → canon → player → runtime` 是单向消费边界；`human` 是独立裁决状态，不是机器验证结果。foundation validator 只报告结构，不升级 authority、不写入 player/runtime、不宣称 human pass。空 workspace 的成功结果表示“没有待验证记录”，不是世界真相为空。

所有 source record 必须声明 `provenance.locator` 与 `provenance.license`；外部来源可以被描述，但本 foundation 不携带外部 source corpus。ID/tag 使用现有 [`docs/ids_and_tags.md`](../docs/ids_and_tags.md) 的英文 snake_case 规则；本批不新增 ID/tag。

## 验证

```text
py -3.12 tools/lore_graph.py validate-foundation --root . --strict
py -3.12 -m unittest tools.tests.test_lore_graph
```

validator 对不存在的 `lore/data/sources.json` 与 `lore/data/claims.json` 视为空数组；若文件存在，按 schema、ID 唯一性、source closure、provenance、authority stop lines 逐项校验。任何 canon/player/runtime record、机器自报 human pass、坏 ID、未知 source ref 或缺 license/locator 都 fail-close。
