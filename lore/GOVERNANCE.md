# Lore governance

## Layers

| layer | meaning | foundation validator |
|---|---|---|
| `author` | 作者工作材料 | 可验证结构；不自动公开 |
| `proposal` | 待审提案 | 可验证结构；保持 contested/draft |
| `canon` | 经人工接纳的世界事实 | 本 foundation 不携带、不晋升 |
| `player` | 玩家已取得知识 | 不由 source visibility 自动生成 |
| `runtime` | GameState/Reducer 状态 | 不由 Lore validator 写入 |
| `human` | 人工验证或裁决 | 机器不得伪造 `passed` |

## Admission rules

- 新 record 必须使用英文 snake_case ID，且不复用已删除 ID。
- source 的 locator/license 是 provenance contract；许可证未知必须显式写 `unknown`，不能省略字段。
- claim 只能引用同一 workspace 的 source IDs；复制、转述、同一 source 的多份记录不自动增加独立票数。
- `canon`、`player`、`runtime` records 不属于 foundation-only corpus；需要另开的 admission、contract、Reducer 或人工裁决 baton。
- `human_validation=passed` 是外部事实声明，不由本工具产生；foundation validator 对它 fail-close，避免机器结果被误读为人工通过。
- validator 不写文件、不重排 authored data、不生成 build/wiki/player projection。

## Stop lines

遇到 schema 扩展、`same_as`/union-find、通用 `negates`、坐标/可达/安全/健康/经济数值、player disclosure、runtime binding 或 canon decision 时停止 foundation batch，转交专门 owner。
