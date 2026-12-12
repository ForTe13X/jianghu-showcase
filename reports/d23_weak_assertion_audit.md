# 全仓审计 · 断言被失败值满足（2026-07-26）

> **方法**：六组并行扫 59 个测试文件 → 逐组对抗证伪 → 按「坏掉时有多难发现」排序。13 个 agent，只读。
> **门槛**：不带「会存活的变异」的发现一律不收 —— 每条必须给出**把产品代码怎么改坏**
> 以及**为什么那条断言在那个变异下仍然绿**。
> **结果**：17 条存活 / 1 条被证伪。**16 项修复无一需要改产品代码**（全在 `godot/tests/unit/**`
> 与 `godot/labs/combat_lab/data/schemas/**`），故不会让任何 sim 读数或既有 golden 漂移。

## 排序判据

**在损害发生前、或损害仍可挽回时**，有没有别的门／测试／肉眼会发现。

## T0 — 无人可发现，或发现时已不可挽回

| # | 发现 | 唯一的「发现途径」 |
|---|---|---|
| 1 | **RngService 游标编码**（`test_rng_service.gd:261`，两边同一套编码自证） | **没有**。cursor 是**盘上格式**（`world_rng_cursors` 十进制字符串）。编码一变，旧档 restore 到不相干的 PCG 位置，读档后世界流分叉 —— 对玩家而言与「随机就是这样」**完全无法区分**，全套测试绿 |
| 2 | **encounter 内嵌 character 键名打错**（`test_encounter_setup.gd:390`） | **没有**。不 push_error、不崩、round-trip 因 loader 有损而恒等、`count == 39` 照样成立、content linter 的 `ref_fields` **不遍历 `units[].character.*`**。S5 Pareto 前沿里那一格从此在打一个**没穿甲的**金刚尊者，报告照出数 |
| 3 | **SaveManager 轮转/校验顺序**（`test_save_manager.gd:147`） | 只有「玩家连续三次自动存盘失败后重启、看到无存档」——**第一个症状出现时数据已经没了**。写入侧零信号 |
| 4 | **S3 snapshot 与 S2 on_hit_taken 顺位**（`test_battle_sim.gd:332`） | **没有**。对调 RNG 中性、总吸收量近似不变、战报文字不变；`RESOLVE_STAGES` 契约测试只比对 stage **名字数组的下标先后**。铁布衫「本击起的盾对本击生效」这条裁决**零执行证据** |
| 5 | **心法 `effects[].status` 打错一个字母**（`test_mindlaw_def.gd:161`） | 只有 headless stderr 里一行 push_error，**没有任何门读它**。背水诀/慧眼诀恰好是「只在 sim 矩阵出数、无 GUT 端到端守卫」的那两个 → 矩阵里多一个「装了等于没装」的格子 |
| 6 | **schema `lint.ref_fields` 被删**（`test_skill_def.gd:372`） | **没有 —— 而且这是「门本身可以被无声删除」**。删完当天全绿；代价要等下一次 ID 打错才兑现，而那次打错同样静默。combat_lab 五份 schema 的 lint 段**全线无 drift 钉**，而 loot_lab 已有现成写法（`test_item_def.gd:537`）。**mindlaw 的 `ref_fields` 至今为空，就是这条漏做的既成实例** |

## T1 — 只有人主动去读 sim 报告或长期数据才可能发现

| # | 发现 | 途径 |
|---|---|---|
| 7 | **MobModifiers 两个常量归零**（`test_mob_modifiers.gd:36/:69`，期望值 = 被测常量） | `--matrix` 的跨格断言 #4/#6，且只在**人读那份 md** 时。归零后四条断言退化成 `0 == 0` |
| 8 | **掉表权重适配丢失**（`test_loot_system.gd:94`） | 只有在几十上百次掉落的**聚合分布**里；单场看不出。L8 `--lootsim` 要调的那个旋钮直接失去意义 |
| 9 | **`LAW_HEAT_DECAY_PER_DAY` 100→500**（`test_world_tick.gd:42`） | 只有连续十几个游戏日的追捕压力体感。全仓存活区间 K ∈ [2, 1252]，**500 稳落其中** |
| 10 | **S10 吸血/吸气不落账**（`test_battle_sim.gd:767`） | 战报打印「吸血 6」而血条不动 —— 但今天 skeleton 没有 seed build 走吸血流，**实际无人会看见** |
| 11 | **S11 反弹不扣血**（`test_battle_sim.gd:1053`） | 同上，且 boss 战胜率会上移，**但没有 golden 去比** |

## T2 — 屏上看得见，但看见的人不知道那是 bug

| # | 发现 | 说明 |
|---|---|---|
| 12 | **匪患分档在屏上塌成一句**（`test_world_screen.gd:402`） | 玩家在竹林道看到破庙与废弃镖局**两句一模一样**的「匪患常有」（实际 20% vs 25%），黑风寨 80% 被降格成「常有」——**玩家没有 ground truth，不会知道这是坏的**。而这条正是 D-18 的验收门 |
| 13 | **`poyao.json` defense −10 → −1**（`test_status_def.gd:561`） | 设计者长期手感可能察觉；单边 `< 0` 接受 −1，**玻璃大炮不再脆** |

