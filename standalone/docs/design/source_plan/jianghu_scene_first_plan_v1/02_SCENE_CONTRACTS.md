# 场景契约与实现细节

状态：拟议契约。接口名需在 SF-00 对照现有消费者确认；不要未经检索就重命名现有公共方法。[R2][R4][R5]

## 1. 三种边界

**场景树表示生命周期和可见对象；不是永久社会关系图。** 一个 NPC 的家属关系不应该用 Node 父子结构表达，离开地图也不能删除其长期身份。

**场景接收数据、发出意图；规则层拥有事实。** 场景里不出现真实背包、掉落重掷或战果副本。

**输入确定性与规则确定性分开。** 本轮保证相同初态、内容版本、已接受命令序列及 RNG 状态得到相同规则结果；不保证浮点局部物理跨机器逐帧相同。

## 2. 目标场景树

```text
SkeletonMain                         既有入口，当前持有并保存 GameState
└── SkeletonEncounterTileScreen      Control；原外部类型、信号保持
    ├── MapHost : Node2D             每次仅有一个活动 view
    │   └── EncounterMap : Node2D    bamboo_pass.tscn / 另一既有地图
    │       ├── Ground : TileMapLayer
    │       ├── Roads : TileMapLayer
    │       ├── LandmarkBackdrop : Sprite2D
    │       ├── WorldObjects : Node2D (y_sort_enabled)
    │       │   ├── Props[]
    │       │   ├── PatrolActors[]
    │       │   └── PlayerActor : CharacterBody2D
    │       │       ├── Visual : Sprite2D/AnimatedSprite2D
    │       │       ├── FeetCollider : CollisionShape2D
    │       │       └── InteractionOrigin : Marker2D
    │       ├── StaticAnchors : Node2D
    │       ├── InteractionController : Node
    │       ├── Spawn : Marker2D
    │       ├── Bounds : StaticBody2D
    │       └── CameraRig : Node2D
    │           └── Camera2D
    └── HUD : CanvasLayer
        └── EncounterHUD : Control
```

PlayerActor 的**临时表示**随 EncounterMap 销毁合理；真实角色状态留在 Main。未来需要跨室内外持续存在的 actor 表示时，再单独决定 Session/ActorHost 生命周期，不在本轮预造。

优先 composition；不以 `GameObject → Entity → Actor → LivingActor → ...` 深继承组织全部对象。`PatrolActor` 也不必为了形式统一继承 PlayerActor。

## 3. 单一权威矩阵

| 数据/行为 | 当前/目标权威 | 其他层允许做什么 |
|---|---|---|
| tile ID、资源池、冷却、encounter 绑定 | 既有 world/tile/catalog/规则 | 读取、展示、提交既有动作 ID |
| 真实 HP、库存、犯罪、战果 | 既有 GameState + Reducer | 使用投影，不直接 mutate |
| 动作文案与 kind | encounter catalog | 场景引用 action_id，不复制规则 |
| 新 native 地图的坐标、碰撞、巡逻点 | 对应 `.tscn` 与其局部资源 | catalog 的旧空间字段不可覆盖 native 摆位 |
| 外观与贴图 | 场景或只读外观资源 | 允许多个实例共享 |
| 当前动画帧、巡逻段、镜头 | 对应实例 | 不进持久 GameState |
| 当前局部位置回执刷新/战后返回 | 保持现有 Main 暂存语义 | native 内部脚底点需转换回旧公共坐标 |
| request pending、活动 view 身份 | 当前宿主 | 不保存到游戏世界 |
| 用户按键设置 | 独立用户设置路径/现有设置服务 | 不与角色存档混用 |

### 从 catalog 空间数组到 scene 的迁移

初次将现有位置、阻挡和摆放公式导出到 scene。对已切 native 的地点，运行时只消费 scene 的几何；旧 catalog 的几何仅属于明确标记的 legacy/对拍基线，不能同时编辑两份并声称都权威。

为避免立即修改全部旧测试，可在迁移期保留旧字段，但要列消费者。M3 全部迁移后，删除生产中无消费者的字段与解析，更新 catalog 的验证语义。永久动作 ID/encounter 绑定不因视觉迁移删除。

## 4. 宿主与 view 的最小公共面

### 外部保持

- `enter(context)`：仍在 add_child 之前调用，先存数据，不能在此访问尚未初始化的 `@onready` 子节点。
- `encounter_action_requested(action_id)`：仍为既有闭集 ID。
- `encounter_exit_requested()`：仍返回当前上层地图，不因靠近新边界自动跨 tile。
- `player_position()`：仍返回旧公共坐标语义，供 Main 暂存与测试使用。
- 当前 `camera_offset()`、`interaction_available()`、`actor_position()` 等若有外部消费者，先代理/迁移消费者，不静默改单位。

### 内部建议

