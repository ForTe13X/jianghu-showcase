# REPLAY-PRODUCER-READONLY-GUARD-1：Replay producer 可观察净修改防线

> 当前权威 main：`b151b205382e9439530c4b7fdb1481c28c781e78`（tree
> `65538a8736840bdd2fcb570a25f03b74d1b84588`）。本地 tree-equivalent baseline：
> `99df00f1e841c0d483462193bca68c341d30424c`；tree-synchronized pre-fix integration base：
> `6c50f862ec4d4a9be4a6d6329cb6d224b8b0f6fb`（tree `717ad74909d2ec17137b34d1ed07eeaacae3c59e`）。
> 本次三路径修正尚未形成最终 commit；最终 commit/remote head 由 Git Integration Owner 分配，
> 并记录在 PR body 与 transport receipt 中。
> 历史远端 Draft PR #18 head `2039bd999ed76f77e66ef075d9253384024e39de` 基于旧
> `8432dcc7f810424f32289caa3ba20c23e484a1bc`，仅作历史 receipt，不代表当前 merge candidate。
> 本证据只加固
> `ReplayHarness.run` 已有的 producer 只读约束；不修改 `StateHash` 编码、`Reducer` 规则、RNG 派生、
> GameState/save schema、玩法内容或产品循环。

## 结论

基线 harness 会把 live replay state 直接交给 producer，却只在 Reducer 后计算 `StateHash`。因此 producer
可以绕过 `WorldDelta + Reducer` 直接写入 nested Dictionary/Array；`int 1 -> float 1.0`、Dictionary
键序变化和 untyped `Array -> Array[int]` 这类 `StateHash` 等价但运行时不同的修改甚至会以相同 hash
进入 `final_state`。

最终实现把检查放在 producer 返回合法 Array 之后、`Reducer.apply` 之前：每步冻结一份 deep snapshot，
补回 Godot deep duplicate 未保留的 Dictionary/Array readonly flags，再以类型敏感、顺序敏感的递归
comparator 对照 live state。发现任何可观察净变化便点名 step、`push_error` 并令整段 replay 返回 `null`。
调用方的 `initial_state` 始终由 harness 入口 deep-copy 隔离，不会被失败 producer 污染。

这是一道 shared-kernel 机制门，不是恶意 Callable 沙箱。它证明“producer 返回时没有可观察净 state
变化”，不证明 producer 从未短暂写过、没有外部副作用或受资源预算约束。

## 基线 RED：旧 runner 真能泄漏修改

在历史旧 base `8432dcc` 的 pre-guard runner 上运行九测阶段的 focused probe，结果是 `2/9` 通过、`7/9`
失败，`19/33` assertions，`0.452s`。通过的只有 deep readonly read 与同 seed deterministic 两条；七条
mutation probes 全部暴露旧行为：

- nested Dictionary 修改直接进入成功 DTO；
- nested Array 先删值后返回入口态原本合法的 remove delta，旧 runner 先进入 Reducer，报“未找到”，
  而不是 producer boundary；
- later-step 修改会保留已执行前缀并成功返回，而非整段 `null`；
- noncanonical 修改直到 post-Reducer `StateHash` 才失败，诊断归因错误；
- `int -> whole-float`、Dictionary remove/re-add 键、untyped -> typed Array 都能保持同一 StateHash，
  却改变 `final_state` 的精确运行时形状。

| Baseline probe receipt | 值 |
|---|---|
| Probe test SHA-256（九测阶段） | `fccd53967022a2649e1ce236cbe6f8ab503a8eed48924bd091ac76ea54b4dd70` |
| GUT | `2/9` passed；`7` failed；`19/33` assertions；`0.452s` |
| Baseline log SHA-256 | `1dd1e205c9e071110c1a361eb8f1d6b2dee88a583a5fde6a01bf245d6d3832df` |
| Baseline log size | `12734` bytes |

这份 RED **不含**最终追加的 `make_read_only()` 与 self-cycle 两测，不能写成“旧 runner 跑最终十一测
为 2/9”。它的用途是提供因果基线：同一批九测在旧实现上确实会红，而不是只展示 candidate 自证为绿。

## 最终 strict comparator 语义

每个 step 的顺序固定为：

```text
validate Callable
  -> before = state.duplicate(true)
  -> recursively restore Dictionary/Array readonly flags into before
  -> producer(rng, live_state)
  -> require Array return type
  -> exact compare(before, live_state)
  -> Reducer.apply(live_state, deltas)
  -> StateHash.of(post_reducer_state)
```

Exact comparator 的可观察面如下：

