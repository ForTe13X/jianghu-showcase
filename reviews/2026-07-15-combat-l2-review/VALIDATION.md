# 评审基线与验证记录

## 隔离方式

- 原工作区：`E:\Documents\Dev\Jianghu`，分支 `main`；本次未切换、未修改。
- 评审工作区：`E:\Documents\Dev\Jianghu-combat-l2-review-2026-07-14`。
- 评审分支：`codex/combat-l2-review-2026-07-14`。
- 基线：`origin/main` @ `268504002842d74a70608a645033e66d05823dc6`。
- 三路子评审只读；功能代码与数据未修改。Godot 生成的 `.godot/` 为 gitignored cache。

## 本次范围

重点阅读并互相核对：

- `docs/design/COMBAT_L2_MECHANICS_DESIGN.md`
- `docs/design/COMBAT_DESIGN.md`
- `docs/BACKLOG.md`
- `godot/labs/combat_lab/{SPEC,CONTRACT,STATUS}.md`
- `battle_sim.gd`、`battle_assembler.gd`、SkillDef/StatusDef/LoadoutDef
- `sim_analysis.gd`、`sim_runner.gd`、相关 tests 与现有 reports

## 实际执行

| 验证 | 结果 |
|---|---|
| `python tools/check_project.py` | 9/9 通过 |
| `python tools/check_rng.py` | 58 files，0 violations |
| `python tools/check_content.py` | 46 content files，0 violations |
| `python -m unittest tools.tests.test_check_content` | 43/43 通过 |
| `python tools/check_gd.py` | 60/60 项目脚本通过 |
| GUT 全量 | 29 scripts，695/695 tests，3,232 asserts，通过 |
| 小样本 `--matrix` | 11 批次 × 20 runs = 220 场，exit 0 |

小样本矩阵读数：

| 项 | 结果 |
|---|---|
| 覆盖 | 8/36 格 |
| #1–#6 | 通过 |
| #7 | 不适用 |
| #8 | 不适用 |
| #9 | 实测，阈值未定 |
| 不变量 1 | 220/220 抽检 final_state_hash 一致 |
| 不变量 2 | 4,579/4,579 decision 有来源与 rule_fire |
| 不变量 3 | 220/220 场经 `BattleSim.resolve_with` |

已有正式留档的 300 runs/格报告仍显示 8/36、#1–#6 通过、#7/#8 不适用；本次没有重跑完整 3,300 场，只以 220 场 smoke 验证当前工具链与分类状态。

## 三个只读反例

### 1. 自身有弱格，不代表不存在全局最优

```text
build A: 场景 1 = 100%，场景 2 = 80%
build B: 场景 1 =  70%，场景 2 = 30%
```

A 自身优势/劣势差恰为 20pp，但 A 在两格都支配 B。因此当前 build diversity 口径不能单独承担“无 build 通吃”的证明。

### 2. sequential floor 与顺序有关

```text
raw = 109, factors = 11000 / 13000, SCALE = 2000

109 ×1.1 → 119；119 ×1.3 → 154；154 ×0.2 → 30
109 ×1.3 → 141；141 ×1.1 → 155；155 ×0.2 → 31
```

所以 status ID 排序是玩法结果的一部分，不只是确定性实现细节。

### 3. `to_hp` 不是实际损失

```text
hp_before = 5, damage = 100, shield = 0
current to_hp = 100
actual hp_loss = 5
```

若 S3 直接以当前 `to_hp` 做 30% lifesteal，会回复 30；按设计所称“实际掉血”应只回复 1（整数 floor）。

## 当前自动化不能证明什么

- 同版本二跑确定，不代表 S0 重构前后 bit-identical。
- final_state_hash 相同，不代表 battle RNG cursor 或完整事件序列相同。
- 六条统计断言相同，不代表每个 seed 的伤害、状态与事件顺序相同。
- 8/36 格不能支持对完整 build 空间的 7b/diversity 推断。
- #7/#8 仍为 NA，因此当前测试全绿不等于 build 区分度与槽位顺序乐趣已验证。
- 没有 W0/W1 与真人观察，因此不能证明新增乘法、弱点或 one-shot 对玩家可读。

## 本次未做

- 未实现或试做 COMBAT_L2 功能。
- 未调整任何 combat 数值、schema、fixture 或断言阈值。
- 未跑完整 300–500 seed/格的所有矩阵。
- 未做 Godot 编辑器、视觉、音频、输入、Android/export 或真人试玩 QA。
- 未改根 README；其首屏内容保持原样。

## 2026-07-15 · 风格化 builds 增补

- 新增 [BUILDS.md](BUILDS.md)，并只更新本评审目录的 README/RECOMMENDATIONS 链接与路线描述；战斗实现、数据内容和根 README 均未修改。
- 只读核对了原工作区本地 `main @ 52dad8c` 的 P0-A 结果，但没有 cherry-pick、改写或发布该提交；`origin/main @ 2685040` 仍是本 PR 基线。
- `python tools/check_project.py`：9/9 通过。
- `python tools/check_content.py`：46 个内容文件，0 处违规。
- `git diff --check`：通过；本评审目录所有相对文件链接均可解析。
- 本轮是文档增补，未重跑 GUT 与矩阵；上文 695/695 和 220 场结果仍是原评审基线，不把它们冒充为新 build 的实测结果。
