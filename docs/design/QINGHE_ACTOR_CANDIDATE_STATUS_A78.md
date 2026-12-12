# A78：人物候选与美术交付进度

## 当前适用边界（A199，2026-09-13）

A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。

A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原A78全文（2026-09-08历史；非当前租约）

# A78：人物候选与美术交付进度

2026-09-08。基线A76 HEAD `442e1fda71744b3f828cd6fee09fe7ee2613dd34` / tree `e424d8685b10e96af3758d5027d4b1b6e35ab120`。本批root在`codex/qinghe-actor-progress-a78`只同步七份进度文档；最终独立文档审查、SHA/tree/PR与STOP以A78协调者封包为准。

设计方向见[美术方向](FOUR_GAME_ART_SYNTHESIS.md)与[执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)。[A76原始来源准入](QINGHE_SOURCE_ELIGIBILITY_A76.md)作为历史权限依据保留，其“三图未生成”是发布时事实；当前结果以本文为准。消费者仍为现有A17完整Town源组装，战斗HUD/新头像另行交付。

## 最新实际结果

A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。

来源根：`D:/Documents/Dev/Jianghu-outputs/qinghe-a77-modern-town-actors-20260907`。完整`OUTPUT_MANIFEST.json` SHA `9a212ab88338f37522455dc2163d25718a440483e406df8992c16852cd82e22d`，111成员/1,859,977字节；21原始输入、两次复演、预览与对照板是证据，不计为额外运行时资产。

| 实际资产 | 大小 | PNG SHA256 | RGBA SHA256 |
|---|---|---|---|
| `actors/chen_yu_silhouette.png` | 32×48 | `aae093207afd80033eba76e2f0eae39552b3a3323d8305ff5d27a492fb057aca` | `f81a5422862be3ceefe756374d882bfd33fc28675fa887f26af15bf7cbc5af2a` |
| `actors/a_he.png` | 32×48 | `5b6a252147f672ca0126d2f3b357d516b563b6289921c4e28258eb06fb4949ab` | `8254480a48005a0855c2d16f5767f35241fe297056bf53077cdaba30974cd84c` |
| `actors/chen_yu_idle_walk.png` | 128×384 | `39c8074406a373b30d3353d7e224c36a3e77dcf97ca96a9095d0056c209449a8` | `cd7e166f4db32758695f483576fc7574873e3490e2485ef1c0722d17750e7e48` |

实际变换仍只有`dst(x,y)=src(x+8,y)`：源窗xywh[8,0,32,48]，dy=0，pivot[24,44]→[16,44]。保留全部RGBA、随身轮廓和接触阴影，不重采样、重绘、改色或新镜像。21唯一源对应22次单元使用。陈羽south idle同时用于静态和sheet；阿禾只交付south idle静态，不增加动画binding或第十角色。

sheet为4列×8行：idle down/left/right/up各1帧0ms、只用第0列；walk down/left/right/up各4帧120ms，名义循环480ms。12个未使用idle单元全零RGBA。未选陈羽12idle和阿禾19参考帧仍保留。以上参数经A77技术审查确认；当时实际播放尚未验收，现由下面A78新证据补齐。

## 独立审查与 root 处置

| 证据 | 精确结果 | 边界 |
|---|---|---|
| 作者检查 | 21raw/22uses/3PNG；两次新目录复演各12项一致，25实际负例拒绝。 | 作者实现证据，不替代独立结论。 |
| 独立技术REFUTE | manifest `ea8ec4ba5e43b01f29ad5d3076286d08e04177dcd98c52279ae1b1cb9f648742`，43成员/524,226字节。52,224目标像素与48,384原始像素、20使用/12零单元、8状态/pivot/timing一致；两次独立复演各12文件字节一致；30候选与3预览代码实际反例拒绝。 | 预览实际JS在mock DOM/受控时钟下17状态检查通过，仅代码取帧证据，未打开真实浏览器。 |
| 独立静态视觉 | manifest `a8d15905876de8c84014ebc3be0cbd9afada5af6cf9068e0ec0893ad7c250ea2`，20成员/109,460字节。6次实际原尺寸查看：3素材和3个完整背景板，共66组源/派生对照。 | 静态限定PASS，无可见裁切损失；深背景头发、鞋、阴影和背侧道具低对比仍待场景验证。 |
| A77实际动画（历史） | **BLOCKED_INFRA / NOT_ESTABLISHED**，0时序视图，未观察真实帧推进/回环、缩放或调度间隔。 | 不签完整native-animation PASS，不把静态图、HTML存在或名义120ms时长算实播。 |
| A77 root决定（历史） | `FINAL_ADOPTION.json` SHA `96d281f8f139cb787d89843a1093ff8a747bea7fdd2c7655dbf340621ac27162`。 | 采用技术/静态证据，完整三图来源采用DEFERRED；候选不重绘，权限/运行时门不豁免。 |

## A78新增真实原生动画证据与限定采用

独立原生审查封包`OUTPUT_MANIFEST.json` SHA `5cff1c863c28746a33e348b681464b3bfd242531e9363f814f48ed3f33e23059`，54成员/28,656,706字节；[实际审查报告](../../../Jianghu-outputs/qinghe-a78-native-animation-20260908/REVIEW.md)与包内适配器、窗口映射、原始帧和时序记录共同约束结论。当前heartbeat明确支持唯一真实Godot窗口采集，本轮独立审查在新的outputs目录建立source viewer，只读同一A77三图和原始帧；未重画、未接入游戏，也未访问被停止的Chrome预览。

