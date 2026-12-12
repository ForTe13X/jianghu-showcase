# 行者江湖：Godot Scene-first 渐进迁移实施包

版本：v1.0 · 编制日期：2026-09-27 · 状态：PROPOSED / 可供 Codex 审阅与拆任务。

## 这是什么

这是**实施方案，不是已完成的重构或可以覆盖主仓库的代码包**。目标是以现有竹林遭遇地点为试点，把隐藏在大屏幕脚本里的地图、人物与互动组合改成 Godot 原生场景；保持现有长期状态、战斗、资源、存档与命令语义。完成一个试点后，在第二张已经存在的地点验证复用，再安排其余地图迁移。

本次通过 GitHub 重新确认：`ForTe13X/Jianghu/main` 为 `ef2c45e088ecc0597d8e39e4e50079f9b44a16dd`（2026-09-20）。模板评估使用 `nezvers/Godot-GameTemplate@d5d8d15887423b3a8acf0502efb6271c600a80bc`。文档按 Godot 4.6 系列编写，项目运行版本保持 4.6.2。正式执行时必须再次确认工作分支，不把这里的提交号当成永远最新。

**本包仅完成静态调查与计划编制，没有执行 Godot、GUT、截图、性能扫描或用户试玩，也没有修改远端仓库、创建分支或 PR。所有新增接口、文件名、阈值均为提案。**

## 第一阶段的成功定义

打开 `bamboo_pass.tscn`，能看见并编辑地面、地标、碰撞、出生点、巡逻路线与七个既有动作锚点。普通玩家可以走路、接近互动、采集、主动交战并返回。增加一个已有采集动作的空间入口，不修改 Main、掉落账本或战斗规则。第二张已存在的地点能复用同一套场景组件。

这不是取消自定义内核，也不是把整个项目换成第三方模板。

## 阅读路径

| 身份 | 必读 | 按需 |
|---|---|---|
| 创意/技术负责人 | [实施路线](01_IMPLEMENTATION_PLAN.md) | [验收](03_ACCEPTANCE_AND_ROLLBACK.md) |
| Codex integrator | [启动指令](CODEX_START.md)、[任务卡](07_TASK_CARDS.md)、[契约](02_SCENE_CONTRACTS.md) | TASKS.json |
| 场景/输入实现者 | 当前任务卡、契约中的相关章节 | [资产](06_ASSET_PIPELINE.md) |
| 独立审阅/QA | 验收、源码来源、当前 PR diff | [多 Agent](04_MULTI_AGENT_RUNBOOK.md) |
| 模板复用负责人 | [复用评估](05_TEMPLATE_REUSE.md) | 源码来源 |

不用让每个 Agent 每次读完整包。当前会话只读当前任务及直接依赖。

## 文件说明

- `01_IMPLEMENTATION_PLAN.md`：范围、阶段、文件改动与完成标准。
- `02_SCENE_CONTRACTS.md`：场景树、权威边界、坐标、输入、生命周期与交互语义。
- `03_ACCEPTANCE_AND_ROLLBACK.md`：分层测试、状态等价、普通输入验证、性能、回滚。
- `04_MULTI_AGENT_RUNBOOK.md`：角色、工作树、共享文件所有权与有限审阅循环。
- `05_TEMPLATE_REUSE.md`：第三方采用矩阵、兼容性、许可证与供应链记录。
- `06_ASSET_PIPELINE.md`：现有资产到 TileSet / PackedScene 的具体迁移方法。
- `07_TASK_CARDS.md` 与 `TASKS.json`：同一组可执行任务；JSON 由构建脚本同源生成。
- `08_SOURCES_AND_BASELINE.md`：已核对来源、未核对项目、历史引用说明。
- `diagrams/`：可随场景更新的 Mermaid 源文件，**不是已实现截图**。
- `examples/evidence_manifest.example.json`：全为 NOT_RUN 的证据格式示例。
- `MANIFEST.json`：本包文件大小与 SHA-256；不代表产品验收。

## 使用边界

建议将本包作为 review 输入。进入 repo 时，只提升当前需要的一页 ADR、实施入口和相关任务；不要整体复制成另一套与现有 SPEC/CONTRACT/STATUS 竞争的权威系统。该包不会覆盖项目宪法、现有 ADR 或历史资产准入结论。发现冲突先记录差异，由 integrator 作窄范围决策。
