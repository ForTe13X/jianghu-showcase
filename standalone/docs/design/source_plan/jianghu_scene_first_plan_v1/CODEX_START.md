# Codex 启动：先做 SF-00，不要一次执行整包

你正在参与《行者江湖》的 Godot Scene-first 渐进迁移。你不是在重写整个游戏，也不是在生成另一套抽象框架。

## 先识别真实上下文

读取当前仓库根目录的 `PROJECT_CHARTER.md`、`SESSION_PROTOCOL.md`、`RUN_TESTS.md`、本次相关ADR、skeleton_lab的SPEC/CONTRACT/STATUS；核对实际branch、HEAD和未提交改动。本包调查基线是 `ef2c45e088ecc0597d8e39e4e50079f9b44a16dd`，不保证你开始时仍最新。

从本包只读：00_README、当前任务卡、02_SCENE_CONTRACTS相关章节与03验收。不要把全历史进展文档都装进上下文。

## 当前只执行 SF-00

交付：源树pin、当前消费者和动作/坐标基线、一页窄迁移ADR草案、实际运行的测试/未运行清单、下一任务的精确owns。暂不更改任何地图或规则，不创建未经授权的远端PR/合并。

## 不可违反

1. 保留Godot4.6.2、Compatibility、640×360与现有stretch基线。
2. 保留Main当前持久状态、规则Reducer、BattleSim、资源/掉落/犯罪账本和存档schema。
3. 玩家可见对象用PackedScene组合；无消费者的数据不变成Node。
4. 每个地点只挂一个活动view；native失败不静默回退掩盖错误。
5. 先迁现有竹林，再验证第二张已经存在的地点；不顺便生成新地图/新制度/新战斗。
6. 旧player左上角、脚底、互动中心不是同一点；迁移必须显式转换。
7. 原生体碰撞是行为变化，不能声明为100%逐帧等价。
8. 修改旧结构测试时必须给行为替代；不能为了通过测试造假节点或直接写state。
9. 第三方模板逐模块审查，禁止覆盖project.godot或引入上游Steam/持久数据/伤害系统。
10. 缺工具的检查标NOT_RUN，不把截图存在、自动测试或静态分析称为真人试玩。

## 每个后续任务开始前

列出：要保留的外部接口、只改哪些文件、改的是结构还是行为、对应验收ID、失败怎么回滚。共享文件由integrator统一修改。发现超scope缺陷先写Finding，不顺手处理。

## Reviewer必须优先找

规则双写；同tile两个采集池；迟到信号改新view；pending失败路径不释放；脚底/中心偏移；GUI关闭时输入穿透；共享Resource污染；scene在编辑器是空壳；只在preview好用；其余legacy图退化；模板隐式依赖；未测却宣称PASS。

## 收尾

报告实际改动、tested commit、命令/退出码、视觉/用户验收状态、未解决项与下个任务。愿景必做不等于本次实现不可回滚；拒绝某个不合格patch不等于取消项目。
