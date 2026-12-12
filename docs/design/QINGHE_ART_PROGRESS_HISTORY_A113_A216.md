# PR87 A113–A216 文档演化历史

本页保存历史原文，不是当前派发、来源许可、图像查看或验收声明。执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准；[美术规则](FOUR_GAME_ART_SYNTHESIS.md)与[检查表](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)维持各自现行门槛。

来源：原PR87 `dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca`，实际base `df41c9cd41a73c88382fb4bceb8f815317844782`，87个提交仅涉及八文档。完整分支另含未采用祖先工作；本页不授其运行时或美术资格。ROADMAP纠正服从现行ADR-0015/0016，旧Round10描述作为历史。

按完整新增/删除片段的UTF-8 SHA256去重。候选既有八文档已完整出现的片段在覆盖索引列出位置；其余片段以下按原文代码块保存。代码块内相对路径属于所列来源路径/提交，不是本页导航；错误、旧待办、失败与未完成状态均保留，不能当成当前事实。逐提交完整事件/文本摘要与指向见本批 `HISTORY_COVERAGE.json`；原分支和全部提交永久保留本轮，不改封存输出。

## 提交索引

- `a1ced83d083446c34604c702553d4a95ed8d5b57` [docs] record art reference anchors and texture acceptance criteria
- `b2ee650b378b4365aabe515204f8e514da50ebc7` docs: clarify roof reference provenance and handoff link
- `d0db4b679f3f35d8aafd8628ed817bb68be0158b` [docs] clarify current art reference progress and blocked image review
- `fe368cec0ad95d63aefcb775d4f434a61fd1366c` [docs] unblock roof reference study with inspected user attachment
- `0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` [docs] record bounded Six Doors roof material successor scope
- `4d5a143fb16ad8499504f0cf82a1a6087c5e8926` [docs] pin Six Doors material study recipe and review limits
- `4129bde5cb0b59399bcf0210a05da7372629823e` [docs] record Six Doors material study and visual rejection
- `e93571c7a0187035ad8e086a8c80507656a6beed` [docs] assess continuous Six Doors roof material study
- `de20c9078467d54def7e02e7f053db35b1f7f442` [docs] clarify Six Doors roof identity scope before production
- `ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` [docs] define Six Doors default identity layer responsibilities
- `14ed8f802345c4cea4cb8a16ca74320948b3ac30` [docs] record Six Doors edge layout limits and contract dependency
- `d0e77cab1802d70a492373aebdd9ddcfa0a4766d` [docs] reject incoherent Six Doors outdoor apron reinterpretation
- `d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` [docs] define bounded Six Doors cover-shell representation study
- `4c382615302f69fd0aee88c6f52e83df442ab10c` [docs] assess Six Doors cover-shell form study
- `fbd3f0e1baec921424f472ed4cb2672b66876b6a` [docs] assess Six Doors north-entry composition
- `324ffbf1e0ec2868001aa313b81f8747396a82f3` [docs] assess Six Doors authored north approach
- `02e3964b96921d4fb00c2a085859747d7253f909` [docs] bound Six Doors north eave study
- `4740f8cd20fa1c0894c3070b2809e4e0270faf37` [docs] assess Six Doors north eave diagnostic
- `306c4ffd4982f77bd404da452af4557ead9e9c9e` [docs] clarify Six Doors entrance source duties
- `bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` [docs] assess Six Doors joint entry diagnostic
- `81b327713e73b3b01f150fca9a0ab291deb27c58` [docs] reconcile facade feasibility and reference evidence
- `2f22323148ac20857af3f0600a4b524146f284ab` [docs] select a coherent Six Doors diagnostic projection
- `03c388ef29015fd672d2f084a3756c804d2b7768` [docs] define Six Doors offline diagnostic source contract
- `790c1a032e371316a997d198ec9f893b68d29f0e` [docs] record Six Doors north-view diagnostic results
- `ef154239e087f9d149eab656c82f6b599862530d` [docs] refine Six Doors equipment-rack diagnostic
- `77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` [docs] review Six Doors civic cue feasibility
- `51a0c73bee2fbdfe46f4022656040d440c452a16` [docs] define drum support and persistent diagnostic role
- `4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` [docs] record standing drum diagnostic review
- `05ea8870e3ec2a18d0cd4220199823983e9c2fd8` [docs] record guarded entrance proposal review
- `0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` [docs] record entrance component and state contract
- `8c7f98fb9795de2d5fc0377fdd6caabe286508b6` [docs] record finite entrance pixel recipe
- `f3d3fd9b8594e081a6b07c6bcce5818770b471f7` [docs] record entrance diagnostic and review
- `dce76a8bb23dc8d991eae881404e936b1a480869` [docs] record entrance form revision scope
- `81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` [docs] record entrance state contract successor
- `0ff965cbb0b5fd729001235c637ce2353e34067b` [docs] record rear-fold material recipe boundary
- `daf2eaf9d1f82dbee31333370cebb9585f721dd2` [docs] record rear-fold native diagnostic limits
- `c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` [docs] prioritize PR cleanup and record audit delivery
- `a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` [docs] record PR16 delivery and next stacked cleanup
- `6ae29ed79a665539a2728b54d0bbf119c60e59fc` [docs] record PR30 delivery and next stacked cleanup
- `cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` [docs] record merged PR31 and next dependent repair
- `95ee28fa69f69f5b848f1826cb2b233873ee7996` [docs] reconcile PR32 delivery and Qinghe next work
- `cf6120519d0f0ed533d6e0afd355e58060eb4e15` [docs] reconcile PR33 delivery and Qinghe next work
- `44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` [docs] reconcile PR34 authority delivery and next housing review
- `5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` [docs] record world authority correction and housing next scope
- `19480df0b32468d1930e5b47cfcd9c0fd63e9682` [docs] record bounded inn rest delivery and rival next scope
- `fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` [docs] record bounded rival locality and next backlog scope
- `ea818c163653edf67eb7f2f006610a9db778c98f` [docs] record bounded rival locality and next backlog scope
- `a783365d94fe6db189376027bc26b1f7cc205c1b` [docs] record spatial contract prerequisite delivery
- `370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` [docs] record spatial resident delivery
- `fafa91c797d68396e657012a71e4683da8769bb7` [docs] record roof movement delivery
- `733141b5f91af2054368eeab218c1f2bff99f8fd` [docs] record living Journal and market delivery
- `898a0a4a770c26981d764df5e57354194248f8c8` [docs] record source capsule delivery
- `086ba3f9a8f847d55f9bee5147f1e333490f52e5` [docs] record loadout domain delivery
- `c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` [docs] record spatial cue delivery
- `426d49ac81fe47839b23e385fcbcb71cd9bbe30f` docs: record A185 sparse chrome delivery
- `337acc4e4d56bc65e4f110b22468982b6f0a4b96` docs: record A186 admission fixes and PR50 next
- `e9ecc12e11381b75a64412c786dd2f12f4b67959` [docs] record PR50 delivery and next scene-first UI scope
- `30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` [docs] record A188 scene-first draft and native gate
- `3c993f7836df9472d1ca404abe69f381049dec9c` [docs] record A189 replacement and dependency disposition
- `14981d6c5fd1eec27e165750619e8ef3d6025ef9` [docs] sync A190 contract adoption and acceptance limits
- `9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` [docs] preserve historical A38 adoption status snapshots
- `dc87d734b7aa0f9f2082fc197f1266d593c32cf9` [docs] sync A191 validator delivery and retained art gates
- `a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` docs: sync authored food delivery and preserved art gates
- `9fc7279a5c114ad129785bf12bf1e4c468525f55` docs: sync adopted teahouse contract and preserved art gates
- `69ceefbfbb6c9591723312e84be0a2b74ceb4583` docs: sync admission contract delivery and retained art gates
- `01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` docs: synchronize complete art entry delivery and retained gates
- `5f987448214457f365629b734832a0a0ca737f81` docs: synchronize verified historical source progress delivery
- `8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` docs: synchronize verified HUD and identity history delivery
- `2cba9dd65195b73b2a5bab372c33d49b282343d6` docs: synchronize verified source eligibility history delivery
- `8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` docs: synchronize verified actor and native animation history delivery
- `afca304b79b3791f00b371f86bbd5acb49b85cc6` docs: synchronize verified cloth and rejected roof history delivery
- `12bab95239a9018d8c08f648a39f136cc0e572df` docs: synchronize verified roof R1 and later limited visual adoption history delivery
- `1ada53a48165a6935093a823ce338a6fa6c42761` docs: synchronize verified clinic source comparison history delivery
- `a2c38917330c62caea43b0640d3d73c0a461c47f` docs: synchronize verified clinic mask and production feasibility history delivery
- `d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` docs: synchronize verified clinic limited roof source adoption history delivery
- `20dd1947506833844de93ca08d8cd3d5b8057640` docs: synchronize verified clinic source mapping and manual history history delivery
- `5d250669a382aeccad27875bec41db0bfaa68cb4` docs: synchronize verified Sihai comparison and stair erratum history delivery
- `85ccc13a9a0701cace31a73bea3cc1b694ad71cf` docs: synchronize verified Sihai roofplane mask and clipped RGB boundary history delivery
- `13b9928ad4b035404444813af3c09a8329c11e26` docs: synchronize verified Sihai bounded roof source history delivery
- `45a8f562918463584565814c047684f8d360fbf8` docs: synchronize verified Sihai four-source declarative mapping history delivery
- `098df3f76266fa75c3260cde5a52fe13a73fb5e5` docs: synchronize verified Cloth four-source declarative mapping history delivery
- `00a757f61e370e6b589873b07f5b97dcd72889b5` docs: synchronize verified Post-station native-size comparison history delivery
- `d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` docs: synchronize verified Post-station roof scope and integer recipe history delivery
- `5faf58084275cd83889885e6addc48b57f769747` docs: synchronize verified Post-station bounded single-roof source history delivery
- `feab14832cf5faa751d63bb96719a02dcf2e35ce` docs: synchronize verified Post-station declarative three-source mapping history delivery
- `66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` docs: synchronize verified Six Doors original-source comparison history delivery
- `dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` docs: synchronize verified Six Doors roof-scope and integer-plan history delivery

## 原文片段与覆盖位置

### fragment-aac3708f480d813b5f2ec2d3407054bb429b8b692778e85003e6609e0a2ab583

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/BACKLOG.md` removed:3。

原文已完整保留于 `docs/BACKLOG.md` 第824行；UTF-8 SHA256 `aac3708f480d813b5f2ec2d3407054bb429b8b692778e85003e6609e0a2ab583`。

### fragment-378bbc8b4de7466ed99fe4ec7462d905b94e42360e70513e0a54fcb08cf71945

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/BACKLOG.md` added:3；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/BACKLOG.md` removed:3。

````text
## Current A113 — Art anchors and material criteria (2026-09-09)
````

### fragment-71143e2135d8dec6ff4ecf44ff5356e68f3656c14d890e61e51b64d83928f47a

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/BACKLOG.md` removed:5。

原文已完整保留于 `docs/BACKLOG.md` 第826行；UTF-8 SHA256 `71143e2135d8dec6ff4ecf44ff5356e68f3656c14d890e61e51b64d83928f47a`。

### fragment-d9c70d407a87a20ba8ea45457bdbf26b8a000cd15e367e44dd133700d935230f

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/BACKLOG.md` added:5。

````text
- [x] A113-A: 已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
- [x] A113-T: 候选参考仅完成馆藏文字核对；外部图像查看0，禁止伪称纹理已检视。
- [x] A113-D: 同步五份既有入口，保留历史与设计正文；发布状态以最终交接为准。
- [ ] A113-I: root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。
- [ ] A113-V: 驿站北入口、强横脊及室内消费者复核仍待后续处理。
- [ ] A113-R: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。
````

### fragment-146e28b25d27aba5e4d043f267ee31de8d67149873ea33e639a4dd8e64f1b10b

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/BACKLOG.md` removed:12。

原文已完整保留于 `docs/BACKLOG.md` 第833行；UTF-8 SHA256 `146e28b25d27aba5e4d043f267ee31de8d67149873ea33e639a4dd8e64f1b10b`。

### fragment-00c40da1428448fe879e6903042228f4e814bea269946aa8a90c78fb9d6df576

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/BACKLOG.md` added:12；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/BACKLOG.md` removed:13。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root负责参考补齐及后继范围；历史段不构成当前派发。
````

### fragment-732434d3c0a55d5e65acf024d704df992de8f040f637672ff568a5bc8511286e

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/EXEC_PLAN.md` removed:3。

原文已完整保留于 `docs/EXEC_PLAN.md` 第2679行；UTF-8 SHA256 `732434d3c0a55d5e65acf024d704df992de8f040f637672ff568a5bc8511286e`。

### fragment-7a5dfabaf5ddaabf4298cb85b8403de1567b93a1d6cd9541cb0b0748cb7ed4c9

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/EXEC_PLAN.md` added:3；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（QINGHE-ART-ANCHOR-PROGRESS-A113）
````

### fragment-9e3f25b27a3d723829c1ab35f8bcd7f6757759d2e1440d046ef57c3144bbf23e

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/EXEC_PLAN.md` removed:5。

原文已完整保留于 `docs/EXEC_PLAN.md` 第2681行；UTF-8 SHA256 `9e3f25b27a3d723829c1ab35f8bcd7f6757759d2e1440d046ef57c3144bbf23e`。

### fragment-99b7f25651a7a6de5385a6e17093337a17d14ca0b54b25efa8f3fff9000d0784

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/EXEC_PLAN.md` added:5。

````text
- Current: 已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是文档输入基线，最终提交以本批次交接为准。
- Scope / limits: A113仅同步新标准与来源文字核对；没有新PNG、外部图像视觉检视、源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。
- Following: 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-df313c8d2da958bd036bcee84a0a1a75724e9f78e0d846735cfed4c4832063a3

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/EXEC_PLAN.md` removed:11。

原文已完整保留于 `docs/EXEC_PLAN.md` 第2687行；UTF-8 SHA256 `df313c8d2da958bd036bcee84a0a1a75724e9f78e0d846735cfed4c4832063a3`。

### fragment-dca4869c251d7090f052bc2a774b2e7c1c10befd08549e9848b85cbe127820ff

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/EXEC_PLAN.md` added:11；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A113替换五份现有入口中过期的“下一步直接制作”，并在两份手册加入用户要求的参考/纹理标准；设计正文、已有历史及CONTRACT保持，旧当前状态在Git历史/A112封存中。A112角色已停止；文档与Git分别独立复核。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-c3edc73d8a7ab51d68e368d2ac6f9629fb1483ffd8be8e7b42dc7b148068c787

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第221行；UTF-8 SHA256 `c3edc73d8a7ab51d68e368d2ac6f9629fb1483ffd8be8e7b42dc7b148068c787`。

### fragment-f10b7ae1f86ea3ce3d960bd3ef42160ed1994c2272c56a866bcf9328b25eefaa

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5。

````text
A113加入艺术参考、时代一致性和精细纹理要求。A111仅保留为形体实验，直接制作顺序已被参考/材质复核取代。馆藏文字已核对，外部图像实际检视0；需补图像观察及地方建筑依据，再立后继范围。技术PASS、公版图像或允许写入域不构成成品美术、源采用或运行时验收。

<!-- A113_ART_CRITERIA_BEGIN -->
## 参考与材质验收门（2026-09-09）

- [ ] 按[美术标准与候选来源](FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)记录作品/实物、年代、地域、权利及真实图像查看范围；文字已读不等于图像已看。
- [ ] 逐项核对形制、构件、纹样与颜色适用性；没有已定朝代时不编设定，不把皇室黄釉龙纹直接用作地方公署依据。
- [ ] 原尺寸分别审查材质、纹理方向/尺度/接缝/局部磨损、配色明暗与入口层级；拒绝随机噪点、均匀长条或无依据平涂冒充精细材质。
- [ ] A111只作形体实验；新增纹理或改变配方前另立后继范围，并保留固定几何、alpha与原始证据。
- [ ] 图像查看与地方建筑依据补齐后，才能重新安排制作；技术、视觉、源采用、运行时与Human Acceptance分别记录。
<!-- A113_ART_CRITERIA_END -->
````

### fragment-343e60d0fa7c4f1170b2cbc1af91477a01dbeb9f06f587bddf3110a2bf0c3487

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第331行；UTF-8 SHA256 `343e60d0fa7c4f1170b2cbc1af91477a01dbeb9f06f587bddf3110a2bf0c3487`。

### fragment-332d2bea102ebbc16640fcfad63be5edf2a3ca75f66ff1855b1f38c801ebb84e

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 艺术参考与精细材质标准（A113）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-972ccd7b2416ac78eca53b4245592c34bc8ed37fe3e14c8b699b9edc6e619803

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第333行；UTF-8 SHA256 `972ccd7b2416ac78eca53b4245592c34bc8ed37fe3e14c8b699b9edc6e619803`。

### fragment-9d8b1c3b6e9a4f197f5254c63a58413a782a02452a2c992f3e606aba74ea77ef

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`b2ee650b378b4365aabe515204f8e514da50ebc7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
本轮打开故宫与Met馆藏文字页面，核对作品、年代、地域、材质及图像权利；馆藏照片查看超时，实际外部图像检视为0，因此只登记文字核对的候选参考，不宣称已从图像观察到纹理。具体来源与不可借用项见下方新增标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[封存交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-ad84ba03a155ace0fab311893683deda02778e5d82c53796a806f48a2d8af159

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:9。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第335行；UTF-8 SHA256 `ad84ba03a155ace0fab311893683deda02778e5d82c53796a806f48a2d8af159`。

### fragment-7b9eaedfcbce2b456af82bf9a150eb415af3140eae96d0e73dbbc6cbb624778c

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:9；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:9。

````text
既有A111作者2正例/30反例、独立技术1正例/33反例结论保持；这些检查证明范围与操作一致，不能证明时代正确、材质精细或视觉达标。本轮独立来源批评指出黄釉龙纹构件不能直接作为地方公署的配色/纹样依据。
````

### fragment-d4b8f12b3cf69c293252687a75a2628bd07cd43ae9c3012fa448254f3ae35436

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:11。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第337行；UTF-8 SHA256 `d4b8f12b3cf69c293252687a75a2628bd07cd43ae9c3012fa448254f3ae35436`。

### fragment-18f14fe5c6f77a1e4666596ec3a422fd1e1bb0b0f76ae4286d5e8e76bbc6caaf

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:11；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:11。

````text
既有A111的16,664允许写入像素、52,968固定RGBA像素与108操作仍是封存实验范围；允许域不等于实际改动数。北门透明区、全部alpha及机械几何保持，内部透视拟改与外部几何固定必须分别记录。
````

### fragment-c68001fda44ffa252cd2bb9a45ca16b402dd03b95e823149115ff1fb96b73bc3

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:13；`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` removed:13。

原文已完整保留于 `docs/EXEC_PLAN.md` 第2683行；UTF-8 SHA256 `c68001fda44ffa252cd2bb9a45ca16b402dd03b95e823149115ff1fb96b73bc3`。

### fragment-40b3dd09b4d262c838065e06a087983824a7ee67cc39b2eca0804587e30c8c22

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:13；`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` added:13；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:13；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` removed:13。

````text
A113仅同步新标准与来源文字核对；没有新PNG、外部图像视觉检视、源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
````

### fragment-0a002c67ea57a6cbc5cbb8c3173a99e318806037832b5519fe42605f3fa84946

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第341行；UTF-8 SHA256 `0a002c67ea57a6cbc5cbb8c3173a99e318806037832b5519fe42605f3fa84946`。

### fragment-04198b37a78412047f780198e5e0dafa1674c162b90ead417185e5fc46accbf1

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15。

````text
**Ready · owner root**：root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-37e01b5f63ed096af18c93be5e4a064a9d7ac6d08cf56ec5b8e9bf5e1b36fde4

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:19。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第343行；UTF-8 SHA256 `37e01b5f63ed096af18c93be5e4a064a9d7ac6d08cf56ec5b8e9bf5e1b36fde4`。

### fragment-98433e63afd352bc47dab8ecbb526d3a7b0509dd8f57cfbb4bffb0d29d51bf96

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:19；`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:21。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第215行；UTF-8 SHA256 `98433e63afd352bc47dab8ecbb526d3a7b0509dd8f57cfbb4bffb0d29d51bf96`。

### fragment-4babb7b02161e1f94889d08316febbaba431b6da0b12cdba6fd96eb8021c7941

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:21。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第345行；UTF-8 SHA256 `4babb7b02161e1f94889d08316febbaba431b6da0b12cdba6fd96eb8021c7941`。

### fragment-002f06e6739a01027611915177c99fb840c6baf8fd51b00b77fff6fd58db7538

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:21。

````text
持续设计取舍：先解决屋面读法，再以可追溯材质依据控制纹理方向、尺度、接缝、磨损和明暗。颜色不能直接照抄古画老化或摄影光照；不以噪点密度替代精细程度。

<!-- A113_ART_CRITERIA_BEGIN -->
## 艺术参考、时代一致性与精细材质（用户要求，2026-09-09）

每个制作对象选少量互相解释得通的参考，记录作品/实物名称、年代、地域、收藏机构、链接、图像权利、实际查看范围，以及具体借鉴的形制、材质、颜色或纹理；馆藏事实与本项目设计判断分开。游戏仅能提供可读性参考，不能替代历史依据。当前没有据这些参考确定清河朝代或地域。

以下为**文字已核对、图像尚未检视**的候选，不是已采用的视觉锚点；照片查看超时，不能凭搜索缩略图说明或作品名称声称看到了细节。

| 候选资料 | 馆藏事实与权利 | 后续观察问题及禁推边界 |
| --- | --- | --- |
| [故宫：张择端《清明上河图》](https://minghuaji.dpm.org.cn/paint/detail?id=592d80e225aac624977fee2e19452c1f&topicType=12) | 宋代，绢本淡设色；描绘北宋东京/今开封汴河沿岸。高清影像使用需联系故宫。 | 待查看屋面、檐口与街面层级；不可据此定清河为宋代、复制像素或把绢色老化当建筑本色。 |
| [Met 29.80.2：龙纹黄釉瓦当](https://www.metmuseum.org/art/collection/search/49228) | 明代1368–1644，中国，黄釉陶；图像标Public Domain。馆方注明明清黄色与五爪龙的皇室用途。 | 可研究瓦当与半圆筒瓦关系；不能把黄釉、五爪龙或皇室建筑等级直接赋予地方六扇门。尚缺普通地方屋瓦依据。 |
| [Met 1979.5a–d：王翚等《康熙南巡图》卷三](https://www.metmuseum.org/art/collection/search/49156) | 可定至1698年，清代，绢本水墨设色，济南至泰山题材；图像标Public Domain。馆方指出其中有想象段落及寓意性的青绿配色。 | 待看构图层级；不能把宫廷叙事、青绿山水色或想象建筑当作本地实物颜色与测绘记录。 |

上述跨时代资料按用途分列，尚未合成为同一时代设计。明代黄釉龙纹瓦体[Met 93.1.243](https://www.metmuseum.org/art/collection/search/51227)也仅补充构件元数据，不能填补地方公署形制缺口。来源完整、图像公版与本项目source/rights/catalog采用是不同结论。

制作与原尺寸审查须逐项回答：

- **形制与时代**：屋顶、檐口、连接件、门窗、家具、服饰和纹样是否有对应年代/地域依据？架空组合需说明为何兼容；不凭“古风”把冲突混入，不给未知项编年代。
- **材质与纹理**：先定材质再画纹理。瓦列顺坡、接缝尺度、木纹沿构件、石材分块及局部磨损必须有依据；纹理随透视与光照组织。原尺寸下应能区分瓦、木、石、金属，不靠随机噪点、整齐长条或无差别高光充数。
- **配色与层级**：把材质本色、环境光、画作颜料/老化和摄影光照分开；限定主色与强调色，控制明暗和值域，入口和结构先读清，细节不能处处抢眼。
- **精细但可读**：保留有节奏的接缝、边缘与少量局部变化，同时留安静面。检查原尺寸屋顶及默认组合，不能仅看放大像素、色数或修改数量就判合格。
- **采用门槛**：分别记录形制、时代一致性、材质、配色、纹理和可读性的结论与限制。A111无纹理宽平面方案可作形体对照，不能当成精细纹理成品；超出旧配方须另审后继范围，原封包不改写。
<!-- A113_ART_CRITERIA_END -->
````

### fragment-fa2fbefced18f9757ad21339c646873e54b20137607804d83211815db99b4e8d

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` removed:3。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第756行；UTF-8 SHA256 `fa2fbefced18f9757ad21339c646873e54b20137607804d83211815db99b4e8d`。

### fragment-5a3eda40e57d572d8c361abab36e9b6ffaab427c0cb71cbfe629c8a7b57afc78

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` added:3；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A113同步用户艺术参考/时代一致性/精细纹理要求；没有运行时改动。
````

### fragment-6f1de15909a945dc685b1ead201bc78b172d4ba545be0c99abff002f78f60a26

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` removed:7。

原文已完整保留于 `docs/BACKLOG.md` 第826行；UTF-8 SHA256 `6f1de15909a945dc685b1ead201bc78b172d4ba545be0c99abff002f78f60a26`。

### fragment-cafb589faafe8449abfba643d97b1765f81ae8e66160291d563cff8e2ab92c1b

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` added:7；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-14fa8ed353ca07659f2d7b63b99d3d30718a00ebf86a2a972d26afb64c102d77

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` removed:9。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第760行；UTF-8 SHA256 `14fa8ed353ca07659f2d7b63b99d3d30718a00ebf86a2a972d26afb64c102d77`。

### fragment-c396668e272ed192167eb0c52634439a33cac78647319a4e8fbc4571d325d276

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` added:9；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
本轮打开故宫与Met馆藏文字页面，核对作品、年代、地域、材质及图像权利；馆藏照片查看超时，实际外部图像检视为0，因此只登记文字核对的候选参考，不宣称已从图像观察到纹理。具体来源与不可借用项见下方新增标准。
````

### fragment-7af8e42ca2f3fa8cb12dc862f14c993b0111fb32d5f48bee51d9444c43f1fa47

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` removed:11。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第762行；UTF-8 SHA256 `7af8e42ca2f3fa8cb12dc862f14c993b0111fb32d5f48bee51d9444c43f1fa47`。

### fragment-06a3d85ce51273d3f68489ebf4bebec5a611c8a7eaa0b64d99f0bbfd4c5b5a3f

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` added:11；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` removed:11。

````text
既有A111作者2正例/30反例、独立技术1正例/33反例结论保持；这些检查证明范围与操作一致，不能证明时代正确、材质精细或视觉达标。本轮独立来源批评指出黄釉龙纹构件不能直接作为地方公署的配色/纹样依据。 既有A111的16,664允许写入像素、52,968固定RGBA像素与108操作仍是封存实验范围；允许域不等于实际改动数。北门透明区、全部alpha及机械几何保持，内部透视拟改与外部几何固定必须分别记录。
````

### fragment-38acb6157f2665d920d9b364c6bcbd1165e32760b827597207d093ea9951d682

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` removed:19。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第766行；UTF-8 SHA256 `38acb6157f2665d920d9b364c6bcbd1165e32760b827597207d093ea9951d682`。

### fragment-56e114e2e8ed88224eaa906f1586c3e87e4739035f132e1fdb616f2762ba9746

来源：`a1ced83d083446c34604c702553d4a95ed8d5b57` `godot/labs/skeleton_lab/STATUS.md` added:19；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` removed:19。

````text
root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及后继范围，A112角色已停止。
````

### fragment-4a79a88505a99b049653660370d6316ad6940ba412fb2a2f6a53f96af6d5c12f

来源：`b2ee650b378b4365aabe515204f8e514da50ebc7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
本轮打开故宫与Met馆藏文字页面，核对作品、年代、地域、材质及图像权利；馆藏照片查看超时，实际外部图像检视为0，因此只登记文字核对的候选参考，不宣称已从图像观察到纹理。具体来源与不可借用项见下方新增标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-f39b2a3bfb741d82d2bd8ac66a494c1de68d20df84dbf5fd53b6ef63d9584173

来源：`b2ee650b378b4365aabe515204f8e514da50ebc7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:35。

````text

A115补充地方住宅候选：[PEM蔭餘堂策展记录](https://www.pem.org/blog/a-curator-travels-to-china-and-plans-for-the-future-of-yin-yu-tang)说明这座徽州住宅约1800年建成；[2025–2026保护工程说明](https://www.pem.org/yin-yu-tang-a-chinese-home/2025-yin-yu-tang-preservation-work)记录软烧黏土屋瓦，并区分旧中国瓦、后补材料与英国新制复制瓦。图注定位了屋瓦组合照片，但实际图片仍未看见，不能据图注宣称观察到搭接、纹理或颜色。照片署名PEM及建筑事务所等，未核实开放许可，不复制为游戏资产。这是有地域和年代的住宅材质线索，不能直接证明六扇门公署形制；现代保护用金属泛水和矿物涂料也不能混作原始时代材料。下一步优先检视该页屋瓦组合照片、辨明原件与修复件，再决定可借鉴范围；现有生产暂停与时代未定结论保持。
````

### fragment-4c5889e3722fecd084643b3b8ada98873cecb61e3a29ebd4669e0eefbb941c35

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: 候选参考仅完成馆藏文字核对；外部图像查看0，禁止伪称纹理已检视。
````

### fragment-7b0d47f5917ad0c04fd5b892996af23e321b5e85897b335cbc9a8072755bcec2

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/BACKLOG.md` added:6；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: A113馆藏与A115地方住宅候选仅完成文字核对；外部图像查看仍为0，禁止伪称纹理已检视。
````

### fragment-4aee700daeb06ae79165bc1302381eea99a4861ccd36b771aec3876ec9be0319

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/BACKLOG.md` removed:8。

````text
- [ ] A113-I: root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。
````

### fragment-2741dc0f2f058e87a8258d430cb595d753f554a7b27a06c3552c63c4e5a29a6d

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/BACKLOG.md` added:8；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/BACKLOG.md` removed:8。

````text
- [ ] A113-I: root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。 图像通道须在支持的策略范围内恢复，且各参考年代/地域适用性须明确后才继续；不将浏览器启动成功当作图像可见，也不因等待答复推定清河朝代。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。
````

### fragment-5e45c598781392cfa2ac5a65997eeb3352434fba6d0f60912985fb18c7618bf6

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是文档输入基线，最终提交以本批次交接为准。
- Scope / limits: A113仅同步新标准与来源文字核对；没有新PNG、外部图像视觉检视、源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。
````

### fragment-53c8f2557a5e70643b90b16045d2d6c1b5a7202e238f6a0576cd866a2a7b7356

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/EXEC_PLAN.md` added:6；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A126校正的输入为 `b2ee650b378b4365aabe515204f8e514da50ebc7` / tree `cb5fa5733f183525063c269bb537a75681b97224`，继续复用现有隔离分支与Draft PR #87。
- Scope / limits: A113标准与A115地方住宅文字候选保持；A126仅校正当前指引。A125原生浏览器因URL识别策略停止，未取得参考图像；没有新PNG、图像视觉验收、源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。 图像通道须在支持的策略范围内恢复，且各参考年代/地域适用性须明确后才继续；不将浏览器启动成功当作图像可见，也不因等待答复推定清河朝代。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。
````

### fragment-362e0ce9bb476ec98407021c1f6570b1c14b1d7b5fd60c772a7d67827aa5cbd7

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A113加入艺术参考、时代一致性和精细纹理要求。A111仅保留为形体实验，直接制作顺序已被参考/材质复核取代。馆藏文字已核对，外部图像实际检视0；需补图像观察及地方建筑依据，再立后继范围。技术PASS、公版图像或允许写入域不构成成品美术、源采用或运行时验收。
````

### fragment-248ce0eefd3e1f00548f1bf68d09146ed9a6c13542ef38d4f7b3b20d7c48c15a

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A113加入艺术参考、时代一致性和精细纹理要求。A111仅保留为形体实验，直接制作顺序已被参考/材质复核取代。A115已补地方住宅材质文字候选，外部图像实际检视仍为0；A125浏览器策略阻塞与唤醒条件见当前进度入口。需取得原作/实物图像并核对适用性，再立后继范围。技术PASS、公版图像或允许写入域不构成成品美术、源采用或运行时验收。
````

### fragment-d0705d423549072484781c51c6e38192cbb3b30494f0da61ae00c385d15591f5

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
A113完成故宫与Met馆藏文字核对；A115补充PEM蔭餘堂地方住宅材质候选，仍仅为文字依据。外部参考图像实际检视仍为0：A124内置浏览器超时；A125原生Chrome成功启动，但Computer Use因无法可靠识别当前URL而停止，未取得图像。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-008f28250aa27e7f7c0ebd3669673362fdc43f9e9b01dce26e54c577ddb943d0

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:9。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第9行；UTF-8 SHA256 `008f28250aa27e7f7c0ebd3669673362fdc43f9e9b01dce26e54c577ddb943d0`。

### fragment-fcd46005cbfd4f0af141f1ad690ae1355583e4a95e494ce51aff4092f65e432e

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15。

````text
**Ready · owner root**：root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。 图像通道须在支持的策略范围内恢复，且各参考年代/地域适用性须明确后才继续；不将浏览器启动成功当作图像可见，也不因等待答复推定清河朝代。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-ebf9e67868153ea18c7f6a49d2c93972830d55bd2960f3646a41a24d81a2fd4c

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` added:3；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A126校正当前参考进度与指引；A113标准及A115文字候选保持，没有运行时改动。
````

### fragment-f2a39e6735b92bc47bc223d82aa7c222817aba0110391ebd77cfbbb7cd878cdb

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` added:9；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
A113完成故宫与Met馆藏文字核对；A115补充PEM蔭餘堂地方住宅材质候选，仍仅为文字依据。外部参考图像实际检视仍为0：A124内置浏览器超时；A125原生Chrome成功启动，但Computer Use因无法可靠识别当前URL而停止，未取得图像。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-1351f2a0d700a5146ce2a80d74c65bd2590fef360ef779af61006d269894fe81

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` added:11；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` removed:11。

````text
既有A111作者2正例/30反例、独立技术1正例/33反例结论保持；这些检查证明范围与操作一致，不能证明时代正确、材质精细或视觉达标。A113独立来源批评指出黄釉龙纹构件不能直接作为地方公署的配色/纹样依据。 既有A111的16,664允许写入像素、52,968固定RGBA像素与108操作仍是封存实验范围；允许域不等于实际改动数。北门透明区、全部alpha及机械几何保持，内部透视拟改与外部几何固定必须分别记录。
````

### fragment-d8d93f9a2093b2e67c2119f17efb7651fddd461ec5044890b31aa10f2a547add

来源：`d0db4b679f3f35d8aafd8628ed817bb68be0158b` `godot/labs/skeleton_lab/STATUS.md` added:19；`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `godot/labs/skeleton_lab/STATUS.md` removed:19。

````text
root先用可用图像查看通道完成原作/实物检视，并补普通地方建筑的屋瓦和构造依据，明确每项参考的年代、地域、适用范围与不可借用项；当前馆藏文字不足以完成视觉参考验收。 图像通道须在支持的策略范围内恢复，且各参考年代/地域适用性须明确后才继续；不将浏览器启动成功当作图像可见，也不因等待答复推定清河朝代。该步骤完成后再界定兼顾屋面辨识与材质细节的后继范围，并独立复核。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及后继范围，A112角色已停止。
````

### fragment-6dca22abe8e9787b14d7c391913601eba1cb0cb27d0cb1674a5b57a380d50324

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/BACKLOG.md` added:6；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: A129通过用户附件实际检视1张PEM屋瓦参考并记录材料观察；故宫/Met候选仍仅文字核对，禁止连带提升源采用或成品验收。
````

### fragment-dc06755ffd2c79ec42d69dd3a30185dccb1ad235d92e172c8824802d0b887a44

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/BACKLOG.md` added:8；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/BACKLOG.md` removed:8。

````text
- [ ] A113-I: root推进 `qinghe.six_doors` 屋面后继范围规划：将已观察的曲瓦搭接、短接缝与局部磨损转为原创操作及原尺寸审查标准，先核对A111保护域，不制作新图。可先开展带年代、地域标签的参考检视与规划，不再把清河朝代未定当成全部研究的阻塞；拟采用范围与历史适用性明确、后继范围独立复核通过后，才继续制作。
````

### fragment-90f35bb05f67248d1187e6798c958096b9bb4cbbb79c7cb2b3e893a2993ece63

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/EXEC_PLAN.md` added:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A129输入为 `d0db4b679f3f35d8aafd8628ed817bb68be0158b` / tree `669029c0c965120fb43f5a9e0ee29e9e6bb4a700`，继续复用现有隔离分支与Draft PR #87。
- Scope / limits: A129通过用户附件实际检视1张PEM屋瓦参考图并重读A111；照片观察仅支持后继材质规划，没有新PNG、成品视觉验收、源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root推进 `qinghe.six_doors` 屋面后继范围规划：将已观察的曲瓦搭接、短接缝与局部磨损转为原创操作及原尺寸审查标准，先核对A111保护域，不制作新图。可先开展带年代、地域标签的参考检视与规划，不再把清河朝代未定当成全部研究的阻塞；拟采用范围与历史适用性明确、后继范围独立复核通过后，才继续制作。
````

### fragment-bdb929336203fc431b98775ae2a7ca7290a9e93bf00896d95258349b53dda954

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111仍是未渲染、无瓦纹的形体实验；下一步是原创曲瓦/搭接操作的后继范围规划。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-01ac03f2bcd932a0a5766b78a079c92aff6e8282073037bbfaa994d537e850a2

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:10；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:10。

````text
- [x] A129首张PEM附件实际检视；曲瓦搭接、接缝阴影、局部磨损及照片光照限制已记录，其他参考与生产验收不连带通过。
````

### fragment-befc3b99072857464ffe8077f34ffbc7f4177bf8aca6aaba7fa9cb61d1a4c497

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 首张材料参考已检视，后继范围待审（A129）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-2e3a8dbe6fa8969f4932f93991ada78a81111cefaad375905d056c4dc034422f

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
A129通过用户提供的1600×497附件实际检视了1张PEM蔭餘堂屋瓦组合照片；对应来源的视觉观察已可推进。A113故宫/Met候选仍仅有文字核对；A115当时未见图是历史状态。浏览器读取接口仍有超时/URL识别限制，附件通道可用，不再等待该接口才能研究这张照片。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-83135a95fcc3fbc961e691c30d6cec57be4a1c6545252679f2970387fc929571

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15。

````text
**Ready · owner root**：root推进 `qinghe.six_doors` 屋面后继范围规划：将已观察的曲瓦搭接、短接缝与局部磨损转为原创操作及原尺寸审查标准，先核对A111保护域，不制作新图。可先开展带年代、地域标签的参考检视与规划，不再把清河朝代未定当成全部研究的阻塞；拟采用范围与历史适用性明确、后继范围独立复核通过后，才继续制作。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-bb5d0a0634308c6428d301249e745f6ad35e66824a4822666cd153a349dad49f

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:28。

````text
以下为**文字已核对、图像尚未检视**的候选，不是已采用的视觉锚点；照片查看超时，不能凭搜索缩略图说明或作品名称声称看到了细节。
````

### fragment-8ce2f4a3b4ea035fa88daa3e80acc802012ccbacb09641f2361ca7faa96e50bf

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:28；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:55。

````text
下列故宫/Met三项仍为**文字已核对、图像尚未检视**的候选；其后PEM附件另记实际观察。不能将一张参考已看升级为全部来源、源采用或成品视觉通过。
````

### fragment-a7106213ce291609634421c22b641e5c5ef7cf45bd348fd6e3506497a334ff74

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:36。

````text
A115补充地方住宅候选：[PEM蔭餘堂策展记录](https://www.pem.org/blog/a-curator-travels-to-china-and-plans-for-the-future-of-yin-yu-tang)说明这座徽州住宅约1800年建成；[2025–2026保护工程说明](https://www.pem.org/yin-yu-tang-a-chinese-home/2025-yin-yu-tang-preservation-work)记录软烧黏土屋瓦，并区分旧中国瓦、后补材料与英国新制复制瓦。图注定位了屋瓦组合照片，但实际图片仍未看见，不能据图注宣称观察到搭接、纹理或颜色。照片署名PEM及建筑事务所等，未核实开放许可，不复制为游戏资产。这是有地域和年代的住宅材质线索，不能直接证明六扇门公署形制；现代保护用金属泛水和矿物涂料也不能混作原始时代材料。下一步优先检视该页屋瓦组合照片、辨明原件与修复件，再决定可借鉴范围；现有生产暂停与时代未定结论保持。
````

### fragment-8ff814e3df1de39134b888c1ad886775705faba48a33b3354278ff599b83c53c

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:36。

````text
A115补充、A129实际检视：[PEM蔭餘堂策展记录](https://www.pem.org/blog/a-curator-travels-to-china-and-plans-for-the-future-of-yin-yu-tang)将住宅定位于徽州、约1800年建成；[保护工程说明](https://www.pem.org/yin-yu-tang-a-chinese-home/2025-yin-yu-tang-preservation-work)讨论旧瓦、补配瓦和新复制瓦，图注署名John G. Waite Associates, Architects。A129检视的是用户提供的现代保护照片附件，不是约1800年的照片，无法逐片判定原件/修复件。未核实开放许可，仅用于参考观察，不复制像素或纹样为游戏资产。附件原字节及适用边界见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a129-roof-reference-20260909/REFERENCE.json)，SHA256 `b8bf83debf8142bec291a4106282eaf45b79bc0abf4a18acd985007694f0e3b2`。

实际可见与原创转化（消费者仅 `qinghe.six_doors` 屋面后继规划）：

- 曲瓦逐片搭接，顺坡瓦列被短的搭接边分节；用有尺度的瓦列/接缝组织屋面，避免贯穿整坡的均匀长条。
- 窄接缝阴影与较宽曲面明暗分工清楚；明暗随曲率、坡向和遮挡组织，不用随机噪点补细节。右侧局部有浅色斑和破损边，不能把原因或每片瓦的年代据此判定。
- 左右照片曝光差异明显，不直接抽色为材质本色；纹理保持低于人物/入口的对比。檐口浮雕、墙面处理及公署等级不在本次借用范围。

A111对照：已重读封存PLAN.md并查看原A46屋顶。A111的108操作明确省略瓦纹，拟议结果尚未渲染，因此只保留形体实验，不能通过精细材质验收。后继规划须另列曲瓦/搭接操作，保留16,664允许域与52,968固定RGBA作为旧范围约束；若触及中央结构、北入口、立面或其他保护区，必须另审范围，不能直接扩大旧掩码。
````

### fragment-a762702c319c6cad6c3adc5162a9f0bfa2bc61856f1b064fe703f2ab63e3720b

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `godot/labs/skeleton_lab/STATUS.md` added:3；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A129完成首张用户附件材料检视并解除研究过度门槛；没有运行时改动。
````

### fragment-4627ca5554fc923970e0247eeed3f7a41bd03a7ea47ab57d5b0c5e82b5032052

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `godot/labs/skeleton_lab/STATUS.md` added:9；`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
A129通过用户提供的1600×497附件实际检视了1张PEM蔭餘堂屋瓦组合照片；对应来源的视觉观察已可推进。A113故宫/Met候选仍仅有文字核对；A115当时未见图是历史状态。浏览器读取接口仍有超时/URL识别限制，附件通道可用，不再等待该接口才能研究这张照片。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-91ac836df7087fd1c47d30d41b738c5409317c90a0d30605e6adf30237689145

来源：`fe368cec0ad95d63aefcb775d4f434a61fd1366c` `godot/labs/skeleton_lab/STATUS.md` added:19；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` removed:19。

````text
root推进 `qinghe.six_doors` 屋面后继范围规划：将已观察的曲瓦搭接、短接缝与局部磨损转为原创操作及原尺寸审查标准，先核对A111保护域，不制作新图。可先开展带年代、地域标签的参考检视与规划，不再把清河朝代未定当成全部研究的阻塞；拟采用范围与历史适用性明确、后继范围独立复核通过后，才继续制作。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及后继范围，A112角色已停止。
````

### fragment-fccb4d9b7c4f9126262e381b06003a8290f348ef7a957f117826fd729fd37d82

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/BACKLOG.md` added:8；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/BACKLOG.md` removed:8。

````text
- [x] A130-P: A130已封存[局部材质后继范围](D:/Documents/Dev/Jianghu-outputs/qinghe-a130-six-roof-successor-plan-20260909/PLAN.md)：在A111允许域内定义8×8瓦片单元、短弧形搭接、曲面明暗与三片瓦的局部变色。16,664允许像素、52,968固定RGBA及全图alpha保持；中央与下部受保护的立面式结构未解决。状态为NOT_PRODUCTION_READY，没有新PNG、源采用、运行时或Human验收。
- [ ] A113-I: root下一步为 `qinghe.six_doors` 局部材质研究冻结精确调色板、默认组合输入及有序写入配方，并消费独立范围复核结论。A130仅规划[80,80,112,48]内5,376像素的14列×6排试片，尚未渲染；侧坡坐标及整屋透视未解，不能将试片外推为完整屋顶。研究可带年代/地域标签先行；拟制作的历史依据与适用性仍须明确，不据照片编造清河朝代。
````

### fragment-b68723c847dc93698067c46e41c3025f2ebf5f8a108a063b11f1166e04c403c5

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/EXEC_PLAN.md` added:7。

````text
- A130规划结果: A130已封存[局部材质后继范围](D:/Documents/Dev/Jianghu-outputs/qinghe-a130-six-roof-successor-plan-20260909/PLAN.md)：在A111允许域内定义8×8瓦片单元、短弧形搭接、曲面明暗与三片瓦的局部变色。16,664允许像素、52,968固定RGBA及全图alpha保持；中央与下部受保护的立面式结构未解决。状态为NOT_PRODUCTION_READY，没有新PNG、源采用、运行时或Human验收。
````

### fragment-896e497667742ef325e5b3abff1775486da8a413573c5d3584c7775bf4164c2e

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/EXEC_PLAN.md` removed:8。

````text
- Ready · owner root: root推进 `qinghe.six_doors` 屋面后继范围规划：将已观察的曲瓦搭接、短接缝与局部磨损转为原创操作及原尺寸审查标准，先核对A111保护域，不制作新图。可先开展带年代、地域标签的参考检视与规划，不再把清河朝代未定当成全部研究的阻塞；拟采用范围与历史适用性明确、后继范围独立复核通过后，才继续制作。
````

### fragment-47a8acba310fc8e534bf64e79a6042287bff9a8d70e69ab1bfe5ecba6d8bd2e9

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/EXEC_PLAN.md` added:9；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步为 `qinghe.six_doors` 局部材质研究冻结精确调色板、默认组合输入及有序写入配方，并消费独立范围复核结论。A130仅规划[80,80,112,48]内5,376像素的14列×6排试片，尚未渲染；侧坡坐标及整屋透视未解，不能将试片外推为完整屋顶。研究可带年代/地域标签先行；拟制作的历史依据与适用性仍须明确，不据照片编造清河朝代。
````

### fragment-229b897c378c010533183ad6400312babea185506c7c7e4a77670c61fe0fb1ec

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111仍是未渲染、无瓦纹的形体实验；A130已封存局部试片范围，下一步冻结精确调色板、组合输入及有序配方；整屋透视仍未解。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-5bba845ea7a244f0188be22adeff98558dba1709c3e466eb82e742cedef5d5ea

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:14。

````text
- [ ] A111只作形体实验；新增纹理或改变配方前另立后继范围，并保留固定几何、alpha与原始证据。
````

### fragment-6a17abbc3890fd8b219ef9fce5dfdce7ef1629cdd5ddd56a85b895d604ed74ac

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:14。

````text
- [x] A130已另立局部材质研究范围，A111形体实验与保护域不变；范围封存不等于渲染或制作准入。
- [ ] 冻结试片调色板、默认组合及写入配方，并分别复核材料、历史适用性和未解形体；通过前不制作。
````

### fragment-3926e0e950a506bfb328abb5171687d49ed358f9c9b5aa7fd11ef94eaeef7a86

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 局部材质后继范围已封存（A130）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-e4a5a83df595c5eddcb0310ed6bb6b482f7deab53d0ff32ab5884d75f0e68776

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:13；`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` added:13。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第13行；UTF-8 SHA256 `e4a5a83df595c5eddcb0310ed6bb6b482f7deab53d0ff32ab5884d75f0e68776`。

### fragment-fc3234dce2a65d71b964b5e773b7a25cdf88e8c65249a1f8c3c3eac9eed72cd7

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15。

````text
A130已封存[局部材质后继范围](D:/Documents/Dev/Jianghu-outputs/qinghe-a130-six-roof-successor-plan-20260909/PLAN.md)：在A111允许域内定义8×8瓦片单元、短弧形搭接、曲面明暗与三片瓦的局部变色。16,664允许像素、52,968固定RGBA及全图alpha保持；中央与下部受保护的立面式结构未解决。状态为NOT_PRODUCTION_READY，没有新PNG、源采用、运行时或Human验收。

**Ready · owner root**：root下一步为 `qinghe.six_doors` 局部材质研究冻结精确调色板、默认组合输入及有序写入配方，并消费独立范围复核结论。A130仅规划[80,80,112,48]内5,376像素的14列×6排试片，尚未渲染；侧坡坐标及整屋透视未解，不能将试片外推为完整屋顶。研究可带年代/地域标签先行；拟制作的历史依据与适用性仍须明确，不据照片编造清河朝代。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-95ecc19d7758ff577306bf554f27adca4bda67bc69c3196667eb261bf38422cd

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` added:3；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A130封存局部材质后继范围；没有新图或运行时改动。
````

### fragment-2ebffabe88bdd69b52665cb8bc400e50f830d91c42d8cd1df0dff86a88f6763f

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` added:17。

````text
A130已封存[局部材质后继范围](D:/Documents/Dev/Jianghu-outputs/qinghe-a130-six-roof-successor-plan-20260909/PLAN.md)：在A111允许域内定义8×8瓦片单元、短弧形搭接、曲面明暗与三片瓦的局部变色。16,664允许像素、52,968固定RGBA及全图alpha保持；中央与下部受保护的立面式结构未解决。状态为NOT_PRODUCTION_READY，没有新PNG、源采用、运行时或Human验收。

````

### fragment-40b21e7495e5702f752a3b14f412543d06f624cf07fe023fe44813a639bb1094

来源：`0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` `godot/labs/skeleton_lab/STATUS.md` added:21；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步为 `qinghe.six_doors` 局部材质研究冻结精确调色板、默认组合输入及有序写入配方，并消费独立范围复核结论。A130仅规划[80,80,112,48]内5,376像素的14列×6排试片，尚未渲染；侧坡坐标及整屋透视未解，不能将试片外推为完整屋顶。研究可带年代/地域标签先行；拟制作的历史依据与适用性仍须明确，不据照片编造清河朝代。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及后继范围，A112角色已停止。
````

### fragment-ff0543eb2787969cf91781d44b63f4833f98b51d4824170f85a783dd46b1af91

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/BACKLOG.md` added:8；`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/BACKLOG.md` removed:8。

````text
- [x] A131-P: A131已封存[精确材质研究配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a131-six-roof-recipe-20260909/PLAN.md)：783项有序矩形操作、A45原始调色板、原始默认组合与当前角色输入已固定；M3六像素明确由roof_mid改为roof_dark。人物位置是新增静态比较夹具，不是默认玩法或运行时证据。校验仅处理坐标与颜色角色，未生成候选RGBA或PNG；A111允许域、固定RGBA和alpha边界不变，仍无成品制作准入、源采用、运行时或Human验收。
- [ ] A113-I: root消费A131独立精确配方复核后，另授一次仅用于黏土瓦材质研究的试片与静态对照生成租约，再做独立原尺寸形体、材质和层级审查；不再重复已完成的调色板、组合与操作顺序规划。研究区仍为[80,80,112,48]内5,376像素，未渲染；侧坡和受保护的立面式结构未解。带年代/地域标签的材料观察不确定清河设定，整屋制作的历史依据与适用性、源采用须另行通过。
````

### fragment-a2ee72c8273ab4727ba07d37dddba8459767b281128af90a1bd2082f7f6aa4e2

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A129输入为 `d0db4b679f3f35d8aafd8628ed817bb68be0158b` / tree `669029c0c965120fb43f5a9e0ee29e9e6bb4a700`，继续复用现有隔离分支与Draft PR #87。
- A130规划结果: A130已封存[局部材质后继范围](D:/Documents/Dev/Jianghu-outputs/qinghe-a130-six-roof-successor-plan-20260909/PLAN.md)：在A111允许域内定义8×8瓦片单元、短弧形搭接、曲面明暗与三片瓦的局部变色。16,664允许像素、52,968固定RGBA及全图alpha保持；中央与下部受保护的立面式结构未解决。状态为NOT_PRODUCTION_READY，没有新PNG、源采用、运行时或Human验收。
````

### fragment-f76c2656050ed6698fe2557c03f871402a5ac53f58e35d9f005c83de5a8057c7

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/EXEC_PLAN.md` added:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A131输入为 `0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` / tree `d4da2f5a8f28ef702697348a2bdd12fe57e323cb`，继续复用现有隔离分支与Draft PR #87。
- A131配方结果: A131已封存[精确材质研究配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a131-six-roof-recipe-20260909/PLAN.md)：783项有序矩形操作、A45原始调色板、原始默认组合与当前角色输入已固定；M3六像素明确由roof_mid改为roof_dark。人物位置是新增静态比较夹具，不是默认玩法或运行时证据。校验仅处理坐标与颜色角色，未生成候选RGBA或PNG；A111允许域、固定RGBA和alpha边界不变，仍无成品制作准入、源采用、运行时或Human验收。
````

### fragment-162c93c13a297984853b6510c3d49c12eb554b904f1b3a7f4b47ddde7f3c981e

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/EXEC_PLAN.md` added:9。

````text
- Ready · owner root: root消费A131独立精确配方复核后，另授一次仅用于黏土瓦材质研究的试片与静态对照生成租约，再做独立原尺寸形体、材质和层级审查；不再重复已完成的调色板、组合与操作顺序规划。研究区仍为[80,80,112,48]内5,376像素，未渲染；侧坡和受保护的立面式结构未解。带年代/地域标签的材料观察不确定清河设定，整屋制作的历史依据与适用性、源采用须另行通过。
````

### fragment-005a6bab43d7f28b3762c84255a88b736cb2c7e94bf041fe3913014c55bc834a

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111仍是未渲染、无瓦纹的形体实验；A131已固定局部试片颜色、组合输入及有序配方，下一步为另行授权的材料研究试片和原尺寸审查；整屋透视仍未解。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-31c577e6de5465ba12202de7fc5e0e9e1dda942994b16f3c709579c3e8bf2e53

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:15。

````text
- [ ] 冻结试片调色板、默认组合及写入配方，并分别复核材料、历史适用性和未解形体；通过前不制作。
````

### fragment-4f64924edb1c85dd4d25d2e051305a750e503c50a64b47d9b550d2622236ca60

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:15。

````text
- [x] A131已冻结调色板、组合输入及783项有序操作；M3六像素的先前颜色角色与替换色明确，只有符号干运行校验。
- [ ] 消费独立配方复核后另授材料研究试片租约，并分别审查原尺寸形体、材质和人物层级；不能将静态比较位置当成默认玩法或将技术通过当成图像验收。
````

### fragment-918a54ba8d766246e53271e5fc3d447b57d470a3f1e52e4720a88a726f3b9da5

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 精确材质研究配方已封存（A131）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-9e22f1e34eb65d7a0c4b4cf7f27be62942d4e7e156d7fd323acb6a5bde90c590

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A130已封存[局部材质后继范围](D:/Documents/Dev/Jianghu-outputs/qinghe-a130-six-roof-successor-plan-20260909/PLAN.md)：在A111允许域内定义8×8瓦片单元、短弧形搭接、曲面明暗与三片瓦的局部变色。16,664允许像素、52,968固定RGBA及全图alpha保持；中央与下部受保护的立面式结构未解决。状态为NOT_PRODUCTION_READY，没有新PNG、源采用、运行时或Human验收。
````

### fragment-3898afc06630b627a0f16b57501f565d0406baa1683bc5a1b98e09a4caa7c6cd

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `godot/labs/skeleton_lab/STATUS.md` added:17；`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`4129bde5cb0b59399bcf0210a05da7372629823e` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A131已封存[精确材质研究配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a131-six-roof-recipe-20260909/PLAN.md)：783项有序矩形操作、A45原始调色板、原始默认组合与当前角色输入已固定；M3六像素明确由roof_mid改为roof_dark。人物位置是新增静态比较夹具，不是默认玩法或运行时证据。校验仅处理坐标与颜色角色，未生成候选RGBA或PNG；A111允许域、固定RGBA和alpha边界不变，仍无成品制作准入、源采用、运行时或Human验收。
````

### fragment-33bb9a94b7eee49f1ed87ee701dbb048240a0f00b7498af9024d2e32e027d4e7

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步为 `qinghe.six_doors` 局部材质研究冻结精确调色板、默认组合输入及有序写入配方，并消费独立范围复核结论。A130仅规划[80,80,112,48]内5,376像素的14列×6排试片，尚未渲染；侧坡坐标及整屋透视未解，不能将试片外推为完整屋顶。研究可带年代/地域标签先行；拟制作的历史依据与适用性仍须明确，不据照片编造清河朝代。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-67120f37c133d6a179ee039315de093e9845c8930e910cf5d177bf5aaca5a88d

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root消费A131独立精确配方复核后，另授一次仅用于黏土瓦材质研究的试片与静态对照生成租约，再做独立原尺寸形体、材质和层级审查；不再重复已完成的调色板、组合与操作顺序规划。研究区仍为[80,80,112,48]内5,376像素，未渲染；侧坡和受保护的立面式结构未解。带年代/地域标签的材料观察不确定清河设定，整屋制作的历史依据与适用性、源采用须另行通过。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-8e5c10f1973950a9ce396fcd2a46b11410d52ab53ffc8e49cb824ff37fdf2e3e

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `godot/labs/skeleton_lab/STATUS.md` added:3；`4129bde5cb0b59399bcf0210a05da7372629823e` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A131封存精确材质研究配方；只有符号干运行，没有新图或运行时改动。
````

### fragment-21a27c6b3f905b17d13e2b4b9f3fc5f92cfd851635140fb436b9b8ac9232fc8f

来源：`4d5a143fb16ad8499504f0cf82a1a6087c5e8926` `godot/labs/skeleton_lab/STATUS.md` added:21；`4129bde5cb0b59399bcf0210a05da7372629823e` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root消费A131独立精确配方复核后，另授一次仅用于黏土瓦材质研究的试片与静态对照生成租约，再做独立原尺寸形体、材质和层级审查；不再重复已完成的调色板、组合与操作顺序规划。研究区仍为[80,80,112,48]内5,376像素，未渲染；侧坡和受保护的立面式结构未解。带年代/地域标签的材料观察不确定清河设定，整屋制作的历史依据与适用性、源采用须另行通过。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及后继范围，A112角色已停止。
````

### fragment-faa3fe27ec04d5b79591e1137ff21a39d125eabf7fb10f1f176b47b4b168b74c

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/BACKLOG.md` added:8；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/BACKLOG.md` removed:8。

````text
- [x] A133-S: A133已按A131的783项有序操作渲染[局部材质研究试片及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a133-material-study-20260909/README.md)：实际改变11,909个像素，52,968固定RGBA及全部alpha保持；16,664允许域不是实际改动数。独立原尺寸审查拒绝成品材质与整屋采用：14×6规则瓦片区域仍像嵌入的板块，未与周围坡面连续，受保护的顶部开口、两侧竖向构件和下部立面仍妨碍俯视屋顶辨识。短接缝、侧面明暗和受控配色可作为研究观察，不能外推为视觉通过。人物是相同位置的静态比较夹具；没有源采用、运行时或Human验收。
- [ ] A113-I: root下一步针对A133可见问题另立最小后继范围：优先解决瓦纹与坡面连续性、曲瓦搭接和尺度，再单独评估仍偏立面的受保护构件。先固定范围与原尺寸判据并独立复核；不重复A131参数规划或重跑同一试片。需要改变保护域或几何时必须另审，不在旧配方上静默扩大。A133作为未通过视觉验收的研究证据保留；带年代/地域标签的材料观察不确定清河设定，整屋历史适用性与源采用仍须另行通过。
````

### fragment-0344d95e61ce56a1fdcb4878353125c79a598138d5388a4cdbd4e25b84846de9

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A131输入为 `0c24e8af7ea99d5d0e9d331bd9d109a80e2390bb` / tree `d4da2f5a8f28ef702697348a2bdd12fe57e323cb`，继续复用现有隔离分支与Draft PR #87。
- A131配方结果: A131已封存[精确材质研究配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a131-six-roof-recipe-20260909/PLAN.md)：783项有序矩形操作、A45原始调色板、原始默认组合与当前角色输入已固定；M3六像素明确由roof_mid改为roof_dark。人物位置是新增静态比较夹具，不是默认玩法或运行时证据。校验仅处理坐标与颜色角色，未生成候选RGBA或PNG；A111允许域、固定RGBA和alpha边界不变，仍无成品制作准入、源采用、运行时或Human验收。
- Scope / limits: A129通过用户附件实际检视1张PEM屋瓦参考图并重读A111；照片观察仅支持后继材质规划，没有新PNG、成品视觉验收、源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root消费A131独立精确配方复核后，另授一次仅用于黏土瓦材质研究的试片与静态对照生成租约，再做独立原尺寸形体、材质和层级审查；不再重复已完成的调色板、组合与操作顺序规划。研究区仍为[80,80,112,48]内5,376像素，未渲染；侧坡和受保护的立面式结构未解。带年代/地域标签的材料观察不确定清河设定，整屋制作的历史依据与适用性、源采用须另行通过。
````

### fragment-2bbbaaaeabb822f3f43c1c37ab245a32a5e1b3925bab2c81c5c4b4e34998dd7b

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/EXEC_PLAN.md` added:6；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A133输入为 `4d5a143fb16ad8499504f0cf82a1a6087c5e8926` / tree `9dc1a94b0bb6b04404fab20d830da3558355d6c8`，继续复用现有隔离分支与Draft PR #87。
- A133试片结果: A133已按A131的783项有序操作渲染[局部材质研究试片及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a133-material-study-20260909/README.md)：实际改变11,909个像素，52,968固定RGBA及全部alpha保持；16,664允许域不是实际改动数。独立原尺寸审查拒绝成品材质与整屋采用：14×6规则瓦片区域仍像嵌入的板块，未与周围坡面连续，受保护的顶部开口、两侧竖向构件和下部立面仍妨碍俯视屋顶辨识。短接缝、侧面明暗和受控配色可作为研究观察，不能外推为视觉通过。人物是相同位置的静态比较夹具；没有源采用、运行时或Human验收。
- Scope / limits: A129通过用户附件实际检视1张PEM屋瓦参考图并重读A111；A129当时只支持后继材质规划；A133新增研究PNG但成品视觉未通过，没有源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root下一步针对A133可见问题另立最小后继范围：优先解决瓦纹与坡面连续性、曲瓦搭接和尺度，再单独评估仍偏立面的受保护构件。先固定范围与原尺寸判据并独立复核；不重复A131参数规划或重跑同一试片。需要改变保护域或几何时必须另审，不在旧配方上静默扩大。A133作为未通过视觉验收的研究证据保留；带年代/地域标签的材料观察不确定清河设定，整屋历史适用性与源采用仍须另行通过。
````

### fragment-c61d96bcec0b7b58bc10bcd6d41094a677fda3380d841425093b1caa9b4a9adb

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A133局部试片与静态对照已渲染；原尺寸审查拒绝成品材质与整屋采用，下一步另审坡面连续性、搭接尺度与未解形体范围。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-0556a0c8d2098d2efb672c61534e4e3cb0ada2bc4012d24788fa1dce5fa1bee9

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:16。

````text
- [ ] 消费独立配方复核后另授材料研究试片租约，并分别审查原尺寸形体、材质和人物层级；不能将静态比较位置当成默认玩法或将技术通过当成图像验收。
- [ ] 图像查看与地方建筑依据补齐后，才能重新安排制作；技术、视觉、源采用、运行时与Human Acceptance分别记录。
````

### fragment-93cba49abc1407635efe2b9033ee23da6a7239c10295045320e88d1653bed5ac

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:16。

````text
- [x] A133已完成试片与静态对照及独立原尺寸审查；结论为成品材质与整屋采用未通过，技术正确不等于视觉通过。
- [ ] 针对规则板块感、坡面不连续和未解形体另审最小后继范围；不重复同一试片，不将静态人物夹具当成默认玩法。
- [ ] 图像查看与地方建筑依据补齐后，才能重新安排整屋成品制作；技术、视觉、源采用、运行时与Human Acceptance分别记录。
````

### fragment-52f40e60c30a08f7568a17dafbfdc885d7bbe64b47e3c138865ec5f88cc87660

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 材质试片已渲染，视觉采用未通过（A133）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-92b41ccdcab20cd258c9fb7b1ead49058b1019584d6f75665ead9c91da098ab8

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`4129bde5cb0b59399bcf0210a05da7372629823e` `godot/labs/skeleton_lab/STATUS.md` added:17；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`e93571c7a0187035ad8e086a8c80507656a6beed` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A133已按A131的783项有序操作渲染[局部材质研究试片及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a133-material-study-20260909/README.md)：实际改变11,909个像素，52,968固定RGBA及全部alpha保持；16,664允许域不是实际改动数。独立原尺寸审查拒绝成品材质与整屋采用：14×6规则瓦片区域仍像嵌入的板块，未与周围坡面连续，受保护的顶部开口、两侧竖向构件和下部立面仍妨碍俯视屋顶辨识。短接缝、侧面明暗和受控配色可作为研究观察，不能外推为视觉通过。人物是相同位置的静态比较夹具；没有源采用、运行时或Human验收。
````

### fragment-3b2508b3333848d4fea8d67d5b32799e38e1dc03cc049c6fbd17bd0a02a1f6ac

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步针对A133可见问题另立最小后继范围：优先解决瓦纹与坡面连续性、曲瓦搭接和尺度，再单独评估仍偏立面的受保护构件。先固定范围与原尺寸判据并独立复核；不重复A131参数规划或重跑同一试片。需要改变保护域或几何时必须另审，不在旧配方上静默扩大。A133作为未通过视觉验收的研究证据保留；带年代/地域标签的材料观察不确定清河设定，整屋历史适用性与源采用仍须另行通过。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-500c2413f3a9a645b773d6bdd5625f225072e32474d806b6878f6bafbead1579

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `godot/labs/skeleton_lab/STATUS.md` added:3；`e93571c7a0187035ad8e086a8c80507656a6beed` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A133已渲染局部材质试片；成品材质与整屋视觉采用未通过，没有源采用或运行时改动。
````

### fragment-cadb8f5aa285b59b047b0075683763869f886ab032f268bc36646009a5de68c3

来源：`4129bde5cb0b59399bcf0210a05da7372629823e` `godot/labs/skeleton_lab/STATUS.md` added:21；`e93571c7a0187035ad8e086a8c80507656a6beed` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步针对A133可见问题另立最小后继范围：优先解决瓦纹与坡面连续性、曲瓦搭接和尺度，再单独评估仍偏立面的受保护构件。先固定范围与原尺寸判据并独立复核；不重复A131参数规划或重跑同一试片。需要改变保护域或几何时必须另审，不在旧配方上静默扩大。A133作为未通过视觉验收的研究证据保留；带年代/地域标签的材料观察不确定清河设定，整屋历史适用性与源采用仍须另行通过。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及后继范围，A112角色已停止。
````

### fragment-ab0065b991eba1fe17187064d4f9a32d5d42c4d3ac9da536c884c48bad5cd8ea

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/BACKLOG.md` added:8；`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/BACKLOG.md` removed:8。

````text
- [x] A134-C: A134已完成[连续前坡面研究及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a134-material-study-20260909/README.md)。独立范围复核发现短瓦排取整会漏掉中央接缝，修正版明确中心末行、两侧前一行后再单次渲染。3,443项操作使11,664像素的前坡面连续铺设，实际改变12,796个像素；52,968固定RGBA及全部alpha保持。独立原尺寸审查确认矩形贴片边界消失、瓦槽向檐口展开，但成品材质与整屋采用仍拒绝：规则网格像铺砖坡道，受保护开口、竖向构件和下部立面仍主导正立面读法。配色受控、两个人物可辨；这是静态研究观察，没有源采用、运行时或Human验收，A133失败试片保留。
- [ ] A113-I: root下一步先审受保护形体与图层语义：逐项核对顶部开口、两侧竖向构件和下部立面在roof/exterior消费者中的职责，结合已标注参考明确俯视屋顶应保留或改变的结构。冻结最小保护域调整与原尺寸判据并独立审查后才制作；不再进行同一保护形体下的纹理试错。A134连续性改善不等于曲瓦材质或整屋通过；历史适用性、源采用与运行时准入仍单独核对，不编造清河朝代。
````

### fragment-c738a20e46717ae96055b082843f4a6bde5461a62ec631aac7d5a71a4d870631

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/EXEC_PLAN.md` added:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A134输入为 `4129bde5cb0b59399bcf0210a05da7372629823e` / tree `eaf46a0f9ddfebcb37f851c4a93fba55758ec89a`，继续复用现有隔离分支与Draft PR #87。
- A134连续坡面结果: A134已完成[连续前坡面研究及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a134-material-study-20260909/README.md)。独立范围复核发现短瓦排取整会漏掉中央接缝，修正版明确中心末行、两侧前一行后再单次渲染。3,443项操作使11,664像素的前坡面连续铺设，实际改变12,796个像素；52,968固定RGBA及全部alpha保持。独立原尺寸审查确认矩形贴片边界消失、瓦槽向檐口展开，但成品材质与整屋采用仍拒绝：规则网格像铺砖坡道，受保护开口、竖向构件和下部立面仍主导正立面读法。配色受控、两个人物可辨；这是静态研究观察，没有源采用、运行时或Human验收，A133失败试片保留。
- Scope / limits: A129通过用户附件实际检视1张PEM屋瓦参考图并重读A111；A129当时只支持后继材质规划；A133/A134新增研究PNG但成品视觉未通过，没有源采用或运行时改动。已查权威入口未确定具体朝代/地域；Great Jing/Qinghe及非明代复原仅见提案建议，不升级为设定。北入口、中央结构、下部立面、外观入口及一楼家具材质问题保留。原封存与旧技术结论不改写。
- Ready · owner root: root下一步先审受保护形体与图层语义：逐项核对顶部开口、两侧竖向构件和下部立面在roof/exterior消费者中的职责，结合已标注参考明确俯视屋顶应保留或改变的结构。冻结最小保护域调整与原尺寸判据并独立审查后才制作；不再进行同一保护形体下的纹理试错。A134连续性改善不等于曲瓦材质或整屋通过；历史适用性、源采用与运行时准入仍单独核对，不编造清河朝代。
````

### fragment-8cb14b5a2004e17e6ec37bd4214e348482c2db6b246684ec3b01ec599ef66f8d

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/EXEC_PLAN.md` added:12；`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A134更新五份现有入口，记录连续性改善、保留视觉拒绝并把下一步移至受保护形体；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-f70f5be662e39d0d3036fbdd50420f17955d32be2e725598e919c6574295957b

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134连续坡面研究已渲染；矩形贴片边界已消失，但铺砖坡道与立面读法仍未通过，下一步先审受保护形体与图层职责。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-3a5ed74ce8b916ce8d5b7fa441e29f07e4014b9432dd8e1863d1249b149f85aa

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:17。

````text
- [ ] 针对规则板块感、坡面不连续和未解形体另审最小后继范围；不重复同一试片，不将静态人物夹具当成默认玩法。
````

### fragment-8843ecc0195d908e67550e139e05544208a5044265ec5dc1719ca903f11d3116

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:17。

````text
- [x] A134已独立复核连续坡面范围并修复短排接缝取整，单次渲染确认连续性改善；成品材质与整屋采用仍拒绝。
- [ ] 先核对roof/exterior图层职责及受保护形体，再审最小结构调整；不继续相同保护形体下的纹理试错。
````

### fragment-dd0f48b13faa6b602f3aeb000ee363e1b2c2fd51b604eb992ce44fc8eed3073a

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 坡面连续性改善，材质与整屋采用仍未通过（A134）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-63462af58b1a75447ac5d18878e2c4fae9e622064327cfb7d85448d016af5256

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`e93571c7a0187035ad8e086a8c80507656a6beed` `godot/labs/skeleton_lab/STATUS.md` added:17；`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`de20c9078467d54def7e02e7f053db35b1f7f442` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A134已完成[连续前坡面研究及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a134-material-study-20260909/README.md)。独立范围复核发现短瓦排取整会漏掉中央接缝，修正版明确中心末行、两侧前一行后再单次渲染。3,443项操作使11,664像素的前坡面连续铺设，实际改变12,796个像素；52,968固定RGBA及全部alpha保持。独立原尺寸审查确认矩形贴片边界消失、瓦槽向檐口展开，但成品材质与整屋采用仍拒绝：规则网格像铺砖坡道，受保护开口、竖向构件和下部立面仍主导正立面读法。配色受控、两个人物可辨；这是静态研究观察，没有源采用、运行时或Human验收，A133失败试片保留。
````

### fragment-df13ff1c21a75ebf3957fb39b8c1dfeaa6016c18367a5c28519c84fb9f8f491d

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步先审受保护形体与图层语义：逐项核对顶部开口、两侧竖向构件和下部立面在roof/exterior消费者中的职责，结合已标注参考明确俯视屋顶应保留或改变的结构。冻结最小保护域调整与原尺寸判据并独立审查后才制作；不再进行同一保护形体下的纹理试错。A134连续性改善不等于曲瓦材质或整屋通过；历史适用性、源采用与运行时准入仍单独核对，不编造清河朝代。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-d1ada88c5118c4e126897362e515b3abe0f9e30967d65aede765668f7f93179d

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `godot/labs/skeleton_lab/STATUS.md` added:3；`de20c9078467d54def7e02e7f053db35b1f7f442` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-09。A134连续坡面研究已渲染并确认连续性改善；材质与整屋采用仍拒绝，没有源采用或运行时改动。
````

### fragment-22742edf6f63d7811a33dd154fc823a5ffb5f68430ef4799451809d91243f5cb

来源：`e93571c7a0187035ad8e086a8c80507656a6beed` `godot/labs/skeleton_lab/STATUS.md` added:21；`de20c9078467d54def7e02e7f053db35b1f7f442` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步先审受保护形体与图层语义：逐项核对顶部开口、两侧竖向构件和下部立面在roof/exterior消费者中的职责，结合已标注参考明确俯视屋顶应保留或改变的结构。冻结最小保护域调整与原尺寸判据并独立审查后才制作；不再进行同一保护形体下的纹理试错。A134连续性改善不等于曲瓦材质或整屋通过；历史适用性、源采用与运行时准入仍单独核对，不编造清河朝代。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及受保护形体后继范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-9b6925d5a670c7bab2f1aa8a9c478379a98ce21ef41c87c94c47d11317d44c1f

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/BACKLOG.md` added:8；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/BACKLOG.md` removed:8。

````text
- [x] A136-S: A136已核对[A135受保护形体提案](D:/Documents/Dev/Jianghu-outputs/qinghe-a135-protected-roof-form-plan-20260909/PLAN.md)及[独立范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a136-refute-20260910/SCOPE_REVIEW.json)。顶部开口、成对站位及下部案板是A45屋顶RGB识别装饰，不是真实门洞或交互对象；当前运行时仍读取BUILDING_STATES图集。拟扩大RGB域至43,520像素、固定其余26,112像素及全部alpha，范围数学核对通过，但仅是待授权研究提案。擦除装饰不能显露被不透明屋顶盖住的外观，也不满足旧默认画面“守卫式公署入口加至少两项官署提示”义务。独立审查允许在明确研究例外及有限配方另审后研究，未授予制作或采用；root本轮保留停线，先解决身份提示的图层分配。A134连续性改善及成品视觉拒绝保留；本轮无新PNG、源采用、运行时或Human验收。
- [ ] A113-I: root下一步拟定六扇门默认画面的入口与官署提示分配后继契约：明确哪些提示由外观承担、哪些区域需要可见，并审其对roof遮挡、alpha及既有入口保留区的影响；不得重新把门脸画到屋脊上或静默豁免旧身份义务。先独立审查职责与最小范围，再冻结边界归属、颜色角色和顶端残留覆盖等有限配方。A135纯形体研究提案保留但尚未获制作租约；历史形制依据、精细材质、源采用与运行时准入仍分别核对，不编造清河朝代。
````

### fragment-cafac949f30350323d01ad55e21310bd9e7aafc856c116fb5fc202f8d5855675

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A134输入为 `4129bde5cb0b59399bcf0210a05da7372629823e` / tree `eaf46a0f9ddfebcb37f851c4a93fba55758ec89a`，继续复用现有隔离分支与Draft PR #87。
- A134连续坡面结果: A134已完成[连续前坡面研究及静态对照](D:/Documents/Dev/Jianghu-outputs/qinghe-a134-material-study-20260909/README.md)。独立范围复核发现短瓦排取整会漏掉中央接缝，修正版明确中心末行、两侧前一行后再单次渲染。3,443项操作使11,664像素的前坡面连续铺设，实际改变12,796个像素；52,968固定RGBA及全部alpha保持。独立原尺寸审查确认矩形贴片边界消失、瓦槽向檐口展开，但成品材质与整屋采用仍拒绝：规则网格像铺砖坡道，受保护开口、竖向构件和下部立面仍主导正立面读法。配色受控、两个人物可辨；这是静态研究观察，没有源采用、运行时或Human验收，A133失败试片保留。
````

### fragment-16eda21d7b7a3138b6e1d2a0d5a53914052ca83bfe2340de106b70b7257dfed9

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/EXEC_PLAN.md` added:6；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A136输入为 `e93571c7a0187035ad8e086a8c80507656a6beed` / tree `0130b94b2f91d39abb67fa15e924e228a6e00ef9`，继续复用现有隔离分支与Draft PR #87。
- A136形体与职责核对: A136已核对[A135受保护形体提案](D:/Documents/Dev/Jianghu-outputs/qinghe-a135-protected-roof-form-plan-20260909/PLAN.md)及[独立范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a136-refute-20260910/SCOPE_REVIEW.json)。顶部开口、成对站位及下部案板是A45屋顶RGB识别装饰，不是真实门洞或交互对象；当前运行时仍读取BUILDING_STATES图集。拟扩大RGB域至43,520像素、固定其余26,112像素及全部alpha，范围数学核对通过，但仅是待授权研究提案。擦除装饰不能显露被不透明屋顶盖住的外观，也不满足旧默认画面“守卫式公署入口加至少两项官署提示”义务。独立审查允许在明确研究例外及有限配方另审后研究，未授予制作或采用；root本轮保留停线，先解决身份提示的图层分配。A134连续性改善及成品视觉拒绝保留；本轮无新PNG、源采用、运行时或Human验收。
````

### fragment-274bbc3ca6687cdcc1e5aadf70c7feddb8307f23e43c5cbe93343a0f8062c0e4

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步先审受保护形体与图层语义：逐项核对顶部开口、两侧竖向构件和下部立面在roof/exterior消费者中的职责，结合已标注参考明确俯视屋顶应保留或改变的结构。冻结最小保护域调整与原尺寸判据并独立审查后才制作；不再进行同一保护形体下的纹理试错。A134连续性改善不等于曲瓦材质或整屋通过；历史适用性、源采用与运行时准入仍单独核对，不编造清河朝代。
````

### fragment-7891ba3f951343c2c92533ca360aee65a51b6454f01bf35b2903505f7b35b533

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/EXEC_PLAN.md` added:9；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步拟定六扇门默认画面的入口与官署提示分配后继契约：明确哪些提示由外观承担、哪些区域需要可见，并审其对roof遮挡、alpha及既有入口保留区的影响；不得重新把门脸画到屋脊上或静默豁免旧身份义务。先独立审查职责与最小范围，再冻结边界归属、颜色角色和顶端残留覆盖等有限配方。A135纯形体研究提案保留但尚未获制作租约；历史形制依据、精细材质、源采用与运行时准入仍分别核对，不编造清河朝代。
````

### fragment-d645a054e0b02d7d3a511ffd3ea414df9aa2f0cdaf95f010fa560dadd98c3365

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/EXEC_PLAN.md` added:12；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A136更新五份现有入口，消费形体范围审查、保留视觉拒绝及旧身份义务，把下一步移至默认画面提示分配；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-f6338ec7c6b2cf324e333ee072db3d89f067d79507dfe3148aaaf1db300f9f10

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第183行；UTF-8 SHA256 `f6338ec7c6b2cf324e333ee072db3d89f067d79507dfe3148aaaf1db300f9f10`。

### fragment-6acb8e634622c9cc72729b9b2f73a0f5e559ada290532a27aade1d61c9d4543d

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-10。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-c164ee571322167a7e37199eb3271fe2c8d0a38b448db3e0bc656916e576e71b

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A136已核对A135 RGB形体范围及roof/exterior职责，确认移除屋顶装饰会留下旧默认官署身份义务缺口；范围研究意见不等于制作授权，下一步先拟入口与识别提示分配后继契约。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-a763d9048a05ea34fda7e819d75f5b85b9d998ba9d19cd2563b6b0f81bbb1cd9

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:18。

````text
- [ ] 先核对roof/exterior图层职责及受保护形体，再审最小结构调整；不继续相同保护形体下的纹理试错。
````

### fragment-ad567653491e81f6c0bef0962b551a88a7e5ae91dea5797b0db5f5425ffdb382

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:18。

````text
- [x] A136已核对roof/exterior职责及A135 RGB形体范围；装饰不是门洞，保持alpha不会露出下层外观，旧身份义务仍未满足。
- [ ] 先审默认入口与官署提示的图层分配及遮挡范围，再另审有限配方；A135尚无制作租约，不继续相同保护形体下的纹理试错。
````

### fragment-3c01c9c77b062e1a1c306328b04b62de790e0a92e1b8042c697d9dd3edba3817

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 形体范围已审，默认官署身份分配待解（A136）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-3a80275097126a3c8f847b55412ccd2d876c69cdbbdc7390dc607baedb1454bc

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`de20c9078467d54def7e02e7f053db35b1f7f442` `godot/labs/skeleton_lab/STATUS.md` added:17；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A136已核对[A135受保护形体提案](D:/Documents/Dev/Jianghu-outputs/qinghe-a135-protected-roof-form-plan-20260909/PLAN.md)及[独立范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a136-refute-20260910/SCOPE_REVIEW.json)。顶部开口、成对站位及下部案板是A45屋顶RGB识别装饰，不是真实门洞或交互对象；当前运行时仍读取BUILDING_STATES图集。拟扩大RGB域至43,520像素、固定其余26,112像素及全部alpha，范围数学核对通过，但仅是待授权研究提案。擦除装饰不能显露被不透明屋顶盖住的外观，也不满足旧默认画面“守卫式公署入口加至少两项官署提示”义务。独立审查允许在明确研究例外及有限配方另审后研究，未授予制作或采用；root本轮保留停线，先解决身份提示的图层分配。A134连续性改善及成品视觉拒绝保留；本轮无新PNG、源采用、运行时或Human验收。
````

### fragment-e012d2e7b115563420737aaa2e6a7e28a4e4ce7d06a1f9506d264c248e7b323a

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步拟定六扇门默认画面的入口与官署提示分配后继契约：明确哪些提示由外观承担、哪些区域需要可见，并审其对roof遮挡、alpha及既有入口保留区的影响；不得重新把门脸画到屋脊上或静默豁免旧身份义务。先独立审查职责与最小范围，再冻结边界归属、颜色角色和顶端残留覆盖等有限配方。A135纯形体研究提案保留但尚未获制作租约；历史形制依据、精细材质、源采用与运行时准入仍分别核对，不编造清河朝代。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-60228d6d1aba942a4b6d16ab499cdce24ab89d35eaf7372b7e754f45dba4f9b4

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `godot/labs/skeleton_lab/STATUS.md` added:3；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A136已核对受保护形体范围与图层职责；默认官署身份分配待解，未授权制作，没有源采用或运行时改动。
````

### fragment-41962fce20ce0440cdba327bf1308fa4fed4a6ef8253d7642d1c081da2b4eaf1

来源：`de20c9078467d54def7e02e7f053db35b1f7f442` `godot/labs/skeleton_lab/STATUS.md` added:21；`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步拟定六扇门默认画面的入口与官署提示分配后继契约：明确哪些提示由外观承担、哪些区域需要可见，并审其对roof遮挡、alpha及既有入口保留区的影响；不得重新把门脸画到屋脊上或静默豁免旧身份义务。先独立审查职责与最小范围，再冻结边界归属、颜色角色和顶端残留覆盖等有限配方。A135纯形体研究提案保留但尚未获制作租约；历史形制依据、精细材质、源采用与运行时准入仍分别核对，不编造清河朝代。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及默认身份分配后继契约；作者、独立REFUTE和Git QA分开复核。
````

### fragment-1836fa2b720906a699ef5bd99fa48a592d0a42beaea9532e4d59ca0b030a479c

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/BACKLOG.md` added:8；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/BACKLOG.md` removed:8。

````text
- [x] A137-C: A137将六扇门默认画面的入口与官署提示分配写入[来源后继契约](design/FOUR_GAME_ART_SYNTHESIS.md#六扇门默认身份图层契约a1372026-09-10)：roof只承担屋顶体量与遮挡，exterior承担真实入口周边的守卫式构图和两种独立官署提示，连接器独占北入口保留区。保留A45默认身份最低要求及公共CONTRACT中央屋顶不透明要求，禁止挖窗展示室内家具，也不把门脸重画到屋脊。现有外观提示被屋顶遮住，不能靠换层名解决；后继仍须量化可见布局并独立审查。本轮仅完成职责与验收契约，无新PNG、源采用或运行时/Human验收；A134视觉拒绝、A135未制作提案与旧封存保留。
- [ ] A113-I: root下一步冻结外观可见边缘的入口周边与两种提示布局：按原始alpha计算可见域，提出准确包围区、遮挡关系及必要的边缘alpha差分；中央强制不透明区、北入口保留区、画布与机械几何不动。布局需同时通过两提示独立可辨与屋顶体量审查，不能靠像素计数宣称成立。若边缘空间不足，停止该布局并另审公共契约变更，不缩减身份义务。历史形制与来源适用性仍须补齐后才制作精细材质。
````

### fragment-341fa0bd3c78680c37c794ba37aea96fae8db2e8c0492bf56cbacf71bd7e3dd5

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/EXEC_PLAN.md` added:6；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A137输入为 `de20c9078467d54def7e02e7f053db35b1f7f442` / tree `a0c9f78630deff50ca2e231551656b148f7a8ba5`，继续复用现有隔离分支与Draft PR #87。
- A137身份分配契约: A137将六扇门默认画面的入口与官署提示分配写入[来源后继契约](design/FOUR_GAME_ART_SYNTHESIS.md#六扇门默认身份图层契约a1372026-09-10)：roof只承担屋顶体量与遮挡，exterior承担真实入口周边的守卫式构图和两种独立官署提示，连接器独占北入口保留区。保留A45默认身份最低要求及公共CONTRACT中央屋顶不透明要求，禁止挖窗展示室内家具，也不把门脸重画到屋脊。现有外观提示被屋顶遮住，不能靠换层名解决；后继仍须量化可见布局并独立审查。本轮仅完成职责与验收契约，无新PNG、源采用或运行时/Human验收；A134视觉拒绝、A135未制作提案与旧封存保留。
````

### fragment-1578b95b69959be659f640e7133c1142e9695319eb056e100b83fbe967ba9e8e

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/EXEC_PLAN.md` added:9；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步冻结外观可见边缘的入口周边与两种提示布局：按原始alpha计算可见域，提出准确包围区、遮挡关系及必要的边缘alpha差分；中央强制不透明区、北入口保留区、画布与机械几何不动。布局需同时通过两提示独立可辨与屋顶体量审查，不能靠像素计数宣称成立。若边缘空间不足，停止该布局并另审公共契约变更，不缩减身份义务。历史形制与来源适用性仍须补齐后才制作精细材质。
````

### fragment-a16d1344575483ce9a40d07e42a986aa4320e4dd17195afddc06f69502516248

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/EXEC_PLAN.md` added:12；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A137更新五份现有入口，在现有美术手册加入身份职责后继契约，保留公共遮挡与旧身份义务，把下一步移至可见布局；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-e3145911caa938a0a9725be451e8b11bec9817661fcaa89e5232da8775854e36

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A137已明确roof/exterior/连接器/一楼的身份职责，中央遮挡和旧身份义务保持；下一步量化可见边缘并审入口与两种提示布局，尚未授权制作。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-9fcda86793a60c0dfe231ad1074b994f2919c0050d5f240b2db9f3ee0c122dcb

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:19。

````text
- [ ] 先审默认入口与官署提示的图层分配及遮挡范围，再另审有限配方；A135尚无制作租约，不继续相同保护形体下的纹理试错。
````

### fragment-28514094a6c05949d4104060cf1aed68c19a1e2d8a90a7944b4b06b03f11d043

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:19。

````text
- [x] A137已在[来源后继契约](FOUR_GAME_ART_SYNTHESIS.md#六扇门默认身份图层契约a1372026-09-10)分配默认入口与官署提示职责，保留公共遮挡及连接器规则。
- [ ] 先计算可见边缘、审两种提示布局与精确差分，再另审有限配方；A135尚无制作租约。
````

### fragment-befc51adbf2b1d3c276b705a9a24d4374aa8d3f1cfdfc31c0b897b8ddecbd7d4

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第237行；UTF-8 SHA256 `befc51adbf2b1d3c276b705a9a24d4374aa8d3f1cfdfc31c0b897b8ddecbd7d4`。

### fragment-ef199f38ee0ebc0ed21fbfde19b4b769c1902cd3768f09016b492e4a84427d30

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-10。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-401cf482adcd4e1f36c251fe9a17043a100eb4858736525a599bd0dad2d5e60c

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 默认身份职责已分配，可见布局待审（A137）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-5769ba7da3df8710b323323c2eb00a20113c794e711a373bd65ab5541f3fb557

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15。

````text
A137将六扇门默认画面的入口与官署提示分配写入本手册的来源后继契约：roof只承担屋顶体量与遮挡，exterior承担真实入口周边的守卫式构图和两种独立官署提示，连接器独占北入口保留区。保留A45默认身份最低要求及公共CONTRACT中央屋顶不透明要求，禁止挖窗展示室内家具，也不把门脸重画到屋脊。现有外观提示被屋顶遮住，不能靠换层名解决；后继仍须量化可见布局并独立审查。本轮仅完成职责与验收契约，无新PNG、源采用或运行时/Human验收；A134视觉拒绝、A135未制作提案与旧封存保留。
````

### fragment-863bf8a989b3faae2f06b32ac015fc56bf69591a71933f52d295d0ab3bf83934

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步冻结外观可见边缘的入口周边与两种提示布局：按原始alpha计算可见域，提出准确包围区、遮挡关系及必要的边缘alpha差分；中央强制不透明区、北入口保留区、画布与机械几何不动。布局需同时通过两提示独立可辨与屋顶体量审查，不能靠像素计数宣称成立。若边缘空间不足，停止该布局并另审公共契约变更，不缩减身份义务。历史形制与来源适用性仍须补齐后才制作精细材质。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-af80a2850e8a5846f73cb548335356fc3d33492cc25167039069ea93317af6b8

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:22。

````text

## 六扇门默认身份图层契约（A137，2026-09-10）

消费者为后续 `qinghe.six_doors` 三源制作与完整目录的独立视觉审查。本节是A45源美术职责的后继约束，不是运行时准入或像素租约；旧封存不修改，A135的扩大RGB域也不自动获得授权。依据为A45 WORK_ORDER的默认身份要求及现行[公共CONTRACT](../../godot/labs/skeleton_lab/CONTRACT.md)的A17几何、遮挡与连接器规则。

| 承担者 | 必须表达 | 禁止替代 |
|---|---|---|
| roof | 连贯屋脊、坡面与檐口，统一俯视体量；遮住室内 | 把门脸、案板、站岗家具画在屋面；挖透明窗露出下层室内 |
| exterior | 围绕真实北入口的克制、成对守卫式构图；外置空值守/执勤器具架和无字告示板两种不同提示 | 两根相同柱子算两种提示；真实守卫NPC、可读招牌或徽标替代建筑识别；仅用颜色区分官署 |
| 已声明连接器 | 独占北门保留区的入口像素及最终组合 | exterior/roof填入替代门；新增入口、交互、碰撞或连接器ID |
| floor_1 | 进入后才显示案桌、证物柜和访谈家具 | 在默认屋顶态展示室内，暗示监牢、审判或刑罚玩法 |

空执勤器具架与无字板是继承A45的设计类别，不是已经验证的历史形制或默认身份成品。后继布局必须为两种提示分别冻结位置、比例、轮廓及依据；守卫式入口构图与两种提示分别判定，不能相互重复计数。屋顶可不绘官署家具，但最终默认合成仍必须保留“守卫式公署入口＋至少两种官署提示”的完整义务。

保持272×256 RGBA8画布、region `[8,8,256,240]`、八像素透明边、整数锚点与1:1比例。PNG `[24,24,224,208]` 全部alpha255；`[120,8,16,16]` 北入口保留区仍由连接器独占。默认exterior再roof；只有合法当前一层状态替换两层。ID、footprint、door、floor、碰撞、保存及Report/Event都不变。任何后继边缘RGB或alpha变化须先另封精确域与差分，不能从本节推导整张图可改；中央强制遮挡及入口保留区不允许例外。

布局前先从固定原图计算 `exterior alpha=255 AND roof alpha=0` 的实际可见域，分别报告北/侧/南边缘与每种提示的可见部分。潜在外框空间不等于当前可见像素，计数不等于可读性。默认完整连接器缺失时，仅能审外观和屋顶及提示可见性；最终入口合成仍NOT_RUN，不用手绘替代连接器。

独立验收同时查看原尺寸roof、exterior、默认叠合及原有静态人物对照：屋顶先读作屋顶，入口朝向符合北门，守卫式入口和两种提示均无需文字解释可辨；细节不得压过人物。反例必须拒绝：透明中央屋面、重复提示计数、借用NPC/文字、遮住提示却声称通过、侵占连接器、仅技术PASS升级视觉、把历史材质照片当作官署形制证明。历史适用性、精细材质、身份、技术、整套源准入、运行时及Human各自保留独立判定。

[A137可见域核算](D:/Documents/Dev/Jianghu-outputs/qinghe-a137-identity-visibility-20260910/FEASIBILITY.md)报告现有exterior仅4,704像素露出，北侧仅两块18×4窄带；原站位、板、架等提示可见像素为0，完整原包围框不能平移装入可见域。这不是任意新轮廓不可行的证明，也不构成缩成微小符号的许可。后继布局先验证原尺寸身份可读性；现有域不足时须另审边缘差分，不能从职责分配推导可行。

本节只规定职责分配要求，不证明方案可行；可见布局、确切修改域、连接器完整组合、历史形制与成品可读性尚未通过。下一步先审可见边缘布局，再审有限配方，之后才可能发放制作租约。
````

### fragment-22d6045ca6dd40ee0de31744228df8334befe67f8c2f45ab214cbf605b863e47

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `godot/labs/skeleton_lab/STATUS.md` added:3；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A137已分配默认官署身份职责；可见边缘布局待审，未授权制作，没有源采用或运行时改动。
````

### fragment-8db4e6baa8b4d724c2845a0231301d057c1b9391bf2ffa7b2ede0b929690f51b

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `godot/labs/skeleton_lab/STATUS.md` added:17；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A137将六扇门默认画面的入口与官署提示分配写入[来源后继契约](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#六扇门默认身份图层契约a1372026-09-10)：roof只承担屋顶体量与遮挡，exterior承担真实入口周边的守卫式构图和两种独立官署提示，连接器独占北入口保留区。保留A45默认身份最低要求及公共CONTRACT中央屋顶不透明要求，禁止挖窗展示室内家具，也不把门脸重画到屋脊。现有外观提示被屋顶遮住，不能靠换层名解决；后继仍须量化可见布局并独立审查。本轮仅完成职责与验收契约，无新PNG、源采用或运行时/Human验收；A134视觉拒绝、A135未制作提案与旧封存保留。
````

### fragment-b77341bd63da254ef8aa80dd9a61f00168ca63577c90a92f1a5ca91dfe1652ab

来源：`ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` `godot/labs/skeleton_lab/STATUS.md` added:21；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步冻结外观可见边缘的入口周边与两种提示布局：按原始alpha计算可见域，提出准确包围区、遮挡关系及必要的边缘alpha差分；中央强制不透明区、北入口保留区、画布与机械几何不动。布局需同时通过两提示独立可辨与屋顶体量审查，不能靠像素计数宣称成立。若边缘空间不足，停止该布局并另审公共契约变更，不缩减身份义务。历史形制与来源适用性仍须补齐后才制作精细材质。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及默认身份分配后继契约；作者、独立REFUTE和Git QA分开复核。
````

### fragment-0c19ed3a764cfd1bc6b14f5890fbf355c0f7efba6dda94aa914a09ecb2fe0666

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/BACKLOG.md` added:8；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/BACKLOG.md` removed:8。

````text
- [x] A138-L: A138已完成[精确边缘布局及范围核算](D:/Documents/Dev/Jianghu-outputs/qinghe-a138-edge-layout-20260910/PROPOSAL.md)：最大合法边缘14,592像素，但直边仅16像素厚；两处北入口框和西侧器具架、东侧无字板共2,160像素候选域，屋顶修改域为空。几何容纳不等于身份可读；器具架与板被压窄至原宽的36%和31%，容易同时读成栏杆。root不放行此候选制作，保留其具体范围与风险证据。另列南侧56像素服务带备选，需把强制遮挡底边上移40像素；它违反当前公共契约，尚未授权。40像素只是在原未旋转包围框与单南侧带假设下的尺寸结果，并非所有重设计的最小值。本轮无新PNG、源采用、运行时或Human验收。
- [ ] A113-I: root下一步审查南侧服务带备选的公共契约影响，先明确室内隔离、屋顶体量、外部服务区与北入口的关系，再决定是否提出六扇门专用遮挡范围。必须同步审公共CONTRACT、目录校验器和对应测试，保留其他五栋的现有规则；不得通过放宽通用校验来容纳图片。现行遮挡规则继续有效，任何更改须另有独立契约审查和精确租约；合法窄边候选不继续制作。历史形制与原尺寸可读性仍是独立门。
````

### fragment-cc45cedb2d0b2b0a07d2da75d40fffb648767389e61336ba7017a03a1001b87e

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/EXEC_PLAN.md` added:6；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A138输入为 `ff963d06d9a1446f07f8f4b949fcb97ac6f1c297` / tree `cd7a58f5ef925b60c63a6d825c2eae932f8aefef`，继续复用现有隔离分支与Draft PR #87。
- A138边缘布局处置: A138已完成[精确边缘布局及范围核算](D:/Documents/Dev/Jianghu-outputs/qinghe-a138-edge-layout-20260910/PROPOSAL.md)：最大合法边缘14,592像素，但直边仅16像素厚；两处北入口框和西侧器具架、东侧无字板共2,160像素候选域，屋顶修改域为空。几何容纳不等于身份可读；器具架与板被压窄至原宽的36%和31%，容易同时读成栏杆。root不放行此候选制作，保留其具体范围与风险证据。另列南侧56像素服务带备选，需把强制遮挡底边上移40像素；它违反当前公共契约，尚未授权。40像素只是在原未旋转包围框与单南侧带假设下的尺寸结果，并非所有重设计的最小值。本轮无新PNG、源采用、运行时或Human验收。
````

### fragment-d60062246b79b23166f13995703fd1925f5b981ee39539175a30445a7ed0f7d1

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/EXEC_PLAN.md` added:9；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步审查南侧服务带备选的公共契约影响，先明确室内隔离、屋顶体量、外部服务区与北入口的关系，再决定是否提出六扇门专用遮挡范围。必须同步审公共CONTRACT、目录校验器和对应测试，保留其他五栋的现有规则；不得通过放宽通用校验来容纳图片。现行遮挡规则继续有效，任何更改须另有独立契约审查和精确租约；合法窄边候选不继续制作。历史形制与原尺寸可读性仍是独立门。
````

### fragment-bef06b2ab4df16eb149e93f47923670b97175c7dd13205a2da5704035be98557

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/EXEC_PLAN.md` added:12；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A138更新五份现有入口，记录具体窄边布局不放行及有条件的服务带备选，把下一步移至公共契约影响审查；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-9531a4071e3a05359186bee2a8724e1ac2e448e44f6b0100d17f09800adc1d95

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A138已给出四个精确边缘框及2,160像素候选域；几何容纳不等于身份可读，root不放行窄边制作。下一步只审服务带备选的公共契约影响，现行遮挡与连接器规则保持。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-0291512b7bf200b6a71b0a197def69dc032c020312d270190c0ea79a1bc0e8c0

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:20。

````text
- [ ] 先计算可见边缘、审两种提示布局与精确差分，再另审有限配方；A135尚无制作租约。
````

### fragment-35cdf923dc8e9560ad7a573bfff094a2fce003b6828934ede08495b7a8ad1eab

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:20。

````text
- [x] A138已核算最大合法边缘并提出具体四框布局；窄化后的两种提示可读性未建立，不放行制作。
- [ ] 先审服务带备选的公共CONTRACT、校验器及测试影响；不得默认执行40像素调整或放宽通用门。
````

### fragment-173e1260f22d1a0e865a8fd2ccb277f8edc939efe28465bb15ebf31e347ebe88

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 窄边布局不放行，服务带备选待公共契约审查（A138）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-38bd9038046e073c0d8b859e52721a423c422e2794124cfd2a8748023234f83b

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `godot/labs/skeleton_lab/STATUS.md` added:17；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A138已完成[精确边缘布局及范围核算](D:/Documents/Dev/Jianghu-outputs/qinghe-a138-edge-layout-20260910/PROPOSAL.md)：最大合法边缘14,592像素，但直边仅16像素厚；两处北入口框和西侧器具架、东侧无字板共2,160像素候选域，屋顶修改域为空。几何容纳不等于身份可读；器具架与板被压窄至原宽的36%和31%，容易同时读成栏杆。root不放行此候选制作，保留其具体范围与风险证据。另列南侧56像素服务带备选，需把强制遮挡底边上移40像素；它违反当前公共契约，尚未授权。40像素只是在原未旋转包围框与单南侧带假设下的尺寸结果，并非所有重设计的最小值。本轮无新PNG、源采用、运行时或Human验收。
````

### fragment-45f6ae044fbbbc1a97cfc10dd5ddae58470157bab2fefb6f6d817a46c44df3a7

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步审查南侧服务带备选的公共契约影响，先明确室内隔离、屋顶体量、外部服务区与北入口的关系，再决定是否提出六扇门专用遮挡范围。必须同步审公共CONTRACT、目录校验器和对应测试，保留其他五栋的现有规则；不得通过放宽通用校验来容纳图片。现行遮挡规则继续有效，任何更改须另有独立契约审查和精确租约；合法窄边候选不继续制作。历史形制与原尺寸可读性仍是独立门。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-40b8b9d1663d1b48c310372f0a6abb7cff429a2937a984b0f61ba6a72cf40695

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
本节只规定职责分配要求，不证明方案可行；可见布局、确切修改域、连接器完整组合、历史形制与成品可读性尚未通过。下一步先审可见边缘布局，再审有限配方，之后才可能发放制作租约。
````

### fragment-ea37c471cd5e48582991edff5033aedd1cd631b9a1d52b3e04fb513333136119

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
本节只规定职责分配要求，不证明方案可行。A138已审具体窄边布局，几何可容纳但身份可读性未建立，root不放行制作。现行中央遮挡与连接器规则继续有效；下一步仅审南侧服务带对公共契约、目录校验与测试的影响，不从备选尺寸推导修改许可。历史形制、连接器完整组合与成品可读性仍未通过。
````

### fragment-811c6cf13a20ce9c382750190a311af2da2bea36a868d47275cffd9e9a9b6f83

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `godot/labs/skeleton_lab/STATUS.md` added:3；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A138已审具体窄边布局并保留制作停线；服务带备选待公共契约影响审查，没有源采用或运行时改动。
````

### fragment-4e373fd02e0711e80e5a489c8e1665f47a54d2ac5ac635233eb3a96a7419fdfd

来源：`14ed8f802345c4cea4cb8a16ca74320948b3ac30` `godot/labs/skeleton_lab/STATUS.md` added:21；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步审查南侧服务带备选的公共契约影响，先明确室内隔离、屋顶体量、外部服务区与北入口的关系，再决定是否提出六扇门专用遮挡范围。必须同步审公共CONTRACT、目录校验器和对应测试，保留其他五栋的现有规则；不得通过放宽通用校验来容纳图片。现行遮挡规则继续有效，任何更改须另有独立契约审查和精确租约；合法窄边候选不继续制作。历史形制与原尺寸可读性仍是独立门。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及默认身份分配后继契约；作者、独立REFUTE和Git QA分开复核。
````

### fragment-447187c90a68a77a005d93b1070cc36ca6e90a5cf5de6cab6d725328d137f2a0

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/BACKLOG.md` added:8；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/BACKLOG.md` removed:8。

````text
- [x] A139-I: A139已完成[南侧服务带空间审计](D:/Documents/Dev/Jianghu-outputs/qinghe-a139-apron-spatial-audit-20260910/VERDICT.md)及消费者影响核对，拒绝把该带直接改称户外前坪。8,960像素释放区全部与既有室内范围重合，含640像素中央分隔墙；清除屋顶只会露出exterior，不是floor泄漏，但不能据此忽略跨状态空间表意冲突。公共目录分别比对声明范围和扫描实际不透明像素，只改元数据不能通过。本轮不修改公共遮挡、校验器或测试，不推进40像素调整。A138窄边候选及南带备选留作未采用证据；无新PNG、源采用、运行时或Human验收。
- [ ] A113-I: root下一步先明确六扇门默认图的垂直立面投影与俯视室内之间的表意关系：若南带是墙面投影，须证明它不被读作可行走前坪，北入口仍唯一且清楚，两种官署提示位于合理外部构件。冻结一份带准确源坐标和跨状态对照判据的表意方案后独立审查；方案未成立前不重启alpha改动或公共契约放宽。原朝代/地域、历史构件依据与成品材质仍未确定，不以工程可改代替设计成立。
````

### fragment-ccd10b6602757dfce6a6f703537f47747839642b2f019301c6c795e0128b850f

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/EXEC_PLAN.md` added:6；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A139输入为 `14ed8f802345c4cea4cb8a16ca74320948b3ac30` / tree `8549bf690d501914f4c6c83a35d8af540afc7f26`，继续复用现有隔离分支与Draft PR #87。
- A139空间与消费者处置: A139已完成[南侧服务带空间审计](D:/Documents/Dev/Jianghu-outputs/qinghe-a139-apron-spatial-audit-20260910/VERDICT.md)及消费者影响核对，拒绝把该带直接改称户外前坪。8,960像素释放区全部与既有室内范围重合，含640像素中央分隔墙；清除屋顶只会露出exterior，不是floor泄漏，但不能据此忽略跨状态空间表意冲突。公共目录分别比对声明范围和扫描实际不透明像素，只改元数据不能通过。本轮不修改公共遮挡、校验器或测试，不推进40像素调整。A138窄边候选及南带备选留作未采用证据；无新PNG、源采用、运行时或Human验收。
````

### fragment-8b5ce55eae4a35e8a2832a81fcf0850a8fc3620c64ad4eba3f8980db8654131c

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/EXEC_PLAN.md` added:9；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步先明确六扇门默认图的垂直立面投影与俯视室内之间的表意关系：若南带是墙面投影，须证明它不被读作可行走前坪，北入口仍唯一且清楚，两种官署提示位于合理外部构件。冻结一份带准确源坐标和跨状态对照判据的表意方案后独立审查；方案未成立前不重启alpha改动或公共契约放宽。原朝代/地域、历史构件依据与成品材质仍未确定，不以工程可改代替设计成立。
````

### fragment-bac2b3ebfb8e31681f251008522c0e8cfaa50c0bf9556b24799f2ad4f3ede8da

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/EXEC_PLAN.md` added:12；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A139更新五份现有入口，记录户外前坪拒绝与消费者双重校验，把下一步移至跨状态空间表意，停止无依据的遮挡放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-e7cc839f835ede999fe02175f7cf7e801814e5aad92826cf1f7ce140eaff28e4

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A139已核对服务带的空间与公共契约影响，拒绝直接改成户外前坪；下一步先审立面投影与室内之间的表意关系。现行遮挡与连接器规则保持，未授权制作。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-b39d501e9a59e9b1d3397e5ab1246f2cda1edb30db4d9478df9e4f06dcfac85a

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:21。

````text
- [ ] 先审服务带备选的公共CONTRACT、校验器及测试影响；不得默认执行40像素调整或放宽通用门。
````

### fragment-bbd5b6661c0d2b27c70eda7fdc534d4bb5003128840aaf75e9fef7d8757e2f51

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:21。

````text
- [x] A139已核对服务带的室内重合及公共校验两处约束；户外前坪方案拒绝，不执行40像素调整。
- [ ] 先审立面投影、唯一北入口与跨状态空间表意，成立后才另审精确修改域；不放宽通用门。
````

### fragment-a694f5a5ba4ac233ca9e70c174e0594215e0814d218aa5743497f591bb57916d

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 户外前坪备选拒绝，立面投影表意待审（A139）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-cb19890a26eb8b4e99df7c2c9ea2b4a774f87fb45a5706ea67db75519fe77d7f

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `godot/labs/skeleton_lab/STATUS.md` added:17；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A139已完成[南侧服务带空间审计](D:/Documents/Dev/Jianghu-outputs/qinghe-a139-apron-spatial-audit-20260910/VERDICT.md)及消费者影响核对，拒绝把该带直接改称户外前坪。8,960像素释放区全部与既有室内范围重合，含640像素中央分隔墙；清除屋顶只会露出exterior，不是floor泄漏，但不能据此忽略跨状态空间表意冲突。公共目录分别比对声明范围和扫描实际不透明像素，只改元数据不能通过。本轮不修改公共遮挡、校验器或测试，不推进40像素调整。A138窄边候选及南带备选留作未采用证据；无新PNG、源采用、运行时或Human验收。
````

### fragment-8a68196bfa2e67c9a50e28006a84102782016bdd004d8b669ffbc2f3bcb7a990

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步先明确六扇门默认图的垂直立面投影与俯视室内之间的表意关系：若南带是墙面投影，须证明它不被读作可行走前坪，北入口仍唯一且清楚，两种官署提示位于合理外部构件。冻结一份带准确源坐标和跨状态对照判据的表意方案后独立审查；方案未成立前不重启alpha改动或公共契约放宽。原朝代/地域、历史构件依据与成品材质仍未确定，不以工程可改代替设计成立。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-75791096aba76df4178378740d8b10564d2833a375de940fd6547e03748b7cab

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
本节只规定职责分配要求，不证明方案可行。A138窄边制作不放行；A139因南带与室内隔断等重合，拒绝将其直接解释为户外前坪。现行中央遮挡与连接器规则继续有效。垂直墙面投影是另一种尚未审定的表意方案，不能与户外前坪混用；先审跨状态空间关系，再讨论任何精确alpha范围。历史形制、连接器完整组合与成品可读性仍未通过。
````

### fragment-84fa9deaec45259830919093e90f18731f59f6df4cb9b97044893aa13a41d5e5

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `godot/labs/skeleton_lab/STATUS.md` added:3；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A139已拒绝直接户外前坪备选；立面投影表意待审，公共遮挡不变，没有源采用或运行时改动。
````

### fragment-587427ebd84db5a8dbf568088c703dda4a1fd18cd280b71ab9cb6054c9aecb54

来源：`d0e77cab1802d70a492373aebdd9ddcfa0a4766d` `godot/labs/skeleton_lab/STATUS.md` added:21；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步先明确六扇门默认图的垂直立面投影与俯视室内之间的表意关系：若南带是墙面投影，须证明它不被读作可行走前坪，北入口仍唯一且清楚，两种官署提示位于合理外部构件。冻结一份带准确源坐标和跨状态对照判据的表意方案后独立审查；方案未成立前不重启alpha改动或公共契约放宽。原朝代/地域、历史构件依据与成品材质仍未确定，不以工程可改代替设计成立。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及默认身份分配后继契约；作者、独立REFUTE和Git QA分开复核。
````

### fragment-1e65f515df846cd35627e451bd323227d11125eaf83a8250ae96614acc8ddbe0

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/BACKLOG.md` added:8；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/BACKLOG.md` removed:8。

````text
- [x] A140-R: A140已制作并查看[三栏坐标示意](D:/Documents/Dev/Jianghu-outputs/qinghe-a140-integration-20260910/projection_schematic_review.png)，对照默认遮盖图、进入后一楼及一种不适配当前画布的高度投影。采用的仅是有限形体研究表意：roof图层可承载屋顶顶面与竖直南墙，墙上放两种不同提示；全部原alpha、北入口与一楼几何保持。屋顶深度按21/26示意缩短，南墙占y192..232的40像素；这不是统一物理相机或户外前坪。36×28器具架与44×28无字板仅为待验证框。新增1份SVG及1张工程查看PNG，没有源资产修改、精细材质、运行时或Human验收；A138/A139拒绝记录保留。
- [ ] A113-I: root下一步为这一有限、非等距表意研究冻结一次可执行形体配方：精确RGB允许域、固定边框、坡面边界归属、墙面与两提示的有序操作、现有调色板及同位置人物对照。全部alpha与机械几何不变，不借用A135掩码自动授权；独立范围复核后才单次生成研究图。原尺寸分别判定屋顶/墙面、两种提示、唯一北入口与人物遮挡；失败不得靠碰撞改动掩饰。此研究例外不授予历史形制、成品材质或源采用。
````

### fragment-b7ef90b2ceea7ade837248cad7bbcd5c9a41f45e117e72b5acda8e12cae62250

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/EXEC_PLAN.md` added:6；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A140输入为 `d0e77cab1802d70a492373aebdd9ddcfa0a4766d` / tree `41dae6e08a3e9eb7e6d854b91db82f5889be176f`，继续复用现有隔离分支与Draft PR #87。
- A140示意与研究职责后继: A140已制作并查看[三栏坐标示意](D:/Documents/Dev/Jianghu-outputs/qinghe-a140-integration-20260910/projection_schematic_review.png)，对照默认遮盖图、进入后一楼及一种不适配当前画布的高度投影。采用的仅是有限形体研究表意：roof图层可承载屋顶顶面与竖直南墙，墙上放两种不同提示；全部原alpha、北入口与一楼几何保持。屋顶深度按21/26示意缩短，南墙占y192..232的40像素；这不是统一物理相机或户外前坪。36×28器具架与44×28无字板仅为待验证框。新增1份SVG及1张工程查看PNG，没有源资产修改、精细材质、运行时或Human验收；A138/A139拒绝记录保留。
````

### fragment-ec434bbbc8b67b604055067257faa8511bd05aee167b2431533f377b1088247f

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/EXEC_PLAN.md` added:9；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步为这一有限、非等距表意研究冻结一次可执行形体配方：精确RGB允许域、固定边框、坡面边界归属、墙面与两提示的有序操作、现有调色板及同位置人物对照。全部alpha与机械几何不变，不借用A135掩码自动授权；独立范围复核后才单次生成研究图。原尺寸分别判定屋顶/墙面、两种提示、唯一北入口与人物遮挡；失败不得靠碰撞改动掩饰。此研究例外不授予历史形制、成品材质或源采用。
````

### fragment-0b04f4ffb1aa0e9be47c4327574c1bf47c08f531c5033db1131597a6a6fccbc7

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/EXEC_PLAN.md` added:12；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A140更新五份现有入口，在原来源职责表明确有限研究后继，记录实际工程示意并把下一步移至精确配方；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-90e8a4b1e1d4c8e22181dcd07497572c8506da1035c7a4df05065d91eee439f2

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A140已制作并查看默认遮盖图与一楼对照示意；有限研究允许明确竖直墙面承载提示，保持原alpha及公共遮挡。下一步冻结并独立复核形体配方，不作成品验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-12ebb31c60e56e376c356c0af920658e18a9f53c50928cc55fe54f18cfba2c72

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:22。

````text
- [ ] 先审立面投影、唯一北入口与跨状态空间表意，成立后才另审精确修改域；不放宽通用门。
````

### fragment-6c518663af1f1641850616721a55ab20acc072b3c8ea679303478a553514c7b8

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:22。

````text
- [x] A140已明确有限非等距表意并查看SVG的工程栅格图；原alpha和一楼网格不变，成品、入口及人物遮挡尚未验证。
- [ ] 精确冻结RGB域、边界、颜色及有序形体操作，独立审查后才单次研究；不放宽通用门。
````

### fragment-510ebb2836ecac75e325aede3a302e73ccd16fb3ece9d52ca7e800b48b5d100e

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 默认遮盖图表意进入有限研究，原透明度保持（A140）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-713de40b094920bf78d03d2ab9fdb11b52fa5e40bcd4623abd36cdf971fa34af

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `godot/labs/skeleton_lab/STATUS.md` added:17；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`4c382615302f69fd0aee88c6f52e83df442ab10c` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A140已制作并查看[三栏坐标示意](D:/Documents/Dev/Jianghu-outputs/qinghe-a140-integration-20260910/projection_schematic_review.png)，对照默认遮盖图、进入后一楼及一种不适配当前画布的高度投影。采用的仅是有限形体研究表意：roof图层可承载屋顶顶面与竖直南墙，墙上放两种不同提示；全部原alpha、北入口与一楼几何保持。屋顶深度按21/26示意缩短，南墙占y192..232的40像素；这不是统一物理相机或户外前坪。36×28器具架与44×28无字板仅为待验证框。新增1份SVG及1张工程查看PNG，没有源资产修改、精细材质、运行时或Human验收；A138/A139拒绝记录保留。
````

### fragment-7065f5e04f6376dea0f7978b85875f5dda36fa5de838927833f1daeee6b47ea5

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步为这一有限、非等距表意研究冻结一次可执行形体配方：精确RGB允许域、固定边框、坡面边界归属、墙面与两提示的有序操作、现有调色板及同位置人物对照。全部alpha与机械几何不变，不借用A135掩码自动授权；独立范围复核后才单次生成研究图。原尺寸分别判定屋顶/墙面、两种提示、唯一北入口与人物遮挡；失败不得靠碰撞改动掩饰。此研究例外不授予历史形制、成品材质或源采用。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-72e6c0ad37931ad47a31c0c8dfa77939366b1be4aa9d10aa702ede64d49aaeca

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:29。

````text
| roof | 连贯屋脊、坡面与檐口，统一俯视体量；遮住室内 | 把门脸、案板、站岗家具画在屋面；挖透明窗露出下层室内 |
| exterior | 围绕真实北入口的克制、成对守卫式构图；外置空值守/执勤器具架和无字告示板两种不同提示 | 两根相同柱子算两种提示；真实守卫NPC、可读招牌或徽标替代建筑识别；仅用颜色区分官署 |
````

### fragment-7a72406d72489956f620e40476326f9bf22f26940c81dc9864f78f4cd6040ffc

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:29；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:29。

````text
| roof（A140有限研究后继） | 默认建筑遮盖图：屋顶顶面＋明确竖直南墙；两种提示仅挂在墙面，遮住室内 | 在屋顶坡面画门脸或家具；把墙当步行前坪；挖透明窗 |
| exterior（A140有限研究后继） | 保留真实北入口周边与连接器关系；默认合成中的两种官署提示由遮盖图南墙承载 | 两根相同柱子算两种提示；真实守卫NPC、可读招牌或徽标替代建筑识别；仅用颜色区分官署 |
````

### fragment-5524058662b86ea7bb2fe4ae0b4edd6aa6b79024b9315e6b4ef1d9867f1fc399

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。下一步只冻结有限配方并独立复核，没有直接源制作或采用许可。
````

### fragment-e6a90b122a237e3a3106df13e47b3ddc1266e14764eacbdcea043c60c793963b

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `godot/labs/skeleton_lab/STATUS.md` added:3；`4c382615302f69fd0aee88c6f52e83df442ab10c` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A140已明确默认遮盖图的有限研究表意并查看工程示意；公共遮挡不变，没有源采用或运行时改动。
````

### fragment-89b1d1e56dd46cdb39e495a807a152521de9101885c2cc4c6be900abcd2f3673

来源：`d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` `godot/labs/skeleton_lab/STATUS.md` added:21；`4c382615302f69fd0aee88c6f52e83df442ab10c` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步为这一有限、非等距表意研究冻结一次可执行形体配方：精确RGB允许域、固定边框、坡面边界归属、墙面与两提示的有序操作、现有调色板及同位置人物对照。全部alpha与机械几何不变，不借用A135掩码自动授权；独立范围复核后才单次生成研究图。原尺寸分别判定屋顶/墙面、两种提示、唯一北入口与人物遮挡；失败不得靠碰撞改动掩饰。此研究例外不授予历史形制、成品材质或源采用。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及默认身份分配后继契约；作者、独立REFUTE和Git QA分开复核。
````

### fragment-e6e663b80a616b16d80fb9aa24d21d289a021c030fd19c6c4a627213ef9698d4

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/BACKLOG.md` added:8；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/BACKLOG.md` removed:8。

````text
- [x] A141-F: A141已完成176项有限RGB操作及[原尺寸形体研究](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-cover-form-study-20260910/comparison_study.png)，并经独立技术与实际视觉复核。允许域43,200像素，实际改变37,339，固定26,432 RGBA像素及全部alpha保持；原A45代码复演匹配A46后再执行配方。屋顶坡面与竖直南墙读法改善；右侧无字板可辨，左侧仍像三挂钩小牌，执勤器具架身份未建立。守卫式北入口及接近墙面的角色遮挡未验证。新增3张PNG为单一研究源图及原图/研究静态对照；仅采用屋顶与墙面形体改善的研究结论，不作历史形制、精细材质、完整身份、源采用、运行时或Human验收。
- [ ] A113-I: root下一步先核对真实北入口连接器的已有来源、组合规则与缺失项，再为左侧器具架轮廓提出单独、可追溯的有限后继范围；保留已改善的屋顶/墙面和右侧板，不重做整屋。须冻结确切输入、RGB域与操作，经独立审查后才另行生成比较；完整入口和接近墙面的角色遮挡各自补证，不能以侧站人物替代。全部alpha与公共几何保持，顶部旧黄铜短边仍未解决；历史适用性与成品材质门不放宽。
````

### fragment-47fbefa99583235737a21e803460bbd827d6215d8ba1e16f381b098694dde5bb

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/EXEC_PLAN.md` added:6；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A141输入为 `d5d9410aa893ee9e11b425d314ac1d79c1ed17d9` / tree `99cbae6a4ad6bff87aaf1b4dfa082697ae104e14`，继续复用现有隔离分支与Draft PR #87。
- A141形体研究处置: A141已完成176项有限RGB操作及[原尺寸形体研究](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-cover-form-study-20260910/comparison_study.png)，并经独立技术与实际视觉复核。允许域43,200像素，实际改变37,339，固定26,432 RGBA像素及全部alpha保持；原A45代码复演匹配A46后再执行配方。屋顶坡面与竖直南墙读法改善；右侧无字板可辨，左侧仍像三挂钩小牌，执勤器具架身份未建立。守卫式北入口及接近墙面的角色遮挡未验证。新增3张PNG为单一研究源图及原图/研究静态对照；仅采用屋顶与墙面形体改善的研究结论，不作历史形制、精细材质、完整身份、源采用、运行时或Human验收。
````

### fragment-8db75cd05a16712784f0b2b39cbede5069503be4ad84d2b340b7139092b66062

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/EXEC_PLAN.md` added:9；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步先核对真实北入口连接器的已有来源、组合规则与缺失项，再为左侧器具架轮廓提出单独、可追溯的有限后继范围；保留已改善的屋顶/墙面和右侧板，不重做整屋。须冻结确切输入、RGB域与操作，经独立审查后才另行生成比较；完整入口和接近墙面的角色遮挡各自补证，不能以侧站人物替代。全部alpha与公共几何保持，顶部旧黄铜短边仍未解决；历史适用性与成品材质门不放宽。
````

### fragment-ffac73e71e70aa7f27615b8228f078af20ac9a96fe7cd38ff4b2f053962dca00

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/EXEC_PLAN.md` added:12；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A141更新五份现有入口及来源职责段，消除仍待配方/渲染的旧指令，分别记录技术、形体改善和身份缺口；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-9bb986a7dcb3596826d182633f99ff121e5e0b9d4fced9c91d75d6e930c11309

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A141单次形体研究已通过技术检查并实际查看：屋顶/墙面读法改善，左侧器具架与守卫式北入口仍未通过；右侧无字板可辨。保持原alpha及公共遮挡，下一步核对真实连接器并另审左侧轮廓，不作成品验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-0334feaff58316d8b9ac5357af7a2353a1ff5ed6b846b1015197f8d97cacfeec

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:23。

````text
- [ ] 精确冻结RGB域、边界、颜色及有序形体操作，独立审查后才单次研究；不放宽通用门。
````

### fragment-06e2f9bf6285f02418d03f4494046c9c33717a8f60086d99fdd8908662524e74

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:23。

````text
- [x] A141已冻结并独立复核176项操作，单次生成研究源图及静态比较；固定RGBA与全部alpha通过，屋顶/墙面读法改善。
- [ ] 核对真实北入口连接器并另审左侧器具架轮廓；完整身份、近墙角色遮挡与顶部旧黄铜边仍有缺口。
````

### fragment-b37e94f6283c0575a2f859e140f35e0f91a027d9bdf466a651500b73bffb881a

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 屋顶与墙面读法改善，完整身份仍未通过（A141）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-28cc49b4d6283e21d69e622d88831d959508039c1174912cbc379ebd9af19c34

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`4c382615302f69fd0aee88c6f52e83df442ab10c` `godot/labs/skeleton_lab/STATUS.md` added:17；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A141已完成176项有限RGB操作及[原尺寸形体研究](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-cover-form-study-20260910/comparison_study.png)，并经独立技术与实际视觉复核。允许域43,200像素，实际改变37,339，固定26,432 RGBA像素及全部alpha保持；原A45代码复演匹配A46后再执行配方。屋顶坡面与竖直南墙读法改善；右侧无字板可辨，左侧仍像三挂钩小牌，执勤器具架身份未建立。守卫式北入口及接近墙面的角色遮挡未验证。新增3张PNG为单一研究源图及原图/研究静态对照；仅采用屋顶与墙面形体改善的研究结论，不作历史形制、精细材质、完整身份、源采用、运行时或Human验收。
````

### fragment-7fadde2e9e1bf008fb78cebd9a204c77821e9ef39b4598d0dad4848db183a672

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步先核对真实北入口连接器的已有来源、组合规则与缺失项，再为左侧器具架轮廓提出单独、可追溯的有限后继范围；保留已改善的屋顶/墙面和右侧板，不重做整屋。须冻结确切输入、RGB域与操作，经独立审查后才另行生成比较；完整入口和接近墙面的角色遮挡各自补证，不能以侧站人物替代。全部alpha与公共几何保持，顶部旧黄铜短边仍未解决；历史适用性与成品材质门不放宽。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-fa625d9e8392422179c2dda73394ecdc716dc82f63f000711863f4ef591d5353

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。实际查看结论见[A141独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)；下一步核对真实连接器并另审器具架轮廓，不扩大原租约。
````

### fragment-597d13aad68b3f0e8c5dfbdca6393735eb3bd742032c2ff7cb50ba77ae2fff41

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `godot/labs/skeleton_lab/STATUS.md` added:3；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A141形体研究已复核：屋顶/墙面读法改善，完整身份未通过；公共遮挡不变，没有源采用或运行时改动。
````

### fragment-8ed6a25e3a2b742748ebd1448c34ac628e065d70a163c5664789d6c4da663ea7

来源：`4c382615302f69fd0aee88c6f52e83df442ab10c` `godot/labs/skeleton_lab/STATUS.md` added:21；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步先核对真实北入口连接器的已有来源、组合规则与缺失项，再为左侧器具架轮廓提出单独、可追溯的有限后继范围；保留已改善的屋顶/墙面和右侧板，不重做整屋。须冻结确切输入、RGB域与操作，经独立审查后才另行生成比较；完整入口和接近墙面的角色遮挡各自补证，不能以侧站人物替代。全部alpha与公共几何保持，顶部旧黄铜短边仍未解决；历史适用性与成品材质门不放宽。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git、真实入口来源核对及左侧器具架后继范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-881b2c27036abb8040eac610ba23e358b15ec9772ffb2dd4b049306e496c9ffd

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/BACKLOG.md` added:8；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/BACKLOG.md` removed:8。

````text
- [x] A142-N: A142已定位A48 R2既有北门连接器，核对49个来源成员并查看旧内外组合；旧北向外观视觉HOLD保留。另经范围审查，将其cell2区域[40,8,16,16]精确插入A141对照的[304,60]，完成[一张原尺寸比较](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-connector-comparison-20260910/connector_comparison.png)。仅256像素改变，外围230,144像素保持，原生代码复演、单次操作与独立技术检查通过。实际查看仍像屋顶上方的小石块/烟囱，北入口可读性HOLD；A141屋顶/墙面改善保持，左侧器具架身份仍未建立。A48是未接入的A38.2独立扩展源；当前50/57的A71通用门及旧运行时图集是不同路线，茶棚嵌门例外不适用于六扇门。本轮没有源像素改画、源采用或运行时改动，历史适用性、精细材质与Human验收不连带通过。
- [ ] A113-I: root下一步核对真实布局中北侧道路、可达格与入口邻接关系，冻结一份以当前坐标为依据的街面接近与北门表意范围，独立复核后再安排比较；不继续无依据地迭代16×16连接器。保留A141屋顶/墙面和右侧板，原alpha、门位与公共几何不变。左侧器具架轮廓、顶部旧黄铜边及近墙人物遮挡继续单独待审；没有入口和街面关系的静态侧站人物不能替代这些证据，也不授予完整目录或运行时接入。
````

### fragment-71a930bcadfefa21a4ea37cf12e08b12c32a86326d81ab1e1118eb83a17e56b3

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/EXEC_PLAN.md` added:6；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A142输入为 `4c382615302f69fd0aee88c6f52e83df442ab10c` / tree `a9c3e708b7ab92868e8fde40d43bc03d438b8c74`，继续复用现有隔离分支与Draft PR #87。
- A142北入口来源与组合处置: A142已定位A48 R2既有北门连接器，核对49个来源成员并查看旧内外组合；旧北向外观视觉HOLD保留。另经范围审查，将其cell2区域[40,8,16,16]精确插入A141对照的[304,60]，完成[一张原尺寸比较](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-connector-comparison-20260910/connector_comparison.png)。仅256像素改变，外围230,144像素保持，原生代码复演、单次操作与独立技术检查通过。实际查看仍像屋顶上方的小石块/烟囱，北入口可读性HOLD；A141屋顶/墙面改善保持，左侧器具架身份仍未建立。A48是未接入的A38.2独立扩展源；当前50/57的A71通用门及旧运行时图集是不同路线，茶棚嵌门例外不适用于六扇门。本轮没有源像素改画、源采用或运行时改动，历史适用性、精细材质与Human验收不连带通过。
````

### fragment-42f906dad0c8998cdee4d682e321e55a1f2357b1d5d821e96e22bc13bbcd312d

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/EXEC_PLAN.md` added:9；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步核对真实布局中北侧道路、可达格与入口邻接关系，冻结一份以当前坐标为依据的街面接近与北门表意范围，独立复核后再安排比较；不继续无依据地迭代16×16连接器。保留A141屋顶/墙面和右侧板，原alpha、门位与公共几何不变。左侧器具架轮廓、顶部旧黄铜边及近墙人物遮挡继续单独待审；没有入口和街面关系的静态侧站人物不能替代这些证据，也不授予完整目录或运行时接入。
````

### fragment-ab04f5baacb4ca5a243ddc92c817ec579d4d1055198e48c7d7a01fe63fb32f35

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/EXEC_PLAN.md` added:12；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A142更新五份现有入口及来源职责段，把待定位连接器改为已核对来源与组合HOLD，区分独立扩展源、通用门及实际运行时路线；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-42fac1b2704b124dc612bf0c96bc2e5dbc2fbf4824735e3e03961ab36235dbc7

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A142已定位A48 R2北门并完成一次原尺寸组合；技术通过，门仍像屋顶附属物，入口可读性HOLD。A141屋顶/墙面改善和右侧板保持，左侧器具架仍未通过；下一步核对真实北侧街面接近关系，不作成品验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-f6a6501d913fd18996853a1dc1c199de2d2cb50c7e90c4b6ccb39ebaef16a9a8

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:24。

````text
- [ ] 核对真实北入口连接器并另审左侧器具架轮廓；完整身份、近墙角色遮挡与顶部旧黄铜边仍有缺口。
````

### fragment-8accad1757872c0f8188b3f70ed3c31c5af7dad33fa8fc14eddd7d8aa9c50cc1

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:24。

````text
- [x] A142已定位既有A48 R2北门并独立复核一次精确组合；只变256像素，入口可读性仍HOLD，独立扩展源不等于当前目录绑定。
- [ ] 核对真实北侧道路/可达格与街面接近构图；器具架轮廓、完整身份、近墙角色遮挡及顶部旧黄铜边仍有缺口。
````

### fragment-c7a0862902e1bab67922239f552e7019ba6c2594c890611b4d262a1bf599c326

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 北门来源已定位，精确组合仍有入口读法缺口（A142）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-23333137cd4efeac883b6d9c2b14f66486a698089a3558673957ad83a4fc1ca7

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `godot/labs/skeleton_lab/STATUS.md` added:17；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A142已定位A48 R2既有北门连接器，核对49个来源成员并查看旧内外组合；旧北向外观视觉HOLD保留。另经范围审查，将其cell2区域[40,8,16,16]精确插入A141对照的[304,60]，完成[一张原尺寸比较](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-connector-comparison-20260910/connector_comparison.png)。仅256像素改变，外围230,144像素保持，原生代码复演、单次操作与独立技术检查通过。实际查看仍像屋顶上方的小石块/烟囱，北入口可读性HOLD；A141屋顶/墙面改善保持，左侧器具架身份仍未建立。A48是未接入的A38.2独立扩展源；当前50/57的A71通用门及旧运行时图集是不同路线，茶棚嵌门例外不适用于六扇门。本轮没有源像素改画、源采用或运行时改动，历史适用性、精细材质与Human验收不连带通过。
````

### fragment-f351908ac4585dbd846e2d75fb7f519a5b579b9d97bacb74664a97d568f6c5b3

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步核对真实布局中北侧道路、可达格与入口邻接关系，冻结一份以当前坐标为依据的街面接近与北门表意范围，独立复核后再安排比较；不继续无依据地迭代16×16连接器。保留A141屋顶/墙面和右侧板，原alpha、门位与公共几何不变。左侧器具架轮廓、顶部旧黄铜边及近墙人物遮挡继续单独待审；没有入口和街面关系的静态侧站人物不能替代这些证据，也不授予完整目录或运行时接入。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-e2345f39a1b1c777e208eae2d801dd67ddda298866ebdc70f9ba7d7fc7a23f55

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:38。

````text
布局前先从固定原图计算 `exterior alpha=255 AND roof alpha=0` 的实际可见域，分别报告北/侧/南边缘与每种提示的可见部分。潜在外框空间不等于当前可见像素，计数不等于可读性。默认完整连接器缺失时，仅能审外观和屋顶及提示可见性；最终入口合成仍NOT_RUN，不用手绘替代连接器。
````

### fragment-9ac2bc52d07bbe0a2e4d98d555ac69b3bced807e9fc9f3448b66c1716756c4d1

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:38。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第56行；UTF-8 SHA256 `9ac2bc52d07bbe0a2e4d98d555ac69b3bced807e9fc9f3448b66c1716756c4d1`。

### fragment-3e5fa6082e8a1f71d212a31846cd254c2a30832682e012518d887a237dd96c8e

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)；下一步核对真实北侧街面接近关系，不扩大旧像素租约或反复重画连接器。
````

### fragment-d2320f88c618124fe0716b0b36c5747f8cb2f9533ecbd76bfeb34221897a8b99

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `godot/labs/skeleton_lab/STATUS.md` added:3；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A142已定位北门来源并复核一次精确组合，入口读法仍HOLD；公共遮挡不变，没有源采用或运行时改动。
````

### fragment-d2d36cb16bbfc540052f32dd8a33363ad89c94ed692627f07da1fc53be79987f

来源：`fbd3f0e1baec921424f472ed4cb2672b66876b6a` `godot/labs/skeleton_lab/STATUS.md` added:21；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步核对真实布局中北侧道路、可达格与入口邻接关系，冻结一份以当前坐标为依据的街面接近与北门表意范围，独立复核后再安排比较；不继续无依据地迭代16×16连接器。保留A141屋顶/墙面和右侧板，原alpha、门位与公共几何不变。左侧器具架轮廓、顶部旧黄铜边及近墙人物遮挡继续单独待审；没有入口和街面关系的静态侧站人物不能替代这些证据，也不授予完整目录或运行时接入。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git、真实北侧街面接近关系核对及后继范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-0684c93547a6872f050e3321cc1f014a0c938b3997698a6770bc5e6c503fe77a

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `ROADMAP.md` removed:3。

````text
> 覆盖式更新（每次阶段性 review 时重写），不留历史——历史看 git。任务级拆解在 docs/BACKLOG.md，
> 可直接执行的棒级计划在 docs/EXEC_PLAN.md。上次维护：**2026-08-06（Round 10，R10-14 收口）**。
> 本页只认本节与「Round 10」为当前路线；下方旧 A–F 与设计纪律保留作迁移期历史证据，**不得用于派棒**。
````

### fragment-49a0a3195d85ceaac78acf0dad6c86af8dcd2d00fd5937cfadbe336489e5e697

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `ROADMAP.md` added:3。

````text
> 当前入口校正：2026-09-10。执行以[EXEC_PLAN顶部](docs/EXEC_PLAN.md)和[BACKLOG](docs/BACKLOG.md)为准；产品范围服从[PROJECT_CHARTER](PROJECT_CHARTER.md)、[ADR-0015](docs/adr/0015-qinghe-town-submap-sandbox-spine.md)与[ADR-0016](docs/adr/0016-spatial-battle-living-visual-standard.md)。
> 以下保留2026-08-06的路线与实测历史，不是当前实现或验收事实，不用于派棒。ADR-0007的清河macro-only前置条件已由ADR-0015在唯一清河子地图范围内取代；旧数字不表示当前测试结果。
````

### fragment-f667bda793b273a7c5efcb787e34f2549a7e34d2b85760c2f3f0d83e0cd85ced

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `ROADMAP.md` removed:7。

````text
## 现状（2026-08-06）
````

### fragment-ff9c3bf9f897a9fdcdf5e1d77db1b3508f4cd912fe5f34457ee4806e46060508

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `ROADMAP.md` added:6。

原文已完整保留于 `ROADMAP.md` 第6行；UTF-8 SHA256 `ff9c3bf9f897a9fdcdf5e1d77db1b3508f4cd912fe5f34457ee4806e46060508`。

### fragment-60ee70fb1c7b2232ef430a4fe9ccc22cb3056071119da0b86d7b47bc9dd7d39b

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `ROADMAP.md` removed:60。

````text
[`docs/EXEC_PLAN.md` Round 10](docs/EXEC_PLAN.md#round-10-执行面2026-08-05当前唯一派棒权威)。
````

### fragment-a9613584cd572f9df5f34dec46bdca4b63a8cc6fff7d99e5e956cda8c7caaff9

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `ROADMAP.md` added:59。

原文已完整保留于 `ROADMAP.md` 第59行；UTF-8 SHA256 `a9613584cd572f9df5f34dec46bdca4b63a8cc6fff7d99e5e956cda8c7caaff9`。

### fragment-79d678ce30bf45792a4d85a052dfd8d0cffd9163074ea208a631a2f45a547831

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/BACKLOG.md` added:8；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/BACKLOG.md` removed:8。

````text
- [x] A143-A: A143已核对真实布局：北侧支路[74,31,3,5]接门格(75,36)，门外落点(75,35)；静态图模型验证道路与可达格连通，不是Godot运行或移动证据。按世界裁框[896,400,640,448]完成[一张1:1街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-approach-comparison-20260910/approach_comparison.png)：1,120个既有地块、两层原建筑和一次北门连接器，无人物、文字或缩放。独立技术与原尺寸查看确认道路接近关系更清楚；小石块仍接黄铜横条与连续屋面，北入口读法HOLD，完整官署身份未建立。640×448是静态研究总览，不是640×360游戏视口。A141形体改善保持，A71/A48/A141混合来源未获整包准入；没有源像素改画、源采用、运行时或Human验收。
- [ ] A113-I: root下一步针对北门小石块、旧黄铜横条与屋檐的衔接另审有限表意修订：先冻结精确描绘域、来源职责、RGB/alpha边界与反例，再讨论一次制作。已核对的道路和门外落点保持，不重画街道或反复修改16×16连接器；门格、碰撞、中央遮挡及旧封存不变，不能自动解除既有alpha保护。左侧器具架、近墙人物遮挡、历史形制与精细材质继续独立待审；完整目录、运行时和Human门保持。
````

### fragment-db6c0a7ec0b5c414c476f7b636310e964e1dd342cd61ac3af8436f4e647dd4cd

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/EXEC_PLAN.md` added:6；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A143输入为 `fbd3f0e1baec921424f472ed4cb2672b66876b6a` / tree `910d737cb274e1f8135d3c7ce14897f1513e4f87`，继续复用现有隔离分支与Draft PR #87。
- A143真实支路与街面比较: A143已核对真实布局：北侧支路[74,31,3,5]接门格(75,36)，门外落点(75,35)；静态图模型验证道路与可达格连通，不是Godot运行或移动证据。按世界裁框[896,400,640,448]完成[一张1:1街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-approach-comparison-20260910/approach_comparison.png)：1,120个既有地块、两层原建筑和一次北门连接器，无人物、文字或缩放。独立技术与原尺寸查看确认道路接近关系更清楚；小石块仍接黄铜横条与连续屋面，北入口读法HOLD，完整官署身份未建立。640×448是静态研究总览，不是640×360游戏视口。A141形体改善保持，A71/A48/A141混合来源未获整包准入；没有源像素改画、源采用、运行时或Human验收。
````

### fragment-14036e06e39b6493fe43ed41f2c37d50edbb0469d72f46a36dac73082e0a198a

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/EXEC_PLAN.md` added:9；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步针对北门小石块、旧黄铜横条与屋檐的衔接另审有限表意修订：先冻结精确描绘域、来源职责、RGB/alpha边界与反例，再讨论一次制作。已核对的道路和门外落点保持，不重画街道或反复修改16×16连接器；门格、碰撞、中央遮挡及旧封存不变，不能自动解除既有alpha保护。左侧器具架、近墙人物遮挡、历史形制与精细材质继续独立待审；完整目录、运行时和Human门保持。
````

### fragment-cd538699d61d8b8fc8a991d5b67835f77db72c0103af649a09adb08821b5e145

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/EXEC_PLAN.md` added:12；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A143更新两份美术手册与三份进度入口，关闭道路定位待办并记录街面比较结论；另为ROADMAP顶部补当前权威入口及历史标记，保留旧正文；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-705ba95c7e546143b648edaf13c19a53063d57a7828584c93f76fc0e17bc3e8a

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；下一步另审北门与屋檐的描绘边界，不作成品或游戏验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-babcb661a44763f91210f72c28af63424fb5640aba8ff43f6d0b360cecfbb05e

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:25。

````text
- [ ] 核对真实北侧道路/可达格与街面接近构图；器具架轮廓、完整身份、近墙角色遮挡及顶部旧黄铜边仍有缺口。
````

### fragment-91256193036d7415ca2ba6fb3835683c346ef297ebe0480039c81204d319f0e8

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:25。

````text
- [x] A143已核对[74,31,3,5]支路与(75,36)门格，完成静态1:1街面总览及独立审查；道路关系更清楚，入口仍HOLD。
- [ ] 另审北门小石块、黄铜条与屋檐衔接的精确描绘域及RGB/alpha边界；器具架、完整身份和人物遮挡继续待审。
````

### fragment-ed5b89c8fc801d7ebb2fb57a4a9d7430f596cc6b437fc3e73ce7b8098863b286

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 真实支路已验证，北门与屋檐衔接仍待解决（A143）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-ddcca85382b00756f56a9dbbb5b2651fd2ea5b65b7d878e7cbbe8cf592497a03

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`324ffbf1e0ec2868001aa313b81f8747396a82f3` `godot/labs/skeleton_lab/STATUS.md` added:17；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`02e3964b96921d4fb00c2a085859747d7253f909` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A143已核对真实布局：北侧支路[74,31,3,5]接门格(75,36)，门外落点(75,35)；静态图模型验证道路与可达格连通，不是Godot运行或移动证据。按世界裁框[896,400,640,448]完成[一张1:1街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-approach-comparison-20260910/approach_comparison.png)：1,120个既有地块、两层原建筑和一次北门连接器，无人物、文字或缩放。独立技术与原尺寸查看确认道路接近关系更清楚；小石块仍接黄铜横条与连续屋面，北入口读法HOLD，完整官署身份未建立。640×448是静态研究总览，不是640×360游戏视口。A141形体改善保持，A71/A48/A141混合来源未获整包准入；没有源像素改画、源采用、运行时或Human验收。
````

### fragment-3585f4a14d293a183e0181412b97a4a3b6431017f82821fc9c48bef50e04d9e6

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步针对北门小石块、旧黄铜横条与屋檐的衔接另审有限表意修订：先冻结精确描绘域、来源职责、RGB/alpha边界与反例，再讨论一次制作。已核对的道路和门外落点保持，不重画街道或反复修改16×16连接器；门格、碰撞、中央遮挡及旧封存不变，不能自动解除既有alpha保护。左侧器具架、近墙人物遮挡、历史形制与精细材质继续独立待审；完整目录、运行时和Human门保持。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-89598e0ddf7a6abfa9994f86dbc23d18e6301470e2665a92ad40fc9e7da81829

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。下一步另审北门/屋檐精确描绘边界，不扩大旧租约或反复重画连接器。
````

### fragment-b3581966682d1fdb772d981c733098155f7f9f596d7ac0b2b22943307db6f2a1

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `godot/labs/skeleton_lab/STATUS.md` added:3；`02e3964b96921d4fb00c2a085859747d7253f909` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A143已验证真实北侧支路并复核街面总览，入口衔接仍HOLD；公共遮挡不变，没有源采用或运行时改动。
````

### fragment-8bfa8c6fc11fe9436d5934c0af936200a2a0dd40d371ff01d85fcafc3a974379

来源：`324ffbf1e0ec2868001aa313b81f8747396a82f3` `godot/labs/skeleton_lab/STATUS.md` added:21；`02e3964b96921d4fb00c2a085859747d7253f909` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步针对北门小石块、旧黄铜横条与屋檐的衔接另审有限表意修订：先冻结精确描绘域、来源职责、RGB/alpha边界与反例，再讨论一次制作。已核对的道路和门外落点保持，不重画街道或反复修改16×16连接器；门格、碰撞、中央遮挡及旧封存不变，不能自动解除既有alpha保护。左侧器具架、近墙人物遮挡、历史形制与精细材质继续独立待审；完整目录、运行时和Human门保持。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及北门与屋檐衔接的精确后继范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-53f5c03345c5a05c62f1c3fb1a52357d41dc8df104b003bc2889b328541874b8

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/BACKLOG.md` added:8；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/BACKLOG.md` removed:8。

````text
- [x] A144-S: A143街面总览仍支持道路接近改善、北入口读法HOLD；它是640×448静态研究，不是运行时视口或移动证据。A144已冻结[北檐入口提案](D:/Documents/Dev/Jianghu-outputs/qinghe-a144-entry-proposal-20260910/PROPOSAL.md)并经[独立范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a144-refute-20260910/SCOPE_REVIEW.json)：仅在A141屋顶[112,24,40,4]与[116,28,24,4]联合256像素内规划RGB修改，69,376外围RGBA及全部alpha保持。去除亮铜横条、浅檐下阴影与两侧窄边使用既有调色角色；A46外观、A48连接器、A71街道和门格不动。通过的只是有限配方规划范围，未实现配方、未制作新PNG，入口视觉仍HOLD。该表意是原创研究假设，不是已确定时代/地域或历史门制；没有源采用、运行时或Human验收。
- [ ] A113-I: root下一步另派有限配方规划，将A144固定顺序、坐标、色值与反例编码后独立复核，再决定单次研究制作。禁止借范围PASS直接渲染，禁止新增视觉参数或扩大256像素域；不得改变透明度、门格、道路或碰撞。若原尺寸仍像封堵、黑色贴片或屋面门脸，停止并另审投影/连接器职责，不能挖透明孔补救。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。
````

### fragment-913deb82ade6655b3502d1190259659a7e6679a49d9df907a2d0a1cab6493353

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/EXEC_PLAN.md` added:6；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A144输入为 `324ffbf1e0ec2868001aa313b81f8747396a82f3` / tree `a753063b87fb496d9fedb5586fea3345208cf103`，继续复用现有隔离分支与Draft PR #87。
- A144北檐后继范围: A143街面总览仍支持道路接近改善、北入口读法HOLD；它是640×448静态研究，不是运行时视口或移动证据。A144已冻结[北檐入口提案](D:/Documents/Dev/Jianghu-outputs/qinghe-a144-entry-proposal-20260910/PROPOSAL.md)并经[独立范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a144-refute-20260910/SCOPE_REVIEW.json)：仅在A141屋顶[112,24,40,4]与[116,28,24,4]联合256像素内规划RGB修改，69,376外围RGBA及全部alpha保持。去除亮铜横条、浅檐下阴影与两侧窄边使用既有调色角色；A46外观、A48连接器、A71街道和门格不动。通过的只是有限配方规划范围，未实现配方、未制作新PNG，入口视觉仍HOLD。该表意是原创研究假设，不是已确定时代/地域或历史门制；没有源采用、运行时或Human验收。
````

### fragment-1ed1a0f1be169e422cab48f2748188f65673bc73dcc1414c1e8593d669918a87

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/EXEC_PLAN.md` added:9；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步另派有限配方规划，将A144固定顺序、坐标、色值与反例编码后独立复核，再决定单次研究制作。禁止借范围PASS直接渲染，禁止新增视觉参数或扩大256像素域；不得改变透明度、门格、道路或碰撞。若原尺寸仍像封堵、黑色贴片或屋面门脸，停止并另审投影/连接器职责，不能挖透明孔补救。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。
````

### fragment-5106a8e3782e34aeaafa6c3e5502e8d17f441201c584e72316ccc01f4d81453f

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/EXEC_PLAN.md` added:12；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A144同步五份进度入口的范围PASS与配方待办；美术手册将A111尚未渲染的描述归为A129历史，补后续A133/A134结果；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-8dba493db6d04c2c790432114f20df99246695103a19556c5e34c1cdfb80ffa9

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A144的256像素RGB后继范围已审，只准有限配方规划；无新PNG，不作成品或游戏验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-93198888f8649bde9a48b1b2e299dc9895cdd7bbc5d047058d208c1acff04a19

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:26。

````text
- [ ] 另审北门小石块、黄铜条与屋檐衔接的精确描绘域及RGB/alpha边界；器具架、完整身份和人物遮挡继续待审。
````

### fragment-6581b278a8c02401dd61c49d0105b5c9c75606971d7ff5a4a5301b06baab1701

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:26。

````text
- [x] A144北檐256像素RGB范围经独立审查；69,376外围RGBA及全部alpha保持，只准配方规划。
- [ ] 固定操作配方与反例须另审，之后才能决定单次制作；入口、器具架、完整身份和人物遮挡仍待实际验证。
````

### fragment-e66f4019f92def068ba22240eae7a60a2a0070e2aacfc9e503507ef109c07389

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 北檐256像素范围已审，配方与入口视觉仍待验证（A144）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-89c86cda981ed83153841395e33b86cf99cfa7a5d656ba9fab62c6f415104fd0

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`02e3964b96921d4fb00c2a085859747d7253f909` `godot/labs/skeleton_lab/STATUS.md` added:17；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A143街面总览仍支持道路接近改善、北入口读法HOLD；它是640×448静态研究，不是运行时视口或移动证据。A144已冻结[北檐入口提案](D:/Documents/Dev/Jianghu-outputs/qinghe-a144-entry-proposal-20260910/PROPOSAL.md)并经[独立范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a144-refute-20260910/SCOPE_REVIEW.json)：仅在A141屋顶[112,24,40,4]与[116,28,24,4]联合256像素内规划RGB修改，69,376外围RGBA及全部alpha保持。去除亮铜横条、浅檐下阴影与两侧窄边使用既有调色角色；A46外观、A48连接器、A71街道和门格不动。通过的只是有限配方规划范围，未实现配方、未制作新PNG，入口视觉仍HOLD。该表意是原创研究假设，不是已确定时代/地域或历史门制；没有源采用、运行时或Human验收。
````

### fragment-57a52a320b66c59c370cf3d6622ca5b23805f9d9e234cc91011515de3d6e66cf

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步另派有限配方规划，将A144固定顺序、坐标、色值与反例编码后独立复核，再决定单次研究制作。禁止借范围PASS直接渲染，禁止新增视觉参数或扩大256像素域；不得改变透明度、门格、道路或碰撞。若原尺寸仍像封堵、黑色贴片或屋面门脸，停止并另审投影/连接器职责，不能挖透明孔补救。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-7bcab410b6ab3f162a333c5ae82edc97d164d52654b29c243d4627895592b8a1

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB后继范围，只准配方规划；旧租约与入口HOLD保持，不反复重画连接器。
````

### fragment-76cfde2fd04a3324ecc204eb2402c9b816cfcf8e6a4790b96b0c0a19901fb5f6

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:69。

````text
A111对照：已重读封存PLAN.md并查看原A46屋顶。A111的108操作明确省略瓦纹，拟议结果尚未渲染，因此只保留形体实验，不能通过精细材质验收。后继规划须另列曲瓦/搭接操作，保留16,664允许域与52,968固定RGBA作为旧范围约束；若触及中央结构、北入口、立面或其他保护区，必须另审范围，不能直接扩大旧掩码。
````

### fragment-e9a60d52032c777799e6f349a94ec019c56ef5856aaae66dea8860140b061b55

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:69。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第89行；UTF-8 SHA256 `e9a60d52032c777799e6f349a94ec019c56ef5856aaae66dea8860140b061b55`。

### fragment-410b652553d5a9b9212e2be0503f71131d3145c263ccddb89b9e546a5666c661

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `godot/labs/skeleton_lab/STATUS.md` added:3；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A144北檐256像素RGB范围已审，只准配方规划；入口衔接仍HOLD，公共遮挡不变，无新PNG、源采用或运行时改动。
````

### fragment-735117b580afa138ea7435a8a3cff9893440b9e9dec8ae645bfd1785fcee4ad2

来源：`02e3964b96921d4fb00c2a085859747d7253f909` `godot/labs/skeleton_lab/STATUS.md` added:21；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步另派有限配方规划，将A144固定顺序、坐标、色值与反例编码后独立复核，再决定单次研究制作。禁止借范围PASS直接渲染，禁止新增视觉参数或扩大256像素域；不得改变透明度、门格、道路或碰撞。若原尺寸仍像封堵、黑色贴片或屋面门脸，停止并另审投影/连接器职责，不能挖透明孔补救。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及A144范围后的有限配方规划派发；作者、独立REFUTE和Git QA分开复核。
````

### fragment-0ff706134c3e054572c64ae5b9b25fe4fc567bd283e473dc4f2b5fdeaa216e28

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/BACKLOG.md` added:8；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/BACKLOG.md` removed:8。

````text
- [x] A145-E: A145已将A144范围编码为六项固定RGB操作，经独立配方审查后单独授权一次诊断研究。[屋顶原尺寸图](D:/Documents/Dev/Jianghu-outputs/qinghe-a145-entry-study-20260910/study_roof.png)与[同一街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a145-entry-study-20260910/approach_comparison.png)完成原生源码重放及独立复核：允许域256像素，实际改变250像素，69,376外围RGBA与全部alpha保持；街面仍为1,120地块、两建筑层及一次原连接器。亮铜横条已消除，但暗槽与石块仍像屋顶边缘的凸块/封堵，北入口读法HOLD；A141屋顶/墙面改善保留，左侧器具架仍未辨明。本轮一份候选、两张静态研究PNG，640×448总览不是运行时视口或移动证据。该表意不是已确定时代/地域或历史门制；无源采用、运行时或Human验收。
- [ ] A113-I: root下一步核对A140状态专用投影、A48北向连接器与门格的表现职责，先明确可见入口应落在哪个面及遮挡关系，再冻结后继范围。A145六操作停止，不继续在256像素域内调色或加深暗槽；道路、门格、碰撞及既有alpha/中央遮挡保持，不挖透明孔补救，也不假定当前约束必然无解。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。
````

### fragment-a3192a27c61a352ed25e0be09ad9406690c02bb78f3093ec76a2c29d51b05aa0

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/EXEC_PLAN.md` added:6；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A145输入为 `02e3964b96921d4fb00c2a085859747d7253f909` / tree `dbe2dd79f600c19986db2c089589c7659b1d1c76`，继续复用现有隔离分支与Draft PR #87。
- A145北檐配方与单次研究: A145已将A144范围编码为六项固定RGB操作，经独立配方审查后单独授权一次诊断研究。[屋顶原尺寸图](D:/Documents/Dev/Jianghu-outputs/qinghe-a145-entry-study-20260910/study_roof.png)与[同一街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a145-entry-study-20260910/approach_comparison.png)完成原生源码重放及独立复核：允许域256像素，实际改变250像素，69,376外围RGBA与全部alpha保持；街面仍为1,120地块、两建筑层及一次原连接器。亮铜横条已消除，但暗槽与石块仍像屋顶边缘的凸块/封堵，北入口读法HOLD；A141屋顶/墙面改善保留，左侧器具架仍未辨明。本轮一份候选、两张静态研究PNG，640×448总览不是运行时视口或移动证据。该表意不是已确定时代/地域或历史门制；无源采用、运行时或Human验收。
````

### fragment-8b6b6e7204e0cb0447feb12b6fa5db5b2dfb267cd055efa5c06d28d9c298ff43

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/EXEC_PLAN.md` added:9；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步核对A140状态专用投影、A48北向连接器与门格的表现职责，先明确可见入口应落在哪个面及遮挡关系，再冻结后继范围。A145六操作停止，不继续在256像素域内调色或加深暗槽；道路、门格、碰撞及既有alpha/中央遮挡保持，不挖透明孔补救，也不假定当前约束必然无解。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。
````

### fragment-ce96bdabc0a8e8a4826272133e1d5c1d0f2f50e710d748af9acb373cfc56acea

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/EXEC_PLAN.md` added:12；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A145同步五份入口，将配方和单次研究待办改为已核对结果及下一依赖；A129历史文字、旧失败证据及封存保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-3d218361e2f3c815a4334ef9caea3318b6915a3209ddd481689e42f026eeb3ba

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A145六项配方及单次诊断已复核，250像素改变；亮铜横条已消除，入口仍HOLD。两张静态研究图不构成源采用或运行时/Human验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-bf449f2dce7ef65b92334072ec35f1e44a386e19f093ba99f6a0ac33160e4eb4

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:27。

````text
- [ ] 固定操作配方与反例须另审，之后才能决定单次制作；入口、器具架、完整身份和人物遮挡仍待实际验证。
````

### fragment-c464300a385be38a0e83fd84b268df00f3a18b92d4688f99ab530dde830ac6f9

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:27。

````text
- [x] A145六项固定配方经独立审查后完成一次诊断：250像素改变，全部alpha保持；去亮铜后入口仍HOLD。
- [ ] 先核对投影、北向连接器与可见入口面的职责及遮挡，再立后继范围；不继续局部调色，器具架和人物遮挡仍待验证。
````

### fragment-e976c7dcb60506a426b617d68acbb8598febe5caaf1c8ae4557bfaf627926d8b

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 六项北檐操作已实测，去亮铜后入口仍HOLD（A145）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-3894cb490485ac98ed4dad981a961009acb1f0f2893ef4df5cfe879027609309

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `godot/labs/skeleton_lab/STATUS.md` added:17；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A145已将A144范围编码为六项固定RGB操作，经独立配方审查后单独授权一次诊断研究。[屋顶原尺寸图](D:/Documents/Dev/Jianghu-outputs/qinghe-a145-entry-study-20260910/study_roof.png)与[同一街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a145-entry-study-20260910/approach_comparison.png)完成原生源码重放及独立复核：允许域256像素，实际改变250像素，69,376外围RGBA与全部alpha保持；街面仍为1,120地块、两建筑层及一次原连接器。亮铜横条已消除，但暗槽与石块仍像屋顶边缘的凸块/封堵，北入口读法HOLD；A141屋顶/墙面改善保留，左侧器具架仍未辨明。本轮一份候选、两张静态研究PNG，640×448总览不是运行时视口或移动证据。该表意不是已确定时代/地域或历史门制；无源采用、运行时或Human验收。
````

### fragment-a59c05bb3ca96b6a3d0a4a2f1dc32c1ded69babb9d129010d8cc84b364d8e54e

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步核对A140状态专用投影、A48北向连接器与门格的表现职责，先明确可见入口应落在哪个面及遮挡关系，再冻结后继范围。A145六操作停止，不继续在256像素域内调色或加深暗槽；道路、门格、碰撞及既有alpha/中央遮挡保持，不挖透明孔补救，也不假定当前约束必然无解。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-afafac361954d79940725cb702e64b57ed3a35d0c678d6ed97f37ffb92cf16b2

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。下一步核对投影与连接器表现职责，不继续局部调色或扩大旧租约。
````

### fragment-4cd312cbc5ee54d5898f5715555f2584b17f41fffcac0c4d9301ab8e5e9ff780

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `godot/labs/skeleton_lab/STATUS.md` added:3；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A145六项配方及单次诊断已复核，250像素改变；亮铜横条已消除，入口仍HOLD。两张静态研究图不构成源采用或运行时/Human验收。
````

### fragment-a648537ef9be66efd34caf947377b35920186db666420d1323f3cb8f9e97737d

来源：`4740f8cd20fa1c0894c3070b2809e4e0270faf37` `godot/labs/skeleton_lab/STATUS.md` added:21；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步核对A140状态专用投影、A48北向连接器与门格的表现职责，先明确可见入口应落在哪个面及遮挡关系，再冻结后继范围。A145六操作停止，不继续在256像素域内调色或加深暗槽；道路、门格、碰撞及既有alpha/中央遮挡保持，不挖透明孔补救，也不假定当前约束必然无解。左侧器具架、人物遮挡、历史形制、精细材质、整套源准入及运行时/Human继续独立待审。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及A145实际结论后的后继职责核对；作者、独立REFUTE和Git QA分开复核。
````

### fragment-1e34ba88138597e7c9b0f206ac04d89f6817d655d4abeeec8c9eba16b24435b7

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/BACKLOG.md` added:8；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/BACKLOG.md` removed:8。

````text
- [x] A146-D: A146已完成[北入口来源与投影职责核对](D:/Documents/Dev/Jianghu-outputs/qinghe-a146-entry-duties-20260910/DUTIES.md)，经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a146-refute-20260910/DUTIES_REVIEW.json)确认：A48 R2北向cell2意图是连续石铺通道和cell内短侧框；A145在其后另加暗槽与侧边，视觉深度职责未统一。这不是A48像素契约被违反的证明，也不是北门与南墙物理不可能共存。当前外观可见4,704像素，北侧为两块18×4窄带；拟议支承[112,8,8,16]与[136,8,8,16]各仅32像素已可见、屋顶在其上全透明，若填满各需最多96个新增不透明像素，尚未授权。推荐先审连接器地面通道、外观支承和屋檐边缘的共同范围，不能仅凭职责表认定可行。A145诊断及入口HOLD保留；本轮无新PNG、源改动、公共契约改动、运行时或Human验收。
- [ ] A113-I: root下一步冻结三层共同入口范围：先决定A48 cell2是否需改，明确外观两侧实际轮廓及新增alpha子集、屋檐256像素后继边界，再独立复核可见域与反例。共同范围审查前不制作、不扩大任何旧租约；北门保留区、中央强制遮挡、道路、门格及碰撞保持。北立面重构只是较大备选，透明中央凹口不允许；不继续A145局部调色。入口识别、两种官署提示、人物遮挡、历史形制、精细材质、源准入与运行时/Human仍须分别验收。
````

### fragment-c937bb99c0b0da470983f957001a67d5cf5eaee1692542a90d2dd04a4f725434

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/EXEC_PLAN.md` added:6；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A146输入为 `4740f8cd20fa1c0894c3070b2809e4e0270faf37` / tree `1663db68fab4135bfd0f66ff33cd15122aa78bdd`，继续复用现有隔离分支与Draft PR #87。
- A146入口职责与可见域: A146已完成[北入口来源与投影职责核对](D:/Documents/Dev/Jianghu-outputs/qinghe-a146-entry-duties-20260910/DUTIES.md)，经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a146-refute-20260910/DUTIES_REVIEW.json)确认：A48 R2北向cell2意图是连续石铺通道和cell内短侧框；A145在其后另加暗槽与侧边，视觉深度职责未统一。这不是A48像素契约被违反的证明，也不是北门与南墙物理不可能共存。当前外观可见4,704像素，北侧为两块18×4窄带；拟议支承[112,8,8,16]与[136,8,8,16]各仅32像素已可见、屋顶在其上全透明，若填满各需最多96个新增不透明像素，尚未授权。推荐先审连接器地面通道、外观支承和屋檐边缘的共同范围，不能仅凭职责表认定可行。A145诊断及入口HOLD保留；本轮无新PNG、源改动、公共契约改动、运行时或Human验收。
````

### fragment-f4c4b1b5f6d853124e596fc116549b08ea69d981b317213323880576c71de520

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/EXEC_PLAN.md` added:9；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步冻结三层共同入口范围：先决定A48 cell2是否需改，明确外观两侧实际轮廓及新增alpha子集、屋檐256像素后继边界，再独立复核可见域与反例。共同范围审查前不制作、不扩大任何旧租约；北门保留区、中央强制遮挡、道路、门格及碰撞保持。北立面重构只是较大备选，透明中央凹口不允许；不继续A145局部调色。入口识别、两种官署提示、人物遮挡、历史形制、精细材质、源准入与运行时/Human仍须分别验收。
````

### fragment-6e6efc92a1598a7f7e39d139e3f6795bf1d74e0fed5612745bc098015d0f04d0

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/EXEC_PLAN.md` added:12；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A146同步五份入口，关闭职责核对待办，补实际可见域及共同范围依赖；明确候选职责不是当前修改许可，A129历史与旧封存保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-bfb3bd2e498b8c1dc86a28fa90edd36ead7fca208701c1fdcf6a72d6bc42a73b

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A146已核对入口三层职责及支承可见域，下一步只审共同范围；A145入口HOLD保持，本轮无新PNG、源或运行时改动。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-4131c1daf370db89bde4f19583dd9131bbc7bd8d0e5b01464cc8430887a878ae

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:28。

````text
- [ ] 先核对投影、北向连接器与可见入口面的职责及遮挡，再立后继范围；不继续局部调色，器具架和人物遮挡仍待验证。
````

### fragment-99cb427b5314f23a980c6e1eaf0b77d6090ec13d13f412e50809b366bf0e1910

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:28。

````text
- [x] A146已核对连接器/外观/屋檐职责及两拟支承各32像素可见的限制，无制作授权。
- [ ] 冻结三层共同范围、实际alpha子集及反例后独立复核；入口、官署提示和人物遮挡仍待验证。
````

### fragment-df8cd2277664f69637ba68c4ea6ab2dc89478ef129ce6fe6bc9f766d3e51b983

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 入口职责与可见域已核对，共同范围待审（A146）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-584baf57566838c2bbf792ff42e7847a3851b0a859dbd654542bca9394b53d7b

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`306c4ffd4982f77bd404da452af4557ead9e9c9e` `godot/labs/skeleton_lab/STATUS.md` added:17；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A146已完成[北入口来源与投影职责核对](D:/Documents/Dev/Jianghu-outputs/qinghe-a146-entry-duties-20260910/DUTIES.md)，经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a146-refute-20260910/DUTIES_REVIEW.json)确认：A48 R2北向cell2意图是连续石铺通道和cell内短侧框；A145在其后另加暗槽与侧边，视觉深度职责未统一。这不是A48像素契约被违反的证明，也不是北门与南墙物理不可能共存。当前外观可见4,704像素，北侧为两块18×4窄带；拟议支承[112,8,8,16]与[136,8,8,16]各仅32像素已可见、屋顶在其上全透明，若填满各需最多96个新增不透明像素，尚未授权。推荐先审连接器地面通道、外观支承和屋檐边缘的共同范围，不能仅凭职责表认定可行。A145诊断及入口HOLD保留；本轮无新PNG、源改动、公共契约改动、运行时或Human验收。
````

### fragment-01cafd380f67056c6c4467ca4b8f0982ae0caf7ffcc81e8e2d05d04e5fe25201

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步冻结三层共同入口范围：先决定A48 cell2是否需改，明确外观两侧实际轮廓及新增alpha子集、屋檐256像素后继边界，再独立复核可见域与反例。共同范围审查前不制作、不扩大任何旧租约；北门保留区、中央强制遮挡、道路、门格及碰撞保持。北立面重构只是较大备选，透明中央凹口不允许；不继续A145局部调色。入口识别、两种官署提示、人物遮挡、历史形制、精细材质、源准入与运行时/Human仍须分别验收。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-4c8074eb3aeecae7ee4a103d5e90f1b9e775ef25140cd960d8cdfde253487508

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34。

````text
A146核对的是已定位但未整包准入的A48 R2候选：其北向cell2表达地面石铺通道，不独自证明完整竖直门脸。共同入口方案拟由连接器、外观支承和屋檐边缘协作；这是待审后继职责，未替换上表或授予alpha/像素修改权。拟支承当前各仅32像素可见，新增轮廓必须另封范围并实际验图。

````

### fragment-6c92ba8372ee769c56d8445e07c9e1e2c50515779bf27b27fa95b04042bc316c

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146已核对这些职责；下一步仅冻结三层共同范围与实际可见轮廓，不继续局部调色或扩大旧租约。
````

### fragment-cdd4c12f2f4636c41bb57ad5684a28e190182bca43934b3de8fb35a9da38ac02

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `godot/labs/skeleton_lab/STATUS.md` added:3；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A146已核对入口三层职责及支承可见域，下一步只审共同范围；A145入口HOLD保持，本轮无新PNG、源或运行时改动。
````

### fragment-7452ba6b396c44904677818d1d9e979d1a78265a8d60a82422f7130c34bbe697

来源：`306c4ffd4982f77bd404da452af4557ead9e9c9e` `godot/labs/skeleton_lab/STATUS.md` added:21；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步冻结三层共同入口范围：先决定A48 cell2是否需改，明确外观两侧实际轮廓及新增alpha子集、屋檐256像素后继边界，再独立复核可见域与反例。共同范围审查前不制作、不扩大任何旧租约；北门保留区、中央强制遮挡、道路、门格及碰撞保持。北立面重构只是较大备选，透明中央凹口不允许；不继续A145局部调色。入口识别、两种官署提示、人物遮挡、历史形制、精细材质、源准入与运行时/Human仍须分别验收。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及三层共同入口精确范围冻结；作者、独立REFUTE和Git QA分开复核。
````

### fragment-e578e04051c40494600f53ec36d5ee7c50ae2a7960897d1fad8985479347dec2

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/BACKLOG.md` added:8；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/BACKLOG.md` removed:8。

````text
- [x] A147-J: A147共同范围与八项固定操作经独立审查后，单独授权完成一份候选、三张静态研究图；见[原尺寸街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a147-joint-entry-study-20260910/approach_comparison.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a147-refute-20260910/RENDER_REVIEW.json)。A48连接器原样保留；外观160像素实际改变，其中精确96像素由透明变为不透明，均在中央遮挡与北门保留区之外，其余69,472外围RGBA保持。屋顶256像素允许域实际改变186像素，全部alpha及69,376外围RGBA保持。原生源码重放与1,120地块＋两建筑层＋一次连接器组合通过核对。暗槽虽已撤去，细柱与石块仍像屋顶边缘凸起，通路仍终止于屋顶线，北入口读法HOLD。640×448总览不是运行时视口或移动证据；历史形制、材质、完整身份、源采用与Human均未通过。
- [ ] A113-I: root下一步评估A146较大的北立面表意备选：先明确可见入口面、非等距投影映射及两种官署提示的实际容纳关系，再决定是否冻结新范围。A145局部暗槽及A147共同支承试验均停止，不加粗支柱或继续调色；不得据HOLD推断物理无解。北门、道路、碰撞、北门保留区和中央强制遮挡保持，不挖透明凹口；本次96像素边缘alpha许可不延伸到其他区域或后继制作。人物遮挡、历史适用性、精细材质、源目录与运行时/Human仍独立待审。
````

### fragment-57b088a48cbcc34b9c405cd23d44556c2656af04a22cf0919d219fb4dc050f5f

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/EXEC_PLAN.md` added:6；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A147输入为 `306c4ffd4982f77bd404da452af4557ead9e9c9e` / tree `4a2957be599b220ce7a4c57273d4e4e89f142158`，继续复用现有隔离分支与Draft PR #87。
- A147共同入口单次研究: A147共同范围与八项固定操作经独立审查后，单独授权完成一份候选、三张静态研究图；见[原尺寸街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a147-joint-entry-study-20260910/approach_comparison.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a147-refute-20260910/RENDER_REVIEW.json)。A48连接器原样保留；外观160像素实际改变，其中精确96像素由透明变为不透明，均在中央遮挡与北门保留区之外，其余69,472外围RGBA保持。屋顶256像素允许域实际改变186像素，全部alpha及69,376外围RGBA保持。原生源码重放与1,120地块＋两建筑层＋一次连接器组合通过核对。暗槽虽已撤去，细柱与石块仍像屋顶边缘凸起，通路仍终止于屋顶线，北入口读法HOLD。640×448总览不是运行时视口或移动证据；历史形制、材质、完整身份、源采用与Human均未通过。
````

### fragment-21d15b537eaad61e85465b0a8158d6a4561da254b6c5eb6955259fc2dc72ba4f

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/EXEC_PLAN.md` added:9；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步评估A146较大的北立面表意备选：先明确可见入口面、非等距投影映射及两种官署提示的实际容纳关系，再决定是否冻结新范围。A145局部暗槽及A147共同支承试验均停止，不加粗支柱或继续调色；不得据HOLD推断物理无解。北门、道路、碰撞、北门保留区和中央强制遮挡保持，不挖透明凹口；本次96像素边缘alpha许可不延伸到其他区域或后继制作。人物遮挡、历史适用性、精细材质、源目录与运行时/Human仍独立待审。
````

### fragment-91004c7a436e88f1980915cdd4d2d34c67fe27c6dfe0b03f67c32d3b0b2fab11

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/EXEC_PLAN.md` added:12；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A147同步五份入口，记录共同范围、精确96像素alpha子集与单次研究结果；将最大包围框假设归为历史，限定许可不扩大到源采用，旧封存保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-993bc729e79958df01ea941f5cacb88d291ebdad6883241a0f5f1933ee75b4c1

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
A129已通过用户附件实际检视1张PEM屋瓦照片；故宫/Met候选仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A147共同入口单次诊断已复核：外观新增alpha精确96像素、屋顶alpha不变；支承可见但入口仍HOLD。三张静态图不构成源采用或运行时/Human验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-8f7552bc510817f97e23e12a8170c9d4790818da3e8d4256265c9c135c95f6a5

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:29。

````text
- [ ] 冻结三层共同范围、实际alpha子集及反例后独立复核；入口、官署提示和人物遮挡仍待验证。
````

### fragment-a92a2ca076fa76d1c01dbb091080479bcdfbaaa560d58c372a1eace0841d8af5

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:29；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:29。

````text
- [x] A147共同范围及八项配方经独立复核并单次诊断：外观160、屋顶186像素实际变化，精确96新增alpha；入口仍HOLD。
- [ ] 先评估北立面表意、投影与两种提示容纳关系，再决定后继范围；停止共同支承迭代，人物与历史/材质仍待验证。
````

### fragment-4cc1e37238720b42a1742ba33809e23fbfce4ed8921454fe9c5acb6a2e4d369e

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 共同入口单次研究已复核，入口仍HOLD（A147）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-df71d215b70752326b2a4be9d6d0a1b09e653f144a339cbb4998b56e9d21eb16

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:11。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第11行；UTF-8 SHA256 `df71d215b70752326b2a4be9d6d0a1b09e653f144a339cbb4998b56e9d21eb16`。

### fragment-9edb04a8830c853d3994862771c70fe79c51ae761dbc00f0d17d086058f482ad

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` added:17；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A147共同范围与八项固定操作经独立审查后，单独授权完成一份候选、三张静态研究图；见[原尺寸街面总览](D:/Documents/Dev/Jianghu-outputs/qinghe-a147-joint-entry-study-20260910/approach_comparison.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a147-refute-20260910/RENDER_REVIEW.json)。A48连接器原样保留；外观160像素实际改变，其中精确96像素由透明变为不透明，均在中央遮挡与北门保留区之外，其余69,472外围RGBA保持。屋顶256像素允许域实际改变186像素，全部alpha及69,376外围RGBA保持。原生源码重放与1,120地块＋两建筑层＋一次连接器组合通过核对。暗槽虽已撤去，细柱与石块仍像屋顶边缘凸起，通路仍终止于屋顶线，北入口读法HOLD。640×448总览不是运行时视口或移动证据；历史形制、材质、完整身份、源采用与Human均未通过。
````

### fragment-b731b36ed4b738d767a6005666bc2b86ea830c86ed06f7e4d8113963ac26313b

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步评估A146较大的北立面表意备选：先明确可见入口面、非等距投影映射及两种官署提示的实际容纳关系，再决定是否冻结新范围。A145局部暗槽及A147共同支承试验均停止，不加粗支柱或继续调色；不得据HOLD推断物理无解。北门、道路、碰撞、北门保留区和中央强制遮挡保持，不挖透明凹口；本次96像素边缘alpha许可不延伸到其他区域或后继制作。人物遮挡、历史适用性、精细材质、源目录与运行时/Human仍独立待审。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-949d6c35d2011b6e3438ade0c4132d06a975c5df925d9bd7641e859edeac8f10

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
A146核对的是已定位但未整包准入的A48 R2候选：其北向cell2表达地面石铺通道，不独自证明完整竖直门脸。共同入口方案拟由连接器、外观支承和屋檐边缘协作；这是待审后继职责，未替换上表或授予alpha/像素修改权。拟支承当前各仅32像素可见，新增轮廓必须另封范围并实际验图。
````

### fragment-ffc90d230fdeaa9d45be729444fea28001f19390fc25041f7028d523d1fd4a78

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
A146推荐的共同入口方案已在A147另封精确范围并单次诊断：原A48 R2连接器不变，外观支承仅160像素域且新增alpha精确96像素，屋檐仅256像素RGB域。许可只适用于封存的诊断候选，未授予源采用、整包准入或其他边缘修改权；公共中央遮挡与北门保留区不变。新增支承全部可见仍不足以让入口通过，不能用可见像素计数替代可读性。
````

### fragment-e8165a16a315dcc88a6195253c6660f830536135e0fbf5abf9e48cc2657a69a6

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146已核对这些职责；A147共同支承与屋檐诊断经独立复核仍HOLD，停止该方案的像素迭代，下一步先评估北立面表意与提示容纳关系。
````

### fragment-f630a75d552e3f859687b6916f80da3c992e88028e35fcf8d6142a13431ddcc5

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` added:3；`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A147共同入口单次诊断已复核：外观新增alpha精确96像素、屋顶alpha不变；支承可见但入口仍HOLD。三张静态图不构成源采用或运行时/Human验收。
````

### fragment-7df6cc49d54d561895d0f7931c50daea8349a59397a17cd79475ca84c97ee8e8

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` added:11。

````text
既有A111作者2正例/30反例、独立技术1正例/33反例结论保持；这些检查证明范围与操作一致，不能证明时代正确、材质精细或视觉达标。A113独立来源批评指出黄釉龙纹构件不能直接作为地方公署的配色/纹样依据。 既有A111的16,664允许写入像素、52,968固定RGBA像素与108操作仍是封存实验范围；允许域不等于实际改动数。在该A111历史范围内，北门透明区、全部alpha及机械几何保持；内部透视拟改与外部几何固定必须分别记录。
````

### fragment-0ee06944b1f6fec319ebee56ba15a593386c26cec4e21a0e5c3187ab5ca118ed

来源：`bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` `godot/labs/skeleton_lab/STATUS.md` added:21；`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步评估A146较大的北立面表意备选：先明确可见入口面、非等距投影映射及两种官署提示的实际容纳关系，再决定是否冻结新范围。A145局部暗槽及A147共同支承试验均停止，不加粗支柱或继续调色；不得据HOLD推断物理无解。北门、道路、碰撞、北门保留区和中央强制遮挡保持，不挖透明凹口；本次96像素边缘alpha许可不延伸到其他区域或后继制作。人物遮挡、历史适用性、精细材质、源目录与运行时/Human仍独立待审。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及A147共同入口实际结论后的后继范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-e7f0db3093376d19d907d3f25921d625cfdcf095dca0e6b628f4ade7d184e93a

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/BACKLOG.md` added:6；`ef154239e087f9d149eab656c82f6b599862530d` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。禁止连带提升源采用或成品验收。
````

### fragment-a16f934b3ae7a5cf1cb4b57c1c9493d6f6e6d9bb3cd9d6933eb9e1978d90c218

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/BACKLOG.md` added:8；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/BACKLOG.md` removed:8。

````text
- [x] A149-F: A148北立面方案已由A149[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-refute-20260910/FEASIBILITY_REVIEW.json)：40像素立面带与168像素屋面带恰好覆盖46,592像素核心，两种提示保持36×28及44×28，几何容纳通过。按地面y24/檐口y64解释，原提示物上下含义倒置；改为地面y64/檐口y24又距连接器末端40像素。故该约束组合的投影与入口仍HOLD，不据此断言所有相机或风格化表意无解。封包只有工程SVG，没有资产PNG或像素许可；退回A147外观支承也仅是建议。随包生成脚本不保证重建最终JSON，复核直接读取封存数据，不能对原目录重跑写入。历史A147三张研究图及其入口HOLD保留；源采用、运行时和Human均未通过。
- [ ] A113-I: root下一步先作统一高度与入口深度约定决策：同时标明地面、檐口、两种提示物的上下方向，以及连接器至建筑地面的连续关系；不能闭合则拒绝该北立面布局，另审不同表意方案。该决定及独立复核通过后才冻结新像素范围，不直接翻转提示、挪门、改道路或挖开中央遮挡。A145暗槽与A147支承迭代保持停止，旧96像素alpha许可不延伸；A148建议的外观回退尚未授权执行。公共北门保留区、碰撞与一楼坐标保持。历史适用性、人物遮挡、精细材质、源目录及运行时/Human仍独立待审；公开参考可用HTTP获取并记录来源与真实查看范围，不再以浏览器故障冻结参考研究。
````

### fragment-6f9459098246d959ecee96791b7d9aff96be251f950b14e688eea7bdb5985425

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/EXEC_PLAN.md` added:6；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A149输入为 `bd5ebeb8bbd7659bb391f721bed80f9c6d6275b0` / tree `8981f3fd6aed18f7b3983034a8c3791faa2ece9d`，继续复用现有隔离分支与Draft PR #87。
- A149北立面可行性复核: A148北立面方案已由A149[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-refute-20260910/FEASIBILITY_REVIEW.json)：40像素立面带与168像素屋面带恰好覆盖46,592像素核心，两种提示保持36×28及44×28，几何容纳通过。按地面y24/檐口y64解释，原提示物上下含义倒置；改为地面y64/檐口y24又距连接器末端40像素。故该约束组合的投影与入口仍HOLD，不据此断言所有相机或风格化表意无解。封包只有工程SVG，没有资产PNG或像素许可；退回A147外观支承也仅是建议。随包生成脚本不保证重建最终JSON，复核直接读取封存数据，不能对原目录重跑写入。历史A147三张研究图及其入口HOLD保留；源采用、运行时和Human均未通过。
````

### fragment-c5fe640a34a623612b694d1f6496803ae55f6adc34148e59baaf04006829d395

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/EXEC_PLAN.md` added:9；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步先作统一高度与入口深度约定决策：同时标明地面、檐口、两种提示物的上下方向，以及连接器至建筑地面的连续关系；不能闭合则拒绝该北立面布局，另审不同表意方案。该决定及独立复核通过后才冻结新像素范围，不直接翻转提示、挪门、改道路或挖开中央遮挡。A145暗槽与A147支承迭代保持停止，旧96像素alpha许可不延伸；A148建议的外观回退尚未授权执行。公共北门保留区、碰撞与一楼坐标保持。历史适用性、人物遮挡、精细材质、源目录及运行时/Human仍独立待审；公开参考可用HTTP获取并记录来源与真实查看范围，不再以浏览器故障冻结参考研究。
````

### fragment-1a6dca93d87c66b41ec7eb83705d1f46ccbf421904bbc5fc636cced9c9ee8586

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/EXEC_PLAN.md` added:12；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A149关闭北立面可行性待审项，记录有条件的高度/入口HOLD与只读复核限制；更新HTTP参考通道和单件Met实看状态，旧源与封存保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-c8ab76a2184312023d5f5beb72ac5ed7728206da05650e80b074bfbd5932219f

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A149已复核北立面几何容纳，但提示高度方向与40像素入口间隔使投影/入口仍HOLD；没有新建筑图或源采用。公开参考HTTP通道已验证，参考补看不构成运行时或Human验收。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-48a3f2978a4f4556322b6b47a933fe1f2684366856b8589a931b61d367a98e9d

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:10；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:10。

````text
- [x] A129 PEM参考观察保持；A149验证公开HTTP读取及同字节校验，并补看Met 29.80.2官方单张原图。仅记录构件深度/层级，不借用黄釉龙纹或皇室等级；其他参考与生产验收不连带通过。
````

### fragment-3877a90d673942980f15c023218bf199ae82eca948ea46771542703cb0ecf1ad

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:29；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:29。

````text
- [x] A148北立面容纳经A149独立复核：两提示原尺寸可放入，条件性高度倒置/40像素入口间隔明确；仅工程示意，无制作许可。
- [ ] root先决定地面、檐口、提示朝向与连续入口约定，再审新范围；不直接翻转提示或执行外观回退，人物与历史/材质仍待验证。
````

### fragment-849374ae4a7eea1228771f656b2782fac9ee04891eb53eed4d96dbfaadf2862b

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 北立面投影仍HOLD，参考读取通道已验证（A149）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-761e2f46b14fa9b101d6ff8e881d6ab7a1f5e24f5499f6a0907c97e38b99b05b

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-9c5552eb04f2f921af24394bacd949df82d9f5bf320190f88f6f1956a594dbdd

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` added:17；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`2f22323148ac20857af3f0600a4b524146f284ab` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A148北立面方案已由A149[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-refute-20260910/FEASIBILITY_REVIEW.json)：40像素立面带与168像素屋面带恰好覆盖46,592像素核心，两种提示保持36×28及44×28，几何容纳通过。按地面y24/檐口y64解释，原提示物上下含义倒置；改为地面y64/檐口y24又距连接器末端40像素。故该约束组合的投影与入口仍HOLD，不据此断言所有相机或风格化表意无解。封包只有工程SVG，没有资产PNG或像素许可；退回A147外观支承也仅是建议。随包生成脚本不保证重建最终JSON，复核直接读取封存数据，不能对原目录重跑写入。历史A147三张研究图及其入口HOLD保留；源采用、运行时和Human均未通过。
````

### fragment-eda81d8495e825d7b6ee6189c491aee47a92547bfbfc0741d92e016b60c0c02f

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步先作统一高度与入口深度约定决策：同时标明地面、檐口、两种提示物的上下方向，以及连接器至建筑地面的连续关系；不能闭合则拒绝该北立面布局，另审不同表意方案。该决定及独立复核通过后才冻结新像素范围，不直接翻转提示、挪门、改道路或挖开中央遮挡。A145暗槽与A147支承迭代保持停止，旧96像素alpha许可不延伸；A148建议的外观回退尚未授权执行。公共北门保留区、碰撞与一楼坐标保持。历史适用性、人物遮挡、精细材质、源目录及运行时/Human仍独立待审；公开参考可用HTTP获取并记录来源与真实查看范围，不再以浏览器故障冻结参考研究。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-d911f6b271733498190aa801aecb4c6be0614c91dee0703c8364e0be265cf56d

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
A147共同入口诊断的160像素外观域、精确96新增alpha及256像素屋檐RGB域仍只属于原封存候选，未授予源采用或后继修改。A148拟将外观160像素退回A46、撤回96新增alpha，并重分北立面与屋面；A149仅接受其矩形容纳和有条件的方向冲突结论，没有执行回退或授予新范围。中央强制遮挡与北门保留区不变，不能用包围框适配或可见像素数替代入口可读性。
````

### fragment-7c65418f7966ca5f9b65d5d800120054d830fbd5ef19847a3abba71ce3655ea7

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史，A147入口仍HOLD。A148北立面备选经A149独立复核仅通过矩形容纳，原提示高度倒置或40像素入口间隔尚未解决；先决定连贯的地面/檐口/提示朝向，不进入制作。
````

### fragment-37bfc630e7f0df4cafe4f139e1ee99943dbe52eba583cb4b83a0c818ed153b9e

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:55；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:55。

````text
故宫《清明上河图》与Met《康熙南巡图》仍为**文字已核对、图像尚未检视**。Met 29.80.2在A149补齐单张官方原图实看，PEM附件已在A129检视；各来源状态分列，不能升级为全部来源、源采用或成品视觉通过。
````

### fragment-e505b85a87cb4c832258cb4ace665827af969febe0529a192c970cbcea32d5cb

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:60。

````text
| [Met 29.80.2：龙纹黄釉瓦当](https://www.metmuseum.org/art/collection/search/49228) | 明代1368–1644，中国，黄釉陶；图像标Public Domain。馆方注明明清黄色与五爪龙的皇室用途。 | 可研究瓦当与半圆筒瓦关系；不能把黄釉、五爪龙或皇室建筑等级直接赋予地方六扇门。尚缺普通地方屋瓦依据。 |
````

### fragment-6823c0097ab411b3bbe0f664b2efb1d8126726d7bbc53ba10a3592b5b55dc864

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:60。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第76行；UTF-8 SHA256 `6823c0097ab411b3bbe0f664b2efb1d8126726d7bbc53ba10a3592b5b55dc864`。

### fragment-5f7c1b38b5d0f61877c0510c080e890e5e8c9aff4c8ca6a6680435cf9d6950dc

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:72。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第90行；UTF-8 SHA256 `5f7c1b38b5d0f61877c0510c080e890e5e8c9aff4c8ca6a6680435cf9d6950dc`。

### fragment-9eb5d4f29932e48d6bc6855b671ad8c5e2b09100e7e1490e68debd07c4e9595d

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` added:3；`2f22323148ac20857af3f0600a4b524146f284ab` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A149已复核北立面几何容纳，但提示高度方向与40像素入口间隔使投影/入口仍HOLD；没有新建筑图或源采用。公开参考HTTP通道已验证，参考补看不构成运行时或Human验收。
````

### fragment-e54bb8382e379140a8c5ae6b59fc90196bc78a2859c8ff0241eb86f8ccc24b0b

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` added:9；`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-79b8cc583fc44e2fc195af234208d5cb96ac544ee47aa20737331f9b81157034

来源：`81b327713e73b3b01f150fca9a0ab291deb27c58` `godot/labs/skeleton_lab/STATUS.md` added:21；`2f22323148ac20857af3f0600a4b524146f284ab` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步先作统一高度与入口深度约定决策：同时标明地面、檐口、两种提示物的上下方向，以及连接器至建筑地面的连续关系；不能闭合则拒绝该北立面布局，另审不同表意方案。该决定及独立复核通过后才冻结新像素范围，不直接翻转提示、挪门、改道路或挖开中央遮挡。A145暗槽与A147支承迭代保持停止，旧96像素alpha许可不延伸；A148建议的外观回退尚未授权执行。公共北门保留区、碰撞与一楼坐标保持。历史适用性、人物遮挡、精细材质、源目录及运行时/Human仍独立待审；公开参考可用HTTP获取并记录来源与真实查看范围，不再以浏览器故障冻结参考研究。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git与地面/檐口/提示朝向/入口连续约定的决策；作者、独立REFUTE和Git QA分开复核。
````

### fragment-8a4790d41bf948b082994659927e6457c3d990e3c22ce77bc647b9ffc2f76829

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/BACKLOG.md` added:8；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/BACKLOG.md` removed:8。

````text
- [x] A150-R: A150[约束审计](D:/Documents/Dev/Jianghu-outputs/qinghe-a150-refute-20260910/CONSTRAINT_AUDIT.json)区分了现行门路几何、公共资源/遮挡规则与A140诊断约定。root已拒绝原A148 B布局，依据[独立几何复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a150-refute-20260910/REPRESENTATION_REVIEW.json)，选择北向全场景示意进入展示与资源契约规划。固定640×448世界裁剪内，边界点用sx=1536−wx、sy=848−wy−h；世界北向屏幕下方，高度向上。门映至[320,256,16,16]，墙脚y256/檐口y216，提示物上/下高度34/6，默认与进入态地面一致。该40高度平面模型至少需额外24像素顶部留白；272×280画布、region[8,32,256,240]及新源保留区[136,256,16,16]均只是后继契约候选，未替换现行规则。更高坡顶须重算边界；几何通过不证明完整建筑、身份、人物遮挡或视觉通过。本轮无PNG、源采用或运行时/Human证据。
- [ ] A113-I: root下一步起草仅面向该640×448完整裁剪的北向诊断展示与资源契约：冻结半开坐标/锚点/留白、实际屋面高度、默认与进入态、连接器方向、提示与角色正立、遮挡和输入/命中映射边界；列明现行源元数据、PNG/元数据校验器及测试的后继要求。独立复核通过后才另封像素范围与单次诊断租约，不能直接旋转现有PNG或只转建筑而保留旧道路。原272×256源、中央遮挡、保留区和所有像素继续受现行契约约束；实际世界门路、楼层、碰撞、保存及Report/Event不变。该裁剪的数学模型不等于整镇相机变更，推广可能涉及广泛重绘；候选2的遮挡入口验收改写未选用，守卫式入口及两种官署提示要求不放宽。历史适用性、精细材质与源目录仍另审。
````

### fragment-bb22290bcdfdfcfe09f1f104aa33af3aa7da3c45ad218cd22453fc3d3cbe1ed9

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/EXEC_PLAN.md` added:6；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A150输入为 `81b327713e73b3b01f150fca9a0ab291deb27c58` / tree `4a63c7d5904837aa68c80f2410ab442114e2a7ce`，继续复用现有隔离分支与Draft PR #87。
- A150入口展示约定决策: A150[约束审计](D:/Documents/Dev/Jianghu-outputs/qinghe-a150-refute-20260910/CONSTRAINT_AUDIT.json)区分了现行门路几何、公共资源/遮挡规则与A140诊断约定。root已拒绝原A148 B布局，依据[独立几何复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a150-refute-20260910/REPRESENTATION_REVIEW.json)，选择北向全场景示意进入展示与资源契约规划。固定640×448世界裁剪内，边界点用sx=1536−wx、sy=848−wy−h；世界北向屏幕下方，高度向上。门映至[320,256,16,16]，墙脚y256/檐口y216，提示物上/下高度34/6，默认与进入态地面一致。该40高度平面模型至少需额外24像素顶部留白；272×280画布、region[8,32,256,240]及新源保留区[136,256,16,16]均只是后继契约候选，未替换现行规则。更高坡顶须重算边界；几何通过不证明完整建筑、身份、人物遮挡或视觉通过。本轮无PNG、源采用或运行时/Human证据。
````

### fragment-abbdb076cdb69aaa89fc0427896baba4689177464b404aadabada50caa9e2bcd

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/EXEC_PLAN.md` added:9；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步起草仅面向该640×448完整裁剪的北向诊断展示与资源契约：冻结半开坐标/锚点/留白、实际屋面高度、默认与进入态、连接器方向、提示与角色正立、遮挡和输入/命中映射边界；列明现行源元数据、PNG/元数据校验器及测试的后继要求。独立复核通过后才另封像素范围与单次诊断租约，不能直接旋转现有PNG或只转建筑而保留旧道路。原272×256源、中央遮挡、保留区和所有像素继续受现行契约约束；实际世界门路、楼层、碰撞、保存及Report/Event不变。该裁剪的数学模型不等于整镇相机变更，推广可能涉及广泛重绘；候选2的遮挡入口验收改写未选用，守卫式入口及两种官署提示要求不放宽。历史适用性、精细材质与源目录仍另审。
````

### fragment-ef4c0c3a7014c4abad4a82b8628f16b470b7bc03261b364ff80d98c04c4a5e2f

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/EXEC_PLAN.md` added:12；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A150将约定待决改为原B拒绝及北向全场景诊断的合同规划；区分现行公共规则与研究约定，限定24像素留白的高度条件，旧源、参考状态与封存保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-934917aae846f785a0f7d667848b2bc6dc3cf203f06a683dd0fb8f19ef997221

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A150拒绝原北立面B，北向完整裁剪模型经独立几何复核后进入展示/资源契约规划。24像素新增留白仅适用40高度模型；现行源、玩法和验收不变，无新图或运行时/Human通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-2be1a5b75f20727f4af9af2bcbf759297c4fbb4894ad350808de46e4be2b69ff

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:29；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:29。

````text
- [x] A150区分当前公共源规则与诊断约定，拒绝原B；北向完整裁剪的半开映射、门墙连续和提示高度经独立复核，仅准后继契约规划。
- [ ] root冻结该裁剪展示/资源契约及消费者校验影响，再审像素租约；不直接旋转PNG、不推广为整镇相机、不放宽默认入口和两种提示验收。
````

### fragment-f39614f196d29f782a860ef0fe073cba551294c63e41b2beabce5587b34c8b7c

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 原北立面B已拒绝，北向示意进入契约规划（A150）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-0bddfea55d3903c1379d82701e91fecbc4c6470e49b092462e075d775aa24faf

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`2f22323148ac20857af3f0600a4b524146f284ab` `godot/labs/skeleton_lab/STATUS.md` added:17；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`03c388ef29015fd672d2f084a3756c804d2b7768` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A150[约束审计](D:/Documents/Dev/Jianghu-outputs/qinghe-a150-refute-20260910/CONSTRAINT_AUDIT.json)区分了现行门路几何、公共资源/遮挡规则与A140诊断约定。root已拒绝原A148 B布局，依据[独立几何复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a150-refute-20260910/REPRESENTATION_REVIEW.json)，选择北向全场景示意进入展示与资源契约规划。固定640×448世界裁剪内，边界点用sx=1536−wx、sy=848−wy−h；世界北向屏幕下方，高度向上。门映至[320,256,16,16]，墙脚y256/檐口y216，提示物上/下高度34/6，默认与进入态地面一致。该40高度平面模型至少需额外24像素顶部留白；272×280画布、region[8,32,256,240]及新源保留区[136,256,16,16]均只是后继契约候选，未替换现行规则。更高坡顶须重算边界；几何通过不证明完整建筑、身份、人物遮挡或视觉通过。本轮无PNG、源采用或运行时/Human证据。
````

### fragment-be23034721771d6317075061a6387330fa228ffdc67d5ae431ec4aa061d82f67

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步起草仅面向该640×448完整裁剪的北向诊断展示与资源契约：冻结半开坐标/锚点/留白、实际屋面高度、默认与进入态、连接器方向、提示与角色正立、遮挡和输入/命中映射边界；列明现行源元数据、PNG/元数据校验器及测试的后继要求。独立复核通过后才另封像素范围与单次诊断租约，不能直接旋转现有PNG或只转建筑而保留旧道路。原272×256源、中央遮挡、保留区和所有像素继续受现行契约约束；实际世界门路、楼层、碰撞、保存及Report/Event不变。该裁剪的数学模型不等于整镇相机变更，推广可能涉及广泛重绘；候选2的遮挡入口验收改写未选用，守卫式入口及两种官署提示要求不放宽。历史适用性、精细材质与源目录仍另审。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-e97dfa8d0e5e6e022ab21f10d4104f48ad1d227ab5d76afc96ad3554067e1653

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
A150选择的是下一完整裁剪诊断的展示与资源契约规划，没有替换上表A140有限研究职责或修改现行公共规则。A140的21/26压缩与南墙不是用户指定的物理定律；现行画布、遮挡和连接器规则仍有公共契约/消费者校验依据，不能靠诊断段落放宽。候选北向视角须统一地面与高度映射、方向素材及资源包围范围；未授予旋转原PNG、回退A147外观或修改旧96像素许可之外区域的权利。
````

### fragment-8b6d79a7fb66859b7c90e48d275c63722572f21baacb489623f59c72cc101f8e

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B的高度/入口矛盾经A149审查后，A150已明确拒绝原布局；北向完整裁剪模型仅获进入展示与资源契约规划的决策，旧图的入口HOLD和全部封存保持。候选2未选用，不以遮挡解释放宽现有入口验收。
````

### fragment-85521c5595adbfab4b6978bb22f86f619d426722c4fef173889f7946c9b323f3

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `godot/labs/skeleton_lab/STATUS.md` added:3；`03c388ef29015fd672d2f084a3756c804d2b7768` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A150拒绝原北立面B，北向完整裁剪模型经独立几何复核后进入展示/资源契约规划。24像素新增留白仅适用40高度模型；现行源、玩法和验收不变，无新图或运行时/Human通过。
````

### fragment-3e42641103aa39c3709fe42115f7820f35fbd59351b71921be617c76e51616af

来源：`2f22323148ac20857af3f0600a4b524146f284ab` `godot/labs/skeleton_lab/STATUS.md` added:21；`03c388ef29015fd672d2f084a3756c804d2b7768` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步起草仅面向该640×448完整裁剪的北向诊断展示与资源契约：冻结半开坐标/锚点/留白、实际屋面高度、默认与进入态、连接器方向、提示与角色正立、遮挡和输入/命中映射边界；列明现行源元数据、PNG/元数据校验器及测试的后继要求。独立复核通过后才另封像素范围与单次诊断租约，不能直接旋转现有PNG或只转建筑而保留旧道路。原272×256源、中央遮挡、保留区和所有像素继续受现行契约约束；实际世界门路、楼层、碰撞、保存及Report/Event不变。该裁剪的数学模型不等于整镇相机变更，推广可能涉及广泛重绘；候选2的遮挡入口验收改写未选用，守卫式入口及两种官署提示要求不放宽。历史适用性、精细材质与源目录仍另审。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及北向全场景诊断展示与资源契约规划；作者、独立REFUTE和Git QA分开复核。
````

### fragment-86efead7266c1a15af51f0b684cd043163bbfb45bb00cb937e0d09d837e0dca3

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/BACKLOG.md` added:8；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/BACKLOG.md` removed:8。

````text
- [x] A151-C: A151[离线诊断契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a151-diagnostic-contract-20260910/CONTRACT.md)与[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a151-refute-20260910/CONTRACT_REVIEW.json)明确了640×448完整裁剪的连续四坡面、源锚点及默认/进入态。新工程模型檐高40、中央脊高56；连续面先投影再按像素中心填充，共46,592屋面像素，重算后顶部新增留白仍为24，不是沿用均高40的结论。新272×280诊断源整图放置，region[8,32,256,240]只作地面锚点，不能裁掉上方屋面。新16×40连接器在[320,232]承担24高不透明墙面门口及16高地面门槛；外观/遮盖图让出精确384墙面像素，最终合成仍完整遮住46,592核心像素。进入态撤去墙面门口、外观和遮盖图，仅保留同一地面门槛与规范一楼。两种提示和默认入口仍待视觉识别。契约仅准有限配方规划；无PNG、源采用、交互/人物遮挡实现或运行时/Human证据。
- [ ] A113-I: root下一步按该离线契约核对1120格实际使用的各类地面/地板素材朝向与光向，并冻结新外观、坡顶、正立提示及16×40连接器的有限原创配方和调色板；逐项固定源哈希、RGBA、默认/进入态组合及PNG/元数据反例，独立审完后再签单次诊断范围。旧A48门块、A147支承和原整图不得直接旋转或重绑。人物加入前须另审正立朝向与近墙/远墙/门口/室内遮挡；解析逆映射不等于输入实现。当前272×256源、中央遮挡校验、绑定、实际门路/楼层/碰撞/保存及Report/Event不改；新格式未接入现行catalog，无整镇相机采用。历史适用性、精细材质、两种身份提示及整套源准入仍独立待审。
````

### fragment-632236ba2833b26035e11adf3e05301a3e1f0eda90a70b03de5da5b4be8a018b

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/EXEC_PLAN.md` added:6；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A151输入为 `2f22323148ac20857af3f0600a4b524146f284ab` / tree `459bb0de7ff0da74225a507dfefba914bc3559d2`，继续复用现有隔离分支与Draft PR #87。
- A151离线诊断契约: A151[离线诊断契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a151-diagnostic-contract-20260910/CONTRACT.md)与[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a151-refute-20260910/CONTRACT_REVIEW.json)明确了640×448完整裁剪的连续四坡面、源锚点及默认/进入态。新工程模型檐高40、中央脊高56；连续面先投影再按像素中心填充，共46,592屋面像素，重算后顶部新增留白仍为24，不是沿用均高40的结论。新272×280诊断源整图放置，region[8,32,256,240]只作地面锚点，不能裁掉上方屋面。新16×40连接器在[320,232]承担24高不透明墙面门口及16高地面门槛；外观/遮盖图让出精确384墙面像素，最终合成仍完整遮住46,592核心像素。进入态撤去墙面门口、外观和遮盖图，仅保留同一地面门槛与规范一楼。两种提示和默认入口仍待视觉识别。契约仅准有限配方规划；无PNG、源采用、交互/人物遮挡实现或运行时/Human证据。
````

### fragment-21805a8f7dba7c8edcb2ad3f89b0eaaa9a4ec50b2631a66411fe124a9f22a335

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/EXEC_PLAN.md` added:9；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步按该离线契约核对1120格实际使用的各类地面/地板素材朝向与光向，并冻结新外观、坡顶、正立提示及16×40连接器的有限原创配方和调色板；逐项固定源哈希、RGBA、默认/进入态组合及PNG/元数据反例，独立审完后再签单次诊断范围。旧A48门块、A147支承和原整图不得直接旋转或重绑。人物加入前须另审正立朝向与近墙/远墙/门口/室内遮挡；解析逆映射不等于输入实现。当前272×256源、中央遮挡校验、绑定、实际门路/楼层/碰撞/保存及Report/Event不改；新格式未接入现行catalog，无整镇相机采用。历史适用性、精细材质、两种身份提示及整套源准入仍独立待审。
````

### fragment-e0e45624d9999990111cca6e4a92e2d0d880516554e4df55fa7a2d23e7838414

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/EXEC_PLAN.md` added:12；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A151将诊断契约待起草改为独立复核通过及有限配方Ready；明确连续脊高56的实际留白、连接器分层和整图锚点；保留公共旧规则、原源及参考/失败证据；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-bb5618d0e12e10f448bbc02a62b3c5d7e00dcded16045a77ac9eaddf1a681630

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A151北向离线诊断契约经独立复核：连续坡面檐40/脊56重算得24像素留白，16×40连接器补足墙面遮挡并区分默认/进入态。仅准有限方向素材配方规划；当前源/公共校验不变，无新图、源采用或运行时/Human通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-5a4b68d9bfd3be1aefd4c9216d730498f801601a30ffcb0712206f7014f2ca70

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:29；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:29。

````text
- [x] A151独立离线诊断契约及几何复核完成：连续坡面、整图锚点、16×40连接器分层、组合遮挡和默认/进入态固定；旧B拒绝保持。
- [ ] root清点裁剪内方向素材并冻结有限原创配方、调色板及PNG/元数据反例，再审单次诊断范围；不重绑旧图、不跳过人物遮挡与历史/材质验收。
````

### fragment-7a66f56c663a31ec7259502291293722fa87bb830124eea26bb045c61a56d33e

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 北向诊断契约已审，方向素材待配方（A151）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-e012b70351cf3bbd82c5f4e2188b1f59dfeb1f3584d96a65737707f22871f674

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`03c388ef29015fd672d2f084a3756c804d2b7768` `godot/labs/skeleton_lab/STATUS.md` added:17；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`790c1a032e371316a997d198ec9f893b68d29f0e` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A151[离线诊断契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a151-diagnostic-contract-20260910/CONTRACT.md)与[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a151-refute-20260910/CONTRACT_REVIEW.json)明确了640×448完整裁剪的连续四坡面、源锚点及默认/进入态。新工程模型檐高40、中央脊高56；连续面先投影再按像素中心填充，共46,592屋面像素，重算后顶部新增留白仍为24，不是沿用均高40的结论。新272×280诊断源整图放置，region[8,32,256,240]只作地面锚点，不能裁掉上方屋面。新16×40连接器在[320,232]承担24高不透明墙面门口及16高地面门槛；外观/遮盖图让出精确384墙面像素，最终合成仍完整遮住46,592核心像素。进入态撤去墙面门口、外观和遮盖图，仅保留同一地面门槛与规范一楼。两种提示和默认入口仍待视觉识别。契约仅准有限配方规划；无PNG、源采用、交互/人物遮挡实现或运行时/Human证据。
````

### fragment-3b613f22834b412dbb1127bb1f1afacc6dfa2b43280adaa6a7014881458c60fa

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步按该离线契约核对1120格实际使用的各类地面/地板素材朝向与光向，并冻结新外观、坡顶、正立提示及16×40连接器的有限原创配方和调色板；逐项固定源哈希、RGBA、默认/进入态组合及PNG/元数据反例，独立审完后再签单次诊断范围。旧A48门块、A147支承和原整图不得直接旋转或重绑。人物加入前须另审正立朝向与近墙/远墙/门口/室内遮挡；解析逆映射不等于输入实现。当前272×256源、中央遮挡校验、绑定、实际门路/楼层/碰撞/保存及Report/Event不改；新格式未接入现行catalog，无整镇相机采用。历史适用性、精细材质、两种身份提示及整套源准入仍独立待审。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-76d644d141042d3fa9022015f22d1edb528ab31e5962e2b23c13f9525fc4c0b2

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
A151已冻结供有限配方规划的独立离线诊断格式：新画布/锚点、连续四坡面和16×40连接器拥有各自明确职责；默认墙面让出的384像素由连接器全不透明补足，进入态不保留该墙面门口。该格式没有运行时binding或导入适配器，不能据此修改上表A140旧实验或现行公共272×256/核心遮挡规则。当前源像素与既有保护域保持；几何契约通过不授予新图、旧PNG旋转或源采用。
````

### fragment-0c49943d851e422641fc16d95b130344adfbda5cb3302fe4f2e8bd495a0ccbb2

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B的高度/入口矛盾经A149审查后，A150已拒绝原布局；A151以独立离线契约冻结连续坡面和入口分层，仅进入有限配方规划。旧图入口HOLD和封存保留，候选2的验收放宽未采用。
````

### fragment-ab3814791c67b76fba28370221650fc4a2a61ce8ea78e0f261fd28d67a65a1bd

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `godot/labs/skeleton_lab/STATUS.md` added:3；`790c1a032e371316a997d198ec9f893b68d29f0e` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A151北向离线诊断契约经独立复核：连续坡面檐40/脊56重算得24像素留白，16×40连接器补足墙面遮挡并区分默认/进入态。仅准有限方向素材配方规划；当前源/公共校验不变，无新图、源采用或运行时/Human通过。
````

### fragment-ecb3d5fd7fd06e40b5d391ea94831f69552ed4ed337de5365bf70c1872148566

来源：`03c388ef29015fd672d2f084a3756c804d2b7768` `godot/labs/skeleton_lab/STATUS.md` added:21；`790c1a032e371316a997d198ec9f893b68d29f0e` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步按该离线契约核对1120格实际使用的各类地面/地板素材朝向与光向，并冻结新外观、坡顶、正立提示及16×40连接器的有限原创配方和调色板；逐项固定源哈希、RGBA、默认/进入态组合及PNG/元数据反例，独立审完后再签单次诊断范围。旧A48门块、A147支承和原整图不得直接旋转或重绑。人物加入前须另审正立朝向与近墙/远墙/门口/室内遮挡；解析逆映射不等于输入实现。当前272×256源、中央遮挡校验、绑定、实际门路/楼层/碰撞/保存及Report/Event不改；新格式未接入现行catalog，无整镇相机采用。历史适用性、精细材质、两种身份提示及整套源准入仍独立待审。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git、方向素材清点及有限原创配方范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-fdceb541d44e52ad651b7de59be4244529423fd6da995c44571dba3a41e61fdf

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/BACKLOG.md` added:8；`ef154239e087f9d149eab656c82f6b599862530d` `docs/BACKLOG.md` removed:8。

````text
- [x] A152-P: A152清点并实看九张既有原图后，按封存387项配方完成一次离线诊断：六个新源及默认/进入态两张640×448总览，见[默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)、[进入图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/entered.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-refute-20260910/RENDER_REVIEW.json)。1120格地面、240格建筑与174可达格经离线核对，六源逐像素RGB/alpha、两态各1123项放置记录和唯一连接器均通过；这些不是Godot运行证据。八图原尺寸实看确认屋面/墙面分离及门口接道路改善；右侧三格框仍像窗格，左侧空板泛化，官署身份HOLD。正立家具可见但架柜功能示意且重叠；规范清除实际删去0个已绘像素，不归因为裁切缺陷。八PNG只是诊断证据，无源采用、历史/精细材质、人物遮挡、运行时或Human通过。
- [ ] A113-I: root下一步仅冻结右侧36×28提示物的有限修订配方：保留位置、调色板和不透明遮挡约束，先让承托及挂接结构与背墙分离，检验能否读作空置器具架。配方独立审完后另定一次诊断范围；原尺寸默认总览须在无文字提示时排除窗格、栅栏和人物，仍需标签解释则继续HOLD并考虑不同轮廓。左侧空板与室内架柜辨识另立范围，不靠细节追加掩盖问题。当前源/公共规则及真实门路、楼层、碰撞、保存、Report/Event不改，新格式不接入catalog。人物朝向/遮挡、历史适用性、精细材质和完整源准入仍待审；运行时/Human未执行。
````

### fragment-4c8405e643703c7d3824fda221cfb8fd8f14050d192e18a67691464371c4455c

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/EXEC_PLAN.md` added:6；`ef154239e087f9d149eab656c82f6b599862530d` `docs/EXEC_PLAN.md` removed:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A152输入为 `03c388ef29015fd672d2f084a3756c804d2b7768` / tree `2f7eff71a6d759d78122dca2e9d776a86ea8e359`，继续复用现有隔离分支与Draft PR #87。
- A152方向素材与诊断配方: A152清点并实看九张既有原图后，按封存387项配方完成一次离线诊断：六个新源及默认/进入态两张640×448总览，见[默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)、[进入图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/entered.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-refute-20260910/RENDER_REVIEW.json)。1120格地面、240格建筑与174可达格经离线核对，六源逐像素RGB/alpha、两态各1123项放置记录和唯一连接器均通过；这些不是Godot运行证据。八图原尺寸实看确认屋面/墙面分离及门口接道路改善；右侧三格框仍像窗格，左侧空板泛化，官署身份HOLD。正立家具可见但架柜功能示意且重叠；规范清除实际删去0个已绘像素，不归因为裁切缺陷。八PNG只是诊断证据，无源采用、历史/精细材质、人物遮挡、运行时或Human通过。
````

### fragment-ea98e45846138321c8de0e19619d1b2c29fc6c24fa5cc3177760321daac592d8

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/EXEC_PLAN.md` added:9；`ef154239e087f9d149eab656c82f6b599862530d` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步仅冻结右侧36×28提示物的有限修订配方：保留位置、调色板和不透明遮挡约束，先让承托及挂接结构与背墙分离，检验能否读作空置器具架。配方独立审完后另定一次诊断范围；原尺寸默认总览须在无文字提示时排除窗格、栅栏和人物，仍需标签解释则继续HOLD并考虑不同轮廓。左侧空板与室内架柜辨识另立范围，不靠细节追加掩盖问题。当前源/公共规则及真实门路、楼层、碰撞、保存、Report/Event不改，新格式不接入catalog。人物朝向/遮挡、历史适用性、精细材质和完整源准入仍待审；运行时/Human未执行。
````

### fragment-71e2080f7c72a1818b4ae8220c253ccc3dbe2992d43aa33bf3b3ed31b3bf96b3

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/EXEC_PLAN.md` added:12；`ef154239e087f9d149eab656c82f6b599862530d` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A152把方向清点和诊断待办改为已完成的单次八PNG及独立复验，分别记录入口改善、提示物/家具辨识HOLD与实际零裁切丢像素；下一步限于器具架配方，保留旧公共规则、原图与封存；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-adff1818a3eda7bf53fbcbd95b8554504673802ad1a1b9cae1f2a758d639e49d

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A152完成387项固定配方的单次八PNG诊断，逐像素RGB/alpha和两态放置复验通过，八图原尺寸实看。屋面/门路衔接改善；右侧像窗格、左板泛化、架柜重叠，身份HOLD。没有实际裁切丢像素；源采用、历史/材质及运行时/Human仍未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-1eabe3c3340fce33e5a32919c5aa741d7065e38c070260028376242f27b0fe5a

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:29；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:29。

````text
- [x] A152方向清点、有限配方、受限代码审查、一次八PNG诊断及独立逐像素/原尺寸复核完成；1120格地面与174离线可达格保持，门路衔接改善。
- [ ] root先冻结右侧36×28器具架辨识的有限修订配方；独立审完再定单次诊断，以无文字提示的原尺寸默认总览排除窗格/栅栏/人物读法。左板和室内架柜另立范围，整体身份仍HOLD。
````

### fragment-eb02cac47f755ebf5672facbb49be09427e06ba1432e5cb5665bb9f97d57522f

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 单次诊断已审，入口衔接改善、身份HOLD（A152）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-0b55690fc87a454bf61723aecff590d662339008d7e49dc1b2109b019e120516

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`790c1a032e371316a997d198ec9f893b68d29f0e` `godot/labs/skeleton_lab/STATUS.md` added:17；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A152清点并实看九张既有原图后，按封存387项配方完成一次离线诊断：六个新源及默认/进入态两张640×448总览，见[默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)、[进入图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/entered.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-refute-20260910/RENDER_REVIEW.json)。1120格地面、240格建筑与174可达格经离线核对，六源逐像素RGB/alpha、两态各1123项放置记录和唯一连接器均通过；这些不是Godot运行证据。八图原尺寸实看确认屋面/墙面分离及门口接道路改善；右侧三格框仍像窗格，左侧空板泛化，官署身份HOLD。正立家具可见但架柜功能示意且重叠；规范清除实际删去0个已绘像素，不归因为裁切缺陷。八PNG只是诊断证据，无源采用、历史/精细材质、人物遮挡、运行时或Human通过。
````

### fragment-2761902766e6ced2eb7aa751715b8232932a874d4c9afcafdac6fa918c1593e3

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步仅冻结右侧36×28提示物的有限修订配方：保留位置、调色板和不透明遮挡约束，先让承托及挂接结构与背墙分离，检验能否读作空置器具架。配方独立审完后另定一次诊断范围；原尺寸默认总览须在无文字提示时排除窗格、栅栏和人物，仍需标签解释则继续HOLD并考虑不同轮廓。左侧空板与室内架柜辨识另立范围，不靠细节追加掩盖问题。当前源/公共规则及真实门路、楼层、碰撞、保存、Report/Event不改，新格式不接入catalog。人物朝向/遮挡、历史适用性、精细材质和完整源准入仍待审；运行时/Human未执行。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-6e3c9c1f9a3243388755eec177967d5aa55222f2a544584487ed97345b745843

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
A152在A151独立离线格式内执行封存有限配方，生成新外观、遮盖图、地板、正立家具、16×40连接器和16×16地面边界示意。两种地面原始内容保持声明的屏幕纹理方向，28格旧方向边界以新占位示意替代；旧PNG和A48未旋转、抽取家具或重绑。默认入口384墙面像素由不透明连接器补足，进入态仅留同一地面门槛。逐像素与状态复验通过，原尺寸入口连续性改善但两种身份提示和架柜功能未通过。当前272×256公共源/核心遮挡规则、旧实验和源像素保持，六源不接入catalog。
````

### fragment-c5c994f6ddba65b8f6c1292ffced154db048fba59c7fd1a13bb329cb2f0fb699

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。新诊断的门口衔接改善不改写旧图入口HOLD，也不解除官署身份HOLD；全部封存保留，候选2的验收放宽未采用。
````

### fragment-0b6152d34523cf89c9b9da11db203a6d7b3f2f8cb4c5e4186bcf093afb8d58df

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `godot/labs/skeleton_lab/STATUS.md` added:3；`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A152完成387项固定配方的单次八PNG诊断，逐像素RGB/alpha和两态放置复验通过，八图原尺寸实看。屋面/门路衔接改善；右侧像窗格、左板泛化、架柜重叠，身份HOLD。没有实际裁切丢像素；源采用、历史/材质及运行时/Human仍未通过。
````

### fragment-1dd9b918b0d5bccf6974cf51ce37e17b12b6ef9f44d6141278be1135e9d0bb15

来源：`790c1a032e371316a997d198ec9f893b68d29f0e` `godot/labs/skeleton_lab/STATUS.md` added:21；`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步仅冻结右侧36×28提示物的有限修订配方：保留位置、调色板和不透明遮挡约束，先让承托及挂接结构与背墙分离，检验能否读作空置器具架。配方独立审完后另定一次诊断范围；原尺寸默认总览须在无文字提示时排除窗格、栅栏和人物，仍需标签解释则继续HOLD并考虑不同轮廓。左侧空板与室内架柜辨识另立范围，不靠细节追加掩盖问题。当前源/公共规则及真实门路、楼层、碰撞、保存、Report/Event不改，新格式不接入catalog。人物朝向/遮挡、历史适用性、精细材质和完整源准入仍待审；运行时/Human未执行。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及右侧器具架辨识的有限后继配方范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-592276f784ebc7b552ed99f7b296ddb287d8cf1d7f3e1d18834199833ceaffde

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/BACKLOG.md` added:6；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。 A153补看故宫龙首衣架，只作结构比较，非壁挂器具架或官署形制依据。禁止连带提升源采用或成品验收。
````

### fragment-375dedce7c64b370e11d0f70b21306b482771eab63ccec6865ca9188b82ccb3e

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/BACKLOG.md` added:8；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/BACKLOG.md` removed:8。

````text
- [x] A153-R: A153按独立已审16项配方完成一次局部诊断，仅生成遮盖图与640×448默认总览，见[新默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-rack-diagnostic-study-20260910/default.png)、[原默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-refute-20260910/RENDER_REVIEW.json)。每图只在1008像素允许域内改变672个RGB像素，全部alpha、域外RGBA、其余五源与进入态保持；规范1120+3项组合与唯一连接器复验通过。原尺寸已知上下文比较显示封闭窗格轮廓消失，现在可见短挂轨、挂钩与独立搁板，但仍像泛化墙面五金或小符号，不能独立识别为执勤器具，提示及整体官署身份HOLD。A152屋面/入口衔接改善保持；不是盲测或Human验收，无源采用、历史/精细材质、人物遮挡或运行时通过。
- [ ] A113-I: root下一步先复核默认入口与两种提示的整体识别方案：对照A152/A153原尺寸图，明确空板与空挂件各自能否表达可辨的官署用途；不能把两个泛化装饰相加当作两种官署提示。若现有类别不足，提出一种有用途/构造依据的替代线索、精确差分域与拒绝条件，独立审完再定制作范围。此时不继续微调三枚短钩，左板、室内架柜与精细材质实作分别另立范围。当前源/公共规则、真实门路、楼层、碰撞、保存及Report/Event保持，新格式不接入catalog；人物遮挡、历史适用性、完整源准入及运行时/Human仍待审。
````

### fragment-acf95a38aa1dd5cd7343c3aa1c217be5e91cdc65a8d2acdb2f7a12d950a14f13

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/EXEC_PLAN.md` added:6。

````text
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A153输入为 `790c1a032e371316a997d198ec9f893b68d29f0e` / tree `d942c9afaf7335b1edf497a96cc2ceb102f63bc5`，继续复用现有隔离分支与Draft PR #87。
- A153器具架辨识: A153按独立已审16项配方完成一次局部诊断，仅生成遮盖图与640×448默认总览，见[新默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-rack-diagnostic-study-20260910/default.png)、[原默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-refute-20260910/RENDER_REVIEW.json)。每图只在1008像素允许域内改变672个RGB像素，全部alpha、域外RGBA、其余五源与进入态保持；规范1120+3项组合与唯一连接器复验通过。原尺寸已知上下文比较显示封闭窗格轮廓消失，现在可见短挂轨、挂钩与独立搁板，但仍像泛化墙面五金或小符号，不能独立识别为执勤器具，提示及整体官署身份HOLD。A152屋面/入口衔接改善保持；不是盲测或Human验收，无源采用、历史/精细材质、人物遮挡或运行时通过。
````

### fragment-3475689d1c2ae57200a326cac0916d7570888c23c0f3ef13fc521feaf9d532cf

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/EXEC_PLAN.md` added:9。

````text
- Ready · owner root: root下一步先复核默认入口与两种提示的整体识别方案：对照A152/A153原尺寸图，明确空板与空挂件各自能否表达可辨的官署用途；不能把两个泛化装饰相加当作两种官署提示。若现有类别不足，提出一种有用途/构造依据的替代线索、精确差分域与拒绝条件，独立审完再定制作范围。此时不继续微调三枚短钩，左板、室内架柜与精细材质实作分别另立范围。当前源/公共规则、真实门路、楼层、碰撞、保存及Report/Event保持，新格式不接入catalog；人物遮挡、历史适用性、完整源准入及运行时/Human仍待审。
````

### fragment-ec9dcbaa7221862398eb1e51a7435ad20271269169c7bc36dc3c3a188cd24f10

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/EXEC_PLAN.md` added:12；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A153将器具架配方待办改为单次两PNG及独立复核结果，区分窗格消除与执勤用途HOLD；补入故宫衣架实看、缺失构件及用途边界，下一步转向提示组合可辨性复核，保留封存与旧公共规则；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-b34ec51544bc4b372859af29f5d7642be89d89023ac3c36638b8b4360df571ed

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。 A153补看故宫龙首衣架，只作结构比较，非壁挂器具架或官署形制依据。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A153单次局部诊断生成两PNG，各改变672个RGB像素；全部alpha、域外、其他源和进入态保持，独立复验通过。原尺寸已知上下文比较可见挂轨/短钩/搁板，封闭窗框已去除，但泛化五金不能证明执勤用途，身份HOLD。无盲测、源采用或运行时/Human通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-9944c8ed5b4e3b83a78354bf11ced7e13627f56942037090b43a62484208a6e7

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:10；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:10。

````text
- [x] A129 PEM参考观察保持；A149验证公开HTTP读取及同字节校验，并补看Met 29.80.2官方单张原图。仅记录构件深度/层级，不借用黄釉龙纹或皇室等级；其他参考与生产验收不连带通过。 A153另实看故宫龙首衣架并独立核对缺失构件与用途限制；只作结构比较，未引入已封存配方。
````

### fragment-04920f623b75271aafeb604c73cb50b31d82a5e55a25bed6aa2001e6aa5be253

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:29。

````text
- [x] A153的16项局部配方、受限代码及一次两PNG诊断完成独立复核；1008允许域内各改变672个RGB像素，全部alpha/域外/其他源/进入态保持，封闭窗格轮廓消失。
- [ ] root复核默认入口与两种提示的整体识别方案，先明确用途、构造依据及替代线索的差分域；泛化空板和挂件不得直接计作两种官署提示，不继续追加短钩细节或放行整体身份。
````

### fragment-0e83c97344af69bfaa21247dbc7c1a2b7767e04f4e3ef8a5f0e152cbc9858117

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 窗格轮廓已消除，执勤提示仍HOLD（A153）**：已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。
````

### fragment-90433ceabbee4cbc6fe39baae092e43e559d26535026291134d118a70d825003

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。 A153另实看故宫新00153218衣架的918×1024官方图；只作木架结构的比较观察，不为壁挂短钩或官署用途提供依据，见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-integration-20260910/DPM_RACK_REFERENCE.json)。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-9f6d5f02f21dc8d6957c76a0f6c9ec075ade15b7c94ccfa8c17a918b19af0a3e

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` added:17；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A153按独立已审16项配方完成一次局部诊断，仅生成遮盖图与640×448默认总览，见[新默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-rack-diagnostic-study-20260910/default.png)、[原默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-refute-20260910/RENDER_REVIEW.json)。每图只在1008像素允许域内改变672个RGB像素，全部alpha、域外RGBA、其余五源与进入态保持；规范1120+3项组合与唯一连接器复验通过。原尺寸已知上下文比较显示封闭窗格轮廓消失，现在可见短挂轨、挂钩与独立搁板，但仍像泛化墙面五金或小符号，不能独立识别为执勤器具，提示及整体官署身份HOLD。A152屋面/入口衔接改善保持；不是盲测或Human验收，无源采用、历史/精细材质、人物遮挡或运行时通过。
````

### fragment-2b3c65af3e871f64eb2fccd421539d00f19a78aff95ac642f405d5445c2e1a27

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步先复核默认入口与两种提示的整体识别方案：对照A152/A153原尺寸图，明确空板与空挂件各自能否表达可辨的官署用途；不能把两个泛化装饰相加当作两种官署提示。若现有类别不足，提出一种有用途/构造依据的替代线索、精确差分域与拒绝条件，独立审完再定制作范围。此时不继续微调三枚短钩，左板、室内架柜与精细材质实作分别另立范围。当前源/公共规则、真实门路、楼层、碰撞、保存及Report/Event保持，新格式不接入catalog；人物遮挡、历史适用性、完整源准入及运行时/Human仍待审。 **Following**：若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-c9ce47088c92e07fc766516ba771b9828b30d3c2b4162aadc9980bd4ea0f3dbc

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第36行；UTF-8 SHA256 `c9ce47088c92e07fc766516ba771b9828b30d3c2b4162aadc9980bd4ea0f3dbc`。

### fragment-830f8a3254ba76f206757a9fa8f48bbfa2448f3b498833e11fd62d9ec856c622

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。
````

### fragment-096314d5cafed6296d44ae89699a1b30f56c2a589348c8dfa9ef7f60d39330e1

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:55；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:55。

````text
故宫《清明上河图》与Met《康熙南巡图》仍为**文字已核对、图像尚未检视**。Met 29.80.2在A149补齐单张官方原图实看，PEM附件已在A129检视；各来源状态分列，不能升级为全部来源、源采用或成品视觉通过。 A153实看故宫新00153218衣架官方图，并保留其卧室用途、皇家装饰及缺失构件的限制；该参考没有进入此前已封存的A153配方。
````

### fragment-e6745b677a9eb4f4282a6229ecfe00c790da51a75ce32799ce1416d1816b55ff

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:61。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第77行；UTF-8 SHA256 `e6745b677a9eb4f4282a6229ecfe00c790da51a75ce32799ce1416d1816b55ff`。

### fragment-98e2da1cfd3e3ea120871bf4655b3e67ff6ab39869ae8b4669e3eaba04a1ce29

来源：`ef154239e087f9d149eab656c82f6b599862530d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:75。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第92行；UTF-8 SHA256 `98e2da1cfd3e3ea120871bf4655b3e67ff6ab39869ae8b4669e3eaba04a1ce29`。

### fragment-bfe94811c0c9b8c1d3dcfe50d73d8f334606a22c832d73d32f794ea31c8a2e8b

来源：`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` added:3；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A153单次局部诊断生成两PNG，各改变672个RGB像素；全部alpha、域外、其他源和进入态保持，独立复验通过。原尺寸已知上下文比较可见挂轨/短钩/搁板，封闭窗框已去除，但泛化五金不能证明执勤用途，身份HOLD。无盲测、源采用或运行时/Human通过。
````

### fragment-5be71d3bdd11024c13f25f700e88a2a3769900285015e5715197666d98c837c6

来源：`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` added:9；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。 A153另实看故宫新00153218衣架的918×1024官方图；只作木架结构的比较观察，不为壁挂短钩或官署用途提供依据，见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-integration-20260910/DPM_RACK_REFERENCE.json)。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-5ee8319c5a3ca720feeebb9416ca73a723e47c9bb4d6768b58e06bc8d00022d5

来源：`ef154239e087f9d149eab656c82f6b599862530d` `godot/labs/skeleton_lab/STATUS.md` added:21；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步先复核默认入口与两种提示的整体识别方案：对照A152/A153原尺寸图，明确空板与空挂件各自能否表达可辨的官署用途；不能把两个泛化装饰相加当作两种官署提示。若现有类别不足，提出一种有用途/构造依据的替代线索、精确差分域与拒绝条件，独立审完再定制作范围。此时不继续微调三枚短钩，左板、室内架柜与精细材质实作分别另立范围。当前源/公共规则、真实门路、楼层、碰撞、保存及Report/Event保持，新格式不接入catalog；人物遮挡、历史适用性、完整源准入及运行时/Human仍待审。 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。 root负责文档/Git及默认身份提示组合的有限方案复核；作者、独立REFUTE和Git QA分开复核。
````

### fragment-5bf2601d8281cc5fd6245cb70e1b4e38b5c8d3ffb10062bbd8e59207f89a4f47

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/BACKLOG.md` added:3；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/BACKLOG.md` removed:3。

````text
## Current A155 — Civic cue feasibility and support scope (2026-09-10)
````

### fragment-ef7fb347a00450fe7a5afac6e7e9c04fc4902cbccee2b623bc954caf208a56b0

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/BACKLOG.md` added:6；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。 A153补看故宫龙首衣架，只作结构比较，非壁挂器具架或官署形制依据。 A155补看现代县衙门侧鼓官方照片；底脚深度、年代与本地适用性仍未确定。禁止连带提升源采用或成品验收。
````

### fragment-477ac6401ebf9bd459c85d824421e9b869f6bd0723269b7779c527be049c3707

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/BACKLOG.md` added:8；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/BACKLOG.md` removed:8。

````text
- [x] A155-F: A155已复核默认入口、空板与挂件的组合：要求两种可辨的不同用途共同支持官署身份，不要求单件物品独自唯一识别六扇门；两个泛化装饰仍不合格。已实看内乡县政府发布的县衙照片，并核对门前鼓的用途记录，形成[单一门侧鼓候选](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-civic-cue-feasibility-20260910/PROPOSAL.md)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-refute-20260910/PROPOSAL_REVIEW.json)。56×36、2016像素仅为拟议RGB包围域；照片下部支架被栏杆遮挡，零深度足点未获验证，且落地鼓架不在现有仅限墙面挂件的职责内。仅采用参考观察与后继问题，不放行配方或绘图。A152/A153形体改善保持，守卫式入口、第二提示和整体身份仍HOLD；本轮无新PNG、源采用、历史/材质或运行时/Human通过。
- [ ] A113-I: root下一步先冻结门侧鼓的支承投影与图层职责后继：按A151坐标核对地面占用、足点深度、遮挡及cover/exterior归属，不能用二维框可容纳证明落地支架可行，也不能把支架改为壁挂或缩短底脚。独立审查通过后才另定有限原创配方；现有56×36域不授权制作或alpha扩张。左侧空板、守卫式入口及第二种用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。
````

### fragment-4a97a52ddf96a52870077fc6c41432143996c8f16687348e5fb2f9caa05a034a

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 已按2026-09-09用户要求加入艺术参考、时代一致性及精细纹理标准。A111屋面配方保留为已审形体实验；它尚无精细材质纹理和历史参考依据，不能作为成品美术验收，A112的直接制作顺序已由参考与材质复核取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A153输入为 `790c1a032e371316a997d198ec9f893b68d29f0e` / tree `d942c9afaf7335b1edf497a96cc2ceb102f63bc5`，继续复用现有隔离分支与Draft PR #87。
- A153器具架辨识: A153按独立已审16项配方完成一次局部诊断，仅生成遮盖图与640×448默认总览，见[新默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-rack-diagnostic-study-20260910/default.png)、[原默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a152-north-diagnostic-study-20260910/default.png)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-refute-20260910/RENDER_REVIEW.json)。每图只在1008像素允许域内改变672个RGB像素，全部alpha、域外RGBA、其余五源与进入态保持；规范1120+3项组合与唯一连接器复验通过。原尺寸已知上下文比较显示封闭窗格轮廓消失，现在可见短挂轨、挂钩与独立搁板，但仍像泛化墙面五金或小符号，不能独立识别为执勤器具，提示及整体官署身份HOLD。A152屋面/入口衔接改善保持；不是盲测或Human验收，无源采用、历史/精细材质、人物遮挡或运行时通过。
````

### fragment-9c695b3a45ca6ad3ce997720255eb2b335a7d8e8f890f335e11f18a43cfccea5

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/EXEC_PLAN.md` added:5；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 当前推进六扇门默认身份的参考与支承范围核对；官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A155输入为 `ef154239e087f9d149eab656c82f6b599862530d` / tree `4ffb91cf5611fd4f676151c2ff8af2f1c1538530`，继续复用现有隔离分支与Draft PR #87。
- A155默认身份与支承范围: A155已复核默认入口、空板与挂件的组合：要求两种可辨的不同用途共同支持官署身份，不要求单件物品独自唯一识别六扇门；两个泛化装饰仍不合格。已实看内乡县政府发布的县衙照片，并核对门前鼓的用途记录，形成[单一门侧鼓候选](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-civic-cue-feasibility-20260910/PROPOSAL.md)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-refute-20260910/PROPOSAL_REVIEW.json)。56×36、2016像素仅为拟议RGB包围域；照片下部支架被栏杆遮挡，零深度足点未获验证，且落地鼓架不在现有仅限墙面挂件的职责内。仅采用参考观察与后继问题，不放行配方或绘图。A152/A153形体改善保持，守卫式入口、第二提示和整体身份仍HOLD；本轮无新PNG、源采用、历史/材质或运行时/Human通过。
````

### fragment-ff8306029f77148189adc3b2ec543feb0b530be179828fb8bd5f42f58546c094

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步先复核默认入口与两种提示的整体识别方案：对照A152/A153原尺寸图，明确空板与空挂件各自能否表达可辨的官署用途；不能把两个泛化装饰相加当作两种官署提示。若现有类别不足，提出一种有用途/构造依据的替代线索、精确差分域与拒绝条件，独立审完再定制作范围。此时不继续微调三枚短钩，左板、室内架柜与精细材质实作分别另立范围。当前源/公共规则、真实门路、楼层、碰撞、保存及Report/Event保持，新格式不接入catalog；人物遮挡、历史适用性、完整源准入及运行时/Human仍待审。
- Following: 若新增纹理、颜色或构造要求超出A111配方，另立后继范围并保留旧实验，不静默改配方或扩大保护域。只有范围与来源核对通过后才另派制作、独立技术及原尺寸视觉审查；照片可看、公版图像或技术PASS均不等于历史设定、源采用或人工验收。
````

### fragment-62891d98b29a122da72785eadd9dbed5be70ef401708238cf4cb0e2af1e2b0af

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/EXEC_PLAN.md` added:9；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步先冻结门侧鼓的支承投影与图层职责后继：按A151坐标核对地面占用、足点深度、遮挡及cover/exterior归属，不能用二维框可容纳证明落地支架可行，也不能把支架改为壁挂或缩短底脚。独立审查通过后才另定有限原创配方；现有56×36域不授权制作或alpha扩张。左侧空板、守卫式入口及第二种用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。
- Following: 支承与职责后继独立审查通过后，再冻结单一鼓候选的有限配方与原尺寸比较范围；左侧提示、守卫式入口、历史/材质及人物遮挡各自保留判定。照片可见或包围域成立不等于成品、源采用、运行时或Human验收；旧封存与公共规则保持。
````

### fragment-8901841f6646edcccbde11182f3a14b9703643f5356c0f578986dbc47b931686

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/EXEC_PLAN.md` added:12；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A155将已完成的提示组合复核与新参考写入两本手册，澄清联合身份判据并指出落地鼓架与现有墙面职责冲突；五个入口同步为支承/图层后继待审，将笼统的提示复核待办替换为支承/图层后继，明确不继续短钩微调或空板放大，封存证据与未知WIP保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-a7f7d734a6de1e5b619471f8218363da899f566db83440efb97402ae7da14e9f

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。 A153补看故宫龙首衣架，只作结构比较，非壁挂器具架或官署形制依据。 A155补看现代县衙门侧鼓官方照片；底脚深度、年代与本地适用性仍未确定。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A155已复核两种提示的联合身份要求，并实看县衙门侧鼓的官方照片。鼓体与独立支架提供一条有用途依据的候选线索；底脚深度、现有墙面挂件职责与落地物的冲突尚未解决。仅采用参考与问题定义，无新PNG或制作授权；身份、源准入和运行时/Human仍未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-e613caba279d64e204c861bee0fcbfca1ec74082f9eb998b8432aa62925b66c7

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:10。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第10行；UTF-8 SHA256 `e613caba279d64e204c861bee0fcbfca1ec74082f9eb998b8432aa62925b66c7`。

### fragment-05b7e88d54fde1e772e828bdfc9a2882d4c60fb0fe7f4a070d547efbb41df56a

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:30。

````text
- [ ] root复核默认入口与两种提示的整体识别方案，先明确用途、构造依据及替代线索的差分域；泛化空板和挂件不得直接计作两种官署提示，不继续追加短钩细节或放行整体身份。
````

### fragment-f894475eb9ac39c9b8170cc1e71d474382e7e8c86ba5bb925ecbd9bc93497876

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:30。

````text
- [x] A155复核默认提示组合并实看官方县衙照片；门侧鼓作为单一研究候选，几何包围域2016像素且与门区分离，但未证明支架深度或职责准入。
- [ ] root先冻结落地支架的地面投影、遮挡与图层职责后继并独立审查，再定配方；现有仅限墙面挂件的规则不自动容纳落地鼓架。两种不同用途须联合支持官署身份，泛化空板/挂件不能直接计数。
````

### fragment-b2c19c4fb9a4b008214097079d44b5ad39ec9d40881be1c9296c690c79c8d93a

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 门侧鼓仅作为后继研究候选，支承与图层待审（A155）**：当前推进六扇门默认身份的参考与支承范围核对；官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-93dc04c461b9e2c51e3e5a4060ce54522cc6b439c5c6b2488012c270c951a444

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。 A153另实看故宫新00153218衣架的918×1024官方图；只作木架结构的比较观察，不为壁挂短钩或官署用途提供依据，见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-integration-20260910/DPM_RACK_REFERENCE.json)。 A155通过代码实看内乡县政府发布的3996×2499县衙现状照片，见[观察与来源](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-integration-20260910/NEIXIANG_REFERENCE.json)。门侧鼓的圆面、鼓沿与独立支架可见，底脚深度部分被栏杆遮挡；照片不是古代鼓架测绘或本项目朝代依据。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-49399ef23ad9b028f007e6f5fb34507b9173ae411b5f7f140c534b7a6f457dc5

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` added:17；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A155已复核默认入口、空板与挂件的组合：要求两种可辨的不同用途共同支持官署身份，不要求单件物品独自唯一识别六扇门；两个泛化装饰仍不合格。已实看内乡县政府发布的县衙照片，并核对门前鼓的用途记录，形成[单一门侧鼓候选](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-civic-cue-feasibility-20260910/PROPOSAL.md)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-refute-20260910/PROPOSAL_REVIEW.json)。56×36、2016像素仅为拟议RGB包围域；照片下部支架被栏杆遮挡，零深度足点未获验证，且落地鼓架不在现有仅限墙面挂件的职责内。仅采用参考观察与后继问题，不放行配方或绘图。A152/A153形体改善保持，守卫式入口、第二提示和整体身份仍HOLD；本轮无新PNG、源采用、历史/材质或运行时/Human通过。
````

### fragment-1a468eae96eeb0e1b3e03ddec44e3d44c6f954e2322dd0744982e70b60953247

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步先冻结门侧鼓的支承投影与图层职责后继：按A151坐标核对地面占用、足点深度、遮挡及cover/exterior归属，不能用二维框可容纳证明落地支架可行，也不能把支架改为壁挂或缩短底脚。独立审查通过后才另定有限原创配方；现有56×36域不授权制作或alpha扩张。左侧空板、守卫式入口及第二种用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。 **Following**：支承与职责后继独立审查通过后，再冻结单一鼓候选的有限配方与原尺寸比较范围；左侧提示、守卫式入口、历史/材质及人物遮挡各自保留判定。照片可见或包围域成立不等于成品、源采用、运行时或Human验收；旧封存与公共规则保持。
````

### fragment-49218cf48c98cb31e9d0cb3de8976da7a27fe9faf2287beee5701587d6182830

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:36。

````text
空执勤器具架与无字板是继承A45的设计类别，不是已经验证的历史形制或默认身份成品。后继布局必须为两种提示分别冻结位置、比例、轮廓及依据；守卫式入口构图与两种提示分别判定，不能相互重复计数。屋顶可不绘官署家具，但最终默认合成仍必须保留“守卫式公署入口＋至少两种官署提示”的完整义务。
````

### fragment-13007519e9c08e1eb8c8b14a7be4930babd2485fe64828fdc3a036ad9cc7845d

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:36。

````text
A155仅提出门侧鼓研究候选：默认域`[364,220,56,36]`、cover域`[180,220,56,36]`共2016像素，包含旧1008像素提示域；若以后获准，全部alpha及域外RGBA仍须固定。此处没有像素操作或源准入。二维范围成立不等于落地构造成立：照片未显露完整底脚，拟议足点Y256的零深度尚未验证，且本表仍要求提示挂在墙面。须先独立审定支承投影和职责后继，不得把站立鼓架静默视为既有墙面挂件。

空执勤器具架与无字板是继承A45的设计类别，不是已经验证的历史形制或默认身份成品。后继布局必须为两种提示分别冻结位置、比例、轮廓及依据；守卫式入口构图与两种提示分别判定，不能相互重复计数。屋顶可不绘官署家具，但最终默认合成仍必须保留“守卫式公署入口＋至少两种官署提示”的完整义务。A155对这一要求的解释是：两种提示须各有可辨且有依据的不同用途，并与入口共同建立身份，不要求每一件物品单独唯一指认六扇门；这不放宽无文字/无NPC、不同用途及整体身份门，也不准把两个泛化装饰相加计数。
````

### fragment-62bc4029936e66620d389578266df7574f790296e553ef8e519ae65925cab3a8

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:48；`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:48。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。A155补齐一张现代县衙官方照片的实看，形成门侧鼓研究候选；支承与图层职责仍待后继审查，未生成新图。
````

### fragment-690c02bf76818a9a04cc0e3d0569c80a5da6abf7f1895933f0e1257b38163efa

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:57。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第71行；UTF-8 SHA256 `690c02bf76818a9a04cc0e3d0569c80a5da6abf7f1895933f0e1257b38163efa`。

### fragment-f4864a56ca022ac13017d71c42ea0e095a93a30b6f360bff8fb6e6c0259dfe34

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:64。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第78行；UTF-8 SHA256 `f4864a56ca022ac13017d71c42ea0e095a93a30b6f360bff8fb6e6c0259dfe34`。

### fragment-97214912b15ec40f7f5c5cdb0fdb9fe6bc2200a086826fef7b5381f28b712270

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:80。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第94行；UTF-8 SHA256 `97214912b15ec40f7f5c5cdb0fdb9fe6bc2200a086826fef7b5381f28b712270`。

### fragment-8057dcd27a564e47b04b3f06b73e60fdaf7d50712a884f2f71a19b5891649c9d

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` added:3；`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A155已复核两种提示的联合身份要求，并实看县衙门侧鼓的官方照片。鼓体与独立支架提供一条有用途依据的候选线索；底脚深度、现有墙面挂件职责与落地物的冲突尚未解决。仅采用参考与问题定义，无新PNG或制作授权；身份、源准入和运行时/Human仍未通过。
````

### fragment-43ed3f9bda5f81e744fc15d9320e00487bbf8bbdf00c50c55ee4dbcfdeaed713

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` added:7；`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
当前推进六扇门默认身份的参考与支承范围核对；官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-5507c914d1ed5bff6bbac0b9593d5b5e0f12783961adda4e4fc541e4b047e131

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` added:9；`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。 A153另实看故宫新00153218衣架的918×1024官方图；只作木架结构的比较观察，不为壁挂短钩或官署用途提供依据，见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-integration-20260910/DPM_RACK_REFERENCE.json)。 A155通过代码实看内乡县政府发布的3996×2499县衙现状照片，见[观察与来源](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-integration-20260910/NEIXIANG_REFERENCE.json)。门侧鼓的圆面、鼓沿与独立支架可见，底脚深度部分被栏杆遮挡；照片不是古代鼓架测绘或本项目朝代依据。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-a2bb525c906a9ea071e03c777a591ea7f23ebe1d5eb9e8b05b47b1a4ff6ae39d

来源：`77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` `godot/labs/skeleton_lab/STATUS.md` added:21；`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步先冻结门侧鼓的支承投影与图层职责后继：按A151坐标核对地面占用、足点深度、遮挡及cover/exterior归属，不能用二维框可容纳证明落地支架可行，也不能把支架改为壁挂或缩短底脚。独立审查通过后才另定有限原创配方；现有56×36域不授权制作或alpha扩张。左侧空板、守卫式入口及第二种用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。 支承与职责后继独立审查通过后，再冻结单一鼓候选的有限配方与原尺寸比较范围；左侧提示、守卫式入口、历史/材质及人物遮挡各自保留判定。照片可见或包围域成立不等于成品、源采用、运行时或Human验收；旧封存与公共规则保持。 root负责文档/Git及鼓架支承投影与图层职责的后继范围；作者、独立REFUTE和Git QA分开复核。
````

### fragment-318c61f7580951d827a2e4aeb4c3340061db9713503832199399344cec25cfab

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/BACKLOG.md` added:3；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/BACKLOG.md` removed:3。

````text
## Current A156 — Drum support and persistent offline role (2026-09-10)
````

### fragment-d2937cf441e28335a3b59d70ca669461e10c83a955ea2d5e65b1f2b8efc88cc8

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/BACKLOG.md` added:6；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。 A153补看故宫龙首衣架，只作结构比较，非壁挂器具架或官署形制依据。 A155补看现代县衙门侧鼓官方照片；底脚深度、年代与本地适用性仍未确定。 A156代码复测PEM成功并实看，与附件字节一致；浏览器接口未确认恢复。禁止连带提升源采用或成品验收。
````

### fragment-c376560761b9e65e1e5ab825d5a77b93bc4ca80a4da293a06c92088c84b2c605

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/BACKLOG.md` added:8；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/BACKLOG.md` removed:8。

````text
- [x] A156-S: A156已独立核对[单一原创鼓架模型](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-drum-support-design-20260910/MODEL.json)及[持久图层契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-drum-support-contract-20260910/CONTRACT.md)，见[审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-refute-20260910/CONTRACT_REVIEW.json)。11个实体、18个接触关系把鼓体经鞍座/横梁/立柱连到两块非零底脚；世界48×16占用既有北边界三个不可行走格，未增前坪或碰撞。默认/进入态拟共用独立鼓架层，既有源alpha保持，仅计划恢复旧挂钩1008像素的墙面RGB。root仅接受有限像素配方规划；本轮无新PNG、源采用或运行时/Human通过。新底脚与接合为原创工程假设，历史、强度、原尺寸辨识及整体官署身份仍未通过。
- [ ] A113-I: 美术设计下一步依据A156精确模型与图层契约，冻结单一鼓架的有限原创像素配方：逐像素投影/近远归属、确切alpha轮廓、既有调色板角色、旧墙RGB恢复及两态1124项合成清单。root验输入，独立REFUTE审查后才另给一次诊断绘图范围；2496像素包围域不能整框填色或裁回A155高度。左侧空板、守卫式入口与第二种不同用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。
````

### fragment-d7cf8c278459b4ebb757b55d61aa0a7c7374c173b2735a05778b9674e4e2772c

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/EXEC_PLAN.md` added:5；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 当前推进六扇门单一鼓候选的有限配方规划；非零支承与持久离线图层已审，官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A156输入为 `77fe378a45f6fe1e9f37d4eeb0ff9f592ed3acf2` / tree `117f40e9fd6d4cc8dd424020e6d805610cc2eabf`，继续复用现有隔离分支与Draft PR #87。
- A156鼓架支承与持久图层: A156已独立核对[单一原创鼓架模型](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-drum-support-design-20260910/MODEL.json)及[持久图层契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-drum-support-contract-20260910/CONTRACT.md)，见[审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-refute-20260910/CONTRACT_REVIEW.json)。11个实体、18个接触关系把鼓体经鞍座/横梁/立柱连到两块非零底脚；世界48×16占用既有北边界三个不可行走格，未增前坪或碰撞。默认/进入态拟共用独立鼓架层，既有源alpha保持，仅计划恢复旧挂钩1008像素的墙面RGB。root仅接受有限像素配方规划；本轮无新PNG、源采用或运行时/Human通过。新底脚与接合为原创工程假设，历史、强度、原尺寸辨识及整体官署身份仍未通过。
````

### fragment-8aec2404ab5d78833dd3518918ef05676742358f8558ca4af1ac1ccb87063eb8

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/EXEC_PLAN.md` added:9；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: 美术设计下一步依据A156精确模型与图层契约，冻结单一鼓架的有限原创像素配方：逐像素投影/近远归属、确切alpha轮廓、既有调色板角色、旧墙RGB恢复及两态1124项合成清单。root验输入，独立REFUTE审查后才另给一次诊断绘图范围；2496像素包围域不能整框填色或裁回A155高度。左侧空板、守卫式入口与第二种不同用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。
- Following: 有限配方独立审查通过后，root再给单次离线诊断范围，检视原尺寸默认/进入态的完整鼓体、底脚接触与遮挡；不能仅凭包围域或技术检查宣告可辨。守卫式入口、第二用途提示、历史/材质与人物遮挡分别保留判定；源采用、运行时及Human仍须后继验收。
````

### fragment-ffa80d4e33eeb90e1056127159b44d1c573d64d2b175835eeb9b44a1cfe7cfd5

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/EXEC_PLAN.md` added:12；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A156将已完成的支承/图层后继核对写入两本手册，五个当前入口同步为有限配方规划，并明确新离线层与旧墙面职责的适用范围；旧封存及未知WIP保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-165e1915fde06322966eba07c14539c01742a9872f48613cd39014eb3835f475

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM附件已检视，A149 HTTP校验与原附件字节一致；Met 29.80.2单张官方原图现已实看，故宫画卷与Met南巡图仍未见图。 A153补看故宫龙首衣架，只作结构比较，非壁挂器具架或官署形制依据。 A155补看现代县衙门侧鼓官方照片；底脚深度、年代与本地适用性仍未确定。 A156代码复测PEM成功并实看，与附件字节一致；浏览器接口未确认恢复。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A156已核对原创鼓架的非零底脚、接触链与默认/进入态共用图层，限定接受配方规划。48×16占用既有不可行走边界，48×52为完整投影包围域；现有源alpha固定。尚无新PNG或绘图授权，历史/强度、原尺寸身份、源准入与运行时/Human均未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-d478b6d8630637f93293e3b1d917075f0616a96ddf1a609f08f6e4d569dea82f

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:31。

````text
- [ ] root先冻结落地支架的地面投影、遮挡与图层职责后继并独立审查，再定配方；现有仅限墙面挂件的规则不自动容纳落地鼓架。两种不同用途须联合支持官署身份，泛化空板/挂件不能直接计数。
````

### fragment-ba4f60b637ba99959ba3c35e578dd90a2d1be2edade16c4e6655754de66626cd

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:31。

````text
- [x] A156独立复核11实体/18接触模型与持久离线图层；非零48×16占用、48×52完整投影、旧墙1008像素RGB恢复和现有源alpha保持均已限定到契约，仅接受配方规划。
- [ ] 美术设计冻结确切轮廓/近远归属/调色板与两态配方，独立REFUTE通过后root才派一次诊断绘图；不得整框填色、缩短底脚或让进入态鼓架消失。两种不同用途须联合支持官署身份，鼓与架只算一种提示。
````

### fragment-40a2127bc9e18fac6965a33eaa192a623a5a27389185c306a3d33837edd2c55a

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 鼓架支承与持久图层已审，进入有限配方规划（A156）**：当前推进六扇门单一鼓候选的有限配方规划；非零支承与持久离线图层已审，官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-31e933947db483183bdf3acf26fa0faa323f1fab75f79612f6cb5567fff5fc69

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。 A153另实看故宫新00153218衣架的918×1024官方图；只作木架结构的比较观察，不为壁挂短钩或官署用途提供依据，见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-integration-20260910/DPM_RACK_REFERENCE.json)。 A155通过代码实看内乡县政府发布的3996×2499县衙现状照片，见[观察与来源](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-integration-20260910/NEIXIANG_REFERENCE.json)。门侧鼓的圆面、鼓沿与独立支架可见，底脚深度部分被栏杆遮挡；照片不是古代鼓架测绘或本项目朝代依据。 A156按用户建议再次用代码在内存读取PEM原图，HTTP200、1600×497、79,898字节且与用户附件逐字节一致，已实际显示，见[复测](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-integration-20260910/PEM_HTTP_RETEST.json)；浏览器接口本身未复测或确认恢复。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-38467538ba737417ea2a1c7703b39cd4809d2e95c32d35871a03c6c22a766b50

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` added:17；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A156已独立核对[单一原创鼓架模型](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-drum-support-design-20260910/MODEL.json)及[持久图层契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-drum-support-contract-20260910/CONTRACT.md)，见[审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-refute-20260910/CONTRACT_REVIEW.json)。11个实体、18个接触关系把鼓体经鞍座/横梁/立柱连到两块非零底脚；世界48×16占用既有北边界三个不可行走格，未增前坪或碰撞。默认/进入态拟共用独立鼓架层，既有源alpha保持，仅计划恢复旧挂钩1008像素的墙面RGB。root仅接受有限像素配方规划；本轮无新PNG、源采用或运行时/Human通过。新底脚与接合为原创工程假设，历史、强度、原尺寸辨识及整体官署身份仍未通过。
````

### fragment-d6a8a97e24cb32706be02cacb7d3359f5bb7e2c0c5b4ec6b882694db8b2f035e

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：美术设计下一步依据A156精确模型与图层契约，冻结单一鼓架的有限原创像素配方：逐像素投影/近远归属、确切alpha轮廓、既有调色板角色、旧墙RGB恢复及两态1124项合成清单。root验输入，独立REFUTE审查后才另给一次诊断绘图范围；2496像素包围域不能整框填色或裁回A155高度。左侧空板、守卫式入口与第二种不同用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。 **Following**：有限配方独立审查通过后，root再给单次离线诊断范围，检视原尺寸默认/进入态的完整鼓体、底脚接触与遮挡；不能仅凭包围域或技术检查宣告可辨。守卫式入口、第二用途提示、历史/材质与人物遮挡分别保留判定；源采用、运行时及Human仍须后继验收。
````

### fragment-456cc7f09ad4b210e2f397124eed807037307828052fb2c1c4cbfa12764af7dc

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:25。

````text
消费者为后续 `qinghe.six_doors` 三源制作与完整目录的独立视觉审查。本节是A45源美术职责的后继约束，不是运行时准入或像素租约；旧封存不修改，A135的扩大RGB域也不自动获得授权。依据为A45 WORK_ORDER的默认身份要求及现行[公共CONTRACT](../../godot/labs/skeleton_lab/CONTRACT.md)的A17几何、遮挡与连接器规则。
````

### fragment-8efeaa46f4910e50e59e8b60dfc0f450a42d94d3f6a1e3bbaf0e6f2cad1d41f3

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:25；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:25。

````text
原A137/A140职责用于后续 `qinghe.six_doors` 三源制作与完整目录的独立视觉审查；下表A156行仅用于独立、未绑定的离线诊断，不能移植到公共三源或catalog。本节是A45源美术职责的后继约束，不是运行时准入或像素租约；旧封存不修改，A135的扩大RGB域也不自动获得授权。依据为A45 WORK_ORDER的默认身份要求及现行[公共CONTRACT](../../godot/labs/skeleton_lab/CONTRACT.md)的A17几何、遮挡与连接器规则。
````

### fragment-0950e8de7aef4408d82408c16b9e4e0d2836b8e4c7857288a32f406e1c839bc5

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:29。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第29行；UTF-8 SHA256 `0950e8de7aef4408d82408c16b9e4e0d2836b8e4c7857288a32f406e1c839bc5`。

### fragment-6dc4456a1dfbcadc24f5c90f9ab2d610cd82f58614f111dff1e4e007ddfa1aa7

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:33；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:33。

````text
| standing_drum_fixture（仅A156未绑定离线后继） | 单一原创落地鼓架，默认/进入态同源同锚点持续；确切轮廓待有限配方审查 | 进入态消失、整框填色、改旧源alpha或碰撞；公共catalog绑定 |
````

### fragment-4a0bcbb75040233437346dbc66f9f17c879984eaf57ba9ef6d802d6542284bf7

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:36。

````text
A155仅提出门侧鼓研究候选：默认域`[364,220,56,36]`、cover域`[180,220,56,36]`共2016像素，包含旧1008像素提示域；若以后获准，全部alpha及域外RGBA仍须固定。此处没有像素操作或源准入。二维范围成立不等于落地构造成立：照片未显露完整底脚，拟议足点Y256的零深度尚未验证，且本表仍要求提示挂在墙面。须先独立审定支承投影和职责后继，不得把站立鼓架静默视为既有墙面挂件。
````

### fragment-29435950da583fa6c879cf5e584fe94162eefa6f78a1f95551a686a359ac2ce7

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:37；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:37。

````text
A155曾提出默认`[364,220,56,36]`的2016像素范围，但当时零深度支承与墙面职责冲突未解决；该封存范围不授权制作。A156另定原创站立模型及独立离线职责：世界占用`[1120,576,48,16]`，总览投影`[368,220,48,52]`，272×280新层本地范围`[184,220,48,52]`，origin(184,0)。新2496像素包围域与A155交1728、底部新增768、侧边去288，不能看作旧RGB域的简单扩大。默认/进入态都在既有层之后合成同一鼓架源，各1124项；新层alpha仅限模型射线命中的确切轮廓，必须另审配方。旧cover仅在`[188,222,36,28]`恢复plaster_mid(184,159,119)的RGB，全部旧alpha、域外RGBA和其他五个组件固定。三格北边界保持不可行走；投影遮住进入态室内像素是明确的前景职责，不是改楼层或碰撞。公共源规则未修改，本轮未制图。
````

### fragment-9bae2845fddd2e0c4a51fcc9a81632b9c1a098da04cf06d3c83c4dabd046aeca

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:49；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:49。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。A155补齐一张现代县衙官方照片的实看，形成门侧鼓研究候选；支承与图层职责仍待后继审查，未生成新图。A156以另封原创实体模型及持久图层契约解决有限规划中的深度/状态范围，不追认A155旧支承；尚无新PNG或原尺寸视觉结论。
````

### fragment-b703b68e236541748cce02bd2e977ba786f48bbb3118888c07dee56c59565229

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` added:3；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A156已核对原创鼓架的非零底脚、接触链与默认/进入态共用图层，限定接受配方规划。48×16占用既有不可行走边界，48×52为完整投影包围域；现有源alpha固定。尚无新PNG或绘图授权，历史/强度、原尺寸身份、源准入与运行时/Human均未通过。
````

### fragment-e0eef50f3e1820d57e2d33302b1a051b2d390b91992d8cef5d1026d2fa0aed7f

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` added:7；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
当前推进六扇门单一鼓候选的有限配方规划；非零支承与持久离线图层已审，官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-8d5e42d5ae5b53d20e21ca9d3404861d8bac85f1315cff2f0b95f87a0ef61519

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` added:9；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
A129已实际检视PEM蔭餘堂屋瓦附件；A149记录了用户建议后的Python HTTP实测：原图200/JPEG/1600×497/79,898字节，SHA256与原附件一致，见[校验记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a149-integration-20260910/reference-http/YYTPres_1600_4a.report.json)。A149另补看Met 29.80.2官方原图；故宫画卷与Met南巡图仍未见图。浏览器接口未修复，但公开参考读取已有可用通道；不把获取成功升级为历史设定、源采用或材质通过。 A153另实看故宫新00153218衣架的918×1024官方图；只作木架结构的比较观察，不为壁挂短钩或官署用途提供依据，见[参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a153-integration-20260910/DPM_RACK_REFERENCE.json)。 A155通过代码实看内乡县政府发布的3996×2499县衙现状照片，见[观察与来源](D:/Documents/Dev/Jianghu-outputs/qinghe-a155-integration-20260910/NEIXIANG_REFERENCE.json)。门侧鼓的圆面、鼓沿与独立支架可见，底脚深度部分被栏杆遮挡；照片不是古代鼓架测绘或本项目朝代依据。 A156按用户建议再次用代码在内存读取PEM原图，HTTP200、1600×497、79,898字节且与用户附件逐字节一致，已实际显示，见[复测](D:/Documents/Dev/Jianghu-outputs/qinghe-a156-integration-20260910/PEM_HTTP_RETEST.json)；浏览器接口本身未复测或确认恢复。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-c93c46f944ed7d9f2ed28efb307f522962a9b35662b89b4435899685e4bd9a7e

来源：`51a0c73bee2fbdfe46f4022656040d440c452a16` `godot/labs/skeleton_lab/STATUS.md` added:21；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
美术设计下一步依据A156精确模型与图层契约，冻结单一鼓架的有限原创像素配方：逐像素投影/近远归属、确切alpha轮廓、既有调色板角色、旧墙RGB恢复及两态1124项合成清单。root验输入，独立REFUTE审查后才另给一次诊断绘图范围；2496像素包围域不能整框填色或裁回A155高度。左侧空板、守卫式入口与第二种不同用途提示继续单独审查，不追加短钩或扩大无字板。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史适用性、精细材质、人物遮挡、整套源准入与运行时/Human仍待审。 有限配方独立审查通过后，root再给单次离线诊断范围，检视原尺寸默认/进入态的完整鼓体、底脚接触与遮挡；不能仅凭包围域或技术检查宣告可辨。守卫式入口、第二用途提示、历史/材质与人物遮挡分别保留判定；源采用、运行时及Human仍须后继验收。 root负责文档/Git与范围集成，美术设计负责有限配方，独立REFUTE负责模型/图层及后续配方审查；作者、独立REFUTE和Git QA分开复核。
````

### fragment-050649b9ac4e7e48dff171e7446543cf7b3333997a302c02ad10a98acc8fa5f5

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/BACKLOG.md` added:3；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/BACKLOG.md` removed:3。

````text
## Current A157 — Standing drum diagnostic (2026-09-10)
````

### fragment-09a3a07527d5cc86c1037b9df416826b2e46e032420641db7f6e6b4bbd7c4437

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/BACKLOG.md` added:6；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM成功，与原附件字节一致；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。禁止连带提升源采用或成品验收。
````

### fragment-9c61811516805a53e07488d7cf49c4c3ae1228522af0be1fe1a35523a9d354c1

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/BACKLOG.md` added:8；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/BACKLOG.md` removed:8。

````text
- [x] A157-D: A157完成已审有限配方、受限绘图代码与一次四PNG诊断；[默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-drum-diagnostic-study-20260910/default.png)及[进入态](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-drum-diagnostic-study-20260910/entered.png)经[独立实际图复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-render-refute-20260910/RENDER_REVIEW.json)。1564个不透明像素、7色表现圆鼓面、鼓身与落地支承，两态同源同锚点，各1124项合成；旧cover实际恢复314个RGB像素，全部旧alpha及域外保持。root仅接受已知上下文中的局部形体与静态持久遮挡诊断。守卫式入口、第二用途提示及整体官署身份仍HOLD；没有源采用、运行时或Human通过。
- [ ] A113-I: root下一步协调美术设计，先核对现有入口的识别缺口及适用参考，再形成一个可独立反驳的守卫式公共官署入口方案，明确几何、构件职责与原尺寸判定条件。入口方案交独立REFUTE审查后才另定像素范围；A157局部鼓架形体已通过，停止鼓沿、底脚和轮廓微调。左侧空板的第二种不同用途另审；鼓与架只算一种提示，不以短钩、扩大无字板、NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。
````

### fragment-c6e3393e8ad29486858e44775fc5aa338fb1691cb387d6b07a8b0abe922b458c

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/EXEC_PLAN.md` added:5；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门鼓架的原尺寸局部形体和两态持久遮挡诊断已通过；当前先解决入口本身是否可读作受守卫的公共官署，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A157输入为 `51a0c73bee2fbdfe46f4022656040d440c452a16` / tree `78adf297303f638a2f75f64dd3261261f8dff2f0`，继续复用现有隔离分支与Draft PR #87。
- A157鼓架像素诊断: A157完成已审有限配方、受限绘图代码与一次四PNG诊断；[默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-drum-diagnostic-study-20260910/default.png)及[进入态](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-drum-diagnostic-study-20260910/entered.png)经[独立实际图复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-render-refute-20260910/RENDER_REVIEW.json)。1564个不透明像素、7色表现圆鼓面、鼓身与落地支承，两态同源同锚点，各1124项合成；旧cover实际恢复314个RGB像素，全部旧alpha及域外保持。root仅接受已知上下文中的局部形体与静态持久遮挡诊断。守卫式入口、第二用途提示及整体官署身份仍HOLD；没有源采用、运行时或Human通过。
````

### fragment-e0cc9f102c656d010a1b9437cd958ca87f86a38718a2837d6cf3d45912e1d37f

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/EXEC_PLAN.md` added:9；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步协调美术设计，先核对现有入口的识别缺口及适用参考，再形成一个可独立反驳的守卫式公共官署入口方案，明确几何、构件职责与原尺寸判定条件。入口方案交独立REFUTE审查后才另定像素范围；A157局部鼓架形体已通过，停止鼓沿、底脚和轮廓微调。左侧空板的第二种不同用途另审；鼓与架只算一种提示，不以短钩、扩大无字板、NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。
- Following: 入口方案独立审查通过后，另立有限配方及单次诊断范围，在原尺寸两态中复验入口识别、既有鼓架关系与遮挡；第二种不同用途须与第一种联合支持官署身份，不能由单一鼓架结论代替。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。
````

### fragment-8daa697555f2347dbbbedee3e70a86aecb42ec987923cc30fe9f2134401265bf

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/EXEC_PLAN.md` added:12；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A157将已完成的有限配方和四图诊断写入五个既有入口，Ready/Following转为入口识别与第二用途；压缩当前入口重复的参考获取历史，详细来源标准与所有旧封存保持，未知WIP保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-e5931ef8885259fc9ed53b3ff5f19730e578fff1556da15f9370d80078d9ad01

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM成功，与原附件字节一致；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A157一次四PNG诊断经独立像素与原尺寸实看复核：圆鼓面、鼓身及落地支承可辨，默认/进入态保持同一层；1564个不透明像素、7色，两态各1124项。只通过已知上下文的局部形体和静态遮挡；入口、第二用途及官署身份仍HOLD，源采用、运行时/Human未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-2f8aab5d42566c15c9d5ca9a8e3d5bba8324485740a30c4f30208e7c5a199c84

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:32。

````text
- [ ] 美术设计冻结确切轮廓/近远归属/调色板与两态配方，独立REFUTE通过后root才派一次诊断绘图；不得整框填色、缩短底脚或让进入态鼓架消失。两种不同用途须联合支持官署身份，鼓与架只算一种提示。
````

### fragment-44334de8ecdfc8022d8a614205f03ab76f37ef27163f46142b16f0de21e80d6c

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:32。

````text
- [x] A157有限配方、绘图代码和单次四PNG诊断分别独立复核；1564像素确切轮廓、7色、两态1124项与保存像素相等，旧cover仅314个RGB像素恢复，旧alpha/域外/其他源固定。原尺寸实际查看仅通过局部鼓形与静态持久遮挡。
- [ ] 先审入口是否可读作受守卫的公共官署，再审左板的第二种不同用途。鼓与架只算一种提示；停止已通过局部鼓架的微调，整体身份、历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-acc6378b96c990a7d3850da8c408a8287bc2694abc9d84dc8c1350013c2bf9b7

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 四图鼓架诊断已审，转入守卫式入口识别（A157）**：六扇门鼓架的原尺寸局部形体和两态持久遮挡诊断已通过；当前先解决入口本身是否可读作受守卫的公共官署，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-a9bd740c2f1a04aaa30b38e14476fdd6fc7536774dbbe9a9c83ac729abb2bb87

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157按用户建议用代码内存读取并实际显示PEM原图：HTTP200、1600×497、79,898字节，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。公开图片读取已有可用替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-8af02ac5a490d95dd35da50b415e6bb8099bbc1ef422f4de1355bcbb0578a267

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` added:17；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A157完成已审有限配方、受限绘图代码与一次四PNG诊断；[默认图](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-drum-diagnostic-study-20260910/default.png)及[进入态](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-drum-diagnostic-study-20260910/entered.png)经[独立实际图复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-render-refute-20260910/RENDER_REVIEW.json)。1564个不透明像素、7色表现圆鼓面、鼓身与落地支承，两态同源同锚点，各1124项合成；旧cover实际恢复314个RGB像素，全部旧alpha及域外保持。root仅接受已知上下文中的局部形体与静态持久遮挡诊断。守卫式入口、第二用途提示及整体官署身份仍HOLD；没有源采用、运行时或Human通过。
````

### fragment-0034c81b7b7c93430d3f984214c15213b3e74581aaea7ff69eee16ad7e73f725

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步协调美术设计，先核对现有入口的识别缺口及适用参考，再形成一个可独立反驳的守卫式公共官署入口方案，明确几何、构件职责与原尺寸判定条件。入口方案交独立REFUTE审查后才另定像素范围；A157局部鼓架形体已通过，停止鼓沿、底脚和轮廓微调。左侧空板的第二种不同用途另审；鼓与架只算一种提示，不以短钩、扩大无字板、NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。 **Following**：入口方案独立审查通过后，另立有限配方及单次诊断范围，在原尺寸两态中复验入口识别、既有鼓架关系与遮挡；第二种不同用途须与第一种联合支持官署身份，不能由单一鼓架结论代替。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。
````

### fragment-28d1aa6b9b6546eada780b167f7292f2d8fc23899251788c7a2a0b464e55c604

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:25；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:25。

````text
原A137/A140职责用于后续 `qinghe.six_doors` 三源制作与完整目录的独立视觉审查；下表A156/A157行仅用于独立、未绑定的离线诊断，不能移植到公共三源或catalog。本节是A45源美术职责的后继约束，不是运行时准入或像素租约；旧封存不修改，A135的扩大RGB域也不自动获得授权。依据为A45 WORK_ORDER的默认身份要求及现行[公共CONTRACT](../../godot/labs/skeleton_lab/CONTRACT.md)的A17几何、遮挡与连接器规则。
````

### fragment-7b5d538e8424cf6ffe33d3f9bf05c9f7f64ac766de82101fe162898abf0909a0

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:33。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第33行；UTF-8 SHA256 `7b5d538e8424cf6ffe33d3f9bf05c9f7f64ac766de82101fe162898abf0909a0`。

### fragment-2d7daaf40c30ab8019a3335a498a72054bc32ad8d016b79f0c9a883b09db1e63

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:37。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第38行；UTF-8 SHA256 `2d7daaf40c30ab8019a3335a498a72054bc32ad8d016b79f0c9a883b09db1e63`。

### fragment-a75803183d20ac201cffa270bd76d9864412a5178789fd61b693273c2eef5500

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:51；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:51。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。A155补齐一张现代县衙官方照片的实看，形成门侧鼓研究候选；支承与图层职责仍待后继审查，未生成新图。A156以另封原创实体模型及持久图层契约解决有限规划中的深度/状态范围，不追认A155旧支承；尚无新PNG或原尺寸视觉结论。A157后继有限配方、代码审查与一次四PNG诊断另封，独立原尺寸实看仅接受局部鼓体/支承及静态持久遮挡；入口、第二用途与整体官署身份继续HOLD，不改写此前结论。
````

### fragment-08c1abf16232f6f7679dae3011c90cb5b3f8a230d02f04f9e62d7910f60757bb

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` added:3；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A157一次四PNG诊断经独立像素与原尺寸实看复核：圆鼓面、鼓身及落地支承可辨，默认/进入态保持同一层；1564个不透明像素、7色，两态各1124项。只通过已知上下文的局部形体和静态遮挡；入口、第二用途及官署身份仍HOLD，源采用、运行时/Human未通过。
````

### fragment-dd3f0633c41c09880f4a763f036c9a6a366faaf362c712b922149cb6839001a0

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` added:7；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门鼓架的原尺寸局部形体和两态持久遮挡诊断已通过；当前先解决入口本身是否可读作受守卫的公共官署，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-b5dfec035bf58fa8bdfb02dc460fe456d2ad064ad7519aa2ad4efb16aeae70f6

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` added:9；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157按用户建议用代码内存读取并实际显示PEM原图：HTTP200、1600×497、79,898字节，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。公开图片读取已有可用替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-0034c227bdcd73978bc35cfd258a59930e34ed781b9b0f84a2e767fa34c715eb

来源：`4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` `godot/labs/skeleton_lab/STATUS.md` added:21；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步协调美术设计，先核对现有入口的识别缺口及适用参考，再形成一个可独立反驳的守卫式公共官署入口方案，明确几何、构件职责与原尺寸判定条件。入口方案交独立REFUTE审查后才另定像素范围；A157局部鼓架形体已通过，停止鼓沿、底脚和轮廓微调。左侧空板的第二种不同用途另审；鼓与架只算一种提示，不以短钩、扩大无字板、NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。 入口方案独立审查通过后，另立有限配方及单次诊断范围，在原尺寸两态中复验入口识别、既有鼓架关系与遮挡；第二种不同用途须与第一种联合支持官署身份，不能由单一鼓架结论代替。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。 root负责文档/Git及下一入口范围，美术设计负责方案，独立REFUTE负责实际图与后续方案审查；作者、独立REFUTE和Git QA分开复核。
````

### fragment-c63c51d98e294e49d82eb24cb249eeb03701e8480c04846a861f9cf86541ecfc

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/BACKLOG.md` added:3；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/BACKLOG.md` removed:3。

````text
## Current A158 — Entrance proposal review (2026-09-10)
````

### fragment-308667e5cf52ce71640384230a12a6db626940f5fe7f146eae7e245319a6a378

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/BACKLOG.md` added:6；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158用同一路径重看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。禁止连带提升源采用或成品验收。
````

### fragment-8a1c58c384a8dc7a55b94aef9af9a4a33937df0e21b69aad5ccf0e0cbfcb5207

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/BACKLOG.md` added:8；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/BACKLOG.md` removed:8。

````text
- [x] A158-E: A158入口原方案因两处门扇/底座各36单位体积穿插被[独立拒绝](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-refute-20260910/ENTRANCE_REVIEW.json)。[R1修订](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-design-r1-20260910/DESIGN.md)仅将两底座前界Y576移至580；[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-r1-refute-20260910/ENTRANCE_REVIEW.json)确认21对实体为8处面接触、13对分离、零体积穿插，原坏包仍被准确拒绝。root只接受固定开放姿态的几何，下一步另审构件/状态契约。A158未生成PNG；入口识别、第二用途、整体官署身份及源采用、运行时/Human均未通过。
- [ ] A113-I: root下一步协调美术设计，基于已审R1几何另封folded_gate_assembly构件/状态契约，明确默认/进入态、前景次序、室内遮挡及640像素连接器的独占边界，并交独立REFUTE审查。当前持久显示与两态追加合成只是提案，尚未采用；契约通过后才可另定有限像素配方。A157鼓架保持，停止其局部微调。左侧空板的第二种不同用途另审；鼓与架、两门扇与门柱均不能拆成多种用途提示，也不以NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。
````

### fragment-17007291a56a3a15b5653a0ac3aaca2840482b73d16513f43c95efb75cf95bf8

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/EXEC_PLAN.md` added:5；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口R1已修正两处穿插并通过固定开放姿态几何检查；当前须另审构件/状态契约，尚无新入口PNG或识别通过。A157鼓架局部形体结论保持，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A158输入为 `4db47d635b2a46b8374eb6edeaeb1e0d3e8443fb` / tree `cd67599f0ca995a0b62d8a8ae13ed7b20d004afd`，继续复用现有隔离分支与Draft PR #87。
- A158入口方案审查: A158入口原方案因两处门扇/底座各36单位体积穿插被[独立拒绝](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-refute-20260910/ENTRANCE_REVIEW.json)。[R1修订](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-design-r1-20260910/DESIGN.md)仅将两底座前界Y576移至580；[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-r1-refute-20260910/ENTRANCE_REVIEW.json)确认21对实体为8处面接触、13对分离、零体积穿插，原坏包仍被准确拒绝。root只接受固定开放姿态的几何，下一步另审构件/状态契约。A158未生成PNG；入口识别、第二用途、整体官署身份及源采用、运行时/Human均未通过。
````

### fragment-eb8f16ccc37f50dba9d24acd111acd8c59425fc07b01d0f3fd5c3efc32af653e

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/EXEC_PLAN.md` added:9；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步协调美术设计，基于已审R1几何另封folded_gate_assembly构件/状态契约，明确默认/进入态、前景次序、室内遮挡及640像素连接器的独占边界，并交独立REFUTE审查。当前持久显示与两态追加合成只是提案，尚未采用；契约通过后才可另定有限像素配方。A157鼓架保持，停止其局部微调。左侧空板的第二种不同用途另审；鼓与架、两门扇与门柱均不能拆成多种用途提示，也不以NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。
- Following: 入口构件/状态契约独立通过后，另立有限像素配方、受限代码及单次诊断范围，在原尺寸两态中复验入口识别、既有鼓架关系与实际遮挡。第二种不同用途须与第一种联合支持官署身份；固定姿态、门扇数量或单一鼓架均不能替代。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。
````

### fragment-63fb83b2ab1daab8e2335360453f66afdf1b5de8b00e67d35fe123da8bb71507

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/EXEC_PLAN.md` added:12；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A158将入口原案拒绝、R1几何修正及独立复核写入五个既有入口，Current/Ready/Following同步到另审构件/状态契约；当前入口链接精确新证据，详细来源标准与所有旧封存保持，未知WIP保持；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-699bded7f9f2dcc7473a6e58528df5109e12ba0c4792b6e63367c711c8b8b58b

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158用同一路径重看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A158入口原方案两处穿插已由R1仅调整两底座修正；独立21对检查为8面接触、13分离、零体积穿插，原坏包仍被拒绝。只接受固定开放姿态几何，下一步另审构件/状态契约。A157鼓架局部形体结论保持；A158无新PNG，入口、第二用途及官署身份仍HOLD，源采用、运行时/Human未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-286f9a54df98ad21c72bea16702df19c4afdbf3fce06cee132c4dad4af481c88

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:33。

````text
- [ ] 先审入口是否可读作受守卫的公共官署，再审左板的第二种不同用途。鼓与架只算一种提示；停止已通过局部鼓架的微调，整体身份、历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-8192338053fb38a0a74c7deaaf9c1c6c93ca92630a9a9243b0e9a871138d872c

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:33。

````text
- [x] A158原入口方案因两处各36体积穿插被拒绝；R1仅移动两底座前界，独立全21对检查无体积穿插，原坏包及新增穿插反例仍被拒绝。只通过固定开放姿态几何，没有新PNG。
- [ ] 先另封并独立审查入口构件/状态契约，再定有限配方和原尺寸两态诊断；当前持久显示未采用。守卫式公共入口、左板的第二种不同用途及整体官署身份继续HOLD；鼓架或两扇门不能算两种用途。历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-ee40002878dffaca108bec6c7090ff5ee37b07a03c42930aa72fddd11076af72

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 入口两处穿插已修正，仅固定姿态几何通过（A158）**：六扇门入口R1已修正两处穿插并通过固定开放姿态几何检查；当前须另审构件/状态契约，尚无新入口PNG或识别通过。A157鼓架局部形体结论保持，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-87958f64c3028f8554d9971c5433bb9c31859fe07f7f25d4f480575f96ebf294

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A158通过同一路径按3996×2499原尺寸重看县衙官方照片，核对门框/退进关系及遮挡限制，见[入口参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-integration-20260910/ENTRANCE_REFERENCE.json)。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-d57afe03b7543c8ab599d61564a915073b60c7236845f1c974594968fedf29e1

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` added:17；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A158入口原方案因两处门扇/底座各36单位体积穿插被[独立拒绝](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-refute-20260910/ENTRANCE_REVIEW.json)。[R1修订](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-design-r1-20260910/DESIGN.md)仅将两底座前界Y576移至580；[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-entrance-r1-refute-20260910/ENTRANCE_REVIEW.json)确认21对实体为8处面接触、13对分离、零体积穿插，原坏包仍被准确拒绝。root只接受固定开放姿态的几何，下一步另审构件/状态契约。A158未生成PNG；入口识别、第二用途、整体官署身份及源采用、运行时/Human均未通过。
````

### fragment-e6a61065f6507f31cf09fcee816e42af0a44f02bf2f06c1d46160b42e86acf30

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步协调美术设计，基于已审R1几何另封folded_gate_assembly构件/状态契约，明确默认/进入态、前景次序、室内遮挡及640像素连接器的独占边界，并交独立REFUTE审查。当前持久显示与两态追加合成只是提案，尚未采用；契约通过后才可另定有限像素配方。A157鼓架保持，停止其局部微调。左侧空板的第二种不同用途另审；鼓与架、两门扇与门柱均不能拆成多种用途提示，也不以NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。 **Following**：入口构件/状态契约独立通过后，另立有限像素配方、受限代码及单次诊断范围，在原尺寸两态中复验入口识别、既有鼓架关系与实际遮挡。第二种不同用途须与第一种联合支持官署身份；固定姿态、门扇数量或单一鼓架均不能替代。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。
````

### fragment-c14c0ddab4675c40e97e44def50d449978b362a13971056bb29e64e458928cf5

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:41。

````text
A158以既有默认/进入态实看及官方照片中的门框、退进和填充关系提出原创入口模型；现代设施、独立牌坊、内仪门及门子房用途不移植。原7实体方案的门扇与底座各穿插36体积单位，原检查器漏检，原包与拒绝结论保留。R1仅将两底座前界Y576改为580；其余5实体、铰接轴与真实门路固定。独立21对检查为8面接触、13分离、零体积穿插；原坏包回归及新增体积反例均被拒绝。底座总接地面积144，每处柱/底座接触48、梁/柱接触16，仅证明声明接触几何，不证明承载、历史构造或真实开合。实际7实体投影并集范围`[312,224,32,45]`，本地`[128,224,32,45]`；直接投影整体世界包围盒会多算1高度。folded_gate_assembly的272×280层、origin(184,0)、两态同源及在各A157原1124项后追加1项均仍为提案，未修改公共规则。解析投影与室内核心相交，须另审状态契约及后续原尺寸实际遮挡；解析面积不称实际像素。A158没有像素配方或绘图授权，没有新PNG、关闭姿态、真实铰接运动、人物净空或视觉通过。

````

### fragment-03b8b7db5d993d26bd7a3773dad1110a50d8fb7f30c537259a670b8ae6e92de0

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:53；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:53。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。A155补齐一张现代县衙官方照片的实看，形成门侧鼓研究候选；支承与图层职责仍待后继审查，未生成新图。A156以另封原创实体模型及持久图层契约解决有限规划中的深度/状态范围，不追认A155旧支承；尚无新PNG或原尺寸视觉结论。A157后继有限配方、代码审查与一次四PNG诊断另封，独立原尺寸实看仅接受局部鼓体/支承及静态持久遮挡；入口、第二用途与整体官署身份继续HOLD，不改写此前结论。A158原入口方案因两处门扇/底座穿插被拒绝；R1仅缩短两底座，经独立检查取得另审构件/状态契约的资格。固定姿态几何通过不追认原包，也不证明入口身份或实际遮挡；没有新PNG。
````

### fragment-e146f43d1d8367d746fdba6be8c5cab9e681cc1185e1617e62c24570110bf83c

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` added:3；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A158入口原方案两处穿插已由R1仅调整两底座修正；独立21对检查为8面接触、13分离、零体积穿插，原坏包仍被拒绝。只接受固定开放姿态几何，下一步另审构件/状态契约。A157鼓架局部形体结论保持；A158无新PNG，入口、第二用途及官署身份仍HOLD，源采用、运行时/Human未通过。
````

### fragment-c3767db3336a3084f27a5fcc77f9e8bbcc00d42a071c7fb2c2a0984d4d5e258a

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` added:7；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口R1已修正两处穿插并通过固定开放姿态几何检查；当前须另审构件/状态契约，尚无新入口PNG或识别通过。A157鼓架局部形体结论保持，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-4268327eb649e9826bcbee9add06fd143bc667b3e4b582157da692d8f1e6f60d

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` added:9；`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A158通过同一路径按3996×2499原尺寸重看县衙官方照片，核对门框/退进关系及遮挡限制，见[入口参考记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a158-integration-20260910/ENTRANCE_REFERENCE.json)。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-331a7f50a5c0f1f252f4f4cfc76c7ab1d987da2bc14c15b38736d8cca1ab677d

来源：`05ea8870e3ec2a18d0cd4220199823983e9c2fd8` `godot/labs/skeleton_lab/STATUS.md` added:21；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步协调美术设计，基于已审R1几何另封folded_gate_assembly构件/状态契约，明确默认/进入态、前景次序、室内遮挡及640像素连接器的独占边界，并交独立REFUTE审查。当前持久显示与两态追加合成只是提案，尚未采用；契约通过后才可另定有限像素配方。A157鼓架保持，停止其局部微调。左侧空板的第二种不同用途另审；鼓与架、两门扇与门柱均不能拆成多种用途提示，也不以NPC、可读文字或徽标补足身份。公共源/遮挡规则、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。 入口构件/状态契约独立通过后，另立有限像素配方、受限代码及单次诊断范围，在原尺寸两态中复验入口识别、既有鼓架关系与实际遮挡。第二种不同用途须与第一种联合支持官署身份；固定姿态、门扇数量或单一鼓架均不能替代。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。 root负责文档/Git及下一契约范围，美术设计负责构件/状态提案，独立REFUTE负责契约与后续实际图审查；作者、独立REFUTE和Git QA分开复核。
````

### fragment-128365f0476bbe91c28d622ab9378d8dcc84d20e9252400c15baecec20f135ff

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/BACKLOG.md` added:3；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/BACKLOG.md` removed:3。

````text
## Current A159 — Entrance state contract (2026-09-10)
````

### fragment-4056a04dca41ceab968495c839db96650cdd69755009330ad3112098eb98ef41

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/BACKLOG.md` added:8；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/BACKLOG.md` removed:8。

````text
- [x] A159-S: A159的[入口构件/状态契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a159-entrance-state-contract-20260910/DESIGN.md)经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a159-entrance-state-refute-20260910/CONTRACT_REVIEW.json)通过，仅用于后继有限像素配方规划。固定R1七实体与原有九张源；默认/进入态各保留精确1124项旧合成，再拟各追加一次同源、同锚点、同姿态的完整入口层。新层须在连接器全部640位置为零RGBA，公共源规则未改。潜在地面覆盖与实际遮挡分开；A159没有新PNG，入口识别、第二用途、整体官署身份及运行时/Human仍未通过。
- [ ] A113-I: root下一步协调美术设计，基于已审A159职责和R1几何另封有限像素配方，明确各实体表面、深度/共边归属、完整轮廓、透明RGBA、原创明暗与材质角色，并交独立REFUTE审查。两态共享同一源；固定全部旧源、精确合成前缀、完整连接器区域及鼓架。当前只取得配方规划资格，颜色、alpha和绘图代码尚未审定。默认深色门板仍保留，折回门扇不自动证明入口通透或真实开合。左板的第二种不同用途另审，不能拆分鼓架或门扇计数，也不以NPC、可读文字或徽标补足身份。公共源、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。
````

### fragment-878ce0934f0e467405ca244d452224594fb0d9ebd39dafec8f385bb4aea602f0

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/EXEC_PLAN.md` added:5；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口R1几何与A159离线构件/状态职责已分别审定，当前转入有限像素配方规划；尚无新入口PNG、实际遮挡或身份通过。A157鼓架局部形体结论保持，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A159输入为 `05ea8870e3ec2a18d0cd4220199823983e9c2fd8` / tree `f1d953ffaca508e6683ff8d92d86830b368af539`，继续复用现有隔离分支与Draft PR #87。
- A159入口状态契约: A159的[入口构件/状态契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a159-entrance-state-contract-20260910/DESIGN.md)经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a159-entrance-state-refute-20260910/CONTRACT_REVIEW.json)通过，仅用于后继有限像素配方规划。固定R1七实体与原有九张源；默认/进入态各保留精确1124项旧合成，再拟各追加一次同源、同锚点、同姿态的完整入口层。新层须在连接器全部640位置为零RGBA，公共源规则未改。潜在地面覆盖与实际遮挡分开；A159没有新PNG，入口识别、第二用途、整体官署身份及运行时/Human仍未通过。
````

### fragment-c5b2095ff5dceb285aaea8e6e93d5ba250ff2d4cc880ec44a1155d3c1b6a5bd3

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/EXEC_PLAN.md` added:9；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步协调美术设计，基于已审A159职责和R1几何另封有限像素配方，明确各实体表面、深度/共边归属、完整轮廓、透明RGBA、原创明暗与材质角色，并交独立REFUTE审查。两态共享同一源；固定全部旧源、精确合成前缀、完整连接器区域及鼓架。当前只取得配方规划资格，颜色、alpha和绘图代码尚未审定。默认深色门板仍保留，折回门扇不自动证明入口通透或真实开合。左板的第二种不同用途另审，不能拆分鼓架或门扇计数，也不以NPC、可读文字或徽标补足身份。公共源、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。
- Following: 有限像素配方独立通过后，另审受限绘图代码并授权单次离线诊断，核对保存像素、完整旧合成前缀和同一入口源，再实际查看原尺寸两态的入口读法、地面连通与遮挡。第二种不同用途须与第一种共同支持官署身份。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。
````

### fragment-433f5171bb884cb991db1bd6de3864d04cf5b251706979a5ae641b49f3f681dd

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/EXEC_PLAN.md` added:12；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A159将已审入口职责加入既有离线角色表，将A158当时未采用的提案措辞明确归入历史，五份入口的Current/Ready/Following同步到有限配方规划；参考标准、原拒绝包、全部源和未知WIP保留；公共遮挡不放宽；参考标准、设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。证据见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)。
````

### fragment-ce6e593de83424557198875389a789e9f485bd3cfeb4390558838b216be3b6b7

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158用同一路径重看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A159入口离线构件/状态契约经独立审查通过：R1几何、旧源及两态各1124项前缀固定，后继各追加同一完整入口层，连接器640位置独占。当前仅可另行规划有限像素配方，没有新PNG或实际遮挡通过；入口、第二用途及官署身份仍HOLD，源采用、运行时/Human未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-57750989b5ec941c24eec0525b1ae832ec8cdb4611d451751cf6eb048cb92ff4

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:34。

````text
- [ ] 先另封并独立审查入口构件/状态契约，再定有限配方和原尺寸两态诊断；当前持久显示未采用。守卫式公共入口、左板的第二种不同用途及整体官署身份继续HOLD；鼓架或两扇门不能算两种用途。历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-60b75124e243ed03e85cb3bee0916f41565862b08018a310f1ff7c65883fe8fd

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:34。

````text
- [x] A159离线构件/状态契约经独立审查通过；两态精确旧1124项前缀、九张旧源、同一新增角色与640位置连接器边界固定。解析潜在覆盖与实际遮挡分开，没有新PNG。
- [ ] 另审有限像素配方，明确表面/深度归属、完整轮廓与透明RGBA，再审绘图代码及单次原尺寸两态诊断。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-cff0f52e115e9285d3ca862a6ae8d28bcf6931b6099e0aaf9c77781828b19681

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 入口离线构件/状态职责已审，转入有限配方规划（A159）**：六扇门入口R1几何与A159离线构件/状态职责已分别审定，当前转入有限像素配方规划；尚无新入口PNG、实际遮挡或身份通过。A157鼓架局部形体结论保持，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-b1d93cc0bd4c6f0d7e0b74f2612ce3219bb674f810e6e82dc1bdb4646cc5de3b

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` added:17；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A159的[入口构件/状态契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a159-entrance-state-contract-20260910/DESIGN.md)经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a159-entrance-state-refute-20260910/CONTRACT_REVIEW.json)通过，仅用于后继有限像素配方规划。固定R1七实体与原有九张源；默认/进入态各保留精确1124项旧合成，再拟各追加一次同源、同锚点、同姿态的完整入口层。新层须在连接器全部640位置为零RGBA，公共源规则未改。潜在地面覆盖与实际遮挡分开；A159没有新PNG，入口识别、第二用途、整体官署身份及运行时/Human仍未通过。
````

### fragment-3df8320afdefab6efcd79261d606544c86d93d0e6c20b9e88b918d78a6e5226d

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步协调美术设计，基于已审A159职责和R1几何另封有限像素配方，明确各实体表面、深度/共边归属、完整轮廓、透明RGBA、原创明暗与材质角色，并交独立REFUTE审查。两态共享同一源；固定全部旧源、精确合成前缀、完整连接器区域及鼓架。当前只取得配方规划资格，颜色、alpha和绘图代码尚未审定。默认深色门板仍保留，折回门扇不自动证明入口通透或真实开合。左板的第二种不同用途另审，不能拆分鼓架或门扇计数，也不以NPC、可读文字或徽标补足身份。公共源、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。 **Following**：有限像素配方独立通过后，另审受限绘图代码并授权单次离线诊断，核对保存像素、完整旧合成前缀和同一入口源，再实际查看原尺寸两态的入口读法、地面连通与遮挡。第二种不同用途须与第一种共同支持官署身份。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。
````

### fragment-1af925fc800bc9dfc9589742c781f0817b9dbadb86ed48852ddd396e796f5e7a

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:25；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:25。

````text
原A137/A140职责用于后续 `qinghe.six_doors` 三源制作与完整目录的独立视觉审查；下表A156/A157/A159行仅用于独立、未绑定的离线诊断，不能移植到公共三源或catalog。本节是A45源美术职责的后继约束，不是运行时准入或像素租约；旧封存不修改，A135的扩大RGB域也不自动获得授权。依据为A45 WORK_ORDER的默认身份要求及现行[公共CONTRACT](../../godot/labs/skeleton_lab/CONTRACT.md)的A17几何、遮挡与连接器规则。
````

### fragment-e4c28871fd78bf75abc8dd996f3a433bb6d0bc08d995721feadcba7b08b11fdb

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
| folded_gate_assembly（仅A159未绑定离线职责，实际源尚未制作） | 默认/进入态同源同锚点、固定R1姿态；各在完整A157前缀后追加一次，实际轮廓与视觉待后继审查 | 隐藏/重绘进入态、裁切构件、整框填色、侵占连接器、改旧源或以预合成图替代旧步骤；公共catalog绑定 |
````

### fragment-b448fb65f50a99c3abfb3ee11b11c110a243a081e3f94d60f519990cc9aed50b

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:41。

````text
A158以既有默认/进入态实看及官方照片中的门框、退进和填充关系提出原创入口模型；现代设施、独立牌坊、内仪门及门子房用途不移植。原7实体方案的门扇与底座各穿插36体积单位，原检查器漏检，原包与拒绝结论保留。R1仅将两底座前界Y576改为580；其余5实体、铰接轴与真实门路固定。独立21对检查为8面接触、13分离、零体积穿插；原坏包回归及新增体积反例均被拒绝。底座总接地面积144，每处柱/底座接触48、梁/柱接触16，仅证明声明接触几何，不证明承载、历史构造或真实开合。实际7实体投影并集范围`[312,224,32,45]`，本地`[128,224,32,45]`；直接投影整体世界包围盒会多算1高度。folded_gate_assembly的272×280层、origin(184,0)、两态同源及在各A157原1124项后追加1项均仍为提案，未修改公共规则。解析投影与室内核心相交，须另审状态契约及后续原尺寸实际遮挡；解析面积不称实际像素。A158没有像素配方或绘图授权，没有新PNG、关闭姿态、真实铰接运动、人物净空或视觉通过。
````

### fragment-f8424435ba9f5b576faade9ae9fd4309951a81e4a628d5eb6430bd4b861cc9b1

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:42。

````text
A158以既有默认/进入态实看及官方照片中的门框、退进和填充关系提出原创入口模型；现代设施、独立牌坊、内仪门及门子房用途不移植。原7实体方案的门扇与底座各穿插36体积单位，原检查器漏检，原包与拒绝结论保留。R1仅将两底座前界Y576改为580；其余5实体、铰接轴与真实门路固定。独立21对检查为8面接触、13分离、零体积穿插；原坏包回归及新增体积反例均被拒绝。底座总接地面积144，每处柱/底座接触48、梁/柱接触16，仅证明声明接触几何，不证明承载、历史构造或真实开合。实际7实体投影并集范围`[312,224,32,45]`，本地`[128,224,32,45]`；直接投影整体世界包围盒会多算1高度。A158时，folded_gate_assembly的272×280层、origin(184,0)、两态同源及在各A157原1124项后追加1项均为未采用提案；当时没有像素配方、绘图授权或新PNG，也未证明关闭姿态、真实铰接运动、人物净空或视觉效果。A159另行审定下述离线职责，不追认A158的角色提案或原坏几何。

A159仅采用另封的离线构件/状态契约，未创建实际入口源。两态各1124项A157原合成的顺序、九张源PNG、地面/楼层记录及原图RGBA比较值均固定；后继须实际复现旧前缀，再各追加一次完整272×280同源入口层，合计1125项。不能用预合成旧总览替代原步骤，也不能插入进入态已隐藏的外墙、遮盖或门板。入口层origin(184,0)、R1姿态及七实体保持；整个连接器16×40区域须零RGBA，原门板与同一地面门槛仍归连接器。几何投影并集面积696、与室内核心相交488；在该解析集合下，旧floor_ground有696处不透明，interior家具源为0，均是潜在覆盖而非新图像素或实际遮挡通过。填满32×45外框会多出744个域外位置并侵占592个连接器位置，整体右移1像素会侵占37个，均须拒绝。未来配方、绘图代码、实际源及原尺寸两态仍须分别审查；默认深色门板不能凭门扇姿态解释为已验证开放入口。公共272×256源/核心/保留区未修改，入口、第二用途及整体身份继续HOLD。独立审查发现检查器仅覆盖结构项，不能完整校验未来义务与说明文字；本次资格依赖精确封存字节和独立语义审查，后继修改不能只凭同一检查器继承通过。
````

### fragment-75521f32dd5528ea7a66d1ded93b33f9aa6be4a534517fda3bce565d2fcd1f97

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:56；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:56。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。A155补齐一张现代县衙官方照片的实看，形成门侧鼓研究候选；支承与图层职责仍待后继审查，未生成新图。A156以另封原创实体模型及持久图层契约解决有限规划中的深度/状态范围，不追认A155旧支承；尚无新PNG或原尺寸视觉结论。A157后继有限配方、代码审查与一次四PNG诊断另封，独立原尺寸实看仅接受局部鼓体/支承及静态持久遮挡；入口、第二用途与整体官署身份继续HOLD，不改写此前结论。A158原入口方案因两处门扇/底座穿插被拒绝；R1仅缩短两底座，经独立检查取得另审构件/状态契约的资格。固定姿态几何通过不追认原包，也不证明入口身份或实际遮挡；没有新PNG。A159另审默认/进入态的同源前景职责及精确旧合成保持，只取得有限像素配方规划资格；潜在地面覆盖不算实际遮挡通过，没有新PNG。
````

### fragment-064a41faf13ecde5edf53ac0bc08a2e9ed2fa5f88a5e52f4bc8b1a2f17b8e189

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` added:3；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A159入口离线构件/状态契约经独立审查通过：R1几何、旧源及两态各1124项前缀固定，后继各追加同一完整入口层，连接器640位置独占。当前仅可另行规划有限像素配方，没有新PNG或实际遮挡通过；入口、第二用途及官署身份仍HOLD，源采用、运行时/Human未通过。
````

### fragment-d34e862140442f1f28230ce4d30921191a371dea72917fdd6c07c38a43b20f15

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` added:7；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口R1几何与A159离线构件/状态职责已分别审定，当前转入有限像素配方规划；尚无新入口PNG、实际遮挡或身份通过。A157鼓架局部形体结论保持，第二用途提示与整体官署身份仍HOLD。2026-09-09的历史一致性与精细材质标准保持，A111仅为历史形体实验，A112直接制作顺序已被后继审查取代。
````

### fragment-1ff6e1a4dd4196afc10f382dd60dd87b9b3e69680d3bca9267577aec3223e69b

来源：`0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` `godot/labs/skeleton_lab/STATUS.md` added:21；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步协调美术设计，基于已审A159职责和R1几何另封有限像素配方，明确各实体表面、深度/共边归属、完整轮廓、透明RGBA、原创明暗与材质角色，并交独立REFUTE审查。两态共享同一源；固定全部旧源、精确合成前缀、完整连接器区域及鼓架。当前只取得配方规划资格，颜色、alpha和绘图代码尚未审定。默认深色门板仍保留，折回门扇不自动证明入口通透或真实开合。左板的第二种不同用途另审，不能拆分鼓架或门扇计数，也不以NPC、可读文字或徽标补足身份。公共源、真实门路、楼层、碰撞、保存、Report/Event及catalog保持；历史、精细材质、人物遮挡、源准入与运行时/Human待后继验收。 有限像素配方独立通过后，另审受限绘图代码并授权单次离线诊断，核对保存像素、完整旧合成前缀和同一入口源，再实际查看原尺寸两态的入口读法、地面连通与遮挡。第二种不同用途须与第一种共同支持官署身份。完整源与catalog准入、真实人物遮挡、运行时及Human各需独立证据。 root负责文档/Git及下一有限配方范围，美术设计负责原创表面配方，独立REFUTE负责配方与后续代码/实际图审查；作者、独立REFUTE和Git QA分开复核。
````

### fragment-649c2b05abbb8851cc3f8c62f31ebec42373c8577c74d08f8860be9423ffa3b6

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/BACKLOG.md` added:3；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/BACKLOG.md` removed:3。

````text
## Current A160 — Finite entrance recipe (2026-09-10)
````

### fragment-d8433c24f7d32574c8e6f209d2560ef08a3aff22e8b1cce117fecfd12cf4778b

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/BACKLOG.md` added:8；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/BACKLOG.md` removed:8。

````text
- [x] A160-P: A160的[有限入口配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-20260910/PLAN.md)经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-refute-20260910/RECIPE_REVIEW.json)通过，仅用于后继受限绘图代码。完整保留R1七实体及42面，逐位置核对696个拟不透明位置、四色和12条有限方向标记；两块石基完全遮蔽，不能宣称可见支承。九张旧源、两态1124项前缀、同一完整入口层及640位置连接器边界保持。预期字节摘要不是实际源图哈希；本轮没有新PNG、合成或视觉通过，入口、第二用途、整体官署身份及运行时/Human仍待验。
- [ ] A113-I: root下一步另派受限绘图代码实现与独立REFUTE，固定A160精确配方、逐位置账本、R1几何和A159职责。代码通过后才授权一次离线诊断：生成同一完整入口源及默认/进入态总览，实际执行各1124项旧前缀并复现旧RGBA，再各追加一次完整同源入口层。固定全部旧源、地面门槛、鼓架及640位置连接器，禁止预合成旧图替代原步骤或局部修色。默认深色门板保持，两底座在当前姿态完全遮蔽；后继须实看支承/深度、入口是否悬空或像窗板，并逐项判断原尺寸配色和方向标记。当前没有绘图或运行时准入；第二用途与官署身份、历史/精细材质、人物遮挡、源采用和Human分别待验。
````

### fragment-fcf73a90c6dff208eb4171f082bf3c68a311ef2448b469ce232b5fc08b2843c4

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/EXEC_PLAN.md` added:5；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口A160有限像素配方已独立审定，当前待另审绘图代码及单次离线诊断；完整表面归属、有限配色与透明规则已明确，没有新入口PNG或实际遮挡通过。两块底座完全不可见，支承和入口读法须在后继原尺寸图中判断。A157鼓架局部结论保持，第二用途及整体官署身份仍HOLD；历史一致性与精细材质标准未放宽，A111仍为历史形体实验。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A160输入为 `0e8b8bd0f7283c64c95625d14c5f3182b16e99f3` / tree `44c4a4abbd8e594fd1506a22edb5c873fd27ea67`，继续复用现有隔离分支与Draft PR #87。
- A160入口像素配方: A160的[有限入口配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-20260910/PLAN.md)经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-refute-20260910/RECIPE_REVIEW.json)通过，仅用于后继受限绘图代码。完整保留R1七实体及42面，逐位置核对696个拟不透明位置、四色和12条有限方向标记；两块石基完全遮蔽，不能宣称可见支承。九张旧源、两态1124项前缀、同一完整入口层及640位置连接器边界保持。预期字节摘要不是实际源图哈希；本轮没有新PNG、合成或视觉通过，入口、第二用途、整体官署身份及运行时/Human仍待验。
````

### fragment-f4d136afa941aa5030cbeea78748ffea8b561bf4791f6e32481df4d28910dc49

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/EXEC_PLAN.md` added:9；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步另派受限绘图代码实现与独立REFUTE，固定A160精确配方、逐位置账本、R1几何和A159职责。代码通过后才授权一次离线诊断：生成同一完整入口源及默认/进入态总览，实际执行各1124项旧前缀并复现旧RGBA，再各追加一次完整同源入口层。固定全部旧源、地面门槛、鼓架及640位置连接器，禁止预合成旧图替代原步骤或局部修色。默认深色门板保持，两底座在当前姿态完全遮蔽；后继须实看支承/深度、入口是否悬空或像窗板，并逐项判断原尺寸配色和方向标记。当前没有绘图或运行时准入；第二用途与官署身份、历史/精细材质、人物遮挡、源采用和Human分别待验。
- Following: 单次诊断后独立核对保存源图与两态RGBA、真实旧前缀及源哈希、域外保持和实际遮挡，再按原尺寸判断入口、支承、材质方向与通路读法；不以符号摘要或改动数量代替实际查看。失败则另立后继范围，原封包不修改。左板第二种不同用途仍须与鼓及入口共同支持官署身份；完整source/catalog、真实人物遮挡、运行时与Human分别保留独立验收。
````

### fragment-3f1c8d1f80778058ea82da26d825b3d4e0d32ba06265ed36fc5625cb9d38c875

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/EXEC_PLAN.md` added:12；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A160把五份当前入口从待规划配方更新为配方已审、待绘图代码，将A159当时的后继措辞明确作历史，刷新离线角色表及当前证据链接；参考标准、旧失败包、全部源和未知WIP保留；公共遮挡不放宽，设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。当前证据见[入口配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-20260910/PLAN.md)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-refute-20260910/RECIPE_REVIEW.json)。
````

### fragment-dd313164f203a7ef68dce4ef55604a39ed0658bf65ca3a509a591780105f270f

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158用同一路径重看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A160入口有限配方经独立审查通过：七实体/42面、696个符号位置、四色和12条有限标记已核对，两底座完全遮蔽；旧源、两态前缀与连接器保持。当前待另审绘图代码，没有新PNG或实际遮挡通过；入口、第二用途、官署身份及源采用、运行时/Human仍未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-3073f7d2fb0cead07ad626c5be8955b6198541061d27687c08090aaac1740a24

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:35。

````text
- [ ] 另审有限像素配方，明确表面/深度归属、完整轮廓与透明RGBA，再审绘图代码及单次原尺寸两态诊断。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-0ab730d671ef6930a5162886d58c8736961fe1a6d875bfa7ca75b37da9eeee8e

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:35。

````text
- [x] A160有限像素配方经独立复核；七实体/42面与696位置完整归属、四色、12条有限标记及全部透明RGBA规则已定。两石基完全遮蔽且不得删除，没有新PNG或实际合成。
- [ ] 另审受限绘图代码，再授权一次原尺寸源图与两态诊断，核对实际像素/遮挡及支承、通路和材质读法。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-8b25ef80cc035b5aa52993b7ef867a6b4a5d1ac9d8cbbb9a93dd51e5966dcb63

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 入口有限像素配方已审，待绘图代码与单次诊断（A160）**：六扇门入口A160有限像素配方已独立审定，当前待另审绘图代码及单次离线诊断；完整表面归属、有限配色与透明规则已明确，没有新入口PNG或实际遮挡通过。两块底座完全不可见，支承和入口读法须在后继原尺寸图中判断。A157鼓架局部结论保持，第二用途及整体官署身份仍HOLD；历史一致性与精细材质标准未放宽，A111仍为历史形体实验。
````

### fragment-da48e7d869a8070ce7a79defec0c3b5254e705136b663471c1364ef809ffe134

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` added:17；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A160的[有限入口配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-20260910/PLAN.md)经[独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a160-entrance-recipe-refute-20260910/RECIPE_REVIEW.json)通过，仅用于后继受限绘图代码。完整保留R1七实体及42面，逐位置核对696个拟不透明位置、四色和12条有限方向标记；两块石基完全遮蔽，不能宣称可见支承。九张旧源、两态1124项前缀、同一完整入口层及640位置连接器边界保持。预期字节摘要不是实际源图哈希；本轮没有新PNG、合成或视觉通过，入口、第二用途、整体官署身份及运行时/Human仍待验。
````

### fragment-9290ccdad2b43883c6dbc3e63bd05dce2c1ac49f8444893e6b33b2a92cc8a248

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步另派受限绘图代码实现与独立REFUTE，固定A160精确配方、逐位置账本、R1几何和A159职责。代码通过后才授权一次离线诊断：生成同一完整入口源及默认/进入态总览，实际执行各1124项旧前缀并复现旧RGBA，再各追加一次完整同源入口层。固定全部旧源、地面门槛、鼓架及640位置连接器，禁止预合成旧图替代原步骤或局部修色。默认深色门板保持，两底座在当前姿态完全遮蔽；后继须实看支承/深度、入口是否悬空或像窗板，并逐项判断原尺寸配色和方向标记。当前没有绘图或运行时准入；第二用途与官署身份、历史/精细材质、人物遮挡、源采用和Human分别待验。 **Following**：单次诊断后独立核对保存源图与两态RGBA、真实旧前缀及源哈希、域外保持和实际遮挡，再按原尺寸判断入口、支承、材质方向与通路读法；不以符号摘要或改动数量代替实际查看。失败则另立后继范围，原封包不修改。左板第二种不同用途仍须与鼓及入口共同支持官署身份；完整source/catalog、真实人物遮挡、运行时与Human分别保留独立验收。
````

### fragment-f46048425353aec416d34b142bc959905251a21d87b993ba683e0d321350077e

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:25；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:25。

````text
原A137/A140职责用于后续 `qinghe.six_doors` 三源制作与完整目录的独立视觉审查；下表A156/A157及A159/A160行仅用于独立、未绑定的离线诊断，不能移植到公共三源或catalog。本节是A45源美术职责的后继约束，不是运行时准入或像素租约；旧封存不修改，A135的扩大RGB域也不自动获得授权。依据为A45 WORK_ORDER的默认身份要求及现行[公共CONTRACT](../../godot/labs/skeleton_lab/CONTRACT.md)的A17几何、遮挡与连接器规则。
````

### fragment-c426403fe49aab99e14710a14a51fb0993f9a6f3fedec638c34f6750171b5b16

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:34。

````text
| folded_gate_assembly（仅A159职责/A160配方，实际源尚未制作） | 默认/进入态同源同锚点、固定R1姿态；A160已核对完整模型、符号轮廓与配色，实际源和视觉仍待另审 | 隐藏/重绘进入态、删除不可见底座、裁切构件、整框填色、侵占连接器、改旧源或以预合成图替代旧步骤；公共catalog绑定 |
````

### fragment-f8f0d556377fbc682deeae859ca2c556a7b7a19344954680ea50f5d3802f5726

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:44。

````text
A159仅采用另封的离线构件/状态契约，未创建实际入口源。两态各1124项A157原合成的顺序、九张源PNG、地面/楼层记录及原图RGBA比较值均固定；后继须实际复现旧前缀，再各追加一次完整272×280同源入口层，合计1125项。不能用预合成旧总览替代原步骤，也不能插入进入态已隐藏的外墙、遮盖或门板。入口层origin(184,0)、R1姿态及七实体保持；整个连接器16×40区域须零RGBA，原门板与同一地面门槛仍归连接器。几何投影并集面积696、与室内核心相交488；在该解析集合下，旧floor_ground有696处不透明，interior家具源为0，均是潜在覆盖而非新图像素或实际遮挡通过。填满32×45外框会多出744个域外位置并侵占592个连接器位置，整体右移1像素会侵占37个，均须拒绝。未来配方、绘图代码、实际源及原尺寸两态仍须分别审查；默认深色门板不能凭门扇姿态解释为已验证开放入口。公共272×256源/核心/保留区未修改，入口、第二用途及整体身份继续HOLD。独立审查发现检查器仅覆盖结构项，不能完整校验未来义务与说明文字；本次资格依赖精确封存字节和独立语义审查，后继修改不能只凭同一检查器继承通过。
````

### fragment-d06ec3a50b6a23ea2b78b113e35984c270206c458e25539a07d6eb6dd152d528

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:44。

````text
A159阶段仅采用另封的离线构件/状态契约，未创建实际入口源。两态各1124项A157原合成的顺序、九张源PNG、地面/楼层记录及原图RGBA比较值均固定；后继须实际复现旧前缀，再各追加一次完整272×280同源入口层，合计1125项。不能用预合成旧总览替代原步骤，也不能插入进入态已隐藏的外墙、遮盖或门板。入口层origin(184,0)、R1姿态及七实体保持；整个连接器16×40区域须零RGBA，原门板与同一地面门槛仍归连接器。几何投影并集面积696、与室内核心相交488；在该解析集合下，旧floor_ground有696处不透明，interior家具源为0，均是潜在覆盖而非新图像素或实际遮挡通过。填满32×45外框会多出744个域外位置并侵占592个连接器位置，整体右移1像素会侵占37个，均须拒绝。A159当时要求后继配方、绘图代码、实际源及原尺寸两态分别审查；默认深色门板不能凭门扇姿态解释为已验证开放入口。公共272×256源/核心/保留区未修改，入口、第二用途及整体身份继续HOLD。独立审查发现检查器仅覆盖结构项，不能完整校验未来义务与说明文字；A159的规划资格依赖精确封存字节和独立语义审查，后继修改不能只凭同一检查器继承通过。

A160另封有限原创配方并经独立审查，完整保留七实体、42面及每个位置的全部射线命中与遮蔽归属。拟不透明696位置，梁192、两柱各44、两扇各208、两石基各0；隐藏底座不能因最终轮廓不变而删除，也不补画石色制造可见支承。四个既有木色数值分配有限表面明暗，12条方向标记覆盖53位置，不声明树种、物理木纹或精细材质通过。两态旧源和1124项前缀保持，拟各追加同一完整272×280层；预期RGBA字节摘要只约束后继制作，不填入实际源路径/PNG/RGBA验收字段。当前无新图、合成或实际遮挡；进入态潜在地面覆盖696、室内家具源0和核心交集488仍不是实际遮挡通过。完整符号账本、零RGBA边界及全部语义说明均纳入精确封存复核，仍不能把检查器当作任意后继配方准入器。另审绘图代码后才可单次诊断并实际查看原尺寸源与两态；支承是否可读、默认暗板与通路关系、色纹及官署身份继续待验。 独立审查另指出说明中横梁两段“不等长”的文字不准；冻结端点实际上各6位置，颜色与位置不同。后继只按精确端点和账本执行，不据该文字改变长度，原封包保留。
````

### fragment-16c1f1d86e75f7de1f5519da6725efcfd92616f96ef4c284121c4f7caf3a1ec9

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:58；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:58。

````text
A140仅为有限形体研究明确以上两行职责后继，旧A137版本与A138/A139拒绝证据留在Git历史及封存中。新表意是状态专用建筑示意：顶面screen_y=24+floor((plan_y-24)*21/26)，墙面y192..232表示高度，不是平面可走坐标；进入后一楼保持原1:1网格。原alpha、中央遮挡与连接器规则不变，无公共契约或校验器修改。工程示意可解释该约定，不证明成品可读、历史合适或统一物理相机；北入口真实组合及南侧接近人物的遮挡另须实际验证。A141已独立复核176项配方并完成单次研究；技术与屋顶/墙面改善不证明两种提示、守卫式入口或源准入。A141实际查看结论见[原审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a141-refute-20260910/RENDER_REVIEW.json)。A142定位的北门在新屋顶组合中仍读作顶部附属物，见[连接器比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a142-refute-20260910/COMPARISON_REVIEW.json)。A143按真实支路完成街面总览，道路接近已清楚，但石块、黄铜条与连续屋面的衔接仍像封堵门槛；见[街面比较审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a143-refute-20260910/COMPARISON_REVIEW.json)。A144另审256像素RGB范围；A145六项配方与单次诊断已独立复核，去亮铜后暗槽仍像屋顶边缘凸块，入口HOLD。A146职责核对与A147共同支承试验保留历史。A148 B经A149审查后由A150拒绝；A151固定连续坡面及入口分层，A152完成方向清点、有限配方、一次八PNG诊断和独立复验。A153再作单次两PNG局部试验，封闭窗格读法减弱但执勤提示仍HOLD。新图的入口/形体改善不改写旧图结论，也不解除整体官署身份HOLD；全部封存保留，候选2的验收放宽未采用。A155补齐一张现代县衙官方照片的实看，形成门侧鼓研究候选；支承与图层职责仍待后继审查，未生成新图。A156以另封原创实体模型及持久图层契约解决有限规划中的深度/状态范围，不追认A155旧支承；尚无新PNG或原尺寸视觉结论。A157后继有限配方、代码审查与一次四PNG诊断另封，独立原尺寸实看仅接受局部鼓体/支承及静态持久遮挡；入口、第二用途与整体官署身份继续HOLD，不改写此前结论。A158原入口方案因两处门扇/底座穿插被拒绝；R1仅缩短两底座，经独立检查取得另审构件/状态契约的资格。固定姿态几何通过不追认原包，也不证明入口身份或实际遮挡；没有新PNG。A159另审默认/进入态的同源前景职责及精确旧合成保持，只取得有限像素配方规划资格；潜在地面覆盖不算实际遮挡通过，没有新PNG。A160再审有限像素配方，完整模型与逐位置表面/四色/有限标记通过符号复核；两底座完全遮蔽的限制明确。没有新PNG或实际合成，受限代码与原尺寸图像仍须另审。
````

### fragment-28162f7364d0f7f4a72af08ba9c0532f1ab7514430b1eecd264fcc998103dc1f

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` added:3；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-10。A160入口有限配方经独立审查通过：七实体/42面、696个符号位置、四色和12条有限标记已核对，两底座完全遮蔽；旧源、两态前缀与连接器保持。当前待另审绘图代码，没有新PNG或实际遮挡通过；入口、第二用途、官署身份及源采用、运行时/Human仍未通过。
````

### fragment-6349dc01f30ee89067838021b60e27e6b7aaa0f078a3011b67034b36d42e7743

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` added:7；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口A160有限像素配方已独立审定，当前待另审绘图代码及单次离线诊断；完整表面归属、有限配色与透明规则已明确，没有新入口PNG或实际遮挡通过。两块底座完全不可见，支承和入口读法须在后继原尺寸图中判断。A157鼓架局部结论保持，第二用途及整体官署身份仍HOLD；历史一致性与精细材质标准未放宽，A111仍为历史形体实验。
````

### fragment-f068ad1923950a5536ebf1f9f0418ec7bfa99b4b2ab0d95e13af79bd7de160ef

来源：`8c7f98fb9795de2d5fc0377fdd6caabe286508b6` `godot/labs/skeleton_lab/STATUS.md` added:21；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步另派受限绘图代码实现与独立REFUTE，固定A160精确配方、逐位置账本、R1几何和A159职责。代码通过后才授权一次离线诊断：生成同一完整入口源及默认/进入态总览，实际执行各1124项旧前缀并复现旧RGBA，再各追加一次完整同源入口层。固定全部旧源、地面门槛、鼓架及640位置连接器，禁止预合成旧图替代原步骤或局部修色。默认深色门板保持，两底座在当前姿态完全遮蔽；后继须实看支承/深度、入口是否悬空或像窗板，并逐项判断原尺寸配色和方向标记。当前没有绘图或运行时准入；第二用途与官署身份、历史/精细材质、人物遮挡、源采用和Human分别待验。 单次诊断后独立核对保存源图与两态RGBA、真实旧前缀及源哈希、域外保持和实际遮挡，再按原尺寸判断入口、支承、材质方向与通路读法；不以符号摘要或改动数量代替实际查看。失败则另立后继范围，原封包不修改。左板第二种不同用途仍须与鼓及入口共同支持官署身份；完整source/catalog、真实人物遮挡、运行时与Human分别保留独立验收。 root负责文档/Git及后继绘图租约；绘图实现与独立REFUTE另行派发，分别负责受限代码/单次诊断和代码/实际图复核；作者、独立REFUTE和Git QA分开复核。
````

### fragment-1365dc97bf5931b166da78d7f31775f53b2636ab8bcdd75fc2dcb6a8b9410b6e

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/BACKLOG.md` added:3；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/BACKLOG.md` removed:3。

````text
## Current A161 — Entrance diagnostic (2026-09-11)
````

### fragment-d55fe038a12a5ebf8d86b0f7213a66685b0aad5848812dd4823c49b6c7b14e9d

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/BACKLOG.md` added:8；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/BACKLOG.md` removed:8。

````text
- [x] A161-D: A161按已审代码完成[一次三图诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)，经[独立像素与原尺寸审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)确认技术一致。实际入口源696像素不透明、75464位置零RGBA；两态各实际重放1124项旧前缀，再追加同一完整入口源，各1125项、各改变696像素。九张旧源与640位置连接器保持。门框轮廓有局部改善，但门扇/柱/支承层次仍不清，进入态木架/围栏风险保留；不通过守卫式入口、第二用途或整体身份，未采用源图或接入运行时。
- [ ] A113-I: root下一步为同一未绑定入口另立形体与遮挡修订范围，优先解决柱、折回门扇和可见落地关系在原尺寸下混成小木架/围栏的问题。先复核本次实际失败图与既有参考，说明怎样区分构件和支承，再决定是否需要R1实体或姿态的受限后继；任何几何、alpha或配方变化须另审，不能直接改封存图或继续逐像素调色。保留真实门路、九张旧源、默认暗板及两态同源职责；入口尚未通过，不转入整屋成品或运行时。
````

### fragment-60296e4c586fd6a086dcb82bf111f9aef2d55c60be6042a154e24cf43c5da258

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/EXEC_PLAN.md` added:5；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口A161受限代码经独立审查后完成一次三PNG离线诊断，保存像素及两态各1125项实际合成通过独立复核。原尺寸门框轮廓比旧黑矩形明确，但柱、折回门扇和落地支承仍难辨认，进入态有小木架/围栏读法风险；默认暗板保持。下一步收敛到入口形体与遮挡关系，入口、第二用途及整体官署身份仍HOLD；历史和精细材质未通过。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A161输入为 `8c7f98fb9795de2d5fc0377fdd6caabe286508b6` / tree `b25ea2efb2f0328394d5ebdd6c38c4f64710796f`，继续复用现有隔离分支与Draft PR #87。
- A161入口离线诊断: A161按已审代码完成[一次三图诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)，经[独立像素与原尺寸审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)确认技术一致。实际入口源696像素不透明、75464位置零RGBA；两态各实际重放1124项旧前缀，再追加同一完整入口源，各1125项、各改变696像素。九张旧源与640位置连接器保持。门框轮廓有局部改善，但门扇/柱/支承层次仍不清，进入态木架/围栏风险保留；不通过守卫式入口、第二用途或整体身份，未采用源图或接入运行时。
````

### fragment-4163138f16ea8a7aa7a039a9a6f783360b8423d99ec7f45c363e4098e76f5106

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/EXEC_PLAN.md` added:9；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步为同一未绑定入口另立形体与遮挡修订范围，优先解决柱、折回门扇和可见落地关系在原尺寸下混成小木架/围栏的问题。先复核本次实际失败图与既有参考，说明怎样区分构件和支承，再决定是否需要R1实体或姿态的受限后继；任何几何、alpha或配方变化须另审，不能直接改封存图或继续逐像素调色。保留真实门路、九张旧源、默认暗板及两态同源职责；入口尚未通过，不转入整屋成品或运行时。
- Following: 修订范围独立审定后再按所需几何、职责、有限配方和代码逐项审查，只执行获准的一次诊断，并实看入口、门槛、支承、材质方向和两态连续性。左板第二种不同用途仍须与鼓及入口共同支持官署身份，不能用NPC、文字或重复计数补足。完整source/catalog、真实人物遮挡/净空/运动、历史与精细材质、运行时及Human各需独立证据。
````

### fragment-80f85548862d457fc7ff77ec43cabd514452898526d81d930e6fcaab4aec6b73

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/EXEC_PLAN.md` added:12；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A161将五份当前入口从待绘图改为实际诊断与视觉HOLD，刷新两份美术手册日期及入口源职责表，把A160未出图措辞明确归入当时历史；保留参考标准、拒绝证据、全部源和未知WIP；公共遮挡不放宽，设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。当前证据见[实际诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)及[独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。
````

### fragment-318c84777cd7c69b9fe7fdd6d0b99fe624e255905a477b7f36fc9b8682f94d7f

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-a5c8f516cfeee5b394f97988f6d6586c9b0d202b4b5ea7c0988b349fc92b58fb

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158用同一路径重看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A161已完成受限代码审查及一次三PNG诊断：实际696像素入口源、两态各1125项合成及各696像素改变通过独立技术复核。原尺寸仅确认门框轮廓改善，门扇/柱/落地关系及进入态围栏读法仍HOLD；精细材质、第二用途、官署身份及源采用、运行时/Human未通过。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-4e76d733a1f226a73a96840723d4061b443dc648d39e23540eedf18407b7f5a7

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:36。

````text
- [ ] 另审受限绘图代码，再授权一次原尺寸源图与两态诊断，核对实际像素/遮挡及支承、通路和材质读法。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-081645451c7bfa40286e1d4f0bb702dee529e4d4b94af07f3b7f729e2678d390

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:36。

````text
- [x] A161受限代码、一次三PNG诊断及独立实际像素/原尺寸审查完成；两态各1125项、各696像素改变，旧源和连接器保持，门框轮廓仅有局部改善。
- [ ] 另立入口形体/遮挡修订范围，解决门扇、柱与落地支承层次及进入态围栏读法；不直接调色或重画已封图。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-fdc62f5a37240891afadabf709d0ccea39ca3b087cf597ddfc9530623bcb9853

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-a9e848d813ecd6f79b115ccfd2c6c286c25304ea94c8ce37ef21b9c7e1353926

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 入口单次诊断完成，支承与门扇层次仍HOLD（A161）**：六扇门入口A161受限代码经独立审查后完成一次三PNG离线诊断，保存像素及两态各1125项实际合成通过独立复核。原尺寸门框轮廓比旧黑矩形明确，但柱、折回门扇和落地支承仍难辨认，进入态有小木架/围栏读法风险；默认暗板保持。下一步收敛到入口形体与遮挡关系，入口、第二用途及整体官署身份仍HOLD；历史和精细材质未通过。
````

### fragment-0913587837be6c5a15b4945bedf16929107b83780d8849a5c4b8129f27685239

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` added:17；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A161按已审代码完成[一次三图诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)，经[独立像素与原尺寸审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)确认技术一致。实际入口源696像素不透明、75464位置零RGBA；两态各实际重放1124项旧前缀，再追加同一完整入口源，各1125项、各改变696像素。九张旧源与640位置连接器保持。门框轮廓有局部改善，但门扇/柱/支承层次仍不清，进入态木架/围栏风险保留；不通过守卫式入口、第二用途或整体身份，未采用源图或接入运行时。
````

### fragment-427ff801c20ec4b23da6a40fc1e1db7245dc9167899b2a20187fca50e6afcca3

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步为同一未绑定入口另立形体与遮挡修订范围，优先解决柱、折回门扇和可见落地关系在原尺寸下混成小木架/围栏的问题。先复核本次实际失败图与既有参考，说明怎样区分构件和支承，再决定是否需要R1实体或姿态的受限后继；任何几何、alpha或配方变化须另审，不能直接改封存图或继续逐像素调色。保留真实门路、九张旧源、默认暗板及两态同源职责；入口尚未通过，不转入整屋成品或运行时。 **Following**：修订范围独立审定后再按所需几何、职责、有限配方和代码逐项审查，只执行获准的一次诊断，并实看入口、门槛、支承、材质方向和两态连续性。左板第二种不同用途仍须与鼓及入口共同支持官署身份，不能用NPC、文字或重复计数补足。完整source/catalog、真实人物遮挡/净空/运动、历史与精细材质、运行时及Human各需独立证据。
````

### fragment-b3238d7c93c2cd8961bab7bac78f1f561642290fd57ee583af317df0f1496f67

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:25。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第25行；UTF-8 SHA256 `b3238d7c93c2cd8961bab7bac78f1f561642290fd57ee583af317df0f1496f67`。

### fragment-5b2d82806804381fad91b49bb0374e91aee2fb99678a5d43080625eb8d6fb8e0

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:34。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第34行；UTF-8 SHA256 `5b2d82806804381fad91b49bb0374e91aee2fb99678a5d43080625eb8d6fb8e0`。

### fragment-078c7ab208a2a673e68478cac591ba1999ccb4d05705605aba80d31d1320f76f

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:46。

````text
A160另封有限原创配方并经独立审查，完整保留七实体、42面及每个位置的全部射线命中与遮蔽归属。拟不透明696位置，梁192、两柱各44、两扇各208、两石基各0；隐藏底座不能因最终轮廓不变而删除，也不补画石色制造可见支承。四个既有木色数值分配有限表面明暗，12条方向标记覆盖53位置，不声明树种、物理木纹或精细材质通过。两态旧源和1124项前缀保持，拟各追加同一完整272×280层；预期RGBA字节摘要只约束后继制作，不填入实际源路径/PNG/RGBA验收字段。当前无新图、合成或实际遮挡；进入态潜在地面覆盖696、室内家具源0和核心交集488仍不是实际遮挡通过。完整符号账本、零RGBA边界及全部语义说明均纳入精确封存复核，仍不能把检查器当作任意后继配方准入器。另审绘图代码后才可单次诊断并实际查看原尺寸源与两态；支承是否可读、默认暗板与通路关系、色纹及官署身份继续待验。 独立审查另指出说明中横梁两段“不等长”的文字不准；冻结端点实际上各6位置，颜色与位置不同。后继只按精确端点和账本执行，不据该文字改变长度，原封包保留。
````

### fragment-13207af4b020980289444b72013f4fa342bfe6913fed32f6a6983e61e9ee9743

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:46。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第46行；UTF-8 SHA256 `13207af4b020980289444b72013f4fa342bfe6913fed32f6a6983e61e9ee9743`。

### fragment-d8087e94dd440b43966569059335e44cabe26995d133626cbbe0a4769b55af5b

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:60。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第62行；UTF-8 SHA256 `d8087e94dd440b43966569059335e44cabe26995d133626cbbe0a4769b55af5b`。

### fragment-172047bd7901eb751f52e8791feb52920212d42a5e2e79bae9be29d5322f2eb8

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` added:3；`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A161已完成受限代码审查及一次三PNG诊断：实际696像素入口源、两态各1125项合成及各696像素改变通过独立技术复核。原尺寸仅确认门框轮廓改善，门扇/柱/落地关系及进入态围栏读法仍HOLD；精细材质、第二用途、官署身份及源采用、运行时/Human未通过。
````

### fragment-245c19a4fbadb6405f1df8acc0c4d22707f0deb4acda83b6fbff6bd920d71f8e

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` added:7；`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口A161受限代码经独立审查后完成一次三PNG离线诊断，保存像素及两态各1125项实际合成通过独立复核。原尺寸门框轮廓比旧黑矩形明确，但柱、折回门扇和落地支承仍难辨认，进入态有小木架/围栏读法风险；默认暗板保持。下一步收敛到入口形体与遮挡关系，入口、第二用途及整体官署身份仍HOLD；历史和精细材质未通过。
````

### fragment-f99bb09fda6007fed4194ab2ba52620b3b8aff90460361f40f64bc911fafd847

来源：`f3d3fd9b8594e081a6b07c6bcce5818770b471f7` `godot/labs/skeleton_lab/STATUS.md` added:21；`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步为同一未绑定入口另立形体与遮挡修订范围，优先解决柱、折回门扇和可见落地关系在原尺寸下混成小木架/围栏的问题。先复核本次实际失败图与既有参考，说明怎样区分构件和支承，再决定是否需要R1实体或姿态的受限后继；任何几何、alpha或配方变化须另审，不能直接改封存图或继续逐像素调色。保留真实门路、九张旧源、默认暗板及两态同源职责；入口尚未通过，不转入整屋成品或运行时。 修订范围独立审定后再按所需几何、职责、有限配方和代码逐项审查，只执行获准的一次诊断，并实看入口、门槛、支承、材质方向和两态连续性。左板第二种不同用途仍须与鼓及入口共同支持官署身份，不能用NPC、文字或重复计数补足。完整source/catalog、真实人物遮挡/净空/运动、历史与精细材质、运行时及Human各需独立证据。 root负责文档/Git及下一受限修订范围；本轮绘图作者和独立REFUTE已完成封存交接，Git QA负责精确提交的发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-261029752a1caefbf3d259581644b9d2942d44d9772e8b8ab929d961c97b0588

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/BACKLOG.md` added:3；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/BACKLOG.md` removed:3。

````text
## Current A162 — Entrance form revision scope (2026-09-11)
````

### fragment-c263f6e5d53a047e61fffb806a634e2aa40b8c95d82bd8a3796d714f21e7c47e

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/BACKLOG.md` added:6；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/BACKLOG.md` removed:6。

````text
- [x] A113-T: PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158及A162用同一路径实看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。禁止连带提升源采用或成品验收。
````

### fragment-848a8bd1ddce8320a6dab2db5d3fca0fd6395377aa6167c8ed9f633679ec812c

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/BACKLOG.md` added:8；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/BACKLOG.md` removed:8。

````text
- [x] A162-P: A162的[单一后置折叶方案](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-design-20260911/DESIGN.md)经[独立几何与范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-refute-20260911/FORM_REVIEW.json)通过，仅取得另审A159离线构件/状态契约后继的资格。七实体/42面、全21对无体积穿插；分析并集932，连接器交集0，旧室内家具alpha交集0。两底座各120、两柱各128为分析可见位置；两门扇从各208减为78，覆盖总量增加236，横梁更重。没有新PNG、色纹配方、实际遮挡或视觉通过；进入态木架风险、默认暗板与整体身份HOLD保持。
- [ ] A113-I: root下一步为已审A162精确R2方案另立A159离线构件/状态契约后继，逐项替换几何、姿态标签、分析并集/遮挡和未来配方义务，保留其余来源、旧1124项前缀、两态同源同锚点、完整追加及连接器职责。不能继承旧696位置、A160色纹/预期RGBA或A161绘图代码的制作资格；先完成独立契约审查，再决定有限配方范围。默认暗板不改，旧封存和九张旧源保持。
````

### fragment-511e1b0b0a80e66a70007c27561bf90d79496850a16756b18c2045b679296eae

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/EXEC_PLAN.md` added:5；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口A162后置折叶R2方案经独立复核，完整几何与潜在遮挡数值一致，只取得离线契约后继审查资格。方案把门扇移到柱后，预计露出柱脚；门扇可见面积缩减、横梁增重及进入态木架风险明确保留。A161三张实图与失败/局部改善结论不变，本轮没有新PNG或制作授权；入口、第二用途及整体官署身份仍HOLD。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A162输入为 `f3d3fd9b8594e081a6b07c6bcce5818770b471f7` / tree `6c62c29b757e562294c0fcdf6168d48abf296e66`，继续复用现有隔离分支与Draft PR #87。
- A162入口形体修订范围: A162的[单一后置折叶方案](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-design-20260911/DESIGN.md)经[独立几何与范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-refute-20260911/FORM_REVIEW.json)通过，仅取得另审A159离线构件/状态契约后继的资格。七实体/42面、全21对无体积穿插；分析并集932，连接器交集0，旧室内家具alpha交集0。两底座各120、两柱各128为分析可见位置；两门扇从各208减为78，覆盖总量增加236，横梁更重。没有新PNG、色纹配方、实际遮挡或视觉通过；进入态木架风险、默认暗板与整体身份HOLD保持。
````

### fragment-ea059a946a61d68228ac2505d5ead29ac7fcbbb94a87f974f1dde029d6edee2e

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/EXEC_PLAN.md` added:9；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步为已审A162精确R2方案另立A159离线构件/状态契约后继，逐项替换几何、姿态标签、分析并集/遮挡和未来配方义务，保留其余来源、旧1124项前缀、两态同源同锚点、完整追加及连接器职责。不能继承旧696位置、A160色纹/预期RGBA或A161绘图代码的制作资格；先完成独立契约审查，再决定有限配方范围。默认暗板不改，旧封存和九张旧源保持。
- Following: 离线契约后继独立通过后，另审适用于R2完整模型的有限配方与绘图代码，才可授权一次诊断；需实际原尺寸区分门扇/柱/底座/横梁并复核进入态木架风险，不能用计数或加纹理代替。左板第二种不同用途、整体官署身份、历史与精细材质、完整source/catalog、人物净空/运动、运行时和Human仍各有独立证据门。
````

### fragment-8a8266e01e752a92bf539ff888ac6bb98a42f5d628139a8ecd22b4690ff9a085

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/EXEC_PLAN.md` added:12；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A162将五份当前入口同步为已审形体范围与待审离线契约，补入门扇缩减/覆盖增加代价并刷新实际参考复核链接；A161实图保留为历史失败/局部改善证据，旧配方和制作授权不延用，全部源、封存及未知WIP保留；公共遮挡不放宽，设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。本轮范围见[后置折叶方案](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-design-20260911/DESIGN.md)及[独立范围复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-refute-20260911/FORM_REVIEW.json)；A161对照见[实际诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)及[独立图像复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。
````

### fragment-8225e993411e20084dd7cbbf654f22ddb00cfac16115813302c114fcf384a1f0

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158及A162用同一路径实看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A162已独立复核单一后置折叶R2几何与修订范围；七实体/42面、21对无体积穿插，932个分析投影位置及潜在覆盖可复算。只取得另审离线构件/状态契约的资格，没有新PNG或视觉通过；A161进入态木架风险及默认暗板保持，精细材质未通过，第二用途及官署身份继续HOLD。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-84bf0c247f37a839c18d541a39b143192a5cc3f4ba6e3b94d1f868e428620ae7

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:37。

````text
- [ ] 另立入口形体/遮挡修订范围，解决门扇、柱与落地支承层次及进入态围栏读法；不直接调色或重画已封图。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-0aa56fae6a17aaefc4dc6b8fe53a5a1805165309515c90294d2beddeee32b16a

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:37。

````text
- [x] A162单一后置折叶R2范围经独立复核；7实体/42面、932个分析位置及潜在遮挡一致，无体积穿插；覆盖增加、门扇可见面缩减和进入态木架风险保留。没有新PNG。
- [ ] 另审A159离线几何/状态契约后继，明确R2姿态、分析义务与未来配方范围；不继承旧696账本或旧制作授权。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-2021a7aa41068ae9a29b05aa967500b6d5d1e2f2464b6c36f554a2b98a5cba2b

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 后置折叶形体范围已审，待离线契约后继（A162）**：六扇门入口A162后置折叶R2方案经独立复核，完整几何与潜在遮挡数值一致，只取得离线契约后继审查资格。方案把门扇移到柱后，预计露出柱脚；门扇可见面积缩减、横梁增重及进入态木架风险明确保留。A161三张实图与失败/局部改善结论不变，本轮没有新PNG或制作授权；入口、第二用途及整体官署身份仍HOLD。
````

### fragment-b526f093eb915ece58af4f3ac8c3bada428d1ad083296d2511277075c8e3100f

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A158及A162通过代码按3996×2499原尺寸实看同一县衙官方照片，A162原图及页面分别与A158记录的字节摘要一致，见[本轮入口参考复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-integration-20260911/REFERENCE_REVIEW.json)。只借鉴后方低屋门框/退进关系，前景彩绘牌坊及被现代设施遮住的支承不移植；门轴、底座尺度及折回姿态均为原创假设。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-9b567995d43b80a2056d590684dd4d778088744dfb3998f98f0a061d5756212c

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` added:17；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A162的[单一后置折叶方案](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-design-20260911/DESIGN.md)经[独立几何与范围审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-entrance-form-refute-20260911/FORM_REVIEW.json)通过，仅取得另审A159离线构件/状态契约后继的资格。七实体/42面、全21对无体积穿插；分析并集932，连接器交集0，旧室内家具alpha交集0。两底座各120、两柱各128为分析可见位置；两门扇从各208减为78，覆盖总量增加236，横梁更重。没有新PNG、色纹配方、实际遮挡或视觉通过；进入态木架风险、默认暗板与整体身份HOLD保持。
````

### fragment-d606c73afe800988d9749de66581a7d58f5487b671995709e600f839fcbf3351

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步为已审A162精确R2方案另立A159离线构件/状态契约后继，逐项替换几何、姿态标签、分析并集/遮挡和未来配方义务，保留其余来源、旧1124项前缀、两态同源同锚点、完整追加及连接器职责。不能继承旧696位置、A160色纹/预期RGBA或A161绘图代码的制作资格；先完成独立契约审查，再决定有限配方范围。默认暗板不改，旧封存和九张旧源保持。 **Following**：离线契约后继独立通过后，另审适用于R2完整模型的有限配方与绘图代码，才可授权一次诊断；需实际原尺寸区分门扇/柱/底座/横梁并复核进入态木架风险，不能用计数或加纹理代替。左板第二种不同用途、整体官署身份、历史与精细材质、完整source/catalog、人物净空/运动、运行时和Human仍各有独立证据门。
````

### fragment-c165857846cd0d5195d01379433f6f28a3753b25ea6cce909f10efb424182bfc

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:49。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第49行；UTF-8 SHA256 `c165857846cd0d5195d01379433f6f28a3753b25ea6cce909f10efb424182bfc`。

### fragment-0e772de68e31aa62286a34ac088c0c0cf3fab631defc7cc755f5b114c8d8b810

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` added:3；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A162已独立复核单一后置折叶R2几何与修订范围；七实体/42面、21对无体积穿插，932个分析投影位置及潜在覆盖可复算。只取得另审离线构件/状态契约的资格，没有新PNG或视觉通过；A161进入态木架风险及默认暗板保持，精细材质未通过，第二用途及官署身份继续HOLD。
````

### fragment-d6fc80e4104c66d55574698a0a40449bedfd8bf413e219b98354e187f8284cc9

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` added:7；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口A162后置折叶R2方案经独立复核，完整几何与潜在遮挡数值一致，只取得离线契约后继审查资格。方案把门扇移到柱后，预计露出柱脚；门扇可见面积缩减、横梁增重及进入态木架风险明确保留。A161三张实图与失败/局部改善结论不变，本轮没有新PNG或制作授权；入口、第二用途及整体官署身份仍HOLD。
````

### fragment-ca33ecd7d69bcb27a04d78948dec5658baf30a2c5a09a42171b598e72143e5c2

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` added:9；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A158及A162通过代码按3996×2499原尺寸实看同一县衙官方照片，A162原图及页面分别与A158记录的字节摘要一致，见[本轮入口参考复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-integration-20260911/REFERENCE_REVIEW.json)。只借鉴后方低屋门框/退进关系，前景彩绘牌坊及被现代设施遮住的支承不移植；门轴、底座尺度及折回姿态均为原创假设。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-a27d8726bc024cfb0e8a1852f1723c56a84a7a469d83f39c6bca4e66692eb6e3

来源：`dce76a8bb23dc8d991eae881404e936b1a480869` `godot/labs/skeleton_lab/STATUS.md` added:21；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步为已审A162精确R2方案另立A159离线构件/状态契约后继，逐项替换几何、姿态标签、分析并集/遮挡和未来配方义务，保留其余来源、旧1124项前缀、两态同源同锚点、完整追加及连接器职责。不能继承旧696位置、A160色纹/预期RGBA或A161绘图代码的制作资格；先完成独立契约审查，再决定有限配方范围。默认暗板不改，旧封存和九张旧源保持。 离线契约后继独立通过后，另审适用于R2完整模型的有限配方与绘图代码，才可授权一次诊断；需实际原尺寸区分门扇/柱/底座/横梁并复核进入态木架风险，不能用计数或加纹理代替。左板第二种不同用途、整体官署身份、历史与精细材质、完整source/catalog、人物净空/运动、运行时和Human仍各有独立证据门。 root负责文档/Git与下一离线契约后继范围；形体作者及独立REFUTE已完成本轮交接，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-84306c157df999d2f8a52d028074ba0b98937fd4c3df95f8245c3f562a76728e

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/BACKLOG.md` added:3；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/BACKLOG.md` removed:3。

````text
## Current A163 — Entrance state contract successor (2026-09-11)
````

### fragment-92c4001a48ae264637177fad9ca0cf7e50b1ca18014cd4eb8b184ee8bcba7275

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/BACKLOG.md` added:8；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/BACKLOG.md` removed:8。

````text
- [x] A163-C: A163的[后置折叶离线构件/状态契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-contract-20260911/DESIGN.md)经[独立契约审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-refute-20260911/CONTRACT_REVIEW.json)通过，明确采用A162精确R2几何与姿态，并逐项替换旧R1分析义务。分析并集932、几何核心708、21对为6面接触/15分离/零体积穿插；这些仍非新图alpha或实际遮挡。九张旧源、两态1124项前缀、同一272×280构件在(184,0)完整追加一次、连接器及默认暗板职责保持。只准另审R2有限配方；旧696账本、A160色纹/预期RGBA和A161绘图授权不延用。没有新PNG、视觉通过、源采用或运行时/Human验收。
- [ ] A113-I: root下一步为已审A163契约另立适用于A162精确R2模型的有限配方规划租约，明确完整42面及隐藏候选的归属、边界、各新增可见石木表面、透明RGBA和未来精确覆盖；逐项独立审查后再决定绘图代码范围。不继承旧696账本、A160调色/纹理标记/预期RGBA或A161绘图授权。默认暗板、九张旧源、旧双态前缀及全部封存保持。
````

### fragment-6890aec99dda5fedd099d2b1d2a194baa88dc2e001692062c474fda19d26868c

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/EXEC_PLAN.md` added:5；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口A163后置折叶离线构件/状态契约已独立通过，A162精确R2几何、姿态及932/708分析义务已与双态合成职责对齐。旧源、旧1124项前缀、同源同锚点完整追加及连接器职责保持。本轮没有新PNG或制作授权；门扇可见面缩减、横梁增重、默认暗板及进入态木架风险仍待实际图像复核，入口、第二用途与整体官署身份继续HOLD。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A163输入为 `dce76a8bb23dc8d991eae881404e936b1a480869` / tree `53b6fe4cc465e74c55dd6b1ad55701eab577a009`，继续复用现有隔离分支与Draft PR #87。
- A163入口离线契约: A163的[后置折叶离线构件/状态契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-contract-20260911/DESIGN.md)经[独立契约审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-refute-20260911/CONTRACT_REVIEW.json)通过，明确采用A162精确R2几何与姿态，并逐项替换旧R1分析义务。分析并集932、几何核心708、21对为6面接触/15分离/零体积穿插；这些仍非新图alpha或实际遮挡。九张旧源、两态1124项前缀、同一272×280构件在(184,0)完整追加一次、连接器及默认暗板职责保持。只准另审R2有限配方；旧696账本、A160色纹/预期RGBA和A161绘图授权不延用。没有新PNG、视觉通过、源采用或运行时/Human验收。
````

### fragment-75220f51220ac52f745d70eaebc992746a1f638b2df31e885a76c9bdc122e149

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/EXEC_PLAN.md` added:9；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步为已审A163契约另立适用于A162精确R2模型的有限配方规划租约，明确完整42面及隐藏候选的归属、边界、各新增可见石木表面、透明RGBA和未来精确覆盖；逐项独立审查后再决定绘图代码范围。不继承旧696账本、A160调色/纹理标记/预期RGBA或A161绘图授权。默认暗板、九张旧源、旧双态前缀及全部封存保持。
- Following: 有限配方独立通过后，另审受限绘图代码并授权一次诊断，核对实际源图与两态原尺寸的门扇/柱/基座/横梁、真实遮挡、默认暗板和进入态木架风险。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、运行时及Human仍分别验收。
````

### fragment-34a1fb02cc4ab6016aa34d95c364d9e733aa5591d4927690c4ab6a932aee0ef5

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/EXEC_PLAN.md` added:12；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A163将五份既有当前入口同步为已审离线契约与待审有限配方，修复当前契约/审查链接并将参考复核明确标为A162；旧A159契约、A162形体、A161实图和全部封存保持，旧配方与制作授权不延用，未知WIP保留；公共遮挡不放宽，设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。本轮范围见[离线契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-contract-20260911/DESIGN.md)及[独立契约复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-refute-20260911/CONTRACT_REVIEW.json)；A161对照见[实际诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)及[独立图像复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。
````

### fragment-6af342826404e776cb9f21ce1f304b49ff1cd5f328ba5f3d7ed675dcd6b6b6b8

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158及A162用同一路径实看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A163后置折叶离线构件/状态契约经独立审查通过，A162精确R2几何、姿态和932/708分析义务已同步；九张旧源、双态同源同锚点及连接器职责保持。只准另审有限配方，没有新PNG或视觉通过；默认暗板、进入态木架风险、精细材质、第二用途及官署身份仍待验。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-87effc6420b1c8362d082bcf0c239a1e22a354ff924512d11a7de37579daac21

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:38。

````text
- [ ] 另审A159离线几何/状态契约后继，明确R2姿态、分析义务与未来配方范围；不继承旧696账本或旧制作授权。守卫式入口、左板第二用途及整体官署身份继续HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-cc74f1ec20bb7f81fb399795ca3d546034c9167144542ca5b9c065e7122cd73f

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:38。

````text
- [x] A163后置折叶离线构件/状态契约独立通过；精确R2几何、姿态和932/708分析义务已替换，九张旧源、两态1124项前缀、完整同源追加和连接器职责保持。没有新PNG。
- [ ] 另审R2有限配方，逐面明确石木表面、隐藏候选、边界、透明RGBA与未来覆盖；不继承旧696账本或旧制作授权。入口、第二用途及整体官署身份仍HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-ac8ca4e5b69528a1b866cad2a4bd64a4ea31480ce51399758031c283f82e36ea

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 后置折叶离线契约已审，待有限配方（A163）**：六扇门入口A163后置折叶离线构件/状态契约已独立通过，A162精确R2几何、姿态及932/708分析义务已与双态合成职责对齐。旧源、旧1124项前缀、同源同锚点完整追加及连接器职责保持。本轮没有新PNG或制作授权；门扇可见面缩减、横梁增重、默认暗板及进入态木架风险仍待实际图像复核，入口、第二用途与整体官署身份继续HOLD。
````

### fragment-a4e52a2635e4bb12b2b736723fb30527f1c8421fae7afe4fb2b5ab85950c832d

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:7。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A158及A162通过代码按3996×2499原尺寸实看同一县衙官方照片，A162原图及页面分别与A158记录的字节摘要一致，见[A162入口参考复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-integration-20260911/REFERENCE_REVIEW.json)。只借鉴后方低屋门框/退进关系，前景彩绘牌坊及被现代设施遮住的支承不移植；门轴、底座尺度及折回姿态均为原创假设。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见下方艺术参考标准。 详见[既有规划文档交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a112-coordinator-20260909/HANDOFF.md)及[A113标准与来源核对交接](D:/Documents/Dev/Jianghu-outputs/qinghe-a113-coordinator-20260909/HANDOFF.md)。
````

### fragment-e9656c6b0ad0fc8cb65bb458fa6e605ffbc361e7804be5e0c43e0ddb87c2e067

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` added:17；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A163的[后置折叶离线构件/状态契约](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-contract-20260911/DESIGN.md)经[独立契约审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a163-entrance-state-refute-20260911/CONTRACT_REVIEW.json)通过，明确采用A162精确R2几何与姿态，并逐项替换旧R1分析义务。分析并集932、几何核心708、21对为6面接触/15分离/零体积穿插；这些仍非新图alpha或实际遮挡。九张旧源、两态1124项前缀、同一272×280构件在(184,0)完整追加一次、连接器及默认暗板职责保持。只准另审R2有限配方；旧696账本、A160色纹/预期RGBA和A161绘图授权不延用。没有新PNG、视觉通过、源采用或运行时/Human验收。
````

### fragment-1b4751a8200c53c726c1d597695d26becde31a411791e1c9a5b13f51b6ca7660

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步为已审A163契约另立适用于A162精确R2模型的有限配方规划租约，明确完整42面及隐藏候选的归属、边界、各新增可见石木表面、透明RGBA和未来精确覆盖；逐项独立审查后再决定绘图代码范围。不继承旧696账本、A160调色/纹理标记/预期RGBA或A161绘图授权。默认暗板、九张旧源、旧双态前缀及全部封存保持。 **Following**：有限配方独立通过后，另审受限绘图代码并授权一次诊断，核对实际源图与两态原尺寸的门扇/柱/基座/横梁、真实遮挡、默认暗板和进入态木架风险。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、运行时及Human仍分别验收。
````

### fragment-5b8a3e7dfbeca9a577e256215782561653db723eeb0a1e59f00d302d9a3e19d2

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` added:3；`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A163后置折叶离线构件/状态契约经独立审查通过，A162精确R2几何、姿态和932/708分析义务已同步；九张旧源、双态同源同锚点及连接器职责保持。只准另审有限配方，没有新PNG或视觉通过；默认暗板、进入态木架风险、精细材质、第二用途及官署身份仍待验。
````

### fragment-f197585f99a92c84c08bb4232381c1085525a138fc5464abc02c26e1dc18c051

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` added:7；`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口A163后置折叶离线构件/状态契约已独立通过，A162精确R2几何、姿态及932/708分析义务已与双态合成职责对齐。旧源、旧1124项前缀、同源同锚点完整追加及连接器职责保持。本轮没有新PNG或制作授权；门扇可见面缩减、横梁增重、默认暗板及进入态木架风险仍待实际图像复核，入口、第二用途与整体官署身份继续HOLD。
````

### fragment-136edefe7232489fc50f94dae8932ac84167ed9657447b052ef1dd74056d7db6

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` added:9；`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` removed:9。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A158及A162通过代码按3996×2499原尺寸实看同一县衙官方照片，A162原图及页面分别与A158记录的字节摘要一致，见[A162入口参考复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-integration-20260911/REFERENCE_REVIEW.json)。只借鉴后方低屋门框/退进关系，前景彩绘牌坊及被现代设施遮住的支承不移植；门轴、底座尺度及折回姿态均为原创假设。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-1d17d2c4c5120aa61bb3d79e4c4526407e54990c0dca537b8d80523cda90a99e

来源：`81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` `godot/labs/skeleton_lab/STATUS.md` added:21；`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步为已审A163契约另立适用于A162精确R2模型的有限配方规划租约，明确完整42面及隐藏候选的归属、边界、各新增可见石木表面、透明RGBA和未来精确覆盖；逐项独立审查后再决定绘图代码范围。不继承旧696账本、A160调色/纹理标记/预期RGBA或A161绘图授权。默认暗板、九张旧源、旧双态前缀及全部封存保持。 有限配方独立通过后，另审受限绘图代码并授权一次诊断，核对实际源图与两态原尺寸的门扇/柱/基座/横梁、真实遮挡、默认暗板和进入态木架风险。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、运行时及Human仍分别验收。 root负责文档/Git与下一有限配方范围；契约作者和独立REFUTE完成本轮契约交接，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-5219d255bb894b823e4638d1e642121d595ec9dc2fb1dbd773f0c91917812075

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/BACKLOG.md` added:3；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/BACKLOG.md` removed:3。

````text
## Current A164 — Rear-fold material recipe (2026-09-11)
````

### fragment-7eb286b0cdd7afee94c95f16e7a563a1eb56d91a2e2ad9e12efb45dd43364e4d

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/BACKLOG.md` added:6。

````text
- [x] A113-T: PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158、A162及A164用同一路径实看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。禁止连带提升源采用或成品验收。
````

### fragment-3187da51358f5f0e4ca55518c72855dae89d4c202e4891e3393b655fdf2cbe38

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/BACKLOG.md` added:8；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/BACKLOG.md` removed:8。

````text
- [x] A164-P: A164的[后置折叶有限配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-20260911/PLAN.md)经[独立配方审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-refute-20260911/RECIPE_REVIEW.json)通过，保留已审A163契约的7实体/42面、全部932采样位置及近远隐藏归属。6种新选石木色与11条标记覆盖30个样本，75228个其余位置含640个连接器位置要求零RGBA；预期字节流仍非实际图像或保存像素。原PLAN的“30-mark”仅按11条标记/30样本解释，须连同独立审查限定阅读。九张旧源、两态完整1124项前缀及同源同锚点完整追加职责保持；旧A160配方与A161绘图授权不延用。只准另审绘图代码，没有新PNG、源采用或运行时/Human验收。
- [ ] A113-I: root下一步按精确A164封存配方另立受限绘图代码审查租约，固定6种颜色、11条标记/30样本、完整932位置与透明RGBA；逐项核对原1124项合成前缀和同源同锚点完整追加。独立代码审查通过后，另授一次源图/默认/进入态三PNG诊断；不继承旧A161绘图授权，不在制作中调色、改纹或变更几何。九张旧源、默认暗板、连接器及全部封存保持。
````

### fragment-43114d7e9d8ffadd7c8fddbeec945ee15d92fa3420f70e787f6453d85ee784d7

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/EXEC_PLAN.md` added:5；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口A164后置折叶有限配方已独立通过：6种新选石木色、11条标记/30样本与932位置完整归属已核对，已审A163契约和旧双态合成职责保持。本轮只有符号字节流核验，没有新PNG或绘图授权；门扇可读性、石基落地、横梁重量、默认暗板和进入态木架风险仍待原尺寸图像复核，入口、第二用途与整体官署身份继续HOLD。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A164输入为 `81bd63ef1a3f3f7dadc9c470d52b46e966a80f47` / tree `7280b751b21df748388648135a5ecc81ce707a64`，继续复用现有隔离分支与Draft PR #87。
- A164入口有限配方: A164的[后置折叶有限配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-20260911/PLAN.md)经[独立配方审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-refute-20260911/RECIPE_REVIEW.json)通过，保留已审A163契约的7实体/42面、全部932采样位置及近远隐藏归属。6种新选石木色与11条标记覆盖30个样本，75228个其余位置含640个连接器位置要求零RGBA；预期字节流仍非实际图像或保存像素。原PLAN的“30-mark”仅按11条标记/30样本解释，须连同独立审查限定阅读。九张旧源、两态完整1124项前缀及同源同锚点完整追加职责保持；旧A160配方与A161绘图授权不延用。只准另审绘图代码，没有新PNG、源采用或运行时/Human验收。
````

### fragment-5670217286101c16a7dda7f2450ff21a366c2746376c6f14fa088cbc9931f09b

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/EXEC_PLAN.md` added:9；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步按精确A164封存配方另立受限绘图代码审查租约，固定6种颜色、11条标记/30样本、完整932位置与透明RGBA；逐项核对原1124项合成前缀和同源同锚点完整追加。独立代码审查通过后，另授一次源图/默认/进入态三PNG诊断；不继承旧A161绘图授权，不在制作中调色、改纹或变更几何。九张旧源、默认暗板、连接器及全部封存保持。
- Following: 一次合法诊断后，独立核对实际源图及两态原尺寸的门扇/柱/石基/横梁、保存alpha与透明RGBA、真实旧层遮挡、默认暗板和进入态木架风险。任何颜色、标记、几何或图层职责修订须另审范围；历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、运行时及Human仍分别验收。
````

### fragment-6e297a753b32dae85700da70b0e61920ede5a2b1b4ab157e097f5b36d4279db6

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/EXEC_PLAN.md` added:12；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A164将五份既有当前入口同步为已审有限配方与待审绘图代码，修复当前配方/审查链接并更新本轮参考复核入口；明确11条标记/30样本，旧契约、旧配方、实际诊断和全部封存保持，未知WIP保留；公共遮挡不放宽，设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。本轮范围见[有限配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-20260911/PLAN.md)及[独立配方复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-refute-20260911/RECIPE_REVIEW.json)；A161对照见[实际诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)及[独立图像复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。
````

### fragment-47d0fb668dbd52b045451f44a94cefa4aec05e1ddfb914f9234d7167988d743f

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:5。

````text
PEM、Met 29.80.2、故宫衣架及现代县衙照片已实看；故宫画卷与Met南巡图仍未见图。A157代码内存取图验证PEM与附件字节一致，A158、A162及A164用同一路径实看县衙入口参考；浏览器接口未确认恢复。照片的支承细节、年代与本地适用性仍须分别核对。A111封存包仍保留无瓦纹形体配方；A133已执行其基础操作并叠加局部瓦纹。A134成品视觉拒绝保留。A143已核对北侧真实支路，并完成640×448原尺寸静态总览；道路接近更清楚，门与黄铜条/屋檐衔接仍使入口读法HOLD。A141形体改善保持；A164后置折叶有限配方经独立审查通过，6种石木色、11条标记/30样本及932位置完整归属已核对；A163契约、九张旧源、双态完整前缀和连接器职责保持。只准另审绘图代码，没有新PNG或视觉通过；默认暗板、进入态木架风险、精细材质、第二用途及官署身份仍待验。参考检视与规划可带年代/地域标签先行，制作仍须历史适用性与独立范围复核；照片可见、技术PASS不构成源采用、运行时或Human Acceptance。
````

### fragment-7042733c21bd0986aa088c4fe1f61e9c214e519cc4a8031012265a16fefb3f5b

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:39。

````text
- [ ] 另审R2有限配方，逐面明确石木表面、隐藏候选、边界、透明RGBA与未来覆盖；不继承旧696账本或旧制作授权。入口、第二用途及整体官署身份仍HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-0287dc46f18c35f77d3af6ec1d5251648ca82df535059a521b442aefbfb690cb

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:39。

````text
- [x] A164后置折叶有限配方独立通过；7实体/42面与932位置完整归属、6种石木色、11条标记/30样本及全部透明RGBA已明确。完整A163契约和旧双态前缀保持，没有新PNG；PLAN数量简写须连同独立审查限定阅读。
- [ ] 另审精确A164配方的受限绘图代码，再授权一次三PNG诊断；不继承旧绘图授权。入口、第二用途及整体官署身份仍HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-663c1f1ede09b7c27668c2c35170c718824903b8fc2807543e308f1b8800e76c

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:5。

````text
**Current · 后置折叶有限配方已审，待绘图代码（A164）**：六扇门入口A164后置折叶有限配方已独立通过：6种新选石木色、11条标记/30样本与932位置完整归属已核对，已审A163契约和旧双态合成职责保持。本轮只有符号字节流核验，没有新PNG或绘图授权；门扇可读性、石基落地、横梁重量、默认暗板和进入态木架风险仍待原尺寸图像复核，入口、第二用途与整体官署身份继续HOLD。
````

### fragment-fe4695bf430cf41540412075a28348c99a0492849cfb2b4a9695646a13bcf9f4

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:7。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第7行；UTF-8 SHA256 `fe4695bf430cf41540412075a28348c99a0492849cfb2b4a9695646a13bcf9f4`。

### fragment-6aea7804494f7bbae21bda42d9f21986751481e4e7468daf69795a4958eb5d7b

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` added:17；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:15；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
A164的[后置折叶有限配方](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-20260911/PLAN.md)经[独立配方审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-entrance-recipe-refute-20260911/RECIPE_REVIEW.json)通过，保留已审A163契约的7实体/42面、全部932采样位置及近远隐藏归属。6种新选石木色与11条标记覆盖30个样本，75228个其余位置含640个连接器位置要求零RGBA；预期字节流仍非实际图像或保存像素。原PLAN的“30-mark”仅按11条标记/30样本解释，须连同独立审查限定阅读。九张旧源、两态完整1124项前缀及同源同锚点完整追加职责保持；旧A160配方与A161绘图授权不延用。只准另审绘图代码，没有新PNG、源采用或运行时/Human验收。
````

### fragment-adc94dc1f47993586c251ea661c5a7e2630cb13b4461a1f7a887ccc366378435

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步按精确A164封存配方另立受限绘图代码审查租约，固定6种颜色、11条标记/30样本、完整932位置与透明RGBA；逐项核对原1124项合成前缀和同源同锚点完整追加。独立代码审查通过后，另授一次源图/默认/进入态三PNG诊断；不继承旧A161绘图授权，不在制作中调色、改纹或变更几何。九张旧源、默认暗板、连接器及全部封存保持。 **Following**：一次合法诊断后，独立核对实际源图及两态原尺寸的门扇/柱/石基/横梁、保存alpha与透明RGBA、真实旧层遮挡、默认暗板和进入态木架风险。任何颜色、标记、几何或图层职责修订须另审范围；历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、运行时及Human仍分别验收。
````

### fragment-c6c8eef4837a56692226fb74e99e609bf8550fa8646e89055b1135c05fa47509

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` added:3；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A164后置折叶有限配方经独立审查通过，6种石木色、11条标记/30样本及932位置完整归属已核对；A163契约、九张旧源、双态完整前缀和连接器职责保持。只准另审绘图代码，没有新PNG或视觉通过；默认暗板、进入态木架风险、精细材质、第二用途及官署身份仍待验。
````

### fragment-40dfa2a3703748852bfcbddab8e7d98b9f0f250fbb2ea80b0e1241004b5079ac

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` added:7；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
六扇门入口A164后置折叶有限配方已独立通过：6种新选石木色、11条标记/30样本与932位置完整归属已核对，已审A163契约和旧双态合成职责保持。本轮只有符号字节流核验，没有新PNG或绘图授权；门扇可读性、石基落地、横梁重量、默认暗板和进入态木架风险仍待原尺寸图像复核，入口、第二用途与整体官署身份继续HOLD。
````

### fragment-db681228e5780eb8aa7933a75973a2a8c1babeba8264855b6c28d51893938576

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` added:9。

````text
已实际查看PEM屋瓦、Met 29.80.2单图、故宫新00153218衣架及内乡县衙现状照片；故宫画卷与Met南巡图仍未见图。A157代码内存读取并显示PEM原图成功，与附件逐字节一致，见[复测记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a157-integration-20260910/PEM_HTTP_RETEST.json)。A164通过代码再次按3996×2499原尺寸实看同一县衙官方照片，原图字节摘要与A162一致，见[A164配方参考复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a164-integration-20260911/REFERENCE_REVIEW.json)；页面年代、地域及来源限制沿用[A162来源记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a162-integration-20260911/REFERENCE_REVIEW.json)。只借鉴后方低屋门框/退进关系，前景彩绘牌坊及被现代设施遮住的支承不移植；门轴、底座尺度及折回姿态均为原创假设。公开图片已有可用读取替代通道；浏览器接口仍未确认恢复。各参考的年代、用途与不可借用项保留在艺术参考标准及封存记录中，不连带提升历史适用性、材质或源采用。来源与不可借用项见[美术参考标准](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md#艺术参考时代一致性与精细材质用户要求2026-09-09)。
````

### fragment-814c438335c96bb190b3db269c047723a4a47006fca0c4007b9ca82814f61158

来源：`0ff965cbb0b5fd729001235c637ce2353e34067b` `godot/labs/skeleton_lab/STATUS.md` added:21；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步按精确A164封存配方另立受限绘图代码审查租约，固定6种颜色、11条标记/30样本、完整932位置与透明RGBA；逐项核对原1124项合成前缀和同源同锚点完整追加。独立代码审查通过后，另授一次源图/默认/进入态三PNG诊断；不继承旧A161绘图授权，不在制作中调色、改纹或变更几何。九张旧源、默认暗板、连接器及全部封存保持。 一次合法诊断后，独立核对实际源图及两态原尺寸的门扇/柱/石基/横梁、保存alpha与透明RGBA、真实旧层遮挡、默认暗板和进入态木架风险。任何颜色、标记、几何或图层职责修订须另审范围；历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、运行时及Human仍分别验收。 root负责文档/Git与下一受限绘图代码范围；美术作者和独立REFUTE完成本轮配方交接，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-0e2e4d9936996d2a347918a62f5756457c729913485d33bceaab3141bacfaa40

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/BACKLOG.md` added:3；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/BACKLOG.md` removed:3。

````text
## Current A165 — Rear-fold native diagnostic (2026-09-11)
````

### fragment-a3bc0d4d2a2ddc6184bb686b3422decdd3b76d44dd78bec0746b0adc09335c90

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/BACKLOG.md` added:8。

````text
- [x] A165-D: A165完成精确A164配方的受限代码独立审查、只读预检及另授一次[三PNG诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-diagnostic-study-20260911/METADATA.json)，经[实际像素与原尺寸独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。272×280同源层有932个不透明位置、75228个零RGBA位置；7实体/42面、1288命中/356隐藏及6色、11条标记/30样本保持。两态实际执行完整1124项旧前缀并匹配A157旧图，再各追加同一完整源于(184,0)，共1125项，各改变932位置。九旧源、640位置连接器、默认384暗板及共同256门槛保持；几何核心708与实际家具覆盖0分列。原尺寸石基现在可见，但窄叶/柱仍难分、横梁偏重、默认暗板仍像关闭，进入态仍有独立木架读法。仅局部支承改善；入口、精细材质、第二用途与官署身份继续HOLD，源采用false，运行时/Human NOT_RUN。原PLAN数量简写始终按11条标记覆盖30样本解释；封存不改写、不重跑或调色。 METADATA.limits保留A164配方阶段状态快照；实际已制作结果以本轮FACTS、保存三图及独立审查为准，嵌套旧字段不代表本轮未出图。
- [ ] A113-I: root下一步另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。
````

### fragment-c12f8bdd5ed767253d3a302ed6e6a0a038c8eecf454ec3cfbac599fc6056abe2

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/EXEC_PLAN.md` added:5。

````text
- Current: 六扇门入口A165后置折叶完成单次三PNG离线诊断及独立实际复核：932不透明位置、6色和11条标记/30样本保持，双态各完整1125项/932位置改变，九旧源、默认暗板与连接器职责未变。灰色石基可见，窄叶与柱仍难分、横梁偏重，默认态仍显关闭、进入态仍似独立木架。入口、第二用途与整体身份继续HOLD；源采用false，运行时/Human NOT_RUN。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。
- A165入口实际诊断: A165完成精确A164配方的受限代码独立审查、只读预检及另授一次[三PNG诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-diagnostic-study-20260911/METADATA.json)，经[实际像素与原尺寸独立复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。272×280同源层有932个不透明位置、75228个零RGBA位置；7实体/42面、1288命中/356隐藏及6色、11条标记/30样本保持。两态实际执行完整1124项旧前缀并匹配A157旧图，再各追加同一完整源于(184,0)，共1125项，各改变932位置。九旧源、640位置连接器、默认384暗板及共同256门槛保持；几何核心708与实际家具覆盖0分列。原尺寸石基现在可见，但窄叶/柱仍难分、横梁偏重、默认暗板仍像关闭，进入态仍有独立木架读法。仅局部支承改善；入口、精细材质、第二用途与官署身份继续HOLD，源采用false，运行时/Human NOT_RUN。原PLAN数量简写始终按11条标记覆盖30样本解释；封存不改写、不重跑或调色。 METADATA.limits保留A164配方阶段状态快照；实际已制作结果以本轮FACTS、保存三图及独立审查为准，嵌套旧字段不代表本轮未出图。
````

### fragment-3ca1ae8fb9b27afe843c4641d9bd6c931fc4ea3a7ff89761e854fcd516e355c6

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/EXEC_PLAN.md` added:9；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一步另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。
- Following: 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。
````

### fragment-b78944329f12b424d22c724238e66c38e9eae2456a0458d595fb32e8351af8aa

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/EXEC_PLAN.md` added:12；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A165将五份既有当前入口同步为实际诊断与视觉HOLD，更新代码/图像复核链接并明确下一状态职责问题；旧契约/旧图/全部封存与未知WIP保持。[方法索引](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)增量沉淀M07阶段状态、M08对象保留与M09写前绑定，未新建重复调度或清理引用证据；公共遮挡不放宽，设计正文、CONTRACT及旧封存证据保持。协调者负责文档/Git，美术与独立REFUTE/Git QA职责分开；角色最终状态见自动化进度记录。本轮范围见[受限代码审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-code-refute-20260911/CODE_REVIEW.json)、[实际三图](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-diagnostic-study-20260911/METADATA.json)及[独立图像复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a165-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)；A161对照见[实际诊断](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-study-20260911/OUTPUT_MANIFEST.json)及[独立图像复核](D:/Documents/Dev/Jianghu-outputs/qinghe-a161-entrance-diagnostic-refute-20260911/RENDER_REVIEW.json)。
````

### fragment-735cb8f730e780be2a4e11296d8e80435ad19cb0351bf0ee7837dca614176ce6

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:5。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第5行；UTF-8 SHA256 `735cb8f730e780be2a4e11296d8e80435ad19cb0351bf0ee7837dca614176ce6`。

### fragment-005832c082096e398ddac8de2d9b5e6e7777dfb5434c6e28ce1a598631902d2d

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:40。

````text
- [ ] 另审精确A164配方的受限绘图代码，再授权一次三PNG诊断；不继承旧绘图授权。入口、第二用途及整体官署身份仍HOLD；历史/精细材质、源准入与运行时/Human继续待验。
````

### fragment-c2d34acec849680164ef21034246e9a1c52bd635d48deb359ef29d00a4042242

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:40。

````text
- [x] A165受限代码独立审查、只读预检及另授一次三PNG诊断完成；实际932不透明/75228零RGBA，双态完整旧前缀后各追加同源，共1125项/932位置改变，九旧源和连接器保持。独立原尺寸实看仅确认灰石基可见；入口、材质和整体身份仍HOLD。
- [ ] 另审默认暗门板、固定开放折叶与真实门路之间的状态/消费者职责，先明确进入态保留构件的目的；不得重跑、改色或回写本轮封存。第二用途、历史/精细材质、源准入与运行时/Human仍分别待验。
````

### fragment-000c2576327d5f1fc1f15cf0069f79e2e14fbf6c9b17dea67240e974f3541bce

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:5。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第5行；UTF-8 SHA256 `000c2576327d5f1fc1f15cf0069f79e2e14fbf6c9b17dea67240e974f3541bce`。

### fragment-c4ebabb04c2b4ba5c6e40ad0e7efb7a1b59a59c99a5718602c41c035af5b6923

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:15；`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` added:17。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第15行；UTF-8 SHA256 `c4ebabb04c2b4ba5c6e40ad0e7efb7a1b59a59c99a5718602c41c035af5b6923`。

### fragment-b48501b0adbdedb38268cc6008ba70ae68fbdbfa1697e515cb361ec93ee5648b

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:17。

````text
**Ready · owner root**：root下一步另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 **Following**：在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。
````

### fragment-455036ee76c72c2cba5fcfe382d07f0acee8aa85b8d5b228a9f439dddd7c690e

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` added:3；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-ed2283d683b21b80c2692914837ec60f9f03274b594fdd47f856fde4b47a9649

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` added:7。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第5行；UTF-8 SHA256 `ed2283d683b21b80c2692914837ec60f9f03274b594fdd47f856fde4b47a9649`。

### fragment-aae5d7f79093505626d9278bd04a5099b9876195b924822f965fca0b76fdb8af

来源：`daf2eaf9d1f82dbee31333370cebb9585f721dd2` `godot/labs/skeleton_lab/STATUS.md` added:21；`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `godot/labs/skeleton_lab/STATUS.md` removed:21。

````text
root下一步另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和下一入口状态范围；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-41c6bb244c863d5505fab90ff8d9662f41626cb8a25323938f6940887df94394

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/BACKLOG.md` added:3；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/BACKLOG.md` removed:3。

````text
## Current A166 — PR清理与后继范围 (2026-09-11)
````

### fragment-5163c2e18afdd707dd5dfc0b6995d34b1f2b81e68fab6b92ed41d07140adb0e2

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/BACKLOG.md` removed:9。

````text
- [ ] A113-I: root下一步另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。
````

### fragment-55254186e52a9b0836b5aeffdf3b9107c9d35878f71ebcdf9debefce0e41e7a0

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/BACKLOG.md` added:9。

````text
- [x] A166-P17: A166已修复并合并原[PR #17](https://github.com/ForTe13X/Jianghu/pull/17)，真实main为 `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b` / tree `05009e883334513da79db78f9876f4631639dbbf`，与已审且通过全量测试、提交后严格STATUS检查的候选内容一致；开放PR从60降为59，新增0、关闭0。PR #16保留为capacity-v2兼容性修订Ready，详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr-cleanup-20260911/PR17_DELIVERED.json)和[独立兼容性审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr16-refute-20260911/REVIEW.json)。
- [ ] A166-P16 · Ready · owner root: root优先修订PR #16的world审计与测试，使其适配当前capacity v2，限定旧证据并同步World/Loot STATUS；在真实目标main上完成候选测试和独立复验，再决定合并。loot仍有独有价值，PR保留，当前为兼容性HOLD。
- [ ] A113-I · Following，尚未派发: 后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。
````

### fragment-3ae26172da14587a82bd9373be7782a3b0aab299217fa2a05506f48c3cfe54bc

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/BACKLOG.md` added:15；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/BACKLOG.md` removed:15。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #16兼容性修订，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-a96575c9c5e212202429262d5ee86c212f69ca89f3f5a0b8dab7f04dd423f904

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` added:3；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A166 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-d25d35360855f6d82565448cb321224cc275a98f0c45c3668077f39404faa55b

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: 六扇门入口A165后置折叶完成单次三PNG离线诊断及独立实际复核：932不透明位置、6色和11条标记/30样本保持，双态各完整1125项/932位置改变，九旧源、默认暗板与连接器职责未变。灰色石基可见，窄叶与柱仍难分、横梁偏重，默认态仍显关闭、进入态仍似独立木架。入口、第二用途与整体身份继续HOLD；源采用false，运行时/Human NOT_RUN。 详见[美术当前入口](design/FOUR_GAME_ART_SYNTHESIS.md)。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。
````

### fragment-06a93c5d9bfb5fd9d9f706f690c1fac437119a2dc0c5b80fd44545d987fbcb14

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` added:5；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A166已修复并合并原[PR #17](https://github.com/ForTe13X/Jianghu/pull/17)，真实main为 `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b` / tree `05009e883334513da79db78f9876f4631639dbbf`，与已审且通过全量测试、提交后严格STATUS检查的候选内容一致；开放PR从60降为59，新增0、关闭0。PR #16保留为capacity-v2兼容性修订Ready，详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr-cleanup-20260911/PR17_DELIVERED.json)和[独立兼容性审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr16-refute-20260911/REVIEW.json)。 A165美术结果保持，见下方入口实际诊断。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A166文档输入为 `daf2eaf9d1f82dbee31333370cebb9585f721dd2` / tree `64604c26e0a071d2f43e0976e515e5a911c00207`；这是文档分支输入，与上列真实main分别记录，不表示PR #87已进入main。
````

### fragment-bfa9bc4834d06756d3590c9644dd0073ffabd8ba3a312e7fa8eb75f420a35d6e

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` added:9。

````text
- Ready · owner root: root优先修订PR #16的world审计与测试，使其适配当前capacity v2，限定旧证据并同步World/Loot STATUS；在真实目标main上完成候选测试和独立复验，再决定合并。loot仍有独有价值，PR保留，当前为兼容性HOLD。
- Following: 后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。
````

### fragment-213ea5a8fc06c5403eeaddf3e98f17377fddc4a6afcf69b99e323e7aef06cda5

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/EXEC_PLAN.md` added:12；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A166优先完成原PR #17的修复、正常推送、Ready与合并，未创建PR或删除分支/工作树；原95项WIP保持，仅归档并清理本轮隔离导入产生的3个无引用UID。PR #16正文已写明实际兼容性HOLD及root下一范围。五份既有入口同步调度，复用Draft PR #87，发布状态以最终交接为准。旧契约、图像、封存与公共遮挡规则保持；协调者独占文档/Git，作者、独立REFUTE和Git QA分开复核。[方法索引](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)记录可复用经验，原始失败和后续恢复回执分别保留。
````

### fragment-bb3cbaf5af197f49c5a84a1dd1cc3b34a3e21f8dc4cdee80cdc7d60a04f57491

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A166调度先清理既有PR：#17已合并，root下一批优先修复#16；美术入口提案列Following、尚未派发。具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-0f540863c286f57384e9dcac31121b0c17dc6728eaa2575bc023acd21372cabd

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:41。

````text
- [ ] 另审默认暗门板、固定开放折叶与真实门路之间的状态/消费者职责，先明确进入态保留构件的目的；不得重跑、改色或回写本轮封存。第二用途、历史/精细材质、源准入与运行时/Human仍分别待验。
````

### fragment-b57dd26b2ed99b5c817e5cb79040c2e99fa19e3932237b5c19afbddf678f7809

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:41。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第41行；UTF-8 SHA256 `b57dd26b2ed99b5c817e5cb79040c2e99fa19e3932237b5c19afbddf678f7809`。

### fragment-5b2a4ad9b6772d33f92509bd34cb7dd9a53f8975fdcae23c14d7b88158c39ea0

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A166调度先清理既有PR：#17已合并，root下一批优先修复#16；美术入口提案列Following、尚未派发。具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-78369ed9c71f0ab1b87ae558e7e7f0c4213c8ce5b2c3b7486ab1d3919310fc7b

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:17。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第17行；UTF-8 SHA256 `78369ed9c71f0ab1b87ae558e7e7f0c4213c8ce5b2c3b7486ab1d3919310fc7b`。

### fragment-80e908787ffefec2b389b4ab0c13ce1f7632fd50c52f896713dfa33eba362cfe

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `godot/labs/skeleton_lab/STATUS.md` added:6。

````text

A166已修复并合并原[PR #17](https://github.com/ForTe13X/Jianghu/pull/17)，真实main为 `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b` / tree `05009e883334513da79db78f9876f4631639dbbf`，与已审且通过全量测试、提交后严格STATUS检查的候选内容一致；开放PR从60降为59，新增0、关闭0。PR #16保留为capacity-v2兼容性修订Ready，详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr-cleanup-20260911/PR17_DELIVERED.json)和[独立兼容性审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr16-refute-20260911/REVIEW.json)。 此处的审计测试不代表游戏视觉、运行时或Human Acceptance；A165美术结果保持如下。
````

### fragment-2d11cbd579a7865eb5961397c1217ec91cbda8709568a5fa40d6165d4a5ace65

来源：`c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` `godot/labs/skeleton_lab/STATUS.md` added:23；`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root优先修订PR #16的world审计与测试，使其适配当前capacity v2，限定旧证据并同步World/Loot STATUS；在真实目标main上完成候选测试和独立复验，再决定合并。loot仍有独有价值，PR保留，当前为兼容性HOLD。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-a2e84d066a5e8bf3e1cba40d09b1b3a691a0d80364da6e6455c2cfd88dc97662

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/BACKLOG.md` added:3；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/BACKLOG.md` removed:3。

````text
## Current A167 — PR清理与后继范围 (2026-09-11)
````

### fragment-f1697d6a9c76bcd08c93daa7a9138db30722fd0b5fe42fa763ad663842044328

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/BACKLOG.md` removed:9。

````text
- [x] A166-P17: A166已修复并合并原[PR #17](https://github.com/ForTe13X/Jianghu/pull/17)，真实main为 `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b` / tree `05009e883334513da79db78f9876f4631639dbbf`，与已审且通过全量测试、提交后严格STATUS检查的候选内容一致；开放PR从60降为59，新增0、关闭0。PR #16保留为capacity-v2兼容性修订Ready，详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr-cleanup-20260911/PR17_DELIVERED.json)和[独立兼容性审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr16-refute-20260911/REVIEW.json)。
- [ ] A166-P16 · Ready · owner root: root优先修订PR #16的world审计与测试，使其适配当前capacity v2，限定旧证据并同步World/Loot STATUS；在真实目标main上完成候选测试和独立复验，再决定合并。loot仍有独有价值，PR保留，当前为兼容性HOLD。
````

### fragment-d914785299efed92a919e7a9c5c679ba33f2f11d3bfc45550f617cfd2037c148

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/BACKLOG.md` added:9。

````text
- [x] A167-P16: A167已修复并合并原[PR #16](https://github.com/ForTe13X/Jianghu/pull/16)，真实main为 `a56c2507b645a77d49daa4a4324df123b0adec02` / tree `2aebb179abb4cae6860a3523db258098a2fd6861`；容量v2与整数边界修复通过全量测试、独立复核和提交后严格STATUS检查。开放PR从59降为58，新增0、关闭0；#17在A166已合并。详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-cleanup-20260911/PR16_DELIVERED.json)与[候选独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-refute-20260911/REVIEW.json)。
- [ ] A167-P30 · Ready · owner root: root下一批核对底层PR #30在真实main上的完整diff、后继依赖及自身范围验收，补齐可自动复验项，满足条件即处理原PR并重新核对下游；不沿用旧画面或旧测试作为当前合并证据，不关闭仍有独有内容的分支。历史PR #6继续保留。
````

### fragment-80f7d3d654ae1a2d1092294b7abeee641c198185094c03855bacc06d0b152187

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` added:3；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A167 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-237862b9d4b2a5f9765fd4719530b9a260c11ba4ef2afe5e2a27ab3f54daa071

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` added:5；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A167已修复并合并原[PR #16](https://github.com/ForTe13X/Jianghu/pull/16)，真实main为 `a56c2507b645a77d49daa4a4324df123b0adec02` / tree `2aebb179abb4cae6860a3523db258098a2fd6861`；容量v2与整数边界修复通过全量测试、独立复核和提交后严格STATUS检查。开放PR从59降为58，新增0、关闭0；#17在A166已合并。详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-cleanup-20260911/PR16_DELIVERED.json)与[候选独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-refute-20260911/REVIEW.json)。 A165美术结果保持，见下方入口实际诊断。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A167文档输入为 `c21e90ff60fb706c4c45bf9cca64f2292fd2fe2a` / tree `cdc6b13a683fb53b9a52ab97731d220b7bbfbb2a`；这是文档分支输入，与上列真实main分别记录，不表示PR #87已进入main。
````

### fragment-c06591a3be42ce0f7e5de304c3ea406f292fb67769c8c262f680f600660ab011

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root优先修订PR #16的world审计与测试，使其适配当前capacity v2，限定旧证据并同步World/Loot STATUS；在真实目标main上完成候选测试和独立复验，再决定合并。loot仍有独有价值，PR保留，当前为兼容性HOLD。
````

### fragment-5f609d0cc27e78c01548223be4ba99fef16ae53671b7452f63d010efd59c48c6

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` added:9；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一批核对底层PR #30在真实main上的完整diff、后继依赖及自身范围验收，补齐可自动复验项，满足条件即处理原PR并重新核对下游；不沿用旧画面或旧测试作为当前合并证据，不关闭仍有独有内容的分支。历史PR #6继续保留。
````

### fragment-7e2481c6d4438ca3135293efacd085ee745225dce2bb5af9429afdca4e5c6fef

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/EXEC_PLAN.md` added:12；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A167完成原PR #16修复、正常推送、Ready与实际合并；原95项WIP保持，仅归档清理本轮隔离导入生成的3个无引用UID。复用五份入口与Draft PR #87，文档分支尚未进入main，发布状态以最终交接为准。美术封存、公共遮挡及A165 HOLD保持。协调者独占文档/Git，独立REFUTE和Git QA分开复核；[方法索引M13](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)补充数字文本、派生计数与整批预检经验。
````

### fragment-c2cd463d72cca4792bfa17a945197f94c7d039f507f3750f70c0214d961509d5

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A167继续优先清理既有PR：#16本轮已合并，#17上轮已合并；root下一批核对底层#30及后继依赖。美术入口提案列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-7442ef4dfd8f1fd842279fdf5816f1967be7f7d15aff85aadd82b73bcfdc44e0

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A167继续优先清理既有PR：#16本轮已合并，#17上轮已合并；root下一批核对底层#30及后继依赖。美术入口提案列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-ba013f1242aa333943ca3c712d2af072a177771fe0dc151d92aacc5961374dcd

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A166已修复并合并原[PR #17](https://github.com/ForTe13X/Jianghu/pull/17)，真实main为 `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b` / tree `05009e883334513da79db78f9876f4631639dbbf`，与已审且通过全量测试、提交后严格STATUS检查的候选内容一致；开放PR从60降为59，新增0、关闭0。PR #16保留为capacity-v2兼容性修订Ready，详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr-cleanup-20260911/PR17_DELIVERED.json)和[独立兼容性审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a166-pr16-refute-20260911/REVIEW.json)。 此处的审计测试不代表游戏视觉、运行时或Human Acceptance；A165美术结果保持如下。
````

### fragment-d940715fc0e0fb97404d539ea7515494624aa282b0c8aae52cc51eac35cdd89b

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `godot/labs/skeleton_lab/STATUS.md` added:7；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A167已修复并合并原[PR #16](https://github.com/ForTe13X/Jianghu/pull/16)，真实main为 `a56c2507b645a77d49daa4a4324df123b0adec02` / tree `2aebb179abb4cae6860a3523db258098a2fd6861`；容量v2与整数边界修复通过全量测试、独立复核和提交后严格STATUS检查。开放PR从59降为58，新增0、关闭0；#17在A166已合并。详见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-cleanup-20260911/PR16_DELIVERED.json)与[候选独立审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-refute-20260911/REVIEW.json)。 此处的审计测试不代表游戏视觉、运行时或Human Acceptance；A165美术结果保持如下。
````

### fragment-42d74b53759684a17651d999f2415c6cf4d7d23b84f28c78c81b859b8abf4b7b

来源：`a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` `godot/labs/skeleton_lab/STATUS.md` added:23；`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root下一批核对底层PR #30在真实main上的完整diff、后继依赖及自身范围验收，补齐可自动复验项，满足条件即处理原PR并重新核对下游；不沿用旧画面或旧测试作为当前合并证据，不关闭仍有独有内容的分支。历史PR #6继续保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-208584ea5090a1e43f4c6e8fe02a9dfac03581e2d585716e19d229c3318f1920

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/BACKLOG.md` added:3；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/BACKLOG.md` removed:3。

````text
## Current A168 — PR清理与后继范围 (2026-09-11)
````

### fragment-3a6c89686cae13861528ec7be042499e528a3379883aa025f3cf5729503f3cfa

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/BACKLOG.md` removed:10。

````text
- [ ] A167-P30 · Ready · owner root: root下一批核对底层PR #30在真实main上的完整diff、后继依赖及自身范围验收，补齐可自动复验项，满足条件即处理原PR并重新核对下游；不沿用旧画面或旧测试作为当前合并证据，不关闭仍有独有内容的分支。历史PR #6继续保留。
````

### fragment-c821cce467c819a3a137bf3e827462f674b3d469fb397fe717a07a310a3b515c

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/BACKLOG.md` added:10。

````text
- [x] A168-P30: A168已修复并合并原[PR #30](https://github.com/ForTe13X/Jianghu/pull/30)，真实main为 `e1affbcd75908ea371eb761e2693c593585fb8f2` / tree `bd339784b54e54a96982db62f3a0f365ee089882`。修复小数端点二次舍入漏墙和超大坐标回绕，恢复活动投影拒绝反例；全GUT2735/2735、34783断言，compile170/170，Python382（1 skip）及相关门通过。当前13帧原生窗口验证街道/镜头、墙体阻挡、云裳进出和上下楼，exit0、原生日志无错误；独立代码、来源、原生工程与Git复核通过。开放PR从58降为57，新增0、单独关闭0；#16/#17已在之前合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/PR30_DELIVERED.json)和[最终记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/FINAL.json)。工程范围验收不提升最终美术、素材采用或Human；全测试352瞬态orphan与负例错误另记，不能称全测试无警告；六门/八平面覆盖来自自动测试，原生只覆盖上述路线。
- [ ] A168-P31 · Ready · owner root: root下一批核对直接下游PR #31在更新后#30基线及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base仍为codex/qinghe-town-geometry-1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。
````

### fragment-6e3ea5763f843d9e13653347d9a1687d175c0f2e281bd54568116d60ebf72feb

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/BACKLOG.md` added:16；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/BACKLOG.md` removed:16。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #31更新基线后的兼容性与验收核对，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-8514b5ad875caaa6f3ad8b6fae997235bb1f90a6d199dd46ce93e23e6dce8c46

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` added:3；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A168 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-732f2e21be19df1158fa1cf2a8d4b24bf9fee53973117c5bdc2b9d947dca04ad

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` added:5；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A168已修复并合并原[PR #30](https://github.com/ForTe13X/Jianghu/pull/30)，真实main为 `e1affbcd75908ea371eb761e2693c593585fb8f2` / tree `bd339784b54e54a96982db62f3a0f365ee089882`。修复小数端点二次舍入漏墙和超大坐标回绕，恢复活动投影拒绝反例；全GUT2735/2735、34783断言，compile170/170，Python382（1 skip）及相关门通过。当前13帧原生窗口验证街道/镜头、墙体阻挡、云裳进出和上下楼，exit0、原生日志无错误；独立代码、来源、原生工程与Git复核通过。开放PR从58降为57，新增0、单独关闭0；#16/#17已在之前合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/PR30_DELIVERED.json)和[最终记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/FINAL.json)。工程范围验收不提升最终美术、素材采用或Human；全测试352瞬态orphan与负例错误另记，不能称全测试无警告；六门/八平面覆盖来自自动测试，原生只覆盖上述路线。 A165美术结果保持，见下方入口实际诊断。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A168文档输入为 `a7e9af277db38a0c302c9f56db3f1e3aa4341d7b` / tree `9e073d6cf61b1d8d6d2804098c0d8af209b9cfc4`；这是文档分支输入，与上列真实main分别记录，不表示PR #87已进入main。
````

### fragment-5b3007caadba62f20216391f3d58c9387280f10dce1e87fbf2e66654380f5819

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` added:9；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一批核对直接下游PR #31在更新后#30基线及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base仍为codex/qinghe-town-geometry-1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。
````

### fragment-4c83f35a7e7e1388b619edb314f292ef7175aaf8440dc744f14ad459e08941ba

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/EXEC_PLAN.md` added:12；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A168修复、正常推送并合并原PR #30，原提交历史和原95项WIP保留；仅归档清理本轮新隔离导入的3个无引用UID。同步五份既有入口及Draft PR #87，保留原base，文档分支尚未进入main；修正BACKLOG仍指派#16的过时文字。美术封存、公共遮挡及A165 HOLD保持。协调者独占文档/Git，独立REFUTE与Git QA分开复核；[方法索引M03/M13/M14](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)补充负例隔离、转换前原值检查和端点差精度。
````

### fragment-4384900a03d8b822f479705c3dacfb29652c0228ad5e0130d5a9e1def3e201e0

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A168优先清理既有PR：#30本轮已合并，#16/#17此前已合并；root下一批核对直接下游#31。美术入口提案列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-6c0c921c77bb0f744a4352b9f03f3771c92eca3dc8dbda717184918dea15bdc0

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A168优先清理既有PR：#30本轮已合并，#16/#17此前已合并；root下一批核对直接下游#31。美术入口提案列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-bb52f0fc935e4d0c5d84448a806bbaa0391fc526e3080b4cc354759154a0c20a

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `godot/labs/skeleton_lab/STATUS.md` added:3；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A168已合并PR #30工程范围，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-a4652a8c287847aa21be618d52a811df2bec0ce06f17b63946b7f3717a77e77f

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `godot/labs/skeleton_lab/STATUS.md` added:7；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A168已修复并合并原[PR #30](https://github.com/ForTe13X/Jianghu/pull/30)，真实main为 `e1affbcd75908ea371eb761e2693c593585fb8f2` / tree `bd339784b54e54a96982db62f3a0f365ee089882`。修复小数端点二次舍入漏墙和超大坐标回绕，恢复活动投影拒绝反例；全GUT2735/2735、34783断言，compile170/170，Python382（1 skip）及相关门通过。当前13帧原生窗口验证街道/镜头、墙体阻挡、云裳进出和上下楼，exit0、原生日志无错误；独立代码、来源、原生工程与Git复核通过。开放PR从58降为57，新增0、单独关闭0；#16/#17已在之前合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/PR30_DELIVERED.json)和[最终记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/FINAL.json)。工程范围验收不提升最终美术、素材采用或Human；全测试352瞬态orphan与负例错误另记，不能称全测试无警告；六门/八平面覆盖来自自动测试，原生只覆盖上述路线。 上述包含当前限定路线的原生工程证据，仍不代表最终视觉、完整玩法或Human Acceptance；A165美术结果保持如下。
````

### fragment-289d169406ac7ec9d60c5d07539195baf17a27f023227ca7345e79264ddb8adb

来源：`6ae29ed79a665539a2728b54d0bbf119c60e59fc` `godot/labs/skeleton_lab/STATUS.md` added:23；`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root下一批核对直接下游PR #31在更新后#30基线及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base仍为codex/qinghe-town-geometry-1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-a2de8e37b2a8be208f1589c9c2b69bae6b1609b181cacb4eeb7abdfb432a17e6

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/BACKLOG.md` added:3；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/BACKLOG.md` removed:3。

````text
## Current A170 — PR清理与后继范围 (2026-09-11)
````

### fragment-b581fa456eaba1b2f9a2ee689f5c4d7482a7788362b6e07164f0de6688db5643

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/BACKLOG.md` removed:11。

````text
- [ ] A168-P31 · Ready · owner root: root下一批核对直接下游PR #31在更新后#30基线及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base仍为codex/qinghe-town-geometry-1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。
````

### fragment-62b713e708928a89619020bd49c69cf1b63fa8cca3486dfc1146a00e477f4315

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/BACKLOG.md` added:11。

````text
- [x] A170-P31: A170已修复并合并原[PR #31](https://github.com/ForTe13X/Jianghu/pull/31)，真实main为 `93be8de445375cf330a650d0caf8d05ebb132b28` / tree `065f28f1deea0ab1458e81e0438a6c4c3377badc`；候选 `66226128592a27de54a86db1f482e0d285c9ba7f` 保留原PR提交身份。修复终局/异地饮茶拒绝、NPC规范日期与错误布尔值处理，并在写盘前验证实际JSON往返表示，避免大整数保存成功但冷读失真；公共契约区分写前拒绝与既有晚期轮转恢复边界。全GUT2758/2758、34999断言，compile170/170，Python382（1 skip）及相关门通过。真实普通新游戏、采集与旅行后，在东门茶棚饮茶：粮食2→1、温饱40→60、当日记录−1→3，其余整态不变；同日禁用按钮复点不变，冷启动普通读档及重新保存后整个存档字节一致。共留存158帧，root完整核对哈希与格式，独立审查实际看图25张；冷读UI仅覆盖Town/HUD，未重访茶按钮。首次监督器超时退出1单独保留，同一Godot实际普通退出0，冷启动监督器及游戏均退出0；原生日志无脚本错误。 开放PR从57降为56，新增0、单独关闭0；#30/#16/#17此前已合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-cleanup-20260911/PR31_DELIVERED.json)与[独立技术审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-refute-20260911/REVIEW.json)。全GUT保留353瞬态orphan、一条既有focus warning及预期负例错误；零托管checks不称CI PASS。工程验收不提升最终美术、源采用或Human Acceptance。
- [ ] A170-P32 · Ready · owner root: root下一批核对直接下游PR #32在更新后的PR #31及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base为codex/qinghe-town-living-a1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。
````

### fragment-b1ebf89524ab23c1d4e1f2b3f817dc7b4e8b50c8bbf3596a8df9082b3574ff37

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/BACKLOG.md` added:17；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/BACKLOG.md` removed:17。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #32更新基线后的兼容性与验收核对，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-d4bcecc19806196a1709dc7b471250ce522483246fb97265549bc449d8cd0096

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` added:3；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A170 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-f2d6d5412ba6b95d0ae51794909e0584d7c451b5effa040dcedc9fb59e2c2eea

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` added:5。

````text
- Current: A170已修复并合并原[PR #31](https://github.com/ForTe13X/Jianghu/pull/31)，真实main为 `93be8de445375cf330a650d0caf8d05ebb132b28` / tree `065f28f1deea0ab1458e81e0438a6c4c3377badc`；候选 `66226128592a27de54a86db1f482e0d285c9ba7f` 保留原PR提交身份。修复终局/异地饮茶拒绝、NPC规范日期与错误布尔值处理，并在写盘前验证实际JSON往返表示，避免大整数保存成功但冷读失真；公共契约区分写前拒绝与既有晚期轮转恢复边界。全GUT2758/2758、34999断言，compile170/170，Python382（1 skip）及相关门通过。真实普通新游戏、采集与旅行后，在东门茶棚饮茶：粮食2→1、温饱40→60、当日记录−1→3，其余整态不变；同日禁用按钮复点不变，冷启动普通读档及重新保存后整个存档字节一致。共留存158帧，root完整核对哈希与格式，独立审查实际看图25张；冷读UI仅覆盖Town/HUD，未重访茶按钮。首次监督器超时退出1单独保留，同一Godot实际普通退出0，冷启动监督器及游戏均退出0；原生日志无脚本错误。 开放PR从57降为56，新增0、单独关闭0；#30/#16/#17此前已合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-cleanup-20260911/PR31_DELIVERED.json)与[独立技术审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-refute-20260911/REVIEW.json)。全GUT保留353瞬态orphan、一条既有focus warning及预期负例错误；零托管checks不称CI PASS。工程验收不提升最终美术、源采用或Human Acceptance。 A165美术结果保持，见下方入口实际诊断。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A170文档输入为 `6ae29ed79a665539a2728b54d0bbf119c60e59fc` / tree `944f7606227f2dfce04df415e497688f6f9a2870`；这是文档分支输入，与上列真实main分别记录，不表示PR #87已进入main。
````

### fragment-40ebef10c71680519720a73064c70dbc7f770a2ce7d4bc5ebf6ece0c12c010f1

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` added:9；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一批核对直接下游PR #32在更新后的PR #31及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base为codex/qinghe-town-living-a1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。
````

### fragment-d60169a609cbcf3b7ef3373021c77ad2a125956222cf4efd6409269e16c8c07f

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/EXEC_PLAN.md` added:12；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A170修复、正常推送并合并原PR #31，原提交历史和原95项WIP保留；本轮仅归档清理新隔离工作树中3个已核对的无引用UID。同步五份既有入口及Draft PR #87，保留原base，文档分支尚未进入main。美术封存、公共遮挡及A165 HOLD保持。协调者独占文档/Git，独立REFUTE与Git QA分开复核；[方法索引M13](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)补充JSON表示保真、真实tmp哨兵及轮转恢复边界。
````

### fragment-b16ebe29d27bc0769c57622b019b72152cc2eeb34a2ce065c2a396de7b9336a4

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A170优先清理既有PR：#31本轮已合并，#30/#16/#17此前已合并；root下一批核对直接下游#32。美术入口提案列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-49db7b461089f49ab74e4e83585b5b2260878c6c6942e66253b6a2f4f7633def

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A170优先清理既有PR：#31本轮已合并，#30/#16/#17此前已合并；root下一批核对直接下游#32。美术入口提案列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-ae717aefbdf6af2ec4dca5601e62401769249c7f902a4b2017d42f7327079261

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `godot/labs/skeleton_lab/STATUS.md` added:3；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A170已合并PR #31工程范围，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-4aa626bb5b3140abc1dcda9f52b728d831a38fbc2fb605c6e217a842d2d02f85

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `godot/labs/skeleton_lab/STATUS.md` added:7；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A170已修复并合并原[PR #31](https://github.com/ForTe13X/Jianghu/pull/31)，真实main为 `93be8de445375cf330a650d0caf8d05ebb132b28` / tree `065f28f1deea0ab1458e81e0438a6c4c3377badc`；候选 `66226128592a27de54a86db1f482e0d285c9ba7f` 保留原PR提交身份。修复终局/异地饮茶拒绝、NPC规范日期与错误布尔值处理，并在写盘前验证实际JSON往返表示，避免大整数保存成功但冷读失真；公共契约区分写前拒绝与既有晚期轮转恢复边界。全GUT2758/2758、34999断言，compile170/170，Python382（1 skip）及相关门通过。真实普通新游戏、采集与旅行后，在东门茶棚饮茶：粮食2→1、温饱40→60、当日记录−1→3，其余整态不变；同日禁用按钮复点不变，冷启动普通读档及重新保存后整个存档字节一致。共留存158帧，root完整核对哈希与格式，独立审查实际看图25张；冷读UI仅覆盖Town/HUD，未重访茶按钮。首次监督器超时退出1单独保留，同一Godot实际普通退出0，冷启动监督器及游戏均退出0；原生日志无脚本错误。 开放PR从57降为56，新增0、单独关闭0；#30/#16/#17此前已合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-cleanup-20260911/PR31_DELIVERED.json)与[独立技术审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-refute-20260911/REVIEW.json)。全GUT保留353瞬态orphan、一条既有focus warning及预期负例错误；零托管checks不称CI PASS。工程验收不提升最终美术、源采用或Human Acceptance。 上述包含当前限定路线的原生工程证据，仍不代表最终视觉、完整玩法或Human Acceptance；A165美术结果保持如下。
````

### fragment-c991c29d88608020ea18dc34a991f653f43d66639b8441a77b62e626e31d9255

来源：`cdb2e2d7e2ebbe8c034bda4f8d57ebfbc6c8752d` `godot/labs/skeleton_lab/STATUS.md` added:23；`95ee28fa69f69f5b848f1826cb2b233873ee7996` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root下一批核对直接下游PR #32在更新后的PR #31及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base为codex/qinghe-town-living-a1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-3e1b6d0f5428291d6a64bcf7c1947852eb6178feb0d4a76e00d27f34fa95e5df

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/BACKLOG.md` added:3；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/BACKLOG.md` removed:3。

````text
## Current A171 — PR清理与后继范围 (2026-09-11)
````

### fragment-da85e5204a80146d9e8872accafe6e299657dfed05e020ccaa68e8c777a7cc3f

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/BACKLOG.md` removed:12。

````text
- [ ] A170-P32 · Ready · owner root: root下一批核对直接下游PR #32在更新后的PR #31及真实main上的完整diff、独有提交、消费者和自身范围验收，再修复并处理原PR；原base为codex/qinghe-town-living-a1，不凭祖先合并而级联合并。历史PR #6保留，仍有独有内容的分支不关闭。
````

### fragment-6f6908df0a137a44df85d315d16d596fdada9f5fe41d3711d57c068508bf135e

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/BACKLOG.md` added:12。

````text
- [x] A171-P32: A171已修复并合并原[PR #32](https://github.com/ForTe13X/Jianghu/pull/32)，真实main `1dca2556edf21df1e6939449dbe18e54cbd4324f` / tree `954d6e78236aa26235f14aa8622edfe2c4eb5a93`；候选 `3a31b67d1d8f85f046c064a622edcbba5bdea206` 保留原四个提交。清河西门复用既有caravan旅行，拒绝并披露抵达断粮、保留实时出口报价，并接通E键。全GUT2768/2768、35093断言，compile170/170、Python382（1 skip）及相关门通过；独立技术、原生和Git审查分别记录。普通新游戏西门出发100→60、竹林道返回60→40，正确的“继续当前位置”按钮在独立冷启动下分别进入镇外World和镇内Town，冷读前后原存档字节不变。首次误点旧World按钮的帧和误标保留，不算新Continue通过；随后使用全新空白存档重走同一路线，没有复制存档或注入状态。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/PR32_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR56→55，新增0、单独关闭0；零托管checks不称CI PASS。原始窗口帧按工具实际尺寸856×511保留，不称1280×720成片。全GUT的负例错误、353瞬态orphan和既有focus warning仍保留；这条无遭遇路线不证明遭遇、终局拒绝或完整生活循环的原生覆盖。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。
- [ ] A171-P33 · Ready · owner root: root下一批处理直接下游原PR #33：以实际main重核五文件完整差异、四个独有提交和更衣到既有Equipment消费者，当前隔离对象目录试合并仅STATUS一处冲突，Town与测试文本自动合并但尚未复验；完成冲突修复与自身验收后再正常集成。不能继承旧base/审查级联合并；历史PR #6保留，未知WIP和独有下游工作不删。
````

### fragment-f2aa9d76d428595cba5373baa434b9247607dea4f893e2d4f23578692ac08d69

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/BACKLOG.md` added:18；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/BACKLOG.md` removed:18。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #33更新基线后的兼容性与验收核对，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-144ca4a59e158cfedf5b5a07e924e468a0b981339a3950c965baea24b367053e

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` added:3；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A171 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-45fbcc90079245563e99ecf7b7a3776f4c8cb728afed8b82333fddad3eefb978

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A170已修复并合并原[PR #31](https://github.com/ForTe13X/Jianghu/pull/31)，真实main为 `93be8de445375cf330a650d0caf8d05ebb132b28` / tree `065f28f1deea0ab1458e81e0438a6c4c3377badc`；候选 `66226128592a27de54a86db1f482e0d285c9ba7f` 保留原PR提交身份。修复终局/异地饮茶拒绝、NPC规范日期与错误布尔值处理，并在写盘前验证实际JSON往返表示，避免大整数保存成功但冷读失真；公共契约区分写前拒绝与既有晚期轮转恢复边界。全GUT2758/2758、34999断言，compile170/170，Python382（1 skip）及相关门通过。真实普通新游戏、采集与旅行后，在东门茶棚饮茶：粮食2→1、温饱40→60、当日记录−1→3，其余整态不变；同日禁用按钮复点不变，冷启动普通读档及重新保存后整个存档字节一致。共留存158帧，root完整核对哈希与格式，独立审查实际看图25张；冷读UI仅覆盖Town/HUD，未重访茶按钮。首次监督器超时退出1单独保留，同一Godot实际普通退出0，冷启动监督器及游戏均退出0；原生日志无脚本错误。 开放PR从57降为56，新增0、单独关闭0；#30/#16/#17此前已合并。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-cleanup-20260911/PR31_DELIVERED.json)与[独立技术审查](D:/Documents/Dev/Jianghu-outputs/qinghe-a170-pr31-refute-20260911/REVIEW.json)。全GUT保留353瞬态orphan、一条既有focus warning及预期负例错误；零托管checks不称CI PASS。工程验收不提升最终美术、源采用或Human Acceptance。 A165美术结果保持，见下方入口实际诊断。
````

### fragment-5af8e545541fa418f62afde0b12b41dc53671619b4ce0f6b15b1ca3e17eb0274

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` added:5。

````text
- Current: A171已修复并合并原[PR #32](https://github.com/ForTe13X/Jianghu/pull/32)，真实main `1dca2556edf21df1e6939449dbe18e54cbd4324f` / tree `954d6e78236aa26235f14aa8622edfe2c4eb5a93`；候选 `3a31b67d1d8f85f046c064a622edcbba5bdea206` 保留原四个提交。清河西门复用既有caravan旅行，拒绝并披露抵达断粮、保留实时出口报价，并接通E键。全GUT2768/2768、35093断言，compile170/170、Python382（1 skip）及相关门通过；独立技术、原生和Git审查分别记录。普通新游戏西门出发100→60、竹林道返回60→40，正确的“继续当前位置”按钮在独立冷启动下分别进入镇外World和镇内Town，冷读前后原存档字节不变。首次误点旧World按钮的帧和误标保留，不算新Continue通过；随后使用全新空白存档重走同一路线，没有复制存档或注入状态。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/PR32_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR56→55，新增0、单独关闭0；零托管checks不称CI PASS。原始窗口帧按工具实际尺寸856×511保留，不称1280×720成片。全GUT的负例错误、353瞬态orphan和既有focus warning仍保留；这条无遭遇路线不证明遭遇、终局拒绝或完整生活循环的原生覆盖。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170茶食/JSON保存交付详见下列历史记录及BACKLOG已完成项。
````

### fragment-10ae82a9eac8161c3f4011c6cc4a1aefea02a8ab306b81586b8af223358225b9

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` added:9；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一批处理直接下游原PR #33：以实际main重核五文件完整差异、四个独有提交和更衣到既有Equipment消费者，当前隔离对象目录试合并仅STATUS一处冲突，Town与测试文本自动合并但尚未复验；完成冲突修复与自身验收后再正常集成。不能继承旧base/审查级联合并；历史PR #6保留，未知WIP和独有下游工作不删。
````

### fragment-9a8a56fe5f35a93608606f0ee693f5302bbde49f59e5d358253e087e51d96eff

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/EXEC_PLAN.md` added:12；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A171同步既有五份入口与原Draft PR #87，不新建进度PR；文档分支仍未进入main。原91工作树/95项WIP保留；仅两份无引用生成UID备份后移除，第三份因历史报告引用而保留。原封存和原失败不改写。方法索引补充正确菜单动作证据与写前保护。
````

### fragment-4c3ca9793b0baf359ce88dc0fcd767a45d5172c7cb32b79f8c039d4577fc978a

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A171原PR #32已合并，开放PR56→55；root下一批处理直接下游#33。美术入口提案仍列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-a4629ec8e1d0c265d4765ccdc8aaae4a718b80845164873fca1cc59fa4bd3ddd

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A171原PR #32已合并，开放PR56→55；root下一批处理直接下游#33。美术入口提案仍列Following、尚未派发；具体状态以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-bb11ab6af378b660ae758abb8d0fb77dbdb28df0cd60ff041790ffc52f4b061b

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `godot/labs/skeleton_lab/STATUS.md` added:3；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A171已合并PR #32工程范围，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-d42fad5900957c4b9bcdb70d08c7369e29a029e5387db40b3d0e33429bb2e56a

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `godot/labs/skeleton_lab/STATUS.md` added:7；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A171已修复并合并原[PR #32](https://github.com/ForTe13X/Jianghu/pull/32)，真实main `1dca2556edf21df1e6939449dbe18e54cbd4324f` / tree `954d6e78236aa26235f14aa8622edfe2c4eb5a93`；候选 `3a31b67d1d8f85f046c064a622edcbba5bdea206` 保留原四个提交。清河西门复用既有caravan旅行，拒绝并披露抵达断粮、保留实时出口报价，并接通E键。全GUT2768/2768、35093断言，compile170/170、Python382（1 skip）及相关门通过；独立技术、原生和Git审查分别记录。普通新游戏西门出发100→60、竹林道返回60→40，正确的“继续当前位置”按钮在独立冷启动下分别进入镇外World和镇内Town，冷读前后原存档字节不变。首次误点旧World按钮的帧和误标保留，不算新Continue通过；随后使用全新空白存档重走同一路线，没有复制存档或注入状态。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/PR32_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR56→55，新增0、单独关闭0；零托管checks不称CI PASS。原始窗口帧按工具实际尺寸856×511保留，不称1280×720成片。全GUT的负例错误、353瞬态orphan和既有focus warning仍保留；这条无遭遇路线不证明遭遇、终局拒绝或完整生活循环的原生覆盖。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170茶食/保存证据仍见BACKLOG已完成项；美术记录如下。
````

### fragment-3edab19180a24511cfc131d39ebb7cacc41893e0e8f3a3853eb5e31ab6305675

来源：`95ee28fa69f69f5b848f1826cb2b233873ee7996` `godot/labs/skeleton_lab/STATUS.md` added:23；`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root下一批处理直接下游原PR #33：以实际main重核五文件完整差异、四个独有提交和更衣到既有Equipment消费者，当前隔离对象目录试合并仅STATUS一处冲突，Town与测试文本自动合并但尚未复验；完成冲突修复与自身验收后再正常集成。不能继承旧base/审查级联合并；历史PR #6保留，未知WIP和独有下游工作不删。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-dd42669702f2278f5faad2689b4a62fffee03a3006280e1a2302e24ffadd3cde

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/BACKLOG.md` added:3；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/BACKLOG.md` removed:3。

````text
## Current A172 — PR清理与后继范围 (2026-09-11)
````

### fragment-1ee3e664b84fb701185768ffda0f4b2dd31a86784b1c4ba7d566eda9462e3f4e

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/BACKLOG.md` removed:13。

````text
- [ ] A171-P33 · Ready · owner root: root下一批处理直接下游原PR #33：以实际main重核五文件完整差异、四个独有提交和更衣到既有Equipment消费者，当前隔离对象目录试合并仅STATUS一处冲突，Town与测试文本自动合并但尚未复验；完成冲突修复与自身验收后再正常集成。不能继承旧base/审查级联合并；历史PR #6保留，未知WIP和独有下游工作不删。
````

### fragment-3e9fcc68914ac94d9f2b202119daee1905a6a939f12ec90d28e2864662f6ac34

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/BACKLOG.md` added:13。

````text
- [x] A172-P33: A172已修复并合并原[PR #33](https://github.com/ForTe13X/Jianghu/pull/33)，真实main `cf577f493b6fb568a2b7a96651dedbce641ebb4b` / tree `91e666a7fe13e41f6283f1c6768c50b15f536302`；候选 `1f27f40bee6f130e427b7a1fbbf483cd0a82ad98` 保留原四个提交。云裳一楼更衣入口接通E键并重核实时距离，隐藏/失效节点与已打开页面不能误改上下文；复用既有Equipment、Reducer与保存路径。全GUT2774/2774、35224断言，compile170/170、Python382（1 skip）及相关门通过；独立技术与原生审查通过，Git各阶段精确运输回读已核验。普通World镇内搜刮准备获得镇雷符，再实际步行到云裳按E打开行装，开页前后完整存档不变、装备仅改变trinket槽。装备后普通菜单继续当前位置重建街道，实际西门出发100→60、竹林返回60→40；独立冷进程首次选择“继续当前位置”回到第3天/HP120/温饱40的Town，装备仍在，返镇及冷读存档字节一致，两次原生进程退出0。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a172-pr33-cleanup-20260911/PR33_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a172-pr33-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR55→54，新增0、单独关闭0；零托管checks不称CI PASS。85张原始窗口JPEG按实际856×511保留，不称1280×720成片；物品准备未证明镇内集市步行，菜单重建不证明室内至西门连续步行，无遭遇/战斗、换装精灵、全部装备类别或完整生活循环的原生验收。首次缺Godot路径的编译启动失败、反例/变异失败及全GUT负例错误与orphan警告均保留。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。
- [ ] A172-P34 · Ready · owner root: root下一批处理直接下游原PR #34：按新的实际main重核唯一文档提交、四文件完整差异、ADR-0015优先级及当前EXEC_PLAN/ledger；先修复world契约遗漏resource_capacity、残留local_seed和旧housing派发口径，并为ADR-0007旧正文划定历史边界；完成独立文档与一致性检查后再集成。历史PR #6保留，不删除未知WIP或独有下游工作。
````

### fragment-e0a89b00dca8dbe9b8899d41d0b35de6b30b740be6f8af6bafaaa3bae924877f

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/BACKLOG.md` added:19；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/BACKLOG.md` removed:19。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #34更新基线后的兼容性与验收核对，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-ff80e196e219dc723722ddd65fbc20877e0d304cd86c9a1358f99e5530495807

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` added:3；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A172 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-d0933c762282f32c5c641d2927d56d1379ca5f7c2c9a8e0655c3976abf1830d6

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A171已修复并合并原[PR #32](https://github.com/ForTe13X/Jianghu/pull/32)，真实main `1dca2556edf21df1e6939449dbe18e54cbd4324f` / tree `954d6e78236aa26235f14aa8622edfe2c4eb5a93`；候选 `3a31b67d1d8f85f046c064a622edcbba5bdea206` 保留原四个提交。清河西门复用既有caravan旅行，拒绝并披露抵达断粮、保留实时出口报价，并接通E键。全GUT2768/2768、35093断言，compile170/170、Python382（1 skip）及相关门通过；独立技术、原生和Git审查分别记录。普通新游戏西门出发100→60、竹林道返回60→40，正确的“继续当前位置”按钮在独立冷启动下分别进入镇外World和镇内Town，冷读前后原存档字节不变。首次误点旧World按钮的帧和误标保留，不算新Continue通过；随后使用全新空白存档重走同一路线，没有复制存档或注入状态。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/PR32_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a171-pr32-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR56→55，新增0、单独关闭0；零托管checks不称CI PASS。原始窗口帧按工具实际尺寸856×511保留，不称1280×720成片。全GUT的负例错误、353瞬态orphan和既有focus warning仍保留；这条无遭遇路线不证明遭遇、终局拒绝或完整生活循环的原生覆盖。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170茶食/JSON保存交付详见下列历史记录及BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A170文档输入为 `6ae29ed79a665539a2728b54d0bbf119c60e59fc` / tree `944f7606227f2dfce04df415e497688f6f9a2870`；这是文档分支输入，与上列真实main分别记录，不表示PR #87已进入main。
````

### fragment-78b3389391a46dedeb6e0bcb6726f1eb78ec4b7bacadfbf5f33d6136f996af5d

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` added:5；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A172已修复并合并原[PR #33](https://github.com/ForTe13X/Jianghu/pull/33)，真实main `cf577f493b6fb568a2b7a96651dedbce641ebb4b` / tree `91e666a7fe13e41f6283f1c6768c50b15f536302`；候选 `1f27f40bee6f130e427b7a1fbbf483cd0a82ad98` 保留原四个提交。云裳一楼更衣入口接通E键并重核实时距离，隐藏/失效节点与已打开页面不能误改上下文；复用既有Equipment、Reducer与保存路径。全GUT2774/2774、35224断言，compile170/170、Python382（1 skip）及相关门通过；独立技术与原生审查通过，Git各阶段精确运输回读已核验。普通World镇内搜刮准备获得镇雷符，再实际步行到云裳按E打开行装，开页前后完整存档不变、装备仅改变trinket槽。装备后普通菜单继续当前位置重建街道，实际西门出发100→60、竹林返回60→40；独立冷进程首次选择“继续当前位置”回到第3天/HP120/温饱40的Town，装备仍在，返镇及冷读存档字节一致，两次原生进程退出0。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a172-pr33-cleanup-20260911/PR33_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a172-pr33-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR55→54，新增0、单独关闭0；零托管checks不称CI PASS。85张原始窗口JPEG按实际856×511保留，不称1280×720成片；物品准备未证明镇内集市步行，菜单重建不证明室内至西门连续步行，无遭遇/战斗、换装精灵、全部装备类别或完整生活循环的原生验收。首次缺Godot路径的编译启动失败、反例/变异失败及全GUT负例错误与orphan警告均保留。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170茶食与A171西门交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A172文档输入为 `95ee28fa69f69f5b848f1826cb2b233873ee7996` / tree `f4d44885c2af2c63948474e121d79de688342cd6`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-9c163ea1c82b96c75efe485aebc1cf36c77cac86451b22795e775903edef66e7

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` added:9；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一批处理直接下游原PR #34：按新的实际main重核唯一文档提交、四文件完整差异、ADR-0015优先级及当前EXEC_PLAN/ledger；先修复world契约遗漏resource_capacity、残留local_seed和旧housing派发口径，并为ADR-0007旧正文划定历史边界；完成独立文档与一致性检查后再集成。历史PR #6保留，不删除未知WIP或独有下游工作。
````

### fragment-6dd27078d4f830ffead1cdc9ae8957d0a90bb440e0bd389d823d8ba2401c3af4

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/EXEC_PLAN.md` added:12；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A172同步既有五份入口与原Draft PR #87，不新建进度PR；文档分支仍未进入main。原92工作树、用户95项WIP及既有UID残留保留；仅新候选两份无引用生成UID备份后移除，第三份因历史报告引用保留。封存与原失败不改写。方法M03补充有效测试数量与变异反例。
````

### fragment-b3709bb9868f8a2908f1348d94dd7d9d833d5cb6bddc280d4fe3cd07c3e757bb

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A172原PR #33已合并，开放PR55→54；root下一批处理直接下游#34的权威文档修订。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-d14388065c727230cba36685b3a7aff6bc44c5283047b6262b5f3bc4b8441cae

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-11。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A172原PR #33已合并，开放PR55→54；root下一批处理直接下游#34的权威文档修订。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-73afd636f2260e059148809dea1397ff11f7932678682e6df8e4699e994fe62c

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `godot/labs/skeleton_lab/STATUS.md` added:3；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-11。A172已合并PR #33工程范围，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-5c23e17329b93867f17c36d7c113c24ad6419198a3a9940189b03a1313a09cbb

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `godot/labs/skeleton_lab/STATUS.md` added:7；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A172已修复并合并原[PR #33](https://github.com/ForTe13X/Jianghu/pull/33)，真实main `cf577f493b6fb568a2b7a96651dedbce641ebb4b` / tree `91e666a7fe13e41f6283f1c6768c50b15f536302`；候选 `1f27f40bee6f130e427b7a1fbbf483cd0a82ad98` 保留原四个提交。云裳一楼更衣入口接通E键并重核实时距离，隐藏/失效节点与已打开页面不能误改上下文；复用既有Equipment、Reducer与保存路径。全GUT2774/2774、35224断言，compile170/170、Python382（1 skip）及相关门通过；独立技术与原生审查通过，Git各阶段精确运输回读已核验。普通World镇内搜刮准备获得镇雷符，再实际步行到云裳按E打开行装，开页前后完整存档不变、装备仅改变trinket槽。装备后普通菜单继续当前位置重建街道，实际西门出发100→60、竹林返回60→40；独立冷进程首次选择“继续当前位置”回到第3天/HP120/温饱40的Town，装备仍在，返镇及冷读存档字节一致，两次原生进程退出0。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a172-pr33-cleanup-20260911/PR33_DELIVERED.json)及[原生验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a172-pr33-cleanup-20260911/NATIVE_ACCEPTANCE.json)。开放PR55→54，新增0、单独关闭0；零托管checks不称CI PASS。85张原始窗口JPEG按实际856×511保留，不称1280×720成片；物品准备未证明镇内集市步行，菜单重建不证明室内至西门连续步行，无遭遇/战斗、换装精灵、全部装备类别或完整生活循环的原生验收。首次缺Godot路径的编译启动失败、反例/变异失败及全GUT负例错误与orphan警告均保留。最终美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170/A171既有交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-f8cdc71ae351c8e35eed763f11f0709c409c1d23f5b19f3ba031a2145d0ad2a7

来源：`cf6120519d0f0ed533d6e0afd355e58060eb4e15` `godot/labs/skeleton_lab/STATUS.md` added:23；`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root下一批处理直接下游原PR #34：按新的实际main重核唯一文档提交、四文件完整差异、ADR-0015优先级及当前EXEC_PLAN/ledger；先修复world契约遗漏resource_capacity、残留local_seed和旧housing派发口径，并为ADR-0007旧正文划定历史边界；完成独立文档与一致性检查后再集成。历史PR #6保留，不删除未知WIP或独有下游工作。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-52c5892dddb1e114c634d6bff1fe261baeab17490eeac2faf7649d6ca7965b4c

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/BACKLOG.md` added:3；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/BACKLOG.md` removed:3。

````text
## Current A173 — PR清理与后继范围 (2026-09-12)
````

### fragment-0daaf4b8c01ab13445232625c18f3932a90d4661fd6e49cae9bf604b05e7c5c0

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/BACKLOG.md` removed:14。

````text
- [ ] A172-P34 · Ready · owner root: root下一批处理直接下游原PR #34：按新的实际main重核唯一文档提交、四文件完整差异、ADR-0015优先级及当前EXEC_PLAN/ledger；先修复world契约遗漏resource_capacity、残留local_seed和旧housing派发口径，并为ADR-0007旧正文划定历史边界；完成独立文档与一致性检查后再集成。历史PR #6保留，不删除未知WIP或独有下游工作。
````

### fragment-95b004a81445a4839c11666bfc9bbbc00fab8104cd855678079d4cb91cb01d3a

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/BACKLOG.md` added:14；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/BACKLOG.md` removed:14。

````text
- [x] A173-P34: A173已修订并合并原[PR #34](https://github.com/ForTe13X/Jianghu/pull/34)，真实main `59c4d55626cfe68be90ea1d958c2734d7b7ed100` / tree `5ef02cad3b1155e854824227ad77b6ccf3272899`；候选 `506ab74c8a2409b4c828e723f0987be8bc2d6d26` 保留原一个独有提交。仅四份权威文档：字段清单与WorldTileState/schema v2对齐，补resource_capacity硬上限、删除当前local_seed兼容/未来删除说法；已实施的v5→v6消费层迁移仅在缺失时补空上限、保留库存并去旧seed；ADR-0007正文/实验与原PR34 housing-only派发明确属于历史，ADR-0015清河单图例外及禁止通用框架边界保持。独立四文档复核、docs/facts/freshness与相关Python门通过；Python382项（1 skip），既有WorldTileState35/35、141断言及GameState146/146、12156断言通过。两套GUT在outputs内精确BASE运行时副本执行；候选没有运行时/测试/data/schema改动，不宣称本轮重跑全GUT或编译，不新增原生/视觉/人工验收。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/PR34_DELIVERED.json)及[范围验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/SCOPE_ACCEPTANCE.json)。开放PR54→53，新增0、单独关闭0；零托管checks不称CI PASS。world SPEC第22行与局部CLAUDE第7行仍有旧前置条件，已独立限定为下一批两文档修订，必须在PR35运行时派发前完成；不表示本批已消除全仓历史漂移。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。
- [ ] A173-P35 · Ready · owner root: root下一批先按ADR-0015/Charter同步world SPEC与局部CLAUDE残留的旧macro-only前置条件，保持world lab只做宏观层的职责；再以实际main重核原PR #35的完整差异、独有提交、housing消费/成本/持久化及自身验收，不能继承旧base或旧批准。历史PR #6及独有下游工作保留。
````

### fragment-7eacb4d3d200af3d68a5aa2ceb11419133c10b80ff411d3dad9c4631169c5ad2

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/BACKLOG.md` added:20；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/BACKLOG.md` removed:20。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责world旧措辞同步与PR #35复核更新基线后的兼容性与验收核对，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-a0e2c0bc5cb8996d04c1693b32145e7fbd7f355888d8259fd5e317ae871bb1d1

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` added:3；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A173 PR清理；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-f0aef4cb628924fef2ddce01f69161e3c95109c4f83adff7ed59038295c14224

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` added:5；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A173已修订并合并原[PR #34](https://github.com/ForTe13X/Jianghu/pull/34)，真实main `59c4d55626cfe68be90ea1d958c2734d7b7ed100` / tree `5ef02cad3b1155e854824227ad77b6ccf3272899`；候选 `506ab74c8a2409b4c828e723f0987be8bc2d6d26` 保留原一个独有提交。仅四份权威文档：字段清单与WorldTileState/schema v2对齐，补resource_capacity硬上限、删除当前local_seed兼容/未来删除说法；已实施的v5→v6消费层迁移仅在缺失时补空上限、保留库存并去旧seed；ADR-0007正文/实验与原PR34 housing-only派发明确属于历史，ADR-0015清河单图例外及禁止通用框架边界保持。独立四文档复核、docs/facts/freshness与相关Python门通过；Python382项（1 skip），既有WorldTileState35/35、141断言及GameState146/146、12156断言通过。两套GUT在outputs内精确BASE运行时副本执行；候选没有运行时/测试/data/schema改动，不宣称本轮重跑全GUT或编译，不新增原生/视觉/人工验收。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/PR34_DELIVERED.json)及[范围验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/SCOPE_ACCEPTANCE.json)。开放PR54→53，新增0、单独关闭0；零托管checks不称CI PASS。world SPEC第22行与局部CLAUDE第7行仍有旧前置条件，已独立限定为下一批两文档修订，必须在PR35运行时派发前完成；不表示本批已消除全仓历史漂移。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A173文档输入为 `cf6120519d0f0ed533d6e0afd355e58060eb4e15` / tree `0ec0900ae5d58ca5f9a22478fb26b7e9112709cb`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-8fc813b648d556ba50fe68475b29a76821b80dd592c6374bfb9b061e5d2f0ce4

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` added:9；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root下一批先按ADR-0015/Charter同步world SPEC与局部CLAUDE残留的旧macro-only前置条件，保持world lab只做宏观层的职责；再以实际main重核原PR #35的完整差异、独有提交、housing消费/成本/持久化及自身验收，不能继承旧base或旧批准。历史PR #6及独有下游工作保留。
````

### fragment-147a6c8bfc9aafe00da17e2e972d3dafb629580d5814d3356a245c3bf122e8db

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/EXEC_PLAN.md` added:12；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A173修正原PR34四份权威文档，并同步既有五份入口及原Draft PR #87，不新建状态PR；文档分支仍未进入main。原93工作树/95项用户WIP与两份UID残留保留，新候选干净；测试在outputs独立副本运行，没有仓库生成缓存清理需求。历史与封存不改写，当前入口和旧租约分开；方法索引本轮无重复新增。
````

### fragment-cfbd4cc65b930617e90f22f818adba71eb1ed777e92961b6f2b0281eb51ac78e

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A173原PR #34权威文档修订已合并，开放PR54→53；root下一批处理world旧范围措辞与原#35住房范围复核。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-f234b43f85d0d79307455e39dd30e38dfe08cb3fdd9a93ea3cfa2f8f5679abb0

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A173原PR #34权威文档修订已合并，开放PR54→53；root下一批处理world旧范围措辞与原#35住房范围复核。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-ab02d9e626b79ced537b5c06825adbfbf5475044635b6283337160ab25010649

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `godot/labs/skeleton_lab/STATUS.md` added:3；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A173已合并PR #34文档范围，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-08123c8e2f29b03a1242445e74fce953a4ff4fa0ad9d6ff55870b2f078b7de0a

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `godot/labs/skeleton_lab/STATUS.md` added:7；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A173已修订并合并原[PR #34](https://github.com/ForTe13X/Jianghu/pull/34)，真实main `59c4d55626cfe68be90ea1d958c2734d7b7ed100` / tree `5ef02cad3b1155e854824227ad77b6ccf3272899`；候选 `506ab74c8a2409b4c828e723f0987be8bc2d6d26` 保留原一个独有提交。仅四份权威文档：字段清单与WorldTileState/schema v2对齐，补resource_capacity硬上限、删除当前local_seed兼容/未来删除说法；已实施的v5→v6消费层迁移仅在缺失时补空上限、保留库存并去旧seed；ADR-0007正文/实验与原PR34 housing-only派发明确属于历史，ADR-0015清河单图例外及禁止通用框架边界保持。独立四文档复核、docs/facts/freshness与相关Python门通过；Python382项（1 skip），既有WorldTileState35/35、141断言及GameState146/146、12156断言通过。两套GUT在outputs内精确BASE运行时副本执行；候选没有运行时/测试/data/schema改动，不宣称本轮重跑全GUT或编译，不新增原生/视觉/人工验收。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/PR34_DELIVERED.json)及[范围验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/SCOPE_ACCEPTANCE.json)。开放PR54→53，新增0、单独关闭0；零托管checks不称CI PASS。world SPEC第22行与局部CLAUDE第7行仍有旧前置条件，已独立限定为下一批两文档修订，必须在PR35运行时派发前完成；不表示本批已消除全仓历史漂移。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-42f9b9a17eab41b8ceac52406d9aaee46be9591e54622ec58eaa45d371275f48

来源：`44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` `godot/labs/skeleton_lab/STATUS.md` added:23；`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root下一批先按ADR-0015/Charter同步world SPEC与局部CLAUDE残留的旧macro-only前置条件，保持world lab只做宏观层的职责；再以实际main重核原PR #35的完整差异、独有提交、housing消费/成本/持久化及自身验收，不能继承旧base或旧批准。历史PR #6及独有下游工作保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-52e4ee2134ec7f6b0a559302b900c0684b8beb2feca38dd13fdc4ea2f523796c

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/BACKLOG.md` added:3；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/BACKLOG.md` removed:3。

````text
## Current A174 — PR清理与后继范围 (2026-09-12)
````

### fragment-25547309bf7d9e4b7275ada3dc334ab1f32ad926291f121945fc5c1551aa24e0

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/BACKLOG.md` added:14。

````text
- [x] A173-P34（历史交付；下述待修两处已由A174完成）: A173已修订并合并原[PR #34](https://github.com/ForTe13X/Jianghu/pull/34)，真实main `59c4d55626cfe68be90ea1d958c2734d7b7ed100` / tree `5ef02cad3b1155e854824227ad77b6ccf3272899`；候选 `506ab74c8a2409b4c828e723f0987be8bc2d6d26` 保留原一个独有提交。仅四份权威文档：字段清单与WorldTileState/schema v2对齐，补resource_capacity硬上限、删除当前local_seed兼容/未来删除说法；已实施的v5→v6消费层迁移仅在缺失时补空上限、保留库存并去旧seed；ADR-0007正文/实验与原PR34 housing-only派发明确属于历史，ADR-0015清河单图例外及禁止通用框架边界保持。独立四文档复核、docs/facts/freshness与相关Python门通过；Python382项（1 skip），既有WorldTileState35/35、141断言及GameState146/146、12156断言通过。两套GUT在outputs内精确BASE运行时副本执行；候选没有运行时/测试/data/schema改动，不宣称本轮重跑全GUT或编译，不新增原生/视觉/人工验收。见[交付回读](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/PR34_DELIVERED.json)及[范围验收](D:/Documents/Dev/Jianghu-outputs/qinghe-a173-pr34-cleanup-20260911/SCOPE_ACCEPTANCE.json)。开放PR54→53，新增0、单独关闭0；零托管checks不称CI PASS。world SPEC第22行与局部CLAUDE第7行仍有旧前置条件，已独立限定为下一批两文档修订，必须在PR35运行时派发前完成；不表示本批已消除全仓历史漂移。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。
- [x] A174-AUTH: A174已合并[PR #88](https://github.com/ForTe13X/Jianghu/pull/88)，真实main `24a7b4cb6a75a863e34fd06dd194d230a8e265e8` / tree `c179e3b9f85853e960dcec92bebc2336f2401102`，候选 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf`。仅修正world_tile_lab SPEC与CLAUDE两处旧前置条件：清河单一手工可步行sub-map由skeleton消费层按现行Charter/ADR-0015授权，world lab仍只管宏观出行/时间/资源；其他tile保持macro-first，不授权第二图、通用LocalMapSpec或镇内renderer进入world lab。两文档独立REFUTE、docs/facts/freshness及92项检查器单测通过；本轮无runtime/schema/data/tests变化，无GUT或原生捕获重跑。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a174-authority-cleanup-20260912/DELIVERED.json)。开放PR53→53：新增并当轮合并1项必要契约修正，原53项积压保留；不是状态PR。零托管checks不称CI PASS。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。
- [ ] A174-P35 · Ready · owner root: 两处world旧前置条件已交付；root以实际main重新整合原PR #35住房范围，保留其一个独有提交及11文件变化，处理STATUS、Town screen、Town tests与Main tests四处冲突。先复核真实休息消费者、成本、HP/温饱/时间后果、reducer/save及负例，再做适用测试和精确头原生证据；自动合并部分未测试，不继承旧批准。历史PR #6及独有下游工作保留。
````

### fragment-b526a1cb2845a28a9d1d4cc5c67a7472a78af242b1beca6a8222cfe7fa16257b

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/BACKLOG.md` added:21；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/BACKLOG.md` removed:21。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #35住房整合、兼容性与自身验收，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-e7aa8b0e422fe10fdab7124e2cfb87aad584974a2883582591e2a66554a15f6f

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` added:3；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A174 权威前置条件交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-90132c3875ef4e24ad2178fc99d83bd677c0ed9ba6d2439461464cbd2a21bc8f

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` added:5；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A174已合并[PR #88](https://github.com/ForTe13X/Jianghu/pull/88)，真实main `24a7b4cb6a75a863e34fd06dd194d230a8e265e8` / tree `c179e3b9f85853e960dcec92bebc2336f2401102`，候选 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf`。仅修正world_tile_lab SPEC与CLAUDE两处旧前置条件：清河单一手工可步行sub-map由skeleton消费层按现行Charter/ADR-0015授权，world lab仍只管宏观出行/时间/资源；其他tile保持macro-first，不授权第二图、通用LocalMapSpec或镇内renderer进入world lab。两文档独立REFUTE、docs/facts/freshness及92项检查器单测通过；本轮无runtime/schema/data/tests变化，无GUT或原生捕获重跑。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a174-authority-cleanup-20260912/DELIVERED.json)。开放PR53→53：新增并当轮合并1项必要契约修正，原53项积压保留；不是状态PR。零托管checks不称CI PASS。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A174文档输入为 `44e1156ff4f2048e4dd5da6f1f9ae0134112ea4d` / tree `682a320b008eeb3a908ec3d112e8a9524cf132d7`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-fd4ce402b39b817fba46ef4c9e30faf87441358a059c7a38731ae904919d8525

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` added:9；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: 两处world旧前置条件已交付；root以实际main重新整合原PR #35住房范围，保留其一个独有提交及11文件变化，处理STATUS、Town screen、Town tests与Main tests四处冲突。先复核真实休息消费者、成本、HP/温饱/时间后果、reducer/save及负例，再做适用测试和精确头原生证据；自动合并部分未测试，不继承旧批准。历史PR #6及独有下游工作保留。
````

### fragment-50c04e1c20625bba26dac5e87685ad71259cb5ab4ad738dde67cbc80ed0b6e98

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/EXEC_PLAN.md` added:12；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A174交付两处权威措辞纠偏，并同步既有五份入口及原Draft PR #87；文档分支仍未进入main。原94工作树、95项用户WIP与两份UID残留保留，新候选干净；无缓存删除或封存改写。旧A173交付见BACKLOG历史项；方法索引本轮无新增。
````

### fragment-a66f3af43045da85e5938245759072338518dd6912fe3c54ef269ea7ba35af4e

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A174两处world旧前置条件已随PR #88合并，开放PR仍53；root下一批整合原#35住房范围并执行自身验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-69704d435f0db6278b6e872008c1b1ba83e256acfd49c9991bc3fc2a92c264ad

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A174两处world旧前置条件已随PR #88合并，开放PR仍53；root下一批整合原#35住房范围并执行自身验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-f6bc5cb794a01f95971a8fd77ea62143f5911250196050db6f6d7d4efdce5c2c

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `godot/labs/skeleton_lab/STATUS.md` added:3；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A174已合并两处world权威措辞修正，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-8eb3613838a6122d0541a7fe7b239ff85666f83207e13d3bbb0690440c131dff

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `godot/labs/skeleton_lab/STATUS.md` added:7；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A174已合并[PR #88](https://github.com/ForTe13X/Jianghu/pull/88)，真实main `24a7b4cb6a75a863e34fd06dd194d230a8e265e8` / tree `c179e3b9f85853e960dcec92bebc2336f2401102`，候选 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf`。仅修正world_tile_lab SPEC与CLAUDE两处旧前置条件：清河单一手工可步行sub-map由skeleton消费层按现行Charter/ADR-0015授权，world lab仍只管宏观出行/时间/资源；其他tile保持macro-first，不授权第二图、通用LocalMapSpec或镇内renderer进入world lab。两文档独立REFUTE、docs/facts/freshness及92项检查器单测通过；本轮无runtime/schema/data/tests变化，无GUT或原生捕获重跑。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a174-authority-cleanup-20260912/DELIVERED.json)。开放PR53→53：新增并当轮合并1项必要契约修正，原53项积压保留；不是状态PR。零托管checks不称CI PASS。美术A165 HOLD、源采用false、Human Acceptance NOT_RUN保持。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-9587b19376ab772b645e7ae23115d332418320949776161919c9f979d8ea8672

来源：`5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` `godot/labs/skeleton_lab/STATUS.md` added:23；`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：两处world旧前置条件已交付；root以实际main重新整合原PR #35住房范围，保留其一个独有提交及11文件变化，处理STATUS、Town screen、Town tests与Main tests四处冲突。先复核真实休息消费者、成本、HP/温饱/时间后果、reducer/save及负例，再做适用测试和精确头原生证据；自动合并部分未测试，不继承旧批准。历史PR #6及独有下游工作保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-5ac2a79f9dad42a733fae1126f98b2cbc3035f80e69cdd54bda6b360ac5ca5e3

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/BACKLOG.md` added:3；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/BACKLOG.md` removed:3。

````text
## Current A175 — PR清理与后继范围 (2026-09-12)
````

### fragment-758d284a347997a7b725aa5e9ba33d0179db5bdd62a7daf5c02f93fe44958d58

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/BACKLOG.md` removed:16。

````text
- [ ] A174-P35 · Ready · owner root: 两处world旧前置条件已交付；root以实际main重新整合原PR #35住房范围，保留其一个独有提交及11文件变化，处理STATUS、Town screen、Town tests与Main tests四处冲突。先复核真实休息消费者、成本、HP/温饱/时间后果、reducer/save及负例，再做适用测试和精确头原生证据；自动合并部分未测试，不继承旧批准。历史PR #6及独有下游工作保留。
````

### fragment-e2052ec19e134d0ffdeffed770368bf88819276bcfa229432c5c3e887971257a

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/BACKLOG.md` added:16。

````text
- [x] A175-P35: A175已修订并合并原[PR #35](https://github.com/ForTe13X/Jianghu/pull/35)，真实main `503de6758ec07dee0544fa9499e94867efe128ba` / tree `a62eca3708aa0524bb6f38fd1e4c8b298846b84e`，候选 `337c203a72530096b1fb56621901db129044f299`，保留原住房独有提交。四海客栈二楼既有床铺提供5文、最多恢复30气血的短歇；不推进日期/温饱，不新增过夜、租期、房间所有权或持久字段。首轮原生40帧发现南行地图被剔除，旧候选未交付；补地图尺寸Control边界及END增长以保持原点，独立原版/仅扩尺寸反例保留。整合11文件并修复合法大HP溢出、隐藏/弹窗/脱树上下文、非bool可用值及住房回执遮蔽西出口费用/终止警示。候选先保存再提升，JSON表示失败保持live/RNG/回执及槽位字节；轮转后I/O失败沿既有核心恢复规则，不承诺所有历史槽位名称/字节回滚。全GUT2786/2786、35413断言、85脚本，编译170/170，Python382项含1skip为本轮R5前结果（R5未改Python/data，未重复运行），静态/docs/facts/freshness通过；独立技术13项/179断言及最终11文件复核通过。R5普通输入140帧与独立原生复核通过：原灰屏路径及客栈两层可见，满血床区E不扣费。准备经World菜单售货、切磋落败至0气血及正常消费拾得金创药恢复10；床区短歇钱12→7、气血10→40，完整状态仅此两字段改变，日期/RNG不变。两个独立进程均exit0，冷读40气血/7文且存档逐字节一致。实际为856×511含边框JPEG，无连续音视频；菜单/冷读重置临时位置。World切磋鼠标尝试未响应但键盘可用，满血仍显示费用提示，门梯图形与触发位置偏移等体验限制保留；不授予成品空间、美术或人工验收。 见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a175-pr35-cleanup-20260912/DELIVERED.json)。开放PR53→52，新增0、单独关闭0；零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。
- [ ] A175-P36 · Ready · owner root: root以实际main另立原PR #36校场切磋位置闸门范围，保留其一个独有提交及六文件差异；先解决新基线冲突，核对live Town/街巷/室外/严格小于58距离、隐藏/弹窗/脱树、重复与伪造输入、canonical状态和装配/保存失败边界，并核对旧World切磋入口的可达/可用展示与Main拒绝错屏的规则是否一致，再验证单份战报、HP/场次/seed/RNG及冷读档。实际步行抵达、显式输入与返回的原生证据须绑定新候选；本轮只读预检不授予运行时批准。历史PR #6及独有下游工作保留。
````

### fragment-a3fd7702310fd4589b9e6b657d7709af45b0267b1a8f65738db6e8d5cc31b274

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/BACKLOG.md` added:22；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/BACKLOG.md` removed:22。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #36校场切磋位置闸门及自身验收，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-86f29c968402400e57e8b31f8c3eec5cbfe0591a4fa371250884248367fc14b3

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` added:3；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A175 有限住房交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-b20fbbbe1d14219346060525b89ea8c629cfe799c127d555521bb33ff1688e1f

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` added:5；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A175已修订并合并原[PR #35](https://github.com/ForTe13X/Jianghu/pull/35)，真实main `503de6758ec07dee0544fa9499e94867efe128ba` / tree `a62eca3708aa0524bb6f38fd1e4c8b298846b84e`，候选 `337c203a72530096b1fb56621901db129044f299`，保留原住房独有提交。四海客栈二楼既有床铺提供5文、最多恢复30气血的短歇；不推进日期/温饱，不新增过夜、租期、房间所有权或持久字段。首轮原生40帧发现南行地图被剔除，旧候选未交付；补地图尺寸Control边界及END增长以保持原点，独立原版/仅扩尺寸反例保留。整合11文件并修复合法大HP溢出、隐藏/弹窗/脱树上下文、非bool可用值及住房回执遮蔽西出口费用/终止警示。候选先保存再提升，JSON表示失败保持live/RNG/回执及槽位字节；轮转后I/O失败沿既有核心恢复规则，不承诺所有历史槽位名称/字节回滚。全GUT2786/2786、35413断言、85脚本，编译170/170，Python382项含1skip为本轮R5前结果（R5未改Python/data，未重复运行），静态/docs/facts/freshness通过；独立技术13项/179断言及最终11文件复核通过。R5普通输入140帧与独立原生复核通过：原灰屏路径及客栈两层可见，满血床区E不扣费。准备经World菜单售货、切磋落败至0气血及正常消费拾得金创药恢复10；床区短歇钱12→7、气血10→40，完整状态仅此两字段改变，日期/RNG不变。两个独立进程均exit0，冷读40气血/7文且存档逐字节一致。实际为856×511含边框JPEG，无连续音视频；菜单/冷读重置临时位置。World切磋鼠标尝试未响应但键盘可用，满血仍显示费用提示，门梯图形与触发位置偏移等体验限制保留；不授予成品空间、美术或人工验收。 见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a175-pr35-cleanup-20260912/DELIVERED.json)。开放PR53→52，新增0、单独关闭0；零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A175文档输入为 `5b2b0961e2d03b1e82ce1dd98c0e0dc11d67de60` / tree `a114acc5f5d8ea95f5d52cc1316a8d88d7de6597`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-697da9a1b76c804f32330b07dc45cde73f6473b716d4fa687d94efc6b99376f8

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` added:9；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main另立原PR #36校场切磋位置闸门范围，保留其一个独有提交及六文件差异；先解决新基线冲突，核对live Town/街巷/室外/严格小于58距离、隐藏/弹窗/脱树、重复与伪造输入、canonical状态和装配/保存失败边界，并核对旧World切磋入口的可达/可用展示与Main拒绝错屏的规则是否一致，再验证单份战报、HP/场次/seed/RNG及冷读档。实际步行抵达、显式输入与返回的原生证据须绑定新候选；本轮只读预检不授予运行时批准。历史PR #6及独有下游工作保留。
````

### fragment-4b65ddd6cf6031f6e1602962236c4bc276de1bf361794492b9e17df569de2954

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/EXEC_PLAN.md` added:12；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A175住房范围交付后同步既有五份入口及原Draft PR #87；文档分支仍未进入main。原95工作树、95项用户WIP与两份既有UID残留保持，新第96候选树干净；本轮3份新生成未跟踪UID已先备份再移除，旧封存不改写。root独占Git/源码/共享文档；技术、原生及Git保全各自独立复核。方法索引本轮无新增。
````

### fragment-716591638539305ff8071f1708f32c930d540e2218c4079959ffc039a92c6d8f

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A175原PR #35有限客栈短歇已合并，开放PR53→52；root下一批按实际main复核原#36校场切磋位置闸门并执行自身验收。住房结果不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-b7eedc6276da55b389b3a153b1cc56451426785319fbdba34a896747039f1940

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A175原PR #35有限客栈短歇已合并，开放PR53→52；root下一批按实际main复核原#36校场切磋位置闸门并执行自身验收。住房结果不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-58a928662fbb257486ddedd16aff4c998537f6cb2d36f4d8bf52b87ce2c996e0

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `godot/labs/skeleton_lab/STATUS.md` added:3；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A175已合并有限客栈短歇范围，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-0e1b03d68e519c1f182b81af8eae124fcb47cdf7034459b7d4a55802e12bd388

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `godot/labs/skeleton_lab/STATUS.md` added:7；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A175已修订并合并原[PR #35](https://github.com/ForTe13X/Jianghu/pull/35)，真实main `503de6758ec07dee0544fa9499e94867efe128ba` / tree `a62eca3708aa0524bb6f38fd1e4c8b298846b84e`，候选 `337c203a72530096b1fb56621901db129044f299`，保留原住房独有提交。四海客栈二楼既有床铺提供5文、最多恢复30气血的短歇；不推进日期/温饱，不新增过夜、租期、房间所有权或持久字段。首轮原生40帧发现南行地图被剔除，旧候选未交付；补地图尺寸Control边界及END增长以保持原点，独立原版/仅扩尺寸反例保留。整合11文件并修复合法大HP溢出、隐藏/弹窗/脱树上下文、非bool可用值及住房回执遮蔽西出口费用/终止警示。候选先保存再提升，JSON表示失败保持live/RNG/回执及槽位字节；轮转后I/O失败沿既有核心恢复规则，不承诺所有历史槽位名称/字节回滚。全GUT2786/2786、35413断言、85脚本，编译170/170，Python382项含1skip为本轮R5前结果（R5未改Python/data，未重复运行），静态/docs/facts/freshness通过；独立技术13项/179断言及最终11文件复核通过。R5普通输入140帧与独立原生复核通过：原灰屏路径及客栈两层可见，满血床区E不扣费。准备经World菜单售货、切磋落败至0气血及正常消费拾得金创药恢复10；床区短歇钱12→7、气血10→40，完整状态仅此两字段改变，日期/RNG不变。两个独立进程均exit0，冷读40气血/7文且存档逐字节一致。实际为856×511含边框JPEG，无连续音视频；菜单/冷读重置临时位置。World切磋鼠标尝试未响应但键盘可用，满血仍显示费用提示，门梯图形与触发位置偏移等体验限制保留；不授予成品空间、美术或人工验收。 见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a175-pr35-cleanup-20260912/DELIVERED.json)。开放PR53→52，新增0、单独关闭0；零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-41c443fc133be9f1867cd1af0a2e60785283e8fe67c9e8a3d03600a5b2081d72

来源：`19480df0b32468d1930e5b47cfcd9c0fd63e9682` `godot/labs/skeleton_lab/STATUS.md` added:23；`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main另立原PR #36校场切磋位置闸门范围，保留其一个独有提交及六文件差异；先解决新基线冲突，核对live Town/街巷/室外/严格小于58距离、隐藏/弹窗/脱树、重复与伪造输入、canonical状态和装配/保存失败边界，并核对旧World切磋入口的可达/可用展示与Main拒绝错屏的规则是否一致，再验证单份战报、HP/场次/seed/RNG及冷读档。实际步行抵达、显式输入与返回的原生证据须绑定新候选；本轮只读预检不授予运行时批准。历史PR #6及独有下游工作保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-b2e582ea3893ec7a255da6e47cb74c2531c1790ce8a5be3b089486718731728a

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/BACKLOG.md` added:3；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/BACKLOG.md` removed:3。

````text
## Current A176 — PR清理与后继范围 (2026-09-12)
````

### fragment-168f56b237fdb5216aa6d5675071880162c0f08c73b3d8a2577309985d000c81

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/BACKLOG.md` removed:17。

````text
- [ ] A175-P36 · Ready · owner root: root以实际main另立原PR #36校场切磋位置闸门范围，保留其一个独有提交及六文件差异；先解决新基线冲突，核对live Town/街巷/室外/严格小于58距离、隐藏/弹窗/脱树、重复与伪造输入、canonical状态和装配/保存失败边界，并核对旧World切磋入口的可达/可用展示与Main拒绝错屏的规则是否一致，再验证单份战报、HP/场次/seed/RNG及冷读档。实际步行抵达、显式输入与返回的原生证据须绑定新候选；本轮只读预检不授予运行时批准。历史PR #6及独有下游工作保留。
````

### fragment-f69c1ef9a516ad07590c917dd689cefdab8b034cd08b8d70cd4c7ad7c6f703cf

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/BACKLOG.md` added:17。

````text
- [x] A176-P36: A176已修订并合并原[PR #36](https://github.com/ForTe13X/Jianghu/pull/36)，真实main `db259eab5927ee32cfd8eec48b61d9be978e4007` / tree `f9b3c60d1ca0b8ce8c83e61c3507bdbf019bc215`，候选 `9914b4cb3213d9b31ecd270911ca242c7d19e9af`。保留原独有提交，九文件整合：校场切磋须live Town街巷/室外、对手严格58以内、无弹窗且可行动，显式输入一次才进入既有自动战斗；拒绝隐藏/脱树/待删除与伪造重放。World只保留对手/胜场与步行指引，旧远程切磋按钮隐藏禁用且不发意图。装配失败保持同一Town与位置；仅rival分支用同一BattleReport和既有reducer生成候选，存盘成功后才提升live并路由战报，存盘失败丢弃已计算报告、恢复原动作且不推进live HP/record/场次/seed/RNG；其他世界战斗顺序不改。JSON表示失败保持真实save.json/.1/.2与tmp；后期I/O沿核心轮转恢复，不承诺所有历史槽位名和字节回滚。全GUT2793/2793、35548断言、85脚本，编译170/170、Python382项含1skip及静态/docs/facts/freshness通过；独立11项/144断言含原失败反例、真实槽位/tmp与相邻大计数冷读对照。新候选原生验证：隔离新档普通步行抵达校场，输入前保存与NewGame字节相同；单次E进入既有自动战斗并获胜，返回Town气血120→65、场次0→1、胜1负0、next_seed仅+1，World RNG与wanted不变。独立冷Continue仍65HP/胜1负0，战后、退出前及冷读保存全字节一致；两次原生进程exit0，前后源码绑定不变。73帧原始JPEG的哈希与856×511尺寸已核验，10个关键帧经独立实际目视复核，不是1280×720像素验收或连续影音；070误名cold-world-info实际是Town江湖册角色面板，未执行World原生负向或败局路径。 见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a176-pr36-cleanup-20260912/DELIVERED.json)。开放PR52→51，新增0、单独关闭0；零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。
- [ ] A176-P38 · Ready · owner root: root以实际main核对原PR #38地图可见边界修复：保留一个独有提交及两文件变化，比较其TOP_LEFT/显式size方案与已交付A175的map minimum/END增长和27断言回归，验证校场/东界及窗口缩放的原点、可见边界与HUD。不因标题相似判重复；原#39目标暴力桥接仍依赖#38分支，须核对完整差异与消费接口后决定整合或明确替代处置。只读预检不授予运行时或关闭批准；历史PR #6保持。
````

### fragment-50720baac74a684e6876e5b73167f91d28a30f14c185b3b94e595f78481ec475

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/BACKLOG.md` added:23；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/BACKLOG.md` removed:23。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #38地图可见边界方案及下游依赖的处置，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-bc67f60acc8c9f6fb3299da911693c016ad97d58d7dad5af16f1f5db0da12986

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` added:3；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A176 校场位置闸门交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-181b9f9577c5f98b4cc1c53b55092011ab7a87aec7cf8d6e9027efc2d23045e5

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` added:5；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A176已修订并合并原[PR #36](https://github.com/ForTe13X/Jianghu/pull/36)，真实main `db259eab5927ee32cfd8eec48b61d9be978e4007` / tree `f9b3c60d1ca0b8ce8c83e61c3507bdbf019bc215`，候选 `9914b4cb3213d9b31ecd270911ca242c7d19e9af`。保留原独有提交，九文件整合：校场切磋须live Town街巷/室外、对手严格58以内、无弹窗且可行动，显式输入一次才进入既有自动战斗；拒绝隐藏/脱树/待删除与伪造重放。World只保留对手/胜场与步行指引，旧远程切磋按钮隐藏禁用且不发意图。装配失败保持同一Town与位置；仅rival分支用同一BattleReport和既有reducer生成候选，存盘成功后才提升live并路由战报，存盘失败丢弃已计算报告、恢复原动作且不推进live HP/record/场次/seed/RNG；其他世界战斗顺序不改。JSON表示失败保持真实save.json/.1/.2与tmp；后期I/O沿核心轮转恢复，不承诺所有历史槽位名和字节回滚。全GUT2793/2793、35548断言、85脚本，编译170/170、Python382项含1skip及静态/docs/facts/freshness通过；独立11项/144断言含原失败反例、真实槽位/tmp与相邻大计数冷读对照。新候选原生验证：隔离新档普通步行抵达校场，输入前保存与NewGame字节相同；单次E进入既有自动战斗并获胜，返回Town气血120→65、场次0→1、胜1负0、next_seed仅+1，World RNG与wanted不变。独立冷Continue仍65HP/胜1负0，战后、退出前及冷读保存全字节一致；两次原生进程exit0，前后源码绑定不变。73帧原始JPEG的哈希与856×511尺寸已核验，10个关键帧经独立实际目视复核，不是1280×720像素验收或连续影音；070误名cold-world-info实际是Town江湖册角色面板，未执行World原生负向或败局路径。 见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a176-pr36-cleanup-20260912/DELIVERED.json)。开放PR52→51，新增0、单独关闭0；零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A176文档输入为 `19480df0b32468d1930e5b47cfcd9c0fd63e9682` / tree `ac175919e839f1aaeee16168264bb63afe7d0661`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-1d545432f7ae4fd51ba9895b03c6256a75031da5d2212b6d8880419e9c46a0e7

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` added:9；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main核对原PR #38地图可见边界修复：保留一个独有提交及两文件变化，比较其TOP_LEFT/显式size方案与已交付A175的map minimum/END增长和27断言回归，验证校场/东界及窗口缩放的原点、可见边界与HUD。不因标题相似判重复；原#39目标暴力桥接仍依赖#38分支，须核对完整差异与消费接口后决定整合或明确替代处置。只读预检不授予运行时或关闭批准；历史PR #6保持。
````

### fragment-a69cc6cc272ff7c33fdf73bb6cb2195319fb81cf0ca7a979dd767db967e92624

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/EXEC_PLAN.md` added:12；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: A176交付后同步既有五份入口及原Draft PR #87；文档分支仍未入main。原96工作树及95项用户WIP+两份既有UID保持，新第97候选树干净；3份本轮导入生成UID经备份及引用检查后移除，旧封存不改写。首次提交在index原始哈希变化时写前停止，独立重算stage0 tree与九文件/完整差异一致后使用新回执提交；不推定变化来源或豁免未来漂移。root独占Git/源码/共享文档；方法索引新增[M15](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)，记录A175地图剔除与增长原点反例及原生复验边界。
````

### fragment-3905b3df8302680f11c428c19fcd3f071f6231c389b7b31b2f7ddaea88f72a5e

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A176原PR #36校场位置闸门及存盘后发布已合并，开放PR52→51；root下一批核对原#38可见边界方案与已交付修复及#39下游依赖，再决定整合或替代处置。工程结果不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-49377fe6d620653102d3367e296767c7c005c474207ebf1bdd13df3a16bbbfd2

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A176原PR #36校场位置闸门及存盘后发布已合并，开放PR52→51；root下一批核对原#38可见边界方案与已交付修复及#39下游依赖，再决定整合或替代处置。工程结果不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-6bc98fbe42d1e34c2b65e33afbeca389470a69e33437e883e55942ef2ae7adcc

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `godot/labs/skeleton_lab/STATUS.md` added:3；`ea818c163653edf67eb7f2f006610a9db778c98f` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A176已合并校场位置闸门与存盘后发布，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-b9bbcf65e8e8cd54426d3c1cc65922a35fa3a704678dab225b270749517243ec

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `godot/labs/skeleton_lab/STATUS.md` added:7；`ea818c163653edf67eb7f2f006610a9db778c98f` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A176已修订并合并原[PR #36](https://github.com/ForTe13X/Jianghu/pull/36)，真实main `db259eab5927ee32cfd8eec48b61d9be978e4007` / tree `f9b3c60d1ca0b8ce8c83e61c3507bdbf019bc215`，候选 `9914b4cb3213d9b31ecd270911ca242c7d19e9af`。保留原独有提交，九文件整合：校场切磋须live Town街巷/室外、对手严格58以内、无弹窗且可行动，显式输入一次才进入既有自动战斗；拒绝隐藏/脱树/待删除与伪造重放。World只保留对手/胜场与步行指引，旧远程切磋按钮隐藏禁用且不发意图。装配失败保持同一Town与位置；仅rival分支用同一BattleReport和既有reducer生成候选，存盘成功后才提升live并路由战报，存盘失败丢弃已计算报告、恢复原动作且不推进live HP/record/场次/seed/RNG；其他世界战斗顺序不改。JSON表示失败保持真实save.json/.1/.2与tmp；后期I/O沿核心轮转恢复，不承诺所有历史槽位名和字节回滚。全GUT2793/2793、35548断言、85脚本，编译170/170、Python382项含1skip及静态/docs/facts/freshness通过；独立11项/144断言含原失败反例、真实槽位/tmp与相邻大计数冷读对照。新候选原生验证：隔离新档普通步行抵达校场，输入前保存与NewGame字节相同；单次E进入既有自动战斗并获胜，返回Town气血120→65、场次0→1、胜1负0、next_seed仅+1，World RNG与wanted不变。独立冷Continue仍65HP/胜1负0，战后、退出前及冷读保存全字节一致；两次原生进程exit0，前后源码绑定不变。73帧原始JPEG的哈希与856×511尺寸已核验，10个关键帧经独立实际目视复核，不是1280×720像素验收或连续影音；070误名cold-world-info实际是Town江湖册角色面板，未执行World原生负向或败局路径。 见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a176-pr36-cleanup-20260912/DELIVERED.json)。开放PR52→51，新增0、单独关闭0；零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-e66a1253e9c2b6dfd2acfbd3d600d3abd1ef3091948e107d7143075de2099d3d

来源：`fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` `godot/labs/skeleton_lab/STATUS.md` added:23；`ea818c163653edf67eb7f2f006610a9db778c98f` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main核对原PR #38地图可见边界修复：保留一个独有提交及两文件变化，比较其TOP_LEFT/显式size方案与已交付A175的map minimum/END增长和27断言回归，验证校场/东界及窗口缩放的原点、可见边界与HUD。不因标题相似判重复；原#39目标暴力桥接仍依赖#38分支，须核对完整差异与消费接口后决定整合或明确替代处置。只读预检不授予运行时或关闭批准；历史PR #6保持。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-f87b2d8e7e2a0678a9e2d3c8aeffcf5efceaaaddc90c80f91519f30d7f0c4f84

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/BACKLOG.md` added:3；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/BACKLOG.md` removed:3。

````text
## Current A177 — PR清理与后继范围 (2026-09-12)
````

### fragment-e3ab2d99c8dc14ab221704ddbdc804306394b8f9bb11e54b295fcf6d06bcff9c

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/BACKLOG.md` removed:18。

````text
- [ ] A176-P38 · Ready · owner root: root以实际main核对原PR #38地图可见边界修复：保留一个独有提交及两文件变化，比较其TOP_LEFT/显式size方案与已交付A175的map minimum/END增长和27断言回归，验证校场/东界及窗口缩放的原点、可见边界与HUD。不因标题相似判重复；原#39目标暴力桥接仍依赖#38分支，须核对完整差异与消费接口后决定整合或明确替代处置。只读预检不授予运行时或关闭批准；历史PR #6保持。
````

### fragment-43ec784cd1b44edfcbb6cfae7ea20e5b2edb6f3e4d5369d955c692ea46634d48

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/BACKLOG.md` added:18。

````text
- [x] A177-P38: A177已修订并合并原[PR #38](https://github.com/ForTe13X/Jianghu/pull/38)，真实main `defd15424ed67e938db23b545fb142df2f283578` / tree `d8dbe29ad25b1f92afa96be38407a8dee5d0d7cf`，候选 `fc257bf4c8e34ac6242adf6773df1615be0364d7`。保留原独有提交历史及六断言地图边界回归；原测试在节点附着后过早读取minimum布局，补一帧等待后与既有27条检查通过，去除地图minimum/END的变异仍分别失败4条/5条。原TOP_LEFT/显式size方案也是可行替代，不称有害；运行时保留A175实现。最终仅Town测试、skeleton STATUS及EXEC_PLAN三文件变化，其余1349路径模式/blob与输入main逐项一致，全部运行时/场景/素材/data/schema/save/RNG未改。主线中过期A173当前派发已标为历史，A176已交付状态已纠正。全GUT2794/2794、35554断言、85脚本，编译170/170、Python382项含1skip及静态/docs/facts/freshness通过；独立最终2项/33断言和三文件复核通过，原始红例与警告保留。没有新增原生/GPU/视觉或Human Acceptance，旧A176原生结果仍属历史范围。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a177-pr38-cleanup-20260912/DELIVERED.json)。开放PR51→50，新增0、单独关闭0；零托管checks不称CI PASS。PR39预合并两处冲突、功能未采用；美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。
- [ ] A177-P39 · Ready · owner root: root以实际main另审原PR #39的七文件校场定向干扰交易，先解决STATUS和Main测试两处冲突，保留所有独有提交及下游依赖。原提案只覆盖rival，明确排除了普通居民，尚未满足用户要求的普通街头NPC同一交互→自动战斗→恰一次见证罪行链；先对齐消费者/契约及普通NPC范围，再实施和验证，不把原提案称为完整桥接。重点核live隐藏/弹窗/错目标、重复与篡改plan/report、单份战报及罪行身份、JSON大整数和晚期保存恢复、wanted/热度/六扇门后果，锁定新候选后取得实际原生与冷读证据。预检冲突tree不授予运行时或关闭批准；历史PR #6保留。
````

### fragment-13e3e6080889b40de922938062cd91134364bc00b30566fe5a532cc58a2592d9

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/BACKLOG.md` added:24；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/BACKLOG.md` removed:24。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #39校场干扰交易与普通NPC契约差距及自身验收，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-e5e41db996f18b81dc2765999ac139a022a272ea2d5dfa7092f5cba9df5bff32

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` added:3；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A177 地图边界回归交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-e05c99c3262644e4ae1d956375d92fd031816c0e64aef622456cf031035b5542

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` added:5；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A177已修订并合并原[PR #38](https://github.com/ForTe13X/Jianghu/pull/38)，真实main `defd15424ed67e938db23b545fb142df2f283578` / tree `d8dbe29ad25b1f92afa96be38407a8dee5d0d7cf`，候选 `fc257bf4c8e34ac6242adf6773df1615be0364d7`。保留原独有提交历史及六断言地图边界回归；原测试在节点附着后过早读取minimum布局，补一帧等待后与既有27条检查通过，去除地图minimum/END的变异仍分别失败4条/5条。原TOP_LEFT/显式size方案也是可行替代，不称有害；运行时保留A175实现。最终仅Town测试、skeleton STATUS及EXEC_PLAN三文件变化，其余1349路径模式/blob与输入main逐项一致，全部运行时/场景/素材/data/schema/save/RNG未改。主线中过期A173当前派发已标为历史，A176已交付状态已纠正。全GUT2794/2794、35554断言、85脚本，编译170/170、Python382项含1skip及静态/docs/facts/freshness通过；独立最终2项/33断言和三文件复核通过，原始红例与警告保留。没有新增原生/GPU/视觉或Human Acceptance，旧A176原生结果仍属历史范围。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a177-pr38-cleanup-20260912/DELIVERED.json)。开放PR51→50，新增0、单独关闭0；零托管checks不称CI PASS。PR39预合并两处冲突、功能未采用；美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A177文档输入为 `fc6ad888d1195f1281aa07ab6bff6ea1e4cf1d65` / tree `ff5a3143066f46580d16e709e016eac779e90157`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-9597d99cd608d497a5d07265bdd7090dbf5f3da28bc0de6464ec743c5fddfe00

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` added:9；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main另审原PR #39的七文件校场定向干扰交易，先解决STATUS和Main测试两处冲突，保留所有独有提交及下游依赖。原提案只覆盖rival，明确排除了普通居民，尚未满足用户要求的普通街头NPC同一交互→自动战斗→恰一次见证罪行链；先对齐消费者/契约及普通NPC范围，再实施和验证，不把原提案称为完整桥接。重点核live隐藏/弹窗/错目标、重复与篡改plan/report、单份战报及罪行身份、JSON大整数和晚期保存恢复、wanted/热度/六扇门后果，锁定新候选后取得实际原生与冷读证据。预检冲突tree不授予运行时或关闭批准；历史PR #6保留。
````

### fragment-0536c4a0c2a142debffd037faf005993e469e0c95d5b87ad2cd3be11ec4968a9

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/EXEC_PLAN.md` added:12；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原97工作树、95项用户WIP及两份旧UID与全部旧对象保留；新增第98候选树干净，仅三路径整合。测试/import在本轮outputs隔离副本完成，未在候选树生成或删除UID。已纠正main中旧A173当前capsule并保留其历史正文；本处同步既有五入口及原Draft PR87，不另建状态PR。方法索引[M15](D:/Documents/Dev/Jianghu-outputs/jianghu-methodologies/METHODS.md)增补minimum延迟布局与反例，旧封包不动；root独占Git/源码/共享文档。
````

### fragment-33fc8077f1f758c3665e68d042a404f8e7c39559638cde547512703104911978

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A177原PR #38地图边界回归与当前入口纠偏已合并，运行时未改，开放PR51→50；root下一批核对原#39校场干扰交易及其与普通NPC要求的差距，再对齐契约和验收。测试/文档结果不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-0a351f61cec41b4518202ede1a71b44339658c204a91a04ea9be3042a323e6a5

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A177原PR #38地图边界回归与当前入口纠偏已合并，运行时未改，开放PR51→50；root下一批核对原#39校场干扰交易及其与普通NPC要求的差距，再对齐契约和验收。测试/文档结果不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-5a4770610dd03638a47417a3df56b0f97fec6668811e2d9c747a947d0f7e7af5

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `godot/labs/skeleton_lab/STATUS.md` added:3；`a783365d94fe6db189376027bc26b1f7cc205c1b` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A177已合并地图边界回归与当前入口纠偏，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-8edc4a8abb1a1939e6ca53bcac377d0f2ca9b9f433066a390c79306370978542

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `godot/labs/skeleton_lab/STATUS.md` added:7；`a783365d94fe6db189376027bc26b1f7cc205c1b` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A177已修订并合并原[PR #38](https://github.com/ForTe13X/Jianghu/pull/38)，真实main `defd15424ed67e938db23b545fb142df2f283578` / tree `d8dbe29ad25b1f92afa96be38407a8dee5d0d7cf`，候选 `fc257bf4c8e34ac6242adf6773df1615be0364d7`。保留原独有提交历史及六断言地图边界回归；原测试在节点附着后过早读取minimum布局，补一帧等待后与既有27条检查通过，去除地图minimum/END的变异仍分别失败4条/5条。原TOP_LEFT/显式size方案也是可行替代，不称有害；运行时保留A175实现。最终仅Town测试、skeleton STATUS及EXEC_PLAN三文件变化，其余1349路径模式/blob与输入main逐项一致，全部运行时/场景/素材/data/schema/save/RNG未改。主线中过期A173当前派发已标为历史，A176已交付状态已纠正。全GUT2794/2794、35554断言、85脚本，编译170/170、Python382项含1skip及静态/docs/facts/freshness通过；独立最终2项/33断言和三文件复核通过，原始红例与警告保留。没有新增原生/GPU/视觉或Human Acceptance，旧A176原生结果仍属历史范围。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a177-pr38-cleanup-20260912/DELIVERED.json)。开放PR51→50，新增0、单独关闭0；零托管checks不称CI PASS。PR39预合并两处冲突、功能未采用；美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN保持。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-6bca789e92111766a06fdf9913febc42b39ece829323ca4b01e246b4d94805b3

来源：`ea818c163653edf67eb7f2f006610a9db778c98f` `godot/labs/skeleton_lab/STATUS.md` added:23；`a783365d94fe6db189376027bc26b1f7cc205c1b` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main另审原PR #39的七文件校场定向干扰交易，先解决STATUS和Main测试两处冲突，保留所有独有提交及下游依赖。原提案只覆盖rival，明确排除了普通居民，尚未满足用户要求的普通街头NPC同一交互→自动战斗→恰一次见证罪行链；先对齐消费者/契约及普通NPC范围，再实施和验证，不把原提案称为完整桥接。重点核live隐藏/弹窗/错目标、重复与篡改plan/report、单份战报及罪行身份、JSON大整数和晚期保存恢复、wanted/热度/六扇门后果，锁定新候选后取得实际原生与冷读证据。预检冲突tree不授予运行时或关闭批准；历史PR #6保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-f844ee234cf8c5d1d482e7e5367355922d71468c6dbfa5b82bb8e52e9510a83f

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/BACKLOG.md` added:3；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/BACKLOG.md` removed:3。

````text
## Current A178 — PR清理与后继范围 (2026-09-12)
````

### fragment-7323569a82d43d54e1412a24bc62559b8dd996741be3ed41f4cec198322c94e6

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/BACKLOG.md` removed:19。

````text
- [ ] A177-P39 · Ready · owner root: root以实际main另审原PR #39的七文件校场定向干扰交易，先解决STATUS和Main测试两处冲突，保留所有独有提交及下游依赖。原提案只覆盖rival，明确排除了普通居民，尚未满足用户要求的普通街头NPC同一交互→自动战斗→恰一次见证罪行链；先对齐消费者/契约及普通NPC范围，再实施和验证，不把原提案称为完整桥接。重点核live隐藏/弹窗/错目标、重复与篡改plan/report、单份战报及罪行身份、JSON大整数和晚期保存恢复、wanted/热度/六扇门后果，锁定新候选后取得实际原生与冷读证据。预检冲突tree不授予运行时或关闭批准；历史PR #6保留。
````

### fragment-1f9cf8149d566f6255c9f596aa15faa73e46bdebbb4ece1290b9725bd16e156e

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/BACKLOG.md` added:19。

````text
- [x] A178-P89: A178必要契约[PR #89](https://github.com/ForTe13X/Jianghu/pull/89)已合并，实际main `422152b14fe14080f349bebdb06c52b05c99aa85` / tree `3c5fc8e1f0a28625624d71d666287cb497f076de`，单父候选 `67577820121f94e1f5e231cf8e6854531d5b4fca`。从原PR40自身delta提取ADR-0016、combat/skeleton CONTRACT和README，另同步双方STATUS与main EXEC_PLAN，共七文档；其余1346路径mode/blob完全等于输入main。明确空间自动战盘和普通居民同一interaction→battle→恰一次见证crime的前置权威，纠正rival暴力已实现、晚期保存失败全槽原位回滚及cover_acquire漏列。合同已锁定，runtime仍未激活；原PR39/40/41/42的head/base与独有历史保留，不因提取文档视为采用或关闭。独立七文档REFUTE、GitQA及静态/docs/facts/freshness通过；本轮无代码/测试/data/schema/素材改动，未重跑GUT或原生，不称旧结果为新证据。历史prototype仅参照，不采用像素。新增并合并1个必要契约PR，开放PR50→50，单独关闭0；codex与codex-automation标签不存在，使用已有documentation，零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a178-pr39-cleanup-20260912/DELIVERED.json)。
- [ ] A178-P41 · Ready · owner root: root以实际main重新审原PR #41的27路径空间战盘自身delta与PR39前置引用。Main增量仍调用未集成的targeted disturb函数，不能直接应用后声称独立生产入口可用；先划定producer/replay可独立验收范围与普通居民消费者接桥顺序，再决定必要整合。重点核对v2 arena/SkillDef与v3 report同棒激活、legacy隔离、完整planned path/单edge执行、对边部署、cover_acquire与active ledger、contact/cue、producer验真与renderer不重模拟、溢出及state/RNG拒绝门。后继PR42必须覆盖一个非rival普通居民的live interaction→同一自动BattleReport→恰一次见证crime、wanted/热度/六扇门后果与保存失败/重放/冷读；rival-only不满足该需求。原PR39/40/41/42历史及head/base保留，当前无运行时批准；历史PR6保留。
````

### fragment-1fa0f96f60e8b8ff315996e4ea7e828dc0ad6c65683b9f7c5f765b5106a44b89

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/BACKLOG.md` added:25；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/BACKLOG.md` removed:25。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #41空间producer/replay与未集成PR39引用的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-5dd6e5470fe1f7cd56206e22b8ac6d4803a5ea7e0bfcd2a3c26fa5ff713ef6e0

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` added:3；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A178 空间与普通居民契约前置交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-43dbd2c5fd9bed81b2525069ec8768a213e37ff5f8072a1461f06da94e833b84

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` added:5；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A178必要契约[PR #89](https://github.com/ForTe13X/Jianghu/pull/89)已合并，实际main `422152b14fe14080f349bebdb06c52b05c99aa85` / tree `3c5fc8e1f0a28625624d71d666287cb497f076de`，单父候选 `67577820121f94e1f5e231cf8e6854531d5b4fca`。从原PR40自身delta提取ADR-0016、combat/skeleton CONTRACT和README，另同步双方STATUS与main EXEC_PLAN，共七文档；其余1346路径mode/blob完全等于输入main。明确空间自动战盘和普通居民同一interaction→battle→恰一次见证crime的前置权威，纠正rival暴力已实现、晚期保存失败全槽原位回滚及cover_acquire漏列。合同已锁定，runtime仍未激活；原PR39/40/41/42的head/base与独有历史保留，不因提取文档视为采用或关闭。独立七文档REFUTE、GitQA及静态/docs/facts/freshness通过；本轮无代码/测试/data/schema/素材改动，未重跑GUT或原生，不称旧结果为新证据。历史prototype仅参照，不采用像素。新增并合并1个必要契约PR，开放PR50→50，单独关闭0；codex与codex-automation标签不存在，使用已有documentation，零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a178-pr39-cleanup-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A178文档输入为 `ea818c163653edf67eb7f2f006610a9db778c98f` / tree `488e2d9060a5d887fcc8d629af015016c25729a9`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-4c2d13d3b8e58b04b0c1e3dc228a44a2dd9bb400c06ffce573623f5675f74a80

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` added:9；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main重新审原PR #41的27路径空间战盘自身delta与PR39前置引用。Main增量仍调用未集成的targeted disturb函数，不能直接应用后声称独立生产入口可用；先划定producer/replay可独立验收范围与普通居民消费者接桥顺序，再决定必要整合。重点核对v2 arena/SkillDef与v3 report同棒激活、legacy隔离、完整planned path/单edge执行、对边部署、cover_acquire与active ledger、contact/cue、producer验真与renderer不重模拟、溢出及state/RNG拒绝门。后继PR42必须覆盖一个非rival普通居民的live interaction→同一自动BattleReport→恰一次见证crime、wanted/热度/六扇门后果与保存失败/重放/冷读；rival-only不满足该需求。原PR39/40/41/42历史及head/base保留，当前无运行时批准；历史PR6保留。
````

### fragment-0cbacdf784aa65e26545cf47ef17f97c874f6f9c0d3df4be522b91c9dfe72b84

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/EXEC_PLAN.md` added:12；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原98工作树、95项用户WIP及两份旧UID与全部旧对象保留，新增第99候选树；只在必要契约七文档与原PR87五入口范围写入。没有删除分支、工作树或旧封包，root独占共享写入。方法索引本轮无新增，沿用现有保全与证据边界；不为方法计数重复造条目。
````

### fragment-fd7b005569f3b9d531f35d80d6f91cf22f16901439e21724d170265d9156d5d7

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A178必要契约PR #89已合并，运行时未改，开放PR50→50；root下一批先审原#41空间producer/replay及未集成#39引用，再接#42普通居民同链。原#39/40/41/42均未采用或关闭；文档不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-849b3c49219a154e1b0106c774702eb7a41e695c2835fe6838cdce6d910abe3c

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A178必要契约PR #89已合并，运行时未改，开放PR50→50；root下一批先审原#41空间producer/replay及未集成#39引用，再接#42普通居民同链。原#39/40/41/42均未采用或关闭；文档不提升美术、完整生活循环或人工验收。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-c7cc9b05451261d3bf25c991595ea14d8564c138a8e7e639e3fcb1cba6a16ed8

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `godot/labs/skeleton_lab/STATUS.md` added:3；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A178已合并空间战盘与普通居民必要契约前置，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-21e441dc8f4574d978c7b4b71b1d344fcaefc72e5d2f30aa02a496d91b3a2929

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `godot/labs/skeleton_lab/STATUS.md` added:7；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A178必要契约[PR #89](https://github.com/ForTe13X/Jianghu/pull/89)已合并，实际main `422152b14fe14080f349bebdb06c52b05c99aa85` / tree `3c5fc8e1f0a28625624d71d666287cb497f076de`，单父候选 `67577820121f94e1f5e231cf8e6854531d5b4fca`。从原PR40自身delta提取ADR-0016、combat/skeleton CONTRACT和README，另同步双方STATUS与main EXEC_PLAN，共七文档；其余1346路径mode/blob完全等于输入main。明确空间自动战盘和普通居民同一interaction→battle→恰一次见证crime的前置权威，纠正rival暴力已实现、晚期保存失败全槽原位回滚及cover_acquire漏列。合同已锁定，runtime仍未激活；原PR39/40/41/42的head/base与独有历史保留，不因提取文档视为采用或关闭。独立七文档REFUTE、GitQA及静态/docs/facts/freshness通过；本轮无代码/测试/data/schema/素材改动，未重跑GUT或原生，不称旧结果为新证据。历史prototype仅参照，不采用像素。新增并合并1个必要契约PR，开放PR50→50，单独关闭0；codex与codex-automation标签不存在，使用已有documentation，零托管checks不称CI PASS。美术A165 HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a178-pr39-cleanup-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-ed14e8b3fb47fcdea8a4554b76aa40606fdc7f7929983c56b41269d1977fd967

来源：`a783365d94fe6db189376027bc26b1f7cc205c1b` `godot/labs/skeleton_lab/STATUS.md` added:23；`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main重新审原PR #41的27路径空间战盘自身delta与PR39前置引用。Main增量仍调用未集成的targeted disturb函数，不能直接应用后声称独立生产入口可用；先划定producer/replay可独立验收范围与普通居民消费者接桥顺序，再决定必要整合。重点核对v2 arena/SkillDef与v3 report同棒激活、legacy隔离、完整planned path/单edge执行、对边部署、cover_acquire与active ledger、contact/cue、producer验真与renderer不重模拟、溢出及state/RNG拒绝门。后继PR42必须覆盖一个非rival普通居民的live interaction→同一自动BattleReport→恰一次见证crime、wanted/热度/六扇门后果与保存失败/重放/冷读；rival-only不满足该需求。原PR39/40/41/42历史及head/base保留，当前无运行时批准；历史PR6保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-10452368e83c26cb8ef57c57fe4bc9c6641b682da349ce4159cab6f0d91f1f9d

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/BACKLOG.md` added:3；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/BACKLOG.md` removed:3。

````text
## Current A179 — PR清理与后继范围 (2026-09-12)
````

### fragment-fc3778c3f6971aed9b558fe57f0cc3e9128be5922b7015f4d30d5f7f5b0a6676

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/BACKLOG.md` removed:20。

````text
- [ ] A178-P41 · Ready · owner root: root以实际main重新审原PR #41的27路径空间战盘自身delta与PR39前置引用。Main增量仍调用未集成的targeted disturb函数，不能直接应用后声称独立生产入口可用；先划定producer/replay可独立验收范围与普通居民消费者接桥顺序，再决定必要整合。重点核对v2 arena/SkillDef与v3 report同棒激活、legacy隔离、完整planned path/单edge执行、对边部署、cover_acquire与active ledger、contact/cue、producer验真与renderer不重模拟、溢出及state/RNG拒绝门。后继PR42必须覆盖一个非rival普通居民的live interaction→同一自动BattleReport→恰一次见证crime、wanted/热度/六扇门后果与保存失败/重放/冷读；rival-only不满足该需求。原PR39/40/41/42历史及head/base保留，当前无运行时批准；历史PR6保留。
````

### fragment-46930f95070f3529afd4eacf9cd5ef593c06d2dc533b1cd191cde0d59f284965

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/BACKLOG.md` added:20。

````text
- [x] A179-P42: A179原[PR #42](https://github.com/ForTe13X/Jianghu/pull/42)已合并，实际main `72a3d20d2eb6ee6ad45f185280b777d0a8e28a6f` / tree `9d27228cc7d4a64aa780a57b943204da74441fd2`，候选 `df7dc70a589edb0187778bccdd2879ae8a038a5e` 保留输入main与原PR42双父历史。v2 arena/skill、v3自动空间战盘与纯回放，以及阿禾／东茶棚一层的普通居民两阶段暴力→同一战报→恰一次见证crime和保存已整合；保留自愿校场无罪与legacy遭遇。41路径变化，范围外1318个mode/blob不变；补齐生命周期、R10全局cue/全波次技能、路径/障碍int64和伤亡/起点HP语义闭合。全GUT2860项/38324断言、171脚本编译、Python387项含1跳过及全部适用静态/docs/facts/freshness通过；独立技术11项/85断言通过。原生普通新开局→阿禾两次确认→同一空间战报→单份犯罪记录→保存及冷读功能链经独立复核通过；84张856×511原始窗口JPEG仅证明已采样状态，窗口chrome包含其中、客户区尺寸未测，未做640对照。标题裁切未解决且中间路径/contact/cue动画采样缺失，完整视觉验收false，首次导入13条诊断保留。 原39/40/41逐项内容采用与状态处置：原39七路径、40四文档、41二十七路径逐项内容/命名测试采用已在实际交付tree核验；三者仍OPEN时分别正常关闭，未发生间接合并，保留原head/base分支和历史。新增PR0，开放PR50→46；不以祖先关系替代验收，不删除原分支、工作树或旧对象。直接下游原43仍需按实际main重审四处冲突及自身消费者。零托管checks不称CI PASS；prototype仅参照，A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a179-spatial-resident-integration-20260912/DELIVERED.json)。
- [ ] A179-P43 · Ready · owner root: root以实际main重审原PR #43自身移动/屋顶消费者，原head6220483保留；实际base为已交付PR42候选df7dc70，自身merge-base仍f082b64。先解决EXEC_PLAN、skeleton CONTRACT/STATUS与Town四处冲突，保留本批live locality、普通居民同链与保存/回放拒绝门，再验accepted-vector朝向/帧推进、门楼层转移和单楼屋顶隔离。当前只完成自身delta与冲突审计，未采用PR43、未授予运行时或视觉验收。战盘标题裁切需修复，连续路径/contact/cue动画需重新取得足够采样；本批84帧不能补证这段缺口。A165美术HOLD、源采用false、完整生活循环及Human Acceptance NOT_RUN，历史PR6与原分支/工作树全部保留。
````

### fragment-05c04ff9b2aef790a868604c9c710e66c24eeabb0149ec9dc712798f3f5e5291

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/BACKLOG.md` added:26；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/BACKLOG.md` removed:26。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #43自身移动消费者与实际main冲突的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-a1045a3fa63f49272be060685ba983c15bf45fea9debe8a6f121fa8f6fb56d37

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` added:3；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A179 空间战盘与首名居民交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-cd754d57a7389acc77fa5f2aa475f9d36ccb7283e9764b560c9754769c07fff6

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` added:5；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A179原[PR #42](https://github.com/ForTe13X/Jianghu/pull/42)已合并，实际main `72a3d20d2eb6ee6ad45f185280b777d0a8e28a6f` / tree `9d27228cc7d4a64aa780a57b943204da74441fd2`，候选 `df7dc70a589edb0187778bccdd2879ae8a038a5e` 保留输入main与原PR42双父历史。v2 arena/skill、v3自动空间战盘与纯回放，以及阿禾／东茶棚一层的普通居民两阶段暴力→同一战报→恰一次见证crime和保存已整合；保留自愿校场无罪与legacy遭遇。41路径变化，范围外1318个mode/blob不变；补齐生命周期、R10全局cue/全波次技能、路径/障碍int64和伤亡/起点HP语义闭合。全GUT2860项/38324断言、171脚本编译、Python387项含1跳过及全部适用静态/docs/facts/freshness通过；独立技术11项/85断言通过。原生普通新开局→阿禾两次确认→同一空间战报→单份犯罪记录→保存及冷读功能链经独立复核通过；84张856×511原始窗口JPEG仅证明已采样状态，窗口chrome包含其中、客户区尺寸未测，未做640对照。标题裁切未解决且中间路径/contact/cue动画采样缺失，完整视觉验收false，首次导入13条诊断保留。 原39/40/41逐项内容采用与状态处置：原39七路径、40四文档、41二十七路径逐项内容/命名测试采用已在实际交付tree核验；三者仍OPEN时分别正常关闭，未发生间接合并，保留原head/base分支和历史。新增PR0，开放PR50→46；不以祖先关系替代验收，不删除原分支、工作树或旧对象。直接下游原43仍需按实际main重审四处冲突及自身消费者。零托管checks不称CI PASS；prototype仅参照，A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a179-spatial-resident-integration-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A179文档输入为 `a783365d94fe6db189376027bc26b1f7cc205c1b` / tree `caa023797eec102246676d5d88def12ab1e4bcaf`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-2ec75bfca067116b2fee43b90fd79f768c30e8575cc5623236d3d63929fec481

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` added:9；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main重审原PR #43自身移动/屋顶消费者，原head6220483保留；实际base为已交付PR42候选df7dc70，自身merge-base仍f082b64。先解决EXEC_PLAN、skeleton CONTRACT/STATUS与Town四处冲突，保留本批live locality、普通居民同链与保存/回放拒绝门，再验accepted-vector朝向/帧推进、门楼层转移和单楼屋顶隔离。当前只完成自身delta与冲突审计，未采用PR43、未授予运行时或视觉验收。战盘标题裁切需修复，连续路径/contact/cue动画需重新取得足够采样；本批84帧不能补证这段缺口。A165美术HOLD、源采用false、完整生活循环及Human Acceptance NOT_RUN，历史PR6与原分支/工作树全部保留。
````

### fragment-46b372c0cf02fa9e4eba267c508e9f2bf5c980a3c0495d923365b42293553ed2

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/EXEC_PLAN.md` added:12；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原99工作树、95份用户WIP与两份旧UID及全部旧对象保留，新增第100候选树；root独占共享源码/Git/五入口写入。未删除原分支、工作树或旧封包。方法索引M03/M13/M11新增三项实证补充：契约闭合、溢出拒绝传播、归档与精确Git字节。
````

### fragment-a77c15d477cc7197392f5e6034f6ed9c6826a2b2543cb9d80dd6526e20eb5b0a

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A179原PR #42已整合空间自动战盘与阿禾普通居民同链并合并，开放PR50→46；root下一批重审原#43自身移动消费者与四处冲突。原生功能链已核验，但战盘标题裁切及中间路径/contact/cue动画缺乏采样仍未解决；技术与原生证据不提升完整视觉、美术、完整生活循环或人工验收，A165仍HOLD。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-61fb32b47e33e163bfa84836b8968c2ce1eaad5caef7723f2f0d14b79ee2ecb1

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`fafa91c797d68396e657012a71e4683da8769bb7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A179原PR #42已整合空间自动战盘与阿禾普通居民同链并合并，开放PR50→46；root下一批重审原#43自身移动消费者与四处冲突。原生功能链已核验，但战盘标题裁切及中间路径/contact/cue动画缺乏采样仍未解决；技术与原生证据不提升完整视觉、美术、完整生活循环或人工验收，A165仍HOLD。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-9e747c7bd252b4534a7bde55ff10babdd5252df6ad10fae405cae6cb521441c1

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `godot/labs/skeleton_lab/STATUS.md` added:3；`fafa91c797d68396e657012a71e4683da8769bb7` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A179已合并空间战盘与阿禾普通居民同链，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-baca7366e1ab417c25fde7672dec1d4e647ebe888c94f2544b7daa3c61df038f

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `godot/labs/skeleton_lab/STATUS.md` added:7；`fafa91c797d68396e657012a71e4683da8769bb7` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A179原[PR #42](https://github.com/ForTe13X/Jianghu/pull/42)已合并，实际main `72a3d20d2eb6ee6ad45f185280b777d0a8e28a6f` / tree `9d27228cc7d4a64aa780a57b943204da74441fd2`，候选 `df7dc70a589edb0187778bccdd2879ae8a038a5e` 保留输入main与原PR42双父历史。v2 arena/skill、v3自动空间战盘与纯回放，以及阿禾／东茶棚一层的普通居民两阶段暴力→同一战报→恰一次见证crime和保存已整合；保留自愿校场无罪与legacy遭遇。41路径变化，范围外1318个mode/blob不变；补齐生命周期、R10全局cue/全波次技能、路径/障碍int64和伤亡/起点HP语义闭合。全GUT2860项/38324断言、171脚本编译、Python387项含1跳过及全部适用静态/docs/facts/freshness通过；独立技术11项/85断言通过。原生普通新开局→阿禾两次确认→同一空间战报→单份犯罪记录→保存及冷读功能链经独立复核通过；84张856×511原始窗口JPEG仅证明已采样状态，窗口chrome包含其中、客户区尺寸未测，未做640对照。标题裁切未解决且中间路径/contact/cue动画采样缺失，完整视觉验收false，首次导入13条诊断保留。 原39/40/41逐项内容采用与状态处置：原39七路径、40四文档、41二十七路径逐项内容/命名测试采用已在实际交付tree核验；三者仍OPEN时分别正常关闭，未发生间接合并，保留原head/base分支和历史。新增PR0，开放PR50→46；不以祖先关系替代验收，不删除原分支、工作树或旧对象。直接下游原43仍需按实际main重审四处冲突及自身消费者。零托管checks不称CI PASS；prototype仅参照，A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a179-spatial-resident-integration-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-936928678bdb5fd669175b2df34ad059bc14c98442f2c6bf9ffc862aba0e2d46

来源：`370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` `godot/labs/skeleton_lab/STATUS.md` added:23；`fafa91c797d68396e657012a71e4683da8769bb7` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main重审原PR #43自身移动/屋顶消费者，原head6220483保留；实际base为已交付PR42候选df7dc70，自身merge-base仍f082b64。先解决EXEC_PLAN、skeleton CONTRACT/STATUS与Town四处冲突，保留本批live locality、普通居民同链与保存/回放拒绝门，再验accepted-vector朝向/帧推进、门楼层转移和单楼屋顶隔离。当前只完成自身delta与冲突审计，未采用PR43、未授予运行时或视觉验收。战盘标题裁切需修复，连续路径/contact/cue动画需重新取得足够采样；本批84帧不能补证这段缺口。A165美术HOLD、源采用false、完整生活循环及Human Acceptance NOT_RUN，历史PR6与原分支/工作树全部保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-cd4806f9bb742164f003a9ec387830b8a8d9ed675dcc74c3a3c48c53bb77d640

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/BACKLOG.md` added:3；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/BACKLOG.md` removed:3。

````text
## Current A180 — PR清理与后继范围 (2026-09-12)
````

### fragment-a231f234f5db8565b7fa559205bbff8c20d3411229d43264a3510a91e304cb40

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/BACKLOG.md` removed:21。

````text
- [ ] A179-P43 · Ready · owner root: root以实际main重审原PR #43自身移动/屋顶消费者，原head6220483保留；实际base为已交付PR42候选df7dc70，自身merge-base仍f082b64。先解决EXEC_PLAN、skeleton CONTRACT/STATUS与Town四处冲突，保留本批live locality、普通居民同链与保存/回放拒绝门，再验accepted-vector朝向/帧推进、门楼层转移和单楼屋顶隔离。当前只完成自身delta与冲突审计，未采用PR43、未授予运行时或视觉验收。战盘标题裁切需修复，连续路径/contact/cue动画需重新取得足够采样；本批84帧不能补证这段缺口。A165美术HOLD、源采用false、完整生活循环及Human Acceptance NOT_RUN，历史PR6与原分支/工作树全部保留。
````

### fragment-b07a9eefec061dc502bbe5cdc665ea6fa419c72444489c241cdfdcbc21fe0c51

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/BACKLOG.md` added:21。

````text
- [x] A180-P43: A180原[PR #43](https://github.com/ForTe13X/Jianghu/pull/43)已合并，实际main `27bec246eee862d9c47841205495bbd1add11894` / tree `c44f2f640bb0fb0663c2c944132fd78bc7efad86`，候选 `b0bca769c4e1d20f71d766efa375f0de30e49f2c` 保留输入main与原PR43双父历史。六栋默认屋顶、合法门/楼梯的单楼切层及accepted-vector方向/步帧已整合；修复E/按钮与楼梯保留错误朝向，零位移保留朝向且扫掠门仅累计一步帧。保留A179实时locality/阿禾同链、像素转换前边界和DDA防护；未改canonical/reducer/RNG/save/战斗规则，未采用PR44交易界面。6路径变化，范围外1354个mode/blob不变。全GUT2874/44203断言/87脚本、172编译、Python387总计1跳过及适用静态/docs/facts/freshness通过，独立4项40断言通过；原43绿测遗漏与原红例保留。独立原生有限功能审查通过；117张原始JPEG记录普通方向输入、墙体拒绝、云裳E入门/按钮上楼/E下楼/自动穿门退出、客栈按钮入门/E上楼/按钮下楼，以及室内保存退出后冷Continue回街巷室外入口。六份7646字节存档完全一致，两进程EXIT0且无窗口，1360源mode/blob及237生成文件有清单。图像为7张429×271与110张1280×720，均含窗口边框；请求640×360后通过普通窗口最大化改善可读性，不是640客户端证明。仅确认实际入镜屋顶：回春药店邻屋顶、客栈外屋顶与局部驿站，云裳切层可见；不宣称六栋完整屋顶全景，未执行客栈门退出。离散截图不证明连续步帧。客栈绘制楼梯与真实交互点不一致且面板遮人、WASD提示重复是待修表现/空间引导缺陷，不授予完整视觉验收。首次空缓存导入13条资源错误保留，导入EXIT0；两次native运行无错误警告。 新增PR0、实际合并43、单独关闭0，开放PR46→45；补齐已关闭原39–41正文中的逐项采用说明，保留完整历史正文，未再次关闭；直接原44自身3提交8路径仍须按新main核验，三处冲突尚未解决。零托管checks不称CI PASS；客栈楼梯图样与真实交互点不一致且面板遮人，空间引导未验收；标题裁切与战盘连续path/contact/cue采样仍欠缺，A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a180-roof-movement-20260912/DELIVERED.json)。
- [ ] A180-P44 · Ready · owner root: root以实际main重审原PR #44生活动作消费者，原head2f33091保留；实际base为本批PR43候选b0bca76，自身merge-base仍6220483。其3提交8路径包含journal与买卖入口，须逐项核对现有交易/保存/隐藏弹窗拒绝及门楼层映射，解决EXEC_PLAN、skeleton STATUS、Town三处冲突；CONTRACT自动合并仍须复核语义。当前仅完成自身delta、消费者和冲突审计，未采用PR44、未授予其运行时或视觉验收。root另须修复客栈楼梯图样与真实交互点不一致、面板遮人及重复移动提示；战盘标题裁切与连续path/contact/cue动画采样仍须独立处理；A180屋顶原生证据不补证战盘。A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN，历史PR6及原分支/工作树保留。
````

### fragment-771ade14c15a7b64f14ed7ed0563c2f6065558c48d1df0d9c86565871e98dc5d

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/BACKLOG.md` added:27；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/BACKLOG.md` removed:27。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #44生活动作自身消费者与实际main冲突的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-fb3caf6dedab950ba926d89e9cfcfb534af13be1c85ab7428b39d83e6f033717

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` added:3；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A180 屋顶与方向移动交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-5f17da0aa8b85f6f2169e74279449dcdfdfea3abb963fb011e615e8d07301ef2

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` added:5；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A180原[PR #43](https://github.com/ForTe13X/Jianghu/pull/43)已合并，实际main `27bec246eee862d9c47841205495bbd1add11894` / tree `c44f2f640bb0fb0663c2c944132fd78bc7efad86`，候选 `b0bca769c4e1d20f71d766efa375f0de30e49f2c` 保留输入main与原PR43双父历史。六栋默认屋顶、合法门/楼梯的单楼切层及accepted-vector方向/步帧已整合；修复E/按钮与楼梯保留错误朝向，零位移保留朝向且扫掠门仅累计一步帧。保留A179实时locality/阿禾同链、像素转换前边界和DDA防护；未改canonical/reducer/RNG/save/战斗规则，未采用PR44交易界面。6路径变化，范围外1354个mode/blob不变。全GUT2874/44203断言/87脚本、172编译、Python387总计1跳过及适用静态/docs/facts/freshness通过，独立4项40断言通过；原43绿测遗漏与原红例保留。独立原生有限功能审查通过；117张原始JPEG记录普通方向输入、墙体拒绝、云裳E入门/按钮上楼/E下楼/自动穿门退出、客栈按钮入门/E上楼/按钮下楼，以及室内保存退出后冷Continue回街巷室外入口。六份7646字节存档完全一致，两进程EXIT0且无窗口，1360源mode/blob及237生成文件有清单。图像为7张429×271与110张1280×720，均含窗口边框；请求640×360后通过普通窗口最大化改善可读性，不是640客户端证明。仅确认实际入镜屋顶：回春药店邻屋顶、客栈外屋顶与局部驿站，云裳切层可见；不宣称六栋完整屋顶全景，未执行客栈门退出。离散截图不证明连续步帧。客栈绘制楼梯与真实交互点不一致且面板遮人、WASD提示重复是待修表现/空间引导缺陷，不授予完整视觉验收。首次空缓存导入13条资源错误保留，导入EXIT0；两次native运行无错误警告。 新增PR0、实际合并43、单独关闭0，开放PR46→45；补齐已关闭原39–41正文中的逐项采用说明，保留完整历史正文，未再次关闭；直接原44自身3提交8路径仍须按新main核验，三处冲突尚未解决。零托管checks不称CI PASS；客栈楼梯图样与真实交互点不一致且面板遮人，空间引导未验收；标题裁切与战盘连续path/contact/cue采样仍欠缺，A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a180-roof-movement-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A180文档输入为 `370cc686715ff96d5b4a0cf89cc10a4e84b0ba57` / tree `c67a0b341a6ed2e98b84994c9e78c49c9e3f4577`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-a1500df4e4379195013aa7005ee947b1303520b85886c8a32bf592624cab43fd

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` added:9；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main重审原PR #44生活动作消费者，原head2f33091保留；实际base为本批PR43候选b0bca76，自身merge-base仍6220483。其3提交8路径包含journal与买卖入口，须逐项核对现有交易/保存/隐藏弹窗拒绝及门楼层映射，解决EXEC_PLAN、skeleton STATUS、Town三处冲突；CONTRACT自动合并仍须复核语义。当前仅完成自身delta、消费者和冲突审计，未采用PR44、未授予其运行时或视觉验收。root另须修复客栈楼梯图样与真实交互点不一致、面板遮人及重复移动提示；战盘标题裁切与连续path/contact/cue动画采样仍须独立处理；A180屋顶原生证据不补证战盘。A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN，历史PR6及原分支/工作树保留。
````

### fragment-7d99ca4d51b609fdad492c64ed3f58e4af52e8497734ca920cf4114488f34095

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/EXEC_PLAN.md` added:12；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原100工作树、95份用户WIP与两份旧UID及全部旧对象保留，新增第101候选树；root独占共享源码/Git/五入口写入。原39–41关闭正文已补明通过PR42交付的依据，旧正文完整保留；未删除分支、工作树或旧封包。方法索引M03新增一项实证补充：真实E/按钮入口与共享helper的反例覆盖，避免重复累计步帧。
````

### fragment-e03c62d407ebb8745cf01eb74c4308620cfbfd1f0a981310137e7e4ccab2954a

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A180原PR #43屋顶/门楼层/accepted-vector移动已整合并合并，开放PR46→45；root下一批重审原#44生活动作自身消费者与三处冲突。117原始帧支持两栋切层与冷Continue的有限功能链，6份存档字节相同、两EXIT0。请求640×360实际429×271，普通最大化后1280×720，均含边框；不授予640客户端/连续步帧/六栋完整全景验收。 客栈楼梯图样/交互点与面板遮人问题、标题裁切及战盘中间path/contact/cue采样仍未解决；不提升完整视觉、美术、完整生活循环或人工验收，A165仍HOLD。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-d10a9cab2117025a27ddf1ff57d577e0f7f678bddf8effd568da0170aa9b120a

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A180原PR #43屋顶/门楼层/accepted-vector移动已整合并合并，开放PR46→45；root下一批重审原#44生活动作自身消费者与三处冲突。117原始帧支持两栋切层与冷Continue的有限功能链，6份存档字节相同、两EXIT0。请求640×360实际429×271，普通最大化后1280×720，均含边框；不授予640客户端/连续步帧/六栋完整全景验收。 客栈楼梯图样/交互点与面板遮人问题、标题裁切及战盘中间path/contact/cue采样仍未解决；不提升完整视觉、美术、完整生活循环或人工验收，A165仍HOLD。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-abbf4e85d18bc84ab6dc1c9c96c67f51b9c5d6abc61bcb5cdff2810c6f641dc9

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `godot/labs/skeleton_lab/STATUS.md` added:3；`733141b5f91af2054368eeab218c1f2bff99f8fd` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A180已合并屋顶与方向移动，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-b50a8890398062d579953334ca17be427020b789768bed540f61ed7be15110ae

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `godot/labs/skeleton_lab/STATUS.md` added:7；`733141b5f91af2054368eeab218c1f2bff99f8fd` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A180原[PR #43](https://github.com/ForTe13X/Jianghu/pull/43)已合并，实际main `27bec246eee862d9c47841205495bbd1add11894` / tree `c44f2f640bb0fb0663c2c944132fd78bc7efad86`，候选 `b0bca769c4e1d20f71d766efa375f0de30e49f2c` 保留输入main与原PR43双父历史。六栋默认屋顶、合法门/楼梯的单楼切层及accepted-vector方向/步帧已整合；修复E/按钮与楼梯保留错误朝向，零位移保留朝向且扫掠门仅累计一步帧。保留A179实时locality/阿禾同链、像素转换前边界和DDA防护；未改canonical/reducer/RNG/save/战斗规则，未采用PR44交易界面。6路径变化，范围外1354个mode/blob不变。全GUT2874/44203断言/87脚本、172编译、Python387总计1跳过及适用静态/docs/facts/freshness通过，独立4项40断言通过；原43绿测遗漏与原红例保留。独立原生有限功能审查通过；117张原始JPEG记录普通方向输入、墙体拒绝、云裳E入门/按钮上楼/E下楼/自动穿门退出、客栈按钮入门/E上楼/按钮下楼，以及室内保存退出后冷Continue回街巷室外入口。六份7646字节存档完全一致，两进程EXIT0且无窗口，1360源mode/blob及237生成文件有清单。图像为7张429×271与110张1280×720，均含窗口边框；请求640×360后通过普通窗口最大化改善可读性，不是640客户端证明。仅确认实际入镜屋顶：回春药店邻屋顶、客栈外屋顶与局部驿站，云裳切层可见；不宣称六栋完整屋顶全景，未执行客栈门退出。离散截图不证明连续步帧。客栈绘制楼梯与真实交互点不一致且面板遮人、WASD提示重复是待修表现/空间引导缺陷，不授予完整视觉验收。首次空缓存导入13条资源错误保留，导入EXIT0；两次native运行无错误警告。 新增PR0、实际合并43、单独关闭0，开放PR46→45；补齐已关闭原39–41正文中的逐项采用说明，保留完整历史正文，未再次关闭；直接原44自身3提交8路径仍须按新main核验，三处冲突尚未解决。零托管checks不称CI PASS；客栈楼梯图样与真实交互点不一致且面板遮人，空间引导未验收；标题裁切与战盘连续path/contact/cue采样仍欠缺，A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a180-roof-movement-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-a753c58c6f7a277b990e5dea7724760a2973f301f95d6884b27a9b23654e5121

来源：`fafa91c797d68396e657012a71e4683da8769bb7` `godot/labs/skeleton_lab/STATUS.md` added:23；`733141b5f91af2054368eeab218c1f2bff99f8fd` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main重审原PR #44生活动作消费者，原head2f33091保留；实际base为本批PR43候选b0bca76，自身merge-base仍6220483。其3提交8路径包含journal与买卖入口，须逐项核对现有交易/保存/隐藏弹窗拒绝及门楼层映射，解决EXEC_PLAN、skeleton STATUS、Town三处冲突；CONTRACT自动合并仍须复核语义。当前仅完成自身delta、消费者和冲突审计，未采用PR44、未授予其运行时或视觉验收。root另须修复客栈楼梯图样与真实交互点不一致、面板遮人及重复移动提示；战盘标题裁切与连续path/contact/cue动画采样仍须独立处理；A180屋顶原生证据不补证战盘。A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN，历史PR6及原分支/工作树保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-a3ac7768af1a8c7a08038418da495ffa916d8f04052a8dbb70f1e8338d606cf3

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/BACKLOG.md` added:3；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/BACKLOG.md` removed:3。

````text
## Current A181 — PR清理与后继范围 (2026-09-12)
````

### fragment-ae376285e20ffe97de29c312e9c9f768a4be7455781ce080a834c9ef0f486c0f

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/BACKLOG.md` removed:22。

````text
- [ ] A180-P44 · Ready · owner root: root以实际main重审原PR #44生活动作消费者，原head2f33091保留；实际base为本批PR43候选b0bca76，自身merge-base仍6220483。其3提交8路径包含journal与买卖入口，须逐项核对现有交易/保存/隐藏弹窗拒绝及门楼层映射，解决EXEC_PLAN、skeleton STATUS、Town三处冲突；CONTRACT自动合并仍须复核语义。当前仅完成自身delta、消费者和冲突审计，未采用PR44、未授予其运行时或视觉验收。root另须修复客栈楼梯图样与真实交互点不一致、面板遮人及重复移动提示；战盘标题裁切与连续path/contact/cue动画采样仍须独立处理；A180屋顶原生证据不补证战盘。A165美术HOLD、源采用false、完整生活循环与Human Acceptance NOT_RUN，历史PR6及原分支/工作树保留。
````

### fragment-c8a335e012cfdd75e1c6cb4f07ad7cb0fa42669b35303b212b3f2ac9e949a9c8

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/BACKLOG.md` added:22。

````text
- [x] A181-P44: A181原[PR #44](https://github.com/ForTe13X/Jianghu/pull/44)已合并，实际main `9343029d9793d4659767b735e34b893a8d02e8a1` / tree `8ec342fff5becaae2e96f42f78cd6a32d7b176a9`，候选 `2780907dbcfb912ac6eb6dc17abc69b3996e6eb3` 保留输入main与原PR44双父历史。整合第五页生活Journal、普通BUY/SELL及衣食住行入口；修复隐藏/待释放授权、严格DTO布尔、同步消费单次意图、stale拒绝重开、短歇合法modal入口、库存保存前提升、出口实时区域/断粮假可用与离镇后刷新。Town真实茶入口校验locality，Main保留canonical茶事务与live守卫；不改core/reducer/save schema/RNG、地图几何、价格或战斗规则。8路径变化，范围外1353个mode/blob不变。全GUT2894/44607断言/88脚本、173编译、Python387总计1跳过及适用静态/docs/facts/freshness通过，独立14项110断言通过；R0至R5真实红例和测试错误修正记录保留。独立原生有限功能审查通过；71张原始JPEG记录普通NewGame出生处非本地交易禁用、步行到市场、零钱买入禁用、仅一次E搜刮、卖镇雷符得12文、花6文买金创药后余额6文且金创药x2，再保存退出与同profile冷Continue。成交后/首次最终/冷Continue/冷最终四份7801字节存档逐字节相同，SHA256为60de678e51187cdafa28c5fc845d07dbc0bf31fbb960811d984e13f2cbca60eb；买卖只改变coin和inventory，seed/RNG/其余状态保持。冷Continue真实回出生街段，并非恢复市场站位；生活页余额6文/金创药x2保留，本地市场操作重新禁用，暂态最近落账清空。两个原生进程EXIT0、窗口清空、运行stderr均为空；1361运行源mode/blob逐项与候选原始Gitblob一致，238生成文件单独列明。原帧为2张429×271和69张1280×720，均含窗口边框；请求640×360后普通最大化，不构成640客户端/DPI或连续动画证据。首次空缓存导入13条资源错误、导入EXIT0及一次缺少first-final快照文件导致的冷启动前guard中止均保留，后者未启动游戏、未修改状态或重选种子。售出依据现场余额/库存和存档差异，完整入镜回执仅为随后买入；生活页长标签省略、最近落账需滚动及重复WASD提示仍可见；仅授本次实际普通交易与保存冷读有限功能通过。 新增PR0、实际合并44、单独关闭0，开放PR45→44；直接原45自身3提交9新增路径为来源/准入消费者，未在本批采用。零托管checks不称CI PASS。客栈楼梯图样/实际交互点错位、面板遮人、重复移动提示、战盘标题裁切及连续path/contact/cue采样仍欠缺；A165美术HOLD、源采用false、完整生活环/完整视觉/Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a181-living-actions-20260912/DELIVERED.json)。
- [ ] A181-P45 · Ready · owner root: root以实际main `9343029d9793d4659767b735e34b893a8d02e8a1` 重审原PR #45来源/准入消费者，原head80e2e4d保留；actual base为本批候选2780907，自身merge-base仍2f33091。其3提交9新增路径在隔离merge-tree中干净合入，新增mode/blob与原45一致；这仅证明派生关系，不是素材采用或runtime批准。下一范围须逐项核对PROVENANCE/manifest/source画像与zip/import、QingheVisualManifest及其测试的catalog/路径/权限和SOURCE_CANDIDATE边界，另审真实消费者、原尺寸可读性、来源和准入反例；当前无新实现租约或runtime测试。root仍另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切和连续path/contact/cue证据缺口；A181交易原生不补证这些项。A165美术HOLD、源采用false、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。
````

### fragment-548ecdeb0fe9f77df85201bf39eab1f6ee084a78c7e78b75eac7813447e15a2f

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/BACKLOG.md` added:28；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/BACKLOG.md` removed:28。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #45来源/准入自身消费者的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-9b4f2c1cf885967b2d870c29dc03e2418a709e006777c06891f64a8c817bda47

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` added:3；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A181 生活Journal与普通市场交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-93f665b8590414ac1d3d424570eda8a116fdd9be88c80473c04514d06a0b98ef

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` added:5；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A181原[PR #44](https://github.com/ForTe13X/Jianghu/pull/44)已合并，实际main `9343029d9793d4659767b735e34b893a8d02e8a1` / tree `8ec342fff5becaae2e96f42f78cd6a32d7b176a9`，候选 `2780907dbcfb912ac6eb6dc17abc69b3996e6eb3` 保留输入main与原PR44双父历史。整合第五页生活Journal、普通BUY/SELL及衣食住行入口；修复隐藏/待释放授权、严格DTO布尔、同步消费单次意图、stale拒绝重开、短歇合法modal入口、库存保存前提升、出口实时区域/断粮假可用与离镇后刷新。Town真实茶入口校验locality，Main保留canonical茶事务与live守卫；不改core/reducer/save schema/RNG、地图几何、价格或战斗规则。8路径变化，范围外1353个mode/blob不变。全GUT2894/44607断言/88脚本、173编译、Python387总计1跳过及适用静态/docs/facts/freshness通过，独立14项110断言通过；R0至R5真实红例和测试错误修正记录保留。独立原生有限功能审查通过；71张原始JPEG记录普通NewGame出生处非本地交易禁用、步行到市场、零钱买入禁用、仅一次E搜刮、卖镇雷符得12文、花6文买金创药后余额6文且金创药x2，再保存退出与同profile冷Continue。成交后/首次最终/冷Continue/冷最终四份7801字节存档逐字节相同，SHA256为60de678e51187cdafa28c5fc845d07dbc0bf31fbb960811d984e13f2cbca60eb；买卖只改变coin和inventory，seed/RNG/其余状态保持。冷Continue真实回出生街段，并非恢复市场站位；生活页余额6文/金创药x2保留，本地市场操作重新禁用，暂态最近落账清空。两个原生进程EXIT0、窗口清空、运行stderr均为空；1361运行源mode/blob逐项与候选原始Gitblob一致，238生成文件单独列明。原帧为2张429×271和69张1280×720，均含窗口边框；请求640×360后普通最大化，不构成640客户端/DPI或连续动画证据。首次空缓存导入13条资源错误、导入EXIT0及一次缺少first-final快照文件导致的冷启动前guard中止均保留，后者未启动游戏、未修改状态或重选种子。售出依据现场余额/库存和存档差异，完整入镜回执仅为随后买入；生活页长标签省略、最近落账需滚动及重复WASD提示仍可见；仅授本次实际普通交易与保存冷读有限功能通过。 新增PR0、实际合并44、单独关闭0，开放PR45→44；直接原45自身3提交9新增路径为来源/准入消费者，未在本批采用。零托管checks不称CI PASS。客栈楼梯图样/实际交互点错位、面板遮人、重复移动提示、战盘标题裁切及连续path/contact/cue采样仍欠缺；A165美术HOLD、源采用false、完整生活环/完整视觉/Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a181-living-actions-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A181文档输入为 `fafa91c797d68396e657012a71e4683da8769bb7` / tree `52c3372f9eca374cdf4160c12265ebcbc223494d`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-90d5dfab6ad940f4b92d27bcb12a06b058de5587d32aa8dc1b67815f9c7adb47

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` added:9；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main `9343029d9793d4659767b735e34b893a8d02e8a1` 重审原PR #45来源/准入消费者，原head80e2e4d保留；actual base为本批候选2780907，自身merge-base仍2f33091。其3提交9新增路径在隔离merge-tree中干净合入，新增mode/blob与原45一致；这仅证明派生关系，不是素材采用或runtime批准。下一范围须逐项核对PROVENANCE/manifest/source画像与zip/import、QingheVisualManifest及其测试的catalog/路径/权限和SOURCE_CANDIDATE边界，另审真实消费者、原尺寸可读性、来源和准入反例；当前无新实现租约或runtime测试。root仍另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切和连续path/contact/cue证据缺口；A181交易原生不补证这些项。A165美术HOLD、源采用false、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。
````

### fragment-97f45440589bcc5c619e06f1a1b1f9f9a58ac18302202cfdd17ccd02b628b666

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/EXEC_PLAN.md` added:12；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原101工作树、95份用户WIP及2份旧UID与全部旧对象保留，新增第102候选树；root独占共享源码/Git/五入口写入。不删分支/工作树/旧证据。方法索引M03仅补一项同步消费单次意图与真实可用性实证，保留原字节与全部旧记录。
````

### fragment-a2c3d5e42224a04e197e29c1f3a6514615e3372a9c3de08e18a0da1719bbbc69

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A181原PR #44生活Journal与普通市场已整合并合并，开放PR45→44；root下一批重审原#45三提交九新增路径的来源/准入消费者，未授素材或runtime采用。原生71原帧完成一次搜刮、镇雷符售出12文/金创药购入6文与同profile冷读，余额6文和金创药x2持久一致；两EXIT0/无窗口，完整视觉与Human未验收。 客栈楼梯图样/交互点、面板遮人和重复移动提示、战盘标题裁切及中间动画采样仍欠缺；不提升完整视觉、美术、完整生活环或人工验收，A165仍HOLD。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-97b7a85c55677e706bc412568702b4c6d0b985284d7529c68fe5a512078dc73b

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`898a0a4a770c26981d764df5e57354194248f8c8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A181原PR #44生活Journal与普通市场已整合并合并，开放PR45→44；root下一批重审原#45三提交九新增路径的来源/准入消费者，未授素材或runtime采用。原生71原帧完成一次搜刮、镇雷符售出12文/金创药购入6文与同profile冷读，余额6文和金创药x2持久一致；两EXIT0/无窗口，完整视觉与Human未验收。 客栈楼梯图样/交互点、面板遮人和重复移动提示、战盘标题裁切及中间动画采样仍欠缺；不提升完整视觉、美术、完整生活环或人工验收，A165仍HOLD。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-e1ac389f2b842c4b5de3ae940c1d9657403c5e739b0920613c01abf55f55fbec

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `godot/labs/skeleton_lab/STATUS.md` added:3；`898a0a4a770c26981d764df5e57354194248f8c8` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A181已合并生活Journal与普通市场，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-094596fe1d96a28a9bc549377c41ac9e7ee5508e936f46484072c7049a7987bc

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `godot/labs/skeleton_lab/STATUS.md` added:7；`898a0a4a770c26981d764df5e57354194248f8c8` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A181原[PR #44](https://github.com/ForTe13X/Jianghu/pull/44)已合并，实际main `9343029d9793d4659767b735e34b893a8d02e8a1` / tree `8ec342fff5becaae2e96f42f78cd6a32d7b176a9`，候选 `2780907dbcfb912ac6eb6dc17abc69b3996e6eb3` 保留输入main与原PR44双父历史。整合第五页生活Journal、普通BUY/SELL及衣食住行入口；修复隐藏/待释放授权、严格DTO布尔、同步消费单次意图、stale拒绝重开、短歇合法modal入口、库存保存前提升、出口实时区域/断粮假可用与离镇后刷新。Town真实茶入口校验locality，Main保留canonical茶事务与live守卫；不改core/reducer/save schema/RNG、地图几何、价格或战斗规则。8路径变化，范围外1353个mode/blob不变。全GUT2894/44607断言/88脚本、173编译、Python387总计1跳过及适用静态/docs/facts/freshness通过，独立14项110断言通过；R0至R5真实红例和测试错误修正记录保留。独立原生有限功能审查通过；71张原始JPEG记录普通NewGame出生处非本地交易禁用、步行到市场、零钱买入禁用、仅一次E搜刮、卖镇雷符得12文、花6文买金创药后余额6文且金创药x2，再保存退出与同profile冷Continue。成交后/首次最终/冷Continue/冷最终四份7801字节存档逐字节相同，SHA256为60de678e51187cdafa28c5fc845d07dbc0bf31fbb960811d984e13f2cbca60eb；买卖只改变coin和inventory，seed/RNG/其余状态保持。冷Continue真实回出生街段，并非恢复市场站位；生活页余额6文/金创药x2保留，本地市场操作重新禁用，暂态最近落账清空。两个原生进程EXIT0、窗口清空、运行stderr均为空；1361运行源mode/blob逐项与候选原始Gitblob一致，238生成文件单独列明。原帧为2张429×271和69张1280×720，均含窗口边框；请求640×360后普通最大化，不构成640客户端/DPI或连续动画证据。首次空缓存导入13条资源错误、导入EXIT0及一次缺少first-final快照文件导致的冷启动前guard中止均保留，后者未启动游戏、未修改状态或重选种子。售出依据现场余额/库存和存档差异，完整入镜回执仅为随后买入；生活页长标签省略、最近落账需滚动及重复WASD提示仍可见；仅授本次实际普通交易与保存冷读有限功能通过。 新增PR0、实际合并44、单独关闭0，开放PR45→44；直接原45自身3提交9新增路径为来源/准入消费者，未在本批采用。零托管checks不称CI PASS。客栈楼梯图样/实际交互点错位、面板遮人、重复移动提示、战盘标题裁切及连续path/contact/cue采样仍欠缺；A165美术HOLD、源采用false、完整生活环/完整视觉/Human Acceptance NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a181-living-actions-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-06e79bdb605a1c532bf3808a05f6ca905316d583042ae30525be30a70bd7ac02

来源：`733141b5f91af2054368eeab218c1f2bff99f8fd` `godot/labs/skeleton_lab/STATUS.md` added:23；`898a0a4a770c26981d764df5e57354194248f8c8` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main `9343029d9793d4659767b735e34b893a8d02e8a1` 重审原PR #45来源/准入消费者，原head80e2e4d保留；actual base为本批候选2780907，自身merge-base仍2f33091。其3提交9新增路径在隔离merge-tree中干净合入，新增mode/blob与原45一致；这仅证明派生关系，不是素材采用或runtime批准。下一范围须逐项核对PROVENANCE/manifest/source画像与zip/import、QingheVisualManifest及其测试的catalog/路径/权限和SOURCE_CANDIDATE边界，另审真实消费者、原尺寸可读性、来源和准入反例；当前无新实现租约或runtime测试。root仍另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切和连续path/contact/cue证据缺口；A181交易原生不补证这些项。A165美术HOLD、源采用false、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-9ab60830009fcbcf8784e42ca66bc3b96b2539d2d3640db5495223ee67db06f1

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/BACKLOG.md` added:3；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/BACKLOG.md` removed:3。

````text
## Current A182 — PR清理与后继范围 (2026-09-12)
````

### fragment-1713ea4c25e813693e8689a019f48c87dd144f8c57e0ed7e0cc43c1ed9a2a198

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/BACKLOG.md` removed:23。

````text
- [ ] A181-P45 · Ready · owner root: root以实际main `9343029d9793d4659767b735e34b893a8d02e8a1` 重审原PR #45来源/准入消费者，原head80e2e4d保留；actual base为本批候选2780907，自身merge-base仍2f33091。其3提交9新增路径在隔离merge-tree中干净合入，新增mode/blob与原45一致；这仅证明派生关系，不是素材采用或runtime批准。下一范围须逐项核对PROVENANCE/manifest/source画像与zip/import、QingheVisualManifest及其测试的catalog/路径/权限和SOURCE_CANDIDATE边界，另审真实消费者、原尺寸可读性、来源和准入反例；当前无新实现租约或runtime测试。root仍另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切和连续path/contact/cue证据缺口；A181交易原生不补证这些项。A165美术HOLD、源采用false、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。
````

### fragment-15ceec51a0d4013fe49583b80f01c1df3d3e21198e3eb35e232b94b639a7dc02

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/BACKLOG.md` added:23。

````text
- [x] A182-P45: A182原[PR #45](https://github.com/ForTe13X/Jianghu/pull/45)已合并，实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` / tree `ac4335a84d88afc9b8210eac8eab78822d087caf`，候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63` 保留输入main与原PR45双父历史。保留原三提交及七份素材/出处原字节，修复来源准入完整嵌套类型、有限整数、PNG/layout/import/ZIP关联及MISSING虚假兼容放行。12路径变化，范围外1358个mode/blob不变；未改Town/BattleLog场景、GameState/core/save/RNG或素材像素。全GUT2912/2912、44821断言、89脚本；175编译零失败、Python387项含1跳过及适用静态/docs/facts/freshness通过；独立22个负例与4次有效基线比较符合预期，不冒充GUT数量。R0真实错误放行与R2合法JSON基线误拒及全部修复证据保留。原尺寸256×160图册已实际查看，仅为SOURCE_CANDIDATE候选来源登记，未准入任何runtime encounter或接通渲染，不提升完整素材包、玩法、视觉或Human。原A9 exact_baseline与provenance限制保留；A165美术HOLD/sourcefalse是独立未采用结论。新增PR0、实际合并45、单独关闭0，开放PR44→43；零托管checks不称CI PASS。root下一批审原46保存loadout域一提交七路径。客栈楼梯图样/真实交互点、面板遮人、重复移动提示和战盘标题/连续path-contact-cue仍欠缺；A181普通交易原生只保留其历史有限功能结论，本批未新增游戏原生证据。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a182-source-admission-20260912/DELIVERED.json)。
- [ ] A182-P46 · Ready · owner root: root以实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` 重审原PR #46保存loadout域，原head `dc43839ff7f01106162142ff6194531ac32e4bc1` 保留；actual base为本批候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63`，自身merge-base仍 `80e2e4df5318d875455eaf48f2f326798a15a2d1`。原46自身一提交七路径；本次隔离merge-tree退出1，冲突记录['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。只证明依赖关系，不是该派生树或loadout行为验收；下一批须在新鲜main重审BUILD_CHOICES域、当前/导入/迁移存档拒绝、Continue入口和行动时解锁授权，保留原A9出处与本批严格来源检查。未授新实现租约或runtime批准。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切与连续path/contact/cue证据缺口。来源候选登记不提升完整source/catalog或运行时采用；A165美术HOLD/sourcefalse、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。
````

### fragment-a41e38b3a4cdd5bd38b369cb2e3f7e8bf4474759d1c4d5ded1901d17d57b8d3c

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/BACKLOG.md` added:29；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/BACKLOG.md` removed:29。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #46保存loadout域自身消费者的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-2321f393c3828fae3ab2013310a87ab478a571805a7ec26f8bd7011f777a0138

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` added:3；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A182 来源候选准入交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-e05025ec1c04f87cbc86c5dddb36a7438d2ea5e8772f49894926f311c6b009ee

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` added:5；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A182原[PR #45](https://github.com/ForTe13X/Jianghu/pull/45)已合并，实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` / tree `ac4335a84d88afc9b8210eac8eab78822d087caf`，候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63` 保留输入main与原PR45双父历史。保留原三提交及七份素材/出处原字节，修复来源准入完整嵌套类型、有限整数、PNG/layout/import/ZIP关联及MISSING虚假兼容放行。12路径变化，范围外1358个mode/blob不变；未改Town/BattleLog场景、GameState/core/save/RNG或素材像素。全GUT2912/2912、44821断言、89脚本；175编译零失败、Python387项含1跳过及适用静态/docs/facts/freshness通过；独立22个负例与4次有效基线比较符合预期，不冒充GUT数量。R0真实错误放行与R2合法JSON基线误拒及全部修复证据保留。原尺寸256×160图册已实际查看，仅为SOURCE_CANDIDATE候选来源登记，未准入任何runtime encounter或接通渲染，不提升完整素材包、玩法、视觉或Human。原A9 exact_baseline与provenance限制保留；A165美术HOLD/sourcefalse是独立未采用结论。新增PR0、实际合并45、单独关闭0，开放PR44→43；零托管checks不称CI PASS。root下一批审原46保存loadout域一提交七路径。客栈楼梯图样/真实交互点、面板遮人、重复移动提示和战盘标题/连续path-contact-cue仍欠缺；A181普通交易原生只保留其历史有限功能结论，本批未新增游戏原生证据。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a182-source-admission-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A182文档输入为 `733141b5f91af2054368eeab218c1f2bff99f8fd` / tree `ba00b3c9026f7544be3e9c516697be76b47dbbc0`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-3ffcfac27bbf61034a3debd3cc5fa8c637d5d3678c5b7fe91f75c5486802f1c3

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` added:9；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` 重审原PR #46保存loadout域，原head `dc43839ff7f01106162142ff6194531ac32e4bc1` 保留；actual base为本批候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63`，自身merge-base仍 `80e2e4df5318d875455eaf48f2f326798a15a2d1`。原46自身一提交七路径；本次隔离merge-tree退出1，冲突记录['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。只证明依赖关系，不是该派生树或loadout行为验收；下一批须在新鲜main重审BUILD_CHOICES域、当前/导入/迁移存档拒绝、Continue入口和行动时解锁授权，保留原A9出处与本批严格来源检查。未授新实现租约或runtime批准。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切与连续path/contact/cue证据缺口。来源候选登记不提升完整source/catalog或运行时采用；A165美术HOLD/sourcefalse、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。
````

### fragment-8106573d94757aee9ee49f2d0f81ecc4c40a8faa264db8677ff477b7dec4e204

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/EXEC_PLAN.md` added:12；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原102工作树、9个脏工作树内97条记录（95份用户WIP及2份旧UID）与全部旧对象保留，新增第103候选树；root独占共享源码/Git/五入口写入。不删分支/工作树/旧证据。方法索引M07仅补一项类型描述符与跨文件来源关系实证，保留原字节与全部旧记录。
````

### fragment-2975bf6014ceb6a2458e3c7aa52fbd90dfd89b933743a9813fcfe39d89b3a8a5

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A182原PR #45来源候选胶囊已修复并合并，开放PR44→43；root下一批审原#46一提交七路径的保存loadout域。全GUT2912/44821断言，175编译，Python387含1跳过；独立22负例与4基线符合预期。原PNG256×160实看且七来源文件原字节保留；仅SOURCE_CANDIDATE，未接线Town/BattleLog、未准入runtime encounter，不提升A165 HOLD/sourcefalse或完整素材包/视觉/生活环/Human。客栈楼梯图样/交互点、面板遮人、重复提示和战盘标题/连续动画证据仍欠缺。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-4ff3dfc730a1feff030a4aec0b5eafdabaf91d94edbed86a44e36f71ad108653

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A182原PR #45来源候选胶囊已修复并合并，开放PR44→43；root下一批审原#46一提交七路径的保存loadout域。全GUT2912/44821断言，175编译，Python387含1跳过；独立22负例与4基线符合预期。原PNG256×160实看且七来源文件原字节保留；仅SOURCE_CANDIDATE，未接线Town/BattleLog、未准入runtime encounter，不提升A165 HOLD/sourcefalse或完整素材包/视觉/生活环/Human。客栈楼梯图样/交互点、面板遮人、重复提示和战盘标题/连续动画证据仍欠缺。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-819e94719a6538b14f83c44850faae0207d97e7751c28b7aa241a12691c52e4d

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `godot/labs/skeleton_lab/STATUS.md` added:3；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A182已合并来源候选准入，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-b4180a6c81de4089805dc75293345dcbfaa02934e8ce855f522f0ee9014a4473

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `godot/labs/skeleton_lab/STATUS.md` added:7；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A182原[PR #45](https://github.com/ForTe13X/Jianghu/pull/45)已合并，实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` / tree `ac4335a84d88afc9b8210eac8eab78822d087caf`，候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63` 保留输入main与原PR45双父历史。保留原三提交及七份素材/出处原字节，修复来源准入完整嵌套类型、有限整数、PNG/layout/import/ZIP关联及MISSING虚假兼容放行。12路径变化，范围外1358个mode/blob不变；未改Town/BattleLog场景、GameState/core/save/RNG或素材像素。全GUT2912/2912、44821断言、89脚本；175编译零失败、Python387项含1跳过及适用静态/docs/facts/freshness通过；独立22个负例与4次有效基线比较符合预期，不冒充GUT数量。R0真实错误放行与R2合法JSON基线误拒及全部修复证据保留。原尺寸256×160图册已实际查看，仅为SOURCE_CANDIDATE候选来源登记，未准入任何runtime encounter或接通渲染，不提升完整素材包、玩法、视觉或Human。原A9 exact_baseline与provenance限制保留；A165美术HOLD/sourcefalse是独立未采用结论。新增PR0、实际合并45、单独关闭0，开放PR44→43；零托管checks不称CI PASS。root下一批审原46保存loadout域一提交七路径。客栈楼梯图样/真实交互点、面板遮人、重复移动提示和战盘标题/连续path-contact-cue仍欠缺；A181普通交易原生只保留其历史有限功能结论，本批未新增游戏原生证据。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a182-source-admission-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-cd85b689427a79e7506ce0d4f9701fa54075c6345dcee8d7e3fa061e64c37d33

来源：`898a0a4a770c26981d764df5e57354194248f8c8` `godot/labs/skeleton_lab/STATUS.md` added:23；`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` 重审原PR #46保存loadout域，原head `dc43839ff7f01106162142ff6194531ac32e4bc1` 保留；actual base为本批候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63`，自身merge-base仍 `80e2e4df5318d875455eaf48f2f326798a15a2d1`。原46自身一提交七路径；本次隔离merge-tree退出1，冲突记录['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。只证明依赖关系，不是该派生树或loadout行为验收；下一批须在新鲜main重审BUILD_CHOICES域、当前/导入/迁移存档拒绝、Continue入口和行动时解锁授权，保留原A9出处与本批严格来源检查。未授新实现租约或runtime批准。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切与连续path/contact/cue证据缺口。来源候选登记不提升完整source/catalog或运行时采用；A165美术HOLD/sourcefalse、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-83e77ff121c6d9b7fe1598c8f04f26b88cac68dd3b746c8604ebeebc07f2ecc8

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/BACKLOG.md` added:3；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/BACKLOG.md` removed:3。

````text
## Current A183 — PR清理与后继范围 (2026-09-12)
````

### fragment-511f4b611212d849dda95e023219dbe41c3e79c787cf7a0c810939055fa21602

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/BACKLOG.md` removed:24。

````text
- [ ] A182-P46 · Ready · owner root: root以实际main `7ee6262d7e15d2dd4bf5d03be13894ea1738f36d` 重审原PR #46保存loadout域，原head `dc43839ff7f01106162142ff6194531ac32e4bc1` 保留；actual base为本批候选 `b3e744d75d2acca13ea7a6d87d5a9dc022ec0b63`，自身merge-base仍 `80e2e4df5318d875455eaf48f2f326798a15a2d1`。原46自身一提交七路径；本次隔离merge-tree退出1，冲突记录['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。只证明依赖关系，不是该派生树或loadout行为验收；下一批须在新鲜main重审BUILD_CHOICES域、当前/导入/迁移存档拒绝、Continue入口和行动时解锁授权，保留原A9出处与本批严格来源检查。未授新实现租约或runtime批准。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题裁切与连续path/contact/cue证据缺口。来源候选登记不提升完整source/catalog或运行时采用；A165美术HOLD/sourcefalse、完整生活环/完整视觉/Human NOT_RUN，历史PR6与全部原分支/工作树保留。
````

### fragment-8c20321c6b2322c72542c9ce1334fef27f03ac2abaebd15981e795ebb582a134

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/BACKLOG.md` added:24。

````text
- [x] A183-P46: A183原[PR #46](https://github.com/ForTe13X/Jianghu/pull/46)已合并，实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` / tree `cb2eda4f50cdb03fd0bfbdee2081ea823b59b549`，候选 `f5494ce737fc82c425732a648fb0bbc1695cce8e` 保留输入main与原46双父历史。持久化player.loadout_id必须是BUILD_CHOICES精确字符串成员；合法成员独立于解锁进度，set_loadout仍经既有reducer校验行动时解锁。当前v7 hash-valid语义坏档由Main拒绝，无假Continue；v6迁移失败可按core既有规则回退较旧有效槽，不静默替换非法ID。未改core/schema/RNG/content/场景/素材；七路径变化，范围外1363个mode/blob保持。全GUT2914/2914、44837断言、89脚本；175编译零失败，Python387项含1跳过，适用静态/docs/facts/freshness通过。独立152次比较符合预期；迁移fixtures为合成测试，不冒称历史实档；来源套件18/214另列。普通合法新游戏→保存回菜单并退出→同一空白起始profile的独立进程选择继续当前位置→保存退出已留证；默认npc.qinghe.chen_yu套路、HP120及完整GameState/seed/RNG保持。新游戏、首次最终、冷读后和冷最终四份7646字节存档逐字节相同，SHA2561865f4307bf384e4b0d97b86b77596fca5f26ba04a36047ae9a68541cbf2a5c3。两进程EXIT0、窗口清空，原生日志无错误/警告；1370原始Git源码与242生成文件分列。12张未裁切原始窗口JPEG为2张429×271及10张1280×720，含边框，不称640客户端/DPI或连续动画证明。空缓存导入13条资源错误且EXIT0单独保留；无seed挑选、状态注入、存档改写/回灌或路线重试。仅默认合法build的有限保存冷读回归，未证明其他build的原生UI、非法存档原生拒绝或完整生活环；重复WASD提示仍可见，不提升视觉、美术或Human。 A182严格来源校验、七份素材/出处原字节与A9历史receipt保持；成员域收紧不准入runtime encounter或完整source/catalog。新增PR0、合并原46、单独关闭0，开放43→42；零托管checks不称CI PASS。下一批root审原47两提交14路径。客栈楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续path-contact-cue仍欠缺；A165美术HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a183-loadout-domain-20260912/DELIVERED.json)。
- [ ] A183-P47 · Ready · owner root: root以实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` 重审原PR #47技能v2 cue与空间carrier/replay闭集，原head `2d194cf66854dba33d144141a6958e45e84bf0b3` 保留，actual base `f5494ce737fc82c425732a648fb0bbc1695cce8e`，自身merge-base `dc43839ff7f01106162142ff6194531ac32e4bc1`。原47自身两提交14路径；本次隔离merge-tree exit1、四处文档冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/CONTRACT.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。仅依赖证明，不是派生树或runtime验收。下一批核两技能cue语义、战报carrier兼容/严格事件集合、旧来源receipt与消费者，并保留A182类型/跨文件来源校验和A183持久化成员域；breakout_focus另案。未授新实现租约。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题及连续path-contact-cue证据缺口。A165 HOLD/sourcefalse、完整source/catalog、生活环/视觉/Human NOT_RUN，原PR6与全部原分支/工作树保留。
````

### fragment-b9b53b19340923f7073bebc033c41ab40505cc4429ead917482e8b06416e2b4d

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/BACKLOG.md` added:30；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/BACKLOG.md` removed:30。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #47技能cue与空间carrier/replay自身消费者的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-4e2de17f493bc5282e31235375abb2f88f62181da3e64f4878ce64ac6b2d42cc

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` added:3；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A183 保存loadout域交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-58237fe3c1056f8e1738eb3437cd6142e8f57feeb419ccbf03d12b0dfdd63202

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` added:5；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A183原[PR #46](https://github.com/ForTe13X/Jianghu/pull/46)已合并，实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` / tree `cb2eda4f50cdb03fd0bfbdee2081ea823b59b549`，候选 `f5494ce737fc82c425732a648fb0bbc1695cce8e` 保留输入main与原46双父历史。持久化player.loadout_id必须是BUILD_CHOICES精确字符串成员；合法成员独立于解锁进度，set_loadout仍经既有reducer校验行动时解锁。当前v7 hash-valid语义坏档由Main拒绝，无假Continue；v6迁移失败可按core既有规则回退较旧有效槽，不静默替换非法ID。未改core/schema/RNG/content/场景/素材；七路径变化，范围外1363个mode/blob保持。全GUT2914/2914、44837断言、89脚本；175编译零失败，Python387项含1跳过，适用静态/docs/facts/freshness通过。独立152次比较符合预期；迁移fixtures为合成测试，不冒称历史实档；来源套件18/214另列。普通合法新游戏→保存回菜单并退出→同一空白起始profile的独立进程选择继续当前位置→保存退出已留证；默认npc.qinghe.chen_yu套路、HP120及完整GameState/seed/RNG保持。新游戏、首次最终、冷读后和冷最终四份7646字节存档逐字节相同，SHA2561865f4307bf384e4b0d97b86b77596fca5f26ba04a36047ae9a68541cbf2a5c3。两进程EXIT0、窗口清空，原生日志无错误/警告；1370原始Git源码与242生成文件分列。12张未裁切原始窗口JPEG为2张429×271及10张1280×720，含边框，不称640客户端/DPI或连续动画证明。空缓存导入13条资源错误且EXIT0单独保留；无seed挑选、状态注入、存档改写/回灌或路线重试。仅默认合法build的有限保存冷读回归，未证明其他build的原生UI、非法存档原生拒绝或完整生活环；重复WASD提示仍可见，不提升视觉、美术或Human。 A182严格来源校验、七份素材/出处原字节与A9历史receipt保持；成员域收紧不准入runtime encounter或完整source/catalog。新增PR0、合并原46、单独关闭0，开放43→42；零托管checks不称CI PASS。下一批root审原47两提交14路径。客栈楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续path-contact-cue仍欠缺；A165美术HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a183-loadout-domain-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A183文档输入为 `898a0a4a770c26981d764df5e57354194248f8c8` / tree `390cf1470c7b94eeb94ad1f5ca7aadc968c6ebea`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-3c7bca5405cd8d0a1ed59238259f3330333e5b9df5057ca87041d611a20f7e06

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` added:9；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` 重审原PR #47技能v2 cue与空间carrier/replay闭集，原head `2d194cf66854dba33d144141a6958e45e84bf0b3` 保留，actual base `f5494ce737fc82c425732a648fb0bbc1695cce8e`，自身merge-base `dc43839ff7f01106162142ff6194531ac32e4bc1`。原47自身两提交14路径；本次隔离merge-tree exit1、四处文档冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/CONTRACT.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。仅依赖证明，不是派生树或runtime验收。下一批核两技能cue语义、战报carrier兼容/严格事件集合、旧来源receipt与消费者，并保留A182类型/跨文件来源校验和A183持久化成员域；breakout_focus另案。未授新实现租约。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题及连续path-contact-cue证据缺口。A165 HOLD/sourcefalse、完整source/catalog、生活环/视觉/Human NOT_RUN，原PR6与全部原分支/工作树保留。
````

### fragment-ce69e94af3158f2274f742fd4327f9f7d9d11e7105349a387fdf2fa67fde4b0f

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/EXEC_PLAN.md` added:12；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原103工作树及9dirtyWT内97条记录（95WIP+2旧UID）、全部旧对象保留，新增第104隔离候选；root独占源码/Git/五入口。方法索引M03仅补一项存档域、迁移回退与行动解锁分工实证，旧字节完整保留；不删原分支、工作树或证据。
````

### fragment-82dae558b2c8dc067c4c9eac8a197e65078bfeb31e43872e3f067062b1f08c46

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A183原PR #46保存loadout成员域已合并，开放43→42；下一批root审原47两提交14路径。全GUT2914/44837断言、175编译、Python387含1跳过和独立152次比较通过。12张原帧记录默认合法新游戏与冷Continue，四份7646字节存档全同，两进程EXIT0且窗口清空；仅有限保存回归，无完整玩法/视觉/人验。 A182严格来源校验与A9历史receipt保持，当前loadout域收紧不等于整套source/catalog或runtime素材准入；A165 HOLD/sourcefalse及完整视觉/生活环/Human边界保持。客栈楼梯/交互点、面板遮人、重复提示和战盘标题/连续动画证据仍欠缺。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-12d47f8522cbe0c2798c9e09ffd9e3c3660a680bc23500af93427ded759a00c1

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A183原PR #46保存loadout成员域已合并，开放43→42；下一批root审原47两提交14路径。全GUT2914/44837断言、175编译、Python387含1跳过和独立152次比较通过。12张原帧记录默认合法新游戏与冷Continue，四份7646字节存档全同，两进程EXIT0且窗口清空；仅有限保存回归，无完整玩法/视觉/人验。 A182严格来源校验与A9历史receipt保持，当前loadout域收紧不等于整套source/catalog或runtime素材准入；A165 HOLD/sourcefalse及完整视觉/生活环/Human边界保持。客栈楼梯/交互点、面板遮人、重复提示和战盘标题/连续动画证据仍欠缺。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-a9e0cf4a5e355ea145dd1cc7324df8ec2f10b7ca191f06f147a3101982f5b4b0

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `godot/labs/skeleton_lab/STATUS.md` added:3；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A183已合并保存loadout域，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-0363dc57ddd6e2b01fee17ac481718df1acec4d81b690668856593b3c07c7409

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `godot/labs/skeleton_lab/STATUS.md` added:7；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A183原[PR #46](https://github.com/ForTe13X/Jianghu/pull/46)已合并，实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` / tree `cb2eda4f50cdb03fd0bfbdee2081ea823b59b549`，候选 `f5494ce737fc82c425732a648fb0bbc1695cce8e` 保留输入main与原46双父历史。持久化player.loadout_id必须是BUILD_CHOICES精确字符串成员；合法成员独立于解锁进度，set_loadout仍经既有reducer校验行动时解锁。当前v7 hash-valid语义坏档由Main拒绝，无假Continue；v6迁移失败可按core既有规则回退较旧有效槽，不静默替换非法ID。未改core/schema/RNG/content/场景/素材；七路径变化，范围外1363个mode/blob保持。全GUT2914/2914、44837断言、89脚本；175编译零失败，Python387项含1跳过，适用静态/docs/facts/freshness通过。独立152次比较符合预期；迁移fixtures为合成测试，不冒称历史实档；来源套件18/214另列。普通合法新游戏→保存回菜单并退出→同一空白起始profile的独立进程选择继续当前位置→保存退出已留证；默认npc.qinghe.chen_yu套路、HP120及完整GameState/seed/RNG保持。新游戏、首次最终、冷读后和冷最终四份7646字节存档逐字节相同，SHA2561865f4307bf384e4b0d97b86b77596fca5f26ba04a36047ae9a68541cbf2a5c3。两进程EXIT0、窗口清空，原生日志无错误/警告；1370原始Git源码与242生成文件分列。12张未裁切原始窗口JPEG为2张429×271及10张1280×720，含边框，不称640客户端/DPI或连续动画证明。空缓存导入13条资源错误且EXIT0单独保留；无seed挑选、状态注入、存档改写/回灌或路线重试。仅默认合法build的有限保存冷读回归，未证明其他build的原生UI、非法存档原生拒绝或完整生活环；重复WASD提示仍可见，不提升视觉、美术或Human。 A182严格来源校验、七份素材/出处原字节与A9历史receipt保持；成员域收紧不准入runtime encounter或完整source/catalog。新增PR0、合并原46、单独关闭0，开放43→42；零托管checks不称CI PASS。下一批root审原47两提交14路径。客栈楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续path-contact-cue仍欠缺；A165美术HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a183-loadout-domain-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-1a17fb6a565d1151c1066f39d58d657b36c710e7b08d0fcfb5034a194de8a5b9

来源：`086ba3f9a8f847d55f9bee5147f1e333490f52e5` `godot/labs/skeleton_lab/STATUS.md` added:23；`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` 重审原PR #47技能v2 cue与空间carrier/replay闭集，原head `2d194cf66854dba33d144141a6958e45e84bf0b3` 保留，actual base `f5494ce737fc82c425732a648fb0bbc1695cce8e`，自身merge-base `dc43839ff7f01106162142ff6194531ac32e4bc1`。原47自身两提交14路径；本次隔离merge-tree exit1、四处文档冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/CONTRACT.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。仅依赖证明，不是派生树或runtime验收。下一批核两技能cue语义、战报carrier兼容/严格事件集合、旧来源receipt与消费者，并保留A182类型/跨文件来源校验和A183持久化成员域；breakout_focus另案。未授新实现租约。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题及连续path-contact-cue证据缺口。A165 HOLD/sourcefalse、完整source/catalog、生活环/视觉/Human NOT_RUN，原PR6与全部原分支/工作树保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-3f87c59ac73ba15091b696083e0f364739e04f17694cace6d935af1272b126c1

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/BACKLOG.md` added:3；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/BACKLOG.md` removed:3。

````text
## Current A184 — PR清理与后继范围 (2026-09-12)
````

### fragment-784c2bd9cde62327aa14e861ffd3064df10b46a4072dea7e0b73fc3e72fd4a35

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/BACKLOG.md` removed:25。

````text
- [ ] A183-P47 · Ready · owner root: root以实际main `37b5d5b33cea73d4366da28210eec2a1fbf4b5b0` 重审原PR #47技能v2 cue与空间carrier/replay闭集，原head `2d194cf66854dba33d144141a6958e45e84bf0b3` 保留，actual base `f5494ce737fc82c425732a648fb0bbc1695cce8e`，自身merge-base `dc43839ff7f01106162142ff6194531ac32e4bc1`。原47自身两提交14路径；本次隔离merge-tree exit1、四处文档冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/CONTRACT.md', 'CONFLICT (content): Merge conflict in godot/labs/combat_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md']。仅依赖证明，不是派生树或runtime验收。下一批核两技能cue语义、战报carrier兼容/严格事件集合、旧来源receipt与消费者，并保留A182类型/跨文件来源校验和A183持久化成员域；breakout_focus另案。未授新实现租约。root另负客栈楼梯图样/交互点、面板遮人、重复提示、战盘标题及连续path-contact-cue证据缺口。A165 HOLD/sourcefalse、完整source/catalog、生活环/视觉/Human NOT_RUN，原PR6与全部原分支/工作树保留。
````

### fragment-8f661380eff7da79f6b30a1ebaf109591b9c30937c1c2f5385ee48cfcb8ffade

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/BACKLOG.md` added:25。

````text
- [x] A184-P47: A184原[PR #47](https://github.com/ForTe13X/Jianghu/pull/47)已合并，实际main `7b738275c5e1c92931704840df1a54f397032a7b` / tree `715d73e850a1db31d1b6a0c6df4f42a9c3c3daa8`，候选 `99a37a2b843beb51ce0c97466160b84a88cc5bfe` 保留输入main与原47双父历史。雷音拳/奔雷刀提升为既有SkillDef v2并加入两条工程cue映射，gameplay字段未变；保留R10全局cue与全部spatial wave/slot校验，固定语料测试只作补充。control/oneshot两carrier与legacy报告/RNG保持通过；breakout仍拒绝。Replay闭集和报告内对应检查不代表任意一致篡改的目录真实性，producer拒绝本次四个换cue反例；这是既有消费边界，不让renderer猜测或重算。14路径变化，1356个范围外mode/blob保持；全GUT2920/2920、45710断言、89脚本，175编译零失败，Python387含1跳过及适用静态/docs/facts/freshness通过。五目标187/4917断言；独立96次比较另列。原生普通输入默认陈羽：一次 NewGame、一次自愿切磋，16回合自然胜局；回镇气血12/120。独立冷启动继续后完整战后存档字节一致，胜1负0、战斗数1、next_seed仅增加1，world RNG游标不变。两进程退出0、原生日志无警告错误；74张原始编码帧（72张1280×720、2张429×271，含窗框）和1370份源码/242生成文件已核验。仅默认战斗与保存/冷读回归；新增control/oneshot cue原生覆盖未确认，连续路径/接触/瞬时动画未完整采样，640客户端未验证，完整视觉与Human未验收。首次资源导入13条引导错误单独保留，不混同原生日志。 范围更正：自愿切磋为legacy duel；操作包原spatial措辞失准并保留，空间战斗原生回归NOT_RUN。 A182严格来源绑定、A183loadout域与A9原字节receipt保持；两新cue仅工程placeholder，不准入sprite/FX、完整source/catalog或运行时素材。新增PR0、合并原47、单独关闭0，开放42→41；零托管checks不称CI PASS。下一批root审原48四提交九路径。楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续动画仍欠缺；A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a184-spatial-cue-20260912/DELIVERED.json)。
- [ ] A184-P48 · Ready · owner root: root以实际main `7b738275c5e1c92931704840df1a54f397032a7b` 重审原PR #48的Town/Journal/theme与生活动作UI消费者，原head `872f74c41d41224151b001bb7ac94f5b866883f1` 保留，actual base `99a37a2b843beb51ce0c97466160b84a88cc5bfe`，自身merge-base `2d194cf66854dba33d144141a6958e45e84bf0b3`。原48自身四提交九路径；隔离merge-tree exit1、四处冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/screens/qinghe_town/qinghe_journal.gd', 'CONFLICT (content): Merge conflict in godot/tests/unit/test_qinghe_town_living_actions.gd']。Journal代码和生活动作测试必须保留已交付事务单次意图、实时可用性、屋顶/方向与保存域规则，不覆盖旧分支或照搬旧绿色报告；重验真实入口、隐藏/脱树/陈旧意图拒绝、显示层只读和普通原生路径。此为依赖证明，不是48采用或新实现租约。root另负楼梯图样/真实交互点、面板遮人、重复提示、战盘标题和连续path/contact/cue证据；breakout空间语义另案。A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN，原PR6及全部旧分支/工作树/封包保留。
````

### fragment-30b2bad3f6e91c53abfcda09c1dcaf99843b661c27bbdd980475552892e294b3

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/BACKLOG.md` added:31；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` removed:32。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR #48四提交九路径UI消费者的独立范围，参考补齐及入口后继范围列Following；历史段不构成当前派发。
````

### fragment-110b81950003f9e1cea74baae69769adaa36837c408272f98bb4287bb88252bd

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` added:3；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A184 空间cue闭合交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-77ab90e9c4952e958ea8bbcb428b8bc5938f6d290739791ffb6f51fc0e4482f5

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` added:5。

````text
- Current: A184原[PR #47](https://github.com/ForTe13X/Jianghu/pull/47)已合并，实际main `7b738275c5e1c92931704840df1a54f397032a7b` / tree `715d73e850a1db31d1b6a0c6df4f42a9c3c3daa8`，候选 `99a37a2b843beb51ce0c97466160b84a88cc5bfe` 保留输入main与原47双父历史。雷音拳/奔雷刀提升为既有SkillDef v2并加入两条工程cue映射，gameplay字段未变；保留R10全局cue与全部spatial wave/slot校验，固定语料测试只作补充。control/oneshot两carrier与legacy报告/RNG保持通过；breakout仍拒绝。Replay闭集和报告内对应检查不代表任意一致篡改的目录真实性，producer拒绝本次四个换cue反例；这是既有消费边界，不让renderer猜测或重算。14路径变化，1356个范围外mode/blob保持；全GUT2920/2920、45710断言、89脚本，175编译零失败，Python387含1跳过及适用静态/docs/facts/freshness通过。五目标187/4917断言；独立96次比较另列。原生普通输入默认陈羽：一次 NewGame、一次自愿切磋，16回合自然胜局；回镇气血12/120。独立冷启动继续后完整战后存档字节一致，胜1负0、战斗数1、next_seed仅增加1，world RNG游标不变。两进程退出0、原生日志无警告错误；74张原始编码帧（72张1280×720、2张429×271，含窗框）和1370份源码/242生成文件已核验。仅默认战斗与保存/冷读回归；新增control/oneshot cue原生覆盖未确认，连续路径/接触/瞬时动画未完整采样，640客户端未验证，完整视觉与Human未验收。首次资源导入13条引导错误单独保留，不混同原生日志。 范围更正：自愿切磋为legacy duel；操作包原spatial措辞失准并保留，空间战斗原生回归NOT_RUN。 A182严格来源绑定、A183loadout域与A9原字节receipt保持；两新cue仅工程placeholder，不准入sprite/FX、完整source/catalog或运行时素材。新增PR0、合并原47、单独关闭0，开放42→41；零托管checks不称CI PASS。下一批root审原48四提交九路径。楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续动画仍欠缺；A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a184-spatial-cue-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
- Baseline: `df41c9cd41a73c88382fb4bceb8f815317844782` / tree `1513788044e41776afc7eae759254aa4e9a52577`；隔离分支 `codex/qinghe-art-anchor-progress-a113`。这是A113历史输入基线；A165输入为 `0ff965cbb0b5fd729001235c637ce2353e34067b` / tree `e042ec997c82f2e1452ee9b2dd3803889a8b41ff`，继续复用现有隔离分支与Draft PR #87。 A184文档输入为 `086ba3f9a8f847d55f9bee5147f1e333490f52e5` / tree `d3485c1a2b3a15a742cebc39140f123c3dd7ee36`；这是文档分支输入，与真实main分开记录，不表示PR #87已进入main。
````

### fragment-8f883c4943bab271085fe08a30609b45fd012f93690ad453399b3720b670eab9

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` added:9；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: root以实际main `7b738275c5e1c92931704840df1a54f397032a7b` 重审原PR #48的Town/Journal/theme与生活动作UI消费者，原head `872f74c41d41224151b001bb7ac94f5b866883f1` 保留，actual base `99a37a2b843beb51ce0c97466160b84a88cc5bfe`，自身merge-base `2d194cf66854dba33d144141a6958e45e84bf0b3`。原48自身四提交九路径；隔离merge-tree exit1、四处冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/screens/qinghe_town/qinghe_journal.gd', 'CONFLICT (content): Merge conflict in godot/tests/unit/test_qinghe_town_living_actions.gd']。Journal代码和生活动作测试必须保留已交付事务单次意图、实时可用性、屋顶/方向与保存域规则，不覆盖旧分支或照搬旧绿色报告；重验真实入口、隐藏/脱树/陈旧意图拒绝、显示层只读和普通原生路径。此为依赖证明，不是48采用或新实现租约。root另负楼梯图样/真实交互点、面板遮人、重复提示、战盘标题和连续path/contact/cue证据；breakout空间语义另案。A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN，原PR6及全部旧分支/工作树/封包保留。
````

### fragment-7aefb212d46cda15e1e7e300b9277a13173bc933e7cb8127fbba91221ab6d761

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/EXEC_PLAN.md` added:12；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原104工作树及9dirtyWT内97条记录（95WIP+2旧UID）、全部旧对象保留，新增第105隔离候选；root独占源码/Git/五入口。combat STATUS旧A179待办标明历史，三处已通过测试的旧待验证文字已修正并保留原证据。方法索引沿用已有相关条目，本轮无重复新增；不删原分支、工作树或证据。
````

### fragment-59f15d63487910aba608604b020bc563e9267006a5a1f8b573aac662f862e220

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。下方保留制作与验收规则；当前结果、证据、限制和历史入口统一见[美术当前进度](FOUR_GAME_ART_SYNTHESIS.md)，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A184原PR #47空间技能cue已合并，开放42→41；下一批root审原48四提交九路径UI范围。全GUT2920/45710断言、175编译、Python387含1跳过和独立96次比较通过。默认一次切磋胜局，气血12/120及完整战后状态冷读一致；新增cue原生覆盖未确认 本次为legacy自愿切磋，空间战斗原生回归NOT_RUN。 保留R10、A182来源绑定、A183loadout域及A9历史receipt；两新cue为工程placeholder语义映射，不构成sprite/FX或运行时素材准入。A165 HOLD/sourcefalse及完整视觉/生活环/Human边界保持。楼梯/交互点、面板遮人、重复提示和战盘标题/连续动画证据仍欠缺。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-9e64cf2301b1558eea2bde46ca939003da7bf6e12cec81fdf69c7ec2d1e7d23f

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。此处为美术当前进度入口；方向与制作规则见下方正文，实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。 A184原PR #47空间技能cue已合并，开放42→41；下一批root审原48四提交九路径UI范围。全GUT2920/45710断言、175编译、Python387含1跳过和独立96次比较通过。默认一次切磋胜局，气血12/120及完整战后状态冷读一致；新增cue原生覆盖未确认 本次为legacy自愿切磋，空间战斗原生回归NOT_RUN。 保留R10、A182来源绑定、A183loadout域及A9历史receipt；两新cue为工程placeholder语义映射，不构成sprite/FX或运行时素材准入。A165 HOLD/sourcefalse及完整视觉/生活环/Human边界保持。楼梯/交互点、面板遮人、重复提示和战盘标题/连续动画证据仍欠缺。美术入口提案仍列Following、尚未派发；以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-912a692d5583283fc3c583d89d9f52119ea93a45d9019ede81fdccd2760254c0

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `godot/labs/skeleton_lab/STATUS.md` added:3；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A184已合并空间cue闭合，见当前结果；美术及Human分别记录。A165受限代码、另授一次三PNG诊断及实际像素/原尺寸审查完成；932不透明位置、两态各1125项/932位置改变和九旧源保持。灰石基可见，窄叶/柱、重梁、默认暗板及进入态木架读法仍未闭合；技术一致不等于视觉或源采用通过。
````

### fragment-e1de891071e9e75e6b70547be02ac5f43e8ff6d0a8ea266da23744c4f61fd42d

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `godot/labs/skeleton_lab/STATUS.md` added:7；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A184原[PR #47](https://github.com/ForTe13X/Jianghu/pull/47)已合并，实际main `7b738275c5e1c92931704840df1a54f397032a7b` / tree `715d73e850a1db31d1b6a0c6df4f42a9c3c3daa8`，候选 `99a37a2b843beb51ce0c97466160b84a88cc5bfe` 保留输入main与原47双父历史。雷音拳/奔雷刀提升为既有SkillDef v2并加入两条工程cue映射，gameplay字段未变；保留R10全局cue与全部spatial wave/slot校验，固定语料测试只作补充。control/oneshot两carrier与legacy报告/RNG保持通过；breakout仍拒绝。Replay闭集和报告内对应检查不代表任意一致篡改的目录真实性，producer拒绝本次四个换cue反例；这是既有消费边界，不让renderer猜测或重算。14路径变化，1356个范围外mode/blob保持；全GUT2920/2920、45710断言、89脚本，175编译零失败，Python387含1跳过及适用静态/docs/facts/freshness通过。五目标187/4917断言；独立96次比较另列。原生普通输入默认陈羽：一次 NewGame、一次自愿切磋，16回合自然胜局；回镇气血12/120。独立冷启动继续后完整战后存档字节一致，胜1负0、战斗数1、next_seed仅增加1，world RNG游标不变。两进程退出0、原生日志无警告错误；74张原始编码帧（72张1280×720、2张429×271，含窗框）和1370份源码/242生成文件已核验。仅默认战斗与保存/冷读回归；新增control/oneshot cue原生覆盖未确认，连续路径/接触/瞬时动画未完整采样，640客户端未验证，完整视觉与Human未验收。首次资源导入13条引导错误单独保留，不混同原生日志。 范围更正：自愿切磋为legacy duel；操作包原spatial措辞失准并保留，空间战斗原生回归NOT_RUN。 A182严格来源绑定、A183loadout域与A9原字节receipt保持；两新cue仅工程placeholder，不准入sprite/FX、完整source/catalog或运行时素材。新增PR0、合并原47、单独关闭0，开放42→41；零托管checks不称CI PASS。下一批root审原48四提交九路径。楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续动画仍欠缺；A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a184-spatial-cue-20260912/DELIVERED.json)。 A170/A171/A172既有工程交付仍见BACKLOG已完成项；美术记录如下。
````

### fragment-45179410628e5640a647d0d461cdc95297eb77b02fe56d7290bdccb24b5db583

来源：`c6d3e39ed3548d6e21081a7a0ce02d7ff710ea25` `godot/labs/skeleton_lab/STATUS.md` added:23；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：root以实际main `7b738275c5e1c92931704840df1a54f397032a7b` 重审原PR #48的Town/Journal/theme与生活动作UI消费者，原head `872f74c41d41224151b001bb7ac94f5b866883f1` 保留，actual base `99a37a2b843beb51ce0c97466160b84a88cc5bfe`，自身merge-base `2d194cf66854dba33d144141a6958e45e84bf0b3`。原48自身四提交九路径；隔离merge-tree exit1、四处冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/screens/qinghe_town/qinghe_journal.gd', 'CONFLICT (content): Merge conflict in godot/tests/unit/test_qinghe_town_living_actions.gd']。Journal代码和生活动作测试必须保留已交付事务单次意图、实时可用性、屋顶/方向与保存域规则，不覆盖旧分支或照搬旧绿色报告；重验真实入口、隐藏/脱树/陈旧意图拒绝、显示层只读和普通原生路径。此为依赖证明，不是48采用或新实现租约。root另负楼梯图样/真实交互点、面板遮人、重复提示、战盘标题和连续path/contact/cue证据；breakout空间语义另案。A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN，原PR6及全部旧分支/工作树/封包保留。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案：优先解决默认暗门板与固定开放折叶、真实门路的关系，并明确进入态保留框架的用途。由独立契约/REFUTE先审职责及反例；现行连接器、地面和旧源职责在新范围通过前保持，不在本轮改几何、颜色、标记或再出图。 在独立通过的有限状态/消费者范围下，再决定必要的几何、色纹或绘图后继，逐项核对完整源、旧前缀、真实遮挡及原尺寸两态，不继承A165已消费授权。历史适用性、精细材质、左板第二种不同用途、整体官署身份、完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。 root负责文档/Git和优先PR修订，入口状态范围列Following；美术作者已封存STOP，独立REFUTE完成代码/实际图像审查后待命，Git QA按新鲜精确提交执行发布前核验；作者、独立REFUTE和Git QA分开复核。
````

### fragment-0f1c49210972e2e0bc31a091bb25342bce2c03863de8272326991c5c77a178a0

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/BACKLOG.md` added:3；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` removed:3。

````text
## Current A185 — PR清理与后继范围 (2026-09-12)
````

### fragment-f9a26be514292a49e2349d88ba133df08a7571addc40a8c3beb0bcdf26da257e

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/BACKLOG.md` added:8；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` removed:8。

````text
- [x] A185-P48: A185原[PR #48](https://github.com/ForTe13X/Jianghu/pull/48)已合并，实际main `e69514722430312f634bf0a131cae5bb0754ef71` / tree `41b22091befd8ba359dcce8a53162a2278419fdb`，候选 `bbd206cf30ed965e5a36df214d1fa5fd80f1e32b` 保留输入main与原48双父历史。Town收为44px状态条与84px上下文页；Journal七页，Travel/Ledger分离，完整回执长hash换行。保留A181严格布尔、live DTO/locality复验、隐藏/脱树/待删除、终止态拒绝及键控意图单次消费；Living仅tea/rest/market，Travel仅exit。全GUT2925/2925、45789断言、89脚本；175编译零失败，Python387含1跳过，独立REFUTE 24/24、377断言。本机会话无原生app inventory且Sky RPC未配置，0截图、原生视觉/Human NOT_RUN，不继承旧head截图。开放41→40；零托管checks不称CI PASS。下一批原PR49自身仍为2提交4新增路径；按旧栈直接与新main比较会虚增67路径，须提取自身范围后重验。楼梯/真实交互点、面板遮人、Ledger真实窗口长行、重复提示、完整生活环与战盘连续动画仍欠缺；A165 HOLD/sourcefalse保持。 见[技术封包](D:/Documents/Dev/Jianghu-outputs/qinghe-a185-contract-refute-20260912/FINAL_TECHNICAL_REVIEW.json)、[原生NOT_RUN记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a185-native-capture-20260912/RESULT.json)及[PR48](https://github.com/ForTe13X/Jianghu/pull/48)。
````

### fragment-b143bc748e1a601e034f16163b246e16951f64365bbf059fc4f7c88ee988cf35

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` added:3；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A185 稀疏Town chrome交付；复用QINGHE-ART-ANCHOR-PROGRESS-A113文档分支）
````

### fragment-06fde2eebb052b5cc7f5b94df19b7ec4abf5a9f0767223f27d14b0a15e82b3c6

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A184原[PR #47](https://github.com/ForTe13X/Jianghu/pull/47)已合并，实际main `7b738275c5e1c92931704840df1a54f397032a7b` / tree `715d73e850a1db31d1b6a0c6df4f42a9c3c3daa8`，候选 `99a37a2b843beb51ce0c97466160b84a88cc5bfe` 保留输入main与原47双父历史。雷音拳/奔雷刀提升为既有SkillDef v2并加入两条工程cue映射，gameplay字段未变；保留R10全局cue与全部spatial wave/slot校验，固定语料测试只作补充。control/oneshot两carrier与legacy报告/RNG保持通过；breakout仍拒绝。Replay闭集和报告内对应检查不代表任意一致篡改的目录真实性，producer拒绝本次四个换cue反例；这是既有消费边界，不让renderer猜测或重算。14路径变化，1356个范围外mode/blob保持；全GUT2920/2920、45710断言、89脚本，175编译零失败，Python387含1跳过及适用静态/docs/facts/freshness通过。五目标187/4917断言；独立96次比较另列。原生普通输入默认陈羽：一次 NewGame、一次自愿切磋，16回合自然胜局；回镇气血12/120。独立冷启动继续后完整战后存档字节一致，胜1负0、战斗数1、next_seed仅增加1，world RNG游标不变。两进程退出0、原生日志无警告错误；74张原始编码帧（72张1280×720、2张429×271，含窗框）和1370份源码/242生成文件已核验。仅默认战斗与保存/冷读回归；新增control/oneshot cue原生覆盖未确认，连续路径/接触/瞬时动画未完整采样，640客户端未验证，完整视觉与Human未验收。首次资源导入13条引导错误单独保留，不混同原生日志。 范围更正：自愿切磋为legacy duel；操作包原spatial措辞失准并保留，空间战斗原生回归NOT_RUN。 A182严格来源绑定、A183loadout域与A9原字节receipt保持；两新cue仅工程placeholder，不准入sprite/FX、完整source/catalog或运行时素材。新增PR0、合并原47、单独关闭0，开放42→41；零托管checks不称CI PASS。下一批root审原48四提交九路径。楼梯/真实交互点、面板遮人、重复提示和战盘标题/连续动画仍欠缺；A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN。见[实际交付](D:/Documents/Dev/Jianghu-outputs/qinghe-a184-spatial-cue-20260912/DELIVERED.json)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
````

### fragment-77d5a2f94c5a50447c6937ee8af87394adeb28d0c74cc4d76adcd4a59ad8e7e9

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` added:5；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A185原[PR #48](https://github.com/ForTe13X/Jianghu/pull/48)已合并，实际main `e69514722430312f634bf0a131cae5bb0754ef71` / tree `41b22091befd8ba359dcce8a53162a2278419fdb`，候选 `bbd206cf30ed965e5a36df214d1fa5fd80f1e32b` 保留输入main与原48双父历史。Town收为44px状态条与84px上下文页；Journal七页，Travel/Ledger分离，完整回执长hash换行。保留A181严格布尔、live DTO/locality复验、隐藏/脱树/待删除、终止态拒绝及键控意图单次消费；Living仅tea/rest/market，Travel仅exit。全GUT2925/2925、45789断言、89脚本；175编译零失败，Python387含1跳过，独立REFUTE 24/24、377断言。本机会话无原生app inventory且Sky RPC未配置，0截图、原生视觉/Human NOT_RUN，不继承旧head截图。开放41→40；零托管checks不称CI PASS。下一批原PR49自身仍为2提交4新增路径；按旧栈直接与新main比较会虚增67路径，须提取自身范围后重验。楼梯/真实交互点、面板遮人、Ledger真实窗口长行、重复提示、完整生活环与战盘连续动画仍欠缺；A165 HOLD/sourcefalse保持。 见[本轮输出](D:/Documents/Dev/Jianghu-outputs/qinghe-a185-town-sparse-chrome-20260912)。 A170/A171/A172工程与原生交付见BACKLOG已完成项。
````

### fragment-204a29dd0ad44c8f1fa831b10186161c55adf9933b04f525f2bfbfd7d8685572

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` added:9；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root: 以新main `e69514722430312f634bf0a131cae5bb0754ef71` 重审原PR #49；其原head `5d7819b1844b42677419d34dfb47d73eb0b3f21a`、自身merge-base `872f74c41d41224151b001bb7ac94f5b866883f1`，独有2提交4新增路径。旧栈head直接对新main显示67路径/大量删除是堆栈漂移，不是49自身范围；下一棒须隔离移植四路径并重验runtime visual admission的fail-closed契约、真实来源和消费者边界，不自动继承原48或A165视觉结论。
````

### fragment-50d222f545fe459c7846a44291a55b231003423af87fe0fd53315ff90d4fb43a

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/EXEC_PLAN.md` added:12；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原105工作树及9dirtyWT内97条记录（95WIP+2旧UID）、全部旧对象保留，新增第106隔离候选；root独占源码/Git/五入口。A185 Git QA误写14个未引用对象已披露并保留，未改ref/index/worktree/PR。方法索引沿用已有相关条目，本轮无重复新增；不删原分支、工作树或证据。
````

### fragment-e6c82b5fb3d5ba95d8ef75e522fb0600d3ecc109864a994044bd30299f69e962

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-12。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。当前A185原PR #48已合并，开放41→40；Town稀疏chrome、七页Journal及Travel/Ledger分离已通过自动门与独立技术反证。本轮原生能力不可用，0截图，84px页面遮挡、Ledger长行真实窗口可见性、完整生活环、整体视觉和Human均未验收；不得继承旧head截图。A165 HOLD/sourcefalse、R10、严格来源绑定与loadout域保持。下一批仅重审原49自身2提交4新增路径；美术入口提案仍列Following、尚未派发。实际派发以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-6893e11082034d04db125ea0b831c163f1be924eac4efa51ea4cec8c4518f19f

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `godot/labs/skeleton_lab/STATUS.md` added:3；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-12。A185已合并稀疏Town chrome；自动门与独立技术反证通过，原生因能力不可用为0截图/NOT_RUN。A165入口诊断与美术HOLD/sourcefalse继续分别记录。
````

### fragment-ad645eb71dd2094017d73e5d107d19b1678d8d0c1ba295563279e4dba75a5af0

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `godot/labs/skeleton_lab/STATUS.md` added:7；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A185原[PR #48](https://github.com/ForTe13X/Jianghu/pull/48)已合并，实际main `e69514722430312f634bf0a131cae5bb0754ef71` / tree `41b22091befd8ba359dcce8a53162a2278419fdb`，候选 `bbd206cf30ed965e5a36df214d1fa5fd80f1e32b` 保留输入main与原48双父历史。Town收为44px状态条与84px上下文页；Journal七页，Travel/Ledger分离，完整回执长hash换行。保留A181严格布尔、live DTO/locality复验、隐藏/脱树/待删除、终止态拒绝及键控意图单次消费；Living仅tea/rest/market，Travel仅exit。全GUT2925/2925、45789断言、89脚本；175编译零失败，Python387含1跳过，独立REFUTE 24/24、377断言。本机会话无原生app inventory且Sky RPC未配置，0截图、原生视觉/Human NOT_RUN，不继承旧head截图。开放41→40；零托管checks不称CI PASS。下一批原PR49自身仍为2提交4新增路径；按旧栈直接与新main比较会虚增67路径，须提取自身范围后重验。楼梯/真实交互点、面板遮人、Ledger真实窗口长行、重复提示、完整生活环与战盘连续动画仍欠缺；A165 HOLD/sourcefalse保持。 见[实际PR](https://github.com/ForTe13X/Jianghu/pull/48)与[原生NOT_RUN记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a185-native-capture-20260912/RESULT.json)。
````

### fragment-b172fac10b9633395730b07710beec40a0e3aa008b81e6e4249666ffc88f3da3

来源：`426d49ac81fe47839b23e385fcbcb71cd9bbe30f` `godot/labs/skeleton_lab/STATUS.md` added:23；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：A185原PR #48已以精确候选完成，实际main为 `e69514722430312f634bf0a131cae5bb0754ef71` / tree `41b22091befd8ba359dcce8a53162a2278419fdb`；自动门与独立技术复核通过，原生0截图/NOT_RUN和美术/Human边界保持。下一批仅在新隔离树重审原PR #49自身2提交4个新增路径；旧栈head直接与新main比较的67路径是stack drift，不作为49范围，不继承原48或A165视觉结论。 Following（尚未派发）：后续另立单一入口状态/消费者修订提案，先解决默认暗门板、固定开放折叶与真实门路关系；现行连接器、地面和旧源职责在新范围通过前保持。完整source/catalog、人物净空/运动、真实运行时与Human继续分别验收。root负责文档/Git和优先PR修订；美术作者保持STOP，独立REFUTE与Git QA继续分离。
````

### fragment-7c1f135c1be77731ec912ae49dd7d485030c2c0271ae006b565ee97481f0db27

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` added:3；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` removed:3。

````text
## Current A186 — PR清理与后继范围 (2026-09-13)
````

### fragment-1c695eb9dccd4680bb3dc3bb9083406c70851ef8f1d02c482691461ca7a86b24

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` added:5。

````text
- [x] A186-P49: A186原[PR #49](https://github.com/ForTe13X/Jianghu/pull/49)已合并；实际main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e` / tree `5841e47a3b0eecdfd4ef0385ebda92a78b3c6656`，候选 `d17b2ec1a81db1635dcc3b3725ff790ed02df744` 保留原49历史。修复detached Town素材准入器四个错误放行：区域/帧边界溢出、错误标量转换及import布尔/整数比较异常。全GUT2942/2942、46256断言、90脚本；177编译、Python387含1跳过、专用17/467及独立合法基线/四反例通过。开放40→39；零托管checks不称CI PASS。未绑定任何素材，无新增原生/视觉/Human验收；A185原生NOT_RUN、A165 HOLD/sourcefalse保持。
````

### fragment-ab040fd6b7c6985c10e6ba9237bfe7eeab0d647b0b0c3fdbf881a86a00f790bb

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` added:9。

````text
- [x] A185-P48: A185原[PR #48](https://github.com/ForTe13X/Jianghu/pull/48)已合并，实际main `e69514722430312f634bf0a131cae5bb0754ef71` / tree `41b22091befd8ba359dcce8a53162a2278419fdb`，候选 `bbd206cf30ed965e5a36df214d1fa5fd80f1e32b` 保留输入main与原48双父历史。Town收为44px状态条与84px上下文页；Journal七页，Travel/Ledger分离，完整回执长hash换行。保留A181严格布尔、live DTO/locality复验、隐藏/脱树/待删除、终止态拒绝及键控意图单次消费；Living仅tea/rest/market，Travel仅exit。全GUT2925/2925、45789断言、89脚本；175编译零失败，Python387含1跳过，独立REFUTE 24/24、377断言。本机会话无原生app inventory且Sky RPC未配置，0截图、原生视觉/Human NOT_RUN，不继承旧head截图。开放41→40；零托管checks不称CI PASS。当时下一批为原PR49（现已由A186完成），其自身为2提交4新增路径；按旧栈直接与新main比较会虚增67路径，须提取自身范围后重验。楼梯/真实交互点、面板遮人、Ledger真实窗口长行、重复提示、完整生活环与战盘连续动画仍欠缺；A165 HOLD/sourcefalse保持。 见[技术封包](D:/Documents/Dev/Jianghu-outputs/qinghe-a185-contract-refute-20260912/FINAL_TECHNICAL_REVIEW.json)、[原生NOT_RUN记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a185-native-capture-20260912/RESULT.json)及[PR48](https://github.com/ForTe13X/Jianghu/pull/48)。
````

### fragment-e5bdc67c540566d42da23257d34d7467ed1ca9f80e81ce601b7bf473ebc6f670

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` removed:27。

````text
- [ ] A184-P48 · Ready · owner root: root以实际main `7b738275c5e1c92931704840df1a54f397032a7b` 重审原PR #48的Town/Journal/theme与生活动作UI消费者，原head `872f74c41d41224151b001bb7ac94f5b866883f1` 保留，actual base `99a37a2b843beb51ce0c97466160b84a88cc5bfe`，自身merge-base `2d194cf66854dba33d144141a6958e45e84bf0b3`。原48自身四提交九路径；隔离merge-tree exit1、四处冲突：['CONFLICT (content): Merge conflict in docs/EXEC_PLAN.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/STATUS.md', 'CONFLICT (content): Merge conflict in godot/labs/skeleton_lab/screens/qinghe_town/qinghe_journal.gd', 'CONFLICT (content): Merge conflict in godot/tests/unit/test_qinghe_town_living_actions.gd']。Journal代码和生活动作测试必须保留已交付事务单次意图、实时可用性、屋顶/方向与保存域规则，不覆盖旧分支或照搬旧绿色报告；重验真实入口、隐藏/脱树/陈旧意图拒绝、显示层只读和普通原生路径。此为依赖证明，不是48采用或新实现租约。root另负楼梯图样/真实交互点、面板遮人、重复提示、战盘标题和连续path/contact/cue证据；breakout空间语义另案。A165 HOLD/sourcefalse、完整生活环/视觉/Human NOT_RUN，原PR6及全部旧分支/工作树/封包保留。
````

### fragment-4c1db1792aaede00b865f37142622be6d9d8fd248f826597203c14ea12af3dce

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` added:28。

````text
- [x] A184-P48（历史派发，已由A185完成）：原48四提交九路径已整合并合并，详见上方A185-P48记录；旧冲突不再是当前阻塞。
- [ ] A186-P50 · Ready · owner root：以main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e` 隔离重审head `268f0ff91fb28a8c1064aa370be40db2ed778325` 的自身两提交七路径detached catalog，保留A186严格拒绝与不绑定素材边界。
````

### fragment-d1a9f4be3332a6c47ec94c287732210b908f748886cac348bff34dd73a41662f

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/BACKLOG.md` added:34；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` removed:34。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR50的两提交七路径detached catalog整合；入口美术提案保持Following，历史段不构成当前派发。
````

### fragment-3e13553452a6dc1a0610aeb178453a107c028d99d26297a8d91a48ac834c0839

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` added:3；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A186 原49准入修复交付；复用既有PR87）
````

### fragment-f7c48598af70d9d714abecdec9f7719de3c34fcde334403766f11a924dde1650

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` added:5；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A186原[PR #49](https://github.com/ForTe13X/Jianghu/pull/49)已合并；实际main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e` / tree `5841e47a3b0eecdfd4ef0385ebda92a78b3c6656`，候选 `d17b2ec1a81db1635dcc3b3725ff790ed02df744` 保留原49历史。修复detached Town素材准入器四个错误放行：区域/帧边界溢出、错误标量转换及import布尔/整数比较异常。全GUT2942/2942、46256断言、90脚本；177编译、Python387含1跳过、专用17/467及独立合法基线/四反例通过。开放40→39；零托管checks不称CI PASS。未绑定任何素材，无新增原生/视觉/Human验收；A185原生NOT_RUN、A165 HOLD/sourcefalse保持。
````

### fragment-306b20fc83e2c180a91c4b358d85f4e0e2123d906146a997bff8dbbc03936119

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` added:9；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root：在新main上隔离重审原PR50，head `268f0ff91fb28a8c1064aa370be40db2ed778325`；自身两提交七路径包含detached catalog、测试及公共契约。必须保留A186拒绝边界并复核完整source/catalog与消费者分界；旧栈差异不等于自身范围，不级联采用。
````

### fragment-e0d8a3d50596c63a90ed9d1e8e405325f23a65732a73de13f421763f5c76f397

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/EXEC_PLAN.md` added:12；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原106工作树/原9dirty97条记录保留，新增第107隔离候选。八个生成UID移入本轮outputs留存；root独占共享Git/文档。M07补充封存后禁止更新成员；M11补充GUT参数与实际计数复核。
````

### fragment-d3f1cff0f99fa6e915986a4bfd4a4a43401924799cc8ed118c8b9cca214e1579

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A186原[PR #49](https://github.com/ForTe13X/Jianghu/pull/49)已合并；实际main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e` / tree `5841e47a3b0eecdfd4ef0385ebda92a78b3c6656`，候选 `d17b2ec1a81db1635dcc3b3725ff790ed02df744` 保留原49历史。修复detached Town素材准入器四个错误放行：区域/帧边界溢出、错误标量转换及import布尔/整数比较异常。全GUT2942/2942、46256断言、90脚本；177编译、Python387含1跳过、专用17/467及独立合法基线/四反例通过。开放40→39；零托管checks不称CI PASS。未绑定任何素材，无新增原生/视觉/Human验收；A185原生NOT_RUN、A165 HOLD/sourcefalse保持。 下一棒原50 detached catalog；入口美术提案未派发，完整来源和原尺寸视觉仍须分别验收。执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-e29a7b8b60455c35f72bd6ac4b026b120e3ff20ceb5063c301b9e1a3127eef59

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `godot/labs/skeleton_lab/STATUS.md` added:3；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A186原49技术准入修复已交付；无新增素材或视觉采用。
````

### fragment-80c5f482717f045c8b5f532ba0dbf75eac013251e52c57d011f656db10c19db3

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `godot/labs/skeleton_lab/STATUS.md` added:7；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A186原[PR #49](https://github.com/ForTe13X/Jianghu/pull/49)已合并；实际main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e` / tree `5841e47a3b0eecdfd4ef0385ebda92a78b3c6656`，候选 `d17b2ec1a81db1635dcc3b3725ff790ed02df744` 保留原49历史。修复detached Town素材准入器四个错误放行：区域/帧边界溢出、错误标量转换及import布尔/整数比较异常。全GUT2942/2942、46256断言、90脚本；177编译、Python387含1跳过、专用17/467及独立合法基线/四反例通过。开放40→39；零托管checks不称CI PASS。未绑定任何素材，无新增原生/视觉/Human验收；A185原生NOT_RUN、A165 HOLD/sourcefalse保持。
````

### fragment-a5eb59230a33d372672a4143f6d78457de389a62d3907fd45b596f47abcbce42

来源：`337acc4e4d56bc65e4f110b22468982b6f0a4b96` `godot/labs/skeleton_lab/STATUS.md` added:23；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：在新main上隔离重审原PR50，head `268f0ff91fb28a8c1064aa370be40db2ed778325`；自身两提交七路径包含detached catalog、测试及公共契约。必须保留A186拒绝边界并复核完整source/catalog与消费者分界；旧栈差异不等于自身范围，不级联采用。 Following：美术入口提案尚未派发；A165 HOLD/sourcefalse与完整生活环/原生/Human验收分别保留。
````

### fragment-38d0ef05d7294690baf58adce858bb8e07992760aa9afcc208e31432d0f8e50f

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` added:3；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` removed:3。

````text
## Current A187 — PR清理与后继范围 (2026-09-13)
````

### fragment-4c29b47a131c8c91efe9f8d1df871f3058e149bbfd4f22f938e2be2a14099e6d

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` added:5。

````text
- [x] A187-P50: A187原[PR #50](https://github.com/ForTe13X/Jianghu/pull/50)已合并；实际main `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`，候选 `5e2bef97d886b1d0b857c8cfd3852d8318854fdf` 保留原50历史。detached catalog新增类型拒绝顺序保护，修复错误成员导致异常/空错误列表与两处回执hash比较异常；A14保持主线原样。全GUT2962/2962、47296断言、91脚本；catalog20/20、179编译、Python387含1跳过、七项静态门及独立32例/两回执反例通过。开放39→38；零托管checks不称CI PASS。生产pin仍空，未加载或绑定真实素材；A1来源闭合、原生/视觉/Human未通过，A165 HOLD/sourcefalse保持。
````

### fragment-69d97725e76138c4a4eb5a77c6e5e6c2458c9e5ec724718e0c9306b6fc6e110f

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` removed:29。

````text
- [ ] A186-P50 · Ready · owner root：以main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e` 隔离重审head `268f0ff91fb28a8c1064aa370be40db2ed778325` 的自身两提交七路径detached catalog，保留A186严格拒绝与不绑定素材边界。
````

### fragment-d1e0e0ef969252cecc01ce8c38bcdee3bd1495f0e3ebe936412db5a8ccdbcc62

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` added:30；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` removed:30。

````text
- [ ] A187-P51 · Ready · owner root：在实际main `8e2f126be34850a5397c63498d45c01966612686` 隔离重审原PR51，head `8e6abc4d1cbee736d298ba45cc86451884478a32`；自身两提交十路径为scene-first Town HUD/Journal及测试/契约。保留当前输入、意图单次消费及拒绝边界，重算全部消费者差异，不级联采用旧结果。
````

### fragment-2fa9ab9762608b65b0ffdc51dc1e6abd28b40d0d226ddebc04cdbf463aca2e10

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/BACKLOG.md` added:35；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` removed:35。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root优先负责PR51的两提交十路径scene-first Town HUD/Journal整合；入口美术提案保持Following，历史段不构成当前派发。
````

### fragment-08262dd15664826a3729f7536ed7d2b05afb0d1f7a08cea8fe0cf1ca96be3c7a

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` added:3；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A187 原50 detached catalog交付；复用既有PR87）
````

### fragment-0d66499644cb50879a0cc8da673e25e71bcf4335b12aa59148d903c590b4d381

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` added:5；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A187原[PR #50](https://github.com/ForTe13X/Jianghu/pull/50)已合并；实际main `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`，候选 `5e2bef97d886b1d0b857c8cfd3852d8318854fdf` 保留原50历史。detached catalog新增类型拒绝顺序保护，修复错误成员导致异常/空错误列表与两处回执hash比较异常；A14保持主线原样。全GUT2962/2962、47296断言、91脚本；catalog20/20、179编译、Python387含1跳过、七项静态门及独立32例/两回执反例通过。开放39→38；零托管checks不称CI PASS。生产pin仍空，未加载或绑定真实素材；A1来源闭合、原生/视觉/Human未通过，A165 HOLD/sourcefalse保持。
````

### fragment-97e9e6f77fb3fbc4694fbb7180bc32221e300252af3111d0fe92af98f561c7df

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` added:9；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` removed:9。

````text
- Ready · owner root：在实际main `8e2f126be34850a5397c63498d45c01966612686` 隔离重审原PR51，head `8e6abc4d1cbee736d298ba45cc86451884478a32`；自身两提交十路径为scene-first Town HUD/Journal及测试/契约。保留当前输入、意图单次消费及拒绝边界，重算全部消费者差异，不级联采用旧结果。
````

### fragment-de1472066f83049a17c18132a20ab641e44a79adf12f316f53613773db7cb229

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/EXEC_PLAN.md` added:12；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原107工作树、9dirty/97条记录保持，新增第108隔离候选；八个生成UID移入本轮outputs留存。root独占共享Git/文档。M07补充公开入口先返回类型错误，再比较字节/hash，并以公开反例核SCRIPT ERROR。
````

### fragment-8f8ee4fd64ef4e50ff49c27d3ecfde5ea7dfb7b714d5423524a487141d36bd26

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`e9ecc12e11381b75a64412c786dd2f12f4b67959` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A187原[PR #50](https://github.com/ForTe13X/Jianghu/pull/50)已合并；实际main `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`，候选 `5e2bef97d886b1d0b857c8cfd3852d8318854fdf` 保留原50历史。detached catalog新增类型拒绝顺序保护，修复错误成员导致异常/空错误列表与两处回执hash比较异常；A14保持主线原样。全GUT2962/2962、47296断言、91脚本；catalog20/20、179编译、Python387含1跳过、七项静态门及独立32例/两回执反例通过。开放39→38；零托管checks不称CI PASS。生产pin仍空，未加载或绑定真实素材；A1来源闭合、原生/视觉/Human未通过，A165 HOLD/sourcefalse保持。 下一棒原51 scene-first Town HUD/Journal；入口美术提案未派发，完整来源和原尺寸视觉仍须分别验收。执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-fa4787e599cd1f005fb520ba9eb8282087040bf88212f074c156987d518edf18

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `godot/labs/skeleton_lab/STATUS.md` added:3；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A187原50 detached catalog已交付；无新增素材或视觉采用。
````

### fragment-52fa7af2a43a5432f55fe804fc77d8e90968aaab7ee74e5cbe2c1a895abfb54e

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `godot/labs/skeleton_lab/STATUS.md` added:7；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A187原[PR #50](https://github.com/ForTe13X/Jianghu/pull/50)已合并；实际main `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`，候选 `5e2bef97d886b1d0b857c8cfd3852d8318854fdf` 保留原50历史。detached catalog新增类型拒绝顺序保护，修复错误成员导致异常/空错误列表与两处回执hash比较异常；A14保持主线原样。全GUT2962/2962、47296断言、91脚本；catalog20/20、179编译、Python387含1跳过、七项静态门及独立32例/两回执反例通过。开放39→38；零托管checks不称CI PASS。生产pin仍空，未加载或绑定真实素材；A1来源闭合、原生/视觉/Human未通过，A165 HOLD/sourcefalse保持。
````

### fragment-d8932d9aae43cc930925e7db85f32c2aa33b04070a27d6a9636c4692b7e53b50

来源：`e9ecc12e11381b75a64412c786dd2f12f4b67959` `godot/labs/skeleton_lab/STATUS.md` added:23；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `godot/labs/skeleton_lab/STATUS.md` removed:23。

````text
Ready · owner root：在实际main `8e2f126be34850a5397c63498d45c01966612686` 隔离重审原PR51，head `8e6abc4d1cbee736d298ba45cc86451884478a32`；自身两提交十路径为scene-first Town HUD/Journal及测试/契约。保留当前输入、意图单次消费及拒绝边界，重算全部消费者差异，不级联采用旧结果。 Following：美术入口提案尚未派发；A165 HOLD/sourcefalse与完整生活环/原生/Human验收分别保留。
````

### fragment-a8491202bdaad0c0135a5038b98a2e3a945ce5fd5e8d5fbd85f9fe19449fa4de

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` added:3；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/BACKLOG.md` removed:3。

````text
## Current A188 — PR51工程候选与原生停止线 (2026-09-13)
````

### fragment-f562caa68fc78fb7370b805a53623b0bcb36d9df460f4669c4a07a35621fd1b8

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` added:5；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/BACKLOG.md` removed:5。

````text
- [ ] A188-P51: A188原[PR #51](https://github.com/ForTe13X/Jianghu/pull/51)工程候选已整合，保持Draft、未合并；实际main仍为 `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`。实现提交 `93d99619b17ee8e9e0bb355c5cb76378c54b810e` / 已测tree `6dbeca194adfb35cee0581a214df637e378fbfa4` 保留原51两提交历史，十路径整合scene-first Town HUD/Journal与主线安全边界，修复三个待删除对象仍提交意图的问题。全GUT2975/2975、48381断言；七目标324项、179编译及最终五文件复验、Python387含1跳过、七项静态门通过；独立8项29断言通过。真实原生窗口可启动，但本次支持接口只返回带窗框429×271 JPEG；原bytes和独立实看收据已保留，不满足原640×360 PNG及玩法多帧门。原生视觉与Human NOT_RUN，不能merge。开放38不变；零托管checks不称CI PASS。完整来源、生产pin、A1素材接线与A165 HOLD/sourcefalse保持。
````

### fragment-fb3c0f7bd10bdf3f437dca84bb1f680131bc282c413cb5a4eac78a2ee40a47c9

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` added:31。

````text
- [ ] A188-P51 · Blocked · owner root：root后续先解决PR51原640×360 PNG普通路径采集与独立原尺寸复核；自然不可达用例保留NOT_RUN。未过自身停止线前保持Draft，不将原52或入口美术提案提前采用。
````

### fragment-de050a100e9e50d05e67fb6d2864bd5a34b755ee79b0c5763356e75eb62fdc55

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/BACKLOG.md` added:36。

````text
当前入口：[建筑源映射与美术进度](design/FOUR_GAME_ART_SYNTHESIS.md)。root后续先解决PR51原640×360 PNG普通路径采集与独立原尺寸复核；自然不可达用例保留NOT_RUN。未过自身停止线前保持Draft，不将原52或入口美术提案提前采用。 历史段不构成当前派发。
````

### fragment-518ba2e0bdd15fce54e7b8de503d3dbbd9be18d99377c0b2354bdf556b1a6929

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` added:3；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A188 原51工程候选与原生停止线；复用既有PR87）
````

### fragment-8ee4718953adbf09523faf5743ebed9a3737bbbae99b00d0871f0379b232a193

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` added:5；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A188原[PR #51](https://github.com/ForTe13X/Jianghu/pull/51)工程候选已整合，保持Draft、未合并；实际main仍为 `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`。实现提交 `93d99619b17ee8e9e0bb355c5cb76378c54b810e` / 已测tree `6dbeca194adfb35cee0581a214df637e378fbfa4` 保留原51两提交历史，十路径整合scene-first Town HUD/Journal与主线安全边界，修复三个待删除对象仍提交意图的问题。全GUT2975/2975、48381断言；七目标324项、179编译及最终五文件复验、Python387含1跳过、七项静态门通过；独立8项29断言通过。真实原生窗口可启动，但本次支持接口只返回带窗框429×271 JPEG；原bytes和独立实看收据已保留，不满足原640×360 PNG及玩法多帧门。原生视觉与Human NOT_RUN，不能merge。开放38不变；零托管checks不称CI PASS。完整来源、生产pin、A1素材接线与A165 HOLD/sourcefalse保持。
````

### fragment-573a13fff172827be621c791001e17622531fd810fe83abb040e9da4e48aa597

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` added:9。

````text
- Ready · owner root：先解决PR51原640×360 PNG普通路径采集与独立原尺寸复核；自然不可达用例保留NOT_RUN。未过自身停止线前保持Draft，不将原52或入口美术提案提前采用。
````

### fragment-58c40853635d30b23f1e67aadb5436abb7c9d8101e92b5c728379d0b95123b66

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/EXEC_PLAN.md` added:12；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/EXEC_PLAN.md` removed:12。

````text
- Hygiene / ownership: 原108工作树、9dirty/97条记录保持，新增第109隔离候选；本轮八个生成UID恢复性移入outputs。root独占共享Git/文档，继续复用现有Draft PR87。
````

### fragment-2e0b4228d7e57911fbfe7071e98fff7d5f3f94898e3e711087a99080d2e63add

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A188原[PR #51](https://github.com/ForTe13X/Jianghu/pull/51)工程候选已整合，保持Draft、未合并；实际main仍为 `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`。实现提交 `93d99619b17ee8e9e0bb355c5cb76378c54b810e` / 已测tree `6dbeca194adfb35cee0581a214df637e378fbfa4` 保留原51两提交历史，十路径整合scene-first Town HUD/Journal与主线安全边界，修复三个待删除对象仍提交意图的问题。全GUT2975/2975、48381断言；七目标324项、179编译及最终五文件复验、Python387含1跳过、七项静态门通过；独立8项29断言通过。真实原生窗口可启动，但本次支持接口只返回带窗框429×271 JPEG；原bytes和独立实看收据已保留，不满足原640×360 PNG及玩法多帧门。原生视觉与Human NOT_RUN，不能merge。开放38不变；零托管checks不称CI PASS。完整来源、生产pin、A1素材接线与A165 HOLD/sourcefalse保持。 root后续先解决PR51原640×360 PNG普通路径采集与独立原尺寸复核；自然不可达用例保留NOT_RUN。未过自身停止线前保持Draft，不将原52或入口美术提案提前采用。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-5c43667e3b72b002b5ad44941046d577167d2a3e6fe7bbae72b875d1d235f749

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `godot/labs/skeleton_lab/STATUS.md` added:3；`3c993f7836df9472d1ca404abe69f381049dec9c` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A188原51保持Draft，原尺寸原生门未通过。
````

### fragment-9d55edcffc05b17fd7d4429ad17adfe91a4b1cc867503d5193f8c3136caa5dba

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `godot/labs/skeleton_lab/STATUS.md` added:7；`3c993f7836df9472d1ca404abe69f381049dec9c` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A188原[PR #51](https://github.com/ForTe13X/Jianghu/pull/51)工程候选已整合，保持Draft、未合并；实际main仍为 `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`。实现提交 `93d99619b17ee8e9e0bb355c5cb76378c54b810e` / 已测tree `6dbeca194adfb35cee0581a214df637e378fbfa4` 保留原51两提交历史，十路径整合scene-first Town HUD/Journal与主线安全边界，修复三个待删除对象仍提交意图的问题。全GUT2975/2975、48381断言；七目标324项、179编译及最终五文件复验、Python387含1跳过、七项静态门通过；独立8项29断言通过。真实原生窗口可启动，但本次支持接口只返回带窗框429×271 JPEG；原bytes和独立实看收据已保留，不满足原640×360 PNG及玩法多帧门。原生视觉与Human NOT_RUN，不能merge。开放38不变；零托管checks不称CI PASS。完整来源、生产pin、A1素材接线与A165 HOLD/sourcefalse保持。
````

### fragment-5eac8c48d3d7bf898323f8edb0eea682143463a9a7c0824d9a2c22556f51d804

来源：`30f96cd336fe492b9d07e1ba34e5e3c7bbab46ac` `godot/labs/skeleton_lab/STATUS.md` added:23。

````text
Ready · owner root：先解决PR51原640×360 PNG普通路径采集与独立原尺寸复核；自然不可达用例保留NOT_RUN。未过自身停止线前保持Draft，不将原52提前采用。 Following：美术入口提案尚未派发；A165 HOLD/sourcefalse与完整生活环/原生/Human验收分别保留。
````

### fragment-02a7bab7ecfc3de42f464697c18f7221578b0a33a30228c20a95a1487590ca53

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/BACKLOG.md` added:3；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:3。

````text
## Current A189 — 独立文档替代交付与原生停止线 (2026-09-13)
````

### fragment-f06fb4a62311c878279a12ee21bc6af9ac816593e18074a1ed481690e4e2b848

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/BACKLOG.md` added:5。

````text
- [x] A189-P55: A189已合并纯文档替代[PR #90](https://github.com/ForTe13X/Jianghu/pull/90)，实际main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4` / tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`。原55两份world文档语义早由main中的 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf` 采用；本次只补BACKLOG五处与EXEC_PLAN两行，三项文档门、独立REFUTE及Git复核通过，运行时/测试/素材不变。原[PR #55](https://github.com/ForTe13X/Jianghu/pull/55)远端已关闭（早于本轮close调用）；本轮补齐完整替代依据。#57仅base移回#53，head `87504c42a5031cd699c423aa09671275cb76ab73` 不变，完整六文档两提交重审，继续Draft，不采用其C0或祖先runtime。新增必要替代PR1并合并；观察旧PR55关闭1，关闭调用未重复改变状态，开放38→37；零托管checks不称CI PASS，原分支/历史/WIP均保留。
- [ ] A188-P51（历史实现，验收仍待完成）: A188原[PR #51](https://github.com/ForTe13X/Jianghu/pull/51)工程候选已整合，保持Draft、未合并；实际main仍为 `8e2f126be34850a5397c63498d45c01966612686` / tree `d664586b830e07a2804955aa455502273e484592`。实现提交 `93d99619b17ee8e9e0bb355c5cb76378c54b810e` / 已测tree `6dbeca194adfb35cee0581a214df637e378fbfa4` 保留原51两提交历史，十路径整合scene-first Town HUD/Journal与主线安全边界，修复三个待删除对象仍提交意图的问题。全GUT2975/2975、48381断言；七目标324项、179编译及最终五文件复验、Python387含1跳过、七项静态门通过；独立8项29断言通过。真实原生窗口可启动，但本次支持接口只返回带窗框429×271 JPEG；原bytes和独立实看收据已保留，不满足原640×360 PNG及玩法多帧门。原生视觉与Human NOT_RUN，不能merge。开放38不变；零托管checks不称CI PASS。完整来源、生产pin、A1素材接线与A165 HOLD/sourcefalse保持。
````

### fragment-88e53457d5cf58fe2dfc137fd66aab6c428b5df14de6ff8c3a37db6c00e42428

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/EXEC_PLAN.md` added:3；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A189 原55替代交付与原生停止线；复用既有PR87）
````

### fragment-388f210fbe473d34249516c9627f8b6783eb998838de0d512529285d7ee5bee4

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/EXEC_PLAN.md` added:5；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A189已合并纯文档替代[PR #90](https://github.com/ForTe13X/Jianghu/pull/90)，实际main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4` / tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`。原55两份world文档语义早由main中的 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf` 采用；本次只补BACKLOG五处与EXEC_PLAN两行，三项文档门、独立REFUTE及Git复核通过，运行时/测试/素材不变。原[PR #55](https://github.com/ForTe13X/Jianghu/pull/55)远端已关闭（早于本轮close调用）；本轮补齐完整替代依据。#57仅base移回#53，head `87504c42a5031cd699c423aa09671275cb76ab73` 不变，完整六文档两提交重审，继续Draft，不采用其C0或祖先runtime。新增必要替代PR1并合并；观察旧PR55关闭1，关闭调用未重复改变状态，开放38→37；零托管checks不称CI PASS，原分支/历史/WIP均保留。 PR51继续Draft，仅同步本轮文档，代码/测试/CONTRACT与A188已测实现逐blob一致。A188的2975项/48381断言属于此前精确实现树 `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮不称重新运行。其原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；支持接口本轮无原始PNG/client capture选项，不重复同类JPEG。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；root下一步补齐符合契约的原生证据，其他积压只按独立范围处理。
````

### fragment-4dfba7ae158f34aff08a4beebb21de15576f11c55ad7256076882344019cb672

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/EXEC_PLAN.md` added:12。

````text
- Hygiene / ownership: 原109工作树、9dirty/97条记录保持，新增第110隔离文档候选。root独占共享Git/文档，继续复用现有Draft PR87；PR55分支、下游head、旧封包全部保留。
````

### fragment-9a079b04b051779283c2fa10482dbe0cf8146ed38f5d5cfa36ce675fc3bbd4d0

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`3c993f7836df9472d1ca404abe69f381049dec9c` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A189已合并纯文档替代[PR #90](https://github.com/ForTe13X/Jianghu/pull/90)，实际main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4` / tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`。原55两份world文档语义早由main中的 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf` 采用；本次只补BACKLOG五处与EXEC_PLAN两行，三项文档门、独立REFUTE及Git复核通过，运行时/测试/素材不变。原[PR #55](https://github.com/ForTe13X/Jianghu/pull/55)远端已关闭（早于本轮close调用）；本轮补齐完整替代依据。#57仅base移回#53，head `87504c42a5031cd699c423aa09671275cb76ab73` 不变，完整六文档两提交重审，继续Draft，不采用其C0或祖先runtime。新增必要替代PR1并合并；观察旧PR55关闭1，关闭调用未重复改变状态，开放38→37；零托管checks不称CI PASS，原分支/历史/WIP均保留。 PR51继续Draft，仅同步本轮文档，代码/测试/CONTRACT与A188已测实现逐blob一致。A188的2975项/48381断言属于此前精确实现树 `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮不称重新运行。其原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；支持接口本轮无原始PNG/client capture选项，不重复同类JPEG。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；root下一步补齐符合契约的原生证据，其他积压只按独立范围处理。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-74fdf30e2b5f89c01807c66db91b59251222c43a3c3d7ce32416c4d972c2a1bb

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `godot/labs/skeleton_lab/STATUS.md` added:3；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A189原55已关闭并补齐替代依据；PR51原尺寸原生门未通过。
````

### fragment-fa852711fa0020af2b27a5dfd0c20d3135153bfdc06dd18b5e8349881846bd9e

来源：`3c993f7836df9472d1ca404abe69f381049dec9c` `godot/labs/skeleton_lab/STATUS.md` added:7；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A189已合并纯文档替代[PR #90](https://github.com/ForTe13X/Jianghu/pull/90)，实际main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4` / tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`。原55两份world文档语义早由main中的 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf` 采用；本次只补BACKLOG五处与EXEC_PLAN两行，三项文档门、独立REFUTE及Git复核通过，运行时/测试/素材不变。原[PR #55](https://github.com/ForTe13X/Jianghu/pull/55)远端已关闭（早于本轮close调用）；本轮补齐完整替代依据。#57仅base移回#53，head `87504c42a5031cd699c423aa09671275cb76ab73` 不变，完整六文档两提交重审，继续Draft，不采用其C0或祖先runtime。新增必要替代PR1并合并；观察旧PR55关闭1，关闭调用未重复改变状态，开放38→37；零托管checks不称CI PASS，原分支/历史/WIP均保留。 PR51继续Draft，仅同步本轮文档，代码/测试/CONTRACT与A188已测实现逐blob一致。A188的2975项/48381断言属于此前精确实现树 `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮不称重新运行。其原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；支持接口本轮无原始PNG/client capture选项，不重复同类JPEG。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；root下一步补齐符合契约的原生证据，其他积压只按独立范围处理。
````

### fragment-337867dafb5d1e21cbe28c65d2f1a983b21757a483a59eb42d9233b1a3e58799

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:3；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/BACKLOG.md` removed:3。

````text
## Current A190 — 冻结环境契约交付与原生停止线 (2026-09-13)
````

### fragment-c03084194cb1e8ae37594259aec0a8a8589973ef9aef039d7ba8e02fa13e1599

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:5。

````text
- [x] A189-P55: A189已合并纯文档替代[PR #90](https://github.com/ForTe13X/Jianghu/pull/90)，实际main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4` / tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`。原55两份world文档语义早由main中的 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf` 采用；本次只补BACKLOG五处与EXEC_PLAN两行，三项文档门、独立REFUTE及Git复核通过，运行时/测试/素材不变。原[PR #55](https://github.com/ForTe13X/Jianghu/pull/55)远端已关闭（早于本轮close调用）；本轮补齐完整替代依据。#57仅base移回#53，head `87504c42a5031cd699c423aa09671275cb76ab73` 不变，完整六文档两提交重审，继续Draft，不采用其C0或祖先runtime。新增必要替代PR1并合并；观察旧PR55关闭1，关闭调用未重复改变状态，开放38→37；零托管checks不称CI PASS，原分支/历史/WIP均保留。
````

### fragment-18a7d41c6b1e3964b3a195fc640e4cb509945d89f0cfb31240d96fd079924f9f

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:5。

````text
- [x] A190-P57: A190已合并纯文档替代[PR #91](https://github.com/ForTe13X/Jianghu/pull/91)，实际main `3993d2a064a6351d64ee8b851a133b8cdeea8a50` / tree `db918ab5338857d1d919f0c97ed454d36356fd27`。原PR57完整313行A38.2冻结规范及历史STATUS逐字采用，前置当前适用性边界；原C0/五成员包未改。Layout blob漂移不豁免新独立ledger与精确消费者授权；不批准58、writer重启、v3、素材或Town/Journal接线。PR58仅base移至53，head `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0` 不变，完整八路径三提交独立重审，继续Draft。原PR57已在完整采用及无开放直接依赖核验后关闭，原分支保留。本轮新增必要替代PR1、合并1、关闭旧PR1，开放37→36；零托管checks不称CI PASS。 PR51继续Draft，本轮仅同步四文档，运行时/测试/素材与A188实现逐blob一致。A188的2975项/48381断言仅属于既有已测实现tree `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮未重跑。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；没有重复无新增能力的采集尝试。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
- [x] A189-P55（历史）: A189已合并纯文档替代[PR #90](https://github.com/ForTe13X/Jianghu/pull/90)，实际main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4` / tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`。原55两份world文档语义早由main中的 `f7000fe98edd72bd178c1dd8160a7b50f3323ddf` 采用；本次只补BACKLOG五处与EXEC_PLAN两行，三项文档门、独立REFUTE及Git复核通过，运行时/测试/素材不变。原[PR #55](https://github.com/ForTe13X/Jianghu/pull/55)远端已关闭（早于本轮close调用）；本轮补齐完整替代依据。#57仅base移回#53，head `87504c42a5031cd699c423aa09671275cb76ab73` 不变，完整六文档两提交重审，继续Draft，不采用其C0或祖先runtime。新增必要替代PR1并合并；观察旧PR55关闭1，关闭调用未重复改变状态，开放38→37；零托管checks不称CI PASS，原分支/历史/WIP均保留。
````

### fragment-d7772dfe2dce5be1fed75bd095bd052163eebb77636a68595a29004d40bbde9b

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:35。

````text
- [ ] A113-R: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。
````

### fragment-93df34af1eae5911bde2ba88fc2841f302b6f21bae1a54f874c15de1299264cf

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:36；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/BACKLOG.md` removed:36。

````text
- [ ] A113-R: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-2bcc5ccbad62a684b67f249662bea4278f2190b98a68df087cfa6f8fc2cdec01

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:45；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` added:46。

原文已完整保留于 `docs/BACKLOG.md` 第703行；UTF-8 SHA256 `2bcc5ccbad62a684b67f249662bea4278f2190b98a68df087cfa6f8fc2cdec01`。

### fragment-c0fc2753b756f293374bf8d9590e8195bf827c97e3fcb801719322dcca7954e0

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:46；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` removed:46。

````text
- [ ] A92-R: 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-87207aece11d255f3ba02045a39a0cf7339d252fb385441ed8950dfd60be8511

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:54；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` added:55。

原文已完整保留于 `docs/BACKLOG.md` 第689行；UTF-8 SHA256 `87207aece11d255f3ba02045a39a0cf7339d252fb385441ed8950dfd60be8511`。

### fragment-4975506a695c43031e9fc4b781a93f9267db6178a2ed0f6409afee1190f9a3ac

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:55；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` removed:55。

````text
- [ ] A90-R: 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-9ca91b32f44138440fd5b5c182ce2d246c0e675672ec021258078a4eaf332eb0

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:63；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` added:64。

原文已完整保留于 `docs/BACKLOG.md` 第676行；UTF-8 SHA256 `9ca91b32f44138440fd5b5c182ce2d246c0e675672ec021258078a4eaf332eb0`。

### fragment-7b6d28e580a23c5036c2dcccd46b923bc821c93fca5def0d1748ba4fea66efe4

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:64；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` removed:64。

````text
- [ ] A88-R：完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-86d361be640ce4849425e51dace5a00c08ebd0158f741cdd5b6222771ecd6e45

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:72；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` added:73。

原文已完整保留于 `docs/BACKLOG.md` 第663行；UTF-8 SHA256 `86d361be640ce4849425e51dace5a00c08ebd0158f741cdd5b6222771ecd6e45`。

### fragment-bd57796459d7f21b4fcd65d4b4b72bbc3ac8fe2e40b09d9f969afc6270664a9a

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:73；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` removed:73。

````text
- [ ] A86-R：完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-752e6417181667eba8dd5d15374509d0db8e6e95b1b234e987809f09a83847bf

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` removed:81；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` added:82。

原文已完整保留于 `docs/BACKLOG.md` 第650行；UTF-8 SHA256 `752e6417181667eba8dd5d15374509d0db8e6e95b1b234e987809f09a83847bf`。

### fragment-9eb60e18189d368e15d875fe30dc279342909cc07eda4ddc8ad7d1e74fcf19c3

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/BACKLOG.md` added:82；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/BACKLOG.md` removed:82。

````text
- [ ] A84-R：完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-eee3a99c6abf2051dc6e237b57e254c5926a86eb8077f4153c0e6ddc15d3d557

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:3；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A190 冻结环境契约交付与原生停止线；复用既有PR87）
````

### fragment-f242c14e442ece573f8ab0df39e0ec2415561b99fc16d75348f39c2262238199

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:5；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/EXEC_PLAN.md` removed:5。

````text
- Current: A190已合并纯文档替代[PR #91](https://github.com/ForTe13X/Jianghu/pull/91)，实际main `3993d2a064a6351d64ee8b851a133b8cdeea8a50` / tree `db918ab5338857d1d919f0c97ed454d36356fd27`。原PR57完整313行A38.2冻结规范及历史STATUS逐字采用，前置当前适用性边界；原C0/五成员包未改。Layout blob漂移不豁免新独立ledger与精确消费者授权；不批准58、writer重启、v3、素材或Town/Journal接线。PR58仅base移至53，head `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0` 不变，完整八路径三提交独立重审，继续Draft。原PR57已在完整采用及无开放直接依赖核验后关闭，原分支保留。本轮新增必要替代PR1、合并1、关闭旧PR1，开放37→36；零托管checks不称CI PASS。 PR51继续Draft，本轮仅同步四文档，运行时/测试/素材与A188实现逐blob一致。A188的2975项/48381断言仅属于既有已测实现tree `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮未重跑。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；没有重复无新增能力的采集尝试。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
````

### fragment-2677d7bb5742326b98d01093c09272ca1be02e8e394df874194d7eb9001951ff

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:11。

````text
- Blocker lane A: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。
- Hygiene / ownership: 原109工作树、9dirty/97条记录保持，新增第110隔离文档候选。root独占共享Git/文档，继续复用现有Draft PR87；PR55分支、下游head、旧封包全部保留。
````

### fragment-e12bec29523938243613f1a29d0af494b8643449f417d7c8a3f15eebefd41986

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:11；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/EXEC_PLAN.md` removed:11。

````text
- Blocker lane A: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
- Hygiene / ownership: 原109工作树与WIP保留；root独占共享Git/文档，复用Draft PR87。原57/58分支与全部旧封包保留。
````

### fragment-49df04c3bed7139bfef13df85d2df6be3ec4582acb56f7894eba4e4b5c1fbb74

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:20；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:30；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:40；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:50；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` added:20；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` added:30；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` added:40；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` added:50。

原文已完整保留于 `docs/EXEC_PLAN.md` 第2519行；UTF-8 SHA256 `49df04c3bed7139bfef13df85d2df6be3ec4582acb56f7894eba4e4b5c1fbb74`。

### fragment-a908dd1072939808d1afb8271ce32b10475fa3e70b5c87f061447e5a31250ef1

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:20；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:30；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:40；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:50；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` removed:20；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` removed:30；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` removed:40；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` removed:50。

````text
- Blocker lane A: 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-a7116c586c1fc204aee535b900d81e5be08e12c1a785580c8004c55109c3a032

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` removed:60；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` added:60。

原文已完整保留于 `docs/EXEC_PLAN.md` 第2506行；UTF-8 SHA256 `a7116c586c1fc204aee535b900d81e5be08e12c1a785580c8004c55109c3a032`。

### fragment-e0086d4e83dff01e4080f32060b981472adae11522ceb21b2f072978602193db

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/EXEC_PLAN.md` added:60；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `docs/EXEC_PLAN.md` removed:60。

````text
- Blocker laneA: 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。 完整源与目录闭合、root采用和独立实现租约前不安装运行时。
````

### fragment-0c19b732eeaf1ec146a19bef434f30fd538d32db622e8dccae5833523da323c5

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A190已合并纯文档替代[PR #91](https://github.com/ForTe13X/Jianghu/pull/91)，实际main `3993d2a064a6351d64ee8b851a133b8cdeea8a50` / tree `db918ab5338857d1d919f0c97ed454d36356fd27`。原PR57完整313行A38.2冻结规范及历史STATUS逐字采用，前置当前适用性边界；原C0/五成员包未改。Layout blob漂移不豁免新独立ledger与精确消费者授权；不批准58、writer重启、v3、素材或Town/Journal接线。PR58仅base移至53，head `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0` 不变，完整八路径三提交独立重审，继续Draft。原PR57已在完整采用及无开放直接依赖核验后关闭，原分支保留。本轮新增必要替代PR1、合并1、关闭旧PR1，开放37→36；零托管checks不称CI PASS。 PR51继续Draft，本轮仅同步四文档，运行时/测试/素材与A188实现逐blob一致。A188的2975项/48381断言仅属于既有已测实现tree `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮未重跑。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；没有重复无新增能力的采集尝试。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-30328ce4be11399e31cfe62f3853e7fb25385ff9e163a9031f71d5cdb16678f9

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:19；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:17。

原文已完整保留于 `docs/BACKLOG.md` 第731行；UTF-8 SHA256 `30328ce4be11399e31cfe62f3853e7fb25385ff9e163a9031f71d5cdb16678f9`。

### fragment-c901cdf60b43f05e2c23287b1342e8331112d8b3781b9813034c84bff44387f3

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:19；`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:17；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:19；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `godot/labs/skeleton_lab/STATUS.md` removed:17。

````text
完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-ce6daedd9f7e12eeb2ab15159bfe9a989f121c91ea89fa2cd485d3670c916e99

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:3；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A190冻结环境规范已采用；PR51原尺寸原生门未通过。
````

### fragment-a5e679b50e8f1afd9971fc778fd0203ce37bf3981d66671f3d1d726398b3f718

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:7；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A190已合并纯文档替代[PR #91](https://github.com/ForTe13X/Jianghu/pull/91)，实际main `3993d2a064a6351d64ee8b851a133b8cdeea8a50` / tree `db918ab5338857d1d919f0c97ed454d36356fd27`。原PR57完整313行A38.2冻结规范及历史STATUS逐字采用，前置当前适用性边界；原C0/五成员包未改。Layout blob漂移不豁免新独立ledger与精确消费者授权；不批准58、writer重启、v3、素材或Town/Journal接线。PR58仅base移至53，head `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0` 不变，完整八路径三提交独立重审，继续Draft。原PR57已在完整采用及无开放直接依赖核验后关闭，原分支保留。本轮新增必要替代PR1、合并1、关闭旧PR1，开放37→36；零托管checks不称CI PASS。 PR51继续Draft，本轮仅同步四文档，运行时/测试/素材与A188实现逐blob一致。A188的2975项/48381断言仅属于既有已测实现tree `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮未重跑。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；没有重复无新增能力的采集尝试。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
````

### fragment-6232a3323bc54e07e6b53d4f836ce2271635ebec2a8df967b0074bcf250af1d3

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:33；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` added:33。

原文已完整保留于 `docs/BACKLOG.md` 第650行；UTF-8 SHA256 `6232a3323bc54e07e6b53d4f836ce2271635ebec2a8df967b0074bcf250af1d3`。

### fragment-b5c11411ee62ef051c1e8c35a0cf2102dda633f521714cc6df56688def76ce84

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:33；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` removed:33。

````text
完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-14f34a2fa6cb1e2cc3e35f411d1921af38547a6bfe72956ef17dc19f6d35339d

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:45；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` added:45。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第582行；UTF-8 SHA256 `14f34a2fa6cb1e2cc3e35f411d1921af38547a6bfe72956ef17dc19f6d35339d`。

### fragment-85692a5f2eca9aeaf06fb37167a4969d3c253d63bfa1632a506f01c046fe7264

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:45；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` removed:45。

````text
完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。 A87技术与原尺寸视觉审查、A78角色源动画证据保持历史范围，本轮没有重跑图像制作、视觉、动画或游戏；A82布庄R1单屋顶采用不变。
````

### fragment-446df2cf2d9ebf6f690880822c685910d9da5fac9b1a930c3146fe78a5addb1d

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:57；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` added:57。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第563行；UTF-8 SHA256 `446df2cf2d9ebf6f690880822c685910d9da5fac9b1a930c3146fe78a5addb1d`。

### fragment-56bf512392215a9cb39870c194a5deab164eb1c9d83e14bf6eeb33a8be161835

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:57；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` removed:57。

````text
完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。
````

### fragment-8a375eca970aaccb56c74c129b534bd30ae76a494fde82364332e97cf242f2eb

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:69；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` added:69。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第544行；UTF-8 SHA256 `8a375eca970aaccb56c74c129b534bd30ae76a494fde82364332e97cf242f2eb`。

### fragment-e00401538d292506f28419663dd278c486a68bf4b97311989fd244cfc11736b3

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:69；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` removed:69。

````text
完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。
````

### fragment-de34f3626a3b9983e42ee0ea3dcaac62d4d44c2a45493e18125942569d01f6f9

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` removed:80；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` added:80。

原文已完整保留于 `godot/labs/skeleton_lab/STATUS.md` 第523行；UTF-8 SHA256 `de34f3626a3b9983e42ee0ea3dcaac62d4d44c2a45493e18125942569d01f6f9`。

### fragment-6acf84d9e13656293e7dde7339672de936c315b70e6a9bd908783c18f9e6e1fb

来源：`14981d6c5fd1eec27e165750619e8ef3d6025ef9` `godot/labs/skeleton_lab/STATUS.md` added:80；`9ad3f15588cff1a10ccab14aa3b7e84fe5d3c390` `godot/labs/skeleton_lab/STATUS.md` removed:80。

````text
- 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范已由PR91采用；当前ledger与PR58运行时仍未批准，A61历史HOLD保留。
````

### fragment-0f3d4861d637ce611541ac4b599080704b484903de010a3072e3197ee0078919

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/BACKLOG.md` added:3；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/BACKLOG.md` removed:3。

````text
## Current A191 — 冻结验证器交付与原生停止线 (2026-09-13)
````

### fragment-c6768aaab4cb2037782a375f67c3ac78acee4b9941b0992a1e2e1e163d097eab

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/BACKLOG.md` removed:5。

````text
- [x] A190-P57: A190已合并纯文档替代[PR #91](https://github.com/ForTe13X/Jianghu/pull/91)，实际main `3993d2a064a6351d64ee8b851a133b8cdeea8a50` / tree `db918ab5338857d1d919f0c97ed454d36356fd27`。原PR57完整313行A38.2冻结规范及历史STATUS逐字采用，前置当前适用性边界；原C0/五成员包未改。Layout blob漂移不豁免新独立ledger与精确消费者授权；不批准58、writer重启、v3、素材或Town/Journal接线。PR58仅base移至53，head `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0` 不变，完整八路径三提交独立重审，继续Draft。原PR57已在完整采用及无开放直接依赖核验后关闭，原分支保留。本轮新增必要替代PR1、合并1、关闭旧PR1，开放37→36；零托管checks不称CI PASS。 PR51继续Draft，本轮仅同步四文档，运行时/测试/素材与A188实现逐blob一致。A188的2975项/48381断言仅属于既有已测实现tree `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮未重跑。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；没有重复无新增能力的采集尝试。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
````

### fragment-33ae6c79bb5ad65e11b8e553470944e813b3224ac40248401c2ed8ced20f87d5

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/BACKLOG.md` added:5。

````text
- [x] A191-P58: A191已合并[PR #92](https://github.com/ForTe13X/Jianghu/pull/92)，实际main `5c5ba066610057575464f4cb7aaeab11fd830fbe` / tree `0fc79e7e613d93dbd459687629b5beb771cefefe`。在独立新授权下采用原58冻结subject验证器及专测，修复JSON微小非整数舍入后误过版本/计数门；原pin和五成员包不改。实现 `81c903919d80575668cc5e4484672136c1b9935e` / 已测tree `40894144d7e910ef6a9d77b2964dbde9100cc111` 全GUT2983/61951断言/92脚本通过，目标21/14655、181编译加2复编译、Python387含1跳过及静态门通过；独立265项通过。旧中止回归和预期坏PNG诊断保留，不称零diagnostic。原PR58在完整采用及无开放直接依赖核验后关闭，原分支和提交保留；本轮新增必要替代1、合并1、关闭旧PR1，开放36→35。零托管checks不称CI PASS。 PR51继续Draft，本轮接入主线四文档及上述两份detached GD；A188已有UI运行时与测试blob不改，新增两GD逐blob同已测主线，不能把主线2983项称为PR51新全量回归。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN。当前布局composition/admission仍需新独立ledger及精确消费者授权；v3/Town/Journal素材接线、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
- [x] A190-P57（历史）: A190已合并纯文档替代[PR #91](https://github.com/ForTe13X/Jianghu/pull/91)，实际main `3993d2a064a6351d64ee8b851a133b8cdeea8a50` / tree `db918ab5338857d1d919f0c97ed454d36356fd27`。原PR57完整313行A38.2冻结规范及历史STATUS逐字采用，前置当前适用性边界；原C0/五成员包未改。Layout blob漂移不豁免新独立ledger与精确消费者授权；不批准58、writer重启、v3、素材或Town/Journal接线。PR58仅base移至53，head `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0` 不变，完整八路径三提交独立重审，继续Draft。原PR57已在完整采用及无开放直接依赖核验后关闭，原分支保留。本轮新增必要替代PR1、合并1、关闭旧PR1，开放37→36；零托管checks不称CI PASS。 PR51继续Draft，本轮仅同步四文档，运行时/测试/素材与A188实现逐blob一致。A188的2975项/48381断言仅属于既有已测实现tree `6dbeca194adfb35cee0581a214df637e378fbfa4`，本轮未重跑。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN；没有重复无新增能力的采集尝试。A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
````

### fragment-66d61f5db280b37034cc7420985104f338906b2c92df1bf0cf0bc1482e3f4ddd

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/BACKLOG.md` added:37。

````text
- [ ] A113-R: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范及纯验证器已由PR91/92采用；当前布局ledger/消费者仍未批准，A61历史HOLD保留。
````

### fragment-82cd69ad18169c56bace1feed45e6de99e9e94d2c52857bf579ab206f8668677

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/EXEC_PLAN.md` added:3；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A191 冻结验证器交付与原生停止线；复用既有PR87）
````

### fragment-2cb37f3a00801fde7d11e2864794a9085c133f2b466746f0b68d4385cbbad6a5

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/EXEC_PLAN.md` added:5。

````text
- Current: A191已合并[PR #92](https://github.com/ForTe13X/Jianghu/pull/92)，实际main `5c5ba066610057575464f4cb7aaeab11fd830fbe` / tree `0fc79e7e613d93dbd459687629b5beb771cefefe`。在独立新授权下采用原58冻结subject验证器及专测，修复JSON微小非整数舍入后误过版本/计数门；原pin和五成员包不改。实现 `81c903919d80575668cc5e4484672136c1b9935e` / 已测tree `40894144d7e910ef6a9d77b2964dbde9100cc111` 全GUT2983/61951断言/92脚本通过，目标21/14655、181编译加2复编译、Python387含1跳过及静态门通过；独立265项通过。旧中止回归和预期坏PNG诊断保留，不称零diagnostic。原PR58在完整采用及无开放直接依赖核验后关闭，原分支和提交保留；本轮新增必要替代1、合并1、关闭旧PR1，开放36→35。零托管checks不称CI PASS。 PR51继续Draft，本轮接入主线四文档及上述两份detached GD；A188已有UI运行时与测试blob不改，新增两GD逐blob同已测主线，不能把主线2983项称为PR51新全量回归。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN。当前布局composition/admission仍需新独立ledger及精确消费者授权；v3/Town/Journal素材接线、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
````

### fragment-e61f14b4b6a8f684068cce18092519b56d5475d0a10e6f6b15e5533ab8224bd4

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/EXEC_PLAN.md` added:11。

````text
- Blocker lane A: 完整50PNG/57bindings的source/rights/catalog仍OPEN，整套production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2冻结规范及纯验证器已由PR91/92采用；当前布局ledger/消费者仍未批准，A61历史HOLD保留。
- Hygiene / ownership: root独占共享Git/文档，复用Draft PR87；原109工作树/WIP、原58分支和封包保留。仅本轮生成UID恢复性移outputs，不清理未知文件。
````

### fragment-e687ea9faa2fd96ed55fe3df2af81f81d674b464f52f726390364414c00d34cf

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A191已合并[PR #92](https://github.com/ForTe13X/Jianghu/pull/92)，实际main `5c5ba066610057575464f4cb7aaeab11fd830fbe` / tree `0fc79e7e613d93dbd459687629b5beb771cefefe`。在独立新授权下采用原58冻结subject验证器及专测，修复JSON微小非整数舍入后误过版本/计数门；原pin和五成员包不改。实现 `81c903919d80575668cc5e4484672136c1b9935e` / 已测tree `40894144d7e910ef6a9d77b2964dbde9100cc111` 全GUT2983/61951断言/92脚本通过，目标21/14655、181编译加2复编译、Python387含1跳过及静态门通过；独立265项通过。旧中止回归和预期坏PNG诊断保留，不称零diagnostic。原PR58在完整采用及无开放直接依赖核验后关闭，原分支和提交保留；本轮新增必要替代1、合并1、关闭旧PR1，开放36→35。零托管checks不称CI PASS。 PR51继续Draft，本轮接入主线四文档及上述两份detached GD；A188已有UI运行时与测试blob不改，新增两GD逐blob同已测主线，不能把主线2983项称为PR51新全量回归。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN。当前布局composition/admission仍需新独立ledger及精确消费者授权；v3/Town/Journal素材接线、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-ae19d8a864f7c7804aa026cfe80452777f580b6a07d1fb2871b06d47babdf41a

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:19；`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `godot/labs/skeleton_lab/STATUS.md` added:17。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第19行；UTF-8 SHA256 `ae19d8a864f7c7804aa026cfe80452777f580b6a07d1fb2871b06d47babdf41a`。

### fragment-9d377d9c0623292f7cda4d09105c6c1e217cd66a43e35855c550434b4f300ac3

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `godot/labs/skeleton_lab/STATUS.md` added:3；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A191冻结验证器与数值修复已采用；PR51原尺寸原生门未通过。
````

### fragment-86a67c2c66709e20358a3e1b4dea10fdfae8f7c259e7dba359009f3914129855

来源：`dc87d734b7aa0f9f2082fc197f1266d593c32cf9` `godot/labs/skeleton_lab/STATUS.md` added:7；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A191已合并[PR #92](https://github.com/ForTe13X/Jianghu/pull/92)，实际main `5c5ba066610057575464f4cb7aaeab11fd830fbe` / tree `0fc79e7e613d93dbd459687629b5beb771cefefe`。在独立新授权下采用原58冻结subject验证器及专测，修复JSON微小非整数舍入后误过版本/计数门；原pin和五成员包不改。实现 `81c903919d80575668cc5e4484672136c1b9935e` / 已测tree `40894144d7e910ef6a9d77b2964dbde9100cc111` 全GUT2983/61951断言/92脚本通过，目标21/14655、181编译加2复编译、Python387含1跳过及静态门通过；独立265项通过。旧中止回归和预期坏PNG诊断保留，不称零diagnostic。原PR58在完整采用及无开放直接依赖核验后关闭，原分支和提交保留；本轮新增必要替代1、合并1、关闭旧PR1，开放36→35。零托管checks不称CI PASS。 PR51继续Draft，本轮接入主线四文档及上述两份detached GD；A188已有UI运行时与测试blob不改，新增两GD逐blob同已测主线，不能把主线2983项称为PR51新全量回归。原640×360 PNG普通路径、独立视觉与Human仍NOT_RUN。当前布局composition/admission仍需新独立ledger及精确消费者授权；v3/Town/Journal素材接线、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持。
````

### fragment-817d6fabff001c5ee837fddbfc08cdcb5b0f7d17b170527be28e8ccee1cc3a61

来源：`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/BACKLOG.md` added:3。

````text
## Current A192 — 食物交付与原生停止线 (2026-09-13)

- [x] A192-P53: A192已合并[PR #93](https://github.com/ForTe13X/Jianghu/pull/93)，实际main `497be526eef0442a78589fccc6cdae69d8884b61` / tree `eaa3a765bfc392ad211eedcd85c2a6056bb9437e`。完整采用原53自身19路径并在独立24路径范围修复当前兼容：清河烧饼hp4/satiety20、真实买卖/消费及闭合瞬态回执；父Main/当前屏存活与坏catalog拒绝、15字段DTO、精确32件目录审计。已测 `6f0b02bae597aabc48aa24408fbbaab513cb8d51` / tree `8e8bc46baa25e8a376be4955caafdc62f612752c` 全GUT3001/62394断言/93脚本通过；food14/334、Main186/1641、审计15/171、编译182+2+1、Python387含1跳过及静态门通过。32件/五表CLI双跑20400B、独立同SHA `191716805f94fa95946ee5105705a39908a91dd5ee9d442c50c0c734625c72f6`。旧31计数失败及旧双错误期望失败两次中止回归均保留，不称PASS；旧报告/hash只属历史。原53在实际采用、56完整24路径/3提交迁移重审及无开放直接依赖后关闭（2026-09-12T23:12:09Z），原分支和提交保留；56仅base改至52且head/Draft保持，其旧53实现不得覆盖当前main修复。本轮必要替代1、合并1、关闭旧PR1，开放35→34；零托管checks不称CI PASS。 PR51同步实际main，持续Draft。组合预检tree `385a400749caf4cdfe821393bd016420aed579ac` 的food/Town生活/Town/UI/Main共297项、4644断言通过；最终运行时、素材与测试须逐blob匹配该预检后才引用，不能把main3001项当作PR51新全量。原640×360 PNG普通路径多帧、独立视觉与Human仍NOT_RUN。当前布局ledger及精确消费者授权、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；未顺带采用PR52/54或其后继。


## Historical A191 — 冻结验证器交付与原生停止线 (2026-09-13)
````

### fragment-bfa00ba487bf8841a1c8b08009a1a747902b945948c5692c303091c6abd5e7a4

来源：`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/EXEC_PLAN.md` added:3。

````text
## 当前唯一执行 capsule（A192 食物交付与原生停止线；复用既有PR87）

- Current: A192已合并[PR #93](https://github.com/ForTe13X/Jianghu/pull/93)，实际main `497be526eef0442a78589fccc6cdae69d8884b61` / tree `eaa3a765bfc392ad211eedcd85c2a6056bb9437e`。完整采用原53自身19路径并在独立24路径范围修复当前兼容：清河烧饼hp4/satiety20、真实买卖/消费及闭合瞬态回执；父Main/当前屏存活与坏catalog拒绝、15字段DTO、精确32件目录审计。已测 `6f0b02bae597aabc48aa24408fbbaab513cb8d51` / tree `8e8bc46baa25e8a376be4955caafdc62f612752c` 全GUT3001/62394断言/93脚本通过；food14/334、Main186/1641、审计15/171、编译182+2+1、Python387含1跳过及静态门通过。32件/五表CLI双跑20400B、独立同SHA `191716805f94fa95946ee5105705a39908a91dd5ee9d442c50c0c734625c72f6`。旧31计数失败及旧双错误期望失败两次中止回归均保留，不称PASS；旧报告/hash只属历史。原53在实际采用、56完整24路径/3提交迁移重审及无开放直接依赖后关闭（2026-09-12T23:12:09Z），原分支和提交保留；56仅base改至52且head/Draft保持，其旧53实现不得覆盖当前main修复。本轮必要替代1、合并1、关闭旧PR1，开放35→34；零托管checks不称CI PASS。
- Ready: PR51同步实际main，持续Draft。组合预检tree `385a400749caf4cdfe821393bd016420aed579ac` 的food/Town生活/Town/UI/Main共297项、4644断言通过；最终运行时、素材与测试须逐blob匹配该预检后才引用，不能把main3001项当作PR51新全量。原640×360 PNG普通路径多帧、独立视觉与Human仍NOT_RUN。当前布局ledger及精确消费者授权、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；未顺带采用PR52/54或其后继。
- Following: PR54/59只读依赖盘点，不是实现许可；当前素材/ledger和原PNG门另验，原WIP/历史保持。


## 历史执行 capsule（A191 冻结验证器交付与原生停止线；复用既有PR87）
````

### fragment-0d55950f595a03a7eddc79c5f23e094e7ea061ddc2e4e320dced47cc7793cad5

来源：`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A192已合并[PR #93](https://github.com/ForTe13X/Jianghu/pull/93)，实际main `497be526eef0442a78589fccc6cdae69d8884b61` / tree `eaa3a765bfc392ad211eedcd85c2a6056bb9437e`。完整采用原53自身19路径并在独立24路径范围修复当前兼容：清河烧饼hp4/satiety20、真实买卖/消费及闭合瞬态回执；父Main/当前屏存活与坏catalog拒绝、15字段DTO、精确32件目录审计。已测 `6f0b02bae597aabc48aa24408fbbaab513cb8d51` / tree `8e8bc46baa25e8a376be4955caafdc62f612752c` 全GUT3001/62394断言/93脚本通过；food14/334、Main186/1641、审计15/171、编译182+2+1、Python387含1跳过及静态门通过。32件/五表CLI双跑20400B、独立同SHA `191716805f94fa95946ee5105705a39908a91dd5ee9d442c50c0c734625c72f6`。旧31计数失败及旧双错误期望失败两次中止回归均保留，不称PASS；旧报告/hash只属历史。原53在实际采用、56完整24路径/3提交迁移重审及无开放直接依赖后关闭（2026-09-12T23:12:09Z），原分支和提交保留；56仅base改至52且head/Draft保持，其旧53实现不得覆盖当前main修复。本轮必要替代1、合并1、关闭旧PR1，开放35→34；零托管checks不称CI PASS。 PR51同步实际main，持续Draft。组合预检tree `385a400749caf4cdfe821393bd016420aed579ac` 的food/Town生活/Town/UI/Main共297项、4644断言通过；最终运行时、素材与测试须逐blob匹配该预检后才引用，不能把main3001项当作PR51新全量。原640×360 PNG普通路径多帧、独立视觉与Human仍NOT_RUN。当前布局ledger及精确消费者授权、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；未顺带采用PR52/54或其后继。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-4f692124e865828188958e86fbada499109bec6004402bd1c555fc13ebf8633d

来源：`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `godot/labs/skeleton_lab/STATUS.md` added:3；`9fc7279a5c114ad129785bf12bf1e4c468525f55` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A192食物与当前目录兼容修复已采用；PR51原尺寸原生门未通过。
````

### fragment-35a765e261b2cc21081739606482770aa7ef08cfb06b6bb420bf923e47107ee3

来源：`a30e965a6ff1c9e53efdb9c4f6a0af87ca60614a` `godot/labs/skeleton_lab/STATUS.md` added:7；`9fc7279a5c114ad129785bf12bf1e4c468525f55` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A192已合并[PR #93](https://github.com/ForTe13X/Jianghu/pull/93)，实际main `497be526eef0442a78589fccc6cdae69d8884b61` / tree `eaa3a765bfc392ad211eedcd85c2a6056bb9437e`。完整采用原53自身19路径并在独立24路径范围修复当前兼容：清河烧饼hp4/satiety20、真实买卖/消费及闭合瞬态回执；父Main/当前屏存活与坏catalog拒绝、15字段DTO、精确32件目录审计。已测 `6f0b02bae597aabc48aa24408fbbaab513cb8d51` / tree `8e8bc46baa25e8a376be4955caafdc62f612752c` 全GUT3001/62394断言/93脚本通过；food14/334、Main186/1641、审计15/171、编译182+2+1、Python387含1跳过及静态门通过。32件/五表CLI双跑20400B、独立同SHA `191716805f94fa95946ee5105705a39908a91dd5ee9d442c50c0c734625c72f6`。旧31计数失败及旧双错误期望失败两次中止回归均保留，不称PASS；旧报告/hash只属历史。原53在实际采用、56完整24路径/3提交迁移重审及无开放直接依赖后关闭（2026-09-12T23:12:09Z），原分支和提交保留；56仅base改至52且head/Draft保持，其旧53实现不得覆盖当前main修复。本轮必要替代1、合并1、关闭旧PR1，开放35→34；零托管checks不称CI PASS。 PR51同步实际main，持续Draft。组合预检tree `385a400749caf4cdfe821393bd016420aed579ac` 的food/Town生活/Town/UI/Main共297项、4644断言通过；最终运行时、素材与测试须逐blob匹配该预检后才引用，不能把main3001项当作PR51新全量。原640×360 PNG普通路径多帧、独立视觉与Human仍NOT_RUN。当前布局ledger及精确消费者授权、A1/完整来源/生产素材与A165 HOLD/sourcefalse保持；未顺带采用PR52/54或其后继。
````

### fragment-495b202f146f91d991b794e2cf3386467b3cd5ce76f812286754c648d14dd5ed

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/BACKLOG.md` removed:3。

````text
## Current A192 — 食物交付与原生停止线 (2026-09-13)
````

### fragment-f6227eed3bec6c46fc4cbe00dc7de4504c9c79dd2762c3af805eaf9506355b52

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/BACKLOG.md` added:3。

````text
## Current A193 — 历史源契约采用与保留门 (2026-09-13)

- [x] A193-P63: A193已合并[PR #94](https://github.com/ForTe13X/Jianghu/pull/94)（2026-09-13T00:15:25Z），实际main `3ce686729c41f6121dc6487937b5ac693d0151e8` / tree `707f9ccb4f6846c44de72f6b90832491eb732b03`。独立采用原63自身五文档路径，原106行A65规范及pin完整保留在历史区，新增当前适用性停止线；不采用原62运行时、不重启旧源稿租约。原范围 `fd5d91032a885ebfd6d467ec10195a9654535c0f` / tree `dfb249f75895892a5b5421a510fced3ca8e17cf7` 与最终三行验证更新 `2553924d659af24bef1c06e2d9f692ff7c7e976a` 均经独立REFUTE；四发布pin、四manifest/316成员完整性一致，docs facts/一致性/零滞后通过。纯文档未重跑Godot；哈希一致不是来源权利或视觉批准。原63在完整实际采用及64依赖复核后于2026-09-13T00:17:36Z关闭；64仍Draft、原head/base保留，base63分支只是稳定历史比较，独有五文档一提交仍待当前main独立采用。本轮替代1、实际合并1、关闭旧PR1，开放34→33；原分支/唯一提交/WIP/封包保留，零托管checks不称CI PASS，保护403UNAVAILABLE。 PR51只同步本轮文档，运行时/素材/测试mode/blob须与先前 `115eca91e0ac959c960cd44f888374da83f6db03` 完全一致，持续Draft；历史组合297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉与Human仍NOT_RUN。PR52自身23路径的二段确认依赖51未入main的详情警告API，不能机械移植或默换载体。原54/59及62运行时未采用；Current下一安全批为原64契约的当前适用性、来源pin与停止线独立复核。当前layout ledger、精确消费者、A1/完整来源/权利与A165 HOLD/sourcefalse保持；旧A65派发不得覆盖当前历史锚点和材质要求。


## Historical A192 — 食物交付与原生停止线 (2026-09-13)
````

### fragment-2d49df10ce6cfbf4e0af5db50f896a76801c0b01db6620f802ac60bb58c04fad

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A192 食物交付与原生停止线；复用既有PR87）
````

### fragment-639502094fab6c418d8924c141be0cf80d9f475c47965eaf0b74d2b332a2147b

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/EXEC_PLAN.md` added:3。

````text
## 当前唯一执行 capsule（A193 历史源契约采用；复用既有PR87）

- Current: A193已合并[PR #94](https://github.com/ForTe13X/Jianghu/pull/94)（2026-09-13T00:15:25Z），实际main `3ce686729c41f6121dc6487937b5ac693d0151e8` / tree `707f9ccb4f6846c44de72f6b90832491eb732b03`。独立采用原63自身五文档路径，原106行A65规范及pin完整保留在历史区，新增当前适用性停止线；不采用原62运行时、不重启旧源稿租约。原范围 `fd5d91032a885ebfd6d467ec10195a9654535c0f` / tree `dfb249f75895892a5b5421a510fced3ca8e17cf7` 与最终三行验证更新 `2553924d659af24bef1c06e2d9f692ff7c7e976a` 均经独立REFUTE；四发布pin、四manifest/316成员完整性一致，docs facts/一致性/零滞后通过。纯文档未重跑Godot；哈希一致不是来源权利或视觉批准。原63在完整实际采用及64依赖复核后于2026-09-13T00:17:36Z关闭；64仍Draft、原head/base保留，base63分支只是稳定历史比较，独有五文档一提交仍待当前main独立采用。本轮替代1、实际合并1、关闭旧PR1，开放34→33；原分支/唯一提交/WIP/封包保留，零托管checks不称CI PASS，保护403UNAVAILABLE。
- Ready: PR51只同步本轮文档，运行时/素材/测试mode/blob须与先前 `115eca91e0ac959c960cd44f888374da83f6db03` 完全一致，持续Draft；历史组合297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉与Human仍NOT_RUN。PR52自身23路径的二段确认依赖51未入main的详情警告API，不能机械移植或默换载体。原54/59及62运行时未采用；Current下一安全批为原64契约的当前适用性、来源pin与停止线独立复核。当前layout ledger、精确消费者、A1/完整来源/权利与A165 HOLD/sourcefalse保持；旧A65派发不得覆盖当前历史锚点和材质要求。
- Following: 原64独立文档范围复核由root牵头，两名独立Git/REFUTE按新精确基线领取；不继承旧source生产租约或61/62运行时验收。


## 历史执行 capsule（A192 食物交付与原生停止线；复用既有PR87）
````

### fragment-b6185d8c837b8d553a92f2cdf8eab0ec4c5e15ab3888499ae81583e69a1bbe6a

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`9fc7279a5c114ad129785bf12bf1e4c468525f55` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A193已合并[PR #94](https://github.com/ForTe13X/Jianghu/pull/94)（2026-09-13T00:15:25Z），实际main `3ce686729c41f6121dc6487937b5ac693d0151e8` / tree `707f9ccb4f6846c44de72f6b90832491eb732b03`。独立采用原63自身五文档路径，原106行A65规范及pin完整保留在历史区，新增当前适用性停止线；不采用原62运行时、不重启旧源稿租约。原范围 `fd5d91032a885ebfd6d467ec10195a9654535c0f` / tree `dfb249f75895892a5b5421a510fced3ca8e17cf7` 与最终三行验证更新 `2553924d659af24bef1c06e2d9f692ff7c7e976a` 均经独立REFUTE；四发布pin、四manifest/316成员完整性一致，docs facts/一致性/零滞后通过。纯文档未重跑Godot；哈希一致不是来源权利或视觉批准。原63在完整实际采用及64依赖复核后于2026-09-13T00:17:36Z关闭；64仍Draft、原head/base保留，base63分支只是稳定历史比较，独有五文档一提交仍待当前main独立采用。本轮替代1、实际合并1、关闭旧PR1，开放34→33；原分支/唯一提交/WIP/封包保留，零托管checks不称CI PASS，保护403UNAVAILABLE。 PR51只同步本轮文档，运行时/素材/测试mode/blob须与先前 `115eca91e0ac959c960cd44f888374da83f6db03` 完全一致，持续Draft；历史组合297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉与Human仍NOT_RUN。PR52自身23路径的二段确认依赖51未入main的详情警告API，不能机械移植或默换载体。原54/59及62运行时未采用；Current下一安全批为原64契约的当前适用性、来源pin与停止线独立复核。当前layout ledger、精确消费者、A1/完整来源/权利与A165 HOLD/sourcefalse保持；旧A65派发不得覆盖当前历史锚点和材质要求。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-f675e98ee9aee52739ddc3e399dd594cc09e9803c8cd2ab0636c7fa606169a1b

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `godot/labs/skeleton_lab/STATUS.md` added:3；`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
> 最后更新：2026-09-13。A193历史源原型契约已独立采用；PR51原尺寸原生门未通过。
````

### fragment-18c757ef8eb96d6532550d4e105d5f909a7429815e9e844f05fb6c2acda0fc46

来源：`9fc7279a5c114ad129785bf12bf1e4c468525f55` `godot/labs/skeleton_lab/STATUS.md` added:7；`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `godot/labs/skeleton_lab/STATUS.md` removed:7。

````text
A193已合并[PR #94](https://github.com/ForTe13X/Jianghu/pull/94)（2026-09-13T00:15:25Z），实际main `3ce686729c41f6121dc6487937b5ac693d0151e8` / tree `707f9ccb4f6846c44de72f6b90832491eb732b03`。独立采用原63自身五文档路径，原106行A65规范及pin完整保留在历史区，新增当前适用性停止线；不采用原62运行时、不重启旧源稿租约。原范围 `fd5d91032a885ebfd6d467ec10195a9654535c0f` / tree `dfb249f75895892a5b5421a510fced3ca8e17cf7` 与最终三行验证更新 `2553924d659af24bef1c06e2d9f692ff7c7e976a` 均经独立REFUTE；四发布pin、四manifest/316成员完整性一致，docs facts/一致性/零滞后通过。纯文档未重跑Godot；哈希一致不是来源权利或视觉批准。原63在完整实际采用及64依赖复核后于2026-09-13T00:17:36Z关闭；64仍Draft、原head/base保留，base63分支只是稳定历史比较，独有五文档一提交仍待当前main独立采用。本轮替代1、实际合并1、关闭旧PR1，开放34→33；原分支/唯一提交/WIP/封包保留，零托管checks不称CI PASS，保护403UNAVAILABLE。 PR51只同步本轮文档，运行时/素材/测试mode/blob须与先前 `115eca91e0ac959c960cd44f888374da83f6db03` 完全一致，持续Draft；历史组合297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉与Human仍NOT_RUN。PR52自身23路径的二段确认依赖51未入main的详情警告API，不能机械移植或默换载体。原54/59及62运行时未采用；Current下一安全批为原64契约的当前适用性、来源pin与停止线独立复核。当前layout ledger、精确消费者、A1/完整来源/权利与A165 HOLD/sourcefalse保持；旧A65派发不得覆盖当前历史锚点和材质要求。
````

### fragment-85de35e863c12d190bc7bc40b357f1b4f6b05886c1bf4207188ed4fc54369cf4

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/BACKLOG.md` removed:3。

````text
## Current A193 — 历史源契约采用与保留门 (2026-09-13)
````

### fragment-d03c955901af43be0d71ac225e9540144a7feb1f2666a831c47e0c31f0fbae23

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/BACKLOG.md` added:3。

````text
## Current A194 — 历史准入契约交付与完整来源门 (2026-09-13)

- [x] A194-P64: A194已合并[PR #95](https://github.com/ForTe13X/Jianghu/pull/95)（2026-09-13T01:18:10Z），实际main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。独立采用原64自身五文档，原87行A68规范、六原稿pin与完整准入门保留在历史区；已纠正A38.2冻结合同/detached validator当前已采用的状态，不代表A1或72/157完整运行时批准。已审 `cccb9658c73f558ae09777fac3b65b5280d8b3ca` / tree `f45c7d9358027dda6784a6e2726f451c85e83311` 和最终三验证行 `e23cf3f7ef56c6ad24577cad8cdb98f50e0bb40c` 经独立REFUTE；A66源67成员/8020410B、协调25成员及manifest/review pin完整性一致，docs facts/一致性/零滞后通过，纯文档未重跑Godot。原64在实际完整采用及65完整十路径审查后于2026-09-13T01:21:25Z关闭；65原head/base/Draft保留，含参考PNG/手册/说明的独有工作未采用，其base64仅为稳定历史比较。原分支和唯一提交保留。本轮替代1、合并1、关闭旧PR1，开放33→32；零托管checks不称CI PASS，保护403UNAVAILABLE。 PR51只同步文档，运行时/素材/测试mode/blob须与先前 `cd1ed956c85569ce99edf34b90e768a8c7d6be85` 完全一致，持续Draft；历史297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉/Human仍NOT_RUN，PR52二段确认依赖51未入main的详情API，不能机械移植或默换载体。下一安全批由root审查原65完整十路径的参考图来源、手册和当前适用性，不能缩成五文档。当前layout ledger、精确消费者、完整source/rights/catalog、空生产pin/A1与A165 HOLD/sourcefalse保持；旧A65/A68 Ready和输出目录不激活制作租约，当前历史锚点和材质要求仍先行。


## Historical A193 — 历史源契约采用与保留门 (2026-09-13)
````

### fragment-c019120adc2bc5f8c6a7f1b1cf8064071a6192a1db077e5f5937d955f0044b7c

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A193 历史源契约采用；复用既有PR87）
````

### fragment-3c84704e3522084967195cf5340e7cbfd133394fd878ac63f16218d7546e4533

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/EXEC_PLAN.md` added:3。

````text
## 当前唯一执行 capsule（A194 历史准入契约交付；复用既有PR87）

- Current: A194已合并[PR #95](https://github.com/ForTe13X/Jianghu/pull/95)（2026-09-13T01:18:10Z），实际main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。独立采用原64自身五文档，原87行A68规范、六原稿pin与完整准入门保留在历史区；已纠正A38.2冻结合同/detached validator当前已采用的状态，不代表A1或72/157完整运行时批准。已审 `cccb9658c73f558ae09777fac3b65b5280d8b3ca` / tree `f45c7d9358027dda6784a6e2726f451c85e83311` 和最终三验证行 `e23cf3f7ef56c6ad24577cad8cdb98f50e0bb40c` 经独立REFUTE；A66源67成员/8020410B、协调25成员及manifest/review pin完整性一致，docs facts/一致性/零滞后通过，纯文档未重跑Godot。原64在实际完整采用及65完整十路径审查后于2026-09-13T01:21:25Z关闭；65原head/base/Draft保留，含参考PNG/手册/说明的独有工作未采用，其base64仅为稳定历史比较。原分支和唯一提交保留。本轮替代1、合并1、关闭旧PR1，开放33→32；零托管checks不称CI PASS，保护403UNAVAILABLE。
- Ready: PR51只同步文档，运行时/素材/测试mode/blob须与先前 `cd1ed956c85569ce99edf34b90e768a8c7d6be85` 完全一致，持续Draft；历史297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉/Human仍NOT_RUN，PR52二段确认依赖51未入main的详情API，不能机械移植或默换载体。下一安全批由root审查原65完整十路径的参考图来源、手册和当前适用性，不能缩成五文档。当前layout ledger、精确消费者、完整source/rights/catalog、空生产pin/A1与A165 HOLD/sourcefalse保持；旧A65/A68 Ready和输出目录不激活制作租约，当前历史锚点和材质要求仍先行。
- Following: root先按完整十路径审查原65；独立Git/REFUTE另领新精确范围，不继承旧源图生产、运行时或Human验收。


## 历史执行 capsule（A193 历史源契约采用；复用既有PR87）
````

### fragment-3b7a30fd627fe466f0ccba7aab7737f41ed856cbdb880663da2982a2864e21f8

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

````text
2026-09-13。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。A194已合并[PR #95](https://github.com/ForTe13X/Jianghu/pull/95)（2026-09-13T01:18:10Z），实际main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。独立采用原64自身五文档，原87行A68规范、六原稿pin与完整准入门保留在历史区；已纠正A38.2冻结合同/detached validator当前已采用的状态，不代表A1或72/157完整运行时批准。已审 `cccb9658c73f558ae09777fac3b65b5280d8b3ca` / tree `f45c7d9358027dda6784a6e2726f451c85e83311` 和最终三验证行 `e23cf3f7ef56c6ad24577cad8cdb98f50e0bb40c` 经独立REFUTE；A66源67成员/8020410B、协调25成员及manifest/review pin完整性一致，docs facts/一致性/零滞后通过，纯文档未重跑Godot。原64在实际完整采用及65完整十路径审查后于2026-09-13T01:21:25Z关闭；65原head/base/Draft保留，含参考PNG/手册/说明的独有工作未采用，其base64仅为稳定历史比较。原分支和唯一提交保留。本轮替代1、合并1、关闭旧PR1，开放33→32；零托管checks不称CI PASS，保护403UNAVAILABLE。 PR51只同步文档，运行时/素材/测试mode/blob须与先前 `cd1ed956c85569ce99edf34b90e768a8c7d6be85` 完全一致，持续Draft；历史297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉/Human仍NOT_RUN，PR52二段确认依赖51未入main的详情API，不能机械移植或默换载体。下一安全批由root审查原65完整十路径的参考图来源、手册和当前适用性，不能缩成五文档。当前layout ledger、精确消费者、完整source/rights/catalog、空生产pin/A1与A165 HOLD/sourcefalse保持；旧A65/A68 Ready和输出目录不激活制作租约，当前历史锚点和材质要求仍先行。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-40b6bc1ddc6b6be7f79380fe9e3390b46a95c4f0c1fa79d9343fcdbc9689cb69

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
> 最后更新：2026-09-13。A194历史源派生及完整准入契约已独立采用；PR51原尺寸原生门未通过。
````

### fragment-8774fa2caf57eff925f26db09cd798307e69405ed97ffdf4fb785ffce0d3aa6e

来源：`69ceefbfbb6c9591723312e84be0a2b74ceb4583` `godot/labs/skeleton_lab/STATUS.md` added:7。

````text
A194已合并[PR #95](https://github.com/ForTe13X/Jianghu/pull/95)（2026-09-13T01:18:10Z），实际main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。独立采用原64自身五文档，原87行A68规范、六原稿pin与完整准入门保留在历史区；已纠正A38.2冻结合同/detached validator当前已采用的状态，不代表A1或72/157完整运行时批准。已审 `cccb9658c73f558ae09777fac3b65b5280d8b3ca` / tree `f45c7d9358027dda6784a6e2726f451c85e83311` 和最终三验证行 `e23cf3f7ef56c6ad24577cad8cdb98f50e0bb40c` 经独立REFUTE；A66源67成员/8020410B、协调25成员及manifest/review pin完整性一致，docs facts/一致性/零滞后通过，纯文档未重跑Godot。原64在实际完整采用及65完整十路径审查后于2026-09-13T01:21:25Z关闭；65原head/base/Draft保留，含参考PNG/手册/说明的独有工作未采用，其base64仅为稳定历史比较。原分支和唯一提交保留。本轮替代1、合并1、关闭旧PR1，开放33→32；零托管checks不称CI PASS，保护403UNAVAILABLE。 PR51只同步文档，运行时/素材/测试mode/blob须与先前 `cd1ed956c85569ce99edf34b90e768a8c7d6be85` 完全一致，持续Draft；历史297项/4644断言不是本轮新测试。原640×360 PNG普通多帧、独立视觉/Human仍NOT_RUN，PR52二段确认依赖51未入main的详情API，不能机械移植或默换载体。下一安全批由root审查原65完整十路径的参考图来源、手册和当前适用性，不能缩成五文档。当前layout ledger、精确消费者、完整source/rights/catalog、空生产pin/A1与A165 HOLD/sourcefalse保持；旧A65/A68 Ready和输出目录不激活制作租约，当前历史锚点和材质要求仍先行。
````

### fragment-d141e6f852a4e3572d4bf5f8826d27ca5d908b9a7ff34be324e67e97c45a569c

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/BACKLOG.md` removed:3。

````text
## Current A194 — 历史准入契约交付与完整来源门 (2026-09-13)
````

### fragment-4536e3f29d1e482d0cb0a5075193ca27ad37b3732f1a083c843d07586c017ccf

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/BACKLOG.md` added:3。

````text
## 当前执行 A195 — 完整美术入口实际交付（2026-09-13）

A195已合并[PR96](https://github.com/ForTe13X/Jianghu/pull/96)（2026-09-13T02:20:49Z），实际main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。完整采用原65十路径历史文档/参考，PNG/prompt原blob保持，87仅两手册后续标准纳入；原65八段删改原文与四历史链接旧行完整保留。339成员/生成原图完整性重验一致、图已实际查看，docs事实/一致性/零滞后及独立REFUTE通过；无新runtime/Godot/native/Human结果。 原65历史base及分支提交保留；原66独有七路径/一提交尚未采用，保留原head/base/Draft，其base65仅为稳定历史比较。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六地形Ready和历史输出目录不激活制作。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原65于2026-09-13T02:23:00Z关闭，本轮开放32→31；原66七路径由root下一批完整审查。原分支和提交保留。


## Historical A194 — 历史准入契约交付与完整来源门 (2026-09-13)
````

### fragment-dc746a03f56069fdee2e64cfd57b6806683d170a9b913430d757bf8db4c36ba3

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/EXEC_PLAN.md` removed:3。

````text
## 当前唯一执行 capsule（A194 历史准入契约交付；复用既有PR87）
````

### fragment-7fe609cb7de1468d30e538447eee3851e250ef96a011a322d3655c5a2e592670

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/EXEC_PLAN.md` added:3。

````text
## 当前执行 A195 — 完整美术入口实际交付（2026-09-13）

A195已合并[PR96](https://github.com/ForTe13X/Jianghu/pull/96)（2026-09-13T02:20:49Z），实际main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。完整采用原65十路径历史文档/参考，PNG/prompt原blob保持，87仅两手册后续标准纳入；原65八段删改原文与四历史链接旧行完整保留。339成员/生成原图完整性重验一致、图已实际查看，docs事实/一致性/零滞后及独立REFUTE通过；无新runtime/Godot/native/Human结果。 原65历史base及分支提交保留；原66独有七路径/一提交尚未采用，保留原head/base/Draft，其base65仅为稳定历史比较。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六地形Ready和历史输出目录不激活制作。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原65于2026-09-13T02:23:00Z关闭，本轮开放32→31；原66七路径由root下一批完整审查。原分支和提交保留。


## 历史执行 capsule（A194 历史准入契约交付；复用既有PR87）
````

### fragment-af3647b04096338e3c8d20fe14a3088a17592f6db8fb4b24e1780e616ccf45f8

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`5f987448214457f365629b734832a0a0ca737f81` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`5f987448214457f365629b734832a0a0ca737f81` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:144；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:230。

````text
2026-09-13。A195已合并[PR96](https://github.com/ForTe13X/Jianghu/pull/96)（2026-09-13T02:20:49Z），实际main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。完整采用原65十路径历史文档/参考，PNG/prompt原blob保持，87仅两手册后续标准纳入；原65八段删改原文与四历史链接旧行完整保留。339成员/生成原图完整性重验一致、图已实际查看，docs事实/一致性/零滞后及独立REFUTE通过；无新runtime/Godot/native/Human结果。 原65历史base及分支提交保留；原66独有七路径/一提交尚未采用，保留原head/base/Draft，其base65仅为稳定历史比较。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六地形Ready和历史输出目录不激活制作。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原65于2026-09-13T02:23:00Z关闭，本轮开放32→31；原66七路径由root下一批完整审查。原分支和提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-a56c5cf07f4a5f15196c4496c93a427f0f44efaede946760ae66fc2ddf3656e0

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:119。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第119行；UTF-8 SHA256 `a56c5cf07f4a5f15196c4496c93a427f0f44efaede946760ae66fc2ddf3656e0`。

### fragment-995d2363bf32f3c062c91c70ea7a1dbd81b167609565d9d2662e4653d21b9b43

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:21。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第21行；UTF-8 SHA256 `995d2363bf32f3c062c91c70ea7a1dbd81b167609565d9d2662e4653d21b9b43`。

### fragment-85593eaffaa161a35cb34d29aadf1d388ba6f8c5d302629271394be8fbba1912

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:199。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第199行；UTF-8 SHA256 `85593eaffaa161a35cb34d29aadf1d388ba6f8c5d302629271394be8fbba1912`。

### fragment-e81e68f558f490404c00f39ac794dc9b8fa74baee494d443217dc1fa8df2df80

来源：`01c0ee2f6adcdff71e53a0b6e8db467ae0d4502e` `godot/labs/skeleton_lab/STATUS.md` added:2。

````text

## 当前执行 A195 — 完整美术入口实际交付（2026-09-13）

A195已合并[PR96](https://github.com/ForTe13X/Jianghu/pull/96)（2026-09-13T02:20:49Z），实际main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。完整采用原65十路径历史文档/参考，PNG/prompt原blob保持，87仅两手册后续标准纳入；原65八段删改原文与四历史链接旧行完整保留。339成员/生成原图完整性重验一致、图已实际查看，docs事实/一致性/零滞后及独立REFUTE通过；无新runtime/Godot/native/Human结果。 原65历史base及分支提交保留；原66独有七路径/一提交尚未采用，保留原head/base/Draft，其base65仅为稳定历史比较。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六地形Ready和历史输出目录不激活制作。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原65于2026-09-13T02:23:00Z关闭，本轮开放32→31；原66七路径由root下一批完整审查。原分支和提交保留。

````

### fragment-a343bbb746875bfc62cec6b4fc1a90eba92ef80c87b145e2a4d1b54ba4e75e00

来源：`5f987448214457f365629b734832a0a0ca737f81` `docs/BACKLOG.md` removed:3；`5f987448214457f365629b734832a0a0ca737f81` `docs/EXEC_PLAN.md` removed:3；`5f987448214457f365629b734832a0a0ca737f81` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A195 — 完整美术入口实际交付（2026-09-13）
````

### fragment-9f9fc82f43c136cf38479fb44b53cc9140e610f2b964c75ebd9a385044daff87

来源：`5f987448214457f365629b734832a0a0ca737f81` `docs/BACKLOG.md` added:3；`5f987448214457f365629b734832a0a0ca737f81` `docs/EXEC_PLAN.md` added:3；`5f987448214457f365629b734832a0a0ca737f81` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A196 — 历史源进度实际交付（2026-09-13）

A196已合并[PR97](https://github.com/ForTe13X/Jianghu/pull/97)（2026-09-13T03:15:19Z），实际main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。完整采用原66七文档历史源进度，A72原38行/所有新增历史段与三手册修订完整保留；当前手册未回退。六源/审查manifest共1003成员与相关采用记录完整性重验一致，docs事实/一致性/零滞后及独立REFUTE通过；没有安装源像素或新增Godot/原生/视觉/Human结果。 原66分支和提交保留；原67独有七路径/一提交尚未采用，保留原head/base/Draft，base66是稳定历史比较。下一批由root完整审查67的HUD和身份对照记录。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六HUD Ready、源限定采用和历史目录不激活制作。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原66于2026-09-13T03:17:29Z关闭，本轮开放31→30；原分支和唯一提交保留。


## 历史执行 A195 — 完整美术入口实际交付（2026-09-13）
````

### fragment-f8d825653e4db3f2354702124f187cf40f594f638ae5cb059c577a273d745f17

来源：`5f987448214457f365629b734832a0a0ca737f81` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`5f987448214457f365629b734832a0a0ca737f81` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:158；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:240。

````text
2026-09-13。A196已合并[PR97](https://github.com/ForTe13X/Jianghu/pull/97)（2026-09-13T03:15:19Z），实际main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。完整采用原66七文档历史源进度，A72原38行/所有新增历史段与三手册修订完整保留；当前手册未回退。六源/审查manifest共1003成员与相关采用记录完整性重验一致，docs事实/一致性/零滞后及独立REFUTE通过；没有安装源像素或新增Godot/原生/视觉/Human结果。 原66分支和提交保留；原67独有七路径/一提交尚未采用，保留原head/base/Draft，base66是稳定历史比较。下一批由root完整审查67的HUD和身份对照记录。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六HUD Ready、源限定采用和历史目录不激活制作。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原66于2026-09-13T03:17:29Z关闭，本轮开放31→30；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-f2675e1a830a94ff9b189478b1ca187f7a477329021a3b385afdeea40dbf3978

来源：`5f987448214457f365629b734832a0a0ca737f81` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:133。

````text

## 原PR66新增或修订文字（A72，2026-09-07历史；非当前租约）

当前交付入口：[A72 状态、消费者与依赖](QINGHE_ART_DELIVERY_STATUS_A72.md)。A69茶棚三源和A71六地形已源限定采用；A72与下一有限源任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

### A195原当前说明（历史）

2026-09-13。A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。此候选尚待独立精确树复核和实际main交付，不宣称本轮已合并。 两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A195交付说明（历史）

2026-09-13。A195已合并[PR96](https://github.com/ForTe13X/Jianghu/pull/96)（2026-09-13T02:20:49Z），实际main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。完整采用原65十路径历史文档/参考，PNG/prompt原blob保持，87仅两手册后续标准纳入；原65八段删改原文与四历史链接旧行完整保留。339成员/生成原图完整性重验一致、图已实际查看，docs事实/一致性/零滞后及独立REFUTE通过；无新runtime/Godot/native/Human结果。 原65历史base及分支提交保留；原66独有七路径/一提交尚未采用，保留原head/base/Draft，其base65仅为稳定历史比较。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六地形Ready和历史输出目录不激活制作。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原65于2026-09-13T02:23:00Z关闭，本轮开放32→31；原66七路径由root下一批完整审查。原分支和提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-ffca365ad581e45808ea385ec56d9fb0a728dd9371a18175f093028e8a7954df

来源：`5f987448214457f365629b734832a0a0ca737f81` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:217。

````text

## 原PR66新增或修订文字（A72，2026-09-07历史；非当前租约）

当前进度、消费者与交付依赖见 [美术交付入口 A72](QINGHE_ART_DELIVERY_STATUS_A72.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源与A71六地形已源限定采用；A72及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A72 入口。

### A195原当前说明（历史）

2026-09-13。A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。此候选尚待独立精确树复核和实际main交付，不宣称本轮已合并。 两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A195交付说明（历史）

2026-09-13。A195已合并[PR96](https://github.com/ForTe13X/Jianghu/pull/96)（2026-09-13T02:20:49Z），实际main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。完整采用原65十路径历史文档/参考，PNG/prompt原blob保持，87仅两手册后续标准纳入；原65八段删改原文与四历史链接旧行完整保留。339成员/生成原图完整性重验一致、图已实际查看，docs事实/一致性/零滞后及独立REFUTE通过；无新runtime/Godot/native/Human结果。 原65历史base及分支提交保留；原66独有七路径/一提交尚未采用，保留原head/base/Draft，其base65仅为稳定历史比较。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六地形Ready和历史输出目录不激活制作。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原65于2026-09-13T02:23:00Z关闭，本轮开放32→31；原66七路径由root下一批完整审查。原分支和提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-9ed7053a0737f39aa6a58b40efefcff63e36e886807f9efe62d0e2a63e5ab529

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/BACKLOG.md` removed:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/EXEC_PLAN.md` removed:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A196 — 历史源进度实际交付（2026-09-13）
````

### fragment-2259aee7442605d229c8162a38facf13353ff795077e2e747ab26ad9415feb54

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/BACKLOG.md` added:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/EXEC_PLAN.md` added:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A197 — HUD与身份历史入口实际交付（2026-09-13）

A197已合并[PR98](https://github.com/ForTe13X/Jianghu/pull/98)（2026-09-13T04:10:21Z），实际main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。完整采用原67七文档历史HUD与身份对照入口；A74原45行与全部新增历史段落保留，现行手册未回退。六源/审查manifest共842成员和相关采用记录完整性一致，docs三门及独立REFUTE通过；没有安装源像素或新增视觉/Godot/原生/Human结果。 原67分支/提交保留，原68独有七路径/一提交未采用，保留head/base/Draft，base67仅为稳定历史比较。下一批root完整审查68来源资格与派生约束。身份HOLD/MISMATCH/MISSING、代表帧边界、Town/Journal/A16C/battle来源区别、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；旧52帧Ready不发制作授权。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原67于2026-09-13T04:12:28Z关闭，本轮开放30→29；原分支和唯一提交保留。


## 历史执行 A196 — 历史源进度实际交付（2026-09-13）
````

### fragment-6367eff215cdbb8438b91d8e139b406999249be5bc7479358de1003db6f16ec1

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:170；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:252。

````text
2026-09-13。A197已合并[PR98](https://github.com/ForTe13X/Jianghu/pull/98)（2026-09-13T04:10:21Z），实际main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。完整采用原67七文档历史HUD与身份对照入口；A74原45行与全部新增历史段落保留，现行手册未回退。六源/审查manifest共842成员和相关采用记录完整性一致，docs三门及独立REFUTE通过；没有安装源像素或新增视觉/Godot/原生/Human结果。 原67分支/提交保留，原68独有七路径/一提交未采用，保留head/base/Draft，base67仅为稳定历史比较。下一批root完整审查68来源资格与派生约束。身份HOLD/MISMATCH/MISSING、代表帧边界、Town/Journal/A16C/battle来源区别、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；旧52帧Ready不发制作授权。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原67于2026-09-13T04:12:28Z关闭，本轮开放30→29；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-b87a0ba4bd89e9927e1ed9a21f344bb6f288afd42c0b96786d909952c82c277d

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:142；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:228。

````text
### PR87 A195交付说明（历史）
````

### fragment-2bcbebf48e76c067b60434ee39d8bdd327fe9c06b7617b84d4f41b4774594ecd

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:142；`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:228；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:142；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:228。

原文已完整保留于 `docs/BACKLOG.md` 第572行；UTF-8 SHA256 `2bcbebf48e76c067b60434ee39d8bdd327fe9c06b7617b84d4f41b4774594ecd`。

### fragment-4fc56f10f27ea9359eda7e35fb4e5202f0d8510ce2aa79db69af5f2774947d3c

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:144。

````text
本文件把方向转为制作与验收要求；具体项目的最新完成范围以当前交付入口为准，下方历史样板建议不自动代表当前待办。

当前交付入口：[A74 状态、消费者与依赖](QINGHE_ART_DELIVERY_STATUS_A74.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A74入口。文件名与目录约定不代表任务已派发或产物已存在。

现行A60战斗角色单元为48×48、枢轴为`[24,44]`；实际Town角色使用另一套dense32×48精灵。概念新比例必须按对应消费者原始尺度复核，不能把两种规格直接互换。所有表现继续跟随既有自动战斗报告及播放进度。

### A196原当前说明（历史）

2026-09-13。A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。 A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A196交付说明（历史）

2026-09-13。A196已合并[PR97](https://github.com/ForTe13X/Jianghu/pull/97)（2026-09-13T03:15:19Z），实际main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。完整采用原66七文档历史源进度，A72原38行/所有新增历史段与三手册修订完整保留；当前手册未回退。六源/审查manifest共1003成员与相关采用记录完整性重验一致，docs事实/一致性/零滞后及独立REFUTE通过；没有安装源像素或新增Godot/原生/视觉/Human结果。 原66分支和提交保留；原67独有七路径/一提交尚未采用，保留原head/base/Draft，base66是稳定历史比较。下一批由root完整审查67的HUD和身份对照记录。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六HUD Ready、源限定采用和历史目录不激活制作。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原66于2026-09-13T03:17:29Z关闭，本轮开放31→30；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-fa8b454d5fa54a518429280dfe358dfcb7ea3a96c5b9eb84f040e0b96f89e385

来源：`8978e4a0f8253d034a3dd2c5d808d2bd43df7c06` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:230。

````text
当前进度、消费者与交付依赖见 [美术交付入口 A74](QINGHE_ART_DELIVERY_STATUS_A74.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A74 入口。

### A196原当前说明（历史）

2026-09-13。A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。 A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A196交付说明（历史）

2026-09-13。A196已合并[PR97](https://github.com/ForTe13X/Jianghu/pull/97)（2026-09-13T03:15:19Z），实际main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。完整采用原66七文档历史源进度，A72原38行/所有新增历史段与三手册修订完整保留；当前手册未回退。六源/审查manifest共1003成员与相关采用记录完整性重验一致，docs事实/一致性/零滞后及独立REFUTE通过；没有安装源像素或新增Godot/原生/视觉/Human结果。 原66分支和提交保留；原67独有七路径/一提交尚未采用，保留原head/base/Draft，base66是稳定历史比较。下一批由root完整审查67的HUD和身份对照记录。A165 HOLD/sourcefalse、完整source/rights/catalog、当前layout/精确消费者、空production pin/A1保持；旧六HUD Ready、源限定采用和历史目录不激活制作。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原66于2026-09-13T03:17:29Z关闭，本轮开放31→30；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-51b2550897be67ca28b364f7560a5a6614a66aa0438603a602c2b83368faadf7

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/BACKLOG.md` removed:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/EXEC_PLAN.md` removed:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A197 — HUD与身份历史入口实际交付（2026-09-13）
````

### fragment-6c8b83d573ffacef9eefa8aaee1670a9dc6d2ee3145655ec549cfac0136b2afa

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/BACKLOG.md` added:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/EXEC_PLAN.md` added:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A198 — 来源资格历史入口实际交付（2026-09-13）

A198已合并[PR99](https://github.com/ForTe13X/Jianghu/pull/99)（2026-09-13T05:03:56Z），实际main `c393d428f2cdd51086e1ceb539019b655cd9bd70` / tree `a33b672658b78b8843fff6f969ad172428de9442`。完整采用原68七文档来源资格与派生约束历史；A76原76行及全部新增历史文字保留，现行手册未回退。五源/审查manifest538成员、21raw PNG和采用/选择pin完整性一致，docs三门与独立REFUTE通过；未安装源像素或新增视觉/Godot/原生/Human结果。 原68分支/提交保留，原69独有七路径/一提交未采用，保持head/base/Draft，base68仅为稳定历史比较。下一批root完整审查69人物派生证据与当前适用。A75旧52fit/A76旧21raw eligibility不续发制作/权利授权；21源22uses12零cell、三图计划与历史NOT_PRODUCED按当时阶段解释。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原68于2026-09-13T05:06:05Z关闭，本轮开放29→28；原分支和唯一提交保留。


## 历史执行 A197 — HUD与身份历史入口实际交付（2026-09-13）
````

### fragment-88422409e6f041f49f5c9d17bae345af7276e7945b7c04f19ba12d0ac5ae6c71

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:184；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:266。

````text
2026-09-13。A198已合并[PR99](https://github.com/ForTe13X/Jianghu/pull/99)（2026-09-13T05:03:56Z），实际main `c393d428f2cdd51086e1ceb539019b655cd9bd70` / tree `a33b672658b78b8843fff6f969ad172428de9442`。完整采用原68七文档来源资格与派生约束历史；A76原76行及全部新增历史文字保留，现行手册未回退。五源/审查manifest538成员、21raw PNG和采用/选择pin完整性一致，docs三门与独立REFUTE通过；未安装源像素或新增视觉/Godot/原生/Human结果。 原68分支/提交保留，原69独有七路径/一提交未采用，保持head/base/Draft，base68仅为稳定历史比较。下一批root完整审查69人物派生证据与当前适用。A75旧52fit/A76旧21raw eligibility不续发制作/权利授权；21源22uses12零cell、三图计划与历史NOT_PRODUCED按当时阶段解释。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原68于2026-09-13T05:06:05Z关闭，本轮开放29→28；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-9e9bb1119c61d89903f4e8f0b546a4bf31d1513d09f1c4b84bce8b7657e50cd1

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:156；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:238。

````text
### PR87 A196交付说明（历史）
````

### fragment-8168bac820ee919402d09a3dc97ad10a59c45c3fb3fec5b0293930b96e781280

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:156；`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:238。

原文已完整保留于 `docs/BACKLOG.md` 第585行；UTF-8 SHA256 `8168bac820ee919402d09a3dc97ad10a59c45c3fb3fec5b0293930b96e781280`。

### fragment-cf17bd3743c13b2b185551be43d4297c10acf391707d7e53f13c5716d84ded41

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:158。

````text
当前交付入口：[A76 状态、来源与依赖](QINGHE_SOURCE_ELIGIBILITY_A76.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。 下一步是单独租约下的两张静态和一张玩家动作图；三图未生成、实际动画未验。当前身份HOLD/MISMATCH与阿禾头像MISSING仍保留；源选择不是整体美术或运行时验收。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A76入口。文件名与目录约定不代表任务已派发或产物已存在。

### A197原当前说明（历史）

2026-09-13。A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。 历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A197交付说明（历史）

2026-09-13。A197已合并[PR98](https://github.com/ForTe13X/Jianghu/pull/98)（2026-09-13T04:10:21Z），实际main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。完整采用原67七文档历史HUD与身份对照入口；A74原45行与全部新增历史段落保留，现行手册未回退。六源/审查manifest共842成员和相关采用记录完整性一致，docs三门及独立REFUTE通过；没有安装源像素或新增视觉/Godot/原生/Human结果。 原67分支/提交保留，原68独有七路径/一提交未采用，保留head/base/Draft，base67仅为稳定历史比较。下一批root完整审查68来源资格与派生约束。身份HOLD/MISMATCH/MISSING、代表帧边界、Town/Journal/A16C/battle来源区别、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；旧52帧Ready不发制作授权。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原67于2026-09-13T04:12:28Z关闭，本轮开放30→29；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-e66176a07ba14815f2c7998ba1b6db7596f71968d391e5649d73c19318697c82

来源：`2cba9dd65195b73b2a5bab372c33d49b282343d6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:240。

````text
当前进度、消费者与交付依赖见 [来源准入与美术进度 A76](QINGHE_SOURCE_ELIGIBILITY_A76.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。 下一步是单独租约下的两张静态和一张玩家动作图；三图未生成、实际动画未验。当前身份HOLD/MISMATCH与阿禾头像MISSING仍保留；源选择不是整体美术或运行时验收。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A76 入口。

### A197原当前说明（历史）

2026-09-13。A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。 历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A197交付说明（历史）

2026-09-13。A197已合并[PR98](https://github.com/ForTe13X/Jianghu/pull/98)（2026-09-13T04:10:21Z），实际main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。完整采用原67七文档历史HUD与身份对照入口；A74原45行与全部新增历史段落保留，现行手册未回退。六源/审查manifest共842成员和相关采用记录完整性一致，docs三门及独立REFUTE通过；没有安装源像素或新增视觉/Godot/原生/Human结果。 原67分支/提交保留，原68独有七路径/一提交未采用，保留head/base/Draft，base67仅为稳定历史比较。下一批root完整审查68来源资格与派生约束。身份HOLD/MISMATCH/MISSING、代表帧边界、Town/Journal/A16C/battle来源区别、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；旧52帧Ready不发制作授权。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原67于2026-09-13T04:12:28Z关闭，本轮开放30→29；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-28e445b48e9a1237898794b46f63ee93eac5bf1ae2a477636dabf63b65a5f18d

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/BACKLOG.md` removed:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/EXEC_PLAN.md` removed:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A198 — 来源资格历史入口实际交付（2026-09-13）
````

### fragment-45196253a2ba2a81f9282ddead6df2b16a8e462d498caa4a1a93c330c1586ec8

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/BACKLOG.md` added:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/EXEC_PLAN.md` added:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A199 — 人物与动画历史入口实际交付（2026-09-13）

A199已合并[PR100](https://github.com/ForTe13X/Jianghu/pull/100)（2026-09-13T05:53:15Z），实际main `f3b1d0f4bebc53146578f33a4303f898e5060f71` / tree `cff282748289db8cadb6d7a228efec707751a0fb`。完整采用原69七文档人物派生与原生动画历史；A78原59行及全部新增修订历史文字保留，现行手册未回退。五源/审查/协调manifest271成员、三PNG/RGBA及采用pin完整性一致，docs三门与独立REFUTE通过；无新制作/播放/原生/视觉/Human结果。 原69分支/提交保留，原70独有七路径/一提交未采用，保持head/base/Draft，base69仅为稳定历史比较。下一批root完整审查70云裳来源对照与当前适用。A77的0观察/DEFERRED与A78后限定source-viewer动画采用保留时间及范围区别；153帧/26drops/3672配对不等于真实游戏旅程、每帧物理120ms或长期性能。旧云裳四图Ready不重发租约。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原69于2026-09-13T05:55:13Z关闭，本轮开放28→27；原分支和唯一提交保留。


## 历史执行 A198 — 来源资格历史入口实际交付（2026-09-13）
````

### fragment-c756b2e4925a1856bc25e4d8fc3909871449fe0954287b6f179fdce9bcb91fc1

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:197；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:277。

````text
2026-09-13。A199已合并[PR100](https://github.com/ForTe13X/Jianghu/pull/100)（2026-09-13T05:53:15Z），实际main `f3b1d0f4bebc53146578f33a4303f898e5060f71` / tree `cff282748289db8cadb6d7a228efec707751a0fb`。完整采用原69七文档人物派生与原生动画历史；A78原59行及全部新增修订历史文字保留，现行手册未回退。五源/审查/协调manifest271成员、三PNG/RGBA及采用pin完整性一致，docs三门与独立REFUTE通过；无新制作/播放/原生/视觉/Human结果。 原69分支/提交保留，原70独有七路径/一提交未采用，保持head/base/Draft，base69仅为稳定历史比较。下一批root完整审查70云裳来源对照与当前适用。A77的0观察/DEFERRED与A78后限定source-viewer动画采用保留时间及范围区别；153帧/26drops/3672配对不等于真实游戏旅程、每帧物理120ms或长期性能。旧云裳四图Ready不重发租约。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原69于2026-09-13T05:55:13Z关闭，本轮开放28→27；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-edc79d06189e419cf86049cb2e88d060dd250668648cfa17191cab7d556e557e

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:168；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:250。

````text
### PR87 A197交付说明（历史）
````

### fragment-696e1577ed6de3f948ff547f06b2a601489b75efa0ba309cef45e3f577f2da8a

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:168；`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:250。

原文已完整保留于 `docs/BACKLOG.md` 第598行；UTF-8 SHA256 `696e1577ed6de3f948ff547f06b2a601489b75efa0ba309cef45e3f577f2da8a`。

### fragment-a0a4755d670b6c05623bc2e53bf96b2a92ec7967b3066bab5a5c1e9c7336c2b3

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:170。

````text
2026-09-08。承接 [统一美术方向](FOUR_GAME_ART_SYNTHESIS.md)。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。

当前交付入口：[A78 候选、审查与依赖](QINGHE_ACTOR_CANDIDATE_STATUS_A78.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 A75的52帧适配与A76限定21原始输入准入已完成；不重复制作这三图。A78已补齐真实原尺寸源动画证据；深背景角色细节仍需真实场景复核。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A78入口。文件名与目录约定不代表任务已派发或产物已存在。

### A198原当前说明（历史）

2026-09-13。A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。 A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A198交付说明（历史）

2026-09-13。A198已合并[PR99](https://github.com/ForTe13X/Jianghu/pull/99)（2026-09-13T05:03:56Z），实际main `c393d428f2cdd51086e1ceb539019b655cd9bd70` / tree `a33b672658b78b8843fff6f969ad172428de9442`。完整采用原68七文档来源资格与派生约束历史；A76原76行及全部新增历史文字保留，现行手册未回退。五源/审查manifest538成员、21raw PNG和采用/选择pin完整性一致，docs三门与独立REFUTE通过；未安装源像素或新增视觉/Godot/原生/Human结果。 原68分支/提交保留，原69独有七路径/一提交未采用，保持head/base/Draft，base68仅为稳定历史比较。下一批root完整审查69人物派生证据与当前适用。A75旧52fit/A76旧21raw eligibility不续发制作/权利授权；21源22uses12零cell、三图计划与历史NOT_PRODUCED按当时阶段解释。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原68于2026-09-13T05:06:05Z关闭，本轮开放29→28；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-62925b55298351f8d80ba2bef0aa2ea639e8305cdd2578d14158e086b037d81c

来源：`8b449680d6d6dc7746e9059c33b45f70a3b8a3e2` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:252。

````text
2026-09-08。依据用户给出的四个 Steam 页面与清河项目现有资产约束整理。定位：**有烟火气的立体像素武侠，人物有性格，交手清楚利落。** 本文是美术执行指导；方向图与运行时资产分别验收。

当前进度、消费者与交付依赖见 [人物候选与美术进度 A78](QINGHE_ACTOR_CANDIDATE_STATUS_A78.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 A75的52帧适配与A76限定21原始输入准入已完成；不重复制作这三图。A78已补齐真实原尺寸源动画证据；深背景角色细节仍需真实场景复核。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A78 入口。

### A198原当前说明（历史）

2026-09-13。A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。 A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A198交付说明（历史）

2026-09-13。A198已合并[PR99](https://github.com/ForTe13X/Jianghu/pull/99)（2026-09-13T05:03:56Z），实际main `c393d428f2cdd51086e1ceb539019b655cd9bd70` / tree `a33b672658b78b8843fff6f969ad172428de9442`。完整采用原68七文档来源资格与派生约束历史；A76原76行及全部新增历史文字保留，现行手册未回退。五源/审查manifest538成员、21raw PNG和采用/选择pin完整性一致，docs三门与独立REFUTE通过；未安装源像素或新增视觉/Godot/原生/Human结果。 原68分支/提交保留，原69独有七路径/一提交未采用，保持head/base/Draft，base68仅为稳定历史比较。下一批root完整审查69人物派生证据与当前适用。A75旧52fit/A76旧21raw eligibility不续发制作/权利授权；21源22uses12零cell、三图计划与历史NOT_PRODUCED按当时阶段解释。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原68于2026-09-13T05:06:05Z关闭，本轮开放29→28；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-ccdeba3ba5087e7c240e9c03a84e334db35db79ca43176f7b0656f8f51bb9e84

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/BACKLOG.md` removed:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/EXEC_PLAN.md` removed:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A199 — 人物与动画历史入口实际交付（2026-09-13）
````

### fragment-c41107c667b2790400262465aaed8c3417b19fbe11dfff2006be258bf561976e

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/BACKLOG.md` added:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/EXEC_PLAN.md` added:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A200 — 云裳对照与屋顶拒绝历史入口实际交付（2026-09-13）

A200已合并[PR101](https://github.com/ForTe13X/Jianghu/pull/101)（2026-09-13T06:48:13Z），实际main `e14fa6f575f5a62d1214358885d31294eb9e73a8` / tree `979da411ca7950e9f89722a9cc41c27c9c801c2d`。完整采用原70七文档云裳对照与屋顶拒绝历史；A80原50行及全部新增修订历史文字保留，现行手册未回退。四份明示manifest71成员及补充历史证据、PNG/RGBA/alpha和采用/修订pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 原70分支/提交保留，原71独有七路径/一提交未采用，保持head/base/Draft，base70仅为稳定历史比较。下一批root完整审查71屋顶后继修订与限定采用历史。A79比较采用、A80机械PASS和视觉FAIL/source_adoption=false分别保留，root初看与复看更正不覆盖；32,672原掩码/9,664下部后继约束及雨篷/alpha保护仅为历史，不续发租约。样本数字/hash与上部候选沿用不构成视觉或局部源采用。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原70于2026-09-13T06:50:33Z关闭，本轮开放27→26；原分支和唯一提交保留。


## 历史执行 A199 — 人物与动画历史入口实际交付（2026-09-13）
````

### fragment-e73f4e621d506208c9360585b02c3c159fb18e1be4c4a2acb576e9a9404f65b7

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:211；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:291。

````text
2026-09-13。A200已合并[PR101](https://github.com/ForTe13X/Jianghu/pull/101)（2026-09-13T06:48:13Z），实际main `e14fa6f575f5a62d1214358885d31294eb9e73a8` / tree `979da411ca7950e9f89722a9cc41c27c9c801c2d`。完整采用原70七文档云裳对照与屋顶拒绝历史；A80原50行及全部新增修订历史文字保留，现行手册未回退。四份明示manifest71成员及补充历史证据、PNG/RGBA/alpha和采用/修订pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 原70分支/提交保留，原71独有七路径/一提交未采用，保持head/base/Draft，base70仅为稳定历史比较。下一批root完整审查71屋顶后继修订与限定采用历史。A79比较采用、A80机械PASS和视觉FAIL/source_adoption=false分别保留，root初看与复看更正不覆盖；32,672原掩码/9,664下部后继约束及雨篷/alpha保护仅为历史，不续发租约。样本数字/hash与上部候选沿用不构成视觉或局部源采用。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原70于2026-09-13T06:50:33Z关闭，本轮开放27→26；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-f52a8ee2fdf0e39c6486122fdf5cd16bc329ae83f696d607233f83845910db0e

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:182；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:264。

````text
### PR87 A198交付说明（历史）
````

### fragment-89a7f5847f41f3ec2e353d1620fdb88e8cd59e34503607e2abf54248ab3bf41c

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:182；`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:264。

原文已完整保留于 `docs/BACKLOG.md` 第614行；UTF-8 SHA256 `89a7f5847f41f3ec2e353d1620fdb88e8cd59e34503607e2abf54248ab3bf41c`。

### fragment-26c5f5508c6a038aaa325d1917f11df72481cf03d8c5b8afa0eab7adc60c30c9

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:184。

````text
当前交付入口：[A80 布庄屋顶、审查与依赖](QINGHE_CLOTH_ROOF_STATUS_A80.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。


A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A80入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A80入口。文件名与目录约定不代表任务已派发或产物已存在。

### A199原当前说明（历史）

2026-09-13。A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。 A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A199交付说明（历史）

2026-09-13。A199已合并[PR100](https://github.com/ForTe13X/Jianghu/pull/100)（2026-09-13T05:53:15Z），实际main `f3b1d0f4bebc53146578f33a4303f898e5060f71` / tree `cff282748289db8cadb6d7a228efec707751a0fb`。完整采用原69七文档人物派生与原生动画历史；A78原59行及全部新增修订历史文字保留，现行手册未回退。五源/审查/协调manifest271成员、三PNG/RGBA及采用pin完整性一致，docs三门与独立REFUTE通过；无新制作/播放/原生/视觉/Human结果。 原69分支/提交保留，原70独有七路径/一提交未采用，保持head/base/Draft，base69仅为稳定历史比较。下一批root完整审查70云裳来源对照与当前适用。A77的0观察/DEFERRED与A78后限定source-viewer动画采用保留时间及范围区别；153帧/26drops/3672配对不等于真实游戏旅程、每帧物理120ms或长期性能。旧云裳四图Ready不重发租约。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原69于2026-09-13T05:55:13Z关闭，本轮开放28→27；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-619be029ff51947bb6cc40e3a9190e497ab0443a4ca24a46c6f92866c5b22fec

来源：`afca304b79b3791f00b371f86bbd5acb49b85cc6` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:266。

````text
当前进度、消费者与交付依赖见 [布庄屋顶与美术进度 A80](QINGHE_CLOTH_ROOF_STATUS_A80.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。


A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A80入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

### A199原当前说明（历史）

2026-09-13。A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。 A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A199交付说明（历史）

2026-09-13。A199已合并[PR100](https://github.com/ForTe13X/Jianghu/pull/100)（2026-09-13T05:53:15Z），实际main `f3b1d0f4bebc53146578f33a4303f898e5060f71` / tree `cff282748289db8cadb6d7a228efec707751a0fb`。完整采用原69七文档人物派生与原生动画历史；A78原59行及全部新增修订历史文字保留，现行手册未回退。五源/审查/协调manifest271成员、三PNG/RGBA及采用pin完整性一致，docs三门与独立REFUTE通过；无新制作/播放/原生/视觉/Human结果。 原69分支/提交保留，原70独有七路径/一提交未采用，保持head/base/Draft，base69仅为稳定历史比较。下一批root完整审查70云裳来源对照与当前适用。A77的0观察/DEFERRED与A78后限定source-viewer动画采用保留时间及范围区别；153帧/26drops/3672配对不等于真实游戏旅程、每帧物理120ms或长期性能。旧云裳四图Ready不重发租约。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原69于2026-09-13T05:55:13Z关闭，本轮开放28→27；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-97514d0f1b815df39863d36b6877afbf786f1969f61857ce7320bb1f5c688fb5

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/BACKLOG.md` removed:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/EXEC_PLAN.md` removed:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A200 — 云裳对照与屋顶拒绝历史入口实际交付（2026-09-13）
````

### fragment-2f708d8e9a76e4757e574edb2a293beae6d178a7dbc3119e8a018332161c761d

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/BACKLOG.md` added:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/EXEC_PLAN.md` added:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A201 — 屋顶R1与后续限定视觉采用历史入口实际交付（2026-09-13）

A201已合并[PR102](https://github.com/ForTe13X/Jianghu/pull/102)（2026-09-13T07:43:25Z），实际main `2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4` / tree `01bfc9cb2c0d15846fb5717ac2357e13c3c305f3`。完整采用原71七文档屋顶R1与后续限定视觉采用历史；A82原33行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest63成员及两份协调manifest131成员共194次成员哈希、R1 PNG/RGBA和disposition/following pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原72自身七文档/一提交8bd3212e56fbbfd935144a7efb9f4fd4c6321fdd保持原base codex/qinghe-cloth-progress-a82/head/Draft作稳定历史比较；A83/A84回春堂三源仅比较历史待独立采用，不因后继包含或本批屋顶采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原71于2026-09-13T07:45:42Z关闭，本轮开放26→25；原分支和唯一提交保留。


## 历史执行 A200 — 云裳对照与屋顶拒绝历史入口实际交付（2026-09-13）
````

### fragment-b839ad197959aa30230ef127c40a84077991846fe224b81769be967f72fe6b67

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:227；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:307。

````text
2026-09-13。A201已合并[PR102](https://github.com/ForTe13X/Jianghu/pull/102)（2026-09-13T07:43:25Z），实际main `2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4` / tree `01bfc9cb2c0d15846fb5717ac2357e13c3c305f3`。完整采用原71七文档屋顶R1与后续限定视觉采用历史；A82原33行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest63成员及两份协调manifest131成员共194次成员哈希、R1 PNG/RGBA和disposition/following pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原72自身七文档/一提交8bd3212e56fbbfd935144a7efb9f4fd4c6321fdd保持原base codex/qinghe-cloth-progress-a82/head/Draft作稳定历史比较；A83/A84回春堂三源仅比较历史待独立采用，不因后继包含或本批屋顶采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原71于2026-09-13T07:45:42Z关闭，本轮开放26→25；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-5334abcc0d21731217647f3aa6cc75edff5185776d12901e86a55e5ef9954384

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:195；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:275。

````text
### PR87 A199交付说明（历史）
````

### fragment-d12d41275e161f26f70a9e2963d06ecc73df2053743c06a8b352c4629bcc7105

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:195；`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:275。

原文已完整保留于 `docs/BACKLOG.md` 第628行；UTF-8 SHA256 `d12d41275e161f26f70a9e2963d06ecc73df2053743c06a8b352c4629bcc7105`。

### fragment-d3c6408b8ee51637cf599fb6cf720b1b98df46f03ce96ea2b5efe015c8ce8ab1

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:197。

````text
当前交付入口：[A82 布庄屋顶R1、审查与依赖](QINGHE_CLOTH_ROOF_STATUS_A82.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A82入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A82当前结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A82入口。文件名与目录约定不代表任务已派发或产物已存在。

### A200原当前说明（历史）

2026-09-13。A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。 A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A200交付说明（历史）

2026-09-13。A200已合并[PR101](https://github.com/ForTe13X/Jianghu/pull/101)（2026-09-13T06:48:13Z），实际main `e14fa6f575f5a62d1214358885d31294eb9e73a8` / tree `979da411ca7950e9f89722a9cc41c27c9c801c2d`。完整采用原70七文档云裳对照与屋顶拒绝历史；A80原50行及全部新增修订历史文字保留，现行手册未回退。四份明示manifest71成员及补充历史证据、PNG/RGBA/alpha和采用/修订pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 原70分支/提交保留，原71独有七路径/一提交未采用，保持head/base/Draft，base70仅为稳定历史比较。下一批root完整审查71屋顶后继修订与限定采用历史。A79比较采用、A80机械PASS和视觉FAIL/source_adoption=false分别保留，root初看与复看更正不覆盖；32,672原掩码/9,664下部后继约束及雨篷/alpha保护仅为历史，不续发租约。样本数字/hash与上部候选沿用不构成视觉或局部源采用。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原70于2026-09-13T06:50:33Z关闭，本轮开放27→26；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-e6cd6a12c506464ec1cc56f3bddace7294cd0769ca2b49d9aac4ebd27d67407f

来源：`12bab95239a9018d8c08f648a39f136cc0e572df` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:277。

````text
当前进度、消费者与交付依赖见 [布庄屋顶R1与美术进度 A82](QINGHE_CLOTH_ROOF_STATUS_A82.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A82入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A82当前结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A82 入口。

### A200原当前说明（历史）

2026-09-13。A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。 A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A200交付说明（历史）

2026-09-13。A200已合并[PR101](https://github.com/ForTe13X/Jianghu/pull/101)（2026-09-13T06:48:13Z），实际main `e14fa6f575f5a62d1214358885d31294eb9e73a8` / tree `979da411ca7950e9f89722a9cc41c27c9c801c2d`。完整采用原70七文档云裳对照与屋顶拒绝历史；A80原50行及全部新增修订历史文字保留，现行手册未回退。四份明示manifest71成员及补充历史证据、PNG/RGBA/alpha和采用/修订pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 原70分支/提交保留，原71独有七路径/一提交未采用，保持head/base/Draft，base70仅为稳定历史比较。下一批root完整审查71屋顶后继修订与限定采用历史。A79比较采用、A80机械PASS和视觉FAIL/source_adoption=false分别保留，root初看与复看更正不覆盖；32,672原掩码/9,664下部后继约束及雨篷/alpha保护仅为历史，不续发租约。样本数字/hash与上部候选沿用不构成视觉或局部源采用。身份HOLD/MISMATCH/MISSING、A165 HOLD/sourcefalse、当前layout/精确消费者/完整source-rights/catalog/空production pin/A1保持；A38冻结合同/detached validator已在main。PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的详情API；零checks不称CI PASS，保护403UNAVAILABLE。 原70于2026-09-13T06:50:33Z关闭，本轮开放27→26；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-505df66f0fecd545f9e3654ab684985872f2c3e3da059a6c8029341870a1f83b

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/BACKLOG.md` removed:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/EXEC_PLAN.md` removed:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A201 — 屋顶R1与后续限定视觉采用历史入口实际交付（2026-09-13）
````

### fragment-3ab4e1f6b33260fab39462c8505fccd6e6f2c83ac56dd1c9234c3d2a15b4ef4b

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/BACKLOG.md` added:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/EXEC_PLAN.md` added:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A202 — 回春堂三源比较历史入口实际交付（2026-09-13）

A202已合并[PR103](https://github.com/ForTe13X/Jianghu/pull/103)（2026-09-13T08:33:19Z），实际main `28fe837c7452a4488865fd61aced22970a6e053f` / tree `2fec2298ffce779a36144f0c4b606a66093919eb`。完整采用原72七文档回春堂三源比较历史；A83/A84原23行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest28成员及协调manifest320成员共348次成员哈希、comparison disposition及原文全部SHA完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原73自身七文档/一提交3438da3d13728d6cb8eb6dca68cccb49a427ed03保持原base codex/qinghe-clinic-progress-a84/head/Draft作稳定历史比较；其A85/A86精确mask、保护背景及feasibility/PREP纠错工作待独立采用，不因后继包含或本批比较采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原72于2026-09-13T08:35:30Z关闭，本轮开放25→24；原分支和唯一提交保留。


## 历史执行 A201 — 屋顶R1与后续限定视觉采用历史入口实际交付（2026-09-13）
````

### fragment-fe3186094eedb43738a5e4a7070370ef55a1defb5de585ea054905b52ee52a7e

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:237；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:317。

````text
2026-09-13。A202已合并[PR103](https://github.com/ForTe13X/Jianghu/pull/103)（2026-09-13T08:33:19Z），实际main `28fe837c7452a4488865fd61aced22970a6e053f` / tree `2fec2298ffce779a36144f0c4b606a66093919eb`。完整采用原72七文档回春堂三源比较历史；A83/A84原23行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest28成员及协调manifest320成员共348次成员哈希、comparison disposition及原文全部SHA完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原73自身七文档/一提交3438da3d13728d6cb8eb6dca68cccb49a427ed03保持原base codex/qinghe-clinic-progress-a84/head/Draft作稳定历史比较；其A85/A86精确mask、保护背景及feasibility/PREP纠错工作待独立采用，不因后继包含或本批比较采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原72于2026-09-13T08:35:30Z关闭，本轮开放25→24；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-a0f5322a2522ec0a8ef861b72b12bfcf8ebea1c50429016b8b0df4e50433bbea

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:209；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:289。

````text
### PR87 A200交付说明（历史）
````

### fragment-5c998abfb4632f81e391b66411fe18dbae3c380f7f75bc781c2501cc0642e88b

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:209；`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:289。

原文已完整保留于 `docs/BACKLOG.md` 第643行；UTF-8 SHA256 `5c998abfb4632f81e391b66411fe18dbae3c380f7f75bc781c2501cc0642e88b`。

### fragment-e9d14dc108e767abcd03e24120bbefd8d4d0479f11cb2309fee381e1c2040135

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:211。

````text
当前交付入口：[回春堂三源比较与当前进度](QINGHE_CLINIC_STATUS_A83.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见当前入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

历史A82结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A84当前进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见当前入口。文件名与目录约定不代表任务已派发或产物已存在。

### A201原当前说明（历史）

2026-09-13。A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A201交付说明（历史）

2026-09-13。A201已合并[PR102](https://github.com/ForTe13X/Jianghu/pull/102)（2026-09-13T07:43:25Z），实际main `2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4` / tree `01bfc9cb2c0d15846fb5717ac2357e13c3c305f3`。完整采用原71七文档屋顶R1与后续限定视觉采用历史；A82原33行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest63成员及两份协调manifest131成员共194次成员哈希、R1 PNG/RGBA和disposition/following pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原72自身七文档/一提交8bd3212e56fbbfd935144a7efb9f4fd4c6321fdd保持原base codex/qinghe-cloth-progress-a82/head/Draft作稳定历史比较；A83/A84回春堂三源仅比较历史待独立采用，不因后继包含或本批屋顶采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原71于2026-09-13T07:45:42Z关闭，本轮开放26→25；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-12a565407c31b25d6920bc58f6c682964855bab558edba47e438f577ee1156d8

来源：`1ada53a48165a6935093a823ce338a6fa6c42761` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:291。

````text
当前进度、消费者与交付依赖见 [回春堂三源比较与当前进度](QINGHE_CLINIC_STATUS_A83.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见当前入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

历史A82结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A84当前进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在当前入口。

### A201原当前说明（历史）

2026-09-13。A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A201交付说明（历史）

2026-09-13。A201已合并[PR102](https://github.com/ForTe13X/Jianghu/pull/102)（2026-09-13T07:43:25Z），实际main `2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4` / tree `01bfc9cb2c0d15846fb5717ac2357e13c3c305f3`。完整采用原71七文档屋顶R1与后续限定视觉采用历史；A82原33行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest63成员及两份协调manifest131成员共194次成员哈希、R1 PNG/RGBA和disposition/following pin完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原72自身七文档/一提交8bd3212e56fbbfd935144a7efb9f4fd4c6321fdd保持原base codex/qinghe-cloth-progress-a82/head/Draft作稳定历史比较；A83/A84回春堂三源仅比较历史待独立采用，不因后继包含或本批屋顶采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原71于2026-09-13T07:45:42Z关闭，本轮开放26→25；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-60aaca5600ceada7b67e2a3b3c7e819ee817c9296270d05ec9b2b251415f70d0

来源：`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/BACKLOG.md` removed:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/EXEC_PLAN.md` removed:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A202 — 回春堂三源比较历史入口实际交付（2026-09-13）
````

### fragment-dd04e6a965f4ddcb87cccad273746936252a6195e95fe8af5f15b32f5efb7ea1

来源：`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/BACKLOG.md` added:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/EXEC_PLAN.md` added:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A203 — 回春堂屋顶范围与制作资格历史入口实际交付（2026-09-13）

A203已合并[PR104](https://github.com/ForTe13X/Jianghu/pull/104)（2026-09-13T09:32:43Z），实际main `acfc20322c60c8a0996ebee2fe3b1554e3880225` / tree `2afdad91ff0a94d3a32f55ffb6877e79f48d378c`。完整采用原73七文档回春堂屋顶范围与制作资格历史；main已有A202完整入口及A85/A86原42行及全部新增修订历史文字保留，现行手册未回退。五份manifest共75次成员哈希、53760字节mask及6010/47750分区、feasibility/PREP erratum及原文pins完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74自身七文档/一提交57b8f925c4461064483a590a4182bd2802fafa07保持原base codex/qinghe-clinic-mask-progress-a86/head/Draft作稳定历史比较；其A87/A88精确PNG和技术/视觉及限定源采用历史待独立审查，不因本批mask规划采用或后继包含而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原73于2026-09-13T09:38:20Z关闭，本轮开放24→23；原分支和唯一提交保留。


## 历史执行 A202 — 回春堂三源比较历史入口实际交付（2026-09-13）
````

### fragment-fdaa9164a1aebc1327345f7193c079f63b0bffde8b0773ae84ba6a2a2fb3ed7e

来源：`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第232行；UTF-8 SHA256 `fdaa9164a1aebc1327345f7193c079f63b0bffde8b0773ae84ba6a2a2fb3ed7e`。

### fragment-2e2afa53677ed453061ae317d602330dfab53f608d1b86f34a98e571bded2d52

来源：`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:225；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:305。

````text
### PR87 A201交付说明（历史）
````

### fragment-ce6fee9cccb2166740a6e889008392590608c8b7423950702333f19660eb397f

来源：`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:225；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:305。

原文已完整保留于 `docs/BACKLOG.md` 第656行；UTF-8 SHA256 `ce6fee9cccb2166740a6e889008392590608c8b7423950702333f19660eb397f`。

### fragment-d7366c2dc99fd19f4c3abaab9db33281daa822c1c93f424be011c0743fa8a144

来源：`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:227；`a2c38917330c62caea43b0640d3d73c0a461c47f` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:307。

````text
历史A84进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A86当前进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

### A202原当前说明（历史）

2026-09-13。A202独立整合原PR72自身七文档/一提交；输入main 2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4 / tree 01bfc9cb2c0d15846fb5717ac2357e13c3c305f3。PR102已于2026-09-13T07:43:25Z采用原71，原71于07:45:42Z关闭。保留A83/A84原23行及原72全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原72处置见A202 DELIVERED.json，不预先声称合并。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A202交付说明（历史）

2026-09-13。A202已合并[PR103](https://github.com/ForTe13X/Jianghu/pull/103)（2026-09-13T08:33:19Z），实际main `28fe837c7452a4488865fd61aced22970a6e053f` / tree `2fec2298ffce779a36144f0c4b606a66093919eb`。完整采用原72七文档回春堂三源比较历史；A83/A84原23行及全部新增修订历史文字保留，现行手册未回退。三份明示manifest28成员及协调manifest320成员共348次成员哈希、comparison disposition及原文全部SHA完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原73自身七文档/一提交3438da3d13728d6cb8eb6dca68cccb49a427ed03保持原base codex/qinghe-clinic-progress-a84/head/Draft作稳定历史比较；其A85/A86精确mask、保护背景及feasibility/PREP纠错工作待独立采用，不因后继包含或本批比较采用而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原72于2026-09-13T08:35:30Z关闭，本轮开放25→24；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-1cc493a7756f8be193203bdd6731e03a5d6d570460475cffeb6a90e783821538

来源：`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/BACKLOG.md` removed:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/EXEC_PLAN.md` removed:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A203 — 回春堂屋顶范围与制作资格历史入口实际交付（2026-09-13）
````

### fragment-fab923b163fac8231b234fb1895fe54a5e9d548b72a4f968aa9f1426d400a205

来源：`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/BACKLOG.md` added:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/EXEC_PLAN.md` added:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A204 — 回春堂屋顶限定源采用历史入口实际交付（2026-09-13）

A204已合并[PR105](https://github.com/ForTe13X/Jianghu/pull/105)（2026-09-13T10:27:52Z），实际main `08de977a8e73cd8cc8f1c262a535f7d5b136c074` / tree `6d9f8b673535f72009a3786986c38a2f8e7145e6`。完整采用原74七文档A87/A88回春堂屋顶限定源采用历史；main已有A203完整入口、原65行及全部新增修订文字保留，现行手册未回退。六份manifest共394次成员哈希及精确1924字节PNG一致，docs三门与独立REFUTE通过；无新制作/视觉改判/运行时或Human结果。 原74完整变化实际采用后才关闭；原75继续保留head20a01f091e7ce09b41bf5b2b408df1b357bc62b6、base codex/qinghe-clinic-source-progress-a88与Draft，独有A90三源来源/声明式绑定及两手册历史精简另审，本批未采用后继独有工作。A87历史限定采用单张回春堂屋顶源输入，精确PNG1924字节SHA 074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c、RGBA SHA 881d131489c59fb9e2e94248bf578c754bcfb449d755a1a3335fbe19a56c69f7；不扩为三源整组、完整权利、运行时或当前视觉采用。明确授权的RGB材质裁剪在两次原代码回放后使用，55原操作几何/顺序和18项RGB范围保持，6010允许像素RGB改变，47750固定像素/全部alpha/透明RGBA/84药盘周边保护背景保持；未读取原PNG或oracle像素作为制作输入。历史作者1颜色方案、6屋顶+2配套回放、13控制含11拒绝、6次查看；独立27最终控制含25拒绝、实际19屋顶回放包括编码器及反例工具重试；独立5原图+3最终查看及root4查看均是A87旧证据，不是A204新渲染/视觉审查。默认叠合只露窄立面，不证明入口、碰撞、屋顶切换或治疗玩法。A88只同步文档，旧Ready三源核对不续发生产租约；后继75独有绑定工作另审。224×240/region[8,8,208,224]、footprint[432,80,208,224]、南门[528,288,16,16]、单层、床NONE/休息FORBIDDEN/无楼梯无二楼保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74于2026-09-13T10:30:05Z关闭，本轮开放23→22；原分支和唯一提交保留。


## 历史执行 A203 — 回春堂屋顶范围与制作资格历史入口实际交付（2026-09-13）
````

### fragment-019ba8fac97c327ad4146f3d101518aabb5127fa87a1ea6f77218d92ac4fea68

来源：`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第226行；UTF-8 SHA256 `019ba8fac97c327ad4146f3d101518aabb5127fa87a1ea6f77218d92ac4fea68`。

### fragment-e91d4597d513890c712db521fa92789f51388c5cae77f80e91c99063a7789292

来源：`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:235；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:315。

````text
### PR87 A202交付说明（历史）
````

### fragment-6a8085f48a3fca79f0ac03c84f50c6d58559e955872e5b11b73c41c6a8b41958

来源：`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:235；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:315。

原文已完整保留于 `docs/BACKLOG.md` 第669行；UTF-8 SHA256 `6a8085f48a3fca79f0ac03c84f50c6d58559e955872e5b11b73c41c6a8b41958`。

### fragment-f00133b76dd2e324e4e728807db1e15e5d769d3882440192bbf46719e90f12b4

来源：`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:237；`d36ee6e5e4ad21dc10216a0a7297ab046c8b6935` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:317。

````text
历史A86进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

A88当前进度：A87已制作并限定采用一张回春堂屋顶RGB材质候选：重复横纹对比减弱，原屋面明暗与药盘苔点保持；独立技术及原尺寸视觉审查通过。仅6010个允许像素改变RGB，47750固定像素、全部alpha和84个药盘周边保护背景保持。 精确PNG SHA `074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c`，1924字节；仅作为A17 Town回春堂屋顶后续源输入，不授予三源整组或运行时准入。 原55个绘制操作的几何和顺序、18个瓦纹操作的RGB范围保持；A87在两次原代码回放后使用明确授权的材质RGB裁剪，制作未读取原始PNG或oracleRGBA像素。药盘旁微小固定短亮段仍贴近物件，原尺寸视觉未见干扰性光晕或矩形补丁；默认叠合仅露出窄立面，不能证明入口交互、碰撞或屋顶切换。 下一有限任务是回春堂三源来源与绑定核对包：既有外观、一楼输入，加A87精确屋顶；核对canonical ID、路径、224×240画布、region[8,8,208,224]及单层语义。root先核对新基线和输入，再授予独立outputs-only租约；不重做已采用屋顶，不新增源像素，不从绑定清单推导整包准入。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。 最新限制见当前入口。

### A203原当前说明（历史）

2026-09-13。A203独立整合原PR73自身七文档/一提交；输入main 28fe837c7452a4488865fd61aced22970a6e053f / tree 2fec2298ffce779a36144f0c4b606a66093919eb。PR103已于2026-09-13T08:33:19Z采用原72，原72于08:35:30Z关闭。保留A85/A86原42行及原73全部新增修订文字，main已采用的A83/A84和当前两手册/A165限制不回退。实际本轮采用及原73处置见A203 DELIVERED.json，不预先声称合并。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A203交付说明（历史）

2026-09-13。A203已合并[PR104](https://github.com/ForTe13X/Jianghu/pull/104)（2026-09-13T09:32:43Z），实际main `acfc20322c60c8a0996ebee2fe3b1554e3880225` / tree `2afdad91ff0a94d3a32f55ffb6877e79f48d378c`。完整采用原73七文档回春堂屋顶范围与制作资格历史；main已有A202完整入口及A85/A86原42行及全部新增修订历史文字保留，现行手册未回退。五份manifest共75次成员哈希、53760字节mask及6010/47750分区、feasibility/PREP erratum及原文pins完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74自身七文档/一提交57b8f925c4461064483a590a4182bd2802fafa07保持原base codex/qinghe-clinic-mask-progress-a86/head/Draft作稳定历史比较；其A87/A88精确PNG和技术/视觉及限定源采用历史待独立审查，不因本批mask规划采用或后继包含而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原73于2026-09-13T09:38:20Z关闭，本轮开放24→23；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-e662d4aa2ec15dcf6a124fbff6eb922621811dc54137c88322a777f25cfe1735

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/BACKLOG.md` removed:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/EXEC_PLAN.md` removed:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A204 — 回春堂屋顶限定源采用历史入口实际交付（2026-09-13）
````

### fragment-c521a4de1cc7f1201e207dbf74eca0a0651f482fb896b86d4f12e93dfee85e47

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/BACKLOG.md` added:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/EXEC_PLAN.md` added:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A205 — 回春堂来源映射历史与手册归档实际交付（2026-09-13）

A205已合并[PR106](https://github.com/ForTe13X/Jianghu/pull/106)（2026-09-13T11:25:35Z），实际main `ee9edcc6cc3d5158e47cfdfe33b5f1b567ca031a` / tree `8f65f46f79379bd05304ee0c885195396b5d987e`。完整采用原75七文档A90三源声明式映射历史；另加两份同目录历史归档，共九文档。main A204入口全文、原86行、全部新增修订及被精简历史原文可恢复，现行规范不回退。十份manifest共190次成员哈希与来源pins一致，docs三门及独立REFUTE通过；无新PNG/源采用/视觉/运行时或Human结果。 原75全部变化实际采用后才关闭；原76保留head02312c9792b9fe0969433f3062bbdb9d3ec7c3e8、base codex/qinghe-clinic-map-progress-a90及Draft，其自身五文档/一提交四海比较与楼梯字段勘误另审。A90只接受三源来源/声明式映射核对：外观与一楼为A46原始输入经A83保留，屋顶为A87精确1924字节PNG限定源；不是新源采用、整组三源或运行时准入。outside为exterior再roof，合法qinghe.huichun_clinic/floor_1只选一楼，错误site/floor拒绝是元数据规则；planned路径及.import/PLANNED_UNBOUND不是安装或运行。224×240/region[8,8,208,224]/pivot[0,0]/unit1、footprint[432,80,208,224]、south door[528,288,16,16]及doorcell[33,18]保持；仅一层、bedNONE/restFORBIDDEN/stairnull。129可达格来自旧契约，本轮未运行碰撞或游戏；独立历史1映射正例/40mutation拒绝/6route控制含4拒绝不计为A205新测试。旧Ready不续发制作租约，后继76四海比较/楼梯字段勘误另审。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原75于2026-09-13T11:28:02Z关闭，本轮开放22→21；原分支和唯一提交保留。


## 历史执行 A204 — 回春堂屋顶限定源采用历史入口实际交付（2026-09-13）
````

### fragment-32d2de6863dc52a935ea08475250de62599c9d11b85ca3aadb71c6de7b47b36c

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第237行；UTF-8 SHA256 `32d2de6863dc52a935ea08475250de62599c9d11b85ca3aadb71c6de7b47b36c`。

### fragment-570a1bbbf064467e1b274607a1aac81ab0fc92efbdfa62238e3b05c0048aedf4

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:134；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:218。

原文已完整保留于 `docs/BACKLOG.md` 第559行；UTF-8 SHA256 `570a1bbbf064467e1b274607a1aac81ab0fc92efbdfa62238e3b05c0048aedf4`。

### fragment-62fe7cf4904a24f93ecbf713ec32db648f38b7417e100fb9df206e3a7879ee3f

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:134；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:218。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第134行；UTF-8 SHA256 `62fe7cf4904a24f93ecbf713ec32db648f38b7417e100fb9df206e3a7879ee3f`。

### fragment-c451bed5ed2c8d758a4be4c6c3033dc6fb644f9c65d7bee069dfa0bd0e8f256c

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:136。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第11行；UTF-8 SHA256 `c451bed5ed2c8d758a4be4c6c3033dc6fb644f9c65d7bee069dfa0bd0e8f256c`。

### fragment-9de12a4217678191f4c6ba69e6689d8f3efc65b9dc9618ab87ea65cfcb465a2c

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:136。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第136行；UTF-8 SHA256 `9de12a4217678191f4c6ba69e6689d8f3efc65b9dc9618ab87ea65cfcb465a2c`。

### fragment-b56edcd998797e7d3d1a5bf2343a695be9060af5c86c1c1cd78e7b662d2145fa

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:138；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:224。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第13行；UTF-8 SHA256 `b56edcd998797e7d3d1a5bf2343a695be9060af5c86c1c1cd78e7b662d2145fa`。

### fragment-7a4a48f923bcde1cb9fa3a9ff2b52106c2b6aacae201ae69c786972237ab0691

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:138；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:222。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第138行；UTF-8 SHA256 `7a4a48f923bcde1cb9fa3a9ff2b52106c2b6aacae201ae69c786972237ab0691`。

### fragment-b6499202376593c8d65e147752b4021e7ec2607b95e2b2717c865cc71569d109

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:140；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:226。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第15行；UTF-8 SHA256 `b6499202376593c8d65e147752b4021e7ec2607b95e2b2717c865cc71569d109`。

### fragment-bfd43279992c3e90a0c6bac2c1874dcd0dbb1ee6aa765b7b485ccf50fb544892

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:140；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:224。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第140行；UTF-8 SHA256 `bfd43279992c3e90a0c6bac2c1874dcd0dbb1ee6aa765b7b485ccf50fb544892`。

### fragment-7a1c4fa0f1a1d237d75052678dd2b89b5f28a54c2c93df82b335bf6e79d5ac53

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:142；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:226。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第142行；UTF-8 SHA256 `7a1c4fa0f1a1d237d75052678dd2b89b5f28a54c2c93df82b335bf6e79d5ac53`。

### fragment-76f8c6b915dfb490b3cf46c53c7239fa9b7227cd8e1956d68435b5cf03436a93

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:144。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第19行；UTF-8 SHA256 `76f8c6b915dfb490b3cf46c53c7239fa9b7227cd8e1956d68435b5cf03436a93`。

### fragment-d543d36aa00f96c1945534803d52a10921c55fd6522fac1df9547ad0a1fa9fb8

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:144；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:228。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第144行；UTF-8 SHA256 `d543d36aa00f96c1945534803d52a10921c55fd6522fac1df9547ad0a1fa9fb8`。

### fragment-bc6910bd567fd05d660e6270c36e6d35523571d057ada8fdb3f995e6b7265036

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:146。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第21行；UTF-8 SHA256 `bc6910bd567fd05d660e6270c36e6d35523571d057ada8fdb3f995e6b7265036`。

### fragment-7ab5f54e213f8a7f2d6aa15f49e5121a7615a06b851de12ec73bb81d6b59c02f

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:146；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:230。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第146行；UTF-8 SHA256 `7ab5f54e213f8a7f2d6aa15f49e5121a7615a06b851de12ec73bb81d6b59c02f`。

### fragment-38476d47de0fbfed9ef1350d831da2be3b6ba74d5da459eb15b802a1f779905c

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:148。

````text
A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A74入口。文件名与目录约定不代表任务已派发或产物已存在。

现行A60战斗角色单元为48×48、枢轴为`[24,44]`；实际Town角色使用另一套dense32×48精灵。概念新比例必须按对应消费者原始尺度复核，不能把两种规格直接互换。所有表现继续跟随既有自动战斗报告及播放进度。

### A196原当前说明（历史）

2026-09-13。A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。 A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR68新增或修订文字（A76，2026-09-07历史；非当前租约）

当前交付入口：[A76 状态、来源与依赖](QINGHE_SOURCE_ELIGIBILITY_A76.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。 下一步是单独租约下的两张静态和一张玩家动作图；三图未生成、实际动画未验。当前身份HOLD/MISMATCH与阿禾头像MISSING仍保留；源选择不是整体美术或运行时验收。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A76入口。文件名与目录约定不代表任务已派发或产物已存在。

### A197原当前说明（历史）

2026-09-13。A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。 历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR69新增或修订文字（A78，2026-09-08历史；非当前租约）

2026-09-08。承接 [统一美术方向](FOUR_GAME_ART_SYNTHESIS.md)。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。

当前交付入口：[A78 候选、审查与依赖](QINGHE_ACTOR_CANDIDATE_STATUS_A78.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 A75的52帧适配与A76限定21原始输入准入已完成；不重复制作这三图。A78已补齐真实原尺寸源动画证据；深背景角色细节仍需真实场景复核。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A78入口。文件名与目录约定不代表任务已派发或产物已存在。

### A198原当前说明（历史）

2026-09-13。A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。 A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR70新增或修订文字（A80，2026-09-08历史；非当前租约）

当前交付入口：[A80 布庄屋顶、审查与依赖](QINGHE_CLOTH_ROOF_STATUS_A80.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。


A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A80入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A80入口。文件名与目录约定不代表任务已派发或产物已存在。

### A199原当前说明（历史）

2026-09-13。A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。 A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR71新增或修订文字（A82，2026-09-08历史；非当前租约）

当前交付入口：[A82 布庄屋顶R1、审查与依赖](QINGHE_CLOTH_ROOF_STATUS_A82.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A82入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A82当前结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A82入口。文件名与目录约定不代表任务已派发或产物已存在。

### A200原当前说明（历史）

2026-09-13。A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。 A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR72新增或修订文字（A83/A84，2026-09-08历史；非当前租约）

当前交付入口：[回春堂三源比较与当前进度](QINGHE_CLINIC_STATUS_A83.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见当前入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

历史A82结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A84当前进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见当前入口。文件名与目录约定不代表任务已派发或产物已存在。

### A201原当前说明（历史）

2026-09-13。A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR73新增或修订文字（A85/A86，2026-09-08历史；非当前租约）

历史A84进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A86当前进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

### A202原当前说明（历史）

2026-09-13。A202独立整合原PR72自身七文档/一提交；输入main 2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4 / tree 01bfc9cb2c0d15846fb5717ac2357e13c3c305f3。PR102已于2026-09-13T07:43:25Z采用原71，原71于07:45:42Z关闭。保留A83/A84原23行及原72全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原72处置见A202 DELIVERED.json，不预先声称合并。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR74新增或修订文字（A87/A88，2026-09-08历史；非当前租约）

历史A86进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

A88当前进度：A87已制作并限定采用一张回春堂屋顶RGB材质候选：重复横纹对比减弱，原屋面明暗与药盘苔点保持；独立技术及原尺寸视觉审查通过。仅6010个允许像素改变RGB，47750固定像素、全部alpha和84个药盘周边保护背景保持。 精确PNG SHA `074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c`，1924字节；仅作为A17 Town回春堂屋顶后续源输入，不授予三源整组或运行时准入。 原55个绘制操作的几何和顺序、18个瓦纹操作的RGB范围保持；A87在两次原代码回放后使用明确授权的材质RGB裁剪，制作未读取原始PNG或oracleRGBA像素。药盘旁微小固定短亮段仍贴近物件，原尺寸视觉未见干扰性光晕或矩形补丁；默认叠合仅露出窄立面，不能证明入口交互、碰撞或屋顶切换。 下一有限任务是回春堂三源来源与绑定核对包：既有外观、一楼输入，加A87精确屋顶；核对canonical ID、路径、224×240画布、region[8,8,208,224]及单层语义。root先核对新基线和输入，再授予独立outputs-only租约；不重做已采用屋顶，不新增源像素，不从绑定清单推导整包准入。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。 最新限制见当前入口。

### A203原当前说明（历史）

2026-09-13。A203独立整合原PR73自身七文档/一提交；输入main 28fe837c7452a4488865fd61aced22970a6e053f / tree 2fec2298ffce779a36144f0c4b606a66093919eb。PR103已于2026-09-13T08:33:19Z采用原72，原72于08:35:30Z关闭。保留A85/A86原42行及原73全部新增修订文字，main已采用的A83/A84和当前两手册/A165限制不回退。实际本轮采用及原73处置见A203 DELIVERED.json，不预先声称合并。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A203交付说明（历史）

2026-09-13。A203已合并[PR104](https://github.com/ForTe13X/Jianghu/pull/104)（2026-09-13T09:32:43Z），实际main `acfc20322c60c8a0996ebee2fe3b1554e3880225` / tree `2afdad91ff0a94d3a32f55ffb6877e79f48d378c`。完整采用原73七文档回春堂屋顶范围与制作资格历史；main已有A202完整入口及A85/A86原42行及全部新增修订历史文字保留，现行手册未回退。五份manifest共75次成员哈希、53760字节mask及6010/47750分区、feasibility/PREP erratum及原文pins完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74自身七文档/一提交57b8f925c4461064483a590a4182bd2802fafa07保持原base codex/qinghe-clinic-mask-progress-a86/head/Draft作稳定历史比较；其A87/A88精确PNG和技术/视觉及限定源采用历史待独立审查，不因本批mask规划采用或后继包含而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原73于2026-09-13T09:38:20Z关闭，本轮开放24→23；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-72e5e1877d325b59de7c2a9f91fb6d27ad2bc4dc59b6be37daba571f80c354d2

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:148；`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:232。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` 第148行；UTF-8 SHA256 `72e5e1877d325b59de7c2a9f91fb6d27ad2bc4dc59b6be37daba571f80c354d2`。

### fragment-b257f3cae239e1ce72a9c1c31280cbcecf1461ab7379f800556e747c50400ac4

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:1。

````text
# 美术手册历史归档（A205，2026-09-13）

本页不是当前派发或制作租约。原手册 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md`，main `08de977a8e73cd8cc8f1c262a535f7d5b136c074`，完整原blob `3662be20fffba99a5846008779a08d72bc40b922`；以下尾段逐字保留，当前要求见[现行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。

## A204原顶部说明（历史）

2026-09-13。A204独立整合原PR74自身七文档/一提交；输入main acfc20322c60c8a0996ebee2fe3b1554e3880225 / tree 2afdad91ff0a94d3a32f55ffb6877e79f48d378c。PR104已于2026-09-13T09:32:43Z采用原73，原73于09:38:20Z关闭。保留A87/A88原65行及原74全部新增修订文字，main已采用的完整A203入口及当前两手册/A165限制不回退。实际本轮采用及原74处置见A204 DELIVERED.json，不预先声称合并。 A87历史限定采用单张回春堂屋顶源输入，精确PNG1924字节SHA 074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c、RGBA SHA 881d131489c59fb9e2e94248bf578c754bcfb449d755a1a3335fbe19a56c69f7；不扩为三源整组、完整权利、运行时或当前视觉采用。明确授权的RGB材质裁剪在两次原代码回放后使用，55原操作几何/顺序和18项RGB范围保持，6010允许像素RGB改变，47750固定像素/全部alpha/透明RGBA/84药盘周边保护背景保持；未读取原PNG或oracle像素作为制作输入。历史作者1颜色方案、6屋顶+2配套回放、13控制含11拒绝、6次查看；独立27最终控制含25拒绝、实际19屋顶回放包括编码器及反例工具重试；独立5原图+3最终查看及root4查看均是A87旧证据，不是A204新渲染/视觉审查。默认叠合只露窄立面，不证明入口、碰撞、屋顶切换或治疗玩法。A88只同步文档，旧Ready三源核对不续发生产租约；后继75独有绑定工作另审。224×240/region[8,8,208,224]、footprint[432,80,208,224]、南门[528,288,16,16]、单层、床NONE/休息FORBIDDEN/无楼梯无二楼保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR66新增或修订文字（A72，2026-09-07历史；非当前租约）

当前交付入口：[A72 状态、消费者与依赖](QINGHE_ART_DELIVERY_STATUS_A72.md)。A69茶棚三源和A71六地形已源限定采用；A72与下一有限源任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

### A195原当前说明（历史）

2026-09-13。A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。此候选尚待独立精确树复核和实际main交付，不宣称本轮已合并。 两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR67新增或修订文字（A74，2026-09-07历史；非当前租约）

本文件把方向转为制作与验收要求；具体项目的最新完成范围以当前交付入口为准，下方历史样板建议不自动代表当前待办。

当前交付入口：[A74 状态、消费者与依赖](QINGHE_ART_DELIVERY_STATUS_A74.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A74入口。文件名与目录约定不代表任务已派发或产物已存在。

现行A60战斗角色单元为48×48、枢轴为`[24,44]`；实际Town角色使用另一套dense32×48精灵。概念新比例必须按对应消费者原始尺度复核，不能把两种规格直接互换。所有表现继续跟随既有自动战斗报告及播放进度。

### A196原当前说明（历史）

2026-09-13。A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。 A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR68新增或修订文字（A76，2026-09-07历史；非当前租约）

当前交付入口：[A76 状态、来源与依赖](QINGHE_SOURCE_ELIGIBILITY_A76.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。 下一步是单独租约下的两张静态和一张玩家动作图；三图未生成、实际动画未验。当前身份HOLD/MISMATCH与阿禾头像MISSING仍保留；源选择不是整体美术或运行时验收。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A76入口。文件名与目录约定不代表任务已派发或产物已存在。

### A197原当前说明（历史）

2026-09-13。A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。 历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR69新增或修订文字（A78，2026-09-08历史；非当前租约）

2026-09-08。承接 [统一美术方向](FOUR_GAME_ART_SYNTHESIS.md)。目标是**有烟火气的立体像素武侠：空间可信、人物有性格、交手看得清**。

当前交付入口：[A78 候选、审查与依赖](QINGHE_ACTOR_CANDIDATE_STATUS_A78.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 A75的52帧适配与A76限定21原始输入准入已完成；不重复制作这三图。A78已补齐真实原尺寸源动画证据；深背景角色细节仍需真实场景复核。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A78入口。文件名与目录约定不代表任务已派发或产物已存在。

### A198原当前说明（历史）

2026-09-13。A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。 A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR70新增或修订文字（A80，2026-09-08历史；非当前租约）

当前交付入口：[A80 布庄屋顶、审查与依赖](QINGHE_CLOTH_ROOF_STATUS_A80.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。


A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A80入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A80入口。文件名与目录约定不代表任务已派发或产物已存在。

### A199原当前说明（历史）

2026-09-13。A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。 A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR71新增或修订文字（A82，2026-09-08历史；非当前租约）

当前交付入口：[A82 布庄屋顶R1、审查与依赖](QINGHE_CLOTH_ROOF_STATUS_A82.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A82入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A82当前结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见A82入口。文件名与目录约定不代表任务已派发或产物已存在。

### A200原当前说明（历史）

2026-09-13。A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。 A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR72新增或修订文字（A83/A84，2026-09-08历史；非当前租约）

当前交付入口：[回春堂三源比较与当前进度](QINGHE_CLINIC_STATUS_A83.md)。A69茶棚三源、A71六地形、A72八生活图标和A73六态HUD已源限定采用；对照证据与下一有限任务以当前入口为准。完整50PNG/57bindings的源、权利与目录仍未闭合。下方样板顺序是视觉制作建议，不能重开已完成步骤，也不替代 EXEC_PLAN 的当前任务派发。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见当前入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

历史A82结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A84当前进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 茶棚材质对照仍待独立交付；明确消费者和选择规则沿用A70矩阵，最新证据与审查状态见当前入口。文件名与目录约定不代表任务已派发或产物已存在。

### A201原当前说明（历史）

2026-09-13。A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR73新增或修订文字（A85/A86，2026-09-08历史；非当前租约）

历史A84进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A86当前进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

### A202原当前说明（历史）

2026-09-13。A202独立整合原PR72自身七文档/一提交；输入main 2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4 / tree 01bfc9cb2c0d15846fb5717ac2357e13c3c305f3。PR102已于2026-09-13T07:43:25Z采用原71，原71于07:45:42Z关闭。保留A83/A84原23行及原72全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原72处置见A202 DELIVERED.json，不预先声称合并。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR74新增或修订文字（A87/A88，2026-09-08历史；非当前租约）

历史A86进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

A88当前进度：A87已制作并限定采用一张回春堂屋顶RGB材质候选：重复横纹对比减弱，原屋面明暗与药盘苔点保持；独立技术及原尺寸视觉审查通过。仅6010个允许像素改变RGB，47750固定像素、全部alpha和84个药盘周边保护背景保持。 精确PNG SHA `074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c`，1924字节；仅作为A17 Town回春堂屋顶后续源输入，不授予三源整组或运行时准入。 原55个绘制操作的几何和顺序、18个瓦纹操作的RGB范围保持；A87在两次原代码回放后使用明确授权的材质RGB裁剪，制作未读取原始PNG或oracleRGBA像素。药盘旁微小固定短亮段仍贴近物件，原尺寸视觉未见干扰性光晕或矩形补丁；默认叠合仅露出窄立面，不能证明入口交互、碰撞或屋顶切换。 下一有限任务是回春堂三源来源与绑定核对包：既有外观、一楼输入，加A87精确屋顶；核对canonical ID、路径、224×240画布、region[8,8,208,224]及单层语义。root先核对新基线和输入，再授予独立outputs-only租约；不重做已采用屋顶，不新增源像素，不从绑定清单推导整包准入。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。 最新限制见当前入口。

### A203原当前说明（历史）

2026-09-13。A203独立整合原PR73自身七文档/一提交；输入main 28fe837c7452a4488865fd61aced22970a6e053f / tree 2fec2298ffce779a36144f0c4b606a66093919eb。PR103已于2026-09-13T08:33:19Z采用原72，原72于08:35:30Z关闭。保留A85/A86原42行及原73全部新增修订文字，main已采用的A83/A84和当前两手册/A165限制不回退。实际本轮采用及原73处置见A203 DELIVERED.json，不预先声称合并。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。


### PR87 A204交付说明（历史）

2026-09-13。A204已合并[PR105](https://github.com/ForTe13X/Jianghu/pull/105)（2026-09-13T10:27:52Z），实际main `08de977a8e73cd8cc8f1c262a535f7d5b136c074` / tree `6d9f8b673535f72009a3786986c38a2f8e7145e6`。完整采用原74七文档A87/A88回春堂屋顶限定源采用历史；main已有A203完整入口、原65行及全部新增修订文字保留，现行手册未回退。六份manifest共394次成员哈希及精确1924字节PNG一致，docs三门与独立REFUTE通过；无新制作/视觉改判/运行时或Human结果。 原74完整变化实际采用后才关闭；原75继续保留head20a01f091e7ce09b41bf5b2b408df1b357bc62b6、base codex/qinghe-clinic-source-progress-a88与Draft，独有A90三源来源/声明式绑定及两手册历史精简另审，本批未采用后继独有工作。A87历史限定采用单张回春堂屋顶源输入，精确PNG1924字节SHA 074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c、RGBA SHA 881d131489c59fb9e2e94248bf578c754bcfb449d755a1a3335fbe19a56c69f7；不扩为三源整组、完整权利、运行时或当前视觉采用。明确授权的RGB材质裁剪在两次原代码回放后使用，55原操作几何/顺序和18项RGB范围保持，6010允许像素RGB改变，47750固定像素/全部alpha/透明RGBA/84药盘周边保护背景保持；未读取原PNG或oracle像素作为制作输入。历史作者1颜色方案、6屋顶+2配套回放、13控制含11拒绝、6次查看；独立27最终控制含25拒绝、实际19屋顶回放包括编码器及反例工具重试；独立5原图+3最终查看及root4查看均是A87旧证据，不是A204新渲染/视觉审查。默认叠合只露窄立面，不证明入口、碰撞、屋顶切换或治疗玩法。A88只同步文档，旧Ready三源核对不续发生产租约；后继75独有绑定工作另审。224×240/region[8,8,208,224]、footprint[432,80,208,224]、南门[528,288,16,16]、单层、床NONE/休息FORBIDDEN/无楼梯无二楼保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74于2026-09-13T10:30:05Z关闭，本轮开放23→22；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### 分支既有附加历史（原文）

### PR87 A203交付说明（历史）

2026-09-13。A203已合并[PR104](https://github.com/ForTe13X/Jianghu/pull/104)（2026-09-13T09:32:43Z），实际main `acfc20322c60c8a0996ebee2fe3b1554e3880225` / tree `2afdad91ff0a94d3a32f55ffb6877e79f48d378c`。完整采用原73七文档回春堂屋顶范围与制作资格历史；main已有A202完整入口及A85/A86原42行及全部新增修订历史文字保留，现行手册未回退。五份manifest共75次成员哈希、53760字节mask及6010/47750分区、feasibility/PREP erratum及原文pins完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74自身七文档/一提交57b8f925c4461064483a590a4182bd2802fafa07保持原base codex/qinghe-clinic-mask-progress-a86/head/Draft作稳定历史比较；其A87/A88精确PNG和技术/视觉及限定源采用历史待独立审查，不因本批mask规划采用或后继包含而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原73于2026-09-13T09:38:20Z关闭，本轮开放24→23；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-79e803793218bb059346167ff828c8a3ebe95df0190827ddf02dad7e30576628

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:220。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第11行；UTF-8 SHA256 `79e803793218bb059346167ff828c8a3ebe95df0190827ddf02dad7e30576628`。

### fragment-7639e24610520e7a980bd714827ff13075f152683c0fdbde48dbe95babbff4c5

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:220。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS.md` 第220行；UTF-8 SHA256 `7639e24610520e7a980bd714827ff13075f152683c0fdbde48dbe95babbff4c5`。

### fragment-3f3c39923c657125e5538dae0da28461131685764f9b611924f7e6ebd17f91c8

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:222。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第13行；UTF-8 SHA256 `3f3c39923c657125e5538dae0da28461131685764f9b611924f7e6ebd17f91c8`。

### fragment-66ac71cf76f3afa653c3965af46252f32d7cc66fad8ea6217b7f50c658d1c98b

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:230。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第21行；UTF-8 SHA256 `66ac71cf76f3afa653c3965af46252f32d7cc66fad8ea6217b7f50c658d1c98b`。

### fragment-51a7934aff4f7dd48b1eeb5fd095263e452a812f04af30cde8d9ae91205d3b8a

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:232。

````text
下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A74 入口。

### A196原当前说明（历史）

2026-09-13。A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。 A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR68新增或修订文字（A76，2026-09-07历史；非当前租约）

当前进度、消费者与交付依赖见 [来源准入与美术进度 A76](QINGHE_SOURCE_ELIGIBILITY_A76.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。 下一步是单独租约下的两张静态和一张玩家动作图；三图未生成、实际动画未验。当前身份HOLD/MISMATCH与阿禾头像MISSING仍保留；源选择不是整体美术或运行时验收。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A76 入口。

### A197原当前说明（历史）

2026-09-13。A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。 历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR69新增或修订文字（A78，2026-09-08历史；非当前租约）

2026-09-08。依据用户给出的四个 Steam 页面与清河项目现有资产约束整理。定位：**有烟火气的立体像素武侠，人物有性格，交手清楚利落。** 本文是美术执行指导；方向图与运行时资产分别验收。

当前进度、消费者与交付依赖见 [人物候选与美术进度 A78](QINGHE_ACTOR_CANDIDATE_STATUS_A78.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 A75的52帧适配与A76限定21原始输入准入已完成；不重复制作这三图。A78已补齐真实原尺寸源动画证据；深背景角色细节仍需真实场景复核。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A78 入口。

### A198原当前说明（历史）

2026-09-13。A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。 A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR70新增或修订文字（A80，2026-09-08历史；非当前租约）

当前进度、消费者与交付依赖见 [布庄屋顶与美术进度 A80](QINGHE_CLOTH_ROOF_STATUS_A80.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。


A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A80入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

### A199原当前说明（历史）

2026-09-13。A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。 A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR71新增或修订文字（A82，2026-09-08历史；非当前租约）

当前进度、消费者与交付依赖见 [布庄屋顶R1与美术进度 A82](QINGHE_CLOTH_ROOF_STATUS_A82.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A82入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A82当前结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A82 入口。

### A200原当前说明（历史）

2026-09-13。A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。 A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR72新增或修订文字（A83/A84，2026-09-08历史；非当前租约）

当前进度、消费者与交付依赖见 [回春堂三源比较与当前进度](QINGHE_CLINIC_STATUS_A83.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见当前入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

历史A82结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A84当前进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在当前入口。

### A201原当前说明（历史）

2026-09-13。A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR73新增或修订文字（A85/A86，2026-09-08历史；非当前租约）

历史A84进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A86当前进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

### A202原当前说明（历史）

2026-09-13。A202独立整合原PR72自身七文档/一提交；输入main 2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4 / tree 01bfc9cb2c0d15846fb5717ac2357e13c3c305f3。PR102已于2026-09-13T07:43:25Z采用原71，原71于07:45:42Z关闭。保留A83/A84原23行及原72全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原72处置见A202 DELIVERED.json，不预先声称合并。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR74新增或修订文字（A87/A88，2026-09-08历史；非当前租约）

历史A86进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

A88当前进度：A87已制作并限定采用一张回春堂屋顶RGB材质候选：重复横纹对比减弱，原屋面明暗与药盘苔点保持；独立技术及原尺寸视觉审查通过。仅6010个允许像素改变RGB，47750固定像素、全部alpha和84个药盘周边保护背景保持。 精确PNG SHA `074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c`，1924字节；仅作为A17 Town回春堂屋顶后续源输入，不授予三源整组或运行时准入。 原55个绘制操作的几何和顺序、18个瓦纹操作的RGB范围保持；A87在两次原代码回放后使用明确授权的材质RGB裁剪，制作未读取原始PNG或oracleRGBA像素。药盘旁微小固定短亮段仍贴近物件，原尺寸视觉未见干扰性光晕或矩形补丁；默认叠合仅露出窄立面，不能证明入口交互、碰撞或屋顶切换。 下一有限任务是回春堂三源来源与绑定核对包：既有外观、一楼输入，加A87精确屋顶；核对canonical ID、路径、224×240画布、region[8,8,208,224]及单层语义。root先核对新基线和输入，再授予独立outputs-only租约；不重做已采用屋顶，不新增源像素，不从绑定清单推导整包准入。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。 最新限制见当前入口。

### A203原当前说明（历史）

2026-09-13。A203独立整合原PR73自身七文档/一提交；输入main 28fe837c7452a4488865fd61aced22970a6e053f / tree 2fec2298ffce779a36144f0c4b606a66093919eb。PR103已于2026-09-13T08:33:19Z采用原72，原72于08:35:30Z关闭。保留A85/A86原42行及原73全部新增修订文字，main已采用的A83/A84和当前两手册/A165限制不回退。实际本轮采用及原73处置见A203 DELIVERED.json，不预先声称合并。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### PR87 A203交付说明（历史）

2026-09-13。A203已合并[PR104](https://github.com/ForTe13X/Jianghu/pull/104)（2026-09-13T09:32:43Z），实际main `acfc20322c60c8a0996ebee2fe3b1554e3880225` / tree `2afdad91ff0a94d3a32f55ffb6877e79f48d378c`。完整采用原73七文档回春堂屋顶范围与制作资格历史；main已有A202完整入口及A85/A86原42行及全部新增修订历史文字保留，现行手册未回退。五份manifest共75次成员哈希、53760字节mask及6010/47750分区、feasibility/PREP erratum及原文pins完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74自身七文档/一提交57b8f925c4461064483a590a4182bd2802fafa07保持原base codex/qinghe-clinic-mask-progress-a86/head/Draft作稳定历史比较；其A87/A88精确PNG和技术/视觉及限定源采用历史待独立审查，不因本批mask规划采用或后继包含而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原73于2026-09-13T09:38:20Z关闭，本轮开放24→23；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-f1b5a57c4546a1c645e0aa25e5b8e8ba8e9b394dd344c4bbda335b3c30ee489f

来源：`20dd1947506833844de93ca08d8cd3d5b8057640` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:1。

````text
# 美术手册历史归档（A205，2026-09-13）

本页不是当前派发或制作租约。原手册 `docs/design/FOUR_GAME_ART_SYNTHESIS.md`，main `08de977a8e73cd8cc8f1c262a535f7d5b136c074`，完整原blob `d040ac796a1ea8225fff87299b0856c1d61aad7a`；以下尾段逐字保留，当前要求见[现行手册](FOUR_GAME_ART_SYNTHESIS.md)。

## A204原顶部说明（历史）

2026-09-13。A204独立整合原PR74自身七文档/一提交；输入main acfc20322c60c8a0996ebee2fe3b1554e3880225 / tree 2afdad91ff0a94d3a32f55ffb6877e79f48d378c。PR104已于2026-09-13T09:32:43Z采用原73，原73于09:38:20Z关闭。保留A87/A88原65行及原74全部新增修订文字，main已采用的完整A203入口及当前两手册/A165限制不回退。实际本轮采用及原74处置见A204 DELIVERED.json，不预先声称合并。 A87历史限定采用单张回春堂屋顶源输入，精确PNG1924字节SHA 074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c、RGBA SHA 881d131489c59fb9e2e94248bf578c754bcfb449d755a1a3335fbe19a56c69f7；不扩为三源整组、完整权利、运行时或当前视觉采用。明确授权的RGB材质裁剪在两次原代码回放后使用，55原操作几何/顺序和18项RGB范围保持，6010允许像素RGB改变，47750固定像素/全部alpha/透明RGBA/84药盘周边保护背景保持；未读取原PNG或oracle像素作为制作输入。历史作者1颜色方案、6屋顶+2配套回放、13控制含11拒绝、6次查看；独立27最终控制含25拒绝、实际19屋顶回放包括编码器及反例工具重试；独立5原图+3最终查看及root4查看均是A87旧证据，不是A204新渲染/视觉审查。默认叠合只露窄立面，不证明入口、碰撞、屋顶切换或治疗玩法。A88只同步文档，旧Ready三源核对不续发生产租约；后继75独有绑定工作另审。224×240/region[8,8,208,224]、footprint[432,80,208,224]、南门[528,288,16,16]、单层、床NONE/休息FORBIDDEN/无楼梯无二楼保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR66新增或修订文字（A72，2026-09-07历史；非当前租约）

当前进度、消费者与交付依赖见 [美术交付入口 A72](QINGHE_ART_DELIVERY_STATUS_A72.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源与A71六地形已源限定采用；A72及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A72 入口。

### A195原当前说明（历史）

2026-09-13。A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。此候选尚待独立精确树复核和实际main交付，不宣称本轮已合并。 两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR67新增或修订文字（A74，2026-09-07历史；非当前租约）

当前进度、消费者与交付依赖见 [美术交付入口 A74](QINGHE_ART_DELIVERY_STATUS_A74.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A74 入口。

### A196原当前说明（历史）

2026-09-13。A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。 A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR68新增或修订文字（A76，2026-09-07历史；非当前租约）

当前进度、消费者与交付依赖见 [来源准入与美术进度 A76](QINGHE_SOURCE_ELIGIBILITY_A76.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。 下一步是单独租约下的两张静态和一张玩家动作图；三图未生成、实际动画未验。当前身份HOLD/MISMATCH与阿禾头像MISSING仍保留；源选择不是整体美术或运行时验收。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A76 入口。

### A197原当前说明（历史）

2026-09-13。A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。 历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR69新增或修订文字（A78，2026-09-08历史；非当前租约）

2026-09-08。依据用户给出的四个 Steam 页面与清河项目现有资产约束整理。定位：**有烟火气的立体像素武侠，人物有性格，交手清楚利落。** 本文是美术执行指导；方向图与运行时资产分别验收。

当前进度、消费者与交付依赖见 [人物候选与美术进度 A78](QINGHE_ACTOR_CANDIDATE_STATUS_A78.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 A75的52帧适配与A76限定21原始输入准入已完成；不重复制作这三图。A78已补齐真实原尺寸源动画证据；深背景角色细节仍需真实场景复核。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A78 入口。

### A198原当前说明（历史）

2026-09-13。A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。 A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR70新增或修订文字（A80，2026-09-08历史；非当前租约）

当前进度、消费者与交付依赖见 [布庄屋顶与美术进度 A80](QINGHE_CLOTH_ROOF_STATUS_A80.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。


A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A80入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

### A199原当前说明（历史）

2026-09-13。A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。 A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR71新增或修订文字（A82，2026-09-08历史；非当前租约）

当前进度、消费者与交付依赖见 [布庄屋顶R1与美术进度 A82](QINGHE_CLOTH_ROOF_STATUS_A82.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见A82入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

A82当前结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在 A82 入口。

### A200原当前说明（历史）

2026-09-13。A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。 A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR72新增或修订文字（A83/A84，2026-09-08历史；非当前租约）

当前进度、消费者与交付依赖见 [回春堂三源比较与当前进度](QINGHE_CLINIC_STATUS_A83.md)；制作与检查项见 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。本文保留设计推导，实际排期以 EXEC_PLAN 顶部胶囊为准。A69茶棚三源、A71六地形、A72八生活图标与A73六态HUD已源限定采用；身份对照及后续状态见当前入口。Town运行时准入与整体美术验收仍未完成。

历史A79–A80：A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 当前具体任务与源采用范围见当前入口；木地板无需强制匹配茶棚混合石/木地面，左上光向是当前参照下的设计取舍。保留屋顶蓝灰材质及原结构，实际原尺寸接缝和大面层次分别检查。

历史A82结果：A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。 下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。

A84当前进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

下面是设计依赖，包含历史已做和仍待验证的工作，不是新的任务队列。战斗 HUD 原型与 Town 完整源包属于不同消费者，当前状态与先后关系统一记录在当前入口。

### A201原当前说明（历史）

2026-09-13。A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。 A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR73新增或修订文字（A85/A86，2026-09-08历史；非当前租约）

历史A84进度：A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。 下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。 最新证据与限制见当前入口。

A86当前进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

### A202原当前说明（历史）

2026-09-13。A202独立整合原PR72自身七文档/一提交；输入main 2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4 / tree 01bfc9cb2c0d15846fb5717ac2357e13c3c305f3。PR102已于2026-09-13T07:43:25Z采用原71，原71于07:45:42Z关闭。保留A83/A84原23行及原72全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原72处置见A202 DELIVERED.json，不预先声称合并。 A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

## 原PR74新增或修订文字（A87/A88，2026-09-08历史；非当前租约）

历史A86进度：A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。 直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。 最新限制见当前入口。

A88当前进度：A87已制作并限定采用一张回春堂屋顶RGB材质候选：重复横纹对比减弱，原屋面明暗与药盘苔点保持；独立技术及原尺寸视觉审查通过。仅6010个允许像素改变RGB，47750固定像素、全部alpha和84个药盘周边保护背景保持。 精确PNG SHA `074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c`，1924字节；仅作为A17 Town回春堂屋顶后续源输入，不授予三源整组或运行时准入。 原55个绘制操作的几何和顺序、18个瓦纹操作的RGB范围保持；A87在两次原代码回放后使用明确授权的材质RGB裁剪，制作未读取原始PNG或oracleRGBA像素。药盘旁微小固定短亮段仍贴近物件，原尺寸视觉未见干扰性光晕或矩形补丁；默认叠合仅露出窄立面，不能证明入口交互、碰撞或屋顶切换。 下一有限任务是回春堂三源来源与绑定核对包：既有外观、一楼输入，加A87精确屋顶；核对canonical ID、路径、224×240画布、region[8,8,208,224]及单层语义。root先核对新基线和输入，再授予独立outputs-only租约；不重做已采用屋顶，不新增源像素，不从绑定清单推导整包准入。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。 最新限制见当前入口。

### A203原当前说明（历史）

2026-09-13。A203独立整合原PR73自身七文档/一提交；输入main 28fe837c7452a4488865fd61aced22970a6e053f / tree 2fec2298ffce779a36144f0c4b606a66093919eb。PR103已于2026-09-13T08:33:19Z采用原72，原72于08:35:30Z关闭。保留A85/A86原42行及原73全部新增修订文字，main已采用的A83/A84和当前两手册/A165限制不回退。实际本轮采用及原73处置见A203 DELIVERED.json，不预先声称合并。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。


### PR87 A204交付说明（历史）

2026-09-13。A204已合并[PR105](https://github.com/ForTe13X/Jianghu/pull/105)（2026-09-13T10:27:52Z），实际main `08de977a8e73cd8cc8f1c262a535f7d5b136c074` / tree `6d9f8b673535f72009a3786986c38a2f8e7145e6`。完整采用原74七文档A87/A88回春堂屋顶限定源采用历史；main已有A203完整入口、原65行及全部新增修订文字保留，现行手册未回退。六份manifest共394次成员哈希及精确1924字节PNG一致，docs三门与独立REFUTE通过；无新制作/视觉改判/运行时或Human结果。 原74完整变化实际采用后才关闭；原75继续保留head20a01f091e7ce09b41bf5b2b408df1b357bc62b6、base codex/qinghe-clinic-source-progress-a88与Draft，独有A90三源来源/声明式绑定及两手册历史精简另审，本批未采用后继独有工作。A87历史限定采用单张回春堂屋顶源输入，精确PNG1924字节SHA 074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c、RGBA SHA 881d131489c59fb9e2e94248bf578c754bcfb449d755a1a3335fbe19a56c69f7；不扩为三源整组、完整权利、运行时或当前视觉采用。明确授权的RGB材质裁剪在两次原代码回放后使用，55原操作几何/顺序和18项RGB范围保持，6010允许像素RGB改变，47750固定像素/全部alpha/透明RGBA/84药盘周边保护背景保持；未读取原PNG或oracle像素作为制作输入。历史作者1颜色方案、6屋顶+2配套回放、13控制含11拒绝、6次查看；独立27最终控制含25拒绝、实际19屋顶回放包括编码器及反例工具重试；独立5原图+3最终查看及root4查看均是A87旧证据，不是A204新渲染/视觉审查。默认叠合只露窄立面，不证明入口、碰撞、屋顶切换或治疗玩法。A88只同步文档，旧Ready三源核对不续发生产租约；后继75独有绑定工作另审。224×240/region[8,8,208,224]、footprint[432,80,208,224]、南门[528,288,16,16]、单层、床NONE/休息FORBIDDEN/无楼梯无二楼保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74于2026-09-13T10:30:05Z关闭，本轮开放23→22；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。

### 分支既有附加历史（原文）

### PR87 A203交付说明（历史）

2026-09-13。A203已合并[PR104](https://github.com/ForTe13X/Jianghu/pull/104)（2026-09-13T09:32:43Z），实际main `acfc20322c60c8a0996ebee2fe3b1554e3880225` / tree `2afdad91ff0a94d3a32f55ffb6877e79f48d378c`。完整采用原73七文档回春堂屋顶范围与制作资格历史；main已有A202完整入口及A85/A86原42行及全部新增修订历史文字保留，现行手册未回退。五份manifest共75次成员哈希、53760字节mask及6010/47750分区、feasibility/PREP erratum及原文pins完整性一致，docs三门与独立REFUTE通过；无新制作/视觉改判/原生/Human结果。 A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原74自身七文档/一提交57b8f925c4461064483a590a4182bd2802fafa07保持原base codex/qinghe-clinic-mask-progress-a86/head/Draft作稳定历史比较；其A87/A88精确PNG和技术/视觉及限定源采用历史待独立审查，不因本批mask规划采用或后继包含而关闭。所有原分支、唯一提交、WIP保留。零托管checks不称CI PASS，保护403为UNAVAILABLE。 原73于2026-09-13T09:38:20Z关闭，本轮开放24→23；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-b308c261da446c2da26f4d8e92e25846977cdd4aecaf5aca07696762528fbe36

来源：`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/BACKLOG.md` removed:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/EXEC_PLAN.md` removed:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A205 — 回春堂来源映射历史与手册归档实际交付（2026-09-13）
````

### fragment-4cdbfbadcecffa9cce6042b22da14265019f24d77c34d58e706b09f2ed52057e

来源：`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/BACKLOG.md` added:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/EXEC_PLAN.md` added:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A206 — 四海比较与楼梯勘误历史入口实际交付（2026-09-13）

A206已合并[PR107](https://github.com/ForTe13X/Jianghu/pull/107)（2026-09-13T12:23:39Z），实际main `08f4a6542123f3925d1b2995bf6539a8f9ec4897` / tree `661d8df33eaa127f00b9136ddd30c432d6d9ea80`。完整采用原76五文档A91/A92四海比较及楼梯单字段勘误历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与全部原76新增/删除文字可恢复。六份manifest共74次成员哈希及来源pins一致，docs三门与独立REFUTE通过；无新PNG/源采用/视觉/运行时或Human结果。 原76完整变化实际采用后才关闭；原77保留headb0dc6c314892fd7da357cd75ae7bf4916d7d3742、base codex/qinghe-sihai-progress-a92及Draft，其自身五文档/一提交A93数值mask、保护像素及ridge资格另审。A91仅采用四海四源比较结论：外观/一楼/二楼KEEP表示保留A46原始输入，屋顶REVISE表示密集瓦纹与中央屋脊高对比需另行规划，不是新PNG、源采用或整组准入。单字段勘误/components/2/stairs_bed纠正upward-widening为屏幕上窄下宽，原封存错误和独立勘误并列保留；STAIRS_UP/几何未改，真实UP/DOWN及north入口辨识仍未证明。技术57项准备核对、1正例/24负例拒绝、作者原10+勘误2次查看、独立视觉11次（勘误0新查看）、root7次均为A91历史；本轮不重跑原图、renderer、碰撞或游戏。四源256×256/region[8,8,240,240]、两层、north入口、上下楼梯/床区保持；仅二楼既有上左床[28,39,32,32]休息区，不由其他床样绘图授予休息。一楼无bed/rest。当前没有借本批授予的屋顶mask/RGB配方，不能套用回春堂范围；后继77独有范围规划另审，旧Ready不续制作租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原76于2026-09-13T12:25:45Z关闭，本轮开放21→20；原分支和唯一提交保留。


## 历史执行 A205 — 回春堂来源映射历史与手册归档实际交付（2026-09-13）
````

### fragment-f1e81b4e95392bf2756baefa94b39b7d953e7c9565a5802afd9a50aa04a26a27

来源：`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第244行；UTF-8 SHA256 `f1e81b4e95392bf2756baefa94b39b7d953e7c9565a5802afd9a50aa04a26a27`。

### fragment-ff7a257d91b2c46df65e17d762c9b7065971bd403c390dab9203816cc6a4f4a6

来源：`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:121。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第121行；UTF-8 SHA256 `ff7a257d91b2c46df65e17d762c9b7065971bd403c390dab9203816cc6a4f4a6`。

### fragment-7c59b30914d9ed7b6bcb6beb77514dcbe8c09f96851fe6d463f9f4c8746ff65b

来源：`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:141；`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:149。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第233行；UTF-8 SHA256 `7c59b30914d9ed7b6bcb6beb77514dcbe8c09f96851fe6d463f9f4c8746ff65b`。

### fragment-36899977e11c7d9c13fdac80f76a7db60d210337ba70e463ebe5d7031024e643

来源：`5d250669a382aeccad27875bec41db0bfaa68cb4` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:117。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第117行；UTF-8 SHA256 `36899977e11c7d9c13fdac80f76a7db60d210337ba70e463ebe5d7031024e643`。

### fragment-aa1e893830372035148e8134d84b32edbf56271064c22d50000b709851e70ccc

来源：`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/BACKLOG.md` removed:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/EXEC_PLAN.md` removed:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A206 — 四海比较与楼梯勘误历史入口实际交付（2026-09-13）
````

### fragment-727572a64cce94d48b5e237c3a57d470f5f91df01dabde4b72afc7b9428e7923

来源：`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/BACKLOG.md` added:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/EXEC_PLAN.md` added:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A207 — 四海坡面数值范围与裁剪边界历史入口实际交付（2026-09-13）

A207已合并[PR108](https://github.com/ForTe13X/Jianghu/pull/108)（2026-09-13T13:15:29Z），实际main `d1df26791bed656d32652ec630ba5f4bc4bf480a` / tree `060c6f96a0cc330e8a72bfe9ababbe066c9ca290`。完整采用原77五文档A93/A94四海坡面数值范围与裁剪边界历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原77全部新增/删除文字可恢复。四份manifest共120次成员哈希、23来源pins和8历史Git pins一致，独立JSON数值核验与docs三门/REFUTE通过；无新PNG/源采用/视觉/运行时或Human结果。 原77完整变化实际采用后才关闭；原78保留head7e6ab60cbf903cd2901f9cbc6277eabf4bfbcc62、base codex/qinghe-sihai-mask-progress-a94及Draft，其自身五文档/一提交A95/A96限定屋顶源历史另审。A93仅历史限定采用保守坡面RGB数值范围：6469允许像素、1840段、59067固定像素；1108原操作中967候选仅坡面瓦纹横线/竖缝/高光，大块填色及全部中央屋脊/端帽固定。92候选操作涉及386最终可见保护背景像素，必须按精确范围裁剪RGB，不可全局替换共享调色板；保持全部alpha、透明RGBA、范围外RGBA及几何/绘制顺序。规范runs SHA586b1ab0988b922d940ce1976b2549ad64823bffaa7f53fd188c5e3bd09bffee不是PNG哈希；MASK.json89974字节SHAb85625c176ad557604aaebe28dbd19e48c1d996a4f41490787533564fd3a6aad。PREP100与最终386均为最终可见像素但候选/保护集合不同：排除74填色后剩26，再加完整屋脊/屋檐保护360；不能解释成绘制面积与可见面积混算。灯笼/苔点完整包围区背景、门棚、廊檐、谷缝、屋檐、中央脊端帽保持，中央屋脊对比仍REVISE；坡面范围PASS不证明画面改善。历史作者2正例/35拒绝、独立2正例/25拒绝、23来源文件/8权威blob及原RGBA回放一致不是本轮新重放或游戏测试。四源256×256/region[8,8,240,240]、两层/north入口/楼梯床区不变，A91屏幕上窄下宽勘误与STAIRS_UP保持，真实入口/方向/碰撞未证明；仅既有二楼上左床休息区，一楼无bed/rest。A94仅文档同步，不授予新PNG、RGB配方、源采用或制作租约；后继78独有源采用历史另审。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原77于2026-09-13T13:17:43Z关闭，本轮开放20→19；原分支和唯一提交保留。


## 历史执行 A206 — 四海比较与楼梯勘误历史入口实际交付（2026-09-13）
````

### fragment-dae9931043a0a28a78886be8ba1ec7060b95007c3104a0d6f54bb7c67670171d

来源：`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第251行；UTF-8 SHA256 `dae9931043a0a28a78886be8ba1ec7060b95007c3104a0d6f54bb7c67670171d`。

### fragment-9afc3650a13a3825b87f41f49222f96da2741735b7ad2d357367ebd346d5f53e

来源：`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:132。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第132行；UTF-8 SHA256 `9afc3650a13a3825b87f41f49222f96da2741735b7ad2d357367ebd346d5f53e`。

### fragment-e02222782b9448643b7c72125ad2cad770597ccc6418f1dc1fac5c5062eede2f

来源：`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:157；`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:173。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第240行；UTF-8 SHA256 `e02222782b9448643b7c72125ad2cad770597ccc6418f1dc1fac5c5062eede2f`。

### fragment-68db0a2601e294b6202b6fc9a0bb5264597b7988f98653c82313f84ec7c49a5c

来源：`85ccc13a9a0701cace31a73bea3cc1b694ad71cf` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:140。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第140行；UTF-8 SHA256 `68db0a2601e294b6202b6fc9a0bb5264597b7988f98653c82313f84ec7c49a5c`。

### fragment-ddd1520c6b6a68fa36ec2a565e3605d9061fad79c6818bc0c407c5160da1b369

来源：`13b9928ad4b035404444813af3c09a8329c11e26` `docs/BACKLOG.md` removed:3；`13b9928ad4b035404444813af3c09a8329c11e26` `docs/EXEC_PLAN.md` removed:3；`13b9928ad4b035404444813af3c09a8329c11e26` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A207 — 四海坡面数值范围与裁剪边界历史入口实际交付（2026-09-13）
````

### fragment-ce649bb5fe879c62fd42567fa8ff2ad04a0573e2641e7901e6ff1f64104d1b5d

来源：`13b9928ad4b035404444813af3c09a8329c11e26` `docs/BACKLOG.md` added:3；`13b9928ad4b035404444813af3c09a8329c11e26` `docs/EXEC_PLAN.md` added:3；`13b9928ad4b035404444813af3c09a8329c11e26` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A208 — 四海单屋顶限定源采用历史入口实际交付（2026-09-13）

A208已合并[PR109](https://github.com/ForTe13X/Jianghu/pull/109)（2026-09-13T14:08:20Z），实际main `27e224778b521cdfab1e5deafb7ed4c9e9eed8e8` / tree `29d8a845ecbe061932316eb1205011698943d201`。完整采用原78五文档A95/A96四海单屋顶限定源历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原78全部新增/删除文字可恢复。四份manifest共68次成员哈希、24输入来源pins和8历史Git pins一致，独立PNG/RGBA只读核验与docs三门/REFUTE通过；无新PNG、当前视觉/源资格升级、运行时或Human结果。 原78完整变化实际采用后才关闭；原79保留head9f487cc056eed2f4a91e3d082788328ef0622d3d、base codex/qinghe-sihai-source-progress-a96及Draft，其自身五文档/一提交A97/A98四源声明式映射历史另审。A95历史仅限定采用一张四海坡面屋顶源：256×256 RGBA、2981字节PNG SHA7dd50ccc4984997ad7d978f69271a889940511cb946496557516800c518e1259、RGBA SHA6dc8549d7739c912c7231adf3f1a782767c14de8c4770e955509eafd97074e51。另有3099字节默认合成PNG仅工程证据，不能把历史两PNG说成两张获采用源；旧A46屋顶保持不可改写。冻结单配方原代码整数矩形重放，1108操作几何/顺序不变，967局部RGB覆盖改变6469像素，59067范围外RGBA、全部alpha/透明RGBA和386保护背景像素保持。RGB逐通道(2*base+mark+1)//3与明确mask裁剪只属历史租约，禁止全局共享palette替换；生产输入来自原重放，不从原PNG/oracle像素填充，PNG仅事后核验。历史作者3次查看与独立技术1正例/20拒绝、独立视觉5次、root3次查看分别保留；视觉结论只限坡面瓦纹对比改善，非A208新渲染/审图或当前成品验收。全部中央屋脊/端帽固定且对比问题仍未解决，坡面安静后屋脊相对更显眼；north入口和楼梯辨识、碰撞和实机功能未重测。A96仅同步文档，旧Ready四源映射不续发制作租约，后继79自身映射历史另审。四源256×256/region[8,8,240,240]、两层及既有north入口/楼梯/床区保持，A91屏幕上窄下宽勘误与STAIRS_UP不变；仅二楼既有床区休息，一楼无bed/rest。没有整组源采用、运行时安装或Human通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原78于2026-09-13T14:10:29Z关闭，本轮开放19→18；原分支和唯一提交保留。


## 历史执行 A207 — 四海坡面数值范围与裁剪边界历史入口实际交付（2026-09-13）
````

### fragment-b59f50c29f23d29263a131422084e3bc6aeabc7992b57b5b825c58728ab9a680

来源：`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第258行；UTF-8 SHA256 `b59f50c29f23d29263a131422084e3bc6aeabc7992b57b5b825c58728ab9a680`。

### fragment-778d0beb63bed5c4359df41e19357e814e9ac32729e5cf702ac5b12705829ac6

来源：`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:141。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第141行；UTF-8 SHA256 `778d0beb63bed5c4359df41e19357e814e9ac32729e5cf702ac5b12705829ac6`。

### fragment-4ebaad1e6f902e5d97ea8004fd86798e6336c9ce88fcd076c4660ff889aaede9

来源：`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:173；`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:199。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第247行；UTF-8 SHA256 `4ebaad1e6f902e5d97ea8004fd86798e6336c9ce88fcd076c4660ff889aaede9`。

### fragment-b5eab3000730ae0b8ea89560cca22285239337860accac26becf96f7536db24c

来源：`13b9928ad4b035404444813af3c09a8329c11e26` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:157。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第157行；UTF-8 SHA256 `b5eab3000730ae0b8ea89560cca22285239337860accac26becf96f7536db24c`。

### fragment-05b0f3c4c222e73737d35daaf3f9f63ab2d4e49bba1a9d8772ea3a17040b7206

来源：`45a8f562918463584565814c047684f8d360fbf8` `docs/BACKLOG.md` removed:3；`45a8f562918463584565814c047684f8d360fbf8` `docs/EXEC_PLAN.md` removed:3；`45a8f562918463584565814c047684f8d360fbf8` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A208 — 四海单屋顶限定源采用历史入口实际交付（2026-09-13）
````

### fragment-81ff0619b48e09f5e4c1a266afa6a0eddb79b7439cce88a8907ebca36138301f

来源：`45a8f562918463584565814c047684f8d360fbf8` `docs/BACKLOG.md` added:3；`45a8f562918463584565814c047684f8d360fbf8` `docs/EXEC_PLAN.md` added:3；`45a8f562918463584565814c047684f8d360fbf8` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A209 — 四海四源声明式映射历史入口实际交付（2026-09-13）

A209已合并[PR110](https://github.com/ForTe13X/Jianghu/pull/110)（2026-09-13T15:00:02Z），实际main `cdcc8567f745a49955d284f1a254ec1e9811f0de` / tree `266d86647baf51b6ac540706110e753c496551f1`。完整采用原79五文档A97/A98四海四源声明式映射历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原79全部新增/删除文字可恢复。三份manifest共50次成员哈希、26输入pins和8历史Git pins一致，独立楼梯图案字节核验与docs三门/REFUTE通过；无新PNG、视觉/源资格升级、运行时或Human结果。 原79完整变化实际采用后才关闭；原80保留head1ffb6cc86287d0e5e33a1afb05a5a0b5f04bd425、base codex/qinghe-sihai-map-progress-a98及Draft，其自身五文档/一提交A99/A100布庄四源声明式映射历史另审。A97仅历史接受四源角色、路径、指纹与声明绑定核对：A46外观/一层/二层为保留输入，A95屋顶延续单源限定采用，非四源整组或新源准入。四图256×256 RGBA/region[8,8,240,240]；精确屋顶PNG2981字节SHA7dd50ccc4984997ad7d978f69271a889940511cb946496557516800c518e1259，SOURCE_MAPPING.json9731字节SHAf8d91f86fdd269c48cf183673ed67bd2aaac3614db872934ba89eb776281ca36；planned runtime路径不是安装或运行。footprint[160,576,240,240]、north门格[17,36]/门矩形[272,576,16,16]、两层及楼梯格[23,48]保持；一层STAIRS_UP/二层STAIRS_DOWN，A91屏幕上窄下宽勘误不改变几何。两层楼梯图案[218,202,16,16]匹配A41来源[186,42,16,16]；床图[28,39,32,32]不同于世界交互[164,591,64,64]，仅既有二楼床区5文/最多30气血/不推进天数，一楼无bed/rest，不从图案授予新玩法。160/162可达格为旧权威声明，非本轮flood或碰撞测试。历史作者1正例/37拒绝、独立1正例/44拒绝、8权威blob/26输入pins是A97证据；A97零新PNG/零图片查看，A98仅文档同步，不计为A209新游戏或视觉测试。A95历史6469RGB/59067固定RGBA/全部alpha/386保护裁剪保持；中央屋脊/端帽固定且对比仍未解，north入口和楼梯视觉/实机辨识未重测。旧Ready布庄映射不续制作租约，后继80自身布庄映射另审；无当前新源、整组、运行时或Human批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原79于2026-09-13T15:05:02Z关闭，本轮开放18→17；原分支和唯一提交保留。


## 历史执行 A208 — 四海单屋顶限定源采用历史入口实际交付（2026-09-13）
````

### fragment-e177b9daf2cb5d0406f54c4873a81ae33462e79e3cefdfba34962d6417faad8c

来源：`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第265行；UTF-8 SHA256 `e177b9daf2cb5d0406f54c4873a81ae33462e79e3cefdfba34962d6417faad8c`。

### fragment-56bec82d610eb1695f94bb6ddc36a65f83079a996adf1744f012344de734b57d

来源：`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:150。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第150行；UTF-8 SHA256 `56bec82d610eb1695f94bb6ddc36a65f83079a996adf1744f012344de734b57d`。

### fragment-e33a830b300c089a272d034b135a4daabf5675f1eefacadee42c94547816be24

来源：`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:189；`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:223。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第254行；UTF-8 SHA256 `e33a830b300c089a272d034b135a4daabf5675f1eefacadee42c94547816be24`。

### fragment-32c9ca097e2d4b3fabf8d962fb56330711f7158e578989d33cdc36e5e7340ec5

来源：`45a8f562918463584565814c047684f8d360fbf8` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:176。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第176行；UTF-8 SHA256 `32c9ca097e2d4b3fabf8d962fb56330711f7158e578989d33cdc36e5e7340ec5`。

### fragment-0e651d5a83b5cd308d1d11d5651015f2c93d574d476177efbb22c171730c4e40

来源：`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/BACKLOG.md` removed:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/EXEC_PLAN.md` removed:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A209 — 四海四源声明式映射历史入口实际交付（2026-09-13）
````

### fragment-be9ccae7fa043160094f5094e1ceaa11227c32249d806d6e3845390969f4cf45

来源：`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/BACKLOG.md` added:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/EXEC_PLAN.md` added:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A210 — 布庄四源声明式映射历史入口实际交付（2026-09-13）

A210已合并[PR111](https://github.com/ForTe13X/Jianghu/pull/111)（2026-09-13T15:53:30Z），实际main `889f64678bdf8d1dfde2f0e20b4397cd014cf3d7` / tree `4c07099a48cae209a593cfbe621bc7ee4b6679b0`。完整采用原80五文档A99/A100布庄四源声明式映射历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原80全部新增/删除文字可恢复。独立来源指纹、历史声明、docs三门及REFUTE核验通过；无新PNG、视觉/源资格升级、运行时或Human结果。 原80完整变化实际采用后才关闭；原81保留head2c1a2c152626e47e93ae5a35f52c8cb4d09ae058、base codex/qinghe-cloth-map-progress-a100及Draft，其自身五文档/一提交A101/A102驿站原尺寸比较历史另审。A99仅历史接受云裳布庄四源角色、指纹及声明绑定核对：A46外观/一层/二层为保留输入，A81 R1屋顶沿用A82单源限定采用，非四源整组或新源准入；失败A80屋顶不获追认。四图224×240 RGBA/region[8,8,208,224]，canonical qinghe.yunshang_cloth；屋顶SHA ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d。计划runtime路径不是安装或运行。南门[14,18]、两层及楼梯[19,7]保持；声明楼梯矩形[184,40,16,16]与历史绘图[186,42,16,16]分别记录，图案不移动游戏区域。三张配套图与A41来源字节一致；外观/一层南门透明，二层南边界实心；124/128可达格是旧权威声明，非本轮flood或碰撞测试。历史作者1正例/42拒绝、独立1正例/50拒绝、8权威blob/22输入及A81完整34成员封包为A99证据，不计为A210新游戏测试。A99零新PNG/零图片查看/无构建器执行，A100仅文档同步。布庄图案不授予客栈短歇或新商店权限，既有服装交互保持reducer/save权威。原A97四海/A90回春堂映射及A95/A82限定源结论保留；四海中央屋脊仍显眼，入口/楼梯视觉及实机限制未解决。旧Ready驿站原尺寸比较不续制作租约；后继81自身A101/A102比较另审，qinghe.post_station保持北入口单层，qinghe.caravan_gate不获别名采用；无当前新源、整组、运行时或Human批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原80于2026-09-13T15:55:23Z关闭，本轮开放17→16；原分支和唯一提交保留。


## 历史执行 A209 — 四海四源声明式映射历史入口实际交付（2026-09-13）
````

### fragment-46df07499616acec5bbf2fa708f70817a748f74e09ec444e8f176f7693f647ac

来源：`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第272行；UTF-8 SHA256 `46df07499616acec5bbf2fa708f70817a748f74e09ec444e8f176f7693f647ac`。

### fragment-59b995529dba79429782896985d2bcd2f53e89512cf4d09e626aab3ee1db3b86

来源：`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:159。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第159行；UTF-8 SHA256 `59b995529dba79429782896985d2bcd2f53e89512cf4d09e626aab3ee1db3b86`。

### fragment-a3b58c00bf10f0a2dbfc8de96e7a6d64e94f13b278b4588513825113c73d256b

来源：`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:205；`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:247。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第261行；UTF-8 SHA256 `a3b58c00bf10f0a2dbfc8de96e7a6d64e94f13b278b4588513825113c73d256b`。

### fragment-0a22ea4683f1e845894bc2425b2d24ea8c003e12f5480c1e7c1f7b7e5e45c4f3

来源：`098df3f76266fa75c3260cde5a52fe13a73fb5e5` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:193。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第193行；UTF-8 SHA256 `0a22ea4683f1e845894bc2425b2d24ea8c003e12f5480c1e7c1f7b7e5e45c4f3`。

### fragment-c7089ee7a13447911a0a453c6623f800d98c4f952ff702b2cf1cf1ca36dbd328

来源：`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/BACKLOG.md` removed:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/EXEC_PLAN.md` removed:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A210 — 布庄四源声明式映射历史入口实际交付（2026-09-13）
````

### fragment-c24131752990f33d2380154c5cde1d9b6af094423db1a39322954a58987cae55

来源：`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/BACKLOG.md` added:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/EXEC_PLAN.md` added:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A211 — 驿站原尺寸比较历史入口实际交付（2026-09-14）

A211已合并[PR112](https://github.com/ForTe13X/Jianghu/pull/112)（2026-09-13T16:49:14Z），实际main `0939eef6273f5d81a4fc27a9a12969c6228319ca` / tree `a3f4758a5f0c637dd63068c89d70c9d901a098e4`。完整采用原81五文档A101/A102驿站原尺寸比较历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原81全部新增/删除文字可恢复。独立来源指纹、历史限定、原图只读核对、docs三门及REFUTE核验通过；无新PNG、源资格升级、运行时或Human结果。 原81完整变化实际采用后才关闭；原82保留head2da62fa96dacc9bf2fabbe76335ecd2d1f50d6ac、base codex/qinghe-post-progress-a102及Draft，其自身五文档/一提交A103/A104驿站R1坡面规划历史另审。A101仅历史接受驿站三源原尺寸比较结论：三张A46外观/屋顶/一楼均保留为比较输入，非新源或整组采用；外观与一楼不立即改画，屋顶仅建议另立坡面材质/光向规划。三图256×240 RGBA/region[8,8,240,224]，canonical qinghe.post_station；外观3533字节SHA5994cb3fbd966b5a8a6e5da83ac043a1d08cc12f0ae4751d5120d12e22ed182d，屋顶3778字节SHA11904b4fe5e8b3eafbd4e7c1d6369823cd0f41d91c182ccf99161a285e0d98b2，一楼2904字节SHA1185621f55a4bc05a156342c008b5140d3c832ab7882474f8217925978d5be4f；三图与A44祖先字节一致，计划runtime路径不是安装。footprint[544,576,240,224]、北门[41,36]/世界门矩形[656,576,16,16]、单层及149可达格是旧声明，未重跑flood。PNG北门矩形[120,8,16,16]在外观/一楼透明、屋顶不透明；默认组合遮住北缺口，南侧暖色装卸立面更醒目，坡面短亮暗瓦纹与横向结构偏强。这是静态可读性，不能判碰撞或契约失败。柜台打断蓝灰窄条，把窄条作导航只是解释，需消费者设计与真实通行复核；道具身份解释不授动物交互。历史作者1正例/22拒绝、独立技术1正例/39拒绝、8权威blob/19租约输入及3A44祖先pins，作者/独立视觉/root各7次原图查看、技术0次，均为A101历史；A211另作原图只读核对，不计成新成品视觉/游戏或Human验收。A101无新PNG/无构建器或游戏执行，A102仅文档同步。无楼梯/第二层/短歇/新商队或贸易权限，qinghe.caravan_gate不获别名采用。屋脊、檐口、金色端点、道具、全alpha、入口轮廓与几何不因比较建议自动可编辑；旧Ready规划不续制作租约，后继82自身A103/A104规划另审。A99布庄/A97四海/A90回春堂映射及A95/A82限定源结论保留，既有入口/楼梯与实机限制未解除。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原81于2026-09-13T16:51:58Z关闭，本轮开放16→15；原分支和唯一提交保留。


## 历史执行 A210 — 布庄四源声明式映射历史入口实际交付（2026-09-13）
````

### fragment-734390b4a4465967381a5bbe1411e1fa645591058207c2ec817bebeed714dac0

来源：`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第279行；UTF-8 SHA256 `734390b4a4465967381a5bbe1411e1fa645591058207c2ec817bebeed714dac0`。

### fragment-d9eeb00ba1aa845242b9b576339e4c5289cf8c80c85679f631a8533415d70c2c

来源：`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:168。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第168行；UTF-8 SHA256 `d9eeb00ba1aa845242b9b576339e4c5289cf8c80c85679f631a8533415d70c2c`。

### fragment-14ee0dda487aded6ebacf919a1d3d633f576d3ba399100f409ae36d0eaf46f2c

来源：`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:221；`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:275。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第268行；UTF-8 SHA256 `14ee0dda487aded6ebacf919a1d3d633f576d3ba399100f409ae36d0eaf46f2c`。

### fragment-3becf647138b155a97e81f7569311ea64b1807247684b92916abdc0510eff81b

来源：`00a757f61e370e6b589873b07f5b97dcd72889b5` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:210。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第210行；UTF-8 SHA256 `3becf647138b155a97e81f7569311ea64b1807247684b92916abdc0510eff81b`。

### fragment-2cd2a7b3c982b3e2ab33f62344087bc4e23dc31d9cbe61cf93dcec1b15553757

来源：`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/BACKLOG.md` removed:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/EXEC_PLAN.md` removed:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A211 — 驿站原尺寸比较历史入口实际交付（2026-09-14）
````

### fragment-3e1b9bcbeccb62794ec7660ace7e800122ddc6d7a1fd93d22c4622698b8325dd

来源：`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/BACKLOG.md` added:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/EXEC_PLAN.md` added:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A212 — 驿站坡面范围与整数配方历史入口实际交付（2026-09-14）

A212已合并[PR113](https://github.com/ForTe13X/Jianghu/pull/113)（2026-09-13T17:42:44Z），实际main `70f98bed1e19070b0960f4d0f9d67cf9cb632ae6` / tree `1a673a442616c9e4f29fcd924dd4f33d3341e74a`。完整采用原82五文档A103/A104驿站R1范围与整数配方历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原82全部新增/删除文字可恢复。独立来源指纹、精确数值范围、历史限定、docs三门及REFUTE核验通过；无新PNG、视觉/源资格升级、运行时或Human结果。 原82完整变化实际采用后才关闭；原83保留headd201f86b4a1aac4cc9907d7b9f1082f39c164e42、base codex/qinghe-post-plan-progress-a104及Draft，其自身五文档/一提交A105/A106驿站单屋顶有限源制作历史另审。A103仅历史接受驿站单屋顶R1范围与整数配方规划，无新PNG、提案像素渲染、源采用或制作授权；A104仅文档同步。最终mask SHA52a4aea46595cb49b4d1fc136dc44563d5c75c2e34a6e8828b8d9e843b1bf734，共1847允许像素、84段RLE；59593范围外RGBA及全部61440个alpha固定，3325候选像素裁剪1478。原174操作中56瓦纹短条为候选；只允许最终writer属候选且处于原坡面，并排除原保护primitive与六个结构cue完整bbox的并集，不能无裁剪重跑短条。首稿2050含203个额外结构背景，PREP1851另漏4个侧坡边界像素x46/y87..90；两者不是单向相差199的替代关系。R1相对首稿只移除203、新增0；未采用首稿、PREP及逐坐标诊断保持封存，不能作为制作范围。每通道按(原短纹通道+所属坡面基色通道+1)//2取整：上亮[81,104,116]、上暗[61,82,96]、下亮[61,82,96]、下暗[47,65,78]。原坡面大底色与明暗关系保持，只压低既有纹理色差，不证明完整光向重塑、角色突出或固定横脊/北入口问题解决。历史作者1正例/32拒绝、独立技术1正例/31拒绝、8权威blob/23输入指纹及原RGBA重放是A103证据，非本轮新游戏或视觉测试；root与首稿作者各3张原图查看，R1新增0、技术0。原屋脊、雨棚、檐口、苔点、端点、道具、全alpha及入口几何保护不变；外观/一楼仍为保留输入不立即修改。qinghe.post_station保持256×240/region[8,8,240,224]、北门[41,36]、单层及149旧可达格声明；未重跑flood，无caravan_gate别名或楼梯/二层/短歇/动物/新商队贸易权限。北入口遮挡与室内柜台/蓝灰窄条关系待消费者设计和真实通行核验，不能判碰撞失败或授导航功能。旧Ready单屋顶制作不续当前租约，后继83自身A105/A106单源制作历史另审；A99/A97/A90限定映射与A95/A82限定源结论保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原82于2026-09-13T17:44:52Z关闭，本轮开放15→14；原分支和唯一提交保留。


## 历史执行 A211 — 驿站原尺寸比较历史入口实际交付（2026-09-14）
````

### fragment-a25b81f2394f1625428c509f782c133273aa48de61e92b2b3c3f94c8a0b20651

来源：`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第286行；UTF-8 SHA256 `a25b81f2394f1625428c509f782c133273aa48de61e92b2b3c3f94c8a0b20651`。

### fragment-2ebcf7c5054c88e8bdd3b9ca0e65f41422e8c2e2cb945952d3a4ccf45dbc9722

来源：`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:177。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第177行；UTF-8 SHA256 `2ebcf7c5054c88e8bdd3b9ca0e65f41422e8c2e2cb945952d3a4ccf45dbc9722`。

### fragment-d1f6ad9b208d1fbdc2dca6758a883eda3fdb94114ef06d8275c0cd45dea10c99

来源：`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:239；`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:307。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第275行；UTF-8 SHA256 `d1f6ad9b208d1fbdc2dca6758a883eda3fdb94114ef06d8275c0cd45dea10c99`。

### fragment-3c057560a72e58e6f688ff3795dca8d186c4b9f40e8ce9f0658b3662b3c9fdde

来源：`d4a4db3afb41acc00008b6a3bca4d0fcfaffbb40` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:231。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第231行；UTF-8 SHA256 `3c057560a72e58e6f688ff3795dca8d186c4b9f40e8ce9f0658b3662b3c9fdde`。

### fragment-498d32ff49ab210016c2cda71f047df4ec451e2a62f32d3d12e20b5be5f29894

来源：`5faf58084275cd83889885e6addc48b57f769747` `docs/BACKLOG.md` removed:3；`5faf58084275cd83889885e6addc48b57f769747` `docs/EXEC_PLAN.md` removed:3；`5faf58084275cd83889885e6addc48b57f769747` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A212 — 驿站坡面范围与整数配方历史入口实际交付（2026-09-14）
````

### fragment-3eaa11db04ad05aa19814f2274f28f81d20b99117ef0369cce0c738538ef49b7

来源：`5faf58084275cd83889885e6addc48b57f769747` `docs/BACKLOG.md` added:3；`5faf58084275cd83889885e6addc48b57f769747` `docs/EXEC_PLAN.md` added:3；`5faf58084275cd83889885e6addc48b57f769747` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A213 — 驿站单屋顶有限源采用历史入口实际交付（2026-09-14）

A213已合并[PR114](https://github.com/ForTe13X/Jianghu/pull/114)（2026-09-13T18:36:14Z），实际main `654456a462e47d41858a0c5ec27fee58d411adaf` / tree `ee7bcb5338615d4a6dc41bd91ece3843d6f23c86`。完整采用原83五文档A105/A106驿站单屋顶有限源采用历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原83全部新增/删除文字可恢复。独立来源指纹、PNG/RGBA和范围、原尺寸图、历史限定、docs三门及REFUTE核验通过；本轮无新PNG制作、源资格升级、游戏运行或Human结果。 原83完整变化实际采用后才关闭；原84保留head37cfe98f61097cd91f4de31fbf9aabe9b48ef7bc、base codex/qinghe-post-source-progress-a106及Draft，其自身五文档/一提交A107/A108驿站三源消费者映射历史另审。A105历史仅采用一张3846B、256×240 RGBA驿站屋顶源PNG SHA75eaee61656924845a635e289dcf67ae8a3ae6b0ad4b5adfcfc78f13bbf31281；A106仅文档同步。恰好1847个RGB像素变化、59593范围外RGBA及全部61440个alpha保持，执行A103R1 mask SHA52a4aea46595cb49b4d1fc136dc44563d5c75c2e34a6e8828b8d9e843b1bf734、最终writer范围裁剪与四plane/mark整数配方（三种不同RGB），不是无裁剪重跑短条。原程序全RGBA重放、两次构建相同PNG字节及独立expected屋顶/默认合成逐像素一致为历史证据。作者23个实际破坏用例，独立技术1正例/26个实际破坏用例、8权威blob/24输入指纹；作者只查看2张既有图且未成品自审，独立视觉与root历史各4张原图PASS_BOUNDED。瓦纹对比降低、上下坡面和南侧货物轮廓保持，仅局部有限结论；强横脊、保护区较强纹理、北入口遮挡及室内柜台/蓝灰窄条关系未解决，不证明完整光向、角色突出、整栋或家族美术验收。默认256×240合成仅工程证据，不是游戏运行帧；外观/一楼仅原始输入，未整栋源采用。未采用2050首稿与1851 PREP继续封存，结构背景203与侧边4像素的排除不混同，不能复用为生产范围。原屋脊、雨棚、檐口、苔点、端点、道具、全alpha及入口几何保持；qinghe.post_station北门[41,36]、单层及149旧可达格声明保持，未重跑flood，无caravan_gate别名或楼梯/二层/短歇/动物/新商队贸易权限。北入口与柜台关系须消费者设计及真实通行核验，不能判碰撞失败或授导航功能。旧三源消费者映射Ready不续当前租约，后继84自身A107/A108映射历史另审；A99/A97/A90限定映射与A95/A82限定源结论保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原83于2026-09-13T18:38:04Z关闭，本轮开放14→13；原分支和唯一提交保留。


## 历史执行 A212 — 驿站坡面范围与整数配方历史入口实际交付（2026-09-14）
````

### fragment-630b7edb54e94c01200727d75eaffef02ed982d39a78581b32468d8afab391aa

来源：`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第293行；UTF-8 SHA256 `630b7edb54e94c01200727d75eaffef02ed982d39a78581b32468d8afab391aa`。

### fragment-e7f5d60bdf6be94c448dfc6564fd9a6e43b3a5a4fc88bdda613c7d820070e0aa

来源：`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:188。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第188行；UTF-8 SHA256 `e7f5d60bdf6be94c448dfc6564fd9a6e43b3a5a4fc88bdda613c7d820070e0aa`。

### fragment-41318a0214f6b022bfe4d0d9e82d0182cea7a69dd972f5ac5e22ee826192f8f4

来源：`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:255；`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:337。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第282行；UTF-8 SHA256 `41318a0214f6b022bfe4d0d9e82d0182cea7a69dd972f5ac5e22ee826192f8f4`。

### fragment-80aee7db1d83e60536d1884f3d2f4dc14da90c4d04c13a9600c8521680194ade

来源：`5faf58084275cd83889885e6addc48b57f769747` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:256。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第256行；UTF-8 SHA256 `80aee7db1d83e60536d1884f3d2f4dc14da90c4d04c13a9600c8521680194ade`。

### fragment-d674cabac2d4fd6fa483ca07b88b4983eb6b422a5229ae6759c2b3e061c2070d

来源：`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/BACKLOG.md` removed:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/EXEC_PLAN.md` removed:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A213 — 驿站单屋顶有限源采用历史入口实际交付（2026-09-14）
````

### fragment-4abe6b130644e4905653051f90dc5f6a6ee7a004382674331656a8a86b717458

来源：`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/BACKLOG.md` added:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/EXEC_PLAN.md` added:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A214 — 驿站三源声明式映射历史入口实际交付（2026-09-14）

A214已合并[PR115](https://github.com/ForTe13X/Jianghu/pull/115)（2026-09-13T19:30:25Z），实际main `3e71f3b8978eae81116890f5d950aaccf32b9a91` / tree `954e6b35e9263a73e62df9405de15230115385da`。完整采用原84五文档A107/A108驿站三源声明式映射历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原84全部新增/删除文字可恢复。独立来源指纹、选择规则与几何/静态alpha、历史限定、docs三门及REFUTE核验通过；本轮没有新图制作、源资格升级、原图视觉审查、游戏运行或Human结果。 原84完整变化实际采用后才关闭；原85保留head88b4c4f1ff886c5972b19828ba4f2f27234f3811、base codex/qinghe-post-map-progress-a108及Draft，其自身五文档/一提交A109/A110六扇门原始三源比较历史另审。A107历史仅接受驿站三源声明式映射核对，A108仅文档同步；没有新PNG、图像查看、构建器执行、新源采用、运行时映射安装或进门测试。默认qinghe.post_station/exterior、floor_id空、validated=false选择外观+屋顶；合法interior/floor_1且validated=true只选择一楼，非法建筑、楼层、状态或验证标志拒绝为空选择。validated指权威认可的建筑/楼层状态快照，不能由alpha或图像授予。三源均256×240 RGBA、region[8,8,240,224]及既定计划路径，pivot[0,0]/scale[1,1]，无别名。外观/一楼为A44→A46保留原始输入，非新增源采用；屋顶保持A105限定采用3846B PNG SHA75eaee61656924845a635e289dcf67ae8a3ae6b0ad4b5adfcfc78f13bbf31281，当前source/status与旧A44/A46 ancestor/status明确分开，新屋顶不是BYTE_COPY原屋顶。作者1正例/108实际破坏用例及14选择器用例、独立1正例/50实际破坏用例及2合法12非法选择、root三源像素/几何/选择声明核对均为A107历史证据，不是本轮运行时测试。footprint[544,576,240,224]、北门[41,36]/worldrect[656,576,16,16]、单层floor_1、分区[35,42,6,1]/[42,42,2,1]与NPC赵驿丞[44,42]保持；149是旧可达格声明，未新跑flood。门PNG区[120,8,16,16]外观/屋顶/一楼alpha为0/255/0，仅静态数值，不证明进门、碰撞或导航。无caravan_gate别名、二楼、楼梯、短歇、动物或新商队贸易行为。A105局部瓦纹对比历史结论保留；强横脊、保护区纹理、北入口遮挡与室内柜台/蓝灰窄条关系仍待消费者设计及真实通行核验，不能判碰撞失败或授导航功能，不代表整栋或家族美术通过。旧六扇门比较Ready不续当前租约；后继85自身A109/A110六扇门原始三源比较另审，新时期/地区或明确虚构综合、权威历史参考与精细材质要求仍优先，旧规划Ready不是当前制作授权。A99/A97/A90限定映射与A105/A95/A82限定源结论保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原84于2026-09-13T19:32:17Z关闭，本轮开放13→12；原分支和唯一提交保留。


## 历史执行 A213 — 驿站单屋顶有限源采用历史入口实际交付（2026-09-14）
````

### fragment-11e71d53144dc3ebaf8ec6c1463451b0beb8f94a258e4a815e9c06db17750f62

来源：`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第300行；UTF-8 SHA256 `11e71d53144dc3ebaf8ec6c1463451b0beb8f94a258e4a815e9c06db17750f62`。

### fragment-73b24974843209d507d410dca5fabe7f3d00f173515cc36a95f38262ac6da670

来源：`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:197。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第197行；UTF-8 SHA256 `73b24974843209d507d410dca5fabe7f3d00f173515cc36a95f38262ac6da670`。

### fragment-cdc97090ce43e132d40c2f120693bad12d4ea5b8f281e0445e6ee11012b21d97

来源：`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:271；`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:367。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第289行；UTF-8 SHA256 `cdc97090ce43e132d40c2f120693bad12d4ea5b8f281e0445e6ee11012b21d97`。

### fragment-47a851ff29963f2b678f572bde53c1de665bd881f63a56feb490e90ffbdce004

来源：`feab14832cf5faa751d63bb96719a02dcf2e35ce` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:279。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第279行；UTF-8 SHA256 `47a851ff29963f2b678f572bde53c1de665bd881f63a56feb490e90ffbdce004`。

### fragment-dc1dad1b02929bf23f2cf3292f70b893d4d53745726eb8f3ab41f7e7e43cf154

来源：`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/BACKLOG.md` removed:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/EXEC_PLAN.md` removed:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A214 — 驿站三源声明式映射历史入口实际交付（2026-09-14）
````

### fragment-51b6cd7fbe956c5ae946a4cc73e65fd4b900d3d56533adcc80f5812f051d9935

来源：`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/BACKLOG.md` added:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/EXEC_PLAN.md` added:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A215 — 六扇门原始三源比较历史入口实际交付（2026-09-14）

A215已合并[PR116](https://github.com/ForTe13X/Jianghu/pull/116)（2026-09-13T20:25:06Z），实际main `ea9ad3cc2c6dc245d8b8221943bb0f8ec07fab73` / tree `a07c02a59f2b26a57efb35992cf9f1bec4ea3fe3`。完整采用原85五文档A109/A110六扇门原始三源比较历史，并更新既有两手册归档，共七文档。现行手册全文除顶部说明保持，旧归档全文与原85全部新增/删除文字可恢复。独立来源指纹、PNG/RGBA与静态alpha、原尺寸图比较及历史限定、docs三门和REFUTE核验通过；本轮无新图制作、源资格升级、游戏运行或Human结果。 原85完整变化实际采用后才关闭；原86保留headdf41c9cd41a73c88382fb4bceb8f815317844782、base codex/qinghe-six-comparison-progress-a110及Draft，其自身五文档/一提交A111/A112六扇门上部屋面范围规划历史另审。A109历史仅接受六扇门原始三源比较结论，A110仅文档同步；无新PNG、构建器执行、新源采用或运行时改动，保留输入不代表视觉质量或整栋验收。三源272×256 RGBA、region[8,8,256,240]、qinghe.six_doors，A45→A46原始字节一致：外观1886B SHAd5488ca242abc7efb2975239476751c01f74e43d09239de2253780ccee334a8b，屋顶1931B SHAc2abdc1cfc97acb6a995df080a5fc489ed64bebe2830a70109b1f5834a680392，一楼2053B SHA00061eba4fdfc8d14dca65fc2659638edfe6eb08f672e2a9c8310cce5d299042。屋顶竖条、中央阶梯状框块与横向分隔造成顶面/立面读法混杂，应另审坡面、立面及北入口辨识范围，不套驿站瓦纹降对比配方或旧mask。外观入口方向与体积辨识、一楼家具与地面材质层级的独立修订意见必须保留，原始输入保留不能抹去问题。作者报告7次原尺寸查看/1正例30实际反例、独立技术1正例44实际反例、独立视觉与root各7次原尺寸查看及PASS_COMPARISON均为A109历史，比较通过不是原图质量或源采用。茶馆图只作可读性参考，不是建筑复制模板或历史权威。footprint[1088,576,256,240]、北门[75,36]/worldrect[1200,576,16,16]、单层floor_1、分区[75,40,1,4]/[75,45,1,5]与NPC陆青[78,43]保持；174是旧可达格声明，未新跑flood。PNG北门[120,8,16,16]三源alpha均0，与驿站屋顶255不同，透明不证明通行、碰撞或进门；默认板与楼层板六扇门在右侧[336,52]。不得据图推导二楼、楼梯、庭院/住宅/食铺别名、监牢、审讯、惩罚或其他新行为。原作者upcoming comparison/未完成比较措辞作为历史租约保留，以A109完成处置限定，封包不改。旧范围规划Ready不续当前授权，后继86自身A111/A112上部屋面范围与整数配方另审；新历史时期/地区或明确虚构综合、权威参考及精细材质要求优先，旧无纹理平面研究不代表成品材质/源制作授权。A107/A99/A97/A90限定映射及A105/A95/A82限定源结论保持；驿站强横脊、保护区纹理、北入口及柜台/蓝灰窄条仍待消费者设计与真实通行核验。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原85于2026-09-13T20:27:28Z关闭，本轮开放12→11；原分支和唯一提交保留。


## 历史执行 A214 — 驿站三源声明式映射历史入口实际交付（2026-09-14）
````

### fragment-25187a1156d69d2b36efc3c2bc3055e030d57ee3446ae2a56599cfc56bc70c35

来源：`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` removed:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` removed:3。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第307行；UTF-8 SHA256 `25187a1156d69d2b36efc3c2bc3055e030d57ee3446ae2a56599cfc56bc70c35`。

### fragment-c17376e8ad946714d3b53cac8bd13dfe0ced3ef87fb8bc1bcf48929b6eb88991

来源：`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:206。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第206行；UTF-8 SHA256 `c17376e8ad946714d3b53cac8bd13dfe0ced3ef87fb8bc1bcf48929b6eb88991`。

### fragment-f1c015f49a7d9339791f53227c5c0c3cd595f7800bb903f3e3cbd0ddb191a70a

来源：`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:287；`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:397。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第296行；UTF-8 SHA256 `f1c015f49a7d9339791f53227c5c0c3cd595f7800bb903f3e3cbd0ddb191a70a`。

### fragment-fed890a1533800f712904cd7619c0f8291cef319842d85e436abe5a7159a4a80

来源：`66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:302。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第302行；UTF-8 SHA256 `fed890a1533800f712904cd7619c0f8291cef319842d85e436abe5a7159a4a80`。

### fragment-b9cd5f77ea80e54bc5cf998967f79c64fd784f7f4f7667aa0434ef27ae6c455e

来源：`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/BACKLOG.md` removed:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/EXEC_PLAN.md` removed:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `godot/labs/skeleton_lab/STATUS.md` removed:3。

````text
## 当前执行 A215 — 六扇门原始三源比较历史入口实际交付（2026-09-14）
````

### fragment-23f6e992c0d6357e774a425409724497e1d31819610a134df8de670216c44f82

来源：`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/BACKLOG.md` added:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/EXEC_PLAN.md` added:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `godot/labs/skeleton_lab/STATUS.md` added:3。

````text
## 当前执行 A216 — 六扇门屋面范围与整数规划历史入口实际交付（2026-09-14）

A216已合并[PR117](https://github.com/ForTe13X/Jianghu/pull/117)（2026-09-13T21:24:26Z），实际main `5ba07e758f802d80e9b2541170f4dd76aa278b0b` / tree `321553a8ae1cb2e5853c68b4d590b39e758cfba0`。完整采用原86五文档A111/A112六扇门屋面范围与整数规划历史，并更新既有两手册归档，共七文档。现行手册除顶部说明保持，旧归档全文与原86全部新增/删除文字可恢复。独立清单/pin/历史权威、mask及108整数操作重建、docs三门和REFUTE核验通过；本轮无新图、图像查看、源资格升级、游戏运行或Human结果。 原86完整变化实际采用后才关闭；后继PR87保留base codex/qinghe-six-plan-progress-a112、Draft及全部既有提交。其处置前head66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53为8路径86提交，自身历史另审；之后仅授权七文档正常同步，最终head/tree见SYNC_COMMITS和本PR同步正文。A111仅接受六扇门上部屋面范围与整数配方规划，A112仅文档同步；旧Ready为历史，不构成当前制作授权。历史屋顶272×256 RGBA、region[8,8,256,240]，允许矩形[32,32,208,106]扣中央[92,24,80,48]及侧构件[48,34,28,39]/[196,34,28,39]，得到16664允许像素、52968固定RGBA像素，全部69632像素alpha保持；允许域数量不等于实际改动数。108条有序masked_rect_rgb整数操作，本轮只读独立重建mask与逐项整数公式；原78操作全RGBA回放一致为历史记录，未运行旧builder/validator/renderer，未渲染拟修改像素、未新增PNG或本轮图像查看。中央与侧构件、透明RGBA及y>=138分隔带/下部面板全受保护，北门保留区[120,8,16,16]alpha全0，透明不证明可见入口、碰撞或通行。作者2正30实际反例/3原尺寸查看，独立技术1正33实际反例、root3查看均为历史。允许改变内部透视表达的假设，不改变外部机械几何；中央与下立面仍可能造成正面读法，原外观入口/体积及室内家具/地面材质问题保留。northdoor[75,36]、NPC陆青[78,43]、单层floor_1及旧174可达格保持，未新跑flood或进门测试，不推导二楼、楼梯、监牢、审讯或新行为。A111无纹理平面研究只属有限形体实验；当前历史时期/地区或明确虚构综合、权威原物参考、精细材质标准优先，历史规划通过不等于成品视觉/源采用或整栋验收。A109比较、A107/A99/A97/A90限定映射及A105/A95/A82限定源结论保持。后继PR87本轮处置前8路径86提交，含艺术锚点及后续诊断与同步历史，完整独有工作另审；保留base/Draft和全部既有提交，本轮仅另行七文档正常同步，最终head/tree见SYNC_COMMITS及正文。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原86于2026-09-13T21:27:26Z关闭，本轮开放11→10；原分支和唯一提交保留。


## 历史执行 A215 — 六扇门原始三源比较历史入口实际交付（2026-09-14）
````

### fragment-76344fbf0128a0ec4eb1c8a27d0630fb559f252412682c6f559e4a2594fb0dcd

来源：`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST.md` added:3；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_SYNTHESIS.md` added:3。

````text
2026-09-14。A216已合并[PR117](https://github.com/ForTe13X/Jianghu/pull/117)（2026-09-13T21:24:26Z），实际main `5ba07e758f802d80e9b2541170f4dd76aa278b0b` / tree `321553a8ae1cb2e5853c68b4d590b39e758cfba0`。完整采用原86五文档A111/A112六扇门屋面范围与整数规划历史，并更新既有两手册归档，共七文档。现行手册除顶部说明保持，旧归档全文与原86全部新增/删除文字可恢复。独立清单/pin/历史权威、mask及108整数操作重建、docs三门和REFUTE核验通过；本轮无新图、图像查看、源资格升级、游戏运行或Human结果。 原86完整变化实际采用后才关闭；后继PR87保留base codex/qinghe-six-plan-progress-a112、Draft及全部既有提交。其处置前head66fcd0f0b22ed0f435dcaa8ecd5f5bb26ef05e53为8路径86提交，自身历史另审；之后仅授权七文档正常同步，最终head/tree见SYNC_COMMITS和本PR同步正文。A111仅接受六扇门上部屋面范围与整数配方规划，A112仅文档同步；旧Ready为历史，不构成当前制作授权。历史屋顶272×256 RGBA、region[8,8,256,240]，允许矩形[32,32,208,106]扣中央[92,24,80,48]及侧构件[48,34,28,39]/[196,34,28,39]，得到16664允许像素、52968固定RGBA像素，全部69632像素alpha保持；允许域数量不等于实际改动数。108条有序masked_rect_rgb整数操作，本轮只读独立重建mask与逐项整数公式；原78操作全RGBA回放一致为历史记录，未运行旧builder/validator/renderer，未渲染拟修改像素、未新增PNG或本轮图像查看。中央与侧构件、透明RGBA及y>=138分隔带/下部面板全受保护，北门保留区[120,8,16,16]alpha全0，透明不证明可见入口、碰撞或通行。作者2正30实际反例/3原尺寸查看，独立技术1正33实际反例、root3查看均为历史。允许改变内部透视表达的假设，不改变外部机械几何；中央与下立面仍可能造成正面读法，原外观入口/体积及室内家具/地面材质问题保留。northdoor[75,36]、NPC陆青[78,43]、单层floor_1及旧174可达格保持，未新跑flood或进门测试，不推导二楼、楼梯、监牢、审讯或新行为。A111无纹理平面研究只属有限形体实验；当前历史时期/地区或明确虚构综合、权威原物参考、精细材质标准优先，历史规划通过不等于成品视觉/源采用或整栋验收。A109比较、A107/A99/A97/A90限定映射及A105/A95/A82限定源结论保持。后继PR87本轮处置前8路径86提交，含艺术锚点及后续诊断与同步历史，完整独有工作另审；保留base/Draft和全部既有提交，本轮仅另行七文档正常同步，最终head/tree见SYNC_COMMITS及正文。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。 原86于2026-09-13T21:27:26Z关闭，本轮开放11→10；原分支和唯一提交保留。 执行以[EXEC_PLAN顶部](../EXEC_PLAN.md)为准。
````

### fragment-7bb3ddf6595075ce9579ac162d02fbd9a39037748243e13944fd214d079fd616

来源：`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:215。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第215行；UTF-8 SHA256 `7bb3ddf6595075ce9579ac162d02fbd9a39037748243e13944fd214d079fd616`。

### fragment-1a911c10e4766936dcf694b02405f26d3e04cd1d2d30041c0325b7a72ad4dff4

来源：`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` added:303；`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:427。

原文已完整保留于 `docs/design/FOUR_GAME_ART_EXECUTION_CHECKLIST_HISTORY_20260913.md` 第303行；UTF-8 SHA256 `1a911c10e4766936dcf694b02405f26d3e04cd1d2d30041c0325b7a72ad4dff4`。

### fragment-41e341bfa3260fd1f686ae9a833cf273e7d256d074e0798e84e8d4c1887b3e7b

来源：`dca5c3a83daaa40d81fbcb0b98ab12f1850e4aca` `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` added:325。

原文已完整保留于 `docs/design/FOUR_GAME_ART_SYNTHESIS_HISTORY_20260913.md` 第325行；UTF-8 SHA256 `41e341bfa3260fd1f686ae9a833cf273e7d256d074e0798e84e8d4c1887b3e7b`。


## PR51分支覆盖补充

上方既有文件行号对应实际采用main `c19e792d4dc1789234aa2b211033537eaf335a65` 的文档树；本分支保留自身历史，因此行号不能当作分支当前位置。缺少的逐提交原文以下补存，原来源/增删身份不变。
