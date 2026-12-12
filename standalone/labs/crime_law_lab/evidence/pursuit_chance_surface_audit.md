# CRIME-PURSUIT-CHANCE-SURFACE-1：追捕概率面权威审计

## 结论

本批在 `crime_law_lab` 内新增一个只读、headless 的概率面审计器。它以
`ClLawSim.roll_pursuit` 为唯一运行时事实源，完整观察五档 wanted tier × `law_heat=0..10000`
共 **50,005 个 cell**，并把完整向量压缩为计数、边界、单调性和 SHA-256，而不是提交 50,005 行重复数据。

本次读数说明当前 authored surface 在完整有限域内单调不降，零概率 cell 不实例化任何 RNG stream，
正概率 cell 只实例化并消费一次 `crime` stream；最高档的 `roll=10000` 在 `chance=9999` miss、在
`chance=10000` hit。它是 drift oracle，不是调参结论，也不证明长期追捕体验已经合格。

## Authority 与基线

- 当前权威 main：`6c28be04b60dcab070ec7c1f870c6159eab647d8`，tree
  `fb152407658312bcd2c4d19f3b6c542ad175490f`。
- 本地 tree-synchronized pre-fix integration base：`e5f64ca42b8c5e97b3f55b1bf81fdb7f78e897bd`，tree
  `5a2513548fbad0c713e48efdeea5e42ef97bdda1`。它不是最终候选提交；本次两文档修订仍未提交，最终 commit/remote
  head 由 Git Integration Owner 在交付后分配，并记录在 PR body/transport receipt。
- 历史 remote PR #19：head `ec421934ae1be3925304f3d0aebd348f7fcc9032`，旧 base `8432dcc7f810424f32289caa3ba20c23e484a1bc`；旧 receipt 仅作历史参考，不能与当前 main 或本地候选混同。
- 运行时 endpoint：`ClLawSim.roll_pursuit(state, rng)`。
- tier 枚举：`ClWantedState.TIERS`，顺序为 `clean / suspect / wanted / notorious / kill_on_sight`。
- heat 有限域：`0..ClLawSim.BASIS_POINTS_MAX`，即每档 10,001 个 cell。
- 本 runner 不复制 `base × law_heat / 10000` 公式，不用另一份公式填 observed surface。

## Endpoint-only 方法

1. 在显式有限窗口 `seed=1..100000` 内，对最高档、满 heat 调真实 `roll_pursuit`，确定性寻找
   首个 `roll=1` 与 `roll=10000` witness；搜索有 1,000,000 的硬上限，窗口无 witness 时 fail-loud。
2. 用 `roll=1` witness 为每个 tier 枚举全部 10,001 个 heat：
   - runtime 返回非空 intent 时，从 intent 读取它实际给出的 `chance`；
   - runtime 返回 `{}` 且 `snapshot_cursors()` 仍为空时，记录权威的 pre-RNG zero gate；
   - 若正概率 cell 在 `roll=1` 下仍 miss、返回坏 DTO、出现意外 stream 或 cursor，则返回 `null`，不补猜。
3. 每档保留完整向量的 cell 数、零/正 cell 数、first-positive、最大值、distinct/window/boundary 数、
   单调性和 `StateHash.of({"chances": [...]})`；完整向量本身不落 JSON，只落 digest 与少量 landmarks。
4. 同 witness seed 独立构建两遍 surface，并对 top-threshold witness 独立跑两遍；任一 exact mismatch
   fail-closed。另以两个独立 CLI 进程 A/B 验证落盘 JSON 逐字节相同。

## Seed search 与完整概率面

- CLI 窗口：`seed_start="1"`，`seed_count=100000`，`seed_end_inclusive="100000"`。
- 找到 `roll=10000` witness：seed **`"4091"`**。
- 找到 `roll=1` witness：seed **`"10798"`**。
- 两者均找到时已检查 seed 数：**10,798**。
- 完整 surface digest：
  `3f15ec41876cd59af69419c4401fb01164c7d5edb74b24e1ca8c5275c0c43b12`。

