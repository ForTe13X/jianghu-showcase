# T-1：三个提交合修的一个开关

> 2026-07-30 · combat_lab 内容 session（**不改引擎**：`battle_sim.gd` 等一行未动）。
> 起点 = 第七轮外部对抗评审 `reports/codex_review_round7.md` §③ 的判决
> 「`cripple`/`chill`/`frostbite` 的精确对齐：**幅度是设计，精确先手对齐未被证明是设计**」，
> 加上 V-1（`reports/v1_the_tie_break_nobody_designed.md` §六-4）量到的那条内容通路。
> 基线 HEAD `7acef9d`（派棒书写的 `1b80954` 之上多一个 docs 提交）。九道门全绿、**GUT 2190 / 61 scripts**（本棒独立复现）。

---

## 〇、一句话结论

**评审的判决方向对，作用域窄了一档，而它没看见的那一半更要紧。**

- **窄一档**：`chill` 与 `frostbite` **一份 fixture 都没有**吃这个对齐。真正吃到的只有 `cripple`，
  只有一条招 `skill.grapple.qinna`，只有一个 archetype `npc.qinghe.bailian_controller`。
  三者「都是 −2」是真的，但那是因为**它们是内容库里仅有的三条碰 `speed` 的 status** —— 不是三个独立的数撞在一起。
- **另一半**：这 5 处不只是「五份 fixture 的依赖」。**它们是全仓「速度修正真的改变了出手权」的全部实例**。
  解除它 = 把 `STATUS_EFFECTS_DESIGN` §3「减速真的改行动序」与 §8.1 定 `−2` 的整段理由一起变成**零活样本**。
- **所以我两条路都没走，走了派棒书允许的第三条**：**内容一个数不动**，把「今天到底哪几处速度修正改变了出手权」
  从两个数据文件的减法里升格成一张**被门重算并逐位比对的登记表**，表头明写它是**既成事实、不是设计目标**。
  门不要求保留、也不要求删除，只要求**增减是有人按下的**。

**为什么不是路 1（解除）**：A 确实证明五份 fixture 在对齐被打破后**仍然测得到**它们本来要测的东西
（§二逐份），按派棒书的判据路 1「就是干净的」。但 A 同时量出派棒书没问的那一格账：
解除的**收益**（消掉一个隐含前提）落在三份读数几乎不动的平衡 fixture 上，**代价**落在唯一一份挂在世界地图上、
玩家真会打到的内容（`escort_chain_grab`，胜率 −6.50/−6.25pp、期望失血 +6.07/+11.92）。**两者不在同一个地方。**
而且路 1 那道门（「不得恰好卡在边界」）**守不住 V-1 点名的那条真风险**——见 §三-3。

---

## 一、A-1：哪五份、各自测什么，以及评审那三个事实

### 1.1 五份是哪五份（我自己重算的，不是抄 V-1）

静态扫描全部 42 份 `data/encounters/*.json` × 全部 loadout/skill/status，逐条枚举「对侧内容可施加的速度修正 ×
可达层数」，判「某单位从**严格快过**对侧最快者被压到**不快于**」：

| fixture | 玩家 raw | 对侧最快 | 余量 | 可达翻转 |
|---|---:|---:|---:|---|
| `curve_1v6_burst` | 15 | 13（`gate_6` 头目） | 2 | `cripple` −2 → 13 **==** 13 |
| `curve_1v6_sustain` | 15 | 13（`gate_6`） | 2 | 同上 |
| `encircle_1v6` | 15 | 13（`boss_rear`） | 2 | 同上 |
| `escort_chain_grab` | 14 | 12（`chain`/`looter`） | 2 | `cripple` −2 → 12 **==** 12 |
| `escort_chain_grab_control` | 14 | 12 | 2 | 同上 |

**其余 37 份一条都没有。** 施加方全是同一个：`npc.qinghe.bailian_controller` 的 `skill.grapple.qinna`
（chance 8000 · duration 3）。

