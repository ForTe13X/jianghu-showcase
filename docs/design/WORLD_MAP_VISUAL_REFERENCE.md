# 天下舆图视觉基准

## 目标

世界图以历史中国的可辨认地理为视觉锚点：北向上，山系、流域、盆地、海岸和干湿地带连续相接。它采用像素画和古舆图的观察方式，但不把现代国界、现代地名或未经权威状态授权的游戏地点写进底图。

当前底图是“宋代地理骨架 + 清代绘图表现”的概念设计，不声称复原某一年的行政疆界。宋代《禹迹图》提供 north-up、黄河/长江、海岸和方格尺度的结构参照；清代黄河与运河手卷提供平面水系、正面山体、小型城郭和矿物色的表现参照。

## 地理阅读顺序

1. 第一眼读东部海岸、渤海、山东半岛和台湾；海陆边界必须形成整张图最强的轮廓。
2. 第二眼读青藏高原、天山、祁连、秦岭和西南纵谷；山体必须连成地质带，不能散成图标。
3. 第三眼读黄河大弯、长江干流、四川盆地、洞庭/鄱阳水系和江南河网；河流必须能跨区追踪。
4. 城郭、驿路和聚落只做稀疏尺度参照。真实可交互 landmark 仍由七个投影节点表达。
5. 77×62 六边网只在交互层说明尺度，默认低对比；它不切断地形，也不承载 biome 贴图。

## 运行时层级

- 连续底图：688×384 PixelLab 原图，矩形全屏裁切，镜头 1× 到 3×。
- 原子地形格：77×62 个小六边格逐格采样同一张中国底图；每格是一个可辨认的像素式地形原子，合起来仍保持河流、山脉和海岸连续。
- 权威地点：七个既有 route landmark、路线和可见性规则。
- 玩家：64×64 原生八向旅人；路线待确认时使用 cardinal 朝向。
- HUD：标题、缩放和 reset 保持在地表之上，不遮挡主要河口与路线节点。

## Atomic cell 下潜

- 七个清河地点集中在黄河下游与东部丘陵之间，保持镇、竹林道、破庙、山寨、石崖、废镖局与乱葬岗的相对路线关系。
- 双击其余 atomic cell 进入 76×26 详图。每个详图有稳定 biome、道路/水系、建筑、环境物和 dummy NPC；拖曳越过边缘时使用同一套全局 local coordinate，地貌连续而不重开一张孤立场景。
- 详图采用 Stoneshard 式紧凑 top-down 像素密度、道路与树林连续穿过视口、聚落由多格建筑群组成的阅读方式。参考仅限结构和层级，不复制其世界、图像或内容。
- Stoneshard 官方页：https://store.steampowered.com/app/625960/ ，其公开说明强调 open world、procedural elements、caravan、settlements、points of interest、biomes 和 exploration。

## WORLD-UI-WUXIA-V5

世界屏 UI 采用三层阅读顺序：地图占据最大面积；固定 HUD 只显示地点、日时、体况、资源与身份；地图、武学、行装、事务用同一组紧凑页签切换。视觉用暗玉色漆面承接高彩度地图，以旧铜细线界定结构，朱砂只标当前页，暖象牙色负责正文。避免纯黑大矩形、粗金框与重复装饰压过地理信息。

参考原则来自《逸剑风云决》的像素人物与丰富古代中国场景叠合，以及《侠客风云传》的暖色武侠界面和清楚功能分区；只借鉴层级、色温与材质关系，不复制其图像。官方公开页：

- https://store.steampowered.com/app/1876890/Wandering_Sword/
- https://store.steampowered.com/app/377530/Tale_of_Wuxia/

HUD、页签、紧凑面板均使用 `godot/assets/ui/world_map/` 中可复用的 PixelLab 资产。长条使用无重复纹样的精确绘制版本，避免九宫拉伸时产生密集竹节。生成记录、seed、drawing id 与 SHA-256 均在同目录 `pixellab_source.json`。

## WORLD-MAP-LOD-V6

世界、区域、地块是同一张 77×62 原子格地图的三个观察尺度，不切换地图场景。天下尺度保留完整中国地理轮廓和全部原子格；区域尺度强化 9×7 格组成的区域边界，清河只是开局所在地的一组相邻格；地块尺度继续在原图上放大，并显示每格生成器已有的道路轴、水系、聚落量和地标点。缩小镜头会原路回到天下尺度。

清河按钮只把镜头移到 `QINGHE_REGION_CENTER`，不创建清河专属地图、不改变投影模型或拓扑。世界上每一格都调用同一个 `SkeletonWorldTileGenerator.profile`，双击后也进入同一套 76×26 子图模板，因此层级固定为：局部地图属于原子格，多个原子格组成区域，多个区域组成天下。清河是第一处策展内容，不是生成系统的边界。

近景细节叠在连续 PixelLab 中国底图之上，避免重新铺回互不相接的 biome 马赛克。道路、水系、建筑点和地标点来自坐标确定的 profile，只作表现；真正可移动的七个地点、路线、可见性和结算入口仍只来自权威投影。

