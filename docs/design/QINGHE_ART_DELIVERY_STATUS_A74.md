# 清河美术当前交付入口 A74

## 当前适用边界（A197，2026-09-13）

A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。

历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原A74全文（2026-09-07历史；非当前租约）

# 清河美术当前交付入口 A74

2026-09-07。本次核对美术手册和最新交付，并同步已过时的HUD待制作状态。代码基线 A72 `33cffb80d617227c55b080ae6ff67ff7d7176140` / tree `83cad8cd04e43f665a14c88e50a296e09d2fea91`；七份文档在隔离分支 `codex/qinghe-art-identity-progress-a74` 更新。实际排期以[EXEC_PLAN](../EXEC_PLAN.md)顶部为准。

设计依据：[方向手册](FOUR_GAME_ART_SYNTHESIS.md)、[执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)；历史源定位和消费者见[A70矩阵](QINGHE_ART_DELIVERY_STATUS_A70.md)，A71/A72具体源采用见[A72记录](QINGHE_ART_DELIVERY_STATUS_A72.md)。历史入口的Ready保留当时状态，不能再次派发已完成工作。

## 最新工作与采用范围

| 工作 | 当前结果 | 对玩家画面的含义 |
|---|---|---|
| A69茶棚、A71地形、A72生活图标 | 三张茶棚派生、六张地形、八个图标均完成源限定采用，原独立审查继续有效。 | 源输入已补充；不证明完整Town接入或相应生活玩法完成。 |
| A73六态HUD | A73六态HUD源（normal/focus/pressed/disabled/danger/success）已限定采用，独立源与原始尺度视觉审查通过；作者及审查已STOP。40×40RGBA画布、24×24区域[8,8,24,24]，四边8px九宫格边距相对于裁出的区域。 | 控件底板源已完成；战斗HUD排版、中文控件、焦点行为和头像仍有独立消费者。 |
| A74陈羽/阿禾身份对照 | A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 | 对照只提供制作依据；不新增像素、不计入50/57，也不批准canon、权利或运行时。 |
| A64实机茶棚 | 已有分层房间限定验证。本次重看历史画面，未重新运行游戏。 | 顶部标题和标签拥挤、敌方占位头像仍是未解决问题。 |

### A73精确交付

源根 `D:/Documents/Dev/Jianghu-outputs/qinghe-a73-six-hud-state-source-20260907`；OUTPUT_MANIFEST SHA256 `6ad1b057796eefdb29598121aa153b702d8b13b0797240153e63a9411694a07e`，321成员、1080392字节。独立源审查 `4392964457037740c544187dfe508ddc31c55677645b5dcd4650f976ec35b8fd`；独立原始尺度视觉审查 `9f9641b8a3034a1613d98c42b53914da0c02c62637455773f5f9238a5a3ff107`。采用记录 `D:/Documents/Dev/Jianghu-outputs/qinghe-a73-coordinator-20260907/SOURCE_ADOPTION.json`，SHA256 `35b3af6212de3f125f1612515d0a9754b31ab3a83b19a6629ff086b3702ab6b0`。

原始24×24矩阵、调色板与导出器可复演；旧96×32面板只作参考。展示板的24×24、64×32、88×40样例先裁出区域再做整数最近邻九宫格映射，固定边角保持8px。危险态是闭合三角，成功态是开放上升折线；灰度下独立审查可区分。此结论不证明真实控件可用性或玩家理解。

### A74身份对照

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。

实际Town使用dense32×48陈羽/阿禾sheet；Journal另用旧陈羽sheet；A16C是计划中的A17候选输入；A60战斗使用48×48准入图集和枢轴[24,44]。这些来源必须分别标注，不能把A16C称为当前Town画面。现有陈羽头像是旧参考，阿禾已知头像路径缺失；占位画面不能关闭身份缺项。

逐项比较发式、主色、肩宽、衣长、腰带、鞋和随身物。原始单元的尺寸、来源、角色ID和可核实枢轴必须随图保留；未观察特征记UNKNOWN，缺失记MISSING。代表帧证据不扩张为20/328全帧验收，48→32适配不能静默裁切、缩放、重设枢轴、镜像或改色。

对照根 `D:/Documents/Dev/Jianghu-outputs/qinghe-a74-identity-continuity-20260907`；OUTPUT_MANIFEST SHA256 `93f2fc1d48e35281374c85ab4f3b35050e6f9d1b23039578483150b1e44ab095`。独立源索引/单元审查 manifest `8ca287ca8256ab8674306477bacaa56e1b18a19037fd5d0b57c23d91e2f6335f`，独立原始尺度视觉审查 manifest `479d77098658f894f91b1f40e26d04282cecddf62d3ffb1d0f5c87ce9c7b2c59`。完整差异见该根 `IDENTITY_MATRIX.md`；对照证据通过不表示人物身份已经统一。

本次只检查26个输入、12个原生代表图和四张对照板。A16C将陈羽标为cloth merchant、阿禾标为stout laborer的历史标签作为冲突保留，不覆盖现行player/resident身份。四个A60待机样本的全alpha落在横窗[8,40)，仅是测量；阿禾东向右界正好为40，不能推断走路帧也安全。下一方案所列52个A56源帧为陈羽32个、阿禾20个待机/行走候选；阿禾行走只服务身份连续性参考，不新增A17动画binding，陈羽八个状态仍须显式选择和覆盖。

## Current / Ready / Following

- Current：A73六态HUD源已完成；A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 root负责七份进度/手册文档，文档独立REFUTE与Git发布以最终handoff为准。
- Ready：下一有限任务是陈羽/阿禾来源选择与32×48适配方案：核对52个既有待机/行走源帧的来源、边界和枢轴，显式处置旧A16候选；裁切、重画和新头像须另立租约。 精确下一租约须消费A74最终handoff/READY_SOURCE_BATON并核对基线、所有者和新输出目录；说明文字不启动作者。
- Following：其余居民身份、完整玩家方向帧来源、茶棚与建筑材质和完整权利；战斗HUD排版及新头像仍是独立交付，不计入Town50/57。
- Blocker：完整50PNG/57bindings的source/rights/catalog仍未闭合，A17 production pin为空、A1 loader未实现。A38.2分离22/100与未来72/157仍独立；局部源采用不释放运行时。整体美术NOT_ESTABLISHED，Human NOT_RUN。 唤醒运行时需要完整候选、有序源闭包、独立全源视觉/权利审查、root采用和完整catalog。

Town接合地面亮度边界、外围旧道路/角色风格、门口遮挡和北侧屋顶裁切仍未在本批关闭。A61家具HOLD不变。A64历史GUT/实机未重跑，完整旅程、冷读档、商队生活、音画与真实玩家验收尚未建立。

## 交接与检查

本Git批次只同步七份文档，不安装A73源图或改变runtime、几何、API、schema、reducer、RNG、save。共享文档及Git/PR由root单独负责；源作者、源REFUTE、视觉与文档REFUTE各自独立。最终SHA/tree、文档检查、Git保全、DraftPR和STOP见 `D:/Documents/Dev/Jianghu-outputs/qinghe-a74-coordinator-20260907/HANDOFF.md`；未封存不推断发布，GitHub无checks/reviews不记成通过。
