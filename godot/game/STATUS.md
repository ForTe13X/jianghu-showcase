# 当前开发 — 竹道人物朝向与动作回退

Updated 2026-10-22。活动根为 `godot/`；`standalone/` 独立保留。[愿景](../../PROJECT_CHARTER.md)、[战斗体验](../../docs/design/COMBAT_DEFAULT_ONE_PAGE.md)、[世界接口](../labs/skeleton_lab/CONTRACT.md)。

## 当前棒：锁定朝向与可信动作回退

- 延续[整屏参考V2](E:/Jianghu/design_review/bamboo_battle_readability_20261022_v1/BAMBOO_BATTLE_READABILITY_REFERENCE_V2.png)。新增只读`BambooBattleArt`：起手／出招／收势跟随真实锁定方向，普通步行跟随获准边，闲置跟随实际朝向；模型实际消费对应像素、区域与脚点。动作使用combat_tick，普通移动含终局排空使用spatial_tick。战斗、RNG、牌序、几何、世界、存档和结算规则未改。[接口](battle/BAMBOO_FIELD_RT_CONTRACT.md)。
- 基础手击复用现有四向掌击姿态，不借用寒潭掌效果。飞刀／横扫等缺失动作仍用真实四向站姿；敌方新增八张原始PixelLab四向闲置图，行走及多数动作保持明确静帧回退，仅匹配西向生效动作沿用旧西向攻击。倒地保留原单向来源，不镜像补造。原始PNG与许可／来源见[清单](../labs/combat_rt_lab/assets/bamboo_actor_facing_v1/PROVENANCE.json)；方向／武器不一致的主角候选保留于外置拒收目录，没有进入运行素材。
- [Q2定向检查](E:/Jianghu/validation/bamboo_action_facing_20261022_v1/qualification_v2/receipt.json)闭合通过：8PNG定向导入、4脚本编译、完整Art7／Session10／Model7／MainBridge11／Cues8，共43例／5,264例内断言（含fixture5,275）。复用既有导入缓存，源码／缓存未变、所属进程关闭、Godot与Blender为空；不是冷导入或全量回归。四向真实Step基础动作和展示探针分别标明fixture边界，不作为真人输入。
- [原生V2恢复证据](E:/Jianghu/evidence/bamboo_action_facing_20261022_v1/native_v3/recovered_receipt_v2.json)闭合通过：两条保留1280流程＋两条新640流程，各接敌／保存1,068帧及独立续战／终局／一次结算／返回1,750帧，共5,636帧。六次观察器编译保留，26次完成的1280后处理复用＋122次新检查；四条canonical均与精确旧基线一致。初态是公开seed91安排测试存档，随后仅普通合成键鼠／手柄事件；不是自然旅行、真人或实体手柄。交互观测焦点通过，不推断窗口创建以来的连续OS焦点。
- [中文完整对照片](E:/Jianghu/evidence/bamboo_action_facing_20261022_v1/media_recovery_v2/bamboo_action_facing_zh.mp4)／[收据](E:/Jianghu/evidence/bamboo_action_facing_20261022_v1/media_recovery_v2/receipt.json)闭合通过：5,636原帧各一次、1×／60Hz／93.933秒，三处进程衔接明示，640保持1倍居中，下加160px说明带。4段完整Edge7.3.1／Yunxi／+0%旁白、66组原始／成片样本、完整AV及视频PTS／48kHz音频时钟通过；实测原生PCM为零，音轨仅旁白。
- Root实际观察[8张原生PNG](E:/Jianghu/validation/bamboo_action_facing_20261022_v1/ROOT_NATIVE_VISUAL_REVIEW_V1.json)和[6张成片PNG](E:/Jianghu/validation/bamboo_action_facing_20261022_v1/ROOT_MEDIA_VISUAL_REVIEW_V1.json)。左向姿态、正面基础掌势与敌方背向站姿连贯，HUD／牌列／徽签可读；近身重叠与前景竹干仍遮部分下身。静帧观察不验收完整动作、全片观看／听音、ASR、真人手感／平衡、实体手柄、性能或最终美术；B01人工时序／架势hold保留。
- 自动追逐仍未解决。[来源审查](E:/Jianghu/validation/bamboo_action_facing_20261022_v1/AUTOCHASE_SOURCE_AUDIT_V1.md)确认当前flat分支不经过旧绕行修复；[下一实验建议](E:/Jianghu/validation/bamboo_action_facing_20261022_v1/AUTOCHASE_NEXT_EXPERIMENT_REVIEW_V1.md)是只读假说，诊断脚本尚未运行。新策略必须保留旧待续战斗／重放来源，不能静改旧策略。
- 早期导入／焦点失败、监督程序中断、640录像目录失败及修复均保留于[本轮交付](E:/Jianghu/validation/bamboo_action_facing_20261022_v1/DELIVERY.md)。最终提交绑定单独核验运行字节、Git来源JSON换行规范化与最后状态文档；不声称文档编辑后重录。全项目继续。

