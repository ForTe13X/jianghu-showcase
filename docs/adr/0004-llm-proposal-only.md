# ADR-0004：LLM 只做表达层与提案层

状态：accepted · 2026-07-02

## 决策

1. LLM/agent 输出**只能是结构化 intent 提案**（带 `schema_version` 字段），经 IntentValidator（type 白名单 + schema 校验 + 世界一致性检查）通过后，才由 reducer 落入状态。
2. LLM 适用：传闻、书信、对话、战报评书、关系场景包装、通缉文书。**禁区**：奖励、数值、掉落、婚姻状态、boss 机制、地图关键结构、核心剧情真相。
3. **Mock-first**：第一版是 Godot 进程内 `IAgentBackend` + `MockBackend`（模板池 + agent_variation 流抽样）+ IntentValidator；独立 Python agent server 推迟到真 LLM 接入阶段。断网/超时必须有降级路径且不卡死（失败路径也要发信号）。
4. 未知 intent type 或版本 → 拒绝并记日志，不崩溃。
5. 移动端联网形态（云端/局域网/纯本地）是**未决项**，与 CHARTER"用途=自用"决策绑定，接真 LLM 前须补决策到本 ADR。

## 理由

耐玩性必须来自规则、掉落、构筑与秘密；LLM 是放大器不是地基。Mock-first 保证 lab 全程可测试、可复现、零 API 成本。