```text
EncounterMap.configure(template, capabilities, restore_position)
EncounterMap.set_input_enabled(enabled)
EncounterMap.action_available(action_id) -> bool
EncounterMap.player_position_legacy() -> Vector2
EncounterMap.action_requested(action_id)
EncounterMap.local_projection_changed(...)
```

这些是契约草案，不是现有函数。无需为它们造抽象工厂或总线。新 view 的初始化由父节点完成；子场景不 `get_node('/root/Main')`，也不遍历整个 SceneTree 找同伴。[G2]

`LegacyEncounterView` 和 native map 的适配只存在于宿主的一处。禁止 Main、HUD、actor 各自判断 native/legacy。

## 5. 坐标：先固定语义，再换节点

### 当前坐标事实

当前 player 的 `_player_position` 是 24×36 TextureRect 左上角：

```text
旧左上角 P
脚底检查点 F = P + (12, 33)
互动/警觉使用的玩家中心 I = P + (12, 18)
```

当前 actor 外观为 32×48：

```text
旧 actor 左上角 A
警觉距离的 actor 中心 = A + (16, 24)
绑定动作点 = A + (16, 34.56)   # size * (0.5, 0.72)
```

当前地标原点为 D=(680,384)。`space=region` 不加 D；默认 `district` 加 D。[R2][R3]

### native 约定

PlayerActor 根节点放脚底 F。Sprite2D 若 `centered=false`，visual offset 设为 (-12,-33) 以保持旧贴图位置；InteractionOrigin 设在 (0,-15)，保持旧中心 I。向 Main 返回时 `P=F-(12,33)`。

Actor 可采用作者定义的脚底 pivot；一旦改变 pivot，应使用明确的 AwarenessOrigin 与 ActionOrigin 还原上述旧语义。不要把贴图中心、碰撞中心、脚底、互动点默认为同一点。

首轮保持旧 patrol 点的线段及速度，点从旧左上角转换到新 pivot。不得同时导入新动画素材、改大小和改路径，否则无法定位回归来源。

### 范围单位

地图的 64 是本地视觉格的逻辑像素单位，不是一个 macro world tile 的地理尺寸，也不重新定义全项目角色尺寸。禁止看到“64px tile”就把所有角色拉成 64×64。

## 6. PlayerActor：原生物理的具体约束

使用 `CharacterBody2D`，`motion_mode=MOTION_MODE_FLOATING`，`velocity=axis*speed`，每物理帧调用 `move_and_slide()`。该函数自行使用物理步长；不得把 velocity 先乘 delta。[G3]

推荐最小接口：

```text
set_input_enabled(bool)
set_spawn_or_restore_position(Vector2)
get_interaction_origin() -> Vector2
```

不提供任意改 HP/库存方法。

### 从点碰撞变为体碰撞的影响

旧行为是一个脚底点不能落入阻挡 Rect2；新矩形/胶囊有面积，并带 safe_margin。即使障碍几何完全一样，可通行区域也可能变窄。必须逐个测试门口、桥、路缘、地标出生点。首个候选 12×6 的碰撞体并非强制值；选用实际可过既有最窄通道的配置，并单独记录差异。

禁止为了可达性临时关墙碰撞、缩小全局 safe_margin 到不可解释的值，或只让测试角色拥有不同体积。spawn 若落入障碍：开发态 fail-visible；生产入口保持可返回，不静默 teleport 到未定义地点。

### 碰撞层

SF-00 先查现有 Layer 分配。预留 `LocalEnvironment`、`LocalPlayer`、`LocalInteractable` 的语义名，**不在计划里硬占 bit 1/2/3**。Player 仅按已有行为阻挡静态环境；首轮 NPC 不作为实体路障。

物理世界查询需要在合适时机执行；对重叠信息测试等候 physics frame/明确就绪条件，不能在 add_child 同一语句后期待 overlap 已更新。[G4]

## 7. 互动：候选检测不等于规则授权

InteractionAnchor 场景保存：

```text
anchor_id     该地图中稳定且唯一的空间标识
 action_id    原 catalog 中存在的动作 ID
 origin       原生场景中的 Marker2D/节点位置
```

action kind、encounter_id、掉落、冷却和文案仍从 catalog/状态投影读取。多个 anchor 可绑定同一个合法 action，但重复 anchor_id 必须报错。

### 选择与校验

1. 读取当前活动场景的实际锚点位置；动态 actor 的动作点来自其当前 marker。
2. 计算玩家 InteractionOrigin 到目标点的距离。
3. 使用原 58px 门限、原动作可用性与原次序语义。
4. 鼠标 click/E 都进入同一个 request 函数，提交前再计算一次。
5. 正在 pending、失去行动能力、不是当前 view、动作 ID 不在当前 tile 定义中时拒绝。
6. Main 在提交规则前仍验证状态与合法动作；UI 的 `disabled` 不是唯一防线。