| tier | cells | zero / positive | first positive heat | max chance | distinct | windows / boundaries | monotonic | 完整 chance-vector SHA-256 |
|---|---:|---:|---:|---:|---:|---:|:---:|---|
| clean | 10001 | 10001 / 0 | `null` | 0 | 1 | 1 / 0 | true | `e5add2d7f74f00c7c76b80c57c0c1422c88469a12e8b56b09344ba0243a24a0e` |
| suspect | 10001 | 10001 / 0 | `null` | 0 | 1 | 1 / 0 | true | `e5add2d7f74f00c7c76b80c57c0c1422c88469a12e8b56b09344ba0243a24a0e` |
| wanted | 10001 | 4 / 9997 | 4 | 3000 | 3001 | 3001 / 3000 | true | `ea6aee9fe4b490c1a321d436541b8d74466e3281c36cc6ac8816809bd026c7ca` |
| notorious | 10001 | 2 / 9999 | 2 | 6000 | 6001 | 6001 / 6000 | true | `8676fa6efbbee81e538dd13cc5676af9634a1adc9d04e6146fb0d6105edeba7a` |
| kill_on_sight | 10001 | 1 / 10000 | 1 | 10000 | 10001 | 10001 / 10000 | true | `98db85e304efff2a4c6434334baec9f2c7f8e15247185d44e902e730566167cb` |

五行 `cells` 之和为 **50,005**；每行 `zero + positive = 10,001`。在这份 roll=1 观察中，
`rolled_cell_count == triggered_cell_count == positive_chance_cell_count`，因此每个正概率 cell 都从
runtime intent 直接暴露了 chance，而不是由 runner 重算。

## RNG stream 与 cursor witness

`probe_cell` 现在校验完整 `snapshot_cursors()`，不仅检查 `crime` 那一个键：

- fresh `RngService`：`stream_keys_before` 必须 exact `[]`，`cursor_before=null`；
- zero gate：`stream_keys_after` 必须 exact `[]`，`cursor_after=null`；
- 真掷骰（hit 或 miss）：`stream_keys_after` 必须 exact `["crime"]`，`cursor_after` 必须是无损十进制
  `String`；
- 任意其它 stream、混合 key set、非 String stream key 或非 int cursor 都 fail-closed；
- 同 seed 的同一 first draw 在相邻 threshold cell 上得到 exact 相同的 `cursor_after`。

因此 JSON 中 seed/cursor 不经 float64 number；seed 与非空 cursor 均以十进制字符串持久化。

## `roll=10000` 顶边界

seed `"4091"` 的首个 `crime` draw 为 10,000：

- `kill_on_sight, law_heat=9999`：`rolled=true`、`triggered=false`，runtime miss DTO 不伪造
  `chance`/`roll`，两者为 `null`；stream keys 从 `[]` 变为 `["crime"]`；
- `kill_on_sight, law_heat=10000`：`rolled=true`、`triggered=true`、`chance=10000`、
  `roll=10000`；stream keys 同样从 `[]` 变为 `["crime"]`；
- 两个独立 fresh RNG 的 `cursor_after` exact 相等。

这钉住闭区间判定 `roll <= chance` 的最高端点，同时证明 chance 上界仍然真掷一次，不走“必中特判零消费”。

## 稳定 JSON 与确定性 receipt

复用命令：

```text
godot --headless --path godot \
  -s res://labs/crime_law_lab/sim/pursuit_chance_surface_audit_runner.gd -- \
  --pursuit-chance-surface-audit --seed-start 1 --seed-count 100000 \
  --out <absolute-path>/pursuit_chance_surface.json
```

verifier-private 环境分别运行 A/B：

| run | exit | wall time | bytes | SHA-256 |
|---|---:|---:|---:|---|
| A | 0 | 2657.001 ms | 32,145 | `b78481a22a290fe8b55fe802e0be96c7a269f1c056978813ca7eabe952db349b` |
| B | 0 | 2653.075 ms | 32,145 | `b78481a22a290fe8b55fe802e0be96c7a269f1c056978813ca7eabe952db349b` |

二者 `cmp` exit **0**。JSON 没有生成时间或 elapsed 字段；wall time 只属于外部 receipt，不进入 artifact。
文档内还声明 `same_seed_independent_rerun_exact=true`，比较项为 `complete_surface` 与
`top_threshold_witness`。

## 两个 P2 收口

