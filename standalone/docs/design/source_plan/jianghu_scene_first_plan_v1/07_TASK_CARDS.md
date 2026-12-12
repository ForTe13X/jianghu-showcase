# 逐 PR 任务卡

本文件与 TASKS.json 同源生成。所有任务 PLANNED，所有运行验收 NOT_RUN。共享文件的真实owner以当前仓库协调规程为准。

## SF-00 · 建立当前基线与窄迁移决策

**目标：** 确认真实当前分支、源树、公共接口及旧场景可达行为；形成可比较的基线。

**依赖：** 无；**执行lane：** integrator；**类别：** baseline；**可选：** 否。

### 读取

- PROJECT_CHARTER.md
- SESSION_PROTOCOL.md
- RUN_TESTS.md
- godot/labs/skeleton_lab/CONTRACT.md
- godot/labs/skeleton_lab/screens/encounter_tile_screen.gd
- godot/tests/unit/test_encounter_tile_screen.gd

### 负责路径/产物

- 当前迁移ADR（编号由仓库分配）
- docs/EXEC_PLAN.md 的当前入口
- 本批基线证据目录

### 执行步骤

- 重新确认HEAD及工作树；不覆盖未提交工作
- 确认当前PR/ADR状态，不将历史报告当作当前门
- 实际运行现有受影响测试并记录NOT_RUN项目
- 固定六图、动作、坐标、回执与战后返回基线
- 写明本轮不改规则/存档，物理行为差异独立验收

### 验收

- A01
- A02
- A29

### 证据

- pinned source commit
- 真实命令/退出码/日志
- 基线动作与空间语义清单

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 本任务不改产品行为；错误事实通过普通文档修正恢复。

## SF-01 · 保留原宿主，提取LegacyEncounterView

**目标：** Main仍面对SkeletonEncounterTileScreen，但内部已有单一活动view的可替换边界。

**依赖：** SF-00；**执行lane：** integrator；**类别：** structure_preserving；**可选：** 否。

### 读取

- 02_SCENE_CONTRACTS.md §2-4
- 当前Main的场景切换与encounter handlers
- 现有Screen公共信号与测试

### 负责路径/产物

