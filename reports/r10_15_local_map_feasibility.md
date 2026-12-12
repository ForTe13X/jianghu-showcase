# R10-15 local-map 范围可行性审计

日期：2026-08-05

基线 HEAD：`7ed7184ae01647be50e7f26e4f36c43b99f84726`

结论：**选择宏观 tile，退役首版三张 local map / LocalMapSpec 承诺；R10-16 skipped。**

决策权威：`docs/adr/0007-local-map-scope.md`

## 先问产品问题

> 一张 local map 会让玩家多做一个会改变结果的决定，还是只把一次 tile 动作摊成更多移动步骤？

当前证据支持后者风险更高。现有规则里，战斗是自动回放；搜刮是 tile 级一次动作；遭遇在出行结算时触发；
没有已实现的局部视线、潜行、掩体、交互资源、撤离倒计时或 persistent delta。若只补一张能走动的图，玩家仍然会在
进图前决定“去哪里/带什么”，进图后只是把同一决定执行成多次方向输入。要反驳这点，空间版必须赢过同结果的两按钮
negative control；不能用“更像游戏”代替行为证据。

## 当前实现盘点

### 1. LocalMapSpec / local_seed 的真实状态

| 声称 | 现场事实 | 判定 |
|---|---|---|
| `LocalMapSpec` 是“保留的接口” | `godot/**` 下无文件、类声明、scene、schema 或测试；`EntryContext` 也没有实现。命中只在文档与 boundary 注释 | **幽灵接口，不是代码接口** |
| `WorldTileState + EntryContext + seed → LocalMapSpec` | 只有 `world_tile_lab/CONTRACT.md` 的一行签名文字，没有可调用符号、DTO 字段或跨 lab public surface | **不可消费、不可验证** |
| `local_seed` 为以后复现 local map | 只出现在 `WorldTileState` 的键集、默认、成员、`to_dict`、schema 与 round-trip 测试；没有任何非 loader 玩法读取 | **canonical ballast** |
| 已有种子内容 | 七张 `data/tiles/*.json` 的 `local_seed` 全是 `0` | **零内容分化** |
| 可直接删字段 | world tiles 整包落入 canonical GameState/save，旧档保留该键；严格 loader 会拒绝未知键 | **需嵌套迁移，不能假装零成本** |

R10-03 已把 `world_tile.local_seed` 判为“递延”，理由正是所有者尚不存在。ADR-0007 关闭了这个前提：
先退役语义承诺，把字段冻结为恒 0 的兼容项；等下一次本来就要 bump save 时再顺手迁移删除。

### 2. 七格内容已经在做什么

拓扑是六条边的树：

```text
石佛崖 [7,4]
      |
清河镇 [5,5] — 竹林道 [6,5] — 破庙 [7,5] — 黑风寨山脚 [8,5]
                    |
               废弃镖局 [6,6]
                    |
                 乱葬岗 [6,7]
```

| tile | 进入天数 | 匪患 bp | 遭遇引用 | 搜刮表 | local_seed |
|---|---:|---:|---:|---|---:|
| 清河镇 `[5,5]` | 1 | 200 | 0 | `market_common` | 0 |
| 竹林道 `[6,5]` | 2 | 3000 | 1 | `bamboo_common` | 0 |
| 破庙 `[7,5]` | 2 | 2000 | 2 | `temple_relic` | 0 |
| 废弃镖局 `[6,6]` | 2 | 2500 | 4 | `escort_scrap` | 0 |
| 黑风寨山脚 `[8,5]` | 3 | 10000 | 1 | `blackwind_stash` | 0 |
| 乱葬岗 `[6,7]` | 2 | 6000 | 1 | 无 | 0 |
| 石佛崖 `[7,4]` | 2 | 2000 | 1 | 无 | 0 |