## 上轮：战斗亭顶与平面招式提示已验证

- 先生成[整屏理想参考V2](E:/Jianghu/design_review/bamboo_battle_readability_20261022_v1/BAMBOO_BATTLE_READABILITY_REFERENCE_V2.png)，再实现本轮展示。参考仅提供构图与气氛，不作为规则或运行素材；[提示词](E:/Jianghu/design_review/bamboo_battle_readability_20261022_v1/IMAGEGEN_V2_PROMPT.txt)保留。沿用PR172地表、至少1px抗锯齿格线与32px镜头；模型、H0V6几何、29锚点、光照、世界、RNG、存档与结算未改。
- 战斗所属模型全程将精确亭顶设为不透明shadows-only，露出地面与敌方路线，保留柱、凳和阴影；探索仍用独立的原来源覆盖让视。新增只读平面投影：真实锁定目标／四邻格的开放近战角标、方正起手意图线、实际账本弹道，以及紧凑的起手／破招窗／出招／收势／受制签与进度。破招窗不保证成功；普通移动落格仍非轻功。徽签避让人物、倒地身体和牌列，拥挤时选最少遮挡位置。[接口](battle/BAMBOO_FIELD_RT_CONTRACT.md)。
- [Q3定向检查](E:/Jianghu/validation/bamboo_battle_readability_20261022_v1/qualification_v3/receipt.json)闭合通过：4脚本编译、完整ModelView7／Session9／MainBridge11／Cues8，共35例／1,772例内断言（含fixture1,783）。复用精确Grid导入缓存；源码与缓存未变、所属进程关闭、引擎与Blender余量为空；未重做冷导入或全量回归。新真实来源轨迹通过普通选牌／出招，绑定实际action_started、projectile_spawned及同一弹道的接触／消失；展示查询不写状态。
- [原生与后处理证据](E:/Jianghu/evidence/bamboo_battle_readability_20261022_v1/native_v1/recovered_receipt_v1.json)闭合通过：6观察器编译、1280／640各新接敌至保存1,068帧，独立进程续战至终局／一次结算／来源返回1,750帧；四条canonical与精确旧基线一致。初态是公开seed91安排测试存档，随后仅普通合成输入；不是自然旅行或真人／实体手柄。首轮后处理因FFmpeg警告失败；原四次GUI与52次有效codec保留，新补60次零警告抽帧／RGBA解码，不重跑引擎或改写原失败。[Root观察](E:/Jianghu/validation/bamboo_battle_readability_20261022_v1/ROOT_NATIVE_VISUAL_REVIEW_V1.json)限4张原生PNG与10张录像中心帧，覆盖两尺寸五类提示；不把_process邻帧当作精确物理／像素一一对应。
- [中文完整对照片](E:/Jianghu/evidence/bamboo_battle_readability_20261022_v1/media_v1/bamboo_battle_readability_zh.mp4)／[收据](E:/Jianghu/evidence/bamboo_battle_readability_20261022_v1/media_v1/receipt.json)：5,636原帧各一次、1×／60Hz／93.933秒，三处真实进程衔接明确标注；640保持1倍居中，下加160px字幕带。4段完整Edge7.3.1／zh-CN-YunxiNeural／+0%旁白、48组配对、完整AV及视频PTS／48kHz音频时钟通过；实测原生PCM为零，音轨仅旁白。[Root观察](E:/Jianghu/validation/bamboo_battle_readability_20261022_v1/ROOT_MEDIA_VISUAL_REVIEW_V1.json)限6张成片PNG；未做全片观看、听音或ASR。
- 上轮原始观察：部分攻击静帧朝向与实际瞄准不同，前景竹干可遮身体，地形仍低于参考完成度。另有[固定spawn全自动诊断](E:/Jianghu/validation/bamboo_battle_readability_20261022_v1/AUTOCHASE_FOLLOWUP_V1.md)：前1,795个ACTION tick出现174次移动、0次出招；改为手动站位则有真实NPC出招。本轮未改AI策略，不能声称该追逐问题已解决。该历史建议的朝向部分已由顶部本轮推进；移动目标追逐继续调查；真人时序／平衡、实体手柄、性能／LOD与最终美术未验收，B01人工时序／架势hold保留。
- 首次编译／轨迹测试失败、后处理失败、修复与提交／PR身份见[本轮交付](E:/Jianghu/validation/bamboo_battle_readability_20261022_v1/DELIVERY.md)。[PR172地表交付](E:/Jianghu/validation/bamboo_ground_refinement_20261022_v1/DELIVERY.md)保留原证据身份；本轮未替换其模型或材质。全项目继续。

