# combat_lab STATUS

> 当前交接：2026-10-11。实时战斗的进行状态见 [game/STATUS.md](../../game/STATUS.md)；下方 2026-09 的 A19/A184/A179 文本是历史记录，不再指派当前工作。

## 已知问题

- `combat_lab` 的既有 schema-1 `standoff` arena、自动战斗与 BattleReport 消费者保持原兼容路径。另立的 schema-2 `standoff_rt_v2.json` 明确 D01 乱葬岗 3×6、中央单 portal、玩家侧两格不可通行墓碑及来源部署带；它是来源几何数据，尚未打开实时世界入口。
- D01 投影和独立候选已能检查/消费该来源几何。12×8 宽场与 3×6 可视环境两种试玩场景是 `combat_rt_lab` 的独立实验；其牌、行动时序、韧性和美术未成为本模块的传统战斗或世界结算规则。
- 来源几何已验证，但人工操作手感、两盗墓贼平衡、侧翼使用、生产美术和实时世界路线均未验收。

## 下次建议

- 使用独立试玩与原生画面比较 3×6 可视环境、12×8 可走区域；记录侧翼是否被玩家/NPC 实际使用，再由 owner 决定扩大来源几何与否。
- 若决定提升宽场，先在本模块明确地图、portal、部署、阻挡/代价等来源数据，再同步投影、调用方、合同及测试。保留 schema-1 arena 与自动战报消费的回归。

## 不要做

- 不从场景图像推断可走格、墓碑、掩体或攻击射程；图片是呈现，来源几何与实时 terrain 由显式数据决定。
- 不把独立实验的 12×8 JSON 当作已批准的 D01 世界 arena；不因截图或脚本胜利而开放世界奖励、结算或改写 legacy producer。

## 历史状态记录（2026-09；仅供追溯）

> 最后更新：2026-09-04。A19 Shen 普通居民 carrier 已在候选 tree `f08ec129e75335215374081c7dac1e00e5d7be59` 实现并独立复核；尚待 root 最终导入、提交与 Draft PR 运输。

## 已知问题

- Exact source A18 `8e6abc4d1cbee736d298ba45cc86451884478a32` / tree `c47886acd969dce600395500929bd2bb4d4e11b6`；候选 tree `f08ec129e75335215374081c7dac1e00e5d7be59`。ADR-0016 `spatial_duel` 仍是唯一 producer：两端部署、自动移动/接触、障碍/代价/掩体/隘口与 BattleReport v3 均由模拟生成。
- Shen 独立 loadout/encounter 已接入同一茶棚 arena；真实 loader、assembler、v3 movement/obstacle/contact/cue/replay 与 roster identity 由定向、全量和独立反例覆盖。A-He 内容与 producer 不变。
- 保持A-He内容、arena/portal/deployment、skill/AI/sim/RNG不动。不同角色同stats不允许互换report。现有七个skill cue语义不代表coherent技能动画/sprite素材已经制成。
- spatial breakout_focus仍因缺版本化escape语义fail-closed，不改为kill/legacy flee；v1/v2 legacy兼容边界不变。原生多帧/视觉/干净音画/Human Acceptance未完成。

## 下次建议

- root 最终导入、共享文档门禁与精确白名单提交；更新匹配 Draft PR，并把 CI/reviews/native/人工逐项分开。
- Following：只在 BattleReport consumer 层绑定角色 sprite、accepted-movement 帧和不同 `skill_cue` 的视觉动画；renderer 不重算路径、命中或障碍利用。
- 其余普通居民逐个有限扩展，须各自 identity/content/oracle，不自动套用 Shen。

## 不要做

- 不新增combat框架、RNG、技能位移、parallel pursuit、render-planner或从图像推断障碍。
- 不改A-He JSON/arena/protectedgeometry；不以注册新ID当载入/实现/平衡/美术通过。

## 当前执行 capsule（A184 · 原PR47空间cue闭合 · 2026-09-12）