**⚠️ 订正一条已入库的陈旧事实：V-1 记的「可达并列 6 处」应为 5 处。**
第 6 处（`six_doors_pursuit` 的 chill 18→14）**按构造不可达**：`status.chill` 的 `stack_rule` 是
`refresh_duration`（`BattleSim._apply_status_instance`：该规则**只刷 duration、永不加层**），
而唯一施加方 `skill.palm.hantan_zhang` 的 effect 写 `stacks: 1` → chill 可达层数**恒为 1** → −2 →
`netter_left` 有效速度恒 **16**，到不了 14。
**实测复核**（`--sim` 同一入口，`six_doors_pursuit`，seed 1..400 与 1001..1400 两个独立窗口，n=800）：
chill 共施加 **413 次，全部 `stacks=1`，0 次 ≥2**，且全部落在 `netter_left`。
这不是统计结论（是构造结论），实测只作旁证；若当作统计陈述，0/413 的 rule of three 95% 上界 = **0.73%**。
V-1 记的「第 6 格在 seed 1 × 120 场未命中」不是采样运气，是**结构上不可能命中**。
→ 已订正 `combat_lab/CONTRACT.md`（在我 owns）。**`battle_sim.gd:349–360` 的注释里同一句话还在，不在我 owns，见 §七-4。**

### 1.2 每一份声称要测什么（看它的名字、它进了哪份留档、哪条断言引用它）

| fixture | 它是谁的载体 | 判据（谁在读它） |
|---|---|---|
| `escort_chain_grab` | Y-1「中等难度遭遇首棒」（`reports/y1_mid_band_encounters.md`）；挂在 `tile.qinghe.abandoned_escort` 上，**是这五份里唯一玩家真会打到的一场** | 期望失血落进 `[20,80]`（D-12 §2 那条「一个模板都没有」的空档）。`docs/ids_and_tags.md:148` 另claim「**难度来源是机制不是数值堆**」，证据就是「换掉锁链手 kit（无 cripple）失血 66.88→52.29」 |
| `escort_chain_grab_control` | 上一格的**换 build A/B 对照**（同敌方 roster、同玩家 stats，只换 `loadout_id`）；**刻意不挂 tile** | 控制流 build 把同一场压回**近乎无伤** → 支撑 `BUILD_CHOICES` 那句「控制流 = 群殴之王」。`grade=control` → off-matrix |
| `curve_1v6_burst` | DP2 validation case `case.dp2.curve_1v6_burst`（`matrix_role: off_matrix` · `rearrange_role: curve` · `threshold_bp: 300`） | 断言 **#8a** 资源曲线（`SimAnalysis._cross_assert_8`）：同 matchup 内 `burst − sustain ≥ ASSERT8_MIN_DIFF_BP = 500bp = 5pp` |
| `curve_1v6_sustain` | 同上一对的 sustain 侧 | 同上（被减数那一侧） |
| `encircle_1v6` | 矩阵格 `1v6·normal·kill·defeat`，`matrix_role: cell`，`threshold_bp: 1000` | 断言 **#1**：normal+kill 硬刚 1v6 胜率 **< 10%** |

**基线矩阵我复现过**（`--matrix --seed 1 --runs 120`，39 格 / 5040 场，`reports/raw/t1_matrix_before.md`）：
九断言 9/9 通过、三不变量 3/3 通过；#1 = 0.00%（0/120）、#8a·1v6 = burst 11.66% − sustain 0.00% = **+11.66pp**。

### 1.3 评审给的三个事实，我逐个核了

| 评审原话 | 核验 | 判定 |
|---|---|---|
| 「三者当前都为 `speed: -2`（**各 line 6**）」 | `cripple.json:6` = `"stat_mods": {"attack": -3, "speed": -2}`；`chill.json:6` = `{"speed": -2}`；`frostbite.json:6` = `{"speed": -2}` | **属实**（三份都恰在第 6 行） |
| 「设计文档明确解释为可选定值 −2……`STATUS_EFFECTS_DESIGN.md:112`」 | 该行 = §8 决策一：「stat_mods 制式 = 定值加性（`{"speed": -2}`……属性是小整数（speed≈10），bp 乘性 -4% = 0.4 被取整吃成 0；定值对玩家可读」 | **属实**，且**该段全文没有一个字提到先手/行动序** |
| 「最早的 `encircle_1v6`「玩家 15、最快敌人 13」**7 月 5 日已经存在**；而 −2 的**设计说明是 7 月 11 日**」 | `git show 25a5477:...encircle_1v6.json`（2026-07-05）里玩家 `speed: 15`、`boss_rear` `speed: 13`，逐字对上；`cripple.json` 与 §8 拍板文均出自 2026-07-11（`a82a9b3` / `8704d98`） | **两个日期都属实** |

