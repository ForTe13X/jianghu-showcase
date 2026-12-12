# World resource audit — 当前 capacity v2 复验（2026-09-11，A167）

本次复验基于实际 main `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b`（tree `05009e883334513da79db78f9876f4631639dbbf`）
与原 PR #16 `50145a8b042a56d80dcf297d4149f513aeb5a6d3` 的隔离合并候选，Godot 4.6.2.stable.official.71f334935。
这是审计工具的技术证据；不是闭环玩法、视觉、源素材采用或 Human Acceptance。
原始复验记录位于 `D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-cleanup-20260911/`，
见 `CLI_RESULT.json`、`GATES_RESULT.json` 和 `tests/`。最终提交与实际合并结果以 PR #16 的回读为准。


- 当前容量规则来自已落地主干：authored stock 初始即容量；有恢复空间时，仅在严格 `current_day < respawn_day`
  窗口内恢复至上限；explicit empty capacity 不恢复；不 clamp 非法 over-cap 输入。
- 七个 authored tile 在第 0/30/60/120 天总量均为 **216/216/216/216**，各 tile 无净增量。
  `regen_window_tile_count=2` 只描述时间窗口，不能解释成满容量 tile 实际发生再生。
- 合成库存/容量均为 10，排空 4，deadline=3：control 最终为 **10**；第 0/2/3/4 天排空后最终为 **9/7/6/6**。
  时间推进、输入不变、完整坏 batch 拒绝及零 RNG 消耗均有专项检查。
- 两次 CLI 输出完全一致：**12659 bytes**，SHA256 `33da3f8b1e34af8f92f6dc83439f24cff2a30dd1eaf899d63d83dc96f48f5e7c`。
  world 专项 **10/10、325 assertions**；原候选在当前 main 上为 2/6，通过修复消除了四个容量形状失败。
- 代码只补充审计 fixtures 的 `resource_capacity` 并同步预期，没有修改 WorldTick、Reducer、存档或 authored 内容。

## 历史记录边界

以下原文完整保留，描述原基线 `8432dcc` 上的旧实验。其 **216→316、无容量上限、control=13**、
旧 SHA/测试数字及“未来 v6/capacity 迁移”建议均为历史信息，不代表当前主干规则、当前待办或本次验收。

---

# WT-RESOURCE-SEMANTICS-1：现有资源恢复语义审计

> 基线：`main@8432dcc7f810424f32289caa3ba20c23e484a1bc`。本报告只量化现有
> `WorldTick.day_tick -> Reducer.apply` 行为，不修改规则、tile 数值、存档或玩法。

## 结论

七张 authored tile 在 day 0 共有 `216` 单位资源。其中只有两张 tile 处于恢复窗口，另外五张从
day 0 起便不恢复。总量在 day 30 达到 `316`，并在 day 60、day 120 保持 `316`。

因此，当前实现应准确描述为：

> `resource_pools` 在一个有限的绝对日历窗口内无 capacity clamp 地每日增长，并在
> `current_day >= respawn_day` 后永久停止；它不是无限期生产。

现有风险不是“时间越长资源便无限增长”，而是四个概念尚未分离：

- authored 初始量没有被解释为 capacity；
- 未发生 drain 的资源也会在窗口内继续增长并超过 authored 初始量；
- drain 不会重置或延后 `respawn_day`；
- 在 deadline 当日或之后发生的 drain 永远不会恢复。

本报告只是现状证据，不构成 capacity 数值、恢复率或 respawn 规则的调参提案。

## 方法与证据

审计器加载全部七张 `data/tiles/*.json`，从同一份 day-0 canonical state 分别独立推进
`0/30/60/120` 天。每一天只调用现有管线：

```text
WorldTick.day_tick(state, rng)
    -> Array[WorldDelta]
    -> Reducer.apply(state, deltas)
```

另使用一张 audit-only synthetic tile，把相同的 `-4` drain 分别放在 deadline 前、deadline 当日和
deadline 后，观察实际恢复量。Synthetic fixture 始终保持资源量非负，不写回内容或存档。

| 项目 | 结果 |
|---|---|
| Runner SHA-256 | `3ac69c910e296194c80d4a6219847b51d2bf22b79adf505aa54134d4c48ba6e9` |
| Test SHA-256 | `65f993a7e9288f13868fea74ef6d9d56bd9c1c32af69533bd67cf4de9cd23178` |
| Deterministic JSON SHA-256 | `9a51c338d9bc65abead654c241f0bd6cf945b17ce3c5bff28b6fc74d9140d43e` |
| JSON 大小 | `12674` bytes |
| CLI 独立双跑 | exit 0；逐字节相同 |
| Focused GUT | `6/6` tests，`301` assertions，0 failing |
| GDScript check-only | 2 files，0 fail |
| 源码副作用 | 验证容器不写源码；稳定 `.gd.uid` 随脚本一并交付 |

## 七张 authored tile

“Active”仅表示 audit 起点满足 `current_day=0 < respawn_day`，不表示永久再生。

