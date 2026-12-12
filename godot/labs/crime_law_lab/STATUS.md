# crime_law_lab STATUS

> 最后更新：2026-09-04。A19 双居民 consumer 已在候选 tree `f08ec129e75335215374081c7dac1e00e5d7be59` 实现并独立复核；crime_law reducer/schema/公式/RNG 未改。

## 已知问题

- A19 从 A18 `8e6abc4d1cbee736d298ba45cc86451884478a32` / tree `c47886acd969dce600395500929bd2bb4d4e11b6` 采用 A-He+Shen consumer，复用 `crime.assault`、`east_teahouse_floor_1_public` 与既有 CrimeEvent/Ledger/Reducer、wanted、tile law_heat、faction.six_doors。无 schema/公式/RNG/倍数变更。
- 旧 public binding 在非击倒结算、同日恢复后的重放缺口已用 Main 的 current armed target/binding 只读核验关闭；拒绝发生在 reducer/crime/save 之前。原 V2 绕过 oracle、同日恢复、cold reload、错 target/binding、坏 report/witness、save failure 与 exactly-once 路径均已重放。
- 两个fresh两段确认须产生连续独立crime#NNNNNN；旧receipt是历史不是全局锁。保存失败全state/savebytes/sequence/heat/RNG不变，允许新确认同prestate重试。见CONTRACT及docs/design/QINGHE_RESIDENT_VIOLENCE_A19.md。
- 历史chance-surface evidence仅私有open-loop drift oracle（五wanted tier × law_heat0..10000），不是balance/经济/闭环审批。其WRITE helper不保证已有文件原子保留，不升级旧证据为A19save证明。
- pursuit/capture既有；court/prison/ransom/confiscation/jail场景未实现。A19gameplay/native/presentation/HUMAN_ACCEPTANCE未通过。

## 下次建议

- root 收口最终导入、freshness threshold0 与 exact-tree 门禁，精确提交并记录真实 Draft/CI/review 状态。
- pursuit/capture 继续复用既有实现；court/prison/ransom/confiscation/jail 仍需单独合同，不从 A19 顺带扩张。
- 其余居民仅在各自 interaction/content 身份与强反例齐备后扩展；不新增平行 wanted 系统。

- 追捕 chance surface evidence 是私有、open-loop 的 drift oracle：覆盖五档 wanted tier × `law_heat=0..10000`
  的 50,005 个 cell，并观察 `ClLawSim.roll_pursuit` 与命名 `crime` stream；不构成 balance、政策/经济或长时段闭环结论。
- 写盘 helper 以 `FileAccess.WRITE` 写入，失败时不保证原子保留既有目标；本批未测试也不声称 pre-existing sentinel
  preservation。失败/不匹配只能 fail closed，不能报告成功。
- 独立的 `pursuit_policy_audit_runner.gd` 覆盖固定 authored schedule 下 `escape` / `lose` 的有限日窗执法压力比较，使用真实 `ClLawSim` 与命名 RNG；不生成战斗结果，不运行 WorldTick heat decay，也不包含经济、牢狱成本、玩家 UI 或人类验收。
- CLI 在转换前检查完整 signed-int64 十进制范围，拒绝越界 seed/count/days，防止溢出后以不同 seed 发布证据；合法端点、正号和前导零保留。旧证据文件中的源码摘要与测试数量属于初始候选，当前验证以 PR #17 的精确提交记录为准。

## 下次建议

- 真实策略收益或长期结论须在 skeleton 权威循环中另定 policy、完整成本/收益、WorldTick 调度及多窗口协议；复用本局部审计，不复制规则或把 paired seed 当成分歧后的逐事件配对。
- 维护时重跑有限窗口 CLI 双跑、输入边界、相关 GUT 与适用门禁，在 PR 中记录实际目标与精确候选；遇到规则漂移先修订证据范围。

## 不要做

- 不新增平行wanted/星级/heat/追捕入口、CrimeDef/schema/RNG，不让Town或sprite成为witness authority。
- 不把旧chance-surface或A18门当A19实现/平衡/视觉/人工验收。
