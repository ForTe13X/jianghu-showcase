# ADR-0007：首个可玩切片保留宏观 tile，退役三张 local map 承诺

状态：accepted historical · 2026-08-05 · **2026-08-28 起，macro-only 选择仅对 `tile.qinghe.town` 被 ADR-0015 取代；其余防扩张边界仍有效**

> 当前解释：ADR-0015 授权 `tile.qinghe.town` 作为唯一一张手工、可步行 town sub-map，并要求证明 town → caravan →
> another world tile → return 的持久闭环。本文仍禁止通用 `LocalMapSpec`、第二张 local map、程序生成、从旧 R10-16
> abandoned-escort spike 静默复活实现，以及把其他 tile 从 macro-first 扩成 local map。

## 当前解释补充（2026-09-11，文档纠偏）

以下 2026-08-05 正文完整保留为历史决定、当时事实和实验协议；其中“当前”“必须做”“延迟删除”均指当时，不能覆盖本页顶部取代关系、ADR-0015 或现行字段契约。A/B 实验与旧 root 收口清单不是当前任务租约。

现行 `WorldTileState`/schema 已为 v2；`local_seed` 不在字段集合中，loader 拒绝此旧键。已存在的 skeleton 消费层 v5→v6 存档迁移逐 tile 删除旧键、设 tile schema v2、仅在缺失时补显式空 `resource_capacity`，不把旧库存猜成可再生上限；core 仅拥有信封迁移机制。详见[world CONTRACT](../../godot/labs/world_tile_lab/CONTRACT.md#resource-capacity-v2)、`SkeletonGameState.save_state_migrations()` 与现有回归。本次不修改任何迁移或重新授权旧实验。

## 历史正文（2026-08-05）

### 决策

清河首个可玩切片选择 **A：保留宏观 world tile 抽象**。不再承诺首版三张手工 local map，不把文档里的
`WorldTileState + EntryContext + seed → LocalMapSpec` 当成已经存在的接口，也不预留一个通用 local-map 框架。

R10-16 **跳过**。若下面 A 实验触发 kill gate，只能由一条新 ADR 重新授权 B 的**一张**隔离手工图实验；
失败不能直接复活“三张图”、程序生成、`persistent_deltas`、新存档字段或一般化 `LocalMapSpec`。

这个决定不否定未来的室内或微场景。它只拒绝在玩家价值尚未成立时，把一个文档占位升级成产品架构。

## 依据

- 当前没有 `LocalMapSpec` 类、脚本、场景、schema、`EntryContext` 或 local-map lab。所谓“保留接口”只有文档文本；
  `tools/check_lab_boundary.py` 也明确把它写成“仅接口占位未实现，无 `class_name`”。
- `WorldTileState.local_seed` 只有 loader/schema/canonical round-trip 读写；七张 tile JSON 全部是 `0`，没有玩法消费者。
- 现有七格宏观层已经承载可见决策：路线/天数/匪患、出行遭遇、搜刮冷却与掉表、行装、参悟、build、强敌挑战。
  R10-02b 在 10 分 20.568 秒内真实做出了路线、装备、搜刮、参悟与 build 取舍；失败点是 boss 战与败因可见性，
  不是缺少一张可走动的局部地图。
- R10-09 已把七格与六条边投影成真实产品地图；fresh-context agent 能恢复主要拓扑，但三人真人门仍未验证。
  因此现有证据支持“先验证宏观决策”，不支持“人类已证明不需要 local map”的更强结论。
- 战斗是确定性自动战斗，玩家表达在战前。没有视线、潜行、掩体、互动资源或撤离压力等已存在规则时，
  local map 默认只会把一次 tile 动作摊成更多移动输入；要证明例外，必须用下列空间版 vs 扁平版对照。

核心判题保持一句话：**local map 增加了一个玩家会据此改变行为的决定，还是只把 tile 按钮摊成更多步数？**

## 历史两周实验 A：宏观 tile 是足够的决策单位（2026-08-05 当时授权）

| 项目 | 约束 |
|---|---|
| 周期与预算 | 10 个工作日；最多 3 个工程日（24 小时）+ 3 名真人各 30 分钟 + 1 个分析日；零新依赖、资产、schema、RNG 流或玩法规则 |
| 玩家可见决定 | 在竹林道的三岔口，依据屏上的脚程、匪患、已知收益/秘籍线索与自身 build，在清河镇、破庙、废弃镖局之间选一路；真实败局后再决定是否改路线、行装或 build |
| 处理组 | 当前产品的七节点地图、完整 `%RouteDetail`、当前格回声、build/掉落线索；只给 `PLAYABLE_SLICE_V1` 的说明卡 |
| Negative control | 同一 bamboo state 先展示“地图本体裁片”：保留节点、当前位置与可达性，遮住 route detail、收益/秘籍说明与风险文字；玩家先选路并逐字说理由，再看完整产品重新选择。它是诊断素材，不冒充完整试玩 |
| 验收阈值 | 处理组至少 2/3 在 90 秒内无帮助指出当前位置和三个可达方向，并引用至少一条真实屏上取舍后选择；至少 2/3 在 15 分钟内到达一次战斗；发生败局者能引用本场证据并改变路线/行装/build 至少一项；同一迷失点不得被 2 人重复遇到 |
| 对照有效性 | control 中最多 1/3 能说出被遮住的风险/收益理由；若 2/3 仍能说出，判对照污染或问题不受该信息面影响，实验 `unverified`，不得算 A 通过 |
| Kill gate | 处理组少于 2/3 能形成一次有证据的路线取舍；或 2/3 明确只能“随便点一条路”；或修复一次文案/焦点后同一失败仍重复。触发后停止扩 NPC/wiki，写新 ADR 再授权实验 B |
| 回滚/删除边界 | A 不新增玩法代码；失败时不回滚玩家存档。文档决定只能由后续 ADR 取代，不能静默把旧承诺贴回来 |
| Verification | 保留三份完整成功/失败记录与四问原话；同一 dirty-worktree 清单、启动命令、15 分钟计时和视频 SHA-256；跑 Playable Slice human gate；代码/文档收口后由 integrator 串行 V-FULL |

## 历史两周实验 B：一张隔离手工图确实增加决定（2026-08-05 当时不授权）

若 A 被证伪，新 ADR 可授权下列实验，不得扩大范围：

| 项目 | 约束 |
|---|---|
| 周期与预算 | 10 个工作日；最多 6 个工程日（48 小时）+ 3 名真人各 40 分钟 + 1 个分析日；只许 `godot/labs/local_map_spike/**`、一份独立测试与 `reports/raw/r10_16/**` |
| 唯一场景 | 废弃镖局的一张手工图；单入口、单撤离点、一个分叉。近路 3 步且必经可见遭遇标记；绕路 5 步避开遭遇但放弃货厢。只在内存记录本次选择，不写 canonical GameState |
| 玩家可见决定 | 进图后，在看得见的距离、遭遇标记、货厢与撤离点之间选“冒险取货”或“绕行撤离”；选择必须发生在结果揭示前，路径必须改变可见结果 |
| Negative control | 同一张图、同一文案、同一两种结果，改成两个扁平按钮：“穿院（3 步·必遇敌·可到货厢）”与“绕墙（5 步·避战·放弃货厢）”。顺序交叉；不得另造第二张地图或第二套数值 |
| 验收阈值 | 至少 2/3 无帮助走到撤离点、能逐字复述取舍，并能在图上指出哪里让自己改了路线；空间版的路线回忆至少比扁平版多 1 人，且中位完成时间最多比扁平版多 60 秒 |
| Kill gate | 3/3 在扁平版作出相同选择且理解不差；或空间版多出的输入中连续 4 次没有新信息；或任一实现要求新持久化形状、通用 generator、第二张图、公共 `LocalMapSpec`、程序生成、跨 lab 白名单扩张。任一成立即删除 spike |
| 回滚/删除边界 | 整个实验必须能通过删除 `godot/labs/local_map_spike/**`、独立测试与 `reports/raw/r10_16/**` 完全回滚；不得改 skeleton/core/world 数据、save、project 主入口或既有截图工具 |
| Verification | `git diff --check`；changed `.gd` 的 `check_rng/check_lab_boundary/check_gd`；standalone scene 三次同输入同结果；独立 GUT；真窗口截图和短 GIF；删除整个 spike 后 V-FULL 仍与实验前一致 |

B 的扁平对照是关键：若同一个取舍用两个按钮表达得一样好，空间版就没有取得架构席位。

## 后果与迁移边界

- 清河切片的产品路径继续是：宏观地图选路 → tile 级遭遇/搜刮/准备 → 自动战斗 → 返回世界/完成态。
- `local_seed` 暂时作为**已弃用的存档兼容字段**保留；七张现有 tile 与所有新 authoring 必须为 `0`，运行时不准写入，
  也不准再据它声称本地地图可复现。loader 为旧 canonical 数据仍接受非负整数并原样 round-trip；直接删键会让
  带旧字段的 `state.world.tiles.*` 无法通过严格 `WorldTileState.from_dict`，不值得为零行为字段单独 bump save。
- 在下一次本来就需要的 save 迁移中，才删除 `local_seed`：迁移器逐 tile 去键；同棒更新
  `world_tile_state.gd`、schema、七张 tile JSON、`test_world_tile_state.gd` 与双方 CONTRACT。若本轮没有 save bump，保持惰性字段。
- `EntryContext`、`LocalMapSpec`、局部 seed+delta、三张手工图与程序生成均不再是当前产品承诺。
- micro scene 可在未来作为一个具体内容需求单独立 ADR；它不能借 ADR-0003 的旧标题自动获得框架预算。

## 历史 Root 文档收口清单（2026-08-05 当时要求，不作当前派发）

1. `PROJECT_CHARTER.md`：一句话删掉 `local cell map`；支柱一改成“宏观地图选路 → tile 级遭遇/搜刮/准备 → 返回世界复盘”，删掉“三张手工图 / 保留 LocalMapSpec”。
2. `docs/adr/0003-world-tile-local-cell-map.md`：状态注明 Local cell / seed+delta 首版范围由 ADR-0007 取代；World tile 与战斗棋盘解耦条款仍有效。
3. `godot/labs/world_tile_lab/SPEC.md`：删除“另立 local_cell_map_lab”的首版承诺；产出清单移除 `LocalMapSpec`。
4. `godot/labs/world_tile_lab/CONTRACT.md`：删除 `LocalMapSpec` 输出条目；把 `local_seed` 标为已弃用兼容字段、必须为 0、无消费者，并登记上述延迟删除边界。
5. `godot/labs/skeleton_lab/SPEC.md` 与 `CONTRACT.md`：删除“未来 local_map lab”及“排除未实现 LocalMapSpec”的幽灵接口表述；保留“当前不做局部微场景”。
6. `tools/check_lab_boundary.py`：只删白名单注释中的 `LocalMapSpec` 幽灵名，不改白名单行为。
7. `README.md`、`ROADMAP.md`、`docs/BACKLOG.md`、`docs/EXEC_PLAN.md` 与 Round 10 ledger：记录 A、R10-16 skipped、B 的重开条件；不把 agent 盲审写成真人 gate。

以上收口完成前，charter 与实现仍然矛盾；本 ADR 只作决策权威，不假装那些现有文件已经同步。