对于仅七个动作，直接计算全部锚点距离更清晰。Area2D 可以负责候选提示/点击，但不得把 overlap 集合的先后当作最近目标次序。若采用 broad phase，候选范围必须包住 InteractionOrigin 偏移和角色体积，否则会漏掉旧规则认为可达的锚点。[G4]

首轮不新增墙体视线检查，不自动选择“最近可用”的替代动作，不自动进入战斗；这些都会改变玩法。希望改进时另列行为 PR。

### Request 与回执

宿主同步设置 `_request_pending=true` 后再发信号。采用现有回执/路由的终点解除：

- 成功但仍在原 view：刷新投影并解除 pending；
- 成功并换屏：旧 view 关闭输入并释放，新 view 独立初始化；
- 失败/取消/未知动作：显示原因并解除 pending；
- 旧 view 延迟回调：忽略，不落到新的当前 view。

可用绑定具体 source 实例与当前实例比较实现 stale callback 检查，不必为单机同步路径引入跨网络 request token 框架。**短暂 pending 不是持久幂等性证明**；资源再次请求仍由账本与规则处理，不能只依靠按钮锁。

## 8. 巡逻与时间

保留当前角色的 patrol list、速度和提醒方式。现有角色是在帧更新中推进，不消耗命名 RNG；暂停/菜单/战斗期间的推进方式需基线测试后保持或显式决策。[R2]

允许 PatrolActor 内部使用一个局部纯计算函数推进线段，真实运行与测试调用同一函数；不要给测试专门写另一条“漂亮轨迹”。移动循环必须对无点、单点、零长度相邻段和巨大 delta 有界处理。

不添加自动抓捕、不把警觉直接写 crime heat。警觉在本轮只保持已有局部警告用途。

## 9. 输入与 UI

`move_*` 与 `ui_*` 分开。InputMap 默认保留 WASD/方向键/现有手柄方向；`interact` 默认 E。实际映射选择按现有可用设备配置，不从模板整体复制。

`Input.get_vector()` 轮询不是可被 GUI 消费掉的一次性事件。因此宿主打开 Journal、重绑定捕获窗口或 modal 时显式 `set_input_enabled(false)`；关闭时按实际焦点/画面状态恢复，不在任意 popup hidden 后盲目启用。

移动门控同时考虑 `can_act`、window focus、overlay/modal、pending、当前 view。失焦后 velocity 清零。按住 E 的重复事件不重复提交。`ui_accept` 不复用成世界互动，从而避免 Enter 关闭菜单同时又与 NPC 对话。[G5]

模板输入重绑定若只接入新地图，不得宣称“全游戏都支持重绑定”。开发预览可说明范围；全局设置正式上线前需覆盖所有仍直接读键的现有屏幕。

## 10. 镜头、绘制排序与 HUD

Camera2D 只影响世界表示，HUD 在 CanvasLayer。确保切屏期间只有正确相机生效，避免上一城镇 camera 尚未释放时抢占。

旧 camera anchor 为 (0.5,0.58)，且滚动偏移取整。新 CameraRig 首轮按该视觉目标进行对照；纯镜头变化可作为视觉差异，但不能因此改互动距离或屏幕点击到世界坐标的转换。不要取 mouse screen position 与 world marker 直接相减。

物理 root 保持连续坐标；需要像素对齐时仅对画面/相机采取明确策略，不把每步物理坐标四舍五入。保持项目当前 canvas_items/expand，不顺手切 stretch mode。[R6]

地面与道路不参与复杂角色 Y 排序；人物与需要遮挡的人物级道具共用可比较的脚底基准。一个 688×384 完整地标大图内部没有自动可拆的屋顶信息：首轮只能作为 backdrop；要跨屋顶遮挡应生产真正的 roof/foreground 资产，不能宣称打开 y_sort 就能分层。

## 11. Resource 和编辑器配置

TileSet、纹理、定义类资源共享且按只读对待。每实例巡逻进度、当前选中、是否展示提示留在 Node 字段；不把 `opened` 写入所有箱子共同引用的 `.tres`。

需要独立形状时创建独立子资源或明确 duplicate；不默认 `resource_local_to_scene` 能处理所有深层共享。官方 Resource 缓存与实例局部化语义需要按具体资源检验。[G6]

`_get_configuration_warnings()` 提示：action_id 空、anchor_id 重复由父场景检查、缺 texture/collider、非法 patrol 点、缺 Spawn。警告不应在编辑器里写存档或调用外部服务。动态构建后要保存为场景的节点需正确设置 owner，运行时 add_child 不能自动保证节点会被 PackedScene 保存。[G2][G11]

## 12. 独立预览的诚实边界

F6 preview 使用明确的只读 fixture，可展示图、动作和巡逻，发出的动作写入面板但不保存真实世界；界面明确标注 PREVIEW。产品 F5 路径必须仍经过 Main、实际账本与战斗返回。两条路径复用同一场景，不用一套额外素材或假 UI 制造“预览可用、产品不可用”。