## 当前实现：实景战斗、冷恢复与来源返回

- 当前丰富构筑六角世界的竹道 `engage`／`wild_engage` 和旅行伏击使用同一实时来源；旧方格及旧构筑六角消费者保留原结算。Main拥有固定步探索、巡逻与visit保存；理招暂停、待续战斗、结算和来源落脚共享该来源。[接口](battle/BAMBOO_FIELD_RT_CONTRACT.md)。
- 战盘从连续场景阻挡、实际角色脚点与连接路线投影。默认39×30／1,170格，保持4,096格上限；整格保守阻挡不等同探索点碰撞。当前仅H0，选入追风纵会在分配尝试／随机数前明确拒绝。Save23／active14／receipt13保留旧档身份，普通敌方按新尝试重建；没有新增野外常驻NPC伤势或死亡。
- [精确提交Q5](E:/Jianghu/validation/bamboo_world_realtime_20261021_v1/qualification_v5/receipt.json) CLOSED PASS：运行源码`6f6f027d`，全新冷导入、5静态门槛、33脚本编译、5诊断canary及完整327套件／4,889例／485,126例内断言。GUT汇总485,700包含fixture断言；不与先前定向检查相加。来源未变，所属进程全部关闭，剩余引擎为空。SaveManager完整73／73和三个旧实时哈希套件2／2、9／9、12／12通过。
- [原生V2](E:/Jianghu/evidence/bamboo_world_realtime_20261021_v1/native_q5_v2/receipt.json) CLOSED PASS：实际Main接敌、图标理招／详情／撤回重选、方向移动、Y换牌、X出招与待续保存1,068帧；独立冷续1,750帧、再独立Continue104帧；另有独立640流程1,068帧。实录脚本在tick1,237取胜，实际终局、一次结算与现场返回通过；本次未走药品恢复分支。初态为公开seed91的安排测试存档，随后仅普通合成键鼠／手柄事件，不代表自然旅行、真人或实体手柄验收。
- [中文成片](E:/Jianghu/evidence/bamboo_world_realtime_20261021_v1/media_q5_v1/media_receipt.json) CLOSED PASS：2,922原帧各一次、1×／60Hz／48.7秒，两处进程衔接明确保留；11段字幕、4段完整Edge7.3.1／zh-CN-YunxiNeural／+0%旁白。17组原始／成片样本、完整AV解码、视频PTS与48kHz音频时钟通过；原生PCM实测为零，音轨仅旁白。
- Root仅观察[10张原生PNG](E:/Jianghu/validation/bamboo_world_realtime_20261021_v1/ROOT_NATIVE_Q5_V2_VISUAL_REVIEW_V1.json)和[5张成片PNG](E:/Jianghu/validation/bamboo_world_realtime_20261021_v1/ROOT_MEDIA_Q5_V1_VISUAL_REVIEW_V1.json)。理招与队列可读；紧镜头裁切远敌、亭顶占视野、起手／落点提示粗糙、地面与道具稀疏、缺失动作静帧回退仍低于[理想参考V2](E:/Jianghu/design_review/bamboo_world_realtime_20261021_v1/BAMBOO_RT_LIVE_REFERENCE_V2.png)。未验收最终美术、真人手感／平衡、性能、全片观看／听音或ASR；效果图像素未进入运行素材。
- Q3／Q4、早期原生与工具失败、旧发布JSON字节来源及版本化修复均保留于[交付记录](E:/Jianghu/validation/bamboo_world_realtime_20261021_v1/DELIVERY.md)。最终文档桥接、提交与PR身份也由该记录统一维护；不因修改状态说明声称另跑引擎或重录。
- 本节保留PR170来源接入的原始证据身份；本轮展示检查与下一步见顶部。全项目继续。

## 上轮交付：竹道连续场景与交互修复

