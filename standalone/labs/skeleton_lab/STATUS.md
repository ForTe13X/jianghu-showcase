# skeleton_lab STATUS

> 最后更新：2026-09-20。清河镇 v3 美术重制（PixelLab 资产工厂，参考 Wandering Sword / Tale of Wuxia）：地形、建筑、场景物件、室内剖面、48px 角色、HUD 框体、运河高差与交互焦点提示。分支 `claude/qinghe-town-art-pass`，提交 037b9f1 / adb2663 / 0cfeacf / bdfbd70；随后修复旧版 v1 战场单位堆叠、战盘标题遮挡，为全部遭遇身份补齐像素战斗精灵，并重排旧版棋盘（正方格、1:1 精灵、侧栏单位卡）。

## 已知问题

- ENCOUNTER-REGION-BLUEPRINT-V1：后续遭遇地图先通过 `docs/design/QINGHE_ENCOUNTER_REGION_BLUEPRINT_V1.md` 与配套 1672×941 概念图冻结视觉锚点，再开始 PixelLab 生产和运行时排布。首张蓝图明确 2048×1152 / 32×18 原子格、中央原生地标区、南北主路、竹林/田野两条回环、湿地与岩坡风险口袋、线索/采集/藏物/巡逻/战斗间距，以及 world/region/encounter 三档读法。概念图仅作布局证据，不得切图进入运行时；下一步先按蓝图生产道路转角/分叉、湿地、田野、崖阶和小型标记 PixelLab 套件。

- DISTINCT-ENCOUNTER-BIOMES-V9：六张 2048×1152 遭遇区域不再共用同一条外围布局；竹林古道、破庙林地、黑风寨山麓、废镖局田野、乱葬湿地、石佛崖道分别声明道路位置、克制地表色调、PixelLab 林冠/竹丛/岩石/池塘/农舍组合与稳定路缘密度。每地新增一名外围巡逻敌人和三项区域坐标活动（线索、采集/藏物、交战）；采集仍复用该 atomic tile 唯一资源池与冷却账本，交战仍复用该 tile 已登记 encounter，外围坐标、巡逻和警觉不入存档、不消费 RNG。证据 `encounter_bamboo_outer_biome_v12.png` / `encounter_temple_outer_biome_v12.png`；下一步应增加道路分叉/跨区域出口和每种生境专属的小型物件组，避免仅靠同一五件资产表达全部地貌。

- TOWN-SCALE-ENCOUNTER-REGIONS-V8：六张遭遇模板扩展为 2048×1152 可步行局部区域，688×384 PixelLab Pro 地标图保持原生 1:1 并嵌在区域中央。新的 64px PixelLab Pro 林地/土路 Wang 图集、透明竹林/林冠/岩石/池塘/农舍资产组成外围道路、生境与村落边缘；模板 seed 只决定瞬态摆放，不消费 RNG。WASD/方向键、镜头、结构与环境碰撞、58px 热点、NPC 巡逻、采集账本及 battle 返回链继续复用原权威，离开地点仍清除局部坐标。当前证据 `encounter_bamboo_wilderness_south_v11.png`；下一步应为六个地点分别增加不重复的次级村落与生态互动，避免共享外围布局长期同质化。

- CARAVAN-REROUTE-ACTIVITY-V1：A218-S4 第二个真实商队活动已落地。玩家从多出口地块启程时，
  JourneyScreen 可显示一条已披露替代路线及其真实天数/温饱报价；接受只复用替代目标的现有 TravelOffer，
  对应 `player_tile = alternative_id` WorldDelta。Main 以原目标重建 live activity/binding，伪造目的地与过期
  请求不动 state/save/RNG；未知替代地不泄露。1280×720 实机截图 `caravan_reroute_activity_v1.png` 已原尺寸查看。

- CARAVAN-AMBUSH-ACTIVITY-V1：A218-S4 首个真实商队活动已落地。已披露且匪患非零的路线在
  JourneyScreen 显示「戒备穿过伏击地带」、同口径风险与「戒备前行」分支；接受后只走既有出行事务，
  对应既有 `player_tile = target_id` WorldDelta，遭逢仍由 world 命名流决定。Main 重建 live offer/activity/
  binding，伪造与过期请求原子拒绝且不耗 RNG、不写盘；未知目的地不显示活动。1280×720 实机截图
  `caravan_ambush_activity_v1.png` 已原尺寸查看。