| Tile | `respawn_day` | Day-0 分类 | Day 0 | Day 30 | Day 60 | Day 120 | 变化原因 |
|---|---:|---|---:|---:|---:|---:|---|
| `tile.qinghe.abandoned_escort` | 0 | inert | 23 | 23 | 23 | 23 | 从 day 0 起不满足恢复条件 |
| `tile.qinghe.bamboo_road` | 20 | active | 35 | 75 | 75 | 75 | 2 种资源 x 20 个 eligible days = `+40` |
| `tile.qinghe.blackwind_foothill` | 0 | inert | 25 | 25 | 25 | 25 | 从 day 0 起不满足恢复条件 |
| `tile.qinghe.mass_grave` | 0 | inert | 24 | 24 | 24 | 24 | 从 day 0 起不满足恢复条件 |
| `tile.qinghe.ruined_temple` | 0 | inert | 13 | 13 | 13 | 13 | 从 day 0 起不满足恢复条件 |
| `tile.qinghe.stone_buddha_cliff` | 0 | inert | 16 | 16 | 16 | 16 | 从 day 0 起不满足恢复条件 |
| `tile.qinghe.town` | 30 | active | 80 | 140 | 140 | 140 | 2 种资源 x 30 个 eligible days = `+60` |
| **合计** | - | **2 active / 5 inert** | **216** | **316** | **316** | **316** | **day 30 后 plateau** |

| Horizon | 总资源 | 相对 day 0 | 解释 |
|---:|---:|---:|---|
| 0 | 216 | 0 | Authored 初始库存 |
| 30 | 316 | +100 | Bamboo `+40`，town `+60` |
| 60 | 316 | +100 | 所有恢复窗口均已关闭 |
| 120 | 316 | +100 | 继续推进 60 天仍无新增 |

这组读数明确拒绝“所有七张 tile 都会增产”的表述：当前只有两张 active，五张 inert。

## Synthetic deadline matrix

Synthetic 参数为 authored stock `10`、standard drain `4`、`respawn_day=3`、观察到 day 5，
每个 eligible tick `+1`。`WorldTick` 在 tick 开始时检查 `current_day < respawn_day`，因此 eligible
days 恰为 day `0、1、2`；day 3 已经关闭。

| Case | Drain 时点 | 相对 deadline | Drain 后 | 剩余 eligible ticks | 实际恢复 | Day-5 终值 | 相对 authored stock |
|---|---:|---|---:|---:|---:|---:|---:|
| Control，无 drain | 0 | before | 10 | 3 | +3 | 13 | +3 |
| Day-0 drain | 0 | before | 6 | 3 | +3 | 9 | -1 |
| Day-2 drain | 2 | last tick before | 6 | 1 | +1 | 7 | -3 |
| Day-3 drain | 3 | at | 6 | 0 | 0 | 6 | -4 |
| Day-4 drain | 4 | after | 6 | 0 | 0 | 6 | -4 |

矩阵证明两个彼此独立的问题：

1. **无 capacity clamp**：control 没有发生消耗，库存仍从 10 增至 13。
2. **绝对 deadline，不是消耗后 respawn**：同样 drain 4，越晚发生可获得的恢复越少；deadline 当日及
   之后完全不恢复。

所以 `respawn_day` 当前更接近“增长截止日”，不是“耗尽后的重生时间”或“每次采集后的冷却”。

## 本证据没有证明什么

- 不证明存在无限期生产；day 30-120 已实测 plateau。
- 不证明 authored 初始库存就是合理 capacity。
- 不证明 `respawn_day` 应保留绝对日历语义。
- 不提出新的 capacity、regen rate 或 cooldown 数值。
- 不改变当前商品产出、搜刮收益或玩家策略。
- 不授权修改 skeleton、save 或 canonical state。

Authored horizon 是 gross-supply audit，不含玩家消费策略；synthetic matrix 是机制边界，也不是完整经济闭环。
当前产品路径已经通过搜刮消费 `resource_pools`，故本报告也不使用“零消费者”这一陈旧口径。

## Owner 后续迁移边界

如果 owner 决定把 current stock / capacity / regen / respawn schedule 正式拆开，这不是仅改
`WorldTick` 的局部修补。完整 `world.tiles.*` 已进入 canonical state 和现有 v5 save，至少需要：

1. 定义 current stock、capacity、regen rate 与 respawn schedule 各自的权威来源。
2. 将 save/game-state 从 v5 升至 v6，并为旧 `world.tiles.*` 提供确定性的显式迁移。
3. 同步更新 `WorldTileState` 字段表、loader、`to_dict`、schema version、JSON schema、seed 内容与 drift tests。
4. 同步更新 skeleton 的新游戏播种、state validation、world grid 重装配、save round-trip 与迁移测试。
5. 最后再调整 `WorldTick`，并重跑长期模拟及本审计。

不应在读取旧存档时悄悄用当前磁盘 tile JSON 补 capacity：同一个旧存档会随安装内容版本得到不同状态，
破坏存档可重放性。也不应未经策略决定就把旧 current stock clamp 到 authored 初始量，这可能抹掉合法的
既有库存。

## 建议回填摘要

> 当前七张 authored tile 在 day 0 为 `2 active / 5 inert`，资源总量
> `216 -> 316(day30) -> 316(day60) -> 316(day120)`。现实现不是无限期生产，而是
> `current_day < respawn_day` 的有限绝对窗口内、无 capacity clamp 地每日 `+1`；窗口结束后永久冻结。
> Synthetic drain matrix 进一步证明：未 drain 的库存可超过 authored 初值，而 deadline 当日或之后的
> drain 永不恢复。当前只冻结证据、不调数值。若 owner 决定引入 capacity 或改成消耗后 respawn，须作为
> v5 -> v6 save、WorldTileState/schema 与 skeleton migration 的联合变更处理。
