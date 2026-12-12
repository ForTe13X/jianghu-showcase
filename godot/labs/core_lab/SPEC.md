# core_lab SPEC

> 设计权威：docs/adr/0002（state-first 确定性核心）。任务拆解：docs/BACKLOG.md Lab 1（S1-S8）。

## 目标（一句话）

建立全项目共享的纯规则核心：确定性 RNG、状态类型、reducer、存档、golden replay 地基。

## 显式例外（对 prototype-first 纪律）

本 lab 的代码**直接写 `godot/core/`**，不经 prototype 层——理由：这些类型是全项目共享协议，接口先行、必然沉淀，"先乱写再重写"反而制造两套接口。代价是本 lab 的每个 session 必须带测试（无测试不得进 core）。SPEC/CONTRACT/STATUS 仍在本目录维护。

## 范围

**做**（对应 BACKLOG S1-S8）：RngService 命名流；CharacterState/Stats（全整数）；Tags/StatusEffect；GameEvent/WorldDelta（含 target_path 分隔符定案）；Reducer 骨架 + canonical state_hash；SaveManager（save_version/迁移链/原子写盘）；golden replay harness v0；性能 benchmark。
**不做**：任何玩法数值、任何 UI、任何 Godot Node 依赖（ADR-0002 铁律）。

## 机制验收

- 同 seed 同序列；六条命名流互相隔离（消费 A 流不影响 B 流序列）。
- 等价 state（不同构造路径）→ 相同 state_hash；JSON round-trip 后 hash 不变。
- 每个历史 save_version fixture 都能迁移到当前版本并过 state validator。
- 原子写盘：模拟写中断后旧档完好。
- S8 benchmark：典型 1v6 战斗规模的纯 GDScript 模拟耗时记入 STATUS（验证 ADR-0001 性能前提）。

## 依赖与被依赖

依赖：无（第一个 lab）。产出：RngService / CharacterState / Stats / StatusEffect / GameEvent / WorldDelta / state_hash / SaveManager——全部 lab 的地基，字段见 CONTRACT.md。