- 竹道采用独立H0V6来源：石亭、药坡、山祠、竹林与三处过水路线连成一片；保持既有三地点、十一动作、三名角色及巡逻、守路人室内、有限采集和东郊接边。亭内可在实际柱脚与石凳之间通行；药坡、山祠不再继承寺庙围墙。
- 东郊与竹道共用展示内核，各自校验布局、模型与锚点；换图退役旧视口。人物仍使用实际朝向／动作帧与获准脚点。竹道普通屋舍绑定自己的来源，Q／R3私人检视仍限东郊。
- 原生V1已退回：亭顶多层半透明产生条纹，照明过亮；移动NPC每帧反复切换按钮可见性还会丢失真实鼠标释放。现仅对获准的竹道亭顶做保留阴影的不透明让视，离开后恢复原模式；竹道灯光暂定环境0.20／日光0.40。按钮只在可见性确实变化时切换。东郊0.32淡出与屋舍0.45淡出保留。
- [Q6](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/qualification_v6/receipt.json) CLOSED PASS：精确Q4已导入副本与资源缓存上覆盖六份已审查脚本；六次新编译、七个新完整套件，75例／3,779断言。五项诊断canary与既有冷导入仅作复核支持，不计入新套件；Q4的163例／46,004断言是历史基线。本轮没有重做冷导入，也不是全量回归。
- [实际公开模板V4](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/public_template_compare_v4/receipt.json)绑定Q4：19份实际引擎导出中，除竹道外18份（含东郊）精确一致。随后Q6承接六份展示／交互与测试脚本差异；这不是Q6新模板导出，V4保留其Q4版本边界。
- [原生V2](E:/Jianghu/evidence/bamboo_continuous_scene_20261021_v1/native_v2/receipt.json) CLOSED PASS：实际Main完整流程5,241帧／87.35秒、25张PNG与22个里程碑；冷启动109帧／2张PNG，独立640流程2,281帧／13张PNG与11个里程碑。覆盖石亭、采药人问路、屋内札记／来源返回、有限采集、药坡／山祠、实际往返接边与保存。输入为普通合成键鼠；未启用竹道Q检视，未演示战斗。
- [中文成片](E:/Jianghu/evidence/bamboo_continuous_scene_20261021_v1/media_v1/media_receipt.json) CLOSED PASS：5,241原帧各一次、1×／60Hz、87.35秒；1280×720游戏画面下加160像素字幕带。8段完整Edge7.3.1／zh-CN-YunxiNeural／+0%旁白，21组配对样本检查，原始与最终全AV解码、视频PTS及48kHz音频时钟通过。原生PCM逐样本为零，音轨仅旁白；未全片观看、听音或做ASR。
- Root只观察[10张完整原生PNG](E:/Jianghu/design_review/bamboo_continuous_scene_20261021_v1/ROOT_NATIVE_V2_VISUAL_REVIEW_V1.json)、[3张640原图](E:/Jianghu/design_review/bamboo_continuous_scene_20261021_v1/ROOT_NATIVE_V2_SHORT640_REVIEW_V1.json)和[5张成片PNG](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/ROOT_MEDIA_VISUAL_REVIEW_V1.json)。仍保留亭地面过暗、铺地／药床规则化、山祠偏暗、随身镜头裁切屋顶、札记标记遮住人物上身，以及竹道／东郊色彩与亮度突变；屋内仍是既有2D回退。上述观察不等于最终美术验收。
- 提交前以通过[文档桥接](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/post_validation_docs_after_v3/receipt.json)为交付门槛，本次文档编辑未重录；完整收据与PR身份见[本轮交付](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/DELIVERY.md)。
- 失败候选、Q1／Q2／Q3与原生V1收据保留。竹道伏击仍走兼容路径；本轮没有新增实时遭遇、文明作息或战斗结算。B01人工时序与架势hold保留，完整项目目标仍在推进。

## 保留的东郊阶段实现

- 东郊采用统一可编辑Blender场景：3072×2048来源空间内包含农田、林带、驿院、两座桥和既有守路人屋舍。北上东右、零偏航的正交2.5D机位；场景、屋舍与实际人物共用深度缓冲，人物保持既有朝向／步行／奔跑帧。
- 来源布局显式定义树干、田床、围墙、门与水域阻挡；可走表面统一H0，公共路线按脚点中心线定义。东郊与竹道分别采用显式来源布局，其余17份野外模板保持原路径。没有新增高差、轻功、地表成本、服务、NPC、战斗或奖励。
- Q／R3在真实屋门开启独立暂停检视；转向／缩放、失焦关闭、方向释放、真实屋内／札记／返回沿用原接口。失效／隐藏／退树关闭所属视口。载入失败回退仍遵守同一来源碰撞。
- 普通探索隐藏重复地点标签，交互点使用小型透明底标记；概览与回退仍显示标签。人物脚点增加本地柔和接触阴影。命中区域与方向控制不变。
- Main、World计划、Reducer与磁盘CAS继续拥有时钟、世界／RNG／存档、资源／犯罪和一次性结算。模型、阴影、镜头与标记仅有展示权。