**但纪年还能再精确一档，而这一档改变了「巧合」这个词的分量**：那两个数**从未见过面**，
直到 **2026-07-12 `13a83bd`**（Bestiary v1）写下 `skill.grapple.qinna` 并把它挂进
`npc.qinghe.bailian_controller` —— 而那个 controller 早就站在这几份 fixture 里。
**那个提交在 `godot/labs/combat_lab/data/` 下没有改动任何一个 speed 数**
（实测 `git show 13a83bd -- godot/labs/combat_lab/data/ | grep '^[-+].*speed'` 输出为空），
提交信息里对 cripple 的全部说明是「**用 cripple 非 net（defeat 场景 net 惰性）→ 玩家 `priority_controller` 集火有意义**」，
对读数变化的解释是「`encircle_1v6` 每回合受击 3.33→3.88（**敌更强**）」。

**即：三个提交在三天里各写各的，第三个把前两个接上，而三个都没有声明这个接点，第三个甚至没看见自己接了什么。**
评审判的「巧合形成、后来被多份 fixture 依赖的事实」——**我核完同意，并且认为它比评审说的更硬**：
不是「无法证明作者当时心里没有这个意图」，而是**创造这个对齐的那个提交连一个 speed 数都没碰过**。

---

## 二、A-2：对齐被打破后，每一份还测不测得到

### 2.1 做法（走真入口，报样本数与 seed 取法）

`--sim` 的同一入口 `BattleSim.resolve_with`（`sim_runner._run_batch` 的逐场调用），一次性探针只多做一件事：
把每场的**玩家终局 hp** 与 **cripple 的 `status_applied`/`status_tick` 事件**记下来
（`--sim` 的聚合面不落 per-run hp）。探针刻意不入库，只在一次性 worktree 里跑过。

> **口径限定（缺一不可）**：每格 **n = 400**，**两个独立 seed 窗口**（窗口一 `s ∈ 1..400`、窗口二 `s ∈ 1001..1400`），
> 每场一个独立掷骰；玩家 = 各 fixture 自带的 build 与 stats，**满血入场、零装备**（`--sim` 不走 loot 管线，
> 故本节量的是「有效速度落在哪一档」这件事本身，不含词条通道）；「期望失血」= `hp_start − max(0, 终局 hp)`
> （与 Y-1 同口径：溢伤不计）。**全节是条件层**（已经打起来之后），不是任何无条件风险。

四个扰动条件：

| 代号 | 改法 | 对齐 | cripple 减速幅度 |
|---|---|---|---|
| **C0** | 基线 | 恰好 `==`（交出先手） | −2 |
| **C1** | 该 fixture 玩家 speed **+1**（余量 2→3） | 不再跨线（保住先手） | −2（不变） |
| **C1b** | 该 fixture 敌方 speed **−1**（仅 `escort_*`；玩家保持 `PLAYER_SEED_STATS`=14） | 同上 | −2（不变） |
| **C2** | `cripple.speed` **−2→−1** | 同上 | −1 |
| **C3** | `cripple.speed` **−2→−3** | 仍跨线，但脱离 `==`（变 `<`） | −3 |

### 2.2 第一个发现：`speed` 是**纯序数**，所以这三种改法在 `escort_*` 上**逐位恒等**

`speed` 在整个 `battle_sim.gd` 只有 `_act_order` 一个消费者（`"speed"` 作属性键读只出现在该函数内、恰 2 处；
命中/伤害/闪避/脱离都不读它）。实测把这条结构事实兑现成了指纹：

| fixture · 窗口 | C0 | C1（玩家+1） | C1b（敌−1） | C2（cripple −1） | C3（cripple −3） |
|---|---|---|---|---|---|
| `escort_chain_grab` w1 | `7ab21586…` | `df482ca3…` | **`df482ca3…`** | **`df482ca3…`** | **`7ab21586…`** |
| `escort_chain_grab` w1001 | `2be206e5…` | `3f229751…` | **`3f229751…`** | **`3f229751…`** | **`2be206e5…`** |
| `escort_chain_grab_control` w1 | `48bd395c…` | `a948b669…` | **`a948b669…`** | **`a948b669…`** | **`48bd395c…`** |
| `escort_chain_grab_control` w1001 | `2a7f8972…` | `2f209e4a…` | **`2f209e4a…`** | **`2f209e4a…`** | **`2a7f8972…`** |

（指纹 = 该 400 场**终局 hp 向量**的 sha256 前 16 位，逐位恒等的判据，不是均值相等。）

**三条读法**：
1. 三种毫不相干的改法（玩家 +1 / 敌方 −1 / 减速幅度减半）**产出同一个 400 场终局 hp 向量** ——
   因为它们导致**同一个出手序**。