- WORLD-MAP-CONTROLLER-V10：世界图新增控制器镜头输入，右摇杆平移、左右肩键缩放、按下右摇杆复位；
  deadzone 与 1×..3×/边界夹紧均走既有瞬态 camera，不改变 `_model`、路线、state 或存档。新增真实
  WorldScreen 自动截图 runner，以同一控制器公共面把镜头推到 3× 东南边界并保存 1280×720 framebuffer；
  `world_map_controller_boundary_v10.png` 已原尺寸查看，HUD 与地图动作保持在屏内。

- FULL-GAMEPLAY-V1：新增 68 秒连续玩法证据与 Markdown GIF，覆盖菜单→清河镇移动/江湖册→战斗/结果→回镇→镇门旅途→世界/区域/atomic map→武学/行装/事务→破庙→柳溪镇。2040 帧原始捕获由 Godot Movie Maker 生成；MP4 为 1280×720/30 fps，GIF 为 800×450/6 fps。持久变化走 Main 原入口与隔离存档；presentation seek 已在 manifest 逐项披露。

- WORLD-MAP-V9 连续视觉证据：`world_map_visual_evidence_runner.gd` 通过 Godot Movie Maker 连续记录 600 帧，覆盖天下、清河区域、zoom/pan、进入 atomic tile、跨格平移、返回与复位。发布件为 1280×720、30 fps、20 秒 H.264 MP4；驱动不写存档或 canonical state，清单与 contact sheet 分别位于 `reports/demo/`、`reports/shots/`。

- REGIONAL-TOWNS-OUTDOOR-TOOLBOX-V9：左下日志框缩至 250px，正文 7px；世界节点新增 PixelLab 都会门楼与重要地点祠标，清河镇/柳溪镇使用 7×7 都会地貌裙边，其余地点使用 5×5 卫星裙边。清河可沿既有竹林道、破庙、石佛崖路线进入复用清河几何的柳溪镇，再从镇门返回破庙；没有新增世界拓扑或存档字段。Atomic dive 按既有 profile 稳定选用 16 张 PixelLab 户外工具箱图（寺院、遗迹、竹林、沼泽、村落等），碰撞与内容记录仍由生成器负责。

- WORLD-MAP-MINIMAL-V8：世界地图改为 628×356 矩形全屏画布，移除圆形遮罩、固定顶栏、地图标题条与页脚；四个页面入口收成右上角 PixelLab 图标，镜头与返回动作收在右下角，动态语义保留在 tooltip/accessibility name。路线、对手与当前意图移入左下角花梨木小日志框。运行时改用 PixelLab V8 688×384 高细节中国地理图、线性采样和 77×62 原子格；世界/区域/地块层级、权威路线、state/save/RNG 均未改。

- WORLD-MAP-WOOD-V7：原子格现按 8.1×7.4667 的尖顶六边形 pitch 排布，共用边只绘一次，不再因邻格重复描边形成粗线/交叠。清河镇成为区域镜头中心的 7×7 格都会，六个既有地点围成 16 格半径内的卫星聚落群；邻接与结算未变。PixelLab 世界底图、清河地貌和既有 HUD 资产加入可复算深色版本，主色改为深花梨木/旧铜/墨绿蓝；PixelLab 新产四枚 32px 导航图标，页签压缩为右上角图标+文字工具条。

- WORLD-MAP-LOD-V6：天下、区域、地块现在是同一张 77×62 原子格世界的连续 zoom 层级。天下尺度保持完整地理锚点；区域尺度显示 9×7 格分组，`清河`按钮只把同一镜头聚焦到开局周边相邻格；地块尺度显示每格生成 profile 的道路、水系、聚落与地标摘要。缩小或按`天下`回到全图。所有格都沿用 `SkeletonWorldTileGenerator`，双击仍进入对应 76×26 子图；清河没有浮层、独立 scene 或专属生成规则。三档只改表现，不改模型、拓扑、state/save 或 RNG。