## 保留的东郊阶段证据

[东郊阶段交付](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/DELIVERY.md)记录该阶段源码、严格检查、原生流程、媒体与PR身份。收据绑定各自精确版本，旧通过不认证新资产。

- [Q7基线](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/qualification_v7/receipt.json)：16个相关完整套件、163例／128,734断言；包含明确记录的先前闭合套件复用，不是全量回归。此后修改了路痕／地面材质、人物阴影及标记／标签。
- [实际公开模板对比](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/public_template_compare_v1/receipt.json)：相同引擎导出的19份模板中，仅东郊改变，其他18份精确一致。
- 首次完整Main轨迹运行通过，但实际画面暴露出深色双轨、地面过亮和标记遮挡；[原生V1](E:/Jianghu/evidence/eastern_fields_cohesive_scene_20261021_v1/native_v1/ROOT_CLOSED_VISUAL_REWORK_V1.json)已闭合并停止于美术返工。其cold／640及媒体资格未完成，没有提升为最终验收。
- [Q8](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/qualification_v8/receipt.json) CLOSED PASS：全新冷导入、5脚本编译、7个相关完整套件，85例／6,797断言。先前5项诊断canary按精确版本复核复用，不计入新套件数；不是全量回归。
- [原生V2](E:/Jianghu/evidence/eastern_fields_cohesive_scene_20261021_v1/native_v2/receipt.json) CLOSED PASS：实际Main完整往返7,474帧／124.5667秒，有限粮房、两座桥、驿院、检视／方向释放、原室内／札记／返回／保存；独立冷启动资源与世界一致，另采640×360真实交互。
- [中文成片](E:/Jianghu/evidence/eastern_fields_cohesive_scene_20261021_v1/media_v2/media_receipt.json) CLOSED PASS：7,474原帧各一次、1×／60Hz，完整1280×720下加160像素字幕带；8段完整Edge旁白，原始与最终全AV解码、视频PTS及48kHz音频时钟通过。原生PCM实测为零，音轨仅旁白。
- Root观察[10张原生PNG](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/ROOT_NATIVE_VISUAL_REVIEW_V2.json)与[5张成片PNG](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/ROOT_MEDIA_VISUAL_REVIEW_V2.json)，未做全片观看／听音。最终仅补证据说明；[文档桥接](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/post_validation_docs_v2/receipt.json)确认运行源码／资产与Q8一致，未声称文档修改后重录。

## 来源与下一步

[竹道可编辑源](../../art/bamboo_road_model_v1/README.md)、[竹道运行清单](../labs/skeleton_lab/assets/bamboo_road_model_v1/ASSET_MANIFEST.md)，以及[东郊可编辑源](../../art/eastern_fields_model_v1/README.md)、[东郊运行清单](../labs/skeleton_lab/assets/eastern_fields_model_v1/ASSET_MANIFEST.md)保留模型、烘焙图、精确哈希与许可边界；效果图仅用于规划，没有采样为运行素材。当前场景仍是有限内容原型；更丰富农事、镇区／战场重建、文明／关系行为与更多互惠接边继续推进。缺失动作保留明确静帧回退。

实体手柄、人工战斗时序／平衡、性能／LOD、全片听音／ASR与最终美术均未验收；录像时长不证明FPS。B01人工时序与架势hold保留。首对竹道东口↔东郊西口已接通，真正长途商队尚未完成。

## 保留基线

[PR167屋舍交付](E:/Jianghu/validation/keeper_hut_model_binding_20261021_v1/DELIVERY.md)、[PR166本地Klein](E:/Jianghu/validation/permissive_klein_frontend_20261020_v1/DELIVERY.md)、[PR165字体／配色／上下文](E:/Jianghu/validation/compact_world_context_20261019_v1/DELIVERY.md)、[物理接边](E:/Jianghu/validation/adjacent_field_edge_20261019_v1/DELIVERY.md)、[四海客栈](E:/Jianghu/validation/sihai_live_inn_20261019_v1/DELIVERY.md)、[D01理招](E:/Jianghu/validation/d01_compact_draft_20261019_v1/DELIVERY.md)。旧证据保留原版本限制。

[Tripo外置工具](E:/Jianghu/design_review/tripo_asset_production_20261021_v1/README.md)国际站授权及健康检查已完成；实际Studio→Bridge传送与云端资产准入未验证，没有生成云端资产或消耗生成额度。