从清河镇出发，竹林道是第 2 天的首步；破庙/废弃镖局第 4 天；石佛崖/乱葬岗第 6 天；黑风寨山脚第 7 天。
竹林道因此已经是一个有改道成本的三岔口。两张无搜刮表的叶子也不是纯空白：当前屏会解释它们的战利品与相邻
搜刮表的关系。boss 入口不在 tile `encounter_tables`，由 skeleton 的 `BOSS_TILE/BOSS_ENC` 单独投影。

### 3. 当前玩家读得到、按得动的面

- R10-09 的真实产品地图只消费 `{tile_id, display_name, coords, runtime visibility}`，七节点全部可见为轮廓；
  actionability 只认 `WorldGrid.neighbors`，未知地点不泄名，移动仍只发既有 `move_requested(tile_id)`。
- 路线 detail 保留进入天数、可见度、匪患披露、真气/战绩等既有事实；当前位置另有 tile 间收益/秘籍出处回声。
- 同一世界屏已有：就地搜刮与冷却价钱、掉落回执、行装属性变化、恢复品、参悟、四 build 说明/改练、boss
  罩门与挑战、通缉/作恶、倒地起身。屏只发 intent，Main 经既有 reducer/RNG/save 路径结算。
- R10-09 定向回归是 396/396、3108 assertions；fresh-context screenshot-only agent 能恢复主要拓扑和四种节点状态。
  这证明产品面可操作到一定程度，**不等于真人理解门已过**。

这些读面组合成现有决策链：**选路 → 为路上风险/收益付天数 → 搜刮或打遭遇 → 配装/参悟/改练 → 挑战强敌**。
local map 若不能在这条链里增加一个新的、可观察的分叉，就只能增加输入数。

## 玩家证据，而非架构愿望

R10-02b fresh-context 盲跑在 10 分 20.568 秒内完成了五次可辨认决定：

1. 清河镇先搜刮再走；
2. 老铁剑以速度换攻击；
3. 竹林道选择破庙而非废弃镖局；
4. 轻竹甲改变防御/速度；
5. 在破庙参悟后改练雷系，再挑战 boss。

最终挑战失败，失败原因与下一步行动均为 `UNVERIFIED`。第一处长期困惑是世界屏焦点/长滚动，不是“进入 tile 后无地图”；
R10-07/09 随后修了焦点和宏观图。这份证据说明宏观层已经能产生选择，也说明我们还没有三人真人数据证明它足够。
它没有为 local map 提供正向需求信号。

R10-09 的三张产品截图与 19 秒无剪切 clip 由 agent 驱动，不是 human run。盲审发现的主要债务是焦点框抢过当前位置、
灰态与连线对比偏弱；同样没有指出“需要 tile 内走动才能理解路线”。因此优先级应是完成人类 gate，而不是新增层级。

## 两案成本与产品杠杆

| 维度 | A：宏观 tile | B：一张手工 isolated slice |
|---|---|---|
| 复用现有规则 | 直接复用 travel/encounter/scavenge/build/boss | 若不发明局部规则，只能复述它们；若发明，则同时扩大玩法与验证面 |
| 存档/RNG | 零新增；`local_seed` 维持 0 兼容 | 必须禁止落盘与新 RNG 流，否则 spike 不再可整目录删除 |
| 玩家时间预算 | 一次选路即结算，适合 10–15 分钟切片 | 每次进 tile 多出移动/找出口，直接争夺同一 15 分钟预算 |
| 当前证据 | 已观察到路线、装备、搜刮、build 决策 | 零玩家证据、零实现、零内容 |
| 可判伪方式 | 完整信息 vs 遮住信息的宏观决策对照 | 空间路径 vs 同结果两按钮对照 |
| 回滚成本 | 文档 ADR；玩法代码为零 | 必须严格限制为一个可整目录删除的 spike |

因此 A 是现在的高杠杆选择。B 不是“永远不做”，而是必须先赢一次便宜、苛刻的对照。
两个完整两周实验的预算、negative control、阈值、kill gate、删除边界与验证 recipe 见 ADR-0007；这里不另写一份会漂移的版本。