- WORLD-UI-WUXIA-V5：世界屏改用 PixelLab 暗玉漆/旧铜 UI 资产，固定 HUD 分隔为地点、日时、体况、资源、身份；页签以朱砂标当前页，地图标题与操作提示缩成一条轻量 chrome。长条采用 workbench 精确绘制的无重复纹样九宫素材，compact panel 才使用竹节框，避免装饰压过地图。地图、武学、行装、事务的行为和焦点协议不变。
- WORLD-QINGHE-GROUND-V4：清河地貌改为 PixelLab 256×128 atlas 的 64px 裁片，经 5×5 原子格足迹绘入世界地面；移除大六边形牌板与手绘占位剪影。底图保留原始像素细节，未知节点不绘专属地貌。当前 atlas 为可复用环境素材，具体建筑身份仍需后续专门美术。

- 世界屏信息层级与世界图（2026-09-19）：固定顶栏承载地点、日数、气血/温饱、行囊资源与法度；
  地图/武学/行装/事务使用顶部紧凑页签。WORLD-MAP-CHINA-V2 的 620×250 视口改用 PixelLab 688×384
  连续中国地理概念图（job `91697a48-43f9-47cd-9ca7-b9c9eac2b006`），旧版重复 biome 马赛克已退出
  世界填充，只保留在七个已探明 landmark 图标。77×62 小六边格逐格采样连续底图，像像素一样组成地貌；支持拖曳、滚轮、
  触摸 drag、+/−/reset，zoom=1.0..3.0。玩家标记改为 PixelLab 64px 八向宋风旅人，路线选择只改朝向。
  底图、细格和旅人均无 id/按钮/焦点/邻接/state/save/RNG；未知地点继续只有 `?`，旅行授权零变化。
  七个清河真实地点现策展到东部黄河下游走廊。空白 atomic cell 可双击进入 76×26 生成详图；详图以全局
  local coordinate 连续生成地貌、道路/水系、建筑群、环境物与 dummy NPC，可跨 cell 拖曳、6..12px 缩放并
  返回天下。该层只表现，不推进天数、不扣资源、不滚遭遇、不发移动，也不写状态/存档。

- 旅途过程（ADR-0019，2026-09-19）：区域图增加星球曲面上的六边地貌分块；路线二次确认与清河镇出口
  先进入 38×13 `JourneyScreen`，以来源/已知目标 biome 拼接道路、地表细节与营火，可移动观察或折返。
  「继续赶路」才提交既有 `move_to`，随后完整复用日数/温饱/world tick/遭遇/追捕/battle/到达/存盘链；
  中途图不改 StateHash、不消费 RNG、不新增 tile/local id/save field，未知目标仍为灰雾。

- 清河镇地表细节（2026-09-18）：新增 PixelLab 64×64 透明 atlas（苔草、落叶野花、苔石、踩实泥地），
  `QingheTownArt` 以 4×4 cell 区块的坐标哈希稀疏烘焙，落叶仅占草地大纹理的四分之一，避免重复印章感；
  不消费 RNG、不改布局/碰撞/交互。`shot_runner --screen qinghe_town` 现用 canonical state +
  `town_location_projection`，不再静默产出纯灰图；原生 1280×720 before/after 已实际查看。

- 世界图道路（2026-09-19）：`route_points` 只消费镜头变换后的相邻矩形，在 hex landmark 之间画路；
  不决定可见边或出行权限。星球与 dummy biome field 均为装饰，不代表额外 tile。
- 商队中途切片（2026-09-18）：选中已可达路线时，地图中点显示 PixelLab 32px 商队及 5×3 地貌切片；
  左侧读当前地貌洗色，右侧仅在目的地已知时读目的地洗色，未知仍是雾。它没有 local-map id/seed/坐标/
  存档/碰撞/战利品/事件或额外出行结算，第二次明确输入仍走原有 travel transaction。见 ADR-0018。