先以受支持原生工具确认唯一Godot窗口，再按该确切窗口标题保存1000×720真实原分辨率录制。原工具669×506缩小视图只作补充，不能冒充1×。实际原分辨率查看7次；三秒真实录制含153帧、26个采集调度掉帧，3,672组原图/派生配对一致；实际行走和暂停步进均观察到03→00。名义120ms与引擎/录像采样分别记录，不声称每帧物理呈现恰好120ms或长期性能通过。

root重新消费完整封包并核对适配器与实际帧后，限定采用同一三张派生来源。处置文件为`D:/Documents/Dev/Jianghu-outputs/qinghe-a78-coordinator-20260908/NATIVE_ANIMATION_DISPOSITION.json`，SHA `3610b85fc3ab90c5d989c85514cd92deba9ec1344b1fb055875f568c2fcf7eae`。A77当时的0时序观察及暂缓处置保留为历史事实；A78的新独立证据完成其未过的实际动画门。不是把静态/DOM或名义时长升级为播放证明，也不扩大A76权限范围。

这里的PASS仅覆盖源查看器的四向动画与原图/派生连续性。真实纹理场景中的深色头发、鞋、阴影与道具可读性仍待验证；Town/Journal/battle身份仍HOLD/MISMATCH、阿禾头像MISSING、full50/57 OPEN、production pin EMPTY、A1 loader ABSENT、整体美术NOT_ESTABLISHED、Human NOT_RUN。

完整A77协调封包`HANDOFF_MANIFEST.json` SHA `a10b4e8fa6b4fbfad68866d79b97cb51196266fc764b0f304b7c7c679e37a3d1`，43成员/2,604,019字节。A77作者和审查角色已STOP；本A78另发一个独立原生source动画审查租约并完成封存，未发新源像素或运行时作者。

[候选使用说明](../../../Jianghu-outputs/qinghe-a77-modern-town-actors-20260907/README.md)、[原尺寸对照板](../../../Jianghu-outputs/qinghe-a77-modern-town-actors-20260907/native/COMPARISON_LIGHT_1x.png)、[技术报告](../../../Jianghu-outputs/qinghe-a77-actor-refute-20260907/TECHNICAL_REFUTE_REPORT.md)、[视觉报告](../../../Jianghu-outputs/qinghe-a77-actor-visual-20260907/REVIEW.md)、[root检查与处置](../../../Jianghu-outputs/qinghe-a77-coordinator-20260907/MANUAL_LATEST_WORK_REVIEW.md)保留精确范围。

## A77历史阻塞与当前后续

A77 CUA返回无可用浏览器/应用；官方原生fallback随后被自动安全审查停止，原因是无法可靠确认Windows Chrome当前URL。操作结果不明，未建立预览打开/播放证据；所有UI操作停止，自有8877服务器已关闭。该浏览器路径未被重试或绕过；A78通过明确受支持的唯一原生Godot窗口另取新证据。

三图制作及限定技术/静态/原生动画审查已完成，不再派发同一制作或重复验收。下一有限源工作为云裳布庄四张既有224×240输入的原尺寸材质/光向与来源对照，明确逐项保留或修订依据；另立fresh outputs-only租约，保持当前几何与权限。 原生审查与root采用已完成，下一任务不得重开同一动画检查；实际新素材/场景变更仍须自己的精确审查。

已定位的17个旧建筑和7个其余居民输入仍待当前材质/身份/完整权利核定；可另立不依赖动画工具的有限源审查。战斗HUD/新头像和茶棚材质对照是独立消费者，不计入Town50/57。 A77的`NEXT_REMAINING_SOURCE_INPUTS.json`依据已封存A70的50文件/57有序bindings定位，并再次核对24个槽位的25个既有source pin；这些来源存在但不等于当前完整视觉/权利采用。其余角色不能无检查地套用陈羽/阿禾裁窗；新来源选择或制作需明确输入与单独租约。

A69三茶棚、A71六地形、A72八生活图标、A73六态HUD、A74身份对照、A75适配和A76限定原始源准入均保留完成范围。阿禾头像、茶棚材质对照、战斗HUD标题/真实中文控件仍未交付；地面接合、旧路/NPC风格、门口遮挡、屋顶裁切和实际纹理背景可读性未解决。

完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、Human NOT_RUN；A38.2独立未合并，历史A61 HOLD保留。 原始输入eligible、实际候选通过、完整来源权利/目录采用、运行时和Human分别验收。保留全部既有A76许可限制、A16历史收据、9角色/8状态和canonical位置；无新增法律权利判断或Human-only审批。本文不改像素、运行时、core/reducer/RNG/save/crime/Report、geometry/camera或自动战斗语义，不重跑全GUT、实机、保存冷读档、商队或音画。

本批文档编写、独立审查、提交与发布分别记录于 `D:/Documents/Dev/Jianghu-outputs/qinghe-a78-coordinator-20260908/HANDOFF.md`；无GitHub检查结果不能推断CI通过，未封存不能推断发布。