- godot/labs/skeleton_lab/screens/encounter_tile_screen.gd
- godot/labs/skeleton_lab/screens/encounter_tile_screen.tscn
- godot/labs/skeleton_lab/screens/encounter/legacy/**
- godot/tests/unit/test_encounter_tile_screen.gd（限定结构测试）

### 执行步骤

- 移动旧view实现，不改变算法和语义
- 原class_name、外部信号和Main实际调用的方法保持
- 宿主明确挂载/释放一个view，子view不直接访问Main
- 迁移层级绑定测试，不构造假Control保绿
- 对六图实际挂载与动作发送做回归

### 验收

- A02
- A18
- A21
- A38

### 证据

- 六图自动回归
- 旧外部接口消费者对照
- 限定diff

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** revert此提取PR；未更改存档与资源，可直接恢复旧结构。

## SF-02 · 构建编辑器可见的竹林静态场景

**目标：** F6可见旧布局的TileMapLayer、地标、Props与Spawn，不等到运行脚本才出现。

**依赖：** SF-00；**执行lane：** scene；**类别：** structure_preserving；**可选：** 否。

### 读取

- 06_ASSET_PIPELINE.md
- 02_SCENE_CONTRACTS.md §5、10、11
- 当前catalog竹林条目
- PR134蓝图（只区分后续内容）

### 负责路径/产物

- godot/labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn
- godot/labs/skeleton_lab/screens/encounter/resources/qinghe_terrain.tres
- godot/labs/skeleton_lab/screens/encounter/components/world_prop.tscn
- 本批资产/布局测试

### 执行步骤

- 复用256×512 atlas与688×384地标
- 制作外部TileSet，铺32×18地面
- 把旧静态摆放烘焙为可编辑scene实例
- 只转换一次district/region坐标
- 检查owner和Resource共享，保存后重新打开编辑器

### 验收

- A03
- A04
- A05
- A34

### 证据

- 编辑器场景树截图
- 相同视角布局对照
- 导入与资源检查

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** native未接生产前直接撤回新资产绑定；不影响旧图。

## SF-03 · PlayerActor、InputMap与CameraRig

**目标：** 在独立验证场景里得到能按现有交互语义移动的原生角色，不改战斗。

**依赖：** SF-00；**执行lane：** movement；**类别：** movement_behavior_change；**可选：** 否。

### 读取

- 02_SCENE_CONTRACTS.md §5-6、9-10
- Godot4.6 CharacterBody2D/InputEvent docs
- 当前project.godot

### 负责路径/产物

- godot/labs/skeleton_lab/screens/encounter/components/player_actor.gd
- godot/labs/skeleton_lab/screens/encounter/components/player_actor.tscn
- godot/labs/skeleton_lab/screens/encounter/preview/**
- 本批移动/输入测试

### 共享文件提议

- project.godot 的新增InputMap和未占用碰撞层：仅integrator应用
- camera组件及其共享名称需冻结后使用

### 执行步骤

- 脚底root、visual offset和InteractionOrigin分别定义
- 使用floating body及118速度基线；move_and_slide不重复乘delta
- 显式门控input_enabled、失焦、modal与pending
- 把点碰撞到面积碰撞的差异列出来
- 验证窄通道、spawn、镜头边界和非1x窗口

### 验收

- A06
- A07
- A08
- A09
- A10
- A12
- A13
- A32
- A33

### 证据

- 原生物理路径验证
- 普通输入短录像
- 已批准碰撞差异表

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 保留静态地图，可回到legacy移动；不回滚无关内容。

## SF-04 · 组合三名Actor与七个动作锚点

**目标：** 以小组件表达真实存在的互动与巡逻，action语义仍来自catalog。

**依赖：** SF-01, SF-02, SF-03；**执行lane：** scene；**类别：** structure_preserving；**可选：** 否。

### 读取

- 02_SCENE_CONTRACTS.md §7-8
- 当前catalog七动作和三个actor
- 现有interaction_available/nearest语义

### 负责路径/产物

- godot/labs/skeleton_lab/screens/encounter/components/patrol_actor.gd
- godot/labs/skeleton_lab/screens/encounter/components/patrol_actor.tscn
- godot/labs/skeleton_lab/screens/encounter/components/interaction_anchor.gd
- godot/labs/skeleton_lab/screens/encounter/components/interaction_anchor.tscn
- godot/labs/skeleton_lab/screens/encounter/components/interaction_controller.gd
- godot/labs/skeleton_lab/screens/encounter/ui/**
- bamboo_pass.tscn（当前阶段由此任务独占）
- 本批互动/巡逻测试

### 执行步骤

- 绑定现有action，不产生新reward或cooldown字段
- 实现精确58px校验，Area不成为唯一权威
- 鼠标/E走同一路径，保留最近目标选择顺序
- 动态锚点跟随actor，警觉仅作已有提示
- 为缺配置提供编辑器warning

### 验收

- A14
- A15
- A16
- A17
- A19
- A20
- A23
- A31
- A39
- A40

### 证据

- 七动作映射表
- 动态NPC互动记录
- 缺配置负例

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 撤销新组件挂载，legacy入口仍有效。

## SF-05 · 接入真实规则，切换竹林Native View

**目标：** 普通F5流程能进入新竹林并完成真实采集/战斗/返回，且无双写。

**依赖：** SF-04；**执行lane：** integrator；**类别：** integration；**可选：** 否。

### 读取

- 02_SCENE_CONTRACTS.md §3-4、7
- 03_ACCEPTANCE_AND_ROLLBACK.md
- Main的实际encounter/refesh/battle return代码

### 负责路径/产物

- encounter宿主映射与实际装配方法
- main.gd 的必要最小请求/回执/过期实例守卫
- 相关集成测试和证据

### 执行步骤

- 只对竹林选择native，每地点运行一个view
- 复用Main当前合法action及账本校验
- 覆盖pending成功/失败/取消/换屏全终点
- 将脚底内部坐标转换回旧Main公开坐标
- 同命令对拍和普通输入分别验收

### 验收

- A18
- A20
- A21
- A22
- A23
- A24
- A25
- A26
- A27
- A28
- A29
- A30
- A35
- A38

### 证据

- 规则对拍逐步结果
- F5普通输入录像
- 保存/重载与战报跳过负例

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 撤回竹林native映射与本PR桥接改动；无需存档迁移。

## SF-06 · 用第二张已存在地图验证复用

**目标：** 石佛崖或另一现有地点通过数据/场景组合复用，而不是复制大脚本。

**依赖：** SF-05；**执行lane：** scene；**类别：** reuse_validation；**可选：** 否。

### 读取

- 已验收竹林场景
- 目标地点现有catalog条目
- 02_SCENE_CONTRACTS.md
- 04_MULTI_AGENT_RUNBOOK.md §6

### 负责路径/产物

- godot/labs/skeleton_lab/screens/encounter/maps/stone_buddha_cliff.tscn
- 该地图专有视觉资源/测试
- 模型小任务试验记录

### 共享文件提议

- 宿主view映射新增一项，仅integrator应用

### 执行步骤

- 使用目标地点自身素材/动作/encounter绑定
- 复用Player/Patrol/Anchor/HUD，禁止新增地点专属规则分支
- 实际走到全部已有关键动作
- 运行三个封闭内容修改任务并记录Agent返工
- 确认其余四图仍由legacy服务

### 验收

- A04
- A07
- A23
- A25
- A29
- A36
- A37
- A38

### 证据

- 第二图F5路径
- 组件复用与diff范围
- 模型试验的有限结论

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 只撤第二图映射；竹林与旧图不受影响。

## SF-07 · 验收M1/M2、记录后续Rollout

**目标：** 让当前成果可恢复、可说明，而不是把未完成的全仓迁移标成完成。

**依赖：** SF-06；**执行lane：** integrator；**类别：** acceptance；**可选：** 否。

### 读取

- 03_ACCEPTANCE_AND_ROLLBACK.md
- 各实现PR证据
- 当前实际Git树

### 负责路径/产物

- 当前STATUS与执行入口
- 验收manifest
- 本轮完成/未完成与后续四图清单

### 执行步骤

- 稳定整合树运行规定检查
- 检查普通输入、用户试玩与性能各自状态
- 写实际native/legacy数量及消费者
- 记录模板是否采用，没采用不得算已复用
- M3逐图迁移，最后一消费者消失后才删legacy

### 验收

- A01
- A29
- A30
- A32
- A33
- A35
- A36
- A37
- A38

### 证据

- pinned整合树测试
- 普通输入与用户反馈
- 性能baseline对照或NOT_RUN
- 当前入口

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 有规则级回归则撤回相应切换PR；不发布虚假的全完成状态。

## T-01 · 冻结模板与组件依赖评估

**目标：** 明确究竟复用什么、带来哪些依赖与风险。

**依赖：** SF-00；**执行lane：** template_readonly；**类别：** third_party_review；**可选：** 是。

### 读取

- 05_TEMPLATE_REUSE.md
- upstream README/project.godot及拟采用入口
- 上游代码许可与素材说明

### 负责路径/产物

- 第三方采用记录与候选依赖图

### 执行步骤

- 固定上游commit并读取真实依赖
- 列class_name/InputMap/autoload/audio bus冲突
- 记录4.6.2/Compatibility验证计划
- 选择一个小组件，不以整包copy作为成果

### 验收

- 来源commit与许可项明确
- 依赖闭包可解释
- 有真实或已批准的独立preview消费者

### 证据

- 只读源码评估
- 采用/不采用理由

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 取消候选采用，不影响迁移主线。

## T-02 · 输入重绑定组件独立试点

**目标：** 以一个实际KeybindRow/设置preview减少重复造轮子，先不宣称全游戏支持。

**依赖：** T-01, SF-03；**执行lane：** template；**类别：** third_party_adoption；**可选：** 是。

### 读取

- 模板候选组件真实源码
- 当前InputMap
- 05_TEMPLATE_REUSE.md §5

### 负责路径/产物

- 隔离的设置preview与被批准的移植组件
- 该组件必要测试
- 来源/修改清单

### 共享文件提议

- 用户设置存储和正式菜单接入需单独integrator批准

### 执行步骤

- 只移植所需依赖并适配主题
- 取消捕获/默认恢复/冲突/损坏配置均有反馈
- 输入捕获不穿透世界
- 不碰角色存档或Steam/autoload
- 正式全局设置发布前完成所有受影响屏幕覆盖

### 验收

- A11
- A12
- A19
- 来源声明保留
- 采用范围在界面/文档里诚实

### 证据

- 4.6.2编译与preview操作
- 源码采用清单
- 发布范围未覆盖项

**禁止：** godot/core/**；godot/labs/combat_lab/**；godot/labs/loot_lab/**；godot/labs/crime_law_lab/**；游戏存档schema；未经授权的世界内容/资源/encounter规则。

**回滚：** 撤回该组件，恢复原InputMap默认；不改变存档。