1. **完整 stream topology fail-closed**：早版只看 `crime` cursor，若 endpoint 意外消费其它命名流，
   仍可能漏报。现版要求 before exact `[]`，after 只能 exact `[]` 或 `["crime"]`，并把排序后的
   `stream_keys_before/after` 写入 JSON-safe DTO。
2. **落盘后验证**：`_write_json` 执行 `store_string → flush → get_error → close`，随后 READ 全长 bytes，
   与预期 UTF-8 bytes exact 比较。open、flush、read 或 mismatch 任一失败均 `push_error`、返回 false，CLI
   `quit(1)`；focused test 覆盖成功内容 exact 与缺父目录 open-fail 路径。

### 明确的写盘边界

该 helper **不是原子保旧写**：它直接以 WRITE 打开目标，因此不能承诺进程崩溃、掉电或中途写错时保留旧目标。
flush 与 read-back 只保证本次成功返回前检测可见写错，不等于 temp-file + rename 的 crash-safe commit。
本 evidence 的 A/B 使用独立输出路径；需要“失败保旧”的产品存档仍应走专门的原子写协议，不能引用本 runner 作保证。

## Tests 与 artifact identity

focused 命令：

```text
godot --headless --path godot \
  -s res://addons/gut/gut_cmdln.gd \
  -gtest=res://tests/unit/test_pursuit_chance_surface_audit_runner.gd -gexit
```

- fresh focused：**11/11 tests，383 assertions，exit 0**（当前 runner/test tree）。
- fresh changed-file/static receipts：`check_gd.py` 2 files / 0 failures；`check_rng.py` 0 violations；
  `check_lab_boundary.py` 0 violations；`check_docs.py` 0 inconsistencies；`git diff --check` clean。
- fresh full GUT：exit **0**；**77 scripts，2593/2593 tests，30,809 assertions，0 failing**；
  GUT 114.656 s；外部日志 `%USERPROFILE%\AppData\Local\Temp\pr19_fix_full_gut.log`。该 receipt 对应本地
  pre-fix integration base 加本次两文档未提交修订；最终 commit/head 仍由 coordinator 交付后记录。
- `check_status_freshness.py --threshold 0`：在 coordinator 提交 STATUS 修订前预期仍报告 `crime_law_lab`
  落后 1 commit；该结果待提交后由 coordinator 重跑，不能预先宣称 green。
- 旧 PR 的 69 scripts / 2515 tests / zero-stale / frozen-tip receipts 已降级为历史记录，不代表当前 tree。

| artifact | bytes | SHA-256 |
|---|---:|---|
| `sim/pursuit_chance_surface_audit_runner.gd` | 20,216 | `d353c93dcfb2ab26e5309f8fdc6365e35538e2b3a86dbf12364f54829f48a5de` |
| `sim/pursuit_chance_surface_audit_runner.gd.uid` | 20 | `d682a52230760ec05f6d02f578b8f27c88164f1c3892e283fca8b6dd98725beb` |
| `tests/unit/test_pursuit_chance_surface_audit_runner.gd` | 14,525 | `17ddbf99e2e7e54fb92e1d4aa9f3980586bad1e58178f43788e53faa86be1137` |
| `tests/unit/test_pursuit_chance_surface_audit_runner.gd.uid` | 20 | `584d9749892021b2e20527acbfe4ae7a1ae4611933636eb0c230e3055202ba17` |

## Scope、exclusions 与 No-Go

证据范围仅为：**当前 authored tier×heat 有限域的追捕 chance surface、endpoint 返回边界、精确 RNG
stream/cursor 纪律与同 seed 可重放性**。

显式排除：

- `parameter_retuning`；
- `long_horizon_or_policy_outcomes`；
- `battle_or_pursuit_resolution_outcomes`；
- `hp_coin_inventory_prison_or_economy`；
- `skeleton_or_ui_integration`；
- `human_or_product_acceptance`。

No-Go：不据此调整 `TIER_PURSUIT_BASE`、tier 阈值、law heat、衰减或追捕后果；不把完整概率面解释成
30 天触发率、长期压力、战斗胜负、经济收益或玩家接受度；不把本 runner 的压缩 digest 升格为第二份玩法公式；
不声称跨 lab 闭环、skeleton 接线或产品验收完成。