## T3 — 会被自然发现 / 今天不可达

| # | 发现 | 说明 |
|---|---|---|
| 14 | **`initial_hash` 抄成末态**（`test_replay_harness.gd:228`） | 认真读 `reports/` 的人会看到 initial==final。附带事实：**`world_sim_runner` / `crime_sim_runner` 在 `godot/tests` 下零测试覆盖** |
| 15 | **`TOP_REASONS` 上限失效**（`test_battle_log.gd:227`） | 归因小结肉眼可见地变长 |
| 16 | **equip/learn 墓碑守卫**（`test_loot_ledger.gd:275/:359`） | **今天游戏产生不出 0 计数的非消耗品**，存档完整性校验也挡住手改档。是「回归门缺席」，不是现存 bug |

## 五种形状与可复用修法

**S1 自证式期望（期望值来自被测代码自己）** — #7 · #11 · #1
> 期望值换成**字面量 golden**，或换成一个**独立推导**的量。
> **判据一句话：把被测代码整段删掉，这条期望还能不能写出来？写不出来就是自证。**

**S2 落账缺席 —— 只读中间产物，不读落账后的 state** — #10 · #11 · #4
（三条都在读 `EV_*` 事件里 pipeline 塞进去的原始量，而「BattleSim 落账」这一半零覆盖）
> 每条 pipeline 至少一条断言读 `final_state` 的**差值**：`assert_eq(hp_after − hp_before, +N)`。
> **差值形式天然把 no-op（差为 0）排除在外，比任何阈值都强。**

**S3 阈值区间包含失败值** — #10 · #13
> 写下 `assert_lt/lte/gt/between` 时机械地问两句：**no-op 值在不在区间里？读取失败值 0 在不在？**

**S4 门本身没有门（drift 钉与覆盖面缺席）** — #6 · #5 · #2 · #16
> (a) 每份 schema 的 lint 段**逐键**钉 drift（照抄 loot_lab 现成写法）；
> (b) linter 看得见但没声明的路径补进 `ref_fields`；
> (c) **代码注释里写了「三处都如此」的，三处都要有钉**。

**S5 断言被前提蕴含 / 恒真 / 分支永不进入** — #12 · #14 · #15
> 写完问一句「**在前提成立、且功能全坏的世界里，这条会不会照样绿？**」
> 对照组要先**投影掉与被测性质无关的变量**。

## 不值得修 / 应改成别的（这一节比修复清单更值钱）

1. **墓碑用例今天不要写。** 它守的状态游戏产生不出来。**改挂进 Economy 销赃/丢弃那一棒的 DoD**
   ——现在补 = 给一个不可达状态开门，纯噪音。
2. **不要「加强」`test_zero_steps_returns_initial`。** 那条命题是 harness 自己记账的恒等式。
   要证的是**别的**命题（`initial_hash == StateHash.of(GOLDEN_INITIAL)` 且 `!= final_hash`）。
   **这是「改测别的」，不是「把断言写紧」。**
3. **`test_reason_summary_is_deterministic` 该删或改。** 同进程内 Dictionary 迭代序本来就恒定，
   `_render(events)` 跑两次必然相等 —— **结构上不可能红**，它宣称守的东西它证明不了。
4. **`poyao` 那条值一行，不值一棒。**
5. **匪患那条不要「加断言」——要换 key。** 现有那条不是弱，是**零信息**；
   改用现成的 `_disclosure_of(t)` 取 key 即可，加断言只会让噪音变多。

## 分棒（owns 两两不重叠）

| 棒 | owns | 覆盖 |
|---|---|---|
| **W1-A 落账与顺位**（T0+T1） | `test_battle_sim.gd` | #4 #10 #11 |
| **W1-B combat schema 门补全**（T0） | `combat_lab/data/schemas/*.json` + `test_skill_def`/`test_loadout_def`/`test_status_def`/`test_mindlaw_def`/`test_encounter_setup` | #5 #6 #2 #13 |
| **W1-C core 盘上契约**（T0） | `test_save_manager` · `test_rng_service` · `test_replay_harness` | #1 #3 #14 |
| **W2-D 群殴常量** | `test_mob_modifiers.gd` | #7 |
| **W2-E 执法热度常量** | `test_world_tick.gd` | #9 |
| **W2-F 掉落权重** | `test_loot_system.gd` | #8 |
| **W2-G skeleton 屏与战报** | `test_world_screen.gd` · `test_battle_log.gd` | #12 #15 |

统一 DoD：五道门 + GUT 全绿，且**每条新断言带一行「变异钉注释」写明它杀死的那个具体变异**
（复用 `test_loot_system.gd:85` 已有的写法）。
