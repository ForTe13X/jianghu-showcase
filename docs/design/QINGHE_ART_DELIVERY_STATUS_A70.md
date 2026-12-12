# 清河美术交付入口 A70

## 当前适用边界（A195，2026-09-13）

A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。本范围已由PR96实际采用，独立审查与交付详情见当前EXEC_PLAN及A195 DELIVERED.json。

两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。

## 原始A70记录（2026-09-07，全文保留）

# 清河美术交付入口 A70

2026-09-07。基线 A68 `0df76b9113011dfa0830e08c63986bb350bbbeb4` / tree `178fa56a8d12f3d5e328d8ce9add8c24fe6d1ce7`。本批将现有美术手册纳入版本管理，并同步 A69 已完成的源派生；未创建新的运行时素材准入规则。

先读 [统一美术方向](FOUR_GAME_ART_SYNTHESIS.md) 和 [执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。实际派发顺序以 [EXEC_PLAN 顶部胶囊](../EXEC_PLAN.md) 为准；完整包准入继续服从 [A68 合同](QINGHE_TOWN_RUNTIME_ADMISSION_A68.md) 与 [skeleton CONTRACT 的 A17 v2](../../godot/labs/skeleton_lab/CONTRACT.md)。手册里的设计顺序和视觉样板顺序分别说明依赖与评审重点，不是两支独立运行队列。

## 已经交付

| 层级 | 精确结果 | 验收边界 |
|---|---|---|
| 概念方向 | [原始方向图与提示词](../../reports/mockups/four_game_synthesis_v1/README.md)随两份手册纳入版本入口；原 PNG SHA256 `670e0b5e879c9b10078277b7ec84ce206efa5abf08e2c28a8bac790b8fda8f6b`。 | 材质/色彩/气质参考，不能切片当运行时资源或玩家证据。 |
| A64 实机 | `8ffbaa30244a68b4d0d05a975c7385a732f7cde9` / tree `558977ddf4ee89ecacb5f3396d649fc14f69440d`已接入十张分层茶棚战斗资源。 | 历史限定实机与测试；本批未重跑。标题拥挤、敌方占位头像、城镇整体风格仍未解决。 |
| A66 R1 原型 | 六组件与场景源组合限定采用；manifest `ffd8dfeb5a14e6fd6e01ed55eded06e71f6e8fae1009a709d97c40081567ef56`。 | 源设计，门口角色遮挡和policy镜头北侧裁切仍在；不是实机。 |
| A69 派生 | `A69_TEAHOUSE_DERIVED_SOURCE_ADOPTED_BOUNDED`：三张256×256源PNG、六张原稿不变；独立source REFUTE与原始尺度视觉等价审查通过。 | `DERIVED_SOURCE_ONLY_NOT_A14_CANDIDATE`。A68-S/Q已完成；完整源/权利/目录及Town运行时尚未采用。 |

A69源根为 `D:/Documents/Dev/Jianghu-outputs/qinghe-a68-teahouse-full-catalog-source/`，`OUTPUT_MANIFEST.json` SHA256 `1fb76b351f28a8ece30ef6e673b3b49c181a6f2751b4341404043ddbec495335`，316成员、1,453,444字节。本批重新核对全部字节/hash及A69封存19成员。采用记录为 `D:/Documents/Dev/Jianghu-outputs/qinghe-a69-coordinator-20260907/FINAL_ADOPTION.json`；旧包不可变。

| 源文件 | SHA256 | 将来完整候选中的既有位置 |
|---|---|---|
| `derived/east_teahouse_exterior.png` | `6ba2d523f2a376872ca47e9a3eb5dce0c18e508dc1251d1e70e1921943415bd1` | `/building_bindings/2/exterior` |
| `derived/east_teahouse_roof.png` | `fd28a1966709b61d955be17b78ffac33c70da593de242c8368126fdaa4658752` | `/building_bindings/2/roof` |
| `derived/east_teahouse_floor_1.png` | `7ecea3fa1b6b6ffd87f1d0c1880d480425bdb2fe296c345191c5d1c499e669df` | `/building_bindings/2/interiors/0` |

三张文件只完成三个预期建筑源输入。其余47张应逐项核定存在性、现行适配、原始来源与独立审查；不能全记成缺失，也不能把老源包直接记成当前通过。

### A70 已定位的具体缺口

完整源定位包为 `D:/Documents/Dev/Jianghu-outputs/qinghe-a70-source-inventory-20260907/`，`OUTPUT_MANIFEST.json` SHA256 `465f22606803729d3b81e72d9e35799f6b9f484b903353f3081c8fc2d2dc4069`。`INVENTORY.json`列出全部50个未来文件路径与57个有序bindings、原始来源/hash和限定审查；这些路径不是已安装资源。该架构清单及其技术适配检查不构成视觉、权利或完整包采用。

- 最早有序缺口是现行六张32×32地形源图，内容区域`[8,8,16,16]`，顺序为terrain、road、water、wall、door、interior。已定位A47五张80×80 Wang源图与A48门过渡图集，它们服务分离A38.2路线，不能直接冒充现行六图。
- 建筑可定位A46的二十张旧源，再以A69替换三张旧茶棚输入；所选十七张旧源加三张新源仅完成有限几何适配检查，仍需当前整体材质与权利核定。
- A16C九个32×48角色与玩家sheet、A16S八个图标和六个HUD源均存在。旧角色身份/现代48×48战斗帧适配、完整方向帧来源，以及图标64×64→当前32×32、HUD96×32→当前40×40的源制作或显式派生尚未闭合。不能静默缩放或继承部分历史权利审查为全量通过。

下一有限源任务面向同一A17消费者，制作上述六个原生地形语义源及原始尺度接缝/地面道路辨识比较。采用现有规格、保留A69像素和几何；可复演recipe、明确来源和独立源/视觉审查后才做源限定采用。旧图集仅作明确标注的方向参考，不隐含裁切/重采样授权。精确基线、路径租约、原始输入、负例与停止线以root封存的`READY_SOURCE_BATON.json`为准；发布该说明不表示作者已启动。

## 消费者、依赖与交付矩阵

未派发项的建议目录均为将来单独租约预留，不代表文件已存在、作者正在工作或运行时写入已授权。

| 工作 | 命名消费者 | 有限交付及依赖 | 当前状态 |
|---|---|---|---|
| 完整Town源包 | `A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR`；Town screen / Journal | 原A14完整50PNG、57有序bindings及A17v2源/权利/目录图。A70清单已定位输入与缺项；下一有限交付为六张现行原生地形源。 | **Ready：六地形源任务。** A69三图完成；完整候选/目录未采用。 |
| 战斗HUD与双方头像原型 | A64茶棚 `SkeletonBattleScreen` 的未来呈现修订，不属于A17 | 建议将来根 `D:/Documents/Dev/Jianghu-outputs/qinghe-battle-hud-identity-prototype/`；`HUD_LAYOUT.md`、`IDENTITY_MATRIX.md`、`SOURCE_INDEX.json`、640×360真实中文控件原型和原尺寸图。后续替换另立运行时合同。 | **未派发、未交付。** 可与Town独立排期，不计入50/57。 |
| 陈羽与阿禾身份对照 | 同一人物的Town精灵、A60战斗精灵和未来头像 | 上述`IDENTITY_MATRIX.md`逐项列发式、主色、肩宽、衣长、腰带、鞋、随身物。`SOURCE_INDEX.json`列实际参与资产的路径/hash、尺寸/枢轴、角色ID、来源/权利和采用范围；原始玩家尺度并排比较。 | **未交付。** 缺头像记`MISSING`，不得以占位图关闭；A69未关闭跨场景身份。 |
| 茶棚材质对照 | A69 Town茶棚源与A64/A63战斗房间 | 建议将来根 `D:/Documents/Dev/Jianghu-outputs/qinghe-teahouse-material-comparison/`；`MATERIAL_MATRIX.md`、`SOURCE_INDEX.json`、`native/`比较图和独立`VISUAL_REVIEW.md`。木/石/布/纸/陶的基础/阴影/高光色与光向；每视图列实际源路径/hash。 | **未派发、未交付。** 未出现材质列缺项；不把战斗像素缩放移植进Town。 |
| 身体动作及配对受击 | 现有自动BattleReport回放 | A60原尺寸/枢轴、真实报告时序；关闭FX的待机/起势/接触/收势、实际目标受击和连续播放。新原画、源采用与运行时分别派发。 | **待后续精确任务。** A69静态图不证明动画节奏。 |
| 连续玩家证据 | 完整采用后的Town/Journal/战斗产品 | 真实Town移动→入口→普通NPC交互→同一自动战斗→后果→返回→保存/冷读档，再商队、生活/恢复、音画。 | **依赖运行时锁定。** 本批不拍摄，Human仍NOT_RUN。 |

矩阵只记录真实资产和当前结论。新头像/角色先形成明确候选输入及独立审查，不以文字表格创建新canon或生产权利。源作者、REFUTE与视觉审查保持独立，root消费精确冻结交付后才更新状态。

## 复用现有生产规格

- Town建筑维持A68的256×256、`[8,8,240,240]`内容区域和实际16px格；完整A17地形/NPC/玩家sheet/life/HUD尺寸、区域、顺序以现有CONTRACT为准。
- 战斗角色维持A60准入48×48单元、`[24,44]`枢轴；战盘50px格与Town16px格不是可互换尺度。概念新比例不自动替换原资源。
- HUD在640×360逻辑尺度使用现有已许可中文字体及真实控件检查；标题/回合/人物卡无重叠，动作区域可见，保持实际回放前缀及结果后完整战报入口。
- 保留A68门/招牌合成、几何、镜头和角色遮挡事实。材质比较不能移动门、碰撞或角色以制造通过；运行时改动另立精确合同。
- A38.2是分离22PNG/100bindings扩展；未来72/157与A17v3尚未合入现行50/57。内嵌门/招牌不能冒充分离输入；旧A61家具HOLD保留。

## 状态与交接

LaneA运行时唤醒条件仍为完整源与当前权利闭合、原A14完整候选、A17有序源闭包、独立全源视觉/权利审查、root采用和完整catalog；production pin当前为空、A1 loader未实现。本文件或原型目录约定不解除条件。

LaneC可在独立有限源租约下推进具体缺项或上述视觉原型。输出存在、几何可装配、源限定审查、完整权利准入、运行时画面和玩家理解分别记录；源合成PASS不表示审美目标已达成。

A70精确SHA/tree、独立审查、文档门、Git/PR及停止状态由 `D:/Documents/Dev/Jianghu-outputs/qinghe-a70-coordinator-20260907/HANDOFF.md` 记录；未封存不声称交付，缺少CI结果不能推断通过。本批全GUT/原生运行时NOT_RUN；整体美术NOT_ESTABLISHED，HUMAN_ACCEPTANCE=NOT_RUN。
