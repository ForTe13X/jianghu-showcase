# 来源、基线与不确定性

文中[R#]/[G#]引用本表。公共技术事实使用Godot官方文档或上游源码；设计提案不是官方规定。源码链接固定commit，Godot文档固定4.6而非随stable漂移。

## 本次未完成的事

未运行Godot/GUT、未看本轮运行时截图、未profile、未检查所有Main函数、未审计整个模板的每个文件、未修改仓库。文本与JSON完整性检查仅证明本包能读取，不证明游戏正确。

## 引用登记

### [R0] 主分支元数据（读取时2026-09-27）

https://api.github.com/repos/ForTe13X/Jianghu/branches/main

通过GitHub重新读取；用于固定基线，不保证未来HEAD

### [R1] Jianghu project.godot

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/godot/project.godot

本次直接读取；配置4.6、Compatibility、640×360、canvas_items/expand

### [R2] Encounter screen

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/godot/labs/skeleton_lab/screens/encounter_tile_screen.gd

前轮读取前半，本次续读335行至文件末尾；坐标、碰撞、动态锚点与镜头语义

### [R3] Encounter catalog

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/godot/labs/skeleton_lab/encounter_tile_catalog.gd

本次读取1–150行；竹林完整条目与部分相邻地点；未声称全目录审计

### [R4] 现有Encounter测试

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/godot/tests/unit/test_encounter_tile_screen.gd

本次读取1–205行；行为与表示层断言混合，未运行

### [R5] SkeletonMain

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/godot/labs/skeleton_lab/main.gd

前轮部分读取，本次search确认handler；执行前必须读取实际上下文/请求/回执/返回函数完整实现

### [R6] RUN_TESTS

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/RUN_TESTS.md

本次读取1–120行；现有版本/GUT/命令/门边界，不代表本次已执行

### [R7] 模板project.godot

https://github.com/nezvers/Godot-GameTemplate/blob/d5d8d15887423b3a8acf0502efb6271c600a80bc/project.godot

本次读取1–115行；4.7/Forward Plus、autoload与输入配置

### [R8] 模板README

https://github.com/nezvers/Godot-GameTemplate/blob/d5d8d15887423b3a8acf0502efb6271c600a80bc/README.md

本次读取；定位、功能、素材声明、建议入口

### [R9] 模板ThreadUtility

https://github.com/nezvers/Godot-GameTemplate/blob/d5d8d15887423b3a8acf0502efb6271c600a80bc/addons/great_games_library/static/ThreadUtility/ThreadUtility.gd

前轮固定commit源码读取；callback断言问题为静态判断，未复跑

### [R10] 清河遭遇区域蓝图

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/docs/design/QINGHE_ENCOUNTER_REGION_BLUEPRINT_V1.md

前轮PR134完整diff读取；未来布局目标不是已实现状态

### [R11] 当前工程宪法

https://github.com/ForTe13X/Jianghu/blob/ef2c45e088ecc0597d8e39e4e50079f9b44a16dd/PROJECT_CHARTER.md

前轮固定commit读取；当前宏观/手工地图授权边界执行前必须复核

### [R12] 模板InstanceResource

https://github.com/nezvers/Godot-GameTemplate/blob/d5d8d15887423b3a8acf0502efb6271c600a80bc/addons/great_games_library/resources/InstanceResource/InstanceResource.gd

前轮固定commit源码读取；引用/池化/线程依赖，不是本次运行证据

### [R13] 模板ReferenceNodeResource

https://github.com/nezvers/Godot-GameTemplate/blob/d5d8d15887423b3a8acf0502efb6271c600a80bc/addons/great_games_library/resources/ReferenceNodeResource/ReferenceNodeResource.gd

前轮固定commit源码读取；共享Node引用语义

### [R14] 模板LICENSE

https://github.com/nezvers/Godot-GameTemplate/blob/d5d8d15887423b3a8acf0502efb6271c600a80bc/LICENSE

许可文件执行采用前必须重新阅读；本包不包含第三方代码/素材

### [G1] Godot4.6 Creating instances

https://docs.godotengine.org/en/4.6/getting_started/step_by_step/instancing.html

场景实例作为设计语言；不是硬件instancing

### [G2] Godot4.6 Scene organization

https://docs.godotengine.org/en/4.6/tutorials/best_practices/scene_organization.html

子场景、父级协调、配置警告与生命周期

### [G3] Godot4.6 CharacterBody2D

https://docs.godotengine.org/en/4.6/classes/class_characterbody2d.html

floating、velocity、move_and_slide与physics process

### [G4] Godot4.6 Area2D

https://docs.godotengine.org/en/4.6/classes/class_area2d.html

空间重叠、信号与更新时机

### [G5] Godot4.6 InputEvent

https://docs.godotengine.org/en/4.6/tutorials/inputs/inputevent.html

事件路由与InputMap；具体modal规则是本项目设计

### [G6] Godot4.6 Resource

https://docs.godotengine.org/en/4.6/classes/class_resource.html

共享缓存、实例局部化

### [G7] Godot4.6 Using TileMaps

https://docs.godotengine.org/en/4.6/tutorials/2d/using_tilemaps.html

TileMapLayer/TileSet与地形制作

### [G8] Godot4.6 Background loading

https://docs.godotengine.org/en/4.6/tutorials/io/background_loading.html

线程加载请求、状态、结果；未就绪取结果仍可能阻塞

### [G9] Godot4.6 TileMapLayer

https://docs.godotengine.org/en/4.6/classes/class_tilemaplayer.html

tile层与更新语义

### [G10] Godot4.6 Thread-safe APIs

https://docs.godotengine.org/en/4.6/tutorials/performance/thread_safe_apis.html

不能任意从worker修改活跃SceneTree

### [G11] Godot4.6 Node

https://docs.godotengine.org/en/4.6/classes/class_node.html

_ready顺序、owner、销毁、process与input

### [G12] Godot4.6 Camera2D

https://docs.godotengine.org/en/4.6/classes/class_camera2d.html

镜头行为与限制；本项目构图仍需视觉验证