2. `cripple` 改成 **−3**（压得更狠）**逐位恒等于基线 −2**（两个窗口都是），因为出手序仍然一样。
3. 故在这一格里，`−1 / −2 / −3` 只有**两种可区分的取值**：跨线 与 不跨线。
   **`speed` 修正不是旋钮，是开关。** `==` 这个「恰好」**不承担任何语义**，真正的判据是 `≤`。

（`curve_1v6_*` / `encircle_1v6` 的 C3 与 C0 **不**恒等：玩家 15−3=12 会掉到 12 那一档敌人之后，
是第三种出手序 —— 同一条规则，不同拓扑下的不同结果。）

### 2.3 逐份回答：还测不测得到

「解除后」= C1/C1b/C2（三者在 `escort_*` 上逐位恒等，`curve/encircle` 上 C1≡C2 逐位恒等），故合成一列。

| fixture | 它要测什么 | 判据 | C0（w1 / w1001） | 解除后（w1 / w1001） | 还测得到？ |
|---|---|---|---|---|:--:|
| `escort_chain_grab` | 中等难度世界遭遇 | 期望失血 ∈ [20,80] | **66.89 / 70.67** | **60.82 / 58.75** | ✅ 仍稳在带内（离两端各 ≥38） |
| `escort_chain_grab_control` | 换 build A/B：控制流压回近乎无伤 | 与上一格的失血差要足够大 | 3.73 / 3.69（差 **63.16 / 66.98**） | 0.44 / 1.33（差 **60.38 / 57.42**） | ✅ |
| `curve_1v6_burst` | #8a 资源曲线 1v6·burst 侧 | 该 case 阈值 `threshold_bp 300` = 3% | 11.00% / 7.50% | 11.50% / 7.75% | ✅ |
| `curve_1v6_sustain` | #8a·sustain 侧 | —（被减数） | 0.25% / 0.00% | 0.25% / 0.00% | ✅ |
| **#8a·1v6 合判** | burst − sustain | **≥ 5pp** | **+10.75 / +7.50pp** | **+11.25 / +7.75pp** | ✅ 余量反而更宽 |
| `encircle_1v6` | 断言 #1：1v6 硬刚胜率 | **< 10%** | **0.00%（0/400 ×2 窗口）** | **0.00%（0/400 ×2 窗口）** | ✅ |

**`encircle_1v6` 的 0 命中报全套**：C0 与解除后各 0/400 × 2 窗口；**逐窗口 rule of three 95% 上界 = 3/400 = 0.75%**，
两窗口合并 = 3/800 = **0.375%**。两个都远在 10% 阈值之下 → 断言 #1 的可测性完全不受影响。

**结论：五份都还测得到。** 按派棒书的判据，路 1 在「测试能力」这个维度上确实是干净的。

### 2.4 那这个开关到底值多少（这才是路 1 的账单）

| fixture | 关掉这个开关的代价（C0 → 解除后） |
|---|---|
| **`escort_chain_grab`** | 胜率 76.50→83.00%（w1）· 77.50→83.75%（w1001）= **+6.50 / +6.25pp**；期望失血 66.89→60.82 · 70.67→58.75 = **−6.07 / −11.92**（占该格难度的 **9.1% / 16.9%**） |
| `escort_chain_grab_control` | 期望失血 3.73→0.44 · 3.69→1.33（该格本来就近乎无伤，量级可忽略） |
| `curve_1v6_burst` | objective **+0.50 / +0.25pp**（44/400→46/400 · 30/400→31/400，**2 场和 1 场的差，是噪声**） |
| `curve_1v6_sustain` | 0.00 / 0.00pp（1/400→1/400 · 0/400→0/400） |
| `encircle_1v6` | 断言读数 **0.00pp**（0/400→0/400 两窗口） |

**读法**：这个开关**在断言层面几乎只值一个地方的钱，而那个地方是唯一一份真实世界内容**。
三份 1v6 平衡 fixture 的断言读数移动 ≤0.5pp 或为 0 —— 评审那句「五份 fixture 吃这个对齐」，
若指「读数会动」是对的（V-1 已证），**若指「测试能力靠它」则五份全部不成立**。

**⚠️ 顺带订正 V-1 的一个读数的作用域**：V-1 记反向并列后「断言 #8a 的 1v6 资源曲线读数 +11.66pp→+8.33pp」。
那是 **n=120、单窗口（seed 1..120）** 的读数，而 seeds 1..120 ⊂ 我的窗口一。同一语义的扰动在
**n=400 × 2 窗口**下是 **+10.75→+11.25pp（w1）/ +7.50→+7.75pp（w1001）**。
即 V-1 那个 **−3.33pp 的方向在更大分母下不复现**，它落在采样噪声里（burst 侧 14/120→10/120 vs 44/400→46/400）。
**V-1 那一行应读作「一个 120 场窗口的读数」，不是这个扰动的效应量。**