- 世界屏/战斗屏已做主题统一（全局 Button/Panel/Label/ProgressBar 漆金配色，边距与 Godot 默认一致）、路线图羊皮纸墨线、战斗像素精灵与校场背景。
- 旧版战场布局表（`_build_legacy_topology_layout`）按 zone id 查格位：encircle / narrow_alley / standoff 已登记；新 v1 arena 若 zone id 未登记，走 `_legacy_fallback_origins` 自动横排（我方→中立→敌方、间隔一列、垂直居中），能看但不美，应补登记。
- 战斗精灵已覆盖 combat_lab 全部遭遇身份（23 套，见 ASSET_MANIFEST「Battle cast expansion」）；新增 NPC 身份若无精灵会显示墨色剪影占位（不借用他人立绘），新增敌人时应同批生成精灵或在 `CHARACTER_PORTRAIT` 登记同族变体。
- 旧版棋盘改为 36px 正方格、精灵 1:1、按脚底 y 排序：上下相邻两格的单位，下方人物头顶仍会压住上方人物脚部约 9px（32x48 立绘高于 36px 格，属 3/4 视角常态）；要彻底不叠需减少行数或缩小立绘。
- 单位卡改为 150px 宽、12px 两行（名字 / 血条+气血+状态），放在棋盘两侧；「气血」前缀使血条最窄只有 20px。
- 单位卡头像改为**按头像框尺寸精确裁出的半身窗口**（`_bust_of`，跳过顶部 2 行），1:1 不缩放，故捕快甲乙丙的帽子与肩章分得出来；棋盘仍画整个人（`_portrait_textures` 存未裁的整帧）。改头像框尺寸 = 改裁切窗口，两者是同一个数。
- 战报窗与阵位标签已改 12px：旧版棋盘战报窗贴底行（312x40，约 3 行，跟随最新）；空间棋盘（茶棚等）战报窗加宽为 312x48（右下，钉值已更新）。阵位标签跨在区块上边框，人物站在顶格时头部会压住标签。遭遇标题、回合、行动已为 12px，回合与行动并为一行（FocusStack 改 HBox）。
- **茶棚房间美术按 Field 屏幕矩形 (62,51,516,260) 裁切**：头部总高一变，Field 下移、房间美术自动退回素格子（5 条茶棚测试红）。FocusBar 最小高 18px 正是为把 Field 顶回 y=51 的垫高；改头部任何字号/行数前先量 Field 位置。
- Provenance（来源说明）不再占 HUD 行：节点隐藏、文案保留，并作为遭遇标题的悬停提示；键盘/手柄：战斗中从底部按钮按「上」聚焦遭遇标题，行动行改显示来源说明（金色细框，不改高度），移开即恢复实时行动；结果揭晓后「战报」详情首行也是来源说明。标题聚焦期间行动行不随回放刷新（离开时补上最新一条）。
- 世界屏对手提示已从悬浮层移进 `Margin/Outer`（`%Scroll` 与 `Footer` 之间），滚动区自己让高，故**不会再盖住任何内容**。它是**单行不换行**：在那个 VBox 里开 autowrap 会让 Label 报出一个极高的最小高、把 `%Scroll` 压成 0，D-21 折叠线门会整片红。加长文案前先量 `chip.size.x`。
- 路线图节点以 64px PixelLab relief 作为地名按钮 icon（`MAP_TERRAIN_ART` 在 world_map_panel.gd），图与字并排不叠；这是 skeleton 侧策展表，新增地块要同步登记，未探明仍只画统一灰雾与问号。
- 世界屏主体已拆成固定 HUD、顶部紧凑四页导航与页内内容；`%Box` 只保留四个运行时页面及两个隐藏兼容标签。新增管理动作应放入对应页面，不要重新堆回同一条长文字流。
- 战斗精灵 32x48 为 48px 画布居中裁切：出拳手臂和倒地姿势会被裁掉少量像素；倒地帧是模板末帧，仍略呈腾空。
- 角色只有玩家有行走帧；PixelLab 模板行走的 south 第 3-5 帧会翻成背面，故 south 用第 1 帧+镜像（剑鞘朝向随镜像翻转，走动时可见）。v3 自定义动画会缩小角色并裁脚，勿用。
- 南排三栋（客栈/驿站/六扇门）门朝北，3/4 视角下以门廊贴图标示，门廊压在屋顶上方，读法可接受但非真实结构。
- 镇内 HUD 气血/温饱已改为两条 4px 量度（气血按 1/2、1/4 阈值变色），面板仍钉在 (400,8) 232x44，靠把下内边距 7→1 腾出空间；右半仍是空白，可考虑加图标或把文字居中。
- 白天场景里灯笼光晕试过但读不出来（中午地面本就亮），已回退；夜晚色调需要时段状态，不在本轮。
- 交互卡 256x160 与 HUD 位置被 test_qinghe_town_ui_p0 钉死。**卡片内容最小高正好等于 160**：站在 NPC 旁时三颗动作按钮排满，不空；但也意味着往 header 里塞任何东西（试过 32x48 立绘）都会把卡撑到 192 而红。要加立绘得先谈卡片尺寸。
- 底部提示条已与四角面板统一（金边 + 更实底色），仍是 StyleBoxFlat：换成框图会撑破钉死的 352x20。
- 镇内空地已建满不可进入的街区：两排铺面 / 铁匠铺 / 酒肆 / 学塾 / 带门楼的大宅 / 挤在大铺之间的窄面店 / 背巷民居，外加一排市集摊位与约 20 人的街面人流（新增农夫、挑水夫、老学究、market woman 四套行人精灵，`ambient` art_column 扩到 0..7）。**房屋美术的像素尺寸 = 它的格子占地**（按 16px/格 画进 `solid`），不是 16 倍数会被拉伸；室外 solid 2416→3197、reachable 2960→2179，改动任何一块占地都要同步这两个钉值。
- 校场器械已从 y23（现在是铺面占地）搬到街南 y34，就在对手街格下方；镇西巷 (7,6) 那块「撞墙」探针也随之搬到 (7,16)。
- 室内陈设（A218-S5 已做）：八个平面按房间用途摆了（铺面/后室、抓药/诊治、茶座/后厨、堂屋/灶间、柜台/库房、
  演武/值房），不再是沿墙点几件。家具是实心格，故每次改都要重新 flood：门、楼梯、NPC、歇脚锚点都要还可达，
  且不许把任何空格围死（实测抓了一处：药铺东北角被新书架封死）。
  **四海客栈二层 (12,38) 刻意不放家具**——那正是 `sihai_inn_rest_zone()` 的中心格、玩家躺下的地方，
  摆张床上去等于在歇脚点上立一块实心障碍（既有那条测试抓住了它）。
  `expected_reachable` 一律用脚本 flood 回填，**不要手算**：108/117/113/145/145/152/135/159。
