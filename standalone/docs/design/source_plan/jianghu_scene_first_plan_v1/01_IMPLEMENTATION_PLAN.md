# 实施路线：先把竹林变成可读场景，再扩展

## 1. 目标、非目标与依赖

本轮产品目标不是“遵守 Godot 风格”，而是：

> 在不重写规则内核的前提下，让地图和可见对象成为可检查、可复制、可局部修改的场景；减少新增地点或互动时必须阅读、修改的大脚本数量。

依据：Godot 官方把 scene instancing 作为设计语言，推荐从玩家可见对象组织场景；官方同时要求子场景尽量自包含，并没有要求把所有数据变成 Node。[G1][G2]

### 本轮保留

`SkeletonMain` 入口和当前持久状态持有方式；`SkeletonScreen` 外部信号语义；`BattleSim`、BattleReport、既有资源/掉落/犯罪账本；存档格式与现有内容 ID；Godot 4.6.2、Compatibility、640×360 基准与 canvas_items stretch；PixelLab 生产资产边界；已经存在的各地点。

### 本轮改变

遭遇屏的可见对象组织、静态地形表达、局部移动与碰撞、局部镜头、输入路由、互动锚点的组合方式，以及与这些结构强绑定的测试。

### 本轮不做

C++ 迁移、经济/Desire/文明引擎、新大地图生成器、战斗即时化、存档换成 Resource、全局事件总线、DI 框架、池化系统、Android 正式适配、重新定义七个动作的奖励、全镇同时重写。蓝图中的新回环/新出口/新藏物是后续关卡内容批次，不与迁移自动合并。

## 2. 已知基线与三个现实问题

1. `encounter_tile_screen.gd` 在运行时逐格构建 TextureRect，并自行处理 Rect2 阻挡和角色中心距离。[R2]
2. `encounter_tile_catalog.gd` 为竹林定义了三名角色、七个动作、2048×1152 区域、[680,384] 地标原点和 64px 图块。[R3]
3. `test_encounter_tile_screen.gd` 既检验行为，也把 `%TerrainLayer` 的 576 个 Control 子节点、`%Player` 的 TextureRect 类型等当作断言。[R4]

迁移必须同时处理**可见表示、空间行为、测试表达**，不能只换类名，也不能为了保旧断言额外创建假节点。

## 3. 发布单元而不是工期承诺

| 里程碑 | 范围 | 可验收产物 |
|---|---|---|
| M0：基线可复现 | 原六张遭遇地点与旧路由 | 当前源树证据、动作/坐标基线、迁移 ADR |
| M1：竹林原生化 | 现有竹林地点 | 编辑器可见地图、原生移动、七动作、战后返回 |
| M2：复用成立 | 第二张现有地点，优先石佛崖 | 使用相同 Player/Interaction/Patrol 组件，无地点专属规则分支 |
| M3：迁移收口 | 其余四张既有遭遇地点 | 每图单独切换；最后删除无消费者的 legacy 路径 |
| T：模板复用试点 | 输入设置组件，必要时音频/转场 | 独立采用记录与本项目消费者，不阻塞 M1 |

M1/M2 完成不等于所有地图已迁移。M3 可在后续周期做；仍服务其他地点的 legacy 不是应当立即删除的“死代码”。

## 4. 迁移顺序与依赖图

```text
SF-00 基线与窄 ADR
  ├── SF-01 稳定宿主/提取 legacy view
  ├── SF-02 竹林静态场景与资产
  └── SF-03 玩家/输入/镜头（独立验证场景）
             ↓
SF-04 锚点/巡逻/提示组合
             ↓
SF-05 生产桥接与竹林切换
             ↓
SF-06 第二地点复用
             ↓
SF-07 验收与当前入口交接
             ↓
后续 M3：其余四图逐图迁移，最后删除 legacy

T-01 模板采用评估：SF-00 后可只读并行
T-02 输入重绑定组件：SF-03 后可独立原型；全局菜单发布另需覆盖性验证
```

每次改变只归属一种类别：`structure_preserving`、`movement_behavior_change`、`content_design_change` 或 `third_party_adoption`。碰撞、门口宽度、目标选择变化不得夹带在“纯重构”声明里。

## 5. 按文件实施

### 保留外部入口

```text
godot/labs/skeleton_lab/main.gd
godot/labs/skeleton_lab/screens/encounter_tile_screen.gd
godot/labs/skeleton_lab/screens/encounter_tile_screen.tscn
godot/labs/skeleton_lab/encounter_tile_catalog.gd
```

