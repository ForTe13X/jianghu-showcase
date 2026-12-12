# WT6b：law_heat 衰减速率调参

> 承接 WT6 用 `--worldsim` 实测坐实的遗留问题（见 `reports/wt6_worldsim.md` + STATUS「已知问题」）：固定 `LAW_HEAT_DECAY_PER_DAY=500`/天（万分比，即 5 个百分点/天）对 WT5 seed 的 `law_heat` 初始值区间（500–4000，即 5%–40%）过快——30 天内全部 5 tile 衰减到 0，最高值 `town`（4000/40%）仅 8 天即空，与「执法热度」应有的跨旬（10 天一旬）持续性明显不符。本 session 只调这一个旋钮，同 combat C8「每 session 一个旋钮」纪律。

## 对比方法

`WorldTick.day_tick` 的 law_heat 衰减是纯确定性整数减法（`max(0, current - rate)`），衰减到 0 所需天数 = `ceil(initial / rate)`，可解析预测；用 `--worldsim`（`sim/world_sim_runner.gd`）在候选速率下实跑取点验证公式与实现（含 Reducer 落账）逐位一致，而非只凭心算拍板。

## 候选速率与实测

固定用 `--seed 1`（5 tile seed 内容，不变）。

| 速率(万分比/天) | 语义 | town 4000 清零天数 | bamboo_road 1500 | abandoned_escort 1000 | ruined_temple 500 | 实测证据 |
|---|---|---|---|---|---|---|
| 500（原值） | 5%/天 | 8 天 | 3 天 | 2 天 | 1 天 | `reports/wt6_worldsim.md`（--days 30，全部归零） |
| 100（候选/定案） | 1%/天 = 1% 热度 1 旬(10天)清零 | 40 天（4 旬） | 15 天 | 10 天 | 5 天 | `reports/raw/wt6b_probe_decay100_d10.md`（day10 实测 town 3000/bamboo 500/escort·temple 0，与公式逐位吻合）+ `reports/raw/wt6b_final_decay100_d30_routes.md`（day30 实测 town 仍剩 1000，未提前清零） |
| 50（候选/否决） | 0.5%/天 | 80 天（8 旬） | 30 天 | 20 天 | 10 天 | `reports/raw/wt6b_probe_decay50_d80.md`（day80 实测 town 恰清零，公式吻合） |

三组实测（不同 `--days` 取点）均与 `initial - rate*day`（floor 0）的解析预测逐位一致，确认实现无隐藏偏差（如 Reducer 路径、多 tile 遍历顺序均不影响单 tile 的数值轨迹）。

## 定案：100/天

**选 100（1%/天），否决 500（太快）与 50（太慢）**：

- **500 的问题**（WT6 已实锤）：全部 tile 30 天内清零，「执法热度」在一次案件后不到两周就形同没发生过，破坏「通缉/执法压力应有中长期影响」的设计意图（phase0 支柱 F/G）。
- **50 的问题**：town 需 80 天（~8 旬，近 3 个月）才清零，对一个「案件后风头」机制而言偏慢——尤其 `resource_pools` 恢复节奏（`respawn_day` 20–30 天，WT5 拍定）已经在 20–30 天量级给出游戏内的「一段时间」参照系，50/天的 law_heat 持续时长（bamboo_road 30 天、town 80 天）与之脱节过多，town 尤其突出。
- **100 的优点**：规则简单可解释——「1% 热度 = 1 旬(10天)清零」，可以直接向后续内容作者交代（不用查代码即可估算任意 tile 的持续期）；量级上 town(40%→40天≈4旬)/bamboo_road(15%→15天)/abandoned_escort(10%→10天)/ruined_temple(5%→5天) 天然形成「案情越重、余波越久」的分层，且 40 天/4 旬明显超过 WT6 揭示的「30 天全部归零」问题窗口，同时不像 50/天那样把 town 拖到近 3 个月。

**改动范围**：只改 `WorldTick.LAW_HEAT_DECAY_PER_DAY`（500→100），不改 WT5 seed 的 `law_heat` 初始值、不改衰减函数形状（仍是线性 floor 0）——两个可调项里选了「改速率」，理由见上，同步回填 CONTRACT/STATUS。

## 门禁

`check_gd`/`check_rng`（`world_tick.gd` + `test_world_tick.gd`）：绿。GUT 全量：**1050/1050 绿**（`test_law_heat_decay_floors_at_zero` 原硬编码 `law_heat:100` 假设衰减量 500>100 会 floor 到 0，改速率后 100-100=0 仍恰好 floor、但已改为 `WorldTick.LAW_HEAT_DECAY_PER_DAY - 1` 参数化，不再依赖具体常量值）。`check_content`：133 文件/0 违规（未碰 `data/`）。

## 留痕

- 探针原始输出（gitignored）：`reports/raw/wt6b_probe_decay100_d10.{json,md}`、`reports/raw/wt6b_probe_decay100_d60.{json,md}`、`reports/raw/wt6b_probe_decay50_d80.{json,md}`。
- 定案后复核输出：`reports/raw/wt6b_final_decay100_d30_routes.{json,md}`（与 WT6 原命令同参数，直接对比：`town` day30 从「已归零」变为「剩 1000/25%」）、`reports/raw/wt6b_final_decay100_d90.{json,md}`（更长窗口确认 town 仍在 day40 附近清零，未被 Reducer/多 tile 交互扰动）。
