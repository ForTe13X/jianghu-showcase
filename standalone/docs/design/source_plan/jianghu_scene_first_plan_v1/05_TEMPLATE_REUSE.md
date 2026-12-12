# Godot-GameTemplate：按组件采用，不整包替换

## 1. 已核对边界

目标源：`nezvers/Godot-GameTemplate@d5d8d15887423b3a8acf0502efb6271c600a80bc`。

上游README定位为top-down shooter参考/个人模板，不是保证适配所有项目的官方框架；包含菜单、暂停、输入重绑定、转场、音频、资源保存、实例池等。[R8]

该commit的project.godot声明Godot4.7、Forward Plus、480×270与多个autoload。Jianghu保持4.6.2、Compatibility、640×360。这个差异要求逐组件验证，既不能推断所有模块都不兼容，也不能顺便升级Jianghu。[R1][R7]

## 2. 采用顺序

| 项 | 处理 | 本项目真正消费者 |
|---|---|---|
| 房间/角色组合结构 | 学习模式 | EncounterMap、PlayerActor |
| 输入重绑定行/页面 | 第一采用候选 | 新InputMap的独立设置预览，覆盖后进入产品 |
| 音频组织 | 第二候选 | 互动确认、失败、场景氛围的真实播放 |
| 转场动画 | 按需 | 既有宿主换图，不改Main状态生命周期 |
| SaveableResource | 不替换游戏存档 | 可研究，但本轮不采用 |
| ReferenceNodeResource | 默认不引入 | 显式引用/父场景注入更适合本轮可读性 |
| InstanceResource/Pool | 暂缓 | 只有profile证明实例化成本后再评估 |
| ThreadUtility | 不原样采用 | 官方ResourceLoader后台加载优先 |
| Steam、enemy waves、伤害/拾取 | 不采用 | 与本轮无关或冲突 |
| 上游project.godot与导出设置 | 不复制 | 保留本项目已有运行基线 |

## 3. 已知源码问题与依赖风险

前一轮对固定commit的`ThreadUtility.callback_list()`读取发现：`assert(_callback.is_null() && _callback.is_valid())`会拒绝正常有效非空回调。本方案把它作为“不直接采用”的依据，而不是宣称已运行或全面审核了该模板。[R9]

`InstanceResource`同时持有缓存场景、active/pool列表，依赖`ReferenceNodeResource`取得父节点，并调用ThreadUtility；不是一个无依赖的实例化helper。若移植一个按钮需要连带这些模块，就重新选择组件边界，不扩散采用范围。

## 4. 逐组件采用流程

1. 固定来源commit，读取实际入口文件及所有preload/load、class_name、autoload、Resource引用。
2. 列出依赖闭包。不能只copy一个`.gd`看到能解析就完成。
3. 读取源代码许可和被采用素材各自说明。本包未附带第三方代码或素材，也不代替许可核对。
4. 在独立worktree/开发预览中编译Godot4.6.2、Compatibility版本；使用Jianghu主题与输入动作。
5. 搜索同名class_name、InputMap/action、audio bus与autoload冲突。
6. 移除没有消费者的Steam、持久化、池化与shooter逻辑。
7. 补最低必要负例与真实消费者，记录采用方式：原样vendor / 有修改移植 / 仅参考模式。
8. 仅通过integration PR进入主干，不靠“addons目录被部分检查跳过”绕开审阅。[R6]

## 5. 首个试点：KeybindRow，而不是新Settings系统

输入：允许重绑定的action ID、当前映射、显示名称。
输出：候选InputEvent。实际写InputMap与用户设置由父页面/已有设置服务负责。

要求：支持取消捕获、恢复默认、冲突提示；捕获按键不能同时触发世界动作；旧硬编码路径必须在实际支持范围内消除；损坏配置回落默认并给出可诊断信息；不碰GameState存档。

若只在新EncounterMap生效，先作为开发预览结果，不向玩家展示“全游戏重绑定完成”。Town、Journal和其他实际受影响屏幕的输入覆盖，是全局发布的独立前置。

## 6. 官方替代优先

普通实例化优先PackedScene.instantiate与显式配置；当前小场景同步加载可测得可接受就不引入异步。确需后台加载时用ResourceLoader请求/状态/获取流程；未完成时获取仍可能阻塞。加载完成后先核对当前view仍有效，再在主线程挂场景；线程不能任意修改活跃SceneTree。[G8][G10]

## 7. 来源记录字段（提案）

```text
component_id / upstream_repo / upstream_commit / source_paths
adoption_mode / copied_license_paths / asset_terms_checked
local_paths / local_modifications / dependencies
engine_tested / renderer_tested / test_evidence
consumer / owner / update_policy / known_issues
```

默认固定版本，手动选择更新，不从上游master自动覆盖。未采用的模块无需为了表格完整而移植。