`SkeletonEncounterTileScreen` 类名与 Main 的类型判断保持。宿主仍接收 `enter(context)`，对 Main 发出既有 `encounter_action_requested(action_id)`、退出信号。不要引入一个继承链复杂的新 Screens 框架。

### 建议新增（文件名是提案）

```text
godot/labs/skeleton_lab/screens/encounter/
  encounter_map.gd
  legacy/legacy_encounter_view.gd
  legacy/legacy_encounter_view.tscn
  maps/bamboo_pass.tscn
  maps/stone_buddha_cliff.tscn
  components/player_actor.gd / .tscn
  components/patrol_actor.gd / .tscn
  components/interaction_anchor.gd / .tscn
  components/interaction_controller.gd
  components/world_prop.tscn
  ui/encounter_hud.gd / .tscn
  resources/qinghe_terrain.tres
  preview/encounter_preview.tscn
```

所有内容先留在 skeleton_lab 边界内，不扩大跨 lab import 白名单。第二个独立消费者成立之后才讨论提升到公共目录。

### 默认不修改

`godot/core/**`、`combat_lab/**`、`loot_lab/**`、`crime_law_lab/**`、既有存档 schema、world tile 的资源与遭遇数据。

如果确实需要改一个规则 bug，另立任务与证据，不将其算入迁移等价性。

## 6. 具体实现阶段

### SF-00：基线和审批

读取当前 branch、工作树状态、Charter、对应 ADR、RUN_TESTS、skeleton 的 SPEC/CONTRACT/STATUS。确认其他未合并工作后，记录实际 HEAD，不重置用户工作树。对上一轮已指出的旧 EXEC_PLAN/PR 状态做实时复核，不能直接沿用旧值。

记录六图可达入口，固定测试 seed，备份测试存档到隔离位置；只读用户正式存档或用副本。实际跑测试后记录命令、退出码和日志；没跑的就是 NOT_RUN。

基线同时采集：动作集、动作到 encounter 的绑定、采集共享池语义、进入/回执刷新/战斗返回/离开的局部状态语义，以及普通输入录屏。截图与现有测试通过不等于用户体验验收。

交付一页 ADR：允许 Native View 改造；不改规则权威；局部物理不承诺跨机器逐帧确定性；原场景与 blueprint 新内容分开。

### SF-01：只提取宿主，不换移动规则

把现有遭遇屏内容提取为 `LegacyEncounterView`，由原 `SkeletonEncounterTileScreen` 承担稳定宿主。默认六图仍使用 legacy。宿主只负责上下文、选择并挂载一个 view、信号转发、回执与释放；legacy 内的移动、绘制、距离算法先不变。

宿主永远只挂一个 view。切换到 native 时不先构建旧的 576 个节点再隐藏。禁止两个输入循环同时运行。

旧测试里读取 `%ActionLayer` 等内部路径的部分转为测试 view 内部；Main/业务测试改为宿主公开观察面。不要让新宿主伪造旧场景层级来维持所有测试不变。

### SF-02：让静态地图在编辑器里成立

先复现当前竹林的布局，而非直接实现 PR134 的所有新道路。用已有 256×512、64px atlas 创建外部 TileSet；用 TileMapLayer 铺 32×18 地面；将 688×384 地标以原生尺寸放在 [680,384]。把已放置的竹丛、岩石等变为可复用场景或静态实例，碰撞脚印成为可见资源。[R3][R4]

现有坐标表达有 `district` 与 `region` 两种空间，只在兼容入口转换一次。生成公式可用于一次性导出基线布局，但最终要编辑的内容落在场景中，禁止每次运行又用旧数组覆盖设计师摆位。

编辑器应能直接看到地图。`@tool` 只做本地校验或轻量预览，禁止在编辑器加载时保存 GameState、请求 LLM、开线程或重新生成资源。

### SF-03：原生移动、输入和镜头

先在独立 preview fixture 做 PlayerActor。使用 CharacterBody2D / MOTION_MODE_FLOATING；移动在 `_physics_process`；速度单位为逻辑像素/秒，调用 move_and_slide 时不再乘一次 delta。[G3]

首个速度基线沿用遭遇地图 118，不擅自采用清河镇 180。碰撞体初始可以试 12×6 的脚底矩形，但这是调试候选，不是已验证值；必须通过最窄既有通道和安全出生点测试。

InputMap 使用 `move_left/right/up/down`、`interact`，保留 `ui_*` 的菜单用途。输入设为外层宿主控制的 `input_enabled`；菜单已经消费事件不自动阻止 Input 全局状态轮询，故打开 modal 必须显式停运动。[G5]

