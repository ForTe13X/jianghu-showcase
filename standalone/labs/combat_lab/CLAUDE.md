# combat_lab 局部约束（自动加载）

- 只修改本目录与 godot/tests/ 下 combat 相关测试；不改其他 lab、不改 godot/core/。
- **执行器决策顺位是一行契约**：stance 隐藏行 > 槽 1→4 扫描 > stance 兜底 > 普攻/移动——任何特殊情况不许绕过该序列；每个 Action 必须标注来源槽位/规则行 id。
- **结算顺位是一行契约**（S0 起，对标决策顺位；权威 `BattleSim.RESOLVE_STAGES` + DP2 §2.2）：
  `S1 命中掷骰 > S2 on_hit_taken > S3 snapshot > S4 守卫 crit roll > S5 raw > S6 fold > S7 variance/scale/pincer/floor > S8 DamageResolution > S9 护盾+hp_loss 落账 > S10 回流 > S11 副伤害 > S12 死亡 > S13 招式效果`
  ——任何乘性/回流机制不许绕过该序列。四条附带红线：
  ① **内容侧 bp 因子只准 fold 在 S6（raw 尺度）**——放到 scale 之后会被整除吃光（`6×1.1=6.6→6`）= 整个乘法流派静默无效化；
  ② **乘区划分依据是 fold_group（4 个代码级枚举），不是 source/status ID**——组内加性、跨组乘性；逐步 floor 不可交换，顺序绑内容 ID 则改名即改伤害；
  ③ **新掷骰点必须条件守卫**（中性默认时禁止消费 battle 流，否则整条流偏移 → 六断言读数全崩）；端点约定 `0 不掷/1..9999 掷一次/10000 不掷` 由 `DamagePipeline.needs_crit_roll` 单一权威；
  ④ **`hp_loss` ≠ state 扣血**：hp 写入是 `-post_shield`（可为负）、threat 用 `post_shield`；`hp_loss` 只是吸血/反弹/W1 的派生基数。别顺手「修正」——动它 = 动终态 hash。
- sim 代码禁止 import 任何 Node/场景树/物理；随机只用 RngService 的 battle 流；数值全整数（万分比）。
- BattleReport 的每个决策必须留 rule_fire trace（为什么放/为什么没放）——T1 不留，T2 要翻改执行器。
- 目标规则库 / 条件库 / tag 词库三者分离，禁止合并；不加万能条件。
- prototype/ 类名带 `Cbt` 前缀。
