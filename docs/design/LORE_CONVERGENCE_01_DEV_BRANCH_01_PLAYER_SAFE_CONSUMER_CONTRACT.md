# LORE-CONVERGENCE-01：Inhabited Qinghe 玩家安全消费契约

状态：`author_side_consumer_contract_draft` · `runtime_binding=none` · `canon=not_authorized` · `human_validation=not_run`

本文件是未来玩家侧观察切片的设计输入，不是 Godot public contract，不写入 GameState，不授予玩家知识，也不把 proposal、review 或机器验证结果提升为 canon。当前基线没有已接纳的 Lore corpus；任何实现都必须等待独立的 EXEC_PLAN capsule、数据 admission、DTO/Reducer/disclosure owner 与测试归属。

## 1. 当前基线与依赖边界

当前基线为 `main@1b5a5ca342b2d178981cb10d514f50e16122565c`，已包含最小 Lore authoring foundation：

- [Lore README](../../lore/README.md)
- [Lore axioms](../../lore/AXIOMS.md)
- [Lore governance](../../lore/GOVERNANCE.md)
- [source schema](../../lore/schema/source_record.schema.json)
- [claim schema](../../lore/schema/claim_record.schema.json)
- [deterministic validator](../../tools/lore_graph.py)
- [validator tests](../../tools/tests/test_lore_graph.py)

这些 foundation 文件允许 author/proposal 层为空，并明确禁止机器验证、player knowledge、runtime state 与 canon promotion 互相偷换。

本契约不绑定任何当前 Lore ID。旧 PR #20/PR #10 文档中的 ID 均为 deferred external dependency，不能视为 baseline-resolved、player-visible 或 runtime-ready。旧 overlay 的 proposal、collection、source、claim、view、build 与 receipt 不得复制到本分支。

## 2. 未来可玩切片：普通生活中的水与卫生观察

目标是让玩家在一个未来获准的 Qinghe 街区中：

1. 观察可见的容器、沉淀、覆盖物、扫除痕迹或排水表面；
2. 向在场人物询问其所见或所知；
3. 记录“观察到什么”与“仍不可判断什么”；
4. 在返回、复访或取得明确证据后看到可追溯的变化。

这只是 author-side evidence ladder 的候选消费面。它不得直接输出水质、卫生等级、资源数量、路线可达性、健康数值、火险结论或 canon/runtime 事实。

## 3. 玩家动作与可见反馈

以下是概念动作名，不是新增注册 ID，也不是当前 runtime action contract：

| 概念动作 | 允许的可见反馈 | 明确不允许 |
| --- | --- | --- |
| observe surface | 记录可见表面、位置范围、遮挡与观察时间窗 | 推导水质、卫生、温度、健康或安全等级 |
| ask context | 显示人物口述及其来源/不确定性标签 | 把口述变成事实、见证、责任或玩家已知真相 |
| record uncertainty | 保存“未知/冲突/无法判断” | 用 unknown 等同 false、absence 或无事发生 |
| revisit after change | 显示前后观察差异及 provenance | 直接写 Lore、GameState、inventory、quest 或 relationship |

可见后果只能是表面描述、证据状态或“仍不可判断”。任何数值后果、路线后果、健康后果、执法后果与玩家知识投影都需要另行授权的产品 contract。

## 4. 建议的未来只读报告形状

只有在未来 owner 建立 public contract 后，才可定义具体 DTO。当前仅保留不绑定 schema 的字段语义：

```text
ObservationReport {
  report_id,
  location_ref,
  observation_window,
  visible_features[],
  speaker_reports[],
  uncertainty_labels[],
  evidence_refs[],
  unresolved_questions[],
  provenance,
  runtime_binding: none
}
```

`evidence_refs` 必须来自已 admission 的 source/claim 数据，并通过 foundation schema 与 validator；空数据时报告只能表达“没有可用 evidence”，不能伪造结论。报告是只读输入，不是 reducer intent、save delta、RNG 输入或 player knowledge 写入。

## 5. Provenance 与 admission 门

未来数据必须遵守当前 foundation 的 source/claim schema：

- authority 只能在 author/proposal 层，不能写 canon/player/runtime；
- `human_validation=passed` 不得由机器或本契约声明；
- claim 必须有至少一个唯一 source reference；
- source provenance 的 locator 与 license 必须存在且非空；
- proposal/review/source/claim 的 admission、human decision、player acquisition、runtime projection 分开记录；
- 每个显示字段必须能回溯到 exact admitted record，不能由自然语言或别名拼装新 ID。

## 6. 必须拒绝的推论

- proposal 存在、source 可见或 strict 通过 ≠ canon truth、authenticated source 或 player acquisition；
- 沉淀、覆盖、扫除、排水痕迹 ≠ 水质、卫生、安全处置、资源价值、路线可达或健康状态；
- 口述、抄记、转述 ≠ 独立证据、目击、责任或因果；
- unknown visibility ≠ false、absence 或“没有发生”；
- 位置描述 ≠ current POI identity、access endpoint 或安全状态；
- report/evidence ≠ GameState、inventory、market、quest、CrimeEvent、relationship 或 NPC schedule。

## 7. 未授权项与恢复条件

本契约禁止：

- 新增或登记 Lore ID/tag/predicate/schema；
- 复制旧 PR #10 corpus 或 PR #20 overlay；
- 修改 `lore/data/**`、player views、build/wiki projection 或 canon；
- 写入 reducer、save、RNG、GameState、player knowledge、inventory、health、law、quest、relationship 或 runtime visibility；
- 以本文件解除任何现行产品阻塞或替代 owner 决策。

实现前必须由 dev-branch-01 owner 提供：exact admitted records、source/claim closure、payload digest、disclosure/acquisition policy、Reducer 与 DTO owner、deterministic tests、相关 lab contract、human/canon decision 记录。没有这些输入，唯一合法状态是设计草案。