- 室内家具为实心格，改家具位置必须同步 `expected_reachable` 与 density 测试钉值（当前 116/123/121/154/153/158/144/168；室外 solid 2416 / reachable 2960）。
- 江湖册头像仍是行走图裁切，但已改为精确 3 倍（96x144）并加深色描金衬板；若要半身像仍需 PixelLab 专门生成。

## 下次建议

- 遭遇 NPC 巡逻与警觉（A218-S3h 已做）：四张模板的 NPC 都有 authored loop/speed/awareness；敌对角色进入警觉范围会变色并显示短提示，绑定的交战标记随其移动。巡逻只读 elapsed seconds，不碰 RNG、存档、战利品或战斗；必须进入更小的互动半径并显式按键才发 action id。截图工具新增 `--encounter-patrol <seconds>`，可稳定复现巡逻后的画面。
- 外围遭遇地块（A218-S3i 已做）：乱葬岗与石佛崖已加入同一 walkable encounter contract；两张 256×144 高俯视图由 PixelLab PixFlux 专门生成并记录 job/seed/SHA。两格各有 blocker、两名角色、巡逻、叙事调查、资源采集与绑定真实 trigger 的交战标记；采集直接复用各自既有 resource pools，不增第二套结算。
- 外围高精场景（A218-S3j 已做）：乱葬岗与石佛崖替换为 PixelLab Pro 688×384 原生逻辑尺寸母图，补齐土壤/岩层/木瓦/植被细节、方向光、环境阴影、接触遮蔽与雾层；blocker、出生点、NPC 巡逻和热点全部随新构图重排，旧 256×144 外围图已删除。
- 核心高精场景（A218-S3k 已做）：竹林古道、破庙残殿、黑风寨外营、废镖局前院同步换成 PixelLab Pro 688×384 原生母图；六张 encounter field 现统一材质/光影/雾层密度和单源像素尺度，四图碰撞、出生、巡逻及热点随构图重排，旧低密度图已删除。
- 遭遇地块下一步：为竹林/破庙增加一项会改变既有情报的权威互动；再增加驻足节奏与视线遮挡，但仍让 Main 掌握结算。后续继续复用 tile 的 loot/encounter/resource 引用。
- 世界图下一步：按历史时期另建行政边界/地名数据契约之前，不在连续底图上暗示政治疆界。为 atomic dive 逐格替换 dummy building/NPC
  时，每次必须另立 authored content/interaction contract，不能把当前视觉占位直接升级成玩法实体。
