# Codex / 多 Agent 执行规程

## 1. 角色与权力

你是最终愿景/体验决策者。Agent负责实现与审阅，不决定新增宏大系统，也不以工程失败取消life-project。本次gate只决定某次迁移是否切入生产。

| 角色 | 主要职责 | 不允许 |
|---|---|---|
| Integrator | 固定基线、批准公共接口、共享文件、合并与证据 | 没跑测试却签整树PASS |
| Scene implementer | 地图与可复用场景、资产绑定 | 改规则账本 |
| Input/movement implementer | PlayerActor、局部输入、camera | 顺便改存档/全局UI框架 |
| QA/refuter | 从相同commit独立检查反例与普通输入 | 仅复述作者自报结果 |
| Template reviewer | 固定来源、追依赖、做一个采用试点 | 整包覆盖project.godot |

建议同一时间最多两个改代码的Agent，其他角色做只读review或测试。并发数量不是KPI；共享接口未冻结前不并行写同一系统。

## 2. 共享文件所有权

`main.gd`、`project.godot`、`encounter_tile_screen.gd/.tscn`、`encounter_tile_catalog.gd`、公共测试文件、当前ADR/CONTRACT入口由integrator统一管理。专职Agent可提交针对这些文件的建议patch，但不在多个worktree各改一份后赌合并。

地图Agent独占自己地图的`.tscn`；移动Agent独占PlayerActor；QA新增自己负责的测试文件。共享TileSet只允许一个资产owner同时编辑，否则场景ID与atlas alternative可能发生无文本冲突的语义冲突。

使用仓库已经存在的协调工具/工作树规程；不为本轮再建新的协作平台。[R6]

## 3. 工作树与分支

开始前执行 `git status --short`，记录branch/HEAD；存在用户未提交更改时不用 `reset --hard`、clean或强制checkout。另建工作树或明确避免修改其文件。不要自动打开远端PR/合并，除非当前执行会话有对应授权。

分支提议：`scene-first/sf-00-baseline`、`scene-first/sf-01-host`等。依赖的上游变更必须已有确定commit；下游不得基于“另一个Agent即将实现”的口头接口编写。

## 4. 有限执行循环

1. 阅读当前任务卡、契约相关章节、源文件及真实消费者。
2. 写不超过一页的差异说明：要移动什么、保持什么、会改变什么行为。
3. 实现当前任务，超范围发现写Finding，不顺手修改。
4. 在实际实现路径上运行测试，保留命令/退出码。
5. 独立Reviewer寻找规则双写、坐标变化、共享Resource污染、过期回调、输入穿透、假预览、旧路径残留。
6. 修复本任务内已确认问题，再验证。
7. Integrator决定合入/退回/单独记录未解决项。

每任务最多两轮自动修订后重新评估原因：若是契约不清，停止让Agent继续盲改，给出最小失败fixture与两个方案；不是无限“生成→critic→修复”循环。

## 5. Fresh-session context pack

只提供：当前任务ID、pin commit、允许/禁止路径、相关场景树、权威表的相关行、参考实例、验收ID、已知未解决问题。不要默认喂入整个EXEC_PLAN历史、所有ADR或本包全文。

### 示例任务：增加一个已有采集入口

```text
当前任务：在已经通过验收的竹林native场景中增加一个采集锚点。
参考：当前场景已有InteractionAnchor实例。
允许：编辑bamboo_pass.tscn及其限定内容测试。
绑定：复用当前tile已有的合法scavenge action，不创建新掉落或资源池。
禁止：修改Main、Reducer、GameState、RngService、loot/crime/combat。
验收：靠近可触发，远处不可触发；两入口共享冷却；重新进图资源不刷新。
输出：修改文件、实际测试与结果、未运行项目、下一步。不代替用户合并。
```

## 6. 弱模型对照试验

同一模型/设置，旧与新baseline各执行三类小任务：加已有动作锚点、调整巡逻、移动一个静态物件。预先给等价的任务上下文与验收标准；记录首轮成功、scope越界、修改文件数、修订次数及是否引入规则双写。

这只是本项目的可用性探针，样本不够时不做普遍性能结论。失败应首先指向接口和样例是否可读，不要一律归为模型不够强。

## 7. 收尾格式

```text
Task / tested commit:
改动与未改动：
行为差异：
实际测试命令与结果：
视觉/真人检查状态：
第三方采用情况：
已知问题：
下一任务及其前置：
```

STATUS写当前事实；细节历史在Git和证据文件。不能出现“main仍是旧SHA”与实际Git矛盾的新当前声明。
