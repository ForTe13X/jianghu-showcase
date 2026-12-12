# SE2-PORT-1 clean-main Survival/Economy 验证回执

> 日期：2026-08-12
> 结论：**自动门通过；可进入 Draft review，不代表可合入 main、公开发布或真人理解门通过。**

## 1. 不可变输入与拓扑

- 目标基线：`main@6541b4ddbd0d5c604d7a375cb612935bcd1aefd7`。
- 经评审最终 source snapshot：`2251feac1934651af219ea5d7846538dfc71e03d`。
- mainline port 决策：`40c017c8d43cec660dea4c84df0a8c27cdba675c`。
- 本树运行时验证源：`63d6516127d8075bb31f8b564a975ca4faa9beeb`，tree
  `f795515dc54f63be0621f93099225c638cb54a75`。
- source commit 相对基线：40 paths，`+4932/-4127`。它是按 symbol/contract 语义移植的结果，不是 merge、rebase、
  cherry-pick 或整文件覆盖旧栈；旧 checkpoint 到 source 的 grid/Tier3/combat lineage 没有进入本分支。

旧 PR7/8/9/11 的测试、PNG 与 receipt 只用来定位待保留语义，不被冒充为本树绿灯。本回执的命令与产物全部在
`63d6516` 的 clean-main 专用 worktree 上重跑；回执自身与 docs facts 的后续提交不改运行时代码。

### 1.1 Integration authority 对账

- `main@6541b4dd` 仍是已合入产品权威；本分支不因本地全绿自动升格为产品事实。
- `codex/se2-survival-mainline-port-20260812` 是唯一 main-based Survival/Economy integration candidate；旧
  PR7/8/9/11/12 只保留 source/provenance 角色，禁止逐个合并或把其绿灯当本分支绿灯。
- `c970d209` exact I0 与 R10-20/I1 是 pre-survival acceptance 历史，不再承担可执行派棒或 integration authority；
  其连续完成路径与三名真人理解门仍为未完成的人类证据，不被本 port supersede 成“已通过”。
- 产品 `codex/grid-combat-b1-wip@5ad4bf8` 的 dirty overlay 不属于本分支输入或写集合，也不是新的集成基线。
- 用户已于 2026-08-12 明确授权远端写入；本轮发布前复核确认仓库仍为 PRIVATE、默认分支为 `main`、远端尚无
  同名 branch 或 PR，ancestry、43-path scope、docs/status 与 README 保护块均未漂移。授权只覆盖推送当前分支并创建
  base=`main` 的单一 Draft PR。用户随后把 PR 冲突、Ready/merge 与安全分支整理委托给 root；这些动作仍须逐项满足
  exact-tip 门、远端 review/CI、人类验收与可恢复性条件，不能把授权本身当作通过证据。
