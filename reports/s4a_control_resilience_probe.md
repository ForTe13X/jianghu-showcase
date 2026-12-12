# S4a boss probe：控制韧性三形态对照

探针，非正式玩家内容——只产数据供 S4b 定案。fixture/条件/指标定义见
`godot/labs/combat_lab/prototype/control_resilience_probe.gd` 头注（复现命令见文末）。

engine=4.6.2-stable (official) · base_seed=1 · runs/条件=200 · 总耗时=17346ms

| 条件 | win/lose/timeout | 平均被控回合占比 | 平均最长连续被控 | 平均首次被控回合 | 全程未中控次数 |
|---|---|---|---|---|---|
| baseline | 0/0/200 | 99.55% | 47.38 | 1.03 | 0 |
| diminishing | 0/0/200 | 7.40% | 3.00 | 1.03 | 0 |
| immunity_window | 0/0/200 | 75.38% | 3.00 | 1.03 | 0 |
| toughness_bar | 0/0/200 | 17.67% | 3.00 | 13.53 | 0 |

## 读数（只描述观测到的形状，调参/取舍留 S4b）

- **`win/lose/timeout` 恒 `0/0/200`**：fixture 刻意让双方在 50 回合上限内互相杀不死（见脚本头注），这是
  为了让四个条件在**同一时长**上可比，不是要比较的信号——它只是确认了 fixture 设计假设成立的自检位。
- **baseline（今天的真实行为，等价于 DP2 §4 点名的 `leishen_yin` 无韧性场景）**：99.55% 回合被跳过、单次
  连续锁定均值 47.38 回合（≈全场 50 回合）——**数据证实了 DP2 的定性判断**：CD2/dur3/chance10000 的硬控
  在无任何韧性机制时，对目标是近乎完全的行动权剥夺，不需要任何暴击/资源博弈就能让目标失去角色。
- **diminishing（连续递减）**：把回合占比压到 7.40%，连续锁定封顶在 3（即请求的原始 duration，递减只影响
  "还能不能连续吃第二次"，不影响单次落地本身的长度）。**四态里对"总剥夺量"压制最狠**，且从第 1 回合起
  就开始生效（无预热期）。
- **toughness_bar（韧性条）**：回合占比 17.67%，但呈现**明显的两阶段时间特征**——均值 13.53 回合的首次
  破韧延迟（本参数下约需 7 次施放尝试才能积满阈值），此前 boss **完全免疫**；之后转入约 1/6 攻击尝试
  会命中一次、每次命中都是满时长（无递减）的稳态。三形态里唯一有真实"预热期"概念的一个。
- **immunity_window（UO-PP 式）**：回合占比 75.38%，只比 baseline 好一点。**这是本探针最值得 S4b 注意的
  参数敏感性证据**：免疫窗长度（本次 3 回合）如果和硬控自身 duration（3 回合）同量级、且施放方冷却
  （2 回合）短于"硬控时长+免疫窗"之和，窗口结束后几乎立刻又会被下一次施放接上——免疫窗要真正压制住
  spam，窗口长度得显著长于"目标 CC 时长 + 施放方冷却"，而不是随手取一个和 duration 同量级的数。**不能
  只凭这一组参数就断言"免疫窗形态本身弱"**——換更长窗口大概率会显著改变这一行读数，S4b 定案前建议至少
  再跑一组更长窗口核实是参数问题还是形态问题。

## 复现

```powershell
godot --headless --path godot -s res://labs/combat_lab/prototype/control_resilience_probe.gd -- `
  --seed 1 --runs 200 --out <abs.json>
```

三个策略的具体公式/参数见 `godot/labs/combat_lab/prototype/cbt_control_resilience.gd`（`Diminishing`/
`ImmunityWindow`/`ToughnessBar` 三个类的头注），均为本 session 现场选定的探针参数，非平衡定案。