---

## 三、B：我走了第三条路，以及考虑过又否掉的两条

### 3.1 判决

**内容一个数不动。** 把「今天哪几处速度修正真的改变了跨侧出手权」升格成一张**具名登记表**
（`STATUS_EFFECTS_DESIGN` §10 + `combat_lab/CONTRACT.md` + `test_encounter_setup.INITIATIVE_FLIP_LEDGER`），
表头明写：**它登记既成事实，不追认设计；`relation` 那一列全是 `==` 是记录不是要求。**
门从真实数据**重算**这张表并与登记逐位比对 —— 它不要求保留、也不要求删除，**只要求增减是有人按下的**。

### 3.2 否掉路 1（解除）的三条理由

1. **代价与收益不在同一个地方**（§2.4 的账）：收益落在三份读数几乎不动的平衡 fixture，
   代价落在唯一一份挂在 tile 上、玩家真会打到的 `escort_chain_grab`。
2. **解除等于把一条机制的实例数清零。** 全仓「speed 修正改变跨侧出手权」的实例**恰好就是这 5 条**
   （§一 的扫描 + §2.2 的结构论证：speed 只有 `_act_order` 一个消费者）。
   把它们解除后，`STATUS_EFFECTS_DESIGN` §3 的「减速真的变慢（自动影响 `_act_order` 行动序）」
   与 §8.1 定 `−2` 的整段理由**一起变成零活样本的声明**。那是一次机制收缩，不该是一次「消除隐含前提」的副作用。
3. **路 1 的门守不住 V-1 点名的那条真风险。** V-1 §六-4 的风险原文是「任何人调一次 `PLAYER_SEED_STATS.speed`
   或敌方 speed 都会静默地让它全有或全无」。而路 1 的门（「不得**恰好**卡在边界」）只查 `==`：
   有人把余量调成 1、cripple 变成**严格更慢**（`<`）——翻转照样发生，**门是绿的**。
   要让它守得住就得写成「禁止任何 `≤`」= **用一道门把「减速改行动序」永久封死** —— 那比路 1 本身更远。

### 3.3 否掉路 2（升格成「必须恰好跨先手」）的两条理由

1. **`==` 不承担语义**（§2.2 实测：`cripple` 改 −3、关系变 `<` 后 `escort_*` 两窗口 400 场逐位恒等）。
   把一个不承担语义的巧合细节写成「必须」，正是 X5c 拒绝新增 `V_BY_CONSTRUCTION` 时点名的形状。
2. 它会把玩家余量 2（= `skeleton_lab` 的 `PLAYER_SEED_STATS.speed` 与敌方 archetype speed 的差）
   绑成一条 combat_lab 契约，而 `PLAYER_SEED_STATS` **不在 combat_lab owns**。

### 3.4 第三条路凭什么不是「路 2 换个说法」

|  | 路 2（升格） | 本棒（登记） |
|---|---|---|
| 声明的句式 | 「这几份内容**需**恰好跨先手」 | 「今天跨先手的**是**这 5 处」 |
| 规范性 | 规定（normative） | 描述（descriptive） |
| 有人想改 `cripple` 时 | 撞契约，要改设计文档的**要求** | 门红，改**登记表**并解释一句 |
| 对「是不是设计」的表态 | 追认为设计 | **明写不是设计**，并附三条 git 纪年 |
| 门会不会红 | 会 | 会（6 个变异全红，§四） |

X5c 反对的是「把**永不会红**的东西正式合法化成一个档位」。本表的门**很容易红**——
任意一位数字漂移都红（实测 6 种）。**它合法化的不是那个巧合，是「这个巧合是有人看着的」。**

### 3.5 矩阵前后比对

**不适用（且是可证的，不只是实测的）**：本棒 `data/**` 一个字节没改、`labs/**` 的 `.gd` 一行没动，
改的是 `tests/unit/test_encounter_setup.gd` + 两份文档。矩阵的输入面**逐位相同** → 读数按构造不可能变。
**没有任何既有留档因本棒过期**；反过来，本棒**订正了两处既有留档的陈旧事实**（§一-1 的「6 处→5 处」、
§2.4 的 V-1 #8a 作用域）。

