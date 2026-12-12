# ADR-0002：state-first 确定性模拟核心

状态：accepted · 2026-07-02

## 决策

1. **唯一事实源是 canonical GameState**；一切变化经 `Command/Intent → Validator → deterministic Reducer` 链，任何代码不得绕过 reducer 写状态。
2. **core/sim 不依赖场景树**：不 import Node/SceneTree，不用引擎物理/NavigationAgent 做逻辑判定。表现层（UI/动画）只消费 Report/Event。
3. **RngService 命名流**：world / tile / encounter / battle / loot / agent_variation 各自独立流（per-system 隔离——新系统接入不得改变既有流的消耗顺序）。禁用全局 randi()/randf()/shuffle()（linter 静态扫描）。sim 单线程；遍历 Dictionary 产生随机消耗时按排序后的 key。
4. **sim 数值整数/定点化**：伤害、热度、价格、概率用整数（万分比 basis points），不用 pow/sin/exp 浮点链——跨平台（x86-64 → ARM）位级确定。
5. **测试三层**：结构不变量（永远精确断言）＞ 统计属性（多 seed 聚合、容忍调参）＞ 精确 golden replay（只保护冻结层：RNG 流、reducer、save migration、地图生成）。golden 的序列化必须 canonical（key 排序 + 定点数值字符串）。
6. **UI 更新策略**：不采用小游戏管线的"单场景全量重绘"模式；正式 game_shell 走增量更新/场景切分（lab 内小 demo 可用全量重绘）。

## 后果

扫荡、庙算（战前推演）、golden replay、千场平衡扫描、战报回放全部免费成立（同一个纯函数）；代价是所有"手感"必须表达为数据与规则，任何帧时间依赖都是 bug。
