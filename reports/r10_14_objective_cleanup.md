# R10-14 — 删除假 objective 能力

> 2026-08-06 · verdict: **accepted implementation** · 这是一份可随 Git 克隆保留的简明证据面；
> 大矩阵、完整日志与 mutation 输出位于本机忽略目录 `reports/raw/r10_14/`。

## 改了什么

`EncounterSetup.objective` 字段、默认 `defeat`、schema v1 和 BattleReport 形状全部保留；可编写闭集从
`defeat / escape / delay / rescue / seize` 收窄为真实有独立语义的 `defeat / escape`。三个占位值此前从未被
任何内容使用，其中 `rescue/seize` 没有独立结算分支，`delay` 只有“非 lose”临时判据，继续暴露会让内容作者
把报告字段误当玩法。

直接篡改已加载对象为 deleted/unknown objective 时，BattleSim 现在报错并 fail-closed；战报中文表也用反向
exact-set 拒绝幽灵键。

## 现有行为没有变化

- 48 份遭遇仍为 **41 defeat / 7 escape**；零内容迁移。
- 修改前后各跑 48 scenario × 120 runs，seed=1。
- 比较时仅递归删除 `generated_at`、`elapsed_ms`；规范化后两份 payload 均为 289294 bytes，SHA-256 均为
  `1f992ece1e4c9ae14a3269c6b951e5f5b91e0e0a2c77c8b435ad1a0f4dfeb682`，逐位相同。

## 负例与门射程订正

六类 mutation 均被杀死：enum 复活、schema 单边复活、runtime win-fallback 复活、当前两值语义翻转、战报幽灵键、
现有内容改回 deleted token。

最后一类还抓到 preflight 自己的错误假设：`check_content` 的书面职责是跨文件/跨内容集规则，单对象枚举属于
loader；所以坏 objective 时它保持绿色是正确的，不能冒充 enum 证据。权威红灯是逐文件 loader 测试：它点名
`duel_standoff.json`、返回 null，并把精确计数从 48 降到 47。没有为迎合错误验收给工具扩一条重复规则。

## 验证

- targeted：EncounterSetup 56/56（496 assertions）；BattleSim 63/63（478）；BattleLog 35/35（622）。
- Python/导入门：`check_content` 232/0；`check_gd` 134/0；`check_lab_boundary` 66/0；
  `check_project` 10/0；`check_rng` 132/0；`check_status_freshness` 6 labs/0 stale；Godot import exit 0。
- V-FULL：**67 scripts · 2474/2474 tests · 26466 assertions · 194.61s · exit 0**。
- 完整日志 SHA-256：`828cb1ac0a5083bd78ab8f0f5437295f539b62745138fe4e6f2ea62169b99631`。

本棒没有视觉或真人可理解性声明；它删除的是假 authoring surface，不是新增玩家玩法。