## 已发现的矛盾

1. `PROJECT_CHARTER.md` 一句话仍宣称世界是 `world tile + local cell map`，支柱一仍承诺三张手工图和
   `LocalMapSpec`；实际是七格宏观世界 + tile 级搜刮，local map 零实现。
2. ADR-0003 把 local cell、seed+delta 写成首版决策；world_tile SPEC/CONTRACT/CLAUDE/STATUS 又把实现推给
   “二期/未来 lab”，而那个 lab 从未立项。
3. world_tile SPEC 把 `LocalMapSpec` 列为“产出”，skeleton CONTRACT 与 boundary 注释却承认它无 `class_name`
   且不可引用；“产出”与“只有一句名字”不能同时成立。
4. `local_seed` 的 schema 文案承诺二期消费者，但所有内容值为 0、运行时无读取；它是 R10-03 已识别的死表面。
5. README/ROADMAP 已诚实说 local map 为零实现，charter/ADR/SPEC 却仍保留首版承诺；恢复面之间相互冲突。

## 静态事实复算 recipe

本报告没有运行 Godot、import 或 GUT。实现/内容盘点可在仓库根目录只读复算：

```powershell
rg --files godot | rg -i 'local.?map|local_cell|entry_context'
rg -n -i 'LocalMapSpec|EntryContext|local_seed' godot -g '*.gd' -g '*.json'
rg -n '"(id|display_name|coords|travel_cost|bandit_activity|encounter_tables|loot_tables|local_seed)"' godot/labs/world_tile_lab/data/tiles -g '*.json'
rg -n 'WorldMapPanel|RouteDetail|safe_rows|neighbor_ids|_refresh_loot|_refresh_build|_refresh_boss' godot/labs/skeleton_lab/screens/world_screen.gd
Get-Content -Encoding UTF8 reports/raw/r10_09/acceptance.json
```

第一条应无输出；第二条只应在 `local_seed` loader/schema/测试处命中，不应出现 `LocalMapSpec` 或
`EntryContext` 的可调用符号。动态测试总数不是本决策输入，须由 `python tools/check_docs.py --facts` 现场重算。

## Root 收口清单与低成本迁移

本 lane 不修改共享文件。integrator 接受本决定后应按 ADR-0007 的七项清单更新 charter、ADR-0003、双方
SPEC/CONTRACT、boundary 注释和项目恢复文档，并把 R10-16 标记为 `skipped_by_adr_0007`。

`local_seed` 分两步处理：

1. **现在**：contract/schema 文案改成“弃用兼容、必须为 0、无玩法消费者”；禁止新非零内容。
2. **下次已有 save bump 时**：迁移器删除每个 `state.world.tiles.*.local_seed`；同棒从
   `WorldTileState.TILE_KEYS/INT_FIELDS/成员/to_dict`、schema、七份 JSON 与测试删除。没有既定 save bump 就不为它单开迁移。

这样先删除错误承诺，不用为了删除一个零值字段制造独立存档风险；未来若 B 真赢了，也必须从具体实验 DTO 重新设计，
不能把这个废弃整数倒推成一套已验证架构。

## 仍未解决的未知数

- 三名真人能否仅凭当前宏观图在 90 秒内说出竹林道三岔口的真实取舍；human gate 尚未跑。
- R10-07/09 的焦点与地图修复是否真的消除了 R10-02b 的首个迷失点；agent 证据不能替代真人。
- “在 interior 里走路”本身是否有乐趣；当前没有用户观察，不能从参考游戏或作者偏好推断。
- 一张 interior 若不引入潜行/视线/资源互动，能否产生扁平按钮表达不了的决定；B 的对照实验专门判这件事。
- `local_seed` 最终删除的最近合适 save migration 时点；现在强行 bump 的成本高于收益。

这些未知不阻塞 A：A 的两周实验直接量前两项；失败才用新 ADR 打开 B，而不是先建框架再寻找理由。