- 战斗背景（A218-S2 已做）：查表顺序是**地点 → 模板 → 拓扑**。`battle_context` 多带一个纯表现键
  `world_encounter_id`（`enc.*`，镇内/菜单战斗为空）。**新增一格 tile 必须同批在 `WORLD_ENCOUNTER_BACKDROP`
  登记它的遭遇**，否则那一格的仗会画成别处的景（有一条读真实 tile 数据的门盯着这件事）。
  新增 4 张背景：bandit_camp / burial_hill / cliff_shrine / escort_road。
- 遗留内容问题（不是本棒范围）：`enc.qinghe.escort_looter` 复用 `encounter.qinghe.duel_rival` 模板，
  故废镖道上那个敌人的名字仍是「校场对手」；`enc.qinghe.temple_scavenger`/`blackwind_patrol` 同理复用了
  平衡模板。背景已按地点修好，**名字还没有**——要修得给这三个触发器各配自己的遭遇模板。
- 镜头（A218-S1 已做）：`camera_target(point, facing_row, indoors)` 是纯静态函数，顺序钉死为**偏移 → 夹紧 → 取整**。
  室外沿朝向前瞻 12px，室内不前瞻、改为固定抬高 12px。**加任何新偏移都要放在夹紧之前**，且最终仍取整；
  在地图边界附近量镜头性质时要挑一格离边界够远的探针，否则夹紧会把性质吃掉（云裳布庄那间就贴着上边界）。
- **本 lab 的上限已被 ADR-0017 改写**：`QingheTownLayout` 从「唯一一张手工地图」改为「注册表里的第一条」，
  另开镜头契约、室内分隔重排、道具交互三道窄门。动这几处之前先读
  `docs/adr/0017-region-presentation-and-local-map-registry.md` 与 `docs/design/REGION_AND_LOCAL_MAP_PROGRAM.md`，
  顺序（镜头 → biome/背景 → 区域图 → 商队活动 → 室内 → 道具）不是偏好而是依赖。
- 世界图 620×250 与全幅内容宽已由 WORLD-MAP-CHINA-V2 延续并 supersede 旧 atlas 钉值；继续改尺寸仍须同步
  fold、Back、长文案与四页 layout 门。

- 世界屏：继续精简行装页的装备摘要与交易密度；页签/HUD 结构已经落地，后续不要重复状态顶栏已有的信息。
- 战斗屏：竹林/破庙背景可按校场风格重绘并更新钉值（卡片半身像已做）。portraits/ 的旧厚涂图仍只在无精灵时回退使用，且不参与半身裁切（不在 32x48 网格上）。
- 镇内氛围：昼夜色调（CanvasModulate 只作用于世界层）、灯笼暖光、水面/旗帜轻量动画（需控制 queue_redraw 频率）。
- 资产再生：`assets/qinghe_town_v3/import_pixellab.py`、`import_character.py` 按 ASSET_MANIFEST 里的 job id 可重下；PixelLab 并发上限 10 个任务。

## 不要做

- 不要让美术层决定交互/碰撞：焦点高亮只镜像 `_near_kind`，碰撞只来自 `QingheTownLayout` 常量。
- 不要用 RngService 或全局随机做装饰变化；地面/道路/运河用坐标哈希烘焙。
- 不要改 `_visual_snapshot()` 键或 HUD 钉死几何来迁就美术；不要把场景物件放在道路格或门口外一格上。
