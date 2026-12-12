# LORE-CONVERGENCE-01：当前 Foundation 对账与未来消费边界

状态：`draft_reconciliation` · `author_side_only` · `runtime_binding=none` · `canon=not_authorized` · `human_validation=not_run`

本文件重建自当前基线，不是 Git admission、Lore promotion、运行时解锁或旧 PR receipt 的续用声明。

## 1. 事实基线

- worktree：`E:\Documents\Dev\Jianghu-inhabited-qinghe-restack-20260820`
- branch：`codex/inhabited-qinghe-restack-20260820`
- authoritative baseline：`main@1b5a5ca342b2d178981cb10d514f50e16122565c`
- foundation surface：schema、治理/公理文档、只读 validator 与测试；Lore data workspace 可为空。
- 当前不承认 PR #10 corpus、旧 PR #20 overlay、player views、build projections、narratives、assets 或旧 receipts。

当前 foundation 的权威入口：

- [Lore README](../../lore/README.md)
- [Lore axioms](../../lore/AXIOMS.md)
- [Lore governance](../../lore/GOVERNANCE.md)
- [source schema](../../lore/schema/source_record.schema.json)
- [claim schema](../../lore/schema/claim_record.schema.json)
- [validator](../../tools/lore_graph.py)
- [validator tests](../../tools/tests/test_lore_graph.py)

旧 PR #20 文档中的 foundation 数字、package 数量、fixture 数量、overlay receipt 与 branch snapshot 都是历史 advisory evidence，不是当前 base proof。由于当前 baseline 没有对应 corpus，它们不能参与基线计数、closure 或 runtime readiness 判断。

## 2. Foundation delta

当前可确认的 foundation delta 只有“可验证的空 authoring substrate”：

1. source/claim 记录有显式 schema 与 allowed-key closure；
2. authority 仅允许 author/proposal，canon/player/runtime 不属于 foundation admission；
3. human validation 不能由机器声明 passed；
4. claim source references 必须非空、唯一并闭合到 source records；
5. validator 是 deterministic/read-only，空 workspace 是合法状态；
6. governance 明确 author、proposal、canon、player、runtime、human 层之间的停止线。

不存在 foundation-resolved 的 Lore view、claim、source、proposal、collection、convergence review 或 player projection。

## 3. 旧栈 ID 对账

以下 25 个 ID-like token 均来自旧 PR #20 文档。它们在当前 baseline 中均未解析，因此统一归类为 `deferred_external_dependency`，不得称为 baseline-resolved、admitted、player-visible 或 runtime-ready：

### Claims（11）

```text
claim.event.black_dike_breach.year_authorial
claim.event.black_dike_breach.year_testimony
claim.event.breach.affected_households
claim.event.grave.affected_six_doors
claim.event.qinghe_lost_escort.guild_blame
claim.mystery.cargo.concealed_guild
claim.place.grave.site_black_dike_dead
claim.place.office.holds_docket
claim.text.docket.concerns_hidden_cargo
claim.text.ledger.conceals_removed_pages
claim.text.letter.conceals_sender
```

### Sources（6）

```text
source.in_world.black_dike_rubbing
source.in_world.gravedigger_testimony
source.in_world.old_letter
source.in_world.qinghe_gazetteer_8
source.in_world.six_doors_docket
source.in_world.tongyuan_ledger
```

### Player views（4）

```text
view.player.qinghe_black_dike_investigation
view.player.qinghe_case_docket_insight
view.player.qinghe_lost_escort_inquiry
view.player.qinghe_public_baseline
```

### Proposal/convergence inputs（4）

```text
proposal.lore.hearth_ash_cooling_crocks_and_false_safe_disposal_reports
proposal.lore.settling_cloth_water_jars_and_false_clean_water_reports
proposal.lore.sweepings_shard_baskets_and_false_complete_removal_reports
proposal.lore.washwater_channel_lip_marks_and_false_clear_outflow_reports
```

The old sanitation convergence name is not repeated as an admitted identifier here; it remains a generic future design theme only. No placeholder records are created for any of the 25 tokens.

## 4. Post-foundation delta与冲突结论

- PR #10 的 corpus、projection、player view 与 asset surface 不在当前 baseline；不能通过复制恢复。
- PR #20 的 player-safe contract 曾把旧 IDs 当作 baseline candidates；本次重写移除该假设。
- 旧 receipts 可能证明旧 worktree 的某一时点状态，但不证明当前 `main@1b5a5ca` 已 admission。
- 当前唯一可复用的消费价值是“普通生活中的水与卫生观察”这一未来 slice：玩家可观察、问询、记录未知，但不得导出水质、卫生、资源、路线、健康或 canon/runtime 事实。
- foundation 的空 workspace 语义优先于任何旧 corpus 数字；未来 corpus 必须在独立 admission baton 中重新生成 digest、source/claim closure 与 human/runtime 边界。

## 5. 未来消费接口与停止线

未来产品若要消费该 slice，必须新增独立 owner capsule，而不是从本文件直接接入。最小输入包括：

- exact admitted source/claim records；
- source provenance 与 claim closure；
- player acquisition/disclosure policy；
- 只读 DTO 与 reducer owner；
- deterministic negative tests；
- human/canon decision 记录；
- 与目标 lab 对齐的 public contract。

在这些输入出现前，任何旧栈 ID 的引用都必须 fail closed。特别是：

```text
unresolved old-stack ID
≠ baseline-resolved ID
≠ admitted evidence
≠ player knowledge
≠ runtime-ready input
```

本轮不修改 foundation、schema、registry、validator、tests、语料、生成面、runtime 或资产。