- 所有节点的 `typeof` 必须相同，故 `int 1` 与 `float 1.0`、`String` 与 `StringName` 不等价；
- Dictionary 必须有相同 typed metadata、readonly flag、尺寸和 `keys()` insertion order；键须仍为精确
  String，再按对应 key 递归 value；
- Array 必须有相同 typed metadata、readonly flag、尺寸、元素顺序和递归元素值；
- 标量叶值使用 `is_same`；
- 任一 mismatch 都在 Reducer 前统一报告
  `第 <index> 步 producer 修改了只读 state` 并返回 `null`。

Snapshot 已由入口或上一 post-Reducer `StateHash` 证明为有限 canonical tree。Comparator 只沿 snapshot
的有限左侧形状下降；即使 producer 把右侧改成 self-cycle，也会在有限深度遇到 shape/key/type mismatch，
不会沿右侧环无限递归。

Return-type 诊断保持原契约：producer 若返回非 Array，先以“须返回 Array”失败，不再运行 exact
comparator。只要返回的是 Array，purity 门一定先于 Reducer；focused Array 用例用“先直接 remove、再返回
同一 remove delta”钉住这一时点，错误地把门移到 Reducer 后会产生 unexpected remove error。

## 最终 focused coverage

| # | Probe | 冻结行为 |
|---:|---|---|
| 1 | nested Dictionary value mutation | `null` + step 0 producer boundary；caller initial 不变 |
| 2 | nested Array mutation + entry-valid delta | producer boundary 必须早于 Reducer |
| 3 | later-step mutation | 点名 step 1；已成功前缀也随整段丢弃 |
| 4 | mutation to noncanonical float | 统一归因 producer boundary，不泄漏旧 post-hash 诊断 |
| 5 | `int 1 -> float 1.0` | fixture 先证明 StateHash 相同，exact type 门仍拒绝 |
| 6 | Dictionary remove/re-add | fixture 先证明 StateHash 相同，键序门仍拒绝 |
| 7 | untyped -> `Array[int]` | fixture 先证明 StateHash 相同，typed metadata 门仍拒绝 |
| 8 | `Array.make_read_only()` | readonly metadata 门拒绝；caller Array 仍可写 |
| 9 | right-side self-cycle injection | 有限比较、快速 `null`、caller initial 不变 |
| 10 | deep readonly read + valid delta | 合规 producer 成功，深层输入子树不变 |
| 11 | same compliant run twice | 完整 replay DTO exact 相同 |

最终 focused GUT：`11/11` tests、`38` assertions、0 failing、`0.432s`。既有
`test_replay_harness.gd`：`15/15` tests、`47` assertions、0 failing、`0.437s`；既有 golden hashes、
checkpoint/resume、SaveManager round-trip、RNG cursor 与旧 fail-loud 路径均保持通过。

## 性能 receipt：raw +20.118%，不是稳定回归估计

使用未修改的 `godot/labs/core_lab/bench/bench_replay.gd`
（SHA-256 `72ce767020b036c761ee97867b0e228853d20f3710a8940d2642a52325e85475`），在同一
Godot `4.6.2-stable (official)` 隔离容器中分别跑 baseline 与 candidate；每次 invocation 自带 30 场
warm-up，再计时 500 场。三轮原始读数如下：

| Arm | Run | 500 场总耗时 | 每场 resolve | 投影 1000 场 |
|---|---:|---:|---:|---:|
| Baseline | 1 | `5629.6 ms` | `11.259 ms` | `11.26 s` |
| Baseline | 2 | `5599.5 ms` | `11.199 ms` | `11.20 s` |
| Baseline | 3 | `5676.4 ms` | `11.353 ms` | `11.35 s` |
| Candidate | 1 | `6861.2 ms` | `13.722 ms` | `13.72 s` |
| Candidate | 2 | `6580.6 ms` | `13.161 ms` | `13.16 s` |
| Candidate | 3 | `6865.2 ms` | `13.730 ms` | `13.73 s` |
| **三轮 mean** | - | baseline `5635.167 ms` / candidate `6769.000 ms` | baseline `11.270 ms` / candidate `13.538 ms` | - |

三轮 mean 的 raw 差值为：

```text
(13.5376667 / 11.2703333 - 1) * 100 = +20.117713...%  ->  +20.118%
```

这 `+20.118%` 只描述该容器、该时段、三次 invocation 的原始均值。它没有 CPU pinning、独占宿主、
置信区间或预注册性能阈值，不能包装成稳定生产回归、跨机器预测或 acceptance verdict。Candidate 每步新增
一次 full-state deep snapshot、readonly flag traversal 与 exact comparison，这份 bench 量到的是该机制成本；
它不授权删掉 guard，也不证明未来真实 combat resolver 的成本相同。两臂 raw logs 均 exit 0。