Camera2D 不影响同级 HUD。保持现有画幅设置，不顺手改成 viewport stretch。相机适配验证 640×360 和当前 1280×720 窗口，以及一档变宽窗口；HUD 不被世界镜头带走。

### SF-04：锚点、巡逻与提示

实现三名既有 actor、七个既有 action。Actor 的贴图/朝向/巡逻是局部状态；不新增 HP、背包或奖励。首轮巡逻不添加寻路、互相阻挡、自动追击等新机制。

锚点保存 `anchor_id` 与既有 `action_id`；catalog 仍定义 kind、文案与 encounter 绑定。多个采集锚点仍共享同一 tile 的资源池和冷却。

Area2D 可以用于范围提示或候选检测，但**最终可用性按当前 InteractionOrigin 到目标点的真实距离检查**，不依赖 Area 信号到达顺序；首轮只有少量锚点，局部直接计算距离是可接受的明确规则，不需要为“全原生”制造复杂空间索引。[G4]

鼠标与 E 进入同一 request 函数。保留既有“最近对象可能不可用”的选择语义，先不改成最近可用对象；若要改善 UX，单列行为变更测试。

### SF-05：生产接线和状态回写

Main 仍重建当前 tile 的合法动作定义并提交既有规则。宿主只允许当前已挂载 view 的请求；旧 view 延迟回调被忽略。一次请求进入 pending 后禁重复提交，所有成功、失败、取消、无路由结果都要解除或结束 pending。

优先复用已有回执刷新与路由生命周期。若 Main 在请求中替换屏幕，旧实例不再更新 UI；有物理信号触发路由时延迟树结构改动，并先关闭旧 view 的输入。

切换竹林为 native；其他五图继续 legacy。不会以 native 装配失败为理由在产品中静默回退旧版；开发构建明确报错并允许返回上层地图。

战果已在现有进入战斗/结算路径持久化，动画播放完成、跳过或回到地图都不能再次发奖。局部位置仅沿用原有暂存语义，不因场景化扩大到长期存档。

### SF-06：第二地点验证可复用

建议选已经存在的石佛崖，使用其现成纹理、动作和遭遇绑定；不得新增一个世界地点。创建 `stone_buddha_cliff.tscn`，复用 PlayerActor、PatrolActor、InteractionAnchor 和 HUD。允许只增一项 view 路由映射；不允许为此改 battle/loot/crime 或新增 `if stone_buddha_cliff` 的专属运行逻辑。

给较弱模型三个封闭任务：新增已存在采集动作的锚点、改变一条巡逻路线、调整一个已有静态物体。记录变更范围、返工次数、失败原因。少量试验只用于判断本项目 workflow，不声称证明所有弱模型都更可靠。

### SF-07：有限收口

用户普通输入验收 M1/M2，记录局部性能与兼容性结果。同步当前入口，只写实际做到的两图 native、四图 legacy（若实际数量不同按事实写）。工作树、测试、素材与证据 pin 对齐。

后续 M3 每次迁移一张剩余地点；最后一个 legacy consumer 被替换并通过回归后，删除 legacy 生产代码、无消费者的旧几何字段与临时选择开关。历史代码由 Git 保存，不保留两套永久权威。

## 7. 不与本轮合并的改进

PR134 新蓝图的两条回环、出口行为与新缓存点；全镇建筑内外部场景化；全局按键设置；更复杂潜行与巡逻 AI；存储每张局部地图的角色位置；异步资源加载；C++。每项都可以继续做，但不能以“顺便原生化”混入当前迁移。

## 8. 模板复用路径

先评估一个小组件：输入重绑定行/设置页面。冻结模板提交，列出其依赖；只把需要的部分移植到项目的 GDScript/主题/InputMap 语境。不拷入 upstream project.godot、Steam/autoload、持久数据模块或 shooter 伤害系统。[R7][R8]

组件必须有真正消费者；“复制了多少文件”不是成功指标。若依赖扩散大于预期，采用设计模式并用 Godot 原生 API 做薄实现，比完整搬运更节省工作。

## 9. 完成后的主观与客观收益

可客观验证：场景编辑器能显示主要组合；再加一个锚点无需改规则；没有重复结算；同命令序列规则结果一致；新图改动面局部化。

待实测而非承诺：模型返工次数减少、加载更快、帧耗时更低、玩家更容易理解。这些需要基线对照，不能从“用了官方节点”直接推出。