- Current / owner root：实际输入main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` / tree `cb2eda4f50cdb03fd0bfbdee2081ea823b59b549`。A183原46已合并，开放43→42。本批整合原47两提交14路径，将雷音拳/奔雷刀提升为既有SkillDef v2 cue数据，回放/UI同步闭集；不改技能gameplay payload。
- 已测 / owner root：已测运行树 `3c3943cb66827d27d01d28d0180f2f34de419595`：全GUT 2920/2920、45710断言、89脚本；175编译零失败，Python387项含1跳过，适用静态/docs/facts/freshness通过。五目标suite实际计数见TECHNICAL_GATES；最终树仅更新本三份进度文档，独立技术/原生/交付复核仍分别待完成。
- Ready：保留实际main的R10全局cue唯一性与所有spatial wave闭包、A182严格来源校验和A183持久化loadout域；独立核control/oneshot两个carrier、legacy v2兼容、breakout准入前拒绝、严格事件集合与消费者只读。目标/full gates已通过；独立技术最终绑定与原生回归尚待本轮验证，旧结果不继承。
- Following / owner root：通过后复用原47正常生命周期并重算原48独有范围。两新cue仅工程placeholder语义映射，不提升完整sprite/FX、来源/运行时素材、视觉或Human；完整生活环NOT_RUN，A165 HOLD/sourcefalse与楼梯/交互点、遮挡、重复提示、战盘标题及连续动画缺口保持。
- Hygiene：原104工作树及9dirtyWT/97条记录保留，新增第105隔离候选；四处旧文档冲突保留实际main历史，旧A11固定语料测试只补充R10而不替代它。


## 历史状态（A179 · 以下保留原始候选记录，不是当前待办）

> 覆盖式更新：2026-09-12，A179 空间战盘与首名普通居民整合候选；实际交付以精确远端回读为准。

## 已知问题

- 输入实际 main `422152b14fe14080f349bebdb06c52b05c99aa85` / tree `3c5fc8e1f0a28625624d71d666287cb497f076de`。A178 必要契约 PR89 已合并；本批保留原 PR39–42 历史，整合空间 producer/replay 与东茶棚一层普通居民阿禾入口，保留当前 main 的已有修复。
- 候选同时实现 TacticalMapSpec/SkillDef v2、BattleReport v3：自动部署、完整计划路径与单边移动、障碍利用、接触与招式 cue；renderer 只消费不可变报告。旧版 arena/report 路径保留，不混用版本。
- 普通阿禾入口需同址同层有效焦点、可行动、场景可见在树中且无弹窗；两阶段确认由 Main 复核，再经同一战斗结算、见证犯罪与保存 authority 提交一次。重放、陈旧绑定、伤亡/身份/HP 不闭合报告和保存前拒绝不得改变 canonical state。冷启动局部位置回声明入口，持久后果由存档恢复。不是全镇任意居民覆盖。
- 独立反例推动修复：生命周期守卫、R10 全局 cue/全部波次技能准入、路径/地图/低血量 int64 边界、战报终态与伤亡/起点绑定、障碍数值和失败报告传播。R0 虽全量2851测试通过仍被证伪，不能沿用其批准。最终候选测试与原生结果见 A179 精确证据包，尚待最终锁定与交付。
- 保存前拒绝/preflight 保留全部槽字节；晚期 I/O 失败沿用 core 轮转与旧状态冷读恢复语义，不承诺物理槽原位回滚。自愿校场与既有生活动作不因此变成犯罪。
- prototype仅历史设计参照；A165 美术 HOLD、源采用 false、完整生活循环与 Human Acceptance NOT_RUN。工程测试和原生可运行证据均不替代视觉或人工验收。

## 下次建议

- root 在最终技术与独立复核通过后锁定精确提交，执行真实普通阿禾两阶段交互→自动战斗→后果→返回→冷读，完成原 PR42 交付回读。原 PR39/40/41 仅在逐项证明内容已采用且无剩余工作后处置；不得仅凭祖先关系关闭。
- 直接下游原 PR43 须基于实际交付 main 重审完整差异与四处预合并冲突，不继承旧批准。美术入口消费者/状态提案仍未派发。

## 不要做

- 不将一个室内居民扩称全居民/全生活循环；不让 renderer 重模拟或建立平行犯罪/保存权威。
- 不改未知 WIP，不删除旧对象、分支、工作树或封包；零托管 checks 不称 CI PASS。