## 冻结文件与验证 receipt

最终功能资产是四个文件；本 evidence 是第五个 lab-local 伴生文档。

| 文件 | SHA-256 / UID |
|---|---|
| `godot/core/replay_harness.gd` | `ce170b88fdf92dd35373518cec84355dfcd04078da9d549a5a902dd63fa53832` |
| `godot/labs/core_lab/CONTRACT.md` | `cd27ead262aafab6d3c95cce497ba7c4fc5c793f645f2c86718afb26995170d7` |
| `godot/tests/unit/test_replay_harness_producer_purity.gd` | `1889fb8a9ff163008ae727c35a448ef543770625b40e3cb564858d5897b22703` |
| `godot/tests/unit/test_replay_harness_producer_purity.gd.uid` | SHA-256 `95c41e4f54b9c7df0f1a469fef7923ed16a42fef751bf48555d702d819899bb9`; `uid://bp5baj4iyprnh` |

| 验证项 | Final receipt |
|---|---|
| 本轮 current-main candidate verification | focused purity `12/12`（41 assertions）、existing replay `15/15`（47 assertions）；full GUT `76` scripts / `2582/2582` tests / `30426` assertions；exit 0；110.901s |
| Static gates | `check_gd` 1 changed file/0 fail；`check_rng` 0 violation；`check_lab_boundary` 0 violation；`check_docs` 0 inconsistency；`git diff --check` clean |
| STATUS freshness | 本轮工作树在提交前仍按工具语义显示 core_lab stale 1 commit；coordinator 提交后须重跑 `--threshold 0`，以提交落点作为 freshness authority |
| Historical receipts | 原有旧基线 receipt 仅作历史对照；本表中的 focused/full totals 是本轮 current-main candidate fresh receipt |

复现核心 focused 路径：

```text
python tools/check_gd.py --no-import godot/core/replay_harness.gd godot/tests/unit/test_replay_harness_producer_purity.gd
godot --headless --path godot --check-only -s res://core/replay_harness.gd
godot --headless --path godot --check-only -s res://tests/unit/test_replay_harness_producer_purity.gd
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_replay_harness_producer_purity -gexit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_replay_harness -gexit
godot --headless --path godot -s res://labs/core_lab/bench/bench_replay.gd
python -m unittest discover -s tools/tests -v
```

本轮新增负例：producer 先修改 nested state，再返回包含非法 delta 的 Array；预期先收到 producer purity error（准确 step 0），而不是 Reducer 元素校验错误。该测试与 focused GUT 一并运行。

## Scope 与 exclusions

本证据负责：

- `ReplayHarness.run` 内部 producer-state purity 的可观察净变化检查；
- mutation diagnostic 点名准确 step，且在合法 Array 返回后先于 Reducer；
- 调用方 initial 隔离、整段 fail-closed、合规 golden/determinism 不漂移；
- 一份可复用的 focused regression suite 与 raw performance receipt。

本证据不负责、也不证明：

- **transient writes**：producer 修改后完全恢复，或替换为等值、同类型、同 typed/readonly metadata、同键序
  子树，属于无可观察净变化；
- **identity / alias topology**：canonical state 是值树；本门不把等值容器引用身份当存档或 replay 事实；
- **malicious Callable sandbox**：不阻止死循环、任意内存分配、外部对象/UI/文件副作用，也不提供超时或预算；
- **external transaction rollback**：失败 replay 不承诺回滚 producer 对 harness state 之外对象的写入；
- **non-Array mutation attribution**：非 Array 返回按既有返回型 contract 优先失败，仍为 `null`，但不再追加
  mutation diagnostic；
- **gameplay / product claims**：不改战斗、loot、crime、world、survival、skeleton 或玩家体验；
- **state/save migration**：不改 StateHash 文法、canonical DTO、save_version、schema 或 RNG cursor 编码；
- **performance acceptance**：`+20.118%` 是 raw observation，不是 owner 已接受的预算或调优授权；
- **repository-wide static acceptance**：仅证明本次冻结 tip 通过静态、文档与 freshness 门；不替代 owner 集成后的 exact-tip 重跑。

因此，这份证据可作为其他 lab 接入 `ReplayHarness` 时的 producer purity regression oracle；不能把它解释成
“任意第三方代码安全”“所有副作用都可回滚”或“20.118% 成本已经通过产品验收”。