## WORLD-MAP-WOOD-V7

原子格改为与行列 pitch 精确相合的尖顶六边形，每格只绘自己的东边与南边，共用边界只落一次笔，消除缩放后叠线变粗的问题。清河镇位于区域镜头中心，并用 7×7 格地貌足迹表达主要都会；其余地点是 5×5 格卫星镇、村、山门和道路节点，全部收在距都会 16 格以内。路线权威仍来自既有邻接，聚落层级只改变视觉构图。

PixelLab 中国底图和清河地貌 atlas 使用可复算的深色调色版本：压低明度与荧光绿黄，提高地形明暗差，保留高原、山系、流域和海岸的各自色阶。HUD 从玉漆转为深花梨木、旧铜和少量朱砂；四个主导航使用 PixelLab 32px 地图卷、剑术、行囊与事务印签图标，并保留文字标签和原焦点语义。

## WORLD-MAP-MINIMAL-V8

世界图退出圆形容器，改为铺满 628×356 游戏画面的矩形连续地理表面。新 PixelLab 688×384 底图以更细的山脊、河网、海岸、田野和聚落密度承担视觉锚点；运行时使用线性采样，62 行原子格只保留低对比交互边界，不把像素风误作低分辨率马赛克。

固定顶栏、地图标题条和页脚全部隐藏。四个主页面收成右上角图标菜单，缩放、天下、清河和返回收在右下角；可见文字只保留在左下角小型花梨木信息框，并随当前选择更新。所有图标都有 tooltip、accessibility name 和既有键盘焦点路径，因此视觉精简不削弱输入或无障碍语义。

## REGIONAL-TOWNS-TOOLBOX-V9

权威地点在全屏世界图上使用两级 PixelLab 标记：主要都会是门楼，重要地点是小祠。都会周围的 7×7 原子格形成城郊与卫星聚落裙边，普通地点使用 5×5；标记只投影已揭示节点，未知地点仍不泄露身份。左下信息框缩到 250px，正文 7px，地图继续承担第一视觉层。

清河镇现在也是区域城镇模板。玩家可从清河离城，沿竹林道和破庙抵达石佛崖的柳溪镇；到达后进入同一套镇内空间与镜头，名称和返程邻接来自实际 world tile。清河独有角色与服务仍由原规则限制，不因模板复用扩散。

每个 atomic cell 的下潜图继续由确定性的道路、水系、建筑群、环境物和 dummy NPC 记录构成，并在聚落锚点叠加一张 64px PixelLab 户外 vignette。16 张工具图覆盖寺院、遗迹、竹林、沼泽、村庄、河港、营地、墓地、山口、莲塘、稻田与松林等类型；profile 只负责稳定选图，不消费 RNG。它们是后续逐格策展的素材库，不替代碰撞或玩法数据。

## 禁区

- 不再用独立 isometric biome tile 铺满世界；它会把连续地貌切成马赛克。
- 不把概念图里的河流、城郭或道路解释成可行走拓扑。
- 不在底图写朝代疆界或行政名，除非以后有单独的历史时期数据契约。
- 不用随机数生成装饰；镜头和网格必须从输入坐标稳定重现。

## 一手参照

- Library of Congress, *Yu ji tu* (1136): https://www.loc.gov/item/2021668264/
- The Metropolitan Museum of Art, *Ten Thousand Miles along the Yellow River*: https://www.metmuseum.org/art/collection/search/73299
- The Metropolitan Museum of Art, *Map of the Grand Canal from Beijing to the Yangzi River*: https://www.metmuseum.org/art/collection/search/72326

## 生成资产

- 世界底图：`godot/labs/skeleton_lab/assets/world_map/china_concept_v8_688x384.png`
- PixelLab image job：`c5a9c04f-6e28-4c8e-b5c8-d2d5a46237a3`，seed 6142。
- 旅人：`godot/labs/skeleton_lab/assets/world_map/traveler/`
- PixelLab character：`7e59a5a7-4fa8-4e98-a8b8-cd59ca37dd50`。
- 世界 UI：`godot/assets/ui/world_map/`；PixelLab jobs `048aec54-7812-4a5d-9e9b-52610d62d7cd`、`affdef44-61d3-4cb3-9c77-44adf41257d3`，workbench drawing `d256147a-d5b5-440e-9b78-87eadbce385a`。

![WORLD-MAP-CHINA-V2 concept](../../godot/labs/skeleton_lab/assets/world_map/china_concept_688x384.png)

## 连续视觉证据

当前世界与完整竖切均有 Godot Movie Maker 连续录制，不是静态状态截图拼接：

![世界地图 V9 连续操作](../../reports/demo/world_map_v9_recording.gif)

![当前完整玩法竖切](../../reports/demo/full_gameplay_v1.gif)

完整竖切覆盖菜单、清河镇、江湖册、战斗、旅途、世界/区域/atomic map、管理页和柳溪镇。精确运行时交易、为缩短录制所用的 presentation seek、帧时间线与 SHA-256 见 `reports/demo/full_gameplay_v1.json`。