---

## 四、门 + 变异钉

### 4.1 门（3 条测试，`godot/tests/unit/test_encounter_setup.gd`，合起来才是一道门）

| 测试 | 钉住什么 |
|---|---|
| `test_initiative_flip_ledger_matches_content` | 从真实 `encounters × loadouts × skills × statuses` **重算**翻转清单，与 `INITIATIVE_FLIP_LEDGER`（5 条）**逐位**比对 + 条数反空转 |
| `test_speed_status_catalog_is_the_declared_scope` | 登记表的**作用域基底**：`data/statuses/` 里含 `speed` 的 StatusDef 集合 + 每条的 `stack_rule`/`stack_scaling`/`max_stacks`/**可达层数** |
| `test_speed_is_a_pure_ordinal_single_consumer` | 登记表的**前提**：`battle_sim.gd` 里 `"speed"` 作属性键读**只出现在 `_act_order` 内、恰 2 处** |

第三条是必要的：没有它，「跨不跨线 = 这条内容的全部效力」就是一个**没人看着的前提**——
正是本棒要治的那种病。

**红字（`test_initiative_flip_ledger_matches_content` 原文，节选）**：

> **「谁先出手」这条开关的装配位置变了。**
> 语义：`BattleSim.ACT_ORDER_TIE_RULE = strictly_faster_wins_initiative` —— 同速不算快，
> 故一条 speed 修正只要把某单位从「严格快过对侧最快者」压到「不快于」，就把出手权整段交出去；
> 没压过这条线它一个字都不做（speed 在 battle_sim 只有 `_act_order` 一个消费者）。
> 来历：这些翻转**不是设计目标**。fixture 的余量 2 写于 2026-07-05 `25a5477`（当时还没有任何 status 内容）；
> `cripple` 的 −2 写于 2026-07-11 `a82a9b3`，理由是「属性是小整数、定值可读」（`STATUS_EFFECTS_DESIGN` §8.1），
> **没提先手**；两者直到 2026-07-12 `13a83bd` 写下 `qinna` 才接上，而那个提交在 `data/` 下
> **没有改动任何一个 speed 数**。第七轮外部评审判为「巧合形成、后来被多份 fixture 依赖的事实」，T-1 核过并同意。
> **所以这道门不是在要求你保留它们**（`relation` 全是 `==` 是记录，不是要求：实测把 cripple 改成 −3、
> 关系变 `<` 后 `escort_chain_grab` 两窗口 400 场终局 hp 逐位恒等）。这道门只要求：**增减是有人按下的。**
> · 清单变空 = 全仓再没有任何速度修正改变出手权，`STATUS_EFFECTS_DESIGN` §3「减速真的改行动序」
> 从此零活样本 —— 那是一次机制收缩，请在设计文档里写下来，别让它是 diff 的副作用。
> · 清单变长 = 新内容悄悄装了一个开关，请确认那是你要的。
> 实测重算 = […]
> 登记表 = […]

### 4.2 变异钉（**分母全套**：61 scripts / 2193 tests / 22175 asserts，跑在一次性 worktree）

基线（未变异）：`rc=0 scripts=61 tests=2193 passing=2193`。

| # | 变异（= 把判决反过来的一种方式） | 结果 | 全量红几条 | 谁在红 |
|---|---|---|:--:|:--:|---|
| M1 | `cripple.speed` −2 → **−1**（= 走路 1「解除」） | **红** | 3 | 本门 2 条 + `test_battle_status_runtime.test_eff_stat_scaling_none_is_fixed` |
| M2 | `encircle_1v6` 玩家 speed 15 → **16**（= 悄悄拉开余量） | **红** | **1** | **只有本门的登记表那条** |
| M3 | `cripple.speed` −2 → **−3**（= 有人把 `==` 当成「必须」而没改表） | **红** | 3 | 本门 2 条 + 同 M1 那条 |
| M4 | 往登记表里塞进 V-1 相信的第 6 条（`six_doors` chill 18→14） | **红** | 1 | 登记表（实算 5 条 vs 登记 6 条） |
| M5 | `chill.stack_rule` 改成 `both`（可达层数 1→3） | **红** | 3 | 本门 2 条（清单从 5 条涨到 11 条，`encircle_breakout_*` 冒出新翻转）+ 1 条既有 |
| M6 | 往 `battle_sim.gd` 加第二个 speed 消费者 | **红** | 1 | 前提门（`test_speed_is_a_pure_ordinal_single_consumer`） |
| M7 | 给 `hantan_zhang` 的 chill effect 写 `stacks: 2`（单次施加两层） | **红** | 2 | 本门 2 条 —— 见下 |

**M7 是个漂亮的闭环，值得单独说**：`stacks: 2` 一写下去，重算清单从 5 条涨到 8 条，
而新冒出来的第 8 条**恰好就是 V-1 当年相信存在的那一条**：
`six_doors_pursuit` · `status.chill` · 2 层 · `18 −4 → 14` **==** 玩家 14。
**即：那条并列不是不存在，是「今天还没人写下那个 `stacks: 2`」。**
门在有人写下它的那一刻红，并把这一行原样打出来。
（另两条新增：`encircle_breakout_default`/`_focus` 的 `netter_left` 18→14 `<` 玩家 15。）
M7 也是「`reach` 那一列必须从真实内容量、不能假定 1」的理由 —— 若按「每次施加 1 层」硬算，
`chill` 的可达层数会停在 1，作用域门会**静默地放过** M7。

**M2 是这一节最要紧的一行，也是本棒存在的理由**：
把 `encircle_1v6` 的玩家 speed 从 15 改成 16 —— **静默删掉 `status.cripple` 在该格的全部效力** ——
在**本门加入之前**跑全量：`Scripts 61 / Tests 2190 / Passing 2190 / Asserts 22168`，**全绿**。
2190 条测试、22168 个断言，**没有一条看着它**。
（对照：M1 在门加入之前红 **1** 条 = `test_eff_stat_scaling_none_is_fixed`，
而它的失败信息是「致残 speed 10-2=8」—— 它守的是**那个数**，在一个抽象的 speed=10 单位上；
它守不住**那个开关**，因为开关由「数与 fixture 余量的关系」决定，不由数本身决定。）

---

## 五、我没量的东西（照实说）

1. **装备通路没量，而它真的存在。** `escort_chain_grab` 是世界内容：真实玩法里玩家 stats 走
   `GameState.PLAYER_SEED_STATS` + `build_assembler` 的**跨槽 `stat_mods` 累加**（评审 §③(a) 点名的
   `build_assembler.gd:83`）。所以真实玩法里玩家有效 speed **不是**固定的 14 ——
   穿一件 `speed −1` 的老铁剑就把余量变成 1，穿 `+1` 就变成 3。**登记表覆盖不到这条通路**
   （`loot_lab` 不在本棒 owns，且跨 lab 读数据会把两个 lab 的内容绑在一起）。
   这一条已写进 `STATUS_EFFECTS_DESIGN` §10.2 的「作用域基底」里，**不是遗漏，是声明过的边界**。
2. **登记表是可达性上界，不是发生率。** 它不判 AI 会不会真那样打、chance 会不会命中。
   实测的施加率（n=400×2 窗口，各 fixture 自带 build、零装备）：
   `escort_chain_grab` 87.00%/89.50% · `escort_chain_grab_control` 27.25%/27.75% ·
   `curve_1v6_burst` 97.25%/97.50% · `curve_1v6_sustain` 94.50%/94.25% · `encircle_1v6` 94.25%/98.00% 的场次里
   玩家至少被 cripple 一次。**这些是「起手/该 fixture build + 零装备 + 该遭遇」下的读数**，不能外推。
3. **同侧重排没量。** 本表只判**跨侧**出手权。`chill` 打在敌人身上会改**敌方内部**的出手序
   （12 → 10 会落到另一个 12 之后），那也是可观测的，但它不改「谁先手」，量级另一档，本棒未量。
4. **「3 件不再跨台阶」那类推论我没做**：V-1 §5.2 已经写过「跨不跨台阶 ≠ 穿了值不值」，本棒不重复。

---

## 六、复现

```powershell
# 基线矩阵（九断言 + 三不变量 verdict）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs>.json
# 门（3 条测试）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_encounter_setup.gd -gexit
# 全量（分母）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
```

**一次性探针**（`labs/combat_lab/sim/_t1_probe.gd` + `_t1_stack_probe.gd`，**刻意不入库、跑完已删**，
只在一次性 worktree 里跑过）：走 `BattleSim.resolve_with` 逐场取 `final_state.units[player].hp`
与 `status_applied`/`status_tick` 事件；扰动 = 直接改 worktree 里的 `data/statuses/cripple.json`
或 `data/encounters/*.json` 的 `stats.speed`，跑完还原。
静态扫描（哪几份 fixture 有可达翻转）是一份 Python 脚本，同样不入库 —— **它的结论已经被
`test_encounter_setup._compute_initiative_flips` 用 GDScript 重写并入库**，故不需要脚本留档。

**收尾实测（本棒交回时）**：
`check_gd` 125 文件 0 失败 · `check_rng` 123 文件 0 违规 · `check_lab_boundary` 63 文件 0 违规 ·
`check_content` 210 文件 0 违规 · `check_project` 10 项 0 不符 · `check_status_freshness` 6 lab 0 超标 ·
`--import` 通过 · 六份门自测全绿（`test_check_lab_boundary` 21 · `test_check_content` 107 · `test_hooks` 49 ·
`test_check_docs` 64 · `test_check_status_freshness` 28 · `test_drift_partners` 43）·
**GUT 2193/2193（61 scripts / 22175 asserts）**。
**`check_docs` 红一处**：`README.md:229` 的「聚合报告 47 份」因本报告变成 48 —— 那一行是**故意留成会腐烂的形状**
（它自己的注释说明了原因），而 `README.md` 不在本棒 owns，**留给派棒人改一个字**。

---

## 七、我不同意评审或派棒人的几条

### 1. 不同意评审那句「五份 fixture 吃这个对齐」的作用域 —— 它把三条 status 说成一件事

**`chill` 与 `frostbite` 对这个对齐的依赖是零。** 全 42 份 fixture、全部可达层数枚举下，
它们制造的跨侧翻转**一条都没有**（§一-1）。真正在名单上的只有 `cripple`，只有一条招，只有一个 archetype。
「三者都是 −2」是真的，但那不是三个数的巧合，**那是因为它们是内容库里仅有的三条碰 `speed` 的 status**
（22 份 StatusDef 里的 3 份）—— 说「三者对齐」等于把「唯一的取值」说成「一致的选择」。
**这件事的量级因此缩了一档：不是三条控制内容 × 五份 fixture，是一条控制内容 × 一条招。**

### 2. 不同意评审那句「五份 fixture 吃这个对齐是可证明的**依赖性**」被读成「它们的测试能力靠它」

依赖是真的——**但只在读数层面**（V-1 已证，我复现）。在**判据层面**，五份全部不依赖：
对齐打破后 #1 仍 0.00%（0/400 ×2）、#8a 余量从 +10.75/+7.50pp 变成 +11.25/+7.75pp（更宽）、
中等难度仍稳在 [20,80]、A/B 差仍 57–60 点（§2.3）。
**「读数会动」与「测不到了」是两个量纲，本报告不把它们混用。**

### 3. 不同意派棒人的倾向（路 1），但同意他给的判据

派棒书说「如果 A 证明那五份 fixture 在对齐被打破后仍然测得到，路 1 就是干净的」。
A 证明了，**但那个判据本身漏了一格账**：它只问「fixture 还测不测得到」，没问「解除之后，
这条机制还剩几个活样本」。答案是 **0**。§3.2 是完整的账。

### 4. 派棒人和评审都没提、但我认为下一棒最该修的一条：**那句 6 处的陈旧事实还活在源码注释里**

`battle_sim.gd:349–360` 的注释与 `test_battle_sim.gd:1626` 的红字里，
「可达的跨侧同速并列共 6 处（……`six_doors_pursuit` 的 chill 18→14）」与
「会一次性退掉 cripple/chill/frostbite 各一点减速效力」这两句**都还在**，而两句都不成立
（第 6 处按构造不可达；chill/frostbite 各退 0 点）。
`CONTRACT.md` 我已订正（在 owns），**这两处不在本棒 owns，没动**。
它们是 V-1 那一棒交回的口径，被复制进了三个地方 —— 与 X5a/X5d 记的「一个事实的繁殖」同形。

### 5. 我认为最值得带走的一句，不是「巧合还是设计」

评审给的类别名「**巧合形成、后来被依赖的事实**」是对的，但它止步于分类。
本棒量出的更硬的一句是：**在这个引擎里，`speed` 根本没有「幅度」这个维度。**
它只有一个消费者，那个消费者只做比较。所以每一条 `speed` 修正**必然**恰好卡在某条边界的某一侧 ——
「不要恰好卡在边界上」这个要求，对 `speed` 而言是**无法满足的**（`−1` 是卡在「不跨」那一侧，
`−3` 是卡在「跨」那一侧，`−2` 是卡在正中间，三者都是卡）。
**所以对 `speed` 唯一可做的事就是：把每一条卡在哪一侧写下来，并让它变的时候有人知道。**
—— 这正是本棒交的那张表。