- 远端交付结果：Draft PR [#13](https://github.com/ForTe13X/Jianghu/pull/13) 精确以 `main@6541b4d` 为 base，
  初始 head `8bf293d`，GitHub 报 `CLEAN/MERGEABLE`、43 paths、无 status checks / review decision。旧 stacked
  PR #7/#8/#9/#11/#12 已留言说明由 #13 supersede 后关闭；其 branches/commits 未删，继续作为 provenance/recovery。
  独立 Lore PR #10 与其他非 Survival PR 未纳入本次治理。

## 2. 闭环内容与非目标

完成：

- P0：`save_version=5`，顶层 `coin/satiety/morale/commodities`，`survival` RNG 命名流，真实 main v4→v5
  加性迁移与 StateHash 冻结；
- P1：逐日温饱、终局总门、mixed 消耗品、M3 资源池耗竭/货资聚合/同批提交；
- P2：M4 权威 catalog 报价、装备保留、两腿原子 settlement、成功后 transient receipt；
- P3：M6a `black_market && market_access>0` 的 `illegal` 单件匿名出手，2 资产腿 + `crime.contraband`
  7 腿一次 Reducer apply，pre-state hash 与逐腿 canonical plan 复核；
- P4：有限窗口 detector、整型溢出 fail-closed、自动布局门与四态真实 framebuffer。

未做：morale 消费者、commodity 货币化、库存/钱包/动态价格、全局 illegal supply 有限证明、自赏、第三方领赏、
named venue/counterparty、scene/data/ID/tag/Lore/grid/combat 改动。三件 `illegal` 都仍有真实掉表消费者；本棒只证明
`production_events==0` 的给定库存窗口不复制资源，不证明 farm→loot→fence 全局闭环有限。

## 3. 真实 v4→v5 迁移 fixture

fixture：`godot/data/saves/fixtures/save_v4_main_6541b4d.json`

- 文件：7,073 bytes；SHA-256
  `0cdc6fb631ca1f08741a3db8a980dc848e57c0351987ae391c0b2ff2f51e5444`。
- 生成源：detached exact `main@6541b4dd` 上的 `SkeletonGameState.new_game(43)`，再由真实
  `SaveManager.save(..., save_version=4)` 生成；不是从 v5 state 删除键的 synthetic fixture。
- v4 input StateHash：`6125a9785ea4d11d5296b6750720f6f1f401f24c7614e316ed344172760776e1`。
- v5 migrated StateHash：`86bbc5cc67ba0818d0bcf498e1603023b16b985e839b7ef7f3c87588f2fa1d1e`。
- 测试逐项固定：输入 bytes 不变；只新增 `coin=0/satiety=100/morale=100/commodities={}`；所有旧 subtree
  逐值不变；迁移幂等；四个新键任改单键都会改变 StateHash；不给 consumer migration 时 v4 拒载。

## 4. 自动门与测试

环境：Godot `4.6.2.stable`，GUT `9.6.0`，Python stdlib 门，Windows/PowerShell。

```text
python tools/check_gd.py
  PASS · 138 files · 0 failures
python tools/check_rng.py
  PASS · 136 files · 0 violations
python tools/check_lab_boundary.py
  PASS · 69 files · 0 violations
python tools/check_content.py
  PASS · 232 content files · 0 violations · 44 documented skips
python tools/check_project.py
  PASS · 10/10
python -m unittest tools.tests.test_check_lab_boundary tools.tests.test_check_content \
  tools.tests.test_hooks tools.tests.test_check_docs tools.tests.test_check_status_freshness
  PASS · 270 tests
godot --headless --path godot --import --quit
  PASS · exit 0
```

Focused GUT 均 exit 0：save manager 47、RNG 41、item def 62、game state 136、market 12、Skeleton Main 146、
WorldScreen 124、loop sim 166、battle log 35、font coverage 11。重点 mutation 包括：v4 加性迁移、旧 RNG 流不漂、
terminal 原子回滚、resource-only 零 RNG、commodity/int64 溢出、M4 第二腿拒绝、M6a 0..8 每腿替换、stale plan
重放、terminal/profile/capacity overflow→N/A、真实 M4/M6a 双跑 fixture。

全量命令：

```text
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
```

结果：**68 scripts，2504/2504 tests，29,471 assertions，141.246s，exit 0**。ignored 完整日志仅作本地完整性锚：
1,226,850 bytes，SHA-256 `32ae29a338551ccf5fada77150e2ec22534e863c7f0dcc2adbecaeb63bb8f72f`；
它不是 CI、附件或仓内 durable artifact。

## 5. 640×360 真实 framebuffer

durable producer：`godot/labs/skeleton_lab/sim/m6a_visual_probe.gd`，7,825 bytes，SHA-256
`be4904649b954fdce076c3f5564a2b3bd6cd04c2b4e3fe5682377be1f3b6ee45`。每个 case 的 exact invocation：

```text
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- \
  --case <enabled|hp0|equipped|receipt> --out <absolute-640x360.png>
```

本轮在真实 Radeon/OpenGL framebuffer 上四次 exit 0；每张图均为 640×360，目标行进入 Scroll viewport，固定 Back
仍在 viewport 内：

| case | bytes | SHA-256 | 核心可见证据 |
|---|---:|---|---|
| enabled | 12,804 | `951155c7472e2a1dfebdf6d3e085a3258d69406992dfe0278925d0945941e504` | 毒药粉，得 1，罪值+20，热度+500 |
| hp0 | 12,791 | `798265e787ec75da286c1d749b3720f5874bdc0fa90fed69a568c74214a2ac8d` | 同源后果，disabled「力竭，无法出手」 |
| equipped | 14,011 | `c6208b90ee2cc219c5d10986306c041b22ddd579dfb44a66d8210fbff28628f5` | 毒芒针，disabled「身上占用，无余件」 |
| receipt | 13,710 | `f06946ccb21e0d5123581b2a2cd84669845a4af62f7787d5552a497b3346e07c` | 真实九腿提交后钱 0→1、罪值 20、热度 500 |

PNG 位于 ignored `reports/raw/se2/`，不随提交发布；producer、命令、fixture 与输出摘要足以重新生成。本门是结构/可读性
证据，不是跨机 pixel golden，也不能代替真人理解门。

## 6. Hygiene、保护面与恢复

- `README.md` lines 1–24 的开工哈希为
  `e13f905befb19cc3adb30060615dcc8f50b68c44e7d66d5e020f407d866fdfba`（1,469 bytes）；最终 docs facts
  只允许改其下方数字，首屏 `reports/demo/battle.gif` 块必须保持同 hash。
- `git diff 6541b4dd -- reports/demo` exit 0；`.tscn`、`project.godot`、Lore、IDs/tags、crime/world authored
  data 均不在 changed set。
- 产品目录的既有 dirty overlay 属其他任务，未读取为 integration target、未 reset/clean/覆盖。
- detached v4 fixture 生成 worktree 是可复核来源，仍按 active audit/recovery 保留；本棒不自动删除 worktree/ref。
- 旧 Survival PR branches/receipts 是 `legacy_but_referenced`，不是 cleanup 或自动删分支候选。

## 7. Docs-only 收尾门

本报告入树后重新实测为：2504 条 GUT、68 个测试文件、8 份 ADR、108 份根级聚合报告；README/ROADMAP 仅更新这些
动态事实与本回执入口。结果：`check_docs.py` 0 mismatch / 0 gate omission；
`check_status_freshness.py --threshold 0` 六个 lab 均 0 behind；README lines 1–24 仍是 1,469 bytes、SHA-256
`e13f905befb19cc3adb30060615dcc8f50b68c44e7d66d5e020f407d866fdfba`。docs-only 收尾不改变上述运行时
source commit；最终 changed-path/diff-check 仍必须在 handoff commit 前保持绿色。

2026-08-12 下一 heartbeat 复核：最新只读 main-repo review `ca6ed0c` 的 MR-020/MR-025 发生在本 port 提交前；
本分支已关闭其中“没有 main-based runtime branch/fresh receipt”的实现部分；用户随后明确授权 root 负责 direct-main PR
及其冲突/合并治理；#13 已创建且无文本冲突，但远端 review/CI 与 human acceptance 仍开，故保持 Draft。
评审结论作为 advisory provenance 保留，不回写其独立 worktree。
